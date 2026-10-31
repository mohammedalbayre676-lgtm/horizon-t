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
