//! Knockback impulse computation and direction calculation.

use crate::damage::GameDifficulty;
use glam::Vec2;
use terraria_core::prelude::Direction;

pub fn calculate_knockback(
    base_knockback: f32,
    knockback_resistance: f32,
    direction: Direction,
) -> Vec2 {
    let effective_kb = (base_knockback * (1.0 - knockback_resistance)).max(0.0);
    Vec2::new(direction.as_f32() * effective_kb, -effective_kb * 0.5)
}

/// Computes effective knockback magnitude scaled by target resistance and
/// Terraria world difficulty (`1.0` Classic, `0.9` Expert, `0.8` Master).
#[inline]
pub fn calculate_knockback_scaled(base_kb: f32, kb_resist: f32, difficulty: GameDifficulty) -> f32 {
    let resist_factor = (1.0 - kb_resist).max(0.0);
    (base_kb * resist_factor * difficulty.knockback_scale()).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_knockback_calculation() {
        // Base knockback 4.0, resist 0.2 (20%), facing right
        let kb_right = calculate_knockback(4.0, 0.2, Direction::Right);
        assert!((kb_right.x - 3.2).abs() < 1e-4);
        assert!((kb_right.y - (-1.6)).abs() < 1e-4);

        // 100% resistance yields zero knockback
        let kb_immune = calculate_knockback(5.0, 1.0, Direction::Left);
        assert_eq!(kb_immune, Vec2::ZERO);
    }

    #[test]
    fn test_knockback_scaled_by_difficulty() {
        let classic = calculate_knockback_scaled(10.0, 0.2, GameDifficulty::Classic);
        let expert = calculate_knockback_scaled(10.0, 0.2, GameDifficulty::Expert);
        let master = calculate_knockback_scaled(10.0, 0.2, GameDifficulty::Master);

        assert!((classic - 8.0).abs() < 1e-4);
        assert!((expert - 7.2).abs() < 1e-4);
        assert!((master - 6.4).abs() < 1e-4);

        // Full resistance or over-resistance clamps cleanly to 0.0
        assert_eq!(
            calculate_knockback_scaled(10.0, 1.0, GameDifficulty::Master),
            0.0
        );
        assert_eq!(
            calculate_knockback_scaled(10.0, 1.5, GameDifficulty::Expert),
            0.0
        );
        assert_eq!(
            calculate_knockback_scaled(-5.0, 0.0, GameDifficulty::Classic),
            0.0
        );
    }
}
