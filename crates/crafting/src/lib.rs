//! Terraria crafting system: recipes, ingredients, crafting station queries, crafting logic, and Shimmer transmutation.

pub mod full_recipe_catalog;
pub mod recipe;
pub mod registry;
pub mod shimmer;

pub mod prelude {
    pub use crate::full_recipe_catalog::{
        tile_counts_as, CatalogRecipeRow, RECIPE_CATALOG, TERRARIA_RECIPE_CATALOG_LEN,
        TILE_COUNTS_AS,
    };
    pub use crate::recipe::{CraftingEnvironment, Recipe, RecipeCategory};
    pub use crate::registry::RecipeRegistry;
    pub use crate::shimmer::{ShimmerProgress, ShimmerTransmuter};
}
