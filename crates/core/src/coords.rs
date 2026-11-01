//! Coordinate systems and transformation functions.
//!
//! Terraria-Rust uses 4 distinct coordinate systems:
//! 1. **World Coordinates (`WorldPos`)**: Sub-pixel floating-point units `(f32, f32)` in pixels.
//!    (0.0, 0.0) is the top-left corner of the world. 1 tile = 16.0 x 16.0 world pixels.
//! 2. **Tile Coordinates (`TilePos`)**: Integer grid coordinates `(i32, i32)`.
//!    Each tile occupies [tile_x * 16.0, (tile_x + 1) * 16.0) horizontally.
//! 3. **Chunk Coordinates (`ChunkPos`)**: Integer coordinates `(i32, i32)` grouping tiles into
//!    32x32 blocks (512x512 pixels).
//! 4. **Screen Coordinates (`ScreenPos`)**: Viewport pixels relative to window top-left.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use crate::constants::{CHUNK_SIZE_I32, TILE_SIZE};

/// Continuous world position in pixels (sub-pixel precision).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct WorldPos(pub Vec2);

impl WorldPos {
    pub const ZERO: Self = Self(Vec2::ZERO);

    #[inline]
    pub fn new(x: f32, y: f32) -> Self {
        Self(Vec2::new(x, y))
    }

    #[inline]
    pub fn x(&self) -> f32 {
        self.0.x
    }

    #[inline]
    pub fn y(&self) -> f32 {
        self.0.y
    }

    /// Converts world coordinates to the containing integer tile coordinates.
    #[inline]
    pub fn to_tile_pos(&self) -> TilePos {
        TilePos {
            x: (self.0.x / TILE_SIZE).floor() as i32,
            y: (self.0.y / TILE_SIZE).floor() as i32,
        }
    }

    /// Converts world coordinates to containing chunk coordinates.
    #[inline]
    pub fn to_chunk_pos(&self) -> ChunkPos {
        self.to_tile_pos().to_chunk_pos()
    }

    /// Linear interpolation between two world positions for render smoothing.
    #[inline]
    pub fn lerp(a: Self, b: Self, alpha: f32) -> Self {
        Self(a.0.lerp(b.0, alpha))
    }
}

impl From<Vec2> for WorldPos {
    #[inline]
    fn from(v: Vec2) -> Self {
        Self(v)
    }
}

impl From<WorldPos> for Vec2 {
    #[inline]
    fn from(pos: WorldPos) -> Self {
        pos.0
    }
}

/// Discrete integer coordinates on the tile grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub const ZERO: Self = Self { x: 0, y: 0 };

    #[inline]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Top-left corner of this tile in world coordinates (pixels).
    #[inline]
    pub fn to_world_top_left(&self) -> WorldPos {
        WorldPos::new(self.x as f32 * TILE_SIZE, self.y as f32 * TILE_SIZE)
    }

    /// Center of this tile in world coordinates (pixels).
    #[inline]
    pub fn to_world_center(&self) -> WorldPos {
        WorldPos::new(
            self.x as f32 * TILE_SIZE + (TILE_SIZE * 0.5),
            self.y as f32 * TILE_SIZE + (TILE_SIZE * 0.5),
        )
    }

    /// Containing chunk coordinate (Euclidean division handles negative coordinates correctly).
    #[inline]
    pub fn to_chunk_pos(&self) -> ChunkPos {
        ChunkPos {
            x: self.x.div_euclid(CHUNK_SIZE_I32),
            y: self.y.div_euclid(CHUNK_SIZE_I32),
        }
    }

    /// Local tile index within its chunk [0..32, 0..32].
    #[inline]
    pub fn local_in_chunk(&self) -> (usize, usize) {
        (
            self.x.rem_euclid(CHUNK_SIZE_I32) as usize,
            self.y.rem_euclid(CHUNK_SIZE_I32) as usize,
        )
    }

    /// Flattened 1D index within a chunk array [0..1024].
    #[inline]
    pub fn local_chunk_index(&self) -> usize {
        let (lx, ly) = self.local_in_chunk();
        ly * (CHUNK_SIZE_I32 as usize) + lx
    }

    /// Manhattan distance between two tile positions.
    #[inline]
    pub fn manhattan_distance(&self, other: TilePos) -> u32 {
        ((self.x - other.x).abs() + (self.y - other.y).abs()) as u32
    }

    /// Euclidean distance squared between two tile positions.
    #[inline]
    pub fn distance_squared(&self, other: TilePos) -> i32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }
}

/// Discrete chunk coordinates (each chunk spans 32x32 tiles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
}

impl ChunkPos {
    pub const ZERO: Self = Self { x: 0, y: 0 };

    #[inline]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Minimum tile coordinate in this chunk (top-left tile).
    #[inline]
    pub fn min_tile_pos(&self) -> TilePos {
        TilePos::new(self.x * CHUNK_SIZE_I32, self.y * CHUNK_SIZE_I32)
    }

    /// Maximum tile coordinate in this chunk (inclusive bottom-right tile).
    #[inline]
    pub fn max_tile_pos(&self) -> TilePos {
        TilePos::new(
            (self.x + 1) * CHUNK_SIZE_I32 - 1,
            (self.y + 1) * CHUNK_SIZE_I32 - 1,
        )
    }

    /// World bounding box of this chunk in pixels.
    #[inline]
    pub fn world_bounds(&self) -> (Vec2, Vec2) {
        let min_p = self.min_tile_pos().to_world_top_left().0;
        let max_p = min_p + Vec2::splat(CHUNK_SIZE_I32 as f32 * TILE_SIZE);
        (min_p, max_p)
    }
}

/// Screen / Viewport position in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ScreenPos(pub Vec2);

impl ScreenPos {
    #[inline]
    pub fn new(x: f32, y: f32) -> Self {
        Self(Vec2::new(x, y))
    }

    /// Transforms screen position to world position given camera offset and zoom factor.
    #[inline]
    pub fn to_world(&self, camera_pos: WorldPos, zoom: f32, viewport_size: Vec2) -> WorldPos {
        let screen_center = viewport_size * 0.5;
        let offset_from_center = (self.0 - screen_center) / zoom;
        WorldPos(camera_pos.0 + offset_from_center)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_to_tile_conversion() {
        let world = WorldPos::new(32.0, 48.0);
        let tile = world.to_tile_pos();
        assert_eq!(tile.x, 2);
        assert_eq!(tile.y, 3);
    }

    #[test]
    fn test_negative_world_to_tile_conversion() {
        let world = WorldPos::new(-1.0, -16.0);
        let tile = world.to_tile_pos();
        assert_eq!(tile.x, -1);
        assert_eq!(tile.y, -1);
    }

    #[test]
    fn test_tile_to_chunk_conversion() {
        let tile = TilePos::new(31, 32);
        let chunk = tile.to_chunk_pos();
        assert_eq!(chunk.x, 0);
        assert_eq!(chunk.y, 1);

        let in_chunk = tile.local_in_chunk();
        assert_eq!(in_chunk, (31, 0));
    }

    #[test]
    fn test_chunk_tile_bounds() {
        let chunk = ChunkPos::new(2, 3);
        assert_eq!(chunk.min_tile_pos(), TilePos::new(64, 96));
        assert_eq!(chunk.max_tile_pos(), TilePos::new(95, 127));
    }

    #[test]
    fn test_screen_to_world_transform() {
        let screen = ScreenPos::new(960.0, 540.0);
        let camera = WorldPos::new(1000.0, 2000.0);
        let viewport = Vec2::new(1920.0, 1080.0);
        let world = screen.to_world(camera, 1.0, viewport);
        assert!((world.0.x - 1000.0).abs() < 1e-4);
        assert!((world.0.y - 2000.0).abs() < 1e-4);
    }
}
