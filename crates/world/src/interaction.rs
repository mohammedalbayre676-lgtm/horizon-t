//! Interactive block mining, hardness tables, tile damage accumulation, and placement rules.

use crate::tile::Tile;
use crate::tile_framing::compute_tile_frame;
use crate::world_map::WorldMap;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use terraria_core::constants::TILE_SIZE;
use terraria_core::prelude::{ItemId, TileId, TilePos, WorldPos};

/// Terraria vertical world elevation layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldLayer {
    Sky,
    Surface,
    Underground,
    Caverns,
    Underworld,
}

/// Resolves the depth layer according to world header surface and rock layer thresholds.
pub fn get_world_layer(
    tile_y: i32,
    surface_layer: f64,
    rock_layer: f64,
    max_y: i32,
) -> WorldLayer {
    let surf = surface_layer as i32;
    let rock = rock_layer as i32;
    if tile_y < surf - 150 {
        WorldLayer::Sky
    } else if tile_y < surf {
        WorldLayer::Surface
    } else if tile_y < rock {
        WorldLayer::Underground
    } else if tile_y < max_y - 200 {
        WorldLayer::Caverns
    } else {
        WorldLayer::Underworld
    }
}

/// Returns the minimum pickaxe power percentage required to damage a tile.
pub fn get_min_pickaxe_power(tile_id: u16) -> i32 {
    match tile_id {
        // Dirt, Mud, Plants, Torches, Wood, Platforms (0%)
        0 | 2 | 3 | 4 | 10 | 11 | 18 | 19 | 28 | 30 | 40 | 51 | 53 | 60 | 70 => 0,
        // Stone, Copper Ore, Tin Ore (35%)
        1 | 7 | 166 => 35,
        // Iron Ore, Lead Ore (40%)
        6 | 167 => 40,
        // Silver Ore, Tungsten Ore (45%)
        9 | 168 => 45,
        // Gold Ore, Platinum Ore, Meteorite (50%)
        8 | 23 | 169 => 50,
        // Demonite Ore, Crimtane Ore (55%)
        22 | 204 => 55,
        // Ebonstone, Crimstone (65%)
        25 | 203 => 65,
        _ => 0,
    }
}

/// Manages tile mining progress, block durability, and authentic drop tables.
#[derive(Default)]
pub struct TileInteractionManager {
    /// Accumulated mining damage per tile coordinate [0..100%].
    pub damage_map: HashMap<TilePos, i32>,
}

impl TileInteractionManager {
    pub fn new() -> Self {
        Self {
            damage_map: HashMap::new(),
        }
    }

    /// Attempts to strike/mine a tile at `pos` with a tool of `pickaxe_power` or `axe_power`.
    /// Returns `Some((dropped_item_id, stack))` if the tile broke.
    pub fn mine_tile(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        pickaxe_power: i32,
        axe_power: i32,
    ) -> Option<(ItemId, i32)> {
        let tile = match world.get_tile(pos) {
            Some(t) if t.is_active() => t,
            _ => {
                self.damage_map.remove(&pos);
                return None;
            }
        };

        let tile_id = tile.tile_id;
        let is_tree = tile_id == 5;

        // Tree requires axe power; standard blocks require pickaxe power
        let effective_power = if is_tree {
            if axe_power <= 0 {
                return None;
            }
            axe_power
        } else if tile_id == 4 || tile_id == 3 || tile_id == 28 {
            // Torches, plants, and pots break in 1 hit
            100
        } else {
            let min_power = get_min_pickaxe_power(tile_id);
            if pickaxe_power < min_power {
                // Tool lacks sufficient pickaxe power (e.g. Copper Pickaxe vs Gold/Demonite Ore)
                return None;
            }
            pickaxe_power
        };

        let current_damage = self.damage_map.entry(pos).or_insert(0);
        *current_damage += effective_power;

        let hardness = get_tile_hardness(tile_id);
        let break_threshold = (hardness * 100.0) as i32;

        if *current_damage >= break_threshold {
            self.damage_map.remove(&pos);

            // Clear tile from world map
            let mut empty_tile = tile;
            empty_tile.set_active(false);
            empty_tile.tile_id = 0;
            empty_tile.frame_x = -1;
            empty_tile.frame_y = -1;
            world.set_tile(pos, empty_tile);

            // Re-frame adjacent neighbor tiles
            update_neighbor_frames(world, pos.x, pos.y);

            // Cascade upward if a tree trunk (Tile 5) or the ground supporting a tree was broken
            let mut extra_wood = 0;
            let mut check_y = pos.y - 1;
            while check_y >= 0 {
                let above_pos = TilePos::new(pos.x, check_y);
                if let Some(above_tile) = world.get_tile(above_pos) {
                    if above_tile.is_active() && above_tile.tile_id == 5 {
                        let mut cleared = above_tile;
                        cleared.set_active(false);
                        cleared.tile_id = 0;
                        cleared.frame_x = -1;
                        cleared.frame_y = -1;
                        world.set_tile(above_pos, cleared);
                        extra_wood += 2;
                        // Also clear left/right tree branches or roots attached to this trunk tile
                        for branch_dx in [-1, 1] {
                            let bpos = TilePos::new(pos.x + branch_dx, check_y);
                            if let Some(btile) = world.get_tile(bpos) {
                                if btile.is_active() && btile.tile_id == 5 {
                                    let mut bcleared = btile;
                                    bcleared.set_active(false);
                                    bcleared.tile_id = 0;
                                    bcleared.frame_x = -1;
                                    bcleared.frame_y = -1;
                                    world.set_tile(bpos, bcleared);
                                    extra_wood += 1;
                                }
                            }
                        }
                        check_y -= 1;
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            }

            // Determine drop
            let drop = get_tile_drop(tile_id);
            if is_tree && extra_wood > 0 {
                return Some((ItemId::WOOD, 2 + extra_wood));
            }
            return drop;
        }

        None
    }

    /// Verifies whether `tile_id` can lawfully be placed at `pos` according to Terraria placement rules.
    pub fn can_place_tile(
        world: &WorldMap,
        pos: TilePos,
        tile_id: TileId,
        player_pos: WorldPos,
        player_size: Vec2,
    ) -> bool {
        // Must be in bounds
        if pos.x < 0
            || pos.x >= world.width_tiles as i32
            || pos.y < 0
            || pos.y >= world.height_tiles as i32
        {
            return false;
        }

        // Target tile must be empty
        let current_tile = match world.get_tile(pos) {
            Some(t) => t,
            None => return false,
        };

        if current_tile.is_active() {
            return false;
        }

        // Solid tiles cannot intersect player's bounding box
        let is_solid = tile_id != TileId::TORCH && tile_id != TileId::new(19); // Platform / Torch are passable
        if is_solid {
            let tile_px = pos.x as f32 * TILE_SIZE;
            let tile_py = pos.y as f32 * TILE_SIZE;

            let player_left = player_pos.x();
            let player_right = player_left + player_size.x;
            let player_top = player_pos.y();
            let player_bottom = player_top + player_size.y;

            let tile_left = tile_px;
            let tile_right = tile_px + TILE_SIZE;
            let tile_top = tile_py;
            let tile_bottom = tile_py + TILE_SIZE;

            let overlaps = player_left < tile_right
                && player_right > tile_left
                && player_top < tile_bottom
                && player_bottom > tile_top;

            if overlaps {
                return false;
            }
        }

        // Must attach to an adjacent solid block OR have a background wall
        if current_tile.wall_id > 0 {
            return true;
        }

        let neighbors = [
            TilePos::new(pos.x, pos.y - 1), // Up
            TilePos::new(pos.x, pos.y + 1), // Down
            TilePos::new(pos.x - 1, pos.y), // Left
            TilePos::new(pos.x + 1, pos.y), // Right
        ];

        neighbors
            .iter()
            .any(|&npos| world.get_tile(npos).is_some_and(|t| t.is_active()))
    }

    /// Places a block or multi-tile furniture object at `pos` in the world and automatically sets frames.
    pub fn place_tile(world: &WorldMap, pos: TilePos, tile_id: TileId) -> bool {
        match tile_id.0 {
            // Torch (1x1 frame-important)
            4 => {
                let mut t = world.get_tile(pos).unwrap_or(Tile::EMPTY);
                t.set_active(true);
                t.tile_id = 4;
                t.frame_x = 0;
                t.frame_y = 0;
                world.set_tile(pos, t);
                true
            }
            // Platform (1x1 frame-important)
            19 => {
                let mut t = world.get_tile(pos).unwrap_or(Tile::EMPTY);
                t.set_active(true);
                t.tile_id = 19;
                t.frame_x = 0;
                t.frame_y = 0;
                world.set_tile(pos, t);
                true
            }
            // Closed Door (1x3 multi-tile)
            10 => {
                for dy in 0..3 {
                    let p = TilePos::new(pos.x, pos.y - (2 - dy));
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.tile_id = 10;
                    t.frame_x = 0;
                    t.frame_y = (dy * 18) as i16;
                    world.set_tile(p, t);
                }
                true
            }
            // Chair (1x2 multi-tile)
            15 => {
                for dy in 0..2 {
                    let p = TilePos::new(pos.x, pos.y - (1 - dy));
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.tile_id = 15;
                    t.frame_x = 0;
                    t.frame_y = (dy * 18) as i16;
                    world.set_tile(p, t);
                }
                true
            }
            // Work Bench (2x1 multi-tile)
            18 => {
                for dx in 0..2 {
                    let p = TilePos::new(pos.x + dx, pos.y);
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.tile_id = 18;
                    t.frame_x = (dx * 18) as i16;
                    t.frame_y = 0;
                    world.set_tile(p, t);
                }
                true
            }
            // Anvil (2x1 multi-tile)
            16 => {
                for dx in 0..2 {
                    let p = TilePos::new(pos.x + dx, pos.y);
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.tile_id = 16;
                    t.frame_x = (dx * 18) as i16;
                    t.frame_y = 0;
                    world.set_tile(p, t);
                }
                true
            }
            // Table (3x2 multi-tile)
            14 => {
                for dy in 0..2 {
                    for dx in 0..3 {
                        let p = TilePos::new(pos.x + dx, pos.y - (1 - dy));
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.tile_id = 14;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Chest (2x2 multi-tile)
            21 => {
                for dy in 0..2 {
                    for dx in 0..2 {
                        let p = TilePos::new(pos.x + dx, pos.y + dy);
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.tile_id = 21;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Standard 1x1 terrain block
            _ => {
                let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
                tile.set_active(true);
                tile.tile_id = tile_id.0;
                tile.frame_x = -1;
                tile.frame_y = -1;

                world.set_tile(pos, tile);

                // Compute frame for placed tile and neighbors
                let (fx, fy) = compute_tile_frame(world, pos.x, pos.y);
                tile.frame_x = fx;
                tile.frame_y = fy;
                world.set_tile(pos, tile);

                update_neighbor_frames(world, pos.x, pos.y);
                true
            }
        }
    }
}

/// Re-computes framing for the 4 cardinal neighbors of (x, y).
fn update_neighbor_frames(world: &WorldMap, x: i32, y: i32) {
    let neighbors = [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)];
    for (nx, ny) in neighbors {
        let npos = TilePos::new(nx, ny);
        if let Some(mut ntile) = world.get_tile(npos) {
            if ntile.is_active() {
                let (nfx, nfy) = compute_tile_frame(world, nx, ny);
                ntile.frame_x = nfx;
                ntile.frame_y = nfy;
                world.set_tile(npos, ntile);
            }
        }
    }
}

/// Returns authentic block hardness multiplier.
pub fn get_tile_hardness(tile_id: u16) -> f32 {
    match tile_id {
        0 => 1.0,       // Dirt: 100 hits
        1 => 1.5,       // Stone: 150 hits
        2 => 1.0,       // Grass
        3 => 0.0,       // Plants: instant
        4 => 0.0,       // Torches: instant
        5 => 1.0,       // Trees: 100 axe hits
        6 => 1.5,       // Iron Ore
        7 => 1.2,       // Copper Ore
        8 => 2.0,       // Gold Ore
        9 => 1.8,       // Silver Ore
        10 | 11 => 1.0, // Doors
        18 => 1.0,      // Work Bench
        19 => 0.5,      // Platform
        30 => 1.0,      // Wood tile
        _ => 1.0,
    }
}

/// Resolves the authentic item dropped when a tile is mined.
pub fn get_tile_drop(tile_id: u16) -> Option<(ItemId, i32)> {
    match tile_id {
        0 | 2 => Some((ItemId::DIRT_BLOCK, 1)), // Dirt & Grass drop Dirt Block
        1 => Some((ItemId::STONE_BLOCK, 1)),    // Stone drops Stone Block
        4 => Some((ItemId::TORCH, 1)),          // Torch
        5 => Some((ItemId::WOOD, 2)),           // Trees drop Wood
        6 => Some((ItemId::new(11), 1)),        // Iron Ore
        7 => Some((ItemId::new(12), 1)),        // Copper Ore
        8 => Some((ItemId::new(13), 1)),        // Gold Ore
        9 => Some((ItemId::new(14), 1)),        // Silver Ore
        10 | 11 => Some((ItemId::new(25), 1)),  // Wood Door
        18 => Some((ItemId::new(36), 1)),       // Work Bench
        19 => Some((ItemId::new(94), 1)),       // Wood Platform
        22 => Some((ItemId::DEMONITE_ORE, 1)),   // Demonite Ore
        28 => Some((ItemId::TORCH, 2)),          // Pot drops torches/loot
        30 => Some((ItemId::WOOD, 1)),          // Wood tile drops Wood
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mine_dirt_block() {
        let world = WorldMap::new(10, 10);
        let mut interaction = TileInteractionManager::new();

        let pos = TilePos::new(3, 3);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 0; // Dirt
        world.set_tile(pos, tile);

        // Strike with Copper Pickaxe (power 35)
        let hit1 = interaction.mine_tile(&world, pos, 35, 0);
        assert_eq!(hit1, None); // 35 / 100: not broken yet
        assert!(world.get_tile(pos).unwrap().is_active());

        let hit2 = interaction.mine_tile(&world, pos, 35, 0);
        assert_eq!(hit2, None); // 70 / 100: not broken yet

        let hit3 = interaction.mine_tile(&world, pos, 35, 0);
        // 105 / 100: breaks!
        assert_eq!(hit3, Some((ItemId::DIRT_BLOCK, 1)));
        assert!(!world.get_tile(pos).unwrap().is_active());
    }

    #[test]
    fn test_can_place_tile_rules() {
        let world = WorldMap::new(10, 10);
        // Place solid ground at (5, 6)
        let mut ground = Tile::EMPTY;
        ground.set_active(true);
        ground.tile_id = 1; // Stone
        world.set_tile(TilePos::new(5, 6), ground);

        let player_pos = WorldPos::new(100.0, 100.0);
        let player_size = Vec2::new(20.0, 42.0);

        // Can place directly above ground at (5, 5)
        let can_place = TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(5, 5),
            TileId::DIRT,
            player_pos,
            player_size,
        );
        assert!(can_place, "Tile adjacent to ground must be placeable");

        // Cannot place in empty sky at (2, 2) with no neighbors or walls
        let floating_sky = TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(2, 2),
            TileId::DIRT,
            player_pos,
            player_size,
        );
        assert!(
            !floating_sky,
            "Floating sky tile without neighbors or walls cannot be placed"
        );
    }

    #[test]
    fn test_pickaxe_power_ore_gating() {
        let world = WorldMap::new(10, 10);
        let mut interaction = TileInteractionManager::new();

        // Place Gold Ore (Tile 8, requires 50% pickaxe power)
        let gold_pos = TilePos::new(4, 4);
        let mut gold_tile = Tile::EMPTY;
        gold_tile.set_active(true);
        gold_tile.tile_id = 8;
        world.set_tile(gold_pos, gold_tile);

        // Strike with Copper Pickaxe (power 35) -> Should FAIL (return None, 0 damage)
        let fail_hit = interaction.mine_tile(&world, gold_pos, 35, 0);
        assert_eq!(fail_hit, None);
        assert_eq!(interaction.damage_map.get(&gold_pos), None, "Copper Pickaxe cannot damage Gold Ore");

        // Strike with Gold Pickaxe (power 55) -> Should SUCCEED in damaging and breaking
        let hit1 = interaction.mine_tile(&world, gold_pos, 55, 0);
        assert_eq!(hit1, None); // 55 / 200: damaged
        assert_eq!(interaction.damage_map.get(&gold_pos), Some(&55));

        interaction.mine_tile(&world, gold_pos, 55, 0); // 110 / 200
        interaction.mine_tile(&world, gold_pos, 55, 0); // 165 / 200
        let break_hit = interaction.mine_tile(&world, gold_pos, 55, 0); // 220 / 200 -> broke!

        assert_eq!(break_hit, Some((ItemId::new(13), 1))); // Gold Ore item
        assert!(!world.get_tile(gold_pos).unwrap().is_active());
    }

    #[test]
    fn test_world_layer_classification() {
        let surface_layer = 337.0;
        let rock_layer = 427.0;
        let max_y = 1200;

        assert_eq!(get_world_layer(50, surface_layer, rock_layer, max_y), WorldLayer::Sky);
        assert_eq!(get_world_layer(250, surface_layer, rock_layer, max_y), WorldLayer::Surface);
        assert_eq!(get_world_layer(380, surface_layer, rock_layer, max_y), WorldLayer::Underground);
        assert_eq!(get_world_layer(500, surface_layer, rock_layer, max_y), WorldLayer::Caverns);
        assert_eq!(get_world_layer(1100, surface_layer, rock_layer, max_y), WorldLayer::Underworld);
    }
}
