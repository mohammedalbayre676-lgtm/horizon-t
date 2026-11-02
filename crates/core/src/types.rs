//! Core domain types and enumerations.

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Half-brick and slope variations for Terraria tile collision geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum SlopeType {
    #[default]
    None = 0,
    HalfBrick = 1,
    SlopeDownRight = 2,
    SlopeDownLeft = 3,
    SlopeUpRight = 4,
    SlopeUpLeft = 5,
}

impl SlopeType {
    #[inline]
    pub fn is_slope(&self) -> bool {
        matches!(
            self,
            Self::SlopeDownRight | Self::SlopeDownLeft | Self::SlopeUpRight | Self::SlopeUpLeft
        )
    }

    #[inline]
    pub fn is_half_brick(&self) -> bool {
        matches!(self, Self::HalfBrick)
    }
}

/// Liquid kinds present in Terraria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum LiquidType {
    #[default]
    None = 0,
    Water = 1,
    Lava = 2,
    Honey = 3,
    Shimmer = 4,
}

/// Facing direction (horizontal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(i8)]
pub enum Direction {
    Left = -1,
    #[default]
    Right = 1,
}

impl Direction {
    #[inline]
    pub fn as_f32(self) -> f32 {
        self as i8 as f32
    }

    #[inline]
    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// 2D Axis-Aligned Bounding Box (AABB) in world pixel space.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct AABB {
    pub min: Vec2,
    pub max: Vec2,
}

impl AABB {
    #[inline]
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    #[inline]
    pub fn from_pos_size(pos: Vec2, size: Vec2) -> Self {
        Self {
            min: pos,
            max: pos + size,
        }
    }

    #[inline]
    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    #[inline]
    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    #[inline]
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    #[inline]
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    #[inline]
    pub fn intersects(&self, other: &Self) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
    }

    #[inline]
    pub fn contains_point(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    #[inline]
    pub fn expanded(&self, margin: Vec2) -> Self {
        Self {
            min: self.min - margin,
            max: self.max + margin,
        }
    }
}

/// RGB 8-bit color tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Color3b {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color3b {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    #[inline]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}
