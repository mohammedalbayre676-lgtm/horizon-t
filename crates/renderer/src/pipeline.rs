//! wgpu render pipeline abstractions and state management.

use bytemuck::{Pod, Zeroable};
use glam::Vec2;

#[derive(Debug, Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex2D {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

pub struct RenderContext {
    pub surface_configured: bool,
    pub viewport_size: Vec2,
}

impl RenderContext {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            surface_configured: false,
            viewport_size: Vec2::new(width as f32, height as f32),
        }
    }
}
