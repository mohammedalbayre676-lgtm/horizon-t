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
fn boss_decoration_styles_and_directions_survive_tile_save_reload() {
    use terraria_core::types::Direction;
    use terraria_world::decorations::BossDecoration;
    let map = WorldMap::new(32, 32);
    for y in 0..32 {
        for x in 0..32 {
            let mut tile = Tile::EMPTY;
            tile.wall_id = 4;
            if y == 20 {
                tile.set_active(true);
                tile.tile_id = 1;
            }
            map.set_tile(TilePos::new(x, y), tile);
        }
    }
    for (index, id) in [1361, 1362, 4925, 4926].into_iter().enumerate() {
        let obj = BossDecoration::from_item(terraria_core::ids::ItemId(id)).unwrap();
        assert!(obj.place(
            &map,
            TilePos::new(3 + index as i32 * 6, 19),
            if index % 2 == 0 {
                Direction::Left
            } else {
                Direction::Right
            },
            terraria_core::coords::WorldPos::new(0.0, 0.0),
            terraria_core::coords::WorldPos::new(1.0, 1.0).0
        ));
    }
    let important: Vec<_> = (0..700)
        .map(terraria_world::tile_framing::is_frame_important)
        .collect();
    let mut bytes = Vec::new();
    write_tiles(&mut bytes, &map, 32, 32, &important).unwrap();
    let loaded = WorldMap::new(32, 32);
    read_tiles(&mut Cursor::new(bytes), &loaded, 32, 32, &important).unwrap();
    for y in 0..32 {
        for x in 0..32 {
            let pos = TilePos::new(x, y);
            assert_eq!(map.get_tile(pos), loaded.get_tile(pos));
        }
    }
}

#[test]
fn test_truncated_header_stream() {
    let truncated_data = vec![0x3B, 0x01, 0x00, 0x00, b'r', b'e']; // Cut off before magic finishes
    let mut cursor = Cursor::new(truncated_data);
    let result = FileFormatHeader::read(&mut cursor);
    assert!(matches!(result, Err(WorldFormatError::Io(_))));
}

#[test]
fn coating_flags_survive_rle_roundtrip() {
    let map = WorldMap::new(32, 32);
    let mut tile = Tile::EMPTY;
    tile.set_active(true);
    tile.tile_id = 1;
    tile._padding[0] = 0x1e; // invisible block/wall + fullbright block/wall
    tile.wall_id = 1;
    for y in 0..32 {
        map.set_tile(TilePos::new(4, y), tile);
    }
    let mut bytes = Vec::new();
    write_tiles(&mut bytes, &map, 32, 32, &[false; 2]).unwrap();
    let loaded = WorldMap::new(32, 32);
    read_tiles(&mut Cursor::new(bytes), &loaded, 32, 32, &[false; 2]).unwrap();
    for y in 0..32 {
        assert_eq!(loaded.get_tile(TilePos::new(4, y)).unwrap(), tile);
    }
}

#[test]
fn native_279_and_315_headers_keep_version_specific_layout() {
    for version in [279, 283, 284, 301, 302, 315] {
        let header = WorldHeader {
            version,
            max_tiles_x: 32,
            max_tiles_y: 32,
            shadow_orb_count: 2,
            downed_boss_2: true,
            invasion_type: 1,
            invasion_size: 37,
            invasion_size_start: 80,
            ..Default::default()
        };
        let world = TerrariaWorld {
            header,
            map: WorldMap::new(32, 32),
            chests: vec![],
            signs: vec![],
            entities: vec![],
            town_npcs: vec![],
            rooms: vec![],
        };
        let mut cursor = Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut cursor, &world).unwrap();
        cursor.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut cursor).unwrap();
        assert_eq!(loaded.header.version, version);
        assert_eq!(loaded.header.shadow_orb_count, 2);
        assert_eq!(loaded.header.invasion_type, 1);
        assert_eq!(loaded.header.invasion_size, 37);
        assert_eq!(loaded.header.invasion_size_start, 80);
    }
}

#[test]
fn retail_world_preserves_unknown_header_and_auxiliary_sections_in_memory() {
    let path = std::path::Path::new(
        r"C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld",
    );
    if !path.exists() {
        return;
    }
    let original = std::fs::read(path).unwrap();
    let mut cursor = Cursor::new(&original);
    let format = FileFormatHeader::read(&mut cursor).unwrap();
    cursor.set_position(0);
    let mut world = WorldStorage::load_full_seekable(&mut cursor).unwrap();
    assert!(
        world.town_npcs.iter().any(|n| n.npc_type == 37),
        "HorizonWorld Section 5 must parse Old Man (37)"
    );
    assert!(
        world
            .town_npcs
            .iter()
            .any(|n| n.npc_type == 22 && n.name == "Tanner"),
        "HorizonWorld Section 5 must parse Guide (22) instead of trapping it in persistent_tail"
    );
    assert_eq!(
        world.header.preserved_npcs.persistent_tail,
        vec![0u8, 0u8],
        "HorizonWorld Section 5 persistent_tail must contain only end sentinels"
    );
    let mut saved = Cursor::new(Vec::new());
    WorldStorage::save_full_seekable(&mut saved, &world).unwrap();
    saved.set_position(0);
    let saved_format = FileFormatHeader::read(&mut saved).unwrap();
    for section in [0, 4, 6, 8, 9] {
        let before = &original[format.section_pointers[section] as usize
            ..format.section_pointers[section + 1] as usize];
        let after = &saved.get_ref()[saved_format.section_pointers[section] as usize
            ..saved_format.section_pointers[section + 1] as usize];
        assert_eq!(
            before, after,
            "Unmodified section {section} must remain byte-exact"
        );
    }
    world.header.downed_boss_2 = true;
    world.header.shadow_orb_count = 2;
    world.header.invasion_size = 123;
    world.header.downed_deerclops = true;
    world.header.downed_moonlord = true;
    let mut changed = Cursor::new(Vec::new());
    WorldStorage::save_full_seekable(&mut changed, &world).unwrap();
    changed.set_position(0);
    let reloaded = WorldStorage::load_full_seekable(&mut changed).unwrap();
    assert!(
        reloaded.header.downed_boss_2
            && reloaded.header.downed_deerclops
            && reloaded.header.downed_moonlord
    );
    assert_eq!(reloaded.header.shadow_orb_count, 2);
    assert_eq!(reloaded.header.invasion_size, 123);
    assert_eq!(
        reloaded.header.preserved_sections,
        world.header.preserved_sections
    );
    assert_eq!(reloaded.town_npcs, world.town_npcs);

    world.town_npcs.push(terraria_world_format::TownNpcRecord {
        npc_type: 17,
        name: "Harold".to_string(),
        x: 33600.0,
        y: 4800.0,
        homeless: false,
        home_x: 2100,
        home_y: 300,
    });
    let mut with_merchant = Cursor::new(Vec::new());
    WorldStorage::save_full_seekable(&mut with_merchant, &world).unwrap();
    with_merchant.set_position(0);
    let reloaded_with_merchant = WorldStorage::load_full_seekable(&mut with_merchant).unwrap();
    assert_eq!(
        reloaded_with_merchant.town_npcs.len(),
        world.town_npcs.len()
    );
    assert!(reloaded_with_merchant
        .town_npcs
        .iter()
        .any(|n| n.npc_type == 17 && n.name == "Harold"));
    assert_eq!(
        reloaded_with_merchant.header.preserved_npcs.persistent_tail,
        vec![0u8, 0u8]
    );
    assert_eq!(
        std::fs::read(path).unwrap(),
        original,
        "Reference file must never be written"
    );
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

#[test]
fn test_corrupt_tile_rle_type_3_returns_error() {
    let map = WorldMap::new(4, 4);
    let tile_frame_important = vec![false; 100];
    let corrupt_data = vec![0xC0u8]; // flags1: rle_type == 3 (invalid)
    let mut cursor = Cursor::new(corrupt_data);
    let result = read_tiles(&mut cursor, &map, 4, 4, &tile_frame_important);
    assert!(matches!(
        result,
        Err(WorldFormatError::CorruptTileData { x: 0, y: 0 })
    ));
}

#[test]
fn test_corrupt_tile_negative_rle_16_returns_error() {
    let map = WorldMap::new(4, 4);
    let tile_frame_important = vec![false; 100];
    let corrupt_data = vec![0x80u8, 0xFF, 0xFF]; // flags1: rle_type == 2, run_len = -1i16
    let mut cursor = Cursor::new(corrupt_data);
    let result = read_tiles(&mut cursor, &map, 4, 4, &tile_frame_important);
    assert!(matches!(
        result,
        Err(WorldFormatError::CorruptTileData { x: 0, y: 0 })
    ));
}

#[test]
fn test_section_5_homeless_despawn_v315_roundtrip() {
    use std::io::Write;
    use terraria_world_format::binary::{write_bool, write_string};
    use terraria_world_format::preservation::PreservedNpcs;
    use terraria_world_format::TownNpcRecord;

    let mut sec5 = Vec::new();
    // Shimmered NPCs: [22]
    sec5.write_all(&1i32.to_le_bytes()).unwrap();
    sec5.write_all(&22i32.to_le_bytes()).unwrap();

    // NPC #1: Old Man (37), homelessDespawn = false
    write_bool(&mut sec5, true).unwrap();
    sec5.write_all(&37i32.to_le_bytes()).unwrap();
    write_string(&mut sec5, "").unwrap();
    sec5.write_all(&100.0f32.to_le_bytes()).unwrap();
    sec5.write_all(&200.0f32.to_le_bytes()).unwrap();
    write_bool(&mut sec5, false).unwrap();
    sec5.write_all(&606i32.to_le_bytes()).unwrap();
    sec5.write_all(&211i32.to_le_bytes()).unwrap();
    sec5.write_u8(1).unwrap();
    sec5.write_all(&0i32.to_le_bytes()).unwrap();
    write_bool(&mut sec5, false).unwrap();

    // NPC #2: Guide (22), homelessDespawn = true
    write_bool(&mut sec5, true).unwrap();
    sec5.write_all(&22i32.to_le_bytes()).unwrap();
    write_string(&mut sec5, "Tanner").unwrap();
    sec5.write_all(&300.0f32.to_le_bytes()).unwrap();
    sec5.write_all(&400.0f32.to_le_bytes()).unwrap();
    write_bool(&mut sec5, true).unwrap();
    sec5.write_all(&2098i32.to_le_bytes()).unwrap();
    sec5.write_all(&284i32.to_le_bytes()).unwrap();
    sec5.write_u8(1).unwrap();
    sec5.write_all(&2i32.to_le_bytes()).unwrap();
    write_bool(&mut sec5, true).unwrap();

    // End TownNPCs + 1 persistent mob + end persistent mobs
    write_bool(&mut sec5, false).unwrap();
    write_bool(&mut sec5, true).unwrap();
    sec5.write_all(&400i32.to_le_bytes()).unwrap();
    sec5.write_all(&500.0f32.to_le_bytes()).unwrap();
    sec5.write_all(&600.0f32.to_le_bytes()).unwrap();
    write_bool(&mut sec5, false).unwrap();

    let (mut records, mut preserved) = PreservedNpcs::read(&sec5, CURRENT_WORLD_VERSION).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].npc_type, 37);
    assert_eq!(records[1].npc_type, 22);
    assert_eq!(records[1].name, "Tanner");
    assert!(!preserved.homeless_despawn(37));
    assert!(preserved.homeless_despawn(22));
    assert_eq!(preserved.persistent_tail.len(), 1 + 1 + 4 + 4 + 4 + 1);

    let mut unmodified = Vec::new();
    preserved
        .write(&mut unmodified, &records, CURRENT_WORLD_VERSION)
        .unwrap();
    assert_eq!(unmodified, sec5);

    let mut cursor = Cursor::new(&sec5);
    let direct = terraria_world_format::read_npcs(&mut cursor, CURRENT_WORLD_VERSION).unwrap();
    assert_eq!(direct, records);

    preserved.set_homeless_despawn(37, true);
    records.push(TownNpcRecord {
        npc_type: 17,
        name: "Harold".to_string(),
        x: 640.0,
        y: 320.0,
        homeless: false,
        home_x: 40,
        home_y: 20,
    });

    let mut updated = Vec::new();
    preserved
        .write(&mut updated, &records, CURRENT_WORLD_VERSION)
        .unwrap();
    let (reloaded, reloaded_preserved) =
        PreservedNpcs::read(&updated, CURRENT_WORLD_VERSION).unwrap();
    assert_eq!(reloaded, records);
    assert!(reloaded_preserved.homeless_despawn(37));
    assert!(reloaded_preserved.homeless_despawn(22));
    assert!(!reloaded_preserved.homeless_despawn(17));
    assert_eq!(
        reloaded_preserved.persistent_tail,
        preserved.persistent_tail
    );
}
