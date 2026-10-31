//! Strongly-typed numeric IDs mapped to vanilla Terraria standard indices.

use serde::{Deserialize, Serialize};

/// Tile identity mapped to vanilla Terraria Tile ID (0..693+).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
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
    pub const PLATFORMS: Self = Self(19);
    pub const CHEST: Self = Self(21);
    pub const WORK_BENCH: Self = Self(18);
    pub const WOOD_BLOCK: Self = Self(30);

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct WallId(pub u16);

impl WallId {
    pub const NONE: Self = Self(0);
    pub const STONE: Self = Self(1);
    pub const DIRT_UNSAFE: Self = Self(2);
    pub const WOOD: Self = Self(4);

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct NpcId(pub i32);

impl NpcId {
    pub const NONE: Self = Self(0);
    pub const GREEN_SLIME: Self = Self(1);
    pub const BLUE_SLIME: Self = Self(-1);
    pub const GUIDE: Self = Self(22);
    pub const MERCHANT: Self = Self(17);
    pub const EYE_OF_CTHULHU: Self = Self(4);
    pub const ZOMBIE: Self = Self(3);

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct ProjectileId(pub i32);

impl ProjectileId {
    pub const NONE: Self = Self(0);
    pub const WOODEN_ARROW: Self = Self(1);
    pub const FIRE_ARROW: Self = Self(2);
    pub const SHURIKEN: Self = Self(3);
    pub const FALLING_STAR: Self = Self(12);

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct EntityId(pub u32);
