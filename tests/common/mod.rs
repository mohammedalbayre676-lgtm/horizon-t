//! Shared integration test harness modules for Project Terraria-Rust / Horizon-T.

pub mod physics_harness;
pub mod world_harness;

pub use physics_harness::{PhysicsHarness, SlopeShape, TestEntity, TestTile};
pub use world_harness::WorldFixtureLoader;
