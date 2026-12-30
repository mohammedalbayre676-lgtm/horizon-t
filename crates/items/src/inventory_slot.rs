//! Stable inventory slot ordering and checked item transfers.
use crate::equipment;
use crate::inventory::{
    Inventory, ACCESSORY_SLOTS, AMMO_SLOTS, ARMOR_SLOTS, COIN_SLOTS, INVENTORY_SIZE,
};
use crate::item::Item;
use crate::registry::ItemRegistry;

pub const BASIC_SLOT_COUNT: usize = INVENTORY_SIZE + COIN_SLOTS + AMMO_SLOTS;
const ACCESSORY_START: usize = BASIC_SLOT_COUNT + ARMOR_SLOTS;
const VANITY_START: usize = ACCESSORY_START + ACCESSORY_SLOTS;
pub const SLOT_COUNT: usize = VANITY_START + ARMOR_SLOTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventorySlot {
    Pack(usize),
    Coin(usize),
    Ammo(usize),
    Armor(usize),
    Accessory(usize),
    Vanity(usize),
}

impl InventorySlot {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..INVENTORY_SIZE)
            .map(Self::Pack)
            .chain((0..COIN_SLOTS).map(Self::Coin))
            .chain((0..AMMO_SLOTS).map(Self::Ammo))
            .chain((0..ARMOR_SLOTS).map(Self::Armor))
            .chain((0..ACCESSORY_SLOTS).map(Self::Accessory))
            .chain((0..ARMOR_SLOTS).map(Self::Vanity))
    }

    pub fn from_index(index: u8) -> Option<Self> {
        Self::all().nth(usize::from(index))
    }

    pub fn index(self) -> u8 {
        let index = match self {
            Self::Pack(i) => i,
            Self::Coin(i) => INVENTORY_SIZE + i,
            Self::Ammo(i) => INVENTORY_SIZE + COIN_SLOTS + i,
            Self::Armor(i) => BASIC_SLOT_COUNT + i,
            Self::Accessory(i) => ACCESSORY_START + i,
            Self::Vanity(i) => VANITY_START + i,
        };
        index as u8
    }

    pub fn get(self, inventory: &Inventory) -> Item {
        match self {
            Self::Pack(i) => inventory.slots[i],
            Self::Coin(i) => inventory.coins[i],
            Self::Ammo(i) => inventory.ammo[i],
            Self::Armor(i) => inventory.armor[i],
            Self::Accessory(i) => inventory.accessories[i],
            Self::Vanity(i) => inventory.vanity_armor[i],
        }
    }

    pub fn set(self, inventory: &mut Inventory, item: Item) {
        let cell = match self {
            Self::Pack(i) => &mut inventory.slots[i],
            Self::Coin(i) => &mut inventory.coins[i],
            Self::Ammo(i) => &mut inventory.ammo[i],
            Self::Armor(i) => &mut inventory.armor[i],
            Self::Accessory(i) => &mut inventory.accessories[i],
            Self::Vanity(i) => &mut inventory.vanity_armor[i],
        };
        *cell = item;
    }

    pub fn transfer_to(
        self,
        destination: Self,
        inventory: &mut Inventory,
        registry: &ItemRegistry,
        expected: (Item, Item),
        difficulty: u8,
    ) -> bool {
        let source = self.get(inventory);
        let target = destination.get(inventory);
        if self == destination
            || source.is_empty()
            || (source, target) != expected
            || !destination.accepts(inventory, self, source, difficulty)
        {
            return false;
        }
        let (remaining, placed) = if source.id == target.id && source.prefix == target.prefix {
            let limit = registry.get(source.id).map_or(1, |def| def.max_stack);
            if limit <= 1 || target.stack >= limit {
                return false;
            }
            let moved = source.stack.min(limit - target.stack);
            let remaining = if moved == source.stack {
                Item::EMPTY
            } else {
                Item {
                    stack: source.stack - moved,
                    ..source
                }
            };
            (
                remaining,
                Item {
                    stack: target.stack + moved,
                    favorite: source.favorite || target.favorite,
                    ..target
                },
            )
        } else {
            if !self.accepts(inventory, destination, target, difficulty) {
                return false;
            }
            (target, source)
        };
        self.set(inventory, remaining);
        destination.set(inventory, placed);
        true
    }

    fn accepts(self, inventory: &Inventory, origin: Self, item: Item, difficulty: u8) -> bool {
        if item.is_empty() {
            return true;
        }
        match self {
            Self::Pack(_) => true,
            Self::Coin(_) => Inventory::is_coin(item.id),
            Self::Ammo(_) => Inventory::is_ammo(item.id),
            Self::Armor(index) | Self::Vanity(index) => {
                item.stack == 1 && equipment::armor_slot(item.id) == Some(index)
            }
            Self::Accessory(index) => {
                item.stack == 1
                    && equipment::is_accessory(item.id)
                    && index < inventory.active_accessory_slots(difficulty)
                    && !inventory.accessories.iter().enumerate().any(|(i, worn)| {
                        i != index
                            && Self::Accessory(i) != origin
                            && worn.id == item.id
                            && !worn.is_empty()
                    })
            }
        }
    }
}
