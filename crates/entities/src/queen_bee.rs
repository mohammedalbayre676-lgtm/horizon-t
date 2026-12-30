//! Queen Bee boss, Bee minions, stinger barrage, and enraged Underground Jungle mechanics.
//!
//! Replicates Terraria 1.4.5.0 parity:
//! - Queen Bee (`222`): summoned by Abeemination (`1133`) in Jungle or breaking Larva (`231`).
//! - Flying boss with 3-phase cycle: Horizontal Dashes -> Hovering Stinger Barrage -> Bee Spawning.
//! - Speed scales aggressively as HP decreases.
//! - Enrages outside Underground Jungle: speed doubles, dashes continuously without hovering.
//! - Drops Bee weapons, Bee Wax, Hive Wand, Beenades in Classic; Queen Bee Treasure Bag in Expert/Master.

use crate::npc::Npc;
use glam::Vec2;
use terraria_core::ids::{ItemId, NpcId, ProjectileId};
use terraria_core::prelude::{Direction, EntityId, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_QUEEN_BEE: NpcId = NpcId(222);
pub const NPC_BEE: NpcId = NpcId(210);
pub const NPC_BEE_SMALL: NpcId = NpcId(211);

pub const PROJ_STINGER: ProjectileId = ProjectileId(719);

pub const ITEM_ABEEMINATION: ItemId = ItemId(1133);
pub const ITEM_QUEEN_BEE_BAG: ItemId = ItemId(3322);
pub const ITEM_BEE_GUN: ItemId = ItemId(1121);
pub const ITEM_BEE_KEEPER: ItemId = ItemId(1123);
pub const ITEM_THE_BEES_KNEES: ItemId = ItemId(2888);
pub const ITEM_HIVE_WAND: ItemId = ItemId(1129);
pub const ITEM_BEENADE: ItemId = ItemId(1130);
pub const ITEM_BEE_WAX: ItemId = ItemId(2431);
pub const ITEM_BOTTLED_HONEY: ItemId = ItemId(1134);
pub const ITEM_HIVE_PACK: ItemId = ItemId(3333);
pub const ITEM_QUEEN_BEE_MASK: ItemId = ItemId(2108);
pub const ITEM_QUEEN_BEE_TROPHY: ItemId = ItemId(1364);
pub const ITEM_QUEEN_BEE_RELIC: ItemId = ItemId(4928);
pub const ITEM_SPARKLING_HONEY: ItemId = ItemId(4802);

impl Npc {
    /// Spawns Queen Bee (NPC ID 222) with default Classic stats.
    pub fn new_queen_bee(id: EntityId, pos: WorldPos) -> Self {
        Self::new_queen_bee_for_mode(id, pos, 0)
    }

    /// Spawns Queen Bee scaled for the specified game mode (0: Classic, 1: Expert, 2: Master).
    pub fn new_queen_bee_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg, def) = match game_mode {
            1 => (4760, 54, 8),
            2 => (6069, 81, 8),
            _ => (3400, 30, 8),
        };

        let mut npc = Self::new(id, NPC_QUEEN_BEE, pos, Vec2::new(66.0, 66.0));
        npc.name = "Queen Bee".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [1.0, 0.90, 0.20, 1.0];
        npc
    }

    /// Spawns a Bee minion (NPC ID 210 or 211).
    pub fn new_bee_minion(id: EntityId, pos: WorldPos, vel: Vec2, small: bool) -> Self {
        let (kind, hp, dmg, size) = if small {
            (NPC_BEE_SMALL, 10, 12, Vec2::new(10.0, 10.0))
        } else {
            (NPC_BEE, 20, 18, Vec2::new(16.0, 16.0))
        };

        let mut npc = Self::new(id, kind, pos, size);
        npc.name = if small {
            "Small Bee".to_string()
        } else {
            "Bee".to_string()
        };
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 0;
        npc.damage = dmg;
        npc.knockback_resist = 0.0;
        npc.body.gravity = 0.0;
        npc.body.velocity = vel;
        npc.no_tile_collide = true;
        npc.tint = [1.0, 0.85, 0.15, 1.0];
        npc
    }

    /// Updates Queen Bee and Bee minion AI behavior.
    /// Returns `true` if handled, or `false` if not a Queen Bee / Bee minion.
    pub fn update_queen_bee_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if self.npc_type == NPC_BEE || self.npc_type == NPC_BEE_SMALL {
            return self.update_bee_minion_ai(player_pos);
        }
        if self.npc_type != NPC_QUEEN_BEE {
            return false;
        }

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = player_center - my_center;
        let _dist = to_player.length();

        // 1. Enrage Mechanics:
        // Queen Bee enrages if the player is above the underground layer (surface/space)
        let is_underground = (player_center.y / 16.0) >= self.world_surface;
        let enraged = !is_underground;

        let hp_ratio = (self.hp as f32 / self.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let speed_boost = 1.0 + (1.0 - hp_ratio) * 0.80; // Up to +80% speed at low HP
        let enrage_mult = if enraged { 1.8 } else { 1.0 };

        self.direction = if to_player.x >= 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };
        // Mirroring handles facing; vertical speed supplies a bounded upright tilt.
        let facing = if self.direction == Direction::Right {
            1.0
        } else {
            -1.0
        };
        self.rotation = (self.body.velocity.y * 0.04 * facing).clamp(-0.35, 0.35);

        // 2. Multi-Phase Combat Loop:
        // ai_state[0]: Phase (0 = Horizontal Dashes, 1 = Hovering Stinger Barrage, 2 = Bee Spawning)
        // ai_state[1]: Phase timer
        // ai_state[2]: Dash counter
        let phase = self.ai_state[0] as u32;

        match phase {
            0 => {
                // Phase 0: Horizontal Dashes (3 consecutive passes at player level)
                self.defense = 20; // High defense while charging
                self.ai_state[1] += 1.0;

                let dash_speed = (8.5 * speed_boost * enrage_mult).min(18.0);
                let target_y = player_center.y - 10.0;
                let dy = target_y - my_center.y;

                // Vertically align to player height
                self.body.velocity.y += dy.clamp(-0.45, 0.45);
                self.body.velocity.y = self.body.velocity.y.clamp(-6.0, 6.0);

                let dash_dir = if self.ai_state[3] == 0.0 {
                    if to_player.x >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    }
                } else {
                    self.ai_state[3]
                };
                self.ai_state[3] = dash_dir;

                // Accelerate horizontally in charge direction
                self.body.velocity.x = self.body.velocity.x * 0.92 + (dash_dir * dash_speed) * 0.08;
                self.direction = if dash_dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                // Once past the player by at least 180 px horizontally, complete the dash
                let past_player = if dash_dir > 0.0 {
                    my_center.x > player_center.x + 180.0
                } else {
                    my_center.x < player_center.x - 180.0
                };

                if (past_player && self.ai_state[1] >= 40.0)
                    || self.ai_state[1] >= 120.0
                    || self.ai_state[2] >= 3.0
                {
                    self.ai_state[2] += 1.0; // Count successful dash
                    self.ai_state[1] = 0.0;
                    self.ai_state[3] = -dash_dir; // Reverse direction for next dash

                    if self.ai_state[2] >= 3.0 {
                        // After 3 dashes, transition to Phase 1 (or stay in dashes if enraged)
                        self.ai_state[2] = 0.0;
                        self.ai_state[3] = 0.0;
                        if enraged {
                            self.ai_state[0] = 0.0; // Continue dashing uninterrupted when enraged
                        } else {
                            self.ai_state[0] = 1.0; // Stinger barrage
                        }
                    }
                }
            }
            1 => {
                // Phase 1: Hovering Stinger Barrage
                self.defense = 8;
                self.ai_state[1] += 1.0;

                // Hover directly above the player with gentle sway
                let sway = (self.ai_state[1] * 0.04).sin() * 140.0;
                let hover_target = Vec2::new(player_center.x + sway, player_center.y - 180.0);
                let to_hover = hover_target - my_center;

                self.body.velocity += to_hover.clamp_length_max(0.40);
                self.body.velocity = self.body.velocity.clamp_length_max(6.0);

                // Stinger fire cadence scales with remaining HP
                let stinger_cooldown = (35.0 - (1.0 - hp_ratio) * 15.0).max(18.0);
                if self.ai_state[1] % stinger_cooldown < 1.0 {
                    let to_p = player_center - my_center;
                    if to_p.length_squared() > 1.0 {
                        let stinger_vel = to_p.normalize() * 8.5;
                        self.pending_spawns
                            .push((NpcId(719), WorldPos(my_center), stinger_vel));
                    }
                }

                // Barrage lasts ~240 ticks
                if self.ai_state[1] >= 240.0 {
                    self.ai_state[0] = 2.0; // Transition to Bee Spawning
                    self.ai_state[1] = 0.0;
                }
            }
            _ => {
                // Phase 2: Bee Minion Spawning
                self.defense = 12;
                self.ai_state[1] += 1.0;

                // Hover closer to player and vibrate
                let hover_target = Vec2::new(player_center.x, player_center.y - 110.0);
                let to_hover = hover_target - my_center;
                self.body.velocity += to_hover.clamp_length_max(0.30);
                self.body.velocity = self.body.velocity.clamp_length_max(4.5);

                // Spawn a bee every 28 ticks
                if self.ai_state[1] % 28.0 < 1.0 || (self.ai_state[1] - 1.0) % 28.0 < 0.01 {
                    let small = (self.ai_state[1] as u32).is_multiple_of(56);
                    let bee_kind = if small { NPC_BEE_SMALL } else { NPC_BEE };
                    let spread_angle = (self.ai_state[1] * 0.3).cos() * 2.5;
                    let spawn_vel = Vec2::new(spread_angle, -3.5);
                    self.pending_spawns
                        .push((bee_kind, WorldPos(my_center), spawn_vel));
                }

                // After ~120 ticks, return to Phase 0 (Dashes)
                if self.ai_state[1] >= 120.0 {
                    self.ai_state[0] = 0.0;
                    self.ai_state[1] = 0.0;
                    self.ai_state[2] = 0.0;
                }
            }
        }

        true
    }

    /// Bee minion AI: flying swarm that homes directly in on the player.
    fn update_bee_minion_ai(&mut self, player_pos: WorldPos) -> bool {
        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = player_center - my_center;
        let _dist = to_player.length();

        self.frame_timer += 1;
        if self.frame_timer >= 4 {
            self.frame_timer = 0;
            self.animation_frame = (self.animation_frame + 1) % 2;
        }

        if _dist > 1.0 {
            let dir = to_player.normalize();
            self.body.velocity += dir * 0.25;
            self.body.velocity = self.body.velocity.clamp_length_max(4.2);
            self.rotation = dir.y.atan2(dir.x);
        }

        true
    }
}

/// Generates authentic drops for Queen Bee upon defeat.
pub fn generate_queen_bee_drops(game_mode: u8, tick_seed: u64) -> Vec<Item> {
    match game_mode {
        1 => {
            // Expert: Queen Bee Treasure Bag (3322)
            let roll = terraria_items::loot::mix_seed(tick_seed);
            let mut drops = vec![Item::new(ITEM_QUEEN_BEE_BAG, 1)];
            let honey_count = 5 + ((roll >> 8) % 11) as i32;
            drops.push(Item::new(ITEM_BOTTLED_HONEY, honey_count));
            drops
        }
        2 => {
            // Master: Bag + Bottled Honey + Relic + Master Pet
            let roll = terraria_items::loot::mix_seed(tick_seed);
            let mut drops = vec![Item::new(ITEM_QUEEN_BEE_BAG, 1)];
            let honey_count = 5 + ((roll >> 8) % 11) as i32;
            drops.push(Item::new(ITEM_BOTTLED_HONEY, honey_count));
            drops.extend(terraria_items::loot::queen_bee_master_drops(tick_seed));
            drops
        }
        _ => {
            // Classic: direct delegation to canonical loot table
            terraria_items::loot::queen_bee_drops(tick_seed)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn stinger_boundary_emits_once_instead_of_on_two_adjacent_ticks() {
        let mut q = Npc::new_queen_bee(EntityId(1), WorldPos::new(2000.0, 1500.0));
        q.world_surface = 80.0;
        q.ai_state[0] = 1.0;
        q.ai_state[1] = 33.0;
        let world = WorldMap::new(200, 180);
        for _ in 0..5 {
            q.update_queen_bee_ai(WorldPos::new(1600.0, 1700.0), &world);
        }
        assert_eq!(
            q.pending_spawns
                .iter()
                .filter(|(id, _, _)| id.0 == 719)
                .count(),
            1
        );
    }

    #[test]
    fn queen_stays_upright_for_both_horizontal_directions_and_vertical_tilts() {
        use super::*;
        for player_x in [1000.0, 1500.0] {
            for velocity in [
                Vec2::new(-8.0, -4.0),
                Vec2::new(-8.0, 4.0),
                Vec2::new(8.0, -4.0),
                Vec2::new(8.0, 4.0),
            ] {
                let mut q = Npc::new_queen_bee(EntityId(1), WorldPos::new(1200.0, 500.0));
                q.body.velocity = velocity;
                q.update_queen_bee_ai(WorldPos::new(player_x, 500.0), &WorldMap::new(200, 120));
                assert!(q.rotation.is_finite() && q.rotation.abs() <= 0.35);
                assert_eq!(
                    q.direction,
                    if player_x < 1200.0 {
                        Direction::Left
                    } else {
                        Direction::Right
                    }
                );
            }
        }
    }

    use super::*;

    #[test]
    fn test_queen_bee_creation_and_stats_scaling() {
        let classic = Npc::new_queen_bee(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(classic.hp, 3400);
        assert_eq!(classic.damage, 30);
        assert_eq!(classic.defense, 8);
        assert!(classic.boss);
        assert_eq!(classic.body.gravity, 0.0);
        assert!(classic.no_tile_collide);

        let expert = Npc::new_queen_bee_for_mode(EntityId(2), WorldPos::new(100.0, 100.0), 1);
        assert_eq!(expert.hp, 4760);
        assert_eq!(expert.damage, 54);

        let master = Npc::new_queen_bee_for_mode(EntityId(3), WorldPos::new(100.0, 100.0), 2);
        assert_eq!(master.hp, 6069);
        assert_eq!(master.damage, 81);
    }

    #[test]
    fn test_queen_bee_dash_and_stinger_phase_loop() {
        let mut qb = Npc::new_queen_bee(EntityId(1), WorldPos::new(100.0, 5000.0));
        qb.world_surface = 100.0; // Underground
        let world = WorldMap::new(100, 100);
        let player = WorldPos::new(200.0, 5000.0);

        // Starts in Phase 0 (Horizontal Dashes)
        assert_eq!(qb.ai_state[0], 0.0);
        qb.update_queen_bee_ai(player, &world);
        assert!(
            qb.body.velocity.x.abs() > 0.0,
            "Queen Bee must charge horizontally"
        );

        // Simulate 3 completed dashes
        qb.ai_state[2] = 3.0;
        qb.ai_state[1] = 120.0;
        qb.update_queen_bee_ai(player, &world);

        assert_eq!(
            qb.ai_state[0], 1.0,
            "Must transition to Phase 1 (Stinger barrage) after 3 dashes"
        );

        // While in Phase 1, stingers are fired into pending_spawns
        for _ in 0..40 {
            qb.update_queen_bee_ai(player, &world);
        }
        assert!(
            qb.pending_spawns.iter().any(|(id, _, _)| id.0 == 719),
            "Must fire stinger projectile 719"
        );
    }

    #[test]
    fn test_queen_bee_enrage_outside_underground_jungle() {
        let mut qb = Npc::new_queen_bee(EntityId(1), WorldPos::new(100.0, 100.0));
        qb.world_surface = 250.0; // Surface layer is at 250 tiles (4000 px)
        let world = WorldMap::new(100, 100);

        // Player is at surface (y = 500 px < 4000 px)
        let surface_player = WorldPos::new(200.0, 500.0);

        qb.update_queen_bee_ai(surface_player, &world);

        // After completing 3 dashes while enraged, Queen Bee does NOT pause to hover/sting; continues dashing
        qb.ai_state[2] = 3.0;
        qb.ai_state[1] = 60.0;
        qb.update_queen_bee_ai(surface_player, &world);
        assert_eq!(
            qb.ai_state[0], 0.0,
            "Enraged Queen Bee must continue dashing without hovering"
        );
    }

    #[test]
    fn test_queen_bee_bee_spawning_phase() {
        let mut qb = Npc::new_queen_bee(EntityId(1), WorldPos::new(100.0, 5000.0));
        qb.world_surface = 100.0;
        let world = WorldMap::new(100, 100);
        let player = WorldPos::new(200.0, 5000.0);

        // Put in Phase 2 (Bee Spawning)
        qb.ai_state[0] = 2.0;
        qb.ai_state[1] = 27.0; // Trigger spawn interval (increments to 28)
        qb.update_queen_bee_ai(player, &world);

        assert!(
            qb.pending_spawns
                .iter()
                .any(|(id, _, _)| id.0 == 210 || id.0 == 211),
            "Must spawn Bee minion in Phase 2"
        );
    }

    #[test]
    fn test_queen_bee_drops() {
        let classic_drops = generate_queen_bee_drops(0, 42);
        assert!(classic_drops.iter().any(|i| i.id == ITEM_BEE_GUN
            || i.id == ITEM_BEE_KEEPER
            || i.id == ITEM_THE_BEES_KNEES));
        assert!(classic_drops.iter().any(|i| i.id == ITEM_BEE_WAX));
        assert!(classic_drops.iter().any(|i| i.id == ITEM_BOTTLED_HONEY));

        let expert_drops = generate_queen_bee_drops(1, 42);
        assert!(expert_drops.iter().any(|i| i.id == ITEM_QUEEN_BEE_BAG));
        assert!(
            !expert_drops.iter().any(|i| i.id == ITEM_BEE_WAX),
            "Bag encapsulates items in Expert"
        );

        // Verify Treasure Bag rewards parity with loot.rs
        let bag_rewards =
            terraria_items::loot::open_treasure_bag(ITEM_QUEEN_BEE_BAG, false, 2.0, 42).unwrap();
        assert_eq!(bag_rewards[0].id, ITEM_HIVE_PACK);
        assert!(bag_rewards.iter().any(|i| i.id == ITEM_BEE_WAX));
        assert!(bag_rewards.iter().any(|i| i.id == ITEM_BOTTLED_HONEY));
        assert!(bag_rewards.iter().any(|i| i.id == ITEM_BEE_GUN
            || i.id == ITEM_BEE_KEEPER
            || i.id == ITEM_THE_BEES_KNEES));

        let master_drops = generate_queen_bee_drops(2, 42);
        assert!(master_drops.iter().any(|i| i.id == ITEM_QUEEN_BEE_RELIC));
    }
}
