//! Terraria item system: items, inventories, registries, prefixes, and use behavior.

pub mod inventory;
pub mod item;
pub mod registry;
pub mod shop;

pub mod prelude {
    pub use crate::inventory::{EquipmentStatModifiers, Inventory, SetBonus};
    pub use crate::item::Item;
    pub use crate::registry::{ItemDefinition, ItemRegistry};
    pub use crate::shop::{
        buy_shop_item, calculate_sell_value, get_npc_shop_inventory, guide_dialogue_pool,
        nurse_heal_cost, nurse_heal_player, sell_item_from_slot, NursePricingParams, ShopItem,
    };
}
