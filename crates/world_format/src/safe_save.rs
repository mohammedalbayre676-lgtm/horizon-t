//! Safe, atomic world saving system with original file protection and automated backups.

use crate::{TerrariaWorld, WorldFormatError, WorldStorage};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);
static SAVE_SWAP_LOCK: Mutex<()> = Mutex::new(());

fn unique_staging_path(target_path: &Path) -> PathBuf {
    let seq = SAVE_SEQ.fetch_add(1, Ordering::Relaxed);
    let file_name = target_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "world.wld".to_string());
    let staging_name = format!("{}.tmp.{}.{}", file_name, std::process::id(), seq);
    match target_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(staging_name),
        _ => PathBuf::from(staging_name),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SafeSaveError {
    #[error("Safety violation: Refusing to overwrite original world file: {0}")]
    RefusalToOverwriteOriginal(PathBuf),
    #[error("World file is locked by another Horizon-T process: {0}")]
    LockedByAnotherProcess(PathBuf),
    #[error("World format serialization error: {0}")]
    Format(#[from] WorldFormatError),
    #[error("Filesystem IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Cross-process OS file lock guarding a `.wld` save destination and its `.wld.bak`.
fn save_lock_path(target_path: &Path) -> PathBuf {
    let file_name = target_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "world.wld".to_string());
    let lock_name = format!("{file_name}.savelock");
    match target_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(lock_name),
        _ => PathBuf::from(lock_name),
    }
}

/// Exclusive cross-process session ownership lock so two separate Horizon-T processes
/// cannot open and mutate the same owned `.wld` destination concurrently.
#[derive(Debug)]
pub struct WorldSessionLock {
    _file: fs::File,
    path: PathBuf,
}

impl WorldSessionLock {
    /// Attempts to acquire an exclusive non-blocking OS lock for `world_path`.
    /// Fails with [`SafeSaveError::LockedByAnotherProcess`] if another process holds it.
    pub fn try_acquire(world_path: &Path) -> Result<Self, SafeSaveError> {
        if let Some(parent) = world_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let file_name = world_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "world.wld".to_string());
        let lock_path = match world_path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => {
                parent.join(format!("{file_name}.session-lock"))
            }
            _ => PathBuf::from(format!("{file_name}.session-lock")),
        };
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;
        match file.try_lock() {
            Ok(()) => Ok(Self {
                _file: file,
                path: world_path.to_path_buf(),
            }),
            Err(fs::TryLockError::WouldBlock) => Err(SafeSaveError::LockedByAnotherProcess(
                world_path.to_path_buf(),
            )),
            Err(fs::TryLockError::Error(err)) => Err(SafeSaveError::Io(err)),
        }
    }

    pub fn world_path(&self) -> &Path {
        &self.path
    }
}

fn resolve_comparison_path(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }

    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    };

    let mut normalized = PathBuf::new();
    for comp in abs.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if matches!(
                    normalized.components().next_back(),
                    Some(std::path::Component::Normal(_))
                ) {
                    normalized.pop();
                } else if normalized.as_os_str().is_empty() {
                    normalized.push(comp);
                }
            }
            other => normalized.push(other),
        }
    }

    let mut suffix = Vec::new();
    let mut probe = normalized.as_path();
    while !probe.exists() {
        let Some(name) = probe.file_name() else {
            break;
        };
        suffix.push(name.to_os_string());
        match probe.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => probe = parent,
            _ => break,
        }
    }

    let mut resolved = fs::canonicalize(probe).unwrap_or_else(|_| probe.to_path_buf());
    for name in suffix.into_iter().rev() {
        resolved.push(name);
    }
    resolved
}

fn paths_refer_to_same_location(a: &Path, b: &Path) -> bool {
    let ra = resolve_comparison_path(a);
    let rb = resolve_comparison_path(b);
    if cfg!(windows) {
        ra.to_string_lossy().to_lowercase() == rb.to_string_lossy().to_lowercase()
    } else {
        ra == rb
    }
}

/// Provides safe, atomic world saving routines that protect existing world files.
pub struct SafeWorldSaver;

impl SafeWorldSaver {
    /// Safely saves a world to `target_path`.
    ///
    /// Guarantees:
    /// 1. `target_path` is never allowed to match `original_read_only_path`.
    /// 2. Saving writes, flushes, and `sync_all()`s a unique per-save `.tmp.<pid>.<seq>` staging file first, cleaning it up on error.
    /// 3. If `target_path` exists, a `.wld.bak` backup is preserved (and copy errors fail the save and remove the staging file) before atomic rename.
    pub fn save_world_safely(
        target_path: &Path,
        original_read_only_path: Option<&Path>,
        world: &TerrariaWorld,
    ) -> Result<PathBuf, SafeSaveError> {
        // 1. Guard against overwriting the original reference world
        if let Some(orig) = original_read_only_path {
            if paths_refer_to_same_location(target_path, orig) {
                return Err(SafeSaveError::RefusalToOverwriteOriginal(
                    orig.to_path_buf(),
                ));
            }
        }

        // 2. Ensure parent directory exists
        if let Some(parent) = target_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        // 3. Save to unique per-save temporary staging file first (flushed and synced to disk)
        let tmp_path = unique_staging_path(target_path);
        if let Err(err) = WorldStorage::save_full_to_file(&tmp_path, world) {
            let _ = fs::remove_file(&tmp_path);
            return Err(err.into());
        }

        // 4. Preserve .bak backup (via atomic temp+rename so interruption never leaves a partial
        //    backup) and atomically replace target file under BOTH an in-process mutex and an
        //    OS-level cross-process file lock so separate processes never race on world or backup.
        let _swap_guard = SAVE_SWAP_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        let lock_path = save_lock_path(target_path);
        let lock_file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;
        lock_file.lock()?;

        let swap_res: Result<(), SafeSaveError> = (|| {
            if target_path.exists() {
                let backup_path = target_path.with_extension("wld.bak");
                let backup_tmp = unique_staging_path(&backup_path);
                if let Err(err) = fs::copy(target_path, &backup_tmp) {
                    let _ = fs::remove_file(&backup_tmp);
                    return Err(err.into());
                }
                if let Ok(f) = fs::OpenOptions::new().write(true).open(&backup_tmp) {
                    let _ = f.sync_all();
                }
                if let Err(err) = fs::rename(&backup_tmp, &backup_path) {
                    let _ = fs::remove_file(&backup_tmp);
                    return Err(err.into());
                }
            }

            fs::rename(&tmp_path, target_path)?;
            Ok(())
        })();

        let _ = lock_file.unlock();
        if let Err(err) = swap_res {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }

        Ok(target_path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::WorldHeader;
    use terraria_core::prelude::TilePos;
    use terraria_world::prelude::{Tile, WorldMap};

    #[test]
    fn test_refuse_overwrite_original_world() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("OriginalWorld.wld");
        fs::write(&orig_file, b"ORIGINAL_TERRARIA_WORLD_DATA_DO_NOT_TOUCH").unwrap();

        let dummy_world = TerrariaWorld {
            header: WorldHeader {
                world_name: "Test".to_string(),
                max_tiles_x: 10,
                max_tiles_y: 10,
                ..Default::default()
            },
            map: WorldMap::new(10, 10),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        // Attempting to save to orig_file must fail
        let result = SafeWorldSaver::save_world_safely(&orig_file, Some(&orig_file), &dummy_world);
        assert!(result.is_err(), "Must reject saving over original file");

        // Verify original content is 100% untouched
        let content = fs::read(&orig_file).unwrap();
        assert_eq!(content, b"ORIGINAL_TERRARIA_WORLD_DATA_DO_NOT_TOUCH");
    }

    #[test]
    fn test_safe_save_and_reload_persistence() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        fs::write(&orig_file, b"ORIGINAL_UNTOWARDS").unwrap();

        let save_target = temp_dir.path().join("HorizonWorld_rust.wld");

        let world = TerrariaWorld {
            header: WorldHeader {
                world_name: "Horizon-T Modified".to_string(),
                max_tiles_x: 20,
                max_tiles_y: 20,
                ..Default::default()
            },
            map: WorldMap::new(20, 20),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        // Place a test tile at (5, 5)
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 1; // Stone
        world.map.set_tile(TilePos::new(5, 5), t);

        // Perform safe save
        let saved_path = SafeWorldSaver::save_world_safely(&save_target, Some(&orig_file), &world)
            .expect("Safe save should succeed to separate file");
        assert_eq!(saved_path, save_target);

        // Reload world
        let reloaded = WorldStorage::load_full_from_file(&save_target)
            .expect("Reloading saved world should succeed");
        assert_eq!(reloaded.header.world_name, "Horizon-T Modified");
        assert_eq!(reloaded.header.max_tiles_x, 20);
        let loaded_tile = reloaded.map.get_tile(TilePos::new(5, 5)).unwrap();
        assert!(loaded_tile.is_active());
        assert_eq!(loaded_tile.tile_id, 1);

        // Original file must remain pristine
        assert_eq!(fs::read(&orig_file).unwrap(), b"ORIGINAL_UNTOWARDS");

        // Subsequent save should create .bak backup
        let _ = SafeWorldSaver::save_world_safely(&save_target, Some(&orig_file), &world).unwrap();
        let bak_path = save_target.with_extension("wld.bak");
        assert!(
            bak_path.exists(),
            "Backup .bak must be created on overwrite of rust save"
        );
    }

    #[test]
    fn test_refuse_overwrite_nonexistent_nested_original_path() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        fs::write(&orig_file, b"ORIGINAL_PROTECTED_BYTES").unwrap();

        // Target path points through a non-existent intermediate directory back to orig_file.
        let missing_dir = temp_dir.path().join("missing_parent");
        let aliased_target = missing_dir.join("..").join("HorizonWorld.wld");

        let dummy_world = TerrariaWorld {
            header: WorldHeader {
                world_name: "AliasGuard".to_string(),
                max_tiles_x: 10,
                max_tiles_y: 10,
                ..Default::default()
            },
            map: WorldMap::new(10, 10),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        let result =
            SafeWorldSaver::save_world_safely(&aliased_target, Some(&orig_file), &dummy_world);
        assert!(matches!(
            result,
            Err(SafeSaveError::RefusalToOverwriteOriginal(_))
        ));
        assert!(!missing_dir.exists());
        assert_eq!(fs::read(&orig_file).unwrap(), b"ORIGINAL_PROTECTED_BYTES");
    }

    #[test]
    fn test_safe_save_nested_parent_tmp_cleanup_and_bak_error_propagation() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        fs::write(&orig_file, b"PRISTINE_REFERENCE").unwrap();

        let save_target = temp_dir
            .path()
            .join("nested")
            .join("saves")
            .join("HorizonWorld_rust.wld");

        let world = TerrariaWorld {
            header: WorldHeader {
                world_name: "Nested Safe Save".to_string(),
                max_tiles_x: 16,
                max_tiles_y: 16,
                ..Default::default()
            },
            map: WorldMap::new(16, 16),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        let saved_path = SafeWorldSaver::save_world_safely(&save_target, Some(&orig_file), &world)
            .expect("Save should create missing nested parent directories");
        assert_eq!(saved_path, save_target);
        assert!(!save_target.with_extension("wld.tmp").exists());

        let reloaded = WorldStorage::load_full_from_file(&save_target).unwrap();
        assert_eq!(reloaded.header.world_name, "Nested Safe Save");

        // Block .wld.bak with a directory to verify backup failure aborts before mutating target or leaving .wld.tmp
        let bak_blocking_dir = save_target.with_extension("wld.bak");
        fs::create_dir(&bak_blocking_dir).unwrap();
        let original_saved_bytes = fs::read(&save_target).unwrap();

        let err = SafeWorldSaver::save_world_safely(&save_target, Some(&orig_file), &world);
        assert!(matches!(err, Err(SafeSaveError::Io(_))));
        assert_eq!(fs::read(&save_target).unwrap(), original_saved_bytes);
        assert_no_staging_tmp_files(save_target.parent().unwrap());
        assert_eq!(fs::read(&orig_file).unwrap(), b"PRISTINE_REFERENCE");
    }

    fn assert_no_staging_tmp_files(dir: &Path) {
        let leftover: Vec<PathBuf> = fs::read_dir(dir)
            .unwrap()
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|name| name.contains(".tmp.") || name.ends_with(".tmp"))
            })
            .collect();
        assert!(
            leftover.is_empty(),
            "Expected no leftover staging temp files, found: {leftover:?}"
        );
    }

    #[test]
    fn test_unique_staging_paths_and_concurrent_saves_to_same_target() {
        use std::sync::{Arc, Barrier};

        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        fs::write(&orig_file, b"PROTECTED_ORIGINAL_BYTES").unwrap();

        let save_target = temp_dir.path().join("HorizonWorld_rust.wld");

        // Verify unique_staging_path emits distinct per-save paths with PID in the same parent dir
        let p1 = unique_staging_path(&save_target);
        let p2 = unique_staging_path(&save_target);
        assert_ne!(p1, p2);
        assert_eq!(p1.parent(), save_target.parent());
        assert_eq!(p2.parent(), save_target.parent());
        let pid_marker = format!(".tmp.{}.", std::process::id());
        assert!(p1
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains(&pid_marker));
        assert!(p2
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains(&pid_marker));

        let thread_count = 6usize;
        let barrier = Arc::new(Barrier::new(thread_count));
        let mut handles = Vec::with_capacity(thread_count);

        for idx in 0..thread_count {
            let barrier = Arc::clone(&barrier);
            let target = save_target.clone();
            let orig = orig_file.clone();
            handles.push(std::thread::spawn(move || {
                let world = TerrariaWorld {
                    header: WorldHeader {
                        world_name: format!("Concurrent World {idx}"),
                        max_tiles_x: 16,
                        max_tiles_y: 16,
                        ..Default::default()
                    },
                    map: WorldMap::new(16, 16),
                    chests: Vec::new(),
                    signs: Vec::new(),
                    entities: Vec::new(),
                    town_npcs: Vec::new(),
                    rooms: Vec::new(),
                };
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                world
                    .map
                    .set_tile(TilePos::new(idx as i32, idx as i32), tile);

                barrier.wait();
                SafeWorldSaver::save_world_safely(&target, Some(&orig), &world)
            }));
        }

        for handle in handles {
            let saved = handle
                .join()
                .expect("Concurrent save thread must not panic")
                .expect("Concurrent safe save must succeed");
            assert_eq!(saved, save_target);
        }

        // Final target must reload cleanly as one of the saved worlds
        let reloaded = WorldStorage::load_full_from_file(&save_target)
            .expect("Final concurrently saved world must reload cleanly");
        assert!(
            reloaded.header.world_name.starts_with("Concurrent World "),
            "Unexpected reloaded world name: {}",
            reloaded.header.world_name
        );

        // .wld.bak must exist and reload cleanly
        let bak_path = save_target.with_extension("wld.bak");
        assert!(bak_path.exists(), "Backup .wld.bak must be preserved");
        let reloaded_bak = WorldStorage::load_full_from_file(&bak_path)
            .expect("Backup .wld.bak must reload cleanly");
        assert!(reloaded_bak
            .header
            .world_name
            .starts_with("Concurrent World "));

        // Original reference world untouched and no leftover temp files
        assert_eq!(fs::read(&orig_file).unwrap(), b"PROTECTED_ORIGINAL_BYTES");
        assert_no_staging_tmp_files(temp_dir.path());
    }

    #[test]
    fn cross_process_child_helper() {
        let Ok(mode) = std::env::var("HORIZON_CROSS_PROC_MODE") else {
            return;
        };
        let target =
            PathBuf::from(std::env::var("HORIZON_CROSS_PROC_TARGET").expect("target path env var"));
        match mode.as_str() {
            "expect_locked" => {
                let err = WorldSessionLock::try_acquire(&target)
                    .expect_err("Second process must fail to lock world held by first process");
                assert!(
                    matches!(err, SafeSaveError::LockedByAnotherProcess(_)),
                    "Expected LockedByAnotherProcess, got {:?}",
                    err
                );
            }
            "save_burst" => {
                let worker = std::env::var("HORIZON_CROSS_PROC_WORKER").unwrap_or_default();
                for iter in 0..6 {
                    let world = TerrariaWorld {
                        header: WorldHeader {
                            world_name: format!("CrossProc-{worker}-{iter}"),
                            max_tiles_x: 16,
                            max_tiles_y: 16,
                            ..Default::default()
                        },
                        map: WorldMap::new(16, 16),
                        chests: Vec::new(),
                        signs: Vec::new(),
                        entities: Vec::new(),
                        town_npcs: Vec::new(),
                        rooms: Vec::new(),
                    };
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 1;
                    world.map.set_tile(TilePos::new(iter, 1), tile);
                    SafeWorldSaver::save_world_safely(&target, None, &world)
                        .expect("Cross-process safe save must serialize cleanly");
                }
            }
            other => panic!("Unknown HORIZON_CROSS_PROC_MODE: {other}"),
        }
    }

    #[test]
    fn test_cross_process_world_session_lock_and_concurrent_saves() {
        let temp_dir = tempfile::tempdir().unwrap();
        let target = temp_dir.path().join("cross_proc_owned.wld");

        // Seed an initial valid world file
        let initial = TerrariaWorld {
            header: WorldHeader {
                world_name: "InitialCrossProc".to_string(),
                max_tiles_x: 16,
                max_tiles_y: 16,
                ..Default::default()
            },
            map: WorldMap::new(16, 16),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };
        SafeWorldSaver::save_world_safely(&target, None, &initial).expect("initial save");

        let exe = std::env::current_exe().expect("current test binary");

        // 1. Hold exclusive session lock in parent process -> separate OS child process MUST fail clearly.
        let held_lock = WorldSessionLock::try_acquire(&target).expect("parent session lock");
        let status = std::process::Command::new(&exe)
            .args([
                "--exact",
                "safe_save::tests::cross_process_child_helper",
                "--nocapture",
            ])
            .env("HORIZON_CROSS_PROC_MODE", "expect_locked")
            .env("HORIZON_CROSS_PROC_TARGET", &target)
            .status()
            .expect("spawn child lock check");
        assert!(
            status.success(),
            "Child process lock rejection check failed"
        );
        drop(held_lock);

        // 2. Spawn two separate OS child processes writing to the exact same .wld simultaneously;
        //    OS-level .savelock + atomic .bak temp-rename must keep both .wld and .wld.bak valid!
        let mut child_a = std::process::Command::new(&exe)
            .args([
                "--exact",
                "safe_save::tests::cross_process_child_helper",
                "--nocapture",
            ])
            .env("HORIZON_CROSS_PROC_MODE", "save_burst")
            .env("HORIZON_CROSS_PROC_TARGET", &target)
            .env("HORIZON_CROSS_PROC_WORKER", "A")
            .spawn()
            .expect("spawn child A");
        let mut child_b = std::process::Command::new(&exe)
            .args([
                "--exact",
                "safe_save::tests::cross_process_child_helper",
                "--nocapture",
            ])
            .env("HORIZON_CROSS_PROC_MODE", "save_burst")
            .env("HORIZON_CROSS_PROC_TARGET", &target)
            .env("HORIZON_CROSS_PROC_WORKER", "B")
            .spawn()
            .expect("spawn child B");

        assert!(child_a.wait().expect("wait A").success());
        assert!(child_b.wait().expect("wait B").success());

        let reloaded = WorldStorage::load_full_from_file(&target)
            .expect("Target .wld must reload cleanly after cross-process saves");
        assert!(
            reloaded.header.world_name.starts_with("CrossProc-"),
            "Unexpected world name: {}",
            reloaded.header.world_name
        );
        let bak_path = target.with_extension("wld.bak");
        let reloaded_bak = WorldStorage::load_full_from_file(&bak_path)
            .expect("Backup .wld.bak must reload cleanly after cross-process saves");
        assert!(
            reloaded_bak.header.world_name.starts_with("CrossProc-")
                || reloaded_bak.header.world_name == "InitialCrossProc"
        );
        assert_no_staging_tmp_files(temp_dir.path());
    }
}
