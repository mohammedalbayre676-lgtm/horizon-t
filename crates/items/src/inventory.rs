//! Standard Terraria player inventory (50 inventory + 4 coins + 4 ammo + trash).

use serde::{Deserialize, Serialize};
use crate::item::Item;

pub const INVENTORY_SIZE: usize = 50;
pub const HOTBAR_SIZE: usize = 10;
pub const COIN_SLOTS: usize = 4;
pub const AMMO_SLOTS: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: [Item; INVENTORY_SIZE],
    pub coins: [Item; COIN_SLOTS],
    pub ammo: [Item; AMMO_SLOTS],
    pub trash: Item,
    pub selected_slot: usize,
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
