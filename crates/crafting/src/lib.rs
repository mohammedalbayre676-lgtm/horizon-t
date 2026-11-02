//! Terraria crafting system: recipes, ingredients, crafting station queries, and crafting logic.

pub mod recipe;
pub mod registry;

pub mod prelude {
    pub use crate::recipe::{Recipe, RecipeCategory};
    pub use crate::registry::RecipeRegistry;
}
