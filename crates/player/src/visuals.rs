//! Bounded cosmetic history and native-dust particles, independent of combat state.

use crate::player_state::PlayerState;
use glam::Vec2;

#[derive(Debug, Clone)]
pub struct ArmorParticle {
    pub position: Vec2,
    pub velocity: Vec2,
    pub age: u8,
    pub dust: u16,
}

impl PlayerState {
    pub fn visible_evil_armor(&self) -> Option<bool> {
        match std::array::from_fn::<_, 3, _>(|i| self.inventory.visible_armor(i).0) {
            [102, 101, 100] | [956, 957, 958] => Some(false),
            [792, 793, 794] => Some(true),
            _ => None,
        }
    }

    pub fn update_armor_visuals(&mut self, tick: u64, regenerated: i32) {
        let position = self.body.position;
        if self.visual_history[0].0.distance_squared(position.0) > 128.0 * 128.0 {
            self.visual_history.fill(position);
            self.armor_particles.clear();
        }
        self.visual_history.copy_within(..11, 1);
        self.visual_history[0] = position;
        self.regeneration_pulse_ticks = self.regeneration_pulse_ticks.saturating_sub(1);
        for p in &mut self.armor_particles {
            p.age += 1;
            p.position += p.velocity;
            p.velocity *= 0.96;
        }
        self.armor_particles.retain(|p| p.age < 32);
        if (self.has_debuff(crate::buffs::Debuff::Burning)
            || self.has_debuff(crate::buffs::Debuff::OnFire))
            && tick.is_multiple_of(2)
            && self.armor_particles.len() < 24
        {
            self.armor_particles.push(ArmorParticle {
                position: position.0 + Vec2::new((tick % 19) as f32, 8.0 + (tick % 29) as f32),
                velocity: Vec2::new(0.0, -1.2),
                age: 0,
                dust: 6,
            });
        }
        if let Some(crimson) = self.visible_evil_armor() {
            if crimson && regenerated > 0 {
                self.regeneration_pulse_ticks = 12;
            }
            if self.body.velocity.length_squared() > 0.25
                && tick.is_multiple_of(4)
                && self.armor_particles.len() < 24
            {
                let phase = (tick as f32 * 2.399963).sin();
                self.armor_particles.push(ArmorParticle {
                    position: position.0 + Vec2::new(10.0 + phase * 8.0, 12.0 + (tick % 23) as f32),
                    velocity: Vec2::new(-self.body.velocity.x * 0.15, -0.25 - phase.abs() * 0.2),
                    age: 0,
                    dust: if crimson { 114 } else { 14 },
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{ItemId, WorldPos};
    use terraria_items::item::Item;
    #[test]
    fn shadow_visual_sets_follow_visible_pieces_and_mixed_sets_only_grant_functional_bonuses() {
        let mut p = PlayerState::new("Visuals", WorldPos::ZERO);
        p.inventory.armor = [
            Item::new(ItemId(956), 1),
            Item::new(ItemId(957), 1),
            Item::new(ItemId(958), 1),
        ];
        assert_eq!(p.visible_evil_armor(), Some(false));
        p.inventory.armor[0] = Item::new(ItemId(102), 1);
        assert_eq!(p.visible_evil_armor(), None);
        assert_eq!(p.inventory.total_defense(), 19);
        assert!(p.inventory.get_equipment_stat_modifiers().has_shadow_trail);
        p.inventory.vanity_armor = [
            Item::new(ItemId(956), 1),
            Item::new(ItemId(957), 1),
            Item::new(ItemId(958), 1),
        ];
        assert_eq!(p.visible_evil_armor(), Some(false));
        p.inventory.vanity_armor[0] = Item::new(ItemId(2111), 1);
        assert_eq!(p.visible_evil_armor(), None);
    }
    #[test]
    fn armor_visuals_are_bounded_cosmetic_and_reset_across_teleports() {
        let mut p = PlayerState::new("Visuals", WorldPos::ZERO);
        p.inventory.armor = [
            Item::new(ItemId::CRIMSON_HELMET, 1),
            Item::new(ItemId::CRIMSON_SCALEMAIL, 1),
            Item::new(ItemId::CRIMSON_GREAVES, 1),
        ];
        p.body.velocity = Vec2::X * 3.0;
        let stats = (p.hp, p.mana, p.effective_defense());
        for tick in 0..2000 {
            p.body.position.0 += Vec2::X * 3.0;
            p.update_armor_visuals(tick, 0);
        }
        assert!(!p.armor_particles.is_empty() && p.armor_particles.len() <= 24);
        assert_eq!((p.hp, p.mana, p.effective_defense()), stats);
        assert_eq!(p.regeneration_pulse_ticks, 0);
        p.update_armor_visuals(2001, 1);
        assert_eq!(p.regeneration_pulse_ticks, 12);
        p.body.position = WorldPos::ZERO;
        p.body.velocity = Vec2::ZERO;
        p.update_armor_visuals(2002, 0);
        assert!(p.armor_particles.is_empty());
        assert!(p.visual_history.iter().all(|pos| *pos == WorldPos::ZERO));
    }
}
