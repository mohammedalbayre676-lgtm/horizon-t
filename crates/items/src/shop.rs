//! Town NPC Shop and Service transaction systems.
//!
//! Provides shop inventory catalogs, purchase handling, sell price calculations (20% vanilla standard),
//! and Nurse healing service calculations with authentic Terraria coin economy integration.

use crate::full_catalog::lookup_catalog_item;
use crate::inventory::Inventory;
use crate::item::Item;
use crate::registry::ItemRegistry;
use crate::shop_catalog::{lookup_shop_catalog, shop_id_for_town_npc};
use terraria_core::ids::{ItemId, NpcId};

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

/// World and biome conditions governing conditional Town NPC shop stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopConditions {
    pub is_daytime: bool,
    pub downed_eater_or_brain: bool,
    pub downed_skeletron: bool,
    pub hardmode: bool,
    pub in_graveyard: bool,
    pub blood_moon: bool,
    pub crimson_world: bool,
    pub in_jungle: bool,
}

impl Default for ShopConditions {
    fn default() -> Self {
        Self {
            is_daytime: true,
            downed_eater_or_brain: false,
            downed_skeletron: false,
            hardmode: false,
            in_graveyard: false,
            blood_moon: false,
            crimson_world: false,
            in_jungle: false,
        }
    }
}

impl ShopConditions {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn with_jungle(mut self, in_jungle: bool) -> Self {
        self.in_jungle = in_jungle;
        self
    }
}

/// Returns the default (daytime, pre-boss, non-Graveyard) stock offered by a Town NPC.
pub fn get_npc_shop_inventory(npc_id: NpcId) -> Vec<ShopItem> {
    get_npc_shop_inventory_with_conditions(npc_id, &ShopConditions::default())
}

/// Returns the authentic stock offered by a Town NPC given world, boss, and biome conditions.
pub fn get_npc_shop_inventory_with_conditions(
    npc_id: NpcId,
    conditions: &ShopConditions,
) -> Vec<ShopItem> {
    match npc_id.0 {
        17 => {
            // Merchant (NPC 17)
            let mut stock = vec![
                ShopItem::new(ItemId::new(88), 1, 80_000), // Mining Helmet (8 Gold)
                ShopItem::new(ItemId::new(35), 1, 5_000),  // Iron Anvil (50 Silver)
                ShopItem::new(ItemId::new(1991), 1, 2_500), // Bug Net (25 Silver)
                ShopItem::new(ItemId::new(28), 1, 300),    // Lesser Healing Potion (3 Silver)
                ShopItem::new(ItemId::new(110), 1, 100),   // Lesser Mana Potion (1 Silver)
                ShopItem::new(ItemId::new(8), 1, 50),      // Torch (50 Copper)
                ShopItem::new(ItemId::new(40), 1, 5),      // Wooden Arrow (5 Copper)
                ShopItem::new(ItemId::new(42), 1, 15),     // Shuriken (15 Copper)
            ];
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(488), 1, 30_000)); // Disco Ball (3 Gold)
            }
            stock
        }
        19 => {
            // Arms Dealer (NPC 19)
            let mut stock = vec![ShopItem::new(ItemId::MUSKET_BALL, 1, 7)];
            // Pre-Hardmode: Unholy Arrows sold at night after defeating EoW/BoC; always in Hardmode.
            if conditions.hardmode || (!conditions.is_daytime && conditions.downed_eater_or_brain) {
                stock.push(ShopItem::new(ItemId::UNHOLY_ARROW, 1, 40));
            }
            stock.push(ShopItem::new(ItemId(95), 1, 50_000)); // Flintlock Pistol (5 Gold)
            stock.push(ShopItem::new(ItemId(98), 1, 350_000)); // Minishark (35 Gold)
            if conditions.in_graveyard && conditions.downed_skeletron {
                stock.push(ShopItem::new(ItemId(4703), 1, 350_000)); // Quad-Barrel Shotgun (35 Gold)
            }
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(534), 1, 250_000)); // Shotgun (25 Gold)
                stock.push(ShopItem::new(ItemId(515), 1, 3)); // Empty Bullet (3 Copper)
            }
            stock
        }
        20 => {
            // Dryad (NpcId::DRYAD = 20)
            let mut stock = vec![
                ShopItem::new(ItemId(66), 1, 75), // Purification Powder (75 Copper)
                ShopItem::new(ItemId(62), 1, 20), // Grass Seeds (20 Copper)
                ShopItem::new(ItemId(27), 1, 20), // Acorn (20 Copper)
                ShopItem::new(ItemId(63), 1, 5_000), // Sunflower (50 Silver)
                ShopItem::new(ItemId(1828), 1, 250), // Pumpkin Seed (2 Silver 50 Copper)
                ShopItem::new(ItemId(114), 1, 50_000), // Dirt Rod (5 Gold)
            ];
            if conditions.blood_moon {
                if conditions.crimson_world {
                    stock.push(ShopItem::new(ItemId(2886), 1, 100)); // Vicious Powder (1 Silver)
                    stock.push(ShopItem::new(ItemId(2171), 1, 500)); // Crimson Seeds (5 Silver)
                } else {
                    stock.push(ShopItem::new(ItemId(67), 1, 100)); // Vile Powder (1 Silver)
                    stock.push(ShopItem::new(ItemId(59), 1, 500)); // Corrupt Seeds (5 Silver)
                }
            }
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(369), 1, 2_000)); // Hallowed Seeds (20 Silver)
                                                                  // In Hardmode Graveyards, Dryad sells the opposing world evil seeds.
                if conditions.in_graveyard {
                    let opposite_seeds = if conditions.crimson_world { 59 } else { 2171 };
                    stock.push(ShopItem::new(ItemId(opposite_seeds), 1, 500));
                }
            }
            stock
        }
        38 => {
            // Demolitionist (NPC 38)
            let mut stock = vec![
                ShopItem::new(ItemId::new(166), 1, 300),   // Bomb (3 Silver)
                ShopItem::new(ItemId::new(167), 1, 2_000), // Dynamite (20 Silver)
                ShopItem::new(ItemId::new(168), 1, 75),    // Grenade (75 Copper)
            ];
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(522), 1, 1_200)); // Explosive Powder (12 Silver)
            }
            stock
        }
        54 => {
            // Clothier (NPC 54)
            let mut stock = vec![
                ShopItem::new(ItemId(271), 1, 10_000), // Familiar Wig (1 Gold)
                ShopItem::new(ItemId(254), 1, 10_000), // Black Thread (1 Gold)
                ShopItem::new(ItemId(981), 1, 10_000), // Pink Thread (1 Gold)
            ];
            if conditions.in_graveyard {
                stock.extend([
                    ShopItem::new(ItemId(4685), 1, 10_000), // Gravedigger Hat (1 Gold)
                    ShopItem::new(ItemId(4686), 1, 10_000), // Gravedigger Coat (1 Gold)
                    ShopItem::new(ItemId(4704), 1, 10_000), // Funeral Hat (1 Gold)
                    ShopItem::new(ItemId(4705), 1, 10_000), // Funeral Coat (1 Gold)
                    ShopItem::new(ItemId(4706), 1, 10_000), // Funeral Pants (1 Gold)
                    ShopItem::new(ItemId(4707), 1, 100_000), // Tragic Umbrella (10 Gold)
                    ShopItem::new(ItemId(4708), 1, 10_000), // Victorian Goth Hat (1 Gold)
                    ShopItem::new(ItemId(4709), 1, 10_000), // Victorian Goth Dress (1 Gold)
                ]);
            }
            stock
        }
        107 => {
            // Goblin Tinkerer (NPC 107)
            vec![
                ShopItem::new(ItemId::ROCKET_BOOTS, 1, 50_000), // 5 Gold
                ShopItem::new(ItemId::RULER, 1, 1_000),         // 10 Silver
                ShopItem::new(ItemId::TINKERERS_WORKSHOP, 1, 100_000), // 10 Gold
                ShopItem::new(ItemId::GRAPPLING_HOOK, 1, 20_000), // 2 Gold
                ShopItem::new(ItemId::TOOLBELT, 1, 100_000),    // 10 Gold
                ShopItem::new(ItemId::SPIKY_BALL, 1, 80),       // 80 Copper
            ]
        }
        124 => {
            // Mechanic (NPC 124)
            let mut stock = vec![
                ShopItem::new(ItemId(509), 1, 20_000),   // Red Wrench (2 Gold)
                ShopItem::new(ItemId(850), 1, 20_000),   // Blue Wrench (2 Gold)
                ShopItem::new(ItemId(851), 1, 20_000),   // Green Wrench (2 Gold)
                ShopItem::new(ItemId(3612), 1, 20_000),  // Yellow Wrench (2 Gold)
                ShopItem::new(ItemId(510), 1, 20_000),   // Wire Cutter (2 Gold)
                ShopItem::new(ItemId(530), 1, 500),      // Wire (5 Silver)
                ShopItem::new(ItemId(532), 1, 3_000),    // Lever (30 Silver)
                ShopItem::new(ItemId(531), 1, 2_000),    // Switch (20 Silver)
                ShopItem::new(ItemId(529), 1, 5_000),    // Red Pressure Plate (50 Silver)
                ShopItem::new(ItemId(541), 1, 5_000),    // Green Pressure Plate (50 Silver)
                ShopItem::new(ItemId(542), 1, 5_000),    // Gray Pressure Plate (50 Silver)
                ShopItem::new(ItemId(543), 1, 5_000),    // Brown Pressure Plate (50 Silver)
                ShopItem::new(ItemId(852), 1, 5_000),    // Blue Pressure Plate (50 Silver)
                ShopItem::new(ItemId(853), 1, 5_000),    // Yellow Pressure Plate (50 Silver)
                ShopItem::new(ItemId(849), 1, 1_000),    // Actuator (10 Silver)
                ShopItem::new(ItemId(581), 1, 5_000),    // Inlet Pump (50 Silver)
                ShopItem::new(ItemId(582), 1, 5_000),    // Outlet Pump (50 Silver)
                ShopItem::new(ItemId(583), 1, 20_000),   // 1 Second Timer (2 Gold)
                ShopItem::new(ItemId(584), 1, 20_000),   // 3 Second Timer (2 Gold)
                ShopItem::new(ItemId(585), 1, 20_000),   // 5 Second Timer (2 Gold)
                ShopItem::new(ItemId(2295), 1, 200_000), // Mechanic's Fishing Rod (20 Gold)
            ];
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(1263), 1, 25_000)); // Teleporter (2.5 Gold)
            }
            stock
        }
        228 => {
            // Witch Doctor (NPC 228)
            let mut stock = vec![
                ShopItem::new(ItemId::BLOWGUN, 1, 50_000),         // 5 Gold
                ShopItem::new(ItemId::IMBUING_STATION, 1, 70_000), // 7 Gold
            ];
            // Modern Desktop: sold at night, without a Jungle or progression gate.
            if !conditions.is_daytime {
                stock.push(ShopItem::new(ItemId::PYGMY_NECKLACE, 1, 200_000)); // 20 Gold
            }
            stock
        }
        _ => Vec::new(),
    }
}

/// Resolves the canonical buy price in copper for a catalog shop item using `registry`
/// first and falling back to [`crate::full_catalog::lookup_catalog_item`].
#[inline]
fn resolve_shop_buy_price(item_id: u16, registry: &ItemRegistry) -> i64 {
    let id = ItemId::new(i32::from(item_id));
    if let Some(def) = registry.get(id) {
        if def.value > 0 {
            return i64::from(def.value);
        }
    }
    if let Some(row) = lookup_catalog_item(item_id) {
        if row.value > 0 {
            return i64::from(row.value);
        }
    }
    100
}

/// Returns all canonical Terraria 1.4.5.0 shop items for a `Chest.SetupShop` `shop_id` (`1..=25`)
/// priced using `registry` buy values (falling back to [`crate::full_catalog`]).
pub fn get_catalog_shop_items(shop_id: u8, registry: &ItemRegistry) -> Vec<ShopItem> {
    let Some(item_ids) = lookup_shop_catalog(shop_id) else {
        return Vec::new();
    };
    item_ids
        .iter()
        .map(|&raw_id| {
            let price = resolve_shop_buy_price(raw_id, registry);
            ShopItem::new(ItemId::new(i32::from(raw_id)), 1, price)
        })
        .collect()
}

/// Returns the complete Terraria 1.4.5.0 stock for any Town NPC (`shop_id_for_town_npc`),
/// including Traveling Merchant (`368`) and Skeleton Merchant (`453`), combining all
/// hand-tuned conditional stock from [`get_npc_shop_inventory_with_conditions`] with every
/// additional item from [`crate::shop_catalog::SHOP_CATALOG`] priced via `registry`.
///
/// For the Painter (`NpcId(227)`), this also appends Painter's Decor shop (`shop_id = 25`)
/// so all 25 Terraria 1.4.5.0 shops are accessible through this API.
pub fn get_full_terraria_npc_shop(
    npc_id: NpcId,
    conditions: &ShopConditions,
    registry: &ItemRegistry,
) -> Vec<ShopItem> {
    let mut stock = get_npc_shop_inventory_with_conditions(npc_id, conditions);

    let Some(raw_npc) = i16::try_from(npc_id.0).ok() else {
        return stock;
    };
    let Some(shop_id) = shop_id_for_town_npc(raw_npc) else {
        return stock;
    };

    let mut append_shop = |sid: u8| {
        if let Some(items) = lookup_shop_catalog(sid) {
            for &raw_id in items {
                let id = ItemId::new(i32::from(raw_id));
                if !stock.iter().any(|existing| existing.item.id == id) {
                    let price = resolve_shop_buy_price(raw_id, registry);
                    stock.push(ShopItem::new(id, 1, price));
                }
            }
        }
    };

    append_shop(shop_id);
    if raw_npc == 227 {
        // Painter's secondary Decor shop (shop_id 25)
        append_shop(25);
    }

    stock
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
    if item.is_empty() || item.stack > 9999 {
        return Err("Invalid item");
    }
    if price_copper < 0 {
        return Err("Invalid price");
    }
    if inventory.total_copper_wealth() < price_copper {
        return Err("Not enough coins");
    }

    // Check if inventory has room in hotbar or main storage (slots 0..50)
    let mut target_slot = None;
    for (i, slot) in inventory.slots.iter().enumerate() {
        if slot.is_empty() || (slot.id == item.id && (slot.stack + item.stack <= 9999)) {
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

        let demo_shop = get_npc_shop_inventory(NpcId(38));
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

    #[test]
    fn arms_dealer_unholy_arrow_and_graveyard_shop_rules() {
        // Default (daytime, pre-boss): no Unholy Arrows
        let day_pre = get_npc_shop_inventory(NpcId(19));
        assert!(!day_pre.iter().any(|s| s.item.id == ItemId::UNHOLY_ARROW));

        // Nighttime after EoW/BoC: Unholy Arrows for 40 copper
        let night_evil = ShopConditions {
            is_daytime: false,
            downed_eater_or_brain: true,
            ..Default::default()
        };
        let night_shop = get_npc_shop_inventory_with_conditions(NpcId(19), &night_evil);
        let arrows = night_shop
            .iter()
            .find(|s| s.item.id == ItemId::UNHOLY_ARROW)
            .expect("Night post-evil Arms Dealer sells Unholy Arrows");
        assert_eq!(arrows.price_copper, 40);

        // Daytime in Pre-Hardmode post-evil still omits Unholy Arrows; Hardmode always sells them
        let day_evil = ShopConditions {
            is_daytime: true,
            downed_eater_or_brain: true,
            ..Default::default()
        };
        assert!(
            !get_npc_shop_inventory_with_conditions(NpcId(19), &day_evil)
                .iter()
                .any(|s| s.item.id == ItemId::UNHOLY_ARROW)
        );

        let day_hardmode = ShopConditions {
            is_daytime: true,
            hardmode: true,
            ..Default::default()
        };
        assert!(
            get_npc_shop_inventory_with_conditions(NpcId(19), &day_hardmode)
                .iter()
                .any(|s| s.item.id == ItemId::UNHOLY_ARROW)
        );

        // Graveyard + Skeletron unlocks Quad-Barrel Shotgun (4703)
        let graveyard_skel = ShopConditions {
            in_graveyard: true,
            downed_skeletron: true,
            ..Default::default()
        };
        assert!(
            get_npc_shop_inventory_with_conditions(NpcId(19), &graveyard_skel)
                .iter()
                .any(|s| s.item.id == ItemId(4703) && s.price_copper == 350_000)
        );

        // Graveyard + Hardmode Dryad sells opposing world evil seeds
        let dryad_corrupt_gy = ShopConditions {
            in_graveyard: true,
            hardmode: true,
            crimson_world: false,
            ..Default::default()
        };
        assert!(
            get_npc_shop_inventory_with_conditions(NpcId(20), &dryad_corrupt_gy)
                .iter()
                .any(|s| s.item.id == ItemId(2171))
        );
        let dryad_crimson_gy = ShopConditions {
            in_graveyard: true,
            hardmode: true,
            crimson_world: true,
            ..Default::default()
        };
        assert!(
            get_npc_shop_inventory_with_conditions(NpcId(20), &dryad_crimson_gy)
                .iter()
                .any(|s| s.item.id == ItemId(59))
        );

        // Clothier in Graveyard sells Gravedigger/Funeral/Tragic Umbrella/Victorian Goth items
        let clothier_gy = get_npc_shop_inventory_with_conditions(
            NpcId(54),
            &ShopConditions {
                in_graveyard: true,
                ..Default::default()
            },
        );
        assert!(clothier_gy.iter().any(|s| s.item.id == ItemId(4685)));
        assert!(clothier_gy.iter().any(|s| s.item.id == ItemId(4707)));
    }

    #[test]
    fn buy_shop_item_supports_9999_stack_cap() {
        let mut inv = Inventory::default();
        inv.add_coins(1_000_000);
        inv.slots[0] = Item::new(ItemId::MUSKET_BALL, 9998);

        assert!(buy_shop_item(&mut inv, Item::new(ItemId::MUSKET_BALL, 1), 7).is_ok());
        assert_eq!(inv.slots[0].stack, 9999);
        assert!(inv.slots[1].is_empty());

        // Buying past 9999 rolls into next slot
        assert!(buy_shop_item(&mut inv, Item::new(ItemId::MUSKET_BALL, 1), 7).is_ok());
        assert_eq!(inv.slots[0].stack, 9999);
        assert_eq!(inv.slots[1], Item::new(ItemId::MUSKET_BALL, 1));
    }

    #[test]
    fn dryad_shop_conditions_cover_base_blood_moon_hardmode_and_graveyard() {
        let base = get_npc_shop_inventory_with_conditions(NpcId::DRYAD, &ShopConditions::default());
        for (id, price) in [
            (66, 75),
            (62, 20),
            (27, 20),
            (63, 5_000),
            (1828, 250),
            (114, 50_000),
        ] {
            let entry = base.iter().find(|s| s.item.id == ItemId(id)).unwrap();
            assert_eq!(entry.price_copper, price);
        }
        assert!(!base
            .iter()
            .any(|s| matches!(s.item.id.0, 59 | 67 | 369 | 2171 | 2886)));

        let bm_corrupt = get_npc_shop_inventory_with_conditions(
            NpcId::DRYAD,
            &ShopConditions {
                blood_moon: true,
                crimson_world: false,
                ..Default::default()
            },
        );
        assert!(bm_corrupt
            .iter()
            .any(|s| s.item.id == ItemId(67) && s.price_copper == 100));
        assert!(bm_corrupt
            .iter()
            .any(|s| s.item.id == ItemId(59) && s.price_copper == 500));
        assert!(!bm_corrupt
            .iter()
            .any(|s| s.item.id == ItemId(2886) || s.item.id == ItemId(2171)));

        let bm_crimson = get_npc_shop_inventory_with_conditions(
            NpcId::DRYAD,
            &ShopConditions {
                blood_moon: true,
                crimson_world: true,
                ..Default::default()
            },
        );
        assert!(bm_crimson
            .iter()
            .any(|s| s.item.id == ItemId(2886) && s.price_copper == 100));
        assert!(bm_crimson
            .iter()
            .any(|s| s.item.id == ItemId(2171) && s.price_copper == 500));
        assert!(!bm_crimson
            .iter()
            .any(|s| s.item.id == ItemId(67) || s.item.id == ItemId(59)));

        let hardmode = get_npc_shop_inventory_with_conditions(
            NpcId::DRYAD,
            &ShopConditions {
                hardmode: true,
                ..Default::default()
            },
        );
        assert!(hardmode
            .iter()
            .any(|s| s.item.id == ItemId(369) && s.price_copper == 2_000));
        assert!(!hardmode
            .iter()
            .any(|s| s.item.id == ItemId(59) || s.item.id == ItemId(2171)));

        let hardmode_gy_crimson = get_npc_shop_inventory_with_conditions(
            NpcId::DRYAD,
            &ShopConditions {
                hardmode: true,
                in_graveyard: true,
                crimson_world: true,
                ..Default::default()
            },
        );
        assert!(hardmode_gy_crimson
            .iter()
            .any(|s| s.item.id == ItemId(369) && s.price_copper == 2_000));
        assert!(hardmode_gy_crimson
            .iter()
            .any(|s| s.item.id == ItemId(59) && s.price_copper == 500));
    }

    #[test]
    fn goblin_tinkerer_and_witch_doctor_shop_stock() {
        let default_conditions = ShopConditions::default();

        // Goblin Tinkerer
        let tinkerer_stock =
            get_npc_shop_inventory_with_conditions(NpcId::GOBLIN_TINKERER, &default_conditions);
        assert_eq!(tinkerer_stock.len(), 6);
        assert!(tinkerer_stock
            .iter()
            .any(|s| s.item.id == ItemId::ROCKET_BOOTS && s.price_copper == 50_000));
        assert!(tinkerer_stock
            .iter()
            .any(|s| s.item.id == ItemId::RULER && s.price_copper == 1_000));
        assert!(tinkerer_stock
            .iter()
            .any(|s| s.item.id == ItemId::TINKERERS_WORKSHOP && s.price_copper == 100_000));
        assert!(tinkerer_stock
            .iter()
            .any(|s| s.item.id == ItemId::GRAPPLING_HOOK && s.price_copper == 20_000));
        assert!(tinkerer_stock
            .iter()
            .any(|s| s.item.id == ItemId::TOOLBELT && s.price_copper == 100_000));
        assert!(tinkerer_stock
            .iter()
            .any(|s| s.item.id == ItemId::SPIKY_BALL && s.price_copper == 80));

        // Witch Doctor (default: daytime, not in jungle)
        let wd_day =
            get_npc_shop_inventory_with_conditions(NpcId::WITCH_DOCTOR, &default_conditions);
        assert_eq!(wd_day.len(), 2);
        assert!(wd_day
            .iter()
            .any(|s| s.item.id == ItemId::BLOWGUN && s.price_copper == 50_000));
        assert!(wd_day
            .iter()
            .any(|s| s.item.id == ItemId::IMBUING_STATION && s.price_copper == 70_000));
        assert!(!wd_day.iter().any(|s| s.item.id == ItemId::PYGMY_NECKLACE));

        // Witch Doctor (daytime in jungle)
        let wd_jungle_day = get_npc_shop_inventory_with_conditions(
            NpcId::WITCH_DOCTOR,
            &ShopConditions {
                in_jungle: true,
                ..Default::default()
            },
        );
        assert!(!wd_jungle_day
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE));

        // Witch Doctor (night outside jungle)
        let wd_night = get_npc_shop_inventory_with_conditions(
            NpcId::WITCH_DOCTOR,
            &ShopConditions {
                is_daytime: false,
                in_jungle: false,
                ..Default::default()
            },
        );
        assert!(wd_night
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE && s.price_copper == 200_000));

        // Witch Doctor (night in jungle -> sells Pygmy Necklace for 20 Gold)
        let wd_jungle_night = get_npc_shop_inventory_with_conditions(
            NpcId::WITCH_DOCTOR,
            &ShopConditions {
                is_daytime: false,
                in_jungle: true,
                ..Default::default()
            },
        );
        assert_eq!(wd_jungle_night.len(), 3);
        assert!(wd_jungle_night
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE && s.price_copper == 200_000));
    }

    #[test]
    fn m12_hardmode_shop_stock() {
        let normal = ShopConditions::default();
        let hardmode = ShopConditions {
            hardmode: true,
            ..Default::default()
        };

        // Merchant
        let merch_normal = get_npc_shop_inventory_with_conditions(NpcId::MERCHANT, &normal);
        assert!(!merch_normal.iter().any(|s| s.item.id == ItemId(488)));
        let merch_hm = get_npc_shop_inventory_with_conditions(NpcId::MERCHANT, &hardmode);
        assert!(merch_hm
            .iter()
            .any(|s| s.item.id == ItemId(488) && s.price_copper == 30_000));

        // Arms Dealer
        let arms_normal = get_npc_shop_inventory_with_conditions(NpcId::ARMS_DEALER, &normal);
        assert!(!arms_normal.iter().any(|s| s.item.id == ItemId(534)));
        assert!(!arms_normal.iter().any(|s| s.item.id == ItemId(515)));
        let arms_hm = get_npc_shop_inventory_with_conditions(NpcId::ARMS_DEALER, &hardmode);
        assert!(arms_hm
            .iter()
            .any(|s| s.item.id == ItemId(534) && s.price_copper == 250_000));
        assert!(arms_hm
            .iter()
            .any(|s| s.item.id == ItemId(515) && s.price_copper == 3));
        assert!(arms_hm
            .iter()
            .any(|s| s.item.id == ItemId::UNHOLY_ARROW && s.price_copper == 40));

        // Demolitionist
        let demo_normal = get_npc_shop_inventory_with_conditions(NpcId::DEMOLITIONIST, &normal);
        assert!(!demo_normal.iter().any(|s| s.item.id == ItemId(522)));
        let demo_hm = get_npc_shop_inventory_with_conditions(NpcId::DEMOLITIONIST, &hardmode);
        assert!(demo_hm
            .iter()
            .any(|s| s.item.id == ItemId(522) && s.price_copper == 1_200));

        // Dryad
        let dryad_hm = get_npc_shop_inventory_with_conditions(NpcId::DRYAD, &hardmode);
        assert!(dryad_hm
            .iter()
            .any(|s| s.item.id == ItemId(369) && s.price_copper == 2_000));
    }

    #[test]
    fn m13_mechanic_shop_stock() {
        let normal = ShopConditions::default();
        let hardmode = ShopConditions {
            hardmode: true,
            ..Default::default()
        };

        let mechanic_npc = NpcId(124);

        // Pre-Hardmode stock
        let stock_normal = get_npc_shop_inventory_with_conditions(mechanic_npc, &normal);
        assert_eq!(stock_normal.len(), 21);

        // Wrenches & Wire Cutter (2 Gold each)
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(509) && s.price_copper == 20_000)); // Red Wrench
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(850) && s.price_copper == 20_000)); // Blue Wrench
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(851) && s.price_copper == 20_000)); // Green Wrench
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(3612) && s.price_copper == 20_000)); // Yellow Wrench
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(510) && s.price_copper == 20_000)); // Wire Cutter

        // Wire (5 Silver)
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(530) && s.price_copper == 500));

        // Lever (30 Silver) & Switch (20 Silver)
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(532) && s.price_copper == 3_000));
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(531) && s.price_copper == 2_000));

        // Pressure Plates (50 Silver each)
        for plate_id in [529, 541, 542, 543, 852, 853] {
            assert!(stock_normal
                .iter()
                .any(|s| s.item.id == ItemId(plate_id) && s.price_copper == 5_000));
        }

        // Actuator (10 Silver) & Liquid Pumps (50 Silver each)
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(849) && s.price_copper == 1_000));
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(581) && s.price_copper == 5_000));
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(582) && s.price_copper == 5_000));

        // Timers (2 Gold each)
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(583) && s.price_copper == 20_000));
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(584) && s.price_copper == 20_000));
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(585) && s.price_copper == 20_000));

        // Mechanic's Fishing Rod (20 Gold)
        assert!(stock_normal
            .iter()
            .any(|s| s.item.id == ItemId(2295) && s.price_copper == 200_000));

        // Teleporter NOT present in pre-Hardmode
        assert!(!stock_normal.iter().any(|s| s.item.id == ItemId(1263)));

        // Hardmode stock adds Teleporter (2.5 Gold)
        let stock_hm = get_npc_shop_inventory_with_conditions(mechanic_npc, &hardmode);
        assert_eq!(stock_hm.len(), 22);
        assert!(stock_hm
            .iter()
            .any(|s| s.item.id == ItemId(1263) && s.price_copper == 25_000));
    }

    #[test]
    fn full_terraria_shop_catalog_covers_all_25_shops_631_items_and_24_npcs() {
        use crate::shop_catalog::{SHOP_CATALOG, TERRARIA_SHOP_CATALOG_LEN};

        let registry = ItemRegistry::new();
        assert_eq!(TERRARIA_SHOP_CATALOG_LEN, 25);
        assert_eq!(SHOP_CATALOG.len(), 25);

        let total_items: usize = SHOP_CATALOG.iter().map(|row| row.items.len()).sum();
        assert_eq!(total_items, 631);

        // Every shop 1..=25 resolves with priced items that exist in ItemRegistry
        for shop_id in 1..=25u8 {
            let items = get_catalog_shop_items(shop_id, &registry);
            assert!(
                !items.is_empty(),
                "Catalog shop {shop_id} must contain at least one item"
            );
            for entry in &items {
                assert!(
                    registry.get(entry.item.id).is_some(),
                    "Shop {shop_id} item {} missing from ItemRegistry",
                    entry.item.id.0
                );
                assert!(entry.price_copper > 0);
            }
        }

        // All 24 Town NPCs (including Traveling Merchant 368 & Skeleton Merchant 453) have full stock
        let town_npcs = [
            17, 19, 20, 38, 54, 107, 108, 124, 142, 160, 178, 207, 208, 209, 227, 228, 229, 353,
            368, 453, 550, 588, 633, 663,
        ];
        assert_eq!(town_npcs.len(), 24);
        let cond = ShopConditions::default();
        for npc_id in town_npcs {
            let full = get_full_terraria_npc_shop(NpcId(npc_id), &cond, &registry);
            assert!(
                !full.is_empty(),
                "Town NPC {npc_id} must have full catalog shop items"
            );
        }

        // Merchant full stock preserves bespoke first slot order and expands with catalog items
        let merchant_full = get_full_terraria_npc_shop(NpcId(17), &cond, &registry);
        assert_eq!(merchant_full[0].item.id, ItemId(88)); // Mining Helmet preserved first
        assert_eq!(merchant_full[0].price_copper, 80_000);
        assert!(merchant_full.len() >= 30);

        // Painter (227) includes both shop 15 (paints) and shop 25 (decor paintings)
        let painter_full = get_full_terraria_npc_shop(NpcId(227), &cond, &registry);
        assert!(painter_full.len() >= 36);
        assert!(painter_full.iter().any(|s| s.item.id == ItemId(1071)));
        assert!(painter_full.iter().any(|s| s.item.id == ItemId(1490)));

        // Non-shop NPCs (e.g. Guide 22) remain empty
        assert!(get_full_terraria_npc_shop(NpcId(22), &cond, &registry).is_empty());
    }
}
