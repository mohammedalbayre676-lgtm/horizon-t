//! Unsaved seeded rescue and supplied-progression Town NPC service fixtures.
use super::*;

impl EngineState {
    fn click_town_shop(&mut self, camera: &Camera2D, tick: &mut u64, slot: usize) {
        let button = Vec2::new((camera.viewport_size.x - 420.0) * 0.5 + 40.0, 150.0);
        *tick += 1;
        self.tick(
            *tick,
            &PlayerInput::idle(),
            &mut InputState {
                mouse_left: true,
                cursor_screen_pos: button,
                ..Default::default()
            },
            camera,
        );
        *tick += 1;
        self.tick(
            *tick,
            &PlayerInput::idle(),
            &mut InputState::default(),
            camera,
        );
        // The existing pointer cooldown suppresses another action for 15 ticks.
        for _ in 0..16 {
            *tick += 1;
            self.tick(
                *tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        let point = Vec2::new(
            (camera.viewport_size.x - 420.0) * 0.5 + 35.0 + (slot % 4) as f32 * 48.0,
            210.0 + (slot / 4) as f32 * 52.0,
        );
        *tick += 1;
        self.tick(
            *tick,
            &PlayerInput::idle(),
            &mut InputState {
                mouse_left: true,
                cursor_screen_pos: point,
                ..Default::default()
            },
            camera,
        );
    }

    pub fn prepare_m11_town_capture(
        &mut self,
        scene: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        let mut tick;
        let (npc_id, item, price) = if scene == 0 {
            *self = Self::with_world(200, 220, WorldMap::new(400, 500));
            self.world_header.max_tiles_x = 400;
            self.world_header.max_tiles_y = 500;
            self.world_header.world_id = 1;
            self.world_header.surface_layer = 120.0;
            self.world_header.rock_layer = 180.0;
            self.world_header.downed_goblins = true;
            self.sync_world_rules();
            self.entities.spawn_seed = 1;
            self.player.body.position = WorldPos::new(3200.0, 3520.0 - 42.0);
            self.player.max_hp = 200;
            self.player.hp = 200;
            self.player.inventory = Inventory::new();
            for y in 220..225 {
                for x in 0..400 {
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 1;
                    self.world.set_tile(TilePos::new(x, y), tile);
                }
            }
            // A supplied cave ceiling blocks sunlight and gives the native cave
            // backdrop continuous terrain, rather than a floating five-tile slab.
            for y in 175..185 {
                for x in 0..400 {
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 1;
                    self.world.set_tile(TilePos::new(x, y), tile);
                }
            }
            for x in (203..254).step_by(10) {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 4;
                t.frame_x = 0;
                t.frame_y = 0;
                self.world.set_tile(TilePos::new(x, 217), t);
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(80.0, -50.0));
            camera.set_zoom(1.5);
            self.tick(1, &PlayerInput::idle(), &mut InputState::default(), camera);
            let id = self
                .entities
                .npcs
                .iter()
                .find(|n| n.active && n.npc_type == NpcId::BOUND_GOBLIN)
                .ok_or("Seeded ordinary spawn did not select the Bound Goblin")?
                .id;
            if self
                .persistent_town_npcs()
                .iter()
                .any(|n| n.npc_type == 105)
            {
                return Err("Transient Bound Goblin entered permanent town save section".into());
            }
            tick = 1;
            for _ in 0..300 {
                tick += 1;
                let target = self
                    .entities
                    .npcs
                    .iter()
                    .find(|n| n.id == id)
                    .ok_or("Goblin disappeared before rescue")?
                    .body
                    .center();
                let dx = target.x - self.player.center().x;
                let close = dx.abs() < 74.0;
                let input = PlayerInput {
                    move_axis: if close { 0.0 } else { dx.signum() },
                    jump: false,
                    down: false,
                };
                self.tick(
                    tick,
                    &input,
                    &mut InputState {
                        mouse_right: close,
                        cursor_screen_pos: camera.world_to_screen(WorldPos(target)),
                        ..Default::default()
                    },
                    camera,
                );
                if self.world_header.saved_goblin {
                    break;
                }
            }
            if !self.world_header.saved_goblin
                || !self.entities.npcs.iter().any(|n| {
                    n.id == id && n.npc_type == NpcId::GOBLIN_TINKERER && !n.homeless_despawn
                })
            {
                return Err(
                    "Walking and normal RMB did not rescue the natural Bound Goblin".into(),
                );
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(40.0, -40.0));
            (id, ItemId::ROCKET_BOOTS, 50_000)
        } else if scene == 1 {
            self.prepare_housing_wall_capture(true, camera)?;
            self.housing_query_mode = false;
            self.player.inventory = Inventory::new();
            self.world_header.downed_queen_bee = true;
            self.entities
                .spawn_guide(WorldPos::new(180.0 * 16.0, 1560.0));
            self.tick(
                180,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
            let npc = self
                .entities
                .npcs
                .iter()
                .find(|n| n.active && n.npc_type == NpcId::WITCH_DOCTOR && !n.homeless)
                .ok_or("Queen defeat flag and validated vacant room did not admit Witch Doctor")?;
            let id = npc.id;
            let center = npc.body.center();
            self.is_daytime = false;
            self.world_header.is_day = false;
            self.world_header.game_time = 100.0;
            self.tick(
                181,
                &PlayerInput::idle(),
                &mut InputState {
                    mouse_right: true,
                    cursor_screen_pos: camera.world_to_screen(WorldPos(center)),
                    ..Default::default()
                },
                camera,
            );
            tick = 181;
            (id, ItemId::PYGMY_NECKLACE, 200_000)
        } else {
            return Err("Unknown town capture".into());
        };
        self.player.inventory.add_coins(300_000);
        let wealth = self.player.inventory.total_copper_wealth();
        self.click_town_shop(camera, &mut tick, if scene == 0 { 0 } else { 2 });
        if self.active_dialogue_npc != Some(npc_id)
            || !self.show_shop
            || self.player.inventory.count_item(item) != 1
            || self.player.inventory.total_copper_wealth() != wealth - price
            || self.player.hp <= 0
        {
            return Err(format!("Town shop input/purchase failed: scene={scene}, dialogue={:?}, open={}, item={}, coins={}",
                self.active_dialogue_npc, self.show_shop, self.player.inventory.count_item(item), self.player.inventory.total_copper_wealth()));
        }
        self.entities.status_messages.clear();
        self.entities.status(if scene == 0 {
            "Goblin: seeded natural spawn, walking/RMB rescue, saved flag and Shop purchase; supplied invasion defeat/coins (unsaved fixture)"
        } else {
            "Witch Doctor: supplied Queen defeat, validated room, RMB/Shop; night Forest necklace purchase with supplied coins (unsaved fixture)"
        });
        self.update_exploration(0);
        Ok(())
    }

    pub fn prepare_m11_reforge_capture(
        &mut self,
        camera: &mut Camera2D,
        purchase: bool,
    ) -> Result<(), String> {
        self.prepare_m11_town_capture(0, camera)?;
        let width = camera.viewport_size.x;
        let (button, size) = WorldRenderer::reforge_dialogue_button_rect(width);
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: button + size * 0.5,
            ..Default::default()
        };
        self.tick(400, &PlayerInput::idle(), &mut input, camera);
        let view = self
            .town_reforge_view()
            .ok_or("Reforge did not open from the dialogue")?;
        if self.show_shop || view.item.id != ItemId::ROCKET_BOOTS || !view.affordable {
            return Err(
                "Reforge did not quote the Rocket Boots just bought from the Tinkerer".into(),
            );
        }
        let cost = view
            .cost
            .ok_or("Rocket Boots did not have a reforge price")?;
        if purchase {
            let coins = self.player.inventory.total_copper_wealth();
            input.mouse_left = false;
            self.tick(401, &PlayerInput::idle(), &mut input, camera);
            let (button, size) = WorldRenderer::reforge_button_rect(width);
            input.mouse_left = true;
            input.cursor_screen_pos = button + size * 0.5;
            for tick in 402..422 {
                self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            }
            if self.player.inventory.active_item().prefix == 0
                || self.player.inventory.total_copper_wealth() != coins - cost
            {
                return Err("Reforge failed to change the prefix and charge once".into());
            }
        }
        self.entities.status_messages.clear();
        self.entities.status(if purchase {
            format!("Rocket Boots reforged for {cost} copper. Held click charged once.")
        } else {
            "Shop purchase selected in the hotbar. Reforge quote ready.".to_string()
        });
        Ok(())
    }

    pub fn equip_reforged_boots_for_capture(
        &mut self,
        camera: &Camera2D,
        tick: u64,
    ) -> Result<(), String> {
        let original = *self.player.inventory.active_item();
        self.toggle_inventory();
        let mut input = InputState::default();
        for (offset, (position, press)) in [
            (Vec2::new(41.0, 103.0), true),
            (Vec2::new(531.0, 241.0), false),
            (Vec2::new(531.0, 241.0), true),
            (Vec2::new(531.0, 241.0), false),
        ]
        .into_iter()
        .enumerate()
        {
            input.cursor_screen_pos = position;
            input.mouse_left = press;
            self.tick(
                tick + offset as u64,
                &PlayerInput::idle(),
                &mut input,
                camera,
            );
        }
        if original.id != ItemId::ROCKET_BOOTS
            || original.prefix == 0
            || !self.player.inventory.active_item().is_empty()
            || self.player.inventory.accessories[0] != original
            || self.show_reforge
        {
            return Err(
                "Reforged Rocket Boots did not enter the accessory slot by normal inventory input"
                    .into(),
            );
        }
        self.entities.status_messages.clear();
        self.entities
            .status("Reforged Rocket Boots equipped through the inventory.");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_items::reforge::{roll_reforge_prefix, stat_modifiers, ItemPrefix};

    #[test]
    fn reforge_rejects_unaffordable_and_invalid_choices_then_preserves_item_and_coins() {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_m11_reforge_capture(&mut camera, false)
            .unwrap();
        let mut input = InputState::default();
        let (button, size) = WorldRenderer::reforge_button_rect(camera.viewport_size.x);
        input.cursor_screen_pos = button + size * 0.5;
        let cash = state.player.inventory.total_copper_wealth();
        let price = state.town_reforge_view().unwrap().cost.unwrap();
        assert!(state.player.inventory.deduct_coins(cash - price + 1));
        input.mouse_left = true;
        state.tick(401, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.inventory.active_item().prefix, 0);
        assert_eq!(state.player.inventory.total_copper_wealth(), price - 1);
        assert!(!state.town_reforge_view().unwrap().affordable);

        state.player.inventory.add_coins(1);
        for tick in 402..422 {
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        }
        assert_eq!(state.player.inventory.active_item().prefix, 0);
        assert_eq!(state.player.inventory.total_copper_wealth(), price);

        input.mouse_left = false;
        state.tick(422, &PlayerInput::idle(), &mut input, &camera);
        state.player.inventory.active_item_mut().favorite = true;
        input.mouse_left = true;
        state.tick(423, &PlayerInput::idle(), &mut input, &camera);
        let new_item = *state.player.inventory.active_item();
        assert_eq!(
            (new_item.id, new_item.stack, new_item.favorite),
            (ItemId::ROCKET_BOOTS, 1, true)
        );
        assert!((62..=80).contains(&new_item.prefix));
        assert_eq!(state.player.inventory.total_copper_wealth(), 0);

        let dir = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(dir.path().to_path_buf());
        state.save_player_profile().unwrap();
        let path = state.active_player_path.clone().unwrap();
        let saved = terraria_player::save::PlayerSaveData::load_from_file(&path).unwrap();
        let (_, inventory) = saved.into_state_and_inventory();
        assert_eq!(inventory.active_item().prefix, new_item.prefix);
        assert_eq!(inventory.total_copper_wealth(), 0);
        assert_eq!(
            inventory.get_equipment_stat_modifiers(),
            Inventory::new().get_equipment_stat_modifiers(),
        );

        state.player.inventory.add_coins(200_000);
        state.player.inventory.slots[1] = Item::new(ItemId::DIRT_BLOCK, 20);
        input.mouse_left = false;
        state.tick(424, &PlayerInput::idle(), &mut input, &camera);
        input.mouse_left = true;
        input.cursor_screen_pos = Vec2::new(85.0, 40.0);
        state.tick(425, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.inventory.selected_slot, 1);
        assert!(state.town_reforge_view().unwrap().cost.is_none());
        input.mouse_left = false;
        state.tick(426, &PlayerInput::idle(), &mut input, &camera);
        input.mouse_left = true;
        input.cursor_screen_pos = button + size * 0.5;
        state.tick(427, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(
            *state.player.inventory.active_item(),
            Item::new(ItemId::DIRT_BLOCK, 20)
        );
        assert_eq!(state.player.inventory.total_copper_wealth(), 200_000);
        state.player.body.position.0.x += 192.0;
        state.tick(428, &PlayerInput::idle(), &mut input, &camera);
        assert!(state.active_dialogue_npc.is_none() && !state.show_reforge);

        state.player.inventory.select_slot(0);
        state
            .equip_reforged_boots_for_capture(&camera, 429)
            .unwrap();
        let boosted = state.player.inventory.get_equipment_stat_modifiers();
        let prefix = stat_modifiers(new_item.prefix);
        assert_eq!(boosted.defense_bonus, prefix.defense_bonus);
        assert!((boosted.all_damage_mult - prefix.damage_mult).abs() < 0.0001);
        assert!((boosted.all_crit_bonus - prefix.crit_bonus as f32).abs() < 0.0001);
        assert!((boosted.movement_speed_mult - prefix.movement_speed_mult).abs() < 0.0001);
        assert!((boosted.melee_speed_mult - prefix.melee_speed_mult).abs() < 0.0001);
        assert_eq!(boosted.max_mana_bonus, prefix.max_mana_bonus);
        state.save_player_profile().unwrap();
        state.load_player_profile(&path).unwrap();
        assert_eq!(
            state.player.inventory.accessories[0].prefix,
            new_item.prefix
        );
        assert_eq!(state.player.inventory.total_copper_wealth(), 200_000);
    }

    #[test]
    fn reforge_prefix_changes_the_normal_starter_sword_swing() {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_m11_reforge_capture(&mut camera, false)
            .unwrap();
        let sword = ItemId::COPPER_SHORTSWORD;
        state.player.inventory.slots[0] = Item::new(sword, 1);
        let world_seed = (state.world_header.world_id as u64).rotate_left(32);
        let legendary = ItemPrefix::Legendary.to_u8();
        let tick = (401u64..600)
            .find(|&tick| roll_reforge_prefix(sword, 0, tick ^ world_seed) == legendary)
            .unwrap();
        let (button, size) = WorldRenderer::reforge_button_rect(camera.viewport_size.x);
        state.tick(
            tick,
            &PlayerInput::idle(),
            &mut InputState {
                mouse_left: true,
                cursor_screen_pos: button + size * 0.5,
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(state.player.inventory.active_item().prefix, legendary);
        let position = state.player.body.position;
        let slime_id = state
            .entities
            .spawn_green_slime(WorldPos(position.0 + Vec2::new(24.0, 0.0)));
        state.player.direction = terraria_core::types::Direction::Right;
        let swing_tick = tick + 1;
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(800.0, 350.0),
            ..Default::default()
        };
        state.tick(swing_tick, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.item_animation_ticks, 16);
        assert_eq!(input.mine_cooldown, 13);
        let slime = state
            .entities
            .npcs
            .iter()
            .find(|npc| npc.id == slime_id)
            .unwrap();
        let crit = state.player.roll_critical_hit(
            terraria_items::loot::mix_seed(swing_tick.rotate_left(32) ^ u64::from(slime_id.0)),
            false,
        );
        let damage =
            CombatSolver::calculate_damage(9, slime.defense, GameDifficulty::Classic, crit);
        assert_eq!(slime.hp.max(0), (14 - damage).max(0));
    }

    #[test]
    fn natural_goblin_rescue_and_both_new_town_shops_are_reachable_through_real_input() {
        let mut s = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        for scene in 0..=1 {
            s.prepare_m11_town_capture(scene, &mut c).unwrap();
        }
        let necklace = ItemId::PYGMY_NECKLACE;
        assert!(s
            .town_shop_view()
            .unwrap()
            .iter()
            .any(|entry| entry.item.id == necklace));
        s.is_daytime = true;
        s.world_header.is_day = true;
        assert!(!s
            .town_shop_view()
            .unwrap()
            .iter()
            .any(|entry| entry.item.id == necklace));
        let coins = s.player.inventory.total_copper_wealth();
        s.player.body.position.0.x += 192.0;
        s.tick(
            500,
            &PlayerInput::idle(),
            &mut InputState {
                shop_buy_slot_requested: Some(0),
                ..Default::default()
            },
            &c,
        );
        assert!(s.active_dialogue_npc.is_none() && !s.show_shop);
        assert_eq!(s.player.inventory.total_copper_wealth(), coins);
    }

    #[test]
    fn rescued_npcs_claim_distinct_homes_return_after_death_and_roundtrip_native_records() {
        let mut s = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        s.prepare_housing_wall_capture(true, &mut c).unwrap();
        for y in 91..100 {
            for x in 171..184 {
                let pos = TilePos::new(x, y);
                let mut t = s.world.get_tile(pos).unwrap();
                t.wall_id = 4;
                s.world.set_tile(pos, t);
            }
        }
        let HousingSuitability::Suitable(room) = validate_housing(&s.world, TilePos::new(177, 94))
        else {
            panic!("Second house invalid");
        };
        s.housing.rooms.push(room);
        s.check_m11_town_arrivals();
        assert!(!s
            .entities
            .npcs
            .iter()
            .any(|n| matches!(n.npc_type.0, 107 | 228)));
        let id = s.entities.next_entity_id();
        s.entities
            .npcs
            .push(terraria_entities::npc::Npc::new_bound_goblin(
                id,
                WorldPos::new(2440.0, 1560.0),
            ));
        assert!(s.persistent_town_npcs().is_empty());
        assert!(s.rescue_goblin(id));
        assert!(!s.rescue_goblin(id));
        s.world_header.downed_queen_bee = true;
        s.check_m11_town_arrivals();
        s.check_m11_town_arrivals();
        assert_eq!(
            s.entities
                .npcs
                .iter()
                .filter(|n| matches!(n.npc_type.0, 107 | 228))
                .count(),
            2
        );
        assert_eq!(s.housing.assignments.len(), 2);
        assert_ne!(
            s.housing.assignments[0].home_tile,
            s.housing.assignments[1].home_tile
        );
        for npc in s
            .entities
            .npcs
            .iter()
            .filter(|n| matches!(n.npc_type.0, 107 | 228))
        {
            assert!(!npc.homeless && npc.home_tile.is_some());
        }
        let temp = tempfile::tempdir().unwrap();
        s.profiles = frontend::ProfileStore::new(temp.path().to_path_buf());
        s.use_owned_destination([20; 16]);
        let path = s.save_progress().unwrap();
        let loaded = WorldStorage::load_full_from_file(&path).unwrap();
        assert!(loaded.header.saved_goblin && loaded.header.downed_queen_bee);
        assert_eq!(loaded.town_npcs.len(), 2);
        assert_eq!(loaded.rooms.len(), 2);
        assert!(loaded
            .town_npcs
            .iter()
            .all(|n| matches!(n.npc_type, 107 | 228) && !n.homeless));
        s.install_loaded_world(loaded, path);
        let goblin = s
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type == NpcId::GOBLIN_TINKERER)
            .unwrap();
        assert_eq!(goblin.hp, 250);
        let home = goblin.home_tile;
        goblin.active = false;
        goblin.hp = 0;
        s.player.inventory = Inventory::new();
        s.check_town_npc_spawns(180);
        assert_eq!(
            s.entities
                .npcs
                .iter()
                .filter(|n| n.active && n.hp > 0 && n.npc_type == NpcId::GOBLIN_TINKERER)
                .count(),
            1
        );
        let returned = s
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type == NpcId::GOBLIN_TINKERER)
            .unwrap();
        assert_eq!(returned.home_tile, home);
        assert_eq!(s.housing.assignments.len(), 2);
    }
}
