//! Strongly-typed numeric IDs mapped to vanilla Terraria standard indices.

use serde::{Deserialize, Serialize};

/// Tile identity mapped to vanilla Terraria Tile ID (0..693+).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct TileId(pub u16);

impl TileId {
    pub const DIRT: Self = Self(0);
    pub const STONE: Self = Self(1);
    pub const TORCH: Self = Self(4);
    pub const TREE: Self = Self(5);
    pub const IRON_ORE: Self = Self(6);
    pub const COPPER_ORE: Self = Self(7);
    pub const GOLD_ORE: Self = Self(8);
    pub const SILVER_ORE: Self = Self(9);
    pub const CLOSED_DOOR: Self = Self(10);
    pub const OPEN_DOOR: Self = Self(11);
    pub const BOTTLES: Self = Self(13);
    pub const TABLE: Self = Self(14);
    pub const CHAIR: Self = Self(15);
    pub const WORK_BENCH: Self = Self(18);
    pub const PLATFORMS: Self = Self(19);
    pub const CHEST: Self = Self(21);
    pub const CORRUPT_GRASS: Self = Self(23);
    pub const EBONSTONE: Self = Self(25);
    pub const WOOD_BLOCK: Self = Self(30);
    pub const SHADOW_ORB: Self = Self(31);
    pub const METEORITE: Self = Self(37);
    pub const SAND: Self = Self(53);
    pub const MUD: Self = Self(59);
    pub const JUNGLE_GRASS: Self = Self(60);
    pub const JUNGLE_PLANTS: Self = Self(61);
    pub const JUNGLE_VINES: Self = Self(62);
    pub const JUNGLE_THORNS: Self = Self(69);
    pub const JUNGLE_PLANTS_2: Self = Self(74);
    pub const LOOM: Self = Self(86);
    pub const TINKERERS_WORKSHOP: Self = Self(114);
    pub const SNOW_BLOCK: Self = Self(147);
    pub const ICE_BLOCK: Self = Self(161);
    pub const CRIMSON_GRASS: Self = Self(199);
    pub const CRIMSTONE: Self = Self(203);
    pub const SOLIDIFIER: Self = Self(220);
    pub const HIVE: Self = Self(225);
    pub const DYE_PLANTS: Self = Self(227);
    pub const DYE_VAT: Self = Self(228);
    pub const HONEY_BLOCK: Self = Self(229);
    pub const CRISPY_HONEY_BLOCK: Self = Self(230);
    pub const LARVA: Self = Self(231);
    pub const IMBUING_STATION: Self = Self(243);
    pub const LIVING_MAHOGANY: Self = Self(383);
    pub const LIVING_MAHOGANY_LEAVES: Self = Self(384);
    pub const BLUE_DUNGEON_BRICK: Self = Self(41);
    pub const GREEN_DUNGEON_BRICK: Self = Self(43);
    pub const PINK_DUNGEON_BRICK: Self = Self(44);
    pub const SPIKES: Self = Self(48);
    pub const BOOK_SHELF: Self = Self(50);
    pub const TOMBSTONES: Self = Self(85);

    #[inline]
    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn as_u16(self) -> u16 {
        self.0
    }
}

/// Wall identity mapped to vanilla Terraria Wall ID (0..316+).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct WallId(pub u16);

impl WallId {
    pub const NONE: Self = Self(0);
    pub const STONE: Self = Self(1);
    pub const DIRT_UNSAFE: Self = Self(2);
    pub const WOOD: Self = Self(4);
    pub const BLUE_DUNGEON_WALL: Self = Self(7);
    pub const GREEN_DUNGEON_WALL: Self = Self(8);
    pub const PINK_DUNGEON_WALL: Self = Self(9);

    #[inline]
    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn as_u16(self) -> u16 {
        self.0
    }
}

/// Item identity mapped to vanilla Terraria Item ID (1..5455+).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct ItemId(pub i32);

impl ItemId {
    pub const NONE: Self = Self(0);
    pub const IRON_PICKAXE: Self = Self(1);
    pub const DIRT_BLOCK: Self = Self(2);
    pub const STONE_BLOCK: Self = Self(3);
    pub const IRON_BROADSWORD: Self = Self(4);
    pub const TORCH: Self = Self(8);
    pub const WOOD: Self = Self(9);
    pub const BOTTLE: Self = Self(31);
    pub const TOMBSTONE: Self = Self(321);
    pub const COPPER_PICKAXE: Self = Self(3509);
    pub const COPPER_AXE: Self = Self(3506);
    pub const COPPER_SHORTSWORD: Self = Self(3507);
    pub const COPPER_BROADSWORD: Self = Self(3508);
    pub const SUSPICIOUS_LOOKING_EYE: Self = Self(43);
    pub const DEMONITE_ORE: Self = Self(56);
    pub const SHADOW_SCALE: Self = Self(86);
    pub const TISSUE_SAMPLE: Self = Self(1329);
    pub const CRIMTANE_ORE: Self = Self(880);
    pub const METEORITE: Self = Self(116);
    pub const WOODEN_HAMMER: Self = Self(196);
    pub const WORM_FOOD: Self = Self(70);
    pub const BLOODY_SPINE: Self = Self(1331);
    pub const MUSKET: Self = Self(96);
    pub const UNDERTAKER: Self = Self(800);
    pub const MUSKET_BALL: Self = Self(97);
    pub const SHADOW_ORB: Self = Self(115);
    pub const CRIMSON_HEART: Self = Self(3062);
    pub const OBSIDIAN_SKULL: Self = Self(193);
    pub const EATERS_BONE: Self = Self(994);
    pub const BONE_RATTLE: Self = Self(3060);
    pub const WRITHING_REMAINS: Self = Self(4799);
    pub const BRAIN_IN_A_JAR: Self = Self(4800);
    pub const BALL_O_HURT: Self = Self(162);
    pub const BAND_OF_STARPOWER: Self = Self(111);
    pub const CRIMSON_ROD: Self = Self(1256);
    pub const ROTTED_FORK: Self = Self(802);
    pub const PANIC_NECKLACE: Self = Self(1290);
    pub const WORM_SCARF: Self = Self(3224);
    pub const BRAIN_OF_CONFUSION: Self = Self(3223);
    pub const EATER_BAG: Self = Self(3320);
    pub const BRAIN_BAG: Self = Self(3321);
    pub const NIGHTMARE_PICKAXE: Self = Self(103);
    pub const DEATHBRINGER_PICKAXE: Self = Self(798);
    pub const CORRUPT_SEEDS: Self = Self(59);
    pub const UNHOLY_ARROW: Self = Self(47);
    pub const LESSER_HEALING_POTION: Self = Self(28);
    pub const CLOUD_IN_A_BOTTLE: Self = Self(53);
    pub const HERMES_BOOTS: Self = Self(54);
    pub const BAND_OF_REGENERATION: Self = Self(49);
    pub const PIGGY_BANK: Self = Self(87);
    pub const CHEST: Self = Self(48);
    pub const COPPER_HELMET: Self = Self(89);
    pub const COPPER_CHAINMAIL: Self = Self(80);
    pub const COPPER_GREAVES: Self = Self(76);
    pub const IRON_HELMET: Self = Self(90);
    pub const IRON_CHAINMAIL: Self = Self(81);
    pub const IRON_GREAVES: Self = Self(77);
    pub const SILVER_HELMET: Self = Self(91);
    pub const SILVER_CHAINMAIL: Self = Self(82);
    pub const SILVER_GREAVES: Self = Self(78);
    pub const GOLD_HELMET: Self = Self(92);
    pub const GOLD_CHAINMAIL: Self = Self(83);
    pub const GOLD_GREAVES: Self = Self(79);
    pub const ANCIENT_SHADOW_HELMET: Self = Self(956);
    pub const ANCIENT_SHADOW_SCALEMAIL: Self = Self(957);
    pub const ANCIENT_SHADOW_GREAVES: Self = Self(958);
    pub const BURGER: Self = Self(4015);
    pub const MONSTER_MEAT: Self = Self(5091);
    pub const TENTACLE_SPIKE: Self = Self(5094);
    pub const GRAPPLING_HOOK: Self = Self(84);
    pub const CHAIN: Self = Self(85);
    pub const HOOK: Self = Self(118);
    pub const BONE: Self = Self(154);
    pub const AMETHYST_HOOK: Self = Self(1236);
    pub const DIAMOND_HOOK: Self = Self(1241);
    pub const DUAL_HOOK: Self = Self(437);
    pub const DEPTH_METER: Self = Self(18);
    pub const SILVER_PICKAXE: Self = Self(3515);
    pub const GOLD_PICKAXE: Self = Self(3521);
    pub const WOODEN_DOOR: Self = Self(25);
    pub const WOODEN_CHAIR: Self = Self(34);
    pub const WOODEN_TABLE: Self = Self(32);
    pub const MINING_HELMET: Self = Self(88);
    pub const IRON_ANVIL: Self = Self(35);
    pub const BUG_NET: Self = Self(1991);
    pub const BOMB: Self = Self(166);
    pub const DYNAMITE: Self = Self(167);
    pub const GRENADE: Self = Self(168);
    pub const LIFE_CRYSTAL: Self = Self(29);
    pub const LESSER_MANA_POTION: Self = Self(110);
    pub const SPACE_GUN: Self = Self(127);
    pub const WATER_BOLT: Self = Self(165);
    pub const VILETHORN: Self = Self(64);
    pub const MAGIC_MISSILE: Self = Self(113);
    pub const EMERALD_STAFF: Self = Self(742);
    pub const RUBY_STAFF: Self = Self(743);
    pub const DIAMOND_STAFF: Self = Self(744);
    pub const FALLEN_STAR: Self = Self(75);
    pub const MANA_CRYSTAL: Self = Self(109);
    pub const MANA_POTION: Self = Self(189);
    pub const METEOR_HELMET: Self = Self(123);
    pub const METEOR_SUIT: Self = Self(124);
    pub const METEOR_LEGGINGS: Self = Self(125);
    pub const SHADOW_HELMET: Self = Self(102);
    pub const SHADOW_SCALEMAIL: Self = Self(101);
    pub const SHADOW_GREAVES: Self = Self(100);
    pub const CRIMSON_HELMET: Self = Self(792);
    pub const CRIMSON_SCALEMAIL: Self = Self(793);
    pub const CRIMSON_GREAVES: Self = Self(794);
    pub const JUNGLE_HAT: Self = Self(228);
    pub const JUNGLE_SHIRT: Self = Self(229);
    pub const JUNGLE_PANTS: Self = Self(230);
    pub const NECRO_HELMET: Self = Self(151);
    pub const NECRO_BREASTPLATE: Self = Self(152);
    pub const NECRO_GREAVES: Self = Self(153);
    // Milestone 11: Jungle, King Slime, Queen Bee, Deerclops, Blood Moon, Goblin Army & Tinkerer Combos
    pub const ROCKET_BOOTS: Self = Self(128);
    pub const HARPOON: Self = Self(160);
    pub const SPIKY_BALL: Self = Self(161);
    pub const IVY_WHIP: Self = Self(185);
    pub const BLADE_OF_GRASS: Self = Self(190);
    pub const THORN_CHAKRAM: Self = Self(191);
    pub const STINGER: Self = Self(209);
    pub const VINE: Self = Self(210);
    pub const NATURES_GIFT: Self = Self(223);
    pub const NINJA_HOOD: Self = Self(256);
    pub const NINJA_SHIRT: Self = Self(257);
    pub const NINJA_PANTS: Self = Self(258);
    pub const GOLD_CROWN: Self = Self(264);
    pub const GOBLIN_BATTLE_STANDARD: Self = Self(361);
    pub const TATTERED_CLOTH: Self = Self(362);
    pub const OBSIDIAN_SHIELD: Self = Self(397);
    pub const TINKERERS_WORKSHOP: Self = Self(398);
    pub const SPECTRE_BOOTS: Self = Self(405);
    pub const TOOLBELT: Self = Self(407);
    pub const RULER: Self = Self(486);
    pub const MANA_FLOWER: Self = Self(555);
    pub const SLIME_CROWN: Self = Self(560);
    pub const PLATINUM_CROWN: Self = Self(715);
    pub const LAVA_WADERS: Self = Self(907);
    pub const WATER_WALKING_BOOTS: Self = Self(908);
    pub const BLOWGUN: Self = Self(986);
    pub const EXTRACTINATOR: Self = Self(997);
    pub const SOLIDIFIER: Self = Self(998);
    pub const BEE_GUN: Self = Self(1121);
    pub const BEE_KEEPER: Self = Self(1123);
    pub const HIVE_BLOCK: Self = Self(1124);
    pub const HONEY_BLOCK: Self = Self(1125);
    pub const HIVE_WAND: Self = Self(1129);
    pub const BEENADE: Self = Self(1130);
    pub const HONEY_COMB: Self = Self(1132);
    pub const ABEEMINATION: Self = Self(1133);
    pub const BOTTLED_HONEY: Self = Self(1134);
    pub const PYGMY_NECKLACE: Self = Self(1158);
    pub const NECTAR: Self = Self(1170);
    pub const SLIME_STAFF: Self = Self(1309);
    pub const QUEEN_BEE_TROPHY: Self = Self(1364);
    pub const IMBUING_STATION: Self = Self(1430);
    pub const SWEETHEART_NECKLACE: Self = Self(1578);
    pub const FROSTSPARK_BOOTS: Self = Self(1862);
    pub const QUEEN_BEE_MASK: Self = Self(2108);
    pub const BEE_HEADGEAR: Self = Self(2361);
    pub const BEE_BREASTPLATE: Self = Self(2362);
    pub const BEE_GREAVES: Self = Self(2363);
    pub const HORNET_STAFF: Self = Self(2364);
    pub const SLIMY_SADDLE: Self = Self(2430);
    pub const BEE_WAX: Self = Self(2431);
    pub const KING_SLIME_TROPHY: Self = Self(2489);
    pub const KING_SLIME_MASK: Self = Self(2493);
    pub const HONEYED_GOGGLES: Self = Self(2502);
    pub const SLIME_HOOK: Self = Self(2585);
    pub const SLIME_GUN: Self = Self(2610);
    pub const THE_BEES_KNEES: Self = Self(2888);
    pub const ROYAL_GEL: Self = Self(3090);
    pub const SHARK_TOOTH_NECKLACE: Self = Self(3212);
    pub const MONEY_TROUGH: Self = Self(3213);
    pub const AMAZON: Self = Self(3282);
    pub const RALLY: Self = Self(3285);
    pub const KING_SLIME_BAG: Self = Self(3318);
    pub const QUEEN_BEE_BAG: Self = Self(3322);
    pub const SKELETRON_BAG: Self = Self(3323);
    pub const HIVE_PACK: Self = Self(3333);
    pub const STINGER_NECKLACE: Self = Self(3360);
    pub const LIGHTNING_BOOTS: Self = Self(4038);
    pub const VAMPIRE_FROG_STAFF: Self = Self(4273);
    pub const CHUM_CASTER: Self = Self(4325);
    pub const BLOOD_RAIN_BOW: Self = Self(4381);
    pub const ROYAL_DELIGHT: Self = Self(4797);
    pub const SPARKLING_HONEY: Self = Self(4802);
    pub const SNAPTHORN: Self = Self(4913);
    pub const SKELETRON_RELIC: Self = Self(4927);
    pub const QUEEN_BEE_RELIC: Self = Self(4928);
    pub const KING_SLIME_RELIC: Self = Self(4929);
    pub const TERRASPARK_BOOTS: Self = Self(5000);
    pub const FLINX_FUR: Self = Self(5070);
    pub const DEERCLOPS_EYEBALL: Self = Self(5090);
    pub const LUCY_THE_AXE: Self = Self(5095);
    pub const EYE_BONE: Self = Self(5098);
    pub const BONE_HELM: Self = Self(5100);
    pub const EYEBRELLA: Self = Self(5101);
    pub const DEERCLOPS_TROPHY: Self = Self(5108);
    pub const DEERCLOPS_MASK: Self = Self(5109);
    pub const DEERCLOPS_RELIC: Self = Self(5110);
    pub const DEERCLOPS_BAG: Self = Self(5111);
    pub const RADIO_THING: Self = Self(5113);
    pub const PEW_MATIC_HORN: Self = Self(5117);
    pub const WEATHER_PAIN: Self = Self(5118);
    pub const HOUNDIUS_SHOOTIUS: Self = Self(5119);
    pub const DEER_THING: Self = Self(5120);
    pub const SLIME_SPEAR: Self = Self(5687);
    pub const SLIME_WHIP: Self = Self(5688);

    #[inline]
    pub const fn new(id: i32) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn as_i32(self) -> i32 {
        self.0
    }
}

/// NPC / Mob identity mapped to vanilla Terraria NPC ID.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct NpcId(pub i32);

impl NpcId {
    pub const NONE: Self = Self(0);
    pub const GREEN_SLIME: Self = Self(1);
    pub const BLUE_SLIME: Self = Self(-1);
    pub const GUIDE: Self = Self(22);
    pub const METEOR_HEAD: Self = Self(23);
    pub const MERCHANT: Self = Self(17);
    pub const NURSE: Self = Self(18);
    pub const DEMOLITIONIST: Self = Self(38);
    pub const ARMS_DEALER: Self = Self(19);
    pub const EYE_OF_CTHULHU: Self = Self(4);
    pub const SERVANT_OF_CTHULHU: Self = Self(5);
    pub const DEMON_EYE: Self = Self(2);
    pub const ZOMBIE: Self = Self(3);
    pub const SKELETON: Self = Self(21);
    pub const CAVE_BAT: Self = Self(49);
    pub const GIANT_WORM_HEAD: Self = Self(10);
    pub const GIANT_WORM_BODY: Self = Self(11);
    pub const GIANT_WORM_TAIL: Self = Self(12);
    pub const VULTURE: Self = Self(61);
    pub const ANTLION: Self = Self(69);
    pub const ICE_SLIME: Self = Self(147);
    pub const JUNGLE_BAT: Self = Self(51);
    pub const EATER_OF_SOULS: Self = Self(6);
    pub const DEVOURER_HEAD: Self = Self(7);
    pub const DEVOURER_BODY: Self = Self(8);
    pub const DEVOURER_TAIL: Self = Self(9);
    pub const EATER_OF_WORLDS_HEAD: Self = Self(13);
    pub const EATER_OF_WORLDS_BODY: Self = Self(14);
    pub const EATER_OF_WORLDS_TAIL: Self = Self(15);
    pub const FACE_MONSTER: Self = Self(181);
    pub const BLOOD_CRAWLER: Self = Self(239);
    pub const BLOOD_CRAWLER_WALL: Self = Self(240);
    pub const BRAIN_OF_CTHULHU: Self = Self(266);
    pub const CREEPER: Self = Self(267);
    pub const CRIMERA: Self = Self(173);
    pub const SKELETRON_HEAD: Self = Self(35);
    pub const SKELETRON_HAND: Self = Self(36);
    pub const OLD_MAN: Self = Self(37);
    pub const DUNGEON_GUARDIAN: Self = Self(68);
    pub const ANGRY_BONES: Self = Self(31);
    pub const DARK_CASTER: Self = Self(32);
    pub const CURSED_SKULL: Self = Self(34);
    pub const CLOTHIER: Self = Self(54);
    pub const DRYAD: Self = Self(20);
    pub const GHOST: Self = Self(316);
    pub const MOSS_ZOMBIE: Self = Self(631);
    // Milestone 11: Jungle, King Slime, Queen Bee, Deerclops, Blood Moon, Goblin Army & Town NPCs
    pub const JUNGLE_SLIME: Self = Self(-10);
    pub const GOBLIN_PEON: Self = Self(26);
    pub const GOBLIN_THIEF: Self = Self(27);
    pub const GOBLIN_WARRIOR: Self = Self(28);
    pub const GOBLIN_SORCERER: Self = Self(29);
    pub const CHAOS_BALL: Self = Self(30);
    pub const HORNET: Self = Self(42);
    pub const MAN_EATER: Self = Self(43);
    pub const CORRUPT_BUNNY: Self = Self(47);
    pub const KING_SLIME: Self = Self(50);
    pub const DOCTOR_BONES: Self = Self(52);
    pub const THE_GROOM: Self = Self(53);
    pub const SNATCHER: Self = Self(56);
    pub const CORRUPT_GOLDFISH: Self = Self(57);
    pub const PIRANHA: Self = Self(58);
    pub const GOBLIN_SCOUT: Self = Self(73);
    pub const BOUND_GOBLIN: Self = Self(105);
    pub const GOBLIN_TINKERER: Self = Self(107);
    pub const GOBLIN_ARCHER: Self = Self(111);
    pub const SPIKED_JUNGLE_SLIME: Self = Self(204);
    pub const BEE: Self = Self(210);
    pub const BEE_SMALL: Self = Self(211);
    pub const LAC_BEETLE: Self = Self(219);
    pub const QUEEN_BEE: Self = Self(222);
    pub const WITCH_DOCTOR: Self = Self(228);
    pub const VICIOUS_BUNNY: Self = Self(464);
    pub const VICIOUS_GOLDFISH: Self = Self(465);
    pub const BLOOD_ZOMBIE: Self = Self(489);
    pub const DRIPPLER: Self = Self(490);
    pub const SPIKED_SLIME: Self = Self(535);
    pub const THE_BRIDE: Self = Self(536);
    pub const ZOMBIE_MERMAN: Self = Self(586);
    pub const WANDERING_EYE_FISH: Self = Self(587);
    pub const DEERCLOPS: Self = Self(668);

    #[inline]
    pub const fn new(id: i32) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn as_i32(self) -> i32 {
        self.0
    }
}

/// Projectile identity mapped to vanilla Terraria Projectile ID.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct ProjectileId(pub i32);

impl ProjectileId {
    pub const NONE: Self = Self(0);
    pub const WOODEN_ARROW: Self = Self(1);
    pub const FIRE_ARROW: Self = Self(2);
    pub const SHURIKEN: Self = Self(3);
    pub const FALLING_STAR: Self = Self(12);
    pub const HOOK: Self = Self(13);
    pub const AMETHYST_HOOK: Self = Self(230);
    pub const DIAMOND_HOOK: Self = Self(235);
    pub const DUAL_HOOK: Self = Self(236);
    pub const GREEN_LASER: Self = Self(20);
    pub const WATER_BOLT_PROJ: Self = Self(27);
    pub const VILETHORN_TIP: Self = Self(7);
    pub const VILETHORN_BODY: Self = Self(8);
    pub const MAGIC_MISSILE_PROJ: Self = Self(16);
    pub const EMERALD_BOLT: Self = Self(122);
    pub const RUBY_BOLT: Self = Self(123);
    pub const DIAMOND_BOLT: Self = Self(124);
    pub const SKELETRON_SKULL: Self = Self(270);
    // Milestone 11: Jungle, Queen Bee, Deerclops, Slime Weapons
    pub const HORNET_STINGER: Self = Self(55);
    pub const BEENADE_PROJ: Self = Self(181);
    pub const BEE_PROJ: Self = Self(189);
    pub const SNAPTHORN_PROJ: Self = Self(912);
    pub const DEERCLOPS_ICE_SPIKE: Self = Self(961);
    pub const DEERCLOPS_DEBRIS: Self = Self(962);
    pub const DEERCLOPS_SHADOW_HAND: Self = Self(964);
    pub const SLIME_SPEAR_PROJ: Self = Self(1103);
    pub const SLIME_WHIP_PROJ: Self = Self(1104);

    #[inline]
    pub const fn new(id: i32) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn as_i32(self) -> i32 {
        self.0
    }
}

/// Generic entity unique runtime ID in ECS/world.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct EntityId(pub u32);
