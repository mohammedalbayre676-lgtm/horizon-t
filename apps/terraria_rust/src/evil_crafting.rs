//! Evil materials: complete crafting/placement and Unholy Arrow firing use paths.
use super::*;

impl EngineState {
    pub fn prepare_wood_material_capture(&mut self, camera: &mut Camera2D) -> Result<(), String> {
        self.prepare_evil_crafting_capture(false, camera)?;
        // Remove fixture furniture to expose eight ordinary, supported placement cells.
        for x in 75..=86 {
            for y in 53..=54 {
                self.world.set_tile(TilePos::new(x, y), Tile::EMPTY);
            }
        }
        self.player.inventory = Inventory::new();
        let mut tick = 2;
        for (slot, (item, tile, x)) in [
            (619, 157, 76),
            (620, 158, 77),
            (621, 159, 78),
            (911, 208, 79),
            (1729, 253, 82),
            (2503, 321, 83),
            (2504, 322, 84),
            (5215, 635, 85),
        ]
        .into_iter()
        .enumerate()
        {
            self.player.inventory.slots[slot] = Item::new(ItemId(item), 2);
            self.player.inventory.select_slot(slot);
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
            tick += 1;
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState {
                    mouse_left: slot % 2 == 0,
                    mouse_right: slot % 2 == 1,
                    cursor_screen_pos: camera
                        .world_to_screen(TilePos::new(x, 54).to_world_center()),
                    ..Default::default()
                },
                camera,
            );
            if self.player.inventory.count_item(ItemId(item)) != 1
                || !self
                    .world
                    .get_tile(TilePos::new(x, 54))
                    .is_some_and(|t| t.is_active() && t.tile_id == tile)
            {
                return Err(format!(
                    "Wood material {item} failed normal placement input"
                ));
            }
            for _ in 0..11 {
                tick += 1;
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
            }
        }
        self.player.inventory.select_slot(3);
        self.entities.status_messages.clear();
        self.entities.status("Any Wood: native material icons and eight blocks placed through both mouse buttons (unsaved fixture)");
        self.recompute_lighting();
        Ok(())
    }

    pub fn is_evil_crafting_material(id: ItemId) -> bool {
        matches!(
            id.0,
            33 | 61 | 836 | 409 | 619..=621 | 911 | 1729 | 2503 | 2504 | 5215 | 5322
        )
    }

    pub fn place_evil_crafting_material(&mut self, id: ItemId, cursor: TilePos) -> bool {
        if !self.player.inventory.has_item(id, 1) {
            return false;
        }
        if id.0 == 5322 {
            if !terraria_world::scene_effects::place_shadow_candle(&self.world, cursor) {
                return false;
            }
        } else if id.0 != 33 {
            if !Self::is_evil_crafting_material(id) {
                return false;
            }
            let Some(tile) = self.item_registry.get(id).and_then(|d| d.creates_tile) else {
                return false;
            };
            if !TileInteractionManager::can_place_tile(
                &self.world,
                cursor,
                tile,
                self.player.body.position,
                self.player.body.size,
            ) || !TileInteractionManager::place_tile(&self.world, cursor, tile)
            {
                return false;
            }
        } else {
            let origin = TilePos::new(cursor.x - 1, cursor.y - 1);
            let footprint = terraria_core::prelude::AABB::from_pos_size(
                origin.to_world_top_left().0,
                Vec2::new(48.0, 32.0),
            );
            if footprint.intersects(&self.player.body.aabb()) {
                return false;
            }
            for dx in 0..3 {
                if !self
                    .world
                    .get_tile(TilePos::new(origin.x + dx, origin.y + 2))
                    .is_some_and(|t| t.supports_floor_furniture())
                {
                    return false;
                }
                for dy in 0..2 {
                    if !self
                        .world
                        .get_tile(TilePos::new(origin.x + dx, origin.y + dy))
                        .is_some_and(|t| !t.is_active())
                    {
                        return false;
                    }
                }
            }
            for dy in 0..2 {
                for dx in 0..3 {
                    let p = TilePos::new(origin.x + dx, origin.y + dy);
                    let mut tile = self.world.get_tile(p).unwrap();
                    tile.set_active(true);
                    tile.tile_id = 17;
                    tile.frame_x = (dx * 18) as i16;
                    tile.frame_y = (dy * 18) as i16;
                    tile.set_slope(terraria_core::types::SlopeType::None);
                    tile.set_in_active(false);
                    tile.tile_color = 0;
                    tile._padding[0] &= !0x0a;
                    self.world.set_tile(p, tile);
                }
            }
        }
        self.player.inventory.consume_item(id, 1);
        self.player.item_animation_ticks = 15;
        self.audio.play(SoundId::Dig);
        true
    }

    pub fn fire_wooden_bow(&mut self, cursor: WorldPos, tick: u64) -> bool {
        let Some((in_ammo_slot, slot, ammo)) = self
            .player
            .inventory
            .ammo
            .iter()
            .enumerate()
            .map(|(slot, item)| (true, slot, item))
            .chain(
                self.player
                    .inventory
                    .slots
                    .iter()
                    .enumerate()
                    .map(|(slot, item)| (false, slot, item)),
            )
            .find(|(_, _, i)| i.stack > 0 && matches!(i.id.0, 40 | 41 | 47 | 51))
            .map(|(source, slot, i)| (source, slot, i.id))
        else {
            return false;
        };
        let Some(weapon) = self
            .item_registry
            .get(self.player.inventory.active_item().id)
            .filter(|_| matches!(self.player.inventory.active_item().id.0, 39 | 655 | 923))
        else {
            return false;
        };
        let arrow = self.item_registry.get(ammo).unwrap();
        let mods = self.player.equipment_stat_modifiers();
        let damage = ((weapon.damage + arrow.damage) as f32
            * mods.ranged_damage_mult
            * mods.all_damage_mult)
            .round() as i32;
        let speed = weapon.shoot_speed + arrow.shoot_speed;
        let knockback = weapon.knockback + arrow.knockback;
        let projectile = terraria_core::ids::ProjectileId(arrow.shoot.unwrap_or(1));
        let delay = weapon.use_time;
        let aim = (cursor.0 - self.player.center()).normalize_or_zero();
        let aim = if aim == Vec2::ZERO { Vec2::X } else { aim };
        let save_ammo = (terraria_items::loot::mix_seed(tick) >> 16) % 100
            < (mods.ammo_conservation_chance * 100.0) as u64;
        if !save_ammo {
            let stack = if in_ammo_slot {
                &mut self.player.inventory.ammo[slot]
            } else {
                &mut self.player.inventory.slots[slot]
            };
            stack.stack -= 1;
            if stack.stack == 0 {
                *stack = Item::EMPTY;
            }
        }
        let id = self.entities.spawn_arrow(
            EntityId(0),
            WorldPos(self.player.center()),
            aim * speed,
            damage,
            knockback,
        );
        {
            let p = self
                .entities
                .projectiles
                .iter_mut()
                .find(|p| p.id == id)
                .unwrap();
            p.configure_arrow(projectile);
        }
        self.player.direction = if aim.x < 0.0 {
            terraria_core::types::Direction::Left
        } else {
            terraria_core::types::Direction::Right
        };
        self.player.item_animation_ticks = delay;
        self.audio.play(SoundId::BowShoot);
        true
    }

    pub fn prepare_evil_crafting_capture(
        &mut self,
        arrows: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        self.world_header.max_tiles_x = 160;
        self.world_header.max_tiles_y = 100;
        self.world_header.surface_layer = 65.0;
        self.player.inventory = Inventory::new();
        self.player.body.position = WorldPos::new(1280.0, 55.0 * 16.0 - 42.0);
        for y in 55..60 {
            for x in 50..=110 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), t);
            }
        }
        for dx in 0..2 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = if arrows { 16 } else { 18 };
            t.frame_x = dx * 18;
            t.frame_y = 0;
            self.world.set_tile(TilePos::new(75 + i32::from(dx), 54), t);
        }
        camera.position = WorldPos(self.player.center());
        camera.set_zoom(3.0);
        if arrows {
            self.player.inventory.slots[0] = Item::new(ItemId(39), 1);
            self.player.inventory.ammo[0] = Item::new(ItemId(40), 20);
            self.player.inventory.slots[1] = Item::new(ItemId(69), 1);
            let mut input = InputState {
                mouse_left: true,
                show_crafting: true,
                cursor_screen_pos: Vec2::new(50.0, 105.0),
                ..Default::default()
            };
            self.tick(1, &PlayerInput::idle(), &mut input, camera);
            if self.player.inventory.count_item(ItemId::UNHOLY_ARROW) != 5
                || self.player.inventory.count_item(ItemId(40)) != 15
                || self.player.inventory.count_item(ItemId(69)) != 0
            {
                return Err("Unholy Arrow UI recipe did not consume its ammo/material".into());
            }
            if let Some(ammo_slot) = self
                .player
                .inventory
                .ammo
                .iter()
                .enumerate()
                .skip(1)
                .find_map(|(idx, i)| (i.id == ItemId::UNHOLY_ARROW && i.stack > 0).then_some(idx))
            {
                self.player.inventory.ammo.swap(0, ammo_slot);
            } else if let Some(slot) = self
                .player
                .inventory
                .slots
                .iter()
                .position(|i| i.id == ItemId::UNHOLY_ARROW && i.stack > 0)
            {
                std::mem::swap(
                    &mut self.player.inventory.ammo[0],
                    &mut self.player.inventory.slots[slot],
                );
            }
            self.tick(2, &PlayerInput::idle(), &mut InputState::default(), camera);
            input = InputState {
                mouse_left: true,
                cursor_screen_pos: camera
                    .world_to_screen(WorldPos(self.player.center() + Vec2::new(200.0, -20.0))),
                ..Default::default()
            };
            self.tick(3, &PlayerInput::idle(), &mut input, camera);
            if self.player.inventory.count_item(ItemId::UNHOLY_ARROW) != 4
                || self.player.inventory.count_item(ItemId(40)) != 15
                || !self
                    .entities
                    .projectiles
                    .iter()
                    .any(|p| p.proj_type.0 == 4 && p.penetrations == 5 && p.damage == 16)
            {
                return Err("Crafted Unholy Arrow failed ordinary bow input".into());
            }
            for tick in 4..=13 {
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
            }
            self.entities.status("Unholy Arrows: crafted at anvil through UI, real ammunition use, native piercing arrow (unsaved fixture)");
        } else {
            for (slot, id, count) in [
                (0, 3, 5),
                (1, 61, 7),
                (2, 836, 8),
                (3, 619, 2),
                (4, 911, 2),
                (5, 8, 3),
            ] {
                self.player.inventory.slots[slot] = Item::new(ItemId(id), count);
            }
            let stations =
                RecipeRegistry::detect_nearby_stations(&self.world, self.player.body.position);
            let recipe = self
                .crafting_registry
                .available_recipes(&self.player.inventory, &stations)
                .into_iter()
                .find(|r| r.result.id.0 == 33)
                .ok_or("Mixed Stone Furnace recipe is unavailable")?;
            if !self
                .crafting_registry
                .craft(recipe, &mut self.player.inventory, &stations, 9999)
            {
                return Err("Mixed Stone Furnace crafting failed".into());
            }
            let slot = self
                .player
                .inventory
                .slots
                .iter()
                .position(|i| i.id.0 == 33 && i.stack == 1)
                .ok_or("Crafted Furnace missing")?;
            self.player.inventory.select_slot(slot);
            let p = TilePos::new(84, 54);
            let mut input = InputState {
                mouse_left: true,
                cursor_screen_pos: camera.world_to_screen(p.to_world_top_left()),
                ..Default::default()
            };
            self.tick(1, &PlayerInput::idle(), &mut input, camera);
            if self.player.inventory.count_item(ItemId(33)) != 0
                || !self
                    .world
                    .get_tile(p)
                    .is_some_and(|t| t.is_active() && t.tile_id == 17)
            {
                return Err("Crafted Furnace failed ordinary placement input".into());
            }
            self.entities.status("Furnace: mixed stone + Ebonwood/Shadewood, real placement and native 3x2 object (unsaved fixture)");
        }
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_wood_materials_place_from_both_inputs_and_mine_back_to_the_same_item() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_wood_material_capture(&mut camera).unwrap();
        for (item, x) in [
            (619, 76),
            (620, 77),
            (621, 78),
            (911, 79),
            (1729, 82),
            (2503, 83),
            (2504, 84),
            (5215, 85),
        ] {
            let pos = TilePos::new(x, 54);
            assert_eq!(
                state.tile_interaction.mine_tile(&state.world, pos, 1000, 0),
                Some((ItemId(item), 1))
            );
            assert!(!state.world.get_tile(pos).unwrap().is_active());
            assert_eq!(
                state.tile_interaction.mine_tile(&state.world, pos, 1000, 0),
                None
            );
            assert_eq!(state.player.inventory.count_item(ItemId(item)), 1);
        }
    }

    #[test]
    fn evil_crafting_captures_use_real_materials_ui_ammunition_and_placement() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for arrows in [false, true] {
            state
                .prepare_evil_crafting_capture(arrows, &mut camera)
                .unwrap();
        }
    }

    #[test]
    fn furnace_placement_rejects_obstruction_support_loss_and_player_overlap_then_recovers_one_object(
    ) {
        for dy in 0..2 {
            for dx in 0..3 {
                let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
                let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
                state
                    .prepare_evil_crafting_capture(false, &mut camera)
                    .unwrap();
                let p = TilePos::new(83 + dx, 53 + dy);
                assert_eq!(
                    state.tile_interaction.mine_tile(&state.world, p, 1000, 0),
                    Some((ItemId(33), 1))
                );
                for y in 53..=54 {
                    for x in 83..=85 {
                        assert!(!state
                            .world
                            .get_tile(TilePos::new(x, y))
                            .unwrap()
                            .is_active());
                    }
                }
                state.player.inventory.slots[0] = Item::new(ItemId(33), 1);
                state.player.inventory.select_slot(0);
                let support = TilePos::new(84, 55);
                let existing = state.world.get_tile(support).unwrap();
                state.world.set_tile(support, Tile::EMPTY);
                assert!(!state.place_evil_crafting_material(ItemId(33), TilePos::new(84, 54)));
                assert_eq!(state.player.inventory.count_item(ItemId(33)), 1);
                state.world.set_tile(support, existing);
                let obstruction = TilePos::new(84, 54);
                let before = state.world.get_tile(obstruction).unwrap();
                let mut solid = before;
                solid.set_active(true);
                solid.tile_id = 1;
                state.world.set_tile(obstruction, solid);
                assert!(!state.place_evil_crafting_material(ItemId(33), TilePos::new(84, 54)));
                state.world.set_tile(obstruction, before);
                let pos = state.player.body.position;
                state.player.body.position = WorldPos::new(84.0 * 16.0, 54.0 * 16.0 - 20.0);
                assert!(!state.place_evil_crafting_material(ItemId(33), TilePos::new(84, 54)));
                state.player.body.position = pos;
                let mut input = InputState {
                    mouse_right: true,
                    cursor_screen_pos: camera
                        .world_to_screen(TilePos::new(84, 54).to_world_top_left()),
                    ..Default::default()
                };
                state.tick(2, &PlayerInput::idle(), &mut input, &camera);
                assert_eq!(state.player.inventory.count_item(ItemId(33)), 0);
                state
                    .tile_interaction
                    .mine_tile(&state.world, support, 1000, 0);
                assert_eq!(
                    state
                        .tile_interaction
                        .detached_drops
                        .iter()
                        .filter(|(_, id)| id.0 == 33)
                        .count(),
                    1
                );
                assert!(!state
                    .world
                    .get_tile(TilePos::new(83, 53))
                    .unwrap()
                    .is_active());
            }
        }
    }

    #[test]
    fn unholy_arrows_hit_five_targets_with_falloff_and_the_last_hit_still_respects_immunity() {
        let mut state = EngineState::with_world(30, 30, Arc::new(WorldMap::new(160, 120)));
        state.player.inventory = Inventory::new();
        let position = WorldPos::new(1400.0, 800.0);
        let mut ids = Vec::new();
        for _ in 0..6 {
            let id = state.entities.spawn_skeleton(position);
            let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            npc.hp = 1000;
            npc.max_hp = 1000;
            npc.defense = 0;
            ids.push(id);
        }
        let shot = state
            .entities
            .spawn_arrow(EntityId(0), position, Vec2::ZERO, 100, 0.0);
        let arrow = state.entities.projectiles.last_mut().unwrap();
        arrow.proj_type = terraria_core::ids::ProjectileId(4);
        arrow.penetrations = 5;
        arrow.body.gravity = 0.0;
        state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &Camera2D::new(Vec2::new(1600.0, 900.0)),
        );
        let mut damage = 100;
        for (index, id) in ids.iter().enumerate() {
            let npc = state.entities.npcs.iter().find(|n| n.id == *id).unwrap();
            if index < 5 {
                let critical = state.player.roll_critical_hit(
                    terraria_items::loot::mix_seed(
                        1u64.rotate_left(32) ^ u64::from(id.0) ^ u64::from(shot.0),
                    ),
                    false,
                );
                assert_eq!(
                    npc.hp,
                    1000 - CombatSolver::calculate_damage(
                        damage,
                        0,
                        GameDifficulty::Classic,
                        critical
                    )
                );
                damage = (damage as f32 * 0.95).floor() as i32;
            } else {
                assert_eq!(npc.hp, 1000);
            }
        }
        assert!(!state.entities.projectiles.iter().any(|p| p.id == shot));
        let id = ids[5];
        let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
        npc.invulnerable_ticks = 20;
        let pos = npc.body.position;
        state.entities.npcs.retain(|n| n.id == id);
        state
            .entities
            .spawn_arrow(EntityId(0), pos, Vec2::ZERO, 100, 0.0);
        let arrow = state.entities.projectiles.last_mut().unwrap();
        arrow.proj_type = terraria_core::ids::ProjectileId(4);
        arrow.penetrations = 1;
        state.tick(
            2,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &Camera2D::new(Vec2::new(1600.0, 900.0)),
        );
        assert_eq!(state.entities.npcs[0].hp, 1000);
    }

    #[test]
    fn furnace_placement_accepts_platforms_and_rejects_tables() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        state.player.inventory = Inventory::new();
        state.player.body.position = WorldPos::new(1280.0, 55.0 * 16.0 - 42.0);
        state.player.inventory.slots[0] = Item::new(ItemId(33), 2);
        state.player.inventory.select_slot(0);

        for x in 83..=85 {
            let mut table = Tile::EMPTY;
            table.set_active(true);
            table.tile_id = 14;
            state.world.set_tile(TilePos::new(x, 55), table);
        }
        assert!(!state.place_evil_crafting_material(ItemId(33), TilePos::new(84, 54)));
        assert_eq!(state.player.inventory.count_item(ItemId(33)), 2);

        for x in 83..=85 {
            let mut platform = Tile::EMPTY;
            platform.set_active(true);
            platform.tile_id = 19;
            state.world.set_tile(TilePos::new(x, 55), platform);
        }
        assert!(state.place_evil_crafting_material(ItemId(33), TilePos::new(84, 54)));
        assert_eq!(state.player.inventory.count_item(ItemId(33)), 1);
        assert!(state
            .world
            .get_tile(TilePos::new(84, 54))
            .is_some_and(|t| t.is_active() && t.tile_id == 17));
    }

    #[test]
    fn bottle_powders_and_altar_recipes_craft_through_crafting_ui() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.player.inventory = Inventory::new();
        state.player.body.position = WorldPos::new(80.0 * 16.0, 55.0 * 16.0 - 42.0);
        for x in 75..=85 {
            let mut stone = Tile::EMPTY;
            stone.set_active(true);
            stone.tile_id = 1;
            state.world.set_tile(TilePos::new(x, 55), stone);
        }
        let station_pos = TilePos::new(78, 54);
        let mut tick = 1u64;

        let click_craft = |state: &mut EngineState, tick: &mut u64, item_id: i32| {
            state.crafting_ui.offset = 0;
            let row = state
                .crafting_view()
                .rows
                .iter()
                .position(|r| r.item.0 == item_id)
                .unwrap_or_else(|| panic!("Item {item_id} recipe missing from crafting UI"));
            let mut input = InputState {
                show_crafting: true,
                mouse_left: true,
                cursor_screen_pos: Vec2::new(50.0, 105.0 + row as f32 * 32.0),
                ..Default::default()
            };
            state.tick(*tick, &PlayerInput::idle(), &mut input, &camera);
            *tick += 1;
            input.mouse_left = false;
            for _ in 0..16 {
                state.tick(*tick, &PlayerInput::idle(), &mut input, &camera);
                *tick += 1;
            }
        };

        // 1. Bottle (31) = 1 Glass (170) -> 2 at Furnace (17)
        let mut furnace = Tile::EMPTY;
        furnace.set_active(true);
        furnace.tile_id = 17;
        state.world.set_tile(station_pos, furnace);
        state.player.inventory.slots[0] = Item::new(ItemId(170), 1);
        click_craft(&mut state, &mut tick, 31);
        assert_eq!(state.player.inventory.count_item(ItemId(31)), 2);
        assert_eq!(state.player.inventory.count_item(ItemId(170)), 0);

        // 2. Vile Powder (67) & Vicious Powder (2886) = 1 mushroom -> 5 at Placed Bottle (13)
        let mut placed_bottle = Tile::EMPTY;
        placed_bottle.set_active(true);
        placed_bottle.tile_id = 13;
        state.world.set_tile(station_pos, placed_bottle);
        state.player.inventory.slots[1] = Item::new(ItemId(60), 1);
        state.player.inventory.slots[2] = Item::new(ItemId(2887), 1);
        click_craft(&mut state, &mut tick, 67);
        click_craft(&mut state, &mut tick, 2886);
        assert_eq!(state.player.inventory.count_item(ItemId(67)), 5);
        assert_eq!(state.player.inventory.count_item(ItemId(2886)), 5);

        // 3. Suspicious Looking Eye (43) must NOT craft at Work Bench (18), only Altar (26)
        let mut bench = Tile::EMPTY;
        bench.set_active(true);
        bench.tile_id = 18;
        state.world.set_tile(station_pos, bench);
        state.player.inventory.slots[3] = Item::new(ItemId(38), 6);
        assert!(state
            .crafting_view()
            .rows
            .iter()
            .all(|r| r.item != ItemId::SUSPICIOUS_LOOKING_EYE));

        // 4. Altar (26): Suspicious Looking Eye (43), Worm Food (70), Bloody Spine (1331)
        let mut altar = Tile::EMPTY;
        altar.set_active(true);
        altar.tile_id = 26;
        state.world.set_tile(station_pos, altar);
        state.player.inventory.slots[4] = Item::new(ItemId(67), 30);
        state.player.inventory.slots[5] = Item::new(ItemId(68), 15);
        state.player.inventory.slots[6] = Item::new(ItemId(2886), 30);
        state.player.inventory.slots[7] = Item::new(ItemId(1330), 15);
        for target in [43, 70, 1331] {
            click_craft(&mut state, &mut tick, target);
            assert_eq!(state.player.inventory.count_item(ItemId(target)), 1);
        }
    }
}
