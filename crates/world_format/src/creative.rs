//! Journey powers are a terminated record stream. Patch only the owned float,
//! preserving all other records byte-for-byte; unknown record schemas reject edits.

use crate::WorldHeader;
use std::{io, ops::Range};
use terraria_core::difficulty::{journey_factor_from_slider, journey_slider_from_factor};

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn difficulty_record(bytes: &[u8]) -> io::Result<(Option<Range<usize>>, usize)> {
    let mut offset = 0;
    let mut difficulty = None;
    loop {
        let present = *bytes
            .get(offset)
            .ok_or_else(|| invalid("Unterminated Journey power section"))?;
        if present == 0 {
            if offset + 1 != bytes.len() {
                return Err(invalid("Trailing Journey power data"));
            }
            return Ok((difficulty, offset));
        }
        if present != 1 {
            return Err(invalid("Invalid Journey power marker"));
        }
        let id_bytes = bytes
            .get(offset + 1..offset + 3)
            .ok_or_else(|| invalid("Truncated Journey power ID"))?;
        let id = u16::from_le_bytes([id_bytes[0], id_bytes[1]]);
        let length = match id {
            0 | 5 | 9 | 10 | 11 | 13 => 1,
            8 | 12 | 14 => 4,
            _ => {
                return Err(invalid(
                    "Unsupported Journey power schema; section preserved",
                ))
            }
        };
        let range = offset + 3..offset + 3 + length;
        let value = bytes
            .get(range.clone())
            .ok_or_else(|| invalid("Truncated Journey power value"))?;
        if length == 1 && value[0] > 1 {
            return Err(invalid("Invalid Journey power boolean"));
        }
        if id == 12 {
            if difficulty.is_some() {
                return Err(invalid("Duplicate Journey difficulty record"));
            }
            let slider = f32::from_le_bytes(value.try_into().unwrap());
            if journey_factor_from_slider(slider).is_none() {
                return Err(invalid("Invalid Journey difficulty slider"));
            }
            difficulty = Some(range.clone());
        }
        offset = range.end;
    }
}

impl WorldHeader {
    /// Read the saved time-freeze power without changing any Journey records.
    pub fn journey_time_frozen(&self) -> io::Result<bool> {
        let bytes = self
            .preserved_sections
            .get(&9)
            .map_or(&[0][..], Vec::as_slice);
        difficulty_record(bytes)?; // Validate the entire record stream first.
        let mut offset = 0;
        while bytes[offset] != 0 {
            let id = u16::from_le_bytes([bytes[offset + 1], bytes[offset + 2]]);
            if id == 0 {
                return Ok(bytes[offset + 3] != 0);
            }
            offset += 3 + if matches!(id, 8 | 12 | 14) { 4 } else { 1 };
        }
        Ok(false)
    }

    pub fn journey_difficulty_factor(&self) -> io::Result<f32> {
        let bytes = self
            .preserved_sections
            .get(&9)
            .map_or(&[0][..], Vec::as_slice);
        let (record, _) = difficulty_record(bytes)?;
        Ok(record.map_or(0.5, |r| {
            journey_factor_from_slider(f32::from_le_bytes(bytes[r].try_into().unwrap())).unwrap()
        }))
    }

    pub fn set_journey_difficulty_factor(&mut self, factor: f32) -> io::Result<()> {
        let slider = journey_slider_from_factor(factor).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Journey difficulty must be between 0.5 and 3",
            )
        })?;
        if self.version < 220 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "World format does not support Journey powers",
            ));
        }
        let bytes = self
            .preserved_sections
            .get(&9)
            .map_or(&[0][..], Vec::as_slice);
        let (record, end) = difficulty_record(bytes)?;
        let mut updated = bytes.to_vec();
        if let Some(range) = record {
            updated[range].copy_from_slice(&slider.to_le_bytes());
        } else {
            updated.splice(
                end..end,
                [vec![1, 12, 0], slider.to_le_bytes().to_vec()].concat(),
            );
        }
        self.preserved_sections.insert(9, updated);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TerrariaWorld, WorldStorage};
    use std::io::Cursor;
    use terraria_world::world_map::WorldMap;

    fn powers() -> Vec<u8> {
        [
            vec![1, 0, 0, 1, 1, 8, 0],
            0.25f32.to_le_bytes().to_vec(),
            vec![1, 12, 0],
            0.33f32.to_le_bytes().to_vec(),
            vec![1, 13, 0, 1, 0],
        ]
        .concat()
    }

    #[test]
    fn saved_time_freeze_is_read_without_mutation_and_invalid_streams_reject_it() {
        let mut header = WorldHeader::default();
        assert!(!header.journey_time_frozen().unwrap());
        let before = powers();
        header.preserved_sections.insert(9, before.clone());
        assert!(header.journey_time_frozen().unwrap());
        assert_eq!(header.preserved_sections[&9], before);
        header.set_journey_difficulty_factor(3.0).unwrap();
        assert!(header.journey_time_frozen().unwrap());
        header.preserved_sections.insert(9, vec![1, 0, 0, 2, 0]);
        assert!(header.journey_time_frozen().is_err());
        header.preserved_sections.insert(9, vec![1, 99, 0, 0]);
        assert!(header.journey_time_frozen().is_err());
    }

    #[test]
    fn changing_difficulty_preserves_every_other_power_and_full_world_roundtrip() {
        let mut h = WorldHeader {
            max_tiles_x: 64,
            max_tiles_y: 64,
            game_mode: 3,
            ..Default::default()
        };
        let before = powers();
        h.preserved_sections.insert(9, before.clone());
        assert_eq!(h.journey_difficulty_factor().unwrap(), 1.0);
        h.set_journey_difficulty_factor(2.0).unwrap();
        let after = h.preserved_sections.get(&9).unwrap();
        assert_eq!(&before[..14], &after[..14]);
        assert_eq!(&before[18..], &after[18..]);
        assert!((h.journey_difficulty_factor().unwrap() - 2.0).abs() < 0.000001);
        let world = TerrariaWorld {
            header: h,
            map: WorldMap::new(64, 64),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };
        let mut buffer = Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut buffer, &world).unwrap();
        buffer.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut buffer).unwrap();
        assert_eq!(loaded.header.game_mode, 3);
        assert_eq!(
            loaded.header.preserved_sections.get(&9),
            world.header.preserved_sections.get(&9)
        );
        assert!((loaded.header.journey_difficulty_factor().unwrap() - 2.0).abs() < 0.000001);
    }

    #[test]
    fn inserting_a_missing_slider_retains_existing_powers_and_rejects_invalid_values_atomically() {
        let mut h = WorldHeader::default();
        assert_eq!(h.journey_difficulty_factor().unwrap(), 0.5);
        h.preserved_sections.insert(9, vec![1, 0, 0, 1, 0]);
        h.set_journey_difficulty_factor(3.0).unwrap();
        assert_eq!(h.journey_difficulty_factor().unwrap(), 3.0);
        assert_eq!(&h.preserved_sections[&9][..4], &[1, 0, 0, 1]);
        let before = h.preserved_sections.clone();
        for value in [f32::NAN, f32::INFINITY, 0.49, 3.01] {
            assert!(h.set_journey_difficulty_factor(value).is_err());
            assert_eq!(h.preserved_sections, before);
        }
    }

    #[test]
    fn truncated_unknown_duplicate_and_invalid_powers_are_preserved_when_edits_fail() {
        let duplicate = [
            vec![1, 12, 0],
            0.0f32.to_le_bytes().to_vec(),
            vec![1, 12, 0],
            1.0f32.to_le_bytes().to_vec(),
            vec![0],
        ]
        .concat();
        for bytes in [
            vec![],
            vec![1],
            vec![1, 12, 0, 0],
            vec![1, 99, 0, 1, 0],
            vec![1, 0, 0, 2, 0],
            vec![0, 4],
            duplicate,
        ] {
            let mut h = WorldHeader::default();
            h.preserved_sections.insert(9, bytes.clone());
            assert!(h.journey_difficulty_factor().is_err());
            assert!(h.set_journey_difficulty_factor(1.0).is_err());
            assert_eq!(h.preserved_sections[&9], bytes);
        }
    }
}
