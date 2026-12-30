//! Terraria combat formulas: damage, armor defense calculation, crits, and knockback.

pub mod damage;
pub mod knockback;

pub use crate::damage::{CombatSolver, GameDifficulty};
pub use crate::knockback::{calculate_knockback, calculate_knockback_scaled};

pub mod prelude {
    pub use crate::damage::{CombatSolver, GameDifficulty};
    pub use crate::knockback::{calculate_knockback, calculate_knockback_scaled};
}
