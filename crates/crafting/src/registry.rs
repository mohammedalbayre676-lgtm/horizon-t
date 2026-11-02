//! Recipe registry and crafting station queries.

use crate::recipe::{Recipe, RecipeCategory};
use terraria_core::prelude::{ItemId, TileId, TilePos, WorldPos, TILE_SIZE};
use terraria_items::prelude::{Inventory, Item};
use terraria_world::prelude::WorldMap;

pub struct RecipeRegistry {
    pub recipes: Vec<Recipe>,
}

impl Default for RecipeRegistry {
    fn default() -> Self {
        Self::new()
    }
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
        // --- BY HAND ---
        // Wood -> Work Bench (10 Wood by hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(36), 1),
            vec![Item::new(ItemId::WOOD, 10)],
            None,
            RecipeCategory::Furniture,
        ));

        // Wood + Gel -> Torches (1 Wood + 1 Gel = 3 Torches)
        self.register(Recipe::with_category(
            Item::new(ItemId::TORCH, 3),
            vec![Item::new(ItemId::WOOD, 1), Item::new(ItemId::new(23), 1)],
            None,
            RecipeCategory::Misc,
        ));

        // Wood -> Wood Platform (1 Wood = 2 Platforms by hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(94), 2),
            vec![Item::new(ItemId::WOOD, 1)],
            None,
            RecipeCategory::Blocks,
        ));

        // 7 Wood -> Wooden Sword (by hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(24), 1),
            vec![Item::new(ItemId::WOOD, 7)],
            None,
            RecipeCategory::Weapons,
        ));

        // --- AT WORK BENCH (Tile ID 18) ---
        // 10 Wood -> Wooden Bow
        self.register(Recipe::with_category(
            Item::new(ItemId::new(39), 1),
            vec![Item::new(ItemId::WOOD, 10)],
            Some(TileId::new(18)),
            RecipeCategory::Weapons,
        ));

        // 1 Wood + 1 Stone -> 25 Wooden Arrows
        self.register(Recipe::with_category(
            Item::new(ItemId::new(40), 25),
            vec![Item::new(ItemId::WOOD, 1), Item::new(ItemId::STONE_BLOCK, 1)],
            Some(TileId::new(18)),
            RecipeCategory::Weapons,
        ));

        // 6 Wood -> Wooden Door
        self.register(Recipe::with_category(
            Item::new(ItemId::new(25), 1),
            vec![Item::new(ItemId::WOOD, 6)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 4 Wood -> Wooden Chair
        self.register(Recipe::with_category(
            Item::new(ItemId::new(34), 1),
            vec![Item::new(ItemId::WOOD, 4)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 8 Wood -> Wooden Table
        self.register(Recipe::with_category(
            Item::new(ItemId::new(32), 1),
            vec![Item::new(ItemId::WOOD, 8)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 1 Wood -> 4 Wood Walls
        self.register(Recipe::with_category(
            Item::new(ItemId::new(93), 4),
            vec![Item::new(ItemId::WOOD, 1)],
            Some(TileId::new(18)),
            RecipeCategory::Blocks,
        ));

        // 1 Stone -> 4 Stone Walls
        self.register(Recipe::with_category(
            Item::new(ItemId::new(26), 4),
            vec![Item::new(ItemId::STONE_BLOCK, 1)],
            Some(TileId::new(18)),
            RecipeCategory::Blocks,
        ));

        // 20 Stone + 4 Wood + 3 Torches -> Furnace (Item 33)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(33), 1),
            vec![
                Item::new(ItemId::STONE_BLOCK, 20),
                Item::new(ItemId::WOOD, 4),
                Item::new(ItemId::TORCH, 3),
            ],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 5 Iron Bars -> Iron Anvil (Item 35)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(35), 1),
            vec![Item::new(ItemId::new(22), 5)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // --- AT FURNACE (Tile ID 17) ---
        // 3 Copper Ore -> Copper Bar (Item 20)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(20), 1),
            vec![Item::new(ItemId::new(12), 3)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // 3 Iron Ore -> Iron Bar (Item 22)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(22), 1),
            vec![Item::new(ItemId::new(11), 3)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // 4 Silver Ore -> Silver Bar (Item 19)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(19), 1),
            vec![Item::new(ItemId::new(14), 4)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // 4 Gold Ore -> Gold Bar (Item 21)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(21), 1),
            vec![Item::new(ItemId::new(13), 4)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // --- AT IRON ANVIL (Tile ID 16) ---
        // 8 Copper Bars -> Copper Broadsword (Item 3507)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3507), 1),
            vec![Item::new(ItemId::new(20), 8)],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));

        // 12 Copper Bars + 3 Wood -> Copper Pickaxe (Item 3505)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3505), 1),
            vec![Item::new(ItemId::new(20), 12), Item::new(ItemId::WOOD, 3)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // 9 Copper Bars + 3 Wood -> Copper Axe (Item 3506)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3506), 1),
            vec![Item::new(ItemId::new(20), 9), Item::new(ItemId::WOOD, 3)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // --- MILESTONE 6 RECIPES: STORAGE & ARMOR ---
        // 8 Wood + 2 Iron Bars -> Chest (Item 48) at Work Bench
        self.register(Recipe::with_category(
            Item::new(ItemId::new(48), 1),
            vec![Item::new(ItemId::WOOD, 8), Item::new(ItemId::new(22), 2)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 6 Lenses -> Suspicious Looking Eye (Item 43) at Work Bench / Altar
        self.register(Recipe::with_category(
            Item::new(ItemId::new(43), 1),
            vec![Item::new(ItemId::new(68), 6)],
            Some(TileId::new(18)),
            RecipeCategory::Misc,
        ));

        // Copper Armor at Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(89), 1), // Copper Helmet
            vec![Item::new(ItemId::new(20), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(80), 1), // Copper Chainmail
            vec![Item::new(ItemId::new(20), 25)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(76), 1), // Copper Greaves
            vec![Item::new(ItemId::new(20), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // Iron Armor at Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(90), 1), // Iron Helmet
            vec![Item::new(ItemId::new(22), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(81), 1), // Iron Chainmail
            vec![Item::new(ItemId::new(22), 25)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(77), 1), // Iron Greaves
            vec![Item::new(ItemId::new(22), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // --- MILESTONE 7 RECIPES: GRAPPLING HOOKS & CHAINS ---
        // 1 Iron Bar -> 10 Chains (Item 85) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::CHAIN, 10),
            vec![Item::new(ItemId::new(22), 1)],
            Some(TileId::new(16)),
            RecipeCategory::Misc,
        ));

        // 3 Chains + 1 Hook -> 1 Grappling Hook (Item 84) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::GRAPPLING_HOOK, 1),
            vec![
                Item::new(ItemId::CHAIN, 3),
                Item::new(ItemId::HOOK, 1),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // 15 Amethysts -> Amethyst Hook (Item 1236) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::AMETHYST_HOOK, 1),
            vec![Item::new(ItemId::new(181), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // 15 Diamonds -> Diamond Hook (Item 1241) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::DIAMOND_HOOK, 1),
            vec![Item::new(ItemId::new(182), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // Milestone 9: Mana Crystal & Magic Weapons
        // 3 Fallen Stars -> 1 Mana Crystal (by hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::MANA_CRYSTAL, 1),
            vec![Item::new(ItemId::FALLEN_STAR, 3)],
            None,
            RecipeCategory::Magic,
        ));

        // 2 Lesser Mana Potions + 1 Glowing Mushroom -> 1 Mana Potion (Placed Bottle / Tile 13)
        self.register(Recipe::with_category(
            Item::new(ItemId::MANA_POTION, 1),
            vec![
                Item::new(ItemId::LESSER_MANA_POTION, 2),
                Item::new(ItemId::new(183), 1),
            ],
            Some(TileId::new(13)),
            RecipeCategory::Potions,
        ));

        // 20 Meteorite Bars (Item 117) + 10 Fallen Stars -> Space Gun (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::SPACE_GUN, 1),
            vec![
                Item::new(ItemId::new(117), 20),
                Item::new(ItemId::FALLEN_STAR, 10),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));

        // Meteor Armor (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::METEOR_HELMET, 1),
            vec![Item::new(ItemId::new(117), 10)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::METEOR_SUIT, 1),
            vec![Item::new(ItemId::new(117), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::METEOR_LEGGINGS, 1),
            vec![Item::new(ItemId::new(117), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // Gem Staffs (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::EMERALD_STAFF, 1),
            vec![
                Item::new(ItemId::new(19), 10), // Gold Bar
                Item::new(ItemId::new(180), 8), // Emerald
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::RUBY_STAFF, 1),
            vec![
                Item::new(ItemId::new(19), 10), // Gold Bar
                Item::new(ItemId::new(179), 8), // Ruby
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::DIAMOND_STAFF, 1),
            vec![
                Item::new(ItemId::new(706), 10), // Platinum Bar
                Item::new(ItemId::new(182), 8),  // Diamond
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
    }

    /// Scans the tile grid within reaching distance (5.5 tiles) around player for crafting stations.
    pub fn detect_nearby_stations(world: &WorldMap, player_pos: WorldPos) -> Vec<TileId> {
        let mut stations = Vec::new();
        let center_tx = (player_pos.x() / TILE_SIZE).floor() as i32;
        let center_ty = (player_pos.y() / TILE_SIZE).floor() as i32;

        for dy in -5..=5 {
            for dx in -5..=5 {
                let pos = TilePos::new(center_tx + dx, center_ty + dy);
                if let Some(tile) = world.get_tile(pos) {
                    if tile.is_active() {
                        let id = TileId::new(tile.tile_id);
                        if !stations.contains(&id) {
                            stations.push(id);
                        }
                    }
                }
            }
        }
        stations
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

    /// Finds all recipes that can currently be crafted given an inventory and active nearby stations,
    /// optionally filtered by category.
    pub fn available_recipes_filtered(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
        category: Option<RecipeCategory>,
    ) -> Vec<&Recipe> {
        self.recipes
            .iter()
            .filter(|r| {
                if let Some(cat) = category {
                    if r.category != cat {
                        return false;
                    }
                }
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

    /// Finds all recipes that can currently be crafted given an inventory and active nearby stations.
    pub fn available_recipes(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
    ) -> Vec<&Recipe> {
        self.available_recipes_filtered(inventory, nearby_stations, None)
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
        assert!(
            available.len() >= 3,
            "Expected at least Workbench, Torch, and Platforms"
        );

        // Find and craft Work Bench
        let wb_recipe = available
            .iter()
            .find(|r| r.result.id == ItemId::new(36))
            .unwrap();
        let success = registry.craft(wb_recipe, &mut inv, &[], 99);
        assert!(success);
        assert!(inv.has_item(ItemId::new(36), 1));
        assert!(inv.has_item(ItemId::WOOD, 10)); // 10 wood remaining

        // Door requires Work Bench tile 18: should fail without station
        let door_recipe = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::new(25))
            .unwrap();
        let fail_without_station = registry.craft(door_recipe, &mut inv, &[], 99);
        assert!(
            !fail_without_station,
            "Door crafting must fail without Work Bench station"
        );

        // Door crafting succeeds with Work Bench station (Tile 18)
        let success_with_station = registry.craft(door_recipe, &mut inv, &[TileId::new(18)], 99);
        assert!(
            success_with_station,
            "Door crafting must succeed with Work Bench station"
        );
        assert!(inv.has_item(ItemId::new(25), 1));
        assert!(inv.has_item(ItemId::WOOD, 4)); // 10 - 6 = 4 wood remaining
    }

    #[test]
    fn test_craft_bow_arrows_and_station_detection() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();
        let world = WorldMap::new(20, 20);

        // Place a Work Bench (Tile ID 18) at (10, 10)
        let mut wb_tile = terraria_world::tile::Tile::EMPTY;
        wb_tile.set_active(true);
        wb_tile.set_type(TileId(18));
        world.set_tile(TilePos::new(10, 10), wb_tile);

        // Player is nearby at (10 * 16, 10 * 16)
        let player_p = WorldPos::new(10.0 * TILE_SIZE, 10.0 * TILE_SIZE);
        let stations = RecipeRegistry::detect_nearby_stations(&world, player_p);
        assert!(
            stations.contains(&TileId::new(18)),
            "Must detect Work Bench station"
        );

        // Give player 20 Wood and 5 Stone
        inv.add_item(Item::new(ItemId::WOOD, 20), 9999);
        inv.add_item(Item::new(ItemId::STONE_BLOCK, 5), 9999);

        // Filter by Weapons category
        let weapon_recipes = registry.available_recipes_filtered(
            &inv,
            &stations,
            Some(RecipeCategory::Weapons),
        );
        assert!(
            weapon_recipes.iter().any(|r| r.result.id.0 == 39),
            "Wooden Bow recipe must be available"
        );
        assert!(
            weapon_recipes.iter().any(|r| r.result.id.0 == 40),
            "Wooden Arrows recipe must be available"
        );

        // Craft Wooden Bow
        let bow_recipe = weapon_recipes
            .iter()
            .find(|r| r.result.id.0 == 39)
            .unwrap();
        let success = registry.craft(bow_recipe, &mut inv, &stations, 99);
        assert!(success);
        assert!(inv.has_item(ItemId::new(39), 1));
        assert_eq!(inv.count_item(ItemId::WOOD), 10);

        // Craft Wooden Arrows (1 Wood + 1 Stone -> 25 Arrows)
        let arrow_recipe = weapon_recipes
            .iter()
            .find(|r| r.result.id.0 == 40)
            .unwrap();
        let success_arrows = registry.craft(arrow_recipe, &mut inv, &stations, 999);
        assert!(success_arrows);
        assert!(inv.has_item(ItemId::new(40), 25));
        assert_eq!(inv.count_item(ItemId::WOOD), 9);
        assert_eq!(inv.count_item(ItemId::STONE_BLOCK), 4);
    }

    #[test]
    fn test_craft_chain_and_grappling_hook() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();
        let stations = vec![TileId::new(16)]; // Iron Anvil

        // Give player 1 Iron Bar (Item 22)
        inv.add_item(Item::new(ItemId::new(22), 1), 9999);

        // Craft 10 Chains
        let chain_recipe = registry
            .available_recipes(&inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::CHAIN)
            .expect("Chain recipe must be available at Anvil");
        let ok = registry.craft(chain_recipe, &mut inv, &stations, 9999);
        assert!(ok);
        assert_eq!(inv.count_item(ItemId::CHAIN), 10);
        assert_eq!(inv.count_item(ItemId::new(22)), 0);

        // Add 1 Hook (Item 118)
        inv.add_item(Item::new(ItemId::HOOK, 1), 99);

        // Craft Grappling Hook
        let hook_recipe = registry
            .available_recipes(&inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::GRAPPLING_HOOK)
            .expect("Grappling Hook recipe must be available at Anvil");
        let ok_hook = registry.craft(hook_recipe, &mut inv, &stations, 1);
        assert!(ok_hook);
        assert_eq!(inv.count_item(ItemId::GRAPPLING_HOOK), 1);
        assert_eq!(inv.count_item(ItemId::CHAIN), 7); // 10 - 3 = 7
        assert_eq!(inv.count_item(ItemId::HOOK), 0);
    }

    #[test]
    fn test_craft_mana_crystal_and_magic_gear() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();

        // 1. Craft Mana Crystal (3 Fallen Stars by hand)
        inv.add_item(Item::new(ItemId::FALLEN_STAR, 5), 999);
        let crystal_recipe = registry
            .available_recipes(&inv, &[])
            .into_iter()
            .find(|r| r.result.id == ItemId::MANA_CRYSTAL)
            .expect("Mana Crystal recipe must be available by hand");
        let ok = registry.craft(crystal_recipe, &mut inv, &[], 99);
        assert!(ok);
        assert_eq!(inv.count_item(ItemId::MANA_CRYSTAL), 1);
        assert_eq!(inv.count_item(ItemId::FALLEN_STAR), 2); // 5 - 3 = 2

        // 2. Craft Space Gun (20 Meteorite Bars + 10 Fallen Stars at Anvil)
        let stations = vec![TileId::new(16)];
        inv.add_item(Item::new(ItemId::new(117), 20), 999);
        inv.add_item(Item::new(ItemId::FALLEN_STAR, 8), 999); // Total 10 stars now
        let space_gun_recipe = registry
            .available_recipes(&inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::SPACE_GUN)
            .expect("Space Gun recipe must be available at Anvil");
        let ok_sg = registry.craft(space_gun_recipe, &mut inv, &stations, 1);
        assert!(ok_sg);
        assert_eq!(inv.count_item(ItemId::SPACE_GUN), 1);
        assert_eq!(inv.count_item(ItemId::new(117)), 0);
        assert_eq!(inv.count_item(ItemId::FALLEN_STAR), 0);
    }
}
