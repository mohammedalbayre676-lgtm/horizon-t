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

        // Wood -> Wood Platform (1 Wood = 2 Platforms by hand)
        self.register(Recipe::new(
            Item::new(ItemId::new(94), 2),
            vec![Item::new(ItemId::WOOD, 1)],
            None,
        ));

        // 6 Wood -> Wooden Door (at Work Bench Tile 18)
        self.register(Recipe::new(
            Item::new(ItemId::new(25), 1),
            vec![Item::new(ItemId::WOOD, 6)],
            Some(TileId::new(18)),
        ));

        // 4 Wood -> Wooden Chair (at Work Bench Tile 18)
        self.register(Recipe::new(
            Item::new(ItemId::new(34), 1),
            vec![Item::new(ItemId::WOOD, 4)],
            Some(TileId::new(18)),
        ));

        // 8 Wood -> Wooden Table (at Work Bench Tile 18)
        self.register(Recipe::new(
            Item::new(ItemId::new(32), 1),
            vec![Item::new(ItemId::WOOD, 8)],
            Some(TileId::new(18)),
        ));

        // 7 Wood -> Wooden Sword (at Work Bench Tile 18)
        self.register(Recipe::new(
            Item::new(ItemId::new(24), 1),
            vec![Item::new(ItemId::WOOD, 7)],
            Some(TileId::new(18)),
        ));

        // 1 Wood -> 4 Wood Walls (at Work Bench Tile 18)
        self.register(Recipe::new(
            Item::new(ItemId::new(93), 4),
            vec![Item::new(ItemId::WOOD, 1)],
            Some(TileId::new(18)),
        ));

        // 1 Stone -> 4 Stone Walls (at Work Bench Tile 18)
        self.register(Recipe::new(
            Item::new(ItemId::new(26), 4),
            vec![Item::new(ItemId::STONE_BLOCK, 1)],
            Some(TileId::new(18)),
        ));
    }

    /// Crafts a recipe, deducting ingredients from the inventory and adding the result item.
    pub fn craft(
        &self,
        recipe: &Recipe,
        inventory: &mut Inventory,
        nearby_stations: &[TileId],
        max_stack: i32,
    ) -> bool {
        if let Some(req_tile) = recipe.required_tile {
            if !nearby_stations.contains(&req_tile) {
                return false;
            }
        }

        // Verify all ingredients exist
        for ing in &recipe.ingredients {
            if !inventory.has_item(ing.id, ing.stack) {
                return false;
            }
        }

        // Deduct ingredients
        for ing in &recipe.ingredients {
            inventory.consume_item(ing.id, ing.stack);
        }

        // Add result item
        let _ = inventory.add_item(recipe.result, max_stack);
        true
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_craft_torch_and_workbench() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();

        // Give player 20 Wood and 5 Gel
        inv.add_item(Item::new(ItemId::WOOD, 20), 9999);
        inv.add_item(Item::new(ItemId::new(23), 5), 9999);

        // Check available recipes by hand
        let available = registry.available_recipes(&inv, &[]);
        assert!(available.len() >= 3, "Expected at least Workbench, Torch, and Platforms");

        // Find and craft Work Bench
        let wb_recipe = available.iter().find(|r| r.result.id == ItemId::new(36)).unwrap();
        let success = registry.craft(wb_recipe, &mut inv, &[], 99);
        assert!(success);
        assert_eq!(inv.has_item(ItemId::new(36), 1), true);
        assert_eq!(inv.has_item(ItemId::WOOD, 10), true); // 10 wood remaining

        // Door requires Work Bench tile 18: should fail without station
        let door_recipe = registry.recipes.iter().find(|r| r.result.id == ItemId::new(25)).unwrap();
        let fail_without_station = registry.craft(door_recipe, &mut inv, &[], 99);
        assert!(!fail_without_station, "Door crafting must fail without Work Bench station");

        // Door crafting succeeds with Work Bench station (Tile 18)
        let success_with_station = registry.craft(door_recipe, &mut inv, &[TileId::new(18)], 99);
        assert!(success_with_station, "Door crafting must succeed with Work Bench station");
        assert_eq!(inv.has_item(ItemId::new(25), 1), true);
        assert_eq!(inv.has_item(ItemId::WOOD, 4), true); // 10 - 6 = 4 wood remaining
    }
}
