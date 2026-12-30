//! Owned-world runtime progression sidecar for fields with no dedicated native `.wld` slot
//! (such as unlocked Jungle Temple Lihzahrd Door state before Golem defeat and active Moon Lord
//! post-pillar countdown).
//!
//! Uses the same 3-slot revision-bound staging protocol as `slime_rain_save`:
//! - Records live at `<world>.prog-{revision % 3}.htprog` and bind to `(revision, world_id, unique_id)`.
//! - Staging runs BEFORE `SafeWorldSaver::save_world_safely` publishes the new `.wld`.
//! - Three slots leave the current live `.wld` (`rev`) and `.wld.bak` (`rev - 1`) sidecars intact
//!   across forced write failures, interruptions, and `.wld.bak` recovery.

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use terraria_world_format::WorldHeader;

const MAGIC_V2: &[u8; 8] = b"HTPROG\x02\0";
const RECORD_BYTES_V2: usize = 37; // 8 magic + 4 revision + 4 world_id + 16 unique_id + 1 flags + 4 moon_lord_countdown

const MAGIC_V1: &[u8; 8] = b"HTPROG\x01\0";
const RECORD_BYTES_V1: usize = 33; // legacy unrevisioned fallback

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct WorldProgressRecord {
    pub temple_door_unlocked: bool,
    pub moon_lord_countdown_ticks: u32,
}

impl WorldProgressRecord {
    fn encode_v2(self, header: &WorldHeader) -> [u8; RECORD_BYTES_V2] {
        let mut bytes = [0u8; RECORD_BYTES_V2];
        bytes[..8].copy_from_slice(MAGIC_V2);
        bytes[8..12].copy_from_slice(&header.revision.to_le_bytes());
        bytes[12..16].copy_from_slice(&header.world_id.to_le_bytes());
        bytes[16..32].copy_from_slice(&header.unique_id);
        bytes[32] = u8::from(self.temple_door_unlocked);
        bytes[33..37].copy_from_slice(&self.moon_lord_countdown_ticks.to_le_bytes());
        bytes
    }

    fn decode_v2(bytes: &[u8], header: &WorldHeader) -> Option<Self> {
        if bytes.len() != RECORD_BYTES_V2
            || &bytes[..8] != MAGIC_V2
            || bytes[8..12] != header.revision.to_le_bytes()
            || bytes[12..16] != header.world_id.to_le_bytes()
            || bytes[16..32] != header.unique_id
        {
            return None;
        }
        let temple_door_unlocked = (bytes[32] & 1) != 0;
        let moon_lord_countdown_ticks = u32::from_le_bytes(bytes[33..37].try_into().ok()?);
        Some(Self {
            temple_door_unlocked,
            moon_lord_countdown_ticks,
        })
    }

    fn decode_v1(bytes: &[u8], header: &WorldHeader) -> Option<Self> {
        if bytes.len() != RECORD_BYTES_V1
            || &bytes[..8] != MAGIC_V1
            || bytes[8..12] != header.world_id.to_le_bytes()
            || bytes[12..28] != header.unique_id
        {
            return None;
        }
        let temple_door_unlocked = (bytes[28] & 1) != 0;
        let moon_lord_countdown_ticks = u32::from_le_bytes(bytes[29..33].try_into().ok()?);
        Some(Self {
            temple_door_unlocked,
            moon_lord_countdown_ticks,
        })
    }
}

pub(crate) fn record_path(world_path: &Path, revision: u32) -> PathBuf {
    world_path.with_extension(format!("prog-{}.htprog", revision % 3))
}

fn legacy_progress_path(world_path: &Path) -> PathBuf {
    world_path.with_extension("htprog")
}

pub(crate) fn regular_file_or_missing(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_file() => Ok(()),
        Ok(_) => Err(format!(
            "Progression save destination is not a regular file: {}",
            path.display()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

/// Atomically stages the revision-bound progression sidecar BEFORE publishing the `.wld` file.
pub(crate) fn stage_for_revision(
    world_path: &Path,
    header: &WorldHeader,
    record: WorldProgressRecord,
) -> Result<PathBuf, String> {
    let path = record_path(world_path, header.revision);
    regular_file_or_missing(&path)?;
    regular_file_or_missing(&path.with_extension("bak"))?;
    crate::frontend::atomic_write(&path, &record.encode_v2(header))?;
    Ok(path)
}

/// Loads the revision-bound progression sidecar matching `header.revision`, `(world_id, unique_id)`.
///
/// Falls back read-only to legacy unrevisioned `<world>.htprog` only when no revision-bound slot
/// file exists on disk.
pub(crate) fn load(
    world_path: &Path,
    header: &WorldHeader,
) -> Result<Option<WorldProgressRecord>, String> {
    let path = record_path(world_path, header.revision);
    regular_file_or_missing(&path)?;
    match File::open(&path) {
        Ok(file) => {
            let mut bytes = Vec::with_capacity(RECORD_BYTES_V2);
            file.take((RECORD_BYTES_V2 + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
            return WorldProgressRecord::decode_v2(&bytes, header)
                .map(Some)
                .ok_or_else(|| {
                    "World progression sidecar is invalid or belongs to a different world revision"
                        .into()
                });
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }

    // Legacy v1 fallback for saves written before revision-bound `.prog-{rev%3}.htprog` slots.
    let legacy = legacy_progress_path(world_path);
    if matches!(legacy.symlink_metadata(), Ok(m) if m.file_type().is_file()) {
        let file = File::open(&legacy).map_err(|error| error.to_string())?;
        let mut bytes = Vec::with_capacity(RECORD_BYTES_V1);
        file.take((RECORD_BYTES_V1 + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        if let Some(record) = WorldProgressRecord::decode_v1(&bytes, header) {
            return Ok(Some(record));
        }
    }
    Ok(None)
}
