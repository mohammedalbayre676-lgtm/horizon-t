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

    /// Registers an item only if `id` is not already present, preserving all
    /// existing item definitions and test expectations.
    fn register_if_missing(&mut self, id: ItemId, def: ItemDefinition) {
        self.items.entry(id).or_insert(def);
    }

    pub fn get(&self, id: ItemId) -> Option<&ItemDefinition> {
        self.items.get(&id)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn register_defaults(&mut self) {
        for (id, tile, name) in [
            (619, 157, "Ebonwood"),
            (620, 158, "Rich Mahogany"),
            (621, 159, "Pearlwood"),
            (911, 208, "Shadewood"),
            (1729, 253, "Spooky Wood"),
            (2503, 321, "Boreal Wood"),
            (2504, 322, "Palm Wood"),
            (5215, 635, "Ash Wood"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    ..Default::default()
                },
            );
        }
        for (id, wall, name) in [(26, 1, "Stone Wall"), (93, 4, "Wood Wall")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_wall: Some(WallId(wall)),
                    consumable: true,
                    ..Default::default()
                },
            );
        }
        for (id, tile, name) in [
            (61, 25, "Ebonstone Block"),
            (836, 203, "Crimstone Block"),
            (409, 117, "Pearlstone Block"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(39),
            ItemDefinition {
                name: "Wooden Bow".into(),
                max_stack: 1,
                damage: 4,
                knockback: 0.0,
                use_time: 30,
                use_animation: 30,
                value: 100,
                shoot: Some(1),
                shoot_speed: 6.1,
                ..Default::default()
            },
        );
        self.register(
            ItemId(5322),
            ItemDefinition {
                name: "Shadow Candle".into(),
                max_stack: 9999,
                rare: 1,
                value: 50000,
                creates_tile: Some(TileId(646)),
                consumable: true,
                use_time: 15,
                use_animation: 15,
                ..Default::default()
            },
        );
        for (id, name) in [(655, "Ebonwood Bow"), (923, "Shadewood Bow")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage: 8,
                    knockback: 0.0,
                    use_time: 28,
                    use_animation: 28,
                    value: 100,
                    shoot: Some(1),
                    shoot_speed: 6.6,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(33),
            ItemDefinition {
                name: "Furnace".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(17)),
                consumable: true,
                use_time: 10,
                use_animation: 15,
                value: 300,
                ..Default::default()
            },
        );
        self.register(
            ItemId(40),
            ItemDefinition {
                name: "Wooden Arrow".into(),
                max_stack: 9999,
                damage: 5,
                knockback: 2.0,
                consumable: true,
                value: 5,
                shoot: Some(1),
                shoot_speed: 3.0,
                ..Default::default()
            },
        );
        self.register(
            ItemId(41),
            ItemDefinition {
                name: "Flaming Arrow".into(),
                max_stack: 9999,
                damage: 7,
                knockback: 2.0,
                consumable: true,
                value: 10,
                shoot: Some(2),
                shoot_speed: 3.5,
                ..Default::default()
            },
        );
        self.register(
            ItemId(51),
            ItemDefinition {
                name: "Jester's Arrow".into(),
                max_stack: 9999,
                damage: 10,
                knockback: 4.0,
                consumable: true,
                value: 100,
                shoot: Some(5),
                shoot_speed: 0.5,
                ..Default::default()
            },
        );
        self.register(
            ItemId(5486),
            ItemDefinition {
                name: "The Sea of Silence".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(242)),
                consumable: true,
                value: 5000,
                ..Default::default()
            },
        );
        self.register(
            ItemId::OBSIDIAN_SKULL,
            ItemDefinition {
                name: "Obsidian Skull".into(),
                max_stack: 1,
                value: 27000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(173),
            ItemDefinition {
                name: "Obsidian".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(56)),
                consumable: true,
                ..Default::default()
            },
        );
        for (item, tile, name) in [
            (134, 41, "Blue Brick"),
            (137, 43, "Green Brick"),
            (139, 44, "Pink Brick"),
        ] {
            self.register(
                ItemId(item),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    ..Default::default()
                },
            );
        }
        for (item, wall, name) in [
            (5365, 7, "Cursed Blue Brick Wall"),
            (5366, 94, "Cursed Blue Slab Wall"),
            (5367, 95, "Cursed Blue Tiled Wall"),
            (5368, 9, "Cursed Pink Brick Wall"),
            (5369, 96, "Cursed Pink Slab Wall"),
            (5370, 97, "Cursed Pink Tiled Wall"),
            (5371, 8, "Cursed Green Brick Wall"),
            (5372, 98, "Cursed Green Slab Wall"),
            (5373, 99, "Cursed Green Tiled Wall"),
        ] {
            self.register(
                ItemId(item),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_wall: Some(WallId(wall)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId::TENTACLE_SPIKE,
            ItemDefinition {
                name: "Tentacle Spike".into(),
                max_stack: 1,
                damage: 20,
                knockback: 5.5,
                use_time: 21,
                use_animation: 21,
                rare: 2,
                value: 25000,
                ..Default::default()
            },
        );
        self.register(
            ItemId::MONSTER_MEAT,
            ItemDefinition {
                name: "Monster Meat".into(),
                max_stack: 1,
                use_time: 20,
                use_animation: 20,
                rare: 3,
                value: 50000,
                ..Default::default()
            },
        );
        self.register(
            ItemId::BURGER,
            ItemDefinition {
                name: "Burger".into(),
                max_stack: 9999,
                consumable: true,
                use_time: 17,
                use_animation: 17,
                rare: 3,
                value: 20000,
                ..Default::default()
            },
        );
        for (id, name) in [
            (2104, "Brain of Cthulhu Mask"),
            (2111, "Eater of Worlds Mask"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 1,
                    value: 75000,
                    ..Default::default()
                },
            );
        }
        for (id, name, tile, master) in [
            (1361, "Eater of Worlds Trophy", 240, false),
            (1362, "Brain of Cthulhu Trophy", 240, false),
            (4925, "Eater of Worlds Relic", 617, true),
            (4926, "Brain of Cthulhu Relic", 617, true),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    rare: if master { -13 } else { 1 },
                    value: 50000,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (ItemId::EATERS_BONE, "Eater's Bone"),
            (ItemId::BONE_RATTLE, "Bone Rattle"),
            (ItemId::WRITHING_REMAINS, "Writhing Remains"),
            (ItemId::BRAIN_IN_A_JAR, "Brain in a Jar"),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    use_time: 20,
                    use_animation: 20,
                    rare: if matches!(id.0, 4799 | 4800) { -13 } else { 3 },
                    value: if matches!(id.0, 4799 | 4800) {
                        250000
                    } else {
                        50000
                    },
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(69),
            ItemDefinition {
                name: "Worm Tooth".into(),
                max_stack: 9999,
                ..Default::default()
            },
        );
        self.register(
            ItemId(188),
            ItemDefinition {
                name: "Healing Potion".into(),
                max_stack: 9999,
                consumable: true,
                value: 1000,
                use_time: 17,
                use_animation: 17,
                ..Default::default()
            },
        );
        self.register(
            ItemId(24),
            ItemDefinition {
                name: "Wooden Sword".into(),
                max_stack: 1,
                damage: 7,
                knockback: 3.5,
                use_time: 25,
                use_animation: 25,
                value: 20,
                ..Default::default()
            },
        );
        for (id, name, value) in [
            (ItemId::SHADOW_HELMET, "Shadow Helmet", 37500),
            (ItemId::SHADOW_SCALEMAIL, "Shadow Scalemail", 30000),
            (ItemId::SHADOW_GREAVES, "Shadow Greaves", 22500),
            (
                ItemId::ANCIENT_SHADOW_HELMET,
                "Ancient Shadow Helmet",
                37500,
            ),
            (
                ItemId::ANCIENT_SHADOW_SCALEMAIL,
                "Ancient Shadow Scalemail",
                30000,
            ),
            (
                ItemId::ANCIENT_SHADOW_GREAVES,
                "Ancient Shadow Greaves",
                22500,
            ),
            (ItemId::CRIMSON_HELMET, "Crimson Helmet", 50000),
            (ItemId::CRIMSON_SCALEMAIL, "Crimson Scalemail", 40000),
            (ItemId::CRIMSON_GREAVES, "Crimson Greaves", 30000),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    value,
                    rare: 1,
                    ..Default::default()
                },
            );
        }
        for (id, name, power, damage, speed, animation) in [
            (
                ItemId::NIGHTMARE_PICKAXE,
                "Nightmare Pickaxe",
                65,
                9,
                15,
                20,
            ),
            (
                ItemId::DEATHBRINGER_PICKAXE,
                "Deathbringer Pickaxe",
                70,
                12,
                14,
                22,
            ),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    pickaxe_power: power,
                    damage,
                    knockback: 3.0,
                    use_time: speed,
                    use_animation: animation,
                    value: 18000,
                    auto_reuse: true,
                    rare: 1,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (ItemId::WORM_SCARF, "Worm Scarf"),
            (ItemId::BRAIN_OF_CONFUSION, "Brain of Confusion"),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: -12,
                    value: 100000,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (ItemId::EATER_BAG, "Treasure Bag (Eater of Worlds)"),
            (ItemId::BRAIN_BAG, "Treasure Bag (Brain of Cthulhu)"),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    consumable: true,
                    max_stack: 9999,
                    rare: -12,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (ItemId::BAND_OF_STARPOWER, "Band of Starpower"),
            (ItemId(158), "Lucky Horseshoe"),
            (ItemId::PANIC_NECKLACE, "Panic Necklace"),
            (ItemId::SHADOW_ORB, "Shadow Orb"),
            (ItemId::CRIMSON_HEART, "Crimson Heart"),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    value: 75000,
                    rare: 1,
                    ..Default::default()
                },
            );
        }
        for (id, name, damage, delay, mana, shoot) in [
            (ItemId::BALL_O_HURT, "Ball O' Hurt", 32, 45, 0, 25),
            (ItemId::ROTTED_FORK, "The Rotted Fork", 17, 31, 0, 153),
            (ItemId::CRIMSON_ROD, "Crimson Rod", 12, 24, 30, 244),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    use_time: delay,
                    use_animation: delay,
                    mana,
                    shoot: Some(shoot),
                    magic: mana > 0,
                    value: 75000,
                    rare: 1,
                    ..Default::default()
                },
            );
        }
        // Coins (Copper / Silver / Gold / Platinum)
        for (id, tile, name, value) in [
            (71, 330, "Copper Coin", 1),
            (72, 331, "Silver Coin", 100),
            (73, 332, "Gold Coin", 10_000),
            (74, 333, "Platinum Coin", 1_000_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    value,
                    ..Default::default()
                },
            );
        }

        // Pre-Hardmode ores & bars (Copper/Tin, Iron/Lead, Silver/Tungsten, Gold/Platinum)
        for (id, tile, name, value) in [
            (11, 6, "Iron Ore", 500),
            (12, 7, "Copper Ore", 250),
            (13, 8, "Gold Ore", 1500),
            (14, 9, "Silver Ore", 750),
            (699, 166, "Tin Ore", 375),
            (700, 167, "Lead Ore", 750),
            (701, 168, "Tungsten Ore", 1125),
            (702, 169, "Platinum Ore", 2250),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, name, value) in [
            (19, "Gold Bar", 6000),
            (20, "Copper Bar", 750),
            (21, "Silver Bar", 3000),
            (22, "Iron Bar", 1500),
            (703, "Tin Bar", 1125),
            (704, "Lead Bar", 2250),
            (705, "Tungsten Bar", 4500),
            (706, "Platinum Bar", 9000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(239)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    value,
                    ..Default::default()
                },
            );
        }

        // Gems & Mushroom / Sand / Glass / Bottle / Lens / Seeds / Honey
        for (id, name, value) in [
            (177, "Sapphire", 5625),
            (178, "Ruby", 11250),
            (179, "Emerald", 7500),
            (180, "Topaz", 3750),
            (181, "Amethyst", 1875),
            (182, "Diamond", 15000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    value,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(183),
            ItemDefinition {
                name: "Glowing Mushroom".into(),
                max_stack: 9999,
                consumable: true,
                use_time: 17,
                use_animation: 17,
                value: 50,
                ..Default::default()
            },
        );
        self.register(
            ItemId(31),
            ItemDefinition {
                name: "Bottle".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(13)),
                consumable: true,
                use_time: 10,
                use_animation: 15,
                value: 0,
                ..Default::default()
            },
        );
        self.register(
            ItemId(38),
            ItemDefinition {
                name: "Lens".into(),
                max_stack: 9999,
                value: 500,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1134),
            ItemDefinition {
                name: "Bottled Honey".into(),
                max_stack: 9999,
                consumable: true,
                use_time: 17,
                use_animation: 17,
                value: 400,
                ..Default::default()
            },
        );
        for (id, tile, name) in [(169, 53, "Sand Block"), (170, 54, "Glass")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [(60, "Vile Mushroom"), (2887, "Vicious Mushroom")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    value: 10,
                    ..Default::default()
                },
            );
        }
        for (id, name, value) in [
            (59, "Corrupt Seeds", 500),
            (2171, "Crimson Seeds", 500),
            (62, "Grass Seeds", 20),
            (369, "Hallowed Seeds", 2_000),
            (1828, "Pumpkin Seed", 250),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, tile, auto_reuse, value, name) in [
            (27, 20, true, 20, "Acorn"),
            (63, 27, false, 5_000, "Sunflower"),
            // Terraria 1.4.4+ item ID 5349 places Aetherium Block (TileId 659); ID 5350 is Faeling.
            (5349, 659, true, 0, "Aetherium Block"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse,
                    value,
                    ..Default::default()
                },
            );
        }
        // All 11 Tombstones place TileId(85) with styles 0..=10.
        for (id, name) in [
            (321, "Tombstone"),                  // style 0
            (1173, "Grave Marker"),              // style 1
            (1174, "Cross Grave Marker"),        // style 2
            (1175, "Headstone"),                 // style 3
            (1176, "Gravestone"),                // style 4
            (1177, "Obelisk"),                   // style 5
            (3229, "Golden Cross Grave Marker"), // style 6
            (3230, "Golden Tombstone"),          // style 7
            (3231, "Golden Grave Marker"),       // style 8
            (3232, "Golden Gravestone"),         // style 9
            (3233, "Golden Headstone"),          // style 10
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(85)),
                    consumable: true,
                    use_time: 15,
                    use_animation: 15,
                    value: 0,
                    ..Default::default()
                },
            );
        }

        // Ebonwood & Shadewood platforms, tools, weapons, armor
        for (id, name) in [(631, "Ebonwood Platform"), (913, "Shadewood Platform")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(19)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 10,
                    auto_reuse: true,
                    ..Default::default()
                },
            );
        }
        for (id, name, damage, delay) in [
            (653, "Ebonwood Sword", 11, 19),
            (921, "Shadewood Sword", 11, 18),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: 6.0,
                    use_time: delay,
                    use_animation: delay,
                    value: 100,
                    ..Default::default()
                },
            );
        }
        for (id, name, damage, delay) in [
            (654, "Ebonwood Hammer", 9, 29),
            (922, "Shadewood Hammer", 10, 28),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: 5.5,
                    hammer_power: 45,
                    use_time: delay,
                    use_animation: delay,
                    auto_reuse: true,
                    value: 80,
                    ..Default::default()
                },
            );
        }
        for (id, name, value) in [
            (730, "Ebonwood Helmet", 100),
            (731, "Ebonwood Breastplate", 150),
            (732, "Ebonwood Greaves", 120),
            (924, "Shadewood Helmet", 100),
            (925, "Shadewood Breastplate", 150),
            (926, "Shadewood Greaves", 120),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    value,
                    ..Default::default()
                },
            );
        }

        // Demonite & Crimtane missing weapons/tools
        self.register(
            ItemId(44),
            ItemDefinition {
                name: "Demon Bow".into(),
                max_stack: 1,
                damage: 14,
                knockback: 1.0,
                use_time: 24,
                use_animation: 24,
                rare: 1,
                value: 18_000,
                shoot: Some(1),
                shoot_speed: 6.7,
                ..Default::default()
            },
        );
        self.register(
            ItemId(796),
            ItemDefinition {
                name: "Tendon Bow".into(),
                max_stack: 1,
                damage: 19,
                knockback: 1.0,
                use_time: 25,
                use_animation: 25,
                rare: 1,
                value: 18_000,
                shoot: Some(1),
                shoot_speed: 6.7,
                ..Default::default()
            },
        );
        for (id, name, damage, delay) in [
            (46, "Light's Bane", 16, 20),
            (795, "Blood Butcherer", 22, 25),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: 5.0,
                    use_time: delay,
                    use_animation: delay,
                    rare: 1,
                    value: 13_500,
                    ..Default::default()
                },
            );
        }
        for (id, name, damage, delay) in [
            (45, "War Axe of the Night", 20, 30),
            (799, "Blood Lust Cluster", 22, 32),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: 6.0,
                    axe_power: 75,
                    use_time: delay,
                    use_animation: delay,
                    auto_reuse: true,
                    rare: 1,
                    value: 13_500,
                    ..Default::default()
                },
            );
        }
        for (id, name, damage, knockback, delay) in [
            (104, "The Breaker", 24, 6.5, 40),
            (797, "Flesh Grinder", 25, 7.0, 39),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback,
                    hammer_power: 55,
                    use_time: delay,
                    use_animation: delay,
                    auto_reuse: true,
                    rare: 1,
                    value: 15_000,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(801),
            ItemDefinition {
                name: "The Meatball".into(),
                max_stack: 1,
                damage: 34,
                knockback: 6.5,
                use_time: 45,
                use_animation: 45,
                rare: 1,
                value: 15_000,
                shoot: Some(154),
                shoot_speed: 12.0,
                ..Default::default()
            },
        );
        for (id, name, damage, shoot) in [(3279, "Malaise", 16, 543), (3280, "Artery", 17, 544)] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: 4.0,
                    use_time: 25,
                    use_animation: 25,
                    rare: 1,
                    value: 50_000,
                    shoot: Some(shoot),
                    shoot_speed: 16.0,
                    ..Default::default()
                },
            );
        }

        // Meteorite tools, weapons, Phaseblades, and Meteor Shot
        self.register(
            ItemId(197),
            ItemDefinition {
                name: "Star Cannon".into(),
                max_stack: 1,
                damage: 55,
                knockback: 3.0,
                use_time: 12,
                use_animation: 12,
                auto_reuse: true,
                rare: 2,
                value: 50_000,
                shoot: Some(12),
                shoot_speed: 14.0,
                ..Default::default()
            },
        );
        for (id, name) in [
            (198, "Blue Phaseblade"),
            (199, "Red Phaseblade"),
            (200, "Green Phaseblade"),
            (201, "Purple Phaseblade"),
            (202, "White Phaseblade"),
            (203, "Yellow Phaseblade"),
            (3764, "Orange Phaseblade"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage: 25,
                    knockback: 3.0,
                    use_time: 24,
                    use_animation: 24,
                    rare: 1,
                    value: 27_000,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(204),
            ItemDefinition {
                name: "Meteor Hamaxe".into(),
                max_stack: 1,
                damage: 20,
                knockback: 7.0,
                axe_power: 100,
                hammer_power: 60,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                rare: 1,
                value: 15_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(234),
            ItemDefinition {
                name: "Meteor Shot".into(),
                max_stack: 9999,
                damage: 9,
                knockback: 1.0,
                consumable: true,
                rare: 1,
                value: 10,
                shoot: Some(36),
                shoot_speed: 5.5,
                ..Default::default()
            },
        );

        // Eye of Cthulhu drops/bag & Town NPC / Graveyard shop items
        self.register(
            ItemId(3319),
            ItemDefinition {
                name: "Treasure Bag (Eye of Cthulhu)".into(),
                max_stack: 9999,
                consumable: true,
                rare: -12,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3097),
            ItemDefinition {
                name: "Shield of Cthulhu".into(),
                max_stack: 1,
                damage: 30,
                knockback: 9.0,
                rare: -12,
                value: 100_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2113),
            ItemDefinition {
                name: "Eye of Cthulhu Mask".into(),
                max_stack: 1,
                rare: 1,
                value: 0,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1299),
            ItemDefinition {
                name: "Binoculars".into(),
                max_stack: 1,
                rare: 4,
                value: 150_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(42),
            ItemDefinition {
                name: "Shuriken".into(),
                max_stack: 9999,
                damage: 10,
                consumable: true,
                value: 15,
                ..Default::default()
            },
        );
        self.register(
            ItemId(66),
            ItemDefinition {
                name: "Purification Powder".into(),
                max_stack: 9999,
                consumable: true,
                value: 75,
                ..Default::default()
            },
        );
        self.register(
            ItemId(114),
            ItemDefinition {
                name: "Dirt Rod".into(),
                max_stack: 1,
                mana: 5,
                magic: true,
                value: 50_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(4703),
            ItemDefinition {
                name: "Quad-Barrel Shotgun".into(),
                max_stack: 1,
                damage: 14,
                knockback: 4.5,
                use_time: 55,
                use_animation: 55,
                rare: 3,
                value: 350_000,
                shoot: Some(14),
                shoot_speed: 6.5,
                ..Default::default()
            },
        );
        self.register(
            ItemId(4707),
            ItemDefinition {
                name: "Tragic Umbrella".into(),
                max_stack: 1,
                damage: 15,
                knockback: 5.0,
                use_time: 18,
                use_animation: 18,
                rare: 1,
                value: 100_000,
                ..Default::default()
            },
        );
        for (id, name, max_stack, value) in [
            (254, "Black Thread", 9999, 10_000),
            (271, "Familiar Wig", 1, 10_000),
            (981, "Pink Thread", 9999, 10_000),
            (4685, "Gravedigger Hat", 1, 10_000),
            (4686, "Gravedigger Coat", 1, 10_000),
            (4704, "Funeral Hat", 1, 10_000),
            (4705, "Funeral Coat", 1, 10_000),
            (4706, "Funeral Pants", 1, 10_000),
            (4708, "Victorian Goth Hat", 1, 10_000),
            (4709, "Victorian Goth Dress", 1, 10_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack,
                    value,
                    ..Default::default()
                },
            );
        }

        for (id, name, value, rare) in [
            (86, "Shadow Scale", 500, 1),
            (1329, "Tissue Sample", 500, 1),
            (880, "Crimtane Ore", 650, 1),
            (116, "Meteorite", 1000, 1),
            (68, "Rotten Chunk", 10, 0),
            (1330, "Vertebra", 10, 0),
            (67, "Vile Powder", 100, 0),
            (2886, "Vicious Powder", 100, 0),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: matches!(id, 67 | 2886 | 880 | 116),
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (ItemId::WORM_FOOD, "Worm Food"),
            (ItemId::BLOODY_SPINE, "Bloody Spine"),
        ] {
            self.register(
                id,
                ItemDefinition {
                    name: name.into(),
                    consumable: true,
                    max_stack: 9999,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId::WOODEN_HAMMER,
            ItemDefinition {
                name: "Wooden Hammer".into(),
                damage: 2,
                hammer_power: 25,
                use_time: 25,
                max_stack: 1,
                ..Default::default()
            },
        );
        for (id, name, damage, delay, rare, value) in [
            (96, "Musket", 31, 36, 1, 75_000),
            (800, "The Undertaker", 22, 20, 1, 75_000),
            (95, "Flintlock Pistol", 13, 16, 0, 50_000),
            (98, "Minishark", 6, 8, 2, 350_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    damage,
                    use_time: delay,
                    use_animation: delay,
                    max_stack: 1,
                    rare,
                    value,
                    shoot: Some(14),
                    shoot_speed: 12.0,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(97),
            ItemDefinition {
                name: "Musket Ball".into(),
                max_stack: 9999,
                damage: 7,
                consumable: true,
                value: 7,
                shoot: Some(14),
                shoot_speed: 4.0,
                ..Default::default()
            },
        );
        for (id, name, value) in [
            (57, "Demonite Bar", 15_000),
            (117, "Meteorite Bar", 7_000),
            (1257, "Crimtane Bar", 19_500),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(239)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    rare: 1,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, tile) in [(116, 37), (880, 204)] {
            let def = self.items.get_mut(&ItemId(id)).unwrap();
            def.creates_tile = Some(TileId(tile));
            def.use_time = 10;
            def.use_animation = 15;
            def.auto_reuse = true;
        }
        self.register(
            ItemId::COPPER_PICKAXE,
            ItemDefinition {
                name: "Copper Pickaxe".to_string(),
                max_stack: 1,
                damage: 4,
                knockback: 1.0,
                use_time: 15,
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
                max_stack: 9999,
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
            ItemId::COPPER_AXE,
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
            ItemId::COPPER_SHORTSWORD,
            ItemDefinition {
                name: "Copper Shortsword".into(),
                max_stack: 1,
                damage: 8,
                knockback: 4.0,
                use_time: 14,
                use_animation: 18,
                value: 70,
                ..Default::default()
            },
        );
        self.register(
            ItemId::COPPER_BROADSWORD,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                knockback: 3.0,
                use_time: 15,
                use_animation: 15,
                auto_reuse: false,
                pickaxe_power: 0,
                axe_power: 0,
                hammer_power: 0,
                creates_tile: None,
                creates_wall: None,
                consumable: true,
                rare: 0,
                value: 40,
                mana: 0,
                shoot: Some(4),
                shoot_speed: 3.4,
                magic: false,
            },
        );

        self.register(
            ItemId::LESSER_HEALING_POTION, // 28
            ItemDefinition {
                name: "Lesser Healing Potion".to_string(),
                max_stack: 9999,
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
                use_time: 13,
                use_animation: 19,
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
                use_time: 11,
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
                use_animation: 20,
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
            ItemId::DUAL_HOOK, // 437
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
                max_stack: 9999,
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
            ItemId::WOODEN_TABLE, // 32
            ItemDefinition {
                name: "Wooden Table".to_string(),
                max_stack: 9999,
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
                max_stack: 9999,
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
                rare: 1,
                value: 500,
                mana: 0,
                shoot: None,
                shoot_speed: 0.0,
                magic: false,
            },
        );

        self.register(
            ItemId::MANA_CRYSTAL, // 109
            ItemDefinition {
                name: "Mana Crystal".to_string(),
                max_stack: 9999,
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
            ItemId::MANA_POTION, // 189
            ItemDefinition {
                name: "Mana Potion".to_string(),
                max_stack: 9999,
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

        // Milestone 11: Materials, blocks, stations, summons, gear, weapons
        // Materials, Seeds, Blocks, Stations
        for (id, name, max_stack, rare, value) in [
            (331, "Jungle Spores", 9999, 1, 200),
            (209, "Stinger", 9999, 0, 150),
            (210, "Vine", 9999, 0, 400),
            (362, "Tattered Cloth", 9999, 0, 100),
            (2431, "Bee Wax", 9999, 1, 200),
            (5070, "Flinx Fur", 9999, 0, 100),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Placeable Blocks & Crafting Stations
        // Keep 1124 Hive Block, 1125 Honey Block, 998 Solidifier (Tile 220), 997 Extractinator (Tile 219)
        for (id, tile, value, rare, name) in [
            (1124, 225, 0, 0, "Hive"),
            (1125, 229, 0, 0, "Honey Block"),
            (997, 219, 20_000, 2, "Extractinator"),
            (998, 220, 20_000, 1, "Solidifier"),
            (398, 114, 100_000, 1, "Tinkerer's Workshop"),
            (1430, 243, 70_000, 2, "Imbuing Station"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 15,
                    use_animation: 15,
                    auto_reuse: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Boss Summons & Crowns
        for (id, name, max_stack, rare, value) in [
            (264, "Gold Crown", 1, 0, 10_000),
            (715, "Platinum Crown", 1, 0, 15_000),
            (560, "Slime Crown", 9999, 1, 1_000),
            (361, "Goblin Battle Standard", 9999, 1, 2_000),
            (4271, "Bloody Tear", 9999, 1, 0),
            (1133, "Abeemination", 9999, 1, 2_000),
            (5120, "Deer Thing", 9999, 1, 2_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack,
                    consumable: id != 264 && id != 715,
                    use_time: if matches!(id, 361 | 560 | 1133 | 4271 | 5120) {
                        45
                    } else {
                        15
                    },
                    use_animation: if matches!(id, 361 | 560 | 1133 | 4271 | 5120) {
                        45
                    } else {
                        15
                    },
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Expert Treasure Bags
        for (id, name) in [
            (3318, "Treasure Bag (King Slime)"),
            (3322, "Treasure Bag (Queen Bee)"),
            (3323, "Treasure Bag (Skeletron)"),
            (5111, "Treasure Bag (Deerclops)"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    rare: -12,
                    value: 0,
                    ..Default::default()
                },
            );
        }

        // Accessories & Mobility
        for (id, name, rare, value) in [
            (128, "Rocket Boots", 1, 50_000),
            (223, "Nature's Gift", 1, 10_000),
            (397, "Obsidian Shield", 4, 50_000),
            (405, "Spectre Boots", 3, 40_000),
            (407, "Toolbelt", 1, 100_000),
            (486, "Ruler", 1, 1_000),
            (555, "Mana Flower", 3, 20_000),
            (887, "Bezoar", 2, 100_000),
            (907, "Lava Waders", 5, 80_000),
            (908, "Water Walking Boots", 2, 40_000),
            (1132, "Honey Comb", 3, 40_000),
            (1158, "Pygmy Necklace", 7, 200_000),
            (1578, "Sweetheart Necklace", 3, 80_000),
            (1862, "Frostspark Boots", 5, 80_000),
            (3090, "Royal Gel", -12, 100_000),
            (3212, "Shark Tooth Necklace", 1, 30_000),
            (3213, "Money Trough", 2, 30_000),
            (3333, "Hive Pack", -12, 100_000),
            (3360, "Stinger Necklace", 3, 70_000),
            (4038, "Lightning Boots", 4, 60_000),
            (5000, "Terraspark Boots", 7, 100_000),
            (5100, "Bone Helm", -12, 100_000),
            (5113, "Radio Thing", 2, 20_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Hooks
        for (id, name, speed, value) in [
            (185, "Ivy Whip", 13.0, 40_000),
            (2585, "Slime Hook", 13.0, 20_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 2,
                    value,
                    shoot: Some(13),
                    shoot_speed: speed,
                    ..Default::default()
                },
            );
        }

        // Armor pieces (Ninja & Bee)
        for (id, name, rare, value) in [
            (256, "Ninja Hood", 1, 20_000),
            (257, "Ninja Shirt", 1, 40_000),
            (258, "Ninja Pants", 1, 30_000),
            (2361, "Bee Headgear", 3, 40_000),
            (2362, "Bee Breastplate", 3, 30_000),
            (2363, "Bee Greaves", 3, 30_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Mounts, Pets, Light Pets & Vanity
        for (id, name, rare, value) in [
            (1129, "Hive Wand", 2, 20_000),
            (1170, "Nectar", 3, 50_000),
            (2108, "Queen Bee Mask", 1, 15_000),
            (2430, "Slimy Saddle", 2, 50_000),
            (2493, "King Slime Mask", 1, 15_000),
            (2502, "Honeyed Goggles", 3, 50_000),
            (4797, "Royal Delight", -13, 50_000),
            (4802, "Sparkling Honey", -13, 50_000),
            (5090, "Deerclops Eyeball", -13, 50_000),
            (5098, "Eye Bone", 2, 40_000),
            (5101, "Eyebrella", 2, 20_000),
            (5109, "Deerclops Mask", 1, 15_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Trophies & Relics
        for (id, name, value, rare) in [
            (1364, "Queen Bee Trophy", 10_000, 1),
            (2489, "King Slime Trophy", 10_000, 1),
            (5108, "Deerclops Trophy", 10_000, 1),
            (4927, "Skeletron Relic", 10_000, -13),
            (4928, "Queen Bee Relic", 10_000, -13),
            (4929, "King Slime Relic", 10_000, -13),
            (5110, "Deerclops Relic", 10_000, -13),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Weapons
        // Spiky Ball & Beenade (consumable / thrown)
        self.register(
            ItemId(161),
            ItemDefinition {
                name: "Spiky Ball".into(),
                damage: 15,
                knockback: 1.0,
                use_time: 15,
                use_animation: 15,
                consumable: true,
                max_stack: 9999,
                rare: 0,
                value: 16,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1130),
            ItemDefinition {
                name: "Beenade".into(),
                damage: 14,
                knockback: 1.0,
                use_time: 15,
                use_animation: 15,
                consumable: true,
                max_stack: 9999,
                rare: 2,
                value: 500,
                shoot: Some(181),
                shoot_speed: 10.0,
                ..Default::default()
            },
        );

        // Melee Weapons
        for (id, name, damage, delay, kb, rare, value) in [
            (190, "Blade of Grass", 28, 30, 4.5, 3, 54_000),
            (1123, "Bee Keeper", 30, 20, 5.3, 3, 100_000),
            (3282, "Amazon", 18, 25, 3.5, 3, 26_000),
            (3285, "Rally", 14, 25, 3.5, 1, 10_000),
            (5095, "Lucy the Axe", 27, 17, 7.0, 3, 45_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    damage,
                    knockback: kb,
                    use_time: delay,
                    use_animation: delay,
                    auto_reuse: true,
                    max_stack: 1,
                    axe_power: if id == 5095 { 150 } else { 0 },
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Thorn Chakram
        self.register(
            ItemId(191),
            ItemDefinition {
                name: "Thorn Chakram".into(),
                damage: 25,
                knockback: 5.0,
                use_time: 15,
                use_animation: 15,
                max_stack: 1,
                rare: 3,
                value: 30_000,
                shoot: Some(1),
                shoot_speed: 13.0,
                ..Default::default()
            },
        );

        // Ranged Weapons
        for (id, name, damage, delay, kb, speed, rare, value) in [
            (160, "Harpoon", 25, 30, 6.0, 11.0, 1, 10_000),
            (986, "Blowgun", 27, 25, 4.0, 11.0, 2, 50_000),
            (2888, "The Bee's Knees", 23, 23, 3.0, 8.0, 3, 100_000),
            (4381, "Blood Rain Bow", 14, 19, 3.0, 12.0, 2, 40_000),
            (5117, "Pew-matic Horn", 21, 27, 5.5, 10.0, 2, 40_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    damage,
                    knockback: kb,
                    use_time: delay,
                    use_animation: delay,
                    auto_reuse: id != 160,
                    max_stack: 1,
                    rare,
                    value,
                    shoot: Some(1),
                    shoot_speed: speed,
                    ..Default::default()
                },
            );
        }

        // Chum Caster (Fishing Pole)
        self.register(
            ItemId(4325),
            ItemDefinition {
                name: "Chum Caster".into(),
                max_stack: 1,
                rare: 2,
                value: 30_000,
                ..Default::default()
            },
        );

        // Magic Weapons
        for (id, name, damage, delay, kb, mana, speed, rare, value) in [
            (1121, "Bee Gun", 9, 11, 1.0, 5, 11.0, 3, 100_000),
            (5118, "Weather Pain", 13, 30, 2.0, 15, 10.0, 2, 40_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    damage,
                    knockback: kb,
                    use_time: delay,
                    use_animation: delay,
                    auto_reuse: true,
                    mana,
                    magic: true,
                    max_stack: 1,
                    rare,
                    value,
                    shoot: Some(189),
                    shoot_speed: speed,
                    ..Default::default()
                },
            );
        }

        // Slime Gun (Novelty)
        self.register(
            ItemId(2610),
            ItemDefinition {
                name: "Slime Gun".into(),
                use_time: 15,
                use_animation: 15,
                auto_reuse: true,
                max_stack: 1,
                rare: 1,
                value: 20_000,
                ..Default::default()
            },
        );

        // Summon Weapons (Minion Staves & Sentries)
        for (id, name, damage, delay, kb, rare, value) in [
            (1309, "Slime Staff", 8, 28, 2.0, 2, 20_000),
            (2364, "Hornet Staff", 11, 36, 2.0, 3, 40_000),
            (4273, "Vampire Frog Staff", 11, 36, 5.0, 2, 35_000),
            (5119, "Houndius Shootius", 24, 30, 4.5, 2, 40_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    damage,
                    knockback: kb,
                    use_time: delay,
                    use_animation: delay,
                    mana: 10,
                    max_stack: 1,
                    rare,
                    value,
                    shoot: Some(1),
                    shoot_speed: 10.0,
                    ..Default::default()
                },
            );
        }

        // Snapthorn (Summon Whip)
        self.register(
            ItemId(4913),
            ItemDefinition {
                name: "Snapthorn".into(),
                damage: 18,
                knockback: 1.5,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                max_stack: 1,
                rare: 3,
                value: 35_000,
                shoot: Some(912),
                shoot_speed: 1.0,
                ..Default::default()
            },
        );

        // CRITICAL v1.4.5.0: ItemId::SLIME_SPEAR (5687) = 9 melee damage (NOT 12 from 1.4.5.7)
        self.register(
            ItemId::SLIME_SPEAR, // 5687
            ItemDefinition {
                name: "Slime Spear".into(),
                damage: 9,
                knockback: 4.0,
                use_time: 24,
                use_animation: 24,
                auto_reuse: true,
                max_stack: 1,
                rare: 1,
                value: 20_000,
                shoot: Some(1103),
                shoot_speed: 3.5,
                ..Default::default()
            },
        );

        // CRITICAL v1.4.5.0: ItemId::SLIME_WHIP (5688) = 12 summon damage (3 tag)
        self.register(
            ItemId::SLIME_WHIP, // 5688
            ItemDefinition {
                name: "Slime Whip".into(),
                damage: 12,
                knockback: 1.0,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                max_stack: 1,
                rare: 1,
                value: 20_000,
                shoot: Some(1104),
                shoot_speed: 1.0,
                ..Default::default()
            },
        );

        // Milestone 12: Wall of Flesh, Underworld, Hardmode Transition, Souls & Ores
        // Guide Voodoo Doll (267)
        self.register(
            ItemId(267),
            ItemDefinition {
                name: "Guide Voodoo Doll".into(),
                max_stack: 9999,
                rare: 3,
                value: 2_000,
                ..Default::default()
            },
        );

        // Pwnhammer (367): hammer power 80%
        self.register(
            ItemId(367),
            ItemDefinition {
                name: "Pwnhammer".into(),
                damage: 26,
                knockback: 7.5,
                use_time: 27,
                use_animation: 27,
                hammer_power: 80,
                auto_reuse: true,
                max_stack: 1,
                rare: 4,
                value: 80_000,
                ..Default::default()
            },
        );

        // Treasure Bag (Wall of Flesh) (3330 & 3324)
        for bag_id in [3324, 3330] {
            self.register(
                ItemId(bag_id),
                ItemDefinition {
                    name: "Treasure Bag (Wall of Flesh)".into(),
                    consumable: true,
                    max_stack: 9999,
                    rare: -12,
                    value: 0,
                    ..Default::default()
                },
            );
        }

        // Breaker Blade (426)
        self.register(
            ItemId(426),
            ItemDefinition {
                name: "Breaker Blade".into(),
                damage: 70,
                knockback: 8.0,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                max_stack: 1,
                rare: 4,
                value: 300_000,
                ..Default::default()
            },
        );

        // Clockwork Assault Rifle (434)
        self.register(
            ItemId(434),
            ItemDefinition {
                name: "Clockwork Assault Rifle".into(),
                damage: 19,
                knockback: 1.0,
                use_time: 12,
                use_animation: 12,
                auto_reuse: false,
                max_stack: 1,
                rare: 4,
                value: 250_000,
                shoot: Some(10),
                shoot_speed: 7.0,
                ..Default::default()
            },
        );

        // Laser Rifle (514 & 435 alias)
        for id in [514, 435] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: "Laser Rifle".into(),
                    damage: 33,
                    knockback: 2.0,
                    mana: 8,
                    use_time: 12,
                    use_animation: 12,
                    auto_reuse: true,
                    magic: true,
                    max_stack: 1,
                    rare: 4,
                    value: 250_000,
                    shoot: Some(88),
                    shoot_speed: 10.0,
                    ..Default::default()
                },
            );
        }

        // Firecracker (4912)
        self.register(
            ItemId(4912),
            ItemDefinition {
                name: "Firecracker".into(),
                damage: 40,
                knockback: 2.0,
                use_time: 28,
                use_animation: 28,
                auto_reuse: true,
                max_stack: 1,
                rare: 4,
                value: 200_000,
                shoot: Some(913),
                shoot_speed: 1.0,
                ..Default::default()
            },
        );

        // Emblems: Warrior (490), Ranger (489), Sorcerer (491), Summoner (2998)
        for (id, name) in [
            (490, "Warrior Emblem"),
            (489, "Ranger Emblem"),
            (491, "Sorcerer Emblem"),
            (2998, "Summoner Emblem"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 4,
                    value: 100_000,
                    ..Default::default()
                },
            );
        }

        // Demon Heart (3335)
        self.register(
            ItemId(3335),
            ItemDefinition {
                name: "Demon Heart".into(),
                consumable: true,
                max_stack: 1,
                rare: -12,
                value: 0,
                ..Default::default()
            },
        );

        // Hellstone (174) & Hellstone Bar (175)
        self.register(
            ItemId(174),
            ItemDefinition {
                name: "Hellstone".into(),
                creates_tile: Some(TileId(58)),
                max_stack: 9999,
                rare: 2,
                value: 100,
                ..Default::default()
            },
        );
        self.register(
            ItemId(175),
            ItemDefinition {
                name: "Hellstone Bar".into(),
                max_stack: 9999,
                rare: 2,
                value: 2_400,
                ..Default::default()
            },
        );

        // Molten Gear: Pickaxe (122), Volcano (121), Molten Fury (120), Armor (231..=233)
        self.register(
            ItemId(122),
            ItemDefinition {
                name: "Molten Pickaxe".into(),
                pickaxe_power: 100,
                damage: 18,
                knockback: 2.0,
                use_time: 18,
                use_animation: 18,
                auto_reuse: true,
                max_stack: 1,
                rare: 3,
                value: 54_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(121),
            ItemDefinition {
                name: "Volcano".into(),
                damage: 40,
                knockback: 6.5,
                use_time: 40,
                use_animation: 40,
                auto_reuse: false,
                max_stack: 1,
                rare: 3,
                value: 54_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(120),
            ItemDefinition {
                name: "Molten Fury".into(),
                damage: 31,
                knockback: 2.0,
                use_time: 22,
                use_animation: 22,
                auto_reuse: false,
                max_stack: 1,
                rare: 3,
                value: 54_000,
                shoot: Some(1),
                shoot_speed: 8.0,
                ..Default::default()
            },
        );
        for (id, name) in [
            (231, "Molten Helmet"),
            (232, "Molten Breastplate"),
            (233, "Molten Greaves"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 3,
                    value: 45_000,
                    ..Default::default()
                },
            );
        }

        // Hardmode Ores and Bars
        for (ore_id, ore_tile, bar_id, name_prefix, ore_val, bar_val) in [
            (364, 107, 381, "Cobalt", 350, 14_000),
            (1104, 221, 1184, "Palladium", 450, 18_000),
            (365, 108, 382, "Mythril", 550, 22_000),
            (1105, 222, 1185, "Orichalcum", 650, 26_000),
            (366, 111, 391, "Adamantite", 800, 32_000),
            (1106, 223, 1186, "Titanium", 900, 36_000),
        ] {
            self.register(
                ItemId(ore_id),
                ItemDefinition {
                    name: format!("{} Ore", name_prefix),
                    creates_tile: Some(TileId(ore_tile)),
                    max_stack: 9999,
                    rare: 4,
                    value: ore_val,
                    ..Default::default()
                },
            );
            self.register(
                ItemId(bar_id),
                ItemDefinition {
                    name: format!("{} Bar", name_prefix),
                    max_stack: 9999,
                    rare: 4,
                    value: bar_val,
                    ..Default::default()
                },
            );
        }
        // Canonical Orichalcum Bar (1191) and Titanium Bar (1198) used by crafting recipes.
        for (bar_id, name, val) in [
            (1191, "Orichalcum Bar", 26_000),
            (1198, "Titanium Bar", 36_000),
        ] {
            self.register(
                ItemId(bar_id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare: 4,
                    value: val,
                    ..Default::default()
                },
            );
        }
        // Hardmode Pickaxes (required to mine Mythril/Orichalcum 110% and Adamantite/Titanium 150%+ ores).
        for (id, name, pick_power, axe_power, damage, rare, value) in [
            (776, "Cobalt Pickaxe", 110, 0, 10, 4, 54_000),
            (1200, "Palladium Pickaxe", 130, 0, 12, 4, 72_000),
            (777, "Mythril Pickaxe", 150, 0, 15, 4, 81_000),
            (1201, "Orichalcum Pickaxe", 165, 0, 17, 4, 99_000),
            (778, "Adamantite Pickaxe", 180, 0, 20, 4, 108_000),
            (1202, "Titanium Pickaxe", 190, 0, 22, 4, 126_000),
            (990, "Pickaxe Axe", 200, 110, 35, 5, 220_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    pickaxe_power: pick_power,
                    axe_power,
                    damage,
                    knockback: 4.5,
                    use_time: 14,
                    use_animation: 18,
                    auto_reuse: true,
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Crystal Shard (502), Soul of Light (520), Soul of Night (521)
        self.register(
            ItemId(502),
            ItemDefinition {
                name: "Crystal Shard".into(),
                creates_tile: Some(TileId(129)),
                max_stack: 9999,
                rare: 4,
                value: 1_600,
                ..Default::default()
            },
        );
        self.register(
            ItemId(520),
            ItemDefinition {
                name: "Soul of Light".into(),
                max_stack: 9999,
                rare: 5,
                value: 2_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(521),
            ItemDefinition {
                name: "Soul of Night".into(),
                max_stack: 9999,
                rare: 5,
                value: 2_000,
                ..Default::default()
            },
        );

        // Wall of Flesh Vanity / Relic / Trophy / Pet
        self.register(
            ItemId(2112),
            ItemDefinition {
                name: "Wall of Flesh Mask".into(),
                max_stack: 1,
                rare: 1,
                value: 0,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1365),
            ItemDefinition {
                name: "Wall of Flesh Trophy".into(),
                creates_tile: Some(TileId(89)),
                max_stack: 9999,
                rare: 1,
                value: 10_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(4930),
            ItemDefinition {
                name: "Wall of Flesh Relic".into(),
                creates_tile: Some(TileId(617)),
                max_stack: 9999,
                rare: -13,
                value: 10_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(4798),
            ItemDefinition {
                name: "Goat Skull".into(),
                max_stack: 1,
                rare: -13,
                value: 50_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(5065),
            ItemDefinition {
                name: "Badger's Hat".into(),
                max_stack: 1,
                rare: 1,
                value: 10_000,
                ..Default::default()
            },
        );

        // Hardmode Shop items: Disco Ball (488), Empty Bullet (515), Explosive Powder (522), Shotgun (534)
        self.register(
            ItemId(488),
            ItemDefinition {
                name: "Disco Ball".into(),
                creates_tile: Some(TileId(135)),
                max_stack: 9999,
                rare: 4,
                value: 30_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(510),
            ItemDefinition {
                name: "Wire Cutter".into(),
                max_stack: 1,
                rare: 1,
                value: 20_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(515),
            ItemDefinition {
                name: "Empty Bullet".into(),
                max_stack: 9999,
                rare: 1,
                value: 3,
                ..Default::default()
            },
        );
        self.register(
            ItemId(522),
            ItemDefinition {
                name: "Explosive Powder".into(),
                max_stack: 9999,
                rare: 1,
                value: 1_200,
                ..Default::default()
            },
        );
        self.register(
            ItemId(534),
            ItemDefinition {
                name: "Shotgun".into(),
                damage: 24,
                knockback: 6.5,
                use_time: 45,
                use_animation: 45,
                auto_reuse: false,
                max_stack: 1,
                rare: 4,
                value: 250_000,
                shoot: Some(10),
                shoot_speed: 7.5,
                ..Default::default()
            },
        );

        // Underworld Drops: Demon Scythe (272), Obsidian Rose (1323), Plumber's Hat (251), Magma Stone (1322), Cascade (3281), Hel-Fire (3286)
        self.register(
            ItemId(272),
            ItemDefinition {
                name: "Demon Scythe".into(),
                damage: 35,
                knockback: 5.0,
                mana: 14,
                use_time: 19,
                use_animation: 19,
                auto_reuse: true,
                magic: true,
                max_stack: 1,
                rare: 3,
                value: 40_000,
                shoot: Some(83),
                shoot_speed: 0.2,
                ..Default::default()
            },
        );

        self.register(
            ItemId(1323),
            ItemDefinition {
                name: "Obsidian Rose".into(),
                max_stack: 1,
                rare: 3,
                value: 40_000,
                ..Default::default()
            },
        );

        self.register(
            ItemId(251),
            ItemDefinition {
                name: "Plumber's Hat".into(),
                max_stack: 1,
                rare: 1,
                value: 4_000,
                ..Default::default()
            },
        );

        self.register(
            ItemId(1322),
            ItemDefinition {
                name: "Magma Stone".into(),
                max_stack: 1,
                rare: 3,
                value: 40_000,
                ..Default::default()
            },
        );

        self.register(
            ItemId(3281),
            ItemDefinition {
                name: "Cascade".into(),
                damage: 27,
                knockback: 4.5,
                use_time: 25,
                use_animation: 25,
                auto_reuse: true,
                max_stack: 1,
                rare: 3,
                value: 50_000,
                shoot: Some(545),
                shoot_speed: 16.0,
                ..Default::default()
            },
        );

        self.register(
            ItemId(3286),
            ItemDefinition {
                name: "Hel-Fire".into(),
                damage: 45,
                knockback: 4.5,
                use_time: 25,
                use_animation: 25,
                auto_reuse: true,
                max_stack: 1,
                rare: 4,
                value: 80_000,
                shoot: Some(550),
                shoot_speed: 16.0,
                ..Default::default()
            },
        );

        // Milestone 13: Wiring & Mechanisms
        self.register(
            ItemId(530),
            ItemDefinition {
                name: "Wire".into(),
                max_stack: 9999,
                consumable: true,
                value: 500,
                ..Default::default()
            },
        );
        for (id, name) in [
            (509, "Wrench"),
            (850, "Blue Wrench"),
            (851, "Green Wrench"),
            (3612, "Yellow Wrench"),
            (3625, "Multicolor Wrench"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: if id == 3625 { 3 } else { 1 },
                    value: if id == 3625 { 50_000 } else { 20_000 },
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(849),
            ItemDefinition {
                name: "Actuator".into(),
                max_stack: 9999,
                consumable: true,
                value: 1_000,
                ..Default::default()
            },
        );
        for (id, tile, name) in [(581, 142, "Inlet Pump"), (582, 143, "Outlet Pump")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    value: 2_000,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(531),
            ItemDefinition {
                name: "Switch".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(136)),
                consumable: true,
                value: 2_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(532),
            ItemDefinition {
                name: "Lever".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(132)),
                consumable: true,
                value: 3_000,
                ..Default::default()
            },
        );
        for (id, name) in [
            (529, "Red Pressure Plate"),
            (541, "Green Pressure Plate"),
            (542, "Gray Pressure Plate"),
            (543, "Brown Pressure Plate"),
            (852, "Blue Pressure Plate"),
            (853, "Yellow Pressure Plate"),
            (1151, "Lihzahrd Pressure Plate"),
            (3630, "Orange Weighted Pressure Plate"),
            (3707, "Teal Pressure Pad"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(135)),
                    consumable: true,
                    value: 5_000,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (583, "1 Second Timer"),
            (584, "3 Second Timer"),
            (585, "5 Second Timer"),
            (4484, "1/2 Second Timer"),
            (4485, "1/4 Second Timer"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(144)),
                    consumable: true,
                    value: 20_000,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(1263),
            ItemDefinition {
                name: "Teleporter".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(235)),
                consumable: true,
                value: 25_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2340),
            ItemDefinition {
                name: "Minecart Track".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(314)),
                consumable: true,
                value: 10,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2343),
            ItemDefinition {
                name: "Minecart".into(),
                max_stack: 1,
                rare: 1,
                value: 10_000,
                ..Default::default()
            },
        );

        // Milestone 13: Fishing Poles (authentic Terraria v1.4.5.0 IDs, conflict-free with fish 2290/2297)
        for (id, name, rare, val) in [
            (2289, "Wood Fishing Pole", 0, 20),
            (2291, "Reinforced Fishing Pole", 1, 1_000),
            (2292, "Fisher of Souls", 1, 10_000),
            (2293, "Fleshcatcher", 1, 10_000),
            (2294, "Golden Fishing Rod", 4, 500_000),
            (2295, "Mechanic's Fishing Rod", 2, 200_000),
            (2296, "Sitting Duck's Fishing Pole", 3, 350_000),
            (2421, "Hotline Fishing Hook", 3, 300_000),
            (2422, "Fiberglass Fishing Pole", 2, 30_000),
            (4382, "Scarab Fishing Rod", 1, 10_000),
            (4325, "Chum Caster", 2, 30_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value: val,
                    ..Default::default()
                },
            );
        }

        // Milestone 13: Bait
        for (id, name, val) in [
            (2002, "Worm", 50),
            (2674, "Apprentice Bait", 100),
            (2675, "Journeyman Bait", 300),
            (2676, "Master Bait", 1_000),
            (2006, "Monarch Butterfly", 25),
            (2007, "Purple Emperor Butterfly", 350),
            (2008, "Red Admiral Butterfly", 100),
            (2009, "Ulysses Butterfly", 200),
            (2010, "Sulphur Butterfly", 50),
            (2011, "Tree Nymph Butterfly", 1_000),
            (2012, "Zebra Swallowtail Butterfly", 75),
            (2013, "Julia Butterfly", 250),
            (2014, "Gold Butterfly", 100_000),
            (2004, "Grasshopper", 20),
            (3192, "Gold Grasshopper", 100_000),
            (3191, "Gold Worm", 100_000),
            (2005, "Glowing Snail", 500),
            (2003, "Snail", 50),
            (1992, "Firefly", 50),
            (1993, "Lightning Bug", 150),
            (2016, "Black Scorpion", 150),
            (2015, "Scorpion", 100),
            (3194, "Buggy", 400),
            (3193, "Sluggy", 250),
            (3195, "Grubby", 150),
            (2673, "Truffle Worm", 100_000),
            (4345, "Ladybug", 50),
            (4346, "Gold Ladybug", 100_000),
            (4477, "Magma Snail", 500),
            (4478, "Lavafly", 250),
            (4479, "Hell Butterfly", 150),
            (4896, "Hell Butterfly", 150),
            (4897, "Lavafly", 250),
            (4898, "Magma Snail", 500),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    value: val,
                    ..Default::default()
                },
            );
        }

        // Milestone 13: Crates
        for (id, name, val) in [
            (2334, "Wooden Crate", 1_000),
            (2335, "Iron Crate", 5_000),
            (2336, "Golden Crate", 20_000),
            (3203, "Corrupt Crate", 10_000),
            (3204, "Crimson Crate", 10_000),
            (3205, "Dungeon Crate", 10_000),
            (3206, "Sky Crate", 10_000),
            (3207, "Hallowed Crate", 10_000),
            (3208, "Jungle Crate", 10_000),
            (4405, "Frozen Crate", 10_000),
            (4407, "Oasis Crate", 10_000),
            (4877, "Obsidian Crate", 10_000),
            (5002, "Ocean Crate", 10_000),
            (3979, "Pearlwood Crate", 1_000),
            (3980, "Mythril Crate", 5_000),
            (3981, "Titanium Crate", 20_000),
            (3982, "Defiled Crate", 10_000),
            (3983, "Hematic Crate", 10_000),
            (3984, "Stockade Crate", 10_000),
            (3985, "Azure Crate", 10_000),
            (3986, "Divine Crate", 10_000),
            (3987, "Bramble Crate", 10_000),
            (4406, "Boreal Crate", 10_000),
            (4408, "Mirage Crate", 10_000),
            (4878, "Hellstone Crate", 10_000),
            (5003, "Seaside Crate", 10_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    value: val,
                    ..Default::default()
                },
            );
        }

        // Milestone 13: Caught Fish (Water, Lava, and Honey)
        for (id, name, rare, val, consumable) in [
            (2290, "Bass", 0, 500, false),
            (2297, "Trout", 0, 500, false),
            (2298, "Salmon", 0, 750, false),
            (2299, "Atlantic Cod", 0, 750, false),
            (2300, "Neon Tetra", 0, 1_500, false),
            (2301, "Tuna", 0, 750, false),
            (2302, "Red Snapper", 0, 750, false),
            (2303, "Armored Cavefish", 1, 1_500, false),
            (2304, "Damselfish", 1, 3_000, false),
            (2305, "Crimson Tigerfish", 1, 750, false),
            (2306, "Frost Minnow", 1, 1_500, false),
            (2307, "Princess Fish", 1, 2_500, false),
            (2308, "Golden Carp", 4, 100_000, false),
            (2309, "Specular Fish", 1, 750, false),
            (2310, "Prismite", 2, 2_000, false),
            (2311, "Variegated Lardfish", 1, 1_500, false),
            (2312, "Flarefin Koi", 3, 15_000, false),
            (2313, "Double Cod", 1, 750, false),
            (2314, "Honeyfin", 1, 1_500, true),
            (2315, "Obsidifish", 1, 1_500, false),
            (2316, "Chaos Fish", 2, 2_500, false),
            (2318, "Ebonkoi", 1, 1_500, false),
            (2319, "Hemopiranha", 1, 1_500, false),
            (4401, "Flounder", 0, 750, false),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable,
                    rare,
                    value: val,
                    ..Default::default()
                },
            );
        }

        // Milestone 13: Fishing Junk
        for (id, name) in [(2337, "Old Shoe"), (2338, "Seaweed"), (2339, "Tin Can")] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare: -1,
                    value: 0,
                    ..Default::default()
                },
            );
        }

        // Milestone 13: Fishing Accessories
        self.register(
            ItemId(2423),
            ItemDefinition {
                name: "Frog Leg".into(),
                max_stack: 1,
                rare: 2,
                value: 10_000,
                ..Default::default()
            },
        );

        // Milestone 13: Quest Fish (all 41)
        for (id, name) in [
            (2450, "Batfish"),
            (2451, "Bumblebee Tuna"),
            (2452, "Catfish"),
            (2453, "Cloudfish"),
            (2454, "Cursedfish"),
            (2455, "Dirtfish"),
            (2456, "Dynamite Fish"),
            (2457, "Eater of Plankton"),
            (2458, "Fallen Starfish"),
            (2459, "The Fish of Cthulhu"),
            (2460, "Fishotron"),
            (2461, "Harpyfish"),
            (2462, "Hungerfish"),
            (2463, "Ichorfish"),
            (2464, "Jewelfish"),
            (2465, "Mirage Fish"),
            (2466, "Mutant Flinxfin"),
            (2467, "Pengfish"),
            (2468, "Pixiefish"),
            (2469, "Spiderfish"),
            (2470, "Tundra Trout"),
            (2471, "Unicorn Fish"),
            (2472, "Guide Voodoo Fish"),
            (2473, "Wyverntail"),
            (2474, "Zombie Fish"),
            (2475, "Amanita Fungifin"),
            (2476, "Angelfish"),
            (2477, "Bloody Manowar"),
            (2478, "Bonefish"),
            (2479, "Bunnyfish"),
            (2480, "Cap'n Tunabeard"),
            (2481, "Clownfish"),
            (2482, "Demonic Hellfish"),
            (2483, "Derpfish"),
            (2484, "Fishron"),
            (2485, "Infected Scabbardfish"),
            (2486, "Mudfish"),
            (2487, "Slimefish"),
            (2488, "Tropical Barracuda"),
            (4393, "Scarab Fish"),
            (4394, "Scorpio Fish"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: -11,
                    value: 750,
                    ..Default::default()
                },
            );
        }

        // Milestone 13: Angler Armor & Fishing Potions
        for (id, name) in [
            (2367, "Angler Hat"),
            (2368, "Angler Vest"),
            (2369, "Angler Pants"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 1,
                    value: 10_000,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (2355, "Sonar Potion"),
            (2356, "Crate Potion"),
            (2354, "Fishing Potion"),
            (2346, "Endurance Potion"),
            (2345, "Lifeforce Potion"),
            (2349, "Wrath Potion"),
            (2347, "Rage Potion"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    value: 200,
                    ..Default::default()
                },
            );
        }

        // Milestone 15: Hardmode Souls & Materials
        self.register(
            ItemId(575),
            ItemDefinition {
                name: "Soul of Flight".into(),
                max_stack: 9999,
                rare: 5,
                value: 2_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(547),
            ItemDefinition {
                name: "Soul of Might".into(),
                max_stack: 9999,
                rare: 5,
                value: 8_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(548),
            ItemDefinition {
                name: "Soul of Sight".into(),
                max_stack: 9999,
                rare: 5,
                value: 8_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(549),
            ItemDefinition {
                name: "Soul of Fright".into(),
                max_stack: 9999,
                rare: 5,
                value: 8_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1225),
            ItemDefinition {
                name: "Hallowed Bar".into(),
                max_stack: 9999,
                rare: 4,
                value: 40_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(947),
            ItemDefinition {
                name: "Chlorophyte Ore".into(),
                max_stack: 9999,
                rare: 6,
                value: 600,
                creates_tile: Some(TileId(211)),
                consumable: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1006),
            ItemDefinition {
                name: "Chlorophyte Bar".into(),
                max_stack: 9999,
                rare: 6,
                value: 36_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3460),
            ItemDefinition {
                name: "Luminite".into(),
                max_stack: 9999,
                rare: 10,
                value: 600,
                creates_tile: Some(TileId(408)),
                consumable: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3467),
            ItemDefinition {
                name: "Luminite Bar".into(),
                max_stack: 9999,
                rare: 10,
                value: 24_000,
                ..Default::default()
            },
        );
        for (id, name) in [
            (3456, "Vortex Fragment"),
            (3457, "Nebula Fragment"),
            (3458, "Solar Fragment"),
            (3459, "Stardust Fragment"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare: 9,
                    value: 2_000,
                    ..Default::default()
                },
            );
        }
        self.register(
            ItemId(3549),
            ItemDefinition {
                name: "Ancient Manipulator".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(412)),
                consumable: true,
                use_time: 10,
                use_animation: 15,
                auto_reuse: true,
                rare: 9,
                value: 50_000,
                ..Default::default()
            },
        );
        // Underworld & Hardmode crafting stations
        for (id, name, tile_id, rare, value) in [
            (221, "Hellforge", 77, 2, 30_000),
            (525, "Mythril Anvil", 134, 4, 50_000),
            (1220, "Orichalcum Anvil", 134, 4, 50_000),
            (524, "Adamantite Forge", 133, 4, 100_000),
            (1221, "Titanium Forge", 133, 4, 100_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 99,
                    creates_tile: Some(TileId(tile_id)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, name, rare, use_time, value) in [
            (544, "Mechanical Eye", 5, 45, 0),
            (556, "Mechanical Worm", 5, 45, 0),
            (557, "Mechanical Skull", 5, 45, 0),
            (1293, "Lihzahrd Power Cell", 7, 15, 0),
            (3601, "Celestial Sigil", 10, 45, 0),
            (4961, "Prismatic Lacewing", 8, 15, 25_000),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    use_time,
                    use_animation: use_time,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Milestone 15: Boss Treasure Bags
        for (id, name) in [
            (3325, "Treasure Bag (The Twins)"),
            (3326, "Treasure Bag (The Destroyer)"),
            (3327, "Treasure Bag (Skeletron Prime)"),
            (3328, "Treasure Bag (Plantera)"),
            (3329, "Treasure Bag (Golem)"),
            (3331, "Treasure Bag (Duke Fishron)"),
            (3332, "Treasure Bag (Moon Lord)"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare: 12,
                    consumable: true,
                    ..Default::default()
                },
            );
        }

        // Milestone 15: Potions, Keys & Consumables
        self.register(
            ItemId(499),
            ItemDefinition {
                name: "Greater Healing Potion".into(),
                max_stack: 9999,
                rare: 3,
                value: 1_000,
                consumable: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1141),
            ItemDefinition {
                name: "Temple Key".into(),
                max_stack: 9999,
                rare: 7,
                consumable: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3384),
            ItemDefinition {
                name: "Portal Gun".into(),
                max_stack: 1,
                rare: 11,
                value: 100_000,
                ..Default::default()
            },
        );

        // Milestone 15: Mech Boss Expert/Master Items, Relics, Trophies & Masks
        for (id, name) in [
            (3354, "Mechanical Wheel Piece"),
            (3355, "Mechanical Wagon Piece"),
            (3356, "Mechanical Battery Piece"),
            (4804, "Pair of Eyeballs"),
            (4805, "Deactivated Probe"),
            (4806, "Robotic Skull Cube"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 12,
                    value: 50_000,
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (4934, "The Twins Relic"),
            (4935, "The Destroyer Relic"),
            (4936, "Skeletron Prime Relic"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare: 12,
                    value: 10_000,
                    creates_tile: Some(TileId(617)),
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (1360, "The Destroyer Trophy"),
            (1363, "Skeletron Prime Trophy"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare: 1,
                    value: 10_000,
                    creates_tile: Some(TileId(89)),
                    ..Default::default()
                },
            );
        }
        for (id, name) in [
            (2105, "Skeletron Prime Mask"),
            (2106, "The Twins Mask"),
            (2107, "The Destroyer Mask"),
        ] {
            self.register(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare: 1,
                    value: 750,
                    ..Default::default()
                },
            );
        }

        // Milestone 15: Plantera Gear & Drops
        self.register(
            ItemId(3337),
            ItemDefinition {
                name: "Spore Sac".into(),
                max_stack: 1,
                rare: 12,
                value: 200_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(758),
            ItemDefinition {
                name: "Grenade Launcher".into(),
                max_stack: 1,
                rare: 7,
                value: 300_000,
                damage: 60,
                knockback: 4.0,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1254),
            ItemDefinition {
                name: "Venus Magnum".into(),
                max_stack: 1,
                rare: 7,
                value: 250_000,
                damage: 50,
                knockback: 5.5,
                use_time: 8,
                use_animation: 8,
                auto_reuse: false,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1255),
            ItemDefinition {
                name: "Nettle Burst".into(),
                max_stack: 1,
                rare: 7,
                value: 250_000,
                damage: 35,
                knockback: 1.0,
                mana: 12,
                use_time: 28,
                use_animation: 28,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1295),
            ItemDefinition {
                name: "Leaf Blower".into(),
                max_stack: 1,
                rare: 7,
                value: 250_000,
                damage: 48,
                knockback: 4.0,
                mana: 4,
                use_time: 7,
                use_animation: 7,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1296),
            ItemDefinition {
                name: "Flower Pow".into(),
                max_stack: 1,
                rare: 7,
                value: 250_000,
                damage: 130,
                knockback: 7.5,
                use_time: 20,
                use_animation: 20,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1297),
            ItemDefinition {
                name: "Wasp Gun".into(),
                max_stack: 1,
                rare: 7,
                value: 250_000,
                damage: 31,
                knockback: 1.0,
                mana: 6,
                use_time: 11,
                use_animation: 11,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3018),
            ItemDefinition {
                name: "Seedler".into(),
                max_stack: 1,
                rare: 7,
                value: 300_000,
                damage: 50,
                knockback: 6.0,
                use_time: 28,
                use_animation: 28,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1305),
            ItemDefinition {
                name: "The Axe".into(),
                max_stack: 1,
                rare: 8,
                value: 350_000,
                damage: 72,
                knockback: 7.0,
                axe_power: 175,
                hammer_power: 100,
                use_time: 25,
                use_animation: 25,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1157),
            ItemDefinition {
                name: "Pygmy Staff".into(),
                max_stack: 1,
                rare: 7,
                value: 200_000,
                damage: 34,
                knockback: 2.0,
                mana: 10,
                use_time: 36,
                use_animation: 36,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1172),
            ItemDefinition {
                name: "Seedling".into(),
                max_stack: 1,
                rare: 7,
                value: 150_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2109),
            ItemDefinition {
                name: "Plantera Mask".into(),
                max_stack: 1,
                rare: 1,
                value: 750,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1366),
            ItemDefinition {
                name: "Plantera Trophy".into(),
                max_stack: 9999,
                rare: 1,
                value: 10_000,
                creates_tile: Some(TileId(89)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4937),
            ItemDefinition {
                name: "Plantera Relic".into(),
                max_stack: 9999,
                rare: 12,
                value: 10_000,
                creates_tile: Some(TileId(617)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4807),
            ItemDefinition {
                name: "Plantera Seedling".into(),
                max_stack: 1,
                rare: 12,
                value: 50_000,
                ..Default::default()
            },
        );

        // Milestone 15: Golem Gear & Drops
        self.register(
            ItemId(3336),
            ItemDefinition {
                name: "Shiny Stone".into(),
                max_stack: 1,
                rare: 12,
                value: 200_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2218),
            ItemDefinition {
                name: "Beetle Husk".into(),
                max_stack: 9999,
                rare: 8,
                value: 10_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1258),
            ItemDefinition {
                name: "Stynger".into(),
                max_stack: 1,
                rare: 8,
                value: 300_000,
                damage: 45,
                knockback: 3.0,
                use_time: 14,
                use_animation: 14,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1122),
            ItemDefinition {
                name: "Possessed Hatchet".into(),
                max_stack: 1,
                rare: 8,
                value: 300_000,
                damage: 80,
                knockback: 4.5,
                use_time: 14,
                use_animation: 14,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(865),
            ItemDefinition {
                name: "Sun Stone".into(),
                max_stack: 1,
                rare: 8,
                value: 200_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(864),
            ItemDefinition {
                name: "Eye of the Golem".into(),
                max_stack: 1,
                rare: 8,
                value: 200_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1294),
            ItemDefinition {
                name: "Heat Ray".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 80,
                knockback: 4.5,
                mana: 8,
                use_time: 10,
                use_animation: 10,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1259),
            ItemDefinition {
                name: "Staff of Earth".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 125,
                knockback: 7.5,
                mana: 15,
                use_time: 24,
                use_animation: 24,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1298),
            ItemDefinition {
                name: "Golem Fist".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 76,
                knockback: 10.0,
                use_time: 12,
                use_animation: 12,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2110),
            ItemDefinition {
                name: "Golem Mask".into(),
                max_stack: 1,
                rare: 1,
                value: 750,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1367),
            ItemDefinition {
                name: "Golem Trophy".into(),
                max_stack: 9999,
                rare: 1,
                value: 10_000,
                creates_tile: Some(TileId(89)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4938),
            ItemDefinition {
                name: "Golem Relic".into(),
                max_stack: 9999,
                rare: 12,
                value: 10_000,
                creates_tile: Some(TileId(617)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4808),
            ItemDefinition {
                name: "Guardian Golem".into(),
                max_stack: 1,
                rare: 12,
                value: 50_000,
                ..Default::default()
            },
        );

        // Milestone 15: Duke Fishron Gear & Drops
        self.register(
            ItemId(3334),
            ItemDefinition {
                name: "Shrimpy Truffle".into(),
                max_stack: 1,
                rare: 12,
                value: 250_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2611),
            ItemDefinition {
                name: "Flairon".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 66,
                knockback: 4.5,
                use_time: 25,
                use_animation: 25,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2624),
            ItemDefinition {
                name: "Tsunami".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 60,
                knockback: 2.0,
                use_time: 24,
                use_animation: 24,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2622),
            ItemDefinition {
                name: "Razorblade Typhoon".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 60,
                knockback: 6.0,
                mana: 16,
                use_time: 12,
                use_animation: 12,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2621),
            ItemDefinition {
                name: "Tempest Staff".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 50,
                knockback: 2.0,
                mana: 10,
                use_time: 36,
                use_animation: 36,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2623),
            ItemDefinition {
                name: "Bubble Gun".into(),
                max_stack: 1,
                rare: 8,
                value: 250_000,
                damage: 70,
                knockback: 5.5,
                mana: 4,
                use_time: 8,
                use_animation: 8,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2609),
            ItemDefinition {
                name: "Fishron Wings".into(),
                max_stack: 1,
                rare: 9,
                value: 400_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2491),
            ItemDefinition {
                name: "Duke Fishron Mask".into(),
                max_stack: 1,
                rare: 1,
                value: 750,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2588),
            ItemDefinition {
                name: "Duke Fishron Trophy".into(),
                max_stack: 9999,
                rare: 1,
                value: 10_000,
                creates_tile: Some(TileId(89)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4939),
            ItemDefinition {
                name: "Duke Fishron Relic".into(),
                max_stack: 9999,
                rare: 12,
                value: 10_000,
                creates_tile: Some(TileId(617)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4809),
            ItemDefinition {
                name: "Porky Pastry".into(),
                max_stack: 1,
                rare: 12,
                value: 50_000,
                ..Default::default()
            },
        );

        // Milestone 15: Moon Lord Gear & Drops
        self.register(
            ItemId(3339),
            ItemDefinition {
                name: "Gravity Globe".into(),
                max_stack: 1,
                rare: 12,
                value: 200_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3338),
            ItemDefinition {
                name: "Suspicious Looking Tentacle".into(),
                max_stack: 1,
                rare: 12,
                value: 200_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(4954),
            ItemDefinition {
                name: "Celestial Starboard".into(),
                max_stack: 1,
                rare: 12,
                value: 500_000,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3063),
            ItemDefinition {
                name: "Meowmere".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 200,
                knockback: 6.5,
                use_time: 14,
                use_animation: 14,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3065),
            ItemDefinition {
                name: "Star Wrath".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 170,
                knockback: 6.5,
                use_time: 16,
                use_animation: 16,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3287),
            ItemDefinition {
                name: "Terrarian".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 190,
                knockback: 6.5,
                use_time: 25,
                use_animation: 25,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(1553),
            ItemDefinition {
                name: "S.D.M.G.".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 85,
                knockback: 2.5,
                use_time: 5,
                use_animation: 5,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3930),
            ItemDefinition {
                name: "Celebration Mk2".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 40,
                knockback: 5.0,
                use_time: 25,
                use_animation: 25,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3541),
            ItemDefinition {
                name: "Last Prism".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 100,
                knockback: 0.0,
                mana: 12,
                use_time: 10,
                use_animation: 10,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3542),
            ItemDefinition {
                name: "Lunar Flare".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 130,
                knockback: 4.5,
                mana: 13,
                use_time: 13,
                use_animation: 13,
                auto_reuse: true,
                magic: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3540),
            ItemDefinition {
                name: "Rainbow Crystal Staff".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 150,
                knockback: 6.0,
                mana: 20,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(3539),
            ItemDefinition {
                name: "Lunar Portal Staff".into(),
                max_stack: 1,
                rare: 10,
                value: 1_000_000,
                damage: 50,
                knockback: 2.0,
                mana: 20,
                use_time: 30,
                use_animation: 30,
                auto_reuse: true,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2865),
            ItemDefinition {
                name: "Moon Lord Mask".into(),
                max_stack: 1,
                rare: 1,
                value: 750,
                ..Default::default()
            },
        );
        self.register(
            ItemId(2866),
            ItemDefinition {
                name: "Moon Lord Trophy".into(),
                max_stack: 9999,
                rare: 1,
                value: 10_000,
                creates_tile: Some(TileId(89)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4942),
            ItemDefinition {
                name: "Moon Lord Relic".into(),
                max_stack: 9999,
                rare: 12,
                value: 10_000,
                creates_tile: Some(TileId(617)),
                ..Default::default()
            },
        );
        self.register(
            ItemId(4812),
            ItemDefinition {
                name: "Piece of Tombstone".into(),
                max_stack: 1,
                rare: 12,
                value: 50_000,
                ..Default::default()
            },
        );

        self.register_overhaul_items();
        self.register_catalog_parity_items();
        self.register_full_catalog_items();
    }

    /// Registers missing iconic Terraria 1.4.5.0 items (permanent upgrades, wings,
    /// combat/mobility accessories, buff potions, Zenith tree, summon staves & whips,
    /// mounts, pylons, personal banks, Hardmode ammo, and Hardmode/Endgame armor)
    /// without modifying any previously registered item IDs.
    fn register_overhaul_items(&mut self) {
        // 1. Life/Mana & Shimmer Permanent Upgrades
        for (id, name, rare, value) in [
            (1291, "Life Fruit", 7, 0),
            (109, "Mana Crystal", 2, 12_500),
            (5337, "Vital Crystal", 3, 75_000),
            (5338, "Aegis Fruit", 7, 0),
            (5339, "Arcane Crystal", 2, 12_500),
            (5340, "Galaxy Pearl", 4, 75_000),
            (5341, "Gummy Worm", 4, 50_000),
            (5342, "Ambrosia", 3, 25_000),
            (5326, "Artisan Loaf", 3, 100_000),
            (5043, "Torch God's Favor", 3, 0),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    use_time: 20,
                    use_animation: 20,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Shimmer special items & transmutation targets
        self.register_if_missing(
            ItemId(1326),
            ItemDefinition {
                name: "Rod of Discord".into(),
                max_stack: 1,
                use_time: 20,
                use_animation: 20,
                rare: 7,
                value: 500_000,
                ..Default::default()
            },
        );
        self.register_if_missing(
            ItemId(5335),
            ItemDefinition {
                name: "Rod of Harmony".into(),
                max_stack: 1,
                use_time: 20,
                use_animation: 20,
                rare: 10,
                value: 1_000_000,
                ..Default::default()
            },
        );
        self.register_if_missing(
            ItemId(779),
            ItemDefinition {
                name: "Clentaminator".into(),
                max_stack: 1,
                use_time: 6,
                use_animation: 20,
                auto_reuse: true,
                rare: 7,
                value: 2_000_000,
                ..Default::default()
            },
        );
        self.register_if_missing(
            ItemId(5134),
            ItemDefinition {
                name: "Terraformer".into(),
                max_stack: 1,
                use_time: 4,
                use_animation: 20,
                auto_reuse: true,
                rare: 10,
                value: 2_000_000,
                ..Default::default()
            },
        );
        self.register_if_missing(
            ItemId(5353),
            ItemDefinition {
                name: "Aether Torch".into(),
                max_stack: 9999,
                creates_tile: Some(TileId(4)),
                consumable: true,
                use_time: 10,
                use_animation: 15,
                auto_reuse: true,
                rare: 3,
                value: 60,
                ..Default::default()
            },
        );
        for (id, name, rare, value) in [
            (3031, "Bottomless Water Bucket", 7, 100_000),
            (5364, "Bottomless Shimmer Bucket", 10, 500_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    use_time: 12,
                    use_animation: 15,
                    auto_reuse: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, name, rare, value) in [
            (4414, "Pink Pearl", 3, 75_000),
            (2895, "Gold Worm", 3, 500_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 2. Iconic Wings & Flight Accessories
        for (id, name, rare, value) in [
            (4978, "Fledgling Wings", 1, 20_000),
            (493, "Angel Wings", 5, 400_000),
            (492, "Demon Wings", 5, 400_000),
            (748, "Jetpack", 6, 400_000),
            (761, "Fairy Wings", 5, 400_000),
            (785, "Harpy Wings", 5, 400_000),
            (786, "Bone Wings", 8, 400_000),
            (821, "Flame Wings", 8, 400_000),
            (822, "Frozen Wings", 6, 400_000),
            (823, "Spectre Wings", 8, 400_000),
            (1162, "Leaf Wings", 5, 1_000_000),
            (1165, "Bat Wings", 5, 400_000),
            (1515, "Bee Wings", 5, 400_000),
            (1797, "Tattered Fairy Wings", 8, 400_000),
            (1830, "Spooky Wings", 8, 400_000),
            (1866, "Hoverboard", 8, 400_000),
            (1871, "Festive Wings", 8, 400_000),
            (2280, "Beetle Wings", 8, 400_000),
            (2609, "Fishron Wings", 9, 400_000),
            (2770, "Mothron Wings", 8, 400_000),
            (3468, "Solar Wings", 10, 400_000),
            (3469, "Vortex Booster", 10, 400_000),
            (3470, "Nebula Mantle", 10, 400_000),
            (3471, "Stardust Wings", 10, 400_000),
            (4823, "Empress Wings", 8, 400_000),
            (4954, "Celestial Starboard", 12, 500_000),
            (4989, "Soaring Insignia", -12, 250_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 3. Dash, Mobility & Combat Accessories + Healing/Mana Potions
        for (id, name, rare, value) in [
            (3097, "Shield of Cthulhu", -12, 100_000),
            (977, "Tabi", 8, 150_000),
            (984, "Master Ninja Gear", 8, 500_000),
            (1613, "Ankh Shield", 8, 500_000),
            (3110, "Celestial Shell", 8, 700_000),
            (5000, "Terraspark Boots", 7, 750_000),
            (1862, "Frostspark Boots", 7, 350_000),
            (898, "Lightning Boots", 7, 300_000),
            (405, "Spectre Boots", 3, 100_000),
            (906, "Lava Charm", 4, 300_000),
            (908, "Lava Waders", 7, 500_000),
            (863, "Water Walking Boots", 3, 200_000),
            (187, "Flipper", 1, 20_000),
            (186, "Breathing Reed", 1, 20_000),
            (268, "Diving Helmet", 2, 20_000),
            (212, "Anklet of the Wind", 3, 50_000),
            (285, "Aglet", 1, 10_000),
            (950, "Ice Skates", 1, 50_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, name, rare, value) in [
            (499, "Greater Healing Potion", 3, 5_000),
            (500, "Greater Mana Potion", 3, 2_500),
            (2209, "Super Mana Potion", 4, 3_000),
            (3544, "Super Healing Potion", 8, 15_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    use_time: 17,
                    use_animation: 17,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 4. Buff Potions (Pre-Hardmode, Hardmode & Utility)
        for (id, name) in [
            (288, "Obsidian Skin Potion"),
            (289, "Regeneration Potion"),
            (290, "Swiftness Potion"),
            (291, "Gills Potion"),
            (292, "Ironskin Potion"),
            (293, "Mana Regeneration Potion"),
            (294, "Magic Power Potion"),
            (295, "Featherfall Potion"),
            (296, "Spelunker Potion"),
            (297, "Invisibility Potion"),
            (298, "Shine Potion"),
            (299, "Night Owl Potion"),
            (300, "Battle Potion"),
            (301, "Thorns Potion"),
            (302, "Water Walking Potion"),
            (303, "Archery Potion"),
            (304, "Hunter Potion"),
            (305, "Gravitation Potion"),
            (2322, "Mining Potion"),
            (2323, "Heartreach Potion"),
            (2324, "Calming Potion"),
            (2325, "Builder Potion"),
            (2326, "Titan Potion"),
            (2327, "Flipper Potion"),
            (2328, "Summoning Potion"),
            (2329, "Dangersense Potion"),
            (2344, "Ammo Reservation Potion"),
            (2345, "Lifeforce Potion"),
            (2346, "Endurance Potion"),
            (2347, "Rage Potion"),
            (2348, "Inferno Potion"),
            (2349, "Wrath Potion"),
            (2350, "Recall Potion"),
            (2351, "Teleportation Potion"),
            (2359, "Warmth Potion"),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    use_time: 17,
                    use_animation: 17,
                    rare: 1,
                    value: 1_000,
                    ..Default::default()
                },
            );
        }

        // Alchemy Herbs, Potion Base & Crafting Materials
        for (id, name, rare, value) in [
            (126, "Bottled Water", 0, 20),
            (313, "Daybloom", 0, 100),
            (314, "Moonglow", 0, 100),
            (315, "Blinkroot", 0, 100),
            (316, "Deathweed", 0, 100),
            (317, "Waterleaf", 0, 100),
            (318, "Fireblossom", 0, 100),
            (2358, "Shiverthorn", 0, 100),
            (320, "Feather", 1, 200),
            (501, "Pixie Dust", 4, 500),
            (526, "Unicorn Horn", 4, 5_000),
            (1328, "Turtle Shell", 7, 25_000),
            (1332, "Ichor", 4, 4_500),
            (1339, "Vial of Venom", 4, 1_000),
            (1508, "Ectoplasm", 8, 25_000),
            (1516, "Giant Harpy Feather", 5, 125_000),
            (1517, "Bone Feather", 8, 125_000),
            (1518, "Fire Feather", 8, 125_000),
            (1519, "Ice Feather", 5, 125_000),
            (1520, "Broken Bat Wing", 5, 125_000),
            (1521, "Tattered Bee Wing", 5, 125_000),
            (1552, "Shroomite Bar", 8, 50_000),
            (1570, "Broken Hero Sword", 8, 100_000),
            (3261, "Spectre Bar", 8, 50_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 5. Zenith Tree Weapons & Classic Swords
        for (id, name, damage, kb, use_time, auto_reuse, rare, value) in [
            (4, "Iron Broadsword", 12, 5.0, 20, false, 0, 1_800),
            (65, "Starfury", 25, 5.0, 20, true, 2, 50_000),
            (155, "Muramasa", 24, 3.0, 18, true, 2, 87_500),
            (273, "Night's Edge", 40, 4.5, 21, true, 3, 200_000),
            (368, "Excalibur", 72, 4.5, 20, true, 5, 230_000),
            (674, "True Excalibur", 72, 4.5, 18, true, 8, 500_000),
            (675, "True Night's Edge", 70, 4.75, 32, true, 8, 500_000),
            (757, "Terra Blade", 85, 6.5, 18, true, 8, 1_000_000),
            (989, "Enchanted Sword", 23, 4.25, 21, true, 2, 150_000),
            (1826, "The Horseman's Blade", 150, 7.5, 26, true, 8, 500_000),
            (2880, "Influx Waver", 100, 4.5, 20, true, 8, 500_000),
            (4956, "Zenith", 190, 6.5, 30, true, 10, 1_000_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: kb,
                    use_time,
                    use_animation: use_time,
                    auto_reuse,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 6. Summon Staves & Whips
        for (id, name, damage, kb, mana, use_time, rare, value) in [
            (4281, "Finch Staff", 7, 1.0, 10, 36, 1, 50_000),
            (2365, "Imp Staff", 17, 2.0, 10, 36, 3, 27_000),
            (2535, "Optic Staff", 21, 4.0, 10, 36, 5, 100_000),
            (3531, "Stardust Dragon Staff", 40, 2.0, 10, 36, 10, 500_000),
            (4672, "Leather Whip", 14, 0.5, 0, 30, 1, 100_000),
            (4678, "Durendal", 55, 2.0, 0, 28, 5, 230_000),
            (4679, "Morning Star", 165, 11.0, 0, 45, 8, 400_000),
            (4680, "Dark Harvest", 100, 3.0, 0, 27, 8, 500_000),
            (4914, "Kaleidoscope", 180, 4.0, 0, 27, 8, 500_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: kb,
                    mana,
                    use_time,
                    use_animation: use_time,
                    auto_reuse: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 7. Mounts
        for (id, name, rare, value) in [
            (3260, "Blessed Apple", 4, 250_000),
            (2769, "Cosmic Car Key", 8, 250_000),
            (4444, "Witch's Broom", -12, 250_000),
            (4796, "Witch's Broom", -12, 250_000),
            (3367, "Shrimpy Truffle", -12, 250_000),
            (4981, "Shrimpy Truffle", -12, 250_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    use_time: 20,
                    use_animation: 20,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 8. Teleportation Pylons (Tile 597)
        for (id, name) in [
            (4876, "Forest Pylon"),
            (4875, "Jungle Pylon"),
            (4916, "Hallow Pylon"),
            (4917, "Cavern Pylon"),
            (4918, "Ocean Pylon"),
            (4919, "Desert Pylon"),
            (4920, "Snow Pylon"),
            (4921, "Mushroom Pylon"),
            (4951, "Universal Pylon"),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(597)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    rare: if id == 4951 { 10 } else { 1 },
                    value: if id == 4951 { 1_000_000 } else { 100_000 },
                    ..Default::default()
                },
            );
        }

        // 9. Personal Banks (Piggy Bank 87 already registered)
        for (id, tile, name, rare, value) in [
            (87, Some(TileId(29)), "Piggy Bank", 0, 10_000),
            (346, Some(TileId(97)), "Safe", 1, 200_000),
            (3813, Some(TileId(441)), "Defender's Forge", 5, 250_000),
            (4076, Some(TileId(491)), "Void Vault", 3, 200_000),
            (4131, None, "Void Bag", 3, 200_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: if tile.is_some() { 9999 } else { 1 },
                    creates_tile: tile,
                    consumable: tile.is_some(),
                    use_time: 15,
                    use_animation: 15,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 10. Hardmode Arrows & Bullets
        for (id, name, damage, kb, shoot_speed, rare, value) in [
            (265, "Hellfire Arrow", 13, 8.0, 6.5, 3, 100),
            (516, "Holy Arrow", 13, 3.5, 4.5, 4, 80),
            (545, "Cursed Arrow", 17, 3.0, 4.0, 4, 80),
            (988, "Frostburn Arrow", 9, 2.2, 3.5, 1, 25),
            (1235, "Chlorophyte Arrow", 16, 3.5, 4.5, 7, 100),
            (1334, "Ichor Arrow", 16, 4.0, 4.25, 4, 80),
            (1341, "Venom Arrow", 19, 4.3, 4.7, 5, 90),
            (3568, "Luminite Arrow", 15, 3.5, 4.0, 10, 200),
            (278, "Silver Bullet", 9, 3.0, 4.5, 0, 15),
            (546, "Cursed Bullet", 12, 4.0, 5.0, 4, 40),
            (1179, "Chlorophyte Bullet", 9, 4.5, 5.0, 7, 80),
            (1302, "High Velocity Bullet", 11, 4.0, 8.0, 4, 40),
            (1335, "Ichor Bullet", 13, 4.0, 5.25, 4, 40),
            (1342, "Venom Bullet", 15, 4.1, 5.3, 5, 50),
            (3567, "Luminite Bullet", 20, 3.0, 2.0, 10, 100),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    damage,
                    knockback: kb,
                    consumable: true,
                    shoot_speed,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 11. Hardmode & Endgame Armor Sets
        for (id, name, rare, value) in [
            // Cobalt
            (371, "Cobalt Hat", 4, 75_000),
            (372, "Cobalt Helmet", 4, 75_000),
            (373, "Cobalt Mask", 4, 75_000),
            (374, "Cobalt Breastplate", 4, 60_000),
            (375, "Cobalt Leggings", 4, 45_000),
            // Palladium
            (1205, "Palladium Mask", 4, 75_000),
            (1206, "Palladium Helmet", 4, 75_000),
            (1207, "Palladium Headgear", 4, 75_000),
            (1208, "Palladium Breastplate", 4, 60_000),
            (1209, "Palladium Leggings", 4, 45_000),
            // Mythril
            (376, "Mythril Hood", 4, 112_500),
            (377, "Mythril Helmet", 4, 112_500),
            (378, "Mythril Hat", 4, 112_500),
            (379, "Mythril Chainmail", 4, 90_000),
            (380, "Mythril Greaves", 4, 67_500),
            // Orichalcum
            (1210, "Orichalcum Mask", 4, 112_500),
            (1211, "Orichalcum Helmet", 4, 112_500),
            (1212, "Orichalcum Headgear", 4, 112_500),
            (1213, "Orichalcum Breastplate", 4, 90_000),
            (1214, "Orichalcum Leggings", 4, 67_500),
            // Adamantite
            (400, "Adamantite Headgear", 4, 150_000),
            (401, "Adamantite Helmet", 4, 150_000),
            (402, "Adamantite Mask", 4, 150_000),
            (403, "Adamantite Breastplate", 4, 120_000),
            (404, "Adamantite Leggings", 4, 90_000),
            // Titanium
            (1215, "Titanium Mask", 4, 150_000),
            (1216, "Titanium Helmet", 4, 150_000),
            (1217, "Titanium Headgear", 4, 150_000),
            (1218, "Titanium Breastplate", 4, 120_000),
            (1219, "Titanium Leggings", 4, 90_000),
            // Hallowed
            (559, "Hallowed Mask", 5, 250_000),
            (553, "Hallowed Helmet", 5, 250_000),
            (558, "Hallowed Headgear", 5, 250_000),
            (4873, "Hallowed Hood", 5, 250_000),
            (551, "Hallowed Plate Mail", 5, 200_000),
            (552, "Hallowed Greaves", 5, 150_000),
            // Chlorophyte
            (1001, "Chlorophyte Mask", 7, 300_000),
            (1002, "Chlorophyte Helmet", 7, 300_000),
            (1003, "Chlorophyte Headgear", 7, 300_000),
            (1004, "Chlorophyte Plate Mail", 7, 240_000),
            (1005, "Chlorophyte Greaves", 7, 180_000),
            // Turtle
            (1316, "Turtle Helmet", 7, 300_000),
            (1317, "Turtle Scale Mail", 7, 240_000),
            (1318, "Turtle Leggings", 7, 180_000),
            // Beetle
            (2199, "Beetle Helmet", 8, 400_000),
            (2200, "Beetle Scale Mail", 8, 320_000),
            (2201, "Beetle Shell", 8, 320_000),
            (2202, "Beetle Leggings", 8, 240_000),
            // Shroomite
            (1546, "Shroomite Headgear", 8, 375_000),
            (1547, "Shroomite Mask", 8, 375_000),
            (1548, "Shroomite Helmet", 8, 375_000),
            (1549, "Shroomite Breastplate", 8, 300_000),
            (1550, "Shroomite Leggings", 8, 225_000),
            // Spectre
            (1503, "Spectre Hood", 8, 375_000),
            (2189, "Spectre Mask", 8, 375_000),
            (1504, "Spectre Robe", 8, 300_000),
            (1505, "Spectre Pants", 8, 225_000),
            // Spooky
            (1832, "Spooky Helmet", 8, 150_000),
            (1833, "Spooky Breastplate", 8, 120_000),
            (1834, "Spooky Leggings", 8, 90_000),
            // Tiki
            (1159, "Tiki Mask", 7, 375_000),
            (1160, "Tiki Shirt", 7, 375_000),
            (1161, "Tiki Pants", 7, 375_000),
            // Solar Flare
            (2763, "Solar Flare Helmet", 10, 350_000),
            (2764, "Solar Flare Breastplate", 10, 700_000),
            (2765, "Solar Flare Leggings", 10, 525_000),
            // Vortex
            (2757, "Vortex Helmet", 10, 350_000),
            (2758, "Vortex Breastplate", 10, 700_000),
            (2759, "Vortex Leggings", 10, 525_000),
            // Nebula
            (2760, "Nebula Helmet", 10, 350_000),
            (2761, "Nebula Breastplate", 10, 700_000),
            (2762, "Nebula Leggings", 10, 525_000),
            // Stardust
            (3381, "Stardust Helmet", 10, 350_000),
            (3382, "Stardust Plate", 10, 700_000),
            (3383, "Stardust Leggings", 10, 525_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
    }

    /// Registers expanded Terraria 1.4.5.0 parity items using `register_if_missing`:
    /// Ankh Shield ingredient chain, Cell Phone / Shellphone informational tree,
    /// combat accessory trees, iconic Hardmode/Endgame weapons across all four classes,
    /// Clentaminator solutions, all 24 biome/colored torches, and supporting stations/materials.
    fn register_catalog_parity_items(&mut self) {
        // 1. Ankh Shield Ingredient Chain & Shield Tree
        for (id, name, rare, value) in [
            (156, "Cobalt Shield", 2, 87_500),
            (193, "Obsidian Skull", 2, 27_000),
            (397, "Obsidian Shield", 4, 100_000),
            (885, "Adhesive Bandage", 4, 100_000),
            (886, "Armor Polish", 4, 100_000),
            (887, "Bezoar", 4, 100_000),
            (888, "Blindfold", 4, 100_000),
            (889, "Fast Clock", 4, 100_000),
            (890, "Megaphone", 4, 100_000),
            (891, "Nazar", 4, 100_000),
            (892, "Vitamins", 4, 100_000),
            (893, "Trifold Map", 4, 100_000),
            (3781, "Pocket Mirror", 4, 100_000),
            (901, "Armor Bracing", 5, 150_000),
            (902, "Medicated Bandage", 5, 150_000),
            (903, "The Plan", 5, 150_000),
            (904, "Countercurse Mantra", 5, 150_000),
            (5354, "Reflective Shades", 5, 150_000),
            (1612, "Ankh Charm", 6, 150_000),
            (1613, "Ankh Shield", 8, 500_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 2. Cell Phone / Shellphone & Informational Accessories
        for (id, name, rare, value) in [
            (15, "Copper Watch", 0, 1_000),
            (707, "Tin Watch", 0, 1_500),
            (16, "Silver Watch", 0, 10_000),
            (708, "Tungsten Watch", 0, 15_000),
            (17, "Gold Watch", 1, 20_000),
            (709, "Platinum Watch", 1, 30_000),
            (18, "Depth Meter", 1, 25_000),
            (393, "Compass", 1, 25_000),
            (395, "GPS", 2, 75_000),
            (3084, "Radar", 1, 25_000),
            (3118, "Lifeform Analyzer", 2, 50_000),
            (3095, "Tally Counter", 2, 50_000),
            (3122, "R.E.K. 3000", 3, 150_000),
            (3099, "Stopwatch", 2, 50_000),
            (3119, "DPS Meter", 2, 50_000),
            (3102, "Metal Detector", 2, 50_000),
            (3121, "Goblin Tech", 3, 150_000),
            (3120, "Fisherman's Pocket Guide", 2, 150_000),
            (3037, "Weather Radio", 2, 150_000),
            (3096, "Sextant", 2, 150_000),
            (3036, "Fish Finder", 3, 250_000),
            (3123, "PDA", 5, 250_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
        // Recall & Teleportation Mirrors / Conches / Cell Phone / Shellphone Variants
        for (id, name, rare, value) in [
            (50, "Magic Mirror", 1, 50_000),
            (3199, "Ice Mirror", 1, 50_000),
            (3124, "Cell Phone", 7, 400_000),
            (4263, "Magic Conch", 2, 100_000),
            (4819, "Demon Conch", 3, 250_000),
            (5358, "Shellphone", 7, 500_000),
            (5359, "Shellphone (Spawn)", 7, 500_000),
            (5360, "Shellphone (Ocean)", 7, 500_000),
            (5361, "Shellphone (Underworld)", 7, 500_000),
            (5437, "Shellphone (Home)", 7, 500_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    use_time: 90,
                    use_animation: 90,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 3. Full Combat, Mobility & Class Accessory Trees
        for (id, name, rare, value) in [
            // Melee Gloves
            (211, "Feral Claws", 3, 50_000),
            (536, "Titan Glove", 4, 100_000),
            (897, "Power Glove", 5, 200_000),
            (936, "Mechanical Glove", 6, 250_000),
            (1322, "Magma Stone", 3, 100_000),
            (1343, "Fire Gauntlet", 7, 300_000),
            (3016, "Flesh Knuckles", 6, 400_000),
            (3992, "Berserker's Glove", 7, 500_000),
            // Emblems & Magic Accessories
            (489, "Sorcerer Emblem", 4, 100_000),
            (490, "Warrior Emblem", 4, 100_000),
            (491, "Ranger Emblem", 4, 100_000),
            (2998, "Summoner Emblem", 4, 100_000),
            (935, "Avenger Emblem", 5, 300_000),
            (1248, "Eye of the Golem", 7, 250_000),
            (1301, "Destroyer Emblem", 7, 300_000),
            (216, "Shackle", 0, 1_000),
            (982, "Mana Regeneration Band", 2, 50_000),
            (1595, "Magic Cuffs", 2, 100_000),
            (2219, "Celestial Magnet", 3, 150_000),
            (2220, "Celestial Emblem", 5, 160_000),
            (2221, "Celestial Cuffs", 4, 160_000),
            (3991, "Arcane Flower", 6, 500_000),
            (4000, "Magnet Flower", 4, 200_000),
            (4001, "Mana Cloak", 5, 150_000),
            // Ranged Scopes & Quivers
            (1300, "Rifle Scope", 8, 150_000),
            (1858, "Sniper Scope", 8, 300_000),
            (3015, "Putrid Scent", 6, 400_000),
            (4005, "Recon Scope", 8, 500_000),
            (1321, "Magic Quiver", 4, 250_000),
            (4002, "Molten Quiver", 6, 350_000),
            (4006, "Stalker's Quiver", 6, 500_000),
            // Star Veil & Charm of Myths
            (532, "Star Cloak", 4, 100_000),
            (554, "Cross Necklace", 4, 100_000),
            (862, "Star Veil", 5, 200_000),
            (49, "Band of Regeneration", 1, 50_000),
            (535, "Philosopher's Stone", 4, 100_000),
            (860, "Charm of Myths", 5, 200_000),
            // Master Ninja Gear Tree
            (953, "Climbing Claws", 1, 12_500),
            (963, "Black Belt", 8, 150_000),
            (975, "Shoe Spikes", 1, 50_000),
            (976, "Tiger Climbing Gear", 2, 100_000),
            (977, "Tabi", 8, 150_000),
            (984, "Master Ninja Gear", 8, 500_000),
            // Celestial Shell Tree
            (485, "Moon Charm", 4, 150_000),
            (497, "Neptune's Shell", 5, 100_000),
            (861, "Moon Shell", 6, 250_000),
            (899, "Sun Stone", 7, 300_000),
            (900, "Moon Stone", 6, 300_000),
            (1865, "Celestial Stone", 8, 400_000),
            (3110, "Celestial Shell", 8, 700_000),
            // Shields, Summoner Accessories, Balloons, Boots & Yoyo Bag
            (159, "Shiny Red Balloon", 1, 75_000),
            (399, "Cloud in a Balloon", 2, 100_000),
            (857, "Sandstorm in a Bottle", 2, 50_000),
            (938, "Paladin's Shield", 8, 300_000),
            (987, "Blizzard in a Bottle", 1, 50_000),
            (1164, "Bundle of Balloons", 5, 150_000),
            (1167, "Hercules Beetle", 6, 400_000),
            (1253, "Frozen Turtle Shell", 5, 225_000),
            (1579, "Flurry Boots", 1, 50_000),
            (1845, "Necromantic Scroll", 8, 200_000),
            (1864, "Papyrus Scarab", 8, 250_000),
            (3200, "Sailfish Boots", 1, 50_000),
            (3366, "Yoyo Bag", 5, 250_000),
            (3997, "Frozen Shield", 8, 400_000),
            (3998, "Hero Shield", 8, 400_000),
            (4055, "Dunerider Boots", 1, 50_000),
            (5331, "Bundle of Horseshoe Balloons", 5, 200_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 4. Iconic Hardmode & Endgame Melee Weapons (Yoyos, Boomerangs, Flails, Spears, Swords)
        for (id, name, damage, kb, use_time, auto_reuse, rare, value, shoot, shoot_speed) in [
            (3283, "Chik", 39, 3.3, 25, true, 4, 200_000, Some(546), 16.0),
            (
                3286,
                "Yelets",
                60,
                3.1,
                25,
                true,
                7,
                250_000,
                Some(549),
                16.0,
            ),
            (
                3289,
                "Amarok",
                43,
                2.8,
                25,
                true,
                4,
                200_000,
                Some(552),
                16.0,
            ),
            (
                3290,
                "Hel-Fire",
                41,
                4.5,
                25,
                true,
                4,
                200_000,
                Some(553),
                16.0,
            ),
            (
                3291,
                "Kraken",
                95,
                4.3,
                25,
                true,
                8,
                500_000,
                Some(554),
                16.0,
            ),
            (
                3292,
                "The Eye of Cthulhu",
                115,
                3.5,
                25,
                true,
                8,
                500_000,
                Some(555),
                16.0,
            ),
            (
                3389,
                "Terrarian",
                190,
                6.5,
                25,
                true,
                10,
                1_000_000,
                Some(603),
                16.0,
            ),
            (
                1569,
                "Vampire Knives",
                29,
                2.75,
                16,
                true,
                8,
                1_000_000,
                Some(304),
                15.0,
            ),
            (
                1571,
                "Scourge of the Corruptor",
                70,
                5.0,
                20,
                true,
                8,
                1_000_000,
                Some(306),
                14.0,
            ),
            (
                3473,
                "Solar Eruption",
                105,
                2.0,
                20,
                true,
                10,
                500_000,
                Some(611),
                24.0,
            ),
            (
                3543,
                "Daybreak",
                150,
                5.0,
                15,
                true,
                10,
                500_000,
                Some(636),
                12.0,
            ),
            (
                550,
                "Gungnir",
                61,
                6.4,
                22,
                true,
                5,
                230_000,
                Some(105),
                5.6,
            ),
            (
                561,
                "Light Disc",
                60,
                8.0,
                14,
                true,
                5,
                500_000,
                Some(106),
                13.0,
            ),
            (
                756,
                "Mushroom Spear",
                60,
                6.5,
                37,
                true,
                7,
                700_000,
                Some(130),
                4.0,
            ),
            (
                1122,
                "Possessed Hatchet",
                80,
                5.0,
                12,
                true,
                7,
                450_000,
                Some(182),
                12.0,
            ),
            (
                1324,
                "Bananarang",
                45,
                6.5,
                14,
                true,
                5,
                120_000,
                Some(272),
                14.0,
            ),
            (
                1327,
                "Death Sickle",
                57,
                7.0,
                25,
                true,
                7,
                375_000,
                Some(274),
                9.0,
            ),
            (
                1513,
                "Paladin's Hammer",
                90,
                9.0,
                15,
                true,
                8,
                500_000,
                Some(301),
                14.0,
            ),
            (
                1947,
                "North Pole",
                80,
                6.7,
                25,
                true,
                8,
                450_000,
                Some(342),
                5.5,
            ),
            (
                2611,
                "Flairon",
                66,
                4.5,
                20,
                true,
                8,
                250_000,
                Some(404),
                14.0,
            ),
            (
                3013,
                "Fetid Baghnakhs",
                60,
                6.0,
                8,
                true,
                6,
                400_000,
                None,
                0.0,
            ),
            (
                3054,
                "Shadowflame Knife",
                38,
                5.75,
                11,
                true,
                5,
                100_000,
                Some(497),
                13.0,
            ),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: kb,
                    use_time,
                    use_animation: use_time,
                    auto_reuse,
                    rare,
                    value,
                    shoot,
                    shoot_speed,
                    ..Default::default()
                },
            );
        }

        // 5. Iconic Hardmode & Endgame Ranged Weapons
        for (
            id,
            name,
            damage,
            kb,
            use_time,
            use_anim,
            auto_reuse,
            rare,
            value,
            shoot,
            shoot_speed,
        ) in [
            (
                533,
                "Megashark",
                25,
                1.0,
                7,
                7,
                true,
                5,
                350_000,
                Some(14),
                10.0,
            ),
            (
                3788,
                "Onyx Blaster",
                24,
                6.5,
                48,
                48,
                false,
                4,
                250_000,
                Some(661),
                14.0,
            ),
            (
                3029,
                "Daedalus Stormbow",
                38,
                2.25,
                19,
                19,
                true,
                6,
                400_000,
                Some(1),
                12.5,
            ),
            (
                1229,
                "Chlorophyte Shotbow",
                34,
                2.75,
                19,
                19,
                true,
                7,
                240_000,
                Some(1),
                11.5,
            ),
            (
                2624,
                "Tsunami",
                53,
                2.0,
                24,
                24,
                true,
                8,
                250_000,
                Some(1),
                10.0,
            ),
            (
                3475,
                "Vortex Beater",
                50,
                2.0,
                5,
                5,
                true,
                10,
                500_000,
                Some(615),
                10.0,
            ),
            (
                3540,
                "Phantasm",
                50,
                2.0,
                12,
                12,
                true,
                10,
                500_000,
                Some(630),
                20.0,
            ),
            (
                1553,
                "S.D.M.G.",
                85,
                2.5,
                5,
                5,
                true,
                10,
                1_000_000,
                Some(14),
                12.0,
            ),
            (
                506,
                "Flamethrower",
                35,
                0.3,
                6,
                30,
                true,
                5,
                750_000,
                Some(85),
                7.0,
            ),
            (
                679,
                "Tactical Shotgun",
                34,
                6.5,
                29,
                29,
                true,
                8,
                400_000,
                Some(14),
                12.0,
            ),
            (
                1254,
                "Sniper Rifle",
                185,
                8.0,
                36,
                36,
                false,
                8,
                400_000,
                Some(242),
                16.0,
            ),
            (
                1255,
                "Venus Magnum",
                50,
                5.5,
                8,
                8,
                true,
                7,
                250_000,
                Some(242),
                15.0,
            ),
            (
                1265,
                "Uzi",
                30,
                3.5,
                9,
                9,
                true,
                6,
                350_000,
                Some(242),
                13.0,
            ),
            (
                1929,
                "Chain Gun",
                31,
                1.75,
                4,
                4,
                true,
                8,
                450_000,
                Some(14),
                12.0,
            ),
            (
                1946,
                "Snowman Cannon",
                67,
                4.5,
                16,
                16,
                true,
                8,
                450_000,
                Some(338),
                13.0,
            ),
            (
                3007,
                "Dart Pistol",
                28,
                2.5,
                22,
                22,
                true,
                6,
                400_000,
                Some(477),
                14.5,
            ),
            (
                3008,
                "Dart Rifle",
                52,
                5.0,
                32,
                32,
                true,
                6,
                400_000,
                Some(477),
                15.5,
            ),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: kb,
                    use_time,
                    use_animation: use_anim,
                    auto_reuse,
                    rare,
                    value,
                    shoot,
                    shoot_speed,
                    ..Default::default()
                },
            );
        }

        // 6. Iconic Hardmode & Endgame Magic Weapons
        for (
            id,
            name,
            damage,
            kb,
            mana,
            use_time,
            use_anim,
            auto_reuse,
            rare,
            value,
            shoot,
            speed,
        ) in [
            (
                3209,
                "Crystal Serpent",
                40,
                4.8,
                9,
                29,
                29,
                true,
                5,
                250_000,
                Some(521),
                13.0,
            ),
            (
                3787,
                "Sky Fracture",
                38,
                6.0,
                17,
                24,
                24,
                true,
                5,
                250_000,
                Some(660),
                14.0,
            ),
            (
                1336,
                "Golden Shower",
                30,
                3.5,
                7,
                6,
                18,
                true,
                4,
                200_000,
                Some(280),
                12.0,
            ),
            (
                519,
                "Cursed Flames",
                55,
                6.0,
                9,
                15,
                15,
                true,
                4,
                200_000,
                Some(95),
                9.0,
            ),
            (
                2622,
                "Razorblade Typhoon",
                85,
                5.0,
                16,
                40,
                40,
                true,
                8,
                250_000,
                Some(409),
                9.0,
            ),
            (
                3476,
                "Nebula Arcanum",
                70,
                5.0,
                30,
                30,
                30,
                true,
                10,
                500_000,
                Some(617),
                5.0,
            ),
            (
                3542,
                "Nebula Blaze",
                130,
                5.0,
                12,
                12,
                12,
                true,
                10,
                500_000,
                Some(634),
                12.0,
            ),
            (
                3541,
                "Last Prism",
                100,
                0.0,
                12,
                10,
                10,
                true,
                10,
                1_000_000,
                Some(633),
                30.0,
            ),
            (
                3570,
                "Lunar Flare",
                100,
                4.5,
                9,
                12,
                12,
                true,
                10,
                1_000_000,
                Some(645),
                16.0,
            ),
            (
                495,
                "Rainbow Rod",
                50,
                5.0,
                21,
                25,
                25,
                true,
                5,
                200_000,
                Some(79),
                10.0,
            ),
            (
                518,
                "Crystal Storm",
                32,
                3.0,
                5,
                7,
                7,
                true,
                4,
                200_000,
                Some(94),
                10.0,
            ),
            (
                1244,
                "Nimbus Rod",
                30,
                0.0,
                10,
                20,
                20,
                false,
                4,
                200_000,
                Some(237),
                16.0,
            ),
            (
                1266,
                "Magnet Sphere",
                48,
                5.0,
                14,
                20,
                20,
                true,
                8,
                300_000,
                Some(254),
                10.0,
            ),
            (
                1308,
                "Poison Staff",
                43,
                5.5,
                22,
                35,
                35,
                true,
                4,
                200_000,
                Some(265),
                12.0,
            ),
            (
                1444,
                "Shadowbeam Staff",
                80,
                4.5,
                7,
                16,
                16,
                true,
                8,
                300_000,
                Some(294),
                6.0,
            ),
            (
                1445,
                "Inferno Fork",
                70,
                5.0,
                25,
                30,
                30,
                true,
                8,
                300_000,
                Some(295),
                10.0,
            ),
            (
                1446,
                "Spectre Staff",
                65,
                5.0,
                15,
                24,
                24,
                true,
                8,
                300_000,
                Some(297),
                9.0,
            ),
            (
                1801,
                "Bat Scepter",
                45,
                3.0,
                3,
                12,
                12,
                true,
                8,
                500_000,
                Some(316),
                11.0,
            ),
            (
                1930,
                "Razorpine",
                48,
                3.5,
                5,
                8,
                8,
                true,
                8,
                500_000,
                Some(336),
                12.0,
            ),
            (
                1931,
                "Blizzard Staff",
                58,
                5.0,
                9,
                10,
                10,
                true,
                8,
                500_000,
                Some(337),
                12.0,
            ),
            (
                2188,
                "Venom Staff",
                45,
                6.5,
                18,
                28,
                28,
                true,
                7,
                270_000,
                Some(355),
                13.0,
            ),
            (
                2623,
                "Bubble Gun",
                70,
                3.0,
                5,
                12,
                12,
                true,
                8,
                250_000,
                Some(410),
                11.0,
            ),
            (
                2750,
                "Meteor Staff",
                50,
                4.5,
                9,
                10,
                10,
                true,
                5,
                250_000,
                Some(424),
                12.0,
            ),
            (
                2795,
                "Laser Machinegun",
                60,
                2.0,
                6,
                20,
                20,
                true,
                8,
                500_000,
                Some(439),
                14.0,
            ),
            (
                2882,
                "Charged Blaster Cannon",
                100,
                5.0,
                14,
                30,
                30,
                true,
                8,
                500_000,
                Some(460),
                14.0,
            ),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: kb,
                    mana,
                    use_time,
                    use_animation: use_anim,
                    auto_reuse,
                    magic: true,
                    rare,
                    value,
                    shoot,
                    shoot_speed: speed,
                    ..Default::default()
                },
            );
        }

        // 7. Iconic Summoner Staves, Sentries & Whips
        for (id, name, damage, kb, mana, use_time, rare, value, shoot, shoot_speed) in [
            (
                2551,
                "Spider Staff",
                26,
                1.0,
                10,
                36,
                4,
                100_000,
                Some(390),
                10.0,
            ),
            (
                4758,
                "Blade Staff",
                6,
                0.5,
                10,
                36,
                5,
                250_000,
                Some(864),
                10.0,
            ),
            (
                4269,
                "Sanguine Staff",
                35,
                3.0,
                10,
                36,
                5,
                250_000,
                Some(755),
                10.0,
            ),
            (
                1802,
                "Raven Staff",
                55,
                3.0,
                10,
                36,
                8,
                500_000,
                Some(317),
                10.0,
            ),
            (
                2749,
                "Xeno Staff",
                36,
                4.0,
                10,
                36,
                8,
                500_000,
                Some(423),
                10.0,
            ),
            (
                5005,
                "Terraprisma",
                90,
                4.0,
                10,
                36,
                8,
                1_000_000,
                Some(946),
                10.0,
            ),
            (
                3474,
                "Stardust Cell Staff",
                60,
                1.0,
                10,
                36,
                10,
                500_000,
                Some(613),
                10.0,
            ),
            (
                3531,
                "Stardust Dragon Staff",
                40,
                2.0,
                10,
                36,
                10,
                500_000,
                Some(625),
                10.0,
            ),
            (
                4911,
                "Cool Whip",
                45,
                1.5,
                0,
                30,
                5,
                200_000,
                Some(912),
                4.0,
            ),
            (
                5074,
                "Spinal Tap",
                27,
                1.0,
                0,
                28,
                2,
                75_000,
                Some(952),
                4.0,
            ),
            (
                4912,
                "Firecracker",
                40,
                2.0,
                0,
                30,
                4,
                150_000,
                Some(913),
                4.0,
            ),
            (
                4680,
                "Dark Harvest",
                100,
                3.0,
                0,
                27,
                8,
                500_000,
                Some(849),
                4.0,
            ),
            (
                1157,
                "Pygmy Staff",
                40,
                2.0,
                10,
                36,
                7,
                250_000,
                Some(191),
                10.0,
            ),
            (
                1572,
                "Staff of the Frost Hydra",
                100,
                6.5,
                20,
                36,
                8,
                1_000_000,
                Some(308),
                14.0,
            ),
            (
                2366,
                "Queen Spider Staff",
                26,
                7.5,
                10,
                36,
                4,
                100_000,
                Some(378),
                14.0,
            ),
            (
                2584,
                "Pirate Staff",
                40,
                6.0,
                10,
                36,
                5,
                250_000,
                Some(395),
                10.0,
            ),
            (
                2621,
                "Tempest Staff",
                50,
                2.0,
                10,
                36,
                8,
                250_000,
                Some(407),
                10.0,
            ),
            (
                3249,
                "Deadly Sphere Staff",
                40,
                2.0,
                10,
                36,
                8,
                500_000,
                Some(533),
                10.0,
            ),
            (
                3571,
                "Rainbow Crystal Staff",
                130,
                0.0,
                20,
                30,
                10,
                1_000_000,
                Some(643),
                14.0,
            ),
            (
                5069,
                "Flinx Staff",
                8,
                1.5,
                10,
                36,
                1,
                50_000,
                Some(951),
                10.0,
            ),
            (
                5114,
                "Abigail's Flower",
                6,
                2.0,
                10,
                36,
                1,
                50_000,
                Some(963),
                10.0,
            ),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 1,
                    damage,
                    knockback: kb,
                    mana,
                    use_time,
                    use_animation: use_time,
                    auto_reuse: true,
                    rare,
                    value,
                    shoot,
                    shoot_speed,
                    ..Default::default()
                },
            );
        }

        // 8. Clentaminator (779) + All Biome Solutions (780..=784, 5392..=5394)
        for (id, name, shoot) in [
            (780, "Green Solution", 145),
            (781, "Blue Solution", 146),
            (782, "Purple Solution", 147),
            (783, "Dark Blue Solution", 148),
            (784, "Red Solution", 149),
            (5392, "Yellow Solution", 1015),
            (5393, "White Solution", 1016),
            (5394, "Brown Solution", 1017),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    consumable: true,
                    rare: 3,
                    value: 1_500,
                    shoot: Some(shoot),
                    ..Default::default()
                },
            );
        }

        // 9. All 24 Colored & Biome Torches (place TileId(4))
        for (id, name, rare, value) in [
            (427, "Blue Torch", 0, 200),
            (428, "Red Torch", 0, 200),
            (429, "Green Torch", 0, 200),
            (430, "Purple Torch", 0, 200),
            (431, "White Torch", 0, 200),
            (432, "Yellow Torch", 0, 200),
            (433, "Demon Torch", 1, 300),
            (523, "Cursed Torch", 4, 400),
            (974, "Ice Torch", 0, 60),
            (1245, "Orange Torch", 0, 200),
            (1333, "Ichor Torch", 4, 400),
            (2274, "Ultrabright Torch", 1, 300),
            (3004, "Bone Torch", 1, 200),
            (3045, "Rainbow Torch", 5, 400),
            (3114, "Pink Torch", 1, 100),
            (4383, "Desert Torch", 0, 60),
            (4384, "Coral Torch", 0, 60),
            (4385, "Corrupt Torch", 0, 60),
            (4386, "Crimson Torch", 0, 60),
            (4387, "Hallowed Torch", 4, 80),
            (4388, "Jungle Torch", 0, 60),
            (5293, "Mushroom Torch", 0, 60),
            (5353, "Aether Torch", 3, 60),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(4)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 10. Supporting Hardmode Ammo, Endless Pouches & Crafting Materials
        for (id, name, damage, kb, shoot, speed, rare, value, consumable) in [
            (1349, "Party Bullet", 10, 5.0, Some(284), 5.1, 4, 40, true),
            (1350, "Nano Bullet", 15, 3.6, Some(285), 5.4, 7, 50, true),
            (
                1351,
                "Exploding Bullet",
                10,
                6.6,
                Some(286),
                4.6,
                4,
                40,
                true,
            ),
            (1352, "Golden Bullet", 10, 3.6, Some(287), 4.6, 4, 40, true),
            (771, "Rocket I", 40, 4.0, Some(134), 5.0, 5, 50, true),
            (772, "Rocket II", 40, 4.0, Some(137), 5.0, 5, 100, true),
            (773, "Rocket III", 55, 6.0, Some(140), 5.0, 8, 250, true),
            (774, "Rocket IV", 55, 6.0, Some(143), 5.0, 8, 300, true),
            (
                3103,
                "Endless Quiver",
                5,
                2.0,
                Some(1),
                3.0,
                2,
                50_000,
                false,
            ),
            (
                3104,
                "Endless Musket Pouch",
                7,
                2.0,
                Some(14),
                4.0,
                2,
                50_000,
                false,
            ),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: if consumable { 9999 } else { 1 },
                    damage,
                    knockback: kb,
                    consumable,
                    shoot,
                    shoot_speed: speed,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }
        for (id, name, rare, value) in [
            (319, "Shark Fin", 1, 2_500),
            (324, "Illegal Gun Parts", 2, 200_000),
            (527, "Dark Shard", 4, 10_000),
            (528, "Light Shard", 4, 10_000),
            (1345, "Confetti", 1, 20),
            (1346, "Nanites", 7, 100),
            (1347, "Explosive Powder", 1, 1_200),
            (1348, "Gold Dust", 1, 1_000),
            (1432, "Empty Bullet", 1, 3),
            (2161, "Frost Core", 5, 10_000),
            (2218, "Beetle Husk", 8, 2_500),
            (2607, "Spider Fang", 4, 1_000),
            (3783, "Forbidden Fragment", 5, 10_000),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // 11. Core Crafting Stations, Arena Buff Furniture & Utility Tile Items
        for (id, tile, name, rare, value) in [
            (148, 49, "Water Candle", 1, 500),
            (150, 51, "Cobweb", 0, 0),
            (363, 106, "Sawmill", 0, 300),
            (487, 125, "Crystal Ball", 4, 100_000),
            (513, 132, "Lever", 1, 3_000),
            (538, 136, "Switch", 1, 2_000),
            (539, 137, "Dart Trap", 1, 2_000),
            (540, 138, "Boulder", 0, 0),
            (580, 141, "Explosives", 1, 2_500),
            (664, 161, "Ice Block", 0, 0),
            (716, 16, "Lead Anvil", 0, 5_000),
            (965, 213, "Rope", 0, 10),
            (966, 215, "Campfire", 0, 200),
            (1120, 228, "Dye Vat", 1, 50_000),
            (1431, 42, "Star in a Bottle", 1, 500),
            (1551, 247, "Autohammer", 7, 1_000_000),
            (1859, 42, "Heart Lantern", 2, 10_000),
            (2172, 283, "Heavy Work Bench", 0, 1_000),
            (2177, 287, "Ammo Box", 3, 100_000),
            (2999, 354, "Bewitching Table", 2, 100_000),
            (3000, 355, "Alchemy Table", 2, 100_000),
            (3117, 372, "Peace Candle", 1, 500),
            (3198, 377, "Sharpening Station", 2, 100_000),
            (3545, 411, "Detonator", 1, 10_000),
            (3722, 443, "Geyser", 1, 5_000),
            (3750, 621, "Slice of Cake", 1, 10_000),
            (4276, 506, "Bast Statue", 2, 10_000),
            (4609, 567, "Garden Gnome", 2, 50_000),
            (5296, 642, "Chlorophyte Extractinator", 7, 100_000),
            (5327, 654, "TNT Barrel", 1, 5_000),
            (5398, 667, "Aetherium Brick", 0, 0),
        ] {
            self.register_if_missing(
                ItemId(id),
                ItemDefinition {
                    name: name.into(),
                    max_stack: 9999,
                    creates_tile: Some(TileId(tile)),
                    consumable: true,
                    use_time: 10,
                    use_animation: 15,
                    auto_reuse: true,
                    rare,
                    value,
                    ..Default::default()
                },
            );
        }

        // Molten Hamaxe (217)
        self.register_if_missing(
            ItemId(217),
            ItemDefinition {
                name: "Molten Hamaxe".into(),
                max_stack: 1,
                damage: 20,
                knockback: 7.0,
                use_time: 14,
                use_animation: 27,
                auto_reuse: true,
                axe_power: 150,
                hammer_power: 70,
                rare: 3,
                value: 75_000,
                ..Default::default()
            },
        );
    }

    /// Backfills all remaining canonical Terraria 1.4.5.0 `ItemID`s from
    /// [`crate::full_catalog::ITEM_CATALOG`] via `register_if_missing`, so every
    /// hand-tuned item definition retains precedence while all 6,144 IDs resolve.
    fn register_full_catalog_items(&mut self) {
        const MAX_TILE_ID: i16 = 752;
        const MAX_WALL_ID: u16 = 366;

        for row in crate::full_catalog::ITEM_CATALOG {
            self.register_if_missing(
                ItemId(i32::from(row.id)),
                ItemDefinition {
                    name: row.name.to_string(),
                    max_stack: row.max_stack.max(1),
                    damage: row.damage,
                    knockback: row.knockback,
                    use_time: u32::from(row.use_time),
                    use_animation: u32::from(row.use_animation),
                    auto_reuse: row.auto_reuse(),
                    pickaxe_power: i32::from(row.pick),
                    axe_power: i32::from(row.axe),
                    hammer_power: i32::from(row.hammer),
                    creates_tile: (0..=MAX_TILE_ID)
                        .contains(&row.create_tile)
                        .then_some(TileId(row.create_tile as u16)),
                    creates_wall: (1..=MAX_WALL_ID)
                        .contains(&row.create_wall)
                        .then_some(WallId(row.create_wall)),
                    consumable: row.consumable(),
                    rare: i32::from(row.rare),
                    value: row.value,
                    mana: i32::from(row.mana),
                    shoot: (row.shoot > 0).then_some(i32::from(row.shoot)),
                    shoot_speed: row.shoot_speed,
                    magic: row.is_magic(),
                },
            );
        }
    }
}

/// Returns the fishing power percentage of an item if it is a fishing pole.
pub fn fishing_pole_power(id: ItemId) -> Option<i32> {
    match id.0 {
        2289 => Some(5),  // Wood Fishing Pole
        2291 => Some(15), // Reinforced Fishing Pole
        2292 => Some(20), // Fisher of Souls
        2293 => Some(22), // Fleshcatcher
        2294 => Some(50), // Golden Fishing Rod
        2295 => Some(30), // Mechanic's Fishing Rod
        2296 => Some(40), // Sitting Duck's Fishing Pole
        2421 => Some(45), // Hotline Fishing Hook
        2422 => Some(27), // Fiberglass Fishing Pole
        4382 => Some(30), // Scarab Fishing Rod
        4325 => Some(25), // Chum Caster
        _ => None,
    }
}

/// Returns whether a fishing pole and bait combination can fish in lava.
///
/// Lava fishing requires either the Hotline Fishing Hook (`ItemId(2421)`) or
/// Underworld lava bait (Hell Butterfly `4896`/`4479`, Lavafly `4897`/`4478`,
/// Magma Snail `4898`/`4477`).
pub fn can_fish_in_lava(pole_id: ItemId, bait_id: ItemId) -> bool {
    pole_id == ItemId(2421) || matches!(bait_id.0, 4896..=4898 | 4477..=4479)
}

/// Returns the bait power percentage of an item if it is usable as bait.
pub fn bait_power(id: ItemId) -> Option<i32> {
    match id.0 {
        2002 => Some(25),  // Worm
        2674 => Some(15),  // Apprentice Bait
        2675 => Some(30),  // Journeyman Bait
        2676 => Some(50),  // Master Bait
        2006 => Some(5),   // Monarch Butterfly
        2007 => Some(35),  // Purple Emperor Butterfly
        2008 => Some(20),  // Red Admiral Butterfly
        2009 => Some(25),  // Ulysses Butterfly
        2010 => Some(10),  // Sulphur Butterfly
        2011 => Some(50),  // Tree Nymph Butterfly
        2012 => Some(15),  // Zebra Swallowtail Butterfly
        2013 => Some(30),  // Julia Butterfly
        2014 => Some(50),  // Gold Butterfly
        2004 => Some(10),  // Grasshopper
        3192 => Some(50),  // Gold Grasshopper
        3191 => Some(50),  // Gold Worm
        2005 => Some(15),  // Glowing Snail
        2003 => Some(10),  // Snail
        1992 => Some(20),  // Firefly
        1993 => Some(35),  // Lightning Bug
        2016 => Some(15),  // Black Scorpion
        2015 => Some(10),  // Scorpion
        3194 => Some(40),  // Buggy
        3193 => Some(25),  // Sluggy
        3195 => Some(15),  // Grubby
        2673 => Some(666), // Truffle Worm
        4345 => Some(17),  // Ladybug
        4346 => Some(50),  // Gold Ladybug
        4477 => Some(35),  // Magma Snail
        4478 => Some(25),  // Lavafly
        4479 => Some(15),  // Hell Butterfly
        4896 => Some(15),  // Hell Butterfly (v1.4.5.0 ID)
        4897 => Some(25),  // Lavafly (v1.4.5.0 ID)
        4898 => Some(35),  // Magma Snail (v1.4.5.0 ID)
        _ => None,
    }
}

/// Returns whether an item ID is an Angler quest fish.
pub fn is_quest_fish(id: ItemId) -> bool {
    matches!(id.0, 2450..=2488 | 4393 | 4394)
}

/// Returns whether an item ID is a fishing crate.
pub fn is_crate(id: ItemId) -> bool {
    matches!(
        id.0,
        2334..=2336
            | 3203..=3208
            | 3979..=3987
            | 4405..=4408
            | 4877..=4878
            | 5002..=5003
    )
}

/// Alias for [`is_crate`] returning whether an item ID is a fishing crate.
pub fn is_fishing_crate(id: ItemId) -> bool {
    is_crate(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_all_m10_crafting_loot_shop_and_coin_items() {
        let reg = ItemRegistry::new();

        for (id, expected_name, expected_max) in [
            (11, "Iron Ore", 9999),
            (12, "Copper Ore", 9999),
            (13, "Gold Ore", 9999),
            (14, "Silver Ore", 9999),
            (19, "Gold Bar", 9999),
            (20, "Copper Bar", 9999),
            (21, "Silver Bar", 9999),
            (22, "Iron Bar", 9999),
            (25, "Wooden Door", 9999),
            (31, "Bottle", 9999),
            (32, "Wooden Table", 9999),
            (38, "Lens", 9999),
            (44, "Demon Bow", 1),
            (45, "War Axe of the Night", 1),
            (46, "Light's Bane", 1),
            (59, "Corrupt Seeds", 9999),
            (60, "Vile Mushroom", 9999),
            (104, "The Breaker", 1),
            (169, "Sand Block", 9999),
            (170, "Glass", 9999),
            (177, "Sapphire", 9999),
            (178, "Ruby", 9999),
            (179, "Emerald", 9999),
            (180, "Topaz", 9999),
            (181, "Amethyst", 9999),
            (182, "Diamond", 9999),
            (183, "Glowing Mushroom", 9999),
            (197, "Star Cannon", 1),
            (198, "Blue Phaseblade", 1),
            (199, "Red Phaseblade", 1),
            (200, "Green Phaseblade", 1),
            (201, "Purple Phaseblade", 1),
            (202, "White Phaseblade", 1),
            (203, "Yellow Phaseblade", 1),
            (204, "Meteor Hamaxe", 1),
            (234, "Meteor Shot", 9999),
            (631, "Ebonwood Platform", 9999),
            (653, "Ebonwood Sword", 1),
            (654, "Ebonwood Hammer", 1),
            (699, "Tin Ore", 9999),
            (700, "Lead Ore", 9999),
            (701, "Tungsten Ore", 9999),
            (702, "Platinum Ore", 9999),
            (703, "Tin Bar", 9999),
            (704, "Lead Bar", 9999),
            (705, "Tungsten Bar", 9999),
            (706, "Platinum Bar", 9999),
            (730, "Ebonwood Helmet", 1),
            (731, "Ebonwood Breastplate", 1),
            (732, "Ebonwood Greaves", 1),
            (795, "Blood Butcherer", 1),
            (796, "Tendon Bow", 1),
            (797, "Flesh Grinder", 1),
            (799, "Blood Lust Cluster", 1),
            (801, "The Meatball", 1),
            (913, "Shadewood Platform", 9999),
            (921, "Shadewood Sword", 1),
            (922, "Shadewood Hammer", 1),
            (924, "Shadewood Helmet", 1),
            (925, "Shadewood Breastplate", 1),
            (926, "Shadewood Greaves", 1),
            (1134, "Bottled Honey", 9999),
            (2171, "Crimson Seeds", 9999),
            (2887, "Vicious Mushroom", 9999),
            (3097, "Shield of Cthulhu", 1),
            (3279, "Malaise", 1),
            (3280, "Artery", 1),
            (3319, "Treasure Bag (Eye of Cthulhu)", 9999),
            (3764, "Orange Phaseblade", 1),
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Missing item ID {id}"));
            assert_eq!(def.name, expected_name, "name mismatch for ID {id}");
            assert_eq!(
                def.max_stack, expected_max,
                "max_stack mismatch for ID {id}"
            );
        }

        // Real coin item values & 9999 stack caps
        assert_eq!(reg.get(ItemId(71)).unwrap().value, 1);
        assert_eq!(reg.get(ItemId(72)).unwrap().value, 100);
        assert_eq!(reg.get(ItemId(73)).unwrap().value, 10_000);
        assert_eq!(reg.get(ItemId(74)).unwrap().value, 1_000_000);
        for coin in 71..=74 {
            assert_eq!(reg.get(ItemId(coin)).unwrap().max_stack, 9999);
        }

        // Deduplicated Wooden Door (25) & correct default max_stack (9999)
        assert_eq!(ItemDefinition::default().max_stack, 9999);
        let door = reg.get(ItemId::WOODEN_DOOR).unwrap();
        assert!(!door.auto_reuse);
        assert_eq!(door.max_stack, 9999);
        assert_eq!(reg.get(ItemId::WOODEN_TABLE).unwrap().name, "Wooden Table");
    }

    #[test]
    fn m10_alchemy_tombstones_aetherium_and_dryad_items_registered() {
        let reg = ItemRegistry::new();

        let bottle = reg.get(ItemId(31)).unwrap();
        assert_eq!(bottle.name, "Bottle");
        assert_eq!(bottle.max_stack, 9999);
        assert_eq!(bottle.creates_tile, Some(TileId(13)));
        assert_eq!(bottle.value, 0);

        let glass = reg.get(ItemId(170)).unwrap();
        assert_eq!(glass.name, "Glass");
        assert_eq!(glass.max_stack, 9999);
        assert_eq!(glass.creates_tile, Some(TileId(54)));
        assert_eq!(glass.value, 0);

        for (id, name) in [(60, "Vile Mushroom"), (2887, "Vicious Mushroom")] {
            let mushroom = reg.get(ItemId(id)).unwrap();
            assert_eq!(mushroom.name, name);
            assert_eq!(mushroom.max_stack, 9999);
            assert_eq!(mushroom.creates_tile, None);
            assert_eq!(mushroom.value, 10);
        }

        let aetherium = reg.get(ItemId(5349)).unwrap();
        assert_eq!(aetherium.name, "Aetherium Block");
        assert_eq!(aetherium.max_stack, 9999);
        assert_eq!(aetherium.creates_tile, Some(TileId(659)));
        assert_eq!(aetherium.value, 0);

        for (id, name) in [
            (321, "Tombstone"),
            (1173, "Grave Marker"),
            (1174, "Cross Grave Marker"),
            (1175, "Headstone"),
            (1176, "Gravestone"),
            (1177, "Obelisk"),
            (3229, "Golden Cross Grave Marker"),
            (3230, "Golden Tombstone"),
            (3231, "Golden Grave Marker"),
            (3232, "Golden Gravestone"),
            (3233, "Golden Headstone"),
        ] {
            let tomb = reg.get(ItemId(id)).unwrap();
            assert_eq!(tomb.name, name);
            assert_eq!(tomb.max_stack, 9999);
            assert_eq!(tomb.creates_tile, Some(TileId(85)));
            assert_eq!(tomb.value, 0);
        }

        for (id, name, value, tile) in [
            (27, "Acorn", 20, Some(TileId(20))),
            (59, "Corrupt Seeds", 500, None),
            (62, "Grass Seeds", 20, None),
            (63, "Sunflower", 5_000, Some(TileId(27))),
            (66, "Purification Powder", 75, None),
            (67, "Vile Powder", 100, None),
            (114, "Dirt Rod", 50_000, None),
            (183, "Glowing Mushroom", 50, None),
            (369, "Hallowed Seeds", 2_000, None),
            (1828, "Pumpkin Seed", 250, None),
            (2171, "Crimson Seeds", 500, None),
            (2886, "Vicious Powder", 100, None),
        ] {
            let item = reg.get(ItemId(id)).unwrap();
            assert_eq!(item.name, name);
            assert_eq!(item.value, value);
            assert_eq!(item.creates_tile, tile);
        }
    }

    #[test]
    fn m11_items_registered() {
        let reg = ItemRegistry::new();

        // Critical v1.4.5.0 slime weapon stats
        let spear = reg.get(ItemId::SLIME_SPEAR).unwrap();
        assert_eq!(spear.name, "Slime Spear");
        assert_eq!(spear.damage, 9);
        assert_eq!(spear.knockback, 4.0);
        assert_eq!(spear.use_time, 24);

        let whip = reg.get(ItemId::SLIME_WHIP).unwrap();
        assert_eq!(whip.name, "Slime Whip");
        assert_eq!(whip.damage, 12);
        assert_eq!(whip.use_time, 30);

        // Stations and blocks
        let solidifier = reg.get(ItemId(998)).unwrap();
        assert_eq!(solidifier.name, "Solidifier");
        assert_eq!(solidifier.creates_tile, Some(TileId(220)));

        let extractinator = reg.get(ItemId(997)).unwrap();
        assert_eq!(extractinator.name, "Extractinator");
        assert_eq!(extractinator.creates_tile, Some(TileId(219)));

        let tinkerer = reg.get(ItemId(398)).unwrap();
        assert_eq!(tinkerer.name, "Tinkerer's Workshop");
        assert_eq!(tinkerer.creates_tile, Some(TileId(114)));

        let imbuing = reg.get(ItemId(1430)).unwrap();
        assert_eq!(imbuing.name, "Imbuing Station");
        assert_eq!(imbuing.creates_tile, Some(TileId(243)));

        let hive = reg.get(ItemId(1124)).unwrap();
        assert_eq!(hive.name, "Hive");
        assert_eq!(hive.creates_tile, Some(TileId(225)));

        let honey = reg.get(ItemId(1125)).unwrap();
        assert_eq!(honey.name, "Honey Block");
        assert_eq!(honey.creates_tile, Some(TileId(229)));

        // Boss bags
        assert_eq!(
            reg.get(ItemId(3318)).unwrap().name,
            "Treasure Bag (King Slime)"
        );
        assert_eq!(
            reg.get(ItemId(3322)).unwrap().name,
            "Treasure Bag (Queen Bee)"
        );
        assert_eq!(
            reg.get(ItemId(3323)).unwrap().name,
            "Treasure Bag (Skeletron)"
        );
        assert_eq!(
            reg.get(ItemId(5111)).unwrap().name,
            "Treasure Bag (Deerclops)"
        );

        // Summons
        assert_eq!(reg.get(ItemId(560)).unwrap().name, "Slime Crown");
        assert_eq!(reg.get(ItemId(1133)).unwrap().name, "Abeemination");
        assert_eq!(reg.get(ItemId(5120)).unwrap().name, "Deer Thing");
        assert_eq!(reg.get(ItemId(361)).unwrap().name, "Goblin Battle Standard");
    }

    #[test]
    fn m12_items_registered() {
        let reg = ItemRegistry::new();

        // Guide Voodoo Doll & Pwnhammer
        let voodoo = reg.get(ItemId(267)).unwrap();
        assert_eq!(voodoo.name, "Guide Voodoo Doll");
        assert_eq!(voodoo.max_stack, 9999);

        let pwnhammer = reg.get(ItemId(367)).unwrap();
        assert_eq!(pwnhammer.name, "Pwnhammer");
        assert_eq!(pwnhammer.hammer_power, 80);
        assert_eq!(pwnhammer.damage, 26);

        // WoF Weapons & Whip
        assert_eq!(reg.get(ItemId(426)).unwrap().name, "Breaker Blade");
        assert_eq!(reg.get(ItemId(426)).unwrap().damage, 70);

        assert_eq!(
            reg.get(ItemId(434)).unwrap().name,
            "Clockwork Assault Rifle"
        );
        assert_eq!(reg.get(ItemId(434)).unwrap().damage, 19);

        let laser = reg.get(ItemId(514)).unwrap();
        assert_eq!(laser.name, "Laser Rifle");
        assert_eq!(laser.damage, 33);
        assert!(laser.magic);
        assert_eq!(reg.get(ItemId(435)).unwrap().name, "Laser Rifle");

        let firecracker = reg.get(ItemId(4912)).unwrap();
        assert_eq!(firecracker.name, "Firecracker");
        assert_eq!(firecracker.damage, 40);

        // Emblems & Demon Heart
        assert_eq!(reg.get(ItemId(490)).unwrap().name, "Warrior Emblem");
        assert_eq!(reg.get(ItemId(489)).unwrap().name, "Ranger Emblem");
        assert_eq!(reg.get(ItemId(491)).unwrap().name, "Sorcerer Emblem");
        assert_eq!(reg.get(ItemId(2998)).unwrap().name, "Summoner Emblem");

        let demon_heart = reg.get(ItemId(3335)).unwrap();
        assert_eq!(demon_heart.name, "Demon Heart");
        assert!(demon_heart.consumable);

        // WoF Treasure Bag
        assert_eq!(
            reg.get(ItemId(3330)).unwrap().name,
            "Treasure Bag (Wall of Flesh)"
        );
        assert_eq!(
            reg.get(ItemId(3324)).unwrap().name,
            "Treasure Bag (Wall of Flesh)"
        );

        // Underworld Materials & Gear
        let hellstone = reg.get(ItemId(174)).unwrap();
        assert_eq!(hellstone.name, "Hellstone");
        assert_eq!(hellstone.creates_tile, Some(TileId(58)));
        assert_eq!(reg.get(ItemId(175)).unwrap().name, "Hellstone Bar");

        let molten_pick = reg.get(ItemId(122)).unwrap();
        assert_eq!(molten_pick.name, "Molten Pickaxe");
        assert_eq!(molten_pick.pickaxe_power, 100);
        assert_eq!(reg.get(ItemId(121)).unwrap().name, "Volcano");
        assert_eq!(reg.get(ItemId(120)).unwrap().name, "Molten Fury");
        assert_eq!(reg.get(ItemId(231)).unwrap().name, "Molten Helmet");
        assert_eq!(reg.get(ItemId(232)).unwrap().name, "Molten Breastplate");
        assert_eq!(reg.get(ItemId(233)).unwrap().name, "Molten Greaves");

        // Hardmode Ores & Bars
        assert_eq!(
            reg.get(ItemId(364)).unwrap().creates_tile,
            Some(TileId(107))
        );
        assert_eq!(reg.get(ItemId(381)).unwrap().name, "Cobalt Bar");
        assert_eq!(
            reg.get(ItemId(1104)).unwrap().creates_tile,
            Some(TileId(221))
        );
        assert_eq!(reg.get(ItemId(1184)).unwrap().name, "Palladium Bar");
        assert_eq!(
            reg.get(ItemId(365)).unwrap().creates_tile,
            Some(TileId(108))
        );
        assert_eq!(reg.get(ItemId(382)).unwrap().name, "Mythril Bar");
        assert_eq!(
            reg.get(ItemId(1105)).unwrap().creates_tile,
            Some(TileId(222))
        );
        assert_eq!(reg.get(ItemId(1185)).unwrap().name, "Orichalcum Bar");
        assert_eq!(
            reg.get(ItemId(366)).unwrap().creates_tile,
            Some(TileId(111))
        );
        assert_eq!(reg.get(ItemId(391)).unwrap().name, "Adamantite Bar");
        assert_eq!(
            reg.get(ItemId(1106)).unwrap().creates_tile,
            Some(TileId(223))
        );
        assert_eq!(reg.get(ItemId(1186)).unwrap().name, "Titanium Bar");

        // Shards & Souls
        assert_eq!(reg.get(ItemId(502)).unwrap().name, "Crystal Shard");
        assert_eq!(reg.get(ItemId(520)).unwrap().name, "Soul of Light");
        assert_eq!(reg.get(ItemId(521)).unwrap().name, "Soul of Night");

        // Hardmode Shop Stock
        assert_eq!(reg.get(ItemId(488)).unwrap().name, "Disco Ball");
        assert_eq!(reg.get(ItemId(510)).unwrap().name, "Wire Cutter");
        assert_eq!(reg.get(ItemId(515)).unwrap().name, "Empty Bullet");
        assert_eq!(reg.get(ItemId(522)).unwrap().name, "Explosive Powder");
        assert_eq!(reg.get(ItemId(534)).unwrap().name, "Shotgun");

        // Underworld Drops
        let scythe = reg.get(ItemId(272)).unwrap();
        assert_eq!(scythe.name, "Demon Scythe");
        assert_eq!(scythe.damage, 35);
        assert!(scythe.magic);

        assert_eq!(reg.get(ItemId(1323)).unwrap().name, "Obsidian Rose");
        assert_eq!(reg.get(ItemId(251)).unwrap().name, "Plumber's Hat");
        assert_eq!(reg.get(ItemId(1322)).unwrap().name, "Magma Stone");
        assert_eq!(reg.get(ItemId(3281)).unwrap().name, "Cascade");
        assert_eq!(reg.get(ItemId(3286)).unwrap().name, "Hel-Fire");
    }

    #[test]
    fn m13_wiring_fishing_and_quest_items_registered() {
        let reg = ItemRegistry::new();

        // Wiring items
        assert_eq!(reg.get(ItemId(530)).unwrap().name, "Wire");
        assert_eq!(reg.get(ItemId(509)).unwrap().name, "Wrench");
        assert_eq!(reg.get(ItemId(850)).unwrap().name, "Blue Wrench");
        assert_eq!(reg.get(ItemId(851)).unwrap().name, "Green Wrench");
        assert_eq!(reg.get(ItemId(3612)).unwrap().name, "Yellow Wrench");
        assert_eq!(reg.get(ItemId(3625)).unwrap().name, "Multicolor Wrench");
        assert_eq!(reg.get(ItemId(510)).unwrap().name, "Wire Cutter");
        assert_eq!(reg.get(ItemId(849)).unwrap().name, "Actuator");
        assert_eq!(reg.get(ItemId(531)).unwrap().name, "Switch");
        assert_eq!(reg.get(ItemId(532)).unwrap().name, "Lever");

        // Pressure Plates
        assert_eq!(reg.get(ItemId(529)).unwrap().name, "Red Pressure Plate");
        assert_eq!(reg.get(ItemId(541)).unwrap().name, "Green Pressure Plate");
        assert_eq!(reg.get(ItemId(542)).unwrap().name, "Gray Pressure Plate");
        assert_eq!(reg.get(ItemId(543)).unwrap().name, "Brown Pressure Plate");
        assert_eq!(reg.get(ItemId(852)).unwrap().name, "Blue Pressure Plate");
        assert_eq!(reg.get(ItemId(853)).unwrap().name, "Yellow Pressure Plate");
        assert_eq!(
            reg.get(ItemId(1151)).unwrap().name,
            "Lihzahrd Pressure Plate"
        );

        // Timers
        assert_eq!(reg.get(ItemId(583)).unwrap().name, "1 Second Timer");
        assert_eq!(reg.get(ItemId(584)).unwrap().name, "3 Second Timer");
        assert_eq!(reg.get(ItemId(585)).unwrap().name, "5 Second Timer");

        // Teleporter & Minecart
        assert_eq!(reg.get(ItemId(1263)).unwrap().name, "Teleporter");
        assert_eq!(reg.get(ItemId(2340)).unwrap().name, "Minecart Track");
        assert_eq!(reg.get(ItemId(2343)).unwrap().name, "Minecart");

        // Fishing Poles & Powers (authentic v1.4.5.0 conflict-free IDs)
        assert_eq!(reg.get(ItemId(2289)).unwrap().name, "Wood Fishing Pole");
        assert_eq!(fishing_pole_power(ItemId(2289)), Some(5));
        assert_eq!(
            reg.get(ItemId(2291)).unwrap().name,
            "Reinforced Fishing Pole"
        );
        assert_eq!(fishing_pole_power(ItemId(2291)), Some(15));
        assert_eq!(reg.get(ItemId(2292)).unwrap().name, "Fisher of Souls");
        assert_eq!(fishing_pole_power(ItemId(2292)), Some(20));
        assert_eq!(reg.get(ItemId(2293)).unwrap().name, "Fleshcatcher");
        assert_eq!(fishing_pole_power(ItemId(2293)), Some(22));
        assert_eq!(reg.get(ItemId(2294)).unwrap().name, "Golden Fishing Rod");
        assert_eq!(fishing_pole_power(ItemId(2294)), Some(50));
        assert_eq!(
            reg.get(ItemId(2295)).unwrap().name,
            "Mechanic's Fishing Rod"
        );
        assert_eq!(fishing_pole_power(ItemId(2295)), Some(30));
        assert_eq!(
            reg.get(ItemId(2296)).unwrap().name,
            "Sitting Duck's Fishing Pole"
        );
        assert_eq!(fishing_pole_power(ItemId(2296)), Some(40));
        assert_eq!(reg.get(ItemId(2421)).unwrap().name, "Hotline Fishing Hook");
        assert_eq!(fishing_pole_power(ItemId(2421)), Some(45));
        assert_eq!(
            reg.get(ItemId(2422)).unwrap().name,
            "Fiberglass Fishing Pole"
        );
        assert_eq!(fishing_pole_power(ItemId(2422)), Some(27));
        assert_eq!(reg.get(ItemId(4382)).unwrap().name, "Scarab Fishing Rod");
        assert_eq!(fishing_pole_power(ItemId(4382)), Some(30));
        assert_eq!(reg.get(ItemId(4325)).unwrap().name, "Chum Caster");
        assert_eq!(fishing_pole_power(ItemId(4325)), Some(25));

        // Lava fishing eligibility
        assert!(can_fish_in_lava(ItemId(2421), ItemId(2002))); // Hotline Fishing Hook + Worm
        assert!(can_fish_in_lava(ItemId(2289), ItemId(4896))); // Wood Pole + Hell Butterfly
        assert!(can_fish_in_lava(ItemId(2289), ItemId(4897))); // Wood Pole + Lavafly
        assert!(can_fish_in_lava(ItemId(2289), ItemId(4898))); // Wood Pole + Magma Snail
        assert!(!can_fish_in_lava(ItemId(2294), ItemId(2676))); // Golden Rod + Master Bait

        // Bait & Bait Power
        assert_eq!(bait_power(ItemId(2002)), Some(25)); // Worm
        assert_eq!(bait_power(ItemId(2674)), Some(15)); // Apprentice
        assert_eq!(bait_power(ItemId(2675)), Some(30)); // Journeyman
        assert_eq!(bait_power(ItemId(2676)), Some(50)); // Master
        assert_eq!(bait_power(ItemId(2673)), Some(666)); // Truffle Worm
        assert_eq!(bait_power(ItemId(4896)), Some(15)); // Hell Butterfly
        assert_eq!(bait_power(ItemId(4897)), Some(25)); // Lavafly
        assert_eq!(bait_power(ItemId(4898)), Some(35)); // Magma Snail

        // Caught Fish & Junk (must be registered and must NOT collide with fishing poles)
        for (id, expected_name) in [
            (2290, "Bass"),
            (2297, "Trout"),
            (2298, "Salmon"),
            (2299, "Atlantic Cod"),
            (2300, "Neon Tetra"),
            (2301, "Tuna"),
            (2302, "Red Snapper"),
            (2303, "Armored Cavefish"),
            (2304, "Damselfish"),
            (2305, "Crimson Tigerfish"),
            (2306, "Frost Minnow"),
            (2307, "Princess Fish"),
            (2308, "Golden Carp"),
            (2309, "Specular Fish"),
            (2310, "Prismite"),
            (2311, "Variegated Lardfish"),
            (2312, "Flarefin Koi"),
            (2313, "Double Cod"),
            (2314, "Honeyfin"),
            (2315, "Obsidifish"),
            (2316, "Chaos Fish"),
            (2318, "Ebonkoi"),
            (2319, "Hemopiranha"),
            (4401, "Flounder"),
            (2337, "Old Shoe"),
            (2338, "Seaweed"),
            (2339, "Tin Can"),
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("missing caught fishing item {id} ({expected_name})"));
            assert_eq!(def.name, expected_name);
            assert!(
                fishing_pole_power(ItemId(id)).is_none(),
                "caught item {id} ({expected_name}) must not collide with a fishing pole"
            );
        }
        assert_eq!(reg.get(ItemId(2423)).unwrap().name, "Frog Leg");
        assert!(fishing_pole_power(ItemId(2423)).is_none());

        // Crates (Pre-Hardmode & Hardmode)
        for (id, expected_name) in [
            (2334, "Wooden Crate"),
            (2335, "Iron Crate"),
            (2336, "Golden Crate"),
            (3203, "Corrupt Crate"),
            (3204, "Crimson Crate"),
            (3205, "Dungeon Crate"),
            (3206, "Sky Crate"),
            (3207, "Hallowed Crate"),
            (3208, "Jungle Crate"),
            (4405, "Frozen Crate"),
            (4407, "Oasis Crate"),
            (4877, "Obsidian Crate"),
            (5002, "Ocean Crate"),
            (3979, "Pearlwood Crate"),
            (3980, "Mythril Crate"),
            (3981, "Titanium Crate"),
            (3982, "Defiled Crate"),
            (3983, "Hematic Crate"),
            (3984, "Stockade Crate"),
            (3985, "Azure Crate"),
            (3986, "Divine Crate"),
            (3987, "Bramble Crate"),
            (4406, "Boreal Crate"),
            (4408, "Mirage Crate"),
            (4878, "Hellstone Crate"),
            (5003, "Seaside Crate"),
        ] {
            assert!(is_crate(ItemId(id)));
            assert!(is_fishing_crate(ItemId(id)));
            assert!(fishing_pole_power(ItemId(id)).is_none());
            assert_eq!(reg.get(ItemId(id)).unwrap().name, expected_name);
        }

        // Quest Fish (all 41)
        for id in 2450..=2488 {
            assert!(is_quest_fish(ItemId(id)));
            assert!(reg.get(ItemId(id)).is_some());
        }
        assert!(is_quest_fish(ItemId(4393))); // Scarab Fish
        assert!(is_quest_fish(ItemId(4394))); // Scorpio Fish

        // Angler gear & potions
        assert_eq!(reg.get(ItemId(2367)).unwrap().name, "Angler Hat");
        assert_eq!(reg.get(ItemId(2368)).unwrap().name, "Angler Vest");
        assert_eq!(reg.get(ItemId(2369)).unwrap().name, "Angler Pants");
        assert_eq!(reg.get(ItemId(2355)).unwrap().name, "Sonar Potion");
        assert_eq!(reg.get(ItemId(2356)).unwrap().name, "Crate Potion");
        assert_eq!(reg.get(ItemId(2354)).unwrap().name, "Fishing Potion");
    }

    #[test]
    fn m15_hardmode_and_endgame_items_registered() {
        let reg = ItemRegistry::new();

        // Hardmode Souls & Materials
        assert_eq!(reg.get(ItemId(520)).unwrap().name, "Soul of Light");
        assert_eq!(reg.get(ItemId(521)).unwrap().name, "Soul of Night");
        assert_eq!(reg.get(ItemId(575)).unwrap().name, "Soul of Flight");
        assert_eq!(reg.get(ItemId(547)).unwrap().name, "Soul of Might");
        assert_eq!(reg.get(ItemId(548)).unwrap().name, "Soul of Sight");
        assert_eq!(reg.get(ItemId(549)).unwrap().name, "Soul of Fright");
        assert_eq!(reg.get(ItemId(1225)).unwrap().name, "Hallowed Bar");
        assert_eq!(reg.get(ItemId(947)).unwrap().name, "Chlorophyte Ore");
        assert_eq!(reg.get(ItemId(1006)).unwrap().name, "Chlorophyte Bar");
        assert_eq!(reg.get(ItemId(3460)).unwrap().name, "Luminite");
        assert_eq!(reg.get(ItemId(3467)).unwrap().name, "Luminite Bar");

        // Celestial Fragments (canonical Terraria 1.4.5.0 IDs)
        assert_eq!(reg.get(ItemId(3456)).unwrap().name, "Vortex Fragment");
        assert_eq!(reg.get(ItemId(3457)).unwrap().name, "Nebula Fragment");
        assert_eq!(reg.get(ItemId(3458)).unwrap().name, "Solar Fragment");
        assert_eq!(reg.get(ItemId(3459)).unwrap().name, "Stardust Fragment");

        // Boss Treasure Bags
        assert_eq!(
            reg.get(ItemId(3325)).unwrap().name,
            "Treasure Bag (The Twins)"
        );
        assert_eq!(
            reg.get(ItemId(3326)).unwrap().name,
            "Treasure Bag (The Destroyer)"
        );
        assert_eq!(
            reg.get(ItemId(3327)).unwrap().name,
            "Treasure Bag (Skeletron Prime)"
        );
        assert_eq!(
            reg.get(ItemId(3328)).unwrap().name,
            "Treasure Bag (Plantera)"
        );
        assert_eq!(reg.get(ItemId(3329)).unwrap().name, "Treasure Bag (Golem)");
        assert_eq!(
            reg.get(ItemId(3331)).unwrap().name,
            "Treasure Bag (Duke Fishron)"
        );
        assert_eq!(
            reg.get(ItemId(3332)).unwrap().name,
            "Treasure Bag (Moon Lord)"
        );

        // Expert / Master boss items
        assert_eq!(
            reg.get(ItemId(3354)).unwrap().name,
            "Mechanical Wheel Piece"
        );
        assert_eq!(
            reg.get(ItemId(3355)).unwrap().name,
            "Mechanical Wagon Piece"
        );
        assert_eq!(
            reg.get(ItemId(3356)).unwrap().name,
            "Mechanical Battery Piece"
        );
        assert_eq!(reg.get(ItemId(3337)).unwrap().name, "Spore Sac");
        assert_eq!(reg.get(ItemId(3336)).unwrap().name, "Shiny Stone");
        assert_eq!(reg.get(ItemId(3334)).unwrap().name, "Shrimpy Truffle");
        assert_eq!(reg.get(ItemId(3339)).unwrap().name, "Gravity Globe");
        assert_eq!(
            reg.get(ItemId(3338)).unwrap().name,
            "Suspicious Looking Tentacle"
        );
        assert_eq!(reg.get(ItemId(4954)).unwrap().name, "Celestial Starboard");
        assert_eq!(reg.get(ItemId(3384)).unwrap().name, "Portal Gun");

        // Endgame & Boss Weapons
        assert_eq!(reg.get(ItemId(3063)).unwrap().name, "Meowmere");
        assert_eq!(reg.get(ItemId(3065)).unwrap().name, "Star Wrath");
        assert_eq!(reg.get(ItemId(3287)).unwrap().name, "Terrarian");
        assert_eq!(reg.get(ItemId(1553)).unwrap().name, "S.D.M.G.");
        assert_eq!(reg.get(ItemId(3930)).unwrap().name, "Celebration Mk2");
        assert_eq!(reg.get(ItemId(3541)).unwrap().name, "Last Prism");
        assert_eq!(reg.get(ItemId(3542)).unwrap().name, "Lunar Flare");
        assert_eq!(reg.get(ItemId(3540)).unwrap().name, "Rainbow Crystal Staff");
        assert_eq!(reg.get(ItemId(3539)).unwrap().name, "Lunar Portal Staff");

        // Relics
        for id in [4934, 4935, 4936, 4937, 4938, 4939, 4942] {
            assert!(reg.get(ItemId(id)).is_some());
        }
    }

    #[test]
    fn progression_boss_summons_pumps_and_manipulator_registered() {
        let reg = ItemRegistry::new();

        // Liquid pumps (placeable wiring tiles 142/143)
        let inlet = reg.get(ItemId(581)).expect("Inlet Pump must be registered");
        assert_eq!(inlet.name, "Inlet Pump");
        assert_eq!(inlet.creates_tile, Some(TileId(142)));
        assert_eq!(inlet.value, 2_000);
        assert!(inlet.consumable);

        let outlet = reg
            .get(ItemId(582))
            .expect("Outlet Pump must be registered");
        assert_eq!(outlet.name, "Outlet Pump");
        assert_eq!(outlet.creates_tile, Some(TileId(143)));
        assert_eq!(outlet.value, 2_000);
        assert!(outlet.consumable);

        // Ancient Manipulator (placeable tile 412)
        let manipulator = reg
            .get(ItemId(3549))
            .expect("Ancient Manipulator must be registered");
        assert_eq!(manipulator.name, "Ancient Manipulator");
        assert_eq!(manipulator.creates_tile, Some(TileId(412)));
        assert!(manipulator.consumable);

        // Hardmode & Endgame boss summons / progression keys / critters
        for (id, expected_name) in [
            (544, "Mechanical Eye"),
            (556, "Mechanical Worm"),
            (557, "Mechanical Skull"),
            (1141, "Temple Key"),
            (1293, "Lihzahrd Power Cell"),
            (2673, "Truffle Worm"),
            (3601, "Celestial Sigil"),
            (4961, "Prismatic Lacewing"),
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Item {id} ({expected_name}) must be registered"));
            assert_eq!(def.name, expected_name);
            assert!(def.consumable);
        }

        // Required crafting ingredients
        for id in [38, 68, 154, 520, 521, 530, 1330, 3456, 3457, 3458, 3459] {
            assert!(
                reg.get(ItemId(id)).is_some(),
                "Ingredient item {id} must be registered"
            );
        }
    }

    #[test]
    fn hardmode_underworld_and_lunar_stations_registered() {
        let reg = ItemRegistry::new();
        for (item_id, expected_name, expected_tile, expected_value) in [
            (221, "Hellforge", 77, 30_000),
            (525, "Mythril Anvil", 134, 50_000),
            (1220, "Orichalcum Anvil", 134, 50_000),
            (524, "Adamantite Forge", 133, 100_000),
            (1221, "Titanium Forge", 133, 100_000),
            (3549, "Ancient Manipulator", 412, 50_000),
        ] {
            let def = reg.get(ItemId(item_id)).unwrap_or_else(|| {
                panic!("Station item {item_id} ({expected_name}) must be registered")
            });
            assert_eq!(def.name, expected_name);
            assert_eq!(def.creates_tile, Some(TileId(expected_tile)));
            assert_eq!(def.value, expected_value);
            assert!(def.consumable);
        }
    }

    #[test]
    fn iconic_1450_hardmode_endgame_wings_potions_zenith_pylons_and_armor_registered() {
        let reg = ItemRegistry::new();

        // Permanent & Shimmer upgrades
        for id in [1291, 109, 5337, 5338, 5339, 5340, 5341, 5342, 5326, 5043] {
            assert!(reg.get(ItemId(id)).is_some(), "Missing upgrade item {id}");
        }

        // Wings
        for id in [
            4978, 493, 492, 748, 761, 785, 786, 821, 822, 823, 1162, 1165, 1515, 1797, 1830, 1866,
            1871, 2280, 2609, 2770, 3468, 3469, 3470, 3471, 4823, 4954, 4989,
        ] {
            assert!(reg.get(ItemId(id)).is_some(), "Missing wings item {id}");
        }

        // Accessories & Healing/Mana Potions
        for id in [
            3097, 977, 984, 1613, 3110, 5000, 1862, 898, 405, 906, 908, 863, 187, 186, 268, 499,
            500, 3544,
        ] {
            assert!(
                reg.get(ItemId(id)).is_some(),
                "Missing accessory/potion {id}"
            );
        }

        // Buff Potions
        for id in [
            288, 289, 290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304,
            305, 2322, 2323, 2324, 2325, 2326, 2327, 2328, 2329, 2344, 2345, 2346, 2347, 2348,
            2349, 2350, 2351, 2359,
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Missing buff potion {id}"));
            assert!(def.consumable);
        }

        // Zenith Tree, Summons, Whips, Mounts, Pylons, Personal Banks
        for id in [
            65, 1123, 989, 3018, 1826, 2880, 3065, 3063, 757, 675, 674, 273, 368, 155, 190, 121,
            4956, 1309, 4281, 2364, 2365, 2535, 3531, 4672, 4913, 4678, 4679, 4680, 4914, 3260,
            2769, 4444, 4796, 3334, 4981, 4876, 4875, 4916, 4917, 4918, 4919, 4920, 4921, 4951, 87,
            346, 3813, 4076, 4131,
        ] {
            assert!(reg.get(ItemId(id)).is_some(), "Missing iconic item {id}");
        }

        // Hardmode & Endgame Armor Sets
        for id in [
            371, 372, 373, 374, 375, 1205, 1206, 1207, 1208, 1209, 376, 377, 378, 379, 380, 1210,
            1211, 1212, 1213, 1214, 400, 401, 402, 403, 404, 1215, 1216, 1217, 1218, 1219, 551,
            552, 553, 558, 559, 4873, 1001, 1002, 1003, 1004, 1005, 1316, 1317, 1318, 2199, 2200,
            2201, 2202, 1546, 1547, 1548, 1549, 1550, 1503, 1504, 1505, 2189, 1832, 1833, 1834,
            1159, 1160, 1161, 2763, 2764, 2765, 2757, 2758, 2759, 2760, 2761, 2762, 3381, 3382,
            3383,
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Missing armor piece {id}"));
            assert_eq!(def.max_stack, 1);
        }
    }

    #[test]
    fn catalog_parity_ankh_shellphone_combat_weapons_solutions_and_torches_registered() {
        let reg = ItemRegistry::new();
        assert!(
            reg.len() >= 550,
            "Expected expanded item registry >= 550 items, got {}",
            reg.len()
        );

        // 1. Full Ankh Shield chain
        for id in [
            156, 193, 397, 885, 886, 887, 888, 889, 890, 891, 892, 893, 3781, 901, 902, 903, 904,
            5354, 1612, 1613,
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Missing Ankh Shield chain item {id}"));
            assert_eq!(def.max_stack, 1, "Ankh chain item {id} must not stack");
        }

        // 2. Full Cell Phone / Shellphone & Informational Accessories
        for id in [
            15, 707, 16, 708, 17, 709, 18, 393, 395, 3084, 3118, 3095, 3122, 3099, 3119, 3102,
            3121, 3120, 3037, 3096, 3036, 3123, 50, 3199, 3124, 4263, 4819, 5358, 5359, 5360, 5361,
            5437,
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Missing Shellphone chain item {id}"));
            assert_eq!(def.max_stack, 1);
        }

        // 3. Full Combat Accessory Trees
        for id in [
            211, 536, 897, 936, 1322, 1343, 3016, 3992, 489, 490, 491, 2998, 935, 1248, 1301, 1300,
            1858, 3015, 4005, 532, 554, 862, 49, 535, 860, 953, 963, 975, 976, 977, 984, 485, 497,
            861, 899, 900, 1865, 3110, 938, 1253, 3997, 3998, 1167, 1845, 1864,
        ] {
            assert!(
                reg.get(ItemId(id)).is_some(),
                "Missing combat accessory {id}"
            );
        }

        // 4. Iconic Hardmode & Endgame Weapons across all 4 classes
        for (id, expect_magic) in [
            // Melee
            (3289, false), // Amarok
            (3286, false), // Yelets / legacy Hel-Fire
            (3290, false), // Hel-Fire
            (3292, false), // The Eye of Cthulhu
            (3389, false), // Terrarian
            (1569, false), // Vampire Knives
            (1571, false), // Scourge of the Corruptor
            (3473, false), // Solar Eruption
            (3543, false), // Daybreak
            // Ranged
            (533, false),  // Megashark
            (3788, false), // Onyx Blaster
            (3029, false), // Daedalus Stormbow
            (1229, false), // Chlorophyte Shotbow
            (2624, false), // Tsunami
            (3475, false), // Vortex Beater
            (3540, false), // Phantasm / legacy slot
            (1553, false), // S.D.M.G.
            // Magic
            (3209, true), // Crystal Serpent
            (3787, true), // Sky Fracture
            (1336, true), // Golden Shower
            (519, true),  // Cursed Flames
            (2622, true), // Razorblade Typhoon
            (3476, true), // Nebula Arcanum
            (3542, true), // Nebula Blaze / legacy slot
            (3541, true), // Last Prism
            // Summoner & Whips
            (2551, false), // Spider Staff
            (4758, false), // Blade Staff
            (4269, false), // Sanguine Staff
            (1802, false), // Raven Staff
            (2749, false), // Xeno Staff
            (5005, false), // Terraprisma
            (3474, false), // Stardust Cell Staff
            (3531, false), // Stardust Dragon Staff
            (4911, false), // Cool Whip
            (5074, false), // Spinal Tap
            (4912, false), // Firecracker
            (4680, false), // Dark Harvest
        ] {
            let def = reg
                .get(ItemId(id))
                .unwrap_or_else(|| panic!("Missing Hardmode/Endgame weapon {id}"));
            assert!(def.damage > 0, "Weapon {id} must have positive damage");
            assert_eq!(def.magic, expect_magic, "magic flag mismatch for {id}");
        }

        // 5. Clentaminator (779) + Solutions (780..=784, 5392..=5394)
        assert!(reg.get(ItemId(779)).is_some());
        for sol in [780, 781, 782, 783, 784, 5392, 5393, 5394] {
            let def = reg
                .get(ItemId(sol))
                .unwrap_or_else(|| panic!("Missing Clentaminator solution {sol}"));
            assert!(def.consumable);
            assert!(def.shoot.is_some());
        }

        // 6. All 24 Colored & Biome Torches
        for torch in [
            8, 427, 428, 429, 430, 431, 432, 433, 523, 974, 1245, 1333, 2274, 3004, 3045, 3114,
            4383, 4384, 4385, 4386, 4387, 4388, 5293, 5353,
        ] {
            let def = reg
                .get(ItemId(torch))
                .unwrap_or_else(|| panic!("Missing torch item {torch}"));
            assert_eq!(def.creates_tile, Some(TileId(4)));
            assert!(def.consumable);
        }
    }

    #[test]
    fn full_1450_item_catalog_resolves_all_6144_ids_and_preserves_handcrafted_entries() {
        use crate::full_catalog::{lookup_catalog_item, ITEM_CATALOG, TERRARIA_ITEM_CATALOG_LEN};

        let reg = ItemRegistry::new();
        assert_eq!(ITEM_CATALOG.len(), TERRARIA_ITEM_CATALOG_LEN);
        assert_eq!(TERRARIA_ITEM_CATALOG_LEN, 6144);
        assert!(
            reg.len() >= 6144,
            "Expected >= 6144 registered items, got {}",
            reg.len()
        );

        // Every canonical Terraria 1.4.5.0 ItemID resolves in both ITEM_CATALOG and ItemRegistry.
        for row in ITEM_CATALOG {
            assert_eq!(lookup_catalog_item(row.id), Some(row));
            let def = reg
                .get(ItemId(i32::from(row.id)))
                .unwrap_or_else(|| panic!("Missing catalog ItemID {}", row.id));
            assert!(!def.name.is_empty(), "Empty name for ItemID {}", row.id);
            assert!(
                def.max_stack >= 1,
                "Invalid max_stack for ItemID {}",
                row.id
            );
        }

        // Hand-crafted entries keep their exact hand-tuned fields (never overwritten by catalog).
        let zenith = reg.get(ItemId(4956)).unwrap();
        assert_eq!(zenith.name, "Zenith");
        assert_eq!(zenith.damage, 190);
        assert_eq!(zenith.use_time, 30);
        assert_eq!(zenith.rare, 10);
        assert_eq!(zenith.value, 1_000_000);
        assert!(zenith.auto_reuse);

        let terra_blade = reg.get(ItemId(757)).unwrap();
        assert_eq!(terra_blade.name, "Terra Blade");
        assert_eq!(terra_blade.damage, 85);
        assert_eq!(terra_blade.use_time, 18);
        assert_eq!(terra_blade.rare, 8);

        let copper_pick = reg.get(ItemId::COPPER_PICKAXE).unwrap();
        assert_eq!(copper_pick.name, "Copper Pickaxe");
        assert_eq!(copper_pick.pickaxe_power, 35);
        assert_eq!(copper_pick.knockback, 1.0);
        assert_eq!(copper_pick.value, 50);
        assert!(copper_pick.auto_reuse);

        let torch = reg.get(ItemId::TORCH).unwrap();
        assert_eq!(torch.name, "Torch");
        assert_eq!(torch.creates_tile, Some(TileId::TORCH));
        assert_eq!(torch.use_time, 15);
        assert_eq!(torch.value, 6);
        assert!(torch.consumable);

        let healing = reg.get(ItemId(188)).unwrap();
        assert_eq!(healing.name, "Healing Potion");
        assert_eq!(healing.max_stack, 9999);
        assert_eq!(healing.value, 1000);
        assert_eq!(healing.rare, 0);
        assert!(healing.consumable);

        // Late-ID & v1.4.5.0 catalog items resolve with valid names and properties.
        let boulder_block = reg.get(ItemId(6132)).expect("Boulder Block (6132)");
        assert_eq!(boulder_block.name, "Boulder Block");
        assert_eq!(boulder_block.creates_tile, Some(TileId(749)));
        assert!(boulder_block.consumable);

        let boulder_wall = reg.get(ItemId(6133)).expect("Boulder Block Wall (6133)");
        assert_eq!(boulder_wall.name, "Boulder Block Wall");
        assert_eq!(boulder_wall.creates_wall, Some(WallId(366)));
        assert!(boulder_wall.consumable);

        let max_row = ITEM_CATALOG.last().expect("non-empty ITEM_CATALOG");
        assert_eq!(max_row.id, 6144);
        let max_item = reg
            .get(ItemId(i32::from(max_row.id)))
            .expect("Max v1.4.5.0 ItemID must resolve");
        assert_eq!(max_item.name, "Music Box Skeletron");
        assert_eq!(max_item.max_stack, 1);
        assert_eq!(max_item.creates_tile, Some(TileId(139)));
    }

    #[test]
    fn canonical_gold_and_silver_bar_ids_match_1450_catalog_with_zero_swap() {
        let reg = ItemRegistry::new();
        let gold = reg.get(ItemId(19)).expect("ItemId(19) must exist");
        let silver = reg.get(ItemId(21)).expect("ItemId(21) must exist");

        assert_eq!(gold.name, "Gold Bar");
        assert_eq!(gold.value, 6000);
        assert_eq!(silver.name, "Silver Bar");
        assert_eq!(silver.value, 3000);

        let cat_gold = crate::full_catalog::lookup_catalog_item(19).unwrap();
        let cat_silver = crate::full_catalog::lookup_catalog_item(21).unwrap();
        assert_eq!(cat_gold.name, "Gold Bar");
        assert_eq!(cat_silver.name, "Silver Bar");
        assert_eq!(gold.name, cat_gold.name);
        assert_eq!(silver.name, cat_silver.name);
    }
}
