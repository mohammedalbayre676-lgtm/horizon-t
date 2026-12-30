//! Terraria liquid simulation: water, lava, honey, shimmer cellular flow and reactions.

pub mod reactions;
pub mod simulator;

pub mod prelude {
    pub use crate::reactions::resolve_liquid_reaction;
    pub use crate::simulator::{apply_liquid_tile_melt, LiquidSimulator, PlayerLiquidState};
}
