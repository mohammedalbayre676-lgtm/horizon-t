//! Ground-anchored ice hazards. Wave cadence and scaling are clean-room estimates.
use crate::{evil_weapons::ProjectileMotion, projectile::Projectile};
use glam::Vec2;
use terraria_core::prelude::{TilePos, WorldPos};
use terraria_world::prelude::WorldMap;

/// Bounded ground search near a slam. Never manufacture spikes in empty space.
pub(crate) fn ice_ground(world: &WorldMap, x: f32, near_y: f32) -> Option<Vec2> {
    let tx = (x / 16.0).floor() as i32;
    let ty = (near_y / 16.0).floor() as i32;
    (ty - 8..=ty + 12)
        .filter_map(|y| {
            let tile = world.get_tile(TilePos::new(tx, y))?;
            let above = world.get_tile(TilePos::new(tx, y - 1))?;
            (tile.is_solid() && !above.is_solid()).then_some(Vec2::new(x, y as f32 * 16.0))
        })
        .min_by(|a, b| (a.y - near_y).abs().total_cmp(&(b.y - near_y).abs()))
}

impl Projectile {
    pub fn set_deer_ice_spike(&mut self, anchor: Vec2, index: u32) {
        self.motion = ProjectileMotion::DeerIceSpike {
            age: 0,
            delay: index.saturating_sub(1) * 4,
            anchor,
            height: 48.0 + index.clamp(1, 5) as f32 * 16.0,
        };
        self.body.position = WorldPos(anchor);
        self.body.size = Vec2::ZERO;
        self.body.velocity = Vec2::ZERO;
        self.body.gravity = 0.0;
        // Each native 200x48 row points left. A quarter turn points it upwards.
        self.rotation = std::f32::consts::FRAC_PI_2;
        self.lifetime_ticks = 120;
    }

    pub(crate) fn step_deer_ice_spike(&mut self) {
        let ProjectileMotion::DeerIceSpike {
            age,
            delay,
            anchor,
            height,
        } = &mut self.motion
        else {
            return;
        };
        *age += 1;
        let elapsed = age.saturating_sub(*delay);
        let growth = if *age <= *delay {
            0.0
        } else if elapsed <= 12 {
            elapsed as f32 / 12.0
        } else if elapsed <= 36 {
            1.0
        } else {
            (48_u32.saturating_sub(elapsed)) as f32 / 12.0
        };
        if elapsed >= 48 {
            self.active = false;
        }
        let h = *height * growth;
        self.body.size = Vec2::new(h * 48.0 / 200.0, h);
        self.body.position = WorldPos(*anchor - Vec2::new(self.body.size.x * 0.5, h));
    }

    /// The zero-sized, delayed ice hazard must not hit players before emerging.
    pub fn damage_is_active(&self) -> bool {
        !matches!(self.motion, ProjectileMotion::DeerIceSpike { .. }) || self.body.size.y > 4.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{EntityId, ProjectileId};
    use terraria_world::tile::Tile;

    #[test]
    fn delayed_ice_grows_from_fixed_ground_then_retracts_and_expires() {
        let mut p = Projectile::new(
            EntityId(1),
            ProjectileId(961),
            WorldPos::ZERO,
            Vec2::ONE,
            26,
        );
        p.set_deer_ice_spike(Vec2::new(100.0, 160.0), 3);
        let mut peak = 0.0_f32;
        for tick in 1..=56 {
            p.step_deer_ice_spike();
            assert!((p.body.position.y() + p.body.size.y - 160.0).abs() < 0.001);
            assert_eq!(p.body.velocity, Vec2::ZERO);
            if tick <= 8 {
                assert!(!p.damage_is_active());
            }
            peak = peak.max(p.body.size.y);
        }
        assert_eq!(peak, 96.0);
        assert!(!p.active);
        assert!(!p.damage_is_active());
    }

    #[test]
    fn ice_ground_search_rejects_air_and_actuated_floor_and_chooses_nearest_surface() {
        let world = WorldMap::new(60, 60);
        assert_eq!(ice_ground(&world, 160.0, 160.0), None);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 1;
        world.set_tile(TilePos::new(10, 12), t);
        assert_eq!(
            ice_ground(&world, 160.0, 160.0),
            Some(Vec2::new(160.0, 192.0))
        );
        t.set_in_active(true);
        world.set_tile(TilePos::new(10, 12), t);
        assert_eq!(ice_ground(&world, 160.0, 160.0), None);
    }
}
