//! Unsaved full-life Devourer fixtures for length, linkage and spawn occupancy.
use super::*;

impl EngineState {
    pub fn prepare_devourer_capture(
        &mut self,
        remix: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(160, 90, Arc::new(WorldMap::new(320, 180)));
        self.world_header.max_tiles_x = 320;
        self.world_header.max_tiles_y = 180;
        self.world_header.surface_layer = 100.0;
        self.world_header.rock_layer = 130.0;
        self.world_header.remix_world = remix;
        self.player.max_hp = 400;
        self.player.hp = 400;
        self.player.body.position = WorldPos::new(160.0 * 16.0, 90.0 * 16.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        for x in 130..=190 {
            for y in 90..95 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = if y == 90 { 23 } else { 25 };
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        self.current_biome = detect_biome(
            &self.world,
            self.player.body.position.to_tile_pos(),
            100.0,
            130.0,
        );
        if self.current_biome != BiomeType::Corruption {
            return Err("Devourer fixture must retain real Corruption terrain".into());
        }
        self.sync_evil_world_rules();
        let ids = self.entities.spawn_devourer(WorldPos(
            self.player.body.position.0 + Vec2::new(150.0, 60.0),
        ));
        let count = ids.len();
        if !(if remix { 18..=26 } else { 10..=14 }).contains(&count) {
            return Err("Devourer segment count is outside its seed rule".into());
        }
        for tick in 1..=60 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        let health = if remix { 130 } else { 100 };
        // Per-tick natural spawning may add unrelated creatures during the
        // fixture. Verify this linked Devourer without suppressing those spawns.
        let cohort: Vec<_> = self
            .entities
            .npcs
            .iter()
            .filter(|n| ids.contains(&n.id))
            .collect();
        if cohort.iter().map(|n| n.spawn_slot_cost()).sum::<f32>() != 3.5
            || cohort.len() != count
            || !cohort.iter().all(|n| {
                n.active && n.hp == health && n.max_hp == health && n.shared_life == Some(ids[0])
            })
        {
            return Err(
                "Devourer capture lost shared life, linkage or its one-creature spawn occupancy"
                    .into(),
            );
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(70.0, 0.0));
        camera.set_zoom(2.0);
        self.entities.status_messages.clear();
        self.entities.status(format!(
            "{}Devourer: {count} segments, one {health} HP pool, 3.5 spawn slots (unsaved fixture)",
            if remix { "Remix " } else { "" }
        ));
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_and_remix_live_devourers_keep_their_shared_health_and_fractional_spawn_cost() {
        let mut state = EngineState::with_world(160, 90, Arc::new(WorldMap::new(320, 180)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for remix in [false, true] {
            state.prepare_devourer_capture(remix, &mut camera).unwrap();
        }
    }
}
