//! Player state representation and stats.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{Direction, WorldPos};
use terraria_items::prelude::Inventory;
use terraria_physics::prelude::PhysicsBody;

pub const PLAYER_WIDTH: f32 = 20.0;
pub const PLAYER_HEIGHT: f32 = 42.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub direction: Direction,
    pub inventory: Inventory,
    #[serde(skip)]
    pub body: PhysicsBody,
    pub item_animation_ticks: u32,
    pub immune_time_ticks: u32,
}

impl PlayerState {
    pub fn new(name: impl Into<String>, spawn_pos: WorldPos) -> Self {
        Self {
            name: name.into(),
            hp: 100,
            max_hp: 100,
            mana: 20,
            max_mana: 20,
            direction: Direction::Right,
            inventory: Inventory::new(),
            body: PhysicsBody::new(spawn_pos, Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT)),
            item_animation_ticks: 0,
            immune_time_ticks: 0,
        }
    }
}
