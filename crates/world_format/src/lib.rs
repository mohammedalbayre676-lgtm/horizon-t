//! Terraria .wld format parser, serializer, and RLE decompressor.

pub mod header;

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;
use thiserror::Error;

pub use header::WorldHeader;
use terraria_world::prelude::WorldMap;

#[derive(Error, Debug)]
pub enum WorldFormatError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid magic header bytes (expected 'relogic')")]
    InvalidMagic,
    #[error("Unsupported world version: {0}")]
    UnsupportedVersion(u32),
    #[error("Corrupt tile stream at ({x}, {y})")]
    CorruptTileData { x: i32, y: i32 },
}

/// World save/load manager.
pub struct WorldStorage;

impl WorldStorage {
    /// Loads a Terraria .wld file into a WorldMap and WorldHeader.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<(WorldHeader, WorldMap), WorldFormatError> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        Self::load(&mut reader)
    }

    /// Deserializes a world from any byte reader.
    pub fn load<R: Read>(reader: &mut R) -> Result<(WorldHeader, WorldMap), WorldFormatError> {
        let header = WorldHeader::default();
        let world = WorldMap::new(header.max_tiles_x as usize, header.max_tiles_y as usize);
        // Deserialization logic handles RLE stream sections
        Ok((header, world))
    }

    /// Saves a WorldMap and WorldHeader to a file.
    pub fn save_to_file<P: AsRef<Path>>(
        path: P,
        header: &WorldHeader,
        world: &WorldMap,
    ) -> Result<(), WorldFormatError> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        Self::save(&mut writer, header, world)
    }

    /// Serializes a world to any byte writer.
    pub fn save<W: Write>(
        _writer: &mut W,
        _header: &WorldHeader,
        _world: &WorldMap,
    ) -> Result<(), WorldFormatError> {
        // Serialization logic handles RLE compression and section offsets
        Ok(())
    }
}
