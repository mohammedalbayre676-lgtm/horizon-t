//! Terraria player mechanics: state, movement physics controller, and stats.

pub mod controller;
pub mod player_state;

pub mod prelude {
    pub use crate::controller::{PlayerController, PlayerInput};
    pub use crate::player_state::{PlayerState, PLAYER_HEIGHT, PLAYER_WIDTH};
}
