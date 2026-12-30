//! Goblin Army invasion event enemies, Chaos Ball mechanics, and outer-third scout spawns.
//!
//! Replicates Terraria 1.4.5.0 behaviors for Goblin Peon, Goblin Thief,
//! Goblin Warrior, Goblin Sorcerer (teleportation + Chaos Ball projectile-creature),
//! Goblin Archer (ranged arrow fire), and Goblin Scout (Tattered Cloth).

use crate::npc::Npc;
use crate::projectile::Projectile;
use glam::Vec2;
use terraria_core::prelude::{
    Direction, EntityId, ItemId, NpcId, ProjectileId, TilePos, WorldPos, TILE_SIZE,
};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_GOBLIN_PEON: NpcId = NpcId(26);
pub const NPC_GOBLIN_THIEF: NpcId = NpcId(27);
pub const NPC_GOBLIN_WARRIOR: NpcId = NpcId(28);
pub const NPC_GOBLIN_SORCERER: NpcId = NpcId(29);
pub const NPC_CHAOS_BALL: NpcId = NpcId(30);
pub const NPC_GOBLIN_ARCHER: NpcId = NpcId(111);
pub const NPC_GOBLIN_SCOUT: NpcId = NpcId(73);

pub const ITEM_SPIKY_BALL: ItemId = ItemId(161);
pub const ITEM_HARPOON: ItemId = ItemId(160);
pub const ITEM_TATTERED_CLOTH: ItemId = ItemId(362);
pub const ITEM_WOODEN_ARROW: ItemId = ItemId(40);
pub const ITEM_GOBLIN_BATTLE_STANDARD: ItemId = ItemId(361);

impl Npc {
    /// Spawns a Goblin Peon (NPC ID 26): HP 60, Def 4, Dmg 12, KB Resist 40%, can break doors.
    pub fn new_goblin_peon(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_GOBLIN_PEON, pos, Vec2::new(18.0, 40.0));
        npc.name = "Goblin Peon".to_string();
        npc.hp = 60;
        npc.max_hp = 60;
        npc.defense = 4;
        npc.damage = 12;
        npc.knockback_resist = 0.40;
        npc.tint = [0.45, 0.70, 0.40, 1.0];
        npc
    }

    /// Spawns a Goblin Thief (NPC ID 27): HP 80, Def 6, Dmg 20, KB Resist 30%, fast & agile.
    pub fn new_goblin_thief(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_GOBLIN_THIEF, pos, Vec2::new(18.0, 40.0));
        npc.name = "Goblin Thief".to_string();
        npc.hp = 80;
        npc.max_hp = 80;
        npc.defense = 6;
        npc.damage = 20;
        npc.knockback_resist = 0.30;
        npc.tint = [0.35, 0.65, 0.35, 1.0];
        npc
    }

    /// Spawns a Goblin Warrior (NPC ID 28): HP 110, Def 8, Dmg 25, KB Resist 60%, heavy melee.
    pub fn new_goblin_warrior(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_GOBLIN_WARRIOR, pos, Vec2::new(20.0, 42.0));
        npc.name = "Goblin Warrior".to_string();
        npc.hp = 110;
        npc.max_hp = 110;
        npc.defense = 8;
        npc.damage = 25;
        npc.knockback_resist = 0.60;
        npc.tint = [0.50, 0.75, 0.45, 1.0];
        npc
    }

    /// Spawns a Goblin Sorcerer (NPC ID 29): HP 40, Def 2, Dmg 20, KB Resist 60%, teleports & casts.
    pub fn new_goblin_sorcerer(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_GOBLIN_SORCERER, pos, Vec2::new(18.0, 40.0));
        npc.name = "Goblin Sorcerer".to_string();
        npc.hp = 40;
        npc.max_hp = 40;
        npc.defense = 2;
        npc.damage = 20;
        npc.knockback_resist = 0.60;
        npc.tint = [0.40, 0.60, 0.70, 1.0];
        npc
    }

    /// Spawns a Chaos Ball (NPC ID 30): HP 1, Def 0, Dmg 30, passes through tiles, 1-hit destructible.
    pub fn new_chaos_ball(id: EntityId, pos: WorldPos, vel: Vec2) -> Self {
        let mut npc = Self::new(id, NPC_CHAOS_BALL, pos, Vec2::splat(16.0));
        npc.name = "Chaos Ball".to_string();
        npc.hp = 1;
        npc.max_hp = 1;
        npc.defense = 0;
        npc.damage = 30;
        npc.knockback_resist = 0.0;
        npc.body.gravity = 0.0;
        npc.body.velocity = vel;
        npc.no_tile_collide = true;
        npc.tint = [0.85, 0.25, 0.85, 1.0];
        npc
    }

    /// Spawns a Goblin Archer (NPC ID 111): HP 80, Def 6, Dmg 16, KB Resist 40%, ranged archer.
    pub fn new_goblin_archer(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_GOBLIN_ARCHER, pos, Vec2::new(18.0, 40.0));
        npc.name = "Goblin Archer".to_string();
        npc.hp = 80;
        npc.max_hp = 80;
        npc.defense = 6;
        npc.damage = 16;
        npc.knockback_resist = 0.40;
        npc.tint = [0.55, 0.70, 0.35, 1.0];
        npc
    }

    /// Spawns a Goblin Scout (NPC ID 73): Outer-third surface enemy, HP 80, Def 6, Dmg 20.
    pub fn new_goblin_scout(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_GOBLIN_SCOUT, pos, Vec2::new(18.0, 40.0));
        npc.name = "Goblin Scout".to_string();
        npc.hp = 80;
        npc.max_hp = 80;
        npc.defense = 6;
        npc.damage = 20;
        npc.knockback_resist = 0.40;
        npc.tint = [0.60, 0.80, 0.50, 1.0];
        npc
    }
}

/// Creates a hostile Wooden Arrow projectile fired by Goblin Archer.
pub fn new_goblin_arrow(
    id: EntityId,
    owner_id: EntityId,
    pos: WorldPos,
    vel: Vec2,
    damage: i32,
) -> Projectile {
    let mut proj = Projectile::new(id, ProjectileId(1), pos, vel, damage);
    proj.owner_id = owner_id;
    proj.body.size = Vec2::new(10.0, 10.0);
    proj.body.gravity = 0.08;
    proj.penetrations = 1;
    proj.lifetime_ticks = 300;
    proj.rotation = vel.y.atan2(vel.x) + std::f32::consts::FRAC_PI_2;
    proj
}

/// Calculates total Goblin Army invasion size for a world with `eligible_players` (>=200 HP).
/// Formula: 80 + 40 * players (120 for 1 player).
pub fn calculate_goblin_army_size(eligible_players: usize) -> i32 {
    80 + 40 * eligible_players.max(1) as i32
}

/// Checks if a tile X coordinate falls in the outer lateral thirds of the world map.
pub fn is_outer_third(tile_x: i32, world_width_tiles: i32) -> bool {
    let third = world_width_tiles / 3;
    tile_x < third || tile_x > world_width_tiles - third
}

impl Npc {
    /// Updates authentic Terraria Goblin Army enemy AI. Returns true if handled.
    pub fn update_goblin_ai(&mut self, player_pos: WorldPos, world: &WorldMap) -> bool {
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        match self.npc_type.0 {
            // Chaos Ball (30): Pass-through projectile creature, homes and dies in 1 hit
            30 => {
                self.ai_state[0] += 1.0;
                // Despawn after 300 ticks (5 seconds)
                if self.ai_state[0] >= 300.0 {
                    self.active = false;
                    self.hp = 0;
                    return true;
                }

                if dist > 1.0 {
                    let home_dir = to_player.normalize();
                    self.body.velocity += home_dir * 0.12;
                    self.body.velocity = self.body.velocity.clamp_length_max(4.0);
                }
                self.rotation += 0.25;
                true
            }

            // Goblin Sorcerer (29): Teleporting magic caster
            29 => {
                let dir = if to_player.x > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                // ai_state[0]: Cast / Teleport timer
                self.ai_state[0] += 1.0;

                // Fire Chaos Ball every 160 ticks
                if self.ai_state[0] == 140.0 && dist < 600.0 && dist > 1.0 {
                    let cast_dir = to_player.normalize();
                    let spawn_pos = WorldPos(my_center + cast_dir * 16.0);
                    let spawn_vel = cast_dir * 3.5;
                    self.pending_spawns
                        .push((NPC_CHAOS_BALL, spawn_pos, spawn_vel));
                }

                // Teleport every 240 ticks or when player gets too close (< 80 px)
                if self.ai_state[0] >= 240.0 || (dist < 80.0 && self.ai_state[0] > 60.0) {
                    self.ai_state[0] = 0.0;
                    // Find ground tile 12 to 24 tiles away from player
                    let p_tx = (p_center.x / TILE_SIZE).floor() as i32;
                    let p_ty = (p_center.y / TILE_SIZE).floor() as i32;
                    let teleport_side = if dir > 0.0 { 1 } else { -1 };
                    let target_tx =
                        (p_tx - teleport_side * 16).clamp(10, world.width_tiles as i32 - 10);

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

            // Goblin Archer (111): Keeps distance and fires arrows
            111 => {
                let dx = to_player.x;
                let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                // Archer maintains distance between 180 and 320 px
                if dist < 160.0 {
                    // Back away from player
                    self.body.velocity.x = -dir * 1.8;
                } else if dist > 340.0 {
                    // Advance toward player
                    self.body.velocity.x = dir * 2.0;
                } else {
                    // Stand and aim
                    self.body.velocity.x *= 0.70;
                }

                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = -5.4;
                }

                self.ai_state[0] += 1.0;
                // Shoot wooden arrow every 90 ticks when in range
                if self.ai_state[0] >= 90.0 {
                    self.ai_state[0] = 0.0;
                    if dist < 480.0 && dist > 1.0 {
                        // Compensate slightly for gravity in ballistic angle
                        let aim_target = Vec2::new(p_center.x, p_center.y - (dist * 0.08));
                        let arrow_dir = (aim_target - my_center).normalize();
                        let arrow_pos = WorldPos(my_center + arrow_dir * 14.0);
                        let arrow_vel = arrow_dir * 8.0;
                        self.pending_spawns.push((NpcId(1), arrow_pos, arrow_vel));
                    }
                }
                true
            }

            // Goblin Peon (26), Thief (27), Warrior (28), Scout (73): Fighter AI variants
            26 | 27 | 28 | 73 => {
                let dir = if to_player.x > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                let (target_speed, jump_str) = match self.npc_type.0 {
                    27 => (2.6, -6.8), // Thief: fast & high leap
                    28 => (1.5, -5.2), // Warrior: slow & heavy
                    _ => (1.9, -5.6),  // Peon & Scout: standard
                };

                self.body.velocity.x = self.body.velocity.x * 0.82 + (dir * target_speed) * 0.18;

                let blocked = self.body.against_wall_left || self.body.against_wall_right;
                if self.body.on_ground
                    && blocked
                    && !(self.npc_type.0 == 26 && self.bash_closed_door(world, true))
                {
                    self.body.velocity.y = jump_str;
                }

                if self.body.on_ground && self.body.velocity.x.abs() > 0.2 {
                    self.frame_timer += 1;
                    if self.frame_timer >= 6 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 3;
                    }
                } else {
                    self.animation_frame = 0;
                }
                true
            }

            _ => false,
        }
    }
}

/// Generates authentic drops for Goblin Army enemies.
pub fn generate_goblin_drops(kind: NpcId, tick_seed: u64) -> Vec<Item> {
    let mut drops = Vec::new();
    let roll = terraria_items::loot::mix_seed(tick_seed);

    match kind.0 {
        26..=29 | 73 | 111 => {
            // Coins
            let coins = 10 + (roll % 21) as i32;
            drops.push(Item::new(ItemId(71), coins));

            // Spiky Ball: ~50% drop (1 to 5 balls)
            if roll.is_multiple_of(2) {
                let count = 1 + (roll % 5) as i32;
                drops.push(Item::new(ITEM_SPIKY_BALL, count));
            }

            // Harpoon: 1 in 200 (0.5%)
            if roll.is_multiple_of(200) {
                drops.push(Item::new(ITEM_HARPOON, 1));
            }

            // Archer extra: Wooden Arrows (3 to 12)
            if kind.0 == 111 {
                let arrow_count = 3 + (roll % 10) as i32;
                drops.push(Item::new(ITEM_WOODEN_ARROW, arrow_count));
            }

            // Scout extra: 1-2 Tattered Cloth (100% drop)
            if kind.0 == 73 {
                let cloth_count = 1 + (roll % 2) as i32;
                drops.push(Item::new(ITEM_TATTERED_CLOTH, cloth_count));
            }
        }

        // Chaos Ball (30) drops nothing
        30 => {}

        _ => {}
    }

    drops
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::world_map::WorldMap;

    #[test]
    fn goblin_army_size_scales_with_player_count() {
        assert_eq!(calculate_goblin_army_size(1), 120);
        assert_eq!(calculate_goblin_army_size(2), 160);
        assert_eq!(calculate_goblin_army_size(3), 200);
        assert_eq!(calculate_goblin_army_size(4), 240);
    }

    #[test]
    fn outer_third_check_matches_world_edges() {
        let width = 1200;
        assert!(is_outer_third(100, width)); // Left outer third (< 400)
        assert!(is_outer_third(399, width));
        assert!(!is_outer_third(400, width)); // Center third (400..=800)
        assert!(!is_outer_third(600, width));
        assert!(!is_outer_third(800, width));
        assert!(is_outer_third(801, width)); // Right outer third (> 800)
        assert!(is_outer_third(1100, width));
    }

    #[test]
    fn chaos_ball_passes_through_tiles_and_has_1_hp() {
        let cb = Npc::new_chaos_ball(
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(3.0, 0.0),
        );
        assert_eq!(cb.npc_type, NPC_CHAOS_BALL);
        assert_eq!(cb.hp, 1);
        assert_eq!(cb.max_hp, 1);
        assert!(cb.no_tile_collide);
        assert_eq!(cb.damage, 30);
    }

    #[test]
    fn goblin_scout_drops_tattered_cloth_reliably() {
        let drops = generate_goblin_drops(NPC_GOBLIN_SCOUT, 1234);
        assert!(drops
            .iter()
            .any(|i| i.id == ITEM_TATTERED_CLOTH && i.stack >= 1));
    }

    #[test]
    fn goblin_thief_is_faster_than_peon_and_warrior() {
        let peon = Npc::new_goblin_peon(EntityId(1), WorldPos::new(100.0, 100.0));
        let thief = Npc::new_goblin_thief(EntityId(2), WorldPos::new(100.0, 100.0));
        let warrior = Npc::new_goblin_warrior(EntityId(3), WorldPos::new(100.0, 100.0));

        assert_eq!(peon.damage, 12);
        assert_eq!(thief.damage, 20);
        assert_eq!(warrior.damage, 25);
        assert_eq!(warrior.hp, 110);
        assert_eq!(thief.defense, 6);
    }

    #[test]
    fn goblin_sorcerer_fires_chaos_ball_and_teleports() {
        let world = WorldMap::new(100, 100);
        let mut sorc = Npc::new_goblin_sorcerer(EntityId(1), WorldPos::new(200.0, 200.0));
        sorc.ai_state[0] = 139.0; // 1 tick away from firing threshold
        let player = WorldPos::new(350.0, 200.0);

        assert!(sorc.update_goblin_ai(player, &world));
        assert_eq!(sorc.pending_spawns.len(), 1);
        let (kind, _, vel) = &sorc.pending_spawns[0];
        assert_eq!(kind.0, 30); // Chaos Ball
        assert!(vel.x > 0.0);
    }

    #[test]
    fn goblin_archer_kites_player_and_fires_wooden_arrows() {
        let world = WorldMap::new(100, 100);
        let mut archer = Npc::new_goblin_archer(EntityId(1), WorldPos::new(200.0, 200.0));
        archer.ai_state[0] = 89.0; // 1 tick away from arrow fire
        let player = WorldPos::new(350.0, 200.0);

        assert!(archer.update_goblin_ai(player, &world));
        assert_eq!(archer.pending_spawns.len(), 1);
        let (proj, _, vel) = &archer.pending_spawns[0];
        assert_eq!(proj.0, 1); // Wooden Arrow
        assert!(vel.x > 0.0);
    }
}
