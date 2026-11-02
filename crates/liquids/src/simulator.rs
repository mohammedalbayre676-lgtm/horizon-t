//! Cellular automata liquid settling and flow simulation.

use crate::reactions::resolve_liquid_reaction;
use glam::Vec2;
use std::collections::HashSet;
use terraria_core::prelude::{LiquidType, TilePos, WorldPos, MAX_LIQUID_LEVEL, TILE_SIZE};
use terraria_world::prelude::WorldMap;

/// Liquid state of the player inside the game world.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerLiquidState {
    pub in_water: bool,
    pub in_lava: bool,
    pub in_honey: bool,
    pub in_shimmer: bool,
    pub liquid_depth_pct: f32,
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
            let (kind, amount) = tile.liquid();
            if kind == LiquidType::None || amount == 0 {
                continue;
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
                            below_tile.tile_id = solid_tile_id.as_u16();
                            below_tile.set_active(true);
                            below_tile.set_liquid(LiquidType::None, 0);
                            world.set_tile(below_pos, below_tile);

                            // Consume falling liquid
                            tile.set_liquid(LiquidType::None, 0);
                            world.set_tile(pos, tile);

                            Self::wake_neighbors_into(below_pos, &mut self.next_active_tiles);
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
                            tile.set_liquid(kind, amount - transfer);
                            below_tile.set_liquid(kind, b_amount + transfer);
                            world.set_tile(pos, tile);
                            world.set_tile(below_pos, below_tile);

                            self.next_active_tiles.insert(pos);
                            self.next_active_tiles.insert(below_pos);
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

            let mut left_tile = world.get_tile(left_pos);
            let mut right_tile = world.get_tile(right_pos);

            // A. Check horizontal reactions first
            let mut reacted = false;
            if let Some(mut lt) = left_tile {
                let (l_kind, l_amt) = lt.liquid();
                if l_kind != LiquidType::None && l_kind != kind && l_amt > 0 {
                    if let Some(solid_id) = resolve_liquid_reaction(kind, l_kind) {
                        lt.tile_id = solid_id.as_u16();
                        lt.set_active(true);
                        lt.set_liquid(LiquidType::None, 0);
                        world.set_tile(left_pos, lt);

                        // Consume 1 unit of reacting liquid
                        let new_amt = amount.saturating_sub(64);
                        if new_amt == 0 {
                            tile.set_liquid(LiquidType::None, 0);
                        } else {
                            tile.set_liquid(kind, new_amt);
                        }
                        world.set_tile(pos, tile);

                        Self::wake_neighbors_into(left_pos, &mut self.next_active_tiles);
                        reacted = true;
                    }
                }
            }
            if reacted {
                continue;
            }

            if let Some(mut rt) = right_tile {
                let (r_kind, r_amt) = rt.liquid();
                if r_kind != LiquidType::None && r_kind != kind && r_amt > 0 {
                    if let Some(solid_id) = resolve_liquid_reaction(kind, r_kind) {
                        rt.tile_id = solid_id.as_u16();
                        rt.set_active(true);
                        rt.set_liquid(LiquidType::None, 0);
                        world.set_tile(right_pos, rt);

                        let new_amt = amount.saturating_sub(64);
                        if new_amt == 0 {
                            tile.set_liquid(LiquidType::None, 0);
                        } else {
                            tile.set_liquid(kind, new_amt);
                        }
                        world.set_tile(pos, tile);

                        Self::wake_neighbors_into(right_pos, &mut self.next_active_tiles);
                        reacted = true;
                    }
                }
            }
            if reacted {
                continue;
            }

            // B. Horizontal Flow Equalization
            left_tile = world.get_tile(left_pos);
            right_tile = world.get_tile(right_pos);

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

            if can_flow_left && can_flow_right {
                let mut lt = left_tile.unwrap();
                let mut rt = right_tile.unwrap();
                let diff_l = (amount - lt.liquid_amount) / 3;
                let diff_r = (amount - rt.liquid_amount) / 3;
                let transfer_l = diff_l.min(rate_limit);
                let transfer_r = diff_r.min(rate_limit);

                if transfer_l > 0 || transfer_r > 0 {
                    let total_transfer = transfer_l + transfer_r;
                    tile.set_liquid(kind, amount - total_transfer);
                    lt.set_liquid(kind, lt.liquid_amount + transfer_l);
                    rt.set_liquid(kind, rt.liquid_amount + transfer_r);

                    world.set_tile(pos, tile);
                    world.set_tile(left_pos, lt);
                    world.set_tile(right_pos, rt);

                    self.next_active_tiles.insert(pos);
                    self.next_active_tiles.insert(left_pos);
                    self.next_active_tiles.insert(right_pos);
                }
            } else if can_flow_left {
                let mut lt = left_tile.unwrap();
                let diff = (amount - lt.liquid_amount) / 2;
                let transfer = diff.min(rate_limit);
                if transfer > 0 {
                    tile.set_liquid(kind, amount - transfer);
                    lt.set_liquid(kind, lt.liquid_amount + transfer);

                    world.set_tile(pos, tile);
                    world.set_tile(left_pos, lt);

                    self.next_active_tiles.insert(pos);
                    self.next_active_tiles.insert(left_pos);
                }
            } else if can_flow_right {
                let mut rt = right_tile.unwrap();
                let diff = (amount - rt.liquid_amount) / 2;
                let transfer = diff.min(rate_limit);
                if transfer > 0 {
                    tile.set_liquid(kind, amount - transfer);
                    rt.set_liquid(kind, rt.liquid_amount + transfer);

                    world.set_tile(pos, tile);
                    world.set_tile(right_pos, rt);

                    self.next_active_tiles.insert(pos);
                    self.next_active_tiles.insert(right_pos);
                }
            }
        }

        std::mem::swap(&mut self.active_tiles, &mut self.next_active_tiles);
    }

    fn wake_neighbors_into(pos: TilePos, dest: &mut HashSet<TilePos>) {
        dest.insert(pos);
        dest.insert(TilePos::new(pos.x, pos.y - 1));
        dest.insert(TilePos::new(pos.x, pos.y + 1));
        dest.insert(TilePos::new(pos.x - 1, pos.y));
        dest.insert(TilePos::new(pos.x + 1, pos.y));
    }

    /// Evaluates if an entity's AABB is currently submerged in liquid and returns its liquid state.
    pub fn sample_entity_liquid(
        pos: WorldPos,
        size: Vec2,
        world: &WorldMap,
    ) -> PlayerLiquidState {
        let min_tx = (pos.x() / TILE_SIZE).floor() as i32;
        let max_tx = ((pos.x() + size.x) / TILE_SIZE).floor() as i32;
        let min_ty = (pos.y() / TILE_SIZE).floor() as i32;
        let max_ty = ((pos.y() + size.y) / TILE_SIZE).floor() as i32;

        let mut in_water = false;
        let mut in_lava = false;
        let mut in_honey = false;
        let mut in_shimmer = false;
        let mut max_amount = 0u8;

        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                    let (kind, amt) = tile.liquid();
                    if amt > 20 {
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
        }

        PlayerLiquidState {
            in_water,
            in_lava,
            in_honey,
            in_shimmer,
            liquid_depth_pct: (max_amount as f32 / 255.0).clamp(0.0, 1.0),
        }
    }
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
        assert_eq!(reacted.tile_id, 230, "Reaction must produce Crispy Honey Block");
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
}
