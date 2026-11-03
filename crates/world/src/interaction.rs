//! Interactive block mining, hardness tables, tile damage accumulation, and placement rules.

use crate::tile::Tile;
use crate::tile_framing::{compute_tile_frame, is_frame_important};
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
        let is_tree = is_tree_tile(tile_id);

        // Tree requires axe power; standard blocks require pickaxe power
        let effective_power = if is_tree {
            if axe_power <= 0 {
                return None;
            }
            axe_power
        } else if matches!(tile_id, 3 | 4 | 28 | 73 | 82 | 83 | 84 | 185 | 186 | 187) {
            // Torches, plants, bushes, herbs, ambient rocks, and pots break in 1 hit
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

            // Clear all sibling tiles if this is a multi-tile furniture/ambient object
            clear_multitile_object(world, pos, tile);

            // Re-frame adjacent neighbor tiles
            update_neighbor_frames(world, pos.x, pos.y);

            // Cascade full tree if a tree tile (Tile 5) or the ground supporting a tree was broken
            let mut extra_wood = 0;
            if is_tree {
                extra_wood += fell_tree_at(world, pos);
            } else {
                let above_pos = TilePos::new(pos.x, pos.y - 1);
                if let Some(above_tile) = world.get_tile(above_pos) {
                    if above_tile.is_active() {
                        if is_tree_tile(above_tile.tile_id) {
                            extra_wood += fell_tree_at(world, above_pos);
                        } else if matches!(
                            above_tile.tile_id,
                            3 | 20 | 27 | 28 | 73 | 82 | 83 | 84 | 185 | 186 | 187
                        ) {
                            let mut cleared = above_tile;
                            cleared.set_active(false);
                            cleared.tile_id = 0;
                            cleared.frame_x = -1;
                            cleared.frame_y = -1;
                            world.set_tile(above_pos, cleared);
                            clear_multitile_object(world, above_pos, above_tile);
                        }
                    }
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
            if ntile.is_active() && !is_frame_important(ntile.tile_id) {
                let (nfx, nfy) = compute_tile_frame(world, nx, ny);
                ntile.frame_x = nfx;
                ntile.frame_y = nfy;
                world.set_tile(npos, ntile);
            }
        }
    }
}

#[inline]
pub fn is_tree_tile(tile_id: u16) -> bool {
    matches!(tile_id, 5 | 72 | 323 | 583..=589 | 596 | 616 | 634)
}

/// Fells an entire tree connected to `start_pos` (all trunk, branch, root, and canopy tiles)
/// and returns the bonus wood count from cleared tree segments.
fn fell_tree_at(world: &WorldMap, start_pos: TilePos) -> i32 {
    let mut trunk_x = start_pos.x;
    for candidate_x in [start_pos.x, start_pos.x - 1, start_pos.x + 1] {
        let above = world
            .get_tile(TilePos::new(candidate_x, start_pos.y - 1))
            .map(|t| t.is_active() && is_tree_tile(t.tile_id))
            .unwrap_or(false);
        let below = world
            .get_tile(TilePos::new(candidate_x, start_pos.y + 1))
            .map(|t| t.is_active() && is_tree_tile(t.tile_id))
            .unwrap_or(false);
        if above || below {
            trunk_x = candidate_x;
            break;
        }
    }

    let mut extra_wood = 0;

    // 1. Clear all connected tree trunk/branch/crown tiles upward from start_pos.y
    let mut cy = start_pos.y;
    while cy >= 0 {
        let mut any_in_row = false;
        for tx in (trunk_x - 1)..=(trunk_x + 1) {
            let tpos = TilePos::new(tx, cy);
            if let Some(mut t) = world.get_tile(tpos) {
                if t.is_active() && is_tree_tile(t.tile_id) {
                    any_in_row = true;
                    if tpos != start_pos {
                        t.set_active(false);
                        t.tile_id = 0;
                        t.frame_x = 0;
                        t.frame_y = 0;
                        world.set_tile(tpos, t);
                        extra_wood += 2;
                    }
                }
            }
        }
        if !any_in_row && cy < start_pos.y {
            break;
        }
        cy -= 1;
    }

    // 2. Also clear attached side root flare tiles at start_pos.y and downward
    let mut ry = start_pos.y + 1;
    while ry <= start_pos.y + 3 {
        let mut any_in_row = false;
        for tx in (trunk_x - 1)..=(trunk_x + 1) {
            let tpos = TilePos::new(tx, ry);
            if let Some(mut t) = world.get_tile(tpos) {
                if t.is_active() && is_tree_tile(t.tile_id) && tx != trunk_x {
                    // Side root flare attached to the trunk
                    t.set_active(false);
                    t.tile_id = 0;
                    t.frame_x = 0;
                    t.frame_y = 0;
                    world.set_tile(tpos, t);
                    extra_wood += 1;
                    any_in_row = true;
                }
            }
        }
        if !any_in_row {
            break;
        }
        ry += 1;
    }

    extra_wood
}

/// Clears all sibling sub-tiles of a multi-tile furniture/ambient object when one sub-tile is broken.
fn clear_multitile_object(world: &WorldMap, pos: TilePos, tile: Tile) {
    let fx = tile.frame_x.max(0) as i32;
    let fy = tile.frame_y.max(0) as i32;
    let (w, h, col, row) = match tile.tile_id {
        10 => (1, 3, 0, (fy / 18) % 3),
        11 => (2, 3, (fx / 18) % 2, (fy / 18) % 3),
        15 => (1, 2, 0, (fy / 18) % 2),
        16 | 18 => (2, 1, (fx / 18) % 2, 0),
        12 | 21 | 28 | 185 => (2, 2, (fx / 18) % 2, (fy / 18) % 2),
        14 | 186 | 187 => (3, 2, (fx / 18) % 3, (fy / 18) % 2),
        _ => return,
    };
    let origin_x = pos.x - col;
    let origin_y = pos.y - row;
    for dy in 0..h {
        for dx in 0..w {
            let sub_pos = TilePos::new(origin_x + dx, origin_y + dy);
            if sub_pos == pos {
                continue;
            }
            if let Some(mut sub_tile) = world.get_tile(sub_pos) {
                if sub_tile.is_active() && sub_tile.tile_id == tile.tile_id {
                    sub_tile.set_active(false);
                    sub_tile.tile_id = 0;
                    sub_tile.frame_x = 0;
                    sub_tile.frame_y = 0;
                    world.set_tile(sub_pos, sub_tile);
                }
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
        3 | 73 | 82 | 83 | 84 | 185 | 186 | 187 => 0.0, // Plants & ambient bushes: instant
        4 => 0.0,       // Torches: instant
        5 | 72 | 323 | 583..=589 | 596 | 616 | 634 => 1.0, // All Trees: 100 axe hits
        6 => 1.5,       // Iron Ore
        7 => 1.2,       // Copper Ore
        8 => 2.0,       // Gold Ore
        9 => 1.8,       // Silver Ore
        10 | 11 => 1.0, // Doors
        18 => 1.0,      // Work Bench
        19 => 0.5,      // Platform
        28 => 0.0,      // Pots: instant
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
        5 | 72 | 323 | 583..=589 | 596 | 616 | 634 => Some((ItemId::WOOD, 2)), // All Trees drop Wood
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
