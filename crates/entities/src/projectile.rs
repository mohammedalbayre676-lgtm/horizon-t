//! Projectile entity representation, ballistic kinematics, and collisions.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{EntityId, ProjectileId, TilePos, WorldPos, TILE_SIZE};
use terraria_physics::prelude::PhysicsBody;
use terraria_world::prelude::{TileRegistry, WorldMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HookState {
    #[default]
    None,
    Flying,
    Latched {
        tx: i32,
        ty: i32,
    },
    Retracting,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projectile {
    pub id: EntityId,
    pub proj_type: ProjectileId,
    pub damage: i32,
    pub knockback: f32,
    pub owner_id: EntityId,
    pub penetrations: i32,
    pub lifetime_ticks: u32,
    pub rotation: f32,
    #[serde(skip)]
    pub body: PhysicsBody,
    pub active: bool,
    #[serde(default)]
    pub hook_state: HookState,
    #[serde(default)]
    pub max_range: f32,
    #[serde(default)]
    pub pull_speed: f32,
    #[serde(default)]
    pub origin_pos: WorldPos,
}

impl Projectile {
    pub fn new(
        id: EntityId,
        proj_type: ProjectileId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(10.0, 10.0));
        body.velocity = velocity;
        body.gravity = 0.12;
        Self {
            id,
            proj_type,
            damage,
            knockback: 2.0,
            owner_id: EntityId(0),
            penetrations: 1,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
        }
    }

    /// Spawns a Wooden Arrow (Projectile ID 1): Ballistic trajectory, embeds in solid tiles.
    pub fn new_arrow(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(10.0, 10.0));
        body.velocity = velocity;
        body.gravity = 0.12; // Standard Terraria arrow gravity
        let rotation = velocity.y.atan2(velocity.x);
        Self {
            id,
            proj_type: ProjectileId(1),
            damage,
            knockback,
            owner_id,
            penetrations: 1,
            lifetime_ticks: 400,
            rotation,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
        }
    }

    /// Spawns a Shuriken (Projectile ID 3): Pierces up to 4 enemies, spins continuously.
    pub fn new_shuriken(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.15; // Shuriken drops slightly faster
        Self {
            id,
            proj_type: ProjectileId(3),
            damage,
            knockback,
            owner_id,
            penetrations: 4, // Pierces 4 enemies
            lifetime_ticks: 360,
            rotation: 0.0,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
        }
    }

    /// Spawns a Grappling Hook projectile (Projectile ID 13, 230, 235, 236):
    /// Travels without gravity, attaches to solid tiles, retracts when exceeding range or released.
    pub fn new_grappling_hook(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        dir: Vec2,
        proj_type: ProjectileId,
    ) -> Self {
        let (speed, pull_speed, max_range) = match proj_type.0 {
            230 => (10.0, 10.5, 300.0), // Amethyst Hook
            235 => (12.0, 12.5, 460.0), // Diamond Hook
            236 => (14.0, 13.0, 440.0), // Dual Hook
            _ => (11.5, 11.0, 300.0),   // Standard Hook (ProjectileId::HOOK = 13)
        };
        let norm_dir = if dir.length_squared() > 0.0001 {
            dir.normalize()
        } else {
            Vec2::new(1.0, 0.0)
        };
        let mut body = PhysicsBody::new(pos, Vec2::new(10.0, 10.0));
        body.velocity = norm_dir * speed;
        body.gravity = 0.0; // Hooks travel linearly without ballistic arc

        Self {
            id,
            proj_type,
            damage: 0,
            knockback: 0.0,
            owner_id,
            penetrations: 999,
            lifetime_ticks: 1200,
            rotation: norm_dir.y.atan2(norm_dir.x),
            body,
            active: true,
            hook_state: HookState::Flying,
            max_range,
            pull_speed,
            origin_pos: pos,
        }
    }

    /// Steps projectile movement, updates rotation, and tests solid tile collisions.
    pub fn step(&mut self, world: &WorldMap, registry: &TileRegistry) {
        self.step_with_owner(world, registry, None);
    }

    /// Steps projectile movement with owner position awareness for grappling hooks.
    pub fn step_with_owner(
        &mut self,
        world: &WorldMap,
        _registry: &TileRegistry,
        owner_pos: Option<WorldPos>,
    ) {
        if !self.active {
            return;
        }

        if self.lifetime_ticks > 0 {
            self.lifetime_ticks -= 1;
        } else {
            self.active = false;
            return;
        }

        // Special handling for grappling hooks
        if self.hook_state != HookState::None {
            if let Some(o_pos) = owner_pos {
                self.origin_pos = o_pos;
            }
            match self.hook_state {
                HookState::Flying => {
                    let next_x = self.body.position.x() + self.body.velocity.x;
                    let next_y = self.body.position.y() + self.body.velocity.y;

                    let center_x = next_x + self.body.size.x * 0.5;
                    let center_y = next_y + self.body.size.y * 0.5;
                    let tx = (center_x / TILE_SIZE).floor() as i32;
                    let ty = (center_y / TILE_SIZE).floor() as i32;

                    if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                        if tile.is_solid() {
                            // Hook latched onto solid tile!
                            self.hook_state = HookState::Latched { tx, ty };
                            self.body.velocity = Vec2::ZERO;
                            self.body.position = WorldPos::new(
                                tx as f32 * TILE_SIZE + 3.0,
                                ty as f32 * TILE_SIZE + 3.0,
                            );
                            return;
                        }
                    }

                    // Check distance from launch origin
                    let dist = (Vec2::new(next_x, next_y) - self.origin_pos.0).length();
                    if dist >= self.max_range {
                        self.hook_state = HookState::Retracting;
                    } else {
                        self.body.position = WorldPos::new(next_x, next_y);
                    }
                }
                HookState::Retracting => {
                    let target_pos = owner_pos.unwrap_or(self.origin_pos);
                    let to_owner = target_pos.0 - self.body.position.0;
                    let dist = to_owner.length();
                    if dist < 16.0 {
                        // Reached owner, despawn
                        self.active = false;
                    } else {
                        let retract_vel = to_owner.normalize() * 13.5;
                        self.body.position = WorldPos::new(
                            self.body.position.x() + retract_vel.x,
                            self.body.position.y() + retract_vel.y,
                        );
                    }
                }
                HookState::Latched { tx, ty } => {
                    // Check if latched tile was broken / mined away
                    if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                        if !tile.is_solid() {
                            self.hook_state = HookState::Retracting;
                        }
                    } else {
                        self.hook_state = HookState::Retracting;
                    }
                }
                HookState::None => {}
            }
            return;
        }

        // Standard ballistic projectile logic
        self.body.velocity.y += self.body.gravity;

        if self.proj_type.0 == 1 {
            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
        } else if self.proj_type.0 == 3 {
            self.rotation += 0.35;
        }

        let next_x = self.body.position.x() + self.body.velocity.x;
        let next_y = self.body.position.y() + self.body.velocity.y;

        let center_x = next_x + self.body.size.x * 0.5;
        let center_y = next_y + self.body.size.y * 0.5;
        let tx = (center_x / TILE_SIZE).floor() as i32;
        let ty = (center_y / TILE_SIZE).floor() as i32;

        if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
            if tile.is_solid() {
                self.active = false;
                return;
            }
        }

        self.body.position = WorldPos::new(next_x, next_y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::TileId;
    use terraria_world::tile::Tile;

    #[test]
    fn test_arrow_ballistic_flight_and_tile_impact() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        // Solid block at tile (10, 5)
        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1)); // Stone
        world.set_tile(TilePos::new(10, 5), solid);

        let start_pos = WorldPos::new(5.0 * TILE_SIZE, 5.0 * TILE_SIZE);
        let mut arrow = Projectile::new_arrow(
            EntityId(1),
            EntityId(0),
            start_pos,
            Vec2::new(16.0, 0.0), // Fast horizontal shot
            12,
            3.0,
        );

        assert!(arrow.active);
        assert_eq!(arrow.penetrations, 1);

        // Fly towards tile 10
        for _ in 0..10 {
            arrow.step(&world, &registry);
            if !arrow.active {
                break;
            }
        }

        // Arrow must hit the stone block and despawn
        assert!(!arrow.active, "Arrow must despawn upon solid tile impact");
    }

    #[test]
    fn test_shuriken_pierce_and_spin() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut shuriken = Projectile::new_shuriken(
            EntityId(2),
            EntityId(0),
            WorldPos::new(100.0, 100.0),
            Vec2::new(5.0, -2.0),
            10,
            2.0,
        );

        assert_eq!(shuriken.penetrations, 4);
        let initial_rot = shuriken.rotation;
        shuriken.step(&world, &registry);
        assert!(
            shuriken.rotation > initial_rot,
            "Shuriken must spin while flying"
        );
    }

    #[test]
    fn test_grappling_hook_latch_and_retract() {
        let world = WorldMap::new(30, 30);
        let registry = TileRegistry::new();

        // Place a solid wall at tile (12, 5)
        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1)); // Stone
        world.set_tile(TilePos::new(12, 5), solid);

        let start_pos = WorldPos::new(2.0 * TILE_SIZE, 5.0 * TILE_SIZE);
        let mut hook = Projectile::new_grappling_hook(
            EntityId(10),
            EntityId(1),
            start_pos,
            Vec2::new(1.0, 0.0),
            ProjectileId::HOOK,
        );

        assert_eq!(hook.hook_state, HookState::Flying);
        assert_eq!(hook.body.gravity, 0.0);

        // Fly towards tile (12, 5)
        for _ in 0..20 {
            hook.step_with_owner(&world, &registry, Some(start_pos));
            if matches!(hook.hook_state, HookState::Latched { .. }) {
                break;
            }
        }

        // Must latch onto tile (12, 5)
        assert_eq!(
            hook.hook_state,
            HookState::Latched { tx: 12, ty: 5 },
            "Grappling hook must latch onto solid block"
        );

        // If the tile is destroyed, hook must retract
        world.set_tile(TilePos::new(12, 5), Tile::EMPTY);
        hook.step_with_owner(&world, &registry, Some(start_pos));
        assert_eq!(hook.hook_state, HookState::Retracting);

        // Retract back to owner position until despawned
        for _ in 0..30 {
            hook.step_with_owner(&world, &registry, Some(start_pos));
            if !hook.active {
                break;
            }
        }
        assert!(!hook.active, "Hook must despawn once retracted to owner");
    }

    #[test]
    fn test_grappling_hook_max_range_retraction() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let start_pos = WorldPos::new(100.0, 100.0);

        let mut hook = Projectile::new_grappling_hook(
            EntityId(11),
            EntityId(1),
            start_pos,
            Vec2::new(1.0, 0.0),
            ProjectileId::HOOK,
        );

        assert_eq!(hook.max_range, 300.0);

        // Step hook until exceeding range
        for _ in 0..40 {
            hook.step_with_owner(&world, &registry, Some(start_pos));
            if hook.hook_state == HookState::Retracting {
                break;
            }
        }

        assert_eq!(
            hook.hook_state,
            HookState::Retracting,
            "Hook must retract when exceeding max_range in open air"
        );
    }
}
