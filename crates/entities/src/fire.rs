//! On Fire DOT shares the ordinary NPC death and shared-worm reward paths.
use crate::npc::Npc;

impl Npc {
    /// Inflicts `OnFire!` (`BuffID 24`) for at least `ticks` ticks unless this NPC is immune.
    pub fn apply_on_fire(&mut self, ticks: u32) {
        if !self.active || ticks == 0 || self.is_immune_to_debuff(24) {
            return;
        }
        self.on_fire_ticks = self.on_fire_ticks.max(ticks);
        self.record_debuff_ticks(24, ticks);
    }

    pub(crate) fn tick_on_fire(&mut self) {
        if self.on_fire_ticks == 0 {
            self.on_fire_damage_count = 0;
            return;
        }
        if !self.active || self.hp <= 0 {
            return;
        }
        self.on_fire_ticks -= 1;
        if self.dont_take_damage {
            return;
        }
        self.on_fire_damage_count += 1;
        if self.on_fire_damage_count < 15 {
            return;
        }
        self.on_fire_damage_count = 0;
        self.hp = (self.hp - 1).max(0);
        if self.shared_life.is_some() {
            self.shared_damage_pending = self.shared_damage_pending.saturating_add(1);
        }
        if self.hp == 0 {
            self.active = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{EntityId, WorldPos};
    #[test]
    fn fire_dot_ignores_contact_immunity_and_defense_and_preserves_the_death_resolver() {
        let mut npc = Npc::new_skeleton(EntityId(1), WorldPos::ZERO);
        npc.hp = 20;
        npc.defense = 999;
        npc.invulnerable_ticks = 999;
        npc.on_fire_ticks = 300;
        for _ in 0..300 {
            npc.tick_on_fire();
        }
        assert_eq!(npc.hp, 0);
        assert!(!npc.active);
        assert!(!npc.loot_generated);
        for kind in [23, 68] {
            let mut immune = if kind == 68 {
                Npc::new_dungeon_guardian(EntityId(2), WorldPos::ZERO)
            } else {
                Npc::new_evil(EntityId(2), terraria_core::ids::NpcId(kind), WorldPos::ZERO)
            };
            immune.apply_on_fire(600);
            assert_eq!(immune.on_fire_ticks, 0);
        }
    }
}
