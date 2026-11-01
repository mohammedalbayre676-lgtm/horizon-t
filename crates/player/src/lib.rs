//! Terraria player mechanics: state, movement physics controller, and stats.

pub mod controller;
pub mod player_state;

pub mod prelude {
    pub use crate::controller::{
        CameraFollow, PlayerController, PlayerInput, DEFAULT_MAX_FALL_SPEED, FAST_FALL_MAX_SPEED,
        JUMP_HOLD_TICKS, JUMP_SPEED, MAX_RUN_SPEED, RUN_ACCELERATION, RUN_SLOWDOWN,
    };
    pub use crate::player_state::{PlayerState, PLAYER_HEIGHT, PLAYER_WIDTH};
}
