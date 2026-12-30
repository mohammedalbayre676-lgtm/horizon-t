use super::*;

impl EngineState {
    pub fn difficulty_factor(&self) -> f32 {
        let mode = self.world_header.game_mode as u8;
        let journey = if mode == 3 {
            self.world_header.journey_difficulty_factor().unwrap_or(0.5)
        } else {
            1.0
        };
        terraria_core::difficulty::world_difficulty_factor(
            mode,
            journey,
            self.special_seed_rules().for_the_worthy,
        )
    }

    pub fn effective_game_mode(&self) -> u8 {
        terraria_core::difficulty::difficulty_ai_mode(self.difficulty_factor())
    }

    pub fn sync_evil_world_rules(&mut self) {
        let rules = self.special_seed_rules();
        self.entities.downed_goblins = self.world_header.downed_goblins;
        self.entities.saved_goblin = self.world_header.saved_goblin;
        self.entities.world_rock_layer = self.world_header.rock_layer as f32;
        self.entities.set_hard_mode(self.world_header.hard_mode);
        self.entities.game_mode = self.effective_game_mode();
        self.entities.for_the_worthy = rules.for_the_worthy;
        self.entities.celebration_world = rules.celebration_world;
        self.entities.remix_world = rules.remix_world;
        self.entities.constant_world = rules.constant_world;
        self.entities
            .set_difficulty_factor(self.difficulty_factor());
    }

    pub fn update_evil_gravity(&mut self) {
        let inverted = self.entities.for_the_worthy
            && self.entities.npcs.iter().any(|n| {
                n.active
                    && n.hp > 0
                    && n.npc_type == NpcId::BRAIN_OF_CTHULHU
                    && n.ai_state[0] == 1.0
            });
        self.player.set_inverted_gravity(inverted);
        if inverted && self.player.body.position.y() + self.player.body.size.y < 0.0 {
            self.player.hp = 0;
            self.entities.status("The player left orbit.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remix_and_zenith_headers_feed_spawn_templates_and_live_journey_changes() {
        for zenith in [false, true] {
            let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
            state.world_header.game_mode = 3;
            state.world_header.remix_world = !zenith;
            state.world_header.zenith_world = zenith;
            state
                .world_header
                .set_journey_difficulty_factor(1.0)
                .unwrap();
            state.sync_evil_world_rules();
            state
                .entities
                .spawn_evil_enemy(NpcId(173), WorldPos::new(1100.0, 800.0));
            assert_eq!(state.entities.npcs[0].max_hp, if zenith { 104 } else { 52 });
            assert_eq!(state.entities.npcs[0].defense, 10);
            state.entities.npcs[0].hp = state.entities.npcs[0].max_hp / 2;
            state
                .world_header
                .set_journey_difficulty_factor(2.0)
                .unwrap();
            state.sync_evil_world_rules();
            let n = &state.entities.npcs[0];
            assert_eq!(n.hp, n.max_hp / 2);
            assert_eq!(n.defense, 10);
            assert!((n.visual_scale - 1.3).abs() < 0.00001);
            assert_eq!(state.world_header.game_mode, 3);
        }
    }
    #[test]
    fn journey_difficulty_controls_encounter_stats_and_loot_without_rewriting_world_mode() {
        for (factor, hp, bag, relic) in [
            (0.5, 625, 0, 0),
            (1.0, 1250, 0, 0),
            (2.0, 2125, 1, 0),
            (3.0, 2709, 1, 1),
        ] {
            let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
            state.world_header.game_mode = 3;
            state
                .world_header
                .set_journey_difficulty_factor(factor)
                .unwrap();
            let powers = state.world_header.preserved_sections[&9].clone();
            state.sync_evil_world_rules();
            state
                .entities
                .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
            assert_eq!(state.entities.npcs[0].max_hp, hp);
            state.entities.npcs[0].hp = 0;
            state.entities.npcs[0].active = false;
            state.record_boss_defeats();
            assert_eq!(
                state
                    .entities
                    .items
                    .iter()
                    .filter(|d| d.item.id == ItemId::BRAIN_BAG)
                    .count(),
                bag
            );
            assert_eq!(
                state
                    .entities
                    .items
                    .iter()
                    .filter(|d| d.item.id == ItemId(4926))
                    .count(),
                relic
            );
            assert_eq!(state.world_header.game_mode, 3);
            assert_eq!(state.world_header.preserved_sections[&9], powers);
        }
    }

    #[test]
    fn worthy_journey_retains_fractional_difficulty_and_existing_brain_wounds() {
        let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
        state.world_header.game_mode = 3;
        state.world_header.get_good_world = true;
        state.sync_evil_world_rules();
        assert_eq!(state.difficulty_factor(), 1.5);
        assert_eq!(state.effective_game_mode(), 0);
        state
            .entities
            .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
        assert_eq!(state.entities.npcs[0].max_hp, 1688);
        state.entities.npcs[0].hp = 844;
        state
            .world_header
            .set_journey_difficulty_factor(1.0)
            .unwrap();
        state.sync_evil_world_rules();
        assert_eq!(state.effective_game_mode(), 1);
        assert_eq!(state.entities.npcs[0].max_hp, 2125);
        assert_eq!(state.entities.npcs[0].hp, 1062);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NpcId::CREEPER)
                .count(),
            40
        );
        assert_eq!(state.entities.npcs[0].defense, 21);
    }
    #[test]
    fn worthy_brain_uses_forty_creepers_and_phase_two_gravity_is_reversible() {
        let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
        state.world_header.get_good_world = true;
        state.sync_evil_world_rules();
        assert_eq!(state.entities.game_mode, 1);
        state
            .entities
            .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NpcId::CREEPER)
                .count(),
            40
        );
        assert_eq!(state.entities.npcs[0].defense, 21);
        assert!(state.entities.npcs.iter().all(|n| n.for_the_worthy));
        state.update_evil_gravity();
        assert!(!state.player.inverted_gravity);
        state.entities.npcs[0].ai_state[0] = 1.0;
        state.update_evil_gravity();
        assert!(state.player.inverted_gravity);
        assert!(state.player.body.gravity < 0.0);
        state.entities.npcs[0].active = false;
        state.update_evil_gravity();
        assert!(!state.player.inverted_gravity);
        assert!(state.player.body.gravity > 0.0);
    }

    #[test]
    fn zenith_forces_gravity_and_crossing_the_sky_boundary_is_fatal() {
        let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
        state.world_header.zenith_world = true;
        state.sync_evil_world_rules();
        state
            .entities
            .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
        state.entities.npcs[0].ai_state[0] = 1.0;
        state.player.body.position.0.y = -50.0;
        state.update_evil_gravity();
        assert_eq!(state.player.hp, 0);
        state.player.hp = 100;
        state.world_header.zenith_world = false;
        state.sync_evil_world_rules();
        state.update_evil_gravity();
        assert!(!state.player.inverted_gravity);
    }

    #[test]
    fn full_tick_keeps_worthy_gravity_lands_and_jumps_from_the_ceiling_then_restores() {
        let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
        state.world_header.get_good_world = true;
        state.world_header.surface_layer = 80.0;
        state.world_header.rock_layer = 130.0;
        state.current_biome = BiomeType::Crimson;
        for y in 90..160 {
            for x in 0..160 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 203;
                state.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        for x in 0..160 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 203;
            state.world.set_tile(TilePos::new(x, 40), tile);
        }
        state.sync_evil_world_rules();
        state
            .entities
            .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
        for npc in state.entities.npcs.iter_mut().skip(1) {
            npc.hp = 0;
            npc.active = false;
        }
        state.entities.npcs[0].ai_state[0] = 1.0;
        state.player.immune_time_ticks = 1000;
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for tick in 1..=100 {
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
        }
        assert!(state.player.inverted_gravity && state.player.body.on_ground);
        assert_eq!(state.player.body.position.y(), 656.0);
        state.tick(
            101,
            &PlayerInput::new(0.0, true, false),
            &mut InputState::default(),
            &camera,
        );
        assert!(state.player.body.velocity.y > 0.0);
        state
            .entities
            .npcs
            .retain(|n| n.npc_type != NpcId::BRAIN_OF_CTHULHU);
        state.tick(
            102,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &camera,
        );
        assert!(!state.player.inverted_gravity && state.player.body.gravity > 0.0);
        assert_eq!(state.respawn_count, 0);
    }

    #[test]
    fn worthy_loot_uses_upgraded_mode_without_rewriting_the_saved_world_mode() {
        for mode in [0, 1] {
            let mut state = EngineState::with_world(64, 64, Arc::new(WorldMap::new(160, 160)));
            state.world_header.get_good_world = true;
            state.world_header.game_mode = mode;
            state.sync_evil_world_rules();
            state
                .entities
                .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
            state.entities.npcs[0].hp = 0;
            state.entities.npcs[0].active = false;
            state.record_boss_defeats();
            assert_eq!(state.world_header.game_mode, mode);
            assert_eq!(
                state
                    .entities
                    .items
                    .iter()
                    .filter(|d| d.item.id == ItemId::BRAIN_BAG)
                    .count(),
                1
            );
            assert_eq!(
                state
                    .entities
                    .items
                    .iter()
                    .filter(|d| d.item.id == ItemId(4926))
                    .count(),
                mode as usize
            );
        }
    }
}
