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
    #[serde(default)]
    pub bounces_left: u8,
    #[serde(default)]
    pub target_cursor: Option<Vec2>,
    #[serde(default)]
    pub pass_through_tiles: bool,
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
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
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
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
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
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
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
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
        }
    }


    /// Spawns a Space Gun Laser (Projectile ID 20): Pierces up to 2 enemies (hits 3 total), linear travel.
    pub fn new_laser(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(12.0, 12.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(20),
            damage,
            knockback,
            owner_id,
            penetrations: 3,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
        }
    }

    /// Spawns a Water Bolt (Projectile ID 27): Bounces off walls up to 5 times, pierces up to 5 enemies.
    pub fn new_water_bolt(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(27),
            damage,
            knockback,
            owner_id,
            penetrations: 5,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 5,
            target_cursor: None,
            pass_through_tiles: false,
        }
    }

    /// Spawns a Vilethorn segment (Projectile ID 7): Pierces walls and hits repeatedly.
    pub fn new_vilethorn(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(18.0, 18.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(7),
            damage,
            knockback,
            owner_id,
            penetrations: 7,
            lifetime_ticks: 32,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: true,
        }
    }

    /// Spawns a Magic Missile (Projectile ID 16): Steerable projectile that tracks mouse cursor while held.
    pub fn new_magic_missile(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        target_cursor: Option<Vec2>,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(16),
            damage,
            knockback,
            owner_id,
            penetrations: 1,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor,
            pass_through_tiles: false,
        }
    }

    /// Spawns a Gem Staff Bolt (Emerald = 123, Ruby = 124, Diamond = 125).
    #[allow(clippy::too_many_arguments)]
    pub fn new_gem_bolt(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        proj_type: ProjectileId,
        penetrations: i32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(12.0, 12.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type,
            damage,
            knockback,
            owner_id,
            penetrations,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
        }
    }

    /// Spawns a Skeletron Cursed Skull (Projectile ID 270) fired by Skeletron.
    pub fn new_skeletron_skull(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(16.0, 16.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(270),
            damage,
            knockback: 4.0,
            owner_id,
            penetrations: 1,
            lifetime_ticks: 360,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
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

        // Steering for Magic Missile
        if let Some(target) = self.target_cursor {
            let to_target = target - self.body.position.0;
            if to_target.length_squared() > 1.0 {
                let current_speed = self.body.velocity.length().max(4.0);
                let desired_vel = to_target.normalize() * current_speed;
                self.body.velocity = self.body.velocity * 0.86 + desired_vel * 0.14;
            }
        }

        // Standard ballistic projectile logic
        self.body.velocity.y += self.body.gravity;

        if self.proj_type.0 == 1
            || self.proj_type.0 == 20
            || self.proj_type.0 == 27
            || self.proj_type.0 == 16
            || (121..=125).contains(&self.proj_type.0)
            || self.proj_type.0 == 270
        {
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

        if !self.pass_through_tiles {
            if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                if tile.is_solid() {
                    if self.bounces_left > 0 {
                        self.bounces_left -= 1;
                        let curr_tx = (self.body.position.x() / TILE_SIZE).floor() as i32;
                        let curr_ty = (self.body.position.y() / TILE_SIZE).floor() as i32;
                        if tx != curr_tx {
                            self.body.velocity.x = -self.body.velocity.x;
                        }
                        if ty != curr_ty {
                            self.body.velocity.y = -self.body.velocity.y;
                        }
                        self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        return;
                    } else {
                        self.active = false;
                        return;
                    }
                }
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

    #[test]
    fn test_water_bolt_bouncing_behavior() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1));
        world.set_tile(TilePos::new(10, 5), solid);

        let mut bolt = Projectile::new_water_bolt(
            EntityId(20),
            EntityId(1),
            WorldPos::new(8.0 * TILE_SIZE, 5.0 * TILE_SIZE),
            Vec2::new(4.5, 0.0),
            19,
            5.0,
        );
        assert_eq!(bolt.bounces_left, 5);

        for _ in 0..10 {
            bolt.step(&world, &registry);
            if bolt.bounces_left < 5 { break; }
        }
        assert!(bolt.active);
        assert_eq!(bolt.bounces_left, 4);
        assert!(bolt.body.velocity.x < 0.0, "Velocity.x must invert on bounce");
    }

    #[test]
    fn test_vilethorn_passes_through_solid_walls() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1));
        world.set_tile(TilePos::new(10, 5), solid);

        let mut thorn = Projectile::new_vilethorn(
            EntityId(21),
            EntityId(1),
            WorldPos::new(10.0 * TILE_SIZE, 5.0 * TILE_SIZE),
            Vec2::new(10.0, 0.0),
            10,
            1.0,
        );
        assert!(thorn.pass_through_tiles);

        thorn.step(&world, &registry);
        assert!(thorn.active, "Vilethorn must remain active inside solid tile");
    }

    #[test]
    fn test_magic_missile_steering() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();

        let mut missile = Projectile::new_magic_missile(
            EntityId(22),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(6.0, 0.0),
            35,
            5.0,
            Some(Vec2::new(100.0, 300.0)),
        );

        for _ in 0..10 {
            missile.step(&world, &registry);
        }

        assert!(missile.body.velocity.y > 0.5, "Missile must steer downwards towards target cursor");
    }
}
