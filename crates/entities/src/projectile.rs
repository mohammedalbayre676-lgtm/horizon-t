//! Projectile entity representation.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{EntityId, ProjectileId, WorldPos};
use terraria_physics::prelude::PhysicsBody;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projectile {
    pub id: EntityId,
    pub proj_type: ProjectileId,
    pub damage: i32,
    pub knockback: f32,
    pub owner_id: EntityId,
    pub penetrations: i32,
    pub lifetime_ticks: u32,
    #[serde(skip)]
    pub body: PhysicsBody,
    pub active: bool,
}

impl Projectile {
    pub fn new(id: EntityId, proj_type: ProjectileId, pos: WorldPos, velocity: Vec2, damage: i32) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(10.0, 10.0));
        body.velocity = velocity;
        Self {
            id,
            proj_type,
            damage,
            knockback: 2.0,
            owner_id: EntityId(0),
            penetrations: 1,
            lifetime_ticks: 600,
            body,
            active: true,
        }
    }
}
