//! Terraria .wld file header metadata, section table, and definitions.

use crate::preservation::{PreservedHeader, PreservedNpcs, RecordingReader};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
    // This default is for newly constructed runtime worlds. Loaded files retain
    // their own bitmap verbatim. Cover the implemented framing table through 752.
    (0..753)
        .map(terraria_world::tile_framing::is_frame_important)
        .collect()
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
    pub downed_tower_solar: bool,
    pub downed_tower_vortex: bool,
    pub downed_tower_nebula: bool,
    pub downed_tower_stardust: bool,
    pub tower_active_solar: bool,
    pub tower_active_vortex: bool,
    pub tower_active_nebula: bool,
    pub tower_active_stardust: bool,
    pub lunar_apocalypse_is_up: bool,
    pub downed_empress_of_light: bool,
    pub downed_queen_slime: bool,
    pub downed_deerclops: bool,
    pub hard_mode: bool,

    // Rescued NPCs and world progression
    pub saved_goblin: bool,
    pub saved_wizard: bool,
    pub saved_mech: bool,
    #[serde(default)]
    pub saved_angler: bool,
    #[serde(default)]
    pub angler_quest: i32,
    #[serde(default)]
    pub angler_who_finished_today: Vec<String>,
    pub downed_goblins: bool,
    pub downed_clown: bool,
    pub downed_frost: bool,
    pub downed_pirates: bool,
    pub shadow_orb_smashed: bool,
    pub spawn_meteor: bool,
    pub shadow_orb_count: u8,
    pub altar_count: i32,
    pub after_party: bool,
    pub invasion_delay: i32,
    pub invasion_size: i32,
    pub invasion_type: i32,
    pub invasion_x: f64,
    pub invasion_size_start: i32,
    pub slime_rain_time: f64,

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
    #[serde(skip)]
    pub preserved_header: Option<PreservedHeader>,
    #[serde(skip)]
    pub preserved_sections: BTreeMap<usize, Vec<u8>>,
    #[serde(skip)]
    pub preserved_npcs: PreservedNpcs,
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
            downed_tower_solar: false,
            downed_tower_vortex: false,
            downed_tower_nebula: false,
            downed_tower_stardust: false,
            tower_active_solar: false,
            tower_active_vortex: false,
            tower_active_nebula: false,
            tower_active_stardust: false,
            lunar_apocalypse_is_up: false,
            downed_empress_of_light: false,
            downed_queen_slime: false,
            downed_deerclops: false,
            hard_mode: false,
            saved_goblin: false,
            saved_wizard: false,
            saved_mech: false,
            saved_angler: false,
            angler_quest: 0,
            angler_who_finished_today: Vec::new(),
            downed_goblins: false,
            downed_clown: false,
            downed_frost: false,
            downed_pirates: false,
            shadow_orb_smashed: false,
            spawn_meteor: false,
            shadow_orb_count: 0,
            altar_count: 0,
            after_party: false,
            invasion_delay: 0,
            invasion_size: 0,
            invasion_type: 0,
            invasion_x: 0.0,
            invasion_size_start: 0,
            slime_rain_time: 0.0,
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
            preserved_header: None,
            preserved_sections: BTreeMap::new(),
            preserved_npcs: PreservedNpcs::default(),
        }
    }
}

impl WorldHeader {
    /// Reads Section 1 (World Metadata) using parameters from the decoded container format header.
    pub fn read_section_1<R: Read>(
        reader: &mut R,
        format: &FileFormatHeader,
    ) -> Result<Self, WorldFormatError> {
        let mut recording = RecordingReader {
            inner: reader,
            bytes: Vec::new(),
        };
        let reader = &mut recording;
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
        let tail_start = reader.bytes.len();
        let mut offsets = BTreeMap::new();
        macro_rules! tracked {
            ($field:ident, $value:expr) => {{
                offsets.insert(
                    stringify!($field).to_string(),
                    reader.bytes.len() - tail_start,
                );
                $value?
            }};
        }

        // Invasion delay, size, type, x (skip/read)
        let after_party = if v >= 257 {
            tracked!(after_party, read_bool(reader))
        } else {
            false
        };
        let invasion_delay = tracked!(invasion_delay, reader.read_i32::<LittleEndian>());
        let invasion_size = tracked!(invasion_size, reader.read_i32::<LittleEndian>());
        let invasion_type = tracked!(invasion_type, reader.read_i32::<LittleEndian>());
        let invasion_x = tracked!(invasion_x, reader.read_f64::<LittleEndian>());
        let slime_rain_time = if v >= 118 {
            tracked!(slime_rain_time, reader.read_f64::<LittleEndian>())
        } else {
            0.0
        };
        let _sundial_cooldown = if v >= 113 { reader.read_u8()? } else { 0 };

        let raining = tracked!(raining, read_bool(reader));
        let rain_time = tracked!(rain_time, reader.read_i32::<LittleEndian>());
        let max_rain = tracked!(max_rain, reader.read_f32::<LittleEndian>());

        let cobalt_tier_ore = tracked!(cobalt_tier_ore, reader.read_i32::<LittleEndian>());
        let mythril_tier_ore = tracked!(mythril_tier_ore, reader.read_i32::<LittleEndian>());
        let adamantite_tier_ore = tracked!(adamantite_tier_ore, reader.read_i32::<LittleEndian>());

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
        let mut downed_tower_solar = false;
        let mut downed_tower_vortex = false;
        let mut downed_tower_nebula = false;
        let mut downed_tower_stardust = false;
        let mut tower_active_solar = false;
        let mut tower_active_vortex = false;
        let mut tower_active_nebula = false;
        let mut tower_active_stardust = false;
        let mut lunar_apocalypse_is_up = false;
        let mut downed_empress_of_light = false;
        let mut downed_queen_slime = false;
        let mut downed_deerclops = false;
        let mut copper_tier_ore = 7;
        let mut iron_tier_ore = 6;
        let mut silver_tier_ore = 9;
        let mut gold_tier_ore = 8;

        let mut angler_who_finished_today = Vec::new();
        let mut saved_angler = false;
        let mut angler_quest = 0;
        let mut angler_finished_span = None;
        if v >= 95 {
            let span_start = reader.bytes.len() - tail_start;
            let angler_finished_count = reader.read_i32::<LittleEndian>()?;
            for _ in 0..angler_finished_count {
                angler_who_finished_today.push(read_string(reader)?);
            }
            let span_end = reader.bytes.len() - tail_start;
            angler_finished_span = Some((span_start, span_end));
        }
        if v >= 99 {
            saved_angler = tracked!(saved_angler, read_bool(reader));
        }
        if v >= 101 {
            angler_quest = tracked!(angler_quest, reader.read_i32::<LittleEndian>());
        }
        if v >= 104 {
            let _ = read_bool(reader)?;
        } // saved_stylist
        if v >= 129 {
            let _ = read_bool(reader)?;
        } // saved_tax_collector
        if v >= 201 {
            let _ = read_bool(reader)?;
        } // saved_golfer
        let invasion_size_start = if v >= 107 {
            tracked!(invasion_size_start, reader.read_i32::<LittleEndian>())
        } else {
            0
        };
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
            downed_fishron = tracked!(downed_fishron, read_bool(reader));
            let _downed_martians = read_bool(reader)?;
            downed_cultist = tracked!(downed_cultist, read_bool(reader));
            downed_moonlord = tracked!(downed_moonlord, read_bool(reader));
            let _downed_halloween_king = read_bool(reader)?;
            let _downed_halloween_tree = read_bool(reader)?;
            let _downed_christmas_ice_queen = read_bool(reader)?;
            let _downed_christmas_santank = read_bool(reader)?;
            let _downed_christmas_tree = read_bool(reader)?;
        }

        if v >= 140 {
            downed_tower_solar = tracked!(downed_tower_solar, read_bool(reader));
            downed_tower_vortex = tracked!(downed_tower_vortex, read_bool(reader));
            downed_tower_nebula = tracked!(downed_tower_nebula, read_bool(reader));
            downed_tower_stardust = tracked!(downed_tower_stardust, read_bool(reader));
            tower_active_solar = tracked!(tower_active_solar, read_bool(reader));
            tower_active_vortex = tracked!(tower_active_vortex, read_bool(reader));
            tower_active_nebula = tracked!(tower_active_nebula, read_bool(reader));
            tower_active_stardust = tracked!(tower_active_stardust, read_bool(reader));
            lunar_apocalypse_is_up = tracked!(lunar_apocalypse_is_up, read_bool(reader));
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
            copper_tier_ore = tracked!(copper_tier_ore, reader.read_i32::<LittleEndian>());
            iron_tier_ore = tracked!(iron_tier_ore, reader.read_i32::<LittleEndian>());
            silver_tier_ore = tracked!(silver_tier_ore, reader.read_i32::<LittleEndian>());
            gold_tier_ore = tracked!(gold_tier_ore, reader.read_i32::<LittleEndian>());
        }

        if v >= 217 {
            let _ = read_bool(reader)?; // bought_cat
            let _ = read_bool(reader)?; // bought_dog
            let _ = read_bool(reader)?; // bought_bunny
        }

        if v >= 223 {
            downed_empress_of_light = tracked!(downed_empress_of_light, read_bool(reader));
            downed_queen_slime = tracked!(downed_queen_slime, read_bool(reader));
        }

        if v >= 240 {
            downed_deerclops = tracked!(downed_deerclops, read_bool(reader));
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
            downed_tower_solar,
            downed_tower_vortex,
            downed_tower_nebula,
            downed_tower_stardust,
            tower_active_solar,
            tower_active_vortex,
            tower_active_nebula,
            tower_active_stardust,
            lunar_apocalypse_is_up,
            downed_empress_of_light,
            downed_queen_slime,
            downed_deerclops,
            hard_mode,
            saved_goblin,
            saved_wizard,
            saved_mech,
            saved_angler,
            angler_quest,
            angler_who_finished_today,
            downed_goblins,
            downed_clown,
            downed_frost,
            downed_pirates,
            shadow_orb_smashed,
            spawn_meteor,
            shadow_orb_count,
            altar_count,
            after_party,
            invasion_delay,
            invasion_size,
            invasion_type,
            invasion_x,
            invasion_size_start,
            slime_rain_time,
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
            preserved_header: Some(PreservedHeader {
                version: v as u32,
                tail: reader.bytes[tail_start..].to_vec(),
                offsets,
                angler_finished_span,
            }),
            preserved_sections: BTreeMap::new(),
            preserved_npcs: PreservedNpcs::default(),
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
        if self.version >= 302 {
            write_bool(writer, self.skyblock_world)?;
        }

        writer.write_i64::<LittleEndian>(self.creation_time)?;
        if self.version >= 284 {
            writer.write_i64::<LittleEndian>(self.last_played)?;
        }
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

        if let Some(preserved) = &self.preserved_header {
            return preserved.write(self, writer);
        }

        // Invasions
        write_bool(writer, self.after_party)?;
        writer.write_i32::<LittleEndian>(self.invasion_delay)?;
        writer.write_i32::<LittleEndian>(self.invasion_size)?;
        writer.write_i32::<LittleEndian>(self.invasion_type)?;
        writer.write_f64::<LittleEndian>(self.invasion_x)?;
        writer.write_f64::<LittleEndian>(self.slime_rain_time)?;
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
        writer.write_i32::<LittleEndian>(self.angler_who_finished_today.len() as i32)?;
        for name in &self.angler_who_finished_today {
            write_string(writer, name)?;
        }
        write_bool(writer, self.saved_angler)?;
        writer.write_i32::<LittleEndian>(self.angler_quest)?;
        write_bool(writer, false)?; // saved_stylist
        write_bool(writer, false)?; // saved_tax_collector
        write_bool(writer, false)?; // saved_golfer
        writer.write_i32::<LittleEndian>(self.invasion_size_start)?;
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
        write_bool(writer, self.downed_tower_solar)?;
        write_bool(writer, self.downed_tower_vortex)?;
        write_bool(writer, self.downed_tower_nebula)?;
        write_bool(writer, self.downed_tower_stardust)?;
        write_bool(writer, self.tower_active_solar)?;
        write_bool(writer, self.tower_active_vortex)?;
        write_bool(writer, self.tower_active_nebula)?;
        write_bool(writer, self.tower_active_stardust)?;
        write_bool(writer, self.lunar_apocalypse_is_up)?;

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
