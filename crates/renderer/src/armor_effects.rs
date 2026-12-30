use crate::world_renderer::WorldRenderer;
use glam::Vec2;
use terraria_core::coords::WorldPos;
use terraria_lighting::prelude::LightMap;
use terraria_player::prelude::PlayerState;

impl WorldRenderer {
    pub(crate) fn emit_fire_trail(&mut self, center: Vec2, velocity: Vec2, seed: u32) {
        self.emit_arrow_trail(center, velocity, seed, 6);
    }

    pub(crate) fn emit_enchanted_trail(&mut self, center: Vec2, velocity: Vec2, seed: u32) {
        self.emit_arrow_trail(center, velocity, seed, 57 + (seed % 2) as u16);
    }

    fn emit_arrow_trail(&mut self, center: Vec2, velocity: Vec2, seed: u32, dust: u16) {
        let Some(rect) = self.asset_manager.atlas.get("Dust").copied() else {
            return;
        };
        let aw = self.asset_manager.atlas.width as f32;
        let ah = self.asset_manager.atlas.height as f32;
        let direction = velocity.normalize_or_zero();
        for i in 0..4 {
            let size = 8.0 - i as f32;
            let position = center - direction * (6.0 + i as f32 * 5.0);
            let frame = seed.wrapping_add(i) % 3;
            self.emit_quad(
                position - Vec2::splat(size * 0.5),
                Vec2::splat(size),
                rect.sub_uv(
                    i32::from(dust % 100) * 10,
                    i32::from(dust / 100) * 30 + (frame * 10) as i32,
                    8,
                    8,
                    aw,
                    ah,
                ),
                [1.0, 1.0, 1.0, 1.0 - i as f32 * 0.18],
            );
        }
    }

    pub(crate) fn emit_armor_particles(
        &mut self,
        player: &PlayerState,
        light_map: Option<&LightMap>,
    ) {
        let Some(rect) = self.asset_manager.atlas.get("Dust").copied() else {
            return;
        };
        let aw = self.asset_manager.atlas.width as f32;
        let ah = self.asset_manager.atlas.height as f32;
        let center_y = player.body.center().y;
        for p in &player.armor_particles {
            let x = i32::from(p.dust % 100) * 10;
            let y = i32::from(p.dust / 100) * 30 + i32::from(p.age / 11 % 3) * 10;
            let scale = (1.0 - p.age as f32 / 32.0) * 0.8;
            let size = Vec2::splat(8.0 * scale);
            let draw_center = if player.inverted_gravity {
                Vec2::new(p.position.x, 2.0 * center_y - p.position.y)
            } else {
                p.position
            };
            let [r, g, b] = light_map.map_or([1.0, 1.0, 1.0], |lm| {
                let l = lm.get(WorldPos(draw_center).to_tile_pos());
                [
                    l.r.clamp(0.08, 1.0),
                    l.g.clamp(0.08, 1.0),
                    l.b.clamp(0.08, 1.0),
                ]
            });
            self.emit_quad(
                draw_center - size * 0.5,
                size,
                rect.sub_uv(x, y, 8, 8, aw, ah),
                [r, g, b, 1.0 - p.age as f32 / 32.0],
            );
        }
    }
}
