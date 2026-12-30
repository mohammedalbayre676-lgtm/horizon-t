use super::*;
use terraria_core::crafting_ui::{self as layout, CraftingRow, CraftingView};
use terraria_crafting::recipe::CraftingEnvironment;

#[derive(Default)]
pub struct CraftingUiState {
    pub offset: usize,
    left_was_down: bool,
    captured_left: bool,
    captured_right: bool,
    pub craft_cooldown: u32,
}

impl EngineState {
    pub fn crafting_view(&self) -> CraftingView {
        let stations =
            RecipeRegistry::detect_nearby_stations(&self.world, self.player.body.position);
        let recipes = self.crafting_registry.available_recipes_in_environment(
            &self.player.inventory,
            &stations,
            CraftingEnvironment {
                ecto_mist: self.current_ecto_mist,
            },
        );
        let offset = layout::page_start(self.crafting_ui.offset, recipes.len());
        let name = |id| {
            self.item_registry
                .get(id)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "Unknown item".into())
        };
        let rows = recipes
            .iter()
            .skip(offset)
            .take(layout::PAGE_SIZE)
            .map(|recipe| {
                let ingredients = recipe
                    .ingredients
                    .iter()
                    .map(|i| {
                        let grouped = recipe
                            .ingredient_substitutes
                            .iter()
                            .any(|(id, _)| *id == i.id);
                        let label = if i.id == ItemId::STONE_BLOCK && grouped {
                            "Any Stone Block".into()
                        } else if i.id == ItemId::WOOD && grouped {
                            "Any Wood".into()
                        } else if i.id == ItemId::new(22) && grouped {
                            "Any Iron Bar".into()
                        } else {
                            name(i.id)
                        };
                        format!("{} {}", i.stack, label)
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

    pub fn craft_menu_row(&mut self, row: usize) -> bool {
        if row >= layout::PAGE_SIZE {
            return false;
        }
        let stations =
            RecipeRegistry::detect_nearby_stations(&self.world, self.player.body.position);
        let recipes = self.crafting_registry.available_recipes_in_environment(
            &self.player.inventory,
            &stations,
            CraftingEnvironment {
                ecto_mist: self.current_ecto_mist,
            },
        );
        let offset = layout::page_start(self.crafting_ui.offset, recipes.len());
        self.crafting_ui.offset = offset;
        let Some(recipe) = recipes
            .get(offset + row)
            .filter(|_| row < layout::PAGE_SIZE)
        else {
            return false;
        };
        let stack_limit = self
            .item_registry
            .get(recipe.result.id)
            .map_or(9999, |d| d.max_stack);
        let crafted = self.crafting_registry.craft_in_environment(
            recipe,
            &mut self.player.inventory,
            &stations,
            CraftingEnvironment {
                ecto_mist: self.current_ecto_mist,
            },
            stack_limit,
        );
        if crafted {
            self.audio.play(SoundId::Pickup);
        }
        crafted
    }

    pub fn scroll_crafting_menu(&mut self, amount: f32, shown: bool, cursor: Vec2) -> bool {
        if !shown || !layout::contains(layout::PANEL, cursor) {
            return false;
        }
        let view = self.crafting_view();
        let page = if amount > 0.0 {
            view.page.saturating_sub(1)
        } else if amount < 0.0 {
            (view.page + 1).min(view.pages - 1)
        } else {
            view.page
        };
        self.crafting_ui.offset = page * layout::PAGE_SIZE;
        true
    }

    pub fn handle_crafting_input(&mut self, input: &mut InputState) -> bool {
        self.crafting_ui.craft_cooldown = self.crafting_ui.craft_cooldown.saturating_sub(1);
        let left_pressed = input.mouse_left && !self.crafting_ui.left_was_down;
        self.crafting_ui.left_was_down = input.mouse_left;
        if !input.mouse_left {
            self.crafting_ui.captured_left = false;
        }
        if !input.mouse_right {
            self.crafting_ui.captured_right = false;
        }
        let inside =
            input.show_crafting && layout::contains(layout::PANEL, input.cursor_screen_pos);
        if inside {
            self.crafting_ui.captured_left |= input.mouse_left;
            self.crafting_ui.captured_right |= input.mouse_right;
            if left_pressed && self.crafting_ui.craft_cooldown == 0 {
                let point = input.cursor_screen_pos;
                if layout::contains(layout::PREVIOUS, point) {
                    self.scroll_crafting_menu(1.0, true, point);
                } else if layout::contains(layout::NEXT, point) {
                    self.scroll_crafting_menu(-1.0, true, point);
                } else {
                    for row in 0..layout::PAGE_SIZE {
                        if layout::contains(layout::row_rect(row), point) {
                            self.craft_menu_row(row);
                            break;
                        }
                    }
                }
                self.crafting_ui.craft_cooldown = 15;
            }
        }
        inside || self.crafting_ui.captured_left || self.crafting_ui.captured_right
    }

    pub fn prepare_crafting_menu_capture(
        &mut self,
        furnace_page: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_evil_crafting_capture(false, camera)?;
        self.tick(2, &PlayerInput::idle(), &mut InputState::default(), camera);
        self.entities.status_messages.clear();
        self.player.inventory.slots.fill(Item::EMPTY);
        for (slot, id, count) in [
            (0, 39, 1),
            (1, 9, 40),
            (2, 3, 5),
            (3, 8, 3),
            (4, 69, 1),
            (5, 40, 20),
            (6, 61, 7),
            (7, 836, 8),
        ] {
            self.player.inventory.slots[slot] = Item::new(ItemId(id), count);
        }
        for dx in 0..2 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 16;
            tile.frame_x = dx * 18;
            tile.frame_y = 0;
            self.world
                .set_tile(TilePos::new(77 + i32::from(dx), 54), tile);
        }
        self.crafting_ui.offset = 0;
        if furnace_page {
            let mut tick = 3;
            for _ in 0..32 {
                if self.crafting_view().rows.iter().any(|r| r.item.0 == 33) {
                    break;
                }
                let mut input = InputState {
                    show_crafting: true,
                    mouse_left: true,
                    cursor_screen_pos: Vec2::new(300.0, 244.0),
                    ..Default::default()
                };
                self.tick(tick, &PlayerInput::idle(), &mut input, camera);
                input.mouse_left = false;
                for t in tick + 1..=tick + 15 {
                    self.tick(t, &PlayerInput::idle(), &mut input, camera);
                }
                tick += 16;
            }
            if !self.crafting_view().rows.iter().any(|r| r.item.0 == 33) {
                return Err("Crafting menu cannot reach the Furnace recipe".into());
            }
        } else if self.crafting_view().rows.first().map(|r| r.item) != Some(ItemId::UNHOLY_ARROW) {
            return Err("Crafting view does not match the first available recipe".into());
        }
        self.entities.status("Crafting: real recipe names, native icons, ingredient groups and page controls (unsaved fixture)");
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_a_click_never_crafts_a_different_recipe_after_the_list_changes() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_crafting_menu_capture(false, &mut camera)
            .unwrap();
        let mut input = InputState {
            show_crafting: true,
            mouse_left: true,
            cursor_screen_pos: Vec2::new(50.0, 105.0),
            ..Default::default()
        };
        for tick in 2..=40 {
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        }
        assert_eq!(state.player.inventory.count_item(ItemId::UNHOLY_ARROW), 5);
        assert_eq!(state.player.inventory.count_item(ItemId::WOOD), 40);
        assert_eq!(state.player.inventory.count_item(ItemId::WOODEN_HAMMER), 0);
        assert!(state.entities.projectiles.is_empty());
    }

    #[test]
    fn displayed_recipe_and_page_selection_craft_the_same_item_with_real_ingredients() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_crafting_menu_capture(false, &mut camera)
            .unwrap();
        let view = state.crafting_view();
        assert_eq!(view.rows[0].label, "Unholy Arrow");
        assert_eq!(view.rows[0].count, 5);
        let mut input = InputState {
            show_crafting: true,
            mouse_left: true,
            cursor_screen_pos: Vec2::new(50.0, 105.0),
            ..Default::default()
        };
        state.tick(2, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.inventory.count_item(view.rows[0].item), 5);
        assert!(state.entities.projectiles.is_empty());
        state
            .prepare_crafting_menu_capture(true, &mut camera)
            .unwrap();
        let view = state.crafting_view();
        assert!(view.page > 0);
        let row = view.rows.iter().position(|r| r.item.0 == 33).unwrap();
        assert!(view.rows[row].ingredients.contains("20 Any Stone Block"));
        assert!(view.rows[row].ingredients.contains("4 Any Wood"));
        input = InputState {
            show_crafting: true,
            mouse_left: true,
            cursor_screen_pos: Vec2::new(50.0, 105.0 + row as f32 * 32.0),
            ..Default::default()
        };
        state.tick(100, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.inventory.count_item(ItemId(33)), 1);
        for id in [3, 61, 836, 8] {
            assert_eq!(state.player.inventory.count_item(ItemId(id)), 0);
        }
        assert!(state.entities.projectiles.is_empty());
    }

    #[test]
    fn crafting_overlay_captures_both_buttons_through_release_and_precedes_inventory_slots() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_crafting_menu_capture(false, &mut camera)
            .unwrap();
        state.player.inventory_open = true;
        let mut input = InputState {
            show_crafting: true,
            mouse_left: true,
            mouse_right: true,
            cursor_screen_pos: Vec2::new(50.0, 105.0),
            ..Default::default()
        };
        state.tick(2, &PlayerInput::idle(), &mut input, &camera);
        assert!(state.player.cursor_item.is_empty());
        assert_eq!(state.player.inventory.slots[0].id, ItemId(39));
        state.player.inventory_open = false;
        input.cursor_screen_pos = Vec2::new(1000.0, 450.0);
        for tick in 3..=30 {
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        }
        assert!(state.entities.projectiles.is_empty());
        assert_eq!(state.player.inventory.count_item(ItemId::UNHOLY_ARROW), 5);
        input.mouse_left = false;
        input.mouse_right = false;
        state.tick(31, &PlayerInput::idle(), &mut input, &camera);
        input.mouse_left = true;
        state.tick(32, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.inventory.count_item(ItemId::UNHOLY_ARROW), 4);
        assert!(state
            .entities
            .projectiles
            .iter()
            .any(|p| p.proj_type.0 == 4));
    }

    #[test]
    fn crafting_wheel_and_empty_pages_clamp_without_changing_hotbar_or_crafting_another_row() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_crafting_menu_capture(false, &mut camera)
            .unwrap();
        let selected = state.player.inventory.selected_slot;
        assert!(state.scroll_crafting_menu(-1.0, true, Vec2::new(100.0, 150.0)));
        assert_eq!(state.crafting_view().page, 1);
        assert_eq!(state.player.inventory.selected_slot, selected);
        assert!(!state.scroll_crafting_menu(-1.0, true, Vec2::new(1000.0, 150.0)));
        state.player.inventory.slots.fill(Item::EMPTY);
        state.player.inventory.ammo.fill(Item::EMPTY);
        let view = state.crafting_view();
        assert_eq!((view.page, view.pages, view.rows.len()), (0, 1, 0));
        assert!(!state.craft_menu_row(0));
        assert!(!state.craft_menu_row(usize::MAX));
        assert_eq!(state.player.inventory.count_item(ItemId(33)), 0);
    }

    #[test]
    fn any_iron_bar_recipes_label_as_any_iron_bar_and_use_craft_cooldown() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 18;
        state.world.set_tile(TilePos::new(80, 55), tile);
        state.player.inventory.slots.fill(Item::EMPTY);
        state.player.inventory.slots[0] = Item::new(ItemId(704), 5); // Lead Bar
        let view = state.crafting_view();
        let anvil = view
            .rows
            .iter()
            .find(|r| r.item == ItemId::IRON_ANVIL)
            .expect("Lead Bar should surface Iron Anvil recipe");
        assert_eq!(anvil.ingredients, "5 Any Iron Bar");
        let mut input = InputState {
            show_crafting: true,
            mouse_left: true,
            mine_cooldown: 10,
            cursor_screen_pos: Vec2::new(50.0, 105.0),
            ..Default::default()
        };
        assert!(state.handle_crafting_input(&mut input));
        assert_eq!(state.player.inventory.count_item(ItemId::IRON_ANVIL), 1);
        assert_eq!(state.player.inventory.count_item(ItemId(704)), 0);
        assert_eq!(state.crafting_ui.craft_cooldown, 15);
        assert_eq!(input.mine_cooldown, 10);
    }
}
