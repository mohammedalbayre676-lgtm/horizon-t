//! NPC and monster entity representations.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{Direction, EntityId, NpcId, WorldPos};
use terraria_physics::prelude::PhysicsBody;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Npc {
    pub id: EntityId,
    pub npc_type: NpcId,
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub defense: i32,
    pub damage: i32,
    pub direction: Direction,
    #[serde(skip)]
    pub body: PhysicsBody,
    pub ai_state: [f32; 4],
    pub friendly: bool,
    pub boss: bool,
    pub active: bool,
}

impl Npc {
    pub fn new(id: EntityId, npc_type: NpcId, pos: WorldPos, size: Vec2) -> Self {
        Self {
            id,
            npc_type,
            name: "NPC".to_string(),
            hp: 20,
            max_hp: 20,
            defense: 0,
            damage: 10,
            direction: Direction::Left,
            body: PhysicsBody::new(pos, size),
            ai_state: [0.0; 4],
            friendly: false,
            boss: false,
            active: true,
        }
    }
}
