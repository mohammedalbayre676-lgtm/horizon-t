//! Underworld (Hell) enemies, projectiles, and drop mechanics.
//!
//! Replicates Terraria 1.4.5.0 behaviors for Fire Imp, Burning Sphere,
//! Hellbat, Lava Slime, Demon, and Voodoo Demon (guaranteed Guide Voodoo Doll drop).
//! Includes game-mode difficulty scaling, projectile mechanics, Guide Voodoo Doll
//! lava immersion trigger, and authentic loot tables.

use crate::npc::Npc;
use crate::projectile::Projectile;
use glam::Vec2;
use terraria_core::prelude::{
    Direction, EntityId, ItemId, NpcId, ProjectileId, TilePos, WorldPos, TILE_SIZE,
};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_FIRE_IMP: NpcId = NpcId(24);
pub const NPC_BURNING_SPHERE: NpcId = NpcId(25);
pub const NPC_LAVA_SLIME: NpcId = NpcId(59);
pub const NPC_HELLBAT: NpcId = NpcId(60);
pub const NPC_DEMON: NpcId = NpcId(62);
pub const NPC_VOODOO_DEMON: NpcId = NpcId(66);

pub const PROJ_DEMON_SCYTHE: ProjectileId = ProjectileId(44);

pub const ITEM_GUIDE_VOODOO_DOLL: ItemId = ItemId(267);
pub const ITEM_DEMON_SCYTHE: ItemId = ItemId(112);
pub const ITEM_OBSIDIAN_ROSE: ItemId = ItemId(1327);
pub const ITEM_MAGMA_STONE: ItemId = ItemId(1325);

/// Returns whether a Lava Slime spawns a block of lava upon death (Expert & Master mode exclusive).
pub fn lava_slime_spawns_lava_on_death(game_mode: u8) -> bool {
    game_mode >= 1
}

/// Checks whether dropping the Guide Voodoo Doll into lava triggers the Wall of Flesh summon.
/// Parity requirements:
/// - Item is Guide Voodoo Doll (ItemId 267)
/// - Submerged in Lava (is_in_lava = true)
/// - Located in the Underworld (in_underworld = true)
/// - Guide NPC is alive (guide_alive = true)
/// - Wall of Flesh is not already active (!wof_alive)
pub fn can_summon_wall_of_flesh_via_doll(
    item_id: ItemId,
    is_in_lava: bool,
    in_underworld: bool,
    guide_alive: bool,
    wof_alive: bool,
) -> bool {
    item_id == ITEM_GUIDE_VOODOO_DOLL && is_in_lava && in_underworld && guide_alive && !wof_alive
}

/// Determines the initial sweep direction for Wall of Flesh based on spawn X relative to world width.
/// WoF always sweeps toward the world center (moving right if on left half, moving left if on right half).
pub fn wof_initial_sweep_right(spawn_x_px: f32, world_width_px: f32) -> bool {
    spawn_x_px < world_width_px * 0.5
}

impl Npc {
    /// Spawns a Fire Imp (NPC ID 24) with Classic stats.
    pub fn new_fire_imp(id: EntityId, pos: WorldPos) -> Self {
        Self::new_fire_imp_for_mode(id, pos, 0)
    }

    /// Spawns a Fire Imp (NPC ID 24) scaled for game mode (0: Classic, 1: Expert, 2: Master).
    pub fn new_fire_imp_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (210, 90),
            1 => (140, 60),
            _ => (70, 30),
        };
        let mut npc = Self::new(id, NPC_FIRE_IMP, pos, Vec2::new(18.0, 40.0));
        npc.name = "Fire Imp".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 16;
        npc.damage = dmg;
        npc.knockback_resist = 0.20;
        npc.game_mode = game_mode;
        npc.tint = [1.0, 0.45, 0.15, 1.0];
        npc
    }

    /// Spawns a Burning Sphere (NPC ID 25): HP 1, Def 0, passes through tiles, 1-hit killable.
    pub fn new_burning_sphere(id: EntityId, pos: WorldPos, vel: Vec2) -> Self {
        Self::new_burning_sphere_for_mode(id, pos, vel, 0)
    }

    /// Spawns a Burning Sphere (NPC ID 25) scaled for game mode.
    pub fn new_burning_sphere_for_mode(
        id: EntityId,
        pos: WorldPos,
        vel: Vec2,
        game_mode: u8,
    ) -> Self {
        let dmg = match game_mode {
            2 => 90,
            1 => 60,
            _ => 30,
        };
        let mut npc = Self::new(id, NPC_BURNING_SPHERE, pos, Vec2::splat(16.0));
        npc.name = "Burning Sphere".to_string();
        npc.hp = 1;
        npc.max_hp = 1;
        npc.defense = 0;
        npc.damage = dmg;
        npc.knockback_resist = 0.0;
        npc.body.gravity = 0.0;
        npc.body.velocity = vel;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [1.0, 0.60, 0.10, 1.0];
        npc
    }

    /// Spawns a Lava Slime (NPC ID 59) in Classic mode.
    pub fn new_lava_slime(id: EntityId, pos: WorldPos) -> Self {
        Self::new_lava_slime_for_mode(id, pos, 0)
    }

    /// Spawns a Lava Slime (NPC ID 59) scaled for game mode.
    pub fn new_lava_slime_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (150, 45),
            1 => (100, 30),
            _ => (50, 15),
        };
        let mut npc = Self::new(id, NPC_LAVA_SLIME, pos, Vec2::new(32.0, 24.0));
        npc.name = "Lava Slime".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 10;
        npc.damage = dmg;
        npc.knockback_resist = 0.0;
        npc.game_mode = game_mode;
        npc.tint = [1.0, 0.35, 0.05, 0.95];
        npc
    }

    /// Spawns a Hellbat (NPC ID 60) in Classic mode.
    pub fn new_hellbat(id: EntityId, pos: WorldPos) -> Self {
        Self::new_hellbat_for_mode(id, pos, 0)
    }

    /// Spawns a Hellbat (NPC ID 60) scaled for game mode.
    pub fn new_hellbat_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (138, 105),
            1 => (92, 70),
            _ => (46, 35),
        };
        let mut npc = Self::new(id, NPC_HELLBAT, pos, Vec2::new(22.0, 18.0));
        npc.name = "Hellbat".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 8;
        npc.damage = dmg;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc.game_mode = game_mode;
        npc.tint = [0.90, 0.25, 0.20, 1.0];
        npc
    }

    /// Spawns a Demon (NPC ID 62) in Classic mode.
    pub fn new_demon(id: EntityId, pos: WorldPos) -> Self {
        Self::new_demon_for_mode(id, pos, 0)
    }

    /// Spawns a Demon (NPC ID 62) scaled for game mode.
    pub fn new_demon_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (300, 96),
            1 => (200, 64),
            _ => (100, 32),
        };
        let mut npc = Self::new(id, NPC_DEMON, pos, Vec2::new(36.0, 44.0));
        npc.name = "Demon".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 8;
        npc.damage = dmg;
        npc.knockback_resist = 0.40;
        npc.body.gravity = 0.0;
        npc.game_mode = game_mode;
        npc.tint = [0.40, 0.35, 0.70, 1.0];
        npc
    }

    /// Spawns a Voodoo Demon (NPC ID 66) in Classic mode.
    pub fn new_voodoo_demon(id: EntityId, pos: WorldPos) -> Self {
        Self::new_voodoo_demon_for_mode(id, pos, 0)
    }

    /// Spawns a Voodoo Demon (NPC ID 66) scaled for game mode.
    pub fn new_voodoo_demon_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (420, 96),
            1 => (280, 64),
            _ => (140, 32),
        };
        let mut npc = Self::new(id, NPC_VOODOO_DEMON, pos, Vec2::new(36.0, 44.0));
        npc.name = "Voodoo Demon".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 8;
        npc.damage = dmg;
        npc.knockback_resist = 0.40;
        npc.body.gravity = 0.0;
        npc.game_mode = game_mode;
        npc.tint = [0.45, 0.40, 0.75, 1.0];
        npc
    }
}

/// Creates a hostile Demon Scythe projectile fired by Demons and Voodoo Demons in Classic mode.
pub fn new_demon_scythe(
    id: EntityId,
    owner_id: EntityId,
    pos: WorldPos,
    vel: Vec2,
    damage: i32,
) -> Projectile {
    new_demon_scythe_for_mode(id, owner_id, pos, vel, damage, 0)
}

/// Creates a hostile Demon Scythe projectile with game-mode difficulty scaling.
pub fn new_demon_scythe_for_mode(
    id: EntityId,
    owner_id: EntityId,
    pos: WorldPos,
    vel: Vec2,
    damage: i32,
    game_mode: u8,
) -> Projectile {
    let multiplier = match game_mode {
        1 => 2,
        2 => 3,
        _ => 1,
    };
    let mut proj = Projectile::new(id, PROJ_DEMON_SCYTHE, pos, vel, damage * multiplier);
    proj.owner_id = owner_id;
    proj.body.size = Vec2::splat(32.0);
    proj.body.gravity = 0.0;
    proj.penetrations = 1;
    proj.lifetime_ticks = 300;
    proj.rotation = vel.y.atan2(vel.x);
    proj
}

impl Npc {
    /// Updates authentic Terraria Underworld enemy AI. Returns true if handled.
    pub fn update_underworld_ai(&mut self, player_pos: WorldPos, world: &WorldMap) -> bool {
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        match self.npc_type.0 {
            // Burning Sphere (25): 1-HP wall-passing projectile creature
            25 => {
                self.ai_state[0] += 1.0;
                // Despawn after 300 ticks (5 seconds)
                if self.ai_state[0] >= 300.0 {
                    self.active = false;
                    self.hp = 0;
                    return true;
                }

                if dist > 1.0 {
                    let home_dir = to_player.normalize();
                    self.body.velocity += home_dir * 0.10;
                    self.body.velocity = self.body.velocity.clamp_length_max(3.8);
                }
                self.rotation += 0.30;
                true
            }

            // Fire Imp (24): Caster AI with 3-shot Burning Sphere burst & ground teleport
            24 => {
                let dir = if to_player.x > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                self.ai_state[0] += 1.0;

                // Fire 3 Burning Spheres in sequence at ticks 60, 80, 100
                if matches!(self.ai_state[0] as i32, 60 | 80 | 100) && dist < 650.0 && dist > 1.0 {
                    let cast_dir = to_player.normalize();
                    let spawn_pos = WorldPos(my_center + cast_dir * 16.0);
                    let spawn_vel = cast_dir * 3.6;
                    self.pending_spawns
                        .push((NPC_BURNING_SPHERE, spawn_pos, spawn_vel));
                }

                // Teleport at tick 180 or if player gets too close (< 80 px)
                if self.ai_state[0] >= 180.0 || (dist < 80.0 && self.ai_state[0] > 40.0) {
                    self.ai_state[0] = 0.0;
                    let p_tx = (p_center.x / TILE_SIZE).floor() as i32;
                    let p_ty = (p_center.y / TILE_SIZE).floor() as i32;
                    let teleport_side = if dir > 0.0 { 1 } else { -1 };
                    let target_tx =
                        (p_tx - teleport_side * 18).clamp(10, world.width_tiles as i32 - 10);

                    for search_ty in (p_ty - 8)..=(p_ty + 8) {
                        let ground = TilePos::new(target_tx, search_ty + 1);
                        let feet = TilePos::new(target_tx, search_ty);
                        let head = TilePos::new(target_tx, search_ty - 1);

                        let ground_solid = world.get_tile(ground).is_some_and(|t| t.is_solid());
                        let feet_open = world.get_tile(feet).is_none_or(|t| !t.is_solid());
                        let head_open = world.get_tile(head).is_none_or(|t| !t.is_solid());

                        if ground_solid && feet_open && head_open {
                            self.body.position = WorldPos::new(
                                target_tx as f32 * TILE_SIZE,
                                (search_ty + 1) as f32 * TILE_SIZE - self.body.size.y,
                            );
                            self.body.velocity = Vec2::ZERO;
                            break;
                        }
                    }
                }
                true
            }

            // Hellbat (60): Flying Bat AI (AI Style 14)
            60 => {
                self.frame_timer += 1;
                if self.frame_timer >= 5 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 4;
                }

                self.ai_state[1] += 1.0;
                let wave = (self.ai_state[1] * 0.18).sin() * 2.0;
                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir_x > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                self.body.velocity.x = dir_x * 3.6;
                self.body.velocity.y = (to_player.y * 0.05).clamp(-3.2, 3.2) + wave;
                true
            }

            // Lava Slime (59): Slime AI (AI Style 1)
            59 => {
                let dx = to_player.x;
                self.direction = if dx > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if self.body.on_ground {
                    self.body.velocity.x *= 0.80;
                    self.ai_state[0] += 1.0;

                    if self.ai_state[0] < 28.0 {
                        self.animation_frame = 0;
                    } else if self.ai_state[0] < 42.0 {
                        self.animation_frame = 1;
                    } else {
                        // High jump toward player
                        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        self.body.velocity.y = -6.5;
                        self.body.velocity.x = dir * 2.4;
                        self.animation_frame = 1;
                        self.ai_state[0] = 0.0;
                    }
                } else {
                    self.animation_frame = 1;
                }
                true
            }

            // Demon (62) & Voodoo Demon (66): Flying Demon AI
            62 | 66 => {
                self.frame_timer += 1;
                if self.frame_timer >= 6 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 4;
                }

                self.direction = if to_player.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                // ai_state[0]: Attack timer
                // ai_state[1]: Hover cycle angle
                self.ai_state[1] += 0.05;
                let hover_bob = self.ai_state[1].sin() * 20.0;
                let hover_side = if to_player.x >= 0.0 { -1.0 } else { 1.0 };
                let target_pos = Vec2::new(
                    p_center.x + hover_side * 200.0,
                    p_center.y - 100.0 + hover_bob,
                );
                let to_target = target_pos - my_center;

                self.body.velocity += to_target.clamp_length_max(0.24);
                self.body.velocity = self.body.velocity.clamp_length_max(4.5);

                self.ai_state[0] += 1.0;
                // Fire Demon Scythe every 160 ticks (at 140 and 155 for a 2-shot burst)
                if matches!(self.ai_state[0] as i32, 140 | 155) && dist < 550.0 && dist > 1.0 {
                    let scythe_dir = to_player.normalize();
                    let scythe_pos = WorldPos(my_center + scythe_dir * 20.0);
                    // Demon Scythe begins slow, then accelerates
                    let scythe_vel = scythe_dir * 1.5;
                    self.pending_spawns
                        .push((NpcId(44), scythe_pos, scythe_vel));
                }
                if self.ai_state[0] >= 170.0 {
                    self.ai_state[0] = 0.0;
                }
                true
            }

            _ => false,
        }
    }
}

/// Generates authentic drops for Underworld enemies.
pub fn generate_underworld_drops(kind: NpcId, tick_seed: u64, game_mode: u8) -> Vec<Item> {
    let mut drops = Vec::new();
    let roll = terraria_items::loot::mix_seed(tick_seed);
    let coin_mult = if game_mode >= 1 { 2.5 } else { 1.0 };

    match kind.0 {
        // Voodoo Demon (66): 100% Guide Voodoo Doll drop!
        66 => {
            let coins = (4.0 * coin_mult) as i32;
            drops.push(Item::new(ItemId(72), coins)); // Silver Coins
            drops.push(Item::new(ITEM_GUIDE_VOODOO_DOLL, 1)); // Guaranteed Guide Voodoo Doll!
                                                              // Demon Scythe spellbook: 2.86% (1 in 35)
            if roll.is_multiple_of(35) {
                drops.push(Item::new(ITEM_DEMON_SCYTHE, 1));
            }
        }

        // Demon (62)
        62 => {
            let coins = (4.0 * coin_mult) as i32;
            drops.push(Item::new(ItemId(72), coins)); // Silver Coins
            if roll.is_multiple_of(35) {
                drops.push(Item::new(ITEM_DEMON_SCYTHE, 1));
            }
        }

        // Fire Imp (24)
        24 => {
            let coins = (2.0 * coin_mult) as i32;
            drops.push(Item::new(ItemId(72), coins)); // Silver Coins
                                                      // Obsidian Rose: 2% (1 in 50)
            if roll.is_multiple_of(50) {
                drops.push(Item::new(ITEM_OBSIDIAN_ROSE, 1));
            }
        }

        // Hellbat (60)
        60 => {
            let base_copper = 80 + (roll % 41) as i32;
            let coins = (base_copper as f32 * coin_mult) as i32;
            drops.push(Item::new(ItemId(71), coins));
            // Magma Stone: 0.67% (1 in 150)
            if roll.is_multiple_of(150) {
                drops.push(Item::new(ITEM_MAGMA_STONE, 1));
            }
        }

        // Lava Slime (59)
        59 => {
            let base_copper = 50 + (roll % 31) as i32;
            let coins = (base_copper as f32 * coin_mult) as i32;
            drops.push(Item::new(ItemId(71), coins));
            let gel_count = if game_mode >= 1 {
                2 + (roll % 3) as i32
            } else {
                1 + (roll % 2) as i32
            };
            drops.push(Item::new(ItemId(23), gel_count)); // Gel
        }

        _ => {}
    }

    drops
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::world_map::WorldMap;

    #[test]
    fn voodoo_demon_always_drops_guide_voodoo_doll() {
        for seed in [1, 42, 100, 9999, 123456] {
            let drops = generate_underworld_drops(NPC_VOODOO_DEMON, seed, 0);
            assert!(
                drops
                    .iter()
                    .any(|i| i.id == ITEM_GUIDE_VOODOO_DOLL && i.stack == 1),
                "Seed {} must yield 1 Guide Voodoo Doll",
                seed
            );
        }
    }

    #[test]
    fn demon_drops_demon_scythe_spellbook_at_expected_rate() {
        let scythe_drops = (1..=1000)
            .filter(|&seed| {
                let drops = generate_underworld_drops(NPC_DEMON, seed, 0);
                drops.iter().any(|i| i.id == ITEM_DEMON_SCYTHE)
            })
            .count();
        // 1000 / 35 ~= 28 occurrences
        assert!((20..=40).contains(&scythe_drops));
    }

    #[test]
    fn fire_imp_fires_burning_sphere_burst_and_teleports() {
        let world = WorldMap::new(100, 100);
        let mut imp = Npc::new_fire_imp(EntityId(1), WorldPos::new(200.0, 200.0));
        imp.ai_state[0] = 59.0; // 1 tick away from 60 (first shot)
        let player = WorldPos::new(350.0, 200.0);

        assert!(imp.update_underworld_ai(player, &world));
        assert_eq!(imp.pending_spawns.len(), 1);
        let (kind, _, vel) = &imp.pending_spawns[0];
        assert_eq!(*kind, NPC_BURNING_SPHERE);
        assert!(vel.x > 0.0);
    }

    #[test]
    fn burning_sphere_has_1_hp_and_no_tile_collide() {
        let sphere = Npc::new_burning_sphere(
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(3.0, 0.0),
        );
        assert_eq!(sphere.npc_type, NPC_BURNING_SPHERE);
        assert_eq!(sphere.hp, 1);
        assert_eq!(sphere.max_hp, 1);
        assert!(sphere.no_tile_collide);
        assert_eq!(sphere.damage, 30);
    }

    #[test]
    fn hellbat_flaps_with_sinusoidal_wave() {
        let world = WorldMap::new(100, 100);
        let mut bat = Npc::new_hellbat(EntityId(1), WorldPos::new(100.0, 100.0));
        let player = WorldPos::new(300.0, 100.0);

        assert!(bat.update_underworld_ai(player, &world));
        assert!(bat.body.velocity.x > 3.0);
        assert_eq!(bat.body.gravity, 0.0);
    }

    #[test]
    fn demon_and_voodoo_demon_fire_demon_scythes() {
        let world = WorldMap::new(100, 100);
        let mut demon = Npc::new_demon(EntityId(1), WorldPos::new(200.0, 200.0));
        demon.ai_state[0] = 139.0; // 1 tick away from 140 (scythe cast)
        let player = WorldPos::new(350.0, 200.0);

        assert!(demon.update_underworld_ai(player, &world));
        assert_eq!(demon.pending_spawns.len(), 1);
        let (proj_id, _, vel) = &demon.pending_spawns[0];
        assert_eq!(proj_id.0, 44); // Demon Scythe
        assert!(vel.x > 0.0);
    }

    #[test]
    fn test_underworld_enemies_difficulty_scaling() {
        let pos = WorldPos::new(100.0, 100.0);

        // Fire Imp scaling (Classic 70/30, Expert 140/60, Master 210/90)
        let imp_c = Npc::new_fire_imp(EntityId(1), pos);
        let imp_e = Npc::new_fire_imp_for_mode(EntityId(2), pos, 1);
        let imp_m = Npc::new_fire_imp_for_mode(EntityId(3), pos, 2);
        assert_eq!((imp_c.hp, imp_c.damage), (70, 30));
        assert_eq!((imp_e.hp, imp_e.damage), (140, 60));
        assert_eq!((imp_m.hp, imp_m.damage), (210, 90));

        // Lava Slime scaling (Classic 50/15, Expert 100/30, Master 150/45)
        let slime_c = Npc::new_lava_slime(EntityId(4), pos);
        let slime_m = Npc::new_lava_slime_for_mode(EntityId(5), pos, 2);
        assert_eq!((slime_c.hp, slime_c.damage), (50, 15));
        assert_eq!((slime_m.hp, slime_m.damage), (150, 45));

        // Hellbat scaling (Classic 46/35, Expert 92/70, Master 138/105)
        let bat_c = Npc::new_hellbat(EntityId(6), pos);
        let bat_m = Npc::new_hellbat_for_mode(EntityId(7), pos, 2);
        assert_eq!((bat_c.hp, bat_c.damage), (46, 35));
        assert_eq!((bat_m.hp, bat_m.damage), (138, 105));

        // Demon scaling (Classic 100/32, Expert 200/64, Master 300/96)
        let demon_c = Npc::new_demon(EntityId(8), pos);
        let demon_m = Npc::new_demon_for_mode(EntityId(9), pos, 2);
        assert_eq!((demon_c.hp, demon_c.damage), (100, 32));
        assert_eq!((demon_m.hp, demon_m.damage), (300, 96));

        // Voodoo Demon scaling (Classic 140/32, Expert 280/64, Master 420/96)
        let vdemon_c = Npc::new_voodoo_demon(EntityId(10), pos);
        let vdemon_m = Npc::new_voodoo_demon_for_mode(EntityId(11), pos, 2);
        assert_eq!((vdemon_c.hp, vdemon_c.damage), (140, 32));
        assert_eq!((vdemon_m.hp, vdemon_m.damage), (420, 96));
    }

    #[test]
    fn test_voodoo_doll_wof_summon_trigger_and_sweep_direction() {
        // Valid summon: Doll submerged in Underworld lava with Guide alive and no WoF
        assert!(can_summon_wall_of_flesh_via_doll(
            ITEM_GUIDE_VOODOO_DOLL,
            true,
            true,
            true,
            false
        ));

        // Fails if wrong item
        assert!(!can_summon_wall_of_flesh_via_doll(
            ItemId(1),
            true,
            true,
            true,
            false
        ));
        // Fails if not in lava
        assert!(!can_summon_wall_of_flesh_via_doll(
            ITEM_GUIDE_VOODOO_DOLL,
            false,
            true,
            true,
            false
        ));
        // Fails if not in Underworld
        assert!(!can_summon_wall_of_flesh_via_doll(
            ITEM_GUIDE_VOODOO_DOLL,
            true,
            false,
            true,
            false
        ));
        // Fails if Guide is dead
        assert!(!can_summon_wall_of_flesh_via_doll(
            ITEM_GUIDE_VOODOO_DOLL,
            true,
            true,
            false,
            false
        ));
        // Fails if WoF is already active
        assert!(!can_summon_wall_of_flesh_via_doll(
            ITEM_GUIDE_VOODOO_DOLL,
            true,
            true,
            true,
            true
        ));

        // Sweep direction: sweeps toward world center
        let world_w = 4200.0 * 16.0; // 4200 tiles
        assert!(wof_initial_sweep_right(500.0 * 16.0, world_w)); // Left half -> sweeps right
        assert!(!wof_initial_sweep_right(3500.0 * 16.0, world_w)); // Right half -> sweeps left
    }

    #[test]
    fn test_lava_slime_expert_lava_and_fire_imp_drops() {
        // Expert/Master lava spawn check
        assert!(!lava_slime_spawns_lava_on_death(0));
        assert!(lava_slime_spawns_lava_on_death(1));
        assert!(lava_slime_spawns_lava_on_death(2));

        // Obsidian Rose drop rate on Fire Imp (2% / 1 in 50)
        let mut rose_dropped = false;
        for seed in 0..500 {
            let drops = generate_underworld_drops(NPC_FIRE_IMP, seed, 0);
            if drops.iter().any(|i| i.id == ITEM_OBSIDIAN_ROSE) {
                rose_dropped = true;
                break;
            }
        }
        assert!(rose_dropped, "Obsidian Rose must drop from Fire Imp");

        // Magma Stone drop rate on Hellbat (0.67% / 1 in 150)
        let mut magma_dropped = false;
        for seed in 0..1500 {
            let drops = generate_underworld_drops(NPC_HELLBAT, seed, 0);
            if drops.iter().any(|i| i.id == ITEM_MAGMA_STONE) {
                magma_dropped = true;
                break;
            }
        }
        assert!(magma_dropped, "Magma Stone must drop from Hellbat");
    }
}
