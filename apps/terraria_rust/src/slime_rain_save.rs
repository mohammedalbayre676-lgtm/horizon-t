//! Slime Rain progress that has no field in the native world format.
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use terraria_world::events::{SLIME_RAIN_DEFAULT_COOLDOWN_TICKS, SLIME_RAIN_FIRST_KILL_TARGET};
use terraria_world_format::{
    SafeWorldSaver, TerrariaWorld, WorldFormatError, WorldHeader, WorldStorage,
};

const MAGIC: &[u8; 8] = b"HTRAIN\x01\0";
const RECORD_BYTES: usize = 60;

#[derive(Clone, Copy, Default)]
pub(crate) struct RainProgress {
    pub kills: i32,
    pub cooldown_ticks: f64,
}

impl RainProgress {
    fn encode(self, header: &WorldHeader) -> [u8; RECORD_BYTES] {
        let mut bytes = [0; RECORD_BYTES];
        bytes[..8].copy_from_slice(MAGIC);
        bytes[8..12].copy_from_slice(&header.revision.to_le_bytes());
        bytes[12..16].copy_from_slice(&header.world_id.to_le_bytes());
        bytes[16..32].copy_from_slice(&header.unique_id);
        bytes[32..40].copy_from_slice(&header.slime_rain_time.to_le_bytes());
        bytes[40..44].copy_from_slice(&self.kills.to_le_bytes());
        bytes[44..52].copy_from_slice(&self.cooldown_ticks.to_le_bytes());
        bytes[52..60].copy_from_slice(&header.game_time.to_le_bytes());
        bytes
    }

    fn decode(bytes: &[u8], header: &WorldHeader) -> Option<Self> {
        if bytes.len() != RECORD_BYTES
            || &bytes[..8] != MAGIC
            || bytes[8..12] != header.revision.to_le_bytes()
            || bytes[12..16] != header.world_id.to_le_bytes()
            || bytes[16..32] != header.unique_id
            || bytes[32..40] != header.slime_rain_time.to_le_bytes()
            || bytes[52..60] != header.game_time.to_le_bytes()
        {
            return None;
        }
        let kills = i32::from_le_bytes(bytes[40..44].try_into().ok()?);
        let cooldown_ticks = f64::from_le_bytes(bytes[44..52].try_into().ok()?);
        ((0..=SLIME_RAIN_FIRST_KILL_TARGET).contains(&kills)
            && (0.0..=SLIME_RAIN_DEFAULT_COOLDOWN_TICKS).contains(&cooldown_ticks)
            && (kills == 0 || header.slime_rain_time > 0.0)
            && (cooldown_ticks == 0.0 || header.slime_rain_time <= 0.0))
            .then_some(Self {
                kills,
                cooldown_ticks,
            })
    }
}

pub(crate) fn record_path(world: &Path, revision: u32) -> PathBuf {
    world.with_extension(format!("rain-{}.htrain", revision % 3))
}

fn regular_file_or_missing(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_file() => Ok(()),
        Ok(_) => Err(format!(
            "Save destination is not a regular file: {}",
            path.display()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

pub(crate) fn load(world: &Path, header: &WorldHeader) -> Result<Option<RainProgress>, String> {
    let path = record_path(world, header.revision);
    regular_file_or_missing(&path)?;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let mut bytes = Vec::with_capacity(RECORD_BYTES);
    file.take((RECORD_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    RainProgress::decode(&bytes, header)
        .map(Some)
        .ok_or_else(|| {
            "Slime Rain progress is invalid or belongs to a different world revision".into()
        })
}

pub(crate) fn save(
    target: &Path,
    original: Option<&Path>,
    world: &mut TerrariaWorld,
    progress: RainProgress,
    world_progress: crate::world_progress_save::WorldProgressRecord,
) -> Result<PathBuf, String> {
    let lock_path = target.with_extension("rain-lock");
    regular_file_or_missing(&lock_path)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)
        .map_err(|error| error.to_string())?;
    lock.lock().map_err(|error| error.to_string())?;

    for path in [
        target.to_path_buf(),
        target.with_extension("wld.tmp"),
        target.with_extension("wld.bak"),
    ] {
        regular_file_or_missing(&path)?;
    }
    let previous = match WorldStorage::load_header_from_file(target) {
        Ok(header) => header.revision,
        Err(WorldFormatError::Io(error))
            if !matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::UnexpectedEof
            ) =>
        {
            return Err(error.to_string());
        }
        // A new file or an authorized replacement has no readable prior revision.
        Err(_) => world.header.revision,
    };
    world.header.revision = previous
        .checked_add(1)
        .ok_or("World save revision exhausted")?;
    let path = record_path(target, world.header.revision);
    regular_file_or_missing(&path)?;
    regular_file_or_missing(&path.with_extension("bak"))?;

    // Stage BOTH revision-bound sidecars (Slime Rain & world progression) BEFORE publishing `.wld`.
    // Three slots (`revision % 3`) leave the live world (`rev`) and `.wld.bak` (`rev - 1`) intact
    // if either sidecar write fails or the save is interrupted before `.wld` swaps.
    crate::frontend::atomic_write(&path, &progress.encode(&world.header))?;
    crate::world_progress_save::stage_for_revision(target, &world.header, world_progress)?;
    SafeWorldSaver::save_world_safely(target, original, world).map_err(|error| error.to_string())
}
