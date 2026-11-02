//! WorldMap container managing a 2D chunk grid with spatial queries and safe mutation.

use crate::chunk::Chunk;
use crate::tile::Tile;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use terraria_core::prelude::{ChunkPos, TilePos};

/// Dense or sparse world representation composed of chunks.
pub struct WorldMap {
    pub width_tiles: usize,
    pub height_tiles: usize,
    pub width_chunks: usize,
    pub height_chunks: usize,
    pub chunks: HashMap<ChunkPos, Arc<RwLock<Chunk>>>,
}

impl WorldMap {
    pub fn new(width_tiles: usize, height_tiles: usize) -> Self {
        let width_chunks = width_tiles.div_ceil(32);
        let height_chunks = height_tiles.div_ceil(32);
        let mut chunks = HashMap::with_capacity(width_chunks * height_chunks);

        for cy in 0..height_chunks as i32 {
            for cx in 0..width_chunks as i32 {
                let pos = ChunkPos::new(cx, cy);
                chunks.insert(pos, Arc::new(RwLock::new(Chunk::new(pos))));
            }
        }

        Self {
            width_tiles,
            height_tiles,
            width_chunks,
            height_chunks,
            chunks,
        }
    }

    #[inline]
    pub fn in_bounds(&self, pos: TilePos) -> bool {
        pos.x >= 0
            && pos.x < self.width_tiles as i32
            && pos.y >= 0
            && pos.y < self.height_tiles as i32
    }

    pub fn get_tile(&self, pos: TilePos) -> Option<Tile> {
        if !self.in_bounds(pos) {
            return None;
        }
        let chunk_pos = pos.to_chunk_pos();
        let chunk_arc = self.chunks.get(&chunk_pos)?;
        let chunk = chunk_arc.read();
        let (lx, ly) = pos.local_in_chunk();
        Some(*chunk.get_tile(lx, ly))
    }

    pub fn set_tile(&self, pos: TilePos, tile: Tile) -> bool {
        if !self.in_bounds(pos) {
            return false;
        }
        let chunk_pos = pos.to_chunk_pos();
        if let Some(chunk_arc) = self.chunks.get(&chunk_pos) {
            let mut chunk = chunk_arc.write();
            let (lx, ly) = pos.local_in_chunk();
            chunk.set_tile(lx, ly, tile);
            true
        } else {
            false
        }
    }

    pub fn get_chunk(&self, pos: ChunkPos) -> Option<Arc<RwLock<Chunk>>> {
        self.chunks.get(&pos).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::TileId;

    #[test]
    fn test_world_map_chunk_allocation() {
        let map = WorldMap::new(100, 100);
        assert_eq!(map.width_chunks, 4);
        assert_eq!(map.height_chunks, 4);
        assert_eq!(map.chunks.len(), 16);
    }

    #[test]
    fn test_world_map_get_set_tile() {
        let map = WorldMap::new(64, 64);
        let pos = TilePos::new(10, 10);
        let mut tile = Tile::EMPTY;
        tile.set_type(TileId(1)); // Stone / Dirt
        tile.set_active(true);

        assert!(map.set_tile(pos, tile));
        let retrieved = map.get_tile(pos).expect("Tile should exist");
        assert!(retrieved.is_active());
        assert_eq!(retrieved.tile_type(), TileId(1));
    }

    #[test]
    fn test_world_map_out_of_bounds() {
        let map = WorldMap::new(64, 64);
        assert!(!map.in_bounds(TilePos::new(-1, 0)));
        assert!(!map.in_bounds(TilePos::new(64, 0)));
        assert_eq!(map.get_tile(TilePos::new(100, 100)), None);
        assert!(!map.set_tile(TilePos::new(-5, 10), Tile::EMPTY));
    }
}
