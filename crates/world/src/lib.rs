//! World representation, chunk management, and tile systems.

pub mod bestiary;
pub mod biome;
pub mod chunk;
pub mod decorations;
pub mod doors;
pub mod events;
pub mod evil;
pub mod explosives;
pub mod fishing;
pub mod full_tile_catalog;
pub mod hardmode;
pub mod housing;
pub mod interaction;
pub mod map_colors;
pub mod pylons;
pub mod registry;
pub mod sandbox_mechanics;
pub mod scene_effects;
pub mod simulation;
pub mod smart_cursor;
pub mod special;
pub mod tile;
pub mod tile_entities;
pub mod tile_flags_catalog;
pub mod tile_framing;
pub mod tile_object_catalog;
pub mod trees;
pub mod wall_catalog;
pub mod wall_placement;
pub mod walls;
pub mod weather_luck;
pub mod wiring;
pub mod world_map;
pub mod worldgen;

pub mod prelude {
    pub use crate::bestiary::{
        banner_damage_multiplier, BannerCombatMultipliers, BestiaryEntry, BestiaryTracker,
        KillRecordResult,
    };
    pub use crate::biome::{detect_biome, get_biome_spawn_pool, is_underworld, BiomeType};
    pub use crate::chunk::{Chunk, ChunkDirtyFlags};
    pub use crate::events::{BloodMoonEvent, GoblinArmyEvent, SlimeRainEvent, WorldEventsManager};
    pub use crate::fishing::{
        calculate_fishing_power, measure_fishing_pool, roll_fishing_catch, should_consume_bait,
        FishingCatch, FishingLiquid, FishingPool, FishingPowerInputs,
    };
    pub use crate::full_tile_catalog::{
        lookup_catalog_tile, CatalogTileRow, TERRARIA_TILE_CATALOG_LEN, TILE_CATALOG,
    };
    pub use crate::hardmode::{spawn_altar_ore_veins, trigger_hardmode_v_strip};
    pub use crate::housing::{
        validate_housing, HousingManager, HousingSuitability, RoomAssignment, RoomInfo,
    };
    pub use crate::interaction::{
        break_multi_tile_object, cut_tiles_in_rect, get_tile_drop, get_tile_hardness,
        place_multi_tile_object, try_block_swap, update_auto_doors, AltarSmashResult,
        AutoDoorAction, AutoDoorEvent, BlockSwapError, HardmodeOreBlessing, TileInteractionManager,
    };
    pub use crate::map_colors::{
        tile_map_rgb, wall_map_rgb, TILE_MAP_RGB, TILE_MAP_RGB_LEN, WALL_MAP_RGB, WALL_MAP_RGB_LEN,
    };
    pub use crate::pylons::{
        can_teleport_between, PlacedPylon, PylonBiome, PylonKind, PylonNetwork,
        PylonPlacementError, PylonTeleportError,
    };
    pub use crate::registry::{TileProperties, TileRegistry};
    pub use crate::sandbox_mechanics::{
        extractinate_item, harvest_herb, is_herb_blooming, roll_pot_loot,
        scan_nearby_station_buffs, BedSleepState, HerbKind, PotLootResult, StationAuraScan,
        BED_SLEEP_REGEN_MULT, BED_SLEEP_TIME_SCALE, HEART_LANTERN_STYLE, STAR_IN_A_BOTTLE_STYLE,
    };
    pub use crate::simulation::{
        is_falling_tile, step_biome_spread, step_falling_blocks, step_jungle_hardmode_growth,
        JungleGrowthResult,
    };
    pub use crate::smart_cursor::{find_smart_cursor_target, SmartCursorTool};
    pub use crate::special::{
        parse_secret_seed, scan_world_conditions, secret_seed_from_u64, SecretSeedKind,
        SecretSeedProfile, SpecialSeedRules, WorldConditions,
    };
    pub use crate::tile::{Tile, TileFlags};
    pub use crate::tile_entities::{TileEntityStore, MAX_CHEST_NAME_LEN};
    pub use crate::tile_flags_catalog::{
        tile_flag, tile_flag_blocks_light, tile_flag_blocks_sunlight, tile_flag_is_axe,
        tile_flag_is_bouncy, tile_flag_is_cut, tile_flag_is_hammer, tile_flag_is_lava_death,
        tile_flag_is_no_fail, tile_flag_is_rope, tile_flag_is_solid, tile_flag_is_solid_top,
        tile_flag_is_spelunker, tile_flag_is_water_death, tile_flags, tile_has_flag,
        TERRARIA_TILE_FLAGS_LEN, TILE_FLAGS,
    };
    pub use crate::tile_framing::{
        compute_tile_frame, compute_wall_frame, is_frame_important,
        v315_tile_frame_important_bitfield,
    };
    pub use crate::tile_object_catalog::{
        lookup_tile_object, tile_min_pickaxe_power, tile_object_footprint, CatalogTileObject,
        TERRARIA_TILE_OBJECT_CATALOG_LEN, TILE_OBJECT_CATALOG,
    };
    pub use crate::wall_catalog::{
        lookup_catalog_wall, CatalogWallRow, TERRARIA_WALL_CATALOG_LEN, WALL_CATALOG,
    };
    pub use crate::weather_luck::{TerrariaLuckState, WeatherAndEventsState};
    pub use crate::wiring::{
        conveyor_belt_velocity, evaluate_logic_gate, evaluate_logic_sensor, execute_pump_transfer,
        place_actuator, place_boulder, place_dart_trap, place_explosives, place_inlet_pump,
        place_outlet_pump, place_pressure_plate, place_switch, place_teleporter, place_timer,
        place_wire, remove_actuator, remove_wire, LogicGateKind, LogicGateNode, LogicLampState,
        LogicSensorContext, LogicSensorKind, MechanismAction, TimerInterval, TimerState, TrapType,
        WireColor, WiringManager, TILE_CONVEYOR_BELT_CCW, TILE_CONVEYOR_BELT_CW, TILE_INLET_PUMP,
        TILE_OUTLET_PUMP,
    };
    pub use crate::world_map::WorldMap;
    pub use crate::worldgen::{
        generate_world, generate_world_tuple, generate_world_with_profile, GeneratedChest,
        GeneratedWorld, WorldDifficulty, WorldGenConfig, WorldGenHeader, WorldSize,
    };
}

#[cfg(test)]
mod map_color_tests {
    use crate::map_colors::{
        tile_map_rgb, wall_map_rgb, TILE_MAP_RGB, TILE_MAP_RGB_LEN, WALL_MAP_RGB, WALL_MAP_RGB_LEN,
    };

    #[test]
    fn map_helper_palette_covers_all_753_tiles_and_367_walls() {
        assert_eq!(TILE_MAP_RGB_LEN, 753);
        assert_eq!(TILE_MAP_RGB.len(), 753);
        assert_eq!(WALL_MAP_RGB_LEN, 367);
        assert_eq!(WALL_MAP_RGB.len(), 367);

        for tile_id in 0..753u16 {
            assert_eq!(tile_map_rgb(tile_id), TILE_MAP_RGB[tile_id as usize]);
        }
        for wall_id in 0..367u16 {
            assert_eq!(wall_map_rgb(wall_id), WALL_MAP_RGB[wall_id as usize]);
        }
        // Out-of-range fallback colors resolve cleanly
        assert_eq!(tile_map_rgb(9999), [150, 140, 130]);
        assert_eq!(wall_map_rgb(9999), [68, 62, 58]);
    }
}
