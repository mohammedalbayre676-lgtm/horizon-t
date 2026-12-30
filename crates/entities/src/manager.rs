//! Entity manager storing dense collections of NPCs, projectiles, and dropped items.

use crate::dropped_item::DroppedItem;
use crate::king_slime::NPC_SPIKED_SLIME;
use crate::npc::Npc;
use crate::projectile::Projectile;
use crate::queen_bee::{NPC_BEE, NPC_BEE_SMALL};
use crate::underworld::NPC_BURNING_SPHERE;
use crate::wall_of_flesh::NPC_LEECH_HEAD;
use glam::Vec2;
use terraria_core::prelude::{EntityId, NpcId, TilePos, WorldPos, TILE_SIZE};
use terraria_items::prelude::{Inventory, Item};
use terraria_physics::prelude::CollisionSolver;
use terraria_world::prelude::{TileRegistry, WorldMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupEffect {
    Health(i32),
    Mana(i32),
}

impl PickupEffect {
    pub fn from_item(item: Item) -> Option<Self> {
        match item.id.0 {
            58 => Some(Self::Health(item.stack.saturating_mul(20))),
            184 => Some(Self::Mana(item.stack.saturating_mul(100))),
            _ => None,
        }
    }
}

/// Maximum number of active [`GorePiece`] particles retained by [`EntityManager`].
pub const MAX_GORE_PIECES: usize = 128;

/// Physical gore debris piece spawned when an NPC is defeated.
#[derive(Debug, Clone)]
pub struct GorePiece {
    /// World-space pixel center of this gore piece.
    pub pos: WorldPos,
    /// Velocity in pixels per simulation tick.
    pub vel: Vec2,
    /// Current angular orientation in radians.
    pub rotation: f32,
    /// Angular spin velocity in radians per simulation tick.
    pub rot_vel: f32,
    /// Canonical-inspired gore sprite identifier.
    pub gore_id: u16,
    /// Remaining lifetime in simulation ticks (fades out over the final 60 ticks).
    pub life_ticks: u16,
    /// RGBA tint and fade alpha (`[r, g, b, a]`).
    pub color: [u8; 4],
}

pub struct EntityManager {
    pub npcs: Vec<Npc>,
    pub projectiles: Vec<Projectile>,
    pub items: Vec<DroppedItem>,
    /// Active physics-driven gore debris pieces (capped at 128).
    pub gores: Vec<GorePiece>,
    pub is_daytime: bool,
    pub blood_moon: bool,
    pub goblin_army: bool,
    pub downed_goblins: bool,
    pub saved_goblin: bool,
    pub world_rock_layer: f32,
    pub status_messages: Vec<(String, u32)>,
    /// World game mode: 0 Classic, 1 Expert, 2 Master, 3 Journey (unscaled).
    pub game_mode: u8,
    pub crimson: bool,
    pub for_the_worthy: bool,
    pub celebration_world: bool,
    pub constant_world: bool,
    pub remix_world: bool,
    pub hard_mode: bool,
    pub difficulty_factor: Option<f32>,
    pub skyblock_flight: bool,
    pub world_surface: f32,
    pub spawn_seed: u64,
    /// Player Luck scalar in `[-1.0, 1.0]` applied to catalog NPC drop rolls.
    pub player_luck: f32,
    pub pickup_effects: Vec<PickupEffect>,
    pub pending_roars: Vec<WorldPos>,
    pub(crate) offscreen_despawn_ticks: std::collections::HashMap<EntityId, u16>,
    spawn_streak_ticks: u64,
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
            gores: Vec::with_capacity(MAX_GORE_PIECES),
            is_daytime: true,
            blood_moon: false,
            goblin_army: false,
            downed_goblins: false,
            saved_goblin: false,
            world_rock_layer: 500.0,
            status_messages: Vec::new(),
            game_mode: 0,
            crimson: false,
            world_surface: 250.0,
            spawn_seed: 0,
            player_luck: 0.0,
            for_the_worthy: false,
            celebration_world: false,
            constant_world: false,
            remix_world: false,
            hard_mode: false,
            difficulty_factor: None,
            skyblock_flight: false,
            pickup_effects: Vec::new(),
            pending_roars: Vec::new(),
            offscreen_despawn_ticks: std::collections::HashMap::new(),
            spawn_streak_ticks: 0,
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

    /// Spawns `count` physical gore pieces for a defeated NPC at `pos`, capping total active
    /// pieces in `self.gores` at [`MAX_GORE_PIECES`] (`128`).
    pub fn spawn_npc_gore(&mut self, npc_type: NpcId, pos: WorldPos, count: usize) {
        if count == 0 {
            return;
        }
        let (base_gore_id, base_color) = gore_style_for_npc(npc_type);
        let pos_seed =
            (u64::from(pos.x().to_bits()) << 32) ^ u64::from(pos.y().to_bits()) ^ self.spawn_seed;
        for i in 0..count {
            if self.gores.len() >= MAX_GORE_PIECES {
                self.gores.remove(0);
            }
            let seed = terraria_items::loot::mix_seed(
                pos_seed
                    ^ (npc_type.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ ((i as u64)
                        .wrapping_add(1)
                        .wrapping_mul(0xBF58_476D_1CE4_E5B9))
                    ^ (self.gores.len() as u64),
            );
            let u0 = ((seed & 0xFFFF) as f32) / 65535.0;
            let u1 = (((seed >> 16) & 0xFFFF) as f32) / 65535.0;
            let u2 = (((seed >> 32) & 0xFFFF) as f32) / 65535.0;
            let u3 = ((seed >> 48) & 0xFFFF) as u16;

            let vx = (u0 * 2.0 - 1.0) * 3.8;
            let vy = -1.6 - u1 * 3.8;
            let rot_vel = (u2 * 2.0 - 1.0) * 0.24;
            let life_ticks = 180 + (u3 % 91);
            let gore_id = base_gore_id.saturating_add((i % 4) as u16);

            self.gores.push(GorePiece {
                pos,
                vel: Vec2::new(vx, vy),
                rotation: u2 * std::f32::consts::TAU,
                rot_vel,
                gore_id,
                life_ticks,
                color: base_color,
            });
        }
    }

    /// Advances all active [`GorePiece`] particles by one tick: gravity, tile bounce, spin,
    /// fade-out alpha over the final 60 ticks, and expiry cleanup.
    pub fn step_gores(&mut self, world: &WorldMap) {
        const GORE_GRAVITY: f32 = 0.22;
        const GORE_MAX_FALL: f32 = 10.0;
        const FADE_TICKS: u16 = 60;

        for gore in &mut self.gores {
            if gore.life_ticks == 0 {
                continue;
            }
            gore.life_ticks -= 1;

            // Gravity
            gore.vel.y = (gore.vel.y + GORE_GRAVITY).min(GORE_MAX_FALL);

            // Horizontal travel and solid-wall bounce
            let next_x = gore.pos.x() + gore.vel.x;
            let cur_ty = (gore.pos.y() / TILE_SIZE).floor() as i32;
            let next_tx = (next_x / TILE_SIZE).floor() as i32;
            let hit_x = world
                .get_tile(TilePos::new(next_tx, cur_ty))
                .is_some_and(|t| t.is_solid());
            if hit_x {
                gore.vel.x = -gore.vel.x * 0.5;
                gore.rot_vel = -gore.rot_vel * 0.7;
            } else {
                gore.pos.0.x = next_x;
            }

            // Vertical travel and floor/ceiling bounce
            let next_y = gore.pos.y() + gore.vel.y;
            let cur_tx = (gore.pos.x() / TILE_SIZE).floor() as i32;
            let next_ty = (next_y / TILE_SIZE).floor() as i32;
            let hit_y = world
                .get_tile(TilePos::new(cur_tx, next_ty))
                .is_some_and(|t| t.is_solid());
            if hit_y {
                if gore.vel.y > 0.0 {
                    gore.pos.0.y = (next_ty as f32) * TILE_SIZE - 0.1;
                    if gore.vel.y > 1.2 {
                        gore.vel.y = -gore.vel.y * 0.45;
                    } else {
                        gore.vel.y = 0.0;
                    }
                    gore.vel.x *= 0.82;
                    gore.rot_vel *= 0.80;
                    if gore.vel.x.abs() < 0.05 {
                        gore.vel.x = 0.0;
                    }
                    if gore.rot_vel.abs() < 0.01 {
                        gore.rot_vel = 0.0;
                    }
                } else {
                    gore.vel.y = -gore.vel.y * 0.35;
                }
            } else {
                gore.pos.0.y = next_y;
                gore.vel.x *= 0.99;
            }

            // Spin and ground roll
            gore.rotation += gore.rot_vel;
            if gore.vel.y == 0.0 && gore.vel.x.abs() > 0.05 {
                gore.rotation += gore.vel.x * 0.06;
            }

            // Fade-out alpha during final 60 ticks
            if gore.life_ticks < FADE_TICKS {
                gore.color[3] =
                    ((u32::from(gore.life_ticks) * 255) / u32::from(FADE_TICKS)).min(255) as u8;
            }
        }

        self.gores.retain(|g| g.life_ticks > 0);
    }

    fn push_scaled_ordinary_npc(&mut self, mut npc: Npc) -> EntityId {
        let id = npc.id;
        self.scale_ordinary_enemy(&mut npc);
        self.npcs.push(npc);
        id
    }

    fn spawn_grounded_ordinary_npc(
        &mut self,
        mut npc: Npc,
        ground_top_y: f32,
        world: &WorldMap,
    ) -> Option<EntityId> {
        self.scale_ordinary_enemy(&mut npc);
        npc.body.position.0.y = ground_top_y - npc.body.size.y;
        if crate::evil_variants::can_occupy_free_space(&npc, world) {
            let id = npc.id;
            self.npcs.push(npc);
            Some(id)
        } else {
            None
        }
    }

    fn spawn_airborne_ordinary_npc(&mut self, mut npc: Npc, world: &WorldMap) -> Option<EntityId> {
        self.scale_ordinary_enemy(&mut npc);
        if npc.no_tile_collide || crate::evil_variants::can_occupy_free_space(&npc, world) {
            let id = npc.id;
            self.npcs.push(npc);
            Some(id)
        } else {
            None
        }
    }

    /// Spawns a Green Slime into the world.
    pub fn spawn_green_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_green_slime(id, pos))
    }

    /// Spawns a Blue Slime into the world.
    pub fn spawn_blue_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_blue_slime(id, pos))
    }

    /// Drop an ordinary slime into open air near the player during the event.
    pub fn spawn_rain_slime(
        &mut self,
        world: &WorldMap,
        player: WorldPos,
        roll: u64,
    ) -> Option<EntityId> {
        let bounds = terraria_core::types::AABB::from_pos_size(player.0, Vec2::new(20.0, 42.0));
        if self.npcs.iter().filter(|npc| npc.active).count() >= 200
            || self.occupied_spawn_slots_near(bounds) >= 8.0
        {
            return None;
        }
        let center = WorldPos(player.0 + Vec2::new(10.0, 21.0));
        if world
            .get_tile(center.to_tile_pos())
            .is_some_and(|tile| terraria_world::walls::is_safe_wall(tile.wall_id))
        {
            return None;
        }
        let side = if roll & 1 == 0 { 1.0 } else { -1.0 };
        let distance = 150.0 + ((roll >> 8) % 166) as f32;
        let height = 240.0 + ((roll >> 20) % 84) as f32;
        let id = self.next_entity_id();
        for offset in [side * distance, -side * distance] {
            let point = WorldPos(center.0 + Vec2::new(offset, -height));
            if world.get_tile(point.to_tile_pos()).is_none_or(|tile| {
                tile.liquid_amount > 0 || terraria_world::walls::is_safe_wall(tile.wall_id)
            }) {
                continue;
            }
            let mut slime = if (roll >> 34).is_multiple_of(3) {
                Npc::new_green_slime(id, point)
            } else {
                Npc::new_blue_slime(id, point)
            };
            slime.body.velocity.y = 1.0;
            if self.spawn_airborne_ordinary_npc(slime, world).is_some() {
                return Some(id);
            }
        }
        None
    }

    /// Spawns a Zombie into the world.
    pub fn spawn_zombie(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_zombie(id, pos))
    }

    /// Spawns a Demon Eye into the world.
    pub fn spawn_demon_eye(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_demon_eye(id, pos))
    }

    /// Spawns a Graveyard Moss Zombie (Maggot Zombie, NPC ID 631).
    pub fn spawn_moss_zombie(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_moss_zombie(id, pos))
    }

    /// Spawns a Ghost (NPC ID 316).
    pub fn spawn_ghost(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_ghost(id, pos))
    }

    /// Rolls the Terraria tombstone-break Ghost spawn chance (`12.5%` Classic,
    /// `25%` Expert, `50%` Master) and directs the Ghost toward the breaker.
    pub fn on_tombstone_broken(
        &mut self,
        tile_pos: terraria_core::prelude::TilePos,
        breaker_pos: WorldPos,
        tick_number: u64,
    ) -> Option<EntityId> {
        if self.npcs.iter().filter(|n| n.active).count() >= 200 {
            return None;
        }
        let factor = self.difficulty_factor.unwrap_or(match self.game_mode {
            1 => 2.0,
            2 => 3.0,
            _ => 1.0,
        });
        let denominator = if factor >= 2.5 || self.game_mode == 2 {
            2
        } else if factor >= 1.5 || self.game_mode == 1 {
            4
        } else {
            8
        };
        let roll = terraria_items::loot::mix_seed(
            tick_number ^ self.spawn_seed ^ ((tile_pos.x as u64) << 32) ^ (tile_pos.y as u64),
        );
        if !roll.is_multiple_of(denominator) {
            return None;
        }
        let spawn_pos = WorldPos(tile_pos.to_world_top_left().0 + Vec2::new(-4.0, -28.0));
        let id = self.spawn_ghost(spawn_pos);
        if let Some(ghost) = self.npcs.iter_mut().find(|n| n.id == id) {
            let breaker_center = breaker_pos.0 + Vec2::new(10.0, 21.0);
            let dir = (breaker_center - ghost.body.center()).normalize_or_zero();
            ghost.body.velocity = dir * 2.0;
            ghost.direction = if dir.x >= 0.0 {
                terraria_core::prelude::Direction::Right
            } else {
                terraria_core::prelude::Direction::Left
            };
        }
        Some(id)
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
        let proj = Projectile::new_magic_missile(
            id,
            owner_id,
            pos,
            velocity,
            damage,
            knockback,
            target_cursor,
        );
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
        let proj = Projectile::new_gem_bolt(
            id,
            owner_id,
            pos,
            velocity,
            damage,
            knockback,
            proj_type,
            penetrations,
        );
        self.projectiles.push(proj);
        id
    }

    /// Spawns the Eye of Cthulhu boss.
    pub fn spawn_eye_of_cthulhu(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let mut boss = Npc::new_eye_of_cthulhu(id, pos);
        boss.crimson = self.crimson;
        boss.game_mode = self.game_mode;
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
        self.push_scaled_ordinary_npc(Npc::new_skeleton(id, pos))
    }

    /// Spawns a Cave Bat into the world.
    pub fn spawn_cave_bat(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_cave_bat(id, pos))
    }

    /// Spawns a multi-segment Giant Worm (Head + body segments + Tail).
    pub fn spawn_giant_worm(&mut self, pos: WorldPos, num_body_segments: usize) -> Vec<EntityId> {
        let mut ids = Vec::new();
        let head_id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_giant_worm_head(head_id, pos));
        ids.push(head_id);

        for i in 0..num_body_segments {
            let b_id = self.next_entity_id();
            let b_pos = WorldPos::new(pos.x() - (i + 1) as f32 * 16.0, pos.y());
            let mut body = Npc::new_giant_worm_body(b_id, b_pos);
            body.leader_pos = Some(pos);
            self.push_scaled_ordinary_npc(body);
            ids.push(b_id);
        }

        let tail_id = self.next_entity_id();
        let t_pos = WorldPos::new(pos.x() - (num_body_segments + 1) as f32 * 16.0, pos.y());
        let mut tail = Npc::new_giant_worm_tail(tail_id, t_pos);
        tail.leader_pos = Some(pos);
        self.push_scaled_ordinary_npc(tail);
        ids.push(tail_id);

        self.link_shared_life(&ids);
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

    /// Spawns the Dryad NPC.
    pub fn spawn_dryad(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs.push(Npc::new_dryad(id, pos));
        id
    }

    /// Spawns Skeletron (Head + Left Hand + Right Hand).
    pub fn spawn_skeletron(&mut self, head_pos: WorldPos) -> (EntityId, EntityId, EntityId) {
        let head_id = self.next_entity_id();
        self.npcs.push(Npc::new_skeletron_head(head_id, head_pos));

        let left_id = self.next_entity_id();
        let left_pos = WorldPos::new(head_pos.x() - 100.0, head_pos.y() + 40.0);
        self.npcs
            .push(Npc::new_skeletron_hand(left_id, left_pos, true));

        let right_id = self.next_entity_id();
        let right_pos = WorldPos::new(head_pos.x() + 100.0, head_pos.y() + 40.0);
        self.npcs
            .push(Npc::new_skeletron_hand(right_id, right_pos, false));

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
        self.push_scaled_ordinary_npc(Npc::new_angry_bones(id, pos))
    }

    /// Spawns a Dark Caster inside the Dungeon.
    pub fn spawn_dark_caster(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_dark_caster(id, pos))
    }

    /// Spawns a Cursed Skull inside the Dungeon.
    pub fn spawn_cursed_skull(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_cursed_skull(id, pos))
    }

    // --- Milestone 11 Bosses & Minions ---

    /// Spawns King Slime (NPC ID 50).
    pub fn spawn_king_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let boss = Npc::new_king_slime_for_mode(id, pos, self.game_mode);
        self.npcs.push(boss);
        id
    }

    /// Spawns a Spiked Slime (NPC ID 535).
    pub fn spawn_spiked_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let slime = Npc::new_spiked_slime_for_mode(id, pos, self.game_mode);
        self.push_scaled_ordinary_npc(slime)
    }

    /// Spawns Queen Bee (NPC ID 222).
    pub fn spawn_queen_bee(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let mut boss = Npc::new_queen_bee_for_mode(id, pos, self.game_mode);
        boss.world_surface = self.world_surface;
        self.npcs.push(boss);
        id
    }

    /// Spawns a Bee minion (NPC ID 210 or 211).
    pub fn spawn_bee(&mut self, pos: WorldPos, velocity: Vec2) -> EntityId {
        let id = self.next_entity_id();
        let bee = Npc::new_bee_minion(id, pos, velocity, false);
        self.npcs.push(bee);
        id
    }

    /// Spawns Deerclops (NPC ID 668).
    pub fn spawn_deerclops(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let boss = Npc::new_deerclops_for_mode(id, pos, self.game_mode);
        self.npcs.push(boss);
        id
    }

    // --- Milestone 15 Hardmode & Endgame Boss Summoning Helpers ---

    /// Summons The Twins: Retinazer (125) and Spazmatism (126).
    pub fn summon_twins(&mut self, pos: WorldPos) -> (EntityId, EntityId) {
        let ret_id = self.next_entity_id();
        let spaz_id = self.next_entity_id();
        self.npcs.push(Npc::new_retinazer_for_mode(
            ret_id,
            WorldPos(Vec2::new(pos.0.x - 160.0, pos.0.y - 120.0)),
            self.game_mode,
        ));
        self.npcs.push(Npc::new_spazmatism_for_mode(
            spaz_id,
            WorldPos(Vec2::new(pos.0.x + 160.0, pos.0.y - 120.0)),
            self.game_mode,
        ));
        (ret_id, spaz_id)
    }

    /// Summons The Destroyer (head 134, body 135, tail 136).
    pub fn summon_destroyer(&mut self, pos: WorldPos, body_segments: usize) -> Vec<EntityId> {
        let mut ids = Vec::with_capacity(body_segments + 2);
        let head_id = self.next_entity_id();
        self.npcs.push(Npc::new_destroyer_head_for_mode(
            head_id,
            pos,
            self.game_mode,
        ));
        ids.push(head_id);
        for i in 0..body_segments {
            let body_id = self.next_entity_id();
            let seg_pos = WorldPos(Vec2::new(pos.0.x, pos.0.y + ((i + 1) as f32) * 32.0));
            self.npcs.push(Npc::new_destroyer_body_for_mode(
                body_id,
                seg_pos,
                self.game_mode,
            ));
            ids.push(body_id);
        }
        let tail_id = self.next_entity_id();
        let tail_pos = WorldPos(Vec2::new(
            pos.0.x,
            pos.0.y + ((body_segments + 1) as f32) * 32.0,
        ));
        self.npcs.push(Npc::new_destroyer_tail_for_mode(
            tail_id,
            tail_pos,
            self.game_mode,
        ));
        ids.push(tail_id);
        ids
    }

    /// Summons Skeletron Prime (head 127 and 4 limbs 128..=131).
    pub fn summon_skeletron_prime(&mut self, pos: WorldPos) -> (EntityId, [EntityId; 4]) {
        let head_id = self.next_entity_id();
        self.npcs.push(Npc::new_skeletron_prime_head_for_mode(
            head_id,
            pos,
            self.game_mode,
        ));
        let limb_types = [
            terraria_core::prelude::NpcId(128),
            terraria_core::prelude::NpcId(129),
            terraria_core::prelude::NpcId(130),
            terraria_core::prelude::NpcId(131),
        ];
        let offsets = [
            Vec2::new(-80.0, -40.0),
            Vec2::new(80.0, -40.0),
            Vec2::new(-80.0, 40.0),
            Vec2::new(80.0, 40.0),
        ];
        let mut limb_ids = [EntityId(0); 4];
        for i in 0..4 {
            let lid = self.next_entity_id();
            limb_ids[i] = lid;
            self.npcs.push(Npc::new_prime_limb_for_mode(
                lid,
                limb_types[i],
                head_id,
                WorldPos(pos.0 + offsets[i]),
                self.game_mode,
            ));
        }
        (head_id, limb_ids)
    }

    /// Summons Plantera (262).
    pub fn summon_plantera(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs
            .push(Npc::new_plantera_for_mode(id, pos, self.game_mode));
        id
    }

    /// Summons Golem (body 245, head 246, left fist 247, right fist 248).
    pub fn summon_golem(&mut self, pos: WorldPos) -> (EntityId, EntityId, EntityId, EntityId) {
        let body_id = self.next_entity_id();
        let head_id = self.next_entity_id();
        let left_id = self.next_entity_id();
        let right_id = self.next_entity_id();
        self.npcs
            .push(Npc::new_golem_body_for_mode(body_id, pos, self.game_mode));
        self.npcs.push(Npc::new_golem_head_for_mode(
            head_id,
            body_id,
            WorldPos(Vec2::new(pos.0.x, pos.0.y - 60.0)),
            self.game_mode,
        ));
        self.npcs.push(Npc::new_golem_fist_for_mode(
            left_id,
            true,
            body_id,
            WorldPos(Vec2::new(pos.0.x - 80.0, pos.0.y)),
            self.game_mode,
        ));
        self.npcs.push(Npc::new_golem_fist_for_mode(
            right_id,
            false,
            body_id,
            WorldPos(Vec2::new(pos.0.x + 80.0, pos.0.y)),
            self.game_mode,
        ));
        (body_id, head_id, left_id, right_id)
    }

    /// Summons Duke Fishron (370).
    pub fn summon_duke_fishron(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs
            .push(Npc::new_duke_fishron_for_mode(id, pos, self.game_mode));
        id
    }

    /// Summons Lunatic Cultist (439).
    pub fn summon_lunatic_cultist(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs
            .push(Npc::new_lunatic_cultist_for_mode(id, pos, self.game_mode));
        id
    }

    /// Summons Moon Lord (core 398, head eye 396, left hand 397, right hand 399).
    pub fn summon_moon_lord(&mut self, pos: WorldPos) -> (EntityId, EntityId, EntityId, EntityId) {
        let core_id = self.next_entity_id();
        let head_id = self.next_entity_id();
        let left_id = self.next_entity_id();
        let right_id = self.next_entity_id();
        self.npcs.push(Npc::new_moon_lord_core_for_mode(
            core_id,
            pos,
            self.game_mode,
        ));
        self.npcs.push(Npc::new_moon_lord_eye_for_mode(
            head_id,
            true,
            core_id,
            WorldPos(Vec2::new(pos.0.x, pos.0.y - 120.0)),
            self.game_mode,
        ));
        self.npcs.push(Npc::new_moon_lord_eye_for_mode(
            left_id,
            false,
            core_id,
            WorldPos(Vec2::new(pos.0.x - 180.0, pos.0.y - 40.0)),
            self.game_mode,
        ));
        let mut right_hand = Npc::new_moon_lord_eye_for_mode(
            right_id,
            false,
            core_id,
            WorldPos(Vec2::new(pos.0.x + 180.0, pos.0.y - 40.0)),
            self.game_mode,
        );
        right_hand.npc_type = terraria_core::prelude::NpcId(399);
        self.npcs.push(right_hand);
        (core_id, head_id, left_id, right_id)
    }

    /// Summons Queen Slime (657).
    pub fn summon_queen_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs
            .push(Npc::new_queen_slime(id, pos, self.game_mode));
        id
    }

    /// Spawns a multi-segment Hardmode Space Wyvern (`87` Head + `88..=91` Body + `92` Tail).
    pub fn spawn_wyvern(&mut self, pos: WorldPos) -> Vec<EntityId> {
        let mut ids = Vec::with_capacity(14);
        let head_id = self.next_entity_id();
        let head = Npc::new_wyvern_head_for_mode(head_id, pos, self.game_mode);
        self.npcs.push(head);
        ids.push(head_id);

        let body_pattern = [88, 89, 89, 89, 89, 89, 89, 89, 90, 91, 91, 91];
        let mut prev_id = head_id;
        for (idx, seg_type) in body_pattern.into_iter().enumerate() {
            let seg_id = self.next_entity_id();
            let seg_pos = WorldPos::new(pos.x() - (idx + 1) as f32 * 32.0, pos.y());
            let seg = Npc::new_wyvern_body_for_mode(
                seg_id,
                terraria_core::prelude::NpcId(seg_type),
                prev_id,
                seg_pos,
                self.game_mode,
            );
            self.npcs.push(seg);
            ids.push(seg_id);
            prev_id = seg_id;
        }

        let tail_id = self.next_entity_id();
        let tail_pos = WorldPos::new(pos.x() - 13.0 * 32.0, pos.y());
        let tail = Npc::new_wyvern_tail_for_mode(tail_id, prev_id, tail_pos, self.game_mode);
        self.npcs.push(tail);
        ids.push(tail_id);
        ids
    }

    /// Spawns a Space Harpy (`48`).
    pub fn spawn_harpy(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let harpy = Npc::new_harpy_for_mode(id, pos, self.game_mode);
        self.npcs.push(harpy);
        id
    }

    /// Spawns a standard Hardmode Mimic (`85`) in dormant disguised chest state.
    pub fn spawn_mimic(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let mimic = Npc::new_mimic_for_mode(id, pos, self.game_mode);
        self.npcs.push(mimic);
        id
    }

    /// Spawns a Hardmode Biome Mimic (`473` Corrupt, `474` Crimson, `475` Hallowed).
    pub fn spawn_biome_mimic(
        &mut self,
        mimic_type: terraria_core::prelude::NpcId,
        pos: WorldPos,
    ) -> EntityId {
        let id = self.next_entity_id();
        let mimic = Npc::new_biome_mimic_for_mode(id, mimic_type, pos, self.game_mode);
        self.npcs.push(mimic);
        id
    }

    /// Summons Empress of Light (636).
    pub fn summon_empress_of_light(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.npcs
            .push(Npc::new_empress_of_light(id, pos, self.game_mode));
        id
    }

    /// Summons all 4 Celestial Pillars (Solar 517, Vortex 422, Nebula 507, Stardust 493).
    pub fn summon_lunar_pillars(&mut self, center: WorldPos) -> [EntityId; 4] {
        let pillar_types = [
            terraria_core::prelude::NpcId(517),
            terraria_core::prelude::NpcId(422),
            terraria_core::prelude::NpcId(507),
            terraria_core::prelude::NpcId(493),
        ];
        let offsets = [-1200.0, -400.0, 400.0, 1200.0];
        let mut ids = [EntityId(0); 4];
        for i in 0..4 {
            let id = self.next_entity_id();
            ids[i] = id;
            let mut pillar = Npc::new_lunar_pillar(
                id,
                pillar_types[i],
                WorldPos(Vec2::new(center.0.x + offsets[i], center.0.y)),
                self.game_mode,
            );
            pillar.game_mode = self.game_mode;
            self.npcs.push(pillar);
        }
        ids
    }

    // --- Role 14 Jungle Enemies ---

    /// Spawns a Hornet (NPC ID 42).
    pub fn spawn_hornet(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_hornet_with_variant(id, pos, None, 0))
    }

    /// Spawns a Jungle Slime (NetID -10).
    pub fn spawn_jungle_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_jungle_slime(id, pos))
    }

    /// Spawns a Spiked Jungle Slime (NPC ID 204).
    pub fn spawn_spiked_jungle_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_spiked_jungle_slime(id, pos))
    }

    /// Spawns a Man Eater (NPC ID 43) tethered to an anchor tile.
    pub fn spawn_man_eater(&mut self, pos: WorldPos, anchor: TilePos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_man_eater(id, pos, anchor))
    }

    /// Spawns a Snatcher (NPC ID 56) tethered to an anchor tile.
    pub fn spawn_snatcher(&mut self, pos: WorldPos, anchor: TilePos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_snatcher(id, pos, anchor))
    }

    /// Spawns a Jungle Bat (NPC ID 51).
    pub fn spawn_jungle_bat(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_jungle_bat(id, pos))
    }

    // --- Role 14 Blood Moon Enemies ---

    /// Spawns a Blood Zombie (NPC ID 489).
    pub fn spawn_blood_zombie(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_blood_zombie(id, pos))
    }

    /// Spawns a Drippler (NPC ID 490).
    pub fn spawn_drippler(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_drippler(id, pos))
    }

    /// Spawns The Groom (NPC ID 53).
    pub fn spawn_the_groom(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_the_groom(id, pos))
    }

    /// Spawns The Bride (NPC ID 536).
    pub fn spawn_the_bride(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_the_bride(id, pos))
    }

    // --- Role 14 Goblin Army Enemies ---

    /// Spawns a Goblin Peon (NPC ID 26).
    pub fn spawn_goblin_peon(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_goblin_peon(id, pos))
    }

    /// Spawns a Goblin Thief (NPC ID 27).
    pub fn spawn_goblin_thief(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_goblin_thief(id, pos))
    }

    /// Spawns a Goblin Warrior (NPC ID 28).
    pub fn spawn_goblin_warrior(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_goblin_warrior(id, pos))
    }

    /// Spawns a Goblin Sorcerer (NPC ID 29).
    pub fn spawn_goblin_sorcerer(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_goblin_sorcerer(id, pos))
    }

    /// Spawns a Goblin Archer (NPC ID 111).
    pub fn spawn_goblin_archer(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_goblin_archer(id, pos))
    }

    /// Spawns a Goblin Scout (NPC ID 73).
    pub fn spawn_goblin_scout(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_goblin_scout(id, pos))
    }

    // --- Milestone 12 Wall of Flesh & Underworld ---

    /// Spawns the Wall of Flesh encounter (Mouth + Top Eye + Bottom Eye + initial Hungry).
    /// Returns (Mouth ID, Top Eye ID, Bottom Eye ID).
    pub fn spawn_wall_of_flesh(
        &mut self,
        mouth_pos: WorldPos,
        moving_right: bool,
    ) -> (EntityId, EntityId, EntityId) {
        let mouth_id = self.next_entity_id();
        let mouth =
            Npc::new_wall_of_flesh_for_mode(mouth_id, mouth_pos, moving_right, self.game_mode);
        self.npcs.push(mouth);

        let top_eye_id = self.next_entity_id();
        let top_eye_pos = WorldPos::new(mouth_pos.x(), mouth_pos.y() - 140.0);
        let top_eye = Npc::new_wall_of_flesh_eye(
            top_eye_id,
            mouth_id,
            top_eye_pos,
            true,
            moving_right,
            self.game_mode,
        );
        self.npcs.push(top_eye);

        let bottom_eye_id = self.next_entity_id();
        let bottom_eye_pos = WorldPos::new(mouth_pos.x(), mouth_pos.y() + 140.0);
        let bottom_eye = Npc::new_wall_of_flesh_eye(
            bottom_eye_id,
            mouth_id,
            bottom_eye_pos,
            false,
            moving_right,
            self.game_mode,
        );
        self.npcs.push(bottom_eye);

        // Spawn initial ring of The Hungry around the Wall
        let dir = if moving_right { 1.0 } else { -1.0 };
        for i in 0..8 {
            let angle = (i as f32 / 8.0) * std::f32::consts::TAU;
            let offset = Vec2::new(dir * (20.0 + angle.cos() * 40.0), angle.sin() * 90.0);
            let hungry_id = self.next_entity_id();
            let hungry_pos = WorldPos::new(mouth_pos.x() + offset.x, mouth_pos.y() + offset.y);
            let hungry =
                Npc::new_the_hungry(hungry_id, mouth_id, hungry_pos, offset, self.game_mode);
            self.npcs.push(hungry);
        }

        (mouth_id, top_eye_id, bottom_eye_id)
    }

    /// Spawns a tethered The Hungry (`115`).
    pub fn spawn_the_hungry(&mut self, mouth_id: EntityId, offset: Vec2) -> EntityId {
        let mouth_pos = self
            .npcs
            .iter()
            .find(|n| n.id == mouth_id)
            .map(|n| n.body.position)
            .unwrap_or(WorldPos::new(0.0, 0.0));
        let hungry_pos = WorldPos::new(mouth_pos.x() + offset.x, mouth_pos.y() + offset.y);
        let id = self.next_entity_id();
        let hungry = Npc::new_the_hungry(id, mouth_id, hungry_pos, offset, self.game_mode);
        self.npcs.push(hungry);
        id
    }

    /// Spawns a detached The Hungry (`116`).
    pub fn spawn_the_hungry_detached(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let hungry = Npc::new_the_hungry_detached(id, pos, self.game_mode);
        self.npcs.push(hungry);
        id
    }

    /// Spawns a multi-segment Leech worm (Head + 4 Body segments + Tail).
    pub fn spawn_leech(&mut self, pos: WorldPos, velocity: Vec2) -> Vec<EntityId> {
        let mut ids = Vec::new();
        let head_id = self.next_entity_id();
        let head = Npc::new_leech_head(head_id, pos, velocity, self.game_mode);
        self.npcs.push(head);
        ids.push(head_id);

        for i in 0..4 {
            let b_id = self.next_entity_id();
            let b_pos = WorldPos::new(pos.x() - (i + 1) as f32 * 16.0, pos.y());
            let mut body = Npc::new_leech_body(b_id, b_pos, self.game_mode);
            body.leader_pos = Some(pos);
            self.npcs.push(body);
            ids.push(b_id);
        }

        let tail_id = self.next_entity_id();
        let t_pos = WorldPos::new(pos.x() - 5.0 * 16.0, pos.y());
        let mut tail = Npc::new_leech_tail(tail_id, t_pos, self.game_mode);
        tail.leader_pos = Some(pos);
        self.npcs.push(tail);
        ids.push(tail_id);

        ids
    }

    /// Spawns a Fire Imp (`24`).
    pub fn spawn_fire_imp(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_fire_imp(id, pos))
    }

    /// Spawns a Burning Sphere (`25`).
    pub fn spawn_burning_sphere(&mut self, pos: WorldPos, velocity: Vec2) -> EntityId {
        let id = self.next_entity_id();
        let sphere = Npc::new_burning_sphere(id, pos, velocity);
        self.npcs.push(sphere);
        id
    }

    /// Spawns a Lava Slime (`59`).
    pub fn spawn_lava_slime(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_lava_slime(id, pos))
    }

    /// Spawns a Hellbat (`60`).
    pub fn spawn_hellbat(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_hellbat(id, pos))
    }

    /// Spawns a Demon (`62`).
    pub fn spawn_demon(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_demon(id, pos))
    }

    /// Spawns a Voodoo Demon (`66`).
    pub fn spawn_voodoo_demon(&mut self, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        self.push_scaled_ordinary_npc(Npc::new_voodoo_demon(id, pos))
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
        let scan = terraria_world::biome::scan_biomes(world, player_pos.to_tile_pos());
        self.check_spawns_with_context(
            world,
            registry,
            player_pos,
            tick_number,
            crate::spawn_schedule::SpawnContext {
                biome: scan.primary,
                meteorite: scan.meteorite,
                surface_layer,
                is_daytime,
                recently_active: true,
                shadow_candle: terraria_world::scene_effects::has_shadow_candle(
                    world,
                    WorldPos(player_pos.0 + Vec2::new(10.0, 21.0)).to_tile_pos(),
                ),
            },
        );
    }

    /// The app supplies its cached biome context instead of rescanning every tick.
    pub fn check_spawns_with_context(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        player_pos: WorldPos,
        tick_number: u64,
        context: crate::spawn_schedule::SpawnContext,
    ) {
        if self.npcs.iter().filter(|n| n.active).count() >= 200 {
            return;
        }
        let crate::spawn_schedule::SpawnContext {
            biome,
            meteorite,
            surface_layer,
            is_daytime,
            recently_active,
            shadow_candle,
        } = context;
        // This API receives the ordinary player's top-left world position.
        let player_bounds =
            terraria_core::types::AABB::from_pos_size(player_pos.0, Vec2::new(20.0, 42.0));
        let occupied = self.occupied_spawn_slots_near(player_bounds);
        let p_tile = player_pos.to_tile_pos();
        let center_tile = WorldPos(player_pos.0 + Vec2::new(10.0, 21.0)).to_tile_pos();
        let is_underground = p_tile.y >= surface_layer;
        let ocean = crate::meteor::is_ocean_zone(world, p_tile.x, p_tile.y, surface_layer);
        let in_space = crate::meteor::is_space_layer(p_tile.y, surface_layer);
        let is_graveyard =
            terraria_world::scene_effects::scan_scene_effects(world, center_tile).ecto_mist;
        let town_npcs_near = self.nearby_town_npc_count(player_pos);
        let player_in_dungeon = world.get_tile(center_tile).is_some_and(|t| {
            t.wall_id == terraria_core::prelude::WallId::BLUE_DUNGEON_WALL.0
                || t.wall_id == terraria_core::prelude::WallId::GREEN_DUNGEON_WALL.0
                || t.wall_id == terraria_core::prelude::WallId::PINK_DUNGEON_WALL.0
        });

        let blood_surface = self.blood_moon && !is_daytime && !is_underground;
        let audited_surface = !self.goblin_army
            && !blood_surface
            && !meteorite
            && !self.hard_mode
            && !self.remix_world
            && !is_underground
            && !is_graveyard
            && town_npcs_near == 0
            && matches!(
                biome,
                terraria_world::biome::BiomeType::Corruption
                    | terraria_world::biome::BiomeType::Crimson
            );
        let schedule = if audited_surface {
            crate::spawn_schedule::SpawnSchedule::evil_surface(
                is_daytime,
                self.for_the_worthy,
                occupied,
            )
        } else {
            crate::spawn_schedule::SpawnSchedule::for_context_ext(
                crate::spawn_schedule::ScheduleContext {
                    biome,
                    is_daytime,
                    is_underground,
                    is_dungeon: player_in_dungeon,
                    is_meteorite: meteorite && !ocean && !in_space,
                    is_graveyard,
                    hard_mode: self.hard_mode,
                    worthy: self.for_the_worthy,
                    remix: self.remix_world,
                    town_npcs_near,
                    shadow_candle,
                    occupied,
                },
                blood_surface,
                self.goblin_army,
            )
        };
        if schedule.max_spawns == 0 || occupied >= schedule.max_spawns as f32 {
            self.spawn_streak_ticks = 0;
            return;
        }
        let rate_roll = terraria_items::loot::mix_seed(tick_number ^ self.spawn_seed);
        self.spawn_streak_ticks = self.spawn_streak_ticks.saturating_add(1);
        if !schedule.permits(occupied, rate_roll)
            && self.spawn_streak_ticks < schedule.denominator.saturating_mul(4)
        {
            return;
        }
        self.spawn_streak_ticks = 0;

        // Separate deterministic RNG streams for placement, pool weights, and variants.
        let spawn_roll = terraria_items::loot::mix_seed(rate_roll);
        let pool_roll = terraria_items::loot::mix_seed(spawn_roll ^ 0x504f_4f4c_5f52_4e47);
        let variant_roll = terraria_items::loot::mix_seed(spawn_roll ^ 0x5641_5249_414e_5400);

        // Search 30 to 50 tiles to the left or right of player
        let side = if spawn_roll & 1 == 0 { 1 } else { -1 };
        let offset_x = side * (30 + ((spawn_roll >> 8) % 20) as i32);
        let spawn_tx = (p_tile.x + offset_x).clamp(10, world.width_tiles as i32 - 10);

        if !ocean && !in_space && meteorite {
            let spawn = WorldPos::new(spawn_tx as f32 * 16.0, (player_pos.y() - 100.0).max(0.0));
            if !shadow_candle
                && world
                    .get_tile(spawn.to_tile_pos())
                    .is_some_and(|t| terraria_world::walls::is_safe_wall(t.wall_id))
            {
                return;
            }
            self.spawn_evil_enemy(terraria_core::ids::NpcId::METEOR_HEAD, spawn);
            return;
        }

        let in_underworld = biome == terraria_world::biome::BiomeType::Underworld
            || terraria_world::biome::is_underworld(world, p_tile);
        let mut spawned_any = false;

        // Find ground tile
        for ty in (p_tile.y - 15)..=(p_tile.y + 25) {
            let pos = terraria_core::prelude::TilePos::new(spawn_tx, ty);
            let ground_pos = terraria_core::prelude::TilePos::new(spawn_tx, ty + 1);
            let above_pos = terraria_core::prelude::TilePos::new(spawn_tx, ty - 1);

            let is_ground_solid = world.get_tile(ground_pos).is_some_and(|t| {
                t.is_solid()
                    && !registry
                        .get(terraria_core::prelude::TileId::new(t.tile_id))
                        .is_some_and(|p| p.platform)
            });
            let is_air = world
                .get_tile(pos)
                .is_none_or(|t| !t.is_active() && t.liquid_amount == 0);
            let is_above_air = world
                .get_tile(above_pos)
                .is_none_or(|t| !t.is_active() && t.liquid_amount == 0);

            if is_ground_solid && is_air && is_above_air {
                let spawn_x = spawn_tx as f32 * terraria_core::prelude::TILE_SIZE;
                let ground_top_y = (ty + 1) as f32 * terraria_core::prelude::TILE_SIZE;

                let ground = world
                    .get_tile(ground_pos)
                    .expect("Solid ground was checked");
                let wall = world.get_tile(pos).map_or(0, |t| t.wall_id);
                if !self.goblin_army
                    && !blood_surface
                    && !shadow_candle
                    && terraria_world::walls::is_safe_wall(wall)
                {
                    return;
                }
                let special_ok =
                    self.allows_special_spawns(world, player_pos, recently_active, shadow_candle);
                if self.try_spawn_bound_goblin(world, ground_pos, surface_layer, pool_roll) {
                    spawned_any = true;
                    break;
                }
                if !self.goblin_army
                    && (in_underworld || terraria_world::biome::is_underworld(world, ground_pos))
                {
                    let kind = crate::spawn_schedule::underworld_pool(pool_roll);
                    let id = self.next_entity_id();
                    let mode = self.game_mode;
                    match kind.0 {
                        24 => {
                            self.spawn_grounded_ordinary_npc(
                                Npc::new_fire_imp_for_mode(
                                    id,
                                    WorldPos::new(spawn_x, ground_top_y),
                                    mode,
                                ),
                                ground_top_y,
                                world,
                            );
                        }
                        59 => {
                            self.spawn_grounded_ordinary_npc(
                                Npc::new_lava_slime_for_mode(
                                    id,
                                    WorldPos::new(spawn_x, ground_top_y),
                                    mode,
                                ),
                                ground_top_y,
                                world,
                            );
                        }
                        60 => {
                            self.spawn_airborne_ordinary_npc(
                                Npc::new_hellbat_for_mode(
                                    id,
                                    WorldPos::new(spawn_x, (ground_top_y - 48.0).max(16.0)),
                                    mode,
                                ),
                                world,
                            );
                        }
                        62 => {
                            self.spawn_airborne_ordinary_npc(
                                Npc::new_demon_for_mode(
                                    id,
                                    WorldPos::new(spawn_x, (ground_top_y - 64.0).max(16.0)),
                                    mode,
                                ),
                                world,
                            );
                        }
                        _ => {
                            self.spawn_airborne_ordinary_npc(
                                Npc::new_voodoo_demon_for_mode(
                                    id,
                                    WorldPos::new(spawn_x, (ground_top_y - 64.0).max(16.0)),
                                    mode,
                                ),
                                world,
                            );
                        }
                    }
                    spawned_any = true;
                    break;
                }
                if let Some(npc) = self.m11_spawn_candidate(
                    ground_pos,
                    ground.tile_id,
                    biome,
                    is_underground,
                    is_daytime,
                    pool_roll,
                ) {
                    if npc.body.gravity == 0.0 || npc.no_tile_collide {
                        self.spawn_airborne_ordinary_npc(npc, world);
                    } else {
                        self.spawn_grounded_ordinary_npc(npc, ground_top_y, world);
                    }
                } else if biome == terraria_world::biome::BiomeType::Corruption
                    && special_ok
                    && crate::evil_spawning::devourer_roll(
                        self.remix_world,
                        is_underground,
                        spawn_roll >> 16,
                    )
                {
                    self.spawn_devourer(WorldPos::new(spawn_x, ground_top_y - 22.0));
                } else if let Some(kind) = crate::evil_spawning::evil_ground_pool(
                    ground.tile_id,
                    wall,
                    biome,
                    self.remix_world,
                    pool_roll,
                ) {
                    self.spawn_natural_evil_enemy_grounded(
                        kind,
                        spawn_x,
                        ground_top_y,
                        variant_roll,
                        world,
                    );
                } else if is_underground {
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

                    let id = self.next_entity_id();
                    if is_dungeon {
                        match pool_roll % 10 {
                            0..=5 => {
                                self.spawn_grounded_ordinary_npc(
                                    Npc::new_angry_bones(id, WorldPos::new(spawn_x, ground_top_y)),
                                    ground_top_y,
                                    world,
                                );
                            }
                            6..=7 => {
                                self.spawn_grounded_ordinary_npc(
                                    Npc::new_dark_caster(id, WorldPos::new(spawn_x, ground_top_y)),
                                    ground_top_y,
                                    world,
                                );
                            }
                            _ => {
                                self.spawn_airborne_ordinary_npc(
                                    Npc::new_cursed_skull(
                                        id,
                                        WorldPos::new(spawn_x, ground_top_y - 48.0),
                                    ),
                                    world,
                                );
                            }
                        }
                    } else {
                        match pool_roll % 10 {
                            0..=3 => {
                                self.spawn_grounded_ordinary_npc(
                                    Npc::new_skeleton(id, WorldPos::new(spawn_x, ground_top_y)),
                                    ground_top_y,
                                    world,
                                );
                            }
                            4..=7 => {
                                self.spawn_airborne_ordinary_npc(
                                    Npc::new_cave_bat(
                                        id,
                                        WorldPos::new(spawn_x, ground_top_y - 36.0),
                                    ),
                                    world,
                                );
                            }
                            _ => {
                                if special_ok {
                                    self.spawn_giant_worm(
                                        WorldPos::new(spawn_x, ground_top_y - 22.0),
                                        6,
                                    );
                                } else {
                                    self.spawn_grounded_ordinary_npc(
                                        Npc::new_skeleton(id, WorldPos::new(spawn_x, ground_top_y)),
                                        ground_top_y,
                                        world,
                                    );
                                }
                            }
                        }
                    }
                } else if is_graveyard {
                    let id = self.next_entity_id();
                    match pool_roll % 20 {
                        0..=8 => {
                            self.spawn_grounded_ordinary_npc(
                                Npc::new_moss_zombie(id, WorldPos::new(spawn_x, ground_top_y)),
                                ground_top_y,
                                world,
                            );
                        }
                        9..=14 => {
                            self.spawn_grounded_ordinary_npc(
                                Npc::new_zombie(id, WorldPos::new(spawn_x, ground_top_y)),
                                ground_top_y,
                                world,
                            );
                        }
                        15..=17 => {
                            self.spawn_airborne_ordinary_npc(
                                Npc::new_demon_eye(
                                    id,
                                    WorldPos::new(spawn_x, ground_top_y - 100.0),
                                ),
                                world,
                            );
                        }
                        _ => {
                            self.spawn_airborne_ordinary_npc(
                                Npc::new_ghost(id, WorldPos::new(spawn_x, ground_top_y - 44.0)),
                                world,
                            );
                        }
                    }
                } else if is_daytime {
                    let id = self.next_entity_id();
                    let npc = if pool_roll.is_multiple_of(3) {
                        Npc::new_blue_slime(id, WorldPos::new(spawn_x, ground_top_y))
                    } else {
                        Npc::new_green_slime(id, WorldPos::new(spawn_x, ground_top_y))
                    };
                    self.spawn_grounded_ordinary_npc(npc, ground_top_y, world);
                } else if pool_roll.is_multiple_of(2) {
                    let id = self.next_entity_id();
                    self.spawn_airborne_ordinary_npc(
                        Npc::new_demon_eye(id, WorldPos::new(spawn_x, ground_top_y - 100.0)),
                        world,
                    );
                } else {
                    let id = self.next_entity_id();
                    self.spawn_grounded_ordinary_npc(
                        Npc::new_zombie(id, WorldPos::new(spawn_x, ground_top_y)),
                        ground_top_y,
                        world,
                    );
                }
                spawned_any = true;
                break;
            }
        }

        // Underworld spans large lava lakes with open airspace above them; allow airborne
        // Underworld enemies (Hellbat 60, Demon 62, Voodoo Demon 66) to spawn in clear air
        // when the selected column has no solid ash floor within vertical scan range.
        if !spawned_any && in_underworld && !self.goblin_army {
            let spawn_x = spawn_tx as f32 * terraria_core::prelude::TILE_SIZE;
            for ty in (p_tile.y - 12)..=(p_tile.y + 8) {
                let pos = terraria_core::prelude::TilePos::new(spawn_tx, ty);
                let below = terraria_core::prelude::TilePos::new(spawn_tx, ty + 1);
                let air_ok = world
                    .get_tile(pos)
                    .is_some_and(|t| !t.is_active() && t.liquid_amount == 0)
                    && world
                        .get_tile(below)
                        .is_some_and(|t| !t.is_active() && t.liquid_amount == 0);
                if !air_ok {
                    continue;
                }
                let wall = world.get_tile(pos).map_or(0, |t| t.wall_id);
                if !shadow_candle && terraria_world::walls::is_safe_wall(wall) {
                    return;
                }
                let kind = crate::spawn_schedule::underworld_pool(pool_roll);
                let id = self.next_entity_id();
                let mode = self.game_mode;
                let air_pos = WorldPos::new(spawn_x, ty as f32 * terraria_core::prelude::TILE_SIZE);
                match kind.0 {
                    60 => {
                        self.spawn_airborne_ordinary_npc(
                            Npc::new_hellbat_for_mode(id, air_pos, mode),
                            world,
                        );
                    }
                    62 => {
                        self.spawn_airborne_ordinary_npc(
                            Npc::new_demon_for_mode(id, air_pos, mode),
                            world,
                        );
                    }
                    66 => {
                        self.spawn_airborne_ordinary_npc(
                            Npc::new_voodoo_demon_for_mode(id, air_pos, mode),
                            world,
                        );
                    }
                    _ => {}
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
        self.update_with_targets(
            world,
            registry,
            player_pos,
            &[],
            Some(player_inv),
            max_stack,
            0,
        );
    }

    /// Ticks the host's entities with eligible guests available as combat targets.
    #[allow(clippy::too_many_arguments)]
    pub fn update_with_targets(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        player_pos: WorldPos,
        guest_positions: &[WorldPos],
        mut player_inv: Option<&mut Inventory>,
        max_stack: i32,
        tick: u64,
    ) {
        self.pickup_effects.clear();
        self.pending_roars.clear();
        for (_, ticks) in &mut self.status_messages {
            *ticks = ticks.saturating_sub(1);
        }
        self.status_messages.retain(|(_, ticks)| *ticks > 0);
        self.resolve_shared_life(tick);
        self.resolve_evil_orphans(tick);
        self.resolve_npc_death_loot(tick);
        self.sync_evil_links();
        // 1. Update NPCs AI & Physics
        let mut new_spawns = Vec::new();
        let mut object_drops = Vec::new();
        let npc_count = self.npcs.len();
        for i in 0..npc_count {
            if !self.npcs[i].active {
                continue;
            }
            let npc = &mut self.npcs[i];
            let mut target = player_pos;
            if !npc.friendly && !npc.town_npc {
                let center = npc.body.center() - Vec2::new(10.0, 21.0);
                let mut distance = if player_inv.is_some() {
                    center.distance_squared(player_pos.0)
                } else {
                    f32::INFINITY
                };
                for &guest in guest_positions {
                    let guest_distance = center.distance_squared(guest.0);
                    if guest_distance < distance {
                        target = guest;
                        distance = guest_distance;
                    }
                }
            }
            npc.world_surface = self.world_surface;
            npc.update_ai_with_context(target, self.is_daytime, world, registry);
            self.update_m11_npc_ai(i, target, world);
            self.update_m15_boss_ai(i, target, world);
            if self.blood_moon && self.npcs[i].npc_type.0 == 3 {
                self.npcs[i].bash_closed_door(world, false);
            }
            object_drops.append(&mut self.npcs[i].pending_item_drops);
            if self.npcs[i].no_tile_collide {
                let velocity = self.npcs[i].body.velocity;
                self.npcs[i].body.position.0 += velocity;
            } else {
                CollisionSolver::step(&mut self.npcs[i].body, world, registry);
            }
            self.apply_npc_lava_contact(i, world);
            self.npcs[i].step_sprite_animation();
            let owner_id = self.npcs[i].id;
            for (spawn_id, pos, vel) in self.npcs[i].pending_spawns.drain(..) {
                new_spawns.push((owner_id, spawn_id, pos, vel));
            }
            self.pending_roars.append(&mut self.npcs[i].pending_roars);
        }

        for (item, pos) in object_drops {
            self.spawn_dropped_item(item, pos, Vec2::new(0.0, -2.5));
        }

        for (owner_id, spawn_id, pos, vel) in new_spawns {
            if spawn_id.0 == 5 {
                self.spawn_servant_of_cthulhu(pos, vel);
            } else if spawn_id.0 == 666 && self.npcs.iter().filter(|n| n.active).count() < 200 {
                let id = self.spawn_evil_enemy(spawn_id, pos);
                self.npcs
                    .iter_mut()
                    .find(|n| n.id == id)
                    .unwrap()
                    .body
                    .velocity = vel;
            } else if matches!(spawn_id.0, 16 | 33) {
                let pid = self.next_entity_id();
                let mut proj =
                    Projectile::new(pid, terraria_core::prelude::ProjectileId(27), pos, vel, 20);
                proj.owner_id = owner_id;
                proj.body.size = Vec2::splat(16.0);
                proj.body.gravity = 0.0;
                proj.pass_through_tiles = true;
                proj.lifetime_ticks = 300;
                proj.penetrations = 1;
                self.projectiles.push(proj);
            } else if spawn_id.0 == 55 {
                // Hornet Stinger (55); Queen Bee uses the separate native 719 attack.
                let pid = self.next_entity_id();
                let proj = crate::jungle::new_hornet_stinger(pid, owner_id, pos, vel, 22);
                self.projectiles.push(proj);
            } else if spawn_id == crate::goblin_army::NPC_CHAOS_BALL {
                // Goblin Sorcerer Chaos Ball
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    let id = self.next_entity_id();
                    let cb = Npc::new_chaos_ball(id, pos, vel);
                    self.npcs.push(cb);
                }
            } else if spawn_id.0 == 1 {
                // Goblin Archer Wooden Arrow
                self.spawn_arrow(owner_id, pos, vel, 16, 2.0);
            } else if matches!(spawn_id.0, 96 | 100 | 101 | 102 | 371 | 372 | 462 | 463) {
                let pid = self.next_entity_id();
                let dmg = match spawn_id.0 {
                    462 => 150,
                    463 => 100,
                    372 => 60,
                    371 => 50,
                    102 => 40,
                    101 => 32,
                    96 => 30,
                    _ => 25,
                };
                let mut proj = Projectile::new(
                    pid,
                    terraria_core::prelude::ProjectileId(spawn_id.0),
                    pos,
                    vel,
                    dmg,
                );
                proj.owner_id = owner_id;
                proj.body.size = Vec2::splat(16.0);
                proj.body.gravity = 0.0;
                proj.pass_through_tiles = true;
                proj.lifetime_ticks = 300;
                proj.penetrations = 1;
                self.projectiles.push(proj);
            } else if spawn_id == NPC_SPIKED_SLIME {
                // King Slime minion: Spiked Slime
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    let id = self.next_entity_id();
                    let mut slime = Npc::new_spiked_slime_for_mode(id, pos, self.game_mode);
                    slime.body.velocity = vel;
                    self.npcs.push(slime);
                }
            } else if spawn_id.0 == -1 || spawn_id == terraria_core::ids::NpcId::BLUE_SLIME {
                // King Slime minion: Blue Slime
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    let id = self.spawn_blue_slime(pos);
                    if let Some(slime) = self.npcs.iter_mut().find(|n| n.id == id) {
                        slime.body.velocity = vel;
                    }
                }
            } else if spawn_id == NPC_BEE || spawn_id == NPC_BEE_SMALL {
                // Queen Bee minion: Bee / Small Bee
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    let id = self.next_entity_id();
                    let bee = Npc::new_bee_minion(id, pos, vel, spawn_id == NPC_BEE_SMALL);
                    self.npcs.push(bee);
                }
            } else if matches!(spawn_id.0, 719 | 961 | 962 | 965) {
                let mode = self
                    .npcs
                    .iter()
                    .find(|n| n.id == owner_id)
                    .map_or(self.game_mode, |n| n.game_mode);
                let pid = self.next_entity_id();
                let mut proj = crate::m11_projectiles::new_boss_projectile(
                    pid,
                    owner_id,
                    terraria_core::prelude::ProjectileId(spawn_id.0),
                    pos,
                    vel,
                    mode,
                )
                .unwrap();
                if spawn_id.0 == 961 {
                    let origin = self
                        .npcs
                        .iter()
                        .find(|n| n.id == owner_id)
                        .map_or(pos.0.x, |n| n.body.center().x);
                    let index = ((pos.x() - origin).abs() / 44.0).round().clamp(1.0, 5.0) as u32;
                    proj.set_deer_ice_spike(pos.0, index);
                }
                self.projectiles.push(proj);
            } else if spawn_id.0 == 100 {
                // Wall of Flesh Eye Death Laser (damage 24)
                let pid = self.next_entity_id();
                let mut proj =
                    Projectile::new(pid, terraria_core::prelude::ProjectileId(100), pos, vel, 24);
                proj.owner_id = owner_id;
                proj.body.size = Vec2::splat(8.0);
                proj.body.gravity = 0.0;
                proj.pass_through_tiles = false;
                proj.penetrations = 1;
                proj.lifetime_ticks = 300;
                self.projectiles.push(proj);
            } else if spawn_id.0 == 38 {
                let is_harpy = self
                    .npcs
                    .iter()
                    .any(|n| n.id == owner_id && n.npc_type == crate::hardmode_bosses::NPC_HARPY);
                let pid = self.next_entity_id();
                let mut proj = Projectile::new(
                    pid,
                    terraria_core::prelude::ProjectileId(38),
                    pos,
                    vel,
                    if is_harpy { 25 } else { 30 },
                );
                proj.owner_id = owner_id;
                proj.body.size = Vec2::splat(if is_harpy { 12.0 } else { 16.0 });
                proj.body.gravity = 0.0;
                proj.pass_through_tiles = !is_harpy;
                proj.lifetime_ticks = if is_harpy { 240 } else { 120 };
                self.projectiles.push(proj);
            } else if spawn_id == crate::hardmode_bosses::NPC_CRYSTAL_SLIME {
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    let id = self.next_entity_id();
                    let mut slime = Npc::new_crystal_slime(id, pos, self.game_mode);
                    slime.body.velocity = vel;
                    self.npcs.push(slime);
                }
            } else if spawn_id.0 == crate::hardmode_bosses::PROJ_QUEEN_SLIME_REGAL_GEL.0 {
                let pid = self.next_entity_id();
                let dmg = match self.game_mode {
                    2 => 108,
                    1 => 72,
                    _ => 36,
                };
                let mut proj = Projectile::new(
                    pid,
                    crate::hardmode_bosses::PROJ_QUEEN_SLIME_REGAL_GEL,
                    pos,
                    vel,
                    dmg,
                );
                proj.owner_id = owner_id;
                proj.body.size = Vec2::splat(16.0);
                proj.body.gravity = 0.15;
                proj.pass_through_tiles = false;
                proj.lifetime_ticks = 240;
                self.projectiles.push(proj);
            } else if spawn_id == NPC_LEECH_HEAD {
                // Leech regurgitation from Mouth
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    self.spawn_leech(pos, vel);
                }
            } else if spawn_id == NPC_BURNING_SPHERE {
                // Burning Sphere from Fire Imp
                if self.npcs.iter().filter(|n| n.active).count() < 200 {
                    self.spawn_burning_sphere(pos, vel);
                }
            } else if spawn_id.0 == 44 {
                // Demon Scythe from Demon / Voodoo Demon (damage 32)
                let pid = self.next_entity_id();
                let proj = crate::underworld::new_demon_scythe(pid, owner_id, pos, vel, 32);
                self.projectiles.push(proj);
            }
        }

        self.check_npc_active(world, player_pos, guest_positions);

        // Clean up distant/despawned NPCs (keep active ones or un-looted deaths)
        self.npcs
            .retain(|n| n.active || (n.hp <= 0 && !n.loot_generated));

        // 2. Update Projectiles
        self.spawn_weapon_emissions();
        for proj in &mut self.projectiles {
            if !proj.active || proj.proj_type.0 == 1078 {
                continue;
            }
            proj.step_homing_toward_npcs(&self.npcs);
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
            let Some(player_inv) = player_inv.as_deref_mut() else {
                continue;
            };

            let item_center = item.body.center();
            let delta = player_center - item_center;
            let dist = delta.length();
            let restorative = PickupEffect::from_item(item.item);
            if restorative.is_some()
                && guest_positions.iter().any(|pos| {
                    (pos.0 + Vec2::new(10.0, 21.0)).distance_squared(item_center)
                        < delta.length_squared()
                })
            {
                continue;
            }

            // Magnetic attraction range (3 tiles = 48 px)
            if dist < 48.0 && dist > 1.0 {
                let dir = delta / dist;
                item.body.velocity += dir * 0.8;
                item.body.velocity = item.body.velocity.clamp_length_max(8.0);
            }

            // Pickup collision (within 20 px)
            if dist < 22.0 {
                if let Some(effect) = restorative {
                    self.pickup_effects.push(effect);
                    item.active = false;
                    continue;
                }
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

        // 4. Update Physics Gore Debris
        self.step_gores(world);

        // Cleanup dead entities
        // AI-time damage (such as embedded spikes) must survive until the next
        // reward/progression pass observes the death. Despawns still disappear.
        self.npcs
            .retain(|n| n.active || (n.hp <= 0 && !n.loot_generated));
        self.projectiles.retain(|p| p.active);
        self.items.retain(|i| i.active);
    }

    /// Applies authentic Terraria lava burn damage (50 damage + `OnFire` 420 ticks, 30-tick
    /// immunity cooldown) to colliding NPCs overlapping lava, skipping any NPC flagged as
    /// `lava_immune` (or marked lava-immune in [`crate::npc_behavior_catalog`]).
    fn apply_npc_lava_contact(&mut self, index: usize, world: &WorldMap) {
        let npc = &mut self.npcs[index];
        if !npc.active
            || npc.hp <= 0
            || npc.dont_take_damage
            || npc.no_tile_collide
            || npc.invulnerable_ticks > 0
            || npc.is_lava_immune()
        {
            return;
        }
        let min_tile = npc.body.position.to_tile_pos();
        let max_corner = WorldPos(npc.body.position.0 + npc.body.size - Vec2::splat(0.001));
        let max_tile = max_corner.to_tile_pos();
        let mut in_lava = false;
        'scan: for ty in min_tile.y..=max_tile.y {
            for tx in min_tile.x..=max_tile.x {
                if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                    let (kind, amount) = tile.liquid();
                    if amount > 0 && kind == terraria_core::prelude::LiquidType::Lava {
                        let surface =
                            (ty + 1) as f32 * TILE_SIZE - f32::from(amount) / 255.0 * TILE_SIZE;
                        if npc.body.position.y() + npc.body.size.y > surface {
                            in_lava = true;
                            break 'scan;
                        }
                    }
                }
            }
        }
        if in_lava {
            let _ = npc.take_damage(50, Vec2::ZERO);
            npc.invulnerable_ticks = npc.invulnerable_ticks.max(30);
            if npc.active {
                npc.apply_on_fire(420);
            }
        }
    }

    /// Collects all active glowing projectiles (`light_intensity > 0.01`) as
    /// `(center_pos, intensity, rgb_tint)` tuples so callers can inject live projectile
    /// illumination directly into `LightMap`.
    pub fn collect_projectile_lights(&self) -> Vec<(WorldPos, f32, [f32; 3])> {
        self.projectiles
            .iter()
            .filter_map(|p| {
                if !p.active {
                    return None;
                }
                let intensity = p.light_intensity.max(p.light);
                if intensity > 0.01 && intensity.is_finite() {
                    Some((
                        WorldPos(p.body.center()),
                        intensity,
                        crate::projectile::projectile_light_color(p.proj_type.0),
                    ))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Dispatches AI updates for Milestone 15 Hardmode & Endgame bosses.
    pub(crate) fn update_m15_boss_ai(
        &mut self,
        index: usize,
        player_pos: WorldPos,
        world: &WorldMap,
    ) {
        let npc_type = self.npcs[index].npc_type.0;
        let is_daytime = self.is_daytime;
        match npc_type {
            125 | 126 => {
                let twin_type = if npc_type == 125 { 126 } else { 125 };
                let twin_pos = self
                    .npcs
                    .iter()
                    .find(|n| n.active && n.npc_type.0 == twin_type)
                    .map(|n| WorldPos(n.body.position.0));
                self.npcs[index].update_twins_ai(player_pos, twin_pos, world);
            }
            134..=136 | 139 => {
                self.npcs[index].update_destroyer_ai(player_pos, None, world);
            }
            127..=131 => {
                let head_pos = self
                    .npcs
                    .iter()
                    .find(|n| n.active && n.npc_type.0 == 127)
                    .map(|n| WorldPos(n.body.position.0));
                self.npcs[index].update_skeletron_prime_ai(player_pos, is_daytime, head_pos, world);
            }
            262..=265 => {
                self.npcs[index].update_plantera_ai(player_pos, true, world);
            }
            245..=249 => {
                let body_pos = self
                    .npcs
                    .iter()
                    .find(|n| n.active && n.npc_type.0 == 245)
                    .map(|n| WorldPos(n.body.position.0));
                self.npcs[index].update_golem_ai(player_pos, body_pos, world);
            }
            370 | 372 => {
                self.npcs[index].update_duke_fishron_ai(player_pos, true, world);
            }
            439 | 440 | 454 => {
                self.npcs[index].update_lunatic_cultist_ai(player_pos, world);
            }
            396..=400 => {
                let core_pos = self
                    .npcs
                    .iter()
                    .find(|n| n.active && n.npc_type.0 == 398)
                    .map(|n| WorldPos(n.body.position.0));
                let eyes_active = self
                    .npcs
                    .iter()
                    .filter(|n| n.active && matches!(n.npc_type.0, 396 | 397 | 399))
                    .count();
                self.npcs[index].update_moon_lord_ai(player_pos, core_pos, eyes_active, world);
            }
            657 => {
                self.npcs[index].update_queen_slime_ai(player_pos, world);
            }
            658 => {
                self.npcs[index].update_crystal_slime_ai(player_pos, world);
            }
            87..=92 => {
                let leader_pos = self.npcs[index].predecessor.and_then(|pred_id| {
                    self.npcs
                        .iter()
                        .find(|n| n.active && n.id == pred_id)
                        .map(|n| WorldPos(n.body.center()))
                });
                self.npcs[index].update_wyvern_ai(player_pos, leader_pos, world);
            }
            48 => {
                self.npcs[index].update_harpy_ai(player_pos, world);
            }
            85 | 473..=475 => {
                self.npcs[index].update_mimic_ai(player_pos, world);
            }
            636 => {
                self.npcs[index].update_empress_of_light_ai(player_pos, is_daytime, world);
            }
            517 | 422 | 507 | 493 => {
                self.npcs[index].update_lunar_pillar_ai(player_pos, world);
            }
            _ => {}
        }
    }

    /// Dispatches AI updates for Milestone 11 bosses, events, and biome enemies.
    pub(crate) fn update_m11_npc_ai(
        &mut self,
        index: usize,
        player_pos: WorldPos,
        world: &WorldMap,
    ) {
        let is_daytime = self.is_daytime;
        let npc = &mut self.npcs[index];
        match npc.npc_type.0 {
            // King Slime & Spiked Slime
            50 | 535 => {
                npc.update_king_slime_ai(player_pos, world);
            }
            // Queen Bee & Bee Minions
            222 | 210 | 211 => {
                npc.update_queen_bee_ai(player_pos, world);
            }
            // Deerclops
            668 => {
                npc.update_deerclops_ai(player_pos, is_daytime, world);
            }
            // Jungle Enemies: Hornet, Man Eater, Snatcher, Jungle Bat, Doctor Bones, Piranha, Lac Beetle, Spiked Jungle Slime
            42 | 43 | 56 | 51 | 52 | 58 | 219 | 204 => {
                npc.update_jungle_ai(player_pos, world);
            }
            // Blood Moon Enemies: Blood Zombie, Drippler, Groom, Bride, Corrupt Bunny, Vicious Bunny, Corrupt Goldfish, Vicious Goldfish, Zombie Merman, Wandering Eye Fish
            489 | 490 | 53 | 536 | 47 | 464 | 57 | 465 | 586 | 587 => {
                npc.update_blood_moon_ai(player_pos, world);
            }
            // Goblin Army Enemies: Peon, Thief, Warrior, Sorcerer, Chaos Ball, Archer, Scout
            26 | 27 | 28 | 29 | 30 | 111 | 73 => {
                npc.update_goblin_ai(player_pos, world);
            }
            // Wall of Flesh: Mouth & Eyes
            113 | 114 => {
                npc.update_wall_of_flesh_ai(player_pos, world);
            }
            // The Hungry (Attached / Detached)
            115 | 116 => {
                npc.update_the_hungry_ai(player_pos, None);
            }
            // Leech (Head, Body, Tail)
            117..=119 => {
                npc.update_leech_ai(player_pos, world);
            }
            // Underworld Enemies: Fire Imp, Burning Sphere, Lava Slime, Hellbat, Demon, Voodoo Demon
            24 | 25 | 59 | 60 | 62 | 66 => {
                npc.update_underworld_ai(player_pos, world);
            }
            _ => {
                // Check Jungle Slime variant (NetID -10 on Slime type 1)
                if npc.variant_net_id == Some(crate::jungle::NPC_JUNGLE_SLIME_NET_ID) {
                    npc.update_jungle_ai(player_pos, world);
                }
            }
        }

        // Synchronize bidirectional shared health pool between Wall of Flesh Mouth (113) and Eyes (114)
        if matches!(self.npcs[index].npc_type.0, 113 | 114) {
            let mut min_hp = None;
            let mut max_hp = 8000;
            for n in &self.npcs {
                if matches!(n.npc_type.0, 113 | 114) {
                    min_hp = match min_hp {
                        Some(h) => Some(std::cmp::min(h, n.hp)),
                        None => Some(n.hp),
                    };
                    max_hp = n.max_hp;
                }
            }
            if let Some(shared_hp) = min_hp {
                for n in &mut self.npcs {
                    if matches!(n.npc_type.0, 113 | 114) {
                        n.hp = shared_hp;
                        n.max_hp = max_hp;
                        if shared_hp <= 0 {
                            n.active = false;
                        }
                    }
                }
            }
        }
    }

    /// Resolves authentic loot drops for Milestone 11 bosses, events, and biome enemies.
    pub fn resolve_m11_death_loot(&mut self, tick: u64) {
        let mut rewards = Vec::new();
        let mut gore_spawns = Vec::new();
        for npc in self
            .npcs
            .iter_mut()
            .filter(|n| n.hp <= 0 && !n.loot_generated && !n.despawned_without_loot)
        {
            let drops = match npc.npc_type.0 {
                // King Slime
                50 => Some(crate::king_slime::generate_king_slime_drops(
                    npc.game_mode,
                    tick,
                )),
                // Spiked Slime
                535 => Some(crate::king_slime::generate_spiked_slime_drops(tick)),
                // Queen Bee
                222 => Some(crate::queen_bee::generate_queen_bee_drops(
                    npc.game_mode,
                    tick,
                )),
                // Deerclops
                668 => Some(crate::deerclops::generate_deerclops_drops(
                    npc.game_mode,
                    tick,
                )),
                // Wall of Flesh Mouth (113): Defeat triggers Hardmode & drops Pwnhammer + loot
                113 => {
                    self.hard_mode = true;
                    Some(crate::wall_of_flesh::generate_wall_of_flesh_drops(
                        npc.game_mode,
                        tick,
                    ))
                }
                // Wall of Flesh Eyes & The Hungry: No independent loot (shared with mouth)
                114 | 115 | 116 | 118 | 119 => Some(Vec::new()),
                // Leech Head (117): Guaranteed drops Heart (58)
                117 => Some(vec![Item::new(crate::wall_of_flesh::ITEM_HEART, 1)]),
                // Underworld Enemies: Fire Imp, Lava Slime, Hellbat, Demon, Voodoo Demon
                24 | 59 | 60 | 62 | 66 => Some(crate::underworld::generate_underworld_drops(
                    npc.npc_type,
                    tick,
                    npc.game_mode,
                )),
                // Burning Sphere (25)
                25 => Some(Vec::new()),
                // Jungle Enemies
                42 | 43 | 56 | 51 | 52 | 58 | 219 | 204 => {
                    let variant = npc.variant_net_id;
                    Some(crate::jungle::generate_jungle_drops(
                        npc.npc_type,
                        variant,
                        tick,
                        npc.game_mode,
                    ))
                }
                // Blood Moon Enemies
                489 | 490 | 53 | 536 | 47 | 464 | 57 | 465 | 586 | 587 => Some(
                    crate::blood_moon::generate_blood_moon_drops(npc.npc_type, tick),
                ),
                // Goblin Army Enemies
                26 | 27 | 28 | 29 | 73 | 111 => Some(crate::goblin_army::generate_goblin_drops(
                    npc.npc_type,
                    tick,
                )),
                30 => {
                    // Chaos Ball drops nothing
                    Some(Vec::new())
                }
                210 | 211 => {
                    // Bee minions drop nothing
                    Some(Vec::new())
                }
                // Milestone 15 Hardmode & Endgame Bosses
                125 | 126 => Some(crate::hardmode_bosses::generate_the_twins_drops(
                    npc.game_mode,
                    tick,
                )),
                134 => Some(crate::hardmode_bosses::generate_the_destroyer_drops(
                    npc.game_mode,
                    tick,
                )),
                127 => Some(crate::hardmode_bosses::generate_skeletron_prime_drops(
                    npc.game_mode,
                    tick,
                )),
                262 | 263 => Some(crate::hardmode_bosses::generate_plantera_drops(
                    npc.game_mode,
                    tick,
                )),
                245 => Some(crate::hardmode_bosses::generate_golem_drops(
                    npc.game_mode,
                    tick,
                )),
                370 => Some(crate::hardmode_bosses::generate_duke_fishron_drops(
                    npc.game_mode,
                    tick,
                )),
                439 => Some(crate::hardmode_bosses::generate_lunatic_cultist_drops(
                    npc.game_mode,
                    tick,
                )),
                398 => Some(crate::hardmode_bosses::generate_moon_lord_drops(
                    npc.game_mode,
                    tick,
                )),
                // Queen Slime (657), Empress of Light (636), Wyvern Head (87), Harpy (48), Mimic (85) & Biome Mimics (473..=475)
                657 => Some(crate::hardmode_bosses::generate_queen_slime_drops(
                    npc.game_mode,
                    tick,
                )),
                636 => Some(crate::hardmode_bosses::generate_empress_of_light_drops(
                    npc.game_mode,
                    npc.took_100_percent_daytime_damage,
                    tick,
                )),
                87 => Some(crate::hardmode_bosses::generate_wyvern_drops(
                    npc.game_mode,
                    tick,
                )),
                48 => Some(crate::hardmode_bosses::generate_harpy_drops(
                    npc.game_mode,
                    tick,
                )),
                85 | 473..=475 => Some(crate::hardmode_bosses::generate_mimic_drops(
                    npc.npc_type,
                    npc.game_mode,
                    tick,
                )),
                // Celestial Pillars (Vortex 422, Nebula 507, Solar 517, Stardust 493)
                422 | 507 | 517 | 493 => {
                    let fragment_id = match npc.npc_type.0 {
                        422 => 3456, // Vortex Fragment
                        507 => 3457, // Nebula Fragment
                        517 => 3458, // Solar Fragment
                        493 => 3459, // Stardust Fragment
                        _ => unreachable!(),
                    };
                    let roll = terraria_items::loot::mix_seed(
                        tick ^ (npc.npc_type.0 as u64).wrapping_mul(0x9E37_79B9),
                    );
                    let count = if npc.game_mode > 0 {
                        36 + (roll % 19) as i32
                    } else {
                        24 + (roll % 13) as i32
                    };
                    Some(vec![Item::new(
                        terraria_core::prelude::ItemId(fragment_id),
                        count,
                    )])
                }
                // M15 boss limbs, segments, and minions with no independent loot
                88..=92
                | 128..=131
                | 135
                | 136
                | 139
                | 246..=249
                | 264
                | 265
                | 372
                | 396
                | 397
                | 399
                | 400
                | 440
                | 454
                | 658..=660 => Some(Vec::new()),
                _ => {
                    if npc.variant_net_id == Some(crate::jungle::NPC_JUNGLE_SLIME_NET_ID) {
                        Some(crate::jungle::generate_jungle_drops(
                            crate::jungle::NPC_JUNGLE_SLIME_NET_ID,
                            None,
                            tick,
                            npc.game_mode,
                        ))
                    } else {
                        None
                    }
                }
            };

            if let Some(drop_list) = drops {
                rewards.extend(
                    drop_list
                        .into_iter()
                        .filter(|item| {
                            item.id.0 != 4271
                                || self.blood_moon
                                || matches!(npc.npc_type.0, 53 | 536)
                        })
                        .map(|item| (item, npc.body.position)),
                );
                let gore_count = if npc.boss { 8 } else { 4 };
                gore_spawns.push((npc.npc_type, WorldPos(npc.body.center()), gore_count));
                npc.loot_generated = true;
                npc.active = false;
            }
        }

        for (item, pos) in rewards {
            self.spawn_dropped_item(item, pos, Vec2::new(0.0, -2.5));
        }
        for (npc_type, pos, count) in gore_spawns {
            self.spawn_npc_gore(npc_type, pos, count);
        }
    }
}

/// Maps an `NpcId` to its base gore sprite ID and representative RGBA debris tint.
fn gore_style_for_npc(npc_type: NpcId) -> (u16, [u8; 4]) {
    match npc_type.0 {
        // Slimes (Green/Blue/Pink/Lava/King/Queen)
        -3 => (12, [60, 215, 75, 220]),
        -4 => (12, [245, 110, 185, 220]),
        -10..=-1 | 1 | 50 | 535 => (12, [60, 145, 240, 220]),
        59 => (12, [240, 95, 30, 225]),
        657 | 658 => (12, [220, 110, 245, 220]),
        // Demon Eye / Eye of Cthulhu
        -55..=-46 | 2 | 4 | 5 => (1, [205, 40, 52, 255]),
        // Zombies
        -45..=-26 | 3 | 631 => (3, [110, 155, 90, 255]),
        // Skeletons & Skeletron
        21 | 31 | 32 | 35 | 36 | 68 => (42, [225, 220, 200, 255]),
        // Mechanical Bosses
        125..=131 | 134..=136 | 139 => (143, [170, 180, 195, 255]),
        // Corruption / Crimson
        6 | 13..=15 => (24, [135, 95, 175, 255]),
        266 | 267 => (392, [195, 38, 46, 255]),
        // Jungle / Bees / Plantera
        42 | 43 | 56 | 210 | 211 | 222 | 262..=265 => (303, [120, 185, 65, 255]),
        // Default organic gore
        id => (
            ((id.unsigned_abs() % 600) as u16).saturating_add(1),
            [190, 42, 48, 255],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::ItemId;

    #[test]
    fn restorative_pickups_emit_effects_even_when_inventory_is_full() {
        let mut manager = EntityManager::new();
        let mut inventory = Inventory::new();
        inventory.slots.fill(Item::new(ItemId::DIRT_BLOCK, 9999));
        for (id, count) in [(58, 2), (184, 1)] {
            manager.spawn_dropped_item(
                Item::new(ItemId(id), count),
                WorldPos::new(100.0, 100.0),
                Vec2::ZERO,
            );
        }
        for item in &mut manager.items {
            item.pickup_delay_ticks = 0;
        }
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();
        manager.update(
            &world,
            &registry,
            WorldPos::new(100.0, 100.0),
            &mut inventory,
            9999,
        );
        assert!(manager.items.is_empty());
        assert_eq!(
            manager.pickup_effects,
            vec![PickupEffect::Health(40), PickupEffect::Mana(100)]
        );
        assert!(inventory
            .slots
            .iter()
            .all(|i| i.id == ItemId::DIRT_BLOCK && i.stack == 9999));
        manager.update(
            &world,
            &registry,
            WorldPos::new(100.0, 100.0),
            &mut inventory,
            9999,
        );
        assert!(manager.pickup_effects.is_empty());
    }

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
        manager.projectiles[0].hook_state =
            crate::projectile::HookState::Latched { tx: 15, ty: 12 };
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
        assert_eq!(manager.npcs[5].npc_type.0, 32);
        let _skull_id = manager.spawn_cursed_skull(WorldPos::new(700.0, 500.0));
        assert_eq!(manager.npcs[6].npc_type.0, 34);
        let _clothier_id = manager.spawn_clothier(WorldPos::new(750.0, 500.0));
        assert_eq!(manager.npcs[7].npc_type.0, 54);
        assert!(manager.npcs[7].town_npc);
    }

    #[test]
    fn dark_caster_fires_hostile_water_sphere_projectiles_through_manager_update() {
        let world = WorldMap::new(128, 128);
        let registry = TileRegistry::new();
        let mut inv = Inventory::new();
        let mut manager = EntityManager::new();
        let caster_id = manager.spawn_dark_caster(WorldPos::new(400.0, 400.0));
        let player = WorldPos::new(700.0, 400.0);
        for _ in 0..185 {
            manager.update(&world, &registry, player, &mut inv, 9999);
            if !manager.projectiles.is_empty() {
                break;
            }
        }
        assert_eq!(manager.projectiles.len(), 1);
        let orb = &manager.projectiles[0];
        assert_eq!(orb.owner_id, caster_id);
        assert_eq!(orb.damage, 20);
        assert!(orb.pass_through_tiles);
        assert!(orb.body.velocity.x > 0.0);
    }

    #[test]
    fn shadow_candle_bypasses_safe_walls_graveyard_spawns_daytime_and_tombstones_spawn_ghosts() {
        let world = WorldMap::new(200, 100);
        let registry = TileRegistry::new();
        let mut ground = terraria_world::tile::Tile::EMPTY;
        ground.set_active(true);
        ground.tile_id = 2;
        for x in 0..200 {
            for y in 0..=31 {
                let mut t = if y == 31 {
                    ground
                } else {
                    terraria_world::tile::Tile::EMPTY
                };
                t.wall_id = 4; // Safe Wood Wall
                world.set_tile(terraria_core::prelude::TilePos::new(x, y), t);
            }
        }
        let player = WorldPos::new(100.0 * 16.0, 29.0 * 16.0);
        let mut blocked_mgr = EntityManager::new();
        let ctx_no_candle = crate::spawn_schedule::SpawnContext {
            biome: terraria_world::biome::BiomeType::Forest,
            meteorite: false,
            surface_layer: 80,
            is_daytime: true,
            recently_active: true,
            shadow_candle: false,
        };
        for tick in 1..=1500 {
            blocked_mgr.check_spawns_with_context(&world, &registry, player, tick, ctx_no_candle);
        }
        assert!(blocked_mgr.npcs.is_empty());

        let mut candle_mgr = EntityManager::new();
        let ctx_candle = crate::spawn_schedule::SpawnContext {
            shadow_candle: true,
            ..ctx_no_candle
        };
        for tick in 1..=1500 {
            candle_mgr.check_spawns_with_context(&world, &registry, player, tick, ctx_candle);
            if !candle_mgr.npcs.is_empty() {
                break;
            }
        }
        assert!(
            !candle_mgr.npcs.is_empty(),
            "Shadow Candle must bypass safe spawn walls"
        );

        // Graveyard test: clear safe walls and add 7 tombstones (28 cells -> ecto_mist).
        for x in 0..200 {
            for y in 0..=30 {
                world.set_tile(
                    terraria_core::prelude::TilePos::new(x, y),
                    terraria_world::tile::Tile::EMPTY,
                );
            }
        }
        let mut grave = terraria_world::tile::Tile::EMPTY;
        grave.set_active(true);
        grave.tile_id = 85;
        for i in 0..28 {
            world.set_tile(terraria_core::prelude::TilePos::new(90 + i, 30), grave);
        }
        let mut seen_graveyard_mob = false;
        for seed in 1..=25_u64 {
            let mut gm = EntityManager::new();
            gm.spawn_seed = seed;
            for tick in 1..=1500 {
                gm.check_spawns_with_context(&world, &registry, player, tick, ctx_no_candle);
                if !gm.npcs.is_empty() {
                    break;
                }
            }
            if let Some(npc) = gm.npcs.first() {
                assert!(matches!(npc.npc_type.0, 2 | 3 | 316 | 631));
                if matches!(npc.npc_type.0, 316 | 631) {
                    seen_graveyard_mob = true;
                    break;
                }
            }
        }
        assert!(
            seen_graveyard_mob,
            "Daytime Graveyard must spawn Moss Zombie / Ghost"
        );

        // Tombstone-break Ghost rates: 12.5% Classic, 25% Expert, 50% Master.
        for (mode, expected_pct_low, expected_pct_high) in
            [(0, 90, 160), (1, 200, 300), (2, 440, 560)]
        {
            let mut m = EntityManager::new();
            m.game_mode = mode;
            let mut spawned = 0;
            for tick in 1..=1000_u64 {
                m.npcs.clear();
                if let Some(gid) = m.on_tombstone_broken(
                    terraria_core::prelude::TilePos::new(100, 30),
                    WorldPos::new(1400.0, 480.0),
                    tick,
                ) {
                    spawned += 1;
                    let ghost = m.npcs.iter().find(|n| n.id == gid).unwrap();
                    assert_eq!(ghost.npc_type.0, 316);
                    assert!(ghost.body.velocity.x < 0.0, "Ghost must target breaker");
                }
            }
            assert!(
                (expected_pct_low..=expected_pct_high).contains(&spawned),
                "Mode {mode} tombstone Ghost count {spawned} out of range"
            );
        }
    }

    #[test]
    fn non_evil_enemies_scale_with_difficulty_and_respect_200_npc_cap() {
        let mut expert = EntityManager::new();
        expert.game_mode = 1;
        expert.for_the_worthy = true;
        let zid = expert.spawn_zombie(WorldPos::new(100.0, 100.0));
        let zombie = expert.npcs.iter().find(|n| n.id == zid).unwrap();
        assert_eq!(zombie.max_hp, 120);
        assert_eq!(zombie.damage, 37);

        let world = WorldMap::new(120, 80);
        let registry = TileRegistry::new();
        let mut ground = terraria_world::tile::Tile::EMPTY;
        ground.set_active(true);
        ground.tile_id = 2;
        for x in 0..120 {
            world.set_tile(terraria_core::prelude::TilePos::new(x, 31), ground);
        }
        let mut capped = EntityManager::new();
        for i in 0..200 {
            capped.spawn_green_slime(WorldPos::new(400.0 + i as f32, 400.0));
        }
        for tick in 1..=300 {
            capped.check_spawns_layer(
                &world,
                &registry,
                WorldPos::new(800.0, 480.0),
                true,
                tick,
                60,
            );
        }
        assert_eq!(capped.npcs.len(), 200);
    }

    #[test]
    fn test_m11_bosses_spawning_and_drops() {
        let mut manager = EntityManager::new();
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let mut inv = Inventory::new();
        let player = WorldPos::new(500.0, 500.0);

        // 1. King Slime
        let ks_id = manager.spawn_king_slime(WorldPos::new(500.0, 500.0));
        let ks = manager.npcs.iter().find(|n| n.id == ks_id).unwrap();
        assert_eq!(ks.npc_type.0, 50);
        assert_eq!(ks.hp, 2000);
        assert!(ks.boss);

        // 2. Queen Bee
        let qb_id = manager.spawn_queen_bee(WorldPos::new(600.0, 500.0));
        let qb = manager.npcs.iter().find(|n| n.id == qb_id).unwrap();
        assert_eq!(qb.npc_type.0, 222);
        assert_eq!(qb.hp, 3400);
        assert!(qb.boss);

        // 3. Deerclops
        let dc_id = manager.spawn_deerclops(WorldPos::new(700.0, 500.0));
        let dc = manager.npcs.iter().find(|n| n.id == dc_id).unwrap();
        assert_eq!(dc.npc_type.0, 668);
        assert_eq!(dc.hp, 7000);
        assert!(dc.boss);

        // Defeat King Slime and verify drops
        let ks_mut = manager.npcs.iter_mut().find(|n| n.id == ks_id).unwrap();
        ks_mut.hp = 0;
        ks_mut.active = false;

        manager.update(&world, &registry, player, &mut inv, 9999);

        // Verify Solidifier (ID 998) or Royal Gel dropped
        assert!(manager.items.iter().any(|i| i.item.id.0 == 998));
    }

    #[test]
    fn test_m11_minion_and_projectile_emission_via_manager_update() {
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let mut inv = Inventory::new();
        let player = WorldPos::new(300.0, 200.0);
        let mut manager = EntityManager::new();

        // 1. Hornet firing stinger
        let hornet_id = manager.spawn_hornet(WorldPos::new(200.0, 200.0));
        let hornet = manager.npcs.iter_mut().find(|n| n.id == hornet_id).unwrap();
        hornet.ai_state[0] = 139.0; // 1 tick away from firing stinger (55)

        // 2. Goblin Sorcerer firing chaos ball
        let sorc_id = manager.spawn_goblin_sorcerer(WorldPos::new(250.0, 200.0));
        let sorc = manager.npcs.iter_mut().find(|n| n.id == sorc_id).unwrap();
        sorc.ai_state[0] = 139.0; // 1 tick away from casting Chaos Ball (30)

        // 3. Goblin Archer firing wooden arrow
        let archer_id = manager.spawn_goblin_archer(WorldPos::new(280.0, 200.0));
        let archer = manager.npcs.iter_mut().find(|n| n.id == archer_id).unwrap();
        archer.ai_state[0] = 89.0; // 1 tick away from firing arrow (1)

        // Tick manager
        manager.update(&world, &registry, player, &mut inv, 9999);

        // Stinger projectile (55) should be present
        assert!(manager.projectiles.iter().any(|p| p.proj_type.0 == 55));
        // Arrow projectile should be present
        assert!(manager.projectiles.iter().any(|p| p.proj_type.0 == 1));
        // Chaos Ball (30) should be spawned in npcs
        assert!(manager.npcs.iter().any(|n| n.npc_type.0 == 30));
    }

    #[test]
    fn test_wall_of_flesh_spawning_health_sharing_and_hardmode_drop() {
        let mut manager = EntityManager::new();
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let mut inv = Inventory::new();
        let player = WorldPos::new(1000.0, 500.0);

        // 1. Spawn Wall of Flesh
        let (mouth_id, top_eye_id, bottom_eye_id) =
            manager.spawn_wall_of_flesh(WorldPos::new(500.0, 500.0), true);

        let mouth = manager.npcs.iter().find(|n| n.id == mouth_id).unwrap();
        assert_eq!(mouth.npc_type.0, 113);
        assert_eq!(mouth.hp, 8000);
        assert!(mouth.boss);

        let top_eye = manager.npcs.iter().find(|n| n.id == top_eye_id).unwrap();
        assert_eq!(top_eye.npc_type.0, 114);
        assert_eq!(top_eye.hp, 8000);

        let bottom_eye = manager.npcs.iter().find(|n| n.id == bottom_eye_id).unwrap();
        assert_eq!(bottom_eye.npc_type.0, 114);
        assert_eq!(bottom_eye.hp, 8000);

        // 2. Damage Top Eye by 500 HP
        let eye_mut = manager
            .npcs
            .iter_mut()
            .find(|n| n.id == top_eye_id)
            .unwrap();
        eye_mut.hp -= 500;

        // Tick manager AI to verify health synchronization across Mouth and Eyes
        manager.update(&world, &registry, player, &mut inv, 9999);

        let mouth_after = manager.npcs.iter().find(|n| n.id == mouth_id).unwrap();
        assert_eq!(
            mouth_after.hp, 7500,
            "Mouth HP must synchronize with damaged Eye"
        );

        let bottom_eye_after = manager.npcs.iter().find(|n| n.id == bottom_eye_id).unwrap();
        assert_eq!(
            bottom_eye_after.hp, 7500,
            "Bottom Eye must match shared health pool"
        );

        // 3. Defeat Wall of Flesh
        let mouth_mut = manager.npcs.iter_mut().find(|n| n.id == mouth_id).unwrap();
        mouth_mut.hp = 0;
        mouth_mut.active = false;

        assert!(!manager.hard_mode, "Hardmode must be false before defeat");
        manager.update(&world, &registry, player, &mut inv, 9999);

        // 4. Verify Hardmode unlocked and Pwnhammer dropped
        assert!(
            manager.hard_mode,
            "Defeating Wall of Flesh must unlock Hardmode!"
        );
        assert!(
            manager.items.iter().any(|i| i.item.id.0 == 367),
            "Must drop Pwnhammer (367)"
        );
        assert!(
            manager
                .items
                .iter()
                .any(|i| i.item.id.0 == 73 && i.item.stack == 8),
            "Must drop 8 Gold Coins"
        );
    }

    #[test]
    fn test_celestial_pillars_drop_lunar_fragments() {
        let expected_fragments = [
            (422, ItemId(3456)), // Vortex Pillar -> Vortex Fragment
            (507, ItemId(3457)), // Nebula Pillar -> Nebula Fragment
            (517, ItemId(3458)), // Solar Pillar -> Solar Fragment
            (493, ItemId(3459)), // Stardust Pillar -> Stardust Fragment
        ];

        for (game_mode, min_count, max_count) in [(0u8, 24i32, 36i32), (1u8, 36i32, 54i32)] {
            let mut manager = EntityManager::new();
            manager.game_mode = game_mode;
            let ids = manager.summon_lunar_pillars(WorldPos::new(4000.0, 500.0));
            assert_eq!(ids.len(), 4);

            for npc in &mut manager.npcs {
                npc.hp = 0;
                npc.active = false;
            }

            manager.resolve_m11_death_loot(12_345);

            for (pillar_id, fragment_id) in expected_fragments {
                let total: i32 = manager
                    .items
                    .iter()
                    .filter(|d| d.item.id == fragment_id)
                    .map(|d| d.item.stack)
                    .sum();
                assert!(
                    (min_count..=max_count).contains(&total),
                    "Pillar {pillar_id} in game_mode {game_mode} dropped {total} of {fragment_id:?}, expected {min_count}..={max_count}"
                );
            }
        }
    }

    #[test]
    fn test_check_spawns_layer_in_underworld_naturally_spawns_voodoo_demon() {
        let world = WorldMap::new(300, 640);
        let registry = TileRegistry::new();
        let floor_y = 580; // Underworld requires height >= 600 and y >= height - 180 (460)
        for x in 10..290 {
            let mut ash = terraria_world::tile::Tile::EMPTY;
            ash.set_active(true);
            ash.tile_id = 57; // Ash Block
            world.set_tile(TilePos::new(x, floor_y), ash);
        }

        let mut manager = EntityManager::new();
        let player_pos = WorldPos::new(150.0 * 16.0, (floor_y - 3) as f32 * 16.0);
        let mut saw_voodoo = false;
        let mut saw_other_underworld = false;

        for tick in 1..=8000u64 {
            manager.check_spawns_layer(&world, &registry, player_pos, true, tick, 200);
            for npc in &manager.npcs {
                if npc.npc_type.0 == 66 {
                    saw_voodoo = true;
                } else if matches!(npc.npc_type.0, 24 | 59 | 60 | 62) {
                    saw_other_underworld = true;
                }
            }
            if saw_voodoo && saw_other_underworld {
                break;
            }
            // Clear spawned NPCs periodically so the spawn cap does not stall the pool check
            if manager.npcs.len() >= 8 {
                manager.npcs.clear();
            }
        }

        assert!(
            saw_other_underworld,
            "Natural Underworld check_spawns_layer must spawn ordinary Underworld enemies"
        );
        assert!(
            saw_voodoo,
            "Natural Underworld check_spawns_layer must naturally spawn Voodoo Demon (66) without manual spawn_voodoo_demon calls"
        );
    }

    #[test]
    fn gore_piece_physics_gravity_bounce_spin_fade_expiry_and_cap() {
        let world = WorldMap::new(100, 100);
        // Solid stone floor at tile y = 20 (pixel y = 320.0)
        for x in 0..100 {
            let mut tile = terraria_world::tile::Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            world.set_tile(TilePos::new(x, 20), tile);
        }

        let mut manager = EntityManager::new();
        // Verify 128 cap enforcement
        manager.spawn_npc_gore(NpcId(3), WorldPos::new(400.0, 200.0), 200);
        assert_eq!(manager.gores.len(), MAX_GORE_PIECES);

        // Deterministic single gore piece physics test
        manager.gores.clear();
        manager.gores.push(GorePiece {
            pos: WorldPos::new(400.0, 300.0),
            vel: Vec2::new(2.0, 1.5),
            rotation: 0.0,
            rot_vel: 0.2,
            gore_id: 3,
            life_ticks: 90,
            color: [190, 42, 48, 255],
        });

        let start_y = manager.gores[0].pos.y();
        let start_vy = manager.gores[0].vel.y;
        manager.step_gores(&world);
        assert!(
            manager.gores[0].vel.y > start_vy,
            "Gravity must increase downward velocity"
        );
        assert!(
            manager.gores[0].pos.y() > start_y,
            "Gore piece must move downward under gravity"
        );
        assert!(
            manager.gores[0].rotation.abs() > 0.0,
            "Gore piece must rotate each tick"
        );

        // Step until it hits the floor (y = 320.0) and bounces
        let mut saw_bounce = false;
        for _ in 0..30 {
            manager.step_gores(&world);
            if !manager.gores.is_empty() && manager.gores[0].vel.y < 0.0 {
                saw_bounce = true;
            }
            if !manager.gores.is_empty() {
                assert!(
                    manager.gores[0].pos.y() <= 320.0,
                    "Gore piece must not tunnel through solid floor"
                );
            }
        }
        assert!(saw_bounce, "Falling gore must bounce off solid floor tile");

        // Step into final 60 ticks and verify fade-out alpha decreases
        let mut saw_fade = false;
        for _ in 0..50 {
            manager.step_gores(&world);
            if let Some(g) = manager.gores.first() {
                if g.life_ticks < 60 && g.color[3] < 255 {
                    saw_fade = true;
                }
            }
        }
        assert!(saw_fade, "Gore alpha must fade out over final 60 ticks");

        // Step past expiry and verify piece is removed
        for _ in 0..40 {
            manager.step_gores(&world);
        }
        assert!(
            manager.gores.is_empty(),
            "Expired gore pieces must be removed cleanly"
        );
    }

    #[test]
    fn npc_death_spawns_gore_and_manager_update_steps_animations() {
        let world = WorldMap::new(120, 120);
        let registry = TileRegistry::new();
        let mut manager = EntityManager::new();
        let mut inv = Inventory::new();

        // Spawn a Zombie and kill it; resolving death loot must also emit gore pieces
        let zombie_id = manager.spawn_zombie(WorldPos::new(500.0, 500.0));
        let zombie = manager.npcs.iter_mut().find(|n| n.id == zombie_id).unwrap();
        zombie.hp = 0;

        // Spawn an active Demon Eye and multi-frame Projectile (ID 34, 6 frames)
        let eye_id = manager.spawn_demon_eye(WorldPos::new(400.0, 400.0));
        let proj_id = manager.next_entity_id();
        let proj = Projectile::new(
            proj_id,
            terraria_core::prelude::ProjectileId(34),
            WorldPos::new(420.0, 420.0),
            Vec2::new(2.0, 0.0),
            20,
        );
        manager.projectiles.push(proj);

        for _ in 0..8 {
            manager.update(
                &world,
                &registry,
                WorldPos::new(450.0, 450.0),
                &mut inv,
                9999,
            );
        }

        assert!(
            !manager.gores.is_empty(),
            "Defeated NPC must automatically spawn gore pieces alongside death loot"
        );
        let eye = manager.npcs.iter().find(|n| n.id == eye_id).unwrap();
        assert!(
            eye.anim_frame > 0 || eye.anim_counter > 0,
            "EntityManager::update must step NPC sprite animations"
        );
        let live_proj = manager
            .projectiles
            .iter()
            .find(|p| p.id == proj_id)
            .unwrap();
        assert_eq!(
            live_proj.anim_frame, 2,
            "Projectile animation must advance every 4 ticks during EntityManager::update"
        );
    }

    #[test]
    fn test_entity_manager_lava_immunity_and_burn_damage() {
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let mut lava = terraria_world::tile::Tile::EMPTY;
        lava.set_liquid(terraria_core::prelude::LiquidType::Lava, 255);
        for y in 15..=20 {
            for x in 10..=25 {
                world.set_tile(TilePos::new(x, y), lava);
            }
        }
        let mut floor = terraria_world::tile::Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(terraria_core::prelude::TileId(1));
        for x in 10..=25 {
            world.set_tile(TilePos::new(x, 21), floor);
        }

        let mut manager = EntityManager::new();
        let mut inv = Inventory::new();
        let pool_pos = WorldPos::new(15.0 * TILE_SIZE, 17.0 * TILE_SIZE);

        let slime_id = manager.spawn_green_slime(pool_pos);
        if let Some(slime) = manager.npcs.iter_mut().find(|n| n.id == slime_id) {
            slime.hp = 200;
            slime.max_hp = 200;
        }
        let imp_id = manager.spawn_fire_imp(WorldPos::new(17.0 * TILE_SIZE, 17.0 * TILE_SIZE));
        let lava_slime_id =
            manager.spawn_lava_slime(WorldPos::new(19.0 * TILE_SIZE, 17.0 * TILE_SIZE));
        let demon_id = manager.spawn_demon(WorldPos::new(21.0 * TILE_SIZE, 17.0 * TILE_SIZE));

        let imp_hp_before = manager.npcs.iter().find(|n| n.id == imp_id).unwrap().hp;
        let lava_slime_hp_before = manager
            .npcs
            .iter()
            .find(|n| n.id == lava_slime_id)
            .unwrap()
            .hp;
        let demon_hp_before = manager.npcs.iter().find(|n| n.id == demon_id).unwrap().hp;

        manager.update(
            &world,
            &registry,
            WorldPos::new(5.0 * TILE_SIZE, 5.0 * TILE_SIZE),
            &mut inv,
            9999,
        );

        let slime = manager.npcs.iter().find(|n| n.id == slime_id).unwrap();
        assert!(
            slime.hp < 200 && slime.on_fire_ticks > 0,
            "Non-lava-immune Green Slime must take lava burn damage and catch OnFire"
        );

        let imp = manager.npcs.iter().find(|n| n.id == imp_id).unwrap();
        assert_eq!(imp.hp, imp_hp_before);
        assert_eq!(imp.on_fire_ticks, 0);

        let lava_slime = manager.npcs.iter().find(|n| n.id == lava_slime_id).unwrap();
        assert_eq!(lava_slime.hp, lava_slime_hp_before);
        assert_eq!(lava_slime.on_fire_ticks, 0);

        let demon = manager.npcs.iter().find(|n| n.id == demon_id).unwrap();
        assert_eq!(demon.hp, demon_hp_before);
        assert_eq!(demon.on_fire_ticks, 0);
    }

    #[test]
    fn test_collect_projectile_lights_returns_glowing_tints_and_skips_dark_or_inactive() {
        let mut manager = EntityManager::new();

        // Dark projectile (Wooden Arrow 1, light = 0.0) -> must NOT be emitted
        manager.spawn_arrow(
            EntityId(0),
            WorldPos::new(100.0, 100.0),
            Vec2::new(8.0, 0.0),
            10,
            2.0,
        );

        // Glowing Fire Arrow (2, light = 1.0, fire/orange tint)
        let fire_id = manager.spawn_arrow(
            EntityId(0),
            WorldPos::new(200.0, 100.0),
            Vec2::new(8.0, 0.0),
            12,
            2.0,
        );
        manager
            .projectiles
            .iter_mut()
            .find(|p| p.id == fire_id)
            .unwrap()
            .configure_arrow(terraria_core::prelude::ProjectileId(2));

        // Glowing Shadow Orb (18, light = 0.90, shadow/purple tint)
        let orb_id = manager.next_entity_id();
        manager.projectiles.push(Projectile::new(
            orb_id,
            terraria_core::prelude::ProjectileId(18),
            WorldPos::new(300.0, 100.0),
            Vec2::ZERO,
            0,
        ));

        // Glowing Frostburn Arrow (172, light = 1.0, frost/cyan tint)
        let frost_id = manager.next_entity_id();
        manager.projectiles.push(Projectile::new(
            frost_id,
            terraria_core::prelude::ProjectileId(172),
            WorldPos::new(400.0, 100.0),
            Vec2::new(8.0, 0.0),
            15,
        ));

        // Inactive glowing projectile -> must NOT be emitted
        let dead_id = manager.next_entity_id();
        let mut dead = Projectile::new(
            dead_id,
            terraria_core::prelude::ProjectileId(103),
            WorldPos::new(500.0, 100.0),
            Vec2::ZERO,
            15,
        );
        dead.active = false;
        manager.projectiles.push(dead);

        let lights = manager.collect_projectile_lights();
        assert_eq!(
            lights.len(),
            3,
            "Only active glowing projectiles must be emitted"
        );
        assert!((lights[0].1 - 1.0).abs() < 1e-5);
        assert_eq!(lights[0].2, [1.0, 0.55, 0.15]); // Fire orange
        assert!((lights[1].1 - 0.90).abs() < 1e-5);
        assert_eq!(lights[1].2, [0.70, 0.30, 1.0]); // Shadow purple
        assert!((lights[2].1 - 1.0).abs() < 1e-5);
        assert_eq!(lights[2].2, [0.35, 0.85, 1.0]); // Frost cyan
    }
}
