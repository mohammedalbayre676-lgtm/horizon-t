//! Independent placed scene effects; a held Shadow Candle is handled by the player.
use crate::world_map::WorldMap;
use terraria_core::prelude::{ChunkPos, TilePos};

/// Liquid surfaces use the same pixel geometry as the arrow extinguishing path.
pub fn touches_liquid(world: &WorldMap, bounds: terraria_core::prelude::AABB) -> bool {
    let min = terraria_core::prelude::WorldPos(bounds.min).to_tile_pos();
    let max = terraria_core::prelude::WorldPos(bounds.max).to_tile_pos();
    for y in min.y..=max.y {
        for x in min.x..=max.x {
            let Some(tile) = world.get_tile(TilePos::new(x, y)) else {
                continue;
            };
            if tile.liquid_amount == 0 {
                continue;
            }
            let surface = (y + 1) as f32 * 16.0 - f32::from(tile.liquid_amount) / 255.0 * 16.0;
            if bounds.max.x > x as f32 * 16.0
                && bounds.min.x < (x + 1) as f32 * 16.0
                && bounds.max.y > surface
                && bounds.min.y < (y + 1) as f32 * 16.0
            {
                return true;
            }
        }
    }
    false
}

pub fn supports_candle(tile: crate::tile::Tile) -> bool {
    if !tile.is_active()
        || tile.is_in_active()
        || tile.slope() != terraria_core::types::SlopeType::None
    {
        return false;
    }
    let height = match tile.tile_id {
        // Candles gained bar support in 1.4.5.6; our target is 1.4.5.0.
        18 | 19 | 380 => 1,
        14 | 87 | 88 | 114 | 376 | 405 => 2,
        101 => 4,
        _ => return false,
    };
    tile.frame_y < 0 || tile.frame_y % (height * 18) == 0
}

pub fn place_shadow_candle(world: &WorldMap, pos: TilePos) -> bool {
    let Some(mut tile) = world.get_tile(pos).filter(|t| !t.is_active()) else {
        return false;
    };
    if !world
        .get_tile(TilePos::new(pos.x, pos.y + 1))
        .is_some_and(supports_candle)
    {
        return false;
    }
    tile.set_active(true);
    tile.tile_id = 646;
    tile.frame_x = 0;
    tile.frame_y = 0;
    tile.set_slope(terraria_core::types::SlopeType::None);
    tile.set_in_active(false);
    tile.tile_color = 0;
    tile._padding[0] &= !0x0a;
    world.set_tile(pos, tile)
}

pub fn toggle_shadow_candle(world: &WorldMap, pos: TilePos) -> bool {
    let Some(mut tile) = world.get_tile(pos).filter(|t| {
        t.is_active() && t.tile_id == 646 && t.frame_y == 0 && matches!(t.frame_x, 0 | 18)
    }) else {
        return false;
    };
    tile.frame_x = 18 - tile.frame_x;
    world.set_tile(pos, tile)
}

pub fn detach_unsupported_candles(
    world: &WorldMap,
    changed: TilePos,
) -> Vec<(TilePos, terraria_core::prelude::ItemId)> {
    let mut drops = Vec::new();
    for y in changed.y - 4..changed.y {
        for x in changed.x - 2..=changed.x + 2 {
            let pos = TilePos::new(x, y);
            let Some(mut tile) = world.get_tile(pos).filter(|t| t.is_active()) else {
                continue;
            };
            let drop_id = match tile.tile_id {
                49 => terraria_core::prelude::ItemId(148),
                372 => terraria_core::prelude::ItemId(3114),
                646 => terraria_core::prelude::ItemId(5322),
                _ => continue,
            };
            if world
                .get_tile(TilePos::new(x, y + 1))
                .is_some_and(supports_candle)
            {
                continue;
            }
            tile.set_active(false);
            tile.tile_id = 0;
            tile.frame_x = -1;
            tile.frame_y = -1;
            world.set_tile(pos, tile);
            drops.push((pos, drop_id));
        }
    }
    drops
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SceneEffects {
    pub shadow_candle: bool,
    pub ecto_mist: bool,
}

pub fn has_shadow_candle(world: &WorldMap, center: TilePos) -> bool {
    scan_scene_effects(world, center).shadow_candle
}

pub fn scan_scene_effects(world: &WorldMap, center: TilePos) -> SceneEffects {
    // ZoneScanSize is 169 by 124 tiles (-84..=84, -62..=61), matching biome scanning.
    let min_x = (center.x - 84).max(0);
    let max_x = (center.x + 84).min(world.width_tiles as i32 - 1);
    let min_y = (center.y - 62).max(0);
    let max_y = (center.y + 61).min(world.height_tiles as i32 - 1);
    let mut effects = SceneEffects::default();
    let mut grave_tiles = 0_u32;
    let mut sunflowers = 0_u32;
    for cy in min_y / 32..=max_y / 32 {
        for cx in min_x / 32..=max_x / 32 {
            let Some(chunk) = world.get_chunk(ChunkPos::new(cx, cy)) else {
                continue;
            };
            let chunk = chunk.read();
            for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                    let tile = chunk.get_tile((x - cx * 32) as usize, (y - cy * 32) as usize);
                    if !tile.is_active() || tile.is_in_active() {
                        continue;
                    }
                    if tile.tile_id == 646
                        && tile.frame_x >= 0
                        && tile.frame_x < 18
                        && tile.frame_y == 0
                    {
                        effects.shadow_candle = true;
                    }
                    grave_tiles += u32::from(tile.tile_id == 85);
                    sunflowers += u32::from(
                        tile.tile_id == 27
                            && tile.frame_y == 0
                            && tile.frame_x >= 0
                            && tile.frame_x % 36 == 0,
                    );
                }
            }
        }
    }
    // A tombstone occupies four cells. Seven whole tombstones enable crafting;
    // each sunflower subtracts one tombstone. Count cells at rectangle edges too.
    effects.ecto_mist = grave_tiles.saturating_sub(sunflowers * 4) >= 28;
    effects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;

    #[test]
    fn candle_placement_requires_flat_furniture_and_preserves_background_metadata() {
        let world = WorldMap::new(100, 100);
        let pos = TilePos::new(30, 30);
        assert!(!place_shadow_candle(&world, pos));
        let mut support = Tile::EMPTY;
        support.set_active(true);
        support.tile_id = 1;
        support.frame_y = 0;
        world.set_tile(TilePos::new(30, 31), support);
        assert!(!place_shadow_candle(&world, pos));
        support.tile_id = 14;
        support.frame_y = 18;
        world.set_tile(TilePos::new(30, 31), support);
        assert!(!place_shadow_candle(&world, pos));
        support.frame_y = 0;
        support.set_in_active(true);
        world.set_tile(TilePos::new(30, 31), support);
        assert!(!place_shadow_candle(&world, pos));
        support.set_in_active(false);
        world.set_tile(TilePos::new(30, 31), support);
        let mut air = Tile::EMPTY;
        air.wall_id = 83;
        air.wall_color = 7;
        air.wire_flags = 15;
        air._padding[0] = 0x1e;
        world.set_tile(pos, air);
        assert!(place_shadow_candle(&world, pos));
        assert!(!place_shadow_candle(&world, pos));
        let placed = world.get_tile(pos).unwrap();
        assert_eq!(
            (
                placed.wall_id,
                placed.wall_color,
                placed.wire_flags,
                placed._padding[0]
            ),
            (83, 7, 15, 0x14)
        );
        assert!(!placed.is_solid());
        assert!(toggle_shadow_candle(&world, pos));
        assert_eq!(world.get_tile(pos).unwrap().frame_x, 18);
        assert!(toggle_shadow_candle(&world, pos));
        assert_eq!(world.get_tile(pos).unwrap(), placed);
        support.tile_id = 239;
        support.frame_y = 0;
        world.set_tile(TilePos::new(30, 31), support);
        assert!(
            !supports_candle(support),
            "Bar support was added after 1.4.5.0"
        );
    }

    #[test]
    fn ecto_mist_requires_seven_whole_graves_and_each_sunflower_cancels_one() {
        let world = WorldMap::new(400, 200);
        let center = TilePos::new(200, 100);
        for n in 0..8 {
            for dy in 0..2 {
                for dx in 0..2 {
                    let mut grave = Tile::EMPTY;
                    grave.set_active(true);
                    grave.tile_id = 85;
                    grave.frame_x = (n * 36 + dx * 18) as i16;
                    grave.frame_y = (dy * 18) as i16;
                    world.set_tile(TilePos::new(150 + n * 3 + dx, 100 + dy), grave);
                }
            }
            assert_eq!(scan_scene_effects(&world, center).ecto_mist, n >= 6);
        }
        let mut sunflower = Tile::EMPTY;
        sunflower.set_active(true);
        sunflower.tile_id = 27;
        sunflower.frame_x = 0;
        sunflower.frame_y = 0;
        world.set_tile(TilePos::new(200, 98), sunflower);
        assert!(scan_scene_effects(&world, center).ecto_mist);
        let removed = TilePos::new(150, 100);
        let revision = world.biome_revision();
        world.set_tile(removed, Tile::EMPTY);
        assert!(world.biome_revision() > revision);
        assert!(!scan_scene_effects(&world, center).ecto_mist);
        world.set_tile(TilePos::new(200, 98), Tile::EMPTY);
        assert!(scan_scene_effects(&world, center).ecto_mist);
        // A full grave outside the scene rectangle cannot replace missing cells.
        for dy in 0..2 {
            for dx in 0..2 {
                world.set_tile(TilePos::new(150 + dx, 100 + dy), Tile::EMPTY);
            }
        }
        let mut grave = Tile::EMPTY;
        grave.set_active(true);
        grave.tile_id = 85;
        for dy in 0..2 {
            for dx in 0..2 {
                world.set_tile(TilePos::new(285 + dx, 100 + dy), grave);
            }
        }
        assert!(scan_scene_effects(&world, center).ecto_mist);
        // Remove another whole grave: only six are now within range.
        for dy in 0..2 {
            for dx in 0..2 {
                world.set_tile(TilePos::new(153 + dx, 100 + dy), Tile::EMPTY);
            }
        }
        assert!(!scan_scene_effects(&world, center).ecto_mist);
    }

    #[test]
    fn candle_mining_and_workbench_loss_recover_each_item_once() {
        use crate::interaction::TileInteractionManager;
        use terraria_core::prelude::ItemId;
        let world = WorldMap::new(100, 100);
        for x in 30..32 {
            let mut bench = Tile::EMPTY;
            bench.set_active(true);
            bench.tile_id = 18;
            bench.frame_x = (x - 30) * 18;
            bench.frame_y = 0;
            world.set_tile(TilePos::new(i32::from(x), 31), bench);
        }
        let pos = TilePos::new(30, 30);
        assert!(place_shadow_candle(&world, pos));
        let mut miner = TileInteractionManager::new();
        assert_eq!(miner.mine_tile(&world, pos, 35, 0), Some((ItemId(5322), 1)));
        assert_eq!(miner.mine_tile(&world, pos, 35, 0), None);
        for x in 30..32 {
            assert!(place_shadow_candle(&world, TilePos::new(x, 30)));
        }
        for _ in 0..3 {
            miner.mine_tile(&world, TilePos::new(30, 31), 35, 0);
        }
        assert_eq!(
            miner
                .detached_drops
                .iter()
                .filter(|(_, id)| *id == ItemId(5322))
                .count(),
            2
        );
        assert!(!world.get_tile(pos).unwrap().is_active());
        assert!(!world.get_tile(TilePos::new(31, 30)).unwrap().is_active());
        assert!(detach_unsupported_candles(&world, TilePos::new(30, 31)).is_empty());
    }

    #[test]
    fn only_lit_candles_inside_the_effect_rectangle_apply_and_toggling_invalidates_the_scene_cache()
    {
        let world = WorldMap::new(400, 300);
        let center = TilePos::new(200, 150);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 646;
        tile.frame_x = 0;
        tile.frame_y = 0;
        for (dx, dy, expected) in [
            (-84, 0, true),
            (84, 0, true),
            (-85, 0, false),
            (85, 0, false),
            (0, -62, true),
            (0, 61, true),
            (0, -63, false),
            (0, 62, false),
        ] {
            let pos = TilePos::new(center.x + dx, center.y + dy);
            world.set_tile(pos, tile);
            assert_eq!(has_shadow_candle(&world, center), expected);
            world.set_tile(pos, Tile::EMPTY);
        }
        world.set_tile(center, tile);
        let revision = world.biome_revision();
        tile.frame_x = 18;
        world.set_tile(center, tile);
        assert!(!has_shadow_candle(&world, center));
        assert_eq!(world.biome_revision(), revision + 1);
        tile.frame_x = 0;
        tile.set_in_active(true);
        world.set_tile(center, tile);
        assert!(!has_shadow_candle(&world, center));
        tile.set_in_active(false);
        tile.set_active(false);
        world.set_tile(center, tile);
        assert!(!has_shadow_candle(&world, center));
    }

    #[test]
    fn graveyard_ignores_actuated_tombstones_and_candles_do_not_sit_on_metal_bars() {
        let world = WorldMap::new(400, 300);
        let center = TilePos::new(200, 150);

        let mut tomb = Tile::EMPTY;
        tomb.set_active(true);
        tomb.tile_id = 85;
        for i in 0..28 {
            world.set_tile(TilePos::new(center.x + i, center.y), tomb);
        }
        assert!(scan_scene_effects(&world, center).ecto_mist);

        let mut actuated_tomb = tomb;
        actuated_tomb.set_in_active(true);
        for i in 0..4 {
            world.set_tile(TilePos::new(center.x + i, center.y), actuated_tomb);
        }
        assert!(!scan_scene_effects(&world, center).ecto_mist);

        let mut metal_bar = Tile::EMPTY;
        metal_bar.set_active(true);
        metal_bar.tile_id = 239;
        assert!(!supports_candle(metal_bar));

        let mut bench = Tile::EMPTY;
        bench.set_active(true);
        bench.tile_id = 18;
        assert!(supports_candle(bench));
    }

    #[test]
    fn detaching_support_drops_water_and_peace_candles() {
        let world = WorldMap::new(40, 40);
        let support = TilePos::new(10, 15);
        let water_pos = TilePos::new(10, 14);
        let peace_pos = TilePos::new(11, 14);
        let mut bench = Tile::EMPTY;
        bench.set_active(true);
        bench.tile_id = 18;
        world.set_tile(support, bench);
        world.set_tile(TilePos::new(11, 15), bench);

        let mut water_candle = Tile::EMPTY;
        water_candle.set_active(true);
        water_candle.tile_id = 49;
        world.set_tile(water_pos, water_candle);

        let mut peace_candle = Tile::EMPTY;
        peace_candle.set_active(true);
        peace_candle.tile_id = 372;
        world.set_tile(peace_pos, peace_candle);

        world.set_tile(support, Tile::EMPTY);
        world.set_tile(TilePos::new(11, 15), Tile::EMPTY);
        let drops = detach_unsupported_candles(&world, support);
        assert_eq!(
            drops,
            vec![
                (water_pos, terraria_core::prelude::ItemId::new(148)),
                (peace_pos, terraria_core::prelude::ItemId::new(3114)),
            ]
        );
        assert!(!world.get_tile(water_pos).unwrap().is_active());
        assert!(!world.get_tile(peace_pos).unwrap().is_active());
    }
}
