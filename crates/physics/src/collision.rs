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

                    if body.velocity.y >= 0.0
                        && aabb.max.y > tile_top
                        && (aabb.max.y - body.velocity.y) <= tile_top + 4.0
                    {
                        body.position.0.y = tile_top - body.size.y;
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
}
