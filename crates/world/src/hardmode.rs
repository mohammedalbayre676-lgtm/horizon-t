//! Hardmode world transformation and V-strip generation.
//!
//! Upon entering Hardmode (e.g. defeating the Wall of Flesh), two massive diagonal
//! strips of infected terrain project upward from the Underworld to the surface
//! in a "V" shape:
//! - One strip of The Hallow (Pearlstone 117, Pink Ice 164, Pearlsand 116, Hallowed Grass 109).
//! - One strip of World Evil (Corruption: Ebonstone 25, Purple Ice 163, Ebonsand 112, Corrupt Grass 23,
//!   or Crimson: Crimstone 203, Red Ice 200, Crimsand 234, Crimson Grass 199).
//!
//! The transformation is chunk-batched and locks each affected chunk once, flagging
//! `ChunkDirtyFlags::ALL` to trigger meshing and lighting recalculation without
//! lock thrashing.

use crate::chunk::ChunkDirtyFlags;
use crate::world_map::WorldMap;
use terraria_core::prelude::{ChunkPos, TileId, TilePos, CHUNK_SIZE};

/// Triggers the Hardmode diagonal V-strip transformation on the supplied `world`.
///
/// Converts convertible blocks (Stone 1, Ice 161, Sand 53, Grass 2, and Evil Jungle Grass 60)
/// in two wide diagonal strips extending from the Underworld up to the surface.
///
/// - `crimson`: If true, the evil strip converts to Crimson; otherwise Corruption.
/// - `seed`: Determines which side receives Hallow vs World Evil (`seed % 2 == 0` puts Hallow on left).
///
/// Returns the total number of tiles transformed.
pub fn trigger_hardmode_v_strip(world: &mut WorldMap, crimson: bool, seed: u64) -> usize {
    trigger_hardmode_v_strip_shared(world, crimson, seed, None)
}

/// Shared-reference Hardmode diagonal V-strip transformation using internal chunk `RwLock`s.
///
/// When `safe_spawn_x` is provided, tiles within 24 tiles horizontally of `safe_spawn_x`
/// are excluded so the player's spawn base remains intact alongside chests and altars.
pub fn trigger_hardmode_v_strip_shared(
    world: &WorldMap,
    crimson: bool,
    seed: u64,
    safe_spawn_x: Option<i32>,
) -> usize {
    let width = world.width_tiles as i32;
    let height = world.height_tiles as i32;
    if width < 64 || height < 64 {
        return 0;
    }

    let origin_x = width / 2;
    // Underworld layer starts at height - 180 in standard worlds (height >= 600)
    let origin_y = if height >= 600 {
        height - 180
    } else {
        (height * 3) / 4
    };

    // Horizontal spread from center at the surface (y = 0)
    let spread = (width as f64) * 0.35;

    // Strip radius: ~12 tiles on standard worlds (total band width ~24 tiles)
    let base_radius: f64 = if width >= 800 {
        12.0
    } else {
        (width as f64 * 0.03).clamp(4.0, 12.0)
    };

    // Deterministic side selection based on seed
    let hallow_on_left = seed.is_multiple_of(2);

    let mut total_converted = 0;

    for cy in 0..world.height_chunks as i32 {
        let chunk_min_y = cy * 32;
        let chunk_max_y = (cy * 32 + 31).min(height - 1);

        // Entire chunk is below the V origin
        if chunk_min_y > origin_y {
            continue;
        }

        // Bounding box of strips across this chunk's vertical span
        let prog_top =
            ((origin_y - chunk_min_y.max(0)) as f64 / origin_y.max(1) as f64).clamp(0.0, 1.0);
        let prog_bot =
            ((origin_y - chunk_max_y.max(0)) as f64 / origin_y.max(1) as f64).clamp(0.0, 1.0);

        let left_x_top = origin_x as f64 - prog_top * spread;
        let left_x_bot = origin_x as f64 - prog_bot * spread;
        let min_left_x = left_x_top.min(left_x_bot) - base_radius - 2.0;
        let max_left_x = left_x_top.max(left_x_bot) + base_radius + 2.0;

        let right_x_top = origin_x as f64 + prog_top * spread;
        let right_x_bot = origin_x as f64 + prog_bot * spread;
        let min_right_x = right_x_top.min(right_x_bot) - base_radius - 2.0;
        let max_right_x = right_x_top.max(right_x_bot) + base_radius + 2.0;

        for cx in 0..world.width_chunks as i32 {
            let chunk_min_x = (cx * 32) as f64;
            let chunk_max_x = (cx * 32 + 31) as f64;

            let overlaps_left = chunk_max_x >= min_left_x && chunk_min_x <= max_left_x;
            let overlaps_right = chunk_max_x >= min_right_x && chunk_min_x <= max_right_x;

            if !overlaps_left && !overlaps_right {
                continue;
            }

            let Some(chunk_arc) = world.get_chunk(ChunkPos::new(cx, cy)) else {
                continue;
            };

            let mut chunk = chunk_arc.write();
            let mut chunk_modified = false;

            for ly in 0..CHUNK_SIZE {
                let world_y = cy * 32 + ly as i32;
                if world_y < 0 || world_y >= height || world_y > origin_y {
                    continue;
                }

                let progress =
                    ((origin_y - world_y) as f64 / origin_y.max(1) as f64).clamp(0.0, 1.0);
                let left_center_x = origin_x as f64 - progress * spread;
                let right_center_x = origin_x as f64 + progress * spread;

                for lx in 0..CHUNK_SIZE {
                    let world_x = cx * 32 + lx as i32;
                    if world_x < 0 || world_x >= width {
                        continue;
                    }
                    if safe_spawn_x.is_some_and(|spawn_x| (world_x - spawn_x).abs() <= 24) {
                        continue;
                    }

                    let dist_left = (world_x as f64 - left_center_x).abs();
                    let dist_right = (world_x as f64 - right_center_x).abs();

                    let in_left = dist_left <= base_radius;
                    let in_right = dist_right <= base_radius;

                    if !in_left && !in_right {
                        continue;
                    }

                    let is_hallow = if in_left && in_right {
                        if dist_left <= dist_right {
                            hallow_on_left
                        } else {
                            !hallow_on_left
                        }
                    } else if in_left {
                        hallow_on_left
                    } else {
                        !hallow_on_left
                    };

                    let current = *chunk.get_tile(lx, ly);
                    if !current.is_active() {
                        continue;
                    }

                    let new_id = if is_hallow {
                        match current.tile_id {
                            1 => Some(117),   // Stone -> Pearlstone
                            161 => Some(164), // Ice -> Pink Ice
                            53 => Some(116),  // Sand -> Pearlsand (112 is Ebonsand)
                            2 => Some(109),   // Grass -> Hallowed Grass
                            _ => None,
                        }
                    } else if crimson {
                        match current.tile_id {
                            1 => Some(203),   // Stone -> Crimstone
                            161 => Some(200), // Ice -> Red Ice
                            53 => Some(234),  // Sand -> Crimsand
                            2 => Some(199),   // Grass -> Crimson Grass
                            60 => Some(662),  // Jungle Grass -> Crimson Jungle Grass
                            _ => None,
                        }
                    } else {
                        match current.tile_id {
                            1 => Some(25),    // Stone -> Ebonstone
                            161 => Some(163), // Ice -> Purple Ice
                            53 => Some(112),  // Sand -> Ebonsand
                            2 => Some(23),    // Grass -> Corrupt Grass
                            60 => Some(661),  // Jungle Grass -> Corrupt Jungle Grass
                            _ => None,
                        }
                    };

                    if let Some(id) = new_id {
                        let tile = chunk.get_tile_mut(lx, ly);
                        tile.tile_id = id;
                        tile.frame_x = -1;
                        tile.frame_y = -1;
                        chunk_modified = true;
                        total_converted += 1;
                    }
                }
            }

            if chunk_modified {
                chunk.dirty = ChunkDirtyFlags::ALL;
            }
        }
    }

    total_converted
}

/// Spawns veins of Hardmode ore across the world map when an altar is smashed.
///
/// Converts Stone blocks (`TileId(1)`) into the specified `ore_tile` in clusters.
/// - `tier`: 1 for Cobalt/Palladium, 2 for Mythril/Orichalcum, 3 for Adamantite/Titanium.
/// - `altar_count`: Total number of altars smashed so far (including this one).
///   Subsequent smashes produce diminishing ore returns: `veins / ((altar_count - 1) / 3 + 1)`.
/// - `seed`: PRNG seed for deterministic vein placement.
///
/// Returns the total number of ore blocks placed.
pub fn spawn_altar_ore_veins(
    world: &mut WorldMap,
    ore_tile: TileId,
    tier: u8,
    altar_count: u32,
    seed: u64,
) -> usize {
    spawn_altar_ore_veins_shared(world, ore_tile, tier, altar_count, seed)
}

/// Shared-reference Hardmode altar ore vein spawner using internal chunk `RwLock`s.
pub fn spawn_altar_ore_veins_shared(
    world: &WorldMap,
    ore_tile: TileId,
    tier: u8,
    altar_count: u32,
    seed: u64,
) -> usize {
    let width = world.width_tiles as i32;
    let height = world.height_tiles as i32;
    if width < 8 || height < 8 {
        return 0;
    }

    let surface_y = (height * 3) / 10;
    let cavern_y = (height * 5) / 10;
    let underworld_y = if height >= 600 {
        height - 180
    } else {
        (height * 4) / 5
    };

    let (min_y, max_y) = match tier {
        1 => (surface_y, underworld_y),
        2 => (cavern_y, underworld_y),
        _ => ((cavern_y + underworld_y) / 2, underworld_y),
    };

    let min_y = min_y.clamp(1, height.saturating_sub(2));
    let max_y = max_y.clamp(min_y + 1, height.saturating_sub(1));

    let base_veins = ((width as f64) * 0.05).clamp(4.0, 160.0) as usize;
    let tier_base = match tier {
        1 => base_veins,
        2 => (base_veins * 3) / 4,
        _ => (base_veins * 2) / 3,
    };

    let divisor = ((altar_count.saturating_sub(1)) / 3 + 1) as usize;
    let num_veins = (tier_base / divisor).max(1);

    let base_cluster_size = match tier {
        1 => 7,
        2 => 6,
        _ => 5,
    };

    let mut rng_state = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut next_u64 = || {
        rng_state = rng_state.wrapping_add(0xbf58_476d_1ce4_e5b9);
        let mut z = rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };

    let y_span = (max_y - min_y).max(1) as u64;
    let x_span = (width - 8).max(1) as u64;

    let mut total_placed = 0;

    for _ in 0..num_veins {
        for _attempt in 0..8 {
            let cx = 4 + (next_u64() % x_span) as i32;
            let cy = min_y + (next_u64() % y_span) as i32;

            let mut placed_in_vein = 0;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    if placed_in_vein >= base_cluster_size {
                        break;
                    }
                    let p = TilePos::new(cx + dx, cy + dy);
                    if let Some(mut tile) = world.get_tile(p) {
                        if tile.is_active() && tile.tile_id == 1 {
                            tile.tile_id = ore_tile.0;
                            tile.frame_x = -1;
                            tile.frame_y = -1;
                            world.set_tile(p, tile);
                            total_placed += 1;
                            placed_in_vein += 1;
                        }
                    }
                }
            }
            if placed_in_vein > 0 {
                break;
            }
        }
    }

    total_placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;
    use terraria_core::prelude::TilePos;

    #[test]
    fn test_hardmode_v_strip_converts_corruption_and_preserves_special_objects() {
        let mut world = WorldMap::new(200, 200);

        // Fill world with dirt (0) and some stone (1), ice (161), sand (53), grass (2)
        // Along the left V strip: at y = 50, progress = (150 - 50)/150 = 2/3.
        // left_center_x = 100 - (2/3) * 70 = 53.3
        let hallow_stone_pos = TilePos::new(53, 50);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        world.set_tile(hallow_stone_pos, stone);

        let hallow_ice_pos = TilePos::new(54, 50);
        let mut ice = Tile::EMPTY;
        ice.set_active(true);
        ice.tile_id = 161;
        world.set_tile(hallow_ice_pos, ice);

        let hallow_sand_pos = TilePos::new(52, 50);
        let mut sand = Tile::EMPTY;
        sand.set_active(true);
        sand.tile_id = 53;
        world.set_tile(hallow_sand_pos, sand);

        let hallow_grass_pos = TilePos::new(53, 51);
        let mut grass = Tile::EMPTY;
        grass.set_active(true);
        grass.tile_id = 2;
        world.set_tile(hallow_grass_pos, grass);

        // Right V strip: right_center_x = 100 + (2/3) * 70 = 146.7
        let evil_stone_pos = TilePos::new(147, 50);
        world.set_tile(evil_stone_pos, stone);

        let evil_ice_pos = TilePos::new(146, 50);
        world.set_tile(evil_ice_pos, ice);

        let evil_sand_pos = TilePos::new(148, 50);
        world.set_tile(evil_sand_pos, sand);

        let evil_grass_pos = TilePos::new(147, 51);
        world.set_tile(evil_grass_pos, grass);

        // Protected objects inside the right strip: Chest (21) and Demon Altar (26)
        let chest_pos = TilePos::new(147, 52);
        let mut chest = Tile::EMPTY;
        chest.set_active(true);
        chest.tile_id = 21;
        world.set_tile(chest_pos, chest);

        let altar_pos = TilePos::new(147, 53);
        let mut altar = Tile::EMPTY;
        altar.set_active(true);
        altar.tile_id = 26;
        world.set_tile(altar_pos, altar);

        // seed = 0 -> seed % 2 == 0 -> Hallow on left, Corruption on right
        let converted = trigger_hardmode_v_strip(&mut world, false, 0);
        assert!(
            converted >= 8,
            "Expected at least 8 convertible tiles to transform, got {}",
            converted
        );

        // Verify Hallow side
        assert_eq!(world.get_tile(hallow_stone_pos).unwrap().tile_id, 117); // Pearlstone
        assert_eq!(world.get_tile(hallow_ice_pos).unwrap().tile_id, 164); // Pink Ice
        assert_eq!(world.get_tile(hallow_sand_pos).unwrap().tile_id, 116); // Pearlsand
        assert_eq!(world.get_tile(hallow_grass_pos).unwrap().tile_id, 109); // Hallowed Grass

        // Verify Corruption side
        assert_eq!(world.get_tile(evil_stone_pos).unwrap().tile_id, 25); // Ebonstone
        assert_eq!(world.get_tile(evil_ice_pos).unwrap().tile_id, 163); // Purple Ice
        assert_eq!(world.get_tile(evil_sand_pos).unwrap().tile_id, 112); // Ebonsand
        assert_eq!(world.get_tile(evil_grass_pos).unwrap().tile_id, 23); // Corrupt Grass

        // Verify protected objects are preserved!
        assert_eq!(world.get_tile(chest_pos).unwrap().tile_id, 21);
        assert_eq!(world.get_tile(altar_pos).unwrap().tile_id, 26);
    }

    #[test]
    fn test_hardmode_v_strip_converts_crimson_and_jungle_grass() {
        let mut world = WorldMap::new(200, 200);

        // seed = 1 -> seed % 2 == 1 -> Crimson on left, Hallow on right
        let left_pos = TilePos::new(53, 50);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        world.set_tile(left_pos, stone);

        let left_ice_pos = TilePos::new(54, 50);
        let mut ice = Tile::EMPTY;
        ice.set_active(true);
        ice.tile_id = 161;
        world.set_tile(left_ice_pos, ice);

        let left_sand_pos = TilePos::new(52, 50);
        let mut sand = Tile::EMPTY;
        sand.set_active(true);
        sand.tile_id = 53;
        world.set_tile(left_sand_pos, sand);

        let left_grass_pos = TilePos::new(53, 51);
        let mut grass = Tile::EMPTY;
        grass.set_active(true);
        grass.tile_id = 2;
        world.set_tile(left_grass_pos, grass);

        let left_jungle_pos = TilePos::new(53, 52);
        let mut jungle = Tile::EMPTY;
        jungle.set_active(true);
        jungle.tile_id = 60;
        world.set_tile(left_jungle_pos, jungle);

        // Right side (Hallow)
        let right_pos = TilePos::new(147, 50);
        world.set_tile(right_pos, stone);

        let right_jungle_pos = TilePos::new(147, 51);
        world.set_tile(right_jungle_pos, jungle);

        let converted = trigger_hardmode_v_strip(&mut world, true, 1);
        assert!(converted >= 6);

        // Left side is Crimson
        assert_eq!(world.get_tile(left_pos).unwrap().tile_id, 203); // Crimstone
        assert_eq!(world.get_tile(left_ice_pos).unwrap().tile_id, 200); // Red Ice
        assert_eq!(world.get_tile(left_sand_pos).unwrap().tile_id, 234); // Crimsand
        assert_eq!(world.get_tile(left_grass_pos).unwrap().tile_id, 199); // Crimson Grass
        assert_eq!(world.get_tile(left_jungle_pos).unwrap().tile_id, 662); // Crimson Jungle Grass

        // Right side is Hallow: Stone converted to Pearlstone, but Jungle Grass is NOT converted by Hallow
        assert_eq!(world.get_tile(right_pos).unwrap().tile_id, 117); // Pearlstone
        assert_eq!(world.get_tile(right_jungle_pos).unwrap().tile_id, 60); // Untouched!
    }

    #[test]
    fn test_seed_alternates_left_right() {
        let mut world1 = WorldMap::new(200, 200);
        let mut world2 = WorldMap::new(200, 200);

        let left_pos = TilePos::new(53, 50);
        let right_pos = TilePos::new(147, 50);

        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;

        world1.set_tile(left_pos, stone);
        world1.set_tile(right_pos, stone);
        world2.set_tile(left_pos, stone);
        world2.set_tile(right_pos, stone);

        // Seed 0: Left = Hallow (117), Right = Corruption (25)
        trigger_hardmode_v_strip(&mut world1, false, 0);
        assert_eq!(world1.get_tile(left_pos).unwrap().tile_id, 117);
        assert_eq!(world1.get_tile(right_pos).unwrap().tile_id, 25);

        // Seed 1: Left = Corruption (25), Right = Hallow (117)
        trigger_hardmode_v_strip(&mut world2, false, 1);
        assert_eq!(world2.get_tile(left_pos).unwrap().tile_id, 25);
        assert_eq!(world2.get_tile(right_pos).unwrap().tile_id, 117);
    }
    #[test]
    fn hallow_sand_uses_pearlsand_and_preserves_background_data() {
        let mut world = WorldMap::new(200, 200);
        let pos = TilePos::new(53, 50);
        let mut sand = Tile::EMPTY;
        sand.set_active(true);
        sand.tile_id = 53;
        sand.wall_id = 4;
        sand.wall_color = 7;
        sand.wire_flags = 15;
        sand._padding[0] = 0x14;
        world.set_tile(pos, sand);
        trigger_hardmode_v_strip(&mut world, false, 0);
        let converted = world.get_tile(pos).unwrap();
        assert_eq!(converted.tile_id, 116);
        assert_eq!(
            (
                converted.wall_id,
                converted.wall_color,
                converted.wire_flags,
                converted._padding[0]
            ),
            (4, 7, 15, 0x14)
        );
    }

    #[test]
    fn test_spawn_altar_ore_veins_depth_and_diminishing_returns() {
        let mut world1 = WorldMap::new(100, 100);
        let mut world2 = WorldMap::new(100, 100);

        // Fill y = 20..90 with Stone (Tile 1)
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;

        for y in 20..90 {
            for x in 0..100 {
                let p = TilePos::new(x, y);
                world1.set_tile(p, stone);
                world2.set_tile(p, stone);
            }
        }

        // Tier 1 Cobalt (107) on 1st altar smash (altar_count = 1)
        let placed1 = spawn_altar_ore_veins(&mut world1, TileId(107), 1, 1, 12345);
        assert!(placed1 > 0, "Expected Cobalt ore to be placed");

        // Verify placed tiles are Cobalt and in bounds
        let mut found_cobalt = 0;
        for y in 0..100 {
            for x in 0..100 {
                if let Some(t) = world1.get_tile(TilePos::new(x, y)) {
                    if t.is_active() && t.tile_id == 107 {
                        found_cobalt += 1;
                        // Tier 1 range for 100 height is y = 30..80
                        assert!(
                            (30..=80).contains(&y),
                            "Cobalt placed outside depth range: y={}",
                            y
                        );
                    }
                }
            }
        }
        assert_eq!(found_cobalt, placed1);

        // Tier 1 on 4th altar smash (altar_count = 4) -> Diminishing returns (divisor = 2)
        let placed4 = spawn_altar_ore_veins(&mut world2, TileId(107), 1, 4, 12345);
        assert!(placed4 > 0);
        assert!(
            placed4 < placed1,
            "4th altar smash must place fewer veins than 1st (placed4={}, placed1={})",
            placed4,
            placed1
        );
    }

    #[test]
    fn test_spawn_altar_ore_veins_higher_tiers_spawn_deeper() {
        let mut world_tier1 = WorldMap::new(100, 100);
        let mut world_tier3 = WorldMap::new(100, 100);

        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;

        for y in 10..95 {
            for x in 0..100 {
                let p = TilePos::new(x, y);
                world_tier1.set_tile(p, stone);
                world_tier3.set_tile(p, stone);
            }
        }

        // Tier 1 Cobalt (107) vs Tier 3 Adamantite (111)
        spawn_altar_ore_veins(&mut world_tier1, TileId(107), 1, 1, 999);
        spawn_altar_ore_veins(&mut world_tier3, TileId(111), 3, 3, 999);

        // Collect min_y of generated ores
        let mut min_y_tier1 = 100;
        let mut min_y_tier3 = 100;

        for y in 0..100 {
            for x in 0..100 {
                if let Some(t) = world_tier1.get_tile(TilePos::new(x, y)) {
                    if t.is_active() && t.tile_id == 107 {
                        min_y_tier1 = min_y_tier1.min(y);
                    }
                }
                if let Some(t) = world_tier3.get_tile(TilePos::new(x, y)) {
                    if t.is_active() && t.tile_id == 111 {
                        min_y_tier3 = min_y_tier3.min(y);
                    }
                }
            }
        }

        // Tier 3 Adamantite must have a strictly deeper minimum spawn depth than Tier 1
        assert!(
            min_y_tier3 > min_y_tier1,
            "Tier 3 min y ({}) must be deeper than Tier 1 min y ({})",
            min_y_tier3,
            min_y_tier1
        );
    }

    #[test]
    fn test_trigger_hardmode_v_strip_shared_protects_spawn_band() {
        let world = WorldMap::new(200, 200);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;

        // Place stone across the V origin near spawn_x = 100 and further out along both arms.
        // At y = 140, left_center_x ~ 95.3 and right_center_x ~ 104.7 (both inside 100 +/- 24).
        let spawn_stone = TilePos::new(100, 140);
        let spawn_edge_stone = TilePos::new(124, 100);
        let hallow_stone = TilePos::new(53, 50);
        let evil_stone = TilePos::new(147, 50);
        for pos in [spawn_stone, spawn_edge_stone, hallow_stone, evil_stone] {
            world.set_tile(pos, stone);
        }

        let converted = trigger_hardmode_v_strip_shared(&world, false, 0, Some(100));
        assert_eq!(converted, 2);
        assert_eq!(world.get_tile(spawn_stone).unwrap().tile_id, 1);
        assert_eq!(world.get_tile(spawn_edge_stone).unwrap().tile_id, 1);
        assert_eq!(world.get_tile(hallow_stone).unwrap().tile_id, 117);
        assert_eq!(world.get_tile(evil_stone).unwrap().tile_id, 25);
    }

    #[test]
    fn test_spawn_altar_ore_veins_shared_works_on_shared_ref() {
        let world = WorldMap::new(100, 100);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for y in 20..90 {
            for x in 0..100 {
                world.set_tile(TilePos::new(x, y), stone);
            }
        }

        let placed = spawn_altar_ore_veins_shared(&world, TileId(221), 1, 1, 777);
        assert!(placed > 0);
        let counted = (0..100)
            .flat_map(|y| (0..100).map(move |x| TilePos::new(x, y)))
            .filter(|&p| {
                world
                    .get_tile(p)
                    .is_some_and(|t| t.is_active() && t.tile_id == 221)
            })
            .count();
        assert_eq!(counted, placed);
    }
}
