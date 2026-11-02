//! Item definitions and properties registry.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use terraria_core::prelude::{ItemId, TileId, WallId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemDefinition {
    pub name: String,
    pub max_stack: i32,
    pub damage: i32,
    pub knockback: f32,
    pub use_time: u32,
    pub use_animation: u32,
    pub auto_reuse: bool,
    pub pickaxe_power: i32,
    pub axe_power: i32,
    pub hammer_power: i32,
    pub creates_tile: Option<TileId>,
    pub creates_wall: Option<WallId>,
    pub consumable: bool,
    pub rare: i32,
    pub value: i32,
    #[serde(default)]
    pub mana: i32,
    #[serde(default)]
    pub shoot: Option<i32>,
    #[serde(default)]
    pub shoot_speed: f32,
    #[serde(default)]
    pub magic: bool,
}

impl Default for ItemDefinition {
    fn default() -> Self {
        Self {
            name: String::new(),
            max_stack: 999,
            damage: 0,
            knockback: 0.0,
            use_time: 15,
            use_animation: 15,
            auto_reuse: false,
            pickaxe_power: 0,
            axe_power: 0,
            hammer_power: 0,
            creates_tile: None,
            creates_wall: None,
            consumable: false,
            rare: 0,
            value: 0,
            mana: 0,
            shoot: None,
            shoot_speed: 0.0,
            magic: false,
        }
    }
}

#[derive(Default)]
pub struct ItemRegistry {
    items: HashMap<ItemId, ItemDefinition>,
}

impl ItemRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            items: HashMap::new(),
        };
        reg.register_defaults();
        reg
    }

    pub fn register(&mut self, id: ItemId, def: ItemDefinition) {
        self.items.insert(id, def);
    }

    pub fn get(&self, id: ItemId) -> Option<&ItemDefinition> {
        self.items.get(&id)
    }

    fn register_defaults(&mut self) {
        self.register(
            ItemId::COPPER_PICKAXE,
            ItemDefinition {
                name: "Copper Pickaxe".to_string(),
                max_stack: 1,
                damage: 4,
                knockback: 1.0,
                use_time: 23,
                use_animation: 23,
                auto_reuse: true,
                pickaxe_power: 35,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 50,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::DIRT_BLOCK,
            ItemDefinition {
                name: "Dirt Block".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::DIRT),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 0,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::STONE_BLOCK,
            ItemDefinition {
                name: "Stone Block".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::STONE),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 0,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::WOOD,
            ItemDefinition {
                name: "Wood".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(30)), // Wood tile
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 0,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::TORCH,
            ItemDefinition {
                name: "Torch".to_string(),
                max_stack: 999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::TORCH),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 6,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::new(350), // Copper Axe
            ItemDefinition {
                name: "Copper Axe".to_string(),
                max_stack: 1,
                damage: 3,
                knockback: 4.5,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 35,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 40,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::new(351), // Copper Broadsword
            ItemDefinition {
                name: "Copper Broadsword".to_string(),
                max_stack: 1,
                damage: 8,
                knockback: 5.0,
                use_time: 22,
                use_animation: 22,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 90,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::new(36), // Work Bench
            ItemDefinition {
                name: "Work Bench".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(18)), // Work Bench tile
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 30,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::new(94), // Wood Platform
            ItemDefinition {
                name: "Wood Platform".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 10,
                use_animation: 10,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(19)), // Wood Platform tile
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 0,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::new(25), // Wood Door
            ItemDefinition {
                name: "Wooden Door".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(10)), // Closed Door tile
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 40,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::new(23), // Gel
            ItemDefinition {
                name: "Gel".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 1,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        // Milestone 6 Items: Boss summon, storage, armor, and accessories
        self.register(
            ItemId::SUSPICIOUS_LOOKING_EYE, // 43
            ItemDefinition {
                name: "Suspicious Looking Eye".to_string(),
                max_stack: 20,
                damage: 0,
                knockback: 0.0,
                use_time: 45,
                use_animation: 45,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 1,
                value: 0,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::HERMES_BOOTS, // 54
            ItemDefinition {
                name: "Hermes Boots".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 10000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::CLOUD_IN_A_BOTTLE, // 53
            ItemDefinition {
                name: "Cloud in a Bottle".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 10000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::BAND_OF_REGENERATION, // 49
            ItemDefinition {
                name: "Band of Regeneration".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 10000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::CHEST, // 48
            ItemDefinition {
                name: "Chest".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(21)), // Chest tile
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 50,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::PIGGY_BANK, // 87
            ItemDefinition {
                name: "Piggy Bank".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(29)), // Piggy Bank tile
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 10000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::DEMONITE_ORE, // 56
            ItemDefinition {
                name: "Demonite Ore".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 10,
                use_animation: 10,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::new(22)), // Demonite Ore tile
                creates_wall: None,
                consumable: true,
                rare: 1,
                value: 400,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::UNHOLY_ARROW, // 47
            ItemDefinition {
                name: "Unholy Arrow".to_string(),
                max_stack: 9999,
                damage: 12,
                knockback: 3.4,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 1,
                value: 8,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::LESSER_HEALING_POTION, // 28
            ItemDefinition {
                name: "Lesser Healing Potion".to_string(),
                max_stack: 30,
                damage: 0,
                knockback: 0.0,
                use_time: 17,
                use_animation: 17,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 60,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        // Armor: Copper
        self.register(
            ItemId::COPPER_HELMET, // 89
            ItemDefinition {
                name: "Copper Helmet".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 450,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::COPPER_CHAINMAIL, // 80
            ItemDefinition {
                name: "Copper Chainmail".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 600,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::COPPER_GREAVES, // 76
            ItemDefinition {
                name: "Copper Greaves".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 350,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        // Armor: Iron
        self.register(
            ItemId::IRON_HELMET, // 90
            ItemDefinition {
                name: "Iron Helmet".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 900,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::IRON_CHAINMAIL, // 81
            ItemDefinition {
                name: "Iron Chainmail".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 1200,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::IRON_GREAVES, // 77
            ItemDefinition {
                name: "Iron Greaves".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 700,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        // Pickaxes: Iron, Silver, Gold
        self.register(
            ItemId::IRON_PICKAXE, // 1
            ItemDefinition {
                name: "Iron Pickaxe".to_string(),
                max_stack: 1,
                damage: 5,
                knockback: 2.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: true,
                pickaxe_power: 40,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 800,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::SILVER_PICKAXE, // 3515
            ItemDefinition {
                name: "Silver Pickaxe".to_string(),
                max_stack: 1,
                damage: 6,
                knockback: 2.5,
                use_time: 19,
                use_animation: 19,
                auto_reuse: true,
                pickaxe_power: 45,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 2000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::GOLD_PICKAXE, // 3521
            ItemDefinition {
                name: "Gold Pickaxe".to_string(),
                max_stack: 1,
                damage: 7,
                knockback: 3.0,
                use_time: 17,
                use_animation: 17,
                auto_reuse: true,
                pickaxe_power: 55,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 5000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        // Grappling Hooks & Materials
        self.register(
            ItemId::GRAPPLING_HOOK, // 84
            ItemDefinition {
                name: "Grappling Hook".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 2000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::CHAIN, // 85
            ItemDefinition {
                name: "Chain".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 20,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::HOOK, // 118
            ItemDefinition {
                name: "Hook".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 1000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::BONE, // 154
            ItemDefinition {
                name: "Bone".to_string(),
                max_stack: 9999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 10,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::DEPTH_METER, // 17
            ItemDefinition {
                name: "Depth Meter".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 2500,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::AMETHYST_HOOK, // 1236
            ItemDefinition {
                name: "Amethyst Hook".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 2000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::DIAMOND_HOOK, // 1241
            ItemDefinition {
                name: "Diamond Hook".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 3,
                value: 10000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::DUAL_HOOK, // 1242
            ItemDefinition {
                name: "Dual Hook".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 4,
                value: 20000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::MINING_HELMET, // 88
            ItemDefinition {
                name: "Mining Helmet".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 80000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::IRON_ANVIL, // 35
            ItemDefinition {
                name: "Iron Anvil".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId(16)),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 5000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::BUG_NET, // 1991
            ItemDefinition {
                name: "Bug Net".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 20,
                use_animation: 20,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 0,
                value: 2500,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::BOMB, // 166
            ItemDefinition {
                name: "Bomb".to_string(),
                max_stack: 99,
                damage: 100,
                knockback: 8.0,
                use_time: 25,
                use_animation: 25,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 300,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::DYNAMITE, // 167
            ItemDefinition {
                name: "Dynamite".to_string(),
                max_stack: 99,
                damage: 250,
                knockback: 10.0,
                use_time: 40,
                use_animation: 40,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 1,
                value: 2000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::GRENADE, // 168
            ItemDefinition {
                name: "Grenade".to_string(),
                max_stack: 99,
                damage: 60,
                knockback: 6.0,
                use_time: 30,
                use_animation: 30,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 75,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::LESSER_MANA_POTION, // 110
            ItemDefinition {
                name: "Lesser Mana Potion".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 17,
                use_animation: 17,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 100,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::WOODEN_DOOR, // 25
            ItemDefinition {
                name: "Wooden Door".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::CLOSED_DOOR),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 40,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::WOODEN_CHAIR, // 34
            ItemDefinition {
                name: "Wooden Chair".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::CHAIR),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 30,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::WOODEN_TABLE, // 36
            ItemDefinition {
                name: "Wooden Table".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: Some(TileId::TABLE),
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 60,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::LIFE_CRYSTAL, // 29
            ItemDefinition {
                name: "Life Crystal".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 30,
                use_animation: 30,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 2,
                value: 15000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        // Milestone 9: Magic Weapons, Fallen Stars, Mana Crystals & Potions
        self.register(
            ItemId::FALLEN_STAR, // 75
            ItemDefinition {
                name: "Fallen Star".to_string(),
                max_stack: 999,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 500,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::MANA_CRYSTAL, // 111
            ItemDefinition {
                name: "Mana Crystal".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 30,
                use_animation: 30,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 1,
                value: 2500,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::MANA_POTION, // 220
            ItemDefinition {
                name: "Mana Potion".to_string(),
                max_stack: 99,
                damage: 0,
                knockback: 0.0,
                use_time: 17,
                use_animation: 17,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 1,
                value: 250,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::SPACE_GUN, // 127
            ItemDefinition {
                name: "Space Gun".to_string(),
                max_stack: 1,
                damage: 17,
                knockback: 0.75,
                use_time: 17,
                use_animation: 17,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 20000,
                mana: 6,
                shoot: Some(20), // Green Laser
                shoot_speed: 10.0,
                magic: true,
            },
        );

        self.register(
            ItemId::WATER_BOLT, // 165
            ItemDefinition {
                name: "Water Bolt".to_string(),
                max_stack: 1,
                damage: 19,
                knockback: 5.0,
                use_time: 17,
                use_animation: 17,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 2,
                value: 10000,
                mana: 10,
                shoot: Some(27), // Water Bolt
                shoot_speed: 4.5,
                magic: true,
            },
        );

        self.register(
            ItemId::VILETHORN, // 64
            ItemDefinition {
                name: "Vilethorn".to_string(),
                max_stack: 1,
                damage: 10,
                knockback: 1.0,
                use_time: 28,
                use_animation: 28,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 10000,
                mana: 10,
                shoot: Some(7), // Vilethorn tip/shaft
                shoot_speed: 32.0,
                magic: true,
            },
        );

        self.register(
            ItemId::MAGIC_MISSILE, // 113
            ItemDefinition {
                name: "Magic Missile".to_string(),
                max_stack: 1,
                damage: 35,
                knockback: 5.0,
                use_time: 18,
                use_animation: 18,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 2,
                value: 25000,
                mana: 14,
                shoot: Some(16), // Controllable Magic Missile
                shoot_speed: 6.0,
                magic: true,
            },
        );

        self.register(
            ItemId::EMERALD_STAFF, // 742
            ItemDefinition {
                name: "Emerald Staff".to_string(),
                max_stack: 1,
                damage: 19,
                knockback: 4.5,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 4000,
                mana: 6,
                shoot: Some(123),
                shoot_speed: 8.0,
                magic: true,
            },
        );

        self.register(
            ItemId::RUBY_STAFF, // 743
            ItemDefinition {
                name: "Ruby Staff".to_string(),
                max_stack: 1,
                damage: 21,
                knockback: 4.75,
                use_time: 28,
                use_animation: 28,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 5000,
                mana: 7,
                shoot: Some(124),
                shoot_speed: 8.5,
                magic: true,
            },
        );

        self.register(
            ItemId::DIAMOND_STAFF, // 744
            ItemDefinition {
                name: "Diamond Staff".to_string(),
                max_stack: 1,
                damage: 23,
                knockback: 5.5,
                use_time: 26,
                use_animation: 26,
                auto_reuse: true,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 6000,
                mana: 8,
                shoot: Some(125),
                shoot_speed: 9.5,
                magic: true,
            },
        );

        // Milestone 9: Advanced Armor Pieces
        self.register(
            ItemId::METEOR_HELMET, // 123
            ItemDefinition {
                name: "Meteor Helmet".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 15000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::METEOR_SUIT, // 124
            ItemDefinition {
                name: "Meteor Suit".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 15000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::METEOR_LEGGINGS, // 125
            ItemDefinition {
                name: "Meteor Leggings".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 1,
                value: 15000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::JUNGLE_HAT, // 228
            ItemDefinition {
                name: "Jungle Hat".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 3,
                value: 45000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::JUNGLE_SHIRT, // 229
            ItemDefinition {
                name: "Jungle Shirt".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 3,
                value: 30000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::JUNGLE_PANTS, // 230
            ItemDefinition {
                name: "Jungle Pants".to_string(),
                max_stack: 1,
                damage: 0,
                knockback: 0.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: false,
                rare: 3,
                value: 30000,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );
    }
}
