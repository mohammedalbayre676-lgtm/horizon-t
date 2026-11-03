//! Dynamic 2D Texture Atlas for packing individual Terraria sprite sheets into a single GPU texture.

use std::collections::HashMap;
use thiserror::Error;

use crate::texture::RgbaTexture;

#[derive(Error, Debug)]
pub enum AtlasError {
    #[error("Atlas is full: cannot fit texture of size {0}x{1}")]
    AtlasFull(u32, u32),
}

/// Normalized UV sub-rectangle on the atlas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasRect {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub pixel_x: u32,
    pub pixel_y: u32,
    pub width: u32,
    pub height: u32,
}

impl AtlasRect {
    /// Computes the exact sub-UV coordinates for a specific (frame_x, frame_y, frame_w, frame_h)
    /// within this allocated texture.
    #[inline]
    pub fn sub_uv(
        &self,
        frame_x: i32,
        frame_y: i32,
        frame_w: u32,
        frame_h: u32,
        atlas_w: f32,
        atlas_h: f32,
    ) -> [f32; 4] {
        let fx = (self.pixel_x as i32 + frame_x).max(0) as f32;
        let fy = (self.pixel_y as i32 + frame_y).max(0) as f32;
        let fw = frame_w as f32;
        let fh = frame_h as f32;

        [
            fx / atlas_w,
            fy / atlas_h,
            (fx + fw) / atlas_w,
            (fy + fh) / atlas_h,
        ]
    }
}

#[derive(Debug, Clone, Copy)]
struct FreeRect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

/// Assembles multiple Terraria sprite sheets into a single unified 4096x4096 atlas
/// using a high-efficiency 2D Guillotine bin packer.
pub struct TextureAtlas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub entries: HashMap<String, AtlasRect>,
    free_rects: Vec<FreeRect>,
}

impl TextureAtlas {
    pub const DEFAULT_SIZE: u32 = 4096;

    pub fn new(size: u32) -> Self {
        let total_bytes = (size * size * 4) as usize;
        let mut pixels = vec![0u8; total_bytes];

        // Reserve top-left 16x16 as solid opaque white for untextured quad rendering
        for y in 0..16 {
            for x in 0..16 {
                let idx = ((y * size + x) * 4) as usize;
                pixels[idx] = 255; // R
                pixels[idx + 1] = 255; // G
                pixels[idx + 2] = 255; // B
                pixels[idx + 3] = 255; // A
            }
        }

        let mut entries = HashMap::new();
        let white_u0 = 0.5 / size as f32;
        let white_v0 = 0.5 / size as f32;
        let white_u1 = 15.5 / size as f32;
        let white_v1 = 15.5 / size as f32;

        entries.insert(
            "__white__".to_string(),
            AtlasRect {
                u0: white_u0,
                v0: white_v0,
                u1: white_u1,
                v1: white_v1,
                pixel_x: 0,
                pixel_y: 0,
                width: 16,
                height: 16,
            },
        );

        let free_rects = vec![
            FreeRect {
                x: 18,
                y: 0,
                w: size - 18,
                h: 18,
            },
            FreeRect {
                x: 0,
                y: 18,
                w: size,
                h: size - 18,
            },
        ];

        Self {
            width: size,
            height: size,
            pixels,
            entries,
            free_rects,
        }
    }

    /// Allocates and copies a texture into the atlas using Best Area Fit Guillotine split.
    pub fn insert(&mut self, name: &str, texture: &RgbaTexture) -> Result<AtlasRect, AtlasError> {
        if let Some(&existing) = self.entries.get(name) {
            return Ok(existing);
        }
        let pad = 2; // 2px gutter to prevent texture bleeding during filtering
        let req_w = texture.width + pad;
        let req_h = texture.height + pad;

        if req_w > self.width || req_h > self.height {
            return Err(AtlasError::AtlasFull(texture.width, texture.height));
        }

        // Find best fitting free rectangle (smallest remaining area)
        let mut best_idx = None;
        let mut min_waste = u64::MAX;

        for (i, r) in self.free_rects.iter().enumerate() {
            if r.w >= req_w && r.h >= req_h {
                let waste = (r.w as u64 * r.h as u64) - (req_w as u64 * req_h as u64);
                if waste < min_waste {
                    min_waste = waste;
                    best_idx = Some(i);
                }
            }
        }

        let best_idx = match best_idx {
            Some(idx) => idx,
            None => return Err(AtlasError::AtlasFull(texture.width, texture.height)),
        };

        let r = self.free_rects.remove(best_idx);
        let px = r.x;
        let py = r.y;

        // Guillotine split leftover area
        let right_w = r.w - req_w;
        let bottom_h = r.h - req_h;

        if right_w > bottom_h {
            if right_w > 0 {
                self.free_rects.push(FreeRect {
                    x: px + req_w,
                    y: py,
                    w: right_w,
                    h: r.h,
                });
            }
            if bottom_h > 0 {
                self.free_rects.push(FreeRect {
                    x: px,
                    y: py + req_h,
                    w: req_w,
                    h: bottom_h,
                });
            }
        } else {
            if right_w > 0 {
                self.free_rects.push(FreeRect {
                    x: px + req_w,
                    y: py,
                    w: right_w,
                    h: req_h,
                });
            }
            if bottom_h > 0 {
                self.free_rects.push(FreeRect {
                    x: px,
                    y: py + req_h,
                    w: r.w,
                    h: bottom_h,
                });
            }
        }

        // Copy RGBA pixels row by row
        for row in 0..texture.height {
            let src_start = (row * texture.width * 4) as usize;
            let src_end = src_start + (texture.width * 4) as usize;
            let dst_start = (((py + row) * self.width + px) * 4) as usize;
            let dst_end = dst_start + (texture.width * 4) as usize;

            if src_end <= texture.pixels.len() && dst_end <= self.pixels.len() {
                self.pixels[dst_start..dst_end]
                    .copy_from_slice(&texture.pixels[src_start..src_end]);
            }
        }

        let rect = AtlasRect {
            u0: px as f32 / self.width as f32,
            v0: py as f32 / self.height as f32,
            u1: (px + texture.width) as f32 / self.width as f32,
            v1: (py + texture.height) as f32 / self.height as f32,
            pixel_x: px,
            pixel_y: py,
            width: texture.width,
            height: texture.height,
        };

        self.entries.insert(name.to_string(), rect);
        Ok(rect)
    }

    pub fn get(&self, name: &str) -> Option<&AtlasRect> {
        self.entries.get(name)
    }

    pub fn white_rect(&self) -> AtlasRect {
        *self.entries.get("__white__").unwrap()
    }
}
