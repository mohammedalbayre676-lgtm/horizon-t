//! One non-stacking food buff; later food replaces the previous tier and duration.

use crate::{buffs::Debuff, player_state::PlayerState};
use serde::{Deserialize, Serialize};
use terraria_core::prelude::ItemId;
use terraria_items::prelude::EquipmentStatModifiers;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FoodBuff {
    pub tier: u8,
    pub ticks: u32,
}

impl FoodBuff {
    pub fn icon_id(self) -> u16 {
        match self.tier {
            1 => 26,
            2 => 206,
            _ => 207,
        }
    }
    pub fn name(self) -> &'static str {
        match self.tier {
            1 => "Well Fed",
            2 => "Plenty Satisfied",
            _ => "Exquisitely Stuffed",
        }
    }
}

impl PlayerState {
    pub fn food_tier(&self) -> u8 {
        self.food
            .filter(|f| f.ticks > 0)
            .map_or(0, |f| f.tier.clamp(1, 3))
    }

    pub fn use_food(&mut self, id: ItemId) -> bool {
        if id != ItemId::BURGER
            || self.hp <= 0
            || self.has_debuff(Debuff::Cursed)
            || !self.inventory.consume_item(id, 1)
        {
            return false;
        }
        self.food = Some(FoodBuff {
            tier: 3,
            ticks: 8 * 60 * 60,
        });
        true
    }

    pub fn equipment_stat_modifiers(&self) -> EquipmentStatModifiers {
        let mut mods = self.inventory.get_equipment_stat_modifiers();
        let strength = match self.food_tier() {
            1 => 0.05,
            2 => 0.075,
            3 => 0.10,
            _ => 0.0,
        };
        mods.all_damage_mult += strength;
        mods.all_crit_bonus += strength * 40.0;
        mods.melee_speed_mult += strength;
        mods.movement_speed_mult += strength * 4.0;
        mods
    }

    pub fn mining_use_time(&self, ticks: u32) -> u32 {
        let reduction = f32::from(self.food_tier()) * 0.05;
        let buff_mult = self.buff_stat_modifiers().mining_speed_mult;
        let shimmer_mult = self.permanent_upgrades.mining_speed_mult();
        ((ticks as f32 * (1.0 - reduction) * buff_mult * shimmer_mult) as u32).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::WorldPos;
    use terraria_items::prelude::Item;

    #[test]
    fn burger_consumption_replaces_food_applies_stats_and_expires_without_changing_equipment() {
        let mut p = PlayerState::new("Food", WorldPos::ZERO);
        assert!(!p.use_food(ItemId::BURGER));
        p.inventory.slots[10] = Item::new(ItemId::BURGER, 3);
        p.food = Some(FoodBuff {
            tier: 1,
            ticks: 100_000,
        });
        assert!(p.use_food(ItemId::BURGER));
        assert_eq!(p.inventory.count_item(ItemId::BURGER), 2);
        assert_eq!(p.food.unwrap().ticks, 28800);
        assert_eq!(p.food_tier(), 3);
        assert_eq!(p.effective_defense(), 4);
        assert_eq!(p.inventory.total_defense(), 0);
        let mods = p.equipment_stat_modifiers();
        assert_eq!(mods.all_crit_bonus, 4.0);
        assert!((mods.all_damage_mult - 1.1).abs() < 0.001);
        assert!((mods.movement_speed_mult - 1.4).abs() < 0.001);
        assert_eq!(p.mining_use_time(20), 17);
        assert!(p.roll_critical_hit(700, false));
        p.apply_debuff(Debuff::Cursed, 2);
        assert!(!p.use_food(ItemId::BURGER));
        for _ in 0..28800 {
            p.tick_debuffs();
        }
        assert!(p.food.is_none());
        assert_eq!(p.effective_defense(), 0);
        assert_eq!(p.inventory.count_item(ItemId::BURGER), 2);
        assert!(!p.roll_critical_hit(700, false));
        assert_eq!(p.mining_use_time(20), 20);
    }

    #[test]
    fn food_removes_the_expert_regeneration_penalty() {
        let mut classic = PlayerState::new("Regen", WorldPos::ZERO);
        classic.hp = 50;
        classic.health_regen_time = 3600;
        let mut fed = classic.clone();
        fed.food = Some(FoodBuff {
            tier: 3,
            ticks: 28800,
        });
        let mut unfed = classic.clone();
        for _ in 0..240 {
            classic.update_health_regen(false, false);
            fed.update_health_regen(true, false);
            unfed.update_health_regen(true, false);
        }
        assert_eq!(classic.hp, fed.hp);
        assert!(fed.hp > unfed.hp);
    }
}
