//! Terraria Section 4 (Signs) parser and serializer.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

use crate::binary::{read_string, write_string};
use crate::WorldFormatError;

/// A placed sign, tombstone text, or announcement box in the world.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Sign {
    pub x: i32,
    pub y: i32,
    pub text: String,
}

impl Sign {
    pub fn new(x: i32, y: i32, text: String) -> Self {
        Self { x, y, text }
    }
}

/// Reads Section 4 (Signs) from the stream.
pub fn read_signs<R: Read>(reader: &mut R) -> Result<Vec<Sign>, WorldFormatError> {
    let sign_count = reader.read_i16::<LittleEndian>()? as usize;
    let mut signs = Vec::with_capacity(sign_count);

    for _ in 0..sign_count {
        let text = read_string(reader)?;
        let x = reader.read_i32::<LittleEndian>()?;
        let y = reader.read_i32::<LittleEndian>()?;
        signs.push(Sign { x, y, text });
    }

    Ok(signs)
}

/// Serializes Section 4 (Signs) into the stream.
pub fn write_signs<W: Write>(writer: &mut W, signs: &[Sign]) -> Result<(), WorldFormatError> {
    writer.write_i16::<LittleEndian>(signs.len() as i16)?;

    for sign in signs {
        write_string(writer, &sign.text)?;
        writer.write_i32::<LittleEndian>(sign.x)?;
        writer.write_i32::<LittleEndian>(sign.y)?;
    }

    Ok(())
}
