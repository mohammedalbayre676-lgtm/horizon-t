//! Terraria .wld format parser, serializer, and RLE decompressor for Terraria v315 (1.4+).

pub mod binary;
pub mod chests;
pub mod entities;
pub mod header;
pub mod safe_save;
pub mod signs;
pub mod tiles;

use std::fs::File;
use std::io::{BufReader, BufWriter, Cursor, Read, Seek, SeekFrom, Write};
use std::path::Path;
use byteorder::{LittleEndian, WriteBytesExt};
use thiserror::Error;

pub use chests::{Chest, ChestItem};
pub use entities::{TileEntity, TileEntityData};
pub use header::{FileFormatHeader, WorldHeader, CURRENT_WORLD_VERSION, FILE_TYPE_WORLD, RELOGIC_MAGIC};
pub use safe_save::{SafeSaveError, SafeWorldSaver};
pub use signs::Sign;
pub use tiles::{read_tiles, write_tiles};

use terraria_world::prelude::WorldMap;

#[derive(Error, Debug)]
pub enum WorldFormatError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid magic header bytes (expected 'relogic')")]
    InvalidMagic,
    #[error("Invalid file type: expected 2 (world), got {0}")]
    InvalidFileType(u8),
    #[error("Unsupported world version: {0}")]
    UnsupportedVersion(u32),
    #[error("Corrupt tile stream at ({x}, {y})")]
    CorruptTileData { x: i32, y: i32 },
    #[error("Section pointer index {0} out of bounds: offset {1}")]
    InvalidSectionPointer(usize, i32),
}

/// In-memory representation of a parsed Terraria world container.
pub struct TerrariaWorld {
    pub header: WorldHeader,
    pub map: WorldMap,
    pub chests: Vec<Chest>,
    pub signs: Vec<Sign>,
    pub entities: Vec<TileEntity>,
}

/// World save/load manager.
pub struct WorldStorage;

impl WorldStorage {
    /// Loads a Terraria .wld file into a WorldMap and WorldHeader.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<(WorldHeader, WorldMap), WorldFormatError> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let world = Self::load_full_seekable(&mut reader)?;
        Ok((world.header, world.map))
    }

    /// Deserializes a world from any byte reader.
    pub fn load<R: Read>(reader: &mut R) -> Result<(WorldHeader, WorldMap), WorldFormatError> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        let mut cursor = Cursor::new(buf);
        let world = Self::load_full_seekable(&mut cursor)?;
        Ok((world.header, world.map))
    }

    /// Loads a complete TerrariaWorld container from a file.
    pub fn load_full_from_file<P: AsRef<Path>>(path: P) -> Result<TerrariaWorld, WorldFormatError> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        Self::load_full_seekable(&mut reader)
    }

    /// Deserializes a complete TerrariaWorld from a seekable reader using section pointers.
    pub fn load_full_seekable<R: Read + Seek>(reader: &mut R) -> Result<TerrariaWorld, WorldFormatError> {
        // 1. Read container header and pointer table
        let format_header = FileFormatHeader::read(reader)?;

        // 2. Read Section 1 (World Metadata) - Pointer[0] in vanilla Terraria
        if let Some(&sec1_pos) = format_header.section_pointers.get(0) {
            if sec1_pos > 0 {
                reader.seek(SeekFrom::Start(sec1_pos as u64))?;
            }
        }
        let header = WorldHeader::read_section_1(reader, &format_header)?;

        // 3. Allocate WorldMap
        let map = WorldMap::new(header.max_tiles_x as usize, header.max_tiles_y as usize);

        // 4. Read Section 2 (Tiles) - Pointer[1] in vanilla Terraria
        if let Some(&sec2_pos) = format_header.section_pointers.get(1) {
            if sec2_pos > 0 {
                reader.seek(SeekFrom::Start(sec2_pos as u64))?;
            }
        }
        read_tiles(
            reader,
            &map,
            header.max_tiles_x as usize,
            header.max_tiles_y as usize,
            &header.tile_frame_important,
        )?;

        // 5. Read Section 3 (Chests) - Pointer[2] in vanilla Terraria
        let chests = if let Some(&sec3_pos) = format_header.section_pointers.get(2) {
            if sec3_pos > 0 {
                reader.seek(SeekFrom::Start(sec3_pos as u64))?;
                chests::read_chests(reader, header.version)?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // 6. Read Section 4 (Signs) - Pointer[3] in vanilla Terraria
        let signs = if let Some(&sec4_pos) = format_header.section_pointers.get(3) {
            if sec4_pos > 0 {
                reader.seek(SeekFrom::Start(sec4_pos as u64))?;
                signs::read_signs(reader)?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // 7. Read Section 6 (Tile Entities) - Pointer[5] in vanilla Terraria (Pointer[4] is NPCs)
        let entities = if let Some(&sec6_pos) = format_header.section_pointers.get(5) {
            if sec6_pos > 0 {
                reader.seek(SeekFrom::Start(sec6_pos as u64))?;
                entities::read_tile_entities(reader, header.version)?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        Ok(TerrariaWorld {
            header,
            map,
            chests,
            signs,
            entities,
        })
    }

    /// Saves a WorldMap and WorldHeader to a file.
    pub fn save_to_file<P: AsRef<Path>>(
        path: P,
        header: &WorldHeader,
        world: &WorldMap,
    ) -> Result<(), WorldFormatError> {
        let full = TerrariaWorld {
            header: header.clone(),
            map: WorldMap::new(world.width_tiles, world.height_tiles),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
        };
        // Copy tiles
        for x in 0..world.width_tiles as i32 {
            for y in 0..world.height_tiles as i32 {
                let pos = terraria_core::prelude::TilePos::new(x, y);
                if let Some(t) = world.get_tile(pos) {
                    full.map.set_tile(pos, t);
                }
            }
        }
        Self::save_full_to_file(path, &full)
    }

    /// Serializes a world to any byte writer.
    pub fn save<W: Write>(
        writer: &mut W,
        header: &WorldHeader,
        world: &WorldMap,
    ) -> Result<(), WorldFormatError> {
        let mut buf = Vec::new();
        let mut cursor = Cursor::new(&mut buf);
        let full = TerrariaWorld {
            header: header.clone(),
            map: WorldMap::new(world.width_tiles, world.height_tiles),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
        };
        for x in 0..world.width_tiles as i32 {
            for y in 0..world.height_tiles as i32 {
                let pos = terraria_core::prelude::TilePos::new(x, y);
                if let Some(t) = world.get_tile(pos) {
                    full.map.set_tile(pos, t);
                }
            }
        }
        Self::save_full_seekable(&mut cursor, &full)?;
        writer.write_all(&buf)?;
        Ok(())
    }

    /// Saves a complete TerrariaWorld to a file.
    pub fn save_full_to_file<P: AsRef<Path>>(
        path: P,
        world_data: &TerrariaWorld,
    ) -> Result<(), WorldFormatError> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        Self::save_full_seekable(&mut writer, world_data)
    }

    /// Serializes a complete TerrariaWorld to a seekable writer, writing section pointers accurately.
    pub fn save_full_seekable<W: Write + Seek>(
        writer: &mut W,
        world_data: &TerrariaWorld,
    ) -> Result<(), WorldFormatError> {
        let mut pointers = vec![0i32; 11];

        // 1. Placeholder FileFormatHeader
        let format_header = FileFormatHeader {
            version: world_data.header.version as i32,
            magic: world_data.header.magic,
            file_type: world_data.header.file_type,
            revision: world_data.header.revision,
            is_favorite: world_data.header.is_favorite,
            section_pointers: pointers.clone(),
            tile_frame_important: world_data.header.tile_frame_important.clone(),
        };
        format_header.write(writer)?;

        // 2. Section 1 (World Metadata) - Pointer[0]
        pointers[0] = writer.stream_position()? as i32;
        world_data.header.write_section_1(writer)?;

        // 3. Section 2 (Tiles) - Pointer[1]
        pointers[1] = writer.stream_position()? as i32;
        write_tiles(
            writer,
            &world_data.map,
            world_data.header.max_tiles_x as usize,
            world_data.header.max_tiles_y as usize,
            &world_data.header.tile_frame_important,
        )?;

        // 4. Section 3 (Chests) - Pointer[2]
        pointers[2] = writer.stream_position()? as i32;
        chests::write_chests(writer, &world_data.chests, world_data.header.version)?;

        // 5. Section 4 (Signs) - Pointer[3]
        pointers[3] = writer.stream_position()? as i32;
        signs::write_signs(writer, &world_data.signs)?;

        // 6. Section 5 (NPCs placeholder) - Pointer[4]
        pointers[4] = writer.stream_position()? as i32;
        // 0 shimmered NPCs
        writer.write_i32::<LittleEndian>(0)?;
        // End of town NPCs (false boolean)
        writer.write_all(&[0u8])?;
        // End of persistent NPCs (false boolean)
        writer.write_all(&[0u8])?;

        // 7. Section 6 (Tile Entities) - Pointer[5]
        pointers[5] = writer.stream_position()? as i32;
        entities::write_tile_entities(writer, &world_data.entities, world_data.header.version)?;

        // 8. Sections 7-10 placeholders
        pointers[6] = writer.stream_position()? as i32;
        writer.write_i32::<LittleEndian>(0)?; // Pressure plates

        pointers[7] = writer.stream_position()? as i32;
        writer.write_i32::<LittleEndian>(0)?; // Town manager

        pointers[8] = writer.stream_position()? as i32;
        writer.write_i32::<LittleEndian>(0)?; // Bestiary kills
        writer.write_i32::<LittleEndian>(0)?; // Bestiary sights
        writer.write_i32::<LittleEndian>(0)?; // Bestiary chats

        pointers[9] = writer.stream_position()? as i32;
        writer.write_all(&[0u8])?; // Creative powers end

        pointers[10] = writer.stream_position()? as i32;

        // 9. Footer
        writer.write_all(&[1u8])?; // Verification flag
        crate::binary::write_string(writer, &world_data.header.world_name)?;
        writer.write_i32::<LittleEndian>(world_data.header.world_id)?;

        let end_pos = writer.stream_position()?;

        // Seek back to rewrite section pointers
        // Offset to section pointer table: 4 (version) + 7 (magic) + 1 (file_type) + 4 (revision) + 8 (flags) = 24 bytes
        writer.seek(SeekFrom::Start(24))?;
        writer.write_i16::<LittleEndian>(pointers.len() as i16)?;
        for &ptr in &pointers {
            writer.write_i32::<LittleEndian>(ptr)?;
        }

        // Return to end of stream
        writer.seek(SeekFrom::Start(end_pos))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{LiquidType, SlopeType, TileId, TilePos, WallId};
    use terraria_world::prelude::Tile;

    #[test]
    fn test_magic_validation_failure() {
        let mut bad_magic = Vec::new();
        bad_magic.write_i32::<LittleEndian>(315).unwrap();
        bad_magic.write_all(b"notreal").unwrap(); // bad magic
        bad_magic.write_u8(2).unwrap();

        let mut cursor = Cursor::new(bad_magic);
        let result = FileFormatHeader::read(&mut cursor);
        assert!(matches!(result, Err(WorldFormatError::InvalidMagic)));
    }

    #[test]
    fn test_file_type_validation_failure() {
        let mut bad_type = Vec::new();
        bad_type.write_i32::<LittleEndian>(315).unwrap();
        bad_type.write_all(RELOGIC_MAGIC).unwrap();
        bad_type.write_u8(1).unwrap(); // 1 = player, not world (2)

        let mut cursor = Cursor::new(bad_type);
        let result = FileFormatHeader::read(&mut cursor);
        assert!(matches!(result, Err(WorldFormatError::InvalidFileType(1))));
    }

    #[test]
    fn test_unsupported_version_failure() {
        let mut old_version = Vec::new();
        old_version.write_i32::<LittleEndian>(100).unwrap(); // < 135

        let mut cursor = Cursor::new(old_version);
        let result = FileFormatHeader::read(&mut cursor);
        assert!(matches!(result, Err(WorldFormatError::UnsupportedVersion(100))));
    }

    #[test]
    fn test_file_format_header_roundtrip() {
        let mut original = FileFormatHeader::default();
        original.revision = 42;
        original.is_favorite = true;
        original.section_pointers = vec![24, 100, 200, 300, 400, 500, 600, 700, 800, 900, 1000];
        original.tile_frame_important[4] = true; // Torch
        original.tile_frame_important[21] = true; // Chest

        let mut buf = Vec::new();
        original.write(&mut buf).unwrap();

        let mut cursor = Cursor::new(buf);
        let loaded = FileFormatHeader::read(&mut cursor).unwrap();

        assert_eq!(original.version, loaded.version);
        assert_eq!(original.revision, loaded.revision);
        assert_eq!(original.is_favorite, loaded.is_favorite);
        assert_eq!(original.section_pointers, loaded.section_pointers);
        assert_eq!(original.tile_frame_important[4], true);
        assert_eq!(original.tile_frame_important[21], true);
        assert_eq!(original.tile_frame_important[0], false);
    }

    #[test]
    fn test_world_header_metadata_roundtrip() {
        let mut header = WorldHeader::default();
        header.world_name = "Horizon-T Test World".to_string();
        header.world_seed = "clean-room-seed".to_string();
        header.world_id = 98765;
        header.game_mode = 2; // Master Mode
        header.drunk_world = true;
        header.zenith_world = true;
        header.downed_boss_1 = true;
        header.downed_moonlord = true;
        header.hard_mode = true;
        header.surface_layer = 400.0;
        header.rock_layer = 650.0;
        header.spawn_tile = TilePos::new(1234, 450);

        let format = FileFormatHeader {
            version: header.version as i32,
            magic: header.magic,
            file_type: header.file_type,
            revision: header.revision,
            is_favorite: header.is_favorite,
            section_pointers: header.section_pointers.clone(),
            tile_frame_important: header.tile_frame_important.clone(),
        };

        let mut buf = Vec::new();
        header.write_section_1(&mut buf).unwrap();

        let mut cursor = Cursor::new(buf);
        let loaded = WorldHeader::read_section_1(&mut cursor, &format).unwrap();

        assert_eq!(loaded.world_name, "Horizon-T Test World");
        assert_eq!(loaded.world_seed, "clean-room-seed");
        assert_eq!(loaded.world_id, 98765);
        assert_eq!(loaded.game_mode, 2);
        assert!(loaded.drunk_world);
        assert!(loaded.zenith_world);
        assert!(loaded.downed_boss_1);
        assert!(loaded.downed_moonlord);
        assert!(loaded.hard_mode);
        assert_eq!(loaded.spawn_tile, TilePos::new(1234, 450));
        assert_eq!(loaded.surface_layer, 400.0);
        assert_eq!(loaded.rock_layer, 650.0);
    }

    #[test]
    fn test_rle_tile_decompression_and_compression() {
        let width = 64;
        let height = 64;
        let map = WorldMap::new(width, height);

        let mut tile_frame_important = vec![false; 700];
        tile_frame_important[21] = true; // Chest is frame important

        // Set up distinct tiles across the map
        let mut t1 = Tile::EMPTY;
        t1.set_active(true);
        t1.set_type(TileId(1)); // Stone
        t1.set_wall(WallId(4)); // Wood wall
        t1.set_slope(SlopeType::HalfBrick);
        t1.set_wire_red(true);

        let mut t2 = Tile::EMPTY;
        t2.set_active(true);
        t2.set_type(TileId(21)); // Chest
        t2.frame_x = 36;
        t2.frame_y = 0;
        t2.tile_color = 5;

        let mut t3 = Tile::EMPTY;
        t3.set_liquid(LiquidType::Honey, 200);

        let mut t4 = Tile::EMPTY;
        t4.set_liquid(LiquidType::Shimmer, 255);

        // Fill column 0 with t1
        for y in 0..height as i32 {
            map.set_tile(TilePos::new(0, y), t1);
        }
        // Fill column 1 with chest at top, air in middle, honey at bottom
        map.set_tile(TilePos::new(1, 0), t2);
        for y in 1..40 {
            map.set_tile(TilePos::new(1, y), Tile::EMPTY);
        }
        for y in 40..height as i32 {
            map.set_tile(TilePos::new(1, y), t3);
        }
        // Place shimmer in column 2
        map.set_tile(TilePos::new(2, 10), t4);

        // Serialize to RLE stream
        let mut stream = Vec::new();
        write_tiles(&mut stream, &map, width, height, &tile_frame_important).unwrap();

        // Decompress back into a fresh WorldMap
        let fresh_map = WorldMap::new(width, height);
        let mut cursor = Cursor::new(stream);
        read_tiles(&mut cursor, &fresh_map, width, height, &tile_frame_important).unwrap();

        // Verify column 0 (Stone with HalfBrick & Red wire)
        for y in 0..height as i32 {
            let tile = fresh_map.get_tile(TilePos::new(0, y)).unwrap();
            assert!(tile.is_active());
            assert_eq!(tile.tile_type(), TileId(1));
            assert_eq!(tile.wall_type(), WallId(4));
            assert_eq!(tile.slope(), SlopeType::HalfBrick);
            assert!(tile.has_wire_red());
        }

        // Verify column 1
        let chest_tile = fresh_map.get_tile(TilePos::new(1, 0)).unwrap();
        assert!(chest_tile.is_active());
        assert_eq!(chest_tile.tile_type(), TileId(21));
        assert_eq!(chest_tile.frame_x, 36);
        assert_eq!(chest_tile.frame_y, 0);
        assert_eq!(chest_tile.tile_color, 5);

        let empty_tile = fresh_map.get_tile(TilePos::new(1, 20)).unwrap();
        assert!(!empty_tile.is_active());

        let honey_tile = fresh_map.get_tile(TilePos::new(1, 50)).unwrap();
        assert_eq!(honey_tile.liquid(), (LiquidType::Honey, 200));

        // Verify column 2 shimmer
        let shimmer_tile = fresh_map.get_tile(TilePos::new(2, 10)).unwrap();
        assert_eq!(shimmer_tile.liquid(), (LiquidType::Shimmer, 255));
    }

    #[test]
    fn test_chest_section_roundtrip() {
        let mut chest = Chest::new(100, 200, "Golden Vault".to_string());
        chest.items[0] = ChestItem {
            id: terraria_core::prelude::ItemId::IRON_PICKAXE,
            stack: 1,
            prefix: 4,
        };
        chest.items[1] = ChestItem {
            id: terraria_core::prelude::ItemId::TORCH,
            stack: 99,
            prefix: 0,
        };

        let chests = vec![chest];
        let mut buf = Vec::new();
        chests::write_chests(&mut buf, &chests, CURRENT_WORLD_VERSION).unwrap();

        let mut cursor = Cursor::new(buf);
        let loaded = chests::read_chests(&mut cursor, CURRENT_WORLD_VERSION).unwrap();

        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].x, 100);
        assert_eq!(loaded[0].y, 200);
        assert_eq!(loaded[0].name, "Golden Vault");
        assert_eq!(loaded[0].items[0].id, terraria_core::prelude::ItemId::IRON_PICKAXE);
        assert_eq!(loaded[0].items[0].stack, 1);
        assert_eq!(loaded[0].items[0].prefix, 4);
        assert_eq!(loaded[0].items[1].id, terraria_core::prelude::ItemId::TORCH);
        assert_eq!(loaded[0].items[1].stack, 99);
    }

    #[test]
    fn test_sign_section_roundtrip() {
        let signs = vec![
            Sign::new(50, 60, "Danger: Falling Rocks!".to_string()),
            Sign::new(150, 160, "Welcome to Horizon-T".to_string()),
        ];

        let mut buf = Vec::new();
        signs::write_signs(&mut buf, &signs).unwrap();

        let mut cursor = Cursor::new(buf);
        let loaded = signs::read_signs(&mut cursor).unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].text, "Danger: Falling Rocks!");
        assert_eq!(loaded[0].x, 50);
        assert_eq!(loaded[0].y, 60);
        assert_eq!(loaded[1].text, "Welcome to Horizon-T");
    }

    #[test]
    fn test_tile_entity_roundtrip() {
        let entities = vec![
            TileEntity {
                type_id: entities::TE_TRAINING_DUMMY,
                id: 1,
                x: 10,
                y: 20,
                data: TileEntityData::TrainingDummy { npc: -1 },
            },
            TileEntity {
                type_id: entities::TE_ITEM_FRAME,
                id: 2,
                x: 30,
                y: 40,
                data: TileEntityData::ItemFrame {
                    item_id: 1,
                    prefix: 0,
                    stack: 1,
                },
            },
            TileEntity {
                type_id: entities::TE_TELEPORTATION_PYLON,
                id: 3,
                x: 50,
                y: 60,
                data: TileEntityData::TeleportationPylon,
            },
        ];

        let mut buf = Vec::new();
        entities::write_tile_entities(&mut buf, &entities, CURRENT_WORLD_VERSION).unwrap();

        let mut cursor = Cursor::new(buf);
        let loaded = entities::read_tile_entities(&mut cursor, CURRENT_WORLD_VERSION).unwrap();

        assert_eq!(loaded.len(), 3);
        assert_eq!(loaded[0].type_id, entities::TE_TRAINING_DUMMY);
        assert_eq!(loaded[0].id, 1);
        assert_eq!(loaded[1].type_id, entities::TE_ITEM_FRAME);
        assert_eq!(loaded[2].type_id, entities::TE_TELEPORTATION_PYLON);
    }

    #[test]
    fn test_full_synthetic_world_roundtrip() {
        let mut header = WorldHeader::default();
        header.world_name = "Synthetic Test World".to_string();
        header.max_tiles_x = 64;
        header.max_tiles_y = 64;
        header.spawn_tile = TilePos::new(32, 20);

        let map = WorldMap::new(64, 64);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.set_type(TileId(2)); // Dirt
        map.set_tile(TilePos::new(32, 20), tile);

        let chest = Chest::new(32, 21, "Spawn Chest".to_string());
        let sign = Sign::new(32, 19, "Spawn Point".to_string());
        let pylon = TileEntity {
            type_id: entities::TE_TELEPORTATION_PYLON,
            id: 100,
            x: 32,
            y: 18,
            data: TileEntityData::TeleportationPylon,
        };

        let world = TerrariaWorld {
            header,
            map,
            chests: vec![chest],
            signs: vec![sign],
            entities: vec![pylon],
        };

        let mut stream = Vec::new();
        let mut cursor = Cursor::new(&mut stream);
        WorldStorage::save_full_seekable(&mut cursor, &world).unwrap();

        cursor.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut cursor).unwrap();

        assert_eq!(loaded.header.world_name, "Synthetic Test World");
        assert_eq!(loaded.header.max_tiles_x, 64);
        assert_eq!(loaded.header.max_tiles_y, 64);
        assert_eq!(loaded.chests.len(), 1);
        assert_eq!(loaded.chests[0].name, "Spawn Chest");
        assert_eq!(loaded.signs.len(), 1);
        assert_eq!(loaded.signs[0].text, "Spawn Point");
        assert_eq!(loaded.entities.len(), 1);
        assert_eq!(loaded.entities[0].type_id, entities::TE_TELEPORTATION_PYLON);

        let t = loaded.map.get_tile(TilePos::new(32, 20)).unwrap();
        assert!(t.is_active());
        assert_eq!(t.tile_type(), TileId(2));
    }
}
