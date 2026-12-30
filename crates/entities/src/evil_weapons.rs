//! Orb weapons and persistent light pets, sharing the ordinary projectile combat path.

use crate::{manager::EntityManager, projectile::Projectile};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{EntityId, ItemId, ProjectileId, WorldPos};
use terraria_world::prelude::{TileRegistry, WorldMap};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub enum ProjectileMotion {
    #[default]
    Ballistic,
    DeerIceSpike {
        age: u32,
        delay: u32,
        anchor: Vec2,
        height: f32,
    },
    Spear {
        age: u32,
        aim: Vec2,
    },
    SpearShockwave {
        age: u32,
        aim: Vec2,
    },
    Flail {
        age: u32,
        phase: u8,
        aim: Vec2,
        held: bool,
    },
    RainCloud {
        age: u32,
    },
    LightPet {
        age: u32,
    },
    VanityPet {
        age: u32,
        airborne: bool,
        trail: [Vec2; 12],
    },
}

impl Projectile {
    pub(crate) fn step_special_motion(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        owner: Option<WorldPos>,
    ) -> bool {
        let center = owner.unwrap_or(self.origin_pos).0 + Vec2::new(10.0, 21.0);
        match &mut self.motion {
            ProjectileMotion::Ballistic => return false,
            ProjectileMotion::DeerIceSpike { .. } => {
                self.step_deer_ice_spike();
            }
            ProjectileMotion::Spear { age, aim } => {
                *age += 1;
                let phase = (*age as f32 / 31.0).min(1.0);
                let reach = 28.0 + (phase * std::f32::consts::PI).sin() * 44.0;
                self.body.position = WorldPos(center + *aim * reach - self.body.size * 0.5);
                self.rotation = aim.y.atan2(aim.x) + 3.0 * std::f32::consts::FRAC_PI_4;
                if *age >= 31 {
                    self.active = false;
                }
            }
            ProjectileMotion::SpearShockwave { age, aim } => {
                *age += 1;
                self.body.position.0 += *aim * 6.0;
                if *age >= 8 {
                    self.active = false;
                }
            }
            ProjectileMotion::Flail {
                age,
                phase,
                aim,
                held,
            } => {
                *age += 1;
                self.origin_pos = WorldPos(center);
                match *phase {
                    0 if *held => {
                        let angle = *age as f32 * 0.32 * if aim.x < 0.0 { -1.0 } else { 1.0 };
                        self.body.position = WorldPos(
                            center + Vec2::new(angle.cos(), angle.sin()) * 44.0
                                - self.body.size * 0.5,
                        );
                    }
                    0 => {
                        *phase = 1;
                        *age = 0;
                        self.body.velocity = *aim * 16.0;
                    }
                    1 => {
                        let velocity = self.body.velocity;
                        terraria_physics::prelude::CollisionSolver::step(
                            &mut self.body,
                            world,
                            registry,
                        );
                        if self.body.against_wall_left || self.body.against_wall_right {
                            self.body.velocity.x = -velocity.x * 0.4;
                        }
                        if self.body.on_ground {
                            self.body.velocity.y = -velocity.y * 0.4;
                        }
                        if *age >= 15
                            || self.body.center().distance(center) > 240.0
                            || self.body.on_ground
                            || self.body.against_wall_left
                            || self.body.against_wall_right
                        {
                            *phase = 2;
                        }
                    }
                    _ => {
                        let delta = center - self.body.center();
                        if delta.length() < 20.0 {
                            self.active = false;
                        } else {
                            self.body.position.0 += delta.normalize_or_zero() * 18.0;
                        }
                    }
                }
                self.rotation += 0.15;
                self.lifetime_ticks = 2;
            }
            ProjectileMotion::RainCloud { age } => {
                *age += 1;
                self.body.velocity = Vec2::ZERO;
            }
            ProjectileMotion::LightPet { age } => {
                *age += 1;
                let target = center + Vec2::new(-42.0, -38.0 + (*age as f32 * 0.04).sin() * 5.0);
                let delta = target - self.body.center();
                if delta.length() > 800.0 {
                    self.body.position = WorldPos(target);
                } else {
                    self.body.position.0 += delta * 0.08;
                }
                self.lifetime_ticks = 2;
            }
            ProjectileMotion::VanityPet {
                age,
                airborne,
                trail,
            } => {
                crate::pets::step_pet(
                    &mut self.body,
                    self.proj_type.0,
                    age,
                    airborne,
                    trail,
                    center,
                    world,
                    registry,
                );
                self.lifetime_ticks = 2;
            }
        }
        true
    }
}

impl EntityManager {
    pub fn spawn_orb_weapon(
        &mut self,
        item: ItemId,
        pos: WorldPos,
        target: Vec2,
        damage: i32,
    ) -> EntityId {
        let aim = (target - pos.0).normalize_or_zero();
        let (kind, motion, lifetime, size, knockback) = match item {
            ItemId::ROTTED_FORK => (
                153,
                ProjectileMotion::Spear { age: 0, aim },
                32,
                Vec2::splat(26.0),
                5.0,
            ),
            ItemId::BALL_O_HURT => (
                25,
                ProjectileMotion::Flail {
                    age: 0,
                    phase: 0,
                    aim,
                    held: true,
                },
                2,
                Vec2::splat(26.0),
                7.0,
            ),
            ItemId::CRIMSON_ROD => (
                244,
                ProjectileMotion::RainCloud { age: 0 },
                3600,
                Vec2::new(54.0, 28.0),
                0.0,
            ),
            _ => panic!("Unsupported orb weapon {}", item.0),
        };
        if kind == 244 {
            self.projectiles
                .retain(|p| p.proj_type.0 != 244 || p.owner_id != EntityId(0));
        }
        let id = self.next_entity_id();
        let mut projectile = Projectile::new(
            id,
            ProjectileId(kind),
            pos,
            Vec2::ZERO,
            if kind == 244 { 0 } else { damage },
        );
        projectile.motion = motion;
        projectile.body.size = size;
        projectile.body.gravity = if kind == 25 { 0.2 } else { 0.0 };
        projectile.knockback = knockback;
        projectile.lifetime_ticks = lifetime;
        projectile.penetrations = -1;
        projectile.pass_through_tiles = true;
        if kind == 244 {
            projectile.body.position = WorldPos(target - size * 0.5);
            // Cloud itself is harmless; rain uses the weapon's current damage.
            projectile.max_range = damage as f32;
        }
        self.projectiles.push(projectile);
        id
    }

    pub fn set_light_pet(&mut self, item: Option<ItemId>, pos: WorldPos) {
        let kind = match item {
            Some(ItemId::SHADOW_ORB) => 18,
            Some(ItemId::CRIMSON_HEART) => 500,
            _ => 0,
        };
        self.projectiles.retain(|p| {
            !matches!(p.motion, ProjectileMotion::LightPet { .. }) || p.proj_type.0 == kind
        });
        if kind == 0
            || self
                .projectiles
                .iter()
                .any(|p| p.active && p.proj_type.0 == kind)
        {
            return;
        }
        let id = self.next_entity_id();
        let mut pet = Projectile::new(id, ProjectileId(kind), pos, Vec2::ZERO, 0);
        pet.motion = ProjectileMotion::LightPet { age: 0 };
        pet.body.size = Vec2::splat(22.0);
        pet.pass_through_tiles = true;
        self.projectiles.push(pet);
    }

    pub(crate) fn spawn_weapon_emissions(&mut self) {
        let waves: Vec<_> = self
            .projectiles
            .iter()
            .filter_map(|p| {
                if let ProjectileMotion::Spear { age: 15, aim } = p.motion {
                    if p.active {
                        return Some((
                            WorldPos(p.body.center() + aim * 54.0),
                            aim,
                            p.damage,
                            p.knockback,
                        ));
                    }
                }
                None
            })
            .collect();
        for (pos, aim, damage, knockback) in waves {
            let id = self.next_entity_id();
            let mut wave = Projectile::new(id, ProjectileId(153), pos, Vec2::ZERO, damage);
            wave.motion = ProjectileMotion::SpearShockwave { age: 0, aim };
            wave.body.size = Vec2::splat(28.0);
            wave.body.position.0 -= wave.body.size * 0.5;
            wave.body.gravity = 0.0;
            wave.lifetime_ticks = 9;
            wave.penetrations = -1;
            wave.knockback = knockback;
            wave.pass_through_tiles = true;
            self.projectiles.push(wave);
        }
        let rain: Vec<_> = self
            .projectiles
            .iter()
            .filter_map(|p| {
                if let ProjectileMotion::RainCloud { age } = p.motion {
                    if p.active && age > 0 && age.is_multiple_of(8) {
                        let offset = ((age.wrapping_mul(17) % 40) as f32) - 20.0;
                        return Some((
                            WorldPos(p.body.center() + Vec2::new(offset, 14.0)),
                            p.max_range as i32,
                        ));
                    }
                }
                None
            })
            .collect();
        for (pos, damage) in rain {
            let id = self.next_entity_id();
            let mut drop = Projectile::new(id, ProjectileId(245), pos, Vec2::new(0.0, 6.0), damage);
            drop.body.size = Vec2::new(4.0, 12.0);
            drop.body.gravity = 0.1;
            drop.knockback = 0.0;
            drop.lifetime_ticks = 180;
            self.projectiles.push(drop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_items::prelude::Inventory;

    #[test]
    fn spear_tracks_owner_and_flail_returns_after_release() {
        let world = WorldMap::new(128, 128);
        let registry = TileRegistry::new();
        let mut manager = EntityManager::new();
        let owner = WorldPos::new(800.0, 800.0);
        manager.spawn_orb_weapon(ItemId::ROTTED_FORK, owner, Vec2::new(1200.0, 800.0), 17);
        for _ in 0..15 {
            manager.update(&world, &registry, owner, &mut Inventory::new(), 9999);
        }
        assert!(manager.projectiles[0].body.center().x > owner.x() + 75.0);
        manager.update(&world, &registry, owner, &mut Inventory::new(), 9999);
        assert!(manager
            .projectiles
            .iter()
            .any(|p| matches!(p.motion, ProjectileMotion::SpearShockwave { .. })));
        for _ in 0..20 {
            manager.update(&world, &registry, owner, &mut Inventory::new(), 9999);
        }
        assert!(manager.projectiles.is_empty());
        manager.spawn_orb_weapon(ItemId::BALL_O_HURT, owner, Vec2::new(1200.0, 800.0), 32);
        for _ in 0..30 {
            manager.update(&world, &registry, owner, &mut Inventory::new(), 9999);
        }
        assert!(
            manager.projectiles[0]
                .body
                .center()
                .distance(owner.0 + Vec2::new(10.0, 21.0))
                < 45.0
        );
        if let ProjectileMotion::Flail { held, .. } = &mut manager.projectiles[0].motion {
            *held = false;
        }
        for _ in 0..60 {
            manager.update(&world, &registry, owner, &mut Inventory::new(), 9999);
        }
        assert!(manager.projectiles.is_empty());
    }

    #[test]
    fn cloud_replaces_previous_cloud_rains_and_pet_toggle_is_unique() {
        let mut manager = EntityManager::new();
        let pos = WorldPos::new(800.0, 800.0);
        for _ in 0..2 {
            manager.spawn_orb_weapon(ItemId::CRIMSON_ROD, pos, Vec2::new(850.0, 700.0), 12);
        }
        assert_eq!(manager.projectiles.len(), 1);
        for _ in 0..10 {
            manager.update(
                &WorldMap::new(128, 128),
                &TileRegistry::new(),
                pos,
                &mut Inventory::new(),
                9999,
            );
        }
        let drop = manager
            .projectiles
            .iter()
            .find(|p| p.proj_type.0 == 245)
            .unwrap();
        assert_eq!(drop.damage, 12);
        assert!(drop.body.velocity.y > 0.0);
        for _ in 0..2 {
            manager.set_light_pet(Some(ItemId::SHADOW_ORB), pos);
        }
        assert_eq!(
            manager
                .projectiles
                .iter()
                .filter(|p| p.proj_type.0 == 18)
                .count(),
            1
        );
        manager.set_light_pet(Some(ItemId::CRIMSON_HEART), pos);
        assert!(!manager.projectiles.iter().any(|p| p.proj_type.0 == 18));
        manager.set_light_pet(None, pos);
        assert!(!manager.projectiles.iter().any(|p| p.proj_type.0 == 500));
    }
}
