//! Effective spawn occupancy is distinct from the physical NPC instance count.
use crate::manager::EntityManager;
use crate::npc::Npc;
use glam::Vec2;
use terraria_core::types::AABB;

impl Npc {
    /// Audited costs for currently implemented enemies. Remix visual scaling
    /// does not change the variant's effective count.
    pub fn spawn_slot_cost(&self) -> f32 {
        if !self.active || self.friendly {
            return 0.0;
        }
        match self.npc_type.0 {
            6 | 173 => match self.variant_net_id.map(|id| id.0) {
                Some(-11 | -22) => 0.85,
                Some(-12 | -23) => 1.15,
                _ => 1.0,
            },
            42 => match self.variant_net_id.map(|id| id.0) {
                Some(-56 | -58 | -60 | -62 | -64) => 0.85,
                Some(-57 | -59 | -61 | -63 | -65) => 1.15,
                _ => 1.0,
            },
            4 | 13 | 50 | 266 => 5.0,
            7 => 3.5,
            8 | 9 | 11 | 12 | 14 | 15 | 30 | 36 | 666 => 0.0,
            16 | 32 => 2.0,
            23 | 47 | 49 | 51 | 57 | 267 | 464 | 465 | 535 => 0.5,
            34 => 0.75,
            35 => 6.0,
            _ => 1.0,
        }
    }
}

impl EntityManager {
    /// Whole-manager diagnostic; natural spawning uses the player-local count.
    pub fn occupied_spawn_slots(&self) -> f32 {
        self.npcs.iter().map(Npc::spawn_slot_cost).sum()
    }

    /// The documented active region is 504 by 315 tiles, centered on each NPC.
    /// Count only regions overlapping the player's actual hitbox.
    pub fn occupied_spawn_slots_near(&self, player: AABB) -> f32 {
        let half_region = Vec2::new(504.0, 315.0) * 8.0;
        self.npcs
            .iter()
            .filter(|n| {
                let center = n.body.center();
                AABB::new(center - half_region, center + half_region).intersects(&player)
            })
            .map(Npc::spawn_slot_cost)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{NpcId, TilePos, WorldPos};
    use terraria_world::prelude::{Tile, TileRegistry, WorldMap};

    #[test]
    fn evil_flyer_variants_have_fractional_costs_independent_of_remix_size() {
        for remix in [false, true] {
            let mut manager = EntityManager::new();
            manager.remix_world = remix;
            for (id, expected) in [
                (6, 1.0),
                (-11, 0.85),
                (-12, 1.15),
                (173, 1.0),
                (-22, 0.85),
                (-23, 1.15),
            ] {
                let entity = manager.spawn_evil_enemy(NpcId(id), WorldPos::new(800.0, 800.0));
                let npc = manager.npcs.iter().find(|n| n.id == entity).unwrap();
                assert_eq!(npc.spawn_slot_cost(), expected);
            }
            assert!((manager.occupied_spawn_slots() - 6.0).abs() < 0.001);
        }
    }

    #[test]
    fn split_eater_heads_and_existing_bosses_use_creature_costs() {
        let mut manager = EntityManager::new();
        manager.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        assert_eq!(manager.occupied_spawn_slots(), 5.0);
        manager.npcs[20].take_damage(10000, Vec2::ZERO);
        manager.sync_evil_links();
        assert_eq!(
            manager.occupied_spawn_slots(),
            10.0,
            "Each surviving fragment has its own head"
        );
        manager.spawn_giant_worm(WorldPos::new(800.0, 800.0), 6);
        assert_eq!(manager.occupied_spawn_slots(), 11.0);
        manager.spawn_eye_of_cthulhu(WorldPos::new(800.0, 800.0));
        assert_eq!(manager.occupied_spawn_slots(), 16.0);
        manager.spawn_skeletron(WorldPos::new(800.0, 800.0));
        assert_eq!(
            manager.occupied_spawn_slots(),
            22.0,
            "Skeletron hands cost zero"
        );
        manager.spawn_cave_bat(WorldPos::new(800.0, 800.0));
        manager.spawn_dark_caster(WorldPos::new(800.0, 800.0));
        manager.spawn_cursed_skull(WorldPos::new(800.0, 800.0));
        assert_eq!(manager.occupied_spawn_slots(), 25.25);
        manager.npcs[0].friendly = true;
        assert_eq!(manager.occupied_spawn_slots(), 20.25);
    }

    #[test]
    fn active_region_overlap_uses_both_axes_and_player_hitbox_edges() {
        let mut manager = EntityManager::new();
        manager.spawn_evil_enemy(NpcId(6), WorldPos::new(800.0, 800.0));
        let player = AABB::from_pos_size(Vec2::new(800.0, 800.0), Vec2::new(20.0, 42.0));
        let half = Vec2::new(504.0, 315.0) * 8.0;
        let size = manager.npcs[0].body.size;
        for axis in 0..2 {
            for positive in [false, true] {
                let mut center = player.center();
                center[axis] = if positive {
                    player.max[axis] + half[axis]
                } else {
                    player.min[axis] - half[axis]
                };
                manager.npcs[0].body.position = WorldPos(center - size * 0.5);
                assert_eq!(
                    manager.occupied_spawn_slots_near(player),
                    0.0,
                    "Touching edges do not overlap"
                );
                center[axis] += if positive { -1.0 } else { 1.0 };
                manager.npcs[0].body.position = WorldPos(center - size * 0.5);
                assert_eq!(manager.occupied_spawn_slots_near(player), 1.0);
            }
        }
        manager.npcs[0].active = false;
        assert_eq!(manager.occupied_spawn_slots_near(player), 0.0);
    }

    #[test]
    fn worm_segments_do_not_consume_extra_spawn_capacity_in_regular_or_remix_worlds() {
        for remix in [false, true] {
            let mut manager = EntityManager::new();
            manager.remix_world = remix;
            manager.spawn_devourer(WorldPos::new(800.0, 800.0));
            assert!(manager.npcs.len() >= 10);
            assert_eq!(manager.occupied_spawn_slots(), 3.5);
            let flyer = manager.spawn_evil_enemy(NpcId(6), WorldPos::new(900.0, 800.0));
            assert_eq!(manager.occupied_spawn_slots(), 4.5);
            manager
                .npcs
                .iter_mut()
                .find(|n| n.id == flyer)
                .unwrap()
                .friendly = true;
            assert_eq!(manager.occupied_spawn_slots(), 3.5);
            manager
                .npcs
                .iter_mut()
                .find(|n| n.npc_type.0 == 7)
                .unwrap()
                .active = false;
            assert_eq!(manager.occupied_spawn_slots(), 0.0);
        }
    }

    #[test]
    fn natural_spawn_capacity_uses_the_fractional_creature_cost_instead_of_vec_length() {
        let world = WorldMap::new(200, 100);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 23;
        for x in 0..200 {
            for y in 31..36 {
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let mut manager = EntityManager::new();
        manager.spawn_devourer(WorldPos::new(800.0, 400.0));
        for _ in 0..2 {
            manager.spawn_evil_enemy(NpcId(6), WorldPos::new(800.0, 400.0));
        }
        assert_eq!(manager.occupied_spawn_slots(), 5.5);
        let count = manager.npcs.len();
        let player = WorldPos::new(800.0, 480.0);
        let context = crate::spawn_schedule::SpawnContext {
            biome: terraria_world::biome::BiomeType::Corruption,
            meteorite: false,
            surface_layer: 100,
            is_daytime: true,
            recently_active: true,
            shadow_candle: false,
        };
        for tick in 1..=10000 {
            manager.check_spawns_with_context(&world, &TileRegistry::new(), player, tick, context);
            if manager.npcs.len() > count {
                break;
            }
        }
        assert_eq!(manager.npcs.len(), count + 1);
        assert!((6.35..=6.65).contains(&manager.occupied_spawn_slots()));
        for tick in 10001..=11000 {
            manager.check_spawns_with_context(&world, &TileRegistry::new(), player, tick, context);
        }
        assert_eq!(manager.npcs.len(), count + 1);
        // A distant active population must not suppress this player's spawns.
        for npc in &mut manager.npcs {
            npc.body.position = WorldPos::new(-10000.0, -10000.0);
        }
        for tick in 11001..=21000 {
            manager.check_spawns_with_context(&world, &TileRegistry::new(), player, tick, context);
            if manager.npcs.len() > count + 1 {
                break;
            }
        }
        assert_eq!(manager.npcs.len(), count + 2);
    }

    #[test]
    fn vile_spit_costs_zero_slots_and_brain_and_creepers_match_vanilla_weights() {
        let mut manager = EntityManager::new();
        for _ in 0..8 {
            manager.spawn_evil_enemy(NpcId(666), WorldPos::new(800.0, 800.0));
        }
        assert_eq!(manager.occupied_spawn_slots(), 0.0);
        let meteor = manager.spawn_evil_enemy(NpcId::METEOR_HEAD, WorldPos::new(800.0, 800.0));
        assert_eq!(
            manager
                .npcs
                .iter()
                .find(|n| n.id == meteor)
                .unwrap()
                .spawn_slot_cost(),
            0.5
        );
        manager.spawn_brain_of_cthulhu(WorldPos::new(800.0, 800.0));
        // 0.5 (Meteor Head) + 5.0 (Brain) + 20 * 0.5 (Creepers) = 15.5
        assert_eq!(manager.occupied_spawn_slots(), 15.5);
    }

    #[test]
    fn milestone_11_mobs_and_events_have_accurate_spawn_slot_costs() {
        use terraria_core::ids::EntityId;
        let mut npc = Npc::new(
            EntityId(1),
            NpcId(42), // Hornet
            WorldPos::new(0.0, 0.0),
            Vec2::splat(32.0),
        );
        assert_eq!(npc.spawn_slot_cost(), 1.0);
        npc.variant_net_id = Some(NpcId(-56)); // Little Fatty
        assert_eq!(npc.spawn_slot_cost(), 0.85);
        npc.variant_net_id = Some(NpcId(-57)); // Big Fatty
        assert_eq!(npc.spawn_slot_cost(), 1.15);

        // Chaos Ball costs 0.0
        let chaos_ball = Npc::new(
            EntityId(2),
            NpcId(30),
            WorldPos::new(0.0, 0.0),
            Vec2::splat(16.0),
        );
        assert_eq!(chaos_ball.spawn_slot_cost(), 0.0);

        // King Slime costs 5.0, Spiked Slime minion costs 0.5
        let king_slime = Npc::new(
            EntityId(3),
            NpcId(50),
            WorldPos::new(0.0, 0.0),
            Vec2::splat(80.0),
        );
        assert_eq!(king_slime.spawn_slot_cost(), 5.0);
        let spiked_slime = Npc::new(
            EntityId(4),
            NpcId(535),
            WorldPos::new(0.0, 0.0),
            Vec2::splat(24.0),
        );
        assert_eq!(spiked_slime.spawn_slot_cost(), 0.5);

        // Jungle Bat (51) and Blood Moon critters (47, 464, 57, 465) cost 0.5
        for id in [51, 47, 464, 57, 465] {
            let critter = Npc::new(
                EntityId(5),
                NpcId(id),
                WorldPos::new(0.0, 0.0),
                Vec2::splat(20.0),
            );
            assert_eq!(critter.spawn_slot_cost(), 0.5);
        }

        // Goblins, Blood Zombies, Man Eater, Snatcher, Doctor Bones, etc. cost 1.0
        for id in [
            26, 27, 28, 29, 73, 111, 43, 56, 52, 58, 204, 219, 489, 490, 53, 536, 586, 587,
        ] {
            let standard = Npc::new(
                EntityId(6),
                NpcId(id),
                WorldPos::new(0.0, 0.0),
                Vec2::splat(20.0),
            );
            assert_eq!(standard.spawn_slot_cost(), 1.0);
        }
    }
}
