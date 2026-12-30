//! Unsaved crater and explosive integration fixtures using ordinary world interactions.
use super::*;

impl EngineState {
    pub fn prepare_meteor_terrain_capture(
        &mut self,
        variant: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        if variant == 0 {
            *self = Self::with_world(20, 60, Arc::new(WorldMap::new(400, 160)));
            self.world_header.max_tiles_x = 400;
            self.world_header.max_tiles_y = 160;
            self.world_header.surface_layer = 60.0;
            self.world_header.spawn_tile = TilePos::new(20, 60);
            self.world_header.downed_boss_2 = true;
            self.world_header.spawn_meteor = true;
            for y in 60..160 {
                for x in 0..400 {
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 1;
                    tile.set_slope(terraria_core::types::SlopeType::HalfBrick);
                    tile.tile_color = 25;
                    tile.wall_id = 2;
                    tile.wall_color = 12;
                    tile._padding[0] = 0x1e;
                    tile.wire_flags = 15;
                    self.world.set_tile(TilePos::new(x, y), tile);
                }
            }
            if !self.try_land_meteor(12345) {
                return Err("No crater in painted terrain fixture".into());
            }
            let impact = self.last_meteor_impact.ok_or("Missing crater center")?;
            for y in 60..=impact.y + 12 {
                for x in impact.x - 12..=impact.x + 12 {
                    if (x - impact.x).pow(2) + (y - impact.y).pow(2) > 144 {
                        continue;
                    }
                    let t = self.world.get_tile(TilePos::new(x, y)).unwrap();
                    if t.tile_color != 0
                        || t.wall_id != 0
                        || t.wall_color != 0
                        || t._padding[0] != 0
                        || t.wire_flags != 15
                        || t.slope() != terraria_core::types::SlopeType::None
                    {
                        return Err("Crater inherited replaced tile metadata".into());
                    }
                }
            }
            self.player.body.position =
                WorldPos::new((impact.x - 16) as f32 * 16.0, 60.0 * 16.0 - 42.0);
            self.player.body.velocity = Vec2::ZERO;
            camera.position = WorldPos::new(impact.x as f32 * 16.0, (impact.y - 4) as f32 * 16.0);
            camera.set_zoom(2.5);
            self.entities.status("Meteor crater: replaced slopes, paint, coatings and walls cleared; wires preserved (unsaved fixture)");
        } else {
            self.prepare_hot_block_capture(true, camera)?;
            self.entities.status_messages.clear();
            self.world_header.hard_mode = variant == 2;
            self.player.body.position = WorldPos::new(76.0 * 16.0, 50.0 * 16.0 - 42.0);
            for y in 50..55 {
                for x in 50..=110 {
                    let p = TilePos::new(x, y);
                    let mut t = self.world.get_tile(p).unwrap();
                    t.tile_id = if x <= 84 { 37 } else { 56 };
                    t.wall_id = 2;
                    t.wall_color = 12;
                    t._padding[0] = 0x14;
                    t.wire_flags = 15;
                    self.world.set_tile(p, t);
                }
            }
            // A complete altar overlaps the blast; its supports must stay intact.
            for dy in 0..2 {
                for dx in 0..3 {
                    let mut t = Tile::EMPTY;
                    t.set_active(true);
                    t.tile_id = 26;
                    t.frame_x = (dx * 18) as i16;
                    t.frame_y = (dy * 18) as i16;
                    self.world.set_tile(TilePos::new(82 + dx, 48 + dy), t);
                }
            }
            let center = TilePos::new(84, 52);
            let id = self.entities.spawn_explosive(
                ItemId::BOMB,
                WorldPos(center.to_world_top_left().0 + Vec2::splat(8.0)),
                Vec2::ZERO,
            );
            let blast = self
                .entities
                .projectiles
                .iter_mut()
                .find(|p| p.id == id)
                .unwrap();
            blast.lifetime_ticks = 1;
            self.detonate_explosives(61);
            for x in 82..=84 {
                if !self
                    .world
                    .get_tile(TilePos::new(x, 50))
                    .unwrap()
                    .is_active()
                {
                    return Err("Explosion removed an altar support".into());
                }
            }
            let ore = self
                .entities
                .items
                .iter()
                .filter(|i| i.item.id == ItemId::METEORITE)
                .map(|i| i.item.stack)
                .sum::<i32>();
            let obsidian = self
                .entities
                .items
                .iter()
                .filter(|i| i.item.id == ItemId(173))
                .map(|i| i.item.stack)
                .sum::<i32>();
            if obsidian == 0
                || (ore > 0) != self.world_header.hard_mode
                || self.world.get_tile(center).unwrap().is_active() == self.world_header.hard_mode
            {
                return Err("Meteor/Obsidian explosive progression or reward gate failed".into());
            }
            if !self.world.get_tile(TilePos::new(85, 52)).is_some_and(|t| {
                !t.is_active()
                    && t.wall_id == 2
                    && t.wall_color == 12
                    && t._padding[0] == 0x14
                    && t.wire_flags == 15
            }) {
                return Err("Foreground blast changed preserved wall/wire metadata".into());
            }
            self.entities.status(if self.world_header.hard_mode {"Hardmode blast: Meteorite and Obsidian recovered, altar supports protected (unsaved fixture)"} else {"Pre-Hardmode blast: Meteorite protected, Obsidian recovered, altar supports protected (unsaved fixture)"});
            camera.position = WorldPos::new(82.0 * 16.0, 48.0 * 16.0);
            camera.set_zoom(3.0);
        }
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meteor_impact_metadata_survives_a_full_in_memory_world_roundtrip() {
        let mut state = EngineState::with_world(20, 60, Arc::new(WorldMap::new(400, 160)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_meteor_terrain_capture(0, &mut camera)
            .unwrap();
        let world = TerrariaWorld {
            header: state.world_header.clone(),
            map: WorldMap::new(400, 160),
            chests: vec![],
            signs: vec![],
            entities: vec![],
            town_npcs: vec![],
            rooms: vec![],
        };
        for y in 0..160 {
            for x in 0..400 {
                let p = TilePos::new(x, y);
                world.map.set_tile(p, state.world.get_tile(p).unwrap());
            }
        }
        let mut bytes = std::io::Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut bytes, &world).unwrap();
        bytes.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut bytes).unwrap();
        let center = state.last_meteor_impact.unwrap();
        for y in center.y - 12..=center.y + 12 {
            for x in center.x - 12..=center.x + 12 {
                let p = TilePos::new(x, y);
                let mut expected = world.map.get_tile(p).unwrap();
                // Frames on ordinary terrain are regenerated by the runtime, not serialized.
                expected.frame_x = -1;
                expected.frame_y = -1;
                assert_eq!(loaded.map.get_tile(p), Some(expected));
            }
        }
        assert!(!loaded.header.spawn_meteor);
        assert!(loaded.header.downed_boss_2);
    }

    #[test]
    fn bombs_recover_obsidian_and_only_hardmode_meteor_without_breaking_altar_support() {
        let mut state = EngineState::with_world(80, 50, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for variant in [1, 2] {
            state
                .prepare_meteor_terrain_capture(variant, &mut camera)
                .unwrap();
            let items = state.entities.items.len();
            state.detonate_explosives(62);
            assert_eq!(
                state.entities.items.len(),
                items,
                "A spent bomb must not award items again"
            );
            assert_eq!(state.respawn_count, 0);
        }
    }
}
