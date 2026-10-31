//! Simulation state interpolation for jitter-free rendering at arbitrary refresh rates.

use terraria_core::prelude::WorldPos;

/// Container holding previous and current positions for render interpolation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderInterpolated<T> {
    pub previous: T,
    pub current: T,
}

impl<T: Copy> RenderInterpolated<T> {
    pub fn new(initial: T) -> Self {
        Self {
            previous: initial,
            current: initial,
        }
    }

    /// Advance tick: current becomes previous, and new_state becomes current.
    pub fn push_tick(&mut self, new_state: T) {
        self.previous = self.current;
        self.current = new_state;
    }
}

impl RenderInterpolated<WorldPos> {
    #[inline]
    pub fn evaluate(&self, alpha: f32) -> WorldPos {
        WorldPos::lerp(self.previous, self.current, alpha.clamp(0.0, 1.0))
    }
}
