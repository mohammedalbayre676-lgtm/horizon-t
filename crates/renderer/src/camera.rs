//! 2D Orthographic camera with sub-pixel interpolation and viewport transforms.

use glam::{Mat4, Vec2, Vec3};
use terraria_core::prelude::WorldPos;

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
}
