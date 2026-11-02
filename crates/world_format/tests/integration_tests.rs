//! Integration and edge-case tests for Terraria .wld binary parser and RLE decompressor.

use byteorder::WriteBytesExt;
use std::io::Cursor;
use terraria_core::prelude::{LiquidType, SlopeType, TileId, TilePos, WallId};
use terraria_world::prelude::{Tile, TileFlags, WorldMap};
use terraria_world_format::chests::Chest;
use terraria_world_format::entities::{self, TileEntity, TileEntityData};
use terraria_world_format::header::{FileFormatHeader, WorldHeader, CURRENT_WORLD_VERSION};
use terraria_world_format::signs::Sign;
use terraria_world_format::tiles::{read_tiles, write_tiles};
use terraria_world_format::{TerrariaWorld, WorldFormatError, WorldStorage};

#[test]
fn test_corrupt_tile_stream_out_of_bounds() {
    let width = 10;
    let height = 10;
    let map = WorldMap::new(width, height);
    let tile_frame_important = vec![false; 100];

    // Create a tile stream where run_length pushes y beyond height
    let mut corrupt_data = Vec::new();
    corrupt_data.write_u8(0x40).unwrap(); // flags1: no flags, RLE 1-byte follows
    corrupt_data.write_u8(20).unwrap(); // run length 20, but height is only 10!

    let mut cursor = Cursor::new(corrupt_data);
    let result = read_tiles(&mut cursor, &map, width, height, &tile_frame_important);
    assert!(matches!(
        result,
        Err(WorldFormatError::CorruptTileData { x: 0, y: 0 })
    ));
}

#[test]
fn test_truncated_header_stream() {
    let truncated_data = vec![0x3B, 0x01, 0x00, 0x00, b'r', b'e']; // Cut off before magic finishes
    let mut cursor = Cursor::new(truncated_data);
    let result = FileFormatHeader::read(&mut cursor);
    assert!(matches!(result, Err(WorldFormatError::Io(_))));
}

#[test]
fn test_all_liquid_types_roundtrip() {
    let width = 32;
    let height = 32;
    let map = WorldMap::new(width, height);
    let important = vec![false; 100];

    let liquids = [
        (LiquidType::Water, 100),
        (LiquidType::Lava, 150),
        (LiquidType::Honey, 200),
        (LiquidType::Shimmer, 255),
    ];

    for (idx, &(kind, amt)) in liquids.iter().enumerate() {
        let mut tile = Tile::EMPTY;
        tile.set_liquid(kind, amt);
        map.set_tile(TilePos::new(idx as i32, 0), tile);
    }

    let mut buf = Vec::new();
    write_tiles(&mut buf, &map, width, height, &important).unwrap();

    let fresh_map = WorldMap::new(width, height);
    let mut cursor = Cursor::new(buf);
    read_tiles(&mut cursor, &fresh_map, width, height, &important).unwrap();

    for (idx, &(expected_kind, expected_amt)) in liquids.iter().enumerate() {
        let tile = fresh_map.get_tile(TilePos::new(idx as i32, 0)).unwrap();
        assert_eq!(tile.liquid(), (expected_kind, expected_amt));
    }
}

#[test]
fn test_all_slopes_and_half_brick_roundtrip() {
    let width = 32;
    let height = 32;
    let map = WorldMap::new(width, height);
    let important = vec![false; 100];

    let slopes = [
        SlopeType::None,
        SlopeType::HalfBrick,
        SlopeType::SlopeDownRight,
        SlopeType::SlopeDownLeft,
        SlopeType::SlopeUpRight,
        SlopeType::SlopeUpLeft,
    ];

    for (idx, &slope) in slopes.iter().enumerate() {
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.set_type(TileId(1)); // Stone
        tile.set_slope(slope);
        map.set_tile(TilePos::new(idx as i32, 0), tile);
    }

    let mut buf = Vec::new();
    write_tiles(&mut buf, &map, width, height, &important).unwrap();

    let fresh_map = WorldMap::new(width, height);
    let mut cursor = Cursor::new(buf);
    read_tiles(&mut cursor, &fresh_map, width, height, &important).unwrap();

    for (idx, &expected_slope) in slopes.iter().enumerate() {
        let tile = fresh_map.get_tile(TilePos::new(idx as i32, 0)).unwrap();
        assert_eq!(tile.slope(), expected_slope);
    }
}

#[test]
fn test_all_wires_and_actuator_roundtrip() {
    let width = 32;
    let height = 32;
    let map = WorldMap::new(width, height);
    let important = vec![false; 100];

    let mut tile = Tile::EMPTY;
    tile.set_active(true);
    tile.set_type(TileId(18)); // Workbench
    tile.set_wire_red(true);
    tile.wire_flags |= 0b0100; // Blue wire
    tile.wire_flags |= 0b0010; // Green wire
    tile.wire_flags |= 0b1000; // Yellow wire
    tile.flags |= TileFlags::ACTUATOR;
    tile.set_in_active(true);

    map.set_tile(TilePos::new(5, 5), tile);

    let mut buf = Vec::new();
    write_tiles(&mut buf, &map, width, height, &important).unwrap();

    let fresh_map = WorldMap::new(width, height);
    let mut cursor = Cursor::new(buf);
    read_tiles(&mut cursor, &fresh_map, width, height, &important).unwrap();

    let retrieved = fresh_map.get_tile(TilePos::new(5, 5)).unwrap();
    assert!(retrieved.has_wire_red());
    assert!(retrieved.has_wire_blue());
    assert!(retrieved.has_wire_green());
    assert!(retrieved.has_wire_yellow());
    assert!((retrieved.flags & TileFlags::ACTUATOR) != 0);
    assert!(retrieved.is_in_active());
}

#[test]
fn test_16bit_tile_and_wall_ids() {
    let width = 32;
    let height = 32;
    let map = WorldMap::new(width, height);
    let important = vec![false; 800];

    let mut tile = Tile::EMPTY;
    tile.set_active(true);
    tile.set_type(TileId(650)); // High tile ID > 255
    tile.set_wall(WallId(310)); // High wall ID > 255
    tile.tile_color = 12;
    tile.wall_color = 20;

    map.set_tile(TilePos::new(10, 10), tile);

    let mut buf = Vec::new();
    write_tiles(&mut buf, &map, width, height, &important).unwrap();

    let fresh_map = WorldMap::new(width, height);
    let mut cursor = Cursor::new(buf);
    read_tiles(&mut cursor, &fresh_map, width, height, &important).unwrap();

    let retrieved = fresh_map.get_tile(TilePos::new(10, 10)).unwrap();
    assert_eq!(retrieved.tile_type(), TileId(650));
    assert_eq!(retrieved.wall_type(), WallId(310));
    assert_eq!(retrieved.tile_color, 12);
    assert_eq!(retrieved.wall_color, 20);
}

#[test]
fn test_tile_entities_exhaustive() {
    let entities = vec![
        TileEntity {
            type_id: entities::TE_TRAINING_DUMMY,
            id: 1,
            x: 10,
            y: 20,
            data: TileEntityData::TrainingDummy { npc: 42 },
        },
        TileEntity {
            type_id: entities::TE_ITEM_FRAME,
            id: 2,
            x: 12,
            y: 20,
            data: TileEntityData::ItemFrame {
                item_id: 3505, // Copper broadsword
                prefix: 81,
                stack: 1,
            },
        },
        TileEntity {
            type_id: entities::TE_LOGIC_SENSOR,
            id: 3,
            x: 14,
            y: 20,
            data: TileEntityData::LogicSensor {
                logic_check: 2, // Night sensor
                on: true,
            },
        },
        TileEntity {
            type_id: entities::TE_WEAPONS_RACK,
            id: 4,
            x: 16,
            y: 20,
            data: TileEntityData::WeaponsRack {
                item_id: 4, // Iron broadsword
                prefix: 2,
                stack: 1,
            },
        },
        TileEntity {
            type_id: entities::TE_FOOD_PLATTER,
            id: 5,
            x: 18,
            y: 20,
            data: TileEntityData::FoodPlatter {
                item_id: 2266, // Apple pie
                prefix: 0,
                stack: 3,
            },
        },
        TileEntity {
            type_id: entities::TE_TELEPORTATION_PYLON,
            id: 6,
            x: 20,
            y: 20,
            data: TileEntityData::TeleportationPylon,
        },
        TileEntity {
            type_id: entities::TE_DEAD_CELLS_JAR,
            id: 7,
            x: 22,
            y: 20,
            data: TileEntityData::DeadCellsDisplayJar {
                item_id: 5000,
                prefix: 1,
                stack: 1,
            },
        },
        TileEntity {
            type_id: entities::TE_KITE_ANCHOR,
            id: 8,
            x: 24,
            y: 20,
            data: TileEntityData::KiteAnchor { item_type: 4614 },
        },
        TileEntity {
            type_id: entities::TE_CRITTER_ANCHOR,
            id: 9,
            x: 26,
            y: 20,
            data: TileEntityData::CritterAnchor { item_type: 2000 },
        },
    ];

    let mut buf = Vec::new();
    entities::write_tile_entities(&mut buf, &entities, CURRENT_WORLD_VERSION).unwrap();

    let mut cursor = Cursor::new(buf);
    let loaded = entities::read_tile_entities(&mut cursor, CURRENT_WORLD_VERSION).unwrap();

    assert_eq!(loaded.len(), 9);
    for (i, ent) in loaded.iter().enumerate() {
        assert_eq!(ent.id, (i + 1) as i32);
        assert_eq!(ent.data, entities[i].data);
    }
}

#[test]
fn test_world_storage_tempfile_roundtrip() {
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("test_horizon_world.wld");

    let header = WorldHeader {
        world_name: "File Persistence World".to_string(),
        world_id: 777888,
        max_tiles_x: 64,
        max_tiles_y: 64,
        ..WorldHeader::default()
    };

    let map = WorldMap::new(64, 64);
    let mut tile = Tile::EMPTY;
    tile.set_active(true);
    tile.set_type(TileId(6)); // Iron ore
    map.set_tile(TilePos::new(15, 25), tile);

    let chest = Chest::new(15, 26, "Miner's Stash".to_string());
    let sign = Sign::new(15, 24, "Level 25 Mine".to_string());

    let world_data = TerrariaWorld {
        header,
        map,
        chests: vec![chest],
        signs: vec![sign],
        entities: Vec::new(),
        town_npcs: Vec::new(),
        rooms: Vec::new(),
    };

    // Save to disk
    WorldStorage::save_full_to_file(&file_path, &world_data).unwrap();

    // Verify file exists and has content
    assert!(file_path.exists());
    let metadata = std::fs::metadata(&file_path).unwrap();
    assert!(metadata.len() > 100);

    // Load from disk
    let loaded = WorldStorage::load_full_from_file(&file_path).unwrap();
    assert_eq!(loaded.header.world_name, "File Persistence World");
    assert_eq!(loaded.header.world_id, 777888);
    assert_eq!(loaded.chests.len(), 1);
    assert_eq!(loaded.chests[0].name, "Miner's Stash");
    assert_eq!(loaded.signs.len(), 1);
    assert_eq!(loaded.signs[0].text, "Level 25 Mine");

    let loaded_tile = loaded.map.get_tile(TilePos::new(15, 25)).unwrap();
    assert!(loaded_tile.is_active());
    assert_eq!(loaded_tile.tile_type(), TileId(6));

    // Clean up temporary file
    let _ = std::fs::remove_file(file_path);
}
