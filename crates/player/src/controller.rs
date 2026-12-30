//! Player kinematic movement controller and input processing.
//!
//! Accurately replicates authentic Terraria 1.4 player locomotion:
//! - Horizontal acceleration (0.08 px/tick^2), max run speed (3.0 px/tick), and friction/slowdown (0.2 px/tick^2).
//! - Direction facing (Direction::Left / Direction::Right).
//! - Variable jump height via a 15-tick jump hold timer (~6 blocks height on full hold vs ~2-3 blocks on tap).
//! - Fast fall (20.0 px/tick terminal velocity) and platform drop-through when holding Down.
//! - Ground detection, wall collisions, and ceiling collision reactions.
//! - Smooth orthographic CameraFollow helper.

use crate::player_state::PlayerState;
use glam::Vec2;
use std::collections::HashMap;
use std::sync::Mutex;
use terraria_core::prelude::{Direction, TilePos, WorldPos, AABB, TILE_SIZE};
use terraria_physics::prelude::{CollisionSolver, PhysicsBody};
use terraria_world::prelude::{TileRegistry, WorldMap};

/// Maximum horizontal running speed for standard player locomotion (pixels/tick).
pub const MAX_RUN_SPEED: f32 = 3.0;

/// Horizontal run acceleration when pressing directional movement keys (pixels/tick^2).
pub const RUN_ACCELERATION: f32 = 0.08;

/// Horizontal deceleration / ground friction when no directional input is applied (pixels/tick^2).
pub const RUN_SLOWDOWN: f32 = 0.2;

/// Upward velocity impulse applied when jumping from ground (pixels/tick, negative is upward).
pub const JUMP_SPEED: f32 = -5.01;

/// Maximum duration (in 60 Hz ticks) that the jump button can be held to sustain upward thrust (~6 blocks vs ~3 blocks).
pub const JUMP_HOLD_TICKS: u32 = 15;

/// Default terminal falling velocity (pixels/tick).
pub const DEFAULT_MAX_FALL_SPEED: f32 = 10.0;

/// Fast falling terminal velocity when pressing Down (pixels/tick).
pub const FAST_FALL_MAX_SPEED: f32 = 20.0;

/// Maximum horizontal sprint speed with standard sprint boots (Hermes, Flurry, Sailfish, Dunerider, Spectre).
pub const HERMES_MAX_SPEED: f32 = 5.8;

/// Maximum horizontal sprint speed with advanced boots (Lightning, Frostspark, Terraspark).
pub const LIGHTNING_MAX_SPEED: f32 = 6.75;

/// Continuous running ticks on ground required to reach sprint speed with standard sprint boots.
pub const HERMES_SPRINT_TICKS: u32 = 60;

/// Continuous running ticks on ground required to reach sprint speed with advanced boots.
pub const LIGHTNING_SPRINT_TICKS: u32 = 30;

/// Maximum rocket boots flight duration in 60 Hz ticks (~1.16 seconds).
pub const ROCKET_FLIGHT_MAX_TICKS: u32 = 70;

/// Upward velocity impulse during rocket boots flight.
pub const ROCKET_FLIGHT_SPEED: f32 = 5.5;

/// High jump velocity impulse for Slime Mount (reaches ~21 blocks).
pub const SLIME_MOUNT_JUMP_SPEED: f32 = -10.0;

/// Maximum falling terminal velocity when fast falling on Slime Mount.
pub const SLIME_MOUNT_FAST_FALL_SPEED: f32 = 40.0;

/// Maximum flight duration in 60 Hz ticks for Bee Mount (3 seconds).
pub const BEE_MOUNT_FLIGHT_MAX_TICKS: u32 = 180;

/// Upward flight velocity for Bee Mount.
pub const BEE_MOUNT_FLIGHT_SPEED: f32 = -3.5;

/// Maximum downward gliding speed when holding jump with depleted Bee Mount stamina.
pub const BEE_MOUNT_GLIDE_MAX_FALL: f32 = 2.0;

/// Maximum charge horizontal speed for Unicorn Mount (Blessed Apple `3260`).
pub const UNICORN_MAX_SPEED: f32 = 12.0;

/// Jump speed for Unicorn Mount.
pub const UNICORN_JUMP_SPEED: f32 = -7.5;

/// Ticks of continuous running to reach full Unicorn charge speed.
pub const UNICORN_CHARGE_TICKS: u32 = 45;

/// Omnidirectional flight speed for UFO Mount (Cosmic Car Key `2769`).
pub const UFO_FLIGHT_SPEED: f32 = 8.0;

/// Omnidirectional flight speed for Witch's Broom Mount (`4796`).
pub const WITCH_BROOM_FLIGHT_SPEED: f32 = 8.5;

/// Base air flight speed for Cute Fishron Mount (Shrimpy Truffle `4981`).
pub const CUTE_FISHRON_AIR_SPEED: f32 = 6.5;

/// Boosted liquid flight/swim speed for Cute Fishron Mount.
pub const CUTE_FISHRON_LIQUID_SPEED: f32 = 11.5;

/// Maximum rail speed for Minecart Mount.
pub const MINECART_MAX_SPEED: f32 = 13.5;

/// Double-tap window in 60 Hz ticks for triggering directional dash.
pub const DOUBLE_TAP_WINDOW_TICKS: u32 = 15;

/// Cooldown in 60 Hz ticks between consecutive dashes.
pub const DASH_COOLDOWN_TICKS: u32 = 30;

/// Horizontal impulse speed for Shield of Cthulhu dash (px/tick).
pub const SHIELD_OF_CTHULHU_DASH_SPEED: f32 = 12.0;

/// Horizontal impulse speed for Tabi / Master Ninja Gear dash (px/tick).
pub const TABI_DASH_SPEED: f32 = 14.5;

/// Horizontal impulse speed for Solar Flare armor dash (px/tick).
pub const SOLAR_FLARE_DASH_SPEED: f32 = 14.0;

/// Melee ramming damage dealt by Shield of Cthulhu dash bonk.
pub const SHIELD_OF_CTHULHU_BONK_DAMAGE: i32 = 30;

/// Melee ramming damage dealt by Solar Flare shield dash bonk.
pub const SOLAR_FLARE_BONK_DAMAGE: i32 = 150;

/// Active directional dash capability granted by accessories or armor set bonuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DashKind {
    #[default]
    None,
    /// Shield of Cthulhu (`ItemId(3097)`): 12.0 px/tick impulse + 30 melee ram damage & bounce-back.
    ShieldOfCthulhu,
    /// Tabi (`ItemId(977)`) or Master Ninja Gear (`ItemId(984)`): 14.5 px/tick high-speed dash.
    TabiOrNinja,
    /// Solar Flare armor full set bonus: 14.0 px/tick explosive shield dash (150 damage).
    SolarFlare,
}

impl DashKind {
    /// Horizontal velocity impulse magnitude (px/tick).
    #[inline]
    pub const fn impulse_speed(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::ShieldOfCthulhu => SHIELD_OF_CTHULHU_DASH_SPEED,
            Self::TabiOrNinja => TABI_DASH_SPEED,
            Self::SolarFlare => SOLAR_FLARE_DASH_SPEED,
        }
    }

    /// Active dash duration in 60 Hz ticks.
    #[inline]
    pub const fn duration_ticks(self) -> u32 {
        match self {
            Self::None => 0,
            Self::ShieldOfCthulhu => 16,
            Self::TabiOrNinja => 20,
            Self::SolarFlare => 18,
        }
    }

    /// Ramming contact damage dealt when colliding with an enemy mid-dash.
    #[inline]
    pub const fn bonk_damage(self) -> i32 {
        match self {
            Self::ShieldOfCthulhu => SHIELD_OF_CTHULHU_BONK_DAMAGE,
            Self::SolarFlare => SOLAR_FLARE_BONK_DAMAGE,
            Self::TabiOrNinja | Self::None => 0,
        }
    }
}

/// Mount types supported by the movement controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountType {
    Slime,
    Bee,
    Unicorn,
    Ufo,
    WitchBroom,
    CuteFishron,
    Minecart,
}

impl MountType {
    /// Returns `true` if this mount grants unlimited omnidirectional flight.
    #[inline]
    pub const fn is_infinite_flyer(self) -> bool {
        matches!(self, Self::Ufo | Self::WitchBroom | Self::CuteFishron)
    }

    /// Returns `true` if this mount negates fall damage.
    #[inline]
    pub const fn negates_fall_damage(self) -> bool {
        matches!(
            self,
            Self::Slime | Self::Bee | Self::Ufo | Self::WitchBroom | Self::CuteFishron
        )
    }
}

/// Extra mid-air jump variants in vanilla Terraria priority order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraJumpType {
    Sandstorm,
    Blizzard,
    Fart,
    Tsunami,
    Cloud,
}

impl ExtraJumpType {
    /// Upward velocity impulse (pixels/tick, negative is upward).
    #[inline]
    pub fn velocity(self, balloon: bool) -> f32 {
        match self {
            Self::Sandstorm => {
                if balloon {
                    -7.5
                } else {
                    -6.5
                }
            }
            Self::Blizzard => {
                if balloon {
                    -6.8
                } else {
                    -5.8
                }
            }
            Self::Fart => {
                if balloon {
                    -8.2
                } else {
                    -7.0
                }
            }
            Self::Tsunami => {
                if balloon {
                    -7.2
                } else {
                    -6.2
                }
            }
            Self::Cloud => {
                if balloon {
                    -6.8
                } else {
                    -5.8
                }
            }
        }
    }

    /// Sustained boost ticks while continuing to hold jump.
    #[inline]
    pub fn sustain_ticks(self) -> u32 {
        match self {
            Self::Sandstorm => 15,
            Self::Blizzard => 8,
            Self::Fart => 0,
            Self::Tsunami => 0,
            Self::Cloud => 0,
        }
    }
}

/// Dynamic locomotion and accessory state tracked across ticks for a player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LocomotionState {
    pub sprint_run_ticks: u32,
    pub rocket_flight_ticks: u32,
    pub wing_time: u32,
    pub is_hovering: bool,
    pub sandstorm_available: bool,
    pub blizzard_available: bool,
    pub fart_available: bool,
    pub tsunami_available: bool,
    pub cloud_available: bool,
    pub unicorn_double_jump_available: bool,
    pub unicorn_charge_ticks: u32,
    pub active_extra_jump_ticks: u32,
    pub active_extra_jump_type: Option<ExtraJumpType>,
    pub mount: Option<MountType>,
    pub mount_flight_ticks: u32,
    pub catalog_mount_id: Option<u16>,
    pub catalog_dash_ticks: u32,
    pub dash_dir: i8,
    pub dash_active_ticks: u32,
    pub dash_cooldown_ticks: u32,
    pub double_tap_timer: u32,
    pub last_tap_dir: i8,
    pub prev_move_dir: i8,
}

impl LocomotionState {
    /// Replenishes all available extra jumps and flight durations when grounded or grappled.
    pub fn replenish(&mut self, player: &PlayerState) {
        self.sandstorm_available = PlayerController::has_sandstorm_jump(player);
        self.blizzard_available = PlayerController::has_blizzard_jump(player);
        self.fart_available = PlayerController::has_fart_jump(player);
        self.tsunami_available = PlayerController::has_tsunami_jump(player);
        self.cloud_available = PlayerController::has_cloud_jump(player);
        if let Some(row) = player
            .active_mount_id
            .and_then(crate::mount_catalog::lookup_catalog_mount)
        {
            self.unicorn_double_jump_available = row.id == 10;
            self.mount_flight_ticks = u32::from(row.flight_time_max);
        } else {
            self.unicorn_double_jump_available = self.mount == Some(MountType::Unicorn);
            self.mount_flight_ticks = BEE_MOUNT_FLIGHT_MAX_TICKS;
        }
        self.rocket_flight_ticks = if PlayerController::has_rocket_flight(player) {
            ROCKET_FLIGHT_MAX_TICKS
        } else {
            0
        };
        self.wing_time = crate::wings::equipped_wing_stats(player).map_or(0, |w| w.fly_time);
        self.is_hovering = false;
        self.active_extra_jump_ticks = 0;
        self.active_extra_jump_type = None;
    }

    /// Returns `true` while a directional dash impulse is actively underway.
    #[inline]
    pub const fn is_dashing(&self) -> bool {
        self.dash_active_ticks > 0
    }

    /// Returns melee ramming damage if currently dashing with Shield of Cthulhu (30) or Solar Flare (150).
    #[inline]
    pub fn dash_bonk_damage(&self, player: &PlayerState) -> i32 {
        if self.is_dashing() {
            PlayerController::equipped_dash_kind(player).bonk_damage()
        } else {
            0
        }
    }

    /// Consumes the highest-priority available extra jump variant.
    pub fn try_consume_extra_jump(&mut self, player: &PlayerState) -> Option<ExtraJumpType> {
        if self.sandstorm_available && PlayerController::has_sandstorm_jump(player) {
            self.sandstorm_available = false;
            Some(ExtraJumpType::Sandstorm)
        } else if self.blizzard_available && PlayerController::has_blizzard_jump(player) {
            self.blizzard_available = false;
            Some(ExtraJumpType::Blizzard)
        } else if self.fart_available && PlayerController::has_fart_jump(player) {
            self.fart_available = false;
            Some(ExtraJumpType::Fart)
        } else if self.tsunami_available && PlayerController::has_tsunami_jump(player) {
            self.tsunami_available = false;
            Some(ExtraJumpType::Tsunami)
        } else if self.cloud_available && PlayerController::has_cloud_jump(player) {
            self.cloud_available = false;
            Some(ExtraJumpType::Cloud)
        } else {
            None
        }
    }
}

static LOCOMOTION_STORAGE: Mutex<Option<HashMap<usize, LocomotionState>>> = Mutex::new(None);

fn with_locomotion<R>(player: &PlayerState, f: impl FnOnce(&mut LocomotionState) -> R) -> R {
    let key = player as *const PlayerState as usize;
    let mut lock = LOCOMOTION_STORAGE.lock().unwrap_or_else(|e| e.into_inner());
    let map = lock.get_or_insert_with(HashMap::new);
    if map.len() > 1024 {
        map.clear();
    }
    let state = map.entry(key).or_default();
    f(state)
}

/// Raw player input state for a single simulation tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerInput {
    /// Horizontal axis: -1.0 (Left), +1.0 (Right), 0.0 (Idle).
    pub move_axis: f32,
    /// Jump button state (held or pressed).
    pub jump: bool,
    /// Down / Crouch / Platform drop-through button state.
    pub down: bool,
}

impl PlayerInput {
    pub const fn new(move_axis: f32, jump: bool, down: bool) -> Self {
        Self {
            move_axis,
            jump,
            down,
        }
    }

    pub const fn idle() -> Self {
        Self {
            move_axis: 0.0,
            jump: false,
            down: false,
        }
    }

    pub const fn right() -> Self {
        Self {
            move_axis: 1.0,
            jump: false,
            down: false,
        }
    }

    pub const fn left() -> Self {
        Self {
            move_axis: -1.0,
            jump: false,
            down: false,
        }
    }

    pub const fn jump_only() -> Self {
        Self {
            move_axis: 0.0,
            jump: true,
            down: false,
        }
    }

    pub const fn down_only() -> Self {
        Self {
            move_axis: 0.0,
            jump: false,
            down: true,
        }
    }
}

/// Kinematic locomotion controller for Terraria player entities.
pub struct PlayerController;

impl PlayerController {
    /// Updates player movement physics, applies user input, and resolves tile grid collisions for 1 tick.
    pub fn update(
        player: &mut PlayerState,
        input: &PlayerInput,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        Self::update_with_context(player, input, world, registry, 0, 1);
    }

    /// Alias for [`Self::update`] advancing movement, wing flight, dashes, mounts, and collisions in `world`.
    #[inline]
    pub fn step_with_world(
        player: &mut PlayerState,
        input: &PlayerInput,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        Self::update(player, input, world, registry);
    }

    pub fn update_with_context(
        player: &mut PlayerState,
        input: &PlayerInput,
        world: &WorldMap,
        registry: &TileRegistry,
        game_mode: u8,
        hit_roll: u64,
    ) {
        let mut locomotion = with_locomotion(player, |s| *s);
        Self::update_with_locomotion(
            player,
            input,
            &mut locomotion,
            world,
            registry,
            game_mode,
            hit_roll,
        );
        with_locomotion(player, |s| *s = locomotion);
    }

    pub fn update_with_locomotion(
        player: &mut PlayerState,
        input: &PlayerInput,
        locomotion: &mut LocomotionState,
        world: &WorldMap,
        registry: &TileRegistry,
        game_mode: u8,
        hit_roll: u64,
    ) {
        use crate::buffs::{BuffKind, Debuff};
        use crate::wings::{
            equipped_wing_stats, has_soaring_insignia, step_wing_flight, WingFlightOutcome,
            WING_GLIDE_MAX_FALL_SPEED,
        };
        if player.hp <= 0 {
            player.wake_from_bed();
            player.jump_hold_timer = 0;
            player.body.velocity = Vec2::ZERO;
            *locomotion = LocomotionState::default();
            return;
        }
        player.tick_hit_timers();
        if player.has_debuff(Debuff::Frozen) || player.has_buff(BuffKind::Stoned) {
            player.body.velocity = Vec2::ZERO;
            Self::keep_in_world(&mut player.body, world);
            player.tick_debuffs();
            return;
        }
        let mut input = *input;
        if player.has_debuff(Debuff::Confused) {
            input.move_axis = -input.move_axis;
        }
        let equipment = player.equipment_stat_modifiers();
        let buff_mods = player.buff_stat_modifiers();
        let acceleration = RUN_ACCELERATION * equipment.acceleration_mult;
        let slowdown = RUN_SLOWDOWN * equipment.acceleration_mult;
        let mut movement = (equipment.movement_speed_mult
            + if player.panic_ticks > 0 { 0.5 } else { 0.0 })
            * buff_mods.move_speed_mult;
        if player.has_debuff(Debuff::Slow) {
            movement *= 0.5;
        }
        if player.has_debuff(Debuff::Burning) {
            movement *= 0.5;
        }
        if player.has_debuff(Debuff::Weak) {
            movement *= 0.9;
        }
        player.tick_debuffs();

        let liquid_sub = crate::breath::detect_liquid_submersion(world, player);
        let in_any_liquid = liquid_sub.in_any_liquid();

        // Sync catalog mount state (active_mount_id takes priority over legacy MountType)
        let mut catalog_mount = player
            .active_mount_id
            .and_then(crate::mount_catalog::lookup_catalog_mount);
        if locomotion.catalog_mount_id != player.active_mount_id {
            locomotion.catalog_mount_id = player.active_mount_id;
            locomotion.catalog_dash_ticks = 0;
            if let Some(row) = catalog_mount {
                locomotion.mount_flight_ticks = u32::from(row.flight_time_max);
                locomotion.unicorn_double_jump_available = row.id == 10;
                player.apply_catalog_mount_height(row.height_boost);
            } else {
                player.apply_catalog_mount_height(0);
            }
        } else if let Some(row) = catalog_mount {
            player.apply_catalog_mount_height(row.height_boost);
        }

        // UFO mount (both legacy and catalog ID 7) dismounts automatically upon touching any liquid
        if catalog_mount.is_some_and(|r| r.id == 7) && in_any_liquid {
            player.dismount_catalog();
            locomotion.catalog_mount_id = None;
            locomotion.catalog_dash_ticks = 0;
            catalog_mount = None;
        }
        if locomotion.mount == Some(MountType::Ufo) && in_any_liquid {
            locomotion.mount = None;
            player.dismount();
        }

        // 0. Double-Tap Directional Dash state machine
        let dash_kind = Self::equipped_dash_kind(player);
        let cur_dir: i8 = if input.move_axis > 0.05 {
            1
        } else if input.move_axis < -0.05 {
            -1
        } else {
            0
        };
        if locomotion.double_tap_timer > 0 {
            locomotion.double_tap_timer -= 1;
            if locomotion.double_tap_timer == 0 {
                locomotion.last_tap_dir = 0;
            }
        }
        if locomotion.dash_cooldown_ticks > 0 {
            locomotion.dash_cooldown_ticks -= 1;
        }
        if locomotion.dash_active_ticks > 0 {
            locomotion.dash_active_ticks -= 1;
            if locomotion.dash_active_ticks == 0 {
                locomotion.dash_dir = 0;
            }
        }
        let mut just_dashed = false;
        if cur_dir != 0 && locomotion.prev_move_dir != cur_dir {
            if dash_kind != DashKind::None
                && cur_dir == locomotion.last_tap_dir
                && locomotion.double_tap_timer > 0
                && locomotion.dash_cooldown_ticks == 0
                && locomotion.mount.is_none()
                && catalog_mount.is_none()
            {
                locomotion.dash_dir = cur_dir;
                locomotion.dash_active_ticks = dash_kind.duration_ticks();
                locomotion.dash_cooldown_ticks = DASH_COOLDOWN_TICKS;
                locomotion.double_tap_timer = 0;
                locomotion.last_tap_dir = 0;
                player.body.velocity.x = f32::from(cur_dir) * dash_kind.impulse_speed();
                player.direction = if cur_dir > 0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
                just_dashed = true;
            } else {
                locomotion.last_tap_dir = cur_dir;
                locomotion.double_tap_timer = DOUBLE_TAP_WINDOW_TICKS;
            }
        }
        locomotion.prev_move_dir = cur_dir;

        // 1. Horizontal movement & facing direction (including catalog mounts, legacy mounts & active dash)
        let catalog_hover_flyer =
            catalog_mount.is_some_and(|r| r.uses_hover() && r.flight_time_max > 0);
        let catalog_swimming = catalog_mount.is_some_and(|r| in_any_liquid && r.swim_speed > 0.0);
        let is_infinite_flyer = if catalog_mount.is_some() {
            catalog_hover_flyer || catalog_swimming
        } else {
            locomotion.mount.is_some_and(MountType::is_infinite_flyer)
        };
        let mut neutralize_gravity = false;

        if let Some(row) = catalog_mount {
            if catalog_hover_flyer {
                let h_speed = if catalog_swimming {
                    row.swim_speed
                } else {
                    row.run_speed.max(row.dash_speed).max(2.0)
                };
                let v_speed = if catalog_swimming {
                    row.swim_speed * 0.75
                } else {
                    row.jump_speed.max(row.run_speed * 0.75).max(3.0)
                };
                let h_accel = (row.acceleration * 4.0).max(0.4);
                if input.move_axis > 0.05 {
                    player.direction = Direction::Right;
                    player.body.velocity.x = (player.body.velocity.x + h_accel).min(h_speed);
                } else if input.move_axis < -0.05 {
                    player.direction = Direction::Left;
                    player.body.velocity.x = (player.body.velocity.x - h_accel).max(-h_speed);
                } else {
                    player.body.velocity.x *= 0.85;
                    if player.body.velocity.x.abs() < 0.05 {
                        player.body.velocity.x = 0.0;
                    }
                }

                // Bee (MountID 5) has finite stamina (320t) and glides when depleted;
                // UFO (7), Drill (8), Cute Fishron (12), Witch's Broom (23), Pirate Ship (44),
                // Dark Mage Book (48), Bat (56), Pixie (61) hover indefinitely.
                let infinite_hover = row.id != 5;
                if infinite_hover || locomotion.mount_flight_ticks > 0 {
                    if input.jump {
                        player.body.velocity.y = -v_speed * player.gravity_sign();
                        player.body.on_ground = false;
                        if !infinite_hover {
                            locomotion.mount_flight_ticks =
                                locomotion.mount_flight_ticks.saturating_sub(1);
                        }
                    } else if input.down {
                        player.body.velocity.y = v_speed * player.gravity_sign();
                        player.body.ignore_platforms = true;
                    } else {
                        player.body.velocity.y = 0.0;
                        player.body.ignore_platforms = false;
                        if !infinite_hover && !player.body.on_ground {
                            locomotion.mount_flight_ticks =
                                locomotion.mount_flight_ticks.saturating_sub(1);
                        }
                    }
                    neutralize_gravity = true;
                } else {
                    player.body.ignore_platforms = input.down;
                    if input.jump
                        && player.body.velocity.y * player.gravity_sign() > BEE_MOUNT_GLIDE_MAX_FALL
                    {
                        player.body.velocity.y = BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
                    }
                }
            } else if catalog_swimming {
                let swim = row.swim_speed;
                let s_accel = (row.acceleration * 3.0).max(0.35);
                if input.move_axis > 0.05 {
                    player.direction = Direction::Right;
                    player.body.velocity.x = (player.body.velocity.x + s_accel).min(swim);
                } else if input.move_axis < -0.05 {
                    player.direction = Direction::Left;
                    player.body.velocity.x = (player.body.velocity.x - s_accel).max(-swim);
                } else {
                    player.body.velocity.x *= 0.88;
                    if player.body.velocity.x.abs() < 0.05 {
                        player.body.velocity.x = 0.0;
                    }
                }
                if input.jump {
                    player.body.velocity.y = -swim * 0.65 * player.gravity_sign();
                    player.body.on_ground = false;
                } else if input.down {
                    player.body.velocity.y = swim * 0.65 * player.gravity_sign();
                    player.body.ignore_platforms = true;
                } else {
                    player.body.velocity.y *= 0.85;
                    player.body.ignore_platforms = false;
                }
                neutralize_gravity = true;
            } else if row.is_minecart() {
                let cart_max = row.run_speed.max(row.dash_speed);
                let cart_accel = row.acceleration.max(0.02);
                let cart_friction = 0.02;
                if input.move_axis > 0.05 {
                    player.direction = Direction::Right;
                    player.body.velocity.x = (player.body.velocity.x + cart_accel).min(cart_max);
                } else if input.move_axis < -0.05 {
                    player.direction = Direction::Left;
                    player.body.velocity.x = (player.body.velocity.x - cart_accel).max(-cart_max);
                } else if player.body.velocity.x > 0.0 {
                    player.body.velocity.x = (player.body.velocity.x - cart_friction).max(0.0);
                } else if player.body.velocity.x < 0.0 {
                    player.body.velocity.x = (player.body.velocity.x + cart_friction).min(0.0);
                }
            } else {
                let max_spd = if row.dash_speed > row.run_speed
                    && input.move_axis.abs() > 0.05
                    && !player.has_debuff(Debuff::Slow)
                {
                    locomotion.catalog_dash_ticks = locomotion
                        .catalog_dash_ticks
                        .saturating_add(1)
                        .min(UNICORN_CHARGE_TICKS);
                    let t = locomotion.catalog_dash_ticks as f32 / UNICORN_CHARGE_TICKS as f32;
                    row.run_speed + (row.dash_speed - row.run_speed) * t
                } else {
                    locomotion.catalog_dash_ticks = 0;
                    row.run_speed
                };
                let active_accel = row.acceleration.max(0.02);
                let brake = slowdown.max(active_accel * 2.0);
                if input.move_axis > 0.05 {
                    player.direction = Direction::Right;
                    if player.body.velocity.x < 0.0 {
                        locomotion.catalog_dash_ticks = 0;
                        player.body.velocity.x = (player.body.velocity.x + brake).min(0.0);
                    } else if player.body.velocity.x < max_spd {
                        player.body.velocity.x =
                            (player.body.velocity.x + active_accel).min(max_spd);
                    }
                } else if input.move_axis < -0.05 {
                    player.direction = Direction::Left;
                    if player.body.velocity.x > 0.0 {
                        locomotion.catalog_dash_ticks = 0;
                        player.body.velocity.x = (player.body.velocity.x - brake).max(0.0);
                    } else if player.body.velocity.x > -max_spd {
                        player.body.velocity.x =
                            (player.body.velocity.x - active_accel).max(-max_spd);
                    }
                } else {
                    locomotion.catalog_dash_ticks = 0;
                    if player.body.velocity.x > 0.0 {
                        player.body.velocity.x = (player.body.velocity.x - brake).max(0.0);
                    } else if player.body.velocity.x < 0.0 {
                        player.body.velocity.x = (player.body.velocity.x + brake).min(0.0);
                    }
                }
            }
        } else if is_infinite_flyer {
            let fly_speed = match locomotion.mount {
                Some(MountType::Ufo) => UFO_FLIGHT_SPEED,
                Some(MountType::WitchBroom) => WITCH_BROOM_FLIGHT_SPEED,
                Some(MountType::CuteFishron) => {
                    if in_any_liquid
                        || player.has_buff(BuffKind::Wet)
                        || player.hp * 2 <= player.effective_max_hp()
                    {
                        CUTE_FISHRON_LIQUID_SPEED
                    } else {
                        CUTE_FISHRON_AIR_SPEED
                    }
                }
                _ => UFO_FLIGHT_SPEED,
            };
            if input.move_axis > 0.05 {
                player.direction = Direction::Right;
                player.body.velocity.x = fly_speed;
            } else if input.move_axis < -0.05 {
                player.direction = Direction::Left;
                player.body.velocity.x = -fly_speed;
            } else {
                player.body.velocity.x *= 0.85;
                if player.body.velocity.x.abs() < 0.05 {
                    player.body.velocity.x = 0.0;
                }
            }
            if input.jump {
                player.body.velocity.y = -fly_speed * player.gravity_sign();
                player.body.on_ground = false;
            } else if input.down {
                player.body.velocity.y = fly_speed * player.gravity_sign();
                player.body.ignore_platforms = true;
            } else {
                player.body.velocity.y = 0.0;
                player.body.ignore_platforms = false;
            }
            neutralize_gravity = true;
        } else if locomotion.is_dashing() {
            if !just_dashed {
                player.body.velocity.x *= 0.97;
            }
        } else if locomotion.mount == Some(MountType::Minecart) {
            let cart_accel = 0.25;
            let cart_friction = 0.02;
            if input.move_axis > 0.05 {
                player.direction = Direction::Right;
                player.body.velocity.x =
                    (player.body.velocity.x + cart_accel).min(MINECART_MAX_SPEED);
            } else if input.move_axis < -0.05 {
                player.direction = Direction::Left;
                player.body.velocity.x =
                    (player.body.velocity.x - cart_accel).max(-MINECART_MAX_SPEED);
            } else if player.body.velocity.x > 0.0 {
                player.body.velocity.x = (player.body.velocity.x - cart_friction).max(0.0);
            } else if player.body.velocity.x < 0.0 {
                player.body.velocity.x = (player.body.velocity.x + cart_friction).min(0.0);
            }
        } else {
            let mut max_run_speed = MAX_RUN_SPEED * movement;
            let mut active_accel = acceleration * movement / equipment.movement_speed_mult;

            if locomotion.mount == Some(MountType::Unicorn) {
                if input.move_axis.abs() > 0.05 && !player.has_debuff(Debuff::Slow) {
                    locomotion.unicorn_charge_ticks = locomotion
                        .unicorn_charge_ticks
                        .saturating_add(1)
                        .min(UNICORN_CHARGE_TICKS);
                    let t = locomotion.unicorn_charge_ticks as f32 / UNICORN_CHARGE_TICKS as f32;
                    max_run_speed =
                        (MAX_RUN_SPEED * 1.5) + (UNICORN_MAX_SPEED - MAX_RUN_SPEED * 1.5) * t;
                    active_accel = 0.35;
                } else {
                    locomotion.unicorn_charge_ticks = 0;
                }
            } else {
                locomotion.unicorn_charge_ticks = 0;
                let has_sprint = Self::has_sprint_boots(player);
                let sprint_target_speed = Self::boot_sprint_speed(player);
                let sprint_threshold = Self::boot_sprint_ticks_threshold(player);

                if has_sprint && input.move_axis.abs() > 0.05 && !player.has_debuff(Debuff::Slow) {
                    locomotion.sprint_run_ticks = locomotion.sprint_run_ticks.saturating_add(1);
                    if locomotion.sprint_run_ticks >= sprint_threshold {
                        max_run_speed = sprint_target_speed * movement;
                        player.body.velocity.x = input.move_axis.signum() * max_run_speed;
                    }
                } else {
                    locomotion.sprint_run_ticks = 0;
                }
            }

            if input.move_axis > 0.05 {
                player.direction = Direction::Right;
                if player.body.velocity.x < 0.0 {
                    locomotion.sprint_run_ticks = 0;
                    locomotion.unicorn_charge_ticks = 0;
                    // Reversing direction: ground friction brakes player quickly
                    player.body.velocity.x = (player.body.velocity.x + slowdown).min(0.0);
                } else if player.body.velocity.x < max_run_speed {
                    player.body.velocity.x =
                        (player.body.velocity.x + active_accel).min(max_run_speed);
                }
            } else if input.move_axis < -0.05 {
                player.direction = Direction::Left;
                if player.body.velocity.x > 0.0 {
                    locomotion.sprint_run_ticks = 0;
                    locomotion.unicorn_charge_ticks = 0;
                    // Reversing direction: ground friction brakes player quickly
                    player.body.velocity.x = (player.body.velocity.x - slowdown).max(0.0);
                } else if player.body.velocity.x > -max_run_speed {
                    player.body.velocity.x =
                        (player.body.velocity.x - active_accel).max(-max_run_speed);
                }
            } else {
                locomotion.sprint_run_ticks = 0;
                locomotion.unicorn_charge_ticks = 0;
                // Deceleration / friction when no directional input is held
                if player.body.velocity.x > 0.0 {
                    player.body.velocity.x = (player.body.velocity.x - slowdown).max(0.0);
                } else if player.body.velocity.x < 0.0 {
                    player.body.velocity.x = (player.body.velocity.x + slowdown).min(0.0);
                }
            }
        }

        let wing_stats = if locomotion.mount.is_none() && catalog_mount.is_none() {
            equipped_wing_stats(player)
        } else {
            None
        };
        let wing_hover_requested = wing_stats.is_some_and(|w| w.has_hover)
            && input.down
            && input.jump
            && !player.body.on_ground;

        // 2. Fast fall / drop-through platforms / Slime mount fast fall
        if !is_infinite_flyer {
            if input.down && !wing_hover_requested {
                if locomotion.mount == Some(MountType::Slime)
                    || catalog_mount.is_some_and(|r| r.id == 3)
                {
                    player.body.max_fall_speed = SLIME_MOUNT_FAST_FALL_SPEED;
                } else {
                    player.body.max_fall_speed = FAST_FALL_MAX_SPEED;
                }
                player.body.ignore_platforms = true;
            } else {
                player.body.max_fall_speed = DEFAULT_MAX_FALL_SPEED;
                player.body.ignore_platforms = false;
            }
        }

        // 3. Jump impulse, variable jump height timer, balloons, multi-jump, wings, and mount flight
        let auto_jump = Self::has_frog_leg(player)
            || locomotion.mount == Some(MountType::Slime)
            || catalog_mount.is_some_and(|r| r.id == 3);
        let can_ground_jump = player.body.on_ground && (player.jump_released || auto_jump);

        let balloon = Self::has_balloon(player);
        let frog_leg = Self::has_frog_leg(player);
        let (base_jump_speed, base_jump_hold) = if let Some(row) = catalog_mount {
            (-row.jump_speed, u32::from(row.jump_height))
        } else {
            let spd = if locomotion.mount == Some(MountType::Slime) {
                SLIME_MOUNT_JUMP_SPEED
            } else if locomotion.mount == Some(MountType::Unicorn) {
                UNICORN_JUMP_SPEED
            } else {
                let mut spd = JUMP_SPEED;
                if balloon {
                    spd *= 1.33;
                }
                if frog_leg {
                    spd -= 1.6;
                }
                spd
            };
            let hold = if balloon { 20 } else { JUMP_HOLD_TICKS };
            (spd, hold)
        };

        if player.body.on_ground || player.is_grappled {
            locomotion.replenish(player);
        }

        locomotion.is_hovering = false;
        let mut wing_gliding = false;

        if !is_infinite_flyer {
            if input.jump {
                if can_ground_jump {
                    // Initial jump trigger from ground
                    player.body.velocity.y = base_jump_speed * player.gravity_sign();
                    player.body.on_ground = false;
                    player.jump_hold_timer = base_jump_hold;
                    player.jump_released = false;
                } else if player.jump_hold_timer > 0 {
                    // Sustained upward thrust while holding jump
                    player.body.velocity.y = base_jump_speed * player.gravity_sign();
                    player.jump_hold_timer -= 1;
                } else if player.jump_released {
                    // Mid-air jump initiation: Extra Jumps -> Unicorn Double Jump -> Mount Flight -> Wings -> Rocket Boots
                    let block_extra = catalog_mount.is_some_and(|r| r.block_extra_jumps());
                    if !block_extra {
                        if let Some(extra_jump) = locomotion.try_consume_extra_jump(player) {
                            player.body.velocity.y =
                                extra_jump.velocity(balloon) * player.gravity_sign();
                            player.jump_released = false;
                            locomotion.active_extra_jump_type = Some(extra_jump);
                            locomotion.active_extra_jump_ticks = extra_jump.sustain_ticks();
                        } else if (locomotion.mount == Some(MountType::Unicorn)
                            || catalog_mount.is_some_and(|r| r.id == 10))
                            && locomotion.unicorn_double_jump_available
                        {
                            locomotion.unicorn_double_jump_available = false;
                            let double_spd =
                                catalog_mount.map_or(UNICORN_JUMP_SPEED, |r| -r.jump_speed);
                            player.body.velocity.y = double_spd * player.gravity_sign();
                            player.jump_released = false;
                        } else if let Some(row) = catalog_mount.filter(|r| r.flight_time_max > 0) {
                            if locomotion.mount_flight_ticks > 0 {
                                let climb = row.jump_speed.clamp(3.0, 5.5);
                                player.body.velocity.y = -climb * player.gravity_sign();
                                locomotion.mount_flight_ticks =
                                    locomotion.mount_flight_ticks.saturating_sub(1);
                            } else if player.body.velocity.y * player.gravity_sign()
                                > BEE_MOUNT_GLIDE_MAX_FALL
                            {
                                player.body.velocity.y =
                                    BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
                            }
                        } else if locomotion.mount == Some(MountType::Bee) {
                            if locomotion.mount_flight_ticks > 0 {
                                player.body.velocity.y =
                                    BEE_MOUNT_FLIGHT_SPEED * player.gravity_sign();
                                locomotion.mount_flight_ticks =
                                    locomotion.mount_flight_ticks.saturating_sub(1);
                            } else if player.body.velocity.y * player.gravity_sign()
                                > BEE_MOUNT_GLIDE_MAX_FALL
                            {
                                player.body.velocity.y =
                                    BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
                            }
                        } else if let Some(stats) = wing_stats {
                            let gravity_sign = player.gravity_sign();
                            let infinite_flight = has_soaring_insignia(player);
                            let outcome = step_wing_flight(
                                &mut player.body.velocity,
                                &mut locomotion.wing_time,
                                stats,
                                input.jump,
                                input.down,
                                input.move_axis,
                                gravity_sign,
                                infinite_flight,
                                in_any_liquid,
                            );
                            match outcome {
                                WingFlightOutcome::Hovering => {
                                    locomotion.is_hovering = true;
                                    neutralize_gravity = true;
                                }
                                WingFlightOutcome::Gliding => {
                                    wing_gliding = true;
                                }
                                WingFlightOutcome::Flying | WingFlightOutcome::Inactive => {}
                            }
                        } else if Self::has_rocket_flight(player)
                            && locomotion.rocket_flight_ticks > 0
                        {
                            player.body.velocity.y = -ROCKET_FLIGHT_SPEED * player.gravity_sign();
                            locomotion.rocket_flight_ticks =
                                locomotion.rocket_flight_ticks.saturating_sub(1);
                        }
                    } else if let Some(row) = catalog_mount.filter(|r| r.flight_time_max > 0) {
                        if locomotion.mount_flight_ticks > 0 {
                            let climb = row.jump_speed.clamp(3.0, 5.5);
                            player.body.velocity.y = -climb * player.gravity_sign();
                            locomotion.mount_flight_ticks =
                                locomotion.mount_flight_ticks.saturating_sub(1);
                        } else if player.body.velocity.y * player.gravity_sign()
                            > BEE_MOUNT_GLIDE_MAX_FALL
                        {
                            player.body.velocity.y =
                                BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
                        }
                    }
                } else if locomotion.active_extra_jump_ticks > 0 {
                    // Sustained boost for Sandstorm / Blizzard extra jumps
                    if let Some(extra_jump) = locomotion.active_extra_jump_type {
                        player.body.velocity.y =
                            extra_jump.velocity(balloon) * player.gravity_sign();
                    }
                    locomotion.active_extra_jump_ticks -= 1;
                } else if let Some(row) = catalog_mount.filter(|r| r.flight_time_max > 0) {
                    if locomotion.mount_flight_ticks > 0 {
                        let climb = row.jump_speed.clamp(3.0, 5.5);
                        player.body.velocity.y = -climb * player.gravity_sign();
                        locomotion.mount_flight_ticks =
                            locomotion.mount_flight_ticks.saturating_sub(1);
                    } else if player.body.velocity.y * player.gravity_sign()
                        > BEE_MOUNT_GLIDE_MAX_FALL
                    {
                        player.body.velocity.y = BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
                    }
                } else if locomotion.mount == Some(MountType::Bee) {
                    if locomotion.mount_flight_ticks > 0 {
                        player.body.velocity.y = BEE_MOUNT_FLIGHT_SPEED * player.gravity_sign();
                        locomotion.mount_flight_ticks =
                            locomotion.mount_flight_ticks.saturating_sub(1);
                    } else if player.body.velocity.y * player.gravity_sign()
                        > BEE_MOUNT_GLIDE_MAX_FALL
                    {
                        player.body.velocity.y = BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
                    }
                } else if let Some(stats) = wing_stats {
                    let gravity_sign = player.gravity_sign();
                    let infinite_flight = has_soaring_insignia(player);
                    let outcome = step_wing_flight(
                        &mut player.body.velocity,
                        &mut locomotion.wing_time,
                        stats,
                        input.jump,
                        input.down,
                        input.move_axis,
                        gravity_sign,
                        infinite_flight,
                        in_any_liquid,
                    );
                    match outcome {
                        WingFlightOutcome::Hovering => {
                            locomotion.is_hovering = true;
                            neutralize_gravity = true;
                        }
                        WingFlightOutcome::Gliding => {
                            wing_gliding = true;
                        }
                        WingFlightOutcome::Flying | WingFlightOutcome::Inactive => {}
                    }
                } else if Self::has_rocket_flight(player) && locomotion.rocket_flight_ticks > 0 {
                    player.body.velocity.y = -ROCKET_FLIGHT_SPEED * player.gravity_sign();
                    locomotion.rocket_flight_ticks =
                        locomotion.rocket_flight_ticks.saturating_sub(1);
                }
            } else {
                // Jump button released early: cancel remaining hold timer
                player.jump_hold_timer = 0;
                player.jump_released = true;
                locomotion.active_extra_jump_ticks = 0;
                locomotion.active_extra_jump_type = None;
            }
        }

        let was_airborne = !player.body.on_ground;

        // 4. Run physics integration and collision resolution
        player.body.inverted_gravity = player.inverted_gravity;
        let saved_gravity = player.body.gravity;
        if neutralize_gravity {
            player.body.gravity = 0.0;
        }
        CollisionSolver::step(&mut player.body, world, registry);
        if neutralize_gravity {
            player.body.gravity = saved_gravity;
        }
        Self::keep_in_world(&mut player.body, world);

        // 4a. Post-physics glide clamping for Bee Mount, Catalog Flight Mounts, Wings, and Featherfall
        if (locomotion.mount == Some(MountType::Bee)
            || catalog_mount.is_some_and(|r| r.flight_time_max > 0))
            && input.jump
            && !player.body.on_ground
            && locomotion.mount_flight_ticks == 0
            && !neutralize_gravity
            && player.body.velocity.y * player.gravity_sign() > BEE_MOUNT_GLIDE_MAX_FALL
        {
            player.body.velocity.y = BEE_MOUNT_GLIDE_MAX_FALL * player.gravity_sign();
        }
        if wing_gliding
            && !player.body.on_ground
            && player.body.velocity.y * player.gravity_sign() > WING_GLIDE_MAX_FALL_SPEED
        {
            player.body.velocity.y = WING_GLIDE_MAX_FALL_SPEED * player.gravity_sign();
        }
        if locomotion.is_hovering {
            player.body.velocity.y = 0.0;
        }

        // 4b. Liquid interaction: Slime mount buoyancy and water walking boots
        let in_soft_liquid = touches_soft_liquid(world, player.body.aabb());
        if in_soft_liquid
            && (locomotion.mount == Some(MountType::Slime)
                || catalog_mount.is_some_and(|r| r.id == 3))
        {
            player.body.velocity.y = -5.0 * player.gravity_sign();
        }

        if Self::can_walk_on_liquids(player) && !input.down {
            if let Some(surface) =
                get_liquid_surface_below(world, player.body.aabb(), Self::has_lava_immunity(player))
            {
                let feet_y = if player.inverted_gravity {
                    player.body.position.y()
                } else {
                    player.body.position.y() + player.body.size.y
                };
                let moving_down = player.body.velocity.y * player.gravity_sign() >= 0.0;
                if moving_down && (feet_y - surface).abs() <= 8.0 {
                    if player.inverted_gravity {
                        player.body.position.0.y = surface;
                    } else {
                        player.body.position.0.y = surface - player.body.size.y;
                    }
                    player.body.velocity.y = 0.0;
                    player.body.on_ground = true;
                }
            }
        }

        // 5. Collision reactions: ceiling / ground cancel jump hold timer
        if player.body.against_ceiling || player.body.on_ground {
            player.jump_hold_timer = 0;
            locomotion.active_extra_jump_ticks = 0;
            locomotion.active_extra_jump_type = None;
        }

        // 5b. Landing fall damage and post-move liquid check
        let prev_mount = with_locomotion(player, |s| s.mount);
        if prev_mount != locomotion.mount {
            with_locomotion(player, |s| s.mount = locomotion.mount);
        }
        update_post_move_fall_state(player, world, game_mode, hit_roll, was_airborne);

        // 6. Update entity timers
        if player.item_animation_ticks > 0 {
            player.item_animation_ticks -= 1;
        }
        player.tick_item_use_animation();
    }

    // --- Boot Progression Helpers ---

    #[inline]
    pub fn has_sprint_boots(player: &PlayerState) -> bool {
        player.inventory.accessories.iter().any(|a| {
            !a.is_empty()
                && matches!(
                    a.id.0,
                    54 | 1579 | 3200 | 4055 | 405 | 898 | 4038 | 1862 | 5000
                )
        })
    }

    #[inline]
    pub fn has_rocket_flight(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 128 | 405 | 898 | 4038 | 1862 | 5000))
    }

    #[inline]
    pub fn boot_sprint_speed(player: &PlayerState) -> f32 {
        if player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 898 | 4038 | 1862 | 5000))
        {
            LIGHTNING_MAX_SPEED
        } else if Self::has_sprint_boots(player) {
            HERMES_MAX_SPEED
        } else {
            MAX_RUN_SPEED
        }
    }

    #[inline]
    pub fn boot_sprint_ticks_threshold(player: &PlayerState) -> u32 {
        if player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 898 | 4038 | 1862 | 5000))
        {
            LIGHTNING_SPRINT_TICKS
        } else {
            HERMES_SPRINT_TICKS
        }
    }

    #[inline]
    pub fn can_walk_on_liquids(player: &PlayerState) -> bool {
        player.has_buff(crate::buffs::BuffKind::WaterWalking)
            || player
                .inventory
                .accessories
                .iter()
                .any(|a| !a.is_empty() && matches!(a.id.0, 863 | 908 | 907 | 5000))
    }

    #[inline]
    pub fn has_flipper(player: &PlayerState) -> bool {
        player.has_buff(crate::buffs::BuffKind::Flipper)
            || player
                .inventory
                .accessories
                .iter()
                .any(|a| !a.is_empty() && matches!(a.id.0, 187 | 394 | 1860 | 1861 | 3110))
    }

    #[inline]
    pub fn has_ice_mobility(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 1862 | 5000 | 962))
    }

    #[inline]
    pub fn has_lava_immunity(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 907 | 908 | 5000))
    }

    #[inline]
    pub fn has_fire_block_immunity(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 193 | 397 | 907 | 5000 | 1253))
    }

    // --- Multi-Jump & Balloon Helpers ---

    #[inline]
    pub fn has_balloon(player: &PlayerState) -> bool {
        player.inventory.accessories.iter().any(|a| {
            !a.is_empty()
                && matches!(
                    a.id.0,
                    159 | 399
                        | 858
                        | 859
                        | 1864
                        | 3245
                        | 1163
                        | 5355
                        | 1250
                        | 1251
                        | 1252
                        | 3244
                        | 3246
                        | 3247
                )
        })
    }

    #[inline]
    pub fn has_sandstorm_jump(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 857 | 859 | 1252 | 3246 | 1163 | 5355))
    }

    #[inline]
    pub fn has_blizzard_jump(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 987 | 858 | 1251 | 1163 | 5355))
    }

    #[inline]
    pub fn has_fart_jump(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 1863 | 1864 | 3244))
    }

    #[inline]
    pub fn has_tsunami_jump(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 3201 | 3245 | 3247))
    }

    #[inline]
    pub fn has_cloud_jump(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 53 | 399 | 1250 | 1163 | 5355))
    }

    #[inline]
    pub fn has_horseshoe_fall_immunity(player: &PlayerState) -> bool {
        player.inventory.accessories.iter().any(|a| {
            !a.is_empty()
                && matches!(
                    a.id.0,
                    158 | 1253 | 5355 | 1250 | 1251 | 1252 | 3244 | 3246 | 3247
                )
        })
    }

    // --- Obsidian Shield & Frog Leg Helpers ---

    #[inline]
    pub fn is_knockback_immune(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 397 | 156 | 1613))
    }

    #[inline]
    pub fn apply_knockback(player: &mut PlayerState, kb: Vec2) {
        if !Self::is_knockback_immune(player) {
            player.body.velocity += kb;
        }
    }

    #[inline]
    pub fn has_frog_leg(player: &PlayerState) -> bool {
        player
            .inventory
            .accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 2423 | 4712 | 3998 | 3997 | 3996))
    }

    #[inline]
    pub fn safe_fall_tiles(player: &PlayerState) -> f32 {
        if Self::has_frog_leg(player) {
            40.0
        } else {
            25.0
        }
    }

    // --- Double-Tap Dash Helpers ---

    /// Detects the active directional dash capability from armor set bonus or accessories.
    pub fn equipped_dash_kind(player: &PlayerState) -> DashKind {
        if player
            .inventory
            .get_equipment_stat_modifiers()
            .solar_shield_dash
        {
            return DashKind::SolarFlare;
        }
        let active_slots = player.active_accessory_slots(u8::from(
            player.demon_heart_used || player.inventory.demon_heart_used,
        ));
        let accessories = &player.inventory.accessories[..active_slots];
        if accessories
            .iter()
            .any(|a| !a.is_empty() && matches!(a.id.0, 977 | 984))
        {
            DashKind::TabiOrNinja
        } else if accessories.iter().any(|a| !a.is_empty() && a.id.0 == 3097) {
            DashKind::ShieldOfCthulhu
        } else {
            DashKind::None
        }
    }

    /// Returns `true` if the player is currently mid-dash.
    #[inline]
    pub fn is_dashing(player: &PlayerState) -> bool {
        with_locomotion(player, |s| s.is_dashing())
    }

    /// Returns melee ram damage if dashing with Shield of Cthulhu (30) or Solar Flare (150).
    #[inline]
    pub fn dash_bonk_damage(player: &PlayerState) -> i32 {
        with_locomotion(player, |s| s.dash_bonk_damage(player))
    }

    /// Resolves a dash-bonk collision with an enemy: returns ram damage (30 for Shield of Cthulhu,
    /// 150 for Solar Flare), grants brief invincibility frames, and applies bounce-back velocity.
    pub fn resolve_dash_bonk(player: &mut PlayerState, locomotion: &mut LocomotionState) -> i32 {
        let dmg = locomotion.dash_bonk_damage(player);
        if dmg <= 0 {
            return 0;
        }
        let dash_kind = Self::equipped_dash_kind(player);
        let dir = if locomotion.dash_dir != 0 {
            f32::from(locomotion.dash_dir)
        } else if player.direction == Direction::Left {
            -1.0
        } else {
            1.0
        };
        player.body.velocity.x = -dir * 9.0;
        player.body.velocity.y = -4.0 * player.gravity_sign();
        let iframes = match dash_kind {
            DashKind::SolarFlare => 20,
            _ => 12,
        };
        player.immune_time_ticks = player.immune_time_ticks.max(iframes);
        locomotion.dash_active_ticks = 0;
        locomotion.dash_dir = 0;
        dmg
    }

    /// Resolves a dash-bonk collision using the player's stored locomotion state.
    pub fn on_dash_bonk(player: &mut PlayerState) -> i32 {
        let mut loc = with_locomotion(player, |s| *s);
        let dmg = Self::resolve_dash_bonk(player, &mut loc);
        with_locomotion(player, |s| *s = loc);
        dmg
    }

    // --- Mount Helpers ---

    #[inline]
    pub fn current_mount(player: &PlayerState) -> Option<MountType> {
        with_locomotion(player, |s| s.mount)
    }

    /// Returns the active [`crate::mount_catalog::CatalogMountRow`] when mounted via `player.active_mount_id`.
    #[inline]
    pub fn current_catalog_mount(
        player: &PlayerState,
    ) -> Option<&'static crate::mount_catalog::CatalogMountRow> {
        player.active_catalog_mount()
    }

    #[inline]
    pub fn is_mounted(player: &PlayerState) -> bool {
        Self::current_mount(player).is_some() || player.active_mount_id.is_some()
    }

    #[inline]
    pub fn set_mount(player: &PlayerState, mount: Option<MountType>) {
        with_locomotion(player, |s| {
            s.mount = mount;
            if mount == Some(MountType::Unicorn) {
                s.unicorn_double_jump_available = true;
            }
        });
    }

    /// Returns the damage multiplier granted by Cute Fishron mount (1.15x in liquid or below 50% HP).
    #[inline]
    pub fn cute_fishron_damage_multiplier(player: &PlayerState, in_liquid: bool) -> f32 {
        if Self::current_mount(player) == Some(MountType::CuteFishron)
            && (in_liquid
                || player.has_buff(crate::buffs::BuffKind::Wet)
                || player.hp * 2 <= player.effective_max_hp())
        {
            1.15
        } else {
            1.0
        }
    }

    pub fn toggle_mount(player: &mut PlayerState) -> Option<MountType> {
        with_locomotion(player, |s| {
            if s.mount.is_some() {
                s.mount = None;
                return None;
            }
            let has_item = |ids: &[i32]| {
                player
                    .inventory
                    .accessories
                    .iter()
                    .chain(player.inventory.slots.iter())
                    .any(|i| !i.is_empty() && ids.contains(&i.id.0))
            };
            if has_item(&[2430]) {
                s.mount = Some(MountType::Slime);
                s.mount_flight_ticks = 0;
                Some(MountType::Slime)
            } else if has_item(&[2502]) {
                s.mount = Some(MountType::Bee);
                s.mount_flight_ticks = BEE_MOUNT_FLIGHT_MAX_TICKS;
                Some(MountType::Bee)
            } else if has_item(&[3260]) {
                s.mount = Some(MountType::Unicorn);
                s.unicorn_double_jump_available = true;
                s.unicorn_charge_ticks = 0;
                Some(MountType::Unicorn)
            } else if has_item(&[2769]) {
                s.mount = Some(MountType::Ufo);
                Some(MountType::Ufo)
            } else if has_item(&[4796, 4444]) {
                s.mount = Some(MountType::WitchBroom);
                Some(MountType::WitchBroom)
            } else if has_item(&[4981, 3367]) {
                s.mount = Some(MountType::CuteFishron);
                Some(MountType::CuteFishron)
            } else if has_item(&[2343, 2768, 4443]) {
                s.mount = Some(MountType::Minecart);
                Some(MountType::Minecart)
            } else {
                None
            }
        })
    }

    /// Triggers an enemy bounce if mounted on Slime Mount.
    pub fn bounce_on_enemy(player: &mut PlayerState) -> bool {
        if Self::current_mount(player) == Some(MountType::Slime) {
            player.body.velocity.y = SLIME_MOUNT_JUMP_SPEED * player.gravity_sign();
            player.fall_start_y = player.body.position.y();
            true
        } else {
            false
        }
    }

    // --- Melee Speed Multiplier Calculations ---

    #[inline]
    pub fn effective_melee_use_time(player: &PlayerState, base_use_time: u32) -> u32 {
        let mult = player.melee_speed_multiplier().max(0.1);
        ((base_use_time as f32 / mult).round() as u32).max(1)
    }

    #[inline]
    pub fn effective_melee_animation_time(player: &PlayerState, base_use_animation: u32) -> u32 {
        let mult = player.melee_speed_multiplier().max(0.1);
        ((base_use_animation as f32 / mult).round() as u32).max(1)
    }

    // --- Locomotion State Accessors ---

    pub fn get_locomotion_state(player: &PlayerState) -> LocomotionState {
        with_locomotion(player, |s| *s)
    }

    pub fn set_locomotion_state(player: &PlayerState, state: LocomotionState) {
        with_locomotion(player, |s| *s = state);
    }

    /// Keep the full player body inside the playable map. Vertical edges act
    /// as floor or ceiling according to the direction of gravity.
    pub fn keep_in_world(body: &mut PhysicsBody, world: &WorldMap) {
        let extent = Vec2::new(world.width_tiles as f32, world.height_tiles as f32) * TILE_SIZE;
        let limit = (extent - body.size).max(Vec2::ZERO);
        let position = body.position.0;
        let bounded = position.clamp(Vec2::ZERO, limit);
        let inverted = body.is_inverted_gravity();
        if position.x < 0.0 {
            body.against_wall_left = true;
            body.velocity.x = body.velocity.x.max(0.0);
        } else if position.x > limit.x {
            body.against_wall_right = true;
            body.velocity.x = body.velocity.x.min(0.0);
        }
        if position.y < 0.0 {
            body.on_ground |= inverted;
            body.against_ceiling |= !inverted;
            body.velocity.y = body.velocity.y.max(0.0);
        } else if position.y > limit.y {
            body.on_ground |= !inverted;
            body.against_ceiling |= inverted;
            body.velocity.y = body.velocity.y.min(0.0);
        }
        body.position = WorldPos(bounded);
    }

    pub fn reset_locomotion_state(player: &PlayerState) {
        with_locomotion(player, |s| *s = LocomotionState::default());
    }
}

/// Authentic Terraria liquid viscosity, swimming, and liquid-surface walking helper:
/// - Water Walking Boots / Terraspark Boots (`has_water_walk`): walk on liquid surfaces without sinking.
/// - Water / Lava / Shimmer: 0.5x horizontal speed and reduced terminal fall speed (`3.0 px/tick`).
/// - Honey: 0.25x horizontal speed and heavy viscosity (`1.5 px/tick` max fall).
/// - Flipper (`has_flipper`): grants upward swimming impulse while submerged.
pub fn apply_liquid_physics(
    body: &mut PhysicsBody,
    in_water: bool,
    in_lava: bool,
    in_honey: bool,
    in_shimmer: bool,
    has_flipper: bool,
    has_water_walk: bool,
) {
    if !in_water && !in_lava && !in_honey && !in_shimmer {
        return;
    }
    let sign = if body.is_inverted_gravity() {
        -1.0
    } else {
        1.0
    };

    // Water Walking Boots / Terraspark Boots let the player walk across liquid surfaces
    if has_water_walk && !body.ignore_platforms && (in_water || in_honey || in_shimmer) && !in_lava
    {
        if body.velocity.y * sign >= 0.0 {
            body.velocity.y = 0.0;
            body.on_ground = true;
        }
        return;
    }

    if in_honey {
        body.velocity.x *= 0.25;
        body.max_fall_speed = body.max_fall_speed.min(1.5);
        if body.velocity.y * sign > 1.5 {
            body.velocity.y = 1.5 * sign;
        }
        if has_flipper {
            body.velocity.y = -3.0 * sign;
        }
    } else {
        // Water, Lava, or Shimmer
        body.velocity.x *= 0.5;
        body.max_fall_speed = body.max_fall_speed.min(3.0);
        if body.velocity.y * sign > 3.0 {
            body.velocity.y = 3.0 * sign;
        }
        if has_flipper {
            body.velocity.y = -4.5 * sign;
        }
    }
}

fn touches_soft_liquid(world: &WorldMap, bounds: AABB) -> bool {
    let min = WorldPos(bounds.min).to_tile_pos();
    let max = WorldPos(bounds.max).to_tile_pos();
    for y in min.y..=max.y {
        for x in min.x..=max.x {
            let Some(tile) = world.get_tile(TilePos::new(x, y)) else {
                continue;
            };
            // Water (1), Honey (3), and Shimmer (4) break falls; Lava (2) does not.
            if tile.liquid_amount == 0 || !matches!(tile.liquid_type, 1 | 3 | 4) {
                continue;
            }
            let surface = (y + 1) as f32 * 16.0 - f32::from(tile.liquid_amount) / 255.0 * 16.0;
            if bounds.max.x > x as f32 * 16.0
                && bounds.min.x < (x + 1) as f32 * 16.0
                && bounds.max.y > surface
                && bounds.min.y < (y + 1) as f32 * 16.0
            {
                return true;
            }
        }
    }
    false
}

fn get_liquid_surface_below(world: &WorldMap, bounds: AABB, allow_lava: bool) -> Option<f32> {
    let min = WorldPos(bounds.min).to_tile_pos();
    let max = WorldPos(bounds.max).to_tile_pos();
    for y in min.y..=(max.y + 1) {
        for x in min.x..=max.x {
            let Some(tile) = world.get_tile(TilePos::new(x, y)) else {
                continue;
            };
            if tile.liquid_amount == 0 {
                continue;
            }
            let valid = match tile.liquid_type {
                1 | 3 | 4 => true, // Water, Honey, Shimmer
                2 => allow_lava,   // Lava allowed with Lava Waders / Terraspark
                _ => false,
            };
            if !valid {
                continue;
            }
            let surface = (y + 1) as f32 * 16.0 - f32::from(tile.liquid_amount) / 255.0 * 16.0;
            if bounds.max.x > x as f32 * 16.0 && bounds.min.x < (x + 1) as f32 * 16.0 {
                return Some(surface);
            }
        }
    }
    None
}

fn update_post_move_fall_state(
    player: &mut PlayerState,
    world: &WorldMap,
    game_mode: u8,
    hit_roll: u64,
    was_airborne: bool,
) {
    if touches_soft_liquid(world, player.body.aabb()) {
        player.fall_start_y = player.body.position.y();
    } else if was_airborne && player.body.on_ground {
        if PlayerController::has_horseshoe_fall_immunity(player)
            || crate::wings::player_has_wings(player)
            || player.has_buff(crate::buffs::BuffKind::Featherfall)
            || player
                .active_mount_id
                .and_then(crate::mount_catalog::lookup_catalog_mount)
                .is_some_and(|m| m.fall_damage_mult <= 0.0)
            || (player.active_mount_id.is_none()
                && PlayerController::current_mount(player)
                    .is_some_and(MountType::negates_fall_damage))
        {
            player.fall_start_y = player.body.position.y();
        } else if PlayerController::has_frog_leg(player) {
            let fall_px =
                ((player.body.position.y() - player.fall_start_y) * player.gravity_sign()).max(0.0);
            let fall_tiles = fall_px / 16.0;
            if fall_tiles <= 40.0 {
                player.fall_start_y = player.body.position.y();
            } else {
                let adjusted_fall_start =
                    player.body.position.y() - (fall_px - 240.0) * player.gravity_sign();
                player.fall_start_y = adjusted_fall_start;
                player.check_fall_damage_with_context(game_mode, hit_roll);
            }
        } else {
            player.check_fall_damage_with_context(game_mode, hit_roll);
        }
    } else if player.body.velocity.y * player.gravity_sign() <= 0.0
        || player.body.on_ground
        || player.is_grappled
    {
        player.fall_start_y = player.body.position.y();
    }
}

/// Smooth camera follow helper targeting player position with linear interpolation or direct centering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFollow {
    pub position: WorldPos,
    /// Interpolation weight per tick (0.0 to 1.0). 1.0 means instant snap; 0.1 provides smooth tracking.
    pub lerp_factor: f32,
}

impl Default for CameraFollow {
    fn default() -> Self {
        Self {
            position: WorldPos::ZERO,
            lerp_factor: 0.1,
        }
    }
}

impl CameraFollow {
    pub fn new(initial_pos: WorldPos) -> Self {
        Self {
            position: initial_pos,
            lerp_factor: 0.1,
        }
    }

    pub fn with_lerp_factor(mut self, lerp_factor: f32) -> Self {
        self.lerp_factor = lerp_factor.clamp(0.0, 1.0);
        self
    }

    /// Snaps camera immediately to target without interpolation.
    #[inline]
    pub fn snap_to(&mut self, target: WorldPos) {
        self.position = target;
    }

    /// Smoothly updates camera position towards target position using lerp factor.
    #[inline]
    pub fn update(&mut self, target: WorldPos) -> WorldPos {
        if self.lerp_factor >= 1.0 {
            self.position = target;
        } else {
            self.position = WorldPos(self.position.0.lerp(target.0, self.lerp_factor));
        }
        self.position
    }

    /// Smoothly updates camera position towards player's center.
    #[inline]
    pub fn update_player(&mut self, player: &PlayerState) -> WorldPos {
        self.update(WorldPos(player.center()))
    }

    /// Clamps camera position so that the viewport stays within the given world pixel bounds.
    #[inline]
    pub fn clamp_to_world(&mut self, min: Vec2, max: Vec2) {
        self.position.0 = self.position.0.clamp(min, max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::ItemId;

    #[test]
    fn movement_stays_inside_map_and_can_jump_from_the_edge_with_either_gravity() {
        let world = WorldMap::new(24, 24);
        let registry = TileRegistry::new();
        for inverted in [false, true] {
            let mut player = PlayerState::new("Edge", WorldPos::ZERO);
            let limit = Vec2::splat(24.0 * TILE_SIZE) - player.body.size;
            player.body.position = if inverted {
                WorldPos(Vec2::splat(0.1))
            } else {
                WorldPos(limit - Vec2::splat(0.1))
            };
            player.set_inverted_gravity(inverted);
            player.fall_start_y = player.body.position.y();
            let outward = if inverted { -1.0 } else { 1.0 };
            player.body.velocity = Vec2::splat(outward * 2.0);
            PlayerController::update(
                &mut player,
                &PlayerInput {
                    move_axis: outward,
                    ..PlayerInput::idle()
                },
                &world,
                &registry,
            );
            assert_eq!(
                player.body.position.0,
                if inverted { Vec2::ZERO } else { limit }
            );
            assert_eq!(player.body.velocity, Vec2::ZERO);
            assert!(player.body.on_ground);
            assert!(if inverted {
                player.body.against_wall_left
            } else {
                player.body.against_wall_right
            });

            PlayerController::update(
                &mut player,
                &PlayerInput {
                    move_axis: -outward,
                    jump: true,
                    down: false,
                },
                &world,
                &registry,
            );
            assert!(player.body.position.0.cmpgt(Vec2::ZERO).all());
            assert!(player.body.position.0.cmplt(limit).all());
            assert!(!player.body.on_ground);
        }
    }

    #[test]
    fn shadow_armor_changes_acceleration_deceleration_and_maximum_speed() {
        use terraria_core::prelude::ItemId;
        use terraria_items::prelude::Item;
        let world = WorldMap::new(128, 128);
        let mut player = PlayerState::new("Shadow", WorldPos::new(800.0, 750.0));
        player.inventory.armor = [
            Item::new(ItemId::SHADOW_HELMET, 1),
            Item::new(ItemId::SHADOW_SCALEMAIL, 1),
            Item::new(ItemId::SHADOW_GREAVES, 1),
        ];
        let registry = TileRegistry::new();
        PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        assert!((player.body.velocity.x - 0.14).abs() < 0.001);
        for _ in 0..100 {
            PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        }
        assert!((player.body.velocity.x - 3.45).abs() < 0.001);
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        assert!((player.body.velocity.x - 3.10).abs() < 0.001);
    }
    use terraria_core::prelude::TileId;
    use terraria_world::prelude::{Tile, TileProperties};

    fn setup_test_world() -> (WorldMap, TileRegistry) {
        let world = WorldMap::new(20, 20);
        let mut registry = TileRegistry::new();
        registry.register(
            TileId(1),
            TileProperties {
                solid: true,
                ..Default::default()
            },
        );
        registry.register(
            TileId(2),
            TileProperties {
                solid: true,
                platform: true,
                ..Default::default()
            },
        );
        (world, registry)
    }

    #[test]
    fn test_horizontal_acceleration_right() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        let input = PlayerInput::right();

        // Tick 1: Accelerates by RUN_ACCELERATION (0.08)
        PlayerController::update(&mut player, &input, &world, &registry);
        assert!((player.body.velocity.x - RUN_ACCELERATION).abs() < 1e-4);
        assert_eq!(player.direction, Direction::Right);

        // Tick 2: 0.16
        PlayerController::update(&mut player, &input, &world, &registry);
        assert!((player.body.velocity.x - 0.16).abs() < 1e-4);

        // Run 40 ticks: Should clamp cleanly at MAX_RUN_SPEED (3.0)
        for _ in 0..40 {
            PlayerController::update(&mut player, &input, &world, &registry);
        }
        assert_eq!(player.body.velocity.x, MAX_RUN_SPEED);
        assert_eq!(player.direction, Direction::Right);
    }

    #[test]
    fn test_horizontal_acceleration_left() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        let input = PlayerInput::left();

        // Tick 1: Accelerates left by -RUN_ACCELERATION (-0.08)
        PlayerController::update(&mut player, &input, &world, &registry);
        assert!((player.body.velocity.x - (-RUN_ACCELERATION)).abs() < 1e-4);
        assert_eq!(player.direction, Direction::Left);

        // Run 40 ticks: Should clamp cleanly at -MAX_RUN_SPEED (-3.0)
        for _ in 0..40 {
            PlayerController::update(&mut player, &input, &world, &registry);
        }
        assert_eq!(player.body.velocity.x, -MAX_RUN_SPEED);
        assert_eq!(player.direction, Direction::Left);
    }

    #[test]
    fn test_horizontal_deceleration_friction() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        player.body.velocity.x = 3.0;
        let idle = PlayerInput::idle();

        // Tick 1: Decelerates by RUN_SLOWDOWN (0.2) -> 2.8
        PlayerController::update(&mut player, &idle, &world, &registry);
        assert!((player.body.velocity.x - 2.8).abs() < 1e-4);

        // Tick 2: 2.6
        PlayerController::update(&mut player, &idle, &world, &registry);
        assert!((player.body.velocity.x - 2.6).abs() < 1e-4);

        // After 15 ticks total: from 3.0 down to exactly 0.0 without overshoot
        for _ in 0..15 {
            PlayerController::update(&mut player, &idle, &world, &registry);
        }
        assert_eq!(player.body.velocity.x, 0.0);

        // Negative velocity deceleration: from -3.0 to 0.0
        player.body.velocity.x = -3.0;
        for _ in 0..15 {
            PlayerController::update(&mut player, &idle, &world, &registry);
        }
        assert_eq!(player.body.velocity.x, 0.0);
    }

    #[test]
    fn test_direction_reversal_braking() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        player.body.velocity.x = 2.0;
        player.direction = Direction::Right;

        // Player is moving Right at 2.0 px/tick, but presses Left
        let input_left = PlayerInput::left();
        PlayerController::update(&mut player, &input_left, &world, &registry);

        // Facing direction switches to Left immediately
        assert_eq!(player.direction, Direction::Left);
        // Turning friction brakes the entity by RUN_SLOWDOWN (0.2)
        assert!((player.body.velocity.x - 1.8).abs() < 1e-4);
    }

    #[test]
    fn test_jump_impulse() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        player.body.on_ground = true;
        player.body.velocity.y = 0.0;

        let input = PlayerInput::jump_only();
        PlayerController::update(&mut player, &input, &world, &registry);

        // Jump impulse sets velocity.y = JUMP_SPEED (-5.01) before physics step adds gravity (+0.4)
        // Resulting velocity.y should be -4.61
        assert!((player.body.velocity.y - (JUMP_SPEED + 0.4)).abs() < 1e-4);
        assert!(!player.body.on_ground);
        // Jump hold timer initialized to 15 ticks of sustained hold remaining
        assert_eq!(player.jump_hold_timer, JUMP_HOLD_TICKS);
    }

    #[test]
    fn test_variable_jump_height_tap_vs_hold() {
        let (world, registry) = setup_test_world();

        // 1. Simulate Tap Jump (holding jump for 1 tick only)
        let mut tap_player = PlayerState::new("Tap", WorldPos::new(100.0, 200.0));
        tap_player.body.on_ground = true;

        let mut tap_min_y = tap_player.body.position.y();
        // Tick 1: Jump pressed
        PlayerController::update(
            &mut tap_player,
            &PlayerInput::jump_only(),
            &world,
            &registry,
        );
        tap_min_y = tap_min_y.min(tap_player.body.position.y());

        // Subsequent ticks: Jump button released
        for _ in 0..40 {
            PlayerController::update(&mut tap_player, &PlayerInput::idle(), &world, &registry);
            tap_min_y = tap_min_y.min(tap_player.body.position.y());
            if tap_player.body.velocity.y >= 0.0 {
                break; // Reached jump apex
            }
        }
        let tap_height = 200.0 - tap_min_y;

        // 2. Simulate Hold Jump (holding jump for all 15 ticks)
        let mut hold_player = PlayerState::new("Hold", WorldPos::new(100.0, 200.0));
        hold_player.body.on_ground = true;

        let mut hold_min_y = hold_player.body.position.y();
        for _ in 0..15 {
            PlayerController::update(
                &mut hold_player,
                &PlayerInput::jump_only(),
                &world,
                &registry,
            );
            hold_min_y = hold_min_y.min(hold_player.body.position.y());
        }
        // Let it coast to apex under gravity
        for _ in 0..40 {
            PlayerController::update(&mut hold_player, &PlayerInput::idle(), &world, &registry);
            hold_min_y = hold_min_y.min(hold_player.body.position.y());
            if hold_player.body.velocity.y >= 0.0 {
                break;
            }
        }
        let hold_height = 200.0 - hold_min_y;

        // Verification:
        // Hold jump reaches ~6 blocks (96 pixels); Tap jump reaches ~1.8-3 blocks (28-48 pixels)
        // Hold jump height must be significantly higher than tap jump (greater than 2x)
        assert!(
            hold_height > tap_height * 2.0,
            "Hold height ({hold_height}) should be > 2x tap height ({tap_height})"
        );
        assert!(
            hold_height > 85.0 && hold_height < 115.0,
            "Hold jump height should reach ~6 blocks (~96 px), actual: {hold_height}"
        );
        assert!(
            tap_height > 25.0 && tap_height < 50.0,
            "Tap jump height should reach ~2-3 blocks, actual: {tap_height}"
        );
    }

    #[test]
    fn test_fast_fall_down_input() {
        let (_, registry) = setup_test_world();
        let world = WorldMap::new(20, 80);

        // Normal falling without down input
        let mut normal_player = PlayerState::new("Normal", WorldPos::new(100.0, 0.0));
        for _ in 0..50 {
            PlayerController::update(&mut normal_player, &PlayerInput::idle(), &world, &registry);
        }
        assert_eq!(normal_player.body.velocity.y, DEFAULT_MAX_FALL_SPEED);

        // Fast falling with input.down = true
        let mut fast_player = PlayerState::new("Fast", WorldPos::new(100.0, 0.0));
        for _ in 0..60 {
            PlayerController::update(
                &mut fast_player,
                &PlayerInput::down_only(),
                &world,
                &registry,
            );
        }
        assert_eq!(fast_player.body.velocity.y, FAST_FALL_MAX_SPEED);
    }

    #[test]
    fn test_drop_through_platforms() {
        let (world, registry) = setup_test_world();

        // Place platform tile at (5, 5) -> y = 80.0
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(2));
        tile.set_active(true);
        world.set_tile(terraria_core::prelude::TilePos::new(5, 5), tile);

        // Case 1: Falling onto platform without down input lands on top of platform
        let mut player = PlayerState::new("Hero", WorldPos::new(80.0, 30.0));
        for _ in 0..20 {
            PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        }
        assert!(player.is_on_ground());
        assert_eq!(
            player.body.position.y(),
            80.0 - crate::player_state::PLAYER_HEIGHT
        );

        // Case 2: Pressing down drops through platform
        PlayerController::update(&mut player, &PlayerInput::down_only(), &world, &registry);
        assert!(!player.is_on_ground());
        assert!(player.body.position.y() > 80.0 - crate::player_state::PLAYER_HEIGHT);
    }

    #[test]
    fn test_wall_collision_reaction() {
        let (world, registry) = setup_test_world();

        // Place solid wall at column x = 8
        for y in 0..10 {
            let mut tile = Tile::EMPTY;
            tile.set_type(TileId(1));
            tile.set_active(true);
            world.set_tile(terraria_core::prelude::TilePos::new(8, y), tile);
        }

        // Player starts at x = 100.0 (near tile x=8 which starts at 128.0)
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 40.0));
        let input = PlayerInput::right();

        for _ in 0..20 {
            PlayerController::update(&mut player, &input, &world, &registry);
        }

        // Player should be stopped against the wall: position.x = 128.0 - 20.0 = 108.0
        assert!(player.is_against_wall_right());
        assert_eq!(player.body.velocity.x, 0.0);
        assert_eq!(
            player.body.position.x(),
            128.0 - crate::player_state::PLAYER_WIDTH
        );
    }

    #[test]
    fn test_ceiling_collision_resets_jump() {
        let (world, registry) = setup_test_world();

        // Place ceiling tile directly above player at (5, 2) => y in [32, 48]
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1));
        tile.set_active(true);
        world.set_tile(terraria_core::prelude::TilePos::new(5, 2), tile);

        // Player just below ceiling at y = 50.0
        let mut player = PlayerState::new("Hero", WorldPos::new(80.0, 50.0));
        player.body.on_ground = true;

        // Player jumps directly into ceiling
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);

        assert!(player.is_against_ceiling());
        assert_eq!(player.body.velocity.y, 0.0);
        assert_eq!(player.jump_hold_timer, 0);
    }

    #[test]
    fn test_camera_follow() {
        let player = PlayerState::new("Hero", WorldPos::new(100.0, 200.0));
        let center = player.center();

        let mut camera = CameraFollow::new(WorldPos::ZERO);
        assert_eq!(camera.position, WorldPos::ZERO);

        // Smooth update moves camera 10% towards player center
        camera.update_player(&player);
        assert!((camera.position.x() - center.x * 0.1).abs() < 1e-4);
        assert!((camera.position.y() - center.y * 0.1).abs() < 1e-4);

        // Snap to instantly centers on player
        camera.snap_to(WorldPos(center));
        assert_eq!(camera.position, WorldPos(center));

        // Clamping bounds
        camera.clamp_to_world(Vec2::new(0.0, 0.0), Vec2::new(50.0, 50.0));
        assert_eq!(camera.position, WorldPos::new(50.0, 50.0));
    }

    #[test]
    fn test_fall_damage_formula_and_grapple_cancel() {
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        assert_eq!(player.hp, 100);

        // Falling 20 tiles (320 px) -> Safe fall (threshold is 25 tiles)
        player.fall_start_y = 100.0;
        player.body.position = WorldPos::new(100.0, 420.0);
        let dmg = player.check_fall_damage();
        assert_eq!(dmg, 0, "Falling 20 tiles must deal 0 fall damage");
        assert_eq!(player.hp, 100);

        // Falling 30 tiles (480 px) -> Exceeds safe threshold by 5 tiles: (30 - 25) * 10 = 50 damage
        player.fall_start_y = 100.0;
        player.body.position = WorldPos::new(100.0, 580.0);
        let dmg2 = player.check_fall_damage();
        assert_eq!(dmg2, 50, "Falling 30 tiles must deal 50 damage");
        assert_eq!(player.hp, 50);

        // Grappled fall cancel: player grappled to wall cancels all fall damage
        player.fall_start_y = 100.0;
        player.body.position = WorldPos::new(100.0, 800.0); // 43.75 tiles fall
        player.is_grappled = true;
        let dmg3 = player.check_fall_damage();
        assert_eq!(
            dmg3, 0,
            "Grappling hook latch must completely negate fall damage"
        );
        assert_eq!(player.hp, 50);
    }

    #[test]
    fn dead_player_skips_movement_debuffs_and_fall_damage() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Dead", WorldPos::new(80.0, 500.0));
        player.hp = 0;
        player.fall_start_y = 0.0;
        player.body.velocity = Vec2::new(3.0, 5.0);
        player.immune_time_ticks = 10;
        player.item_animation_ticks = 8;
        player.apply_debuff(crate::buffs::Debuff::Darkness, 20);

        PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);

        assert_eq!(player.body.position, WorldPos::new(80.0, 500.0));
        assert_eq!(player.body.velocity, Vec2::ZERO);
        assert_eq!(player.immune_time_ticks, 10);
        assert_eq!(player.item_animation_ticks, 8);
        assert!(player.has_debuff(crate::buffs::Debuff::Darkness));
    }

    #[test]
    fn controller_syncs_body_inverted_gravity_even_when_grappled_with_zero_gravity() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Hero", WorldPos::new(80.0, 80.0));
        player.inverted_gravity = true;
        player.is_grappled = true;
        player.body.gravity = 0.0;

        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);

        assert!(player.body.inverted_gravity);
        assert!(player.body.is_inverted_gravity());
    }

    #[test]
    fn post_move_soft_liquid_cancels_fall_damage_while_lava_does_not() {
        let (world, registry) = setup_test_world();
        let large_world = WorldMap::new(40, 60);
        let mut solid = Tile::EMPTY;
        solid.set_type(TileId(1));
        solid.set_active(true);
        for x in 4..=7 {
            large_world.set_tile(TilePos::new(x, 35), solid);
        }

        let mut water = Tile::EMPTY;
        water.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
        for x in 5..=6 {
            large_world.set_tile(TilePos::new(x, 34), water);
        }
        let mut water_player = PlayerState::new("Water", WorldPos::new(80.0, 510.0));
        water_player.fall_start_y = 0.0;
        water_player.body.velocity.y = 10.0;
        PlayerController::update(
            &mut water_player,
            &PlayerInput::idle(),
            &large_world,
            &registry,
        );
        assert!(water_player.is_on_ground());
        assert_eq!(water_player.hp, 100);

        let mut lava = Tile::EMPTY;
        lava.set_liquid(terraria_core::prelude::LiquidType::Lava, 255);
        for x in 5..=6 {
            large_world.set_tile(TilePos::new(x, 34), lava);
        }
        let mut lava_player = PlayerState::new("Lava", WorldPos::new(80.0, 510.0));
        lava_player.fall_start_y = 0.0;
        lava_player.body.velocity.y = 10.0;
        PlayerController::update(
            &mut lava_player,
            &PlayerInput::idle(),
            &large_world,
            &registry,
        );
        assert!(lava_player.is_on_ground());
        assert!(lava_player.hp < 100);
        let _ = world;
    }

    #[test]
    fn test_boot_progression_hermes_and_lightning_sprint() {
        let (_, registry) = setup_test_world();
        let world = WorldMap::new(80, 80);
        let mut player = PlayerState::new("BootsHero", WorldPos::new(100.0, 100.0));
        player.body.on_ground = true;
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(54), 1); // Hermes Boots

        assert!(PlayerController::has_sprint_boots(&player));
        assert!(!PlayerController::has_rocket_flight(&player));
        assert_eq!(
            PlayerController::boot_sprint_speed(&player),
            HERMES_MAX_SPEED
        );
        assert_eq!(
            PlayerController::boot_sprint_ticks_threshold(&player),
            HERMES_SPRINT_TICKS
        );

        // Run 59 ticks: still at base MAX_RUN_SPEED (3.0)
        for _ in 0..59 {
            PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        }
        assert!((player.body.velocity.x - MAX_RUN_SPEED).abs() < 1e-4);

        // Tick 60+: sprint activates and accelerates to HERMES_MAX_SPEED (5.8)
        for _ in 0..20 {
            PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        }
        assert!((player.body.velocity.x - HERMES_MAX_SPEED).abs() < 1e-4);

        // Upgrade to Lightning Boots (Item 4038)
        let mut lightning_player = PlayerState::new("LightningHero", WorldPos::new(100.0, 100.0));
        lightning_player.body.on_ground = true;
        lightning_player.inventory.accessories[0] =
            terraria_items::prelude::Item::new(ItemId(4038), 1);

        assert!(PlayerController::has_sprint_boots(&lightning_player));
        assert!(PlayerController::has_rocket_flight(&lightning_player));
        assert_eq!(
            PlayerController::boot_sprint_speed(&lightning_player),
            LIGHTNING_MAX_SPEED
        );
        assert_eq!(
            PlayerController::boot_sprint_ticks_threshold(&lightning_player),
            LIGHTNING_SPRINT_TICKS
        );

        // Run 30 ticks: reaches LIGHTNING_MAX_SPEED (6.75) in half the time
        for _ in 0..30 {
            PlayerController::update(
                &mut lightning_player,
                &PlayerInput::right(),
                &world,
                &registry,
            );
        }
        assert!((lightning_player.body.velocity.x - LIGHTNING_MAX_SPEED).abs() < 1e-4);
    }

    #[test]
    fn test_boot_progression_rocket_flight_and_replenishment() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("RocketHero", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(128), 1); // Rocket Boots
        assert!(PlayerController::has_rocket_flight(&player));

        // Start airborne with jump released
        player.body.on_ground = false;
        player.jump_released = true;
        let mut loc = LocomotionState::default();
        loc.replenish(&player);
        assert_eq!(loc.rocket_flight_ticks, ROCKET_FLIGHT_MAX_TICKS);
        PlayerController::set_locomotion_state(&player, loc);

        // Press jump in air: activates rocket flight upward (-5.5 px/tick)
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!((player.body.velocity.y - (-ROCKET_FLIGHT_SPEED)).abs() < 1.0);
        let current_loc = PlayerController::get_locomotion_state(&player);
        assert_eq!(current_loc.rocket_flight_ticks, ROCKET_FLIGHT_MAX_TICKS - 1);

        // Deplete all remaining flight ticks
        for _ in 0..69 {
            PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        }
        let depleted_loc = PlayerController::get_locomotion_state(&player);
        assert_eq!(depleted_loc.rocket_flight_ticks, 0);

        // Next tick with jump held: flight no longer thrusts upward
        let vy_before = player.body.velocity.y;
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!(player.body.velocity.y > vy_before); // Gravity pulls down

        // Landing on ground replenishes rocket flight ticks
        player.body.on_ground = true;
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        let replenished_loc = PlayerController::get_locomotion_state(&player);
        assert_eq!(replenished_loc.rocket_flight_ticks, ROCKET_FLIGHT_MAX_TICKS);
    }

    #[test]
    fn test_multi_jump_sandstorm_blizzard_cloud_priority_and_replenishment() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("Jumper", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(1163), 1); // Bundle of Balloons

        assert!(PlayerController::has_balloon(&player));
        assert!(PlayerController::has_sandstorm_jump(&player));
        assert!(PlayerController::has_blizzard_jump(&player));
        assert!(PlayerController::has_cloud_jump(&player));

        // Start grounded, jump once into air
        player.body.on_ground = true;
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!(!player.body.on_ground);

        // Release jump button in air
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        assert!(player.jump_released);

        // Extra Jump 1: Sandstorm (highest priority, -7.5 with balloon)
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!((player.body.velocity.y - (-7.5 + 0.4)).abs() < 1e-3);
        let loc1 = PlayerController::get_locomotion_state(&player);
        assert!(!loc1.sandstorm_available);
        assert!(loc1.blizzard_available);
        assert!(loc1.cloud_available);

        // Release and press Jump again -> Extra Jump 2: Blizzard (-6.8 with balloon)
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!((player.body.velocity.y - (-6.8 + 0.4)).abs() < 1e-3);
        let loc2 = PlayerController::get_locomotion_state(&player);
        assert!(!loc2.blizzard_available);
        assert!(loc2.cloud_available);

        // Release and press Jump again -> Extra Jump 3: Cloud (-6.8 with balloon)
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!((player.body.velocity.y - (-6.8 + 0.4)).abs() < 1e-3);
        let loc3 = PlayerController::get_locomotion_state(&player);
        assert!(!loc3.cloud_available);

        // Ground touch replenishes all three jumps
        player.body.on_ground = true;
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        let replenished = PlayerController::get_locomotion_state(&player);
        assert!(replenished.sandstorm_available);
        assert!(replenished.blizzard_available);
        assert!(replenished.cloud_available);
    }

    #[test]
    fn test_shiny_red_balloon_jump_height() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("BalloonHero", WorldPos::new(100.0, 100.0));
        player.body.on_ground = true;
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(159), 1); // Shiny Red Balloon

        assert!(PlayerController::has_balloon(&player));
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);

        // Balloon increases jump hold duration to 20 ticks (vs 15 base)
        assert_eq!(player.jump_hold_timer, 20);
        // Initial impulse is boosted: -5.01 * 1.33 = -6.6633, after +0.4 gravity = -6.2633
        assert!(player.body.velocity.y < -6.0);
    }

    #[test]
    fn test_horseshoe_balloons_fall_damage_immunity() {
        let (world, _registry) = setup_test_world();

        // 1. Bundle of Horseshoe Balloons (Item 5355)
        let mut bundle_player = PlayerState::new("Bundle", WorldPos::new(100.0, 100.0));
        bundle_player.inventory.accessories[0] =
            terraria_items::prelude::Item::new(ItemId(5355), 1);
        assert!(PlayerController::has_horseshoe_fall_immunity(
            &bundle_player
        ));

        bundle_player.fall_start_y = 100.0;
        bundle_player.body.position = WorldPos::new(100.0, 900.0); // 50 tiles fall!
        bundle_player.body.on_ground = true;
        update_post_move_fall_state(&mut bundle_player, &world, 0, 1, true);
        assert_eq!(
            bundle_player.hp, 100,
            "Bundle of Horseshoe Balloons must negate all fall damage"
        );

        // 2. Blue Horseshoe Balloon (Item 1250)
        let mut blue_player = PlayerState::new("Blue", WorldPos::new(100.0, 100.0));
        blue_player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(1250), 1);
        assert!(PlayerController::has_horseshoe_fall_immunity(&blue_player));

        blue_player.fall_start_y = 100.0;
        blue_player.body.position = WorldPos::new(100.0, 900.0);
        blue_player.body.on_ground = true;
        update_post_move_fall_state(&mut blue_player, &world, 0, 1, true);
        assert_eq!(
            blue_player.hp, 100,
            "Blue Horseshoe Balloon must negate all fall damage"
        );
    }

    #[test]
    fn test_obsidian_shield_knockback_immunity_and_fire_block() {
        let mut player = PlayerState::new("ShieldHero", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(397), 1); // Obsidian Shield

        assert!(PlayerController::is_knockback_immune(&player));
        assert!(PlayerController::has_fire_block_immunity(&player));

        // Applying knockback should NOT modify velocity when immune
        player.body.velocity = Vec2::ZERO;
        PlayerController::apply_knockback(&mut player, Vec2::new(10.0, -5.0));
        assert_eq!(player.body.velocity, Vec2::ZERO);

        // Without shield: knockback is applied
        let mut unshielded = PlayerState::new("NormalHero", WorldPos::new(100.0, 100.0));
        assert!(!PlayerController::is_knockback_immune(&unshielded));
        PlayerController::apply_knockback(&mut unshielded, Vec2::new(10.0, -5.0));
        assert_eq!(unshielded.body.velocity, Vec2::new(10.0, -5.0));
    }

    #[test]
    fn test_frog_leg_auto_jump_and_fall_damage_reduction() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("FrogHero", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(2423), 1); // Frog Leg

        assert!(PlayerController::has_frog_leg(&player));
        assert_eq!(PlayerController::safe_fall_tiles(&player), 40.0);

        // Auto-jump: Holding jump on ground without releasing jump button immediately re-jumps
        player.body.on_ground = true;
        player.jump_released = false; // Jump was never released!
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!(
            !player.body.on_ground,
            "Frog Leg must trigger auto-jump on landing while holding jump"
        );
        // Jump speed includes +1.6 bonus (-5.01 - 1.6 = -6.61, +0.4 gravity = -6.21)
        assert!(player.body.velocity.y < -6.0);

        // Fall damage reduction: 35 tiles fall deals 0 damage (threshold is 40 tiles)
        player.fall_start_y = 100.0;
        player.body.position = WorldPos::new(100.0, 660.0); // 35 tiles fall (560 px)
        player.body.on_ground = true;
        update_post_move_fall_state(&mut player, &world, 0, 1, true);
        assert_eq!(
            player.hp, 100,
            "Falling 35 tiles with Frog Leg must deal 0 damage"
        );

        // 45 tiles fall (720 px): excess over 40 tiles is 5 tiles -> 50 damage
        player.fall_start_y = 100.0;
        player.body.position = WorldPos::new(100.0, 820.0); // 45 tiles fall
        player.body.on_ground = true;
        update_post_move_fall_state(&mut player, &world, 0, 1, true);
        assert_eq!(
            player.hp, 50,
            "Falling 45 tiles with Frog Leg must deal exactly 50 damage"
        );
    }

    #[test]
    fn test_mount_slime_high_jump_fast_fall_and_bounce() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("SlimeRider", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(2430), 1); // Slimy Saddle

        // Mount activation
        PlayerController::set_mount(&player, Some(MountType::Slime));
        assert_eq!(
            PlayerController::current_mount(&player),
            Some(MountType::Slime)
        );
        assert!(PlayerController::is_mounted(&player));

        // High jump: impulse is SLIME_MOUNT_JUMP_SPEED (-10.0, +0.4 gravity = -9.6)
        player.body.on_ground = true;
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!((player.body.velocity.y - (-9.6)).abs() < 1e-4);

        // Fast fall: Holding Down sets max fall speed to 40.0
        PlayerController::update(&mut player, &PlayerInput::down_only(), &world, &registry);
        assert_eq!(player.body.max_fall_speed, SLIME_MOUNT_FAST_FALL_SPEED);

        // Enemy bounce
        assert!(PlayerController::bounce_on_enemy(&mut player));
        assert_eq!(player.body.velocity.y, SLIME_MOUNT_JUMP_SPEED);

        // Slime Mount negates fall damage
        player.fall_start_y = 100.0;
        player.body.position = WorldPos::new(100.0, 900.0);
        player.body.on_ground = true;
        update_post_move_fall_state(&mut player, &world, 0, 1, true);
        assert_eq!(
            player.hp, 100,
            "Slime mount must completely absorb fall damage"
        );
    }

    #[test]
    fn test_mount_bee_flight_and_glide() {
        let (world, registry) = setup_test_world();
        let mut player = PlayerState::new("BeeRider", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(2502), 1); // Honeyed Goggles

        PlayerController::set_mount(&player, Some(MountType::Bee));
        assert_eq!(
            PlayerController::current_mount(&player),
            Some(MountType::Bee)
        );

        // In air: holding jump triggers bee flight (-3.5 px/tick)
        player.body.on_ground = false;
        player.jump_released = true;
        let loc = LocomotionState {
            mount: Some(MountType::Bee),
            mount_flight_ticks: BEE_MOUNT_FLIGHT_MAX_TICKS,
            ..Default::default()
        };
        PlayerController::set_locomotion_state(&player, loc);

        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!((player.body.velocity.y - (-3.5 + 0.4)).abs() < 1e-3);
        let loc_after = PlayerController::get_locomotion_state(&player);
        assert_eq!(loc_after.mount_flight_ticks, BEE_MOUNT_FLIGHT_MAX_TICKS - 1);

        // When out of stamina: holding jump glides gently downwards (clamped to 2.0 px/tick)
        let mut exhausted_loc = loc_after;
        exhausted_loc.mount_flight_ticks = 0;
        PlayerController::set_locomotion_state(&player, exhausted_loc);
        player.body.velocity.y = 8.0; // falling fast
        PlayerController::update(&mut player, &PlayerInput::jump_only(), &world, &registry);
        assert!(player.body.velocity.y <= BEE_MOUNT_GLIDE_MAX_FALL + 0.5);
    }

    #[test]
    fn test_water_walking_boots_and_terraspark_flags() {
        let mut player = PlayerState::new("TerraHero", WorldPos::new(100.0, 100.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(5000), 1); // Terraspark Boots

        assert!(PlayerController::has_sprint_boots(&player));
        assert!(PlayerController::has_rocket_flight(&player));
        assert_eq!(
            PlayerController::boot_sprint_speed(&player),
            LIGHTNING_MAX_SPEED
        );
        assert!(PlayerController::can_walk_on_liquids(&player));
        assert!(PlayerController::has_ice_mobility(&player));
        assert!(PlayerController::has_lava_immunity(&player));
        assert!(PlayerController::has_fire_block_immunity(&player));
    }

    #[test]
    fn test_melee_speed_multiplier_duration_calculations() {
        let mut player = PlayerState::new("Swordsman", WorldPos::new(100.0, 100.0));
        assert!((player.melee_speed_multiplier() - 1.0).abs() < 1e-6);

        // Base 20-tick weapon with 1.0x melee speed
        assert_eq!(PlayerController::effective_melee_use_time(&player, 20), 20);
        assert_eq!(
            PlayerController::effective_melee_animation_time(&player, 20),
            20
        );

        // Weak debuff reduces melee speed by 5.1% (multiplier 0.949)
        player.apply_debuff(crate::buffs::Debuff::Weak, 200);
        assert!((player.melee_speed_multiplier() - 0.949).abs() < 1e-6);
        // 20 / 0.949 = 21.07 -> 21 ticks
        assert_eq!(PlayerController::effective_melee_use_time(&player, 20), 21);
    }

    #[test]
    fn test_wing_flight_hover_glide_and_soaring_insignia_in_controller() {
        let (_, registry) = setup_test_world();
        let world = WorldMap::new(80, 80);

        let mut player = PlayerState::new("WingHero", WorldPos::new(400.0, 400.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(4954), 1); // Celestial Starboard
        player.body.on_ground = true;
        PlayerController::step_with_world(&mut player, &PlayerInput::idle(), &world, &registry);
        assert_eq!(
            PlayerController::get_locomotion_state(&player).wing_time,
            180
        );

        // Become airborne and hold jump: wings lift player upward
        player.body.on_ground = false;
        player.jump_hold_timer = 0;
        player.jump_released = false;
        player.body.velocity.y = 4.0;
        PlayerController::step_with_world(
            &mut player,
            &PlayerInput::jump_only(),
            &world,
            &registry,
        );
        assert!(player.body.velocity.y < 4.0);
        assert_eq!(
            PlayerController::get_locomotion_state(&player).wing_time,
            179
        );

        // Hold Down + Jump + Right: horizontal hover locks velocity.y == 0.0 and boosts horizontal speed
        for _ in 0..15 {
            PlayerController::step_with_world(
                &mut player,
                &PlayerInput::new(1.0, true, true),
                &world,
                &registry,
            );
        }
        assert_eq!(player.body.velocity.y, 0.0);
        assert!(player.body.velocity.x > MAX_RUN_SPEED);
        assert!(PlayerController::get_locomotion_state(&player).is_hovering);

        // Deplete wing_time: holding jump glides at <= 2.0 px/tick
        let mut loc = PlayerController::get_locomotion_state(&player);
        loc.wing_time = 0;
        PlayerController::set_locomotion_state(&player, loc);
        player.body.velocity.y = 9.0;
        PlayerController::step_with_world(
            &mut player,
            &PlayerInput::jump_only(),
            &world,
            &registry,
        );
        assert!(player.body.velocity.y <= crate::wings::WING_GLIDE_MAX_FALL_SPEED + 1e-4);

        // Equip Soaring Insignia (4989): unlimited flight even at wing_time == 0
        player.inventory.accessories[1] = terraria_items::prelude::Item::new(ItemId(4989), 1);
        player.body.velocity.y = 0.0;
        PlayerController::step_with_world(
            &mut player,
            &PlayerInput::jump_only(),
            &world,
            &registry,
        );
        assert!(player.body.velocity.y < 0.0);
    }

    #[test]
    fn test_double_tap_dash_shield_tabi_and_solar_flare() {
        let (_, registry) = setup_test_world();
        let world = WorldMap::new(100, 100);

        // 1. Shield of Cthulhu (3097)
        let mut player = PlayerState::new("DashHero", WorldPos::new(400.0, 400.0));
        player.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(3097), 1);
        assert_eq!(
            PlayerController::equipped_dash_kind(&player),
            DashKind::ShieldOfCthulhu
        );

        // Tap right, release, tap right again within 15 ticks -> triggers dash!
        PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        assert!(!PlayerController::is_dashing(&player));
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        assert!(PlayerController::is_dashing(&player));
        assert!((player.body.velocity.x - SHIELD_OF_CTHULHU_DASH_SPEED).abs() < 0.1);
        assert_eq!(PlayerController::dash_bonk_damage(&player), 30);

        // Bonk into enemy: deals 30 melee damage, grants i-frames, and bounces back left
        let dmg = PlayerController::on_dash_bonk(&mut player);
        assert_eq!(dmg, 30);
        assert!(!PlayerController::is_dashing(&player));
        assert!(player.body.velocity.x < 0.0);
        assert!(player.immune_time_ticks >= 12);

        // Cooldown prevents immediate re-dash
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        PlayerController::update(&mut player, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut player, &PlayerInput::right(), &world, &registry);
        assert!(!PlayerController::is_dashing(&player));

        // 2. Tabi (977) / Master Ninja Gear (984) -> 14.5 impulse
        let mut ninja = PlayerState::new("Ninja", WorldPos::new(400.0, 400.0));
        ninja.inventory.accessories[0] = terraria_items::prelude::Item::new(ItemId(984), 1);
        assert_eq!(
            PlayerController::equipped_dash_kind(&ninja),
            DashKind::TabiOrNinja
        );
        PlayerController::update(&mut ninja, &PlayerInput::left(), &world, &registry);
        PlayerController::update(&mut ninja, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut ninja, &PlayerInput::left(), &world, &registry);
        assert!(PlayerController::is_dashing(&ninja));
        assert!((ninja.body.velocity.x - (-TABI_DASH_SPEED)).abs() < 0.1);
        assert_eq!(PlayerController::dash_bonk_damage(&ninja), 0);

        // 3. Solar Flare set bonus -> DashKind::SolarFlare (150 bonk damage)
        let mut solar = PlayerState::new("Solar", WorldPos::new(400.0, 400.0));
        solar.inventory.armor = [
            terraria_items::prelude::Item::new(ItemId(2763), 1),
            terraria_items::prelude::Item::new(ItemId(2764), 1),
            terraria_items::prelude::Item::new(ItemId(2765), 1),
        ];
        assert_eq!(
            PlayerController::equipped_dash_kind(&solar),
            DashKind::SolarFlare
        );
        PlayerController::update(&mut solar, &PlayerInput::right(), &world, &registry);
        PlayerController::update(&mut solar, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut solar, &PlayerInput::right(), &world, &registry);
        assert!(PlayerController::is_dashing(&solar));
        assert_eq!(PlayerController::dash_bonk_damage(&solar), 150);
    }

    #[test]
    fn test_extra_mounts_unicorn_ufo_witch_broom_cute_fishron_and_minecart() {
        let (_, registry) = setup_test_world();
        let world = WorldMap::new(120, 80);

        // 1. Unicorn (3260): ramp-up charge speed to 12.0 + double jump
        let mut uni = PlayerState::new("Unicorn", WorldPos::new(100.0, 400.0));
        uni.inventory.slots[0] = terraria_items::prelude::Item::new(ItemId(3260), 1);
        assert_eq!(
            PlayerController::toggle_mount(&mut uni),
            Some(MountType::Unicorn)
        );
        for _ in 0..60 {
            PlayerController::update(&mut uni, &PlayerInput::right(), &world, &registry);
        }
        assert!((uni.body.velocity.x - UNICORN_MAX_SPEED).abs() < 0.1);

        // Unicorn double jump
        uni.body.on_ground = true;
        PlayerController::update(&mut uni, &PlayerInput::jump_only(), &world, &registry);
        PlayerController::update(&mut uni, &PlayerInput::idle(), &world, &registry);
        PlayerController::update(&mut uni, &PlayerInput::jump_only(), &world, &registry);
        assert!(uni.body.velocity.y < -6.5);
        assert!(!PlayerController::get_locomotion_state(&uni).unicorn_double_jump_available);

        // 2. UFO (2769): infinite omnidirectional flight, dismounts in liquid
        let mut ufo = PlayerState::new("UFO", WorldPos::new(200.0, 200.0));
        ufo.inventory.slots[0] = terraria_items::prelude::Item::new(ItemId(2769), 1);
        assert_eq!(
            PlayerController::toggle_mount(&mut ufo),
            Some(MountType::Ufo)
        );
        PlayerController::update(
            &mut ufo,
            &PlayerInput::new(1.0, true, false),
            &world,
            &registry,
        );
        assert_eq!(ufo.body.velocity.x, UFO_FLIGHT_SPEED);
        assert_eq!(ufo.body.velocity.y, -UFO_FLIGHT_SPEED);

        // Place water around UFO -> dismounts!
        let mut water = Tile::EMPTY;
        water.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
        for y in 10..=16 {
            for x in 10..=18 {
                world.set_tile(TilePos::new(x, y), water);
            }
        }
        ufo.body.position = WorldPos::new(200.0, 200.0);
        PlayerController::update(&mut ufo, &PlayerInput::idle(), &world, &registry);
        assert_eq!(PlayerController::current_mount(&ufo), None);

        // 3. Witch's Broom (4796): stays mounted and flies inside liquid
        let mut broom = PlayerState::new("Broom", WorldPos::new(200.0, 200.0));
        broom.inventory.slots[0] = terraria_items::prelude::Item::new(ItemId(4796), 1);
        assert_eq!(
            PlayerController::toggle_mount(&mut broom),
            Some(MountType::WitchBroom)
        );
        PlayerController::update(
            &mut broom,
            &PlayerInput::new(1.0, true, false),
            &world,
            &registry,
        );
        assert_eq!(
            PlayerController::current_mount(&broom),
            Some(MountType::WitchBroom)
        );
        assert_eq!(broom.body.velocity.x, WITCH_BROOM_FLIGHT_SPEED);

        // 4. Cute Fishron (4981): liquid speed & damage boost
        let mut fishron = PlayerState::new("Fishron", WorldPos::new(200.0, 200.0));
        fishron.inventory.slots[0] = terraria_items::prelude::Item::new(ItemId(4981), 1);
        assert_eq!(
            PlayerController::toggle_mount(&mut fishron),
            Some(MountType::CuteFishron)
        );
        PlayerController::update(&mut fishron, &PlayerInput::right(), &world, &registry);
        assert_eq!(fishron.body.velocity.x, CUTE_FISHRON_LIQUID_SPEED);
        assert!(
            (PlayerController::cute_fishron_damage_multiplier(&fishron, true) - 1.15).abs() < 1e-4
        );

        // 5. Minecart (2343): high speed & low friction momentum
        let mut cart = PlayerState::new("Cart", WorldPos::new(400.0, 400.0));
        cart.inventory.slots[0] = terraria_items::prelude::Item::new(ItemId(2343), 1);
        assert_eq!(
            PlayerController::toggle_mount(&mut cart),
            Some(MountType::Minecart)
        );
        for _ in 0..60 {
            PlayerController::update(&mut cart, &PlayerInput::right(), &world, &registry);
        }
        assert!((cart.body.velocity.x - MINECART_MAX_SPEED).abs() < 0.1);
        // Coasting loses only 0.02 px/tick
        let before_coast = cart.body.velocity.x;
        PlayerController::update(&mut cart, &PlayerInput::idle(), &world, &registry);
        assert!((before_coast - cart.body.velocity.x - 0.02).abs() < 1e-4);
    }

    #[test]
    fn test_apply_liquid_physics_viscosity_flipper_and_water_walk() {
        // Water: 0.5x horizontal speed, fall clamped to 3.0
        let mut water_body = PhysicsBody::new(WorldPos::ZERO, Vec2::new(20.0, 42.0));
        water_body.velocity = Vec2::new(4.0, 10.0);
        apply_liquid_physics(&mut water_body, true, false, false, false, false, false);
        assert_eq!(water_body.velocity.x, 2.0);
        assert_eq!(water_body.velocity.y, 3.0);

        // Honey: 0.25x horizontal speed, fall clamped to 1.5
        let mut honey_body = PhysicsBody::new(WorldPos::ZERO, Vec2::new(20.0, 42.0));
        honey_body.velocity = Vec2::new(4.0, 10.0);
        apply_liquid_physics(&mut honey_body, false, false, true, false, false, false);
        assert_eq!(honey_body.velocity.x, 1.0);
        assert_eq!(honey_body.velocity.y, 1.5);

        // Flipper: upward swim impulse in water
        let mut flip_body = PhysicsBody::new(WorldPos::ZERO, Vec2::new(20.0, 42.0));
        flip_body.velocity = Vec2::new(2.0, 4.0);
        apply_liquid_physics(&mut flip_body, true, false, false, false, true, false);
        assert!(flip_body.velocity.y < 0.0);

        // Water Walking Boots: walks across liquid surface at full speed without sinking
        let mut walk_body = PhysicsBody::new(WorldPos::ZERO, Vec2::new(20.0, 42.0));
        walk_body.velocity = Vec2::new(4.0, 3.0);
        apply_liquid_physics(&mut walk_body, true, false, false, false, false, true);
        assert_eq!(walk_body.velocity.x, 4.0);
        assert_eq!(walk_body.velocity.y, 0.0);
        assert!(walk_body.on_ground);
    }

    #[test]
    fn test_all_64_catalog_mounts_physics_lifecycle_and_archetypes() {
        use crate::mount_catalog::{
            lookup_catalog_mount, lookup_catalog_mount_by_buff, MOUNT_CATALOG,
            TERRARIA_MOUNT_CATALOG_LEN,
        };
        use crate::player_state::PLAYER_HEIGHT;

        assert_eq!(MOUNT_CATALOG.len(), TERRARIA_MOUNT_CATALOG_LEN);
        assert_eq!(TERRARIA_MOUNT_CATALOG_LEN, 64);

        let (world, registry) = setup_test_world();

        // 1. Exhaustively verify ALL 64 mounts (0..=63) mount, apply height_boost, tick cleanly without NaN, and dismount
        for row in MOUNT_CATALOG {
            assert_eq!(lookup_catalog_mount(row.id), Some(row));
            let mut player = PlayerState::new(row.name, WorldPos::new(400.0, 260.0));
            let mounted = player
                .mount_by_id(row.id)
                .expect("every catalog mount must mount cleanly");
            assert_eq!(mounted.id, row.id);
            assert!(player.is_mounted());
            assert!(PlayerController::is_mounted(&player));
            assert_eq!(player.active_mount_id, Some(row.id));
            assert_eq!(PlayerController::current_catalog_mount(&player), Some(row));
            let expected_h = (PLAYER_HEIGHT + f32::from(row.height_boost)).max(PLAYER_HEIGHT);
            assert!((player.body.size.y - expected_h).abs() < 1e-4);

            // Step running right, jumping, and idling for multiple ticks
            for tick in 0..12 {
                let input = match tick % 3 {
                    0 => PlayerInput::right(),
                    1 => PlayerInput::new(1.0, true, false),
                    _ => PlayerInput::idle(),
                };
                PlayerController::update(&mut player, &input, &world, &registry);
                assert!(
                    player.body.position.x().is_finite() && player.body.position.y().is_finite(),
                    "Mount {} ({}) produced non-finite position",
                    row.id,
                    row.name
                );
                assert!(
                    player.body.velocity.x.is_finite() && player.body.velocity.y.is_finite(),
                    "Mount {} ({}) produced non-finite velocity",
                    row.id,
                    row.name
                );
            }

            // Dismount via dismount_catalog and confirm height & flags reset
            player.dismount_catalog();
            assert!(!player.is_mounted());
            assert!(player.active_mount_id.is_none());
            assert!((player.body.size.y - PLAYER_HEIGHT).abs() < 1e-4);

            // Also verify mount_by_buff for every mount with a non-zero buff_id
            if row.buff_id != 0 {
                assert_eq!(lookup_catalog_mount_by_buff(row.buff_id), Some(row));
                let by_buff = player
                    .mount_by_buff(row.buff_id)
                    .expect("non-zero mount buff must mount");
                assert_eq!(by_buff.id, row.id);
                player.dismount();
                assert!(!player.is_mounted());
                assert!(player.active_mount_id.is_none());
            }
        }
        // Invalid mount ID & buff_id 0 return None safely
        let mut p = PlayerState::new("NoneCheck", WorldPos::new(200.0, 200.0));
        assert!(p.mount_by_id(999).is_none());
        assert!(p.mount_by_buff(0).is_none());

        // 2. Hover mounts: UFO (7) and Witch's Broom (23)
        let open_world = WorldMap::new(120, 80);
        let mut water_tile = Tile::EMPTY;
        water_tile.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
        for y in 18..=30 {
            for x in 5..=100 {
                open_world.set_tile(TilePos::new(x, y), water_tile);
            }
        }

        let mut ufo = PlayerState::new("CatalogUFO", WorldPos::new(600.0, 120.0));
        ufo.mount_by_id(7).unwrap();
        for _ in 0..40 {
            PlayerController::update(
                &mut ufo,
                &PlayerInput::new(1.0, false, false),
                &open_world,
                &registry,
            );
        }
        assert!((ufo.body.velocity.x - 8.0).abs() < 0.1);
        assert_eq!(ufo.body.velocity.y, 0.0, "UFO must hover without falling");
        // Entering water auto-dismounts UFO (ID 7)
        ufo.body.position = WorldPos::new(15.0 * 16.0, 22.0 * 16.0);
        PlayerController::update(&mut ufo, &PlayerInput::idle(), &open_world, &registry);
        assert_eq!(ufo.active_mount_id, None);

        let mut broom = PlayerState::new("CatalogBroom", WorldPos::new(15.0 * 16.0, 22.0 * 16.0));
        broom.mount_by_id(23).unwrap();
        for _ in 0..30 {
            PlayerController::update(
                &mut broom,
                &PlayerInput::new(1.0, true, false),
                &open_world,
                &registry,
            );
        }
        assert_eq!(
            broom.active_mount_id,
            Some(23),
            "Witch's Broom stays mounted in liquid"
        );
        assert!((broom.body.velocity.x - 9.0).abs() < 0.1);
        assert!(broom.body.velocity.y < -3.0);

        // 3. Flight mounts: Cute Fishron (12) and Bee (5)
        let mut fishron =
            PlayerState::new("CatalogFishron", WorldPos::new(15.0 * 16.0, 22.0 * 16.0));
        fishron.mount_by_id(12).unwrap();
        for _ in 0..30 {
            PlayerController::update(&mut fishron, &PlayerInput::right(), &open_world, &registry);
        }
        assert!(
            fishron.body.velocity.x >= 15.0,
            "Cute Fishron should reach 16.0 liquid swim speed, got {}",
            fishron.body.velocity.x
        );

        let mut bee = PlayerState::new("CatalogBee", WorldPos::new(600.0, 120.0));
        bee.mount_by_id(5).unwrap();
        PlayerController::update(&mut bee, &PlayerInput::jump_only(), &open_world, &registry);
        assert!(bee.body.velocity.y < -3.0);
        let loc_bee = PlayerController::get_locomotion_state(&bee);
        assert_eq!(loc_bee.mount_flight_ticks, 319);

        // 4. Minecarts: Minecart (6) reaches high speed with low coasting friction on solid track
        let dry_world = WorldMap::new(400, 80);
        let mut floor_tile = Tile::EMPTY;
        floor_tile.set_active(true);
        floor_tile.set_type(terraria_core::prelude::TileId(1));
        for x in 0..400 {
            dry_world.set_tile(TilePos::new(x, 20), floor_tile);
        }
        let mut cart = PlayerState::new("CatalogCart", WorldPos::new(100.0, 16.0 * 16.0));
        cart.mount_by_id(6).unwrap();
        for _ in 0..350 {
            PlayerController::update(&mut cart, &PlayerInput::right(), &dry_world, &registry);
        }
        assert!((cart.body.velocity.x - 13.0).abs() < 0.1);
        let v_before = cart.body.velocity.x;
        PlayerController::update(&mut cart, &PlayerInput::idle(), &dry_world, &registry);
        assert!((v_before - cart.body.velocity.x - 0.02).abs() < 1e-4);

        // 5. Fast mounts: Unicorn (10) ramps up to dash_speed 12.0 & reduces fall damage (0.2x); Basilisk (14) runs at 8.0
        let mut unicorn = PlayerState::new("CatalogUnicorn", WorldPos::new(100.0, 16.0 * 16.0));
        unicorn.mount_by_id(10).unwrap();
        for _ in 0..70 {
            PlayerController::update(&mut unicorn, &PlayerInput::right(), &dry_world, &registry);
        }
        assert!((unicorn.body.velocity.x - 12.0).abs() < 0.1);
        unicorn.fall_start_y = 0.0;
        unicorn.body.position.0.y = 560.0; // 35 tiles -> base 100 dmg * 0.2 = 20 dmg
        let uni_fall = unicorn.check_fall_damage_with_context(0, 1);
        assert_eq!(uni_fall, 20);

        let mut basilisk = PlayerState::new("CatalogBasilisk", WorldPos::new(100.0, 16.0 * 16.0));
        basilisk.mount_by_id(14).unwrap();
        for _ in 0..50 {
            PlayerController::update(&mut basilisk, &PlayerInput::right(), &dry_world, &registry);
        }
        assert!((basilisk.body.velocity.x - 8.0).abs() < 0.1);

        // 6. Swimming mounts: Turtle (4, swim 10.0) & Lava Shark / Superheated Blood (49, swim 14.0)
        let mut turtle = PlayerState::new("CatalogTurtle", WorldPos::new(15.0 * 16.0, 22.0 * 16.0));
        turtle.mount_by_id(4).unwrap();
        for _ in 0..30 {
            PlayerController::update(&mut turtle, &PlayerInput::right(), &open_world, &registry);
        }
        assert!(
            (turtle.body.velocity.x - 10.0).abs() < 0.2,
            "Turtle should swim at 10.0 in water, got {}",
            turtle.body.velocity.x
        );

        let mut shark =
            PlayerState::new("CatalogLavaShark", WorldPos::new(15.0 * 16.0, 22.0 * 16.0));
        shark.mount_by_id(49).unwrap();
        for _ in 0..30 {
            PlayerController::update(&mut shark, &PlayerInput::right(), &open_world, &registry);
        }
        assert!(
            (shark.body.velocity.x - 14.0).abs() < 0.2,
            "Lava Shark should swim at 14.0 in liquid, got {}",
            shark.body.velocity.x
        );
    }
}
