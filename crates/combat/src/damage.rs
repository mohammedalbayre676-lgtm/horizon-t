//! Terraria combat damage formulas, defense scaling, and critical strikes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameDifficulty {
    Classic,
    Expert,
    Master,
}

impl GameDifficulty {
    #[inline]
    pub fn defense_factor(self) -> f32 {
        match self {
            Self::Classic => 0.50,
            Self::Expert => 0.75,
            Self::Master => 1.00,
        }
    }
}

pub struct CombatSolver;

impl CombatSolver {
    /// Computes damage after defense mitigation for the given game mode.
    #[inline]
    pub fn calculate_damage(
        raw_damage: i32,
        defense: i32,
        difficulty: GameDifficulty,
        is_crit: bool,
    ) -> i32 {
        let base = if is_crit { raw_damage * 2 } else { raw_damage };
        let reduction = (defense as f32 * difficulty.defense_factor()).round() as i32;
        let final_dmg = base - reduction;
        final_dmg.max(1)
    }
}
