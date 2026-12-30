//! Terraria .wld format parser, serializer, and RLE decompressor for Terraria v315 (1.4+).

pub mod binary;
pub mod chests;
pub mod creative;
pub mod entities;
pub mod header;
pub mod preservation;
pub mod safe_save;
pub mod signs;
pub mod tiles;

use crate::binary::{read_bool, read_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Cursor, Read, Seek, SeekFrom, Write};
use std::path::Path;
use thiserror::Error;

pub use chests::{Chest, ChestItem};
pub use entities::{TileEntity, TileEntityData};
pub use header::{
    FileFormatHeader, WorldHeader, CURRENT_WORLD_VERSION, FILE_TYPE_WORLD, RELOGIC_MAGIC,
};
pub use safe_save::{SafeSaveError, SafeWorldSaver, WorldSessionLock};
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

/// Record of a town NPC stored in Section 5 of the world save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TownNpcRecord {
    pub npc_type: i32,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub homeless: bool,
    pub home_x: i32,
    pub home_y: i32,
}

/// Record of an NPC room assignment stored in Section 8 (Town Manager).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomRecord {
    pub npc_type: i32,
    pub home_x: i32,
    pub home_y: i32,
}

/// In-memory representation of a parsed Terraria world container.
pub struct TerrariaWorld {
    pub header: WorldHeader,
    pub map: WorldMap,
    pub chests: Vec<Chest>,
    pub signs: Vec<Sign>,
    pub entities: Vec<TileEntity>,
    pub town_npcs: Vec<TownNpcRecord>,
    pub rooms: Vec<RoomRecord>,
}

/// World save/load manager.
pub struct WorldStorage;

impl WorldStorage {
    /// Loads a Terraria .wld file into a WorldMap and WorldHeader.
    pub fn load_from_file<P: AsRef<Path>>(
        path: P,
    ) -> Result<(WorldHeader, WorldMap), WorldFormatError> {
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

    /// Load world metadata for selection without decoding its tile map.
    pub fn load_header_from_file(path: &Path) -> Result<WorldHeader, WorldFormatError> {
        let mut reader = BufReader::new(File::open(path)?);
        let format = FileFormatHeader::read(&mut reader)?;
        Self::load_world_header(&mut reader, &format)
    }

    fn load_world_header<R: Read + Seek>(
        reader: &mut R,
        format: &FileFormatHeader,
    ) -> Result<WorldHeader, WorldFormatError> {
        let bytes = read_section_bytes(reader, format, 0)?;
        let mut header_reader = Cursor::new(&bytes);
        let mut header = WorldHeader::read_section_1(&mut header_reader, format)?;
        if let Some(preserved) = &mut header.preserved_header {
            preserved
                .tail
                .extend_from_slice(&bytes[header_reader.position() as usize..]);
        }
        Ok(header)
    }

    /// Deserializes a complete TerrariaWorld from a seekable reader using section pointers.
    pub fn load_full_seekable<R: Read + Seek>(
        reader: &mut R,
    ) -> Result<TerrariaWorld, WorldFormatError> {
        // 1. Read container header and pointer table
        let format_header = FileFormatHeader::read(reader)?;

        let mut header = Self::load_world_header(reader, &format_header)?;
        for section in [6, 8, 9] {
            header.preserved_sections.insert(
                section,
                read_section_bytes(reader, &format_header, section)?,
            );
        }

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

        // 7. Read Section 5 (NPCs) - Pointer[4]
        let town_npcs = if let Some(&sec5_pos) = format_header.section_pointers.get(4) {
            if sec5_pos > 0 {
                reader.seek(SeekFrom::Start(sec5_pos as u64))?;
                let bytes = read_section_bytes(reader, &format_header, 4)?;
                let (records, preserved) =
                    preservation::PreservedNpcs::read(&bytes, header.version)?;
                header.preserved_npcs = preserved;
                records
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // 8. Read Section 6 (Tile Entities) - Pointer[5]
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

        // 9. Read Section 8 (Town Manager / Room Assignments) - Pointer[7]
        let rooms = if let Some(&sec8_pos) = format_header.section_pointers.get(7) {
            if sec8_pos > 0 {
                reader.seek(SeekFrom::Start(sec8_pos as u64))?;
                read_town_manager(reader)?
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
            town_npcs,
            rooms,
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
            town_npcs: Vec::new(),
            rooms: Vec::new(),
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
            town_npcs: Vec::new(),
            rooms: Vec::new(),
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

    /// Saves a complete TerrariaWorld to a file, flushing buffers and syncing to disk.
    pub fn save_full_to_file<P: AsRef<Path>>(
        path: P,
        world_data: &TerrariaWorld,
    ) -> Result<(), WorldFormatError> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        Self::save_full_seekable(&mut writer, world_data)?;
        let file = writer
            .into_inner()
            .map_err(|err| WorldFormatError::Io(err.into_error()))?;
        file.sync_all()?;
        Ok(())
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

        // 6. Section 5 (NPCs) - Pointer[4]
        pointers[4] = writer.stream_position()? as i32;
        world_data.header.preserved_npcs.write(
            writer,
            &world_data.town_npcs,
            world_data.header.version,
        )?;

        // 7. Section 6 (Tile Entities) - Pointer[5]
        pointers[5] = writer.stream_position()? as i32;
        entities::write_tile_entities(writer, &world_data.entities, world_data.header.version)?;

        // 8. Sections 7 (Pressure plates)
        pointers[6] = writer.stream_position()? as i32;
        if let Some(bytes) = world_data.header.preserved_sections.get(&6) {
            writer.write_all(bytes)?;
        } else {
            writer.write_i32::<LittleEndian>(0)?;
        }

        // 9. Section 8 (Town manager / Room assignments) - Pointer[7]
        pointers[7] = writer.stream_position()? as i32;
        writer.write_i32::<LittleEndian>(world_data.rooms.len() as i32)?;
        for room in &world_data.rooms {
            writer.write_i32::<LittleEndian>(room.npc_type)?;
            writer.write_i32::<LittleEndian>(room.home_x)?;
            writer.write_i32::<LittleEndian>(room.home_y)?;
        }

        pointers[8] = writer.stream_position()? as i32;
        if let Some(bytes) = world_data.header.preserved_sections.get(&8) {
            writer.write_all(bytes)?;
        } else {
            writer.write_i32::<LittleEndian>(0)?;
            writer.write_i32::<LittleEndian>(0)?;
            writer.write_i32::<LittleEndian>(0)?;
        }

        pointers[9] = writer.stream_position()? as i32;
        if let Some(bytes) = world_data.header.preserved_sections.get(&9) {
            writer.write_all(bytes)?;
        } else {
            writer.write_all(&[0u8])?;
        }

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

fn read_section_bytes<R: Read + Seek>(
    reader: &mut R,
    format: &FileFormatHeader,
    index: usize,
) -> Result<Vec<u8>, WorldFormatError> {
    let size = reader.seek(SeekFrom::End(0))?;
    let start = *format
        .section_pointers
        .get(index)
        .ok_or(WorldFormatError::InvalidSectionPointer(index, -1))?;
    let end = format
        .section_pointers
        .get(index + 1)
        .map_or(size as i64, |&p| i64::from(p));
    if start < 0 || end < i64::from(start) || end as u64 > size {
        return Err(WorldFormatError::InvalidSectionPointer(index, start));
    }
    reader.seek(SeekFrom::Start(start as u64))?;
    let mut bytes = vec![0; (end - i64::from(start)) as usize];
    reader.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Reads Section 5 (Town NPCs and persistent mobs).
pub fn read_npcs<R: Read>(reader: &mut R, version: u32) -> io::Result<Vec<TownNpcRecord>> {
    let mut list = Vec::new();
    if version >= 268 {
        let shimmer_count = reader.read_i32::<LittleEndian>()?;
        for _ in 0..shimmer_count {
            let _ = reader.read_i32::<LittleEndian>()?;
        }
    }

    while read_bool(reader)? {
        let npc_type = if version >= 190 {
            reader.read_i32::<LittleEndian>()?
        } else {
            0
        };
        let name = read_string(reader)?;
        let x = reader.read_f32::<LittleEndian>()?;
        let y = reader.read_f32::<LittleEndian>()?;
        let homeless = read_bool(reader)?;
        let home_x = reader.read_i32::<LittleEndian>()?;
        let home_y = reader.read_i32::<LittleEndian>()?;
        if version >= 213 {
            let bits = reader.read_u8()?;
            if (bits & 1) != 0 {
                let _variation = reader.read_i32::<LittleEndian>()?;
            }
        }
        if version >= preservation::VERSION_NPC_HOMELESS_DESPAWN {
            let _homeless_despawn = read_bool(reader)?;
        }
        list.push(TownNpcRecord {
            npc_type,
            name,
            x,
            y,
            homeless,
            home_x,
            home_y,
        });
    }

    // Skip persistent mobs
    while read_bool(reader)? {
        let _type = reader.read_i32::<LittleEndian>()?;
        let _x = reader.read_f32::<LittleEndian>()?;
        let _y = reader.read_f32::<LittleEndian>()?;
    }

    Ok(list)
}

/// Reads Section 8 (Town Manager / Room Assignments).
pub fn read_town_manager<R: Read>(reader: &mut R) -> io::Result<Vec<RoomRecord>> {
    let count = reader.read_i32::<LittleEndian>()?;
    let mut rooms = Vec::with_capacity(count.max(0) as usize);
    for _ in 0..count {
        let npc_type = reader.read_i32::<LittleEndian>()?;
        let home_x = reader.read_i32::<LittleEndian>()?;
        let home_y = reader.read_i32::<LittleEndian>()?;
        rooms.push(RoomRecord {
            npc_type,
            home_x,
            home_y,
        });
    }
    Ok(rooms)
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
        assert!(matches!(
            result,
            Err(WorldFormatError::UnsupportedVersion(100))
        ));
    }

    #[test]
    fn test_file_format_header_roundtrip() {
        let mut original = FileFormatHeader {
            revision: 42,
            is_favorite: true,
            section_pointers: vec![24, 100, 200, 300, 400, 500, 600, 700, 800, 900, 1000],
            ..Default::default()
        };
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
        assert!(original.tile_frame_important[4]);
        assert!(original.tile_frame_important[21]);
        assert!(!original.tile_frame_important[0]);
    }

    #[test]
    fn test_world_header_metadata_roundtrip() {
        let header = WorldHeader {
            world_name: "Horizon-T Test World".to_string(),
            world_seed: "clean-room-seed".to_string(),
            world_id: 98765,
            game_mode: 2, // Master Mode
            drunk_world: true,
            zenith_world: true,
            downed_boss_1: true,
            downed_moonlord: true,
            hard_mode: true,
            surface_layer: 400.0,
            rock_layer: 650.0,
            spawn_tile: TilePos::new(1234, 450),
            ..Default::default()
        };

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
        read_tiles(
            &mut cursor,
            &fresh_map,
            width,
            height,
            &tile_frame_important,
        )
        .unwrap();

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
        assert_eq!(
            loaded[0].items[0].id,
            terraria_core::prelude::ItemId::IRON_PICKAXE
        );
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
        let header = WorldHeader {
            world_name: "Synthetic Test World".to_string(),
            max_tiles_x: 64,
            max_tiles_y: 64,
            spawn_tile: TilePos::new(32, 20),
            ..Default::default()
        };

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

        let guide_npc = TownNpcRecord {
            npc_type: 22, // Guide
            name: "Andrew".to_string(),
            x: 512.0,
            y: 320.0,
            homeless: false,
            home_x: 32,
            home_y: 20,
        };

        let room = RoomRecord {
            npc_type: 22,
            home_x: 32,
            home_y: 20,
        };

        let world = TerrariaWorld {
            header,
            map,
            chests: vec![chest],
            signs: vec![sign],
            entities: vec![pylon],
            town_npcs: vec![guide_npc],
            rooms: vec![room],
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
        assert_eq!(loaded.town_npcs.len(), 1);
        assert_eq!(loaded.town_npcs[0].name, "Andrew");
        assert_eq!(loaded.town_npcs[0].npc_type, 22);
        assert_eq!(loaded.rooms.len(), 1);
        assert_eq!(loaded.rooms[0].home_x, 32);

        let t = loaded.map.get_tile(TilePos::new(32, 20)).unwrap();
        assert!(t.is_active());
        assert_eq!(t.tile_type(), TileId(2));
    }
}
