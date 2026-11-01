//! 2D Orthographic camera with sub-pixel interpolation and viewport transforms.

use glam::{Mat4, Vec2};
use terraria_core::constants::TILE_SIZE;
use terraria_core::prelude::WorldPos;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2D {
    pub position: WorldPos,
    pub zoom: f32,
    pub viewport_size: Vec2,
}

impl Camera2D {
    pub fn new(viewport_size: Vec2) -> Self {
        Self {
            position: WorldPos::ZERO,
            zoom: 1.0,
            viewport_size,
        }
    }

    #[inline]
    pub fn set_viewport(&mut self, width: f32, height: f32) {
        self.viewport_size = Vec2::new(width.max(1.0), height.max(1.0));
    }

    #[inline]
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.2, 8.0);
    }

    #[inline]
    pub fn translate(&mut self, delta: Vec2) {
        self.position = WorldPos::new(self.position.x() + delta.x, self.position.y() + delta.y);
    }

    pub fn projection_matrix(&self) -> Mat4 {
        let half_w = (self.viewport_size.x * 0.5) / self.zoom;
        let half_h = (self.viewport_size.y * 0.5) / self.zoom;

        let left = self.position.x() - half_w;
        let right = self.position.x() + half_w;
        let bottom = self.position.y() + half_h;
        let top = self.position.y() - half_h;

        Mat4::orthographic_lh(left, right, bottom, top, -100.0, 100.0)
    }

    pub fn view_bounds(&self) -> (WorldPos, WorldPos) {
        let half_w = (self.viewport_size.x * 0.5) / self.zoom;
        let half_h = (self.viewport_size.y * 0.5) / self.zoom;
        (
            WorldPos::new(self.position.x() - half_w, self.position.y() - half_h),
            WorldPos::new(self.position.x() + half_w, self.position.y() + half_h),
        )
    }

    /// Computes the integer tile index bounds visible inside the current camera frustum.
    /// Clamps to `[0..world_w - 1, 0..world_h - 1]`.
    pub fn visible_tile_bounds(
        &self,
        world_w: i32,
        world_h: i32,
        margin: i32,
    ) -> (i32, i32, i32, i32) {
        let (min_pos, max_pos) = self.view_bounds();
        let min_tx = ((min_pos.x() / TILE_SIZE).floor() as i32 - margin).clamp(0, world_w - 1);
        let max_tx = ((max_pos.x() / TILE_SIZE).ceil() as i32 + margin).clamp(0, world_w - 1);
        let min_ty = ((min_pos.y() / TILE_SIZE).floor() as i32 - margin).clamp(0, world_h - 1);
        let max_ty = ((max_pos.y() / TILE_SIZE).ceil() as i32 + margin).clamp(0, world_h - 1);

        (min_tx, min_ty, max_tx, max_ty)
    }

    /// Transforms screen position to world coordinates.
    pub fn screen_to_world(&self, screen_pos: Vec2) -> WorldPos {
        let screen_center = self.viewport_size * 0.5;
        let offset = (screen_pos - screen_center) / self.zoom;
        WorldPos::new(self.position.x() + offset.x, self.position.y() + offset.y)
    }

    /// Transforms world coordinates to screen position.
    pub fn world_to_screen(&self, world_pos: WorldPos) -> Vec2 {
        let screen_center = self.viewport_size * 0.5;
        let offset = Vec2::new(
            world_pos.x() - self.position.x(),
            world_pos.y() - self.position.y(),
        ) * self.zoom;
        screen_center + offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_projection_and_bounds() {
        let mut camera = Camera2D::new(Vec2::new(1920.0, 1080.0));
        camera.position = WorldPos::new(2000.0, 1000.0);
        camera.set_zoom(2.0);

        let (min_pos, max_pos) = camera.view_bounds();
        assert!((min_pos.x() - (2000.0 - 480.0)).abs() < 1e-3);
        assert!((max_pos.x() - (2000.0 + 480.0)).abs() < 1e-3);
        assert!((min_pos.y() - (1000.0 - 270.0)).abs() < 1e-3);
        assert!((max_pos.y() - (1000.0 + 270.0)).abs() < 1e-3);

        let (min_tx, min_ty, max_tx, max_ty) = camera.visible_tile_bounds(4200, 1200, 2);
        assert!(min_tx >= 0 && max_tx < 4200);
        assert!(min_ty >= 0 && max_ty < 1200);
        assert!(min_tx < max_tx);
        assert!(min_ty < max_ty);
    }

    #[test]
    fn test_camera_screen_world_roundtrip() {
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = WorldPos::new(1500.0, 800.0);
        camera.set_zoom(1.5);

        let screen_p = Vec2::new(640.0, 360.0);
        let world_p = camera.screen_to_world(screen_p);
        assert!((world_p.x() - 1500.0).abs() < 1e-3);
        assert!((world_p.y() - 800.0).abs() < 1e-3);

        let back_screen = camera.world_to_screen(world_p);
        assert!((back_screen.x - screen_p.x).abs() < 1e-3);
        assert!((back_screen.y - screen_p.y).abs() < 1e-3);
    }
}

