//! Boss attack IDs and mode-specific damage. Trajectory/timing parity is separate.
use crate::projectile::Projectile;
use glam::Vec2;
use terraria_core::prelude::{EntityId, ProjectileId, WorldPos};

pub fn new_boss_projectile(
    id: EntityId,
    owner: EntityId,
    kind: ProjectileId,
    pos: WorldPos,
    velocity: Vec2,
    mode: u8,
) -> Option<Projectile> {
    let multiplier = match mode {
        1 => 2,
        2 => 3,
        _ => 1,
    };
    let (damage, size, gravity, through_tiles, lifetime) = match kind.0 {
        719 => (22, Vec2::new(10.0, 18.0), 0.0, false, 300),
        961 => (26, Vec2::new(16.0, 32.0), 0.0, true, 120),
        962 => (36, Vec2::splat(16.0), 0.35, true, 240),
        965 => (20, Vec2::splat(24.0), 0.0, true, 180),
        _ => return None,
    };
    let mut p = Projectile::new(id, kind, pos, velocity, damage * multiplier);
    p.owner_id = owner;
    p.body.size = size;
    p.body.gravity = gravity;
    p.pass_through_tiles = through_tiles;
    p.lifetime_ticks = lifetime;
    p.rotation = velocity.y.atan2(velocity.x) + std::f32::consts::FRAC_PI_2;
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::EntityManager;
    use terraria_items::inventory::Inventory;
    use terraria_world::prelude::{TileRegistry, WorldMap};

    #[test]
    fn deer_debris_passes_through_terrain_without_losing_damage_or_owner() {
        let world = WorldMap::new(60, 60);
        let mut tile = terraria_world::tile::Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        for x in 0..60 {
            world.set_tile(terraria_core::prelude::TilePos::new(x, 12), tile);
        }
        let mut p = new_boss_projectile(
            EntityId(1),
            EntityId(99),
            terraria_core::prelude::ProjectileId(962),
            WorldPos::new(160.0, 170.0),
            Vec2::new(0.0, 6.0),
            1,
        )
        .unwrap();
        for _ in 0..12 {
            p.step(&world, &TileRegistry::new());
        }
        assert!(p.active && p.body.position.y() > 208.0);
        assert_eq!((p.damage, p.owner_id), (72, EntityId(99)));
    }

    #[test]
    fn manager_emissions_keep_boss_owner_native_ids_and_mode_damage() {
        let world = WorldMap::new(300, 180);
        for mode in 0..=2 {
            let mut m = EntityManager::new();
            m.game_mode = mode;
            let queen = m.spawn_queen_bee(WorldPos::new(1200.0, 800.0));
            let deer = m.spawn_deerclops(WorldPos::new(2400.0, 1500.0));
            for (owner, kind) in [(queen, 719), (deer, 961), (deer, 962), (deer, 965)] {
                let n = m.npcs.iter_mut().find(|n| n.id == owner).unwrap();
                n.pending_spawns.push((
                    terraria_core::prelude::NpcId(kind),
                    n.body.position,
                    Vec2::new(2.0, -3.0),
                ));
            }
            m.update(
                &world,
                &TileRegistry::new(),
                WorldPos::new(400.0, 500.0),
                &mut Inventory::new(),
                9999,
            );
            for (owner, kind, base) in [
                (queen, 719, 22),
                (deer, 961, 26),
                (deer, 962, 36),
                (deer, 965, 20),
            ] {
                let p = m
                    .projectiles
                    .iter()
                    .find(|p| p.owner_id == owner && p.proj_type.0 == kind)
                    .unwrap();
                assert_eq!(p.damage, base * (i32::from(mode) + 1));
                assert_ne!(p.owner_id, EntityId(0));
            }
            assert!(!m.projectiles.iter().any(|p| p.proj_type.0 == 964));
        }
    }

    #[test]
    fn hornet_manager_applies_difficulty_exactly_once() {
        for (factor, hp, damage) in [(0.5, 24, 13), (1.0, 48, 26), (2.0, 96, 52), (3.0, 144, 78)] {
            let mut m = EntityManager::new();
            m.set_difficulty_factor(factor);
            let id = m.spawn_hornet(WorldPos::new(1000.0, 1000.0));
            let n = m.npcs.iter().find(|n| n.id == id).unwrap();
            assert_eq!((n.hp, n.max_hp, n.damage), (hp, hp, damage));
        }
    }

    #[test]
    fn jungle_rewards_use_real_bezoar_and_expert_additional_roll() {
        use terraria_core::prelude::{ItemId, NpcId};
        let drops = |mode, seed| crate::jungle::generate_jungle_drops(NpcId(42), None, seed, mode);
        let has = |mode, seed| drops(mode, seed).iter().any(|i| i.id == ItemId(887));
        let mut classic = false;
        let mut extra = false;
        for seed in 0..2000 {
            assert!(!drops(0, seed).iter().any(|i| i.id == ItemId(888)));
            if has(0, seed) {
                classic = true;
                assert!(has(1, seed));
            }
            if !has(0, seed) && has(1, seed) {
                extra = true;
            }
        }
        assert!(classic && extra);
    }
}
