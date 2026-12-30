//! Native early-game arrow properties and liquid extinguishing.
use crate::projectile::Projectile;
use terraria_core::prelude::{LiquidType, ProjectileId, TilePos, TILE_SIZE};
use terraria_world::prelude::WorldMap;

impl Projectile {
    /// Called on a newly spawned ordinary arrow, after bow/ammo statistics combine.
    pub fn configure_arrow(&mut self, kind: ProjectileId) {
        self.proj_type = kind;
        if let Some(beh) = u16::try_from(kind.0)
            .ok()
            .and_then(crate::proj_behavior_catalog::lookup_proj_behavior)
        {
            let light = beh.light_f32();
            self.light = light;
            self.light_intensity = light;
            self.ignore_water = beh.ignore_water();
            self.extra_updates = beh.extra_updates;
        }
        match kind.0 {
            4 => self.penetrations = 5,
            5 => {
                self.penetrations = -1;
                self.body.gravity = 0.0;
                // Jester's Arrow performs two movement updates per game tick.
                self.extra_updates = 1;
                self.lifetime_ticks = 240;
            }
            _ => {}
        }
    }

    pub fn extinguish_arrow_in_liquid(&mut self, world: &WorldMap) {
        if self.proj_type.0 != 2 {
            return;
        }
        let min = self.body.position.to_tile_pos();
        let max =
            terraria_core::prelude::WorldPos(self.body.position.0 + self.body.size).to_tile_pos();
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let Some(tile) = world.get_tile(TilePos::new(x, y)) else {
                    continue;
                };
                let (kind, amount) = tile.liquid();
                if amount == 0
                    || !matches!(
                        kind,
                        LiquidType::Water | LiquidType::Honey | LiquidType::Shimmer
                    )
                {
                    continue;
                }
                let surface = (y + 1) as f32 * TILE_SIZE - f32::from(amount) / 255.0 * TILE_SIZE;
                if self.body.position.x() + self.body.size.x > x as f32 * TILE_SIZE
                    && self.body.position.x() < (x + 1) as f32 * TILE_SIZE
                    && self.body.position.y() + self.body.size.y > surface
                    && self.body.position.y() < (y + 1) as f32 * TILE_SIZE
                {
                    // Retain damage and velocity; only the flame/light/debuff disappear.
                    self.proj_type = ProjectileId(1);
                    self.light = 0.0;
                    self.light_intensity = 0.0;
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use terraria_core::prelude::{EntityId, WorldPos};
    use terraria_world::prelude::{Tile, TileRegistry};

    #[test]
    fn jester_arrow_moves_twice_without_gravity_and_expires_after_two_seconds() {
        let world = WorldMap::new(200, 50);
        let mut shot = Projectile::new_arrow(
            EntityId(1),
            EntityId(0),
            WorldPos::new(100.0, 100.0),
            Vec2::new(6.6, 0.0),
            14,
            4.0,
        );
        shot.configure_arrow(ProjectileId(5));
        let start = shot.body.position;
        shot.step(&world, &TileRegistry::new());
        assert!((shot.body.position.x() - start.x() - 13.2).abs() < 0.001);
        assert_eq!(shot.body.position.y(), start.y());
        for _ in 1..119 {
            shot.step(&world, &TileRegistry::new());
        }
        assert!(shot.active);
        shot.step(&world, &TileRegistry::new());
        assert!(!shot.active);
        assert_eq!(shot.penetrations, -1);
    }

    #[test]
    fn flaming_arrow_extinguishes_only_on_actual_contact_with_water_honey_or_shimmer() {
        for kind in [
            LiquidType::Water,
            LiquidType::Honey,
            LiquidType::Shimmer,
            LiquidType::Lava,
        ] {
            let world = WorldMap::new(20, 20);
            let mut tile = Tile::EMPTY;
            tile.set_liquid(kind, 64);
            world.set_tile(TilePos::new(5, 5), tile);
            let mut shot = Projectile::new_arrow(
                EntityId(1),
                EntityId(0),
                WorldPos::new(80.0, 80.0),
                Vec2::ZERO,
                11,
                2.0,
            );
            shot.configure_arrow(ProjectileId(2));
            shot.extinguish_arrow_in_liquid(&world);
            assert_eq!(
                shot.proj_type.0, 2,
                "Air above a shallow pool must not extinguish"
            );
            shot.body.position = WorldPos::new(70.0, 92.0);
            shot.extinguish_arrow_in_liquid(&world);
            assert_eq!(
                shot.proj_type.0, 2,
                "Touching a pool's side without overlap is still dry"
            );
            shot.body.position = WorldPos::new(80.0, 88.0);
            shot.extinguish_arrow_in_liquid(&world);
            assert_eq!(
                shot.proj_type.0,
                if kind == LiquidType::Lava { 2 } else { 1 }
            );
            assert_eq!(shot.damage, 11);
        }
    }

    #[test]
    fn jester_substeps_stop_at_a_wall_that_the_combined_step_would_skip() {
        let world = WorldMap::new(20, 20);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        world.set_tile(TilePos::new(7, 6), tile);
        let mut shot = Projectile::new_arrow(
            EntityId(1),
            EntityId(0),
            WorldPos::new(100.0, 100.0),
            Vec2::new(12.0, 0.0),
            14,
            4.0,
        );
        shot.configure_arrow(ProjectileId(5));
        shot.step(&world, &TileRegistry::new());
        assert!(!shot.active);
        assert!(shot.body.position.x() < 112.0);
    }
}
