//! 2D Lightmap grid storing RGB floating-point values for smooth bilinear sampling.

use terraria_core::prelude::TilePos;

/// RGB floating-point light value per tile [0.0..1.0].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LightColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

/// Dim cyan: normalized #9FEFFF at 32% intensity (mean brightness 27.33%).
pub const SHADOW_CANDLE_LIGHT: LightColor = LightColor {
    r: 0.2,
    g: 0.3,
    b: 0.32,
};

/// Water Candle (Tile 49 / Item 148): blue flame glow that persists underwater.
pub const WATER_CANDLE_LIGHT: LightColor = LightColor {
    r: 0.2,
    g: 0.45,
    b: 1.0,
};

/// Peace Candle (Tile 372 / Item 3114): warm pink/rose flame glow.
pub const PEACE_CANDLE_LIGHT: LightColor = LightColor {
    r: 1.0,
    g: 0.45,
    b: 0.7,
};

/// Standard Candle (Tile 33 / Item 105): warm amber flame glow.
pub const CANDLE_LIGHT: LightColor = LightColor {
    r: 1.0,
    g: 0.78,
    b: 0.45,
};

/// Honey Liquid: warm amber/gold glow.
pub const HONEY_LIGHT: LightColor = LightColor {
    r: 0.60,
    g: 0.45,
    b: 0.10,
};

/// Jungle Spores (Tile 61, style 8 / frame_x == 144): soft chartreuse/yellow-green glow.
pub const JUNGLE_SPORES_LIGHT: LightColor = LightColor {
    r: 0.35,
    g: 0.80,
    b: 0.45,
};

/// Magiluminescence (Item 5107): warm white/gold light.
pub const MAGILUMINESCENCE_LIGHT: LightColor = LightColor {
    r: 0.90,
    g: 0.82,
    b: 0.65,
};

/// Blood Moon ambient night daylight: subtle crimson/reddish tint.
pub const BLOOD_MOON_NIGHT_LIGHT: LightColor = LightColor {
    r: 0.25,
    g: 0.05,
    b: 0.06,
};

/// Deerclops active atmospheric daylight: cold desaturated icy cyan-gray.
pub const DEERCLOPS_ATMOSPHERE_LIGHT: LightColor = LightColor {
    r: 0.55,
    g: 0.62,
    b: 0.70,
};

/// Hellstone (Tile 58 / Item 174): warm fiery orange-red glow.
pub const HELLSTONE_LIGHT: LightColor = LightColor {
    r: 0.55,
    g: 0.25,
    b: 0.08,
};

/// Hellforge (Tile 77 / Item 346): warm orange-red forge glow.
pub const HELLFORGE_LIGHT: LightColor = LightColor {
    r: 0.75,
    g: 0.45,
    b: 0.25,
};

/// Cobalt Ore (Tile 107 / Item 364): vibrant blue shimmer.
pub const COBALT_ORE_LIGHT: LightColor = LightColor {
    r: 0.12,
    g: 0.25,
    b: 0.60,
};

/// Palladium Ore (Tile 221 / Item 1104): warm orange-amber shimmer.
pub const PALLADIUM_ORE_LIGHT: LightColor = LightColor {
    r: 0.55,
    g: 0.30,
    b: 0.08,
};

/// Mythril Ore (Tile 108 / Item 365): teal/aquamarine shimmer.
pub const MYTHRIL_ORE_LIGHT: LightColor = LightColor {
    r: 0.15,
    g: 0.45,
    b: 0.35,
};

/// Orichalcum Ore (Tile 222 / Item 1105): vibrant magenta/pink shimmer.
pub const ORICHALCUM_ORE_LIGHT: LightColor = LightColor {
    r: 0.50,
    g: 0.15,
    b: 0.45,
};

/// Adamantite Ore (Tile 111 / Item 366): deep crimson/red shimmer.
pub const ADAMANTITE_ORE_LIGHT: LightColor = LightColor {
    r: 0.50,
    g: 0.10,
    b: 0.15,
};

/// Titanium Ore (Tile 223 / Item 1106): silver/cyan-white shimmer.
pub const TITANIUM_ORE_LIGHT: LightColor = LightColor {
    r: 0.35,
    g: 0.40,
    b: 0.45,
};

/// Underworld ambient daylight / floor color: warm reddish-orange ambient glow.
pub const UNDERWORLD_AMBIENT_LIGHT: LightColor = LightColor {
    r: 0.35,
    g: 0.16,
    b: 0.08,
};

/// Authentic Terraria 1.4.5.0 `LightMap` decay factor through open air.
pub const DECAY_AIR: f32 = 0.91;

/// Authentic Terraria 1.4.5.0 `LightMap` decay factor through opaque solid blocks.
pub const DECAY_SOLID: f32 = 0.56;

/// Authentic Terraria 1.4.5.0 `LightMap` decay factor through Cracked Dungeon Bricks (`481..=483`).
pub const DECAY_CRACKED_BRICK: f32 = 0.80;

/// Authentic Terraria 1.4.5.0 per-channel RGB decay through water (`(0.88, 0.96, 1.015) * 0.91`),
/// producing the signature blue-cyan underwater tint.
pub const DECAY_WATER_RGB: (f32, f32, f32) =
    (0.88 * DECAY_AIR, 0.96 * DECAY_AIR, 1.015 * DECAY_AIR);

/// Authentic Terraria 1.4.5.0 per-channel RGB decay through honey (`(0.75, 0.70, 0.60) * 0.91`),
/// producing the warm amber underwater honey tint.
pub const DECAY_HONEY_RGB: (f32, f32, f32) = (0.75 * DECAY_AIR, 0.70 * DECAY_AIR, 0.60 * DECAY_AIR);

/// Crystal Heart / Life Crystal (`Tile 12`): pulsing pink-crimson glow.
pub const CRYSTAL_HEART_LIGHT: LightColor = LightColor {
    r: 0.75,
    g: 0.22,
    b: 0.42,
};

/// Glowing Mushroom Grass (`Tile 70`): bioluminescent deep blue glow.
pub const MUSHROOM_GRASS_LIGHT: LightColor = LightColor {
    r: 0.15,
    g: 0.35,
    b: 0.85,
};

/// Life Fruit (`Tile 236`): warm golden-lime Hardmode jungle glow.
pub const LIFE_FRUIT_LIGHT: LightColor = LightColor {
    r: 0.60,
    g: 0.75,
    b: 0.20,
};

/// Plantera's Bulb (`Tile 238`): vivid magenta-pink beacon glow.
pub const PLANTERA_BULB_LIGHT: LightColor = LightColor {
    r: 0.85,
    g: 0.30,
    b: 0.70,
};

/// Chlorophyte Ore (`Tile 211`): subtle emerald-green shimmer.
pub const CHLOROPHYTE_ORE_LIGHT: LightColor = LightColor {
    r: 0.18,
    g: 0.65,
    b: 0.22,
};

/// Crystal Shards (`Tile 129`): shimmering Hallowed crystal glow.
pub const CRYSTAL_SHARD_LIGHT: LightColor = LightColor {
    r: 0.55,
    g: 0.35,
    b: 0.85,
};

/// Shadow Orb (`Tile 31`, style 0): ominous violet glow.
pub const SHADOW_ORB_LIGHT: LightColor = LightColor {
    r: 0.55,
    g: 0.25,
    b: 0.80,
};

/// Crimson Heart (`Tile 31`, style 1): pulsing crimson glow.
pub const CRIMSON_HEART_LIGHT: LightColor = LightColor {
    r: 0.80,
    g: 0.22,
    b: 0.22,
};

/// Demon Altar (`Tile 26`, style 0): dim violet aura.
pub const DEMON_ALTAR_LIGHT: LightColor = LightColor {
    r: 0.40,
    g: 0.22,
    b: 0.55,
};

/// Crimson Altar (`Tile 26`, style 1): dim crimson aura.
pub const CRIMSON_ALTAR_LIGHT: LightColor = LightColor {
    r: 0.60,
    g: 0.18,
    b: 0.18,
};

/// Lit Campfire (`Tile 215`): warm orange firelight.
pub const CAMPFIRE_LIGHT: LightColor = LightColor {
    r: 0.95,
    g: 0.65,
    b: 0.30,
};

/// Teleportation Pylon (`Tile 597`): bright crystal-cyan glow.
pub const PYLON_LIGHT: LightColor = LightColor {
    r: 0.45,
    g: 0.75,
    b: 0.95,
};

/// Returns true if the given Terraria 1.4.5.0 Torch style (`frame_y / 22`) stays lit underwater.
/// Waterproof styles: Cursed (`8`), Ichor (`11`), Coral (`17`), and Aether/Shimmer (`23`).
#[inline]
pub const fn is_torch_waterproof(style: i16) -> bool {
    matches!(style, 8 | 11 | 17 | 23)
}

/// Returns the authentic Terraria 1.4.5.0 RGB light emission for all 24 Torch styles (`0..=23`),
/// clamped to `[0.0, 1.0]`.
#[inline]
pub fn torch_light_color(style: i16) -> LightColor {
    let (r, g, b): (f32, f32, f32) = match style {
        0 => (1.0, 0.95, 0.80),   // Regular
        1 => (0.0, 0.1, 1.3),     // Blue (clamped to 1.0)
        2 => (1.0, 0.1, 0.1),     // Red
        3 => (0.0, 1.0, 0.1),     // Green
        4 => (0.9, 0.0, 0.9),     // Purple
        5 => (1.0, 1.0, 1.0),     // White
        6 => (0.9, 0.9, 0.0),     // Yellow
        7 => (0.5, 0.3, 0.85),    // Demon
        8 => (0.85, 1.0, 0.7),    // Cursed (waterproof)
        9 => (0.7, 0.85, 1.0),    // Ice
        10 => (1.0, 0.5, 0.0),    // Orange
        11 => (1.0, 1.0, 0.7),    // Ichor (waterproof)
        12 => (0.75, 1.0, 1.0),   // Ultrabright
        13 => (0.75, 0.55, 0.95), // Bone
        14 => (0.95, 0.85, 1.0),  // Rainbow
        15 => (1.0, 0.0, 1.0),    // Pink
        16 => (1.0, 0.85, 0.55),  // Desert
        17 => (0.25, 1.0, 0.85),  // Coral (waterproof)
        18 => (0.75, 0.35, 1.0),  // Corrupt
        19 => (1.0, 0.25, 0.30),  // Crimson
        20 => (1.0, 0.65, 0.95),  // Hallowed
        21 => (0.65, 1.0, 0.25),  // Jungle
        22 => (0.35, 0.55, 1.0),  // Mushroom
        23 => (0.75, 0.55, 1.0),  // Aether / Shimmer (waterproof)
        _ => (1.0, 0.95, 0.80),   // Fallback to Regular Torch
    };
    LightColor::new(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

impl LightColor {
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    };

    #[inline]
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    #[inline]
    pub fn max_component(&self) -> f32 {
        self.r.max(self.g).max(self.b)
    }

    #[inline]
    pub fn component_max(self, other: Self) -> Self {
        Self {
            r: self.r.max(other.r),
            g: self.g.max(other.g),
            b: self.b.max(other.b),
        }
    }
}

/// Bounded rectangular lightmap grid covering active viewport with borders.
pub struct LightMap {
    pub min_tile: TilePos,
    pub width: usize,
    pub height: usize,
    pub values: Vec<LightColor>,
}

impl LightMap {
    pub fn new(min_tile: TilePos, width: usize, height: usize) -> Self {
        Self {
            min_tile,
            width,
            height,
            values: vec![LightColor::BLACK; width * height],
        }
    }

    #[inline]
    pub fn in_bounds(&self, pos: TilePos) -> bool {
        let lx = pos.x - self.min_tile.x;
        let ly = pos.y - self.min_tile.y;
        lx >= 0 && (lx as usize) < self.width && ly >= 0 && (ly as usize) < self.height
    }

    #[inline]
    pub fn get(&self, pos: TilePos) -> LightColor {
        let lx = (pos.x - self.min_tile.x) as usize;
        let ly = (pos.y - self.min_tile.y) as usize;
        if lx < self.width && ly < self.height {
            self.values[ly * self.width + lx]
        } else {
            LightColor::BLACK
        }
    }

    #[inline]
    pub fn set(&mut self, pos: TilePos, color: LightColor) {
        let lx = (pos.x - self.min_tile.x) as usize;
        let ly = (pos.y - self.min_tile.y) as usize;
        if lx < self.width && ly < self.height {
            self.values[ly * self.width + lx] = color;
        }
    }

    pub fn clear(&mut self) {
        self.values.fill(LightColor::BLACK);
    }

    /// Injects a dynamic point light `[r, g, b]` (clamped to `[0.0, 1.0]`) into `tile_pos`
    /// using per-channel maximum blending so brighter existing light is preserved.
    #[inline]
    pub fn add_dynamic_light(&mut self, tile_pos: TilePos, rgb: [f32; 3]) {
        if !self.in_bounds(tile_pos) {
            return;
        }
        let color = LightColor::new(
            rgb[0].clamp(0.0, 1.0),
            rgb[1].clamp(0.0, 1.0),
            rgb[2].clamp(0.0, 1.0),
        );
        if color.max_component() <= 0.0 {
            return;
        }
        let existing = self.get(tile_pos);
        self.set(tile_pos, existing.component_max(color));
    }

    /// Applies subtle crimson/reddish ambient tint during active Blood Moon.
    pub fn apply_blood_moon_atmosphere(&mut self) {
        for color in &mut self.values {
            color.r = (color.r * 1.20).min(1.0);
            color.g *= 0.82;
            color.b *= 0.82;
        }
    }

    /// Applies cold, shadowy vignette/dimming when Deerclops is active.
    pub fn apply_deerclops_insanity(&mut self) {
        for color in &mut self.values {
            color.r *= 0.75;
            color.g *= 0.82;
            color.b *= 0.90;
        }
    }

    /// Applies icy blue frost vignette when freezing.
    pub fn apply_freezing_vignette(&mut self) {
        for color in &mut self.values {
            color.r *= 0.60;
            color.g *= 0.75;
            color.b *= 0.95;
        }
    }

    /// Applies warm reddish-orange ambient floor glow when in the Underworld.
    pub fn apply_underworld_atmosphere(&mut self) {
        for color in &mut self.values {
            color.r = (color.r * 1.25).clamp(0.18, 1.0);
            color.g = (color.g * 0.90).max(0.08);
            color.b = (color.b * 0.70).max(0.04);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn test_m11_light_constants_and_atmospheric_adjustments() {
        assert!(HONEY_LIGHT.r > HONEY_LIGHT.g && HONEY_LIGHT.g > HONEY_LIGHT.b);
        assert!(
            JUNGLE_SPORES_LIGHT.g > JUNGLE_SPORES_LIGHT.b
                && JUNGLE_SPORES_LIGHT.b > JUNGLE_SPORES_LIGHT.r
        );
        assert!(MAGILUMINESCENCE_LIGHT.r > 0.85 && MAGILUMINESCENCE_LIGHT.b > 0.6);
        assert!(BLOOD_MOON_NIGHT_LIGHT.r > BLOOD_MOON_NIGHT_LIGHT.g * 4.0);

        let mut map = LightMap::new(TilePos::new(0, 0), 4, 4);
        let pos = TilePos::new(1, 1);
        let base = LightColor::new(0.5, 0.5, 0.5);
        map.set(pos, base);

        map.apply_blood_moon_atmosphere();
        let bm = map.get(pos);
        assert!(bm.r > base.r);
        assert!(bm.g < base.g && bm.b < base.b);

        map.set(pos, base);
        map.apply_deerclops_insanity();
        let dc = map.get(pos);
        assert!(dc.r < base.r && dc.g < base.g && dc.b < base.b);
        assert!(dc.b > dc.r); // shifted cooler/cyan-gray

        map.set(pos, base);
        map.apply_freezing_vignette();
        let fz = map.get(pos);
        assert!(fz.r < dc.r && fz.b > fz.g && fz.g > fz.r);
    }

    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn test_m12_underworld_and_hardmode_ore_light_constants() {
        assert!(HELLSTONE_LIGHT.r > HELLSTONE_LIGHT.g && HELLSTONE_LIGHT.g > HELLSTONE_LIGHT.b);
        assert!(HELLFORGE_LIGHT.r > HELLFORGE_LIGHT.g && HELLFORGE_LIGHT.g > HELLFORGE_LIGHT.b);
        assert!(COBALT_ORE_LIGHT.b > COBALT_ORE_LIGHT.g && COBALT_ORE_LIGHT.g > COBALT_ORE_LIGHT.r);
        assert!(
            PALLADIUM_ORE_LIGHT.r > PALLADIUM_ORE_LIGHT.g
                && PALLADIUM_ORE_LIGHT.g > PALLADIUM_ORE_LIGHT.b
        );
        assert!(
            MYTHRIL_ORE_LIGHT.g > MYTHRIL_ORE_LIGHT.b && MYTHRIL_ORE_LIGHT.b > MYTHRIL_ORE_LIGHT.r
        );
        assert!(
            ORICHALCUM_ORE_LIGHT.r > ORICHALCUM_ORE_LIGHT.g
                && ORICHALCUM_ORE_LIGHT.b > ORICHALCUM_ORE_LIGHT.g
        );
        assert!(
            ADAMANTITE_ORE_LIGHT.r > ADAMANTITE_ORE_LIGHT.b
                && ADAMANTITE_ORE_LIGHT.b > ADAMANTITE_ORE_LIGHT.g
        );
        assert!(
            TITANIUM_ORE_LIGHT.b >= TITANIUM_ORE_LIGHT.g
                && TITANIUM_ORE_LIGHT.g >= TITANIUM_ORE_LIGHT.r
        );
        assert!(
            UNDERWORLD_AMBIENT_LIGHT.r > UNDERWORLD_AMBIENT_LIGHT.g
                && UNDERWORLD_AMBIENT_LIGHT.g > UNDERWORLD_AMBIENT_LIGHT.b
        );

        let mut map = LightMap::new(TilePos::new(0, 0), 4, 4);
        let pos = TilePos::new(1, 1);
        map.set(pos, LightColor::BLACK);

        map.apply_underworld_atmosphere();
        let uw = map.get(pos);
        // Floor glow elevates pitch black to warm reddish-orange
        assert!(uw.r >= 0.18 && uw.g >= 0.08 && uw.b >= 0.04);
        assert!(uw.r > uw.g && uw.g > uw.b);

        // Pre-lit area receives warm red boost and adjusted green/blue
        let base = LightColor::new(0.4, 0.4, 0.4);
        map.set(pos, base);
        map.apply_underworld_atmosphere();
        let uw_lit = map.get(pos);
        assert!(uw_lit.r > base.r);
        assert!(uw_lit.g < base.g && uw_lit.b < base.b);
    }
}
