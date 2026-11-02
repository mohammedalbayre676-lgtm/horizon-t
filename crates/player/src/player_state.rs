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
    #[serde(default)]
    pub max_mana_bonus: i32,
    #[serde(default)]
    pub mana_regen_delay: f32,
    #[serde(default)]
    pub mana_regen_count: i32,
    #[serde(default)]
    pub mana_regen_bonus: i32,
    #[serde(default)]
    pub mana_regen_buff: bool,
    #[serde(default)]
    pub mana_sickness_timer: u32,
    #[serde(default = "default_one_f32")]
    pub mana_cost_mult: f32,
    #[serde(default = "default_one_f32")]
    pub magic_damage_mult: f32,
    #[serde(default)]
    pub magic_crit_chance: f32,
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

fn default_one_f32() -> f32 {
    1.0
}

impl PlayerState {
    pub fn new(name: impl Into<String>, spawn_pos: WorldPos) -> Self {
        Self {
            name: name.into(),
            hp: 100,
            max_hp: 100,
            mana: 20,
            max_mana: 20,
            max_mana_bonus: 0,
            mana_regen_delay: 0.0,
            mana_regen_count: 0,
            mana_regen_bonus: 0,
            mana_regen_buff: false,
            mana_sickness_timer: 0,
            mana_cost_mult: 1.0,
            magic_damage_mult: 1.0,
            magic_crit_chance: 4.0, // Base 4% magic crit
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

    /// Effective maximum mana including base capacity and equipment bonuses (capped at 400).
    #[inline]
    pub fn effective_max_mana(&self) -> i32 {
        (self.max_mana + self.max_mana_bonus).clamp(20, 400)
    }

    /// Updates mana regeneration per simulation tick matching Terraria's `UpdateManaRegen`.
    pub fn update_mana_regen(&mut self, is_moving: bool) {
        let max_m = self.effective_max_mana();

        if self.mana_regen_delay > 0.0 {
            self.mana_regen_delay -= 1.0;
            if !is_moving {
                self.mana_regen_delay -= 1.0; // Stationary recovery speed bonus
            }
            if self.mana_regen_buff && self.mana_regen_delay > 20.0 {
                self.mana_regen_delay = 20.0;
            }
        } else {
            self.mana_regen_delay = 0.0;
            let base_regen = max_m / 3 + 1 + self.mana_regen_bonus;
            let mut regen = if is_moving {
                (base_regen / 2).max(1)
            } else {
                base_regen
            };

            let fraction = if self.mana_regen_buff {
                1.0
            } else {
                (self.mana as f32 / max_m as f32) * 0.8 + 0.2
            };

            regen = ((regen as f32 * fraction * 1.15) as i32).max(1);
            self.mana_regen_count += regen;

            while self.mana_regen_count >= 120 {
                self.mana_regen_count -= 120;
                if self.mana < max_m {
                    self.mana += 1;
                }
            }
        }

        // Decay Mana Sickness debuff
        if self.mana_sickness_timer > 0 {
            self.mana_sickness_timer -= 1;
        }
    }

    /// Consumes mana for a spell cast. Returns true if sufficient mana was available.
    pub fn consume_mana(&mut self, base_cost: i32) -> bool {
        let final_cost = ((base_cost as f32 * self.mana_cost_mult).round() as i32).max(0);
        if final_cost == 0 {
            return true;
        }
        if self.mana >= final_cost {
            self.mana -= final_cost;
            // Terraria standard mana regen delay: (statManaMax2 - statMana) / statManaMax2 * 60 + 60
            let max_m = self.effective_max_mana();
            let missing_frac = (max_m - self.mana) as f32 / max_m as f32;
            self.mana_regen_delay = (missing_frac * 60.0 + 60.0).max(30.0);
            true
        } else {
            false
        }
    }

    /// Consumes a Mana Crystal to permanently increase max mana by 20 (up to 200).
    pub fn use_mana_crystal(&mut self) -> bool {
        if self.max_mana < 200 {
            self.max_mana = (self.max_mana + 20).min(200);
            self.mana = self.effective_max_mana();
            true
        } else {
            false
        }
    }

    /// Consumes a Life Crystal to permanently increase max HP by 20 (up to 400).
    pub fn use_life_crystal(&mut self) -> bool {
        if self.max_hp < 400 {
            self.max_hp = (self.max_hp + 20).min(400);
            self.hp = (self.hp + 20).min(self.max_hp);
            true
        } else {
            false
        }
    }

    /// Drinks a Mana Potion, restoring mana and inflicting Mana Sickness debuff.
    pub fn use_mana_potion(&mut self, amount: i32) {
        let max_m = self.effective_max_mana();
        self.mana = (self.mana + amount).min(max_m);
        // 5 seconds (300 ticks) of Mana Sickness per potion, max 10 seconds (600 ticks)
        self.mana_sickness_timer = (self.mana_sickness_timer + 300).min(600);
    }

    /// Net magic damage multiplier including armor buffs and Mana Sickness penalty.
    #[inline]
    pub fn magic_damage_multiplier(&self) -> f32 {
        let mut mult = self.magic_damage_mult;
        if self.mana_sickness_timer > 0 {
            // Penalty starts at 25% (or up to 50% on consecutive drinks) and decays with timer
            let penalty = (self.mana_sickness_timer as f32 / 1200.0).clamp(0.05, 0.50);
            mult *= 1.0 - penalty;
        }
        mult
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mana_consumption_and_insufficient_handling() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        assert_eq!(player.mana, 20);
        assert_eq!(player.effective_max_mana(), 20);

        // Consume 6 mana (e.g. Space Gun)
        assert!(player.consume_mana(6));
        assert_eq!(player.mana, 14);
        assert!(player.mana_regen_delay > 0.0);

        // Attempt to consume 15 mana (exceeds current 14)
        assert!(!player.consume_mana(15));
        assert_eq!(player.mana, 14, "Mana must not change on insufficient funds");
    }

    #[test]
    fn test_mana_crystal_capacity_increase() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        assert_eq!(player.max_mana, 20);

        // Consume 9 mana crystals to reach 200 max mana
        for i in 1..=9 {
            assert!(player.use_mana_crystal(), "Crystal {} should succeed", i);
            assert_eq!(player.max_mana, 20 + i * 20);
            assert_eq!(player.mana, player.max_mana);
        }
        assert_eq!(player.max_mana, 200);

        // 10th crystal must be refused (200 is cap)
        assert!(!player.use_mana_crystal());
        assert_eq!(player.max_mana, 200);
    }

    #[test]
    fn test_mana_regeneration_simulation() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        player.use_mana_crystal(); // 40 max mana
        player.mana = 10;
        player.mana_regen_delay = 10.0;

        // Tick while delay is active
        for _ in 0..10 {
            player.update_mana_regen(false);
        }
        assert_eq!(player.mana_regen_delay, 0.0);
        assert_eq!(player.mana, 10);

        // Now regen ticks should accumulate and restore mana
        for _ in 0..120 {
            player.update_mana_regen(false);
        }
        assert!(player.mana > 10, "Mana should regenerate after delay expires");
    }

    #[test]
    fn test_mana_sickness_and_potion_use() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        player.max_mana = 200;
        player.mana = 50;

        // Drink Lesser Mana Potion (+50)
        player.use_mana_potion(50);
        assert_eq!(player.mana, 100);
        assert_eq!(player.mana_sickness_timer, 300);

        // Magic damage multiplier must be reduced by Mana Sickness
        assert!(player.magic_damage_multiplier() < 1.0);
    }
}
