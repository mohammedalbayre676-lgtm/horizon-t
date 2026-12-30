//! Recipe structure and condition checks.

use serde::{Deserialize, Serialize};
use terraria_core::prelude::{ItemId, TileId};
use terraria_items::prelude::{Inventory, Item};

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
    #[serde(default)]
    pub ingredient_substitutes: Vec<(ItemId, Vec<ItemId>)>,
    pub required_tile: Option<TileId>,
    pub category: RecipeCategory,
    pub require_water: bool,
    pub require_honey: bool,
    pub require_lava: bool,
    #[serde(default)]
    pub require_ecto_mist: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CraftingEnvironment {
    pub ecto_mist: bool,
}

/// Synthetic station IDs emitted by `RecipeRegistry::detect_nearby_stations`
/// when water, honey, or lava is within crafting reach.
pub const WATER_STATION_TILE: TileId = TileId(u16::MAX - 2);
pub const HONEY_STATION_TILE: TileId = TileId(u16::MAX - 1);
pub const LAVA_STATION_TILE: TileId = TileId(u16::MAX);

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
            ingredient_substitutes: Vec::new(),
            required_tile,
            category,
            require_water: false,
            require_honey: false,
            require_lava: false,
            require_ecto_mist: false,
        }
    }

    pub fn with_substitutes(mut self, primary: ItemId, alternatives: Vec<ItemId>) -> Self {
        self.ingredient_substitutes.push((primary, alternatives));
        self
    }

    pub fn with_ecto_mist(mut self) -> Self {
        self.require_ecto_mist = true;
        self
    }

    pub fn with_water(mut self) -> Self {
        self.require_water = true;
        self
    }

    pub fn with_honey(mut self) -> Self {
        self.require_honey = true;
        self
    }

    pub fn with_lava(mut self) -> Self {
        self.require_lava = true;
        self
    }

    /// Only recipes explicitly requiring Any Wood may opt into this group.
    pub fn with_any_wood(self) -> Self {
        self.with_substitutes(
            ItemId::WOOD,
            [619, 620, 621, 911, 1729, 2503, 2504, 5215]
                .into_iter()
                .map(ItemId)
                .collect(),
        )
    }

    /// Accept Iron Bar (22) or Lead Bar (704).
    pub fn with_any_iron_bar(self) -> Self {
        self.with_substitutes(ItemId(22), vec![ItemId(704)])
    }

    /// Accept Stone (3), Ebonstone (61), Crimstone (836), or Pearlstone (409).
    pub fn with_any_stone(self) -> Self {
        self.with_substitutes(
            ItemId::STONE_BLOCK,
            vec![ItemId(61), ItemId(836), ItemId(409)],
        )
    }

    /// Checks whether all station, liquid, and Ecto Mist gates are satisfied.
    pub fn matches_requirements(
        &self,
        nearby_stations: &[TileId],
        environment: CraftingEnvironment,
    ) -> bool {
        if self.require_ecto_mist && !environment.ecto_mist {
            return false;
        }
        if self.require_water && !nearby_stations.contains(&WATER_STATION_TILE) {
            return false;
        }
        if self.require_honey && !nearby_stations.contains(&HONEY_STATION_TILE) {
            return false;
        }
        if self.require_lava && !nearby_stations.contains(&LAVA_STATION_TILE) {
            return false;
        }
        if let Some(req_tile) = self.required_tile {
            if !nearby_stations
                .iter()
                .any(|nearby| crate::full_recipe_catalog::tile_counts_as(nearby.0, req_tile.0))
            {
                return false;
            }
        }
        true
    }

    /// Returns `true` when both crafting station requirements and inventory ingredients are satisfied.
    #[inline]
    pub fn can_craft(&self, inventory: &Inventory, nearby_stations: &[TileId]) -> bool {
        self.can_craft_with_env(inventory, nearby_stations, CraftingEnvironment::default())
    }

    /// Returns `true` when station, liquid, environment (Ecto Mist), and ingredient checks all pass.
    #[inline]
    pub fn can_craft_with_env(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
        environment: CraftingEnvironment,
    ) -> bool {
        self.matches_requirements(nearby_stations, environment)
            && self.ingredient_plan(inventory).is_some()
    }

    /// Allocate each unit at most once, including overlapping ingredient groups.
    pub fn ingredient_plan(&self, inventory: &Inventory) -> Option<Vec<Item>> {
        let mut reserved = std::collections::HashMap::<ItemId, i32>::new();
        let mut plan = Vec::new();
        for ingredient in &self.ingredients {
            if ingredient.stack <= 0 {
                return None;
            }
            let alternatives = self
                .ingredient_substitutes
                .iter()
                .find(|(id, _)| *id == ingredient.id)
                .map(|(_, ids)| ids.as_slice())
                .unwrap_or(&[]);
            let mut needed = ingredient.stack;
            for id in std::iter::once(ingredient.id).chain(alternatives.iter().copied()) {
                let used = reserved.get(&id).copied().unwrap_or(0);
                let take = needed.min((inventory.count_item(id) - used).max(0));
                if take > 0 {
                    plan.push(Item::new(id, take));
                    reserved.insert(id, used + take);
                    needed -= take;
                }
                if needed == 0 {
                    break;
                }
            }
            if needed != 0 {
                return None;
            }
        }
        Some(plan)
    }
}
