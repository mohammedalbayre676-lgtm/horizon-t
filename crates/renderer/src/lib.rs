//! Terraria wgpu rendering engine: orthographic camera, sprite batching, light compositing, and interpolation.

pub mod camera;
pub mod interpolation;
pub mod pipeline;

pub mod prelude {
    pub use crate::camera::Camera2D;
    pub use crate::interpolation::RenderInterpolated;
    pub use crate::pipeline::{RenderContext, Vertex2D};
}
