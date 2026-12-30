//! Bound Goblin placement through the ordinary natural spawn candidate path.
use crate::{manager::EntityManager, npc::Npc};
use glam::Vec2;
use terraria_core::prelude::{NpcId, TilePos, WorldPos};
use terraria_world::prelude::WorldMap;

impl EntityManager {
    pub(crate) fn try_spawn_bound_goblin(
        &mut self,
        world: &WorldMap,
        ground: TilePos,
        surface: i32,
        roll: u64,
    ) -> bool {
        let layer = if self.remix_world {
            surface as f32
        } else {
            self.world_rock_layer
        };
        if !self.downed_goblins
            || self.saved_goblin
            || self.goblin_army
            || !roll.is_multiple_of(20)
            || ((ground.y - 1) as f32) < layer
            || ground.y >= world.height_tiles as i32 - 200
            || self.npcs.iter().any(|n| {
                n.active
                    && n.hp > 0
                    && matches!(n.npc_type, NpcId::BOUND_GOBLIN | NpcId::GOBLIN_TINKERER)
            })
        {
            return false;
        }
        let id = self.next_entity_id();
        let mut npc = Npc::new_bound_goblin(
            id,
            WorldPos::new(ground.x as f32 * 16.0, ground.y as f32 * 16.0 - 40.0),
        );
        if !crate::evil_variants::can_occupy_free_space(&npc, world) {
            return false;
        }
        let min = npc.body.position.to_tile_pos();
        let max = WorldPos(npc.body.position.0 + npc.body.size - Vec2::splat(0.001)).to_tile_pos();
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                if world
                    .get_tile(TilePos::new(x, y))
                    .is_some_and(|t| t.liquid_amount > 0)
                {
                    return false;
                }
            }
        }
        npc.homeless_despawn = true;
        self.npcs.push(npc);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::prelude::{Tile, TileRegistry};

    fn cavern() -> WorldMap {
        let w = WorldMap::new(400, 500);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 1;
        for x in 0..400 {
            w.set_tile(TilePos::new(x, 220), t);
        }
        w
    }

    #[test]
    fn bound_goblin_requires_progression_layer_dry_space_and_no_duplicate() {
        let w = cavern();
        let mut m = EntityManager::new();
        m.world_rock_layer = 180.0;
        let ground = TilePos::new(200, 220);
        assert!(!m.try_spawn_bound_goblin(&w, ground, 120, 0));
        m.downed_goblins = true;
        m.saved_goblin = true;
        assert!(!m.try_spawn_bound_goblin(&w, ground, 120, 0));
        m.saved_goblin = false;
        assert!(!m.try_spawn_bound_goblin(&w, ground, 120, 1));
        m.world_rock_layer = 250.0;
        assert!(!m.try_spawn_bound_goblin(&w, ground, 120, 0));
        m.remix_world = true;
        assert!(m.try_spawn_bound_goblin(&w, ground, 120, 0));
        assert!(!m.try_spawn_bound_goblin(&w, ground, 120, 0));
        assert!(m.npcs[0].homeless_despawn);
        m.npcs.clear();
        m.remix_world = false;
        m.world_rock_layer = 180.0;
        let mut wet = Tile::EMPTY;
        wet.liquid_amount = 255;
        w.set_tile(TilePos::new(200, 219), wet);
        assert!(!m.try_spawn_bound_goblin(&w, ground, 120, 0));
        w.set_tile(TilePos::new(200, 219), Tile::EMPTY);
        assert!(m.try_spawn_bound_goblin(&w, ground, 120, 0));
    }

    #[test]
    fn ordinary_spawn_checks_can_select_bound_goblin_before_hostile_cavern_pool() {
        let w = cavern();
        let r = TileRegistry::new();
        for seed in 0..100 {
            let mut m = EntityManager::new();
            m.downed_goblins = true;
            m.world_rock_layer = 180.0;
            m.spawn_seed = seed;
            for tick in 1..=600 {
                m.check_spawns_with_context(
                    &w,
                    &r,
                    WorldPos::new(3200.0, 3478.0),
                    tick,
                    crate::spawn_schedule::SpawnContext {
                        biome: terraria_world::biome::BiomeType::Forest,
                        meteorite: false,
                        surface_layer: 120,
                        is_daytime: true,
                        recently_active: true,
                        shadow_candle: false,
                    },
                );
                if !m.npcs.is_empty() {
                    if m.npcs[0].npc_type == NpcId::BOUND_GOBLIN {
                        println!("Bound-first natural fixture seed={seed}, tick={tick}");
                        return;
                    }
                    break;
                }
            }
        }
        panic!("No natural Bound Goblin selected across fixture seeds");
    }
}
