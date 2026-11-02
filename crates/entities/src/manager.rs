//! Entity manager storing dense collections of NPCs, projectiles, and dropped items.

use crate::dropped_item::DroppedItem;
use crate::npc::Npc;
use crate::projectile::Projectile;
use glam::Vec2;
use terraria_core::prelude::{EntityId, WorldPos};
use terraria_items::prelude::{Inventory, Item};
use terraria_physics::prelude::CollisionSolver;
use terraria_world::prelude::{TileRegistry, WorldMap};

pub struct EntityManager {
    pub npcs: Vec<Npc>,
    pub projectiles: Vec<Projectile>,
    pub items: Vec<DroppedItem>,
    pub is_daytime: bool,
    next_id: u32,
}

impl Default for EntityManager {
    fn default() -> Self {
        Self::new()
    }
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            npcs: Vec::with_capacity(200),
            projectiles: Vec::with_capacity(1000),
            items: Vec::with_capacity(400),
            is_daytime: true,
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

    /// Spawns a Green Slime into the world.
    pub fn spawn_green_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let npc = Npc::new_green_slime(id, pos);
        self.npcs.push(npc);
        id
    }

    /// Spawns a Blue Slime into the world.
    pub fn spawn_blue_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let npc = Npc::new_blue_slime(id, pos);
        self.npcs.push(npc);
        id
    }

    /// Spawns a Zombie into the world.
    pub fn spawn_zombie(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let npc = Npc::new_zombie(id, pos);
        self.npcs.push(npc);
        id
    }

    /// Spawns a Demon Eye into the world.
    pub fn spawn_demon_eye(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let npc = Npc::new_demon_eye(id, pos);
        self.npcs.push(npc);
        id
    }

    /// Spawns a Wooden Arrow projectile.
    pub fn spawn_arrow(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_arrow(id, owner_id, pos, velocity, damage, knockback);
        self.projectiles.push(proj);
        id
    }

    /// Spawns a Shuriken projectile.
    pub fn spawn_shuriken(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_shuriken(id, owner_id, pos, velocity, damage, knockback);
        self.projectiles.push(proj);
        id
    }

    /// Spawns a Laser (Space Gun projectile).
    pub fn spawn_laser(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_laser(id, owner_id, pos, velocity, damage, knockback);
        self.projectiles.push(proj);
        id
    }

    /// Spawns a Water Bolt projectile.
    pub fn spawn_water_bolt(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_water_bolt(id, owner_id, pos, velocity, damage, knockback);
        self.projectiles.push(proj);
        id
    }

    /// Spawns a Vilethorn projectile.
    pub fn spawn_vilethorn(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_vilethorn(id, owner_id, pos, velocity, damage, knockback);
        self.projectiles.push(proj);
        id
    }

    /// Spawns a Magic Missile projectile.
    pub fn spawn_magic_missile(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        target_cursor: Option<Vec2>,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_magic_missile(id, owner_id, pos, velocity, damage, knockback, target_cursor);
        self.projectiles.push(proj);
        id
    }

    /// Spawns a Gem Bolt projectile.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_gem_bolt(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        proj_type: terraria_core::prelude::ProjectileId,
        penetrations: i32,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_gem_bolt(id, owner_id, pos, velocity, damage, knockback, proj_type, penetrations);
        self.projectiles.push(proj);
        id
    }

    /// Spawns the Eye of Cthulhu boss.
    pub fn spawn_eye_of_cthulhu(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let boss = Npc::new_eye_of_cthulhu(id, pos);
        self.npcs.push(boss);
        id
    }

    /// Spawns a Servant of Cthulhu minion.
    pub fn spawn_servant_of_cthulhu(&mut self, pos: WorldPos, velocity: Vec2) -> EntityId {
        let id = self.next_entity_id();
        let servant = Npc::new_servant_of_cthulhu(id, pos, velocity);
        self.npcs.push(servant);
        id
    }

    /// Spawns a Skeleton into the world.
    pub fn spawn_skeleton(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let npc = Npc::new_skeleton(id, pos);
        self.npcs.push(npc);
        id
    }

    /// Spawns a Cave Bat into the world.
    pub fn spawn_cave_bat(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let npc = Npc::new_cave_bat(id, pos);
        self.npcs.push(npc);
        id
    }

    /// Spawns a multi-segment Giant Worm (Head + body segments + Tail).
    pub fn spawn_giant_worm(&mut self, pos: WorldPos, num_body_segments: usize) -> Vec<EntityId> {
        let mut ids = Vec::new();
        let head_id = self.next_entity_id();
        let head = Npc::new_giant_worm_head(head_id, pos);
        self.npcs.push(head);
        ids.push(head_id);

        for i in 0..num_body_segments {
            let b_id = self.next_entity_id();
            let b_pos = WorldPos::new(pos.x() - (i + 1) as f32 * 16.0, pos.y());
            let mut body = Npc::new_giant_worm_body(b_id, b_pos);
            body.leader_pos = Some(pos);
            self.npcs.push(body);
            ids.push(b_id);
        }

        let tail_id = self.next_entity_id();
        let t_pos = WorldPos::new(pos.x() - (num_body_segments + 1) as f32 * 16.0, pos.y());
        let mut tail = Npc::new_giant_worm_tail(tail_id, t_pos);
        tail.leader_pos = Some(pos);
        self.npcs.push(tail);
        ids.push(tail_id);

        ids
    }

    /// Spawns the Guide into the world.
    pub fn spawn_guide(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_guide(id, pos));
        id
    }

    /// Spawns the Merchant into the world.
    pub fn spawn_merchant(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_merchant(id, pos));
        id
    }

    /// Spawns the Nurse into the world.
    pub fn spawn_nurse(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_nurse(id, pos));
        id
    }

    /// Spawns the Demolitionist into the world.
    pub fn spawn_demolitionist(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_demolitionist(id, pos));
        id
    }

    /// Spawns the Old Man at the Dungeon entrance.
    pub fn spawn_old_man(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_old_man(id, pos));
        id
    }

    /// Spawns the Clothier NPC.
    pub fn spawn_clothier(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_clothier(id, pos));
        id
    }

    /// Spawns Skeletron (Head + Left Hand + Right Hand).
    pub fn spawn_skeletron(&mut self, head_pos: WorldPos) -> (EntityId, EntityId, EntityId) {
        let head_id = self.next_entity_id();
        self.npcs.push(Npc::new_skeletron_head(head_id, head_pos));

        let left_id = self.next_entity_id();
        let left_pos = WorldPos::new(head_pos.x() - 100.0, head_pos.y() + 40.0);
        self.npcs.push(Npc::new_skeletron_hand(left_id, left_pos, true));

        let right_id = self.next_entity_id();
        let right_pos = WorldPos::new(head_pos.x() + 100.0, head_pos.y() + 40.0);
        self.npcs.push(Npc::new_skeletron_hand(right_id, right_pos, false));

        (head_id, left_id, right_id)
    }

    /// Spawns a Dungeon Guardian.
    pub fn spawn_dungeon_guardian(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_dungeon_guardian(id, pos));
        id
    }

    /// Spawns an Angry Bones inside the Dungeon.
    pub fn spawn_angry_bones(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_angry_bones(id, pos));
        id
    }

    /// Spawns a Dark Caster inside the Dungeon.
    pub fn spawn_dark_caster(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_dark_caster(id, pos));
        id
    }

    /// Spawns a Cursed Skull inside the Dungeon.
    pub fn spawn_cursed_skull(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_cursed_skull(id, pos));
        id
    }

    /// Spawns a Grappling Hook projectile.
    pub fn spawn_grappling_hook(
        &mut self,
        owner_id: EntityId,
        pos: WorldPos,
        dir: Vec2,
        proj_type: terraria_core::prelude::ProjectileId,
    ) -> EntityId {
        let id = self.next_entity_id();
        let proj = Projectile::new_grappling_hook(id, owner_id, pos, dir, proj_type);
        self.projectiles.push(proj);
        id
    }

    /// Retracts or clears active hooks for a given owner.
    pub fn retract_hooks(&mut self, owner_id: EntityId) {
        for proj in &mut self.projectiles {
            if proj.owner_id == owner_id && proj.hook_state != crate::projectile::HookState::None {
                proj.hook_state = crate::projectile::HookState::Retracting;
            }
        }
    }

    /// Returns references to all latched grappling hooks for `owner_id`.
    pub fn get_latched_hooks(&self, owner_id: EntityId) -> Vec<&Projectile> {
        self.projectiles
            .iter()
            .filter(|p| {
                p.owner_id == owner_id
                    && matches!(p.hook_state, crate::projectile::HookState::Latched { .. })
                    && p.active
            })
            .collect()
    }

    /// Spawns natural monsters according to day/night and surface/underground rules.
    pub fn check_spawns(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        player_pos: WorldPos,
        is_daytime: bool,
        tick_number: u64,
    ) {
        self.check_spawns_layer(world, registry, player_pos, is_daytime, tick_number, 250);
    }

    /// Spawns natural monsters with custom surface_layer threshold.
    pub fn check_spawns_layer(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        player_pos: WorldPos,
        is_daytime: bool,
        tick_number: u64,
        surface_layer: i32,
    ) {
        // Only run spawn checks every 120 ticks (2 seconds)
        if !tick_number.is_multiple_of(120) {
            return;
        }

        let active_count = self.npcs.iter().filter(|n| n.active).count();
        if active_count >= 8 {
            return;
        }

        // Search 30 to 50 tiles to the left or right of player
        let p_tile = player_pos.to_tile_pos();
        let side = if (tick_number / 120).is_multiple_of(2) { 1 } else { -1 };
        let offset_x = side * (30 + ((tick_number / 17) % 20) as i32);
        let spawn_tx = (p_tile.x + offset_x).clamp(10, world.width_tiles as i32 - 10);

        let is_underground = p_tile.y >= surface_layer;

        // Find ground tile
        for ty in (p_tile.y - 15)..=(p_tile.y + 25) {
            let pos = terraria_core::prelude::TilePos::new(spawn_tx, ty);
            let ground_pos = terraria_core::prelude::TilePos::new(spawn_tx, ty + 1);
            let above_pos = terraria_core::prelude::TilePos::new(spawn_tx, ty - 1);

            let is_ground_solid = world.get_tile(ground_pos).is_some_and(|t| {
                t.is_active()
                    && registry
                        .get(terraria_core::prelude::TileId::new(t.tile_id))
                        .is_some_and(|p| p.solid)
            });
            let is_air = world.get_tile(pos).is_none_or(|t| !t.is_active());
            let is_above_air = world.get_tile(above_pos).is_none_or(|t| !t.is_active());

            if is_ground_solid && is_air && is_above_air {
                let spawn_world_pos = WorldPos::new(
                    spawn_tx as f32 * terraria_core::prelude::TILE_SIZE,
                    ty as f32 * terraria_core::prelude::TILE_SIZE,
                );

                if is_underground {
                    let is_dungeon = world.get_tile(ground_pos).is_some_and(|t| {
                        let id = t.tile_id;
                        id == terraria_core::prelude::TileId::BLUE_DUNGEON_BRICK.0
                            || id == terraria_core::prelude::TileId::GREEN_DUNGEON_BRICK.0
                            || id == terraria_core::prelude::TileId::PINK_DUNGEON_BRICK.0
                    }) || world.get_tile(pos).is_some_and(|t| {
                        let w = t.wall_id;
                        w == terraria_core::prelude::WallId::BLUE_DUNGEON_WALL.0
                            || w == terraria_core::prelude::WallId::GREEN_DUNGEON_WALL.0
                            || w == terraria_core::prelude::WallId::PINK_DUNGEON_WALL.0
                    });

                    if is_dungeon {
                        if tick_number.is_multiple_of(3) {
                            self.spawn_angry_bones(spawn_world_pos);
                        } else if tick_number.is_multiple_of(2) {
                            self.spawn_dark_caster(spawn_world_pos);
                        } else {
                            self.spawn_cursed_skull(spawn_world_pos);
                        }
                    } else if tick_number.is_multiple_of(3) {
                        self.spawn_skeleton(spawn_world_pos);
                    } else if tick_number.is_multiple_of(2) {
                        self.spawn_cave_bat(spawn_world_pos);
                    } else {
                        self.spawn_giant_worm(spawn_world_pos, 6);
                    }
                } else if is_daytime {
                    // Surface Day: Slimes
                    if tick_number.is_multiple_of(3) {
                        self.spawn_blue_slime(spawn_world_pos);
                    } else {
                        self.spawn_green_slime(spawn_world_pos);
                    }
                } else if tick_number.is_multiple_of(2) {
                    // Surface Night: Demon Eyes & Zombies
                    self.spawn_demon_eye(WorldPos::new(
                        spawn_world_pos.x(),
                        spawn_world_pos.y() - 100.0,
                    ));
                } else {
                    self.spawn_zombie(spawn_world_pos);
                }
                break;
            }
        }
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
        // 1. Update NPCs AI & Physics
        let mut new_spawns = Vec::new();
        let npc_count = self.npcs.len();
        for i in 0..npc_count {
            if !self.npcs[i].active {
                continue;
            }
            // Propagate leader positions for worm body/tail segments
            if (self.npcs[i].npc_type.0 == 11 || self.npcs[i].npc_type.0 == 12) && i > 0 {
                self.npcs[i].leader_pos = Some(self.npcs[i - 1].body.position);
            }
            self.npcs[i].update_ai_with_context(player_pos, self.is_daytime, world, registry);
            CollisionSolver::step(&mut self.npcs[i].body, world, registry);
            for spawn in self.npcs[i].pending_spawns.drain(..) {
                new_spawns.push(spawn);
            }
        }

        for (spawn_id, pos, vel) in new_spawns {
            if spawn_id.0 == 5 {
                self.spawn_servant_of_cthulhu(pos, vel);
            }
        }

        // Clean up distant dead NPCs (keep active ones)
        self.npcs.retain(|n| n.active || n.hp > 0);

        // 2. Update Projectiles
        for proj in &mut self.projectiles {
            if !proj.active {
                continue;
            }
            proj.step_with_owner(world, registry, Some(player_pos));
        }
        self.projectiles.retain(|p| p.active);

        // 3. Update Dropped Items & Magnetism
        let player_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);

        for item in &mut self.items {
            if !item.active {
                continue;
            }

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
        assert!(inv.has_item(ItemId::DIRT_BLOCK, 5));
        assert_eq!(manager.items.len(), 0);
    }

    #[test]
    fn test_spawn_underground_enemies_and_grappling_hook() {
        let mut manager = EntityManager::new();

        let skel_id = manager.spawn_skeleton(WorldPos::new(100.0, 100.0));
        assert_eq!(skel_id.0, 1);
        assert_eq!(manager.npcs[0].npc_type.0, 21);

        let bat_id = manager.spawn_cave_bat(WorldPos::new(120.0, 100.0));
        assert_eq!(bat_id.0, 2);
        assert_eq!(manager.npcs[1].npc_type.0, 49);

        let worm_ids = manager.spawn_giant_worm(WorldPos::new(150.0, 100.0), 4);
        // Head + 4 body + tail = 6 segments
        assert_eq!(worm_ids.len(), 6);
        assert_eq!(manager.npcs[2].npc_type.0, 10); // Head
        assert_eq!(manager.npcs[3].npc_type.0, 11); // Body 1
        assert_eq!(manager.npcs[7].npc_type.0, 12); // Tail

        // Grappling Hook spawn and query
        let hook_id = manager.spawn_grappling_hook(
            EntityId(99),
            WorldPos::new(200.0, 200.0),
            Vec2::new(1.0, 0.0),
            terraria_core::prelude::ProjectileId::HOOK,
        );
        assert_eq!(hook_id.0, 9);
        assert_eq!(manager.projectiles.len(), 1);

        // Manually set to latched
        manager.projectiles[0].hook_state = crate::projectile::HookState::Latched { tx: 15, ty: 12 };
        let latched = manager.get_latched_hooks(EntityId(99));
        assert_eq!(latched.len(), 1);

        // Retract hooks
        manager.retract_hooks(EntityId(99));
        assert_eq!(
            manager.projectiles[0].hook_state,
            crate::projectile::HookState::Retracting
        );
    }

    #[test]
    fn test_spawn_skeletron_and_dungeon_entities() {
        let mut manager = EntityManager::new();

        let (head_id, left_id, right_id) = manager.spawn_skeletron(WorldPos::new(500.0, 300.0));
        assert_eq!(head_id.0, 1);
        assert_eq!(left_id.0, 2);
        assert_eq!(right_id.0, 3);
        assert_eq!(manager.npcs.len(), 3);
        assert_eq!(manager.npcs[0].npc_type.0, 35); // Head
        assert_eq!(manager.npcs[1].npc_type.0, 36); // Left hand
        assert_eq!(manager.npcs[2].npc_type.0, 36); // Right hand

        let guardian_id = manager.spawn_dungeon_guardian(WorldPos::new(500.0, 500.0));
        assert_eq!(guardian_id.0, 4);
        assert_eq!(manager.npcs[3].npc_type.0, 68);
        assert_eq!(manager.npcs[3].defense, 9999);
        assert_eq!(manager.npcs[3].damage, 9000);

        let _bones_id = manager.spawn_angry_bones(WorldPos::new(600.0, 500.0));
        assert_eq!(manager.npcs[4].npc_type.0, 31);
        let _caster_id = manager.spawn_dark_caster(WorldPos::new(650.0, 500.0));
        assert_eq!(manager.npcs[5].npc_type.0, 34);
        let _skull_id = manager.spawn_cursed_skull(WorldPos::new(700.0, 500.0));
        assert_eq!(manager.npcs[6].npc_type.0, 32);
        let _clothier_id = manager.spawn_clothier(WorldPos::new(750.0, 500.0));
        assert_eq!(manager.npcs[7].npc_type.0, 38);
        assert!(manager.npcs[7].town_npc);
    }
}
