use crate::world_renderer::WorldRenderer;
use glam::Vec2;
use terraria_entities::prelude::EntityManager;
use terraria_lighting::prelude::{LightColor, LightMap};

impl WorldRenderer {
    pub(crate) fn emit_tentacle_spikes(
        &mut self,
        entities: &EntityManager,
        light_map: Option<&LightMap>,
    ) {
        let Some(rect) = self.asset_manager.get_projectile_atlas_rect(971).copied() else {
            return;
        };
        let aw = self.asset_manager.atlas.width as f32;
        let ah = self.asset_manager.atlas.height as f32;
        for npc in entities.npcs.iter().filter(|n| n.active && n.hp > 0) {
            let light = light_map.map_or(LightColor::WHITE, |lm| {
                lm.get(npc.body.position.to_tile_pos())
            });
            let color = [light.r.max(0.2), light.g.max(0.2), light.b.max(0.2), 1.0];
            for (index, ticks) in npc
                .tentacle_spikes
                .iter()
                .enumerate()
                .filter(|(_, t)| **t > 0)
            {
                let angle = index as f32 * 1.256637 + npc.rotation;
                let direction = Vec2::new(angle.cos(), angle.sin());
                let center =
                    npc.body.center() + direction * (npc.body.size.min_element() * 0.3 + 5.0);
                let across = Vec2::new(-direction.y, direction.x) * 5.0;
                let along = direction * 11.0;
                let a = center - across - along;
                let b = center + across - along;
                let c = center + across + along;
                let d = center - across + along;
                let uv = rect.sub_uv(0, 0, 10, 22, aw, ah);
                let mut tint = color;
                tint[3] = (*ticks as f32 / 20.0).min(1.0);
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
    }
}
