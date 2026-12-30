//! Pass 4 End-to-End Parity Verification Suite (`parity_e2e_v4`).
//!
//! Covers all Pass 4 features wired into `apps/terraria_rust`:
//! 1. Canonical `ItemId(19) = Gold Bar` and `ItemId(21) = Silver Bar` zero-swap alignment.
//! 2. Universal `6,144`-item weapon/ammo/mana/sound/animation dispatcher (slots `54..=57` priority, Endless Quiver/Pouch).
//! 3. Atomic multi-tile placement & breaking (`Work Bench`, `Chest`, `Furnace`, `Bed`) + `compute_multi_tile_uv_rect`.
//! 4. Sandbox mechanics: Extractinator (`219` / `642`), Pot (`28`) loot + Coin Portal, all 7 Herbs + Staff of Regrowth (`213`).
//! 5. Proximity Arena Station Aura scanner (all 8 station buffs) + Garden Gnome `+0.2` Luck.
//! 6. Bed (`Tile 79`) `5x` sleep time acceleration, `1.5x` HP regen, wake on movement/damage, and persistent spawn override across respawn.
//! 7. Pass 4 Worldgen 5 new structures (Floating Islands + Skyware Chests, Sword Shrine, 6 Dungeon Biome Chests, Shadow Chests, Gem Trees) + determinism.
//! 8. NPC & Projectile sprite frame animation stepping + NPC death `GorePiece` physics, bounce, fade, and `128` cap.
//! 9. Live `WorldRenderOptions` views: Boss Health Bar, Invasion Banner (with OOA Eternia Crystal bar), and Weather Visual State.
//! 10. Net `TERRARIA_ACTIVE_MESSAGE_ID_COUNT == 155` (7 unused `Raw`) + real localhost TCP relay of Sign/Lock/Party/Golf/Luck/Shimmer packets.
//! 11. Standalone zero-disk-probe invariant preserved for tiles, walls, moons, backgrounds, gores, and audio.

use std::time::{Duration, Instant};

use glam::Vec2;
use terraria_asset_loader::prelude::{AssetManager, AtlasRect};
use terraria_core::constants::TILE_SIZE;
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{ItemId, NpcId, ProjectileId};
use terraria_crafting::prelude::RecipeRegistry;
use terraria_crafting::shimmer::{ShimmerProgress, ShimmerTransmuter};
use terraria_entities::ammo::{
    find_matching_ammo_slot, AMMO_ARROW, AMMO_BULLET, AMMO_DART, AMMO_ROCKET,
};
use terraria_entities::invasion_events::OldOnesArmyTier;
use terraria_entities::manager::{GorePiece, MAX_GORE_PIECES};
use terraria_entities::npc::Npc;
use terraria_entities::projectile::Projectile;
use terraria_entities::sprite_frames::{
    npc_sprite_frame_count, proj_sprite_frame_count, NPC_FRAME_COUNT, PROJ_FRAME_COUNT,
};
use terraria_items::full_catalog::lookup_catalog_item;
use terraria_items::item_use_catalog::{
    classify_item_action, resolve_item_use_profile, ItemActionKind,
};
use terraria_items::prelude::{Item, ItemRegistry};
use terraria_net::terraria_protocol::{
    is_unused_message_id, MessageId, TerrariaPacket, TERRARIA_ACTIVE_MESSAGE_ID_COUNT,
    TERRARIA_MESSAGE_ID_COUNT,
};
use terraria_net::terraria_session::TerrariaCompatClient;
use terraria_player::controller::PlayerInput;
use terraria_renderer::camera::Camera2D;
use terraria_renderer::prelude::{compute_multi_tile_uv_rect, gore_fade_alpha};
use terraria_world::biome::BiomeType;
use terraria_world::interaction::{place_multi_tile_object, TileInteractionManager};
use terraria_world::sandbox_mechanics::{
    extractinate_item, is_herb_blooming, roll_pot_loot, HerbKind, BED_SLEEP_REGEN_MULT,
    BED_SLEEP_TIME_SCALE, HEART_LANTERN_STYLE, STAR_IN_A_BOTTLE_STYLE,
};
use terraria_world::tile::Tile;
use terraria_world::world_map::WorldMap;
use terraria_world::worldgen::{generate_world, WorldDifficulty, WorldGenConfig, WorldSize};

use crate::multiplayer_persistence::KNOCKOUT_TICKS;
use crate::parity_systems::BedInteraction;
use crate::{EngineState, InputState};

fn solid_tile(tile_id: u16) -> Tile {
    let mut t = Tile::EMPTY;
    t.set_active(true);
    t.tile_id = tile_id;
    t
}

fn flat_test_state() -> EngineState {
    let world = WorldMap::new(160, 80);
    for x in 0..160 {
        for y in 40..80 {
            world.set_tile(TilePos::new(x, y), solid_tile(1));
        }
    }
    let mut state = EngineState::with_world(80, 38, world);
    state.world_header.surface_layer = 40.0;
    state.world_header.rock_layer = 60.0;
    state.world_header.spawn_tile = TilePos::new(80, 40);
    state.spawn_pos = WorldPos::new(80.0 * TILE_SIZE, 40.0 * TILE_SIZE - 42.0);
    state.player.body.position = state.spawn_pos;
    state.player.body.on_ground = true;
    state.audio.muted = true;
    state
}

fn wait_for_tcp_packet<F>(
    client: &mut TerrariaCompatClient,
    timeout: Duration,
    predicate: F,
) -> TerrariaPacket
where
    F: Fn(&TerrariaPacket) -> bool,
{
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        for pkt in client.poll_packets().expect("TCP poll must succeed") {
            if predicate(&pkt) {
                return pkt;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Timed out waiting for expected TerrariaPacket over localhost TCP");
}

#[test]
fn test_v4_canonical_gold_silver_bar_ids_zero_swap() {
    // 1. Item catalog & runtime registry: 19 = Gold Bar, 21 = Silver Bar
    let gold_cat = lookup_catalog_item(19).expect("Item 19 must exist in catalog");
    let silver_cat = lookup_catalog_item(21).expect("Item 21 must exist in catalog");
    assert_eq!(gold_cat.name, "Gold Bar");
    assert_eq!(silver_cat.name, "Silver Bar");

    let items = ItemRegistry::new();
    assert_eq!(items.get(ItemId(19)).unwrap().name, "Gold Bar");
    assert_eq!(items.get(ItemId(21)).unwrap().name, "Silver Bar");

    // 2. Crafting registry: Gold Ore (13) -> Gold Bar (19), Silver Ore (14) -> Silver Bar (21)
    let recipes = RecipeRegistry::new();
    let gold_bar_recipe = recipes
        .recipes
        .iter()
        .find(|r| r.result.id == ItemId(19) && r.ingredients.iter().any(|i| i.id == ItemId(13)))
        .expect("Gold Bar (19) recipe from Gold Ore (13) must exist");
    assert_eq!(gold_bar_recipe.result.id, ItemId(19));

    let silver_bar_recipe = recipes
        .recipes
        .iter()
        .find(|r| r.result.id == ItemId(21) && r.ingredients.iter().any(|i| i.id == ItemId(14)))
        .expect("Silver Bar (21) recipe from Silver Ore (14) must exist");
    assert_eq!(silver_bar_recipe.result.id, ItemId(21));

    // Throne (355) requires 30 Gold Bar (19) + 20 Silk (225)
    let throne_recipe = recipes
        .recipes
        .iter()
        .find(|r| r.result.id == ItemId(355))
        .expect("Throne (355) recipe must exist");
    assert!(
        throne_recipe
            .ingredients
            .iter()
            .any(|i| i.id == ItemId(19) && i.stack == 30),
        "Throne (355) must require 30 Gold Bar (ItemId 19)"
    );

    // 3. Shimmer decrafting Gold Bar (19) -> Gold Ore (13), Silver Bar (21) -> Silver Ore (14)
    let gold_decraft = ShimmerTransmuter::transmute(
        Item::new(ItemId(19), 1),
        ShimmerProgress::default(),
        &recipes,
    )
    .expect("Gold Bar (19) must decraft in Shimmer");
    assert!(
        gold_decraft.iter().any(|i| i.id == ItemId(13)),
        "Gold Bar (19) must decraft into Gold Ore (13)"
    );
    let silver_decraft = ShimmerTransmuter::transmute(
        Item::new(ItemId(21), 1),
        ShimmerProgress::default(),
        &recipes,
    )
    .expect("Silver Bar (21) must decraft in Shimmer");
    assert!(
        silver_decraft.iter().any(|i| i.id == ItemId(14)),
        "Silver Bar (21) must decraft into Silver Ore (14)"
    );

    // 4. Session crafting UI grouped ingredient label for Silver/Tungsten Bar (ItemId 21)
    let mut state = flat_test_state();
    let p_tile = state.player.body.position.to_tile_pos();
    state
        .world
        .set_tile(TilePos::new(p_tile.x + 1, p_tile.y), solid_tile(16)); // Iron Anvil
    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.slots[0] = Item::new(ItemId(21), 20); // Silver Bar
    state.player.inventory.slots[1] = Item::new(ItemId::WOOD, 20);
    let view = state.session_crafting_view(0);
    let silver_pick_row = view
        .rows
        .iter()
        .find(|r| r.item == ItemId::SILVER_PICKAXE)
        .expect("Silver Pickaxe must appear in session crafting with Silver Bar (21)");
    assert!(
        silver_pick_row
            .ingredients
            .contains("Silver or tungsten bar"),
        "Grouped Silver Bar (21) label must say 'Silver or tungsten bar', got: {}",
        silver_pick_row.ingredients
    );
}

#[test]
fn test_v4_universal_6144_item_weapon_ammo_sound_animation() {
    let mut state = flat_test_state();
    let cursor = WorldPos::new(
        state.player.center().x + 160.0,
        state.player.center().y - 12.0,
    );
    let target_tile = cursor.to_tile_pos();

    // 1. Arrow ammo priority: ammo slot 56 (Flaming Arrow 41) beats pack slot 0 (Wooden Arrow 40)
    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.ammo.fill(Item::EMPTY);
    state.player.inventory.slots[0] = Item::new(ItemId(40), 25); // Wooden Arrow in main pack
    state.player.inventory.ammo[2] = Item::new(ItemId(41), 10); // Flaming Arrow in ammo slot 56
    assert_eq!(
        find_matching_ammo_slot(&state.player.inventory, AMMO_ARROW)
            .unwrap()
            .0,
        56
    );
    let bow_profile = resolve_item_use_profile(3516); // Gold Bow
    let bow_out = state.dispatch_universal_item_use(ItemId(3516), cursor, target_tile, false, 1);
    assert!(bow_out.used);
    assert_eq!(bow_out.consumed_ammo_slot, Some(56));
    assert_eq!(bow_out.spawned_projectile, Some(ProjectileId(2))); // Fire Arrow (2)
    assert_eq!(state.player.inventory.ammo[2].stack, 9);
    assert_eq!(state.player.inventory.slots[0].stack, 25);
    assert!(state.player.use_anim_ticks > 0);
    assert_eq!(state.player.active_use_style, bow_profile.use_style);
    assert_eq!(state.player.active_use_item_id, 3516);
    assert!(bow_out.use_sound_item > 0);

    // 2. Endless Quiver (3103) in ammo slot 54 must NOT be consumed on fire
    state.player.inventory.ammo[0] = Item::new(ItemId(3103), 1);
    let endless_bow =
        state.dispatch_universal_item_use(ItemId(3516), cursor, target_tile, false, 2);
    assert!(endless_bow.used);
    assert_eq!(endless_bow.consumed_ammo_slot, Some(54));
    assert!(endless_bow.resolved_ammo.unwrap().is_endless());
    assert_eq!(
        state.player.inventory.ammo[0].stack, 1,
        "Endless Quiver must never be consumed"
    );

    // 3. Bullet resolution: Minishark (98) with Endless Musket Pouch (3104) & Crystal Bullet (515)
    state.player.inventory.ammo.fill(Item::EMPTY);
    state.player.inventory.ammo[1] = Item::new(ItemId(515), 15); // Crystal Bullet -> proj 89
    assert_eq!(
        find_matching_ammo_slot(&state.player.inventory, AMMO_BULLET)
            .unwrap()
            .0,
        55
    );
    let gun_out = state.dispatch_universal_item_use(ItemId(98), cursor, target_tile, false, 3);
    assert!(gun_out.used);
    assert_eq!(gun_out.consumed_ammo_slot, Some(55));
    assert_eq!(gun_out.spawned_projectile, Some(ProjectileId(89)));
    assert_eq!(state.player.inventory.ammo[1].stack, 14);

    state.player.inventory.ammo[0] = Item::new(ItemId(3104), 1); // Endless Musket Pouch
    let endless_gun = state.dispatch_universal_item_use(ItemId(98), cursor, target_tile, false, 4);
    assert!(endless_gun.used);
    assert!(endless_gun.resolved_ammo.unwrap().is_endless());
    assert_eq!(state.player.inventory.ammo[0].stack, 1);

    // 4. Rocket Launcher (759) + Rocket III (773 -> proj 140)
    state.player.inventory.ammo.fill(Item::EMPTY);
    state.player.inventory.ammo[3] = Item::new(ItemId(773), 5);
    assert_eq!(
        find_matching_ammo_slot(&state.player.inventory, AMMO_ROCKET)
            .unwrap()
            .0,
        57
    );
    let rocket_out = state.dispatch_universal_item_use(ItemId(759), cursor, target_tile, false, 5);
    assert!(rocket_out.used);
    assert_eq!(rocket_out.consumed_ammo_slot, Some(57));
    assert_eq!(rocket_out.spawned_projectile, Some(ProjectileId(140)));
    assert_eq!(state.player.inventory.ammo[3].stack, 4);

    // 5. Dart Rifle (3008) + Ichor Dart (3011 -> proj 479)
    state.player.inventory.ammo.fill(Item::EMPTY);
    state.player.inventory.ammo[0] = Item::new(ItemId(3011), 8);
    assert_eq!(
        find_matching_ammo_slot(&state.player.inventory, AMMO_DART)
            .unwrap()
            .0,
        54
    );
    let dart_out = state.dispatch_universal_item_use(ItemId(3008), cursor, target_tile, false, 6);
    assert!(dart_out.used);
    assert_eq!(dart_out.consumed_ammo_slot, Some(54));
    assert_eq!(dart_out.spawned_projectile, Some(ProjectileId(479)));
    assert_eq!(state.player.inventory.ammo[0].stack, 7);

    // 6. Magic weapon (Last Prism 3541) consumes mana and blocks cast when OOM
    state.player.max_mana = 100;
    state.player.mana = 20;
    let magic_profile = resolve_item_use_profile(3541);
    let magic_out = state.dispatch_universal_item_use(ItemId(3541), cursor, target_tile, false, 7);
    assert!(magic_out.used);
    assert!(matches!(
        magic_out.action,
        ItemActionKind::MagicWeapon { .. }
    ));
    assert!(state.player.mana < 20, "Magic weapon must consume mana");
    assert_eq!(state.player.active_use_item_id, 3541);
    assert_eq!(state.player.active_use_style, magic_profile.use_style);

    state.player.mana = 0;
    let oom_out = state.dispatch_universal_item_use(ItemId(3541), cursor, target_tile, false, 8);
    assert!(
        !oom_out.used,
        "Magic weapon must refuse firing when out of mana"
    );
    assert!(classify_item_action(4956) != ItemActionKind::Generic); // Zenith
}

#[test]
fn test_v4_atomic_multi_tile_place_and_break_with_uv_slicing() {
    let mut state = flat_test_state();
    // Solid floor is at y=40; place 4 iconic multi-tile furniture items atomically via dispatcher
    // Work Bench (Item 36 -> Tile 18, 2x1), Chest (Item 48 -> Tile 21, 2x2),
    // Furnace (Item 33 -> Tile 17, 3x2), Bed (Item 224 -> Tile 79, 4x2)
    let specs: &[(u16, u16, TilePos, i32, i32)] = &[
        (36, 18, TilePos::new(60, 39), 2, 1),
        (48, 21, TilePos::new(64, 38), 2, 2),
        (33, 17, TilePos::new(68, 38), 3, 2),
        (224, 79, TilePos::new(73, 38), 4, 2),
    ];

    let sheet_rect = AtlasRect {
        u0: 0.0,
        v0: 0.0,
        u1: 256.0 / 1024.0,
        v1: 256.0 / 1024.0,
        pixel_x: 0,
        pixel_y: 0,
        width: 256,
        height: 256,
    };

    for &(item_id, tile_id, origin, w, h) in specs {
        state.player.inventory.slots[0] = Item::new(ItemId(i32::from(item_id)), 1);
        let cursor = WorldPos::new(origin.x as f32 * TILE_SIZE, origin.y as f32 * TILE_SIZE);
        let placed =
            state.dispatch_universal_item_use(ItemId(i32::from(item_id)), cursor, origin, true, 1);
        assert!(
            placed.used,
            "Multi-tile item {item_id} (tile {tile_id}) must place atomically"
        );
        assert_eq!(placed.placed_multi_tile, Some((origin, tile_id)));

        // Verify all sub-tiles are active with distinct sliced UVs via compute_multi_tile_uv_rect
        let mut seen_uvs = Vec::new();
        for dy in 0..h {
            for dx in 0..w {
                let p = TilePos::new(origin.x + dx, origin.y + dy);
                let t = state.world.get_tile(p).unwrap();
                assert!(
                    t.is_active(),
                    "Sub-tile ({dx},{dy}) of tile {tile_id} must be active"
                );
                assert_eq!(t.tile_id, tile_id);
                let uv = compute_multi_tile_uv_rect(
                    sheet_rect, tile_id, t.frame_x, t.frame_y, 1024.0, 1024.0,
                );
                assert!(uv[2] > uv[0] && uv[3] > uv[1], "UV rect must be valid");
                assert!(
                    !seen_uvs.contains(&uv),
                    "Every sub-tile ({dx},{dy}) of tile {tile_id} must slice a unique UV"
                );
                seen_uvs.push(uv);
            }
        }

        // Break atomically from the bottom-right sub-tile using Copper Pickaxe (3509)
        let hit_corner = TilePos::new(origin.x + w - 1, origin.y + h - 1);
        let broken = state.dispatch_universal_item_use(ItemId(3509), cursor, hit_corner, true, 2);
        assert!(broken.used);
        assert_eq!(broken.broken_multi_tile, Some((origin, tile_id)));

        for dy in 0..h {
            for dx in 0..w {
                let p = TilePos::new(origin.x + dx, origin.y + dy);
                assert!(
                    !state.world.get_tile(p).unwrap().is_active(),
                    "Sub-tile ({dx},{dy}) of tile {tile_id} must clear atomically"
                );
            }
        }
    }
}

#[test]
fn test_v4_sandbox_extractinator_pots_and_herbs() {
    let mut state = flat_test_state();

    // 1. Extractinator (Tile 219) & Chlorophyte Extractinator (Tile 642)
    let ext_pos = TilePos::new(70, 37);
    let chloro_pos = TilePos::new(75, 37);
    assert!(place_multi_tile_object(&state.world, ext_pos, 219, 0));
    assert!(place_multi_tile_object(&state.world, chloro_pos, 642, 0));

    state.player.inventory.slots.fill(Item::EMPTY);
    state.player.inventory.slots[0] = Item::new(ItemId(424), 5); // Silt
    state.player.inventory.slots[1] = Item::new(ItemId(1103), 5); // Slush
    state.player.inventory.slots[2] = Item::new(ItemId(3347), 5); // Desert Fossil

    let silt_out = state
        .try_use_extractinator(ext_pos, ItemId(424), 10)
        .expect("Silt must extractinate on Tile 219");
    assert!(!silt_out.is_empty());
    assert_eq!(state.player.inventory.count_item(ItemId(424)), 4);

    let slush_out = state
        .try_use_extractinator(ext_pos, ItemId(1103), 11)
        .expect("Slush must extractinate on Tile 219");
    assert!(!slush_out.is_empty());

    let fossil_out = state
        .try_use_extractinator(chloro_pos, ItemId(3347), 12)
        .expect("Desert Fossil must extractinate on Chlorophyte Tile 642");
    assert!(!fossil_out.is_empty());

    // Verify Hardmode Chlorophyte Extractinator yields Hardmode ores
    let mut saw_hm_ore = false;
    for seed in 0..300u64 {
        if let Some(drops) = extractinate_item(424, true, true, seed) {
            if drops
                .iter()
                .any(|&(id, _)| matches!(id, 364..=366 | 1104..=1106))
            {
                saw_hm_ore = true;
                break;
            }
        }
    }
    assert!(
        saw_hm_ore,
        "Chlorophyte Extractinator in Hardmode must drop Hardmode ores"
    );

    // 2. Pot Breaking (Tile 28) + Coin Portal trigger
    let pot_pos = TilePos::new(84, 38);
    assert!(place_multi_tile_object(&state.world, pot_pos, 28, 0));
    let pot_res = state
        .handle_pot_break(TilePos::new(pot_pos.x + 1, pot_pos.y + 1), 77)
        .expect("Breaking Pot (Tile 28) must roll loot");
    assert!(!pot_res.items.is_empty());
    for dy in 0..2 {
        for dx in 0..2 {
            assert!(
                !state
                    .world
                    .get_tile(TilePos::new(pot_pos.x + dx, pot_pos.y + dy))
                    .unwrap()
                    .is_active(),
                "Pot 2x2 footprint must clear atomically"
            );
        }
    }

    // Find a deterministic tick that triggers a Coin Portal on Pot break
    let mut portal_tick = None;
    for candidate in 0..5_000u64 {
        let seed = terraria_items::loot::mix_seed(
            candidate
                ^ ((pot_pos.x as u64).wrapping_shl(24))
                ^ (pot_pos.y as u64)
                ^ (state.world_header.world_id as u64),
        );
        if roll_pot_loot(BiomeType::Forest, pot_pos.y, 40, false, seed).spawn_coin_portal {
            portal_tick = Some(candidate);
            break;
        }
    }
    let portal_tick = portal_tick.expect("Deterministic Coin Portal tick must exist");
    assert!(place_multi_tile_object(&state.world, pot_pos, 28, 0));
    let portal_res = state
        .handle_pot_break(pot_pos, portal_tick)
        .expect("Coin Portal pot break must succeed");
    assert!(portal_res.spawn_coin_portal);
    assert!(portal_res
        .items
        .iter()
        .any(|&(id, qty)| id == 73 && qty >= 5));
    assert!(
        state
            .announcements
            .lines()
            .iter()
            .any(|l| l.text.contains("Coin Portal")),
        "Coin Portal must emit chat announcement"
    );

    // 3. All 7 Herbs blooming rules + Staff of Regrowth (Item 213) bonus yield
    assert!(is_herb_blooming(
        HerbKind::Daybloom,
        true,
        false,
        false,
        false,
        12_000.0
    ));
    assert!(is_herb_blooming(
        HerbKind::Moonglow,
        false,
        false,
        false,
        false,
        6_000.0
    ));
    assert!(is_herb_blooming(
        HerbKind::Blinkroot,
        true,
        false,
        false,
        false,
        0.0
    ));
    assert!(is_herb_blooming(
        HerbKind::Deathweed,
        false,
        false,
        true,
        false,
        6_000.0
    ));
    assert!(is_herb_blooming(
        HerbKind::Waterleaf,
        true,
        true,
        false,
        false,
        12_000.0
    ));
    assert!(is_herb_blooming(
        HerbKind::Fireblossom,
        true,
        false,
        false,
        false,
        45_000.0
    ));
    assert!(is_herb_blooming(
        HerbKind::Shiverthorn,
        false,
        false,
        false,
        false,
        0.0
    ));

    state.is_daytime = true;
    state.world_header.game_time = 12_000.0;
    let herb_tile_a = TilePos::new(90, 39);
    let mut daybloom = solid_tile(83); // Mature herb
    daybloom.frame_x = 0; // style 0 = Daybloom
    state.world.set_tile(herb_tile_a, daybloom);
    let bare_harvest = state
        .handle_herb_harvest(herb_tile_a, ItemId(3509))
        .expect("Daybloom harvest without Staff of Regrowth");
    assert_eq!(bare_harvest, (313, 1, 307, 2));

    let herb_tile_b = TilePos::new(91, 39);
    state.world.set_tile(herb_tile_b, daybloom);
    let staff_harvest = state
        .handle_herb_harvest(herb_tile_b, ItemId(213))
        .expect("Daybloom harvest with Staff of Regrowth (213)");
    assert_eq!(staff_harvest, (313, 2, 307, 4));
}

#[test]
fn test_v4_proximity_station_auras_and_garden_gnome_luck() {
    let mut state = flat_test_state();
    // Add ceiling at y=30 for hanging lanterns
    for x in 60..100 {
        state.world.set_tile(TilePos::new(x, 30), solid_tile(1));
    }

    // Place all 8 arena buff stations + Garden Gnome within 50 tiles of player at (80, 38)
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(66, 38),
        215,
        0
    )); // Campfire -> 87
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(70, 31),
        42,
        HEART_LANTERN_STYLE
    )); // Heart Lantern -> 89
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(72, 31),
        42,
        STAR_IN_A_BOTTLE_STYLE
    )); // Star in a Bottle -> 100
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(74, 37),
        506,
        0
    )); // Bast Statue -> 215
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(77, 36),
        27,
        0
    )); // Sunflower -> 146
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(83, 39),
        372,
        0
    )); // Peace Candle -> 157
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(85, 39),
        49,
        0
    )); // Water Candle -> 86
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(87, 39),
        646,
        0
    )); // Shadow Candle -> 350
    assert!(place_multi_tile_object(
        &state.world,
        TilePos::new(90, 38),
        567,
        0
    )); // Garden Gnome -> +0.2 Luck

    let baseline_luck = state.entities.player_luck;
    state.tick_parity_systems(60);

    for &buff_id in &[86u16, 87, 89, 100, 146, 157, 215, 350] {
        assert!(
            state.player.has_catalog_buff(buff_id),
            "Player must receive proximity aura buff {buff_id}"
        );
    }
    assert!(state.luck_state.garden_gnome_nearby);
    assert!(
        (state.entities.player_luck - (baseline_luck + 0.2)).abs() < 1e-4,
        "Garden Gnome must boost live player_luck by +0.2 (was {baseline_luck}, now {})",
        state.entities.player_luck
    );
}

#[test]
fn test_v4_bed_sleep_5x_time_regen_wake_and_spawn_override() {
    let mut state = flat_test_state();
    let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();

    // Place a 4x2 Bed (Tile 79) at (96, 38) resting on solid floor y=40
    let bed_origin = TilePos::new(96, 38);
    assert!(place_multi_tile_object(&state.world, bed_origin, 79, 0));

    // 1. Right-click outer/foot side (col 2 -> x=98) sets persistent spawn override
    let foot_res = state.interact_with_bed(TilePos::new(bed_origin.x + 2, bed_origin.y + 1));
    assert_eq!(foot_res, Some(BedInteraction::SetSpawn(bed_origin)));
    assert_eq!(state.player.spawn_override, Some(bed_origin));
    assert!(
        state
            .announcements
            .lines()
            .iter()
            .any(|l| l.text == "Spawn point set!"),
        "Setting bed spawn must announce 'Spawn point set!'"
    );

    // 2. Measure awake vs sleeping time progression & HP regeneration
    state.world_header.game_time = 10_000.0;
    state.is_daytime = true;
    state.player.max_hp = 400;
    state.player.hp = 100;
    state.player.health_regen_time = 3600;
    state.player.health_regen_count = 0;

    let mut awake_state = state.clone_for_bed_comparison();
    // Run 120 ticks awake vs 120 ticks sleeping
    let head_res = state.interact_with_bed(TilePos::new(bed_origin.x, bed_origin.y));
    assert_eq!(head_res, Some(BedInteraction::EnteredSleep(bed_origin)));
    assert!(state.player.is_sleeping);

    let time_start = state.world_header.game_time;
    let awake_time_start = awake_state.world_header.game_time;
    let hp_start = state.player.hp;
    for t in 1..=120u64 {
        state.tick(t, &PlayerInput::idle(), &mut input_state, &camera);
        awake_state.tick(t, &PlayerInput::idle(), &mut InputState::default(), &camera);
    }

    let sleep_dt = state.world_header.game_time - time_start;
    let awake_dt = awake_state.world_header.game_time - awake_time_start;
    assert!(
        ((sleep_dt / awake_dt) - f64::from(BED_SLEEP_TIME_SCALE)).abs() < 1e-4,
        "Sleeping must advance time at exact 5x rate (sleep_dt={sleep_dt}, awake_dt={awake_dt})"
    );
    let sleep_healed = state.player.hp - hp_start;
    let awake_healed = awake_state.player.hp - hp_start;
    assert!(
        BED_SLEEP_REGEN_MULT > 1.0 && sleep_healed > awake_healed,
        "Sleeping must accelerate natural HP regen (sleep={sleep_healed}, awake={awake_healed})"
    );

    // 3. Movement input wakes player automatically
    let move_in = PlayerInput {
        move_axis: 1.0,
        jump: false,
        down: false,
    };
    state.tick(121, &move_in, &mut input_state, &camera);
    assert!(
        !state.player.is_sleeping,
        "Movement input must wake sleeping player"
    );

    // 4. Taking damage wakes player automatically
    assert_eq!(
        state.interact_with_bed(bed_origin),
        Some(BedInteraction::EnteredSleep(bed_origin))
    );
    assert!(state.player.is_sleeping);
    state.player.receive_hit(10, 42);
    assert!(
        !state.player.is_sleeping,
        "Damage must wake sleeping player"
    );

    // 5. Respawn honors persistent bed spawn_override instead of default world spawn_pos
    let expected_bed_spawn = state.effective_spawn_pos();
    assert!((expected_bed_spawn.x() - state.spawn_pos.x()).abs() > 100.0);
    state.player.hp = 0;
    for t in 122..=(122 + u64::from(KNOCKOUT_TICKS) + 1) {
        state.tick(t, &PlayerInput::idle(), &mut input_state, &camera);
    }
    assert_eq!(state.player.hp, state.player.max_hp);
    assert_eq!(state.player.spawn_override, Some(bed_origin));
    assert!(
        (state.player.body.position.x() - expected_bed_spawn.x()).abs() < 2.0,
        "Respawn must place player at bed spawn_override ({:?}), got {:?}",
        expected_bed_spawn,
        state.player.body.position
    );
}

impl EngineState {
    /// Lightweight test clone helper for awake-vs-sleeping bed comparison.
    fn clone_for_bed_comparison(&self) -> Self {
        let mut other = flat_test_state();
        other.world_header.game_time = self.world_header.game_time;
        other.is_daytime = self.is_daytime;
        other.player.max_hp = self.player.max_hp;
        other.player.hp = self.player.hp;
        other.player.health_regen_time = self.player.health_regen_time;
        other.player.health_regen_count = self.player.health_regen_count;
        other
    }
}

#[test]
fn test_v4_worldgen_five_new_structures_and_determinism() {
    let cfg = WorldGenConfig::new(
        WorldSize::Custom {
            width: 640,
            height: 400,
        },
        1_450_444,
        false,
        WorldDifficulty::Classic,
    );
    let world_a = generate_world(cfg.clone());
    let world_b = generate_world(cfg);

    // Determinism across identical seeds
    assert_eq!(world_a.header.spawn_tile, world_b.header.spawn_tile);
    assert_eq!(world_a.chests.len(), world_b.chests.len());
    for y in (0..400).step_by(20) {
        for x in (0..640).step_by(20) {
            let ta = world_a.map.get_tile(TilePos::new(x, y)).unwrap();
            let tb = world_b.map.get_tile(TilePos::new(x, y)).unwrap();
            assert_eq!(ta.tile_id, tb.tile_id);
            assert_eq!(ta.is_active(), tb.is_active());
        }
    }

    // 1. Floating Islands + Skyware Chests
    let skyware: Vec<_> = world_a
        .chests
        .iter()
        .filter(|c| c.name == "Skyware Chest")
        .collect();
    assert!(
        skyware.len() >= 2,
        "Must generate Floating Islands with Skyware Chests"
    );

    // 2. Enchanted Sword Shrine -> Enchanted Sword (989) or Terragrim (4144)
    let mut shrine_pos = None;
    let mut gem_tree_tiles = 0usize;
    for y in 0..400 {
        for x in 0..640 {
            let t = world_a.map.get_tile(TilePos::new(x, y)).unwrap();
            if !t.is_active() {
                continue;
            }
            if t.tile_id == 187 && t.frame_x == 918 && t.frame_y == 0 && shrine_pos.is_none() {
                shrine_pos = Some(TilePos::new(x, y));
            }
            if (583..=589).contains(&t.tile_id) {
                gem_tree_tiles += 1;
            }
        }
    }
    let shrine = shrine_pos.expect("Worldgen must generate an Enchanted Sword Shrine");
    let mut miner = TileInteractionManager::new();
    let (shrine_item, _) = miner
        .mine_tile(&world_a.map, shrine, 35, 0)
        .expect("Mining Sword Shrine must drop Enchanted Sword (989) or Terragrim (4144)");
    assert!(matches!(shrine_item.0, 989 | 4144));

    // 3. All 6 Dungeon Biome Chests
    for (name, weapon_id) in [
        ("Dungeon Jungle Chest", 1156u16),
        ("Dungeon Corruption Chest", 1571),
        ("Dungeon Crimson Chest", 1569),
        ("Dungeon Hallowed Chest", 1260),
        ("Dungeon Frozen Chest", 1572),
        ("Dungeon Desert Chest", 4607),
    ] {
        let chest = world_a
            .chests
            .iter()
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("Missing {name}"));
        assert!(chest.items.iter().any(|&(id, _)| id == weapon_id));
    }

    // 4. Underworld Shadow Chests
    let shadow_chests = world_a
        .chests
        .iter()
        .filter(|c| c.name == "Shadow Chest")
        .count();
    assert!(
        shadow_chests >= 2,
        "Worldgen must place Underworld Shadow Chests"
    );

    // 5. Underground Gem Trees (Tiles 583..=589)
    assert!(
        gem_tree_tiles > 0,
        "Worldgen must place Gem Trees (583..=589)"
    );
}

#[test]
fn test_v4_npc_proj_sprite_frames_and_gore_physics_lifecycle() {
    let mut state = flat_test_state();

    // 1. Exact NPC_FRAME_COUNT and PROJ_FRAME_COUNT tables + live anim_frame stepping
    assert!(!NPC_FRAME_COUNT.is_empty());
    assert!(!PROJ_FRAME_COUNT.is_empty());
    let eoc_frames = npc_sprite_frame_count(4);
    assert_eq!(eoc_frames, 6);
    let anim_proj_id = (1i16..1020)
        .find(|&id| proj_sprite_frame_count(id) >= 3)
        .expect("Must find multi-frame projectile in PROJ_FRAME_COUNT");
    let anim_proj_frames = proj_sprite_frame_count(anim_proj_id);

    let eoc_id = state
        .entities
        .spawn_eye_of_cthulhu(WorldPos::new(80.0 * TILE_SIZE, 30.0 * TILE_SIZE));
    let proj_eid = state.entities.next_entity_id();
    let mut proj = Projectile::new(
        proj_eid,
        ProjectileId(i32::from(anim_proj_id)),
        WorldPos::new(80.0 * TILE_SIZE, 32.0 * TILE_SIZE),
        Vec2::new(1.0, 0.0),
        15,
    );
    proj.body.gravity = 0.0;
    proj.pass_through_tiles = true;
    proj.lifetime_ticks = 300;
    state.entities.projectiles.push(proj);

    let mut saw_npc_frame_step = false;
    let mut saw_proj_frame_step = false;
    for tick in 1..=40u64 {
        state.entities.update_with_targets(
            &state.world,
            &state.tile_registry,
            state.player.body.position,
            &[],
            None,
            9999,
            tick,
        );
        if let Some(n) = state.entities.npcs.iter().find(|n| n.id == eoc_id) {
            assert!(n.anim_frame < eoc_frames);
            if n.anim_frame > 0 {
                saw_npc_frame_step = true;
            }
        }
        if let Some(p) = state.entities.projectiles.iter().find(|p| p.id == proj_eid) {
            assert!(p.anim_frame < anim_proj_frames);
            if p.anim_frame > 0 {
                saw_proj_frame_step = true;
            }
        }
    }
    assert!(
        saw_npc_frame_step,
        "NPC anim_frame must advance modulo NPC_FRAME_COUNT"
    );
    assert!(
        saw_proj_frame_step,
        "Projectile anim_frame must advance modulo PROJ_FRAME_COUNT"
    );

    // 2. NPC death spawns GorePieces, physics bounces on solid floor, fades, expires, and enforces 128 cap
    let zombie_id = state
        .entities
        .spawn_zombie(WorldPos::new(82.0 * TILE_SIZE, 36.0 * TILE_SIZE));
    if let Some(z) = state.entities.npcs.iter_mut().find(|n| n.id == zombie_id) {
        z.hp = 0;
    }
    state.entities.update_with_targets(
        &state.world,
        &state.tile_registry,
        state.player.body.position,
        &[],
        None,
        9999,
        41,
    );
    assert!(
        !state.entities.gores.is_empty(),
        "Defeating an NPC must spawn physical GorePieces"
    );

    // Deterministic bounce + fade check with a gore dropping onto floor y=40 (y_px=640)
    state.entities.gores.clear();
    state.entities.gores.push(GorePiece {
        pos: WorldPos::new(80.0 * TILE_SIZE, 39.0 * TILE_SIZE),
        vel: Vec2::new(1.5, 4.0),
        rotation: 0.0,
        rot_vel: 0.15,
        gore_id: 3,
        life_ticks: 65,
        color: [220, 40, 40, 255],
    });
    let mut bounced = false;
    for _ in 0..30 {
        state.entities.step_gores(&state.world);
        if state.entities.gores.first().is_some_and(|g| g.vel.y < 0.0) {
            bounced = true;
        }
    }
    assert!(
        bounced,
        "GorePiece must bounce upward upon impacting solid floor"
    );
    let fade_mid = gore_fade_alpha(30, 255);
    assert!(
        fade_mid > 0.4 && fade_mid < 0.6,
        "Fade alpha must taper linearly in final 60 ticks"
    );

    // Exhaust lifetime -> cleaned up
    for _ in 0..60 {
        state.entities.step_gores(&state.world);
    }
    assert!(
        state.entities.gores.is_empty(),
        "Expired gores must be removed"
    );

    // 128-piece cap enforcement
    state.entities.spawn_npc_gore(
        NpcId(3),
        WorldPos::new(80.0 * TILE_SIZE, 36.0 * TILE_SIZE),
        200,
    );
    assert_eq!(state.entities.gores.len(), MAX_GORE_PIECES);
    assert_eq!(MAX_GORE_PIECES, 128);
}

#[test]
fn test_v4_live_boss_bar_invasion_banner_and_weather_render_views() {
    let mut state = flat_test_state();

    // 1. Boss Health Bar selects highest max-HP live boss with authentic name & head ID
    assert!(state.build_boss_health_bar_view().is_none());
    let _eoc = state
        .entities
        .spawn_eye_of_cthulhu(WorldPos::new(80.0 * TILE_SIZE, 20.0 * TILE_SIZE));
    let mut moon_lord = Npc::new(
        state.entities.next_entity_id(),
        NpcId(398),
        WorldPos::new(82.0 * TILE_SIZE, 20.0 * TILE_SIZE),
        Vec2::new(120.0, 120.0),
    );
    moon_lord.boss = true;
    moon_lord.max_hp = 50_000;
    moon_lord.hp = 25_000;
    moon_lord.name = "Moon Lord".to_string();
    state.entities.npcs.push(moon_lord);

    let bar = state
        .build_boss_health_bar_view()
        .expect("Live boss must produce BossHealthBarView");
    assert_eq!(bar.max_hp, 50_000.0);
    assert_eq!(bar.hp, 25_000.0);
    assert!((bar.hp_ratio() - 0.5).abs() < 1e-4);
    assert_eq!(bar.boss_head_id, Some(8));
    assert!(bar.label_text().contains("25000 / 50000"));

    // 2. Invasion Banner view: Old One's Army with wave + Eternia Crystal secondary bar
    assert!(state.build_invasion_banner_view().is_none());
    assert!(state
        .invasion_events
        .old_ones_army
        .start_at_stand(state.player.body.position, OldOnesArmyTier::Tier2,));
    state.invasion_events.old_ones_army.wave = 3;
    state.invasion_events.old_ones_army.crystal_max_hp = 1_000;
    state.invasion_events.old_ones_army.crystal_hp = 600;
    let ooa_banner = state
        .build_invasion_banner_view()
        .expect("Active Old One's Army must produce InvasionBannerView");
    assert_eq!(ooa_banner.title, "Old One's Army");
    assert_eq!(ooa_banner.wave, Some(3));
    assert_eq!(
        ooa_banner.secondary_label.as_deref(),
        Some("Eternia Crystal")
    );
    assert!((ooa_banner.secondary_ratio().unwrap() - 0.6).abs() < 1e-4);

    // Classic Goblin Army fallback banner
    state.invasion_events.old_ones_army.active = false;
    state.world_header.invasion_type = 1;
    state.world_header.invasion_size_start = 120;
    state.world_header.invasion_size = 60;
    let goblin_banner = state
        .build_invasion_banner_view()
        .expect("Goblin Army must produce InvasionBannerView");
    assert_eq!(goblin_banner.title, "Goblin Army");
    assert!((goblin_banner.primary_ratio() - 0.5).abs() < 1e-4);

    // 3. Weather Visual State reflects weather, biome, Blood Moon, Eclipse, and Moon phase
    state.weather_events.rain_intensity = 0.8;
    state.weather_events.wind_speed = -0.55;
    state.weather_events.sandstorm_active = true;
    state.weather_events.lantern_night_active = true;
    state.world_header.blood_moon = true;
    state.world_header.moon_phase = 3;
    state.invasion_events.solar_eclipse.active = true;
    state.current_biome = BiomeType::Snow;

    let wv = state.build_weather_visual_state();
    assert!((wv.rain_intensity - 0.8).abs() < 1e-5);
    assert!((wv.wind_speed - (-0.55)).abs() < 1e-5);
    assert!(wv.is_snow_biome);
    assert!(wv.is_sandstorm);
    assert!(wv.is_lantern_night);
    assert!(wv.is_blood_moon);
    assert!(wv.is_eclipse);
    assert_eq!(wv.moon_phase, 3);
    assert_eq!(wv.biome_bg_id, Some(22));
}

#[test]
fn test_v4_net_149_active_packets_and_live_tcp_relays() {
    // 1. Exact protocol count: 162 total = 155 active + 7 unused Raw
    assert_eq!(TERRARIA_MESSAGE_ID_COUNT, 162);
    assert_eq!(TERRARIA_ACTIVE_MESSAGE_ID_COUNT, 155);
    let mut active_count = 0usize;
    let mut unused_count = 0usize;
    for raw in 0u8..162 {
        let id = MessageId::from_u8(raw).expect("Every 0..162 MessageID must decode");
        if is_unused_message_id(id) {
            unused_count += 1;
        } else {
            active_count += 1;
        }
    }
    assert_eq!(active_count, 155);
    assert_eq!(unused_count, 7);

    // 2. Real localhost TCP server + two peers relaying Sign/Lock/Party/Golf/Luck/Shimmer
    let mut host = flat_test_state();
    host.world_header.world_name = "Pass4TcpRelayWorld".to_string();
    let addr = host
        .start_terraria_compat_server("127.0.0.1:0", None)
        .expect("Must bind localhost TCP compat server");

    let (mut alice, alice_hs) =
        TerrariaCompatClient::connect(addr, "Alice", None).expect("Alice must connect");
    let (mut bob, bob_hs) =
        TerrariaCompatClient::connect(addr, "Bob", None).expect("Bob must connect");
    assert_eq!(alice_hs.player_index, 0);
    assert_eq!(bob_hs.player_index, 1);

    // Wait until server transitions Bob into PeerStage::InGame before sending live relays
    let _ = wait_for_tcp_packet(&mut alice, Duration::from_secs(2), |p| {
        matches!(
            p,
            TerrariaPacket::PlayerActive {
                player_id: 1,
                active: true
            }
        )
    });

    // Sign (47 + 46)
    alice
        .send_packet(&TerrariaPacket::OpenSignResponse {
            sign_id: 2,
            tile_x: 70,
            tile_y: 38,
            text: "Pass 4 Sign".to_string(),
            player_id: 99,
            sign_flags: 0,
        })
        .unwrap();
    let sign_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(p, TerrariaPacket::OpenSignResponse { sign_id: 2, .. })
    });
    assert!(matches!(
        sign_pkt,
        TerrariaPacket::OpenSignResponse { text, player_id: 0, .. } if text == "Pass 4 Sign"
    ));
    bob.send_packet(&TerrariaPacket::OpenSignRequest {
        tile_x: 70,
        tile_y: 38,
    })
    .unwrap();
    let fetched_sign = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(
            p,
            TerrariaPacket::OpenSignResponse {
                sign_id: 2,
                player_id: 1,
                ..
            }
        )
    });
    assert!(matches!(
        fetched_sign,
        TerrariaPacket::OpenSignResponse { text, .. } if text == "Pass 4 Sign"
    ));

    // LockAndUnlock (52)
    alice
        .send_packet(&TerrariaPacket::LockAndUnlock {
            lock_type: 3,
            tile_x: 64,
            tile_y: 38,
        })
        .unwrap();
    let lock_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(
            p,
            TerrariaPacket::LockAndUnlock {
                lock_type: 3,
                tile_x: 64,
                tile_y: 38
            }
        )
    });
    assert_eq!(
        lock_pkt,
        TerrariaPacket::LockAndUnlock {
            lock_type: 3,
            tile_x: 64,
            tile_y: 38
        }
    );

    // ToggleParty (111)
    alice.send_packet(&TerrariaPacket::ToggleParty).unwrap();
    let party_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(p, TerrariaPacket::ToggleParty)
    });
    assert_eq!(party_pkt, TerrariaPacket::ToggleParty);

    // LandGolfBallInCup (128)
    alice
        .send_packet(&TerrariaPacket::LandGolfBallInCup {
            player_id: 99,
            tile_x: 72,
            tile_y: 39,
            hits: 2,
            projectile_id: 721,
        })
        .unwrap();
    let golf_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(p, TerrariaPacket::LandGolfBallInCup { hits: 2, .. })
    });
    assert_eq!(
        golf_pkt,
        TerrariaPacket::LandGolfBallInCup {
            player_id: 0,
            tile_x: 72,
            tile_y: 39,
            hits: 2,
            projectile_id: 721,
        }
    );

    // UpdatePlayerLuckFactors (134)
    alice
        .send_packet(&TerrariaPacket::UpdatePlayerLuckFactors {
            player_id: 99,
            ladybug_luck_time_left: 3600,
            torch_luck: 0.2,
            luck_potion: 2,
            has_garden_gnome_nearby: true,
            broken_mirror_bad_luck: false,
            equipment_based_luck_bonus: 0.05,
            coin_luck: 0.1,
            kite_luck_level: 0,
        })
        .unwrap();
    let luck_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(
            p,
            TerrariaPacket::UpdatePlayerLuckFactors {
                player_id: 0,
                has_garden_gnome_nearby: true,
                ..
            }
        )
    });
    assert!(matches!(
        luck_pkt,
        TerrariaPacket::UpdatePlayerLuckFactors { luck_potion: 2, .. }
    ));

    // SyncItemsWithShimmer (145) + ShimmerActions (146)
    alice
        .send_packet(&TerrariaPacket::SyncItemsWithShimmer {
            item_id: 12,
            position: [1280.0, 624.0],
            velocity: [0.0, -1.0],
            stack: 1,
            prefix: 0,
            no_delay: 0,
            net_id: 5337,
            shimmered: true,
            shimmer_time: 0.5,
        })
        .unwrap();
    let shimmer_item_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(
            p,
            TerrariaPacket::SyncItemsWithShimmer {
                item_id: 12,
                net_id: 5337,
                shimmered: true,
                ..
            }
        )
    });
    assert!(matches!(
        shimmer_item_pkt,
        TerrariaPacket::SyncItemsWithShimmer {
            shimmered: true,
            ..
        }
    ));

    alice
        .send_packet(&TerrariaPacket::ShimmerActions {
            action: 0,
            position: Some([1280.0, 624.0]),
            amount: None,
        })
        .unwrap();
    let shimmer_act_pkt = wait_for_tcp_packet(&mut bob, Duration::from_secs(2), |p| {
        matches!(
            p,
            TerrariaPacket::ShimmerActions {
                action: 0,
                position: Some(_),
                amount: None,
            }
        )
    });
    assert!(matches!(
        shimmer_act_pkt,
        TerrariaPacket::ShimmerActions { action: 0, .. }
    ));

    let _ = alice.disconnect("Done");
    let _ = bob.disconnect("Done");
    if let Some(mut srv) = host.terraria_compat_server.take() {
        srv.shutdown();
    }
}

#[test]
fn test_v4_standalone_zero_disk_probe_preserved() {
    let mut state = flat_test_state();
    // Populate scene with Boss, Gore, Moon Phase, Biome, and tiles/walls
    let _ = state
        .entities
        .spawn_eye_of_cthulhu(WorldPos::new(80.0 * TILE_SIZE, 30.0 * TILE_SIZE));
    state.entities.spawn_npc_gore(
        NpcId(3),
        WorldPos::new(80.0 * TILE_SIZE, 36.0 * TILE_SIZE),
        4,
    );
    state.world_header.moon_phase = 5;
    state.current_biome = BiomeType::Snow;

    let mut standalone_assets = AssetManager::new_standalone();
    assert!(standalone_assets.is_standalone());
    assert!(standalone_assets.content_dir.as_os_str().is_empty());

    state.lazy_asset_cooldown = 0;
    let _ = state.lazy_load_visible_retail_assets(&mut standalone_assets);

    // Strictly zero retail disk assets loaded in standalone mode
    assert!(standalone_assets.is_standalone());
    assert!(
        !standalone_assets.atlas.entries.contains_key("Moon_5"),
        "Standalone mode must never probe retail Moon_5.xnb"
    );
    assert!(
        standalone_assets.get_background_atlas_rect(22).is_none(),
        "Standalone mode must never probe retail Background_22.xnb"
    );
    assert!(
        !standalone_assets
            .atlas
            .entries
            .keys()
            .any(|k| k.starts_with("Gore_")),
        "Standalone mode must never probe retail Gore_*.xnb"
    );
    assert!(
        !standalone_assets
            .atlas
            .entries
            .keys()
            .any(|k| k.starts_with("NPC_Head_Boss_")),
        "Standalone mode must never probe retail NPC_Head_Boss_*.xnb"
    );
    // Standalone tile color synthesis still succeeds cleanly
    assert!(
        standalone_assets.get_tile_atlas_rect(1).is_some(),
        "Standalone mode must still synthesize procedural tile colors"
    );
}
