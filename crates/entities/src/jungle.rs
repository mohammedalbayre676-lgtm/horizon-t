//! Jungle and Underground Jungle enemies, projectiles, and vine-tether mechanics.
//!
//! Replicates Terraria 1.4.5.0 behaviors for Hornet (and 10 size variants),
//! Man Eater, Snatcher, Jungle Bat, Doctor Bones, Piranha, Lac Beetle,
//! Jungle Slime, and Spiked Jungle Slime.

use crate::npc::Npc;
use crate::projectile::Projectile;
use glam::Vec2;
use terraria_core::prelude::{
    Direction, EntityId, ItemId, NpcId, ProjectileId, TilePos, WorldPos, TILE_SIZE,
};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_HORNET: NpcId = NpcId(42);
pub const NPC_MAN_EATER: NpcId = NpcId(43);
pub const NPC_SNATCHER: NpcId = NpcId(56);
pub const NPC_JUNGLE_BAT: NpcId = NpcId(51);
pub const NPC_DOCTOR_BONES: NpcId = NpcId(52);
pub const NPC_PIRANHA: NpcId = NpcId(58);
pub const NPC_LAC_BEETLE: NpcId = NpcId(219);
pub const NPC_SPIKED_JUNGLE_SLIME: NpcId = NpcId(204);
pub const NPC_MOSS_HORNET: NpcId = NpcId(176);
pub const NPC_JUNGLE_SLIME_NET_ID: NpcId = NpcId(-10);

pub const PROJ_HORNET_STINGER: ProjectileId = ProjectileId(55);

pub const ITEM_STINGER: ItemId = ItemId(209);
pub const ITEM_VINE: ItemId = ItemId(210);
pub const ITEM_BEZOAR: ItemId = ItemId(887);
pub const ITEM_TATTERED_BEE_WING: ItemId = ItemId(1516);
pub const ITEM_ARCHAEOLOGIST_HAT: ItemId = ItemId(252);
pub const ITEM_PURPLE_MUCUS: ItemId = ItemId(1006);
pub const ITEM_COMPASS: ItemId = ItemId(393);
pub const ITEM_ROBOT_HAT: ItemId = ItemId(237);
pub const ITEM_ANCIENT_COBALT_HELMET: ItemId = ItemId(960);
pub const ITEM_ANCIENT_COBALT_BREASTPLATE: ItemId = ItemId(961);

impl Npc {
    /// Spawns a standard Hornet (NPC ID 42): HP 48, Def 12, Dmg 26, KB Resist 50%, flying.
    pub fn new_hornet(id: EntityId, pos: WorldPos) -> Self {
        Self::new_hornet_with_variant(id, pos, None, 0)
    }

    /// Spawns a Hornet with optional sub-variant (-56..=-65) and game mode scaling in pre-Hardmode.
    pub fn new_hornet_with_variant(
        id: EntityId,
        pos: WorldPos,
        variant: Option<NpcId>,
        game_mode: u8,
    ) -> Self {
        Self::new_hornet_for_world(id, pos, variant, game_mode, false)
    }

    /// Spawns a Hornet with optional sub-variant (-56..=-65), game mode scaling, and Hardmode scaling.
    pub fn new_hornet_for_world(
        id: EntityId,
        pos: WorldPos,
        variant: Option<NpcId>,
        game_mode: u8,
        hard_mode: bool,
    ) -> Self {
        let (name, scale, base_hp, base_dmg, base_def, base_kb) = if hard_mode {
            match variant.map(|v| v.0) {
                Some(-56) => ("Little Fatty Hornet", 0.85, 85, 48, 13, 0.69),
                Some(-57) => ("Big Fatty Hornet", 1.15, 125, 60, 18, 0.80),
                Some(-58) => ("Little Honey Hornet", 0.85, 85, 48, 12, 0.48),
                Some(-59) => ("Big Honey Hornet", 1.15, 115, 60, 16, 0.58),
                Some(-60) => ("Little Leafy Hornet", 0.85, 85, 48, 12, 0.52),
                Some(-61) => ("Big Leafy Hornet", 1.15, 115, 60, 14, 0.54),
                Some(-62) => ("Little Spikey Hornet", 0.85, 90, 52, 13, 0.52),
                Some(-63) => ("Big Spikey Hornet", 1.15, 125, 64, 17, 0.55),
                Some(-64) => ("Little Stingy Hornet", 0.85, 80, 56, 11, 0.42),
                Some(-65) => ("Big Stingy Hornet", 1.15, 110, 70, 15, 0.45),
                _ => ("Hornet", 1.00, 90, 54, 16, 0.55),
            }
        } else {
            match variant.map(|v| v.0) {
                Some(-56) => ("Little Fatty Hornet", 0.85, 42, 30, 10, 0.66),
                Some(-57) => ("Big Fatty Hornet", 1.15, 58, 38, 14, 0.78),
                Some(-58) => ("Little Honey Hornet", 0.85, 42, 30, 10, 0.45),
                Some(-59) => ("Big Honey Hornet", 1.15, 58, 38, 14, 0.55),
                Some(-60) => ("Little Leafy Hornet", 0.85, 42, 30, 10, 0.50),
                Some(-61) => ("Big Leafy Hornet", 1.15, 58, 38, 14, 0.50),
                Some(-62) => ("Little Spikey Hornet", 0.85, 45, 32, 11, 0.50),
                Some(-63) => ("Big Spikey Hornet", 1.15, 62, 40, 15, 0.50),
                Some(-64) => ("Little Stingy Hornet", 0.85, 40, 36, 9, 0.40),
                Some(-65) => ("Big Stingy Hornet", 1.15, 55, 44, 13, 0.40),
                _ => ("Hornet", 1.00, 48, 26, 12, 0.50),
            }
        };

        let mode_mult = match game_mode {
            1 => 2.0,
            2 => 3.0,
            _ => 1.0,
        };
        let kb_bonus = match (game_mode, variant.map(|v| v.0)) {
            (1, Some(-56)) => 0.03,
            (2, Some(-56)) => 0.06,
            (1, Some(-57)) => 0.02,
            (2, Some(-57)) => 0.04,
            (1, Some(-58 | -59)) => 0.03,
            (2, Some(-58 | -59)) => 0.06,
            (1, Some(-64)) => 0.02,
            (2, Some(-64)) => 0.05,
            (1, _) => 0.05,
            (2, _) => 0.10,
            _ => 0.0,
        };

        let final_hp = (base_hp as f32 * mode_mult) as i32;
        let final_dmg = (base_dmg as f32 * mode_mult) as i32;
        let final_kb = (base_kb as f32 + kb_bonus as f32).min(0.99_f32);

        let size = Vec2::new(34.0 * scale, 32.0 * scale);
        let mut npc = Self::new(id, NPC_HORNET, pos, size);
        npc.name = name.to_string();
        npc.variant_net_id = variant;
        npc.visual_scale = scale;
        npc.hp = final_hp;
        npc.max_hp = final_hp;
        npc.defense = base_def;
        npc.damage = final_dmg;
        npc.knockback_resist = final_kb;
        npc.body.gravity = 0.0;
        npc.game_mode = game_mode;
        npc
    }

    /// Spawns a standard Moss Hornet (NPC ID 176, Hardmode): HP 220, Def 22, Dmg 70, KB Resist 50%.
    pub fn new_moss_hornet(id: EntityId, pos: WorldPos) -> Self {
        Self::new_moss_hornet_for_world(id, pos, 0, 0)
    }

    /// Spawns a Moss Hornet with size tier (0=Normal, 1=Tiny, 2=Little, 3=Big, 4=Giant) and game mode scaling.
    pub fn new_moss_hornet_for_world(
        id: EntityId,
        pos: WorldPos,
        size_tier: u8,
        game_mode: u8,
    ) -> Self {
        let (name, scale, base_hp, base_dmg, def) = match size_tier {
            1 => ("Tiny Moss Hornet", 0.80, 176, 56, 17),
            2 => ("Little Moss Hornet", 0.90, 198, 63, 19),
            3 => ("Big Moss Hornet", 1.10, 242, 77, 24),
            4 => ("Giant Moss Hornet", 1.20, 264, 84, 26),
            _ => ("Moss Hornet", 1.00, 220, 70, 22),
        };
        let mode_mult = match game_mode {
            1 => 2.0,
            2 => 3.0,
            _ => 1.0,
        };
        let kb_resist = match game_mode {
            1 => 0.55,
            2 => 0.60,
            _ => 0.50,
        };
        let final_hp = (base_hp as f32 * mode_mult) as i32;
        let final_dmg = (base_dmg as f32 * mode_mult) as i32;
        let size = Vec2::new(38.0 * scale, 36.0 * scale);
        let mut npc = Self::new(id, NPC_MOSS_HORNET, pos, size);
        npc.name = name.to_string();
        npc.visual_scale = scale;
        npc.hp = final_hp;
        npc.max_hp = final_hp;
        npc.defense = def;
        npc.damage = final_dmg;
        npc.knockback_resist = kb_resist;
        npc.body.gravity = 0.0;
        npc.game_mode = game_mode;
        npc.tint = [0.35, 0.65, 0.25, 1.0];
        npc
    }

    /// Spawns a Jungle Slime (NetID -10, base type 1): HP 60, Def 6, Dmg 18, KB Resist 0%.
    pub fn new_jungle_slime(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(1), pos, Vec2::new(32.0, 24.0));
        npc.name = "Jungle Slime".to_string();
        npc.variant_net_id = Some(NPC_JUNGLE_SLIME_NET_ID);
        npc.hp = 60;
        npc.max_hp = 60;
        npc.defense = 6;
        npc.damage = 18;
        npc.knockback_resist = 0.0;
        npc.tint = [0.12, 0.75, 0.22, 0.85];
        npc
    }

    /// Spawns a Spiked Jungle Slime (NPC ID 204): HP 65, Def 8, Dmg 28, KB Resist 10%.
    pub fn new_spiked_jungle_slime(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_SPIKED_JUNGLE_SLIME, pos, Vec2::new(32.0, 26.0));
        npc.name = "Spiked Jungle Slime".to_string();
        npc.hp = 65;
        npc.max_hp = 65;
        npc.defense = 8;
        npc.damage = 28;
        npc.knockback_resist = 0.10;
        npc.tint = [0.18, 0.82, 0.30, 0.90];
        npc
    }

    /// Spawns a Man Eater (NPC ID 43): Underground Jungle tethered plant, HP 130, Def 14, Dmg 42.
    pub fn new_man_eater(id: EntityId, pos: WorldPos, anchor: TilePos) -> Self {
        let mut npc = Self::new(id, NPC_MAN_EATER, pos, Vec2::new(32.0, 32.0));
        npc.name = "Man Eater".to_string();
        npc.hp = 130;
        npc.max_hp = 130;
        npc.defense = 14;
        npc.damage = 42;
        npc.knockback_resist = 1.0; // Immune to knockback
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        // Anchor tile coordinates in ai_state[2], ai_state[3]
        npc.ai_state[2] = (anchor.x as f32 + 0.5) * TILE_SIZE;
        npc.ai_state[3] = (anchor.y as f32 + 0.5) * TILE_SIZE;
        npc
    }

    /// Spawns a Snatcher (NPC ID 56): Surface Jungle tethered plant, HP 60, Def 10, Dmg 25.
    pub fn new_snatcher(id: EntityId, pos: WorldPos, anchor: TilePos) -> Self {
        let mut npc = Self::new(id, NPC_SNATCHER, pos, Vec2::new(30.0, 30.0));
        npc.name = "Snatcher".to_string();
        npc.hp = 60;
        npc.max_hp = 60;
        npc.defense = 10;
        npc.damage = 25;
        npc.knockback_resist = 0.80;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.ai_state[2] = (anchor.x as f32 + 0.5) * TILE_SIZE;
        npc.ai_state[3] = (anchor.y as f32 + 0.5) * TILE_SIZE;
        npc
    }

    /// Spawns a Jungle Bat (NPC ID 51): HP 34, Def 4, Dmg 17, KB Resist 20%, flying.
    pub fn new_jungle_bat(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_JUNGLE_BAT, pos, Vec2::new(22.0, 18.0));
        npc.name = "Jungle Bat".to_string();
        npc.hp = 34;
        npc.max_hp = 34;
        npc.defense = 4;
        npc.damage = 17;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc.tint = [0.35, 0.65, 0.35, 1.0];
        npc
    }

    /// Spawns Doctor Bones (NPC ID 52): Rare nighttime Jungle Fighter, HP 500, Def 10, Dmg 20.
    pub fn new_doctor_bones(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_DOCTOR_BONES, pos, Vec2::new(18.0, 40.0));
        npc.name = "Doctor Bones".to_string();
        npc.hp = 500;
        npc.max_hp = 500;
        npc.defense = 10;
        npc.damage = 20;
        npc.knockback_resist = 0.50;
        npc
    }

    /// Spawns a Piranha (NPC ID 58): Aquatic enemy, HP 30, Def 2, Dmg 25, KB Resist 20%.
    pub fn new_piranha(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_PIRANHA, pos, Vec2::new(24.0, 18.0));
        npc.name = "Piranha".to_string();
        npc.hp = 30;
        npc.max_hp = 30;
        npc.defense = 2;
        npc.damage = 25;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc
    }

    /// Spawns a Lac Beetle (NPC ID 219): Underground Jungle crawler, HP 60, Def 16, Dmg 15.
    pub fn new_lac_beetle(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_LAC_BEETLE, pos, Vec2::new(24.0, 18.0));
        npc.name = "Lac Beetle".to_string();
        npc.hp = 60;
        npc.max_hp = 60;
        npc.defense = 16;
        npc.damage = 15;
        npc.knockback_resist = 0.50;
        npc.tint = [0.60, 0.20, 0.80, 1.0];
        npc
    }
}

/// Creates a hostile Hornet Stinger projectile (ID 55).
pub fn new_hornet_stinger(
    id: EntityId,
    owner_id: EntityId,
    pos: WorldPos,
    vel: Vec2,
    damage: i32,
) -> Projectile {
    let mut proj = Projectile::new(id, PROJ_HORNET_STINGER, pos, vel, damage);
    proj.owner_id = owner_id;
    proj.body.size = Vec2::splat(10.0);
    proj.body.gravity = 0.04;
    proj.penetrations = 1;
    proj.lifetime_ticks = 300;
    proj.rotation = vel.y.atan2(vel.x) + std::f32::consts::FRAC_PI_2;
    proj
}

/// Calculates intermediate vine node positions connecting an anchor point to the head.
pub fn calculate_vine_stem(head_pos: Vec2, anchor_pos: Vec2, spacing: f32) -> Vec<Vec2> {
    let delta = head_pos - anchor_pos;
    let dist = delta.length();
    if dist < 1.0 {
        return vec![anchor_pos, head_pos];
    }
    let steps = (dist / spacing).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|step| anchor_pos.lerp(head_pos, step as f32 / steps as f32))
        .collect()
}

impl Npc {
    /// Updates authentic Terraria Jungle enemy AI behavior. Returns true if handled.
    pub fn update_jungle_ai(&mut self, player_pos: WorldPos, world: &WorldMap) -> bool {
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        match self.npc_type.0 {
            // Hornet (42) and Moss Hornet (176) AI (AI Style 14: hover, bob, shoot stingers)
            42 | 176 => {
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

                // ai_state[0]: Stinger cooldown timer
                // ai_state[1]: Flight bobbing angle
                self.ai_state[1] += 0.06;
                let bob = self.ai_state[1].sin() * 1.5;

                // Hover around 180 px horizontal, 100 px above player
                let side_sign = if to_player.x >= 0.0 { -1.0 } else { 1.0 };
                let target_x = p_center.x + side_sign * 180.0;
                let target_y = p_center.y - 90.0 + bob * 20.0;
                let to_target = Vec2::new(target_x, target_y) - my_center;

                let accel = if self.npc_type.0 == 176 { 0.26 } else { 0.22 };
                let max_speed = if self.npc_type.0 == 176 { 5.0 } else { 4.2 };
                self.body.velocity += to_target.clamp_length_max(accel);
                self.body.velocity = self.body.velocity.clamp_length_max(max_speed);

                let fire_threshold = if self.npc_type.0 == 176 {
                    110.0
                } else {
                    match self.variant_net_id.map(|v| v.0) {
                        Some(-64 | -65) => 110.0,
                        Some(-56 | -57) => 160.0,
                        _ => 140.0,
                    }
                };

                self.ai_state[0] += 1.0;
                // Fire stinger if player is in range (under 420 px)
                if self.ai_state[0] >= fire_threshold {
                    self.ai_state[0] = 0.0;
                    if dist < 420.0 && dist > 1.0 {
                        let stinger_speed = if self.npc_type.0 == 176 { 8.5 } else { 7.5 };
                        // Ballistic gravity compensation:
                        // Stinger has gravity 0.04. Over flight time t = dist / speed,
                        // vertical drop is 0.5 * g * t^2.
                        let t = dist / stinger_speed;
                        let drop_compensation = 0.5 * 0.04 * t * t;
                        let aim_pos = Vec2::new(p_center.x, p_center.y - drop_compensation);
                        let aim_to = aim_pos - my_center;
                        let stinger_dir = if aim_to.length_squared() > 0.001 {
                            aim_to.normalize()
                        } else {
                            to_player.normalize()
                        };
                        let stinger_vel = stinger_dir * stinger_speed;
                        let spawn_offset = (14.0 * self.visual_scale).max(10.0);
                        let stinger_pos = WorldPos(my_center + stinger_dir * spawn_offset);
                        self.pending_spawns
                            .push((NpcId(55), stinger_pos, stinger_vel));
                    }
                }
                true
            }

            // Snatcher (56) and Man Eater (43): Tethered plant AI (AI Style 13)
            43 | 56 => {
                let max_reach = if self.npc_type.0 == 43 { 320.0 } else { 240.0 };
                let anchor = Vec2::new(self.ai_state[2], self.ai_state[3]);
                let from_anchor = my_center - anchor;
                let anchor_dist = from_anchor.length();

                self.frame_timer += 1;
                if self.frame_timer >= 8 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 3;
                }

                // If player is within reach and detection range, extend toward player
                if dist < 450.0 && dist > 1.0 {
                    let desired_dir = to_player.normalize();
                    let speed = if self.npc_type.0 == 43 { 4.5 } else { 3.5 };
                    self.body.velocity += desired_dir * 0.28;
                    self.body.velocity = self.body.velocity.clamp_length_max(speed);
                    self.rotation =
                        desired_dir.y.atan2(desired_dir.x) - std::f32::consts::FRAC_PI_2;
                } else {
                    // Retract toward anchor
                    if anchor_dist > 8.0 {
                        let return_dir = (anchor - my_center).normalize();
                        self.body.velocity = return_dir * 2.0;
                        self.rotation =
                            return_dir.y.atan2(return_dir.x) - std::f32::consts::FRAC_PI_2;
                    } else {
                        self.body.velocity = Vec2::ZERO;
                    }
                }

                // Tether spring constraint: pull back if extending beyond max_reach
                if anchor_dist > max_reach {
                    let excess = anchor_dist - max_reach;
                    let pull = from_anchor.normalize() * (excess * 0.15 + 1.0);
                    self.body.velocity -= pull;
                }
                true
            }

            // Jungle Bat (51): Bat Flight AI (AI Style 14)
            51 => {
                self.frame_timer += 1;
                if self.frame_timer >= 5 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 4;
                }

                self.ai_state[1] += 1.0;
                let wave = (self.ai_state[1] * 0.16).sin() * 1.8;
                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir_x > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                self.body.velocity.x = dir_x * 3.2;
                self.body.velocity.y = (to_player.y * 0.045).clamp(-3.0, 3.0) + wave;
                true
            }

            // Doctor Bones (52) & Lac Beetle (219): Ground Fighter AI (AI Style 3)
            52 | 219 => {
                let dir = if to_player.x > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                let target_speed = if self.npc_type.0 == 52 { 2.0 } else { 1.1 };
                self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * target_speed) * 0.2;

                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = if self.npc_type.0 == 52 { -5.8 } else { -5.0 };
                }

                if self.body.on_ground && self.body.velocity.x.abs() > 0.2 {
                    self.frame_timer += 1;
                    if self.frame_timer >= 7 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 3;
                    }
                } else {
                    self.animation_frame = 0;
                }
                true
            }

            // Piranha (58): Aquatic Swimmer AI (AI Style 16)
            58 => {
                let my_tile = WorldPos(my_center).to_tile_pos();
                let in_liquid = world.get_tile(my_tile).is_some_and(|t| t.liquid_amount > 0);

                self.direction = if to_player.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if in_liquid {
                    self.body.gravity = 0.0;
                    if dist > 1.0 {
                        let swim_dir = to_player.normalize();
                        self.body.velocity = swim_dir * 5.2;
                        self.rotation = swim_dir.y.atan2(swim_dir.x);
                    }
                    self.frame_timer += 1;
                    if self.frame_timer >= 4 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 4;
                    }
                } else {
                    // Out of water: flop erratically
                    self.body.gravity = 0.28;
                    if self.body.on_ground {
                        self.ai_state[0] += 1.0;
                        if self.ai_state[0] >= 15.0 {
                            self.ai_state[0] = 0.0;
                            let flop_dir = if (self.id.0 + self.frame_timer).is_multiple_of(2) {
                                1.8
                            } else {
                                -1.8
                            };
                            self.body.velocity.x = flop_dir;
                            self.body.velocity.y = -3.8;
                        }
                    }
                    self.animation_frame = 0;
                }
                true
            }

            // Spiked Jungle Slime (204): Slime AI Style 1 with periodic spike bursts
            204 => {
                let dx = to_player.x;
                self.direction = if dx > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if self.body.on_ground {
                    self.body.velocity.x *= 0.80;
                    self.ai_state[0] += 1.0;

                    if self.ai_state[0] < 25.0 {
                        self.animation_frame = 0;
                    } else if self.ai_state[0] < 40.0 {
                        self.animation_frame = 1;
                    } else {
                        // High aggressive jump
                        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        self.body.velocity.y = -7.5;
                        self.body.velocity.x = dir * 3.0;
                        self.animation_frame = 1;
                        self.ai_state[0] = 0.0;
                    }
                } else {
                    self.animation_frame = 1;
                    // Shoot spikes at jump peak
                    if self.body.velocity.y.abs() < 1.2 && self.ai_state[1] == 0.0 {
                        self.ai_state[1] = 1.0; // Mark shot fired this jump
                        if dist < 360.0 && dist > 1.0 {
                            let spike_dir = to_player.normalize();
                            self.pending_spawns.push((
                                NpcId(55),
                                WorldPos(my_center),
                                spike_dir * 6.0,
                            ));
                        }
                    }
                    if self.body.on_ground {
                        self.ai_state[1] = 0.0;
                    }
                }
                true
            }

            _ => false,
        }
    }
}

/// Generates authentic drops for Jungle and Underground Jungle enemies.
pub fn generate_jungle_drops(
    kind: NpcId,
    variant: Option<NpcId>,
    tick_seed: u64,
    game_mode: u8,
) -> Vec<Item> {
    let mut drops = Vec::new();
    let roll = terraria_items::loot::mix_seed(tick_seed);

    match kind.0 {
        // Hornet (42)
        42 => {
            let coins = 50 + (roll % 51) as i32;
            drops.push(Item::new(ItemId(71), coins));
            // Stinger: 66.7% in Classic (2/3), 100% in Expert/Master
            if matches!(game_mode, 1 | 2) || (roll % 3 < 2) {
                drops.push(Item::new(ITEM_STINGER, 1));
            }
            // Bezoar: 1% drop chance (2% in Expert/Master)
            if roll.is_multiple_of(100)
                || (matches!(game_mode, 1 | 2)
                    && terraria_items::loot::mix_seed(roll ^ 0x42455a4f4152).is_multiple_of(100))
            {
                drops.push(Item::new(ITEM_BEZOAR, 1));
            }
            // Ancient Cobalt Helmet: 0.33% chance (1 in 300)
            if roll.is_multiple_of(300) {
                drops.push(Item::new(ITEM_ANCIENT_COBALT_HELMET, 1));
            }
        }

        // Moss Hornet (176) - Hardmode
        176 => {
            drops.push(Item::new(ItemId(72), 5)); // 5 Silver Coins
                                                  // Stinger: 66.7% in Classic, 100% in Expert/Master
            if matches!(game_mode, 1 | 2) || (roll % 3 < 2) {
                drops.push(Item::new(ITEM_STINGER, 1));
            }
            // Bezoar: 1% drop chance (2% in Expert/Master)
            if roll.is_multiple_of(100)
                || (matches!(game_mode, 1 | 2)
                    && terraria_items::loot::mix_seed(roll ^ 0x42455a4f4152).is_multiple_of(100))
            {
                drops.push(Item::new(ITEM_BEZOAR, 1));
            }
            // Tattered Bee Wing: 1% drop chance
            if roll.is_multiple_of(100) {
                drops.push(Item::new(ITEM_TATTERED_BEE_WING, 1));
            }
        }

        // Man Eater (43)
        43 => {
            drops.push(Item::new(ItemId(72), 2)); // 2 Silver Coins
                                                  // Vine: 33.3% chance (50% in Expert)
            let vine_chance = if matches!(game_mode, 1 | 2) { 2 } else { 3 };
            if roll.is_multiple_of(vine_chance) {
                drops.push(Item::new(ITEM_VINE, 1));
            }
            // Ancient Cobalt Helmet: 0.33% chance (1 in 300)
            if roll.is_multiple_of(300) {
                drops.push(Item::new(ITEM_ANCIENT_COBALT_HELMET, 1));
            }
        }

        // Snatcher (56)
        56 => {
            drops.push(Item::new(ItemId(72), 1)); // 1 Silver Coin
            if roll.is_multiple_of(3) {
                drops.push(Item::new(ITEM_VINE, 1));
            }
            if roll.is_multiple_of(300) {
                drops.push(Item::new(ITEM_ANCIENT_COBALT_BREASTPLATE, 1));
            }
        }

        // Jungle Bat (51)
        51 => {
            drops.push(Item::new(ItemId(71), 10 + (roll % 16) as i32));
            if roll.is_multiple_of(100) {
                drops.push(Item::new(ItemId(18), 1)); // Depth Meter (1%)
            }
        }

        // Doctor Bones (52)
        52 => {
            drops.push(Item::new(ItemId(73), 2)); // 2 Gold Coins
            drops.push(Item::new(ITEM_ARCHAEOLOGIST_HAT, 1)); // 100% Archaeologist's Hat
        }

        // Piranha (58)
        58 => {
            drops.push(Item::new(ItemId(71), 15 + (roll % 26) as i32));
            if roll.is_multiple_of(75) {
                drops.push(Item::new(ITEM_COMPASS, 1)); // Compass (1.33%)
            }
            if roll.is_multiple_of(250) {
                drops.push(Item::new(ITEM_ROBOT_HAT, 1)); // Robot Hat (0.4%)
            }
        }

        // Lac Beetle (219)
        219 => {
            drops.push(Item::new(ItemId(71), 60));
            let mucus_count = if matches!(game_mode, 1 | 2) {
                1 + (roll % 2) as i32
            } else {
                1
            };
            drops.push(Item::new(ITEM_PURPLE_MUCUS, mucus_count)); // 100% Purple Mucus
        }

        // Spiked Jungle Slime (204)
        204 => {
            drops.push(Item::new(ItemId(71), 30 + (roll % 31) as i32));
            drops.push(Item::new(ItemId(23), 1 + (roll % 3) as i32)); // Gel
            if roll.is_multiple_of(2) {
                drops.push(Item::new(ITEM_STINGER, 1)); // 50% Stinger
            }
            if roll.is_multiple_of(100)
                || (matches!(game_mode, 1 | 2)
                    && terraria_items::loot::mix_seed(roll ^ 0x42455a4f4152).is_multiple_of(100))
            {
                drops.push(Item::new(ITEM_BEZOAR, 1));
            }
        }

        // Slime base (1) with Jungle Slime variant NetID (-10)
        1 if variant == Some(NPC_JUNGLE_SLIME_NET_ID) => {
            drops.push(Item::new(ItemId(71), 10 + (roll % 21) as i32));
            drops.push(Item::new(ItemId(23), 1 + (roll % 2) as i32)); // Gel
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
    fn hornet_constructors_and_variants_scale_stats_and_sizes_accurately() {
        let base = Npc::new_hornet(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(base.npc_type, NPC_HORNET);
        assert_eq!(base.hp, 48);
        assert_eq!(base.damage, 26);
        assert_eq!(base.defense, 12);
        assert_eq!(base.body.gravity, 0.0);

        let little = Npc::new_hornet_with_variant(
            EntityId(2),
            WorldPos::new(100.0, 100.0),
            Some(NpcId(-56)),
            0,
        );
        assert_eq!(little.name, "Little Fatty Hornet");
        assert_eq!(little.hp, 42);
        assert_eq!(little.damage, 30);
        assert_eq!(little.visual_scale, 0.85);

        let big = Npc::new_hornet_with_variant(
            EntityId(3),
            WorldPos::new(100.0, 100.0),
            Some(NpcId(-57)),
            1, // Expert mode
        );
        assert_eq!(big.name, "Big Fatty Hornet");
        assert_eq!(big.hp, 116); // 58 * 2.0
        assert_eq!(big.damage, 76); // 38 * 2.0
        assert_eq!(big.visual_scale, 1.15);
    }

    #[test]
    fn hornet_ai_fires_stinger_at_player_when_in_range_and_ready() {
        let world = WorldMap::new(100, 100);
        let mut hornet = Npc::new_hornet(EntityId(1), WorldPos::new(200.0, 200.0));
        hornet.ai_state[0] = 139.0; // 1 tick away from 140 firing threshold
        let player = WorldPos::new(260.0, 200.0);

        assert!(hornet.update_jungle_ai(player, &world));
        assert_eq!(hornet.pending_spawns.len(), 1);
        let (proj_id, _pos, vel) = &hornet.pending_spawns[0];
        assert_eq!(proj_id.0, 55);
        assert!(vel.x > 0.0);
        assert_eq!(hornet.ai_state[0], 0.0);
    }

    #[test]
    fn tethered_plant_stems_clamp_within_max_reach_and_yield_valid_segments() {
        let world = WorldMap::new(100, 100);
        let anchor = TilePos::new(50, 50);
        let anchor_world = Vec2::new(50.5 * 16.0, 50.5 * 16.0);
        let mut snatcher = Npc::new_snatcher(EntityId(1), WorldPos(anchor_world), anchor);

        // Position snatcher past its 240px reach
        snatcher.body.position = WorldPos(anchor_world + Vec2::new(300.0, 0.0));
        let player = WorldPos(anchor_world + Vec2::new(400.0, 0.0));

        assert!(snatcher.update_jungle_ai(player, &world));
        // Must apply restoring pull force back towards anchor
        assert!(snatcher.body.velocity.x < 0.0);

        let nodes = calculate_vine_stem(snatcher.body.center(), anchor_world, 16.0);
        assert!(nodes.len() >= 15);
        assert_eq!(nodes[0], anchor_world);
    }

    #[test]
    fn doctor_bones_drops_archaeologists_hat_and_gold_coins() {
        let drops = generate_jungle_drops(NPC_DOCTOR_BONES, None, 42, 0);
        assert!(drops.iter().any(|i| i.id == ITEM_ARCHAEOLOGIST_HAT));
        assert!(drops.iter().any(|i| i.id.0 == 73 && i.stack == 2));
    }

    #[test]
    fn piranha_swims_in_liquid_and_flops_on_dry_land() {
        let world = WorldMap::new(100, 100);
        // Set tile (50, 50) as liquid
        let mut wet_tile = terraria_world::tile::Tile::EMPTY;
        wet_tile.liquid_amount = 255;
        world.set_tile(TilePos::new(50, 50), wet_tile);

        let mut piranha = Npc::new_piranha(EntityId(1), WorldPos::new(50.0 * 16.0, 50.0 * 16.0));
        let player = WorldPos::new(55.0 * 16.0, 50.0 * 16.0);

        assert!(piranha.update_jungle_ai(player, &world));
        assert_eq!(piranha.body.gravity, 0.0);
        assert!(piranha.body.velocity.x > 4.0);

        // Move to dry land tile (10, 10)
        piranha.body.position = WorldPos::new(10.0 * 16.0, 10.0 * 16.0);
        piranha.body.on_ground = true;
        piranha.ai_state[0] = 14.0; // 1 tick away from flopping
        assert!(piranha.update_jungle_ai(player, &world));
        assert_eq!(piranha.body.gravity, 0.28);
        assert!(piranha.body.velocity.y < -3.0); // Flopping jump
    }

    #[test]
    fn lac_beetle_drops_purple_mucus_reliably() {
        let drops = generate_jungle_drops(NPC_LAC_BEETLE, None, 99, 0);
        assert!(drops
            .iter()
            .any(|i| i.id == ITEM_PURPLE_MUCUS && i.stack == 1));
        let expert_drops = generate_jungle_drops(NPC_LAC_BEETLE, None, 99, 1);
        assert!(expert_drops
            .iter()
            .any(|i| i.id == ITEM_PURPLE_MUCUS && i.stack >= 1));
    }

    #[test]
    fn hornet_all_subtypes_scale_dimensions_and_individual_knockback() {
        let subtypes = [
            (-56, "Little Fatty Hornet", 0.85, 42, 30, 10, 0.66),
            (-57, "Big Fatty Hornet", 1.15, 58, 38, 14, 0.78),
            (-58, "Little Honey Hornet", 0.85, 42, 30, 10, 0.45),
            (-59, "Big Honey Hornet", 1.15, 58, 38, 14, 0.55),
            (-60, "Little Leafy Hornet", 0.85, 42, 30, 10, 0.50),
            (-61, "Big Leafy Hornet", 1.15, 58, 38, 14, 0.50),
            (-62, "Little Spikey Hornet", 0.85, 45, 32, 11, 0.50),
            (-63, "Big Spikey Hornet", 1.15, 62, 40, 15, 0.50),
            (-64, "Little Stingy Hornet", 0.85, 40, 36, 9, 0.40),
            (-65, "Big Stingy Hornet", 1.15, 55, 44, 13, 0.40),
        ];

        for (variant_id, exp_name, exp_scale, exp_hp, exp_dmg, exp_def, exp_kb) in subtypes {
            let npc = Npc::new_hornet_with_variant(
                EntityId(10),
                WorldPos::new(100.0, 100.0),
                Some(NpcId(variant_id)),
                0,
            );
            assert_eq!(npc.name, exp_name);
            assert_eq!(npc.visual_scale, exp_scale);
            assert_eq!(npc.hp, exp_hp);
            assert_eq!(npc.damage, exp_dmg);
            assert_eq!(npc.defense, exp_def);
            assert!((npc.knockback_resist - exp_kb).abs() < 0.001);
            let exp_size = Vec2::new(34.0 * exp_scale, 32.0 * exp_scale);
            assert!((npc.body.size.x - exp_size.x).abs() < 0.001);
            assert!((npc.body.size.y - exp_size.y).abs() < 0.001);
        }
    }

    #[test]
    fn hornet_hardmode_scaling_and_difficulty_modifiers() {
        // Pre-Hardmode Classic
        let pre_classic = Npc::new_hornet_for_world(EntityId(1), WorldPos::ZERO, None, 0, false);
        assert_eq!(pre_classic.hp, 48);
        assert_eq!(pre_classic.damage, 26);
        assert_eq!(pre_classic.defense, 12);
        assert!((pre_classic.knockback_resist - 0.50).abs() < 0.001);

        // Hardmode Classic
        let hm_classic = Npc::new_hornet_for_world(EntityId(2), WorldPos::ZERO, None, 0, true);
        assert_eq!(hm_classic.hp, 90);
        assert_eq!(hm_classic.damage, 54);
        assert_eq!(hm_classic.defense, 16);
        assert!((hm_classic.knockback_resist - 0.55).abs() < 0.001);

        // Hardmode Expert (x2.0 HP and Dmg, +0.05 KB)
        let hm_expert = Npc::new_hornet_for_world(EntityId(3), WorldPos::ZERO, None, 1, true);
        assert_eq!(hm_expert.hp, 180);
        assert_eq!(hm_expert.damage, 108);
        assert_eq!(hm_expert.defense, 16);
        assert!((hm_expert.knockback_resist - 0.60).abs() < 0.001);

        // Hardmode Master (x3.0 HP and Dmg, +0.10 KB)
        let hm_master = Npc::new_hornet_for_world(EntityId(4), WorldPos::ZERO, None, 2, true);
        assert_eq!(hm_master.hp, 270);
        assert_eq!(hm_master.damage, 162);
        assert_eq!(hm_master.defense, 16);
        assert!((hm_master.knockback_resist - 0.65).abs() < 0.001);

        // Subtype Hardmode (Big Fatty in Hardmode)
        let hm_fatty =
            Npc::new_hornet_for_world(EntityId(5), WorldPos::ZERO, Some(NpcId(-57)), 0, true);
        assert_eq!(hm_fatty.name, "Big Fatty Hornet");
        assert_eq!(hm_fatty.hp, 125);
        assert_eq!(hm_fatty.damage, 60);
        assert_eq!(hm_fatty.defense, 18);
        assert!((hm_fatty.knockback_resist - 0.80).abs() < 0.001);
    }

    #[test]
    fn hornet_stinger_ballistic_aim_and_cadence_per_subtype() {
        let world = WorldMap::new(100, 100);

        // Stingy Hornet fires at 110 ticks
        let mut stingy = Npc::new_hornet_with_variant(
            EntityId(1),
            WorldPos::new(200.0, 200.0),
            Some(NpcId(-64)),
            0,
        );
        stingy.ai_state[0] = 109.0;
        let player = WorldPos::new(300.0, 200.0);
        assert!(stingy.update_jungle_ai(player, &world));
        assert_eq!(stingy.pending_spawns.len(), 1);
        assert_eq!(stingy.ai_state[0], 0.0);

        // Fatty Hornet requires 160 ticks (110 ticks should NOT trigger)
        let mut fatty = Npc::new_hornet_with_variant(
            EntityId(2),
            WorldPos::new(200.0, 200.0),
            Some(NpcId(-56)),
            0,
        );
        fatty.ai_state[0] = 110.0;
        assert!(fatty.update_jungle_ai(player, &world));
        assert_eq!(fatty.pending_spawns.len(), 0);
        fatty.ai_state[0] = 159.0;
        assert!(fatty.update_jungle_ai(player, &world));
        assert_eq!(fatty.pending_spawns.len(), 1);

        // Ballistic aim check: stinger velocity y compensates for gravity
        let mut hornet = Npc::new_hornet(EntityId(3), WorldPos::new(100.0, 200.0));
        hornet.ai_state[0] = 139.0;
        let target_player = WorldPos::new(350.0, 200.0); // horizontally distant
        assert!(hornet.update_jungle_ai(target_player, &world));
        let (_, _, vel) = hornet.pending_spawns[0];
        // Because player is at the same y level, ballistic drop compensation aims slightly upward (vel.y < 0.0)
        assert!(vel.y < 0.0);
        assert!(vel.x > 0.0);
    }

    #[test]
    fn moss_hornet_stats_ai_and_loot() {
        let world = WorldMap::new(100, 100);

        let moss = Npc::new_moss_hornet(EntityId(1), WorldPos::new(200.0, 200.0));
        assert_eq!(moss.npc_type, NPC_MOSS_HORNET);
        assert_eq!(moss.hp, 220);
        assert_eq!(moss.damage, 70);
        assert_eq!(moss.defense, 22);
        assert!((moss.knockback_resist - 0.50).abs() < 0.001);

        // Expert Moss Hornet
        let expert_moss = Npc::new_moss_hornet_for_world(EntityId(2), WorldPos::ZERO, 0, 1);
        assert_eq!(expert_moss.hp, 440);
        assert_eq!(expert_moss.damage, 140);
        assert!((expert_moss.knockback_resist - 0.55).abs() < 0.001);

        // Moss Hornet AI: cadence 110 ticks, stinger speed 8.5
        let mut ai_moss = Npc::new_moss_hornet(EntityId(3), WorldPos::new(200.0, 200.0));
        ai_moss.ai_state[0] = 109.0;
        let player = WorldPos::new(280.0, 200.0);
        assert!(ai_moss.update_jungle_ai(player, &world));
        assert_eq!(ai_moss.pending_spawns.len(), 1);
        let (proj, _, vel) = ai_moss.pending_spawns[0];
        assert_eq!(proj.0, 55);
        assert!((vel.length() - 8.5).abs() < 0.05);

        // Moss Hornet drops
        let drops = generate_jungle_drops(NPC_MOSS_HORNET, None, 100, 0);
        assert!(drops.iter().any(|i| i.id.0 == 72 && i.stack == 5));
        assert!(drops.iter().any(|i| i.id == ITEM_STINGER));
        assert!((0..1000).any(|seed| {
            generate_jungle_drops(NPC_MOSS_HORNET, None, seed, 0)
                .iter()
                .any(|i| i.id == ITEM_TATTERED_BEE_WING)
        }));
    }
}
