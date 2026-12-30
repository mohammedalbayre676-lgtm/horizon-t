//! Biome identification, classification thresholds, and environmental attributes.

use crate::interaction::WorldLayer;
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{NpcId, TilePos};

const SAND: u16 = 1;
const SNOW: u16 = 2;
const JUNGLE: u16 = 4;
const CORRUPTION: u16 = 8;
const CRIMSON: u16 = 16;
const DUNGEON: u16 = 32;
const HALLOW: u16 = 64;
const SUNFLOWER: u16 = 128;
const METEOR: u16 = 256;
const SHADOW_CANDLE: u16 = 512;
const TOMBSTONE: u16 = 1024;

/// Shared by scanning and mutation invalidation, so cached results cannot miss
/// changes to any of the tile categories counted below.
#[inline]
pub(crate) fn tile_biome_mask(tile: &crate::tile::Tile) -> u16 {
    if !tile.is_active() {
        return 0;
    }
    let sand = if matches!(tile.tile_id, 53 | 112 | 116 | 234 | 396..=403) {
        SAND
    } else {
        0
    };
    sand | match tile.tile_id {
        37 => METEOR,
        85 if !tile.is_in_active() => TOMBSTONE,
        646 if !tile.is_in_active()
            && tile.frame_x >= 0
            && tile.frame_x < 18
            && tile.frame_y == 0 =>
        {
            SHADOW_CANDLE
        }
        147 | 161 => SNOW,
        163 => SNOW | CORRUPTION,
        200 => SNOW | CRIMSON,
        164 => SNOW | HALLOW,
        60..=62 | 69 | 74 | 226 | 384 => JUNGLE,
        23..=25 | 32 | 112 | 398 | 400 | 661 => CORRUPTION,
        199 | 201 | 203 | 234 | 352 | 399 | 401 | 662 => CRIMSON,
        109 | 110 | 113 | 115 | 116 | 117 | 402 | 403 | 492 => HALLOW,
        27 if !tile.is_in_active()
            && tile.frame_y == 0
            && tile.frame_x >= 0
            && tile.frame_x % 36 == 0 =>
        {
            SUNFLOWER
        }
        41 | 43 | 44 => DUNGEON,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BiomeType {
    Forest,
    Desert,
    Snow,
    Jungle,
    Corruption,
    Crimson,
    Hallow,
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
            Self::Hallow => "The Hallow",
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
            Self::Hallow => [0.95, 0.85, 1.05, 1.0],
            Self::Underworld => [1.10, 0.55, 0.35, 1.0],
            Self::Dungeon => [0.75, 0.78, 0.95, 1.0],
        }
    }
}

/// Detects the active biome surrounding a given tile position by sampling
/// block distribution within the 169x124 tile biome scan rectangle.
pub fn detect_biome(
    world: &WorldMap,
    center: TilePos,
    _surface_layer: f64,
    _rock_layer: f64,
) -> BiomeType {
    scan_biomes(world, center).primary
}

/// The mini-biome is independent of the primary biome. Scan both under the
/// same chunk locks so callers can cache the complete spawn context together.
pub struct BiomeScan {
    pub primary: BiomeType,
    pub meteorite: bool,
}

impl BiomeScan {
    /// Classifies whether this scan represents Surface or Underground Jungle at `center`.
    #[inline]
    pub fn jungle_zone(&self, center: TilePos, surface_layer: f64) -> JungleZone {
        if self.primary != BiomeType::Jungle {
            JungleZone::None
        } else if f64::from(center.y) >= surface_layer {
            JungleZone::Underground
        } else {
            JungleZone::Surface
        }
    }

    #[inline]
    pub fn is_underground_jungle(&self, center: TilePos, surface_layer: f64) -> bool {
        self.jungle_zone(center, surface_layer) == JungleZone::Underground
    }

    #[inline]
    pub fn is_surface_jungle(&self, center: TilePos, surface_layer: f64) -> bool {
        self.jungle_zone(center, surface_layer) == JungleZone::Surface
    }

    /// Returns true if this scan classified the primary biome as Underworld.
    #[inline]
    pub fn is_underworld(&self) -> bool {
        self.primary == BiomeType::Underworld
    }
}

/// Elevation classification distinguishing Surface Jungle from Underground Jungle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JungleZone {
    None,
    Surface,
    Underground,
}

impl JungleZone {
    #[inline]
    pub fn is_jungle(&self) -> bool {
        matches!(self, Self::Surface | Self::Underground)
    }

    #[inline]
    pub fn is_underground(&self) -> bool {
        matches!(self, Self::Underground)
    }

    #[inline]
    pub fn is_surface(&self) -> bool {
        matches!(self, Self::Surface)
    }
}

/// Distinguishes Surface Jungle vs Underground Jungle by sampling the 169x124 zone
/// and comparing the center tile elevation against `surface_layer`.
pub fn detect_jungle_zone(world: &WorldMap, center: TilePos, surface_layer: f64) -> JungleZone {
    scan_biomes(world, center).jungle_zone(center, surface_layer)
}

/// Returns true if the position is within an active Jungle biome and at or below `surface_layer`.
#[inline]
pub fn is_underground_jungle(world: &WorldMap, center: TilePos, surface_layer: f64) -> bool {
    detect_jungle_zone(world, center, surface_layer) == JungleZone::Underground
}

/// Returns true if the position is within an active Jungle biome and above `surface_layer`.
#[inline]
pub fn is_surface_jungle(world: &WorldMap, center: TilePos, surface_layer: f64) -> bool {
    detect_jungle_zone(world, center, surface_layer) == JungleZone::Surface
}

/// Returns true if the position is within the Underworld layer.
/// In standard worlds (height >= 600), the Underworld spans from `height_tiles - 180` down to the bottom.
#[inline]
pub fn is_underworld(world: &WorldMap, pos: TilePos) -> bool {
    world.height_tiles >= 600 && pos.y >= world.height_tiles as i32 - 180
}

#[derive(Default)]
struct BiomeTileCounts {
    sand: i32,
    snow_ice: i32,
    jungle: i32,
    corrupt: i32,
    crimson: i32,
    dungeon: i32,
    hallow: i32,
    sunflowers: i32,
    meteor: i32,
}

fn count_biome_tiles(world: &WorldMap, center: TilePos) -> BiomeTileCounts {
    let world_h = world.height_tiles as i32;
    let mut counts = BiomeTileCounts::default();

    let min_x = (center.x - 84).max(0);
    let max_x = (center.x + 84).min(world.width_tiles as i32 - 1);
    let min_y = (center.y - 62).max(0);
    let max_y = (center.y + 61).min(world_h - 1);

    // Acquire each chunk once rather than one lock for every sampled tile.
    for cy in min_y / 32..=max_y / 32 {
        for cx in min_x / 32..=max_x / 32 {
            let Some(chunk) = world.get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy)) else {
                continue;
            };
            let chunk = chunk.read();
            for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                    let tile = chunk.get_tile((x - cx * 32) as usize, (y - cy * 32) as usize);
                    if !tile.is_active() {
                        continue;
                    }
                    let mask = tile_biome_mask(tile);
                    counts.sand += i32::from(mask & SAND != 0);
                    counts.snow_ice += i32::from(mask & SNOW != 0);
                    counts.jungle += i32::from(mask & JUNGLE != 0);
                    counts.corrupt += i32::from(mask & CORRUPTION != 0);
                    counts.crimson += i32::from(mask & CRIMSON != 0);
                    counts.dungeon += i32::from(mask & DUNGEON != 0);
                    counts.hallow += i32::from(mask & HALLOW != 0);
                    counts.sunflowers += i32::from(mask & SUNFLOWER != 0);
                    counts.meteor += i32::from(mask & METEOR != 0);
                }
            }
        }
    }
    counts
}

pub fn scan_biomes(world: &WorldMap, center: TilePos) -> BiomeScan {
    let world_h = world.height_tiles as i32;
    let counts = count_biome_tiles(world, center);
    let evil_suppression = counts.hallow + counts.sunflowers * 80;
    let corrupt_net = counts.corrupt - evil_suppression;
    let crimson_net = counts.crimson - evil_suppression;
    let hallow_net = counts.hallow - (counts.corrupt + counts.crimson);

    let primary = if world_h >= 600 && center.y >= world_h - 180 {
        BiomeType::Underworld
    } else if counts.dungeon >= 250 {
        BiomeType::Dungeon
    } else if corrupt_net >= 300 || crimson_net >= 300 {
        if corrupt_net >= crimson_net {
            BiomeType::Corruption
        } else {
            BiomeType::Crimson
        }
    } else if hallow_net >= 125 {
        BiomeType::Hallow
    } else if counts.jungle >= 140 {
        BiomeType::Jungle
    } else if counts.snow_ice >= 1500 {
        BiomeType::Snow
    } else if counts.sand >= 1500 {
        BiomeType::Desert
    } else {
        BiomeType::Forest
    };
    BiomeScan {
        primary,
        meteorite: counts.meteor >= 75,
    }
}

/// Housing evil score (`corrupt + crimson - hallow - sunflowers * 40`) in the 169x124 zone.
pub fn housing_evil_score(world: &WorldMap, center: TilePos) -> i32 {
    let counts = count_biome_tiles(world, center);
    (counts.corrupt + counts.crimson) - (counts.hallow + counts.sunflowers * 40)
}

/// Returns true when active, unactuated Tombstones (`>= 7`, mitigated by Sunflowers) form a Graveyard.
pub fn is_graveyard(world: &WorldMap, center: TilePos) -> bool {
    crate::scene_effects::scan_scene_effects(world, center).ecto_mist
}

/// A Meteorite mini-biome coexists with evil biome flags and needs 75 nearby blocks.
pub fn is_meteorite_biome(world: &WorldMap, center: TilePos) -> bool {
    let min_x = (center.x - 84).max(0);
    let max_x = (center.x + 84).min(world.width_tiles as i32 - 1);
    let min_y = (center.y - 62).max(0);
    let max_y = (center.y + 61).min(world.height_tiles as i32 - 1);
    let mut count = 0;
    for cy in min_y / 32..=max_y / 32 {
        for cx in min_x / 32..=max_x / 32 {
            let Some(chunk) = world.get_chunk(terraria_core::coords::ChunkPos::new(cx, cy)) else {
                continue;
            };
            let chunk = chunk.read();
            for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                    let t = chunk.get_tile((x - cx * 32) as usize, (y - cy * 32) as usize);
                    if t.is_active() && t.tile_id == 37 {
                        count += 1;
                        if count >= 75 {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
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
            BiomeType::Hallow => vec![
                (NpcId(120), 40), // Chaos Elemental
                (NpcId(137), 35), // Illuminant Slime
                (NpcId::SKELETON, 25),
            ],
            BiomeType::Dungeon => vec![
                (NpcId(31), 45), // Angry Bones
                (NpcId(32), 30), // Dark Caster
                (NpcId(34), 25), // Cursed Skull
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
                    vec![
                        (NpcId::VULTURE, 50),
                        (NpcId::ANTLION, 40),
                        (NpcId::GREEN_SLIME, 10),
                    ]
                } else {
                    vec![
                        (NpcId::ZOMBIE, 50),
                        (NpcId::DEMON_EYE, 35),
                        (NpcId::ANTLION, 15),
                    ]
                }
            }
            BiomeType::Snow => {
                if daytime {
                    vec![
                        (NpcId::ICE_SLIME, 55),
                        (NpcId::BLUE_SLIME, 35),
                        (NpcId::GREEN_SLIME, 10),
                    ]
                } else {
                    vec![
                        (NpcId::ZOMBIE, 55),
                        (NpcId::DEMON_EYE, 30),
                        (NpcId::ICE_SLIME, 15),
                    ]
                }
            }
            BiomeType::Jungle => {
                if daytime {
                    vec![
                        (NpcId::JUNGLE_BAT, 50),
                        (NpcId::BLUE_SLIME, 30),
                        (NpcId::GREEN_SLIME, 20),
                    ]
                } else {
                    vec![
                        (NpcId::JUNGLE_BAT, 45),
                        (NpcId::ZOMBIE, 35),
                        (NpcId::DEMON_EYE, 20),
                    ]
                }
            }
            BiomeType::Corruption => {
                vec![
                    (NpcId::EATER_OF_SOULS, 60),
                    (NpcId::DEMON_EYE, 25),
                    (NpcId::ZOMBIE, 15),
                ]
            }
            BiomeType::Crimson => {
                vec![
                    (NpcId::CRIMERA, 60),
                    (NpcId::DEMON_EYE, 25),
                    (NpcId::ZOMBIE, 15),
                ]
            }
            BiomeType::Hallow => {
                if daytime {
                    vec![
                        (NpcId(116), 50), // Pixie
                        (NpcId(115), 35), // Unicorn
                        (NpcId::BLUE_SLIME, 15),
                    ]
                } else {
                    vec![
                        (NpcId(122), 50), // Gastropod
                        (NpcId(116), 30), // Pixie
                        (NpcId::ZOMBIE, 20),
                    ]
                }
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

    fn patch(world: &WorldMap, count: i32, ids: &[u16]) {
        for i in 0..count {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = ids[i as usize % ids.len()];
            world.set_tile(TilePos::new(60 + i % 20, 70 + i / 20), tile);
        }
    }

    #[test]
    fn evil_threshold_and_full_scan_rectangle_include_infected_variants() {
        for (ids, expected) in [
            (
                &[23, 24, 25, 32, 112, 163, 398, 400, 661][..],
                BiomeType::Corruption,
            ),
            (
                &[199, 200, 201, 203, 234, 352, 399, 401, 662][..],
                BiomeType::Crimson,
            ),
        ] {
            for edge in [(16, 100), (184, 100), (100, 38), (100, 161)] {
                let world = WorldMap::new(220, 220);
                patch(&world, 299, ids);
                let center = TilePos::new(100, 100);
                assert_eq!(detect_biome(&world, center, 90.0, 150.0), BiomeType::Forest);
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = ids[0];
                world.set_tile(TilePos::new(edge.0, edge.1), tile);
                assert_eq!(detect_biome(&world, center, 90.0, 150.0), expected);
                world.set_tile(TilePos::new(edge.0, edge.1), Tile::EMPTY);
                let outside = TilePos::new(
                    if edge.0 < 100 {
                        edge.0 - 1
                    } else if edge.0 > 100 {
                        edge.0 + 1
                    } else {
                        100
                    },
                    if edge.1 < 100 {
                        edge.1 - 1
                    } else if edge.1 > 100 {
                        edge.1 + 1
                    } else {
                        100
                    },
                );
                world.set_tile(outside, tile);
                assert_eq!(detect_biome(&world, center, 90.0, 150.0), BiomeType::Forest);
            }
        }
    }

    #[test]
    fn sunflower_object_and_hallow_suppress_evil_counts_without_counting_bricks() {
        let world = WorldMap::new(220, 220);
        patch(&world, 380, &[25]);
        for y in 0..4 {
            for x in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 27;
                tile.frame_x = x * 18;
                tile.frame_y = y * 18;
                world.set_tile(TilePos::new(110 + i32::from(x), 110 + i32::from(y)), tile);
            }
        }
        let center = TilePos::new(100, 100);
        assert_eq!(
            detect_biome(&world, center, 90.0, 150.0),
            BiomeType::Corruption
        );
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 117;
        world.set_tile(TilePos::new(120, 120), tile);
        assert_eq!(detect_biome(&world, center, 90.0, 150.0), BiomeType::Forest);
        // Crafted Ebonstone/Crimstone bricks and Crimtane ore are safe building materials.
        let world = WorldMap::new(220, 220);
        patch(&world, 1600, &[152, 478, 204]);
        assert_eq!(detect_biome(&world, center, 90.0, 150.0), BiomeType::Forest);
    }

    #[test]
    fn jungle_requires_vegetation_and_snow_desert_require_1500_tiles() {
        for (ids, threshold, biome) in [
            (&[60, 61, 62, 74][..], 140, BiomeType::Jungle),
            (&[147, 161][..], 1500, BiomeType::Snow),
            (&[53, 396, 397][..], 1500, BiomeType::Desert),
        ] {
            let world = WorldMap::new(220, 220);
            patch(&world, threshold - 1, ids);
            let center = TilePos::new(100, 100);
            assert_eq!(detect_biome(&world, center, 90.0, 150.0), BiomeType::Forest);
            patch(&world, threshold, ids);
            assert_eq!(detect_biome(&world, center, 90.0, 150.0), biome);
        }
        let world = WorldMap::new(220, 220);
        patch(&world, 1600, &[59, 191]);
        assert_eq!(
            detect_biome(&world, TilePos::new(100, 100), 90.0, 150.0),
            BiomeType::Forest
        );
    }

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

    #[test]
    fn test_evil_dominance_sunflower_mitigation_and_actuated_graveyard() {
        let world = WorldMap::new(300, 300);
        let center = TilePos::new(150, 150);

        // 300 Ebonstone + 350 Crimstone -> Crimson wins because 350 > 300
        let mut ebonstone = Tile::EMPTY;
        ebonstone.set_active(true);
        ebonstone.tile_id = 25;
        let mut crimstone = Tile::EMPTY;
        crimstone.set_active(true);
        crimstone.tile_id = 203;
        for i in 0..300 {
            world.set_tile(TilePos::new(100 + (i % 30), 120 + (i / 30)), ebonstone);
        }
        for i in 0..350 {
            world.set_tile(TilePos::new(140 + (i % 35), 120 + (i / 35)), crimstone);
        }
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Crimson);

        // 1 unactuated Sunflower subtracts 80 from evil score, dropping Crimson below 300
        let mut sunflower = Tile::EMPTY;
        sunflower.set_active(true);
        sunflower.tile_id = 27;
        sunflower.frame_x = 0;
        sunflower.frame_y = 0;
        world.set_tile(TilePos::new(150, 150), sunflower);
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Forest);

        // Actuated Sunflower does NOT mitigate evil tiles
        sunflower.set_in_active(true);
        world.set_tile(TilePos::new(150, 150), sunflower);
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Crimson);

        // Graveyard requires >= 28 unactuated Tombstone cells (7 tombstones)
        let mut tomb = Tile::EMPTY;
        tomb.set_active(true);
        tomb.tile_id = 85;
        for i in 0..28 {
            world.set_tile(TilePos::new(110 + i, 160), tomb);
        }
        assert!(is_graveyard(&world, center));
        tomb.set_in_active(true);
        world.set_tile(TilePos::new(110, 160), tomb);
        assert!(!is_graveyard(&world, center));
    }

    #[test]
    fn test_jungle_tile_ids_and_surface_vs_underground_distinction() {
        let world = WorldMap::new(200, 200);
        let center = TilePos::new(100, 100);
        let surface_layer = 100.0;

        // Distribute all 7 Jungle tile IDs across 139 tiles -> threshold not met (Forest)
        let jungle_ids = [60u16, 61, 62, 69, 74, 226, 384];
        for i in 0..139 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = jungle_ids[i % jungle_ids.len()];
            world.set_tile(
                TilePos::new(80 + (i as i32 % 20), 80 + (i as i32 / 20)),
                tile,
            );
        }
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Forest);
        assert_eq!(
            detect_jungle_zone(&world, center, surface_layer),
            JungleZone::None
        );
        assert!(!is_underground_jungle(&world, center, surface_layer));
        assert!(!is_surface_jungle(&world, center, surface_layer));

        // Add 140th Jungle tile (e.g. 384 Living Mahogany Leaves) -> Jungle active!
        let mut leaf = Tile::EMPTY;
        leaf.set_active(true);
        leaf.tile_id = 384;
        world.set_tile(TilePos::new(99, 99), leaf);

        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Jungle);

        // At center.y = 100, center.y >= surface_layer (100.0) -> Underground Jungle
        assert_eq!(
            detect_jungle_zone(&world, center, surface_layer),
            JungleZone::Underground
        );
        assert!(is_underground_jungle(&world, center, surface_layer));
        assert!(!is_surface_jungle(&world, center, surface_layer));

        // Above surface_layer (e.g. surface_layer = 150.0, center.y = 100 < 150.0) -> Surface Jungle
        assert_eq!(
            detect_jungle_zone(&world, center, 150.0),
            JungleZone::Surface
        );
        assert!(is_surface_jungle(&world, center, 150.0));
        assert!(!is_underground_jungle(&world, center, 150.0));

        // Also verify BiomeScan methods directly
        let scan = scan_biomes(&world, center);
        assert_eq!(scan.jungle_zone(center, 100.0), JungleZone::Underground);
        assert_eq!(scan.jungle_zone(center, 150.0), JungleZone::Surface);
    }

    #[test]
    fn test_hallow_tile_biome_mask() {
        for &id in &[109u16, 110, 113, 115, 116, 117, 164, 402, 403, 492] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = id;
            let mask = tile_biome_mask(&tile);
            assert!(
                mask & HALLOW != 0,
                "Tile id {} should have HALLOW mask bit set",
                id
            );
        }
        // Also verify Ebonsand (112) has CORRUPTION mask bit set
        let mut ebonsand = Tile::EMPTY;
        ebonsand.set_active(true);
        ebonsand.tile_id = 112;
        assert!(tile_biome_mask(&ebonsand) & CORRUPTION != 0);
    }

    #[test]
    fn test_hallow_threshold_and_1_to_1_cancellation() {
        let world = WorldMap::new(220, 220);
        let center = TilePos::new(100, 100);

        // 124 Hallow tiles (117 Pearlstone) -> Below threshold (125) -> Forest
        patch(&world, 124, &[117]);
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Forest);

        // 125 Hallow tiles -> Meets threshold -> Hallow active
        let mut pearlstone = Tile::EMPTY;
        pearlstone.set_active(true);
        pearlstone.tile_id = 117;
        world.set_tile(TilePos::new(99, 99), pearlstone);
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Hallow);

        // Adding 1 Ebonstone cancels 1 Hallow tile (1:1): hallow_net = 125 - 1 = 124 < 125 -> Forest
        let mut ebonstone = Tile::EMPTY;
        ebonstone.set_active(true);
        ebonstone.tile_id = 25;
        world.set_tile(TilePos::new(101, 101), ebonstone);
        assert_eq!(scan_biomes(&world, center).primary, BiomeType::Forest);

        // Verify Hallow suppresses Evil 1:1:
        // World with 300 Ebonstone alone is Corruption
        let world2 = WorldMap::new(220, 220);
        patch(&world2, 300, &[25]);
        assert_eq!(scan_biomes(&world2, center).primary, BiomeType::Corruption);

        // Adding 50 Hallow tiles suppresses 50 Evil tiles: corrupt_net = 300 - 50 = 250 < 300 -> Forest
        for i in 0..50 {
            world2.set_tile(TilePos::new(120 + (i % 10), 120 + (i / 10)), pearlstone);
        }
        assert_eq!(scan_biomes(&world2, center).primary, BiomeType::Forest);

        // Adding 50 more Ebonstone brings corrupt_net back to 350 - 50 = 300 -> Corruption
        for i in 0..50 {
            world2.set_tile(TilePos::new(140 + (i % 10), 140 + (i / 10)), ebonstone);
        }
        assert_eq!(scan_biomes(&world2, center).primary, BiomeType::Corruption);
    }

    #[test]
    fn test_is_underworld_helper_and_scan() {
        let world = WorldMap::new(200, 1200);

        // Underworld threshold for 1200 height is 1200 - 180 = 1020
        assert!(!is_underworld(&world, TilePos::new(100, 1019)));
        assert!(is_underworld(&world, TilePos::new(100, 1020)));
        assert!(is_underworld(&world, TilePos::new(100, 1150)));

        let scan = scan_biomes(&world, TilePos::new(100, 1050));
        assert_eq!(scan.primary, BiomeType::Underworld);
        assert!(scan.is_underworld());

        // Worlds with height < 600 do not have Underworld
        let small_world = WorldMap::new(200, 500);
        assert!(!is_underworld(&small_world, TilePos::new(100, 450)));
    }

    #[test]
    fn test_hallow_spawn_pool_entries() {
        let underground = get_biome_spawn_pool(BiomeType::Hallow, WorldLayer::Underground, true);
        assert!(underground.iter().any(|&(id, _)| id == NpcId(120))); // Chaos Elemental
        assert!(underground.iter().any(|&(id, _)| id == NpcId(137))); // Illuminant Slime

        let surface_day = get_biome_spawn_pool(BiomeType::Hallow, WorldLayer::Surface, true);
        assert!(surface_day.iter().any(|&(id, _)| id == NpcId(116))); // Pixie
        assert!(surface_day.iter().any(|&(id, _)| id == NpcId(115))); // Unicorn

        let surface_night = get_biome_spawn_pool(BiomeType::Hallow, WorldLayer::Surface, false);
        assert!(surface_night.iter().any(|&(id, _)| id == NpcId(122))); // Gastropod
    }
}
