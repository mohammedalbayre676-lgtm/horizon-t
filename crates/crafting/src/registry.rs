//! Recipe registry and crafting station queries.

use crate::recipe::{
    CraftingEnvironment, Recipe, RecipeCategory, HONEY_STATION_TILE, LAVA_STATION_TILE,
    WATER_STATION_TILE,
};
use terraria_core::prelude::{ItemId, LiquidType, TileId, TilePos, WorldPos, TILE_SIZE};
use terraria_items::prelude::{Inventory, Item};
use terraria_world::prelude::WorldMap;

/// Crafting stations for Milestone 12+: Underworld, Hellforge, Hardmode & Lunar tiers.
pub const HELLFORGE_TILE: TileId = TileId(77);
pub const BOOKCASE_TILE: TileId = TileId(101);
pub const SAWMILL_TILE: TileId = TileId(106);
pub const CRYSTAL_BALL_TILE: TileId = TileId(125);
pub const ADAMANTITE_FORGE_TILE: TileId = TileId(133);
pub const MYTHRIL_ANVIL_TILE: TileId = TileId(134);
pub const AUTOHAMMER_TILE: TileId = TileId(247);
pub const HEAVY_WORK_BENCH_TILE: TileId = TileId(283);
pub const ALCHEMY_TABLE_TILE: TileId = TileId(355);
pub const ANCIENT_MANIPULATOR_TILE: TileId = TileId(412);

pub struct RecipeRegistry {
    pub recipes: Vec<Recipe>,
}

impl Default for RecipeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl RecipeRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            recipes: Vec::new(),
        };
        reg.register_defaults();
        reg
    }

    pub fn register(&mut self, recipe: Recipe) {
        self.recipes.push(recipe);
    }

    /// Returns the total number of registered crafting recipes.
    pub fn len(&self) -> usize {
        self.recipes.len()
    }

    /// Returns `true` if no crafting recipes are registered.
    pub fn is_empty(&self) -> bool {
        self.recipes.is_empty()
    }

    fn register_defaults(&mut self) {
        for bar in [57, 1257] {
            self.register(
                Recipe::with_category(
                    Item::new(ItemId(5322), 1),
                    vec![Item::new(ItemId(bar), 3), Item::new(ItemId::TORCH, 1)],
                    Some(TileId(18)),
                    RecipeCategory::Furniture,
                )
                .with_ecto_mist(),
            );
        }
        for (material, quantity) in [(69, 5), (1330, 10)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::UNHOLY_ARROW, quantity),
                vec![
                    Item::new(ItemId(40), quantity),
                    Item::new(ItemId(material), 1),
                ],
                Some(TileId(16)),
                RecipeCategory::Weapons,
            ));
        }
        for (result, material) in [(41, 8), (51, 75)] {
            self.register(Recipe::with_category(
                Item::new(ItemId(result), 10),
                vec![Item::new(ItemId(40), 10), Item::new(ItemId(material), 1)],
                None,
                RecipeCategory::Weapons,
            ));
        }
        self.register(Recipe::with_category(
            Item::new(ItemId::OBSIDIAN_SKULL, 1),
            vec![Item::new(ItemId(173), 20)],
            Some(TileId(17)),
            RecipeCategory::Armor,
        ));
        for (bar, material, pickaxe, armor) in [
            (
                ItemId(57),
                ItemId::SHADOW_SCALE,
                ItemId::NIGHTMARE_PICKAXE,
                [
                    ItemId::SHADOW_HELMET,
                    ItemId::SHADOW_SCALEMAIL,
                    ItemId::SHADOW_GREAVES,
                ],
            ),
            (
                ItemId(1257),
                ItemId::TISSUE_SAMPLE,
                ItemId::DEATHBRINGER_PICKAXE,
                [
                    ItemId::CRIMSON_HELMET,
                    ItemId::CRIMSON_SCALEMAIL,
                    ItemId::CRIMSON_GREAVES,
                ],
            ),
        ] {
            self.register(Recipe::with_category(
                Item::new(pickaxe, 1),
                vec![Item::new(bar, 12), Item::new(material, 6)],
                Some(TileId(16)),
                RecipeCategory::Tools,
            ));
            for (index, (bars, materials)) in [(15, 10), (25, 20), (20, 15)].into_iter().enumerate()
            {
                self.register(Recipe::with_category(
                    Item::new(armor[index], 1),
                    vec![Item::new(bar, bars), Item::new(material, materials)],
                    Some(TileId(16)),
                    RecipeCategory::Armor,
                ));
            }
        }
        for (ore, bar) in [(56, 57), (116, 117), (880, 1257)] {
            self.register(Recipe::with_category(
                Item::new(ItemId(bar), 1),
                vec![Item::new(ItemId(ore), 3)],
                Some(TileId(17)),
                RecipeCategory::Blocks,
            ));
        }
        self.register(
            Recipe::with_category(
                Item::new(ItemId::WOODEN_HAMMER, 1),
                vec![Item::new(ItemId::WOOD, 8)],
                Some(TileId::WORK_BENCH),
                RecipeCategory::Tools,
            )
            .with_any_wood(),
        );
        self.register(Recipe::new(
            Item::new(ItemId::WORM_FOOD, 1),
            vec![Item::new(ItemId(67), 30), Item::new(ItemId(68), 15)],
            Some(TileId(26)),
        ));
        self.register(Recipe::new(
            Item::new(ItemId::BLOODY_SPINE, 1),
            vec![Item::new(ItemId(2886), 30), Item::new(ItemId(1330), 15)],
            Some(TileId(26)),
        ));
        // Evil wood platforms (by hand) and equipment (at Work Bench) require their own wood species.
        for (wood, platform) in [(619, 631), (911, 913)] {
            self.register(Recipe::with_category(
                Item::new(ItemId(platform), 2),
                vec![Item::new(ItemId(wood), 1)],
                None,
                RecipeCategory::Blocks,
            ));
        }
        for (wood, sword, hammer, bow, helmet, breastplate, greaves) in [
            (619, 653, 654, 655, 730, 731, 732),
            (911, 921, 922, 923, 924, 925, 926),
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId(bow), 1),
                vec![Item::new(ItemId(wood), 10)],
                Some(TileId::WORK_BENCH),
                RecipeCategory::Weapons,
            ));
            self.register(Recipe::with_category(
                Item::new(ItemId(sword), 1),
                vec![Item::new(ItemId(wood), 7)],
                Some(TileId::WORK_BENCH),
                RecipeCategory::Weapons,
            ));
            self.register(Recipe::with_category(
                Item::new(ItemId(hammer), 1),
                vec![Item::new(ItemId(wood), 8)],
                Some(TileId::WORK_BENCH),
                RecipeCategory::Tools,
            ));
            for (armor_id, cost) in [(helmet, 20), (breastplate, 30), (greaves, 25)] {
                self.register(Recipe::with_category(
                    Item::new(ItemId(armor_id), 1),
                    vec![Item::new(ItemId(wood), cost)],
                    Some(TileId::WORK_BENCH),
                    RecipeCategory::Armor,
                ));
            }
        }
        // --- BY HAND ---
        // Any Wood -> Work Bench (10 Any Wood by hand)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(36), 1),
                vec![Item::new(ItemId::WOOD, 10)],
                None,
                RecipeCategory::Furniture,
            )
            .with_any_wood(),
        );

        // Any Wood + Gel -> Torches (1 Any Wood + 1 Gel = 3 Torches)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::TORCH, 3),
                vec![Item::new(ItemId::WOOD, 1), Item::new(ItemId::new(23), 1)],
                None,
                RecipeCategory::Misc,
            )
            .with_any_wood(),
        );

        // Any Wood -> Wood Platform (1 Any Wood = 2 Platforms by hand)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(94), 2),
                vec![Item::new(ItemId::WOOD, 1)],
                None,
                RecipeCategory::Blocks,
            )
            .with_any_wood(),
        );

        // 7 Wood -> Wooden Sword (by hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(24), 1),
            vec![Item::new(ItemId::WOOD, 7)],
            None,
            RecipeCategory::Weapons,
        ));

        // --- AT WORK BENCH (Tile ID 18) ---
        // 10 Wood -> Wooden Bow
        self.register(Recipe::with_category(
            Item::new(ItemId::new(39), 1),
            vec![Item::new(ItemId::WOOD, 10)],
            Some(TileId::new(18)),
            RecipeCategory::Weapons,
        ));

        // 1 Any Wood + 1 Stone -> 25 Wooden Arrows
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(40), 25),
                vec![
                    Item::new(ItemId::WOOD, 1),
                    Item::new(ItemId::STONE_BLOCK, 1),
                ],
                Some(TileId::new(18)),
                RecipeCategory::Weapons,
            )
            .with_any_wood(),
        );

        // 6 Wood -> Wooden Door
        self.register(Recipe::with_category(
            Item::new(ItemId::new(25), 1),
            vec![Item::new(ItemId::WOOD, 6)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 4 Wood -> Wooden Chair
        self.register(Recipe::with_category(
            Item::new(ItemId::new(34), 1),
            vec![Item::new(ItemId::WOOD, 4)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 8 Wood -> Wooden Table
        self.register(Recipe::with_category(
            Item::new(ItemId::new(32), 1),
            vec![Item::new(ItemId::WOOD, 8)],
            Some(TileId::new(18)),
            RecipeCategory::Furniture,
        ));

        // 1 Wood -> 4 Wood Walls
        self.register(Recipe::with_category(
            Item::new(ItemId::new(93), 4),
            vec![Item::new(ItemId::WOOD, 1)],
            Some(TileId::new(18)),
            RecipeCategory::Blocks,
        ));

        // 1 Any Stone -> 4 Stone Walls
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(26), 4),
                vec![Item::new(ItemId::STONE_BLOCK, 1)],
                Some(TileId::new(18)),
                RecipeCategory::Blocks,
            )
            .with_any_stone(),
        );

        // 20 Any Stone + 4 Any Wood + 3 Torches -> Furnace (Item 33)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(33), 1),
                vec![
                    Item::new(ItemId::STONE_BLOCK, 20),
                    Item::new(ItemId::WOOD, 4),
                    Item::new(ItemId::TORCH, 3),
                ],
                Some(TileId::new(18)),
                RecipeCategory::Furniture,
            )
            .with_any_stone()
            .with_any_wood(),
        );

        // 5 Any Iron Bars -> Iron Anvil (Item 35)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(35), 1),
                vec![Item::new(ItemId::new(22), 5)],
                Some(TileId::new(18)),
                RecipeCategory::Furniture,
            )
            .with_any_iron_bar(),
        );

        // --- AT FURNACE (Tile ID 17) ---
        // 3 Copper Ore -> Copper Bar (Item 20)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(20), 1),
            vec![Item::new(ItemId::new(12), 3)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // 3 Iron Ore -> Iron Bar (Item 22)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(22), 1),
            vec![Item::new(ItemId::new(11), 3)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // 4 Silver Ore -> Silver Bar (Item 21)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(21), 1),
            vec![Item::new(ItemId::new(14), 4)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // 4 Gold Ore -> Gold Bar (Item 19)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(19), 1),
            vec![Item::new(ItemId::new(13), 4)],
            Some(TileId::new(17)),
            RecipeCategory::Misc,
        ));

        // Alternate pre-Hardmode ores -> Bars at Furnace
        for (ore, count, bar) in [(699, 3, 703), (700, 3, 704), (701, 4, 705), (702, 4, 706)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(bar), 1),
                vec![Item::new(ItemId::new(ore), count)],
                Some(TileId::new(17)),
                RecipeCategory::Misc,
            ));
        }

        // 2 Sand -> 1 Glass (Item 170), 1 Glass -> 2 Bottles (Item 31) at Furnace
        self.register(Recipe::with_category(
            Item::new(ItemId::new(170), 1),
            vec![Item::new(ItemId::new(169), 2)],
            Some(TileId::new(17)),
            RecipeCategory::Blocks,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(31), 2),
            vec![Item::new(ItemId::new(170), 1)],
            Some(TileId::new(17)),
            RecipeCategory::Furniture,
        ));

        // --- AT IRON ANVIL (Tile ID 16) ---
        // 8 Copper Bars -> Copper Broadsword (Item 3508)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3508), 1),
            vec![Item::new(ItemId::new(20), 8)],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));

        // 12 Copper Bars + 3 Any Wood -> Copper Pickaxe (Item 3509)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(3509), 1),
                vec![Item::new(ItemId::new(20), 12), Item::new(ItemId::WOOD, 3)],
                Some(TileId::new(16)),
                RecipeCategory::Tools,
            )
            .with_any_wood(),
        );

        // 9 Copper Bars + 3 Any Wood -> Copper Axe (Item 3506)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(3506), 1),
                vec![Item::new(ItemId::new(20), 9), Item::new(ItemId::WOOD, 3)],
                Some(TileId::new(16)),
                RecipeCategory::Tools,
            )
            .with_any_wood(),
        );

        // Each pickaxe tier can be made with either ore variant generated in the world.
        for (pickaxe, bar, alternate) in [
            (ItemId::IRON_PICKAXE, ItemId(22), ItemId(704)),
            (ItemId::SILVER_PICKAXE, ItemId(21), ItemId(705)),
        ] {
            self.register(
                Recipe::with_category(
                    Item::new(pickaxe, 1),
                    vec![Item::new(bar, 12), Item::new(ItemId::WOOD, 3)],
                    Some(TileId(16)),
                    RecipeCategory::Tools,
                )
                .with_any_wood()
                .with_substitutes(bar, vec![alternate]),
            );
        }

        // --- MILESTONE 6 RECIPES: STORAGE & ARMOR ---
        // 8 Any Wood + 2 Any Iron Bars -> Chest (Item 48) at Work Bench
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(48), 1),
                vec![Item::new(ItemId::WOOD, 8), Item::new(ItemId::new(22), 2)],
                Some(TileId::new(18)),
                RecipeCategory::Furniture,
            )
            .with_any_wood()
            .with_any_iron_bar(),
        );

        // 6 Lenses -> Suspicious Looking Eye (Item 43) at Demon / Crimson Altar (Tile 26)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(43), 1),
            vec![Item::new(ItemId::new(38), 6)],
            Some(TileId::new(26)),
            RecipeCategory::Misc,
        ));

        // Copper Armor at Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(89), 1), // Copper Helmet
            vec![Item::new(ItemId::new(20), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(80), 1), // Copper Chainmail
            vec![Item::new(ItemId::new(20), 25)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(76), 1), // Copper Greaves
            vec![Item::new(ItemId::new(20), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // Iron Armor at Anvil (Tile 16) — accepts Iron or Lead Bars
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(90), 1), // Iron Helmet
                vec![Item::new(ItemId::new(22), 15)],
                Some(TileId::new(16)),
                RecipeCategory::Armor,
            )
            .with_any_iron_bar(),
        );
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(81), 1), // Iron Chainmail
                vec![Item::new(ItemId::new(22), 25)],
                Some(TileId::new(16)),
                RecipeCategory::Armor,
            )
            .with_any_iron_bar(),
        );
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(77), 1), // Iron Greaves
                vec![Item::new(ItemId::new(22), 20)],
                Some(TileId::new(16)),
                RecipeCategory::Armor,
            )
            .with_any_iron_bar(),
        );

        // --- MILESTONE 7 RECIPES: GRAPPLING HOOKS & CHAINS ---
        // 1 Any Iron Bar -> 10 Chains (Item 85) at Iron Anvil (Tile 16)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::CHAIN, 10),
                vec![Item::new(ItemId::new(22), 1)],
                Some(TileId::new(16)),
                RecipeCategory::Misc,
            )
            .with_any_iron_bar(),
        );

        // 3 Chains + 1 Hook -> 1 Grappling Hook (Item 84) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::GRAPPLING_HOOK, 1),
            vec![Item::new(ItemId::CHAIN, 3), Item::new(ItemId::HOOK, 1)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // 15 Amethysts -> Amethyst Hook (Item 1236) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::AMETHYST_HOOK, 1),
            vec![Item::new(ItemId::new(181), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // 15 Diamonds -> Diamond Hook (Item 1241) at Iron Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::DIAMOND_HOOK, 1),
            vec![Item::new(ItemId::new(182), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // Milestone 9: Mana Crystal & Magic Weapons
        // 3 Fallen Stars -> 1 Mana Crystal (by hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::MANA_CRYSTAL, 1),
            vec![Item::new(ItemId::FALLEN_STAR, 3)],
            None,
            RecipeCategory::Magic,
        ));

        // 2 Lesser Healing Potions + 1 Glowing Mushroom -> 1 Healing Potion.
        self.register(Recipe::with_category(
            Item::new(ItemId(188), 1),
            vec![
                Item::new(ItemId::LESSER_HEALING_POTION, 2),
                Item::new(ItemId(183), 1),
            ],
            Some(TileId(13)),
            RecipeCategory::Potions,
        ));
        // 2 Lesser Mana Potions + 1 Glowing Mushroom -> 1 Mana Potion (Placed Bottle / Tile 13)
        self.register(Recipe::with_category(
            Item::new(ItemId::MANA_POTION, 1),
            vec![
                Item::new(ItemId::LESSER_MANA_POTION, 2),
                Item::new(ItemId::new(183), 1),
            ],
            Some(TileId::new(13)),
            RecipeCategory::Potions,
        ));

        // 1 Vile Mushroom (60) -> 5 Vile Powder (67); 1 Vicious Mushroom (2887) -> 5 Vicious Powder (2886) at Placed Bottle (Tile 13)
        for (mushroom, powder) in [(60, 67), (2887, 2886)] {
            self.register(Recipe::with_category(
                Item::new(ItemId(powder), 5),
                vec![Item::new(ItemId(mushroom), 1)],
                Some(TileId::new(13)),
                RecipeCategory::Potions,
            ));
        }
        // Bottled Water (126) near Water; Bottled Honey (1134) near Honey
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(126), 1),
                vec![Item::new(ItemId::new(31), 1)],
                None,
                RecipeCategory::Potions,
            )
            .with_water(),
        );
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(1134), 1),
                vec![Item::new(ItemId::new(31), 1)],
                None,
                RecipeCategory::Potions,
            )
            .with_honey(),
        );

        // Evil Bar weapons & tools (Anvil / Tile 16)
        for (bar, sword, axe, bow, yoyo) in [(57, 46, 45, 44, 3279), (1257, 795, 799, 796, 3280)] {
            self.register(Recipe::with_category(
                Item::new(ItemId(sword), 1),
                vec![Item::new(ItemId(bar), 10)],
                Some(TileId::new(16)),
                RecipeCategory::Weapons,
            ));
            self.register(Recipe::with_category(
                Item::new(ItemId(axe), 1),
                vec![Item::new(ItemId(bar), 10)],
                Some(TileId::new(16)),
                RecipeCategory::Tools,
            ));
            self.register(Recipe::with_category(
                Item::new(ItemId(bow), 1),
                vec![Item::new(ItemId(bar), 8)],
                Some(TileId::new(16)),
                RecipeCategory::Weapons,
            ));
            self.register(Recipe::with_category(
                Item::new(ItemId(yoyo), 1),
                vec![Item::new(ItemId(bar), 12)],
                Some(TileId::new(16)),
                RecipeCategory::Weapons,
            ));
        }
        // The Breaker (104) & Flesh Grinder (797) hammers + The Meatball (801)
        for (bar, material, hammer) in [
            (57, ItemId::SHADOW_SCALE, 104),
            (1257, ItemId::TISSUE_SAMPLE, 797),
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId(hammer), 1),
                vec![Item::new(ItemId(bar), 10), Item::new(material, 5)],
                Some(TileId::new(16)),
                RecipeCategory::Tools,
            ));
        }
        self.register(Recipe::with_category(
            Item::new(ItemId(801), 1),
            vec![
                Item::new(ItemId(1257), 10),
                Item::new(ItemId::TISSUE_SAMPLE, 5),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));

        // 20 Meteorite Bars (Item 117) -> Space Gun (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::SPACE_GUN, 1),
            vec![Item::new(ItemId::new(117), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));

        // Meteorite tools, weapons, ammunition & Phaseblades (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(204), 1),
            vec![Item::new(ItemId::new(117), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(234), 70),
            vec![
                Item::new(ItemId::MUSKET_BALL, 70),
                Item::new(ItemId::new(117), 1),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(197), 1),
            vec![
                Item::new(ItemId::new(98), 1),
                Item::new(ItemId::new(117), 20),
                Item::new(ItemId::FALLEN_STAR, 5),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        for (phaseblade, gem) in [
            (198, 177),
            (199, 178),
            (200, 179),
            (201, 181),
            (202, 182),
            (203, 180),
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(phaseblade), 1),
                vec![
                    Item::new(ItemId::new(117), 20),
                    Item::new(ItemId::new(gem), 10),
                ],
                Some(TileId::new(16)),
                RecipeCategory::Weapons,
            ));
        }

        // Meteor Armor (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::METEOR_HELMET, 1),
            vec![Item::new(ItemId::new(117), 10)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::METEOR_SUIT, 1),
            vec![Item::new(ItemId::new(117), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::METEOR_LEGGINGS, 1),
            vec![Item::new(ItemId::new(117), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // Gem Staffs (Anvil / Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::EMERALD_STAFF, 1),
            vec![
                Item::new(ItemId::new(705), 10), // Tungsten Bar
                Item::new(ItemId::new(179), 8),  // Emerald
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::RUBY_STAFF, 1),
            vec![
                Item::new(ItemId::new(19), 10), // Gold Bar
                Item::new(ItemId::new(178), 8), // Ruby
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::DIAMOND_STAFF, 1),
            vec![
                Item::new(ItemId::new(706), 10), // Platinum Bar
                Item::new(ItemId::new(182), 8),  // Diamond
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));

        // --- MILESTONE 11 RECIPES ---
        // Jungle Gear at Iron/Lead Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::AMAZON, 1),
            vec![
                Item::new(ItemId::new(620), 8), // Rich Mahogany
                Item::new(ItemId::new(331), 9), // Jungle Spores
                Item::new(ItemId::STINGER, 12),
                Item::new(ItemId::VINE, 1),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::JUNGLE_HAT, 1),
            vec![Item::new(ItemId::new(331), 8)], // Jungle Spores
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::JUNGLE_SHIRT, 1),
            vec![
                Item::new(ItemId::new(331), 16), // Jungle Spores
                Item::new(ItemId::STINGER, 10),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::JUNGLE_PANTS, 1),
            vec![
                Item::new(ItemId::new(331), 8), // Jungle Spores
                Item::new(ItemId::VINE, 2),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::THORN_CHAKRAM, 1),
            vec![
                Item::new(ItemId::new(331), 6), // Jungle Spores
                Item::new(ItemId::STINGER, 9),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::BLADE_OF_GRASS, 1),
            vec![
                Item::new(ItemId::new(331), 15), // Jungle Spores
                Item::new(ItemId::STINGER, 12),
                Item::new(ItemId::VINE, 3),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::SNAPTHORN, 1),
            vec![
                Item::new(ItemId::new(331), 3), // Jungle Spores
                Item::new(ItemId::STINGER, 12),
                Item::new(ItemId::VINE, 3),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::IVY_WHIP, 1),
            vec![
                Item::new(ItemId::new(331), 12), // Jungle Spores
                Item::new(ItemId::VINE, 3),
            ],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));

        // Crowns at Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::GOLD_CROWN, 1),
            vec![
                Item::new(ItemId::new(19), 5),  // Gold Bar
                Item::new(ItemId::new(178), 1), // Ruby
            ],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::PLATINUM_CROWN, 1),
            vec![
                Item::new(ItemId::new(706), 5), // Platinum Bar
                Item::new(ItemId::new(178), 1), // Ruby
            ],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // Boss Summons: Slime Crown (20 Gel + Gold/Platinum Crown at Altar Tile 26)
        for crown in [ItemId::GOLD_CROWN, ItemId::PLATINUM_CROWN] {
            self.register(Recipe::with_category(
                Item::new(ItemId::SLIME_CROWN, 1),
                vec![
                    Item::new(ItemId::new(23), 20), // 20 Gel
                    Item::new(crown, 1),
                ],
                Some(TileId::new(26)), // Demon / Crimson Altar
                RecipeCategory::Misc,
            ));
        }

        // Abeemination (By Hand)
        self.register(Recipe::with_category(
            Item::new(ItemId::ABEEMINATION, 1),
            vec![
                Item::new(ItemId::HONEY_BLOCK, 5),
                Item::new(ItemId::HIVE_BLOCK, 5),
                Item::new(ItemId::STINGER, 1),
                Item::new(ItemId::BOTTLED_HONEY, 1),
            ],
            None,
            RecipeCategory::Misc,
        ));

        // Deer Thing (3 Flinx Fur + 5 Demonite/Crimtane Ore + 1 Lens at Altar Tile 26)
        for ore in [ItemId::DEMONITE_ORE, ItemId::CRIMTANE_ORE] {
            self.register(Recipe::with_category(
                Item::new(ItemId::DEER_THING, 1),
                vec![
                    Item::new(ItemId::FLINX_FUR, 3),
                    Item::new(ore, 5),
                    Item::new(ItemId::new(38), 1), // Lens
                ],
                Some(TileId::new(26)), // Demon / Crimson Altar
                RecipeCategory::Misc,
            ));
        }

        // Goblin Battle Standard (10 Tattered Cloth + 5 Any Wood at Loom Tile 86)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::GOBLIN_BATTLE_STANDARD, 1),
                vec![
                    Item::new(ItemId::TATTERED_CLOTH, 10),
                    Item::new(ItemId::WOOD, 5),
                ],
                Some(TileId::LOOM),
                RecipeCategory::Misc,
            )
            .with_any_wood(),
        );

        // Solidifier (Tile 220): Slime Spear & Slime Whip
        self.register(Recipe::with_category(
            Item::new(ItemId::SLIME_SPEAR, 1),
            vec![Item::new(ItemId::new(23), 10)], // 10 Gel
            Some(TileId::SOLIDIFIER),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::SLIME_WHIP, 1),
            vec![Item::new(ItemId::new(23), 50)], // 50 Gel
            Some(TileId::SOLIDIFIER),
            RecipeCategory::Weapons,
        ));

        // Bee Wax (2431) gear at Anvil (Tile 16)
        for (item_id, wax_count, category) in [
            (ItemId::BEE_HEADGEAR, 8, RecipeCategory::Armor),
            (ItemId::BEE_BREASTPLATE, 12, RecipeCategory::Armor),
            (ItemId::BEE_GREAVES, 10, RecipeCategory::Armor),
            (ItemId::HORNET_STAFF, 14, RecipeCategory::Weapons),
        ] {
            self.register(Recipe::with_category(
                Item::new(item_id, 1),
                vec![Item::new(ItemId::BEE_WAX, wax_count)],
                Some(TileId::new(16)),
                category,
            ));
        }

        // Tinkerer's Workshop (Tile 114) combinations
        self.register(
            Recipe::with_category(
                Item::new(ItemId::SPECTRE_BOOTS, 1),
                vec![
                    Item::new(ItemId::HERMES_BOOTS, 1),
                    Item::new(ItemId::ROCKET_BOOTS, 1),
                ],
                Some(TileId::TINKERERS_WORKSHOP),
                RecipeCategory::Armor,
            )
            .with_substitutes(
                ItemId::HERMES_BOOTS,
                vec![ItemId(989), ItemId(1579), ItemId(4055)],
            ),
        );
        self.register(Recipe::with_category(
            Item::new(ItemId::LIGHTNING_BOOTS, 1),
            vec![
                Item::new(ItemId::SPECTRE_BOOTS, 1),
                Item::new(ItemId::new(212), 1), // Anklet of the Wind
                Item::new(ItemId::new(285), 1), // Aglet
            ],
            Some(TileId::TINKERERS_WORKSHOP),
            RecipeCategory::Armor,
        ));
        self.register(
            Recipe::with_category(
                Item::new(ItemId::FROSTSPARK_BOOTS, 1),
                vec![
                    Item::new(ItemId::LIGHTNING_BOOTS, 1),
                    Item::new(ItemId::new(950), 1), // Ice Skates
                ],
                Some(TileId::TINKERERS_WORKSHOP),
                RecipeCategory::Armor,
            )
            .with_substitutes(ItemId::LIGHTNING_BOOTS, vec![ItemId(898)]),
        );
        self.register(
            Recipe::with_category(
                Item::new(ItemId::LAVA_WADERS, 1),
                vec![
                    Item::new(ItemId::WATER_WALKING_BOOTS, 1),
                    Item::new(ItemId::new(906), 1), // Lava Charm
                    Item::new(ItemId::OBSIDIAN_SKULL, 1),
                    Item::new(ItemId::new(1323), 1), // Obsidian Rose
                ],
                Some(TileId::TINKERERS_WORKSHOP),
                RecipeCategory::Armor,
            )
            .with_substitutes(ItemId::WATER_WALKING_BOOTS, vec![ItemId(863)]),
        );
        self.register(Recipe::with_category(
            Item::new(ItemId::TERRASPARK_BOOTS, 1),
            vec![
                Item::new(ItemId::FROSTSPARK_BOOTS, 1),
                Item::new(ItemId::LAVA_WADERS, 1),
            ],
            Some(TileId::TINKERERS_WORKSHOP),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::OBSIDIAN_SHIELD, 1),
            vec![
                Item::new(ItemId::new(156), 1), // Cobalt Shield
                Item::new(ItemId::OBSIDIAN_SKULL, 1),
            ],
            Some(TileId::TINKERERS_WORKSHOP),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::MANA_FLOWER, 1),
            vec![
                Item::new(ItemId::NATURES_GIFT, 1),
                Item::new(ItemId::MANA_POTION, 1),
            ],
            Some(TileId::TINKERERS_WORKSHOP),
            RecipeCategory::Magic,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::STINGER_NECKLACE, 1),
            vec![
                Item::new(ItemId::HONEY_COMB, 1),
                Item::new(ItemId::SHARK_TOOTH_NECKLACE, 1),
            ],
            Some(TileId::TINKERERS_WORKSHOP),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::SWEETHEART_NECKLACE, 1),
            vec![
                Item::new(ItemId::HONEY_COMB, 1),
                Item::new(ItemId::PANIC_NECKLACE, 1),
            ],
            Some(TileId::TINKERERS_WORKSHOP),
            RecipeCategory::Armor,
        ));

        // --- MILESTONE 12 RECIPES: HELLSTONE, MOLTEN GEAR & HARDMODE TIERS ---
        // Hellstone Bar (175): 3 Hellstone (174) + 1 Obsidian (173) at Hellforge (77)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(175), 1),
            vec![
                Item::new(ItemId::new(174), 3),
                Item::new(ItemId::new(173), 1),
            ],
            Some(HELLFORGE_TILE),
            RecipeCategory::Blocks,
        ));

        // Molten Gear at Iron/Lead Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(122), 1), // Molten Pickaxe
            vec![Item::new(ItemId::new(175), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(217), 1), // Molten Hamaxe
            vec![Item::new(ItemId::new(175), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Tools,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(121), 1), // Volcano / Fiery Greatsword
            vec![Item::new(ItemId::new(175), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(120), 1), // Molten Fury
            vec![Item::new(ItemId::new(175), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(231), 1), // Molten Helmet
            vec![Item::new(ItemId::new(175), 10)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(232), 1), // Molten Breastplate
            vec![Item::new(ItemId::new(175), 20)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(233), 1), // Molten Greaves
            vec![Item::new(ItemId::new(175), 15)],
            Some(TileId::new(16)),
            RecipeCategory::Armor,
        ));

        // Hardmode Bars: Cobalt (381) & Palladium (1184) [3 ore], Mythril (382) & Orichalcum (1191) [4 ore] at Hellforge (77)
        for (ore_id, bar_id, ore_cost) in [
            (364, 381, 3),   // Cobalt
            (1104, 1184, 3), // Palladium
            (365, 382, 4),   // Mythril
            (1105, 1191, 4), // Orichalcum
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(bar_id), 1),
                vec![Item::new(ItemId::new(ore_id), ore_cost)],
                Some(HELLFORGE_TILE),
                RecipeCategory::Blocks,
            ));
        }

        // Hardmode Bars: Adamantite (391) & Titanium (1198) [4 ore] at Adamantite/Titanium Forge (133)
        for (ore_id, bar_id) in [
            (366, 391),   // Adamantite
            (1106, 1198), // Titanium
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(bar_id), 1),
                vec![Item::new(ItemId::new(ore_id), 4)],
                Some(ADAMANTITE_FORGE_TILE),
                RecipeCategory::Blocks,
            ));
        }

        // Hardmode Stations: Mythril Anvil (525) & Orichalcum Anvil (1220) at Iron/Lead Anvil (Tile 16)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(525), 1),
            vec![Item::new(ItemId::new(382), 10)], // 10 Mythril Bar
            Some(TileId::new(16)),
            RecipeCategory::Furniture,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1220), 1),
            vec![Item::new(ItemId::new(1191), 12)], // 12 Orichalcum Bar
            Some(TileId::new(16)),
            RecipeCategory::Furniture,
        ));

        // Hardmode Stations: Adamantite Forge (524) & Titanium Forge (1221) at Mythril/Orichalcum Anvil (Tile 134)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(524), 1),
            vec![
                Item::new(ItemId::new(366), 30), // 30 Adamantite Ore
                Item::new(ItemId::new(221), 1),  // 1 Hellforge
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Furniture,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1221), 1),
            vec![
                Item::new(ItemId::new(1106), 30), // 30 Titanium Ore
                Item::new(ItemId::new(221), 1),   // 1 Hellforge
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Furniture,
        ));

        // Hardmode Pickaxes: Cobalt (776) & Palladium (1200) at Iron/Lead Anvil (Tile 16);
        // Mythril (777), Orichalcum (1201), Adamantite (778), Titanium (1202) & Pickaxe Axe (990) at Mythril/Orichalcum Anvil (Tile 134)
        for (pick_id, bar_id, bar_cost, station) in [
            (776, 381, 15, TileId::new(16)),      // Cobalt Pickaxe (110%)
            (1200, 1184, 18, TileId::new(16)),    // Palladium Pickaxe (130%)
            (777, 382, 15, MYTHRIL_ANVIL_TILE),   // Mythril Pickaxe (150%)
            (1201, 1191, 18, MYTHRIL_ANVIL_TILE), // Orichalcum Pickaxe (165%)
            (778, 391, 18, MYTHRIL_ANVIL_TILE),   // Adamantite Pickaxe (180%)
            (1202, 1198, 20, MYTHRIL_ANVIL_TILE), // Titanium Pickaxe (190%)
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(pick_id), 1),
                vec![Item::new(ItemId::new(bar_id), bar_cost)],
                Some(station),
                RecipeCategory::Tools,
            ));
        }
        self.register(Recipe::with_category(
            Item::new(ItemId::new(990), 1), // Pickaxe Axe (200%)
            vec![
                Item::new(ItemId::new(1225), 18), // Hallowed Bar
                Item::new(ItemId::new(547), 1),   // Soul of Fright
                Item::new(ItemId::new(548), 1),   // Soul of Might
                Item::new(ItemId::new(549), 1),   // Soul of Sight
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Tools,
        ));

        // --- WIRING PUMPS AT IRON/LEAD ANVIL (Tile 16) ---
        // Inlet Pump (581) & Outlet Pump (582): 10 Any Iron Bar (22/704) + 2 Wire (530)
        for pump_id in [581, 582] {
            self.register(
                Recipe::with_category(
                    Item::new(ItemId::new(pump_id), 1),
                    vec![
                        Item::new(ItemId::new(22), 10), // Iron Bar (or Lead Bar 704)
                        Item::new(ItemId::new(530), 2), // Wire
                    ],
                    Some(TileId::new(16)),
                    RecipeCategory::Misc,
                )
                .with_any_iron_bar(),
            );
        }

        // --- HARDMODE MECHANICAL BOSS SUMMONS AT MYTHRIL/ORICHALCUM ANVIL (Tile 134) ---
        // Mechanical Eye (544): 3 Lens (38) + 5 Any Iron Bar (22/704) + 6 Soul of Light (520)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(544), 1),
                vec![
                    Item::new(ItemId::new(38), 3),  // Lens
                    Item::new(ItemId::new(22), 5),  // Any Iron Bar
                    Item::new(ItemId::new(520), 6), // Soul of Light
                ],
                Some(MYTHRIL_ANVIL_TILE),
                RecipeCategory::Misc,
            )
            .with_any_iron_bar(),
        );

        // Mechanical Worm (556): 6 Rotten Chunk (68) or 6 Vertebrae (1330) + 5 Any Iron Bar + 6 Soul of Night (521)
        for evil_material in [68, 1330] {
            self.register(
                Recipe::with_category(
                    Item::new(ItemId::new(556), 1),
                    vec![
                        Item::new(ItemId::new(evil_material), 6),
                        Item::new(ItemId::new(22), 5),  // Any Iron Bar
                        Item::new(ItemId::new(521), 6), // Soul of Night
                    ],
                    Some(MYTHRIL_ANVIL_TILE),
                    RecipeCategory::Misc,
                )
                .with_any_iron_bar(),
            );
        }

        // Mechanical Skull (557): 30 Bone (154) + 5 Any Iron Bar + 3 Soul of Light (520) + 3 Soul of Night (521)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(557), 1),
                vec![
                    Item::new(ItemId::new(154), 30), // Bone
                    Item::new(ItemId::new(22), 5),   // Any Iron Bar
                    Item::new(ItemId::new(520), 3),  // Soul of Light
                    Item::new(ItemId::new(521), 3),  // Soul of Night
                ],
                Some(MYTHRIL_ANVIL_TILE),
                RecipeCategory::Misc,
            )
            .with_any_iron_bar(),
        );

        // --- LUNAR ENDGAME SUMMON AT ANCIENT MANIPULATOR (Tile 412) ---
        // Celestial Sigil (3601): 20 Solar (3458) + 20 Vortex (3456) + 20 Nebula (3457) + 20 Stardust (3459)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3601), 1),
            vec![
                Item::new(ItemId::new(3458), 20), // Solar Fragment
                Item::new(ItemId::new(3456), 20), // Vortex Fragment
                Item::new(ItemId::new(3457), 20), // Nebula Fragment
                Item::new(ItemId::new(3459), 20), // Stardust Fragment
            ],
            Some(ANCIENT_MANIPULATOR_TILE),
            RecipeCategory::Misc,
        ));

        self.register_overhaul_recipes();
        self.register_catalog_parity_recipes();
    }

    /// Registers authentic Terraria 1.4.5.0 Zenith crafting tree, Wings,
    /// Core Buff Potions, and Hardmode/Endgame Armor sets.
    fn register_overhaul_recipes(&mut self) {
        // --- CHLOROPHYTE & LUMINITE BAR SMELTING ---
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1006), 1),      // Chlorophyte Bar
            vec![Item::new(ItemId::new(947), 5)], // 5 Chlorophyte Ore
            Some(ADAMANTITE_FORGE_TILE),
            RecipeCategory::Blocks,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3467), 1),       // Luminite Bar
            vec![Item::new(ItemId::new(3460), 4)], // 4 Luminite
            Some(ANCIENT_MANIPULATOR_TILE),
            RecipeCategory::Blocks,
        ));

        // --- ZENITH CRAFTING TREE ---
        // Night's Edge (273): Light's Bane (46) / Blood Butcherer (795) + Muramasa (155) + Blade of Grass (190) + Volcano (121) at Altar (26)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(273), 1),
                vec![
                    Item::new(ItemId::new(46), 1),  // Light's Bane (or Blood Butcherer 795)
                    Item::new(ItemId::new(155), 1), // Muramasa
                    Item::new(ItemId::BLADE_OF_GRASS, 1),
                    Item::new(ItemId::new(121), 1), // Volcano
                ],
                Some(TileId::new(26)),
                RecipeCategory::Weapons,
            )
            .with_substitutes(ItemId::new(46), vec![ItemId::new(795)]),
        );
        // Excalibur (368): 12 Hallowed Bars (1225) at Mythril/Orichalcum Anvil (134)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(368), 1),
            vec![Item::new(ItemId::new(1225), 12)],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Weapons,
        ));
        // True Night's Edge (675): Night's Edge (273) + 20 Soul of Fright (547) + 20 Soul of Might (548) + 20 Soul of Sight (549)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(675), 1),
            vec![
                Item::new(ItemId::new(273), 1),
                Item::new(ItemId::new(547), 20),
                Item::new(ItemId::new(548), 20),
                Item::new(ItemId::new(549), 20),
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Weapons,
        ));
        // True Excalibur (674): Excalibur (368) + 24 Chlorophyte Bars (1006)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(674), 1),
            vec![
                Item::new(ItemId::new(368), 1),
                Item::new(ItemId::new(1006), 24),
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Weapons,
        ));
        // Terra Blade (757): True Night's Edge (675) + True Excalibur (674) + Broken Hero Sword (1570)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(757), 1),
            vec![
                Item::new(ItemId::new(675), 1),
                Item::new(ItemId::new(674), 1),
                Item::new(ItemId::new(1570), 1),
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Weapons,
        ));
        // Zenith (4956): All 10 swords at Mythril/Orichalcum Anvil (134)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(4956), 1),
            vec![
                Item::new(ItemId::new(757), 1),  // Terra Blade
                Item::new(ItemId::new(3063), 1), // Meowmere
                Item::new(ItemId::new(3065), 1), // Star Wrath
                Item::new(ItemId::new(2880), 1), // Influx Waver
                Item::new(ItemId::new(1826), 1), // The Horseman's Blade
                Item::new(ItemId::new(3018), 1), // Seedler
                Item::new(ItemId::new(65), 1),   // Starfury
                Item::new(ItemId::BEE_KEEPER, 1),
                Item::new(ItemId::new(989), 1), // Enchanted Sword
                Item::new(ItemId::COPPER_SHORTSWORD, 1),
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Weapons,
        ));

        // --- KEY WINGS ---
        // Hardmode Wings at Mythril/Orichalcum Anvil (134)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(493), 1), // Angel Wings
            vec![
                Item::new(ItemId::new(575), 20), // Soul of Flight
                Item::new(ItemId::new(320), 10), // Feather
                Item::new(ItemId::new(520), 25), // Soul of Light
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Armor,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(492), 1), // Demon Wings
            vec![
                Item::new(ItemId::new(575), 20), // Soul of Flight
                Item::new(ItemId::new(320), 10), // Feather
                Item::new(ItemId::new(521), 25), // Soul of Night
            ],
            Some(MYTHRIL_ANVIL_TILE),
            RecipeCategory::Armor,
        ));
        for (wings_id, material_id, material_count) in [
            (761, 501, 99),  // Fairy Wings: 99 Pixie Dust + 20 Soul of Flight
            (822, 1519, 1),  // Frozen Wings: 1 Ice Feather + 20 Soul of Flight
            (785, 1516, 1),  // Harpy Wings: 1 Giant Harpy Feather + 20 Soul of Flight
            (2280, 2218, 8), // Beetle Wings: 8 Beetle Husk + 20 Soul of Flight
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(wings_id), 1),
                vec![
                    Item::new(ItemId::new(575), 20),
                    Item::new(ItemId::new(material_id), material_count),
                ],
                Some(MYTHRIL_ANVIL_TILE),
                RecipeCategory::Armor,
            ));
        }
        // Lunar Wings at Ancient Manipulator (412): 14 Fragment + 10 Luminite Bar
        for (wings_id, fragment_id) in [
            (3468, 3458), // Solar Wings
            (3469, 3456), // Vortex Booster
            (3470, 3457), // Nebula Mantle
            (3471, 3459), // Stardust Wings
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(wings_id), 1),
                vec![
                    Item::new(ItemId::new(fragment_id), 14),
                    Item::new(ItemId::new(3467), 10),
                ],
                Some(ANCIENT_MANIPULATOR_TILE),
                RecipeCategory::Armor,
            ));
        }

        // --- CORE BUFF POTIONS AT PLACED BOTTLE (13) / ALCHEMY TABLE (355) ---
        let bottle = Some(TileId::BOTTLES);
        // Ironskin (292): Bottled Water + Daybloom + Iron/Lead Ore
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(292), 1),
                vec![
                    Item::new(ItemId::new(126), 1),
                    Item::new(ItemId::new(313), 1),
                    Item::new(ItemId::new(11), 1),
                ],
                bottle,
                RecipeCategory::Potions,
            )
            .with_substitutes(ItemId::new(11), vec![ItemId::new(700)]),
        );
        // Spelunker (296): Bottled Water + Blinkroot + Moonglow + Gold/Platinum Ore
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(296), 1),
                vec![
                    Item::new(ItemId::new(126), 1),
                    Item::new(ItemId::new(315), 1),
                    Item::new(ItemId::new(314), 1),
                    Item::new(ItemId::new(13), 1),
                ],
                bottle,
                RecipeCategory::Potions,
            )
            .with_substitutes(ItemId::new(13), vec![ItemId::new(702)]),
        );
        // Mining (2322): Bottled Water + Blinkroot + Iron/Lead Ore
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(2322), 1),
                vec![
                    Item::new(ItemId::new(126), 1),
                    Item::new(ItemId::new(315), 1),
                    Item::new(ItemId::new(11), 1),
                ],
                bottle,
                RecipeCategory::Potions,
            )
            .with_substitutes(ItemId::new(11), vec![ItemId::new(700)]),
        );

        let potion_recipes: &[(i32, &[i32])] = &[
            (289, &[126, 313, 183]), // Regeneration: Bottled Water + Daybloom + Mushroom
            (290, &[126, 315, 313]), // Swiftness: Bottled Water + Blinkroot + Daybloom
            (2346, &[126, 2303, 315]), // Endurance: Bottled Water + Armored Cavefish + Blinkroot
            (2349, &[126, 2318, 316]), // Wrath: Bottled Water + Ebonkoi + Deathweed
            (2347, &[126, 2319, 316]), // Rage: Bottled Water + Hemopiranha + Deathweed
            (2345, &[126, 2310, 314, 2358, 317]), // Lifeforce: Water + Prismite + Moonglow + Shiverthorn + Waterleaf
            (303, &[126, 313, 38]),               // Archery: Bottled Water + Daybloom + Lens
            (294, &[126, 314, 316, 75]), // Magic Power: Bottled Water + Moonglow + Deathweed + Fallen Star
            (293, &[126, 314, 313, 75]), // Mana Regen: Bottled Water + Moonglow + Daybloom + Fallen Star
            (288, &[126, 318, 317, 173]), // Obsidian Skin: Bottled Water + Fireblossom + Waterleaf + Obsidian
            (291, &[126, 317, 313]),      // Gills: Bottled Water + Waterleaf + Daybloom
            (295, &[126, 313, 315, 320]), // Featherfall: Bottled Water + Daybloom + Blinkroot + Feather
            (305, &[126, 318, 316, 315, 320]), // Gravitation: Water + Fireblossom + Deathweed + Blinkroot + Feather
            (304, &[126, 313, 315, 209]), // Hunter: Bottled Water + Daybloom + Blinkroot + Stinger
            (2329, &[126, 2358, 315]),    // Dangersense: Bottled Water + Shiverthorn + Blinkroot
            (298, &[126, 313, 183]),      // Shine: Bottled Water + Daybloom + Glowing Mushroom
            (299, &[126, 313, 315]),      // Night Owl: Bottled Water + Daybloom + Blinkroot
            (2350, &[126, 2309, 313]),    // Recall: Bottled Water + Specular Fish + Daybloom
        ];
        for &(potion_id, ingredients) in potion_recipes {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(potion_id), 1),
                ingredients
                    .iter()
                    .map(|&id| Item::new(ItemId::new(id), 1))
                    .collect(),
                bottle,
                RecipeCategory::Potions,
            ));
        }

        // --- HARDMODE & ENDGAME ARMOR SETS ---
        // Hallowed Armor at Mythril/Orichalcum Anvil (134)
        for (piece_id, bar_cost) in [
            (559, 12),  // Hallowed Mask
            (553, 12),  // Hallowed Helmet
            (558, 12),  // Hallowed Headgear
            (4873, 12), // Hallowed Hood
            (551, 24),  // Hallowed Plate Mail
            (552, 18),  // Hallowed Greaves
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(piece_id), 1),
                vec![Item::new(ItemId::new(1225), bar_cost)],
                Some(MYTHRIL_ANVIL_TILE),
                RecipeCategory::Armor,
            ));
        }

        // Chlorophyte Armor at Mythril/Orichalcum Anvil (134)
        for (piece_id, bar_cost) in [
            (1001, 12), // Chlorophyte Mask
            (1002, 12), // Chlorophyte Helmet
            (1003, 12), // Chlorophyte Headgear
            (1004, 24), // Chlorophyte Plate Mail
            (1005, 18), // Chlorophyte Greaves
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(piece_id), 1),
                vec![Item::new(ItemId::new(1006), bar_cost)],
                Some(MYTHRIL_ANVIL_TILE),
                RecipeCategory::Armor,
            ));
        }

        // Celestial Lunar Endgame Armor Sets at Ancient Manipulator (412)
        for (helm, body, legs, fragment_id) in [
            (2763, 2764, 2765, 3458), // Solar Flare
            (2757, 2758, 2759, 3456), // Vortex
            (2760, 2761, 2762, 3457), // Nebula
            (3381, 3382, 3383, 3459), // Stardust
        ] {
            for (piece_id, bars, frags) in [(helm, 8, 10), (body, 16, 20), (legs, 12, 15)] {
                self.register(Recipe::with_category(
                    Item::new(ItemId::new(piece_id), 1),
                    vec![
                        Item::new(ItemId::new(3467), bars),         // Luminite Bar
                        Item::new(ItemId::new(fragment_id), frags), // Celestial Fragment
                    ],
                    Some(ANCIENT_MANIPULATOR_TILE),
                    RecipeCategory::Armor,
                ));
            }
        }
    }

    /// Registers authentic Terraria 1.4.5.0 Tinkerer's Workshop accessory trees
    /// (Ankh Shield, Cell Phone / Shellphone, Fire Gauntlet, Destroyer Emblem,
    /// Sniper/Recon Scope, Star Veil, Charm of Myths, Master Ninja Gear, Celestial Shell),
    /// Lunar Pillar weapons, Hardmode weapons, ammo, endgame armor, stations, and biome torches.
    fn register_catalog_parity_recipes(&mut self) {
        let workshop = Some(TileId::TINKERERS_WORKSHOP);
        let anvil = Some(TileId::new(16));
        let hm_anvil = Some(MYTHRIL_ANVIL_TILE);
        let manipulator = Some(ANCIENT_MANIPULATOR_TILE);

        // --- 1. ANKH SHIELD CHAIN (Tinkerer's Workshop, Tile 114) ---
        for (result, a, b) in [
            (901, 886, 892),   // Armor Bracing = Armor Polish + Vitamins
            (902, 887, 885),   // Medicated Bandage = Bezoar + Adhesive Bandage
            (903, 889, 893),   // The Plan = Fast Clock + Trifold Map
            (904, 890, 891),   // Countercurse Mantra = Megaphone + Nazar
            (5354, 888, 3781), // Reflective Shades = Blindfold + Pocket Mirror
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(result), 1),
                vec![Item::new(ItemId::new(a), 1), Item::new(ItemId::new(b), 1)],
                workshop,
                RecipeCategory::Armor,
            ));
        }
        // Ankh Charm (1612) = 5 combined debuff immunity accessories
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1612), 1),
            vec![
                Item::new(ItemId::new(901), 1),  // Armor Bracing
                Item::new(ItemId::new(902), 1),  // Medicated Bandage
                Item::new(ItemId::new(903), 1),  // The Plan
                Item::new(ItemId::new(904), 1),  // Countercurse Mantra
                Item::new(ItemId::new(5354), 1), // Reflective Shades
            ],
            workshop,
            RecipeCategory::Armor,
        ));
        // Ankh Shield (1613) = Obsidian Shield (397) + Ankh Charm (1612)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1613), 1),
            vec![
                Item::new(ItemId::OBSIDIAN_SHIELD, 1),
                Item::new(ItemId::new(1612), 1),
            ],
            workshop,
            RecipeCategory::Armor,
        ));

        // --- 2. WATCHES, CELL PHONE & SHELLPHONE CHAIN ---
        // Pocket Watches at Table (Tile 14): 10 Metal Bars + 1 Chain
        for (watch_id, bar_id) in [
            (15, 20),   // Copper Watch
            (707, 703), // Tin Watch
            (16, 21),   // Silver Watch
            (708, 705), // Tungsten Watch
            (17, 19),   // Gold Watch
            (709, 706), // Platinum Watch
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(watch_id), 1),
                vec![
                    Item::new(ItemId::new(bar_id), 10),
                    Item::new(ItemId::CHAIN, 1),
                ],
                Some(TileId::TABLE),
                RecipeCategory::Misc,
            ));
        }
        // GPS (395) = Gold/Platinum Watch (17/709) + Depth Meter (18) + Compass (393)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(395), 1),
                vec![
                    Item::new(ItemId::new(17), 1),
                    Item::new(ItemId::DEPTH_METER, 1),
                    Item::new(ItemId::new(393), 1),
                ],
                workshop,
                RecipeCategory::Misc,
            )
            .with_substitutes(ItemId::new(17), vec![ItemId::new(709)]),
        );
        // R.E.K. 3000 (3122) = Radar (3084) + Lifeform Analyzer (3118) + Tally Counter (3095)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3122), 1),
            vec![
                Item::new(ItemId::new(3084), 1),
                Item::new(ItemId::new(3118), 1),
                Item::new(ItemId::new(3095), 1),
            ],
            workshop,
            RecipeCategory::Misc,
        ));
        // Goblin Tech (3121) = Stopwatch (3099) + DPS Meter (3119) + Metal Detector (3102)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3121), 1),
            vec![
                Item::new(ItemId::new(3099), 1),
                Item::new(ItemId::new(3119), 1),
                Item::new(ItemId::new(3102), 1),
            ],
            workshop,
            RecipeCategory::Misc,
        ));
        // Fish Finder (3036) = Fisherman's Pocket Guide (3120) + Weather Radio (3037) + Sextant (3096)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3036), 1),
            vec![
                Item::new(ItemId::new(3120), 1),
                Item::new(ItemId::new(3037), 1),
                Item::new(ItemId::new(3096), 1),
            ],
            workshop,
            RecipeCategory::Misc,
        ));
        // PDA (3123) = GPS (395) + R.E.K. 3000 (3122) + Goblin Tech (3121) + Fish Finder (3036)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3123), 1),
            vec![
                Item::new(ItemId::new(395), 1),
                Item::new(ItemId::new(3122), 1),
                Item::new(ItemId::new(3121), 1),
                Item::new(ItemId::new(3036), 1),
            ],
            workshop,
            RecipeCategory::Misc,
        ));
        // Cell Phone (3124) = PDA (3123) + Magic Mirror (50) / Ice Mirror (3199)
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(3124), 1),
                vec![
                    Item::new(ItemId::new(3123), 1),
                    Item::new(ItemId::new(50), 1),
                ],
                workshop,
                RecipeCategory::Tools,
            )
            .with_substitutes(ItemId::new(50), vec![ItemId::new(3199)]),
        );
        // Shellphone (5358) = Cell Phone (3124) + Magic Conch (4263) + Demon Conch (4819)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(5358), 1),
            vec![
                Item::new(ItemId::new(3124), 1),
                Item::new(ItemId::new(4263), 1),
                Item::new(ItemId::new(4819), 1),
            ],
            workshop,
            RecipeCategory::Tools,
        ));

        // --- 3. COMBAT ACCESSORY TREES (Tinkerer's Workshop, Tile 114) ---
        // Avenger Emblem (935) = Any Class Emblem + 5 Might + 5 Sight + 5 Fright
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(935), 1),
                vec![
                    Item::new(ItemId::new(490), 1),
                    Item::new(ItemId::new(547), 5),
                    Item::new(ItemId::new(548), 5),
                    Item::new(ItemId::new(549), 5),
                ],
                workshop,
                RecipeCategory::Armor,
            )
            .with_substitutes(
                ItemId::new(490),
                vec![ItemId::new(489), ItemId::new(491), ItemId::new(2998)],
            ),
        );
        // Two-ingredient Tinkerer's Workshop combat combinations
        for (result, a, b, category) in [
            // Fire Gauntlet & Berserker's Glove chain
            (897, 536, 211, RecipeCategory::Armor), // Power Glove = Titan Glove + Feral Claws
            (936, 897, 935, RecipeCategory::Armor), // Mechanical Glove = Power Glove + Avenger Emblem
            (1343, 936, 1322, RecipeCategory::Armor), // Fire Gauntlet = Mechanical Glove + Magma Stone
            (3992, 897, 3016, RecipeCategory::Armor), // Berserker's Glove = Power Glove + Flesh Knuckles
            // Destroyer Emblem, Sniper Scope & Recon Scope chain
            (1301, 935, 1248, RecipeCategory::Armor), // Destroyer Emblem = Avenger Emblem + Eye of the Golem
            (1858, 1300, 1301, RecipeCategory::Armor), // Sniper Scope = Rifle Scope + Destroyer Emblem
            (4005, 1858, 3015, RecipeCategory::Armor), // Recon Scope = Sniper Scope + Putrid Scent
            // Quivers
            (4002, 1321, 1322, RecipeCategory::Armor), // Molten Quiver = Magic Quiver + Magma Stone
            (4006, 1321, 3015, RecipeCategory::Armor), // Stalker's Quiver = Magic Quiver + Putrid Scent
            // Star Veil & Charm of Myths
            (862, 532, 554, RecipeCategory::Armor), // Star Veil = Star Cloak + Cross Necklace
            (860, 49, 535, RecipeCategory::Armor), // Charm of Myths = Band of Regeneration + Philosopher's Stone
            // Tiger Climbing Gear (Master Ninja Gear step 1)
            (976, 953, 975, RecipeCategory::Armor), // Tiger Climbing Gear = Climbing Claws + Shoe Spikes
            // Celestial Shell chain
            (861, 485, 497, RecipeCategory::Armor), // Moon Shell = Moon Charm + Neptune's Shell
            (1865, 899, 900, RecipeCategory::Armor), // Celestial Stone = Sun Stone + Moon Stone
            (3110, 1865, 861, RecipeCategory::Armor), // Celestial Shell = Celestial Stone + Moon Shell
            // Magic Accessory combos
            (982, 111, 49, RecipeCategory::Magic), // Mana Regeneration Band = Band of Starpower + Band of Regeneration
            (1595, 982, 216, RecipeCategory::Magic), // Magic Cuffs = Mana Regen Band + Shackle
            (2221, 2219, 1595, RecipeCategory::Magic), // Celestial Cuffs = Celestial Magnet + Magic Cuffs
            (2220, 2219, 935, RecipeCategory::Magic), // Celestial Emblem = Celestial Magnet + Avenger Emblem
            (4000, 555, 2219, RecipeCategory::Magic), // Magnet Flower = Mana Flower + Celestial Magnet
            (3991, 555, 3015, RecipeCategory::Magic), // Arcane Flower = Mana Flower + Putrid Scent
            (4001, 555, 532, RecipeCategory::Magic),  // Mana Cloak = Mana Flower + Star Cloak
            // Shield, Summoner & Balloon combos
            (3997, 938, 1253, RecipeCategory::Armor), // Frozen Shield = Paladin's Shield + Frozen Turtle Shell
            (3998, 938, 3016, RecipeCategory::Armor), // Hero Shield = Paladin's Shield + Flesh Knuckles
            (1864, 1845, 1167, RecipeCategory::Armor), // Papyrus Scarab = Necromantic Scroll + Hercules Beetle
            (399, 53, 159, RecipeCategory::Armor), // Cloud in a Balloon = Cloud in a Bottle + Shiny Red Balloon
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(result), 1),
                vec![Item::new(ItemId::new(a), 1), Item::new(ItemId::new(b), 1)],
                workshop,
                category,
            ));
        }
        // Master Ninja Gear (984) = Tiger Climbing Gear (976) + Tabi (977) + Black Belt (963)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(984), 1),
            vec![
                Item::new(ItemId::new(976), 1),
                Item::new(ItemId::new(977), 1),
                Item::new(ItemId::new(963), 1),
            ],
            workshop,
            RecipeCategory::Armor,
        ));

        // --- 4. LUNAR PILLAR WEAPONS & SUPER HEALING POTION (Ancient Manipulator, Tile 412) ---
        for (weapon_id, fragment_id, category) in [
            (3473, 3458, RecipeCategory::Weapons), // Solar Eruption (18 Solar)
            (3543, 3458, RecipeCategory::Weapons), // Daybreak (18 Solar)
            (3475, 3456, RecipeCategory::Weapons), // Vortex Beater (18 Vortex)
            (3540, 3456, RecipeCategory::Weapons), // Phantasm (18 Vortex)
            (3476, 3457, RecipeCategory::Magic),   // Nebula Arcanum (18 Nebula)
            (3542, 3457, RecipeCategory::Magic),   // Nebula Blaze (18 Nebula)
            (3531, 3459, RecipeCategory::Weapons), // Stardust Dragon Staff (18 Stardust)
            (3474, 3459, RecipeCategory::Weapons), // Stardust Cell Staff (18 Stardust)
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(weapon_id), 1),
                vec![Item::new(ItemId::new(fragment_id), 18)],
                manipulator,
                category,
            ));
        }
        // Super Healing Potion (3544 x4) at Placed Bottle (13) / Alchemy Table (355)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3544), 4),
            vec![
                Item::new(ItemId::new(499), 4),  // Greater Healing Potion
                Item::new(ItemId::new(3458), 1), // Solar Fragment
                Item::new(ItemId::new(3456), 1), // Vortex Fragment
                Item::new(ItemId::new(3457), 1), // Nebula Fragment
                Item::new(ItemId::new(3459), 1), // Stardust Fragment
            ],
            Some(TileId::BOTTLES),
            RecipeCategory::Potions,
        ));

        // --- 5. KEY HARDMODE & PROGRESSION WEAPONS ---
        // Megashark (533): Minishark + Illegal Gun Parts + 5 Shark Fin + 20 Soul of Might
        self.register(Recipe::with_category(
            Item::new(ItemId::new(533), 1),
            vec![
                Item::new(ItemId::new(98), 1),
                Item::new(ItemId::new(324), 1),
                Item::new(ItemId::new(319), 5),
                Item::new(ItemId::new(547), 20),
            ],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        // Onyx Blaster (3788): Shotgun + 2 Dark Shard + 10 Soul of Night
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3788), 1),
            vec![
                Item::new(ItemId::new(534), 1),
                Item::new(ItemId::new(527), 2),
                Item::new(ItemId::new(521), 10),
            ],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        // Chlorophyte Shotbow (1229): 12 Chlorophyte Bar
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1229), 1),
            vec![Item::new(ItemId::new(1006), 12)],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        // Flamethrower (506): 20 Any Iron Bar + Illegal Gun Parts + 20 Soul of Fright
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(506), 1),
                vec![
                    Item::new(ItemId::new(22), 20),
                    Item::new(ItemId::new(324), 1),
                    Item::new(ItemId::new(549), 20),
                ],
                hm_anvil,
                RecipeCategory::Weapons,
            )
            .with_any_iron_bar(),
        );
        // Gungnir (550) & Durendal (4678): 12 Hallowed Bar
        for weapon_id in [550, 4678] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(weapon_id), 1),
                vec![Item::new(ItemId::new(1225), 12)],
                hm_anvil,
                RecipeCategory::Weapons,
            ));
        }
        // Light Disc (561): 4 Hallowed Bar + 3 Soul of Light + 5 Soul of Might
        self.register(Recipe::with_category(
            Item::new(ItemId::new(561), 1),
            vec![
                Item::new(ItemId::new(1225), 4),
                Item::new(ItemId::new(520), 3),
                Item::new(ItemId::new(547), 5),
            ],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        // Sky Fracture (3787): Magic Missile + 2 Light Shard + 16 Soul of Light
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3787), 1),
            vec![
                Item::new(ItemId::MAGIC_MISSILE, 1),
                Item::new(ItemId::new(528), 2),
                Item::new(ItemId::new(520), 16),
            ],
            hm_anvil,
            RecipeCategory::Magic,
        ));
        // Hardmode Spell Tomes at Bookcase (Tile 101): Golden Shower, Cursed Flames, Crystal Storm
        for (tome_id, mat_id, soul_id) in [
            (1336, 1332, 521), // Golden Shower: Spell Tome + 20 Ichor + 15 Soul of Night
            (519, 522, 521),   // Cursed Flames: Spell Tome + 20 Cursed Flame + 15 Soul of Night
            (518, 502, 520),   // Crystal Storm: Spell Tome + 20 Crystal Shard + 15 Soul of Light
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(tome_id), 1),
                vec![
                    Item::new(ItemId::new(531), 1),
                    Item::new(ItemId::new(mat_id), 20),
                    Item::new(ItemId::new(soul_id), 15),
                ],
                Some(BOOKCASE_TILE),
                RecipeCategory::Magic,
            ));
        }
        // Rainbow Rod (495)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(495), 1),
            vec![
                Item::new(ItemId::new(502), 10),
                Item::new(ItemId::new(526), 2),
                Item::new(ItemId::new(501), 10),
                Item::new(ItemId::new(520), 8),
                Item::new(ItemId::new(548), 15),
            ],
            hm_anvil,
            RecipeCategory::Magic,
        ));
        // Meteor Staff (2750)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(2750), 1),
            vec![
                Item::new(ItemId::new(117), 20),
                Item::new(ItemId::new(501), 10),
                Item::new(ItemId::new(520), 10),
            ],
            hm_anvil,
            RecipeCategory::Magic,
        ));
        // Venom Staff (2188): Poison Staff + 14 Chlorophyte Bar
        self.register(Recipe::with_category(
            Item::new(ItemId::new(2188), 1),
            vec![
                Item::new(ItemId::new(1308), 1),
                Item::new(ItemId::new(1006), 14),
            ],
            hm_anvil,
            RecipeCategory::Magic,
        ));
        // Summoner Staves & Whips: Spider Staff, Queen Spider Staff, Cool Whip, Spinal Tap, Imp Staff, Flinx Staff
        self.register(Recipe::with_category(
            Item::new(ItemId::new(2551), 1),
            vec![Item::new(ItemId::new(2607), 16)],
            anvil,
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(2366), 1),
            vec![Item::new(ItemId::new(2607), 24)],
            anvil,
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(4911), 1), // Cool Whip
            vec![
                Item::new(ItemId::new(520), 8),
                Item::new(ItemId::new(521), 8),
                Item::new(ItemId::new(2161), 1),
            ],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(5074), 1), // Spinal Tap
            vec![Item::new(ItemId::BONE, 90), Item::new(ItemId::new(150), 55)],
            Some(TileId::WORK_BENCH),
            RecipeCategory::Weapons,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(2365), 1), // Imp Staff
            vec![Item::new(ItemId::new(175), 17)],
            anvil,
            RecipeCategory::Weapons,
        ));
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(5069), 1), // Flinx Staff
                vec![
                    Item::new(ItemId::FLINX_FUR, 6),
                    Item::new(ItemId::new(19), 10),
                ],
                anvil,
                RecipeCategory::Weapons,
            )
            .with_substitutes(ItemId::new(19), vec![ItemId::new(706)]),
        );

        // --- 6. SHROOMITE / SPECTRE BARS & LATE-HARDMODE ARMOR ---
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1552), 1), // Shroomite Bar
            vec![
                Item::new(ItemId::new(1006), 1),
                Item::new(ItemId::new(183), 15),
            ],
            Some(AUTOHAMMER_TILE),
            RecipeCategory::Blocks,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(3261), 2), // Spectre Bar x2
            vec![
                Item::new(ItemId::new(1006), 2),
                Item::new(ItemId::new(1508), 1),
            ],
            Some(ADAMANTITE_FORGE_TILE),
            RecipeCategory::Blocks,
        ));
        // Turtle Armor
        for (piece, bars) in [(1316, 12), (1317, 24), (1318, 18)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(piece), 1),
                vec![
                    Item::new(ItemId::new(1006), bars),
                    Item::new(ItemId::new(1328), 1),
                ],
                hm_anvil,
                RecipeCategory::Armor,
            ));
        }
        // Beetle Armor
        for (piece, turtle_piece, husks) in [
            (2199, 1316, 4),
            (2200, 1317, 8),
            (2201, 1317, 8),
            (2202, 1318, 6),
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(piece), 1),
                vec![
                    Item::new(ItemId::new(turtle_piece), 1),
                    Item::new(ItemId::new(2218), husks),
                ],
                hm_anvil,
                RecipeCategory::Armor,
            ));
        }
        // Shroomite Armor
        for (piece, bars) in [(1546, 12), (1547, 12), (1548, 12), (1549, 24), (1550, 18)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(piece), 1),
                vec![Item::new(ItemId::new(1552), bars)],
                hm_anvil,
                RecipeCategory::Armor,
            ));
        }
        // Spectre Armor
        for (piece, bars) in [(1503, 12), (2189, 12), (1504, 24), (1505, 18)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(piece), 1),
                vec![Item::new(ItemId::new(3261), bars)],
                hm_anvil,
                RecipeCategory::Armor,
            ));
        }

        // --- 7. HARDMODE ARROWS, BULLETS & ENDLESS POUCHES ---
        // Holy Arrow (516 x200)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(516), 200),
            vec![
                Item::new(ItemId::new(40), 200),
                Item::new(ItemId::new(501), 3),
                Item::new(ItemId::new(526), 1),
            ],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        // Cursed (545), Ichor (1334), Venom (1341) Arrows
        for (arrow_id, count, mat_id) in [(545, 150, 522), (1334, 150, 1332), (1341, 35, 1339)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(arrow_id), count),
                vec![
                    Item::new(ItemId::new(40), count),
                    Item::new(ItemId::new(mat_id), 1),
                ],
                hm_anvil,
                RecipeCategory::Weapons,
            ));
        }
        // Chlorophyte Arrow (1235 x150)
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1235), 150),
            vec![Item::new(ItemId::new(1006), 1)],
            hm_anvil,
            RecipeCategory::Weapons,
        ));
        // Crystal (515), Cursed (546), Ichor (1335), Chlorophyte (1179) Bullets
        for (bullet_id, count, mat_id) in [
            (515, 100, 502),
            (546, 150, 522),
            (1335, 150, 1332),
            (1179, 60, 1006),
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(bullet_id), count),
                vec![
                    Item::new(ItemId::MUSKET_BALL, count),
                    Item::new(ItemId::new(mat_id), 1),
                ],
                hm_anvil,
                RecipeCategory::Weapons,
            ));
        }
        // Empty Bullet specialty ammo at Work Bench: Venom, Party, Nano, Golden, Exploding
        for (bullet_id, mat_id) in [(1342, 1339), (1349, 1345), (1350, 1346), (1352, 1348)] {
            self.register(
                Recipe::with_category(
                    Item::new(ItemId::new(bullet_id), 50),
                    vec![
                        Item::new(ItemId::new(1432), 50),
                        Item::new(ItemId::new(mat_id), 1),
                    ],
                    Some(TileId::WORK_BENCH),
                    RecipeCategory::Weapons,
                )
                .with_substitutes(ItemId::new(1432), vec![ItemId::new(515)]),
            );
        }
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(1351), 50), // Exploding Bullet
                vec![
                    Item::new(ItemId::new(1432), 50),
                    Item::new(ItemId::new(1347), 1),
                ],
                Some(TileId::WORK_BENCH),
                RecipeCategory::Weapons,
            )
            .with_substitutes(ItemId::new(1432), vec![ItemId::new(515)])
            .with_substitutes(ItemId::new(1347), vec![ItemId::new(522)]),
        );
        // Luminite Arrows (3568 x333) & Luminite Bullets (3567 x333) at Ancient Manipulator
        for ammo_id in [3568, 3567] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(ammo_id), 333),
                vec![Item::new(ItemId::new(3467), 1)],
                manipulator,
                RecipeCategory::Weapons,
            ));
        }
        // Endless Quiver (3103) & Endless Musket Pouch (3104) at Crystal Ball (Tile 125)
        for (result_id, base_ammo) in [(3103, 40), (3104, 97)] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(result_id), 1),
                vec![Item::new(ItemId::new(base_ammo), 3996)],
                Some(CRYSTAL_BALL_TILE),
                RecipeCategory::Weapons,
            ));
        }

        // --- 8. UTILITY STATIONS, ARENA BUFF FURNITURE & BIOME TORCHES ---
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(966), 1), // Campfire
                vec![Item::new(ItemId::WOOD, 10), Item::new(ItemId::TORCH, 5)],
                None,
                RecipeCategory::Furniture,
            )
            .with_any_wood(),
        );
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1859), 1), // Heart Lantern
            vec![
                Item::new(ItemId::LIFE_CRYSTAL, 1),
                Item::new(ItemId::CHAIN, 4),
            ],
            None,
            RecipeCategory::Furniture,
        ));
        self.register(Recipe::with_category(
            Item::new(ItemId::new(1431), 1), // Star in a Bottle
            vec![
                Item::new(ItemId::BOTTLE, 1),
                Item::new(ItemId::FALLEN_STAR, 1),
            ],
            None,
            RecipeCategory::Furniture,
        ));
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(363), 1), // Sawmill
                vec![
                    Item::new(ItemId::WOOD, 10),
                    Item::new(ItemId::new(22), 2),
                    Item::new(ItemId::CHAIN, 1),
                ],
                Some(TileId::WORK_BENCH),
                RecipeCategory::Furniture,
            )
            .with_any_wood()
            .with_any_iron_bar(),
        );
        self.register(
            Recipe::with_category(
                Item::new(ItemId::new(2172), 1), // Heavy Work Bench
                vec![Item::new(ItemId::WOOD, 12), Item::new(ItemId::new(22), 8)],
                anvil,
                RecipeCategory::Furniture,
            )
            .with_any_wood()
            .with_any_iron_bar(),
        );
        self.register(Recipe::with_category(
            Item::new(ItemId::new(5296), 1), // Chlorophyte Extractinator
            vec![
                Item::new(ItemId::EXTRACTINATOR, 1),
                Item::new(ItemId::new(1006), 18),
            ],
            hm_anvil,
            RecipeCategory::Furniture,
        ));
        // Biome & Colored Torches (by hand)
        for (torch_id, count, mat_id) in [
            (974, 3, 664),    // Ice Torch
            (4383, 3, 169),   // Desert Torch
            (4385, 3, 61),    // Corrupt Torch
            (4386, 3, 836),   // Crimson Torch
            (4387, 3, 409),   // Hallowed Torch
            (4388, 3, 331),   // Jungle Torch
            (3004, 3, 154),   // Bone Torch
            (5293, 3, 183),   // Mushroom Torch
            (523, 33, 522),   // Cursed Torch
            (1333, 33, 1332), // Ichor Torch
            (427, 10, 177),   // Blue Torch (Sapphire)
            (428, 10, 178),   // Red Torch (Ruby)
            (429, 10, 179),   // Green Torch (Emerald)
            (430, 10, 181),   // Purple Torch (Amethyst)
            (431, 10, 182),   // White Torch (Diamond)
            (432, 10, 180),   // Yellow Torch (Topaz)
        ] {
            self.register(Recipe::with_category(
                Item::new(ItemId::new(torch_id), count),
                vec![
                    Item::new(ItemId::TORCH, count),
                    Item::new(ItemId::new(mat_id), 1),
                ],
                None,
                RecipeCategory::Misc,
            ));
        }

        self.register_full_catalog_recipes();
    }

    /// Appends canonical Terraria 1.4.5.0 recipes from
    /// [`crate::full_recipe_catalog::RECIPE_CATALOG`], skipping exact duplicates
    /// and stationless copies of recipes already registered with explicit station
    /// or ingredient-substitute rules.
    fn register_full_catalog_recipes(&mut self) {
        use crate::full_recipe_catalog::RECIPE_CATALOG;
        use std::collections::{HashMap, HashSet};

        type ExactKey = (i32, i32, Vec<(i32, i32)>, Option<u16>, u8);
        type StationlessKey = (i32, i32, Vec<(i32, i32)>, u8);

        let condition_bits = |water: bool, lava: bool, honey: bool, ecto: bool| -> u8 {
            u8::from(water) | (u8::from(lava) << 1) | (u8::from(honey) << 2) | (u8::from(ecto) << 3)
        };

        let handcrafted_count = self.recipes.len();
        let mut exact_keys: HashSet<ExactKey> = HashSet::with_capacity(handcrafted_count * 2);
        let mut stationless_keys: HashSet<StationlessKey> =
            HashSet::with_capacity(handcrafted_count * 2);
        let mut handcrafted_by_result: HashMap<i32, Vec<usize>> = HashMap::new();

        for (idx, existing) in self.recipes.iter().enumerate() {
            let mut ings: Vec<(i32, i32)> = existing
                .ingredients
                .iter()
                .map(|i| (i.id.0, i.stack))
                .collect();
            ings.sort_unstable();
            let cond = condition_bits(
                existing.require_water,
                existing.require_lava,
                existing.require_honey,
                existing.require_ecto_mist,
            );
            let station = existing.required_tile.map(|t| t.0);
            exact_keys.insert((
                existing.result.id.0,
                existing.result.stack,
                ings.clone(),
                station,
                cond,
            ));
            stationless_keys.insert((existing.result.id.0, existing.result.stack, ings, cond));
            if !existing.ingredient_substitutes.is_empty() {
                handcrafted_by_result
                    .entry(existing.result.id.0)
                    .or_default()
                    .push(idx);
            }
        }

        // Checks whether a catalog row's ingredients are already satisfied by an
        // existing hand-crafted recipe's `ingredient_substitutes` (e.g. Lead Ore
        // for Ironskin Potion or Blood Butcherer for Night's Edge).
        let covered_by_substitute_recipe = |recipes: &[Recipe],
                                            indices: &[usize],
                                            result_stack: i32,
                                            sorted_ings: &[(i32, i32)],
                                            required_tile: Option<TileId>,
                                            cond: u8|
         -> bool {
            indices.iter().any(|&idx| {
                let existing = &recipes[idx];
                if existing.result.stack != result_stack
                    || existing.ingredients.len() != sorted_ings.len()
                {
                    return false;
                }
                let existing_cond = condition_bits(
                    existing.require_water,
                    existing.require_lava,
                    existing.require_honey,
                    existing.require_ecto_mist,
                );
                if existing_cond != cond {
                    return false;
                }
                if required_tile.is_some() && existing.required_tile != required_tile {
                    return false;
                }
                let mut used = vec![false; existing.ingredients.len()];
                for &(cat_id, cat_count) in sorted_ings {
                    let matched =
                        existing
                            .ingredients
                            .iter()
                            .enumerate()
                            .position(|(slot, ing)| {
                                if used[slot] || ing.stack != cat_count {
                                    return false;
                                }
                                if ing.id.0 == cat_id {
                                    return true;
                                }
                                existing
                                    .ingredient_substitutes
                                    .iter()
                                    .find(|(primary, _)| *primary == ing.id)
                                    .is_some_and(|(_, alts)| alts.iter().any(|alt| alt.0 == cat_id))
                            });
                    match matched {
                        Some(slot) => used[slot] = true,
                        None => return false,
                    }
                }
                true
            })
        };

        for row in RECIPE_CATALOG {
            if row.result_stack == 0 || row.ingredients.is_empty() {
                continue;
            }
            let result_id = i32::from(row.result_id);
            let result_stack = row.result_stack;
            let required_tile =
                (row.required_tile >= 0).then_some(TileId(row.required_tile as u16));
            let mut sorted_ings: Vec<(i32, i32)> = row
                .ingredients
                .iter()
                .map(|&(id, count)| (i32::from(id), count))
                .collect();
            sorted_ings.sort_unstable();

            let cond = condition_bits(
                row.require_water(),
                row.require_lava(),
                row.require_honey(),
                row.require_ecto_mist(),
            );
            let exact_key = (
                result_id,
                result_stack,
                sorted_ings.clone(),
                required_tile.map(|t| t.0),
                cond,
            );
            if exact_keys.contains(&exact_key) {
                continue;
            }
            let stationless_key = (result_id, result_stack, sorted_ings.clone(), cond);
            if required_tile.is_none() && stationless_keys.contains(&stationless_key) {
                continue;
            }
            if let Some(indices) = handcrafted_by_result.get(&result_id) {
                if covered_by_substitute_recipe(
                    &self.recipes[..handcrafted_count],
                    indices,
                    result_stack,
                    &sorted_ings,
                    required_tile,
                    cond,
                ) {
                    continue;
                }
            }

            let ingredients: Vec<Item> = row
                .ingredients
                .iter()
                .map(|&(id, count)| Item::new(ItemId::new(i32::from(id)), count))
                .collect();

            let mut recipe = Recipe::with_category(
                Item::new(ItemId::new(result_id), result_stack),
                ingredients,
                required_tile,
                RecipeCategory::Misc,
            );
            if row.any_wood() {
                recipe = recipe.with_any_wood();
            }
            if row.any_iron_bar() {
                recipe = recipe.with_any_iron_bar();
            }
            if row.require_water() {
                recipe = recipe.with_water();
            }
            if row.require_lava() {
                recipe = recipe.with_lava();
            }
            if row.require_honey() {
                recipe = recipe.with_honey();
            }
            if row.require_ecto_mist() {
                recipe = recipe.with_ecto_mist();
            }

            exact_keys.insert(exact_key);
            if required_tile.is_none() {
                stationless_keys.insert(stationless_key);
            }
            self.register(recipe);
        }
    }

    /// Scans the tile grid within reaching distance around player center for crafting stations and liquids.
    pub fn detect_nearby_stations(world: &WorldMap, player_pos: WorldPos) -> Vec<TileId> {
        const PLAYER_HALF_WIDTH: f32 = 10.0;
        const PLAYER_HALF_HEIGHT: f32 = 21.0;

        let mut stations = Vec::new();
        let center_tx = ((player_pos.x() + PLAYER_HALF_WIDTH) / TILE_SIZE).floor() as i32;
        let center_ty = ((player_pos.y() + PLAYER_HALF_HEIGHT) / TILE_SIZE).floor() as i32;

        let mut push_unique = |id: TileId| {
            if !stations.contains(&id) {
                stations.push(id);
            }
        };

        for dy in -5..=5 {
            for dx in -5..=5 {
                let pos = TilePos::new(center_tx + dx, center_ty + dy);
                if let Some(tile) = world.get_tile(pos) {
                    if tile.is_active() && !tile.is_in_active() {
                        let tid = TileId::new(tile.tile_id);
                        push_unique(tid);
                        for &(higher, base) in crate::full_recipe_catalog::TILE_COUNTS_AS {
                            if crate::full_recipe_catalog::tile_counts_as(tile.tile_id, base)
                                && (tile.tile_id == higher
                                    || crate::full_recipe_catalog::tile_counts_as(
                                        tile.tile_id,
                                        higher,
                                    ))
                            {
                                push_unique(TileId::new(base));
                            }
                        }
                    }
                    let (liquid_kind, liquid_amount) = tile.liquid();
                    if liquid_amount > 0 {
                        match liquid_kind {
                            LiquidType::Water => push_unique(WATER_STATION_TILE),
                            LiquidType::Honey => push_unique(HONEY_STATION_TILE),
                            LiquidType::Lava => push_unique(LAVA_STATION_TILE),
                            _ => {}
                        }
                    }
                }
            }
        }
        stations
    }

    /// Crafts a recipe, deducting ingredients from the inventory and adding the result item.
    pub fn craft(
        &self,
        recipe: &Recipe,
        inventory: &mut Inventory,
        nearby_stations: &[TileId],
        max_stack: i32,
    ) -> bool {
        self.craft_in_environment(
            recipe,
            inventory,
            nearby_stations,
            CraftingEnvironment::default(),
            max_stack,
        )
    }

    pub fn craft_in_environment(
        &self,
        recipe: &Recipe,
        inventory: &mut Inventory,
        nearby_stations: &[TileId],
        environment: CraftingEnvironment,
        max_stack: i32,
    ) -> bool {
        if !recipe.matches_requirements(nearby_stations, environment) {
            return false;
        }

        if max_stack <= 0 || recipe.result.stack <= 0 {
            return false;
        }
        let Some(plan) = recipe.ingredient_plan(inventory) else {
            return false;
        };
        let mut crafted = inventory.clone();
        for ingredient in plan {
            if !crafted.consume_item(ingredient.id, ingredient.stack) {
                return false;
            }
        }
        if crafted.add_item(recipe.result, max_stack).is_some() {
            return false;
        }
        *inventory = crafted;
        true
    }

    /// Finds all recipes that can currently be crafted given an inventory and active nearby stations,
    /// optionally filtered by category.
    pub fn available_recipes_filtered(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
        category: Option<RecipeCategory>,
    ) -> Vec<&Recipe> {
        self.available_recipes_in_environment(
            inventory,
            nearby_stations,
            CraftingEnvironment::default(),
        )
        .into_iter()
        .filter(|r| category.is_none_or(|cat| r.category == cat))
        .collect()
    }

    pub fn available_recipes_in_environment(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
        environment: CraftingEnvironment,
    ) -> Vec<&Recipe> {
        self.recipes
            .iter()
            .filter(|r| {
                r.matches_requirements(nearby_stations, environment)
                    && r.ingredient_plan(inventory).is_some()
            })
            .collect()
    }

    /// Finds all recipes that can currently be crafted given an inventory and active nearby stations.
    pub fn available_recipes(
        &self,
        inventory: &Inventory,
        nearby_stations: &[TileId],
    ) -> Vec<&Recipe> {
        self.available_recipes_filtered(inventory, nearby_stations, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_candles_require_ecto_mist_workbench_and_one_whole_bar_type_atomically() {
        let registry = RecipeRegistry::new();
        let recipes: Vec<_> = registry
            .recipes
            .iter()
            .filter(|r| r.result.id == ItemId(5322))
            .collect();
        assert_eq!(recipes.len(), 2);
        for (recipe, bar) in recipes.into_iter().zip([57, 1257]) {
            let mut inventory = Inventory::new();
            inventory.add_item(Item::new(ItemId(bar), 3), 9999);
            inventory.add_item(Item::new(ItemId::TORCH, 1), 9999);
            let before = inventory.slots;
            assert!(!registry.craft(recipe, &mut inventory, &[TileId(18)], 9999));
            assert_eq!(inventory.slots, before);
            let environment = CraftingEnvironment { ecto_mist: true };
            assert!(!registry.craft_in_environment(recipe, &mut inventory, &[], environment, 9999));
            assert_eq!(inventory.slots, before);
            assert!(registry
                .available_recipes(&inventory, &[TileId(18)])
                .iter()
                .all(|r| r.result.id != ItemId(5322)));
            assert!(registry
                .available_recipes_in_environment(&inventory, &[TileId(18)], environment)
                .iter()
                .any(|r| r.result.id == ItemId(5322)));
            assert!(registry.craft_in_environment(
                recipe,
                &mut inventory,
                &[TileId(18)],
                environment,
                9999
            ));
            assert_eq!(inventory.count_item(ItemId(5322)), 1);
            assert_eq!(inventory.count_item(ItemId(bar)), 0);
            assert_eq!(inventory.count_item(ItemId::TORCH), 0);

            inventory = Inventory::new();
            inventory.add_item(Item::new(ItemId(57), 2), 9999);
            inventory.add_item(Item::new(ItemId(1257), 1), 9999);
            inventory.add_item(Item::new(ItemId::TORCH, 1), 9999);
            let before = inventory.slots;
            assert!(!registry.craft_in_environment(
                recipe,
                &mut inventory,
                &[TileId(18)],
                environment,
                9999
            ));
            assert_eq!(inventory.slots, before);

            inventory.slots.fill(Item::new(ItemId::STONE_BLOCK, 9999));
            inventory.slots[0] = Item::new(ItemId(bar), 4);
            inventory.slots[1] = Item::new(ItemId::TORCH, 2);
            let before = inventory.slots;
            assert!(!registry.craft_in_environment(
                recipe,
                &mut inventory,
                &[TileId(18)],
                environment,
                9999
            ));
            assert_eq!(inventory.slots, before);
        }
    }

    #[test]
    fn any_wood_furnaces_consume_mixed_stacks_and_reject_insufficient_or_unrelated_wood() {
        let registry = RecipeRegistry::new();
        let furnace = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId(33))
            .unwrap();
        for woods in [
            vec![(9, 4)],
            vec![(619, 4)],
            vec![(620, 4)],
            vec![(621, 4)],
            vec![(911, 4)],
            vec![(1729, 4)],
            vec![(2503, 4)],
            vec![(2504, 4)],
            vec![(5215, 4)],
            vec![(619, 1), (911, 2), (5215, 1)],
        ] {
            let mut inventory = Inventory::new();
            inventory.add_item(Item::new(ItemId(61), 20), 9999);
            inventory.add_item(Item::new(ItemId::TORCH, 3), 9999);
            for (id, count) in &woods {
                inventory.add_item(Item::new(ItemId(*id), *count), 9999);
            }
            assert!(registry.craft(furnace, &mut inventory, &[TileId(18)], 9999));
            assert_eq!(inventory.count_item(ItemId(33)), 1);
            for (id, _) in woods {
                assert_eq!(inventory.count_item(ItemId(id)), 0);
            }
            assert_eq!(inventory.count_item(ItemId(61)), 0);
            assert_eq!(inventory.count_item(ItemId::TORCH), 0);
        }
        for woods in [vec![(619, 1), (911, 2)], vec![(2260, 4)], vec![(4564, 4)]] {
            let mut inventory = Inventory::new();
            inventory.add_item(Item::new(ItemId(836), 20), 9999);
            inventory.add_item(Item::new(ItemId::TORCH, 3), 9999);
            for (id, count) in &woods {
                inventory.add_item(Item::new(ItemId(*id), *count), 9999);
            }
            assert!(!registry.craft(furnace, &mut inventory, &[TileId(18)], 9999));
            assert_eq!(inventory.count_item(ItemId(33)), 0);
            assert_eq!(inventory.count_item(ItemId(836)), 20);
            assert_eq!(inventory.count_item(ItemId::TORCH), 3);
            for (id, count) in woods {
                assert_eq!(inventory.count_item(ItemId(id)), count);
            }
        }
    }

    #[test]
    fn arrow_group_accepts_ebonwood_but_a_wooden_bow_still_requires_regular_wood() {
        let registry = RecipeRegistry::new();
        let mut inventory = Inventory::new();
        inventory.add_item(Item::new(ItemId(619), 10), 9999);
        inventory.add_item(Item::new(ItemId::STONE_BLOCK, 1), 9999);
        let arrow = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId(40))
            .unwrap();
        let bow = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId(39))
            .unwrap();
        assert!(!registry.craft(bow, &mut inventory, &[TileId(18)], 1));
        assert!(registry.craft(arrow, &mut inventory, &[TileId(18)], 9999));
        assert_eq!(inventory.count_item(ItemId(619)), 9);
        assert_eq!(inventory.count_item(ItemId(40)), 25);
    }

    #[test]
    fn furnace_accepts_single_or_mixed_stone_variants_without_double_spending_groups() {
        let registry = RecipeRegistry::new();
        let recipe = registry
            .recipes
            .iter()
            .find(|r| r.result.id.0 == 33)
            .unwrap();
        for stones in [
            vec![(3, 20)],
            vec![(61, 20)],
            vec![(836, 20)],
            vec![(409, 20)],
            vec![(3, 5), (61, 7), (836, 8)],
        ] {
            let mut inventory = Inventory::new();
            for (id, count) in &stones {
                inventory.add_item(Item::new(ItemId(*id), *count), 9999);
            }
            inventory.add_item(Item::new(ItemId::WOOD, 4), 9999);
            inventory.add_item(Item::new(ItemId::TORCH, 3), 9999);
            assert!(!registry.craft(recipe, &mut inventory, &[], 9999));
            assert!(registry
                .available_recipes(&inventory, &[TileId(18)])
                .iter()
                .any(|r| r.result.id.0 == 33));
            assert!(registry.craft(recipe, &mut inventory, &[TileId(18)], 9999));
            assert_eq!(inventory.count_item(ItemId(33)), 1);
            for (id, _) in stones {
                assert_eq!(inventory.count_item(ItemId(id)), 0);
            }
            assert_eq!(inventory.count_item(ItemId::WOOD), 0);
            assert_eq!(inventory.count_item(ItemId::TORCH), 0);
        }
        let mut inventory = Inventory::new();
        inventory.add_item(Item::new(ItemId(61), 20), 9999);
        let overlap = Recipe::new(
            Item::new(ItemId(33), 1),
            vec![Item::new(ItemId(3), 10), Item::new(ItemId(61), 15)],
            None,
        )
        .with_substitutes(ItemId(3), vec![ItemId(61), ItemId(61)]);
        assert!(overlap.ingredient_plan(&inventory).is_none());
        assert!(!registry.craft(&overlap, &mut inventory, &[], 9999));
        assert_eq!(inventory.count_item(ItemId(61)), 20);
    }

    #[test]
    fn target_version_unholy_arrow_recipes_consume_inventory_material_and_ammo_slots() {
        let registry = RecipeRegistry::new();
        for (material, quantity) in [(69, 5), (1330, 10)] {
            let mut inventory = Inventory::new();
            inventory.ammo[0] = Item::new(ItemId(40), quantity);
            inventory.slots[0] = Item::new(ItemId(material), 1);
            let recipe = registry
                .available_recipes(&inventory, &[TileId(16)])
                .into_iter()
                .find(|r| r.result.id == ItemId::UNHOLY_ARROW)
                .unwrap();
            assert_eq!(recipe.result.stack, quantity);
            assert!(!registry.craft(recipe, &mut inventory, &[], 9999));
            assert!(registry.craft(recipe, &mut inventory, &[TileId(16)], 9999));
            assert_eq!(inventory.count_item(ItemId(40)), 0);
            assert_eq!(inventory.count_item(ItemId(material)), 0);
            assert_eq!(inventory.count_item(ItemId::UNHOLY_ARROW), quantity);
        }
    }

    #[test]
    fn a_full_output_inventory_never_consumes_any_crafting_ingredient() {
        let registry = RecipeRegistry::new();
        let recipe = registry
            .recipes
            .iter()
            .find(|r| r.result.id.0 == 33)
            .unwrap();
        let mut inventory = Inventory::new();
        inventory.slots.fill(Item::new(ItemId::DIRT_BLOCK, 9999));
        inventory.slots[0] = Item::new(ItemId::STONE_BLOCK, 100);
        inventory.slots[1] = Item::new(ItemId::WOOD, 100);
        inventory.slots[2] = Item::new(ItemId::TORCH, 100);
        let before = inventory.slots;
        assert!(!registry.craft(recipe, &mut inventory, &[TileId(18)], 9999));
        assert_eq!(inventory.slots, before);
    }

    #[test]
    fn evil_boss_materials_craft_the_complete_armor_set_and_progression_pickaxe() {
        for (bar, material, pickaxe, armor) in [
            (
                ItemId(57),
                ItemId::SHADOW_SCALE,
                ItemId::NIGHTMARE_PICKAXE,
                [
                    ItemId::SHADOW_HELMET,
                    ItemId::SHADOW_SCALEMAIL,
                    ItemId::SHADOW_GREAVES,
                ],
            ),
            (
                ItemId(1257),
                ItemId::TISSUE_SAMPLE,
                ItemId::DEATHBRINGER_PICKAXE,
                [
                    ItemId::CRIMSON_HELMET,
                    ItemId::CRIMSON_SCALEMAIL,
                    ItemId::CRIMSON_GREAVES,
                ],
            ),
        ] {
            let recipes = RecipeRegistry::new();
            let mut inventory = Inventory::new();
            inventory.add_item(Item::new(bar, 72), 9999);
            inventory.add_item(Item::new(material, 51), 9999);
            let tool = recipes
                .recipes
                .iter()
                .find(|r| r.result.id == pickaxe)
                .unwrap();
            assert!(!recipes.craft(tool, &mut inventory, &[], 9999));
            assert_eq!(inventory.count_item(bar), 72);
            for id in std::iter::once(pickaxe).chain(armor) {
                let recipe = recipes.recipes.iter().find(|r| r.result.id == id).unwrap();
                assert!(recipes.craft(recipe, &mut inventory, &[TileId(16)], 9999));
                assert_eq!(inventory.count_item(id), 1);
            }
            assert_eq!(inventory.count_item(bar), 0);
            assert_eq!(inventory.count_item(material), 0);
            assert!(
                terraria_items::prelude::ItemRegistry::new()
                    .get(pickaxe)
                    .unwrap()
                    .pickaxe_power
                    >= 65
            );
        }
    }

    #[test]
    fn evil_and_meteor_ores_smelting_requires_furnace() {
        let recipes = RecipeRegistry::new();
        for (ore, bar) in [(56, 57), (116, 117), (880, 1257)] {
            let recipe = recipes
                .recipes
                .iter()
                .find(|r| r.result.id == ItemId(bar))
                .unwrap();
            let mut inventory = Inventory::new();
            inventory.add_item(Item::new(ItemId(ore), 3), 9999);
            assert!(!recipes.craft(recipe, &mut inventory, &[], 9999));
            assert_eq!(inventory.count_item(ItemId(ore)), 3);
            assert!(recipes.craft(recipe, &mut inventory, &[TileId(17)], 9999));
            assert_eq!(inventory.count_item(ItemId(ore)), 0);
            assert_eq!(inventory.count_item(ItemId(bar)), 1);
        }
    }

    #[test]
    fn test_craft_torch_and_workbench() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();

        // Give player 20 Wood and 5 Gel
        inv.add_item(Item::new(ItemId::WOOD, 20), 9999);
        inv.add_item(Item::new(ItemId::new(23), 5), 9999);

        // Check available recipes by hand
        let available = registry.available_recipes(&inv, &[]);
        assert!(
            available.len() >= 3,
            "Expected at least Workbench, Torch, and Platforms"
        );

        // Find and craft Work Bench
        let wb_recipe = available
            .iter()
            .find(|r| r.result.id == ItemId::new(36))
            .unwrap();
        let success = registry.craft(wb_recipe, &mut inv, &[], 99);
        assert!(success);
        assert!(inv.has_item(ItemId::new(36), 1));
        assert!(inv.has_item(ItemId::WOOD, 10)); // 10 wood remaining

        // Door requires Work Bench tile 18: should fail without station
        let door_recipe = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::new(25))
            .unwrap();
        let fail_without_station = registry.craft(door_recipe, &mut inv, &[], 99);
        assert!(
            !fail_without_station,
            "Door crafting must fail without Work Bench station"
        );

        // Door crafting succeeds with Work Bench station (Tile 18)
        let success_with_station = registry.craft(door_recipe, &mut inv, &[TileId::new(18)], 99);
        assert!(
            success_with_station,
            "Door crafting must succeed with Work Bench station"
        );
        assert!(inv.has_item(ItemId::new(25), 1));
        assert!(inv.has_item(ItemId::WOOD, 4)); // 10 - 6 = 4 wood remaining
    }

    #[test]
    fn test_craft_bow_arrows_and_station_detection() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();
        let world = WorldMap::new(20, 20);

        // Place a Work Bench (Tile ID 18) at (10, 10)
        let mut wb_tile = terraria_world::tile::Tile::EMPTY;
        wb_tile.set_active(true);
        wb_tile.set_type(TileId(18));
        world.set_tile(TilePos::new(10, 10), wb_tile);

        // Player is nearby at (10 * 16, 10 * 16)
        let player_p = WorldPos::new(10.0 * TILE_SIZE, 10.0 * TILE_SIZE);
        let stations = RecipeRegistry::detect_nearby_stations(&world, player_p);
        assert!(
            stations.contains(&TileId::new(18)),
            "Must detect Work Bench station"
        );

        // Give player 20 Wood and 5 Stone
        inv.add_item(Item::new(ItemId::WOOD, 20), 9999);
        inv.add_item(Item::new(ItemId::STONE_BLOCK, 5), 9999);

        // Filter by Weapons category
        let weapon_recipes =
            registry.available_recipes_filtered(&inv, &stations, Some(RecipeCategory::Weapons));
        assert!(
            weapon_recipes.iter().any(|r| r.result.id.0 == 39),
            "Wooden Bow recipe must be available"
        );
        assert!(
            weapon_recipes.iter().any(|r| r.result.id.0 == 40),
            "Wooden Arrows recipe must be available"
        );

        // Craft Wooden Bow
        let bow_recipe = weapon_recipes.iter().find(|r| r.result.id.0 == 39).unwrap();
        let success = registry.craft(bow_recipe, &mut inv, &stations, 99);
        assert!(success);
        assert!(inv.has_item(ItemId::new(39), 1));
        assert_eq!(inv.count_item(ItemId::WOOD), 10);

        // Craft Wooden Arrows (1 Wood + 1 Stone -> 25 Arrows)
        let arrow_recipe = weapon_recipes.iter().find(|r| r.result.id.0 == 40).unwrap();
        let success_arrows = registry.craft(arrow_recipe, &mut inv, &stations, 999);
        assert!(success_arrows);
        assert!(inv.has_item(ItemId::new(40), 25));
        assert_eq!(inv.count_item(ItemId::WOOD), 9);
        assert_eq!(inv.count_item(ItemId::STONE_BLOCK), 4);
    }

    #[test]
    fn test_craft_chain_and_grappling_hook() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();
        let stations = vec![TileId::new(16)]; // Iron Anvil

        // Give player 1 Iron Bar (Item 22)
        inv.add_item(Item::new(ItemId::new(22), 1), 9999);

        // Craft 10 Chains
        let chain_recipe = registry
            .available_recipes(&inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::CHAIN)
            .expect("Chain recipe must be available at Anvil");
        let ok = registry.craft(chain_recipe, &mut inv, &stations, 9999);
        assert!(ok);
        assert_eq!(inv.count_item(ItemId::CHAIN), 10);
        assert_eq!(inv.count_item(ItemId::new(22)), 0);

        // Add 1 Hook (Item 118)
        inv.add_item(Item::new(ItemId::HOOK, 1), 99);

        // Craft Grappling Hook
        let hook_recipe = registry
            .available_recipes(&inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::GRAPPLING_HOOK)
            .expect("Grappling Hook recipe must be available at Anvil");
        let ok_hook = registry.craft(hook_recipe, &mut inv, &stations, 1);
        assert!(ok_hook);
        assert_eq!(inv.count_item(ItemId::GRAPPLING_HOOK), 1);
        assert_eq!(inv.count_item(ItemId::CHAIN), 7); // 10 - 3 = 7
        assert_eq!(inv.count_item(ItemId::HOOK), 0);
    }

    #[test]
    fn test_craft_mana_crystal_and_magic_gear() {
        let registry = RecipeRegistry::new();
        let mut inv = Inventory::new();

        // 1. Craft Mana Crystal (3 Fallen Stars by hand)
        inv.add_item(Item::new(ItemId::FALLEN_STAR, 5), 999);
        let crystal_recipe = registry
            .available_recipes(&inv, &[])
            .into_iter()
            .find(|r| r.result.id == ItemId::MANA_CRYSTAL)
            .expect("Mana Crystal recipe must be available by hand");
        let ok = registry.craft(crystal_recipe, &mut inv, &[], 99);
        assert!(ok);
        assert_eq!(inv.count_item(ItemId::MANA_CRYSTAL), 1);
        assert_eq!(inv.count_item(ItemId::FALLEN_STAR), 2); // 5 - 3 = 2

        // 2. Craft Space Gun (20 Meteorite Bars at Anvil; no Fallen Stars)
        let stations = vec![TileId::new(16)];
        inv.add_item(Item::new(ItemId::new(117), 20), 999);
        let space_gun_recipe = registry
            .available_recipes(&inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::SPACE_GUN)
            .expect("Space Gun recipe must be available at Anvil");
        let ok_sg = registry.craft(space_gun_recipe, &mut inv, &stations, 1);
        assert!(ok_sg);
        assert_eq!(inv.count_item(ItemId::SPACE_GUN), 1);
        assert_eq!(inv.count_item(ItemId::new(117)), 0);
        assert_eq!(inv.count_item(ItemId::FALLEN_STAR), 2);
    }

    #[test]
    fn suspicious_eye_requires_altar_powders_require_bottle_and_bottle_from_glass() {
        let registry = RecipeRegistry::new();

        // Suspicious Looking Eye: Altar (26), NOT Work Bench (18)
        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::new(38), 6), 9999);
        assert!(registry
            .available_recipes(&inv, &[TileId::WORK_BENCH])
            .iter()
            .all(|r| r.result.id != ItemId::SUSPICIOUS_LOOKING_EYE));
        let eye = registry
            .available_recipes(&inv, &[TileId::new(26)])
            .into_iter()
            .find(|r| r.result.id == ItemId::SUSPICIOUS_LOOKING_EYE)
            .expect("Suspicious Looking Eye must require Demon/Crimson Altar");
        assert!(registry.craft(eye, &mut inv, &[TileId::new(26)], 20));
        assert_eq!(inv.count_item(ItemId::SUSPICIOUS_LOOKING_EYE), 1);
        assert_eq!(inv.count_item(ItemId::new(38)), 0);

        // Glass (170) -> 2 Bottles (31) at Furnace (17)
        let mut glass_inv = Inventory::new();
        glass_inv.add_item(Item::new(ItemId::new(170), 1), 9999);
        assert!(registry
            .available_recipes(&glass_inv, &[TileId::WORK_BENCH])
            .iter()
            .all(|r| r.result.id != ItemId::new(31)));
        let bottle = registry
            .available_recipes(&glass_inv, &[TileId::new(17)])
            .into_iter()
            .find(|r| r.result.id == ItemId::new(31))
            .expect("Bottle recipe must be available at Furnace");
        assert!(registry.craft(bottle, &mut glass_inv, &[TileId::new(17)], 9999));
        assert_eq!(glass_inv.count_item(ItemId::new(31)), 2);

        // Vile / Vicious Powders (1 mushroom -> 5 powder) at Placed Bottle (13)
        for (mushroom, powder) in [(60, 67), (2887, 2886)] {
            let mut pinv = Inventory::new();
            pinv.add_item(Item::new(ItemId::new(mushroom), 1), 9999);
            assert!(registry
                .available_recipes(&pinv, &[TileId::WORK_BENCH])
                .iter()
                .all(|r| r.result.id != ItemId::new(powder)));
            let recipe = registry
                .available_recipes(&pinv, &[TileId::new(13)])
                .into_iter()
                .find(|r| r.result.id == ItemId::new(powder))
                .expect("Powder recipe must require Placed Bottle (Tile 13)");
            assert!(registry.craft(recipe, &mut pinv, &[TileId::new(13)], 9999));
            assert_eq!(pinv.count_item(ItemId::new(powder)), 5);
            assert_eq!(pinv.count_item(ItemId::new(mushroom)), 0);
        }
    }

    #[test]
    fn gem_staffs_use_1450_bars_and_gems_at_anvil() {
        let registry = RecipeRegistry::new();
        let anvil = [TileId::new(16)];

        for (staff, bar, gem) in [
            (ItemId::new(741), 21, 177), // Sapphire Staff: 10 Silver Bar (21) + 8 Sapphire (177)
            (ItemId::EMERALD_STAFF, 705, 179),
            (ItemId::RUBY_STAFF, 19, 178), // Ruby Staff: 10 Gold Bar (19) + 8 Ruby (178)
            (ItemId::DIAMOND_STAFF, 706, 182),
        ] {
            let wrong_bar = if bar == 19 { 21 } else { 19 };
            let mut wrong_inv = Inventory::new();
            wrong_inv.add_item(Item::new(ItemId::new(wrong_bar), 10), 9999);
            wrong_inv.add_item(Item::new(ItemId::new(gem), 8), 9999);
            assert!(registry
                .available_recipes(&wrong_inv, &anvil)
                .iter()
                .all(|r| r.result.id != staff));

            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(bar), 10), 9999);
            inv.add_item(Item::new(ItemId::new(gem), 8), 9999);
            let recipe = registry
                .available_recipes(&inv, &anvil)
                .into_iter()
                .find(|r| r.result.id == staff)
                .expect("Gem staff must be available with 10 bars and 8 gems at Anvil");
            assert!(registry.craft(recipe, &mut inv, &anvil, 1));
            assert_eq!(inv.count_item(staff), 1);
            assert_eq!(inv.count_item(ItemId::new(bar)), 0);
            assert_eq!(inv.count_item(ItemId::new(gem)), 0);
        }
    }

    #[test]
    fn any_wood_any_iron_bar_and_any_stone_groups_cover_assigned_recipes() {
        let registry = RecipeRegistry::new();

        // Any Wood recipes using Ebonwood (619) / Shadewood (911)
        for (result, station, extra) in [
            (ItemId::new(36), None, None),                           // Work Bench
            (ItemId::TORCH, None, Some((ItemId::new(23), 1))),       // Torch
            (ItemId::new(94), None, None),                           // Wood Platform
            (ItemId::WOODEN_HAMMER, Some(TileId::WORK_BENCH), None), // Wooden Hammer
            (
                ItemId::CHEST,
                Some(TileId::WORK_BENCH),
                Some((ItemId::new(704), 2)),
            ), // Chest w/ Lead Bar
            (
                ItemId::COPPER_PICKAXE,
                Some(TileId::new(16)),
                Some((ItemId::new(20), 12)),
            ),
            (
                ItemId::COPPER_AXE,
                Some(TileId::new(16)),
                Some((ItemId::new(20), 9)),
            ),
        ] {
            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(619), 5), 9999);
            inv.add_item(Item::new(ItemId::new(911), 5), 9999);
            if let Some((extra_id, extra_count)) = extra {
                inv.add_item(Item::new(extra_id, extra_count), 9999);
            }
            let stations: Vec<_> = station.into_iter().collect();
            let recipe = registry
                .available_recipes(&inv, &stations)
                .into_iter()
                .find(|r| r.result.id == result)
                .expect("Any Wood recipe must accept Ebonwood/Shadewood");
            assert!(registry.craft(recipe, &mut inv, &stations, 9999));
            assert!(inv.count_item(result) >= 1);
        }

        // Any Iron Bar (Lead Bar 704) for Iron Anvil (35), Chest (48), Chain (85)
        for (result, station, bars, needs_wood) in [
            (ItemId::IRON_ANVIL, TileId::WORK_BENCH, 5, false),
            (ItemId::CHEST, TileId::WORK_BENCH, 2, true),
            (ItemId::CHAIN, TileId::new(16), 1, false),
        ] {
            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(704), bars), 9999);
            if needs_wood {
                inv.add_item(Item::new(ItemId::WOOD, 8), 9999);
            }
            let recipe = registry
                .available_recipes(&inv, &[station])
                .into_iter()
                .find(|r| r.result.id == result)
                .expect("Any Iron Bar recipe must accept Lead Bar (704)");
            assert!(registry.craft(recipe, &mut inv, &[station], 9999));
            assert_eq!(inv.count_item(ItemId::new(704)), 0);
        }

        // Any Stone on Stone Wall (26) using Crimstone (836)
        let mut wall_inv = Inventory::new();
        wall_inv.add_item(Item::new(ItemId::new(836), 1), 9999);
        let wall = registry
            .available_recipes(&wall_inv, &[TileId::WORK_BENCH])
            .into_iter()
            .find(|r| r.result.id == ItemId::new(26))
            .expect("Stone Wall must accept Any Stone");
        assert!(registry.craft(wall, &mut wall_inv, &[TileId::WORK_BENCH], 9999));
        assert_eq!(wall_inv.count_item(ItemId::new(26)), 4);
    }

    #[test]
    fn station_detection_uses_player_center_ignores_actuated_tiles_and_detects_liquids() {
        let world = WorldMap::new(40, 40);

        // Player top-left at (15.0 * 16, 15.0 * 16) -> center at (15*16+10, 15*16+21) -> tile (15, 16).
        let player_pos = WorldPos::new(15.0 * TILE_SIZE, 15.0 * TILE_SIZE);

        // Placed Bottle (13) at (15, 21) is dy=+5 from center (15, 16) -> reachable;
        // if sampled from top-left (15, 15), dy=+6 would miss it.
        let mut bottle = terraria_world::tile::Tile::EMPTY;
        bottle.set_active(true);
        bottle.set_type(TileId::new(13));
        world.set_tile(TilePos::new(15, 21), bottle);

        // Actuated Altar (26) must be ignored.
        let mut actuated_altar = terraria_world::tile::Tile::EMPTY;
        actuated_altar.set_active(true);
        actuated_altar.set_in_active(true);
        actuated_altar.set_type(TileId::new(26));
        world.set_tile(TilePos::new(16, 16), actuated_altar);

        // Active Altar (26) at (17, 16) is detected.
        let mut active_altar = terraria_world::tile::Tile::EMPTY;
        active_altar.set_active(true);
        active_altar.set_type(TileId::new(26));
        world.set_tile(TilePos::new(17, 16), active_altar);

        // Water & Honey tiles near player center.
        let mut water = terraria_world::tile::Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(14, 16), water);

        let mut honey = terraria_world::tile::Tile::EMPTY;
        honey.set_liquid(LiquidType::Honey, 128);
        world.set_tile(TilePos::new(14, 17), honey);

        let stations = RecipeRegistry::detect_nearby_stations(&world, player_pos);
        assert!(stations.contains(&TileId::new(13)));
        assert!(stations.contains(&TileId::new(26)));
        assert!(stations.contains(&WATER_STATION_TILE));
        assert!(stations.contains(&HONEY_STATION_TILE));
        assert!(!stations.contains(&LAVA_STATION_TILE));

        // Remove active altar -> only actuated altar remains, which must NOT count.
        world.set_tile(TilePos::new(17, 16), terraria_world::tile::Tile::EMPTY);
        let stations_no_active = RecipeRegistry::detect_nearby_stations(&world, player_pos);
        assert!(!stations_no_active.contains(&TileId::new(26)));

        // Verify liquid recipe gating for Bottled Water (126), Bottled Honey (1134), and Lava gate.
        let registry = RecipeRegistry::new();
        let mut b_inv = Inventory::new();
        b_inv.add_item(Item::new(ItemId::new(31), 2), 9999);
        assert!(registry
            .available_recipes(&b_inv, &[])
            .iter()
            .all(|r| r.result.id != ItemId::new(126) && r.result.id != ItemId::new(1134)));
        let water_recipe = registry
            .available_recipes(&b_inv, &stations_no_active)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(126))
            .expect("Bottled Water must unlock when water is nearby");
        assert!(registry.craft(water_recipe, &mut b_inv, &stations_no_active, 9999));
        let honey_recipe = registry
            .available_recipes(&b_inv, &stations_no_active)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(1134))
            .expect("Bottled Honey must unlock when honey is nearby");
        assert!(registry.craft(honey_recipe, &mut b_inv, &stations_no_active, 9999));
        assert_eq!(b_inv.count_item(ItemId::new(126)), 1);
        assert_eq!(b_inv.count_item(ItemId::new(1134)), 1);

        let lava_only = Recipe::new(
            Item::new(ItemId::STONE_BLOCK, 1),
            vec![Item::new(ItemId::DIRT_BLOCK, 1)],
            None,
        )
        .with_lava();
        let mut l_inv = Inventory::new();
        l_inv.add_item(Item::new(ItemId::DIRT_BLOCK, 1), 9999);
        assert!(!registry.craft(&lava_only, &mut l_inv, &stations_no_active, 9999));
        assert!(registry.craft(&lava_only, &mut l_inv, &[LAVA_STATION_TILE], 9999));
    }

    #[test]
    fn m10_evil_wood_evil_bar_and_meteorite_recipes_craft_at_correct_stations() {
        let registry = RecipeRegistry::new();

        // Evil Wood Platform (hand) + Sword/Hammer/Armor (Work Bench)
        for (wood, platform, sword, hammer, helm) in
            [(619, 631, 653, 654, 730), (911, 913, 921, 922, 924)]
        {
            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(wood), 36), 9999);
            let p_recipe = registry
                .available_recipes(&inv, &[])
                .into_iter()
                .find(|r| r.result.id == ItemId::new(platform))
                .unwrap();
            assert!(registry.craft(p_recipe, &mut inv, &[], 9999));
            assert_eq!(inv.count_item(ItemId::new(platform)), 2);

            for gear in [sword, hammer, helm] {
                let r = registry
                    .available_recipes(&inv, &[TileId::WORK_BENCH])
                    .into_iter()
                    .find(|r| r.result.id == ItemId::new(gear))
                    .unwrap();
                assert!(registry.craft(r, &mut inv, &[TileId::WORK_BENCH], 1));
                assert_eq!(inv.count_item(ItemId::new(gear)), 1);
            }
            assert_eq!(inv.count_item(ItemId::new(wood)), 0);
        }

        // Evil Bar weapons & Meteorite recipes at Anvil (16)
        let anvil = [TileId::new(16)];
        let mut m_inv = Inventory::new();
        m_inv.add_item(Item::new(ItemId::new(57), 20), 9999); // Demonite Bar
        m_inv.add_item(Item::new(ItemId::SHADOW_SCALE, 5), 9999);
        m_inv.add_item(Item::new(ItemId::new(117), 41), 9999); // Meteorite Bar
        m_inv.add_item(Item::new(ItemId::MUSKET_BALL, 70), 9999);
        m_inv.add_item(Item::new(ItemId::new(177), 10), 9999); // Sapphire

        for item_id in [46, 104, 204, 234, 198] {
            let r = registry
                .available_recipes(&m_inv, &anvil)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(item_id))
                .expect("M10 bar/meteorite recipe must be craftable at Anvil");
            assert!(registry.craft(r, &mut m_inv, &anvil, 9999));
        }
        assert_eq!(m_inv.count_item(ItemId::new(234)), 70);
        assert_eq!(m_inv.count_item(ItemId::new(198)), 1);
    }

    #[test]
    fn m11_jungle_gear_crafts_at_anvil_and_amazon_matches_3282() {
        let registry = RecipeRegistry::new();
        let anvil = [TileId::new(16)];

        // Verify Amazon result ID is 3282 and not Rally (3285)
        let amazon_recipe = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::AMAZON)
            .expect("Amazon recipe must exist");
        assert_eq!(amazon_recipe.result.id, ItemId::new(3282));
        assert_ne!(amazon_recipe.result.id, ItemId::RALLY);
        assert_eq!(amazon_recipe.required_tile, Some(TileId::new(16)));

        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::new(620), 200), 9999); // Rich Mahogany
        inv.add_item(Item::new(ItemId::new(331), 200), 9999); // Jungle Spores
        inv.add_item(Item::new(ItemId::STINGER, 200), 9999); // Stinger
        inv.add_item(Item::new(ItemId::VINE, 200), 9999); // Vine

        // Without Anvil, none of the 8 recipes can craft
        for item_id in [
            ItemId::AMAZON,
            ItemId::JUNGLE_HAT,
            ItemId::JUNGLE_SHIRT,
            ItemId::JUNGLE_PANTS,
            ItemId::THORN_CHAKRAM,
            ItemId::BLADE_OF_GRASS,
            ItemId::SNAPTHORN,
            ItemId::IVY_WHIP,
        ] {
            let r = registry
                .recipes
                .iter()
                .find(|rec| rec.result.id == item_id)
                .expect("Jungle recipe must be registered");
            assert!(!registry.craft(r, &mut inv, &[], 1));
        }

        // With Anvil, all 8 craft cleanly
        for item_id in [
            ItemId::AMAZON,
            ItemId::JUNGLE_HAT,
            ItemId::JUNGLE_SHIRT,
            ItemId::JUNGLE_PANTS,
            ItemId::THORN_CHAKRAM,
            ItemId::BLADE_OF_GRASS,
            ItemId::SNAPTHORN,
            ItemId::IVY_WHIP,
        ] {
            let r = registry
                .available_recipes(&inv, &anvil)
                .into_iter()
                .find(|rec| rec.result.id == item_id)
                .expect("Recipe must be available at Anvil with full ingredients");
            assert!(registry.craft(r, &mut inv, &anvil, 1));
            assert_eq!(inv.count_item(item_id), 1);
        }
    }

    #[test]
    fn m11_boss_summons_and_goblin_standard_station_and_material_rules() {
        let registry = RecipeRegistry::new();
        let altar = [TileId::new(26)];
        let loom = [TileId::LOOM];

        // Slime Crown: accepts Gold Crown or Platinum Crown at Altar (26)
        let slime_crown_recipes: Vec<_> = registry
            .recipes
            .iter()
            .filter(|r| r.result.id == ItemId::SLIME_CROWN)
            .collect();
        assert_eq!(slime_crown_recipes.len(), 2);
        for crown_id in [ItemId::GOLD_CROWN, ItemId::PLATINUM_CROWN] {
            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(23), 20), 9999);
            inv.add_item(Item::new(crown_id, 1), 9999);
            let r = registry
                .available_recipes(&inv, &altar)
                .into_iter()
                .find(|rec| rec.result.id == ItemId::SLIME_CROWN)
                .expect("Slime Crown should be craftable with 20 Gel + Crown at Altar");
            assert!(!registry.craft(r, &mut inv, &[], 1)); // Fails without Altar
            assert!(registry.craft(r, &mut inv, &altar, 1));
            assert_eq!(inv.count_item(ItemId::SLIME_CROWN), 1);
            assert_eq!(inv.count_item(crown_id), 0);
            assert_eq!(inv.count_item(ItemId::new(23)), 0);
        }

        // Abeemination: crafts By Hand (no station needed)
        let mut ab_inv = Inventory::new();
        ab_inv.add_item(Item::new(ItemId::HONEY_BLOCK, 5), 9999);
        ab_inv.add_item(Item::new(ItemId::HIVE_BLOCK, 5), 9999);
        ab_inv.add_item(Item::new(ItemId::STINGER, 1), 9999);
        ab_inv.add_item(Item::new(ItemId::BOTTLED_HONEY, 1), 9999);
        let ab_recipe = registry
            .available_recipes(&ab_inv, &[])
            .into_iter()
            .find(|rec| rec.result.id == ItemId::ABEEMINATION)
            .expect("Abeemination must be craftable By Hand");
        assert!(registry.craft(ab_recipe, &mut ab_inv, &[], 1));
        assert_eq!(ab_inv.count_item(ItemId::ABEEMINATION), 1);

        // Deer Thing: 3 Flinx Fur + 5 Demonite/Crimtane Ore + 1 Lens at Altar (26)
        let deer_thing_recipes: Vec<_> = registry
            .recipes
            .iter()
            .filter(|r| r.result.id == ItemId::DEER_THING)
            .collect();
        assert_eq!(deer_thing_recipes.len(), 2);
        for ore_id in [ItemId::DEMONITE_ORE, ItemId::CRIMTANE_ORE] {
            let mut dt_inv = Inventory::new();
            dt_inv.add_item(Item::new(ItemId::FLINX_FUR, 3), 9999);
            dt_inv.add_item(Item::new(ore_id, 5), 9999);
            dt_inv.add_item(Item::new(ItemId::new(38), 1), 9999);
            let dt_recipe = registry
                .available_recipes(&dt_inv, &altar)
                .into_iter()
                .find(|rec| rec.result.id == ItemId::DEER_THING)
                .expect("Deer Thing must craft at Altar");
            assert!(!registry.craft(dt_recipe, &mut dt_inv, &[], 1));
            assert!(registry.craft(dt_recipe, &mut dt_inv, &altar, 1));
            assert_eq!(dt_inv.count_item(ItemId::DEER_THING), 1);
        }

        // Goblin Battle Standard: 10 Tattered Cloth + 5 Any Wood at Loom (86)
        let mut gbs_inv = Inventory::new();
        gbs_inv.add_item(Item::new(ItemId::TATTERED_CLOTH, 10), 9999);
        gbs_inv.add_item(Item::new(ItemId::new(620), 2), 9999); // Rich Mahogany
        gbs_inv.add_item(Item::new(ItemId::new(619), 3), 9999); // Ebonwood
        let gbs_recipe = registry
            .available_recipes(&gbs_inv, &loom)
            .into_iter()
            .find(|rec| rec.result.id == ItemId::GOBLIN_BATTLE_STANDARD)
            .expect("Goblin Battle Standard must be available with mixed wood at Loom");
        assert!(!registry.craft(gbs_recipe, &mut gbs_inv, &[], 1)); // Fails without Loom
        assert!(registry.craft(gbs_recipe, &mut gbs_inv, &loom, 1));
        assert_eq!(gbs_inv.count_item(ItemId::GOBLIN_BATTLE_STANDARD), 1);
        assert_eq!(gbs_inv.count_item(ItemId::TATTERED_CLOTH), 0);
        assert_eq!(gbs_inv.count_item(ItemId::new(620)), 0);
        assert_eq!(gbs_inv.count_item(ItemId::new(619)), 0);
    }

    #[test]
    fn m11_solidifier_crafts_slime_spear_and_slime_whip() {
        let registry = RecipeRegistry::new();
        let solidifier = [TileId::SOLIDIFIER];

        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::new(23), 60), 9999); // 10 + 50 Gel

        let spear = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::SLIME_SPEAR)
            .expect("Slime Spear recipe must exist");
        let whip = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::SLIME_WHIP)
            .expect("Slime Whip recipe must exist");

        assert_eq!(spear.required_tile, Some(TileId::SOLIDIFIER));
        assert_eq!(whip.required_tile, Some(TileId::SOLIDIFIER));

        // Crafting fails without Solidifier
        assert!(!registry.craft(spear, &mut inv, &[], 1));
        assert!(!registry.craft(whip, &mut inv, &[], 1));

        // Crafting succeeds at Solidifier
        assert!(registry.craft(spear, &mut inv, &solidifier, 1));
        assert_eq!(inv.count_item(ItemId::SLIME_SPEAR), 1);
        assert_eq!(inv.count_item(ItemId::new(23)), 50);

        assert!(registry.craft(whip, &mut inv, &solidifier, 1));
        assert_eq!(inv.count_item(ItemId::SLIME_WHIP), 1);
        assert_eq!(inv.count_item(ItemId::new(23)), 0);
    }

    #[test]
    fn m11_bee_wax_recipes_at_anvil() {
        let registry = RecipeRegistry::new();
        let anvil = [TileId::new(16)];

        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::BEE_WAX, 44), 9999); // 8 + 12 + 10 + 14

        for (item_id, _cost) in [
            (ItemId::BEE_HEADGEAR, 8),
            (ItemId::BEE_BREASTPLATE, 12),
            (ItemId::BEE_GREAVES, 10),
            (ItemId::HORNET_STAFF, 14),
        ] {
            let r = registry
                .available_recipes(&inv, &anvil)
                .into_iter()
                .find(|rec| rec.result.id == item_id)
                .expect("Bee recipe must be available");
            assert!(!registry.craft(r, &mut inv, &[], 1));
            assert!(registry.craft(r, &mut inv, &anvil, 1));
            assert_eq!(inv.count_item(item_id), 1);
        }
        assert_eq!(inv.count_item(ItemId::BEE_WAX), 0);
    }

    #[test]
    fn m11_tinkerers_workshop_accessories_and_boots_progression() {
        let registry = RecipeRegistry::new();
        let workshop = [TileId::TINKERERS_WORKSHOP];

        // 1. Spectre Boots (Hermes + Rocket Boots)
        let mut boots_inv = Inventory::new();
        boots_inv.add_item(Item::new(ItemId::HERMES_BOOTS, 1), 9999);
        boots_inv.add_item(Item::new(ItemId::ROCKET_BOOTS, 1), 9999);
        let spectre = registry
            .available_recipes(&boots_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::SPECTRE_BOOTS)
            .expect("Spectre Boots must be craftable");
        assert!(!registry.craft(spectre, &mut boots_inv, &[], 1));
        assert!(registry.craft(spectre, &mut boots_inv, &workshop, 1));
        assert_eq!(boots_inv.count_item(ItemId::SPECTRE_BOOTS), 1);

        // 2. Lightning Boots (Spectre Boots + Anklet 212 + Aglet 285)
        boots_inv.add_item(Item::new(ItemId::new(212), 1), 9999);
        boots_inv.add_item(Item::new(ItemId::new(285), 1), 9999);
        let lightning = registry
            .available_recipes(&boots_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::LIGHTNING_BOOTS)
            .expect("Lightning Boots must be craftable");
        assert!(registry.craft(lightning, &mut boots_inv, &workshop, 1));
        assert_eq!(boots_inv.count_item(ItemId::LIGHTNING_BOOTS), 1);

        // 3. Frostspark Boots (Lightning Boots + Ice Skates 950)
        boots_inv.add_item(Item::new(ItemId::new(950), 1), 9999);
        let frostspark = registry
            .available_recipes(&boots_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::FROSTSPARK_BOOTS)
            .expect("Frostspark Boots must be craftable");
        assert!(registry.craft(frostspark, &mut boots_inv, &workshop, 1));
        assert_eq!(boots_inv.count_item(ItemId::FROSTSPARK_BOOTS), 1);

        // 4. Terraspark Boots (Frostspark Boots + Lava Waders 907)
        boots_inv.add_item(Item::new(ItemId::LAVA_WADERS, 1), 9999);
        let terraspark = registry
            .available_recipes(&boots_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::TERRASPARK_BOOTS)
            .expect("Terraspark Boots must be craftable");
        assert!(registry.craft(terraspark, &mut boots_inv, &workshop, 1));
        assert_eq!(boots_inv.count_item(ItemId::TERRASPARK_BOOTS), 1);

        // 5. Obsidian Shield (Cobalt Shield 156 + Obsidian Skull 193)
        let mut shield_inv = Inventory::new();
        shield_inv.add_item(Item::new(ItemId::new(156), 1), 9999);
        shield_inv.add_item(Item::new(ItemId::OBSIDIAN_SKULL, 1), 9999);
        let shield = registry
            .available_recipes(&shield_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::OBSIDIAN_SHIELD)
            .expect("Obsidian Shield must be craftable");
        assert!(!registry.craft(shield, &mut shield_inv, &[], 1));
        assert!(registry.craft(shield, &mut shield_inv, &workshop, 1));
        assert_eq!(shield_inv.count_item(ItemId::OBSIDIAN_SHIELD), 1);

        // 6. Mana Flower (Nature's Gift 223 + Mana Potion 189)
        let mut mf_inv = Inventory::new();
        mf_inv.add_item(Item::new(ItemId::NATURES_GIFT, 1), 9999);
        mf_inv.add_item(Item::new(ItemId::MANA_POTION, 1), 9999);
        let mf = registry
            .available_recipes(&mf_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::MANA_FLOWER)
            .expect("Mana Flower must be craftable");
        assert!(registry.craft(mf, &mut mf_inv, &workshop, 1));
        assert_eq!(mf_inv.count_item(ItemId::MANA_FLOWER), 1);

        // 7. Stinger Necklace (Honey Comb 1132 + Shark Tooth Necklace 3212)
        let mut stinger_inv = Inventory::new();
        stinger_inv.add_item(Item::new(ItemId::HONEY_COMB, 1), 9999);
        stinger_inv.add_item(Item::new(ItemId::SHARK_TOOTH_NECKLACE, 1), 9999);
        let sn = registry
            .available_recipes(&stinger_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::STINGER_NECKLACE)
            .expect("Stinger Necklace must be craftable");
        assert!(registry.craft(sn, &mut stinger_inv, &workshop, 1));
        assert_eq!(stinger_inv.count_item(ItemId::STINGER_NECKLACE), 1);

        // 8. Sweetheart Necklace (Honey Comb 1132 + Panic Necklace 1290)
        let mut sweet_inv = Inventory::new();
        sweet_inv.add_item(Item::new(ItemId::HONEY_COMB, 1), 9999);
        sweet_inv.add_item(Item::new(ItemId::PANIC_NECKLACE, 1), 9999);
        let swn = registry
            .available_recipes(&sweet_inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::SWEETHEART_NECKLACE)
            .expect("Sweetheart Necklace must be craftable");
        assert!(registry.craft(swn, &mut sweet_inv, &workshop, 1));
        assert_eq!(sweet_inv.count_item(ItemId::SWEETHEART_NECKLACE), 1);
    }

    #[test]
    fn m11_station_detection_supports_loom_tinkerer_solidifier_and_imbuing() {
        let world = WorldMap::new(40, 40);
        let player_pos = WorldPos::new(15.0 * TILE_SIZE, 15.0 * TILE_SIZE);

        let mut loom = terraria_world::tile::Tile::EMPTY;
        loom.set_active(true);
        loom.set_type(TileId::LOOM);
        world.set_tile(TilePos::new(15, 17), loom);

        let mut tinkerer = terraria_world::tile::Tile::EMPTY;
        tinkerer.set_active(true);
        tinkerer.set_type(TileId::TINKERERS_WORKSHOP);
        world.set_tile(TilePos::new(16, 17), tinkerer);

        let mut solidifier = terraria_world::tile::Tile::EMPTY;
        solidifier.set_active(true);
        solidifier.set_type(TileId::SOLIDIFIER);
        world.set_tile(TilePos::new(17, 17), solidifier);

        let mut imbuing = terraria_world::tile::Tile::EMPTY;
        imbuing.set_active(true);
        imbuing.set_type(TileId::IMBUING_STATION);
        world.set_tile(TilePos::new(18, 17), imbuing);

        let stations = RecipeRegistry::detect_nearby_stations(&world, player_pos);
        assert!(stations.contains(&TileId::LOOM));
        assert!(stations.contains(&TileId::TINKERERS_WORKSHOP));
        assert!(stations.contains(&TileId::SOLIDIFIER));
        assert!(stations.contains(&TileId::IMBUING_STATION));
    }

    #[test]
    fn m12_hellforge_smelts_hellstone_bar_and_hardmode_tier1_ores() {
        let registry = RecipeRegistry::new();
        let hellforge = [HELLFORGE_TILE];
        let furnace = [TileId::new(17)];

        // Hellstone Bar (175): 3 Hellstone (174) + 1 Obsidian (173) at Hellforge (77)
        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::new(174), 3), 9999);
        inv.add_item(Item::new(ItemId::new(173), 1), 9999);

        let hellstone_bar_recipe = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::new(175))
            .expect("Hellstone Bar recipe must exist");
        assert_eq!(hellstone_bar_recipe.required_tile, Some(HELLFORGE_TILE));

        // Must fail without Hellforge (e.g. with standard Furnace only or empty)
        assert!(!registry.craft(hellstone_bar_recipe, &mut inv, &[], 1));
        assert!(!registry.craft(hellstone_bar_recipe, &mut inv, &furnace, 1));
        assert!(registry.craft(hellstone_bar_recipe, &mut inv, &hellforge, 1));
        assert_eq!(inv.count_item(ItemId::new(175)), 1);
        assert_eq!(inv.count_item(ItemId::new(174)), 0);
        assert_eq!(inv.count_item(ItemId::new(173)), 0);

        // Cobalt (381), Palladium (1184), Mythril (382), Orichalcum (1191) at Hellforge
        for (ore_id, bar_id, ore_cost) in [
            (364, 381, 3),
            (1104, 1184, 3),
            (365, 382, 4),
            (1105, 1191, 4),
        ] {
            let mut hm_inv = Inventory::new();
            hm_inv.add_item(Item::new(ItemId::new(ore_id), ore_cost), 9999);
            let bar_recipe = registry
                .available_recipes(&hm_inv, &hellforge)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(bar_id))
                .expect("Hardmode bar must be craftable at Hellforge");
            assert!(!registry.craft(bar_recipe, &mut hm_inv, &[], 1));
            assert!(registry.craft(bar_recipe, &mut hm_inv, &hellforge, 1));
            assert_eq!(hm_inv.count_item(ItemId::new(bar_id)), 1);
            assert_eq!(hm_inv.count_item(ItemId::new(ore_id)), 0);
        }
    }

    #[test]
    fn m12_molten_gear_crafts_at_anvil() {
        let registry = RecipeRegistry::new();
        let anvil = [TileId::new(16)];
        let mythril_anvil = [MYTHRIL_ANVIL_TILE, TileId::new(16)];

        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::new(175), 115), 9999); // 20+15+20+15+10+20+15

        for (item_id, _cost) in [
            (122, 20), // Molten Pickaxe
            (217, 15), // Molten Hamaxe
            (121, 20), // Volcano / Fiery Greatsword
            (120, 15), // Molten Fury
            (231, 10), // Molten Helmet
            (232, 20), // Molten Breastplate
            (233, 15), // Molten Greaves
        ] {
            let r = registry
                .recipes
                .iter()
                .find(|rec| rec.result.id == ItemId::new(item_id))
                .expect("Molten gear recipe must exist");
            assert_eq!(r.required_tile, Some(TileId::new(16)));

            assert!(!registry.craft(r, &mut inv, &[], 1));
            assert!(registry.craft(r, &mut inv, &anvil, 1));
            assert_eq!(inv.count_item(ItemId::new(item_id)), 1);
        }
        assert_eq!(inv.count_item(ItemId::new(175)), 0);

        // Also test crafting Molten gear near Mythril Anvil (inherited station 16)
        let mut hm_inv = Inventory::new();
        hm_inv.add_item(Item::new(ItemId::new(175), 20), 9999);
        let pick_recipe = registry
            .available_recipes(&hm_inv, &mythril_anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(122))
            .expect("Molten Pickaxe must craft near Mythril Anvil");
        assert!(registry.craft(pick_recipe, &mut hm_inv, &mythril_anvil, 1));
        assert_eq!(hm_inv.count_item(ItemId::new(122)), 1);
    }

    #[test]
    fn m12_hardmode_forge_and_anvil_station_crafting_and_adamantite_smelting() {
        let registry = RecipeRegistry::new();
        let anvil = [TileId::new(16)];
        let hardmode_anvil = [MYTHRIL_ANVIL_TILE];
        let hardmode_forge = [ADAMANTITE_FORGE_TILE];

        // 1. Mythril Anvil (525): 10 Mythril Bar (382) at Anvil (16)
        let mut st_inv = Inventory::new();
        st_inv.add_item(Item::new(ItemId::new(382), 10), 9999);
        let mythril_anvil_rec = registry
            .available_recipes(&st_inv, &anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(525))
            .expect("Mythril Anvil recipe must exist");
        assert!(!registry.craft(mythril_anvil_rec, &mut st_inv, &[], 1));
        assert!(registry.craft(mythril_anvil_rec, &mut st_inv, &anvil, 1));
        assert_eq!(st_inv.count_item(ItemId::new(525)), 1);

        // 2. Orichalcum Anvil (1220): 12 Orichalcum Bar (1191) at Anvil (16)
        let mut ori_inv = Inventory::new();
        ori_inv.add_item(Item::new(ItemId::new(1191), 12), 9999);
        let ori_anvil_rec = registry
            .available_recipes(&ori_inv, &anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(1220))
            .expect("Orichalcum Anvil recipe must exist");
        assert!(registry.craft(ori_anvil_rec, &mut ori_inv, &anvil, 1));
        assert_eq!(ori_inv.count_item(ItemId::new(1220)), 1);

        // 3. Adamantite Forge (524): 30 Adamantite Ore (366) + 1 Hellforge (221) at Hardmode Anvil (134)
        let mut adam_inv = Inventory::new();
        adam_inv.add_item(Item::new(ItemId::new(366), 30), 9999);
        adam_inv.add_item(Item::new(ItemId::new(221), 1), 9999);
        let adam_forge_rec = registry
            .available_recipes(&adam_inv, &hardmode_anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(524))
            .expect("Adamantite Forge recipe must exist");
        assert!(!registry.craft(adam_forge_rec, &mut adam_inv, &[], 1));
        assert!(!registry.craft(adam_forge_rec, &mut adam_inv, &anvil, 1)); // Fails at pre-HM Anvil
        assert!(registry.craft(adam_forge_rec, &mut adam_inv, &hardmode_anvil, 1));
        assert_eq!(adam_inv.count_item(ItemId::new(524)), 1);

        // 4. Titanium Forge (1221): 30 Titanium Ore (1106) + 1 Hellforge (221) at Hardmode Anvil (134)
        let mut tit_inv = Inventory::new();
        tit_inv.add_item(Item::new(ItemId::new(1106), 30), 9999);
        tit_inv.add_item(Item::new(ItemId::new(221), 1), 9999);
        let tit_forge_rec = registry
            .available_recipes(&tit_inv, &hardmode_anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(1221))
            .expect("Titanium Forge recipe must exist");
        assert!(registry.craft(tit_forge_rec, &mut tit_inv, &hardmode_anvil, 1));
        assert_eq!(tit_inv.count_item(ItemId::new(1221)), 1);

        // 5. Adamantite Bar (391) & Titanium Bar (1198) require Hardmode Forge (133)
        for (ore_id, bar_id) in [(366, 391), (1106, 1198)] {
            let mut bar_inv = Inventory::new();
            bar_inv.add_item(Item::new(ItemId::new(ore_id), 4), 9999);
            let bar_rec = registry
                .recipes
                .iter()
                .find(|r| r.result.id == ItemId::new(bar_id))
                .expect("Adamantite/Titanium Bar recipe must exist");
            assert_eq!(bar_rec.required_tile, Some(ADAMANTITE_FORGE_TILE));
            assert!(!registry.craft(bar_rec, &mut bar_inv, &[HELLFORGE_TILE], 1)); // Hellforge alone cannot smelt
            assert!(registry.craft(bar_rec, &mut bar_inv, &hardmode_forge, 1));
            assert_eq!(bar_inv.count_item(ItemId::new(bar_id)), 1);
        }
    }

    #[test]
    fn m12_station_detection_inheritance_for_hellforge_and_hardmode_stations() {
        let world = WorldMap::new(40, 40);
        let player_pos = WorldPos::new(15.0 * TILE_SIZE, 15.0 * TILE_SIZE);

        // Hellforge (77) placed nearby -> provides 77 AND Furnace (17)
        let mut hellforge = terraria_world::tile::Tile::EMPTY;
        hellforge.set_active(true);
        hellforge.tile_id = 77;
        world.set_tile(TilePos::new(15, 16), hellforge);

        let stations_hf = RecipeRegistry::detect_nearby_stations(&world, player_pos);
        assert!(stations_hf.contains(&HELLFORGE_TILE));
        assert!(stations_hf.contains(&TileId::new(17)));

        // Adamantite Forge (133) placed nearby -> provides 133, Hellforge (77) AND Furnace (17)
        let mut adam_forge = terraria_world::tile::Tile::EMPTY;
        adam_forge.set_active(true);
        adam_forge.tile_id = 133;
        world.set_tile(TilePos::new(16, 16), adam_forge);

        // Mythril Anvil (134) placed nearby -> provides 134 AND Iron Anvil (16)
        let mut myth_anvil = terraria_world::tile::Tile::EMPTY;
        myth_anvil.set_active(true);
        myth_anvil.tile_id = 134;
        world.set_tile(TilePos::new(17, 16), myth_anvil);

        let stations_all = RecipeRegistry::detect_nearby_stations(&world, player_pos);
        assert!(stations_all.contains(&ADAMANTITE_FORGE_TILE));
        assert!(stations_all.contains(&HELLFORGE_TILE));
        assert!(stations_all.contains(&TileId::new(17)));
        assert!(stations_all.contains(&MYTHRIL_ANVIL_TILE));
        assert!(stations_all.contains(&TileId::new(16)));

        // Verify Furnace recipes (e.g. Iron Bar / Bottle) craft near Hellforge
        let registry = RecipeRegistry::new();
        let mut sand_inv = Inventory::new();
        sand_inv.add_item(Item::new(ItemId::new(170), 1), 9999); // Glass
        let bottle_rec = registry
            .available_recipes(&sand_inv, &stations_hf)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(31))
            .expect("Bottle (Furnace recipe) must be craftable near Hellforge");
        assert!(registry.craft(bottle_rec, &mut sand_inv, &stations_hf, 9999));
        assert_eq!(sand_inv.count_item(ItemId::new(31)), 2);

        // Verify Hellstone Bar crafts near Adamantite Forge
        let mut hs_inv = Inventory::new();
        hs_inv.add_item(Item::new(ItemId::new(174), 3), 9999);
        hs_inv.add_item(Item::new(ItemId::new(173), 1), 9999);
        let hs_rec = registry
            .available_recipes(&hs_inv, &stations_all)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(175))
            .expect("Hellstone Bar must be craftable near Adamantite Forge");
        assert!(registry.craft(hs_rec, &mut hs_inv, &stations_all, 1));
        assert_eq!(hs_inv.count_item(ItemId::new(175)), 1);
    }

    #[test]
    fn pumps_craft_with_iron_or_lead_bars_and_wire_at_anvil() {
        let registry = RecipeRegistry::new();
        let anvil = [TileId::new(16)];

        for pump_id in [581, 582] {
            for bar_id in [22, 704] {
                let mut inv = Inventory::new();
                inv.add_item(Item::new(ItemId::new(bar_id), 10), 9999);
                inv.add_item(Item::new(ItemId::new(530), 2), 9999);

                let recipe = registry
                    .available_recipes(&inv, &anvil)
                    .into_iter()
                    .find(|r| r.result.id == ItemId::new(pump_id))
                    .expect(
                        "Pump recipe must be available at Anvil with 10 Iron/Lead Bars + 2 Wire",
                    );
                assert_eq!(recipe.required_tile, Some(TileId::new(16)));
                assert!(!registry.craft(recipe, &mut inv, &[], 9999));
                assert!(registry.craft(recipe, &mut inv, &anvil, 9999));
                assert_eq!(inv.count_item(ItemId::new(pump_id)), 1);
                assert_eq!(inv.count_item(ItemId::new(bar_id)), 0);
                assert_eq!(inv.count_item(ItemId::new(530)), 0);
            }
        }
    }

    #[test]
    fn mechanical_boss_summons_and_celestial_sigil_recipes_craft_at_progression_stations() {
        let registry = RecipeRegistry::new();
        let iron_anvil = [TileId::new(16)];
        let mythril_anvil = [MYTHRIL_ANVIL_TILE];
        let manipulator = [ANCIENT_MANIPULATOR_TILE];

        // 1. Mechanical Eye (544): 3 Lens + 5 Iron/Lead Bar + 6 Soul of Light at Mythril Anvil
        for bar_id in [22, 704] {
            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(38), 3), 9999);
            inv.add_item(Item::new(ItemId::new(bar_id), 5), 9999);
            inv.add_item(Item::new(ItemId::new(520), 6), 9999);

            let eye = registry
                .available_recipes(&inv, &mythril_anvil)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(544))
                .expect("Mechanical Eye recipe must exist at Mythril/Orichalcum Anvil");
            assert!(!registry.craft(eye, &mut inv, &iron_anvil, 9999));
            assert!(registry.craft(eye, &mut inv, &mythril_anvil, 9999));
            assert_eq!(inv.count_item(ItemId::new(544)), 1);
            assert_eq!(inv.count_item(ItemId::new(38)), 0);
            assert_eq!(inv.count_item(ItemId::new(bar_id)), 0);
            assert_eq!(inv.count_item(ItemId::new(520)), 0);
        }

        // 2. Mechanical Worm (556): 6 Rotten Chunk (68) or 6 Vertebrae (1330) + 5 Iron/Lead + 6 Soul of Night
        for evil_mat in [68, 1330] {
            for bar_id in [22, 704] {
                let mut inv = Inventory::new();
                inv.add_item(Item::new(ItemId::new(evil_mat), 6), 9999);
                inv.add_item(Item::new(ItemId::new(bar_id), 5), 9999);
                inv.add_item(Item::new(ItemId::new(521), 6), 9999);

                let worm = registry
                    .available_recipes(&inv, &mythril_anvil)
                    .into_iter()
                    .find(|r| r.result.id == ItemId::new(556))
                    .expect("Mechanical Worm recipe must exist for both Corruption and Crimson");
                assert!(!registry.craft(worm, &mut inv, &iron_anvil, 9999));
                assert!(registry.craft(worm, &mut inv, &mythril_anvil, 9999));
                assert_eq!(inv.count_item(ItemId::new(556)), 1);
                assert_eq!(inv.count_item(ItemId::new(evil_mat)), 0);
                assert_eq!(inv.count_item(ItemId::new(bar_id)), 0);
                assert_eq!(inv.count_item(ItemId::new(521)), 0);
            }
        }

        // 3. Mechanical Skull (557): 30 Bone + 5 Iron/Lead Bar + 3 Soul of Light + 3 Soul of Night
        for bar_id in [22, 704] {
            let mut inv = Inventory::new();
            inv.add_item(Item::new(ItemId::new(154), 30), 9999);
            inv.add_item(Item::new(ItemId::new(bar_id), 5), 9999);
            inv.add_item(Item::new(ItemId::new(520), 3), 9999);
            inv.add_item(Item::new(ItemId::new(521), 3), 9999);

            let skull = registry
                .available_recipes(&inv, &mythril_anvil)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(557))
                .expect("Mechanical Skull recipe must exist at Mythril/Orichalcum Anvil");
            assert!(!registry.craft(skull, &mut inv, &iron_anvil, 9999));
            assert!(registry.craft(skull, &mut inv, &mythril_anvil, 9999));
            assert_eq!(inv.count_item(ItemId::new(557)), 1);
            assert_eq!(inv.count_item(ItemId::new(154)), 0);
            assert_eq!(inv.count_item(ItemId::new(bar_id)), 0);
            assert_eq!(inv.count_item(ItemId::new(520)), 0);
            assert_eq!(inv.count_item(ItemId::new(521)), 0);
        }

        // 4. Celestial Sigil (3601): 20 each of Solar/Vortex/Nebula/Stardust Fragments at Ancient Manipulator (412)
        let world = WorldMap::new(40, 40);
        let player_pos = WorldPos::new(15.0 * TILE_SIZE, 15.0 * TILE_SIZE);
        let mut am_tile = terraria_world::tile::Tile::EMPTY;
        am_tile.set_active(true);
        am_tile.tile_id = ANCIENT_MANIPULATOR_TILE.0;
        world.set_tile(TilePos::new(16, 16), am_tile);
        let detected = RecipeRegistry::detect_nearby_stations(&world, player_pos);
        assert!(detected.contains(&ANCIENT_MANIPULATOR_TILE));

        let mut sigil_inv = Inventory::new();
        for frag in [3456, 3457, 3458, 3459] {
            sigil_inv.add_item(Item::new(ItemId::new(frag), 20), 9999);
        }
        let sigil = registry
            .available_recipes(&sigil_inv, &manipulator)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(3601))
            .expect("Celestial Sigil recipe must exist at Ancient Manipulator");
        assert!(!registry.craft(sigil, &mut sigil_inv, &mythril_anvil, 9999));
        assert!(registry.craft(sigil, &mut sigil_inv, &detected, 9999));
        assert_eq!(sigil_inv.count_item(ItemId::new(3601)), 1);
        for frag in [3456, 3457, 3458, 3459] {
            assert_eq!(sigil_inv.count_item(ItemId::new(frag)), 0);
        }
    }

    #[test]
    fn zenith_crafting_tree_crafts_end_to_end() {
        let registry = RecipeRegistry::new();
        let altar = [TileId::new(26)];
        let hm_anvil = [MYTHRIL_ANVIL_TILE];

        let mut inv = Inventory::new();
        // 1. Night's Edge (using Blood Butcherer 795 substitute for Light's Bane 46)
        inv.add_item(Item::new(ItemId::new(795), 1), 1);
        inv.add_item(Item::new(ItemId::new(155), 1), 1);
        inv.add_item(Item::new(ItemId::BLADE_OF_GRASS, 1), 1);
        inv.add_item(Item::new(ItemId::new(121), 1), 1);
        let ne = registry
            .available_recipes(&inv, &altar)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(273))
            .expect("Night's Edge recipe must unlock at Altar");
        assert!(registry.craft(ne, &mut inv, &altar, 1));
        assert_eq!(inv.count_item(ItemId::new(273)), 1);

        // 2. Excalibur (12 Hallowed Bar)
        inv.add_item(Item::new(ItemId::new(1225), 12), 9999);
        let exc = registry
            .available_recipes(&inv, &hm_anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(368))
            .expect("Excalibur recipe must unlock at Mythril Anvil");
        assert!(registry.craft(exc, &mut inv, &hm_anvil, 1));
        assert_eq!(inv.count_item(ItemId::new(368)), 1);

        // 3. True Night's Edge + True Excalibur
        for soul in [547, 548, 549] {
            inv.add_item(Item::new(ItemId::new(soul), 20), 9999);
        }
        inv.add_item(Item::new(ItemId::new(1006), 24), 9999);
        for sword in [675, 674] {
            let r = registry
                .available_recipes(&inv, &hm_anvil)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(sword))
                .expect("True sword recipe must be craftable");
            assert!(registry.craft(r, &mut inv, &hm_anvil, 1));
            assert_eq!(inv.count_item(ItemId::new(sword)), 1);
        }

        // 4. Terra Blade (+ Broken Hero Sword 1570)
        inv.add_item(Item::new(ItemId::new(1570), 1), 9999);
        let tb = registry
            .available_recipes(&inv, &hm_anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(757))
            .expect("Terra Blade recipe must be craftable");
        assert!(registry.craft(tb, &mut inv, &hm_anvil, 1));
        assert_eq!(inv.count_item(ItemId::new(757)), 1);

        // 5. Zenith (+ remaining 9 swords)
        for sword in [3063, 3065, 2880, 1826, 3018, 65, 1123, 989, 3507] {
            inv.add_item(Item::new(ItemId::new(sword), 1), 1);
        }
        let zenith = registry
            .available_recipes(&inv, &hm_anvil)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(4956))
            .expect("Zenith recipe must be craftable with all 10 swords");
        assert!(registry.craft(zenith, &mut inv, &hm_anvil, 1));
        assert_eq!(inv.count_item(ItemId::new(4956)), 1);
    }

    #[test]
    fn lava_waders_wings_buff_potions_and_hardmode_endgame_armor_craft_cleanly() {
        let registry = RecipeRegistry::new();

        // 1. Lava Waders (907) -> completes Terraspark Boots chain
        let mut lw_inv = Inventory::new();
        lw_inv.add_item(Item::new(ItemId::new(863), 1), 1); // Water Walking Boots (vanilla sub)
        lw_inv.add_item(Item::new(ItemId::new(906), 1), 1); // Lava Charm
        lw_inv.add_item(Item::new(ItemId::OBSIDIAN_SKULL, 1), 1);
        lw_inv.add_item(Item::new(ItemId::new(1323), 1), 1); // Obsidian Rose
        let lw = registry
            .available_recipes(&lw_inv, &[TileId::TINKERERS_WORKSHOP])
            .into_iter()
            .find(|r| r.result.id == ItemId::LAVA_WADERS)
            .expect("Lava Waders recipe must craft at Tinkerer's Workshop");
        assert!(registry.craft(lw, &mut lw_inv, &[TileId::TINKERERS_WORKSHOP], 1));
        assert_eq!(lw_inv.count_item(ItemId::LAVA_WADERS), 1);

        // 2. Key Wings (Angel, Demon, Fairy, Frozen, Harpy, Beetle, Solar, Vortex, Nebula, Stardust)
        for wing_id in [493, 492, 761, 822, 785, 2280, 3468, 3469, 3470, 3471] {
            assert!(
                registry
                    .recipes
                    .iter()
                    .any(|r| r.result.id == ItemId::new(wing_id)),
                "Missing wing recipe {wing_id}"
            );
        }

        // 3. Alchemy Table (355) unlocks Placed Bottle (13) buff potion recipes
        let world = WorldMap::new(30, 30);
        let pos = WorldPos::new(10.0 * TILE_SIZE, 10.0 * TILE_SIZE);
        let mut alchemy = terraria_world::tile::Tile::EMPTY;
        alchemy.set_active(true);
        alchemy.tile_id = ALCHEMY_TABLE_TILE.0;
        world.set_tile(TilePos::new(10, 11), alchemy);
        let stations = RecipeRegistry::detect_nearby_stations(&world, pos);
        assert!(stations.contains(&ALCHEMY_TABLE_TILE));
        assert!(stations.contains(&TileId::BOTTLES));

        for potion_id in [
            292, 289, 290, 2346, 2349, 2347, 2345, 303, 294, 293, 288, 291, 295, 305, 296, 304,
            2329, 298, 299, 2322, 2350,
        ] {
            assert!(
                registry
                    .recipes
                    .iter()
                    .any(|r| r.result.id == ItemId::new(potion_id)),
                "Missing core buff potion recipe {potion_id}"
            );
        }

        let mut pot_inv = Inventory::new();
        pot_inv.add_item(Item::new(ItemId::new(126), 1), 9999);
        pot_inv.add_item(Item::new(ItemId::new(313), 1), 9999);
        pot_inv.add_item(Item::new(ItemId::new(700), 1), 9999); // Lead Ore substitute
        let ironskin = registry
            .available_recipes(&pot_inv, &stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(292))
            .expect("Ironskin Potion must craft at Alchemy Table using Lead Ore");
        assert!(registry.craft(ironskin, &mut pot_inv, &stations, 9999));
        assert_eq!(pot_inv.count_item(ItemId::new(292)), 1);

        // 4. Hardmode & Lunar Armor Sets (Hallowed, Chlorophyte, Solar, Vortex, Nebula, Stardust)
        for armor_id in [
            559, 553, 558, 4873, 551, 552, 1001, 1002, 1003, 1004, 1005, 2763, 2764, 2765, 2757,
            2758, 2759, 2760, 2761, 2762, 3381, 3382, 3383,
        ] {
            assert!(
                registry
                    .recipes
                    .iter()
                    .any(|r| r.result.id == ItemId::new(armor_id)),
                "Missing armor recipe {armor_id}"
            );
        }

        // Craft full Solar Flare set at Ancient Manipulator
        let mut lunar_inv = Inventory::new();
        lunar_inv.add_item(Item::new(ItemId::new(3467), 36), 9999); // 8 + 16 + 12 Luminite Bars
        lunar_inv.add_item(Item::new(ItemId::new(3458), 45), 9999); // 10 + 20 + 15 Solar Fragments
        for piece in [2763, 2764, 2765] {
            let rec = registry
                .available_recipes(&lunar_inv, &[ANCIENT_MANIPULATOR_TILE])
                .into_iter()
                .find(|r| r.result.id == ItemId::new(piece))
                .expect("Solar Flare armor piece must be craftable at Ancient Manipulator");
            assert!(registry.craft(rec, &mut lunar_inv, &[ANCIENT_MANIPULATOR_TILE], 1));
            assert_eq!(lunar_inv.count_item(ItemId::new(piece)), 1);
        }
        assert_eq!(lunar_inv.count_item(ItemId::new(3467)), 0);
        assert_eq!(lunar_inv.count_item(ItemId::new(3458)), 0);
    }

    #[test]
    fn ankh_shield_full_chain_crafts_end_to_end() {
        let registry = RecipeRegistry::new();
        let workshop = [TileId::TINKERERS_WORKSHOP];

        let mut inv = Inventory::new();
        // Raw base accessories for the entire 1.4.5.0 Ankh Shield tree
        for base_id in [
            156,  // Cobalt Shield
            193,  // Obsidian Skull
            886,  // Armor Polish
            892,  // Vitamins
            887,  // Bezoar
            885,  // Adhesive Bandage
            889,  // Fast Clock
            893,  // Trifold Map
            890,  // Megaphone
            891,  // Nazar
            888,  // Blindfold
            3781, // Pocket Mirror
        ] {
            inv.add_item(Item::new(ItemId::new(base_id), 1), 1);
        }

        // Step 1: Craft Obsidian Shield + all 5 intermediate debuff-immunity combos
        for intermediate in [397, 901, 902, 903, 904, 5354] {
            let rec = registry
                .available_recipes(&inv, &workshop)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(intermediate))
                .unwrap_or_else(|| {
                    panic!("Ankh intermediate {intermediate} must be craftable at Workshop")
                });
            assert!(!registry.craft(rec, &mut inv, &[], 1));
            assert!(registry.craft(rec, &mut inv, &workshop, 1));
            assert_eq!(inv.count_item(ItemId::new(intermediate)), 1);
        }

        // Step 2: Craft Ankh Charm (1612)
        let charm = registry
            .available_recipes(&inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(1612))
            .expect("Ankh Charm must be craftable from all 5 combined accessories");
        assert!(registry.craft(charm, &mut inv, &workshop, 1));
        assert_eq!(inv.count_item(ItemId::new(1612)), 1);

        // Step 3: Craft Ankh Shield (1613)
        let shield = registry
            .available_recipes(&inv, &workshop)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(1613))
            .expect("Ankh Shield must be craftable from Obsidian Shield + Ankh Charm");
        assert!(!registry.craft(shield, &mut inv, &[], 1));
        assert!(registry.craft(shield, &mut inv, &workshop, 1));
        assert_eq!(inv.count_item(ItemId::new(1613)), 1);
        assert_eq!(inv.count_item(ItemId::new(1612)), 0);
        assert_eq!(inv.count_item(ItemId::OBSIDIAN_SHIELD), 0);
    }

    #[test]
    fn cell_phone_and_shellphone_full_chain_crafts_end_to_end() {
        let registry = RecipeRegistry::new();
        let table = [TileId::TABLE];
        let workshop = [TileId::TINKERERS_WORKSHOP];

        let mut inv = Inventory::new();
        // Step 1: Craft Platinum Watch (709) at Table (14) to verify substitute watch support in GPS
        inv.add_item(Item::new(ItemId::new(706), 10), 9999); // Platinum Bar
        inv.add_item(Item::new(ItemId::CHAIN, 1), 9999);
        let watch = registry
            .available_recipes(&inv, &table)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(709))
            .expect("Platinum Watch must craft at Table");
        assert!(!registry.craft(watch, &mut inv, &[], 1));
        assert!(registry.craft(watch, &mut inv, &table, 1));
        assert_eq!(inv.count_item(ItemId::new(709)), 1);

        // Add all remaining informational accessories + Ice Mirror (3199) + Magic/Demon Conches
        for id in [
            18, 393, 3084, 3118, 3095, 3099, 3119, 3102, 3120, 3037, 3096, 3199, 4263, 4819,
        ] {
            inv.add_item(Item::new(ItemId::new(id), 1), 1);
        }

        // Step 2: Craft GPS (395), R.E.K. 3000 (3122), Goblin Tech (3121), Fish Finder (3036)
        for info_tier in [395, 3122, 3121, 3036] {
            let rec = registry
                .available_recipes(&inv, &workshop)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(info_tier))
                .unwrap_or_else(|| panic!("Info tier item {info_tier} must craft at Workshop"));
            assert!(registry.craft(rec, &mut inv, &workshop, 1));
            assert_eq!(inv.count_item(ItemId::new(info_tier)), 1);
        }

        // Step 3: PDA (3123) -> Cell Phone (3124, via Ice Mirror sub) -> Shellphone (5358)
        for stage in [3123, 3124, 5358] {
            let rec = registry
                .available_recipes(&inv, &workshop)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(stage))
                .unwrap_or_else(|| panic!("Phone stage {stage} must craft at Workshop"));
            assert!(!registry.craft(rec, &mut inv, &[], 1));
            assert!(registry.craft(rec, &mut inv, &workshop, 1));
            assert_eq!(inv.count_item(ItemId::new(stage)), 1);
        }
        assert_eq!(inv.count_item(ItemId::new(3124)), 0);
        assert_eq!(inv.count_item(ItemId::new(4263)), 0);
        assert_eq!(inv.count_item(ItemId::new(4819)), 0);
    }

    #[test]
    fn combat_accessory_chains_and_celestial_shell_craft_end_to_end() {
        let registry = RecipeRegistry::new();
        let workshop = [TileId::TINKERERS_WORKSHOP];

        // 1. Fire Gauntlet (1343) + Recon Scope (4005) using Summoner/Ranger Emblems for Avenger Emblem
        let mut inv = Inventory::new();
        inv.add_item(Item::new(ItemId::new(2998), 1), 1); // Summoner Emblem
        inv.add_item(Item::new(ItemId::new(489), 1), 1); // Ranger Emblem
        for soul in [547, 548, 549] {
            inv.add_item(Item::new(ItemId::new(soul), 10), 9999);
        }
        for acc in [211, 536, 1322, 1248, 1300, 3015] {
            inv.add_item(Item::new(ItemId::new(acc), 1), 1);
        }

        // Craft 2x Avenger Emblem (935) -> Power Glove (897) -> Mechanical Glove (936) -> Fire Gauntlet (1343)
        // and Destroyer Emblem (1301) -> Sniper Scope (1858) -> Recon Scope (4005)
        for target in [935, 935, 897, 936, 1343, 1301, 1858, 4005] {
            let rec = registry
                .available_recipes(&inv, &workshop)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(target))
                .unwrap_or_else(|| panic!("Combat accessory {target} must craft at Workshop"));
            assert!(registry.craft(rec, &mut inv, &workshop, 1));
        }
        assert_eq!(inv.count_item(ItemId::new(1343)), 1);
        assert_eq!(inv.count_item(ItemId::new(4005)), 1);

        // 2. Star Veil (862), Charm of Myths (860), Master Ninja Gear (984), Celestial Shell (3110)
        let mut inv2 = Inventory::new();
        for id in [532, 554, 49, 535, 953, 975, 977, 963, 485, 497, 899, 900] {
            inv2.add_item(Item::new(ItemId::new(id), 1), 1);
        }
        for target in [862, 860, 976, 984, 861, 1865, 3110] {
            let rec = registry
                .available_recipes(&inv2, &workshop)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(target))
                .unwrap_or_else(|| panic!("Accessory {target} must craft at Workshop"));
            assert!(registry.craft(rec, &mut inv2, &workshop, 1));
            assert_eq!(inv2.count_item(ItemId::new(target)), 1);
        }
    }

    #[test]
    fn lunar_pillar_weapons_hardmode_weapons_ammo_and_catalog_integrity() {
        let registry = RecipeRegistry::new();
        let item_reg = terraria_items::prelude::ItemRegistry::new();
        let hm_anvil = [MYTHRIL_ANVIL_TILE];
        let manipulator = [ANCIENT_MANIPULATOR_TILE];
        let bookcase = [BOOKCASE_TILE];

        assert!(
            registry.recipes.len() >= 250,
            "Expected expanded recipe registry >= 250 recipes, got {}",
            registry.recipes.len()
        );
        let tile_reg = terraria_world::registry::TileRegistry::new();
        println!(
            "catalog-parity exact counts: tiles={}, items={}, recipes={}",
            tile_reg.len(),
            item_reg.len(),
            registry.recipes.len()
        );

        // 1. All 8 Lunar Pillar Weapons at Ancient Manipulator (412), blocked at Mythril Anvil
        let mut lunar_inv = Inventory::new();
        for frag in [3456, 3457, 3458, 3459] {
            lunar_inv.add_item(Item::new(ItemId::new(frag), 36), 9999);
        }
        for weapon in [3473, 3543, 3475, 3540, 3476, 3542, 3531, 3474] {
            let rec = registry
                .available_recipes(&lunar_inv, &manipulator)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(weapon))
                .unwrap_or_else(|| {
                    panic!("Lunar weapon {weapon} must craft at Ancient Manipulator")
                });
            assert!(!registry.craft(rec, &mut lunar_inv, &hm_anvil, 1));
            assert!(registry.craft(rec, &mut lunar_inv, &manipulator, 1));
            assert_eq!(lunar_inv.count_item(ItemId::new(weapon)), 1);
        }
        for frag in [3456, 3457, 3458, 3459] {
            assert_eq!(lunar_inv.count_item(ItemId::new(frag)), 0);
        }

        // 2. Spot-check Hardmode Weapons & Ammo: Megashark, Onyx Blaster, Golden Shower, Cool Whip, Holy Arrows, Chlorophyte Bullets
        let mut hm_inv = Inventory::new();
        hm_inv.add_item(Item::new(ItemId::new(98), 1), 1); // Minishark
        hm_inv.add_item(Item::new(ItemId::new(324), 1), 9999); // Illegal Gun Parts
        hm_inv.add_item(Item::new(ItemId::new(319), 5), 9999); // Shark Fin
        hm_inv.add_item(Item::new(ItemId::new(547), 20), 9999); // Soul of Might
        hm_inv.add_item(Item::new(ItemId::new(534), 1), 1); // Shotgun
        hm_inv.add_item(Item::new(ItemId::new(527), 2), 9999); // Dark Shard
        hm_inv.add_item(Item::new(ItemId::new(521), 33), 9999); // Soul of Night (10+15+8)
        hm_inv.add_item(Item::new(ItemId::new(520), 8), 9999); // Soul of Light
        hm_inv.add_item(Item::new(ItemId::new(2161), 1), 9999); // Frost Core
        hm_inv.add_item(Item::new(ItemId::new(531), 1), 9999); // Spell Tome
        hm_inv.add_item(Item::new(ItemId::new(1332), 20), 9999); // Ichor
        hm_inv.add_item(Item::new(ItemId::new(40), 200), 9999); // Wooden Arrow
        hm_inv.add_item(Item::new(ItemId::new(501), 3), 9999); // Pixie Dust
        hm_inv.add_item(Item::new(ItemId::new(526), 1), 9999); // Unicorn Horn
        hm_inv.add_item(Item::new(ItemId::MUSKET_BALL, 60), 9999);
        hm_inv.add_item(Item::new(ItemId::new(1006), 1), 9999); // Chlorophyte Bar

        for (target, station, expected_count) in [
            (533, &hm_anvil[..], 1),   // Megashark
            (3788, &hm_anvil[..], 1),  // Onyx Blaster
            (4911, &hm_anvil[..], 1),  // Cool Whip
            (1336, &bookcase[..], 1),  // Golden Shower
            (516, &hm_anvil[..], 200), // Holy Arrow x200
            (1179, &hm_anvil[..], 60), // Chlorophyte Bullet x60
        ] {
            let rec = registry
                .available_recipes(&hm_inv, station)
                .into_iter()
                .find(|r| r.result.id == ItemId::new(target))
                .unwrap_or_else(|| panic!("Recipe for item {target} must be craftable"));
            assert!(registry.craft(rec, &mut hm_inv, station, 9999));
            assert_eq!(hm_inv.count_item(ItemId::new(target)), expected_count);
        }

        // 3. Every registered recipe's result, ingredients, and substitutes must resolve in ItemRegistry
        let mut missing = std::collections::BTreeSet::new();
        for recipe in &registry.recipes {
            if item_reg.get(recipe.result.id).is_none() {
                missing.insert(recipe.result.id.0);
            }
            for ing in &recipe.ingredients {
                if item_reg.get(ing.id).is_none() {
                    missing.insert(ing.id.0);
                }
            }
            for (_, alts) in &recipe.ingredient_substitutes {
                for &alt in alts {
                    if item_reg.get(alt).is_none() {
                        missing.insert(alt.0);
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "Recipe items missing from ItemRegistry: {:?}",
            missing
        );
    }

    #[test]
    fn full_1450_recipe_catalog_merges_cleanly_preserves_handcrafted_and_resolves_all_items() {
        use crate::full_recipe_catalog::{
            tile_counts_as, RECIPE_CATALOG, TERRARIA_RECIPE_CATALOG_LEN, TILE_COUNTS_AS,
        };

        let registry = RecipeRegistry::new();
        let item_reg = terraria_items::prelude::ItemRegistry::new();

        assert_eq!(RECIPE_CATALOG.len(), TERRARIA_RECIPE_CATALOG_LEN);
        assert_eq!(TERRARIA_RECIPE_CATALOG_LEN, 2835);
        assert_eq!(TILE_COUNTS_AS.len(), 9);
        assert!(!registry.is_empty());
        assert!(
            registry.len() >= 2_800,
            "Expected >= 2800 unique recipes, got {}",
            registry.len()
        );
        let station_gated_catalog = RECIPE_CATALOG
            .iter()
            .filter(|row| row.required_tile >= 0)
            .count();
        assert_eq!(station_gated_catalog, 2456);

        // Referential integrity: every single catalog row's result and ingredients exist in ItemRegistry.
        for row in RECIPE_CATALOG {
            assert!(
                item_reg
                    .get(ItemId::new(i32::from(row.result_id)))
                    .is_some(),
                "Catalog recipe result ItemID {} missing from ItemRegistry",
                row.result_id
            );
            for &(ing_id, count) in row.ingredients {
                assert!(
                    count > 0,
                    "Zero ingredient count in recipe {}",
                    row.result_id
                );
                assert!(
                    item_reg.get(ItemId::new(i32::from(ing_id))).is_some(),
                    "Catalog recipe ingredient ItemID {} missing from ItemRegistry",
                    ing_id
                );
            }
        }

        // Verify TILE_COUNTS_AS inheritance rules directly & transitively via Recipe::can_craft
        assert!(tile_counts_as(77, 17)); // Hellforge -> Furnace
        assert!(tile_counts_as(133, 77)); // Adamantite Forge -> Hellforge
        assert!(tile_counts_as(133, 17)); // Adamantite Forge -> Furnace (transitive!)
        assert!(tile_counts_as(134, 16)); // Mythril/Orichalcum Anvil -> Iron/Lead Anvil
        assert!(tile_counts_as(355, 13)); // Alchemy Table -> Placed Bottle
        assert!(tile_counts_as(302, 17)); // Glass Kiln -> Furnace
        assert!(tile_counts_as(304, 86)); // Living Loom -> Loom
        assert!(!tile_counts_as(17, 77)); // Lower tier cannot satisfy higher tier

        // Catalog-derived recipes with exact stations, liquid, & Ecto Mist flags enforce their gates cleanly.
        // 1. Waterfall Block (2693): 1 Glass (170) at Crystal Ball (125) near Water
        let mut water_inv = Inventory::new();
        water_inv.add_item(Item::new(ItemId::new(170), 1), 9999);
        assert!(registry
            .available_recipes(&water_inv, &[CRYSTAL_BALL_TILE])
            .iter()
            .all(|r| r.result.id != ItemId::new(2693)));
        assert!(registry
            .available_recipes(&water_inv, &[WATER_STATION_TILE])
            .iter()
            .all(|r| r.result.id != ItemId::new(2693)));
        let water_stations = [CRYSTAL_BALL_TILE, WATER_STATION_TILE];
        let waterfall = registry
            .available_recipes(&water_inv, &water_stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(2693))
            .expect("Waterfall Block must unlock at Crystal Ball near Water");
        assert!(waterfall.can_craft(&water_inv, &water_stations));
        assert!(registry.craft(waterfall, &mut water_inv, &water_stations, 9999));
        assert_eq!(water_inv.count_item(ItemId::new(2693)), 1);

        // 2. Lavafall Block (2694): 1 Glass (170) at Crystal Ball (125) near Lava
        let mut lava_inv = Inventory::new();
        lava_inv.add_item(Item::new(ItemId::new(170), 1), 9999);
        assert!(registry
            .available_recipes(&lava_inv, &[CRYSTAL_BALL_TILE, WATER_STATION_TILE])
            .iter()
            .all(|r| r.result.id != ItemId::new(2694)));
        let lava_stations = [CRYSTAL_BALL_TILE, LAVA_STATION_TILE];
        let lavafall = registry
            .available_recipes(&lava_inv, &lava_stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(2694))
            .expect("Lavafall Block must unlock at Crystal Ball near Lava");
        assert!(registry.craft(lavafall, &mut lava_inv, &lava_stations, 9999));
        assert_eq!(lava_inv.count_item(ItemId::new(2694)), 1);

        // 3. Honeyfall Block (2787): 1 Glass (170) at Crystal Ball (125) near Honey
        let mut honey_inv = Inventory::new();
        honey_inv.add_item(Item::new(ItemId::new(170), 1), 9999);
        assert!(registry
            .available_recipes(&honey_inv, &[CRYSTAL_BALL_TILE])
            .iter()
            .all(|r| r.result.id != ItemId::new(2787)));
        let honey_stations = [CRYSTAL_BALL_TILE, HONEY_STATION_TILE];
        let honeyfall = registry
            .available_recipes(&honey_inv, &honey_stations)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(2787))
            .expect("Honeyfall Block must unlock at Crystal Ball near Honey");
        assert!(registry.craft(honeyfall, &mut honey_inv, &honey_stations, 9999));
        assert_eq!(honey_inv.count_item(ItemId::new(2787)), 1);

        // 4. Wood Shelf (1389 x2): 1 Wood (9) at Bone Welder (300) in Ecto Mist
        let mut ecto_inv = Inventory::new();
        ecto_inv.add_item(Item::new(ItemId::WOOD, 1), 9999);
        assert!(registry
            .available_recipes(&ecto_inv, &[TileId::new(300)])
            .iter()
            .all(|r| r.result.id != ItemId::new(1389)));
        let ecto = CraftingEnvironment { ecto_mist: true };
        let shelf = registry
            .available_recipes_in_environment(&ecto_inv, &[TileId::new(300)], ecto)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(1389))
            .expect("Wood Shelf must unlock at station 300 in Ecto Mist");
        assert!(shelf.can_craft_with_env(&ecto_inv, &[TileId::new(300)], ecto));
        assert!(registry.craft_in_environment(
            shelf,
            &mut ecto_inv,
            &[TileId::new(300)],
            ecto,
            9999
        ));
        assert_eq!(ecto_inv.count_item(ItemId::new(1389)), 2);

        // 5. Canonical Terraria 1.4.5.0 Gold/Silver Bar catalog recipes (19 = Gold Bar, 21 = Silver Bar,
        //    zero swap hack) require Anvil (16) and also accept Mythril Anvil (134) via TILE_COUNTS_AS:
        //    Throne (355) uses Gold Bar (19) x30 + Silk (225) x20;
        //    Silver Bullet (278 x70) uses Silver Bar (21) x1 + Musket Ball (97) x70.
        let mut bar_inv = Inventory::new();
        bar_inv.add_item(Item::new(ItemId::new(19), 30), 9999); // Gold Bar
        bar_inv.add_item(Item::new(ItemId::new(225), 20), 9999); // Silk
        assert!(registry
            .available_recipes(&bar_inv, &[])
            .iter()
            .all(|r| r.result.id != ItemId::new(355)));
        let throne = registry
            .available_recipes(&bar_inv, &[MYTHRIL_ANVIL_TILE])
            .into_iter()
            .find(|r| r.result.id == ItemId::new(355))
            .expect("Throne catalog recipe must craft at Mythril Anvil via TILE_COUNTS_AS");
        assert_eq!(throne.required_tile, Some(TileId::new(16)));
        assert!(registry.craft(throne, &mut bar_inv, &[MYTHRIL_ANVIL_TILE], 9999));
        assert_eq!(bar_inv.count_item(ItemId::new(355)), 1);

        let mut bullet_inv = Inventory::new();
        bullet_inv.add_item(Item::new(ItemId::new(21), 1), 9999); // Silver Bar
        bullet_inv.add_item(Item::new(ItemId::MUSKET_BALL, 70), 9999);
        assert!(registry
            .available_recipes(&bullet_inv, &[])
            .iter()
            .all(|r| r.result.id != ItemId::new(278)));
        let silver_bullet = registry
            .available_recipes(&bullet_inv, &[TileId::new(16)])
            .into_iter()
            .find(|r| r.result.id == ItemId::new(278))
            .expect("Silver Bullet catalog recipe must craft at Anvil with Silver Bar (21) + Musket Ball");
        assert!(registry.craft(silver_bullet, &mut bullet_inv, &[TileId::new(16)], 9999));
        assert_eq!(bullet_inv.count_item(ItemId::new(278)), 70);

        // 6. Transitive Forge & Alchemy inheritance directly in Recipe::can_craft without pre-expansion
        let mut glass_inv = Inventory::new();
        glass_inv.add_item(Item::new(ItemId::new(170), 1), 9999);
        let bottle = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::new(31))
            .unwrap();
        assert!(!bottle.can_craft(&glass_inv, &[]));
        assert!(bottle.can_craft(&glass_inv, &[ADAMANTITE_FORGE_TILE])); // 133 -> 77 -> 17
        assert!(bottle.can_craft(&glass_inv, &[TileId::new(302)])); // Glass Kiln 302 -> Furnace 17

        let mut pot_inv = Inventory::new();
        pot_inv.add_item(Item::new(ItemId::LESSER_HEALING_POTION, 2), 9999);
        pot_inv.add_item(Item::new(ItemId::new(183), 1), 9999);
        let heal_pot = registry
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::new(188))
            .unwrap();
        assert!(!heal_pot.can_craft(&pot_inv, &[]));
        assert!(heal_pot.can_craft(&pot_inv, &[ALCHEMY_TABLE_TILE])); // 355 -> 13
    }

    #[test]
    fn canonical_gold_19_and_silver_21_bar_recipes_have_zero_swap_hack() {
        let registry = RecipeRegistry::new();
        let furnace = [TileId::new(17)];
        let anvil = [TileId::new(16)];
        let table = [TileId::TABLE];

        // 4 Gold Ore (13) -> 1 Gold Bar (19)
        let mut gold_smelt = Inventory::new();
        gold_smelt.add_item(Item::new(ItemId::new(13), 4), 9999);
        let gold_bar_rec = registry
            .available_recipes(&gold_smelt, &furnace)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(19))
            .expect("4 Gold Ore must smelt to Gold Bar (19)");
        assert!(registry.craft(gold_bar_rec, &mut gold_smelt, &furnace, 9999));
        assert_eq!(gold_smelt.count_item(ItemId::new(19)), 1);

        // 4 Silver Ore (14) -> 1 Silver Bar (21)
        let mut silver_smelt = Inventory::new();
        silver_smelt.add_item(Item::new(ItemId::new(14), 4), 9999);
        let silver_bar_rec = registry
            .available_recipes(&silver_smelt, &furnace)
            .into_iter()
            .find(|r| r.result.id == ItemId::new(21))
            .expect("4 Silver Ore must smelt to Silver Bar (21)");
        assert!(registry.craft(silver_bar_rec, &mut silver_smelt, &furnace, 9999));
        assert_eq!(silver_smelt.count_item(ItemId::new(21)), 1);

        // Silver Pickaxe uses Silver Bar (21) + Wood; Gold Crown uses Gold Bar (19) + Ruby
        let mut sp_inv = Inventory::new();
        sp_inv.add_item(Item::new(ItemId::new(21), 12), 9999);
        sp_inv.add_item(Item::new(ItemId::WOOD, 3), 9999);
        assert!(registry
            .available_recipes(&sp_inv, &anvil)
            .iter()
            .any(|r| r.result.id == ItemId::SILVER_PICKAXE));

        let mut crown_inv = Inventory::new();
        crown_inv.add_item(Item::new(ItemId::new(19), 5), 9999);
        crown_inv.add_item(Item::new(ItemId::new(178), 1), 9999);
        assert!(registry
            .available_recipes(&crown_inv, &anvil)
            .iter()
            .any(|r| r.result.id == ItemId::GOLD_CROWN));

        // Silver Watch (16) uses Silver Bar (21); Gold Watch (17) uses Gold Bar (19)
        let mut sw_inv = Inventory::new();
        sw_inv.add_item(Item::new(ItemId::new(21), 10), 9999);
        sw_inv.add_item(Item::new(ItemId::CHAIN, 1), 9999);
        assert!(registry
            .available_recipes(&sw_inv, &table)
            .iter()
            .any(|r| r.result.id == ItemId::new(16)));

        let mut gw_inv = Inventory::new();
        gw_inv.add_item(Item::new(ItemId::new(19), 10), 9999);
        gw_inv.add_item(Item::new(ItemId::CHAIN, 1), 9999);
        assert!(registry
            .available_recipes(&gw_inv, &table)
            .iter()
            .any(|r| r.result.id == ItemId::new(17)));

        // Flinx Staff (5069) uses Gold Bar (19) x10 + Flinx Fur x6
        let mut flinx_inv = Inventory::new();
        flinx_inv.add_item(Item::new(ItemId::FLINX_FUR, 6), 9999);
        flinx_inv.add_item(Item::new(ItemId::new(19), 10), 9999);
        assert!(registry
            .available_recipes(&flinx_inv, &anvil)
            .iter()
            .any(|r| r.result.id == ItemId::new(5069)));
    }
}
