//! Healing potions, mana potions, buff potions, and Quick Heal / Quick Mana / Quick Buff actions.

use crate::{
    buffs::{BuffKind, Debuff},
    player_state::PlayerState,
};
use terraria_core::prelude::ItemId;
use terraria_items::prelude::Inventory;

/// All authentic Terraria healing potions and their HP restoration values.
pub const HEALING_POTIONS: [(ItemId, i32); 6] = [
    (ItemId(28), 50),    // Lesser Healing Potion
    (ItemId(1134), 80),  // Bottled Honey
    (ItemId(188), 100),  // Healing Potion
    (ItemId(2314), 120), // Honeyfin
    (ItemId(499), 150),  // Greater Healing Potion
    (ItemId(3544), 200), // Super Healing Potion
];

/// All authentic Terraria mana potions and their mana restoration values.
pub const MANA_POTIONS: [(ItemId, i32); 4] = [
    (ItemId(110), 50),   // Lesser Mana Potion
    (ItemId(189), 100),  // Mana Potion
    (ItemId(500), 150),  // Greater Mana Potion
    (ItemId(2209), 200), // Super Mana Potion
];

/// Standard 60-second Potion Sickness duration in 60 Hz ticks.
pub const POTION_SICKNESS_TICKS: u16 = 3600;

/// Reduced 45-second Potion Sickness duration with Philosopher's Stone or Charm of Myths.
pub const REDUCED_POTION_SICKNESS_TICKS: u16 = 2700;

/// Returns the HP restored by a healing potion item, if any.
pub const fn healing_potion_amount(id: ItemId) -> Option<i32> {
    match id.0 {
        28 => Some(50),
        1134 => Some(80),
        188 => Some(100),
        2314 => Some(120),
        499 => Some(150),
        3544 => Some(200),
        _ => None,
    }
}

/// Returns the mana restored by a mana potion item, if any.
pub const fn mana_potion_amount(id: ItemId) -> Option<i32> {
    match id.0 {
        110 => Some(50),
        189 => Some(100),
        500 => Some(150),
        2209 => Some(200),
        _ => None,
    }
}

/// Maps 37 authentic Terraria 1.4.5.0 buff potions to `(BuffKind, duration_ticks)`.
pub const fn buff_potion_effect(id: ItemId) -> Option<(BuffKind, u32)> {
    const MIN: u32 = 60 * 60; // 3600 ticks per minute at 60 Hz
    match id.0 {
        288 => Some((BuffKind::ObsidianSkin, 6 * MIN)), // Obsidian Skin Potion
        289 => Some((BuffKind::Regeneration, 8 * MIN)), // Regeneration Potion
        290 => Some((BuffKind::Swiftness, 8 * MIN)),    // Swiftness Potion
        291 => Some((BuffKind::Gills, 4 * MIN)),        // Gills Potion
        292 => Some((BuffKind::Ironskin, 8 * MIN)),     // Ironskin Potion
        293 => Some((BuffKind::ManaRegeneration, 8 * MIN)), // Mana Regeneration Potion
        294 => Some((BuffKind::MagicPower, 4 * MIN)),   // Magic Power Potion
        295 => Some((BuffKind::Featherfall, 10 * MIN)), // Featherfall Potion
        296 => Some((BuffKind::Spelunker, 5 * MIN)),    // Spelunker Potion
        297 => Some((BuffKind::Invisibility, 3 * MIN)), // Invisibility Potion
        298 => Some((BuffKind::Shine, 10 * MIN)),       // Shine Potion
        299 => Some((BuffKind::NightOwl, 10 * MIN)),    // Night Owl Potion
        300 => Some((BuffKind::Battle, 7 * MIN)),       // Battle Potion
        301 => Some((BuffKind::Thorns, 8 * MIN)),       // Thorns Potion
        302 => Some((BuffKind::WaterWalking, 10 * MIN)), // Water Walking Potion
        303 => Some((BuffKind::Archery, 8 * MIN)),      // Archery Potion
        304 => Some((BuffKind::Hunter, 8 * MIN)),       // Hunter Potion
        305 => Some((BuffKind::Gravitation, 3 * MIN)),  // Gravitation Potion
        353 | 2266 => Some((BuffKind::Tipsy, 2 * MIN)), // Ale / Sake
        2322 => Some((BuffKind::Mining, 10 * MIN)),     // Mining Potion
        2323 => Some((BuffKind::Heartreach, 8 * MIN)),  // Heartreach Potion
        2324 => Some((BuffKind::Calm, 8 * MIN)),        // Calming Potion
        2325 => Some((BuffKind::Builder, 45 * MIN)),    // Builder Potion
        2326 => Some((BuffKind::Titan, 8 * MIN)),       // Titan Potion
        2327 => Some((BuffKind::Flipper, 8 * MIN)),     // Flipper Potion
        2328 => Some((BuffKind::Summoning, 8 * MIN)),   // Summoning Potion
        2329 => Some((BuffKind::Dangersense, 10 * MIN)), // Dangersense Potion
        2344 => Some((BuffKind::AmmoReservation, 7 * MIN)), // Ammo Reservation Potion
        2345 => Some((BuffKind::Lifeforce, 8 * MIN)),   // Lifeforce Potion
        2346 => Some((BuffKind::Endurance, 4 * MIN)),   // Endurance Potion
        2347 => Some((BuffKind::Rage, 4 * MIN)),        // Rage Potion
        2348 => Some((BuffKind::Inferno, 4 * MIN)),     // Inferno Potion
        2349 => Some((BuffKind::Wrath, 4 * MIN)),       // Wrath Potion
        2359 => Some((BuffKind::Warmth, 15 * MIN)),     // Warmth Potion
        4477 => Some((BuffKind::Luck, 5 * MIN)),        // Lesser Luck Potion
        4478 => Some((BuffKind::Luck, 10 * MIN)),       // Luck Potion
        4479 => Some((BuffKind::Luck, 15 * MIN)),       // Greater Luck Potion
        _ => None,
    }
}

fn best_potion<const N: usize>(
    table: [(ItemId, i32); N],
    inventory: &Inventory,
    missing: i32,
) -> Option<ItemId> {
    table
        .into_iter()
        .filter(|(id, _)| inventory.has_item(*id, 1))
        .min_by_key(|(_, restore)| {
            if *restore >= missing {
                *restore - missing
            } else {
                i32::MAX - *restore
            }
        })
        .map(|(id, _)| id)
}

impl PlayerState {
    pub fn restore_health(&mut self, amount: i32) -> i32 {
        let max_hp = self.effective_max_hp();
        if self.hp <= 0 || self.hp >= max_hp || amount <= 0 {
            return 0;
        }
        let healed = amount.min(max_hp - self.hp);
        self.hp += healed;
        healed
    }

    fn potion_sickness_duration(&self) -> u32 {
        if self.inventory.has_accessory(ItemId(535)) || self.inventory.has_accessory(ItemId(860)) {
            u32::from(REDUCED_POTION_SICKNESS_TICKS)
        } else {
            u32::from(POTION_SICKNESS_TICKS)
        }
    }

    pub fn use_healing_potion(&mut self, id: ItemId) -> i32 {
        self.use_healing_potion_with(id, |player, id| player.inventory.consume_item(id, 1))
    }

    fn use_healing_potion_with(
        &mut self,
        id: ItemId,
        consume: impl FnOnce(&mut Self, ItemId) -> bool,
    ) -> i32 {
        let Some(restore) = healing_potion_amount(id) else {
            return 0;
        };
        let max_hp = self.effective_max_hp();
        if !self.can_use_items()
            || self.hp >= max_hp
            || self.has_debuff(Debuff::PotionSickness)
            || !consume(self, id)
        {
            return 0;
        }
        let healed = self.restore_health(restore);
        let sickness = self.potion_sickness_duration();
        self.apply_debuff(Debuff::PotionSickness, sickness);
        healed
    }

    /// Consumes the optimal available healing potion from inventory, returning the item and HP healed.
    pub fn quick_heal_detailed(&mut self) -> Option<(ItemId, i32)> {
        let missing = self.effective_max_hp() - self.hp;
        if missing <= 0 {
            return None;
        }
        let id = best_potion(HEALING_POTIONS, &self.inventory, missing)?;
        let healed = self.use_healing_potion(id);
        if healed > 0 {
            Some((id, healed))
        } else {
            None
        }
    }

    /// Consumes the optimal available healing potion from inventory, returning HP healed (0 if none).
    pub fn quick_heal(&mut self) -> i32 {
        self.quick_heal_detailed().map_or(0, |(_, healed)| healed)
    }

    /// Apply the same healing rules to inventory owned by the session host.
    pub fn quick_heal_from(&mut self, inventory: &mut Inventory) -> i32 {
        best_potion(
            HEALING_POTIONS,
            inventory,
            self.effective_max_hp() - self.hp,
        )
        .map_or(0, |id| {
            self.use_healing_potion_with(id, |_, id| inventory.consume_item(id, 1))
        })
    }

    /// Consumes the optimal available mana potion from inventory, restoring mana and applying Mana Sickness.
    pub fn quick_mana(&mut self) -> Option<(ItemId, i32)> {
        let max_mana = self.effective_max_mana();
        let missing = max_mana - self.mana;
        if !self.can_use_items() || missing <= 0 {
            return None;
        }
        let id = best_potion(MANA_POTIONS, &self.inventory, missing)?;
        let restore = mana_potion_amount(id)?;
        if !self.inventory.consume_item(id, 1) {
            return None;
        }
        let before = self.mana;
        self.use_mana_potion(restore);
        Some((id, self.mana - before))
    }

    /// Consumes a single buff potion by [`ItemId`] if present in inventory and applies its buff.
    pub fn use_buff_potion(&mut self, id: ItemId) -> Option<BuffKind> {
        if !self.can_use_items() {
            return None;
        }
        let (kind, duration) = buff_potion_effect(id)?;
        if !self.inventory.consume_item(id, 1) {
            return None;
        }
        self.apply_buff(kind, duration);
        Some(kind)
    }

    /// Quick Buff (`B` key): drinks one of every distinct buff potion in inventory whose buff
    /// is not currently active (also scanning Void Vault when carrying a Void Bag `ItemId(4131)`).
    pub fn quick_buff(&mut self) -> Vec<BuffKind> {
        if !self.can_use_items() {
            return Vec::new();
        }
        let mut applied = Vec::new();
        let mut candidates: Vec<(ItemId, BuffKind, u32)> = Vec::new();

        for slot in &self.inventory.slots {
            if slot.is_empty() {
                continue;
            }
            if let Some((kind, duration)) = buff_potion_effect(slot.id) {
                if !self.has_buff(kind) && !candidates.iter().any(|(_, k, _)| *k == kind) {
                    candidates.push((slot.id, kind, duration));
                }
            }
        }

        for (id, kind, duration) in candidates {
            if self.inventory.consume_item(id, 1) {
                self.apply_buff(kind, duration);
                applied.push(kind);
            }
        }

        // Also drink from Void Vault if player carries a Void Bag (ItemId(4131))
        if self.inventory.has_item(ItemId(4131), 1) {
            let mut vault_to_apply: Vec<(usize, BuffKind, u32)> = Vec::new();
            for (idx, slot) in self.inventory.void_vault.iter().enumerate() {
                if slot.is_empty() {
                    continue;
                }
                if let Some((kind, duration)) = buff_potion_effect(slot.id) {
                    if !self.has_buff(kind)
                        && !applied.contains(&kind)
                        && !vault_to_apply.iter().any(|(_, k, _)| *k == kind)
                    {
                        vault_to_apply.push((idx, kind, duration));
                    }
                }
            }
            for (idx, kind, duration) in vault_to_apply {
                let slot = &mut self.inventory.void_vault[idx];
                if !slot.is_empty() {
                    slot.stack -= 1;
                    if slot.stack <= 0 {
                        slot.clear();
                    }
                    self.apply_buff(kind, duration);
                    applied.push(kind);
                }
            }
        }

        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::WorldPos;
    use terraria_items::prelude::Item;

    #[test]
    fn quick_heal_selects_sufficient_potion_and_respects_consumption_cooldown_and_health_cap() {
        let mut player = PlayerState::new("Test", WorldPos::ZERO);
        player.max_hp = 400;
        player.hp = 300;
        player.inventory.slots[10] = Item::new(ItemId(28), 3);
        player.inventory.slots[11] = Item::new(ItemId(188), 3);
        assert_eq!(player.quick_heal(), 100);
        assert_eq!(player.inventory.count_item(ItemId(188)), 2);
        player.hp = 200;
        assert_eq!(player.quick_heal(), 0);
        assert_eq!(player.inventory.count_item(ItemId(188)), 2);
        for _ in 0..3599 {
            player.tick_debuffs();
        }
        assert_eq!(player.quick_heal(), 0);
        player.tick_debuffs();
        assert_eq!(player.quick_heal(), 100);
        player.debuffs.clear();
        player.hp = 390;
        assert_eq!(player.quick_heal(), 10);
        assert_eq!(player.inventory.count_item(ItemId(28)), 2);
        player.debuffs.clear();
        assert_eq!(player.quick_heal(), 0);
        assert_eq!(player.inventory.count_item(ItemId(28)), 2);
        player.hp = 0;
        assert_eq!(player.quick_heal(), 0);
    }

    #[test]
    fn quick_heal_detailed_supports_greater_and_super_potions_and_charm_of_myths() {
        let mut player = PlayerState::new("Hardmode", WorldPos::ZERO);
        player.max_hp = 500;
        player.hp = 250;
        player.inventory.slots[0] = Item::new(ItemId(499), 2); // Greater (+150)
        player.inventory.slots[1] = Item::new(ItemId(3544), 2); // Super (+200)
        player.inventory.accessories[0] = Item::new(ItemId(860), 1); // Charm of Myths

        assert_eq!(player.quick_heal_detailed(), Some((ItemId(3544), 200)));
        assert_eq!(player.hp, 450);
        assert_eq!(player.inventory.count_item(ItemId(3544)), 1);
        assert_eq!(
            player.debuff_ticks(Debuff::PotionSickness),
            u32::from(REDUCED_POTION_SICKNESS_TICKS)
        );
    }

    #[test]
    fn quick_mana_consumes_best_potion_and_applies_mana_sickness() {
        let mut player = PlayerState::new("Mage", WorldPos::ZERO);
        player.max_mana = 200;
        player.mana = 20;
        player.inventory.slots[0] = Item::new(ItemId(110), 2); // Lesser (+50)
        player.inventory.slots[1] = Item::new(ItemId(2209), 2); // Super (+200)

        assert_eq!(player.quick_mana(), Some((ItemId(2209), 180)));
        assert_eq!(player.mana, 200);
        assert_eq!(player.inventory.count_item(ItemId(2209)), 1);
        assert!(player.has_debuff(Debuff::ManaSickness));
        assert_eq!(player.mana_sickness_timer, 300);

        // Full mana -> consumes nothing
        assert_eq!(player.quick_mana(), None);
        assert_eq!(player.inventory.count_item(ItemId(110)), 2);
    }

    #[test]
    fn quick_buff_drinks_all_unapplied_potions_once_without_wasting_duplicates() {
        let mut player = PlayerState::new("Alchemist", WorldPos::ZERO);
        player.inventory.slots[0] = Item::new(ItemId(292), 3); // Ironskin
        player.inventory.slots[1] = Item::new(ItemId(290), 2); // Swiftness
        player.inventory.slots[2] = Item::new(ItemId(2345), 1); // Lifeforce
        player.inventory.slots[3] = Item::new(ItemId(2346), 1); // Endurance
        player.inventory.slots[4] = Item::new(ItemId(2349), 1); // Wrath
        player.inventory.slots[5] = Item::new(ItemId(2347), 1); // Rage

        let buffs = player.quick_buff();
        assert_eq!(buffs.len(), 6);
        assert!(player.has_buff(BuffKind::Ironskin));
        assert!(player.has_buff(BuffKind::Swiftness));
        assert!(player.has_buff(BuffKind::Lifeforce));
        assert!(player.has_buff(BuffKind::Endurance));
        assert!(player.has_buff(BuffKind::Wrath));
        assert!(player.has_buff(BuffKind::Rage));
        assert_eq!(player.inventory.count_item(ItemId(292)), 2);
        assert_eq!(player.inventory.count_item(ItemId(290)), 1);

        // Calling quick_buff again immediately does NOT waste more potions
        let second = player.quick_buff();
        assert!(second.is_empty());
        assert_eq!(player.inventory.count_item(ItemId(292)), 2);
    }

    #[test]
    fn thirty_plus_buff_potions_are_mapped() {
        let potion_ids = [
            288, 289, 290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304,
            305, 353, 2266, 2322, 2323, 2324, 2325, 2326, 2327, 2328, 2329, 2344, 2345, 2346, 2347,
            2348, 2349, 2359, 4477, 4478, 4479,
        ];
        assert!(potion_ids.len() >= 35);
        for id in potion_ids {
            assert!(
                buff_potion_effect(ItemId(id)).is_some(),
                "Expected potion {id} to be mapped"
            );
        }
    }
}
