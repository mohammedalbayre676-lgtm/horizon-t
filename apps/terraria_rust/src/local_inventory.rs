//! Inventory controls for a local player, including the player hosting a world.
use super::*;
use terraria_renderer::inventory_ui::inventory_slot_at;

impl EngineState {
    pub(crate) fn toggle_inventory(&mut self) {
        if self.player.hp <= 0 {
            return;
        }
        self.player.inventory_open = !self.player.inventory_open;
        self.player.inventory_selection = None;
        if self.player.inventory_open && self.net_client.is_none() {
            self.sync_open_chest_to_state();
            self.open_chest_idx = None;
            self.active_dialogue_npc = None;
            self.show_shop = false;
            self.show_reforge = false;
            self.housing_query_mode = false;
        }
    }

    pub(crate) fn handle_local_inventory(&mut self, input: &mut InputState) {
        let was_down = std::mem::replace(&mut input.inventory_left_down, input.mouse_left);
        if !self.player.inventory_open {
            return;
        }
        self.player.inventory_cursor = input.cursor_screen_pos;
        if was_down || !input.mouse_left || self.player.hp <= 0 {
            return;
        }
        let previous = self.player.inventory_selection.take();
        let Some(slot) = inventory_slot_at(&self.player, input.cursor_screen_pos) else {
            return;
        };
        let inventory = &mut self.player.inventory;
        let item = slot.get(inventory);
        if let Some((source, expected)) = previous {
            source.transfer_to(
                slot,
                inventory,
                &self.item_registry,
                (expected, item),
                self.world_header.game_mode as u8,
            );
        } else if !item.is_empty() {
            self.player.inventory_selection = Some((slot, item));
        }
    }
}
