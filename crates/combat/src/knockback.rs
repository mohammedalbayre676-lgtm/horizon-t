//! Knockback impulse computation and direction calculation.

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
}
