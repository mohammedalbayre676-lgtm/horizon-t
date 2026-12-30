//! Post-defense accessory effects, shared by contact and environmental damage.

use crate::player_state::PlayerState;
use terraria_combat::prelude::{CombatSolver, GameDifficulty};
use terraria_core::prelude::ItemId;

#[derive(Debug, Clone, Copy)]
pub struct IncomingHit {
    pub damage: i32,
    pub dodged: bool,
}

impl PlayerState {
    pub fn tick_hit_timers(&mut self) {
        self.immune_time_ticks = self.immune_time_ticks.saturating_sub(1);
        self.panic_ticks = self.panic_ticks.saturating_sub(1);
        self.cerebral_mindtrick_ticks = self.cerebral_mindtrick_ticks.saturating_sub(1);
    }

    pub fn receive_armored_hit(&mut self, raw_damage: i32, mode: u8, roll: u64) -> IncomingHit {
        if raw_damage <= 0 {
            return IncomingHit {
                damage: 0,
                dodged: false,
            };
        }
        let damage = CombatSolver::calculate_damage(
            raw_damage,
            self.effective_defense_with_difficulty(mode),
            GameDifficulty::from_world_mode(mode),
            false,
        );
        self.receive_hit_with_difficulty(damage, mode, roll)
    }

    pub fn receive_hit(&mut self, damage_after_defense: i32, roll: u64) -> IncomingHit {
        self.receive_hit_with_difficulty(
            damage_after_defense,
            u8::from(self.inventory.demon_heart_used),
            roll,
        )
    }

    pub fn receive_hit_with_difficulty(
        &mut self,
        damage_after_defense: i32,
        mode: u8,
        roll: u64,
    ) -> IncomingHit {
        if self.immune_time_ticks > 0 || damage_after_defense <= 0 || self.hp <= 0 {
            return IncomingHit {
                damage: 0,
                dodged: false,
            };
        }
        if self
            .inventory
            .has_accessory_with_difficulty(ItemId::BRAIN_OF_CONFUSION, mode)
            && self.cerebral_mindtrick_ticks == 0
            && roll.is_multiple_of(6)
        {
            self.cerebral_mindtrick_ticks = 240;
            self.immune_time_ticks = 80;
            return IncomingHit {
                damage: 0,
                dodged: true,
            };
        }
        let damage_reduction = self.buff_stat_modifiers().damage_reduction
            + self
                .equipment_stat_modifiers_with_difficulty(mode)
                .damage_reduction;
        let damage = if damage_reduction > 0.0 {
            (damage_after_defense as f32 * (1.0 - damage_reduction.clamp(0.0, 0.90)))
                .round()
                .max(1.0) as i32
        } else {
            damage_after_defense
        };
        self.hp = (self.hp - damage).max(0);
        if self.is_sleeping {
            self.wake_from_bed();
        }
        self.health_regen_time = 0;
        self.health_regen_count = 0;
        self.immune_time_ticks = 40;
        if self
            .inventory
            .has_accessory_with_difficulty(ItemId::PANIC_NECKLACE, mode)
        {
            self.panic_ticks = 300;
        }
        IncomingHit {
            damage,
            dodged: false,
        }
    }

    pub fn cerebral_crit_bonus(&self) -> f32 {
        if self.cerebral_mindtrick_ticks > 0 {
            10.0
        } else {
            0.0
        }
    }

    pub fn summon_damage_multiplier(&self) -> f32 {
        if self.cerebral_mindtrick_ticks > 0 {
            1.1
        } else {
            1.0
        }
    }

    /// A reproducible percentage roll independent of the simulation tick's divisibility.
    pub fn roll_critical_hit(&self, roll: u64, magic: bool) -> bool {
        let buff_crit = self.buff_stat_modifiers().crit_bonus;
        let chance = if magic {
            self.magic_crit_chance + buff_crit
        } else {
            4.0 + self.cerebral_crit_bonus()
                + self.equipment_stat_modifiers().all_crit_bonus
                + buff_crit
        };
        (roll % 10000) < (chance.clamp(0.0, 100.0) * 100.0) as u64
    }
}

/// Range and duration depend on the damage of the triggering enemy hit. Each NPC
/// receives its own chance roll; bosses and confusion-immune enemies are filtered by the caller.
pub fn confusion_effect(damage: i32, roll: u64) -> Option<(f32, u32)> {
    let damage = damage.max(0);
    if roll % 250 >= (150 + damage).min(250) as u64 {
        return None;
    }
    let half = (damage / 2) as f32;
    let min = match damage {
        0..=600 => half + 200.0,
        601..=1333 => 0.75 * half + 275.0,
        1334..=2200 => 0.375 * half + 487.5,
        _ => 0.09375 * half + 796.875,
    };
    let max = match damage {
        0..=100 => 2.0 * damage as f32 + 300.0,
        101..=233 => 1.5 * damage as f32 + 350.0,
        234..=500 => 0.75 * damage as f32 + 525.0,
        _ => 0.1875 * damage as f32 + 806.25,
    };
    let radius = min + ((roll >> 16) % 10001) as f32 / 10000.0 * (max - min).max(0.0);
    let low = 90 + damage / 3;
    let high = 300 + damage / 2;
    let ticks = low + ((roll >> 32) % (high - low + 1) as u64) as i32;
    Some((radius, ticks as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::WorldPos;
    use terraria_items::prelude::Item;

    #[test]
    fn landing_respects_armor_difficulty_scarf_dodge_and_horseshoe() {
        for (mode, expected) in [(0, 33), (1, 30), (2, 26)] {
            let mut player = PlayerState::new("Test", WorldPos::new(0.0, 0.0));
            player.inventory.armor = [
                Item::new(ItemId::SHADOW_HELMET, 1),
                Item::new(ItemId::SHADOW_SCALEMAIL, 1),
                Item::new(ItemId::SHADOW_GREAVES, 1),
            ];
            player.inventory.accessories[0] = Item::new(ItemId::WORM_SCARF, 1);
            player.body.position.0.y = 480.0;
            assert_eq!(player.check_fall_damage_with_context(mode, 1), expected);
            assert_eq!(player.hp, 100 - expected);
            assert_eq!(player.immune_time_ticks, 40);
        }
        let mut player = PlayerState::new("Test", WorldPos::ZERO);
        player.inventory.accessories[0] = Item::new(ItemId::BRAIN_OF_CONFUSION, 1);
        player.health_regen_time = 600;
        player.body.position.0.y = 480.0;
        assert_eq!(player.check_fall_damage_with_context(0, 6), 0);
        assert_eq!(player.hp, 100);
        assert_eq!(player.health_regen_time, 600);
        assert_eq!(player.cerebral_mindtrick_ticks, 240);
        player.inventory.accessories[0] = Item::new(ItemId(158), 1);
        player.immune_time_ticks = 0;
        player.fall_start_y = 0.0;
        assert_eq!(player.check_fall_damage_with_context(0, 1), 0);
        assert_eq!(player.immune_time_ticks, 0);
        assert_eq!(player.fall_start_y, 480.0);
    }

    #[test]
    fn scarf_reduces_post_defense_damage_and_dodge_has_a_cooldown() {
        let mut player = PlayerState::new("Test", WorldPos::new(0.0, 0.0));
        player.inventory.accessories[0] = Item::new(ItemId::WORM_SCARF, 1);
        assert_eq!(player.receive_hit(100, 1).damage, 83);
        assert_eq!(player.hp, 17);
        player.hp = 100;
        player.immune_time_ticks = 0;
        player.inventory.accessories[1] = Item::new(ItemId::BRAIN_OF_CONFUSION, 1);
        assert!(player.receive_hit(100, 6).dodged);
        assert_eq!(player.hp, 100);
        assert!(player.roll_critical_hit(1000, false));
        player.immune_time_ticks = 0;
        assert!(!player.receive_hit(100, 6).dodged);
        assert_eq!(player.hp, 17);
        assert!(confusion_effect(100, 249).is_some());
        let (radius, ticks) = confusion_effect(32, 0).unwrap();
        assert!((216.0..=364.0).contains(&radius));
        assert!((100..=316).contains(&ticks));
    }
}
