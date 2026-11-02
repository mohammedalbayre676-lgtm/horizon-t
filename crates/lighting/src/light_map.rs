//! 2D Lightmap grid storing RGB floating-point values for smooth bilinear sampling.

use terraria_core::prelude::TilePos;

/// RGB floating-point light value per tile [0.0..1.0].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LightColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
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
}
