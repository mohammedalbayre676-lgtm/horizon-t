//! Write-ahead checkpoint commit journal (`<world>.htckpt`) coupling owned world
//! publication (`.wld` + revision-bound `.htprog`/`.htrain`) with staged `.plr` commit.
//!
//! Guarantees that any failure or abrupt process interruption between world publish and
//! player commit leaves the on-disk save recoverable as either the complete prior
//! checkpoint or the complete intended new checkpoint — never a split-brain pair with
//! missing required items or duplicated one-time rewards.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use terraria_player::save::PlayerSaveData;
use terraria_world_format::{WorldHeader, WorldStorage};

const MAGIC: &[u8; 8] = b"HTCKPT\x01\0";
const MAX_JOURNAL_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckpointJournal {
    pub target_revision: u32,
    pub world_id: i32,
    pub unique_id: [u8; 16],
    pub world_existed_before: bool,
    pub player_sha256: [u8; 32],
    pub staged_player_name: String,
    pub target_player_name: String,
}

impl CheckpointJournal {
    fn encode(&self) -> Result<Vec<u8>, String> {
        if !is_safe_single_filename(&self.staged_player_name)
            || !is_safe_single_filename(&self.target_player_name)
            || !self.target_player_name.ends_with(".plr")
        {
            return Err("Invalid checkpoint player filename".into());
        }
        let staged_bytes = self.staged_player_name.as_bytes();
        let target_bytes = self.target_player_name.as_bytes();
        let staged_len = u16::try_from(staged_bytes.len())
            .map_err(|_| "Staged player filename exceeds journal limit".to_string())?;
        let target_len = u16::try_from(target_bytes.len())
            .map_err(|_| "Target player filename exceeds journal limit".to_string())?;

        let mut out = Vec::with_capacity(69 + staged_bytes.len() + target_bytes.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.target_revision.to_le_bytes());
        out.extend_from_slice(&self.world_id.to_le_bytes());
        out.extend_from_slice(&self.unique_id);
        out.push(u8::from(self.world_existed_before));
        out.extend_from_slice(&self.player_sha256);
        out.extend_from_slice(&staged_len.to_le_bytes());
        out.extend_from_slice(staged_bytes);
        out.extend_from_slice(&target_len.to_le_bytes());
        out.extend_from_slice(target_bytes);
        Ok(out)
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 69 || &bytes[..8] != MAGIC {
            return None;
        }
        let target_revision = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
        let world_id = i32::from_le_bytes(bytes[12..16].try_into().ok()?);
        let mut unique_id = [0u8; 16];
        unique_id.copy_from_slice(&bytes[16..32]);
        let world_existed_before = match bytes[32] {
            0 => false,
            1 => true,
            _ => return None,
        };
        let mut player_sha256 = [0u8; 32];
        player_sha256.copy_from_slice(&bytes[33..65]);

        let staged_len = usize::from(u16::from_le_bytes(bytes[65..67].try_into().ok()?));
        let staged_end = 67usize.checked_add(staged_len)?;
        if bytes.len() < staged_end.checked_add(2)? {
            return None;
        }
        let staged_player_name = std::str::from_utf8(&bytes[67..staged_end])
            .ok()?
            .to_string();

        let target_len = usize::from(u16::from_le_bytes(
            bytes[staged_end..staged_end + 2].try_into().ok()?,
        ));
        let target_start = staged_end + 2;
        let target_end = target_start.checked_add(target_len)?;
        if bytes.len() != target_end {
            return None;
        }
        let target_player_name = std::str::from_utf8(&bytes[target_start..target_end])
            .ok()?
            .to_string();

        if !is_safe_single_filename(&staged_player_name)
            || !is_safe_single_filename(&target_player_name)
            || !target_player_name.ends_with(".plr")
        {
            return None;
        }

        Some(Self {
            target_revision,
            world_id,
            unique_id,
            world_existed_before,
            player_sha256,
            staged_player_name,
            target_player_name,
        })
    }
}

fn is_safe_single_filename(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let mut comps = Path::new(name).components();
    matches!(comps.next(), Some(Component::Normal(_))) && comps.next().is_none()
}

pub(crate) fn journal_path(world_path: &Path) -> PathBuf {
    world_path.with_extension("htckpt")
}

pub(crate) fn write(world_path: &Path, journal: &CheckpointJournal) -> Result<PathBuf, String> {
    let path = journal_path(world_path);
    let bytes = journal.encode()?;
    crate::frontend::atomic_write(&path, &bytes)?;
    // Remove any stale `.bak` created if a prior journal existed so only the active `.htckpt` lives.
    let _ = fs::remove_file(path.with_extension("bak"));
    Ok(path)
}

pub(crate) fn remove(world_path: &Path) {
    let path = journal_path(world_path);
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(path.with_extension("bak"));
}

/// Rolls back a newly published `.wld` after a failed player commit or unrecoverable interruption.
///
/// - When `world_existed_before` is `true`, restores `.wld` from `.wld.bak` and removes the
///   uncommitted revision's sidecar slots (leaving the restored revision's sidecars intact).
/// - When `world_existed_before` is `false` (first save with no prior `.wld.bak`), removes the
///   newly published `.wld` and its sidecars completely so no orphaned unlocked world remains.
///
/// Returns the restored world header revision (`0` if the brand-new world was removed).
pub(crate) fn rollback_published_world(
    world_path: &Path,
    published_revision: u32,
    fallback_prev_revision: u32,
    world_existed_before: bool,
) -> Result<u32, String> {
    if world_existed_before {
        let bak_path = world_path.with_extension("wld.bak");
        if !bak_path.is_file() {
            return Err(format!(
                "Cannot roll back world without backup: {}",
                bak_path.display()
            ));
        }
        let prev_hdr = WorldStorage::load_header_from_file(&bak_path).map_err(|e| e.to_string())?;
        let bak_bytes = fs::read(&bak_path).map_err(|e| e.to_string())?;
        let temp = world_path.with_extension(format!("wld.rollback.{}", std::process::id()));
        let write_res = (|| -> io::Result<()> {
            use std::io::Write as _;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&temp)?;
            file.write_all(&bak_bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, world_path)
        })();
        if let Err(err) = write_res {
            let _ = fs::remove_file(&temp);
            return Err(format!("Failed to restore world backup: {err}"));
        }
        if published_revision % 3 != prev_hdr.revision % 3 {
            let prog = crate::world_progress_save::record_path(world_path, published_revision);
            let rain = crate::slime_rain_save::record_path(world_path, published_revision);
            let _ = fs::remove_file(&prog);
            let _ = fs::remove_file(prog.with_extension("bak"));
            let _ = fs::remove_file(&rain);
            let _ = fs::remove_file(rain.with_extension("bak"));
        }
        Ok(prev_hdr.revision)
    } else {
        match fs::remove_file(world_path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("Failed to remove uncommitted new world: {e}")),
        }
        let prog = crate::world_progress_save::record_path(world_path, published_revision);
        let rain = crate::slime_rain_save::record_path(world_path, published_revision);
        let _ = fs::remove_file(&prog);
        let _ = fs::remove_file(prog.with_extension("bak"));
        let _ = fs::remove_file(&rain);
        let _ = fs::remove_file(rain.with_extension("bak"));
        Ok(fallback_prev_revision)
    }
}

/// Reconciles any pending `.htckpt` journal for `world_path` while the caller ALREADY holds the
/// exclusive `WorldSessionLock` on `world_path`.
pub(crate) fn recover_locked_world(profile_root: &Path, world_path: &Path) -> Result<(), String> {
    let ckpt_path = journal_path(world_path);
    let mut raw = Vec::new();
    match File::open(&ckpt_path) {
        Ok(file) => {
            file.take((MAX_JOURNAL_BYTES + 1) as u64)
                .read_to_end(&mut raw)
                .map_err(|e| e.to_string())?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    }

    let Some(journal) = CheckpointJournal::decode(&raw) else {
        tracing::warn!(?ckpt_path, "Discarding malformed checkpoint journal");
        remove(world_path);
        return Ok(());
    };

    let players_dir = profile_root.join("players");
    let staged_path = players_dir.join(&journal.staged_player_name);
    let target_path = players_dir.join(&journal.target_player_name);

    let world_reached_target = match WorldStorage::load_header_from_file(world_path) {
        Ok(header) => matches_header(&journal, &header),
        Err(_) => false,
    };

    if !world_reached_target {
        // World never published `target_revision`; discard staged temp and journal cleanly.
        let _ = fs::remove_file(&staged_path);
        remove(world_path);
        return Ok(());
    }

    // World DID publish `target_revision`!
    // 1. If live target `.plr` ALREADY matches the intended digest, player commit succeeded before crash.
    if sha256_file(&target_path).is_ok_and(|d| d == journal.player_sha256) {
        let _ = fs::remove_file(&staged_path);
        remove(world_path);
        return Ok(());
    }

    // 2. If synced staged `.plr` temp exists, matches digest, and parses cleanly, ROLL FORWARD!
    let staged_valid = sha256_file(&staged_path).is_ok_and(|d| d == journal.player_sha256)
        && PlayerSaveData::load_from_file(&staged_path).is_ok();
    if staged_valid {
        let roll_forward = (|| -> io::Result<()> {
            if target_path.exists() {
                fs::copy(&target_path, target_path.with_extension("bak"))?;
            }
            fs::rename(&staged_path, &target_path)
        })();
        if roll_forward.is_ok() {
            tracing::info!(
                world = %world_path.display(),
                player = %target_path.display(),
                revision = journal.target_revision,
                "Rolled forward interrupted checkpoint cleanly on reload"
            );
            remove(world_path);
            return Ok(());
        }
        tracing::warn!(
            world = %world_path.display(),
            player = %target_path.display(),
            "Roll-forward of interrupted checkpoint blocked; rolling back world to prior checkpoint"
        );
    }

    // 3. Fallback: roll back published `.wld` to the complete prior checkpoint!
    rollback_published_world(
        world_path,
        journal.target_revision,
        journal.target_revision.saturating_sub(1),
        journal.world_existed_before,
    )?;
    let _ = fs::remove_file(&staged_path);
    remove(world_path);
    tracing::info!(
        world = %world_path.display(),
        revision = journal.target_revision,
        "Rolled back interrupted checkpoint to consistent prior checkpoint"
    );
    Ok(())
}

fn matches_header(journal: &CheckpointJournal, header: &WorldHeader) -> bool {
    header.revision == journal.target_revision
        && header.world_id == journal.world_id
        && header.unique_id == journal.unique_id
}

pub(crate) fn sha256_file(path: &Path) -> io::Result<[u8; 32]> {
    let bytes = fs::read(path)?;
    Ok(sha256(&bytes))
}

/// Pure-Rust FIPS 180-4 SHA-256 (zero external crate dependency).
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((data.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut digest = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        digest[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_vectors_and_journal_roundtrips() {
        let hex = |d: [u8; 32]| {
            let mut s = String::with_capacity(64);
            for b in d {
                use std::fmt::Write as _;
                write!(&mut s, "{b:02x}").unwrap();
            }
            s
        };
        assert_eq!(
            hex(sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );

        let j = CheckpointJournal {
            target_revision: 7,
            world_id: 123456,
            unique_id: [0xAB; 16],
            world_existed_before: true,
            player_sha256: sha256(b"payload"),
            staged_player_name: "player_1_0.tmp.99.1".into(),
            target_player_name: "player_1_0.plr".into(),
        };
        let encoded = j.encode().unwrap();
        assert_eq!(CheckpointJournal::decode(&encoded), Some(j));

        let bad = CheckpointJournal {
            staged_player_name: "../escape.tmp".into(),
            ..CheckpointJournal::decode(&encoded).unwrap()
        };
        assert!(bad.encode().is_err());
    }
}
