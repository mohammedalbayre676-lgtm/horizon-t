//! Player activity and Shadow Candle context supplied to natural spawning.
use super::*;
use terraria_player::buffs::Debuff;

#[derive(Default)]
pub struct SpawnActivity {
    last_tick: u64,
}

impl SpawnActivity {
    pub fn record(&mut self, tick: u64) {
        self.last_tick = tick;
    }
    pub fn recent(&self, tick: u64) -> bool {
        tick.saturating_sub(self.last_tick) < 300
    }
}

impl EngineState {
    pub fn update_spawn_activity(&mut self, tick: u64, input: &PlayerInput, before: WorldPos) {
        if input.move_axis != 0.0
            || input.jump
            || input.down
            || self.player.body.position != before
            || self.player.item_animation_ticks > 0
        {
            self.spawn_activity.record(tick);
        }
        if self.current_shadow_candle || self.player.inventory.active_item().id.0 == 5322 {
            self.player.apply_debuff(Debuff::ShadowCandle, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> EngineState {
        let state = EngineState::with_world(80, 90, Arc::new(WorldMap::new(200, 180)));
        for x in 0..200 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            state.world.set_tile(TilePos::new(x, 90), tile);
        }
        state
    }

    #[test]
    fn real_idle_and_input_ticks_obey_the_five_second_activity_boundary() {
        let mut state = state();
        state.player.body.position = WorldPos::new(80.0 * 16.0, 90.0 * 16.0 - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.player.body.on_ground = true;
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(
            299,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &camera,
        );
        assert!(state.spawn_activity.recent(299));
        state.tick(
            300,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &camera,
        );
        assert!(!state.spawn_activity.recent(300));
        state.tick(
            301,
            &PlayerInput::new(1.0, false, false),
            &mut InputState::default(),
            &camera,
        );
        assert!(state.spawn_activity.recent(600));
        assert!(!state.spawn_activity.recent(601));
    }

    #[test]
    fn held_and_placed_candles_apply_the_native_buff_and_cached_toggles_and_unequipping_clear_it() {
        let mut state = state();
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.player.inventory.slots[0] = Item::new(ItemId(5322), 1);
        state.player.inventory.select_slot(0);
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(state.player.has_debuff(Debuff::ShadowCandle));
        assert_eq!(Debuff::ShadowCandle.icon_id(), 350);
        state.player.inventory.select_slot(1);
        for tick in 2..=3 {
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
        }
        assert!(!state.player.has_debuff(Debuff::ShadowCandle));
        let pos = state.player.body.position.to_tile_pos();
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 646;
        tile.frame_x = 0;
        tile.frame_y = 0;
        state.world.set_tile(pos, tile);
        state.tick(4, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(state.current_shadow_candle);
        assert!(state.player.has_debuff(Debuff::ShadowCandle));
        tile.frame_x = 18;
        state.world.set_tile(pos, tile);
        for tick in 5..=6 {
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
        }
        assert!(!state.current_shadow_candle);
        assert!(!state.player.has_debuff(Debuff::ShadowCandle));
    }
}
