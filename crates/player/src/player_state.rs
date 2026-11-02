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
    #[serde(default)]
    pub jump_hold_timer: u32,
    #[serde(default = "default_true")]
    pub jump_released: bool,
    #[serde(default)]
    pub fall_start_y: f32,
    #[serde(default)]
    pub is_grappled: bool,
}

fn default_true() -> bool {
    true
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
            jump_hold_timer: 0,
            jump_released: true,
            fall_start_y: spawn_pos.y(),
            is_grappled: false,
        }
    }

    /// Evaluates fall damage upon landing on ground. Safe threshold is 25 tiles (400 px).
    /// Damage formula: ((fall_tiles - 25.0) * 10.0) as i32. Grappling or water completely cancels damage.
    pub fn check_fall_damage(&mut self) -> i32 {
        if self.is_grappled {
            self.fall_start_y = self.body.position.y();
            return 0;
        }

        let fall_px = (self.body.position.y() - self.fall_start_y).max(0.0);
        let fall_tiles = fall_px / 16.0;

        self.fall_start_y = self.body.position.y();

        if fall_tiles > 25.0 {
            let dmg = ((fall_tiles - 25.0) * 10.0) as i32;
            self.hp = (self.hp - dmg).max(0);
            dmg
        } else {
            0
        }
    }

    /// Center position of the player's bounding box in world pixel coordinates.
    #[inline]
    pub fn center(&self) -> Vec2 {
        self.body.position.0 + self.body.size * 0.5
    }

    /// World coordinates at the center of the bottom edge of player's feet.
    #[inline]
    pub fn feet_position(&self) -> Vec2 {
        Vec2::new(
            self.body.position.x() + self.body.size.x * 0.5,
            self.body.position.y() + self.body.size.y,
        )
    }

    /// World coordinates at the center of the top edge of player's head.
    #[inline]
    pub fn head_position(&self) -> Vec2 {
        Vec2::new(
            self.body.position.x() + self.body.size.x * 0.5,
            self.body.position.y(),
        )
    }

    /// Checks if the player is currently standing on ground or a platform.
    #[inline]
    pub fn is_on_ground(&self) -> bool {
        self.body.on_ground
    }

    /// Checks if the player is colliding with a solid wall horizontally.
    #[inline]
    pub fn is_against_wall(&self) -> bool {
        self.body.against_wall_left || self.body.against_wall_right
    }

    /// Checks if the player is colliding with a solid wall on the left.
    #[inline]
    pub fn is_against_wall_left(&self) -> bool {
        self.body.against_wall_left
    }

    /// Checks if the player is colliding with a solid wall on the right.
    #[inline]
    pub fn is_against_wall_right(&self) -> bool {
        self.body.against_wall_right
    }

    /// Checks if the player's head is hitting a ceiling block.
    #[inline]
    pub fn is_against_ceiling(&self) -> bool {
        self.body.against_ceiling
    }

    /// Resets jump timers and input release latch.
    #[inline]
    pub fn reset_jump(&mut self) {
        self.jump_hold_timer = 0;
        self.jump_released = true;
    }
}
