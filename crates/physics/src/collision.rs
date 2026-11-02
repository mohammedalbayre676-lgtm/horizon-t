//! AABB and slope collision solver against world tile grid.

use crate::body::PhysicsBody;
use terraria_core::prelude::{TilePos, TILE_SIZE};
use terraria_world::prelude::{TileRegistry, WorldMap};

pub struct CollisionSolver;

impl CollisionSolver {
    /// Integrates velocity and resolves collisions against the tile grid for a physics body.
    pub fn step(body: &mut PhysicsBody, world: &WorldMap, registry: &TileRegistry) {
        // Apply gravity
        body.velocity.y = (body.velocity.y + body.gravity).min(body.max_fall_speed);

        // Separate axis resolution: Move X first, resolve X collisions, then move Y, resolve Y.
        Self::resolve_horizontal(body, world, registry);
        Self::resolve_vertical(body, world, registry);
    }

    fn resolve_horizontal(body: &mut PhysicsBody, world: &WorldMap, registry: &TileRegistry) {
        body.position.0.x += body.velocity.x;
        body.against_wall_left = false;
        body.against_wall_right = false;

        let aabb = body.aabb();
        let min_tx = (aabb.min.x / TILE_SIZE).floor() as i32;
        let max_tx = (aabb.max.x / TILE_SIZE).floor() as i32;
        let min_ty = (aabb.min.y / TILE_SIZE).floor() as i32;
        // Do not include the tile below the feet as a horizontal wall
        let max_ty = ((aabb.max.y - 0.05) / TILE_SIZE).floor() as i32;

        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let pos = TilePos::new(tx, ty);
                if let Some(tile) = world.get_tile(pos) {
                    if !tile.is_solid() {
                        continue;
                    }
                    if tile.slope().is_slope() || tile.slope().is_half_brick() {
                        continue; // Slopes and half-bricks do not block horizontally; player steps up them smoothly
                    }
                    if let Some(props) = registry.get(terraria_core::prelude::TileId(tile.tile_id))
                    {
                        if props.platform {
                            continue; // Platforms do not block horizontally
                        }
                    }

                    let tile_left = tx as f32 * TILE_SIZE;
                    let tile_right = tile_left + TILE_SIZE;

                    if body.velocity.x > 0.0 && aabb.max.x > tile_left && aabb.min.x < tile_left {
                        body.position.0.x = tile_left - body.size.x;
                        body.velocity.x = 0.0;
                        body.against_wall_right = true;
                    } else if body.velocity.x < 0.0
                        && aabb.min.x < tile_right
                        && aabb.max.x > tile_right
                    {
                        body.position.0.x = tile_right;
                        body.velocity.x = 0.0;
                        body.against_wall_left = true;
                    }
                }
            }
        }
    }

    fn resolve_vertical(body: &mut PhysicsBody, world: &WorldMap, registry: &TileRegistry) {
        body.position.0.y += body.velocity.y;
        body.on_ground = false;
        body.against_ceiling = false;

        let aabb = body.aabb();
        // Do not include the tile to the side as a vertical floor
        let min_tx = (aabb.min.x / TILE_SIZE).floor() as i32;
        let max_tx = ((aabb.max.x - 0.05) / TILE_SIZE).floor() as i32;
        let min_ty = (aabb.min.y / TILE_SIZE).floor() as i32;
        let max_ty = (aabb.max.y / TILE_SIZE).floor() as i32;

        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let pos = TilePos::new(tx, ty);
                if let Some(tile) = world.get_tile(pos) {
                    if !tile.is_solid() {
                        continue;
                    }

                    let is_platform = registry
                        .get(terraria_core::prelude::TileId(tile.tile_id))
                        .map(|p| p.platform)
                        .unwrap_or(false);

                    if is_platform && body.ignore_platforms {
                        continue;
                    }

                    let tile_top = ty as f32 * TILE_SIZE;
                    let tile_bottom = tile_top + TILE_SIZE;

                    let effective_top = match tile.slope() {
                        terraria_core::types::SlopeType::HalfBrick => tile_top + TILE_SIZE * 0.5,
                        terraria_core::types::SlopeType::SlopeDownRight => {
                            let rel_x = (body.position.0.x + body.size.x * 0.5
                                - tx as f32 * TILE_SIZE)
                                .clamp(0.0, TILE_SIZE);
                            tile_top + TILE_SIZE - rel_x
                        }
                        terraria_core::types::SlopeType::SlopeDownLeft => {
                            let rel_x = (body.position.0.x + body.size.x * 0.5
                                - tx as f32 * TILE_SIZE)
                                .clamp(0.0, TILE_SIZE);
                            tile_top + rel_x
                        }
                        _ => tile_top,
                    };

                    if body.velocity.y >= 0.0
                        && aabb.max.y >= effective_top - 2.0
                        && (aabb.max.y - body.velocity.y) <= effective_top + 6.0
                    {
                        body.position.0.y = effective_top - body.size.y;
                        body.velocity.y = 0.0;
                        body.on_ground = true;
                    } else if !is_platform
                        && body.velocity.y < 0.0
                        && aabb.min.y < tile_bottom
                        && aabb.max.y > tile_bottom
                    {
                        body.position.0.y = tile_bottom;
                        body.velocity.y = 0.0;
                        body.against_ceiling = true;
                    }
                }
            }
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

        // Slope Down Right at tile (5, 5). Top of tile is 80.0 px.
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        tile.set_slope(terraria_core::types::SlopeType::SlopeDownRight);
        world.set_tile(TilePos::new(5, 5), tile);

        // Body at left side of tile (x = 80.0), size 16x16, falling
        let mut body = PhysicsBody::new(WorldPos::new(80.0, 70.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;

        CollisionSolver::step(&mut body, &world, &registry);

        // On a SlopeDownRight, left side (rel_x = 8.0) effective top is 80 + 16 - 8 = 88.0
        // Body y should land at effective_top - 16 = 72.0
        assert!(body.on_ground);
        assert!((body.position.0.y - 72.0).abs() <= 1.0);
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

        // Slope Down Left at tile (5, 5).
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        tile.set_slope(terraria_core::types::SlopeType::SlopeDownLeft);
        world.set_tile(TilePos::new(5, 5), tile);

        let mut body = PhysicsBody::new(WorldPos::new(80.0, 70.0), Vec2::new(16.0, 16.0));
        body.velocity.y = 5.0;

        CollisionSolver::step(&mut body, &world, &registry);

        assert!(body.on_ground);
        assert!((body.position.0.y - 72.0).abs() <= 1.0);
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
}
