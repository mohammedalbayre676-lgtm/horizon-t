//! Terraria .wld file header metadata and definitions.

use serde::{Deserialize, Serialize};
use terraria_core::prelude::TilePos;

/// World header metadata mirroring Terraria v1.4.4+ world headers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldHeader {
    pub version: u32,
    pub magic: [u8; 7], // "relogic"
    pub file_type: u8,  // 2 for world file
    pub revision: u32,
    pub is_favorite: bool,
    pub world_name: String,
    pub world_id: i32,
    pub left_world: i32,
    pub right_world: i32,
    pub top_world: i32,
    pub bottom_world: i32,
    pub max_tiles_x: i32,
    pub max_tiles_y: i32,
    pub game_mode: i32, // 0 = Classic, 1 = Expert, 2 = Master, 3 = Journey
    pub drunk_world: bool,
    pub get_good_world: bool,
    pub celebration_world: bool,
    pub remix_world: bool,
    pub no_traps_world: bool,
    pub zenith_world: bool,
    pub spawn_tile: TilePos,
    pub surface_layer: f64,
    pub rock_layer: f64,
    pub game_time: f64,
    pub is_day: bool,
    pub moon_phase: i32,
    pub blood_moon: bool,
    pub eclipse: bool,
}

impl Default for WorldHeader {
    fn default() -> Self {
        Self {
            version: 279, // Terraria 1.4.4.9
            magic: *b"relogic",
            file_type: 2,
            revision: 1,
            is_favorite: false,
            world_name: "Default World".to_string(),
            world_id: 1,
            left_world: 0,
            right_world: 4200 * 16,
            top_world: 0,
            bottom_world: 1200 * 16,
            max_tiles_x: 4200,
            max_tiles_y: 1200,
            game_mode: 0,
            drunk_world: false,
            get_good_world: false,
            celebration_world: false,
            remix_world: false,
            no_traps_world: false,
            zenith_world: false,
            spawn_tile: TilePos::new(2100, 350),
            surface_layer: 350.0,
            rock_layer: 500.0,
            game_time: 13500.0,
            is_day: true,
            moon_phase: 0,
            blood_moon: false,
            eclipse: false,
        }
    }
}
