//! Unsaved complete-door input and NPC-bashing checks.
use super::*;

impl EngineState {
    pub fn try_toggle_door(&mut self, pos: TilePos) -> bool {
        if self.housing_query_mode {
            return false;
        }
        let Some(tile) = self.world.get_tile(pos) else {
            return false;
        };
        if tile.tile_id == 10 {
            terraria_world::doors::open(
                &self.world,
                pos,
                if self.player.center().x < (pos.x as f32 + 0.5) * 16.0 {
                    1
                } else {
                    -1
                },
            )
        } else if tile.tile_id == 11 {
            let mut blockers = vec![self.player.body.aabb()];
            blockers.extend(
                self.entities
                    .npcs
                    .iter()
                    .filter(|n| n.active && n.hp > 0)
                    .map(|n| n.body.aabb()),
            );
            terraria_world::doors::close(&self.world, pos, &blockers)
        } else {
            false
        }
    }

    fn fixture_door(&mut self, x: i32) {
        for y in 117..120 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = 10;
            t.frame_x = 0;
            t.frame_y = (y - 117) as i16 * 18;
            t.wall_id = 4;
            t.wall_color = 7;
            t.wire_flags = 15;
            t._padding[0] = 0x14;
            self.world.set_tile(TilePos::new(x, y), t);
        }
    }

    pub fn prepare_m11_door_capture(&mut self, camera: &mut Camera2D) -> Result<(), String> {
        self.prepare_event_arena(camera);
        camera.set_zoom(1.5);
        for x in 198..223 {
            let mut roof = Tile::EMPTY;
            roof.set_active(true);
            roof.tile_id = 30;
            self.world.set_tile(TilePos::new(x, 116), roof);
        }
        for x in [203, 205, 213] {
            self.fixture_door(x);
        }
        self.entities
            .spawn_goblin_peon(WorldPos::new(210.0 * 16.0, 1920.0 - 40.0));
        self.entities
            .spawn_blood_zombie(WorldPos::new(218.0 * 16.0, 1920.0 - 40.0));
        let mut input = InputState {
            mouse_right: true,
            cursor_screen_pos: camera.world_to_screen(WorldPos::new(203.5 * 16.0, 118.5 * 16.0)),
            ..Default::default()
        };
        for tick in 1..=200 {
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
        }
        for y in 117..120 {
            for (x, id) in [(203, 11), (213, 11)] {
                let t = self.world.get_tile(TilePos::new(x, y)).unwrap();
                if t.tile_id != id
                    || (t.wall_id, t.wall_color, t.wire_flags, t._padding[0] & 0x14)
                        != (4, 7, 15, 0x14)
                {
                    return Err(format!(
                        "Door {x},{y} or its background was corrupted: {t:?}"
                    ));
                }
            }
            let broken = self.world.get_tile(TilePos::new(205, y)).unwrap();
            if broken.is_active()
                || (
                    broken.wall_id,
                    broken.wall_color,
                    broken.wire_flags,
                    broken._padding[0] & 0x14,
                ) != (4, 7, 15, 0x14)
            {
                return Err(
                    "Peon did not break the complete door while preserving background".into(),
                );
            }
        }
        let doors = self.player.inventory.count_item(ItemId(25))
            + self
                .entities
                .items
                .iter()
                .filter(|i| i.item.id == ItemId(25))
                .map(|i| i.item.stack)
                .sum::<i32>();
        if doors != 1 || self.player.hp <= 0 {
            return Err(format!(
                "Door drop/survival check failed: {doors}, HP {}",
                self.player.hp
            ));
        }
        self.entities.status_messages.clear();
        self.entities.status("Doors: held RMB opens once; supplied Peon breaks one full door/drop; supplied Blood Zombie opens another (200 ordinary ticks, unsaved fixture)");
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_rmb_opens_once_and_fresh_press_closes_a_complete_door() {
        let mut s = EngineState::with_world(200, 120, Arc::new(WorldMap::new(400, 180)));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        s.prepare_event_arena(&mut c);
        s.fixture_door(203);
        let mut input = InputState {
            mouse_right: true,
            cursor_screen_pos: c.world_to_screen(WorldPos::new(203.5 * 16.0, 118.5 * 16.0)),
            ..Default::default()
        };
        for tick in 1..=31 {
            s.tick(tick, &PlayerInput::idle(), &mut input, &c);
        }
        assert_eq!(
            s.world.get_tile(TilePos::new(203, 118)).unwrap().tile_id,
            11
        );
        let map = WorldMap::new(400, 180);
        for y in 117..120 {
            for x in 203..205 {
                let p = TilePos::new(x, y);
                map.set_tile(p, s.world.get_tile(p).unwrap());
            }
        }
        let native = TerrariaWorld {
            header: s.world_header.clone(),
            map,
            chests: vec![],
            signs: vec![],
            entities: vec![],
            town_npcs: vec![],
            rooms: vec![],
        };
        let mut bytes = std::io::Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut bytes, &native).unwrap();
        bytes.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut bytes).unwrap();
        for y in 117..120 {
            for x in 203..205 {
                let p = TilePos::new(x, y);
                assert_eq!(loaded.map.get_tile(p), s.world.get_tile(p));
            }
        }
        input.mouse_right = false;
        s.tick(32, &PlayerInput::idle(), &mut input, &c);
        input.mouse_right = true;
        s.tick(33, &PlayerInput::idle(), &mut input, &c);
        for y in 117..120 {
            assert_eq!(s.world.get_tile(TilePos::new(203, y)).unwrap().tile_id, 10);
            assert!(!s.world.get_tile(TilePos::new(204, y)).unwrap().is_active());
        }
    }
    #[test]
    fn ordinary_physics_and_ai_bash_complete_doors_without_losing_background_or_duplicating_drops()
    {
        let mut s = EngineState::with_world(200, 120, Arc::new(WorldMap::new(400, 180)));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        s.prepare_m11_door_capture(&mut c).unwrap();
    }
}
