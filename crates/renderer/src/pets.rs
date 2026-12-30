use crate::world_renderer::WorldRenderer;
use glam::Vec2;
use terraria_entities::projectile::Projectile;

impl WorldRenderer {
    pub(crate) fn emit_vanity_pet(
        &mut self,
        pet: &Projectile,
        age: u32,
        airborne: bool,
        trail: &[Vec2; 12],
        light: [f32; 3],
    ) {
        let Some(rect) = self
            .asset_manager
            .get_projectile_atlas_rect(pet.proj_type.0 as u16)
            .copied()
        else {
            return;
        };
        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        let tint = [light[0], light[1], light[2], 1.0];
        if pet.proj_type.0 == 883 {
            for i in (0..trail.len()).rev() {
                let frame = if i == 0 {
                    0
                } else if i == trail.len() - 1 {
                    2
                } else {
                    1
                };
                let direction = if i == 0 {
                    pet.body.velocity
                } else {
                    trail[i - 1] - trail[i]
                };
                let angle = direction.y.atan2(direction.x) + std::f32::consts::FRAC_PI_2;
                self.pet_quad(
                    trail[i],
                    Vec2::splat(28.0),
                    rect.sub_uv(0, frame * 28, 28, 28, atlas_w, atlas_h),
                    tint,
                    angle,
                );
            }
            return;
        }
        let (height, frame) = match pet.proj_type.0 {
            959 => (
                64,
                if airborne {
                    11
                } else if pet.body.velocity.x.abs() < 0.1 {
                    0
                } else {
                    1 + (age / 6 % 10) as i32
                },
            ),
            175 => (56, (age / 8 % 2) as i32),
            499 => (
                50,
                if airborne {
                    8 + (age / 8 % 4) as i32
                } else if pet.body.velocity.x.abs() < 0.1 {
                    0
                } else {
                    (age / 6 % 8) as i32
                },
            ),
            _ => (
                40,
                if airborne {
                    8 + (age / 8 % 6) as i32
                } else {
                    (age / 6 % 8) as i32
                },
            ),
        };
        let mut uv = rect.sub_uv(
            0,
            frame * height,
            rect.width,
            height as u32,
            atlas_w,
            atlas_h,
        );
        if pet.proj_type.0 != 175 {
            if pet.body.velocity.x.abs() > 0.05 {
                self.pet_facing_left
                    .insert(pet.id.0, pet.body.velocity.x < 0.0);
            }
            if *self.pet_facing_left.get(&pet.id.0).unwrap_or(&false) {
                uv.swap(0, 2);
            }
        }
        let size = Vec2::new(rect.width as f32, height as f32);
        let center = if pet.proj_type.0 != 175 && !airborne {
            Vec2::new(
                pet.body.center().x,
                pet.body.position.y() + pet.body.size.y - size.y * 0.5 + 2.0,
            )
        } else {
            pet.body.center()
        };
        let rotation = if pet.proj_type.0 == 175 && pet.body.velocity.length_squared() > 0.01 {
            pet.body.velocity.y.atan2(pet.body.velocity.x) + std::f32::consts::FRAC_PI_2
        } else {
            0.0
        };
        self.pet_quad(center, size, uv, tint, rotation);
    }

    fn pet_quad(&mut self, center: Vec2, size: Vec2, uv: [f32; 4], tint: [f32; 4], rotation: f32) {
        let (sin, cos) = rotation.sin_cos();
        let corner = |x: f32, y: f32| center + Vec2::new(x * cos - y * sin, x * sin + y * cos);
        let half = size * 0.5;
        let a = corner(-half.x, -half.y);
        let b = corner(half.x, -half.y);
        let c = corner(half.x, half.y);
        let d = corner(-half.x, half.y);
        self.emit_triangle(
            a,
            b,
            c,
            [uv[0], uv[1]],
            [uv[2], uv[1]],
            [uv[2], uv[3]],
            tint,
        );
        self.emit_triangle(
            a,
            c,
            d,
            [uv[0], uv[1]],
            [uv[2], uv[3]],
            [uv[0], uv[3]],
            tint,
        );
    }
}
