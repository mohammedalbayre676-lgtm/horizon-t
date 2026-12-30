//! Deerclops boss, Ice Spike waves, Debris throws, Shadow Hands, and 30-tile aura mechanics.
//!
//! Replicates Terraria 1.4.5.0 parity:
//! - Deerclops (`668`): summoned by Deer Thing (`5120`) in Snow biome or natural midnight blizzard.
//! - Ground boss that steps over 3-tile obstacles and stalks the player.
//! - 30-tile invulnerability aura: completely immune to all damage (`dont_take_damage = true`)
//!   when the player is > 30 tiles away (> 480 px), retaliating with aggressive Shadow Hands.
//! - Attacks with rippling Ice Spike waves, high-arc snow/rubble Debris throws, and Shadow Hands.
//! - Can be summoned and fought during daytime as well as nighttime.
//! - Roaming and despawn: remains during dawn/daytime; if player dies or flees (> 2000 px),
//!   enters a calm roaming state and despawns peacefully without loot after 600 ticks or > 3500 px.
//! - Intimidation roar: inflicts Slow (ID 32) on players within 800 px (~50 tiles).
//! - Death hazard cleanup: clears active Ice Spikes (`961`), Debris (`962`), and Shadow Hands (`965`).
//! - Drops Eye Bone, Eyebrella, Pew-matic Horn, Weather Pain, Deerclops Eyeball in Classic;
//!   Deerclops Treasure Bag in Expert/Master.

use crate::npc::Npc;
use glam::Vec2;
use terraria_core::ids::{ItemId, NpcId, ProjectileId};
use terraria_core::prelude::{Direction, EntityId, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_DEERCLOPS: NpcId = NpcId(668);

pub const PROJ_ICE_SPIKE: ProjectileId = ProjectileId(961);
pub const PROJ_DEBRIS: ProjectileId = ProjectileId(962);
pub const PROJ_SHADOW_HAND: ProjectileId = ProjectileId(965);

pub const ITEM_DEER_THING: ItemId = ItemId(5120);
pub const ITEM_DEERCLOPS_BAG: ItemId = ItemId(5111);
pub const ITEM_EYE_BONE: ItemId = ItemId(5098);
pub const ITEM_EYEBRELLA: ItemId = ItemId(5101);
pub const ITEM_RADIO_THING: ItemId = ItemId(5113);
pub const ITEM_PEW_MATIC_HORN: ItemId = ItemId(5117);
pub const ITEM_WEATHER_PAIN: ItemId = ItemId(5118);
pub const ITEM_HOUNDIUS_SHOOTIUS: ItemId = ItemId(5119);
pub const ITEM_LUCY_THE_AXE: ItemId = ItemId(5095);
pub const ITEM_DEERCLOPS_EYEBALL: ItemId = ItemId(5090);
pub const ITEM_BONE_HELM: ItemId = ItemId(5100);
pub const ITEM_DEERCLOPS_MASK: ItemId = ItemId(5109);
pub const ITEM_DEERCLOPS_TROPHY: ItemId = ItemId(5108);
pub const ITEM_DEERCLOPS_RELIC: ItemId = ItemId(5110);

pub const DEBUFF_SLOW_ID: u16 = 32;
pub const DEBUFF_SLOW_DURATION_CLASSIC: u32 = 720;
pub const DEBUFF_SLOW_DURATION_EXPERT: u32 = 960;
pub const DEBUFF_SLOW_DURATION_MASTER: u32 = 1200;
pub const DEERCLOPS_ROAR_RANGE: f32 = 800.0;

/// Checks whether Deerclops can naturally spawn during a Blizzard at midnight.
/// Terraria 1.4.5.0 parity:
/// - In Snow biome
/// - Weather is a Blizzard (raining in snow biome)
/// - Time is midnight
/// - On Surface layer
/// - Player has >= 9 defense OR >= 200 max HP
/// - No active boss currently alive
pub fn can_spawn_deerclops_blizzard(
    in_snow_biome: bool,
    is_blizzard: bool,
    is_midnight: bool,
    is_surface: bool,
    player_max_hp: i32,
    player_defense: i32,
    boss_alive: bool,
) -> bool {
    in_snow_biome
        && is_blizzard
        && is_midnight
        && is_surface
        && (player_defense >= 9 || player_max_hp >= 200)
        && !boss_alive
}

/// Returns whether a player at the given distance is within range of Deerclops's Slow intimidation roar (~50 tiles / 800 px).
pub fn should_inflict_slow(player_dist: f32) -> bool {
    player_dist <= DEERCLOPS_ROAR_RANGE
}

/// Returns the authentic Slow debuff duration (in ticks) based on game mode.
pub fn deerclops_slow_duration(game_mode: u8) -> u32 {
    match game_mode {
        1 => DEBUFF_SLOW_DURATION_EXPERT,
        2 => DEBUFF_SLOW_DURATION_MASTER,
        _ => DEBUFF_SLOW_DURATION_CLASSIC,
    }
}

/// Cleans up lingering Deerclops hazard projectiles (Ice Spikes 961, Debris 962, Shadow Hands 965) upon defeat.
/// If `deerclops_id` is provided, deactivates projectiles belonging to this Deerclops.
/// If `deerclops_id` is None, deactivates all active Deerclops hazard projectiles.
pub fn cleanup_deerclops_death_hazards(
    projectiles: &mut [crate::projectile::Projectile],
    deerclops_id: Option<EntityId>,
) {
    for proj in projectiles.iter_mut() {
        if !proj.active {
            continue;
        }
        if matches!(proj.proj_type.0, 961 | 962 | 965) {
            if let Some(owner) = deerclops_id {
                if proj.owner_id == owner {
                    proj.active = false;
                }
            } else {
                proj.active = false;
            }
        }
    }
}

impl Npc {
    /// Spawns Deerclops (NPC ID 668) with default Classic stats.
    pub fn new_deerclops(id: EntityId, pos: WorldPos) -> Self {
        Self::new_deerclops_for_mode(id, pos, 0)
    }

    /// Spawns Deerclops scaled for the specified game mode (0: Classic, 1: Expert, 2: Master).
    pub fn new_deerclops_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg, def) = match game_mode {
            1 => (11900, 40, 10),
            2 => (15172, 60, 10),
            _ => (7000, 20, 10),
        };

        let mut npc = Self::new(id, NPC_DEERCLOPS, pos, Vec2::new(80.0, 110.0));
        npc.name = "Deerclops".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.40;
        npc.no_tile_collide = false; // Walks on terrain
        npc.game_mode = game_mode;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Returns whether Deerclops is currently roaming / wandering passively.
    pub fn is_deerclops_roaming(&self) -> bool {
        self.npc_type == NPC_DEERCLOPS && self.ai_state[2] > 0.0
    }

    /// Returns the current roaming timer ticks.
    pub fn deerclops_roam_ticks(&self) -> f32 {
        self.ai_state[2]
    }

    /// Triggers an intimidation roar that inflicts Slow on nearby players.
    pub fn deerclops_roar(&mut self) {
        let center = self.body.center();
        self.pending_roars.push(WorldPos(center));
    }

    /// Cleans up lingering hazard projectiles spawned by this Deerclops upon defeat.
    pub fn cleanup_hazards_on_death(&self, projectiles: &mut [crate::projectile::Projectile]) {
        cleanup_deerclops_death_hazards(projectiles, Some(self.id));
    }

    /// Updates Deerclops AI behavior assuming player is alive.
    /// Returns `true` if handled, or `false` if not Deerclops.
    pub fn update_deerclops_ai(
        &mut self,
        player_pos: WorldPos,
        is_daytime: bool,
        world: &WorldMap,
    ) -> bool {
        self.update_deerclops_ai_with_status(player_pos, is_daytime, true, world)
    }

    /// Updates Deerclops AI behavior with explicit player alive status.
    /// Replicates Terraria 1.4.5.0 parity:
    /// - Stays during dawn/daytime (daylight alone does not despawn).
    /// - If player dies or flees (> 2000 px), enters roaming state (`ai_state[2]` timer, calm walk, no attacks).
    /// - Despawns peacefully without loot after 600 ticks of roaming or if player > 3500 px away.
    /// - Periodic intimidation roar inflicts Slow on players within 800 px.
    /// - 30-tile aura / camper retaliation mode spawns punishing Shadow Hands every 50 ticks.
    /// - Attack cycle includes Ice Spikes, Debris throw, and ground/curving-wave Shadow Hands.
    pub fn update_deerclops_ai_with_status(
        &mut self,
        player_pos: WorldPos,
        _is_daytime: bool,
        player_alive: bool,
        world: &WorldMap,
    ) -> bool {
        if self.npc_type != NPC_DEERCLOPS {
            return false;
        }

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let dx = player_center.x - my_center.x;
        let dy = player_center.y - my_center.y;
        let dist = (dx * dx + dy * dy).sqrt();

        // 1. Roam & Despawn checks
        // Deerclops remains during dawn / daytime (daylight does NOT despawn Deerclops).
        // If the player dies or flees (> 2000 px), Deerclops enters a passive roaming state.
        let player_fled = dist > 2000.0;
        let roaming = !player_alive || player_fled;

        if roaming {
            self.ai_state[2] += 1.0; // Roam timer ticks up
            self.dont_take_damage = false;
            self.tint = [1.0, 1.0, 1.0, 1.0];
            self.ai_state[1] = 0.0; // Cease attack timers

            // If un-engaged for 600 ticks (10s) or player exceeds 3500 px, despawn peacefully without loot
            if self.ai_state[2] >= 600.0 || dist > 3500.0 {
                self.active = false;
                self.despawned_without_loot = true;
                self.loot_generated = true;
                return true;
            }

            // Calm wander in current direction
            let roam_dir = if self.direction == Direction::Right {
                1.0
            } else {
                -1.0
            };
            let walk_speed = 1.2;
            if self.body.on_ground {
                self.body.velocity.x = self.body.velocity.x * 0.80 + (roam_dir * walk_speed) * 0.20;
                if self.body.against_wall_left || self.body.against_wall_right {
                    self.body.velocity.y = -6.8;
                }
                self.frame_timer += 1;
                if self.frame_timer >= 10 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 6;
                }
            }
            return true;
        } else {
            // Player is alive and in range: re-engagement resets roam timer
            if dist <= 1500.0 {
                self.ai_state[2] = 0.0;
            }
        }

        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
        self.direction = if dir > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };

        // 2. Periodic Intimidation Roar (Inflicting Slow on nearby players within 800 px)
        self.spit_ticks += 1;
        let roar_interval = if self.game_mode > 0 { 360 } else { 480 };
        if self.spit_ticks >= roar_interval {
            self.spit_ticks = 0;
            self.deerclops_roar();
        }

        // 3. 30-Tile (480 px) Invulnerability Aura & Camper Retaliation Mode:
        // When player is > 30 tiles away or camping high above, Deerclops becomes completely
        // immune to damage and spawns aggressive Shadow Hands on the camper.
        let camping_far = dist > 480.0 || dy < -220.0;
        if camping_far {
            self.dont_take_damage = true;
            self.tint = [0.45, 0.20, 0.65, 1.0]; // Shadowy purple aura

            // Spawn punishing Shadow Hand every 50 ticks
            self.ai_state[3] += 1.0;
            if self.ai_state[3] >= 50.0 {
                self.ai_state[3] = 0.0;
                let hand_pos = WorldPos::new(player_center.x, player_center.y + 35.0);
                self.pending_spawns
                    .push((NpcId(965), hand_pos, Vec2::new(0.0, -3.5)));
            }
        } else {
            self.dont_take_damage = false;
            self.tint = [1.0, 1.0, 1.0, 1.0];
            self.ai_state[3] = 0.0;
        }

        // 4. Ground Movement & Obstacle Stepping
        let hp_ratio = (self.hp as f32 / self.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let walk_speed = if hp_ratio < 0.50 { 3.5 } else { 2.4 };

        if self.body.on_ground {
            self.body.velocity.x = self.body.velocity.x * 0.80 + (dir * walk_speed) * 0.20;

            // Step over obstacles up to 3 tiles high when blocked against walls
            if self.body.against_wall_left || self.body.against_wall_right {
                self.body.velocity.y = -6.8;
            }

            self.frame_timer += 1;
            if self.frame_timer >= 7 {
                self.frame_timer = 0;
                self.animation_frame = (self.animation_frame + 1) % 6;
            }
        } else {
            self.animation_frame = 2; // Airborne frame
        }

        // 5. Attack Cycle
        // ai_state[0]: attack selector counter
        // ai_state[1]: attack cooldown timer
        self.ai_state[1] += 1.0;
        let attack_interval = if hp_ratio < 0.50 { 110.0 } else { 150.0 };

        if self.ai_state[1] >= attack_interval && self.body.on_ground {
            self.ai_state[1] = 0.0;
            let attack = (self.ai_state[0] as usize) % 3;
            self.ai_state[0] += 1.0;

            match attack {
                0 => {
                    // Attack 0: Ground Ice Spike Wave (Projectile 961)
                    // Ground slam ripples ice spikes in a line toward the player
                    for i in 1..=5 {
                        let offset_x = dir * (i as f32 * 44.0);
                        if let Some(ground) = crate::deer_ice::ice_ground(
                            world,
                            my_center.x + offset_x,
                            self.body.position.y() + self.body.size.y,
                        ) {
                            self.pending_spawns
                                .push((NpcId(961), WorldPos(ground), Vec2::ZERO));
                        }
                    }
                }
                1 => {
                    // Attack 1: Snow / Ice Debris Throw (Projectile 962)
                    // Flings 3 chunks of rubble in high arcs towards player
                    for i in -1..=1 {
                        let spread = i as f32 * 1.8;
                        let debris_vel = Vec2::new(dir * 5.2 + spread, -7.8);
                        let spawn_pos = WorldPos::new(my_center.x, my_center.y - 30.0);
                        self.pending_spawns
                            .push((NpcId(962), spawn_pos, debris_vel));
                    }
                }
                _ => {
                    // Attack 2: Shadow Hand Summon (Projectile 965)
                    let ground_y = self.body.position.y() + self.body.size.y - 10.0;
                    if hp_ratio < 0.50 || self.game_mode > 0 {
                        // Enhanced Curving Wave Mode (Low HP or Expert/Master):
                        // Spawns 3 Shadow Hands spread across angles
                        for i in -1..=1 {
                            let spread_x = i as f32 * 28.0;
                            let hand_pos =
                                WorldPos::new(player_center.x + dir * 15.0 + spread_x, ground_y);
                            let spread_vx = i as f32 * 1.5;
                            let hand_vel =
                                Vec2::new(dir * 3.0 + spread_vx, -4.8 + (i as f32).abs() * 0.6);
                            self.pending_spawns.push((NpcId(965), hand_pos, hand_vel));
                        }
                    } else {
                        // Standard Ground Emergence Mode:
                        let hand_pos = WorldPos::new(player_center.x + dir * 20.0, ground_y);
                        let hand_vel = Vec2::new(dir * 3.0, -4.5);
                        self.pending_spawns.push((NpcId(965), hand_pos, hand_vel));
                    }
                }
            }
        }

        true
    }
}

/// Generates authentic drops for Deerclops upon defeat.
pub fn generate_deerclops_drops(game_mode: u8, tick_seed: u64) -> Vec<Item> {
    match game_mode {
        1 => {
            // Expert: Deerclops Treasure Bag (5111) + Healing Potions
            let roll = terraria_items::loot::mix_seed(tick_seed);
            let mut drops = vec![Item::new(ITEM_DEERCLOPS_BAG, 1)];
            let pot_count = 5 + (roll % 11) as i32;
            drops.push(Item::new(ItemId(188), pot_count));
            drops
        }
        2 => {
            // Master: Bag + Healing Potions + Relic + Master Pet (ITEM_DEERCLOPS_EYEBALL 5090)
            let roll = terraria_items::loot::mix_seed(tick_seed);
            let mut drops = vec![Item::new(ITEM_DEERCLOPS_BAG, 1)];
            let pot_count = 5 + (roll % 11) as i32;
            drops.push(Item::new(ItemId(188), pot_count));
            drops.extend(terraria_items::loot::deerclops_master_drops(tick_seed));
            drops
        }
        _ => {
            // Classic: direct delegation to canonical loot table (independent utility rolls:
            // Eye Bone, Eyebrella, Radio Thing; 1 guaranteed weapon; healing potions; mask; trophy; coins)
            terraria_items::loot::deerclops_drops(tick_seed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projectile::Projectile;

    #[test]
    fn test_deerclops_creation_and_stats() {
        let classic = Npc::new_deerclops(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(classic.hp, 7000);
        assert_eq!(classic.damage, 20);
        assert_eq!(classic.defense, 10);
        assert!(classic.boss);
        assert_eq!(classic.body.gravity, 0.40);
        assert!(!classic.no_tile_collide);

        let expert = Npc::new_deerclops_for_mode(EntityId(2), WorldPos::new(100.0, 100.0), 1);
        assert_eq!(expert.hp, 11900);
        assert_eq!(expert.damage, 40);

        let master = Npc::new_deerclops_for_mode(EntityId(3), WorldPos::new(100.0, 100.0), 2);
        assert_eq!(master.hp, 15172);
        assert_eq!(master.damage, 60);
    }

    #[test]
    fn test_deerclops_invulnerability_when_player_is_far() {
        let mut deer = Npc::new_deerclops(EntityId(1), WorldPos::new(100.0, 100.0));
        let world = WorldMap::new(100, 100);

        // Player is close (150 px < 480 px): Deerclops can take damage
        let close_player = WorldPos::new(250.0, 100.0);
        deer.update_deerclops_ai(close_player, false, &world);
        assert!(
            !deer.dont_take_damage,
            "Must take damage when player is within 30 tiles"
        );

        // Player is far away (>480 px): Deerclops becomes invulnerable
        let far_player = WorldPos::new(800.0, 100.0);
        deer.update_deerclops_ai(far_player, false, &world);
        assert!(
            deer.dont_take_damage,
            "Must become invulnerable when player is >30 tiles away"
        );
        assert_eq!(
            deer.tint[0], 0.45,
            "Must display shadowy purple shield tint"
        );

        // Should retaliate with Shadow Hand spawn
        deer.ai_state[3] = 50.0;
        deer.update_deerclops_ai(far_player, false, &world);
        assert!(
            deer.pending_spawns.iter().any(|(id, _, _)| id.0 == 965),
            "Must spawn Shadow Hand on far player"
        );
    }

    #[test]
    fn test_deerclops_attacks_ice_spikes_and_debris() {
        let mut deer = Npc::new_deerclops(EntityId(1), WorldPos::new(100.0, 100.0));
        deer.body.on_ground = true;
        let world = WorldMap::new(100, 100);
        for x in 0..100 {
            let mut tile = terraria_world::tile::Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            world.set_tile(terraria_core::prelude::TilePos::new(x, 14), tile);
        }
        let player = WorldPos::new(200.0, 100.0);

        // Trigger Attack 0 (Ice Spike Wave)
        deer.ai_state[0] = 0.0;
        deer.ai_state[1] = 150.0;
        deer.update_deerclops_ai(player, false, &world);
        assert!(
            deer.pending_spawns.iter().any(|(id, _, _)| id.0 == 961),
            "Must spawn Ice Spike wave (961)"
        );

        deer.pending_spawns.clear();

        // Trigger Attack 1 (Debris Throw)
        deer.ai_state[1] = 150.0;
        deer.update_deerclops_ai(player, false, &world);
        assert!(
            deer.pending_spawns.iter().any(|(id, _, _)| id.0 == 962),
            "Must spawn Debris throw (962)"
        );
    }

    #[test]
    fn test_deerclops_can_be_fought_at_dawn_and_during_daytime() {
        let mut deer = Npc::new_deerclops(EntityId(1), WorldPos::new(100.0, 100.0));
        let world = WorldMap::new(50, 50);

        for is_day in [false, true, true, false] {
            deer.update_deerclops_ai(WorldPos::new(200.0, 100.0), is_day, &world);
            assert!(
                deer.active,
                "Daylight must not cancel a legal Deer Thing summon"
            );
            assert_eq!(deer.hp, deer.max_hp);
            assert!(!deer.despawned_without_loot);
            assert!(!deer.loot_generated);
        }
    }

    #[test]
    fn test_deerclops_drops() {
        let classic_drops = generate_deerclops_drops(0, 42);
        assert!(classic_drops.iter().any(|i| i.id == ITEM_PEW_MATIC_HORN
            || i.id == ITEM_WEATHER_PAIN
            || i.id == ITEM_HOUNDIUS_SHOOTIUS
            || i.id == ITEM_LUCY_THE_AXE));
        assert!(classic_drops.iter().any(|i| i.id == ItemId(188))); // Healing Potion
        assert!(classic_drops.iter().any(|i| i.id == ItemId(73))); // Gold Coins
                                                                   // Master Pet must NOT drop in Classic
        assert!(!classic_drops.iter().any(|i| i.id == ITEM_DEERCLOPS_EYEBALL));

        let expert_drops = generate_deerclops_drops(1, 42);
        assert!(expert_drops.iter().any(|i| i.id == ITEM_DEERCLOPS_BAG));

        // Verify Treasure Bag rewards parity with loot.rs
        let bag_rewards =
            terraria_items::loot::open_treasure_bag(ITEM_DEERCLOPS_BAG, false, 2.0, 42).unwrap();
        assert_eq!(bag_rewards[0].id, ITEM_BONE_HELM);
        assert!(bag_rewards.iter().any(|i| i.id == ITEM_PEW_MATIC_HORN
            || i.id == ITEM_WEATHER_PAIN
            || i.id == ITEM_HOUNDIUS_SHOOTIUS
            || i.id == ITEM_LUCY_THE_AXE));

        // Verify across seeds that Master mode drops Relic 100% and Master pet (ITEM_DEERCLOPS_EYEBALL) 25%
        let mut pet_dropped = false;
        for seed in 0..50 {
            let master_drops = generate_deerclops_drops(2, seed);
            assert!(master_drops.iter().any(|i| i.id == ITEM_DEERCLOPS_RELIC));
            if master_drops.iter().any(|i| i.id == ITEM_DEERCLOPS_EYEBALL) {
                pet_dropped = true;
            }
        }
        assert!(
            pet_dropped,
            "Master pet Deerclops Eyeball must drop across seeds"
        );
    }

    #[test]
    fn test_can_spawn_deerclops_blizzard() {
        // Valid baseline: Snow biome, Blizzard, Midnight, Surface, def >= 9, no active boss
        assert!(can_spawn_deerclops_blizzard(
            true, true, true, true, 100, 10, false
        ));
        // Valid baseline: def < 9 but HP >= 200
        assert!(can_spawn_deerclops_blizzard(
            true, true, true, true, 200, 0, false
        ));

        // Fails if not snow biome
        assert!(!can_spawn_deerclops_blizzard(
            false, true, true, true, 200, 10, false
        ));
        // Fails if not blizzard
        assert!(!can_spawn_deerclops_blizzard(
            true, false, true, true, 200, 10, false
        ));
        // Fails if not midnight
        assert!(!can_spawn_deerclops_blizzard(
            true, true, false, true, 200, 10, false
        ));
        // Fails if underground
        assert!(!can_spawn_deerclops_blizzard(
            true, true, true, false, 200, 10, false
        ));
        // Fails if player has neither >= 9 def nor >= 200 HP
        assert!(!can_spawn_deerclops_blizzard(
            true, true, true, true, 180, 8, false
        ));
        // Fails if another boss is alive
        assert!(!can_spawn_deerclops_blizzard(
            true, true, true, true, 200, 10, true
        ));
    }

    #[test]
    fn test_deerclops_roam_and_despawn_when_player_leaves() {
        let mut deer = Npc::new_deerclops(EntityId(1), WorldPos::new(100.0, 100.0));
        let world = WorldMap::new(100, 100);

        // When player is near and alive, Deerclops is not roaming
        deer.update_deerclops_ai_with_status(WorldPos::new(200.0, 100.0), false, true, &world);
        assert!(!deer.is_deerclops_roaming());
        assert_eq!(deer.deerclops_roam_ticks(), 0.0);
        assert!(deer.active);

        // When player dies (player_alive = false), Deerclops enters roaming state
        deer.update_deerclops_ai_with_status(WorldPos::new(200.0, 100.0), false, false, &world);
        assert!(deer.is_deerclops_roaming());
        assert_eq!(deer.deerclops_roam_ticks(), 1.0);
        assert!(deer.active);

        // After 600 ticks of roaming, Deerclops despawns peacefully without loot
        for _ in 2..600 {
            deer.update_deerclops_ai_with_status(WorldPos::new(200.0, 100.0), false, false, &world);
            assert!(deer.active);
        }
        // 600th tick triggers despawn
        deer.update_deerclops_ai_with_status(WorldPos::new(200.0, 100.0), false, false, &world);
        assert!(!deer.active);
        assert!(deer.despawned_without_loot);
        assert!(deer.loot_generated);

        // When player flees far (> 3500 px), Deerclops immediately despawns
        let mut deer_fled = Npc::new_deerclops(EntityId(2), WorldPos::new(100.0, 100.0));
        deer_fled.update_deerclops_ai_with_status(
            WorldPos::new(4000.0, 100.0),
            false,
            true,
            &world,
        );
        assert!(!deer_fled.active);
        assert!(deer_fled.despawned_without_loot);
        assert!(deer_fled.loot_generated);
    }

    #[test]
    fn test_deerclops_death_hazards_cleanup() {
        let deer_id = EntityId(42);
        let other_id = EntityId(99);

        let mut projs = vec![
            Projectile::new(
                EntityId(1),
                PROJ_ICE_SPIKE,
                WorldPos::new(10.0, 10.0),
                Vec2::ZERO,
                26,
            ),
            Projectile::new(
                EntityId(2),
                PROJ_DEBRIS,
                WorldPos::new(20.0, 20.0),
                Vec2::ZERO,
                36,
            ),
            Projectile::new(
                EntityId(3),
                PROJ_SHADOW_HAND,
                WorldPos::new(30.0, 30.0),
                Vec2::ZERO,
                20,
            ),
            Projectile::new(
                EntityId(4),
                ProjectileId(1),
                WorldPos::new(40.0, 40.0),
                Vec2::ZERO,
                10,
            ), // Player projectile
            Projectile::new(
                EntityId(5),
                PROJ_ICE_SPIKE,
                WorldPos::new(50.0, 50.0),
                Vec2::ZERO,
                26,
            ), // Other owner
        ];
        projs[0].owner_id = deer_id;
        projs[1].owner_id = deer_id;
        projs[2].owner_id = deer_id;
        projs[3].owner_id = other_id;
        projs[4].owner_id = other_id;

        // Clean up hazards belonging to deer_id
        cleanup_deerclops_death_hazards(&mut projs, Some(deer_id));

        assert!(!projs[0].active, "Deerclops ice spike must be cleared");
        assert!(!projs[1].active, "Deerclops debris must be cleared");
        assert!(!projs[2].active, "Deerclops shadow hand must be cleared");
        assert!(projs[3].active, "Player projectile must remain active");
        assert!(
            projs[4].active,
            "Other owner's ice spike must remain active when filtered by owner"
        );

        // Clean up without owner filter clears any remaining Deerclops hazards
        cleanup_deerclops_death_hazards(&mut projs, None);
        assert!(
            !projs[4].active,
            "Unfiltered cleanup clears all Deerclops hazard projectiles"
        );
        assert!(projs[3].active, "Player projectile still remains active");
    }

    #[test]
    fn test_deerclops_slow_roar_and_shadow_hand_modes() {
        // Slow check range (800 px = ~50 tiles)
        assert!(should_inflict_slow(400.0));
        assert!(should_inflict_slow(800.0));
        assert!(!should_inflict_slow(850.0));

        // Slow debuff duration
        assert_eq!(deerclops_slow_duration(0), DEBUFF_SLOW_DURATION_CLASSIC); // 720
        assert_eq!(deerclops_slow_duration(1), DEBUFF_SLOW_DURATION_EXPERT); // 960
        assert_eq!(deerclops_slow_duration(2), DEBUFF_SLOW_DURATION_MASTER); // 1200

        // Roar pushes center position to pending_roars
        let mut deer = Npc::new_deerclops(EntityId(1), WorldPos::new(100.0, 100.0));
        assert!(deer.pending_roars.is_empty());
        deer.deerclops_roar();
        assert_eq!(deer.pending_roars.len(), 1);

        // Shadow Hand modes:
        let world = WorldMap::new(100, 100);
        let player = WorldPos::new(200.0, 100.0);
        deer.body.on_ground = true;

        // Classic mode (> 50% HP): Attack 2 spawns 1 Shadow Hand
        deer.hp = deer.max_hp;
        deer.ai_state[0] = 2.0; // Attack 2
        deer.ai_state[1] = 150.0;
        deer.pending_spawns.clear();
        deer.update_deerclops_ai(player, false, &world);
        let classic_hands: Vec<_> = deer
            .pending_spawns
            .iter()
            .filter(|(id, _, _)| id.0 == 965)
            .collect();
        assert_eq!(
            classic_hands.len(),
            1,
            "Classic > 50% HP must spawn 1 Shadow Hand"
        );

        // Low HP mode (< 50% HP): Attack 2 spawns curving wave of 3 Shadow Hands
        deer.hp = deer.max_hp / 3;
        deer.ai_state[0] = 2.0; // Attack 2
        deer.ai_state[1] = 150.0;
        deer.pending_spawns.clear();
        deer.update_deerclops_ai(player, false, &world);
        let wave_hands: Vec<_> = deer
            .pending_spawns
            .iter()
            .filter(|(id, _, _)| id.0 == 965)
            .collect();
        assert_eq!(
            wave_hands.len(),
            3,
            "Low HP (< 50%) must spawn 3 curving Shadow Hands"
        );

        // Expert mode: Attack 2 spawns 3 Shadow Hands even at full HP
        let mut expert_deer =
            Npc::new_deerclops_for_mode(EntityId(2), WorldPos::new(100.0, 100.0), 1);
        expert_deer.body.on_ground = true;
        expert_deer.ai_state[0] = 2.0;
        expert_deer.ai_state[1] = 150.0;
        expert_deer.pending_spawns.clear();
        expert_deer.update_deerclops_ai(player, false, &world);
        let expert_hands: Vec<_> = expert_deer
            .pending_spawns
            .iter()
            .filter(|(id, _, _)| id.0 == 965)
            .collect();
        assert_eq!(
            expert_hands.len(),
            3,
            "Expert mode must spawn 3 curving Shadow Hands even at full HP"
        );
    }
}
