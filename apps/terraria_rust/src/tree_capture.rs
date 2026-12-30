//! In-memory evil tree harvest through ordinary axe input and item pickup.
use super::*;

impl EngineState {
    pub fn prepare_evil_bow_capture(
        &mut self,
        crimson: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_evil_tree_capture(crimson, camera)?;
        let wood = ItemId(if crimson { 911 } else { 619 });
        let bow = ItemId(if crimson { 923 } else { 655 });
        let before = self.player.inventory.count_item(wood);
        // This bounded acquisition fixture supplies its station and finite ammo.
        // The bow's material itself must come from the preceding real tree harvest.
        let station = TilePos::new(self.player.body.position.to_tile_pos().x - 3, 54);
        for dx in 0..2 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 18;
            tile.frame_x = (dx * 18) as i16;
            tile.frame_y = 0;
            self.world
                .set_tile(TilePos::new(station.x + dx, station.y), tile);
        }
        self.player.inventory.ammo[0] = Item::new(ItemId(40), 20);
        self.tick(
            200,
            &PlayerInput::idle(),
            &mut InputState::default(),
            camera,
        );
        let view = self.crafting_view();
        let row = view
            .rows
            .iter()
            .position(|r| r.item == bow)
            .ok_or("Harvested wood bow recipe is not visible")?;
        self.tick(
            201,
            &PlayerInput::idle(),
            &mut InputState {
                show_crafting: true,
                mouse_left: true,
                cursor_screen_pos: Vec2::new(50.0, 105.0 + row as f32 * 32.0),
                ..Default::default()
            },
            camera,
        );
        if self.player.inventory.count_item(bow) != 1
            || self.player.inventory.count_item(wood) != before - 10
        {
            return Err("Evil wood bow UI crafting did not consume ten harvested wood".into());
        }
        let slot = self
            .player
            .inventory
            .slots
            .iter()
            .position(|i| i.id == bow)
            .ok_or("Crafted bow is missing")?;
        self.player.inventory.select_slot(slot);
        self.tick(
            202,
            &PlayerInput::idle(),
            &mut InputState::default(),
            camera,
        );
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera
                .world_to_screen(WorldPos(self.player.center() + Vec2::new(200.0, -20.0))),
            ..Default::default()
        };
        self.tick(203, &PlayerInput::idle(), &mut input, camera);
        if input.mine_cooldown != 28
            || self.player.inventory.count_item(ItemId(40)) != 19
            || !self
                .entities
                .projectiles
                .iter()
                .any(|p| p.active && p.proj_type.0 == 1 && p.damage == 13)
        {
            return Err("Evil wood bow failed real firing, cadence or ammunition checks".into());
        }
        for tick in 204..=209 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        self.entities.status_messages.clear();
        self.entities.status(if crimson {"Shadewood Bow: real tree harvest, UI crafting and bow input; supplied station/ammo (unsaved fixture)"} else {"Ebonwood Bow: real tree harvest, UI crafting and bow input; supplied station/ammo (unsaved fixture)"});
        self.recompute_lighting();
        Ok(())
    }

    pub fn prepare_evil_tree_capture(
        &mut self,
        crimson: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_evil_crafting_capture(false, camera)?;
        self.player.inventory = Inventory::new();
        self.player.inventory.slots[0] = Item::new(ItemId::COPPER_AXE, 1);
        for x in 50..=110 {
            let mut ground = self.world.get_tile(TilePos::new(x, 55)).unwrap();
            ground.tile_id = if crimson { 199 } else { 23 };
            ground.frame_x = -1;
            ground.frame_y = -1;
            self.world.set_tile(TilePos::new(x, 55), ground);
        }
        for x in 75..=86 {
            for y in 53..=54 {
                self.world.set_tile(TilePos::new(x, y), Tile::EMPTY);
            }
        }
        for x in [74, 84] {
            let mut tree = Tile::EMPTY;
            tree.set_active(true);
            tree.tile_id = 5;
            tree.frame_x = 0;
            tree.frame_y = 44;
            for y in 45..55 {
                self.world.set_tile(TilePos::new(x, y), tree);
            }
            tree.frame_x = 22;
            tree.frame_y = 198;
            self.world.set_tile(TilePos::new(x, 45), tree);
            tree.frame_x = 44;
            tree.frame_y = 198;
            self.world.set_tile(TilePos::new(x - 1, 48), tree);
            tree.frame_x = 66;
            tree.frame_y = 220;
            self.world.set_tile(TilePos::new(x + 1, 49), tree);
        }
        self.tick(2, &PlayerInput::idle(), &mut InputState::default(), camera);
        let target = TilePos::new(84, 54);
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera.world_to_screen(target.to_world_center()),
            ..Default::default()
        };
        let mut harvested_at = 2;
        for tick in 3..=242 {
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            if !self.world.get_tile(target).unwrap().is_active() {
                harvested_at = tick;
                break;
            }
        }
        if self.world.get_tile(target).unwrap().is_active() {
            return Err("Ordinary axe input failed to fell the evil tree".into());
        }
        let wood = ItemId(if crimson { 911 } else { 619 });
        for tick in harvested_at + 1..=harvested_at + 60 {
            self.tick(
                tick,
                &PlayerInput::new(
                    if self.player.inventory.count_item(wood) < 10 {
                        1.0
                    } else {
                        0.0
                    },
                    false,
                    false,
                ),
                &mut InputState::default(),
                camera,
            );
        }
        if self.player.inventory.count_item(wood) < 10
            || self.player.inventory.count_item(ItemId::WOOD) != 0
        {
            return Err("Felled evil tree did not yield and collect its own wood".into());
        }
        if !self
            .world
            .get_tile(TilePos::new(74, 45))
            .is_some_and(|t| t.is_active() && t.tile_id == 5)
        {
            return Err("Harvest removed the neighboring tree".into());
        }
        self.player.inventory.select_slot(0);
        camera.position = WorldPos::new(80.0 * 16.0, 50.0 * 16.0);
        camera.set_zoom(3.0);
        self.entities.status_messages.clear();
        self.entities.status(if crimson {"Crimson tree: native trunk/branches/crown, real axe harvest and Shadewood pickup (unsaved fixture)"} else {"Corruption tree: native trunk/branches/crown, real axe harvest and Ebonwood pickup (unsaved fixture)"});
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evil_trees_harvest_and_collect_their_own_wood_through_normal_input() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for crimson in [false, true] {
            state
                .prepare_evil_tree_capture(crimson, &mut camera)
                .unwrap();
        }
    }

    #[test]
    fn harvested_evil_wood_crafts_and_fires_its_bow_with_the_correct_stats_and_cost() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for crimson in [false, true] {
            state
                .prepare_evil_bow_capture(crimson, &mut camera)
                .unwrap();
        }
    }
}
