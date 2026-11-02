//! Biome identification, classification thresholds, and environmental attributes.

use serde::{Deserialize, Serialize};
use terraria_core::prelude::{NpcId, TilePos};
use crate::interaction::WorldLayer;
use crate::world_map::WorldMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BiomeType {
    Forest,
    Desert,
    Snow,
    Jungle,
    Corruption,
    Crimson,
    Underworld,
    Dungeon,
}

impl BiomeType {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Forest => "Forest",
            Self::Desert => "Desert",
            Self::Snow => "Snow",
            Self::Jungle => "Jungle",
            Self::Corruption => "Corruption",
            Self::Crimson => "Crimson",
            Self::Underworld => "The Underworld",
            Self::Dungeon => "Dungeon",
        }
    }

    /// Returns the recommended ambient sky/lighting tint for this biome.
    pub fn ambient_tint(&self) -> [f32; 4] {
        match self {
            Self::Forest => [1.0, 1.0, 1.0, 1.0],
            Self::Desert => [1.05, 0.98, 0.85, 1.0],
            Self::Snow => [0.88, 0.94, 1.05, 1.0],
            Self::Jungle => [0.90, 1.05, 0.88, 1.0],
            Self::Corruption => [0.85, 0.70, 0.95, 1.0],
            Self::Crimson => [1.05, 0.70, 0.70, 1.0],
            Self::Underworld => [1.10, 0.55, 0.35, 1.0],
            Self::Dungeon => [0.75, 0.78, 0.95, 1.0],
        }
    }
}

/// Detects the active biome surrounding a given tile position by sampling
/// block distribution within an 80x50 tile window.
pub fn detect_biome(
    world: &WorldMap,
    center: TilePos,
    _surface_layer: f64,
    _rock_layer: f64,
) -> BiomeType {
    // 1. Underworld check based on depth near bottom of world (for full-sized worlds)
    let world_h = world.height_tiles as i32;
    if world_h >= 600 && center.y >= world_h - 180 {
        return BiomeType::Underworld;
    }

    let mut sand_count = 0;
    let mut snow_ice_count = 0;
    let mut jungle_count = 0;
    let mut corrupt_count = 0;
    let mut crimson_count = 0;
    let mut dungeon_count = 0;

    let min_x = (center.x - 45).max(0);
    let max_x = (center.x + 45).min(world.width_tiles as i32 - 1);
    let min_y = (center.y - 30).max(0);
    let max_y = (center.y + 30).min(world_h - 1);

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if let Some(tile) = world.get_tile(TilePos::new(x, y)) {
                if !tile.is_active() {
                    continue;
                }
                match tile.tile_id {
                    // Sand & Sandstone (53, 396, 397, 398)
                    53 | 396 | 397 | 398 => sand_count += 1,
                    // Snow (147), Ice (161), Corrupt Ice (163), Flesh Ice (200)
                    147 | 161 => snow_ice_count += 1,
                    163 => {
                        snow_ice_count += 1;
                        corrupt_count += 1;
                    }
                    200 => {
                        snow_ice_count += 1;
                        crimson_count += 1;
                    }
                    // Jungle Grass (60), Mud (59), Rich Mahogany (191)
                    60 | 59 | 191 => jungle_count += 1,
                    // Corrupt Grass (23), Ebonstone (25)
                    23 | 25 => corrupt_count += 1,
                    // Crimson Grass (199), Crimstone (203)
                    199 | 203 => crimson_count += 1,
                    // Dungeon Bricks: Blue (41), Green (43), Pink (44)
                    41 | 43 | 44 => dungeon_count += 1,
                    _ => {}
                }
            }
        }
    }

    // Dungeon takes priority when surrounded by >= 250 dungeon bricks
    if dungeon_count >= 250 {
        return BiomeType::Dungeon;
    }

    // Evil biomes take high priority
    if corrupt_count >= 200 {
        return BiomeType::Corruption;
    }
    if crimson_count >= 200 {
        return BiomeType::Crimson;
    }
    if jungle_count >= 80 {
        return BiomeType::Jungle;
    }
    if snow_ice_count >= 200 {
        return BiomeType::Snow;
    }
    if sand_count >= 350 {
        return BiomeType::Desert;
    }

    BiomeType::Forest
}

/// Returns potential spawn entries (NpcId, weight) for a given biome and conditions.
pub fn get_biome_spawn_pool(
    biome: BiomeType,
    layer: WorldLayer,
    daytime: bool,
) -> Vec<(NpcId, u32)> {
    match layer {
        WorldLayer::Underground | WorldLayer::Caverns => match biome {
            BiomeType::Snow => vec![
                (NpcId::SKELETON, 35),
                (NpcId::CAVE_BAT, 30),
                (NpcId::ICE_SLIME, 25),
                (NpcId::GIANT_WORM_HEAD, 10),
            ],
            BiomeType::Jungle => vec![
                (NpcId::JUNGLE_BAT, 40),
                (NpcId::SKELETON, 30),
                (NpcId::GIANT_WORM_HEAD, 15),
            ],
            BiomeType::Corruption => vec![
                (NpcId::EATER_OF_SOULS, 45),
                (NpcId::SKELETON, 30),
                (NpcId::GIANT_WORM_HEAD, 15),
            ],
            BiomeType::Crimson => vec![
                (NpcId::CRIMERA, 45),
                (NpcId::SKELETON, 30),
                (NpcId::GIANT_WORM_HEAD, 15),
            ],
            BiomeType::Dungeon => vec![
                (NpcId(31), 45), // Angry Bones
                (NpcId(34), 30), // Dark Caster
                (NpcId(32), 25), // Cursed Skull
            ],
            _ => vec![
                (NpcId::SKELETON, 40),
                (NpcId::CAVE_BAT, 35),
                (NpcId::GIANT_WORM_HEAD, 15),
                (NpcId::BLUE_SLIME, 10),
            ],
        },
        _ => match biome {
            BiomeType::Desert => {
                if daytime {
                    vec![(NpcId::VULTURE, 50), (NpcId::ANTLION, 40), (NpcId::GREEN_SLIME, 10)]
                } else {
                    vec![(NpcId::ZOMBIE, 50), (NpcId::DEMON_EYE, 35), (NpcId::ANTLION, 15)]
                }
            }
            BiomeType::Snow => {
                if daytime {
                    vec![(NpcId::ICE_SLIME, 55), (NpcId::BLUE_SLIME, 35), (NpcId::GREEN_SLIME, 10)]
                } else {
                    vec![(NpcId::ZOMBIE, 55), (NpcId::DEMON_EYE, 30), (NpcId::ICE_SLIME, 15)]
                }
            }
            BiomeType::Jungle => {
                if daytime {
                    vec![(NpcId::JUNGLE_BAT, 50), (NpcId::BLUE_SLIME, 30), (NpcId::GREEN_SLIME, 20)]
                } else {
                    vec![(NpcId::JUNGLE_BAT, 45), (NpcId::ZOMBIE, 35), (NpcId::DEMON_EYE, 20)]
                }
            }
            BiomeType::Corruption => {
                vec![(NpcId::EATER_OF_SOULS, 60), (NpcId::DEMON_EYE, 25), (NpcId::ZOMBIE, 15)]
            }
            BiomeType::Crimson => {
                vec![(NpcId::CRIMERA, 60), (NpcId::DEMON_EYE, 25), (NpcId::ZOMBIE, 15)]
            }
            _ => {
                if daytime {
                    vec![(NpcId::GREEN_SLIME, 60), (NpcId::BLUE_SLIME, 40)]
                } else {
                    vec![(NpcId::ZOMBIE, 55), (NpcId::DEMON_EYE, 45)]
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;
    use terraria_core::prelude::TileId;

    #[test]
    fn test_biome_detection_forest() {
        let world = WorldMap::new(100, 100);
        let biome = detect_biome(&world, TilePos::new(50, 50), 40.0, 70.0);
        assert_eq!(biome, BiomeType::Forest);
    }

    #[test]
    fn test_biome_detection_desert() {
        let world = WorldMap::new(100, 100);
        for y in 30..70 {
            for x in 30..70 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.set_type(TileId::SAND);
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let biome = detect_biome(&world, TilePos::new(50, 50), 40.0, 70.0);
        assert_eq!(biome, BiomeType::Desert);
    }

    #[test]
    fn test_biome_detection_snow() {
        let world = WorldMap::new(100, 100);
        for y in 30..70 {
            for x in 30..70 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.set_type(TileId::SNOW_BLOCK);
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let biome = detect_biome(&world, TilePos::new(50, 50), 40.0, 70.0);
        assert_eq!(biome, BiomeType::Snow);
    }

    #[test]
    fn test_biome_detection_corruption() {
        let world = WorldMap::new(100, 100);
        for y in 30..70 {
            for x in 30..70 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.set_type(TileId::EBONSTONE);
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let biome = detect_biome(&world, TilePos::new(50, 50), 40.0, 70.0);
        assert_eq!(biome, BiomeType::Corruption);
    }

    #[test]
    fn test_biome_detection_dungeon() {
        let world = WorldMap::new(100, 100);
        for y in 30..70 {
            for x in 30..70 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.set_type(TileId(41)); // Blue Dungeon Brick
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let biome = detect_biome(&world, TilePos::new(50, 50), 40.0, 70.0);
        assert_eq!(biome, BiomeType::Dungeon);
        assert_eq!(biome.name(), "Dungeon");
    }

    #[test]
    fn test_biome_detection_underworld() {
        let world = WorldMap::new(100, 1200);
        let biome = detect_biome(&world, TilePos::new(50, 1150), 300.0, 600.0);
        assert_eq!(biome, BiomeType::Underworld);
    }
}
