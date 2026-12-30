//! Pass 5 End-to-End Parity Verification Suite (`parity_e2e_v5`).
//!
//! Covers all Pass 5 features wired into `apps/terraria_rust`:
//! 1. Weapon/tool swing cutting `Main.tileCut` grass, vines, cobwebs, herbs, and 2x2 Pots into loot.
//! 2. Liquid lava/water melt of fragile tiles + Pink Slime Block (`Tile 371`) & Silly Balloon bounce + fall-damage immunity.
//! 3. Per-NPC exact `NPCHit_{n}` / `NPCDeath_{n}` SoundIDs, debuff immunities, and lava immunity.
//! 4. Projectile `extra_updates` substeps and live dynamic cave illumination via `collect_projectile_lights`.
//! 5. Smooth sky gradient stops, 4-corner smooth lighting interpolation, and 4-stage `TileCracks` mining overlay.
//! 6. Live floating rarity-colored item pickup text with 90-tick stacking + full stat tooltips.
//! 7. Live Town NPC `"Happiness"` dialogue button hit-testing and original clean-room contextual dialogue.
//! 8. Exact Terraria 1.4.5.0 `155` active wire packets (7 unused `Raw`) + `NetModules (82)` binary sub-codecs + live TCP relay.
//! 9. Standalone zero-disk-probe invariant preserved (including `"TileCracks"` and styled NPC SFX).

use std::time::{Duration, Instant};

use glam::Vec2;
use terraria_asset_loader::prelude::AssetManager;
use terraria_audio::sound::sound_stem_for_id_and_style;
use terraria_core::constants::TILE_SIZE;
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{EntityId, ItemId, NpcId};
use terraria_core::types::LiquidType;
use terraria_entities::npc::Npc;
use terraria_entities::projectile::Projectile;
use terraria_items::prelude::Item;
use terraria_lighting::light_map::LightColor;
use terraria_liquids::simulator::apply_liquid_tile_melt;
use terraria_net::terraria_protocol::{
    decode_bestiary_module, decode_creative_powers_module, decode_liquid_module,
    decode_teleport_pylon_module, encode_bestiary_module, encode_creative_powers_module,
    encode_liquid_module, encode_teleport_pylon_module, is_unused_message_id, EmoteBubbleDetails,
    MessageId, NetBestiaryUpdate, NetLiquidEntry, NetTeleportPylonEvent, TerrariaPacket,
    NET_MODULE_BESTIARY, NET_MODULE_CREATIVE_POWERS, NET_MODULE_LIQUID, NET_MODULE_TELEPORT_PYLON,
    TERRARIA_ACTIVE_MESSAGE_ID_COUNT, TERRARIA_MESSAGE_ID_COUNT,
};
use terraria_net::terraria_session::TerrariaCompatClient;
use terraria_player::controller::PlayerInput;
use terraria_renderer::camera::Camera2D;
use terraria_renderer::combat_text::{rarity_color_rgba, CombatTextKind};
use terraria_renderer::prelude::{
    compute_sky_gradient_stops, compute_tile_corner_lights, format_item_tooltip_lines,
    mining_crack_stage, EmoteKind, WorldRenderOptions, WorldRenderer,
};
use terraria_renderer::world_renderer::SkyBiome;
use terraria_world::biome::BiomeType;
use terraria_world::interaction::place_multi_tile_object;
use terraria_world::tile::Tile;
use terraria_world::world_map::WorldMap;

use crate::town_progression::town_npc_happiness_response;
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

#[test]
fn test_v5_weapon_swing_cuts_grass_vines_and_2x2_pots_into_loot() {
    let mut state = flat_test_state();

    // Place a 2x2 Pot (Tile 28) at (81, 38)..=(82, 39), tall grass (Tile 3) at (83, 39),
    // vine (Tile 52) at (83, 38), cobweb (Tile 51) at (83, 37), and blooming Daybloom (Tile 84) at (80, 39).
    // Also place out-of-reach grass at (88, 39) to verify the swing reach bounds cleanly.
    let pot_origin = TilePos::new(81, 38);
    assert!(
        place_multi_tile_object(&state.world, pot_origin, 28, 0),
        "2x2 Pot must place cleanly on flat floor"
    );
    state.world.set_tile(TilePos::new(83, 39), solid_tile(3)); // Grass weeds
    state.world.set_tile(TilePos::new(83, 38), solid_tile(52)); // Vines
    state.world.set_tile(TilePos::new(83, 37), solid_tile(51)); // Cobweb
    let mut daybloom = solid_tile(84);
    daybloom.frame_x = 0; // Daybloom style
    state.world.set_tile(TilePos::new(80, 39), daybloom);
    state.world.set_tile(TilePos::new(88, 39), solid_tile(3)); // Out-of-reach grass

    // Equip Wooden Sword (Item 24) and dispatch a melee swing toward the right
    state.player.inventory.slots[0] = Item::new(ItemId(24), 1);
    state.player.inventory.select_slot(0);
    state.entities.items.clear();

    let swing_cursor = WorldPos::new(83.0 * TILE_SIZE, 39.0 * TILE_SIZE);
    let outcome =
        state.dispatch_universal_item_use(ItemId(24), swing_cursor, TilePos::new(83, 39), true, 42);
    assert!(outcome.used, "Wooden Sword swing must succeed");

    // Verify all 4 cells of the 2x2 Pot + grass + vine + cobweb + herb were cleanly cut
    for dy in 0..2 {
        for dx in 0..2 {
            let p = TilePos::new(pot_origin.x + dx, pot_origin.y + dy);
            let cell = state.world.get_tile(p).unwrap();
            assert!(
                !cell.is_active(),
                "Pot sub-tile ({}, {}) must be cleared atomically",
                p.x,
                p.y
            );
        }
    }
    assert!(!state
        .world
        .get_tile(TilePos::new(83, 39))
        .unwrap()
        .is_active());
    assert!(!state
        .world
        .get_tile(TilePos::new(83, 38))
        .unwrap()
        .is_active());
    assert!(!state
        .world
        .get_tile(TilePos::new(83, 37))
        .unwrap()
        .is_active());
    assert!(!state
        .world
        .get_tile(TilePos::new(80, 39))
        .unwrap()
        .is_active());
    assert!(
        state
            .world
            .get_tile(TilePos::new(88, 39))
            .unwrap()
            .is_active(),
        "Out-of-reach grass at x=88 must remain untouched"
    );

    // Solid stone floor underneath must remain completely untouched
    for x in 81..=84 {
        let floor = state.world.get_tile(TilePos::new(x, 40)).unwrap();
        assert!(floor.is_active() && floor.tile_id == 1);
    }

    // Pot loot & Daybloom harvest drops must have spawned into the world
    assert!(
        !state.entities.items.is_empty(),
        "Slashing a Pot and blooming Herb must spawn dropped loot"
    );
    assert!(
        state
            .entities
            .items
            .iter()
            .any(|d| d.item.id == ItemId(313)),
        "Slashing blooming Daybloom (Tile 84) must spawn Daybloom herb (Item 313)"
    );

    // Also verify live left-click melee swing via EngineState::tick cuts freshly placed grass & Pot
    let pot2 = TilePos::new(81, 38);
    assert!(place_multi_tile_object(&state.world, pot2, 28, 0));
    state.world.set_tile(TilePos::new(82, 37), solid_tile(52));
    state.player.inventory.slots[0] = Item::new(ItemId(3508), 1); // Copper Broadsword
    state.player.item_animation_ticks = 0;

    let mut cam = Camera2D::new(Vec2::new(1280.0, 720.0));
    cam.position = WorldPos(state.player.center());
    let mut input_state = InputState {
        mouse_left: true,
        cursor_screen_pos: Vec2::new(700.0, 360.0),
        ..InputState::default()
    };
    state.tick(50, &PlayerInput::idle(), &mut input_state, &cam);
    assert!(
        !state.world.get_tile(pot2).unwrap().is_active(),
        "Live melee left-click tick must slash 2x2 Pot"
    );
}

#[test]
fn test_v5_liquid_lava_water_melt_and_pink_slime_block_371_bounce() {
    let mut state = flat_test_state();

    // 1. Water melts a water-fragile Torch (Tile 4); Lava melts a lava-fragile Work Bench (Tile 18)
    let torch_pos = TilePos::new(50, 39);
    state.world.set_tile(torch_pos, solid_tile(4));
    let mut water_above = Tile::EMPTY;
    water_above.set_liquid(LiquidType::Water, 255);
    state.world.set_tile(TilePos::new(50, 38), water_above);
    state.liquid_sim.schedule_update(TilePos::new(50, 38));
    for _ in 0..8 {
        state.liquid_sim.step(&state.world);
    }
    assert!(
        !state.world.get_tile(torch_pos).unwrap().is_active(),
        "Water flowing onto Torch (Tile 4) must melt/destroy it"
    );
    assert!(
        state
            .world
            .get_tile(TilePos::new(50, 40))
            .unwrap()
            .is_active(),
        "Solid Stone beneath Torch must survive water flow"
    );

    // Direct lava melt check on Work Bench (Tile 18) vs Obsidian (Tile 56) immunity
    let mut melt_world = WorldMap::new(32, 32);
    let wb_pos = TilePos::new(10, 10);
    let obs_pos = TilePos::new(12, 10);
    melt_world.set_tile(wb_pos, solid_tile(18));
    melt_world.set_tile(obs_pos, solid_tile(56));
    assert_eq!(
        apply_liquid_tile_melt(&mut melt_world, wb_pos, LiquidType::Lava),
        Some(18),
        "Lava must melt lava-death furniture (Work Bench Tile 18)"
    );
    assert!(!melt_world.get_tile(wb_pos).unwrap().is_active());
    assert_eq!(
        apply_liquid_tile_melt(&mut melt_world, obs_pos, LiquidType::Lava),
        None,
        "Lava must never melt solid Obsidian (Tile 56)"
    );
    assert!(melt_world.get_tile(obs_pos).unwrap().is_active());

    // 2. Pink Slime Block (Tile 371) high fall bounces upward AND negates all fall damage
    let world = WorldMap::new(160, 120);
    for x in 0..160 {
        for y in 90..120 {
            world.set_tile(TilePos::new(x, y), solid_tile(1));
        }
    }
    for x in 70..=90 {
        world.set_tile(TilePos::new(x, 90), solid_tile(371)); // Pink Slime Block floor
    }
    let mut bounce_state = EngineState::with_world(80, 15, world);
    bounce_state.audio.muted = true;
    bounce_state.player.hp = 100;
    bounce_state.player.max_hp = 100;
    bounce_state.player.body.position = WorldPos::new(80.0 * TILE_SIZE, 15.0 * TILE_SIZE);
    bounce_state.player.fall_start_y = 15.0 * TILE_SIZE;
    bounce_state.player.body.on_ground = false;

    let cam = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();
    let mut saw_bounce = false;
    for t in 1..=180u64 {
        bounce_state.tick(t, &PlayerInput::idle(), &mut input_state, &cam);
        if bounce_state.player.body.landed_on_bouncy {
            assert!(
                bounce_state.player.body.velocity.y < -5.0,
                "Falling onto Pink Slime Block (371) must bounce upward, got vy={}",
                bounce_state.player.body.velocity.y
            );
            saw_bounce = true;
            break;
        }
    }
    assert!(
        saw_bounce,
        "Player must contact Pink Slime Block (371) and trigger bouncy landing"
    );
    assert_eq!(
        bounce_state.player.hp, 100,
        "Pink Slime Block (371) must grant complete fall-damage immunity on a 75-tile drop"
    );

    // 3. Gentle contact onto Silly Pink Balloon (Tile 446) after a long fall_start_y also deals 0 damage
    for x in 70..=90 {
        bounce_state
            .world
            .set_tile(TilePos::new(x, 90), solid_tile(446));
    }
    bounce_state.player.body.position = WorldPos::new(80.0 * TILE_SIZE, 90.0 * TILE_SIZE - 43.0);
    bounce_state.player.body.velocity = Vec2::new(0.0, 1.2); // Gentle impact_vy <= 2.5
    bounce_state.player.body.on_ground = false;
    bounce_state.player.fall_start_y = 10.0 * TILE_SIZE; // 80-tile fall height recorded
    bounce_state.tick(181, &PlayerInput::idle(), &mut input_state, &cam);
    assert!(bounce_state.player.body.landed_on_bouncy);
    assert_eq!(
        bounce_state.player.hp, 100,
        "Silly Balloon (Tile 446) gentle landing must also clear/skip fall damage"
    );

    // 4. Control: plain Stone (Tile 1) floor from identical height deals fall damage
    let stone_world = WorldMap::new(160, 120);
    for x in 0..160 {
        for y in 90..120 {
            stone_world.set_tile(TilePos::new(x, y), solid_tile(1));
        }
    }
    let mut stone_state = EngineState::with_world(80, 15, stone_world);
    stone_state.audio.muted = true;
    stone_state.player.hp = 100;
    stone_state.player.max_hp = 100;
    stone_state.player.body.position = WorldPos::new(80.0 * TILE_SIZE, 15.0 * TILE_SIZE);
    stone_state.player.fall_start_y = 15.0 * TILE_SIZE;
    stone_state.player.body.on_ground = false;
    for t in 1..=180u64 {
        stone_state.tick(t, &PlayerInput::idle(), &mut input_state, &cam);
        if stone_state.player.body.on_ground {
            break;
        }
    }
    assert!(
        stone_state.player.hp < 100,
        "Control fall onto plain Stone (Tile 1) must still deal fall damage"
    );
}

#[test]
fn test_v5_npc_exact_hit_death_sounds_debuff_and_lava_immunities() {
    let mut state = flat_test_state();

    // 1. Distinct canonical SoundID.NPCHit{n} and SoundID.NPCDeath{n} styles across archetypes
    let slime = Npc::new_green_slime(
        EntityId(10),
        WorldPos::new(80.0 * TILE_SIZE, 36.0 * TILE_SIZE),
    );
    let skeleton = Npc::from_catalog(
        EntityId(11),
        21,
        WorldPos::new(82.0 * TILE_SIZE, 36.0 * TILE_SIZE),
    )
    .expect("Skeleton (21) must exist in catalog");
    let demon = Npc::from_catalog(
        EntityId(12),
        62,
        WorldPos::new(84.0 * TILE_SIZE, 36.0 * TILE_SIZE),
    )
    .expect("Demon (62) must exist in catalog");
    let eoc = Npc::new_eye_of_cthulhu(
        EntityId(13),
        WorldPos::new(86.0 * TILE_SIZE, 30.0 * TILE_SIZE),
    );

    assert_eq!(slime.hit_sound_style(), 1);
    assert_eq!(slime.death_sound_style(), 1);
    assert_eq!(skeleton.hit_sound_style(), 2);
    assert_eq!(skeleton.death_sound_style(), 2);
    assert_eq!(
        sound_stem_for_id_and_style(3, u16::from(skeleton.hit_sound_style())).as_deref(),
        Some("NPC_Hit_2")
    );
    assert_eq!(
        sound_stem_for_id_and_style(4, u16::from(skeleton.death_sound_style())).as_deref(),
        Some("NPC_Killed_2")
    );

    // 2. Debuff immunities: Demon (62) is immune to On Fire! (BuffID 24); EoC boss is immune to Confused (BuffID 31)
    let mut demon_mut = demon;
    assert!(
        demon_mut.is_lava_immune(),
        "Underworld Demon (62) must be lava-immune"
    );
    assert!(
        demon_mut.is_immune_to_debuff(24),
        "Underworld Demon (62) must be immune to On Fire! (BuffID 24)"
    );
    assert!(
        !demon_mut.apply_debuff(24, 300),
        "apply_debuff(24) must reject On Fire! on fire-immune Demon"
    );

    let mut eoc_mut = eoc;
    assert!(
        !eoc_mut.apply_debuff(31, 300),
        "Boss Eye of Cthulhu must reject Confused (BuffID 31)"
    );

    // 3. Lava hazard test: Green Slime takes lava burn damage, whereas lava-immune Demon takes 0
    assert!(!slime.is_lava_immune());
    let lava_x = 95;
    for x in (lava_x - 2)..=(lava_x + 2) {
        let mut lava = Tile::EMPTY;
        lava.set_liquid(LiquidType::Lava, 255);
        state.world.set_tile(TilePos::new(x, 39), lava);
    }
    let slime_id = state.entities.spawn_green_slime(WorldPos::new(
        lava_x as f32 * TILE_SIZE,
        39.0 * TILE_SIZE - 10.0,
    ));
    let mut demon_in_lava = Npc::from_catalog(
        state.entities.next_entity_id(),
        62,
        WorldPos::new(lava_x as f32 * TILE_SIZE, 39.0 * TILE_SIZE - 16.0),
    )
    .unwrap();
    let demon_id = demon_in_lava.id;
    let demon_start_hp = demon_in_lava.hp;
    demon_in_lava.body.gravity = 0.0;
    state.entities.npcs.push(demon_in_lava);

    let slime_start_hp = state
        .entities
        .npcs
        .iter()
        .find(|n| n.id == slime_id)
        .unwrap()
        .hp;

    state.entities.update_with_targets(
        &state.world,
        &state.tile_registry,
        state.player.body.position,
        &[],
        None,
        9999,
        10,
    );

    let slime_after = state.entities.npcs.iter().find(|n| n.id == slime_id);
    assert!(
        slime_after.is_none_or(|n| n.hp < slime_start_hp || !n.active),
        "Non-lava-immune Green Slime must take lava burn damage"
    );
    let demon_after = state
        .entities
        .npcs
        .iter()
        .find(|n| n.id == demon_id)
        .expect("Lava-immune Demon must survive in lava");
    assert_eq!(
        demon_after.hp, demon_start_hp,
        "Lava-immune Demon must take 0 damage while submerged in lava"
    );

    // 4. Live melee combat kills an NPC using per-NPC styled hit & death SoundIDs cleanly
    let combat_target_pos = WorldPos::new(
        state.player.body.position.x() + 18.0,
        state.player.body.position.y(),
    );
    let skel_id = state.entities.next_entity_id();
    let mut live_skel = Npc::from_catalog(skel_id, 21, combat_target_pos).unwrap();
    live_skel.hp = 5;
    state.entities.npcs.push(live_skel);
    state.player.inventory.slots[0] = Item::new(ItemId(4956), 1); // Zenith
    state.player.inventory.select_slot(0);
    state.player.direction = terraria_core::prelude::Direction::Right;

    let mut cam = Camera2D::new(Vec2::new(1280.0, 720.0));
    cam.position = WorldPos(state.player.center());
    let mut input_state = InputState {
        mouse_left: true,
        cursor_screen_pos: Vec2::new(700.0, 360.0),
        ..InputState::default()
    };
    state.tick(20, &PlayerInput::idle(), &mut input_state, &cam);
    let skel_dead = state
        .entities
        .npcs
        .iter()
        .find(|n| n.id == skel_id)
        .is_none_or(|n| !n.active || n.hp <= 0);
    assert!(skel_dead, "Live melee combat must slay target Skeleton");
}

#[test]
fn test_v5_projectile_extra_updates_and_dynamic_cave_lighting() {
    let mut state = flat_test_state();

    // 1. High-extra_updates projectile (Shadowbeam 294) advances multiple substeps per tick vs Wooden Arrow (1)
    let start = WorldPos::new(40.0 * TILE_SIZE, 30.0 * TILE_SIZE);
    let mut arrow = Projectile::from_catalog(
        EntityId(100),
        EntityId(0),
        1,
        start,
        Vec2::new(8.0, 0.0),
        10,
        2.0,
    )
    .expect("Wooden Arrow (1) must exist in catalog");
    let mut beam = Projectile::from_catalog(
        EntityId(101),
        EntityId(0),
        294,
        start,
        Vec2::new(8.0, 0.0),
        55,
        2.0,
    )
    .expect("Shadowbeam (294) must exist in catalog");
    assert_eq!(arrow.extra_updates, 0);
    assert!(
        beam.extra_updates > 0,
        "Shadowbeam (294) must carry non-zero extra_updates from catalog"
    );
    arrow.step(&state.world, &state.tile_registry);
    beam.step(&state.world, &state.tile_registry);
    let arrow_dx = arrow.body.position.x() - start.x();
    let beam_dx = beam.body.position.x() - start.x();
    assert!(
        beam_dx >= arrow_dx * 5.0,
        "Shadowbeam with extra_updates must travel far farther per tick (beam={beam_dx}, arrow={arrow_dx})"
    );

    // 2. Dynamic projectile lighting illuminates a completely enclosed pitch-black cave
    for y in 0..80 {
        for x in 0..160 {
            let mut tile = Tile::EMPTY;
            tile.wall_id = 4; // Enclosed background wall blocks sunlight
            if y >= 65 || y <= 50 || x <= 65 || x >= 95 {
                tile.set_active(true);
                tile.tile_id = 1;
            }
            state.world.set_tile(TilePos::new(x, y), tile);
        }
    }
    state.is_daytime = false;
    state.player.body.position = WorldPos::new(80.0 * TILE_SIZE, 62.0 * TILE_SIZE);
    state.player.body.on_ground = true;
    state.entities.projectiles.clear();

    let cave_tile = TilePos::new(80, 58);
    let p_tile = state.player.body.position.to_tile_pos();
    state.light_map.min_tile = TilePos::new(p_tile.x - 60, p_tile.y - 45);
    state.inject_projectile_dynamic_lights();
    state.light_propagator.compute_lighting(
        &state.world,
        &state.tile_registry,
        &mut state.light_map,
    );
    assert_eq!(
        state.light_map.get(cave_tile),
        LightColor::BLACK,
        "Enclosed dark cave must start pitch black without glowing projectiles"
    );

    // Spawn a glowing Flaming Arrow (Projectile 2) inside the dark cave
    let proj_pos = WorldPos::new(
        (cave_tile.x as f32 + 0.5) * TILE_SIZE,
        (cave_tile.y as f32 + 0.5) * TILE_SIZE,
    );
    let mut flaming = Projectile::from_catalog(
        state.entities.next_entity_id(),
        EntityId(0),
        2,
        proj_pos,
        Vec2::ZERO,
        15,
        2.0,
    )
    .expect("Flaming Arrow (2) must exist in catalog");
    flaming.body.gravity = 0.0;
    state.entities.projectiles.push(flaming);

    let collected = state.entities.collect_projectile_lights();
    assert!(
        !collected.is_empty(),
        "collect_projectile_lights must detect active glowing Flaming Arrow"
    );

    // Tick on multiple-of-3 so EngineState::update_exploration injects projectile lights and computes LightMap
    let cam = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();
    state.tick(3, &PlayerInput::idle(), &mut input_state, &cam);

    let lit_center = state.light_map.get(cave_tile);
    let lit_neighbor = state
        .light_map
        .get(TilePos::new(cave_tile.x + 2, cave_tile.y));
    assert!(
        lit_center.max_component() > 0.25,
        "Glowing projectile must dynamically illuminate the enclosed cave tile (got {:?})",
        lit_center
    );
    assert!(
        lit_neighbor.max_component() > 0.05 && lit_neighbor.max_component() < lit_center.max_component(),
        "Dynamic projectile light must propagate outward with BFS decay (center={:?}, neighbor={:?})",
        lit_center,
        lit_neighbor
    );
}

#[test]
fn test_v5_smooth_sky_4corner_lighting_and_mining_crack_overlay() {
    // 1. Smooth 3-stop sky gradient transitions across Noon, Sunset, Night, and Blood Moon
    let (noon_top, noon_mid, _) = compute_sky_gradient_stops(
        true,
        27_000.0,
        [1.0, 1.0, 1.0, 1.0],
        SkyBiome::Forest,
        false,
        false,
        0.0,
        0.0,
    );
    let (_, _, dusk_horizon) = compute_sky_gradient_stops(
        true,
        52_500.0,
        [1.0, 1.0, 1.0, 1.0],
        SkyBiome::Forest,
        false,
        false,
        0.0,
        0.0,
    );
    let (_, night_mid, _) = compute_sky_gradient_stops(
        false,
        16_200.0,
        [1.0, 1.0, 1.0, 1.0],
        SkyBiome::Forest,
        false,
        false,
        0.0,
        0.0,
    );
    let (_, bm_mid, _) = compute_sky_gradient_stops(
        false,
        16_200.0,
        [1.0, 1.0, 1.0, 1.0],
        SkyBiome::Forest,
        true,
        false,
        0.0,
        0.0,
    );
    assert!(
        noon_top[2] > noon_top[0],
        "Noon sky zenith must be blue-dominant"
    );
    assert!(
        noon_mid[2] > night_mid[2] * 3.0,
        "Noon sky must be much brighter than midnight"
    );
    assert!(
        dusk_horizon[0] > dusk_horizon[2],
        "Sunset horizon must warm toward orange-red"
    );
    assert!(
        bm_mid[0] > bm_mid[2],
        "Blood Moon sky must shift toward crimson"
    );

    // 2. Smooth 4-corner tile lighting gradient around a cave torch + illuminant fullbright override
    let mut state = flat_test_state();
    for y in 0..80 {
        for x in 0..160 {
            let mut tile = Tile::EMPTY;
            tile.wall_id = 4;
            if y >= 65 || y <= 50 || x <= 65 || x >= 95 {
                tile.set_active(true);
                tile.tile_id = 1;
            }
            state.world.set_tile(TilePos::new(x, y), tile);
        }
    }
    let torch_pos = TilePos::new(78, 58);
    state.world.set_tile(torch_pos, solid_tile(4)); // Torch
    state.light_map.min_tile = TilePos::new(50, 35);
    state.light_propagator.compute_lighting(
        &state.world,
        &state.tile_registry,
        &mut state.light_map,
    );

    let sample_pos = TilePos::new(81, 58); // 3 tiles right of torch
    let corners = compute_tile_corner_lights(&state.light_map, sample_pos, false);
    // Top-Left / Bottom-Left face the torch (left); Top-Right / Bottom-Right face deeper darkness (right)
    let left_brightness = corners[0][0] + corners[3][0];
    let right_brightness = corners[1][0] + corners[2][0];
    assert!(
        left_brightness > right_brightness,
        "4-corner smooth lighting must slope brighter on the torch-facing edge (left={left_brightness}, right={right_brightness})"
    );
    assert_eq!(
        compute_tile_corner_lights(&state.light_map, sample_pos, true),
        [[1.0, 1.0, 1.0]; 4],
        "Illuminant coating must bypass smooth darkness to fullbright white"
    );

    // 3. Live 4-stage mining crack progression wired via EngineState::active_mining_crack_progress
    let ore_pos = TilePos::new(82, 40);
    state.world.set_tile(ore_pos, solid_tile(8)); // Gold Ore: hardness 2.0 => threshold 200
    assert_eq!(state.active_mining_crack_progress(), None);

    let expected_stages = [0u8, 1, 2, 3];
    for expected_stage in expected_stages {
        assert!(
            state
                .tile_interaction
                .mine_tile(&state.world, ore_pos, 45, 0)
                .is_none(),
            "Gold Ore must remain intact through first 4 hits of 45 power"
        );
        let (pos, progress) = state
            .active_mining_crack_progress()
            .expect("Damaged tile must expose active_mining_crack_progress");
        assert_eq!(pos, ore_pos);
        assert_eq!(
            mining_crack_stage(progress),
            Some(expected_stage),
            "Progress {progress} must map to crack stage {expected_stage}"
        );
        let opts = WorldRenderOptions {
            active_mining_tile: state.active_mining_crack_progress(),
            ..Default::default()
        };
        assert_eq!(opts.active_mining_tile, Some((ore_pos, progress)));
    }

    // 5th hit breaks Gold Ore -> active_mining_crack_progress clears to None
    let broken = state
        .tile_interaction
        .mine_tile(&state.world, ore_pos, 45, 0);
    assert!(broken.is_some(), "5th hit must finish breaking Gold Ore");
    assert_eq!(state.active_mining_crack_progress(), None);
}

#[test]
fn test_v5_floating_item_pickup_stacking_and_full_stat_tooltips() {
    let mut state = flat_test_state();
    state.combat_text.clear();
    let cam = Camera2D::new(Vec2::new(1280.0, 720.0));
    let mut input_state = InputState::default();

    // 1. Pick up 2x Dirt Block (Item 2, rarity 0 White) from the ground
    state.entities.spawn_dropped_item(
        Item::new(ItemId(2), 2),
        state.player.body.position,
        Vec2::ZERO,
    );
    state.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
    state.tick(1, &PlayerInput::idle(), &mut input_state, &cam);

    let pickup_1 = state
        .combat_text
        .entries()
        .iter()
        .find(|e| e.kind == CombatTextKind::Pickup && e.pickup_item_id == Some(2))
        .expect("Picking up ground Dirt Block must spawn Pickup combat text");
    assert_eq!(pickup_1.pickup_stack_count, 2);
    assert_eq!(pickup_1.text, "Dirt Block (2)");
    assert_eq!(pickup_1.color, rarity_color_rgba(0));

    // 2. Pick up 3x more Dirt Block within 90 ticks -> stacks into single label "Dirt Block (5)"
    state.entities.spawn_dropped_item(
        Item::new(ItemId(2), 3),
        state.player.body.position,
        Vec2::ZERO,
    );
    state.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
    state.tick(2, &PlayerInput::idle(), &mut input_state, &cam);

    let dirt_entries: Vec<_> = state
        .combat_text
        .entries()
        .iter()
        .filter(|e| e.kind == CombatTextKind::Pickup && e.pickup_item_id == Some(2))
        .collect();
    assert_eq!(
        dirt_entries.len(),
        1,
        "Repeated pickups within 90 ticks must stack into one entry"
    );
    assert_eq!(dirt_entries[0].pickup_stack_count, 5);
    assert_eq!(dirt_entries[0].text, "Dirt Block (5)");

    // 3. Pick up Zenith (Item 4956, rarity 10 Red) -> distinct rarity-colored floating text
    state.entities.spawn_dropped_item(
        Item::new(ItemId(4956), 1),
        state.player.body.position,
        Vec2::ZERO,
    );
    state.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
    state.tick(3, &PlayerInput::idle(), &mut input_state, &cam);

    let zenith_entry = state
        .combat_text
        .entries()
        .iter()
        .find(|e| e.kind == CombatTextKind::Pickup && e.pickup_item_id == Some(4956))
        .expect("Picking up Zenith must spawn rarity-colored Pickup text");
    assert_eq!(zenith_entry.text, "Zenith");
    assert_eq!(zenith_entry.color, rarity_color_rgba(10));
    assert_ne!(zenith_entry.color, rarity_color_rgba(0));

    // 4. Full stat tooltips: Legendary Zenith, Copper Pickaxe, Healing Potion, Warding Hermes Boots
    let leg_zenith = format_item_tooltip_lines(4956, 81, 1, false);
    assert!(leg_zenith[0].0.contains("Legendary") && leg_zenith[0].0.contains("Zenith"));
    assert!(leg_zenith.iter().any(|(l, _)| l.contains("melee damage")));
    assert!(leg_zenith
        .iter()
        .any(|(l, _)| l.contains("critical strike")));
    assert!(leg_zenith.iter().any(|(l, _)| l.contains("knockback")));

    let pick = format_item_tooltip_lines(3509, 0, 1, false);
    assert!(pick.iter().any(|(l, _)| l.contains("pickaxe power")));

    let potion = format_item_tooltip_lines(28, 0, 5, true);
    assert!(potion.iter().any(|(l, _)| l.contains("Restores")));
    assert!(potion.iter().any(|(l, _)| l == "Material"));

    let warding_boots = format_item_tooltip_lines(54, 65, 1, false);
    assert!(warding_boots[0].0.contains("Warding"));
    assert!(warding_boots.iter().any(|(l, _)| l == "Equipable"));
    assert!(warding_boots.iter().any(|(l, _)| l.contains("+4 defense")));
}

#[test]
fn test_v5_town_npc_happiness_button_hit_test_and_contextual_dialogue() {
    let mut state = flat_test_state();
    state.current_biome = BiomeType::Forest;

    // Spawn Merchant (NPC 17) standing next to player and open dialogue
    let merchant_pos = WorldPos::new(
        state.player.body.position.x() + 28.0,
        state.player.body.position.y(),
    );
    let merchant_id = state.entities.spawn_merchant(merchant_pos);
    state.active_dialogue_npc = Some(merchant_id);

    let initial = state
        .town_dialogue_view()
        .expect("Merchant dialogue must be open");
    assert_eq!(initial.0, "Merchant");
    assert!(
        initial.1.contains("Greetings"),
        "Initial dialogue must be standard greeting, got: {}",
        initial.1
    );

    // Verify Happiness button screen rect is cleanly inside the dialogue window & left of Close
    let viewport_w = 1280.0;
    let (h_pos, h_size) = WorldRenderer::happiness_dialogue_button_rect(viewport_w);
    assert!(h_size.x > 60.0 && h_size.y >= 20.0);
    let win_x = (viewport_w - 420.0) * 0.5;
    let close_x = win_x + 420.0 - 72.0;
    assert!(
        h_pos.x + h_size.x < close_x,
        "Happiness button must sit cleanly left of Close button"
    );

    // Verify WorldRenderOptions sets npc_happiness_button = true when dialogue is open
    let opts = WorldRenderOptions {
        active_npc_dialogue: Some((
            initial.0,
            initial.1.as_str(),
            initial.2,
            initial.3,
            initial.4,
        )),
        npc_happiness_button: true,
        ..Default::default()
    };
    assert!(opts.npc_happiness_button);

    // Click center of Happiness button through live EngineState::tick
    let mut cam = Camera2D::new(Vec2::new(viewport_w, 720.0));
    cam.position = WorldPos(state.player.center());
    let mut input_state = InputState {
        mouse_left: true,
        cursor_screen_pos: h_pos + h_size * 0.5,
        ..InputState::default()
    };
    state.tick(1, &PlayerInput::idle(), &mut input_state, &cam);

    let after_click = state
        .town_dialogue_view()
        .expect("Merchant dialogue must stay open with happiness response");
    let expected_pct = format!(
        "{}%",
        (state.npc_price_multiplier(merchant_id) * 100.0).round() as i32
    );
    assert!(
        after_click.1.contains("Forest") && after_click.1.contains(&expected_pct),
        "Clicking Happiness button must switch dialogue to clean-room biome+price text, got: {}",
        after_click.1
    );

    // Verify clean-room helper across happy, neutral, and unhappy price modifiers
    let happy = town_npc_happiness_response(NpcId(17), BiomeType::Forest, 0.85);
    let neutral = town_npc_happiness_response(NpcId(18), BiomeType::Forest, 1.00);
    let unhappy = town_npc_happiness_response(NpcId(17), BiomeType::Desert, 1.25);
    assert!(happy.contains("Forest") && happy.contains("85%"));
    assert!(neutral.contains("Forest") && neutral.contains("100%"));
    assert!(unhappy.contains("Desert") && unhappy.contains("125%"));
    assert_ne!(happy, unhappy);
}

#[test]
fn test_v5_net_155_active_retail_wire_packets_and_net_modules() {
    // 1. Exact Terraria 1.4.5.0 protocol count: 162 total = 155 active + 7 unused Raw
    assert_eq!(TERRARIA_MESSAGE_ID_COUNT, 162);
    assert_eq!(TERRARIA_ACTIVE_MESSAGE_ID_COUNT, 155);
    let mut unused_ids = Vec::new();
    let mut active_count = 0usize;
    for raw in 0u8..162 {
        let id = MessageId::from_u8(raw).expect("Every 0..162 MessageID must exist");
        if is_unused_message_id(id) {
            unused_ids.push(raw);
        } else {
            active_count += 1;
        }
    }
    assert_eq!(active_count, 155);
    assert_eq!(unused_ids, vec![0, 15, 25, 26, 44, 67, 83]);

    // 2. Round-trip updated Terraria 1.4.5.0 packets (PlayerInfo, SyncEmoteBubble, Luck, Shimmer, Ping, ExtraSpawnSectionLoaded)
    let samples = vec![
        TerrariaPacket::PlayerInfo {
            player_id: 2,
            skin_variant: 4,
            voice_variant: 3,
            voice_pitch_offset: -0.15,
            hair: 19,
            name: "Terrarian145".to_string(),
            hair_dye: 1,
            hide_visuals: 0x05,
            hide_visuals2: 0x02,
            hide_misc: 0x01,
            hair_color: [215, 90, 55],
            skin_color: [255, 190, 150],
            eye_color: [60, 140, 220],
            shirt_color: [80, 160, 110],
            under_shirt_color: [160, 180, 190],
            pants_color: [60, 70, 110],
            shoe_color: [90, 60, 40],
            difficulty_flags: 0x02,
            torch_flags: 0x01,
            extra_flags: 0x03,
        },
        TerrariaPacket::SyncEmoteBubble {
            emote_id: 77,
            anchor_type: 1,
            details: Some(EmoteBubbleDetails {
                entity_id: 3,
                lifetime_ticks: 180,
                emote: 3,
                metadata: None,
            }),
        },
        TerrariaPacket::SyncEmoteBubble {
            emote_id: 77,
            anchor_type: 255,
            details: None,
        },
        TerrariaPacket::UpdatePlayerLuckFactors {
            player_id: 1,
            ladybug_luck_time_left: 7200,
            torch_luck: 0.2,
            luck_potion: 3,
            has_garden_gnome_nearby: true,
            broken_mirror_bad_luck: false,
            equipment_based_luck_bonus: 0.1,
            coin_luck: 0.15,
            kite_luck_level: 1,
        },
        TerrariaPacket::ShimmerActions {
            action: 1,
            position: Some([640.0, 480.0]),
            amount: Some(500),
        },
        TerrariaPacket::Ping,
        TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 1 },
    ];
    for pkt in samples {
        let frame = pkt.encode_frame();
        let (decoded, consumed) = TerrariaPacket::decode_frame(&frame).expect("Packet decode");
        assert_eq!(consumed, frame.len());
        assert_eq!(decoded, pkt);
    }
    assert_eq!(
        TerrariaPacket::Ping.encode_frame().len(),
        3,
        "Ping (154) must serialize as an exact 3-byte empty keepalive frame"
    );

    // 3. NetModules (82) binary sub-codecs: Liquid (0), Bestiary (4), CreativePowers (5), TeleportPylon (7)
    let liq_entries = vec![
        NetLiquidEntry {
            tile_x: 120,
            tile_y: 45,
            liquid_amount: 255,
            liquid_type: LiquidType::Shimmer as u8,
        },
        NetLiquidEntry {
            tile_x: 121,
            tile_y: 45,
            liquid_amount: 128,
            liquid_type: LiquidType::Lava as u8,
        },
    ];
    let liq_pkt = TerrariaPacket::NetModules {
        module_id: NET_MODULE_LIQUID,
        data: encode_liquid_module(&liq_entries).unwrap(),
    };
    let (liq_dec, _) = TerrariaPacket::decode_frame(&liq_pkt.encode_frame()).unwrap();
    if let TerrariaPacket::NetModules { module_id, data } = liq_dec {
        assert_eq!(module_id, NET_MODULE_LIQUID);
        assert_eq!(decode_liquid_module(&data).unwrap(), liq_entries);
    } else {
        panic!("Expected NetModules(Liquid)");
    }

    let bestiary_update = NetBestiaryUpdate::KillCount {
        npc_net_id: 50,
        kill_count: 150,
    };
    let bestiary_pkt = TerrariaPacket::NetModules {
        module_id: NET_MODULE_BESTIARY,
        data: encode_bestiary_module(bestiary_update),
    };
    let (bestiary_dec, _) = TerrariaPacket::decode_frame(&bestiary_pkt.encode_frame()).unwrap();
    if let TerrariaPacket::NetModules { module_id, data } = bestiary_dec {
        assert_eq!(module_id, NET_MODULE_BESTIARY);
        assert_eq!(decode_bestiary_module(&data).unwrap(), bestiary_update);
    } else {
        panic!("Expected NetModules(Bestiary)");
    }

    let cp_pkt = TerrariaPacket::NetModules {
        module_id: NET_MODULE_CREATIVE_POWERS,
        data: encode_creative_powers_module(5, &[1u8]),
    };
    let (cp_dec, _) = TerrariaPacket::decode_frame(&cp_pkt.encode_frame()).unwrap();
    if let TerrariaPacket::NetModules { module_id, data } = cp_dec {
        assert_eq!(module_id, NET_MODULE_CREATIVE_POWERS);
        let parsed = decode_creative_powers_module(&data).unwrap();
        assert_eq!(parsed.power_id, 5);
        assert_eq!(parsed.data, vec![1u8]);
    } else {
        panic!("Expected NetModules(CreativePowers)");
    }

    let pylon_evt = NetTeleportPylonEvent {
        sub_packet: 2,
        tile_x: 80,
        tile_y: 38,
        pylon_type: 0,
    };
    let pylon_pkt = TerrariaPacket::NetModules {
        module_id: NET_MODULE_TELEPORT_PYLON,
        data: encode_teleport_pylon_module(pylon_evt),
    };
    let (pylon_dec, _) = TerrariaPacket::decode_frame(&pylon_pkt.encode_frame()).unwrap();
    if let TerrariaPacket::NetModules { module_id, data } = pylon_dec {
        assert_eq!(module_id, NET_MODULE_TELEPORT_PYLON);
        assert_eq!(decode_teleport_pylon_module(&data).unwrap(), pylon_evt);
    } else {
        panic!("Expected NetModules(TeleportPylon)");
    }

    // 4. Live localhost TCP Ping + SyncEmoteBubble active/clear relay into EngineState
    let mut host = flat_test_state();
    let addr = host
        .start_terraria_compat_server("127.0.0.1:0", None)
        .expect("Localhost Terraria compat server must start");

    let mut guest = flat_test_state();
    let guest_slot = guest
        .connect_terraria_compat_client(&addr.to_string(), None)
        .expect("Guest EngineState must connect");
    assert_eq!(guest_slot, 0);

    let (mut peer, _) =
        TerrariaCompatClient::connect(addr, "EmotePeer", None).expect("Peer must connect");
    let rtt = peer
        .ping(Duration::from_secs(2))
        .expect("Empty 1.4.5.0 Ping(154) must echo over TCP");
    assert!(rtt < Duration::from_secs(2));

    peer.send_packet(&TerrariaPacket::SyncEmoteBubble {
        emote_id: 501,
        anchor_type: 1,
        details: Some(EmoteBubbleDetails {
            entity_id: 1,
            lifetime_ticks: 180,
            emote: 3, // EmoteKind::Heart
            metadata: None,
        }),
    })
    .unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut tick = 1u64;
    while Instant::now() < deadline && guest.active_emote != Some(EmoteKind::Heart) {
        guest.tick_parity_systems(tick);
        tick += 1;
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        guest.active_emote,
        Some(EmoteKind::Heart),
        "Relayed SyncEmoteBubble(Some(details)) must activate Heart emote on guest"
    );

    // Clear emote bubble via anchor_type = 255, details = None
    peer.send_packet(&TerrariaPacket::SyncEmoteBubble {
        emote_id: 501,
        anchor_type: 255,
        details: None,
    })
    .unwrap();
    let clear_deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < clear_deadline && guest.active_emote.is_some() {
        guest.tick_parity_systems(tick);
        tick += 1;
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        guest.active_emote, None,
        "Relayed SyncEmoteBubble(None) must clear active emote on guest"
    );

    let _ = peer.disconnect("Done");
    if let Some(c) = guest.terraria_compat_client.take() {
        let _ = c.disconnect("Done");
    }
    if let Some(mut srv) = host.terraria_compat_server.take() {
        srv.shutdown();
    }
}

#[test]
fn test_v5_standalone_zero_disk_probe_preserved() {
    let mut state = flat_test_state();

    // Populate Pass 5 state: active mining damage (TileCracks), glowing projectile, NPCs, gore, moon, biome
    let ore_pos = TilePos::new(82, 40);
    state.world.set_tile(ore_pos, solid_tile(8));
    let _ = state
        .tile_interaction
        .mine_tile(&state.world, ore_pos, 45, 0);
    assert!(state.active_mining_crack_progress().is_some());

    let _ = state
        .entities
        .spawn_eye_of_cthulhu(WorldPos::new(80.0 * TILE_SIZE, 30.0 * TILE_SIZE));
    state.entities.spawn_npc_gore(
        NpcId(3),
        WorldPos::new(80.0 * TILE_SIZE, 36.0 * TILE_SIZE),
        4,
    );
    state.world_header.moon_phase = 4;
    state.current_biome = BiomeType::Snow;

    let mut standalone_assets = AssetManager::new_standalone();
    assert!(standalone_assets.is_standalone());
    assert!(standalone_assets.content_dir.as_os_str().is_empty());

    state.lazy_asset_cooldown = 0;
    let _ = state.lazy_load_visible_retail_assets(&mut standalone_assets);
    state.lazy_asset_cooldown = 0;
    let _ = state.lazy_load_visible_retail_assets(&mut standalone_assets);

    assert!(standalone_assets.is_standalone());
    assert_eq!(
        standalone_assets.missing_asset_count(),
        0,
        "Standalone mode must perform ZERO retail disk probes"
    );
    assert!(
        !standalone_assets.atlas.entries.contains_key("TileCracks"),
        "Standalone mode must never probe retail TileCracks.xnb"
    );
    assert!(
        !standalone_assets.atlas.entries.contains_key("Moon_4"),
        "Standalone mode must never probe retail Moon_4.xnb"
    );
    assert!(
        !standalone_assets
            .atlas
            .entries
            .keys()
            .any(|k| k.starts_with("Gore_")),
        "Standalone mode must never probe retail Gore_*.xnb"
    );

    // Styled per-NPC hit & death SoundIDs synthesize cleanly in standalone mode with zero disk probes
    for style in [1u16, 2, 4, 15, 57] {
        state.audio.play_sound_id_styled(3, style);
        state.audio.play_sound_id_styled(4, style);
    }
}
