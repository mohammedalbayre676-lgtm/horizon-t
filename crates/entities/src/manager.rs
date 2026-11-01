//! Entity manager storing dense collections of NPCs, projectiles, and dropped items.

use glam::Vec2;
use terraria_core::prelude::{EntityId, WorldPos};
use terraria_items::prelude::{Inventory, Item};
use terraria_physics::prelude::CollisionSolver;
use terraria_world::prelude::{TileRegistry, WorldMap};
use crate::dropped_item::DroppedItem;
use crate::npc::Npc;
use crate::projectile::Projectile;

pub struct EntityManager {
    pub npcs: Vec<Npc>,
    pub projectiles: Vec<Projectile>,
    pub items: Vec<DroppedItem>,
    next_id: u32,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            npcs: Vec::with_capacity(200),
            projectiles: Vec::with_capacity(1000),
            items: Vec::with_capacity(400),
            next_id: 1,
        }
    }

    pub fn next_entity_id(&mut self) -> EntityId {
        let id = self.next_id;
        self.next_id += 1;
        EntityId(id)
    }

    /// Spawns a dropped item entity with gentle ejection velocity.
    pub fn spawn_dropped_item(&mut self, item: Item, pos: WorldPos, velocity: Vec2) {
        let id = self.next_entity_id();
        let mut entity = DroppedItem::new(id, item, pos);
        entity.body.velocity = velocity;
        self.items.push(entity);
    }

    /// Ticks entities, solves physics/gravity, simulates item magnetism, and collects pickups into player inventory.
    pub fn update(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        player_pos: WorldPos,
        player_inv: &mut Inventory,
        max_stack: i32,
    ) {
        // 1. Update NPCs
        for npc in &mut self.npcs {
            if !npc.active { continue; }
            CollisionSolver::step(&mut npc.body, world, registry);
        }

        // 2. Update Projectiles
        for proj in &mut self.projectiles {
            if !proj.active { continue; }
            CollisionSolver::step(&mut proj.body, world, registry);
            if proj.lifetime_ticks > 0 {
                proj.lifetime_ticks -= 1;
            } else {
                proj.active = false;
            }
        }

        // 3. Update Dropped Items & Magnetism
        let player_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);

        for item in &mut self.items {
            if !item.active { continue; }

            // Step tile physics and gravity
            CollisionSolver::step(&mut item.body, world, registry);

            if item.pickup_delay_ticks > 0 {
                item.pickup_delay_ticks -= 1;
                continue;
            }

            let item_center = item.body.center();
            let delta = player_center - item_center;
            let dist = delta.length();

            // Magnetic attraction range (3 tiles = 48 px)
            if dist < 48.0 && dist > 1.0 {
                let dir = delta / dist;
                item.body.velocity += dir * 0.8;
                item.body.velocity = item.body.velocity.clamp_length_max(8.0);
            }

            // Pickup collision (within 20 px)
            if dist < 22.0 {
                let leftover = player_inv.add_item(item.item, max_stack);
                match leftover {
                    Some(left) => {
                        item.item = left;
                    }
                    None => {
                        item.active = false;
                    }
                }
            }
        }

        // Cleanup dead entities
        self.npcs.retain(|n| n.active);
        self.projectiles.retain(|p| p.active);
        self.items.retain(|i| i.active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::ItemId;

    #[test]
    fn test_dropped_item_magnetic_pickup() {
        let world = WorldMap::new(10, 10);
        let registry = TileRegistry::new();
        let mut manager = EntityManager::new();
        let mut inv = Inventory::new();

        let drop_pos = WorldPos::new(100.0, 100.0);
        let player_pos = WorldPos::new(110.0, 100.0); // 10 px away (inside pickup range)

        manager.spawn_dropped_item(Item::new(ItemId::DIRT_BLOCK, 5), drop_pos, Vec2::ZERO);
        assert_eq!(manager.items.len(), 1);

        // Immediate pickup delay is 30 ticks
        manager.items[0].pickup_delay_ticks = 0;

        // Update manager
        manager.update(&world, &registry, player_pos, &mut inv, 9999);

        // Item should be collected into player inventory
        assert_eq!(inv.has_item(ItemId::DIRT_BLOCK, 5), true);
        assert_eq!(manager.items.len(), 0);
    }
}
