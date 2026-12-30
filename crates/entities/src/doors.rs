//! Shared whole-object door bashing for the supported pre-Hardmode enemies.
use crate::npc::Npc;
use terraria_core::prelude::{Direction, TilePos};
use terraria_world::prelude::WorldMap;

impl Npc {
    pub(crate) fn bash_closed_door(&mut self, world: &WorldMap, break_door: bool) -> bool {
        if !self.active
            || self.hp <= 0
            || !self.body.on_ground
            || !(self.body.against_wall_left || self.body.against_wall_right)
        {
            return false;
        }
        let dir = if self.direction == Direction::Right {
            1.0
        } else {
            -1.0
        };
        let x =
            ((self.body.center().x + dir * (self.body.size.x * 0.5 + 4.0)) / 16.0).floor() as i32;
        let y = ((self.body.position.y() + self.body.size.y) / 16.0).floor() as i32 - 1;
        let pos = TilePos::new(x, y);
        if !world
            .get_tile(pos)
            .is_some_and(|t| t.is_active() && t.tile_id == 10)
        {
            self.ai_state[3] = 0.0;
            return false;
        }
        // Stay grounded while bashing instead of adding one bash per jump/landing.
        self.body.velocity.y = 0.0;
        self.ai_state[3] += 1.0;
        if self.ai_state[3] >= if break_door { 50.0 } else { 60.0 } {
            self.ai_state[3] = 0.0;
            if break_door {
                if let Some((item, pos)) = terraria_world::doors::break_wooden(world, pos) {
                    self.pending_item_drops
                        .push((terraria_items::item::Item::new(item, 1), pos));
                }
            } else {
                terraria_world::doors::open(world, pos, dir as i32);
            }
        }
        true
    }
}
