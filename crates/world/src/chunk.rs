//! Chunk container storing 32x32 tiles (1024 tiles = 16 KB payload) with dirty flags.

use crate::tile::Tile;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{ChunkPos, CHUNK_AREA, CHUNK_SIZE};

/// Chunk dirty flags for asynchronous subsystem update passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChunkDirtyFlags {
    /// Geometry or framing modified; GPU vertex mesh must be rebuilt.
    pub mesh: bool,
    /// Light emitter or block opacity altered; lighting field needs recalculation.
    pub lighting: bool,
    /// Liquid volume changed; liquid cellular automata active in this chunk.
    pub liquid: bool,
    /// Data modified; chunk must be saved during next disk flush.
    pub disk_save: bool,
}

impl ChunkDirtyFlags {
    pub const ALL: Self = Self {
        mesh: true,
        lighting: true,
        liquid: true,
        disk_save: true,
    };

    pub const CLEAN: Self = Self {
        mesh: false,
        lighting: false,
        liquid: false,
        disk_save: false,
    };
}

/// A 32x32 tile chunk holding uncompressed tiles and dirty flags.
#[derive(Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub pos: ChunkPos,
    #[serde(with = "serde_arrays")]
    pub tiles: [Tile; CHUNK_AREA],
    #[serde(skip)]
    pub dirty: ChunkDirtyFlags,
    #[serde(skip)]
    pub last_tick_modified: u64,
    #[serde(skip)]
    revision: u64,
}

mod serde_arrays {
    use super::*;
    use serde::{de::SeqAccess, de::Visitor, ser::SerializeSeq, Deserializer, Serializer};
    use std::fmt;

    pub fn serialize<S>(tiles: &[Tile; CHUNK_AREA], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(CHUNK_AREA))?;
        for tile in tiles.iter() {
            seq.serialize_element(tile)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[Tile; CHUNK_AREA], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TilesVisitor;
        impl<'de> Visitor<'de> for TilesVisitor {
            type Value = [Tile; CHUNK_AREA];
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a 1024-element Tile array")
            }
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut arr = [Tile::EMPTY; CHUNK_AREA];
                for slot in &mut arr {
                    if let Some(tile) = seq.next_element()? {
                        *slot = tile;
                    } else {
                        break;
                    }
                }
                Ok(arr)
            }
        }
        deserializer.deserialize_seq(TilesVisitor)
    }
}

impl Chunk {
    pub fn new(pos: ChunkPos) -> Self {
        Self {
            pos,
            tiles: [Tile::EMPTY; CHUNK_AREA],
            dirty: ChunkDirtyFlags::ALL,
            last_tick_modified: 0,
            revision: 0,
        }
    }

    #[inline]
    pub fn get_tile(&self, lx: usize, ly: usize) -> &Tile {
        debug_assert!(lx < CHUNK_SIZE && ly < CHUNK_SIZE);
        &self.tiles[ly * CHUNK_SIZE + lx]
    }

    #[inline]
    pub fn get_tile_mut(&mut self, lx: usize, ly: usize) -> &mut Tile {
        debug_assert!(lx < CHUNK_SIZE && ly < CHUNK_SIZE);
        self.revision = self.revision.wrapping_add(1);
        &mut self.tiles[ly * CHUNK_SIZE + lx]
    }

    #[inline]
    pub fn set_tile(&mut self, lx: usize, ly: usize, tile: Tile) {
        debug_assert!(lx < CHUNK_SIZE && ly < CHUNK_SIZE);
        let target = &mut self.tiles[ly * CHUNK_SIZE + lx];
        if *target != tile {
            *target = tile;
            self.revision = self.revision.wrapping_add(1);
        }
        self.dirty.mesh = true;
        self.dirty.lighting = true;
        self.dirty.disk_save = true;
    }

    /// Change counter used by terrain streaming. Direct mutable access also advances it.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Apply a validated full chunk and invalidate its render and lighting data.
    pub fn replace_tiles(&mut self, tiles: &[Tile; CHUNK_AREA]) {
        self.tiles = *tiles;
        self.revision = self.revision.wrapping_add(1);
        self.dirty = ChunkDirtyFlags::ALL;
    }

    #[inline]
    pub fn mark_clean(&mut self) {
        self.dirty = ChunkDirtyFlags::CLEAN;
    }
}
