//! Terraria item system: items, inventories, registries, prefixes, and use behavior.

pub mod equipment;
pub mod full_catalog;
pub mod inventory;
pub mod inventory_slot;
pub mod item;
pub mod item_use_catalog;
pub mod loot;
pub mod reforge;
pub mod registry;
pub mod shop;
pub mod shop_catalog;

pub mod prelude {
    pub use crate::full_catalog::{
        lookup_catalog_item, lookup_research_count, lookup_shimmer_transform, CatalogItemRow,
        ITEM_CATALOG, TERRARIA_ITEM_CATALOG_LEN,
    };
    pub use crate::inventory::{
        EquipmentLoadout, EquipmentStatModifiers, InfoAccessoryFlags, Inventory, SetBonus,
    };
    pub use crate::item::Item;
    pub use crate::item_use_catalog::{
        classify_item_action, lookup_item_use_row, resolve_item_use_profile, CatalogItemUseRow,
        ItemActionKind, ITEM_USE_CATALOG, TERRARIA_ITEM_USE_CATALOG_LEN,
    };
    pub use crate::loot::{
        deerclops_bag_rewards, deerclops_drops, deerclops_master_drops, duke_fishron_bag_rewards,
        duke_fishron_drops, duke_fishron_master_drops, eye_of_cthulhu_bag_rewards,
        eye_of_cthulhu_drops, golem_bag_rewards, golem_drops, golem_master_drops,
        king_slime_bag_rewards, king_slime_drops, king_slime_master_drops, moon_lord_bag_rewards,
        moon_lord_drops, moon_lord_master_drops, open_crate, open_treasure_bag,
        plantera_bag_rewards, plantera_drops, plantera_master_drops, queen_bee_bag_rewards,
        queen_bee_drops, queen_bee_master_drops, skeletron_bag_rewards, skeletron_drops,
        skeletron_master_drops, skeletron_prime_bag_rewards, skeletron_prime_drops,
        skeletron_prime_master_drops, the_destroyer_bag_rewards, the_destroyer_drops,
        the_destroyer_master_drops, the_twins_bag_rewards, the_twins_drops, the_twins_master_drops,
        underworld_demon_drops, underworld_fire_imp_drops, underworld_hellbat_drops,
        underworld_mob_yoyo_drop, wall_of_flesh_bag_rewards, wall_of_flesh_drops,
        wall_of_flesh_master_drops,
    };
    pub use crate::reforge::{
        reforge_cost, roll_reforge_prefix, ItemPrefix, PrefixPool, PrefixStatModifiers,
    };
    pub use crate::registry::{
        bait_power, can_fish_in_lava, fishing_pole_power, is_crate, is_fishing_crate,
        is_quest_fish, ItemDefinition, ItemRegistry,
    };
    pub use crate::shop::{
        buy_shop_item, calculate_sell_value, get_catalog_shop_items, get_full_terraria_npc_shop,
        get_npc_shop_inventory, get_npc_shop_inventory_with_conditions, guide_dialogue_pool,
        nurse_heal_cost, nurse_heal_player, sell_item_from_slot, NursePricingParams,
        ShopConditions, ShopItem,
    };
    pub use crate::shop_catalog::{
        lookup_shop_catalog, shop_id_for_town_npc, CatalogShopRow, SHOP_CATALOG,
        TERRARIA_SHOP_CATALOG_LEN,
    };
}
