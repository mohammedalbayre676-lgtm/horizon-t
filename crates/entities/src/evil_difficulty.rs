//! Fractional Journey factors use the canonical difficulty endpoints. Encounter
//! state stays intact when settings change; health is rescaled proportionally.

use crate::{manager::EntityManager, npc::Npc};
use terraria_core::{difficulty::difficulty_ai_mode, prelude::WorldPos};

pub(crate) fn scaled_stat(
    factor: f32,
    classic: i32,
    expert: i32,
    master: i32,
    health: bool,
) -> i32 {
    let (low, high, t) = if factor < 1.0 {
        (0, classic, factor)
    } else if factor < 2.0 {
        (classic, expert, factor - 1.0)
    } else if factor < 3.0 {
        (expert, master, factor - 2.0)
    } else {
        (
            master,
            if health {
                master * 4 / 3
            } else {
                master * 16 / 9
            },
            factor - 3.0,
        )
    };
    (low as f32 + (high - low) as f32 * t).round() as i32
}

impl Npc {
    pub(crate) fn apply_evil_difficulty_factor(&mut self, factor: f32) {
        if !factor.is_finite()
            || !(0.5..=4.0).contains(&factor)
            || self.applied_difficulty_factor == factor
            || !self.active
            || self.hp <= 0
            || !matches!(self.npc_type.0,6..=9|13..=15|23|173|181|239|240|266|267|666)
        {
            return;
        }
        let kind = self.variant_net_id.unwrap_or(self.npc_type);
        let template = |mode| {
            let mut n =
                Npc::new_evil_for_world(self.id, kind, WorldPos::ZERO, mode, self.hard_mode);
            n.apply_worthy_rules(self.for_the_worthy);
            n.apply_remix_rules(self.remix_world);
            n
        };
        let classic = template(0);
        let expert = template(1);
        let master = template(2);
        let mode = difficulty_ai_mode(factor);
        let current = match mode {
            0 => &classic,
            1 => &expert,
            _ => &master,
        };
        let mut maximum =
            scaled_stat(factor, classic.max_hp, expert.max_hp, master.max_hp, true).max(1);
        let mut defense = current.defense;
        if self.worthy_encounter_bonus {
            maximum = maximum * 3 / 2;
            defense += 2;
        }
        if self.npc_type.0 == 666 {
            maximum = 1;
        }
        let old_max = self.max_hp.max(1);
        self.hp = ((i64::from(self.hp) * i64::from(maximum) / i64::from(old_max)) as i32)
            .clamp(1, maximum);
        if self.shared_life.is_some() {
            self.shared_health_base = ((i64::from(self.shared_health_base) * i64::from(maximum)
                / i64::from(old_max)) as i32)
                .clamp(1, maximum);
            self.shared_damage_pending = (i64::from(self.shared_damage_pending)
                * i64::from(maximum)
                / i64::from(old_max)) as i32;
        }
        if matches!(self.npc_type.0, 13..=15) && self.encounter_max_hp > 0 {
            self.encounter_max_hp =
                (i64::from(self.encounter_max_hp) * i64::from(maximum) / i64::from(old_max)) as i32;
        }
        self.max_hp = maximum;
        self.defense = defense;
        self.damage = if self.npc_type.0 == 666 {
            if factor <= 2.0 {
                64
            } else {
                (64.0 + 32.0 * (factor.min(3.0) - 2.0)).round() as i32
            }
        } else {
            scaled_stat(factor, classic.damage, expert.damage, master.damage, false).max(1)
        };
        self.knockback_resist = if self.npc_type.0 == 266 && self.ai_state[0] == 1.0 {
            match mode {
                0 => 0.55,
                1 => 0.60,
                _ => 0.65,
            }
        } else {
            current.knockback_resist
        };
        let center = self.body.center();
        let cosmetic_scale = if self.for_the_worthy {
            1.0
        } else {
            self.visual_scale / current.visual_scale
        };
        self.body.size = current.body.size * cosmetic_scale;
        self.body.position.0 = center - self.body.size * 0.5;
        self.game_mode = mode;
        self.applied_difficulty_factor = factor;
    }
}

impl EntityManager {
    pub fn set_difficulty_factor(&mut self, factor: f32) {
        if !factor.is_finite() || !(0.5..=4.0).contains(&factor) {
            return;
        }
        self.difficulty_factor = Some(factor);
        self.game_mode = difficulty_ai_mode(factor);
        for n in &mut self.npcs {
            n.apply_evil_difficulty_factor(factor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{EntityId, NpcId};

    #[test]
    fn journey_endpoints_preserve_canonical_stats_and_half_difficulty_halves_life_and_damage() {
        for kind in [
            6, 7, 8, 9, 13, 14, 15, 173, 181, 239, 240, 266, 267, -11, -12, -22, -23,
        ] {
            for (factor, mode) in [(1.0, 0), (2.0, 1), (3.0, 2)] {
                let mut n = Npc::new_evil(EntityId(1), NpcId(kind), WorldPos::ZERO);
                n.apply_evil_difficulty_factor(factor);
                let expected =
                    Npc::new_evil_for_mode(EntityId(1), NpcId(kind), WorldPos::ZERO, mode);
                assert_eq!(
                    (n.hp, n.max_hp, n.damage, n.defense, n.game_mode),
                    (
                        expected.hp,
                        expected.max_hp,
                        expected.damage,
                        expected.defense,
                        mode
                    )
                );
                assert_eq!(n.body.size, expected.body.size);
            }
            let mut n = Npc::new_evil(EntityId(1), NpcId(kind), WorldPos::ZERO);
            let before = n.max_hp;
            n.apply_evil_difficulty_factor(0.5);
            assert_eq!(n.max_hp, (before as f32 * 0.5).round() as i32);
        }
    }

    #[test]
    fn live_journey_changes_preserve_wounds_links_and_phase_without_reapplying_worthy_bonuses() {
        let mut m = EntityManager::new();
        m.for_the_worthy = true;
        m.set_difficulty_factor(2.0);
        let ids = m.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        m.npcs[20].hp = 105;
        let center = m.npcs[20].body.center();
        m.set_difficulty_factor(3.0);
        assert_eq!(m.npcs[20].hp, 134);
        assert_eq!(m.npcs[20].max_hp, 268);
        assert_eq!(m.npcs[20].body.center(), center);
        assert_eq!(m.npcs[20].defense, 8);
        assert_eq!(m.npcs[20].predecessor, Some(ids[19]));
        m.sync_evil_links();
        assert_eq!(m.npcs[20].hp, 134);
        m.set_difficulty_factor(2.0);
        assert_eq!(m.npcs[20].hp, 105);
        m.spawn_brain_of_cthulhu(WorldPos::new(1000.0, 800.0));
        let brain = m.npcs.iter_mut().find(|n| n.npc_type.0 == 266).unwrap();
        brain.ai_state[0] = 1.0;
        brain.hp = 100;
        brain.apply_evil_difficulty_factor(3.0);
        assert_eq!(brain.ai_state[0], 1.0);
        assert_eq!(brain.defense, 21);
        assert_eq!(brain.knockback_resist, 0.65);
    }

    #[test]
    fn journey_worm_bars_and_pending_shared_damage_follow_the_new_scale() {
        let mut m = EntityManager::new();
        m.set_difficulty_factor(0.5);
        m.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        let bar = m.boss_hud_snapshot().unwrap();
        assert_eq!((bar.hp, bar.max_hp), (5025, 5025));
        m.set_difficulty_factor(2.0);
        let bar = m.boss_hud_snapshot().unwrap();
        assert_eq!((bar.hp, bar.max_hp), (14070, 14070));
        let mut m = EntityManager::new();
        m.spawn_devourer(WorldPos::new(800.0, 800.0));
        m.npcs[3].take_damage(10, glam::Vec2::ZERO);
        m.set_difficulty_factor(2.0);
        m.resolve_shared_life(1);
        assert!(m
            .npcs
            .iter()
            .all(|n| n.hp == 180 && n.shared_health_base == 180 && n.max_hp == 200));
    }
}
