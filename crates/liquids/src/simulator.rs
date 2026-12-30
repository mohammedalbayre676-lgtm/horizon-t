//! Cellular automata liquid settling and flow simulation.

use crate::reactions::resolve_liquid_reaction;
use glam::Vec2;
use std::collections::HashSet;
use terraria_core::prelude::{
    LiquidType, SlopeType, TileId, TilePos, WorldPos, MAX_LIQUID_LEVEL, TILE_SIZE,
};
use terraria_world::prelude::{
    break_multi_tile_object, compute_tile_frame, is_frame_important, tile_flag_is_lava_death,
    tile_flag_is_water_death, Tile, WorldMap,
};

/// Liquid state of the player inside the game world.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerLiquidState {
    pub in_water: bool,
    pub in_lava: bool,
    pub in_honey: bool,
    pub in_shimmer: bool,
    pub liquid_depth_pct: f32,
}

/// Connected pool dimensions and thresholds for M13 fishing readiness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FishingPoolMetrics {
    pub kind: LiquidType,
    pub tile_count: usize,
    pub min_threshold: usize,
    pub optimal_threshold: usize,
    pub valid_for_fishing: bool,
    pub is_ocean_size: bool,
}

pub struct LiquidSimulator {
    active_tiles: HashSet<TilePos>,
    next_active_tiles: HashSet<TilePos>,
    tick_count: u64,
}

impl Default for LiquidSimulator {
    fn default() -> Self {
        Self::new()
    }
}

impl LiquidSimulator {
    /// Maximum number of active liquid updates per frame to guarantee 60 FPS in massive worlds.
    pub const MAX_UPDATES_PER_TICK: usize = 2500;

    pub fn new() -> Self {
        Self {
            active_tiles: HashSet::new(),
            next_active_tiles: HashSet::new(),
            tick_count: 0,
        }
    }

    /// Mark a tile position as containing un-settled liquid.
    pub fn schedule_update(&mut self, pos: TilePos) {
        self.active_tiles.insert(pos);
    }

    /// Mark adjacent tiles for re-simulation (e.g. after a tile is mined or placed).
    pub fn wake_neighbors(&mut self, pos: TilePos) {
        self.active_tiles.insert(pos);
        self.active_tiles.insert(TilePos::new(pos.x, pos.y - 1));
        self.active_tiles.insert(TilePos::new(pos.x, pos.y + 1));
        self.active_tiles.insert(TilePos::new(pos.x - 1, pos.y));
        self.active_tiles.insert(TilePos::new(pos.x + 1, pos.y));
    }

    /// Mark an inclusive tile rectangle and its 1-tile cardinal border for re-simulation.
    pub fn wake_rect(&mut self, min: TilePos, max: TilePos) {
        let min_x = min.x.min(max.x);
        let max_x = min.x.max(max.x);
        let min_y = min.y.min(max.y);
        let max_y = min.y.max(max.y);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                self.wake_neighbors(TilePos::new(x, y));
            }
        }
    }

    /// Returns the number of currently active liquid tiles.
    pub fn active_count(&self) -> usize {
        self.active_tiles.len()
    }

    /// Advance liquid simulation by one tick.
    pub fn step(&mut self, world: &WorldMap) {
        self.tick_count = self.tick_count.wrapping_add(1);
        self.next_active_tiles.clear();

        let mut processed = 0;

        for &pos in &self.active_tiles {
            if processed >= Self::MAX_UPDATES_PER_TICK {
                // Defer remaining active tiles to the next tick to prevent CPU starvation
                self.next_active_tiles.insert(pos);
                continue;
            }
            processed += 1;

            let Some(mut tile) = world.get_tile(pos) else {
                continue;
            };
            if tile.is_solid() {
                continue;
            }
            let (kind, amount) = tile.liquid();
            if kind == LiquidType::None || amount == 0 {
                continue;
            }

            // Apply lava/water tile melt to fragile non-solid tiles occupying this cell
            if tile.is_active() && apply_liquid_tile_melt_ref(world, pos, kind).is_some() {
                tile = world.get_tile(pos).unwrap_or(tile);
            }

            // Viscosity delay: Lava flows every 2 ticks, Honey flows every 4 ticks
            match kind {
                LiquidType::Lava if !self.tick_count.is_multiple_of(2) => {
                    self.next_active_tiles.insert(pos);
                    continue;
                }
                LiquidType::Honey if !self.tick_count.is_multiple_of(4) => {
                    self.next_active_tiles.insert(pos);
                    continue;
                }
                _ => {}
            }

            // --- 1. Downward Flow & Reaction ---
            let below_pos = TilePos::new(pos.x, pos.y + 1);
            if let Some(mut below_tile) = world.get_tile(below_pos) {
                if !below_tile.is_solid() {
                    let (b_kind, b_amount) = below_tile.liquid();

                    // Check downward liquid reaction (e.g. Water falls into Lava -> Obsidian)
                    if b_kind != LiquidType::None && b_kind != kind && b_amount > 0 {
                        if let Some(solid_tile_id) = resolve_liquid_reaction(kind, b_kind) {
                            Self::place_reaction_tile(world, below_pos, below_tile, solid_tile_id);

                            // Consume falling liquid
                            tile.set_liquid(LiquidType::None, 0);
                            world.set_tile(pos, tile);

                            Self::wake_neighbors_into(below_pos, &mut self.next_active_tiles);
                            Self::wake_neighbors_into(pos, &mut self.next_active_tiles);
                            continue;
                        }
                    }

                    let available_space = MAX_LIQUID_LEVEL.saturating_sub(b_amount);
                    if available_space > 0 {
                        let max_transfer = match kind {
                            LiquidType::Water | LiquidType::Shimmer => 255,
                            LiquidType::Lava => 64,
                            LiquidType::Honey => 32,
                            LiquidType::None => 0,
                        };
                        let transfer = amount.min(available_space).min(max_transfer);
                        if transfer > 0 {
                            let remaining = amount - transfer;
                            if remaining == 0 {
                                tile.set_liquid(LiquidType::None, 0);
                            } else {
                                tile.set_liquid(kind, remaining);
                            }
                            below_tile.set_liquid(kind, b_amount + transfer);
                            world.set_tile(pos, tile);
                            world.set_tile(below_pos, below_tile);
                            if below_tile.is_active() {
                                let _ = apply_liquid_tile_melt_ref(world, below_pos, kind);
                            }

                            Self::wake_neighbors_into(pos, &mut self.next_active_tiles);
                            Self::wake_neighbors_into(below_pos, &mut self.next_active_tiles);
                            continue;
                        }
                    }
                }
            }

            // --- 2. Horizontal Flow & Reactions ---
            // When downward flow is blocked (solid or completely full below)
            let left_pos = TilePos::new(pos.x - 1, pos.y);
            let right_pos = TilePos::new(pos.x + 1, pos.y);

            // A. Check horizontal reactions first
            let mut reacted = false;
            for neighbor_pos in [left_pos, right_pos] {
                if let Some(nt) = world.get_tile(neighbor_pos) {
                    if !nt.is_solid() {
                        let (n_kind, n_amt) = nt.liquid();
                        if n_kind != LiquidType::None && n_kind != kind && n_amt > 0 {
                            if let Some(solid_id) = resolve_liquid_reaction(kind, n_kind) {
                                Self::place_reaction_tile(world, neighbor_pos, nt, solid_id);

                                // Consume 1 unit of reacting liquid
                                let new_amt = amount.saturating_sub(64);
                                if new_amt == 0 {
                                    tile.set_liquid(LiquidType::None, 0);
                                } else {
                                    tile.set_liquid(kind, new_amt);
                                }
                                world.set_tile(pos, tile);

                                Self::wake_neighbors_into(
                                    neighbor_pos,
                                    &mut self.next_active_tiles,
                                );
                                Self::wake_neighbors_into(pos, &mut self.next_active_tiles);
                                reacted = true;
                                break;
                            }
                        }
                    }
                }
            }
            if reacted {
                continue;
            }

            // B. Horizontal Flow Equalization
            let left_tile = world.get_tile(left_pos);
            let right_tile = world.get_tile(right_pos);

            let can_flow_left = left_tile.is_some_and(|t| {
                !t.is_solid()
                    && (t.liquid().0 == LiquidType::None || t.liquid().0 == kind)
                    && t.liquid_amount < amount
            });
            let can_flow_right = right_tile.is_some_and(|t| {
                !t.is_solid()
                    && (t.liquid().0 == LiquidType::None || t.liquid().0 == kind)
                    && t.liquid_amount < amount
            });

            let rate_limit = match kind {
                LiquidType::Water | LiquidType::Shimmer => 32,
                LiquidType::Lava => 16,
                LiquidType::Honey => 8,
                LiquidType::None => 0,
            };

            let above_pos = TilePos::new(pos.x, pos.y - 1);
            if can_flow_left && can_flow_right {
                let mut lt = left_tile.unwrap();
                let mut rt = right_tile.unwrap();
                let diff_l = (amount - lt.liquid_amount) / 3;
                let diff_r = (amount - rt.liquid_amount) / 3;
                let transfer_l = diff_l.min(rate_limit);
                let transfer_r = diff_r.min(rate_limit);

                if transfer_l > 0 || transfer_r > 0 {
                    let remaining = amount - (transfer_l + transfer_r);
                    tile.set_liquid(
                        if remaining == 0 {
                            LiquidType::None
                        } else {
                            kind
                        },
                        remaining,
                    );
                    lt.set_liquid(kind, lt.liquid_amount + transfer_l);
                    rt.set_liquid(kind, rt.liquid_amount + transfer_r);

                    world.set_tile(pos, tile);
                    world.set_tile(left_pos, lt);
                    world.set_tile(right_pos, rt);
                    if lt.is_active() {
                        let _ = apply_liquid_tile_melt_ref(world, left_pos, kind);
                    }
                    if rt.is_active() {
                        let _ = apply_liquid_tile_melt_ref(world, right_pos, kind);
                    }

                    self.next_active_tiles.insert(pos);
                    self.next_active_tiles.insert(above_pos);
                    self.next_active_tiles.insert(left_pos);
                    self.next_active_tiles.insert(right_pos);
                }
            } else if can_flow_left {
                let mut lt = left_tile.unwrap();
                let diff = (amount - lt.liquid_amount) / 2;
                let transfer = diff.min(rate_limit);
                if transfer > 0 {
                    let remaining = amount - transfer;
                    tile.set_liquid(
                        if remaining == 0 {
                            LiquidType::None
                        } else {
                            kind
                        },
                        remaining,
                    );
                    lt.set_liquid(kind, lt.liquid_amount + transfer);

                    world.set_tile(pos, tile);
                    world.set_tile(left_pos, lt);
                    if lt.is_active() {
                        let _ = apply_liquid_tile_melt_ref(world, left_pos, kind);
                    }

                    self.next_active_tiles.insert(pos);
                    self.next_active_tiles.insert(above_pos);
                    self.next_active_tiles.insert(left_pos);
                }
            } else if can_flow_right {
                let mut rt = right_tile.unwrap();
                let diff = (amount - rt.liquid_amount) / 2;
                let transfer = diff.min(rate_limit);
                if transfer > 0 {
                    let remaining = amount - transfer;
                    tile.set_liquid(
                        if remaining == 0 {
                            LiquidType::None
                        } else {
                            kind
                        },
                        remaining,
                    );
                    rt.set_liquid(kind, rt.liquid_amount + transfer);

                    world.set_tile(pos, tile);
                    world.set_tile(right_pos, rt);
                    if rt.is_active() {
                        let _ = apply_liquid_tile_melt_ref(world, right_pos, kind);
                    }

                    self.next_active_tiles.insert(pos);
                    self.next_active_tiles.insert(above_pos);
                    self.next_active_tiles.insert(right_pos);
                }
            }
        }

        std::mem::swap(&mut self.active_tiles, &mut self.next_active_tiles);
    }

    fn place_reaction_tile(
        world: &WorldMap,
        pos: TilePos,
        mut target: Tile,
        solid_tile_id: TileId,
    ) {
        target.tile_id = solid_tile_id.as_u16();
        target.set_active(true);
        target.set_in_active(false);
        target.set_slope(SlopeType::None);
        target.tile_color = 0;
        target._padding[0] &= !0x0a;
        target.set_liquid(LiquidType::None, 0);
        target.frame_x = -1;
        target.frame_y = -1;
        world.set_tile(pos, target);

        let (fx, fy) = compute_tile_frame(world, pos.x, pos.y);
        target.frame_x = fx;
        target.frame_y = fy;
        world.set_tile(pos, target);

        for (nx, ny) in [
            (pos.x, pos.y - 1),
            (pos.x, pos.y + 1),
            (pos.x - 1, pos.y),
            (pos.x + 1, pos.y),
        ] {
            let npos = TilePos::new(nx, ny);
            if let Some(mut ntile) = world.get_tile(npos) {
                if ntile.is_active() && !is_frame_important(ntile.tile_id) {
                    let (nfx, nfy) = compute_tile_frame(world, nx, ny);
                    ntile.frame_x = nfx;
                    ntile.frame_y = nfy;
                    world.set_tile(npos, ntile);
                }
            }
        }
    }

    fn wake_neighbors_into(pos: TilePos, dest: &mut HashSet<TilePos>) {
        dest.insert(pos);
        dest.insert(TilePos::new(pos.x, pos.y - 1));
        dest.insert(TilePos::new(pos.x, pos.y + 1));
        dest.insert(TilePos::new(pos.x - 1, pos.y));
        dest.insert(TilePos::new(pos.x + 1, pos.y));
    }

    /// Evaluates if an entity's AABB is currently submerged in liquid and returns its liquid state.
    pub fn sample_entity_liquid(pos: WorldPos, size: Vec2, world: &WorldMap) -> PlayerLiquidState {
        let left = pos.x();
        let right = pos.x() + size.x;
        let top = pos.y();
        let bottom = pos.y() + size.y;
        if right <= left || bottom <= top {
            return PlayerLiquidState::default();
        }

        let min_tx = (left / TILE_SIZE).floor() as i32;
        let max_tx = (right / TILE_SIZE).floor() as i32;
        let min_ty = (top / TILE_SIZE).floor() as i32;
        let max_ty = (bottom / TILE_SIZE).floor() as i32;

        let mut in_water = false;
        let mut in_lava = false;
        let mut in_honey = false;
        let mut in_shimmer = false;
        let mut max_amount = 0u8;

        for ty in min_ty..=max_ty {
            let tile_bottom = (ty + 1) as f32 * TILE_SIZE;
            for tx in min_tx..=max_tx {
                let Some(tile) = world.get_tile(TilePos::new(tx, ty)) else {
                    continue;
                };
                if tile.is_solid() {
                    continue;
                }
                let (kind, amt) = tile.liquid();
                if kind == LiquidType::None || amt == 0 {
                    continue;
                }
                let tile_left = tx as f32 * TILE_SIZE;
                let tile_right = (tx + 1) as f32 * TILE_SIZE;
                let surface = tile_bottom - f32::from(amt) / 255.0 * TILE_SIZE;
                if right > tile_left && left < tile_right && bottom > surface && top < tile_bottom {
                    max_amount = max_amount.max(amt);
                    match kind {
                        LiquidType::Water => in_water = true,
                        LiquidType::Lava => in_lava = true,
                        LiquidType::Honey => in_honey = true,
                        LiquidType::Shimmer => in_shimmer = true,
                        LiquidType::None => {}
                    }
                }
            }
        }

        PlayerLiquidState {
            in_water,
            in_lava,
            in_honey,
            in_shimmer,
            liquid_depth_pct: (max_amount as f32 / 255.0).clamp(0.0, 1.0),
        }
    }

    /// Samples the liquid type at a world-space point against the actual filled liquid surface.
    pub fn sample_point_liquid(point: WorldPos, world: &WorldMap) -> Option<LiquidType> {
        let tile_pos = point.to_tile_pos();
        let tile = world.get_tile(tile_pos)?;
        if tile.is_solid() {
            return None;
        }
        let (kind, amt) = tile.liquid();
        if kind == LiquidType::None || amt == 0 {
            return None;
        }
        let tile_bottom = (tile_pos.y + 1) as f32 * TILE_SIZE;
        let surface = tile_bottom - f32::from(amt) / 255.0 * TILE_SIZE;
        if point.y() >= surface && point.y() < tile_bottom {
            Some(kind)
        } else {
            None
        }
    }

    /// Measures a connected fishing liquid body using top-surface width and downward columns.
    pub fn measure_fishing_pool(world: &WorldMap, origin: TilePos) -> Option<FishingPoolMetrics> {
        crate::simulator::measure_fishing_pool(world, origin)
    }
}

#[inline]
fn is_torch_lava_safe(frame_y: i16) -> bool {
    let style = (frame_y / 22).max(0);
    // Demon (7), Cursed (8), Ichor (11), Ultrabright (12), Bone (13), Aether (23)
    matches!(style, 7 | 8 | 11 | 12 | 13 | 23)
}

#[inline]
fn is_torch_water_safe(frame_y: i16) -> bool {
    let style = (frame_y / 22).max(0);
    // Cursed (8), Ichor (11), Ultrabright (12), Bone (13), Coral (17), Aether (23)
    matches!(style, 8 | 11 | 12 | 13 | 17 | 23)
}

#[inline]
fn is_platform_lava_safe(frame_y: i16) -> bool {
    let style = (frame_y / 18).max(0);
    // Obsidian Platform (13), Ash Wood Platform (47)
    matches!(style, 13 | 47)
}

fn apply_liquid_tile_melt_ref(world: &WorldMap, pos: TilePos, liquid: LiquidType) -> Option<u16> {
    let tile = world.get_tile(pos)?;
    if !tile.is_active() || tile.is_in_active() {
        return None;
    }
    let tile_id = tile.tile_id;
    let should_break = match liquid {
        LiquidType::Lava => {
            if tile_id == 4 {
                !is_torch_lava_safe(tile.frame_y)
            } else if tile_id == 19 {
                !is_platform_lava_safe(tile.frame_y)
            } else if matches!(tile_id, 82..=84) {
                // Fireblossom (style 6) is immune to lava; all other alchemy herbs melt.
                (tile.frame_x / 18).max(0) != 6
            } else {
                tile_flag_is_lava_death(tile_id)
            }
        }
        LiquidType::Water => {
            if tile_id == 4 {
                !is_torch_water_safe(tile.frame_y)
            } else {
                tile_flag_is_water_death(tile_id)
            }
        }
        LiquidType::None | LiquidType::Honey | LiquidType::Shimmer => false,
    };

    if !should_break {
        return None;
    }

    break_multi_tile_object(world, pos).map(|(_, broken_id)| broken_id)
}

/// Applies canonical Terraria 1.4.5.0 `tileLavaDeath` and `tileWaterDeath` melt/pop rules
/// when `liquid` occupies `pos`.
///
/// - For [`LiquidType::Lava`]: destroys lava-vulnerable tiles (grass plants, vines, wood
///   platforms, cobwebs, non-Fireblossom herbs, multi-tile pots, and non-lava-safe torches),
///   preserving Obsidian/Ash Wood platforms, Fireblossom, and lava-safe torches (Demon, Cursed,
///   Ichor, Ultrabright, Bone, Aether).
/// - For [`LiquidType::Water`]: pops water-vulnerable tiles (such as regular torches and cobwebs),
///   preserving waterproof torches (Cursed `8`, Ichor `11`, Ultrabright `12`, Bone `13`,
///   Coral `17`, Aether `23`).
///
/// Multi-tile objects (such as 2x2 Pots `Tile 28`) are broken atomically via
/// [`break_multi_tile_object`], preserving any liquid stored in the cell.
pub fn apply_liquid_tile_melt(
    world: &mut WorldMap,
    pos: TilePos,
    liquid: LiquidType,
) -> Option<u16> {
    apply_liquid_tile_melt_ref(world, pos, liquid)
}

/// Measures a connected fishing liquid body from `origin` following Terraria's column rule:
/// contiguous matching liquid width at the top surface row, projected straight downward until
/// hitting solid blocks (excluding wider pockets hidden beneath solid overhangs).
pub fn measure_fishing_pool(world: &WorldMap, origin: TilePos) -> Option<FishingPoolMetrics> {
    let origin_tile = world.get_tile(origin)?;
    if origin_tile.is_solid() {
        return None;
    }
    let (kind, amt) = origin_tile.liquid();
    if kind == LiquidType::None || amt == 0 {
        return None;
    }

    let is_matching_liquid = |pos: TilePos| {
        world
            .get_tile(pos)
            .is_some_and(|t| !t.is_solid() && t.liquid().0 == kind && t.liquid_amount > 0)
    };

    let mut surface_y = origin.y;
    while surface_y > 0 && is_matching_liquid(TilePos::new(origin.x, surface_y - 1)) {
        surface_y -= 1;
    }

    let mut left_x = origin.x;
    while left_x > 0 && is_matching_liquid(TilePos::new(left_x - 1, surface_y)) {
        left_x -= 1;
    }

    let max_x = world.width_tiles as i32 - 1;
    let mut right_x = origin.x;
    while right_x < max_x && is_matching_liquid(TilePos::new(right_x + 1, surface_y)) {
        right_x += 1;
    }

    let max_y = world.height_tiles as i32 - 1;
    let mut tile_count = 0usize;
    for x in left_x..=right_x {
        let mut y = surface_y;
        while y <= max_y && is_matching_liquid(TilePos::new(x, y)) {
            tile_count += 1;
            y += 1;
        }
    }

    let (min_threshold, optimal_threshold) = match kind {
        LiquidType::Water | LiquidType::Lava => (75, 300),
        LiquidType::Honey => (50, 200),
        LiquidType::Shimmer | LiquidType::None => (0, 0),
    };
    let valid_for_fishing = matches!(
        kind,
        LiquidType::Water | LiquidType::Lava | LiquidType::Honey
    ) && tile_count >= min_threshold;
    let is_ocean_size = kind == LiquidType::Water && tile_count >= 1001;

    Some(FishingPoolMetrics {
        kind,
        tile_count,
        min_threshold,
        optimal_threshold,
        valid_for_fishing,
        is_ocean_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::tile::Tile;

    #[test]
    fn test_downward_liquid_flow() {
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();

        // Put full water tile at (5, 2)
        let mut tile = Tile::EMPTY;
        tile.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(5, 2), tile);
        sim.schedule_update(TilePos::new(5, 2));

        // Step simulation
        sim.step(&world);

        // Water must flow down to (5, 3)
        let below = world.get_tile(TilePos::new(5, 3)).unwrap();
        assert_eq!(below.liquid().0, LiquidType::Water);
        assert_eq!(below.liquid_amount, 255);

        let above = world.get_tile(TilePos::new(5, 2)).unwrap();
        assert_eq!(above.liquid_amount, 0);
    }

    #[test]
    fn test_water_lava_obsidian_reaction() {
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();

        // Water at (5, 2), Lava at (5, 3)
        let mut water_tile = Tile::EMPTY;
        water_tile.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(5, 2), water_tile);

        let mut lava_tile = Tile::EMPTY;
        lava_tile.set_liquid(LiquidType::Lava, 255);
        world.set_tile(TilePos::new(5, 3), lava_tile);

        sim.schedule_update(TilePos::new(5, 2));
        sim.step(&world);

        // Lower tile must become Obsidian (TileID 56) with 0 liquid
        let reacted = world.get_tile(TilePos::new(5, 3)).unwrap();
        assert!(reacted.is_active());
        assert_eq!(reacted.tile_id, 56, "Reaction must produce Obsidian block");
        assert_eq!(reacted.liquid_amount, 0);
    }

    #[test]
    fn test_water_honey_reaction() {
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();

        // Water at (5, 2), Honey at (5, 3)
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(5, 2), water);

        let mut honey = Tile::EMPTY;
        honey.set_liquid(LiquidType::Honey, 255);
        world.set_tile(TilePos::new(5, 3), honey);

        sim.schedule_update(TilePos::new(5, 2));
        sim.step(&world);

        // Lower tile must become Honey Block (TileID 229)
        let reacted = world.get_tile(TilePos::new(5, 3)).unwrap();
        assert!(reacted.is_active());
        assert_eq!(reacted.tile_id, 229, "Reaction must produce Honey Block");
        assert_eq!(reacted.liquid_amount, 0);
    }

    #[test]
    fn test_lava_honey_crispy_reaction() {
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();

        // Lava at (5, 2), Honey at (5, 3)
        let mut lava = Tile::EMPTY;
        lava.set_liquid(LiquidType::Lava, 255);
        world.set_tile(TilePos::new(5, 2), lava);

        let mut honey = Tile::EMPTY;
        honey.set_liquid(LiquidType::Honey, 255);
        world.set_tile(TilePos::new(5, 3), honey);

        sim.schedule_update(TilePos::new(5, 2));
        sim.step(&world);
        sim.step(&world);

        // Lower tile must become Crispy Honey Block (TileID 230)
        let reacted = world.get_tile(TilePos::new(5, 3)).unwrap();
        assert!(reacted.is_active());
        assert_eq!(
            reacted.tile_id, 230,
            "Reaction must produce Crispy Honey Block"
        );
        assert_eq!(reacted.liquid_amount, 0);
    }

    #[test]
    fn test_horizontal_liquid_equalization() {
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();

        // Solid floor at y=4
        for x in 0..10 {
            let mut solid = Tile::EMPTY;
            solid.set_active(true);
            world.set_tile(TilePos::new(x, 4), solid);
        }

        // Put water at (5, 3) with empty space left and right
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 180);
        world.set_tile(TilePos::new(5, 3), water);

        sim.schedule_update(TilePos::new(5, 3));
        sim.step(&world);

        // Water must disperse to left (4, 3) and right (6, 3)
        let left = world.get_tile(TilePos::new(4, 3)).unwrap();
        let right = world.get_tile(TilePos::new(6, 3)).unwrap();
        let center = world.get_tile(TilePos::new(5, 3)).unwrap();

        assert!(left.liquid_amount > 0, "Liquid must spread left");
        assert!(right.liquid_amount > 0, "Liquid must spread right");
        assert!(
            center.liquid_amount < 180,
            "Center amount must decrease as it equalizes"
        );
    }

    #[test]
    fn test_sample_entity_liquid() {
        let world = WorldMap::new(10, 10);
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 200);
        world.set_tile(TilePos::new(2, 2), water);

        let pos = WorldPos::new(2.0 * TILE_SIZE, 2.0 * TILE_SIZE);
        let state = LiquidSimulator::sample_entity_liquid(pos, Vec2::new(16.0, 16.0), &world);
        assert!(state.in_water);
        assert!(!state.in_lava);
        assert!(!state.in_honey);
        assert!(state.liquid_depth_pct > 0.7);
    }

    #[test]
    fn test_shimmer_reactions_form_clean_aetherium_preserving_walls_and_wires() {
        for other in [LiquidType::Water, LiquidType::Honey, LiquidType::Lava] {
            let world = WorldMap::new(10, 10);
            let mut sim = LiquidSimulator::new();

            let mut shimmer = Tile::EMPTY;
            shimmer.set_liquid(LiquidType::Shimmer, 255);
            world.set_tile(TilePos::new(5, 2), shimmer);

            let mut target = Tile::EMPTY;
            target.set_liquid(other, 255);
            target.wall_id = 4;
            target.wall_color = 7;
            target.wire_flags = 3;
            target.tile_color = 11;
            target._padding[0] = 0x0a | 0x14;
            target.set_slope(SlopeType::HalfBrick);
            target.set_in_active(true);
            world.set_tile(TilePos::new(5, 3), target);

            sim.schedule_update(TilePos::new(5, 2));
            sim.step(&world);

            let reacted = world.get_tile(TilePos::new(5, 3)).unwrap();
            assert!(reacted.is_active());
            assert_eq!(reacted.tile_id, 659);
            assert_eq!(reacted.liquid_amount, 0);
            assert_eq!(reacted.slope(), SlopeType::None);
            assert!(!reacted.is_in_active());
            assert_eq!(reacted.tile_color, 0);
            assert_eq!(reacted._padding[0], 0x14);
            assert_eq!(reacted.wall_id, 4);
            assert_eq!(reacted.wall_color, 7);
            assert_eq!(reacted.wire_flags, 3);
            assert_eq!(world.get_tile(TilePos::new(5, 2)).unwrap().liquid_amount, 0);
        }
    }

    #[test]
    fn test_solid_source_tile_is_skipped() {
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();

        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.tile_id = 1;
        solid.set_liquid(LiquidType::Water, 200);
        world.set_tile(TilePos::new(5, 2), solid);

        sim.schedule_update(TilePos::new(5, 2));
        sim.step(&world);

        assert_eq!(
            world.get_tile(TilePos::new(5, 2)).unwrap().liquid_amount,
            200
        );
        assert_eq!(world.get_tile(TilePos::new(5, 3)).unwrap().liquid_amount, 0);
        assert_eq!(sim.active_count(), 0);
    }

    #[test]
    fn test_downward_and_horizontal_drains_wake_adjacent_liquid() {
        // 1. Downward drain wakes left neighbor
        let world = WorldMap::new(10, 10);
        let mut sim = LiquidSimulator::new();
        for x in 2..=6 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 1;
            if x != 4 {
                world.set_tile(TilePos::new(x, 4), floor);
            }
            world.set_tile(TilePos::new(x, 5), floor);
        }
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(3, 3), water);
        world.set_tile(TilePos::new(4, 3), water);

        sim.schedule_update(TilePos::new(4, 3));
        sim.step(&world);
        sim.step(&world);

        assert!(
            world.get_tile(TilePos::new(4, 3)).unwrap().liquid_amount > 0,
            "Draining (4,3) downward must wake (3,3) so adjacent liquid flows in"
        );

        // 2. Horizontal drain wakes overhead liquid at (pos.x, pos.y - 1)
        let world2 = WorldMap::new(10, 10);
        let mut sim2 = LiquidSimulator::new();
        for x in 2..=8 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 1;
            world2.set_tile(TilePos::new(x, 5), floor);
        }
        world2.set_tile(TilePos::new(5, 4), water);
        world2.set_tile(TilePos::new(5, 3), water);

        sim2.schedule_update(TilePos::new(5, 4));
        sim2.step(&world2);
        sim2.step(&world2);

        assert!(
            world2.get_tile(TilePos::new(5, 3)).unwrap().liquid_amount < 255,
            "Horizontal spread from (5,4) must wake (5,3) above it"
        );
    }

    #[test]
    fn test_wake_rect_covers_2x2_perimeter() {
        let world = WorldMap::new(20, 20);
        let mut sim = LiquidSimulator::new();
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.tile_id = 1;
        for x in 9..=13 {
            world.set_tile(TilePos::new(x, 12), floor);
        }

        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(12, 11), water);

        sim.wake_rect(TilePos::new(11, 11), TilePos::new(10, 10));
        sim.step(&world);

        assert!(
            world.get_tile(TilePos::new(11, 11)).unwrap().liquid_amount > 0,
            "wake_rect around 2x2 must wake liquid at (12, 11)"
        );
    }

    #[test]
    fn test_sample_entity_and_point_liquid_respects_surface_and_seams() {
        let world = WorldMap::new(10, 10);
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 64);
        world.set_tile(TilePos::new(2, 2), water);

        let above = LiquidSimulator::sample_entity_liquid(
            WorldPos::new(32.0, 32.0),
            Vec2::new(16.0, 11.5),
            &world,
        );
        assert!(!above.in_water);
        assert_eq!(above.liquid_depth_pct, 0.0);

        let flush_left = LiquidSimulator::sample_entity_liquid(
            WorldPos::new(16.0, 32.0),
            Vec2::new(16.0, 16.0),
            &world,
        );
        assert!(!flush_left.in_water);

        let overlapping = LiquidSimulator::sample_entity_liquid(
            WorldPos::new(32.0, 32.0),
            Vec2::new(16.0, 13.0),
            &world,
        );
        assert!(overlapping.in_water);

        let mut thin = Tile::EMPTY;
        thin.set_liquid(LiquidType::Lava, 5);
        world.set_tile(TilePos::new(4, 4), thin);
        let thin_hit = LiquidSimulator::sample_entity_liquid(
            WorldPos::new(64.0, 64.0),
            Vec2::new(16.0, 16.0),
            &world,
        );
        assert!(thin_hit.in_lava);

        assert_eq!(
            LiquidSimulator::sample_point_liquid(WorldPos::new(40.0, 40.0), &world),
            None
        );
        assert_eq!(
            LiquidSimulator::sample_point_liquid(WorldPos::new(40.0, 46.0), &world),
            Some(LiquidType::Water)
        );
    }

    #[test]
    fn test_measure_fishing_pool_thresholds_and_overhang_rules() {
        let fill_rect = |world: &WorldMap, x0: i32, y0: i32, w: i32, h: i32, kind: LiquidType| {
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    let mut tile = Tile::EMPTY;
                    tile.set_liquid(kind, 255);
                    world.set_tile(TilePos::new(x, y), tile);
                }
            }
        };

        let small = WorldMap::new(30, 30);
        fill_rect(&small, 5, 5, 10, 7, LiquidType::Water);
        let m70 = measure_fishing_pool(&small, TilePos::new(8, 5)).unwrap();
        assert_eq!(m70.tile_count, 70);
        assert!(!m70.valid_for_fishing);

        let exact_min = WorldMap::new(30, 30);
        fill_rect(&exact_min, 5, 5, 15, 5, LiquidType::Water);
        let m75 = measure_fishing_pool(&exact_min, TilePos::new(8, 5)).unwrap();
        assert_eq!(m75.tile_count, 75);
        assert!(m75.valid_for_fishing);
        assert!(!m75.is_ocean_size);
        assert_eq!((m75.min_threshold, m75.optimal_threshold), (75, 300));

        let honey_world = WorldMap::new(30, 30);
        fill_rect(&honey_world, 2, 2, 10, 5, LiquidType::Honey);
        let mh = measure_fishing_pool(&honey_world, TilePos::new(5, 2)).unwrap();
        assert_eq!(mh.tile_count, 50);
        assert!(mh.valid_for_fishing);
        assert_eq!((mh.min_threshold, mh.optimal_threshold), (50, 200));

        let shimmer_world = WorldMap::new(30, 30);
        fill_rect(&shimmer_world, 2, 2, 10, 10, LiquidType::Shimmer);
        let ms = measure_fishing_pool(&shimmer_world, TilePos::new(5, 2)).unwrap();
        assert!(!ms.valid_for_fishing);

        let overhang = WorldMap::new(30, 30);
        fill_rect(&overhang, 10, 5, 2, 1, LiquidType::Water);
        fill_rect(&overhang, 6, 6, 10, 10, LiquidType::Water);
        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.tile_id = 1;
        overhang.set_tile(TilePos::new(9, 5), solid);
        overhang.set_tile(TilePos::new(12, 5), solid);
        let mo = measure_fishing_pool(&overhang, TilePos::new(10, 5)).unwrap();
        assert_eq!(mo.tile_count, 22);
        assert!(!mo.valid_for_fishing);

        let ocean = WorldMap::new(120, 20);
        fill_rect(&ocean, 5, 5, 101, 10, LiquidType::Water);
        let mocean = measure_fishing_pool(&ocean, TilePos::new(10, 5)).unwrap();
        assert_eq!(mocean.tile_count, 1010);
        assert!(mocean.valid_for_fishing);
        assert!(mocean.is_ocean_size);
    }

    #[test]
    fn test_lava_melts_grass_wood_platform_regular_torch_and_pots_while_sparing_safe_styles() {
        let mut world = WorldMap::new(24, 24);

        // Grass plant (3), Wood Platform (19 style 0), Regular Torch (4 style 0),
        // Cobweb (51), Vine (52), Daybloom herb (82 style 0)
        for (x, tile_id, fx, fy) in [
            (2, 3u16, 0i16, 0i16),
            (3, 19, 0, 0),
            (4, 4, 0, 0),
            (5, 51, 0, 0),
            (6, 52, 0, 0),
            (7, 82, 0, 0),
        ] {
            let pos = TilePos::new(x, 10);
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = tile_id;
            tile.frame_x = fx;
            tile.frame_y = fy;
            world.set_tile(pos, tile);
            assert_eq!(
                apply_liquid_tile_melt(&mut world, pos, LiquidType::Lava),
                Some(tile_id),
                "Lava must melt tile {tile_id}"
            );
            assert!(!world.get_tile(pos).unwrap().is_active());
        }

        // 2x2 Pot (28) melts atomically across all 4 cells
        let pot_origin = TilePos::new(10, 10);
        for dy in 0..2 {
            for dx in 0..2 {
                let mut pot = Tile::EMPTY;
                pot.set_active(true);
                pot.tile_id = 28;
                pot.frame_x = (dx * 18) as i16;
                pot.frame_y = (dy * 18) as i16;
                world.set_tile(TilePos::new(pot_origin.x + dx, pot_origin.y + dy), pot);
            }
        }
        assert_eq!(
            apply_liquid_tile_melt(&mut world, TilePos::new(11, 11), LiquidType::Lava),
            Some(28)
        );
        for dy in 0..2 {
            for dx in 0..2 {
                assert!(!world
                    .get_tile(TilePos::new(pot_origin.x + dx, pot_origin.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Lava-safe tiles must be spared: Stone (1), Obsidian Platform (19 style 13),
        // Demon/Cursed/Ichor/Ultrabright/Bone/Aether torches, and Fireblossom (82 style 6)
        for (x, tile_id, fx, fy) in [
            (14, 1u16, 0i16, 0i16),
            (15, 19, 0, 13 * 18),
            (16, 4, 0, 7 * 22),
            (17, 4, 0, 8 * 22),
            (18, 4, 0, 11 * 22),
            (19, 4, 0, 12 * 22),
            (20, 4, 0, 13 * 22),
            (21, 82, 6 * 18, 0),
        ] {
            let pos = TilePos::new(x, 10);
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = tile_id;
            tile.frame_x = fx;
            tile.frame_y = fy;
            world.set_tile(pos, tile);
            assert_eq!(
                apply_liquid_tile_melt(&mut world, pos, LiquidType::Lava),
                None,
                "Lava must spare safe tile {tile_id} ({fx},{fy})"
            );
            assert!(world.get_tile(pos).unwrap().is_active());
        }
    }

    #[test]
    fn test_water_pops_regular_torch_while_sparing_waterproof_torches_and_flows_in_sim() {
        let mut world = WorldMap::new(20, 20);

        // Regular Torch (style 0) pops in water
        let reg_pos = TilePos::new(4, 6);
        let mut reg_torch = Tile::EMPTY;
        reg_torch.set_active(true);
        reg_torch.tile_id = 4;
        reg_torch.frame_y = 0;
        world.set_tile(reg_pos, reg_torch);
        assert_eq!(
            apply_liquid_tile_melt(&mut world, reg_pos, LiquidType::Water),
            Some(4)
        );
        assert!(!world.get_tile(reg_pos).unwrap().is_active());

        // Waterproof torches (Cursed 8, Ichor 11, Ultrabright 12, Bone 13, Coral 17, Aether 23) survive
        for (idx, style) in [8i16, 11, 12, 13, 17, 23].into_iter().enumerate() {
            let pos = TilePos::new(6 + idx as i32, 6);
            let mut torch = Tile::EMPTY;
            torch.set_active(true);
            torch.tile_id = 4;
            torch.frame_y = style * 22;
            world.set_tile(pos, torch);
            assert_eq!(
                apply_liquid_tile_melt(&mut world, pos, LiquidType::Water),
                None,
                "Water must spare waterproof torch style {style}"
            );
            assert!(world.get_tile(pos).unwrap().is_active());
        }

        // End-to-end simulator check: water falls onto regular torch (pops it) vs Coral torch (spares it)
        let sim_world = WorldMap::new(16, 16);
        let mut sim = LiquidSimulator::new();

        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        sim_world.set_tile(TilePos::new(4, 3), water);
        sim_world.set_tile(TilePos::new(8, 3), water);

        let mut normal_torch = Tile::EMPTY;
        normal_torch.set_active(true);
        normal_torch.tile_id = 4;
        normal_torch.frame_y = 0;
        sim_world.set_tile(TilePos::new(4, 4), normal_torch);

        let mut coral_torch = Tile::EMPTY;
        coral_torch.set_active(true);
        coral_torch.tile_id = 4;
        coral_torch.frame_y = 17 * 22;
        sim_world.set_tile(TilePos::new(8, 4), coral_torch);

        sim.schedule_update(TilePos::new(4, 3));
        sim.schedule_update(TilePos::new(8, 3));
        sim.step(&sim_world);

        let popped = sim_world.get_tile(TilePos::new(4, 4)).unwrap();
        assert!(!popped.is_active(), "Falling water must pop regular torch");
        assert_eq!(popped.liquid(), (LiquidType::Water, 255));

        let spared = sim_world.get_tile(TilePos::new(8, 4)).unwrap();
        assert!(spared.is_active(), "Falling water must spare Coral torch");
        assert_eq!(spared.tile_id, 4);
        assert_eq!(spared.liquid(), (LiquidType::Water, 255));

        // Lava flowing downward melts wood platform (19 style 0)
        let mut lava = Tile::EMPTY;
        lava.set_liquid(LiquidType::Lava, 255);
        sim_world.set_tile(TilePos::new(12, 3), lava);
        let mut wood_plat = Tile::EMPTY;
        wood_plat.set_active(true);
        wood_plat.tile_id = 19;
        wood_plat.frame_y = 0;
        sim_world.set_tile(TilePos::new(12, 4), wood_plat);

        sim.schedule_update(TilePos::new(12, 3));
        sim.step(&sim_world);
        sim.step(&sim_world);
        let melted = sim_world.get_tile(TilePos::new(12, 4)).unwrap();
        assert!(!melted.is_active(), "Flowing lava must melt wood platform");
        assert_eq!(melted.liquid().0, LiquidType::Lava);
        assert!(melted.liquid_amount > 0);
    }
}
