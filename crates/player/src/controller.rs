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
use terraria_core::prelude::{Direction, WorldPos};
use terraria_physics::prelude::CollisionSolver;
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
        // 1. Horizontal movement & facing direction
        if input.move_axis > 0.05 {
            player.direction = Direction::Right;
            if player.body.velocity.x < 0.0 {
                // Reversing direction: ground friction brakes player quickly
                player.body.velocity.x = (player.body.velocity.x + RUN_SLOWDOWN).min(0.0);
            } else if player.body.velocity.x < MAX_RUN_SPEED {
                player.body.velocity.x =
                    (player.body.velocity.x + RUN_ACCELERATION).min(MAX_RUN_SPEED);
            }
        } else if input.move_axis < -0.05 {
            player.direction = Direction::Left;
            if player.body.velocity.x > 0.0 {
                // Reversing direction: ground friction brakes player quickly
                player.body.velocity.x = (player.body.velocity.x - RUN_SLOWDOWN).max(0.0);
            } else if player.body.velocity.x > -MAX_RUN_SPEED {
                player.body.velocity.x =
                    (player.body.velocity.x - RUN_ACCELERATION).max(-MAX_RUN_SPEED);
            }
        } else {
            // Deceleration / friction when no directional input is held
            if player.body.velocity.x > 0.0 {
                player.body.velocity.x = (player.body.velocity.x - RUN_SLOWDOWN).max(0.0);
            } else if player.body.velocity.x < 0.0 {
                player.body.velocity.x = (player.body.velocity.x + RUN_SLOWDOWN).min(0.0);
            }
        }

        // 2. Fast fall / drop-through platforms
        if input.down {
            player.body.max_fall_speed = FAST_FALL_MAX_SPEED;
            player.body.ignore_platforms = true;
        } else {
            player.body.max_fall_speed = DEFAULT_MAX_FALL_SPEED;
            player.body.ignore_platforms = false;
        }

        // 3. Jump impulse & variable jump height timer
        if input.jump {
            if player.body.on_ground && player.jump_released {
                // Initial jump trigger from ground
                player.body.velocity.y = JUMP_SPEED;
                player.body.on_ground = false;
                player.jump_hold_timer = JUMP_HOLD_TICKS;
                player.jump_released = false;
            } else if player.jump_hold_timer > 0 {
                // Sustained upward thrust while holding jump
                player.body.velocity.y = JUMP_SPEED;
                player.jump_hold_timer -= 1;
            }
        } else {
            // Jump button released early: cancel remaining hold timer
            player.jump_hold_timer = 0;
            player.jump_released = true;
        }

        let was_airborne = !player.body.on_ground;

        // 4. Run physics integration and collision resolution
        CollisionSolver::step(&mut player.body, world, registry);

        // 5. Collision reactions: ceiling / ground cancel jump hold timer
        if player.body.against_ceiling || player.body.on_ground {
            player.jump_hold_timer = 0;
        }

        // 5b. Landing fall damage check
        if was_airborne && player.body.on_ground {
            player.check_fall_damage();
        } else if player.body.velocity.y <= 0.0 || player.body.on_ground || player.is_grappled {
            player.fall_start_y = player.body.position.y();
        }

        // 6. Update entity timers
        if player.immune_time_ticks > 0 {
            player.immune_time_ticks -= 1;
        }
        if player.item_animation_ticks > 0 {
            player.item_animation_ticks -= 1;
        }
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
        let (world, registry) = setup_test_world();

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
        assert_eq!(dmg3, 0, "Grappling hook latch must completely negate fall damage");
        assert_eq!(player.hp, 50);
    }
}
