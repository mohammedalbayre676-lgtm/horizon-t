//! Entity manager storing dense collections of NPCs, projectiles, and dropped items.

use terraria_core::prelude::EntityId;
use terraria_world::prelude::{TileRegistry, WorldMap};
use terraria_physics::prelude::CollisionSolver;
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

    pub fn update(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        // Update NPCs
        for npc in &mut self.npcs {
            if !npc.active { continue; }
            CollisionSolver::step(&mut npc.body, world, registry);
        }

        // Update Projectiles
        for proj in &mut self.projectiles {
            if !proj.active { continue; }
            CollisionSolver::step(&mut proj.body, world, registry);
            if proj.lifetime_ticks > 0 {
                proj.lifetime_ticks -= 1;
            } else {
                proj.active = false;
            }
        }

        // Update Items
        for item in &mut self.items {
            if !item.active { continue; }
            CollisionSolver::step(&mut item.body, world, registry);
            if item.pickup_delay_ticks > 0 {
                item.pickup_delay_ticks -= 1;
            }
        }

        // Cleanup dead entities
        self.npcs.retain(|n| n.active);
        self.projectiles.retain(|p| p.active);
        self.items.retain(|i| i.active);
    }
}
