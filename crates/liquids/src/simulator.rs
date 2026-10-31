//! Cellular automata liquid settling and flow simulation.

use std::collections::HashSet;
use terraria_core::prelude::{LiquidType, TilePos, MAX_LIQUID_LEVEL};
use terraria_world::prelude::WorldMap;
use crate::reactions::resolve_liquid_reaction;

pub struct LiquidSimulator {
    active_tiles: HashSet<TilePos>,
    next_active_tiles: HashSet<TilePos>,
}

impl LiquidSimulator {
    pub fn new() -> Self {
        Self {
            active_tiles: HashSet::new(),
            next_active_tiles: HashSet::new(),
        }
    }

    /// Mark a tile position as containing un-settled liquid.
    pub fn schedule_update(&mut self, pos: TilePos) {
        self.active_tiles.insert(pos);
    }

    /// Advance liquid simulation by one tick.
    pub fn step(&mut self, world: &WorldMap) {
        self.next_active_tiles.clear();

        for &pos in &self.active_tiles {
            let Some(mut tile) = world.get_tile(pos) else { continue };
            let (kind, amount) = tile.liquid();
            if kind == LiquidType::None || amount == 0 {
                continue;
            }

            // Check downward flow first
            let below_pos = TilePos::new(pos.x, pos.y + 1);
            if let Some(mut below_tile) = world.get_tile(below_pos) {
                if !below_tile.is_solid() {
                    let (b_kind, b_amount) = below_tile.liquid();
                    if b_kind != LiquidType::None && b_kind != kind {
                        // Reaction check
                        if let Some(solid_tile_id) = resolve_liquid_reaction(kind, b_kind) {
                            below_tile.tile_id = solid_tile_id.as_u16();
                            below_tile.set_active(true);
                            below_tile.set_liquid(LiquidType::None, 0);
                            world.set_tile(below_pos, below_tile);
                            continue;
                        }
                    }

                    let available_space = MAX_LIQUID_LEVEL.saturating_sub(b_amount);
                    if available_space > 0 {
                        let transfer = amount.min(available_space);
                        tile.set_liquid(kind, amount - transfer);
                        below_tile.set_liquid(kind, b_amount + transfer);
                        world.set_tile(pos, tile);
                        world.set_tile(below_pos, below_tile);
                        self.next_active_tiles.insert(pos);
                        self.next_active_tiles.insert(below_pos);
                        continue;
                    }
                }
            }
        }

        std::mem::swap(&mut self.active_tiles, &mut self.next_active_tiles);
    }
}
