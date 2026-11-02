//! Town NPC Shop and Service transaction systems.
//!
//! Provides shop inventory catalogs, purchase handling, sell price calculations (20% vanilla standard),
//! and Nurse healing service calculations with authentic Terraria coin economy integration.

use terraria_core::ids::{ItemId, NpcId};
use crate::inventory::Inventory;
use crate::item::Item;

/// An item offered for sale by a Town NPC merchant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopItem {
    pub item: Item,
    pub price_copper: i64,
}

impl ShopItem {
    pub fn new(id: ItemId, stack: i32, price_copper: i64) -> Self {
        Self {
            item: Item::new(id, stack),
            price_copper,
        }
    }
}

/// Returns the authentic stock offered by a Town NPC.
pub fn get_npc_shop_inventory(npc_id: NpcId) -> Vec<ShopItem> {
    match npc_id.0 {
        17 => {
            // Merchant (NPC 17)
            vec![
                ShopItem::new(ItemId::new(88), 1, 80_000),      // Mining Helmet (8 Gold)
                ShopItem::new(ItemId::new(35), 1, 5_000),       // Iron Anvil (50 Silver)
                ShopItem::new(ItemId::new(1991), 1, 2_500),     // Bug Net (25 Silver)
                ShopItem::new(ItemId::new(28), 1, 300),         // Lesser Healing Potion (3 Silver)
                ShopItem::new(ItemId::new(110), 1, 100),        // Lesser Mana Potion (1 Silver)
                ShopItem::new(ItemId::new(8), 1, 50),           // Torch (50 Copper)
                ShopItem::new(ItemId::new(40), 1, 5),           // Wooden Arrow (5 Copper)
                ShopItem::new(ItemId::new(42), 1, 15),          // Shuriken (15 Copper)
            ]
        }
        19 => {
            // Demolitionist (NPC 19)
            vec![
                ShopItem::new(ItemId::new(166), 1, 300),        // Bomb (3 Silver)
                ShopItem::new(ItemId::new(167), 1, 2_000),      // Dynamite (20 Silver)
                ShopItem::new(ItemId::new(168), 1, 75),         // Grenade (75 Copper)
            ]
        }
        _ => Vec::new(),
    }
}

/// Calculate the vanilla Terraria sell price for an item (20% of base value).
#[inline]
pub fn calculate_sell_value(base_unit_value: i32, stack: i32) -> i64 {
    if base_unit_value <= 0 || stack <= 0 {
        return 0;
    }
    // Terraria standard: sell price is 1/5th (20%) of buy/base value
    ((base_unit_value / 5).max(1) as i64) * (stack as i64)
}

/// Purchases an item from an NPC shop, deducting the appropriate coins and depositing the item.
pub fn buy_shop_item(
    inventory: &mut Inventory,
    item: Item,
    price_copper: i64,
) -> Result<(), &'static str> {
    if inventory.total_copper_wealth() < price_copper {
        return Err("Not enough coins");
    }

    // Check if inventory has room in hotbar or main storage (slots 0..50)
    let mut target_slot = None;
    for (i, slot) in inventory.slots.iter().enumerate() {
        if slot.is_empty() || (slot.id == item.id && (slot.stack + item.stack <= 999)) {
            target_slot = Some(i);
            break;
        }
    }

    let slot_idx = target_slot.ok_or("Inventory full")?;

    // Deduct coins
    if !inventory.deduct_coins(price_copper) {
        return Err("Coin deduction failed");
    }

    // Deposit item
    if inventory.slots[slot_idx].is_empty() {
        inventory.slots[slot_idx] = item;
    } else {
        inventory.slots[slot_idx].stack += item.stack;
    }

    Ok(())
}

/// Sells an item from the player's inventory slot to a merchant.
pub fn sell_item_from_slot(
    inventory: &mut Inventory,
    slot_idx: usize,
    base_unit_value: i32,
) -> Result<i64, &'static str> {
    if slot_idx >= inventory.slots.len() {
        return Err("Invalid slot index");
    }

    let item = inventory.slots[slot_idx];
    if item.is_empty() {
        return Err("Slot is empty");
    }

    let sell_price = calculate_sell_value(base_unit_value, item.stack);
    inventory.slots[slot_idx] = Item::EMPTY;
    inventory.add_coins(sell_price);

    Ok(sell_price)
}

/// Parameters determining Nurse treatment cost matching Terraria's `GetNurseHealCost`.
#[derive(Debug, Clone, Copy)]
pub struct NursePricingParams {
    pub downed_eye_of_cthulhu: bool,
    pub downed_eater_or_brain: bool,
    pub downed_skeletron: bool,
    pub hardmode: bool,
    pub downed_mech_boss: bool,
    pub downed_plantera: bool,
    pub downed_golem: bool,
    pub expert_or_master: bool,
    pub happiness_multiplier: f32,
    pub discount_card: bool,
    pub debuff_count: u32,
}

impl Default for NursePricingParams {
    fn default() -> Self {
        Self {
            downed_eye_of_cthulhu: false,
            downed_eater_or_brain: false,
            downed_skeletron: false,
            hardmode: false,
            downed_mech_boss: false,
            downed_plantera: false,
            downed_golem: false,
            expert_or_master: false,
            happiness_multiplier: 1.0,
            discount_card: false,
            debuff_count: 0,
        }
    }
}

/// Calculate Nurse healing fee in copper coins based on exact Terraria IL logic.
#[inline]
pub fn nurse_heal_cost(current_hp: i32, max_hp: i32, params: &NursePricingParams) -> i64 {
    let missing = (max_hp - current_hp).max(0) as i64;
    let base_units = missing + (params.debuff_count as i64 * 100);
    if base_units == 0 {
        return 0;
    }

    let mult: i64 = if params.downed_golem {
        200
    } else if params.downed_plantera {
        150
    } else if params.downed_mech_boss {
        100
    } else if params.hardmode {
        60
    } else if params.downed_skeletron {
        25
    } else if params.downed_eater_or_brain {
        10
    } else if params.downed_eye_of_cthulhu {
        3
    } else {
        1
    };

    let mut cost = base_units * mult;
    if params.expert_or_master {
        cost *= 2;
    }
    if params.discount_card {
        cost = (cost as f32 * 0.8) as i64;
    }
    (cost as f32 * params.happiness_multiplier).round().max(1.0) as i64
}

/// Performs a healing service via the Nurse NPC.
pub fn nurse_heal_player(
    inventory: &mut Inventory,
    current_hp: &mut i32,
    max_hp: i32,
    params: &NursePricingParams,
) -> Result<i64, &'static str> {
    if *current_hp >= max_hp {
        return Err("Already at full health");
    }

    let cost = nurse_heal_cost(*current_hp, max_hp, params);
    if inventory.total_copper_wealth() < cost {
        return Err("Not enough coins for medical treatment");
    }

    if !inventory.deduct_coins(cost) {
        return Err("Payment deduction failed");
    }

    *current_hp = max_hp;
    Ok(cost)
}

/// Guide dialogue & tips collection.
pub fn guide_dialogue_pool() -> &'static [&'static str] {
    &[
        "Greetings! You can craft a Work Bench from 10 Wood to unlock more recipes.",
        "Build a house with solid walls, a door, a table, and a chair to attract new residents.",
        "Make sure to illuminate houses with torches so Town NPCs feel safe.",
        "If you carry 50 Silver Coins or more, a Merchant might be interested in moving in.",
        "Discovering a Life Crystal underground can increase your health and attract a Nurse.",
        "Finding explosives in pots or chests might convince a Demolitionist to visit.",
        "At night, fierce monsters roam the surface. Stay indoors or prepare your weapons!",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shop_inventory_contents() {
        let merchant_shop = get_npc_shop_inventory(NpcId(17));
        assert_eq!(merchant_shop.len(), 8);
        assert_eq!(merchant_shop[0].item.id, ItemId::new(88)); // Mining Helmet
        assert_eq!(merchant_shop[0].price_copper, 80_000);

        let demo_shop = get_npc_shop_inventory(NpcId(19));
        assert_eq!(demo_shop.len(), 3);
        assert_eq!(demo_shop[0].item.id, ItemId::new(166)); // Bomb
        assert_eq!(demo_shop[0].price_copper, 300);

        let guide_shop = get_npc_shop_inventory(NpcId(22));
        assert!(guide_shop.is_empty());
    }

    #[test]
    fn test_buying_item_from_merchant() {
        let mut inv = Inventory::default();
        // Give player 1 Gold = 10,000 copper
        inv.add_coins(10_000);
        assert_eq!(inv.total_copper_wealth(), 10_000);

        // Buy Iron Anvil (5,000 copper)
        let res = buy_shop_item(&mut inv, Item::new(ItemId::new(35), 1), 5_000);
        assert!(res.is_ok());

        assert_eq!(inv.total_copper_wealth(), 5_000);
        assert_eq!(inv.slots[0].id, ItemId::new(35));
        assert_eq!(inv.slots[0].stack, 1);
    }

    #[test]
    fn test_buying_item_insufficient_funds() {
        let mut inv = Inventory::default();
        inv.add_coins(500); // 5 Silver

        // Attempt to buy Iron Anvil (50 Silver = 5000 copper)
        let res = buy_shop_item(&mut inv, Item::new(ItemId::new(35), 1), 5_000);
        assert_eq!(res, Err("Not enough coins"));
        assert_eq!(inv.total_copper_wealth(), 500);
    }

    #[test]
    fn test_selling_item_with_20_percent_value() {
        let mut inv = Inventory::default();
        // Put 10 Iron Ores in slot 0 (base value 50 copper each)
        inv.slots[0] = Item::new(ItemId::new(12), 10);

        // Unit value = 50. Sell price per item = 50 / 5 = 10 copper. Total = 100 copper = 1 Silver.
        let sold = sell_item_from_slot(&mut inv, 0, 50).unwrap();
        assert_eq!(sold, 100);
        assert!(inv.slots[0].is_empty());
        assert_eq!(inv.total_copper_wealth(), 100);
    }

    #[test]
    fn test_nurse_healing_service() {
        let mut inv = Inventory::default();
        // Give player 1 Gold (10,000 copper)
        inv.add_coins(10_000);

        let mut hp = 60;
        let max_hp = 100;
        let params_default = NursePricingParams::default();

        // Base game start: missing 40 HP * 1 copper = 40 copper
        let cost_base = nurse_heal_cost(hp, max_hp, &params_default);
        assert_eq!(cost_base, 40);

        // After Eye of Cthulhu: 40 * 3 = 120 copper
        let mut params_eoc = params_default;
        params_eoc.downed_eye_of_cthulhu = true;
        assert_eq!(nurse_heal_cost(hp, max_hp, &params_eoc), 120);

        // After Skeletron: 40 * 25 = 1000 copper
        let mut params_skel = params_default;
        params_skel.downed_skeletron = true;
        assert_eq!(nurse_heal_cost(hp, max_hp, &params_skel), 1000);

        // Perform actual heal with base parameters
        let cost = nurse_heal_player(&mut inv, &mut hp, max_hp, &params_default).unwrap();
        assert_eq!(cost, 40);
        assert_eq!(hp, 100);
        assert_eq!(inv.total_copper_wealth(), 9_960);

        // Healing when already full should fail
        let res2 = nurse_heal_player(&mut inv, &mut hp, max_hp, &params_default);
        assert_eq!(res2, Err("Already at full health"));
    }
}
