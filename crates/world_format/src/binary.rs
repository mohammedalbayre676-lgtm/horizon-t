//! Binary reading and writing utilities for Terraria .wld format (.NET BinaryReader compatibility).

use std::io::{self, Read, Write};

/// Reads a 7-bit encoded integer (LEB128 unsigned 32-bit int) used by .NET BinaryReader for string lengths.
pub fn read_7bit_encoded_int<R: Read>(reader: &mut R) -> io::Result<u32> {
    let mut result: u32 = 0;
    let mut shift = 0;
    loop {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        let b = byte[0];
        result |= ((b & 0x7F) as u32) << shift;
        if (b & 0x80) == 0 {
            break;
        }
        shift += 7;
        if shift >= 35 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid 7-bit encoded integer: shift overflow",
            ));
        }
    }
    Ok(result)
}

/// Writes a 7-bit encoded integer (LEB128 unsigned 32-bit int).
pub fn write_7bit_encoded_int<W: Write>(writer: &mut W, mut value: u32) -> io::Result<()> {
    while value >= 0x80 {
        writer.write_all(&[((value & 0x7F) as u8) | 0x80])?;
        value >>= 7;
    }
    writer.write_all(&[value as u8])?;
    Ok(())
}

/// Reads a UTF-8 string with a 7-bit encoded length prefix.
pub fn read_string<R: Read>(reader: &mut R) -> io::Result<String> {
    let len = read_7bit_encoded_int(reader)? as usize;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Writes a UTF-8 string with a 7-bit encoded length prefix.
pub fn write_string<W: Write>(writer: &mut W, s: &str) -> io::Result<()> {
    let bytes = s.as_bytes();
    write_7bit_encoded_int(writer, bytes.len() as u32)?;
    writer.write_all(bytes)?;
    Ok(())
}

/// Reads a single boolean byte (0 = false, non-zero = true).
#[inline]
pub fn read_bool<R: Read>(reader: &mut R) -> io::Result<bool> {
    let mut b = [0u8; 1];
    reader.read_exact(&mut b)?;
    Ok(b[0] != 0)
}

/// Writes a single boolean byte (0 or 1).
#[inline]
pub fn write_bool<W: Write>(writer: &mut W, val: bool) -> io::Result<()> {
    writer.write_all(&[if val { 1 } else { 0 }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_7bit_encoded_int_roundtrip() {
        let values = [0, 1, 127, 128, 255, 300, 16384, 2097152, u32::MAX >> 1];
        for &val in &values {
            let mut buf = Vec::new();
            write_7bit_encoded_int(&mut buf, val).unwrap();
            let mut cursor = Cursor::new(buf);
            let decoded = read_7bit_encoded_int(&mut cursor).unwrap();
            assert_eq!(val, decoded);
        }
    }

    #[test]
    fn test_string_roundtrip() {
        let test_strings = ["", "Hello, World!", "Terraria 1.4.5", "نوفا كانفا"];
        for &s in &test_strings {
            let mut buf = Vec::new();
            write_string(&mut buf, s).unwrap();
            let mut cursor = Cursor::new(buf);
            let decoded = read_string(&mut cursor).unwrap();
            assert_eq!(s, decoded);
        }
    }
}
