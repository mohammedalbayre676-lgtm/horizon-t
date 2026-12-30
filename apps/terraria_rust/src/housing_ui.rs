//! Housing feedback retains the validator's typed suitability result.
use super::*;

impl EngineState {
    pub fn housing_query_view(&self) -> Option<(TilePos, &str, bool)> {
        self.housing_query_mode.then_some(())?;
        Some((
            self.housing_query_tile?,
            self.housing_feedback.as_deref()?,
            self.housing_query_suitable,
        ))
    }

    pub fn prepare_housing_wall_capture(
        &mut self,
        show_valid: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(153, 98, WorldMap::new(400, 180));
        self.world_header.max_tiles_x = 400;
        self.world_header.max_tiles_y = 180;
        self.world_header.surface_layer = 110.0;
        self.world_header.rock_layer = 140.0;
        self.player.body.position = WorldPos::new(153.0 * 16.0, 100.0 * 16.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        for x in 0..400 {
            for y in 100..105 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        for (left, wall) in [(150, 4), (170, 3)] {
            for y in 90..=100 {
                for x in left..=left + 14 {
                    let mut tile = Tile::EMPTY;
                    tile.wall_id = wall;
                    if y == 90 || y == 100 || x == left || x == left + 14 {
                        tile.set_active(true);
                        tile.tile_id = 30;
                    }
                    self.world.set_tile(TilePos::new(x, y), tile);
                }
            }
            for dy in 0..3 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 10;
                tile.wall_id = wall;
                tile.frame_x = 0;
                tile.frame_y = dy * 18;
                self.world
                    .set_tile(TilePos::new(left, 97 + i32::from(dy)), tile);
            }
            for (id, x, y, width, height) in [
                (14, left + 6, 98, 3, 2),
                (15, left + 4, 98, 1, 2),
                (4, left + 12, 93, 1, 1),
            ] {
                for dy in 0..height {
                    for dx in 0..width {
                        let mut tile = Tile::EMPTY;
                        tile.set_active(true);
                        tile.tile_id = id;
                        tile.wall_id = wall;
                        tile.frame_x = (dx * 18) as i16;
                        tile.frame_y = (dy * 18) as i16;
                        self.world.set_tile(TilePos::new(x + dx, y + dy), tile);
                    }
                }
            }
        }
        let safe = TilePos::new(157, 94);
        let unsafe_room = TilePos::new(177, 94);
        if !validate_housing(&self.world, safe).is_suitable()
            || validate_housing(&self.world, unsafe_room) != HousingSuitability::MissingWalls
        {
            return Err("Matched furnished rooms must differ only in safe-wall eligibility".into());
        }
        camera.position = WorldPos::new(167.0 * 16.0, 95.0 * 16.0);
        camera.set_zoom(2.0);
        let mut input = InputState {
            housing_query_toggle_requested: true,
            mouse_left: true,
            cursor_screen_pos: camera.world_to_screen(safe.to_world_top_left()),
            ..Default::default()
        };
        self.tick(1, &PlayerInput::idle(), &mut input, camera);
        if !self
            .housing_query_view()
            .is_some_and(|(_, _, suitable)| suitable)
        {
            return Err("Normal housing query did not retain the valid green result".into());
        }
        input.cursor_screen_pos = camera.world_to_screen(unsafe_room.to_world_top_left());
        self.tick(2, &PlayerInput::idle(), &mut input, camera);
        if self
            .housing_query_view()
            .is_none_or(|(_, _, suitable)| suitable)
        {
            return Err("Normal housing query did not retain the unsafe red result".into());
        }
        if show_valid {
            input.cursor_screen_pos = camera.world_to_screen(safe.to_world_top_left());
            self.tick(3, &PlayerInput::idle(), &mut input, camera);
            if !self
                .housing_query_view()
                .is_some_and(|(_, _, suitable)| suitable)
            {
                return Err("Valid housing capture lost its green query result".into());
            }
        }
        self.entities.status_messages.clear();
        self.entities.status("Left: safe Wood Walls, valid room. Right: unsafe Ebonstone Walls, invalid room (unsaved input fixture)");
        self.update_exploration(0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_housing_queries_preserve_validator_results_and_clear_the_view_when_toggled_off() {
        let mut state = EngineState::with_world(153, 98, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_housing_wall_capture(false, &mut camera)
            .unwrap();
        assert!(!state.housing_query_view().unwrap().2);
        assert_eq!(
            state.housing_feedback.as_deref(),
            Some("This room is missing valid background walls!")
        );
        state.tick(
            3,
            &PlayerInput::idle(),
            &mut InputState {
                housing_query_toggle_requested: true,
                ..Default::default()
            },
            &camera,
        );
        assert!(state.housing_query_view().is_none());
        assert!(!state.housing_query_suitable);
        state
            .prepare_housing_wall_capture(true, &mut camera)
            .unwrap();
        assert!(state.housing_query_view().unwrap().2);
        assert_eq!(
            state.housing_feedback.as_deref(),
            Some("This is valid housing.")
        );
    }

    #[test]
    fn housing_queries_surface_corrupted_sunflower_recovery_shadow_candle_non_bypass_and_graveyard()
    {
        let mut state = EngineState::with_world(153, 98, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_housing_wall_capture(true, &mut camera)
            .unwrap();

        // Replace the valid house's Torch (162, 93) with a lit Shadow Candle (tile 646):
        // Shadow Candle supplies housing light, but does NOT bypass evil-tile corruption.
        let mut candle = Tile::EMPTY;
        candle.set_active(true);
        candle.tile_id = 646;
        candle.wall_id = 4;
        candle.frame_x = 0;
        candle.frame_y = 0;
        state.world.set_tile(TilePos::new(162, 93), candle);

        // Place 330 Ebonstone tiles (>= 300 housing evil score threshold).
        let mut ebonstone = Tile::EMPTY;
        ebonstone.set_active(true);
        ebonstone.tile_id = 25;
        for i in 0..330 {
            state
                .world
                .set_tile(TilePos::new(190 + (i % 30), 88 + (i / 30)), ebonstone);
        }

        let safe = TilePos::new(157, 94);
        let query = || InputState {
            mouse_left: true,
            cursor_screen_pos: camera.world_to_screen(safe.to_world_top_left()),
            ..Default::default()
        };
        let mut input = query();
        state.tick(4, &PlayerInput::idle(), &mut input, &camera);
        assert!(!state.housing_query_view().unwrap().2);
        assert_eq!(
            state.housing_feedback.as_deref(),
            Some("This housing is corrupted.")
        );

        // 1 unactuated Sunflower subtracts 40 -> 330 - 40 = 290 < 300 (valid housing).
        let mut sunflower = Tile::EMPTY;
        sunflower.set_active(true);
        sunflower.tile_id = 27;
        sunflower.frame_x = 0;
        sunflower.frame_y = 0;
        state.world.set_tile(TilePos::new(167, 99), sunflower);

        let mut input = query();
        state.tick(5, &PlayerInput::idle(), &mut input, &camera);
        assert!(state.housing_query_view().unwrap().2);
        assert_eq!(
            state.housing_feedback.as_deref(),
            Some("This is valid housing.")
        );

        // Removing the Sunflower + adding 7 tombstones (28 cells) produces Graveyard feedback.
        state.world.set_tile(TilePos::new(167, 99), Tile::EMPTY);
        for i in 0..330 {
            state
                .world
                .set_tile(TilePos::new(190 + (i % 30), 88 + (i / 30)), Tile::EMPTY);
        }
        let mut tomb = Tile::EMPTY;
        tomb.set_active(true);
        tomb.tile_id = 85;
        for i in 0..28 {
            state.world.set_tile(TilePos::new(186 + i, 99), tomb);
        }

        let mut input = query();
        state.tick(6, &PlayerInput::idle(), &mut input, &camera);
        assert!(!state.housing_query_view().unwrap().2);
        assert_eq!(
            state.housing_feedback.as_deref(),
            Some("This housing is in a graveyard.")
        );
    }
}
