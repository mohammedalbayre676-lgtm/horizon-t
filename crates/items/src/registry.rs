//! Item definitions and properties registry.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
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
    }
}
