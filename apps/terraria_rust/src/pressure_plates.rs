//! Tracks occupied floor switches across all actors in a hosted world.

use terraria_core::prelude::{TilePos, WorldPos};
use terraria_physics::collision::CollisionSolver;
use terraria_player::prelude::PlayerState;
use terraria_world::prelude::{TileRegistry, WorldMap};
use terraria_world::wiring::{MechanismAction, WiringManager};

#[derive(Default)]
pub(super) struct PressurePlates {
    occupied: Vec<TilePos>,
    next: Vec<TilePos>,
}

fn plate_at_feet(world: &WorldMap, player: &PlayerState) -> Option<TilePos> {
    let body = &player.body;
    if player.hp <= 0 || body.is_inverted_gravity() {
        return None;
    }
    let bounds = body.aabb();
    let feet = WorldPos::new(body.center().x, bounds.max.y - 2.0).to_tile_pos();
    world
        .get_tile(feet)
        .filter(|tile| tile.is_active() && !tile.is_in_active() && tile.tile_id == 135)
        .map(|_| feet)
}

impl PressurePlates {
    pub(super) fn pulse<'a>(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        wiring: &mut WiringManager,
        local: &PlayerState,
        guests: impl Iterator<Item = &'a PlayerState>,
    ) -> Vec<MechanismAction> {
        self.next.clear();
        if local.body.on_ground {
            self.next.extend(plate_at_feet(world, local));
        }
        self.next.extend(guests.filter_map(|player| {
            plate_at_feet(world, player)
                .filter(|_| CollisionSolver::has_floor_contact(&player.body, world, registry))
        }));
        self.next.sort_unstable_by_key(|pos| (pos.y, pos.x));
        self.next.dedup();

        let mut actions = Vec::new();
        for &pos in &self.next {
            if !self.occupied.contains(&pos) {
                actions.extend(wiring.trigger_pressure_plate(world, pos));
            }
        }
        std::mem::swap(&mut self.occupied, &mut self.next);
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{TileId, TILE_SIZE};
    use terraria_player::prelude::PLAYER_HEIGHT;
    use terraria_world::prelude::Tile;
    use terraria_world::wiring::place_pressure_plate;

    #[test]
    fn shared_plate_waits_for_every_grounded_occupant_to_leave() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();
        let position = TilePos::new(8, 11);
        place_pressure_plate(&world, position);
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(TileId::STONE);
        world.set_tile(TilePos::new(position.x, position.y + 1), floor);
        let mut local = PlayerState::new("Host", WorldPos::ZERO);
        let on_plate = WorldPos::new(
            position.to_world_center().x() - local.body.size.x * 0.5,
            (position.y + 1) as f32 * TILE_SIZE - PLAYER_HEIGHT,
        );
        local.body.on_ground = true;
        let mut guest = PlayerState::new("Guest", on_plate);
        let mut occupied = PressurePlates::default();
        let mut wiring = WiringManager::new();
        let mut pulse = |host: &PlayerState, peers: &[PlayerState]| {
            occupied.pulse(&world, &registry, &mut wiring, host, peers.iter())
        };
        guest.body.position.0.y -= 3.0;
        assert!(pulse(&local, std::slice::from_ref(&guest)).is_empty());
        guest.body.position = on_plate;
        assert_eq!(
            pulse(&local, std::slice::from_ref(&guest)),
            vec![MechanismAction::PressurePlateActivated { pos: position }]
        );
        local.body.position = on_plate;
        assert!(pulse(&local, std::slice::from_ref(&guest)).is_empty());
        assert!(pulse(&local, &[]).is_empty());
        local.body.position = WorldPos::ZERO;
        assert!(pulse(&local, &[]).is_empty());
        assert_eq!(
            pulse(&local, std::slice::from_ref(&guest)),
            vec![MechanismAction::PressurePlateActivated { pos: position }]
        );
    }
}
