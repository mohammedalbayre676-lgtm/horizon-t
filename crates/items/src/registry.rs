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
    }
}
