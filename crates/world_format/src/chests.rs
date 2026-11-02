//! Terraria Section 3 (Chests) parser and serializer.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use terraria_core::prelude::ItemId;

use crate::binary::{read_string, write_string};
use crate::WorldFormatError;

pub const DEFAULT_CHEST_CAPACITY: usize = 40;
pub const VERSION_CHEST_REWORK: u32 = 294;

/// An item slot stored within a container.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChestItem {
    pub id: ItemId,
    pub stack: i16,
    pub prefix: u8,
}

impl ChestItem {
    pub const EMPTY: Self = Self {
        id: ItemId(0),
        stack: 0,
        prefix: 0,
    };

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.stack <= 0 || self.id.as_i32() == 0
    }
}

/// A placed storage chest in the world.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chest {
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub items: Vec<ChestItem>,
}

impl Chest {
    pub fn new(x: i32, y: i32, name: String) -> Self {
        Self {
            x,
            y,
            name,
            items: vec![ChestItem::EMPTY; DEFAULT_CHEST_CAPACITY],
        }
    }
}

/// Reads Section 3 (Chests) from the stream.
pub fn read_chests<R: Read>(reader: &mut R, version: u32) -> Result<Vec<Chest>, WorldFormatError> {
    let chest_count = reader.read_i16::<LittleEndian>()? as usize;
    let items_per_chest = if version < VERSION_CHEST_REWORK {
        reader.read_i16::<LittleEndian>()? as usize
    } else {
        DEFAULT_CHEST_CAPACITY
    };

    let mut chests = Vec::with_capacity(chest_count);

    for _ in 0..chest_count {
        let x = reader.read_i32::<LittleEndian>()?;
        let y = reader.read_i32::<LittleEndian>()?;
        let name = read_string(reader)?;

        let capacity = if version >= VERSION_CHEST_REWORK {
            reader.read_i32::<LittleEndian>()? as usize
        } else {
            items_per_chest
        };

        let mut items = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            let stack = reader.read_i16::<LittleEndian>()?;
            if stack > 0 {
                let id = ItemId(reader.read_i32::<LittleEndian>()?);
                let prefix = reader.read_u8()?;
                items.push(ChestItem { id, stack, prefix });
            } else if stack < 0 {
                let id = ItemId(reader.read_i32::<LittleEndian>()?);
                let prefix = reader.read_u8()?;
                items.push(ChestItem {
                    id,
                    stack: 1,
                    prefix,
                });
            } else {
                items.push(ChestItem::EMPTY);
            }
        }

        chests.push(Chest { x, y, name, items });
    }

    Ok(chests)
}

/// Serializes Section 3 (Chests) into the stream.
pub fn write_chests<W: Write>(
    writer: &mut W,
    chests: &[Chest],
    version: u32,
) -> Result<(), WorldFormatError> {
    writer.write_i16::<LittleEndian>(chests.len() as i16)?;

    if version < VERSION_CHEST_REWORK {
        let items_per_chest = chests
            .first()
            .map(|c| c.items.len())
            .unwrap_or(DEFAULT_CHEST_CAPACITY) as i16;
        writer.write_i16::<LittleEndian>(items_per_chest)?;
    }

    for chest in chests {
        writer.write_i32::<LittleEndian>(chest.x)?;
        writer.write_i32::<LittleEndian>(chest.y)?;
        write_string(writer, &chest.name)?;

        if version >= VERSION_CHEST_REWORK {
            writer.write_i32::<LittleEndian>(chest.items.len() as i32)?;
        }

        for item in &chest.items {
            if item.is_empty() {
                writer.write_i16::<LittleEndian>(0)?;
            } else {
                writer.write_i16::<LittleEndian>(item.stack)?;
                writer.write_i32::<LittleEndian>(item.id.as_i32())?;
                writer.write_u8(item.prefix)?;
            }
        }
    }

    Ok(())
}
