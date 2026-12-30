//! Tentacle Spike: up to five independent nine-second stacks, three DPS each.

use crate::npc::Npc;

impl Npc {
    pub fn embed_tentacle_spike(&mut self) {
        if !self.active || self.hp <= 0 || self.friendly || self.dont_take_damage {
            return;
        }
        let oldest = self
            .tentacle_spikes
            .iter()
            .enumerate()
            .min_by_key(|(_, ticks)| *ticks)
            .unwrap()
            .0;
        self.tentacle_spikes[oldest] = 540;
    }

    pub(crate) fn tick_tentacle_spikes(&mut self) {
        let stacks = self
            .tentacle_spikes
            .iter()
            .filter(|ticks| **ticks > 0)
            .count() as u16;
        if stacks == 0 {
            self.tentacle_dot_count = 0;
            return;
        }
        if self.active && self.hp > 0 && !self.dont_take_damage {
            // 3 HP/s = 6 life-regen units/tick, with 120 units per HP.
            self.tentacle_dot_count += stacks * 6;
            let damage = i32::from(self.tentacle_dot_count / 120);
            self.tentacle_dot_count %= 120;
            self.hp = (self.hp - damage).max(0);
            if self.shared_life.is_some() {
                self.shared_damage_pending = self.shared_damage_pending.saturating_add(damage);
            }
            if self.hp == 0 {
                self.active = false;
            }
        }
        for ticks in &mut self.tentacle_spikes {
            *ticks = ticks.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::EntityManager;
    use glam::Vec2;
    use terraria_core::prelude::{EntityId, WorldPos};

    #[test]
    fn spikes_deal_exact_dot_ignore_defense_and_preserve_immunity_and_momentum() {
        for (hits, expected) in [(1, 27), (5, 135), (9, 135)] {
            let mut npc = Npc::new_skeleton(EntityId(1), WorldPos::ZERO);
            npc.hp = 1000;
            npc.defense = 999;
            npc.invulnerable_ticks = 7;
            npc.body.velocity = Vec2::new(4.0, -3.0);
            for _ in 0..hits {
                npc.embed_tentacle_spike();
            }
            for _ in 0..540 {
                npc.tick_tentacle_spikes();
            }
            assert_eq!(npc.hp, 1000 - expected);
            assert_eq!(npc.invulnerable_ticks, 7);
            assert_eq!(npc.body.velocity, Vec2::new(4.0, -3.0));
            assert_eq!(npc.tentacle_spikes, [0; 5]);
            for _ in 0..120 {
                npc.tick_tentacle_spikes();
            }
            assert_eq!(npc.hp, 1000 - expected);
        }
    }

    #[test]
    fn a_new_hit_replaces_the_oldest_stack_and_dot_kills_shared_worms_with_one_reward() {
        let mut manager = EntityManager::new();
        manager.spawn_devourer(WorldPos::new(800.0, 800.0));
        for npc in &mut manager.npcs {
            npc.hp = 1;
            npc.shared_health_base = 1;
        }
        let npc = &mut manager.npcs[2];
        npc.tentacle_spikes = [400, 20, 300, 200, 100];
        npc.embed_tentacle_spike();
        assert_eq!(npc.tentacle_spikes, [400, 540, 300, 200, 100]);
        for _ in 0..4 {
            npc.tick_tentacle_spikes();
        }
        manager.resolve_shared_life(1);
        assert!(manager.npcs.iter().all(|n| !n.active && n.hp == 0));
        assert_eq!(
            manager.items.iter().filter(|d| d.item.id.0 == 69).count(),
            1
        );
        let count = manager.items.len();
        manager.resolve_shared_life(2);
        manager.resolve_npc_death_loot(2);
        assert_eq!(manager.items.len(), count);
    }
}
