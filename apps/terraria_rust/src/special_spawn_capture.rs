//! Unsaved, tick-selected spawn attempts verify special gates through the app.
use super::*;

impl EngineState {
    pub fn prepare_special_spawn_capture(
        &mut self,
        mode: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(200, 90, Arc::new(WorldMap::new(400, 180)));
        self.world_header.max_tiles_x = 400;
        self.world_header.max_tiles_y = 180;
        self.world_header.surface_layer = 100.0;
        self.world_header.rock_layer = 130.0;
        self.player.max_hp = 400;
        self.player.hp = 400;
        self.player.body.position = WorldPos::new(200.0 * 16.0, 90.0 * 16.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        self.player.body.on_ground = true;
        for x in 0..400 {
            for y in 90..95 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = if y == 90 { 23 } else { 25 };
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        for x in 198..=202 {
            for y in 86..90 {
                let mut tile = Tile::EMPTY;
                tile.wall_id = 4;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        self.entities
            .spawn_guide(WorldPos(self.player.body.position.0 + Vec2::new(70.0, 0.0)));
        if mode == 1 {
            self.player.inventory.slots[0] = Item::new(ItemId(5322), 1);
            self.player.inventory.select_slot(0);
        } else if mode == 2 {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 18;
                tile.frame_x = dx * 18;
                tile.frame_y = 0;
                self.world
                    .set_tile(TilePos::new(203 + i32::from(dx), 89), tile);
            }
            if !terraria_world::scene_effects::place_shadow_candle(
                &self.world,
                TilePos::new(203, 88),
            ) {
                return Err(
                    "Supplied placed-candle fixture must have a valid Work Bench support".into(),
                );
            }
        }
        self.refresh_player_biome(1);
        if self.current_biome != BiomeType::Corruption {
            return Err("Spawn gate fixture must retain Corruption".into());
        }
        // Select a naturally eligible Devourer attempt without changing world seed
        // or NPC health. The tested app still performs the actual scheduled tick.
        let mut chosen = None;
        for tick in 300..=30000 {
            let mut probe = EntityManager::new();
            probe.spawn_seed = self.world_header.world_id as u64;
            probe.check_spawns_with_context(
                &self.world,
                &self.tile_registry,
                self.player.body.position,
                tick,
                terraria_entities::prelude::SpawnContext {
                    biome: BiomeType::Corruption,
                    meteorite: false,
                    surface_layer: 100,
                    is_daytime: true,
                    recently_active: false,
                    shadow_candle: true,
                },
            );
            if probe.npcs.iter().any(|n| n.npc_type.0 == 7) {
                chosen = Some(tick);
                break;
            }
        }
        let tick = chosen.ok_or("No eligible bounded Devourer attempt found")?;
        self.tick(
            tick,
            &PlayerInput::idle(),
            &mut InputState::default(),
            camera,
        );
        let head = self
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type.0 == 7);
        if (mode != 0) != head.is_some() || self.spawn_activity.recent(tick) {
            return Err("Special spawn gates did not match the idle/candle condition".into());
        }
        let center = head.map_or_else(
            || {
                self.entities
                    .npcs
                    .iter()
                    .find(|n| !n.friendly)
                    .map_or(self.player.center(), |n| n.body.center())
            },
            |n| n.body.center(),
        );
        camera.position = WorldPos((self.player.center() + center) * 0.5 + Vec2::new(0.0, -30.0));
        camera.set_zoom(1.5);
        self.entities.status_messages.clear();
        self.entities.status(match mode {
            1=>"Supplied held Shadow Candle: idle + safe player wall + nearby Guide bypassed for a natural Devourer (unsaved tick-selected fixture)",
            2=>"Supplied lit Shadow Candle: idle + safe player wall + nearby Guide bypassed for a natural Devourer (unsaved tick-selected fixture)",
            _=>"Idle + safe player wall + nearby Guide: special Devourer attempt rejected; ordinary ground pool retained (unsaved tick-selected fixture)",
        });
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_idle_gate_and_both_shadow_candle_modes_use_normal_spawn_ticks() {
        for mode in 0..=2 {
            let mut state = EngineState::with_world(200, 90, Arc::new(WorldMap::new(400, 180)));
            let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state
                .prepare_special_spawn_capture(mode, &mut camera)
                .unwrap();
            assert_eq!(state.player.hp, 400);
            assert!(!state.world_header.downed_boss_2);
        }
    }
}
