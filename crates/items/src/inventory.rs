//! Standard Terraria player inventory (50 inventory + 4 coins + 4 ammo + trash).

use crate::item::Item;
use serde::{Deserialize, Serialize};

pub const INVENTORY_SIZE: usize = 50;
pub const HOTBAR_SIZE: usize = 10;
pub const COIN_SLOTS: usize = 4;
pub const AMMO_SLOTS: usize = 4;
pub const ARMOR_SLOTS: usize = 3;
pub const ACCESSORY_SLOTS: usize = 5;
pub const BANK_SLOTS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetBonus {
    Wood,
    Copper,
    Iron,
    Silver,
    Gold,
    Meteor,
    Shadow,
    Crimson,
    Jungle,
    Necro,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquipmentStatModifiers {
    pub max_mana_bonus: i32,
    pub mana_cost_mult: f32,
    pub magic_damage_mult: f32,
    pub magic_crit_bonus: f32,
    pub melee_speed_mult: f32,
    pub ranged_damage_mult: f32,
    pub all_damage_mult: f32,
    pub movement_speed_mult: f32,
    pub space_gun_zero_mana: bool,
    pub has_shadow_trail: bool,
    pub rapid_health_regen: bool,
    pub ammo_conservation_chance: f32,
}

impl Default for EquipmentStatModifiers {
    fn default() -> Self {
        Self {
            max_mana_bonus: 0,
            mana_cost_mult: 1.0,
            magic_damage_mult: 1.0,
            magic_crit_bonus: 0.0,
            melee_speed_mult: 1.0,
            ranged_damage_mult: 1.0,
            all_damage_mult: 1.0,
            movement_speed_mult: 1.0,
            space_gun_zero_mana: false,
            has_shadow_trail: false,
            rapid_health_regen: false,
            ammo_conservation_chance: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    #[serde(with = "serde_slots")]
    pub slots: [Item; INVENTORY_SIZE],
    pub coins: [Item; COIN_SLOTS],
    pub ammo: [Item; AMMO_SLOTS],
    pub armor: [Item; ARMOR_SLOTS],
    pub accessories: [Item; ACCESSORY_SLOTS],
    #[serde(with = "serde_bank_slots")]
    pub bank: [Item; BANK_SLOTS],
    pub trash: Item,
    pub selected_slot: usize,
}

mod serde_slots {
    use super::*;
    use serde::{de::SeqAccess, de::Visitor, Deserializer, Serializer};

    pub fn serialize<S>(slots: &[Item; INVENTORY_SIZE], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(INVENTORY_SIZE))?;
        for item in slots {
            seq.serialize_element(item)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[Item; INVENTORY_SIZE], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ItemArrayVisitor;

        impl<'de> Visitor<'de> for ItemArrayVisitor {
            type Value = [Item; INVENTORY_SIZE];

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an array of 50 Items")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut arr = [Item::EMPTY; INVENTORY_SIZE];
                for slot in &mut arr {
                    if let Some(item) = seq.next_element()? {
                        *slot = item;
                    }
                }
                Ok(arr)
            }
        }

        deserializer.deserialize_seq(ItemArrayVisitor)
    }
}

mod serde_bank_slots {
    use super::*;
    use serde::{de::SeqAccess, de::Visitor, Deserializer, Serializer};

    pub fn serialize<S>(slots: &[Item; BANK_SLOTS], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(BANK_SLOTS))?;
        for item in slots {
            seq.serialize_element(item)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[Item; BANK_SLOTS], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BankArrayVisitor;

        impl<'de> Visitor<'de> for BankArrayVisitor {
            type Value = [Item; BANK_SLOTS];

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an array of 40 Items")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut arr = [Item::EMPTY; BANK_SLOTS];
                for slot in &mut arr {
                    if let Some(item) = seq.next_element()? {
                        *slot = item;
                    }
                }
                Ok(arr)
            }
        }

        deserializer.deserialize_seq(BankArrayVisitor)
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: [Item::EMPTY; INVENTORY_SIZE],
            coins: [Item::EMPTY; COIN_SLOTS],
            ammo: [Item::EMPTY; AMMO_SLOTS],
            armor: [Item::EMPTY; ARMOR_SLOTS],
            accessories: [Item::EMPTY; ACCESSORY_SLOTS],
            bank: [Item::EMPTY; BANK_SLOTS],
            trash: Item::EMPTY,
            selected_slot: 0,
        }
    }
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn active_item(&self) -> &Item {
        &self.slots[self.selected_slot]
    }

    #[inline]
    pub fn active_item_mut(&mut self) -> &mut Item {
        &mut self.slots[self.selected_slot]
    }

    #[inline]
    pub fn get_slot(&self, idx: usize) -> Option<&Item> {
        if idx < self.slots.len() && !self.slots[idx].is_empty() {
            Some(&self.slots[idx])
        } else {
            None
        }
    }

    #[inline]
    pub fn select_slot(&mut self, slot: usize) {
        if slot < 10 {
            self.selected_slot = slot;
        }
    }

    #[inline]
    pub fn select_next_slot(&mut self) {
        self.selected_slot = (self.selected_slot + 1) % 10;
    }

    #[inline]
    pub fn select_prev_slot(&mut self) {
        self.selected_slot = if self.selected_slot == 0 {
            9
        } else {
            self.selected_slot - 1
        };
    }

    /// Attempts to add an item to the inventory, stacking with existing items first,
    /// then occupying empty slots. Returns any leftover item if inventory is full.
    pub fn add_item(&mut self, mut item: Item, max_stack: i32) -> Option<Item> {
        if item.is_empty() {
            return None;
        }

        // 1. Stack into existing slots with same item ID
        for slot in &mut self.slots {
            if slot.id == item.id && slot.stack < max_stack {
                let space = max_stack - slot.stack;
                let add = space.min(item.stack);
                slot.stack += add;
                item.stack -= add;
                if item.stack <= 0 {
                    return None;
                }
            }
        }

        // 2. Occupy first empty slot
        for slot in &mut self.slots {
            if slot.is_empty() {
                let placed_stack = item.stack.min(max_stack);
                *slot = Item {
                    id: item.id,
                    stack: placed_stack,
                    prefix: item.prefix,
                    favorite: item.favorite,
                };
                item.stack -= placed_stack;
                if item.stack <= 0 {
                    return None;
                }
            }
        }

        // Return leftover if inventory is completely full
        Some(item)
    }

    /// Counts total units of `id` across inventory and ammo slots.
    pub fn count_item(&self, id: terraria_core::prelude::ItemId) -> i32 {
        let mut total = 0;
        for slot in &self.slots {
            if slot.id == id {
                total += slot.stack;
            }
        }
        for slot in &self.ammo {
            if slot.id == id {
                total += slot.stack;
            }
        }
        total
    }

    /// Checks if inventory contains at least `count` units of `id`.
    pub fn has_item(&self, id: terraria_core::prelude::ItemId, count: i32) -> bool {
        let mut total = 0;
        for slot in &self.slots {
            if slot.id == id {
                total += slot.stack;
                if total >= count {
                    return true;
                }
            }
        }
        false
    }

    /// Consumes `count` units of `id` from inventory slots. Returns true on success.
    pub fn consume_item(&mut self, id: terraria_core::prelude::ItemId, mut count: i32) -> bool {
        if !self.has_item(id, count) {
            return false;
        }

        for slot in &mut self.slots {
            if slot.id == id {
                let take = slot.stack.min(count);
                slot.stack -= take;
                count -= take;
                if slot.stack <= 0 {
                    slot.clear();
                }
                if count <= 0 {
                    break;
                }
            }
        }
        true
    }

    /// Returns the defense rating provided by an individual armor piece.
    pub fn get_piece_defense(item_id: terraria_core::prelude::ItemId) -> i32 {
        match item_id.0 {
            89 => 1,  // Copper Helmet
            80 => 2,  // Copper Chainmail
            76 => 1,  // Copper Greaves
            90 => 2,  // Iron Helmet
            81 => 3,  // Iron Chainmail
            77 => 2,  // Iron Greaves
            91 => 3,  // Silver Helmet
            82 => 4,  // Silver Chainmail
            78 => 3,  // Silver Greaves
            92 => 4,  // Gold Helmet
            83 => 5,  // Gold Chainmail
            79 => 4,  // Gold Greaves
            727 => 1, // Wood Helmet
            728 => 1, // Wood Breastplate
            729 => 0, // Wood Greaves
            123 => 5, // Meteor Helmet
            124 => 6, // Meteor Suit
            125 => 5, // Meteor Leggings
            100 => 5, // Shadow Helmet
            101 => 7, // Shadow Scalemail
            102 => 6, // Shadow Greaves
            792 => 6, // Crimson Helmet
            793 => 7, // Crimson Scalemail
            794 => 6, // Crimson Greaves
            228 => 5, // Jungle Hat
            229 => 6, // Jungle Shirt
            230 => 6, // Jungle Pants
            151 => 6, // Necro Helmet
            152 => 7, // Necro Breastplate
            153 => 6, // Necro Greaves
            _ => 0,
        }
    }

    /// Checks if a full matching armor set is equipped, returning the SetBonus and bonus defense.
    pub fn set_bonus(&self) -> Option<(SetBonus, i32)> {
        let h = self.armor[0].id.0;
        let b = self.armor[1].id.0;
        let l = self.armor[2].id.0;
        if h == 89 && b == 80 && l == 76 {
            Some((SetBonus::Copper, 2))
        } else if h == 90 && b == 81 && l == 77 {
            Some((SetBonus::Iron, 2))
        } else if h == 91 && b == 82 && l == 78 {
            Some((SetBonus::Silver, 3))
        } else if h == 92 && b == 83 && l == 79 {
            Some((SetBonus::Gold, 3))
        } else if h == 727 && b == 728 && l == 729 {
            Some((SetBonus::Wood, 1))
        } else if h == 123 && b == 124 && l == 125 {
            Some((SetBonus::Meteor, 0)) // Meteor set bonus: Space Gun costs 0 mana!
        } else if h == 100 && b == 101 && l == 102 {
            Some((SetBonus::Shadow, 0)) // Shadow set bonus: +15% move speed & shadow trail
        } else if h == 792 && b == 793 && l == 794 {
            Some((SetBonus::Crimson, 0)) // Crimson set bonus: greatly accelerated life regen
        } else if h == 228 && b == 229 && l == 230 {
            Some((SetBonus::Jungle, 0)) // Jungle set bonus: -16% mana usage
        } else if h == 151 && b == 152 && l == 153 {
            Some((SetBonus::Necro, 0)) // Necro set bonus: 20% chance not to consume ammo
        } else {
            None
        }
    }

    /// Checks if Meteor Armor set is active so Space Gun uses zero mana.
    #[inline]
    pub fn space_gun_free_mana(&self) -> bool {
        matches!(self.set_bonus(), Some((SetBonus::Meteor, _)))
    }

    /// Calculates comprehensive equipment bonuses across equipped armor and accessories.
    pub fn get_equipment_stat_modifiers(&self) -> EquipmentStatModifiers {
        let mut mods = EquipmentStatModifiers::default();

        // 1. Individual piece bonuses
        for piece in &self.armor {
            match piece.id.0 {
                123..=125 => {
                    mods.magic_damage_mult += 0.09; // +9% magic damage per Meteor piece (+27% total)
                }
                100..=102 => {
                    mods.melee_speed_mult += 0.07; // +7% melee speed per Shadow piece (+21% total)
                }
                792..=794 => {
                    mods.all_damage_mult += 0.06; // +6% damage per Crimson piece (+18% total)
                }
                228 => {
                    mods.max_mana_bonus += 40; // Jungle Hat +40 mana, +6% magic crit
                    mods.magic_crit_bonus += 6.0;
                }
                229 => {
                    mods.max_mana_bonus += 20; // Jungle Shirt +20 mana, +6% magic damage
                    mods.magic_damage_mult += 0.06;
                }
                230 => {
                    mods.max_mana_bonus += 20; // Jungle Pants +20 mana, +6% magic crit
                    mods.magic_crit_bonus += 6.0;
                }
                151..=153 => {
                    mods.ranged_damage_mult += 0.05; // +5% ranged damage per Necro piece (+15% total)
                }
                _ => {}
            }
        }

        // 2. Set bonuses
        if let Some((set, _)) = self.set_bonus() {
            match set {
                SetBonus::Meteor => {
                    mods.space_gun_zero_mana = true;
                }
                SetBonus::Shadow => {
                    mods.movement_speed_mult += 0.15; // +15% movement speed
                    mods.has_shadow_trail = true;
                }
                SetBonus::Crimson => {
                    mods.rapid_health_regen = true;
                }
                SetBonus::Jungle => {
                    mods.mana_cost_mult -= 0.16; // -16% mana cost
                }
                SetBonus::Necro => {
                    mods.ammo_conservation_chance = 0.20; // 20% chance not to consume ammo
                }
                _ => {}
            }
        }

        mods
    }

    /// Total defense score from equipped armor pieces plus set bonus.
    pub fn total_defense(&self) -> i32 {
        let piece_def = Self::get_piece_defense(self.armor[0].id)
            + Self::get_piece_defense(self.armor[1].id)
            + Self::get_piece_defense(self.armor[2].id);
        let bonus_def = self.set_bonus().map(|(_, b)| b).unwrap_or(0);
        piece_def + bonus_def
    }

    /// Checks whether an accessory is currently equipped in any accessory slot.
    pub fn has_accessory(&self, id: terraria_core::prelude::ItemId) -> bool {
        self.accessories.iter().any(|a| a.id == id && !a.is_empty())
    }

    /// Quick Stacks matching inventory items into the target chest item array.
    pub fn quick_stack_into(&mut self, chest_items: &mut [Item], max_stack: i32) -> u32 {
        let mut stacked_count = 0;
        // Don't quick stack from hotbar (slots 0..10)
        for inv_slot in &mut self.slots[10..] {
            if inv_slot.is_empty() {
                continue;
            }
            // Check if chest contains matching item
            for chest_slot in chest_items.iter_mut() {
                if chest_slot.id == inv_slot.id && chest_slot.stack < max_stack {
                    let space = max_stack - chest_slot.stack;
                    let add = space.min(inv_slot.stack);
                    chest_slot.stack += add;
                    inv_slot.stack -= add;
                    stacked_count += add as u32;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
        }
        stacked_count
    }

    /// Loots all items from target chest into inventory slots.
    pub fn loot_all_from(&mut self, chest_items: &mut [Item], max_stack: i32) -> u32 {
        let mut looted = 0;
        for chest_slot in chest_items.iter_mut() {
            if chest_slot.is_empty() {
                continue;
            }
            let item_to_take = *chest_slot;
            if let Some(leftover) = self.add_item(item_to_take, max_stack) {
                let taken = item_to_take.stack - leftover.stack;
                chest_slot.stack = leftover.stack;
                looted += taken as u32;
            } else {
                looted += item_to_take.stack as u32;
                chest_slot.clear();
            }
        }
        looted
    }

    /// Deposits non-hotbar inventory items into target chest.
    pub fn deposit_all_into(&mut self, chest_items: &mut [Item], max_stack: i32) -> u32 {
        let mut deposited = 0;
        for inv_slot in &mut self.slots[10..] {
            if inv_slot.is_empty() {
                continue;
            }
            // Try stacking first
            for chest_slot in chest_items.iter_mut() {
                if chest_slot.id == inv_slot.id && chest_slot.stack < max_stack {
                    let space = max_stack - chest_slot.stack;
                    let add = space.min(inv_slot.stack);
                    chest_slot.stack += add;
                    inv_slot.stack -= add;
                    deposited += add as u32;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
            if inv_slot.is_empty() {
                continue;
            }
            // Empty slot in chest
            for chest_slot in chest_items.iter_mut() {
                if chest_slot.is_empty() {
                    *chest_slot = *inv_slot;
                    deposited += inv_slot.stack as u32;
                    inv_slot.clear();
                    break;
                }
            }
        }
        deposited
    }

    /// Calculates total coin wealth in copper value across coin slots, inventory, and piggy bank.
    pub fn total_copper_wealth(&self) -> i64 {
        let mut total: i64 = 0;
        let mut add_item_coins = |item: &Item| match item.id.0 {
            71 => total += item.stack as i64,             // Copper Coin
            72 => total += item.stack as i64 * 100,       // Silver Coin
            73 => total += item.stack as i64 * 10_000,    // Gold Coin
            74 => total += item.stack as i64 * 1_000_000, // Platinum Coin
            _ => {}
        };

        for c in &self.coins {
            add_item_coins(c);
        }
        for s in &self.slots {
            add_item_coins(s);
        }
        for b in &self.bank {
            add_item_coins(b);
        }
        total
    }

    /// Adds coins to the dedicated coin slots, automatically consolidating denominations:
    /// 100 Copper -> 1 Silver, 100 Silver -> 1 Gold, 100 Gold -> 1 Platinum.
    pub fn add_coins(&mut self, copper_amount: i64) {
        if copper_amount <= 0 {
            return;
        }
        let current = self.total_copper_wealth();
        let new_total = current + copper_amount;
        self.rebuild_coins(new_total);
    }

    /// Deducts `copper_amount` from player coin wealth. Returns `true` if sufficient funds existed.
    pub fn deduct_coins(&mut self, copper_amount: i64) -> bool {
        if copper_amount < 0 {
            return false;
        }
        let current = self.total_copper_wealth();
        if current < copper_amount {
            return false;
        }
        let remaining = current - copper_amount;
        self.rebuild_coins(remaining);
        true
    }

    fn rebuild_coins(&mut self, mut copper_total: i64) {
        for c in &mut self.coins {
            c.clear();
        }
        for s in &mut self.slots {
            if matches!(s.id.0, 71..=74) {
                s.clear();
            }
        }
        for b in &mut self.bank {
            if matches!(b.id.0, 71..=74) {
                b.clear();
            }
        }

        let platinum = (copper_total / 1_000_000).min(999) as i32;
        copper_total %= 1_000_000;

        let gold = (copper_total / 10_000) as i32;
        copper_total %= 10_000;

        let silver = (copper_total / 100) as i32;
        let copper = (copper_total % 100) as i32;

        if copper > 0 {
            self.coins[0] = Item::new(terraria_core::prelude::ItemId(71), copper);
        }
        if silver > 0 {
            self.coins[1] = Item::new(terraria_core::prelude::ItemId(72), silver);
        }
        if gold > 0 {
            self.coins[2] = Item::new(terraria_core::prelude::ItemId(73), gold);
        }
        if platinum > 0 {
            self.coins[3] = Item::new(terraria_core::prelude::ItemId(74), platinum);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::ItemId;

    #[test]
    fn test_inventory_default_empty() {
        let inv = Inventory::new();
        assert_eq!(inv.slots.len(), INVENTORY_SIZE);
        assert!(inv.active_item().is_empty());
        assert_eq!(inv.coins.len(), COIN_SLOTS);
        assert_eq!(inv.ammo.len(), AMMO_SLOTS);
        assert!(inv.trash.is_empty());
        assert_eq!(inv.selected_slot, 0);
    }

    #[test]
    fn test_inventory_active_item_mut() {
        let mut inv = Inventory::new();
        inv.selected_slot = 4;
        let active = inv.active_item_mut();
        *active = Item::new(ItemId(1), 99);

        assert_eq!(inv.active_item().id, ItemId(1));
        assert_eq!(inv.active_item().stack, 99);
        assert_eq!(inv.slots[4].id, ItemId(1));
    }

    #[test]
    fn test_armor_defense_and_set_bonuses() {
        let mut inv = Inventory::new();
        assert_eq!(inv.total_defense(), 0);

        // Equip Iron Armor (Head 90: 2, Chest 81: 3, Legs 77: 2) -> 7 + 2 set bonus = 9
        inv.armor[0] = Item::new(ItemId(90), 1);
        inv.armor[1] = Item::new(ItemId(81), 1);
        inv.armor[2] = Item::new(ItemId(77), 1);

        assert_eq!(inv.set_bonus(), Some((SetBonus::Iron, 2)));
        assert_eq!(inv.total_defense(), 9);

        // Equip Hermes Boots & Cloud in a Bottle
        inv.accessories[0] = Item::new(ItemId(54), 1); // Hermes Boots
        inv.accessories[1] = Item::new(ItemId(53), 1); // Cloud in a Bottle

        assert!(inv.has_accessory(ItemId(54)));
        assert!(inv.has_accessory(ItemId(53)));
        assert!(!inv.has_accessory(ItemId(49)));
    }

    #[test]
    fn test_advanced_armor_sets_and_bonuses() {
        let mut inv = Inventory::new();

        // 1. Meteor Armor Set
        inv.armor[0] = Item::new(ItemId(123), 1); // Helmet (5 def)
        inv.armor[1] = Item::new(ItemId(124), 1); // Suit (6 def)
        inv.armor[2] = Item::new(ItemId(125), 1); // Leggings (5 def)
        assert_eq!(inv.total_defense(), 16);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Meteor, 0)));
        assert!(inv.space_gun_free_mana());
        let meteor_mods = inv.get_equipment_stat_modifiers();
        assert!(meteor_mods.space_gun_zero_mana);
        assert!((meteor_mods.magic_damage_mult - 1.27).abs() < 0.001);

        // 2. Jungle Armor Set
        inv.armor[0] = Item::new(ItemId(228), 1); // Jungle Hat (5 def)
        inv.armor[1] = Item::new(ItemId(229), 1); // Jungle Shirt (6 def)
        inv.armor[2] = Item::new(ItemId(230), 1); // Jungle Pants (6 def)
        assert_eq!(inv.total_defense(), 17);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Jungle, 0)));
        let jungle_mods = inv.get_equipment_stat_modifiers();
        assert_eq!(jungle_mods.max_mana_bonus, 80);
        assert!((jungle_mods.mana_cost_mult - 0.84).abs() < 0.001);
        assert_eq!(jungle_mods.magic_crit_bonus, 12.0);

        // 3. Shadow Armor Set
        inv.armor[0] = Item::new(ItemId(100), 1); // Shadow Helmet (5 def)
        inv.armor[1] = Item::new(ItemId(101), 1); // Shadow Scalemail (7 def)
        inv.armor[2] = Item::new(ItemId(102), 1); // Shadow Greaves (6 def)
        assert_eq!(inv.total_defense(), 18);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Shadow, 0)));
        let shadow_mods = inv.get_equipment_stat_modifiers();
        assert!(shadow_mods.has_shadow_trail);
        assert!((shadow_mods.movement_speed_mult - 1.15).abs() < 0.001);

        // 4. Crimson Armor Set
        inv.armor[0] = Item::new(ItemId(792), 1); // Crimson Helmet (6 def)
        inv.armor[1] = Item::new(ItemId(793), 1); // Crimson Scalemail (7 def)
        inv.armor[2] = Item::new(ItemId(794), 1); // Crimson Greaves (6 def)
        assert_eq!(inv.total_defense(), 19);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Crimson, 0)));
        let crimson_mods = inv.get_equipment_stat_modifiers();
        assert!(crimson_mods.rapid_health_regen);

        // 5. Necro Armor Set
        inv.armor[0] = Item::new(ItemId(151), 1); // Necro Helmet (6 def)
        inv.armor[1] = Item::new(ItemId(152), 1); // Necro Breastplate (7 def)
        inv.armor[2] = Item::new(ItemId(153), 1); // Necro Greaves (6 def)
        assert_eq!(inv.total_defense(), 19);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Necro, 0)));
        let necro_mods = inv.get_equipment_stat_modifiers();
        assert_eq!(necro_mods.ammo_conservation_chance, 0.20);
    }

    #[test]
    fn test_chest_storage_loot_and_deposit() {
        let mut inv = Inventory::new();
        let mut chest = [Item::EMPTY; 40];

        // Put some items in chest
        chest[0] = Item::new(ItemId(2), 50); // 50 Dirt
        chest[1] = Item::new(ItemId(3), 25); // 25 Stone

        // Loot All
        let looted = inv.loot_all_from(&mut chest, 999);
        assert_eq!(looted, 75);
        assert!(chest[0].is_empty());
        assert!(chest[1].is_empty());
        assert_eq!(inv.count_item(ItemId(2)), 50);
        assert_eq!(inv.count_item(ItemId(3)), 25);

        // Move dirt to slot 15 (non-hotbar)
        inv.slots[15] = Item::new(ItemId(2), 50);
        inv.slots[0].clear(); // Clear from hotbar if any

        // Deposit All
        let deposited = inv.deposit_all_into(&mut chest, 999);
        assert!(deposited >= 50);
        assert!(inv.slots[15].is_empty());
        assert_eq!(chest[0].id.0, 2);
    }

    #[test]
    fn test_coin_accumulation_and_deduction() {
        let mut inv = Inventory::new();
        assert_eq!(inv.total_copper_wealth(), 0);

        // Add 50 copper
        inv.add_coins(50);
        assert_eq!(inv.total_copper_wealth(), 50);
        assert_eq!(inv.coins[0].id.0, 71);
        assert_eq!(inv.coins[0].stack, 50);

        // Add 60 copper -> total 110 copper -> 1 silver + 10 copper
        inv.add_coins(60);
        assert_eq!(inv.total_copper_wealth(), 110);
        assert_eq!(inv.coins[0].stack, 10);
        assert_eq!(inv.coins[1].id.0, 72);
        assert_eq!(inv.coins[1].stack, 1);

        // Add 9900 copper (99 silver) -> total 10010 copper -> 1 gold + 10 copper
        inv.add_coins(9900);
        assert_eq!(inv.total_copper_wealth(), 10010);
        assert_eq!(inv.coins[0].stack, 10);
        assert_eq!(inv.coins[1].stack, 0);
        assert_eq!(inv.coins[2].id.0, 73);
        assert_eq!(inv.coins[2].stack, 1);

        // Deduct 5000 copper (50 silver) -> remaining 5010 copper -> 50 silver + 10 copper
        let success = inv.deduct_coins(5000);
        assert!(success);
        assert_eq!(inv.total_copper_wealth(), 5010);
        assert_eq!(inv.coins[1].stack, 50);
        assert_eq!(inv.coins[0].stack, 10);

        // Deduct more than available -> should fail without altering funds
        let fail = inv.deduct_coins(6000);
        assert!(!fail);
        assert_eq!(inv.total_copper_wealth(), 5010);
    }
}
