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
    /// Byte 0 preserves the world-format coating flags; byte 1 is reserved alignment storage.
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
            | 5 | 72 | 323 | 583..=589 | 596 | 616 | 634 // All Tree types (Forest, Mushroom, Palm, Gem, Sakura, Willow, Ash)
            | 11 // Open Door
            | 12 // Heart Crystal
            | 13 // Bottles / alchemy
            | 14 | 15 | 16 | 17 | 18 // Tables, Chairs, Anvils, Furnaces, Work Benches
            | 19 // Platforms (solid-top only)
            | 20 // Saplings
            | 21 | 467 // Chests
            | 24 // Corrupt plants
            | 26 // Demon / Crimson Altar
            | 27 // Sunflower
            | 28 // Pots
            | 31 // Shadow Orb / Crimson Heart
            | 32 | 51 | 52 | 61 | 62 | 69 | 71 | 73 | 74 | 80 | 82 | 83 | 84 // Vines, Cobwebs, Tall plants, Thorns, Cactus, Herbs
            | 33 | 34 | 35 | 36 | 42 | 49 | 50 // Candles, Chandeliers, Lanterns, Books
            | 77 | 79 | 81 | 85..=106 | 114 | 129 | 132..=138 | 141..=144 // Furniture, Statues, Banners, Tinkerer's Workshop, Crystal Shards, Hardmode Forge/Anvil, Mechanisms & Pumps
            | 165 | 167 | 178 | 184 | 185 | 186 | 187 // Stalactites, Ambient rocks, bushes & piles
            | 213 | 215 | 219 | 220 | 227 | 228 | 231 | 233 | 236 | 237 | 238 | 240..=246 // Rope, Campfires, Solidifier, Dye plants, Dye Vat, Larva, Life Fruit, Lihzahrd Altar, Plantera's Bulb, Trophies/Paintings
            | 314 | 324 | 349 | 354 | 355 | 372..=377 | 380 | 382 | 405 // Minecart Track, Peace Candle, Beach shells, Statues, Water drips, Planter Boxes, Vines, Fireplace
            | 443 | 444 | 461 | 469 | 484 | 485 | 488 | 506 // Geysers, Bee hives, Rolling cacti, Potted plants
            | 518 | 519 | 528..=530 | 549 | 571 | 597 | 617 | 637 | 646 // Lily pads, Cattails, Oasis plants, Relics, Bamboo, Pylons, Shadow Candle
        )
    }

    /// Returns true if this tile provides a top surface (`tileSolidTop`) that entities or
    /// tabletop objects can rest on, covering all 80 canonical Terraria 1.4.5.0 top-solid tiles
    /// (Platforms, Planter Boxes, Tables, Work Benches, Anvils, Bookcases, Dressers, Pianos,
    /// Metal Bars, Fishing Crates, Fireplaces, and Critter Cages).
    #[inline]
    pub fn is_solid_top(&self) -> bool {
        self.is_active()
            && !self.is_in_active()
            && crate::tile_flags_catalog::tile_flag_is_solid_top(self.tile_id)
    }

    /// Returns true if this tile can support floor-standing furniture (solid blocks, Platforms,
    /// or Planter Boxes) with an unsloped top face.
    #[inline]
    pub fn supports_floor_furniture(&self) -> bool {
        self.slope() == SlopeType::None
            && (self.is_solid()
                || (self.is_active() && !self.is_in_active() && matches!(self.tile_id, 19 | 380)))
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

    #[inline]
    pub fn set_wire_green(&mut self, wire: bool) {
        if wire {
            self.wire_flags |= 0b0010;
        } else {
            self.wire_flags &= !0b0010;
        }
    }

    #[inline]
    pub fn set_wire_blue(&mut self, wire: bool) {
        if wire {
            self.wire_flags |= 0b0100;
        } else {
            self.wire_flags &= !0b0100;
        }
    }

    #[inline]
    pub fn set_wire_yellow(&mut self, wire: bool) {
        if wire {
            self.wire_flags |= 0b1000;
        } else {
            self.wire_flags &= !0b1000;
        }
    }

    #[inline]
    pub fn has_actuator(&self) -> bool {
        (self.flags & TileFlags::ACTUATOR) != 0
    }

    #[inline]
    pub fn set_actuator(&mut self, actuator: bool) {
        if actuator {
            self.flags |= TileFlags::ACTUATOR;
        } else {
            self.flags &= !TileFlags::ACTUATOR;
        }
    }

    /// Returns true if Echo Coating (`flags4 & 0x02`) is applied to the foreground block.
    #[inline]
    pub fn invisible_block(&self) -> bool {
        (self._padding[0] & 0x02) != 0
    }

    /// Sets or clears Echo Coating (`flags4 & 0x02`) on the foreground block.
    #[inline]
    pub fn set_invisible_block(&mut self, invisible: bool) {
        if invisible {
            self._padding[0] |= 0x02;
        } else {
            self._padding[0] &= !0x02;
        }
    }

    /// Returns true if Echo Coating (`flags4 & 0x04`) is applied to the background wall.
    #[inline]
    pub fn invisible_wall(&self) -> bool {
        (self._padding[0] & 0x04) != 0
    }

    /// Sets or clears Echo Coating (`flags4 & 0x04`) on the background wall.
    #[inline]
    pub fn set_invisible_wall(&mut self, invisible: bool) {
        if invisible {
            self._padding[0] |= 0x04;
        } else {
            self._padding[0] &= !0x04;
        }
    }

    /// Returns true if Illuminant Coating (`flags4 & 0x08`) is applied to the foreground block.
    #[inline]
    pub fn fullbright_block(&self) -> bool {
        (self._padding[0] & 0x08) != 0
    }

    /// Sets or clears Illuminant Coating (`flags4 & 0x08`) on the foreground block.
    #[inline]
    pub fn set_fullbright_block(&mut self, fullbright: bool) {
        if fullbright {
            self._padding[0] |= 0x08;
        } else {
            self._padding[0] &= !0x08;
        }
    }

    /// Returns true if Illuminant Coating (`flags4 & 0x10`) is applied to the background wall.
    #[inline]
    pub fn fullbright_wall(&self) -> bool {
        (self._padding[0] & 0x10) != 0
    }

    /// Sets or clears Illuminant Coating (`flags4 & 0x10`) on the background wall.
    #[inline]
    pub fn set_fullbright_wall(&mut self, fullbright: bool) {
        if fullbright {
            self._padding[0] |= 0x10;
        } else {
            self._padding[0] &= !0x10;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platforms_and_non_solid_furniture_are_excluded_from_is_solid_while_bars_remain_solid() {
        for non_solid in [19u16, 114, 372, 380, 405] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = non_solid;
            assert!(!tile.is_solid(), "Tile {non_solid} must not be solid");
        }

        let mut platform = Tile::EMPTY;
        platform.set_active(true);
        platform.tile_id = TileId::PLATFORMS.0;
        assert!(!platform.is_solid());
        assert!(platform.is_solid_top());
        assert!(platform.supports_floor_furniture());
        platform.set_in_active(true);
        assert!(!platform.is_solid_top());
        assert!(!platform.supports_floor_furniture());

        let mut bar = Tile::EMPTY;
        bar.set_active(true);
        bar.tile_id = 239;
        assert!(bar.is_solid());
        assert!(bar.is_solid_top());

        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        assert!(stone.is_solid());
        assert!(stone.supports_floor_furniture());
        stone.set_slope(SlopeType::HalfBrick);
        assert!(!stone.supports_floor_furniture());
    }

    #[test]
    fn test_m11_solid_and_non_solid_tile_rules() {
        for non_solid in [69u16, 86, 114, 220, 228, 231, 243] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = non_solid;
            assert!(!tile.is_solid(), "Tile {non_solid} must be non-solid");
        }
        for solid in [225u16, 229, 230, 383] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = solid;
            assert!(tile.is_solid(), "Tile {solid} must be solid");
        }
    }

    #[test]
    fn test_m12_solid_and_non_solid_tile_rules() {
        for non_solid in [77u16, 133, 134] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = non_solid;
            assert!(!tile.is_solid(), "Tile {non_solid} must be non-solid");
        }
        for solid in [58u16, 107, 108, 109, 111, 112, 117, 221, 222, 223] {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = solid;
            assert!(tile.is_solid(), "Tile {solid} must be solid");
        }
    }

    #[test]
    fn test_m13_wire_and_actuator_flags() {
        let mut tile = Tile::EMPTY;
        assert!(!tile.has_wire_red());
        assert!(!tile.has_wire_green());
        assert!(!tile.has_wire_blue());
        assert!(!tile.has_wire_yellow());
        assert!(!tile.has_actuator());

        tile.set_wire_red(true);
        tile.set_wire_green(true);
        tile.set_wire_blue(true);
        tile.set_wire_yellow(true);
        tile.set_actuator(true);

        assert!(tile.has_wire_red());
        assert!(tile.has_wire_green());
        assert!(tile.has_wire_blue());
        assert!(tile.has_wire_yellow());
        assert!(tile.has_actuator());
        assert_eq!(tile.wire_flags, 0b1111);
        assert_eq!(tile.flags & TileFlags::ACTUATOR, TileFlags::ACTUATOR);

        tile.set_wire_red(false);
        tile.set_wire_blue(false);
        tile.set_actuator(false);
        assert!(!tile.has_wire_red());
        assert!(tile.has_wire_green());
        assert!(!tile.has_wire_blue());
        assert!(tile.has_wire_yellow());
        assert!(!tile.has_actuator());
        assert_eq!(tile.wire_flags, 0b1010);
    }

    #[test]
    fn test_coating_flags_and_non_solid_overhaul_tiles() {
        let mut tile = Tile::EMPTY;
        assert!(!tile.invisible_block());
        assert!(!tile.invisible_wall());
        assert!(!tile.fullbright_block());
        assert!(!tile.fullbright_wall());

        tile.set_invisible_block(true);
        tile.set_invisible_wall(true);
        tile.set_fullbright_block(true);
        tile.set_fullbright_wall(true);
        assert_eq!(tile._padding[0], 0x1e);
        assert!(tile.invisible_block());
        assert!(tile.invisible_wall());
        assert!(tile.fullbright_block());
        assert!(tile.fullbright_wall());

        tile.set_fullbright_block(false);
        tile.set_invisible_wall(false);
        assert_eq!(tile._padding[0], 0x12);
        assert!(!tile.fullbright_block());
        assert!(!tile.invisible_wall());
        assert!(tile.invisible_block());
        assert!(tile.fullbright_wall());

        for non_solid in [129u16, 236, 238, 597] {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = non_solid;
            assert!(!t.is_solid(), "Tile {non_solid} must be non-solid");
        }
    }
}
