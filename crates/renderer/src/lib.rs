//! Terraria wgpu rendering engine: orthographic camera, sprite batching, light compositing, and interpolation.

pub mod camera;
pub mod color_map;
pub mod interpolation;
pub mod pipeline;
pub mod world_renderer;

pub mod prelude {
    pub use crate::camera::Camera2D;
    pub use crate::color_map::{get_liquid_color, get_tile_color, get_wall_color, player_colors};
    pub use crate::interpolation::RenderInterpolated;
    pub use crate::pipeline::{CameraUniform, Vertex2D};
    pub use crate::world_renderer::{WorldRenderOptions, WorldRenderer};
}
