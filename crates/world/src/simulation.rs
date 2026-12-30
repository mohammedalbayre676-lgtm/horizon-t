//! Dynamic world simulation: falling gravity blocks, biome & grass spread,
//! and Hardmode Underground Jungle growth (Chlorophyte, Life Fruit, Plantera's Bulb).

use crate::interaction::is_tree_tile;
use crate::tile::Tile;
use crate::tile_framing::{compute_tile_frame, is_frame_important};
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::TilePos;
use terraria_core::types::SlopeType;

/// Fast deterministic SplitMix64 PRNG for world simulation ticks.
struct SimRng {
    state: u64,
}

impl SimRng {
    fn new(seed: u64) -> Self {
        let s = if seed == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            seed
        };
        let mut rng = Self { state: s };
        rng.next_u64();
        rng
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[inline]
    fn gen_range_i32(&mut self, min: i32, max_exclusive: i32) -> i32 {
        if min >= max_exclusive {
            return min;
        }
        let span = (max_exclusive - min) as u64;
        min + (self.next_u64() % span) as i32
    }
}

/// Returns true if `tile_id` is a gravity-affected falling block in Terraria 1.4.5.0:
/// Sand (`53`), Ebonsand (`112`), Pearlsand (`116`), Silt (`123`), Slush (`224`),
/// Crimsand (`234`), or Shell Pile (`618`).
#[inline]
pub const fn is_falling_tile(tile_id: u16) -> bool {
    matches!(tile_id, 53 | 112 | 116 | 123 | 224 | 234 | 618)
}

/// Returns true if a protected structure (Chest `21`/`467`, Altar `26`/`237`, or Tree)
/// rests directly on top of `pos`, preventing gravity blocks beneath it from dropping.
#[inline]
fn has_protected_support_above(world: &WorldMap, pos: TilePos) -> bool {
    let above = TilePos::new(pos.x, pos.y - 1);
    world.get_tile(above).is_some_and(|t| {
        t.is_active() && (matches!(t.tile_id, 21 | 26 | 237 | 467) || is_tree_tile(t.tile_id))
    })
}

fn reframe_area(world: &WorldMap, center: TilePos) {
    for (dx, dy) in [(0, 0), (0, -1), (0, 1), (-1, 0), (1, 0)] {
        let p = TilePos::new(center.x + dx, center.y + dy);
        if let Some(mut tile) = world.get_tile(p) {
            if tile.is_active() && !is_frame_important(tile.tile_id) {
                let (fx, fy) = compute_tile_frame(world, p.x, p.y);
                tile.frame_x = fx;
                tile.frame_y = fy;
                world.set_tile(p, tile);
            }
        }
    }
}

/// Steps gravity-affected blocks (Sand, Ebonsand, Crimsand, Pearlsand, Silt, Slush, Shell Pile)
/// downward by one tile within `[region_min..=region_max]` whenever air or liquid lies below.
///
/// Refuses to drop any block directly supporting a Chest (`21`/`467`), Demon/Crimson Altar (`26`),
/// Lihzahrd Altar (`237`), or Tree (`5`/`72`/`323`/etc.).
///
/// Returns `(from_pos, to_pos, tile_id)` for every block moved during this step.
pub fn step_falling_blocks(
    world: &WorldMap,
    region_min: TilePos,
    region_max: TilePos,
) -> Vec<(TilePos, TilePos, u16)> {
    let w = world.width_tiles as i32;
    let h = world.height_tiles as i32;
    if w == 0 || h < 2 {
        return Vec::new();
    }

    let min_x = region_min.x.clamp(0, w - 1);
    let max_x = region_max.x.clamp(0, w - 1);
    let min_y = region_min.y.clamp(0, h - 2);
    let max_y = region_max.y.clamp(0, h - 2);
    if min_x > max_x || min_y > max_y {
        return Vec::new();
    }

    let mut moved = Vec::new();

    // Scan bottom-to-top so entire vertical columns step downward smoothly without self-blocking.
    for y in (min_y..=max_y).rev() {
        for x in min_x..=max_x {
            let pos = TilePos::new(x, y);
            let Some(src) = world.get_tile(pos) else {
                continue;
            };
            if !src.is_active() || src.is_in_active() || !is_falling_tile(src.tile_id) {
                continue;
            }
            if has_protected_support_above(world, pos) {
                continue;
            }

            let below_pos = TilePos::new(x, y + 1);
            let Some(dst) = world.get_tile(below_pos) else {
                continue;
            };
            if dst.is_active() {
                continue;
            }

            let moved_id = src.tile_id;

            // Clear foreground on source while preserving wall, wires, actuator, wall coatings, liquid.
            let mut cleared_src = src;
            cleared_src.set_active(false);
            cleared_src.tile_id = 0;
            cleared_src.frame_x = -1;
            cleared_src.frame_y = -1;
            cleared_src.tile_color = 0;
            cleared_src.set_slope(SlopeType::None);
            cleared_src._padding[0] &= !0x0a;
            world.set_tile(pos, cleared_src);

            // Move foreground block into destination while preserving destination background metadata.
            let mut filled_dst = dst;
            filled_dst.set_active(true);
            filled_dst.set_in_active(false);
            filled_dst.tile_id = moved_id;
            filled_dst.frame_x = -1;
            filled_dst.frame_y = -1;
            filled_dst.tile_color = src.tile_color;
            filled_dst.set_slope(SlopeType::None);
            filled_dst._padding[0] = (filled_dst._padding[0] & !0x0a) | (src._padding[0] & 0x0a);
            world.set_tile(below_pos, filled_dst);

            reframe_area(world, pos);
            reframe_area(world, below_pos);

            moved.push((pos, below_pos, moved_id));
        }
    }

    moved
}

/// Returns true if at least one of the 8 neighbors around `pos` is non-solid (exposed to air/cave).
fn is_exposed_to_air(world: &WorldMap, pos: TilePos) -> bool {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let npos = TilePos::new(pos.x + dx, pos.y + dy);
            if world.get_tile(npos).is_some_and(|t| !t.is_solid()) {
                return true;
            }
        }
    }
    false
}

/// Returns true if an active unactuated Sunflower (`Tile 27`) sits directly above `dst`
/// or stands on the surface between `src` and `dst`, blocking Corruption/Crimson grass spread.
fn is_sunflower_protected(world: &WorldMap, src: TilePos, dst: TilePos) -> bool {
    let above_dst = TilePos::new(dst.x, dst.y - 1);
    if world
        .get_tile(above_dst)
        .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 27)
    {
        return true;
    }

    let x_start = src.x.min(dst.x);
    let x_end = src.x.max(dst.x);
    for sx in x_start..=x_end {
        for check_y in [dst.y - 1, src.y - 1] {
            if world
                .get_tile(TilePos::new(sx, check_y))
                .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 27)
            {
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpreadFamily {
    Corruption,
    Crimson,
    Hallow,
}

fn convert_tile_preserve_meta(world: &WorldMap, pos: TilePos, new_tile_id: u16) {
    if let Some(mut tile) = world.get_tile(pos) {
        tile.tile_id = new_tile_id;
        tile.frame_x = -1;
        tile.frame_y = -1;
        world.set_tile(pos, tile);
        reframe_area(world, pos);
    }
}

/// Simulates stochastic surface/underground grass growth and Corruption / Crimson / Hallow
/// biome infection spread over `samples` random world samples.
///
/// - Skips all spread (returning `0`) when Journey Mode `biome_spread_disabled` is true.
/// - Surface Grass (`2`) spreads to exposed adjacent Dirt (`0`) at `y <= surface_y`;
///   Jungle Grass (`60`) and Mushroom Grass (`70`) spread to exposed adjacent Mud (`59`).
/// - Corruption (`23`/`25`/`112`/`163`/`661`), Crimson (`199`/`203`/`234`/`200`/`662`),
///   and Hallow (`109`/`117`/`116`/`164`) spread within 3 tiles in Hardmode
///   (grass-to-grass within 1 tile in Pre-Hardmode), slowed by 50% after Plantera,
///   and blocked by Sunflowers (`Tile 27`) on surface grass.
///
/// Returns the total number of tiles converted during this tick.
pub fn step_biome_spread(
    world: &WorldMap,
    surface_y: i32,
    hardmode: bool,
    downed_plantera: bool,
    biome_spread_disabled: bool,
    seed: u64,
    samples: usize,
) -> usize {
    if biome_spread_disabled || samples == 0 {
        return 0;
    }
    let w = world.width_tiles as i32;
    let h = world.height_tiles as i32;
    if w < 3 || h < 3 {
        return 0;
    }

    let mut rng = SimRng::new(seed);
    let mut converted = 0usize;

    for _ in 0..samples {
        let x = rng.gen_range_i32(0, w);
        let y = rng.gen_range_i32(0, h);
        let pos = TilePos::new(x, y);
        let Some(src) = world.get_tile(pos) else {
            continue;
        };
        if !src.is_active() || src.is_in_active() {
            continue;
        }

        // 1. Standard grass & mushroom/jungle grass spread (1-tile adjacency)
        match src.tile_id {
            2 => {
                let dx = rng.gen_range_i32(-1, 2);
                let dy = rng.gen_range_i32(-1, 2);
                if dx == 0 && dy == 0 {
                    continue;
                }
                let target_pos = TilePos::new(x + dx, y + dy);
                if target_pos.y <= surface_y
                    && world
                        .get_tile(target_pos)
                        .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 0)
                    && is_exposed_to_air(world, target_pos)
                {
                    convert_tile_preserve_meta(world, target_pos, 2);
                    converted += 1;
                }
                continue;
            }
            60 | 70 => {
                let grass_id = src.tile_id;
                let dx = rng.gen_range_i32(-1, 2);
                let dy = rng.gen_range_i32(-1, 2);
                if dx == 0 && dy == 0 {
                    continue;
                }
                let target_pos = TilePos::new(x + dx, y + dy);
                if world
                    .get_tile(target_pos)
                    .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 59)
                    && is_exposed_to_air(world, target_pos)
                {
                    convert_tile_preserve_meta(world, target_pos, grass_id);
                    converted += 1;
                }
                continue;
            }
            _ => {}
        }

        // 2. Corruption / Crimson / Hallow biome spread
        let family = match src.tile_id {
            23 | 25 | 112 | 163 | 661 => SpreadFamily::Corruption,
            199 | 203 | 234 | 200 | 662 => SpreadFamily::Crimson,
            109 | 117 | 116 | 164 => SpreadFamily::Hallow,
            _ => continue,
        };

        // Pre-Hardmode: grass-only spread within 1 tile.
        if !hardmode {
            if !matches!(src.tile_id, 23 | 199 | 109) {
                continue;
            }
            let dx = rng.gen_range_i32(-1, 2);
            let dy = rng.gen_range_i32(-1, 2);
            if dx == 0 && dy == 0 {
                continue;
            }
            let target_pos = TilePos::new(x + dx, y + dy);
            let Some(target) = world.get_tile(target_pos) else {
                continue;
            };
            if !target.is_active() || target.is_in_active() || target.tile_id != 2 {
                continue;
            }
            if family != SpreadFamily::Hallow && is_sunflower_protected(world, pos, target_pos) {
                continue;
            }
            convert_tile_preserve_meta(world, target_pos, src.tile_id);
            converted += 1;
            continue;
        }

        // Hardmode: 50% slower spread after Plantera is defeated.
        if downed_plantera && (rng.next_u64() & 1) == 0 {
            continue;
        }

        let dx = rng.gen_range_i32(-3, 4);
        let dy = rng.gen_range_i32(-3, 4);
        if dx == 0 && dy == 0 {
            continue;
        }
        let target_pos = TilePos::new(x + dx, y + dy);
        let Some(target) = world.get_tile(target_pos) else {
            continue;
        };
        if !target.is_active() || target.is_in_active() {
            continue;
        }

        let new_id = match family {
            SpreadFamily::Corruption => match target.tile_id {
                2 => {
                    if is_sunflower_protected(world, pos, target_pos) {
                        None
                    } else {
                        Some(23)
                    }
                }
                0 if target_pos.y <= surface_y
                    && is_exposed_to_air(world, target_pos)
                    && !is_sunflower_protected(world, pos, target_pos) =>
                {
                    Some(23)
                }
                1 => Some(25),
                53 => Some(112),
                161 => Some(163),
                60 => Some(661),
                397 => Some(398),
                396 => Some(400),
                _ => None,
            },
            SpreadFamily::Crimson => match target.tile_id {
                2 => {
                    if is_sunflower_protected(world, pos, target_pos) {
                        None
                    } else {
                        Some(199)
                    }
                }
                0 if target_pos.y <= surface_y
                    && is_exposed_to_air(world, target_pos)
                    && !is_sunflower_protected(world, pos, target_pos) =>
                {
                    Some(199)
                }
                1 => Some(203),
                53 => Some(234),
                161 => Some(200),
                60 => Some(662),
                397 => Some(399),
                396 => Some(401),
                _ => None,
            },
            SpreadFamily::Hallow => match target.tile_id {
                2 => Some(109),
                0 if target_pos.y <= surface_y && is_exposed_to_air(world, target_pos) => Some(109),
                1 => Some(117),
                53 => Some(116),
                161 => Some(164),
                397 => Some(402),
                396 => Some(403),
                _ => None,
            },
        };

        if let Some(id) = new_id {
            convert_tile_preserve_meta(world, target_pos, id);
            converted += 1;
        }
    }

    converted
}

/// Summary of natural Hardmode Underground Jungle growth during one simulation step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JungleGrowthResult {
    pub chlorophyte_grown: usize,
    pub life_fruits_grown: usize,
    pub plantera_bulbs_grown: usize,
}

/// Counts active occurrences of `tile_id` inside `[center - radius ..= center + radius]`.
fn count_tile_in_box(world: &WorldMap, center: TilePos, radius: i32, tile_id: u16) -> usize {
    let w = world.width_tiles as i32;
    let h = world.height_tiles as i32;
    let min_x = (center.x - radius).max(0);
    let max_x = (center.x + radius).min(w - 1);
    let min_y = (center.y - radius).max(0);
    let max_y = (center.y + radius).min(h - 1);

    let mut count = 0usize;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if world
                .get_tile(TilePos::new(x, y))
                .is_some_and(|t| t.is_active() && t.tile_id == tile_id)
            {
                count += 1;
            }
        }
    }
    count
}

fn can_place_2x2_jungle_plant(world: &WorldMap, floor_left: TilePos) -> bool {
    if floor_left.y < 2 || floor_left.x + 1 >= world.width_tiles as i32 {
        return false;
    }
    let floor_ok = (0..2).all(|dx| {
        world
            .get_tile(TilePos::new(floor_left.x + dx, floor_left.y))
            .is_some_and(|t| {
                t.is_active()
                    && !t.is_in_active()
                    && t.tile_id == 60
                    && t.slope() == SlopeType::None
            })
    });
    if !floor_ok {
        return false;
    }
    (0..2).all(|dx| {
        (1..=2).all(|dy| {
            world
                .get_tile(TilePos::new(floor_left.x + dx, floor_left.y - dy))
                .is_some_and(|t| !t.is_active())
        })
    })
}

fn place_2x2_jungle_plant(world: &WorldMap, floor_left: TilePos, tile_id: u16) {
    let top_y = floor_left.y - 2;
    for dy in 0..2 {
        for dx in 0..2 {
            let p = TilePos::new(floor_left.x + dx, top_y + dy);
            let mut tile = world.get_tile(p).unwrap_or(Tile::EMPTY);
            tile.set_active(true);
            tile.set_in_active(false);
            tile.set_slope(SlopeType::None);
            tile.tile_id = tile_id;
            tile.frame_x = (dx * 18) as i16;
            tile.frame_y = (dy * 18) as i16;
            world.set_tile(p, tile);
        }
    }
}

/// Simulates Hardmode Underground Jungle natural growth below `rock_layer_y`:
/// - **Chlorophyte Ore (`211`)** spreads from existing Chlorophyte into adjacent Mud (`59`)
///   while respecting Terraria's local density cap (`< 24` blocks within a 21x21 neighborhood).
/// - **Life Fruit (`236`)** grows as a 2x2 plant atop Underground Jungle Grass (`60`) once
///   `downed_mech_any` is true.
/// - **Plantera's Bulb (`238`)** grows as a 2x2 plant atop Underground Jungle Grass (`60`) once
///   `downed_all_mechs` is true.
pub fn step_jungle_hardmode_growth(
    world: &WorldMap,
    rock_layer_y: i32,
    hardmode: bool,
    downed_mech_any: bool,
    downed_all_mechs: bool,
    seed: u64,
    samples: usize,
) -> JungleGrowthResult {
    let mut result = JungleGrowthResult::default();
    if !hardmode || samples == 0 {
        return result;
    }

    let w = world.width_tiles as i32;
    let h = world.height_tiles as i32;
    let min_y = rock_layer_y.max(2);
    let max_y = if h >= 600 { h - 180 } else { h - 1 };
    if w < 4 || min_y >= max_y {
        return result;
    }

    const CHLOROPHYTE_LOCAL_RADIUS: i32 = 10;
    const CHLOROPHYTE_LOCAL_CAP: usize = 24;
    const LIFE_FRUIT_SPACING_RADIUS: i32 = 12;
    const PLANTERA_BULB_SPACING_RADIUS: i32 = 30;

    let mut rng = SimRng::new(seed ^ 0x4A55_4E47_4C45_0001);

    for _ in 0..samples {
        let x = rng.gen_range_i32(1, w - 1);
        let y = rng.gen_range_i32(min_y, max_y);
        let pos = TilePos::new(x, y);
        let Some(tile) = world.get_tile(pos) else {
            continue;
        };
        if !tile.is_active() || tile.is_in_active() {
            continue;
        }

        if tile.tile_id == 211 {
            // Chlorophyte Ore growth into adjacent Mud (59) respecting local density cap
            if count_tile_in_box(world, pos, CHLOROPHYTE_LOCAL_RADIUS, 211) >= CHLOROPHYTE_LOCAL_CAP
            {
                continue;
            }
            let dx = rng.gen_range_i32(-1, 2);
            let dy = rng.gen_range_i32(-1, 2);
            if dx == 0 && dy == 0 {
                continue;
            }
            let target_pos = TilePos::new(x + dx, y + dy);
            if target_pos.y >= min_y
                && target_pos.y < max_y
                && world
                    .get_tile(target_pos)
                    .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 59)
            {
                convert_tile_preserve_meta(world, target_pos, 211);
                result.chlorophyte_grown += 1;
            }
        } else if tile.tile_id == 60 && (downed_mech_any || downed_all_mechs) {
            if !can_place_2x2_jungle_plant(world, pos) {
                continue;
            }

            let can_bulb = downed_all_mechs
                && count_tile_in_box(world, pos, PLANTERA_BULB_SPACING_RADIUS, 238) == 0;
            let can_fruit = downed_mech_any
                && count_tile_in_box(world, pos, LIFE_FRUIT_SPACING_RADIUS, 236) == 0;

            match (can_bulb, can_fruit) {
                (true, true) => {
                    if (rng.next_u64() & 1) == 0 {
                        place_2x2_jungle_plant(world, pos, 238);
                        result.plantera_bulbs_grown += 1;
                    } else {
                        place_2x2_jungle_plant(world, pos, 236);
                        result.life_fruits_grown += 1;
                    }
                }
                (true, false) => {
                    place_2x2_jungle_plant(world, pos, 238);
                    result.plantera_bulbs_grown += 1;
                }
                (false, true) => {
                    place_2x2_jungle_plant(world, pos, 236);
                    result.life_fruits_grown += 1;
                }
                (false, false) => {}
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::types::LiquidType;

    fn solid(tile_id: u16) -> Tile {
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = tile_id;
        t
    }

    #[test]
    fn falling_blocks_drop_through_air_and_liquid_and_stop_under_protected_objects() {
        let world = WorldMap::new(32, 32);

        // Floor at y = 20
        for x in 0..32 {
            world.set_tile(TilePos::new(x, 20), solid(1));
        }

        // All 7 gravity block types at y = 10 over air/water
        let falling_ids = [53u16, 112, 116, 123, 224, 234, 618];
        for (i, &id) in falling_ids.iter().enumerate() {
            let x = 2 + i as i32;
            let mut block = solid(id);
            block.wall_id = 4;
            block.tile_color = 7;
            world.set_tile(TilePos::new(x, 10), block);

            let mut below = Tile::EMPTY;
            below.wall_id = 2;
            if i % 2 == 1 {
                below.set_liquid(LiquidType::Water, 255);
            }
            world.set_tile(TilePos::new(x, 11), below);
        }

        // Protected sand blocks: beneath Chest (21), Chest2 (467), Altar (26), and Tree (5)
        for (i, &above_id) in [21u16, 467, 26, 5].iter().enumerate() {
            let x = 15 + i as i32 * 2;
            world.set_tile(TilePos::new(x, 9), solid(above_id));
            world.set_tile(TilePos::new(x, 10), solid(53));
        }

        let moved = step_falling_blocks(&world, TilePos::new(0, 0), TilePos::new(31, 31));
        assert_eq!(moved.len(), falling_ids.len());

        for (i, &id) in falling_ids.iter().enumerate() {
            let x = 2 + i as i32;
            assert!(!world.get_tile(TilePos::new(x, 10)).unwrap().is_active());
            assert_eq!(world.get_tile(TilePos::new(x, 10)).unwrap().wall_id, 4);
            let landed = world.get_tile(TilePos::new(x, 11)).unwrap();
            assert!(landed.is_active());
            assert_eq!(landed.tile_id, id);
            assert_eq!(landed.tile_color, 7);
            assert_eq!(landed.wall_id, 2);
        }

        // Protected sand blocks must NOT fall
        for i in 0..4 {
            let x = 15 + i * 2;
            let sand = world.get_tile(TilePos::new(x, 10)).unwrap();
            assert!(sand.is_active() && sand.tile_id == 53);
            assert!(!world.get_tile(TilePos::new(x, 11)).unwrap().is_active());
        }
    }

    #[test]
    fn biome_spread_respects_grass_hardmode_plantera_sunflowers_and_journey_toggle() {
        // 1. Grass, Jungle Grass, and Mushroom Grass spread to exposed dirt/mud
        let world = WorldMap::new(32, 32);
        for x in 4..10 {
            world.set_tile(TilePos::new(x, 10), solid(0)); // Exposed dirt (air at y=9)
            world.set_tile(TilePos::new(x, 15), solid(59)); // Exposed mud (air at y=14)
            world.set_tile(TilePos::new(x, 20), solid(59)); // Exposed mud (air at y=19)
        }
        world.set_tile(TilePos::new(4, 10), solid(2));
        world.set_tile(TilePos::new(4, 15), solid(60));
        world.set_tile(TilePos::new(4, 20), solid(70));

        // Journey toggle disabled -> 0 spread!
        assert_eq!(
            step_biome_spread(&world, 12, true, false, true, 42, 5000),
            0
        );
        assert_eq!(world.get_tile(TilePos::new(5, 10)).unwrap().tile_id, 0);

        // Normal spread -> grass/jungle/mushroom spread
        let spread = step_biome_spread(&world, 12, false, false, false, 42, 8000);
        assert!(spread >= 3);
        assert_eq!(world.get_tile(TilePos::new(5, 10)).unwrap().tile_id, 2);
        assert_eq!(world.get_tile(TilePos::new(5, 15)).unwrap().tile_id, 60);
        assert_eq!(world.get_tile(TilePos::new(5, 20)).unwrap().tile_id, 70);

        // 2. Pre-Hardmode: stone does NOT convert; Sunflower blocks evil grass spread!
        let evil_world = WorldMap::new(32, 32);
        evil_world.set_tile(TilePos::new(5, 10), solid(23)); // Corrupt Grass
        evil_world.set_tile(TilePos::new(6, 10), solid(2)); // Pure Grass (under Sunflower)
        evil_world.set_tile(TilePos::new(7, 10), solid(2)); // Pure Grass (behind Sunflower)
        evil_world.set_tile(TilePos::new(6, 9), solid(27)); // Sunflower on (6,10)
        evil_world.set_tile(TilePos::new(7, 9), solid(27));
        evil_world.set_tile(TilePos::new(5, 11), solid(25)); // Ebonstone
        evil_world.set_tile(TilePos::new(6, 11), solid(1)); // Stone adjacent to Ebonstone

        step_biome_spread(&evil_world, 12, false, false, false, 99, 8000);
        // Sunflower protected (6,10) and (7,10); Pre-Hardmode did not spread Ebonstone to Stone
        assert_eq!(evil_world.get_tile(TilePos::new(6, 10)).unwrap().tile_id, 2);
        assert_eq!(evil_world.get_tile(TilePos::new(7, 10)).unwrap().tile_id, 2);
        assert_eq!(evil_world.get_tile(TilePos::new(6, 11)).unwrap().tile_id, 1);

        // 3. Hardmode: Corruption, Crimson, and Hallow spread up to 3 tiles to Stone/Sand/Ice
        let hm_world = WorldMap::new(32, 12);
        hm_world.set_tile(TilePos::new(4, 6), solid(25)); // Ebonstone
        hm_world.set_tile(TilePos::new(7, 6), solid(1)); // Stone 3 tiles away -> Ebonstone (25)
        hm_world.set_tile(TilePos::new(14, 6), solid(203)); // Crimstone
        hm_world.set_tile(TilePos::new(17, 6), solid(53)); // Sand 3 tiles away -> Crimsand (234)
        hm_world.set_tile(TilePos::new(24, 6), solid(117)); // Pearlstone
        hm_world.set_tile(TilePos::new(27, 6), solid(161)); // Ice 3 tiles away -> Pink Ice (164)

        let hm_converted = step_biome_spread(&hm_world, 2, true, false, false, 777, 160_000);
        assert!(hm_converted >= 3);
        assert_eq!(hm_world.get_tile(TilePos::new(7, 6)).unwrap().tile_id, 25);
        assert_eq!(hm_world.get_tile(TilePos::new(17, 6)).unwrap().tile_id, 234);
        assert_eq!(hm_world.get_tile(TilePos::new(27, 6)).unwrap().tile_id, 164);

        // 4. Plantera slows Hardmode spread by ~50%
        let build_spread_world = || {
            let w = WorldMap::new(32, 32);
            for y in 4..28 {
                for x in 4..28 {
                    w.set_tile(TilePos::new(x, y), solid(1));
                }
            }
            for x in 4..28 {
                w.set_tile(TilePos::new(x, 16), solid(25));
            }
            w
        };
        let pre_plantera =
            step_biome_spread(&build_spread_world(), 2, true, false, false, 12345, 400);
        let post_plantera =
            step_biome_spread(&build_spread_world(), 2, true, true, false, 12345, 400);
        assert!(
            post_plantera < pre_plantera,
            "Plantera must slow biome spread (post={post_plantera}, pre={pre_plantera})"
        );
    }

    #[test]
    fn jungle_hardmode_growth_handles_chlorophyte_cap_life_fruit_and_plantera_bulb() {
        let world = WorldMap::new(64, 64);

        // Fill rock layer (y >= 20) with Mud (59) and a hollow jungle cavern at y = 36..40
        for y in 20..60 {
            for x in 2..62 {
                world.set_tile(TilePos::new(x, y), solid(59));
            }
        }
        // Carve open cave ceiling above y = 40 and line floor with Jungle Grass (60)
        for x in 10..54 {
            world.set_tile(TilePos::new(x, 38), Tile::EMPTY);
            world.set_tile(TilePos::new(x, 39), Tile::EMPTY);
            world.set_tile(TilePos::new(x, 40), solid(60));
        }
        // Seed a single Chlorophyte Ore block (211) in Mud at (20, 50)
        world.set_tile(TilePos::new(20, 50), solid(211));

        // Pre-Hardmode: nothing grows
        let pre = step_jungle_hardmode_growth(&world, 20, false, true, true, 1, 5000);
        assert_eq!(pre, JungleGrowthResult::default());

        // Hardmode, no mech bosses defeated: only Chlorophyte grows (capped at 24 locally)
        let hm_early = step_jungle_hardmode_growth(&world, 20, true, false, false, 7, 30_000);
        assert!(hm_early.chlorophyte_grown > 0);
        assert_eq!(hm_early.life_fruits_grown, 0);
        assert_eq!(hm_early.plantera_bulbs_grown, 0);
        let total_chloro = count_tile_in_box(&world, TilePos::new(20, 50), 10, 211);
        assert!(
            total_chloro <= 24,
            "Chlorophyte local density cap exceeded: {total_chloro}"
        );

        // 1 Mech Boss defeated: Life Fruit grows, Plantera's Bulb still gated
        let one_mech = step_jungle_hardmode_growth(&world, 20, true, true, false, 11, 20_000);
        assert!(one_mech.life_fruits_grown >= 1);
        assert_eq!(one_mech.plantera_bulbs_grown, 0);

        // All 3 Mech Bosses defeated: Plantera's Bulb grows as a framed 2x2 plant
        let all_mechs = step_jungle_hardmode_growth(&world, 20, true, true, true, 99, 25_000);
        assert!(all_mechs.plantera_bulbs_grown >= 1);

        // Verify valid 2x2 framing of spawned Plantera's Bulb (238)
        let mut bulb_tiles = 0usize;
        for y in 20..60 {
            for x in 2..62 {
                if let Some(t) = world.get_tile(TilePos::new(x, y)) {
                    if t.is_active() && t.tile_id == 238 {
                        bulb_tiles += 1;
                    }
                }
            }
        }
        assert_eq!(bulb_tiles, all_mechs.plantera_bulbs_grown * 4);
    }
}
