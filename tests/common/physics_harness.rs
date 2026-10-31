//! Physics Simulation Test Harness & Regression Validation
//!
//! Provides a deterministic 60 Hz tick harness to evaluate entity collision response,
//! slope/stair step-ups, and fluid drag against golden reference fixtures.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Tile slope classification in Terraria 1.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlopeShape {
    None,
    HalfBlock,
    SlopeDownRight,
    SlopeDownLeft,
    SlopeUpRight,
    SlopeUpLeft,
}

/// Simplified tile collision descriptor for simulation tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestTile {
    pub solid: bool,
    pub slope: SlopeShape,
}

impl Default for TestTile {
    fn default() -> Self {
        Self {
            solid: false,
            slope: SlopeShape::None,
        }
    }
}

/// Test entity state for physics step assertions.
#[derive(Debug, Clone, PartialEq)]
pub struct TestEntity {
    pub pos_x: f32,
    pub pos_y: f32,
    pub vel_x: f32,
    pub vel_y: f32,
    pub width: f32,
    pub height: f32,
    pub step_height: f32,
    pub on_ground: bool,
}

impl TestEntity {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            pos_x: x,
            pos_y: y,
            vel_x: 0.0,
            vel_y: 0.0,
            width,
            height,
            step_height: 8.0,
            on_ground: false,
        }
    }
}

/// Deterministic 60 Hz physics test runner.
pub struct PhysicsHarness {
    pub tile_size: f32,
    pub gravity: f32,
    pub max_fall_speed: f32,
    pub ground_friction: f32,
    pub tiles: HashMap<(i32, i32), TestTile>,
    pub fixtures_dir: PathBuf,
}

impl Default for PhysicsHarness {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsHarness {
    pub fn new() -> Self {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| ".".to_string());
        let fixtures_dir = Path::new(&manifest_dir)
            .join("tests")
            .join("fixtures")
            .join("physics");

        Self {
            tile_size: 16.0,
            gravity: 0.4,
            max_fall_speed: 10.0,
            ground_friction: 0.08,
            tiles: HashMap::new(),
            fixtures_dir,
        }
    }

    /// Adds a tile at grid coordinate (tx, ty).
    pub fn set_tile(&mut self, tx: i32, ty: i32, solid: bool, slope: SlopeShape) {
        self.tiles.insert((tx, ty), TestTile { solid, slope });
    }

    /// Loads a physics scenario fixture JSON file.
    pub fn load_fixture_scenario(&self, fixture_name: &str) -> Result<String, std::io::Error> {
        let path = self.fixtures_dir.join(fixture_name);
        fs::read_to_string(path)
    }

    /// Advances the simulation by 1 tick (1/60s).
    pub fn step_entity(&self, entity: &mut TestEntity) {
        // 1. Apply gravity
        entity.vel_y = (entity.vel_y + self.gravity).min(self.max_fall_speed);

        // 2. Horizontal movement integration & collision
        entity.pos_x += entity.vel_x;

        // Apply ground friction if entity was on ground
        if entity.on_ground {
            if entity.vel_x > 0.0 {
                entity.vel_x = (entity.vel_x - self.ground_friction).max(0.0);
            } else if entity.vel_x < 0.0 {
                entity.vel_x = (entity.vel_x + self.ground_friction).min(0.0);
            }
        }

        // 3. Vertical movement integration & collision
        entity.pos_y += entity.vel_y;

        // Simple tile floor collision resolution for test verification
        let bottom_tile_y = ((entity.pos_y + entity.height) / self.tile_size).floor() as i32;
        let left_tile_x = (entity.pos_x / self.tile_size).floor() as i32;
        let right_tile_x = ((entity.pos_x + entity.width - 0.1) / self.tile_size).floor() as i32;

        let mut landed = false;
        for tx in left_tile_x..=right_tile_x {
            if let Some(tile) = self.tiles.get(&(tx, bottom_tile_y)) {
                if tile.solid {
                    let tile_top = bottom_tile_y as f32 * self.tile_size;
                    let target_y = match tile.slope {
                        SlopeShape::HalfBlock => tile_top + 8.0,
                        _ => tile_top,
                    };

                    if entity.pos_y + entity.height >= target_y {
                        entity.pos_y = target_y - entity.height;
                        entity.vel_y = 0.0;
                        landed = true;
                        break;
                    }
                }
            }
        }
        entity.on_ground = landed;
    }

    /// Advances the simulation by multiple ticks.
    pub fn step_ticks(&self, entity: &mut TestEntity, ticks: usize) {
        for _ in 0..ticks {
            self.step_entity(entity);
        }
    }
}

/// Approximate floating-point equality assertion for physics positions.
#[macro_export]
macro_rules! assert_approx_eq {
    ($actual:expr, $expected:expr, $epsilon:expr) => {
        let diff = ($actual - $expected).abs();
        assert!(
            diff <= $epsilon,
            "Values differ by {}: actual={}, expected={}, epsilon={}",
            diff,
            $actual,
            $expected,
            $epsilon
        );
    };
}
