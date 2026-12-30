//! AABB and slope collision solver against world tile grid.

use crate::body::PhysicsBody;
use glam::Vec2;
use terraria_core::prelude::{SlopeType, TileId, TilePos, AABB, TILE_SIZE};
use terraria_world::prelude::{tile_flag_is_bouncy, Tile, TileRegistry, WorldMap};

const EDGE_EPS: f32 = 0.05;
const SLOPE_SNAP_EPS: f32 = 2.0;
const PREV_SURFACE_TOL: f32 = 6.0;
const HORIZ_SUBSTEP_MAX: f32 = 8.0;
const STEP_UP_MAX: f32 = TILE_SIZE + EDGE_EPS;

#[inline]
fn is_platform_tile(tile: &Tile, registry: &TileRegistry) -> bool {
    if !tile.is_active() || tile.is_in_active() {
        return false;
    }
    tile.tile_id == TileId::PLATFORMS.0 || tile.is_solid_top() || registry.is_platform(tile.tile_id)
}

#[inline]
fn tile_x_overlap_bounds(aabb: AABB, tx: i32) -> (f32, f32) {
    let tile_left = tx as f32 * TILE_SIZE;
    let min_lx = (aabb.min.x - tile_left).clamp(0.0, TILE_SIZE);
    let max_lx = (aabb.max.x - tile_left).clamp(0.0, TILE_SIZE);
    (min_lx, max_lx)
}

/// Returns `(effective_top, effective_bottom)` across `[min_lx, max_lx]` in world Y pixels.
/// Geometry matches `world_renderer.rs` and `hot_blocks.rs`:
/// - `SlopeDownRight`: solid Left+Bottom, top descends from `(0, 0)` to `(16, 16)`
/// - `SlopeDownLeft`: solid Right+Bottom, top descends from `(16, 0)` to `(0, 16)`
/// - `SlopeUpRight`: solid Top+Right, bottom ascends from `(0, 0)` to `(16, 16)`
/// - `SlopeUpLeft`: solid Top+Left, bottom ascends from `(0, 16)` to `(16, 0)`
#[inline]
fn effective_surface_bounds(slope: SlopeType, ty: i32, min_lx: f32, max_lx: f32) -> (f32, f32) {
    let tile_top = ty as f32 * TILE_SIZE;
    let tile_bottom = tile_top + TILE_SIZE;
    let effective_top = match slope {
        SlopeType::HalfBrick => tile_top + TILE_SIZE * 0.5,
        SlopeType::SlopeDownRight => tile_top + min_lx,
        SlopeType::SlopeDownLeft => tile_bottom - max_lx,
        SlopeType::None | SlopeType::SlopeUpRight | SlopeType::SlopeUpLeft => tile_top,
    };
    let effective_bottom = match slope {
        SlopeType::SlopeUpRight => tile_top + max_lx,
        SlopeType::SlopeUpLeft => tile_bottom - min_lx,
        SlopeType::None
        | SlopeType::HalfBrick
        | SlopeType::SlopeDownRight
        | SlopeType::SlopeDownLeft => tile_bottom,
    };
    (effective_top, effective_bottom)
}

#[inline]
fn overlaps_tile_solid_shape(aabb: AABB, tx: i32, ty: i32, slope: SlopeType) -> bool {
    let (min_lx, max_lx) = tile_x_overlap_bounds(aabb, tx);
    if max_lx <= min_lx + 0.001 {
        return false;
    }
    let (eff_top, eff_bottom) = effective_surface_bounds(slope, ty, min_lx, max_lx);
    aabb.max.y > eff_top + EDGE_EPS && aabb.min.y < eff_bottom - EDGE_EPS
}

#[inline]
fn tile_horizontal_span_for_aabb(aabb: AABB, tx: i32, ty: i32, slope: SlopeType) -> (f32, f32) {
    let tile_left = tx as f32 * TILE_SIZE;
    let tile_right = tile_left + TILE_SIZE;
    let tile_top = ty as f32 * TILE_SIZE;
    let tile_bottom = tile_top + TILE_SIZE;
    match slope {
        SlopeType::None | SlopeType::HalfBrick => (tile_left, tile_right),
        SlopeType::SlopeDownRight => {
            let dy = (aabb.max.y.min(tile_bottom) - tile_top).clamp(0.0, TILE_SIZE);
            (tile_left, tile_left + dy)
        }
        SlopeType::SlopeDownLeft => {
            let dy = (aabb.max.y.min(tile_bottom) - tile_top).clamp(0.0, TILE_SIZE);
            (tile_right - dy, tile_right)
        }
        SlopeType::SlopeUpRight => {
            let dy = (aabb.min.y.max(tile_top) - tile_top).clamp(0.0, TILE_SIZE);
            (tile_left + dy, tile_right)
        }
        SlopeType::SlopeUpLeft => {
            let dy = (aabb.min.y.max(tile_top) - tile_top).clamp(0.0, TILE_SIZE);
            (tile_left, tile_right - dy)
        }
    }
}

#[inline]
fn tile_range_strict(aabb: AABB) -> (i32, i32, i32, i32) {
    let min_x = aabb.min.x + EDGE_EPS;
    let max_x = (aabb.max.x - EDGE_EPS).max(min_x);
    let min_y = aabb.min.y + EDGE_EPS;
    let max_y = (aabb.max.y - EDGE_EPS).max(min_y);
    (
        (min_x / TILE_SIZE).floor() as i32,
        (max_x / TILE_SIZE).floor() as i32,
        (min_y / TILE_SIZE).floor() as i32,
        (max_y / TILE_SIZE).floor() as i32,
    )
}

/// Per-step collision metadata reported by [`CollisionSolver::step_with_result`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollisionStepResult {
    /// `true` if the body landed on a `Main.tileBouncy` surface (negating fall damage).
    pub landed_on_bouncy: bool,
    /// `true` if vertical impact speed exceeded the bounce threshold and launched the body upward.
    pub bounced: bool,
}

pub struct CollisionSolver;

impl CollisionSolver {
    /// Checks whether a stationary vertical body is resting on the local floor.
    pub fn has_floor_contact(
        body: &PhysicsBody,
        world: &WorldMap,
        registry: &TileRegistry,
    ) -> bool {
        !body.is_inverted_gravity()
            && body.velocity.y.abs() <= EDGE_EPS
            && Self::is_supported_at_rest(
                body.aabb(),
                body.ignore_platforms,
                false,
                world,
                registry,
            )
    }

    /// Integrates velocity and resolves collisions against the tile grid for a physics body.
    pub fn step(body: &mut PhysicsBody, world: &WorldMap, registry: &TileRegistry) {
        let _ = Self::step_with_result(body, world, registry);
    }

    /// Integrates velocity and resolves collisions against the tile grid, returning
    /// per-step landing metadata (such as bouncy block contact and bounce launch).
    pub fn step_with_result(
        body: &mut PhysicsBody,
        world: &WorldMap,
        registry: &TileRegistry,
    ) -> CollisionStepResult {
        let inverted = body.is_inverted_gravity();
        let prev_grounded = body.on_ground;
        let prev_on_slope = prev_grounded && Self::is_on_slope_at(body.aabb(), inverted, world);
        let start_x = body.position.0.x;

        // Apply gravity
        body.velocity.y = if inverted {
            (body.velocity.y + body.gravity).max(-body.max_fall_speed)
        } else {
            (body.velocity.y + body.gravity).min(body.max_fall_speed)
        };

        // Separate axis resolution: Move X first (with step-up), then move Y.
        Self::resolve_horizontal(body, world, registry);
        let horiz_delta = (body.position.0.x - start_x).abs();
        Self::resolve_vertical(
            body,
            world,
            registry,
            prev_grounded,
            prev_on_slope,
            horiz_delta,
        )
    }

    fn is_on_slope_at(aabb: AABB, inverted: bool, world: &WorldMap) -> bool {
        let min_x = aabb.min.x + EDGE_EPS;
        let max_x = (aabb.max.x - EDGE_EPS).max(min_x);
        let min_tx = (min_x / TILE_SIZE).floor() as i32;
        let max_tx = (max_x / TILE_SIZE).floor() as i32;
        let probe_y = if inverted { aabb.min.y } else { aabb.max.y };
        let min_ty = ((probe_y - 0.5) / TILE_SIZE).floor() as i32;
        let max_ty = ((probe_y + 0.5) / TILE_SIZE).floor() as i32;

        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                    if tile.is_solid() && tile.slope().is_slope() {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn has_solid_overlap(aabb: AABB, world: &WorldMap, registry: &TileRegistry) -> bool {
        let (min_tx, max_tx, min_ty, max_ty) = tile_range_strict(aabb);
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let Some(tile) = world.get_tile(TilePos::new(tx, ty)) else {
                    continue;
                };
                if !tile.is_solid() || is_platform_tile(&tile, registry) {
                    continue;
                }
                if overlaps_tile_solid_shape(aabb, tx, ty, tile.slope()) {
                    return true;
                }
            }
        }
        false
    }

    fn is_supported_at_rest(
        aabb: AABB,
        ignore_platforms: bool,
        inverted: bool,
        world: &WorldMap,
        registry: &TileRegistry,
    ) -> bool {
        let min_x = aabb.min.x + EDGE_EPS;
        let max_x = (aabb.max.x - EDGE_EPS).max(min_x);
        let min_tx = (min_x / TILE_SIZE).floor() as i32;
        let max_tx = (max_x / TILE_SIZE).floor() as i32;
        let probe_y = if inverted {
            aabb.min.y - 0.5
        } else {
            aabb.max.y + 0.5
        };
        let ty = (probe_y / TILE_SIZE).floor() as i32;

        for tx in min_tx..=max_tx {
            let Some(tile) = world.get_tile(TilePos::new(tx, ty)) else {
                continue;
            };
            let is_plat = is_platform_tile(&tile, registry);
            if !tile.is_solid() && !is_plat {
                continue;
            }
            if is_plat && (ignore_platforms || inverted) {
                continue;
            }
            let (min_lx, max_lx) = tile_x_overlap_bounds(aabb, tx);
            if max_lx <= min_lx + 0.001 {
                continue;
            }
            let (eff_top, eff_bottom) = effective_surface_bounds(tile.slope(), ty, min_lx, max_lx);
            if inverted {
                if (aabb.min.y - eff_bottom).abs() <= 0.5 {
                    return true;
                }
            } else if (aabb.max.y - eff_top).abs() <= 0.5 {
                return true;
            }
        }
        false
    }

    fn resolve_horizontal(body: &mut PhysicsBody, world: &WorldMap, registry: &TileRegistry) {
        body.against_wall_left = false;
        body.against_wall_right = false;

        let total_vx = body.velocity.x;
        if total_vx == 0.0 {
            return;
        }

        let inverted = body.is_inverted_gravity();
        let substeps = (total_vx.abs() / HORIZ_SUBSTEP_MAX).ceil().max(1.0) as usize;
        let step_vx = total_vx / substeps as f32;

        for _ in 0..substeps {
            if !Self::resolve_horizontal_substep(body, step_vx, inverted, world, registry) {
                body.velocity.x = 0.0;
                break;
            }
        }
    }

    fn resolve_horizontal_substep(
        body: &mut PhysicsBody,
        dx: f32,
        inverted: bool,
        world: &WorldMap,
        registry: &TileRegistry,
    ) -> bool {
        let prev_aabb = body.aabb();
        let can_step_up = (body.on_ground
            || Self::is_supported_at_rest(
                prev_aabb,
                body.ignore_platforms,
                inverted,
                world,
                registry,
            ))
            && if inverted {
                body.velocity.y <= 0.5
            } else {
                body.velocity.y >= -0.5
            };

        let target_x = body.position.0.x + dx;
        let target_aabb = AABB::from_pos_size(Vec2::new(target_x, body.position.0.y), body.size);

        let sweep_min_x = prev_aabb.min.x.min(target_aabb.min.x) + EDGE_EPS;
        let sweep_max_x = (prev_aabb.max.x.max(target_aabb.max.x) - EDGE_EPS).max(sweep_min_x);
        let min_tx = (sweep_min_x / TILE_SIZE).floor() as i32;
        let max_tx = (sweep_max_x / TILE_SIZE).floor() as i32;

        let min_y = prev_aabb.min.y + EDGE_EPS;
        let max_y = (prev_aabb.max.y - EDGE_EPS).max(min_y);
        let min_ty = (min_y / TILE_SIZE).floor() as i32;
        let max_ty = (max_y / TILE_SIZE).floor() as i32;

        let mut step_target_top: Option<f32> = None;
        let mut step_target_bottom: Option<f32> = None;
        let mut blocked_right_x: Option<f32> = None;
        let mut blocked_left_x: Option<f32> = None;

        let col_count = max_tx - min_tx;
        for ty in min_ty..=max_ty {
            for offset in 0..=col_count {
                let tx = if dx > 0.0 {
                    min_tx + offset
                } else {
                    max_tx - offset
                };
                let Some(tile) = world.get_tile(TilePos::new(tx, ty)) else {
                    continue;
                };
                if !tile.is_solid() || is_platform_tile(&tile, registry) {
                    continue;
                }
                if !overlaps_tile_solid_shape(target_aabb, tx, ty, tile.slope()) {
                    continue;
                }

                let (min_lx, max_lx) = tile_x_overlap_bounds(target_aabb, tx);
                let (eff_top, eff_bottom) =
                    effective_surface_bounds(tile.slope(), ty, min_lx, max_lx);
                if inverted {
                    step_target_bottom =
                        Some(step_target_bottom.map_or(eff_bottom, |b| b.max(eff_bottom)));
                } else {
                    step_target_top = Some(step_target_top.map_or(eff_top, |t| t.min(eff_top)));
                }

                let (tile_left, tile_right) =
                    tile_horizontal_span_for_aabb(target_aabb, tx, ty, tile.slope());
                if dx > 0.0
                    && ((prev_aabb.max.x <= tile_left + EDGE_EPS && target_aabb.max.x > tile_left)
                        || (target_aabb.max.x > tile_left && target_aabb.min.x < tile_left))
                {
                    let stop_x = tile_left - body.size.x;
                    blocked_right_x = Some(blocked_right_x.map_or(stop_x, |b| b.min(stop_x)));
                } else if dx < 0.0
                    && ((prev_aabb.min.x >= tile_right - EDGE_EPS
                        && target_aabb.min.x < tile_right)
                        || (target_aabb.min.x < tile_right && target_aabb.max.x > tile_right))
                {
                    blocked_left_x = Some(blocked_left_x.map_or(tile_right, |b| b.max(tile_right)));
                }
            }
        }

        if can_step_up {
            if inverted {
                if let Some(target_bottom) = step_target_bottom {
                    let drop = target_bottom - body.position.0.y;
                    if drop > 0.0 && drop <= STEP_UP_MAX {
                        let stepped =
                            AABB::from_pos_size(Vec2::new(target_x, target_bottom), body.size);
                        if !Self::has_solid_overlap(stepped, world, registry) {
                            body.position.0.x = target_x;
                            body.position.0.y = target_bottom;
                            body.on_ground = true;
                            return true;
                        }
                    }
                }
            } else if let Some(target_top) = step_target_top {
                let step_y = target_top - body.size.y;
                let rise = body.position.0.y - step_y;
                if rise > 0.0 && rise <= STEP_UP_MAX {
                    let stepped = AABB::from_pos_size(Vec2::new(target_x, step_y), body.size);
                    if !Self::has_solid_overlap(stepped, world, registry) {
                        body.position.0.x = target_x;
                        body.position.0.y = step_y;
                        body.on_ground = true;
                        return true;
                    }
                }
            }
        }

        if let Some(stop_x) = blocked_right_x {
            body.position.0.x = stop_x;
            body.against_wall_right = true;
            return false;
        }
        if let Some(stop_x) = blocked_left_x {
            body.position.0.x = stop_x;
            body.against_wall_left = true;
            return false;
        }

        body.position.0.x = target_x;
        true
    }

    fn resolve_vertical(
        body: &mut PhysicsBody,
        world: &WorldMap,
        registry: &TileRegistry,
        prev_grounded: bool,
        prev_on_slope: bool,
        horiz_delta: f32,
    ) -> CollisionStepResult {
        let inverted = body.is_inverted_gravity();
        let impact_vy = body.velocity.y;
        let prev_aabb = body.aabb();
        body.position.0.y += body.velocity.y;
        let new_aabb = body.aabb();

        body.on_ground = false;
        body.against_ceiling = false;
        body.landed_on_bouncy = false;

        let min_x = new_aabb.min.x + EDGE_EPS;
        let max_x = (new_aabb.max.x - EDGE_EPS).max(min_x);
        let min_tx = (min_x / TILE_SIZE).floor() as i32;
        let max_tx = (max_x / TILE_SIZE).floor() as i32;

        let downhill_snap = (horiz_delta + SLOPE_SNAP_EPS).min(TILE_SIZE);
        let search_pad = if prev_grounded {
            downhill_snap
        } else {
            SLOPE_SNAP_EPS
        };
        let sweep_min_y =
            prev_aabb.min.y.min(new_aabb.min.y) - if inverted { search_pad } else { EDGE_EPS };
        let sweep_max_y =
            prev_aabb.max.y.max(new_aabb.max.y) + if !inverted { search_pad } else { EDGE_EPS };
        let min_ty = (sweep_min_y / TILE_SIZE).floor() as i32;
        let max_ty = (sweep_max_y / TILE_SIZE).floor() as i32;

        let check_down =
            (!inverted && body.velocity.y >= 0.0) || (inverted && body.velocity.y > 0.0);
        let check_up = (inverted && body.velocity.y <= 0.0) || (!inverted && body.velocity.y < 0.0);

        let mut best_floor_y: Option<f32> = None;
        let mut floor_bouncy = false;
        let mut best_ceil_y: Option<f32> = None;
        let mut ceil_bouncy = false;

        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let Some(tile) = world.get_tile(TilePos::new(tx, ty)) else {
                    continue;
                };
                let is_plat = is_platform_tile(&tile, registry);
                if !tile.is_solid() && !is_plat {
                    continue;
                }
                if is_plat && (body.ignore_platforms || inverted) {
                    continue;
                }

                let (min_lx, max_lx) = tile_x_overlap_bounds(new_aabb, tx);
                let (eff_top, eff_bottom) =
                    effective_surface_bounds(tile.slope(), ty, min_lx, max_lx);
                let tile_top = ty as f32 * TILE_SIZE;
                let slope_snap = if prev_grounded && (tile.slope().is_slope() || prev_on_slope) {
                    downhill_snap
                } else {
                    SLOPE_SNAP_EPS
                };
                let tile_bouncy = tile_flag_is_bouncy(tile.tile_id);

                if check_down {
                    let can_land_top = if is_plat {
                        let plat_snap = if prev_grounded && prev_on_slope {
                            downhill_snap
                        } else {
                            0.5
                        };
                        prev_aabb.max.y <= tile_top + SLOPE_SNAP_EPS
                            && new_aabb.max.y >= tile_top - plat_snap
                    } else {
                        let snap = if !inverted {
                            slope_snap
                        } else {
                            SLOPE_SNAP_EPS
                        };
                        let normal_sweep = prev_aabb.max.y <= eff_top + PREV_SURFACE_TOL
                            && new_aabb.max.y >= eff_top - snap;
                        let deep_recovery =
                            prev_aabb.min.y < eff_top - EDGE_EPS && new_aabb.max.y > eff_top;
                        normal_sweep || deep_recovery
                    };
                    if can_land_top {
                        let cand_y = eff_top - body.size.y;
                        match best_floor_y {
                            None => {
                                best_floor_y = Some(cand_y);
                                floor_bouncy = tile_bouncy;
                            }
                            Some(best) if cand_y < best - EDGE_EPS => {
                                best_floor_y = Some(cand_y);
                                floor_bouncy = tile_bouncy;
                            }
                            Some(best) if (cand_y - best).abs() <= EDGE_EPS => {
                                floor_bouncy |= tile_bouncy;
                            }
                            _ => {}
                        }
                    }
                }

                if check_up && !is_plat {
                    let can_hit_bottom = if inverted {
                        let inverted_sweep = prev_aabb.min.y >= eff_bottom - PREV_SURFACE_TOL
                            && new_aabb.min.y <= eff_bottom + slope_snap;
                        let deep_recovery =
                            prev_aabb.max.y > eff_bottom + EDGE_EPS && new_aabb.min.y < eff_bottom;
                        inverted_sweep || deep_recovery
                    } else {
                        let ceil_sweep = prev_aabb.min.y >= eff_bottom - PREV_SURFACE_TOL
                            && new_aabb.min.y < eff_bottom;
                        let deep_recovery =
                            prev_aabb.max.y > eff_bottom + EDGE_EPS && new_aabb.min.y < eff_bottom;
                        ceil_sweep || deep_recovery
                    };
                    if can_hit_bottom {
                        match best_ceil_y {
                            None => {
                                best_ceil_y = Some(eff_bottom);
                                ceil_bouncy = tile_bouncy;
                            }
                            Some(best) if eff_bottom > best + EDGE_EPS => {
                                best_ceil_y = Some(eff_bottom);
                                ceil_bouncy = tile_bouncy;
                            }
                            Some(best) if (eff_bottom - best).abs() <= EDGE_EPS => {
                                ceil_bouncy |= tile_bouncy;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        let mut bounced = false;
        if let Some(y) = best_floor_y {
            body.position.0.y = y;
            if inverted {
                body.velocity.y = 0.0;
                body.against_ceiling = true;
            } else if floor_bouncy {
                body.landed_on_bouncy = true;
                if impact_vy > 2.5 {
                    body.velocity.y = -(impact_vy.abs() * 0.90).clamp(6.0, 18.0);
                    body.on_ground = false;
                    bounced = true;
                } else {
                    body.velocity.y = 0.0;
                    body.on_ground = true;
                }
            } else {
                body.velocity.y = 0.0;
                body.on_ground = true;
            }
        } else if let Some(y) = best_ceil_y {
            body.position.0.y = y;
            if inverted {
                if ceil_bouncy {
                    body.landed_on_bouncy = true;
                    if impact_vy < -2.5 {
                        body.velocity.y = (impact_vy.abs() * 0.90).clamp(6.0, 18.0);
                        body.on_ground = false;
                        bounced = true;
                    } else {
                        body.velocity.y = 0.0;
                        body.on_ground = true;
                    }
                } else {
                    body.velocity.y = 0.0;
                    body.on_ground = true;
                }
            } else {
                body.velocity.y = 0.0;
                body.against_ceiling = true;
            }
        }

        CollisionStepResult {
            landed_on_bouncy: body.landed_on_bouncy,
            bounced,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use terraria_core::prelude::{TileId, WorldPos};
    use terraria_world::prelude::{Tile, TileProperties};

    #[test]
    fn reversed_gravity_lands_on_ceiling_is_stable_and_clamps_upward_fall_speed() {
        let world = WorldMap::new(20, 30);
        let registry = TileRegistry::new();
        for x in 3..8 {
            let mut tile = Tile::EMPTY;
            tile.tile_id = 1;
            tile.set_active(true);
            world.set_tile(TilePos::new(x, 4), tile);
        }
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 90.0), glam::Vec2::splat(16.0));
        body.gravity = -0.4;
        for _ in 0..100 {
            CollisionSolver::step(&mut body, &world, &registry);
        }
        assert_eq!(body.position.y(), 80.0);
        assert!(body.on_ground);
        assert!(!body.against_ceiling);
        assert_eq!(body.velocity.y, 0.0);
        body.position = WorldPos::new(200.0, 400.0);
        body.velocity.y = -30.0;
        body.max_fall_speed = 10.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.velocity.y, -10.0);
    }

    #[test]
    fn reversed_gravity_passes_platforms_and_lands_on_upper_slopes() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();
        let mut tile = Tile::EMPTY;
        tile.tile_id = 19;
        tile.set_active(true);
        world.set_tile(TilePos::new(5, 5), tile);
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 100.0), glam::Vec2::splat(16.0));
        body.gravity = -0.4;
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.position.y() < 96.0);
        assert!(!body.on_ground);
        tile.tile_id = 1;
        tile.set_slope(terraria_core::types::SlopeType::SlopeUpRight);
        world.set_tile(TilePos::new(5, 5), tile);

        // Asymmetric left overlap (rel_x = 2.0 -> effective_bottom = 80 + 2 = 82.0)
        body.position = WorldPos::new(66.0, 88.0);
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.y() - 82.0).abs() <= 0.01);

        // Asymmetric right overlap (rel_x = 14.0 -> effective_bottom = 80 + 14 = 94.0)
        body.position = WorldPos::new(78.0, 98.0);
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.y() - 94.0).abs() <= 0.01);
    }

    #[test]
    fn test_vertical_collision_landing() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Place a solid tile at (5, 5) => world pixels [80, 96]
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(TilePos::new(5, 5), tile);

        // Body right above tile: position (80, 60), size (16, 16). Falling with velocity.y = 5.0
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 60.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Should land on top of the tile at y = 80.0 - 16.0 = 64.0
        assert_eq!(body.position.0.y, 64.0);
        assert_eq!(body.velocity.y, 0.0);
        assert!(body.on_ground);
    }

    #[test]
    fn test_platform_landing_and_drop_through() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(2),
            TileProperties {
                solid: true,
                platform: true,
                ..Default::default()
            },
        );

        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(2));
        tile.set_active(true);
        world.set_tile(TilePos::new(5, 5), tile);

        // Body right above platform
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 60.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;

        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.y, 64.0);
        assert_eq!(body.velocity.y, 0.0);
        assert!(body.on_ground);

        // Now with ignore_platforms set to true, body should fall through
        body.ignore_platforms = true;
        CollisionSolver::step(&mut body, &world, &registry);
        // Step adds gravity (0.4) and moves body down past the platform top (64.0)
        assert!(body.position.0.y > 64.0);
        assert!(!body.on_ground);
    }

    #[test]
    fn test_horizontal_wall_collision_right() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Solid block at tile (6, 5) => world x in [96, 112]
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(TilePos::new(6, 5), tile);

        // Body at x = 88.0, size 16x16, moving right with vel.x = 5.0
        let mut body = PhysicsBody::new(WorldPos::new(88.0, 80.0), Vec2::new(16.0, 16.0));
        body.velocity.x = 5.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Body should be stopped at x = 96.0 - 16.0 = 80.0
        assert_eq!(body.position.0.x, 80.0);
        assert_eq!(body.velocity.x, 0.0);
    }

    #[test]
    fn test_horizontal_wall_collision_left() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Solid block at tile (4, 5) => world x in [64, 80]
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(TilePos::new(4, 5), tile);

        // Body at x = 82.0, moving left with vel.x = -5.0
        let mut body = PhysicsBody::new(WorldPos::new(82.0, 80.0), Vec2::new(16.0, 16.0));
        body.velocity.x = -5.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Body should be stopped at x = 80.0
        assert_eq!(body.position.0.x, 80.0);
        assert_eq!(body.velocity.x, 0.0);
    }

    #[test]
    fn test_ceiling_collision() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Solid ceiling tile at (5, 3) => world y in [48, 64]
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(TilePos::new(5, 3), tile);

        // Body at y = 68.0, moving up with vel.y = -6.0
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 68.0), Vec2::new(16.0, 16.0));
        body.velocity.y = -6.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Head hits ceiling bottom at y = 64.0
        assert_eq!(body.position.0.y, 64.0);
        assert_eq!(body.velocity.y, 0.0);
        assert!(body.against_ceiling);
    }

    #[test]
    fn test_half_brick_elevation() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Half brick at tile (5, 5) => world y in [80, 96], half height top is 80 + 8 = 88.0
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        tile.set_slope(terraria_core::types::SlopeType::HalfBrick);
        world.set_tile(TilePos::new(5, 5), tile);

        let mut body = PhysicsBody::new(WorldPos::new(80.0, 70.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 4.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Body should land at y = 88.0 - 16.0 = 72.0
        assert_eq!(body.position.0.y, 72.0);
        assert_eq!(body.velocity.y, 0.0);
        assert!(body.on_ground);
    }

    #[test]
    fn test_terminal_fall_speed_clamping() {
        let world = WorldMap::new(10, 50);
        let registry = TileRegistry::new();

        let mut body = PhysicsBody::new(WorldPos::new(80.0, 20.0), Vec2::new(16.0, 16.0));
        body.max_fall_speed = 10.0;
        body.velocity.y = 9.8;
        body.gravity = 0.5;

        // One step adds 0.5 gravity: 9.8 + 0.5 = 10.3 -> clamped to 10.0
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.velocity.y, 10.0);
    }

    #[test]
    fn test_free_air_movement_without_collision() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut body = PhysicsBody::new(WorldPos::new(100.0, 100.0), Vec2::new(16.0, 16.0));
        body.velocity = Vec2::new(3.0, 2.0);

        CollisionSolver::step(&mut body, &world, &registry);

        // Initial vel.y = 2.0, plus gravity 0.4 = 2.4 => new y = 102.4
        assert_eq!(body.position.0.x, 103.0);
        assert_eq!(body.position.0.y, 102.4);
        assert!(!body.on_ground);
        assert!(!body.against_ceiling);
    }

    #[test]
    fn test_zero_velocity_ground_stability() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(TilePos::new(5, 5), tile);

        // Body precisely on ground at y = 80.0 - 16.0 = 64.0
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 64.0), Vec2::new(16.0, 16.0));
        body.velocity = Vec2::ZERO;

        for _ in 0..10 {
            CollisionSolver::step(&mut body, &world, &registry);
            assert_eq!(body.position.0.y, 64.0);
            assert!(body.on_ground);
        }
    }

    #[test]
    fn test_slope_down_right_gradient() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Slope Down Right at tile (5, 5). Top of tile is 80.0 px, bottom is 96.0 px.
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        tile.set_slope(terraria_core::types::SlopeType::SlopeDownRight);
        world.set_tile(TilePos::new(5, 5), tile);

        // Asymmetric left offset (rel_x = 2.0): effective_top = 80 + 2 = 82.0 -> y = 66.0
        let mut body = PhysicsBody::new(WorldPos::new(82.0, 64.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.0.y - 66.0).abs() <= 0.01);

        // Asymmetric right offset (rel_x = 14.0): effective_top = 80 + 14 = 94.0 -> y = 78.0
        let mut body = PhysicsBody::new(WorldPos::new(94.0, 72.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.0.y - 78.0).abs() <= 0.01);
    }

    #[test]
    fn test_slope_down_left_gradient() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // Slope Down Left at tile (5, 5). Top is 80.0 px, bottom is 96.0 px.
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        tile.set_slope(terraria_core::types::SlopeType::SlopeDownLeft);
        world.set_tile(TilePos::new(5, 5), tile);

        // Asymmetric left overlap (rel_x = 2.0): effective_top = 96 - 2 = 94.0 -> y = 78.0
        let mut body = PhysicsBody::new(WorldPos::new(66.0, 72.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.0.y - 78.0).abs() <= 0.01);

        // Asymmetric right overlap (rel_x = 14.0): effective_top = 96 - 14 = 82.0 -> y = 66.0
        let mut body = PhysicsBody::new(WorldPos::new(78.0, 64.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.0.y - 66.0).abs() <= 0.01);
    }

    #[test]
    fn test_multiple_horizontal_tiles_barrier() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        // 3 solid blocks high wall at column x = 5 (tiles 5,3; 5,4; 5,5)
        for y in 3..=5 {
            let mut tile = Tile::EMPTY;
            tile.set_type(TileId(1));
            tile.set_active(true);
            world.set_tile(TilePos::new(5, y), tile);
        }

        let mut body = PhysicsBody::new(WorldPos::new(66.0, 60.0), Vec2::new(16.0, 32.0));
        body.velocity.x = 8.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Wall at x = 5 * 16 = 80.0 px. Body must be stopped at 80.0 - 16.0 = 64.0
        assert_eq!(body.position.0.x, 64.0);
        assert_eq!(body.velocity.x, 0.0);
    }

    #[test]
    fn test_platform_no_head_collision_when_jumping_up() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(2),
            TileProperties {
                solid: true,
                platform: true,
                ..Default::default()
            },
        );

        // Platform tile at (5, 5) => world y in [80, 96]
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(2));
        tile.set_active(true);
        world.set_tile(TilePos::new(5, 5), tile);

        // Body jumping up from below (y = 86.0), moving upward with vel.y = -6.0
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 86.0), Vec2::new(16.0, 16.0));
        body.velocity.y = -6.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // Platforms should NOT block upward movement (no ceiling collision)
        assert!(!body.against_ceiling);
        assert!(body.position.0.y < 86.0);
    }

    #[test]
    fn test_against_wall_flag_reporting() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );

        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(TilePos::new(6, 5), tile);

        let mut body = PhysicsBody::new(WorldPos::new(78.0, 80.0), Vec2::new(16.0, 16.0));
        body.velocity.x = 4.0;

        CollisionSolver::step(&mut body, &world, &registry);

        assert_eq!(body.position.0.x, 80.0);
        assert!(body.against_wall_right);
    }

    fn make_solid_registry() -> TileRegistry {
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );
        registry
    }

    fn solid_tile(slope: SlopeType) -> Tile {
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        tile.set_slope(slope);
        tile
    }

    #[test]
    fn test_ceiling_slope_up_right_and_left_normal_gravity() {
        let world = WorldMap::new(12, 12);
        let registry = make_solid_registry();

        world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::SlopeUpRight));
        let mut body = PhysicsBody::new(WorldPos::new(66.0, 84.0), Vec2::splat(16.0));
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.against_ceiling);
        assert_eq!(body.velocity.y, 0.0);
        assert!((body.position.0.y - 82.0).abs() <= 0.01);

        let mut body = PhysicsBody::new(WorldPos::new(78.0, 96.0), Vec2::splat(16.0));
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.against_ceiling);
        assert!((body.position.0.y - 94.0).abs() <= 0.01);

        world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::SlopeUpLeft));
        let mut body = PhysicsBody::new(WorldPos::new(82.0, 96.0), Vec2::splat(16.0));
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.against_ceiling);
        assert!((body.position.0.y - 94.0).abs() <= 0.01);

        let mut body = PhysicsBody::new(WorldPos::new(94.0, 84.0), Vec2::splat(16.0));
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.against_ceiling);
        assert!((body.position.0.y - 82.0).abs() <= 0.01);
    }

    #[test]
    fn test_inverted_gravity_slope_up_left_asymmetric() {
        let world = WorldMap::new(12, 12);
        let registry = make_solid_registry();
        world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::SlopeUpLeft));

        let mut body = PhysicsBody::new(WorldPos::new(82.0, 98.0), Vec2::splat(16.0));
        body.inverted_gravity = true;
        body.gravity = -0.4;
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.0.y - 94.0).abs() <= 0.01);

        let mut body = PhysicsBody::new(WorldPos::new(94.0, 88.0), Vec2::splat(16.0));
        body.inverted_gravity = true;
        body.gravity = -0.4;
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.on_ground);
        assert!((body.position.0.y - 82.0).abs() <= 0.01);
    }

    #[test]
    fn test_grappled_inverted_gravity_ignores_platforms_and_lands_on_ceiling() {
        let world = WorldMap::new(12, 12);
        let registry = make_solid_registry();
        let mut plat = Tile::EMPTY;
        plat.set_type(TileId::PLATFORMS);
        plat.set_active(true);
        world.set_tile(TilePos::new(5, 5), plat);

        // Moving down across platform while grappled (gravity == 0.0) and inverted
        let mut body = PhysicsBody::new(WorldPos::new(78.0, 50.0), Vec2::new(20.0, 42.0));
        body.inverted_gravity = true;
        body.gravity = 0.0;
        body.velocity.y = 4.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.y, 54.0);
        assert!(!body.on_ground);
        assert!(!body.against_ceiling);

        // Moving up across platform while grappled and inverted
        body.position = WorldPos::new(78.0, 100.0);
        body.velocity.y = -6.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.y, 94.0);
        assert!(!body.on_ground);

        // Solid ceiling tile at (5, 4) => bottom at y = 80.0 still grounds grappled inverted body
        world.set_tile(TilePos::new(5, 4), solid_tile(SlopeType::None));
        body.position = WorldPos::new(78.0, 82.0);
        body.velocity.y = -4.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.y, 80.0);
        assert!(body.on_ground);
    }

    #[test]
    fn test_inverted_gravity_fast_ceiling_no_tunnel_and_deep_recovery() {
        let world = WorldMap::new(12, 12);
        let registry = make_solid_registry();
        world.set_tile(TilePos::new(5, 4), solid_tile(SlopeType::None));

        // 1-tile ceiling non-tunneling at high upward velocity
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 90.0), Vec2::splat(16.0));
        body.inverted_gravity = true;
        body.gravity = -0.4;
        body.max_fall_speed = 30.0;
        body.velocity.y = -26.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.y, 80.0);
        assert!(body.on_ground);

        // >6px ceiling embed recovery ejects cleanly to tile_bottom = 80.0
        let mut embedded = PhysicsBody::new(WorldPos::new(80.0, 70.0), Vec2::splat(16.0));
        embedded.inverted_gravity = true;
        embedded.gravity = -0.4;
        CollisionSolver::step(&mut embedded, &world, &registry);
        assert_eq!(embedded.position.0.y, 80.0);
        assert!(embedded.on_ground);
    }

    #[test]
    fn test_half_brick_step_up_vs_airborne_block_and_low_ceiling() {
        let world = WorldMap::new(14, 12);
        let registry = make_solid_registry();

        for tx in 3..=7 {
            world.set_tile(TilePos::new(tx, 6), solid_tile(SlopeType::None));
        }
        world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::HalfBrick));

        // Grounded walk right onto HalfBrick (8px step-up without falling through)
        let mut body = PhysicsBody::new(WorldPos::new(60.0, 80.0), Vec2::splat(16.0));
        for _ in 0..6 {
            body.velocity.x = 4.0;
            CollisionSolver::step(&mut body, &world, &registry);
        }
        assert_eq!(body.position.0.x, 84.0);
        assert_eq!(body.position.0.y, 72.0);
        assert!(body.on_ground);

        // Grounded walk left onto HalfBrick
        let mut body_left = PhysicsBody::new(WorldPos::new(96.0, 80.0), Vec2::splat(16.0));
        for _ in 0..6 {
            body_left.velocity.x = -4.0;
            CollisionSolver::step(&mut body_left, &world, &registry);
        }
        assert_eq!(body_left.position.0.x, 72.0);
        assert_eq!(body_left.position.0.y, 72.0);
        assert!(body_left.on_ground);

        // Blocked headroom above HalfBrick prevents step-up and stops against wall
        world.set_tile(TilePos::new(5, 4), solid_tile(SlopeType::None));
        let mut blocked = PhysicsBody::new(WorldPos::new(60.0, 80.0), Vec2::splat(16.0));
        blocked.on_ground = true;
        blocked.velocity.x = 6.0;
        CollisionSolver::step(&mut blocked, &world, &registry);
        assert_eq!(blocked.position.0.x, 64.0);
        assert_eq!(blocked.velocity.x, 0.0);
        assert!(blocked.against_wall_right);

        // Airborne side collision into standalone HalfBrick blocks horizontally instead of clipping
        let air_world = WorldMap::new(12, 12);
        air_world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::HalfBrick));
        let mut airborne = PhysicsBody::new(WorldPos::new(62.0, 80.0), Vec2::splat(16.0));
        airborne.velocity.x = 5.0;
        CollisionSolver::step(&mut airborne, &air_world, &registry);
        assert_eq!(airborne.position.0.x, 64.0);
        assert_eq!(airborne.velocity.x, 0.0);
        assert!(airborne.against_wall_right);
    }

    #[test]
    fn test_one_tile_step_up_and_slope_ramp_walk() {
        let world = WorldMap::new(14, 12);
        let registry = make_solid_registry();

        for tx in 2..=4 {
            world.set_tile(TilePos::new(tx, 6), solid_tile(SlopeType::None));
        }
        world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::None));
        world.set_tile(TilePos::new(6, 5), solid_tile(SlopeType::None));

        // Grounded 20x42 player steps cleanly up 1-tile ledge
        let mut player = PhysicsBody::new(WorldPos::new(58.0, 54.0), Vec2::new(20.0, 42.0));
        for _ in 0..4 {
            player.velocity.x = 4.0;
            CollisionSolver::step(&mut player, &world, &registry);
        }
        assert_eq!(player.position.0.x, 74.0);
        assert_eq!(player.position.0.y, 38.0);
        assert!(player.on_ground);

        // Low ceiling blocks 1-tile step-up cleanly
        world.set_tile(TilePos::new(5, 2), solid_tile(SlopeType::None));
        let mut blocked = PhysicsBody::new(WorldPos::new(58.0, 54.0), Vec2::new(20.0, 42.0));
        blocked.on_ground = true;
        blocked.velocity.x = 4.0;
        CollisionSolver::step(&mut blocked, &world, &registry);
        assert_eq!(blocked.position.0.x, 60.0);
        assert!(blocked.against_wall_right);

        // Smooth 2-tile SlopeDownLeft ramp climb and descent
        let ramp_world = WorldMap::new(14, 12);
        ramp_world.set_tile(TilePos::new(4, 6), solid_tile(SlopeType::None));
        ramp_world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::SlopeDownLeft));
        ramp_world.set_tile(TilePos::new(6, 4), solid_tile(SlopeType::SlopeDownLeft));
        ramp_world.set_tile(TilePos::new(7, 4), solid_tile(SlopeType::None));

        let mut walker = PhysicsBody::new(WorldPos::new(60.0, 54.0), Vec2::new(20.0, 42.0));
        walker.on_ground = true;
        for _ in 0..18 {
            walker.velocity.x = 3.0;
            CollisionSolver::step(&mut walker, &ramp_world, &registry);
            assert!(!walker.against_wall_right);
        }
        assert_eq!(walker.position.0.x, 114.0);
        assert_eq!(walker.position.0.y, 22.0);
        assert!(walker.on_ground);

        for _ in 0..18 {
            walker.velocity.x = -3.0;
            CollisionSolver::step(&mut walker, &ramp_world, &registry);
            assert!(!walker.against_wall_left);
        }
        assert_eq!(walker.position.0.x, 60.0);
        assert_eq!(walker.position.0.y, 54.0);
        assert!(walker.on_ground);

        // Wide body straddling full block (4, 5) + HalfBrick (5, 5) takes highest surface (80.0)
        let straddle_world = WorldMap::new(12, 12);
        straddle_world.set_tile(TilePos::new(4, 5), solid_tile(SlopeType::None));
        straddle_world.set_tile(TilePos::new(5, 5), solid_tile(SlopeType::HalfBrick));
        let mut wide = PhysicsBody::new(WorldPos::new(70.0, 60.0), Vec2::new(20.0, 16.0));
        wide.velocity.y = 5.0;
        CollisionSolver::step(&mut wide, &straddle_world, &registry);
        assert_eq!(wide.position.0.y, 64.0);
        assert!(wide.on_ground);
    }

    #[test]
    fn test_fast_horizontal_knockback_symmetric_left_and_right() {
        let world = WorldMap::new(14, 12);
        let registry = make_solid_registry();

        for tx in 4..=5 {
            for ty in 3..=6 {
                world.set_tile(TilePos::new(tx, ty), solid_tile(SlopeType::None));
            }
        }

        // Fast leftward knockback against 2-column wall must stop at outer face x = 96.0 (never interior 80.0)
        let mut left_kb = PhysicsBody::new(WorldPos::new(104.0, 54.0), Vec2::new(20.0, 42.0));
        left_kb.gravity = 0.0;
        left_kb.velocity.x = -28.0;
        CollisionSolver::step(&mut left_kb, &world, &registry);
        assert_eq!(left_kb.position.0.x, 96.0);
        assert_eq!(left_kb.velocity.x, 0.0);
        assert!(left_kb.against_wall_left);

        // Symmetric fast rightward knockback stops at x = 64.0 - 20.0 = 44.0
        let mut right_kb = PhysicsBody::new(WorldPos::new(36.0, 54.0), Vec2::new(20.0, 42.0));
        right_kb.gravity = 0.0;
        right_kb.velocity.x = 28.0;
        CollisionSolver::step(&mut right_kb, &world, &registry);
        assert_eq!(right_kb.position.0.x, 44.0);
        assert_eq!(right_kb.velocity.x, 0.0);
        assert!(right_kb.against_wall_right);

        // 1-tile wall non-tunneling on both sides
        let thin_world = WorldMap::new(14, 12);
        for ty in 3..=6 {
            thin_world.set_tile(TilePos::new(5, ty), solid_tile(SlopeType::None));
        }
        let mut thin_left = PhysicsBody::new(WorldPos::new(104.0, 54.0), Vec2::new(20.0, 42.0));
        thin_left.gravity = 0.0;
        thin_left.velocity.x = -28.0;
        CollisionSolver::step(&mut thin_left, &thin_world, &registry);
        assert_eq!(thin_left.position.0.x, 96.0);
        assert!(thin_left.against_wall_left);

        let mut thin_right = PhysicsBody::new(WorldPos::new(52.0, 54.0), Vec2::new(20.0, 42.0));
        thin_right.gravity = 0.0;
        thin_right.velocity.x = 28.0;
        CollisionSolver::step(&mut thin_right, &thin_world, &registry);
        assert_eq!(thin_right.position.0.x, 60.0);
        assert!(thin_right.against_wall_right);
    }

    #[test]
    fn test_flush_ceiling_and_floor_epsilons_no_snag() {
        let world = WorldMap::new(14, 12);
        let registry = make_solid_registry();

        for tx in 2..=9 {
            world.set_tile(TilePos::new(tx, 3), solid_tile(SlopeType::None));
            world.set_tile(TilePos::new(tx, 7), solid_tile(SlopeType::None));
        }

        // Flush against ceiling bottom (y = 64.0) moving left and right
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 64.0), Vec2::splat(16.0));
        body.gravity = 0.0;
        body.velocity.x = -5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.x, 75.0);
        assert!(!body.against_wall_left);

        body.velocity.x = 5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.x, 80.0);
        assert!(!body.against_wall_right);

        // Flush atop floor (max.y = 112.0) moving left
        let mut floor_body = PhysicsBody::new(WorldPos::new(80.0, 96.0), Vec2::splat(16.0));
        floor_body.gravity = 0.0;
        floor_body.velocity.x = -5.0;
        CollisionSolver::step(&mut floor_body, &world, &registry);
        assert_eq!(floor_body.position.0.x, 75.0);
        assert!(!floor_body.against_wall_left);
    }

    #[test]
    fn test_real_platform_tile_id_19_solid_top_and_actuation() {
        let world = WorldMap::new(12, 12);
        let registry = TileRegistry::new();

        let mut plat = Tile::EMPTY;
        plat.set_type(TileId::PLATFORMS);
        plat.set_active(true);
        assert!(!plat.is_solid());
        assert!(plat.is_solid_top());
        world.set_tile(TilePos::new(5, 5), plat);

        // Landing from above on TileId(19) works even when Tile::is_solid() is false
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 60.0), Vec2::splat(16.0));
        body.velocity.y = 5.0;
        CollisionSolver::step(&mut body, &world, &registry);
        assert_eq!(body.position.0.y, 64.0);
        assert!(body.on_ground);

        // Horizontal movement passes freely through TileId(19)
        let mut side = PhysicsBody::new(WorldPos::new(66.0, 80.0), Vec2::splat(16.0));
        side.gravity = 0.0;
        side.velocity.x = 6.0;
        CollisionSolver::step(&mut side, &world, &registry);
        assert_eq!(side.position.0.x, 72.0);
        assert!(!side.against_wall_right);

        // Jumping up passes freely through TileId(19)
        let mut up = PhysicsBody::new(WorldPos::new(80.0, 86.0), Vec2::splat(16.0));
        up.velocity.y = -6.0;
        CollisionSolver::step(&mut up, &world, &registry);
        assert!(!up.against_ceiling);
        assert!(up.position.0.y < 86.0);

        // Drop-through with ignore_platforms falls through TileId(19)
        body.ignore_platforms = true;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.position.0.y > 64.0);
        assert!(!body.on_ground);

        // Actuated (in_active) platform does not block downward landing
        plat.set_in_active(true);
        world.set_tile(TilePos::new(5, 5), plat);
        let mut actuated = PhysicsBody::new(WorldPos::new(80.0, 60.0), Vec2::splat(16.0));
        actuated.velocity.y = 5.0;
        CollisionSolver::step(&mut actuated, &world, &registry);
        assert!(actuated.position.0.y > 64.0);
        assert!(!actuated.on_ground);
    }

    #[test]
    fn landing_on_pink_slime_block_and_silly_balloons_bounces_upward_and_flags_bouncy() {
        let world = WorldMap::new(16, 16);
        let registry = TileRegistry::new();

        // Pink Slime Block (canonical TileID 371) at tile (5, 6) => world y in [96, 112]
        let mut pink_slime = Tile::EMPTY;
        pink_slime.set_active(true);
        pink_slime.tile_id = 371;
        world.set_tile(TilePos::new(5, 6), pink_slime);

        // Falling fast onto Pink Slime Block: 9.6 + 0.4 gravity = 10.0 impact_vy -> bounce -9.0
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 74.0), Vec2::splat(16.0));
        body.velocity.y = 9.6;
        let res = CollisionSolver::step_with_result(&mut body, &world, &registry);
        assert!(res.landed_on_bouncy);
        assert!(res.bounced);
        assert!(body.landed_on_bouncy);
        assert!(!body.on_ground);
        assert_eq!(body.position.0.y, 80.0);
        assert!((body.velocity.y - (-9.0)).abs() < 1e-4);

        // Next tick continues ascending freely off the bouncy block
        let prev_y = body.position.0.y;
        CollisionSolver::step(&mut body, &world, &registry);
        assert!(body.position.0.y < prev_y);
        assert!(!body.landed_on_bouncy);

        // Moderate impact clamps minimum bounce speed to -6.0 (3.0 * 0.90 = 2.7 -> 6.0)
        let mut mild = PhysicsBody::new(WorldPos::new(80.0, 78.0), Vec2::splat(16.0));
        mild.velocity.y = 2.6; // +0.4 gravity = 3.0 > 2.5
        let mild_res = CollisionSolver::step_with_result(&mut mild, &world, &registry);
        assert!(mild_res.landed_on_bouncy && mild_res.bounced);
        assert!((mild.velocity.y - (-6.0)).abs() < 1e-4);

        // Extreme impact clamps maximum bounce speed to -18.0
        let mut fast = PhysicsBody::new(WorldPos::new(80.0, 62.0), Vec2::splat(16.0));
        fast.max_fall_speed = 30.0;
        fast.velocity.y = 24.6; // +0.4 gravity = 25.0 -> 22.5 clamped to 18.0
        let fast_res = CollisionSolver::step_with_result(&mut fast, &world, &registry);
        assert!(fast_res.landed_on_bouncy && fast_res.bounced);
        assert!((fast.velocity.y - (-18.0)).abs() < 1e-4);

        // Gentle contact (impact_vy <= 2.5) comes to rest while still reporting landed_on_bouncy
        let mut gentle = PhysicsBody::new(WorldPos::new(80.0, 79.0), Vec2::splat(16.0));
        gentle.velocity.y = 1.0; // +0.4 gravity = 1.4 <= 2.5
        let gentle_res = CollisionSolver::step_with_result(&mut gentle, &world, &registry);
        assert!(gentle_res.landed_on_bouncy);
        assert!(!gentle_res.bounced);
        assert!(gentle.on_ground);
        assert_eq!(gentle.velocity.y, 0.0);

        // Silly Balloon Pink (446) also bounces; Stone (1) and Living Mahogany Leaves (384) do not
        let mut balloon = Tile::EMPTY;
        balloon.set_active(true);
        balloon.tile_id = 446;
        world.set_tile(TilePos::new(7, 6), balloon);
        let mut b_body = PhysicsBody::new(WorldPos::new(112.0, 74.0), Vec2::splat(16.0));
        b_body.velocity.y = 7.6; // +0.4 = 8.0 -> -7.2
        CollisionSolver::step(&mut b_body, &world, &registry);
        assert!(b_body.landed_on_bouncy);
        assert!((b_body.velocity.y - (-7.2)).abs() < 1e-4);

        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        world.set_tile(TilePos::new(9, 6), stone);
        let mut s_body = PhysicsBody::new(WorldPos::new(144.0, 74.0), Vec2::splat(16.0));
        s_body.velocity.y = 7.6;
        CollisionSolver::step(&mut s_body, &world, &registry);
        assert!(!s_body.landed_on_bouncy);
        assert!(s_body.on_ground);
        assert_eq!(s_body.velocity.y, 0.0);

        // Canonical Main.tileSolidTop furniture (e.g. Table 14, Anvil 16, Bookcase 101, Bunny Cage 275)
        // also behave as one-way standable platforms.
        for (idx, tile_id) in [14u16, 16, 87, 88, 101, 275].into_iter().enumerate() {
            let tx = 2 + idx as i32;
            let mut top_tile = Tile::EMPTY;
            top_tile.set_active(true);
            top_tile.tile_id = tile_id;
            world.set_tile(TilePos::new(tx, 10), top_tile);

            let mut mover =
                PhysicsBody::new(WorldPos::new(tx as f32 * 16.0, 140.0), Vec2::splat(16.0));
            mover.velocity.y = 5.0;
            CollisionSolver::step(&mut mover, &world, &registry);
            assert!(
                mover.on_ground,
                "Expected one-way landing on tileSolidTop {tile_id}"
            );
            assert_eq!(mover.position.0.y, 144.0);
        }
    }
}
