//! Terraria Smart Cursor (`Ctrl`) targeting engine.
//!
//! Resolves the optimal tile coordinate within player reach for Pickaxe tunnel mining,
//! Axe tree chopping, Hammer shaping/wall removal, Torch dark-spot placement,
//! Platform horizontal/stair continuation, enclosed Wall filling, and Block building.

use crate::interaction::is_tree_tile;
use crate::registry::TileRegistry;
use crate::tile::Tile;
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use terraria_core::constants::TILE_SIZE;
use terraria_core::prelude::{TileId, TilePos, WorldPos};

/// Tool mode determining how Smart Cursor selects its target tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SmartCursorTool {
    Pickaxe,
    Axe,
    Hammer,
    Torch,
    Platform,
    Wall,
    Block,
}

#[inline]
fn tile_center_px(pos: TilePos) -> glam::Vec2 {
    glam::Vec2::new(
        (pos.x as f32 + 0.5) * TILE_SIZE,
        (pos.y as f32 + 0.5) * TILE_SIZE,
    )
}

#[inline]
fn within_reach(player_tile: TilePos, candidate: TilePos, reach_tiles: i32) -> bool {
    let dx = candidate.x - player_tile.x;
    let dy = candidate.y - player_tile.y;
    dx.abs() <= reach_tiles
        && dy.abs() <= reach_tiles
        && (dx * dx + dy * dy) <= reach_tiles * reach_tiles + reach_tiles
}

#[inline]
fn in_world_bounds(world: &WorldMap, pos: TilePos) -> bool {
    pos.x >= 0
        && pos.y >= 0
        && pos.x < world.width_tiles as i32
        && pos.y < world.height_tiles as i32
}

fn is_pickaxe_mineable_solid(tile: Tile, registry: &TileRegistry) -> bool {
    if !tile.is_active() || tile.is_in_active() || !tile.is_solid() {
        return false;
    }
    // Never auto-target protected special objects
    if matches!(tile.tile_id, 21 | 26 | 31 | 237 | 467) || is_tree_tile(tile.tile_id) {
        return false;
    }
    registry
        .get(TileId(tile.tile_id))
        .is_none_or(|props| props.pickaxe_breakable)
}

fn find_pickaxe_target(
    world: &WorldMap,
    registry: &TileRegistry,
    player_pos: WorldPos,
    cursor_world_pos: WorldPos,
    player_tile: TilePos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let delta = cursor_world_pos.0 - player_pos.0;
    let cursor_tile = cursor_world_pos.to_tile_pos();

    // Horizontal tunnel mode: carve a 3-tile-tall walkthrough tunnel (y-1, y, y+1)
    if delta.x.abs() >= delta.y.abs() && delta.x.abs() > 1.0 {
        let step_x = if delta.x >= 0.0 { 1 } else { -1 };
        let rows = if delta.y < -4.0 {
            [player_tile.y - 1, player_tile.y, player_tile.y + 1]
        } else if delta.y > 4.0 {
            [player_tile.y + 1, player_tile.y, player_tile.y - 1]
        } else {
            [player_tile.y, player_tile.y - 1, player_tile.y + 1]
        };

        for dist in 1..=reach_tiles {
            let x = player_tile.x + step_x * dist;
            for &y in &rows {
                let pos = TilePos::new(x, y);
                if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                    continue;
                }
                if world
                    .get_tile(pos)
                    .is_some_and(|t| is_pickaxe_mineable_solid(t, registry))
                {
                    return Some(pos);
                }
            }
        }
    }

    // Ray-march mode (vertical, diagonal, or fallback)
    let len = delta.length();
    if len > 0.01 {
        let dir = delta / len;
        let max_dist_px = reach_tiles as f32 * TILE_SIZE;
        let step_px = TILE_SIZE * 0.25;
        let steps = (max_dist_px / step_px).ceil() as i32;
        let vertical_shaft = delta.y.abs() > delta.x.abs() * 1.5;
        let side_bias = if delta.x < 0.0 { -1 } else { 1 };

        for i in 1..=steps {
            let sample = player_pos.0 + dir * (i as f32 * step_px);
            let base = WorldPos(sample).to_tile_pos();
            let candidates: &[TilePos] = if vertical_shaft {
                &[base, TilePos::new(base.x + side_bias, base.y)]
            } else {
                &[base]
            };
            for &pos in candidates {
                if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                    continue;
                }
                if world
                    .get_tile(pos)
                    .is_some_and(|t| is_pickaxe_mineable_solid(t, registry))
                {
                    return Some(pos);
                }
            }
        }
    }

    // Fallback: closest solid mineable tile to cursor within reach
    let mut best: Option<(f32, TilePos)> = None;
    for dy in -reach_tiles..=reach_tiles {
        for dx in -reach_tiles..=reach_tiles {
            let pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                continue;
            }
            if world
                .get_tile(pos)
                .is_some_and(|t| is_pickaxe_mineable_solid(t, registry))
            {
                let d2 = tile_center_px(pos).distance_squared(tile_center_px(cursor_tile));
                if best.is_none_or(|(bd, _)| d2 < bd) {
                    best = Some((d2, pos));
                }
            }
        }
    }
    best.map(|(_, p)| p)
}

fn find_axe_target(
    world: &WorldMap,
    player_pos: WorldPos,
    cursor_world_pos: WorldPos,
    player_tile: TilePos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let delta = cursor_world_pos.0 - player_pos.0;
    let dir = delta.normalize_or_zero();

    // First march along the player->cursor ray to catch direct trunk hits
    if dir.length_squared() > 0.01 {
        let max_dist_px = reach_tiles as f32 * TILE_SIZE;
        let step_px = TILE_SIZE * 0.25;
        let steps = (max_dist_px / step_px).ceil() as i32;
        for i in 1..=steps {
            let pos = WorldPos(player_pos.0 + dir * (i as f32 * step_px)).to_tile_pos();
            if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                continue;
            }
            if world
                .get_tile(pos)
                .is_some_and(|t| t.is_active() && is_tree_tile(t.tile_id))
            {
                return Some(pos);
            }
        }
    }

    // Otherwise scan within reach for the tree tile closest to the cursor ray / cursor
    let mut best: Option<(f32, i32, TilePos)> = None;
    for dy in -reach_tiles..=reach_tiles {
        for dx in -reach_tiles..=reach_tiles {
            let pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                continue;
            }
            if !world
                .get_tile(pos)
                .is_some_and(|t| t.is_active() && is_tree_tile(t.tile_id))
            {
                continue;
            }
            let center = tile_center_px(pos);
            let to_tile = center - player_pos.0;
            // Favor tiles in the aimed hemisphere if a clear direction exists
            if dir.length_squared() > 0.01 && to_tile.dot(dir) < -TILE_SIZE {
                continue;
            }
            let cursor_dist_sq = center.distance_squared(cursor_world_pos.0);
            // Prefer lower trunk tiles slightly when cursor distance is tied
            let score = (cursor_dist_sq, -pos.y, pos);
            if best.is_none_or(|b| (score.0, score.1) < (b.0, b.1)) {
                best = Some(score);
            }
        }
    }
    best.map(|(_, _, p)| p)
}

fn find_hammer_target(
    world: &WorldMap,
    registry: &TileRegistry,
    player_tile: TilePos,
    cursor_world_pos: WorldPos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let mut best: Option<(f32, TilePos)> = None;
    for dy in -reach_tiles..=reach_tiles {
        for dx in -reach_tiles..=reach_tiles {
            let pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                continue;
            }
            let Some(tile) = world.get_tile(pos) else {
                continue;
            };
            let hammerable_block = tile.is_active()
                && !tile.is_in_active()
                && registry
                    .get(TileId(tile.tile_id))
                    .map_or(tile.is_solid() || tile.tile_id == 19, |p| p.hammerable);
            let has_wall = tile.wall_id != 0;
            if !hammerable_block && !has_wall {
                continue;
            }
            let d2 = tile_center_px(pos).distance_squared(cursor_world_pos.0);
            if best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, pos));
            }
        }
    }
    best.map(|(_, p)| p)
}

fn has_torch_mount(world: &WorldMap, pos: TilePos) -> bool {
    let Some(tile) = world.get_tile(pos) else {
        return false;
    };
    if tile.is_active() || tile.liquid_amount > 0 {
        return false;
    }
    if tile.wall_id != 0 {
        return true;
    }
    // Floor, left wall, or right wall solid neighbor
    [(0, 1), (-1, 0), (1, 0)].into_iter().any(|(dx, dy)| {
        world
            .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
            .is_some_and(|t| t.is_solid())
    })
}

fn has_nearby_torch(world: &WorldMap, center: TilePos, radius: i32) -> bool {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let p = TilePos::new(center.x + dx, center.y + dy);
            if world
                .get_tile(p)
                .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 4)
            {
                return true;
            }
        }
    }
    false
}

fn find_torch_target(
    world: &WorldMap,
    player_tile: TilePos,
    cursor_world_pos: WorldPos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let mut best_dark: Option<(f32, TilePos)> = None;
    let mut best_any: Option<(f32, TilePos)> = None;

    for dy in -reach_tiles..=reach_tiles {
        for dx in -reach_tiles..=reach_tiles {
            let pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                continue;
            }
            if !has_torch_mount(world, pos) {
                continue;
            }
            let d2 = tile_center_px(pos).distance_squared(cursor_world_pos.0);
            if !has_nearby_torch(world, pos, 3) && best_dark.is_none_or(|(bd, _)| d2 < bd) {
                best_dark = Some((d2, pos));
            }
            if best_any.is_none_or(|(bd, _)| d2 < bd) {
                best_any = Some((d2, pos));
            }
        }
    }

    best_dark.or(best_any).map(|(_, p)| p)
}

fn find_platform_target(
    world: &WorldMap,
    player_pos: WorldPos,
    cursor_world_pos: WorldPos,
    player_tile: TilePos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let delta = cursor_world_pos.0 - player_pos.0;
    let dir_x = if delta.x < -1.0 { -1 } else { 1 };
    let stair_dy = if delta.y.abs() >= delta.x.abs() * 0.45 && delta.y.abs() > 4.0 {
        if delta.y < 0.0 {
            -1
        } else {
            1
        }
    } else {
        0
    };

    let preferred_step = (dir_x, stair_dy);
    let mut best_preferred: Option<(f32, TilePos)> = None;
    let mut best_adjacent: Option<(f32, TilePos)> = None;

    // Scan existing platforms near player and snap to the next horizontal or diagonal stair cell
    let scan_r = reach_tiles + 1;
    for dy in -scan_r..=scan_r {
        for dx in -scan_r..=scan_r {
            let plat_pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if !in_world_bounds(world, plat_pos) {
                continue;
            }
            let is_platform = world
                .get_tile(plat_pos)
                .is_some_and(|t| t.is_active() && !t.is_in_active() && t.tile_id == 19);
            if !is_platform {
                continue;
            }

            let offsets = [(-1, 0), (1, 0), (-1, -1), (1, -1), (-1, 1), (1, 1)];
            for &(ox, oy) in &offsets {
                let cand = TilePos::new(plat_pos.x + ox, plat_pos.y + oy);
                if !in_world_bounds(world, cand) || !within_reach(player_tile, cand, reach_tiles) {
                    continue;
                }
                if !world.get_tile(cand).is_some_and(|t| !t.is_active()) {
                    continue;
                }
                let d2 = tile_center_px(cand).distance_squared(cursor_world_pos.0);
                if (ox, oy) == preferred_step && best_preferred.is_none_or(|(bd, _)| d2 < bd) {
                    best_preferred = Some((d2, cand));
                }
                if best_adjacent.is_none_or(|(bd, _)| d2 < bd) {
                    best_adjacent = Some((d2, cand));
                }
            }
        }
    }

    if let Some((_, p)) = best_preferred.or(best_adjacent) {
        return Some(p);
    }

    // Fallback when no platform exists nearby: empty supported tile nearest cursor
    find_block_target(world, player_tile, cursor_world_pos, reach_tiles)
}

fn can_place_wall_at(world: &WorldMap, pos: TilePos) -> bool {
    let Some(tile) = world.get_tile(pos) else {
        return false;
    };
    if tile.wall_id != 0 {
        return false;
    }
    tile.is_solid()
        || [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .any(|(dx, dy)| {
                world
                    .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                    .is_some_and(|t| t.is_solid() || t.wall_id != 0)
            })
}

/// Counts how many of the 4 cardinal directions from `pos` hit a solid block or existing wall
/// within `max_ray` tiles (used to detect interior enclosed rooms for Smart Cursor Wall filling).
fn enclosure_sides(world: &WorldMap, pos: TilePos, max_ray: i32) -> (u8, bool) {
    let mut sides = 0u8;
    let mut has_ceiling = false;
    for (idx, (dx, dy)) in [(0, -1), (0, 1), (-1, 0), (1, 0)].into_iter().enumerate() {
        let mut enclosed = false;
        for step in 1..=max_ray {
            let p = TilePos::new(pos.x + dx * step, pos.y + dy * step);
            let Some(t) = world.get_tile(p) else {
                break;
            };
            if t.is_solid() || t.wall_id != 0 {
                enclosed = true;
                break;
            }
        }
        if enclosed {
            sides += 1;
            if idx == 0 {
                has_ceiling = true;
            }
        }
    }
    (sides, has_ceiling)
}

fn find_wall_target(
    world: &WorldMap,
    player_tile: TilePos,
    cursor_world_pos: WorldPos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let mut best_full: Option<(f32, TilePos)> = None;
    let mut best_partial: Option<(f32, TilePos)> = None;

    for dy in -reach_tiles..=reach_tiles {
        for dx in -reach_tiles..=reach_tiles {
            let pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if !in_world_bounds(world, pos) || !within_reach(player_tile, pos, reach_tiles) {
                continue;
            }
            if !can_place_wall_at(world, pos) {
                continue;
            }
            let (sides, has_ceiling) = enclosure_sides(world, pos, 24);
            let d2 = tile_center_px(pos).distance_squared(cursor_world_pos.0);
            if sides == 4 {
                if best_full.is_none_or(|(bd, _)| d2 < bd) {
                    best_full = Some((d2, pos));
                }
            } else if sides >= 3 && has_ceiling && best_partial.is_none_or(|(bd, _)| d2 < bd) {
                best_partial = Some((d2, pos));
            }
        }
    }

    best_full.or(best_partial).map(|(_, p)| p)
}

fn find_block_target(
    world: &WorldMap,
    player_tile: TilePos,
    cursor_world_pos: WorldPos,
    reach_tiles: i32,
) -> Option<TilePos> {
    let mut best: Option<(f32, TilePos)> = None;
    for dy in -reach_tiles..=reach_tiles {
        for dx in -reach_tiles..=reach_tiles {
            let pos = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            if pos == player_tile
                || !in_world_bounds(world, pos)
                || !within_reach(player_tile, pos, reach_tiles)
            {
                continue;
            }
            let Some(tile) = world.get_tile(pos) else {
                continue;
            };
            if tile.is_active() {
                continue;
            }
            let supported = tile.wall_id != 0
                || [(0, -1), (0, 1), (-1, 0), (1, 0)]
                    .into_iter()
                    .any(|(ox, oy)| {
                        world
                            .get_tile(TilePos::new(pos.x + ox, pos.y + oy))
                            .is_some_and(|t| t.is_active())
                    });
            if !supported {
                continue;
            }
            let d2 = tile_center_px(pos).distance_squared(cursor_world_pos.0);
            if best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, pos));
            }
        }
    }
    best.map(|(_, p)| p)
}

/// Computes the Terraria Smart Cursor (`Ctrl`) target tile for `tool` given the player's
/// world position, cursor world position, and tile reach radius.
pub fn find_smart_cursor_target(
    world: &WorldMap,
    registry: &TileRegistry,
    player_pos: WorldPos,
    cursor_world_pos: WorldPos,
    reach_tiles: i32,
    tool: SmartCursorTool,
) -> Option<TilePos> {
    if reach_tiles <= 0 {
        return None;
    }
    let player_tile = player_pos.to_tile_pos();
    match tool {
        SmartCursorTool::Pickaxe => find_pickaxe_target(
            world,
            registry,
            player_pos,
            cursor_world_pos,
            player_tile,
            reach_tiles,
        ),
        SmartCursorTool::Axe => find_axe_target(
            world,
            player_pos,
            cursor_world_pos,
            player_tile,
            reach_tiles,
        ),
        SmartCursorTool::Hammer => {
            find_hammer_target(world, registry, player_tile, cursor_world_pos, reach_tiles)
        }
        SmartCursorTool::Torch => {
            find_torch_target(world, player_tile, cursor_world_pos, reach_tiles)
        }
        SmartCursorTool::Platform => find_platform_target(
            world,
            player_pos,
            cursor_world_pos,
            player_tile,
            reach_tiles,
        ),
        SmartCursorTool::Wall => {
            find_wall_target(world, player_tile, cursor_world_pos, reach_tiles)
        }
        SmartCursorTool::Block => {
            find_block_target(world, player_tile, cursor_world_pos, reach_tiles)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(tile_id: u16) -> Tile {
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = tile_id;
        t
    }

    fn px(tx: i32, ty: i32) -> WorldPos {
        WorldPos::new((tx as f32 + 0.5) * TILE_SIZE, (ty as f32 + 0.5) * TILE_SIZE)
    }

    #[test]
    fn smart_cursor_pickaxe_carves_3_tile_horizontal_tunnel() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();

        // Solid wall of dirt from x = 12..20, y = 5..20
        for y in 5..20 {
            for x in 12..20 {
                world.set_tile(TilePos::new(x, y), solid(0));
            }
        }

        let player = px(10, 12);
        let cursor = px(18, 12); // Aiming horizontally right

        // Mining 3 times clears the 3-tile-tall column at x = 12 (y = 11, 12, 13)
        let mut mined_ys = Vec::new();
        for _ in 0..3 {
            let target = find_smart_cursor_target(
                &world,
                &registry,
                player,
                cursor,
                5,
                SmartCursorTool::Pickaxe,
            )
            .expect("Pickaxe smart cursor must find tunnel tile");
            assert_eq!(target.x, 12);
            mined_ys.push(target.y);
            world.set_tile(target, Tile::EMPTY);
        }
        mined_ys.sort();
        assert_eq!(mined_ys, vec![11, 12, 13]);

        // 4th call advances into x = 13!
        let next = find_smart_cursor_target(
            &world,
            &registry,
            player,
            cursor,
            5,
            SmartCursorTool::Pickaxe,
        )
        .unwrap();
        assert_eq!(next.x, 13);
        assert!((11..=13).contains(&next.y));
    }

    #[test]
    fn smart_cursor_torch_prefers_dark_wall_backed_or_solid_adjacent_air() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();

        // Back wall across x = 8..18, y = 8..16
        for y in 8..16 {
            for x in 8..18 {
                let mut t = Tile::EMPTY;
                t.wall_id = 4;
                world.set_tile(TilePos::new(x, y), t);
            }
        }
        // Existing torch at (11, 12)
        let mut torch = world.get_tile(TilePos::new(11, 12)).unwrap();
        torch.set_active(true);
        torch.tile_id = 4;
        world.set_tile(TilePos::new(11, 12), torch);

        let player = px(12, 12);
        let cursor = px(16, 12);
        let target =
            find_smart_cursor_target(&world, &registry, player, cursor, 5, SmartCursorTool::Torch)
                .expect("Smart cursor torch should locate a dark wall-backed cell");

        // Must avoid the already-lit 3-tile neighborhood around (11, 12)
        assert!(
            (target.x - 11).abs() > 3 || (target.y - 12).abs() > 3,
            "Torch target {:?} should avoid existing torch neighborhood",
            target
        );
    }

    #[test]
    fn smart_cursor_platform_snaps_horizontal_and_diagonal_stairs() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();

        // Existing platform at (11, 12)
        world.set_tile(TilePos::new(11, 12), solid(19));

        let player = px(10, 12);

        // Aim horizontally right -> snaps to (12, 12)
        let horiz = find_smart_cursor_target(
            &world,
            &registry,
            player,
            px(16, 12),
            5,
            SmartCursorTool::Platform,
        );
        assert_eq!(horiz, Some(TilePos::new(12, 12)));

        // Aim diagonally up-right -> snaps to (12, 11)
        let stair_up = find_smart_cursor_target(
            &world,
            &registry,
            player,
            px(15, 8),
            5,
            SmartCursorTool::Platform,
        );
        assert_eq!(stair_up, Some(TilePos::new(12, 11)));
    }

    #[test]
    fn smart_cursor_wall_fills_missing_cell_inside_enclosed_room_only() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();

        // Build enclosed room border: x = 8..=16, y = 8..=14
        for x in 8..=16 {
            world.set_tile(TilePos::new(x, 8), solid(30));
            world.set_tile(TilePos::new(x, 14), solid(30));
        }
        for y in 8..=14 {
            world.set_tile(TilePos::new(8, y), solid(30));
            world.set_tile(TilePos::new(16, y), solid(30));
        }
        // Fill all interior walls EXCEPT (12, 11)
        for y in 9..=13 {
            for x in 9..=15 {
                if (x, y) == (12, 11) {
                    continue;
                }
                let mut t = Tile::EMPTY;
                t.wall_id = 4;
                world.set_tile(TilePos::new(x, y), t);
            }
        }

        let target = find_smart_cursor_target(
            &world,
            &registry,
            px(11, 12),
            px(13, 11),
            5,
            SmartCursorTool::Wall,
        );
        assert_eq!(target, Some(TilePos::new(12, 11)));

        // Outside in open sky (no ceiling) -> Smart Cursor Wall refuses to waste walls in open sky
        let outside = find_smart_cursor_target(
            &world,
            &registry,
            px(4, 12),
            px(5, 12),
            3,
            SmartCursorTool::Wall,
        );
        assert_eq!(outside, None);
    }

    #[test]
    fn smart_cursor_axe_targets_tree_trunk_along_cursor_ray() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();

        // Plant a tree trunk (Tile 5) at x = 14, y = 8..=14
        for y in 8..=14 {
            world.set_tile(TilePos::new(14, y), solid(5));
        }

        let target = find_smart_cursor_target(
            &world,
            &registry,
            px(11, 12),
            px(16, 12),
            5,
            SmartCursorTool::Axe,
        );
        assert_eq!(target, Some(TilePos::new(14, 12)));
    }
}
