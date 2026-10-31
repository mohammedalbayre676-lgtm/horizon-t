//! Recipe registry and crafting station queries.

use terraria_core::prelude::{ItemId, TileId};
use terraria_items::prelude::{Inventory, Item};
use crate::recipe::Recipe;

pub struct RecipeRegistry {
    pub recipes: Vec<Recipe>,
}

impl RecipeRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            recipes: Vec::new(),
        };
        reg.register_defaults();
        reg
    }

    pub fn register(&mut self, recipe: Recipe) {
        self.recipes.push(recipe);
    }

    fn register_defaults(&mut self) {
        // Wood -> Work Bench (10 Wood by hand)
        self.register(Recipe::new(
            Item::new(ItemId::new(36), 1), // Work Bench item
            vec![Item::new(ItemId::WOOD, 10)],
            None,
        ));

        // Wood + Gel -> Torches (1 Wood + 1 Gel = 3 Torches)
        self.register(Recipe::new(
            Item::new(ItemId::TORCH, 3),
            vec![Item::new(ItemId::WOOD, 1), Item::new(ItemId::new(23), 1)], // Gel (ItemID 23)
            None,
        ));
    }

    /// Finds all recipes that can currently be crafted given an inventory and active nearby stations.
    pub fn available_recipes(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
    ) -> Vec<&Recipe> {
        self.recipes
            .iter()
            .filter(|r| {
                if let Some(req_tile) = r.required_tile {
                    if !nearby_stations.contains(&req_tile) {
                        return false;
                    }
                }
                r.ingredients.iter().all(|req| {
                    let mut count = 0;
                    for slot in &inventory.slots {
                        if slot.id == req.id {
                            count += slot.stack;
                        }
                    }
                    count >= req.stack
                })
            })
            .collect()
    }
}
