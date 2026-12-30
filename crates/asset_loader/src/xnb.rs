//! XNA Game Studio XNB format parser and LZX decompressor.

use byteorder::{LittleEndian, ReadBytesExt};
use lzxd::{Lzxd, WindowSize};
use std::io::{Cursor, Read};
use thiserror::Error;

use crate::texture::RgbaTexture;

#[derive(Error, Debug)]
pub enum XnbError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid XNB magic (expected 'XNB')")]
    InvalidMagic,
    #[error("Unsupported target platform: {0}")]
    UnsupportedPlatform(char),
    #[error("Unsupported XNB version: {0}")]
    UnsupportedVersion(u8),
    #[error("LZXD decompression error: {0}")]
    Decompression(String),
    #[error("Unexpected end of data")]
    UnexpectedEof,
    #[error("Unsupported asset type or reader: {0}")]
    UnsupportedReader(String),
    #[error("Unsupported surface format: {0}")]
    UnsupportedSurfaceFormat(i32),
}

pub struct XnbReader;

impl XnbReader {
    pub fn is_xnb(bytes: &[u8]) -> bool {
        bytes.len() >= 3 && &bytes[0..3] == b"XNB"
    }

    /// Decompresses and extracts a 2D texture from raw XNB bytes.
    pub fn read_texture(bytes: &[u8]) -> Result<RgbaTexture, XnbError> {
        let decompressed = Self::decompress_if_needed(bytes)?;
        Self::parse_texture_payload(&decompressed)
    }

    /// Decompresses and extracts standard RIFF/WAVE audio bytes from raw XNB SoundEffect bytes.
    pub fn read_sound_effect(bytes: &[u8]) -> Result<Vec<u8>, XnbError> {
        let decompressed = Self::decompress_if_needed(bytes)?;
        Self::parse_sound_payload(&decompressed)
    }

    /// Decompresses XNB payload if the compression flag (0x80) is present.
    pub fn decompress_if_needed(bytes: &[u8]) -> Result<Vec<u8>, XnbError> {
        if bytes.len() < 10 {
            return Err(XnbError::UnexpectedEof);
        }
        if &bytes[0..3] != b"XNB" {
            return Err(XnbError::InvalidMagic);
        }

        let platform = bytes[3] as char;
        if platform != 'w' && platform != 'm' && platform != 'x' {
            return Err(XnbError::UnsupportedPlatform(platform));
        }

        let version = bytes[4];
        if version != 4 && version != 5 {
            return Err(XnbError::UnsupportedVersion(version));
        }

        let flags = bytes[5];
        let is_compressed = (flags & 0x80) != 0;

        let mut cursor = Cursor::new(&bytes[6..]);
        let compressed_file_size = cursor.read_u32::<LittleEndian>()? as usize;

        if !is_compressed {
            // Uncompressed payload starts directly after the 10-byte header
            return Ok(bytes[10..].to_vec());
        }

        if bytes.len() < 14 {
            return Err(XnbError::UnexpectedEof);
        }

        let uncompressed_size = cursor.read_u32::<LittleEndian>()? as usize;
        let mut output = Vec::with_capacity(uncompressed_size);
        let mut lzxd = Lzxd::new(WindowSize::KB64);

        let data = &bytes[14..compressed_file_size.min(bytes.len())];
        let mut pos = 0;

        while pos < data.len() && output.len() < uncompressed_size {
            if data[pos] == 0xFF {
                if pos + 5 > data.len() {
                    break;
                }
                pos += 1;
                let frame_size = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
                pos += 2;
                let chunk_size = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
                pos += 2;

                if pos + chunk_size > data.len() {
                    break;
                }
                let chunk = &data[pos..pos + chunk_size];
                pos += chunk_size;

                match lzxd.decompress_next(chunk, frame_size) {
                    Ok(decompressed) => output.extend_from_slice(decompressed),
                    Err(e) => return Err(XnbError::Decompression(format!("{:?}", e))),
                }
            } else {
                if pos + 2 > data.len() {
                    break;
                }
                let chunk_size = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
                pos += 2;

                if pos + chunk_size > data.len() {
                    break;
                }
                let chunk = &data[pos..pos + chunk_size];
                pos += chunk_size;

                match lzxd.decompress_next(chunk, 0x8000) {
                    Ok(decompressed) => output.extend_from_slice(decompressed),
                    Err(e) => return Err(XnbError::Decompression(format!("{:?}", e))),
                }
            }
        }

        output.truncate(uncompressed_size);
        Ok(output)
    }

    /// Parses decompressed XNB stream to locate and decode `Texture2D` pixel data.
    fn parse_texture_payload(decompressed: &[u8]) -> Result<RgbaTexture, XnbError> {
        let mut cursor = Cursor::new(decompressed);

        // 1. Read Type Readers Table
        let num_readers = Self::read_7bit_encoded_int(&mut cursor)?;
        let mut reader_names = Vec::with_capacity(num_readers as usize);

        for _ in 0..num_readers {
            let name = Self::read_string(&mut cursor)?;
            let _reader_version = cursor.read_i32::<LittleEndian>()?;
            reader_names.push(name);
        }

        // 2. Read Shared Resources Table
        let shared_resources_count = Self::read_7bit_encoded_int(&mut cursor)?;
        if shared_resources_count != 0 {
            // Typically 0 for individual textures
        }

        // 3. Primary Object Reader Index
        let primary_id = Self::read_7bit_encoded_int(&mut cursor)?;
        if primary_id == 0 || primary_id as usize > reader_names.len() {
            return Err(XnbError::UnsupportedReader(format!(
                "Invalid primary type ID {}",
                primary_id
            )));
        }

        let reader_type = &reader_names[(primary_id - 1) as usize];
        if !reader_type.contains("Texture2DReader") {
            return Err(XnbError::UnsupportedReader(reader_type.clone()));
        }

        // 4. Texture2D Data Structure
        let surface_format = cursor.read_i32::<LittleEndian>()?;
        let width = cursor.read_u32::<LittleEndian>()?;
        let height = cursor.read_u32::<LittleEndian>()?;
        let _mip_count = cursor.read_i32::<LittleEndian>()?;
        let data_size = cursor.read_u32::<LittleEndian>()? as usize;

        if surface_format != 0 {
            return Err(XnbError::UnsupportedSurfaceFormat(surface_format));
        }

        let mut pixels = vec![0u8; data_size];
        cursor.read_exact(&mut pixels)?;

        // XNA Texture2D .xnb files store premultiplied-alpha RGBA, while our wgpu renderer
        // uses straight ALPHA_BLENDING. Un-premultiply semi-transparent pixels in-place.
        Self::unpremultiply_rgba(&mut pixels);

        // Note: XNA Color format is 32-bit RGBA (R, G, B, A in byte order).
        // If mip_count > 1, remaining mip levels follow in the stream, but level 0 is full resolution.

        Ok(RgbaTexture::new(width, height, pixels))
    }

    /// Converts premultiplied-alpha RGBA pixels to straight-alpha RGBA in-place.
    /// Opaque (`a == 255`) and fully transparent (`a == 0`) pixels are left untouched.
    fn unpremultiply_rgba(pixels: &mut [u8]) {
        for px in pixels.as_chunks_mut::<4>().0 {
            let a = px[3];
            if a != 0 && a != 255 {
                let alpha = a as u32;
                let half = alpha / 2;
                for c in &mut px[..3] {
                    *c = ((*c as u32 * 255 + half) / alpha).min(255) as u8;
                }
            }
        }
    }

    /// Parses decompressed XNB stream to locate and decode `SoundEffect` audio data into standard RIFF WAV format.
    fn parse_sound_payload(decompressed: &[u8]) -> Result<Vec<u8>, XnbError> {
        let mut cursor = Cursor::new(decompressed);

        // 1. Read Type Readers Table
        let num_readers = Self::read_7bit_encoded_int(&mut cursor)?;
        let mut reader_names = Vec::with_capacity(num_readers as usize);

        for _ in 0..num_readers {
            let name = Self::read_string(&mut cursor)?;
            let _reader_version = cursor.read_i32::<LittleEndian>()?;
            reader_names.push(name);
        }

        // 2. Read Shared Resources Table
        let _shared_resources_count = Self::read_7bit_encoded_int(&mut cursor)?;

        // 3. Primary Object Reader Index
        let primary_id = Self::read_7bit_encoded_int(&mut cursor)?;
        if primary_id == 0 || primary_id as usize > reader_names.len() {
            return Err(XnbError::UnsupportedReader(format!(
                "Invalid primary type ID {}",
                primary_id
            )));
        }

        let reader_type = &reader_names[(primary_id - 1) as usize];
        if !reader_type.contains("SoundEffectReader") {
            return Err(XnbError::UnsupportedReader(reader_type.clone()));
        }

        // 4. Read WAVEFORMATEX format structure
        let format_size = cursor.read_u32::<LittleEndian>()? as usize;
        let mut format_bytes = vec![0u8; format_size];
        cursor.read_exact(&mut format_bytes)?;

        // 5. Read Audio Data
        let data_size = cursor.read_u32::<LittleEndian>()? as usize;
        let mut pcm_bytes = vec![0u8; data_size];
        cursor.read_exact(&mut pcm_bytes)?;

        // 6. Synthesize valid RIFF/WAVE file container
        let riff_chunk_size = 4 + 8 + format_size as u32 + 8 + data_size as u32;
        let mut wav = Vec::with_capacity(8 + riff_chunk_size as usize);

        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&riff_chunk_size.to_le_bytes());
        wav.extend_from_slice(b"WAVE");

        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&(format_size as u32).to_le_bytes());
        wav.extend_from_slice(&format_bytes);

        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data_size as u32).to_le_bytes());
        wav.extend_from_slice(&pcm_bytes);

        Ok(wav)
    }

    fn read_7bit_encoded_int(cursor: &mut Cursor<&[u8]>) -> Result<u32, XnbError> {
        let mut result = 0u32;
        let mut shift = 0;
        loop {
            let mut byte = [0u8; 1];
            cursor.read_exact(&mut byte)?;
            let b = byte[0];
            result |= ((b & 0x7F) as u32) << shift;
            if (b & 0x80) == 0 {
                break;
            }
            shift += 7;
            if shift >= 35 {
                return Err(XnbError::UnexpectedEof);
            }
        }
        Ok(result)
    }

    fn read_string(cursor: &mut Cursor<&[u8]>) -> Result<String, XnbError> {
        let len = Self::read_7bit_encoded_int(cursor)? as usize;
        let mut buf = vec![0u8; len];
        cursor.read_exact(&mut buf)?;
        String::from_utf8(buf).map_err(|_| XnbError::UnexpectedEof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_xnb() {
        assert!(XnbReader::is_xnb(b"XNBw5\0"));
        assert!(!XnbReader::is_xnb(b"PNG\r\n"));
    }

    #[test]
    fn test_unpremultiply_rgba() {
        let mut pixels = vec![
            // Opaque pixel (a == 255): untouched
            200, 100, 50, 255, // Fully transparent pixel (a == 0): untouched
            10, 20, 30, 0, // Semi-transparent pixel (a == 128): restored to straight RGB
            128, 64, 32, 128, // Out-of-range premultiplied channels clamp cleanly to 255
            200, 100, 50, 64,
        ];

        XnbReader::unpremultiply_rgba(&mut pixels);

        assert_eq!(
            pixels,
            vec![200, 100, 50, 255, 10, 20, 30, 0, 255, 128, 64, 128, 255, 255, 199, 64,]
        );
    }

    #[test]
    fn test_real_terraria_tile_xnb_parsing() {
        let base = r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Images";
        let test_files = [
            "Tiles_0.xnb",         // Dirt
            "Tiles_1.xnb",         // Stone
            "Tiles_2.xnb",         // Grass
            "Tiles_5.xnb",         // Trees
            "Wall_1.xnb",          // Stone Wall
            "Tree_Tops_0.xnb",     // Forest Tree Tops
            "Tree_Branches_0.xnb", // Forest Tree Branches
            "Player_0_0.xnb",      // Player Head
        ];

        for file in test_files {
            let path = format!("{}\\{}", base, file);
            if let Ok(bytes) = std::fs::read(&path) {
                let texture = XnbReader::read_texture(&bytes)
                    .unwrap_or_else(|e| panic!("Failed to parse {}: {:?}", file, e));
                assert!(texture.width > 0);
                assert!(texture.height > 0);
                assert_eq!(
                    texture.pixels.len(),
                    (texture.width * texture.height * 4) as usize
                );
                println!(
                    "Verified {}: {}x{} ({} KB uncompressed)",
                    file,
                    texture.width,
                    texture.height,
                    texture.pixels.len() / 1024
                );
            }
        }
    }

    #[test]
    fn test_real_terraria_sound_xnb_parsing() {
        let base = r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds";
        let test_sounds = [
            "Item_1.xnb",       // Weapon swing
            "Dig_0.xnb",        // Dig / Mine block
            "NPC_Hit_1.xnb",    // Slime hit
            "NPC_Killed_1.xnb", // Slime death
            "Player_Hit_0.xnb", // Player hurt
            "Coins.xnb",        // Coin pickup
        ];

        for file in test_sounds {
            let path = format!("{}\\{}", base, file);
            if let Ok(bytes) = std::fs::read(&path) {
                let wav = XnbReader::read_sound_effect(&bytes)
                    .unwrap_or_else(|e| panic!("Failed to parse {}: {:?}", file, e));
                assert!(wav.len() > 44, "WAV data too small for {}", file);
                assert_eq!(&wav[0..4], b"RIFF");
                assert_eq!(&wav[8..12], b"WAVE");
                assert_eq!(&wav[12..16], b"fmt ");
                println!(
                    "Verified sound {}: {} KB valid RIFF/WAVE",
                    file,
                    wav.len() / 1024
                );
            }
        }
    }
}
