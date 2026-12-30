//! Projectile entity representation, ballistic kinematics, and collisions.

use crate::npc::Npc;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{EntityId, ItemId, ProjectileId, TilePos, WorldPos, TILE_SIZE};
use terraria_physics::prelude::PhysicsBody;
use terraria_world::prelude::{TileRegistry, WorldMap};

/// Canonical Terraria 1.4.5.0 `ProjAIStyleID` behavior families covering all 194 distinct
/// catalog styles (`0..=205`, plus canonical melee/tool/hook/yoyo/whip IDs) with zero
/// blind fallback for valid Terraria projectile styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProjAiStyleFamily {
    /// Arrow / linear-or-gravity ballistic flight (`1`, `167`, `171`).
    ArrowGravity,
    /// Thrown spinning parabolic arc with gravity (`2`, `24`, `30`, `93`, `108`, `163`, `199`, `200`).
    ThrownArc,
    /// Outbound and returning boomerang / sticking thrown weapon (`3`, `106`, `109`, `113`, `182`).
    Boomerang,
    /// Straight / bouncing / cursor-steered / homing magic bolt, beam, laser, or wave.
    MagicStraight,
    /// Gravity-thrown bouncing flail retracting to owner (`15`, `69`).
    Flail,
    /// Thrusting and retracting spear / shortsword (`19`, `57`, `161`).
    Spear,
    /// Floating / orbiting summoner minion or companion pet (`11`, `26`, `54`, `62`, `63`, `66`, `67`, `90`, `121`, `124`, `144`, `156`, `158`, `174`).
    Minion,
    /// Tethered spinning yoyo tracking cursor (`99`).
    Yoyo,
    /// Sweeping summoner whip lash (`165`).
    Whip,
    /// Grappling hooks and tethered harpoons (`7`, `13`).
    GrapplingHook,
    /// Falling blocks, tombstones, boulders, beach balls, and golf balls (`10`, `17`, `25`, `32`, `149`).
    FallingBlock,
    /// Bombs, dynamite, grenades, glowsticks, flares, fireworks, and molotovs (`14`, `16`, `33`, `34`, `49`, `68`, `70`, `147`).
    Explosive,
    /// Drills, chainsaws, held lasers, golf club helpers, and melee arc swings (`20`, `75`, `140`, `142`, `150`, `152`, `168`, `188`..=`190`, `198`, `201`).
    HeldTool,
    /// Fishing bobbers with water buoyancy (`61`).
    Bobber,
    /// Grounded or hovering defensive turrets and sentries (`53`, `120`, `123`, `130`, `134`, `137`, `138`, `197`).
    Sentry,
    /// Multi-segment vines, skyfall stars, powders, streams, sickles, kites, portals, and tornadoes.
    MultiSegment,
    /// Fallback strictly for out-of-range / non-canonical `ProjAIStyleID` values outside `0..=205`.
    DefaultFlight,
}

/// Classifies every canonical Terraria 1.4.5.0 `ProjAIStyleID` (`0..=205`, covering all
/// 194 distinct styles present in [`crate::projectile_catalog::PROJECTILE_CATALOG`] plus
/// canonical melee/tool/hook/yoyo/whip IDs) into its authentic [`ProjAiStyleFamily`].
#[inline]
pub const fn classify_all_proj_ai_style(ai_style: i16) -> ProjAiStyleFamily {
    match ai_style {
        1 | 167 | 171 => ProjAiStyleFamily::ArrowGravity,
        2 | 24 | 30 | 93 | 108 | 163 | 199 | 200 => ProjAiStyleFamily::ThrownArc,
        3 | 106 | 109 | 113 | 182 => ProjAiStyleFamily::Boomerang,
        0 | 4 | 8 | 9 | 27 | 28 | 29 | 36 | 43 | 44 | 45 | 48 | 50 | 51 | 55 | 65 | 71 | 72
        | 74 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 88 | 92 | 96 | 100 | 102 | 107
        | 110 | 115 | 116 | 117 | 126 | 131 | 132 | 141 | 143 | 148 | 151 | 162 | 166 | 169
        | 172 | 175 | 176 | 177 | 178 | 179 | 180 | 181 | 183 | 184 | 185 | 186 | 187 | 191
        | 192 | 193 | 194 | 195 | 196 | 202 | 203 | 204 | 205 => ProjAiStyleFamily::MagicStraight,
        15 | 69 => ProjAiStyleFamily::Flail,
        19 | 57 | 161 => ProjAiStyleFamily::Spear,
        11 | 26 | 54 | 62 | 63 | 66 | 67 | 90 | 121 | 124 | 144 | 156 | 158 | 174 => {
            ProjAiStyleFamily::Minion
        }
        99 => ProjAiStyleFamily::Yoyo,
        165 => ProjAiStyleFamily::Whip,
        7 | 13 => ProjAiStyleFamily::GrapplingHook,
        10 | 17 | 25 | 32 | 149 => ProjAiStyleFamily::FallingBlock,
        14 | 16 | 33 | 34 | 49 | 68 | 70 | 147 => ProjAiStyleFamily::Explosive,
        20 | 75 | 140 | 142 | 150 | 152 | 168 | 188 | 189 | 190 | 198 | 201 => {
            ProjAiStyleFamily::HeldTool
        }
        61 => ProjAiStyleFamily::Bobber,
        53 | 120 | 123 | 130 | 134 | 137 | 138 | 197 => ProjAiStyleFamily::Sentry,
        5 | 6 | 12 | 18 | 21 | 22 | 23 | 31 | 35 | 37 | 38 | 39 | 40 | 41 | 42 | 46 | 47 | 52
        | 56 | 58 | 59 | 60 | 64 | 73 | 76 | 86 | 87 | 89 | 91 | 94 | 95 | 97 | 98 | 101 | 103
        | 104 | 105 | 111 | 112 | 114 | 118 | 119 | 122 | 125 | 127 | 128 | 129 | 133 | 135
        | 136 | 139 | 145 | 146 | 153 | 154 | 155 | 157 | 159 | 160 | 164 | 170 | 173 => {
            ProjAiStyleFamily::MultiSegment
        }
        _ => ProjAiStyleFamily::DefaultFlight,
    }
}

impl ProjAiStyleFamily {
    /// Classifies a canonical Terraria `ProjAIStyleID` into its authentic behavior family.
    #[inline]
    pub const fn from_ai_style(ai_style: i16) -> Self {
        classify_all_proj_ai_style(ai_style)
    }
}

/// Authentic bullet ammo variants supported by [`Projectile::new_bullet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BulletKind {
    /// Musket Ball (`ItemId 97`).
    MusketBall,
    /// Meteor Shot (`ItemId 234`): 1 tile bounce + 1 pierce.
    MeteorShot,
    /// Crystal Bullet (`ItemId 515`): splits into shard fragments on impact.
    CrystalBullet,
    /// Chlorophyte Bullet (`ItemId 1179`): actively homes toward nearest hostile NPC within 360px.
    ChlorophyteBullet,
    /// Ichor Bullet (`ItemId 1335`): marks hit target with Ichor (`-15` defense).
    IchorBullet,
    /// Luminite Bullet (`ItemId 3567`): high-velocity piercing round.
    LuminiteBullet,
}

/// Weapon-specific projectile behavior archetypes (defaults cleanly to `Standard` so all
/// existing ballistic, hook, and orb-weapon projectiles behave identically).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum ProjectileBehavior {
    #[default]
    Standard,
    /// Tethered yoyo tracking cursor within `max_reach` (`160..=400 px`), returning on release/expiry.
    Yoyo {
        max_reach: f32,
        remaining_spin_ticks: u32,
        returning: bool,
    },
    /// Outbound boomerang that reverses after `outbound_ticks_left` or tile impact and homes to owner.
    Boomerang {
        outbound_ticks_left: u32,
        returning: bool,
        return_speed: f32,
    },
    /// Thrown flail with gravity, tile bounces, and smooth retraction to owner.
    Flail {
        max_reach: f32,
        retracting: bool,
        launch_ticks: u32,
        bounces: u8,
        retract_speed: f32,
    },
    /// Thrusting spear extending outward along `aim` and retracting smoothly over `use_time`.
    Spear {
        aim: Vec2,
        elapsed_ticks: u32,
        use_time: u32,
        max_reach: f32,
    },
    /// Falling sky projectile (e.g. Star Wrath) passing through ceiling tiles until `target_y`.
    SkyFall { target_y: f32 },
    /// Zenith elliptical boomerang sweep from owner out through `cursor_target` and back.
    ZenithBlade {
        cursor_target: Vec2,
        elapsed_ticks: u32,
        total_ticks: u32,
        arc_offset: f32,
    },
    /// Firearm bullet with specialized ammo effects (homing, split shards, Ichor, pierce/bounce).
    Bullet {
        kind: BulletKind,
        homing_range: f32,
        inflicts_ichor: bool,
        splits_on_impact: bool,
    },
    /// Thrown explosive (Grenade, Bomb, Dynamite) with tile bounce physics and fuse countdown.
    Explosive {
        fuse_ticks: u32,
        damage_radius_px: f32,
        detonated: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HookState {
    #[default]
    None,
    Flying,
    Latched {
        tx: i32,
        ty: i32,
    },
    Retracting,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projectile {
    #[serde(default)]
    pub motion: crate::evil_weapons::ProjectileMotion,
    #[serde(default)]
    pub behavior: ProjectileBehavior,
    pub id: EntityId,
    pub proj_type: ProjectileId,
    pub damage: i32,
    pub knockback: f32,
    pub owner_id: EntityId,
    pub penetrations: i32,
    pub lifetime_ticks: u32,
    pub rotation: f32,
    #[serde(skip)]
    pub body: PhysicsBody,
    pub active: bool,
    #[serde(default)]
    pub hook_state: HookState,
    #[serde(default)]
    pub max_range: f32,
    #[serde(default)]
    pub pull_speed: f32,
    #[serde(default)]
    pub origin_pos: WorldPos,
    #[serde(default)]
    pub bounces_left: u8,
    #[serde(default)]
    pub target_cursor: Option<Vec2>,
    #[serde(default)]
    pub pass_through_tiles: bool,
    #[serde(default)]
    pub blast_radius_tiles: u8,
    #[serde(default)]
    pub destroys_tiles: bool,
    /// Human-readable catalog projectile name.
    #[serde(default)]
    pub name: String,
    /// Canonical Terraria `ProjAIStyleID`.
    #[serde(default)]
    pub ai_style: i16,
    /// Whether this projectile can damage enemies (`friendly`).
    #[serde(default = "default_true_bool")]
    pub friendly: bool,
    /// Whether this projectile can damage players (`hostile`).
    #[serde(default)]
    pub hostile: bool,
    /// Emitted light intensity from the projectile catalog.
    #[serde(default)]
    pub light: f32,
    /// Dynamic light intensity populated from [`crate::proj_behavior_catalog::PROJ_BEHAVIOR_CATALOG`].
    #[serde(default)]
    pub light_intensity: f32,
    /// Number of extra physics sub-steps per simulation tick (`extraUpdates`).
    #[serde(default)]
    pub extra_updates: u8,
    /// Whether this projectile ignores water drag (`Projectile.ignoreWater`).
    #[serde(default)]
    pub ignore_water: bool,
    /// Enables generic `ProjAIStyleID` fallback physics when constructed from the catalog.
    #[serde(default)]
    pub catalog_ai: bool,
    /// Elapsed tick counter used by generic catalog projectile AI styles.
    #[serde(default)]
    pub ai_ticks: u32,
    /// Return/retract phase flag used by generic catalog Boomerang / Flail / Yoyo styles.
    #[serde(default)]
    pub ai_returning: bool,
    /// Current vertical spritesheet frame index (`0..proj_sprite_frame_count(proj_type)`).
    #[serde(default)]
    pub anim_frame: u8,
    /// Internal animation tick counter used by [`Self::step_sprite_animation`].
    #[serde(default)]
    pub anim_counter: u8,
}

#[inline]
fn default_true_bool() -> bool {
    true
}

#[inline]
fn catalog_light_and_water(proj_type: ProjectileId) -> (f32, bool) {
    u16::try_from(proj_type.0)
        .ok()
        .and_then(crate::proj_behavior_catalog::lookup_proj_behavior)
        .map_or((0.0, false), |b| (b.light_f32(), b.ignore_water()))
}

/// Returns an authentic RGB light tint (`[r, g, b]` in `0.0..=1.0`) for a glowing Terraria
/// `ProjectileID` (fire/orange, shadow/purple, frost/cyan, ichor/gold, cursed/lime, magic/blue,
/// or default warm white).
pub const fn projectile_light_color(proj_type: i32) -> [f32; 3] {
    match proj_type {
        // Fire / Orange (Flaming Arrow, Ball of Fire, Flamarang, Flamelash, Meteor Shot, lasers)
        2 | 15 | 19 | 34 | 36 | 41 | 74 | 83 | 100 | 259 | 286 | 304 | 329 | 389 => {
            [1.0, 0.55, 0.15]
        }
        // Shadow / Purple (Unholy Arrow, Shadow Orb, Demon Scythe, Crystal, Shadowbeam)
        4 | 18 | 44 | 45 | 84 | 86 | 88 | 89 | 90 | 94 | 114 | 115 | 157 | 274 | 283 | 284
        | 294 | 446 | 488 | 493 | 494 | 515 => [0.70, 0.30, 1.0],
        // Frost / Cyan (Frostburn Arrow, Ball of Frost, Frost Beam, Ice Boomerang/Sickle, Influx)
        80 | 113 | 172 | 253 | 254 | 257 | 263 | 285 | 308 | 451 => [0.35, 0.85, 1.0],
        // Ichor / Gold (Jester's Arrow, Falling Star, Ichor Arrow/Bullet, Golden Bullet, Spelunker)
        5 | 12 | 156 | 278 | 279 | 287 | 473 | 955 => [1.0, 0.85, 0.25],
        // Cursed / Lime (Cursed Flame/Arrow/Bullet, Green Laser, Terra Beam, Chlorophyte)
        20 | 87 | 95 | 96 | 103 | 104 | 132 | 207 | 226 | 229 | 876 => [0.45, 1.0, 0.20],
        // Magic / Blue (Enchanted Boomerang, Magic Missile, Glowstick, Blue Fairy, Wisp)
        6 | 16 | 50 | 53 | 72 | 73 | 79 | 116 | 131 | 173 | 209 | 211 | 867 | 870 | 1000 => {
            [0.35, 0.60, 1.0]
        }
        // Default warm white (bullets, Light Disc, other luminous projectiles)
        _ => [1.0, 0.95, 0.82],
    }
}

impl Projectile {
    pub fn new(
        id: EntityId,
        proj_type: ProjectileId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
    ) -> Self {
        let beh = u16::try_from(proj_type.0)
            .ok()
            .and_then(crate::proj_behavior_catalog::lookup_proj_behavior);
        let size = beh
            .filter(|b| b.width > 0 && b.height > 0)
            .map_or(Vec2::new(10.0, 10.0), |b| {
                Vec2::new(f32::from(b.width), f32::from(b.height))
            });
        let mut body = PhysicsBody::new(pos, size);
        body.velocity = velocity;
        body.gravity = 0.12;
        let light = beh.map_or(0.0, |b| b.light_f32());
        Self {
            id,
            proj_type,
            damage,
            knockback: 2.0,
            owner_id: EntityId(0),
            penetrations: beh.map_or(1, |b| i32::from(b.penetrate)),
            lifetime_ticks: beh
                .filter(|b| b.time_left > 0)
                .map_or(600, |b| u32::from(b.time_left)),
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: beh.is_some_and(|b| !b.tile_collide()),
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: beh.map_or(0, |b| b.extra_updates),
            ignore_water: beh.is_some_and(|b| b.ignore_water()),
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Wooden Arrow (Projectile ID 1): Ballistic trajectory, embeds in solid tiles.
    pub fn new_arrow(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(10.0, 10.0));
        body.velocity = velocity;
        body.gravity = 0.12; // Standard Terraria arrow gravity
        let rotation = velocity.y.atan2(velocity.x);
        Self {
            id,
            proj_type: ProjectileId(1),
            damage,
            knockback,
            owner_id,
            penetrations: 1,
            lifetime_ticks: 400,
            rotation,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Shuriken (Projectile ID 3): Pierces up to 4 enemies, spins continuously.
    pub fn new_shuriken(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.15; // Shuriken drops slightly faster
        Self {
            id,
            proj_type: ProjectileId(3),
            damage,
            knockback,
            owner_id,
            penetrations: 4, // Pierces 4 enemies
            lifetime_ticks: 360,
            rotation: 0.0,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Grappling Hook projectile (Projectile ID 13, 230, 235, 236):
    /// Travels without gravity, attaches to solid tiles, retracts when exceeding range or released.
    pub fn new_grappling_hook(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        dir: Vec2,
        proj_type: ProjectileId,
    ) -> Self {
        let (speed, pull_speed, max_range) = match proj_type.0 {
            230 => (10.0, 10.5, 300.0), // Amethyst Hook
            235 => (12.0, 12.5, 460.0), // Diamond Hook
            236 => (14.0, 13.0, 440.0), // Dual Hook
            _ => (11.5, 11.0, 300.0),   // Standard Hook (ProjectileId::HOOK = 13)
        };
        let norm_dir = if dir.length_squared() > 0.0001 {
            dir.normalize()
        } else {
            Vec2::new(1.0, 0.0)
        };
        let mut body = PhysicsBody::new(pos, Vec2::new(10.0, 10.0));
        body.velocity = norm_dir * speed;
        body.gravity = 0.0; // Hooks travel linearly without ballistic arc

        Self {
            id,
            proj_type,
            damage: 0,
            knockback: 0.0,
            owner_id,
            penetrations: 999,
            lifetime_ticks: 1200,
            rotation: norm_dir.y.atan2(norm_dir.x),
            body,
            active: true,
            hook_state: HookState::Flying,
            max_range,
            pull_speed,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Space Gun Laser (Projectile ID 20): Pierces up to 2 enemies (hits 3 total), linear travel.
    pub fn new_laser(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(12.0, 12.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        let (light, ignore_water) = catalog_light_and_water(ProjectileId(20));
        Self {
            id,
            proj_type: ProjectileId(20),
            damage,
            knockback,
            owner_id,
            penetrations: 3,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Water Bolt (Projectile ID 27): Bounces off walls up to 5 times, pierces up to 5 enemies.
    pub fn new_water_bolt(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(27),
            damage,
            knockback,
            owner_id,
            penetrations: 5,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 5,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Vilethorn segment (Projectile ID 7): Pierces walls and hits repeatedly.
    pub fn new_vilethorn(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(18.0, 18.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        let (light, ignore_water) = catalog_light_and_water(ProjectileId(7));
        Self {
            id,
            proj_type: ProjectileId(7),
            damage,
            knockback,
            owner_id,
            penetrations: 7,
            lifetime_ticks: 32,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: true,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Magic Missile (Projectile ID 16): Steerable projectile that tracks mouse cursor while held.
    pub fn new_magic_missile(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        target_cursor: Option<Vec2>,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        let (light, ignore_water) = catalog_light_and_water(ProjectileId(16));
        Self {
            id,
            proj_type: ProjectileId(16),
            damage,
            knockback,
            owner_id,
            penetrations: 1,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Gem Staff Bolt (Emerald = 123, Ruby = 124, Diamond = 125).
    #[allow(clippy::too_many_arguments)]
    pub fn new_gem_bolt(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        proj_type: ProjectileId,
        penetrations: i32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(12.0, 12.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type,
            damage,
            knockback,
            owner_id,
            penetrations,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    /// Spawns a Skeletron Cursed Skull (Projectile ID 270) fired by Skeletron.
    pub fn new_skeletron_skull(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(16.0, 16.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(270),
            damage,
            knockback: 4.0,
            owner_id,
            penetrations: 1,
            lifetime_ticks: 360,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::default(),
        }
    }

    // =========================================================================
    // Authentic Terraria Weapon Projectile Archetypes (1.4.5.0 Parity)
    // =========================================================================

    /// Spawns a Yoyo projectile (e.g. Wooden Yoyo `541` / Terrarian `554`):
    /// tethered toward cursor within max string reach (`160..=400 px`), spins for
    /// `duration_ticks`, returns smoothly to owner when released or expired, infinite pierce.
    #[allow(clippy::too_many_arguments)]
    pub fn new_yoyo(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        cursor: Vec2,
        damage: i32,
        knockback: f32,
        max_reach: f32,
        duration_ticks: u32,
    ) -> Self {
        let clamped_reach = max_reach.clamp(160.0, 400.0);
        let spin_ticks = duration_ticks.max(1);
        let mut body = PhysicsBody::new(pos, Vec2::new(16.0, 16.0));
        body.velocity = (cursor - pos.0).normalize_or_zero() * 12.0;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(541),
            damage,
            knockback,
            owner_id,
            penetrations: -1, // Infinite pierce while spinning
            lifetime_ticks: spin_ticks.saturating_add(600),
            rotation: 0.0,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: clamped_reach,
            pull_speed: 14.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: Some(cursor),
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Yoyo {
                max_reach: clamped_reach,
                remaining_spin_ticks: spin_ticks,
                returning: false,
            },
        }
    }

    /// Signals an active Yoyo to immediately retract back to its owner.
    pub fn release_yoyo(&mut self) {
        if let ProjectileBehavior::Yoyo { returning, .. } = &mut self.behavior {
            *returning = true;
        }
    }

    /// Spawns a Boomerang projectile (Projectile ID `6`):
    /// travels outbound for `return_after_ticks` (or reverses immediately on solid tile bounce),
    /// then homes directly back to `owner_pos` and despawns on catch.
    #[allow(clippy::too_many_arguments)]
    pub fn new_boomerang(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        return_after_ticks: u32,
    ) -> Self {
        let return_speed = velocity.length().max(11.0);
        let outbound = return_after_ticks.max(1);
        let mut body = PhysicsBody::new(pos, Vec2::new(22.0, 22.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        let (light, ignore_water) = catalog_light_and_water(ProjectileId(6));
        Self {
            id,
            proj_type: ProjectileId(6),
            damage,
            knockback,
            owner_id,
            penetrations: -1, // Infinite pierce
            lifetime_ticks: outbound.saturating_add(600),
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: return_speed,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Boomerang {
                outbound_ticks_left: outbound,
                returning: false,
                return_speed,
            },
        }
    }

    /// Spawns a thrown Flail projectile (Projectile ID `25`):
    /// launches with gravity, bounces on tiles, and retracts smoothly back to owner.
    #[allow(clippy::too_many_arguments)]
    pub fn new_flail(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
        max_reach: f32,
    ) -> Self {
        let reach = max_reach.max(64.0);
        let mut body = PhysicsBody::new(pos, Vec2::new(22.0, 22.0));
        body.velocity = velocity;
        body.gravity = 0.35;
        Self {
            id,
            proj_type: ProjectileId(25),
            damage,
            knockback,
            owner_id,
            penetrations: -1,
            lifetime_ticks: 600,
            rotation: 0.0,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: reach,
            pull_speed: 16.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Flail {
                max_reach: reach,
                retracting: false,
                launch_ticks: 0,
                bounces: 0,
                retract_speed: 16.0,
            },
        }
    }

    /// Spawns a Spear thrust projectile (Projectile ID `49`):
    /// thrusts outward from owner along `aim` and retracts smoothly over `use_time`.
    #[allow(clippy::too_many_arguments)]
    pub fn new_spear(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        aim: Vec2,
        damage: i32,
        knockback: f32,
        use_time: u32,
        max_reach: f32,
    ) -> Self {
        let aim_dir = if aim.length_squared() > 1e-6 {
            aim.normalize()
        } else {
            Vec2::X
        };
        let duration = use_time.max(2);
        let reach = max_reach.max(24.0);
        let mut body = PhysicsBody::new(pos, Vec2::new(18.0, 18.0));
        body.velocity = Vec2::ZERO;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(49),
            damage,
            knockback,
            owner_id,
            penetrations: -1,
            lifetime_ticks: duration.saturating_add(2),
            rotation: aim_dir.y.atan2(aim_dir.x) + std::f32::consts::FRAC_PI_4,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: reach,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: true,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Spear {
                aim: aim_dir,
                elapsed_ticks: 0,
                use_time: duration,
                max_reach: reach,
            },
        }
    }

    /// Spawns a Terra Beam (Projectile ID `132`) from the Terra Blade (`ItemId 757`):
    /// fast glowing green piercing sword beam.
    pub fn new_terra_beam(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        dir: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let norm_dir = if dir.length_squared() > 1e-6 {
            dir.normalize()
        } else {
            Vec2::X
        };
        let velocity = norm_dir * 16.0;
        let mut body = PhysicsBody::new(pos, Vec2::new(16.0, 16.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        let (light, ignore_water) = catalog_light_and_water(ProjectileId(132));
        Self {
            id,
            proj_type: ProjectileId(132),
            damage,
            knockback,
            owner_id,
            penetrations: 3,
            lifetime_ticks: 300,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Standard,
        }
    }

    /// Spawns a Meowmere Cat projectile (Projectile ID `502`) from Meowmere (`ItemId 3063`):
    /// bounces off solid tiles up to 4 times under gravity.
    pub fn new_meowmere_cat(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let mut body = PhysicsBody::new(pos, Vec2::new(16.0, 16.0));
        body.velocity = velocity;
        body.gravity = 0.25;
        Self {
            id,
            proj_type: ProjectileId(502),
            damage,
            knockback,
            owner_id,
            penetrations: 5,
            lifetime_ticks: 600,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 4,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Standard,
        }
    }

    /// Spawns a Star Wrath falling star (Projectile ID `503`) from Star Wrath (`ItemId 3065`):
    /// falls diagonally from the sky toward `cursor_target`, passing through ceiling tiles
    /// until reaching `cursor_target.y`.
    pub fn new_star_wrath_star(
        id: EntityId,
        owner_id: EntityId,
        cursor_target: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Self {
        let spawn_pos = WorldPos(cursor_target + Vec2::new(-180.0, -640.0));
        let velocity = (cursor_target - spawn_pos.0).normalize_or_zero() * 22.0;
        let mut body = PhysicsBody::new(spawn_pos, Vec2::new(18.0, 18.0));
        body.velocity = velocity;
        body.gravity = 0.0;
        Self {
            id,
            proj_type: ProjectileId(503),
            damage,
            knockback,
            owner_id,
            penetrations: 2,
            lifetime_ticks: 300,
            rotation: velocity.y.atan2(velocity.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: spawn_pos,
            bounces_left: 0,
            target_cursor: Some(cursor_target),
            pass_through_tiles: true,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::SkyFall {
                target_y: cursor_target.y,
            },
        }
    }

    /// Spawns a Zenith sweeping blade (Projectile ID `933`) from Zenith (`ItemId 4956`):
    /// performs an elliptical boomerang sweep from `owner_pos` out through `cursor_target`
    /// and back to owner, passing through all tiles with infinite pierce.
    #[allow(clippy::too_many_arguments)]
    pub fn new_zenith_blade(
        id: EntityId,
        owner_id: EntityId,
        owner_pos: WorldPos,
        cursor_target: Vec2,
        damage: i32,
        knockback: f32,
        arc_offset: f32,
    ) -> Self {
        let total_ticks = 36;
        let mut body = PhysicsBody::new(owner_pos, Vec2::new(32.0, 32.0));
        body.velocity = Vec2::ZERO;
        body.gravity = 0.0;
        let (light, ignore_water) = catalog_light_and_water(ProjectileId(933));
        Self {
            id,
            proj_type: ProjectileId(933),
            damage,
            knockback,
            owner_id,
            penetrations: -1, // Infinite pierce
            lifetime_ticks: total_ticks + 2,
            rotation: 0.0,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: 0.0,
            pull_speed: 0.0,
            origin_pos: owner_pos,
            bounces_left: 0,
            target_cursor: Some(cursor_target),
            pass_through_tiles: true,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::ZenithBlade {
                cursor_target,
                elapsed_ticks: 0,
                total_ticks,
                arc_offset: if arc_offset.abs() < 1e-4 {
                    1.0
                } else {
                    arc_offset
                },
            },
        }
    }

    /// Spawns a firearm bullet configured for authentic Terraria bullet ammo types:
    /// - Musket Ball (`97`): standard linear bullet.
    /// - Meteor Shot (`234`): 1 tile bounce + 1 pierce (`penetrations = 2`).
    /// - Crystal Bullet (`515`): splits into crystal shard fragments on impact.
    /// - Chlorophyte Bullet (`1179`): active homing toward nearest hostile NPC within 360px.
    /// - Ichor Bullet (`1335`): marks hit target with Ichor (`-15` defense).
    /// - Luminite Bullet (`3567`): high-velocity piercing round (`penetrations = 4`).
    pub fn new_bullet(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        bullet_item_id: ItemId,
    ) -> Self {
        let (
            proj_type,
            kind,
            vel,
            penetrations,
            bounces_left,
            homing_range,
            inflicts_ichor,
            splits_on_impact,
        ) = match bullet_item_id.0 {
            234 => (
                ProjectileId(36),
                BulletKind::MeteorShot,
                velocity,
                2, // Hits first enemy + 1 pierce
                1, // 1 tile bounce
                0.0,
                false,
                false,
            ),
            515 => (
                ProjectileId(89),
                BulletKind::CrystalBullet,
                velocity,
                1,
                0,
                0.0,
                false,
                true,
            ),
            1179 => (
                ProjectileId(207),
                BulletKind::ChlorophyteBullet,
                velocity,
                1,
                0,
                360.0,
                false,
                false,
            ),
            1335 => (
                ProjectileId(279),
                BulletKind::IchorBullet,
                velocity,
                1,
                0,
                0.0,
                true,
                false,
            ),
            3567 => {
                let speed = (velocity.length() * 1.5).max(22.0);
                let boosted = velocity.normalize_or_zero() * speed;
                (
                    ProjectileId(638),
                    BulletKind::LuminiteBullet,
                    boosted,
                    4,
                    0,
                    0.0,
                    false,
                    false,
                )
            }
            _ => (
                ProjectileId(14),
                BulletKind::MusketBall,
                velocity,
                1,
                0,
                0.0,
                false,
                false,
            ),
        };

        let (light, ignore_water) = catalog_light_and_water(proj_type);
        let mut body = PhysicsBody::new(pos, Vec2::new(4.0, 4.0));
        body.velocity = vel;
        body.gravity = 0.0;
        Self {
            id,
            proj_type,
            damage,
            knockback: 2.0,
            owner_id,
            penetrations,
            lifetime_ticks: 600,
            rotation: vel.y.atan2(vel.x),
            body,
            active: true,
            hook_state: HookState::None,
            max_range: homing_range,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles: 0,
            destroys_tiles: false,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light,
            light_intensity: light,
            extra_updates: 0,
            ignore_water,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Bullet {
                kind,
                homing_range,
                inflicts_ichor,
                splits_on_impact,
            },
        }
    }

    /// Spawns a thrown explosive with authentic bounce physics and fuse countdown:
    /// - Grenade (`168`): `60` damage to enemies, NO tile blast (`blast_radius_tiles = 0`), fuse `180t`.
    /// - Bomb (`166`): `100` damage, tile radius `4`, destroys tiles, fuse `180t`.
    /// - Dynamite (`167`): `250` damage, tile radius `7`, destroys tiles, fuse `300t`.
    pub fn new_explosive(
        id: EntityId,
        owner_id: EntityId,
        pos: WorldPos,
        velocity: Vec2,
        item_id: ItemId,
    ) -> Self {
        let (proj_type, damage, knockback, blast_radius_tiles, destroys_tiles, fuse_ticks, dmg_rad) =
            match item_id.0 {
                166 => (ProjectileId(28), 100, 8.0, 4, true, 180, 100.0), // Bomb
                167 => (ProjectileId(29), 250, 10.0, 7, true, 300, 160.0), // Dynamite
                _ => (ProjectileId(30), 60, 8.0, 0, false, 180, 88.0),    // Grenade (168)
            };
        let mut body = PhysicsBody::new(pos, Vec2::new(14.0, 14.0));
        body.velocity = velocity;
        body.gravity = 0.25;
        Self {
            id,
            proj_type,
            damage,
            knockback,
            owner_id,
            penetrations: -1,
            lifetime_ticks: fuse_ticks,
            rotation: 0.0,
            body,
            active: true,
            hook_state: HookState::None,
            max_range: dmg_rad,
            pull_speed: 0.0,
            origin_pos: pos,
            bounces_left: 0,
            target_cursor: None,
            pass_through_tiles: false,
            blast_radius_tiles,
            destroys_tiles,
            motion: Default::default(),
            name: String::new(),
            ai_style: 0,
            friendly: true,
            hostile: false,
            light: 0.0,
            light_intensity: 0.0,
            extra_updates: 0,
            ignore_water: false,
            catalog_ai: false,
            ai_ticks: 0,
            ai_returning: false,
            anim_frame: 0,
            anim_counter: 0,
            behavior: ProjectileBehavior::Explosive {
                fuse_ticks,
                damage_radius_px: dmg_rad,
                detonated: false,
            },
        }
    }

    /// Constructs any of the 1,106 canonical Terraria 1.4.5.0 projectiles directly from
    /// [`crate::projectile_catalog::PROJECTILE_CATALOG`] and
    /// [`crate::proj_behavior_catalog::PROJ_BEHAVIOR_CATALOG`], populating exact dimensions,
    /// damage, knockback, penetration, tile collision, water drag flag, friendly/hostile flags,
    /// lifetime, `ai_style`, extra updates, and dynamic light intensity.
    #[allow(clippy::too_many_arguments)]
    pub fn from_catalog(
        id: EntityId,
        owner_id: EntityId,
        proj_type: u16,
        pos: WorldPos,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> Option<Self> {
        let row = crate::projectile_catalog::lookup_catalog_projectile(proj_type)?;
        let beh = crate::proj_behavior_catalog::lookup_proj_behavior(row.id);
        let safe_vel = Vec2::new(
            if velocity.x.is_finite() {
                velocity.x
            } else {
                0.0
            },
            if velocity.y.is_finite() {
                velocity.y
            } else {
                0.0
            },
        );
        let mut proj = Self::new(
            id,
            ProjectileId(i32::from(row.id)),
            pos,
            safe_vel,
            damage.max(0),
        );
        proj.owner_id = owner_id;
        proj.name = row.name.to_string();
        proj.ai_style = row.ai_style;
        proj.knockback = if knockback.is_finite() {
            knockback
        } else {
            0.0
        };
        proj.penetrations =
            beh.map_or_else(|| i32::from(row.penetrate), |b| i32::from(b.penetrate));
        proj.lifetime_ticks = beh
            .filter(|b| b.time_left > 0)
            .map_or_else(|| row.time_left.max(1) as u32, |b| u32::from(b.time_left));
        proj.pass_through_tiles = beh.map_or_else(|| !row.tile_collide(), |b| !b.tile_collide());
        proj.ignore_water = beh.map_or_else(|| row.ignore_water(), |b| b.ignore_water());
        proj.friendly = row.friendly();
        proj.hostile = row.hostile();
        let light = beh.map_or_else(
            || {
                if row.light.is_finite() {
                    row.light.max(0.0)
                } else {
                    0.0
                }
            },
            |b| b.light_f32(),
        );
        proj.light = light;
        proj.light_intensity = light;
        proj.extra_updates = beh.map_or(row.extra_updates, |b| b.extra_updates);
        proj.catalog_ai = true;
        let width = beh
            .filter(|b| b.width > 0)
            .map_or(row.width, |b| b.width)
            .max(1);
        let height = beh
            .filter(|b| b.height > 0)
            .map_or(row.height, |b| b.height)
            .max(1);
        proj.body.size = Vec2::new(f32::from(width), f32::from(height));
        proj.body.gravity = match row.ai_style {
            1 if row.arrow() => 0.12,
            2 | 24 | 30 | 93 | 163 | 199 | 200 => 0.15,
            15 | 69 => 0.30,
            10 | 14 | 16 | 17 | 25 | 32 | 33 | 49 | 61 | 68 | 149 => 0.22,
            _ => 0.0,
        };
        if row.ai_style == 8 {
            proj.bounces_left = 4;
        }
        if row.ai_style == 99 {
            proj.max_range = 220.0;
        } else if matches!(row.ai_style, 15 | 69) {
            proj.max_range = 200.0;
        } else if matches!(row.ai_style, 7 | 13) {
            proj.max_range = 360.0;
        }
        proj.rotation = if safe_vel.length_squared() > 1e-6 {
            safe_vel.y.atan2(safe_vel.x)
        } else {
            0.0
        };
        Some(proj)
    }

    /// Returns `true` if this projectile collides with solid tiles (`!self.pass_through_tiles`).
    #[inline]
    pub const fn tile_collide(&self) -> bool {
        !self.pass_through_tiles
    }

    /// Returns the homing acquisition radius (in pixels) for homing projectiles (e.g. `360.0`
    /// for Chlorophyte Bullet), or `0.0` if non-homing.
    #[inline]
    pub fn homing_range(&self) -> f32 {
        match self.behavior {
            ProjectileBehavior::Bullet { homing_range, .. } => homing_range,
            _ => 0.0,
        }
    }

    /// Returns `true` if this projectile marks hit targets with the Ichor debuff.
    #[inline]
    pub fn inflicts_ichor(&self) -> bool {
        matches!(
            self.behavior,
            ProjectileBehavior::Bullet {
                inflicts_ichor: true,
                ..
            }
        )
    }

    /// Returns `true` if this projectile splits into Crystal Shards on impact.
    #[inline]
    pub fn splits_into_crystal_shards(&self) -> bool {
        matches!(
            self.behavior,
            ProjectileBehavior::Bullet {
                splits_on_impact: true,
                ..
            }
        )
    }

    /// Returns `true` if this explosive's fuse has reached zero and detonated.
    #[inline]
    pub fn is_detonated(&self) -> bool {
        matches!(
            self.behavior,
            ProjectileBehavior::Explosive {
                detonated: true,
                ..
            }
        )
    }

    /// Spawns 3 Crystal Shard fragment projectiles (`ProjectileId 90`) on Crystal Bullet impact,
    /// each dealing 50% of the parent bullet's damage.
    pub fn spawn_crystal_shards<F>(&self, mut next_id: F) -> Vec<Projectile>
    where
        F: FnMut() -> EntityId,
    {
        if !self.splits_into_crystal_shards() {
            return Vec::new();
        }
        let shard_damage = (self.damage / 2).max(1);
        let base_angle = self.body.velocity.y.atan2(self.body.velocity.x) + std::f32::consts::PI;
        let offsets = [-0.55_f32, 0.0, 0.55];
        offsets
            .into_iter()
            .map(|delta| {
                let angle = base_angle + delta;
                let vel = Vec2::new(angle.cos(), angle.sin()) * 7.5;
                let mut shard = Projectile::new(
                    next_id(),
                    ProjectileId(90),
                    self.body.position,
                    vel,
                    shard_damage,
                );
                shard.owner_id = self.owner_id;
                shard.body.gravity = 0.08;
                shard.lifetime_ticks = 30;
                shard.penetrations = 1;
                shard.knockback = 1.0;
                shard
            })
            .collect()
    }

    /// Actively homes a homing bullet/projectile (such as Chlorophyte Bullet) toward the
    /// nearest alive hostile NPC within its homing range (`360 px`).
    /// Returns the locked target's [`EntityId`] when actively homing.
    pub fn step_homing_toward_npcs(&mut self, npcs: &[Npc]) -> Option<EntityId> {
        let range = self.homing_range();
        if !self.active || range <= 0.0 {
            return None;
        }
        let my_center = self.body.center();
        let max_dist_sq = range * range;
        let mut best: Option<(EntityId, Vec2, f32)> = None;
        for npc in npcs {
            if !npc.active || npc.hp <= 0 || npc.friendly || npc.town_npc || npc.dont_take_damage {
                continue;
            }
            let npc_center = npc.body.center();
            let dist_sq = npc_center.distance_squared(my_center);
            if dist_sq <= max_dist_sq && best.is_none_or(|(_, _, best_sq)| dist_sq < best_sq) {
                best = Some((npc.id, npc_center, dist_sq));
            }
        }
        let (target_id, target_center, _) = best?;
        let to_target = target_center - my_center;
        if to_target.length_squared() > 1e-4 {
            let speed = self.body.velocity.length().max(12.0);
            let desired_vel = to_target.normalize() * speed;
            // Responsive Chlorophyte steering preserving projectile speed
            let steered = self.body.velocity * 0.72 + desired_vel * 0.28;
            self.body.velocity = steered.normalize_or_zero() * speed;
            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
        }
        Some(target_id)
    }

    /// Steps projectile movement, updates rotation, and tests solid tile collisions.
    pub fn step(&mut self, world: &WorldMap, registry: &TileRegistry) {
        self.step_with_owner(world, registry, None);
    }

    /// Steps projectile movement with owner position awareness for grappling hooks,
    /// yoyos, boomerangs, flails, spears, and Zenith blades.
    pub fn step_with_owner(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        owner_pos: Option<WorldPos>,
    ) {
        let substeps = if self.extra_updates > 0 {
            1usize + (self.extra_updates as usize).min(6)
        } else if self.proj_type.0 == 5 {
            2
        } else {
            1
        };
        for _ in 0..substeps {
            self.step_once(world, registry, owner_pos);
            if !self.active {
                break;
            }
        }
        if self.proj_type.0 == 5 && self.lifetime_ticks == 0 {
            self.active = false;
        }
        if self.active {
            self.step_sprite_animation();
        }
    }

    /// Advances the projectile vertical spritesheet frame (`anim_frame`) modulo
    /// [`crate::sprite_frames::proj_sprite_frame_count`] every 4 simulation ticks.
    pub fn step_sprite_animation(&mut self) {
        let frame_count = crate::sprite_frames::proj_sprite_frame_count(
            i16::try_from(self.proj_type.0).unwrap_or(0),
        );
        if frame_count <= 1 {
            self.anim_frame = 0;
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
    }

    /// Steps generic Terraria `ProjAIStyleID` fallback physics for catalog-spawned projectiles.
    ///
    /// Covers Arrow/Gravity (`1`), Thrown/Arc (`2`), Boomerang (`3`), Magic/Straight
    /// (`4 | 8 | 9 | 27 | 29`), Flail (`15`), Spear (`19`), Minion (`26 | 62 | 66`),
    /// Yoyo (`99`), Whip (`165`), and clean default linear/gravity flight.
    /// Returns `true` when this method fully advanced the projectile for the current sub-step.
    pub fn step_catalog_projectile_ai(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        owner_pos: Option<WorldPos>,
    ) -> bool {
        let effective_style = if self.ai_style != 0 {
            self.ai_style
        } else {
            u16::try_from(self.proj_type.0)
                .ok()
                .and_then(crate::projectile_catalog::lookup_catalog_projectile)
                .map_or(0, |row| row.ai_style)
        };
        let family = ProjAiStyleFamily::from_ai_style(effective_style);
        let owner_center = owner_pos
            .map(|p| p.0 + Vec2::new(10.0, 21.0))
            .unwrap_or(self.origin_pos.0);
        self.ai_ticks = self.ai_ticks.saturating_add(1);

        let handled = match family {
            ProjAiStyleFamily::ArrowGravity => {
                self.body.velocity.y += self.body.gravity;
                if self.body.velocity.length_squared() > 1e-6 {
                    self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                }
                self.advance_linear_or_collide(world);
                true
            }
            ProjAiStyleFamily::ThrownArc => {
                let g = if self.body.gravity > 0.0 {
                    self.body.gravity
                } else {
                    0.15
                };
                self.body.velocity.y += g;
                self.rotation += 0.30;
                self.advance_linear_or_collide(world);
                true
            }
            ProjAiStyleFamily::Boomerang => {
                self.rotation += 0.40;
                if !self.ai_returning {
                    let next = self.body.position.0 + self.body.velocity;
                    let center = next + self.body.size * 0.5;
                    let tx = (center.x / TILE_SIZE).floor() as i32;
                    let ty = (center.y / TILE_SIZE).floor() as i32;
                    let hit_solid = !self.pass_through_tiles
                        && world
                            .get_tile(TilePos::new(tx, ty))
                            .is_some_and(|t| t.is_solid());
                    if hit_solid {
                        self.body.velocity = -self.body.velocity * 0.5;
                        self.ai_returning = true;
                    } else {
                        self.body.position = WorldPos(next);
                        if self.ai_ticks >= 28 {
                            self.ai_returning = true;
                        }
                    }
                } else {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 18.0 {
                        self.active = false;
                    } else {
                        let speed = self.body.velocity.length().max(11.0);
                        self.body.velocity = to_owner.normalize() * speed;
                        self.body.position.0 += self.body.velocity;
                    }
                }
                true
            }
            ProjAiStyleFamily::MagicStraight => {
                self.body.gravity = 0.0;
                if effective_style == 9 {
                    if let Some(target) = self.target_cursor {
                        let to_target = target - self.body.center();
                        if to_target.length_squared() > 1.0 {
                            let speed = self.body.velocity.length().max(6.0);
                            let desired = to_target.normalize() * speed;
                            self.body.velocity = self.body.velocity * 0.85 + desired * 0.15;
                        }
                    }
                } else if effective_style == 4 {
                    // Vilethorn / Nettle Burst stationary piercing segment
                    self.body.velocity *= 0.82;
                } else if matches!(effective_style, 36 | 51 | 55 | 71 | 102 | 169 | 181 | 194) {
                    // Homing / weaving magic orbs, bees, lost souls, typhoon, horsemen pumpkins
                    if let Some(target) = self.target_cursor {
                        let to_target = target - self.body.center();
                        if to_target.length_squared() > 1.0 {
                            let speed = self.body.velocity.length().max(5.5);
                            let desired = to_target.normalize() * speed;
                            self.body.velocity = self.body.velocity.lerp(desired, 0.10);
                        }
                    } else if self.body.velocity.length_squared() > 1e-4 {
                        let dir = self.body.velocity.normalize();
                        let perp = Vec2::new(-dir.y, dir.x);
                        let wave = (self.ai_ticks as f32 * 0.22).sin() * 0.35;
                        self.body.velocity = (self.body.velocity + perp * wave)
                            .clamp_length_max(self.body.velocity.length().max(6.0));
                    }
                }
                if self.body.velocity.length_squared() > 1e-6 {
                    self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                }
                self.advance_linear_or_collide(world);
                true
            }
            ProjAiStyleFamily::Flail => {
                self.origin_pos = WorldPos(owner_center);
                self.rotation += 0.25;
                let max_reach = if self.max_range > 1.0 {
                    self.max_range
                } else {
                    200.0
                };
                if !self.ai_returning {
                    let prev_vel = self.body.velocity;
                    terraria_physics::prelude::CollisionSolver::step(
                        &mut self.body,
                        world,
                        registry,
                    );
                    if self.body.against_wall_left || self.body.against_wall_right {
                        self.body.velocity.x = -prev_vel.x * 0.55;
                    }
                    if self.body.on_ground {
                        self.body.velocity.x *= 0.85;
                        self.body.velocity.y = if prev_vel.y > 0.5 {
                            -prev_vel.y * 0.45
                        } else {
                            0.0
                        };
                    }
                    if self.body.center().distance(owner_center) >= max_reach || self.ai_ticks >= 28
                    {
                        self.ai_returning = true;
                    }
                } else {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 20.0 {
                        self.active = false;
                    } else {
                        self.body.velocity = to_owner.normalize() * 14.0;
                        self.body.position.0 += self.body.velocity;
                    }
                }
                true
            }
            ProjAiStyleFamily::Spear => {
                let use_time = 24u32;
                let aim = if self.body.velocity.length_squared() > 1e-6 {
                    self.body.velocity.normalize()
                } else {
                    Vec2::new(self.rotation.cos(), self.rotation.sin())
                };
                let progress = (self.ai_ticks as f32 / use_time as f32).clamp(0.0, 1.0);
                let extension = (progress * std::f32::consts::PI).sin() * 72.0;
                self.body.position =
                    WorldPos(owner_center + aim * extension - self.body.size * 0.5);
                self.rotation = aim.y.atan2(aim.x) + std::f32::consts::FRAC_PI_4;
                if self.ai_ticks >= use_time {
                    self.active = false;
                }
                true
            }
            ProjAiStyleFamily::Minion => {
                self.body.gravity = 0.0;
                let phase = self.ai_ticks as f32 * 0.12;
                let idle_slot = if matches!(effective_style, 121 | 174) {
                    // Stardust Dragon / Worm Pets: smooth figure-8 orbit around owner
                    owner_center + Vec2::new(phase.cos() * 44.0, -32.0 + (phase * 2.0).sin() * 20.0)
                } else if matches!(effective_style, 11 | 90 | 124) {
                    // Shadow Orb / Fairies / Magic Lantern / Light Pets: gentle shoulder hover
                    owner_center + Vec2::new(-32.0, -40.0 + (phase * 0.6).sin() * 6.0)
                } else {
                    owner_center + Vec2::new(-28.0 + phase.cos() * 12.0, -34.0 + phase.sin() * 8.0)
                };
                let to_slot = idle_slot - self.body.center();
                let desired = to_slot.clamp_length_max(7.5);
                self.body.velocity = self.body.velocity.lerp(desired, 0.22);
                self.body.position.0 += self.body.velocity;
                if self.body.velocity.length_squared() > 1e-4 {
                    self.rotation = self.body.velocity.x * 0.04;
                }
                true
            }
            ProjAiStyleFamily::Yoyo => {
                self.origin_pos = WorldPos(owner_center);
                self.rotation += 0.45;
                let max_reach = if self.max_range > 1.0 {
                    self.max_range
                } else {
                    220.0
                };
                if self.lifetime_ticks <= 20 {
                    self.ai_returning = true;
                }
                if self.ai_returning {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 18.0 {
                        self.active = false;
                    } else {
                        self.body.velocity = to_owner.normalize() * 14.0;
                        self.body.position.0 += self.body.velocity;
                    }
                } else {
                    let cursor = self
                        .target_cursor
                        .unwrap_or(owner_center + Vec2::new(80.0, 0.0));
                    let goal = owner_center + (cursor - owner_center).clamp_length_max(max_reach);
                    let to_goal = goal - self.body.center();
                    let desired = to_goal.clamp_length_max(12.0);
                    self.body.velocity = self.body.velocity.lerp(desired, 0.28);
                    let next_center = self.body.center() + self.body.velocity;
                    let clamped_center =
                        owner_center + (next_center - owner_center).clamp_length_max(max_reach);
                    self.body.position = WorldPos(clamped_center - self.body.size * 0.5);
                }
                true
            }
            ProjAiStyleFamily::Whip => {
                let swing_ticks = 18u32;
                let aim = if self.body.velocity.length_squared() > 1e-6 {
                    self.body.velocity.normalize()
                } else {
                    Vec2::X
                };
                let progress = (self.ai_ticks as f32 / swing_ticks as f32).clamp(0.0, 1.0);
                let reach = (progress * std::f32::consts::PI).sin() * 112.0;
                let perp = Vec2::new(-aim.y, aim.x);
                let arc = (progress * std::f32::consts::TAU).sin() * 14.0;
                self.body.position =
                    WorldPos(owner_center + aim * reach + perp * arc - self.body.size * 0.5);
                self.rotation = aim.y.atan2(aim.x);
                if self.ai_ticks >= swing_ticks {
                    self.active = false;
                }
                true
            }
            ProjAiStyleFamily::GrapplingHook => {
                self.body.gravity = 0.0;
                self.origin_pos = WorldPos(owner_center);
                if effective_style == 7 && self.ai_ticks < 360 {
                    // Authentic Terraria AI_007_GrapplingHooks keeps timeLeft alive while flying/latched
                    self.lifetime_ticks = self.lifetime_ticks.max(10);
                }
                let max_reach = if self.max_range > 1.0 {
                    self.max_range
                } else {
                    360.0
                };
                if !self.ai_returning {
                    let next = self.body.position.0 + self.body.velocity;
                    let center = next + self.body.size * 0.5;
                    let tx = (center.x / TILE_SIZE).floor() as i32;
                    let ty = (center.y / TILE_SIZE).floor() as i32;
                    let hit_solid = world
                        .get_tile(TilePos::new(tx, ty))
                        .is_some_and(|t| t.is_solid());
                    if hit_solid {
                        if effective_style == 7 {
                            // Grappling hook latches firmly into solid block
                            self.body.velocity = Vec2::ZERO;
                        } else {
                            // Harpoon / Golem Fist reverses immediately on wall impact
                            self.ai_returning = true;
                        }
                    } else {
                        self.body.position = WorldPos(next);
                        if self.body.center().distance(owner_center) >= max_reach {
                            self.ai_returning = true;
                        }
                    }
                    let delta = self.body.center() - owner_center;
                    if delta.length_squared() > 1e-4 {
                        self.rotation = delta.y.atan2(delta.x);
                    }
                } else {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 20.0 {
                        self.active = false;
                    } else {
                        self.body.velocity = to_owner.normalize() * 16.0;
                        self.body.position.0 += self.body.velocity;
                    }
                }
                true
            }
            ProjAiStyleFamily::FallingBlock => {
                if self.body.gravity <= 0.0 {
                    self.body.gravity = 0.22;
                }
                let prev_vel = self.body.velocity;
                terraria_physics::prelude::CollisionSolver::step(&mut self.body, world, registry);
                let restitution = match effective_style {
                    149 => 0.55, // Golf Ball
                    32 => 0.72,  // Beach Ball
                    25 => 0.35,  // Boulder
                    _ => 0.15,   // Falling Sand / Tombstone
                };
                let drag = match effective_style {
                    149 => 0.97,
                    25 | 32 => 0.96,
                    _ => 0.82,
                };
                if self.body.against_wall_left || self.body.against_wall_right {
                    self.body.velocity.x = -prev_vel.x * restitution;
                }
                if self.body.on_ground {
                    self.body.velocity.x *= drag;
                    if prev_vel.y > 0.8 && restitution > 0.2 {
                        self.body.velocity.y = -prev_vel.y * restitution;
                    }
                    if self.body.velocity.x.abs() < 0.05 {
                        self.body.velocity.x = 0.0;
                    }
                }
                self.rotation += self.body.velocity.x * 0.08;
                true
            }
            ProjAiStyleFamily::Explosive => {
                match effective_style {
                    34 => {
                        // Firework Rocket accelerates upward until fuse expires
                        self.body.gravity = 0.0;
                        self.body.velocity.y = (self.body.velocity.y - 0.14).max(-12.0);
                        self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        self.advance_linear_or_collide(world);
                    }
                    70 => {
                        // Flairon / Explosive Bubble floats gently with drag
                        self.body.gravity = 0.0;
                        self.body.velocity *= 0.96;
                        self.body.velocity.y -= 0.04;
                        self.advance_linear_or_collide(world);
                    }
                    _ => {
                        // Bombs (16), Glowsticks/Spiky Balls (14), Flares (33), Explosive Bunny (49),
                        // Molotov (68), Celeb2 Rockets (147)
                        if self.body.gravity <= 0.0 && effective_style != 147 {
                            self.body.gravity = 0.22;
                        }
                        if effective_style == 147 {
                            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                            self.advance_linear_or_collide(world);
                        } else {
                            let prev_vel = self.body.velocity;
                            terraria_physics::prelude::CollisionSolver::step(
                                &mut self.body,
                                world,
                                registry,
                            );
                            if self.body.against_wall_left || self.body.against_wall_right {
                                self.body.velocity.x = -prev_vel.x * 0.45;
                            }
                            if self.body.on_ground {
                                self.body.velocity.x *= 0.85;
                                if prev_vel.y > 1.0 {
                                    self.body.velocity.y = -prev_vel.y * 0.40;
                                }
                            }
                            self.rotation += self.body.velocity.x * 0.10;
                        }
                    }
                }
                true
            }
            ProjAiStyleFamily::HeldTool => {
                self.body.gravity = 0.0;
                let aim = if self.body.velocity.length_squared() > 1e-6 {
                    self.body.velocity.normalize()
                } else {
                    Vec2::new(self.rotation.cos(), self.rotation.sin())
                };
                let reach = match effective_style {
                    20 | 75 | 150 => 28.0, // Drills, Chainsaws, Held Lasers, Golf Club Helper
                    _ => 42.0,             // Arkhalis, Monk Staff, Terra Blade / Excalibur swings
                };
                self.body.position = WorldPos(owner_center + aim * reach - self.body.size * 0.5);
                self.rotation = aim.y.atan2(aim.x);
                if matches!(effective_style, 152 | 168 | 188 | 189 | 190 | 198 | 201)
                    && self.ai_ticks >= 22
                {
                    self.active = false;
                }
                true
            }
            ProjAiStyleFamily::Bobber => {
                self.origin_pos = WorldPos(owner_center);
                let in_liquid = world
                    .get_tile(WorldPos(self.body.center()).to_tile_pos())
                    .is_some_and(|t| t.liquid().1 > 0);
                if in_liquid {
                    // Authentic water buoyancy & gentle surface bobbing
                    self.body.gravity = 0.0;
                    let bob = (self.ai_ticks as f32 * 0.14).sin() * 0.35;
                    self.body.velocity.x *= 0.85;
                    self.body.velocity.y = (self.body.velocity.y - 0.35 + bob).clamp(-2.5, 2.5);
                    self.body.position.0 += self.body.velocity;
                } else {
                    if self.body.gravity <= 0.0 {
                        self.body.gravity = 0.22;
                    }
                    terraria_physics::prelude::CollisionSolver::step(
                        &mut self.body,
                        world,
                        registry,
                    );
                    if self.body.on_ground {
                        self.body.velocity.x *= 0.75;
                    }
                }
                true
            }
            ProjAiStyleFamily::Sentry => {
                if matches!(effective_style, 120 | 123) {
                    // Floating sentries (Stardust Guardian, Lunar Portal, Rainbow Crystal)
                    self.body.gravity = 0.0;
                    self.body.velocity.x *= 0.85;
                    self.body.velocity.y = (self.ai_ticks as f32 * 0.08).sin() * 0.4;
                    self.body.position.0 += self.body.velocity;
                } else {
                    // Grounded turrets (Frost Hydra, Spider Turret, DD2 Towers, Barnacle)
                    if self.body.gravity <= 0.0 {
                        self.body.gravity = 0.25;
                    }
                    self.body.velocity.x *= 0.70;
                    terraria_physics::prelude::CollisionSolver::step(
                        &mut self.body,
                        world,
                        registry,
                    );
                }
                true
            }
            ProjAiStyleFamily::MultiSegment => {
                match effective_style {
                    5 => {
                        // Starfury / Falling Star: rapid skyfall & spin
                        self.body.gravity = 0.0;
                        self.body.velocity.y = (self.body.velocity.y + 0.08).min(18.0);
                        self.rotation += 0.25;
                        self.advance_linear_or_collide(world);
                    }
                    18 | 56 => {
                        // Demon Scythe / Death Sickle / Flaming Scythe: spin & exponential acceleration
                        self.body.gravity = 0.0;
                        self.rotation += 0.35;
                        if self.ai_ticks >= 15 && self.body.velocity.length_squared() > 1e-4 {
                            self.body.velocity = (self.body.velocity * 1.05).clamp_length_max(16.0);
                        }
                        self.advance_linear_or_collide(world);
                    }
                    6 | 23 | 31 | 38 | 60 | 136 => {
                        // Powders, Flamethrowers, Clentaminator Sprays, Water Gun: dispersing mist
                        self.body.gravity = 0.0;
                        self.body.velocity *= 0.94;
                        self.advance_linear_or_collide(world);
                    }
                    125 | 159 | 160 | 173 => {
                        // Kites, Wire Kite, Paper Airplane, Lasting Rainbow: gliding wind wave
                        self.body.gravity = 0.0;
                        let wave = (self.ai_ticks as f32 * 0.12).sin() * 0.8;
                        self.body.velocity.y = self.body.velocity.y * 0.90 + wave * 0.10;
                        if self.body.velocity.length_squared() > 1e-6 {
                            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        }
                        self.advance_linear_or_collide(world);
                    }
                    64 | 87 | 89 | 111 | 114 | 127 | 128 | 135 | 139 | 145 | 153 | 154 | 157 => {
                        // Tornadoes, Portals, Auras, Clinger Wall, Sharp Tears: stationed field pulse
                        self.body.gravity = 0.0;
                        self.body.velocity *= 0.85;
                        self.rotation += 0.10;
                        self.body.position.0 += self.body.velocity;
                    }
                    _ => {
                        self.body.velocity.y += self.body.gravity;
                        if self.body.velocity.length_squared() > 1e-6 {
                            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        }
                        self.advance_linear_or_collide(world);
                    }
                }
                true
            }
            ProjAiStyleFamily::DefaultFlight => {
                self.body.velocity.y += self.body.gravity;
                if self.body.velocity.length_squared() > 1e-6 {
                    self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                }
                self.advance_linear_or_collide(world);
                true
            }
        };

        if !self.body.velocity.x.is_finite() {
            self.body.velocity.x = 0.0;
        }
        if !self.body.velocity.y.is_finite() {
            self.body.velocity.y = 0.0;
        }
        if !self.body.position.x().is_finite() || !self.body.position.y().is_finite() {
            self.body.position = self.origin_pos;
        }
        if !self.rotation.is_finite() {
            self.rotation = 0.0;
        }
        handled
    }

    fn advance_linear_or_collide(&mut self, world: &WorldMap) {
        let next_x = self.body.position.x() + self.body.velocity.x;
        let next_y = self.body.position.y() + self.body.velocity.y;
        let center_x = next_x + self.body.size.x * 0.5;
        let center_y = next_y + self.body.size.y * 0.5;
        let tx = (center_x / TILE_SIZE).floor() as i32;
        let ty = (center_y / TILE_SIZE).floor() as i32;

        if !self.pass_through_tiles {
            if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                if tile.is_solid() {
                    if self.bounces_left > 0 {
                        self.bounces_left -= 1;
                        let curr_tx = ((self.body.position.x() + self.body.size.x * 0.5)
                            / TILE_SIZE)
                            .floor() as i32;
                        let curr_ty = ((self.body.position.y() + self.body.size.y * 0.5)
                            / TILE_SIZE)
                            .floor() as i32;
                        let mut flipped = false;
                        if tx != curr_tx {
                            self.body.velocity.x = -self.body.velocity.x;
                            flipped = true;
                        }
                        if ty != curr_ty {
                            self.body.velocity.y = -self.body.velocity.y;
                            flipped = true;
                        }
                        if !flipped {
                            self.body.velocity = -self.body.velocity;
                        }
                        if self.body.velocity.length_squared() > 1e-6 {
                            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        }
                        return;
                    } else {
                        self.active = false;
                        return;
                    }
                }
            }
        }
        self.body.position = WorldPos::new(next_x, next_y);
    }

    /// Steps behavior-specific archetypes. Returns `true` when this handler fully processed the tick.
    fn step_behavior(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        owner_pos: Option<WorldPos>,
    ) -> bool {
        let owner_center = owner_pos
            .map(|p| p.0 + Vec2::new(10.0, 21.0))
            .unwrap_or(self.origin_pos.0);

        match self.behavior {
            ProjectileBehavior::Standard | ProjectileBehavior::Bullet { .. } => false,
            ProjectileBehavior::SkyFall { target_y } => {
                // Passes through ceiling tiles until reaching cursor Y, then collides normally.
                self.pass_through_tiles = self.body.center().y < target_y;
                false
            }
            ProjectileBehavior::Yoyo {
                max_reach,
                mut remaining_spin_ticks,
                mut returning,
            } => {
                self.origin_pos = WorldPos(owner_center);
                self.rotation += 0.45;
                if !returning {
                    if remaining_spin_ticks > 1 {
                        remaining_spin_ticks -= 1;
                    } else {
                        remaining_spin_ticks = 0;
                        returning = true;
                    }
                }
                if returning {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 18.0 {
                        self.active = false;
                    } else {
                        self.body.velocity = to_owner.normalize() * 16.0;
                        self.body.position.0 += self.body.velocity;
                    }
                } else {
                    let cursor = self.target_cursor.unwrap_or(owner_center);
                    let goal = owner_center + (cursor - owner_center).clamp_length_max(max_reach);
                    let to_goal = goal - self.body.center();
                    let desired_vel = to_goal.clamp_length_max(14.0);
                    self.body.velocity = self.body.velocity.lerp(desired_vel, 0.30);

                    let next_pos = self.body.position.0 + self.body.velocity;
                    let next_center = next_pos + self.body.size * 0.5;
                    let tx = (next_center.x / TILE_SIZE).floor() as i32;
                    let ty = (next_center.y / TILE_SIZE).floor() as i32;
                    let blocked = world
                        .get_tile(TilePos::new(tx, ty))
                        .is_some_and(|t| t.is_solid());
                    if blocked {
                        self.body.velocity = -self.body.velocity * 0.35;
                    } else {
                        let clamped_center =
                            owner_center + (next_center - owner_center).clamp_length_max(max_reach);
                        self.body.position = WorldPos(clamped_center - self.body.size * 0.5);
                    }
                }
                self.behavior = ProjectileBehavior::Yoyo {
                    max_reach,
                    remaining_spin_ticks,
                    returning,
                };
                true
            }
            ProjectileBehavior::Boomerang {
                mut outbound_ticks_left,
                mut returning,
                return_speed,
            } => {
                self.rotation += 0.40;
                if !returning {
                    let next_x = self.body.position.x() + self.body.velocity.x;
                    let next_y = self.body.position.y() + self.body.velocity.y;
                    let center_x = next_x + self.body.size.x * 0.5;
                    let center_y = next_y + self.body.size.y * 0.5;
                    let tx = (center_x / TILE_SIZE).floor() as i32;
                    let ty = (center_y / TILE_SIZE).floor() as i32;
                    let hit_solid = world
                        .get_tile(TilePos::new(tx, ty))
                        .is_some_and(|t| t.is_solid());
                    if hit_solid {
                        self.body.velocity = -self.body.velocity * 0.5;
                        returning = true;
                    } else {
                        self.body.position = WorldPos::new(next_x, next_y);
                        if outbound_ticks_left > 1 {
                            outbound_ticks_left -= 1;
                        } else {
                            outbound_ticks_left = 0;
                            returning = true;
                        }
                    }
                } else {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 18.0 {
                        self.active = false;
                    } else {
                        self.body.velocity = to_owner.normalize() * return_speed;
                        self.body.position.0 += self.body.velocity;
                    }
                }
                self.behavior = ProjectileBehavior::Boomerang {
                    outbound_ticks_left,
                    returning,
                    return_speed,
                };
                true
            }
            ProjectileBehavior::Flail {
                max_reach,
                mut retracting,
                mut launch_ticks,
                mut bounces,
                retract_speed,
            } => {
                self.origin_pos = WorldPos(owner_center);
                self.rotation += 0.25;
                if !retracting {
                    launch_ticks += 1;
                    let prev_vel = self.body.velocity;
                    terraria_physics::prelude::CollisionSolver::step(
                        &mut self.body,
                        world,
                        registry,
                    );
                    let mut collided = false;
                    if self.body.against_wall_left || self.body.against_wall_right {
                        self.body.velocity.x = -prev_vel.x * 0.55;
                        collided = true;
                    }
                    if self.body.on_ground {
                        self.body.velocity.x *= 0.85;
                        self.body.velocity.y = if prev_vel.y > 0.5 {
                            -prev_vel.y * 0.45
                        } else {
                            0.0
                        };
                        collided = true;
                    }
                    if collided {
                        bounces = bounces.saturating_add(1);
                    }
                    if self.body.center().distance(owner_center) >= max_reach
                        || launch_ticks >= 28
                        || bounces >= 2
                    {
                        retracting = true;
                    }
                } else {
                    let to_owner = owner_center - self.body.center();
                    if to_owner.length() < 20.0 {
                        self.active = false;
                    } else {
                        self.body.velocity = to_owner.normalize() * retract_speed;
                        self.body.position.0 += self.body.velocity;
                    }
                }
                self.behavior = ProjectileBehavior::Flail {
                    max_reach,
                    retracting,
                    launch_ticks,
                    bounces,
                    retract_speed,
                };
                true
            }
            ProjectileBehavior::Spear {
                aim,
                mut elapsed_ticks,
                use_time,
                max_reach,
            } => {
                elapsed_ticks += 1;
                let progress = (elapsed_ticks as f32 / use_time.max(1) as f32).clamp(0.0, 1.0);
                let extension = (progress * std::f32::consts::PI).sin() * max_reach;
                self.body.position =
                    WorldPos(owner_center + aim * extension - self.body.size * 0.5);
                self.rotation = aim.y.atan2(aim.x) + std::f32::consts::FRAC_PI_4;
                if elapsed_ticks >= use_time {
                    self.active = false;
                }
                self.behavior = ProjectileBehavior::Spear {
                    aim,
                    elapsed_ticks,
                    use_time,
                    max_reach,
                };
                true
            }
            ProjectileBehavior::ZenithBlade {
                cursor_target,
                mut elapsed_ticks,
                total_ticks,
                arc_offset,
            } => {
                elapsed_ticks += 1;
                let progress = (elapsed_ticks as f32 / total_ticks.max(1) as f32).clamp(0.0, 1.0);
                let mut axis = cursor_target - owner_center;
                if axis.length_squared() < 1.0 {
                    axis = Vec2::new(120.0, 0.0);
                }
                let midpoint = owner_center + axis * 0.5;
                let semi_major = axis * 0.5;
                let perp = Vec2::new(-axis.y, axis.x).normalize_or_zero();
                let semi_minor = (axis.length() * 0.30).clamp(32.0, 160.0) * arc_offset;
                let theta = progress * std::f32::consts::TAU;
                let blade_center =
                    midpoint - semi_major * theta.cos() + perp * (semi_minor * theta.sin());
                self.body.velocity = blade_center - self.body.center();
                self.body.position = WorldPos(blade_center - self.body.size * 0.5);
                self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                if elapsed_ticks >= total_ticks {
                    self.active = false;
                }
                self.behavior = ProjectileBehavior::ZenithBlade {
                    cursor_target,
                    elapsed_ticks,
                    total_ticks,
                    arc_offset,
                };
                true
            }
            ProjectileBehavior::Explosive {
                mut fuse_ticks,
                damage_radius_px,
                mut detonated,
            } => {
                let velocity = self.body.velocity;
                terraria_physics::prelude::CollisionSolver::step(&mut self.body, world, registry);
                if self.body.against_wall_left || self.body.against_wall_right {
                    self.body.velocity.x = -velocity.x * 0.5;
                }
                if self.body.on_ground {
                    self.body.velocity.x *= 0.96;
                    self.body.velocity.y = if velocity.y > 1.0 {
                        -velocity.y * 0.35
                    } else {
                        0.0
                    };
                }
                self.rotation += self.body.velocity.x * 0.04;
                if fuse_ticks > 1 {
                    fuse_ticks -= 1;
                } else {
                    fuse_ticks = 0;
                    detonated = true;
                }
                self.behavior = ProjectileBehavior::Explosive {
                    fuse_ticks,
                    damage_radius_px,
                    detonated,
                };
                true
            }
        }
    }

    fn step_once(
        &mut self,
        world: &WorldMap,
        _registry: &TileRegistry,
        owner_pos: Option<WorldPos>,
    ) {
        if !self.active {
            return;
        }

        if self.lifetime_ticks > 0 {
            self.lifetime_ticks -= 1;
        } else {
            self.active = false;
            return;
        }

        if self.step_behavior(world, _registry, owner_pos) {
            return;
        }

        if self.blast_radius_tiles > 0 {
            let velocity = self.body.velocity;
            terraria_physics::prelude::CollisionSolver::step(&mut self.body, world, _registry);
            if self.body.against_wall_left || self.body.against_wall_right {
                self.body.velocity.x = -velocity.x * 0.5;
            }
            if self.body.on_ground {
                self.body.velocity.x *= 0.96;
                self.body.velocity.y = if velocity.y > 1.0 {
                    -velocity.y * 0.35
                } else {
                    0.0
                };
            }
            self.rotation += self.body.velocity.x * 0.04;
            return;
        }

        if self.step_special_motion(world, _registry, owner_pos) {
            return;
        }

        if self.catalog_ai
            && matches!(self.behavior, ProjectileBehavior::Standard)
            && self.hook_state == HookState::None
            && self.step_catalog_projectile_ai(world, _registry, owner_pos)
        {
            return;
        }

        // Special handling for grappling hooks
        if self.hook_state != HookState::None {
            if let Some(o_pos) = owner_pos {
                self.origin_pos = o_pos;
            }
            match self.hook_state {
                HookState::Flying => {
                    let next_x = self.body.position.x() + self.body.velocity.x;
                    let next_y = self.body.position.y() + self.body.velocity.y;

                    let center_x = next_x + self.body.size.x * 0.5;
                    let center_y = next_y + self.body.size.y * 0.5;
                    let tx = (center_x / TILE_SIZE).floor() as i32;
                    let ty = (center_y / TILE_SIZE).floor() as i32;

                    if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                        if tile.is_solid() {
                            // Hook latched onto solid tile!
                            self.hook_state = HookState::Latched { tx, ty };
                            self.body.velocity = Vec2::ZERO;
                            self.body.position = WorldPos::new(
                                tx as f32 * TILE_SIZE + 3.0,
                                ty as f32 * TILE_SIZE + 3.0,
                            );
                            return;
                        }
                    }

                    // Check distance from launch origin
                    let dist = (Vec2::new(next_x, next_y) - self.origin_pos.0).length();
                    if dist >= self.max_range {
                        self.hook_state = HookState::Retracting;
                    } else {
                        self.body.position = WorldPos::new(next_x, next_y);
                    }
                }
                HookState::Retracting => {
                    let target_pos = owner_pos.unwrap_or(self.origin_pos);
                    let to_owner = target_pos.0 - self.body.position.0;
                    let dist = to_owner.length();
                    if dist < 16.0 {
                        // Reached owner, despawn
                        self.active = false;
                    } else {
                        let retract_vel = to_owner.normalize() * 13.5;
                        self.body.position = WorldPos::new(
                            self.body.position.x() + retract_vel.x,
                            self.body.position.y() + retract_vel.y,
                        );
                    }
                }
                HookState::Latched { tx, ty } => {
                    // Check if latched tile was broken / mined away
                    if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                        if !tile.is_solid() {
                            self.hook_state = HookState::Retracting;
                        }
                    } else {
                        self.hook_state = HookState::Retracting;
                    }
                }
                HookState::None => {}
            }
            return;
        }

        // Steering for Magic Missile (only on Standard behavior)
        if matches!(self.behavior, ProjectileBehavior::Standard) {
            if let Some(target) = self.target_cursor {
                let to_target = target - self.body.position.0;
                if to_target.length_squared() > 1.0 {
                    let current_speed = self.body.velocity.length().max(4.0);
                    let desired_vel = to_target.normalize() * current_speed;
                    self.body.velocity = self.body.velocity * 0.86 + desired_vel * 0.14;
                }
            }
        }

        // Standard ballistic projectile logic
        self.extinguish_arrow_in_liquid(world);
        self.body.velocity.y += self.body.gravity;

        if matches!(
            self.proj_type.0,
            1 | 2 | 4 | 5 | 14 | 36 | 89 | 132 | 207 | 279 | 502 | 503 | 638
        ) || self.proj_type.0 == 20
            || self.proj_type.0 == 27
            || self.proj_type.0 == 16
            || (121..=125).contains(&self.proj_type.0)
            || self.proj_type.0 == 270
        {
            self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
        } else if self.proj_type.0 == 3 {
            self.rotation += 0.35;
        }

        let next_x = self.body.position.x() + self.body.velocity.x;
        let next_y = self.body.position.y() + self.body.velocity.y;

        let center_x = next_x + self.body.size.x * 0.5;
        let center_y = next_y + self.body.size.y * 0.5;
        let tx = (center_x / TILE_SIZE).floor() as i32;
        let ty = (center_y / TILE_SIZE).floor() as i32;

        if !self.pass_through_tiles {
            if let Some(tile) = world.get_tile(TilePos::new(tx, ty)) {
                if tile.is_solid() {
                    if self.bounces_left > 0 {
                        self.bounces_left -= 1;
                        let curr_tx = ((self.body.position.x() + self.body.size.x * 0.5)
                            / TILE_SIZE)
                            .floor() as i32;
                        let curr_ty = ((self.body.position.y() + self.body.size.y * 0.5)
                            / TILE_SIZE)
                            .floor() as i32;
                        let mut flipped = false;
                        if tx != curr_tx {
                            self.body.velocity.x = -self.body.velocity.x;
                            flipped = true;
                        }
                        if ty != curr_ty {
                            self.body.velocity.y = -self.body.velocity.y;
                            flipped = true;
                        }
                        if !flipped {
                            self.body.velocity = -self.body.velocity;
                        }
                        self.rotation = self.body.velocity.y.atan2(self.body.velocity.x);
                        return;
                    } else {
                        self.active = false;
                        return;
                    }
                }
            }
        }

        self.body.position = WorldPos::new(next_x, next_y);
        self.extinguish_arrow_in_liquid(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::TileId;
    use terraria_world::tile::Tile;

    #[test]
    fn test_arrow_ballistic_flight_and_tile_impact() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        // Solid block at tile (10, 5)
        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1)); // Stone
        world.set_tile(TilePos::new(10, 5), solid);

        let start_pos = WorldPos::new(5.0 * TILE_SIZE, 5.0 * TILE_SIZE);
        let mut arrow = Projectile::new_arrow(
            EntityId(1),
            EntityId(0),
            start_pos,
            Vec2::new(16.0, 0.0), // Fast horizontal shot
            12,
            3.0,
        );

        assert!(arrow.active);
        assert_eq!(arrow.penetrations, 1);

        // Fly towards tile 10
        for _ in 0..10 {
            arrow.step(&world, &registry);
            if !arrow.active {
                break;
            }
        }

        // Arrow must hit the stone block and despawn
        assert!(!arrow.active, "Arrow must despawn upon solid tile impact");
    }

    #[test]
    fn test_shuriken_pierce_and_spin() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut shuriken = Projectile::new_shuriken(
            EntityId(2),
            EntityId(0),
            WorldPos::new(100.0, 100.0),
            Vec2::new(5.0, -2.0),
            10,
            2.0,
        );

        assert_eq!(shuriken.penetrations, 4);
        let initial_rot = shuriken.rotation;
        shuriken.step(&world, &registry);
        assert!(
            shuriken.rotation > initial_rot,
            "Shuriken must spin while flying"
        );
    }

    #[test]
    fn test_grappling_hook_latch_and_retract() {
        let world = WorldMap::new(30, 30);
        let registry = TileRegistry::new();

        // Place a solid wall at tile (12, 5)
        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1)); // Stone
        world.set_tile(TilePos::new(12, 5), solid);

        let start_pos = WorldPos::new(2.0 * TILE_SIZE, 5.0 * TILE_SIZE);
        let mut hook = Projectile::new_grappling_hook(
            EntityId(10),
            EntityId(1),
            start_pos,
            Vec2::new(1.0, 0.0),
            ProjectileId::HOOK,
        );

        assert_eq!(hook.hook_state, HookState::Flying);
        assert_eq!(hook.body.gravity, 0.0);

        // Fly towards tile (12, 5)
        for _ in 0..20 {
            hook.step_with_owner(&world, &registry, Some(start_pos));
            if matches!(hook.hook_state, HookState::Latched { .. }) {
                break;
            }
        }

        // Must latch onto tile (12, 5)
        assert_eq!(
            hook.hook_state,
            HookState::Latched { tx: 12, ty: 5 },
            "Grappling hook must latch onto solid block"
        );

        // If the tile is destroyed, hook must retract
        world.set_tile(TilePos::new(12, 5), Tile::EMPTY);
        hook.step_with_owner(&world, &registry, Some(start_pos));
        assert_eq!(hook.hook_state, HookState::Retracting);

        // Retract back to owner position until despawned
        for _ in 0..30 {
            hook.step_with_owner(&world, &registry, Some(start_pos));
            if !hook.active {
                break;
            }
        }
        assert!(!hook.active, "Hook must despawn once retracted to owner");
    }

    #[test]
    fn test_grappling_hook_max_range_retraction() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let start_pos = WorldPos::new(100.0, 100.0);

        let mut hook = Projectile::new_grappling_hook(
            EntityId(11),
            EntityId(1),
            start_pos,
            Vec2::new(1.0, 0.0),
            ProjectileId::HOOK,
        );

        assert_eq!(hook.max_range, 300.0);

        // Step hook until exceeding range
        for _ in 0..40 {
            hook.step_with_owner(&world, &registry, Some(start_pos));
            if hook.hook_state == HookState::Retracting {
                break;
            }
        }

        assert_eq!(
            hook.hook_state,
            HookState::Retracting,
            "Hook must retract when exceeding max_range in open air"
        );
    }

    #[test]
    fn test_water_bolt_bouncing_behavior() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1));
        world.set_tile(TilePos::new(10, 5), solid);

        let mut bolt = Projectile::new_water_bolt(
            EntityId(20),
            EntityId(1),
            WorldPos::new(8.0 * TILE_SIZE, 5.0 * TILE_SIZE),
            Vec2::new(4.5, 0.0),
            19,
            5.0,
        );
        assert_eq!(bolt.bounces_left, 5);

        for _ in 0..10 {
            bolt.step(&world, &registry);
            if bolt.bounces_left < 5 {
                break;
            }
        }
        assert!(bolt.active);
        assert_eq!(bolt.bounces_left, 4);
        assert!(
            bolt.body.velocity.x < 0.0,
            "Velocity.x must invert on bounce"
        );
    }

    #[test]
    fn test_vilethorn_passes_through_solid_walls() {
        let world = WorldMap::new(20, 20);
        let registry = TileRegistry::new();

        let mut solid = Tile::EMPTY;
        solid.set_active(true);
        solid.set_type(TileId(1));
        world.set_tile(TilePos::new(10, 5), solid);

        let mut thorn = Projectile::new_vilethorn(
            EntityId(21),
            EntityId(1),
            WorldPos::new(10.0 * TILE_SIZE, 5.0 * TILE_SIZE),
            Vec2::new(10.0, 0.0),
            10,
            1.0,
        );
        assert!(thorn.pass_through_tiles);

        thorn.step(&world, &registry);
        assert!(
            thorn.active,
            "Vilethorn must remain active inside solid tile"
        );
    }

    #[test]
    fn test_magic_missile_steering() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();

        let mut missile = Projectile::new_magic_missile(
            EntityId(22),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(6.0, 0.0),
            35,
            5.0,
            Some(Vec2::new(100.0, 300.0)),
        );

        for _ in 0..10 {
            missile.step(&world, &registry);
        }

        assert!(
            missile.body.velocity.y > 0.5,
            "Missile must steer downwards towards target cursor"
        );
    }

    #[test]
    fn test_yoyo_tether_reach_spin_and_return() {
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let owner = WorldPos::new(400.0, 400.0);
        let far_cursor = Vec2::new(1200.0, 400.0);

        let mut yoyo = Projectile::new_yoyo(
            EntityId(100),
            EntityId(1),
            owner,
            far_cursor,
            24,
            3.5,
            240.0,
            40,
        );
        assert_eq!(yoyo.penetrations, -1);
        assert_eq!(yoyo.max_range, 240.0);

        let owner_center = owner.0 + Vec2::new(10.0, 21.0);
        for _ in 0..35 {
            yoyo.step_with_owner(&world, &registry, Some(owner));
            assert!(yoyo.active);
            let dist = yoyo.body.center().distance(owner_center);
            assert!(
                dist <= 240.5,
                "Yoyo must stay tethered within max string reach, got {dist}"
            );
        }
        assert!(
            yoyo.body.center().x > owner_center.x + 150.0,
            "Yoyo must extend toward cursor"
        );

        // Release early -> returns to owner and despawns
        yoyo.release_yoyo();
        for _ in 0..40 {
            yoyo.step_with_owner(&world, &registry, Some(owner));
            if !yoyo.active {
                break;
            }
        }
        assert!(
            !yoyo.active,
            "Released yoyo must return to owner and despawn"
        );
    }

    #[test]
    fn test_boomerang_outbound_wall_bounce_and_owner_catch() {
        let world = WorldMap::new(60, 40);
        let registry = TileRegistry::new();
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId(1));
        for y in 0..40 {
            world.set_tile(TilePos::new(20, y), stone);
        }

        let owner = WorldPos::new(14.0 * TILE_SIZE, 10.0 * TILE_SIZE);
        let mut boom = Projectile::new_boomerang(
            EntityId(101),
            EntityId(1),
            owner,
            Vec2::new(12.0, 0.0),
            18,
            5.0,
            30,
        );
        assert_eq!(boom.penetrations, -1);

        let mut saw_returning = false;
        for _ in 0..60 {
            boom.step_with_owner(&world, &registry, Some(owner));
            if matches!(
                boom.behavior,
                ProjectileBehavior::Boomerang {
                    returning: true,
                    ..
                }
            ) {
                saw_returning = true;
            }
            if !boom.active {
                break;
            }
        }
        assert!(saw_returning, "Boomerang must reverse on solid tile bounce");
        assert!(!boom.active, "Boomerang must despawn upon catching owner");
    }

    #[test]
    fn test_flail_gravity_bounce_and_retract() {
        let world = WorldMap::new(60, 40);
        let registry = TileRegistry::new();
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(TileId(1));
        for x in 0..60 {
            world.set_tile(TilePos::new(x, 20), floor);
        }

        let owner = WorldPos::new(200.0, 16.0 * 16.0);
        let mut flail = Projectile::new_flail(
            EntityId(102),
            EntityId(1),
            owner,
            Vec2::new(9.0, 2.0),
            35,
            6.5,
            220.0,
        );
        assert!(flail.body.gravity > 0.0);

        let mut saw_retract = false;
        for _ in 0..100 {
            flail.step_with_owner(&world, &registry, Some(owner));
            if matches!(
                flail.behavior,
                ProjectileBehavior::Flail {
                    retracting: true,
                    ..
                }
            ) {
                saw_retract = true;
            }
            if !flail.active {
                break;
            }
        }
        assert!(saw_retract, "Flail must enter retracting state");
        assert!(!flail.active, "Flail must despawn on return to owner");
    }

    #[test]
    fn test_spear_thrust_out_and_retract_over_use_time() {
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let owner = WorldPos::new(200.0, 200.0);
        let owner_center = owner.0 + Vec2::new(10.0, 21.0);

        let mut spear = Projectile::new_spear(
            EntityId(103),
            EntityId(1),
            owner,
            Vec2::new(1.0, 0.0),
            20,
            5.0,
            24,
            72.0,
        );

        let mut peak_x = owner_center.x;
        for _ in 0..12 {
            spear.step_with_owner(&world, &registry, Some(owner));
            peak_x = peak_x.max(spear.body.center().x);
        }
        assert!(
            peak_x >= owner_center.x + 70.0,
            "Spear must reach full extension at mid-swing, got {peak_x}"
        );
        for _ in 0..12 {
            spear.step_with_owner(&world, &registry, Some(owner));
        }
        assert!(!spear.active, "Spear must retract and despawn at use_time");
    }

    #[test]
    fn test_endgame_swords_terra_meowmere_star_wrath_zenith() {
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId(1));
        // Floor at y=50 and ceiling at y=20
        for x in 0..100 {
            world.set_tile(TilePos::new(x, 20), stone);
            world.set_tile(TilePos::new(x, 50), stone);
        }

        // 1. Terra Beam: fast linear piercing beam
        let mut terra = Projectile::new_terra_beam(
            EntityId(110),
            EntityId(1),
            WorldPos::new(200.0, 500.0),
            Vec2::new(1.0, 0.0),
            85,
            6.5,
        );
        assert_eq!(terra.proj_type, ProjectileId(132));
        assert!(terra.penetrations >= 3);
        assert_eq!(terra.body.gravity, 0.0);
        terra.step(&world, &registry);
        assert!(terra.body.position.x() >= 215.0);

        // 2. Meowmere Cat: gravity + 4 tile bounces
        let mut meow = Projectile::new_meowmere_cat(
            EntityId(111),
            EntityId(1),
            WorldPos::new(300.0, 48.0 * TILE_SIZE),
            Vec2::new(5.0, 8.0),
            200,
            6.5,
        );
        assert_eq!(meow.bounces_left, 4);
        assert!(meow.body.gravity > 0.0);
        for _ in 0..10 {
            meow.step(&world, &registry);
            if meow.bounces_left < 4 {
                break;
            }
        }
        assert!(meow.active);
        assert_eq!(meow.bounces_left, 3, "Meowmere must bounce off floor");
        assert!(meow.body.velocity.y < 0.0);

        // 3. Star Wrath: falls through ceiling tiles (y=20) until cursor_y (49*16), then hits floor (y=50)
        let cursor = Vec2::new(50.0 * TILE_SIZE, 49.0 * TILE_SIZE);
        let mut star =
            Projectile::new_star_wrath_star(EntityId(112), EntityId(1), cursor, 170, 6.5);
        assert!(star.pass_through_tiles);
        let mut passed_ceiling = false;
        for _ in 0..80 {
            star.step(&world, &registry);
            if star.active && star.body.center().y > 22.0 * TILE_SIZE {
                passed_ceiling = true;
            }
            if !star.active {
                break;
            }
        }
        assert!(
            passed_ceiling,
            "Star Wrath star must pass through ceiling tiles above cursor Y"
        );
        assert!(
            !star.active,
            "Star Wrath star must collide with solid floor below cursor Y"
        );

        // 4. Zenith Blade: elliptical sweep passing through solid tiles with infinite pierce
        let owner = WorldPos::new(400.0, 400.0);
        let target = Vec2::new(720.0, 380.0);
        let mut zenith =
            Projectile::new_zenith_blade(EntityId(113), EntityId(1), owner, target, 190, 6.5, 1.0);
        assert!(zenith.pass_through_tiles);
        assert_eq!(zenith.penetrations, -1);
        let mut min_dist_to_target = f32::INFINITY;
        for _ in 0..40 {
            zenith.step_with_owner(&world, &registry, Some(owner));
            min_dist_to_target = min_dist_to_target.min(zenith.body.center().distance(target));
            if !zenith.active {
                break;
            }
        }
        assert!(
            min_dist_to_target < 12.0,
            "Zenith ellipse must sweep directly through cursor target, min_dist={min_dist_to_target}"
        );
        assert!(
            !zenith.active,
            "Zenith blade must return to owner and despawn"
        );
    }

    #[test]
    fn test_bullets_special_properties_and_chlorophyte_homing() {
        let world = WorldMap::new(60, 60);
        let registry = TileRegistry::new();

        // Musket Ball (97)
        let musket = Projectile::new_bullet(
            EntityId(120),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0),
            10,
            ItemId(97),
        );
        assert_eq!(musket.bounces_left, 0);
        assert_eq!(musket.penetrations, 1);

        // Meteor Shot (234): 1 tile bounce + 1 pierce (2 hits)
        let meteor = Projectile::new_bullet(
            EntityId(121),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0),
            12,
            ItemId(234),
        );
        assert_eq!(meteor.bounces_left, 1);
        assert_eq!(meteor.penetrations, 2);

        // Crystal Bullet (515): splits into 3 crystal shards on impact
        let crystal = Projectile::new_bullet(
            EntityId(122),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0),
            20,
            ItemId(515),
        );
        assert!(crystal.splits_into_crystal_shards());
        let mut next_id = 500u32;
        let shards = crystal.spawn_crystal_shards(|| {
            next_id += 1;
            EntityId(next_id)
        });
        assert_eq!(shards.len(), 3);
        assert!(shards
            .iter()
            .all(|s| s.damage == 10 && s.proj_type == ProjectileId(90)));

        // Ichor Bullet (1335): inflicts Ichor
        let ichor = Projectile::new_bullet(
            EntityId(123),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0),
            24,
            ItemId(1335),
        );
        assert!(ichor.inflicts_ichor());

        // Luminite Bullet (3567): high-velocity piercing
        let luminite = Projectile::new_bullet(
            EntityId(124),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0),
            30,
            ItemId(3567),
        );
        assert!(luminite.penetrations >= 4);
        assert!(luminite.body.velocity.length() >= 18.0);

        // Chlorophyte Bullet (1179): active homing toward nearest hostile within 360px
        let mut chloro = Projectile::new_bullet(
            EntityId(125),
            EntityId(1),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0), // Aiming straight right
            20,
            ItemId(1179),
        );
        assert_eq!(chloro.homing_range(), 360.0);

        let guide = Npc::new_guide(EntityId(1), WorldPos::new(160.0, 80.0)); // Friendly: ignored
        let zombie = Npc::new_zombie(EntityId(2), WorldPos::new(220.0, 260.0)); // Hostile below-right within 360px
        let npcs = vec![guide, zombie];

        for _ in 0..8 {
            let locked = chloro.step_homing_toward_npcs(&npcs);
            assert_eq!(locked, Some(EntityId(2)));
            chloro.step(&world, &registry);
        }
        assert!(
            chloro.body.velocity.y > 4.0,
            "Chlorophyte Bullet must curve downward toward hostile NPC"
        );
    }

    #[test]
    fn test_thrown_explosives_grenade_bomb_dynamite() {
        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(TileId(1));
        for x in 0..40 {
            world.set_tile(TilePos::new(x, 15), floor);
        }

        let mut grenade = Projectile::new_explosive(
            EntityId(130),
            EntityId(1),
            WorldPos::new(200.0, 10.0 * TILE_SIZE),
            Vec2::new(4.0, -2.0),
            ItemId(168),
        );
        assert_eq!(grenade.blast_radius_tiles, 0);
        assert!(!grenade.destroys_tiles);
        assert_eq!(grenade.lifetime_ticks, 180);

        let bomb = Projectile::new_explosive(
            EntityId(131),
            EntityId(1),
            WorldPos::new(200.0, 10.0 * TILE_SIZE),
            Vec2::new(4.0, -2.0),
            ItemId(166),
        );
        assert_eq!(bomb.blast_radius_tiles, 4);
        assert!(bomb.destroys_tiles);
        assert_eq!(bomb.lifetime_ticks, 180);

        let dynamite = Projectile::new_explosive(
            EntityId(132),
            EntityId(1),
            WorldPos::new(200.0, 10.0 * TILE_SIZE),
            Vec2::new(4.0, -2.0),
            ItemId(167),
        );
        assert_eq!(dynamite.blast_radius_tiles, 7);
        assert!(dynamite.destroys_tiles);
        assert_eq!(dynamite.lifetime_ticks, 300);

        // Step grenade for 180 ticks -> bounces on floor, fuse reaches 0 and detonates
        for _ in 0..180 {
            grenade.step(&world, &registry);
        }
        assert!(grenade.is_detonated());
        assert_eq!(grenade.lifetime_ticks, 0);
        grenade.step(&world, &registry);
        assert!(!grenade.active);
    }

    #[test]
    fn test_all_1106_catalog_projectiles_construct_and_tick_without_nan_or_panic() {
        use crate::projectile_catalog::{
            lookup_catalog_projectile, PROJECTILE_CATALOG, TERRARIA_PROJECTILE_CATALOG_LEN,
        };

        assert_eq!(PROJECTILE_CATALOG.len(), TERRARIA_PROJECTILE_CATALOG_LEN);
        assert_eq!(TERRARIA_PROJECTILE_CATALOG_LEN, 1106);
        assert!(Projectile::from_catalog(
            EntityId(1),
            EntityId(0),
            0,
            WorldPos::ZERO,
            Vec2::X,
            10,
            2.0
        )
        .is_none());

        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let owner_pos = WorldPos::new(200.0, 200.0);

        for (idx, row) in PROJECTILE_CATALOG.iter().enumerate() {
            assert_eq!(lookup_catalog_projectile(row.id), Some(row));
            let mut proj = Projectile::from_catalog(
                EntityId(idx as u32 + 1),
                EntityId(999),
                row.id,
                owner_pos,
                Vec2::new(8.0, -1.5),
                25,
                3.5,
            )
            .expect("every catalog projectile must construct cleanly");

            assert_eq!(proj.proj_type.0, i32::from(row.id));
            assert_eq!(proj.name, row.name);
            assert_eq!(proj.ai_style, row.ai_style);
            assert_eq!(proj.damage, 25);
            assert_eq!(proj.knockback, 3.5);
            let beh = crate::proj_behavior_catalog::lookup_proj_behavior(row.id);
            let expected_pen =
                beh.map_or_else(|| i32::from(row.penetrate), |b| i32::from(b.penetrate));
            let expected_tc = beh.map_or_else(|| row.tile_collide(), |b| b.tile_collide());
            let expected_iw = beh.map_or_else(|| row.ignore_water(), |b| b.ignore_water());
            let expected_tl = beh
                .filter(|b| b.time_left > 0)
                .map_or_else(|| row.time_left.max(1) as u32, |b| u32::from(b.time_left));
            let expected_light = beh.map_or_else(|| row.light.max(0.0), |b| b.light_f32());
            let expected_w = beh
                .filter(|b| b.width > 0)
                .map_or(row.width, |b| b.width)
                .max(1);
            let expected_h = beh
                .filter(|b| b.height > 0)
                .map_or(row.height, |b| b.height)
                .max(1);
            assert_eq!(proj.penetrations, expected_pen);
            assert_eq!(proj.tile_collide(), expected_tc);
            assert_eq!(proj.ignore_water, expected_iw);
            assert_eq!(proj.friendly, row.friendly());
            assert_eq!(proj.hostile, row.hostile());
            assert_eq!(proj.lifetime_ticks, expected_tl);
            assert!((proj.light - expected_light).abs() < 1e-5);
            assert!((proj.light_intensity - expected_light).abs() < 1e-5);
            assert!((proj.body.size.x - f32::from(expected_w)).abs() < 1e-4);
            assert!((proj.body.size.y - f32::from(expected_h)).abs() < 1e-4);

            for _ in 0..5 {
                proj.step_with_owner(&world, &registry, Some(owner_pos));
                assert!(
                    proj.body.position.x().is_finite() && proj.body.position.y().is_finite(),
                    "Projectile {} ({}) produced non-finite position",
                    row.id,
                    row.name
                );
                assert!(
                    proj.body.velocity.x.is_finite() && proj.body.velocity.y.is_finite(),
                    "Projectile {} ({}) produced non-finite velocity",
                    row.id,
                    row.name
                );
                assert!(
                    proj.rotation.is_finite(),
                    "Projectile {} ({}) produced non-finite rotation",
                    row.id,
                    row.name
                );
            }
        }
    }

    #[test]
    fn test_catalog_projectile_ai_style_families() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let owner = WorldPos::new(200.0, 200.0);

        // Arrow/Gravity (1): Wooden Arrow Friendly (1) drops under gravity
        let mut arrow = Projectile::from_catalog(
            EntityId(1),
            EntityId(1),
            1,
            owner,
            Vec2::new(10.0, 0.0),
            10,
            2.0,
        )
        .unwrap();
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(arrow.ai_style),
            ProjAiStyleFamily::ArrowGravity
        );
        assert!(arrow.body.gravity > 0.0);
        arrow.step_with_owner(&world, &registry, Some(owner));
        assert!(arrow.body.velocity.y > 0.0);

        // Thrown/Arc (2): Shuriken (3) spins under gravity
        let mut shuriken = Projectile::from_catalog(
            EntityId(2),
            EntityId(1),
            3,
            owner,
            Vec2::new(8.0, -2.0),
            12,
            1.0,
        )
        .unwrap();
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(shuriken.ai_style),
            ProjAiStyleFamily::ThrownArc
        );
        let rot0 = shuriken.rotation;
        shuriken.step_with_owner(&world, &registry, Some(owner));
        assert!(shuriken.rotation > rot0);

        // Boomerang (3): Enchanted Boomerang (6) reverses after outbound window and returns
        let mut boom = Projectile::from_catalog(
            EntityId(3),
            EntityId(1),
            6,
            owner,
            Vec2::new(10.0, 0.0),
            15,
            5.0,
        )
        .unwrap();
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(boom.ai_style),
            ProjAiStyleFamily::Boomerang
        );
        for _ in 0..80 {
            boom.step_with_owner(&world, &registry, Some(owner));
            if !boom.active {
                break;
            }
        }
        assert!(boom.ai_returning);
        assert!(!boom.active);

        // Magic/Straight (29): Diamond Bolt (126) flies linearly without gravity
        let mut bolt = Projectile::from_catalog(
            EntityId(4),
            EntityId(1),
            126,
            owner,
            Vec2::new(12.0, 0.0),
            22,
            4.0,
        )
        .unwrap();
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(bolt.ai_style),
            ProjAiStyleFamily::MagicStraight
        );
        assert_eq!(bolt.body.gravity, 0.0);
        bolt.step_with_owner(&world, &registry, Some(owner));
        assert!((bolt.body.velocity.y).abs() < 1e-6);

        // Minion (62): Hornet (373) hovers near owner without gravity
        let mut minion = Projectile::from_catalog(
            EntityId(5),
            EntityId(1),
            373,
            WorldPos::new(260.0, 200.0),
            Vec2::ZERO,
            12,
            2.0,
        )
        .unwrap();
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(minion.ai_style),
            ProjAiStyleFamily::Minion
        );
        minion.step_with_owner(&world, &registry, Some(owner));
        assert!(minion.body.position.x().is_finite() && minion.body.position.y().is_finite());

        // Flail (15): launch and retract cleanly
        let mut flail = Projectile::from_catalog(
            EntityId(6),
            EntityId(1),
            25,
            owner,
            Vec2::new(10.0, 0.0),
            30,
            6.0,
        )
        .unwrap();
        flail.ai_style = 15;
        flail.body.gravity = 0.30;
        flail.max_range = 160.0;
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(flail.ai_style),
            ProjAiStyleFamily::Flail
        );
        for _ in 0..80 {
            flail.step_with_owner(&world, &registry, Some(owner));
            if !flail.active {
                break;
            }
        }
        assert!(flail.ai_returning);
        assert!(!flail.active);

        // Spear (19): thrusts outward and retracts cleanly
        let mut spear = Projectile::from_catalog(
            EntityId(7),
            EntityId(1),
            49,
            owner,
            Vec2::new(1.0, 0.0),
            16,
            4.0,
        )
        .unwrap();
        spear.ai_style = 19;
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(spear.ai_style),
            ProjAiStyleFamily::Spear
        );
        for _ in 0..24 {
            spear.step_with_owner(&world, &registry, Some(owner));
        }
        assert!(!spear.active);

        // Yoyo (99): stays tethered within max_range
        let mut yoyo = Projectile::from_catalog(
            EntityId(8),
            EntityId(1),
            541,
            owner,
            Vec2::new(10.0, 0.0),
            9,
            2.5,
        )
        .unwrap();
        yoyo.ai_style = 99;
        yoyo.max_range = 220.0;
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(yoyo.ai_style),
            ProjAiStyleFamily::Yoyo
        );
        yoyo.target_cursor = Some(Vec2::new(900.0, 200.0));
        for _ in 0..20 {
            yoyo.step_with_owner(&world, &registry, Some(owner));
            assert!(
                yoyo.body.center().distance(owner.0 + Vec2::new(10.0, 21.0))
                    <= yoyo.max_range + 1.0
            );
        }

        // Whip (165): sweeps and despawns after swing duration
        let mut whip = Projectile::from_catalog(
            EntityId(9),
            EntityId(1),
            841,
            owner,
            Vec2::new(1.0, 0.0),
            14,
            1.0,
        )
        .unwrap();
        whip.ai_style = 165;
        assert_eq!(
            ProjAiStyleFamily::from_ai_style(whip.ai_style),
            ProjAiStyleFamily::Whip
        );
        for _ in 0..20 {
            whip.step_with_owner(&world, &registry, Some(owner));
        }
        assert!(!whip.active);
    }

    #[test]
    fn test_all_194_distinct_projectile_ai_styles_and_all_1106_projectiles() {
        use crate::projectile_catalog::{PROJECTILE_CATALOG, TERRARIA_PROJECTILE_CATALOG_LEN};
        use std::collections::BTreeSet;

        assert_eq!(PROJECTILE_CATALOG.len(), TERRARIA_PROJECTILE_CATALOG_LEN);
        assert_eq!(TERRARIA_PROJECTILE_CATALOG_LEN, 1106);

        // Every canonical ProjAIStyleID 0..=205 must classify to a non-DefaultFlight family.
        for style in 0..=205i16 {
            let fam = classify_all_proj_ai_style(style);
            assert_eq!(fam, ProjAiStyleFamily::from_ai_style(style));
            assert_ne!(
                fam,
                ProjAiStyleFamily::DefaultFlight,
                "Canonical ProjAIStyleID {style} must not fall back to DefaultFlight"
            );
        }
        assert_eq!(
            classify_all_proj_ai_style(-1),
            ProjAiStyleFamily::DefaultFlight
        );
        assert_eq!(
            classify_all_proj_ai_style(999),
            ProjAiStyleFamily::DefaultFlight
        );

        let world = WorldMap::new(40, 40);
        let registry = TileRegistry::new();
        let owner = WorldPos::new(200.0, 200.0);

        let mut distinct_styles = BTreeSet::new();
        for (idx, row) in PROJECTILE_CATALOG.iter().enumerate() {
            distinct_styles.insert(row.ai_style);
            assert_ne!(
                classify_all_proj_ai_style(row.ai_style),
                ProjAiStyleFamily::DefaultFlight,
                "Catalog projectile {} ({}) ai_style={} fell back to DefaultFlight",
                row.id,
                row.name,
                row.ai_style
            );

            let mut proj = Projectile::from_catalog(
                EntityId(idx as u32 + 1),
                EntityId(1),
                row.id,
                owner,
                Vec2::new(6.0, -2.0),
                20,
                3.0,
            )
            .expect("every catalog projectile must construct cleanly");

            for _ in 0..4 {
                proj.step_with_owner(&world, &registry, Some(owner));
                assert!(
                    proj.body.position.x().is_finite() && proj.body.position.y().is_finite(),
                    "Projectile {} ({}) produced non-finite position",
                    row.id,
                    row.name
                );
                assert!(
                    proj.body.velocity.x.is_finite() && proj.body.velocity.y.is_finite(),
                    "Projectile {} ({}) produced non-finite velocity",
                    row.id,
                    row.name
                );
                assert!(
                    proj.rotation.is_finite(),
                    "Projectile {} ({}) produced non-finite rotation",
                    row.id,
                    row.name
                );
            }
        }
        assert_eq!(distinct_styles.len(), 194);

        // Spot-check newly covered specialized families:
        // Hook (7): GrapplingHook extends and retracts when reaching max_range
        let mut hook = Projectile::from_catalog(
            EntityId(5000),
            EntityId(1),
            13,
            owner,
            Vec2::new(16.0, 0.0),
            0,
            0.0,
        )
        .unwrap();
        assert_eq!(
            classify_all_proj_ai_style(hook.ai_style),
            ProjAiStyleFamily::GrapplingHook
        );
        for _ in 0..40 {
            hook.step_with_owner(&world, &registry, Some(owner));
        }
        assert!(hook.ai_returning);

        // Golf Ball (149): FallingBlock falls under gravity
        let mut golf = Projectile::from_catalog(
            EntityId(5001),
            EntityId(1),
            721,
            owner,
            Vec2::new(8.0, -3.0),
            0,
            0.0,
        )
        .unwrap();
        assert_eq!(
            classify_all_proj_ai_style(golf.ai_style),
            ProjAiStyleFamily::FallingBlock
        );
        let y0 = golf.body.velocity.y;
        golf.step_with_owner(&world, &registry, Some(owner));
        assert!(golf.body.velocity.y > y0);

        // Bobber (61): Bobber floats upward when inside water
        let water_world = WorldMap::new(40, 40);
        let mut wet_tile = terraria_world::tile::Tile::EMPTY;
        wet_tile.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
        let base_tile = owner.to_tile_pos();
        for dy in -1..=2 {
            for dx in -1..=2 {
                water_world.set_tile(TilePos::new(base_tile.x + dx, base_tile.y + dy), wet_tile);
            }
        }
        let mut bobber = Projectile::from_catalog(
            EntityId(5002),
            EntityId(1),
            381,
            owner,
            Vec2::new(0.0, 1.0),
            0,
            0.0,
        )
        .unwrap();
        assert_eq!(
            classify_all_proj_ai_style(bobber.ai_style),
            ProjAiStyleFamily::Bobber
        );
        for _ in 0..6 {
            bobber.step_with_owner(&water_world, &registry, Some(owner));
        }
        assert!(
            bobber.body.velocity.y < 1.0,
            "Bobber must buoy upward in water"
        );

        // Bomb (16): Explosive falls under gravity
        let bomb = Projectile::from_catalog(
            EntityId(5003),
            EntityId(1),
            28,
            owner,
            Vec2::new(4.0, -4.0),
            0,
            0.0,
        )
        .unwrap();
        assert_eq!(
            classify_all_proj_ai_style(bomb.ai_style),
            ProjAiStyleFamily::Explosive
        );
        assert!(bomb.body.gravity > 0.0);

        // Sentry (130): DD2 Flameburst Tower T1
        let sentry =
            Projectile::from_catalog(EntityId(5004), EntityId(1), 663, owner, Vec2::ZERO, 25, 2.0)
                .unwrap();
        assert_eq!(
            classify_all_proj_ai_style(sentry.ai_style),
            ProjAiStyleFamily::Sentry
        );
    }

    #[test]
    fn test_projectile_extra_updates_wall_stop_and_no_tile_collide() {
        let world = WorldMap::new(120, 40);
        let registry = TileRegistry::new();

        // 1. High extra_updates projectile (Shadowbeam 294: extra_updates = 100, capped at 6 => 7 substeps)
        //    travels 7x as far per tick as a 0-extra_updates projectile (Wooden Arrow 1).
        let start = WorldPos::new(64.0, 160.0);
        let mut beam = Projectile::new(
            EntityId(6001),
            ProjectileId(294),
            start,
            Vec2::new(8.0, 0.0),
            60,
        );
        beam.body.gravity = 0.0;
        assert_eq!(beam.extra_updates, 100);
        assert_eq!(beam.penetrations, -1);
        beam.step(&world, &registry);
        assert!(
            (beam.body.position.x() - (start.x() + 56.0)).abs() < 1e-3,
            "Shadowbeam with capped 6 extra_updates must execute 7 substeps (+56px), got {}",
            beam.body.position.x() - start.x()
        );

        let mut hv_bullet = Projectile::from_catalog(
            EntityId(6002),
            EntityId(1),
            242,
            start,
            Vec2::new(10.0, 0.0),
            50,
            4.0,
        )
        .unwrap();
        assert_eq!(hv_bullet.extra_updates, 7);
        assert!(hv_bullet.ignore_water);
        assert!((hv_bullet.light_intensity - 0.50).abs() < 1e-5);
        hv_bullet.step(&world, &registry);
        assert!(
            (hv_bullet.body.position.x() - (start.x() + 70.0)).abs() < 1e-3,
            "High Velocity Bullet must advance 7 substeps (+70px), got {}",
            hv_bullet.body.position.x() - start.x()
        );

        // 2. Solid wall at tile x = 10 stops high-extra_updates bullet immediately mid-tick
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId(1));
        for y in 0..40 {
            world.set_tile(TilePos::new(10, y), stone);
        }
        let mut blocked = Projectile::new(
            EntityId(6003),
            ProjectileId(242),
            WorldPos::new(8.0 * TILE_SIZE, 10.0 * TILE_SIZE),
            Vec2::new(10.0, 0.0),
            50,
        );
        blocked.body.gravity = 0.0;
        blocked.step(&world, &registry);
        assert!(
            !blocked.active,
            "Colliding high-substep bullet must stop immediately on solid wall impact"
        );
        assert!(blocked.body.position.x() < 10.0 * TILE_SIZE);

        // 3. tile_collide == false projectile (Shadow Orb 18 / Crystal Shard 90) passes straight through solid wall
        let mut ghost_shard = Projectile::new(
            EntityId(6004),
            ProjectileId(90),
            WorldPos::new(9.0 * TILE_SIZE, 10.0 * TILE_SIZE),
            Vec2::new(12.0, 0.0),
            20,
        );
        ghost_shard.body.gravity = 0.0;
        assert!(!ghost_shard.tile_collide());
        assert!(ghost_shard.pass_through_tiles);
        for _ in 0..4 {
            ghost_shard.step(&world, &registry);
        }
        assert!(
            ghost_shard.active && ghost_shard.body.position.x() > 11.0 * TILE_SIZE,
            "tile_collide == false projectile must traverse solid wall without deactivating"
        );
    }
}
