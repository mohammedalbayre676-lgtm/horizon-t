//! Full inventory access, including equipment and ammunition, through normal input.

use super::*;

impl EngineState {
    pub fn handle_inventory_input(&mut self, input: &mut InputState) {
        self.player.inventory_cursor = input.cursor_screen_pos;
        if !self.player.inventory_open
            || input.mine_cooldown > 0
            || (!input.mouse_left && !input.mouse_right)
        {
            return;
        }
        let cursor = input.cursor_screen_pos;
        let mut target = None;
        let inv = &mut self.player.inventory;
        let duplicate_accessory = inv.has_accessory(self.player.cursor_item.id);
        for (i, slot) in inv.slots.iter_mut().enumerate() {
            let pos = Vec2::new(20.0 + (i % 10) as f32 * 46.0, 82.0 + (i / 10) as f32 * 46.0);
            if (cursor - pos).cmpge(Vec2::ZERO).all()
                && (cursor - pos).cmplt(Vec2::splat(42.0)).all()
            {
                target = Some(slot);
                break;
            }
        }
        if target.is_none() {
            let rel = cursor - Vec2::new(510.0, 82.0);
            if rel.x >= 0.0 && rel.x < 42.0 && rel.y >= 0.0 {
                let index = (rel.y / 46.0) as usize;
                if rel.y % 46.0 < 42.0 && index < 8 {
                    let held = self.player.cursor_item.id;
                    if index < 3 {
                        if self.player.cursor_item.is_empty()
                            || terraria_items::equipment::armor_slot(held) == Some(index)
                        {
                            target = Some(&mut inv.armor[index]);
                        }
                    } else if self.player.cursor_item.is_empty()
                        || (terraria_items::equipment::is_accessory(held) && !duplicate_accessory)
                    {
                        target = Some(&mut inv.accessories[index - 3]);
                    }
                }
            }
        }
        if target.is_none() {
            let rel = cursor - Vec2::new(636.0, 82.0);
            if rel.x >= 0.0 && rel.x < 42.0 && rel.y >= 0.0 {
                let index = (rel.y / 46.0) as usize;
                if rel.y % 46.0 < 42.0
                    && index < 3
                    && (self.player.cursor_item.is_empty()
                        || terraria_items::equipment::armor_slot(self.player.cursor_item.id)
                            == Some(index))
                {
                    target = Some(&mut inv.vanity_armor[index]);
                }
            }
        }
        if target.is_none() {
            let rel = cursor - Vec2::new(570.0, 82.0);
            if rel.x >= 0.0 && rel.x < 42.0 && rel.y >= 0.0 {
                let index = (rel.y / 46.0) as usize;
                if rel.y % 46.0 < 42.0
                    && index < 4
                    && (self.player.cursor_item.is_empty()
                        || matches!(self.player.cursor_item.id.0, 40 | 41 | 47 | 51 | 97 | 234))
                {
                    target = Some(&mut inv.ammo[index]);
                }
            }
        }
        if let Some(slot) = target {
            let held = &mut self.player.cursor_item;
            if input.mouse_left {
                if !held.is_empty() && held.id == slot.id && held.prefix == slot.prefix {
                    let limit = self
                        .item_registry
                        .get(held.id)
                        .map_or(9999, |d| d.max_stack);
                    let moved = held.stack.min((limit - slot.stack).max(0));
                    slot.stack += moved;
                    held.stack -= moved;
                    if held.stack == 0 {
                        held.clear();
                    }
                } else {
                    std::mem::swap(slot, held);
                }
            } else if input.mouse_right {
                if held.is_empty() && !slot.is_empty() {
                    *held = *slot;
                    held.stack = 1;
                    slot.stack -= 1;
                    if slot.stack == 0 {
                        slot.clear();
                    }
                } else if !held.is_empty() && slot.is_empty() {
                    *slot = *held;
                    slot.stack = 1;
                    held.stack -= 1;
                    if held.stack == 0 {
                        held.clear();
                    }
                } else if !held.is_empty() && held.id == slot.id && held.prefix == slot.prefix {
                    let limit = self
                        .item_registry
                        .get(held.id)
                        .map_or(9999, |d| d.max_stack);
                    if held.stack < limit {
                        held.stack += 1;
                        slot.stack -= 1;
                        if slot.stack == 0 {
                            slot.clear();
                        }
                    }
                }
            }
            input.mine_cooldown = 12;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_inventory_clicks_move_to_hotbar_and_validate_equipment_and_ammo() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(64, 64)));
        state.player.inventory_open = true;
        state.player.inventory.slots[14] = Item::new(ItemId::BAND_OF_STARPOWER, 1);
        let click = |state: &mut EngineState, x: f32, y: f32| {
            state.handle_inventory_input(&mut InputState {
                mouse_left: true,
                cursor_screen_pos: Vec2::new(x, y),
                ..Default::default()
            });
        };
        click(&mut state, 206.0, 132.0);
        assert_eq!(state.player.cursor_item.id, ItemId::BAND_OF_STARPOWER);
        click(&mut state, 515.0, 87.0); // Accessory cannot enter helmet slot.
        assert_eq!(state.player.cursor_item.id, ItemId::BAND_OF_STARPOWER);
        click(&mut state, 515.0, 225.0);
        assert_eq!(
            state.player.inventory.accessories[0].id,
            ItemId::BAND_OF_STARPOWER
        );
        assert_eq!(state.player.cursor_item.id.0, 54); // Swapped Hermes Boots retained.
        click(&mut state, 206.0, 132.0);
        state.player.cursor_item = Item::new(ItemId::MUSKET_BALL, 100);
        click(&mut state, 575.0, 87.0);
        assert_eq!(state.player.inventory.ammo[0].stack, 100);
        assert!(state.player.cursor_item.is_empty());
        click(&mut state, 206.0, 132.0);
        click(&mut state, 25.0, 87.0);
        assert_eq!(state.player.inventory.slots[0].id.0, 54);
        assert_eq!(state.player.cursor_item.id, ItemId::COPPER_PICKAXE);
    }

    #[test]
    fn vanity_mask_swaps_preserve_combat_stats_and_functional_armor() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(64, 64)));
        state.player.inventory_open = true;
        state.player.inventory.armor = [
            Item::new(ItemId::SHADOW_HELMET, 1),
            Item::new(ItemId::SHADOW_SCALEMAIL, 1),
            Item::new(ItemId::SHADOW_GREAVES, 1),
        ];
        let defense = state.player.effective_defense();
        let bonus = state.player.inventory.set_bonus();
        for id in [ItemId(2104), ItemId(2111)] {
            state.player.cursor_item = Item::new(id, 1);
            state.handle_inventory_input(&mut InputState {
                mouse_left: true,
                cursor_screen_pos: Vec2::new(641.0, 87.0),
                ..Default::default()
            });
            assert_eq!(state.player.inventory.visible_armor(0), id);
            assert_eq!(state.player.inventory.armor[0].id, ItemId::SHADOW_HELMET);
            assert_eq!(state.player.effective_defense(), defense);
            assert_eq!(state.player.inventory.set_bonus(), bonus);
        }
        assert_eq!(state.player.cursor_item.id, ItemId(2104));
        state.player.cursor_item = Item::new(ItemId::BAND_OF_STARPOWER, 1);
        state.handle_inventory_input(&mut InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(641.0, 87.0),
            ..Default::default()
        });
        assert_eq!(state.player.inventory.visible_armor(0), ItemId(2111));
        assert_eq!(state.player.cursor_item.id, ItemId::BAND_OF_STARPOWER);
    }

    #[test]
    fn ammo_slots_accept_flaming_jester_and_meteor_ammo_and_right_click_splits_one() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(64, 64)));
        state.player.inventory_open = true;
        state.player.inventory.slots.fill(Item::EMPTY);
        for (slot, id) in [41, 51, 234].into_iter().enumerate() {
            state.player.cursor_item = Item::new(ItemId(id), 10);
            state.handle_inventory_input(&mut InputState {
                mouse_left: true,
                cursor_screen_pos: Vec2::new(575.0, 87.0 + slot as f32 * 46.0),
                ..Default::default()
            });
            assert!(state.player.cursor_item.is_empty());
            assert_eq!(state.player.inventory.ammo[slot].id, ItemId(id));
            assert_eq!(state.player.inventory.ammo[slot].stack, 10);
        }
        state.handle_inventory_input(&mut InputState {
            mouse_right: true,
            cursor_screen_pos: Vec2::new(575.0, 87.0),
            ..Default::default()
        });
        assert_eq!(state.player.cursor_item.id, ItemId(41));
        assert_eq!(state.player.cursor_item.stack, 1);
        assert_eq!(state.player.inventory.ammo[0].stack, 9);
        state.handle_inventory_input(&mut InputState {
            mouse_right: true,
            cursor_screen_pos: Vec2::new(25.0, 87.0),
            ..Default::default()
        });
        assert!(state.player.cursor_item.is_empty());
        assert_eq!(state.player.inventory.slots[0].id, ItemId(41));
        assert_eq!(state.player.inventory.slots[0].stack, 1);
    }
}
