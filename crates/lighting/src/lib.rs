//! Terraria lighting engine: multi-mode lighting propagation, lightmaps, and shading.

pub mod light_map;
pub mod propagator;

pub mod prelude {
    pub use crate::light_map::{LightColor, LightMap};
    pub use crate::propagator::LightPropagator;
}
