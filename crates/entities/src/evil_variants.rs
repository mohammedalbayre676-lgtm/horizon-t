//! Size variants retain the canonical NPC type for AI and assets, and their negative net ID.

use crate::{manager::EntityManager, npc::Npc};
use glam::Vec2;
use terraria_core::prelude::{NpcId, WorldPos};
use terraria_world::world_map::WorldMap;

impl Npc {
    pub(crate) fn apply_evil_size_variant(&mut self, variant: NpcId) {
        let small = matches!(variant.0, -11 | -22);
        let mode = if matches!(self.game_mode, 1 | 2) {
            self.game_mode as usize
        } else {
            0
        };
        self.variant_net_id = Some(variant);
        self.visual_scale = if small { 0.85 } else { 1.15 };
        let bottom = self.body.position.y() + self.body.size.y;
        let center_x = self.body.center().x;
        self.body.size *= self.visual_scale;
        self.body.position =
            WorldPos::new(center_x - self.body.size.x * 0.5, bottom - self.body.size.y);
        self.hp = if small {
            [34, 68, 102][mode]
        } else {
            [46, 92, 138][mode]
        };
        self.max_hp = self.hp;
        self.damage = if small {
            [18, 37, 56][mode]
        } else {
            [25, 50, 75][mode]
        };
        self.defense = if small { 6 } else { 9 };
        self.knockback_resist = if small {
            [0.43, 0.48, 0.54][mode]
        } else {
            [0.58, 0.62, 0.66][mode]
        };
    }

    pub(crate) fn evil_flyer_coins(&self) -> i32 {
        let scale = match self.variant_net_id.map(|id| id.0) {
            Some(-11 | -22) => 0.85,
            Some(-12 | -23) => 1.15,
            _ => 1.0,
        };
        (90.0 * scale * f64::from(self.remix_stat_ratio()) / 10.0
            * terraria_core::difficulty::enemy_coin_multiplier(self.applied_difficulty_factor))
            as i32
    }
}

pub(crate) fn can_occupy_free_space(npc: &Npc, world: &WorldMap) -> bool {
    let bounds = npc.body.aabb();
    if terraria_world::scene_effects::touches_liquid(world, bounds) {
        return false;
    }
    let first = npc.body.position.to_tile_pos();
    let last = WorldPos(npc.body.position.0 + npc.body.size - Vec2::splat(0.001)).to_tile_pos();
    (first.x..=last.x).all(|x| {
        (first.y..=last.y).all(|y| {
            world
                .get_tile(terraria_core::coords::TilePos::new(x, y))
                .is_some_and(|t| !t.is_solid() && t.liquid_amount == 0)
        })
    })
}

impl EntityManager {
    #[cfg(test)]
    pub(crate) fn spawn_natural_evil_enemy(
        &mut self,
        kind: NpcId,
        pos: WorldPos,
        roll: u64,
        world: &WorldMap,
    ) {
        let kind = crate::evil_spawning::flyer_variant(kind, roll);
        let id = self.next_entity_id();
        let mut npc = Npc::new_evil_for_world(id, kind, pos, self.game_mode, self.hard_mode);
        self.apply_worthy_spawn_rules(&mut npc);
        if can_occupy_free_space(&npc, world) {
            self.npcs.push(npc);
        }
    }

    /// Grounded spawn variant that aligns the entity's bottom flush with `ground_top_y`
    /// after size variants, Worthy, and Remix scaling have updated `body.size`.
    pub(crate) fn spawn_natural_evil_enemy_grounded(
        &mut self,
        kind: NpcId,
        x: f32,
        ground_top_y: f32,
        roll: u64,
        world: &WorldMap,
    ) {
        let kind = crate::evil_spawning::flyer_variant(kind, roll);
        let id = self.next_entity_id();
        let mut npc = Npc::new_evil_for_world(
            id,
            kind,
            WorldPos::new(x, ground_top_y),
            self.game_mode,
            self.hard_mode,
        );
        self.apply_worthy_spawn_rules(&mut npc);
        npc.body.position = WorldPos::new(x, ground_top_y - npc.body.size.y);
        if can_occupy_free_space(&npc, world) {
            self.npcs.push(npc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::ids::EntityId;

    #[test]
    fn evil_size_variants_keep_native_ids_and_use_difficulty_stats_and_money() {
        for (small_ids, big_ids, base) in [(-11, -12, 6), (-22, -23, 173)] {
            for mode in 0..=2 {
                for (id, hp, damage, defense, kb, scale, coins) in [
                    (
                        small_ids,
                        [34, 68, 102],
                        [18, 37, 56],
                        6,
                        [0.43, 0.48, 0.54],
                        0.85,
                        [76, 191, 191],
                    ),
                    (
                        big_ids,
                        [46, 92, 138],
                        [25, 50, 75],
                        9,
                        [0.58, 0.62, 0.66],
                        1.15,
                        [103, 258, 258],
                    ),
                ] {
                    let pos = WorldPos::new(500.0, 400.0);
                    let npc = Npc::new_evil_for_mode(EntityId(1), NpcId(id), pos, mode);
                    let normal = Npc::new_evil_for_mode(EntityId(2), NpcId(base), pos, mode);
                    let i = mode as usize;
                    assert_eq!(npc.npc_type, NpcId(base));
                    assert_eq!(npc.variant_net_id, Some(NpcId(id)));
                    assert_eq!(
                        (npc.hp, npc.max_hp, npc.damage, npc.defense),
                        (hp[i], hp[i], damage[i], defense)
                    );
                    assert!((npc.knockback_resist - kb[i]).abs() < 0.001);
                    assert!((npc.visual_scale - scale).abs() < 0.001);
                    assert!((npc.body.size - normal.body.size * scale).length() < 0.001);
                    assert!(
                        (npc.body.position.y() + npc.body.size.y
                            - normal.body.position.y()
                            - normal.body.size.y)
                            .abs()
                            < 0.001
                    );
                    assert_eq!(npc.evil_flyer_coins(), coins[i]);
                    assert_eq!(
                        npc.generate_drops(3)
                            .iter()
                            .filter(|item| item.id.0 == 71)
                            .map(|item| item.stack)
                            .sum::<i32>(),
                        coins[i]
                    );
                }
            }
        }
    }

    #[test]
    fn natural_evil_variant_spawns_are_seeded_and_reject_obstructed_hitboxes() {
        let world = WorldMap::new(64, 64);
        let mut manager = EntityManager::new();
        for roll in 0..9 {
            manager.spawn_natural_evil_enemy(NpcId(6), WorldPos::new(300.0, 300.0), roll, &world);
        }
        assert_eq!(
            manager
                .npcs
                .iter()
                .map(|n| n.variant_net_id.map(|id| id.0))
                .collect::<Vec<_>>(),
            [
                Some(-11),
                Some(-11),
                Some(-11),
                Some(-12),
                Some(-12),
                None,
                None,
                None,
                None
            ]
        );
        let mut block = terraria_world::tile::Tile::EMPTY;
        block.set_active(true);
        block.tile_id = 1;
        for roll in 0..9 {
            let pos = WorldPos::new(300.0, 300.0);
            let kind = crate::evil_spawning::flyer_variant(NpcId(6), roll);
            let candidate = Npc::new_evil(EntityId(0), kind, pos);
            world.set_tile(WorldPos(candidate.body.center()).to_tile_pos(), block);
            manager.spawn_natural_evil_enemy(NpcId(6), pos, roll, &world);
            assert_eq!(manager.npcs.len(), 9);
        }
    }

    #[test]
    fn grounded_spawns_anchor_bottom_after_scaling_and_reject_all_liquids() {
        let world = WorldMap::new(64, 64);
        let mut ground = terraria_world::tile::Tile::EMPTY;
        ground.set_active(true);
        ground.tile_id = 25;
        for x in 10..30 {
            world.set_tile(terraria_core::coords::TilePos::new(x, 31), ground);
        }
        let ground_top_y = 31.0 * 16.0;
        let mut manager = EntityManager::new();
        manager.remix_world = true;
        for (kind, roll) in [(NpcId(6), 3), (NpcId(239), 0), (NpcId(181), 5)] {
            manager.spawn_natural_evil_enemy_grounded(
                kind,
                15.0 * 16.0,
                ground_top_y,
                roll,
                &world,
            );
        }
        assert_eq!(manager.npcs.len(), 3);
        for npc in &manager.npcs {
            assert!((npc.body.aabb().max.y - ground_top_y).abs() < 0.001);
        }

        for liquid_type in 1..=4_u8 {
            let mut liquid = terraria_world::tile::Tile::EMPTY;
            liquid.liquid_amount = 128;
            liquid.liquid_type = liquid_type;
            world.set_tile(terraria_core::coords::TilePos::new(16, 30), liquid);
            let before = manager.npcs.len();
            manager.spawn_natural_evil_enemy_grounded(
                NpcId(6),
                15.0 * 16.0,
                ground_top_y,
                5,
                &world,
            );
            assert_eq!(
                manager.npcs.len(),
                before,
                "Liquid type {liquid_type} must reject non-aquatic spawn"
            );
        }
    }
}
