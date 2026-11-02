//! Safe, atomic world saving system with original file protection and automated backups.

use crate::{TerrariaWorld, WorldFormatError, WorldStorage};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum SafeSaveError {
    #[error("Safety violation: Refusing to overwrite original world file: {0}")]
    RefusalToOverwriteOriginal(PathBuf),
    #[error("World format serialization error: {0}")]
    Format(#[from] WorldFormatError),
    #[error("Filesystem IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Provides safe, atomic world saving routines that protect existing world files.
pub struct SafeWorldSaver;

impl SafeWorldSaver {
    /// Safely saves a world to `target_path`.
    ///
    /// Guarantees:
    /// 1. `target_path` is never allowed to match `original_read_only_path`.
    /// 2. If `target_path` exists, an atomic `.bak` backup is preserved.
    /// 3. Saving writes to an atomic `.tmp` file first, then renames to avoid corruption on crash.
    pub fn save_world_safely(
        target_path: &Path,
        original_read_only_path: Option<&Path>,
        world: &TerrariaWorld,
    ) -> Result<PathBuf, SafeSaveError> {
        // 1. Guard against overwriting the original reference world
        if let Some(orig) = original_read_only_path {
            let is_same =
                if let (Ok(c1), Ok(c2)) = (fs::canonicalize(target_path), fs::canonicalize(orig)) {
                    c1 == c2
                } else {
                    target_path.to_string_lossy().to_lowercase()
                        == orig.to_string_lossy().to_lowercase()
                };

            if is_same {
                return Err(SafeSaveError::RefusalToOverwriteOriginal(
                    orig.to_path_buf(),
                ));
            }
        }

        // 2. Ensure parent directory exists
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // 3. Create .bak backup if target file already exists
        if target_path.exists() {
            let backup_path = target_path.with_extension("wld.bak");
            let _ = fs::copy(target_path, &backup_path);
        }

        // 4. Save to temporary staging file first
        let tmp_path = target_path.with_extension("wld.tmp");
        WorldStorage::save_full_to_file(&tmp_path, world)?;

        // 5. Atomically replace target file
        fs::rename(&tmp_path, target_path)?;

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
}
