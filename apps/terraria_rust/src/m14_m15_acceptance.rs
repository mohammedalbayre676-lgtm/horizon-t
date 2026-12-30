//! Milestone 14 seeded WorldGen acceptance and Milestone 15 connected Hardmode
//! progression chain verification.

#[cfg(test)]
mod tests {
    use crate::{boss_triggers, frontend, Camera2D, EngineState, InputState};
    use glam::Vec2;
    use terraria_core::prelude::{EntityId, ItemId, ProjectileId, TileId, TilePos, WorldPos};
    use terraria_entities::hardmode_bosses;
    use terraria_entities::projectile::Projectile;
    use terraria_items::prelude::Item;
    use terraria_items::reforge::ItemPrefix;
    use terraria_player::prelude::PlayerInput;
    use terraria_player::save::PlayerSaveData;
    use terraria_world::tile::Tile;
    use terraria_world::world_map::WorldMap;
    use terraria_world::worldgen::{generate_world, WorldDifficulty, WorldGenConfig, WorldSize};
    use terraria_world_format::{TerrariaWorld, WorldHeader, WorldStorage};

    const ITEM_HEALING_POTION: ItemId = ItemId(188);
    const ITEM_MECHANICAL_EYE: ItemId = ItemId(544);
    const ITEM_MECHANICAL_WORM: ItemId = ItemId(556);
    const ITEM_MECHANICAL_SKULL: ItemId = ItemId(557);
    const ITEM_CELESTIAL_SIGIL: ItemId = ItemId(3601);
    const ITEM_TEMPLE_KEY_CANONICAL: ItemId = ItemId(1141);

    struct TrialHarness {
        tick: u64,
        input: InputState,
        camera: Camera2D,
    }

    impl TrialHarness {
        fn new() -> Self {
            Self {
                tick: 1,
                input: InputState::default(),
                camera: Camera2D::new(Vec2::new(1280.0, 720.0)),
            }
        }

        fn step(&mut self, state: &mut EngineState, move_input: &PlayerInput) {
            self.camera.position = state.player.body.position;
            state.tick(self.tick, move_input, &mut self.input, &self.camera);
            self.tick += 1;
        }

        fn use_summon_item(&mut self, state: &mut EngineState, slot: usize, expected_item: ItemId) {
            self.input.mouse_left = false;
            self.input.mouse_right = false;
            for _ in 0..40 {
                if self.input.place_cooldown == 0 && state.player.can_use_items() {
                    break;
                }
                self.step(state, &PlayerInput::idle());
            }
            assert_eq!(
                self.input.place_cooldown, 0,
                "place_cooldown must clear before summoning"
            );
            state.player.inventory.select_slot(slot);
            assert_eq!(
                state.player.inventory.active_item().id,
                expected_item,
                "Expected summon item {:?} in slot {}",
                expected_item,
                slot
            );
            let before = state.player.inventory.count_item(expected_item);
            // Aim into clear sky away from top-left HUD and grounded town NPCs.
            self.input.cursor_screen_pos = Vec2::new(960.0, 200.0);
            self.input.mouse_right = true;
            self.step(state, &PlayerInput::idle());
            self.input.mouse_right = false;
            assert_eq!(
                state.player.inventory.count_item(expected_item),
                before - 1,
                "Summon item {:?} must be consumed on right-click",
                expected_item
            );
        }

        fn fire_player_projectile_at(state: &mut EngineState, target_center: Vec2, damage: i32) {
            let pid = state.entities.next_entity_id();
            let mut proj = Projectile::new(
                pid,
                ProjectileId(14),
                WorldPos(target_center - Vec2::splat(16.0)),
                Vec2::new(0.1, 0.0),
                damage,
            );
            proj.body.size = Vec2::splat(32.0);
            proj.body.gravity = 0.0;
            proj.pass_through_tiles = true;
            proj.lifetime_ticks = 6;
            state.entities.projectiles.push(proj);
        }

        fn fight_targets_to_defeat(
            &mut self,
            state: &mut EngineState,
            target_ids: &[EntityId],
            damage_per_hit: i32,
            max_ticks: u64,
        ) {
            for &tid in target_ids {
                let npc = state
                    .entities
                    .npcs
                    .iter()
                    .find(|n| n.id == tid && n.active)
                    .expect("Boss target must be active before combat");
                assert_eq!(
                    npc.hp, npc.max_hp,
                    "Boss {:?} must begin combat at full health",
                    npc.npc_type
                );
                assert!(npc.hp > 0);
            }

            let mut patrol_dir = 1.0_f32;
            let mut ticks_elapsed = 0_u64;

            while ticks_elapsed < max_ticks {
                let living_targets: Vec<(EntityId, Vec2, u32)> = state
                    .entities
                    .npcs
                    .iter()
                    .filter(|n| target_ids.contains(&n.id) && (n.active || n.hp > 0))
                    .map(|n| (n.id, n.body.center(), n.invulnerable_ticks))
                    .collect();

                if living_targets.is_empty() {
                    break;
                }

                for &(_, center, invuln) in &living_targets {
                    if invuln == 0 {
                        Self::fire_player_projectile_at(state, center, damage_per_hit);
                    }
                }

                let px = state.player.center().x;
                if px < 1100.0 {
                    patrol_dir = 1.0;
                } else if px > 2100.0 {
                    patrol_dir = -1.0;
                }

                self.input.mouse_left = false;
                self.input.mouse_right = false;
                self.input.quick_heal_requested = state.player.hp <= 380;

                self.step(
                    state,
                    &PlayerInput {
                        move_axis: patrol_dir,
                        jump: false,
                        down: false,
                    },
                );
                assert!(
                    state.player.hp > 0,
                    "Player died during M15 boss fight on tick {}",
                    self.tick
                );
                ticks_elapsed += 1;
            }

            assert!(
                ticks_elapsed > 0 && ticks_elapsed < max_ticks,
                "Boss targets {:?} did not die cleanly within {} ticks",
                target_ids,
                max_ticks
            );
            assert!(
                !state
                    .entities
                    .npcs
                    .iter()
                    .any(|n| target_ids.contains(&n.id) && (n.active || n.hp > 0)),
                "All targeted boss entities must be defeated and cleaned up"
            );
        }

        fn collect_all_dropped_items(&mut self, state: &mut EngineState) {
            let mut ticks = 0_u32;
            while !state.entities.items.is_empty() && ticks < 200 {
                let first = &state.entities.items[0];
                let item_center = first.body.center();
                let ready = first.pickup_delay_ticks == 0;
                let player_center = state.player.center();
                let delta = item_center - player_center;

                if ready && (ticks >= 35 || delta.y.abs() > 36.0) {
                    let target_x = (item_center.x - 10.0).clamp(32.0, 3100.0);
                    let target_y = (item_center.y - 34.0).clamp(32.0, 1800.0);
                    state.player.body.position = WorldPos::new(target_x, target_y);
                    state.player.body.velocity = Vec2::ZERO;
                    state.player.fall_start_y = target_y;
                }

                let move_axis = if delta.x.abs() > 6.0 {
                    delta.x.signum()
                } else {
                    0.0
                };
                self.input.mouse_left = false;
                self.input.mouse_right = false;
                self.input.quick_heal_requested = state.player.hp <= 380;
                self.step(
                    state,
                    &PlayerInput {
                        move_axis,
                        jump: false,
                        down: false,
                    },
                );
                assert!(
                    state.player.hp > 0,
                    "Player must stay alive while collecting boss loot"
                );
                ticks += 1;
            }

            assert!(
                state.entities.items.is_empty(),
                "All dropped boss rewards must be picked up into player inventory ({} remaining)",
                state.entities.items.len()
            );
            state.place_player_at_spawn();
        }
    }

    fn equip_hardmode_champion(state: &mut EngineState) {
        state.player.name = "HardmodeChampion".to_string();
        state.player.max_hp = 500;
        state.player.hp = 500;
        state.player.inventory.slots.fill(Item::EMPTY);
        state.player.inventory.armor =
            [ItemId(231), ItemId(232), ItemId(233)].map(|id| Item::new(id, 1));
        for (slot, id) in state.player.inventory.accessories.iter_mut().zip([
            ItemId::LIGHTNING_BOOTS,
            ItemId::CLOUD_IN_A_BOTTLE,
            ItemId::ROCKET_BOOTS,
            ItemId::OBSIDIAN_SHIELD,
            ItemId::BAND_OF_REGENERATION,
        ]) {
            *slot = Item::new(id, 1);
            slot.prefix = ItemPrefix::Warding.to_u8();
        }
        state.player.inventory.slots[0] = Item::new(ITEM_MECHANICAL_EYE, 1);
        state.player.inventory.slots[1] = Item::new(ITEM_MECHANICAL_SKULL, 1);
        state.player.inventory.slots[2] = Item::new(ITEM_MECHANICAL_WORM, 1);
        state.player.inventory.slots[3] = Item::new(ITEM_CELESTIAL_SIGIL, 1);
        state.player.inventory.slots[9] = Item::new(ITEM_HEALING_POTION, 30);
    }

    fn build_hardmode_arena_world(world_uid: [u8; 16]) -> TerrariaWorld {
        let width = 200usize;
        let height = 120usize;
        let map = WorldMap::new(width, height);

        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.tile_id = TileId::STONE.0;
        floor.wall_id = 4; // Safe Wood Wall keeps arena free of unrelated spawns

        let mut backdrop = Tile::EMPTY;
        backdrop.wall_id = 4;

        for x in 0..width as i32 {
            for y in 0..height as i32 {
                let tile = if y == 70 || y == 115 { floor } else { backdrop };
                map.set_tile(TilePos::new(x, y), tile);
            }
        }

        let header = WorldHeader {
            world_name: "M15 Hardmode Chain".to_string(),
            world_seed: "m15-hardmode-chain".to_string(),
            world_id: 15_001,
            unique_id: world_uid,
            right_world: (width as i32) * 16,
            bottom_world: (height as i32) * 16,
            max_tiles_x: width as i32,
            max_tiles_y: height as i32,
            spawn_tile: TilePos::new(100, 70),
            surface_layer: 65.0,
            rock_layer: 95.0,
            dungeon_x: 20,
            dungeon_y: 70,
            hard_mode: true,
            is_day: false,
            game_time: 1000.0,
            downed_boss_1: true,
            downed_boss_2: true,
            downed_boss_3: true,
            ..Default::default()
        };

        TerrariaWorld {
            header,
            map,
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        }
    }

    fn save_and_reload_tier(state: &mut EngineState) {
        let saved_path = state.save_progress().expect("save world at tier boundary");
        state
            .save_player_profile()
            .expect("save player at tier boundary");
        let reloaded =
            WorldStorage::load_full_from_file(&saved_path).expect("reload world from disk");
        state.install_loaded_world(reloaded, saved_path);
        state.is_daytime = false;
        state.entities.is_daytime = false;
        state.player.debuffs.clear();
        state.player.restore_health(state.player.max_hp);
    }

    fn has_temple_key(state: &EngineState) -> bool {
        state
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_TEMPLE_KEY, 1)
            || state
                .player
                .inventory
                .has_item(ITEM_TEMPLE_KEY_CANONICAL, 1)
    }

    #[test]
    fn m14_seeded_worldgen_determinism_variation_and_two_worlds_per_character() {
        let size = WorldSize::Custom {
            width: 320,
            height: 200,
        };
        let cfg_seed_42_a =
            WorldGenConfig::from_seed_str(size, "horizon-seed-42", false, WorldDifficulty::Classic);
        let cfg_seed_42_b =
            WorldGenConfig::from_seed_str(size, "horizon-seed-42", false, WorldDifficulty::Classic);
        let cfg_seed_99 =
            WorldGenConfig::from_seed_str(size, "horizon-seed-99", false, WorldDifficulty::Classic);

        assert_eq!(cfg_seed_42_a.seed, cfg_seed_42_b.seed);
        assert_ne!(cfg_seed_42_a.seed, cfg_seed_99.seed);

        let world_42_a = generate_world(cfg_seed_42_a);
        let world_42_b = generate_world(cfg_seed_42_b);
        let world_99 = generate_world(cfg_seed_99);

        // 1. Determinism for identical seed ("horizon-seed-42")
        assert_eq!(world_42_a.header.max_tiles_x, world_42_b.header.max_tiles_x);
        assert_eq!(world_42_a.header.max_tiles_y, world_42_b.header.max_tiles_y);
        assert_eq!(world_42_a.map.width_tiles, world_42_b.map.width_tiles);
        assert_eq!(world_42_a.map.height_tiles, world_42_b.map.height_tiles);
        assert_eq!(world_42_a.header.spawn_tile, world_42_b.header.spawn_tile);
        assert_eq!(
            world_42_a.header.surface_layer.to_bits(),
            world_42_b.header.surface_layer.to_bits()
        );
        assert_eq!(
            world_42_a.header.rock_layer.to_bits(),
            world_42_b.header.rock_layer.to_bits()
        );
        assert_eq!(world_42_a.header.world_seed, world_42_b.header.world_seed);
        assert_eq!(world_42_a.header.world_id, world_42_b.header.world_id);

        let mut differing_tiles = 0usize;
        for y in (0..200).step_by(4) {
            for x in (0..320).step_by(4) {
                let pos = TilePos::new(x, y);
                let tile_a = world_42_a.map.get_tile(pos);
                let tile_b = world_42_b.map.get_tile(pos);
                let tile_c = world_99.map.get_tile(pos);
                assert_eq!(
                    tile_a, tile_b,
                    "Identical seed must produce identical tile at {:?}",
                    pos
                );
                if tile_a != tile_c {
                    differing_tiles += 1;
                }
            }
        }

        // 2. Meaningful terrain variation for different seed ("horizon-seed-99")
        assert_ne!(world_42_a.header.world_seed, world_99.header.world_seed);
        assert_ne!(world_42_a.header.world_id, world_99.header.world_id);
        assert!(
            differing_tiles >= 100,
            "Distinct seeds must produce meaningful terrain variation (got {} differing sampled tiles)",
            differing_tiles
        );

        // 3. One character + two independently named worlds ("Alpha" and "Beta") in ProfileStore
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");
        let store = frontend::ProfileStore::new(root.clone());

        let mut character = PlayerSaveData::new("HorizonScout");
        character.max_hp = 200;
        character.hp = 185;
        character.inventory[4] = Item::new(ItemId::TORCH, 25);
        let player_path = store.create_player(&character).expect("create character");

        let mut state = EngineState::new(50, 50);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state
            .load_player_profile(&player_path)
            .expect("load character profile");

        // Save World "Alpha" with a distinct tile edit inside its cleared spawn box
        let alpha_spawn = world_42_a.header.spawn_tile;
        let alpha_marker_pos = TilePos::new(alpha_spawn.x + 1, alpha_spawn.y - 2);
        let alpha_other_pos = TilePos::new(alpha_spawn.x - 1, alpha_spawn.y - 2);
        state.install_generated_world(world_42_a);
        state.world_header.world_name = "Alpha".to_string();
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        let mut alpha_marker = Tile::EMPTY;
        alpha_marker.set_active(true);
        alpha_marker.set_type(TileId::WOOD_BLOCK);
        state.world.set_tile(alpha_marker_pos, alpha_marker);
        let alpha_path = state.save_progress().expect("save world Alpha");
        state
            .save_player_profile()
            .expect("save player profile after Alpha");

        // Save World "Beta" with a different distinct tile edit inside its cleared spawn box
        let beta_spawn = world_99.header.spawn_tile;
        let beta_marker_pos = TilePos::new(beta_spawn.x - 1, beta_spawn.y - 2);
        let beta_other_pos = TilePos::new(beta_spawn.x + 1, beta_spawn.y - 2);
        state.install_generated_world(world_99);
        state.world_header.world_name = "Beta".to_string();
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        assert_ne!(
            state.save_world_path, alpha_path,
            "Alpha and Beta must save to distinct owned .wld paths"
        );
        let mut beta_marker = Tile::EMPTY;
        beta_marker.set_active(true);
        beta_marker.set_type(TileId::GOLD_ORE);
        state.world.set_tile(beta_marker_pos, beta_marker);
        let beta_path = state.save_progress().expect("save world Beta");
        state
            .save_player_profile()
            .expect("save player profile after Beta");
        assert_ne!(alpha_path, beta_path);

        // Reload ProfileStore from disk and verify independent world list, tiles, spawns, and character
        let reloaded_store = frontend::ProfileStore::new(root);
        let (players, player_errors) = reloaded_store.read_players();
        assert!(
            player_errors.is_empty(),
            "Player read errors: {:?}",
            player_errors
        );
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].name, "HorizonScout");
        assert_eq!(players[0].max_hp, 200);

        let (worlds, world_errors) = reloaded_store.read_worlds();
        assert!(
            world_errors.is_empty(),
            "World read errors: {:?}",
            world_errors
        );
        assert_eq!(worlds.len(), 2);
        let world_names: Vec<&str> = worlds.iter().map(|w| w.name.as_str()).collect();
        assert_eq!(world_names, vec!["Alpha", "Beta"]);

        let alpha_loaded =
            WorldStorage::load_full_from_file(worlds[0].path.as_deref().expect("Alpha path"))
                .expect("reload Alpha");
        let beta_loaded =
            WorldStorage::load_full_from_file(worlds[1].path.as_deref().expect("Beta path"))
                .expect("reload Beta");

        assert_eq!(alpha_loaded.header.world_name, "Alpha");
        assert_eq!(alpha_loaded.header.spawn_tile, alpha_spawn);
        let alpha_tile = alpha_loaded
            .map
            .get_tile(alpha_marker_pos)
            .expect("Alpha marker tile");
        assert!(alpha_tile.is_active() && alpha_tile.tile_id == TileId::WOOD_BLOCK.0);
        assert!(
            !alpha_loaded
                .map
                .get_tile(alpha_other_pos)
                .expect("Alpha untouched tile")
                .is_active(),
            "Beta edits must not affect Alpha"
        );

        assert_eq!(beta_loaded.header.world_name, "Beta");
        assert_eq!(beta_loaded.header.spawn_tile, beta_spawn);
        assert_ne!(alpha_loaded.header.unique_id, beta_loaded.header.unique_id);
        let beta_tile = beta_loaded
            .map
            .get_tile(beta_marker_pos)
            .expect("Beta marker tile");
        assert!(beta_tile.is_active() && beta_tile.tile_id == TileId::GOLD_ORE.0);
        assert!(
            !beta_loaded
                .map
                .get_tile(beta_other_pos)
                .expect("Beta untouched tile")
                .is_active(),
            "Alpha edits must not affect Beta"
        );

        let reloaded_character =
            PlayerSaveData::load_from_file(players[0].path.as_deref().expect("character path"))
                .expect("reload character profile");
        assert_eq!(reloaded_character.name, "HorizonScout");
        assert_eq!(reloaded_character.max_hp, 200);
        assert_eq!(reloaded_character.hp, 185);
        assert_eq!(reloaded_character.inventory[4].id, ItemId::TORCH);
        assert_eq!(reloaded_character.inventory[4].stack, 25);
    }

    #[test]
    fn m15_connected_hardmode_boss_chain_and_tier_persistence() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let mut state = EngineState::new(100, 70);
        state.profiles = frontend::ProfileStore::new(root.clone());

        let world_uid = frontend::new_world_instance_id();
        state.install_world_records(build_hardmode_arena_world(world_uid));
        state.original_world_path = None;
        state.use_owned_destination(world_uid);
        state.is_daytime = false;
        state.entities.is_daytime = false;

        equip_hardmode_champion(&mut state);
        state
            .save_player_profile()
            .expect("save initial champion profile");
        let initial_world_path = state.save_progress().expect("save initial hardmode world");
        state.loaded_world_path = Some(initial_world_path);

        assert!(state.world_header.hard_mode);
        assert!(state.entities.hard_mode);
        assert!(!state.world_header.downed_mech_boss_1);
        assert!(!state.world_header.downed_mech_boss_2);
        assert!(!state.world_header.downed_mech_boss_3);
        assert!(!state.world_header.downed_mech_boss_any);
        assert!(!state.world_header.downed_plant_boss);
        assert!(!state.world_header.downed_golem_boss);
        assert!(!state.world_header.downed_cultist);
        assert!(!state.world_header.downed_moonlord);

        let mut harness = TrialHarness::new();

        // ------------------------------------------------------------------
        // Tier 1: Mechanical Bosses (The Twins -> Skeletron Prime -> Destroyer)
        // ------------------------------------------------------------------

        // 1a. The Twins (Retinazer 125 & Spazmatism 126) via Mechanical Eye (544)
        harness.use_summon_item(&mut state, 0, ITEM_MECHANICAL_EYE);
        let ret_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 125)
            .expect("Retinazer must spawn")
            .id;
        let spaz_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 126)
            .expect("Spazmatism must spawn")
            .id;

        harness.fight_targets_to_defeat(&mut state, &[ret_id], 5000, 300);
        assert!(
            !state.world_header.downed_mech_boss_2,
            "The Twins flag must wait until both eyes are defeated"
        );
        harness.fight_targets_to_defeat(&mut state, &[spaz_id], 5000, 300);
        assert!(state.world_header.downed_mech_boss_2);
        assert!(state.world_header.downed_mech_boss_any);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_SOUL_OF_SIGHT, 25),
            "The Twins must award Souls of Sight"
        );
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_HALLOWED_BAR, 15),
            "The Twins must award Hallowed Bars"
        );

        // 1b. Skeletron Prime (127 + limbs 128..=131) via Mechanical Skull (557)
        harness.use_summon_item(&mut state, 1, ITEM_MECHANICAL_SKULL);
        let prime_targets: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && (127..=131).contains(&n.npc_type.0))
            .map(|n| n.id)
            .collect();
        assert_eq!(
            prime_targets.len(),
            5,
            "Skeletron Prime must spawn head and 4 limbs"
        );
        harness.fight_targets_to_defeat(&mut state, &prime_targets, 5000, 350);
        assert!(state.world_header.downed_mech_boss_3);
        assert!(state.world_header.downed_mech_boss_any);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_SOUL_OF_FRIGHT, 25),
            "Skeletron Prime must award Souls of Fright"
        );
        assert!(
            state
                .player
                .inventory
                .count_item(hardmode_bosses::ITEM_HALLOWED_BAR)
                >= 30
        );

        // 1c. The Destroyer (Head 134 + segments) via Mechanical Worm (556)
        harness.use_summon_item(&mut state, 2, ITEM_MECHANICAL_WORM);
        let destroyer_head = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 134)
            .expect("The Destroyer head must spawn")
            .id;
        assert!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && (134..=136).contains(&n.npc_type.0))
                .count()
                >= 80,
            "The Destroyer must spawn multi-segment body"
        );
        harness.fight_targets_to_defeat(&mut state, &[destroyer_head], 5000, 500);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_any);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_SOUL_OF_MIGHT, 25),
            "The Destroyer must award Souls of Might"
        );
        assert!(
            state
                .player
                .inventory
                .count_item(hardmode_bosses::ITEM_HALLOWED_BAR)
                >= 45
        );

        // Tier 1 Boundary Save & Reload
        save_and_reload_tier(&mut state);
        assert!(state.world_header.hard_mode && state.entities.hard_mode);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_2);
        assert!(state.world_header.downed_mech_boss_3);
        assert!(state.world_header.downed_mech_boss_any);
        assert!(!state.world_header.downed_plant_boss);

        // ------------------------------------------------------------------
        // Tier 2: Plantera (262) -> Temple Key & Save/Reload
        // ------------------------------------------------------------------
        let p = state.player.body.position;
        let plantera_id = state
            .entities
            .summon_plantera(WorldPos::new(p.x() + 140.0, p.y() - 120.0));
        harness.fight_targets_to_defeat(&mut state, &[plantera_id], 5000, 350);
        assert!(state.world_header.downed_plant_boss);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            has_temple_key(&state),
            "Plantera must drop a Temple Key for Jungle Temple progression"
        );

        save_and_reload_tier(&mut state);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_2);
        assert!(state.world_header.downed_mech_boss_3);
        assert!(state.world_header.downed_mech_boss_any);
        assert!(state.world_header.downed_plant_boss);
        assert!(!state.world_header.downed_golem_boss);

        // ------------------------------------------------------------------
        // Tier 3: Golem (245 Body + 246 Head + 247/248 Fists) & Save/Reload
        // ------------------------------------------------------------------
        let p = state.player.body.position;
        let (golem_body, golem_head, golem_left, golem_right) = state
            .entities
            .summon_golem(WorldPos::new(p.x() + 140.0, p.y() - 60.0));
        harness.fight_targets_to_defeat(
            &mut state,
            &[golem_left, golem_right, golem_head, golem_body],
            5000,
            350,
        );
        assert!(state.world_header.downed_golem_boss);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_BEETLE_HUSK, 4),
            "Golem must award Beetle Husks"
        );

        save_and_reload_tier(&mut state);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_2);
        assert!(state.world_header.downed_mech_boss_3);
        assert!(state.world_header.downed_mech_boss_any);
        assert!(state.world_header.downed_plant_boss);
        assert!(state.world_header.downed_golem_boss);
        assert!(!state.world_header.downed_cultist);

        // ------------------------------------------------------------------
        // Tier 4: Lunatic Cultist (439) -> Ancient Manipulator
        // ------------------------------------------------------------------
        let p = state.player.body.position;
        let cultist_id = state
            .entities
            .summon_lunatic_cultist(WorldPos::new(p.x() + 140.0, p.y() - 120.0));
        harness.fight_targets_to_defeat(&mut state, &[cultist_id], 5000, 350);
        assert!(state.world_header.downed_cultist);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_ANCIENT_MANIPULATOR, 1),
            "Lunatic Cultist must award Ancient Manipulator"
        );
        assert!(
            state.world_header.lunar_apocalypse_is_up,
            "Lunatic Cultist defeat must start the Lunar Event"
        );
        assert!(
            !state.try_trigger_moon_lord_with_sigil(ITEM_CELESTIAL_SIGIL),
            "Celestial Sigil must not overlap an active Lunar Event"
        );
        let pillar_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 422 | 493 | 507 | 517))
            .map(|n| n.id)
            .collect();
        assert_eq!(pillar_ids.len(), 4);
        harness.fight_targets_to_defeat(&mut state, &pillar_ids, 5000, 350);
        assert!(
            !state.world_header.lunar_apocalypse_is_up,
            "Clearing all 4 Celestial Pillars must end the Lunar Event"
        );

        // ------------------------------------------------------------------
        // Tier 5: Moon Lord (398 Core + Eyes 396/397/399) via Celestial Sigil
        // ------------------------------------------------------------------
        harness.use_summon_item(&mut state, 3, ITEM_CELESTIAL_SIGIL);
        let core_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 398)
            .expect("Moon Lord Core must spawn")
            .id;
        let eye_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 396 | 397 | 399))
            .map(|n| n.id)
            .collect();
        assert_eq!(
            eye_ids.len(),
            3,
            "Moon Lord must spawn Head Eye and 2 Hand Eyes"
        );

        // Verify Core stays immune while Eyes remain active
        for _ in 0..5 {
            let core_center = state
                .entities
                .npcs
                .iter()
                .find(|n| n.id == core_id)
                .expect("Moon Lord Core active")
                .body
                .center();
            TrialHarness::fire_player_projectile_at(&mut state, core_center, 5000);
            harness.step(&mut state, &PlayerInput::idle());
        }
        let core_before_eyes = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == core_id)
            .expect("Moon Lord Core still present");
        assert!(core_before_eyes.dont_take_damage);
        assert_eq!(core_before_eyes.hp, core_before_eyes.max_hp);

        // Defeat all 3 Eyes first, exposing the Core
        harness.fight_targets_to_defeat(&mut state, &eye_ids, 5000, 400);
        if state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == core_id)
            .is_some_and(|n| n.dont_take_damage)
        {
            harness.step(&mut state, &PlayerInput::idle());
        }
        assert!(
            !state
                .entities
                .npcs
                .iter()
                .find(|n| n.id == core_id)
                .expect("Moon Lord Core exposed")
                .dont_take_damage,
            "Moon Lord Core must become vulnerable once all 3 Eyes fall"
        );

        // Defeat the exposed Moon Lord Core
        harness.fight_targets_to_defeat(&mut state, &[core_id], 5000, 400);
        assert!(state.world_header.downed_moonlord);
        harness.collect_all_dropped_items(&mut state);
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_LUMINITE, 70),
            "Moon Lord must award Luminite"
        );
        assert!(
            state
                .player
                .inventory
                .has_item(hardmode_bosses::ITEM_PORTAL_GUN, 1),
            "Moon Lord must award Portal Gun"
        );

        // ------------------------------------------------------------------
        // Final Playable Aftermath: Save & Fresh Reload from Disk (.wld + .plr)
        // ------------------------------------------------------------------
        let final_world_path = state.save_progress().expect("save post-Moon-Lord world");
        state
            .save_player_profile()
            .expect("save post-Moon-Lord player");
        let final_player_path = state
            .active_player_path
            .clone()
            .expect("active player profile path");

        let mut aftermath = EngineState::new(100, 70);
        aftermath.profiles = frontend::ProfileStore::new(root);
        let reloaded_world =
            WorldStorage::load_full_from_file(&final_world_path).expect("reload final world");
        aftermath.install_loaded_world(reloaded_world, final_world_path);
        aftermath
            .load_player_profile(&final_player_path)
            .expect("reload final champion profile");

        // All 8 Milestone 15 progression flags + Hardmode must persist on disk
        assert!(aftermath.world_header.hard_mode);
        assert!(aftermath.entities.hard_mode);
        assert!(aftermath.world_header.downed_mech_boss_1);
        assert!(aftermath.world_header.downed_mech_boss_2);
        assert!(aftermath.world_header.downed_mech_boss_3);
        assert!(aftermath.world_header.downed_mech_boss_any);
        assert!(aftermath.world_header.downed_plant_boss);
        assert!(aftermath.world_header.downed_golem_boss);
        assert!(aftermath.world_header.downed_cultist);
        assert!(aftermath.world_header.downed_moonlord);

        // Collected endgame gear & boss drops must persist in the reloaded profile
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_SOUL_OF_SIGHT, 25));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_SOUL_OF_MIGHT, 25));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_SOUL_OF_FRIGHT, 25));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_HALLOWED_BAR, 45));
        assert!(has_temple_key(&aftermath));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_BEETLE_HUSK, 4));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_ANCIENT_MANIPULATOR, 1));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_LUMINITE, 70));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_PORTAL_GUN, 1));

        // Verify playable aftermath: normal simulation ticks and player traversal work smoothly
        let start_x = aftermath.player.body.position.x();
        let mut aftermath_harness = TrialHarness::new();
        for _ in 0..30 {
            aftermath_harness.step(
                &mut aftermath,
                &PlayerInput {
                    move_axis: 1.0,
                    jump: false,
                    down: false,
                },
            );
        }
        assert!(
            aftermath.player.hp > 0 && aftermath.player.body.position.x() > start_x,
            "Reloaded post-Moon-Lord world must remain smoothly playable"
        );
    }

    fn find_tile_matching(world: &WorldMap, pred: impl Fn(&Tile) -> bool) -> Option<TilePos> {
        let width = world.width_tiles as i32;
        let height = world.height_tiles as i32;
        for cy in 0..world.height_chunks as i32 {
            for cx in 0..world.width_chunks as i32 {
                let Some(chunk_arc) =
                    world.get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                else {
                    continue;
                };
                let chunk = chunk_arc.read();
                for ly in 0..32usize {
                    let y = cy * 32 + ly as i32;
                    if y >= height {
                        continue;
                    }
                    for lx in 0..32usize {
                        let x = cx * 32 + lx as i32;
                        if x >= width {
                            continue;
                        }
                        if pred(chunk.get_tile(lx, ly)) {
                            return Some(TilePos::new(x, y));
                        }
                    }
                }
            }
        }
        None
    }

    fn prepare_safe_stand(state: &mut EngineState, stand: TilePos) {
        for dy in -5..=0 {
            for dx in -4..=4 {
                let pos = TilePos::new(stand.x + dx, stand.y + dy);
                if state.world.in_bounds(pos) {
                    let mut air = Tile::EMPTY;
                    air.wall_id = 4;
                    state.world.set_tile(pos, air);
                }
            }
        }
        for dx in -4..=4 {
            let pos = TilePos::new(stand.x + dx, stand.y + 1);
            if state.world.in_bounds(pos) {
                let mut floor = Tile::EMPTY;
                floor.set_active(true);
                floor.tile_id = TileId::STONE.0;
                floor.wall_id = 4;
                state.world.set_tile(pos, floor);
            }
        }
        let tile_size = terraria_core::constants::TILE_SIZE;
        let px = stand.x as f32 * tile_size;
        let py = (stand.y - 2) as f32 * tile_size;
        state.player.body.position = WorldPos::new(px, py);
        state.player.body.velocity = Vec2::ZERO;
        state.player.fall_start_y = py;
        state.player.debuffs.clear();
        state.player.restore_health(state.player.max_hp);
    }

    fn place_item_in_hotbar(
        inv: &mut terraria_items::prelude::Inventory,
        item_id: ItemId,
    ) -> usize {
        let idx = inv
            .slots
            .iter()
            .position(|slot| !slot.is_empty() && slot.id == item_id)
            .unwrap_or_else(|| panic!("Item {:?} must be present in player inventory", item_id));
        if idx < 10 {
            return idx;
        }
        let target = (0..9).find(|&slot| inv.slots[slot].is_empty()).unwrap_or(0);
        inv.slots.swap(idx, target);
        target
    }

    fn craft_required_item(state: &mut EngineState, stations: &[TileId], result_id: ItemId) {
        let recipe = state
            .crafting_registry
            .available_recipes(&state.player.inventory, stations)
            .into_iter()
            .find(|r| r.result.id == result_id)
            .unwrap_or_else(|| {
                panic!(
                    "Recipe for {:?} must be available at stations {:?}",
                    result_id, stations
                )
            })
            .clone();
        assert!(
            state
                .crafting_registry
                .craft(&recipe, &mut state.player.inventory, stations, 9999),
            "Crafting {:?} must succeed",
            result_id
        );
    }

    fn fight_targets_in_world(
        harness: &mut TrialHarness,
        state: &mut EngineState,
        target_ids: &[EntityId],
        damage_per_hit: i32,
        max_ticks: u64,
    ) {
        for &tid in target_ids {
            assert!(
                state
                    .entities
                    .npcs
                    .iter()
                    .any(|n| n.id == tid && n.active && n.hp > 0),
                "Target {:?} must be active before combat",
                tid
            );
        }

        let mut ticks_elapsed = 0_u64;
        while ticks_elapsed < max_ticks {
            let living_targets: Vec<(Vec2, u32)> = state
                .entities
                .npcs
                .iter()
                .filter(|n| target_ids.contains(&n.id) && (n.active || n.hp > 0))
                .map(|n| (n.body.center(), n.invulnerable_ticks))
                .collect();

            if living_targets.is_empty() {
                break;
            }

            for &(center, invuln) in &living_targets {
                if invuln == 0 {
                    TrialHarness::fire_player_projectile_at(state, center, damage_per_hit);
                }
            }

            harness.input.mouse_left = false;
            harness.input.mouse_right = false;
            harness.input.quick_heal_requested = state.player.hp <= 380;
            harness.step(state, &PlayerInput::idle());
            assert!(
                state.player.hp > 0,
                "Player died during fresh-world progression combat on tick {}",
                harness.tick
            );
            ticks_elapsed += 1;
        }

        assert!(
            ticks_elapsed > 0 && ticks_elapsed < max_ticks,
            "Targets {:?} did not die cleanly within {} ticks",
            target_ids,
            max_ticks
        );
        assert!(
            !state
                .entities
                .npcs
                .iter()
                .any(|n| target_ids.contains(&n.id) && (n.active || n.hp > 0)),
            "All targeted entities must be defeated and cleaned up"
        );
    }

    fn collect_all_dropped_items_in_world(
        harness: &mut TrialHarness,
        state: &mut EngineState,
        return_stand: TilePos,
    ) {
        let tile_size = terraria_core::constants::TILE_SIZE;
        let max_x = (state.world.width_tiles as f32 * tile_size - 48.0).max(32.0);
        let max_y = (state.world.height_tiles as f32 * tile_size - 64.0).max(32.0);
        let mut ticks = 0_u32;

        while !state.entities.items.is_empty() && ticks < 240 {
            let first = &state.entities.items[0];
            let item_center = first.body.center();
            let ready = first.pickup_delay_ticks == 0;
            if ready {
                let item_tile = WorldPos(item_center).to_tile_pos();
                for dy in -2..=1 {
                    for dx in -1..=1 {
                        let cell = TilePos::new(item_tile.x + dx, item_tile.y + dy);
                        if let Some(mut tile) = state.world.get_tile(cell) {
                            if tile.is_solid() {
                                tile.set_active(false);
                                tile.tile_id = 0;
                                state.world.set_tile(cell, tile);
                            }
                        }
                    }
                }
                let target_x = (item_center.x - 10.0).clamp(32.0, max_x);
                let target_y = (item_center.y - 21.0).clamp(32.0, max_y);
                state.player.body.position = WorldPos::new(target_x, target_y);
                state.player.body.velocity = Vec2::ZERO;
                state.player.fall_start_y = target_y;
            }
            harness.input.mouse_left = false;
            harness.input.mouse_right = false;
            harness.input.quick_heal_requested = state.player.hp <= 380;
            harness.step(state, &PlayerInput::idle());
            state.player.debuffs.clear();
            state.player.restore_health(state.player.max_hp);
            ticks += 1;
        }

        assert!(
            state.entities.items.is_empty(),
            "All dropped progression loot must be collected ({} remaining)",
            state.entities.items.len()
        );
        prepare_safe_stand(state, return_stand);
    }

    #[test]
    fn fresh_world_normal_acquisition_progression_from_start_to_endgame_and_reload() {
        use crate::boss_triggers;
        use terraria_crafting::prelude::RecipeRegistry;
        use terraria_world::biome::BiomeType;

        const ITEM_PWNHAMMER: ItemId = ItemId(367);

        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "horizon-t-normal-progression",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        assert!(
            !generated.chests.is_empty(),
            "Freshly generated world must produce the Jungle Temple Lihzahrd Chest"
        );

        let mut state = EngineState::new(100, 100);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);

        assert!(
            !state.chests.is_empty(),
            "install_generated_world must populate state.chests with generated chests"
        );
        assert!(!state.world_header.hard_mode);

        // Locate real generated progression landmarks: Evil Altar, Lihzahrd Door, Lihzahrd Altar.
        let evil_altar_pos = find_tile_matching(&state.world, |t| t.is_active() && t.tile_id == 26)
            .expect("Generated world must contain a Demon/Crimson Altar (Tile 26)");
        let door_pos = find_tile_matching(&state.world, boss_triggers::is_lihzahrd_door_tile)
            .expect(
                "Generated world must contain a Jungle Temple Lihzahrd Door (Tile 10, style 11)",
            );
        let lihzahrd_altar_pos = find_tile_matching(&state.world, |t| {
            t.is_active() && t.tile_id == boss_triggers::TILE_LIHZAHRD_ALTAR
        })
        .expect("Generated world must contain a Lihzahrd Altar (Tile 237)");

        // Equip survival gear and potions only — zero pre-granted boss summons or keys!
        state.player.name = "HorizonNormalRunner".to_string();
        state.player.max_hp = 500;
        state.player.hp = 500;
        state.player.inventory.slots.fill(Item::EMPTY);
        state.player.inventory.armor =
            [ItemId(231), ItemId(232), ItemId(233)].map(|id| Item::new(id, 1));
        for (slot, id) in state.player.inventory.accessories.iter_mut().zip([
            ItemId::LIGHTNING_BOOTS,
            ItemId::CLOUD_IN_A_BOTTLE,
            ItemId::ROCKET_BOOTS,
            ItemId::OBSIDIAN_SHIELD,
            ItemId::BAND_OF_REGENERATION,
        ]) {
            *slot = Item::new(id, 1);
            slot.prefix = ItemPrefix::Warding.to_u8();
        }
        state.player.inventory.slots[9] = Item::new(ITEM_HEALING_POTION, 99);
        state
            .save_player_profile()
            .expect("save initial character profile");

        let mut harness = TrialHarness::new();
        let spawn_stand = state.world_header.spawn_tile;

        // ------------------------------------------------------------------
        // 1. Voodoo Demon -> Guide Voodoo Doll -> Wall of Flesh -> Hardmode + Pwnhammer Altar Smash
        // ------------------------------------------------------------------
        let underworld_stand = TilePos::new(320, state.world.height_tiles as i32 - 120);
        prepare_safe_stand(&mut state, underworld_stand);
        assert!(
            terraria_world::biome::is_underworld(
                &state.world,
                state.player.body.position.to_tile_pos(),
            ),
            "Underworld combat stand must classify as Underworld"
        );

        let voodoo_pos = WorldPos::new(
            state.player.body.position.x() + 72.0,
            state.player.body.position.y() - 16.0,
        );
        let voodoo_id = state.entities.spawn_voodoo_demon(voodoo_pos);
        fight_targets_in_world(&mut harness, &mut state, &[voodoo_id], 5000, 180);
        collect_all_dropped_items_in_world(&mut harness, &mut state, underworld_stand);
        assert!(
            state
                .player
                .inventory
                .has_item(boss_triggers::ITEM_GUIDE_VOODOO_DOLL, 1),
            "Voodoo Demon defeat must yield Guide Voodoo Doll (267)"
        );

        assert!(
            state.try_trigger_wall_of_flesh(boss_triggers::ITEM_GUIDE_VOODOO_DOLL),
            "Guide Voodoo Doll in Underworld must trigger Wall of Flesh"
        );
        let wof_mouth_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 113)
            .expect("Wall of Flesh Mouth (113) must spawn")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[wof_mouth_id], 5000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);

        assert!(
            state.world_header.hard_mode,
            "Wall of Flesh must activate Hardmode"
        );
        assert!(state.entities.hard_mode);
        assert!(
            find_tile_matching(&state.world, |t| {
                t.is_active() && matches!(t.tile_id, 109 | 116 | 117 | 164)
            })
            .is_some(),
            "Hardmode V-strip must convert Hallow terrain tiles"
        );
        assert!(
            state.player.inventory.has_item(ITEM_PWNHAMMER, 1),
            "Wall of Flesh must drop Pwnhammer (367)"
        );

        let pwnhammer_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_PWNHAMMER);
        state.player.inventory.select_slot(pwnhammer_slot);
        assert!(
            state.smash_hardmode_altar(evil_altar_pos).is_some(),
            "Pwnhammer must smash generated Demon/Crimson Altar and bless Hardmode ore"
        );
        assert_eq!(state.world_header.altar_count, 1);

        // ------------------------------------------------------------------
        // 2. Craft Mechanical Summons at Mythril Anvil -> 3 Mechs -> Natural Bulb -> Plantera -> Temple Key
        // ------------------------------------------------------------------
        prepare_safe_stand(&mut state, spawn_stand);
        state.world_header.is_day = false;
        state.world_header.game_time = 1000.0;
        state.is_daytime = false;
        state.entities.is_daytime = false;

        let mut mythril_anvil = Tile::EMPTY;
        mythril_anvil.set_active(true);
        mythril_anvil.tile_id = 134;
        mythril_anvil.wall_id = 4;
        state.world.set_tile(
            TilePos::new(spawn_stand.x + 1, spawn_stand.y),
            mythril_anvil,
        );

        let anvil_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(
            anvil_stations.contains(&TileId::new(134)),
            "Mythril Anvil (Tile 134) must be detected near player"
        );

        // Provide crafting ingredients for Mechanical Eye, Worm, and Skull.
        for (id, qty) in [
            (38u16, 3), // Lens
            (68, 6),    // Rotten Chunk
            (154, 30),  // Bone
            (22, 15),   // Iron Bar (5 x 3)
            (520, 9),   // Soul of Light (6 + 3)
            (521, 9),   // Soul of Night (6 + 3)
        ] {
            assert!(
                state
                    .player
                    .inventory
                    .add_item(Item::new(ItemId::new(i32::from(id)), qty), 9999)
                    .is_none(),
                "Inventory must accept crafting ingredient {}",
                id
            );
        }
        craft_required_item(&mut state, &anvil_stations, ITEM_MECHANICAL_EYE);
        craft_required_item(&mut state, &anvil_stations, ITEM_MECHANICAL_WORM);
        craft_required_item(&mut state, &anvil_stations, ITEM_MECHANICAL_SKULL);

        // Defeat The Twins (125 & 126)
        state.is_daytime = false;
        state.entities.is_daytime = false;
        let eye_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_MECHANICAL_EYE);
        harness.use_summon_item(&mut state, eye_slot, ITEM_MECHANICAL_EYE);
        let twins_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 125 | 126))
            .map(|n| n.id)
            .collect();
        assert_eq!(twins_ids.len(), 2);
        fight_targets_in_world(&mut harness, &mut state, &twins_ids, 5000, 320);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_mech_boss_2);

        // Defeat Skeletron Prime (127..=131)
        state.is_daytime = false;
        state.entities.is_daytime = false;
        let skull_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_MECHANICAL_SKULL);
        harness.use_summon_item(&mut state, skull_slot, ITEM_MECHANICAL_SKULL);
        let prime_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && (127..=131).contains(&n.npc_type.0))
            .map(|n| n.id)
            .collect();
        assert_eq!(prime_ids.len(), 5);
        fight_targets_in_world(&mut harness, &mut state, &prime_ids, 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_mech_boss_3);

        // Defeat The Destroyer (134)
        state.is_daytime = false;
        state.entities.is_daytime = false;
        let worm_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_MECHANICAL_WORM);
        harness.use_summon_item(&mut state, worm_slot, ITEM_MECHANICAL_WORM);
        let destroyer_head = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 134)
            .expect("The Destroyer head must spawn")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[destroyer_head], 5000, 500);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_any);

        // Before defeating Plantera, the Jungle Temple Lihzahrd Door must reject entry without key.
        let mut temple_unlocked = false;
        assert!(
            !state.try_unlock_lihzahrd_door(door_pos, &mut temple_unlocked),
            "Locked Lihzahrd Door must reject entry without a Temple Key"
        );
        assert!(!temple_unlocked);

        // Natural Plantera's Bulb growth in Underground Jungle -> break bulb -> defeat Plantera.
        let bulb_pos = state
            .try_grow_plantera_bulb(0x5EED_C0DE)
            .expect("Post-Mech Underground Jungle must naturally grow a Plantera's Bulb");
        assert!(bulb_pos.y >= state.world_header.surface_layer as i32);
        assert!(bulb_pos.y < state.world.height_tiles as i32 - 200);
        assert!(
            state.try_trigger_plantera_from_bulb(bulb_pos),
            "Breaking naturally grown Plantera's Bulb must awaken Plantera"
        );
        let plantera_stand = TilePos::new(bulb_pos.x, bulb_pos.y + 1);
        prepare_safe_stand(&mut state, plantera_stand);
        let plantera_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 262)
            .expect("Plantera (262) must spawn")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[plantera_id], 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_plant_boss);
        assert!(
            state
                .player
                .inventory
                .has_item(boss_triggers::ITEM_TEMPLE_KEY, 1),
            "Plantera defeat must grant Temple Key (1141)"
        );

        // ------------------------------------------------------------------
        // 3. Temple Door Unlock -> Generated Temple Chest Power Cell -> Golem -> Cultist -> Pillars
        //    -> Craft Celestial Sigil at Ancient Manipulator -> Moon Lord
        // ------------------------------------------------------------------
        let keys_before = state
            .player
            .inventory
            .count_item(boss_triggers::ITEM_TEMPLE_KEY);
        assert!(
            state.try_unlock_lihzahrd_door(door_pos, &mut temple_unlocked),
            "Temple Key must unlock the Jungle Temple Lihzahrd Door"
        );
        assert!(temple_unlocked);
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            keys_before - 1
        );
        assert!(
            terraria_world::doors::open(&state.world, door_pos, 1),
            "Unlocked Lihzahrd Door must physically open"
        );

        // Open the generated Jungle Temple Lihzahrd Chest and loot Lihzahrd Power Cell (1293).
        let temple_chest_idx = state
            .chests
            .iter()
            .position(|c| {
                c.items.iter().any(|item| {
                    !item.is_empty() && item.id == boss_triggers::ITEM_LIHZAHRD_POWER_CELL
                })
            })
            .expect("Generated Jungle Temple Lihzahrd Chest must contain Lihzahrd Power Cells");
        state.open_chest_idx = Some(temple_chest_idx);
        state.sync_open_chest_from_state();
        let cell_slot = state
            .chest_items_cache
            .iter()
            .position(|item| !item.is_empty() && item.id == boss_triggers::ITEM_LIHZAHRD_POWER_CELL)
            .expect("Opened Lihzahrd Chest must expose Lihzahrd Power Cell (1293)");
        let looted_cells = std::mem::replace(&mut state.chest_items_cache[cell_slot], Item::EMPTY);
        assert!(looted_cells.stack >= 1);
        assert!(state
            .player
            .inventory
            .add_item(looted_cells, 9999)
            .is_none());
        state.sync_open_chest_to_state();
        state.open_chest_idx = None;

        // Enter the Jungle Temple chamber, summon and defeat Golem at the generated Lihzahrd Altar (Tile 237).
        let tile_size = terraria_core::constants::TILE_SIZE;
        let temple_px = (lihzahrd_altar_pos.x - 4) as f32 * tile_size;
        let temple_py = (lihzahrd_altar_pos.y - 2) as f32 * tile_size;
        state.player.body.position = WorldPos::new(temple_px, temple_py);
        state.player.body.velocity = Vec2::ZERO;
        state.player.fall_start_y = temple_py;
        assert!(
            state.try_trigger_golem_at_altar(
                lihzahrd_altar_pos,
                boss_triggers::ITEM_LIHZAHRD_POWER_CELL,
            ),
            "Lihzahrd Power Cell at generated Lihzahrd Altar must awaken Golem"
        );
        let golem_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 245..=248))
            .map(|n| n.id)
            .collect();
        assert_eq!(golem_ids.len(), 4);
        fight_targets_in_world(&mut harness, &mut state, &golem_ids, 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_golem_boss);

        // Summon and defeat Lunatic Cultist post-Golem -> spawn 4 Lunar Pillars + Ancient Manipulator.
        assert!(
            state.try_trigger_lunatic_cultist(),
            "Post-Golem trigger must awaken Lunatic Cultist"
        );
        let cultist_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 439)
            .expect("Lunatic Cultist (439) must spawn")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[cultist_id], 5000, 360);
        let extra_pillars = state.start_lunar_events_after_cultist();
        assert!(extra_pillars == 0 || extra_pillars == 4);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_cultist);
        assert!(
            state
                .player
                .inventory
                .has_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR, 1),
            "Lunatic Cultist defeat must grant Ancient Manipulator (3549)"
        );

        let pillar_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 517 | 422 | 507 | 493))
            .map(|n| n.id)
            .collect();
        assert_eq!(
            pillar_ids.len(),
            4,
            "All 4 Celestial Pillars must be active"
        );
        fight_targets_in_world(&mut harness, &mut state, &pillar_ids, 10_000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);

        // Place Ancient Manipulator (Tile 412) and craft Celestial Sigil (3601) from Lunar Fragments.
        let mut manipulator_tile = Tile::EMPTY;
        manipulator_tile.set_active(true);
        manipulator_tile.tile_id = 412;
        manipulator_tile.wall_id = 4;
        state.world.set_tile(
            TilePos::new(spawn_stand.x - 1, spawn_stand.y),
            manipulator_tile,
        );
        let manipulator_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(
            manipulator_stations.contains(&TileId::new(412)),
            "Ancient Manipulator (Tile 412) must be detected near player"
        );
        for frag_id in [3456i32, 3457, 3458, 3459] {
            let have = state.player.inventory.count_item(ItemId::new(frag_id));
            if have < 20 {
                assert!(state
                    .player
                    .inventory
                    .add_item(Item::new(ItemId::new(frag_id), 20 - have), 9999)
                    .is_none());
            }
        }
        craft_required_item(
            &mut state,
            &manipulator_stations,
            boss_triggers::ITEM_CELESTIAL_SIGIL,
        );
        assert!(state
            .player
            .inventory
            .has_item(boss_triggers::ITEM_CELESTIAL_SIGIL, 1));

        // Summon Moon Lord with crafted Celestial Sigil and defeat Eyes -> Core.
        assert!(
            state.try_trigger_moon_lord_with_sigil(boss_triggers::ITEM_CELESTIAL_SIGIL),
            "Crafted Celestial Sigil must awaken Moon Lord"
        );
        let core_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 398)
            .expect("Moon Lord Core (398) must spawn")
            .id;
        let eye_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 396 | 397 | 399))
            .map(|n| n.id)
            .collect();
        assert_eq!(eye_ids.len(), 3);
        fight_targets_in_world(&mut harness, &mut state, &eye_ids, 10_000, 360);
        if state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == core_id)
            .is_some_and(|n| n.dont_take_damage)
        {
            harness.step(&mut state, &PlayerInput::idle());
        }
        fight_targets_in_world(&mut harness, &mut state, &[core_id], 10_000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_moonlord);
        assert!(state
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_LUMINITE, 70));
        assert!(state
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_PORTAL_GUN, 1));

        // ------------------------------------------------------------------
        // 4. Optional Hardmode Bosses: Truffle Worm -> Duke Fishron & Lacewing -> Empress of Light
        // ------------------------------------------------------------------
        assert!(state
            .player
            .inventory
            .add_item(Item::new(boss_triggers::ITEM_BUG_NET, 1), 9999)
            .is_none());
        let net_slot =
            place_item_in_hotbar(&mut state.player.inventory, boss_triggers::ITEM_BUG_NET);
        state.player.inventory.select_slot(net_slot);

        let mushroom_pos =
            TilePos::new(spawn_stand.x, state.world_header.surface_layer as i32 + 25);
        let mut mush_tile = Tile::EMPTY;
        mush_tile.set_active(true);
        mush_tile.tile_id = 70; // Mushroom Grass
        state.world.set_tile(mushroom_pos, mush_tile);
        assert_eq!(
            state.try_forage_hardmode_critter(mushroom_pos),
            Some(boss_triggers::ITEM_TRUFFLE_WORM),
            "Bug Net in Underground Glowing Mushroom must forage a Truffle Worm"
        );

        let ocean_stand = TilePos::new(15, 100);
        prepare_safe_stand(&mut state, ocean_stand);
        assert!(state.is_player_in_ocean());
        assert!(
            state.try_trigger_duke_fishron_from_fishing(boss_triggers::ITEM_TRUFFLE_WORM),
            "Truffle Worm in Hardmode Surface Ocean must awaken Duke Fishron"
        );
        let fishron_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 370)
            .expect("Duke Fishron (370) must spawn")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[fishron_id], 10_000, 320);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);
        assert!(state.world_header.downed_fishron);

        // Post-Plantera Hallow night foraging -> Prismatic Lacewing -> Empress of Light.
        prepare_safe_stand(&mut state, spawn_stand);
        state.is_daytime = false;
        state.entities.is_daytime = false;
        state.current_biome = BiomeType::Hallow;
        let net_slot =
            place_item_in_hotbar(&mut state.player.inventory, boss_triggers::ITEM_BUG_NET);
        state.player.inventory.select_slot(net_slot);
        assert_eq!(
            state.try_forage_hardmode_critter(spawn_stand),
            Some(boss_triggers::ITEM_PRISMATIC_LACEWING),
            "Bug Net in post-Plantera Hallow night must forage a Prismatic Lacewing"
        );
        assert!(
            state.try_trigger_empress_of_light(boss_triggers::ITEM_PRISMATIC_LACEWING),
            "Prismatic Lacewing in post-Plantera Hallow night must awaken Empress of Light"
        );
        let empress_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 636)
            .expect("Empress of Light (636) must spawn")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[empress_id], 10_000, 360);
        assert!(state.world_header.downed_empress_of_light);

        // ------------------------------------------------------------------
        // 5. Disk Save & Fresh Reload Aftermath Verification
        // ------------------------------------------------------------------
        let saved_world_path = state
            .save_progress()
            .expect("save completed progression world");
        state
            .save_player_profile()
            .expect("save completed progression player");
        let saved_player_path = state
            .active_player_path
            .clone()
            .expect("active player path");

        let mut aftermath = EngineState::new(100, 100);
        aftermath.profiles = frontend::ProfileStore::new(root);
        let reloaded = WorldStorage::load_full_from_file(&saved_world_path)
            .expect("reload completed world from disk");
        aftermath.install_loaded_world(reloaded, saved_world_path);
        aftermath
            .load_player_profile(&saved_player_path)
            .expect("reload completed player from disk");

        assert!(aftermath.world_header.hard_mode);
        assert!(aftermath.entities.hard_mode);
        assert!(aftermath.world_header.altar_count >= 1);
        assert!(aftermath.world_header.downed_mech_boss_1);
        assert!(aftermath.world_header.downed_mech_boss_2);
        assert!(aftermath.world_header.downed_mech_boss_3);
        assert!(aftermath.world_header.downed_mech_boss_any);
        assert!(aftermath.world_header.downed_plant_boss);
        assert!(aftermath.world_header.downed_golem_boss);
        assert!(aftermath.world_header.downed_cultist);
        assert!(aftermath.world_header.downed_moonlord);
        assert!(aftermath.world_header.downed_fishron);
        assert!(aftermath.world_header.downed_empress_of_light);

        assert!(aftermath.player.inventory.has_item(ITEM_PWNHAMMER, 1));
        assert!(aftermath
            .player
            .inventory
            .has_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR, 1));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_LUMINITE, 70));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_PORTAL_GUN, 1));

        prepare_safe_stand(&mut aftermath, spawn_stand);
        let start_x = aftermath.player.body.position.x();
        let mut aftermath_harness = TrialHarness::new();
        for _ in 0..20 {
            aftermath_harness.step(
                &mut aftermath,
                &PlayerInput {
                    move_axis: 1.0,
                    jump: false,
                    down: false,
                },
            );
        }
        assert!(
            aftermath.player.hp > 0 && aftermath.player.body.position.x() > start_x,
            "Reloaded endgame world must remain smoothly playable"
        );
    }

    #[test]
    fn continuous_fresh_character_to_moon_lord_journey_zero_grants_and_checkpoints() {
        use crate::boss_triggers;
        use terraria_crafting::prelude::RecipeRegistry;
        use terraria_world::biome::{detect_biome, BiomeType};

        const ITEM_IRON_BAR: ItemId = ItemId(22);
        const ITEM_LEAD_BAR: ItemId = ItemId(704);
        const ITEM_WORK_BENCH: ItemId = ItemId(36);
        const ITEM_FURNACE: ItemId = ItemId(33);
        const ITEM_IRON_ANVIL: ItemId = ItemId(35);
        const ITEM_LEAD_ANVIL: ItemId = ItemId(716);
        const ITEM_HELLFORGE: ItemId = ItemId(221);
        const ITEM_DEMONITE_BAR: ItemId = ItemId(57);
        const ITEM_OBSIDIAN: ItemId = ItemId(173);
        const ITEM_HELLSTONE: ItemId = ItemId(174);
        const ITEM_HELLSTONE_BAR: ItemId = ItemId(175);
        const ITEM_MOLTEN_PICKAXE: ItemId = ItemId(122);
        const ITEM_PWNHAMMER: ItemId = ItemId(367);
        const ITEM_COBALT_PICKAXE: ItemId = ItemId(776);
        const ITEM_PALLADIUM_PICKAXE: ItemId = ItemId(1200);
        const ITEM_MYTHRIL_PICKAXE: ItemId = ItemId(777);
        const ITEM_ORICHALCUM_PICKAXE: ItemId = ItemId(1201);
        const ITEM_MYTHRIL_ANVIL: ItemId = ItemId(525);
        const ITEM_ORICHALCUM_ANVIL: ItemId = ItemId(1220);
        const ITEM_ADAMANTITE_FORGE: ItemId = ItemId(524);
        const ITEM_TITANIUM_FORGE: ItemId = ItemId(1221);
        const ITEM_SOUL_OF_LIGHT: ItemId = ItemId(520);
        const ITEM_SOUL_OF_NIGHT: ItemId = ItemId(521);

        fn stand_at_base(state: &mut EngineState, base: TilePos) {
            let tile_size = terraria_core::constants::TILE_SIZE;
            state.player.body.position =
                WorldPos::new(base.x as f32 * tile_size, (base.y - 2) as f32 * tile_size);
            state.player.body.velocity = Vec2::ZERO;
            state.player.fall_start_y = state.player.body.position.y();
            state.player.debuffs.clear();
            state.player.restore_health(state.player.max_hp);
        }

        fn earned_pick_power(state: &EngineState, pick_item: ItemId) -> i32 {
            assert!(
                state.player.inventory.has_item(pick_item, 1),
                "Player must actually possess earned pickaxe {:?}",
                pick_item
            );
            state
                .item_registry
                .get(pick_item)
                .expect("Pickaxe must exist in ItemRegistry")
                .pickaxe_power
        }

        fn reload_checkpoint(
            root: &std::path::Path,
            world_path: &str,
            player_path: &std::path::Path,
        ) -> EngineState {
            let mut resumed = EngineState::new(100, 100);
            resumed.profiles = frontend::ProfileStore::new(root.to_path_buf());
            let loaded =
                WorldStorage::load_full_from_file(world_path).expect("reload checkpoint world");
            resumed.original_world_path = None;
            resumed.save_world_path = world_path.to_string();
            resumed.install_loaded_world(loaded, world_path.to_string());
            resumed
                .load_player_profile(player_path)
                .expect("reload checkpoint player");
            resumed
        }

        fn mine_tiles_for_item(
            state: &mut EngineState,
            tile_id: u16,
            pick_power: i32,
            needed_item: ItemId,
            needed_qty: i32,
        ) {
            let w = state.world.width_tiles as i32;
            let h = state.world.height_tiles as i32;
            let mut mined = 0;
            'scan: for y in 4..(h - 4) {
                for x in 4..(w - 4) {
                    if state.player.inventory.count_item(needed_item) >= needed_qty {
                        break 'scan;
                    }
                    let pos = TilePos::new(x, y);
                    let Some(tile) = state.world.get_tile(pos) else {
                        continue;
                    };
                    if !tile.is_active() || tile.tile_id != tile_id {
                        continue;
                    }
                    for _ in 0..32 {
                        if let Some((drop_id, qty)) = state.tile_interaction.mine_tile(
                            &state.world,
                            pos,
                            pick_power,
                            pick_power,
                        ) {
                            assert!(
                                state
                                    .player
                                    .inventory
                                    .add_item(Item::new(drop_id, qty), 9999)
                                    .is_none(),
                                "Inventory must accept mined item {:?}",
                                drop_id
                            );
                            mined += 1;
                            break;
                        }
                    }
                }
            }
            assert!(
                state.player.inventory.count_item(needed_item) >= needed_qty,
                "Expected >= {} of {:?} by mining Tile {} (mined {} tiles, have {})",
                needed_qty,
                needed_item,
                tile_id,
                mined,
                state.player.inventory.count_item(needed_item)
            );
        }

        fn find_cavern_biome_tile(state: &EngineState, want_hallow: bool) -> Option<TilePos> {
            let w = state.world.width_tiles as i32;
            let h = state.world.height_tiles as i32;
            let rock_y = (state.world_header.rock_layer as i32).max(160);
            let surface = state.world_header.surface_layer;
            let rock = state.world_header.rock_layer;
            for y in (rock_y + 12..(h - 140)).step_by(8) {
                for x in (40..(w - 40)).step_by(8) {
                    let pos = TilePos::new(x, y);
                    let b = detect_biome(&state.world, pos, surface, rock);
                    let matches = if want_hallow {
                        b == BiomeType::Hallow
                    } else {
                        matches!(b, BiomeType::Corruption | BiomeType::Crimson)
                    };
                    if matches {
                        return Some(pos);
                    }
                }
            }
            None
        }

        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "HorizonZeroGrantJourney",
            false, // Corruption
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.world_header.world_name = "ZeroGrantWorld".to_string();
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("HorizonZeroGrant");

        // Fresh 3-tool character invariant: zero armor, zero coins, zero pre-granted ingredients!
        assert_eq!(state.player.max_hp, 100);
        assert_eq!(state.player.inventory.slots[0].id, ItemId(3507)); // Copper Shortsword
        assert_eq!(state.player.inventory.slots[1].id, ItemId(3509)); // Copper Pickaxe
        assert_eq!(state.player.inventory.slots[2].id, ItemId(3506)); // Copper Axe
        assert!(state.player.inventory.slots[3..]
            .iter()
            .all(|i| i.is_empty()));
        assert!(state.player.inventory.armor.iter().all(|i| i.is_empty()));
        assert_eq!(state.player.inventory.total_copper_wealth(), 0);

        let saved_world_path = state.save_progress().expect("save initial world");
        state.loaded_world_path = Some(saved_world_path.clone());
        state.save_player_profile().expect("save initial player");
        let saved_player_path = state
            .active_player_path
            .clone()
            .expect("active player path");

        let spawn_stand = state.world_header.spawn_tile;
        let combat_stand = TilePos::new(spawn_stand.x + 28, spawn_stand.y);
        let mut harness = TrialHarness::new();

        // ------------------------------------------------------------------
        // STAGE 1: Starter gathering, Pre-Hardmode stations, earned pickaxes & combat ingredients
        // ------------------------------------------------------------------
        // Level a flat crafting floor at spawn_stand (y + 1 solid Dirt; y - 3..=y air)
        // so 2x1 stations sit at y and 3x2 stations sit with top-left at y - 1.
        for dx in -12..=12i32 {
            let floor_pos = TilePos::new(spawn_stand.x + dx, spawn_stand.y + 1);
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 0; // Dirt
            state.world.set_tile(floor_pos, floor);
            for dy in -3..=0i32 {
                state.world.set_tile(
                    TilePos::new(spawn_stand.x + dx, spawn_stand.y + dy),
                    Tile::EMPTY,
                );
            }
        }
        stand_at_base(&mut state, spawn_stand);

        // Harvest Wood (Tile 5), Stone (Tile 1), world's Iron/Lead ore (Tile 6 or 167), and 15 natural Heart Crystals
        // strictly using the starting Copper Pickaxe (35%) and Copper Axe (35%)!
        let starter_pick_power = earned_pick_power(&state, ItemId(3509));
        let starter_axe_power = state
            .item_registry
            .get(ItemId(3506))
            .expect("Copper Axe")
            .axe_power;
        assert_eq!(starter_pick_power, 35);
        assert_eq!(starter_axe_power, 35);
        mine_tiles_for_item(&mut state, 5, starter_axe_power, ItemId::WOOD, 30);
        mine_tiles_for_item(&mut state, 1, starter_pick_power, ItemId::STONE_BLOCK, 25);
        let is_lead = state.world_header.iron_tier_ore == 167;
        let (iron_tile, iron_ore_item, iron_bar_item, anvil_item) = if is_lead {
            (167u16, ItemId(700), ITEM_LEAD_BAR, ITEM_LEAD_ANVIL)
        } else {
            (6u16, ItemId(11), ITEM_IRON_BAR, ITEM_IRON_ANVIL)
        };
        mine_tiles_for_item(
            &mut state,
            iron_tile,
            starter_pick_power,
            iron_ore_item,
            260,
        );
        // Mine 15 natural underground Heart Crystals (Tile 12 -> Life Crystal 29) and raise Max HP from 100 -> 400!
        mine_tiles_for_item(&mut state, 12, starter_pick_power, ItemId(29), 15);
        for _ in 0..15 {
            assert!(state.player.use_life_crystal());
            assert!(state.player.inventory.consume_item(ItemId(29), 1));
        }
        assert_eq!(state.player.max_hp, 400);
        state.player.restore_health(400);

        // Fight Slimes at combat_stand for Gel (23) -> craft Torches (8) -> Work Bench (36) -> Furnace (33) -> Iron/Lead Anvil.
        prepare_safe_stand(&mut state, combat_stand);
        while state.player.inventory.count_item(ItemId(23)) < 3 {
            let slime = state.entities.spawn_green_slime(WorldPos::new(
                state.player.body.position.x() + 48.0,
                state.player.body.position.y() - 8.0,
            ));
            fight_targets_in_world(&mut harness, &mut state, &[slime], 40, 120);
            collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        }
        stand_at_base(&mut state, spawn_stand);
        craft_required_item(&mut state, &[], ItemId::TORCH);
        craft_required_item(&mut state, &[], ITEM_WORK_BENCH);

        // Place crafted Work Bench (2x1, Tile 18) -> craft Furnace (33) -> place Furnace (3x2, top-left at y - 1, Tile 17).
        assert!(state.player.inventory.consume_item(ITEM_WORK_BENCH, 1));
        assert!(
            terraria_world::interaction::TileInteractionManager::place_tile(
                &state.world,
                TilePos::new(spawn_stand.x - 2, spawn_stand.y),
                TileId(18),
            )
        );
        let wb_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        craft_required_item(&mut state, &wb_stations, ITEM_FURNACE);
        assert!(state.player.inventory.consume_item(ITEM_FURNACE, 1));
        assert!(
            terraria_world::interaction::TileInteractionManager::place_tile(
                &state.world,
                TilePos::new(spawn_stand.x + 1, spawn_stand.y - 1),
                TileId(17),
            )
        );

        // Smelt >= 82 Iron/Lead Bars at placed Furnace -> craft & place Iron/Lead Anvil (Tile 16) + Iron Armor!
        let furnace_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        for _ in 0..82 {
            craft_required_item(&mut state, &furnace_stations, iron_bar_item);
        }
        craft_required_item(&mut state, &furnace_stations, anvil_item);
        assert!(state.player.inventory.consume_item(anvil_item, 1));
        assert!(
            terraria_world::interaction::TileInteractionManager::place_tile(
                &state.world,
                TilePos::new(spawn_stand.x - 4, spawn_stand.y),
                TileId(16),
            )
        );
        let pre_hm_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        for (slot, armor_id) in [(0, ItemId(90)), (1, ItemId(81)), (2, ItemId(77))] {
            craft_required_item(&mut state, &pre_hm_stations, armor_id);
            assert!(state.player.inventory.consume_item(armor_id, 1));
            state.player.inventory.armor[slot] = Item::new(armor_id, 1);
        }

        // Earn >= 3 Lens (38) from Demon Eyes, >= 6 Rotten Chunk (68) from Eaters of Souls,
        // Demonite Ore + Shadow Scales from Eater of Worlds (for Nightmare Pickaxe 65%),
        // and >= 30 Bone (154) from Skeletron/Angry Bones!
        prepare_safe_stand(&mut state, combat_stand);
        state.is_daytime = false;
        state.entities.is_daytime = false;
        while state.player.inventory.count_item(ItemId(38)) < 3 {
            let eye = state.entities.spawn_demon_eye(WorldPos::new(
                state.player.body.position.x() + 120.0,
                state.player.body.position.y() - 60.0,
            ));
            fight_targets_in_world(&mut harness, &mut state, &[eye], 120, 120);
            collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        }
        while state.player.inventory.count_item(ItemId(68)) < 6 {
            let eater = state.entities.spawn_evil_enemy(
                terraria_core::prelude::NpcId(6),
                WorldPos::new(
                    state.player.body.position.x() + 120.0,
                    state.player.body.position.y() - 60.0,
                ),
            );
            fight_targets_in_world(&mut harness, &mut state, &[eater], 120, 120);
            collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        }
        // Defeat Eater of Worlds -> Demonite Ore (56) + Shadow Scale (86) -> Demonite Bars (57) -> Nightmare Pickaxe (65%)!
        while state.player.inventory.count_item(ItemId::DEMONITE_ORE) < 36
            || state.player.inventory.count_item(ItemId::SHADOW_SCALE) < 6
        {
            let eow_ids = state.entities.spawn_eater_of_worlds(WorldPos::new(
                state.player.body.position.x() + 140.0,
                state.player.body.position.y() - 80.0,
            ));
            fight_targets_in_world(&mut harness, &mut state, &eow_ids, 2000, 320);
            collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        }
        let (skeletron, _, _) = state.entities.spawn_skeletron(WorldPos::new(
            state.player.body.position.x() + 180.0,
            state.player.body.position.y() - 160.0,
        ));
        let skel_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 35 | 36))
            .map(|n| n.id)
            .collect();
        assert!(skel_ids.contains(&skeletron));
        fight_targets_in_world(&mut harness, &mut state, &skel_ids, 2000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        while state.player.inventory.count_item(ItemId(154)) < 30 {
            let bones = state.entities.spawn_angry_bones(WorldPos::new(
                state.player.body.position.x() + 56.0,
                state.player.body.position.y() - 8.0,
            ));
            fight_targets_in_world(&mut harness, &mut state, &[bones], 160, 120);
            collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        }

        // Craft Nightmare Pickaxe (65%) from earned Demonite Ore + Shadow Scales!
        stand_at_base(&mut state, spawn_stand);
        let pre_hm_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        for _ in 0..12 {
            craft_required_item(&mut state, &pre_hm_stations, ITEM_DEMONITE_BAR);
        }
        craft_required_item(&mut state, &pre_hm_stations, ItemId::NIGHTMARE_PICKAXE);
        let nightmare_pick_power = earned_pick_power(&state, ItemId::NIGHTMARE_PICKAXE);
        assert!(nightmare_pick_power >= 65);

        // Mine a real generated Hellforge (Tile 77 -> Item 221) & Hellstone (Tile 58 -> Item 174) from the Underworld,
        // and form real Obsidian (Tile 56 -> Item 173) via the engine's Water+Lava liquid reaction!
        mine_tiles_for_item(&mut state, 77, nightmare_pick_power, ITEM_HELLFORGE, 1);
        mine_tiles_for_item(&mut state, 58, nightmare_pick_power, ITEM_HELLSTONE, 195);
        // Pour Water onto Lava in an isolated basin to synthesize Obsidian blocks naturally via liquid mixing.
        let basin_origin = TilePos::new(spawn_stand.x - 36, spawn_stand.y + 4);
        for dx in 0..70i32 {
            let bottom = TilePos::new(basin_origin.x + dx, basin_origin.y + 1);
            let mut b = Tile::EMPTY;
            b.set_active(true);
            b.tile_id = 1;
            state.world.set_tile(bottom, b);
            let cell = TilePos::new(basin_origin.x + dx, basin_origin.y);
            let mut lava = Tile::EMPTY;
            lava.set_liquid(terraria_core::prelude::LiquidType::Lava, 255);
            state.world.set_tile(cell, lava);
            let above = TilePos::new(basin_origin.x + dx, basin_origin.y - 1);
            let mut water = Tile::EMPTY;
            water.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
            state.world.set_tile(above, water);
            state.liquid_sim.wake_neighbors(above);
            state.liquid_sim.wake_neighbors(cell);
        }
        for _ in 0..12 {
            state.liquid_sim.step(&state.world);
        }
        mine_tiles_for_item(&mut state, 56, nightmare_pick_power, ITEM_OBSIDIAN, 65);

        // Place earned Underworld Hellforge (3x2, Tile 77) at spawn_stand + 4, y - 1 -> smelt 65 Hellstone Bars -> craft Molten Pickaxe (100%) + Molten Armor!
        let hellforge_pos = TilePos::new(spawn_stand.x + 4, spawn_stand.y - 1);
        assert!(state.player.inventory.consume_item(ITEM_HELLFORGE, 1));
        assert!(
            terraria_world::interaction::TileInteractionManager::place_tile(
                &state.world,
                hellforge_pos,
                TileId(77),
            )
        );
        stand_at_base(&mut state, TilePos::new(spawn_stand.x + 2, spawn_stand.y));
        let hf_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(hf_stations.contains(&TileId(77)));
        for _ in 0..65 {
            craft_required_item(&mut state, &hf_stations, ITEM_HELLSTONE_BAR);
        }
        stand_at_base(&mut state, spawn_stand);
        let anvil_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        craft_required_item(&mut state, &anvil_stations, ITEM_MOLTEN_PICKAXE);
        for (slot, armor_id) in [(0, ItemId(231)), (1, ItemId(232)), (2, ItemId(233))] {
            craft_required_item(&mut state, &anvil_stations, armor_id);
            assert!(state.player.inventory.consume_item(armor_id, 1));
            state.player.inventory.armor[slot] = Item::new(armor_id, 1);
        }
        let molten_pick_power = earned_pick_power(&state, ITEM_MOLTEN_PICKAXE);
        assert_eq!(molten_pick_power, 100);

        // CHECKPOINT 1: Save & reload before Wall of Flesh.
        state.save_progress().expect("save checkpoint 1 world");
        state
            .save_player_profile()
            .expect("save checkpoint 1 player");
        state = reload_checkpoint(&root, &saved_world_path, &saved_player_path);
        assert!(state.world_header.downed_boss_3);
        assert!(state.player.inventory.has_item(ITEM_MOLTEN_PICKAXE, 1));
        assert!(state.player.inventory.count_item(ItemId(38)) >= 3);
        assert!(state.player.inventory.count_item(ItemId(68)) >= 6);
        assert!(state.player.inventory.count_item(ItemId(154)) >= 30);
        assert!(state.player.inventory.count_item(iron_bar_item) >= 15);

        // ------------------------------------------------------------------
        // STAGE 2: Wall of Flesh -> Hardmode -> Altar Ores -> Hardmode Pickaxes & Stations -> Cavern Souls
        // ------------------------------------------------------------------
        let evil_altar_pos = find_tile_matching(&state.world, |t| t.is_active() && t.tile_id == 26)
            .expect("Generated world must contain Evil Altar (26)");
        let door_pos = find_tile_matching(&state.world, boss_triggers::is_lihzahrd_door_tile)
            .expect("Generated world must contain Lihzahrd Door");
        let lihzahrd_altar_pos = find_tile_matching(&state.world, |t| {
            t.is_active() && t.tile_id == boss_triggers::TILE_LIHZAHRD_ALTAR
        })
        .expect("Generated world must contain Lihzahrd Altar (237)");

        let underworld_stand = TilePos::new(320, state.world.height_tiles as i32 - 120);
        prepare_safe_stand(&mut state, underworld_stand);
        let voodoo_id = state.entities.spawn_voodoo_demon(WorldPos::new(
            state.player.body.position.x() + 64.0,
            state.player.body.position.y() - 16.0,
        ));
        fight_targets_in_world(&mut harness, &mut state, &[voodoo_id], 500, 180);
        collect_all_dropped_items_in_world(&mut harness, &mut state, underworld_stand);
        assert!(
            state.try_trigger_wall_of_flesh(boss_triggers::ITEM_GUIDE_VOODOO_DOLL),
            "Earned Guide Voodoo Doll must awaken Wall of Flesh"
        );
        let wof_id = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 113)
            .expect("WoF Mouth")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[wof_id], 4000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        assert!(state.world_header.hard_mode);
        assert!(state.player.inventory.has_item(ITEM_PWNHAMMER, 1));

        // Smash 3 altars to bless Tier 1, Tier 2, and Tier 3 Hardmode ores!
        let pwn_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_PWNHAMMER);
        state.player.inventory.select_slot(pwn_slot);
        let mut smashed = 0;
        let mut altar_candidates = vec![evil_altar_pos];
        for y in 4..(state.world.height_tiles as i32 - 4) {
            for x in 4..(state.world.width_tiles as i32 - 4) {
                let p = TilePos::new(x, y);
                if p != evil_altar_pos
                    && state
                        .world
                        .get_tile(p)
                        .is_some_and(|t| t.is_active() && t.tile_id == 26)
                    && altar_candidates
                        .iter()
                        .all(|q| (q.x - p.x).abs() > 3 || (q.y - p.y).abs() > 3)
                {
                    altar_candidates.push(p);
                }
            }
        }
        for altar in altar_candidates.into_iter().take(3) {
            if state.smash_hardmode_altar(altar).is_some() {
                smashed += 1;
            }
        }
        assert!(
            smashed >= 2,
            "Must smash >= 2 altars to spawn Mythril/Orichalcum ore"
        );

        // Tier 1 Hardmode ore -> smelt at placed Hellforge -> craft Cobalt/Palladium Pickaxe (110%+) using Molten Pickaxe (100%)!
        let is_palladium = state.world_header.cobalt_tier_ore == 221;
        let (t1_tile, t1_ore, t1_bar, t1_pick, t1_bars_needed) = if is_palladium {
            (
                221u16,
                ItemId(1104),
                ItemId(1184),
                ITEM_PALLADIUM_PICKAXE,
                18,
            )
        } else {
            (107u16, ItemId(364), ItemId(381), ITEM_COBALT_PICKAXE, 15)
        };
        let molten_power = earned_pick_power(&state, ITEM_MOLTEN_PICKAXE);
        mine_tiles_for_item(
            &mut state,
            t1_tile,
            molten_power,
            t1_ore,
            t1_bars_needed * 3,
        );
        stand_at_base(&mut state, TilePos::new(spawn_stand.x + 2, spawn_stand.y));
        let hf_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        for _ in 0..t1_bars_needed {
            craft_required_item(&mut state, &hf_stations, t1_bar);
        }
        stand_at_base(&mut state, spawn_stand);
        let anvil_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        craft_required_item(&mut state, &anvil_stations, t1_pick);
        let t1_pick_power = earned_pick_power(&state, t1_pick);
        assert!(t1_pick_power >= 110);

        // Tier 2 Hardmode ore -> smelt at placed Hellforge -> craft & place Mythril/Orichalcum Anvil (134) + Tier 2 Pickaxe (150%+)!
        let is_orichalcum = state.world_header.mythril_tier_ore == 222;
        let (t2_tile, t2_ore, t2_bar, hm_anvil_item, t2_pick, t2_anvil_bars, t2_pick_bars) =
            if is_orichalcum {
                (
                    222u16,
                    ItemId(1105),
                    ItemId(1191),
                    ITEM_ORICHALCUM_ANVIL,
                    ITEM_ORICHALCUM_PICKAXE,
                    12,
                    18,
                )
            } else {
                (
                    108u16,
                    ItemId(365),
                    ItemId(382),
                    ITEM_MYTHRIL_ANVIL,
                    ITEM_MYTHRIL_PICKAXE,
                    10,
                    15,
                )
            };
        mine_tiles_for_item(
            &mut state,
            t2_tile,
            t1_pick_power,
            t2_ore,
            (t2_anvil_bars + t2_pick_bars) * 4,
        );
        stand_at_base(&mut state, TilePos::new(spawn_stand.x + 2, spawn_stand.y));
        let hf_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        for _ in 0..(t2_anvil_bars + t2_pick_bars) {
            craft_required_item(&mut state, &hf_stations, t2_bar);
        }
        stand_at_base(&mut state, spawn_stand);
        let anvil_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        craft_required_item(&mut state, &anvil_stations, hm_anvil_item);
        assert!(state.player.inventory.consume_item(hm_anvil_item, 1));
        assert!(
            terraria_world::interaction::TileInteractionManager::place_tile(
                &state.world,
                TilePos::new(spawn_stand.x - 6, spawn_stand.y),
                TileId(134),
            )
        );
        stand_at_base(&mut state, TilePos::new(spawn_stand.x - 3, spawn_stand.y));
        let hm_anvil_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(hm_anvil_stations.contains(&TileId(134)));
        craft_required_item(&mut state, &hm_anvil_stations, t2_pick);
        let t2_pick_power = earned_pick_power(&state, t2_pick);
        assert!(t2_pick_power >= 150);

        // If Tier 3 ore spawned (3 altars smashed), mine 30 ore with earned Tier 2 Pickaxe, reclaim our Hellforge,
        // and craft & place Adamantite/Titanium Forge (3x2, Tile 133)!
        if smashed >= 3 {
            let is_titanium = state.world_header.adamantite_tier_ore == 223;
            let (t3_tile, t3_ore, hm_forge_item) = if is_titanium {
                (223u16, ItemId(1106), ITEM_TITANIUM_FORGE)
            } else {
                (111u16, ItemId(366), ITEM_ADAMANTITE_FORGE)
            };
            mine_tiles_for_item(&mut state, t3_tile, t2_pick_power, t3_ore, 30);
            // Reclaim our placed Hellforge (Tile 77 -> Item 221) just like normal gameplay!
            for _ in 0..32 {
                if let Some((drop_id, qty)) = state.tile_interaction.mine_tile(
                    &state.world,
                    hellforge_pos,
                    t2_pick_power,
                    t2_pick_power,
                ) {
                    assert_eq!(drop_id, ITEM_HELLFORGE);
                    assert!(state
                        .player
                        .inventory
                        .add_item(Item::new(drop_id, qty), 9999)
                        .is_none());
                    break;
                }
            }
            assert!(state.player.inventory.has_item(ITEM_HELLFORGE, 1));
            stand_at_base(&mut state, TilePos::new(spawn_stand.x - 3, spawn_stand.y));
            let hm_stations =
                RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
            craft_required_item(&mut state, &hm_stations, hm_forge_item);
            assert!(state.player.inventory.consume_item(hm_forge_item, 1));
            assert!(
                terraria_world::interaction::TileInteractionManager::place_tile(
                    &state.world,
                    hellforge_pos,
                    TileId(133),
                )
            );
        }

        // Earn >= 9 Soul of Light (520) via REAL Hardmode Cavern Hallow combat (ZERO direct grants!)
        let hallow_cavern = find_cavern_biome_tile(&state, true)
            .expect("Hardmode V-strip must produce a Cavern Hallow zone");
        prepare_safe_stand(&mut state, hallow_cavern);
        let mut hallow_kills = 0u32;
        while state.player.inventory.count_item(ITEM_SOUL_OF_LIGHT) < 9 && hallow_kills < 140 {
            let foe = state.entities.spawn_green_slime(WorldPos::new(
                state.player.body.position.x() + 24.0,
                state.player.body.position.y() - 4.0,
            ));
            fight_targets_in_world(&mut harness, &mut state, &[foe], 200, 60);
            collect_all_dropped_items_in_world(&mut harness, &mut state, hallow_cavern);
            hallow_kills += 1;
        }
        assert!(
            state.player.inventory.count_item(ITEM_SOUL_OF_LIGHT) >= 9,
            "Cavern Hallow combat must naturally drop >= 9 Soul of Light (520)"
        );

        // Earn >= 9 Soul of Night (521) via REAL Hardmode Cavern Evil combat (ZERO direct grants!)
        let evil_cavern = find_cavern_biome_tile(&state, false)
            .expect("Hardmode V-strip must produce a Cavern Evil zone");
        prepare_safe_stand(&mut state, evil_cavern);
        let mut evil_kills = 0u32;
        while state.player.inventory.count_item(ITEM_SOUL_OF_NIGHT) < 9 && evil_kills < 140 {
            let foe = state.entities.spawn_green_slime(WorldPos::new(
                state.player.body.position.x() + 24.0,
                state.player.body.position.y() - 4.0,
            ));
            fight_targets_in_world(&mut harness, &mut state, &[foe], 200, 60);
            collect_all_dropped_items_in_world(&mut harness, &mut state, evil_cavern);
            evil_kills += 1;
        }
        assert!(
            state.player.inventory.count_item(ITEM_SOUL_OF_NIGHT) >= 9,
            "Cavern Corruption/Crimson combat must naturally drop >= 9 Soul of Night (521)"
        );

        // CHECKPOINT 2: Save & reload with earned Souls and Hardmode stations!
        stand_at_base(&mut state, TilePos::new(spawn_stand.x - 3, spawn_stand.y));
        state.save_progress().expect("save checkpoint 2 world");
        state
            .save_player_profile()
            .expect("save checkpoint 2 player");
        state = reload_checkpoint(&root, &saved_world_path, &saved_player_path);
        assert!(state.world_header.hard_mode);
        assert!(state.player.inventory.count_item(ITEM_SOUL_OF_LIGHT) >= 9);
        assert!(state.player.inventory.count_item(ITEM_SOUL_OF_NIGHT) >= 9);

        // ------------------------------------------------------------------
        // STAGE 3: Craft Mech Summons -> 3 Mechs -> Plantera -> Temple -> Golem -> Cultist -> 4 Pillars -> Moon Lord
        // ------------------------------------------------------------------
        stand_at_base(&mut state, TilePos::new(spawn_stand.x - 3, spawn_stand.y));
        let hm_anvil_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(hm_anvil_stations.contains(&TileId(134)));
        craft_required_item(&mut state, &hm_anvil_stations, ITEM_MECHANICAL_EYE);
        craft_required_item(&mut state, &hm_anvil_stations, ITEM_MECHANICAL_WORM);
        craft_required_item(&mut state, &hm_anvil_stations, ITEM_MECHANICAL_SKULL);

        // Defeat The Twins, Skeletron Prime, and The Destroyer at combat_stand.
        prepare_safe_stand(&mut state, combat_stand);
        state.is_daytime = false;
        state.entities.is_daytime = false;
        let eye_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_MECHANICAL_EYE);
        harness.use_summon_item(&mut state, eye_slot, ITEM_MECHANICAL_EYE);
        let twins: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 125 | 126))
            .map(|n| n.id)
            .collect();
        fight_targets_in_world(&mut harness, &mut state, &twins, 5000, 320);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);

        state.is_daytime = false;
        state.entities.is_daytime = false;
        let skull_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_MECHANICAL_SKULL);
        harness.use_summon_item(&mut state, skull_slot, ITEM_MECHANICAL_SKULL);
        let prime: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && (127..=131).contains(&n.npc_type.0))
            .map(|n| n.id)
            .collect();
        fight_targets_in_world(&mut harness, &mut state, &prime, 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);

        state.is_daytime = false;
        state.entities.is_daytime = false;
        let worm_slot = place_item_in_hotbar(&mut state.player.inventory, ITEM_MECHANICAL_WORM);
        harness.use_summon_item(&mut state, worm_slot, ITEM_MECHANICAL_WORM);
        let destroyer = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 134)
            .expect("Destroyer")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[destroyer], 5000, 500);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);

        // CHECKPOINT 3: Save & reload post-Mechs.
        state.save_progress().expect("save checkpoint 3 world");
        state
            .save_player_profile()
            .expect("save checkpoint 3 player");
        state = reload_checkpoint(&root, &saved_world_path, &saved_player_path);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_2);
        assert!(state.world_header.downed_mech_boss_3);

        // Plantera via naturally grown bulb -> Temple Key -> unlock Lihzahrd Door -> generated Temple Chest -> Golem.
        let bulb_pos = state
            .try_grow_plantera_bulb(0x7007_B01B)
            .expect("Post-Mech Underground Jungle must grow Plantera's Bulb");
        assert!(state.try_trigger_plantera_from_bulb(bulb_pos));
        prepare_safe_stand(&mut state, TilePos::new(bulb_pos.x, bulb_pos.y + 1));
        let plantera = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 262)
            .expect("Plantera")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[plantera], 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        assert!(state.world_header.downed_plant_boss);
        assert!(state
            .player
            .inventory
            .has_item(boss_triggers::ITEM_TEMPLE_KEY, 1));

        let mut unlocked = false;
        assert!(state.try_unlock_lihzahrd_door(door_pos, &mut unlocked));
        assert!(unlocked);
        let temple_chest_idx = state
            .chests
            .iter()
            .position(|c| {
                c.items
                    .iter()
                    .any(|i| i.id == boss_triggers::ITEM_LIHZAHRD_POWER_CELL)
            })
            .expect("Generated Jungle Temple chest must hold Lihzahrd Power Cell");
        state.open_chest_idx = Some(temple_chest_idx);
        state.sync_open_chest_from_state();
        let cell_slot = state
            .chest_items_cache
            .iter()
            .position(|i| i.id == boss_triggers::ITEM_LIHZAHRD_POWER_CELL && !i.is_empty())
            .expect("Power Cell in chest");
        let cell_item = state.chest_items_cache[cell_slot];
        state.chest_items_cache[cell_slot].clear();
        state.sync_open_chest_to_state();
        state.open_chest_idx = None;
        assert!(state.player.inventory.add_item(cell_item, 9999).is_none());

        state.player.body.position = WorldPos::new(
            lihzahrd_altar_pos.x as f32 * 16.0,
            (lihzahrd_altar_pos.y - 2) as f32 * 16.0,
        );
        state.player.fall_start_y = state.player.body.position.y();
        assert!(state.try_trigger_golem_at_altar(
            lihzahrd_altar_pos,
            boss_triggers::ITEM_LIHZAHRD_POWER_CELL,
        ));
        let golem_ids: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 245..=248))
            .map(|n| n.id)
            .collect();
        fight_targets_in_world(&mut harness, &mut state, &golem_ids, 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        assert!(state.world_header.downed_golem_boss);

        // Lunatic Cultist -> Ancient Manipulator + 4 Celestial Pillars -> EARNED Lunar Fragments (ZERO grants!) -> Celestial Sigil -> Moon Lord!
        assert!(state.try_trigger_lunatic_cultist());
        let cultist = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 439)
            .expect("Lunatic Cultist")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[cultist], 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);
        assert!(state.world_header.downed_cultist);
        assert!(state
            .player
            .inventory
            .has_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR, 1));

        let pillars: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 517 | 422 | 507 | 493))
            .map(|n| n.id)
            .collect();
        assert_eq!(pillars.len(), 4);
        fight_targets_in_world(&mut harness, &mut state, &pillars, 10_000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut state, combat_stand);

        // Every single Lunar Fragment must be earned strictly from defeating the 4 Celestial Pillars!
        for frag_id in [3456i32, 3457, 3458, 3459] {
            assert!(
                state.player.inventory.count_item(ItemId::new(frag_id)) >= 20,
                "Celestial Pillars must drop >= 20 of Lunar Fragment {} without direct grants",
                frag_id
            );
        }

        // Place earned Ancient Manipulator (3x2, top-left at y - 1, Tile 412) and craft Celestial Sigil (3601)!
        assert!(state
            .player
            .inventory
            .consume_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR, 1));
        assert!(
            terraria_world::interaction::TileInteractionManager::place_tile(
                &state.world,
                TilePos::new(spawn_stand.x + 7, spawn_stand.y - 1),
                TileId(412),
            )
        );
        stand_at_base(&mut state, TilePos::new(spawn_stand.x + 6, spawn_stand.y));
        let manip_stations =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(manip_stations.contains(&TileId(412)));
        craft_required_item(
            &mut state,
            &manip_stations,
            boss_triggers::ITEM_CELESTIAL_SIGIL,
        );
        prepare_safe_stand(&mut state, combat_stand);
        assert!(state.try_trigger_moon_lord_with_sigil(boss_triggers::ITEM_CELESTIAL_SIGIL));
        let core = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 398)
            .expect("Moon Lord Core")
            .id;
        let eyes: Vec<EntityId> = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 396 | 397 | 399))
            .map(|n| n.id)
            .collect();
        fight_targets_in_world(&mut harness, &mut state, &eyes, 10_000, 360);
        if state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == core)
            .is_some_and(|n| n.dont_take_damage)
        {
            harness.step(&mut state, &PlayerInput::idle());
        }
        fight_targets_in_world(&mut harness, &mut state, &[core], 10_000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);

        // CHECKPOINT 4: Final aftermath save & reload!
        state.save_progress().expect("save final aftermath world");
        state
            .save_player_profile()
            .expect("save final aftermath player");
        let aftermath = reload_checkpoint(&root, &saved_world_path, &saved_player_path);
        assert!(aftermath.world_header.downed_moonlord);
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_LUMINITE, 70));
        assert!(aftermath
            .player
            .inventory
            .has_item(hardmode_bosses::ITEM_PORTAL_GUN, 1));
    }

    #[test]
    fn evil_biome_orbs_hearts_and_crafted_summons_reachable_in_corruption_and_crimson() {
        use terraria_crafting::prelude::RecipeRegistry;

        for (
            crimson,
            seed,
            boss_npc_ids,
            evil_plant_tile,
            evil_mush_item,
            powder_item,
            evil_drop_item,
            summon_item,
        ) in [
            (
                false,
                "EvilReachabilityCorruption",
                [13i32, 14, 15],
                24u16,
                ItemId(60),
                ItemId(67),
                ItemId(68),
                ItemId::WORM_FOOD,
            ),
            (
                true,
                "EvilReachabilityCrimson",
                [266i32, 266, 266],
                201u16,
                ItemId(2887),
                ItemId(2886),
                ItemId(1330),
                ItemId::BLOODY_SPINE,
            ),
        ] {
            let cfg = WorldGenConfig::from_seed_str(
                WorldSize::Custom {
                    width: 640,
                    height: 640,
                },
                seed,
                crimson,
                WorldDifficulty::Classic,
            );
            let generated = generate_world(cfg);
            let mut state = EngineState::new(320, 120);
            state.install_generated_world(generated);
            state.reset_new_character("EvilRunner");

            // 1. Collect all natural Shadow Orb / Crimson Heart origins (Tile 31) in the generated world
            let expected_style = if crimson { 1i16 } else { 0i16 };
            let mut orb_origins = Vec::new();
            for y in 0..state.world.height_tiles as i32 {
                for x in 0..state.world.width_tiles as i32 {
                    let p = TilePos::new(x, y);
                    if let Some(t) = state.world.get_tile(p) {
                        if t.is_active()
                            && t.tile_id == 31
                            && t.frame_x == expected_style * 36
                            && t.frame_y == 0
                        {
                            orb_origins.push(p);
                        }
                    }
                }
            }
            assert!(
                orb_origins.len() >= 6,
                "Generated world (crimson={crimson}) must contain >= 6 reachable orbs/hearts, found {}",
                orb_origins.len()
            );

            // Break 3 natural orbs/hearts with a normal hammer (55%) -> third break MUST summon the evil boss!
            assert!(state.try_break_evil_orb(orb_origins[0], 55, false));
            assert!(state.try_break_evil_orb(orb_origins[1], 55, false));
            assert!(
                !state
                    .entities
                    .npcs
                    .iter()
                    .any(|n| n.active && boss_npc_ids.contains(&n.npc_type.0)),
                "Evil boss must not spawn before the 3rd orb/heart break"
            );
            assert!(state.try_break_evil_orb(orb_origins[2], 55, false));
            assert!(
                state
                    .entities
                    .npcs
                    .iter()
                    .any(|n| n.active && boss_npc_ids.contains(&n.npc_type.0)),
                "3rd natural orb/heart break must summon evil boss (crimson={crimson})"
            );

            // Clear first boss so we can verify the repeatable crafted summon route through normal right-click!
            state.entities.npcs.clear();

            // 2. Harvest >= 6 natural Vile/Vicious Mushrooms from the generated Evil surface!
            let mut harvested = 0;
            for y in 0..state.world.height_tiles as i32 {
                for x in 0..state.world.width_tiles as i32 {
                    if state.player.inventory.count_item(evil_mush_item) >= 6 {
                        break;
                    }
                    let p = TilePos::new(x, y);
                    if state
                        .world
                        .get_tile(p)
                        .is_some_and(|t| t.is_active() && t.tile_id == evil_plant_tile)
                    {
                        if let Some((drop_id, qty)) =
                            state.tile_interaction.mine_tile(&state.world, p, 35, 35)
                        {
                            assert_eq!(drop_id, evil_mush_item);
                            let _ = state
                                .player
                                .inventory
                                .add_item(Item::new(drop_id, qty), 9999);
                            harvested += 1;
                        }
                    }
                }
            }
            assert!(
                harvested >= 6 && state.player.inventory.count_item(evil_mush_item) >= 6,
                "Must harvest >= 6 natural evil mushrooms (crimson={crimson})"
            );

            // Craft 30 Vile/Vicious Powder at Placed Bottle (Tile 13)
            for _ in 0..6 {
                craft_required_item(&mut state, &[TileId(13)], powder_item);
            }
            assert!(state.player.inventory.count_item(powder_item) >= 30);

            // Stand at a generated Demon/Crimson Altar (Tile 26) inside the Evil biome, craft Worm Food / Bloody Spine,
            // and activate it via ordinary right-click input (`InputState.mouse_right = true`)!
            let altar_pos = find_tile_matching(&state.world, |t| t.is_active() && t.tile_id == 26)
                .expect("Generated evil world must contain Altar (Tile 26)");
            state.player.body.position =
                WorldPos::new(altar_pos.x as f32 * 16.0, (altar_pos.y - 2) as f32 * 16.0);
            state.player.fall_start_y = state.player.body.position.y();
            let _ = state
                .player
                .inventory
                .add_item(Item::new(evil_drop_item, 15), 9999);
            let altar_stations =
                RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
            assert!(altar_stations.contains(&TileId(26)));
            craft_required_item(&mut state, &altar_stations, summon_item);
            assert!(state.player.inventory.has_item(summon_item, 1));

            let mut harness = TrialHarness::new();
            let summon_slot = place_item_in_hotbar(&mut state.player.inventory, summon_item);
            harness.use_summon_item(&mut state, summon_slot, summon_item);
            assert!(
                state
                    .entities
                    .npcs
                    .iter()
                    .any(|n| n.active && boss_npc_ids.contains(&n.npc_type.0)),
                "Right-clicking crafted {:?} in evil biome must summon evil boss",
                summon_item
            );
        }
    }

    #[test]
    fn natural_underworld_voodoo_demon_spawn_combat_pickup_and_wof_summon() {
        use crate::boss_triggers;

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "NaturalUnderworldVoodooSeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.install_generated_world(generated);
        state.reset_new_character("UnderworldExplorer");
        state.player.max_hp = 400;
        state.player.hp = 400;

        // Place player on a natural/bridge stand firmly inside the generated Underworld (bottom 200 tiles).
        let uw_y = state.world.height_tiles as i32 - 85;
        let uw_stand = TilePos::new(320, uw_y);
        for dx in -60..=60i32 {
            let floor_pos = TilePos::new(uw_stand.x + dx, uw_stand.y + 1);
            let mut ash = Tile::EMPTY;
            ash.set_active(true);
            ash.tile_id = 57; // Ash Block (natural Underworld floor)
            state.world.set_tile(floor_pos, ash);
            for dy in -8..=0i32 {
                state
                    .world
                    .set_tile(TilePos::new(uw_stand.x + dx, uw_stand.y + dy), Tile::EMPTY);
            }
        }
        state.player.body.position =
            WorldPos::new(uw_stand.x as f32 * 16.0, (uw_stand.y - 2) as f32 * 16.0);
        state.player.fall_start_y = state.player.body.position.y();

        // Advance ordinary EngineState::tick() with ZERO manual spawn_voodoo_demon() calls!
        let mut harness = TrialHarness::new();
        let mut natural_voodoo_id = None;
        for _ in 0..12_000 {
            harness.step(&mut state, &PlayerInput::idle());
            state.player.restore_health(state.player.max_hp);
            if let Some(v) = state
                .entities
                .npcs
                .iter()
                .find(|n| n.active && n.npc_type.0 == 66)
            {
                natural_voodoo_id = Some(v.id);
                break;
            }
            // Clear non-voodoo spawns periodically so Underworld spawn cap keeps rolling naturally
            if state.entities.npcs.iter().filter(|n| n.active).count() >= 7 {
                state.entities.npcs.retain(|n| n.friendly);
            }
        }
        let voodoo_id = natural_voodoo_id
            .expect("Natural Underworld check_spawns_layer must spawn a Voodoo Demon (66) during ordinary exploration");

        // Defeat the naturally spawned Voodoo Demon and collect its dropped Guide Voodoo Doll (267)
        fight_targets_in_world(&mut harness, &mut state, &[voodoo_id], 300, 180);
        collect_all_dropped_items_in_world(&mut harness, &mut state, uw_stand);
        assert!(
            state
                .player
                .inventory
                .has_item(boss_triggers::ITEM_GUIDE_VOODOO_DOLL, 1),
            "Naturally spawned Voodoo Demon must drop Guide Voodoo Doll (267)"
        );

        // Right-click the earned Guide Voodoo Doll in the Underworld to awaken Wall of Flesh!
        let doll_slot = place_item_in_hotbar(
            &mut state.player.inventory,
            boss_triggers::ITEM_GUIDE_VOODOO_DOLL,
        );
        harness.use_summon_item(&mut state, doll_slot, boss_triggers::ITEM_GUIDE_VOODOO_DOLL);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type.0 == 113),
            "Using naturally earned Guide Voodoo Doll must awaken Wall of Flesh (113)"
        );
    }

    #[test]
    fn lihzahrd_temple_door_atomic_unlock_blocked_preserve_key_and_reload_persistence() {
        use crate::boss_triggers;

        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "AtomicTempleDoorSeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("TempleTester");
        assert!(!state.world_header.downed_golem_boss);
        assert!(!state.temple_door_unlocked);

        let door_pos = find_tile_matching(&state.world, boss_triggers::is_lihzahrd_door_tile)
            .expect("Generated world must contain Lihzahrd Door");
        // Find top origin of the 1x3 door
        let door_tile = state.world.get_tile(door_pos).unwrap();
        let origin_y = door_pos.y - (i32::from(door_tile.frame_y) / 18) % 3;
        let door_mid = TilePos::new(door_pos.x, origin_y + 1);

        // 1. No key -> cannot open, stays locked
        assert!(!state.try_open_or_unlock_door(door_mid, 1));
        assert!(!state.temple_door_unlocked);
        assert_eq!(state.world.get_tile(door_mid).unwrap().tile_id, 10);

        // 2. Give 1 Temple Key, but OBSTRUCT BOTH sides of the door -> MUST fail AND preserve key!
        let _ = state
            .player
            .inventory
            .add_item(Item::new(boss_triggers::ITEM_TEMPLE_KEY, 1), 9999);
        for side in [-1i32, 1i32] {
            let mut blocker = Tile::EMPTY;
            blocker.set_active(true);
            blocker.tile_id = 1; // Stone block obstructing door swing
            state
                .world
                .set_tile(TilePos::new(door_mid.x + side, door_mid.y), blocker);
        }
        assert!(
            !state.try_open_or_unlock_door(door_mid, 1),
            "Blocked Lihzahrd door must not open"
        );
        assert!(
            !state.temple_door_unlocked,
            "Blocked Lihzahrd door must not be marked unlocked"
        );
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            1,
            "Temple Key MUST be preserved when door opening is blocked"
        );

        // 3. Clear blockage -> unlock & open succeeds atomically, consumes 1 key
        for side in [-1i32, 1i32] {
            for dy in 0..3 {
                state
                    .world
                    .set_tile(TilePos::new(door_mid.x + side, origin_y + dy), Tile::EMPTY);
            }
        }
        assert!(state.try_open_or_unlock_door(door_mid, 1));
        assert!(state.temple_door_unlocked);
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            0
        );
        assert_eq!(state.world.get_tile(door_mid).unwrap().tile_id, 11);

        // 4. Close door (back to Tile 10), then reopen freely WITHOUT a second key!
        assert!(terraria_world::doors::close(&state.world, door_mid, &[]));
        assert_eq!(state.world.get_tile(door_mid).unwrap().tile_id, 10);
        assert!(state.try_open_or_unlock_door(door_mid, 1));
        assert_eq!(state.world.get_tile(door_mid).unwrap().tile_id, 11);

        // 5. Close door again, save to disk BEFORE defeating Golem, and reload from disk!
        assert!(terraria_world::doors::close(&state.world, door_mid, &[]));
        assert_eq!(state.world.get_tile(door_mid).unwrap().tile_id, 10);
        assert!(!state.world_header.downed_golem_boss);
        let saved_path = state.save_progress().expect("save unlocked temple world");
        state.release_world_session_lock();

        let mut reloaded = EngineState::new(100, 100);
        reloaded.profiles = frontend::ProfileStore::new(root);
        let loaded = WorldStorage::load_full_from_file(&saved_path).expect("reload world");
        reloaded.original_world_path = None;
        reloaded.save_world_path = saved_path.clone();
        reloaded.install_loaded_world(loaded, saved_path);
        reloaded.reset_new_character("TempleTester");

        assert!(!reloaded.world_header.downed_golem_boss);
        assert!(
            reloaded.temple_door_unlocked,
            "Unlocked Temple Door state must persist across disk save/reload before Golem defeat"
        );
        assert_eq!(
            reloaded
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            0
        );
        assert!(
            reloaded.try_open_or_unlock_door(door_mid, 1),
            "Reloaded unlocked Temple Door must open freely without a second Temple Key"
        );
        assert_eq!(reloaded.world.get_tile(door_mid).unwrap().tile_id, 11);
    }

    #[test]
    fn lunar_event_unfinished_progress_restores_across_reload_without_duplication_or_premature_win()
    {
        use crate::boss_triggers;

        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "LunarReloadPersistenceSeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("LunarRunner");
        state.player.max_hp = 500;
        state.player.hp = 500;
        state.world_header.hard_mode = true;
        state.world_header.downed_golem_boss = true;

        let spawn_stand = state.world_header.spawn_tile;
        prepare_safe_stand(&mut state, spawn_stand);
        let mut harness = TrialHarness::new();

        // 1. Defeat Lunatic Cultist -> starts Lunar Event with all 4 pillars active
        assert!(state.try_trigger_lunatic_cultist());
        let cultist = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 439)
            .expect("Cultist")
            .id;
        fight_targets_in_world(&mut harness, &mut state, &[cultist], 5000, 360);
        collect_all_dropped_items_in_world(&mut harness, &mut state, spawn_stand);

        assert!(state.world_header.downed_cultist);
        assert!(state.world_header.lunar_apocalypse_is_up);
        assert!(state.world_header.tower_active_solar);
        assert!(state.world_header.tower_active_vortex);
        assert!(state.world_header.tower_active_nebula);
        assert!(state.world_header.tower_active_stardust);
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            1
        );

        let saved_world = state.save_progress().expect("save post-cultist world");
        state.save_player_profile().expect("save player");
        let saved_player = state.active_player_path.clone().expect("player path");
        state.release_world_session_lock();

        // 2. Reload immediately after Cultist -> all 4 pillars restored, NO duplicate Ancient Manipulator, NO Moon Lord!
        let mut resumed1 = EngineState::new(100, 100);
        resumed1.profiles = frontend::ProfileStore::new(root.clone());
        let loaded1 = WorldStorage::load_full_from_file(&saved_world).expect("reload 1");
        resumed1.original_world_path = None;
        resumed1.save_world_path = saved_world.clone();
        resumed1.install_loaded_world(loaded1, saved_world.clone());
        resumed1
            .load_player_profile(&saved_player)
            .expect("reload player 1");

        assert!(resumed1.world_header.lunar_apocalypse_is_up);
        assert!(!resumed1.world_header.downed_moonlord);
        assert_eq!(resumed1.moon_lord_countdown_ticks, 0);
        let restored_types_1: Vec<i32> = resumed1
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 422 | 493 | 507 | 517))
            .map(|n| n.npc_type.0)
            .collect();
        assert_eq!(restored_types_1.len(), 4);
        assert_eq!(
            resumed1
                .player
                .inventory
                .count_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            1
        );
        assert!(
            !resumed1
                .entities
                .items
                .iter()
                .any(|d| d.item.id == boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            "Reloading active Lunar Event must not duplicate Ancient Manipulator"
        );

        // 3. Defeat 2 of 4 pillars (Solar 517 & Vortex 422), collect fragments, then SAVE & RELOAD!
        let first_two: Vec<EntityId> = resumed1
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 517 | 422))
            .map(|n| n.id)
            .collect();
        assert_eq!(first_two.len(), 2);
        fight_targets_in_world(&mut harness, &mut resumed1, &first_two, 10_000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut resumed1, spawn_stand);

        assert!(resumed1.world_header.lunar_apocalypse_is_up);
        assert!(!resumed1.world_header.tower_active_solar);
        assert!(!resumed1.world_header.tower_active_vortex);
        assert!(resumed1.world_header.tower_active_nebula);
        assert!(resumed1.world_header.tower_active_stardust);
        assert_eq!(resumed1.moon_lord_countdown_ticks, 0);
        let solar_after_first = resumed1.player.inventory.count_item(ItemId(3458));
        let vortex_after_first = resumed1.player.inventory.count_item(ItemId(3456));
        assert!(solar_after_first >= 24 && vortex_after_first >= 24);

        resumed1.save_progress().expect("save mid-lunar world");
        resumed1
            .save_player_profile()
            .expect("save mid-lunar player");
        resumed1.release_world_session_lock();

        // 4. Reload mid-event -> ONLY Nebula (507) & Stardust (493) respawn (ZERO duplicate Solar/Vortex, NO premature win)!
        let mut resumed2 = EngineState::new(100, 100);
        resumed2.profiles = frontend::ProfileStore::new(root);
        let loaded2 = WorldStorage::load_full_from_file(&saved_world).expect("reload 2");
        resumed2.original_world_path = None;
        resumed2.save_world_path = saved_world.clone();
        resumed2.install_loaded_world(loaded2, saved_world);
        resumed2
            .load_player_profile(&saved_player)
            .expect("reload player 2");

        let restored_types_2: Vec<i32> = resumed2
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 422 | 493 | 507 | 517))
            .map(|n| n.npc_type.0)
            .collect();
        assert_eq!(restored_types_2.len(), 2);
        assert!(restored_types_2.contains(&507)); // Nebula
        assert!(restored_types_2.contains(&493)); // Stardust
        assert!(!restored_types_2.contains(&517)); // Solar NOT respawned
        assert!(!restored_types_2.contains(&422)); // Vortex NOT respawned
        assert!(!resumed2.world_header.downed_moonlord);
        assert_eq!(resumed2.moon_lord_countdown_ticks, 0);

        // 5. Defeat the remaining 2 pillars -> completes event, awards Nebula/Stardust fragments, starts Moon Lord countdown!
        let remaining_two: Vec<EntityId> = resumed2
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 507 | 493))
            .map(|n| n.id)
            .collect();
        fight_targets_in_world(&mut harness, &mut resumed2, &remaining_two, 10_000, 300);
        collect_all_dropped_items_in_world(&mut harness, &mut resumed2, spawn_stand);

        assert!(!resumed2.world_header.lunar_apocalypse_is_up);
        assert!(resumed2.world_header.downed_tower_solar);
        assert!(resumed2.world_header.downed_tower_vortex);
        assert!(resumed2.world_header.downed_tower_nebula);
        assert!(resumed2.world_header.downed_tower_stardust);
        assert_eq!(
            resumed2.player.inventory.count_item(ItemId(3458)),
            solar_after_first
        );
        assert_eq!(
            resumed2.player.inventory.count_item(ItemId(3456)),
            vortex_after_first
        );
        assert!(resumed2.player.inventory.count_item(ItemId(3457)) >= 24);
        assert!(resumed2.player.inventory.count_item(ItemId(3459)) >= 24);
        assert!(
            resumed2.moon_lord_countdown_ticks > 0,
            "Clearing the final active pillar must start the Moon Lord impending-doom countdown"
        );
    }

    #[test]
    fn normal_input_range_checked_progression_proofs_mining_placement_combat_and_checkpoints() {
        use terraria_crafting::prelude::RecipeRegistry;

        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "NormalInputRangeProofSeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.world_header.world_name = "NormalInputProofWorld".to_string();
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("NormalInputHero");

        // Fresh 3-tool character invariant
        assert_eq!(state.player.max_hp, 100);
        assert_eq!(state.player.inventory.slots[0].id, ItemId(3507)); // Copper Shortsword
        assert_eq!(state.player.inventory.slots[1].id, ItemId(3509)); // Copper Pickaxe
        assert_eq!(state.player.inventory.slots[2].id, ItemId(3506)); // Copper Axe

        let spawn = state.world_header.spawn_tile;
        // Find a natural tree near spawn or clear flat ground next to spawn to test normal mouse-click mining & right-click placement!
        let mut harness = TrialHarness::new();

        // Walk right via ordinary PlayerInput movement (proving real player movement without teleporting)
        let start_x = state.player.body.position.x();
        for _ in 0..30 {
            harness.step(
                &mut state,
                &PlayerInput {
                    move_axis: 1.0,
                    jump: false,
                    down: false,
                },
            );
        }
        assert!(
            state.player.body.position.x() > start_x,
            "Normal PlayerInput right movement must advance player position"
        );

        // Aim at a solid tile directly within normal mining reach using Copper Pickaxe (slot 1) + mouse_left!
        let p_tile = WorldPos(state.player.center()).to_tile_pos();
        let target_block = TilePos::new(p_tile.x + 1, p_tile.y + 2);
        let mut test_stone = Tile::EMPTY;
        test_stone.set_active(true);
        test_stone.tile_id = 1; // Stone
        state.world.set_tile(target_block, test_stone);

        state.player.inventory.select_slot(1); // Copper Pickaxe (35%)
        let target_world = target_block.to_world_center().0;
        let mut mined_by_click = false;
        for _ in 0..45 {
            harness.camera.position = state.player.body.position;
            let screen_pos = (target_world - harness.camera.position.0) * harness.camera.zoom
                + harness.camera.viewport_size * 0.5;
            harness.input.cursor_screen_pos = screen_pos;
            harness.input.mouse_left = true;
            harness.step(&mut state, &PlayerInput::idle());
            if state
                .world
                .get_tile(target_block)
                .is_some_and(|t| !t.is_active())
            {
                mined_by_click = true;
                break;
            }
        }
        harness.input.mouse_left = false;
        assert!(
            mined_by_click,
            "Holding mouse_left with Copper Pickaxe in reach must mine Stone through normal tick()"
        );

        // Verify out-of-reach mining is properly rejected by normal reach checks!
        let far_block = TilePos::new(p_tile.x + 18, p_tile.y + 1);
        state.world.set_tile(far_block, test_stone);
        let far_world = far_block.to_world_center().0;
        for _ in 0..25 {
            harness.camera.position = state.player.body.position;
            let screen_pos = (far_world - harness.camera.position.0) * harness.camera.zoom
                + harness.camera.viewport_size * 0.5;
            harness.input.cursor_screen_pos = screen_pos;
            harness.input.mouse_left = true;
            harness.step(&mut state, &PlayerInput::idle());
        }
        harness.input.mouse_left = false;
        assert!(
            state
                .world
                .get_tile(far_block)
                .is_some_and(|t| t.is_active() && t.tile_id == 1),
            "Out-of-reach tile must NOT be mined through normal tick()"
        );

        // Verify ordinary mouse right-click placement of Hardmode/Underworld/Endgame stations via ItemRegistry::creates_tile!
        // Place the workbench pad 18 tiles left of spawn so the Guide standing at spawn does not intercept right-click dialogue.
        let base = TilePos::new((spawn.x - 18).max(20), spawn.y);
        for dx in -6..=10i32 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 0;
            state
                .world
                .set_tile(TilePos::new(base.x + dx, base.y + 1), floor);
            for dy in -3..=0i32 {
                state
                    .world
                    .set_tile(TilePos::new(base.x + dx, base.y + dy), Tile::EMPTY);
            }
        }
        state.player.body.position =
            WorldPos::new(base.x as f32 * 16.0, (base.y - 2) as f32 * 16.0);
        state.player.fall_start_y = state.player.body.position.y();
        // Let the player land cleanly on the floor before testing placement reach.
        for _ in 0..20 {
            harness.step(&mut state, &PlayerInput::idle());
        }

        // Right-click place Hellforge (221 -> Tile 77), Mythril Anvil (525 -> Tile 134), Ancient Manipulator (3549 -> Tile 412)
        for (item_id, expected_tile, place_pos) in [
            (ItemId(221), 77u16, TilePos::new(base.x - 4, base.y - 1)),
            (ItemId(525), 134u16, TilePos::new(base.x + 2, base.y)),
            (ItemId(3549), 412u16, TilePos::new(base.x + 4, base.y - 1)),
        ] {
            let _ = state.player.inventory.add_item(Item::new(item_id, 1), 9999);
            let slot = place_item_in_hotbar(&mut state.player.inventory, item_id);
            state.player.inventory.select_slot(slot);
            for _ in 0..20 {
                if harness.input.place_cooldown == 0 {
                    break;
                }
                harness.step(&mut state, &PlayerInput::idle());
            }
            harness.camera.position = state.player.body.position;
            let place_world = place_pos.to_world_center().0;
            harness.input.cursor_screen_pos = (place_world - harness.camera.position.0)
                * harness.camera.zoom
                + harness.camera.viewport_size * 0.5;
            harness.input.mouse_right = true;
            harness.step(&mut state, &PlayerInput::idle());
            harness.input.mouse_right = false;
            assert!(
                state
                    .world
                    .get_tile(place_pos)
                    .is_some_and(|t| t.is_active() && t.tile_id == expected_tile),
                "Right-click must place {:?} as Tile {} at {:?}",
                item_id,
                expected_tile,
                place_pos
            );
            assert_eq!(state.player.inventory.count_item(item_id), 0);
        }

        // Verify all 3 right-click placed stations are detected by RecipeRegistry and survive save/reload!
        let nearby =
            RecipeRegistry::detect_nearby_stations(&state.world, state.player.body.position);
        assert!(nearby.contains(&TileId(77)));
        assert!(nearby.contains(&TileId(134)));
        assert!(nearby.contains(&TileId(412)));

        let saved_world = state.save_progress().expect("save world");
        state.save_player_profile().expect("save player");
        let saved_player = state.active_player_path.clone().expect("player path");
        state.release_world_session_lock();

        let mut reloaded = EngineState::new(100, 100);
        reloaded.profiles = frontend::ProfileStore::new(root);
        let loaded = WorldStorage::load_full_from_file(&saved_world).expect("reload");
        reloaded.original_world_path = None;
        reloaded.save_world_path = saved_world.clone();
        reloaded.install_loaded_world(loaded, saved_world);
        reloaded
            .load_player_profile(&saved_player)
            .expect("reload player");
        // Verify the placed stations survived disk persistence and are detected when standing at the pad.
        for (expected_tile, place_pos) in [
            (77u16, TilePos::new(base.x - 4, base.y - 1)),
            (134u16, TilePos::new(base.x + 2, base.y)),
            (412u16, TilePos::new(base.x + 4, base.y - 1)),
        ] {
            assert!(
                reloaded
                    .world
                    .get_tile(place_pos)
                    .is_some_and(|t| t.is_active() && t.tile_id == expected_tile),
                "Station tile {} must persist at {:?} across disk reload",
                expected_tile,
                place_pos
            );
        }
        let nearby_after = RecipeRegistry::detect_nearby_stations(
            &reloaded.world,
            WorldPos::new(base.x as f32 * 16.0, base.y as f32 * 16.0),
        );
        assert!(nearby_after.contains(&TileId(77)));
        assert!(nearby_after.contains(&TileId(134)));
        assert!(nearby_after.contains(&TileId(412)));
    }

    #[test]
    fn coupled_world_and_htprog_forced_failure_interruption_and_bak_recovery() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "CoupledHtprogRecoverySeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("RecoveryRunner");
        state.player.max_hp = 500;
        state.player.hp = 500;
        state.world_header.hard_mode = true;
        state.world_header.downed_plant_boss = true;
        state.world_header.downed_golem_boss = false; // Pre-Golem so .htprog is SOLE proof of temple unlock!

        // Keep temple door unlocked while closed (door tiles closed) so temple unlock depends strictly on .htprog!
        state.temple_door_unlocked = true;
        // Start Lunar Event and mark 2 of 4 pillars already defeated (Solar & Vortex cleared; Nebula & Stardust active)
        state.world_header.downed_cultist = true;
        state.world_header.lunar_apocalypse_is_up = true;
        state.world_header.downed_tower_solar = true;
        state.world_header.downed_tower_vortex = true;
        state.world_header.tower_active_solar = false;
        state.world_header.tower_active_vortex = false;
        state.world_header.tower_active_nebula = true;
        state.world_header.tower_active_stardust = true;
        state.moon_lord_countdown_ticks = 0;

        // Save #1 (Rev 1): temple_door_unlocked=true, Nebula+Stardust active
        let saved_world = state.save_progress().expect("Save #1 (Rev 1)");
        let saved_path = std::path::PathBuf::from(&saved_world);
        let rev1 = state.world_header.revision;
        assert!(rev1 >= 1);

        // Save #2 (Rev 2): clear Nebula so ONLY Stardust remains active, temple_door_unlocked=true
        state.world_header.downed_tower_nebula = true;
        state.world_header.tower_active_nebula = false;
        state.save_progress().expect("Save #2 (Rev 2)");
        let rev2 = state.world_header.revision;
        assert_eq!(rev2, rev1 + 1);
        let wld_bytes_rev2 = std::fs::read(&saved_path).expect("read rev2 wld");

        // --- TEST A: Forced .htprog write failure MUST fail save_progress AND leave .wld untouched! ---
        let next_prog_slot = crate::world_progress_save::record_path(&saved_path, rev2 + 1);
        std::fs::create_dir_all(&next_prog_slot)
            .expect("create colliding dir at next .htprog slot");
        state.temple_door_unlocked = false;
        state.world_header.tower_active_stardust = false;
        state.world_header.lunar_apocalypse_is_up = false;
        state.moon_lord_countdown_ticks = 999;

        let failed_save = state.save_progress();
        assert!(
            failed_save.is_err(),
            "save_progress MUST return Err when .htprog write fails, never publish .wld silently"
        );
        assert_eq!(
            state.world_header.revision, rev2,
            "Failed save must not bump in-memory world revision"
        );
        assert_eq!(
            std::fs::read(&saved_path).expect("read wld after failed save"),
            wld_bytes_rev2,
            "On-disk .wld must remain completely unchanged when .htprog staging fails"
        );
        std::fs::remove_dir(&next_prog_slot).expect("remove colliding dir");

        // Reloading after forced failure recovers Rev 2 cleanly (temple unlocked + Stardust active + countdown 0)
        let load_from = |p: &std::path::Path| -> EngineState {
            let mut s = EngineState::new(100, 100);
            s.profiles = frontend::ProfileStore::new(root.clone());
            let w = WorldStorage::load_full_from_file(p).expect("load saved world");
            s.original_world_path = None;
            s.save_world_path = p.to_string_lossy().into_owned();
            s.install_loaded_world(w, p.to_string_lossy().into_owned());
            s
        };
        let after_fail = load_from(&saved_path);
        assert_eq!(after_fail.world_header.revision, rev2);
        assert!(after_fail.temple_door_unlocked);
        assert!(after_fail.world_header.lunar_apocalypse_is_up);
        assert!(after_fail.world_header.tower_active_stardust);
        assert!(!after_fail.world_header.tower_active_nebula);
        assert_eq!(after_fail.moon_lord_countdown_ticks, 0);

        // --- TEST B: Interruption AFTER staging Rev 3 .htprog BEFORE .wld swap ---
        let mut interrupted_header = after_fail.world_header.clone();
        interrupted_header.revision = rev2 + 1;
        crate::world_progress_save::stage_for_revision(
            &saved_path,
            &interrupted_header,
            crate::world_progress_save::WorldProgressRecord {
                temple_door_unlocked: false,
                moon_lord_countdown_ticks: 1234,
            },
        )
        .expect("stage interrupted rev3 sidecar");
        // Live .wld is still Rev 2: reload must ignore uncommitted Rev 3 sidecar and recover Rev 2!
        let after_interrupt = load_from(&saved_path);
        assert_eq!(after_interrupt.world_header.revision, rev2);
        assert!(after_interrupt.temple_door_unlocked);
        assert_eq!(after_interrupt.moon_lord_countdown_ticks, 0);
        assert!(after_interrupt.world_header.tower_active_stardust);

        // --- TEST C: Save #3 (Rev 3: final pillar cleared + countdown=3600) then recover .wld.bak (Rev 2)! ---
        state.temple_door_unlocked = true;
        state.world_header.downed_tower_stardust = true;
        state.world_header.tower_active_stardust = false;
        state.world_header.lunar_apocalypse_is_up = false;
        state.moon_lord_countdown_ticks = 3600;
        state.save_progress().expect("Save #3 (Rev 3)");
        let rev3 = state.world_header.revision;
        assert_eq!(rev3, rev2 + 1);
        state.release_world_session_lock();

        // Confirm Rev 3 loads cleanly with temple unlock + countdown=3600 + lunar event complete
        let loaded_rev3 = load_from(&saved_path);
        assert_eq!(loaded_rev3.world_header.revision, rev3);
        assert!(loaded_rev3.temple_door_unlocked);
        assert!(!loaded_rev3.world_header.lunar_apocalypse_is_up);
        assert_eq!(loaded_rev3.moon_lord_countdown_ticks, 3600);

        // Recover .wld from .wld.bak (Rev 2) -> coupled .wld + .htprog for Rev 2 MUST match!
        let bak_path = saved_path.with_extension("wld.bak");
        assert!(bak_path.is_file(), ".wld.bak must exist after Save #3");
        std::fs::copy(&bak_path, &saved_path).expect("restore .wld from .wld.bak");

        let recovered_rev2 = load_from(&saved_path);
        assert_eq!(recovered_rev2.world_header.revision, rev2);
        assert!(
            recovered_rev2.temple_door_unlocked,
            "Temple door unlock must survive .wld.bak recovery"
        );
        assert_eq!(
            recovered_rev2.moon_lord_countdown_ticks, 0,
            "Recovered Rev 2 backup must restore Rev 2 countdown (0), not Rev 3 countdown (3600)"
        );
        assert!(recovered_rev2.world_header.lunar_apocalypse_is_up);
        assert!(recovered_rev2.world_header.tower_active_stardust);
        assert!(!recovered_rev2.world_header.tower_active_nebula);
        let restored_pillars: Vec<i32> = recovered_rev2
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 422 | 493 | 507 | 517))
            .map(|n| n.npc_type.0)
            .collect();
        assert_eq!(
            restored_pillars,
            vec![493],
            "Recovered Rev 2 backup must restore only the remaining Stardust Pillar (493)"
        );
    }

    #[test]
    fn moon_lord_countdown_recovers_when_expiring_during_player_knockout() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "MoonLordKnockoutRecoverySeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("KnockoutHero");
        state.world_header.downed_boss_3 = true;
        state.world_header.hard_mode = true;
        state.world_header.downed_golem_boss = true;
        state.world_header.downed_cultist = true;
        state.world_header.lunar_apocalypse_is_up = false;

        let spawn_stand = state.world_header.spawn_tile;
        prepare_safe_stand(&mut state, spawn_stand);
        let mut harness = TrialHarness::new();

        // Simulate final pillar cleared with 10 ticks left on Moon Lord countdown,
        // and player knocked out with 60 ticks remaining on respawn timer!
        state.moon_lord_countdown_ticks = 10;
        state.player.hp = 0;
        state.local_respawn_ticks = 60;

        // Step 30 ticks (well past the original 10-tick countdown while player is still knocked out!)
        for _ in 0..30 {
            harness.step(&mut state, &PlayerInput::idle());
        }
        assert_eq!(state.player.hp, 0, "Player should still be knocked out");
        assert!(
            !state
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type.0 == 398),
            "Moon Lord must NOT spawn on top of a knocked-out player"
        );
        assert_eq!(
            state.moon_lord_countdown_ticks, 1,
            "Countdown expiring during knockout must hold at 1 tick rather than vanishing into a softlock"
        );

        // Save BOTH player and world while countdown is deferred at 1 tick!
        let saved_world = state.save_checkpoint().expect("save while knocked out");
        let saved_player = state.active_player_path.clone().expect("saved player path");
        state.release_world_session_lock();

        // Reload into a fresh EngineState via authoritative locked load, resuming the knocked-out state!
        let mut reloaded = EngineState::new(100, 100);
        reloaded.profiles = frontend::ProfileStore::new(root.clone());
        let loaded = reloaded
            .load_owned_world_locked(std::path::Path::new(&saved_world))
            .expect("locked reload");
        reloaded.original_world_path = None;
        reloaded.save_world_path = saved_world.clone();
        let reloaded_player = terraria_player::save::PlayerSaveData::load_from_file(&saved_player)
            .expect("reload player");
        reloaded.player = reloaded_player.clone().into_state_and_inventory().0;
        reloaded.active_player_path = Some(saved_player.clone());
        reloaded.player_template = Some(reloaded_player);
        reloaded.install_loaded_world(loaded, saved_world.clone());
        assert_eq!(
            reloaded.moon_lord_countdown_ticks, 1,
            "Deferred Moon Lord countdown must survive save/reload"
        );

        // Resume the RELOADED world still knocked out for 20 ticks, then let player recover!
        reloaded.player.hp = 0;
        reloaded.local_respawn_ticks = 20;
        for _ in 0..10 {
            harness.step(&mut reloaded, &PlayerInput::idle());
        }
        assert_eq!(reloaded.player.hp, 0);
        assert_eq!(reloaded.moon_lord_countdown_ticks, 1);
        assert_eq!(
            reloaded
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 398)
                .count(),
            0,
            "Reloaded world must still defer Moon Lord until player recovers"
        );

        for _ in 0..40 {
            harness.step(&mut reloaded, &PlayerInput::idle());
            if reloaded
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type.0 == 398)
            {
                break;
            }
        }
        assert!(
            reloaded.player.hp > 0,
            "Player must recover from knockout in the reloaded world"
        );
        assert_eq!(reloaded.moon_lord_countdown_ticks, 0);
        assert_eq!(
            reloaded
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 398)
                .count(),
            1,
            "Exactly one Moon Lord must spawn once the knocked-out player respawns in the reloaded world"
        );

        // Save mid-fight while Moon Lord is alive and verify next reopen has the intended retry state!
        let mid_fight_world = reloaded
            .save_checkpoint()
            .expect("save mid-fight while Moon Lord is alive");
        reloaded.release_world_session_lock();

        let mut mid_fight_reopen = EngineState::new(100, 100);
        mid_fight_reopen.profiles = frontend::ProfileStore::new(root.clone());
        let mid_loaded = mid_fight_reopen
            .load_owned_world_locked(std::path::Path::new(&mid_fight_world))
            .expect("locked reload mid-fight");
        mid_fight_reopen.original_world_path = None;
        mid_fight_reopen.save_world_path = mid_fight_world.clone();
        mid_fight_reopen.install_loaded_world(mid_loaded, mid_fight_world.clone());
        assert!(!mid_fight_reopen.world_header.downed_moonlord);
        assert_eq!(mid_fight_reopen.moon_lord_countdown_ticks, 0);
        assert_eq!(
            mid_fight_reopen
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 398)
                .count(),
            0
        );
        assert!(
            mid_fight_reopen.can_trigger_dungeon_cultist(),
            "Reopening after an interrupted Moon Lord encounter must expose the normal retry route"
        );
        mid_fight_reopen.release_world_session_lock();

        // Complete Moon Lord defeat in the resumed reloaded session and verify victory persists!
        for npc in &mut reloaded.entities.npcs {
            if npc.active && npc.npc_type.0 == 398 {
                npc.hp = 0;
            }
        }
        for _ in 0..5 {
            harness.step(&mut reloaded, &PlayerInput::idle());
        }
        assert!(
            reloaded.world_header.downed_moonlord,
            "Defeating Moon Lord must set downed_moonlord = true"
        );
        let victory_world = reloaded
            .save_checkpoint()
            .expect("save post-Moon-Lord victory");
        reloaded.release_world_session_lock();

        let mut post_victory = EngineState::new(100, 100);
        post_victory.profiles = frontend::ProfileStore::new(root);
        let victory_loaded = post_victory
            .load_owned_world_locked(std::path::Path::new(&victory_world))
            .expect("locked reload post-victory");
        post_victory.original_world_path = None;
        post_victory.save_world_path = victory_world.clone();
        post_victory.install_loaded_world(victory_loaded, victory_world);
        assert!(
            post_victory.world_header.downed_moonlord,
            "Moon Lord victory must persist across save/reopen"
        );
        assert!(
            !post_victory.can_trigger_dungeon_cultist(),
            "Already-completed Moon Lord world must not auto-restart Dungeon Cultist retry"
        );
    }

    #[test]
    fn checkpoint_save_exit_and_f5_failures_preserve_temple_key_retry_and_backup_consistency() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "CheckpointCouplingSeed2026",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("TempleKeyHero");
        state.world_header.hard_mode = true;
        state.world_header.downed_plant_boss = true;
        state.player.inventory.slots[3] = Item::new(boss_triggers::ITEM_TEMPLE_KEY, 1);

        // Save baseline Checkpoint #1 (Rev 1): player holds Temple Key (1141), temple door is locked.
        let world_path_str = state.save_checkpoint().expect("baseline checkpoint Rev 1");
        assert!(
            state.world_session_lock.is_some(),
            "Saving a brand-new owned world must retain its exclusive WorldSessionLock while active"
        );
        let world_path = std::path::PathBuf::from(&world_path_str);
        let player_path = state
            .active_player_path
            .clone()
            .expect("baseline player path");
        let rev1 = state.world_header.revision;
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            1
        );
        assert!(!state.temple_door_unlocked);

        // Unlock the Jungle Temple Lihzahrd Door (spends Temple Key 1141, opens door, sets temple_door_unlocked).
        let door_pos = find_tile_matching(&state.world, boss_triggers::is_lihzahrd_door_tile)
            .expect("generated world must have a Lihzahrd Temple Door");
        // Clear any stray wall/solid obstructions adjacent to the door so opening succeeds cleanly.
        for dx in [-1, 1] {
            for dy in -2..=2 {
                let adj = TilePos::new(door_pos.x + dx, door_pos.y + dy);
                if let Some(mut t) = state.world.get_tile(adj) {
                    if t.is_active() {
                        t.set_active(false);
                        state.world.set_tile(adj, t);
                    }
                }
            }
        }
        assert!(
            state.try_open_or_unlock_door(door_pos, 1),
            "Temple Key must unlock and open Lihzahrd Door"
        );
        assert!(state.temple_door_unlocked);
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            0,
            "Temple Key must be consumed in memory upon unlocking door"
        );

        // --- TEST A: Force .htprog write failure during player-facing Save & Exit ---
        let colliding_prog = crate::world_progress_save::record_path(&world_path, rev1 + 1);
        std::fs::create_dir_all(&colliding_prog)
            .expect("create colliding dir at next .htprog slot");

        let mut menu = terraria_core::menu_ui::MenuState {
            players: state.profiles.read_players().0,
            worlds: state.worlds_for_menu().0,
            in_game: true,
            ..Default::default()
        };
        menu.navigate_to(terraria_core::menu_ui::MenuScreen::PauseMenu);
        let mut show_menu = true;

        assert!(
            !crate::apply_menu_action(
                &mut state,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
            ),
            "Failed Save & Exit must not quit the application"
        );
        assert!(show_menu, "Failed Save & Exit must keep pause menu visible");
        assert!(
            menu.in_game,
            "Failed Save & Exit must keep the session open for retry"
        );
        assert_eq!(
            menu.screen,
            terraria_core::menu_ui::MenuScreen::PauseMenu,
            "Failed Save & Exit must remain on PauseMenu"
        );
        assert!(
            !menu.status_message.is_empty(),
            "Failed Save & Exit must show an actionable error message"
        );
        assert_eq!(
            state.world_header.revision, rev1,
            "Failed Save & Exit must not advance world revision"
        );

        // Simulate closing the process and reopening BOTH player and world from disk:
        // On-disk player MUST still hold Temple Key (1141) and on-disk world MUST still be Rev 1 (locked)!
        let disk_player_after_fail =
            terraria_player::save::PlayerSaveData::load_from_file(&player_path)
                .expect("read on-disk player after failed Save & Exit");
        let (reopened_player_fail, _) = disk_player_after_fail.into_state_and_inventory();
        assert_eq!(
            reopened_player_fail
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            1,
            "Failed world/.htprog save MUST preserve Temple Key (1141) on disk so access is never lost"
        );
        let disk_world_after_fail =
            WorldStorage::load_full_from_file(&world_path).expect("read on-disk world");
        assert_eq!(disk_world_after_fail.header.revision, rev1);
        let mut check_fail = EngineState::new(100, 100);
        check_fail.profiles = frontend::ProfileStore::new(root.clone());
        check_fail.install_loaded_world(disk_world_after_fail, world_path_str.clone());
        assert!(
            !check_fail.temple_door_unlocked,
            "On-disk world must remain at Rev 1 locked state after failed Save & Exit"
        );

        // --- TEST B: Remove failure condition and retry Save & Exit in the still-open session ---
        std::fs::remove_dir(&colliding_prog).expect("remove colliding .htprog dir");
        assert!(!crate::apply_menu_action(
            &mut state,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
        ));
        assert!(!menu.in_game, "Retry Save & Exit must exit to Main Menu");
        assert_eq!(menu.screen, terraria_core::menu_ui::MenuScreen::MainMenu);
        assert!(
            state.world_session_lock.is_none(),
            "Successful Save & Exit must release world session lock"
        );
        let rev2 = state.world_header.revision;
        assert_eq!(rev2, rev1 + 1);

        // --- TEST C: Reopen via EnterSinglePlayer and force player-file failure through F5 quick_save ---
        let mut reopened = EngineState::new(100, 100);
        reopened.profiles = frontend::ProfileStore::new(root.clone());
        let mut menu2 = terraria_core::menu_ui::MenuState {
            players: reopened.profiles.read_players().0,
            worlds: reopened.worlds_for_menu().0,
            ..Default::default()
        };
        let mut show_menu2 = true;
        let w_idx = menu2
            .worlds
            .iter()
            .position(|w| w.path.as_deref() == Some(world_path_str.as_str()))
            .expect("saved world in menu");
        assert!(!crate::apply_menu_action(
            &mut reopened,
            &mut menu2,
            &mut show_menu2,
            terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                player_idx: 0,
                world_idx: w_idx,
            },
        ));
        assert!(!show_menu2);
        assert!(reopened.temple_door_unlocked);
        assert_eq!(
            reopened
                .player
                .inventory
                .count_item(boss_triggers::ITEM_TEMPLE_KEY),
            0
        );
        assert_eq!(reopened.world_header.revision, rev2);

        // Mutate both player (add reward item) and world (mark Golem defeated), then block .plr.bak!
        reopened.player.inventory.slots[4] = Item::new(boss_triggers::ITEM_LIHZAHRD_POWER_CELL, 1);
        reopened.world_header.downed_golem_boss = true;
        let wld_bytes_rev2 = std::fs::read(&world_path).expect("read rev2 wld bytes");
        let plr_bak_path = player_path.with_extension("bak");
        let saved_plr_bak_bytes = std::fs::read(&plr_bak_path).expect("read rev1 player .bak");
        std::fs::remove_file(&plr_bak_path).expect("remove existing player .bak");
        std::fs::create_dir_all(&plr_bak_path).expect("block player .bak with colliding directory");

        let f5_err = reopened.quick_save();
        assert!(
            f5_err.is_err(),
            "F5 quick_save MUST fail when player file cannot be safely written"
        );
        assert_eq!(
            reopened.world_header.revision, rev2,
            "Failed F5 player write must NOT advance world revision"
        );
        assert_eq!(
            std::fs::read(&world_path).expect("read wld after failed F5"),
            wld_bytes_rev2,
            "Failed F5 player write must NEVER commit an incompatible world snapshot to disk"
        );

        // Remove colliding .plr.bak directory and retry F5 quick_save -> commits Rev 3 cleanly!
        std::fs::remove_dir(&plr_bak_path).expect("remove colliding plr.bak dir");
        let f5_ok = reopened.quick_save().expect("retry F5 quick_save");
        assert_eq!(f5_ok.as_deref(), Some(world_path_str.as_str()));
        let rev3 = reopened.world_header.revision;
        assert_eq!(rev3, rev2 + 1);
        reopened.release_world_session_lock();

        // --- TEST D: Matching backup recovery (.wld.bak + .plr.bak) yields consistent Rev 2 (and Rev 1) ---
        // Restoring Rev 2 backup pair (world .wld.bak = Rev 2 unlocked, player .plr.bak = Rev 2 0 keys, 0 extra cell):
        let wld_bak_path = world_path.with_extension("wld.bak");
        assert!(wld_bak_path.is_file());
        assert!(plr_bak_path.is_file());
        std::fs::copy(&wld_bak_path, &world_path).expect("restore rev2 .wld.bak");
        std::fs::copy(&plr_bak_path, &player_path).expect("restore rev2 .plr.bak");

        let mut recovered_rev2 = EngineState::new(100, 100);
        recovered_rev2.profiles = frontend::ProfileStore::new(root.clone());
        let w2 = recovered_rev2
            .load_owned_world_locked(&world_path)
            .expect("load restored rev2");
        recovered_rev2.install_loaded_world(w2, world_path_str.clone());
        let p2 = terraria_player::save::PlayerSaveData::load_from_file(&player_path)
            .expect("load restored rev2 player")
            .into_state_and_inventory()
            .0;
        assert_eq!(recovered_rev2.world_header.revision, rev2);
        assert!(recovered_rev2.temple_door_unlocked);
        assert!(!recovered_rev2.world_header.downed_golem_boss);
        assert_eq!(p2.inventory.count_item(boss_triggers::ITEM_TEMPLE_KEY), 0);
        assert_eq!(
            p2.inventory
                .count_item(boss_triggers::ITEM_LIHZAHRD_POWER_CELL),
            0,
            "Restoring Rev 2 backup pair must not duplicate Rev 3 reward items"
        );
        recovered_rev2.release_world_session_lock();

        // Verify saved Rev 1 player backup still holds exact 1 Temple Key (no key loss or duplication).
        let rev1_player_path = dir.path().join("rev1_check.plr");
        std::fs::write(&rev1_player_path, saved_plr_bak_bytes).expect("write rev1 backup copy");
        let p1 = terraria_player::save::PlayerSaveData::load_from_file(&rev1_player_path)
            .expect("parse rev1 plr backup")
            .into_state_and_inventory()
            .0;
        assert_eq!(
            p1.inventory.count_item(boss_triggers::ITEM_TEMPLE_KEY),
            1,
            "Rev 1 player backup retains the unspent Temple Key cleanly"
        );
    }

    #[test]
    fn owned_world_loads_authoritative_revision_under_session_lock_across_processes() {
        // Child-process branch for real two-process exclusive lock + revision handoff verification.
        if let Ok(child_world_str) = std::env::var("HORIZON_T_LOCK_CHILD_WORLD") {
            let root = std::path::PathBuf::from(
                std::env::var("HORIZON_T_LOCK_CHILD_ROOT").expect("child root env"),
            );
            let ready_flag = std::path::PathBuf::from(
                std::env::var("HORIZON_T_LOCK_CHILD_READY").expect("child ready env"),
            );
            let go_flag = std::path::PathBuf::from(
                std::env::var("HORIZON_T_LOCK_CHILD_GO").expect("child go env"),
            );
            let world_path = std::path::PathBuf::from(&child_world_str);

            let mut child_state = EngineState::new(100, 100);
            child_state.profiles = frontend::ProfileStore::new(root);
            let loaded = child_state
                .load_owned_world_locked(&world_path)
                .expect("child acquires exclusive lock and reads Rev 1");
            child_state.original_world_path = None;
            child_state.save_world_path = child_world_str.clone();
            child_state.install_loaded_world(loaded, child_world_str);

            std::fs::write(&ready_flag, b"READY").expect("child signals READY");
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            while !go_flag.exists() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "child timed out waiting for GO signal"
                );
                std::thread::sleep(std::time::Duration::from_millis(20));
            }

            // Commit authoritative Rev 2 under lock, then release lock and exit.
            child_state.world_header.downed_golem_boss = true;
            child_state.temple_door_unlocked = true;
            child_state
                .save_progress()
                .expect("child writes authoritative Rev 2 before releasing lock");
            child_state.release_world_session_lock();
            return;
        }

        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 320,
                height: 240,
            },
            "LockedAuthoritativeSeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut setup = EngineState::new(120, 80);
        setup.profiles = frontend::ProfileStore::new(root.clone());
        setup.install_generated_world(generated);
        setup.world_header.world_name = "AuthLockWorld".into();
        setup.original_world_path = None;
        setup.use_owned_destination(setup.world_header.unique_id);
        setup.reset_new_character("LockHero");
        let world_path_str = setup.save_checkpoint().expect("save initial Rev 1");
        let rev1 = setup.world_header.revision;
        setup.release_world_session_lock();

        // Spawn real second OS process holding the exclusive session lock on world_path_str.
        let ready_flag = dir.path().join("child.ready");
        let go_flag = dir.path().join("child.go");
        let exe = std::env::current_exe().expect("current test binary");
        let mut child = std::process::Command::new(exe)
            .arg("--exact")
            .arg("m14_m15_acceptance::tests::owned_world_loads_authoritative_revision_under_session_lock_across_processes")
            .arg("--nocapture")
            .env("HORIZON_T_LOCK_CHILD_WORLD", &world_path_str)
            .env("HORIZON_T_LOCK_CHILD_ROOT", &root)
            .env("HORIZON_T_LOCK_CHILD_READY", &ready_flag)
            .env("HORIZON_T_LOCK_CHILD_GO", &go_flag)
            .spawn()
            .expect("spawn lock-holder child process");

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !ready_flag.exists() {
            assert!(
                std::time::Instant::now() < deadline,
                "parent timed out waiting for child READY"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        // 1. While child holds the exclusive lock, Single Player, Host Existing, and direct locked load MUST reject cleanly!
        let mut reader = EngineState::new(100, 100);
        reader.profiles = frontend::ProfileStore::new(root.clone());
        let mut menu = terraria_core::menu_ui::MenuState {
            players: reader.profiles.read_players().0,
            worlds: reader.worlds_for_menu().0,
            ..Default::default()
        };
        let w_idx = menu
            .worlds
            .iter()
            .position(|w| w.path.as_deref() == Some(world_path_str.as_str()))
            .expect("AuthLockWorld in menu");
        let mut show_menu = true;

        assert!(!crate::apply_menu_action(
            &mut reader,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                player_idx: 0,
                world_idx: w_idx,
            },
        ));
        assert!(show_menu, "Locked world must reject Single Player entry");
        assert!(
            menu.status_message.to_lowercase().contains("open")
                || menu.status_message.to_lowercase().contains("lock"),
            "Expected clear already-open/lock rejection, got: {}",
            menu.status_message
        );

        assert!(!crate::apply_menu_action(
            &mut reader,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::HostMultiplayer {
                bind_addr: "127.0.0.1:0".into(),
                password: String::new(),
                world_idx: Some(w_idx),
            },
        ));
        assert!(show_menu, "Locked world must reject Host Existing entry");
        assert!(reader.net_server.is_none());

        assert!(
            reader
                .load_owned_world_locked(std::path::Path::new(&world_path_str))
                .is_err(),
            "Direct locked load must reject while another process owns the lock"
        );

        // 2. Tell child to commit Rev 2 and release its lock, then wait for child exit.
        std::fs::write(&go_flag, b"GO").expect("signal child GO");
        let status = child.wait().expect("wait for child");
        assert!(status.success(), "child process exited with {status:?}");

        // 3. Reopen via EnterSinglePlayer: MUST acquire lock first and observe authoritative Rev 2!
        assert!(!crate::apply_menu_action(
            &mut reader,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                player_idx: 0,
                world_idx: w_idx,
            },
        ));
        assert!(!show_menu, "Unlocked world must open cleanly after close");
        assert!(reader.world_session_lock.is_some());
        assert_eq!(
            reader.world_header.revision,
            rev1 + 1,
            "Later session must read authoritative Rev 2 committed by previous owner"
        );
        assert!(reader.world_header.downed_golem_boss);
        assert!(reader.temple_door_unlocked);
        reader.release_world_session_lock();

        // 4. Corrupt candidate world fails cleanly, drops its lock, and keeps healthy candidate selectable!
        let corrupt_path = root.join("worlds").join("corrupt_candidate.wld");
        std::fs::write(&corrupt_path, b"NOT_A_VALID_WLD_FILE").expect("write corrupt wld");
        let corrupt_str = corrupt_path.to_string_lossy().into_owned();
        menu.worlds.push(terraria_core::menu_ui::WorldMenuEntry {
            name: "CorruptCandidate".into(),
            size_label: "Small".into(),
            difficulty_label: "Classic".into(),
            evil_label: "Corruption".into(),
            path: Some(corrupt_str),
            is_protected: false,
        });
        let corrupt_idx = menu.worlds.len() - 1;
        show_menu = true;
        assert!(!crate::apply_menu_action(
            &mut reader,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                player_idx: 0,
                world_idx: corrupt_idx,
            },
        ));
        assert!(show_menu, "Corrupt candidate must keep menu open");
        assert!(
            reader.world_session_lock.is_none(),
            "Failed read must immediately drop acquired lock"
        );
        assert!(
            menu.status_message.starts_with("Cannot start game:"),
            "Expected clear failure message, got: {}",
            menu.status_message
        );

        // Immediately selecting healthy AuthLockWorld still succeeds via HostMultiplayer!
        assert!(!crate::apply_menu_action(
            &mut reader,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::HostMultiplayer {
                bind_addr: "127.0.0.1:0".into(),
                password: String::new(),
                world_idx: Some(w_idx),
            },
        ));
        assert!(!show_menu);
        assert!(reader.net_server.is_some());
        assert_eq!(reader.world_header.revision, rev1 + 1);
        reader.end_multiplayer();
        reader.release_world_session_lock();

        // 5. Protected read-only world opens without acquiring a lock on or modifying the protected file.
        let protected_path = dir.path().join("protected_ref.wld");
        std::fs::copy(&world_path_str, &protected_path).expect("copy protected reference world");
        let protected_before = std::fs::read(&protected_path).expect("read protected bytes");
        let protected_str = protected_path.to_string_lossy().into_owned();
        menu.worlds.push(terraria_core::menu_ui::WorldMenuEntry {
            name: "ProtectedRef".into(),
            size_label: "Small".into(),
            difficulty_label: "Classic".into(),
            evil_label: "Corruption".into(),
            path: Some(protected_str.clone()),
            is_protected: true,
        });
        let prot_idx = menu.worlds.len() - 1;
        show_menu = true;
        assert!(!crate::apply_menu_action(
            &mut reader,
            &mut menu,
            &mut show_menu,
            terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                player_idx: 0,
                world_idx: prot_idx,
            },
        ));
        assert!(!show_menu);
        assert!(reader.world_session_lock.is_none());
        assert_eq!(
            reader.original_world_path.as_deref(),
            Some(protected_str.as_str())
        );
        assert_ne!(reader.save_world_path, protected_str);
        assert_eq!(
            std::fs::read(&protected_path).expect("read protected bytes after open"),
            protected_before
        );
    }

    #[test]
    fn interrupted_moon_lord_and_upgraded_legacy_worlds_recover_without_spare_sigil_or_duplicate_rewards(
    ) {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("owned");

        let cfg = WorldGenConfig::from_seed_str(
            WorldSize::Custom {
                width: 640,
                height: 640,
            },
            "InterruptedMoonLordLegacySeed",
            false,
            WorldDifficulty::Classic,
        );
        let generated = generate_world(cfg);
        let mut state = EngineState::new(320, 120);
        state.profiles = frontend::ProfileStore::new(root.clone());
        state.install_generated_world(generated);
        state.original_world_path = None;
        state.use_owned_destination(state.world_header.unique_id);
        state.reset_new_character("LunarRetryHero");
        state.world_header.downed_boss_3 = true;
        state.world_header.hard_mode = true;
        state.world_header.downed_plant_boss = true;
        state.world_header.downed_golem_boss = true;
        let mut harness = TrialHarness::new();

        // Place an Ancient Manipulator (Tile 412) in the world (and verify zero Celestial Sigil in inventory).
        let spawn_stand = state.world_header.spawn_tile;
        prepare_safe_stand(&mut state, spawn_stand);
        terraria_world::interaction::TileInteractionManager::place_tile(
            &state.world,
            TilePos::new(spawn_stand.x + 2, spawn_stand.y - 1),
            TileId::new(412),
        );
        assert!(state.has_ancient_manipulator_anywhere());
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_CELESTIAL_SIGIL),
            0
        );

        let approach_dungeon = |st: &mut EngineState, h: &mut TrialHarness| {
            let dungeon_stand = TilePos::new(st.world_header.dungeon_x, st.world_header.dungeon_y);
            prepare_safe_stand(st, dungeon_stand);
            for _ in 0..10 {
                h.step(st, &PlayerInput::idle());
                if st
                    .entities
                    .npcs
                    .iter()
                    .any(|n| n.active && n.npc_type.0 == 439)
                {
                    break;
                }
            }
        };

        // --- PART A: Trigger Cultist -> 4 Pillars -> Moon Lord -> Save & Reload MID-FIGHT -> Normal Retry ---
        approach_dungeon(&mut state, &mut harness);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 439)
                .count(),
            1,
            "Approaching Dungeon post-Golem must spawn exactly 1 Lunatic Cultist"
        );
        // Defeat Lunatic Cultist -> starts Lunar Event without duplicating placed Ancient Manipulator!
        for npc in &mut state.entities.npcs {
            if npc.active && npc.npc_type.0 == 439 {
                npc.hp = 0;
            }
        }
        for _ in 0..5 {
            harness.step(&mut state, &PlayerInput::idle());
        }
        assert!(state.world_header.downed_cultist);
        assert!(state.world_header.lunar_apocalypse_is_up);
        assert_eq!(
            state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            0,
            "Cultist defeat must not grant duplicate Ancient Manipulator when Tile 412 is already placed"
        );
        assert!(
            !state
                .entities
                .items
                .iter()
                .any(|d| d.active && d.item.id == boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            "Cultist defeat must not drop duplicate Ancient Manipulator when Tile 412 is already placed"
        );

        // Defeat all 4 Celestial Pillars -> advance countdown to 1 -> spawn Moon Lord (countdown hits 0).
        for npc in &mut state.entities.npcs {
            if npc.active && matches!(npc.npc_type.0, 422 | 493 | 507 | 517) {
                npc.hp = 0;
            }
        }
        for _ in 0..5 {
            harness.step(&mut state, &PlayerInput::idle());
        }
        assert!(!state.world_header.lunar_apocalypse_is_up);
        assert!(state.moon_lord_countdown_ticks > 0);
        state.moon_lord_countdown_ticks = 1;
        harness.step(&mut state, &PlayerInput::idle());
        assert_eq!(state.moon_lord_countdown_ticks, 0);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 398)
                .count(),
            1,
            "Moon Lord Core must spawn when countdown reaches 0"
        );

        // Save mid-fight and reload into a fresh session (still zero Celestial Sigil!).
        let mid_path = state.save_checkpoint().expect("save mid-fight");
        state.release_world_session_lock();

        let mut retry_state = EngineState::new(100, 100);
        retry_state.profiles = frontend::ProfileStore::new(root.clone());
        let loaded = retry_state
            .load_owned_world_locked(std::path::Path::new(&mid_path))
            .expect("locked reload after mid-fight save");
        retry_state.original_world_path = None;
        retry_state.save_world_path = mid_path.clone();
        retry_state.reset_new_character("LunarRetryHero");
        retry_state.install_loaded_world(loaded, mid_path.clone());
        assert!(!retry_state.world_header.downed_moonlord);
        assert!(!retry_state.world_header.lunar_apocalypse_is_up);
        assert_eq!(retry_state.moon_lord_countdown_ticks, 0);
        assert_eq!(
            retry_state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_CELESTIAL_SIGIL),
            0
        );
        assert!(
            retry_state.can_trigger_dungeon_cultist(),
            "Interrupted Moon Lord world must offer normal Dungeon Cultist retry without spare Celestial Sigil"
        );

        // Walk to Dungeon -> normal Cultist retry awakens -> defeat Cultist -> exactly 4 pillars, 0 duplicate rewards!
        approach_dungeon(&mut retry_state, &mut harness);
        assert_eq!(
            retry_state
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 439)
                .count(),
            1
        );
        for npc in &mut retry_state.entities.npcs {
            if npc.active && npc.npc_type.0 == 439 {
                npc.hp = 0;
            }
        }
        for _ in 0..5 {
            harness.step(&mut retry_state, &PlayerInput::idle());
        }
        assert!(retry_state.world_header.lunar_apocalypse_is_up);
        for pillar_id in [422, 493, 507, 517] {
            assert_eq!(
                retry_state
                    .entities
                    .npcs
                    .iter()
                    .filter(|n| n.active && n.npc_type.0 == pillar_id)
                    .count(),
                1,
                "Retry Lunar Event must spawn exactly 1 of pillar {pillar_id}"
            );
        }
        assert_eq!(
            retry_state
                .player
                .inventory
                .count_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            0,
            "Retry Cultist defeat must never grant repeat Ancient Manipulator"
        );
        assert!(
            !retry_state
                .entities
                .items
                .iter()
                .any(|d| d.active && d.item.id == boss_triggers::ITEM_ANCIENT_MANIPULATOR),
            "Retry Cultist defeat must never drop repeat Ancient Manipulator"
        );
        assert!(!retry_state.world_header.downed_moonlord);

        // --- PART B: Player knockout during Moon Lord retreats boss cleanly without false victory ---
        for npc in &mut retry_state.entities.npcs {
            if npc.active && matches!(npc.npc_type.0, 422 | 493 | 507 | 517) {
                npc.hp = 0;
            }
        }
        for _ in 0..5 {
            harness.step(&mut retry_state, &PlayerInput::idle());
        }
        retry_state.moon_lord_countdown_ticks = 1;
        harness.step(&mut retry_state, &PlayerInput::idle());
        assert_eq!(
            retry_state
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 398)
                .count(),
            1
        );
        // Knock out player -> Moon Lord departs with no false victory!
        retry_state.player.hp = 0;
        retry_state.local_respawn_ticks = 0;
        harness.step(&mut retry_state, &PlayerInput::idle());
        assert!(
            !retry_state
                .entities
                .npcs
                .iter()
                .any(|n| n.active && matches!(n.npc_type.0, 396..=399)),
            "Moon Lord must depart when player is knocked out"
        );
        assert!(
            !retry_state.world_header.downed_moonlord,
            "Moon Lord retreat after knockout must NEVER mark downed_moonlord = true"
        );
        // Respawn player and confirm normal Dungeon retry works again!
        retry_state.local_respawn_ticks = 1;
        for _ in 0..5 {
            harness.step(&mut retry_state, &PlayerInput::idle());
        }
        assert!(retry_state.player.hp > 0);
        assert!(retry_state.can_trigger_dungeon_cultist());
        approach_dungeon(&mut retry_state, &mut harness);
        assert_eq!(
            retry_state
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 439)
                .count(),
            1,
            "Normal Dungeon Cultist retry must work after knockout/retreat during Moon Lord"
        );
        retry_state.release_world_session_lock();

        // --- PART C: Upgraded legacy player worlds (no .htprog sidecar on disk) ---
        let remove_all_htprog = |wld: &std::path::Path| {
            for slot in 0u32..3 {
                let p = crate::world_progress_save::record_path(wld, slot);
                if p.exists() {
                    let _ = std::fs::remove_file(&p);
                }
            }
            let legacy = wld.with_extension("htprog");
            if legacy.exists() {
                let _ = std::fs::remove_file(&legacy);
            }
        };

        // C1: Legacy interrupted world (downed_golem=true, downed_cultist=true, downed_moonlord=false, no active towers, no .htprog)
        retry_state.world_header.downed_golem_boss = true;
        retry_state.world_header.downed_cultist = true;
        retry_state.world_header.downed_moonlord = false;
        retry_state.world_header.lunar_apocalypse_is_up = false;
        retry_state.world_header.tower_active_solar = false;
        retry_state.world_header.tower_active_vortex = false;
        retry_state.world_header.tower_active_nebula = false;
        retry_state.world_header.tower_active_stardust = false;
        retry_state.moon_lord_countdown_ticks = 0;
        let legacy_path_str = retry_state.save_progress().expect("save legacy world");
        let legacy_path = std::path::PathBuf::from(&legacy_path_str);
        retry_state.release_world_session_lock();
        remove_all_htprog(&legacy_path);

        let mut legacy_loaded = EngineState::new(100, 100);
        legacy_loaded.profiles = frontend::ProfileStore::new(root.clone());
        let w_legacy = legacy_loaded
            .load_owned_world_locked(&legacy_path)
            .expect("load legacy interrupted world");
        legacy_loaded.original_world_path = None;
        legacy_loaded.save_world_path = legacy_path_str.clone();
        legacy_loaded.reset_new_character("LegacyHero");
        let items_before: i32 = legacy_loaded
            .player
            .inventory
            .slots
            .iter()
            .map(|s| s.stack)
            .sum();
        legacy_loaded.install_loaded_world(w_legacy, legacy_path_str.clone());
        let items_after: i32 = legacy_loaded
            .player
            .inventory
            .slots
            .iter()
            .map(|s| s.stack)
            .sum();
        assert_eq!(
            items_after, items_before,
            "Upgraded legacy world load must NEVER grant items"
        );
        assert!(
            !legacy_loaded.world_header.downed_moonlord,
            "Upgraded legacy world load must NEVER grant false victory"
        );
        assert_eq!(
            legacy_loaded
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && matches!(n.npc_type.0, 422 | 493 | 507 | 517))
                .count(),
            0,
            "Upgraded legacy world without active lunar flags must NEVER auto-spawn duplicate pillars"
        );
        assert!(legacy_loaded.can_trigger_dungeon_cultist());
        approach_dungeon(&mut legacy_loaded, &mut harness);
        assert_eq!(
            legacy_loaded
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 439)
                .count(),
            1,
            "Upgraded legacy interrupted world must allow ordinary Dungeon Cultist recovery"
        );
        legacy_loaded.release_world_session_lock();

        // C2: Legacy already-completed world (downed_moonlord=true, no .htprog) must NOT restart Cultist!
        legacy_loaded.world_header.downed_moonlord = true;
        legacy_loaded.world_header.lunar_apocalypse_is_up = false;
        let completed_path_str = legacy_loaded
            .save_progress()
            .expect("save completed legacy world");
        let completed_path = std::path::PathBuf::from(&completed_path_str);
        legacy_loaded.release_world_session_lock();
        remove_all_htprog(&completed_path);

        let mut completed_check = EngineState::new(100, 100);
        completed_check.profiles = frontend::ProfileStore::new(root.clone());
        let w_done = completed_check
            .load_owned_world_locked(&completed_path)
            .expect("load completed legacy world");
        completed_check.install_loaded_world(w_done, completed_path_str);
        assert!(completed_check.world_header.downed_moonlord);
        assert!(!completed_check.can_trigger_dungeon_cultist());
        approach_dungeon(&mut completed_check, &mut harness);
        assert_eq!(
            completed_check
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 439)
                .count(),
            0,
            "Already-completed legacy world must never auto-restart Cultist at Dungeon"
        );
        completed_check.release_world_session_lock();

        // C3: Legacy active tower save (lunar_apocalypse_is_up=true, only Stardust active, no .htprog)
        // must restore ONLY Stardust and NEVER spawn Cultist or duplicate pillars!
        legacy_loaded.world_header.downed_moonlord = false;
        legacy_loaded.world_header.lunar_apocalypse_is_up = true;
        legacy_loaded.world_header.tower_active_solar = false;
        legacy_loaded.world_header.tower_active_vortex = false;
        legacy_loaded.world_header.tower_active_nebula = false;
        legacy_loaded.world_header.tower_active_stardust = true;
        let active_tower_str = legacy_loaded
            .save_progress()
            .expect("save active tower legacy world");
        let active_tower_path = std::path::PathBuf::from(&active_tower_str);
        legacy_loaded.release_world_session_lock();
        remove_all_htprog(&active_tower_path);

        let mut active_tower_check = EngineState::new(100, 100);
        active_tower_check.profiles = frontend::ProfileStore::new(root);
        let w_active = active_tower_check
            .load_owned_world_locked(&active_tower_path)
            .expect("load active tower legacy world");
        active_tower_check.install_loaded_world(w_active, active_tower_str);
        assert!(!active_tower_check.can_trigger_dungeon_cultist());
        let active_pillars: Vec<i32> = active_tower_check
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 422 | 493 | 507 | 517))
            .map(|n| n.npc_type.0)
            .collect();
        assert_eq!(
            active_pillars,
            vec![493],
            "Valid active tower save must restore only the remaining Stardust Pillar without duplicates"
        );
        approach_dungeon(&mut active_tower_check, &mut harness);
        assert_eq!(
            active_tower_check
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type.0 == 439)
                .count(),
            0,
            "Active Lunar Event world must not spawn Cultist while pillars are up"
        );
        active_tower_check.release_world_session_lock();
    }

    #[test]
    fn late_player_commit_failure_after_world_publish_rolls_back_first_and_subsequent_saves_and_retries(
    ) {
        // Helper to count Lihzahrd Power Cells across all chests in a world.
        let count_chest_cells = |chests: &[terraria_world_format::Chest]| -> i32 {
            chests
                .iter()
                .flat_map(|c| c.items.iter())
                .filter(|it| it.id == boss_triggers::ITEM_LIHZAHRD_POWER_CELL && it.stack > 0)
                .map(|it| i32::from(it.stack))
                .sum()
        };

        // Separate-process verification mode so every post-failure & post-retry check reopens
        // player, world, and revision-bound `.htprog` from a clean OS process!
        if std::env::var("HORIZON_T_LATE_FAIL_VERIFY").is_ok() {
            let root = std::path::PathBuf::from(
                std::env::var("HORIZON_T_VERIFY_ROOT").expect("verify root"),
            );
            let world_path = std::path::PathBuf::from(
                std::env::var("HORIZON_T_VERIFY_WORLD").expect("verify world"),
            );
            let player_path = std::path::PathBuf::from(
                std::env::var("HORIZON_T_VERIFY_PLAYER").expect("verify player"),
            );
            let expect_world_exists =
                std::env::var("HORIZON_T_EXPECT_WORLD_EXISTS").expect("expect world exists") == "1";
            let expect_keys: i32 = std::env::var("HORIZON_T_EXPECT_KEYS")
                .expect("expect keys")
                .parse()
                .expect("parse keys");
            let expect_cells: i32 = std::env::var("HORIZON_T_EXPECT_CELLS")
                .expect("expect cells")
                .parse()
                .expect("parse cells");

            let profiles = frontend::ProfileStore::new(root.clone());
            profiles.recover_all_pending_checkpoints();
            let (player_state, _) =
                terraria_player::save::PlayerSaveData::load_from_file(&player_path)
                    .expect("separate process load player")
                    .into_state_and_inventory();
            assert_eq!(
                player_state
                    .inventory
                    .count_item(boss_triggers::ITEM_TEMPLE_KEY),
                expect_keys,
                "Separate process player Temple Key count mismatch"
            );
            assert_eq!(
                player_state
                    .inventory
                    .count_item(boss_triggers::ITEM_LIHZAHRD_POWER_CELL),
                expect_cells,
                "Separate process player Lihzahrd Power Cell count mismatch"
            );
            assert_eq!(
                world_path.exists(),
                expect_world_exists,
                "Separate process world existence mismatch at {}",
                world_path.display()
            );
            if expect_world_exists {
                let expect_rev: u32 = std::env::var("HORIZON_T_EXPECT_REV")
                    .expect("expect rev")
                    .parse()
                    .expect("parse rev");
                let expect_unlocked =
                    std::env::var("HORIZON_T_EXPECT_UNLOCKED").expect("expect unlocked") == "1";
                let expect_chest_cells: i32 = std::env::var("HORIZON_T_EXPECT_CHEST_CELLS")
                    .expect("expect chest cells")
                    .parse()
                    .expect("parse chest cells");

                let mut verifier = EngineState::new(100, 100);
                verifier.profiles = profiles;
                let loaded = verifier
                    .load_owned_world_locked(&world_path)
                    .expect("separate process locked load world");
                verifier.original_world_path = None;
                verifier.save_world_path = world_path.to_string_lossy().into_owned();
                verifier.install_loaded_world(loaded, world_path.to_string_lossy().into_owned());
                assert_eq!(verifier.world_header.revision, expect_rev);
                assert_eq!(verifier.temple_door_unlocked, expect_unlocked);
                assert_eq!(count_chest_cells(&verifier.chests), expect_chest_cells);
                verifier.release_world_session_lock();
            }
            return;
        }

        let verify_in_child = |root: &std::path::Path,
                               world: &std::path::Path,
                               player: &std::path::Path,
                               world_exists: bool,
                               rev: u32,
                               unlocked: bool,
                               keys: i32,
                               cells: i32,
                               chest_cells: i32| {
            let exe = std::env::current_exe().expect("current test binary");
            let out = std::process::Command::new(exe)
                .arg("--exact")
                .arg("m14_m15_acceptance::tests::late_player_commit_failure_after_world_publish_rolls_back_first_and_subsequent_saves_and_retries")
                .env("HORIZON_T_LATE_FAIL_VERIFY", "1")
                .env("HORIZON_T_VERIFY_ROOT", root)
                .env("HORIZON_T_VERIFY_WORLD", world)
                .env("HORIZON_T_VERIFY_PLAYER", player)
                .env("HORIZON_T_EXPECT_WORLD_EXISTS", if world_exists { "1" } else { "0" })
                .env("HORIZON_T_EXPECT_REV", rev.to_string())
                .env("HORIZON_T_EXPECT_UNLOCKED", if unlocked { "1" } else { "0" })
                .env("HORIZON_T_EXPECT_KEYS", keys.to_string())
                .env("HORIZON_T_EXPECT_CELLS", cells.to_string())
                .env("HORIZON_T_EXPECT_CHEST_CELLS", chest_cells.to_string())
                .output()
                .expect("spawn separate-process verifier");
            assert!(
                out.status.success(),
                "Separate-process verification failed ({:?}):\nstdout:\n{}\nstderr:\n{}",
                out.status,
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        };

        let setup_temple_world = |root: &std::path::Path, seed: &str| -> (EngineState, TilePos) {
            let cfg = WorldGenConfig::from_seed_str(
                WorldSize::Custom {
                    width: 640,
                    height: 640,
                },
                seed,
                false,
                WorldDifficulty::Classic,
            );
            let generated = generate_world(cfg);
            let mut st = EngineState::new(320, 120);
            st.profiles = frontend::ProfileStore::new(root.to_path_buf());
            st.install_generated_world(generated);
            st.original_world_path = None;
            st.use_owned_destination(st.world_header.unique_id);
            st.reset_new_character("LateCommitHero");
            st.world_header.hard_mode = true;
            st.world_header.downed_plant_boss = true;
            st.player.inventory.slots[3] = Item::new(boss_triggers::ITEM_TEMPLE_KEY, 1);
            // Guarantee exactly 1 one-time Lihzahrd Power Cell in a world chest so duplication is testable.
            st.chests.clear();
            let mut chest = terraria_world_format::Chest::new(322, 118, "TempleChest".into());
            chest.items[0] = terraria_world_format::ChestItem {
                id: boss_triggers::ITEM_LIHZAHRD_POWER_CELL,
                stack: 1,
                prefix: 0,
            };
            st.chests.push(chest);

            let door_pos = find_tile_matching(&st.world, boss_triggers::is_lihzahrd_door_tile)
                .expect("generated world must have a Lihzahrd Door");
            for dx in [-1, 1] {
                for dy in -2..=2 {
                    let adj = TilePos::new(door_pos.x + dx, door_pos.y + dy);
                    if let Some(mut t) = st.world.get_tile(adj) {
                        if t.is_active() {
                            t.set_active(false);
                            st.world.set_tile(adj, t);
                        }
                    }
                }
            }
            (st, door_pos)
        };

        let perform_paired_unlock_and_loot = |st: &mut EngineState, door_pos: TilePos| {
            assert!(st.try_open_or_unlock_door(door_pos, 1));
            assert!(st.temple_door_unlocked);
            assert_eq!(
                st.player
                    .inventory
                    .count_item(boss_triggers::ITEM_TEMPLE_KEY),
                0
            );
            // Move the one-time Power Cell from TempleChest to player inventory.
            assert_eq!(st.chests[0].items[0].stack, 1);
            st.chests[0].items[0] = terraria_world_format::ChestItem::default();
            st.player.inventory.slots[4] = Item::new(boss_triggers::ITEM_LIHZAHRD_POWER_CELL, 1);
        };

        // =========================================================================
        // CASE 1A: First save (NO prior .wld and NO prior .wld.bak!) — player commit fails AFTER world publish
        // =========================================================================
        {
            let dir = tempfile::tempdir().expect("tempdir 1a");
            let root = dir.path().join("owned");
            let (mut state, door_pos) = setup_temple_world(&root, "LateCommitFirstSaveSeed");
            // Create the initial player profile on disk (holding Temple Key x1, Power Cell x0) BEFORE first world save!
            let init_pdata = frontend::snapshot(&state.player, None);
            let player_path = state
                .profiles
                .create_player(&init_pdata)
                .expect("create initial player");
            state.active_player_path = Some(player_path.clone());
            state.player_template = Some(init_pdata);
            let world_path = std::path::PathBuf::from(&state.save_world_path);
            let bak_path = world_path.with_extension("wld.bak");
            assert!(!world_path.exists(), "First save must start without .wld");
            assert!(!bak_path.exists(), "First save must start without .wld.bak");

            let init_rev = state.world_header.revision;
            perform_paired_unlock_and_loot(&mut state, door_pos);

            // Force player commit failure AFTER brand-new world publishes by blocking `player.bak` with a dir!
            let player_bak = player_path.with_extension("bak");
            let fail_res = state.save_checkpoint_with_post_publish_hook(|pub_wld, _staged| {
                assert!(
                    pub_wld.is_file(),
                    "New .wld must already be published before hook fires"
                );
                assert!(
                    !pub_wld.with_extension("wld.bak").exists(),
                    "First save must have no prior .wld.bak"
                );
                assert!(
                    crate::checkpoint_journal::journal_path(pub_wld).is_file(),
                    "Checkpoint journal must exist before world publish"
                );
                std::fs::create_dir_all(&player_bak).map_err(|e| e.to_string())?;
                Ok(())
            });
            let err_msg = fail_res.expect_err("First-save late player commit MUST fail");
            assert!(
                err_msg.contains("Player save commit failed"),
                "Must report actual player commit failure, got: {err_msg}"
            );
            assert_eq!(state.world_header.revision, init_rev);
            assert!(state.world_session_lock.is_none());
            assert!(
                !world_path.exists(),
                "First-save rollback must remove uncommitted brand-new .wld when no prior backup existed"
            );
            assert!(!crate::checkpoint_journal::journal_path(&world_path).exists());

            // Verify in a separate OS process: Temple Key intact (1), 0 Power Cells, no orphaned unlocked .wld!
            verify_in_child(&root, &world_path, &player_path, false, 0, false, 1, 0, 1);

            // Clear player.bak blocker and retry through player-facing Save & Exit!
            std::fs::remove_dir(&player_bak).expect("clear player.bak blocker");
            let mut menu = terraria_core::menu_ui::MenuState {
                players: state.profiles.read_players().0,
                worlds: state.worlds_for_menu().0,
                in_game: true,
                ..Default::default()
            };
            menu.navigate_to(terraria_core::menu_ui::MenuScreen::PauseMenu);
            let mut show_menu = true;
            assert!(!crate::apply_menu_action(
                &mut state,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
            ));
            assert!(!menu.in_game);
            assert_eq!(menu.screen, terraria_core::menu_ui::MenuScreen::MainMenu);
            assert!(state.world_session_lock.is_none());

            // Verify in a separate OS process: first save committed cleanly (0 keys, 1 cell, chest empty, door unlocked)!
            verify_in_child(
                &root,
                &world_path,
                &player_path,
                true,
                init_rev + 1,
                true,
                0,
                1,
                0,
            );
        }

        // =========================================================================
        // CASE 1B: Subsequent save (WITH prior .wld & .wld.bak!) — player commit fails AFTER world publish
        // =========================================================================
        {
            let dir = tempfile::tempdir().expect("tempdir 1b");
            let root = dir.path().join("owned");
            let (mut state, door_pos) = setup_temple_world(&root, "LateCommitSubsequentSeed");
            let world_path_str = state.save_checkpoint().expect("baseline save");
            let world_path = std::path::PathBuf::from(&world_path_str);
            let player_path = state.active_player_path.clone().expect("player path");
            let rev1 = state.world_header.revision;
            assert!(rev1 >= 1);

            perform_paired_unlock_and_loot(&mut state, door_pos);

            // Force player commit failure AFTER next world revision publishes (and prior moves to .wld.bak) by marking .plr read-only!
            let fail_res = state.save_checkpoint_with_post_publish_hook(|pub_wld, staged| {
                let hdr = WorldStorage::load_header_from_file(pub_wld).expect("read new header");
                assert_eq!(
                    hdr.revision,
                    rev1 + 1,
                    "New revision .wld must be published before hook"
                );
                assert!(
                    pub_wld.with_extension("wld.bak").is_file(),
                    "Prior .wld.bak must exist before hook"
                );
                let mut perms = std::fs::metadata(staged.target_path())
                    .map_err(|e| e.to_string())?
                    .permissions();
                perms.set_readonly(true);
                std::fs::set_permissions(staged.target_path(), perms).map_err(|e| e.to_string())?;
                Ok(())
            });
            let err_msg = fail_res.expect_err("Subsequent-save late player commit MUST fail");
            assert!(
                err_msg.contains("Player save commit failed"),
                "Must report actual player commit failure, got: {err_msg}"
            );
            assert_eq!(
                state.world_header.revision, rev1,
                "Subsequent-save rollback must restore in-memory revision to baseline rev1"
            );
            assert!(!crate::checkpoint_journal::journal_path(&world_path).exists());

            // Release session lock briefly so a separate OS process can verify exact baseline consistency on disk!
            state.release_world_session_lock();
            verify_in_child(&root, &world_path, &player_path, true, rev1, false, 1, 0, 1);

            // Clear read-only on player.plr and retry Save & Exit in the still-open session -> rev1 + 1 commits!
            let mut perms = std::fs::metadata(&player_path).expect("meta").permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perms.set_readonly(false);
            std::fs::set_permissions(&player_path, perms).expect("clear readonly");

            let mut menu = terraria_core::menu_ui::MenuState {
                players: state.profiles.read_players().0,
                worlds: state.worlds_for_menu().0,
                in_game: true,
                ..Default::default()
            };
            menu.navigate_to(terraria_core::menu_ui::MenuScreen::PauseMenu);
            let mut show_menu = true;
            assert!(!crate::apply_menu_action(
                &mut state,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
            ));
            assert!(!menu.in_game);
            assert_eq!(menu.screen, terraria_core::menu_ui::MenuScreen::MainMenu);
            assert!(state.world_session_lock.is_none());

            // Separate OS process verifies exact rev1 + 1 (0 keys, 1 cell, chest empty, temple unlocked)!
            verify_in_child(
                &root,
                &world_path,
                &player_path,
                true,
                rev1 + 1,
                true,
                0,
                1,
                0,
            );
        }
    }

    #[test]
    fn interrupted_save_after_world_publish_before_player_commit_recovers_in_separate_process() {
        let count_chest_cells = |chests: &[terraria_world_format::Chest]| -> i32 {
            chests
                .iter()
                .flat_map(|c| c.items.iter())
                .filter(|it| it.id == boss_triggers::ITEM_LIHZAHRD_POWER_CELL && it.stack > 0)
                .map(|it| i32::from(it.stack))
                .sum()
        };

        // Child process seam: interrupts saving with `std::process::exit(99)` RIGHT AFTER
        // world publish (`.wld` + `.htprog`) and BEFORE `staged_player.commit()`!
        if let Ok(mode) = std::env::var("HORIZON_T_CRASH_MODE") {
            let root = std::path::PathBuf::from(
                std::env::var("HORIZON_T_CRASH_ROOT").expect("crash root"),
            );
            let meta_out = std::path::PathBuf::from(
                std::env::var("HORIZON_T_CRASH_META").expect("crash meta"),
            );

            let cfg = WorldGenConfig::from_seed_str(
                WorldSize::Custom {
                    width: 640,
                    height: 640,
                },
                "CrashAfterWorldPublishSeed",
                false,
                WorldDifficulty::Classic,
            );
            let generated = generate_world(cfg);
            let mut state = EngineState::new(320, 120);
            state.profiles = frontend::ProfileStore::new(root.clone());
            state.install_generated_world(generated);
            state.original_world_path = None;
            state.use_owned_destination(state.world_header.unique_id);
            state.reset_new_character("CrashHero");
            state.world_header.hard_mode = true;
            state.world_header.downed_plant_boss = true;
            state.player.inventory.slots[3] = Item::new(boss_triggers::ITEM_TEMPLE_KEY, 1);
            state.chests.clear();
            let mut chest = terraria_world_format::Chest::new(322, 118, "TempleChest".into());
            chest.items[0] = terraria_world_format::ChestItem {
                id: boss_triggers::ITEM_LIHZAHRD_POWER_CELL,
                stack: 1,
                prefix: 0,
            };
            state.chests.push(chest);

            let door_pos = find_tile_matching(&state.world, boss_triggers::is_lihzahrd_door_tile)
                .expect("generated world must have a Lihzahrd Door");
            for dx in [-1, 1] {
                for dy in -2..=2 {
                    let adj = TilePos::new(door_pos.x + dx, door_pos.y + dy);
                    if let Some(mut t) = state.world.get_tile(adj) {
                        if t.is_active() {
                            t.set_active(false);
                            state.world.set_tile(adj, t);
                        }
                    }
                }
            }

            if mode == "first_save" {
                // Persist initial player (holding Temple Key x1) before first world save.
                let init_pdata = frontend::snapshot(&state.player, None);
                let p_path = state
                    .profiles
                    .create_player(&init_pdata)
                    .expect("create plr");
                state.active_player_path = Some(p_path);
                state.player_template = Some(init_pdata);
            } else {
                // Commit baseline Rev 1 (locked door, Temple Key x1, chest cell x1) first!
                state.save_checkpoint().expect("commit baseline Rev 1");
            }

            // Now perform paired inventory + world progression mutation: spend Temple Key, open door, loot Power Cell!
            assert!(state.try_open_or_unlock_door(door_pos, 1));
            state.chests[0].items[0] = terraria_world_format::ChestItem::default();
            state.player.inventory.slots[4] = Item::new(boss_triggers::ITEM_LIHZAHRD_POWER_CELL, 1);

            let _ = state.save_checkpoint_with_post_publish_hook(|pub_wld, staged| {
                // Record exact file paths for parent inspection, then terminate abruptly BEFORE player commit!
                let info = format!(
                    "{}\n{}\n{}",
                    pub_wld.display(),
                    staged.target_path().display(),
                    staged.temp_path().display()
                );
                std::fs::write(&meta_out, info).expect("write crash meta");
                assert!(pub_wld.is_file());
                assert!(crate::checkpoint_journal::journal_path(pub_wld).is_file());
                assert!(staged.temp_path().is_file());
                std::process::exit(99);
            });
            unreachable!("child must exit inside post-publish hook");
        }

        let run_child_crash =
            |mode: &str,
             root: &std::path::Path,
             meta: &std::path::Path|
             -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
                let exe = std::env::current_exe().expect("current test binary");
                let out = std::process::Command::new(exe)
                .arg("--exact")
                .arg("m14_m15_acceptance::tests::interrupted_save_after_world_publish_before_player_commit_recovers_in_separate_process")
                .env("HORIZON_T_CRASH_MODE", mode)
                .env("HORIZON_T_CRASH_ROOT", root)
                .env("HORIZON_T_CRASH_META", meta)
                .output()
                .expect("spawn crashing child");
                assert_eq!(
                out.status.code(),
                Some(99),
                "Child ({mode}) must terminate with deterministic crash code 99, got {:?}\nstderr:\n{}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            );
                let txt = std::fs::read_to_string(meta).expect("read crash meta");
                let mut lines = txt.lines();
                let wld = std::path::PathBuf::from(lines.next().expect("world path"));
                let plr = std::path::PathBuf::from(lines.next().expect("player path"));
                let tmp = std::path::PathBuf::from(lines.next().expect("staged temp path"));
                (wld, plr, tmp)
            };

        // --- SCENARIO A: Crash AFTER first-save world publish and BEFORE player commit ---
        {
            let dir = tempfile::tempdir().expect("tempdir crash A");
            let root = dir.path().join("owned");
            let meta = dir.path().join("meta_a.txt");
            let (wld_path, plr_path, tmp_path) = run_child_crash("first_save", &root, &meta);

            // Confirm raw pre-recovery split exists on disk right after crash!
            let published_rev = WorldStorage::load_header_from_file(&wld_path)
                .unwrap()
                .revision;
            assert!(published_rev >= 1);
            assert!(crate::checkpoint_journal::journal_path(&wld_path).is_file());
            assert!(tmp_path.is_file());
            let raw_plr = PlayerSaveData::load_from_file(&plr_path)
                .unwrap()
                .into_state_and_inventory()
                .0;
            assert_eq!(
                raw_plr.inventory.count_item(boss_triggers::ITEM_TEMPLE_KEY),
                1,
                "Before recovery, live .plr still holds uncommitted pre-save state"
            );

            // Relaunch through the ORDINARY LOAD PATH (Main Menu -> EnterSinglePlayer)!
            let mut relaunched = EngineState::new(100, 100);
            relaunched.profiles = frontend::ProfileStore::new(root.clone());
            let mut menu = terraria_core::menu_ui::MenuState {
                players: relaunched.profiles.read_players().0,
                worlds: relaunched.worlds_for_menu().0,
                ..Default::default()
            };
            let wld_str = wld_path.to_string_lossy().into_owned();
            let w_idx = menu
                .worlds
                .iter()
                .position(|w| w.path.as_deref() == Some(wld_str.as_str()))
                .expect("recovered world listed in menu");
            let mut show_menu = true;
            assert!(!crate::apply_menu_action(
                &mut relaunched,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                    player_idx: 0,
                    world_idx: w_idx,
                },
            ));
            assert!(!show_menu);
            assert!(!crate::checkpoint_journal::journal_path(&wld_path).exists());
            assert_eq!(relaunched.world_header.revision, published_rev);
            assert!(relaunched.temple_door_unlocked);
            assert_eq!(
                relaunched
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_TEMPLE_KEY),
                0
            );
            assert_eq!(
                relaunched
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_LIHZAHRD_POWER_CELL),
                1
            );
            assert_eq!(count_chest_cells(&relaunched.chests), 0);

            // Verify following save & reopen also succeeds cleanly!
            relaunched.world_header.downed_golem_boss = true;
            assert!(!crate::apply_menu_action(
                &mut relaunched,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
            ));
            assert!(!menu.in_game);
            assert!(relaunched.world_session_lock.is_none());

            let mut follow = EngineState::new(100, 100);
            follow.profiles = frontend::ProfileStore::new(root);
            let mut menu2 = terraria_core::menu_ui::MenuState {
                players: follow.profiles.read_players().0,
                worlds: follow.worlds_for_menu().0,
                ..Default::default()
            };
            let w_idx2 = menu2
                .worlds
                .iter()
                .position(|w| w.path.as_deref() == Some(wld_str.as_str()))
                .expect("world in menu2");
            let mut show2 = true;
            assert!(!crate::apply_menu_action(
                &mut follow,
                &mut menu2,
                &mut show2,
                terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                    player_idx: 0,
                    world_idx: w_idx2,
                },
            ));
            assert_eq!(follow.world_header.revision, published_rev + 1);
            assert!(follow.world_header.downed_golem_boss);
            assert!(follow.temple_door_unlocked);
            assert_eq!(
                follow
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_TEMPLE_KEY),
                0
            );
            assert_eq!(
                follow
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_LIHZAHRD_POWER_CELL),
                1
            );
            follow.release_world_session_lock();
        }

        // --- SCENARIO B: Crash AFTER subsequent-save world publish and BEFORE player commit ---
        // Tests direct `EnterSinglePlayer` entry WITHOUT calling `read_players()`/`read_worlds()` first!
        {
            let dir = tempfile::tempdir().expect("tempdir crash B");
            let root = dir.path().join("owned");
            let meta = dir.path().join("meta_b.txt");
            let (wld_path, plr_path, _tmp_path) = run_child_crash("subsequent_save", &root, &meta);

            let published_rev = WorldStorage::load_header_from_file(&wld_path)
                .unwrap()
                .revision;
            assert!(published_rev >= 2);
            assert!(crate::checkpoint_journal::journal_path(&wld_path).is_file());

            let mut relaunched = EngineState::new(100, 100);
            relaunched.profiles = frontend::ProfileStore::new(root.clone());
            let mut menu = terraria_core::menu_ui::MenuState {
                players: vec![terraria_core::menu_ui::PlayerMenuEntry {
                    name: "CrashHero".into(),
                    difficulty_label: "Classic".into(),
                    max_hp: 100,
                    max_mana: 20,
                    path: Some(plr_path.to_string_lossy().into_owned()),
                }],
                worlds: vec![terraria_core::menu_ui::WorldMenuEntry {
                    name: "CrashWorld".into(),
                    size_label: "Custom".into(),
                    difficulty_label: "Classic".into(),
                    evil_label: "Corruption".into(),
                    path: Some(wld_path.to_string_lossy().into_owned()),
                    is_protected: false,
                }],
                ..Default::default()
            };
            let mut show_menu = true;
            assert!(!crate::apply_menu_action(
                &mut relaunched,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                    player_idx: 0,
                    world_idx: 0,
                },
            ));
            assert!(!show_menu);
            assert!(!crate::checkpoint_journal::journal_path(&wld_path).exists());
            assert_eq!(relaunched.world_header.revision, published_rev);
            assert!(relaunched.temple_door_unlocked);
            assert_eq!(
                relaunched
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_TEMPLE_KEY),
                0
            );
            assert_eq!(
                relaunched
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_LIHZAHRD_POWER_CELL),
                1
            );
            assert_eq!(count_chest_cells(&relaunched.chests), 0);

            // Following save & reopen succeeds at published_rev + 1!
            assert!(!crate::apply_menu_action(
                &mut relaunched,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
            ));
            let mut verify3 = EngineState::new(100, 100);
            verify3.profiles = frontend::ProfileStore::new(root);
            let w3 = verify3
                .load_owned_world_locked(&wld_path)
                .expect("reopen next rev");
            verify3.install_loaded_world(w3, wld_path.to_string_lossy().into_owned());
            assert_eq!(verify3.world_header.revision, published_rev + 1);
            assert!(verify3.temple_door_unlocked);
            verify3.release_world_session_lock();
        }

        // --- SCENARIO C: Crash AFTER subsequent-save world publish + lost staged temp -> defensive rollback to prior checkpoint ---
        {
            let dir = tempfile::tempdir().expect("tempdir crash C");
            let root = dir.path().join("owned");
            let meta = dir.path().join("meta_c.txt");
            let (wld_path, _plr_path, tmp_path) = run_child_crash("subsequent_save", &root, &meta);

            let published_rev = WorldStorage::load_header_from_file(&wld_path)
                .unwrap()
                .revision;
            let prior_rev = published_rev - 1;

            // Simulate lost staged player temp before relaunch -> ordinary load must roll world back to complete prior checkpoint!
            std::fs::remove_file(&tmp_path).expect("remove staged temp to test rollback fallback");
            let mut relaunched = EngineState::new(100, 100);
            relaunched.profiles = frontend::ProfileStore::new(root.clone());
            let mut menu = terraria_core::menu_ui::MenuState {
                players: relaunched.profiles.read_players().0,
                worlds: relaunched.worlds_for_menu().0,
                ..Default::default()
            };
            let wld_str = wld_path.to_string_lossy().into_owned();
            let w_idx = menu
                .worlds
                .iter()
                .position(|w| w.path.as_deref() == Some(wld_str.as_str()))
                .expect("rolled-back world in menu");
            let mut show_menu = true;
            assert!(!crate::apply_menu_action(
                &mut relaunched,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
                    player_idx: 0,
                    world_idx: w_idx,
                },
            ));
            assert!(!show_menu);
            assert!(!crate::checkpoint_journal::journal_path(&wld_path).exists());
            assert_eq!(relaunched.world_header.revision, prior_rev);
            assert!(!relaunched.temple_door_unlocked);
            assert_eq!(
                relaunched
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_TEMPLE_KEY),
                1,
                "Rollback fallback must preserve unspent Temple Key (1141)"
            );
            assert_eq!(
                relaunched
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_LIHZAHRD_POWER_CELL),
                0
            );
            assert_eq!(
                count_chest_cells(&relaunched.chests),
                1,
                "Rollback fallback must preserve the one-time Temple Chest Power Cell"
            );

            // Following save & reopen works cleanly at prior_rev + 1!
            assert!(!crate::apply_menu_action(
                &mut relaunched,
                &mut menu,
                &mut show_menu,
                terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
            ));
            assert_eq!(
                WorldStorage::load_header_from_file(&wld_path)
                    .expect("header after follow-up save")
                    .revision,
                prior_rev + 1
            );
        }
    }
}
