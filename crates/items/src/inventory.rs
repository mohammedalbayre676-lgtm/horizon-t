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
