//! Unsaved candle furniture checks use ordinary placement, activation and mining input.
use super::*;

impl EngineState {
    fn prepare_candle_benches(&mut self, camera: &mut Camera2D) {
        *self = Self::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        self.world_header.max_tiles_x = 160;
        self.world_header.max_tiles_y = 100;
        self.world_header.surface_layer = 60.0;
        self.world_header.rock_layer = 80.0;
        self.player.body.position = WorldPos::new(80.0 * 16.0, 55.0 * 16.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        self.player.body.on_ground = true;
        self.player.inventory = Inventory::new();
        for x in 0..160 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            self.world.set_tile(TilePos::new(x, 55), tile);
        }
        for left in [76, 83] {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 18;
                tile.frame_x = dx * 18;
                tile.frame_y = 0;
                self.world
                    .set_tile(TilePos::new(left + i32::from(dx), 54), tile);
            }
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(0.0, -20.0));
        camera.set_zoom(3.0);
    }

    pub fn prepare_candle_use_capture(
        &mut self,
        mine: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_candle_benches(camera);
        self.player.inventory.slots[0] = Item::new(ItemId(5322), 2);
        self.player.inventory.slots[1] = Item::new(ItemId(3509), 1);
        let right = TilePos::new(83, 53);
        let left = TilePos::new(76, 53);
        let mut background = Tile::EMPTY;
        background.wall_id = 4;
        background.wall_color = 7;
        background.wire_flags = 15;
        background._padding[0] = 0x14;
        self.world.set_tile(right, background);
        let mut input = InputState::default();
        for tick in 1..=60 {
            input.mouse_left = tick == 1;
            input.mouse_right = tick == 20 || tick >= 40;
            input.cursor_screen_pos =
                camera.world_to_screen(if tick == 20 { left } else { right }.to_world_center());
            if tick == 21 {
                self.player.inventory.select_slot(1);
            }
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
        }
        let off = self.world.get_tile(right).unwrap();
        if self.player.inventory.count_item(ItemId(5322)) != 0
            || off.tile_id != 646
            || off.frame_x != 18
            || !self
                .world
                .get_tile(left)
                .is_some_and(|t| t.is_active() && t.tile_id == 646 && t.frame_x == 0)
            || (off.wall_id, off.wall_color, off.wire_flags, off._padding[0]) != (4, 7, 15, 0x14)
        {
            return Err(
                "Both-button placement or one-toggle-per-press candle activation failed".into(),
            );
        }
        if mine {
            input.mouse_right = false;
            input.mouse_left = true;
            self.tick(61, &PlayerInput::idle(), &mut input, camera);
            if self.world.get_tile(right).unwrap().is_active() {
                return Err("Normal Copper Pickaxe input failed to mine the unlit candle".into());
            }
            input.mouse_left = false;
            for tick in 62..=86 {
                self.tick(
                    tick,
                    &PlayerInput::new(1.0, false, false),
                    &mut input,
                    camera,
                );
            }
            // Let the normal dropped-item pickup delay expire after walking to it.
            for tick in 87..=105 {
                self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            }
            if self.player.inventory.count_item(ItemId(5322)) != 1
                || self
                    .entities
                    .items
                    .iter()
                    .any(|i| i.active && i.item.id.0 == 5322)
            {
                return Err("Mining and ordinary movement must recover exactly one candle".into());
            }
        }
        self.entities.status_messages.clear();
        self.entities.status(if mine {
            "Two supplied Shadow Candles placed with both buttons; one toggled, mined and collected through ordinary input (unsaved fixture)"
        } else {
            "Supplied Shadow Candles on Work Benches: left lit, right unlit; held right-click toggled only once (unsaved input fixture)"
        });
        self.recompute_lighting();
        Ok(())
    }

    pub fn prepare_candle_crafting_capture(
        &mut self,
        crimson: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_candle_benches(camera);
        let bar = ItemId(if crimson { 1257 } else { 57 });
        self.player.inventory.slots[0] = Item::new(bar, 3);
        self.player.inventory.slots[1] = Item::new(ItemId::TORCH, 1);
        for n in 0..7 {
            for dy in 0..2 {
                for dx in 0..2 {
                    let mut grave = Tile::EMPTY;
                    grave.set_active(true);
                    grave.tile_id = 85;
                    grave.frame_x = (n * 36 + dx * 18) as i16;
                    grave.frame_y = (dy * 18) as i16;
                    self.world
                        .set_tile(TilePos::new(30 + n * 3 + dx, 53 + dy), grave);
                }
            }
            if n == 5 {
                self.tick(1, &PlayerInput::idle(), &mut InputState::default(), camera);
                if self.current_ecto_mist
                    || self.crafting_view().rows.iter().any(|r| r.item.0 == 5322)
                {
                    return Err("Six graves must not enable Shadow Candle crafting".into());
                }
            }
        }
        let flower_pos = TilePos::new(90, 51);
        for dy in 0..4 {
            for dx in 0..2 {
                let mut flower = Tile::EMPTY;
                flower.set_active(true);
                flower.tile_id = 27;
                flower.frame_x = (dx * 18) as i16;
                flower.frame_y = (dy * 18) as i16;
                self.world
                    .set_tile(TilePos::new(flower_pos.x + dx, flower_pos.y + dy), flower);
            }
        }
        self.tick(2, &PlayerInput::idle(), &mut InputState::default(), camera);
        if self.current_ecto_mist || self.crafting_view().rows.iter().any(|r| r.item.0 == 5322) {
            return Err("One sunflower must suppress seven-grave crafting".into());
        }
        for dy in 0..4 {
            for dx in 0..2 {
                self.world.set_tile(
                    TilePos::new(flower_pos.x + dx, flower_pos.y + dy),
                    Tile::EMPTY,
                );
            }
        }
        self.tick(3, &PlayerInput::idle(), &mut InputState::default(), camera);
        let view = self.crafting_view();
        let row = view
            .rows
            .iter()
            .position(|r| r.item.0 == 5322)
            .ok_or("Seven graves and the nearby Work Bench must offer Shadow Candle")?;
        let mut input = InputState {
            show_crafting: true,
            mouse_left: true,
            cursor_screen_pos: Vec2::new(50.0, 105.0 + row as f32 * 32.0),
            ..Default::default()
        };
        self.tick(4, &PlayerInput::idle(), &mut input, camera);
        if self.player.inventory.count_item(ItemId(5322)) != 1
            || self.player.inventory.count_item(bar) != 0
            || self.player.inventory.count_item(ItemId::TORCH) != 0
        {
            return Err(
                "The actual crafting-menu click must consume three bars and one Torch".into(),
            );
        }
        input.mouse_left = false;
        input.show_crafting = false;
        for tick in 5..=20 {
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
        }
        let slot = self
            .player
            .inventory
            .slots
            .iter()
            .position(|i| i.id.0 == 5322)
            .ok_or("Crafted candle disappeared before placement")?;
        self.player.inventory.select_slot(slot);
        input.mouse_left = true;
        input.cursor_screen_pos = camera.world_to_screen(TilePos::new(83, 53).to_world_center());
        self.tick(21, &PlayerInput::idle(), &mut input, camera);
        if self.player.inventory.count_item(ItemId(5322)) != 0
            || !self
                .world
                .get_tile(TilePos::new(83, 53))
                .is_some_and(|t| t.is_active() && t.tile_id == 646 && t.frame_x == 0)
        {
            return Err("The crafted Shadow Candle must place through ordinary input".into());
        }
        camera.position = WorldPos::new(59.0 * 16.0, 52.0 * 16.0);
        camera.set_zoom(1.5);
        self.entities.status_messages.clear();
        self.entities.status(if crimson {
            "Seven supplied tombstones: 3 Crimtane Bars + 1 Torch crafted in the real menu, then candle placed on a Work Bench (unsaved fixture)"
        } else {
            "Seven supplied tombstones: 3 Demonite Bars + 1 Torch crafted in the real menu, then candle placed on a Work Bench (unsaved fixture)"
        });
        self.recompute_lighting();
        Ok(())
    }

    pub fn prepare_candle_light_capture(&mut self, camera: &mut Camera2D) -> Result<(), String> {
        self.prepare_candle_use_capture(false, camera)?;
        for y in 0..100 {
            for x in 0..160 {
                let pos = TilePos::new(x, y);
                let mut tile = self.world.get_tile(pos).unwrap();
                tile.wall_id = 4;
                self.world.set_tile(pos, tile);
            }
        }
        let lit = TilePos::new(76, 53);
        let mut tile = self.world.get_tile(lit).unwrap();
        tile.liquid_type = 1;
        tile.liquid_amount = 255;
        self.world.set_tile(lit, tile);
        self.is_daytime = false;
        self.recompute_lighting();
        if self.light_map.get(lit) != terraria_lighting::light_map::SHADOW_CANDLE_LIGHT {
            return Err("Placed Shadow Candle must emit dim cyan even underwater".into());
        }
        self.entities.status_messages.clear();
        self.entities.status("Supplied candles in darkness: left lit underwater, right unlit; native cyan flame and dim light (unsaved input fixture)");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candle_lighting_tracks_placed_switches_selection_and_held_liquid_contact() {
        use terraria_lighting::light_map::{LightColor, SHADOW_CANDLE_LIGHT};
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_candle_light_capture(&mut camera).unwrap();
        assert!(terraria_world::scene_effects::toggle_shadow_candle(
            &state.world,
            TilePos::new(76, 53)
        ));
        state.player.inventory.slots[0] = Item::new(ItemId(5322), 1);
        state.player.inventory.select_slot(0);
        state.recompute_lighting();
        let center = WorldPos(state.player.center()).to_tile_pos();
        assert_eq!(state.light_map.get(center), SHADOW_CANDLE_LIGHT);
        for kind in 1..=4 {
            let mut liquid = state.world.get_tile(center).unwrap();
            liquid.liquid_type = kind;
            liquid.liquid_amount = 255;
            state.world.set_tile(center, liquid);
            state.recompute_lighting();
            assert!(terraria_world::scene_effects::touches_liquid(
                &state.world,
                state.player.body.aabb()
            ));
            match kind {
                2 => assert_eq!(
                    state.light_map.get(center),
                    LightColor::new(0.70, 0.32, 0.10)
                ),
                3 => assert_eq!(
                    state.light_map.get(center),
                    terraria_lighting::light_map::HONEY_LIGHT
                ),
                4 => assert_eq!(
                    state.light_map.get(center),
                    LightColor::new(0.55, 0.52, 0.68)
                ),
                _ => assert!(state
                    .light_map
                    .values
                    .iter()
                    .all(|c| *c == LightColor::BLACK)),
            }
        }
        let mut tile = state.world.get_tile(center).unwrap();
        tile.liquid_amount = 0;
        tile.liquid_type = 0;
        state.world.set_tile(center, tile);
        state.player.inventory.select_slot(1);
        state.recompute_lighting();
        assert!(state
            .light_map
            .values
            .iter()
            .all(|c| *c == LightColor::BLACK));
        state.player.inventory.select_slot(0);
        state.recompute_lighting();
        assert_eq!(state.light_map.get(center), SHADOW_CANDLE_LIGHT);
        state.player.inventory.slots[1] = Item::new(ItemId::TORCH, 1);
        state.player.inventory.select_slot(1);
        state.recompute_lighting();
        let torch_light = state.light_map.get(center);
        assert_eq!(torch_light.r, 1.0);
        assert!(torch_light.r > torch_light.g && torch_light.g > torch_light.b);
        // Ankle-deep water at the player's feet does not quench a held torch
        let foot = TilePos::new(center.x, center.y + 1);
        let mut foot_tile = state.world.get_tile(foot).unwrap();
        foot_tile.liquid_type = 1;
        foot_tile.liquid_amount = 128;
        state.world.set_tile(foot, foot_tile);
        state.recompute_lighting();
        assert_eq!(state.light_map.get(center).r, 1.0);
        foot_tile.liquid_type = 0;
        foot_tile.liquid_amount = 0;
        state.world.set_tile(foot, foot_tile);

        tile.liquid_type = 1;
        tile.liquid_amount = 255;
        state.world.set_tile(center, tile);
        state.recompute_lighting();
        assert!(state
            .light_map
            .values
            .iter()
            .all(|c| *c == LightColor::BLACK));
    }

    #[test]
    fn both_evil_bar_recipes_follow_live_graveyard_cache_menu_and_placement_input() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for crimson in [false, true] {
            state
                .prepare_candle_crafting_capture(crimson, &mut camera)
                .unwrap();
            assert!(state.current_ecto_mist);
            assert_eq!(state.player.hp, 100);
        }
    }

    #[test]
    fn candle_input_preserves_background_roundtrips_frames_and_recovers_one_item() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_candle_use_capture(false, &mut camera)
            .unwrap();
        let world = TerrariaWorld {
            header: state.world_header.clone(),
            map: WorldMap::new(160, 100),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };
        for y in 0..100 {
            for x in 0..160 {
                let pos = TilePos::new(x, y);
                world.map.set_tile(pos, state.world.get_tile(pos).unwrap());
            }
        }
        let mut bytes = std::io::Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut bytes, &world).unwrap();
        bytes.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut bytes).unwrap();
        for pos in [TilePos::new(76, 53), TilePos::new(83, 53)] {
            assert_eq!(loaded.map.get_tile(pos), state.world.get_tile(pos));
        }
        state.prepare_candle_use_capture(true, &mut camera).unwrap();
        assert_eq!(state.player.inventory.count_item(ItemId(5322)), 1);
        assert_eq!(state.player.hp, 100);
    }
}
