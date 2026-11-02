//! Terraria Section 6 (Tile Entities) parser and serializer.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

use crate::binary::{read_bool, write_bool};
use crate::chests::ChestItem;
use crate::WorldFormatError;

pub const TE_TRAINING_DUMMY: u8 = 0;
pub const TE_ITEM_FRAME: u8 = 1;
pub const TE_LOGIC_SENSOR: u8 = 2;
pub const TE_DISPLAY_DOLL: u8 = 3;
pub const TE_WEAPONS_RACK: u8 = 4;
pub const TE_HAT_RACK: u8 = 5;
pub const TE_FOOD_PLATTER: u8 = 6;
pub const TE_TELEPORTATION_PYLON: u8 = 7;
pub const TE_DEAD_CELLS_JAR: u8 = 8;
pub const TE_KITE_ANCHOR: u8 = 9;
pub const TE_CRITTER_ANCHOR: u8 = 10;

/// Subclass-specific payload for stateful placed world objects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileEntityData {
    TrainingDummy {
        npc: i16,
    },
    ItemFrame {
        item_id: i16,
        prefix: u8,
        stack: i16,
    },
    LogicSensor {
        logic_check: u8,
        on: bool,
    },
    DisplayDoll {
        equip: [Option<ChestItem>; 8],
        dyes: [Option<ChestItem>; 8],
        pose: u8,
    },
    WeaponsRack {
        item_id: i16,
        prefix: u8,
        stack: i16,
    },
    HatRack {
        items: [Option<ChestItem>; 2],
        dyes: [Option<ChestItem>; 2],
    },
    FoodPlatter {
        item_id: i16,
        prefix: u8,
        stack: i16,
    },
    TeleportationPylon,
    DeadCellsDisplayJar {
        item_id: i16,
        prefix: u8,
        stack: i16,
    },
    KiteAnchor {
        item_type: i16,
    },
    CritterAnchor {
        item_type: i16,
    },
    Unknown {
        type_id: u8,
        raw_bytes: Vec<u8>,
    },
}

/// A placed tile entity instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileEntity {
    pub type_id: u8,
    pub id: i32,
    pub x: i16,
    pub y: i16,
    pub data: TileEntityData,
}

impl TileEntity {
    /// Reads a single TileEntity instance from the stream.
    pub fn read<R: Read>(reader: &mut R, version: u32) -> Result<Self, WorldFormatError> {
        let type_id = reader.read_u8()?;
        let id = reader.read_i32::<LittleEndian>()?;
        let x = reader.read_i16::<LittleEndian>()?;
        let y = reader.read_i16::<LittleEndian>()?;

        let data = match type_id {
            TE_TRAINING_DUMMY => {
                let npc = reader.read_i16::<LittleEndian>()?;
                TileEntityData::TrainingDummy { npc }
            }
            TE_ITEM_FRAME => {
                let item_id = reader.read_i16::<LittleEndian>()?;
                let prefix = reader.read_u8()?;
                let stack = reader.read_i16::<LittleEndian>()?;
                TileEntityData::ItemFrame {
                    item_id,
                    prefix,
                    stack,
                }
            }
            TE_LOGIC_SENSOR => {
                let logic_check = reader.read_u8()?;
                let on = read_bool(reader)?;
                TileEntityData::LogicSensor { logic_check, on }
            }
            TE_DISPLAY_DOLL => {
                let equip_flags = reader.read_u8()?;
                let dye_flags = reader.read_u8()?;
                let pose = if version >= 307 { reader.read_u8()? } else { 0 };

                let mut equip = [None, None, None, None, None, None, None, None];
                for (i, slot) in equip.iter_mut().enumerate() {
                    if (equip_flags & (1 << i)) != 0 {
                        let id = terraria_core::prelude::ItemId(
                            reader.read_i16::<LittleEndian>()? as i32
                        );
                        let prefix = reader.read_u8()?;
                        let stack = reader.read_i16::<LittleEndian>()?;
                        *slot = Some(ChestItem { id, stack, prefix });
                    }
                }

                let mut dyes = [None, None, None, None, None, None, None, None];
                for (i, slot) in dyes.iter_mut().enumerate() {
                    if (dye_flags & (1 << i)) != 0 {
                        let id = terraria_core::prelude::ItemId(
                            reader.read_i16::<LittleEndian>()? as i32
                        );
                        let prefix = reader.read_u8()?;
                        let stack = reader.read_i16::<LittleEndian>()?;
                        *slot = Some(ChestItem { id, stack, prefix });
                    }
                }

                TileEntityData::DisplayDoll { equip, dyes, pose }
            }
            TE_WEAPONS_RACK => {
                let item_id = reader.read_i16::<LittleEndian>()?;
                let prefix = reader.read_u8()?;
                let stack = reader.read_i16::<LittleEndian>()?;
                TileEntityData::WeaponsRack {
                    item_id,
                    prefix,
                    stack,
                }
            }
            TE_HAT_RACK => {
                let flags = reader.read_u8()?;
                let mut items = [None, None];
                for (i, slot) in items.iter_mut().enumerate() {
                    if (flags & (1 << i)) != 0 {
                        let id = terraria_core::prelude::ItemId(
                            reader.read_i16::<LittleEndian>()? as i32
                        );
                        let prefix = reader.read_u8()?;
                        let stack = reader.read_i16::<LittleEndian>()?;
                        *slot = Some(ChestItem { id, stack, prefix });
                    }
                }
                let mut dyes = [None, None];
                for (i, slot) in dyes.iter_mut().enumerate() {
                    if (flags & (1 << (i + 2))) != 0 {
                        let id = terraria_core::prelude::ItemId(
                            reader.read_i16::<LittleEndian>()? as i32
                        );
                        let prefix = reader.read_u8()?;
                        let stack = reader.read_i16::<LittleEndian>()?;
                        *slot = Some(ChestItem { id, stack, prefix });
                    }
                }
                TileEntityData::HatRack { items, dyes }
            }
            TE_FOOD_PLATTER => {
                let item_id = reader.read_i16::<LittleEndian>()?;
                let prefix = reader.read_u8()?;
                let stack = reader.read_i16::<LittleEndian>()?;
                TileEntityData::FoodPlatter {
                    item_id,
                    prefix,
                    stack,
                }
            }
            TE_TELEPORTATION_PYLON => TileEntityData::TeleportationPylon,
            TE_DEAD_CELLS_JAR => {
                let item_id = reader.read_i16::<LittleEndian>()?;
                let prefix = reader.read_u8()?;
                let stack = reader.read_i16::<LittleEndian>()?;
                TileEntityData::DeadCellsDisplayJar {
                    item_id,
                    prefix,
                    stack,
                }
            }
            TE_KITE_ANCHOR => {
                let item_type = reader.read_i16::<LittleEndian>()?;
                TileEntityData::KiteAnchor { item_type }
            }
            TE_CRITTER_ANCHOR => {
                let item_type = reader.read_i16::<LittleEndian>()?;
                TileEntityData::CritterAnchor { item_type }
            }
            _ => TileEntityData::Unknown {
                type_id,
                raw_bytes: Vec::new(),
            },
        };

        Ok(Self {
            type_id,
            id,
            x,
            y,
            data,
        })
    }

    /// Serializes a TileEntity instance into the stream.
    pub fn write<W: Write>(&self, writer: &mut W, version: u32) -> Result<(), WorldFormatError> {
        writer.write_u8(self.type_id)?;
        writer.write_i32::<LittleEndian>(self.id)?;
        writer.write_i16::<LittleEndian>(self.x)?;
        writer.write_i16::<LittleEndian>(self.y)?;

        match &self.data {
            TileEntityData::TrainingDummy { npc } => {
                writer.write_i16::<LittleEndian>(*npc)?;
            }
            TileEntityData::ItemFrame {
                item_id,
                prefix,
                stack,
            } => {
                writer.write_i16::<LittleEndian>(*item_id)?;
                writer.write_u8(*prefix)?;
                writer.write_i16::<LittleEndian>(*stack)?;
            }
            TileEntityData::LogicSensor { logic_check, on } => {
                writer.write_u8(*logic_check)?;
                write_bool(writer, *on)?;
            }
            TileEntityData::DisplayDoll { equip, dyes, pose } => {
                let mut equip_flags = 0u8;
                for (i, slot) in equip.iter().enumerate() {
                    if slot.is_some() {
                        equip_flags |= 1 << i;
                    }
                }
                let mut dye_flags = 0u8;
                for (i, slot) in dyes.iter().enumerate() {
                    if slot.is_some() {
                        dye_flags |= 1 << i;
                    }
                }

                writer.write_u8(equip_flags)?;
                writer.write_u8(dye_flags)?;
                if version >= 307 {
                    writer.write_u8(*pose)?;
                }

                for slot in equip.iter().flatten() {
                    writer.write_i16::<LittleEndian>(slot.id.as_i32() as i16)?;
                    writer.write_u8(slot.prefix)?;
                    writer.write_i16::<LittleEndian>(slot.stack)?;
                }

                for slot in dyes.iter().flatten() {
                    writer.write_i16::<LittleEndian>(slot.id.as_i32() as i16)?;
                    writer.write_u8(slot.prefix)?;
                    writer.write_i16::<LittleEndian>(slot.stack)?;
                }
            }
            TileEntityData::WeaponsRack {
                item_id,
                prefix,
                stack,
            } => {
                writer.write_i16::<LittleEndian>(*item_id)?;
                writer.write_u8(*prefix)?;
                writer.write_i16::<LittleEndian>(*stack)?;
            }
            TileEntityData::HatRack { items, dyes } => {
                let mut flags = 0u8;
                for (i, slot) in items.iter().enumerate() {
                    if slot.is_some() {
                        flags |= 1 << i;
                    }
                }
                for (i, slot) in dyes.iter().enumerate() {
                    if slot.is_some() {
                        flags |= 1 << (i + 2);
                    }
                }
                writer.write_u8(flags)?;

                for slot in items.iter().flatten() {
                    writer.write_i16::<LittleEndian>(slot.id.as_i32() as i16)?;
                    writer.write_u8(slot.prefix)?;
                    writer.write_i16::<LittleEndian>(slot.stack)?;
                }
                for slot in dyes.iter().flatten() {
                    writer.write_i16::<LittleEndian>(slot.id.as_i32() as i16)?;
                    writer.write_u8(slot.prefix)?;
                    writer.write_i16::<LittleEndian>(slot.stack)?;
                }
            }
            TileEntityData::FoodPlatter {
                item_id,
                prefix,
                stack,
            } => {
                writer.write_i16::<LittleEndian>(*item_id)?;
                writer.write_u8(*prefix)?;
                writer.write_i16::<LittleEndian>(*stack)?;
            }
            TileEntityData::TeleportationPylon => {}
            TileEntityData::DeadCellsDisplayJar {
                item_id,
                prefix,
                stack,
            } => {
                writer.write_i16::<LittleEndian>(*item_id)?;
                writer.write_u8(*prefix)?;
                writer.write_i16::<LittleEndian>(*stack)?;
            }
            TileEntityData::KiteAnchor { item_type } => {
                writer.write_i16::<LittleEndian>(*item_type)?;
            }
            TileEntityData::CritterAnchor { item_type } => {
                writer.write_i16::<LittleEndian>(*item_type)?;
            }
            TileEntityData::Unknown { raw_bytes, .. } => {
                writer.write_all(raw_bytes)?;
            }
        }

        Ok(())
    }
}

/// Reads Section 6 (Tile Entities) from the stream.
pub fn read_tile_entities<R: Read>(
    reader: &mut R,
    version: u32,
) -> Result<Vec<TileEntity>, WorldFormatError> {
    let count = reader.read_i32::<LittleEndian>()? as usize;
    let mut entities = Vec::with_capacity(count);

    for _ in 0..count {
        entities.push(TileEntity::read(reader, version)?);
    }

    Ok(entities)
}

/// Serializes Section 6 (Tile Entities) into the stream.
pub fn write_tile_entities<W: Write>(
    writer: &mut W,
    entities: &[TileEntity],
    version: u32,
) -> Result<(), WorldFormatError> {
    writer.write_i32::<LittleEndian>(entities.len() as i32)?;

    for entity in entities {
        entity.write(writer, version)?;
    }

    Ok(())
}
