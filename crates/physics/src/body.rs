//! Rigid kinematic body state for moving entities in the world.

use glam::Vec2;
use terraria_core::prelude::{WorldPos, AABB};

#[derive(Debug, Clone, Copy, PartialEq)]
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
        }
    }

    #[inline]
    pub fn aabb(&self) -> AABB {
        AABB::from_pos_size(self.position.0, self.size)
    }

    #[inline]
    pub fn predicted_aabb(&self, dt_velocity: Vec2) -> AABB {
        AABB::from_pos_size(self.position.0 + dt_velocity, self.size)
    }
}
