use super::*;
use terraria_core::types::Direction;

impl EngineState {
    pub fn place_boss_decoration(&mut self, id: ItemId, cursor: TilePos) -> bool {
        let Some(object) = terraria_world::decorations::BossDecoration::from_item(id) else {
            return false;
        };
        if !self.player.inventory.has_item(id, 1) {
            return false;
        }
        if !object.place(
            &self.world,
            cursor,
            self.player.direction,
            self.player.body.position,
            self.player.body.size,
        ) {
            return false;
        }
        self.player.inventory.consume_item(id, 1);
        self.player.item_animation_ticks = 15;
        self.audio.play(SoundId::Dig);
        true
    }

    pub fn prepare_decoration_capture(&mut self, camera: &mut Camera2D) -> Result<(), String> {
        self.entities.npcs.clear();
        self.entities.projectiles.clear();
        self.entities.items.clear();
        self.player.inventory_open = false;
        let center = self.player.body.position.to_tile_pos();
        let floor = center.y + 4;
        for y in floor - 13..=floor + 2 {
            for x in center.x - 16..=center.x + 16 {
                let mut tile = Tile::EMPTY;
                if y >= floor {
                    tile.set_active(true);
                    tile.tile_id = 30;
                } else {
                    tile.wall_id = 4;
                }
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        self.player.body.position =
            WorldPos::new(center.x as f32 * 16.0, floor as f32 * 16.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        camera.position = WorldPos::new(center.x as f32 * 16.0, (floor - 5) as f32 * 16.0);
        camera.set_zoom(3.0);
        self.player.inventory.slots[0] = Item::new(ItemId(4925), 1);
        self.player.inventory.select_slot(0);
        let mut input = InputState::default();
        for (index, (id, dx, dy, primary)) in [
            (1361, -4, -5, true),
            (1362, 4, -5, false),
            (4925, -4, -1, true),
            (4926, 4, -1, false),
        ]
        .into_iter()
        .enumerate()
        {
            self.player.inventory.slots[0] = Item::new(ItemId(id), 1);
            self.player.direction = if dx < 0 {
                Direction::Left
            } else {
                Direction::Right
            };
            input.mouse_left = primary;
            input.mouse_right = !primary;
            input.mine_cooldown = 0;
            input.place_cooldown = 0;
            input.cursor_screen_pos = camera.world_to_screen(WorldPos::new(
                (center.x + dx) as f32 * 16.0 + 8.0,
                (floor + dy) as f32 * 16.0 + 8.0,
            ));
            self.tick(index as u64 + 1, &PlayerInput::idle(), &mut input, camera);
            if self.player.inventory.count_item(ItemId(id)) != 0 {
                return Err(format!("Decoration {id} failed its real-input placement"));
            }
        }
        self.entities
            .status("Evil trophies and Master relics: native placed rewards (unsaved input scene)");
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decorations_place_through_both_mouse_actions_and_consume_once() {
        let mut state = EngineState::with_world(80, 80, Arc::new(WorldMap::new(160, 160)));
        state.player.body.position = WorldPos::new(80.0 * 16.0, 80.0 * 16.0);
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_decoration_capture(&mut camera).unwrap();
        let objects = state
            .world
            .chunks
            .values()
            .map(|chunk| {
                chunk
                    .read()
                    .tiles
                    .iter()
                    .filter(|t| t.is_active() && matches!(t.tile_id, 240 | 617))
                    .count()
            })
            .sum::<usize>();
        assert_eq!(objects, 42);
    }
}
