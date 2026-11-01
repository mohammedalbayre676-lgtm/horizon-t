//! Standard Terraria player inventory (50 inventory + 4 coins + 4 ammo + trash).

use serde::{Deserialize, Serialize};
use crate::item::Item;

pub const INVENTORY_SIZE: usize = 50;
pub const HOTBAR_SIZE: usize = 10;
pub const COIN_SLOTS: usize = 4;
pub const AMMO_SLOTS: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    #[serde(with = "serde_slots")]
    pub slots: [Item; INVENTORY_SIZE],
    pub coins: [Item; COIN_SLOTS],
    pub ammo: [Item; AMMO_SLOTS],
    pub trash: Item,
    pub selected_slot: usize,
}

mod serde_slots {
    use super::*;
    use serde::{Deserializer, Serializer, de::SeqAccess, de::Visitor};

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
                for i in 0..INVENTORY_SIZE {
                    if let Some(item) = seq.next_element()? {
                        arr[i] = item;
                    }
                }
                Ok(arr)
            }
        }

        deserializer.deserialize_seq(ItemArrayVisitor)
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: [Item::EMPTY; INVENTORY_SIZE],
            coins: [Item::EMPTY; COIN_SLOTS],
            ammo: [Item::EMPTY; AMMO_SLOTS],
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
        self.selected_slot = if self.selected_slot == 0 { 9 } else { self.selected_slot - 1 };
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
}
