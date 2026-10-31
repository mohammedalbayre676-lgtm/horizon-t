//! Terraria entity systems: NPCs, projectiles, drops, and entity lifecycle.

pub mod dropped_item;
pub mod manager;
pub mod npc;
pub mod projectile;

pub mod prelude {
    pub use crate::dropped_item::DroppedItem;
    pub use crate::manager::EntityManager;
    pub use crate::npc::Npc;
    pub use crate::projectile::Projectile;
}
