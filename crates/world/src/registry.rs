//! Data-driven tile and wall property registries.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use terraria_core::prelude::{Color3b, ItemId, TileId};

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

    /// Registers a tile only if `id` is not already present, preserving all
    /// existing tile properties and test expectations.
    fn register_if_missing(&mut self, id: TileId, props: TileProperties) {
        self.properties.entry(id).or_insert(props);
    }

    pub fn get(&self, id: TileId) -> Option<&TileProperties> {
        self.properties.get(&id)
    }

    pub fn len(&self) -> usize {
        self.properties.len()
    }

    pub fn is_empty(&self) -> bool {
        self.properties.is_empty()
    }

    /// Returns `true` if `tile_id` is a full solid collision block (excluding one-way platforms).
    ///
    /// Uses registered [`TileProperties`] first and falls back to the exact canonical
    /// [`crate::tile_flags_catalog`] table.
    #[inline]
    pub fn is_solid(&self, tile_id: u16) -> bool {
        if let Some(props) = self.properties.get(&TileId(tile_id)) {
            props.solid
        } else {
            crate::tile_flags_catalog::tile_flag_is_solid(tile_id)
                && !crate::tile_flags_catalog::tile_flag_is_solid_top(tile_id)
        }
    }

    /// Returns `true` if `tile_id` is a one-way top-solid platform or tabletop surface
    /// (`Main.tileSolidTop`, covering all 80 canonical platforms, tables, work benches,
    /// anvils, bookcases, dressers, pianos, crates, planter boxes, and critter cages).
    #[inline]
    pub fn is_platform(&self, tile_id: u16) -> bool {
        self.properties
            .get(&TileId(tile_id))
            .is_some_and(|props| props.platform)
            || crate::tile_flags_catalog::tile_flag_is_solid_top(tile_id)
    }

    /// Alias for [`Self::is_platform`] matching Terraria's `Main.tileSolidTop` flag.
    #[inline]
    pub fn is_solid_top(&self, tile_id: u16) -> bool {
        self.is_platform(tile_id)
    }

    /// Returns `true` if `tile_id` blocks light propagation (`Main.tileBlockLight`).
    ///
    /// Uses registered [`TileProperties`] first (`!transparent`) and falls back to
    /// [`crate::tile_flags_catalog::tile_flag_blocks_light`].
    #[inline]
    pub fn blocks_light(&self, tile_id: u16) -> bool {
        if let Some(props) = self.properties.get(&TileId(tile_id)) {
            !props.transparent
        } else {
            crate::tile_flags_catalog::tile_flag_blocks_light(tile_id)
        }
    }

    /// Returns `true` if `tile_id` is cut/broken by melee weapon swings (`Main.tileCut`).
    #[inline]
    pub fn is_cut(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_cut(tile_id)
    }

    /// Returns `true` if `tile_id` is destroyed on contact with Lava (`Main.tileLavaDeath`).
    #[inline]
    pub fn is_lava_death(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_lava_death(tile_id)
    }

    /// Returns `true` if `tile_id` is destroyed on contact with Water (`Main.tileWaterDeath`).
    #[inline]
    pub fn is_water_death(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_water_death(tile_id)
    }

    /// Returns `true` if `tile_id` is a bouncy surface (`Main.tileBouncy`, e.g. Pink Slime Block `371`).
    #[inline]
    pub fn is_bouncy(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_bouncy(tile_id)
    }

    /// Returns `true` if `tile_id` breaks in a single pickaxe hit (`Main.tileNoFail`).
    #[inline]
    pub fn is_no_fail(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_no_fail(tile_id)
    }

    /// Returns `true` if `tile_id` is a climbable rope tile (`Main.tileRope`).
    #[inline]
    pub fn is_rope(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_rope(tile_id)
    }

    /// Returns `true` if `tile_id` is highlighted by Spelunker effects (`Main.tileSpelunker`).
    #[inline]
    pub fn is_spelunker(&self, tile_id: u16) -> bool {
        crate::tile_flags_catalog::tile_flag_is_spelunker(tile_id)
    }

    fn register_defaults(&mut self) {
        for (id, drop, power) in [
            (23, 2, 0),
            (25, 61, 65),
            (37, 116, 50),
            (199, 2, 0),
            (203, 836, 65),
            (204, 880, 55),
        ] {
            self.register(
                TileId(id),
                TileProperties {
                    solid: true,
                    pickaxe_breakable: true,
                    hammerable: true,
                    min_pick_power: power,
                    drop_item: ItemId(drop),
                    ..Default::default()
                },
            );
        }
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

        // Milestone 11: Jungle, Hive & Crafting Stations
        self.register(
            TileId::JUNGLE_GRASS,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(176), // Mud Block
                frame_important: false,
                dust_type: 40,
            },
        );

        self.register(
            TileId::JUNGLE_PLANTS,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::NONE,
                frame_important: true,
                dust_type: 40,
            },
        );

        self.register(
            TileId::JUNGLE_THORNS,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::NONE,
                frame_important: false,
                dust_type: 40,
            },
        );

        self.register(
            TileId::LOOM,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(332), // Loom
                frame_important: true,
                dust_type: 7,
            },
        );

        self.register(
            TileId::TINKERERS_WORKSHOP,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::TINKERERS_WORKSHOP,
                frame_important: true,
                dust_type: 7,
            },
        );

        self.register(
            TileId::SOLIDIFIER,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::SOLIDIFIER,
                frame_important: true,
                dust_type: 1,
            },
        );

        self.register(
            TileId::HIVE,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::HIVE_BLOCK,
                frame_important: false,
                dust_type: 152,
            },
        );

        self.register(
            TileId::DYE_VAT,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(1110), // Dye Vat
                frame_important: true,
                dust_type: 7,
            },
        );

        self.register(
            TileId::HONEY_BLOCK,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::HONEY_BLOCK,
                frame_important: false,
                dust_type: 152,
            },
        );

        self.register(
            TileId::CRISPY_HONEY_BLOCK,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(1126), // Crispy Honey Block
                frame_important: false,
                dust_type: 152,
            },
        );

        self.register(
            TileId::LARVA,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::NONE,
                frame_important: true,
                dust_type: 152,
            },
        );

        self.register(
            TileId::IMBUING_STATION,
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::IMBUING_STATION,
                frame_important: true,
                dust_type: 7,
            },
        );

        self.register(
            TileId::LIVING_MAHOGANY,
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(620), // Rich Mahogany
                frame_important: false,
                dust_type: 7,
            },
        );

        // Milestone 12: Underworld, Hellstone, Hardmode Ores, Anvils, Forges & Hallow
        self.register(
            TileId(58),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 65,
                drop_item: ItemId(174), // Hellstone
                frame_important: false,
                dust_type: 6,
            },
        );

        self.register(
            TileId(77),
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(221), // Hellforge
                frame_important: true,
                dust_type: 6,
            },
        );

        self.register(
            TileId(107),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 100,
                drop_item: ItemId(364), // Cobalt Ore
                frame_important: false,
                dust_type: 48,
            },
        );

        self.register(
            TileId(221),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 100,
                drop_item: ItemId(1104), // Palladium Ore
                frame_important: false,
                dust_type: 144,
            },
        );

        self.register(
            TileId(108),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 110,
                drop_item: ItemId(365), // Mythril Ore
                frame_important: false,
                dust_type: 49,
            },
        );

        self.register(
            TileId(222),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 110,
                drop_item: ItemId(1105), // Orichalcum Ore
                frame_important: false,
                dust_type: 145,
            },
        );

        self.register(
            TileId(111),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 150,
                drop_item: ItemId(366), // Adamantite Ore
                frame_important: false,
                dust_type: 50,
            },
        );

        self.register(
            TileId(223),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 150,
                drop_item: ItemId(1106), // Titanium Ore
                frame_important: false,
                dust_type: 146,
            },
        );

        self.register(
            TileId(134),
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(525), // Mythril Anvil
                frame_important: true,
                dust_type: 7,
            },
        );

        self.register(
            TileId(133),
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(524), // Adamantite Forge
                frame_important: true,
                dust_type: 6,
            },
        );

        self.register(
            TileId(412),
            TileProperties {
                solid: false,
                platform: false,
                transparent: true,
                light_emission: Color3b::BLACK,
                hammerable: false,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(3549), // Ancient Manipulator
                frame_important: true,
                dust_type: 7,
            },
        );

        self.register(
            TileId(109),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId::DIRT_BLOCK, // Hallowed Grass drops Dirt
                frame_important: false,
                dust_type: 116,
            },
        );

        self.register(
            TileId(117),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 65,
                drop_item: ItemId(409), // Pearlstone Block
                frame_important: false,
                dust_type: 116,
            },
        );

        self.register(
            TileId(112),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(408), // Pearlsand Block
                frame_important: false,
                dust_type: 116,
            },
        );

        self.register(
            TileId(116),
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::BLACK,
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(408), // Pearlsand Block
                frame_important: false,
                dust_type: 116,
            },
        );

        // Overhaul: Complete Terraria 1.4.5.0 terrain, falling blocks, ambient objects,
        // biome caves, Hardmode jungle, Cracked Dungeon Bricks, Pylons & Aetherium.
        for (id, drop, min_pick, dust) in [
            (2u16, ItemId::DIRT_BLOCK, 0u16, 2), // Forest Grass
            (30, ItemId::WOOD, 0, 7),            // Wood Block
            (53, ItemId(169), 0, 32),            // Sand Block
            (57, ItemId(172), 0, 36),            // Ash Block
            (59, ItemId(176), 0, 0),             // Mud Block
            (123, ItemId(424), 0, 53),           // Silt Block
            (147, ItemId(593), 0, 51),           // Snow Block
            (161, ItemId(664), 0, 80),           // Ice Block
            (163, ItemId(664), 0, 14),           // Purple Ice Block
            (164, ItemId(664), 0, 116),          // Pink Ice Block
            (191, ItemId::WOOD, 0, 7),           // Living Wood
            (192, ItemId::NONE, 0, 40),          // Leaf Block
            (200, ItemId(664), 0, 117),          // Red Ice Block
            (224, ItemId(1103), 0, 51),          // Slush Block
            (226, ItemId(1101), 210, 148),       // Lihzahrd Brick
            (234, ItemId(1246), 0, 117),         // Crimsand Block
            (367, ItemId(3081), 0, 236),         // Marble Block
            (368, ItemId(3086), 0, 240),         // Granite Block
            (481, ItemId::NONE, 0, 1),           // Cracked Blue Dungeon Brick
            (482, ItemId::NONE, 0, 1),           // Cracked Green Dungeon Brick
            (483, ItemId::NONE, 0, 1),           // Cracked Pink Dungeon Brick
            (618, ItemId(4090), 0, 32),          // Shell Pile
            (659, ItemId(5349), 0, 306),         // Aetherium Block
        ] {
            self.register(
                TileId(id),
                TileProperties {
                    solid: true,
                    platform: false,
                    transparent: false,
                    light_emission: Color3b::BLACK,
                    hammerable: true,
                    pickaxe_breakable: true,
                    min_pick_power: min_pick,
                    drop_item: drop,
                    frame_important: false,
                    dust_type: dust,
                },
            );
        }

        // Emissive solid tiles
        self.register(
            TileId(70), // Glowing Mushroom Grass
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::new(38, 89, 217),
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 0,
                drop_item: ItemId(176), // Mud Block
                frame_important: false,
                dust_type: 41,
            },
        );

        self.register(
            TileId(211), // Chlorophyte Ore
            TileProperties {
                solid: true,
                platform: false,
                transparent: false,
                light_emission: Color3b::new(46, 166, 56),
                hammerable: true,
                pickaxe_breakable: true,
                min_pick_power: 200,
                drop_item: ItemId(947), // Chlorophyte Ore
                frame_important: false,
                dust_type: 128,
            },
        );

        // Non-solid ambient, utility, and progression objects
        for (id, drop, frame_important, light, dust) in [
            (28u16, ItemId::TORCH, true, Color3b::BLACK, 1), // Pots
            (51, ItemId(150), false, Color3b::BLACK, 31),    // Cobweb
            (71, ItemId(183), true, Color3b::new(25, 65, 160), 41), // Glowing Mushrooms
            (129, ItemId(502), true, Color3b::new(140, 89, 217), 68), // Crystal Shards
            (215, ItemId(966), true, Color3b::new(242, 166, 77), 6), // Campfire
            (236, ItemId(1291), true, Color3b::new(153, 191, 51), 157), // Life Fruit
            (238, ItemId::NONE, true, Color3b::new(217, 77, 179), 166), // Plantera's Bulb
            (314, ItemId(2340), true, Color3b::BLACK, 1),    // Minecart Track
            (597, ItemId(4876), true, Color3b::new(115, 191, 242), 15), // Teleportation Pylons
        ] {
            self.register(
                TileId(id),
                TileProperties {
                    solid: false,
                    platform: false,
                    transparent: true,
                    light_emission: light,
                    hammerable: false,
                    pickaxe_breakable: true,
                    min_pick_power: 0,
                    drop_item: drop,
                    frame_important,
                    dust_type: dust,
                },
            );
        }

        self.register_parity_tiles();
        self.register_full_catalog_tiles();
    }

    /// Expands the tile registry across core Terraria 1.4.5.0 terrain, ores, gems,
    /// bricks, woods, crafting stations, furniture, herbs, lighting, traps, wiring,
    /// liquid-reaction blocks, and Aether/Shimmer tiles using `register_if_missing`.
    fn register_parity_tiles(&mut self) {
        use crate::tile_framing::is_frame_important;

        // 1. Opaque solid terrain, ores, gems, bricks, biome blocks, woods & liquid-reaction blocks
        for (id, drop, min_pick, light, dust) in [
            // Pre-Hardmode & Hardmode Ores
            (6u16, 11i32, 0u16, Color3b::BLACK, 8i32), // Iron Ore
            (7, 12, 0, Color3b::BLACK, 9),             // Copper Ore
            (8, 13, 0, Color3b::BLACK, 10),            // Gold Ore
            (9, 14, 0, Color3b::BLACK, 11),            // Silver Ore
            (22, 56, 55, Color3b::new(30, 15, 55), 14), // Demonite Ore
            (166, 699, 0, Color3b::BLACK, 81),         // Tin Ore
            (167, 700, 0, Color3b::BLACK, 82),         // Lead Ore
            (168, 701, 0, Color3b::BLACK, 83),         // Tungsten Ore
            (169, 702, 0, Color3b::BLACK, 84),         // Platinum Ore
            (404, 3347, 65, Color3b::BLACK, 32),       // Desert Fossil
            (407, 3380, 65, Color3b::BLACK, 32),       // Sturdy Fossil Ore
            (408, 3460, 0, Color3b::new(110, 230, 210), 229), // Luminite Ore
            // Embedded Stone Gems
            (63, 177, 0, Color3b::BLACK, 59),   // Sapphire
            (64, 178, 0, Color3b::BLACK, 60),   // Ruby
            (65, 179, 0, Color3b::BLACK, 61),   // Emerald
            (66, 180, 0, Color3b::BLACK, 64),   // Topaz
            (67, 181, 0, Color3b::BLACK, 62),   // Amethyst
            (68, 182, 0, Color3b::BLACK, 63),   // Diamond
            (566, 4646, 0, Color3b::BLACK, 64), // Amber Stone Block
            // Pre-HM, Dungeon, HM, Temple, Lunar, Ancient & Shimmer Bricks
            (38, 129, 0, Color3b::BLACK, 1),             // Gray Brick
            (39, 131, 0, Color3b::BLACK, 12),            // Red Brick
            (41, 134, 65, Color3b::BLACK, 29),           // Blue Dungeon Brick
            (43, 137, 65, Color3b::BLACK, 30),           // Green Dungeon Brick
            (44, 139, 65, Color3b::BLACK, 28),           // Pink Dungeon Brick
            (45, 141, 0, Color3b::BLACK, 10),            // Gold Brick
            (46, 143, 0, Color3b::BLACK, 11),            // Silver Brick
            (47, 145, 0, Color3b::BLACK, 9),             // Copper Brick
            (75, 192, 0, Color3b::BLACK, 37),            // Obsidian Brick
            (76, 214, 0, Color3b::new(110, 40, 15), 6),  // Hellstone Brick
            (118, 412, 0, Color3b::BLACK, 51),           // Pearlstone Brick
            (119, 413, 0, Color3b::BLACK, 1),            // Iridescent Brick
            (120, 414, 0, Color3b::BLACK, 0),            // Mudstone Brick
            (121, 415, 0, Color3b::BLACK, 48),           // Cobalt Brick
            (122, 416, 0, Color3b::BLACK, 49),           // Mythril Brick
            (140, 577, 0, Color3b::new(40, 20, 75), 14), // Demonite Brick
            (145, 586, 0, Color3b::BLACK, 12),           // Candy Cane Block
            (146, 591, 0, Color3b::BLACK, 40),           // Green Candy Cane Block
            (148, 594, 0, Color3b::BLACK, 51),           // Snow Brick
            (150, 604, 0, Color3b::BLACK, 50),           // Adamantite Beam
            (151, 607, 0, Color3b::BLACK, 32),           // Sandstone Brick
            (152, 609, 0, Color3b::BLACK, 14),           // Ebonstone Brick
            (153, 611, 0, Color3b::BLACK, 12),           // Red Stucco
            (154, 612, 0, Color3b::BLACK, 32),           // Yellow Stucco
            (155, 613, 0, Color3b::BLACK, 40),           // Green Stucco
            (156, 614, 0, Color3b::BLACK, 1),            // Gray Stucco
            (160, 662, 0, Color3b::new(185, 185, 220), 66), // Rainbow Brick
            (175, 717, 0, Color3b::BLACK, 81),           // Tin Brick
            (176, 718, 0, Color3b::BLACK, 83),           // Tungsten Brick
            (177, 719, 0, Color3b::BLACK, 84),           // Platinum Brick
            (202, 824, 0, Color3b::BLACK, 10),           // Sunplate Block
            (206, 883, 0, Color3b::BLACK, 80),           // Ice Brick
            (248, 1589, 0, Color3b::BLACK, 144),         // Palladium Column
            (249, 1591, 0, Color3b::BLACK, 145),         // Bubblegum Block
            (250, 1593, 0, Color3b::BLACK, 146),         // Titanstone Block
            (273, 2119, 0, Color3b::BLACK, 1),           // Stone Slab
            (274, 2120, 0, Color3b::BLACK, 32),          // Sandstone Slab
            (284, 2173, 0, Color3b::BLACK, 9),           // Copper Plating
            (325, 2692, 0, Color3b::BLACK, 81),          // Tin Plating
            (346, 2792, 0, Color3b::BLACK, 128),         // Chlorophyte Brick
            (347, 2793, 0, Color3b::new(85, 25, 30), 117), // Crimtane Brick
            (348, 2794, 0, Color3b::BLACK, 172),         // Shroomite Plating
            (350, 2860, 0, Color3b::BLACK, 226),         // Martian Conduit Plating
            (370, 3100, 0, Color3b::new(110, 45, 20), 6), // Meteorite Brick
            (409, 3461, 0, Color3b::new(90, 200, 185), 229), // Luminite Brick
            (415, 3573, 0, Color3b::new(240, 145, 55), 6), // Solar Fragment Block
            (416, 3574, 0, Color3b::new(55, 215, 175), 229), // Vortex Fragment Block
            (417, 3575, 0, Color3b::new(220, 85, 225), 242), // Nebula Fragment Block
            (418, 3576, 0, Color3b::new(75, 185, 245), 187), // Stardust Fragment Block
            (472, 3951, 0, Color3b::BLACK, 8),           // Iron Brick
            (473, 3953, 0, Color3b::BLACK, 82),          // Lead Brick
            (478, 4050, 0, Color3b::BLACK, 117),         // Crimstone Brick
            (479, 4051, 0, Color3b::BLACK, 32),          // Smooth Sandstone
            (500, 4229, 0, Color3b::new(225, 130, 45), 6), // Solar Brick
            (501, 4230, 0, Color3b::new(50, 200, 165), 229), // Vortex Brick
            (502, 4231, 0, Color3b::new(205, 75, 215), 242), // Nebula Brick
            (503, 4232, 0, Color3b::new(70, 175, 235), 187), // Stardust Brick
            (667, 5398, 0, Color3b::new(145, 95, 220), 306), // Aetherium Brick
            (669, 5401, 0, Color3b::BLACK, 1),           // Lunar Rust Brick
            (670, 5402, 0, Color3b::BLACK, 1),           // Dark Celestial Brick
            (671, 5403, 0, Color3b::BLACK, 1),           // Astra Brick
            (672, 5404, 0, Color3b::BLACK, 1),           // Cosmic Ember Brick
            (673, 5405, 0, Color3b::BLACK, 1),           // Cryocore Brick
            (674, 5406, 0, Color3b::BLACK, 1),           // Mercury Brick
            (675, 5407, 0, Color3b::BLACK, 1),           // Star Royale Brick
            (676, 5408, 0, Color3b::BLACK, 1),           // Heavenforge Brick
            (680, 5423, 0, Color3b::BLACK, 10),          // Ancient Gold Brick
            (681, 5425, 0, Color3b::BLACK, 11),          // Ancient Silver Brick
            (682, 5427, 0, Color3b::BLACK, 9),           // Ancient Copper Brick
            (683, 5433, 0, Color3b::BLACK, 37),          // Ancient Obsidian Brick
            (684, 5435, 0, Color3b::BLACK, 6),           // Ancient Hellstone Brick
            (685, 5429, 0, Color3b::BLACK, 48),          // Ancient Cobalt Brick
            (686, 5431, 0, Color3b::BLACK, 49),          // Ancient Mythril Brick
            (735, 5733, 0, Color3b::BLACK, 116),         // Hallowed Brick
            // Biome Soils, Grasses, Sandstones, Hardened Sands, Clouds, Mosses & Shell Pile
            (40, 133, 0, Color3b::BLACK, 12),    // Clay Block
            (56, 173, 55, Color3b::BLACK, 37),   // Obsidian (water+lava)
            (179, 3, 0, Color3b::BLACK, 40),     // Green Moss Stone
            (180, 3, 0, Color3b::BLACK, 7),      // Brown Moss Stone
            (181, 3, 0, Color3b::BLACK, 12),     // Red Moss Stone
            (182, 3, 0, Color3b::BLACK, 59),     // Blue Moss Stone
            (183, 3, 0, Color3b::BLACK, 62),     // Purple Moss Stone
            (189, 751, 0, Color3b::BLACK, 16),   // Cloud
            (193, 762, 0, Color3b::BLACK, 4),    // Slime Block
            (194, 766, 0, Color3b::BLACK, 26),   // Bone Block
            (195, 763, 0, Color3b::BLACK, 117),  // Flesh Block
            (196, 765, 0, Color3b::BLACK, 16),   // Rain Cloud
            (197, 767, 0, Color3b::BLACK, 80),   // Frozen Slime Block
            (198, 775, 0, Color3b::BLACK, 1),    // Asphalt Block
            (251, 1725, 0, Color3b::BLACK, 189), // Pumpkin Block
            (252, 1727, 0, Color3b::BLACK, 32),  // Hay Block
            (315, 2435, 0, Color3b::BLACK, 32),  // Coralstone Block
            (327, 2694, 0, Color3b::new(215, 95, 35), 6), // Lavafall Block
            (345, 2787, 0, Color3b::BLACK, 152), // Honeyfall Block
            (357, 3066, 0, Color3b::BLACK, 236), // Smooth Marble Block
            (369, 3087, 0, Color3b::BLACK, 240), // Smooth Granite Block
            (371, 3113, 0, Color3b::BLACK, 242), // Pink Slime Block
            (381, 3, 0, Color3b::new(210, 70, 25), 6), // Lava Moss Stone
            (385, 3234, 0, Color3b::BLACK, 68),  // Crystal Block
            (396, 3271, 0, Color3b::BLACK, 32),  // Sandstone Block
            (397, 3272, 0, Color3b::BLACK, 32),  // Hardened Sand Block
            (398, 3274, 0, Color3b::BLACK, 14),  // Hardened Ebonsand
            (399, 3275, 0, Color3b::BLACK, 117), // Hardened Crimsand
            (400, 3276, 0, Color3b::BLACK, 14),  // Ebonsandstone Block
            (401, 3277, 0, Color3b::BLACK, 117), // Crimsandstone Block
            (402, 3338, 0, Color3b::BLACK, 116), // Hardened Pearlsand
            (403, 3339, 0, Color3b::BLACK, 116), // Pearlsandstone Block
            (421, 3609, 0, Color3b::BLACK, 1),   // Conveyor Belt (CW)
            (422, 3610, 0, Color3b::BLACK, 1),   // Conveyor Belt (CCW)
            (458, 3754, 0, Color3b::BLACK, 32),  // Sandfall Block
            (459, 3755, 0, Color3b::BLACK, 51),  // Snowfall Block
            (460, 3756, 0, Color3b::BLACK, 51),  // Snow Cloud
            (477, 2, 0, Color3b::BLACK, 2),      // Mowed Forest Grass
            (492, 2, 0, Color3b::BLACK, 116),    // Mowed Hallowed Grass
            (495, 4090, 0, Color3b::BLACK, 32),  // Shell Pile (1.4.5.0 ID)
            (534, 3, 0, Color3b::new(60, 220, 80), 40), // Krypton Moss Stone
            (536, 3, 0, Color3b::new(50, 175, 235), 59), // Xenon Moss Stone
            (539, 3, 0, Color3b::new(235, 70, 175), 242), // Argon Moss Stone
            (625, 3, 0, Color3b::new(155, 65, 240), 62), // Neon Moss Stone
            (627, 3, 0, Color3b::new(200, 200, 235), 66), // Helium Moss Stone
            (633, 172, 0, Color3b::BLACK, 36),   // Ash Grass
            (661, 176, 0, Color3b::BLACK, 14),   // Corrupt Jungle Grass
            (662, 176, 0, Color3b::BLACK, 117),  // Crimson Jungle Grass
            (666, 5395, 0, Color3b::BLACK, 0),   // Poo Block
            (687, 5439, 0, Color3b::new(210, 70, 25), 6), // Lava Moss Block
            (688, 5440, 0, Color3b::new(235, 70, 175), 242), // Argon Moss Block
            (689, 5441, 0, Color3b::new(60, 220, 80), 40), // Krypton Moss Block
            (690, 5442, 0, Color3b::new(50, 175, 235), 59), // Xenon Moss Block
            (691, 5443, 0, Color3b::new(155, 65, 240), 62), // Neon Moss Block
            (692, 5444, 0, Color3b::new(200, 200, 235), 66), // Helium Moss Block
            (708, 5493, 0, Color3b::new(160, 110, 240), 306), // Shimmerfall Block
            (717, 5569, 0, Color3b::new(210, 90, 30), 6), // Lava Cloud
            (718, 5570, 0, Color3b::new(200, 195, 110), 15), // Star Cloud
            (719, 5571, 0, Color3b::new(180, 180, 220), 66), // Rainbow Cloud
            (722, 5622, 0, Color3b::new(235, 225, 120), 15), // Fallen Star Block
            // Biome Woods & Leaves
            (157, 619, 0, Color3b::BLACK, 14),  // Ebonwood
            (158, 620, 0, Color3b::BLACK, 7),   // Rich Mahogany
            (159, 621, 0, Color3b::BLACK, 7),   // Pearlwood
            (208, 911, 0, Color3b::BLACK, 117), // Shadewood
            (253, 1729, 0, Color3b::BLACK, 7),  // Spooky Wood
            (311, 2260, 0, Color3b::BLACK, 7),  // Dynasty Wood
            (321, 2503, 0, Color3b::BLACK, 7),  // Boreal Wood
            (322, 2504, 0, Color3b::BLACK, 7),  // Palm Wood
            (384, 0, 0, Color3b::BLACK, 40),    // Living Mahogany Leaf
            (562, 4564, 0, Color3b::BLACK, 40), // Bamboo
            (635, 5215, 0, Color3b::BLACK, 36), // Ash Wood
            (734, 5710, 0, Color3b::BLACK, 7),  // Feywood
            // Gemspark Blocks (lit)
            (262, 1970, 0, Color3b::new(185, 80, 240), 62), // Amethyst Gemspark
            (263, 1971, 0, Color3b::new(240, 210, 65), 64), // Topaz Gemspark
            (264, 1972, 0, Color3b::new(65, 120, 245), 59), // Sapphire Gemspark
            (265, 1973, 0, Color3b::new(65, 235, 110), 61), // Emerald Gemspark
            (266, 1974, 0, Color3b::new(240, 65, 80), 60),  // Ruby Gemspark
            (267, 1975, 0, Color3b::new(235, 245, 255), 63), // Diamond Gemspark
            (268, 1976, 0, Color3b::new(240, 145, 50), 64), // Amber Gemspark
            // Solid Active Wiring, Traps & Teleporter
            (130, 511, 0, Color3b::BLACK, 1), // Active Stone Block
            (137, 539, 0, Color3b::BLACK, 1), // Traps (Dart/Flame/Spear/Spiky)
            (235, 1263, 0, Color3b::new(70, 120, 180), 1), // Teleporter
            (443, 3722, 0, Color3b::BLACK, 1), // Geyser Trap
        ] {
            self.register_if_missing(
                TileId(id),
                TileProperties {
                    solid: true,
                    platform: false,
                    transparent: false,
                    light_emission: light,
                    hammerable: true,
                    pickaxe_breakable: true,
                    min_pick_power: min_pick,
                    drop_item: ItemId(drop),
                    frame_important: is_frame_important(id),
                    dust_type: dust,
                },
            );
        }

        // 2. Solid transparent blocks, closed doors/gates, spikes & boulders
        for (id, drop, hammerable, light, dust) in [
            (10u16, 25i32, false, Color3b::BLACK, 7i32), // Closed Door
            (48, 147, false, Color3b::BLACK, 1),         // Dungeon Spikes
            (54, 170, true, Color3b::BLACK, 13),         // Glass
            (138, 540, false, Color3b::BLACK, 1),        // Boulder
            (162, 0, false, Color3b::BLACK, 80),         // Thin Ice
            (232, 1150, false, Color3b::BLACK, 7),       // Wooden Spikes
            (387, 3239, false, Color3b::BLACK, 7),       // Closed Trapdoor
            (388, 3240, false, Color3b::BLACK, 7),       // Closed Tall Gate
            (444, 5066, false, Color3b::BLACK, 152),     // Hanging Bee Hive
            (507, 4277, true, Color3b::new(165, 145, 70), 13), // Gold Starry Block
            (508, 4278, true, Color3b::new(75, 125, 200), 13), // Blue Starry Block
            (541, 4392, true, Color3b::BLACK, 261),      // Echo Block
            (546, 4422, true, Color3b::BLACK, 1),        // Grate
            (664, 5383, false, Color3b::BLACK, 242),     // Bouncy Boulder
            (665, 5384, false, Color3b::new(180, 40, 90), 12), // Life Crystal Boulder
            (711, 5514, false, Color3b::new(180, 180, 220), 66), // Rainbow Boulder
            (713, 5520, false, Color3b::new(210, 80, 30), 6), // Lava Boulder
            (714, 5521, false, Color3b::BLACK, 31),      // Spider Boulder
        ] {
            self.register_if_missing(
                TileId(id),
                TileProperties {
                    solid: true,
                    platform: false,
                    transparent: true,
                    light_emission: light,
                    hammerable,
                    pickaxe_breakable: true,
                    min_pick_power: 0,
                    drop_item: ItemId(drop),
                    frame_important: is_frame_important(id),
                    dust_type: dust,
                },
            );
        }

        // 3. Top-solid platforms, planter boxes, placed metal bars & flat-top furniture
        for (id, drop, hammerable, dust) in [
            (14u16, 32i32, false, 7i32), // Tables
            (18, 36, false, 7),          // Work Bench
            (87, 333, false, 7),         // Pianos
            (88, 334, false, 7),         // Dressers
            (101, 354, false, 7),        // Bookcases
            (239, 20, false, 1),         // Placed Metal Bars
            (380, 3215, false, 7),       // Planter Boxes
            (427, 3622, true, 12),       // Red Team Platform
            (435, 3638, true, 40),       // Green Team Platform
            (436, 3639, true, 59),       // Blue Team Platform
            (437, 3640, true, 64),       // Yellow Team Platform
            (438, 3641, true, 242),      // Pink Team Platform
            (439, 3642, true, 51),       // White Team Platform
            (469, 32, false, 7),         // Tables2
            (487, 4064, false, 7),       // Picnic Table
        ] {
            self.register_if_missing(
                TileId(id),
                TileProperties {
                    solid: false,
                    platform: true,
                    transparent: true,
                    light_emission: Color3b::BLACK,
                    hammerable,
                    pickaxe_breakable: true,
                    min_pick_power: 0,
                    drop_item: ItemId(drop),
                    frame_important: is_frame_important(id),
                    dust_type: dust,
                },
            );
        }

        // 4. Crafting Stations, Buff Furniture, Storage, Doors, Lighting, Herbs, Banners & Wiring
        for (id, drop, pickable, min_pick, light, dust) in [
            // Core & Specialty Crafting Stations
            (13u16, 31i32, true, 0u16, Color3b::BLACK, 13i32), // Placed Bottles
            (16, 35, true, 0, Color3b::BLACK, 1),              // Iron/Lead Anvil
            (17, 33, true, 0, Color3b::new(210, 140, 70), 1),  // Furnace
            (26, 0, false, 0, Color3b::new(105, 45, 115), 14), // Demon/Crimson Altar
            (94, 352, true, 0, Color3b::BLACK, 7),             // Keg
            (96, 345, true, 0, Color3b::new(190, 125, 60), 1), // Cooking Pot
            (106, 363, true, 0, Color3b::BLACK, 7),            // Sawmill
            (125, 487, true, 0, Color3b::new(90, 140, 220), 68), // Crystal Ball
            (217, 995, true, 0, Color3b::BLACK, 1),            // Blend-O-Matic
            (218, 996, true, 0, Color3b::BLACK, 1),            // Meat Grinder
            (219, 997, true, 0, Color3b::BLACK, 1),            // Extractinator
            (237, 1292, true, 210, Color3b::new(210, 165, 60), 148), // Lihzahrd Altar
            (247, 1551, true, 0, Color3b::BLACK, 172),         // Autohammer
            (283, 2172, true, 0, Color3b::BLACK, 7),           // Heavy Work Bench
            (300, 2192, true, 0, Color3b::BLACK, 26),          // Bone Welder
            (301, 2193, true, 0, Color3b::BLACK, 117),         // Flesh Cloning Vat
            (302, 2194, true, 0, Color3b::new(210, 140, 70), 13), // Glass Kiln
            (303, 2195, true, 0, Color3b::new(210, 130, 50), 148), // Lihzahrd Furnace
            (304, 2196, true, 0, Color3b::BLACK, 7),           // Living Loom
            (305, 2197, true, 0, Color3b::BLACK, 16),          // Sky Mill
            (306, 2198, true, 0, Color3b::BLACK, 80),          // Ice Machine
            (307, 2203, true, 0, Color3b::BLACK, 9),           // Steampunk Boiler
            (308, 2204, true, 0, Color3b::BLACK, 152),         // Honey Dispenser
            (355, 3000, true, 0, Color3b::BLACK, 7),           // Alchemy Table
            (642, 5296, true, 0, Color3b::new(46, 166, 56), 128), // Chlorophyte Extractinator
            // Storage, Furniture, Doors & Utility
            (11, 25, true, 0, Color3b::BLACK, 7),    // Open Door
            (15, 34, true, 0, Color3b::BLACK, 7),    // Chairs
            (21, 48, true, 0, Color3b::BLACK, 7),    // Chests (Containers)
            (29, 87, true, 0, Color3b::BLACK, 242),  // Piggy Bank
            (50, 149, true, 0, Color3b::BLACK, 7),   // Books
            (55, 171, true, 0, Color3b::BLACK, 7),   // Signs
            (78, 222, true, 0, Color3b::BLACK, 12),  // Clay Pot
            (79, 224, true, 0, Color3b::BLACK, 7),   // Beds
            (85, 321, true, 0, Color3b::BLACK, 1),   // Tombstones
            (89, 335, true, 0, Color3b::BLACK, 7),   // Benches
            (90, 336, true, 0, Color3b::BLACK, 1),   // Bathtubs
            (91, 0, true, 0, Color3b::BLACK, 7),     // Enemy & Decorative Banners
            (97, 346, true, 0, Color3b::BLACK, 1),   // Safe
            (99, 348, true, 0, Color3b::BLACK, 1),   // Trash Can
            (104, 359, true, 0, Color3b::BLACK, 7),  // Grandfather Clocks
            (105, 0, true, 0, Color3b::BLACK, 1),    // Statues
            (124, 480, true, 0, Color3b::BLACK, 7),  // Wooden Beam
            (128, 498, true, 0, Color3b::BLACK, 7),  // Mannequin
            (139, 0, true, 0, Color3b::BLACK, 7),    // Music Boxes
            (172, 2841, true, 0, Color3b::BLACK, 1), // Sinks
            (240, 0, true, 0, Color3b::BLACK, 7),    // 3x3 Paintings & Trophies
            (241, 0, true, 0, Color3b::BLACK, 7),    // 4x3 Paintings
            (242, 0, true, 0, Color3b::BLACK, 7),    // 6x4 Paintings
            (245, 0, true, 0, Color3b::BLACK, 7),    // 2x3 Paintings
            (246, 0, true, 0, Color3b::BLACK, 7),    // 3x2 Paintings
            (376, 2334, true, 0, Color3b::BLACK, 7), // Placed Fishing Crates
            (379, 3214, true, 0, Color3b::BLACK, 211), // Bubble
            (386, 3239, true, 0, Color3b::BLACK, 7), // Open Trapdoor
            (389, 3240, true, 0, Color3b::BLACK, 7), // Open Tall Gate
            (463, 3813, true, 0, Color3b::new(110, 140, 210), 15), // Defender's Forge
            (467, 48, true, 0, Color3b::BLACK, 7),   // Chests 2 (Containers2)
            (491, 4076, true, 0, Color3b::new(150, 90, 210), 242), // Void Vault
            (497, 358, true, 0, Color3b::BLACK, 1),  // Toilets
            (557, 4422, true, 0, Color3b::BLACK, 1), // Open Grate
            (617, 0, true, 0, Color3b::BLACK, 10),   // Master Relics
            // Lighting, Buff Stations & Area Effects (Heart Lantern, Star in a Bottle, Bast Statue, Sunflowers)
            (27, 63, true, 0, Color3b::new(140, 130, 45), 40), // Sunflower
            (33, 105, true, 0, Color3b::new(220, 185, 115), 6), // Candles
            (34, 106, true, 0, Color3b::new(235, 200, 130), 6), // Chandeliers
            (35, 0, true, 0, Color3b::new(235, 155, 60), 6),   // Jack O' Lanterns
            (42, 1859, true, 0, Color3b::new(235, 185, 155), 6), // Hanging Lanterns (Heart Lantern / Star in a Bottle)
            (49, 148, true, 0, Color3b::new(75, 130, 255), 59),  // Water Candle
            (92, 341, true, 0, Color3b::new(240, 210, 150), 6),  // Lampposts
            (93, 342, true, 0, Color3b::new(235, 205, 140), 6),  // Lamps
            (95, 0, true, 0, Color3b::new(240, 180, 110), 6),    // Chinese Lanterns
            (98, 0, true, 0, Color3b::new(225, 175, 100), 26),   // Skull Lanterns
            (100, 349, true, 0, Color3b::new(235, 200, 130), 6), // Candelabras
            (126, 488, true, 0, Color3b::new(190, 180, 220), 66), // Disco Ball
            (149, 0, true, 0, Color3b::new(190, 175, 140), 15),  // Holiday Lights
            (173, 714, true, 0, Color3b::new(235, 205, 140), 84), // Platinum Candelabra
            (174, 713, true, 0, Color3b::new(225, 190, 125), 84), // Platinum Candle
            (270, 1993, true, 0, Color3b::new(180, 220, 80), 15), // Firefly in a Bottle
            (271, 2005, true, 0, Color3b::new(220, 120, 220), 15), // Lightning Bug in a Bottle
            (287, 2177, true, 0, Color3b::BLACK, 1),             // Ammo Box
            (354, 2999, true, 0, Color3b::BLACK, 7),             // Bewitching Table
            (372, 3117, true, 0, Color3b::new(255, 150, 205), 242), // Peace Candle
            (377, 3198, true, 0, Color3b::BLACK, 1),             // Sharpening Station
            (390, 3253, true, 0, Color3b::new(220, 120, 60), 6), // Lava Lamp
            (506, 4276, true, 0, Color3b::BLACK, 32),            // Bast Statue
            (564, 4553, true, 0, Color3b::new(170, 120, 240), 226), // Plasma Lamp
            (567, 4609, true, 0, Color3b::BLACK, 12),            // Garden Gnome
            (621, 3750, true, 0, Color3b::BLACK, 242),           // Slice of Cake
            (646, 5322, true, 0, Color3b::new(140, 75, 185), 14), // Shadow Candle
            (658, 5347, true, 0, Color3b::new(160, 110, 240), 306), // Aether Monolith
            (660, 5351, true, 0, Color3b::new(190, 140, 255), 306), // Shimmerfly in a Bottle
            // Herbs, Crystals, Orbs, Trees, Vines & Natural Flora
            (3, 0, true, 0, Color3b::BLACK, 2), // Grass Plants
            (5, 9, true, 0, Color3b::BLACK, 7), // Trees
            (12, 29, true, 0, Color3b::new(180, 40, 90), 12), // Heart Crystal
            (20, 0, true, 0, Color3b::BLACK, 7), // Saplings
            (24, 0, true, 0, Color3b::BLACK, 14), // Corrupt Plants
            (31, 0, true, 0, Color3b::new(135, 65, 165), 14), // Shadow Orb / Crimson Heart
            (32, 0, true, 0, Color3b::BLACK, 14), // Corrupt Thorns
            (52, 0, true, 0, Color3b::BLACK, 2), // Vines
            (62, 0, true, 0, Color3b::BLACK, 40), // Jungle Vines
            (72, 183, true, 0, Color3b::new(25, 65, 160), 41), // Giant Glowing Mushroom
            (73, 0, true, 0, Color3b::BLACK, 2), // Tall Grass Plants
            (74, 0, true, 0, Color3b::BLACK, 40), // Tall Jungle Plants
            (80, 276, true, 0, Color3b::BLACK, 40), // Cactus
            (81, 275, true, 0, Color3b::BLACK, 32), // Coral
            (82, 0, true, 0, Color3b::BLACK, 40), // Immature Herbs
            (83, 313, true, 0, Color3b::BLACK, 40), // Mature Herbs
            (84, 313, true, 0, Color3b::BLACK, 40), // Blooming Herbs
            (110, 0, true, 0, Color3b::BLACK, 116), // Hallowed Plants
            (113, 0, true, 0, Color3b::BLACK, 116), // Tall Hallowed Plants
            (115, 0, true, 0, Color3b::BLACK, 116), // Hallowed Vines
            (178, 181, true, 0, Color3b::BLACK, 62), // Exposed Gems
            (201, 0, true, 0, Color3b::BLACK, 117), // Crimson Plants
            (205, 0, true, 0, Color3b::BLACK, 117), // Crimson Vines
            (227, 0, true, 0, Color3b::BLACK, 40), // Dye Plants
            (323, 2504, true, 0, Color3b::BLACK, 7), // Palm Tree
            (634, 5215, true, 0, Color3b::BLACK, 36), // Ash Tree
            (639, 109, true, 0, Color3b::new(45, 95, 225), 59), // Placed Mana Crystal
            // Wiring Mechanisms, Explosives, Pumps, Sensors & Ropes
            (131, 512, true, 0, Color3b::BLACK, 1), // Inactive Stone Block
            (132, 513, true, 0, Color3b::BLACK, 1), // Lever
            (135, 529, true, 0, Color3b::BLACK, 1), // Pressure Plates
            (136, 538, true, 0, Color3b::BLACK, 1), // Switches
            (141, 580, true, 0, Color3b::BLACK, 6), // Explosives
            (142, 581, true, 0, Color3b::BLACK, 1), // Inlet Pump
            (143, 582, true, 0, Color3b::BLACK, 1), // Outlet Pump
            (144, 583, true, 0, Color3b::BLACK, 1), // Timers
            (210, 937, true, 0, Color3b::BLACK, 1), // Land Mine
            (213, 965, true, 0, Color3b::BLACK, 7), // Rope
            (214, 85, true, 0, Color3b::BLACK, 1),  // Chain
            (353, 2996, true, 0, Color3b::BLACK, 40), // Vine Rope
            (365, 3077, true, 0, Color3b::BLACK, 31), // Silk Rope
            (366, 3078, true, 0, Color3b::BLACK, 31), // Web Rope
            (411, 3545, true, 0, Color3b::BLACK, 1), // Detonator
            (419, 3602, true, 0, Color3b::BLACK, 1), // Logic Gate Lamp
            (420, 3603, true, 0, Color3b::BLACK, 1), // Logic Gate
            (423, 0, true, 0, Color3b::BLACK, 1),   // Logic Sensor
            (424, 3616, true, 0, Color3b::BLACK, 1), // Junction Box
            (428, 3630, true, 0, Color3b::BLACK, 1), // Weighted Pressure Plate
            (429, 3629, true, 0, Color3b::BLACK, 1), // Announcement / Wire Bulb
            (442, 3707, true, 0, Color3b::BLACK, 1), // Teal Pressure Pad
            (654, 5327, true, 0, Color3b::BLACK, 6), // TNT Barrel
        ] {
            self.register_if_missing(
                TileId(id),
                TileProperties {
                    solid: false,
                    platform: false,
                    transparent: true,
                    light_emission: light,
                    hammerable: false,
                    pickaxe_breakable: pickable,
                    min_pick_power: min_pick,
                    drop_item: ItemId(drop),
                    frame_important: is_frame_important(id),
                    dust_type: dust,
                },
            );
        }
    }

    /// Backfills all remaining canonical Terraria 1.4.5.0 `TileID`s (`0..=752`)
    /// from [`crate::full_tile_catalog::TILE_CATALOG`] via `register_if_missing`.
    ///
    /// Always sources `frame_important` from [`crate::tile_framing::is_frame_important`]
    /// so the registry stays 100% consistent with the authoritative 411/411 v315 table.
    fn register_full_catalog_tiles(&mut self) {
        use crate::full_tile_catalog::TILE_CATALOG;
        use crate::tile_flags_catalog::{
            tile_flag_blocks_light, tile_flag_is_solid, tile_flag_is_solid_top,
        };
        use crate::tile_framing::is_frame_important;

        for row in TILE_CATALOG {
            let frame_important = is_frame_important(row.id);
            let platform = tile_flag_is_solid_top(row.id) || row.solid_top();
            let solid = (tile_flag_is_solid(row.id) || row.solid()) && !platform;
            let transparent = !tile_flag_blocks_light(row.id);
            let light_emission = if row.lighted() {
                Color3b::new(180, 180, 180)
            } else {
                Color3b::BLACK
            };
            let drop_item = if row.drop_item > 0 {
                ItemId(i32::from(row.drop_item))
            } else {
                ItemId::NONE
            };
            self.register_if_missing(
                TileId(row.id),
                TileProperties {
                    solid,
                    platform,
                    transparent,
                    light_emission,
                    hammerable: solid && !frame_important,
                    pickaxe_breakable: true,
                    min_pick_power: 0,
                    drop_item,
                    frame_important,
                    dust_type: 0,
                },
            );
            // Guarantee all 80 canonical Main.tileSolidTop tiles remain standable one-way
            // platforms even when hand-crafted entries omitted `platform: true`.
            if platform {
                if let Some(props) = self.properties.get_mut(&TileId(row.id)) {
                    props.platform = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_m11_tile_registry_properties() {
        let reg = TileRegistry::new();
        let expected = [
            (TileId::JUNGLE_GRASS, true, ItemId(176)),
            (TileId::JUNGLE_PLANTS, false, ItemId::NONE),
            (TileId::JUNGLE_THORNS, false, ItemId::NONE),
            (TileId::LOOM, false, ItemId(332)),
            (
                TileId::TINKERERS_WORKSHOP,
                false,
                ItemId::TINKERERS_WORKSHOP,
            ),
            (TileId::SOLIDIFIER, false, ItemId::SOLIDIFIER),
            (TileId::HIVE, true, ItemId::HIVE_BLOCK),
            (TileId::DYE_VAT, false, ItemId(1110)),
            (TileId::HONEY_BLOCK, true, ItemId::HONEY_BLOCK),
            (TileId::CRISPY_HONEY_BLOCK, true, ItemId(1126)),
            (TileId::LARVA, false, ItemId::NONE),
            (TileId::IMBUING_STATION, false, ItemId::IMBUING_STATION),
            (TileId::LIVING_MAHOGANY, true, ItemId(620)),
        ];

        for (id, solid, drop) in expected {
            let props = reg
                .get(id)
                .unwrap_or_else(|| panic!("Tile {:?} must be registered", id));
            assert_eq!(props.solid, solid, "Solid mismatch for {:?}", id);
            assert_eq!(props.drop_item, drop, "Drop item mismatch for {:?}", id);
            assert!(
                props.pickaxe_breakable,
                "Tile {:?} must be pickaxe breakable",
                id
            );
        }
    }

    #[test]
    fn test_m12_tile_registry_properties() {
        let reg = TileRegistry::new();
        let expected = [
            (TileId(58), true, ItemId(174), 65),
            (TileId(77), false, ItemId(221), 0),
            (TileId(107), true, ItemId(364), 100),
            (TileId(221), true, ItemId(1104), 100),
            (TileId(108), true, ItemId(365), 110),
            (TileId(222), true, ItemId(1105), 110),
            (TileId(111), true, ItemId(366), 150),
            (TileId(223), true, ItemId(1106), 150),
            (TileId(134), false, ItemId(525), 0),
            (TileId(133), false, ItemId(524), 0),
            (TileId(412), false, ItemId(3549), 0),
            (TileId(109), true, ItemId::DIRT_BLOCK, 0),
            (TileId(117), true, ItemId(409), 65),
            (TileId(112), true, ItemId(408), 0),
        ];

        for (id, solid, drop, min_power) in expected {
            let props = reg
                .get(id)
                .unwrap_or_else(|| panic!("Tile {:?} must be registered", id));
            assert_eq!(props.solid, solid, "Solid mismatch for {:?}", id);
            assert_eq!(props.drop_item, drop, "Drop item mismatch for {:?}", id);
            assert_eq!(
                props.min_pick_power, min_power,
                "Min pick power mismatch for {:?}",
                id
            );
            assert!(
                props.pickaxe_breakable,
                "Tile {:?} must be pickaxe breakable",
                id
            );
        }
    }

    #[test]
    fn test_overhaul_tile_registry_definitions() {
        let reg = TileRegistry::new();
        for (id, solid, min_pick, drop) in [
            (28u16, false, 0u16, ItemId::TORCH),
            (51, false, 0, ItemId(150)),
            (53, true, 0, ItemId(169)),
            (70, true, 0, ItemId(176)),
            (112, true, 0, ItemId(408)),
            (116, true, 0, ItemId(408)),
            (123, true, 0, ItemId(424)),
            (211, true, 200, ItemId(947)),
            (224, true, 0, ItemId(1103)),
            (234, true, 0, ItemId(1246)),
            (236, false, 0, ItemId(1291)),
            (314, false, 0, ItemId(2340)),
            (367, true, 0, ItemId(3081)),
            (368, true, 0, ItemId(3086)),
            (481, true, 0, ItemId::NONE),
            (482, true, 0, ItemId::NONE),
            (483, true, 0, ItemId::NONE),
            (597, false, 0, ItemId(4876)),
            (659, true, 0, ItemId(5349)),
        ] {
            let props = reg
                .get(TileId(id))
                .unwrap_or_else(|| panic!("Tile {id} must be registered"));
            assert_eq!(props.solid, solid, "solid mismatch for tile {id}");
            assert_eq!(
                props.min_pick_power, min_pick,
                "min_pick_power mismatch for tile {id}"
            );
            assert_eq!(props.drop_item, drop, "drop_item mismatch for tile {id}");
        }
    }

    #[test]
    fn catalog_parity_tiles_cover_stations_ores_biomes_utility_and_v315_framing() {
        use crate::tile_framing::is_frame_important;

        let reg = TileRegistry::new();
        assert!(
            reg.len() >= 270,
            "Expected expanded tile registry >= 270 tiles, got {}",
            reg.len()
        );

        // All core Terraria 1.4.5.0 crafting stations
        for station in [
            13u16, 16, 17, 18, 26, 77, 86, 101, 106, 114, 125, 133, 134, 219, 220, 228, 243, 247,
            283, 355, 412, 642,
        ] {
            let props = reg
                .get(TileId(station))
                .unwrap_or_else(|| panic!("Crafting station tile {station} must be registered"));
            assert!(!props.solid, "Station tile {station} must be non-solid");
            assert_eq!(
                props.frame_important,
                is_frame_important(station),
                "frame_important mismatch for station {station}"
            );
        }

        // Pre-HM, HM & Endgame ores with authentic min_pick_power thresholds
        for (ore, expected_pick) in [
            (6u16, 0u16),
            (7, 0),
            (8, 0),
            (9, 0),
            (166, 0),
            (167, 0),
            (168, 0),
            (169, 0),
            (37, 50),
            (22, 55),
            (204, 55),
            (58, 65),
            (107, 100),
            (221, 100),
            (108, 110),
            (222, 110),
            (111, 150),
            (223, 150),
            (211, 200),
            (408, 0),
        ] {
            let props = reg
                .get(TileId(ore))
                .unwrap_or_else(|| panic!("Ore tile {ore} must be registered"));
            assert!(props.solid, "Ore tile {ore} must be solid");
            assert_eq!(
                props.min_pick_power, expected_pick,
                "min_pick_power mismatch for ore {ore}"
            );
        }

        // Arena buff tiles, lighting, furniture, traps, liquid-reaction & Aether/Shimmer tiles
        for tile_id in [
            10u16, 11, 12, 14, 15, 19, 21, 27, 41, 42, 43, 44, 48, 49, 54, 56, 63, 64, 65, 66, 67,
            68, 79, 82, 83, 84, 91, 132, 135, 136, 137, 138, 141, 142, 143, 144, 157, 158, 159,
            208, 215, 226, 229, 230, 235, 239, 253, 314, 321, 322, 372, 380, 396, 397, 463, 467,
            481, 482, 483, 491, 495, 506, 541, 597, 635, 639, 646, 658, 659, 667, 708,
        ] {
            assert!(
                reg.get(TileId(tile_id)).is_some(),
                "Parity tile {tile_id} must be registered"
            );
        }

        // Emissive checks (Furnace, Heart Crystal, Hanging Lanterns, Luminite, Shimmer Brick)
        for lit in [12u16, 17, 27, 42, 49, 70, 125, 211, 215, 408, 597, 639, 667] {
            let props = reg.get(TileId(lit)).unwrap();
            assert_ne!(
                props.light_emission,
                Color3b::BLACK,
                "Tile {lit} must emit light"
            );
        }

        // Top-solid platforms & bars
        for plat in [14u16, 18, 19, 239, 380] {
            let props = reg.get(TileId(plat)).unwrap();
            assert!(props.platform, "Tile {plat} must be platform/top-solid");
        }

        // Demon Altar is broken by hardmode hammer, not pickaxe
        assert!(!reg.get(TileId(26)).unwrap().pickaxe_breakable);
    }

    #[test]
    fn full_1450_tile_catalog_covers_all_753_ids_and_matches_v315_frame_important() {
        use crate::full_tile_catalog::{
            lookup_catalog_tile, TERRARIA_TILE_CATALOG_LEN, TILE_CATALOG,
        };
        use crate::tile_framing::is_frame_important;

        let reg = TileRegistry::new();
        assert_eq!(TILE_CATALOG.len(), TERRARIA_TILE_CATALOG_LEN);
        assert_eq!(TERRARIA_TILE_CATALOG_LEN, 753);
        assert_eq!(reg.len(), 753);

        for id in 0u16..=752 {
            let row = lookup_catalog_tile(id)
                .unwrap_or_else(|| panic!("Missing TILE_CATALOG row for TileID {id}"));
            assert_eq!(row.id, id);
            assert!(!row.name.is_empty(), "Empty tile name for TileID {id}");

            let props = reg
                .get(TileId(id))
                .unwrap_or_else(|| panic!("Missing TileRegistry entry for TileID {id}"));
            assert_eq!(
                props.frame_important,
                is_frame_important(id),
                "frame_important mismatch for TileID {id} ({})",
                row.name
            );
        }
        assert!(lookup_catalog_tile(753).is_none());

        // Spot-check late v1.4.5.0 tiles backfilled from TILE_CATALOG
        let boulder_block = reg.get(TileId(749)).expect("Boulder Block (749)");
        assert!(boulder_block.solid);
        assert!(!boulder_block.transparent);
        assert_eq!(boulder_block.drop_item, ItemId(6132));
        assert!(!boulder_block.frame_important);

        let water_block = reg.get(TileId(748)).expect("Water Block (748)");
        assert!(water_block.solid);
        assert!(water_block.transparent);
        assert_eq!(water_block.drop_item, ItemId(6109));

        let chillet_egg = reg.get(TileId(752)).expect("Palworld Chillet Egg (752)");
        assert!(!chillet_egg.solid);
        assert!(chillet_egg.frame_important);

        // Hand-crafted entries retain precedence
        assert!(!reg.get(TileId(26)).unwrap().pickaxe_breakable);
        assert_eq!(reg.get(TileId(211)).unwrap().min_pick_power, 200);
        assert_eq!(
            reg.get(TileId::TORCH).unwrap().light_emission,
            Color3b::new(255, 240, 180)
        );
    }

    #[test]
    fn tile_flags_catalog_and_registry_helpers_cover_all_753_tiles_and_80_solid_tops() {
        use crate::tile::Tile;
        use crate::tile_flags_catalog::{
            tile_flag, tile_flag_is_bouncy, tile_flag_is_cut, tile_flag_is_lava_death,
            tile_flag_is_no_fail, tile_flag_is_rope, tile_flag_is_solid, tile_flag_is_solid_top,
            tile_flag_is_water_death, tile_has_flag, TERRARIA_TILE_FLAGS_LEN, TILE_FLAGS,
        };

        assert_eq!(TERRARIA_TILE_FLAGS_LEN, 753);
        assert_eq!(TILE_FLAGS.len(), 753);

        // Dirt (0): SOLID | BLOCK_LIGHT | NO_SUN_LIGHT
        assert!(tile_has_flag(
            0,
            tile_flag::SOLID | tile_flag::BLOCK_LIGHT | tile_flag::NO_SUN_LIGHT
        ));
        // Platform (19): SOLID_TOP | LAVA_DEATH
        assert!(tile_flag_is_solid_top(19));
        assert!(tile_flag_is_lava_death(19));
        // Torch (4): LIGHTED | WATER_DEATH | NO_FAIL
        assert!(tile_has_flag(
            4,
            tile_flag::LIGHTED | tile_flag::WATER_DEATH | tile_flag::NO_FAIL
        ));
        assert!(tile_flag_is_water_death(4));
        assert!(tile_flag_is_no_fail(4));
        // Cobweb (51) & Campfire (215): WATER_DEATH | LAVA_DEATH
        assert!(tile_has_flag(
            51,
            tile_flag::CUT | tile_flag::WATER_DEATH | tile_flag::LAVA_DEATH | tile_flag::NO_FAIL
        ));
        assert!(tile_has_flag(
            215,
            tile_flag::LIGHTED | tile_flag::WATER_DEATH | tile_flag::LAVA_DEATH
        ));
        // Pink Slime Block (canonical TileID 371) and Silly Balloons (446..=448): SOLID | BOUNCY
        assert!(tile_has_flag(371, tile_flag::SOLID | tile_flag::BOUNCY));
        assert!(tile_flag_is_bouncy(371));
        for balloon in 446..=448 {
            assert!(tile_flag_is_solid(balloon));
            assert!(tile_flag_is_bouncy(balloon));
        }
        // Pot (28): CUT | LAVA_DEATH | SPELUNKER
        assert!(tile_flag_is_cut(28));
        assert!(tile_has_flag(
            28,
            tile_flag::CUT | tile_flag::LAVA_DEATH | tile_flag::SPELUNKER
        ));
        // Vines (52): CUT | LAVA_DEATH | NO_FAIL
        assert!(tile_flag_is_cut(52));
        assert!(tile_flag_is_no_fail(52));
        // Rope (213): ROPE | LAVA_DEATH
        assert!(tile_flag_is_rope(213));
        assert!(tile_flag_is_lava_death(213));

        // Verify ALL 80 Main.tileSolidTop tiles work as one-way surfaces in both TileRegistry and Tile
        let reg = TileRegistry::new();
        let empty_reg = TileRegistry::default();
        let mut solid_top_count = 0usize;
        for id in 0u16..753 {
            if tile_flag_is_solid_top(id) {
                solid_top_count += 1;
                assert!(
                    reg.is_platform(id) && reg.is_solid_top(id),
                    "Tile {id} must be solid-top in TileRegistry::new()"
                );
                assert!(
                    empty_reg.is_platform(id) && empty_reg.is_solid_top(id),
                    "Tile {id} must fall back to solid-top in empty TileRegistry"
                );
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = id;
                assert!(t.is_solid_top(), "Tile::is_solid_top must be true for {id}");
            }
        }
        assert_eq!(solid_top_count, 80);

        // Canonical fallback checks on empty TileRegistry
        assert!(empty_reg.is_solid(0));
        assert!(empty_reg.is_solid(1));
        assert!(!empty_reg.is_solid(19));
        assert!(empty_reg.blocks_light(0));
        assert!(!empty_reg.blocks_light(54)); // Glass
        assert!(reg.is_cut(28));
        assert!(reg.is_cut(52));
        assert!(reg.is_lava_death(19));
        assert!(reg.is_water_death(4));
        assert!(reg.is_bouncy(371));
        assert!(reg.is_no_fail(51));
        assert!(reg.is_rope(213));
        assert!(reg.is_spelunker(8)); // Gold Ore
    }
}
