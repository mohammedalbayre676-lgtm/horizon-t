//! Pre-Hardmode evil ground pools; selection is separate from spawn scheduling.
use terraria_core::prelude::NpcId;
use terraria_world::biome::BiomeType;

pub(crate) fn evil_ground_pool(
    tile: u16,
    wall: u16,
    biome: BiomeType,
    remix: bool,
    roll: u64,
) -> Option<NpcId> {
    let corrupt = matches!(tile, 23 | 25 | 112 | 163 | 398 | 400 | 661)
        || (tile == 22 && biome == BiomeType::Corruption)
        || (tile == 474 && remix);
    if corrupt {
        return Some(NpcId::EATER_OF_SOULS);
    }
    let crimson = matches!(tile, 199 | 200 | 203 | 234 | 399 | 401 | 662)
        || (tile == 204 && biome == BiomeType::Crimson)
        || (tile == 195 && remix);
    crimson.then(|| {
        // Crawler is checked first (1/8, or 25/32 with a background wall),
        // then Face Monster has half of the remaining probability.
        let (total, crawler, face) = if wall == 0 { (16, 2, 9) } else { (64, 50, 57) };
        match roll % total {
            n if n < crawler => NpcId::BLOOD_CRAWLER,
            n if n < face => NpcId::FACE_MONSTER,
            _ => NpcId::CRIMERA,
        }
    })
}

pub(crate) fn devourer_roll(remix: bool, below_surface: bool, roll: u64) -> bool {
    roll.is_multiple_of(if remix && below_surface { 25 } else { 65 })
}

pub(crate) fn flyer_variant(kind: NpcId, roll: u64) -> NpcId {
    // Sequential 1/3 Little, then 1/3 Big if Little failed: 3:2:4 outcomes.
    match (kind.0, roll % 9) {
        (6, 0..=2) => NpcId(-11),
        (6, 3..=4) => NpcId(-12),
        (173, 0..=2) => NpcId(-22),
        (173, 3..=4) => NpcId(-23),
        _ => kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::EntityManager;
    use terraria_core::prelude::{TilePos, WorldPos};
    use terraria_world::prelude::{Tile, TileRegistry, WorldMap};

    #[test]
    fn foreground_tiles_select_pools_without_requiring_a_complete_player_biome() {
        for tile in [23, 25, 112, 163, 398, 400, 661] {
            for biome in [BiomeType::Forest, BiomeType::Crimson] {
                assert_eq!(evil_ground_pool(tile, 0, biome, false, 15), Some(NpcId(6)));
            }
        }
        for tile in [199, 200, 203, 234, 399, 401, 662] {
            assert_eq!(
                evil_ground_pool(tile, 0, BiomeType::Forest, false, 15),
                Some(NpcId(173))
            );
        }
        for (tile, biome, expected) in [
            (22, BiomeType::Corruption, 6),
            (204, BiomeType::Crimson, 173),
        ] {
            assert_eq!(
                evil_ground_pool(tile, 0, biome, false, 15),
                Some(NpcId(expected))
            );
            assert_eq!(
                evil_ground_pool(tile, 0, BiomeType::Forest, false, 15),
                None
            );
        }
        for (tile, expected) in [(474, 6), (195, 173)] {
            assert_eq!(
                evil_ground_pool(tile, 0, BiomeType::Forest, true, 15),
                Some(NpcId(expected))
            );
            assert_eq!(
                evil_ground_pool(tile, 0, BiomeType::Forest, false, 15),
                None
            );
        }
        for tile in [1, 2] {
            for biome in [BiomeType::Corruption, BiomeType::Crimson] {
                assert_eq!(evil_ground_pool(tile, 0, biome, false, 0), None);
            }
        }
    }

    #[test]
    fn wall_crawlers_and_flyer_variants_preserve_sequential_probability_weights() {
        for (wall, total, expected) in [(0, 16, [2, 7, 7]), (1, 64, [50, 7, 7])] {
            let mut counts = [0; 3];
            for roll in 0..total {
                match evil_ground_pool(203, wall, BiomeType::Forest, false, roll)
                    .unwrap()
                    .0
                {
                    239 => counts[0] += 1,
                    181 => counts[1] += 1,
                    173 => counts[2] += 1,
                    _ => panic!("Unexpected pre-Hardmode Crimson enemy"),
                }
            }
            assert_eq!(counts, expected);
        }
        for (base, small, big) in [(6, -11, -12), (173, -22, -23)] {
            let mut counts = [0; 3];
            for roll in 0..9 {
                let kind = flyer_variant(NpcId(base), roll).0;
                counts[if kind == small {
                    0
                } else if kind == big {
                    1
                } else {
                    2
                }] += 1;
            }
            assert_eq!(counts, [3, 2, 4]);
        }
    }

    #[test]
    fn devourer_attempts_are_not_underground_only_and_remix_changes_the_below_surface_chance() {
        for (remix, below, denominator) in [
            (false, false, 65),
            (false, true, 65),
            (true, false, 65),
            (true, true, 25),
        ] {
            let count = (0..325)
                .filter(|roll| devourer_roll(remix, below, *roll))
                .count();
            assert_eq!(count, (325 / denominator) as usize);
        }
    }

    #[test]
    fn actual_spawn_checks_use_single_row_pools_in_forest_and_do_not_treat_stone_as_evil_ground() {
        for (ground, evil) in [
            (23, true),
            (398, true),
            (400, true),
            (203, true),
            (399, true),
            (401, true),
            (1, false),
        ] {
            let world = WorldMap::new(200, 100);
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = ground;
            for x in 0..200 {
                world.set_tile(TilePos::new(x, 31), tile);
            }
            let player = WorldPos::new(100.0 * 16.0, 30.0 * 16.0);
            assert_eq!(
                terraria_world::biome::detect_biome(&world, player.to_tile_pos(), 80.0, 90.0),
                BiomeType::Forest
            );
            for cycle in 1..=8 {
                let mut manager = EntityManager::new();
                manager.spawn_seed = cycle as u64;
                for tick in 1..=2048 {
                    manager.check_spawns_layer(
                        &world,
                        &TileRegistry::new(),
                        player,
                        true,
                        tick,
                        80,
                    );
                    if !manager.npcs.is_empty() {
                        break;
                    }
                }
                let kind = manager
                    .npcs
                    .first()
                    .expect("Valid ground must permit a spawn")
                    .npc_type
                    .0;
                assert_eq!(matches!(kind, 6 | 173 | 181 | 239), evil);
            }
        }
    }

    #[test]
    fn safe_walls_at_the_selected_spawn_cell_block_enemies_while_unsafe_walls_do_not() {
        for (wall, blocked) in [
            (1, true),
            (4, true),
            (16, true),
            (60, true),
            (106, true),
            (246, true),
            (315, true),
            (3, false),
            (7, false),
            (83, false),
            (244, false),
            (350, false),
        ] {
            let world = WorldMap::new(200, 100);
            for x in 0..200 {
                for y in 15..=31 {
                    let mut tile = Tile::EMPTY;
                    tile.wall_id = wall;
                    if y == 31 {
                        tile.set_active(true);
                        tile.tile_id = 1;
                    }
                    world.set_tile(TilePos::new(x, y), tile);
                }
            }
            let mut manager = EntityManager::new();
            for tick in 1..=2048 {
                manager.check_spawns_layer(
                    &world,
                    &TileRegistry::new(),
                    WorldPos::new(1600.0, 480.0),
                    true,
                    tick,
                    80,
                );
                if !manager.npcs.is_empty() {
                    break;
                }
            }
            assert_eq!(manager.npcs.is_empty(), blocked, "Wall {wall}");
        }
    }
}
