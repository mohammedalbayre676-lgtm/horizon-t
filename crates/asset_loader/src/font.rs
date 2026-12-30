//! Local ReLogic DynamicSpriteFont's first character page (Latin menu glyphs).
use crate::{
    texture::RgbaTexture,
    xnb::{XnbError, XnbReader},
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::{
    collections::HashMap,
    io::{Cursor, Read},
};

#[derive(Clone, Copy)]
pub struct FontGlyph {
    pub bounds: [i32; 4],
    pub crop: [i32; 4],
    pub kerning: [f32; 3],
}
pub struct NativeFont {
    pub glyphs: HashMap<char, FontGlyph>,
    pub line_spacing: i32,
    pub spacing: f32,
}
fn seven(c: &mut Cursor<&[u8]>) -> Result<usize, XnbError> {
    let mut n = 0usize;
    for shift in (0..35).step_by(7) {
        let b = c.read_u8()?;
        n |= usize::from(b & 127) << shift;
        if b < 128 {
            return Ok(n);
        }
    }
    Err(XnbError::UnexpectedEof)
}
fn character(c: &mut Cursor<&[u8]>) -> Result<char, XnbError> {
    let first = c.read_u8()?;
    let len = if first < 128 {
        1
    } else if first < 224 {
        2
    } else if first < 240 {
        3
    } else {
        4
    };
    let mut bytes = [first, 0, 0, 0];
    c.read_exact(&mut bytes[1..len])?;
    std::str::from_utf8(&bytes[..len])
        .ok()
        .and_then(|s| s.chars().next())
        .ok_or(XnbError::UnexpectedEof)
}
fn count(c: &mut Cursor<&[u8]>) -> Result<usize, XnbError> {
    seven(c)?; // List reader index.
    let n = c.read_u32::<LittleEndian>()? as usize;
    if n > 4096 {
        return Err(XnbError::UnexpectedEof);
    }
    Ok(n)
}
fn rectangles(c: &mut Cursor<&[u8]>) -> Result<Vec<[i32; 4]>, XnbError> {
    (0..count(c)?)
        .map(|_| {
            Ok([
                c.read_i32::<LittleEndian>()?,
                c.read_i32::<LittleEndian>()?,
                c.read_i32::<LittleEndian>()?,
                c.read_i32::<LittleEndian>()?,
            ])
        })
        .collect()
}
fn rgb565(v: u16) -> [u8; 3] {
    [
        (((v >> 11) & 31) * 255 / 31) as u8,
        (((v >> 5) & 63) * 255 / 63) as u8,
        ((v & 31) * 255 / 31) as u8,
    ]
}
fn dxt3(width: u32, height: u32, data: &[u8]) -> Result<Vec<u8>, XnbError> {
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err(XnbError::UnexpectedEof);
    }
    let mut rgba = vec![0; width as usize * height as usize * 4];
    let mut c = Cursor::new(data);
    for by in 0..height.div_ceil(4) {
        for bx in 0..width.div_ceil(4) {
            let alpha = c.read_u64::<LittleEndian>()?;
            let a = rgb565(c.read_u16::<LittleEndian>()?);
            let b = rgb565(c.read_u16::<LittleEndian>()?);
            let mut colors = [a, b, [0; 3], [0; 3]];
            for ch in 0..3 {
                colors[2][ch] = ((2 * u16::from(a[ch]) + u16::from(b[ch])) / 3) as u8;
                colors[3][ch] = ((u16::from(a[ch]) + 2 * u16::from(b[ch])) / 3) as u8;
            }
            let indices = c.read_u32::<LittleEndian>()?;
            for i in 0..16 {
                let x = bx * 4 + i % 4;
                let y = by * 4 + i / 4;
                if x < width && y < height {
                    let p = ((y * width + x) * 4) as usize;
                    rgba[p..p + 3].copy_from_slice(&colors[((indices >> (i * 2)) & 3) as usize]);
                    rgba[p + 3] = (((alpha >> (i * 4)) & 15) * 17) as u8;
                }
            }
        }
    }
    Ok(rgba)
}

pub fn read_menu_font(bytes: &[u8]) -> Result<(NativeFont, RgbaTexture), XnbError> {
    let payload = XnbReader::decompress_if_needed(bytes)?;
    let mut c = Cursor::new(payload.as_slice());
    let readers = seven(&mut c)?;
    if readers > 64 {
        return Err(XnbError::UnexpectedEof);
    }
    let mut names = Vec::new();
    for _ in 0..readers {
        let n = seven(&mut c)?;
        if n > 8192 {
            return Err(XnbError::UnexpectedEof);
        }
        let mut text = vec![0; n];
        c.read_exact(&mut text)?;
        names.push(String::from_utf8_lossy(&text).to_string());
        c.read_u32::<LittleEndian>()?;
    }
    seven(&mut c)?;
    let primary = seven(&mut c)?;
    if primary == 0
        || !names
            .get(primary - 1)
            .is_some_and(|s| s.contains("DynamicSpriteFontReader"))
    {
        return Err(XnbError::UnsupportedReader(
            "Expected DynamicSpriteFontReader".into(),
        ));
    }
    let spacing = c.read_f32::<LittleEndian>()?;
    let line_spacing = c.read_i32::<LittleEndian>()?;
    character(&mut c)?; // Default character.
    let pages = c.read_u32::<LittleEndian>()?;
    if pages == 0 {
        return Err(XnbError::UnexpectedEof);
    }
    seven(&mut c)?; // Texture reader.
    let format = c.read_i32::<LittleEndian>()?;
    let width = c.read_u32::<LittleEndian>()?;
    let height = c.read_u32::<LittleEndian>()?;
    let mips = c.read_u32::<LittleEndian>()?;
    if mips == 0 || mips > 16 {
        return Err(XnbError::UnexpectedEof);
    }
    let mut pixels = None;
    for level in 0..mips {
        let n = c.read_u32::<LittleEndian>()? as usize;
        if n > payload.len().saturating_sub(c.position() as usize) {
            return Err(XnbError::UnexpectedEof);
        }
        let start = c.position() as usize;
        if level == 0 {
            pixels = Some(match format {
                5 => dxt3(width, height, &payload[start..start + n])?,
                _ => return Err(XnbError::UnsupportedSurfaceFormat(format)),
            });
        }
        c.set_position((start + n) as u64);
    }
    let bounds = rectangles(&mut c)?;
    let crops = rectangles(&mut c)?;
    let chars: Vec<char> = (0..count(&mut c)?)
        .map(|_| character(&mut c))
        .collect::<Result<_, _>>()?;
    let kern: Vec<[f32; 3]> = (0..count(&mut c)?)
        .map(|_| {
            Ok([
                c.read_f32::<LittleEndian>()?,
                c.read_f32::<LittleEndian>()?,
                c.read_f32::<LittleEndian>()?,
            ])
        })
        .collect::<Result<_, XnbError>>()?;
    if bounds.len() != chars.len() || crops.len() != chars.len() || kern.len() != chars.len() {
        return Err(XnbError::UnexpectedEof);
    }
    let glyphs = chars
        .into_iter()
        .enumerate()
        .map(|(i, ch)| {
            (
                ch,
                FontGlyph {
                    bounds: bounds[i],
                    crop: crops[i],
                    kerning: kern[i],
                },
            )
        })
        .collect();
    Ok((
        NativeFont {
            glyphs,
            line_spacing,
            spacing,
        },
        RgbaTexture::new(width, height, pixels.ok_or(XnbError::UnexpectedEof)?),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_native_font_contains_usable_latin_metrics() {
        let Ok(root) = std::env::var("USERPROFILE") else {
            return;
        };
        let path = format!("{root}/Desktop/Terraria/Content/Fonts/Mouse_Text.xnb");
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let (font, texture) = read_menu_font(&bytes).expect("Installed font must decode");
        assert_eq!(
            texture.pixels.len(),
            texture.width as usize * texture.height as usize * 4
        );
        assert!(font.line_spacing > 0);
        for ch in "Single Player Settings".chars() {
            let g = font.glyphs.get(&ch).expect("Menu glyph");
            assert!(g.kerning.iter().all(|v| v.is_finite()));
            assert!(g.bounds[0] >= 0 && g.bounds[1] >= 0);
            assert!(g.bounds[0] + g.bounds[2] <= texture.width as i32);
            assert!(g.bounds[1] + g.bounds[3] <= texture.height as i32);
        }
        assert!(read_menu_font(&bytes[..20]).is_err());
    }
    #[test]
    fn dxt3_preserves_explicit_alpha_and_four_color_interpolation() {
        let mut block = vec![0xff; 8];
        block.extend_from_slice(&0xf800u16.to_le_bytes());
        block.extend_from_slice(&0x07e0u16.to_le_bytes());
        block.extend_from_slice(&0u32.to_le_bytes());
        let pixels = dxt3(4, 4, &block).unwrap();
        assert_eq!(&pixels[..4], &[255, 0, 0, 255]);
        block[12..16].copy_from_slice(&0xaaaaaaaau32.to_le_bytes());
        assert_eq!(&dxt3(4, 4, &block).unwrap()[..4], &[170, 85, 0, 255]);
        block[0] = 0xf0;
        assert_eq!(dxt3(4, 4, &block).unwrap()[3], 0);
        assert!(dxt3(4, 4, &block[..15]).is_err());
    }
}
