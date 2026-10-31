//! Terraria item system: items, inventories, registries, prefixes, and use behavior.

pub mod inventory;
pub mod item;
pub mod registry;

pub mod prelude {
    pub use crate::inventory::Inventory;
    pub use crate::item::Item;
    pub use crate::registry::{ItemDefinition, ItemRegistry};
}
