//! Engine-wide constants for Terraria-Rust / Horizon-T.

/// Tile size in world pixels. 1 Tile = 16.0 x 16.0 pixels.
pub const TILE_SIZE: f32 = 16.0;

/// Tile size as integer.
pub const TILE_SIZE_I32: i32 = 16;

/// Chunk dimension in tiles (32x32 tiles per chunk).
/// 32 tiles * 16 pixels = 512 pixels width/height.
pub const CHUNK_SIZE: usize = 32;

/// Chunk dimension as signed integer.
pub const CHUNK_SIZE_I32: i32 = CHUNK_SIZE as i32;

/// Chunk tile count (32 * 32 = 1024 tiles).
pub const CHUNK_AREA: usize = CHUNK_SIZE * CHUNK_SIZE;

/// Standard Terraria physics / simulation tick rate (60 Hz).
pub const TICK_RATE: u32 = 60;

/// Fixed simulation delta time per tick in seconds (1/60s ≈ 0.016667s).
pub const FIXED_DELTA_TIME: f32 = 1.0 / TICK_RATE as f32;

/// Max liquids per tile (255 represents 100% full liquid tile).
pub const MAX_LIQUID_LEVEL: u8 = 255;

/// Terraria standard world dimensions in tiles.
pub mod world_sizes {
    pub const SMALL_WIDTH: usize = 4200;
    pub const SMALL_HEIGHT: usize = 1200;

    pub const MEDIUM_WIDTH: usize = 6400;
    pub const MEDIUM_HEIGHT: usize = 1800;

    pub const LARGE_WIDTH: usize = 8400;
    pub const LARGE_HEIGHT: usize = 2400;
}
