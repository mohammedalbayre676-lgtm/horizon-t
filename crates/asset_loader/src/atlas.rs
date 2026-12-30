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
        // Malformed or unsupported saved frames must never sample another atlas entry.
        let fw = frame_w.min(self.width);
        let fh = frame_h.min(self.height);
        let fx = (self.pixel_x + frame_x.clamp(0, (self.width - fw) as i32) as u32) as f32;
        let fy = (self.pixel_y + frame_y.clamp(0, (self.height - fh) as i32) as u32) as f32;
        let fw = fw as f32;
        let fh = fh as f32;
        // Sampling frame boundaries can select the transparent two-pixel stride
        // at fractional camera positions. Keep both endpoints on texel centers.
        let inset_x = (fw * 0.5).min(0.5);
        let inset_y = (fh * 0.5).min(0.5);

        [
            (fx + inset_x) / atlas_w,
            (fy + inset_y) / atlas_h,
            (fx + fw - inset_x) / atlas_w,
            (fy + fh - inset_y) / atlas_h,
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
    pub const DEFAULT_SIZE: u32 = 8192;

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

    /// Rebuild before GPU upload, retaining every existing texture. Old UVs become
    /// invalid only after the complete replacement has successfully fitted.
    pub fn repack_with(&mut self, additions: Vec<(String, RgbaTexture)>) -> Result<(), AtlasError> {
        let mut textures = Vec::with_capacity(self.entries.len() + additions.len());
        for (name, rect) in &self.entries {
            if name == "__white__" {
                continue;
            }
            let mut pixels = Vec::with_capacity((rect.width * rect.height * 4) as usize);
            for row in 0..rect.height {
                let start = (((rect.pixel_y + row) * self.width + rect.pixel_x) * 4) as usize;
                pixels.extend_from_slice(&self.pixels[start..start + (rect.width * 4) as usize]);
            }
            textures.push((
                name.clone(),
                RgbaTexture::new(rect.width, rect.height, pixels),
            ));
        }
        for (name, texture) in additions {
            if name != "__white__" && !self.entries.contains_key(&name) {
                textures.push((name, texture));
            }
        }
        textures.sort_by(|(a_name, a), (b_name, b)| {
            b.height
                .max(b.width)
                .cmp(&a.height.max(a.width))
                .then_with(|| {
                    (u64::from(b.width) * u64::from(b.height))
                        .cmp(&(u64::from(a.width) * u64::from(a.height)))
                })
                .then_with(|| a_name.cmp(b_name))
        });
        let mut packed = Self::new(self.width);
        for (name, texture) in &textures {
            packed.insert(name, texture)?;
        }
        *self = packed;
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&AtlasRect> {
        self.entries.get(name)
    }

    pub fn white_rect(&self) -> AtlasRect {
        *self.entries.get("__white__").unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repacking_preserves_pixels_white_texels_and_atomic_failure() {
        let mut atlas = TextureAtlas::new(128);
        let pixels: Vec<_> = (0..36 * 20 * 4).map(|i| (i % 251) as u8).collect();
        atlas
            .insert("pattern", &RgbaTexture::new(36, 20, pixels.clone()))
            .unwrap();
        atlas
            .repack_with(vec![(
                "tall".into(),
                RgbaTexture::new(20, 80, vec![127; 20 * 80 * 4]),
            )])
            .unwrap();
        let r = *atlas.get("pattern").unwrap();
        for row in 0..20usize {
            let start = ((r.pixel_y as usize + row) * 128 + r.pixel_x as usize) * 4;
            assert_eq!(
                &atlas.pixels[start..start + 36 * 4],
                &pixels[row * 36 * 4..(row + 1) * 36 * 4]
            );
        }
        assert_eq!(&atlas.pixels[..16 * 4], &[255; 16 * 4]);
        let saved_pixels = atlas.pixels.clone();
        let saved_entries = atlas.entries.clone();
        assert!(atlas
            .repack_with(vec![(
                "too_large".into(),
                RgbaTexture::new(128, 128, vec![0; 128 * 128 * 4])
            )])
            .is_err());
        assert_eq!(atlas.pixels, saved_pixels);
        assert_eq!(atlas.entries, saved_entries);
    }

    #[test]
    fn invalid_frames_never_sample_neighboring_atlas_assets() {
        let mut atlas = TextureAtlas::new(128);
        let r = atlas
            .insert("small", &RgbaTexture::new(32, 32, vec![255; 32 * 32 * 4]))
            .unwrap();
        for (x, y, w, h) in [
            (-100, -20, 16, 16),
            (1000, 1000, 16, 16),
            (20, 20, 100, 100),
        ] {
            let uv = r.sub_uv(x, y, w, h, 128.0, 128.0);
            assert!(uv[0] >= r.u0 && uv[1] >= r.v0);
            assert!(uv[2] <= r.u1 && uv[3] <= r.v1);
        }
        assert_eq!(
            r.sub_uv(0, 0, 32, 32, 128.0, 128.0),
            [
                (r.pixel_x as f32 + 0.5) / 128.0,
                (r.pixel_y as f32 + 0.5) / 128.0,
                (r.pixel_x as f32 + 31.5) / 128.0,
                (r.pixel_y as f32 + 31.5) / 128.0
            ]
        );
    }

    #[test]
    fn frame_endpoints_never_select_the_neighboring_stride_padding() {
        let mut atlas = TextureAtlas::new(128);
        let rect = atlas
            .insert("tiles", &RgbaTexture::new(36, 36, vec![255; 36 * 36 * 4]))
            .unwrap();
        let uv = rect.sub_uv(18, 18, 16, 16, 128.0, 128.0);
        for step in 0..=100 {
            let t = step as f32 / 100.0;
            let x = ((uv[0] + (uv[2] - uv[0]) * t) * 128.0).floor() as u32;
            let y = ((uv[1] + (uv[3] - uv[1]) * t) * 128.0).floor() as u32;
            assert!((rect.pixel_x + 18..rect.pixel_x + 34).contains(&x));
            assert!((rect.pixel_y + 18..rect.pixel_y + 34).contains(&y));
        }
        let single = rect.sub_uv(0, 0, 1, 1, 128.0, 128.0);
        assert_eq!(single[0], single[2]);
        assert_eq!(single[1], single[3]);
    }
}
