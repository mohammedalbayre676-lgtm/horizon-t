//! NPC and monster entity representations, authentic Terraria AI, and combat stats.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, TilePos, WorldPos};
use terraria_items::prelude::Item;
use terraria_physics::prelude::PhysicsBody;
use terraria_world::prelude::{TileRegistry, WorldMap};

pub use crate::town_npc::*;

/// Canonical Terraria 1.4.5.0 `NPCAIStyleID` behavior families covering all 125 distinct
/// active AI styles (`0..=127`) with zero blind fallback for valid Terraria styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NpcAiStyleFamily {
    /// Passive / stationary objects, turrets, pillars, eggs, and target dummies.
    PassiveStationary,
    /// Slime hopping AI with water buoyancy and chase (`1`, `15`, `121`).
    Slime,
    /// Flying eye / curved aerial pursuit / swoop & bounce AI (`2`, `5`, `10`, `22`, `23`, `44`, `50`, `56`, `71`, `74`, `82`, `85`, `86`, `90`, `91`, `95`, `96`, `99`, `100`, `101`, `122`).
    FlyingEye,
    /// Grounded fighter AI with obstacle jumps and charger bursts (`3`, `19`, `26`, `38`, `41`, `57`, `61`, `83`, `103`).
    Fighter,
    /// Boss eye / hover & periodic phase-dash AI (`4`, `11`, `27`, `28`, `30`..=`36`, `43`, `45`..=`49`, `51`, `54`, `55`, `58`..=`60`, `69`, `75`..=`81`, `84`, `97`, `102`, `117`, `120`, `123`).
    BossHover,
    /// Burrowing / serpentine sine-wave worm AI (`6`, `37`).
    Worm,
    /// Peaceful Town NPC wandering and night indoor-homing AI (`7`).
    TownNpc,
    /// Ranged spellcaster keeping distance with periodic teleport & bolt cadence (`8`, `9`).
    Caster,
    /// Plant / tethered limb anchored lunge, orbit, and retract AI (`12`, `13`, `20`, `21`, `29`, `52`, `53`).
    PlantTethered,
    /// Erratic swooping wingbeat bat / hornet / perch-swoop AI (`14`, `17`, `62`, `63`).
    Bat,
    /// Aquatic swimming glide and rhythmic jellyfish pulse AI (`16`, `18`, `116`, `118`).
    Swimming,
    /// Ambush mimics, shell-spinning tortoises, Lost Girl, and wall-crawling spiders (`25`, `39`, `40`, `42`, `87`, `126`).
    SpiderWallClimber,
    /// Passive critter wander, butterfly/bird flutter, worm flee, and snail crawl (`24`, `64`..=`68`, `112`, `115`, `127`).
    Critter,
    /// Old One's Army lane marchers, aerial strafers, Mothron, and Pirate Ship (`88`, `93`, `104`, `107`..=`111`).
    InvasionLane,
    /// Fallback strictly for non-canonical / out-of-range `NPCAIStyleID` values outside `0..=127`.
    Generic,
}

/// Classifies every canonical Terraria 1.4.5.0 `NPCAIStyleID` (`0..=127`, covering all
/// 125 distinct active catalog styles plus the 3 reserved slots) into its authentic
/// [`NpcAiStyleFamily`] without blind fallback.
#[inline]
pub const fn classify_all_npc_ai_style(ai_style: i16) -> NpcAiStyleFamily {
    match ai_style {
        0 | 70 | 72 | 73 | 89 | 92 | 94 | 98 | 105 | 106 | 113 | 114 | 119 | 124 | 125 => {
            NpcAiStyleFamily::PassiveStationary
        }
        1 | 15 | 121 => NpcAiStyleFamily::Slime,
        2 | 5 | 10 | 22 | 23 | 44 | 50 | 56 | 71 | 74 | 82 | 85 | 86 | 90 | 91 | 95 | 96 | 99
        | 100 | 101 | 122 => NpcAiStyleFamily::FlyingEye,
        3 | 19 | 26 | 38 | 41 | 57 | 61 | 83 | 103 => NpcAiStyleFamily::Fighter,
        4 | 11 | 27 | 28 | 30 | 31 | 32 | 33 | 34 | 35 | 36 | 43 | 45 | 46 | 47 | 48 | 49 | 51
        | 54 | 55 | 58 | 59 | 60 | 69 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 84 | 97 | 102 | 117
        | 120 | 123 => NpcAiStyleFamily::BossHover,
        6 | 37 => NpcAiStyleFamily::Worm,
        7 => NpcAiStyleFamily::TownNpc,
        8 | 9 => NpcAiStyleFamily::Caster,
        12 | 13 | 20 | 21 | 29 | 52 | 53 => NpcAiStyleFamily::PlantTethered,
        14 | 17 | 62 | 63 => NpcAiStyleFamily::Bat,
        16 | 18 | 116 | 118 => NpcAiStyleFamily::Swimming,
        25 | 39 | 40 | 42 | 87 | 126 => NpcAiStyleFamily::SpiderWallClimber,
        24 | 64 | 65 | 66 | 67 | 68 | 112 | 115 | 127 => NpcAiStyleFamily::Critter,
        88 | 93 | 104 | 107 | 108 | 109 | 110 | 111 => NpcAiStyleFamily::InvasionLane,
        _ => NpcAiStyleFamily::Generic,
    }
}

impl NpcAiStyleFamily {
    /// Classifies a canonical Terraria `NPCAIStyleID` into its authentic behavior family.
    #[inline]
    pub const fn from_ai_style(ai_style: i16) -> Self {
        classify_all_npc_ai_style(ai_style)
    }
}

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
    #[serde(default)]
    pub variant_net_id: Option<NpcId>,
    #[serde(default = "default_visual_scale")]
    pub visual_scale: f32,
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
    pub pending_item_drops: Vec<(Item, WorldPos)>,
    #[serde(skip)]
    pub pending_roars: Vec<WorldPos>,
    #[serde(default)]
    pub leader_pos: Option<WorldPos>,
    #[serde(default)]
    pub town_npc: bool,
    #[serde(default)]
    pub home_tile: Option<TilePos>,
    #[serde(default)]
    pub homeless: bool,
    #[serde(default)]
    pub homeless_despawn: bool,
    #[serde(default)]
    pub crimson: bool,
    #[serde(default)]
    pub talk_target: Option<EntityId>,
    #[serde(default)]
    pub predecessor: Option<EntityId>,
    #[serde(default)]
    pub successor: Option<EntityId>,
    #[serde(default)]
    pub encounter: Option<EntityId>,
    #[serde(default)]
    pub encounter_max_hp: i32,
    #[serde(default)]
    pub no_tile_collide: bool,
    /// Canonical Terraria `NPCAIStyleID` populated for catalog-spawned NPCs.
    #[serde(default)]
    pub ai_style: i16,
    /// Base copper coin drop value populated from the NPC catalog.
    #[serde(default)]
    pub coin_value: f32,
    /// Exact base copper coin drop value populated from the NPC behavior catalog.
    #[serde(default)]
    pub coin_value_copper: u32,
    /// Whether this NPC ignores gravity (`noGravity`).
    #[serde(default)]
    pub no_gravity: bool,
    /// Whether this NPC is immune to lava damage (`lavaImmune`).
    #[serde(default)]
    pub lava_immune: bool,
    /// Whether this NPC is immune to trap damage (`trapImmune`).
    #[serde(default)]
    pub trap_immune: bool,
    #[serde(default)]
    pub dont_take_damage: bool,
    #[serde(default)]
    pub mirage_positions: Vec<WorldPos>,
    #[serde(default)]
    pub game_mode: u8,
    #[serde(default)]
    pub for_the_worthy: bool,
    #[serde(default)]
    pub worthy_spitter: bool,
    #[serde(default)]
    pub worthy_encounter_bonus: bool,
    #[serde(default)]
    pub spit_ticks: u32,
    #[serde(default = "default_visual_scale")]
    pub applied_difficulty_factor: f32,
    #[serde(default)]
    pub skyblock_flight: bool,
    #[serde(default)]
    pub constant_world: bool,
    #[serde(default)]
    pub remix_world: bool,
    #[serde(default)]
    pub hard_mode: bool,
    #[serde(default)]
    pub tentacle_spikes: [u16; 5],
    #[serde(default)]
    pub on_fire_ticks: u32,
    #[serde(default)]
    pub on_fire_damage_count: u8,
    #[serde(default)]
    pub tentacle_dot_count: u16,
    #[serde(default = "default_world_surface")]
    pub world_surface: f32,
    #[serde(default)]
    pub confused_ticks: u32,
    /// Active debuff timers `(buff_id, remaining_ticks)` respecting `DebuffImmunitySets`.
    #[serde(default)]
    pub active_debuffs: Vec<(u16, u32)>,
    #[serde(default)]
    pub biome_escape_ticks: u32,
    #[serde(default)]
    pub shared_life: Option<EntityId>,
    #[serde(default)]
    pub shared_health_base: i32,
    #[serde(skip)]
    pub shared_damage_pending: i32,
    #[serde(skip)]
    pub loot_generated: bool,
    #[serde(default)]
    pub despawned_without_loot: bool,
    /// Empress of Light daytime lethal enrage state.
    #[serde(default)]
    pub is_daytime_enraged: bool,
    /// Empress of Light: `true` if 100% of damage dealt was during daytime (guarantees Terraprisma).
    #[serde(default)]
    pub took_100_percent_daytime_damage: bool,
    /// Empress of Light: tracks whether any damage was dealt during nighttime.
    #[serde(default)]
    pub took_nighttime_damage: bool,
    /// Duke Fishron Phase 3 Expert/Master dark fog overlay flag.
    #[serde(default)]
    pub enraged_fog: bool,
    /// Current vertical spritesheet frame index (`0..npc_sprite_frame_count(npc_type)`).
    #[serde(default)]
    pub anim_frame: u8,
    /// Internal animation tick counter used by [`Self::step_sprite_animation`].
    #[serde(default)]
    pub anim_counter: u8,
}

impl Npc {
    pub fn new(id: EntityId, npc_type: NpcId, pos: WorldPos, size: Vec2) -> Self {
        let beh = i16::try_from(npc_type.0)
            .ok()
            .and_then(crate::npc_behavior_catalog::lookup_npc_behavior);
        let resolved_size = Vec2::new(
            if size.x > 0.0 {
                size.x
            } else {
                beh.filter(|b| b.width > 0)
                    .map_or(18.0, |b| f32::from(b.width))
            },
            if size.y > 0.0 {
                size.y
            } else {
                beh.filter(|b| b.height > 0)
                    .map_or(40.0, |b| f32::from(b.height))
            },
        );
        let knockback_resist =
            beh.map_or(0.0, |b| (1.0 - b.knockback_resist_f32()).clamp(0.0, 1.0));
        let coin_value_copper = beh.map_or(0, |b| b.value_copper);
        Self {
            id,
            npc_type,
            name: "NPC".to_string(),
            hp: 20,
            max_hp: 20,
            defense: 0,
            damage: 10,
            knockback_resist,
            direction: Direction::Left,
            body: PhysicsBody::new(pos, resolved_size),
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
            pending_item_drops: Vec::new(),
            pending_roars: Vec::new(),
            leader_pos: None,
            town_npc: false,
            home_tile: None,
            homeless: true,
            homeless_despawn: false,
            crimson: false,
            talk_target: None,
            predecessor: None,
            successor: None,
            encounter: None,
            encounter_max_hp: 0,
            no_tile_collide: beh.is_some_and(|b| b.no_tile_collide()),
            ai_style: 0,
            coin_value: coin_value_copper as f32,
            coin_value_copper,
            no_gravity: beh.is_some_and(|b| b.no_gravity()),
            lava_immune: beh.is_some_and(|b| b.lava_immune()),
            trap_immune: beh.is_some_and(|b| b.trap_immune()),
            dont_take_damage: false,
            mirage_positions: Vec::new(),
            game_mode: 0,
            world_surface: 250.0,
            confused_ticks: 0,
            active_debuffs: Vec::new(),
            biome_escape_ticks: 0,
            shared_life: None,
            shared_health_base: 0,
            shared_damage_pending: 0,
            loot_generated: false,
            despawned_without_loot: false,
            is_daytime_enraged: false,
            took_100_percent_daytime_damage: false,
            took_nighttime_damage: false,
            enraged_fog: false,
            variant_net_id: None,
            visual_scale: 1.0,
            for_the_worthy: false,
            worthy_spitter: false,
            worthy_encounter_bonus: false,
            spit_ticks: 0,
            applied_difficulty_factor: 1.0,
            skyblock_flight: false,
            constant_world: false,
            remix_world: false,
            hard_mode: false,
            tentacle_spikes: [0; 5],
            on_fire_ticks: 0,
            on_fire_damage_count: 0,
            tentacle_dot_count: 0,
            anim_frame: 0,
            anim_counter: 0,
        }
    }

    /// Constructs any of the 761 canonical Terraria 1.4.5.0 NPCs directly from
    /// [`crate::npc_catalog::NPC_CATALOG`] and [`crate::npc_behavior_catalog::NPC_BEHAVIOR_CATALOG`],
    /// populating exact stats, hitbox dimensions, `ai_style`, coin value, and movement/affinity flags.
    pub fn from_catalog(id: EntityId, npc_type: i16, pos: WorldPos) -> Option<Self> {
        let row = crate::npc_catalog::lookup_catalog_npc(npc_type)?;
        let beh = crate::npc_behavior_catalog::lookup_npc_behavior(row.id);
        let width = beh
            .filter(|b| b.width > 0)
            .map_or(row.width, |b| b.width)
            .max(1);
        let height = beh
            .filter(|b| b.height > 0)
            .map_or(row.height, |b| b.height)
            .max(1);
        let size = Vec2::new(f32::from(width), f32::from(height));
        let mut npc = Self::new(id, NpcId(i32::from(row.id)), pos, size);
        if row.id < 0 {
            npc.variant_net_id = Some(NpcId(i32::from(row.id)));
        }
        npc.name = row.name.to_string();
        npc.max_hp = row.life_max.max(1);
        npc.hp = npc.max_hp;
        npc.damage = row.damage.max(0);
        npc.defense = i32::from(row.defense);
        npc.knockback_resist = if let Some(b) = beh {
            (1.0 - b.knockback_resist_f32()).clamp(0.0, 1.0)
        } else if row.knockback_resist.is_finite() {
            row.knockback_resist.clamp(0.0, 1.0)
        } else {
            0.0
        };
        npc.ai_style = row.ai_style;
        npc.coin_value_copper = beh.map_or_else(
            || {
                if row.value.is_finite() {
                    row.value.max(0.0) as u32
                } else {
                    0
                }
            },
            |b| b.value_copper,
        );
        npc.coin_value = if let Some(b) = beh {
            b.value_copper as f32
        } else if row.value.is_finite() {
            row.value.max(0.0)
        } else {
            0.0
        };
        npc.no_gravity = beh.map_or_else(|| row.no_gravity(), |b| b.no_gravity());
        npc.no_tile_collide = beh.map_or_else(|| row.no_tile_collide(), |b| b.no_tile_collide());
        npc.lava_immune = beh.map_or_else(|| row.lava_immune(), |b| b.lava_immune());
        npc.trap_immune = beh.is_some_and(|b| b.trap_immune());
        npc.boss = beh.map_or_else(|| row.boss(), |b| b.is_boss());
        npc.friendly = beh.map_or_else(|| row.friendly(), |b| b.is_friendly());
        npc.town_npc = beh.map_or_else(|| row.town_npc(), |b| b.is_town_npc());
        if npc.no_gravity {
            npc.body.gravity = 0.0;
        }
        Some(npc)
    }

    /// Returns the canonical Terraria `SoundID.NPCHit{n}` style (`1..=57`, `1` fallback).
    #[inline]
    pub fn hit_sound_style(&self) -> u8 {
        i16::try_from(self.npc_type.0)
            .map(crate::npc_behavior_catalog::npc_hit_sound_style)
            .unwrap_or(1)
    }

    /// Returns the canonical Terraria `SoundID.NPCDeath{n}` style (`1..=68`, `1` fallback).
    #[inline]
    pub fn death_sound_style(&self) -> u8 {
        i16::try_from(self.npc_type.0)
            .map(crate::npc_behavior_catalog::npc_death_sound_style)
            .unwrap_or(1)
    }

    /// Returns `true` if this NPC is immune to lava burn damage.
    #[inline]
    pub fn is_lava_immune(&self) -> bool {
        self.lava_immune
            || i16::try_from(self.npc_type.0)
                .ok()
                .and_then(crate::npc_behavior_catalog::lookup_npc_behavior)
                .is_some_and(|b| b.lava_immune())
    }

    /// Returns `true` if this NPC is immune to `buff_id` according to Terraria 1.4.5.0
    /// `NPCID.Sets.DebuffImmunitySets`.
    #[inline]
    pub fn is_immune_to_debuff(&self, buff_id: u16) -> bool {
        i16::try_from(self.npc_type.0)
            .map(|id| crate::npc_behavior_catalog::npc_is_buff_immune(id, buff_id))
            .unwrap_or(false)
    }

    /// Attempts to inflict `buff_id` on this NPC for `ticks` simulation ticks.
    ///
    /// Returns `false` without applying the debuff if the NPC is inactive, `ticks == 0`,
    /// or [`Self::is_immune_to_debuff`] returns `true` (or `buff_id == 31` on a boss).
    pub fn apply_debuff(&mut self, buff_id: u16, ticks: u32) -> bool {
        if !self.active || ticks == 0 || self.is_immune_to_debuff(buff_id) {
            return false;
        }
        if buff_id == 31 && self.boss {
            return false;
        }
        match buff_id {
            24 => self.on_fire_ticks = self.on_fire_ticks.max(ticks),
            31 => self.confused_ticks = self.confused_ticks.max(ticks),
            _ => {}
        }
        self.record_debuff_ticks(buff_id, ticks);
        true
    }

    /// Terraria-style alias for [`Self::apply_debuff`].
    #[inline]
    pub fn add_buff(&mut self, buff_id: u16, ticks: u32) -> bool {
        self.apply_debuff(buff_id, ticks)
    }

    /// Attempts to inflict `Confused` (`BuffID 31`) for `ticks` ticks, respecting immunity.
    #[inline]
    pub fn apply_confused(&mut self, ticks: u32) -> bool {
        self.apply_debuff(31, ticks)
    }

    /// Returns remaining ticks for `buff_id` (`0` if not active).
    pub fn debuff_ticks(&self, buff_id: u16) -> u32 {
        let tracked = self
            .active_debuffs
            .iter()
            .find_map(|&(id, t)| (id == buff_id).then_some(t))
            .unwrap_or(0);
        match buff_id {
            24 => tracked.max(self.on_fire_ticks),
            31 => tracked.max(self.confused_ticks),
            _ => tracked,
        }
    }

    /// Returns `true` if `buff_id` is currently active on this NPC.
    #[inline]
    pub fn has_debuff(&self, buff_id: u16) -> bool {
        self.debuff_ticks(buff_id) > 0
    }

    pub(crate) fn record_debuff_ticks(&mut self, buff_id: u16, ticks: u32) {
        if let Some((_, existing)) = self
            .active_debuffs
            .iter_mut()
            .find(|(id, _)| *id == buff_id)
        {
            *existing = (*existing).max(ticks);
        } else {
            self.active_debuffs.push((buff_id, ticks));
        }
    }

    pub(crate) fn tick_active_debuffs(&mut self) {
        for (_, ticks) in &mut self.active_debuffs {
            *ticks = ticks.saturating_sub(1);
        }
        self.active_debuffs.retain(|&(_, ticks)| ticks > 0);
    }

    /// Advances the vertical spritesheet frame (`anim_frame`) modulo
    /// [`crate::sprite_frames::npc_sprite_frame_count`] using archetype-aware cadence:
    /// - Slimes: 2-frame hop/idle cadence (stretched hop frame airborne, squish pulse grounded).
    /// - Town NPCs & Fighters: idle frame `0` when stationary on ground, faster cycle when moving or airborne.
    /// - Flyers & Bosses: continuous smooth wing/hover loop scaling faster with velocity.
    /// - Other multi-frame NPCs: motion-scaled cyclic frame progression.
    pub fn step_sprite_animation(&mut self) {
        let sprite_id = i16::try_from(self.npc_type.0).unwrap_or(0);
        let frame_count = crate::sprite_frames::npc_sprite_frame_count(sprite_id);
        if frame_count <= 1 {
            self.anim_frame = 0;
            self.anim_counter = 0;
            return;
        }

        let effective_style = if self.ai_style != 0 {
            self.ai_style
        } else {
            i16::try_from(self.npc_type.0)
                .ok()
                .and_then(crate::npc_catalog::lookup_catalog_npc)
                .map_or(0, |row| row.ai_style)
        };
        let family = NpcAiStyleFamily::from_ai_style(effective_style);
        let abs_vx = self.body.velocity.x.abs();
        let speed_sq = self.body.velocity.length_squared();
        let airborne = !self.body.on_ground;

        // 1. Slimes (2-frame hop/idle, or fast cycle for multi-frame slime variants)
        if matches!(family, NpcAiStyleFamily::Slime) && !self.boss {
            if airborne {
                if frame_count <= 2 {
                    self.anim_frame = 1;
                    self.anim_counter = 0;
                    return;
                }
                self.anim_counter = self.anim_counter.saturating_add(1);
                if self.anim_counter >= 4 {
                    self.anim_counter = 0;
                    self.anim_frame = (self.anim_frame + 1) % frame_count;
                } else {
                    self.anim_frame %= frame_count;
                }
            } else {
                let period = if abs_vx > 0.25 { 5 } else { 10 };
                self.anim_counter = self.anim_counter.saturating_add(1);
                if self.anim_counter >= period {
                    self.anim_counter = 0;
                    self.anim_frame = (self.anim_frame + 1) % frame_count;
                } else {
                    self.anim_frame %= frame_count;
                }
            }
            return;
        }

        // 2. Town NPCs & Grounded Fighters: idle frame 0 when stationary on ground
        if self.town_npc
            || matches!(
                family,
                NpcAiStyleFamily::TownNpc
                    | NpcAiStyleFamily::Fighter
                    | NpcAiStyleFamily::InvasionLane
            )
        {
            if !airborne && abs_vx < 0.15 {
                self.anim_frame = 0;
                self.anim_counter = 0;
                return;
            }
            let period = if airborne || abs_vx > 2.2 {
                4
            } else if abs_vx > 1.0 {
                6
            } else {
                8
            };
            self.anim_counter = self.anim_counter.saturating_add(1);
            if self.anim_counter >= period {
                self.anim_counter = 0;
                self.anim_frame = (self.anim_frame + 1) % frame_count;
            } else {
                self.anim_frame %= frame_count;
            }
            return;
        }

        // 3. Flyers, Swimmers, & Bosses: continuous smooth wing/hover loop
        if self.boss
            || self.no_gravity
            || matches!(
                family,
                NpcAiStyleFamily::FlyingEye
                    | NpcAiStyleFamily::BossHover
                    | NpcAiStyleFamily::Bat
                    | NpcAiStyleFamily::Swimming
            )
        {
            let period = if speed_sq > 9.0 {
                4
            } else if speed_sq > 1.0 {
                5
            } else {
                6
            };
            self.anim_counter = self.anim_counter.saturating_add(1);
            if self.anim_counter >= period {
                self.anim_counter = 0;
                self.anim_frame = (self.anim_frame + 1) % frame_count;
            } else {
                self.anim_frame %= frame_count;
            }
            return;
        }

        // 4. All other multi-frame NPCs (Critters, Casters, Spiders, Worms, Plants)
        let period = if airborne || speed_sq > 2.25 {
            4
        } else if speed_sq > 0.04 {
            6
        } else {
            10
        };
        self.anim_counter = self.anim_counter.saturating_add(1);
        if self.anim_counter >= period {
            self.anim_counter = 0;
            self.anim_frame = (self.anim_frame + 1) % frame_count;
        } else {
            self.anim_frame %= frame_count;
        }
    }

    /// Returns `true` if this `NPCID` is driven by a bespoke Milestone 11/15 AI dispatcher
    /// inside [`crate::manager::EntityManager`], so generic catalog fallback AI must not
    /// overwrite its `ai_state` or velocity beforehand.
    #[inline]
    fn has_bespoke_manager_ai(npc_type: i32) -> bool {
        matches!(
            npc_type,
            // M11 bosses, Jungle, Blood Moon, Goblin Army, Wall of Flesh, Underworld
            50 | 535
                | 222
                | 210
                | 211
                | 668
                | 42
                | 43
                | 56
                | 51
                | 52
                | 58
                | 219
                | 204
                | 489
                | 490
                | 53
                | 536
                | 47
                | 464
                | 57
                | 465
                | 586
                | 587
                | 26
                | 27
                | 28
                | 29
                | 30
                | 111
                | 73
                | 113
                | 114
                | 115
                | 116
                | 117..=119
                | 24
                | 25
                | 59
                | 60
                | 62
                | 66
                // M15 Hardmode & Endgame bosses, Wyvern, Harpy, Mimics, Pillars
                | 125
                | 126
                | 134..=136
                | 139
                | 127..=131
                | 262..=265
                | 245..=249
                | 370
                | 372
                | 439
                | 440
                | 454
                | 396..=400
                | 657
                | 658
                | 87..=92
                | 48
                | 85
                | 473..=475
                | 636
                | 517
                | 422
                | 507
                | 493
        )
    }

    /// Steps generic Terraria `NPCAIStyleID` fallback AI for any catalog-spawned NPC.
    pub fn step_catalog_ai_style(
        &mut self,
        player_pos: WorldPos,
        is_daytime: bool,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        let effective_style = if self.ai_style != 0 {
            self.ai_style
        } else {
            i16::try_from(self.npc_type.0)
                .ok()
                .and_then(crate::npc_catalog::lookup_catalog_npc)
                .map_or(0, |row| row.ai_style)
        };
        let family = NpcAiStyleFamily::from_ai_style(effective_style);
        let target_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_target = target_center - my_center;
        let dx = to_target.x;

        match family {
            NpcAiStyleFamily::PassiveStationary => {
                self.ai_state[0] += 1.0;
                if matches!(effective_style, 70 | 94 | 113) {
                    // Lunar Pillars, Windy Balloon, Detonating Bubble: buoyant hover bob
                    self.body.gravity = 0.0;
                    self.body.velocity.x *= 0.85;
                    self.body.velocity.y = (self.ai_state[0] * 0.05).sin() * 0.35;
                } else if effective_style == 0 && !self.friendly && self.damage > 0 {
                    // Hostile variant NetIDs with default ai_style 0 retain basic pursuit
                    let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                    self.direction = if dir > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                    if self.no_gravity || self.body.gravity == 0.0 {
                        self.body.gravity = 0.0;
                        if to_target.length_squared() > 1e-4 {
                            let desired = to_target.normalize() * 2.4;
                            self.body.velocity =
                                self.body.velocity.lerp(desired, 0.08).clamp_length_max(2.8);
                        }
                    } else {
                        self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * 1.2) * 0.2;
                        if self.body.on_ground
                            && (self.body.against_wall_left || self.body.against_wall_right)
                        {
                            self.body.velocity.y = -5.0;
                        }
                    }
                } else {
                    // Target Dummy (92), Eternia Crystal (105), Portal (106), Turret (73),
                    // Mothron Egg (89), Force Bubble (72), Dandelion (119), Bound Slime (125)
                    self.body.velocity.x *= 0.5;
                    if self.no_gravity || self.body.gravity == 0.0 {
                        self.body.gravity = 0.0;
                        self.body.velocity.y *= 0.5;
                    }
                }
            }
            NpcAiStyleFamily::Slime => {
                self.direction = if dx >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                let in_liquid = world
                    .get_tile(WorldPos(my_center).to_tile_pos())
                    .is_some_and(|t| t.liquid().1 > 0);
                if effective_style == 121 && self.hp * 2 < self.max_hp.max(1) {
                    // Queen Slime Phase 2: winged aerial pursuit & periodic slam
                    self.body.gravity = 0.0;
                    self.ai_state[0] += 1.0;
                    let hover_goal = target_center + Vec2::new(0.0, -140.0);
                    let to_hover = hover_goal - my_center;
                    if self.ai_state[0] < 90.0 {
                        let desired = to_hover.clamp_length_max(5.5);
                        self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                    } else if self.ai_state[0] < 120.0 {
                        self.body.velocity.x *= 0.90;
                        self.body.velocity.y = 8.5;
                    } else {
                        self.ai_state[0] = 0.0;
                    }
                } else if in_liquid {
                    // Authentic Terraria slime water buoyancy: float to surface and paddle toward player
                    let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                    self.body.velocity.y = (self.body.velocity.y - 0.35).max(-3.0);
                    self.body.velocity.x = self.body.velocity.x * 0.88 + (dir * 2.0) * 0.12;
                    self.animation_frame = 1;
                } else if self.body.on_ground {
                    self.body.velocity.x *= 0.80;
                    self.ai_state[0] += 1.0;
                    if self.ai_state[0] < 30.0 {
                        self.animation_frame = 0;
                    } else if self.ai_state[0] < 45.0 {
                        self.animation_frame = 1;
                    } else {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        self.ai_state[1] += 1.0;
                        let big_hop =
                            effective_style == 15 || (self.ai_state[1] as u32).is_multiple_of(4);
                        self.body.velocity.y = if big_hop { -8.0 } else { -6.0 };
                        self.body.velocity.x = dir * if big_hop { 3.0 } else { 2.2 };
                        self.animation_frame = 1;
                        self.ai_state[0] = 0.0;
                    }
                } else {
                    self.animation_frame = 1;
                }
            }
            NpcAiStyleFamily::FlyingEye => {
                self.body.gravity = 0.0;
                self.ai_state[0] += 1.0;
                if effective_style == 23 {
                    // Enchanted Sword / Cursed Hammer / Crimson Axe: spin telegraph then rapid dash
                    let phase = (self.ai_state[0] as u32) % 120;
                    if phase < 50 {
                        self.body.velocity *= 0.88;
                        self.rotation += 0.32;
                    } else {
                        if phase == 50 && to_target.length_squared() > 1e-4 {
                            self.body.velocity = to_target.normalize() * 7.2;
                        }
                        if self.body.velocity.length_squared() > 1e-4 {
                            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        }
                    }
                } else {
                    // Curved aerial pursuit with sinusoidal swoop & wall bounce
                    let base_speed = if effective_style == 74 { 5.2 } else { 3.8 };
                    if to_target.length_squared() > 1e-4 {
                        let dir = to_target.normalize();
                        let perp = Vec2::new(-dir.y, dir.x);
                        let swoop = (self.ai_state[0] * 0.09).sin() * 0.75;
                        let desired = dir * base_speed + perp * swoop;
                        self.body.velocity = self.body.velocity.lerp(desired, 0.08);
                    }
                    if self.body.against_wall_left || self.body.against_wall_right {
                        self.body.velocity.x = -self.body.velocity.x * 0.85;
                    }
                    self.body.velocity = self.body.velocity.clamp_length_max(base_speed + 0.8);
                    if self.body.velocity.length_squared() > 1e-4 {
                        self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                    }
                }
                self.direction = if self.body.velocity.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
            }
            NpcAiStyleFamily::Fighter => {
                let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                match effective_style {
                    19 => {
                        // Antlion: rooted sand turret that faces target and tracks spit cadence
                        self.body.velocity.x *= 0.5;
                        self.ai_state[1] += 1.0;
                        if self.ai_state[1] >= 120.0 {
                            self.ai_state[1] = 0.0;
                            self.ai_state[2] += 1.0;
                        }
                    }
                    26 => {
                        // Unicorn / Wolf / Headless Horseman / Hellhound: accelerating charger burst
                        self.ai_state[0] += 1.0;
                        let charge_speed = (2.4 + (self.ai_state[0] * 0.05).min(2.6)).min(5.0);
                        let target_vx = dir * charge_speed;
                        self.body.velocity.x = self.body.velocity.x * 0.88 + target_vx * 0.12;
                        if self.body.on_ground
                            && (self.body.against_wall_left
                                || self.body.against_wall_right
                                || (to_target.y < -36.0 && dx.abs() < 160.0))
                        {
                            self.body.velocity.y = -6.8;
                        }
                    }
                    41 => {
                        // Herpling / Derpling: high-leaping aggressive ground jumper
                        let target_vx = dir * 2.4;
                        self.body.velocity.x = self.body.velocity.x * 0.82 + target_vx * 0.18;
                        self.ai_state[0] += 1.0;
                        if self.body.on_ground
                            && (self.body.against_wall_left
                                || self.body.against_wall_right
                                || self.ai_state[0] >= 55.0)
                        {
                            self.body.velocity.y = -7.2;
                            self.body.velocity.x = dir * 3.4;
                            self.ai_state[0] = 0.0;
                        }
                    }
                    _ => {
                        // Standard Fighter (3, 38, 57, 61, 83, 103)
                        let walk_speed = if effective_style == 103 { 3.2 } else { 1.6 };
                        let target_vx = dir * walk_speed;
                        self.body.velocity.x = self.body.velocity.x * 0.8 + target_vx * 0.2;
                        if self.body.on_ground
                            && (self.body.against_wall_left || self.body.against_wall_right)
                        {
                            self.body.velocity.y = -5.6;
                        }
                    }
                }
                if self.body.on_ground && self.body.velocity.x.abs() > 0.2 {
                    self.frame_timer += 1;
                    if self.frame_timer >= 7 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 3;
                    }
                }
            }
            NpcAiStyleFamily::BossHover => {
                self.body.gravity = 0.0;
                self.ai_state[0] += 1.0;
                let enraged = self.hp * 2 < self.max_hp.max(1);
                if effective_style == 49 {
                    // Angry Nimbus: tracks directly above the player and ticks rain cadence
                    let above = target_center + Vec2::new(0.0, -160.0);
                    let to_above = above - my_center;
                    let desired = to_above.clamp_length_max(3.6);
                    self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                    self.ai_state[1] += 1.0;
                } else {
                    // Phase hover positioning -> periodic rapid dash
                    let cycle = if enraged { 140.0 } else { 180.0 };
                    let dash_start = if enraged { 95.0 } else { 130.0 };
                    let t = self.ai_state[0] % cycle;
                    if t < dash_start {
                        let side = if ((self.ai_state[0] / cycle) as u32).is_multiple_of(2) {
                            1.0
                        } else {
                            -1.0
                        };
                        let hover_pos = target_center + Vec2::new(side * 150.0, -120.0);
                        let desired = (hover_pos - my_center).clamp_length_max(5.0);
                        self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                        self.ai_state[1] = 0.0;
                    } else {
                        if self.ai_state[1] == 0.0 && to_target.length_squared() > 1e-4 {
                            let dash_speed = if enraged { 9.2 } else { 7.4 };
                            self.body.velocity = to_target.normalize() * dash_speed;
                            self.ai_state[1] = 1.0;
                        } else {
                            self.body.velocity *= 0.985;
                        }
                    }
                }
                self.direction = if self.body.velocity.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                if self.body.velocity.length_squared() > 1e-4 {
                    self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                }
            }
            NpcAiStyleFamily::Worm => {
                self.body.gravity = 0.0;
                self.ai_state[0] += 1.0;
                let dir = if to_target.length_squared() > 1e-4 {
                    to_target.normalize()
                } else {
                    Vec2::X
                };
                let perp = Vec2::new(-dir.y, dir.x);
                let wave = (self.ai_state[0] * 0.14).sin() * 1.4;
                let speed = if effective_style == 37 { 5.4 } else { 4.2 };
                let desired = dir * speed + perp * wave;
                self.body.velocity = self
                    .body
                    .velocity
                    .lerp(desired, 0.12)
                    .clamp_length_max(speed + 1.0);
                if self.body.velocity.length_squared() > 1e-4 {
                    self.rotation = self.body.velocity.y.atan2(self.body.velocity.x)
                        + std::f32::consts::FRAC_PI_2;
                }
            }
            NpcAiStyleFamily::TownNpc => {
                self.update_town_npc_ai(player_pos, is_daytime, world, registry);
            }
            NpcAiStyleFamily::Caster => {
                self.direction = if dx >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                if effective_style == 9 {
                    // Burning Sphere / Chaos Ball / Water Sphere / Vile Spit: drifting orb
                    self.body.gravity = 0.0;
                    if to_target.length_squared() > 1e-4 {
                        let desired = to_target.normalize() * 3.2;
                        self.body.velocity =
                            self.body.velocity.lerp(desired, 0.06).clamp_length_max(3.6);
                    }
                    self.rotation += 0.18;
                } else {
                    let dist = to_target.length();
                    if dist < 140.0 {
                        let away = if dx >= 0.0 { -0.8 } else { 0.8 };
                        self.body.velocity.x = self.body.velocity.x * 0.8 + away * 0.2;
                    } else if dist > 320.0 {
                        let toward = if dx >= 0.0 { 1.0 } else { -1.0 };
                        self.body.velocity.x = self.body.velocity.x * 0.8 + toward * 0.2;
                    } else {
                        self.body.velocity.x *= 0.8;
                    }
                    self.ai_state[1] += 1.0;
                    if self.ai_state[1] >= 180.0 {
                        self.ai_state[1] = 0.0;
                        self.ai_state[2] += 1.0;
                        // Periodic caster teleport every 3 bolt cycles while staying inside world bounds
                        if (self.ai_state[2] as u32).is_multiple_of(3) {
                            let side = if (self.ai_state[2] as u32 / 3).is_multiple_of(2) {
                                1.0
                            } else {
                                -1.0
                            };
                            let max_x =
                                (world.width_tiles as f32 * 16.0 - self.body.size.x).max(0.0);
                            let max_y =
                                (world.height_tiles as f32 * 16.0 - self.body.size.y).max(0.0);
                            let target_pos = Vec2::new(
                                (target_center.x + side * 192.0).clamp(16.0, max_x.max(16.0)),
                                self.body.position.y().clamp(16.0, max_y.max(16.0)),
                            );
                            self.body.position = WorldPos(target_pos);
                            self.body.velocity = Vec2::ZERO;
                        }
                    }
                }
            }
            NpcAiStyleFamily::PlantTethered => {
                self.body.gravity = 0.0;
                self.ai_state[0] += 1.0;
                if self.ai_state[2] == 0.0 && self.ai_state[3] == 0.0 {
                    self.ai_state[2] = my_center.x;
                    self.ai_state[3] = my_center.y;
                }
                let anchor = Vec2::new(self.ai_state[2], self.ai_state[3]);
                match effective_style {
                    20 => {
                        // Spike Ball: circular chain orbit around anchor
                        let angle = self.ai_state[0] * 0.09;
                        let goal = anchor + Vec2::new(angle.cos(), angle.sin()) * 88.0;
                        self.body.velocity = (goal - my_center).clamp_length_max(6.0);
                        self.rotation += 0.20;
                    }
                    21 => {
                        // Blazing Wheel: continuous perimeter wall crawler
                        let phase = ((self.ai_state[0] as u32) / 90) % 4;
                        let vel = match phase {
                            0 => Vec2::new(2.8, 0.0),
                            1 => Vec2::new(0.0, 2.8),
                            2 => Vec2::new(-2.8, 0.0),
                            _ => Vec2::new(0.0, -2.8),
                        };
                        self.body.velocity = vel;
                        self.rotation += 0.25;
                    }
                    _ => {
                        // Man Eater / Snatcher / Clinger / Plantera Hook/Tentacle / Hungry / Skeletron Hand:
                        // anchored lunge toward player up to tether radius, then retract
                        let tether_radius = 160.0;
                        let cycle = (self.ai_state[0] as u32) % 140;
                        let goal = if cycle < 85 {
                            anchor + (target_center - anchor).clamp_length_max(tether_radius)
                        } else {
                            anchor + (target_center - anchor).clamp_length_max(32.0)
                        };
                        let desired = (goal - my_center).clamp_length_max(4.5);
                        self.body.velocity = self.body.velocity.lerp(desired, 0.14);
                        if (my_center - anchor).length_squared() > 1e-4 {
                            let d = my_center - anchor;
                            self.rotation = d.y.atan2(d.x);
                        }
                    }
                }
                self.direction = if dx >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
            }
            NpcAiStyleFamily::Bat => {
                self.ai_state[1] += 1.0;
                if effective_style == 17 && to_target.length() > 260.0 && self.ai_state[0] == 0.0 {
                    // Vulture / Raven perched until player approaches
                    self.body.velocity.x *= 0.80;
                } else {
                    self.ai_state[0] = 1.0;
                    self.body.gravity = 0.0;
                    let wave = (self.ai_state[1] * 0.18).sin() * 1.6;
                    let dir_x = if dx >= 0.0 { 1.0 } else { -1.0 };
                    self.direction = if dir_x > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                    self.body.velocity.x = self.body.velocity.x * 0.85 + (dir_x * 2.8) * 0.15;
                    self.body.velocity.y =
                        ((to_target.y * 0.04).clamp(-2.2, 2.2) + wave).clamp(-3.6, 3.6);
                    self.frame_timer += 1;
                    if self.frame_timer >= 5 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 4;
                    }
                }
            }
            NpcAiStyleFamily::Swimming => {
                self.body.gravity = 0.0;
                self.ai_state[0] += 1.0;
                if effective_style == 18 {
                    // Jellyfish / Squid: rhythmic vertical pulse burst followed by aquatic drag
                    let pulse_phase = (self.ai_state[0] as u32) % 50;
                    if pulse_phase == 1 && to_target.length_squared() > 1e-4 {
                        self.body.velocity = to_target.normalize() * 3.8 + Vec2::new(0.0, -1.2);
                    } else {
                        self.body.velocity *= 0.94;
                    }
                    self.direction = if self.body.velocity.x >= 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                } else if self.friendly || self.damage == 0 {
                    let patrol_dir = if ((self.ai_state[0] as u32) / 120).is_multiple_of(2) {
                        1.0
                    } else {
                        -1.0
                    };
                    self.direction = if patrol_dir > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                    self.body.velocity.x = patrol_dir * 1.4;
                    self.body.velocity.y = (self.ai_state[0] * 0.08).sin() * 0.6;
                } else {
                    if to_target.length_squared() > 1e-4 {
                        let desired = to_target.normalize() * 3.0;
                        self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                    }
                    self.body.velocity = self.body.velocity.clamp_length_max(3.4);
                    self.direction = if self.body.velocity.x >= 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                }
            }
            NpcAiStyleFamily::SpiderWallClimber => {
                let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                match effective_style {
                    25 | 87 | 126 => {
                        // Mimic / Biome Mimic / Statue Mimic: disguised ambush until approached or damaged
                        let awakened = self.ai_state[0] > 0.0
                            || self.hp < self.max_hp
                            || to_target.length() < 180.0;
                        if !awakened {
                            self.body.velocity.x *= 0.5;
                        } else {
                            self.ai_state[0] = 1.0;
                            self.ai_state[1] += 1.0;
                            if effective_style == 87 && (self.ai_state[1] as u32) % 120 >= 80 {
                                // Biome Mimic rapid horizontal charge burst
                                self.body.velocity.x = dir * 6.4;
                            } else if self.body.on_ground
                                && (self.ai_state[1] as u32).is_multiple_of(35)
                            {
                                self.body.velocity.y =
                                    if effective_style == 87 { -8.2 } else { -6.5 };
                                self.body.velocity.x = dir * 3.6;
                            } else {
                                self.body.velocity.x =
                                    self.body.velocity.x * 0.85 + (dir * 2.4) * 0.15;
                            }
                        }
                    }
                    39 => {
                        // Giant Tortoise / Ice Tortoise / Solar Sroller: walk then spinning shell launch
                        self.ai_state[1] += 1.0;
                        let phase = (self.ai_state[1] as u32) % 160;
                        if phase < 110 {
                            self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * 1.5) * 0.2;
                            self.rotation = 0.0;
                            if self.body.on_ground
                                && (self.body.against_wall_left || self.body.against_wall_right)
                            {
                                self.body.velocity.y = -5.4;
                            }
                        } else {
                            self.rotation += 0.45 * dir;
                            if phase == 110 && to_target.length_squared() > 1e-4 {
                                self.body.velocity =
                                    to_target.normalize() * 8.0 + Vec2::new(0.0, -2.5);
                            }
                        }
                    }
                    40 => {
                        // Wall Creeper / Black Recluse / Blood Crawler: 2D wall-crawling climb
                        self.body.gravity = 0.0;
                        if to_target.length_squared() > 1e-4 {
                            let desired = to_target.normalize() * 2.8;
                            self.body.velocity =
                                self.body.velocity.lerp(desired, 0.14).clamp_length_max(3.4);
                        }
                        if self.body.velocity.length_squared() > 1e-4 {
                            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x)
                                + std::f32::consts::FRAC_PI_2;
                        }
                    }
                    _ => {
                        // Lost Girl (42): stationary ambush until approached/damaged, then Nymph pursuit
                        let revealed = self.ai_state[0] > 0.0
                            || self.hp < self.max_hp
                            || to_target.length() < 160.0;
                        if !revealed {
                            self.body.velocity.x *= 0.5;
                        } else {
                            self.ai_state[0] = 1.0;
                            self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * 2.4) * 0.2;
                            if self.body.on_ground
                                && (self.body.against_wall_left || self.body.against_wall_right)
                            {
                                self.body.velocity.y = -6.0;
                            }
                        }
                    }
                }
            }
            NpcAiStyleFamily::Critter => {
                self.ai_state[0] += 1.0;
                let is_flyer =
                    matches!(effective_style, 24 | 64 | 65 | 68 | 112) || self.no_gravity;
                let dist = to_target.length();
                if dist < 96.0 {
                    // Flee from nearby player (Truffle Worm burrows rapidly!)
                    let flee_dir = if dx >= 0.0 { -1.0 } else { 1.0 };
                    self.direction = if flee_dir > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                    let flee_speed = if is_flyer {
                        2.6
                    } else if effective_style == 66 {
                        2.4
                    } else {
                        1.8
                    };
                    self.body.velocity.x = flee_dir * flee_speed;
                    if is_flyer {
                        self.body.gravity = 0.0;
                        self.body.velocity.y = -1.8 + (self.ai_state[0] * 0.22).sin() * 0.4;
                    } else if self.body.on_ground {
                        self.body.velocity.y = if effective_style == 67 { 0.0 } else { -3.8 };
                    }
                } else {
                    let phase = (self.ai_state[0] as u32) % 240;
                    if phase < 90 {
                        self.body.velocity.x *= 0.75;
                        if is_flyer {
                            self.body.gravity = 0.0;
                            self.body.velocity.y = (self.ai_state[0] * 0.14).sin() * 0.6;
                        }
                    } else {
                        let walk_dir = if phase < 165 { 1.0 } else { -1.0 };
                        self.direction = if walk_dir > 0.0 {
                            Direction::Right
                        } else {
                            Direction::Left
                        };
                        let wander_speed = if effective_style == 67 { 0.35 } else { 0.8 };
                        self.body.velocity.x = walk_dir * wander_speed;
                        if is_flyer {
                            self.body.gravity = 0.0;
                            self.body.velocity.y = (self.ai_state[0] * 0.12).sin() * 0.7;
                        }
                    }
                }
            }
            NpcAiStyleFamily::InvasionLane => {
                self.ai_state[0] += 1.0;
                let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                if matches!(effective_style, 88 | 93 | 108 | 110 | 111) {
                    // Mothron / Pirate Ship / DD2 Wyvern / Betsy / Lightning Bug: aerial lane strafe & dive
                    self.body.gravity = 0.0;
                    let cycle = (self.ai_state[0] as u32) % 180;
                    if cycle < 130 {
                        let strafe_side = if ((self.ai_state[0] as u32) / 180).is_multiple_of(2) {
                            1.0
                        } else {
                            -1.0
                        };
                        let goal = target_center + Vec2::new(strafe_side * 180.0, -135.0);
                        let desired = (goal - my_center).clamp_length_max(4.8);
                        self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                    } else {
                        // Dive pass
                        if to_target.length_squared() > 1e-4 {
                            let desired = to_target.normalize() * 6.8;
                            self.body.velocity = self.body.velocity.lerp(desired, 0.16);
                        }
                    }
                } else {
                    // DD2 ground lane marchers (104, 107) & Dark Mage (109)
                    let is_dark_mage_channel =
                        effective_style == 109 && (self.ai_state[0] as u32) % 150 >= 110;
                    if is_dark_mage_channel {
                        self.body.velocity.x *= 0.7;
                        self.ai_state[1] += 1.0;
                    } else {
                        self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * 2.1) * 0.2;
                        if self.body.on_ground
                            && (self.body.against_wall_left || self.body.against_wall_right)
                        {
                            self.body.velocity.y = -5.8;
                        }
                    }
                }
            }
            NpcAiStyleFamily::Generic => {
                self.ai_state[0] += 1.0;
                if self.no_gravity || self.body.gravity == 0.0 {
                    self.body.gravity = 0.0;
                    if self.friendly || self.damage == 0 {
                        self.body.velocity.x = (self.ai_state[0] * 0.04).cos() * 0.8;
                        self.body.velocity.y = (self.ai_state[0] * 0.07).sin() * 0.5;
                    } else if to_target.length_squared() > 1e-4 {
                        let desired = to_target.normalize() * 2.8;
                        self.body.velocity =
                            self.body.velocity.lerp(desired, 0.08).clamp_length_max(3.2);
                    }
                    self.direction = if self.body.velocity.x >= 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                } else if self.friendly || self.damage == 0 {
                    let dir = if ((self.ai_state[0] as u32) / 120).is_multiple_of(2) {
                        1.0
                    } else {
                        -1.0
                    };
                    self.direction = if dir > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                    self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * 0.7) * 0.2;
                } else {
                    let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                    self.direction = if dir > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                    self.body.velocity.x = self.body.velocity.x * 0.8 + (dir * 1.4) * 0.2;
                    if self.body.on_ground
                        && (self.body.against_wall_left || self.body.against_wall_right)
                    {
                        self.body.velocity.y = -5.2;
                    }
                }
            }
        }

        // Guard against any non-finite kinematics.
        if !self.body.velocity.x.is_finite() {
            self.body.velocity.x = 0.0;
        }
        if !self.body.velocity.y.is_finite() {
            self.body.velocity.y = 0.0;
        }
        if !self.rotation.is_finite() {
            self.rotation = 0.0;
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

    /// Spawns the Demolitionist (NPC ID 38): HP 250, Def 15, Dmg 30, Friendly Town NPC.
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

    pub fn new_arms_dealer(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new_merchant(id, pos);
        npc.npc_type = NpcId::ARMS_DEALER;
        npc.name = "Arms Dealer".into();
        npc.damage = 20;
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

    /// Spawns the Clothier (NPC ID 54): Friendly Town NPC unlocked after defeating Skeletron.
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

    /// Spawns the Dryad (NPC ID 20): Friendly Town NPC unlocked after defeating a pre-Hardmode boss.
    pub fn new_dryad(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::DRYAD, pos, Vec2::new(18.0, 40.0));
        npc.name = "Dryad".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc
    }

    /// Spawns the Bound Goblin (NPC ID 105): Friendly bound NPC found in the Cavern layer after Goblin Army.
    pub fn new_bound_goblin(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::BOUND_GOBLIN, pos, Vec2::new(18.0, 40.0));
        npc.name = "Bound Goblin".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 0;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc.homeless_despawn = true;
        npc
    }

    /// Rescues a Bound Goblin, transforming him into the Goblin Tinkerer (`NpcId(107)`).
    /// Returns `true` if transformed, or `false` if the NPC was not a Bound Goblin.
    pub fn rescue_bound_goblin(&mut self) -> bool {
        if self.npc_type == NpcId::BOUND_GOBLIN {
            self.npc_type = NpcId::GOBLIN_TINKERER;
            self.name = "Goblin Tinkerer".to_string();
            self.damage = 15;
            self.homeless = true;
            self.homeless_despawn = false;
            true
        } else {
            false
        }
    }

    /// Spawns the Goblin Tinkerer (NPC ID 107): Friendly Town NPC providing shop and Reforge services.
    pub fn new_goblin_tinkerer(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::GOBLIN_TINKERER, pos, Vec2::new(18.0, 40.0));
        npc.name = "Goblin Tinkerer".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 15;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Witch Doctor (NPC ID 228): Friendly Town NPC unlocked after defeating Queen Bee.
    pub fn new_witch_doctor(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId::WITCH_DOCTOR, pos, Vec2::new(18.0, 40.0));
        npc.name = "Witch Doctor".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 20;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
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
        npc.name = if is_left {
            "Skeletron Hand (L)".to_string()
        } else {
            "Skeletron Hand (R)".to_string()
        };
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

    /// Spawns Dark Caster (NPC ID 32): HP 50, Def 2, Dmg 20, fires Water Spheres.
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

    /// Spawns Cursed Skull (NPC ID 34): HP 40, Def 6, Dmg 35, floats through walls.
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
        self.tick_tentacle_spikes();
        self.tick_on_fire();
        self.tick_active_debuffs();
        if !self.active {
            return;
        }
        let player_pos = if self.confused_ticks > 0 && !self.boss && !self.is_immune_to_debuff(31) {
            self.confused_ticks -= 1;
            WorldPos(self.body.position.0 * 2.0 - player_pos.0)
        } else {
            if self.confused_ticks > 0 && (self.boss || self.is_immune_to_debuff(31)) {
                self.confused_ticks = 0;
            }
            player_pos
        };

        if self.update_evil_ai(player_pos, world) {
            return;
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
                    self.pending_roars.push(WorldPos(self.body.center()));
                }

                // Phase 1: Pupil intact, floating & charging + spawning Servants
                if self.ai_state[0] == 0.0 {
                    self.rotation = to_player.y.atan2(to_player.x) - std::f32::consts::FRAC_PI_2;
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
                            let spawn_pos = WorldPos::new(eye_center.x - 10.0, eye_center.y + 20.0);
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
                    self.rotation = to_player.y.atan2(to_player.x) - std::f32::consts::FRAC_PI_2;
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

                let head_tx = (head_center.x / terraria_core::constants::TILE_SIZE).floor() as i32;
                let head_ty = (head_center.y / terraria_core::constants::TILE_SIZE).floor() as i32;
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

            // Town NPC AI (full Terraria 1.4.5.0 Town NPC roster)
            22 | 17 | 18 | 19 | 20 | 37 | 38 | 54 | 107 | 108 | 124 | 160 | 178 | 207 | 208
            | 209 | 227 | 228 | 229 | 353 | 368 | 369 | 441 | 550 | 588 | 633 | 663 => {
                self.update_town_npc_ai(player_pos, is_daytime, world, _registry);
            }

            // Bound / Sleeping / Unconscious NPC AI: stationary, faces nearby player
            105 | 106 | 123 | 354 | 376 | 579 | 589 => {
                self.body.velocity.x = 0.0;
                let dx = player_pos.x() - self.body.position.x();
                if dx.abs() < 300.0 {
                    self.direction = if dx >= 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                }
            }

            // Skeletron Head AI (AI Style 11)
            35 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let head_center =
                    Vec2::new(self.body.position.x() + 40.0, self.body.position.y() + 50.0);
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
                let hand_center =
                    Vec2::new(self.body.position.x() + 26.0, self.body.position.y() + 26.0);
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
                let guard_center =
                    Vec2::new(self.body.position.x() + 40.0, self.body.position.y() + 50.0);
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
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                let target_vx = dir * 2.2;
                self.body.velocity.x = self.body.velocity.x * 0.8 + target_vx * 0.2;

                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = -6.2;
                }
            }

            // Dark Caster AI (Spellcaster - fires Water Spheres)
            32 => {
                let dx = player_pos.x() - self.body.position.x();
                self.direction = if dx > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                self.body.velocity.x *= 0.8;

                self.ai_state[1] += 1.0;
                if self.ai_state[1] >= 180.0 {
                    self.ai_state[1] = 0.0;
                    // Fire Water Sphere projectile
                    let spawn_pos =
                        WorldPos::new(self.body.position.x() + 9.0, self.body.position.y() + 10.0);
                    let to_p = player_pos.0 - spawn_pos.0;
                    let vel = if to_p.length() > 1.0 {
                        to_p.normalize() * 4.0
                    } else {
                        Vec2::new(4.0, 0.0)
                    };
                    self.pending_spawns.push((NpcId(16), spawn_pos, vel));
                }
            }

            // Cursed Skull AI (Floats through walls)
            34 => {
                let p_center = Vec2::new(player_pos.x() + 10.0, player_pos.y() + 21.0);
                let skull_center =
                    Vec2::new(self.body.position.x() + 13.0, self.body.position.y() + 14.0);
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

            _ => {
                if !Self::has_bespoke_manager_ai(self.npc_type.0) {
                    self.step_catalog_ai_style(player_pos, is_daytime, world, _registry);
                }
            }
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
        if self.dont_take_damage || !self.active || damage <= 0 {
            return false;
        }
        self.hp -= damage;
        if self.shared_life.is_some() {
            self.shared_damage_pending = self.shared_damage_pending.saturating_add(damage);
        }
        if knockback != Vec2::ZERO {
            self.body.velocity = knockback;
        }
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
        // The shared-life resolver awards one drop table for the whole creature.
        if self.shared_life.is_some() {
            return Vec::new();
        }
        let mut drops = Vec::new();
        if let Some(loot) = self.evil_drops(tick_seed) {
            return loot;
        }
        match self.npc_type.0 {
            // Slime: 1-2 Gel (ID 23) + 1-5 Copper Coins (ID 71)
            1 => {
                let gel_count = 1 + (tick_seed % 2) as i32;
                let coin_count = 1 + (tick_seed % 5) as i32;
                drops.push(Item::new(ItemId(23), gel_count));
                drops.push(Item::new(ItemId(71), coin_count));
            }
            // Demon Eye: 5-20 Copper Coins, 33% chance of Lens (ID 38)
            2 => {
                let coin_count = 5 + (tick_seed % 16) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
                if tick_seed.is_multiple_of(3) {
                    drops.push(Item::new(ItemId(38), 1)); // Lens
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
            // Eye of Cthulhu (NPC ID 4): Treasure Bag (3319) + Lesser Healing Potions in Expert/Master; Classic drops keyed by `crimson`.
            4 => {
                if matches!(self.game_mode, 1 | 2) {
                    let roll = terraria_items::loot::mix_seed(tick_seed);
                    let pot_count = 5 + ((roll >> 24) % 11) as i32;
                    drops.push(Item::new(ItemId(3319), 1));
                    drops.push(Item::new(ItemId::LESSER_HEALING_POTION, pot_count));
                } else {
                    drops.extend(terraria_items::loot::eye_of_cthulhu_drops(
                        self.crimson,
                        tick_seed,
                    ));
                }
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
            // Cave Bat (NPC ID 49): 1-5 Copper Coins (ID 71), Depth Meter (ID 18, 2% drop)
            49 => {
                let coin_count = 1 + (tick_seed % 5) as i32;
                drops.push(Item::new(ItemId(71), coin_count));
                if tick_seed.is_multiple_of(50) {
                    drops.push(Item::new(ItemId(18), 1)); // Depth Meter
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
                drops.push(Item::new(ItemId(28), pot_count)); // Lesser Healing Potion
                drops.push(Item::new(ItemId(73), 3)); // 3 Gold Coins
            }
            // Angry Bones (NPC ID 31): 1-3 Bones (ID 154), 20-50 Copper Coins (ID 71)
            31 => {
                let bone_count = 1 + (tick_seed % 3) as i32;
                let coin_count = 20 + (tick_seed % 31) as i32;
                drops.push(Item::new(ItemId(154), bone_count));
                drops.push(Item::new(ItemId(71), coin_count));
            }
            // Dark Caster (NPC ID 32): 1-2 Bones, Water Bolt (Item 165, 2% drop)
            32 => {
                drops.push(Item::new(ItemId(154), 2));
                if tick_seed.is_multiple_of(50) {
                    drops.push(Item::new(ItemId::WATER_BOLT, 1));
                }
            }
            // Cursed Skull (NPC ID 34): 1-2 Bones, 20-40 Copper Coins
            34 => {
                drops.push(Item::new(ItemId(154), 1));
                drops.push(Item::new(ItemId(71), 20 + (tick_seed % 21) as i32));
            }

            _ => {}
        }
        drops
    }
}

fn default_world_surface() -> f32 {
    250.0
}
fn default_visual_scale() -> f32 {
    1.0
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
        assert!(drops.iter().any(|d| d.id.0 == 38), "Must drop lens");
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
        assert!(
            eoc.animation_frame >= 3,
            "Frame should be mouth open (>= 3)"
        );

        // Drops test
        let drops = eoc.generate_drops(42);
        assert!(drops.iter().any(|d| d.id.0 == 56), "Demonite Ore drop");
        assert!(drops.iter().any(|d| d.id.0 == 47), "Unholy Arrow drop");
        assert!(
            drops.iter().any(|d| d.id.0 == 28),
            "Lesser Healing Potion drop"
        );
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
        assert_eq!(
            skel.body.velocity.y, -6.0,
            "Skeleton must jump when blocked by wall"
        );

        // Test authentic drops
        let drops = skel.generate_drops(25);
        assert!(drops.iter().any(|d| d.id.0 == 154), "Must drop Bones");
        assert!(drops.iter().any(|d| d.id.0 == 71), "Must drop Coins");
        assert!(
            drops.iter().any(|d| d.id.0 == 118),
            "Must drop Hook on qualifying seed"
        );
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
        assert!(
            drops.iter().any(|d| d.id.0 == 18),
            "Must drop Depth Meter on qualifying seed"
        );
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

        assert!(
            (dist_head_body - 16.0).abs() < 0.1,
            "Body must trail head at 16px, got {}",
            dist_head_body
        );
        assert!(
            (dist_body_tail - 16.0).abs() < 0.1,
            "Tail must trail body at 16px, got {}",
            dist_body_tail
        );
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
        assert!(
            guide.body.velocity.x > 0.0,
            "Guide should walk toward home at night"
        );

        // 4. Nighttime arrived at home (<12px)
        guide.body.position = WorldPos::new(165.0, 160.0);
        guide.update_ai_with_context(WorldPos::new(300.0, 100.0), false, &world, &registry);
        assert_eq!(
            guide.body.velocity.x, 0.0,
            "Guide should stand still once arrived at home"
        );
        assert_eq!(guide.animation_frame, 0);

        // 5. Offscreen teleportation at night (>500px from player)
        guide.body.position = WorldPos::new(900.0, 100.0);
        guide.update_ai_with_context(WorldPos::new(100.0, 100.0), false, &world, &registry);
        assert_eq!(
            guide.body.position.x(),
            160.0,
            "Guide must teleport to home when offscreen at night"
        );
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
        assert_eq!(
            skel.damage, 64,
            "Damage must double to 64 during spin attack"
        );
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
        assert!(
            guardian.body.velocity.length() > 10.0,
            "Guardian must charge at high speed"
        );
    }

    #[test]
    fn test_old_man_npc_at_dungeon_entrance() {
        let old_man = Npc::new_old_man(EntityId(102), WorldPos::new(9695.0, 3336.0));
        assert!(old_man.friendly);
        assert!(old_man.town_npc);
        assert_eq!(old_man.npc_type, NpcId::OLD_MAN);
    }

    #[test]
    fn dryad_constructor_and_town_npc_ai() {
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let mut dryad = Npc::new_dryad(EntityId(103), WorldPos::new(200.0, 200.0));
        assert_eq!(dryad.npc_type, NpcId::DRYAD);
        assert_eq!(dryad.name, "Dryad");
        assert_eq!(dryad.hp, 250);
        assert_eq!(dryad.max_hp, 250);
        assert_eq!(dryad.defense, 15);
        assert_eq!(dryad.damage, 10);
        assert!(dryad.friendly);
        assert!(dryad.town_npc);
        assert!(!dryad.homeless_despawn);
        dryad.update_ai_with_context(WorldPos::new(260.0, 200.0), true, &world, &registry);
        assert!(dryad.ai_state[0] > 0.0 || dryad.body.velocity.x.abs() > 0.0);
    }

    #[test]
    fn eye_of_cthulhu_crimson_vs_corruption_drops_bag_and_phase2_roar() {
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let player_p = WorldPos::new(200.0, 300.0);

        let mut eoc = Npc::new_eye_of_cthulhu(EntityId(104), WorldPos::new(200.0, 100.0));
        assert!(eoc.pending_roars.is_empty());
        eoc.hp = eoc.max_hp / 2;
        eoc.update_ai(player_p, &world, &registry);
        assert_eq!(eoc.pending_roars.len(), 1);
        eoc.pending_roars.clear();
        eoc.update_ai(player_p, &world, &registry);
        assert!(eoc.pending_roars.is_empty());

        // Classic Corruption vs Crimson drops
        let corrupt = eoc.generate_drops(42);
        assert!(corrupt.iter().any(|d| d.id == ItemId::DEMONITE_ORE));
        assert!(corrupt.iter().any(|d| d.id == ItemId::CORRUPT_SEEDS));
        assert!(corrupt.iter().any(|d| d.id == ItemId::UNHOLY_ARROW));
        assert!(!corrupt.iter().any(|d| d.id == ItemId::CRIMTANE_ORE));

        eoc.crimson = true;
        let crimson = eoc.generate_drops(42);
        assert!(crimson.iter().any(|d| d.id == ItemId::CRIMTANE_ORE));
        assert!(crimson.iter().any(|d| d.id.0 == 2171));
        assert!(!crimson.iter().any(|d| d.id == ItemId::DEMONITE_ORE));
        assert!(!crimson.iter().any(|d| d.id == ItemId::UNHOLY_ARROW));

        // Expert/Master drops Treasure Bag (3319) + potions, without duplicating coins outside the bag
        eoc.game_mode = 1;
        let expert = eoc.generate_drops(42);
        assert!(expert.iter().any(|d| d.id.0 == 3319 && d.stack == 1));
        assert!(expert.iter().any(|d| d.id == ItemId::LESSER_HEALING_POTION));
        assert!(!expert.iter().any(|d| matches!(d.id.0, 71..=74)));
    }

    #[test]
    fn bound_goblin_rescue_and_tinkerer_witch_doctor_constructors_ai() {
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();

        // 1. Bound Goblin constructor & stationary AI
        let mut bound = Npc::new_bound_goblin(EntityId(110), WorldPos::new(200.0, 200.0));
        assert_eq!(bound.npc_type, NpcId::BOUND_GOBLIN);
        assert_eq!(bound.name, "Bound Goblin");
        assert_eq!(bound.damage, 0);
        assert!(bound.friendly);
        assert!(bound.town_npc);
        bound.body.velocity.x = 5.0; // try forcing movement
        bound.update_ai_with_context(WorldPos::new(250.0, 200.0), true, &world, &registry);
        assert_eq!(
            bound.body.velocity.x, 0.0,
            "Bound Goblin must remain stationary"
        );
        assert_eq!(bound.direction, Direction::Right);

        // 2. Rescue transformation
        assert!(bound.rescue_bound_goblin());
        assert_eq!(bound.npc_type, NpcId::GOBLIN_TINKERER);
        assert_eq!(bound.name, "Goblin Tinkerer");
        assert_eq!(bound.damage, 15);
        assert!(!bound.rescue_bound_goblin()); // cannot rescue twice

        // 3. Goblin Tinkerer AI update
        bound.update_ai_with_context(WorldPos::new(230.0, 200.0), true, &world, &registry);
        assert_eq!(bound.direction, Direction::Right);

        // 4. Witch Doctor constructor & AI update
        let mut wd = Npc::new_witch_doctor(EntityId(111), WorldPos::new(300.0, 200.0));
        assert_eq!(wd.npc_type, NpcId::WITCH_DOCTOR);
        assert_eq!(wd.name, "Witch Doctor");
        assert_eq!(wd.damage, 20);
        assert_eq!(wd.defense, 15);
        assert!(wd.friendly);
        assert!(wd.town_npc);
        wd.update_ai_with_context(WorldPos::new(340.0, 200.0), true, &world, &registry);
        assert_eq!(wd.direction, Direction::Right);
    }

    #[test]
    fn test_all_761_catalog_npcs_construct_and_tick_without_nan_or_panic() {
        use crate::npc_catalog::{lookup_catalog_npc, NPC_CATALOG, TERRARIA_NPC_CATALOG_LEN};

        assert_eq!(NPC_CATALOG.len(), TERRARIA_NPC_CATALOG_LEN);
        assert_eq!(TERRARIA_NPC_CATALOG_LEN, 761);
        assert!(Npc::from_catalog(EntityId(1), 0, WorldPos::ZERO).is_none());

        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let spawn_pos = WorldPos::new(200.0, 200.0);
        let player_pos = WorldPos::new(320.0, 210.0);

        for (idx, row) in NPC_CATALOG.iter().enumerate() {
            assert_eq!(lookup_catalog_npc(row.id), Some(row));
            let mut npc = Npc::from_catalog(EntityId(idx as u32 + 1), row.id, spawn_pos)
                .expect("every catalog row must construct via Npc::from_catalog");
            assert_eq!(npc.npc_type.0, i32::from(row.id));
            assert_eq!(npc.name, row.name);
            assert_eq!(npc.max_hp, row.life_max.max(1));
            assert_eq!(npc.hp, npc.max_hp);
            assert_eq!(npc.damage, row.damage.max(0));
            assert_eq!(npc.defense, i32::from(row.defense));
            assert_eq!(npc.ai_style, row.ai_style);
            assert_eq!(npc.boss, row.boss());
            assert_eq!(npc.friendly, row.friendly());
            assert_eq!(npc.town_npc, row.town_npc());
            assert_eq!(npc.no_gravity, row.no_gravity());
            assert_eq!(npc.no_tile_collide, row.no_tile_collide());
            assert_eq!(npc.lava_immune, row.lava_immune());
            let beh = crate::npc_behavior_catalog::lookup_npc_behavior(row.id);
            let expected_w = beh
                .filter(|b| b.width > 0)
                .map_or(row.width, |b| b.width)
                .max(1);
            let expected_h = beh
                .filter(|b| b.height > 0)
                .map_or(row.height, |b| b.height)
                .max(1);
            assert!((npc.body.size.x - f32::from(expected_w)).abs() < 1e-4);
            assert!((npc.body.size.y - f32::from(expected_h)).abs() < 1e-4);

            if row.no_gravity() {
                assert_eq!(npc.body.gravity, 0.0);
            }

            // Tick via both update_ai and generic step_catalog_ai_style for multiple steps
            npc.body.on_ground = !npc.no_gravity;
            for tick in 0..4 {
                npc.update_ai_with_context(player_pos, tick % 2 == 0, &world, &registry);
                npc.step_catalog_ai_style(player_pos, tick % 2 == 0, &world, &registry);
                assert!(
                    npc.body.position.x().is_finite() && npc.body.position.y().is_finite(),
                    "NPC {} ({}) produced non-finite position",
                    row.id,
                    row.name
                );
                assert!(
                    npc.body.velocity.x.is_finite() && npc.body.velocity.y.is_finite(),
                    "NPC {} ({}) produced non-finite velocity",
                    row.id,
                    row.name
                );
                assert!(
                    npc.rotation.is_finite(),
                    "NPC {} ({}) produced non-finite rotation",
                    row.id,
                    row.name
                );
            }
        }
    }

    #[test]
    fn test_catalog_ai_style_families_behave_authentically() {
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let player_pos = WorldPos::new(400.0, 200.0);

        // Slime (ai_style 1): Mother Slime (16) hops toward player after charge ticks
        let mut mother_slime =
            Npc::from_catalog(EntityId(1), 16, WorldPos::new(200.0, 200.0)).unwrap();
        assert_eq!(
            NpcAiStyleFamily::from_ai_style(mother_slime.ai_style),
            NpcAiStyleFamily::Slime
        );
        mother_slime.body.on_ground = true;
        for _ in 0..50 {
            mother_slime.update_ai(player_pos, &world, &registry);
        }
        assert!(mother_slime.body.velocity.y < -5.0 && mother_slime.body.velocity.x > 0.0);

        // Fighter (ai_style 3): Armored Skeleton (77) walks right and jumps over walls
        let mut armored = Npc::from_catalog(EntityId(2), 77, WorldPos::new(200.0, 200.0)).unwrap();
        assert_eq!(
            NpcAiStyleFamily::from_ai_style(armored.ai_style),
            NpcAiStyleFamily::Fighter
        );
        armored.body.on_ground = true;
        armored.body.against_wall_right = true;
        armored.update_ai(player_pos, &world, &registry);
        assert!(armored.body.velocity.x > 0.0 && armored.body.velocity.y < -5.0);

        // FlyingEye (ai_style 5): Corruptor (94) flies toward target with no gravity
        let mut corruptor =
            Npc::from_catalog(EntityId(3), 94, WorldPos::new(200.0, 200.0)).unwrap();
        assert_eq!(
            NpcAiStyleFamily::from_ai_style(corruptor.ai_style),
            NpcAiStyleFamily::FlyingEye
        );
        corruptor.update_ai(player_pos, &world, &registry);
        assert_eq!(corruptor.body.gravity, 0.0);
        assert!(corruptor.body.velocity.x > 0.0);

        // Caster (ai_style 8): Tim (45) advances telegraph timer
        let mut tim = Npc::from_catalog(EntityId(4), 45, WorldPos::new(200.0, 200.0)).unwrap();
        assert_eq!(
            NpcAiStyleFamily::from_ai_style(tim.ai_style),
            NpcAiStyleFamily::Caster
        );
        tim.update_ai(player_pos, &world, &registry);
        assert!(tim.ai_state[1] > 0.0);

        // Critter (ai_style 24): Bird (74) flees when player is close
        let mut bird = Npc::from_catalog(EntityId(5), 74, WorldPos::new(360.0, 200.0)).unwrap();
        assert_eq!(
            NpcAiStyleFamily::from_ai_style(bird.ai_style),
            NpcAiStyleFamily::Critter
        );
        bird.update_ai(player_pos, &world, &registry);
        assert!(bird.body.velocity.x < 0.0);

        // Swimming (ai_style 16): Shark (65) steers toward player without gravity
        let mut shark = Npc::from_catalog(EntityId(6), 65, WorldPos::new(200.0, 200.0)).unwrap();
        assert_eq!(
            NpcAiStyleFamily::from_ai_style(shark.ai_style),
            NpcAiStyleFamily::Swimming
        );
        shark.update_ai(player_pos, &world, &registry);
        assert_eq!(shark.body.gravity, 0.0);
        assert!(shark.body.velocity.x > 0.0);
    }

    #[test]
    fn test_all_125_distinct_npc_ai_styles_classify_without_generic_fallback() {
        use crate::npc_catalog::NPC_CATALOG;
        use std::collections::BTreeSet;

        // Every canonical style 0..=127 must map to a dedicated non-Generic family.
        for style in 0..=127i16 {
            let fam = classify_all_npc_ai_style(style);
            assert_eq!(fam, NpcAiStyleFamily::from_ai_style(style));
            assert_ne!(
                fam,
                NpcAiStyleFamily::Generic,
                "Canonical NPCAIStyleID {style} must not fall back to Generic"
            );
        }
        assert_eq!(classify_all_npc_ai_style(-1), NpcAiStyleFamily::Generic);
        assert_eq!(classify_all_npc_ai_style(999), NpcAiStyleFamily::Generic);

        // Verify all 761 NPCs cover all 125 distinct styles and zero map to Generic.
        let mut distinct_styles = BTreeSet::new();
        for row in NPC_CATALOG {
            distinct_styles.insert(row.ai_style);
            assert_ne!(
                classify_all_npc_ai_style(row.ai_style),
                NpcAiStyleFamily::Generic,
                "Catalog NPC {} ({}) ai_style={} fell back to Generic",
                row.id,
                row.name,
                row.ai_style
            );
        }
        assert_eq!(distinct_styles.len(), 125);

        // Verify specialized behavioral physics for newly added families.
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let player_pos = WorldPos::new(400.0, 200.0);

        // Unicorn (86, ai_style 26): Fighter charger burst accelerates steadily
        let mut unicorn =
            Npc::from_catalog(EntityId(200), 86, WorldPos::new(100.0, 200.0)).unwrap();
        assert_eq!(
            classify_all_npc_ai_style(unicorn.ai_style),
            NpcAiStyleFamily::Fighter
        );
        unicorn.body.on_ground = true;
        for _ in 0..40 {
            unicorn.step_catalog_ai_style(player_pos, true, &world, &registry);
        }
        assert!(
            unicorn.body.velocity.x > 2.5,
            "Unicorn charger must reach burst speed"
        );

        // Giant Tortoise (153, ai_style 39): SpiderWallClimber enters spinning shell launch
        let mut tortoise =
            Npc::from_catalog(EntityId(201), 153, WorldPos::new(180.0, 200.0)).unwrap();
        assert_eq!(
            classify_all_npc_ai_style(tortoise.ai_style),
            NpcAiStyleFamily::SpiderWallClimber
        );
        for _ in 0..120 {
            tortoise.step_catalog_ai_style(player_pos, true, &world, &registry);
        }
        assert!(
            tortoise.rotation.abs() > 0.1,
            "Tortoise must spin in shell phase"
        );

        // Man Eater (43, ai_style 13): PlantTethered anchors and lunges toward player
        let mut plant = Npc::from_catalog(EntityId(202), 43, WorldPos::new(220.0, 200.0)).unwrap();
        assert_eq!(
            classify_all_npc_ai_style(plant.ai_style),
            NpcAiStyleFamily::PlantTethered
        );
        plant.step_catalog_ai_style(player_pos, true, &world, &registry);
        assert!(plant.ai_state[2] > 0.0 && plant.body.velocity.x > 0.0);

        // DD2 Goblin T1 (552, ai_style 107): InvasionLane marches steadily toward target
        let mut dd2_goblin =
            Npc::from_catalog(EntityId(203), 552, WorldPos::new(100.0, 200.0)).unwrap();
        assert_eq!(
            classify_all_npc_ai_style(dd2_goblin.ai_style),
            NpcAiStyleFamily::InvasionLane
        );
        dd2_goblin.body.on_ground = true;
        dd2_goblin.step_catalog_ai_style(player_pos, true, &world, &registry);
        assert!(dd2_goblin.body.velocity.x > 0.0);

        // Target Dummy (488, ai_style 92): PassiveStationary stays immobilized
        let mut dummy = Npc::from_catalog(EntityId(204), 488, WorldPos::new(200.0, 200.0)).unwrap();
        assert_eq!(
            classify_all_npc_ai_style(dummy.ai_style),
            NpcAiStyleFamily::PassiveStationary
        );
        dummy.body.velocity.x = 4.0;
        for _ in 0..10 {
            dummy.step_catalog_ai_style(player_pos, true, &world, &registry);
        }
        assert!(dummy.body.velocity.x.abs() < 0.05);
    }

    #[test]
    fn test_npc_behavior_sounds_debuff_immunities_and_catalog_fields() {
        // Sound styles & catalog fields on live NPCs
        let mut slime = Npc::new_green_slime(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(slime.hit_sound_style(), 1);
        assert_eq!(slime.death_sound_style(), 1);
        assert!(!slime.is_lava_immune());
        assert_eq!(slime.coin_value_copper, 25);

        let mut skel = Npc::new_skeleton(EntityId(2), WorldPos::new(100.0, 100.0));
        assert_eq!(skel.hit_sound_style(), 2);
        assert_eq!(skel.death_sound_style(), 2);
        assert!(skel.is_immune_to_debuff(20)); // Poisoned
        assert!(!skel.is_immune_to_debuff(24)); // OnFire
        assert!(!skel.apply_debuff(20, 300));
        assert!(!skel.has_debuff(20));
        assert!(skel.apply_debuff(24, 300));
        assert!(skel.has_debuff(24));
        assert_eq!(skel.on_fire_ticks, 300);

        // Fire Imp (24), Demon (62), Wall of Flesh (113) reject OnFire (24) & OnFire3 (323)
        let mut imp = Npc::new_fire_imp(EntityId(3), WorldPos::new(100.0, 100.0));
        let mut demon = Npc::new_demon(EntityId(4), WorldPos::new(100.0, 100.0));
        let mut wof = Npc::from_catalog(EntityId(5), 113, WorldPos::new(100.0, 100.0)).unwrap();
        assert!(imp.lava_immune);
        assert!(demon.lava_immune);
        assert_eq!(demon.hit_sound_style(), 21);
        assert_eq!(demon.death_sound_style(), 24);
        assert_eq!(wof.hit_sound_style(), 8);
        assert_eq!(wof.death_sound_style(), 10);

        for immune_npc in [&mut imp, &mut demon, &mut wof] {
            assert!(immune_npc.is_immune_to_debuff(24));
            assert!(immune_npc.is_immune_to_debuff(323));
            immune_npc.apply_on_fire(600);
            assert_eq!(immune_npc.on_fire_ticks, 0);
            assert!(!immune_npc.apply_debuff(24, 600));
            assert!(!immune_npc.apply_debuff(323, 600));
            assert!(!immune_npc.has_debuff(24));
            assert!(!immune_npc.has_debuff(323));
        }

        // Green Slime accepts OnFire(24) but rejects Poisoned(20)
        assert!(!slime.apply_debuff(20, 300));
        assert!(!slime.has_debuff(20));
        slime.apply_on_fire(420);
        assert_eq!(slime.on_fire_ticks, 420);
        assert!(slime.has_debuff(24));

        // Eye of Cthulhu (4): boss, no_gravity, no_tile_collide, knockback immune, Confused immune
        let mut eoc = Npc::from_catalog(EntityId(6), 4, WorldPos::new(100.0, 100.0)).unwrap();
        assert!(eoc.boss);
        assert!(eoc.no_gravity);
        assert!(eoc.no_tile_collide);
        assert_eq!(eoc.knockback_resist, 1.0);
        assert_eq!(eoc.coin_value_copper, 30000);
        assert!(!eoc.apply_confused(300));
        assert_eq!(eoc.confused_ticks, 0);

        // Trap-immune NPC (662) populates trap_immune from behavior catalog
        let trap_imm = Npc::from_catalog(EntityId(7), 662, WorldPos::new(100.0, 100.0)).unwrap();
        assert!(trap_imm.trap_immune);
    }
}
