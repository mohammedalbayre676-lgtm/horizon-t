//! Unsaved retreat fixtures and version-targeted encounter lifecycle checks.
use super::*;

impl EngineState {
    pub fn update_evil_biome_leash(&mut self) {
        let in_evil = matches!(
            self.current_biome,
            BiomeType::Corruption | BiomeType::Crimson
        );
        let bottom = self.world.height_tiles as f64;
        // The documented breakpoint is halfway from the rock layer to the true
        // bottom world border, including the Underworld portion of that interval.
        let retreat_depth =
            ((self.world_header.rock_layer.clamp(0.0, bottom) + bottom) * 0.5 * 16.0) as f32;
        let player = self.player.center();
        let mut worms = Vec::new();
        let mut brains = Vec::new();
        for npc in &mut self.entities.npcs {
            if !npc.active || npc.hp <= 0 {
                continue;
            }
            let home = match npc.npc_type.0 {
                7..=9 | 13..=15 => in_evil,
                266 | 267 => self.current_biome == BiomeType::Crimson,
                _ => continue,
            };
            if home && self.player.hp > 0 {
                npc.biome_escape_ticks = 0;
            } else {
                npc.biome_escape_ticks = npc.biome_escape_ticks.saturating_add(1);
            }
            if matches!(npc.npc_type.0, 7 | 13)
                && npc.biome_escape_ticks > 0
                && npc.body.position.y() >= retreat_depth
            {
                worms.push(npc.id);
            }
            if npc.npc_type.0 == 266 && (npc.body.center() - player).abs().element_sum() > 6000.0 {
                brains.push(npc.id);
            }
        }
        let mut departures = std::collections::HashSet::new();
        for head in worms {
            if let Some(n) = self.entities.npcs.iter().find(|n| n.id == head && n.boss) {
                departures.insert(n.encounter.unwrap_or(n.id));
            }
            self.entities.despawn_worm_fragment(head);
        }
        for brain in brains {
            if let Some(n) = self.entities.npcs.iter().find(|n| n.id == brain) {
                departures.insert(n.encounter.unwrap_or(n.id));
            }
            self.entities.despawn_brain_encounter(brain);
        }
        for encounter in departures {
            if !self
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.hp > 0 && n.encounter.unwrap_or(n.id) == encounter)
            {
                self.abandoned_evil_encounters.insert(encounter);
            }
        }
    }

    pub fn prepare_evil_retreat_capture(
        &mut self,
        crimson: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(80, 90, Arc::new(WorldMap::new(200, 300)));
        self.world_header.max_tiles_x = 200;
        self.world_header.max_tiles_y = 300;
        self.world_header.surface_layer = 100.0;
        self.world_header.rock_layer = 150.0;
        self.player.max_hp = 400;
        self.player.hp = 400;
        self.player.body.position = WorldPos::new(80.0 * 16.0, 90.0 * 16.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        for y in 90..95 {
            for x in 0..200 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        // Supplied wall-mounted lights expose the retreat through the fixture floor.
        for y in [91, 94, 97] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 4;
            tile.frame_x = 0;
            tile.frame_y = 0;
            tile.wall_id = 1;
            self.world.set_tile(TilePos::new(96, y), tile);
        }
        self.current_biome = detect_biome(
            &self.world,
            self.player.body.position.to_tile_pos(),
            100.0,
            150.0,
        );
        if self.current_biome != BiomeType::Forest {
            return Err("Retreat fixture must have ordinary Forest terrain".into());
        }
        self.refresh_special_world_conditions(1);
        self.sync_evil_world_rules();
        let pos = WorldPos(self.player.body.position.0 + Vec2::new(200.0, -60.0));
        if crimson {
            self.entities.spawn_brain_of_cthulhu(pos);
        } else {
            self.entities.spawn_eater_of_worlds(pos);
        }
        self.update_evil_biome_leash();
        for tick in 1..=25 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        let head = self
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == if crimson { 266 } else { 13 })
            .ok_or("Retreat incorrectly removed the boss before its boundary")?;
        if head.biome_escape_ticks == 0
            || head.body.velocity.y <= 0.0
            || self.world_header.downed_boss_2
            || !self.entities.items.is_empty()
        {
            return Err("Retreat must descend without a kill, victory or loot".into());
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(120.0, 40.0));
        camera.set_zoom(1.5);
        self.entities.status_messages.clear();
        self.entities.status(if crimson {"Brain: outside Crimson, descending without a death or victory (unsaved fixture)"} else {"Eater: outside both evil biomes, descending without a death or victory (unsaved fixture)"});
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worms_accept_both_evil_biomes_and_can_resume_before_the_depth_boundary() {
        let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(100, 1000)));
        state
            .entities
            .spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        state.entities.spawn_devourer(WorldPos::new(900.0, 800.0));
        for biome in [BiomeType::Corruption, BiomeType::Crimson] {
            state.current_biome = biome;
            state.update_evil_biome_leash();
            assert!(state
                .entities
                .npcs
                .iter()
                .all(|n| n.active && n.biome_escape_ticks == 0));
        }
        state.current_biome = BiomeType::Forest;
        for _ in 0..301 {
            state.update_evil_biome_leash();
        }
        assert!(state
            .entities
            .npcs
            .iter()
            .all(|n| n.active && n.biome_escape_ticks == 301));
        state.current_biome = BiomeType::Crimson;
        state.update_evil_biome_leash();
        assert!(state
            .entities
            .npcs
            .iter()
            .all(|n| n.active && n.biome_escape_ticks == 0));
    }

    #[test]
    fn worm_flight_does_not_bypass_the_retreat_depth_and_despawn_is_not_a_victory() {
        let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(100, 1000)));
        state.world_header.rock_layer = 300.0;
        state.current_biome = BiomeType::Forest;
        state.summon_evil_boss(false);
        assert!(state.entities.skyblock_flight);
        let head = state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type.0 == 13)
            .unwrap();
        head.body.position = WorldPos::new(800.0, 650.0 * 16.0 - 1.0);
        state.update_evil_biome_leash();
        assert!(state.entities.npcs.iter().all(|n| n.active));
        state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type.0 == 13)
            .unwrap()
            .body
            .position
            .0
            .y += 1.0;
        state.update_evil_biome_leash();
        state.record_boss_defeats();
        assert!(state.entities.npcs.iter().all(|n| !n.active && n.hp > 0));
        assert!(!state.world_header.downed_boss_2);
        assert!(state.entities.items.is_empty());
    }

    #[test]
    fn brain_retreat_uses_crimson_and_its_distance_check_is_taxicab_not_euclidean() {
        let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(600, 600)));
        let id = state
            .entities
            .spawn_brain_of_cthulhu(WorldPos::new(1000.0, 800.0));
        state.current_biome = BiomeType::Corruption;
        state.update_evil_biome_leash();
        assert_eq!(state.entities.npcs[0].biome_escape_ticks, 1);
        state.current_biome = BiomeType::Crimson;
        let target = state.player.center() + Vec2::new(3500.0, 2500.0);
        let brain = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
        brain.body.position = WorldPos(target - brain.body.size * 0.5);
        state.update_evil_biome_leash();
        assert!(state.entities.npcs.iter().all(|n| n.active));
        assert_eq!(state.entities.npcs[0].biome_escape_ticks, 0);
        state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.id == id)
            .unwrap()
            .body
            .position
            .0
            .y += 1.0;
        state.update_evil_biome_leash();
        state.record_boss_defeats();
        assert!(state.entities.npcs.iter().all(|n| !n.active && n.hp > 0));
        assert!(!state.world_header.downed_boss_2);
        assert!(state.entities.items.is_empty());
    }

    #[test]
    fn live_retreat_fixtures_keep_full_encounters_alive_without_synthetic_deaths() {
        let mut state = EngineState::with_world(80, 90, Arc::new(WorldMap::new(200, 300)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for crimson in [false, true] {
            state
                .prepare_evil_retreat_capture(crimson, &mut camera)
                .unwrap();
        }
    }

    #[test]
    fn an_escaped_split_does_not_block_victory_when_the_remaining_worm_is_killed() {
        let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(100, 1000)));
        state.world_header.game_mode = 1;
        state.world_header.rock_layer = 300.0;
        state.summon_evil_boss(false);
        let encounter = state.entities.npcs[0].encounter.unwrap();
        state.entities.npcs[33].take_damage(10000, Vec2::ZERO);
        state.entities.update(
            &state.world,
            &state.tile_registry,
            state.player.body.position,
            &mut state.player.inventory,
            9999,
        );
        state.entities.items.clear(); // Observe only final encounter rewards below.
        state.entities.npcs[0].body.position.0.y = 650.0 * 16.0;
        state.current_biome = BiomeType::Forest;
        state.update_evil_biome_leash();
        assert!(!state.abandoned_evil_encounters.contains(&encounter));
        assert!(state.entities.npcs[0].despawned_without_loot);
        for npc in state.entities.npcs.iter_mut().filter(|n| n.active) {
            npc.take_damage(10000, Vec2::ZERO);
        }
        state.record_boss_defeats();
        assert!(state.world_header.downed_boss_2);
        assert_eq!(
            state
                .entities
                .items
                .iter()
                .filter(|i| i.item.id == ItemId::EATER_BAG)
                .count(),
            1
        );
        let drops = state.entities.items.len();
        state.record_boss_defeats();
        assert_eq!(state.entities.items.len(), drops);
    }

    #[test]
    fn killing_a_segment_before_all_surviving_splits_escape_does_not_award_victory() {
        let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(100, 1000)));
        state.world_header.rock_layer = 300.0;
        state.summon_evil_boss(false);
        let encounter = state.entities.npcs[0].encounter.unwrap();
        state.entities.npcs[33].take_damage(10000, Vec2::ZERO);
        let pending_death = state.entities.npcs[33].clone();
        state.entities.update(
            &state.world,
            &state.tile_registry,
            state.player.body.position,
            &mut state.player.inventory,
            9999,
        );
        state.entities.items.clear();
        // Keep a death record present during abandonment; it must never turn
        // the departure of every survivor into a boss victory.
        state.entities.npcs.push(pending_death);
        for head in state
            .entities
            .npcs
            .iter_mut()
            .filter(|n| n.active && n.npc_type.0 == 13)
        {
            head.body.position.0.y = 650.0 * 16.0;
        }
        state.current_biome = BiomeType::Forest;
        state.update_evil_biome_leash();
        state.record_boss_defeats();
        assert!(state.abandoned_evil_encounters.contains(&encounter));
        assert!(!state.world_header.downed_boss_2);
        assert!(state.entities.items.is_empty());
        state.entities.update(
            &state.world,
            &state.tile_registry,
            state.player.body.position,
            &mut state.player.inventory,
            9999,
        );
        state.record_boss_defeats();
        assert!(!state.world_header.downed_boss_2);
        assert!(!state
            .entities
            .items
            .iter()
            .any(|i| i.item.id == ItemId::EATER_BAG));
    }
}
