//! Wall of Flesh (WoF) boss encounter, The Hungry, Leech, and Underworld sweep mechanics.
//!
//! Replicates Terraria 1.4.5.0 behaviors for Wall of Flesh (`113` Mouth, `114` Eyes),
//! The Hungry (`115` attached, `116` detached), and Leech (`117` Head, `118` Body, `119` Tail).
//! Features horizontal Underworld sweeping, HP-proportional acceleration, laser firing cadence,
//! Horrified debuff prevention, The Tongue pull mechanics, and authentic drop tables including
//! Pwnhammer (`367`), Class Emblems, and Treasure Bag (`3330`).

use crate::npc::Npc;
use glam::Vec2;
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, ProjectileId, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_WALL_OF_FLESH: NpcId = NpcId(113);
pub const NPC_WALL_OF_FLESH_EYE: NpcId = NpcId(114);
pub const NPC_THE_HUNGRY: NpcId = NpcId(115);
pub const NPC_THE_HUNGRY_DETACHED: NpcId = NpcId(116);
pub const NPC_LEECH_HEAD: NpcId = NpcId(117);
pub const NPC_LEECH_BODY: NpcId = NpcId(118);
pub const NPC_LEECH_TAIL: NpcId = NpcId(119);

pub const PROJ_DEATH_LASER: ProjectileId = ProjectileId(100);
pub const PROJ_THE_TONGUE: ProjectileId = ProjectileId(38);

pub const ITEM_PWNHAMMER: ItemId = ItemId(367);
pub const ITEM_WOF_BAG: ItemId = ItemId(3330);
pub const ITEM_WARRIOR_EMBLEM: ItemId = ItemId(489);
pub const ITEM_RANGER_EMBLEM: ItemId = ItemId(490);
pub const ITEM_SORCERER_EMBLEM: ItemId = ItemId(491);
pub const ITEM_SUMMONER_EMBLEM: ItemId = ItemId(2998);
pub const ITEM_BREAKER_BLADE: ItemId = ItemId(426);
pub const ITEM_CLOCKWORK_ASSAULT_RIFLE: ItemId = ItemId(434);
pub const ITEM_LASER_RIFLE: ItemId = ItemId(514);
pub const ITEM_FIRECRACKER: ItemId = ItemId(4914);
pub const ITEM_DEMON_HEART: ItemId = ItemId(3335);
pub const ITEM_WOF_MASK: ItemId = ItemId(2112);
pub const ITEM_WOF_TROPHY: ItemId = ItemId(1364);
pub const ITEM_WOF_RELIC: ItemId = ItemId(4930);
pub const ITEM_GOAT_SKULL: ItemId = ItemId(4798);
pub const ITEM_GOLD_COIN: ItemId = ItemId(73);
pub const ITEM_HEART: ItemId = ItemId(58);

pub const DEBUFF_HORRIFIED_ID: u16 = 37;
pub const DEBUFF_THE_TONGUE_ID: u16 = 38;

/// Calculates Wall of Flesh horizontal sweep speed based on current HP ratio and game mode.
/// Terraria 1.4.5.0 parity:
/// - Base speed: 1.5 px/tick at 100% HP.
/// - Steady linear ramp up to ~5.0 px/tick as HP drops toward 0%.
/// - In Expert mode at sub-20% HP: sprint acceleration up to 8.0+ px/tick.
/// - In Master mode at sub-20% HP: intense sprint acceleration up to 9.5+ px/tick.
pub fn wall_of_flesh_speed(hp_ratio: f32, game_mode: u8) -> f32 {
    let ratio = hp_ratio.clamp(0.0, 1.0);
    let mut speed = 1.5 + (1.0 - ratio) * 3.5;
    if game_mode >= 1 && ratio < 0.20 {
        let sprint_factor = if game_mode == 2 { 20.0 } else { 15.0 };
        speed += (0.20 - ratio) * sprint_factor;
    }
    speed
}

/// Calculates Wall of Flesh Eye Death Laser firing interval based on HP ratio and game mode.
/// Terraria 1.4.5.0 parity:
/// - Full HP: fires every ~85-90 ticks.
/// - Low HP: fires rapidly in bursts (down to 18 ticks in Classic, 16 in Expert, 14 in Master).
pub fn wall_of_flesh_laser_interval(hp_ratio: f32, game_mode: u8) -> f32 {
    let min_interval = match game_mode {
        2 => 14.0,
        1 => 16.0,
        _ => 18.0,
    };
    let range = if game_mode > 0 { 50.0 } else { 65.0 };
    (min_interval + hp_ratio.clamp(0.0, 1.0) * range).max(min_interval)
}

/// Returns whether the Horrified debuff should be active on the player.
/// In Terraria, any player in the Underworld while Wall of Flesh is alive is inflicted with Horrified.
pub fn should_apply_horrified(player_in_underworld: bool, wof_alive: bool) -> bool {
    player_in_underworld && wof_alive
}

/// Checks whether a player can use Magic Mirror / Recall Potion without being killed.
/// If the player has the Horrified debuff, attempting to teleport out of the Underworld results in instant death.
pub fn can_escape_with_magic_mirror(has_horrified: bool) -> bool {
    !has_horrified
}

/// Checks whether the player is behind the Wall of Flesh (relative to its sweep direction).
pub fn is_player_behind_wof(player_pos: WorldPos, wof_pos: WorldPos, moving_right: bool) -> bool {
    if moving_right {
        player_pos.x() < wof_pos.x() - 30.0
    } else {
        player_pos.x() > wof_pos.x() + 30.0
    }
}

/// Checks whether the player has fled too far ahead of the Wall of Flesh (> 2400 px / 150 tiles).
pub fn is_player_fleeing_wof(player_pos: WorldPos, wof_pos: WorldPos) -> bool {
    (player_pos.x() - wof_pos.x()).abs() > 2400.0
}

/// Calculates The Tongue drag velocity pulling the player helplessly directly into the Wall of Flesh mouth.
pub fn tongue_pull_velocity(mouth_center: Vec2, player_center: Vec2) -> Vec2 {
    let delta = mouth_center - player_center;
    if delta.length_squared() > 1.0 {
        delta.normalize() * 28.0
    } else {
        Vec2::ZERO
    }
}

/// Returns The Tongue contact/pull damage based on game mode.
pub fn tongue_damage_for_mode(game_mode: u8) -> i32 {
    match game_mode {
        1 => 60,
        2 => 90,
        _ => 30,
    }
}

impl Npc {
    /// Spawns the central Wall of Flesh Mouth (`113`) in Classic mode.
    pub fn new_wall_of_flesh(id: EntityId, pos: WorldPos, moving_right: bool) -> Self {
        Self::new_wall_of_flesh_for_mode(id, pos, moving_right, 0)
    }

    /// Spawns the central Wall of Flesh Mouth (`113`) with game-mode difficulty scaling.
    pub fn new_wall_of_flesh_for_mode(
        id: EntityId,
        pos: WorldPos,
        moving_right: bool,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg) = match game_mode {
            1 => (11200, 75),  // Expert
            2 => (14280, 105), // Master
            _ => (8000, 50),   // Classic
        };

        let mut npc = Self::new(id, NPC_WALL_OF_FLESH, pos, Vec2::new(40.0, 120.0));
        npc.name = "Wall of Flesh".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 0; // Mouth has 0 defense
        npc.damage = dmg;
        npc.knockback_resist = 1.0; // Completely immune to knockback
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        // ai_state[1]: sweep direction (+1.0 = right, -1.0 = left)
        npc.ai_state[1] = if moving_right { 1.0 } else { -1.0 };
        npc.direction = if moving_right {
            Direction::Right
        } else {
            Direction::Left
        };
        npc.tint = [0.85, 0.25, 0.25, 1.0];
        npc
    }

    /// Spawns a Wall of Flesh Eye (`114`) linked to the primary Mouth.
    pub fn new_wall_of_flesh_eye(
        id: EntityId,
        mouth_id: EntityId,
        pos: WorldPos,
        top: bool,
        moving_right: bool,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg, def) = match game_mode {
            1 => (11200, 60, 18),
            2 => (14280, 84, 18),
            _ => (8000, 40, 12),
        };

        let mut npc = Self::new(id, NPC_WALL_OF_FLESH_EYE, pos, Vec2::new(40.0, 80.0));
        npc.name = if top {
            "Wall of Flesh (Top Eye)".to_string()
        } else {
            "Wall of Flesh (Bottom Eye)".to_string()
        };
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        // ai_state[1]: sweep direction (+1.0 = right, -1.0 = left)
        npc.ai_state[1] = if moving_right { 1.0 } else { -1.0 };
        // ai_state[2]: vertical placement (1.0 = Top Eye, 0.0 = Bottom Eye)
        npc.ai_state[2] = if top { 1.0 } else { 0.0 };
        // ai_state[3]: Root Mouth Entity ID
        npc.ai_state[3] = mouth_id.0 as f32;
        npc.direction = if moving_right {
            Direction::Right
        } else {
            Direction::Left
        };
        npc.tint = [0.95, 0.40, 0.40, 1.0];
        npc
    }

    /// Spawns The Hungry (`115` attached): tethered minion that lunges on fleshy tendrils.
    pub fn new_the_hungry(
        id: EntityId,
        mouth_id: EntityId,
        pos: WorldPos,
        offset: Vec2,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg, def) = match game_mode {
            2 => (480, 67, 10), // Master
            1 => (360, 45, 10), // Expert
            _ => (240, 30, 10), // Classic
        };

        let mut npc = Self::new(id, NPC_THE_HUNGRY, pos, Vec2::splat(30.0));
        npc.name = "The Hungry".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        // ai_state[2]: Offset X relative to mouth
        npc.ai_state[2] = offset.x;
        // ai_state[3]: Offset Y relative to mouth
        npc.ai_state[3] = offset.y;
        npc.predecessor = Some(mouth_id);
        npc.tint = [0.80, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns The Hungry (`116` detached): fast flying charger with reinforced defense (Def 40).
    pub fn new_the_hungry_detached(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (480, 67), // Master
            1 => (360, 45), // Expert
            _ => (240, 30), // Classic
        };

        let mut npc = Self::new(id, NPC_THE_HUNGRY_DETACHED, pos, Vec2::splat(30.0));
        npc.name = "The Hungry (Detached)".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 40; // Detached Hungry gains 40 defense!
        npc.damage = dmg;
        npc.knockback_resist = 0.40;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.90, 0.15, 0.15, 1.0];
        npc
    }

    /// Detaches an attached Hungry into a free-flying Detached Hungry.
    pub fn detach_the_hungry(&self, detached_id: EntityId) -> Self {
        Self::new_the_hungry_detached(detached_id, self.body.position, self.game_mode)
    }

    /// Spawns a Leech Head (`117`): worm minion regurgitated by the Wall of Flesh.
    pub fn new_leech_head(id: EntityId, pos: WorldPos, vel: Vec2, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (162, 57), // Master
            1 => (108, 38), // Expert
            _ => (60, 26),  // Classic
        };

        let mut npc = Self::new(id, NPC_LEECH_HEAD, pos, Vec2::new(26.0, 26.0));
        npc.name = "Leech".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 2;
        npc.damage = dmg;
        npc.knockback_resist = 0.50;
        npc.body.gravity = 0.0;
        npc.body.velocity = vel;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.75, 0.15, 0.25, 1.0];
        npc
    }

    /// Spawns a Leech Body segment (`118`).
    pub fn new_leech_body(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (162, 48), // Master
            1 => (108, 32), // Expert
            _ => (60, 22),  // Classic
        };

        let mut npc = Self::new(id, NPC_LEECH_BODY, pos, Vec2::new(22.0, 22.0));
        npc.name = "Leech Body".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 6;
        npc.damage = dmg;
        npc.knockback_resist = 0.50;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.70, 0.15, 0.25, 1.0];
        npc
    }

    /// Spawns a Leech Tail segment (`119`).
    pub fn new_leech_tail(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (162, 39), // Master
            1 => (108, 26), // Expert
            _ => (60, 18),  // Classic
        };

        let mut npc = Self::new(id, NPC_LEECH_TAIL, pos, Vec2::new(20.0, 20.0));
        npc.name = "Leech Tail".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 10;
        npc.damage = dmg;
        npc.knockback_resist = 0.50;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.65, 0.15, 0.25, 1.0];
        npc
    }

    /// Updates Wall of Flesh Mouth (`113`) and Eyes (`114`) AI behavior.
    /// Returns `true` if handled, or `false` if not a Wall of Flesh entity.
    pub fn update_wall_of_flesh_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if self.npc_type != NPC_WALL_OF_FLESH && self.npc_type != NPC_WALL_OF_FLESH_EYE {
            return false;
        }

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();

        let moving_right = self.ai_state[1] >= 0.0;
        let dir = if moving_right { 1.0 } else { -1.0 };
        self.direction = if moving_right {
            Direction::Right
        } else {
            Direction::Left
        };

        // 1. Horizontal Underworld Sweep & Speed Acceleration
        let hp_ratio = (self.hp as f32 / self.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let sweep_speed = wall_of_flesh_speed(hp_ratio, self.game_mode);
        self.body.velocity.x = dir * sweep_speed;

        // 2. Vertical Alignment & Part Specific Logic
        if self.npc_type == NPC_WALL_OF_FLESH {
            // --- Mouth Behavior ---
            // Vertically tracks player gently within Underworld cavern
            let dy = (player_center.y - my_center.y).clamp(-2.5, 2.5);
            self.body.velocity.y = dy;

            // Leech Spitting: regurgitates a Leech every 220 ticks (160 ticks at low HP)
            self.ai_state[0] += 1.0;
            let leech_interval = if hp_ratio < 0.50 { 160.0 } else { 220.0 };
            if self.ai_state[0] >= leech_interval {
                self.ai_state[0] = 0.0;
                let leech_pos = WorldPos(my_center + Vec2::new(dir * 24.0, 0.0));
                let leech_vel = Vec2::new(dir * 4.5, -1.5);
                self.pending_spawns
                    .push((NPC_LEECH_HEAD, leech_pos, leech_vel));
            }

            // The Tongue Check: grabs player if behind the Wall of Flesh or further than 2400 px
            let behind = is_player_behind_wof(player_pos, self.body.position, moving_right);
            let far_away = is_player_fleeing_wof(player_pos, self.body.position);
            if behind || far_away {
                // Emit The Tongue projectile to latch and drag player helplessly toward the mouth
                let pull_vel = tongue_pull_velocity(my_center, player_center);
                self.pending_spawns.push((
                    NpcId(PROJ_THE_TONGUE.0),
                    WorldPos(player_center),
                    pull_vel,
                ));
            }
        } else {
            // --- Eye Behavior ---
            let is_top = self.ai_state[2] > 0.5;
            let target_y = if is_top {
                player_center.y - 140.0
            } else {
                player_center.y + 140.0
            };
            let dy = (target_y - my_center.y).clamp(-3.0, 3.0);
            self.body.velocity.y = dy;

            // Eye Laser Cadence: fires faster as HP drops
            self.ai_state[0] += 1.0;
            let laser_interval = wall_of_flesh_laser_interval(hp_ratio, self.game_mode);
            if self.ai_state[0] >= laser_interval {
                self.ai_state[0] = 0.0;
                let to_player = player_center - my_center;
                if to_player.length_squared() > 1.0 {
                    let laser_dir = to_player.normalize();
                    let laser_vel = laser_dir * 9.5;
                    let spawn_pos = WorldPos(my_center + laser_dir * 20.0);
                    self.pending_spawns
                        .push((NpcId(PROJ_DEATH_LASER.0), spawn_pos, laser_vel));
                }
            }
        }

        true
    }

    /// Updates The Hungry (`115` attached / `116` detached) AI behavior.
    pub fn update_the_hungry_ai(
        &mut self,
        player_pos: WorldPos,
        mouth_center: Option<Vec2>,
    ) -> bool {
        if self.npc_type != NPC_THE_HUNGRY && self.npc_type != NPC_THE_HUNGRY_DETACHED {
            return false;
        }

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = player_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_THE_HUNGRY {
            // Tethered Hungry: lunges toward player up to tether length (240 px)
            if let Some(mouth) = mouth_center {
                let anchor = mouth + Vec2::new(self.ai_state[2], self.ai_state[3]);
                let from_anchor = my_center - anchor;
                let tether_dist = from_anchor.length();

                if tether_dist > 240.0 {
                    // Pull back toward anchor
                    let pull = (anchor - my_center).normalize() * 3.5;
                    self.body.velocity = self.body.velocity * 0.85 + pull * 0.15;
                } else if dist < 320.0 && dist > 1.0 {
                    // Lunge at player
                    let lunge = to_player.normalize() * 4.2;
                    self.body.velocity = self.body.velocity * 0.88 + lunge * 0.12;
                } else {
                    // Rest near anchor
                    let to_anchor = (anchor - my_center).clamp_length_max(2.5);
                    self.body.velocity = self.body.velocity * 0.90 + to_anchor * 0.10;
                }
            }
        } else {
            // Detached Hungry: aggressive free flight homing directly in on player
            if dist > 1.0 {
                let dir = to_player.normalize();
                self.body.velocity += dir * 0.35;
                self.body.velocity = self.body.velocity.clamp_length_max(5.8);
            }
        }

        true
    }

    /// Updates Leech worm minion AI behavior.
    pub fn update_leech_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if !matches!(self.npc_type.0, 117..=119) {
            return false;
        }

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = player_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_LEECH_HEAD {
            if dist > 1.0 {
                let dir = to_player.normalize();
                self.body.velocity += dir * 0.28;
                self.body.velocity = self.body.velocity.clamp_length_max(5.2);
            }
            if self.body.velocity.length_squared() > 0.1 {
                self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
            }
        } else if let Some(lead_pos) = self.leader_pos {
            let to_leader = lead_pos.0 - my_center;
            let leader_dist = to_leader.length();
            if leader_dist > 18.0 {
                self.body.position.0 =
                    lead_pos.0 - to_leader.normalize() * 18.0 - self.body.size * 0.5;
            }
        }

        true
    }
}

/// Generates authentic Wall of Flesh drops on defeat.
pub fn generate_wall_of_flesh_drops(game_mode: u8, tick_seed: u64) -> Vec<Item> {
    let mut drops = Vec::new();
    let roll = terraria_items::loot::mix_seed(tick_seed);

    if game_mode >= 1 {
        // Expert / Master: Treasure Bag contains all primary drops & Demon Heart
        drops.push(Item::new(ITEM_WOF_BAG, 1));
        drops.push(Item::new(ITEM_GOLD_COIN, 8)); // 8 Gold Coins
        let pot_count = 5 + (roll % 11) as i32;
        drops.push(Item::new(ItemId(188), pot_count)); // Healing Potions

        if game_mode == 2 {
            // Master mode: Guaranteed Relic + 25% Goat Skull via canonical loot table
            drops.extend(terraria_items::loot::wall_of_flesh_master_drops(tick_seed));
        }
        return drops;
    }

    // Classic Mode: Guaranteed Pwnhammer + 8 Gold Coins + Healing Potions
    drops.push(Item::new(ITEM_PWNHAMMER, 1));
    drops.push(Item::new(ITEM_GOLD_COIN, 8));
    let pot_count = 5 + (roll % 11) as i32;
    drops.push(Item::new(ItemId(188), pot_count));

    // One of 4 Class Emblems (25% each)
    let emblem = match roll % 4 {
        0 => ITEM_WARRIOR_EMBLEM,
        1 => ITEM_RANGER_EMBLEM,
        2 => ITEM_SORCERER_EMBLEM,
        _ => ITEM_SUMMONER_EMBLEM,
    };
    drops.push(Item::new(emblem, 1));

    // One of 4 Core Weapons (25% each)
    let weapon = match (roll >> 8) % 4 {
        0 => ITEM_BREAKER_BLADE,
        1 => ITEM_CLOCKWORK_ASSAULT_RIFLE,
        2 => ITEM_LASER_RIFLE,
        _ => ITEM_FIRECRACKER,
    };
    drops.push(Item::new(weapon, 1));

    // 14.29% Mask
    if roll.is_multiple_of(7) {
        drops.push(Item::new(ITEM_WOF_MASK, 1));
    }
    // 10% Trophy
    if roll.is_multiple_of(10) {
        drops.push(Item::new(ITEM_WOF_TROPHY, 1));
    }

    drops
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wall_of_flesh_creation_and_stats_scaling() {
        let classic = Npc::new_wall_of_flesh(EntityId(1), WorldPos::new(100.0, 100.0), true);
        assert_eq!(classic.npc_type, NPC_WALL_OF_FLESH);
        assert_eq!(classic.hp, 8000);
        assert_eq!(classic.damage, 50);
        assert_eq!(classic.defense, 0);
        assert!(classic.boss);

        let expert =
            Npc::new_wall_of_flesh_for_mode(EntityId(2), WorldPos::new(100.0, 100.0), true, 1);
        assert_eq!(expert.hp, 11200);
        assert_eq!(expert.damage, 75);

        let master =
            Npc::new_wall_of_flesh_for_mode(EntityId(3), WorldPos::new(100.0, 100.0), true, 2);
        assert_eq!(master.hp, 14280);
        assert_eq!(master.damage, 105);

        let eye = Npc::new_wall_of_flesh_eye(
            EntityId(4),
            EntityId(1),
            WorldPos::new(100.0, 0.0),
            true,
            true,
            0,
        );
        assert_eq!(eye.npc_type, NPC_WALL_OF_FLESH_EYE);
        assert_eq!(eye.hp, 8000);
        assert_eq!(eye.defense, 12);
    }

    #[test]
    fn test_wall_of_flesh_horizontal_sweep_and_speed_acceleration() {
        let world = WorldMap::new(100, 100);
        let mut wof =
            Npc::new_wall_of_flesh_for_mode(EntityId(1), WorldPos::new(500.0, 500.0), true, 1);
        let player = WorldPos::new(900.0, 500.0);

        // 1. Full HP: base sweep speed is 1.5 px/tick
        wof.update_wall_of_flesh_ai(player, &world);
        assert!(
            (wof.body.velocity.x - 1.5).abs() < 0.1,
            "Full HP sweep speed must be ~1.5 px/tick"
        );

        // 2. 50% HP: speed increases
        wof.hp = 5600;
        wof.update_wall_of_flesh_ai(player, &world);
        assert!(
            wof.body.velocity.x >= 3.0,
            "50% HP speed must accelerate >= 3.0 px/tick"
        );

        // 3. 10% HP in Expert mode: intense sprinting
        wof.hp = 1120;
        wof.update_wall_of_flesh_ai(player, &world);
        assert!(
            wof.body.velocity.x >= 5.5,
            "Sub-20% HP in Expert mode must reach sprint speeds"
        );
    }

    #[test]
    fn test_wall_of_flesh_eye_laser_cadence() {
        let world = WorldMap::new(100, 100);
        let mut eye = Npc::new_wall_of_flesh_eye(
            EntityId(2),
            EntityId(1),
            WorldPos::new(500.0, 400.0),
            true,
            true,
            0,
        );
        let player = WorldPos::new(800.0, 400.0);

        // At full HP, laser interval is ~80-90 ticks
        eye.ai_state[0] = 85.0;
        eye.update_wall_of_flesh_ai(player, &world);
        assert!(
            eye.pending_spawns.iter().any(|(id, _, _)| id.0 == 100),
            "Eye must fire Death Laser 100"
        );

        // At 10% HP, laser interval drops down to ~30 ticks
        eye.pending_spawns.clear();
        eye.hp = 800;
        eye.ai_state[0] = 32.0;
        eye.update_wall_of_flesh_ai(player, &world);
        assert!(
            eye.pending_spawns.iter().any(|(id, _, _)| id.0 == 100),
            "Low HP eye fires rapid lasers"
        );
    }

    #[test]
    fn test_the_hungry_tether_and_detached_behavior() {
        let mouth = WorldPos::new(500.0, 500.0);
        let mut tethered =
            Npc::new_the_hungry(EntityId(10), EntityId(1), mouth, Vec2::new(20.0, -30.0), 0);
        let player = WorldPos::new(650.0, 500.0);

        // Tethered Hungry lunges toward player within max reach
        tethered.update_the_hungry_ai(player, Some(mouth.0));
        assert!(
            tethered.body.velocity.x > 0.0,
            "Tethered Hungry must lunge toward player"
        );

        // Detached Hungry has high defense (40) and homes freely
        let mut detached = Npc::new_the_hungry_detached(EntityId(11), mouth, 0);
        assert_eq!(detached.defense, 40, "Detached Hungry gains 40 defense");
        detached.update_the_hungry_ai(player, None);
        assert!(detached.body.velocity.x > 0.0);
    }

    #[test]
    fn test_wall_of_flesh_drops_table() {
        // Classic mode drops
        let classic_drops = generate_wall_of_flesh_drops(0, 77);
        assert!(
            classic_drops.iter().any(|i| i.id == ITEM_PWNHAMMER),
            "Must drop Pwnhammer"
        );
        assert!(
            classic_drops
                .iter()
                .any(|i| matches!(i.id.0, 489..=491 | 2998)),
            "Must drop 1 Emblem"
        );
        assert!(
            classic_drops
                .iter()
                .any(|i| matches!(i.id.0, 426 | 434 | 514 | 4914)),
            "Must drop 1 Core Weapon"
        );
        assert!(classic_drops
            .iter()
            .any(|i| i.id == ITEM_GOLD_COIN && i.stack == 8));
        assert!(classic_drops.iter().any(|i| i.id == ItemId(188))); // Healing Potions

        // Expert mode drops Treasure Bag
        let expert_drops = generate_wall_of_flesh_drops(1, 77);
        assert!(expert_drops.iter().any(|i| i.id == ITEM_WOF_BAG));

        // Master mode drops Relic
        let master_drops = generate_wall_of_flesh_drops(2, 77);
        assert!(master_drops.iter().any(|i| i.id == ITEM_WOF_RELIC));
    }

    #[test]
    fn test_wall_of_flesh_horrified_and_tongue_pull() {
        // Horrified application check
        assert!(should_apply_horrified(true, true));
        assert!(!should_apply_horrified(false, true)); // Not in underworld
        assert!(!should_apply_horrified(true, false)); // WoF not alive

        // Magic Mirror escape prevention
        assert!(!can_escape_with_magic_mirror(true));
        assert!(can_escape_with_magic_mirror(false));

        // Behind WoF detection
        let wof_pos = WorldPos::new(1000.0, 500.0);
        let player_behind = WorldPos::new(800.0, 500.0);
        let player_ahead = WorldPos::new(1200.0, 500.0);
        assert!(is_player_behind_wof(player_behind, wof_pos, true));
        assert!(!is_player_behind_wof(player_ahead, wof_pos, true));

        // Fleeing detection (> 2400 px)
        let player_fleeing = WorldPos::new(3600.0, 500.0);
        assert!(is_player_fleeing_wof(player_fleeing, wof_pos));
        assert!(!is_player_fleeing_wof(player_ahead, wof_pos));

        // Tongue pull velocity toward mouth
        let pull = tongue_pull_velocity(Vec2::new(1000.0, 500.0), Vec2::new(800.0, 500.0));
        assert!(pull.x > 25.0); // Pulls rightward toward mouth

        // Tongue damage by game mode
        assert_eq!(tongue_damage_for_mode(0), 30);
        assert_eq!(tongue_damage_for_mode(1), 60);
        assert_eq!(tongue_damage_for_mode(2), 90);

        // Tongue spawn trigger in AI update when behind
        let world = WorldMap::new(100, 100);
        let mut mouth = Npc::new_wall_of_flesh(EntityId(1), wof_pos, true);
        mouth.update_wall_of_flesh_ai(player_behind, &world);
        assert!(
            mouth.pending_spawns.iter().any(|(id, _, _)| id.0 == 38),
            "Mouth must spawn The Tongue when player gets behind"
        );
    }

    #[test]
    fn test_wall_of_flesh_speed_and_laser_helpers() {
        // Full HP: base 1.5
        assert_eq!(wall_of_flesh_speed(1.0, 0), 1.5);
        assert_eq!(wall_of_flesh_speed(1.0, 1), 1.5);

        // 50% HP: 1.5 + 0.5 * 3.5 = 3.25
        assert!((wall_of_flesh_speed(0.5, 0) - 3.25).abs() < 0.01);

        // 5% HP in Expert mode: 1.5 + 0.95 * 3.5 + 0.15 * 15.0 = 1.5 + 3.325 + 2.25 = 7.075
        let expert_sprint = wall_of_flesh_speed(0.05, 1);
        assert!(expert_sprint >= 7.0);

        // 5% HP in Master mode: reaches even faster sprint speeds
        let master_sprint = wall_of_flesh_speed(0.05, 2);
        assert!(master_sprint > expert_sprint);

        // Laser cadence: scales down as HP drops
        let full_laser = wall_of_flesh_laser_interval(1.0, 0);
        let low_laser = wall_of_flesh_laser_interval(0.1, 0);
        assert!(full_laser > 80.0);
        assert!(low_laser < 30.0);
    }

    #[test]
    fn test_the_hungry_and_leech_master_scaling_and_detachment() {
        let mouth_pos = WorldPos::new(200.0, 200.0);

        // Master mode stats for The Hungry (HP 480, Dmg 67)
        let master_hungry =
            Npc::new_the_hungry(EntityId(1), EntityId(99), mouth_pos, Vec2::ZERO, 2);
        assert_eq!(master_hungry.hp, 480);
        assert_eq!(master_hungry.damage, 67);

        // Detachment
        let detached = master_hungry.detach_the_hungry(EntityId(2));
        assert_eq!(detached.npc_type, NPC_THE_HUNGRY_DETACHED);
        assert_eq!(detached.defense, 40);
        assert_eq!(detached.hp, 480);

        // Master mode stats for Leech segments (HP 162)
        let head = Npc::new_leech_head(EntityId(3), mouth_pos, Vec2::ZERO, 2);
        let body = Npc::new_leech_body(EntityId(4), mouth_pos, 2);
        let tail = Npc::new_leech_tail(EntityId(5), mouth_pos, 2);
        assert_eq!(head.hp, 162);
        assert_eq!(head.damage, 57);
        assert_eq!(body.hp, 162);
        assert_eq!(body.damage, 48);
        assert_eq!(tail.hp, 162);
        assert_eq!(tail.damage, 39);
    }
}
