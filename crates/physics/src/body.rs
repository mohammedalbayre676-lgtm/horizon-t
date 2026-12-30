//! Rigid kinematic body state for moving entities in the world.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{WorldPos, AABB};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhysicsBody {
    pub position: WorldPos,
    pub velocity: Vec2,
    pub size: Vec2,
    pub gravity: f32,
    pub max_fall_speed: f32,
    pub on_ground: bool,
    pub against_wall_left: bool,
    pub against_wall_right: bool,
    pub against_ceiling: bool,
    #[serde(default)]
    pub ignore_platforms: bool,
    #[serde(default)]
    pub inverted_gravity: bool,
    /// `true` when the most recent physics step landed on a `Main.tileBouncy` surface
    /// (such as Pink Slime Block `Tile 371` or Silly Balloons `446..=448`), negating fall damage.
    #[serde(default)]
    pub landed_on_bouncy: bool,
}

impl Default for PhysicsBody {
    fn default() -> Self {
        Self {
            position: WorldPos::ZERO,
            velocity: Vec2::ZERO,
            size: Vec2::new(16.0, 16.0),
            gravity: 0.4,
            max_fall_speed: 10.0,
            on_ground: false,
            against_wall_left: false,
            against_wall_right: false,
            against_ceiling: false,
            ignore_platforms: false,
            inverted_gravity: false,
            landed_on_bouncy: false,
        }
    }
}

impl PhysicsBody {
    pub fn new(position: WorldPos, size: Vec2) -> Self {
        Self {
            position,
            velocity: Vec2::ZERO,
            size,
            gravity: 0.4,
            max_fall_speed: 10.0,
            on_ground: false,
            against_wall_left: false,
            against_wall_right: false,
            against_ceiling: false,
            ignore_platforms: false,
            inverted_gravity: false,
            landed_on_bouncy: false,
        }
    }

    #[inline]
    pub fn is_inverted_gravity(&self) -> bool {
        self.inverted_gravity || self.gravity < 0.0
    }

    #[inline]
    pub fn aabb(&self) -> AABB {
        AABB::from_pos_size(self.position.0, self.size)
    }

    #[inline]
    pub fn center(&self) -> Vec2 {
        self.position.0 + self.size * 0.5
    }

    #[inline]
    pub fn predicted_aabb(&self, dt_velocity: Vec2) -> AABB {
        AABB::from_pos_size(self.position.0 + dt_velocity, self.size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_physics_body_aabb() {
        let body = PhysicsBody::new(WorldPos::new(100.0, 200.0), Vec2::new(20.0, 42.0));
        let aabb = body.aabb();
        assert_eq!(aabb.min, Vec2::new(100.0, 200.0));
        assert_eq!(aabb.max, Vec2::new(120.0, 242.0));
    }

    #[test]
    fn test_physics_body_predicted_aabb() {
        let body = PhysicsBody::new(WorldPos::new(50.0, 50.0), Vec2::new(16.0, 16.0));
        let pred = body.predicted_aabb(Vec2::new(5.0, -10.0));
        assert_eq!(pred.min, Vec2::new(55.0, 40.0));
        assert_eq!(pred.max, Vec2::new(71.0, 56.0));
    }

    #[test]
    fn test_physics_body_inverted_gravity_defaults_and_helper() {
        let mut body = PhysicsBody::new(WorldPos::ZERO, Vec2::new(20.0, 42.0));
        assert!(!body.inverted_gravity);
        assert!(!PhysicsBody::default().inverted_gravity);
        assert!(!body.is_inverted_gravity());

        // Grappled with inverted gravity sets gravity = 0.0 while keeping inverted_gravity = true.
        body.inverted_gravity = true;
        body.gravity = 0.0;
        assert!(body.is_inverted_gravity());

        // Legacy callers that only negate gravity remain supported.
        body.inverted_gravity = false;
        body.gravity = -0.4;
        assert!(body.is_inverted_gravity());
    }
}
