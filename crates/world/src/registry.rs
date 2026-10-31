//! Data-driven tile and wall property registries.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{Color3b, ItemId, TileId, WallId};

/// Metadata flags defining how a tile behaves in the simulation and renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TileProperties {
    /// Blocks entity movement completely.
    pub solid: bool,
    /// Is a top-solid platform (drop-through possible).
    pub platform: bool,
    /// Light passes through without major attenuation.
    pub transparent: bool,
    /// Light emitted by the tile (RGB color).
    pub light_emission: Color3b,
    /// Can be altered with a hammer (slopes, half-bricks).
    pub hammerable: bool,
    /// Can be mined with a pickaxe.
    pub pickaxe_breakable: bool,
    /// Minimum pickaxe power required to mine (0 = any pickaxe, 50 = meteor, etc.).
    pub min_pick_power: u16,
    /// Item dropped when destroyed.
    pub drop_item: ItemId,
    /// Whether it connects to adjacent tiles with standard framing.
    pub frame_important: bool,
    /// Dust particle spawned on impact/mining.
    pub dust_type: i32,
}

/// Registry mapping `TileId` to `TileProperties`.
#[derive(Default)]
pub struct TileRegistry {
    properties: HashMap<TileId, TileProperties>,
}

impl TileRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            properties: HashMap::new(),
        };
        reg.register_defaults();
        reg
    }

    pub fn register(&mut self, id: TileId, props: TileProperties) {
        self.properties.insert(id, props);
    }

    pub fn get(&self, id: TileId) -> Option<&TileProperties> {
        self.properties.get(&id)
    }

    fn register_defaults(&mut self) {
        // Dirt Block
        self.register(
            TileId::DIRT,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::DIRT_BLOCK,
                frame_important: false,
                dust_type: 0,
            },
        );

        // Stone Block
        self.register(
            TileId::STONE,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::STONE_BLOCK,
                frame_important: false,
                dust_type: 1,
            },
        );

        // Torch
        self.register(
            TileId::TORCH,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::new(255, 240, 180),
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::TORCH,
                frame_important: true,
                dust_type: 6,
            },
        );

        // Wood Platforms
        self.register(
            TileId::PLATFORMS,
            TileProperties {
                solid: false,
                platform: true,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::WOOD,
                frame_important: true,
                dust_type: 7,
            },
        );
    }
}
