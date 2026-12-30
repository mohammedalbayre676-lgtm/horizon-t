//! Non-combat companions occupy a separate slot from light pets.

use crate::{evil_weapons::ProjectileMotion, manager::EntityManager, projectile::Projectile};
use glam::Vec2;
use terraria_core::prelude::{ItemId, ProjectileId, WorldPos};
use terraria_physics::prelude::{CollisionSolver, PhysicsBody};
use terraria_world::prelude::{TileRegistry, WorldMap};

pub fn pet_projectile(item: ItemId) -> Option<i32> {
    match item {
        ItemId::EATERS_BONE => Some(175),
        ItemId::BONE_RATTLE => Some(499),
        ItemId::WRITHING_REMAINS => Some(883),
        ItemId::BRAIN_IN_A_JAR => Some(884),
        ItemId::MONSTER_MEAT => Some(959),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn step_pet(
    body: &mut PhysicsBody,
    kind: i32,
    age: &mut u32,
    airborne: &mut bool,
    trail: &mut [Vec2; 12],
    owner: Vec2,
    world: &WorldMap,
    registry: &TileRegistry,
) {
    *age = age.wrapping_add(1);
    let walking = matches!(kind, 499 | 884 | 959);
    let target = owner + Vec2::new(-48.0, -25.0);
    let delta = target - body.center();
    if delta.length() > 1200.0 {
        body.position = WorldPos(target - body.size * 0.5);
        *airborne = true;
    }
    if walking {
        if delta.length() > 400.0 || delta.y < -140.0 {
            *airborne = true;
        }
        if *airborne {
            body.velocity = body.velocity.lerp(delta.clamp_length_max(9.0), 0.12);
            body.position.0 += body.velocity;
            let floor = WorldPos(owner + Vec2::new(-48.0, 22.0)).to_tile_pos();
            if delta.length() < 60.0
                && world
                    .get_tile(floor)
                    .is_some_and(|t| t.is_solid() || t.is_solid_top())
            {
                body.position = WorldPos(
                    owner + Vec2::new(-48.0, 21.0) - Vec2::new(body.size.x * 0.5, body.size.y),
                );
                body.velocity = Vec2::ZERO;
                *airborne = false;
            }
        } else {
            let dx = owner.x - 48.0 - body.center().x;
            let speed = if dx.abs() < 16.0 {
                0.0
            } else {
                dx.signum() * (dx.abs() * 0.06).min(4.5)
            };
            body.velocity.x += (speed - body.velocity.x) * 0.15;
            if body.on_ground
                && (body.against_wall_left
                    || body.against_wall_right
                    || owner.y + 21.0 < body.position.y() - 40.0)
            {
                body.velocity.y = -5.0;
            }
            body.gravity = 0.4;
            CollisionSolver::step(body, world, registry);
        }
    } else {
        *airborne = true;
        let target = if kind == 883 {
            owner
                + Vec2::new(
                    -95.0 + (*age as f32 * 0.025).cos() * 50.0,
                    -44.0 + (*age as f32 * 0.025).sin() * 32.0,
                )
        } else {
            target + Vec2::new(-32.0, (*age as f32 * 0.055).sin() * 10.0)
        };
        body.velocity = body
            .velocity
            .lerp((target - body.center()).clamp_length_max(8.0), 0.08);
        body.position.0 += body.velocity;
    }
    let maximum = Vec2::new(
        world.width_tiles as f32 * 16.0,
        world.height_tiles as f32 * 16.0,
    ) - body.size;
    body.position.0 = body.position.0.clamp(Vec2::ZERO, maximum.max(Vec2::ZERO));
    trail[0] = body.center();
    for i in 1..trail.len() {
        let difference = trail[i - 1] - trail[i];
        if difference.length_squared() > 0.01 {
            trail[i] = trail[i - 1] - difference.normalize() * 12.0;
        }
    }
}

impl EntityManager {
    pub fn set_vanity_pet(&mut self, item: Option<ItemId>, position: WorldPos) {
        let kind = item.and_then(pet_projectile);
        self.projectiles.retain(|p| {
            !matches!(p.motion, ProjectileMotion::VanityPet { .. })
                || (p.active && Some(p.proj_type.0) == kind)
        });
        let Some(kind) = kind else {
            return;
        };
        if self
            .projectiles
            .iter()
            .any(|p| p.active && p.proj_type == ProjectileId(kind))
        {
            return;
        }
        let id = self.next_entity_id();
        let mut pet = Projectile::new(id, ProjectileId(kind), position, Vec2::ZERO, 0);
        pet.body.size = if matches!(kind, 499 | 884 | 959) {
            Vec2::new(22.0, 28.0)
        } else {
            Vec2::splat(22.0)
        };
        pet.body.gravity = 0.0;
        pet.motion = ProjectileMotion::VanityPet {
            age: 0,
            airborne: true,
            trail: [pet.body.center(); 12],
        };
        pet.pass_through_tiles = true;
        pet.lifetime_ticks = 2;
        self.projectiles.push(pet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::TilePos;
    use terraria_items::prelude::Inventory;

    #[test]
    fn vanity_pet_replacement_coexists_with_light_pet_and_never_deals_damage() {
        let mut manager = EntityManager::new();
        let owner = WorldPos::new(800.0, 800.0);
        manager.set_light_pet(Some(ItemId::SHADOW_ORB), owner);
        let world = WorldMap::new(256, 128);
        for item in [
            ItemId::EATERS_BONE,
            ItemId::BONE_RATTLE,
            ItemId::WRITHING_REMAINS,
            ItemId::BRAIN_IN_A_JAR,
            ItemId::MONSTER_MEAT,
        ] {
            manager.set_vanity_pet(Some(item), owner);
            manager.set_vanity_pet(Some(item), owner);
            assert_eq!(manager.projectiles.len(), 2);
            for _ in 0..100 {
                manager.update(
                    &world,
                    &TileRegistry::new(),
                    owner,
                    &mut Inventory::new(),
                    9999,
                );
            }
            let pet = manager
                .projectiles
                .iter()
                .find(|p| matches!(p.motion, ProjectileMotion::VanityPet { .. }))
                .unwrap();
            assert_eq!(pet.damage, 0);
            assert!(pet.active && pet.body.position.0.is_finite());
            assert!(pet.body.center().distance(owner.0) < 160.0);
        }
        manager.set_vanity_pet(None, owner);
        assert_eq!(manager.projectiles.len(), 1);
        assert!(matches!(
            manager.projectiles[0].motion,
            ProjectileMotion::LightPet { .. }
        ));
    }

    #[test]
    fn walking_pet_lands_and_returns_after_owner_teleport_while_worm_trail_stays_linked() {
        let world = WorldMap::new(256, 128);
        let mut tile = terraria_world::tile::Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 0;
        for x in 0..256 {
            world.set_tile(TilePos::new(x, 60), tile);
        }
        let owner = WorldPos::new(800.0, 60.0 * 16.0 - 42.0);
        let mut manager = EntityManager::new();
        manager.set_vanity_pet(Some(ItemId::BONE_RATTLE), owner);
        for _ in 0..120 {
            manager.update(
                &world,
                &TileRegistry::new(),
                owner,
                &mut Inventory::new(),
                9999,
            );
        }
        assert!(matches!(
            manager.projectiles[0].motion,
            ProjectileMotion::VanityPet {
                airborne: false,
                ..
            }
        ));
        assert!(manager.projectiles[0].body.on_ground);
        manager.set_vanity_pet(Some(ItemId::WRITHING_REMAINS), owner);
        let far = WorldPos::new(3000.0, 800.0);
        for _ in 0..120 {
            manager.update(
                &world,
                &TileRegistry::new(),
                far,
                &mut Inventory::new(),
                9999,
            );
        }
        let pet = &manager.projectiles[0];
        assert!(pet.body.center().distance(far.0) < 160.0);
        if let ProjectileMotion::VanityPet { trail, .. } = pet.motion {
            assert!(trail
                .windows(2)
                .all(|pair| (pair[0].distance(pair[1]) - 12.0).abs() < 0.01));
        } else {
            panic!("Expected worm companion");
        }
    }

    #[test]
    fn airborne_walking_pet_snaps_onto_solid_top_platforms_unless_actuated() {
        let world = WorldMap::new(256, 128);
        let mut platform = terraria_world::tile::Tile::EMPTY;
        platform.set_active(true);
        platform.tile_id = 19;
        platform.set_in_active(true);
        for x in 0..256 {
            world.set_tile(TilePos::new(x, 60), platform);
        }

        let start = WorldPos::new(200.0, 60.0 * 16.0 - 42.0);
        let owner = WorldPos::new(800.0, 60.0 * 16.0 - 42.0);
        let mut manager = EntityManager::new();
        manager.set_vanity_pet(Some(ItemId::BONE_RATTLE), start);
        for _ in 0..90 {
            manager.update(
                &world,
                &TileRegistry::new(),
                owner,
                &mut Inventory::new(),
                9999,
            );
        }
        assert!(matches!(
            manager.projectiles[0].motion,
            ProjectileMotion::VanityPet { airborne: true, .. }
        ));

        platform.set_in_active(false);
        for x in 0..256 {
            world.set_tile(TilePos::new(x, 60), platform);
        }
        let mut landed = false;
        for _ in 0..120 {
            manager.update(
                &world,
                &TileRegistry::new(),
                owner,
                &mut Inventory::new(),
                9999,
            );
            if matches!(
                manager.projectiles[0].motion,
                ProjectileMotion::VanityPet {
                    airborne: false,
                    ..
                }
            ) {
                landed = true;
                break;
            }
        }
        assert!(
            landed,
            "Airborne walking pet must snap onto unactuated platforms"
        );
    }
}
