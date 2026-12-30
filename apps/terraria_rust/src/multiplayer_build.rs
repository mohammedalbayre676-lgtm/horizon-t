//! Host-owned guest inventory and building.
use super::multiplayer_combat::{STARTER_SWORD, WOODEN_ARROW, WOODEN_BOW};
use super::multiplayer_persistence::{GuestInventoryFile, GuestVitals, SavedGuest};
use glam::Vec2;
use terraria_core::prelude::{ItemId, TileId, TilePos, TILE_SIZE};
use terraria_crafting::prelude::RecipeRegistry;
use terraria_items::inventory_slot::InventorySlot;
use terraria_items::prelude::{Inventory, Item, ItemRegistry};
use terraria_net::packet::InventoryMove;
use terraria_net::NetPacket;
use terraria_player::prelude::PlayerState;
use terraria_world::interaction::{get_tile_drop, is_tree_tile, TileInteractionManager};
use terraria_world::prelude::WorldMap;

pub(crate) const BUILD_INTERVAL: u8 = 6;
const MAX_STACK: i32 = 9999;
const WORK_BENCH: ItemId = ItemId(36);
const FURNACE: ItemId = ItemId(33);
const MATERIALS: [(ItemId, TileId); 3] = [
    (ItemId::DIRT_BLOCK, TileId::DIRT),
    (ItemId::STONE_BLOCK, TileId::STONE),
    (ItemId::WOOD, TileId::WOOD_BLOCK),
];

pub(crate) fn starting_inventory() -> Inventory {
    let mut inventory = Inventory::new();
    inventory.slots[0] = Item::new(ItemId::COPPER_PICKAXE, 1);
    inventory.slots[1] = Item::new(ItemId::COPPER_AXE, 1);
    inventory.slots[5] = Item::new(STARTER_SWORD, 1);
    inventory.slots[6] = Item::new(WOODEN_BOW, 1);
    inventory.ammo[0] = Item::new(WOODEN_ARROW, 12);
    inventory
}

pub(crate) fn update_inventory(inventory: &mut Inventory, items: Vec<Item>) {
    for (slot, item) in InventorySlot::all().zip(items) {
        slot.set(inventory, item);
    }
}

pub(crate) fn visible_armor(inventory: &Inventory) -> [u16; 3] {
    std::array::from_fn(|slot| u16::try_from(inventory.visible_armor(slot).0).unwrap_or_default())
}

pub(crate) fn selected_build_item(
    registry: &ItemRegistry,
    item: ItemId,
    left: bool,
    right: bool,
) -> Option<u16> {
    let using_tool = left
        && registry
            .get(item)
            .is_some_and(|definition| definition.pickaxe_power > 0 || definition.axe_power > 0);
    (using_tool || (right && placeable_tile(item).is_some())).then_some(item.0 as u16)
}

fn placeable_tile(item: ItemId) -> Option<TileId> {
    match item {
        WORK_BENCH => Some(TileId::WORK_BENCH),
        FURNACE => Some(TileId(17)),
        ItemId::IRON_ANVIL => Some(TileId(16)),
        ItemId::TORCH => Some(TileId::TORCH),
        _ => material_slot(item).map(|index| MATERIALS[index].1),
    }
}

fn material_slot(item: ItemId) -> Option<usize> {
    MATERIALS.iter().position(|(kind, _)| *kind == item)
}

pub(crate) fn within_reach(player: &PlayerState, pos: TilePos) -> bool {
    let center = pos.to_world_top_left().0 + Vec2::splat(TILE_SIZE * 0.5);
    center.distance_squared(player.center()) <= 88.0 * 88.0
}

pub(crate) struct GuestBuilder {
    inventory: Inventory,
    cooldown: u8,
    mechanism_cooldown: u8,
    save: Option<GuestInventoryFile>,
    vitals: GuestVitals,
    dirty: bool,
}

impl Default for GuestBuilder {
    fn default() -> Self {
        Self {
            inventory: starting_inventory(),
            cooldown: 0,
            mechanism_cooldown: 0,
            save: None,
            vitals: GuestVitals::default(),
            dirty: false,
        }
    }
}

impl GuestBuilder {
    pub(crate) fn persistent(save: GuestInventoryFile, snapshot: Option<SavedGuest>) -> Self {
        let mut builder = Self::default();
        if let Some(SavedGuest { items, vitals }) = snapshot {
            update_inventory(&mut builder.inventory, items);
            builder.vitals = vitals;
        }
        builder.save = Some(save);
        builder
    }

    pub(crate) fn vitals(&self) -> GuestVitals {
        self.vitals
    }

    pub(crate) fn remember_vitals(&mut self, vitals: GuestVitals) {
        self.dirty |= self.vitals != vitals;
        self.vitals = vitals;
    }

    fn items(&self) -> impl Iterator<Item = Item> + '_ {
        InventorySlot::all().map(|slot| slot.get(&self.inventory))
    }

    pub(crate) fn quick_heal(&mut self, player: &mut PlayerState) -> bool {
        let healed = player.quick_heal_from(&mut self.inventory) > 0;
        self.dirty |= healed;
        healed
    }

    pub(crate) fn owns(&self, item: ItemId) -> bool {
        self.inventory.has_item(item, 1)
    }

    pub(crate) fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub(crate) fn consume_bait_slot(&mut self, ammo: bool, index: usize) -> bool {
        let slot = if ammo {
            self.inventory.ammo.get_mut(index)
        } else {
            self.inventory.slots.get_mut(index)
        };
        let Some(slot) = slot else {
            return false;
        };
        if slot.is_empty() || slot.stack <= 0 {
            return false;
        }
        slot.stack -= 1;
        if slot.stack == 0 {
            slot.clear();
        }
        self.dirty = true;
        true
    }

    pub(crate) fn use_mana_crystal(&mut self, actor: &mut PlayerState) -> bool {
        if self.cooldown > 0
            || !actor.can_use_items()
            || actor.max_mana >= 200
            || !self.inventory.consume_item(ItemId::MANA_CRYSTAL, 1)
        {
            return false;
        }
        actor.use_mana_crystal();
        self.cooldown = 15;
        self.dirty = true;
        true
    }

    pub(crate) fn visible_armor(&self) -> [u16; 3] {
        visible_armor(&self.inventory)
    }

    pub(crate) fn update_equipment(&self, actor: &mut PlayerState) {
        actor.inventory.armor = self.inventory.armor;
        actor.inventory.accessories = self.inventory.accessories;
        actor.inventory.demon_heart_used = self.inventory.demon_heart_used;
        let modifiers = actor.equipment_stat_modifiers();
        actor.max_mana_bonus = modifiers.max_mana_bonus;
        actor.mana_cost_mult = modifiers.mana_cost_mult;
        actor.magic_damage_mult = modifiers.magic_damage_mult * modifiers.all_damage_mult;
        actor.mana = actor.mana.min(actor.effective_max_mana());
    }

    pub(crate) fn move_item(&mut self, registry: &ItemRegistry, request: InventoryMove) -> bool {
        let (Some(from), Some(to)) = (
            InventorySlot::from_index(request.from),
            InventorySlot::from_index(request.to),
        ) else {
            return false;
        };
        let moved = from.transfer_to(
            to,
            &mut self.inventory,
            registry,
            (request.expected_from, request.expected_to),
            0,
        );
        self.dirty |= moved;
        moved
    }

    pub(crate) fn checkpoint(&mut self) -> Result<(), String> {
        if self.dirty {
            if let Some(save) = &self.save {
                save.save(self.items(), self.vitals)?;
            }
            self.dirty = false;
        }
        Ok(())
    }

    pub(crate) fn has_unsaved_items(&self) -> bool {
        self.save.is_some() && self.dirty
    }

    pub(crate) fn craft(
        &mut self,
        recipes: &RecipeRegistry,
        items: &ItemRegistry,
        world: &WorldMap,
        actor: &PlayerState,
        recipe_id: u16,
    ) -> bool {
        if self.cooldown > 0 || !actor.can_use_items() {
            return false;
        }
        self.cooldown = BUILD_INTERVAL;
        let crafted = super::session_crafting::craft(
            recipes,
            items,
            world,
            actor.body.position,
            &mut self.inventory,
            usize::from(recipe_id),
        );
        self.dirty |= crafted;
        crafted
    }

    pub(crate) fn consume_arrow(&mut self) -> bool {
        let consumed =
            self.inventory.has_item(WOODEN_BOW, 1) && self.inventory.consume_item(WOODEN_ARROW, 1);
        self.dirty |= consumed;
        consumed
    }

    pub(crate) fn inventory_packet(&self, picked_up: bool) -> NetPacket {
        NetPacket::GuestInventory {
            items: self.items().collect(),
            picked_up,
        }
    }

    pub(crate) fn add_item(&mut self, mut item: Item, max_stack: i32) -> Option<Item> {
        let offered = item;
        if let Some(index) = material_slot(item.id) {
            let slot = &mut self.inventory.slots[index + 2];
            if slot.is_empty() {
                let moved = item.stack.min(max_stack);
                *slot = Item {
                    stack: moved,
                    ..item
                };
                item.stack -= moved;
            }
        }
        let leftover = self.inventory.add_item(item, max_stack);
        self.dirty |= leftover != Some(offered);
        leftover
    }

    pub(crate) fn advance_tick(&mut self) {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.mechanism_cooldown = self.mechanism_cooldown.saturating_sub(1);
    }

    pub(crate) fn use_mechanism(&mut self, actor: &PlayerState, pos: TilePos) -> bool {
        if self.mechanism_cooldown > 0 || !actor.can_use_items() || !within_reach(actor, pos) {
            return false;
        }
        self.mechanism_cooldown = BUILD_INTERVAL;
        true
    }

    pub(crate) fn apply<'a>(
        &mut self,
        registry: &ItemRegistry,
        world: &WorldMap,
        interaction: &mut TileInteractionManager,
        (pos, item): (TilePos, u16),
        actor: &PlayerState,
        mut occupants: impl Iterator<Item = &'a PlayerState>,
    ) -> Option<Option<Item>> {
        let item = ItemId(i32::from(item));
        if self.cooldown > 0
            || !actor.can_use_items()
            || !self.owns(item)
            || !world.in_bounds(pos)
            || !within_reach(actor, pos)
        {
            return None;
        }
        self.cooldown = BUILD_INTERVAL;
        if let Some(tile_id) = placeable_tile(item) {
            let can_place = |player: &PlayerState| {
                player.hp <= 0
                    || TileInteractionManager::can_place_tile(
                        world,
                        pos,
                        tile_id,
                        player.body.position,
                        player.body.size,
                    )
            };
            if !can_place(actor)
                || !occupants.all(can_place)
                || !TileInteractionManager::place_tile(world, pos, tile_id)
            {
                return None;
            }
            self.inventory.consume_item(item, 1);
            self.dirty = true;
            Some(None)
        } else {
            let tool = registry.get(item)?;
            let tile = world.get_tile(pos).filter(|tile| tile.is_active())?;
            let (pick, axe) = if is_tree_tile(tile.tile_id) {
                if tool.axe_power <= 0
                    || terraria_world::trees::tree_wood(world, pos, tile) != ItemId::WOOD
                {
                    return None;
                }
                (0, tool.axe_power)
            } else {
                let ordinary_ore_or_gem = matches!(tile.tile_id, 6..=9 | 63..=68 | 166..=169);
                let supported_block = get_tile_drop(tile.tile_id)
                    .is_some_and(|(kind, _)| placeable_tile(kind).is_some());
                if tool.pickaxe_power <= 0 || !(ordinary_ore_or_gem || supported_block) {
                    return None;
                }
                (tool.pickaxe_power, 0)
            };
            let (material, count) = interaction.mine_tile(world, pos, pick, axe)?;
            Some(self.add_item(Item::new(material, count), MAX_STACK))
        }
    }
}
