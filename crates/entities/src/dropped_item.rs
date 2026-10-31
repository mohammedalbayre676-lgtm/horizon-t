//! Loose dropped item in the world.

use glam::Vec2;
use terraria_core::prelude::{EntityId, WorldPos};
use terraria_items::prelude::Item;
use terraria_physics::prelude::PhysicsBody;

pub struct DroppedItem {
    pub id: EntityId,
    pub item: Item,
    pub body: PhysicsBody,
    pub pickup_delay_ticks: u32,
    pub active: bool,
}

impl DroppedItem {
    pub fn new(id: EntityId, item: Item, pos: WorldPos) -> Self {
        Self {
            id,
            item,
            body: PhysicsBody::new(pos, Vec2::new(16.0, 16.0)),
            pickup_delay_ticks: 30,
            active: true,
        }
    }
}
