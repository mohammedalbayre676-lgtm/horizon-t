//! Terraria .wld file header metadata, section table, and definitions.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use terraria_core::prelude::TilePos;

use crate::binary::{read_bool, read_string, write_bool, write_string};
use crate::WorldFormatError;

pub const CURRENT_WORLD_VERSION: u32 = 315;
pub const RELOGIC_MAGIC: &[u8; 7] = b"relogic";
pub const FILE_TYPE_WORLD: u8 = 2;
pub const SECTION_POINTER_COUNT: usize = 11;

/// High-level file container preamble and section routing metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFormatHeader {
    pub version: i32,
    pub magic: [u8; 7],
    pub file_type: u8,
    pub revision: u32,
    pub is_favorite: bool,
    pub section_pointers: Vec<i32>,
    pub tile_frame_important: Vec<bool>,
}

impl Default for FileFormatHeader {
    fn default() -> Self {
        Self {
            version: CURRENT_WORLD_VERSION as i32,
            magic: *RELOGIC_MAGIC,
            file_type: FILE_TYPE_WORLD,
            revision: 1,
            is_favorite: false,
            section_pointers: vec![0; SECTION_POINTER_COUNT],
            tile_frame_important: default_tile_frame_important(),
        }
    }
}

pub fn default_tile_frame_important() -> Vec<bool> {
    let mut v = vec![false; 693];
    for id in [
        3, 4, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 24, 26, 27, 28, 29, 31, 33, 34,
        35, 36, 42, 55, 61, 71, 72, 73, 74, 78, 79, 82, 83, 84, 85, 105, 165, 185, 186, 187,
    ] {
        if id < v.len() {
            v[id] = true;
        }
    }
    v
}

impl FileFormatHeader {
    /// Reads and validates the 24-byte container header, pointer table, and importance bit-array.
    pub fn read<R: Read>(reader: &mut R) -> Result<Self, WorldFormatError> {
        let version = reader.read_i32::<LittleEndian>()?;
        if version < 135 {
            return Err(WorldFormatError::UnsupportedVersion(version.max(0) as u32));
        }

        let mut magic = [0u8; 7];
        reader.read_exact(&mut magic)?;
        if &magic != RELOGIC_MAGIC {
            return Err(WorldFormatError::InvalidMagic);
        }

        let file_type = reader.read_u8()?;
        if file_type != FILE_TYPE_WORLD {
            return Err(WorldFormatError::InvalidFileType(file_type));
        }

        let revision = reader.read_u32::<LittleEndian>()?;
        let flags = reader.read_u64::<LittleEndian>()?;
        let is_favorite = (flags & 1) != 0;

        let num_pointers = reader.read_i16::<LittleEndian>()?;
        if num_pointers < 1 {
            return Err(WorldFormatError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Pointer count must be >= 1",
            )));
        }

        let mut section_pointers = Vec::with_capacity(num_pointers as usize);
        for _ in 0..num_pointers {
            section_pointers.push(reader.read_i32::<LittleEndian>()?);
        }

        let tile_count = reader.read_u16::<LittleEndian>()? as usize;
        let mut tile_frame_important = vec![false; tile_count];

        let num_bytes = tile_count.div_ceil(8);
        let mut bitfield_bytes = vec![0u8; num_bytes];
        reader.read_exact(&mut bitfield_bytes)?;

        for (i, slot) in tile_frame_important.iter_mut().enumerate() {
            let byte_idx = i / 8;
            let bit_idx = i % 8;
            *slot = (bitfield_bytes[byte_idx] & (1 << bit_idx)) != 0;
        }

        Ok(Self {
            version,
            magic,
            file_type,
            revision,
            is_favorite,
            section_pointers,
            tile_frame_important,
        })
    }

    /// Serializes the file format header, pointer table, and importance bit-array into a writer.
    pub fn write<W: Write>(&self, writer: &mut W) -> Result<(), WorldFormatError> {
        writer.write_i32::<LittleEndian>(self.version)?;
        writer.write_all(&self.magic)?;
        writer.write_u8(self.file_type)?;
        writer.write_u32::<LittleEndian>(self.revision)?;
        writer.write_u64::<LittleEndian>(if self.is_favorite { 1 } else { 0 })?;

        writer.write_i16::<LittleEndian>(self.section_pointers.len() as i16)?;
        for &ptr in &self.section_pointers {
            writer.write_i32::<LittleEndian>(ptr)?;
        }

        writer.write_u16::<LittleEndian>(self.tile_frame_important.len() as u16)?;
        let num_bytes = self.tile_frame_important.len().div_ceil(8);
        let mut bitfield_bytes = vec![0u8; num_bytes];

        for (i, &important) in self.tile_frame_important.iter().enumerate() {
            if important {
                let byte_idx = i / 8;
                let bit_idx = i % 8;
                bitfield_bytes[byte_idx] |= 1 << bit_idx;
            }
        }
        writer.write_all(&bitfield_bytes)?;

        Ok(())
    }
}

/// Comprehensive world header metadata (Section 1) mirroring modern Terraria 1.4+ formats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldHeader {
    pub version: u32,
    pub magic: [u8; 7],
    pub file_type: u8,
    pub revision: u32,
    pub is_favorite: bool,
    pub world_name: String,
    pub world_seed: String,
    pub world_generator_version: u64,
    pub unique_id: [u8; 16],
    pub world_id: i32,
    pub left_world: i32,
    pub right_world: i32,
    pub top_world: i32,
    pub bottom_world: i32,
    pub max_tiles_x: i32,
    pub max_tiles_y: i32,
    pub game_mode: i32, // 0 = Classic, 1 = Expert, 2 = Master, 3 = Journey

    // Secret seeds
    pub drunk_world: bool,
    pub get_good_world: bool,
    pub celebration_world: bool,
    pub dont_starve_world: bool,
    pub not_the_bees_world: bool,
    pub remix_world: bool,
    pub no_traps_world: bool,
    pub zenith_world: bool,
    pub skyblock_world: bool,

    // Time & lunar cycle
    pub creation_time: i64,
    pub last_played: i64,
    pub moon_type: u8,
    pub game_time: f64,
    pub is_day: bool,
    pub moon_phase: i32,
    pub blood_moon: bool,
    pub eclipse: bool,

    // Environmental & boundaries
    pub spawn_tile: TilePos,
    pub surface_layer: f64,
    pub rock_layer: f64,
    pub dungeon_x: i32,
    pub dungeon_y: i32,
    pub crimson: bool,

    // Background styles
    pub tree_x: [i32; 3],
    pub tree_style: [i32; 4],
    pub cave_back_x: [i32; 3],
    pub cave_back_style: [i32; 4],
    pub ice_back_style: i32,
    pub jungle_back_style: i32,
    pub hell_back_style: i32,

    // Boss defeat flags
    pub downed_boss_1: bool,
    pub downed_boss_2: bool,
    pub downed_boss_3: bool,
    pub downed_queen_bee: bool,
    pub downed_mech_boss_1: bool,
    pub downed_mech_boss_2: bool,
    pub downed_mech_boss_3: bool,
    pub downed_mech_boss_any: bool,
    pub downed_plant_boss: bool,
    pub downed_golem_boss: bool,
    pub downed_slime_king: bool,
    pub downed_fishron: bool,
    pub downed_cultist: bool,
    pub downed_moonlord: bool,
    pub downed_empress_of_light: bool,
    pub downed_queen_slime: bool,
    pub downed_deerclops: bool,
    pub hard_mode: bool,

    // Rescued NPCs and world progression
    pub saved_goblin: bool,
    pub saved_wizard: bool,
    pub saved_mech: bool,
    pub downed_goblins: bool,
    pub downed_clown: bool,
    pub downed_frost: bool,
    pub downed_pirates: bool,
    pub shadow_orb_smashed: bool,
    pub spawn_meteor: bool,
    pub shadow_orb_count: u8,
    pub altar_count: i32,

    // Weather & ores
    pub raining: bool,
    pub rain_time: i32,
    pub max_rain: f32,
    pub cobalt_tier_ore: i32,
    pub mythril_tier_ore: i32,
    pub adamantite_tier_ore: i32,
    pub copper_tier_ore: i32,
    pub iron_tier_ore: i32,
    pub silver_tier_ore: i32,
    pub gold_tier_ore: i32,

    // Section table & importance bitfield
    pub section_pointers: Vec<i32>,
    pub tile_frame_important: Vec<bool>,
}

impl Default for WorldHeader {
    fn default() -> Self {
        Self {
            version: CURRENT_WORLD_VERSION,
            magic: *RELOGIC_MAGIC,
            file_type: FILE_TYPE_WORLD,
            revision: 1,
            is_favorite: false,
            world_name: "Default World".to_string(),
            world_seed: "horizon-t".to_string(),
            world_generator_version: 1352914698241,
            unique_id: [0u8; 16],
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
            dont_starve_world: false,
            not_the_bees_world: false,
            remix_world: false,
            no_traps_world: false,
            zenith_world: false,
            skyblock_world: false,
            creation_time: 0,
            last_played: 0,
            moon_type: 0,
            game_time: 13500.0,
            is_day: true,
            moon_phase: 0,
            blood_moon: false,
            eclipse: false,
            spawn_tile: TilePos::new(2100, 350),
            surface_layer: 350.0,
            rock_layer: 500.0,
            dungeon_x: 1000,
            dungeon_y: 350,
            crimson: false,
            tree_x: [0, 0, 0],
            tree_style: [0, 0, 0, 0],
            cave_back_x: [0, 0, 0],
            cave_back_style: [0, 0, 0, 0],
            ice_back_style: 0,
            jungle_back_style: 0,
            hell_back_style: 0,
            downed_boss_1: false,
            downed_boss_2: false,
            downed_boss_3: false,
            downed_queen_bee: false,
            downed_mech_boss_1: false,
            downed_mech_boss_2: false,
            downed_mech_boss_3: false,
            downed_mech_boss_any: false,
            downed_plant_boss: false,
            downed_golem_boss: false,
            downed_slime_king: false,
            downed_fishron: false,
            downed_cultist: false,
            downed_moonlord: false,
            downed_empress_of_light: false,
            downed_queen_slime: false,
            downed_deerclops: false,
            hard_mode: false,
            saved_goblin: false,
            saved_wizard: false,
            saved_mech: false,
            downed_goblins: false,
            downed_clown: false,
            downed_frost: false,
            downed_pirates: false,
            shadow_orb_smashed: false,
            spawn_meteor: false,
            shadow_orb_count: 0,
            altar_count: 0,
            raining: false,
            rain_time: 0,
            max_rain: 0.0,
            cobalt_tier_ore: 107,
            mythril_tier_ore: 108,
            adamantite_tier_ore: 111,
            copper_tier_ore: 7,
            iron_tier_ore: 6,
            silver_tier_ore: 9,
            gold_tier_ore: 8,
            section_pointers: vec![0; SECTION_POINTER_COUNT],
            tile_frame_important: default_tile_frame_important(),
        }
    }
}

impl WorldHeader {
    /// Reads Section 1 (World Metadata) using parameters from the decoded container format header.
    pub fn read_section_1<R: Read>(
        reader: &mut R,
        format: &FileFormatHeader,
    ) -> Result<Self, WorldFormatError> {
        let v = format.version;
        let world_name = read_string(reader)?;

        let world_seed = if v >= 179 {
            if v == 179 {
                reader.read_i32::<LittleEndian>()?.to_string()
            } else {
                read_string(reader)?
            }
        } else {
            String::new()
        };

        let world_generator_version = if v >= 179 {
            reader.read_u64::<LittleEndian>()?
        } else {
            0
        };

        let mut unique_id = [0u8; 16];
        if v >= 181 {
            reader.read_exact(&mut unique_id)?;
        }

        let world_id = reader.read_i32::<LittleEndian>()?;
        let left_world = reader.read_i32::<LittleEndian>()?;
        let right_world = reader.read_i32::<LittleEndian>()?;
        let top_world = reader.read_i32::<LittleEndian>()?;
        let bottom_world = reader.read_i32::<LittleEndian>()?;
        let max_tiles_y = reader.read_i32::<LittleEndian>()?;
        let max_tiles_x = reader.read_i32::<LittleEndian>()?;

        let mut game_mode = 0;
        let mut drunk_world = false;
        let mut get_good_world = false;
        let mut celebration_world = false;
        let mut dont_starve_world = false;
        let mut not_the_bees_world = false;
        let mut remix_world = false;
        let mut no_traps_world = false;
        let mut zenith_world = false;
        let mut skyblock_world = false;

        if v >= 209 {
            game_mode = reader.read_i32::<LittleEndian>()?;
            if v >= 222 {
                drunk_world = read_bool(reader)?;
            }
            if v >= 227 {
                get_good_world = read_bool(reader)?;
            }
            if v >= 238 {
                celebration_world = read_bool(reader)?;
            }
            if v >= 239 {
                dont_starve_world = read_bool(reader)?;
            }
            if v >= 241 {
                not_the_bees_world = read_bool(reader)?;
            }
            if v >= 249 {
                remix_world = read_bool(reader)?;
            }
            if v >= 266 {
                no_traps_world = read_bool(reader)?;
            }
            if v >= 267 {
                zenith_world = read_bool(reader)?;
            }
            if v >= 302 {
                skyblock_world = read_bool(reader)?;
            }
        }

        let creation_time = if v >= 141 {
            reader.read_i64::<LittleEndian>()?
        } else {
            0
        };
        let last_played = if v >= 284 {
            reader.read_i64::<LittleEndian>()?
        } else {
            0
        };

        let moon_type = reader.read_u8()?;

        let mut tree_x = [0i32; 3];
        for item in &mut tree_x {
            *item = reader.read_i32::<LittleEndian>()?;
        }

        let mut tree_style = [0i32; 4];
        for item in &mut tree_style {
            *item = reader.read_i32::<LittleEndian>()?;
        }

        let mut cave_back_x = [0i32; 3];
        for item in &mut cave_back_x {
            *item = reader.read_i32::<LittleEndian>()?;
        }

        let mut cave_back_style = [0i32; 4];
        for item in &mut cave_back_style {
            *item = reader.read_i32::<LittleEndian>()?;
        }

        let ice_back_style = reader.read_i32::<LittleEndian>()?;
        let jungle_back_style = reader.read_i32::<LittleEndian>()?;
        let hell_back_style = reader.read_i32::<LittleEndian>()?;

        let spawn_tile_x = reader.read_i32::<LittleEndian>()?;
        let spawn_tile_y = reader.read_i32::<LittleEndian>()?;
        let surface_layer = reader.read_f64::<LittleEndian>()?;
        let rock_layer = reader.read_f64::<LittleEndian>()?;
        let game_time = reader.read_f64::<LittleEndian>()?;
        let is_day = read_bool(reader)?;
        let moon_phase = reader.read_i32::<LittleEndian>()?;
        let blood_moon = read_bool(reader)?;
        let eclipse = read_bool(reader)?;

        let dungeon_x = reader.read_i32::<LittleEndian>()?;
        let dungeon_y = reader.read_i32::<LittleEndian>()?;
        let crimson = read_bool(reader)?;

        let downed_boss_1 = read_bool(reader)?;
        let downed_boss_2 = read_bool(reader)?;
        let downed_boss_3 = read_bool(reader)?;
        let downed_queen_bee = read_bool(reader)?;
        let downed_mech_boss_1 = read_bool(reader)?;
        let downed_mech_boss_2 = read_bool(reader)?;
        let downed_mech_boss_3 = read_bool(reader)?;
        let downed_mech_boss_any = read_bool(reader)?;
        let downed_plant_boss = read_bool(reader)?;
        let downed_golem_boss = read_bool(reader)?;
        let downed_slime_king = if v >= 118 { read_bool(reader)? } else { false };

        let saved_goblin = read_bool(reader)?;
        let saved_wizard = read_bool(reader)?;
        let saved_mech = read_bool(reader)?;
        let downed_goblins = read_bool(reader)?;
        let downed_clown = read_bool(reader)?;
        let downed_frost = read_bool(reader)?;
        let downed_pirates = read_bool(reader)?;

        let shadow_orb_smashed = read_bool(reader)?;
        let spawn_meteor = read_bool(reader)?;
        let shadow_orb_count = reader.read_u8()?;
        let altar_count = reader.read_i32::<LittleEndian>()?;
        let hard_mode = read_bool(reader)?;

        // Invasion delay, size, type, x (skip/read)
        let _after_party = if v >= 257 { read_bool(reader)? } else { false };
        let _invasion_delay = reader.read_i32::<LittleEndian>()?;
        let _invasion_size = reader.read_i32::<LittleEndian>()?;
        let _invasion_type = reader.read_i32::<LittleEndian>()?;
        let _invasion_x = reader.read_f64::<LittleEndian>()?;
        let _slime_rain_time = if v >= 118 {
            reader.read_f64::<LittleEndian>()?
        } else {
            0.0
        };
        let _sundial_cooldown = if v >= 113 { reader.read_u8()? } else { 0 };

        let raining = read_bool(reader)?;
        let rain_time = reader.read_i32::<LittleEndian>()?;
        let max_rain = reader.read_f32::<LittleEndian>()?;

        let cobalt_tier_ore = reader.read_i32::<LittleEndian>()?;
        let mythril_tier_ore = reader.read_i32::<LittleEndian>()?;
        let adamantite_tier_ore = reader.read_i32::<LittleEndian>()?;

        // 8 background styles
        for _ in 0..8 {
            let _ = reader.read_u8()?;
        }

        let _cloud_bg = reader.read_i32::<LittleEndian>()?;
        let _num_clouds = reader.read_i16::<LittleEndian>()?;
        let _wind_speed = reader.read_f32::<LittleEndian>()?;

        let mut downed_fishron = false;
        let mut downed_cultist = false;
        let mut downed_moonlord = false;
        let mut downed_empress_of_light = false;
        let mut downed_queen_slime = false;
        let mut downed_deerclops = false;
        let mut copper_tier_ore = 7;
        let mut iron_tier_ore = 6;
        let mut silver_tier_ore = 9;
        let mut gold_tier_ore = 8;

        if v >= 95 {
            let angler_finished_count = reader.read_i32::<LittleEndian>()?;
            for _ in 0..angler_finished_count {
                let _ = read_string(reader)?;
            }
        }
        if v >= 99 {
            let _ = read_bool(reader)?;
        } // saved_angler
        if v >= 101 {
            let _ = reader.read_i32::<LittleEndian>()?;
        } // angler_quest
        if v >= 104 {
            let _ = read_bool(reader)?;
        } // saved_stylist
        if v >= 129 {
            let _ = read_bool(reader)?;
        } // saved_tax_collector
        if v >= 201 {
            let _ = read_bool(reader)?;
        } // saved_golfer
        if v >= 107 {
            let _ = reader.read_i32::<LittleEndian>()?;
        } // invasion_size_start
        if v >= 108 {
            let _ = reader.read_i32::<LittleEndian>()?;
        } // cultist_delay

        if v >= 109 {
            let kill_count_len = reader.read_i16::<LittleEndian>()?;
            for _ in 0..kill_count_len {
                let _ = reader.read_i32::<LittleEndian>()?;
            }
        }

        if v >= 128 {
            let _ = read_bool(reader)?;
        } // fast_forward_time_to_dawn

        if v >= 131 {
            downed_fishron = read_bool(reader)?;
            let _downed_martians = read_bool(reader)?;
            downed_cultist = read_bool(reader)?;
            downed_moonlord = read_bool(reader)?;
            let _downed_halloween_king = read_bool(reader)?;
            let _downed_halloween_tree = read_bool(reader)?;
            let _downed_christmas_ice_queen = read_bool(reader)?;
            let _downed_christmas_santank = read_bool(reader)?;
            let _downed_christmas_tree = read_bool(reader)?;
        }

        if v >= 140 {
            let _downed_tower_solar = read_bool(reader)?;
            let _downed_tower_vortex = read_bool(reader)?;
            let _downed_tower_nebula = read_bool(reader)?;
            let _downed_tower_stardust = read_bool(reader)?;
            let _tower_active_solar = read_bool(reader)?;
            let _tower_active_vortex = read_bool(reader)?;
            let _tower_active_nebula = read_bool(reader)?;
            let _tower_active_stardust = read_bool(reader)?;
            let _lunar_apocalypse_is_up = read_bool(reader)?;
        }

        if v >= 170 {
            let _party_manual = read_bool(reader)?;
            let _party_genuine = read_bool(reader)?;
            let _party_cooldown = reader.read_i32::<LittleEndian>()?;
            let party_npc_count = reader.read_i32::<LittleEndian>()?;
            for _ in 0..party_npc_count {
                let _ = reader.read_i32::<LittleEndian>()?;
            }
        }

        if v >= 174 {
            let _sandstorm_happening = read_bool(reader)?;
            let _sandstorm_time_left = reader.read_i32::<LittleEndian>()?;
            let _sandstorm_severity = reader.read_f32::<LittleEndian>()?;
            let _sandstorm_intended_severity = reader.read_f32::<LittleEndian>()?;
        }

        if v >= 178 {
            let _ = read_bool(reader)?;
        } // saved_bartender
        if v > 194 {
            let _ = reader.read_u8()?;
        } // mushroom_bg
        if v >= 215 {
            let _ = reader.read_u8()?;
        } // underworld_bg
        if v > 195 {
            let _ = reader.read_u8()?;
            let _ = reader.read_u8()?;
            let _ = reader.read_u8()?;
        }

        if v >= 204 {
            let _ = read_bool(reader)?;
        } // combat_book_was_used

        if v >= 207 {
            let _ = reader.read_i32::<LittleEndian>()?; // lantern_night_cooldown
            let _ = read_bool(reader)?;
            let _ = read_bool(reader)?;
            let _ = read_bool(reader)?;
        }

        // Tree tops variation (1.4+)
        if v >= 211 {
            let treetop_count = reader.read_i32::<LittleEndian>()?;
            for _ in 0..treetop_count {
                let _ = reader.read_i32::<LittleEndian>()?;
            }
        }

        if v >= 212 {
            let _ = read_bool(reader)?; // force_halloween_today
            let _ = read_bool(reader)?; // force_xmas_today
        }

        if v >= 216 {
            copper_tier_ore = reader.read_i32::<LittleEndian>()?;
            iron_tier_ore = reader.read_i32::<LittleEndian>()?;
            silver_tier_ore = reader.read_i32::<LittleEndian>()?;
            gold_tier_ore = reader.read_i32::<LittleEndian>()?;
        }

        if v >= 217 {
            let _ = read_bool(reader)?; // bought_cat
            let _ = read_bool(reader)?; // bought_dog
            let _ = read_bool(reader)?; // bought_bunny
        }

        if v >= 223 {
            downed_empress_of_light = read_bool(reader)?;
            downed_queen_slime = read_bool(reader)?;
        }

        if v >= 240 {
            downed_deerclops = read_bool(reader)?;
        }

        Ok(Self {
            version: format.version as u32,
            magic: format.magic,
            file_type: format.file_type,
            revision: format.revision,
            is_favorite: format.is_favorite,
            world_name,
            world_seed,
            world_generator_version,
            unique_id,
            world_id,
            left_world,
            right_world,
            top_world,
            bottom_world,
            max_tiles_x,
            max_tiles_y,
            game_mode,
            drunk_world,
            get_good_world,
            celebration_world,
            dont_starve_world,
            not_the_bees_world,
            remix_world,
            no_traps_world,
            zenith_world,
            skyblock_world,
            creation_time,
            last_played,
            moon_type,
            game_time,
            is_day,
            moon_phase,
            blood_moon,
            eclipse,
            spawn_tile: TilePos::new(spawn_tile_x, spawn_tile_y),
            surface_layer,
            rock_layer,
            dungeon_x,
            dungeon_y,
            crimson,
            tree_x,
            tree_style,
            cave_back_x,
            cave_back_style,
            ice_back_style,
            jungle_back_style,
            hell_back_style,
            downed_boss_1,
            downed_boss_2,
            downed_boss_3,
            downed_queen_bee,
            downed_mech_boss_1,
            downed_mech_boss_2,
            downed_mech_boss_3,
            downed_mech_boss_any,
            downed_plant_boss,
            downed_golem_boss,
            downed_slime_king,
            downed_fishron,
            downed_cultist,
            downed_moonlord,
            downed_empress_of_light,
            downed_queen_slime,
            downed_deerclops,
            hard_mode,
            saved_goblin,
            saved_wizard,
            saved_mech,
            downed_goblins,
            downed_clown,
            downed_frost,
            downed_pirates,
            shadow_orb_smashed,
            spawn_meteor,
            shadow_orb_count,
            altar_count,
            raining,
            rain_time,
            max_rain,
            cobalt_tier_ore,
            mythril_tier_ore,
            adamantite_tier_ore,
            copper_tier_ore,
            iron_tier_ore,
            silver_tier_ore,
            gold_tier_ore,
            section_pointers: format.section_pointers.clone(),
            tile_frame_important: format.tile_frame_important.clone(),
        })
    }

    /// Serializes Section 1 (World Metadata) into a byte stream.
    pub fn write_section_1<W: Write>(&self, writer: &mut W) -> Result<(), WorldFormatError> {
        write_string(writer, &self.world_name)?;
        write_string(writer, &self.world_seed)?;
        writer.write_u64::<LittleEndian>(self.world_generator_version)?;
        writer.write_all(&self.unique_id)?;
        writer.write_i32::<LittleEndian>(self.world_id)?;
        writer.write_i32::<LittleEndian>(self.left_world)?;
        writer.write_i32::<LittleEndian>(self.right_world)?;
        writer.write_i32::<LittleEndian>(self.top_world)?;
        writer.write_i32::<LittleEndian>(self.bottom_world)?;
        writer.write_i32::<LittleEndian>(self.max_tiles_y)?;
        writer.write_i32::<LittleEndian>(self.max_tiles_x)?;

        writer.write_i32::<LittleEndian>(self.game_mode)?;
        write_bool(writer, self.drunk_world)?;
        write_bool(writer, self.get_good_world)?;
        write_bool(writer, self.celebration_world)?;
        write_bool(writer, self.dont_starve_world)?;
        write_bool(writer, self.not_the_bees_world)?;
        write_bool(writer, self.remix_world)?;
        write_bool(writer, self.no_traps_world)?;
        write_bool(writer, self.zenith_world)?;
        write_bool(writer, self.skyblock_world)?;

        writer.write_i64::<LittleEndian>(self.creation_time)?;
        writer.write_i64::<LittleEndian>(self.last_played)?;
        writer.write_u8(self.moon_type)?;

        for &val in &self.tree_x {
            writer.write_i32::<LittleEndian>(val)?;
        }
        for &val in &self.tree_style {
            writer.write_i32::<LittleEndian>(val)?;
        }
        for &val in &self.cave_back_x {
            writer.write_i32::<LittleEndian>(val)?;
        }
        for &val in &self.cave_back_style {
            writer.write_i32::<LittleEndian>(val)?;
        }

        writer.write_i32::<LittleEndian>(self.ice_back_style)?;
        writer.write_i32::<LittleEndian>(self.jungle_back_style)?;
        writer.write_i32::<LittleEndian>(self.hell_back_style)?;

        writer.write_i32::<LittleEndian>(self.spawn_tile.x)?;
        writer.write_i32::<LittleEndian>(self.spawn_tile.y)?;
        writer.write_f64::<LittleEndian>(self.surface_layer)?;
        writer.write_f64::<LittleEndian>(self.rock_layer)?;
        writer.write_f64::<LittleEndian>(self.game_time)?;
        write_bool(writer, self.is_day)?;
        writer.write_i32::<LittleEndian>(self.moon_phase)?;
        write_bool(writer, self.blood_moon)?;
        write_bool(writer, self.eclipse)?;

        writer.write_i32::<LittleEndian>(self.dungeon_x)?;
        writer.write_i32::<LittleEndian>(self.dungeon_y)?;
        write_bool(writer, self.crimson)?;

        write_bool(writer, self.downed_boss_1)?;
        write_bool(writer, self.downed_boss_2)?;
        write_bool(writer, self.downed_boss_3)?;
        write_bool(writer, self.downed_queen_bee)?;
        write_bool(writer, self.downed_mech_boss_1)?;
        write_bool(writer, self.downed_mech_boss_2)?;
        write_bool(writer, self.downed_mech_boss_3)?;
        write_bool(writer, self.downed_mech_boss_any)?;
        write_bool(writer, self.downed_plant_boss)?;
        write_bool(writer, self.downed_golem_boss)?;
        write_bool(writer, self.downed_slime_king)?;

        write_bool(writer, self.saved_goblin)?;
        write_bool(writer, self.saved_wizard)?;
        write_bool(writer, self.saved_mech)?;
        write_bool(writer, self.downed_goblins)?;
        write_bool(writer, self.downed_clown)?;
        write_bool(writer, self.downed_frost)?;
        write_bool(writer, self.downed_pirates)?;

        write_bool(writer, self.shadow_orb_smashed)?;
        write_bool(writer, self.spawn_meteor)?;
        writer.write_u8(self.shadow_orb_count)?;
        writer.write_i32::<LittleEndian>(self.altar_count)?;
        write_bool(writer, self.hard_mode)?;

        // Invasions
        write_bool(writer, false)?; // after_party
        writer.write_i32::<LittleEndian>(0)?; // invasion_delay
        writer.write_i32::<LittleEndian>(0)?; // invasion_size
        writer.write_i32::<LittleEndian>(0)?; // invasion_type
        writer.write_f64::<LittleEndian>(0.0)?; // invasion_x
        writer.write_f64::<LittleEndian>(0.0)?; // slime_rain_time
        writer.write_u8(0)?; // sundial_cooldown

        write_bool(writer, self.raining)?;
        writer.write_i32::<LittleEndian>(self.rain_time)?;
        writer.write_f32::<LittleEndian>(self.max_rain)?;

        writer.write_i32::<LittleEndian>(self.cobalt_tier_ore)?;
        writer.write_i32::<LittleEndian>(self.mythril_tier_ore)?;
        writer.write_i32::<LittleEndian>(self.adamantite_tier_ore)?;

        for _ in 0..8 {
            writer.write_u8(0)?;
        }

        writer.write_i32::<LittleEndian>(0)?; // cloud_bg
        writer.write_i16::<LittleEndian>(0)?; // num_clouds
        writer.write_f32::<LittleEndian>(0.0)?; // wind_speed

        // Angler completed
        writer.write_i32::<LittleEndian>(0)?;
        write_bool(writer, false)?; // saved_angler
        writer.write_i32::<LittleEndian>(0)?; // angler_quest
        write_bool(writer, false)?; // saved_stylist
        write_bool(writer, false)?; // saved_tax_collector
        write_bool(writer, false)?; // saved_golfer
        writer.write_i32::<LittleEndian>(0)?; // invasion_size_start
        writer.write_i32::<LittleEndian>(86400)?; // cultist_delay
        writer.write_i16::<LittleEndian>(0)?; // kill_count
        write_bool(writer, false)?; // fast_forward_time_to_dawn

        // Bosses
        write_bool(writer, self.downed_fishron)?;
        write_bool(writer, false)?; // downed_martians
        write_bool(writer, self.downed_cultist)?;
        write_bool(writer, self.downed_moonlord)?;
        write_bool(writer, false)?; // halloween_king
        write_bool(writer, false)?; // halloween_tree
        write_bool(writer, false)?; // christmas_ice_queen
        write_bool(writer, false)?; // christmas_santank
        write_bool(writer, false)?; // christmas_tree

        // Pillars
        for _ in 0..9 {
            write_bool(writer, false)?;
        }

        // Party
        write_bool(writer, false)?;
        write_bool(writer, false)?;
        writer.write_i32::<LittleEndian>(0)?;
        writer.write_i32::<LittleEndian>(0)?;

        // Sandstorm
        write_bool(writer, false)?;
        writer.write_i32::<LittleEndian>(0)?;
        writer.write_f32::<LittleEndian>(0.0)?;
        writer.write_f32::<LittleEndian>(0.0)?;

        write_bool(writer, false)?; // saved_bartender
        writer.write_u8(0)?; // mushroom_bg
        writer.write_u8(0)?; // underworld_bg
        writer.write_u8(0)?;
        writer.write_u8(0)?;
        writer.write_u8(0)?;

        write_bool(writer, false)?; // combat_book

        // Lantern night
        writer.write_i32::<LittleEndian>(0)?;
        write_bool(writer, false)?;
        write_bool(writer, false)?;
        write_bool(writer, false)?;

        // Treetops
        writer.write_i32::<LittleEndian>(0)?;

        write_bool(writer, false)?; // halloween today
        write_bool(writer, false)?; // xmas today

        // Ore tiers
        writer.write_i32::<LittleEndian>(self.copper_tier_ore)?;
        writer.write_i32::<LittleEndian>(self.iron_tier_ore)?;
        writer.write_i32::<LittleEndian>(self.silver_tier_ore)?;
        writer.write_i32::<LittleEndian>(self.gold_tier_ore)?;

        // Town pets
        write_bool(writer, false)?;
        write_bool(writer, false)?;
        write_bool(writer, false)?;

        write_bool(writer, self.downed_empress_of_light)?;
        write_bool(writer, self.downed_queen_slime)?;
        write_bool(writer, self.downed_deerclops)?;

        Ok(())
    }
}
