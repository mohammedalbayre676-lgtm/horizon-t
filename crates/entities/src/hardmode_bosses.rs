//! Hardmode and Endgame boss encounters: stats scaling, multi-part state machines,
//! phase transitions, AI styles, and authentic Terraria 1.4.5.0 parity.
//!
//! Includes:
//! - Mechanical Bosses:
//!   - The Twins: Retinazer (`125`) & Spazmatism (`126`)
//!   - The Destroyer: Head (`134`), Body (`135`), Tail (`136`), Probe (`139`)
//!   - Skeletron Prime: Head (`127`), Prime Cannon (`128`), Prime Saw (`129`),
//!     Prime Vice (`130`), Prime Laser (`131`)
//! - Plantera (`262`), Tentacle (`264`), Spore (`265`)
//! - Golem: Body (`245`), Head (`246`), Fists (`247`/`248`), Free Head (`249`)
//! - Duke Fishron (`370`), Sharkron (`372`)
//! - Lunatic Cultist (`439`), Cultist Clone (`440`)
//! - Moon Lord: Core (`398`), Head Eye (`396`), Hand Eyes (`397`), True Eye of Cthulhu (`400`)

use crate::npc::Npc;
use glam::Vec2;
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, ProjectileId, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

// --- Queen Slime, Empress of Light & Lunar Pillars ---
pub const NPC_QUEEN_SLIME: NpcId = NpcId(657);
pub const NPC_CRYSTAL_SLIME: NpcId = NpcId(658);
pub const NPC_BOUNCY_SLIME: NpcId = NpcId(659);
pub const NPC_HEAVENLY_SLIME: NpcId = NpcId(660);
pub const NPC_EMPRESS_OF_LIGHT: NpcId = NpcId(636);
pub const NPC_SOLAR_PILLAR: NpcId = NpcId(517);
pub const NPC_VORTEX_PILLAR: NpcId = NpcId(422);
pub const NPC_NEBULA_PILLAR: NpcId = NpcId(507);
pub const NPC_STARDUST_PILLAR: NpcId = NpcId(493);

// --- Space & Hardmode Miniboss / Key Enemy NPC IDs ---
pub const NPC_HARPY: NpcId = NpcId(48);
pub const NPC_MIMIC: NpcId = NpcId(85);
pub const NPC_WYVERN_HEAD: NpcId = NpcId(87);
pub const NPC_WYVERN_LEGS: NpcId = NpcId(88);
pub const NPC_WYVERN_BODY: NpcId = NpcId(89);
pub const NPC_WYVERN_BODY_2: NpcId = NpcId(90);
pub const NPC_WYVERN_BODY_3: NpcId = NpcId(91);
pub const NPC_WYVERN_TAIL: NpcId = NpcId(92);
pub const NPC_CORRUPT_MIMIC: NpcId = NpcId(473);
pub const NPC_CRIMSON_MIMIC: NpcId = NpcId(474);
pub const NPC_HALLOWED_MIMIC: NpcId = NpcId(475);

// --- Mechanical Bosses NPC IDs ---
pub const NPC_RETINAZER: NpcId = NpcId(125);
pub const NPC_SPAZMATISM: NpcId = NpcId(126);
pub const NPC_THE_DESTROYER: NpcId = NpcId(134);
pub const NPC_THE_DESTROYER_BODY: NpcId = NpcId(135);
pub const NPC_THE_DESTROYER_TAIL: NpcId = NpcId(136);
pub const NPC_PROBE: NpcId = NpcId(139);
pub const NPC_SKELETRON_PRIME: NpcId = NpcId(127);
pub const NPC_PRIME_CANNON: NpcId = NpcId(128);
pub const NPC_PRIME_SAW: NpcId = NpcId(129);
pub const NPC_PRIME_VICE: NpcId = NpcId(130);
pub const NPC_PRIME_LASER: NpcId = NpcId(131);

// --- Hardmode Jungle & Temple NPC IDs ---
pub const NPC_PLANTERA: NpcId = NpcId(262);
pub const NPC_PLANTERAS_HOOK: NpcId = NpcId(263);
pub const NPC_PLANTERAS_TENTACLE: NpcId = NpcId(264);
pub const NPC_PLANTERA_SPORE: NpcId = NpcId(265);
pub const NPC_GOLEM: NpcId = NpcId(245);
pub const NPC_GOLEM_HEAD: NpcId = NpcId(246);
pub const NPC_GOLEM_FIST_LEFT: NpcId = NpcId(247);
pub const NPC_GOLEM_FIST_RIGHT: NpcId = NpcId(248);
pub const NPC_GOLEM_HEAD_FREE: NpcId = NpcId(249);

// --- Endgame Boss NPC IDs ---
pub const NPC_DUKE_FISHRON: NpcId = NpcId(370);
pub const NPC_DETONATING_BUBBLE: NpcId = NpcId(371);
pub const NPC_SHARKRON: NpcId = NpcId(372);
pub const NPC_LUNATIC_CULTIST: NpcId = NpcId(439);
pub const NPC_CULTIST_CLONE: NpcId = NpcId(440);
pub const NPC_PHANTASM_DRAGON: NpcId = NpcId(454);
pub const NPC_MOON_LORD_CORE: NpcId = NpcId(398);
pub const NPC_MOON_LORD_HEAD: NpcId = NpcId(396);
pub const NPC_MOON_LORD_HAND_LEFT: NpcId = NpcId(397);
pub const NPC_MOON_LORD_HAND_RIGHT: NpcId = NpcId(399);
pub const NPC_TRUE_EYE_OF_CTHULHU: NpcId = NpcId(400);

// --- Projectile IDs ---
pub const PROJ_DEATH_LASER: ProjectileId = ProjectileId(100);
pub const PROJ_CURSED_FLAME: ProjectileId = ProjectileId(96);
pub const PROJ_EYE_FIRE: ProjectileId = ProjectileId(101);
pub const PROJ_PRIME_CANNONBALL: ProjectileId = ProjectileId(102);
pub const PROJ_PLANTERA_SEED: ProjectileId = ProjectileId(274);
pub const PROJ_PLANTERA_POISON_SEED: ProjectileId = ProjectileId(275);
pub const PROJ_PLANTERA_THORN_BALL: ProjectileId = ProjectileId(276);
pub const PROJ_GOLEM_FIREBALL: ProjectileId = ProjectileId(258);
pub const PROJ_GOLEM_EYE_BEAM: ProjectileId = ProjectileId(259);
pub const PROJ_DETONATING_BUBBLE: ProjectileId = ProjectileId(371);
pub const PROJ_SHARKNADO: ProjectileId = ProjectileId(372);
pub const PROJ_SHARKNADO_VORTEX: ProjectileId = ProjectileId(384);
pub const PROJ_CTHULHUNADO: ProjectileId = ProjectileId(386);
pub const PROJ_CULTIST_FIREBALL: ProjectileId = ProjectileId(464);
pub const PROJ_CULTIST_ICE_MIST: ProjectileId = ProjectileId(465);
pub const PROJ_CULTIST_LIGHTNING: ProjectileId = ProjectileId(466);
pub const PROJ_PHANTASMAL_DEATHRAY: ProjectileId = ProjectileId(462);
pub const PROJ_PHANTASMAL_SPHERE: ProjectileId = ProjectileId(463);
pub const PROJ_PHANTASMAL_EYE: ProjectileId = ProjectileId(467);
pub const PROJ_HARPY_FEATHER: ProjectileId = ProjectileId(38);
pub const PROJ_QUEEN_SLIME_REGAL_GEL: ProjectileId = ProjectileId(873);
pub const PROJ_EMPRESS_EVERLASTING_RAINBOW: ProjectileId = ProjectileId(872);
pub const PROJ_EMPRESS_PRISMATIC_BOLT: ProjectileId = ProjectileId(873);
pub const PROJ_EMPRESS_ETHEREAL_LANCE: ProjectileId = ProjectileId(919);
pub const PROJ_EMPRESS_SUN_DANCE: ProjectileId = ProjectileId(923);

/// Instant-kill contact/projectile damage dealt by Daytime Enraged Empress of Light.
pub const EMPRESS_DAYTIME_LETHAL_DAMAGE: i32 = 9999;

// --- Item Drops IDs ---
pub const ITEM_SOUL_OF_FRIGHT: ItemId = ItemId(547);
pub const ITEM_SOUL_OF_MIGHT: ItemId = ItemId(548);
pub const ITEM_SOUL_OF_SIGHT: ItemId = ItemId(549);
pub const ITEM_SOUL_OF_FLIGHT: ItemId = ItemId(575);
pub const ITEM_HALLOWED_BAR: ItemId = ItemId(1225);
pub const ITEM_GREATER_HEALING_POTION: ItemId = ItemId(499);
pub const ITEM_GREATER_MANA_POTION: ItemId = ItemId(500);
pub const ITEM_TEMPLE_KEY: ItemId = ItemId(1141);
pub const ITEM_BEETLE_HUSK: ItemId = ItemId(2218);
pub const ITEM_ANCIENT_MANIPULATOR: ItemId = ItemId(3549);
pub const ITEM_LUMINITE: ItemId = ItemId(3460);
pub const ITEM_PORTAL_GUN: ItemId = ItemId(3384);
pub const ITEM_GOLD_COIN: ItemId = ItemId(73);
pub const ITEM_SILVER_COIN: ItemId = ItemId(72);

// Queen Slime drops
pub const ITEM_QUEEN_SLIME_BAG: ItemId = ItemId(4957);
pub const ITEM_HOOK_OF_DISSONANCE: ItemId = ItemId(4980);
pub const ITEM_GELATINOUS_PILLION: ItemId = ItemId(4981);
pub const ITEM_CRYSTAL_ASSASSIN_HOOD: ItemId = ItemId(4982);
pub const ITEM_CRYSTAL_ASSASSIN_SHIRT: ItemId = ItemId(4983);
pub const ITEM_CRYSTAL_ASSASSIN_PANTS: ItemId = ItemId(4984);
pub const ITEM_SPARKLE_SLIME_BALLOON: ItemId = ItemId(4986);

// Empress of Light drops
pub const ITEM_EMPRESS_BAG: ItemId = ItemId(4782);
pub const ITEM_EMPRESS_WINGS: ItemId = ItemId(4823);
pub const ITEM_KALEIDOSCOPE: ItemId = ItemId(4914);
pub const ITEM_STARLIGHT: ItemId = ItemId(4923);
pub const ITEM_NIGHTGLOW: ItemId = ItemId(4952);
pub const ITEM_EVENTIDE: ItemId = ItemId(4953);
pub const ITEM_SOARING_INSIGNIA: ItemId = ItemId(4989);
pub const ITEM_TERRAPRISMA: ItemId = ItemId(5005);

// Harpy drops
pub const ITEM_FEATHER: ItemId = ItemId(320);
pub const ITEM_GIANT_HARPY_FEATHER: ItemId = ItemId(1516);

// Mimic & Biome Mimic drops
pub const ITEM_DUAL_HOOK: ItemId = ItemId(437);
pub const ITEM_MAGIC_DAGGER: ItemId = ItemId(517);
pub const ITEM_STAR_CLOAK: ItemId = ItemId(533);
pub const ITEM_PHILOSOPHERS_STONE: ItemId = ItemId(535);
pub const ITEM_TITAN_GLOVE: ItemId = ItemId(536);
pub const ITEM_CROSS_NECKLACE: ItemId = ItemId(554);
pub const ITEM_LIFE_DRAIN: ItemId = ItemId(3006);
pub const ITEM_DART_PISTOL: ItemId = ItemId(3007);
pub const ITEM_DART_RIFLE: ItemId = ItemId(3008);
pub const ITEM_CHAIN_GUILLOTINES: ItemId = ItemId(3012);
pub const ITEM_FETID_BAGHNAKHS: ItemId = ItemId(3013);
pub const ITEM_FLESH_KNUCKLES: ItemId = ItemId(3015);
pub const ITEM_PUTRID_SCENT: ItemId = ItemId(3016);
pub const ITEM_ILLUMINANT_HOOK: ItemId = ItemId(3020);
pub const ITEM_TENDON_HOOK: ItemId = ItemId(3021);
pub const ITEM_WORM_HOOK: ItemId = ItemId(3023);
pub const ITEM_DAEDALUS_STORMBOW: ItemId = ItemId(3029);
pub const ITEM_FLYING_KNIFE: ItemId = ItemId(3030);
pub const ITEM_CLINGER_STAFF: ItemId = ItemId(3051);
pub const ITEM_CRYSTAL_VILE_SHARD: ItemId = ItemId(3052);

// --- Phase Check Helpers ---

/// The Twins enter Phase 2 at or below 40% HP.
pub fn is_twins_phase2(hp: i32, max_hp: i32) -> bool {
    (hp as f32 / max_hp.max(1) as f32) <= 0.40
}

/// Plantera enters Phase 2 at or below 50% HP.
pub fn is_plantera_phase2(hp: i32, max_hp: i32) -> bool {
    (hp as f32 / max_hp.max(1) as f32) <= 0.50
}

/// Plantera enrages when lured outside the Underground Jungle.
pub fn plantera_enraged(in_underground_jungle: bool) -> bool {
    !in_underground_jungle
}

/// Duke Fishron enters Phase 2 at or below 70% HP.
pub fn is_fishron_phase2(hp: i32, max_hp: i32) -> bool {
    (hp as f32 / max_hp.max(1) as f32) <= 0.70
}

/// Duke Fishron enters Phase 3 at or below 15% HP (Expert & Master exclusive).
pub fn is_fishron_phase3(hp: i32, max_hp: i32, game_mode: u8) -> bool {
    game_mode >= 1 && (hp as f32 / max_hp.max(1) as f32) <= 0.15
}

/// Authentic 3-phase combat stage of Duke Fishron (`370`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DukeFishronPhase {
    /// Phase 1 (`> 50%` HP): 5 dashes -> Detonating Bubbles -> Sharknado.
    Phase1,
    /// Phase 2 (`<= 50%` HP): 3 faster dashes -> spinning bubble ring -> homing Cthulhunado.
    Phase2,
    /// Phase 3 (Expert/Master `<= 15%` HP): dark fog + semi-invisible teleport 1-2-3 dash cycle.
    Phase3,
}

/// Resolves Duke Fishron's active combat phase from HP and game mode.
pub fn fishron_combat_phase(hp: i32, max_hp: i32, game_mode: u8) -> DukeFishronPhase {
    if is_fishron_phase3(hp, max_hp, game_mode) {
        DukeFishronPhase::Phase3
    } else if (hp as f32 / max_hp.max(1) as f32) <= 0.50 {
        DukeFishronPhase::Phase2
    } else {
        DukeFishronPhase::Phase1
    }
}

/// Attack cycle states for Empress of Light (`636`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EmpressAttackKind {
    PrismaticBolts,
    Dash,
    SunDance,
    EverlastingRainbow,
    EtherealLance,
}

impl EmpressAttackKind {
    pub const fn from_index(idx: u8) -> Self {
        match idx % 5 {
            0 => Self::PrismaticBolts,
            1 => Self::Dash,
            2 => Self::SunDance,
            3 => Self::EverlastingRainbow,
            _ => Self::EtherealLance,
        }
    }
}

/// Duke Fishron enrages when outside the Ocean biome.
pub fn fishron_enraged(in_ocean: bool) -> bool {
    !in_ocean
}

/// Moon Lord Core becomes vulnerable only after all 3 Eyes (Head + 2 Hands) are defeated.
pub fn is_moon_lord_core_vulnerable(eyes_alive_count: usize) -> bool {
    eyes_alive_count == 0
}

/// Queen Slime sprouts wings and enters Phase 2 at or below 50% HP.
#[inline]
pub fn is_queen_slime_phase2(hp: i32, max_hp: i32) -> bool {
    hp * 2 <= max_hp
}

/// Returns `true` while a Mimic or Biome Mimic is still disguised as a dormant chest.
#[inline]
pub fn is_mimic_dormant(npc: &Npc) -> bool {
    matches!(npc.npc_type.0, 85 | 473..=475) && npc.ai_state[0] == 0.0
}

impl Npc {
    // ==========================================
    // 1. THE TWINS: RETINAZER & SPAZMATISM
    // ==========================================

    /// Spawns Retinazer (`125`) with mode difficulty scaling.
    pub fn new_retinazer_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (38250, 112), // Master
            1 => (30000, 75),  // Expert
            _ => (20000, 50),  // Classic
        };
        let mut npc = Self::new(id, NPC_RETINAZER, pos, Vec2::new(100.0, 110.0));
        npc.name = "Retinazer".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 10;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.95, 0.35, 0.35, 1.0];
        npc
    }

    /// Spawns Spazmatism (`126`) with mode difficulty scaling.
    pub fn new_spazmatism_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (43987, 112), // Master
            1 => (34500, 75),  // Expert
            _ => (23000, 50),  // Classic
        };
        let mut npc = Self::new(id, NPC_SPAZMATISM, pos, Vec2::new(100.0, 110.0));
        npc.name = "Spazmatism".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 10;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.45, 0.90, 0.45, 1.0];
        npc
    }

    /// Updates The Twins AI behavior.
    pub fn update_twins_ai(
        &mut self,
        player_pos: WorldPos,
        _other_eye_pos: Option<WorldPos>,
        _world: &WorldMap,
    ) -> bool {
        if self.npc_type != NPC_RETINAZER && self.npc_type != NPC_SPAZMATISM {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        let phase2 = is_twins_phase2(self.hp, self.max_hp);
        self.ai_state[0] += 1.0; // Attack timer

        if self.npc_type == NPC_RETINAZER {
            // Retinazer: Laser eye
            if phase2 {
                self.defense = 20;
                // Phase 2: hovers in direct alignment and fires rapid death lasers
                let hover_target = Vec2::new(
                    p_center.x
                        + if my_center.x < p_center.x {
                            -300.0
                        } else {
                            300.0
                        },
                    p_center.y,
                );
                self.body.velocity += (hover_target - my_center).clamp_length_max(0.40);
                self.body.velocity = self.body.velocity.clamp_length_max(7.5);

                // Rapid laser cadence: every 18 ticks (burst every 8 ticks in Expert)
                let cadence = if self.game_mode >= 1 { 12.0 } else { 18.0 };
                if self.ai_state[0] >= cadence && dist < 800.0 {
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    self.pending_spawns.push((
                        NpcId(PROJ_DEATH_LASER.0),
                        WorldPos(my_center + dir * 25.0),
                        dir * 11.0,
                    ));
                }
            } else {
                self.defense = 10;
                // Phase 1: diagonal hover and lasers
                let hover_target = Vec2::new(p_center.x - 250.0, p_center.y - 200.0);
                self.body.velocity += (hover_target - my_center).clamp_length_max(0.28);
                self.body.velocity = self.body.velocity.clamp_length_max(6.0);

                if self.ai_state[0] >= 40.0 && dist < 700.0 {
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    self.pending_spawns.push((
                        NpcId(PROJ_DEATH_LASER.0),
                        WorldPos(my_center + dir * 20.0),
                        dir * 9.0,
                    ));
                }
            }
        } else {
            // Spazmatism: Cursed flame eye
            if phase2 {
                self.defense = 28;
                // Phase 2: cycles between Flamethrower (ticks 0..200) and Enraged Dashes (ticks 200..320)
                if self.ai_state[0] < 200.0 {
                    // Flamethrower: spews Cursed Flame jet while slowly following player
                    self.body.velocity += to_player.clamp_length_max(0.30);
                    self.body.velocity = self.body.velocity.clamp_length_max(4.5);
                    if (self.ai_state[0] as i32) % 6 == 0 && dist < 450.0 {
                        let dir = to_player.normalize();
                        self.pending_spawns.push((
                            NpcId(PROJ_EYE_FIRE.0),
                            WorldPos(my_center + dir * 25.0),
                            dir * 7.5,
                        ));
                    }
                } else if self.ai_state[0] < 320.0 {
                    // Enraged Dashes: high-speed charge (18.0 px/tick)
                    if (self.ai_state[0] as i32) % 25 == 0 && dist > 1.0 {
                        self.body.velocity = to_player.normalize() * 18.0;
                    }
                } else {
                    self.ai_state[0] = 0.0;
                }
            } else {
                self.defense = 10;
                // Phase 1: hovers and shoots cursed flames, alternates with charge
                let hover_target = Vec2::new(p_center.x + 250.0, p_center.y - 180.0);
                self.body.velocity += (hover_target - my_center).clamp_length_max(0.30);
                self.body.velocity = self.body.velocity.clamp_length_max(6.2);

                if self.ai_state[0] >= 50.0 && dist < 650.0 {
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    self.pending_spawns.push((
                        NpcId(PROJ_CURSED_FLAME.0),
                        WorldPos(my_center + dir * 20.0),
                        dir * 8.0,
                    ));
                }
            }
        }

        if self.body.velocity.length_squared() > 0.1 {
            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
        }
        true
    }

    // ==========================================
    // 2. THE DESTROYER & PROBES
    // ==========================================

    /// Spawns The Destroyer Head (`134`) with shared multi-segment HP scaling.
    pub fn new_destroyer_head_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (153000, 210), // Master
            1 => (120000, 140), // Expert
            _ => (80000, 70),   // Classic
        };
        let mut npc = Self::new(id, NPC_THE_DESTROYER, pos, Vec2::new(38.0, 38.0));
        npc.name = "The Destroyer".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 0; // Head has 0 defense
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.85, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns a Destroyer Body segment (`135`) armed with red laser turret.
    pub fn new_destroyer_body_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (153000, 128),
            1 => (120000, 85),
            _ => (80000, 55),
        };
        let mut npc = Self::new(id, NPC_THE_DESTROYER_BODY, pos, Vec2::new(34.0, 34.0));
        npc.name = "The Destroyer Body".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 30;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.75, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns a Destroyer Tail segment (`136`).
    pub fn new_destroyer_tail_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (153000, 90),
            1 => (120000, 60),
            _ => (80000, 40),
        };
        let mut npc = Self::new(id, NPC_THE_DESTROYER_TAIL, pos, Vec2::new(32.0, 32.0));
        npc.name = "The Destroyer Tail".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 35;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.65, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns a Probe minion (`139`) released when Destroyer segments take damage.
    pub fn new_probe_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (382, 112),
            1 => (300, 75),
            _ => (200, 50),
        };
        let mut npc = Self::new(id, NPC_PROBE, pos, Vec2::splat(28.0));
        npc.name = "Probe".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 20;
        npc.damage = dmg;
        npc.knockback_resist = 0.20;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.90, 0.30, 0.30, 1.0];
        npc
    }

    /// Updates The Destroyer AI behavior.
    pub fn update_destroyer_ai(
        &mut self,
        player_pos: WorldPos,
        leader_pos: Option<WorldPos>,
        _world: &WorldMap,
    ) -> bool {
        if !matches!(self.npc_type.0, 134..=136 | 139) {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_THE_DESTROYER {
            // Head AI: Aggressively burrows and curves through terrain
            if dist > 1.0 {
                let dir = to_player.normalize();
                self.body.velocity += dir * 0.35;
                self.body.velocity = self.body.velocity.clamp_length_max(9.0);
            }
            if self.body.velocity.length_squared() > 0.1 {
                self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
            }
        } else if self.npc_type == NPC_PROBE {
            // Probe AI: Free flight aiming lasers at player
            if dist > 1.0 {
                let dir = to_player.normalize();
                self.body.velocity += dir * 0.20;
                self.body.velocity = self.body.velocity.clamp_length_max(5.0);
            }
            self.ai_state[0] += 1.0;
            if self.ai_state[0] >= 90.0 && dist < 600.0 {
                self.ai_state[0] = 0.0;
                let dir = to_player.normalize();
                self.pending_spawns.push((
                    NpcId(PROJ_DEATH_LASER.0),
                    WorldPos(my_center + dir * 15.0),
                    dir * 8.0,
                ));
            }
        } else {
            // Body / Tail: follows predecessor segment
            if let Some(lead) = leader_pos {
                let delta = lead.0 - my_center;
                let seg_dist = delta.length();
                if seg_dist > 28.0 {
                    self.body.position.0 = lead.0 - delta.normalize() * 28.0 - self.body.size * 0.5;
                }
            }
            // Body emits lasers periodically
            if self.npc_type == NPC_THE_DESTROYER_BODY {
                self.ai_state[0] += 1.0;
                if self.ai_state[0] >= 120.0 && dist < 650.0 {
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    self.pending_spawns.push((
                        NpcId(PROJ_DEATH_LASER.0),
                        WorldPos(my_center + dir * 15.0),
                        dir * 8.5,
                    ));
                }
            }
        }

        true
    }

    // ==========================================
    // 3. SKELETRON PRIME & LIMBS
    // ==========================================

    /// Spawns Skeletron Prime Head (`127`) with difficulty scaling.
    pub fn new_skeletron_prime_head_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (53550, 128), // Master
            1 => (42000, 85),  // Expert
            _ => (28000, 47),  // Classic
        };
        let mut npc = Self::new(id, NPC_SKELETRON_PRIME, pos, Vec2::new(80.0, 102.0));
        npc.name = "Skeletron Prime".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 24;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.90, 0.90, 0.90, 1.0];
        npc
    }

    /// Spawns a Skeletron Prime Limb (`128..=131`).
    pub fn new_prime_limb_for_mode(
        id: EntityId,
        limb_type: NpcId,
        head_id: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (name, hp, dmg, def) = match limb_type.0 {
            128 => (
                "Prime Cannon",
                if game_mode == 2 {
                    13387
                } else if game_mode == 1 {
                    10500
                } else {
                    7000
                },
                40,
                25,
            ),
            129 => (
                "Prime Saw",
                if game_mode == 2 {
                    17212
                } else if game_mode == 1 {
                    13500
                } else {
                    9000
                },
                56,
                40,
            ),
            130 => (
                "Prime Vice",
                if game_mode == 2 {
                    17212
                } else if game_mode == 1 {
                    13500
                } else {
                    9000
                },
                52,
                34,
            ),
            _ => (
                "Prime Laser",
                if game_mode == 2 {
                    11475
                } else if game_mode == 1 {
                    9000
                } else {
                    6000
                },
                30,
                20,
            ),
        };
        let mut npc = Self::new(id, limb_type, pos, Vec2::new(40.0, 40.0));
        npc.name = name.to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.predecessor = Some(head_id);
        npc.tint = [0.85, 0.85, 0.85, 1.0];
        npc
    }

    /// Updates Skeletron Prime AI behavior.
    pub fn update_skeletron_prime_ai(
        &mut self,
        player_pos: WorldPos,
        is_daytime: bool,
        head_pos: Option<WorldPos>,
        _world: &WorldMap,
    ) -> bool {
        if !matches!(self.npc_type.0, 127..=131) {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_SKELETRON_PRIME {
            // Daytime enrage: Dungeon Guardian lethality
            if is_daytime {
                self.defense = 9999;
                self.damage = 1000;
                if dist > 1.0 {
                    self.body.velocity = to_player.normalize() * 16.0;
                }
                return true;
            }

            self.ai_state[0] += 1.0; // Spin cycle timer
            let is_spinning = (self.ai_state[0] % 600.0) >= 420.0;

            if is_spinning {
                // Spinning phase: defense doubles (24 -> 48), charges player
                self.defense = 48;
                self.damage = if self.game_mode == 2 {
                    256
                } else if self.game_mode == 1 {
                    170
                } else {
                    94
                };
                if dist > 1.0 {
                    self.body.velocity += to_player.normalize() * 0.40;
                    self.body.velocity = self.body.velocity.clamp_length_max(8.0);
                }
                self.rotation += 0.25;
            } else {
                // Normal hovering phase
                self.defense = 24;
                self.damage = if self.game_mode == 2 {
                    128
                } else if self.game_mode == 1 {
                    85
                } else {
                    47
                };
                let hover_target = Vec2::new(p_center.x, p_center.y - 180.0);
                self.body.velocity += (hover_target - my_center).clamp_length_max(0.30);
                self.body.velocity = self.body.velocity.clamp_length_max(6.0);
                self.rotation = 0.0;
            }
        } else if let Some(head) = head_pos {
            // Limb logic: anchor to Head position
            let anchor_offset = match self.npc_type.0 {
                128 => Vec2::new(-90.0, 60.0),   // Cannon (left bottom)
                129 => Vec2::new(90.0, 60.0),    // Saw (right bottom)
                130 => Vec2::new(-110.0, -10.0), // Vice (left top)
                _ => Vec2::new(110.0, -10.0),    // Laser (right top)
            };
            let anchor = head.0 + anchor_offset;
            self.body.position.0 = anchor - self.body.size * 0.5;

            self.ai_state[0] += 1.0;
            match self.npc_type.0 {
                128 => {
                    // Cannon: fires bombs in arc every 90 ticks
                    if self.ai_state[0] >= 90.0 && dist < 700.0 {
                        self.ai_state[0] = 0.0;
                        let vel = Vec2::new(to_player.x * 0.015, -6.5);
                        self.pending_spawns.push((
                            NpcId(PROJ_PRIME_CANNONBALL.0),
                            WorldPos(my_center),
                            vel,
                        ));
                    }
                }
                131 if self.ai_state[0] >= 60.0 && dist < 650.0 => {
                    // Laser: fires death lasers every 60 ticks
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    self.pending_spawns.push((
                        NpcId(PROJ_DEATH_LASER.0),
                        WorldPos(my_center + dir * 15.0),
                        dir * 9.0,
                    ));
                }
                _ => {}
            }
        }

        true
    }

    // ==========================================
    // 4. PLANTERA & TENTACLES
    // ==========================================

    /// Spawns Plantera (`262`) with mode difficulty scaling.
    pub fn new_plantera_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (53550, 128), // Master
            1 => (42000, 85),  // Expert
            _ => (30000, 50),  // Classic
        };
        let mut npc = Self::new(id, NPC_PLANTERA, pos, Vec2::new(90.0, 90.0));
        npc.name = "Plantera".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 36; // Phase 1: 36 defense
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.85, 0.40, 0.70, 1.0];
        npc
    }

    /// Spawns a Plantera Tentacle (`264`).
    pub fn new_plantera_tentacle_for_mode(
        id: EntityId,
        plantera_id: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (1785, 100),
            1 => (1400, 70),
            _ => (1000, 45),
        };
        let mut npc = Self::new(id, NPC_PLANTERAS_TENTACLE, pos, Vec2::new(30.0, 30.0));
        npc.name = "Plantera's Tentacle".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 10;
        npc.damage = dmg;
        npc.knockback_resist = 0.30;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.predecessor = Some(plantera_id);
        npc.tint = [0.70, 0.35, 0.55, 1.0];
        npc
    }

    /// Updates Plantera AI behavior.
    pub fn update_plantera_ai(
        &mut self,
        player_pos: WorldPos,
        in_underground_jungle: bool,
        _world: &WorldMap,
    ) -> bool {
        if self.npc_type != NPC_PLANTERA && self.npc_type != NPC_PLANTERAS_TENTACLE {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_PLANTERA {
            let phase2 = is_plantera_phase2(self.hp, self.max_hp);
            let enraged = plantera_enraged(in_underground_jungle);

            if enraged {
                // Enraged: extreme speed and quadrupled defense!
                self.defense = 144;
                self.damage = 180;
                if dist > 1.0 {
                    self.body.velocity += to_player.normalize() * 0.80;
                    self.body.velocity = self.body.velocity.clamp_length_max(14.0);
                }
                return true;
            }

            self.ai_state[0] += 1.0;

            if phase2 {
                // Phase 2: aggressive speed, lower defense (14)
                self.defense = 14;
                self.damage = if self.game_mode == 2 {
                    172
                } else if self.game_mode == 1 {
                    115
                } else {
                    70
                };
                if dist > 1.0 {
                    self.body.velocity += to_player.normalize() * 0.35;
                    self.body.velocity = self.body.velocity.clamp_length_max(6.8);
                }
                // Spits homing spores every 70 ticks
                if self.ai_state[0] >= 70.0 && dist < 600.0 {
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    self.pending_spawns.push((
                        NPC_PLANTERA_SPORE,
                        WorldPos(my_center + dir * 30.0),
                        dir * 3.5,
                    ));
                }
            } else {
                // Phase 1: 36 defense, crawls slowly, shoots seeds and bouncing thorn balls
                self.defense = 36;
                if dist > 1.0 {
                    self.body.velocity += to_player.normalize() * 0.15;
                    self.body.velocity = self.body.velocity.clamp_length_max(3.2);
                }
                // Fire seed every 45 ticks
                if self.ai_state[0] >= 45.0 && dist < 650.0 {
                    self.ai_state[0] = 0.0;
                    let dir = to_player.normalize();
                    let proj = if (self.hp as f32 / self.max_hp as f32) < 0.80 {
                        PROJ_PLANTERA_THORN_BALL
                    } else {
                        PROJ_PLANTERA_SEED
                    };
                    self.pending_spawns.push((
                        NpcId(proj.0),
                        WorldPos(my_center + dir * 25.0),
                        dir * 7.5,
                    ));
                }
            }
        } else {
            // Tentacle: lunges at player near Plantera
            if dist > 1.0 {
                self.body.velocity += to_player.normalize() * 0.25;
                self.body.velocity = self.body.velocity.clamp_length_max(5.5);
            }
        }

        true
    }

    // ==========================================
    // 5. GOLEM & FISTS
    // ==========================================

    /// Spawns Golem Body (`245`) with difficulty scaling.
    pub fn new_golem_body_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (17212, 162), // Master
            1 => (13500, 108), // Expert
            _ => (9000, 72),   // Classic
        };
        let mut npc = Self::new(id, NPC_GOLEM, pos, Vec2::new(80.0, 100.0));
        npc.name = "Golem".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 32;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.35;
        npc.no_tile_collide = false; // Walks/jumps on ground
        npc.game_mode = game_mode;
        npc.tint = [0.85, 0.65, 0.30, 1.0];
        npc
    }

    /// Spawns Golem Head (`246`).
    pub fn new_golem_head_for_mode(
        id: EntityId,
        body_id: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (30600, 100),
            1 => (24000, 68),
            _ => (16000, 45),
        };
        let mut npc = Self::new(id, NPC_GOLEM_HEAD, pos, Vec2::new(60.0, 50.0));
        npc.name = "Golem Head".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 24;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.predecessor = Some(body_id);
        npc.tint = [0.80, 0.60, 0.25, 1.0];
        npc
    }

    /// Spawns Golem Fist (`247`/`248`).
    pub fn new_golem_fist_for_mode(
        id: EntityId,
        is_left: bool,
        body_id: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (13387, 135),
            1 => (10500, 90),
            _ => (7000, 60),
        };
        let kind = if is_left {
            NPC_GOLEM_FIST_LEFT
        } else {
            NPC_GOLEM_FIST_RIGHT
        };
        let mut npc = Self::new(id, kind, pos, Vec2::new(36.0, 36.0));
        npc.name = if is_left {
            "Golem Fist (Left)".to_string()
        } else {
            "Golem Fist (Right)".to_string()
        };
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 28;
        npc.damage = dmg;
        npc.knockback_resist = 0.40;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.predecessor = Some(body_id);
        npc.tint = [0.75, 0.55, 0.25, 1.0];
        npc
    }

    /// Updates Golem AI behavior.
    pub fn update_golem_ai(
        &mut self,
        player_pos: WorldPos,
        body_pos: Option<WorldPos>,
        _world: &WorldMap,
    ) -> bool {
        if !matches!(self.npc_type.0, 245..=249) {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_GOLEM {
            // Body: jumps toward player
            let dir = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
            self.direction = if dir > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };

            self.ai_state[0] += 1.0;
            if self.body.on_ground && self.ai_state[0] >= 60.0 {
                self.ai_state[0] = 0.0;
                self.body.velocity.y = -8.5; // High stomp jump
                self.body.velocity.x = dir * 3.5;
            }
        } else if self.npc_type == NPC_GOLEM_HEAD {
            // Head: sits on body, fires fireballs and eye lasers
            if let Some(body) = body_pos {
                self.body.position.0 = Vec2::new(body.x() + 10.0, body.y() - 40.0);
            }
            self.ai_state[0] += 1.0;
            if self.ai_state[0] >= 75.0 && dist < 650.0 {
                self.ai_state[0] = 0.0;
                let dir = to_player.normalize();
                let proj = if (self.hp as f32 / self.max_hp as f32) < 0.50 {
                    PROJ_GOLEM_EYE_BEAM
                } else {
                    PROJ_GOLEM_FIREBALL
                };
                self.pending_spawns.push((
                    NpcId(proj.0),
                    WorldPos(my_center + dir * 18.0),
                    dir * 8.0,
                ));
            }
        } else if matches!(self.npc_type.0, 247 | 248) {
            // Fists: extend toward player and retract
            self.ai_state[0] += 1.0;
            if self.ai_state[0] >= 90.0 && dist < 400.0 {
                self.ai_state[0] = 0.0;
                self.body.velocity = to_player.normalize() * 10.0;
            }
        }

        true
    }

    // ==========================================
    // 6. DUKE FISHRON
    // ==========================================

    /// Spawns Duke Fishron (`370`) with mode scaling.
    pub fn new_duke_fishron_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (76500, 225), // Master
            1 => (60000, 150), // Expert
            _ => (50000, 100), // Classic
        };
        let mut npc = Self::new(id, NPC_DUKE_FISHRON, pos, Vec2::new(90.0, 60.0));
        npc.name = "Duke Fishron".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 50;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.35, 0.70, 0.85, 1.0];
        npc
    }

    /// Updates Duke Fishron (`370`) full authentic 3-phase AI:
    /// - **Enraged** (outside Ocean): extreme dash speed, elevated damage/defense, Cthulhunado bursts.
    /// - **Phase 1 (`> 50%` HP)**: 5 dashes -> Detonating Bubbles (`371`) -> Sharknado (`372`/`384`) spawning Sharkrons.
    /// - **Phase 2 (`<= 50%` HP)**: 3 faster dashes -> spinning bubble ring (`371`) -> homing **Cthulhunado** (`386`).
    /// - **Phase 3 (Expert/Master `<= 15%` HP)**: enables dark fog (`enraged_fog`), semi-invisible teleport
    ///   behind player -> 1 dash, teleport -> 2 dashes, teleport -> 3 dashes repeating.
    pub fn update_duke_fishron_ai(
        &mut self,
        player_pos: WorldPos,
        in_ocean: bool,
        _world: &WorldMap,
    ) -> bool {
        if self.npc_type != NPC_DUKE_FISHRON {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        let enraged = fishron_enraged(in_ocean);
        if enraged {
            self.defense = 100;
            self.damage = 250;
            self.enraged_fog = false;
            self.ai_state[0] += 1.0;
            if dist > 1.0 {
                self.body.velocity = to_player.normalize() * 19.0;
            }
            if (self.ai_state[0] as u32).is_multiple_of(90) {
                let dir = to_player.normalize_or_zero();
                self.pending_spawns.push((
                    NpcId(PROJ_CTHULHUNADO.0),
                    WorldPos(my_center + dir * 24.0),
                    dir * 9.0,
                ));
            }
            if self.body.velocity.length_squared() > 0.1 {
                self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
            }
            return true;
        }

        let phase = fishron_combat_phase(self.hp, self.max_hp, self.game_mode);
        let phase_num = match phase {
            DukeFishronPhase::Phase1 => 1.0,
            DukeFishronPhase::Phase2 => 2.0,
            DukeFishronPhase::Phase3 => 3.0,
        };
        if (self.ai_state[3] - phase_num).abs() > f32::EPSILON {
            self.ai_state[3] = phase_num;
            self.ai_state[0] = 0.0;
            self.ai_state[1] = if phase == DukeFishronPhase::Phase3 {
                1.0
            } else {
                0.0
            };
            self.ai_state[2] = 0.0;
        }

        self.ai_state[0] += 1.0;
        let tick = self.ai_state[0] as u32;

        match phase {
            DukeFishronPhase::Phase1 => {
                self.defense = 50;
                self.enraged_fog = false;
                self.tint = [0.35, 0.70, 0.85, 1.0];
                let sub = self.ai_state[1] as u8;
                match sub {
                    // Sub-state 0: 5 dashes toward the player
                    0 => {
                        if tick.is_multiple_of(35) {
                            if dist > 1.0 {
                                self.body.velocity = to_player.normalize() * 12.0;
                            }
                            self.ai_state[2] += 1.0;
                            if self.ai_state[2] >= 5.0 {
                                self.ai_state[0] = 0.0;
                                self.ai_state[1] = 1.0;
                                self.ai_state[2] = 0.0;
                            }
                        }
                    }
                    // Sub-state 1: Detonating Bubbles (371) burst
                    1 => {
                        let hover = (to_player + Vec2::new(0.0, -140.0)).normalize_or_zero() * 5.0;
                        self.body.velocity = self.body.velocity.lerp(hover, 0.12);
                        if tick == 20 {
                            let base_dir = to_player.normalize_or_zero();
                            let base_angle = base_dir.y.atan2(base_dir.x);
                            for i in 0..6 {
                                let a = base_angle + (i as f32 - 2.5) * 0.22;
                                let dir = Vec2::new(a.cos(), a.sin());
                                self.pending_spawns.push((
                                    NPC_DETONATING_BUBBLE,
                                    WorldPos(my_center + dir * 24.0),
                                    dir * 5.2,
                                ));
                            }
                        }
                        if tick >= 55 {
                            self.ai_state[0] = 0.0;
                            self.ai_state[1] = 2.0;
                        }
                    }
                    // Sub-state 2: Sharknado (372/384) spawning Sharkrons
                    _ => {
                        let hover = (to_player + Vec2::new(0.0, -150.0)).normalize_or_zero() * 5.5;
                        self.body.velocity = self.body.velocity.lerp(hover, 0.12);
                        if tick == 25 {
                            self.pending_spawns.push((
                                NpcId(PROJ_SHARKNADO_VORTEX.0),
                                WorldPos(p_center),
                                Vec2::ZERO,
                            ));
                            self.pending_spawns.push((
                                NPC_SHARKRON,
                                WorldPos(p_center + Vec2::new(-32.0, -40.0)),
                                Vec2::new(-5.0, -2.0),
                            ));
                            self.pending_spawns.push((
                                NPC_SHARKRON,
                                WorldPos(p_center + Vec2::new(32.0, -40.0)),
                                Vec2::new(5.0, -2.0),
                            ));
                        }
                        if tick >= 60 {
                            self.ai_state[0] = 0.0;
                            self.ai_state[1] = 0.0;
                        }
                    }
                }
            }
            DukeFishronPhase::Phase2 => {
                self.defense = 40;
                self.enraged_fog = false;
                self.tint = [0.22, 0.50, 0.68, 1.0];
                let sub = self.ai_state[1] as u8;
                match sub {
                    // Sub-state 0: 3 faster dashes
                    0 => {
                        if tick.is_multiple_of(28) {
                            if dist > 1.0 {
                                self.body.velocity = to_player.normalize() * 16.5;
                            }
                            self.ai_state[2] += 1.0;
                            if self.ai_state[2] >= 3.0 {
                                self.ai_state[0] = 0.0;
                                self.ai_state[1] = 1.0;
                                self.ai_state[2] = 0.0;
                            }
                        }
                    }
                    // Sub-state 1: Spinning bubble ring
                    1 => {
                        let angle = self.ai_state[0] * 0.28;
                        self.body.velocity = Vec2::new(angle.cos() * 10.0, angle.sin() * 10.0);
                        if tick.is_multiple_of(5) && tick <= 50 {
                            let dir = Vec2::new(angle.cos(), angle.sin());
                            self.pending_spawns.push((
                                NPC_DETONATING_BUBBLE,
                                WorldPos(my_center + dir * 28.0),
                                dir * 6.0,
                            ));
                        }
                        if tick >= 55 {
                            self.ai_state[0] = 0.0;
                            self.ai_state[1] = 2.0;
                        }
                    }
                    // Sub-state 2: Homing Cthulhunado (386)
                    _ => {
                        if tick == 20 {
                            let dir = to_player.normalize_or_zero();
                            self.pending_spawns.push((
                                NpcId(PROJ_CTHULHUNADO.0),
                                WorldPos(my_center + dir * 26.0),
                                dir * 8.5,
                            ));
                        }
                        if tick >= 50 {
                            self.ai_state[0] = 0.0;
                            self.ai_state[1] = 0.0;
                        }
                    }
                }
            }
            DukeFishronPhase::Phase3 => {
                // Phase 3 (Expert/Master <= 15% HP): dark fog, semi-invisible teleport behind player
                // executing 1 dash -> teleport -> 2 dashes -> teleport -> 3 dashes repeating!
                self.defense = 0;
                self.enraged_fog = true;
                self.tint = [0.10, 0.12, 0.20, 0.32];
                let target_dashes = (self.ai_state[1] as u32).clamp(1, 3);

                if tick == 1 && self.ai_state[2] == 0.0 {
                    // Teleport behind the player on opposite side from current position
                    let side = if my_center.x >= p_center.x { -1.0 } else { 1.0 };
                    let behind = Vec2::new(p_center.x + side * 240.0, p_center.y - 60.0);
                    self.body.position = WorldPos(behind - self.body.size * 0.5);
                    self.body.velocity = Vec2::ZERO;
                }

                if tick.is_multiple_of(24) {
                    let refreshed = p_center - self.body.center();
                    if refreshed.length() > 1.0 {
                        self.body.velocity = refreshed.normalize() * 22.5;
                    }
                    self.ai_state[2] += 1.0;
                    if self.ai_state[2] as u32 >= target_dashes {
                        // Cycle 1 -> 2 -> 3 -> 1 dashes after next teleport
                        let next_group = if target_dashes >= 3 {
                            1.0
                        } else {
                            (target_dashes + 1) as f32
                        };
                        self.ai_state[1] = next_group;
                        self.ai_state[2] = 0.0;
                        self.ai_state[0] = 0.0;
                    }
                }
            }
        }

        if self.body.velocity.length_squared() > 0.1 {
            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
        }
        true
    }

    // ==========================================
    // 7. LUNATIC CULTIST
    // ==========================================

    /// Spawns Lunatic Cultist (`439`) with mode scaling.
    pub fn new_lunatic_cultist_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (51000, 112), // Master
            1 => (40000, 75),  // Expert
            _ => (32000, 50),  // Classic
        };
        let mut npc = Self::new(id, NPC_LUNATIC_CULTIST, pos, Vec2::new(30.0, 52.0));
        npc.name = "Lunatic Cultist".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 42;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.35, 0.40, 0.85, 1.0];
        npc
    }

    /// Updates Lunatic Cultist AI behavior.
    pub fn update_lunatic_cultist_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if self.npc_type != NPC_LUNATIC_CULTIST && self.npc_type != NPC_CULTIST_CLONE {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        self.ai_state[0] += 1.0; // Spell cycle timer

        // Teleports to a new vantage point every 180 ticks
        if self.ai_state[0] >= 180.0 {
            self.ai_state[0] = 0.0;
            let offset_x = if self.ai_state[1] % 2.0 == 0.0 {
                200.0
            } else {
                -200.0
            };
            self.ai_state[1] += 1.0;
            self.body.position = WorldPos::new(p_center.x + offset_x, p_center.y - 140.0);
            self.body.velocity = Vec2::ZERO;
        }

        // Casts varied elemental attacks based on cycle
        let spell_step = (self.ai_state[0] as i32) % 60;
        if spell_step == 30 && dist < 700.0 {
            let dir = to_player.normalize();
            let spell = match (self.ai_state[1] as usize) % 3 {
                0 => PROJ_CULTIST_FIREBALL,
                1 => PROJ_CULTIST_ICE_MIST,
                _ => PROJ_CULTIST_LIGHTNING,
            };
            self.pending_spawns
                .push((NpcId(spell.0), WorldPos(my_center + dir * 18.0), dir * 8.0));
        }

        true
    }

    // ==========================================
    // 8. MOON LORD
    // ==========================================

    /// Spawns Moon Lord Core (`398`) with difficulty scaling.
    pub fn new_moon_lord_core_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (95625, 150), // Master
            1 => (75000, 100), // Expert
            _ => (50000, 70),  // Classic
        };
        let mut npc = Self::new(id, NPC_MOON_LORD_CORE, pos, Vec2::new(110.0, 110.0));
        npc.name = "Moon Lord Core".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 70;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.dont_take_damage = true; // Core is immune until all 3 eyes defeat!
        npc.game_mode = game_mode;
        npc.tint = [0.45, 0.85, 0.85, 1.0];
        npc
    }

    /// Spawns Moon Lord Eye (`396` Head / `397` Hand).
    pub fn new_moon_lord_eye_for_mode(
        id: EntityId,
        is_head: bool,
        core_id: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (name, kind, hp, def) = if is_head {
            (
                "Moon Lord (Head Eye)",
                NPC_MOON_LORD_HEAD,
                if game_mode == 2 {
                    86062
                } else if game_mode == 1 {
                    67500
                } else {
                    45000
                },
                50,
            )
        } else {
            (
                "Moon Lord (Hand Eye)",
                NPC_MOON_LORD_HAND_LEFT,
                if game_mode == 2 {
                    47812
                } else if game_mode == 1 {
                    37500
                } else {
                    25000
                },
                40,
            )
        };
        let mut npc = Self::new(id, kind, pos, Vec2::new(60.0, 60.0));
        npc.name = name.to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = def;
        npc.damage = 80;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.predecessor = Some(core_id);
        npc.game_mode = game_mode;
        npc.tint = [0.40, 0.80, 0.80, 1.0];
        npc
    }

    /// Spawns a True Eye of Cthulhu (`400`) released when a Moon Lord eye is defeated.
    pub fn new_true_eye_of_cthulhu_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let mut npc = Self::new(id, NPC_TRUE_EYE_OF_CTHULHU, pos, Vec2::splat(40.0));
        npc.name = "True Eye of Cthulhu".to_string();
        npc.hp = 1000;
        npc.max_hp = 1000;
        npc.defense = 30;
        npc.damage = 60;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.dont_take_damage = true; // True Eyes are invulnerable floating entities
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.55, 0.90, 0.90, 1.0];
        npc
    }

    /// Updates Moon Lord AI behavior.
    pub fn update_moon_lord_ai(
        &mut self,
        player_pos: WorldPos,
        core_pos: Option<WorldPos>,
        eyes_active: usize,
        _world: &WorldMap,
    ) -> bool {
        if !matches!(self.npc_type.0, 396..=400) {
            return false;
        }

        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        if self.npc_type == NPC_MOON_LORD_CORE {
            // Core becomes vulnerable when all 3 eyes are defeated!
            self.dont_take_damage = !is_moon_lord_core_vulnerable(eyes_active);
            if !self.dont_take_damage {
                self.tint = [0.95, 0.35, 0.35, 1.0]; // Vulnerable exposed red core
            }
            // Gentle hovering tracking player
            let hover_target = Vec2::new(p_center.x, p_center.y - 120.0);
            self.body.velocity += (hover_target - my_center).clamp_length_max(0.20);
            self.body.velocity = self.body.velocity.clamp_length_max(4.0);
        } else if self.npc_type == NPC_MOON_LORD_HEAD {
            // Head Eye: fires Phantasmal Deathray
            if let Some(core) = core_pos {
                self.body.position.0 = Vec2::new(core.x() + 25.0, core.y() - 140.0);
            }
            self.ai_state[0] += 1.0;
            if self.ai_state[0] >= 180.0 && dist < 800.0 {
                self.ai_state[0] = 0.0;
                let dir = to_player.normalize();
                self.pending_spawns.push((
                    NpcId(PROJ_PHANTASMAL_DEATHRAY.0),
                    WorldPos(my_center + dir * 20.0),
                    dir * 12.0,
                ));
            }
        } else if self.npc_type == NPC_TRUE_EYE_OF_CTHULHU {
            // True Eye of Cthulhu: free floating orbital firing phantasmal spheres
            if dist > 1.0 {
                self.body.velocity += to_player.normalize() * 0.18;
                self.body.velocity = self.body.velocity.clamp_length_max(4.8);
            }
            self.ai_state[0] += 1.0;
            if self.ai_state[0] >= 90.0 && dist < 700.0 {
                self.ai_state[0] = 0.0;
                let dir = to_player.normalize();
                self.pending_spawns.push((
                    NpcId(PROJ_PHANTASMAL_SPHERE.0),
                    WorldPos(my_center + dir * 15.0),
                    dir * 7.5,
                ));
            }
        }

        true
    }
}

// ==========================================
// AUTHENTIC HARDMODE BOSS DROPS
// ==========================================

/// Generates drops for The Twins.
pub fn generate_the_twins_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_SOUL_OF_SIGHT, 25 + (roll % 16) as i32), // 25-40 Souls of Sight
        Item::new(ITEM_HALLOWED_BAR, 15 + ((roll >> 8) % 16) as i32), // 15-30 Hallowed Bars
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 16) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 12),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3325), 1)); // The Twins Treasure Bag
    }
    drops
}

/// Generates drops for The Destroyer.
pub fn generate_the_destroyer_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_SOUL_OF_MIGHT, 25 + (roll % 16) as i32), // 25-40 Souls of Might
        Item::new(ITEM_HALLOWED_BAR, 15 + ((roll >> 8) % 16) as i32),
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 16) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 12),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3326), 1)); // The Destroyer Treasure Bag
    }
    drops
}

/// Generates drops for Skeletron Prime.
pub fn generate_skeletron_prime_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_SOUL_OF_FRIGHT, 25 + (roll % 16) as i32), // 25-40 Souls of Fright
        Item::new(ITEM_HALLOWED_BAR, 15 + ((roll >> 8) % 16) as i32),
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 16) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 12),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3327), 1)); // Skeletron Prime Treasure Bag
    }
    drops
}

/// Generates drops for Plantera.
pub fn generate_plantera_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_TEMPLE_KEY, 1), // Guaranteed Temple Key
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + (roll % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 15),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3328), 1)); // Plantera Treasure Bag
    }
    drops
}

/// Generates drops for Golem.
pub fn generate_golem_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_BEETLE_HUSK, 4 + (roll % 5) as i32), // 4-8 Beetle Husks
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 8) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 15),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3329), 1)); // Golem Treasure Bag
    }
    drops
}

/// Generates drops for Duke Fishron.
pub fn generate_duke_fishron_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + (roll % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 15),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3331), 1)); // Duke Fishron Treasure Bag
    }
    drops
}

/// Generates drops for Lunatic Cultist.
pub fn generate_lunatic_cultist_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_ANCIENT_MANIPULATOR, 1), // Guaranteed Ancient Manipulator craft station
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + (roll % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 15),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3332), 1)); // Cultist Treasure Bag
    }
    drops
}

/// Generates drops for Moon Lord.
pub fn generate_moon_lord_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_LUMINITE, 70 + (roll % 21) as i32), // 70-90 Luminite
        Item::new(ITEM_PORTAL_GUN, 1),                     // Guaranteed Portal Gun
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 8) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 25),
    ];
    if game_mode >= 1 {
        drops.push(Item::new(ItemId(3333), 1)); // Moon Lord Treasure Bag
    }
    drops
}

impl Npc {
    /// Spawns Queen Slime (`NPC_QUEEN_SLIME = 657`) with authentic mode scaling:
    /// Classic `18,000` / Expert `28,800` / Master `36,720` HP.
    pub fn new_queen_slime(id: EntityId, pos: WorldPos, difficulty_mode: u8) -> Self {
        let mut npc = Self::new(id, NPC_QUEEN_SLIME, pos, Vec2::new(66.0, 50.0));
        npc.name = "Queen Slime".to_string();
        npc.max_hp = match difficulty_mode {
            1 => 28_800,
            2 => 36_720,
            _ => 18_000,
        };
        npc.hp = npc.max_hp;
        npc.damage = match difficulty_mode {
            1 => 110,
            2 => 165,
            _ => 55,
        };
        npc.defense = 26;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.body.gravity = 0.30;
        npc.no_tile_collide = false;
        npc.game_mode = difficulty_mode;
        npc.tint = [0.85, 0.55, 0.95, 1.0];
        npc
    }

    /// Spawns a Crystal Slime minion (`658`) summoned by Queen Slime.
    pub fn new_crystal_slime(id: EntityId, pos: WorldPos, difficulty_mode: u8) -> Self {
        let (hp, dmg) = match difficulty_mode {
            2 => (480, 120),
            1 => (320, 80),
            _ => (160, 40),
        };
        let mut npc = Self::new(id, NPC_CRYSTAL_SLIME, pos, Vec2::new(28.0, 22.0));
        npc.name = "Crystal Slime".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 18;
        npc.damage = dmg;
        npc.knockback_resist = 0.25;
        npc.body.gravity = 0.30;
        npc.game_mode = difficulty_mode;
        npc.tint = [0.85, 0.45, 0.95, 0.90];
        npc
    }

    /// Updates Queen Slime AI:
    /// - **Phase 1 (`> 50%` HP)**: bouncy leaps toward player + Regal Gel bursts & Crystal Slime spawns.
    /// - **Phase 2 (`<= 50%` HP)**: sprouts wings (`ai_state[1] = 1.0`), flies above player firing
    ///   gelatin volleys and executing periodic high-speed downward slams.
    pub fn update_queen_slime_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if self.npc_type != NPC_QUEEN_SLIME {
            return false;
        }
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();
        let phase2 = is_queen_slime_phase2(self.hp, self.max_hp);
        self.ai_state[0] += 1.0;
        let tick = self.ai_state[0] as u32;

        if phase2 {
            self.ai_state[1] = 1.0; // Wings sprouted
            self.body.gravity = 0.0;
            self.no_tile_collide = true;

            let cycle = tick % 180;
            if cycle >= 150 {
                // High-speed downward slam onto player!
                let slam_vx = to_player.x.clamp(-3.5, 3.5);
                self.body.velocity = Vec2::new(slam_vx, 12.5);
            } else {
                // Winged flight hovering above player
                let desired = (to_player + Vec2::new(0.0, -160.0)).normalize_or_zero() * 5.8;
                self.body.velocity = self.body.velocity.lerp(desired, 0.12);
                // Fire gelatin volley every 45 ticks
                if tick.is_multiple_of(45) && dist < 800.0 {
                    let base_dir = to_player.normalize_or_zero();
                    let base_angle = base_dir.y.atan2(base_dir.x);
                    for offset in [-0.28_f32, 0.0, 0.28] {
                        let a = base_angle + offset;
                        let vel = Vec2::new(a.cos(), a.sin()) * 8.5;
                        self.pending_spawns.push((
                            NpcId(PROJ_QUEEN_SLIME_REGAL_GEL.0),
                            WorldPos(my_center + Vec2::new(a.cos(), a.sin()) * 24.0),
                            vel,
                        ));
                    }
                }
            }
        } else {
            self.ai_state[1] = 0.0;
            self.body.gravity = 0.30;
            self.no_tile_collide = false;
            if tick.is_multiple_of(70) {
                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.body.velocity = Vec2::new(dir_x * 4.8, -9.2);
            }
            // Spawn Regal Gel projectiles & Crystal Slime minion every 120 ticks
            if tick.is_multiple_of(120) && dist < 850.0 {
                let dir = to_player.normalize_or_zero();
                self.pending_spawns.push((
                    NpcId(PROJ_QUEEN_SLIME_REGAL_GEL.0),
                    WorldPos(my_center + Vec2::new(0.0, -12.0)),
                    Vec2::new(dir.x * 6.5, -5.5),
                ));
                self.pending_spawns.push((
                    NPC_CRYSTAL_SLIME,
                    WorldPos(my_center + Vec2::new(-dir.x * 20.0, -10.0)),
                    Vec2::new(-dir.x * 2.5, -4.5),
                ));
            }
        }
        true
    }

    /// Updates Crystal Slime (`658`) hopping minion AI.
    pub fn update_crystal_slime_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if self.npc_type != NPC_CRYSTAL_SLIME {
            return false;
        }
        let dx = player_pos.x() - self.body.position.x();
        self.ai_state[0] += 1.0;
        if (self.ai_state[0] as u32).is_multiple_of(65) {
            let dir_x = if dx >= 0.0 { 1.0 } else { -1.0 };
            self.body.velocity = Vec2::new(dir_x * 3.8, -6.8);
        }
        true
    }

    // ==========================================
    // WYVERN (SPACE HARDMODE MULTI-SEGMENT DRAGON)
    // ==========================================

    /// Spawns Wyvern Head (`NpcId(87)`): `4,000` Classic / `8,000` Expert / `12,000` Master HP.
    pub fn new_wyvern_head_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (12_000, 240),
            1 => (8_000, 160),
            _ => (4_000, 80),
        };
        let mut npc = Self::new(id, NPC_WYVERN_HEAD, pos, Vec2::new(40.0, 40.0));
        npc.name = "Wyvern".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 10;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.game_mode = game_mode;
        npc.tint = [0.95, 0.96, 1.0, 1.0];
        npc
    }

    /// Spawns a Wyvern Body segment (`88..=91`) linked to a predecessor segment.
    pub fn new_wyvern_body_for_mode(
        id: EntityId,
        segment_type: NpcId,
        predecessor: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (12_000, 120),
            1 => (8_000, 80),
            _ => (4_000, 40),
        };
        let clamped_type = if (88..=91).contains(&segment_type.0) {
            segment_type
        } else {
            NPC_WYVERN_BODY
        };
        let mut npc = Self::new(id, clamped_type, pos, Vec2::new(36.0, 36.0));
        npc.name = "Wyvern".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 20;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.predecessor = Some(predecessor);
        npc.game_mode = game_mode;
        npc.tint = [0.95, 0.96, 1.0, 1.0];
        npc
    }

    /// Spawns a Wyvern Tail segment (`NpcId(92)`).
    pub fn new_wyvern_tail_for_mode(
        id: EntityId,
        predecessor: EntityId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (12_000, 120),
            1 => (8_000, 80),
            _ => (4_000, 40),
        };
        let mut npc = Self::new(id, NPC_WYVERN_TAIL, pos, Vec2::new(34.0, 34.0));
        npc.name = "Wyvern".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 20;
        npc.damage = dmg;
        npc.knockback_resist = 1.0;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.predecessor = Some(predecessor);
        npc.game_mode = game_mode;
        npc.tint = [0.90, 0.92, 1.0, 1.0];
        npc
    }

    /// Updates Wyvern AI:
    /// - Head (`87`): soaring sine-wave sky swooping toward and past the player.
    /// - Body (`88..=91`) & Tail (`92`): follow predecessor segment at `32.0 px` spacing.
    pub fn update_wyvern_ai(
        &mut self,
        player_pos: WorldPos,
        leader_pos: Option<WorldPos>,
        _world: &WorldMap,
    ) -> bool {
        if !(87..=92).contains(&self.npc_type.0) {
            return false;
        }
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();

        if self.npc_type == NPC_WYVERN_HEAD {
            self.ai_state[0] += 0.08; // Sine-wave flight phase
            let wave_y = self.ai_state[0].sin() * 140.0;
            let swoop_target = Vec2::new(p_center.x, p_center.y + wave_y);
            let to_target = swoop_target - my_center;
            if to_target.length_squared() > 1.0 {
                let dir = to_target.normalize();
                self.body.velocity += dir * 0.45;
                self.body.velocity = self.body.velocity.clamp_length_max(10.5);
            }
            if self.body.velocity.length_squared() > 0.05 {
                self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                self.direction = if self.body.velocity.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
            }
        } else if let Some(lead) = leader_pos {
            let delta = lead.0 - my_center;
            let seg_dist = delta.length();
            if seg_dist > 32.0 {
                let dir = delta.normalize();
                self.body.position.0 = lead.0 - dir * 32.0 - self.body.size * 0.5;
                self.rotation = dir.y.atan2(dir.x);
            }
        }
        true
    }

    // ==========================================
    // HARPY (SPACE FLYING ENEMY)
    // ==========================================

    /// Spawns a Harpy (`NpcId(48)`): Space flying enemy firing Feather projectiles.
    pub fn new_harpy_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (300, 75),
            1 => (200, 50),
            _ => (100, 25),
        };
        let mut npc = Self::new(id, NPC_HARPY, pos, Vec2::new(34.0, 34.0));
        npc.name = "Harpy".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 8;
        npc.damage = dmg;
        npc.knockback_resist = 0.25;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = false;
        npc.game_mode = game_mode;
        npc.tint = [0.65, 0.75, 1.0, 1.0];
        npc
    }

    /// Updates Harpy AI: swoops in upper airspace and fires Feather projectiles (`ProjectileId 38`).
    pub fn update_harpy_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if self.npc_type != NPC_HARPY {
            return false;
        }
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        self.ai_state[0] += 1.0;
        self.ai_state[1] += 0.07;

        let hover_target = Vec2::new(
            p_center.x + (self.ai_state[1]).cos() * 140.0,
            p_center.y - 110.0 + (self.ai_state[1] * 1.3).sin() * 40.0,
        );
        let desired = (hover_target - my_center).normalize_or_zero() * 4.2;
        self.body.velocity = self.body.velocity.lerp(desired, 0.10);
        self.direction = if to_player.x >= 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };

        // Fire Feather projectile volley every 75 ticks when within 600px
        if (self.ai_state[0] as u32).is_multiple_of(75) && dist < 600.0 && dist > 1.0 {
            let dir = to_player.normalize();
            self.pending_spawns.push((
                NpcId(PROJ_HARPY_FEATHER.0),
                WorldPos(my_center + dir * 18.0),
                dir * 7.5,
            ));
        }
        true
    }

    // ==========================================
    // MIMIC & BIOME MIMICS (CORRUPT / CRIMSON / HALLOWED)
    // ==========================================

    /// Spawns a standard Hardmode Mimic (`NpcId(85)`) starting in dormant disguised chest state.
    pub fn new_mimic_for_mode(id: EntityId, pos: WorldPos, game_mode: u8) -> Self {
        let (hp, dmg) = match game_mode {
            2 => (1_500, 240),
            1 => (1_000, 160),
            _ => (500, 80),
        };
        let mut npc = Self::new(id, NPC_MIMIC, pos, Vec2::new(32.0, 32.0));
        npc.name = "Mimic".to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 30;
        npc.damage = dmg;
        npc.knockback_resist = 0.70;
        npc.body.gravity = 0.35;
        npc.no_tile_collide = false;
        npc.game_mode = game_mode;
        npc.ai_state[0] = 0.0; // Dormant disguised chest state
        npc
    }

    /// Spawns a Hardmode Biome Mimic (`473` Corrupt, `474` Crimson, `475` Hallowed)
    /// starting in dormant disguised chest state.
    pub fn new_biome_mimic_for_mode(
        id: EntityId,
        mimic_type: NpcId,
        pos: WorldPos,
        game_mode: u8,
    ) -> Self {
        let (kind, name, tint) = match mimic_type.0 {
            473 => (NPC_CORRUPT_MIMIC, "Corrupt Mimic", [0.65, 0.45, 0.90, 1.0]),
            474 => (NPC_CRIMSON_MIMIC, "Crimson Mimic", [0.95, 0.35, 0.35, 1.0]),
            _ => (
                NPC_HALLOWED_MIMIC,
                "Hallowed Mimic",
                [0.95, 0.65, 0.95, 1.0],
            ),
        };
        let (hp, dmg) = match game_mode {
            2 => (10_500, 270),
            1 => (7_000, 180),
            _ => (3_500, 90),
        };
        let mut npc = Self::new(id, kind, pos, Vec2::new(42.0, 42.0));
        npc.name = name.to_string();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = 34;
        npc.damage = dmg;
        npc.knockback_resist = 0.90;
        npc.body.gravity = 0.35;
        npc.no_tile_collide = false;
        npc.game_mode = game_mode;
        npc.ai_state[0] = 0.0; // Dormant disguised chest state
        npc.tint = tint;
        npc
    }

    /// Updates Mimic (`85`) and Biome Mimic (`473..=475`) AI:
    /// remains dormant disguised as a chest (`ai_state[0] == 0.0`) until the player approaches
    /// or damages it, then switches to aggressive hopping/charging combat AI.
    pub fn update_mimic_ai(&mut self, player_pos: WorldPos, _world: &WorldMap) -> bool {
        if !matches!(self.npc_type.0, 85 | 473..=475) {
            return false;
        }
        let is_biome_mimic = matches!(self.npc_type.0, 473..=475);
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        let wake_dist = if is_biome_mimic { 200.0 } else { 160.0 };

        // Dormant chest state until player approaches or damages the Mimic.
        if self.ai_state[0] == 0.0 {
            if dist <= wake_dist || self.hp < self.max_hp {
                self.ai_state[0] = 1.0; // Awaken!
                self.ai_state[1] = 0.0;
            } else {
                self.body.velocity.x = 0.0;
                return true;
            }
        }

        let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
        self.direction = if dir_x > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };
        self.ai_state[1] += 1.0;
        let tick = self.ai_state[1] as u32;

        if is_biome_mimic {
            // Biome Mimic: alternates aggressive leaps, high-speed dashes, and flying slam charges.
            let phase = tick % 150;
            if phase < 90 {
                self.no_tile_collide = false;
                self.body.gravity = 0.35;
                if tick.is_multiple_of(30) {
                    self.body.velocity = Vec2::new(dir_x * 6.0, -9.0);
                }
            } else if phase < 125 {
                // High-speed horizontal rush charge
                self.no_tile_collide = false;
                self.body.gravity = 0.25;
                self.body.velocity.x = dir_x * 11.5;
            } else {
                // Aerial phase-through repositioning slam
                self.no_tile_collide = true;
                self.body.gravity = 0.0;
                self.body.velocity = to_player.normalize_or_zero() * 10.0;
            }
        } else {
            // Standard Mimic: rapid aggressive hopping toward player.
            self.no_tile_collide = false;
            self.body.gravity = 0.35;
            if tick.is_multiple_of(35) {
                self.body.velocity = Vec2::new(dir_x * 4.8, -7.5);
            }
        }
        true
    }

    /// Spawns Empress of Light (`NPC_EMPRESS_OF_LIGHT = 636`) with authentic mode scaling.
    pub fn new_empress_of_light(id: EntityId, pos: WorldPos, difficulty_mode: u8) -> Self {
        let mut npc = Self::new(id, NPC_EMPRESS_OF_LIGHT, pos, Vec2::new(66.0, 96.0));
        npc.name = "Empress of Light".to_string();
        npc.max_hp = match difficulty_mode {
            1 => 98_000,
            2 => 124_950,
            _ => 70_000,
        };
        npc.hp = npc.max_hp;
        npc.damage = match difficulty_mode {
            1 => 160,
            2 => 240,
            _ => 80,
        };
        npc.defense = 50;
        npc.knockback_resist = 1.0;
        npc.boss = true;
        npc.game_mode = difficulty_mode;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.tint = [1.0, 0.72, 0.96, 1.0];
        npc.is_daytime_enraged = false;
        npc.took_100_percent_daytime_damage = false;
        npc.took_nighttime_damage = false;
        npc
    }

    /// Applies damage to Empress of Light while accurately tracking whether 100% of damage
    /// dealt during the encounter occurred during daytime (required for guaranteed **Terraprisma** `5005`).
    pub fn record_empress_damage(&mut self, damage: i32, is_daytime: bool) -> i32 {
        let hp_before = self.hp;
        let _ = self.take_damage(damage, Vec2::ZERO);
        let dealt = (hp_before - self.hp).max(0);
        if dealt > 0 {
            if is_daytime {
                if !self.took_nighttime_damage {
                    self.took_100_percent_daytime_damage = true;
                }
            } else {
                self.took_nighttime_damage = true;
                self.took_100_percent_daytime_damage = false;
            }
        }
        dealt
    }

    /// Returns Empress of Light's current attack in her 5-attack bullet-hell rotation.
    pub fn empress_attack_kind(&self) -> EmpressAttackKind {
        EmpressAttackKind::from_index(self.ai_state[1] as u8)
    }

    /// Updates Empress of Light (`636`) AI with full Daytime Enraged lethal mode:
    /// - Daytime (`is_daytime == true`): sets `is_daytime_enraged = true`, lethal `9999` damage,
    ///   blinding golden aura, faster speed and accelerated attack cycle.
    /// - Cycles through **Prismatic Bolts**, **Dash**, **Sun Dance**, **Everlasting Rainbow**,
    ///   and **Ethereal Lance**.
    pub fn update_empress_of_light_ai(
        &mut self,
        player_pos: WorldPos,
        is_daytime: bool,
        _world: &WorldMap,
    ) -> bool {
        if self.npc_type != NPC_EMPRESS_OF_LIGHT {
            return false;
        }
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let phase2 = self.hp * 2 <= self.max_hp;

        self.is_daytime_enraged = is_daytime;
        if is_daytime {
            self.damage = EMPRESS_DAYTIME_LETHAL_DAMAGE;
            self.tint = [1.0, 0.98, 0.72, 1.0];
        } else {
            self.damage = match self.game_mode {
                2 => 240,
                1 => 160,
                _ => 80,
            };
            self.tint = [1.0, 0.72, 0.96, 1.0];
        }

        let cycle_len: u32 = match (is_daytime, phase2) {
            (true, true) => 40,
            (true, false) => 50,
            (false, true) => 65,
            (false, false) => 80,
        };

        self.ai_state[0] += 1.0;
        let tick = self.ai_state[0] as u32;
        if tick > cycle_len {
            self.ai_state[0] = 1.0;
            self.ai_state[1] = ((self.ai_state[1] as u8 + 1) % 5) as f32;
        }
        let local_tick = self.ai_state[0] as u32;
        let attack = self.empress_attack_kind();
        let base_speed = if is_daytime { 11.5 } else { 6.8 };

        match attack {
            EmpressAttackKind::PrismaticBolts => {
                let desired = (to_player + Vec2::new(0.0, -170.0)).normalize_or_zero() * base_speed;
                self.body.velocity = self.body.velocity.lerp(desired, 0.12);
                if local_tick == 12 || (phase2 && local_tick == 28) {
                    let bolts = if is_daytime || phase2 { 7 } else { 5 };
                    for i in 0..bolts {
                        let a = (i as f32 / bolts as f32) * std::f32::consts::TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        self.pending_spawns.push((
                            NpcId(PROJ_EMPRESS_PRISMATIC_BOLT.0),
                            WorldPos(my_center + dir * 24.0),
                            dir * if is_daytime { 11.0 } else { 8.5 },
                        ));
                    }
                }
            }
            EmpressAttackKind::Dash => {
                if local_tick == 10 {
                    let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                    let dash_speed = if is_daytime { 24.0 } else { 18.0 };
                    self.body.velocity = Vec2::new(dir_x * dash_speed, 0.0);
                } else if local_tick < 10 {
                    let side = if my_center.x < p_center.x {
                        -260.0
                    } else {
                        260.0
                    };
                    let align = Vec2::new(p_center.x + side, p_center.y) - my_center;
                    self.body.velocity = self
                        .body
                        .velocity
                        .lerp(align.normalize_or_zero() * base_speed, 0.18);
                } else {
                    self.body.velocity *= 0.96;
                }
            }
            EmpressAttackKind::SunDance => {
                self.body.velocity *= 0.85;
                if local_tick == 15 || local_tick == 30 {
                    let rays = if is_daytime { 8 } else { 6 };
                    let offset = if local_tick == 30 { 0.35 } else { 0.0 };
                    for i in 0..rays {
                        let a = offset + (i as f32 / rays as f32) * std::f32::consts::TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        self.pending_spawns.push((
                            NpcId(PROJ_EMPRESS_SUN_DANCE.0),
                            WorldPos(my_center + dir * 20.0),
                            dir * 9.0,
                        ));
                    }
                }
            }
            EmpressAttackKind::EverlastingRainbow => {
                let desired = (to_player + Vec2::new(0.0, -150.0)).normalize_or_zero() * base_speed;
                self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                if local_tick == 16 {
                    let count = if is_daytime { 12 } else { 10 };
                    for i in 0..count {
                        let a = (i as f32 / count as f32) * std::f32::consts::TAU;
                        let dir = Vec2::new(a.cos(), a.sin());
                        self.pending_spawns.push((
                            NpcId(PROJ_EMPRESS_EVERLASTING_RAINBOW.0),
                            WorldPos(my_center + dir * 30.0),
                            dir * 6.5,
                        ));
                    }
                }
            }
            EmpressAttackKind::EtherealLance => {
                let desired = to_player.normalize_or_zero() * base_speed;
                self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                if local_tick.is_multiple_of(if is_daytime { 12 } else { 18 }) {
                    let dir = to_player.normalize_or_zero();
                    self.pending_spawns.push((
                        NpcId(PROJ_EMPRESS_ETHEREAL_LANCE.0),
                        WorldPos(my_center + dir * 24.0),
                        dir * if is_daytime { 16.0 } else { 12.0 },
                    ));
                }
            }
        }
        true
    }

    /// Spawns one of the 4 Lunar Pillars (517 Solar, 422 Vortex, 507 Nebula, 493 Stardust).
    pub fn new_lunar_pillar(
        id: EntityId,
        npc_type: NpcId,
        pos: WorldPos,
        difficulty_mode: u8,
    ) -> Self {
        let mut npc = Self::new(id, npc_type, pos, Vec2::new(120.0, 200.0));
        npc.max_hp = match difficulty_mode {
            1 => 30_000,
            2 => 45_000,
            _ => 20_000,
        };
        npc.hp = npc.max_hp;
        npc.damage = 0;
        npc.defense = 20;
        npc.knockback_resist = 0.0;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc.ai_state[0] = 100.0; // Shield kill count remaining
        npc
    }

    /// Updates Lunar Pillar hovering & shield state.
    pub fn update_lunar_pillar_ai(&mut self, _player_pos: WorldPos, _world: &WorldMap) -> bool {
        if !matches!(self.npc_type.0, 517 | 422 | 507 | 493) {
            return false;
        }
        self.ai_state[1] += 0.05;
        self.body.velocity = Vec2::new(0.0, (self.ai_state[1]).sin() * 0.25);
        true
    }
}

/// Generates authentic Queen Slime (`657`) loot drops:
/// Crystal Assassin armor pieces (`4982..=4984`), Gelatinous Pillion (`4981`),
/// Sparkle Slime Balloon (`4986`), Hook of Dissonance (`4980`), Greater Healing Potions,
/// Gold Coins, and Treasure Bag (`4957`) in Expert/Master mode.
pub fn generate_queen_slime_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed);
    let mut drops = vec![
        Item::new(ITEM_SPARKLE_SLIME_BALLOON, 25 + (roll % 51) as i32), // 25-75 Sparkle Slime Balloons
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 8) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 6),
    ];

    if game_mode >= 1 {
        drops.push(Item::new(ITEM_QUEEN_SLIME_BAG, 1));
    }

    // Crystal Assassin armor piece (guaranteed 1 piece in Classic; 2 pieces in Expert/Master)
    const ARMOR: [ItemId; 3] = [
        ITEM_CRYSTAL_ASSASSIN_HOOD,
        ITEM_CRYSTAL_ASSASSIN_SHIRT,
        ITEM_CRYSTAL_ASSASSIN_PANTS,
    ];
    let first_idx = ((roll >> 16) as usize) % ARMOR.len();
    drops.push(Item::new(ARMOR[first_idx], 1));
    if game_mode >= 1 {
        let second_idx = (first_idx + 1 + (((roll >> 20) as usize) % 2)) % ARMOR.len();
        drops.push(Item::new(ARMOR[second_idx], 1));
    }

    // Gelatinous Pillion (25% Classic / 50% Expert+)
    let pillion_mod = if game_mode >= 1 { 2 } else { 4 };
    if (roll >> 24).is_multiple_of(pillion_mod) {
        drops.push(Item::new(ITEM_GELATINOUS_PILLION, 1));
    }
    // Hook of Dissonance (33% Classic / 50% Expert+)
    let hook_mod = if game_mode >= 1 { 2 } else { 3 };
    if (roll >> 32).is_multiple_of(hook_mod) {
        drops.push(Item::new(ITEM_HOOK_OF_DISSONANCE, 1));
    }

    drops
}

/// Generates authentic Wyvern (`87`) loot drops:
/// guaranteed **5–10 Souls of Flight (`575`)** plus Gold Coins.
pub fn generate_wyvern_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed ^ 0x5759_5645_524E);
    let souls = if game_mode >= 1 {
        6 + (roll % 5) as i32 // 6..=10 Souls of Flight in Expert/Master
    } else {
        5 + (roll % 6) as i32 // 5..=10 Souls of Flight in Classic
    };
    vec![
        Item::new(ITEM_SOUL_OF_FLIGHT, souls),
        Item::new(ITEM_GOLD_COIN, 1),
    ]
}

/// Generates authentic Harpy (`48`) loot drops:
/// Feathers (`320`, 50% chance), rare Giant Harpy Feather (`1516`, 0.5% chance), and Silver Coins.
pub fn generate_harpy_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed ^ 0x4841_5250_5900);
    let mut drops = vec![Item::new(ITEM_SILVER_COIN, 3 + (roll % 4) as i32)];
    if (roll & 1) == 0 {
        drops.push(Item::new(ITEM_FEATHER, 1));
    }
    let giant_denom = if game_mode >= 1 { 150 } else { 200 };
    if (roll >> 8).is_multiple_of(giant_denom) {
        drops.push(Item::new(ITEM_GIANT_HARPY_FEATHER, 1));
    }
    drops
}

/// Generates authentic Mimic (`85`) and Biome Mimic (`473` Corrupt, `474` Crimson, `475` Hallowed)
/// loot drops.
pub fn generate_mimic_drops(npc_type: NpcId, game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed ^ (npc_type.0 as u64).wrapping_mul(0x9E37_79B9));
    let mut drops = Vec::new();
    match npc_type.0 {
        473 => {
            // Corrupt Mimic
            const POOL: [ItemId; 5] = [
                ITEM_DART_RIFLE,
                ITEM_CHAIN_GUILLOTINES,
                ITEM_CLINGER_STAFF,
                ITEM_PUTRID_SCENT,
                ITEM_WORM_HOOK,
            ];
            drops.push(Item::new(POOL[(roll as usize) % POOL.len()], 1));
            drops.push(Item::new(
                ITEM_GREATER_HEALING_POTION,
                5 + ((roll >> 8) % 6) as i32,
            ));
            drops.push(Item::new(
                ITEM_GREATER_MANA_POTION,
                5 + ((roll >> 12) % 6) as i32,
            ));
            drops.push(Item::new(
                ITEM_GOLD_COIN,
                if game_mode >= 1 { 7 } else { 3 },
            ));
        }
        474 => {
            // Crimson Mimic
            const POOL: [ItemId; 5] = [
                ITEM_DART_PISTOL,
                ITEM_FETID_BAGHNAKHS,
                ITEM_LIFE_DRAIN,
                ITEM_FLESH_KNUCKLES,
                ITEM_TENDON_HOOK,
            ];
            drops.push(Item::new(POOL[(roll as usize) % POOL.len()], 1));
            drops.push(Item::new(
                ITEM_GREATER_HEALING_POTION,
                5 + ((roll >> 8) % 6) as i32,
            ));
            drops.push(Item::new(
                ITEM_GREATER_MANA_POTION,
                5 + ((roll >> 12) % 6) as i32,
            ));
            drops.push(Item::new(
                ITEM_GOLD_COIN,
                if game_mode >= 1 { 7 } else { 3 },
            ));
        }
        475 => {
            // Hallowed Mimic
            const POOL: [ItemId; 4] = [
                ITEM_DAEDALUS_STORMBOW,
                ITEM_FLYING_KNIFE,
                ITEM_CRYSTAL_VILE_SHARD,
                ITEM_ILLUMINANT_HOOK,
            ];
            drops.push(Item::new(POOL[(roll as usize) % POOL.len()], 1));
            drops.push(Item::new(
                ITEM_GREATER_HEALING_POTION,
                5 + ((roll >> 8) % 6) as i32,
            ));
            drops.push(Item::new(
                ITEM_GREATER_MANA_POTION,
                5 + ((roll >> 12) % 6) as i32,
            ));
            drops.push(Item::new(
                ITEM_GOLD_COIN,
                if game_mode >= 1 { 7 } else { 3 },
            ));
        }
        _ => {
            // Standard Hardmode Mimic (85)
            const POOL: [ItemId; 6] = [
                ITEM_TITAN_GLOVE,
                ITEM_PHILOSOPHERS_STONE,
                ITEM_CROSS_NECKLACE,
                ITEM_STAR_CLOAK,
                ITEM_DUAL_HOOK,
                ITEM_MAGIC_DAGGER,
            ];
            drops.push(Item::new(POOL[(roll as usize) % POOL.len()], 1));
            drops.push(Item::new(
                ITEM_GOLD_COIN,
                if game_mode >= 1 { 25 } else { 10 },
            ));
        }
    }
    drops
}

/// Generates authentic **Empress of Light** (`636`) drops:
/// - 1 guaranteed signature weapon: Nightglow (`4952`), Starlight (`4923`), Kaleidoscope (`4914`), or Eventide (`4953`)
/// - Empress Wings (`4823`, 7% Classic / 10% Expert+)
/// - Expert/Master: Treasure Bag (`4782`) + Soaring Insignia (`4989`)
/// - **Guaranteed Terraprisma (`5005`)** when `took_100_percent_daytime_damage == true`!
pub fn generate_empress_of_light_drops(
    game_mode: u8,
    took_100_percent_daytime_damage: bool,
    seed: u64,
) -> Vec<Item> {
    let roll = terraria_items::loot::mix_seed(seed ^ 0x454D_5052_4553_5300);
    const WEAPONS: [ItemId; 4] = [
        ITEM_NIGHTGLOW,
        ITEM_STARLIGHT,
        ITEM_KALEIDOSCOPE,
        ITEM_EVENTIDE,
    ];
    let mut drops = vec![
        Item::new(WEAPONS[(roll as usize) % WEAPONS.len()], 1),
        Item::new(ITEM_GREATER_HEALING_POTION, 5 + ((roll >> 8) % 11) as i32),
        Item::new(ITEM_GOLD_COIN, 25),
    ];

    let wings_denom = if game_mode >= 1 { 10 } else { 15 };
    if (roll >> 16).is_multiple_of(wings_denom) {
        drops.push(Item::new(ITEM_EMPRESS_WINGS, 1));
    }

    if game_mode >= 1 {
        drops.push(Item::new(ITEM_EMPRESS_BAG, 1));
        drops.push(Item::new(ITEM_SOARING_INSIGNIA, 1));
    }

    if took_100_percent_daytime_damage {
        drops.push(Item::new(ITEM_TERRAPRISMA, 1));
    }

    drops
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_twins_creation_and_phase2_transition() {
        let ret = Npc::new_retinazer_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 1);
        let spaz = Npc::new_spazmatism_for_mode(EntityId(2), WorldPos::new(200.0, 100.0), 1);
        assert_eq!(ret.hp, 30000);
        assert_eq!(spaz.hp, 34500);

        // Retinazer Phase 1 (HP > 40%)
        assert!(!is_twins_phase2(ret.hp, ret.max_hp));
        // Retinazer Phase 2 (HP <= 40%)
        assert!(is_twins_phase2(12000, 30000));
        assert!(is_twins_phase2(8000, 20000));
    }

    #[test]
    fn test_the_destroyer_shared_pool_and_probes() {
        let head = Npc::new_destroyer_head_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 0);
        let body = Npc::new_destroyer_body_for_mode(EntityId(2), WorldPos::new(100.0, 100.0), 0);
        let tail = Npc::new_destroyer_tail_for_mode(EntityId(3), WorldPos::new(100.0, 100.0), 0);

        assert_eq!(head.hp, 80000);
        assert_eq!(head.defense, 0); // Head has 0 defense
        assert_eq!(body.defense, 30);
        assert_eq!(tail.defense, 35);

        let probe = Npc::new_probe_for_mode(EntityId(4), WorldPos::new(100.0, 100.0), 1);
        assert_eq!(probe.hp, 300);
        assert_eq!(probe.defense, 20);
    }

    #[test]
    fn test_skeletron_prime_spinning_and_limbs() {
        let prime =
            Npc::new_skeletron_prime_head_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 0);
        assert_eq!(prime.hp, 28000);
        assert_eq!(prime.defense, 24);

        let cannon = Npc::new_prime_limb_for_mode(
            EntityId(2),
            NPC_PRIME_CANNON,
            EntityId(1),
            WorldPos::new(50.0, 100.0),
            0,
        );
        assert_eq!(cannon.hp, 7000);
        assert_eq!(cannon.defense, 25);
    }

    #[test]
    fn test_plantera_phase2_and_enrage() {
        let plantera = Npc::new_plantera_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 0);
        assert_eq!(plantera.hp, 30000);
        assert_eq!(plantera.defense, 36);

        // Phase 2 at <= 50% HP
        assert!(!is_plantera_phase2(16000, 30000));
        assert!(is_plantera_phase2(15000, 30000));

        // Enraged outside underground jungle
        assert!(plantera_enraged(false));
        assert!(!plantera_enraged(true));
    }

    #[test]
    fn test_golem_body_and_fists() {
        let body = Npc::new_golem_body_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 0);
        let head =
            Npc::new_golem_head_for_mode(EntityId(2), EntityId(1), WorldPos::new(100.0, 50.0), 0);
        let fist = Npc::new_golem_fist_for_mode(
            EntityId(3),
            true,
            EntityId(1),
            WorldPos::new(70.0, 80.0),
            0,
        );

        assert_eq!(body.hp, 9000);
        assert_eq!(head.hp, 16000);
        assert_eq!(fist.hp, 7000);
    }

    #[test]
    fn test_duke_fishron_phases() {
        let fishron = Npc::new_duke_fishron_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 1);
        assert_eq!(fishron.hp, 60000);

        // Phase 2 at <= 70% HP
        assert!(is_fishron_phase2(42000, 60000));
        assert!(!is_fishron_phase2(45000, 60000));

        // Phase 3 at <= 15% HP (Expert)
        assert!(is_fishron_phase3(9000, 60000, 1));
        assert!(!is_fishron_phase3(10000, 60000, 1));
        // Phase 3 never triggers in Classic
        assert!(!is_fishron_phase3(5000, 50000, 0));
    }

    #[test]
    fn test_lunatic_cultist_creation() {
        let cultist =
            Npc::new_lunatic_cultist_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 0);
        assert_eq!(cultist.hp, 32000);
        assert_eq!(cultist.defense, 42);
    }

    #[test]
    fn test_moon_lord_core_vulnerability_and_eyes() {
        let core = Npc::new_moon_lord_core_for_mode(EntityId(1), WorldPos::new(100.0, 100.0), 0);
        assert_eq!(core.hp, 50000);
        assert!(core.dont_take_damage); // Initially invulnerable

        // Core only vulnerable when 0 eyes remain
        assert!(!is_moon_lord_core_vulnerable(3));
        assert!(!is_moon_lord_core_vulnerable(1));
        assert!(is_moon_lord_core_vulnerable(0));

        let eye = Npc::new_moon_lord_eye_for_mode(
            EntityId(2),
            true,
            EntityId(1),
            WorldPos::new(100.0, 50.0),
            0,
        );
        assert_eq!(eye.hp, 45000);
    }

    #[test]
    fn test_hardmode_boss_drops() {
        // The Twins
        let twins_drops = generate_the_twins_drops(1, 42);
        assert!(twins_drops.iter().any(|i| i.id == ITEM_SOUL_OF_SIGHT));
        assert!(twins_drops.iter().any(|i| i.id == ITEM_HALLOWED_BAR));
        assert!(twins_drops.iter().any(|i| i.id == ItemId(3325))); // Bag

        // The Destroyer
        let dest_drops = generate_the_destroyer_drops(1, 42);
        assert!(dest_drops.iter().any(|i| i.id == ITEM_SOUL_OF_MIGHT));

        // Skeletron Prime
        let prime_drops = generate_skeletron_prime_drops(1, 42);
        assert!(prime_drops.iter().any(|i| i.id == ITEM_SOUL_OF_FRIGHT));

        // Plantera
        let plantera_drops = generate_plantera_drops(0, 42);
        assert!(plantera_drops.iter().any(|i| i.id == ITEM_TEMPLE_KEY));

        // Golem
        let golem_drops = generate_golem_drops(0, 42);
        assert!(golem_drops.iter().any(|i| i.id == ITEM_BEETLE_HUSK));

        // Lunatic Cultist
        let cultist_drops = generate_lunatic_cultist_drops(0, 42);
        assert!(cultist_drops
            .iter()
            .any(|i| i.id == ITEM_ANCIENT_MANIPULATOR));

        // Moon Lord
        let ml_drops = generate_moon_lord_drops(1, 42);
        assert!(ml_drops.iter().any(|i| i.id == ITEM_LUMINITE));
        assert!(ml_drops.iter().any(|i| i.id == ITEM_PORTAL_GUN));
        assert!(ml_drops.iter().any(|i| i.id == ItemId(3333))); // Bag
    }

    #[test]
    fn test_m15_boss_full_health_tick_dispatch_and_drops() {
        let mut mgr = crate::manager::EntityManager::new();
        let world = WorldMap::new(200, 200);
        let player_pos = WorldPos(Vec2::new(1600.0, 1600.0));

        let (ret_id, spaz_id) = mgr.summon_twins(player_pos);
        let plantera_id = mgr.summon_plantera(player_pos);
        let (ml_core, ml_head, ml_left, ml_right) = mgr.summon_moon_lord(player_pos);
        let pillars = mgr.summon_lunar_pillars(player_pos);
        assert_eq!(pillars.len(), 4);

        // Verify full-health AI dispatch for all spawned M15 entities
        for i in 0..mgr.npcs.len() {
            assert!(mgr.npcs[i].hp > 0);
            assert_eq!(mgr.npcs[i].hp, mgr.npcs[i].max_hp);
            mgr.update_m15_boss_ai(i, player_pos, &world);
        }

        // Verify Twins, Plantera, and Moon Lord Core are active and moved/updated
        assert!(mgr.npcs.iter().any(|n| n.id == ret_id && n.active));
        assert!(mgr.npcs.iter().any(|n| n.id == spaz_id && n.active));
        assert!(mgr.npcs.iter().any(|n| n.id == plantera_id && n.active));
        assert!(mgr.npcs.iter().any(|n| n.id == ml_core && n.active));
        assert!(mgr.npcs.iter().any(|n| n.id == ml_head && n.active));
        assert!(mgr.npcs.iter().any(|n| n.id == ml_left && n.active));
        assert!(mgr.npcs.iter().any(|n| n.id == ml_right && n.active));

        // Kill Retinazer and Moon Lord Core and verify death loot resolution
        for npc in &mut mgr.npcs {
            if npc.id == ret_id || npc.id == ml_core {
                npc.hp = 0;
            }
        }
        mgr.resolve_npc_death_loot(42);
        assert!(mgr.items.iter().any(|d| d.item.id == ITEM_SOUL_OF_SIGHT));
        assert!(mgr.items.iter().any(|d| d.item.id == ITEM_LUMINITE));
    }

    #[test]
    fn test_m15_real_combat_encounter_phases_and_cleanup() {
        let mut mgr = crate::manager::EntityManager::new();
        mgr.is_daytime = false;
        let world = WorldMap::new(200, 200);
        let registry = terraria_world::prelude::TileRegistry::new();
        let mut inv = terraria_items::prelude::Inventory::new();
        let player_pos = WorldPos(Vec2::new(1600.0, 1600.0));

        let (ret_id, spaz_id) = mgr.summon_twins(player_pos);

        // Run initial ticks at full HP; verify Twins are active and spawn hostile projectiles
        let mut saw_boss_proj = false;
        for _ in 0..90 {
            mgr.update(&world, &registry, player_pos, &mut inv, 9999);
            if mgr
                .projectiles
                .iter()
                .any(|p| p.active && p.owner_id != EntityId(0))
            {
                saw_boss_proj = true;
            }
        }
        assert!(
            saw_boss_proj,
            "Twins should spawn hostile projectiles during combat"
        );

        // Damage Retinazer and Spazmatism below 50% HP using apply_damage (no direct hp = 0)
        for npc in &mut mgr.npcs {
            if npc.id == ret_id || npc.id == spaz_id {
                let phase2_dmg = (npc.max_hp * 2) / 3 + npc.defense;
                npc.take_damage(phase2_dmg, Vec2::ZERO);
                assert!(is_twins_phase2(npc.hp, npc.max_hp));
            }
        }

        // Tick in Phase 2
        for _ in 0..30 {
            mgr.update(&world, &registry, player_pos, &mut inv, 9999);
        }

        // Defeat both Twins via apply_damage
        for npc in &mut mgr.npcs {
            if npc.id == ret_id || npc.id == spaz_id {
                let lethal = npc.hp + npc.defense + 1000;
                npc.take_damage(lethal, Vec2::ZERO);
            }
        }

        // Run update to trigger natural death loot resolution and cleanup
        mgr.update(&world, &registry, player_pos, &mut inv, 9999);

        assert!(mgr.items.iter().any(|d| d.item.id == ITEM_SOUL_OF_SIGHT));
        assert!(!mgr
            .npcs
            .iter()
            .any(|n| (n.id == ret_id || n.id == spaz_id) && n.active));
    }

    #[test]
    fn test_queen_slime_stats_phases_spawns_and_drops() {
        let world = WorldMap::new(200, 200);
        let player = WorldPos::new(500.0, 500.0);

        let mut qs_classic = Npc::new_queen_slime(EntityId(1), WorldPos::new(650.0, 500.0), 0);
        let qs_expert = Npc::new_queen_slime(EntityId(2), WorldPos::new(650.0, 500.0), 1);
        let qs_master = Npc::new_queen_slime(EntityId(3), WorldPos::new(650.0, 500.0), 2);
        assert_eq!(qs_classic.hp, 18_000);
        assert_eq!(qs_expert.hp, 28_800);
        assert_eq!(qs_master.hp, 36_720);
        assert!(qs_classic.boss);

        // Phase 1: grounded leaps + spawns Regal Gel & Crystal Slime
        for _ in 0..120 {
            assert!(qs_classic.update_queen_slime_ai(player, &world));
        }
        assert!(!qs_classic.no_tile_collide);
        assert!(qs_classic
            .pending_spawns
            .iter()
            .any(|(id, _, _)| *id == NPC_CRYSTAL_SLIME));
        assert!(qs_classic
            .pending_spawns
            .iter()
            .any(|(id, _, _)| id.0 == PROJ_QUEEN_SLIME_REGAL_GEL.0));

        // Phase 2 (<= 50% HP): sprouts wings, flies above player, fires gelatin volleys & slams
        qs_classic.pending_spawns.clear();
        qs_classic.hp = 9_000;
        assert!(is_queen_slime_phase2(qs_classic.hp, qs_classic.max_hp));
        let mut saw_slam = false;
        for _ in 0..180 {
            qs_classic.update_queen_slime_ai(player, &world);
            if qs_classic.body.velocity.y >= 12.0 {
                saw_slam = true;
            }
        }
        assert!(qs_classic.no_tile_collide);
        assert_eq!(qs_classic.body.gravity, 0.0);
        assert_eq!(qs_classic.ai_state[1], 1.0);
        assert!(saw_slam, "Phase 2 Queen Slime must perform downward slam");
        assert!(qs_classic
            .pending_spawns
            .iter()
            .any(|(id, _, _)| id.0 == PROJ_QUEEN_SLIME_REGAL_GEL.0));

        // Drops across seeds must include Crystal Assassin pieces, Gelatinous Pillion,
        // Sparkle Slime Balloon, Hook of Dissonance, and Treasure Bag (4957) in Expert+
        let mut saw_hood = false;
        let mut saw_shirt = false;
        let mut saw_pants = false;
        let mut saw_pillion = false;
        let mut saw_hook = false;
        let mut saw_balloon = false;
        let mut saw_bag = false;
        for seed in 0..64 {
            let drops = generate_queen_slime_drops(1, seed);
            for item in drops {
                if item.id == ITEM_CRYSTAL_ASSASSIN_HOOD {
                    saw_hood = true;
                } else if item.id == ITEM_CRYSTAL_ASSASSIN_SHIRT {
                    saw_shirt = true;
                } else if item.id == ITEM_CRYSTAL_ASSASSIN_PANTS {
                    saw_pants = true;
                } else if item.id == ITEM_GELATINOUS_PILLION {
                    saw_pillion = true;
                } else if item.id == ITEM_HOOK_OF_DISSONANCE {
                    saw_hook = true;
                } else if item.id == ITEM_SPARKLE_SLIME_BALLOON {
                    saw_balloon = true;
                } else if item.id == ITEM_QUEEN_SLIME_BAG {
                    saw_bag = true;
                }
            }
        }
        assert!(saw_hood && saw_shirt && saw_pants);
        assert!(saw_pillion && saw_hook && saw_balloon && saw_bag);
    }

    #[test]
    fn test_wyvern_multi_segment_ai_and_soul_of_flight_drops() {
        let world = WorldMap::new(200, 200);
        let player = WorldPos::new(800.0, 400.0);

        let mut head = Npc::new_wyvern_head_for_mode(EntityId(10), WorldPos::new(500.0, 350.0), 0);
        let expert_head =
            Npc::new_wyvern_head_for_mode(EntityId(11), WorldPos::new(500.0, 350.0), 1);
        let master_head =
            Npc::new_wyvern_head_for_mode(EntityId(12), WorldPos::new(500.0, 350.0), 2);
        assert_eq!(
            (head.hp, expert_head.hp, master_head.hp),
            (4_000, 8_000, 12_000)
        );

        let mut body = Npc::new_wyvern_body_for_mode(
            EntityId(13),
            NPC_WYVERN_BODY,
            EntityId(10),
            WorldPos::new(450.0, 350.0),
            0,
        );
        let mut tail = Npc::new_wyvern_tail_for_mode(
            EntityId(14),
            EntityId(13),
            WorldPos::new(400.0, 350.0),
            0,
        );

        for _ in 0..30 {
            head.update_wyvern_ai(player, None, &world);
            head.body.position.0 += head.body.velocity;
            body.update_wyvern_ai(player, Some(WorldPos(head.body.center())), &world);
            tail.update_wyvern_ai(player, Some(WorldPos(body.body.center())), &world);
        }
        assert!(head.body.velocity.length() > 2.0);
        assert!(
            (head.body.center().distance(body.body.center()) - 32.0).abs() < 1.0,
            "Wyvern body segment must trail head"
        );
        assert!(
            (body.body.center().distance(tail.body.center()) - 32.0).abs() < 1.0,
            "Wyvern tail segment must trail body"
        );

        // Souls of Flight (575): strictly 5..=10 on every roll across all modes
        for mode in 0..=2 {
            for seed in 0..50 {
                let drops = generate_wyvern_drops(mode, seed);
                let souls = drops
                    .iter()
                    .find(|i| i.id == ITEM_SOUL_OF_FLIGHT)
                    .expect("Wyvern must drop Souls of Flight");
                assert!(
                    (5..=10).contains(&souls.stack),
                    "Expected 5..=10 Souls of Flight, got {}",
                    souls.stack
                );
            }
        }
    }

    #[test]
    fn test_harpy_flight_feather_projectiles_and_drops() {
        let world = WorldMap::new(100, 100);
        let player = WorldPos::new(400.0, 400.0);
        let mut harpy = Npc::new_harpy_for_mode(EntityId(20), WorldPos::new(520.0, 300.0), 0);
        assert_eq!(harpy.npc_type, NPC_HARPY);
        assert_eq!(harpy.hp, 100);
        assert_eq!(harpy.body.gravity, 0.0);

        for _ in 0..80 {
            harpy.update_harpy_ai(player, &world);
        }
        assert!(harpy
            .pending_spawns
            .iter()
            .any(|(id, _, _)| id.0 == PROJ_HARPY_FEATHER.0));

        let mut saw_feather = false;
        let mut saw_giant = false;
        for seed in 0..2000 {
            for item in generate_harpy_drops(0, seed) {
                if item.id == ITEM_FEATHER {
                    saw_feather = true;
                } else if item.id == ITEM_GIANT_HARPY_FEATHER {
                    saw_giant = true;
                }
            }
        }
        assert!(saw_feather, "Harpy must drop Feathers (320)");
        assert!(saw_giant, "Harpy must drop Giant Harpy Feather (1516)");
    }

    #[test]
    fn test_mimic_and_biome_mimics_dormant_wakeup_and_drops() {
        let world = WorldMap::new(100, 100);
        let far_player = WorldPos::new(1000.0, 400.0);
        let near_player = WorldPos::new(480.0, 400.0);

        // 1. Standard Mimic (85) stays dormant when player is far
        let mut mimic = Npc::new_mimic_for_mode(EntityId(30), WorldPos::new(400.0, 400.0), 0);
        assert!(is_mimic_dormant(&mimic));
        mimic.update_mimic_ai(far_player, &world);
        assert!(is_mimic_dormant(&mimic));
        assert_eq!(mimic.body.velocity.x, 0.0);

        // Awakens when player approaches within wake distance and hops toward player
        for _ in 0..40 {
            mimic.update_mimic_ai(near_player, &world);
        }
        assert!(!is_mimic_dormant(&mimic));
        assert!(mimic.body.velocity.length() > 1.0);

        // 2. Biome Mimic awakens immediately when struck even from afar
        let mut hallowed = Npc::new_biome_mimic_for_mode(
            EntityId(31),
            NPC_HALLOWED_MIMIC,
            WorldPos::new(400.0, 400.0),
            0,
        );
        assert_eq!(hallowed.hp, 3_500);
        assert!(is_mimic_dormant(&hallowed));
        hallowed.take_damage(50, Vec2::ZERO);
        hallowed.update_mimic_ai(far_player, &world);
        assert!(
            !is_mimic_dormant(&hallowed),
            "Struck Mimic must awaken immediately"
        );

        // 3. Verify all iconic Mimic & Biome Mimic drop tables
        let collect_pool = |npc_type: NpcId| -> Vec<ItemId> {
            let mut ids = Vec::new();
            for seed in 0..100 {
                for item in generate_mimic_drops(npc_type, 0, seed) {
                    if !ids.contains(&item.id) {
                        ids.push(item.id);
                    }
                }
            }
            ids
        };
        let std_pool = collect_pool(NPC_MIMIC);
        assert!(std_pool.contains(&ITEM_TITAN_GLOVE));
        assert!(std_pool.contains(&ITEM_PHILOSOPHERS_STONE));
        assert!(std_pool.contains(&ITEM_CROSS_NECKLACE));
        assert!(std_pool.contains(&ITEM_STAR_CLOAK));

        let corrupt_pool = collect_pool(NPC_CORRUPT_MIMIC);
        assert!(corrupt_pool.contains(&ITEM_DART_RIFLE));

        let crimson_pool = collect_pool(NPC_CRIMSON_MIMIC);
        assert!(crimson_pool.contains(&ITEM_DART_PISTOL));
        assert!(crimson_pool.contains(&ITEM_FETID_BAGHNAKHS));

        let hallowed_pool = collect_pool(NPC_HALLOWED_MIMIC);
        assert!(hallowed_pool.contains(&ITEM_DAEDALUS_STORMBOW));
    }

    #[test]
    fn test_entity_manager_dispatch_and_loot_for_queen_slime_wyvern_harpy_mimic() {
        let mut mgr = crate::manager::EntityManager::new();
        mgr.game_mode = 1;
        let world = WorldMap::new(200, 200);
        let registry = terraria_world::prelude::TileRegistry::new();
        let mut inv = terraria_items::prelude::Inventory::new();
        let player = WorldPos::new(1600.0, 1600.0);

        let qs_id = mgr.summon_queen_slime(WorldPos::new(1680.0, 1600.0));
        let wyvern_ids = mgr.spawn_wyvern(WorldPos::new(1720.0, 1450.0));
        let harpy_id = mgr.spawn_harpy(WorldPos::new(1650.0, 1500.0));
        let mimic_id = mgr.spawn_biome_mimic(NPC_HALLOWED_MIMIC, WorldPos::new(1640.0, 1600.0));
        assert_eq!(wyvern_ids.len(), 14);

        // Tick several frames so AI dispatches cleanly
        for _ in 0..5 {
            mgr.update(&world, &registry, player, &mut inv, 9999);
        }

        // Defeat all four targets and verify authentic loot drops
        for npc in &mut mgr.npcs {
            if npc.id == qs_id
                || npc.id == wyvern_ids[0]
                || npc.id == harpy_id
                || npc.id == mimic_id
            {
                npc.hp = 0;
            }
        }
        mgr.resolve_npc_death_loot(42);
        assert!(mgr.items.iter().any(|d| d.item.id == ITEM_QUEEN_SLIME_BAG));
        assert!(mgr.items.iter().any(|d| d.item.id == ITEM_SOUL_OF_FLIGHT));
        assert!(mgr.items.iter().any(|d| matches!(
            d.item.id,
            ITEM_DAEDALUS_STORMBOW
                | ITEM_FLYING_KNIFE
                | ITEM_CRYSTAL_VILE_SHARD
                | ITEM_ILLUMINANT_HOOK
        )));
    }

    #[test]
    fn test_empress_of_light_daytime_enrage_cycles_and_terraprisma() {
        let world = WorldMap::new(200, 200);
        let player = WorldPos::new(800.0, 500.0);

        let mut eol = Npc::new_empress_of_light(EntityId(70), WorldPos::new(600.0, 400.0), 1);
        assert!(eol.boss);
        assert_eq!(eol.hp, 98_000);
        assert!(!eol.is_daytime_enraged);
        assert!(!eol.took_100_percent_daytime_damage);

        // Nighttime AI: normal damage (160 in Expert)
        eol.update_empress_of_light_ai(player, false, &world);
        assert!(!eol.is_daytime_enraged);
        assert_eq!(eol.damage, 160);

        // Daytime Enraged AI: instant-kill 9999 damage and cycles through all 5 signature attacks
        let mut seen_attacks = [false; 5];
        let mut saw_bolt = false;
        let mut saw_sun = false;
        let mut saw_rainbow = false;
        let mut saw_lance = false;
        for _ in 0..270 {
            eol.update_empress_of_light_ai(player, true, &world);
            assert!(eol.is_daytime_enraged);
            assert_eq!(eol.damage, EMPRESS_DAYTIME_LETHAL_DAMAGE);
            match eol.empress_attack_kind() {
                EmpressAttackKind::PrismaticBolts => seen_attacks[0] = true,
                EmpressAttackKind::Dash => seen_attacks[1] = true,
                EmpressAttackKind::SunDance => seen_attacks[2] = true,
                EmpressAttackKind::EverlastingRainbow => seen_attacks[3] = true,
                EmpressAttackKind::EtherealLance => seen_attacks[4] = true,
            }
        }
        for (id, _, _) in &eol.pending_spawns {
            if id.0 == PROJ_EMPRESS_PRISMATIC_BOLT.0 {
                saw_bolt = true;
            } else if id.0 == PROJ_EMPRESS_SUN_DANCE.0 {
                saw_sun = true;
            } else if id.0 == PROJ_EMPRESS_EVERLASTING_RAINBOW.0 {
                saw_rainbow = true;
            } else if id.0 == PROJ_EMPRESS_ETHEREAL_LANCE.0 {
                saw_lance = true;
            }
        }
        assert!(
            seen_attacks.iter().all(|&s| s),
            "Empress must cycle through all 5 attacks: {seen_attacks:?}"
        );
        assert!(saw_bolt && saw_sun && saw_rainbow && saw_lance);

        // 100% daytime damage -> guaranteed Terraprisma (5005)
        let mut eol_day = Npc::new_empress_of_light(EntityId(71), WorldPos::new(600.0, 400.0), 1);
        eol_day.record_empress_damage(50_000, true);
        eol_day.record_empress_damage(50_000, true);
        assert!(eol_day.took_100_percent_daytime_damage);
        let day_drops =
            generate_empress_of_light_drops(1, eol_day.took_100_percent_daytime_damage, 42);
        assert!(day_drops.iter().any(|i| i.id == ITEM_TERRAPRISMA));
        assert!(day_drops.iter().any(|i| i.id == ITEM_SOARING_INSIGNIA));
        assert!(day_drops.iter().any(|i| i.id == ITEM_EMPRESS_BAG));

        // Any nighttime hit disqualifies Terraprisma
        let mut eol_mixed = Npc::new_empress_of_light(EntityId(72), WorldPos::new(600.0, 400.0), 1);
        eol_mixed.record_empress_damage(50_000, true);
        eol_mixed.record_empress_damage(1_000, false);
        eol_mixed.record_empress_damage(50_000, true);
        assert!(!eol_mixed.took_100_percent_daytime_damage);
        let mixed_drops =
            generate_empress_of_light_drops(1, eol_mixed.took_100_percent_daytime_damage, 42);
        assert!(!mixed_drops.iter().any(|i| i.id == ITEM_TERRAPRISMA));

        // Full signature weapon & wings table coverage
        let mut saw_weapons = [false; 4];
        let mut saw_wings = false;
        for seed in 0..200 {
            for item in generate_empress_of_light_drops(1, false, seed) {
                if item.id == ITEM_NIGHTGLOW {
                    saw_weapons[0] = true;
                } else if item.id == ITEM_STARLIGHT {
                    saw_weapons[1] = true;
                } else if item.id == ITEM_KALEIDOSCOPE {
                    saw_weapons[2] = true;
                } else if item.id == ITEM_EVENTIDE {
                    saw_weapons[3] = true;
                } else if item.id == ITEM_EMPRESS_WINGS {
                    saw_wings = true;
                }
            }
        }
        assert!(saw_weapons.iter().all(|&w| w));
        assert!(saw_wings);
    }

    #[test]
    fn test_duke_fishron_authentic_3phase_teleport_dash_and_cthulhunado() {
        let world = WorldMap::new(200, 200);
        let player = WorldPos::new(900.0, 500.0);

        // Expert Mode Duke Fishron
        let mut fishron =
            Npc::new_duke_fishron_for_mode(EntityId(80), WorldPos::new(500.0, 400.0), 1);

        // Phase 1 (> 50% HP): 5 dashes -> Detonating Bubbles (371) -> Sharknado + Sharkrons (372)
        assert_eq!(
            fishron_combat_phase(fishron.hp, fishron.max_hp, fishron.game_mode),
            DukeFishronPhase::Phase1
        );
        for _ in 0..320 {
            fishron.update_duke_fishron_ai(player, true, &world);
        }
        assert!(!fishron.enraged_fog);
        assert!(fishron
            .pending_spawns
            .iter()
            .any(|(id, _, _)| *id == NPC_DETONATING_BUBBLE));
        assert!(fishron
            .pending_spawns
            .iter()
            .any(|(id, _, _)| id.0 == PROJ_SHARKNADO_VORTEX.0));
        assert!(fishron
            .pending_spawns
            .iter()
            .any(|(id, _, _)| *id == NPC_SHARKRON));

        // Phase 2 (<= 50% HP): 3 faster dashes -> spinning bubble ring -> homing Cthulhunado (386)
        fishron.pending_spawns.clear();
        fishron.hp = fishron.max_hp / 2;
        assert_eq!(
            fishron_combat_phase(fishron.hp, fishron.max_hp, fishron.game_mode),
            DukeFishronPhase::Phase2
        );
        for _ in 0..220 {
            fishron.update_duke_fishron_ai(player, true, &world);
        }
        assert!(!fishron.enraged_fog);
        assert!(fishron
            .pending_spawns
            .iter()
            .any(|(id, _, _)| *id == NPC_DETONATING_BUBBLE));
        assert!(fishron
            .pending_spawns
            .iter()
            .any(|(id, _, _)| id.0 == PROJ_CTHULHUNADO.0));

        // Phase 3 (Expert/Master <= 15% HP): dark fog + semi-invisible + teleport 1->2->3 dash cycle
        fishron.pending_spawns.clear();
        fishron.hp = (fishron.max_hp as f32 * 0.14) as i32;
        assert_eq!(
            fishron_combat_phase(fishron.hp, fishron.max_hp, fishron.game_mode),
            DukeFishronPhase::Phase3
        );
        let mut observed_groups = Vec::new();
        let mut teleports = 0usize;
        for _ in 0..170 {
            let prev_pos = fishron.body.position.0;
            fishron.update_duke_fishron_ai(player, true, &world);
            if fishron.body.position.0.distance(prev_pos) > 100.0 {
                teleports += 1;
            }
            let group = fishron.ai_state[1] as u32;
            if observed_groups.last().copied() != Some(group) && (1..=3).contains(&group) {
                observed_groups.push(group);
            }
        }
        assert!(fishron.enraged_fog, "Phase 3 must enable dark fog");
        assert_eq!(fishron.defense, 0);
        assert!(fishron.tint[3] < 0.5, "Phase 3 must be semi-invisible");
        assert!(teleports >= 2, "Phase 3 must teleport behind player");
        assert!(
            observed_groups.windows(3).any(|w| w == [1, 2, 3]),
            "Phase 3 must execute 1 -> 2 -> 3 dash cycle, got {observed_groups:?}"
        );

        // Leaving Ocean biome enrages Duke Fishron
        fishron.update_duke_fishron_ai(player, false, &world);
        assert_eq!(fishron.defense, 100);
        assert_eq!(fishron.damage, 250);
    }
}
