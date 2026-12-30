//! Lossless storage for world data whose gameplay systems do not yet own its schema.
//! Modeled fields are patched at offsets recorded while parsing, never guessed offsets.

use crate::{binary::*, header::WorldHeader, TownNpcRecord, WorldFormatError};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{self, Cursor, Read, Write};

pub(crate) struct RecordingReader<R> {
    pub inner: R,
    pub bytes: Vec<u8>,
}

impl<R: Read> Read for RecordingReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.inner.read(buffer)?;
        self.bytes.extend_from_slice(&buffer[..count]);
        Ok(count)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PreservedHeader {
    pub version: u32,
    pub tail: Vec<u8>,
    pub offsets: BTreeMap<String, usize>,
    #[serde(default)]
    pub angler_finished_span: Option<(usize, usize)>,
}

impl PreservedHeader {
    pub fn write<W: Write>(
        &self,
        header: &WorldHeader,
        writer: &mut W,
    ) -> Result<(), WorldFormatError> {
        if self.version != header.version {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Cannot reinterpret preserved header as another version",
            )
            .into());
        }
        let mut bytes = self.tail.clone();
        for (name, &offset) in &self.offsets {
            let mut value = Vec::new();
            macro_rules! field {
                ($name:ident, bool) => {
                    write_bool(&mut value, header.$name)?
                };
                ($name:ident, i32) => {
                    value.write_i32::<LittleEndian>(header.$name)?
                };
                ($name:ident, f32) => {
                    value.write_f32::<LittleEndian>(header.$name)?
                };
                ($name:ident, f64) => {
                    value.write_f64::<LittleEndian>(header.$name)?
                };
            }
            match name.as_str() {
                "after_party" => field!(after_party, bool),
                "invasion_delay" => field!(invasion_delay, i32),
                "invasion_size" => field!(invasion_size, i32),
                "invasion_type" => field!(invasion_type, i32),
                "invasion_x" => field!(invasion_x, f64),
                "slime_rain_time" => field!(slime_rain_time, f64),
                "invasion_size_start" => field!(invasion_size_start, i32),
                "raining" => field!(raining, bool),
                "rain_time" => field!(rain_time, i32),
                "max_rain" => field!(max_rain, f32),
                "cobalt_tier_ore" => field!(cobalt_tier_ore, i32),
                "mythril_tier_ore" => field!(mythril_tier_ore, i32),
                "adamantite_tier_ore" => field!(adamantite_tier_ore, i32),
                "copper_tier_ore" => field!(copper_tier_ore, i32),
                "iron_tier_ore" => field!(iron_tier_ore, i32),
                "silver_tier_ore" => field!(silver_tier_ore, i32),
                "gold_tier_ore" => field!(gold_tier_ore, i32),
                "saved_angler" => field!(saved_angler, bool),
                "angler_quest" => field!(angler_quest, i32),
                "downed_fishron" => field!(downed_fishron, bool),
                "downed_cultist" => field!(downed_cultist, bool),
                "downed_moonlord" => field!(downed_moonlord, bool),
                "downed_tower_solar" => field!(downed_tower_solar, bool),
                "downed_tower_vortex" => field!(downed_tower_vortex, bool),
                "downed_tower_nebula" => field!(downed_tower_nebula, bool),
                "downed_tower_stardust" => field!(downed_tower_stardust, bool),
                "tower_active_solar" => field!(tower_active_solar, bool),
                "tower_active_vortex" => field!(tower_active_vortex, bool),
                "tower_active_nebula" => field!(tower_active_nebula, bool),
                "tower_active_stardust" => field!(tower_active_stardust, bool),
                "lunar_apocalypse_is_up" => field!(lunar_apocalypse_is_up, bool),
                "downed_empress_of_light" => field!(downed_empress_of_light, bool),
                "downed_queen_slime" => field!(downed_queen_slime, bool),
                "downed_deerclops" => field!(downed_deerclops, bool),
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Unknown preserved header field",
                    )
                    .into())
                }
            }
            let end = offset.checked_add(value.len()).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Header patch overflow")
            })?;
            let target = bytes.get_mut(offset..end).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Header patch outside section")
            })?;
            target.copy_from_slice(&value);
        }
        if let Some((start, end)) = self.angler_finished_span {
            if start > end || end > bytes.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Angler finished list span outside section",
                )
                .into());
            }
            let mut encoded = Vec::new();
            encoded.write_i32::<LittleEndian>(header.angler_who_finished_today.len() as i32)?;
            for name in &header.angler_who_finished_today {
                write_string(&mut encoded, name)?;
            }
            bytes.splice(start..end, encoded);
        }
        writer.write_all(&bytes)?;
        Ok(())
    }
}

pub const VERSION_NPC_HOMELESS_DESPAWN: u32 = 315;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PreservedNpcs {
    pub shimmer_prefix: Vec<u8>,
    pub record_extras: BTreeMap<i32, Vec<u8>>,
    pub persistent_tail: Vec<u8>,
}

impl PreservedNpcs {
    fn extra_base_len(extra: &[u8]) -> Option<usize> {
        let bits = *extra.first()?;
        let base_len = if (bits & 1) != 0 { 5 } else { 1 };
        (extra.len() >= base_len).then_some(base_len)
    }

    /// Returns the preserved `HomelessDespawn` flag for `npc_type`, defaulting to `false`.
    pub fn homeless_despawn(&self, npc_type: i32) -> bool {
        self.record_extras
            .get(&npc_type)
            .and_then(|extra| {
                let base_len = Self::extra_base_len(extra)?;
                extra.get(base_len).map(|&b| b != 0)
            })
            .unwrap_or(false)
    }

    /// Updates or sets the preserved `HomelessDespawn` flag for `npc_type`.
    pub fn set_homeless_despawn(&mut self, npc_type: i32, homeless_despawn: bool) {
        let entry = self
            .record_extras
            .entry(npc_type)
            .or_insert_with(|| vec![0u8, u8::from(homeless_despawn)]);
        if let Some(base_len) = Self::extra_base_len(entry) {
            if entry.len() > base_len {
                entry[base_len] = u8::from(homeless_despawn);
            } else {
                entry.truncate(base_len);
                entry.push(u8::from(homeless_despawn));
            }
        } else {
            *entry = vec![0u8, u8::from(homeless_despawn)];
        }
    }

    pub fn read(bytes: &[u8], version: u32) -> io::Result<(Vec<TownNpcRecord>, Self)> {
        let mut cursor = Cursor::new(bytes);
        let mut preserved = Self::default();
        if version >= 268 {
            let count = cursor.read_i32::<LittleEndian>()?;
            if !(0..=10_000).contains(&count) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid shimmer NPC count",
                ));
            }
            for _ in 0..count {
                cursor.read_i32::<LittleEndian>()?;
            }
            preserved.shimmer_prefix = bytes[..cursor.position() as usize].to_vec();
        }
        let mut records = Vec::new();
        loop {
            let start = cursor.position() as usize;
            if !read_bool(&mut cursor)? {
                preserved.persistent_tail = bytes[start..].to_vec();
                break;
            }
            let npc_type = if version >= 190 {
                cursor.read_i32::<LittleEndian>()?
            } else {
                0
            };
            let record = TownNpcRecord {
                npc_type,
                name: read_string(&mut cursor)?,
                x: cursor.read_f32::<LittleEndian>()?,
                y: cursor.read_f32::<LittleEndian>()?,
                homeless: read_bool(&mut cursor)?,
                home_x: cursor.read_i32::<LittleEndian>()?,
                home_y: cursor.read_i32::<LittleEndian>()?,
            };
            let extra_start = cursor.position() as usize;
            if version >= 213 {
                let bits = cursor.read_u8()?;
                if bits & 1 != 0 {
                    cursor.read_i32::<LittleEndian>()?;
                }
            }
            if version >= VERSION_NPC_HOMELESS_DESPAWN {
                let _homeless_despawn = read_bool(&mut cursor)?;
            }
            preserved.record_extras.insert(
                npc_type,
                bytes[extra_start..cursor.position() as usize].to_vec(),
            );
            records.push(record);
            if records.len() > 10_000 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Too many town NPCs",
                ));
            }
        }
        Ok((records, preserved))
    }

    pub fn write<W: Write>(
        &self,
        writer: &mut W,
        records: &[TownNpcRecord],
        version: u32,
    ) -> io::Result<()> {
        if version >= 268 {
            if self.shimmer_prefix.is_empty() {
                writer.write_i32::<LittleEndian>(0)?;
            } else {
                writer.write_all(&self.shimmer_prefix)?;
            }
        }
        for npc in records {
            write_bool(writer, true)?;
            if version >= 190 {
                writer.write_i32::<LittleEndian>(npc.npc_type)?;
            }
            write_string(writer, &npc.name)?;
            writer.write_f32::<LittleEndian>(npc.x)?;
            writer.write_f32::<LittleEndian>(npc.y)?;
            write_bool(writer, npc.homeless)?;
            writer.write_i32::<LittleEndian>(npc.home_x)?;
            writer.write_i32::<LittleEndian>(npc.home_y)?;
            if version >= 213 {
                if let Some(extra) = self.record_extras.get(&npc.npc_type) {
                    if let Some(base_len) = Self::extra_base_len(extra) {
                        writer.write_all(&extra[..base_len])?;
                        if version >= VERSION_NPC_HOMELESS_DESPAWN {
                            let despawn = extra.get(base_len).copied().unwrap_or(0) != 0;
                            write_bool(writer, despawn)?;
                        }
                    } else {
                        writer.write_u8(0)?;
                        if version >= VERSION_NPC_HOMELESS_DESPAWN {
                            write_bool(writer, false)?;
                        }
                    }
                } else {
                    writer.write_u8(0)?;
                    if version >= VERSION_NPC_HOMELESS_DESPAWN {
                        write_bool(writer, false)?;
                    }
                }
            }
        }
        if self.persistent_tail.is_empty() {
            writer.write_all(&[0, 0])?;
        } else {
            writer.write_all(&self.persistent_tail)?;
        }
        Ok(())
    }
}
