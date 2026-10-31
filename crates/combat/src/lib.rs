//! Terraria combat formulas: damage, armor defense calculation, crits, and knockback.

pub mod damage;
pub mod knockback;

pub mod prelude {
    pub use crate::damage::{CombatSolver, GameDifficulty};
    pub use crate::knockback::calculate_knockback;
}
