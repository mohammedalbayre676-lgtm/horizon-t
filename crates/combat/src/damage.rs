//! Terraria combat damage formulas, defense scaling, and critical strikes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameDifficulty {
    Classic,
    Expert,
    Master,
}

impl GameDifficulty {
    pub fn from_world_mode(mode: u8) -> Self {
        match mode {
            1 => Self::Expert,
            2 => Self::Master,
            _ => Self::Classic,
        }
    }

    #[inline]
    pub fn defense_factor(self) -> f32 {
        match self {
            Self::Classic => 0.50,
            Self::Expert => 0.75,
            Self::Master => 1.00,
        }
    }

    /// Authentic Terraria NPC knockback multiplier by world difficulty.
    #[inline]
    pub fn knockback_scale(self) -> f32 {
        match self {
            Self::Classic => 1.00,
            Self::Expert => 0.90,
            Self::Master => 0.80,
        }
    }
}

/// Deterministic uniform `[0.0, 1.0)` roll derived from `(roll_a, roll_b)` for luck rerolls.
#[inline]
fn luck_trigger_roll(roll_a: u64, roll_b: u64) -> f32 {
    let mut z = roll_a.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ roll_b.wrapping_add(0xBF58_476D_1CE4_E5B9).rotate_left(27);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f32) / ((1u32 << 24) as f32)
}

pub struct CombatSolver;

impl CombatSolver {
    /// Computes damage after defense mitigation for the given game mode.
    ///
    /// Authentic Terraria 1.4.5.0 formula: defense mitigates raw damage first
    /// (clamped to minimum 1), and critical hits double the post-mitigation result.
    #[inline]
    pub fn calculate_damage(
        raw_damage: i32,
        defense: i32,
        difficulty: GameDifficulty,
        is_crit: bool,
    ) -> i32 {
        let reduction = (defense.max(0) as f32 * difficulty.defense_factor()).round() as i32;
        let mitigated = (raw_damage - reduction).max(1);
        if is_crit {
            mitigated * 2
        } else {
            mitigated
        }
    }

    /// Authentic Terraria 1.4.5.0 `Main.CalculateDamageNPCsTake`:
    /// effective defense = `(defense - armor_penetration).max(0)`, ALWAYS uses a
    /// `0.5` defense factor regardless of world difficulty, clamps to minimum `1`,
    /// then doubles if `is_crit`.
    #[inline]
    pub fn calculate_npc_damage(
        raw_damage: i32,
        defense: i32,
        armor_penetration: i32,
        is_crit: bool,
    ) -> i32 {
        let effective_defense = defense.saturating_sub(armor_penetration).max(0);
        Self::calculate_damage(
            raw_damage,
            effective_defense,
            GameDifficulty::Classic,
            is_crit,
        )
    }

    /// Authentic Terraria 1.4.5.0 `Main.CalculateDamagePlayersTake`:
    /// defense factor scales by world difficulty (`0.5` Classic, `0.75` Expert, `1.0` Master),
    /// clamps to minimum `1`, then doubles if `is_crit`.
    #[inline]
    pub fn calculate_player_damage(
        raw_damage: i32,
        defense: i32,
        difficulty: GameDifficulty,
        is_crit: bool,
    ) -> i32 {
        Self::calculate_damage(raw_damage, defense, difficulty, is_crit)
    }

    /// Authentic Terraria `Main.DamageVar`: applies `±15%` (`-15..=15` percent) rounded
    /// variance with luck reroll bias.
    ///
    /// Positive luck rerolls and keeps the higher of `(roll_a, roll_b)` with probability
    /// `luck.clamp(0.0, 1.0)`. Negative luck rerolls and keeps the lower with probability
    /// `(-luck).clamp(0.0, 1.0)`.
    #[inline]
    pub fn damage_variance(base_damage: i32, luck: f32, roll_a: u64, roll_b: u64) -> i32 {
        if base_damage <= 0 {
            return 0;
        }
        let pct_a = (roll_a % 31) as i32 - 15;
        let pct_b = (roll_b % 31) as i32 - 15;
        let pct = if luck > 0.0 {
            let prob = luck.clamp(0.0, 1.0);
            if prob >= 1.0 || luck_trigger_roll(roll_a, roll_b) < prob {
                pct_a.max(pct_b)
            } else {
                pct_a
            }
        } else if luck < 0.0 {
            let prob = (-luck).clamp(0.0, 1.0);
            if prob >= 1.0 || luck_trigger_roll(roll_a, roll_b) < prob {
                pct_a.min(pct_b)
            } else {
                pct_a
            }
        } else {
            pct_a
        };

        let factor = 1.0 + (pct as f32) * 0.01;
        ((base_damage as f32 * factor).round() as i32).max(1)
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

        // Authentic Terraria: critical strike doubles AFTER defense mitigation:
        // ((8 - (6 * 0.5)).max(1)) * 2 = (8 - 3) * 2 = 10
        let crit_dmg = CombatSolver::calculate_damage(8, 6, GameDifficulty::Classic, true);
        assert_eq!(crit_dmg, 10);

        // High defense crit clamps to 1 before doubling -> 2
        let min_crit = CombatSolver::calculate_damage(5, 50, GameDifficulty::Classic, true);
        assert_eq!(min_crit, 2);
    }

    #[test]
    fn test_npc_damage_uses_armor_penetration_and_constant_half_defense() {
        // 30 damage vs 20 defense, 0 armor pen -> 30 - 10 = 20
        assert_eq!(CombatSolver::calculate_npc_damage(30, 20, 0, false), 20);
        // 30 damage vs 20 defense, 10 armor pen -> effective def 10 -> 30 - 5 = 25
        assert_eq!(CombatSolver::calculate_npc_damage(30, 20, 10, false), 25);
        // Armor penetration exceeding defense clamps effective defense to 0
        assert_eq!(CombatSolver::calculate_npc_damage(30, 10, 25, false), 30);
        // Crit doubles AFTER defense mitigation: (30 - 5) * 2 = 50
        assert_eq!(CombatSolver::calculate_npc_damage(30, 20, 10, true), 50);
        // Minimum 1 before crit -> 2 on crit
        assert_eq!(CombatSolver::calculate_npc_damage(5, 100, 0, false), 1);
        assert_eq!(CombatSolver::calculate_npc_damage(5, 100, 0, true), 2);
    }

    #[test]
    fn test_player_damage_scales_defense_by_difficulty() {
        // 100 raw damage vs 40 defense:
        // Classic (0.5): 100 - 20 = 80
        assert_eq!(
            CombatSolver::calculate_player_damage(100, 40, GameDifficulty::Classic, false),
            80
        );
        // Expert (0.75): 100 - 30 = 70
        assert_eq!(
            CombatSolver::calculate_player_damage(100, 40, GameDifficulty::Expert, false),
            70
        );
        // Master (1.0): 100 - 40 = 60
        assert_eq!(
            CombatSolver::calculate_player_damage(100, 40, GameDifficulty::Master, false),
            60
        );
        // Crit doubles after mitigation in Master mode: (100 - 40) * 2 = 120
        assert_eq!(
            CombatSolver::calculate_player_damage(100, 40, GameDifficulty::Master, true),
            120
        );
        // High defense clamps to 1 (or 2 on crit)
        assert_eq!(
            CombatSolver::calculate_player_damage(20, 100, GameDifficulty::Master, false),
            1
        );
        assert_eq!(
            CombatSolver::calculate_player_damage(20, 100, GameDifficulty::Master, true),
            2
        );
    }

    #[test]
    fn test_damage_variance_bounds_and_luck_bias() {
        // roll_a = 0 -> -15%, roll_a = 15 -> 0%, roll_a = 30 -> +15%
        assert_eq!(CombatSolver::damage_variance(100, 0.0, 0, 30), 85);
        assert_eq!(CombatSolver::damage_variance(100, 0.0, 15, 0), 100);
        assert_eq!(CombatSolver::damage_variance(100, 0.0, 30, 0), 115);

        // Full positive luck (+1.0) always takes max of both rolls
        assert_eq!(CombatSolver::damage_variance(100, 1.0, 0, 30), 115);
        assert_eq!(CombatSolver::damage_variance(100, 1.0, 20, 5), 105);

        // Full negative luck (-1.0) always takes min of both rolls
        assert_eq!(CombatSolver::damage_variance(100, -1.0, 30, 0), 85);
        assert_eq!(CombatSolver::damage_variance(100, -1.0, 20, 5), 90);

        // Statistical bias check for partial luck (+0.5 vs 0.0 vs -0.5)
        let mut sum_pos = 0i64;
        let mut sum_zero = 0i64;
        let mut sum_neg = 0i64;
        for i in 0..31u64 {
            for j in 0..31u64 {
                let d_pos = CombatSolver::damage_variance(1000, 0.5, i, j);
                let d_zero = CombatSolver::damage_variance(1000, 0.0, i, j);
                let d_neg = CombatSolver::damage_variance(1000, -0.5, i, j);
                assert!((850..=1150).contains(&d_pos));
                assert!((850..=1150).contains(&d_zero));
                assert!((850..=1150).contains(&d_neg));
                sum_pos += i64::from(d_pos);
                sum_zero += i64::from(d_zero);
                sum_neg += i64::from(d_neg);
            }
        }
        assert!(sum_pos > sum_zero);
        assert!(sum_zero > sum_neg);

        // Non-positive base damage returns 0
        assert_eq!(CombatSolver::damage_variance(0, 0.0, 15, 15), 0);
        // 1 base damage stays at least 1 even on -15% roll
        assert_eq!(CombatSolver::damage_variance(1, 0.0, 0, 0), 1);
    }
}
