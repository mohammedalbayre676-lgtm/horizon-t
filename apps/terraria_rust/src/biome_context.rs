//! Cached player biome context follows tile movement and normal world mutations.
use super::*;
use std::sync::Weak;

#[derive(Default)]
pub struct BiomeContext {
    world: Weak<WorldMap>,
    tile: Option<TilePos>,
    revision: u64,
    refreshed_at: Option<u64>,
}

impl EngineState {
    pub fn refresh_player_biome(&mut self, tick: u64) {
        // Both biome scanning and scene effects (Shadow Candle, Tombstone Graveyard)
        // evaluate the 169x124 zone around the player's hitbox center tile.
        let tile = WorldPos(self.player.center()).to_tile_pos();
        let revision = self.world.biome_revision();
        let context = &self.biome_context;
        let periodic = tick.is_multiple_of(30) && context.refreshed_at != Some(tick);
        if periodic
            || context.tile != Some(tile)
            || context.revision != revision
            || context.world.as_ptr() != Arc::as_ptr(&self.world)
        {
            let scan = terraria_world::biome::scan_biomes(&self.world, tile);
            self.current_biome = scan.primary;
            self.current_meteorite = scan.meteorite;
            let effects = terraria_world::scene_effects::scan_scene_effects(&self.world, tile);
            self.current_shadow_candle = effects.shadow_candle;
            self.current_ecto_mist = effects.ecto_mist;
            self.biome_context = BiomeContext {
                world: Arc::downgrade(&self.world),
                tile: Some(tile),
                revision,
                refreshed_at: Some(tick),
            };
        }
    }

    pub fn prepare_biome_transition_capture(
        &mut self,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(184, 100, Arc::new(WorldMap::new(400, 300)));
        self.world_header.max_tiles_x = 400;
        self.world_header.max_tiles_y = 300;
        self.world_header.surface_layer = 120.0;
        self.world_header.rock_layer = 160.0;
        self.player.max_hp = 400;
        self.player.hp = 400;
        self.player.body.position = WorldPos::new(184.0 * 16.0, 100.0 * 16.0);
        self.player.body.velocity = Vec2::new(3.0, 0.0);
        for x in 0..400 {
            for y in 103..108 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        for x in 100..110 {
            for y in 90..120 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 25;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        self.refresh_player_biome(1);
        if self.current_biome != BiomeType::Corruption {
            return Err("Transition must begin at exactly 300 Corruption tiles".into());
        }
        self.summon_evil_boss(false);
        for tick in 1..=12 {
            self.tick(
                tick,
                &PlayerInput::new(1.0, false, false),
                &mut InputState::default(),
                camera,
            );
        }
        if self.current_biome != BiomeType::Forest
            || !self
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type.0 == 13 && n.biome_escape_ticks > 0)
        {
            return Err("Walking across the biome scan edge did not refresh before tick 30".into());
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(100.0, -20.0));
        camera.set_zoom(1.5);
        self.entities.status_messages.clear();
        self.entities.status("Biome edge: ordinary movement changed Corruption to Forest and triggered retreat within 12 ticks (unsaved fixture)");
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch(world: &WorldMap, id: u16) {
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = id;
        for x in 100..110 {
            for y in 90..120 {
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
    }

    #[test]
    fn crossing_the_scan_edge_refreshes_biome_before_the_periodic_tick() {
        let mut state = EngineState::with_world(184, 100, Arc::new(WorldMap::new(400, 300)));
        patch(&state.world, 25);
        state.player.body.position = WorldPos::new(184.0 * 16.0, 100.0 * 16.0);
        state.refresh_player_biome(1);
        assert_eq!(state.current_biome, BiomeType::Corruption);
        state.player.body.position.0.x += 16.0;
        state.refresh_player_biome(2);
        assert_eq!(state.current_biome, BiomeType::Forest);
    }

    #[test]
    fn a_stationary_biome_edit_updates_the_real_tick_and_retreat_without_waiting_half_a_second() {
        let mut state = EngineState::with_world(150, 90, Arc::new(WorldMap::new(300, 300)));
        state.world_header.rock_layer = 160.0;
        patch(&state.world, 25);
        state.player.body.position = WorldPos::new(150.0 * 16.0, 90.0 * 16.0);
        state.refresh_player_biome(1);
        assert_eq!(state.current_biome, BiomeType::Corruption);
        state.summon_evil_boss(false);
        let mut tile = state.world.get_tile(TilePos::new(100, 90)).unwrap();
        tile.tile_id = 1;
        state.world.set_tile(TilePos::new(100, 90), tile);
        state.tick(
            2,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &Camera2D::new(Vec2::new(1600.0, 900.0)),
        );
        assert_eq!(state.current_biome, BiomeType::Forest);
        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.active && n.npc_type.0 == 13 && n.biome_escape_ticks > 0));
    }

    #[test]
    fn replacing_the_world_refreshes_even_with_the_same_tile_and_revision_without_retaining_ownership(
    ) {
        let mut state = EngineState::with_world(150, 90, Arc::new(WorldMap::new(300, 300)));
        state.player.body.position = WorldPos::new(150.0 * 16.0, 90.0 * 16.0);
        patch(&state.world, 203);
        state.refresh_player_biome(1);
        assert_eq!(state.current_biome, BiomeType::Crimson);
        let revision = state.world.biome_revision();
        state.world = Arc::new(WorldMap::new(300, 300));
        patch(&state.world, 25);
        assert_eq!(state.world.biome_revision(), revision);
        state.refresh_player_biome(2);
        assert_eq!(state.current_biome, BiomeType::Corruption);
        assert_eq!(Arc::strong_count(&state.world), 1);
    }

    #[test]
    fn periodic_refresh_still_detects_legacy_raw_chunk_mutations() {
        let mut state = EngineState::with_world(150, 90, Arc::new(WorldMap::new(300, 300)));
        state.player.body.position = WorldPos::new(150.0 * 16.0, 90.0 * 16.0);
        patch(&state.world, 25);
        state.refresh_player_biome(1);
        assert_eq!(state.current_biome, BiomeType::Corruption);
        let pos = TilePos::new(100, 90);
        let chunk = state.world.get_chunk(pos.to_chunk_pos()).unwrap();
        let mut chunk = chunk.write();
        let (x, y) = pos.local_in_chunk();
        chunk.tiles[y * 32 + x].tile_id = 1;
        drop(chunk);
        state.refresh_player_biome(30);
        assert_eq!(state.current_biome, BiomeType::Forest);
    }

    #[test]
    fn cached_meteorite_threshold_updates_on_edits_and_preserves_the_primary_evil_biome() {
        let mut state = EngineState::with_world(150, 90, Arc::new(WorldMap::new(300, 300)));
        state.player.body.position = WorldPos::new(150.0 * 16.0, 90.0 * 16.0);
        patch(&state.world, 25);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 37;
        for i in 0..75 {
            if i == 74 {
                state.refresh_player_biome(1);
                assert!(!state.current_meteorite);
                assert_eq!(state.current_biome, BiomeType::Corruption);
            }
            state
                .world
                .set_tile(TilePos::new(111 + i % 15, 105 + i / 15), tile);
        }
        state.refresh_player_biome(2);
        assert!(state.current_meteorite);
        assert_eq!(state.current_biome, BiomeType::Corruption);
        assert!(terraria_world::biome::is_meteorite_biome(
            &state.world,
            WorldPos(state.player.center()).to_tile_pos()
        ));
        tile.tile_id = 1;
        state.world.set_tile(TilePos::new(111, 105), tile);
        state.refresh_player_biome(3);
        assert!(!state.current_meteorite);
        assert_eq!(state.current_biome, BiomeType::Corruption);
    }

    #[test]
    fn biome_and_scene_effects_share_player_center_across_top_left_tile_boundary() {
        let mut state = EngineState::with_world(184, 100, Arc::new(WorldMap::new(400, 300)));
        patch(&state.world, 25);
        let mut candle = Tile::EMPTY;
        candle.set_active(true);
        candle.tile_id = 646;
        candle.frame_x = 0;
        candle.frame_y = 0;
        state.world.set_tile(TilePos::new(100, 89), candle);
        // Top-left position stays in tile x=184, while center (+10px) is in tile x=185 (min_x=101).
        state.player.body.position = WorldPos::new(184.0 * 16.0 + 8.0, 100.0 * 16.0);
        state.refresh_player_biome(1);
        assert_eq!(state.current_biome, BiomeType::Forest);
        assert!(!state.current_shadow_candle);
        // Shift left 4px so center enters tile x=184 (min_x=100) even though top-left stays in x=184.
        state.player.body.position.0.x -= 4.0;
        state.refresh_player_biome(2);
        assert_eq!(state.current_biome, BiomeType::Corruption);
        assert!(state.current_shadow_candle);
    }

    #[test]
    fn a_live_walk_across_the_biome_edge_uses_the_new_context_during_the_first_twelve_ticks() {
        let mut state = EngineState::with_world(184, 100, Arc::new(WorldMap::new(400, 300)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_biome_transition_capture(&mut camera).unwrap();
    }
}
