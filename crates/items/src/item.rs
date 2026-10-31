//! Item instance representation with stack counts and prefixes.

use serde::{Deserialize, Serialize};
use terraria_core::prelude::ItemId;

/// Vanilla item instance held in inventories, dropped in world, or equipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub stack: i32,
    pub prefix: u8,
    pub favorite: bool,
}

impl Item {
    pub const EMPTY: Self = Self {
        id: ItemId::NONE,
        stack: 0,
        prefix: 0,
        favorite: false,
    };

    pub fn new(id: ItemId, stack: i32) -> Self {
        Self {
            id,
            stack,
            prefix: 0,
            favorite: false,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.id == ItemId::NONE || self.stack <= 0
    }

    #[inline]
    pub fn clear(&mut self) {
        *self = Self::EMPTY;
    }
}
