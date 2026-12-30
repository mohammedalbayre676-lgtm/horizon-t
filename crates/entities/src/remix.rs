//! Seed-specific evil enemy definitions. Apply once, including Journey templates.
use crate::npc::Npc;

impl Npc {
    pub(crate) fn remix_stat_ratio(&self) -> i32 {
        if !self.remix_world {
            return 10;
        }
        match self.npc_type.0 {
            6..=9 | 173 => 13,
            181 => 11,
            _ => 10,
        }
    }

    pub(crate) fn apply_remix_rules(&mut self, enabled: bool) {
        if !enabled || self.remix_world {
            return;
        }
        self.remix_world = true;
        let ratio = self.remix_stat_ratio();
        if ratio == 10 {
            return;
        }
        self.hp = self.hp * ratio / 10;
        self.max_hp = self.max_hp * ratio / 10;
        self.damage = self.damage * ratio / 10;
        self.defense = self.defense * ratio / 10;
        let center = self.body.center();
        let scale = ratio as f32 / 10.0;
        self.visual_scale *= scale;
        self.body.size *= scale;
        self.body.position.0 = center - self.body.size * 0.5;
    }

    /// Returns `(orbit_speed, rush_speed, orbit_ticks, rush_ticks)` for AI Style 5 flyers.
    /// Remix worlds make Eater of Souls and Crimera fly faster and lunge more frequently.
    pub(crate) fn evil_flyer_motion_profile(&self) -> (f32, f32, f32, f32) {
        let mode_scale = match self.game_mode {
            1 => 1.10,
            2 => 1.18,
            _ => 1.0,
        };
        let size_scale = match self.variant_net_id.map(|id| id.0) {
            Some(-11 | -22) => 1.08,
            Some(-12 | -23) => 0.94,
            _ => 1.0,
        };
        let (base_orbit, base_rush, orbit_ticks, rush_ticks) = if self.remix_world {
            (4.1, 7.0, 105.0, 50.0)
        } else {
            (3.2, 5.8, 150.0, 45.0)
        };
        (
            base_orbit * mode_scale * size_scale,
            base_rush * mode_scale * size_scale,
            orbit_ticks,
            rush_ticks,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::EntityManager;
    use glam::Vec2;
    use terraria_core::prelude::{EntityId, NpcId, WorldPos};
    use terraria_world::{registry::TileRegistry, world_map::WorldMap};

    #[test]
    fn remix_devourers_double_only_the_bodies_and_retain_one_shared_life_pool() {
        for seed in 0..32 {
            let mut regular = EntityManager::new();
            regular.spawn_seed = seed;
            let base = regular.spawn_devourer(WorldPos::new(800.0, 800.0));
            let mut remix = EntityManager::new();
            remix.spawn_seed = seed;
            remix.remix_world = true;
            let ids = remix.spawn_devourer(WorldPos::new(800.0, 800.0));
            assert!((10..=14).contains(&base.len()));
            assert_eq!(ids.len(), 2 * (base.len() - 2) + 2);
            assert!((18..=26).contains(&ids.len()));
            assert_eq!(remix.npcs.iter().filter(|n| n.npc_type.0 == 7).count(), 1);
            assert_eq!(remix.npcs.iter().filter(|n| n.npc_type.0 == 9).count(), 1);
            assert_eq!(
                remix.npcs.iter().filter(|n| n.npc_type.0 == 8).count(),
                2 * (base.len() - 2)
            );
            for (index, npc) in remix.npcs.iter().enumerate() {
                assert_eq!(npc.shared_life, Some(ids[0]));
                assert_eq!(npc.predecessor, index.checked_sub(1).map(|i| ids[i]));
                assert_eq!(npc.successor, ids.get(index + 1).copied());
                assert_eq!((npc.hp, npc.max_hp), (130, 130));
            }
            remix.npcs[3].take_damage(13, Vec2::ZERO);
            remix.resolve_shared_life(1);
            assert!(remix.npcs.iter().all(|n| n.hp == 117));
            remix.npcs[4].take_damage(1000, Vec2::ZERO);
            remix.resolve_shared_life(2);
            assert!(remix.npcs.iter().all(|n| !n.active));
            let teeth = remix
                .items
                .iter()
                .find(|i| i.item.id.0 == 69)
                .unwrap()
                .item
                .stack;
            assert!((3..=8).contains(&teeth));
            assert_eq!(remix.items.iter().filter(|i| i.item.id.0 == 69).count(), 1);
            let mut wallet = terraria_items::inventory::Inventory::new();
            for drop in &remix.items {
                assert!(wallet.add_item(drop.item, 9999).is_none());
            }
            assert_eq!(wallet.total_copper_wealth(), 182);
            let drops = remix.items.len();
            remix.resolve_shared_life(3);
            assert_eq!(remix.items.len(), drops);
        }
    }

    #[test]
    fn remix_stats_sizes_and_copper_values_stack_with_variants_and_difficulty_once() {
        for kind in [6, 7, 8, 9, 173, 181, -11, -12, -22, -23, 239, 266, 267] {
            for factor in [0.5, 1.0, 2.0, 3.0, 4.0] {
                let mut manager = EntityManager::new();
                manager.remix_world = true;
                manager.set_difficulty_factor(factor);
                let id = manager.spawn_evil_enemy(NpcId(kind), WorldPos::new(800.0, 800.0));
                let npc = manager.npcs.iter().find(|n| n.id == id).unwrap();
                let mut normal =
                    Npc::new_evil_for_mode(EntityId(1), NpcId(kind), WorldPos::ZERO, 0);
                normal.apply_evil_difficulty_factor(factor);
                if matches!(kind, 6 | 173 | 181) && factor == 1.0 {
                    let ratio = if kind == 181 { 11 } else { 13 };
                    assert_eq!(
                        (npc.hp, npc.damage, npc.defense),
                        (
                            normal.hp * ratio / 10,
                            normal.damage * ratio / 10,
                            normal.defense * ratio / 10
                        )
                    );
                }
                assert_eq!(
                    npc.remix_stat_ratio(),
                    if matches!(kind, 6..=9 | 173 | -11 | -12 | -22 | -23) {
                        13
                    } else if kind == 181 {
                        11
                    } else {
                        10
                    }
                );
                let ratio = npc.remix_stat_ratio() as f32 / 10.0;
                assert!((npc.visual_scale - normal.visual_scale * ratio).abs() < 0.0001);
                assert!(npc.hp > 0 && npc.hp <= npc.max_hp);
                let before = (npc.hp, npc.max_hp, npc.damage, npc.defense, npc.body.size);
                manager.set_difficulty_factor(factor);
                let npc = &mut manager.npcs[0];
                npc.apply_remix_rules(true);
                assert_eq!(
                    (npc.hp, npc.max_hp, npc.damage, npc.defense, npc.body.size),
                    before
                );
            }
        }
        let mut m = EntityManager::new();
        m.remix_world = true;
        m.set_difficulty_factor(2.0);
        m.spawn_evil_enemy(NpcId(-12), WorldPos::ZERO);
        assert_eq!(m.npcs[0].evil_flyer_coins(), 336);
        m.spawn_evil_enemy(NpcId(181), WorldPos::ZERO);
        let coins = m.npcs[1]
            .generate_drops(1)
            .into_iter()
            .find(|i| i.id.0 == 71)
            .unwrap();
        assert_eq!(coins.stack, 550);
    }

    #[test]
    fn remix_journey_changes_preserve_shared_devourer_wounds_and_pending_hits() {
        let mut m = EntityManager::new();
        m.remix_world = true;
        m.set_difficulty_factor(1.0);
        m.spawn_devourer(WorldPos::new(800.0, 800.0));
        assert!(m.npcs.iter().all(|n| n.max_hp == 130));
        m.npcs[3].take_damage(13, Vec2::ZERO);
        m.set_difficulty_factor(2.0);
        m.resolve_shared_life(1);
        assert!(m.npcs.iter().all(|n| n.hp == 234 && n.max_hp == 260));
        m.set_difficulty_factor(1.0);
        m.resolve_shared_life(2);
        assert!(m.npcs.iter().all(|n| n.hp == 117 && n.max_hp == 130));
    }

    #[test]
    fn face_monster_walking_caps_differ_between_regular_and_remix_worlds() {
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        for (remix, expected) in [(false, 1.5), (true, 3.75)] {
            let mut npc = Npc::new_evil(EntityId(1), NpcId(181), WorldPos::new(200.0, 300.0));
            npc.apply_remix_rules(remix);
            for _ in 0..100 {
                npc.update_ai(WorldPos::new(1000.0, 300.0), &world, &registry);
            }
            assert!((npc.body.velocity.x - expected).abs() < 0.001);
        }
    }

    #[test]
    fn remix_flyers_rush_sooner_and_move_faster_than_normal_flyers() {
        let world = WorldMap::new(128, 128);
        let registry = TileRegistry::new();
        for kind in [6, 173] {
            let mut normal = Npc::new_evil(EntityId(1), NpcId(kind), WorldPos::new(400.0, 400.0));
            let mut remix = Npc::new_evil(EntityId(1), NpcId(kind), WorldPos::new(400.0, 400.0));
            remix.apply_remix_rules(true);
            let target = WorldPos::new(800.0, 400.0);
            for _ in 0..110 {
                normal.update_ai(target, &world, &registry);
                remix.update_ai(target, &world, &registry);
            }
            assert_eq!(
                normal.ai_state[0], 0.0,
                "Normal flyer stays in circling at tick 110"
            );
            assert_eq!(remix.ai_state[0], 1.0, "Remix flyer enters rush sooner");
            assert!(remix.body.velocity.length() > normal.body.velocity.length());
        }
    }
}
