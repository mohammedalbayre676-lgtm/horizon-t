//! Debuffs inflicted by the implemented Jungle and Deerclops projectile attacks.
use crate::{buffs::Debuff, player_state::PlayerState};
use terraria_core::prelude::ProjectileId;

impl PlayerState {
    pub fn apply_hostile_projectile_effects(&mut self, kind: ProjectileId, mode: u8, roll: u64) {
        let master = mode == 2;
        let ticks = match kind.0 {
            961 => {
                self.apply_debuff(
                    Debuff::Frozen,
                    match mode {
                        1 => 40,
                        2 => 50,
                        _ => 20,
                    },
                );
                return;
            }
            55 | 719 => {
                if mode == 0 {
                    if !roll.is_multiple_of(3) {
                        return;
                    }
                    600
                } else if kind.0 == 55 && roll.is_multiple_of(3) {
                    if master {
                        1500
                    } else {
                        1200
                    }
                } else {
                    let maximum = if kind.0 == 719 { 1200 } else { 600 };
                    let base = 120 + ((roll >> 8) % (maximum - 119)) as u32;
                    if master {
                        base * 5 / 4
                    } else {
                        base
                    }
                }
            }
            _ => return,
        };
        self.apply_debuff(Debuff::Poisoned, ticks);
    }

    pub fn apply_queen_bee_contact_effect(&mut self, mode: u8, roll: u64) {
        if mode == 0 {
            return;
        }
        let ticks = 120 + (roll % 361) as u32;
        self.apply_debuff(
            Debuff::Poisoned,
            if mode == 2 { ticks * 5 / 4 } else { ticks },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{ItemId, WorldPos};
    use terraria_items::prelude::Item;

    #[test]
    fn queen_and_hornet_stingers_have_distinct_poison_ranges_and_classic_chance() {
        for kind in [55, 719] {
            for mode in 0..=2 {
                for roll in 0..1000 {
                    let mut p = PlayerState::new("Test", WorldPos::ZERO);
                    p.apply_hostile_projectile_effects(ProjectileId(kind), mode, roll);
                    if mode == 0 && !roll.is_multiple_of(3) {
                        assert!(!p.has_debuff(Debuff::Poisoned));
                        continue;
                    }
                    let ticks = p
                        .debuffs
                        .iter()
                        .find(|d| d.kind == Debuff::Poisoned)
                        .unwrap()
                        .ticks;
                    let (min, max) = match mode {
                        0 => (600, 600),
                        1 => (120, 1200),
                        _ => (150, 1500),
                    };
                    assert!((min..=max).contains(&ticks));
                    if kind == 55 && mode > 0 && !roll.is_multiple_of(3) {
                        assert!(ticks <= if mode == 2 { 750 } else { 600 });
                    }
                }
            }
        }
    }

    #[test]
    fn deer_ice_spikes_freeze_for_the_mode_duration_but_debris_does_not_freeze() {
        for (mode, ticks) in [(0, 20), (1, 40), (2, 50)] {
            let mut p = PlayerState::new("Test", WorldPos::ZERO);
            p.apply_hostile_projectile_effects(ProjectileId(961), mode, 1);
            assert_eq!(
                p.debuffs
                    .iter()
                    .find(|d| d.kind == Debuff::Frozen)
                    .unwrap()
                    .ticks,
                ticks
            );
            p.remove_debuff(Debuff::Frozen);
            p.apply_hostile_projectile_effects(ProjectileId(962), mode, 1);
            assert!(!p.has_debuff(Debuff::Frozen));
        }
    }

    #[test]
    fn real_bezoar_equipment_blocks_and_clears_poison_but_carrying_it_does_not() {
        let mut p = PlayerState::new("Test", WorldPos::ZERO);
        p.apply_debuff(Debuff::Poisoned, 600);
        p.inventory.accessories[0] = Item::new(ItemId(887), 1);
        p.tick_debuffs();
        assert!(!p.has_debuff(Debuff::Poisoned));
        p.apply_hostile_projectile_effects(ProjectileId(719), 1, 0);
        assert!(!p.has_debuff(Debuff::Poisoned));
        p.inventory.accessories[0] = Item::EMPTY;
        p.inventory.slots[0] = Item::new(ItemId(887), 1);
        p.apply_hostile_projectile_effects(ProjectileId(719), 1, 0);
        assert!(p.has_debuff(Debuff::Poisoned));
        assert!(terraria_items::equipment::is_accessory(ItemId(887)));
        assert_eq!(
            terraria_items::registry::ItemRegistry::new()
                .get(ItemId(887))
                .unwrap()
                .name,
            "Bezoar"
        );
    }
}
