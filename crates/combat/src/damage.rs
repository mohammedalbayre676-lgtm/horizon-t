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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_damage_and_defense_mitigation() {
        // Classic mode (defense factor = 0.5)
        // 14 damage vs 6 defense = 14 - 3 = 11
        let dmg = CombatSolver::calculate_damage(14, 6, GameDifficulty::Classic, false);
        assert_eq!(dmg, 11);

        // High defense mitigation clamps to minimum 1
        let min_dmg = CombatSolver::calculate_damage(5, 50, GameDifficulty::Classic, false);
        assert_eq!(min_dmg, 1);

        // Critical strike doubles raw damage: (8 * 2) - (6 * 0.5) = 16 - 3 = 13
        let crit_dmg = CombatSolver::calculate_damage(8, 6, GameDifficulty::Classic, true);
        assert_eq!(crit_dmg, 13);
    }
}
