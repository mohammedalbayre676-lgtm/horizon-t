use crate::{camera::Camera2D, world_renderer::WorldRenderer};
use glam::Vec2;
use std::sync::OnceLock;
use terraria_items::{inventory_slot::InventorySlot, item::Item, prelude::ItemRegistry};
use terraria_player::prelude::PlayerState;

fn item_registry() -> &'static ItemRegistry {
    static REGISTRY: OnceLock<ItemRegistry> = OnceLock::new();
    REGISTRY.get_or_init(ItemRegistry::new)
}

fn slot_position(slot: InventorySlot) -> Vec2 {
    let (x, row) = match slot {
        InventorySlot::Pack(i) => (20.0 + (i % 10) as f32 * 46.0, i / 10),
        InventorySlot::Coin(i) => return Vec2::new(20.0 + i as f32 * 46.0, 343.0),
        InventorySlot::Ammo(i) => (570.0, i),
        InventorySlot::Armor(i) => (510.0, i),
        InventorySlot::Accessory(i) => (510.0, i + 3),
        InventorySlot::Vanity(i) => (636.0, i),
    };
    Vec2::new(x, 82.0 + row as f32 * 46.0)
}

fn visible_slots(player: &PlayerState) -> impl Iterator<Item = InventorySlot> + '_ {
    InventorySlot::all().filter(|slot| match *slot {
        InventorySlot::Coin(_) => player.coop_inventory,
        InventorySlot::Accessory(i) if player.coop_inventory => {
            i < player.inventory.active_accessory_slots(0)
        }
        _ => true,
    })
}

pub fn inventory_slot_at(player: &PlayerState, cursor: Vec2) -> Option<InventorySlot> {
    visible_slots(player).find(|&slot| {
        let rel = cursor - slot_position(slot);
        rel.cmpge(Vec2::ZERO).all() && rel.cmplt(Vec2::splat(42.0)).all()
    })
}

impl WorldRenderer {
    pub(crate) fn emit_inventory_panel(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        atlas_w: f32,
        atlas_h: f32,
        white: [f32; 4],
    ) {
        self.emit_screen_quad(
            camera,
            Vec2::new(12.0, 68.0),
            Vec2::new(678.0, if player.coop_inventory { 398.0 } else { 432.0 }),
            white,
            [0.035, 0.05, 0.12, 0.96],
        );
        self.emit_text(
            camera,
            Vec2::new(22.0, 70.0),
            "Inventory",
            1.2,
            [1.0; 4],
            white,
        );
        for slot in visible_slots(player) {
            let pos = slot_position(slot);
            if player
                .inventory_selection
                .is_some_and(|(selected, _)| selected == slot)
            {
                self.emit_screen_quad(
                    camera,
                    pos - Vec2::splat(2.0),
                    Vec2::splat(46.0),
                    white,
                    [0.33, 0.87, 0.77, 1.0],
                );
            }
            self.emit_inventory_cell(
                camera,
                slot.get(&player.inventory),
                pos,
                atlas_w,
                atlas_h,
                white,
            );
            let label = match slot {
                InventorySlot::Armor(i) => ["Head", "Body", "Legs"][i].to_owned(),
                InventorySlot::Accessory(i) => format!("A{}", i + 1),
                _ => continue,
            };
            let label_w = (label.len() as f32) * 6.0 - 1.0;
            self.emit_text(
                camera,
                Vec2::new(pos.x - label_w - 5.0, pos.y + 17.0),
                &label,
                1.0,
                [0.75, 0.8, 1.0, 1.0],
                white,
            );
        }
        self.emit_text(camera, Vec2::new(579.0, 71.0), "Ammo", 1.0, [1.0; 4], white);
        self.emit_text(
            camera,
            Vec2::new(639.0, 71.0),
            "Vanity",
            1.0,
            [1.0; 4],
            white,
        );
        if player.coop_inventory {
            self.emit_text(
                camera,
                Vec2::new(22.0, 329.0),
                "Coins",
                1.0,
                [1.0; 4],
                white,
            );
        }
        let help_y = if player.coop_inventory { 398.0 } else { 326.0 };
        self.emit_text(
            camera,
            Vec2::new(22.0, help_y),
            "Select an item, then click a slot. I closes inventory.",
            1.0,
            [0.8, 0.85, 1.0, 1.0],
            white,
        );
        let item = if player.cursor_item.is_empty() {
            inventory_slot_at(player, player.inventory_cursor)
                .map_or(Item::EMPTY, |slot| slot.get(&player.inventory))
        } else {
            player.cursor_item
        };
        if !item.is_empty() {
            let base_name = item_registry()
                .get(item.id)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| format!("Item {}", item.id.0));
            let prefix = terraria_items::reforge::ItemPrefix::from_u8(item.prefix)
                .filter(|prefix| *prefix != terraria_items::reforge::ItemPrefix::None)
                .map(|prefix| prefix.name());
            let name = match prefix {
                Some(prefix) => format!("{prefix} {base_name}"),
                None => base_name,
            };
            self.emit_text(
                camera,
                Vec2::new(22.0, help_y + 20.0),
                &name,
                1.2,
                [1.0, 0.95, 0.65, 1.0],
                white,
            );
        }
        if !player.cursor_item.is_empty() {
            self.emit_inventory_cell(
                camera,
                player.cursor_item,
                player.inventory_cursor + Vec2::splat(8.0),
                atlas_w,
                atlas_h,
                white,
            );
        }
    }

    fn emit_inventory_cell(
        &mut self,
        camera: &Camera2D,
        item: Item,
        pos: Vec2,
        atlas_w: f32,
        atlas_h: f32,
        white: [f32; 4],
    ) {
        self.emit_screen_quad(
            camera,
            pos,
            Vec2::splat(42.0),
            white,
            [0.15, 0.2, 0.38, 0.95],
        );
        if item.is_empty() {
            return;
        }
        if let Some(rect) = self
            .asset_manager
            .get_item_atlas_rect(item.id.0 as u16)
            .copied()
        {
            let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                pos.x + 5.0,
                pos.y + 5.0,
                32.0,
                32.0,
                rect.width as f32,
                rect.height as f32,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(ix, iy),
                Vec2::new(iw, ih),
                rect.sub_uv(0, 0, rect.width, rect.height, atlas_w, atlas_h),
                [1.0; 4],
            );
        } else {
            self.emit_text(
                camera,
                pos + Vec2::new(4.0, 10.0),
                &item.id.0.to_string(),
                0.9,
                [1.0; 4],
                white,
            );
        }
        if item.stack > 1 {
            self.emit_text(
                camera,
                pos + Vec2::new(4.0, 31.0),
                &item.stack.to_string(),
                1.0,
                [1.0; 4],
                white,
            );
        }
    }
}
