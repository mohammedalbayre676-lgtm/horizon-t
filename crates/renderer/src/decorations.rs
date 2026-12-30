use crate::world_renderer::WorldRenderer;
use glam::Vec2;
use terraria_core::prelude::TilePos;
use terraria_world::tile::Tile;

impl WorldRenderer {
    pub(crate) fn emit_relic(&mut self, pos: TilePos, tile: &Tile, tint: [f32; 4]) {
        let aw = self.asset_manager.atlas.width as f32;
        let ah = self.asset_manager.atlas.height as f32;
        if let Some(rect) = self.asset_manager.get_tile_atlas_rect(617).copied() {
            // The save stores the statue style in X; all styles share this pedestal texture.
            let uv = rect.sub_uv(
                i32::from(tile.frame_x.rem_euclid(54)),
                i32::from(tile.frame_y.rem_euclid(144)),
                16,
                16,
                aw,
                ah,
            );
            self.emit_quad(
                Vec2::new(pos.x as f32 * 16.0, pos.y as f32 * 16.0),
                Vec2::splat(16.0),
                uv,
                tint,
            );
        }
        if tile.frame_x.rem_euclid(54) != 0 || tile.frame_y.rem_euclid(72) != 0 {
            return;
        }
        if let Some(rect) = self.asset_manager.atlas.get("Extra_198").copied() {
            let style = i32::from(tile.frame_x / 54);
            if !(0..rect.height as i32 / 50).contains(&style) {
                return;
            }
            let bob = (self.animation_time * 2.0 + pos.x as f32).sin() * 2.0;
            let mut uv = rect.sub_uv(0, style * 50, 50, 50, aw, ah);
            if tile.frame_y >= 72 {
                uv.swap(0, 2);
            }
            self.emit_quad(
                Vec2::new(pos.x as f32 * 16.0 - 1.0, pos.y as f32 * 16.0 - 4.0 + bob),
                Vec2::splat(50.0),
                uv,
                [1.0, 1.0, 1.0, 1.0],
            );
        }
    }
}
