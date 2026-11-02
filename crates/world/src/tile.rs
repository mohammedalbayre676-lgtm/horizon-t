//! Packed 16-byte Tile definition optimized for memory alignment and cache locality.

use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{LiquidType, SlopeType, TileId, WallId};

/// Flags packed into a single byte for tile attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TileFlags(pub u8);

impl TileFlags {
    pub const ACTIVE: u8 = 1 << 0;
    pub const ACTUATOR: u8 = 1 << 4;
    pub const IN_ACTIVE: u8 = 1 << 5; // Turned inactive by actuator (ghosted/passable)
    pub const SLOPE_MASK: u8 = 0b0000_1110; // 3 bits for 6 slope kinds
    pub const SLOPE_SHIFT: u8 = 1;
}

/// Compact tile structure (16 bytes), Pod-compatible for zero-copy GPU/network operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
pub struct Tile {
    /// Foreground tile ID (0 = none/air when active flag is false).
    pub tile_id: u16,
    /// Texture framing coordinate X on the tileset texture sheet.
    pub frame_x: i16,
    /// Texture framing coordinate Y on the tileset texture sheet.
    pub frame_y: i16,
    /// Background wall ID (0 = none / sky).
    pub wall_id: u16,
    /// Liquid volume [0..255].
    pub liquid_amount: u8,
    /// Liquid type (0=None, 1=Water, 2=Lava, 3=Honey, 4=Shimmer).
    pub liquid_type: u8,
    /// Tile state flags: bit 0 = active, bits 1-3 = slope, bit 4 = actuator, bit 5 = in_active.
    pub flags: u8,
    /// Wire flags: bit 0 = red, bit 1 = green, bit 2 = blue, bit 3 = yellow.
    pub wire_flags: u8,
    /// Foreground tile paint color [0..30].
    pub tile_color: u8,
    /// Background wall paint color [0..30].
    pub wall_color: u8,
    /// 2-byte alignment padding for 16-byte struct size.
    pub _padding: [u8; 2],
}

impl Default for Tile {
    fn default() -> Self {
        Self {
            tile_id: 0,
            frame_x: -1,
            frame_y: -1,
            wall_id: 0,
            liquid_amount: 0,
            liquid_type: 0,
            flags: 0,
            wire_flags: 0,
            tile_color: 0,
            wall_color: 0,
            _padding: [0, 0],
        }
    }
}

impl Tile {
    pub const EMPTY: Self = Self {
        tile_id: 0,
        frame_x: -1,
        frame_y: -1,
        wall_id: 0,
        liquid_amount: 0,
        liquid_type: 0,
        flags: 0,
        wire_flags: 0,
        tile_color: 0,
        wall_color: 0,
        _padding: [0, 0],
    };

    #[inline]
    pub fn tile_type(&self) -> TileId {
        TileId(self.tile_id)
    }

    #[inline]
    pub fn set_type(&mut self, id: TileId) {
        self.tile_id = id.0;
    }

    #[inline]
    pub fn wall_type(&self) -> WallId {
        WallId(self.wall_id)
    }

    #[inline]
    pub fn set_wall(&mut self, id: WallId) {
        self.wall_id = id.0;
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        (self.flags & TileFlags::ACTIVE) != 0
    }

    #[inline]
    pub fn set_active(&mut self, active: bool) {
        if active {
            self.flags |= TileFlags::ACTIVE;
        } else {
            self.flags &= !TileFlags::ACTIVE;
        }
    }

    #[inline]
    pub fn is_solid(&self) -> bool {
        if !self.is_active() || self.is_in_active() {
            return false;
        }
        !matches!(
            self.tile_id,
            3   // Plants / weeds / flowers
            | 4 // Torches
            | 5 // Trees (decorative trunk & foliage)
            | 13 // Bottles / alchemy
            | 20 // Saplings
            | 24 // Cobweb
            | 28 // Pots
            | 31 // Shadow Orb
            | 33 | 34 | 35 | 36 // Chandeliers, Lanterns
            | 42 // Hanging Lanterns
            | 73 // Tall plants
            | 82 | 83 | 84 // Herbs
            | 167 // Ambient foliage
            | 185 // Small ambient rocks & debris
            | 187 // Stalactites & decorative foliage
        )
    }

    #[inline]
    pub fn is_in_active(&self) -> bool {
        (self.flags & TileFlags::IN_ACTIVE) != 0
    }

    #[inline]
    pub fn set_in_active(&mut self, in_active: bool) {
        if in_active {
            self.flags |= TileFlags::IN_ACTIVE;
        } else {
            self.flags &= !TileFlags::IN_ACTIVE;
        }
    }

    #[inline]
    pub fn slope(&self) -> SlopeType {
        let slope_val = (self.flags & TileFlags::SLOPE_MASK) >> TileFlags::SLOPE_SHIFT;
        match slope_val {
            1 => SlopeType::HalfBrick,
            2 => SlopeType::SlopeDownRight,
            3 => SlopeType::SlopeDownLeft,
            4 => SlopeType::SlopeUpRight,
            5 => SlopeType::SlopeUpLeft,
            _ => SlopeType::None,
        }
    }

    #[inline]
    pub fn set_slope(&mut self, slope: SlopeType) {
        let val = (slope as u8) << TileFlags::SLOPE_SHIFT;
        self.flags = (self.flags & !TileFlags::SLOPE_MASK) | (val & TileFlags::SLOPE_MASK);
    }

    #[inline]
    pub fn liquid(&self) -> (LiquidType, u8) {
        let kind = match self.liquid_type {
            1 => LiquidType::Water,
            2 => LiquidType::Lava,
            3 => LiquidType::Honey,
            4 => LiquidType::Shimmer,
            _ => LiquidType::None,
        };
        (kind, self.liquid_amount)
    }

    #[inline]
    pub fn set_liquid(&mut self, kind: LiquidType, amount: u8) {
        self.liquid_type = kind as u8;
        self.liquid_amount = if kind == LiquidType::None { 0 } else { amount };
    }

    #[inline]
    pub fn has_wire_red(&self) -> bool {
        (self.wire_flags & 0b0001) != 0
    }

    #[inline]
    pub fn has_wire_green(&self) -> bool {
        (self.wire_flags & 0b0010) != 0
    }

    #[inline]
    pub fn has_wire_blue(&self) -> bool {
        (self.wire_flags & 0b0100) != 0
    }

    #[inline]
    pub fn has_wire_yellow(&self) -> bool {
        (self.wire_flags & 0b1000) != 0
    }

    #[inline]
    pub fn set_wire_red(&mut self, wire: bool) {
        if wire {
            self.wire_flags |= 0b0001;
        } else {
            self.wire_flags &= !0b0001;
        }
    }
}
