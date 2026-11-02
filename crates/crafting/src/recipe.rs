//! Recipe structure and condition checks.

use serde::{Deserialize, Serialize};
use terraria_core::prelude::TileId;
use terraria_items::prelude::Item;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecipeCategory {
    Weapons,
    Tools,
    Armor,
    Blocks,
    Furniture,
    Magic,
    Potions,
    Misc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub result: Item,
    pub ingredients: Vec<Item>,
    pub required_tile: Option<TileId>,
    pub category: RecipeCategory,
    pub require_water: bool,
    pub require_honey: bool,
    pub require_lava: bool,
}

impl Recipe {
    pub fn new(result: Item, ingredients: Vec<Item>, required_tile: Option<TileId>) -> Self {
        Self::with_category(result, ingredients, required_tile, RecipeCategory::Misc)
    }

    pub fn with_category(
        result: Item,
        ingredients: Vec<Item>,
        required_tile: Option<TileId>,
        category: RecipeCategory,
    ) -> Self {
        Self {
            result,
            ingredients,
            required_tile,
            category,
            require_water: false,
            require_honey: false,
            require_lava: false,
        }
    }
}
