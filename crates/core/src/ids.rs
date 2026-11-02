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
    pub const TABLE: Self = Self(14);
    pub const CHAIR: Self = Self(15);
    pub const WORK_BENCH: Self = Self(18);
    pub const PLATFORMS: Self = Self(19);
    pub const CHEST: Self = Self(21);
    pub const CORRUPT_GRASS: Self = Self(23);
    pub const EBONSTONE: Self = Self(25);
    pub const WOOD_BLOCK: Self = Self(30);
    pub const SAND: Self = Self(53);
    pub const MUD: Self = Self(59);
    pub const JUNGLE_GRASS: Self = Self(60);
    pub const SNOW_BLOCK: Self = Self(147);
    pub const ICE_BLOCK: Self = Self(161);
    pub const CRIMSON_GRASS: Self = Self(199);
    pub const CRIMSTONE: Self = Self(203);
    pub const BLUE_DUNGEON_BRICK: Self = Self(41);
    pub const GREEN_DUNGEON_BRICK: Self = Self(43);
    pub const PINK_DUNGEON_BRICK: Self = Self(44);
    pub const SPIKES: Self = Self(48);
    pub const BOOK_SHELF: Self = Self(50);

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
    pub const COPPER_PICKAXE: Self = Self(3507);
    pub const COPPER_BROADSWORD: Self = Self(3505);
    pub const SUSPICIOUS_LOOKING_EYE: Self = Self(43);
    pub const DEMONITE_ORE: Self = Self(56);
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
    pub const GRAPPLING_HOOK: Self = Self(84);
    pub const CHAIN: Self = Self(85);
    pub const HOOK: Self = Self(118);
    pub const BONE: Self = Self(154);
    pub const AMETHYST_HOOK: Self = Self(1236);
    pub const DIAMOND_HOOK: Self = Self(1241);
    pub const DUAL_HOOK: Self = Self(1242);
    pub const DEPTH_METER: Self = Self(17);
    pub const SILVER_PICKAXE: Self = Self(3515);
    pub const GOLD_PICKAXE: Self = Self(3521);
    pub const WOODEN_DOOR: Self = Self(25);
    pub const WOODEN_CHAIR: Self = Self(34);
    pub const WOODEN_TABLE: Self = Self(36);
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
    pub const MANA_CRYSTAL: Self = Self(111);
    pub const MANA_POTION: Self = Self(220);
    pub const METEOR_HELMET: Self = Self(123);
    pub const METEOR_SUIT: Self = Self(124);
    pub const METEOR_LEGGINGS: Self = Self(125);
    pub const SHADOW_HELMET: Self = Self(100);
    pub const SHADOW_SCALEMAIL: Self = Self(101);
    pub const SHADOW_GREAVES: Self = Self(102);
    pub const CRIMSON_HELMET: Self = Self(792);
    pub const CRIMSON_SCALEMAIL: Self = Self(793);
    pub const CRIMSON_GREAVES: Self = Self(794);
    pub const JUNGLE_HAT: Self = Self(228);
    pub const JUNGLE_SHIRT: Self = Self(229);
    pub const JUNGLE_PANTS: Self = Self(230);
    pub const NECRO_HELMET: Self = Self(151);
    pub const NECRO_BREASTPLATE: Self = Self(152);
    pub const NECRO_GREAVES: Self = Self(153);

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
    pub const MERCHANT: Self = Self(17);
    pub const NURSE: Self = Self(18);
    pub const DEMOLITIONIST: Self = Self(19);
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
    pub const CRIMERA: Self = Self(173);
    pub const SKELETRON_HEAD: Self = Self(35);
    pub const SKELETRON_HAND: Self = Self(36);
    pub const OLD_MAN: Self = Self(37);
    pub const DUNGEON_GUARDIAN: Self = Self(68);
    pub const ANGRY_BONES: Self = Self(31);
    pub const DARK_CASTER: Self = Self(34);
    pub const CURSED_SKULL: Self = Self(32);
    pub const CLOTHIER: Self = Self(38);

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
    pub const EMERALD_BOLT: Self = Self(123);
    pub const RUBY_BOLT: Self = Self(124);
    pub const DIAMOND_BOLT: Self = Self(125);
    pub const SKELETRON_SKULL: Self = Self(270);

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
