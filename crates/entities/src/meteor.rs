//! Meteor Heads share ordinary difficulty scaling and one-time death rewards.
use crate::manager::EntityManager;

pub(crate) fn is_space_layer(tile_y: i32, surface_layer: i32) -> bool {
    let sky_ceiling = ((surface_layer.max(0) as f32) * 0.35).floor() as i32;
    tile_y < sky_ceiling || tile_y < surface_layer - 150
}

pub(crate) fn is_ocean_zone(
    world: &terraria_world::world_map::WorldMap,
    tile_x: i32,
    tile_y: i32,
    surface_layer: i32,
) -> bool {
    world.width_tiles >= 4200
        && tile_y < surface_layer
        && (tile_x < 380 || tile_x > world.width_tiles as i32 - 380)
}

impl EntityManager {
    pub fn set_hard_mode(&mut self, enabled: bool) {
        if self.hard_mode == enabled {
            return;
        }
        self.hard_mode = enabled;
        let factor = self.difficulty_factor.unwrap_or(match self.game_mode {
            1 => 2.0,
            2 => 3.0,
            _ => 1.0,
        });
        for n in &mut self.npcs {
            if n.npc_type.0 == 23 && n.active && n.hp > 0 {
                n.hard_mode = enabled;
                n.applied_difficulty_factor = 0.0;
                n.apply_evil_difficulty_factor(factor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use terraria_core::prelude::{NpcId, TilePos, WorldPos};
    use terraria_items::prelude::Inventory;
    use terraria_world::{registry::TileRegistry, tile::Tile, world_map::WorldMap};
    #[test]
    fn meteor_heads_scale_in_both_progressions_and_preserve_wounds_when_hardmode_starts() {
        for (factor, pre, hard, damage_pre, damage_hard) in [
            (0.5, 13, 13, 20, 20),
            (1.0, 26, 26, 40, 40),
            (2.0, 52, 56, 80, 72),
            (3.0, 78, 84, 120, 108),
        ] {
            let mut m = EntityManager::new();
            m.set_difficulty_factor(factor);
            m.spawn_evil_enemy(NpcId::METEOR_HEAD, WorldPos::new(400.0, 400.0));
            assert_eq!(
                (m.npcs[0].max_hp, m.npcs[0].damage, m.npcs[0].defense),
                (pre, damage_pre, 6)
            );
            let old = m.npcs[0].hp / 2;
            m.npcs[0].hp = old;
            m.set_hard_mode(true);
            assert_eq!(
                (m.npcs[0].hp, m.npcs[0].max_hp, m.npcs[0].damage),
                (old * hard / pre, hard, damage_hard)
            );
            let snapshot = (m.npcs[0].hp, m.npcs[0].max_hp);
            m.set_hard_mode(true);
            assert_eq!((m.npcs[0].hp, m.npcs[0].max_hp), snapshot);
            m.spawn_evil_enemy(NpcId::METEOR_HEAD, WorldPos::new(500.0, 400.0));
            assert_eq!(m.npcs[1].hp, hard);
        }
    }
    #[test]
    fn meteor_spawn_threshold_requires_no_ground_and_keeps_other_biome_flags_and_tile_phasing() {
        let world = WorldMap::new(320, 180);
        let registry = TileRegistry::new();
        let center = TilePos::new(160, 80);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 37;
        for i in 0..74 {
            world.set_tile(TilePos::new(150 + i % 15, 110 + i / 15), t);
        }
        assert!(!terraria_world::biome::is_meteorite_biome(&world, center));
        let mut m = EntityManager::new();
        m.check_spawns_layer(&world, &registry, center.to_world_top_left(), true, 120, 90);
        assert!(m.npcs.is_empty());
        world.set_tile(TilePos::new(164, 114), t);
        assert!(terraria_world::biome::is_meteorite_biome(&world, center));
        t.tile_id = 25;
        for i in 0..300 {
            world.set_tile(TilePos::new(140 + i % 30, 90 + i / 30), t);
        }
        assert_eq!(
            terraria_world::biome::detect_biome(&world, center, 90.0, 130.0),
            terraria_world::biome::BiomeType::Corruption
        );
        for tick in 121..=1000 {
            m.check_spawns_layer(
                &world,
                &registry,
                center.to_world_top_left(),
                true,
                tick,
                90,
            );
            if !m.npcs.is_empty() {
                break;
            }
        }
        assert_eq!(m.npcs[0].npc_type, NpcId::METEOR_HEAD);
        m.npcs[0].body.position = WorldPos::new(2300.0, 1460.0);
        let before = m.npcs[0].body.position;
        let mut inv = Inventory::new();
        for _ in 0..30 {
            m.update(
                &world,
                &registry,
                WorldPos::new(2600.0, 1400.0),
                &mut inv,
                9999,
            );
        }
        assert!(m.npcs[0].body.position.x() > before.x());
        assert!(m.npcs[0].no_tile_collide);
        assert!(!terraria_world::biome::is_meteorite_biome(
            &world,
            TilePos::new(0, 0)
        ));
    }
    #[test]
    fn meteor_deaths_keep_one_reward_table_in_hardmode_and_can_drop_both_145_items() {
        let mut m = EntityManager::new();
        m.set_difficulty_factor(2.0);
        m.set_hard_mode(true);
        m.spawn_evil_enemy(NpcId::METEOR_HEAD, WorldPos::ZERO);
        let npc = &m.npcs[0];
        let mut ore = false;
        let mut painting = false;
        for seed in 0..2000 {
            let drops = npc.generate_drops(seed);
            ore |= drops.iter().any(|i| i.id.0 == 116);
            painting |= drops.iter().any(|i| i.id.0 == 5486);
            assert!(drops.iter().all(|i| matches!(i.id.0, 71..=74 | 116 | 5486)));
            assert_eq!(
                drops
                    .iter()
                    .filter(|i| i.id.0 == 72)
                    .map(|i| i.stack * 100)
                    .sum::<i32>()
                    + drops
                        .iter()
                        .filter(|i| i.id.0 == 71)
                        .map(|i| i.stack)
                        .sum::<i32>(),
                160
            );
        }
        assert!(ore && painting);
        m.npcs[0].take_damage(10000, Vec2::ZERO);
        m.resolve_npc_death_loot(1);
        let count = m.items.len();
        m.resolve_npc_death_loot(1);
        assert_eq!(m.items.len(), count);
    }

    #[test]
    fn meteor_heads_are_blocked_in_space_and_scale_in_hardmode_spawns() {
        let world = WorldMap::new(320, 180);
        let registry = TileRegistry::new();
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 37;
        for i in 0..75 {
            world.set_tile(TilePos::new(150 + i % 15, 25 + i / 15), t);
        }
        let space_pos = TilePos::new(160, 20);
        assert!(terraria_world::biome::is_meteorite_biome(&world, space_pos));
        assert!(is_space_layer(space_pos.y, 90));
        let mut m = EntityManager::new();
        m.set_hard_mode(true);
        m.set_difficulty_factor(2.0);
        for tick in 1..=500 {
            m.check_spawns_layer(
                &world,
                &registry,
                space_pos.to_world_top_left(),
                true,
                tick,
                90,
            );
        }
        assert!(
            m.npcs.is_empty(),
            "Meteor Heads must not spawn inside Space"
        );

        let surface_pos = TilePos::new(160, 60);
        assert!(!is_space_layer(surface_pos.y, 90));
        for tick in 1..=500 {
            m.check_spawns_layer(
                &world,
                &registry,
                surface_pos.to_world_top_left(),
                true,
                tick,
                90,
            );
            if !m.npcs.is_empty() {
                break;
            }
        }
        assert_eq!(m.npcs[0].npc_type, NpcId::METEOR_HEAD);
        assert_eq!((m.npcs[0].max_hp, m.npcs[0].damage), (56, 72));
    }
}
