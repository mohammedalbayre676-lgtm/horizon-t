//! NPC and monster entity representations, authentic Terraria AI, and combat stats.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, TilePos, WorldPos};
use terraria_items::prelude::Item;
use terraria_physics::prelude::PhysicsBody;
use terraria_world::prelude::{TileRegistry, WorldMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcVariant {
    GreenSlime,
    BlueSlime,
    Zombie,
    DemonEye,
    EyeOfCthulhu,
    ServantOfCthulhu,
    Skeleton,
    CaveBat,
    GiantWormHead,
    GiantWormBody,
    GiantWormTail,
    Guide,
    Merchant,
    Nurse,
    Demolitionist,
    OldMan,
    SkeletronHead,
    SkeletronHand,
    DungeonGuardian,
    AngryBones,
    DarkCaster,
    CursedSkull,
    Clothier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Npc {
    pub id: EntityId,
    pub npc_type: NpcId,
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub defense: i32,
    pub damage: i32,
    pub knockback_resist: f32,
    pub direction: Direction,
    #[serde(skip)]
    pub body: PhysicsBody,
    pub ai_state: [f32; 4],
    pub friendly: bool,
    pub boss: bool,
    pub active: bool,
    pub invulnerable_ticks: u32,
    pub tint: [f32; 4],
    pub animation_frame: u32,
    pub frame_timer: u32,
    pub rotation: f32,
    #[serde(skip)]
    pub pending_spawns: Vec<(NpcId, WorldPos, Vec2)>,
    #[serde(default)]
    pub leader_pos: Option<WorldPos>,
    #[serde(default)]
    pub town_npc: bool,
    #[serde(default)]
    pub home_tile: Option<TilePos>,
    #[serde(default)]
    pub homeless: bool,
    #[serde(default)]
    pub talk_target: Option<EntityId>,
}

impl Npc {
    pub fn new(id: EntityId, npc_type: NpcId, pos: WorldPos, size: Vec2) -> Self {
        Self {
            id,
            npc_type,
            name: "NPC".to_string(),
            hp: 20,
            max_hp: 20,
            defense: 0,
            damage: 10,
            knockback_resist: 0.0,
            direction: Direction::Left,
            body: PhysicsBody::new(pos, size),
            ai_state: [0.0; 4],
            friendly: false,
            boss: false,
            active: true,
            invulnerable_ticks: 0,
            tint: [1.0, 1.0, 1.0, 1.0],
            animation_frame: 0,
            frame_timer: 0,
            rotation: 0.0,
            pending_spawns: Vec::new(),
            leader_pos: None,
            town_npc: false,
            home_tile: None,
            homeless: true,
            talk_target: None,
        }
    }

    /// Spawns a Green Slime (NPC ID 1): HP 14, Def 0, Dmg 6, KB Resist 20%.
    pub fn new_green_slime(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(1), pos, Vec2::new(24.0, 18.0));
        npc.name = "Green Slime".to_string();
        npc.hp = 14;
        npc.max_hp = 14;
        npc.defense = 0;
        npc.damage = 6;
        npc.knockback_resist = 0.20;
        npc.tint = [0.15, 0.85, 0.2, 0.85];
        npc
    }

    /// Spawns a Blue Slime (NPC ID 1): HP 25, Def 2, Dmg 7, KB Resist 0%.
    pub fn new_blue_slime(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(1), pos, Vec2::new(24.0, 18.0));
        npc.name = "Blue Slime".to_string();
        npc.hp = 25;
        npc.max_hp = 25;
        npc.defense = 2;
        npc.damage = 7;
        npc.knockback_resist = 0.0;
        npc.tint = [0.15, 0.50, 0.95, 0.85];
        npc
    }

    /// Spawns a Zombie (NPC ID 3): HP 45, Def 6, Dmg 14, KB Resist 50%.
    pub fn new_zombie(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(3), pos, Vec2::new(18.0, 40.0));
        npc.name = "Zombie".to_string();
        npc.hp = 45;
        npc.max_hp = 45;
        npc.defense = 6;
        npc.damage = 14;
        npc.knockback_resist = 0.50;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Demon Eye (NPC ID 2): HP 60, Def 2, Dmg 18, KB Resist 0%.
    pub fn new_demon_eye(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(2), pos, Vec2::new(30.0, 32.0));
        npc.name = "Demon Eye".to_string();
        npc.hp = 60;
        npc.max_hp = 60;
        npc.defense = 2;
        npc.damage = 18;
        npc.knockback_resist = 0.0;
        npc.body.gravity = 0.0;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns the Eye of Cthulhu (NPC ID 4): HP 2800, Def 12, Dmg 15, Immune to KB.
    pub fn new_eye_of_cthulhu(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::EYE_OF_CTHULHU, pos, Vec2::new(100.0, 110.0));
        npc.name = "Eye of Cthulhu".to_string();
        npc.hp = 2800;
        npc.max_hp = 2800;
        npc.defense = 12;
        npc.damage = 15;
        npc.knockback_resist = 1.0; // Boss knockback immunity
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Servant of Cthulhu (NPC ID 5): HP 8, Def 0, Dmg 12, KB Resist 20%.
    pub fn new_servant_of_cthulhu(id: EntityId, pos: WorldPos, velocity: Vec2) -> Self {
        let mut npc = Self::new(id, NpcId::SERVANT_OF_CTHULHU, pos, Vec2::new(20.0, 20.0));
        npc.name = "Servant of Cthulhu".to_string();
        npc.hp = 8;
        npc.max_hp = 8;
        npc.defense = 0;
        npc.damage = 12;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc.body.velocity = velocity;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Skeleton (NPC ID 21): HP 60, Def 8, Dmg 20, KB Resist 40%.
    pub fn new_skeleton(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::SKELETON, pos, Vec2::new(18.0, 40.0));
        npc.name = "Skeleton".to_string();
        npc.hp = 60;
        npc.max_hp = 60;
        npc.defense = 8;
        npc.damage = 20;
        npc.knockback_resist = 0.40;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Cave Bat (NPC ID 49): HP 16, Def 2, Dmg 13, KB Resist 20%, Gravity 0.0.
    pub fn new_cave_bat(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::CAVE_BAT, pos, Vec2::new(22.0, 18.0));
        npc.name = "Cave Bat".to_string();
        npc.hp = 16;
        npc.max_hp = 16;
        npc.defense = 2;
        npc.damage = 13;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Giant Worm Head (NPC ID 10): HP 30, Def 4, Dmg 14, KB Resist 100%, Gravity 0.0.
    pub fn new_giant_worm_head(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::GIANT_WORM_HEAD, pos, Vec2::new(18.0, 18.0));
        npc.name = "Giant Worm Head".to_string();
        npc.hp = 30;
        npc.max_hp = 30;
        npc.defense = 4;
        npc.damage = 14;
        npc.knockback_resist = 1.0;
        npc.body.gravity = 0.0;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Giant Worm Body (NPC ID 11): HP 30, Def 8, Dmg 10, KB Resist 100%, Gravity 0.0.
    pub fn new_giant_worm_body(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::GIANT_WORM_BODY, pos, Vec2::new(18.0, 18.0));
        npc.name = "Giant Worm Body".to_string();
        npc.hp = 30;
        npc.max_hp = 30;
        npc.defense = 8;
        npc.damage = 10;
        npc.knockback_resist = 1.0;
        npc.body.gravity = 0.0;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns a Giant Worm Tail (NPC ID 12): HP 30, Def 12, Dmg 6, KB Resist 100%, Gravity 0.0.
    pub fn new_giant_worm_tail(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::GIANT_WORM_TAIL, pos, Vec2::new(18.0, 18.0));
        npc.name = "Giant Worm Tail".to_string();
        npc.hp = 30;
        npc.max_hp = 30;
        npc.defense = 12;
        npc.damage = 6;
        npc.knockback_resist = 1.0;
        npc.body.gravity = 0.0;
        npc.tint = [1.0, 1.0, 1.0, 1.0];
        npc
    }

    /// Spawns the Guide (NPC ID 22): HP 250, Def 15, Dmg 10, Friendly Town NPC.
    pub fn new_guide(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::GUIDE, pos, Vec2::new(18.0, 40.0));
        npc.name = "Guide".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns the Merchant (NPC ID 17): HP 250, Def 15, Dmg 10, Friendly Town NPC.
    pub fn new_merchant(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::MERCHANT, pos, Vec2::new(18.0, 40.0));
        npc.name = "Merchant".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns the Nurse (NPC ID 18): HP 250, Def 15, Dmg 8, Friendly Town NPC.
    pub fn new_nurse(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::NURSE, pos, Vec2::new(18.0, 40.0));
        npc.name = "Nurse".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 8;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns the Demolitionist (NPC ID 19): HP 250, Def 15, Dmg 30, Friendly Town NPC.
    pub fn new_demolitionist(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::DEMOLITIONIST, pos, Vec2::new(18.0, 40.0));
        npc.name = "Demolitionist".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 30;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns the Old Man (NPC ID 37): Friendly guardian at Dungeon entrance.
    pub fn new_old_man(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::OLD_MAN, pos, Vec2::new(18.0, 40.0));
        npc.name = "Old Man".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns the Clothier (NPC ID 38): Friendly Town NPC unlocked after defeating Skeletron.
    pub fn new_clothier(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::CLOTHIER, pos, Vec2::new(18.0, 40.0));
        npc.name = "Clothier".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns Skeletron Head (NPC ID 35): HP 4400, Def 10 (0 spinning), Dmg 32 (64 spinning).
    pub fn new_skeletron_head(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::SKELETRON_HEAD, pos, Vec2::new(110.0, 128.0));
        npc.name = "Skeletron".to_string();
        npc.hp = 4400;
        npc.max_hp = 4400;
        npc.defense = 10;
        npc.damage = 32;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc
    }

    /// Spawns Skeletron Hand (NPC ID 36): HP 600, Def 14, Dmg 20.
    pub fn new_skeletron_hand(id: EntityId, pos: WorldPos, is_left: bool) -> Self {
        let mut npc = Self::new(id, NpcId::SKELETRON_HAND, pos, Vec2::new(52.0, 72.0));
        npc.name = if is_left { "Skeletron Hand (L)".to_string() } else { "Skeletron Hand (R)".to_string() };
        npc.hp = 600;
        npc.max_hp = 600;
        npc.defense = 14;
        npc.damage = 20;
        npc.knockback_resist = 0.90;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.ai_state[0] = if is_left { -1.0 } else { 1.0 }; // Hand side
        npc
    }

    /// Spawns the Dungeon Guardian (NPC ID 68): 1000 HP, 9999 Def, 9000 Dmg, ultra-fast flying charge.
    pub fn new_dungeon_guardian(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::DUNGEON_GUARDIAN, pos, Vec2::new(110.0, 128.0));
        npc.name = "Dungeon Guardian".to_string();
        npc.hp = 1000;
        npc.max_hp = 1000;
        npc.defense = 9999;
        npc.damage = 9000;
        npc.knockback_resist = 1.0;
        npc.boss = false;
        npc.body.gravity = 0.0;
        npc
    }

    /// Spawns Angry Bones (NPC ID 31): HP 80, Def 8, Dmg 26, Fighter AI.
    pub fn new_angry_bones(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::ANGRY_BONES, pos, Vec2::new(18.0, 40.0));
        npc.name = "Angry Bones".to_string();
        npc.hp = 80;
        npc.max_hp = 80;
        npc.defense = 8;
        npc.damage = 26;
        npc.knockback_resist = 0.40;
        npc
    }

    /// Spawns Dark Caster (NPC ID 34): HP 50, Def 2, Dmg 20, fires Water Spheres.
    pub fn new_dark_caster(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::DARK_CASTER, pos, Vec2::new(18.0, 40.0));
        npc.name = "Dark Caster".to_string();
        npc.hp = 50;
        npc.max_hp = 50;
        npc.defense = 2;
        npc.damage = 20;
        npc.knockback_resist = 0.60;
        npc
    }

    /// Spawns Cursed Skull (NPC ID 32): HP 40, Def 6, Dmg 35, floats through walls.
    pub fn new_cursed_skull(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::CURSED_SKULL, pos, Vec2::new(26.0, 28.0));
        npc.name = "Cursed Skull".to_string();
        npc.hp = 40;
        npc.max_hp = 40;
        npc.defense = 6;
        npc.damage = 35;
        npc.knockback_resist = 0.80;
        npc.body.gravity = 0.0;
        npc
    }

    /// Updates authentic Terraria monster AI behavior.
    pub fn update_ai(&mut self, player_pos: WorldPos, world: &WorldMap, registry: &TileRegistry) {
        self.update_ai_with_context(player_pos, true, world, registry);
    }

    /// Updates authentic Terraria NPC AI behavior with day/night awareness.
    pub fn update_ai_with_context(
        &mut self,
        player_pos: WorldPos,
        is_daytime: bool,
        world: &WorldMap,
        _registry: &TileRegistry,
    ) {
        if self.invulnerable_ticks > 0 {
            self.invulnerable_ticks -= 1;
        }

        match self.npc_type.0 {
            // Slime AI (AI Style 1)
            1 => {
                let dx = player_pos.x() - self.body.position.x();
                self.direction = if dx > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if self.body.on_ground {
                    self.body.velocity.x *= 0.80; // Friction
                    self.ai_state[0] += 1.0;

                    if self.ai_state[0] < 30.0 {
                        self.animation_frame = 0; // Idle frame
                    } else if self.ai_state[0] < 45.0 {
                        self.animation_frame = 1; // Squish frame preparing jump
                    } else {
                        // Jump toward player
                        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        self.body.velocity.y = -6.2;
                        self.body.velocity.x = dir * 2.2;
                        self.animation_frame = 1;
                        self.ai_state[0] = 0.0;
                    }
                } else {
                    self.animation_frame = 1; // Jump frame while airborne
                }
            }

            // Zombie AI (AI Style 3)
            3 => {
                let dx = player_pos.x() - self.body.position.x();
                let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                // Horizontal movement toward player
                let target_vx = dir * 1.35;
                self.body.velocity.x = self.body.velocity.x * 0.8 + target_vx * 0.2;

                // Step-up / jump over obstacles when blocked horizontally
                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = -5.4;
                }

                // 3-frame walking animation
                if self.body.on_ground && self.body.velocity.x.abs() > 0.2 {
                    self.frame_timer += 1;
                    if self.frame_timer >= 8 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 3;
                    }
                } else {
                    self.animation_frame = 0;
                }
            }

            // Demon Eye AI (AI Style 2: Flying & Swooping)
            2 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let eye_center =
                    Vec2::new(self.body.position.x() + 15.0, self.body.position.y() + 16.0);
                let to_player = p_center - eye_center;
                let dist = to_player.length();

                self.frame_timer += 1;
                if self.frame_timer >= 6 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 2;
                }

                self.direction = if self.body.velocity.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if self.ai_state[0] == 0.0 {
                    // Hovering / Circling
                    self.ai_state[1] += 1.0;
                    let hover_x = if self.body.position.x() < player_pos.x() {
                        player_pos.x() - 150.0
                    } else {
                        player_pos.x() + 150.0
                    };
                    let hover_y = player_pos.y() - 100.0;
                    let hover_target = Vec2::new(hover_x, hover_y);
                    let to_hover = hover_target - self.body.position.0;

                    self.body.velocity += to_hover.clamp_length_max(0.18);
                    self.body.velocity = self.body.velocity.clamp_length_max(3.2);

                    if self.ai_state[1] >= 110.0 {
                        self.ai_state[0] = 1.0;
                        self.ai_state[1] = 0.0;
                        if dist > 1.0 {
                            let dir = to_player.normalize();
                            self.body.velocity = dir * 4.6;
                        }
                    }
                } else {
                    // Swoop Charge
                    self.ai_state[1] += 1.0;
                    if dist > 1.0 {
                        let dir = to_player.normalize();
                        self.body.velocity += dir * 0.12;
                        self.body.velocity = self.body.velocity.clamp_length_max(5.2);
                    }

                    if self.ai_state[1] >= 65.0 || dist < 32.0 {
                        self.ai_state[0] = 0.0;
                        self.ai_state[1] = 0.0;
                    }
                }
            }

            // Eye of Cthulhu Boss AI (AI Style 4)
            4 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let eye_center =
                    Vec2::new(self.body.position.x() + 50.0, self.body.position.y() + 55.0);
                let to_player = p_center - eye_center;
                let dist = to_player.length();

                // Phase 2 Health Threshold Check (HP <= 50%)
                if self.hp <= self.max_hp / 2 && self.ai_state[0] == 0.0 {
                    self.ai_state[0] = 1.0; // Phase transition state
                    self.ai_state[1] = 0.0;
                    self.defense = 0; // Drops defense to 0 in Phase 2
                    self.damage = 23; // Increases contact damage to 23
                }

                // Phase 1: Pupil intact, floating & charging + spawning Servants
                if self.ai_state[0] == 0.0 {
                    self.rotation =
                        to_player.y.atan2(to_player.x) - std::f32::consts::FRAC_PI_2;
                    self.animation_frame = (self.animation_frame + 1).min(2);

                    if self.ai_state[2] == 0.0 {
                        // Mode 0: Hover above player and spawn Servants
                        self.ai_state[1] += 1.0;
                        self.ai_state[3] += 1.0;

                        let hover_target = Vec2::new(p_center.x, p_center.y - 170.0);
                        let to_hover = hover_target - eye_center;
                        self.body.velocity += to_hover.clamp_length_max(0.22);
                        self.body.velocity = self.body.velocity.clamp_length_max(4.5);

                        // Spawn Servant of Cthulhu every 120 ticks
                        if self.ai_state[3] >= 120.0 {
                            self.ai_state[3] = 0.0;
                            let spawn_pos =
                                WorldPos::new(eye_center.x - 10.0, eye_center.y + 20.0);
                            let spawn_vel = if dist > 1.0 {
                                to_player.normalize() * 3.5
                            } else {
                                Vec2::new(0.0, 3.5)
                            };
                            self.pending_spawns.push((NpcId(5), spawn_pos, spawn_vel));
                        }

                        // Switch to Charge Mode after 360 ticks
                        if self.ai_state[1] >= 360.0 {
                            self.ai_state[2] = 1.0; // Charge 1
                            self.ai_state[1] = 0.0;
                        }
                    } else {
                        // Mode 1: 3x Charge Attacks
                        self.ai_state[1] += 1.0;
                        if self.ai_state[1] == 1.0 && dist > 1.0 {
                            self.body.velocity = to_player.normalize() * 8.5;
                        }

                        if self.ai_state[1] >= 48.0 {
                            self.ai_state[2] += 1.0;
                            self.ai_state[1] = 0.0;
                            if self.ai_state[2] > 3.0 {
                                self.ai_state[2] = 0.0; // Return to hover
                                self.ai_state[1] = 0.0;
                                self.ai_state[3] = 0.0;
                            }
                        }
                    }
                } else if self.ai_state[0] == 1.0 {
                    // Phase Transition: Spin, shake, and shed outer covering into teeth!
                    self.rotation += 0.40;
                    self.body.velocity *= 0.90;
                    self.ai_state[1] += 1.0;

                    // Flutter mouth frames
                    self.animation_frame = 2 + ((self.ai_state[1] as u32 / 8) % 2);

                    if self.ai_state[1] >= 75.0 {
                        self.ai_state[0] = 2.0; // Enter Phase 2
                        self.ai_state[1] = 0.0;
                        self.ai_state[2] = 0.0;
                    }
                } else {
                    // Phase 2: Mouth open with teeth (frames 3..5), rapid aggressive dashes!
                    self.rotation =
                        to_player.y.atan2(to_player.x) - std::f32::consts::FRAC_PI_2;
                    self.frame_timer += 1;
                    if self.frame_timer >= 6 {
                        self.frame_timer = 0;
                        self.animation_frame = 3 + ((self.animation_frame + 1) % 3);
                    }

                    if self.ai_state[2] == 0.0 {
                        // Short repositioning
                        self.ai_state[1] += 1.0;
                        let hover_target = Vec2::new(
                            p_center.x
                                + if eye_center.x < p_center.x {
                                    -180.0
                                } else {
                                    180.0
                                },
                            p_center.y - 120.0,
                        );
                        let to_hover = hover_target - eye_center;
                        self.body.velocity += to_hover.clamp_length_max(0.35);
                        self.body.velocity = self.body.velocity.clamp_length_max(6.5);

                        if self.ai_state[1] >= 90.0 {
                            self.ai_state[2] = 1.0;
                            self.ai_state[1] = 0.0;
                        }
                    } else {
                        // Rapid Phase 2 Dash (Speed 12.0 px/tick)
                        self.ai_state[1] += 1.0;
                        if self.ai_state[1] == 1.0 && dist > 1.0 {
                            self.body.velocity = to_player.normalize() * 12.0;
                        }

                        if self.ai_state[1] >= 40.0 {
                            self.ai_state[2] += 1.0;
                            self.ai_state[1] = 0.0;
                            if self.ai_state[2] > 4.0 {
                                self.ai_state[2] = 0.0;
                                self.ai_state[1] = 0.0;
                            }
                        }
                    }
                }
            }

            // Servant of Cthulhu AI (AI Style 5)
            5 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let serv_center =
                    Vec2::new(self.body.position.x() + 10.0, self.body.position.y() + 10.0);
                let to_player = p_center - serv_center;
                let dist = to_player.length();

                self.frame_timer += 1;
                if self.frame_timer >= 5 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 2;
                }

                if dist > 1.0 {
                    let dir = to_player.normalize();
                    self.body.velocity = dir * 3.6;
                    self.rotation = dir.y.atan2(dir.x) - std::f32::consts::FRAC_PI_2;
                }
            }

            // Skeleton AI (AI Style 3 Fighter AI)
            21 => {
                let dx = player_pos.x() - self.body.position.x();
                let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                let target_vx = dir * 1.8;
                self.body.velocity.x = self.body.velocity.x * 0.8 + target_vx * 0.2;

                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = -6.0;
                }

                if self.body.on_ground && self.body.velocity.x.abs() > 0.2 {
                    self.frame_timer += 1;
                    if self.frame_timer >= 4 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 15;
                    }
                } else {
                    self.animation_frame = 0;
                }
            }

            // Cave Bat AI (AI Style 14 Bat AI)
            49 => {
                self.frame_timer += 1;
                if self.frame_timer >= 5 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 4;
                }

                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let bat_center =
                    Vec2::new(self.body.position.x() + 11.0, self.body.position.y() + 9.0);
                let to_player = p_center - bat_center;

                self.ai_state[1] += 1.0;
                let wave = (self.ai_state[1] * 0.15).sin() * 1.5;

                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir_x > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                self.body.velocity.x = dir_x * 2.8;
                self.body.velocity.y = (to_player.y * 0.04).clamp(-2.5, 2.5) + wave;
            }

            // Giant Worm Head (AI Style 6 Worm AI)
            10 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let head_center =
                    Vec2::new(self.body.position.x() + 9.0, self.body.position.y() + 9.0);
                let to_player = p_center - head_center;
                let dist = to_player.length();

                let head_tx =
                    (head_center.x / terraria_core::constants::TILE_SIZE).floor() as i32;
                let head_ty =
                    (head_center.y / terraria_core::constants::TILE_SIZE).floor() as i32;
                let in_solid_tile = world
                    .get_tile(terraria_core::prelude::TilePos::new(head_tx, head_ty))
                    .is_some_and(|t| t.is_solid());

                if in_solid_tile {
                    if dist > 1.0 {
                        let dir = to_player.normalize();
                        self.body.velocity = dir * 4.8;
                    }
                } else {
                    self.body.velocity.y += 0.15;
                    self.body.velocity.x = self.body.velocity.x.clamp(-5.0, 5.0);
                }

                if self.body.velocity.length_squared() > 0.01 {
                    self.rotation = self.body.velocity.y.atan2(self.body.velocity.x)
                        + std::f32::consts::FRAC_PI_2;
                }
            }

            // Giant Worm Body & Tail (Follow leader segment)
            11 | 12 => {
                if let Some(leader) = self.leader_pos {
                    let diff = leader.0 - self.body.position.0;
                    let dist = diff.length();
                    if dist > 16.0 {
                        let move_dir = diff.normalize();
                        self.body.position = WorldPos::new(
                            leader.x() - move_dir.x * 16.0,
                            leader.y() - move_dir.y * 16.0,
                        );
                        self.rotation = move_dir.y.atan2(move_dir.x) + std::f32::consts::FRAC_PI_2;
                    }
                }
            }

            // Town NPC AI (Guide 22, Merchant 17, Nurse 18, Demolitionist 19, Old Man 37, Clothier 38)
            22 | 17 | 18 | 19 | 37 | 38 => {
                self.update_town_npc_ai(player_pos, is_daytime, world, _registry);
            }

            // Skeletron Head AI (AI Style 11)
            35 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let head_center = Vec2::new(self.body.position.x() + 40.0, self.body.position.y() + 50.0);
                let to_player = p_center - head_center;
                let dist = to_player.length();

                // Dawn Enrage (Dungeon Guardian Mode at daybreak)
                if is_daytime {
                    self.defense = 9999;
                    self.damage = 1000;
                    self.rotation += 0.40;
                    if dist > 1.0 {
                        self.body.velocity = to_player.normalize() * 14.0;
                    }
                    return;
                }

                // AI States: 0 = Floating hover with sinusoidal sway, 1 = Spinning attack charge
                if self.ai_state[1] == 0.0 {
                    // Normal floating hover above player
                    self.defense = 10;
                    self.damage = 32;
                    self.rotation = 0.0;
                    self.ai_state[2] += 1.0;

                    let sway = (self.ai_state[2] * 0.04).sin() * 120.0;
                    let target = Vec2::new(p_center.x + sway, p_center.y - 180.0);
                    let to_target = target - head_center;

                    self.body.velocity += to_target.clamp_length_max(0.20);
                    self.body.velocity = self.body.velocity.clamp_length_max(4.0);

                    // Switch to Spin Attack after 400 ticks (~6.6s)
                    if self.ai_state[2] >= 400.0 {
                        self.ai_state[1] = 1.0;
                        self.ai_state[2] = 0.0;
                        self.ai_state[3] = 0.0;
                    }
                } else {
                    // Spinning Attack Charge
                    self.defense = 0;
                    self.damage = 64; // Damage doubles while spinning
                    self.rotation += 0.35;
                    self.ai_state[3] += 1.0;

                    if dist > 1.0 {
                        let dir = to_player.normalize();
                        self.body.velocity += dir * 0.15;
                        self.body.velocity = self.body.velocity.clamp_length_max(5.8);
                    }

                    // Return to hover after 280 ticks (~4.6s)
                    if self.ai_state[3] >= 280.0 {
                        self.ai_state[1] = 0.0;
                        self.ai_state[2] = 0.0;
                        self.ai_state[3] = 0.0;
                        self.rotation = 0.0;
                    }
                }
            }

            // Skeletron Hand AI (Sweeping arm swipes attached to head)
            36 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let hand_center = Vec2::new(self.body.position.x() + 26.0, self.body.position.y() + 26.0);
                let to_player = p_center - hand_center;
                let dist = to_player.length();

                self.ai_state[1] += 1.0;
                let side_offset = self.ai_state[0] * 140.0;

                if self.ai_state[2] == 0.0 {
                    // Hover beside head / above player
                    let target = Vec2::new(p_center.x + side_offset, p_center.y - 60.0);
                    let to_target = target - hand_center;
                    self.body.velocity += to_target.clamp_length_max(0.25);
                    self.body.velocity = self.body.velocity.clamp_length_max(5.0);

                    if self.ai_state[1] >= 180.0 {
                        self.ai_state[2] = 1.0; // Initiate swipe
                        self.ai_state[1] = 0.0;
                    }
                } else {
                    // Swipe down toward player
                    if self.ai_state[1] == 1.0 && dist > 1.0 {
                        self.body.velocity = to_player.normalize() * 8.0;
                    }
                    if self.ai_state[1] >= 45.0 {
                        self.ai_state[2] = 0.0;
                        self.ai_state[1] = 0.0;
                    }
                }
            }

            // Dungeon Guardian AI (Rapid spinning instakill)
            68 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let guard_center = Vec2::new(self.body.position.x() + 40.0, self.body.position.y() + 50.0);
                let to_player = p_center - guard_center;
                let dist = to_player.length();

                self.rotation += 0.40;
                if dist > 1.0 {
                    self.body.velocity = to_player.normalize() * 16.0;
                }
            }

            // Angry Bones AI (AI Style 3 Fighter)
            31 => {
                let dx = player_pos.x() - self.body.position.x();
                let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 { Direction::Right } else { Direction::Left };

                let target_vx = dir * 2.2;
                self.body.velocity.x = self.body.velocity.x * 0.8 + target_vx * 0.2;

                if self.body.on_ground && (self.body.against_wall_left || self.body.against_wall_right) {
                    self.body.velocity.y = -6.2;
                }
            }

            // Dark Caster AI (Spellcaster - fires Water Spheres)
            34 => {
                let dx = player_pos.x() - self.body.position.x();
                self.direction = if dx > 0.0 { Direction::Right } else { Direction::Left };
                self.body.velocity.x *= 0.8;

                self.ai_state[1] += 1.0;
                if self.ai_state[1] >= 180.0 {
                    self.ai_state[1] = 0.0;
                    // Fire Water Sphere projectile
                    let spawn_pos = WorldPos::new(self.body.position.x() + 9.0, self.body.position.y() + 10.0);
                    let to_p = player_pos.0 - spawn_pos.0;
                    let vel = if to_p.length() > 1.0 { to_p.normalize() * 4.0 } else { Vec2::new(4.0, 0.0) };
                    self.pending_spawns.push((NpcId(16), spawn_pos, vel));
                }
            }

            // Cursed Skull AI (Floats through walls)
            32 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let skull_center = Vec2::new(self.body.position.x() + 13.0, self.body.position.y() + 14.0);
                let to_player = p_center - skull_center;
                let dist = to_player.length();

                self.ai_state[1] += 1.0;
                if dist > 1.0 {
                    let dir = to_player.normalize();
                    self.body.velocity += dir * 0.08;
                    self.body.velocity = self.body.velocity.clamp_length_max(2.5);
                    self.rotation = dir.y.atan2(dir.x);
                }
            }

            _ => {}
        }
    }

    /// Style 7 Town NPC AI: causal day wandering, night home returning/standing, player conversation facing.
    pub fn update_town_npc_ai(
        &mut self,
        player_pos: WorldPos,
        is_daytime: bool,
        world: &WorldMap,
        _registry: &TileRegistry,
    ) {
        let to_player = player_pos.0 - self.body.position.0;
        let dist_to_player = to_player.length();

        // If player is speaking or nearby, turn towards player and pause walking
        if dist_to_player < 56.0 {
            self.direction = if to_player.x >= 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
            self.body.velocity.x *= 0.5;
            self.animation_frame = 0;
            return;
        }

        // Night behavior: return to assigned home or stay inside
        if !is_daytime {
            if let Some(home) = self.home_tile {
            let home_center_x = home.x as f32 * 16.0 + 8.0;
            let dx_to_home = home_center_x - self.body.position.x();

            if dx_to_home.abs() < 12.0 {
                // Safely at home: stand still
                self.body.velocity.x = 0.0;
                self.animation_frame = 0;
                return;
            }

            // If player is far away, instantly teleport home at night
            if dist_to_player > 500.0 {
                self.body.position =
                    WorldPos::new(home.x as f32 * 16.0, (home.y as f32 - 1.0) * 16.0);
                self.body.velocity = Vec2::ZERO;
                self.animation_frame = 0;
                return;
            }

            // Walk toward home
            let target_dir = if dx_to_home > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
            self.direction = target_dir;
            let walk_speed = 1.0;
            self.body.velocity.x = match target_dir {
                Direction::Right => walk_speed,
                Direction::Left => -walk_speed,
            };

            // Animate walking
            self.frame_timer += 1;
            if self.frame_timer >= 6 {
                self.frame_timer = 0;
                self.animation_frame = (self.animation_frame % 14) + 1;
            }

            // Obstacle jumping
            let check_x = (if target_dir == Direction::Right {
                self.body.position.x() + 20.0
            } else {
                self.body.position.x() - 4.0
            } / 16.0) as i32;
            let check_y = ((self.body.position.y() + 20.0) / 16.0) as i32;
            if let Some(t) = world.get_tile(TilePos::new(check_x, check_y)) {
                if t.is_solid() && self.body.on_ground {
                    self.body.velocity.y = -5.0; // Hop over obstacle
                }
            }
            return;
            }
        }

        // Daytime casual wandering
        self.ai_state[0] += 1.0; // Timer
        if self.ai_state[0] < 120.0 {
            // Idle pause
            self.body.velocity.x *= 0.6;
            self.animation_frame = 0;
        } else if self.ai_state[0] < 260.0 {
            // Walk in current direction
            let walk_speed = 0.75;
            self.body.velocity.x = match self.direction {
                Direction::Right => walk_speed,
                Direction::Left => -walk_speed,
            };
            self.frame_timer += 1;
            if self.frame_timer >= 7 {
                self.frame_timer = 0;
                self.animation_frame = (self.animation_frame % 14) + 1;
            }

            // Obstacle check
            let check_x = (if self.direction == Direction::Right {
                self.body.position.x() + 20.0
            } else {
                self.body.position.x() - 4.0
            } / 16.0) as i32;
            let check_y = ((self.body.position.y() + 20.0) / 16.0) as i32;
            if let Some(t) = world.get_tile(TilePos::new(check_x, check_y)) {
                if t.is_solid() {
                    if self.body.on_ground {
                        self.body.velocity.y = -5.0;
                    } else {
                        // Reverse direction
                        self.direction = match self.direction {
                            Direction::Right => Direction::Left,
                            Direction::Left => Direction::Right,
                        };
                    }
                }
            }
        } else {
            // Reset wander timer and toggle direction
            self.ai_state[0] = 0.0;
            self.direction = match self.direction {
                Direction::Right => Direction::Left,
                Direction::Left => Direction::Right,
            };
        }
    }

    /// Applies combat damage and knockback impulse. Returns `true` if entity died.
    pub fn take_damage(&mut self, damage: i32, knockback: Vec2) -> bool {
        self.hp -= damage;
        self.body.velocity = knockback;
        self.invulnerable_ticks = 12;

        if self.hp <= 0 {
            self.hp = 0;
            self.active = false;
            true
        } else {
            false
        }
    }

    /// Generates authentic Terraria loot drops on death.
    pub fn generate_drops(&self, tick_seed: u64) -> Vec<Item> {
        let mut drops = Vec::new();
        match self.npc_type.0 {
            // Slime: 1-2 Gel (ID 23) + 1-5 Copper Coins (ID 71)
            1 => {
                let gel_count = 1 + (tick_seed % 2) as i32;
                let coin_count = 1 + (tick_seed % 5) as i32;
                drops.push(Item::new(ItemId(23), gel_count));
                drops.push(Item::new(ItemId(71), coin_count));
            }
            // Demon Eye: 5-20 Copper Coins, 33% chance of Lens (ID 68)
            2 => {
                let coin_count = 5 + (tick_seed % 16) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
                if tick_seed.is_multiple_of(3) {
                    drops.push(Item::new(ItemId(68), 1)); // Lens
                }
            }
            // Zombie: 5-15 Copper Coins (ID 71), 2% chance of Shackle (ID 216)
            3 => {
                let coin_count = 5 + (tick_seed % 11) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
                if tick_seed.is_multiple_of(50) {
                    drops.push(Item::new(ItemId(216), 1)); // Shackle
                }
            }
            // Eye of Cthulhu (NPC ID 4): Demonite Ore (30-87), Corrupt Seeds (1-3), Unholy Arrows (20-49), Lesser Healing Potions (5-15), Silver Coins (100-300)
            4 => {
                let ore_count = 30 + (tick_seed % 58) as i32;
                let seed_count = 1 + (tick_seed % 3) as i32;
                let arrow_count = 20 + (tick_seed % 30) as i32;
                let pot_count = 5 + (tick_seed % 11) as i32;
                let coin_count = 100 + (tick_seed % 200) as i32;
                drops.push(Item::new(ItemId(56), ore_count)); // Demonite Ore
                drops.push(Item::new(ItemId(59), seed_count)); // Corrupt Seeds
                drops.push(Item::new(ItemId(47), arrow_count)); // Unholy Arrow
                drops.push(Item::new(ItemId(28), pot_count)); // Lesser Healing Potion
                drops.push(Item::new(ItemId(72), coin_count)); // Silver Coins
            }
            // Servant of Cthulhu (NPC ID 5): 1-3 Copper Coins, 10% chance for Lesser Healing Potion
            5 => {
                let coin_count = 1 + (tick_seed % 3) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
                if tick_seed.is_multiple_of(10) {
                    drops.push(Item::new(ItemId(28), 1)); // Lesser Healing Potion
                }
            }
            // Skeleton (NPC ID 21): 1-3 Bones (ID 154), 10-30 Copper Coins (ID 71), Hook (ID 118, 4% drop)
            21 => {
                let bone_count = 1 + (tick_seed % 3) as i32;
                let coin_count = 10 + (tick_seed % 21) as i32;
                drops.push(Item::new(ItemId(154), bone_count)); // Bone
                drops.push(Item::new(ItemId(71), coin_count)); // Copper Coins
                if tick_seed.is_multiple_of(25) {
                    drops.push(Item::new(ItemId(118), 1)); // Hook
                }
            }
            // Cave Bat (NPC ID 49): 1-5 Copper Coins (ID 71), Depth Meter (ID 17, 2% drop)
            49 => {
                let coin_count = 1 + (tick_seed % 5) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
                if tick_seed.is_multiple_of(50) {
                    drops.push(Item::new(ItemId(17), 1)); // Depth Meter
                }
            }
            // Giant Worm (NPC ID 10): 20-50 Copper Coins (ID 71)
            10..=12 => {
                let coin_count = 20 + (tick_seed % 31) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
            }
            // Skeletron Head (NPC ID 35): 25-40 Bones (ID 154), 5-15 Lesser Healing Potions (ID 28), 3 Gold (ID 73)
            35 => {
                let bone_count = 25 + (tick_seed % 16) as i32;
                let pot_count = 5 + (tick_seed % 11) as i32;
                drops.push(Item::new(ItemId(154), bone_count)); // Bone
                drops.push(Item::new(ItemId(28), pot_count));   // Lesser Healing Potion
                drops.push(Item::new(ItemId(73), 3));           // 3 Gold Coins
            }
            // Angry Bones (NPC ID 31): 1-3 Bones (ID 154), 20-50 Copper Coins (ID 71)
            31 => {
                let bone_count = 1 + (tick_seed % 3) as i32;
                let coin_count = 20 + (tick_seed % 31) as i32;
                drops.push(Item::new(ItemId(154), bone_count));
                drops.push(Item::new(ItemId(71), coin_count));
            }
            // Dark Caster (NPC ID 34): 1-2 Bones, Water Bolt (Item 165, 2% drop)
            34 => {
                drops.push(Item::new(ItemId(154), 2));
                if tick_seed.is_multiple_of(50) {
                    drops.push(Item::new(ItemId::WATER_BOLT, 1));
                }
            }
            // Cursed Skull (NPC ID 32): 1-2 Bones, 20-40 Copper Coins
            32 => {
                drops.push(Item::new(ItemId(154), 1));
                drops.push(Item::new(ItemId(71), 20 + (tick_seed % 21) as i32));
            }

            _ => {}
        }
        drops
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slime_creation_and_damage() {
        let mut slime = Npc::new_green_slime(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(slime.hp, 14);
        assert_eq!(slime.damage, 6);
        assert_eq!(slime.defense, 0);

        let killed = slime.take_damage(8, Vec2::new(2.0, -3.0));
        assert!(!killed);
        assert_eq!(slime.hp, 6);
    }

    #[test]
    fn test_demon_eye_creation_and_ai_flight() {
        let mut eye = Npc::new_demon_eye(EntityId(5), WorldPos::new(200.0, 100.0));
        assert_eq!(eye.hp, 60);
        assert_eq!(eye.defense, 2);
        assert_eq!(eye.damage, 18);
        assert_eq!(eye.body.gravity, 0.0, "Demon Eye must ignore gravity");

        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let player_p = WorldPos::new(200.0, 300.0);

        // Run AI for several frames
        for _ in 0..120 {
            eye.update_ai(player_p, &world, &registry);
        }

        // Demon Eye should have transitioned to charge state or gained velocity towards player
        assert!(eye.body.velocity.length() > 0.1);

        // Generate drops on slay
        let drops = eye.generate_drops(3);
        assert!(drops.iter().any(|d| d.id.0 == 71), "Must drop coins");
        assert!(drops.iter().any(|d| d.id.0 == 68), "Must drop lens");
    }

    #[test]
    fn test_zombie_creation_and_ai_obstacle_jump() {
        let mut zombie = Npc::new_zombie(EntityId(2), WorldPos::new(100.0, 100.0));
        assert_eq!(zombie.hp, 45);
        assert_eq!(zombie.defense, 6);
        assert_eq!(zombie.damage, 14);

        // Simulate obstacle hit
        zombie.body.on_ground = true;
        zombie.body.against_wall_right = true;

        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        zombie.update_ai(WorldPos::new(200.0, 100.0), &world, &registry);

        assert!(
            zombie.body.velocity.y < -5.0,
            "Zombie should jump over obstacle"
        );
        assert_eq!(zombie.direction, Direction::Right);
    }

    #[test]
    fn test_eye_of_cthulhu_phases_and_servant_spawning() {
        let mut eoc = Npc::new_eye_of_cthulhu(EntityId(10), WorldPos::new(200.0, 100.0));
        assert_eq!(eoc.hp, 2800);
        assert_eq!(eoc.defense, 12);
        assert_eq!(eoc.damage, 15);
        assert_eq!(eoc.knockback_resist, 1.0, "Boss is immune to knockback");
        assert!(eoc.boss);

        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let player_p = WorldPos::new(200.0, 300.0);

        // Run AI for 130 ticks to trigger Servant spawn
        for _ in 0..130 {
            eoc.update_ai(player_p, &world, &registry);
        }
        assert!(
            !eoc.pending_spawns.is_empty(),
            "Eye of Cthulhu must queue Servant of Cthulhu spawn"
        );
        let (serv_id, serv_pos, serv_vel) = eoc.pending_spawns.pop().unwrap();
        assert_eq!(serv_id.0, 5);
        let servant = Npc::new_servant_of_cthulhu(EntityId(11), serv_pos, serv_vel);
        assert_eq!(servant.hp, 8);
        assert_eq!(servant.damage, 12);

        // Reduce HP to 1300 (< 50%) to trigger Phase 2 transition
        eoc.hp = 1300;
        eoc.update_ai(player_p, &world, &registry);
        assert_eq!(eoc.ai_state[0], 1.0, "Should enter transforming state");
        assert_eq!(eoc.defense, 0, "Phase 2 defense drops to 0");
        assert_eq!(eoc.damage, 23, "Phase 2 damage increases to 23");

        // Advance through transformation
        for _ in 0..80 {
            eoc.update_ai(player_p, &world, &registry);
        }
        assert_eq!(eoc.ai_state[0], 2.0, "Should be in active Phase 2");
        assert!(eoc.animation_frame >= 3, "Frame should be mouth open (>= 3)");

        // Drops test
        let drops = eoc.generate_drops(42);
        assert!(drops.iter().any(|d| d.id.0 == 56), "Demonite Ore drop");
        assert!(drops.iter().any(|d| d.id.0 == 47), "Unholy Arrow drop");
        assert!(drops.iter().any(|d| d.id.0 == 28), "Lesser Healing Potion drop");
    }

    #[test]
    fn test_skeleton_creation_ai_and_drops() {
        let mut skel = Npc::new_skeleton(EntityId(20), WorldPos::new(100.0, 100.0));
        assert_eq!(skel.hp, 60);
        assert_eq!(skel.defense, 8);
        assert_eq!(skel.damage, 20);
        assert_eq!(skel.knockback_resist, 0.40);

        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();
        let player_p = WorldPos::new(200.0, 100.0);

        skel.update_ai(player_p, &world, &registry);
        assert_eq!(skel.direction, Direction::Right);
        assert!(skel.body.velocity.x > 0.0);

        // Test obstacle jumping when blocked
        skel.body.on_ground = true;
        skel.body.against_wall_right = true;
        skel.update_ai(player_p, &world, &registry);
        assert_eq!(skel.body.velocity.y, -6.0, "Skeleton must jump when blocked by wall");

        // Test authentic drops
        let drops = skel.generate_drops(25);
        assert!(drops.iter().any(|d| d.id.0 == 154), "Must drop Bones");
        assert!(drops.iter().any(|d| d.id.0 == 71), "Must drop Coins");
        assert!(drops.iter().any(|d| d.id.0 == 118), "Must drop Hook on qualifying seed");
    }

    #[test]
    fn test_cave_bat_flight_and_swoop() {
        let mut bat = Npc::new_cave_bat(EntityId(21), WorldPos::new(100.0, 100.0));
        assert_eq!(bat.hp, 16);
        assert_eq!(bat.defense, 2);
        assert_eq!(bat.damage, 13);
        assert_eq!(bat.body.gravity, 0.0);

        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();
        let player_p = WorldPos::new(150.0, 120.0);

        bat.update_ai(player_p, &world, &registry);
        assert!(bat.body.velocity.x > 0.0, "Bat should swoop toward player");

        let drops = bat.generate_drops(50);
        assert!(drops.iter().any(|d| d.id.0 == 71), "Must drop Coins");
        assert!(drops.iter().any(|d| d.id.0 == 17), "Must drop Depth Meter on qualifying seed");
    }

    #[test]
    fn test_giant_worm_segment_following() {
        let world = WorldMap::new(30, 30);
        let registry = TileRegistry::new();

        let mut head = Npc::new_giant_worm_head(EntityId(30), WorldPos::new(100.0, 100.0));
        let mut body = Npc::new_giant_worm_body(EntityId(31), WorldPos::new(84.0, 100.0));
        let mut tail = Npc::new_giant_worm_tail(EntityId(32), WorldPos::new(68.0, 100.0));

        let player_p = WorldPos::new(200.0, 100.0);

        // Head moves toward player
        head.body.position = WorldPos::new(120.0, 100.0);

        // Link segments
        body.leader_pos = Some(head.body.position);
        body.update_ai(player_p, &world, &registry);

        tail.leader_pos = Some(body.body.position);
        tail.update_ai(player_p, &world, &registry);

        // Distance between body and head should be maintained at 16 px
        let dist_head_body = (head.body.position.0 - body.body.position.0).length();
        let dist_body_tail = (body.body.position.0 - tail.body.position.0).length();

        assert!((dist_head_body - 16.0).abs() < 0.1, "Body must trail head at 16px, got {}", dist_head_body);
        assert!((dist_body_tail - 16.0).abs() < 0.1, "Tail must trail body at 16px, got {}", dist_body_tail);
    }

    #[test]
    fn test_town_npc_stats_and_friendly() {
        let guide = Npc::new_guide(EntityId(40), WorldPos::new(100.0, 100.0));
        assert_eq!(guide.hp, 250);
        assert_eq!(guide.defense, 15);
        assert!(guide.friendly);
        assert!(guide.town_npc);
        assert_eq!(guide.npc_type, NpcId::GUIDE);

        let merchant = Npc::new_merchant(EntityId(41), WorldPos::new(100.0, 100.0));
        assert_eq!(merchant.hp, 250);
        assert!(merchant.friendly);
        assert!(merchant.town_npc);
        assert_eq!(merchant.npc_type, NpcId::MERCHANT);

        let nurse = Npc::new_nurse(EntityId(42), WorldPos::new(100.0, 100.0));
        assert_eq!(nurse.hp, 250);
        assert!(nurse.friendly);
        assert!(nurse.town_npc);
        assert_eq!(nurse.npc_type, NpcId::NURSE);

        let demo = Npc::new_demolitionist(EntityId(43), WorldPos::new(100.0, 100.0));
        assert_eq!(demo.hp, 250);
        assert!(demo.friendly);
        assert!(demo.town_npc);
        assert_eq!(demo.npc_type, NpcId::DEMOLITIONIST);
    }

    #[test]
    fn test_town_npc_ai_player_proximity_and_home_seeking() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let mut guide = Npc::new_guide(EntityId(44), WorldPos::new(100.0, 100.0));
        guide.home_tile = Some(TilePos::new(10, 10)); // Home at x=160, y=160

        // 1. Daytime wandering
        guide.update_ai_with_context(WorldPos::new(400.0, 100.0), true, &world, &registry);
        // Player is far away during daytime, so guide idles or wanders
        assert!(guide.animation_frame < 16);

        // 2. Player approaches closely (<56px) -> Guide turns to face player and halts
        guide.update_ai_with_context(WorldPos::new(130.0, 100.0), true, &world, &registry);
        assert_eq!(guide.direction, Direction::Right);
        assert_eq!(guide.animation_frame, 0);

        // 3. Nighttime home seeking
        // Set guide at x=100 (left of home at x=168)
        guide.body.position = WorldPos::new(100.0, 100.0);
        guide.update_ai_with_context(WorldPos::new(300.0, 100.0), false, &world, &registry);
        assert_eq!(guide.direction, Direction::Right);
        assert!(guide.body.velocity.x > 0.0, "Guide should walk toward home at night");

        // 4. Nighttime arrived at home (<12px)
        guide.body.position = WorldPos::new(165.0, 160.0);
        guide.update_ai_with_context(WorldPos::new(300.0, 100.0), false, &world, &registry);
        assert_eq!(guide.body.velocity.x, 0.0, "Guide should stand still once arrived at home");
        assert_eq!(guide.animation_frame, 0);

        // 5. Offscreen teleportation at night (>500px from player)
        guide.body.position = WorldPos::new(900.0, 100.0);
        guide.update_ai_with_context(WorldPos::new(100.0, 100.0), false, &world, &registry);
        assert_eq!(guide.body.position.x(), 160.0, "Guide must teleport to home when offscreen at night");
    }

    #[test]
    fn test_skeletron_head_spinning_phase_and_stats() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();
        let mut skel = Npc::new_skeletron_head(EntityId(100), WorldPos::new(200.0, 100.0));

        assert_eq!(skel.hp, 4400);
        assert_eq!(skel.defense, 10);
        assert_eq!(skel.damage, 32);
        assert!(skel.boss);

        // Hover mode
        skel.update_ai_with_context(WorldPos::new(200.0, 300.0), false, &world, &registry);
        assert_eq!(skel.defense, 10);
        assert_eq!(skel.damage, 32);

        // Force transition to spin attack (ai_state[1] = 1.0)
        skel.ai_state[1] = 1.0;
        skel.update_ai_with_context(WorldPos::new(200.0, 300.0), false, &world, &registry);
        assert_eq!(skel.defense, 0, "Defense must drop to 0 during spin attack");
        assert_eq!(skel.damage, 64, "Damage must double to 64 during spin attack");
        assert!(skel.rotation > 0.0, "Skeletron must spin during attack");

        // Test dawn enrage
        skel.update_ai_with_context(WorldPos::new(200.0, 300.0), true, &world, &registry);
        assert_eq!(skel.defense, 9999, "Must enrage to 9999 defense at daytime");
        assert_eq!(skel.damage, 1000, "Must deal 1000 damage at daytime");
    }

    #[test]
    fn test_dungeon_guardian_stats_and_speed() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();
        let mut guardian = Npc::new_dungeon_guardian(EntityId(101), WorldPos::new(500.0, 500.0));

        assert_eq!(guardian.hp, 1000);
        assert_eq!(guardian.defense, 9999);
        assert_eq!(guardian.damage, 9000);

        // Update toward player at (500, 200)
        guardian.update_ai(WorldPos::new(500.0, 200.0), &world, &registry);
        assert!(guardian.body.velocity.length() > 10.0, "Guardian must charge at high speed");
    }

    #[test]
    fn test_old_man_npc_at_dungeon_entrance() {
        let old_man = Npc::new_old_man(EntityId(102), WorldPos::new(9695.0, 3336.0));
        assert!(old_man.friendly);
        assert!(old_man.town_npc);
        assert_eq!(old_man.npc_type, NpcId::OLD_MAN);
    }
}
