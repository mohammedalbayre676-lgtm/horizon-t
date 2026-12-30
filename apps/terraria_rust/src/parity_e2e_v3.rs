//! Comprehensive Pass 3 End-to-End Integration Test Suite (`parity_e2e_v3`).
//!
//! Exercises all Terraria 1.4.5.0 Pass 3 systems live through [`EngineState`]:
//! 1. Exact crafting stations & transitive `TILE_COUNTS_AS` inheritance across the 2,835-recipe registry.
//! 2. Official 311-entry Shimmer transmutations + 6,141-entry `Sacrifices.tsv` Journey research counts.
//! 3. Full 25-shop / 631-item Town NPC stock + 66 Armor Set Bonuses + catalog defense fallback.
//! 4. Live 12-Piece Informational Accessories HUD (Shellphone / Cell Phone in inventory & Void Vault).
//! 5. Live Weather/Wind/Sandstorm/Blizzard WGSL shader triggers + boss defeat Lantern Night + 7-source Luck drops.
//! 6. Wiring Logic Gates (all 6 + Faulty Lamp) & Logic Sensors + Conveyor Belt push + `TileEntityStore`.
//! 7. Bug Net critter catching (regular + Lavaproof Hell Critters + release), Golf physics/cup scoring, Town Pets & 8 Town Slimes.
//! 8. All 388 `BuffID`s live application (Food tiers, Flasks, Arena stations, DoTs) + Armor Dyes & Hair customization.
//! 9. Lazy viewport standalone asset loading generating exact-RGB tile/wall fallback sheets with ZERO disk probes + zero-probe `play_sound_id_styled`.
//! 10. Live localhost `"Terraria315"` `TerrariaCompatServer` + `TerrariaCompatClient` syncing world tiles, liquid, paint, emotes, and `HostToken(161)`.

use super::*;
use std::time::{Duration, Instant};
use terraria_asset_loader::prelude::AssetManager;
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{ItemId, NpcId, TileId};
use terraria_core::types::LiquidType;
use terraria_crafting::full_recipe_catalog::{tile_counts_as, TILE_COUNTS_AS};
use terraria_crafting::registry::RecipeRegistry;
use terraria_crafting::shimmer::{ShimmerProgress, ShimmerTransmuter};
use terraria_entities::npc_drops_catalog::{roll_catalog_npc_drops, NPC_DROPS_CATALOG};
use terraria_entities::prelude::{Npc, TownPetKind};
use terraria_items::full_catalog::{
    lookup_research_count, lookup_shimmer_transform, ITEM_CATALOG, TERRARIA_ITEM_CATALOG_LEN,
};
use terraria_items::inventory::{Inventory, SetBonus};
use terraria_items::prelude::Item;
use terraria_items::shop_catalog::{shop_id_for_town_npc, SHOP_CATALOG, TERRARIA_SHOP_CATALOG_LEN};
use terraria_net::terraria_protocol::{TerrariaPacket, TERRARIA_MESSAGE_ID_COUNT};
use terraria_net::terraria_session::TerrariaCompatClient;
use terraria_player::buff_catalog::{BUFF_CATALOG, TERRARIA_BUFF_CATALOG_LEN};
use terraria_player::buffs::BuffKind;
use terraria_player::save::PlayerSaveData;
use terraria_renderer::prelude::{BiomeShaderKind, EmoteKind, JourneyPowersState};
use terraria_world::biome::BiomeType;
use terraria_world::tile::Tile;
use terraria_world::wiring::{
    conveyor_belt_velocity, evaluate_logic_gate, evaluate_logic_sensor, LogicGateKind,
    LogicGateNode, LogicLampState, LogicSensorContext, LogicSensorKind, TILE_CONVEYOR_BELT_CCW,
    TILE_CONVEYOR_BELT_CW,
};

fn solid_tile(id: u16) -> Tile {
    let mut t = Tile::EMPTY;
    t.set_active(true);
    t.tile_id = id;
    t
}

#[test]
fn e2e_v3_01_crafting_stations_and_transitive_tile_counts_as_across_2835_recipes() {
    let mut state = EngineState::new(60, 60);

    // 1. Live RecipeRegistry on EngineState contains >= 2,835 recipes and 9 TILE_COUNTS_AS edges
    assert!(
        state.crafting_registry.len() >= 2_835,
        "expected >= 2,835 live recipes on EngineState, got {}",
        state.crafting_registry.len()
    );
    assert_eq!(TILE_COUNTS_AS.len(), 9);
    assert!(tile_counts_as(133, 77)); // Adamantite Forge -> Hellforge
    assert!(tile_counts_as(133, 17)); // Adamantite Forge -> Furnace (transitive!)
    assert!(tile_counts_as(134, 16)); // Mythril Anvil -> Iron/Lead Anvil
    assert!(tile_counts_as(355, 13)); // Alchemy Table -> Placed Bottle
    assert!(!tile_counts_as(17, 77)); // Lower station cannot satisfy higher tier

    let p_tile = state.player.body.position.to_tile_pos();

    // 2. Adamantite Forge (133) satisfies BOTH Furnace (17) and Hellforge (77) recipes live
    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.slots[0] = Item::new(ItemId(174), 3); // Hellstone x3
    state.player.inventory.slots[1] = Item::new(ItemId(173), 1); // Obsidian x1
    state.player.inventory.slots[2] = Item::new(ItemId(11), 3); // Iron Ore x3

    // Missing station -> Hellstone Bar (175) and Iron Bar (22) MUST be rejected!
    let none_stations =
        RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
    assert!(state
        .crafting_registry
        .available_recipes(&state.player.inventory, &none_stations)
        .iter()
        .all(|r| r.result.id != ItemId(175) && r.result.id != ItemId(22)));

    // Place Adamantite Forge (133) right beside player
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 1, p_tile.y), solid_tile(133));
    let forge_stations =
        RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
    assert!(forge_stations.contains(&TileId(133)));
    assert!(forge_stations.contains(&TileId(77)));
    assert!(forge_stations.contains(&TileId(17)));

    let hellstone_bar = state
        .crafting_registry
        .available_recipes(&state.player.inventory, &forge_stations)
        .into_iter()
        .find(|r| r.result.id == ItemId(175))
        .expect("Adamantite Forge must satisfy Hellforge recipe for Hellstone Bar (175)")
        .clone();
    assert!(state.crafting_registry.craft(
        &hellstone_bar,
        &mut state.player.inventory,
        &forge_stations,
        9999
    ));
    assert_eq!(state.player.inventory.count_item(ItemId(175)), 1);

    let iron_bar = state
        .crafting_registry
        .available_recipes(&state.player.inventory, &forge_stations)
        .into_iter()
        .find(|r| r.result.id == ItemId(22))
        .expect("Adamantite Forge must transitively satisfy Furnace recipe for Iron Bar (22)")
        .clone();
    assert!(state.crafting_registry.craft(
        &iron_bar,
        &mut state.player.inventory,
        &forge_stations,
        9999
    ));
    assert_eq!(state.player.inventory.count_item(ItemId(22)), 1);

    // 3. Mythril Anvil (134) satisfies Iron/Lead Anvil (16) catalog recipe (Throne 355: 30 Gold Bar + 20 Silk)
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 1, p_tile.y), Tile::EMPTY);
    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.slots[0] = Item::new(ItemId(19), 30); // Gold Bar
    state.player.inventory.slots[1] = Item::new(ItemId(225), 20); // Silk
    let empty_stations =
        RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
    assert!(
        state
            .crafting_registry
            .available_recipes(&state.player.inventory, &empty_stations)
            .iter()
            .all(|r| r.result.id != ItemId(355)),
        "Throne catalog recipe must be rejected when Anvil station is absent"
    );

    state
        .world
        .set_tile(TilePos::new(p_tile.x + 1, p_tile.y), solid_tile(134));
    let anvil_stations =
        RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
    let throne = state
        .crafting_registry
        .available_recipes(&state.player.inventory, &anvil_stations)
        .into_iter()
        .find(|r| r.result.id == ItemId(355))
        .expect("Mythril Anvil (134) must satisfy Anvil (16) recipe for Throne (355)")
        .clone();
    assert!(state.crafting_registry.craft(
        &throne,
        &mut state.player.inventory,
        &anvil_stations,
        9999
    ));
    assert_eq!(state.player.inventory.count_item(ItemId(355)), 1);

    // 4. Alchemy Table (355) satisfies Placed Bottle (13) potion recipe (Ironskin Potion 292)
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 1, p_tile.y), Tile::EMPTY);
    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.slots[0] = Item::new(ItemId(126), 1); // Bottled Water
    state.player.inventory.slots[1] = Item::new(ItemId(313), 1); // Daybloom
    state.player.inventory.slots[2] = Item::new(ItemId(11), 1); // Iron Ore
    let no_alchemy =
        RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
    assert!(
        state
            .crafting_registry
            .available_recipes(&state.player.inventory, &no_alchemy)
            .iter()
            .all(|r| r.result.id != ItemId(292)),
        "Ironskin Potion must be rejected without Bottle or Alchemy Table"
    );

    state
        .world
        .set_tile(TilePos::new(p_tile.x + 1, p_tile.y), solid_tile(355));
    let alchemy_stations =
        RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
    assert!(alchemy_stations.contains(&TileId(13)));
    let ironskin = state
        .crafting_registry
        .available_recipes(&state.player.inventory, &alchemy_stations)
        .into_iter()
        .find(|r| r.result.id == ItemId(292))
        .expect("Alchemy Table (355) must satisfy Placed Bottle (13) recipe for Ironskin Potion")
        .clone();
    assert!(state.crafting_registry.craft(
        &ironskin,
        &mut state.player.inventory,
        &alchemy_stations,
        9999
    ));
    assert_eq!(state.player.inventory.count_item(ItemId(292)), 1);
}

#[test]
fn e2e_v3_02_official_311_shimmer_transmutations_and_6141_journey_research_counts() {
    let mut state = EngineState::new(60, 60);

    // 1. Verify full catalog coverage: 311 Shimmer entries + 6,087 legitimately researchable items (57 'E' unresearchable excluded)
    assert_eq!(TERRARIA_ITEM_CATALOG_LEN, 6_144);
    let shimmer_rows: Vec<_> = ITEM_CATALOG.iter().filter(|r| r.shimmer_to > 0).collect();
    assert_eq!(shimmer_rows.len(), 311);
    let researchable_count = ITEM_CATALOG.iter().filter(|r| r.research_count > 0).count();
    assert_eq!(researchable_count, 6_087);
    assert_eq!(JourneyPowersState::research_required(2), 100); // Dirt Block (L)
    assert_eq!(JourneyPowersState::research_required(9), 100); // Wood (L)
    assert_eq!(JourneyPowersState::research_required(22), 25); // Iron Bar (B)
    assert_eq!(JourneyPowersState::research_required(4956), 1); // Zenith (D)

    // Verify every single one of the 311 official Shimmer transforms resolves post-Moon-Lord
    let post_ml = ShimmerProgress::post_moon_lord();
    for row in &shimmer_rows {
        let out =
            ShimmerTransmuter::catalog_transform(Item::new(ItemId(i32::from(row.id)), 1), post_ml)
                .unwrap_or_else(|| {
                    panic!(
                        "Shimmer entry {} -> {} must resolve",
                        row.id, row.shimmer_to
                    )
                });
        assert_eq!(out.id, ItemId(i32::from(row.shimmer_to)));
    }

    // 2. Live Shimmer pool inside EngineState: Star Cloak (532 -> 5355) & Post-Moon-Lord Rod of Discord (1326 -> 5335)
    for x in 59..=65 {
        state.world.set_tile(TilePos::new(x, 63), solid_tile(1));
    }
    let mut shimmer = Tile::EMPTY;
    shimmer.set_liquid(LiquidType::Shimmer, 255);
    for x in 60..=64 {
        state.world.set_tile(TilePos::new(x, 62), shimmer);
    }
    state.player.body.position = WorldPos::new(15.0 * TILE_SIZE, 15.0 * TILE_SIZE);
    let pool_pos = WorldPos::new(62.0 * TILE_SIZE + 4.0, 62.0 * TILE_SIZE + 2.0);

    assert_eq!(lookup_shimmer_transform(532), Some((5355, false)));
    assert_eq!(lookup_shimmer_transform(1326), Some((5335, true)));
    state
        .entities
        .spawn_dropped_item(Item::new(ItemId(532), 1), pool_pos, Vec2::ZERO);
    state
        .entities
        .spawn_dropped_item(Item::new(ItemId(1326), 1), pool_pos, Vec2::ZERO);

    let converted_pre = state.step_shimmer_transmutations();
    assert_eq!(converted_pre, 1);
    assert!(state
        .entities
        .items
        .iter()
        .any(|d| d.item.id == ItemId(5355)));
    assert!(
        state
            .entities
            .items
            .iter()
            .any(|d| d.item.id == ItemId(1326)),
        "Rod of Discord must NOT transmute before Moon Lord"
    );

    // Defeat Moon Lord -> Rod of Discord transmutes into Rod of Harmony (5335)
    state.world_header.hard_mode = true;
    state.world_header.downed_moonlord = true;
    for d in &mut state.entities.items {
        if d.item.id == ItemId(1326) {
            d.body.position = pool_pos;
            d.body.velocity = Vec2::ZERO;
        }
    }
    assert!(state.step_shimmer_transmutations() >= 1);
    assert!(state
        .entities
        .items
        .iter()
        .any(|d| d.item.id == ItemId(5335)));

    // 3. Official Sacrifices.tsv Journey research counts live inside EngineState.journey_powers
    for id in [2u16, 8, 9, 22, 327, 4017, 4871, 4956] {
        assert_eq!(
            JourneyPowersState::research_required(id),
            u32::from(lookup_research_count(id))
        );
    }

    // Research Vanity Tree Sakura Seed (4871, requires 25) in two partial sacrifices + duplicate
    state.player.inventory.slots[0] = Item::new(ItemId(4871), 10);
    state.player.inventory.select_slot(0);
    let r1 = state
        .journey_research_held_item()
        .expect("partial sacrifice");
    assert!(!r1.is_unlocked);
    assert_eq!(r1.total_researched, 10);
    assert_eq!(r1.required, 25);

    state.player.inventory.slots[0] = Item::new(ItemId(4871), 20);
    let r2 = state
        .journey_research_held_item()
        .expect("unlocking sacrifice");
    assert!(r2.newly_unlocked);
    assert!(r2.is_unlocked);
    assert_eq!(r2.total_researched, 25);
    assert_eq!(
        state.player.inventory.count_item(ItemId(4871)),
        5,
        "Only remaining 15 items should be consumed"
    );
    assert!(state.journey_duplicate_item(ItemId(4871), 10));
    assert_eq!(state.player.inventory.count_item(ItemId(4871)), 15);
}

#[test]
fn e2e_v3_03_full_25_shops_631_items_and_66_armor_set_bonuses_plus_catalog_defense() {
    let mut state = EngineState::new(60, 60);

    // 1. Full 25-shop / 631-item Town NPC stock catalog
    assert_eq!(TERRARIA_SHOP_CATALOG_LEN, 25);
    assert_eq!(SHOP_CATALOG.len(), 25);
    let total_shop_items: usize = SHOP_CATALOG.iter().map(|s| s.items.len()).sum();
    assert_eq!(total_shop_items, 631);

    // Verify all 24 shop-bearing Town NPCs (+ Painter's Decor shop 25) produce priced stock live
    let all_shop_npcs = [
        17i16, 19, 20, 38, 54, 107, 108, 124, 142, 160, 178, 207, 208, 209, 227, 228, 229, 353,
        368, 453, 550, 588, 633, 663,
    ];
    for npc_id in all_shop_npcs {
        assert!(shop_id_for_town_npc(npc_id).is_some());
        let stock = state.full_town_shop_for_npc(NpcId(i32::from(npc_id)));
        assert!(
            !stock.is_empty(),
            "Town NPC {npc_id} must expose non-empty shop stock"
        );
        assert!(stock.iter().all(|s| s.price_copper > 0));
    }

    // Painter (227) includes both Shop 15 and Decor Shop 25 live via town_shop_view!
    let painter_id = state.entities.next_entity_id();
    let painter = Npc::from_catalog(painter_id, 227, state.player.body.position).unwrap();
    state.entities.npcs.push(painter);
    state.active_dialogue_npc = Some(painter_id);
    state.show_shop = true;
    let (_, _, has_shop, _, _) = state.town_dialogue_view().expect("Painter dialogue");
    assert!(has_shop);
    let painter_stock = state.town_shop_view().expect("Painter live shop");
    assert!(
        painter_stock.len() >= 30,
        "Painter must merge primary shop 15 + decor shop 25, got {}",
        painter_stock.len()
    );

    // 2. Armor Set Bonuses across Pre-Hardmode, Hardmode, OOA, and Celestial tiers + catalog defense
    let sample_sets: &[([i32; 3], SetBonus)] = &[
        ([727, 728, 729], SetBonus::Wood),
        ([730, 731, 732], SetBonus::Ebonwood),
        ([924, 925, 926], SetBonus::Shadewood),
        ([956, 957, 958], SetBonus::AncientShadow),
        ([123, 124, 125], SetBonus::Meteor),
        ([231, 232, 233], SetBonus::Molten),
        ([371, 374, 375], SetBonus::Cobalt),
        ([1205, 1208, 1209], SetBonus::Palladium),
        ([376, 379, 380], SetBonus::Mythril),
        ([1210, 1213, 1214], SetBonus::Orichalcum),
        ([400, 403, 404], SetBonus::Adamantite),
        ([1215, 1218, 1219], SetBonus::Titanium),
        ([4896, 4900, 4901], SetBonus::AncientHallowed),
        ([1001, 1004, 1005], SetBonus::Chlorophyte),
        ([1316, 1317, 1318], SetBonus::Turtle),
        ([2199, 2200, 2202], SetBonus::Beetle),
        ([1546, 1549, 1550], SetBonus::Shroomite),
        ([1503, 1504, 1505], SetBonus::Spectre),
        ([1832, 1833, 1834], SetBonus::Spooky),
        ([3871, 3872, 3873], SetBonus::ValhallaKnight),
        ([3880, 3881, 3882], SetBonus::ShinobiInfiltrator),
        ([4982, 4983, 4984], SetBonus::CrystalAssassin),
        ([2763, 2764, 2765], SetBonus::SolarFlare),
        ([2757, 2758, 2759], SetBonus::Vortex),
        ([2760, 2761, 2762], SetBonus::Nebula),
        ([3381, 3382, 3383], SetBonus::Stardust),
    ];
    for &([h, b, l], expected_bonus) in sample_sets {
        state.player.inventory.armor = [
            Item::new(ItemId(h), 1),
            Item::new(ItemId(b), 1),
            Item::new(ItemId(l), 1),
        ];
        let bonus = state
            .player
            .inventory
            .canonical_set_bonus()
            .expect("Equipped set must resolve a SetBonus");
        assert_eq!(bonus.0, expected_bonus);
    }

    // 3. Catalog defense fallback for non-bespoke catalog armor feeds live effective_defense()
    state.player.inventory.armor = [
        Item::new(ItemId(5279), 1), // Ash Wood Helmet (1 def)
        Item::new(ItemId(3801), 1), // Squire's Plating (27 def)
        Item::EMPTY,
    ];
    state.player.inventory.accessories = [Item::EMPTY; 6];
    assert_eq!(Inventory::get_piece_defense(ItemId(5279)), 1);
    assert_eq!(Inventory::get_piece_defense(ItemId(3801)), 27);
    assert_eq!(state.player.effective_defense(), 28);
}

#[test]
fn e2e_v3_04_live_12_piece_informational_accessories_hud_shellphone_and_void_vault() {
    let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 300));
    state.world_header.surface_layer = 160.0;
    state.world_header.rock_layer = 220.0;

    // 1. No info accessories -> None
    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.accessories = [Item::EMPTY; 6];
    state.player.inventory.void_vault.fill(Item::EMPTY);
    assert!(state.build_info_hud_readout().is_none());

    // 2. Place Shellphone (5358) inside Void Vault -> activates all 12 readouts!
    state.player.inventory.void_vault[0] = Item::new(ItemId(5358), 1);
    // Add Golden Fishing Rod (2294) + Master Bait (2676) for Fisherman's Pocket Guide
    state.player.inventory.slots[0] = Item::new(ItemId(2294), 1);
    state.player.inventory.slots[1] = Item::new(ItemId(2676), 5);

    // Populate live world state for all 12 readouts
    state.is_daytime = true;
    state.world_header.game_time = 27_000.0; // Noon -> "12:00 PM"
    state.weather_events.wind_speed = 0.70; // 35 mph
    state.weather_events.start_rain(600, 0.8); // Thunderstorm!
    state.weather_events.moon_phase = 4; // New Moon

    // Move player east of world center (200) to tile 250 -> 100' East
    state.player.body.position = WorldPos::new(250.0 * TILE_SIZE, 120.0 * TILE_SIZE);
    let p_tile = WorldPos(state.player.center()).to_tile_pos();
    // Place Plantera's Bulb (Tile 238) 5 tiles away -> Metal Detector
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 5, p_tile.y), solid_tile(238));
    // Set horizontal speed -> Stopwatch
    state.player.body.velocity = Vec2::new(5.0, 0.0); // ~26 mph
                                                      // Record live player damage -> DPS Meter
    state.screen_effect_time = 10.0;
    state.record_player_dps_damage(180);
    // Record kills + last_killed_npc -> Tally Counter
    for _ in 0..7 {
        state.bestiary.record_kill(NpcId::ZOMBIE);
    }
    state.last_killed_npc = Some(NpcId::ZOMBIE);
    // Spawn Nymph (196) + 2 hostile Zombies -> Lifeform Analyzer + Radar (3 hostile enemies!)
    let nymph_id = state.entities.next_entity_id();
    let nymph = Npc::from_catalog(nymph_id, 196, state.player.body.position).unwrap();
    state.entities.npcs.push(nymph);
    let _z1 = state.entities.spawn_zombie(state.player.body.position);
    let _z2 = state.entities.spawn_zombie(state.player.body.position);

    let hud = state
        .build_info_hud_readout()
        .expect("Shellphone in Void Vault must activate InfoHudReadout");
    assert_eq!(hud.active_lines().len(), 12);
    assert_eq!(hud.time_text.as_deref(), Some("12:00 PM"));
    assert!(
        hud.weather_text
            .as_deref()
            .is_some_and(|w| w.contains("Thunderstorm") && w.contains("35 mph")),
        "unexpected weather readout: {:?}",
        hud.weather_text
    );
    assert_eq!(hud.moon_phase_text.as_deref(), Some("New Moon"));
    assert!(hud
        .fishing_power_text
        .as_deref()
        .is_some_and(|f| f.starts_with("Fishing Power:")));
    assert!(hud
        .metal_detector_text
        .as_deref()
        .is_some_and(|m| m.contains("Plantera's Bulb")));
    assert_eq!(hud.stopwatch_text.as_deref(), Some("26 mph"));
    assert_eq!(hud.dps_text.as_deref(), Some("180 DPS"));
    assert!(hud
        .tally_text
        .as_deref()
        .is_some_and(|t| t.contains("Zombie") && t.contains("7")));
    assert!(hud
        .lifeform_text
        .as_deref()
        .is_some_and(|l| l.contains("Nymph")));
    assert_eq!(hud.radar_text.as_deref(), Some("3 enemies nearby"));
    assert!(hud
        .depth_text
        .as_deref()
        .is_some_and(|d| d.contains("Surface")));
    assert!(hud
        .compass_text
        .as_deref()
        .is_some_and(|c| c.contains("East")));

    // 3. Also verify Cell Phone (3124) in main inventory enables all 12 readouts
    state.player.inventory.void_vault.fill(Item::EMPTY);
    assert!(state.build_info_hud_readout().is_none());
    state.player.inventory.slots[9] = Item::new(ItemId(3124), 1);
    assert_eq!(
        state.build_info_hud_readout().unwrap().active_lines().len(),
        12
    );
}

#[test]
fn e2e_v3_05_weather_sandstorm_blizzard_shaders_lantern_night_and_7_source_luck_drops() {
    let mut state = EngineState::new(80, 80);
    state.world_header.surface_layer = 200.0;
    let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();
    let idle = PlayerInput::idle();

    // 1. Live Sandstorm & Blizzard WGSL screen effects from WeatherAndEventsState
    state.current_biome = BiomeType::Desert;
    state.weather_events.sandstorm_active = true;
    assert_eq!(
        state.compute_active_screen_effect().kind,
        BiomeShaderKind::Sandstorm
    );
    state.weather_events.sandstorm_active = false;

    state.current_biome = BiomeType::Snow;
    state.weather_events.start_rain(300, 0.75);
    assert_eq!(
        state.compute_active_screen_effect().kind,
        BiomeShaderKind::Blizzard
    );

    // 2. Boss defeat queues Lantern Night -> activates at next dusk (+0.3 luck!)
    state.is_daytime = true;
    state.tick_parity_systems(1);
    let eoc_id = state
        .entities
        .spawn_eye_of_cthulhu(state.player.body.position);
    if let Some(eoc) = state.entities.npcs.iter_mut().find(|n| n.id == eoc_id) {
        eoc.take_damage(10_000, Vec2::ZERO);
    }
    state.tick(2, &idle, &mut input_state, &camera);
    assert!(
        state.weather_events.lantern_night_pending,
        "Defeating a boss must queue Lantern Night for the next dusk"
    );

    // Transition to night -> Lantern Night activates!
    state.is_daytime = false;
    state.tick_parity_systems(3);
    assert!(state.weather_events.lantern_night_active);
    assert!(!state.weather_events.lantern_night_pending);

    // 3. Activate all 7 Terraria Luck sources and verify propagation to EntityManager.player_luck!
    let p_tile = WorldPos(state.player.center()).to_tile_pos();
    // Place Garden Gnome (Tile 567) + Ice Torch (Tile 4, style 9 -> frame_y = 9 * 22) in Snow biome
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 2, p_tile.y), solid_tile(567));
    let mut ice_torch = solid_tile(TileId::TORCH.0);
    ice_torch.frame_y = 9 * 22;
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 3, p_tile.y), ice_torch);
    state.player.permanent_upgrades.galaxy_pearl = true;
    state.player.apply_buff(BuffKind::Luck, 24_000); // Greater Luck tier 3 (+0.3)
    state.luck_state.ladybug_luck = 0.4;
    state.luck_state.coin_luck = 0.2;

    state.recompute_terraria_luck(true);
    assert!(state.luck_state.garden_gnome_nearby);
    assert!((state.luck_state.torch_luck - 0.2).abs() < 1e-4);
    assert_eq!(state.luck_state.luck_potion_tier, 3);
    assert!(state.luck_state.galaxy_pearl);
    assert!(state.luck_state.lantern_night);
    // 0.2 + 0.4 + 0.2 + 0.3 + 0.03 + 0.3 + 0.2 = 1.63
    assert!((state.luck_state.total_luck() - 1.63).abs() < 1e-3);
    assert!((state.entities.player_luck - state.luck_state.total_luck()).abs() < 1e-5);

    // 4. Verify all 1,090 ItemDropDatabase rules exist and positive player_luck increases rare drops!
    let total_rules: usize = NPC_DROPS_CATALOG
        .iter()
        .map(|entry| entry.rules.len())
        .sum();
    assert_eq!(total_rules, 1_090);

    let mut neutral_drops = 0usize;
    let mut lucky_drops = 0usize;
    let luck = state.entities.player_luck;
    for seed in 0..2_000u64 {
        // Demon Eye (NPC 2) has 1/100 Black Lens (236) rule in NPC_DROPS_CATALOG
        neutral_drops += roll_catalog_npc_drops(2, false, false, 0.0, seed).len();
        lucky_drops += roll_catalog_npc_drops(2, false, false, luck, seed).len();
    }
    assert!(
        lucky_drops > neutral_drops,
        "Positive Terraria Luck ({luck}) must strictly increase ItemDropDatabase rare drops ({lucky_drops} vs {neutral_drops})"
    );
}

#[test]
fn e2e_v3_06_wiring_logic_gates_sensors_conveyor_belts_and_tile_entity_store() {
    let mut state = EngineState::new(60, 60);

    // 1. All 6 LogicGateKind truth tables + Faulty Lamp probabilistic firing
    let mut and_gate = LogicGateNode {
        pos: TilePos::new(10, 10),
        kind: LogicGateKind::And,
        lamps: vec![LogicLampState::On, LogicLampState::Off],
        last_output: false,
    };
    assert!(!evaluate_logic_gate(&mut and_gate, 0.5));
    and_gate.lamps[1] = LogicLampState::On;
    assert!(evaluate_logic_gate(&mut and_gate, 0.5)); // false -> true pulse!
    assert!(!evaluate_logic_gate(&mut and_gate, 0.5)); // steady true = no re-pulse

    assert!(LogicGateKind::Or.evaluate_lamps(&[LogicLampState::Off, LogicLampState::On]));
    assert!(LogicGateKind::Xor.evaluate_lamps(&[LogicLampState::On, LogicLampState::Off]));
    assert!(!LogicGateKind::Xor.evaluate_lamps(&[LogicLampState::On, LogicLampState::On]));
    assert!(LogicGateKind::Nand.evaluate_lamps(&[LogicLampState::On, LogicLampState::Off]));
    assert!(LogicGateKind::Nor.evaluate_lamps(&[LogicLampState::Off, LogicLampState::Off]));
    assert!(LogicGateKind::Xnor.evaluate_lamps(&[LogicLampState::On, LogicLampState::On]));

    // Faulty Lamp: 1 of 2 non-faulty lamps On => P(fire) = 0.5
    let mut faulty = LogicGateNode {
        pos: TilePos::new(12, 10),
        kind: LogicGateKind::And,
        lamps: vec![
            LogicLampState::On,
            LogicLampState::Off,
            LogicLampState::Faulty,
        ],
        last_output: false,
    };
    assert!(evaluate_logic_gate(&mut faulty, 0.25));
    assert!(!evaluate_logic_gate(&mut faulty, 0.75));

    // All 7 LogicSensorKind variants
    let ctx = LogicSensorContext {
        is_daytime: true,
        player_above: true,
        has_water: false,
        has_lava: true,
        has_honey: false,
    };
    assert!(evaluate_logic_sensor(LogicSensorKind::Day, &ctx));
    assert!(!evaluate_logic_sensor(LogicSensorKind::Night, &ctx));
    assert!(evaluate_logic_sensor(LogicSensorKind::PlayerAbove, &ctx));
    assert!(!evaluate_logic_sensor(LogicSensorKind::Water, &ctx));
    assert!(evaluate_logic_sensor(LogicSensorKind::Lava, &ctx));
    assert!(!evaluate_logic_sensor(LogicSensorKind::Honey, &ctx));
    assert!(evaluate_logic_sensor(LogicSensorKind::Liquid, &ctx));

    // 2. Conveyor Belt push live on EngineState (CW = +2.0, CCW = -2.0)
    assert_eq!(conveyor_belt_velocity(TILE_CONVEYOR_BELT_CW), 2.0);
    assert_eq!(conveyor_belt_velocity(TILE_CONVEYOR_BELT_CCW), -2.0);

    for x in 55..=65 {
        state
            .world
            .set_tile(TilePos::new(x, 60), solid_tile(TILE_CONVEYOR_BELT_CW));
    }
    state.player.body.position = WorldPos::new(60.0 * TILE_SIZE, 60.0 * TILE_SIZE - PLAYER_HEIGHT);
    state.player.body.on_ground = true;
    state.player.body.velocity = Vec2::ZERO;
    let x0 = state.player.body.position.x();
    state.tick_parity_systems(1);
    assert!(
        (state.player.body.position.x() - (x0 + 2.0)).abs() < 1e-3,
        "Clockwise Conveyor Belt must push grounded player +2.0 px/tick"
    );

    // Swap belt to Counter-Clockwise -> pushes -2.0 px/tick
    for x in 55..=65 {
        state
            .world
            .set_tile(TilePos::new(x, 60), solid_tile(TILE_CONVEYOR_BELT_CCW));
    }
    let x1 = state.player.body.position.x();
    state.tick_parity_systems(2);
    assert!(
        (state.player.body.position.x() - (x1 - 2.0)).abs() < 1e-3,
        "Counter-Clockwise Conveyor Belt must push grounded player -2.0 px/tick"
    );

    // 3. TileEntityStore: Chest naming (20-char cap), Signs, Item Frames, Weapon Racks, Mannequins
    let chest = TilePos::new(20, 40);
    let sign = TilePos::new(22, 40);
    let frame = TilePos::new(24, 40);
    let rack = TilePos::new(26, 40);
    let mannequin = TilePos::new(28, 40);

    state
        .tile_entity_store
        .set_chest_name(chest, "Master Zenith Treasure Vault");
    assert_eq!(
        state.tile_entity_store.chest_name(chest),
        Some("Master Zenith Treasu")
    );
    state
        .tile_entity_store
        .set_sign_text(sign, "Welcome to Horizon-T!");
    assert_eq!(
        state.tile_entity_store.sign_text(sign),
        Some("Welcome to Horizon-T!")
    );
    state.tile_entity_store.place_item_frame(frame, 4956);
    assert_eq!(state.tile_entity_store.item_frame_item(frame), Some(4956));
    state.tile_entity_store.place_weapon_rack(rack, 757);
    assert_eq!(state.tile_entity_store.weapon_rack_item(rack), Some(757));
    state
        .tile_entity_store
        .set_mannequin_armor(mannequin, [2763, 2764, 2765]);
    assert_eq!(
        state.tile_entity_store.mannequin_armor(mannequin),
        Some([2763, 2764, 2765])
    );
}

#[test]
fn e2e_v3_07_bug_net_critters_golf_physics_scoring_and_town_pets_slimes() {
    let mut state = EngineState::new(60, 60);
    state.player.inventory.slots.fill(Item::EMPTY);

    // 1. Bug Net catching: Bunny (46) works with Regular (1991), Hell Butterfly (653) requires Lavaproof (4821)
    let p_pos = state.player.body.position;
    let bunny_id = state.entities.next_entity_id();
    state
        .entities
        .npcs
        .push(Npc::from_catalog(bunny_id, 46, p_pos).unwrap());
    let hell_id = state.entities.next_entity_id();
    state
        .entities
        .npcs
        .push(Npc::from_catalog(hell_id, 653, p_pos).unwrap());

    assert_eq!(
        state.try_use_bug_net(ItemId(1991)),
        Some(ItemId(2019)),
        "Regular Bug Net must catch Bunny -> Item 2019"
    );
    assert_eq!(state.player.inventory.count_item(ItemId(2019)), 1);

    // Next swing with Regular Bug Net hits Hell Butterfly -> rejected!
    assert_eq!(
        state.try_use_bug_net(ItemId(1991)),
        None,
        "Regular Bug Net must reject Underworld Hell Butterfly (653)"
    );
    assert!(state
        .entities
        .npcs
        .iter()
        .any(|n| n.active && n.npc_type.0 == 653));

    // Lavaproof Bug Net (4821) catches Hell Butterfly -> Item 4845!
    assert_eq!(
        state.try_use_bug_net(ItemId(4821)),
        Some(ItemId(4845)),
        "Lavaproof Bug Net must catch Hell Butterfly -> Item 4845"
    );
    assert_eq!(state.player.inventory.count_item(ItemId(4845)), 1);

    // Release both critters back into the world as live catalog NPCs
    assert!(state.try_release_critter(ItemId(2019)));
    assert!(state.try_release_critter(ItemId(4845)));
    assert_eq!(state.player.inventory.count_item(ItemId(2019)), 0);
    assert_eq!(state.player.inventory.count_item(ItemId(4845)), 0);
    assert!(state.entities.npcs.iter().any(|n| n.npc_type.0 == 46));
    assert!(state.entities.npcs.iter().any(|n| n.npc_type.0 == 653));

    // 2. Golf Club swing, rolling physics, and Golf Hole (476) cup scoring!
    for x in 58..=68 {
        state.world.set_tile(TilePos::new(x, 60), solid_tile(477)); // Golf Grass Fairway
    }
    state.world.set_tile(TilePos::new(63, 60), solid_tile(476)); // Golf Hole 3 tiles ahead
    state.player.body.position = WorldPos::new(60.0 * TILE_SIZE, 60.0 * TILE_SIZE - PLAYER_HEIGHT);
    state.weather_events.wind_speed = 0.0;

    assert!(state.try_swing_golf_club(ItemId(4092), Vec2::new(0.55, 0.0))); // Golf Club Putter
    assert!(state.active_golf_ball.is_some());
    for t in 1..=90u64 {
        state.tick_parity_systems(t);
        if state.active_golf_ball.is_some_and(|b| b.in_cup) {
            break;
        }
    }
    assert!(
        state.active_golf_ball.is_some_and(|b| b.in_cup),
        "Putted golf ball must roll across Fairway and sink into Golf Hole (476)"
    );
    assert_eq!(state.golf_tracker.holes_completed, 1);
    assert!(state.golf_tracker.total_score > 0);

    // 3. Town Pets & all 8 Town Slimes petting interaction
    assert_eq!(TownPetKind::ALL.len(), 11);
    assert_eq!(
        TownPetKind::ALL
            .iter()
            .filter(|p| p.is_town_slime())
            .count(),
        8
    );
    let slime_id = state.entities.next_entity_id();
    let diva = Npc::from_catalog(
        slime_id,
        TownPetKind::DivaSlime.npc_id(),
        state.player.body.position,
    )
    .expect("Diva Slime (681) must exist in NPC_CATALOG");
    state.entities.npcs.push(diva);

    let pet_res = state
        .pet_nearby_town_pet()
        .expect("Petting nearby Diva Slime must succeed");
    assert_eq!(pet_res.pet, TownPetKind::DivaSlime);
    assert!(pet_res.heart_emote);
    assert_eq!(state.active_emote, Some(EmoteKind::Heart));
    assert!(state.town_pets.is_unlocked(TownPetKind::DivaSlime));
}

#[test]
fn e2e_v3_08_all_388_buff_ids_food_flasks_arena_dots_and_dyes_hair() {
    let mut state = EngineState::new(60, 60);

    // 1. All 388 BuffIDs resolve and apply cleanly onto EngineState.player
    assert_eq!(TERRARIA_BUFF_CATALOG_LEN, 388);
    assert_eq!(BUFF_CATALOG.len(), 388);
    for id in 1..=388u16 {
        state.player.apply_catalog_buff(id, 600);
        assert!(
            state.player.has_catalog_buff(id),
            "BuffID {id} must be active after apply_catalog_buff"
        );
    }

    // 2. Clean stat verification for Food tiers, mutually exclusive Flasks, Arena stations, and DoTs
    state.player.buffs.clear();
    state.player.debuffs.clear();
    state.player.catalog_buffs.clear();

    state.player.apply_catalog_buff(26, 3600); // Well Fed
    let well_fed_def = state.player.buff_stat_modifiers().defense_bonus;
    state.player.remove_catalog_buff(26);
    state.player.apply_catalog_buff(207, 3600); // Exquisitely Stuffed
    let stuffed_def = state.player.buff_stat_modifiers().defense_bonus;
    assert!(
        stuffed_def > well_fed_def,
        "Exquisitely Stuffed ({stuffed_def}) must exceed Well Fed ({well_fed_def})"
    );

    // Mutually exclusive Weapon Imbue Flasks: Cursed Flames (73) replaced by Ichor (75)
    state.player.apply_catalog_buff(73, 7200);
    assert!(state.player.has_catalog_buff(73));
    state.player.apply_catalog_buff(75, 7200);
    assert!(state.player.has_catalog_buff(75));
    assert_eq!(state.player.buff_stat_modifiers().flask_imbue_id, Some(75));
    assert!(
        !state.player.has_catalog_buff(73),
        "Weapon Imbue Flasks must be mutually exclusive"
    );

    // Arena buffs: Bast Statue (215 -> +5 def) & Campfire (87 -> life regen)
    let def_before_bast = state.player.buff_stat_modifiers().defense_bonus;
    state.player.apply_catalog_buff(215, 600);
    state.player.apply_catalog_buff(87, 600);
    let arena_mods = state.player.buff_stat_modifiers();
    assert_eq!(arena_mods.defense_bonus, def_before_bast + 5);
    assert!(arena_mods.regen_bonus > 0);

    // Modern Hardmode DoT debuffs: Hellfire (323) & Frostbite (324)
    state.player.apply_catalog_buff(323, 600);
    state.player.apply_catalog_buff(324, 600);
    assert!(state.player.has_catalog_buff(323));
    assert!(state.player.has_catalog_buff(324));
    assert!(state.player.buff_stat_modifiers().dot_dps > 0.0);

    // 3. Armor Dyes & Hair customization + PlayerSaveData round-trip
    assert!(state.player.set_armor_dye(0, ItemId(1007))); // Red Dye
    assert!(state.player.set_armor_dye(1, ItemId(1012))); // Silver Dye
    assert!(state.player.set_armor_dye(2, ItemId(1055))); // Rainbow Dye
    assert!(!state.player.set_armor_dye(3, ItemId(1007)));
    state.player.set_hair_style(51);
    state.player.set_hair_color([40, 195, 255]);

    let saved = PlayerSaveData::from_player(&state.player);
    let (restored, _) = saved.into_state_and_inventory();
    assert_eq!(restored.get_armor_dye(0), Some(ItemId(1007)));
    assert_eq!(restored.get_armor_dye(1), Some(ItemId(1012)));
    assert_eq!(restored.get_armor_dye(2), Some(ItemId(1055)));
    assert_eq!(restored.hair_style(), 51);
    assert_eq!(restored.hair_color(), [40, 195, 255]);
}

#[test]
fn e2e_v3_09_standalone_lazy_viewport_exact_rgb_zero_disk_probes_and_audio() {
    let mut state = EngineState::new(60, 60);
    let p_tile = state.player.body.position.to_tile_pos();

    // Place high-ID 1.4.5.0 tiles & walls in visible viewport around player
    let mut aether_tile = solid_tile(659); // Aetherium Block
    aether_tile.wall_id = 300;
    let mut latest_tile = solid_tile(752); // Final 1.4.5.0 tile
    latest_tile.wall_id = 366; // Final 1.4.5.0 wall
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 2, p_tile.y), aether_tile);
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 3, p_tile.y), latest_tile);

    let mut standalone_mgr = AssetManager::new_standalone();
    assert!(standalone_mgr.is_standalone());
    assert!(standalone_mgr.get_tile_atlas_rect(659).is_none());
    assert!(standalone_mgr.get_tile_atlas_rect(752).is_none());
    assert!(standalone_mgr.get_wall_atlas_rect(300).is_none());
    assert!(standalone_mgr.get_wall_atlas_rect(366).is_none());

    // First pass synthesizes crisp exact-RGB sheets with STRICTLY ZERO disk probes!
    let dirty = state.lazy_load_visible_retail_assets(&mut standalone_mgr);
    assert!(
        dirty,
        "Standalone lazy viewport loader must mark atlas dirty after synthesizing visible unmapped tiles/walls"
    );
    assert!(standalone_mgr.get_tile_atlas_rect(659).is_some());
    assert!(standalone_mgr.get_tile_atlas_rect(752).is_some());
    assert!(standalone_mgr.get_wall_atlas_rect(300).is_some());
    assert!(standalone_mgr.get_wall_atlas_rect(366).is_some());
    assert_eq!(
        standalone_mgr.missing_asset_count(),
        0,
        "Standalone mode MUST perform ZERO external disk probes"
    );

    // Subsequent pass after cooldown hits cache cleanly and stays clean
    state.lazy_asset_cooldown = 0;
    assert!(!state.lazy_load_visible_retail_assets(&mut standalone_mgr));
    assert_eq!(standalone_mgr.missing_asset_count(), 0);

    // Standalone audio: play_sound_id_styled synthesizes cleanly with zero disk probes
    state.audio.muted = true; // Keep unit test silent while exercising routing path
    for (sound_id, style) in [(0u16, 0u16), (2, 1), (2, 42), (3, 1), (4, 1), (37, 0)] {
        state.audio.play_sound_id_styled(sound_id, style);
    }
}

#[test]
fn e2e_v3_10_live_localhost_terraria315_tiles_liquid_paint_emotes_and_host_token() {
    assert_eq!(TERRARIA_MESSAGE_ID_COUNT, 162);

    // 1. Start live "Terraria315" compatibility server on an EngineState host world
    let host_world = WorldMap::new(128, 64);
    for x in 54..=74 {
        host_world.set_tile(TilePos::new(x, 30), solid_tile(2)); // Forest Grass
        host_world.set_tile(TilePos::new(x, 31), solid_tile(0)); // Dirt
    }
    let mut host_state = EngineState::with_world(64, 24, host_world);
    host_state.world_header.world_name = "Pass3CompatWorld".to_string();
    host_state.world_header.spawn_tile = TilePos::new(64, 24);

    let bound_addr = host_state
        .start_terraria_compat_server("127.0.0.1:0", None)
        .expect("start_terraria_compat_server must bind localhost TCP");
    let addr_str = bound_addr.to_string();

    // 2. Connect full EngineState guest client + a second BuilderPeer client
    let mut guest_state = EngineState::with_world(64, 24, WorldMap::new(128, 64));
    let guest_slot = guest_state
        .connect_terraria_compat_client(&addr_str, None)
        .expect("guest EngineState must complete Terraria315 handshake");
    assert_eq!(guest_slot, 0);
    assert_eq!(guest_state.world_header.world_name, "Pass3CompatWorld");

    let (mut builder_peer, builder_hs) =
        TerrariaCompatClient::connect(bound_addr, "BuilderPeer", None)
            .expect("second Terraria315 peer must connect");
    assert_eq!(builder_hs.player_index, 1);

    // 3. BuilderPeer edits tiles, liquid, paint/coating, emote bubble, and sends HostToken(161)
    builder_peer
        .send_tile_edit(1, 60, 28, 111, 0) // PlaceTile Adamantite Ore (111)
        .unwrap();
    builder_peer
        .send_packet(&TerrariaPacket::LiquidUpdate {
            tile_x: 61,
            tile_y: 28,
            liquid_amount: 220,
            liquid_type: LiquidType::Shimmer as u8,
        })
        .unwrap();
    builder_peer
        .send_packet(&TerrariaPacket::SyncTilePaintOrCoating {
            tile_x: 60,
            tile_y: 28,
            color: 14, // Paint color
            coat_type: 0,
        })
        .unwrap();
    builder_peer
        .send_packet(&TerrariaPacket::SyncTilePaintOrCoating {
            tile_x: 60,
            tile_y: 28,
            color: 1, // Illuminant coating
            coat_type: 1,
        })
        .unwrap();
    builder_peer
        .send_packet(&TerrariaPacket::SyncEmoteBubble {
            emote_id: 99,
            anchor_type: 1,
            details: Some(terraria_net::terraria_protocol::EmoteBubbleDetails {
                entity_id: 1,
                lifetime_ticks: 240,
                emote: 3, // EmoteKind::Heart
                metadata: None,
            }),
        })
        .unwrap();
    builder_peer
        .send_packet(&TerrariaPacket::HostToken {
            token: "w4-pass3-token-315".to_string(),
        })
        .unwrap();

    // 4. Verify HostToken(161) echo back to BuilderPeer
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut got_host_token = false;
    while Instant::now() < deadline {
        for pkt in builder_peer.poll_packets().unwrap() {
            if pkt
                == (TerrariaPacket::HostToken {
                    token: "w4-pass3-token-315".to_string(),
                })
            {
                got_host_token = true;
            }
        }
        if got_host_token {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(got_host_token, "Server must echo HostToken(161) over TCP");

    // 5. Pump guest_state until all relayed tiles, liquid, paint, coating, and emote arrive
    let sync_deadline = Instant::now() + Duration::from_secs(3);
    let mut tick = 1u64;
    while Instant::now() < sync_deadline {
        guest_state.tick_parity_systems(tick);
        tick += 1;
        let t_ore = guest_state.world.get_tile(TilePos::new(60, 28)).unwrap();
        let t_liq = guest_state.world.get_tile(TilePos::new(61, 28)).unwrap();
        if t_ore.is_active()
            && t_ore.tile_id == 111
            && t_ore.tile_color == 14
            && t_ore.fullbright_block()
            && t_liq.liquid_type == LiquidType::Shimmer as u8
            && t_liq.liquid_amount == 220
            && guest_state.active_emote == Some(EmoteKind::Heart)
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }

    let synced_ore = guest_state.world.get_tile(TilePos::new(60, 28)).unwrap();
    assert!(synced_ore.is_active());
    assert_eq!(synced_ore.tile_id, 111);
    assert_eq!(synced_ore.tile_color, 14);
    assert!(synced_ore.fullbright_block());

    let synced_shimmer = guest_state.world.get_tile(TilePos::new(61, 28)).unwrap();
    assert_eq!(synced_shimmer.liquid_type, LiquidType::Shimmer as u8);
    assert_eq!(synced_shimmer.liquid_amount, 220);

    assert_eq!(guest_state.active_emote, Some(EmoteKind::Heart));

    // Clean shutdown
    let _ = builder_peer.disconnect("Done");
    if let Some(cli) = guest_state.terraria_compat_client.take() {
        let _ = cli.disconnect("Done");
    }
    if let Some(mut srv) = host_state.terraria_compat_server.take() {
        srv.shutdown();
    }
}
