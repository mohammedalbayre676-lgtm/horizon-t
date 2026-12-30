//! Unsaved natural spawn scenes below the player-biome tile threshold.
use super::*;

impl EngineState {
    pub fn prepare_evil_spawn_capture(
        &mut self,
        crimson: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_ground_spawn_capture(crimson, false, camera)
    }

    pub fn prepare_safe_spawn_capture(&mut self, camera: &mut Camera2D) -> Result<(), String> {
        self.prepare_ground_spawn_capture(false, true, camera)
    }

    fn prepare_ground_spawn_capture(
        &mut self,
        crimson: bool,
        protected: bool,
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
        for x in 0..400 {
            for y in 90..95 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = if y == 90 {
                    if crimson {
                        199
                    } else {
                        23
                    }
                } else {
                    1
                };
                self.world.set_tile(TilePos::new(x, y), tile);
            }
            if protected {
                for y in 80..90 {
                    let mut tile = Tile::EMPTY;
                    tile.wall_id = 4;
                    self.world.set_tile(TilePos::new(x, y), tile);
                }
            }
        }
        self.refresh_player_biome(1);
        if self.current_biome != BiomeType::Forest {
            return Err(
                "One infected surface row must remain below the 300-tile biome threshold".into(),
            );
        }
        // Use the ordinary scheduling, ground search, pool selection and NPC tick.
        for tick in 1..=1200 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
            if !protected && !self.entities.npcs.is_empty() {
                break;
            }
        }
        let target = if protected {
            if self.entities.npcs.iter().any(|n| !n.friendly) {
                return Err("Safe Wood Walls did not prevent the natural spawn".into());
            }
            self.player.center() + Vec2::new(160.0, 0.0)
        } else {
            let npc = self
                .entities
                .npcs
                .first()
                .ok_or("Natural ground-pool spawn failed")?;
            let eligible = if crimson {
                matches!(npc.npc_type.0, 173 | 181 | 239 | 240)
            } else {
                npc.npc_type.0 == 6
            };
            if !eligible || self.current_biome != BiomeType::Forest {
                return Err("Natural enemy must follow the spawning ground even while the player is in Forest".into());
            }
            npc.body.center()
        };
        camera.position = WorldPos((self.player.center() + target) * 0.5 + Vec2::new(0.0, -30.0));
        camera.set_zoom(1.5);
        self.entities.status_messages.clear();
        if protected {
            self.entities.status("Safe Wood Walls: ordinary natural spawn attempt blocked over Corrupt ground (unsaved fixture)");
        } else {
            self.entities.status(format!(
                "{} ground: natural evil enemy while the player biome is Forest (unsaved fixture)",
                if crimson { "Crimson" } else { "Corrupt" }
            ));
        }
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_live_ground_pools_spawn_through_the_normal_tick_without_a_full_player_biome() {
        for crimson in [false, true] {
            let mut state = EngineState::with_world(200, 90, Arc::new(WorldMap::new(400, 180)));
            let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state
                .prepare_evil_spawn_capture(crimson, &mut camera)
                .unwrap();
            assert_eq!(state.player.hp, 400);
            assert_eq!(state.entities.npcs.len(), 1);
            assert!(!state.world_header.downed_boss_2);
        }
    }

    #[test]
    fn the_same_live_ground_is_protected_when_safe_wood_walls_are_present() {
        let mut state = EngineState::with_world(200, 90, Arc::new(WorldMap::new(400, 180)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_safe_spawn_capture(&mut camera).unwrap();
        assert!(!state.entities.npcs.iter().any(|n| !n.friendly));
        assert_eq!(state.player.hp, 400);
        assert_eq!(state.current_biome, BiomeType::Forest);
    }
}
