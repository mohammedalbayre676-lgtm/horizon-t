//! High-level Asset Manager for loading and caching Terraria XNB assets into a unified GPU atlas.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::atlas::{AtlasRect, TextureAtlas};
use crate::texture::RgbaTexture;
use crate::xnb::XnbReader;

pub struct AssetManager {
    pub content_dir: PathBuf,
    pub atlas: TextureAtlas,
    pub tile_to_atlas: HashMap<u16, String>,
    pub wall_to_atlas: HashMap<u16, String>,
}

impl AssetManager {
    /// Discovers local Terraria Content directory or falls back to standard Windows paths.
    pub fn new(custom_content_dir: Option<PathBuf>) -> Self {
        let content_dir = custom_content_dir.unwrap_or_else(|| {
            let default_path = PathBuf::from(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Images");
            if default_path.exists() {
                default_path
            } else {
                PathBuf::from("Content/Images")
            }
        });

        Self {
            content_dir,
            atlas: TextureAtlas::new(TextureAtlas::DEFAULT_SIZE),
            tile_to_atlas: HashMap::new(),
            wall_to_atlas: HashMap::new(),
        }
    }

    /// Loads core Terraria terrain tiles, vegetation, walls, and player sprites into the atlas.
    pub fn load_essential_assets(&mut self) -> Result<(), String> {
        let essential_tiles = [
            (0, "Tiles_0"),    // Dirt
            (1, "Tiles_1"),    // Stone
            (2, "Tiles_2"),    // Grass
            (3, "Tiles_3"),    // Plants / weeds
            (4, "Tiles_4"),    // Torches
            (5, "Tiles_5"),    // Trees
            (6, "Tiles_6"),    // Iron Ore
            (7, "Tiles_7"),    // Copper Ore
            (8, "Tiles_8"),    // Gold Ore
            (9, "Tiles_9"),    // Silver Ore
            (10, "Tiles_10"),  // Closed Door
            (11, "Tiles_11"),  // Open Door
            (12, "Tiles_12"),  // Heart Crystal
            (19, "Tiles_19"),  // Wood Platform
            (21, "Tiles_21"),  // Chest
            (28, "Tiles_28"),  // Pot
            (40, "Tiles_40"),  // Mud
            (53, "Tiles_53"),  // Sand
        ];

        for (tile_id, name) in essential_tiles {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if let Ok(_) = self.atlas.insert(name, &tex) {
                    self.tile_to_atlas.insert(tile_id, name.to_string());
                }
            }
        }

        let essential_walls = [
            (1, "Wall_1"),     // Stone Wall
            (2, "Wall_2"),     // Dirt Wall
            (3, "Wall_3"),     // Ebonstone Wall
            (4, "Wall_4"),     // Wood Wall
            (16, "Wall_16"),   // Obsidian Brick Wall
        ];

        for (wall_id, name) in essential_walls {
            match self.load_xnb_texture(name) {
                Ok(tex) => match self.atlas.insert(name, &tex) {
                    Ok(_) => {
                        self.wall_to_atlas.insert(wall_id, name.to_string());
                    }
                    Err(e) => eprintln!("Atlas insert failed for wall {}: {:?}", name, e),
                },
                Err(e) => eprintln!("Load failed for wall {}: {:?}", name, e),
            }
        }

        // Tree tops & branches
        for name in &["Tree_Tops_0", "Tree_Branches_0"] {
            if let Ok(tex) = self.load_xnb_texture(name) {
                let _ = self.atlas.insert(name, &tex);
            }
        }

        // Player composite layers (0 to 12)
        for layer in 0..=12 {
            let name = format!("Player_0_{}", layer);
            if let Ok(tex) = self.load_xnb_texture(&name) {
                let _ = self.atlas.insert(&name, &tex);
            }
        }

        Ok(())
    }

    /// Reads and decompresses an XNB asset by base name from `self.content_dir`.
    pub fn load_xnb_texture(&self, name: &str) -> Result<RgbaTexture, String> {
        let file_name = if name.ends_with(".xnb") {
            name.to_string()
        } else {
            format!("{}.xnb", name)
        };

        let file_path = self.content_dir.join(&file_name);
        if !file_path.exists() {
            return Err(format!("XNB file does not exist: {:?}", file_path));
        }

        let bytes = std::fs::read(&file_path)
            .map_err(|e| format!("Failed to read {:?}: {:?}", file_path, e))?;

        XnbReader::read_texture(&bytes)
            .map_err(|e| format!("Failed to parse {:?}: {:?}", file_path, e))
    }

    pub fn get_tile_atlas_rect(&self, tile_id: u16) -> Option<&AtlasRect> {
        self.tile_to_atlas
            .get(&tile_id)
            .and_then(|name| self.atlas.get(name))
    }

    pub fn get_wall_atlas_rect(&self, wall_id: u16) -> Option<&AtlasRect> {
        self.wall_to_atlas
            .get(&wall_id)
            .and_then(|name| self.atlas.get(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_essential_assets_and_atlas() {
        let mut manager = AssetManager::new(None);
        let res = manager.load_essential_assets();
        assert!(res.is_ok(), "Failed to load essential assets: {:?}", res);

        // Verify dirt, stone, grass, tree, wall are loaded into the atlas
        let dirt = manager.get_tile_atlas_rect(0);
        assert!(dirt.is_some(), "Dirt (Tile 0) missing from atlas");
        let stone = manager.get_tile_atlas_rect(1);
        assert!(stone.is_some(), "Stone (Tile 1) missing from atlas");
        let grass = manager.get_tile_atlas_rect(2);
        assert!(grass.is_some(), "Grass (Tile 2) missing from atlas");
        let tree = manager.get_tile_atlas_rect(5);
        assert!(tree.is_some(), "Tree (Tile 5) missing from atlas");
        let wall = manager.get_wall_atlas_rect(1);
        assert!(wall.is_some(), "Stone wall (Wall 1) missing from atlas");

        let dirt_rect = dirt.unwrap();
        println!(
            "Dirt Atlas Rect: [u0: {:.4}, v0: {:.4}, u1: {:.4}, v1: {:.4}], size: {}x{}",
            dirt_rect.u0, dirt_rect.v0, dirt_rect.u1, dirt_rect.v1, dirt_rect.width, dirt_rect.height
        );
        assert_eq!(dirt_rect.width, 288);
        assert_eq!(dirt_rect.height, 270);
    }
}
