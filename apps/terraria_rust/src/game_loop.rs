//! Fixed timestep simulation loop decoupled from rendering.
//!
//! Implements the classic "Fix Your Timestep" accumulator pattern:
//! - Fixed 60 Hz simulation updates (deterministic physics, liquids, entities, lighting)
//! - Variable refresh rate rendering with alpha interpolation:
//!   `alpha = accumulator / fixed_timestep`

use std::time::Instant;
use terraria_core::prelude::FIXED_DELTA_TIME;

pub struct GameTime {
    #[allow(dead_code)]
    pub start_time: Instant,
    pub last_frame_time: Instant,
    pub accumulator: f32,
    pub tick_count: u64,
}

impl Default for GameTime {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            start_time: now,
            last_frame_time: now,
            accumulator: 0.0,
            tick_count: 0,
        }
    }
}

impl GameTime {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code)]
    #[inline]
    pub fn elapsed_seconds(&self) -> f32 {
        (Instant::now() - self.start_time).as_secs_f32()
    }

    /// Advances frame time and runs fixed simulation steps as needed.
    /// Returns the interpolation factor `alpha` in range [0.0..1.0] for render interpolation.
    pub fn step_frame<F>(&mut self, mut tick_fn: F) -> f32
    where
        F: FnMut(u64),
    {
        let current_time = Instant::now();
        let mut frame_time = (current_time - self.last_frame_time).as_secs_f32();
        self.last_frame_time = current_time;

        // Prevent spiral of death on long hitches/pauses
        if frame_time > 0.25 {
            frame_time = 0.25;
        }

        self.accumulator += frame_time;

        while self.accumulator >= FIXED_DELTA_TIME {
            tick_fn(self.tick_count);
            self.tick_count += 1;
            self.accumulator -= FIXED_DELTA_TIME;
        }

        // Return alpha for render state blending
        self.accumulator / FIXED_DELTA_TIME
    }

    /// Steps simulation with an explicit delta time (e.g. for deterministic headless simulation or fixed-frame testing).
    pub fn step_simulated_frame<F>(&mut self, dt: f32, mut tick_fn: F) -> f32
    where
        F: FnMut(u64),
    {
        self.accumulator += dt;
        while self.accumulator >= FIXED_DELTA_TIME {
            tick_fn(self.tick_count);
            self.tick_count += 1;
            self.accumulator -= FIXED_DELTA_TIME;
        }
        self.accumulator / FIXED_DELTA_TIME
    }
}
