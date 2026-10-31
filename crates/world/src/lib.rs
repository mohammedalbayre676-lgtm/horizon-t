//! World representation, chunk management, and tile systems.

pub mod chunk;
pub mod registry;
pub mod tile;
pub mod world_map;

pub mod prelude {
    pub use crate::chunk::{Chunk, ChunkDirtyFlags};
    pub use crate::registry::{TileProperties, TileRegistry};
    pub use crate::tile::{Tile, TileFlags};
    pub use crate::world_map::WorldMap;
}
