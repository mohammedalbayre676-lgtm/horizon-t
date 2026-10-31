//! Player kinematic movement controller and input processing.

use terraria_core::prelude::Direction;
use terraria_world::prelude::{TileRegistry, WorldMap};
use terraria_physics::prelude::CollisionSolver;
use crate::player_state::PlayerState;

pub struct PlayerInput {
    pub move_axis: f32, // -1.0 to 1.0
    pub jump: bool,
    pub down: bool,
}

pub struct PlayerController;

impl PlayerController {
    pub fn update(
        player: &mut PlayerState,
        input: &PlayerInput,
        world: &WorldMap,
        registry: &TileRegistry,
    ) {
        const MAX_RUN_SPEED: f32 = 3.0;
        const RUN_ACCELERATION: f32 = 0.08;
        const RUN_SLOWDOWN: f32 = 0.2;
        const JUMP_SPEED: f32 = -5.01;

        // Horizontal movement
        if input.move_axis > 0.05 {
            player.direction = Direction::Right;
            if player.body.velocity.x < MAX_RUN_SPEED {
                player.body.velocity.x = (player.body.velocity.x + RUN_ACCELERATION).min(MAX_RUN_SPEED);
            }
        } else if input.move_axis < -0.05 {
            player.direction = Direction::Left;
            if player.body.velocity.x > -MAX_RUN_SPEED {
                player.body.velocity.x = (player.body.velocity.x - RUN_ACCELERATION).max(-MAX_RUN_SPEED);
            }
        } else {
            // Deceleration / friction
            if player.body.velocity.x > 0.0 {
                player.body.velocity.x = (player.body.velocity.x - RUN_SLOWDOWN).max(0.0);
            } else if player.body.velocity.x < 0.0 {
                player.body.velocity.x = (player.body.velocity.x + RUN_SLOWDOWN).min(0.0);
            }
        }

        // Jump
        if input.jump && player.body.on_ground {
            player.body.velocity.y = JUMP_SPEED;
            player.body.on_ground = false;
        }

        // Run physics integration
        CollisionSolver::step(&mut player.body, world, registry);

        // Update timers
        if player.immune_time_ticks > 0 {
            player.immune_time_ticks -= 1;
        }
        if player.item_animation_ticks > 0 {
            player.item_animation_ticks -= 1;
        }
    }
}
