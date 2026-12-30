use super::{EngineState, InputState, SoundId};
use terraria_core::crafting_ui::{self as layout, CraftingRow, CraftingView};
use terraria_core::prelude::{ItemId, WorldPos};
use terraria_crafting::prelude::RecipeRegistry;
use terraria_crafting::recipe::{CraftingEnvironment, Recipe};
use terraria_items::prelude::{Inventory, ItemRegistry};
use terraria_net::NetPacket;
use terraria_world::{prelude::WorldMap, scene_effects::scan_scene_effects};

fn ecto_mist_at(world: &WorldMap, position: WorldPos) -> bool {
    scan_scene_effects(world, position.to_tile_pos()).ecto_mist
}

pub(crate) fn craft(
    recipes: &RecipeRegistry,
    items: &ItemRegistry,
    world: &WorldMap,
    position: WorldPos,
    inventory: &mut Inventory,
    recipe_id: usize,
) -> bool {
    let Some(recipe) = recipes.recipes.get(recipe_id) else {
        return false;
    };
    let stations = RecipeRegistry::detect_nearby_stations(world, position);
    let environment = CraftingEnvironment {
        ecto_mist: recipe.require_ecto_mist && ecto_mist_at(world, position),
    };
    let limit = items
        .get(recipe.result.id)
        .map_or(9999, |item| item.max_stack);
    recipes.craft_in_environment(recipe, inventory, &stations, environment, limit)
}

impl EngineState {
    fn available_crafting_recipes(&self) -> Vec<(usize, &Recipe)> {
        let position = self.player.body.position;
        let stations = RecipeRegistry::detect_nearby_stations(&self.world, position);
        let mut ecto_mist = None;
        self.crafting_registry
            .recipes
            .iter()
            .enumerate()
            .filter(|(_, recipe)| {
                recipe.matches_requirements(&stations, CraftingEnvironment { ecto_mist: true })
                    && recipe.ingredient_plan(&self.player.inventory).is_some()
                    && (!recipe.require_ecto_mist
                        || *ecto_mist.get_or_insert_with(|| ecto_mist_at(&self.world, position)))
            })
            .collect()
    }

    pub(crate) fn session_crafting_view(&self, offset: usize) -> CraftingView {
        let recipes = self.available_crafting_recipes();
        let offset = layout::page_start(offset, recipes.len());
        let name = |id| {
            self.item_registry
                .get(id)
                .map_or_else(|| "Unknown item".to_owned(), |item| item.name.clone())
        };
        let rows = recipes
            .iter()
            .skip(offset)
            .take(layout::PAGE_SIZE)
            .map(|(_, recipe)| {
                let ingredients = recipe
                    .ingredients
                    .iter()
                    .map(|ingredient| {
                        let is_grouped = recipe
                            .ingredient_substitutes
                            .iter()
                            .any(|(id, _)| *id == ingredient.id);
                        let label = match (ingredient.id, is_grouped) {
                            (ItemId::WOOD, true) => "Any wood".to_owned(),
                            (ItemId::STONE_BLOCK, true) => "Any stone block".to_owned(),
                            (ItemId(22), true) => "Any iron bar".to_owned(),
                            (ItemId(21), true) => "Silver or tungsten bar".to_owned(),
                            (ItemId(19), true) => "Gold or platinum bar".to_owned(),
                            _ => name(ingredient.id),
                        };
                        format!("{} {label}", ingredient.stack)
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                CraftingRow {
                    item: recipe.result.id,
                    count: recipe.result.stack,
                    label: name(recipe.result.id),
                    ingredients,
                }
            })
            .collect();
        CraftingView {
            rows,
            page: offset / layout::PAGE_SIZE,
            pages: recipes.len().div_ceil(layout::PAGE_SIZE).max(1),
        }
    }

    pub(crate) fn handle_session_crafting(&mut self, input: &mut InputState) -> bool {
        input.craft_cooldown = input.craft_cooldown.saturating_sub(1);
        let left_pressed = input.mouse_left && !input.craft_left_down;
        input.craft_left_down = input.mouse_left;
        if !input.mouse_left && !input.mouse_right {
            input.craft_pointer_captured = false;
        }
        let quick_craft = std::mem::take(&mut input.craft_requested);
        if !input.show_crafting || self.player.hp <= 0 {
            return input.craft_pointer_captured;
        }

        let cursor = input.cursor_screen_pos;
        let inside = layout::contains(layout::PANEL, cursor);
        input.craft_pointer_captured |= inside && (input.mouse_left || input.mouse_right);
        if input.craft_cooldown == 0 && (quick_craft || (left_pressed && inside)) {
            let recipes = self.available_crafting_recipes();
            let offset = layout::page_start(input.crafting_offset, recipes.len());
            input.crafting_offset = offset;
            if !quick_craft && layout::contains(layout::PREVIOUS, cursor) {
                input.crafting_offset = offset.saturating_sub(layout::PAGE_SIZE);
            } else if !quick_craft && layout::contains(layout::NEXT, cursor) {
                input.crafting_offset =
                    layout::page_start(offset + layout::PAGE_SIZE, recipes.len());
            } else {
                let row = if quick_craft {
                    Some(0)
                } else {
                    (0..layout::PAGE_SIZE)
                        .find(|&row| layout::contains(layout::row_rect(row), cursor))
                };
                if let Some(&(id, _)) = row.and_then(|row| recipes.get(offset + row)) {
                    if let Some(client) = &mut self.net_client {
                        if let Ok(recipe_id) = u16::try_from(id) {
                            let _ = client.send(NetPacket::CraftRequest { recipe_id });
                        }
                    } else if craft(
                        &self.crafting_registry,
                        &self.item_registry,
                        &self.world,
                        self.player.body.position,
                        &mut self.player.inventory,
                        id,
                    ) {
                        if let Some(crafted_id) =
                            self.crafting_registry.recipes.get(id).map(|r| r.result.id)
                        {
                            match crafted_id.0 {
                                36 => {
                                    self.unlock_achievement("BENCHED");
                                }
                                757 => {
                                    self.unlock_achievement("SWORD_OF_THE_HERO");
                                }
                                4956 => {
                                    self.unlock_achievement("INFINITY_PLUS_ONE_SWORD");
                                }
                                5000 => {
                                    self.unlock_achievement("BOOTS_OF_THE_HERO");
                                }
                                _ => {}
                            }
                        }
                        self.audio.play(SoundId::Pickup);
                    }
                    input.craft_cooldown = 15;
                }
            }
        }
        inside || input.craft_pointer_captured
    }
}
