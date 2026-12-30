//! Terraria physics engine: kinematic bodies, AABB/slopes/platforms collision, velocity integration.

pub mod body;
pub mod collision;

pub mod prelude {
    pub use crate::body::PhysicsBody;
    pub use crate::collision::{CollisionSolver, CollisionStepResult};
}
