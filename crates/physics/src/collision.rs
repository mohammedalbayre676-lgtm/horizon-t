//! AABB and slope collision solver against world tile grid.

use terraria_core::prelude::{TilePos, WorldPos, TILE_SIZE};
use terraria_world::prelude::{TileRegistry, WorldMap};
use crate::body::PhysicsBody;

pub struct CollisionSolver;

impl CollisionSolver {
    /// Integrates velocity and resolves collisions against the tile grid for a physics body.
    pub fn step(
        body: &mut PhysicsBody,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        // Apply gravity
        body.velocity.y = (body.velocity.y + body.gravity).min(body.max_fall_speed);

        // Separate axis resolution: Move X first, resolve X collisions, then move Y, resolve Y.
        Self::resolve_horizontal(body, world, registry);
        Self::resolve_vertical(body, world, registry);
    }

    fn resolve_horizontal(
        body: &mut PhysicsBody,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        body.position.0.x += body.velocity.x;
        body.against_wall_left = false;
        body.against_wall_right = false;

        let aabb = body.aabb();
        let min_tile = WorldPos(aabb.min).to_tile_pos();
        let max_tile = WorldPos(aabb.max).to_tile_pos();

        for ty in min_tile.y..=max_tile.y {
            for tx in min_tile.x..=max_tile.x {
                let pos = TilePos::new(tx, ty);
                if let Some(tile) = world.get_tile(pos) {
                    if !tile.is_solid() {
                        continue;
                    }
                    if let Some(props) = registry.get(terraria_core::prelude::TileId(tile.tile_id)) {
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
                    } else if body.velocity.x < 0.0 && aabb.min.x < tile_right && aabb.max.x > tile_right {
                        body.position.0.x = tile_right;
                        body.velocity.x = 0.0;
                        body.against_wall_left = true;
                    }
                }
            }
        }
    }

    fn resolve_vertical(
        body: &mut PhysicsBody,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        body.position.0.y += body.velocity.y;
        body.on_ground = false;
        body.against_ceiling = false;

        let aabb = body.aabb();
        let min_tile = WorldPos(aabb.min).to_tile_pos();
        let max_tile = WorldPos(aabb.max).to_tile_pos();

        for ty in min_tile.y..=max_tile.y {
            for tx in min_tile.x..=max_tile.x {
                let pos = TilePos::new(tx, ty);
                if let Some(tile) = world.get_tile(pos) {
                    if !tile.is_solid() {
                        continue;
                    }

                    let is_platform = registry
                        .get(terraria_core::prelude::TileId(tile.tile_id))
                        .map(|p| p.platform)
                        .unwrap_or(false);

                    let tile_top = ty as f32 * TILE_SIZE;
                    let tile_bottom = tile_top + TILE_SIZE;

                    if body.velocity.y >= 0.0 && aabb.max.y > tile_top && (aabb.max.y - body.velocity.y) <= tile_top + 4.0 {
                        body.position.0.y = tile_top - body.size.y;
                        body.velocity.y = 0.0;
                        body.on_ground = true;
                    } else if !is_platform && body.velocity.y < 0.0 && aabb.min.y < tile_bottom && aabb.max.y > tile_bottom {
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
    use terraria_world::prelude::{Tile, TileProperties};
    use terraria_core::prelude::TileId;

    #[test]
    fn test_vertical_collision_landing() {
        let world = WorldMap::new(10, 10);
        let mut registry = TileRegistry::new();
        registry.register(TileId(1), TileProperties { solid: true, ..Default::default() });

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
}
