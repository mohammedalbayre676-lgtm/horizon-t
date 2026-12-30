//! Special enemies require activity, unsafe player background and no nearby town.
use crate::manager::EntityManager;
use glam::Vec2;
use terraria_core::prelude::WorldPos;

impl EntityManager {
    pub(crate) fn nearby_town_npc_count(&self, player: WorldPos) -> usize {
        let center = player.0 + Vec2::new(10.0, 21.0);
        self.npcs
            .iter()
            .filter(|n| {
                let offset = (n.body.center() - center).abs();
                n.active
                    && n.friendly
                    && n.town_npc
                    && offset.x < 120.0 * 16.0
                    && offset.y < 75.0 * 16.0
            })
            .count()
    }

    pub fn allows_special_spawns(
        &self,
        world: &terraria_world::world_map::WorldMap,
        player: WorldPos,
        recently_active: bool,
        shadow_candle: bool,
    ) -> bool {
        // Since 1.4.5.0 a held candle bypasses all three gates just like a placed one.
        if shadow_candle {
            return true;
        }
        if !recently_active {
            return false;
        }
        let center = player.0 + Vec2::new(10.0, 21.0);
        if world
            .get_tile(WorldPos(center).to_tile_pos())
            .is_some_and(|t| terraria_world::walls::is_safe_wall(t.wall_id))
        {
            return false;
        }
        self.nearby_town_npc_count(player) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{NpcId, TilePos};
    use terraria_world::{tile::Tile, world_map::WorldMap};

    #[test]
    fn safe_player_center_idle_and_nearby_town_independently_block_special_spawns_but_candles_override(
    ) {
        let world = WorldMap::new(400, 300);
        let player = WorldPos::new(2000.0, 1600.0);
        let mut manager = EntityManager::new();
        assert!(manager.allows_special_spawns(&world, player, true, false));
        assert!(!manager.allows_special_spawns(&world, player, false, false));
        let pos = WorldPos(player.0 + Vec2::new(10.0, 21.0)).to_tile_pos();
        let mut tile = Tile::EMPTY;
        tile.wall_id = 4;
        world.set_tile(pos, tile);
        assert!(!manager.allows_special_spawns(&world, player, true, false));
        assert!(manager.allows_special_spawns(&world, player, false, true));
        tile.wall_id = 3;
        world.set_tile(pos, tile);
        let town = manager.spawn_guide(player);
        assert!(!manager.allows_special_spawns(&world, player, true, false));
        assert!(manager.allows_special_spawns(&world, player, false, true));
        manager
            .npcs
            .iter_mut()
            .find(|n| n.id == town)
            .unwrap()
            .active = false;
        manager.spawn_evil_enemy(NpcId(6), player);
        assert!(manager.allows_special_spawns(&world, player, true, false));
        // A safe wall at the player's feet alone is not the center-wall condition.
        world.set_tile(
            TilePos::new(pos.x, pos.y + 2),
            Tile {
                wall_id: 4,
                ..Tile::EMPTY
            },
        );
        assert!(manager.allows_special_spawns(&world, player, true, false));
    }

    #[test]
    fn town_npc_center_range_has_independent_horizontal_and_vertical_limits() {
        let world = WorldMap::new(600, 400);
        let player = WorldPos::new(3000.0, 2000.0);
        let center = player.0 + Vec2::new(10.0, 21.0);
        let mut manager = EntityManager::new();
        manager.spawn_old_man(player);
        let size = manager.npcs[0].body.size;
        for (offset, blocked) in [
            (Vec2::new(1919.0, 0.0), true),
            (Vec2::new(1920.0, 0.0), false),
            (Vec2::new(0.0, 1199.0), true),
            (Vec2::new(0.0, 1200.0), false),
        ] {
            manager.npcs[0].body.position = WorldPos(center + offset - size * 0.5);
            assert_eq!(
                !manager.allows_special_spawns(&world, player, true, false),
                blocked
            );
        }
    }
}
