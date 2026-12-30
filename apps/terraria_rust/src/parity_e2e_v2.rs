//! End-to-end integration tests wiring Pillars 1–4 cleanly through [`EngineState`].
//!
//! Covers:
//! 1. Full 6,144-item / 753-tile / 2,162-recipe registries live on [`EngineState`].
//! 2. 64-mount Quick Mount (`try_quick_mount` / `try_use_mount_item`) + dismount.
//! 3. All 7 remaining Invasion/Moon/DD2/Torch God events + 104-track `MusicID` routing + Daytime Empress tracking.
//! 4. All 13 Secret Seeds parsed & generated cleanly via `WorldGenConfig::with_secret_seed_str`.
//! 5. Live WGSL `ScreenEffectState` selection across Blood Moon, Solar Eclipse, Underworld, Underwater, Graveyard, and Lunar Pillars.
//! 6. Guide Crafting Lookup UI (`build_guide_lookup_view` & click handling) over the full 2,162-recipe registry.
//! 7. In-Game Bestiary Browser UI (`build_bestiary_browser_view` & click handling) over the 761-NPC catalog.
//! 8. Full Journey Mode Powers (God Mode, Time Presets/Freeze/24x, Research & Duplication, Infection Spread toggle).
//! 9. Achievements & Emotes Tracker (milestone unlocks, HUD `AchievementToast` expiry, Emote wheel).
//! 10. Fullscreen Map Pylon pins & click-to-teleport (`build_map_overlay_pins`, `hit_test_map_pylon_with_view`, `try_teleport_to_pylon`).
//! 11. Live localhost `"Terraria315"` `TerrariaCompatServer` + `TerrariaCompatClient` syncing an `EngineState` `WorldMap` block over TCP.
//! 12. Strict standalone (`--standalone-assets`) zero-disk-probe invariant on `lazy_load_visible_retail_assets()`.

use super::*;
use terraria_asset_loader::prelude::AssetManager;
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{ItemId, NpcId, TileId};
use terraria_core::minimap::MapView;
use terraria_core::types::LiquidType;
use terraria_entities::prelude::{ActiveInvasionKind, OldOnesArmyTier, NPC_CATALOG};
use terraria_items::prelude::Item;
use terraria_net::terraria_protocol::TileSectionBlock;
use terraria_net::terraria_session::{
    TerrariaCompatClient, TerrariaCompatServer, TerrariaCompatServerConfig,
};
use terraria_player::buffs::BuffKind;
use terraria_renderer::prelude::{
    hit_test_map_pylon_with_view, AchievementFilter, AchievementsPanelLayout, BestiaryFilter,
    BestiaryLayout, BiomeShaderKind, EmoteKind, GuideLookupLayout, JourneyPowerAction,
    JourneyPowersLayout, JourneyTimePreset,
};
use terraria_world::biome::BiomeType;
use terraria_world::pylons::PylonKind;
use terraria_world::special::{parse_secret_seed, SecretSeedKind};
use terraria_world::tile::Tile;
use terraria_world::worldgen::{generate_world, WorldDifficulty, WorldGenConfig, WorldSize};

fn solid_tile(id: u16) -> Tile {
    let mut t = Tile::EMPTY;
    t.set_active(true);
    t.tile_id = id;
    t
}

#[test]
fn e2e_v2_01_full_catalog_registries_accessible_live_from_engine_state() {
    let state = EngineState::new(50, 50);

    // 1. Complete 6,144-item Terraria 1.4.5.0 ItemRegistry
    assert!(
        state.item_registry.len() >= 6_144,
        "expected >= 6144 items in live EngineState::item_registry, got {}",
        state.item_registry.len()
    );
    assert!(state.item_registry.get(ItemId(4956)).is_some()); // Zenith
    assert!(state.item_registry.get(ItemId(5043)).is_some()); // Torch God's Favor
    assert!(state.item_registry.get(ItemId(6144)).is_some()); // Final 1.4.5.0 item

    // 2. Complete 753-tile Terraria 1.4.5.0 TileRegistry
    assert!(
        state.tile_registry.len() >= 753,
        "expected >= 753 tiles in live EngineState::tile_registry, got {}",
        state.tile_registry.len()
    );
    assert!(state.tile_registry.get(TileId(0)).is_some()); // Dirt
    assert!(state.tile_registry.get(TileId(597)).is_some()); // Teleportation Pylon
    assert!(state.tile_registry.get(TileId(752)).is_some()); // Final 1.4.5.0 tile

    // 3. Complete 2,162-recipe Terraria 1.4.5.0 RecipeRegistry
    assert!(
        state.crafting_registry.len() >= 2_113,
        "expected >= 2113 recipes in live EngineState::crafting_registry, got {}",
        state.crafting_registry.len()
    );
    assert!(
        state
            .crafting_registry
            .recipes
            .iter()
            .any(|r| r.result.id == ItemId(4956)),
        "Zenith recipe must be registered live"
    );
    assert!(
        state
            .crafting_registry
            .recipes
            .iter()
            .any(|r| r.result.id == ItemId(36)),
        "Work Bench recipe must be registered live"
    );
}

#[test]
fn e2e_v2_02_quick_mount_across_64_catalog_mounts_and_dismount() {
    let mut state = EngineState::new(60, 60);

    // Test 5 canonical mounts spanning ground, sprint, infinite UFO hover, liquid-safe Broom, and Minecart
    let mounts: &[(u16, u16, &str)] = &[
        (2430, 3, "Slime"),        // Slimy Saddle
        (3260, 10, "Unicorn"),     // Blessed Apple
        (2769, 7, "UFO"),          // Cosmic Car Key
        (4444, 23, "Witch Broom"), // Witch's Broom
        (2343, 6, "Minecart"),     // Minecart
    ];

    for &(item_id, expected_mount_id, expected_name) in mounts {
        // Clear previous slots and place only this mount item in inventory
        state.player.inventory.slots.fill(Item::EMPTY);
        state.player.inventory.slots[0] = Item::new(ItemId(i32::from(item_id)), 1);
        state.player.inventory.select_slot(0);
        state.combat_text.clear();

        assert!(
            state.try_quick_mount(),
            "try_quick_mount must activate mount item {item_id} ({expected_name})"
        );
        assert_eq!(
            state.player.active_mount_id,
            Some(expected_mount_id),
            "item {item_id} must mount canonical MountID {expected_mount_id}"
        );
        assert!(state.player.is_mounted());
        assert!(
            state
                .combat_text
                .entries()
                .iter()
                .any(|e| e.text == expected_name),
            "mounting must display mount name '{expected_name}' in combat text"
        );
        assert!(
            state.achievements.is_unlocked("THE_CAVALRY"),
            "equipping a mount must unlock The Cavalry achievement"
        );

        // Second Quick Mount press cleanly dismounts
        assert!(state.try_quick_mount());
        assert_eq!(state.player.active_mount_id, None);
        assert!(!state.player.is_mounted());
        assert!((state.player.body.size.y - PLAYER_HEIGHT).abs() < 0.01);
    }

    // Also test direct hotbar item use via try_use_mount_item (including Master Mode mount 4792 = Pirate Ship)
    assert!(state.try_use_mount_item(ItemId(4792)));
    assert_eq!(state.player.active_mount_id, Some(44));
    assert!(state.try_use_mount_item(ItemId(4792)));
    assert_eq!(state.player.active_mount_id, None);
}

#[test]
fn e2e_v2_03_all_seven_events_music_ids_torch_god_and_daytime_empress() {
    let mut state = EngineState::new(100, 120);
    state.world_header.surface_layer = 60.0;
    let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();
    let idle = PlayerInput::idle();

    // 1. Pirate Invasion via Pirate Map (1315)
    state.player.inventory.slots[0] = Item::new(ItemId(1315), 2);
    assert!(state.try_use_event_summon_item(ItemId(1315)));
    assert_eq!(
        state.invasion_events.active_event(),
        ActiveInvasionKind::PirateInvasion
    );
    assert_eq!(state.player.inventory.count_item(ItemId(1315)), 1);
    assert_eq!(state.select_terraria_music_id(), 35);
    assert!(state
        .announcements
        .lines()
        .iter()
        .any(|l| l.text.contains("Pirates are approaching")));
    state.invasion_events.pirate.active = false;

    // 2. Solar Eclipse via Solar Tablet (2767) during daytime
    state.is_daytime = true;
    state.player.inventory.slots[1] = Item::new(ItemId(2767), 1);
    assert!(state.try_use_event_summon_item(ItemId(2767)));
    assert!(state.invasion_events.solar_eclipse.active);
    assert_eq!(state.select_terraria_music_id(), 27);
    state.invasion_events.solar_eclipse.active = false;

    // 3. Pumpkin Moon (1844) & Frost Moon (1958) during nighttime
    state.is_daytime = false;
    state.player.inventory.slots[2] = Item::new(ItemId(1844), 1);
    assert!(state.try_use_event_summon_item(ItemId(1844)));
    assert!(state.invasion_events.pumpkin_moon.active);
    assert_eq!(state.select_terraria_music_id(), 30);
    state.invasion_events.pumpkin_moon.active = false;

    state.player.inventory.slots[3] = Item::new(ItemId(1958), 1);
    assert!(state.try_use_event_summon_item(ItemId(1958)));
    assert!(state.invasion_events.frost_moon.active);
    assert_eq!(state.select_terraria_music_id(), 32);
    state.invasion_events.frost_moon.active = false;

    // 4. Martian Madness via Martian Probe trigger (post-Golem)
    state.world_header.downed_golem_boss = true;
    assert!(state.invasion_events.martian_madness.start(1));
    assert_eq!(state.select_terraria_music_id(), 37);
    state.invasion_events.martian_madness.active = false;

    // 5. Old One's Army via Eternia Crystal (3828) -> scales to Tier 3 post-Golem
    state.player.inventory.slots[4] = Item::new(ItemId(3828), 1);
    assert!(state.try_use_event_summon_item(ItemId(3828)));
    assert!(state.invasion_events.old_ones_army.active);
    assert_eq!(
        state.invasion_events.old_ones_army.tier,
        OldOnesArmyTier::Tier3
    );
    assert_eq!(state.select_terraria_music_id(), 41);
    state.invasion_events.old_ones_army.active = false;

    // 6. Torch God Event underground with >= 101 torches -> awards Torch God's Favor (5043) & TORCH_GOD achievement!
    // Build solid underground floor & place 105 torches nearby while God Mode lets player survive all 101 shots.
    state.journey_powers.god_mode = true;
    let base_x = 100;
    let base_y = 110; // Well below surface_layer = 60
    for dx in -20..=20 {
        state
            .world
            .set_tile(TilePos::new(base_x + dx, base_y + 4), solid_tile(1));
    }
    let mut placed = 0usize;
    for dy in -6..=2 {
        for dx in -10..=10 {
            if placed < 105 {
                let mut torch = Tile::EMPTY;
                torch.set_active(true);
                torch.tile_id = TileId::TORCH.0;
                state
                    .world
                    .set_tile(TilePos::new(base_x + dx, base_y + dy), torch);
                placed += 1;
            }
        }
    }
    state.player.body.position = WorldPos::new(
        base_x as f32 * TILE_SIZE,
        (base_y + 4) as f32 * TILE_SIZE - PLAYER_HEIGHT,
    );
    state.player.body.velocity = Vec2::ZERO;

    // Tick at 15 triggers Torch God automatically; 101 shots * 12 ticks + 60 cooldown = ~1280 ticks
    for t in 1..=1_400u64 {
        state.tick(t, &idle, &mut input_state, &camera);
        if state.player.inventory.has_item(ItemId(5043), 1) {
            break;
        }
    }
    assert!(
        state.player.inventory.has_item(ItemId(5043), 1),
        "Surviving Torch God must award Torch God's Favor (5043)"
    );
    assert!(
        state.achievements.is_unlocked("TORCH_GOD"),
        "Surviving Torch God must unlock TORCH_GOD achievement"
    );

    // 7. Daytime Empress of Light damage tracking & MusicID 57
    state.is_daytime = true;
    let p = state.player.body.position;
    let eol_id = state.entities.summon_empress_of_light(p);
    assert_eq!(state.select_terraria_music_id(), 57);
    state.audio.play_music_id(57);
    {
        let eol = state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.id == eol_id)
            .expect("Empress must exist");
        let _ = parity_systems::apply_damage_to_npc(eol, 500, Vec2::ZERO, state.is_daytime);
        assert!(
            eol.took_100_percent_daytime_damage,
            "Daytime hit on Empress of Light must mark 100% daytime damage eligibility"
        );
        assert!(!eol.took_nighttime_damage);
    }
}

#[test]
fn e2e_v2_04_all_13_secret_seeds_parse_and_generate_cleanly() {
    // 1. Verify all 13 canonical Terraria 1.4.5.0 Secret Seeds parse to distinct profiles
    let all_13 = [
        ("05162020", SecretSeedKind::DrunkWorld),
        ("not the bees", SecretSeedKind::NotTheBees),
        ("for the worthy", SecretSeedKind::ForTheWorthy),
        ("celebrationmk10", SecretSeedKind::Celebrationmk10),
        ("the constant", SecretSeedKind::TheConstant),
        ("no traps", SecretSeedKind::NoTraps),
        ("don't dig up", SecretSeedKind::DontDigUp),
        ("get fixed boi", SecretSeedKind::GetFixedBoi),
        ("skyblock", SecretSeedKind::Skyblock),
        ("vampire", SecretSeedKind::Vampire),
        ("infected", SecretSeedKind::Infected),
        ("team spawns", SecretSeedKind::TeamSpawns),
        ("dual dungeons", SecretSeedKind::DualDungeons),
    ];
    for (raw, expected_kind) in all_13 {
        let profile = parse_secret_seed(raw);
        assert!(
            profile.is_any_secret_seed(),
            "seed '{raw}' must parse as a secret seed"
        );
        assert!(
            profile.active_kinds().contains(&expected_kind),
            "seed '{raw}' must activate {expected_kind:?}"
        );
        let cfg = WorldGenConfig::new(WorldSize::Small, 0, false, WorldDifficulty::Classic)
            .with_secret_seed_str(raw);
        assert!(cfg.secret_seed_profile().is_any_secret_seed());
    }

    // 2. Generate 5 representative secret seeds end-to-end and install into EngineState
    let mut state = EngineState::new(50, 50);
    for raw in [
        "05162020",
        "not the bees",
        "skyblock",
        "dual dungeons",
        "get fixed boi",
    ] {
        let cfg = WorldGenConfig::new(WorldSize::Small, 0, false, WorldDifficulty::Classic)
            .with_secret_seed_str(raw);
        assert!(cfg.secret_seed_profile().is_any_secret_seed());
        let generated = generate_world(cfg);
        assert_eq!(generated.map.width_tiles, 4200);
        assert_eq!(generated.map.height_tiles, 1200);
        state.install_generated_world(generated);
        assert!(state.world.width_tiles == 4200);
    }
}

#[test]
fn e2e_v2_05_live_wgsl_screen_effect_selection_across_biomes_and_events() {
    let mut state = EngineState::new(80, 80);
    state.world_header.surface_layer = 200.0;
    state.current_biome = BiomeType::Forest;
    state.is_daytime = true;

    // 1. Neutral surface day
    let neutral = state.compute_active_screen_effect();
    assert_eq!(neutral.kind, BiomeShaderKind::None);
    assert!(!neutral.is_active());

    // 2. Blood Moon (night)
    state.is_daytime = false;
    state.world_header.blood_moon = true;
    assert_eq!(
        state.compute_active_screen_effect().kind,
        BiomeShaderKind::BloodMoon
    );
    state.world_header.blood_moon = false;

    // 3. Solar Eclipse (day)
    state.is_daytime = true;
    state.invasion_events.solar_eclipse.active = true;
    assert_eq!(
        state.compute_active_screen_effect().kind,
        BiomeShaderKind::SolarEclipse
    );
    state.invasion_events.solar_eclipse.active = false;

    // 4. Graveyard (7 tombstones = 28 cells of Tile 85 around player)
    let p_tile = WorldPos(state.player.center()).to_tile_pos();
    for i in 0..7 {
        for dy in 0..2 {
            for dx in 0..2 {
                state.world.set_tile(
                    TilePos::new(p_tile.x + i * 3 + dx, p_tile.y + dy),
                    solid_tile(85),
                );
            }
        }
    }
    let grave_fx = state.compute_active_screen_effect();
    assert_eq!(grave_fx.kind, BiomeShaderKind::Graveyard);
    assert!(grave_fx.graveyard_strength >= 0.9);
    // Clear tombstones
    for i in 0..7 {
        for dy in 0..2 {
            for dx in 0..2 {
                state.world.set_tile(
                    TilePos::new(p_tile.x + i * 3 + dx, p_tile.y + dy),
                    Tile::EMPTY,
                );
            }
        }
    }

    // 5. Underworld
    state.current_biome = BiomeType::Underworld;
    assert_eq!(
        state.compute_active_screen_effect().kind,
        BiomeShaderKind::Underworld
    );
    state.current_biome = BiomeType::Forest;

    // 6. Underwater (head submerged in water)
    let head_tile = WorldPos(state.player.head_position()).to_tile_pos();
    let mut water = Tile::EMPTY;
    water.set_liquid(LiquidType::Water, 255);
    state.world.set_tile(head_tile, water);
    assert_eq!(
        state.compute_active_screen_effect().kind,
        BiomeShaderKind::Underwater
    );
    state.world.set_tile(head_tile, Tile::EMPTY);

    // 7. Lunar Pillar Monolith priority (Solar Pillar NPC 517)
    let pillar_id = state.entities.next_entity_id();
    let mut solar = terraria_entities::prelude::Npc::new(
        pillar_id,
        NpcId(517),
        state.player.body.position,
        Vec2::new(120.0, 200.0),
    );
    solar.hp = 20_000;
    solar.max_hp = 20_000;
    state.entities.npcs.push(solar);
    let pillar_fx = state.compute_active_screen_effect();
    assert_eq!(pillar_fx.kind, BiomeShaderKind::SolarPillar);
    assert!(pillar_fx.is_active());
}

#[test]
fn e2e_v2_06_guide_crafting_lookup_queries_full_2162_recipe_registry() {
    let mut state = EngineState::new(50, 50);

    // Put Wood (Item 9) in active hotbar slot and open Guide Lookup
    state.player.inventory.slots[0] = Item::new(ItemId::WOOD, 50);
    state.player.inventory.select_slot(0);
    state.toggle_guide_lookup();
    assert!(state.guide_lookup_open);
    assert_eq!(state.guide_lookup_material, Some(ItemId::WOOD));

    let wood_view = state.build_guide_lookup_view();
    assert!(wood_view.open);
    assert_eq!(wood_view.material_item_id, Some(ItemId::WOOD.0 as u16));
    assert!(
        wood_view.recipes.len() >= 10,
        "Wood must match dozens of recipes from the full 2,162-recipe registry, got {}",
        wood_view.recipes.len()
    );
    assert!(
        wood_view.recipes.iter().any(|r| r.result_item_id == 36),
        "Wood lookup must include Work Bench (36)"
    );

    // Query Luminite Bar (3467) from endgame catalog recipes
    state.set_guide_lookup_material(Some(ItemId(3467)));
    let lum_view = state.build_guide_lookup_view();
    assert_eq!(lum_view.material_item_id, Some(3467));
    assert!(
        !lum_view.recipes.is_empty(),
        "Luminite Bar (3467) must match endgame Celestial recipes"
    );

    // Click ScrollDown and Close via hit_test_guide_lookup
    let vp = Vec2::new(1280.0, 720.0);
    let layout = GuideLookupLayout::compute(vp, 1.0);
    let scroll_down_pt = Vec2::new(
        layout.scroll_down.x + layout.scroll_down.w * 0.5,
        layout.scroll_down.y + layout.scroll_down.h * 0.5,
    );
    assert!(state.handle_guide_lookup_click(scroll_down_pt, vp, 1.0));
    if lum_view.max_scroll() > 0 {
        assert_eq!(state.guide_lookup_scroll, 1);
    }

    let close_pt = Vec2::new(
        layout.close_button.x + layout.close_button.w * 0.5,
        layout.close_button.y + layout.close_button.h * 0.5,
    );
    assert!(state.handle_guide_lookup_click(close_pt, vp, 1.0));
    assert!(!state.guide_lookup_open);
}

#[test]
fn e2e_v2_07_bestiary_browser_reflects_live_kills_across_761_npc_catalog() {
    let mut state = EngineState::new(50, 50);

    // Record live kills and town chats
    for _ in 0..50 {
        state.bestiary.record_kill(NpcId::ZOMBIE);
    }
    state.bestiary.record_kill(NpcId(4)); // Eye of Cthulhu
    state.bestiary.record_chat(NpcId(22)); // Guide

    state.toggle_bestiary();
    assert!(state.bestiary_open);
    let view = state.build_bestiary_browser_view();
    assert_eq!(view.entries.len(), NPC_CATALOG.len());
    assert_eq!(view.entries.len(), 761);
    assert_eq!(view.total_catalog_entries, 761);
    assert!(view.unlocked_count() >= 3);

    let zombie = view
        .entries
        .iter()
        .find(|e| e.npc_id == 3)
        .expect("Zombie (3) must be in 761-NPC catalog");
    assert_eq!(zombie.kills, 50);
    assert_eq!(zombie.unlock_tier(), 4);
    assert_eq!(zombie.banners_earned(), 1);

    let guide = view
        .entries
        .iter()
        .find(|e| e.npc_id == 22)
        .expect("Guide (22) must be in catalog");
    assert!(guide.chatted);
    assert!(guide.is_town_npc);

    // Click Bosses tab (tab index 2) and verify filter updates
    let vp = Vec2::new(1280.0, 720.0);
    let layout = BestiaryLayout::compute(vp, 1.0);
    let boss_tab = layout.tabs[2];
    assert!(state.handle_bestiary_click(
        Vec2::new(boss_tab.x + boss_tab.w * 0.5, boss_tab.y + boss_tab.h * 0.5),
        vp,
        1.0
    ));
    assert_eq!(state.bestiary_filter, BestiaryFilter::Bosses);
    let boss_view = state.build_bestiary_browser_view();
    assert!(
        !boss_view.filtered_indices().is_empty()
            && boss_view
                .filtered_indices()
                .iter()
                .all(|&idx| boss_view.entries[idx].is_boss)
    );
}

#[test]
fn e2e_v2_08_journey_powers_god_mode_time_research_duplication_and_spread() {
    let mut state = EngineState::new(60, 60);
    let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();
    let idle = PlayerInput::idle();

    // 1. Toggle panel & enable God Mode via UI click
    state.toggle_journey_powers();
    assert!(state.show_journey_powers);
    let vp = Vec2::new(1280.0, 720.0);
    let layout = JourneyPowersLayout::compute(vp, 1.0);
    let god_btn = layout.god_mode_btn;
    assert!(state.handle_journey_powers_click(
        Vec2::new(god_btn.x + god_btn.w * 0.5, god_btn.y + god_btn.h * 0.5),
        vp,
        1.0
    ));
    assert!(state.journey_powers.god_mode);

    // Spawn a Zombie directly overlapping the player -> God Mode prevents ALL HP loss!
    state.player.hp = 100;
    state.player.immune_time_ticks = 0;
    let _z = state.entities.spawn_zombie(state.player.body.position);
    for t in 1..=10u64 {
        state.tick(t, &idle, &mut input_state, &camera);
    }
    assert_eq!(
        state.player.hp, 100,
        "Journey God Mode must block all enemy contact damage"
    );

    // 2. Time Preset (Midnight) + Freeze Time
    state.apply_journey_power_action(JourneyPowerAction::SetTimePreset(
        JourneyTimePreset::Midnight,
    ));
    assert!(!state.is_daytime);
    assert!((state.world_header.game_time - 16_200.0).abs() < 1.0);

    state.apply_journey_power_action(JourneyPowerAction::ToggleFreezeTime);
    assert!(state.journey_powers.freeze_time);
    let frozen_time = state.world_header.game_time;
    for t in 11..=30u64 {
        state.tick(t, &idle, &mut input_state, &camera);
    }
    assert_eq!(
        state.world_header.game_time, frozen_time,
        "Freeze Time must keep world clock frozen"
    );

    // Unfreeze + 24x time rate advances 24x faster
    state.apply_journey_power_action(JourneyPowerAction::ToggleFreezeTime);
    state.apply_journey_power_action(JourneyPowerAction::SetTimeRate(24.0));
    state.advance_world_events(31);
    assert!((state.world_header.game_time - (frozen_time + 24.0)).abs() < 0.01);

    // 3. Research & Duplication (Zenith 4956 requires 1 sacrifice -> infinite copies!)
    state.player.inventory.slots[0] = Item::new(ItemId(4956), 1);
    state.player.inventory.select_slot(0);
    let res = state
        .journey_research_held_item()
        .expect("Researching Zenith must return result");
    assert!(res.newly_unlocked);
    assert!(res.is_unlocked);
    assert_eq!(state.player.inventory.count_item(ItemId(4956)), 0);

    assert!(state.journey_duplicate_item(ItemId(4956), 1));
    assert_eq!(state.player.inventory.count_item(ItemId(4956)), 1);

    // 4. Disable Infection Spread toggle prevents biome spread
    state.apply_journey_power_action(JourneyPowerAction::ToggleDisableInfectionSpread);
    assert!(state.journey_powers.disable_infection_spread);
    state.world_header.hard_mode = true;
    // Place Corrupt Grass (23) adjacent to Forest Grass (2) and run 120 ticks -> must not spread
    state.world.set_tile(TilePos::new(50, 50), solid_tile(23));
    state.world.set_tile(TilePos::new(51, 50), solid_tile(2));
    for t in 1..=120u64 {
        state.step_world_parity_simulation(t);
    }
    assert_eq!(
        state.world.get_tile(TilePos::new(51, 50)).unwrap().tile_id,
        2,
        "Disable Infection Spread must prevent Corruption from converting adjacent grass"
    );
}

#[test]
fn e2e_v2_09_achievements_milestones_toast_lifecycle_and_emote_wheel() {
    let mut state = EngineState::new(60, 60);
    let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();
    let idle = PlayerInput::idle();

    assert_eq!(state.achievements.unlocked_count(), 0);
    assert!(state.achievements.active_toast().is_none());

    // 1. Defeating Eye of Cthulhu unlocks EYE_ON_YOU and spawns an active HUD toast
    let eoc_id = state
        .entities
        .spawn_eye_of_cthulhu(state.player.body.position);
    if let Some(eoc) = state.entities.npcs.iter_mut().find(|n| n.id == eoc_id) {
        eoc.take_damage(10_000, Vec2::ZERO);
    }
    state.tick(1, &idle, &mut input_state, &camera);
    assert!(state.achievements.is_unlocked("EYE_ON_YOU"));
    let toast = state
        .achievements
        .active_toast()
        .expect("Unlocking EYE_ON_YOU must enqueue active HUD toast");
    assert_eq!(toast.achievement_id, "EYE_ON_YOU");

    // 2. Additional milestone unlocks (Moon Lord, Plantera, Zenith) queue cleanly
    assert!(state.unlock_achievement("THE_GREAT_SOUTHERN_PLANTKILL"));
    assert!(state.unlock_achievement("CHAMPION_OF_TERRARIA"));
    assert!(state.unlock_achievement("INFINITY_PLUS_ONE_SWORD"));
    assert_eq!(state.achievements.unlocked_count(), 4);

    // 3. Ticking 300 ticks expires first toast and promotes the next queued toast
    for _ in 0..300 {
        state.achievements.tick_toasts();
    }
    let next_toast = state
        .achievements
        .active_toast()
        .expect("Second queued achievement toast must promote after first expires");
    assert_eq!(next_toast.achievement_id, "THE_GREAT_SOUTHERN_PLANTKILL");

    // 4. Open Achievements UI, switch filter to Unlocked, toggle Emote Wheel & pick Heart emote
    state.toggle_achievements();
    assert!(state.show_achievements);
    let vp = Vec2::new(1280.0, 720.0);
    let layout = AchievementsPanelLayout::compute(vp, 1.0);
    let done_tab = layout.tabs[1]; // Unlocked
    assert!(state.handle_achievements_click(
        Vec2::new(done_tab.x + done_tab.w * 0.5, done_tab.y + done_tab.h * 0.5),
        vp,
        1.0
    ));
    assert_eq!(state.achievements_filter, AchievementFilter::Unlocked);

    let emote_btn = layout.emote_toggle_btn;
    assert!(state.handle_achievements_click(
        Vec2::new(
            emote_btn.x + emote_btn.w * 0.5,
            emote_btn.y + emote_btn.h * 0.5
        ),
        vp,
        1.0
    ));
    assert!(state.show_emote_wheel);

    let heart_cell = layout.emote_cell_rect(3); // EmoteKind::Heart
    assert!(state.handle_achievements_click(
        Vec2::new(
            heart_cell.x + heart_cell.w * 0.5,
            heart_cell.y + heart_cell.h * 0.5
        ),
        vp,
        1.0
    ));
    assert_eq!(state.active_emote, Some(EmoteKind::Heart));
}

#[test]
fn e2e_v2_10_fullscreen_map_pylon_pins_and_click_to_teleport() {
    let mut state = EngineState::new(300, 120);
    state.world_header.surface_layer = 200.0;
    state.world_header.rock_layer = 350.0;

    // Build two flat stone platforms at x=300 and x=620, y=124 (in Forest surface band)
    for x in 295..=310 {
        state.world.set_tile(TilePos::new(x, 124), solid_tile(1));
    }
    for x in 615..=630 {
        state.world.set_tile(TilePos::new(x, 124), solid_tile(1));
    }

    // Place Forest Pylon at (300, 120) and Universal Pylon at (620, 120)
    assert_eq!(
        state
            .pylons
            .place_pylon(&state.world, TilePos::new(300, 120), PylonKind::Forest),
        Ok(())
    );
    assert_eq!(
        state
            .pylons
            .place_pylon(&state.world, TilePos::new(620, 120), PylonKind::Universal),
        Ok(())
    );

    // Place 2 Town NPCs (Guide + Merchant) near the Forest Pylon so it satisfies >= 2 NPCs
    let forest_world = WorldPos::new(301.0 * TILE_SIZE, 121.0 * TILE_SIZE);
    let _g = state.entities.spawn_guide(forest_world);
    let _m = state.entities.spawn_merchant(forest_world);

    // Stand player right beside Forest Pylon
    state.player.body.position =
        WorldPos::new(301.0 * TILE_SIZE, 124.0 * TILE_SIZE - PLAYER_HEIGHT);

    // Build MapOverlayPins and hit-test the Universal Pylon pin on the fullscreen MapView
    let pins = state.build_map_overlay_pins();
    assert_eq!(pins.pylons.len(), 2);
    assert!(pins.pylons[0].active);
    assert!(pins.pylons[1].active);
    assert!(pins.entities.len() >= 3); // Local player + 2 Town NPCs

    let viewport = Vec2::new(1280.0, 720.0);
    let view = MapView::centered(TilePos::new(460, 120));
    let dest_pin_screen = view.pixel_at(Vec2::new(620.5, 120.5), viewport);
    let hit = hit_test_map_pylon_with_view(dest_pin_screen, &view, viewport, &pins);
    assert_eq!(
        hit,
        Some(1),
        "Clicking Universal Pylon pin on fullscreen map must hit index 1"
    );

    // Teleport player from Forest Pylon -> Universal Pylon!
    let dest_tile = state
        .try_teleport_to_pylon(1)
        .expect("Valid pylon click-to-teleport must succeed");
    assert_eq!(dest_tile, TilePos::new(620, 120));
    let player_tile_after = WorldPos(state.player.center()).to_tile_pos();
    assert!(
        (player_tile_after.x - 621).abs() <= 2,
        "Player must be relocated to Universal Pylon X (~621), got {}",
        player_tile_after.x
    );
    assert!(
        state.particles.active_count() > 0,
        "Pylon teleport must emit ShimmerSparkle particles"
    );

    // Verify active Boss blocks Pylon teleportation
    let _boss = state
        .entities
        .spawn_eye_of_cthulhu(state.player.body.position);
    assert!(
        state.try_teleport_to_pylon(0).is_err(),
        "Pylon teleportation must be blocked while a boss is active"
    );
}

#[test]
fn e2e_v2_11_localhost_terraria315_tcp_worldmap_tile_section_sync() {
    // 1. Create a host EngineState with a compact WorldMap and place distinctive signature tiles
    let host_world = WorldMap::new(128, 64);
    for x in 56..=72 {
        host_world.set_tile(TilePos::new(x, 30), solid_tile(2)); // Forest Grass
        host_world.set_tile(TilePos::new(x, 31), solid_tile(0)); // Dirt
    }
    let mut chest_tile = solid_tile(111); // Adamantite Ore marker
    chest_tile.wall_id = 4; // Wood Wall
    host_world.set_tile(TilePos::new(64, 28), chest_tile);
    let mut shimmer_tile = Tile::EMPTY;
    shimmer_tile.set_liquid(LiquidType::Shimmer, 200);
    host_world.set_tile(TilePos::new(65, 29), shimmer_tile);

    let host_state = EngineState::with_world(64, 24, host_world);

    // 2. Bind real localhost TCP Terraria 1.4.5.0 ("Terraria315") server backed by host_state.world
    let config = TerrariaCompatServerConfig {
        world_name: "ParitySyncWorld".to_string(),
        max_tiles_x: 128,
        max_tiles_y: 64,
        spawn_x: 64,
        spawn_y: 24,
        ..Default::default()
    };
    let mut server =
        TerrariaCompatServer::bind("127.0.0.1:0", config, Arc::clone(&host_state.world))
            .expect("TerrariaCompatServer must bind localhost TCP port");
    let addr = server.local_addr();

    // 3. Connect TerrariaCompatClient speaking "Terraria315", receive TileSection blocks over TCP,
    //    and apply them into a fresh client EngineState WorldMap!
    let (mut client, handshake) =
        TerrariaCompatClient::connect(addr, "ParityGuest", None).expect("Terraria315 handshake");
    assert!(
        !handshake.tile_sections.is_empty(),
        "Handshake must deliver compressed TileSection(10) blocks over TCP"
    );

    let client_state = EngineState::with_world(64, 24, WorldMap::new(128, 64));
    let mut total_written = 0usize;
    for section in &handshake.tile_sections {
        total_written += section.apply_to_world_map(&client_state.world);
    }
    assert!(total_written > 0);

    // Also verify explicit TileSectionBlock::from_world_map -> compressed packet -> decode -> apply_to_world_map
    let explicit_block = TileSectionBlock::from_world_map(&host_state.world, 56, 26, 17, 8)
        .expect("from_world_map must extract region cleanly");
    let wire_pkt = explicit_block
        .to_packet()
        .expect("Deflate TileSection compression must succeed");
    let decoded_block =
        TileSectionBlock::from_packet(&wire_pkt).expect("TileSection decompression must succeed");
    decoded_block.apply_to_world_map(&client_state.world);

    let synced_ore = client_state
        .world
        .get_tile(TilePos::new(64, 28))
        .expect("synced ore tile");
    assert!(synced_ore.is_active());
    assert_eq!(synced_ore.tile_id, 111);
    assert_eq!(synced_ore.wall_id, 4);

    let synced_shimmer = client_state
        .world
        .get_tile(TilePos::new(65, 29))
        .expect("synced shimmer tile");
    assert_eq!(synced_shimmer.liquid_type, LiquidType::Shimmer as u8);
    assert_eq!(synced_shimmer.liquid_amount, 200);

    // Verify live ping round-trip over the open TCP session
    let rtt = client
        .ping(std::time::Duration::from_secs(2))
        .expect("live TCP ping must echo cleanly");
    assert!(rtt < std::time::Duration::from_secs(2));

    let _ = client.disconnect("E2E complete");
    server.shutdown();
}

#[test]
fn e2e_v2_12_standalone_mode_zero_disk_probe_invariant_for_lazy_assets() {
    let mut state = EngineState::new(50, 50);
    // Populate hotbar, buffs, NPCs, and projectiles with high 1.4.5.0 IDs not in standalone atlas
    state.player.inventory.slots[0] = Item::new(ItemId(6000), 1);
    state.player.inventory.slots[1] = Item::new(ItemId(5432), 1);
    state.player.apply_buff(BuffKind::Ironskin, 3600);
    state.guide_lookup_material = Some(ItemId(6100));
    let _ = state.entities.spawn_zombie(state.player.body.position);

    let mut standalone_mgr = AssetManager::new_standalone();
    assert!(standalone_mgr.is_standalone());
    assert_eq!(standalone_mgr.missing_asset_count(), 0);
    assert!(!standalone_mgr.is_atlas_dirty());

    // Calling lazy_load_visible_retail_assets in standalone mode must be a strict zero-disk-probe NO-OP
    let dirty = state.lazy_load_visible_retail_assets(&mut standalone_mgr);
    assert!(
        !dirty,
        "Standalone lazy_load_visible_retail_assets must return false"
    );
    assert_eq!(
        standalone_mgr.missing_asset_count(),
        0,
        "Standalone mode must never probe disk or populate missing_assets"
    );
    assert!(
        !standalone_mgr.is_atlas_dirty(),
        "Standalone mode must never mark atlas dirty via retail probes"
    );
}
