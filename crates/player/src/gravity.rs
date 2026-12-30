use crate::player_state::PlayerState;

impl PlayerState {
    pub fn gravity_sign(&self) -> f32 {
        if self.inverted_gravity {
            -1.0
        } else {
            1.0
        }
    }

    pub fn set_inverted_gravity(&mut self, inverted: bool) {
        if self.inverted_gravity == inverted {
            return;
        }
        self.inverted_gravity = inverted;
        self.body.gravity = self.body.gravity.abs() * self.gravity_sign();
        self.fall_start_y = self.body.position.y();
        self.body.on_ground = false;
        self.body.against_ceiling = false;
        self.jump_hold_timer = 0;
        self.visual_history.fill(self.body.position);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::{PlayerController, PlayerInput};
    use terraria_core::prelude::{TilePos, WorldPos};
    use terraria_world::prelude::{Tile, TileRegistry, WorldMap};

    #[test]
    fn inverted_player_walks_on_ceiling_jumps_away_and_resets_fall_on_flip() {
        let world = WorldMap::new(64, 64);
        let registry = TileRegistry::new();
        for x in 0..64 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = 1;
            world.set_tile(TilePos::new(x, 10), t);
        }
        let mut p = PlayerState::new("Gravity", WorldPos::new(300.0, 210.0));
        p.set_inverted_gravity(true);
        for _ in 0..100 {
            PlayerController::update(&mut p, &PlayerInput::idle(), &world, &registry);
        }
        assert!(p.body.on_ground);
        assert_eq!(p.body.position.y(), 176.0);
        PlayerController::update(
            &mut p,
            &PlayerInput::new(1.0, true, false),
            &world,
            &registry,
        );
        assert!(p.body.velocity.y > 0.0 && p.body.position.y() > 176.0);
        assert_eq!(p.hp, 100);
        p.fall_start_y = 1000.0;
        p.set_inverted_gravity(false);
        assert_eq!(p.fall_start_y, p.body.position.y());
        assert!(p.body.gravity > 0.0);
    }

    #[test]
    fn upward_falls_use_the_same_damage_distance_as_downward_falls() {
        for inverted in [false, true] {
            let mut p = PlayerState::new("Fall", WorldPos::new(0.0, 600.0));
            p.set_inverted_gravity(inverted);
            p.body.position.0.y += if inverted { -480.0 } else { 480.0 };
            assert_eq!(p.check_fall_damage_with_context(0, 1), 50);
        }
    }
}
