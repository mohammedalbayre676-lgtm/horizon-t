//! World representation, chunk management, and tile systems.

pub mod biome;
pub mod chunk;
pub mod housing;
pub mod interaction;
pub mod registry;
pub mod tile;
pub mod tile_framing;
pub mod world_map;

pub mod prelude {
    pub use crate::biome::{detect_biome, get_biome_spawn_pool, BiomeType};
    pub use crate::chunk::{Chunk, ChunkDirtyFlags};
    pub use crate::housing::{
        validate_housing, HousingManager, HousingSuitability, RoomAssignment, RoomInfo,
    };
    pub use crate::interaction::{get_tile_drop, get_tile_hardness, TileInteractionManager};
    pub use crate::registry::{TileProperties, TileRegistry};
    pub use crate::tile::{Tile, TileFlags};
    pub use crate::tile_framing::{compute_tile_frame, is_frame_important};
    pub use crate::world_map::WorldMap;
}
