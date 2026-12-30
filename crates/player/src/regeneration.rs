//! Natural regeneration ramp, equipment bonuses and debuff suppression at 60 Hz.

use crate::{buffs::Debuff, player_state::PlayerState};
use terraria_core::prelude::ItemId;

impl PlayerState {
    pub fn update_health_regen(&mut self, expert_or_master: bool, moving: bool) -> i32 {
        if self.hp <= 0 {
            self.health_regen_time = 0;
            self.health_regen_count = 0;
            return 0;
        }
        if self.has_debuff(Debuff::Burning) {
            self.health_regen_time = 0;
            self.health_regen_count = 0;
            return 0;
        }
        let poisoned = self.has_debuff(Debuff::Poisoned)
            || self.has_debuff(Debuff::OnFire)
            || self.has_damaging_buff_debuff();
        let crimson = self
            .inventory
            .get_equipment_stat_modifiers()
            .rapid_health_regen;
        if poisoned || self.has_debuff(Debuff::Bleeding) {
            self.health_regen_time = 0;
        } else {
            self.health_regen_time =
                (self.health_regen_time + if crimson { 2 } else { 1 }).min(3600);
        }
        let max_hp = self.effective_max_hp();
        let time_factor = [300, 600, 900, 1200, 1500, 1800, 2400, 3000, 3600]
            .into_iter()
            .filter(|time| self.health_regen_time >= *time)
            .count() as f32;
        let vital_mult = self.permanent_upgrades.life_regen_mult();
        let natural = if poisoned {
            0
        } else {
            let max_health = max_hp as f32 * 0.85 / 400.0 + 0.15;
            let motion = if moving || self.is_grappled {
                0.5
            } else {
                1.25
            };
            let difficulty = if expert_or_master && self.food_tier() == 0 {
                0.5
            } else {
                1.0
            };
            (max_health
                * time_factor
                * motion
                * difficulty
                * if crimson { 1.5 } else { 1.0 }
                * vital_mult)
                .round_ties_even() as i32
        };
        let buff_regen = self.buff_stat_modifiers().regen_bonus;
        let flat = if !poisoned {
            let band = if self.inventory.has_accessory(ItemId::BAND_OF_REGENERATION) {
                2
            } else {
                0
            };
            let raw = band + buff_regen;
            if self.permanent_upgrades.vital_crystal {
                ((raw as f32) * vital_mult).round() as i32
            } else {
                raw
            }
        } else {
            0
        };
        if self.hp >= max_hp {
            self.health_regen_count = 0;
            return 0;
        }
        self.health_regen_count += natural + flat;
        let healing = (self.health_regen_count / 120).min(max_hp - self.hp);
        self.health_regen_count %= 120;
        self.hp += healing;
        healing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::WorldPos;
    use terraria_items::prelude::Item;

    #[test]
    fn a_new_players_regeneration_has_the_classic_and_expert_start_delays() {
        for (expert, delay) in [(false, 700), (true, 1000)] {
            let mut player = PlayerState::new("Regen", WorldPos::new(0.0, 0.0));
            player.hp = 50;
            for _ in 0..delay {
                player.update_health_regen(expert, false);
            }
            assert_eq!(player.hp, 50);
            for _ in 0..30 {
                player.update_health_regen(expert, false);
            }
            assert_eq!(player.hp, 51);
        }
    }

    #[test]
    fn crimson_accelerates_recovery_and_bleeding_leaves_flat_regen_available() {
        let mut normal = PlayerState::new("Normal", WorldPos::new(0.0, 0.0));
        normal.max_hp = 400;
        normal.hp = 200;
        let mut crimson = normal.clone();
        crimson.inventory.armor = [
            Item::new(ItemId::CRIMSON_HELMET, 1),
            Item::new(ItemId::CRIMSON_SCALEMAIL, 1),
            Item::new(ItemId::CRIMSON_GREAVES, 1),
        ];
        for _ in 0..600 {
            normal.update_health_regen(false, false);
            crimson.update_health_regen(false, false);
        }
        assert!(crimson.hp > normal.hp);
        normal.apply_debuff(Debuff::Bleeding, 600);
        normal.inventory.accessories[0] = Item::new(ItemId::BAND_OF_REGENERATION, 1);
        normal.health_regen_count = 0;
        let before = normal.hp;
        for _ in 0..120 {
            normal.update_health_regen(false, false);
        }
        assert_eq!(normal.hp, before + 2);
        assert_eq!(normal.health_regen_time, 0);
    }

    #[test]
    fn dead_player_and_damaging_debuffs_halt_all_regeneration() {
        let mut dead = PlayerState::new("Dead", WorldPos::ZERO);
        dead.max_hp = 400;
        dead.hp = 0;
        dead.health_regen_time = 3600;
        dead.health_regen_count = 100;
        dead.inventory.accessories[0] = Item::new(ItemId::BAND_OF_REGENERATION, 1);
        dead.inventory.armor = [
            Item::new(ItemId::CRIMSON_HELMET, 1),
            Item::new(ItemId::CRIMSON_SCALEMAIL, 1),
            Item::new(ItemId::CRIMSON_GREAVES, 1),
        ];
        assert_eq!(dead.update_health_regen(false, false), 0);
        assert_eq!(dead.hp, 0);
        assert_eq!(dead.health_regen_time, 0);
        assert_eq!(dead.health_regen_count, 0);

        for debuff in [Debuff::OnFire, Debuff::Poisoned, Debuff::Burning] {
            let mut p = PlayerState::new("Debuffed", WorldPos::ZERO);
            p.max_hp = 400;
            p.hp = 200;
            p.health_regen_time = 3600;
            p.inventory.accessories[0] = Item::new(ItemId::BAND_OF_REGENERATION, 1);
            p.apply_debuff(debuff, 120);
            for _ in 0..120 {
                assert_eq!(p.update_health_regen(false, false), 0);
            }
            assert_eq!(p.hp, 200);
            assert_eq!(p.health_regen_time, 0);
        }
    }
}
