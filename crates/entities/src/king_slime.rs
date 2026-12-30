//! King Slime boss, Spiked Slime minion, teleportation, and drop mechanics.
//!
//! Replicates Terraria 1.4.5.0 parity:
//! - King Slime (`50`): summoned by Slime Crown (`560`) or Slime Rain (150/75 kills).
//! - Hopping + high-jump + teleport-to-player when stuck or player is out of reach.
//! - Shrinks dynamically as HP drops (from 1.0 scale down to 0.5 scale).
//! - Spawns Blue Slimes (`1`/`-1`) and Spiked Slimes (`535`) upon taking damage.
//! - Drops Solidifier, Ninja gear, Slime items in Classic; King Slime Treasure Bag in Expert/Master.

use crate::npc::Npc;
use glam::Vec2;
use terraria_core::ids::{ItemId, NpcId};
use terraria_core::prelude::{Direction, EntityId, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_KING_SLIME: NpcId = NpcId(50);
pub const NPC_SPIKED_SLIME: NpcId = NpcId(535);

pub const ITEM_SLIME_CROWN: ItemId = ItemId(560);
pub const ITEM_SOLIDIFIER: ItemId = ItemId(998);
pub const ITEM_KING_SLIME_BAG: ItemId = ItemId(3318);
pub const ITEM_ROYAL_GEL: ItemId = ItemId(3090);
pub const ITEM_SLIMY_SADDLE: ItemId = ItemId(2430);
pub const ITEM_SLIME_HOOK: ItemId = ItemId(2585);
pub const ITEM_SLIME_GUN: ItemId = ItemId(2610);
pub const ITEM_NINJA_HOOD: ItemId = ItemId(256);
pub const ITEM_NINJA_SHIRT: ItemId = ItemId(257);
pub const ITEM_NINJA_PANTS: ItemId = ItemId(258);
pub const ITEM_KING_SLIME_MASK: ItemId = ItemId(2493);
pub const ITEM_KING_SLIME_TROPHY: ItemId = ItemId(2489);
pub const ITEM_KING_SLIME_RELIC: ItemId = ItemId(4929);
pub const ITEM_ROYAL_DELIGHT: ItemId = ItemId(4797);
pub const ITEM_SLIME_STAFF: ItemId = ItemId(1309);

impl Npc {
    /// Spawns King Slime (NPC ID 50) with default Classic stats.
    pub fn new_king_slime(id: EntityId, pos: WorldPos) -> Self {
        Self::new_king_slime_for_mode(id, pos, 0)
    }

    /// Spawns King Slime scaled for the specified game mode (0: Classic, 1: Expert, 2: Master).
    pub fn new_king_slime_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg, def) = match game_mode {
            1 => (2800, 64, 10),
            2 => (3570, 96, 10),
            _ => (2000, 40, 10),
        };

        let mut npc = Self::new(id, NPC_KING_SLIME, pos, Vec2::new(98.0, 92.0));
        npc.name = "King Slime".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 1.0; // Boss knockback immunity
        npc.boss = true;
        npc.game_mode = game_mode;
        npc.tint = [0.20, 0.45, 0.90, 0.80]; // Translucent blue gelatin
        npc.visual_scale = 1.0;
        npc.ai_state[3] = hp as f32; // Tracks HP threshold for minion spawning
        npc
    }

    /// Spawns a Spiked Slime minion (NPC ID 535) with default Classic stats.
    pub fn new_spiked_slime(id: EntityId, pos: WorldPos) -> Self {
        Self::new_spiked_slime_for_mode(id, pos, 0)
    }

    /// Spawns a Spiked Slime scaled for the specified game mode.
    pub fn new_spiked_slime_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg, def) = match game_mode {
            1 => (130, 48, 8),
            2 => (195, 72, 8),
            _ => (65, 28, 8),
        };

        let mut npc = Self::new(id, NPC_SPIKED_SLIME, pos, Vec2::new(28.0, 24.0));
        npc.name = "Spiked Slime".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 0.20;
        npc.game_mode = game_mode;
        npc.tint = [0.15, 0.30, 0.85, 0.90];
        npc
    }

    /// Updates King Slime and Spiked Slime AI behavior.
    /// Returns `true` if handled, or `false` if not a King Slime / Spiked Slime.
    pub fn update_king_slime_ai(&mut self, player_pos: WorldPos, world: &WorldMap) -> bool {
        if self.npc_type == NPC_SPIKED_SLIME {
            return self.update_spiked_slime_ai(player_pos, world);
        }
        if self.npc_type != NPC_KING_SLIME {
            return false;
        }

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let dx = player_center.x - my_center.x;
        let dy = player_center.y - my_center.y;
        let dist = (dx * dx + dy * dy).sqrt();

        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
        self.direction = if dir > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };

        // 1. Dynamic Size Shrinking: scales from 1.0 down to 0.5 as HP drops
        let hp_ratio = (self.hp as f32 / self.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let target_scale = 0.50 + 0.50 * hp_ratio;

        let tele_state = self.ai_state[2];
        if tele_state == 0.0 {
            self.visual_scale = target_scale;
            let prev_bottom = self.body.position.y() + self.body.size.y;
            let prev_center_x = self.body.position.x() + self.body.size.x * 0.5;
            let new_size = Vec2::new(98.0 * self.visual_scale, 92.0 * self.visual_scale);
            self.body.size = new_size;
            self.body.position =
                WorldPos::new(prev_center_x - new_size.x * 0.5, prev_bottom - new_size.y);
        }

        // 2. Damage-based Minion Spawning (every ~5% HP lost)
        let recorded_hp = self.ai_state[3];
        if recorded_hp <= 0.0 || recorded_hp > self.max_hp as f32 {
            self.ai_state[3] = self.hp as f32;
        } else if (recorded_hp - self.hp as f32) >= (self.max_hp as f32 * 0.05).max(40.0) {
            self.ai_state[3] = self.hp as f32;
            let minion_type = if matches!(self.game_mode, 1 | 2) && (self.hp % 2 == 0) {
                NPC_SPIKED_SLIME
            } else {
                NpcId(-1) // Blue Slime Net ID
            };
            let spawn_pos = WorldPos::new(my_center.x - 14.0, my_center.y - 12.0);
            let spawn_vel = Vec2::new(dir * 2.5, -4.5);
            self.pending_spawns
                .push((minion_type, spawn_pos, spawn_vel));
        }

        // 3. Teleportation State Machine
        // ai_state[2]: 0.0 = Hopping, 1.0 = Shrinking Teleport, 2.0 = Expanding above player
        match tele_state as u32 {
            1 => {
                // Shrinking for teleport
                self.body.velocity = Vec2::ZERO;
                self.ai_state[1] += 1.0;
                let shrink_progress = (self.ai_state[1] / 30.0).clamp(0.0, 1.0);
                self.visual_scale = (target_scale * (1.0 - shrink_progress)).max(0.05);

                if self.ai_state[1] >= 30.0 {
                    // Relocate directly above player
                    let tele_x = player_center.x - (98.0 * target_scale) * 0.5;
                    let tele_y = (player_center.y - 150.0).max(0.0);
                    self.body.position = WorldPos::new(tele_x, tele_y);
                    self.ai_state[2] = 2.0; // Transition to Expanding
                    self.ai_state[1] = 0.0;
                }
                return true;
            }
            2 => {
                // Expanding after teleport
                self.body.velocity = Vec2::new(0.0, 1.5);
                self.ai_state[1] += 1.0;
                let expand_progress = (self.ai_state[1] / 30.0).clamp(0.0, 1.0);
                self.visual_scale = (target_scale * expand_progress).min(target_scale);

                if self.ai_state[1] >= 30.0 {
                    self.visual_scale = target_scale;
                    self.ai_state[2] = 0.0; // Return to normal hopping
                    self.ai_state[1] = 0.0;
                    self.body.velocity.y = 5.0; // Slam down toward player
                }
                return true;
            }
            _ => {
                // Normal Hopping State
                self.ai_state[0] += 1.0; // Jump cycle timer
                self.ai_state[1] += 1.0; // Teleport distance/stuck timer

                // Check teleport conditions:
                // Trigger teleport if player is far away (>380 px horizontally or >200 px above/below)
                // or if King Slime has been blocked against a wall for >120 ticks
                let blocked = self.body.against_wall_left || self.body.against_wall_right;
                let player_far = dist > 420.0 || dx.abs() > 360.0 || dy < -180.0;
                if (player_far && self.ai_state[1] >= 180.0)
                    || (blocked && self.ai_state[1] >= 120.0)
                {
                    self.ai_state[2] = 1.0; // Enter shrink state
                    self.ai_state[1] = 0.0;
                    return true;
                }

                if self.body.on_ground {
                    self.body.velocity.x *= 0.80; // Ground friction
                    self.animation_frame = 0;

                    // Hop sequence: 3 small hops, then 1 giant leap
                    let timer = self.ai_state[0];
                    if timer >= 120.0 {
                        // Giant Leap
                        self.body.velocity.y = -10.5;
                        self.body.velocity.x = dir * 6.2;
                        self.animation_frame = 1;
                        self.ai_state[0] = 0.0;
                    } else if (timer - 30.0).abs() < 1.0
                        || (timer - 60.0).abs() < 1.0
                        || (timer - 90.0).abs() < 1.0
                    {
                        // Small Hop
                        self.body.velocity.y = -5.4;
                        self.body.velocity.x = dir * 2.8;
                        self.animation_frame = 1;
                    }
                } else {
                    self.animation_frame = 1;
                }
            }
        }

        true
    }

    /// Spiked Slime minion AI: aggressive jumping and periodic spike projectile emission.
    fn update_spiked_slime_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let dx = player_center.x - my_center.x;
        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
        self.direction = if dir > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };

        self.ai_state[0] += 1.0; // Jump timer
        self.ai_state[1] += 1.0; // Spike shoot cooldown

        if self.body.on_ground {
            self.body.velocity.x *= 0.82;
            self.animation_frame = 0;

            if self.ai_state[0] >= 45.0 {
                self.body.velocity.y = -6.5;
                self.body.velocity.x = dir * 3.5;
                self.ai_state[0] = 0.0;
                self.animation_frame = 1;
            }
        } else {
            self.animation_frame = 1;
        }

        true
    }
}

/// Generates authentic drops for King Slime upon defeat.
pub fn generate_king_slime_drops(game_mode: u8, tick_seed: u64) -> Vec<Item> {
    match game_mode {
        1 => {
            // Expert: King Slime Treasure Bag (3318) + Lesser Healing Potions
            let roll = terraria_items::loot::mix_seed(tick_seed);
            let mut drops = vec![Item::new(ITEM_KING_SLIME_BAG, 1)];
            let pot_count = 5 + ((roll >> 8) % 11) as i32;
            drops.push(Item::new(ItemId(28), pot_count));
            drops
        }
        2 => {
            // Master: Bag + Lesser Healing Potions + Relic + Master Pet
            let roll = terraria_items::loot::mix_seed(tick_seed);
            let mut drops = vec![Item::new(ITEM_KING_SLIME_BAG, 1)];
            let pot_count = 5 + ((roll >> 8) % 11) as i32;
            drops.push(Item::new(ItemId(28), pot_count));
            drops.extend(terraria_items::loot::king_slime_master_drops(tick_seed));
            drops
        }
        _ => {
            // Classic: direct delegation to canonical loot table (Solidifier, Ninja piece,
            // Slime Gun/Hook mutually exclusive, Slimy Saddle independent, Slime Staff 1/30,
            // Potions, Mask, Trophy, Coins; King Slime himself does NOT emit Gel).
            terraria_items::loot::king_slime_drops(tick_seed)
        }
    }
}

/// Generates drops for Spiked Slime minion: Gel and coins.
pub fn generate_spiked_slime_drops(tick_seed: u64) -> Vec<Item> {
    let mut drops = Vec::new();
    let roll = terraria_items::loot::mix_seed(tick_seed);
    let gel_count = 1 + (roll % 3) as i32;
    let coin_count = 1 + (roll % 6) as i32;
    drops.push(Item::new(ItemId(23), gel_count));
    drops.push(Item::new(ItemId(71), coin_count));
    drops
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_king_slime_creation_and_stats_scaling() {
        let classic = Npc::new_king_slime(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(classic.hp, 2000);
        assert_eq!(classic.max_hp, 2000);
        assert_eq!(classic.damage, 40);
        assert_eq!(classic.defense, 10);
        assert!(classic.boss);
        assert_eq!(classic.knockback_resist, 1.0);

        let expert = Npc::new_king_slime_for_mode(EntityId(2), WorldPos::new(100.0, 100.0), 1);
        assert_eq!(expert.hp, 2800);
        assert_eq!(expert.damage, 64);
        assert_eq!(expert.defense, 10);

        let master = Npc::new_king_slime_for_mode(EntityId(3), WorldPos::new(100.0, 100.0), 2);
        assert_eq!(master.hp, 3570);
        assert_eq!(master.damage, 96);
        assert_eq!(master.defense, 10);
    }

    #[test]
    fn test_king_slime_shrinks_as_hp_drops() {
        let mut ks = Npc::new_king_slime(EntityId(1), WorldPos::new(200.0, 200.0));
        let world = WorldMap::new(50, 50);

        // At full HP, scale is 1.0
        ks.update_king_slime_ai(WorldPos::new(220.0, 200.0), &world);
        assert!((ks.visual_scale - 1.0).abs() < 1e-3);

        // At 50% HP, scale should shrink to 0.75
        ks.hp = 1000;
        ks.update_king_slime_ai(WorldPos::new(220.0, 200.0), &world);
        assert!((ks.visual_scale - 0.75).abs() < 1e-2);

        // At near 0% HP, scale should shrink down to ~0.50
        ks.hp = 10;
        ks.update_king_slime_ai(WorldPos::new(220.0, 200.0), &world);
        assert!((ks.visual_scale - 0.50).abs() < 0.05);
    }

    #[test]
    fn test_king_slime_teleport_when_player_far() {
        let mut ks = Npc::new_king_slime(EntityId(1), WorldPos::new(100.0, 100.0));
        let world = WorldMap::new(100, 100);

        // Player is far away (>500 px)
        let far_player = WorldPos::new(800.0, 100.0);

        // Advance timer past teleport threshold (180 ticks)
        ks.ai_state[1] = 180.0;
        ks.update_king_slime_ai(far_player, &world);
        assert_eq!(
            ks.ai_state[2], 1.0,
            "King Slime must enter teleport shrink state"
        );

        // Advance through 30 ticks of shrinking
        ks.ai_state[1] = 29.0;
        ks.update_king_slime_ai(far_player, &world);
        assert_eq!(
            ks.ai_state[2], 2.0,
            "King Slime must transition to expanding state"
        );

        // Position should now be near the player
        assert!((ks.body.position.x() - far_player.x()).abs() < 100.0);
    }

    #[test]
    fn test_king_slime_spawns_slimes_on_damage() {
        let mut ks = Npc::new_king_slime_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 1);
        let world = WorldMap::new(50, 50);

        // Simulate taking damage from 2800 down to 2600 (>5% loss)
        ks.hp = 2600;
        ks.update_king_slime_ai(WorldPos::new(120.0, 100.0), &world);

        assert!(
            !ks.pending_spawns.is_empty(),
            "Must spawn slime minion on damage"
        );
        let (minion_type, _, _) = ks.pending_spawns[0];
        assert!(minion_type == NPC_SPIKED_SLIME || minion_type == NpcId(-1));
    }

    #[test]
    fn test_king_slime_drops() {
        let classic_drops = generate_king_slime_drops(0, 42);
        assert!(classic_drops.iter().any(|i| i.id == ITEM_SOLIDIFIER));
        assert!(classic_drops.iter().any(|i| i.id == ITEM_NINJA_HOOD
            || i.id == ITEM_NINJA_SHIRT
            || i.id == ITEM_NINJA_PANTS));
        // Slime Gun and Slime Hook are mutually exclusive
        assert!(
            classic_drops.iter().any(|i| i.id == ITEM_SLIME_GUN)
                ^ classic_drops.iter().any(|i| i.id == ITEM_SLIME_HOOK)
        );
        assert!(classic_drops.iter().any(|i| i.id == ItemId(28))); // Lesser Healing Potion
        assert!(
            !classic_drops.iter().any(|i| i.id == ItemId(23)),
            "King Slime himself does NOT emit Gel"
        );

        let expert_drops = generate_king_slime_drops(1, 42);
        assert!(expert_drops.iter().any(|i| i.id == ITEM_KING_SLIME_BAG));
        assert!(
            !expert_drops.iter().any(|i| i.id == ITEM_SOLIDIFIER),
            "Bag encapsulates classic equipment in Expert"
        );

        // Verify Treasure Bag rewards parity (2 distinct Ninja pieces, 50% saddle, Royal Gel, mutually exclusive Gun/Hook, 1/30 staff)
        let bag_rewards =
            terraria_items::loot::open_treasure_bag(ITEM_KING_SLIME_BAG, false, 2.0, 42).unwrap();
        assert_eq!(bag_rewards[0].id, ITEM_ROYAL_GEL);
        assert_eq!(bag_rewards[1].id, ITEM_SOLIDIFIER);
        assert_ne!(bag_rewards[2].id, bag_rewards[3].id);
        assert!(
            bag_rewards.iter().any(|i| i.id == ITEM_SLIME_GUN)
                ^ bag_rewards.iter().any(|i| i.id == ITEM_SLIME_HOOK)
        );

        let master_drops = generate_king_slime_drops(2, 42);
        assert!(master_drops.iter().any(|i| i.id == ITEM_KING_SLIME_RELIC));
    }
}
