//! WorldMap container managing a 2D chunk grid with spatial queries and safe mutation.

use crate::chunk::Chunk;
use crate::tile::Tile;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use terraria_core::prelude::{ChunkPos, TilePos};

/// Dense or sparse world representation composed of chunks.
pub struct WorldMap {
    pub width_tiles: usize,
    pub height_tiles: usize,
    pub width_chunks: usize,
    pub height_chunks: usize,
    pub chunks: HashMap<ChunkPos, Arc<RwLock<Chunk>>>,
    biome_revision: AtomicU64,
}

impl WorldMap {
    pub fn new(width_tiles: usize, height_tiles: usize) -> Self {
        let mut world = Self::new_sparse(width_tiles, height_tiles);
        world
            .chunks
            .reserve(world.width_chunks * world.height_chunks);
        for cy in 0..world.height_chunks as i32 {
            for cx in 0..world.width_chunks as i32 {
                let pos = ChunkPos::new(cx, cy);
                world
                    .chunks
                    .insert(pos, Arc::new(RwLock::new(Chunk::new(pos))));
            }
        }
        world
    }

    /// Create a world whose terrain arrives in chunks during a guest session.
    pub fn new_sparse(width_tiles: usize, height_tiles: usize) -> Self {
        let width_chunks = width_tiles.div_ceil(32);
        let height_chunks = height_tiles.div_ceil(32);
        Self {
            width_tiles,
            height_tiles,
            width_chunks,
            height_chunks,
            chunks: HashMap::new(),
            biome_revision: AtomicU64::new(0),
        }
    }

    pub fn contains_chunk_position(&self, pos: ChunkPos) -> bool {
        pos.x >= 0
            && pos.y >= 0
            && (pos.x as usize) < self.width_chunks
            && (pos.y as usize) < self.height_chunks
    }

    /// Insert or replace a streamed chunk within the declared world.
    pub fn install_chunk_tiles(
        &mut self,
        pos: ChunkPos,
        tiles: &[Tile; terraria_core::prelude::CHUNK_AREA],
    ) {
        if self.contains_chunk_position(pos) {
            let mut chunk = self
                .chunks
                .entry(pos)
                .or_insert_with(|| Arc::new(RwLock::new(Chunk::new(pos))))
                .write();
            chunk.replace_tiles(tiles);
            self.biome_revision.fetch_add(1, Ordering::Relaxed);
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
            let changed = crate::biome::tile_biome_mask(chunk.get_tile(lx, ly))
                != crate::biome::tile_biome_mask(&tile);
            chunk.set_tile(lx, ly, tile);
            if changed {
                self.biome_revision.fetch_add(1, Ordering::Relaxed);
            }
            true
        } else {
            false
        }
    }

    pub fn get_chunk(&self, pos: ChunkPos) -> Option<Arc<RwLock<Chunk>>> {
        self.chunks.get(&pos).cloned()
    }

    /// Changes only when a normal tile mutation changes biome contributions.
    /// Direct legacy chunk writes are intentionally covered by the caller's
    /// periodic refresh rather than claimed to participate in this revision.
    pub fn biome_revision(&self) -> u64 {
        self.biome_revision.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::TileId;

    #[test]
    fn biome_revision_tracks_contributions_without_invalidating_for_unrelated_metadata() {
        let world = WorldMap::new(64, 64);
        let pos = TilePos::new(10, 10);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 0);
        tile.tile_id = 23;
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 1);
        tile.tile_id = 25;
        tile.wall_id = 3;
        tile.tile_color = 4;
        tile.wall_color = 5;
        tile.wire_flags = 3;
        tile.set_liquid(terraria_core::types::LiquidType::Water, 128);
        world.set_tile(pos, tile);
        assert_eq!(
            world.biome_revision(),
            1,
            "Same biome contribution and metadata changes can reuse the scan"
        );
        tile.tile_id = 163;
        world.set_tile(pos, tile);
        assert_eq!(
            world.biome_revision(),
            2,
            "Infected ice additionally contributes to Snow"
        );
        tile.set_active(false);
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 3);
        assert!(!world.set_tile(TilePos::new(-1, 0), tile));
        assert_eq!(world.biome_revision(), 3);
    }

    #[test]
    fn sunflower_origin_changes_invalidate_suppression_even_when_the_tile_id_stays_the_same() {
        let world = WorldMap::new(64, 64);
        let pos = TilePos::new(10, 10);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 27;
        tile.frame_x = 0;
        tile.frame_y = 0;
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 1);
        tile.frame_x = 18;
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 2);
        tile.frame_x = 36;
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 3);
        tile.frame_y = 18;
        world.set_tile(pos, tile);
        assert_eq!(world.biome_revision(), 4);
    }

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
