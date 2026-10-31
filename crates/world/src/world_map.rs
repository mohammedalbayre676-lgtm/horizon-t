//! WorldMap container managing a 2D chunk grid with spatial queries and safe mutation.

use std::collections::HashMap;
use parking_lot::RwLock;
use std::sync::Arc;
use terraria_core::prelude::{ChunkPos, TilePos, TILE_SIZE};
use crate::chunk::Chunk;
use crate::tile::Tile;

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
        let width_chunks = (width_tiles + 31) / 32;
        let height_chunks = (height_tiles + 31) / 32;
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
        pos.x >= 0 && pos.x < self.width_tiles as i32 && pos.y >= 0 && pos.y < self.height_tiles as i32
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
