//! Active encounter effects and healing cooldowns use native buff icons.

use crate::{camera::Camera2D, world_renderer::WorldRenderer};
use glam::Vec2;
use terraria_player::{buffs::Debuff, prelude::PlayerState};

impl WorldRenderer {
    pub(crate) fn emit_debuffs(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        atlas_w: f32,
        atlas_h: f32,
        white: [f32; 4],
    ) {
        let effects = player
            .debuffs
            .iter()
            .filter(|b| b.ticks > 0)
            .map(|b| {
                (
                    b.kind.icon_id(),
                    b.kind.name(),
                    b.ticks,
                    !matches!(b.kind, Debuff::ShadowCandle),
                )
            })
            .chain(
                player
                    .food
                    .filter(|b| b.ticks > 0)
                    .map(|b| (b.icon_id(), b.name(), b.ticks, true)),
            );
        for (index, (icon, effect_name, ticks, show_duration)) in effects.enumerate() {
            let position = Vec2::new(22.0 + index as f32 * 40.0, 78.0);
            let name = format!("Buff_{icon}");
            if let Some(rect) = self.asset_manager.atlas.get(&name).copied() {
                self.emit_screen_quad(
                    camera,
                    position,
                    Vec2::splat(32.0),
                    rect.sub_uv(0, 0, 32, 32, atlas_w, atlas_h),
                    [1.0; 4],
                );
            }
            let seconds = ticks.div_ceil(60);
            if show_duration {
                self.emit_text(
                    camera,
                    position + Vec2::new(2.0, 34.0),
                    &format!("{seconds}s"),
                    0.9,
                    [1.0; 4],
                    white,
                );
            }
            let cursor = player.inventory_cursor - position;
            if cursor.cmpge(Vec2::ZERO).all() && cursor.cmplt(Vec2::splat(32.0)).all() {
                let label = if show_duration {
                    format!("{effect_name}: {seconds}s")
                } else {
                    effect_name.to_string()
                };
                self.emit_screen_quad(
                    camera,
                    position + Vec2::new(0.0, 48.0),
                    Vec2::new(label.len() as f32 * 6.0 + 12.0, 22.0),
                    white,
                    [0.04, 0.04, 0.10, 0.96],
                );
                self.emit_text(
                    camera,
                    position + Vec2::new(6.0, 54.0),
                    &label,
                    1.0,
                    [1.0; 4],
                    white,
                );
            }
        }
    }
}
