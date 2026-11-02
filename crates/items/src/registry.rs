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
            },
        );
    }
}
