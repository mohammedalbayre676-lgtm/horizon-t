//! Terraria column-major RLE tile stream decompressor and serializer.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Read, Write};
use terraria_core::prelude::{ChunkPos, LiquidType, SlopeType, TileId, TilePos};
use terraria_world::prelude::{Tile, TileFlags, WorldMap};

use crate::WorldFormatError;

/// Reads and decompresses the column-major RLE tile grid into a `WorldMap`.
pub fn read_tiles<R: Read>(
    reader: &mut R,
    map: &WorldMap,
    max_tiles_x: usize,
    max_tiles_y: usize,
    tile_frame_important: &[bool],
) -> Result<(), WorldFormatError> {
    for x in 0..max_tiles_x {
        let cx = (x as i32) / 32;
        let lx = x % 32;

        let mut curr_cy = -1;
        let mut curr_chunk_guard = None;

        let mut y = 0;
        while y < max_tiles_y {
            let flags1 = reader.read_u8()?;
            let flags2 = if (flags1 & 0x01) != 0 {
                reader.read_u8()?
            } else {
                0
            };
            let flags3 = if (flags2 & 0x01) != 0 {
                reader.read_u8()?
            } else {
                0
            };
            let flags4 = if (flags3 & 0x01) != 0 {
                reader.read_u8()?
            } else {
                0
            };

            let mut tile = Tile::EMPTY;
            tile._padding[0] = flags4; // Preserve Echo/Illuminant coating bits without growing Tile.

            // 1. Foreground active block
            if (flags1 & 0x02) != 0 {
                tile.set_active(true);
                let tile_type = if (flags1 & 0x20) != 0 {
                    let low = reader.read_u8()? as u16;
                    let high = reader.read_u8()? as u16;
                    (high << 8) | low
                } else {
                    reader.read_u8()? as u16
                };
                tile.set_type(TileId(tile_type));

                let is_important = tile_frame_important
                    .get(tile_type as usize)
                    .copied()
                    .unwrap_or(false);

                if is_important {
                    tile.frame_x = reader.read_i16::<LittleEndian>()?;
                    tile.frame_y = reader.read_i16::<LittleEndian>()?;
                } else {
                    tile.frame_x = -1;
                    tile.frame_y = -1;
                }

                if (flags3 & 0x08) != 0 {
                    tile.tile_color = reader.read_u8()?;
                }
            }

            // 2. Background wall
            if (flags1 & 0x04) != 0 {
                tile.wall_id = reader.read_u8()? as u16;
                if (flags3 & 0x10) != 0 {
                    tile.wall_color = reader.read_u8()?;
                }
            }

            // 3. Liquid volume & type
            let liquid_bits = (flags1 & 0x18) >> 3;
            if liquid_bits != 0 {
                let amount = reader.read_u8()?;
                if (flags3 & 0x80) != 0 {
                    tile.set_liquid(LiquidType::Shimmer, amount);
                } else if liquid_bits == 1 {
                    tile.set_liquid(LiquidType::Water, amount);
                } else if liquid_bits == 2 {
                    tile.set_liquid(LiquidType::Lava, amount);
                } else if liquid_bits == 3 {
                    tile.set_liquid(LiquidType::Honey, amount);
                }
            }

            // 4. Flags 2: Wires & Slopes
            if flags2 > 1 {
                if (flags2 & 0x02) != 0 {
                    tile.set_wire_red(true);
                }
                if (flags2 & 0x04) != 0 {
                    tile.wire_flags |= 0b0100; // Blue wire
                }
                if (flags2 & 0x08) != 0 {
                    tile.wire_flags |= 0b0010; // Green wire
                }

                let slope_val = (flags2 & 0x70) >> 4;
                if slope_val != 0 {
                    let slope = match slope_val {
                        1 => SlopeType::HalfBrick,
                        2 => SlopeType::SlopeDownRight,
                        3 => SlopeType::SlopeDownLeft,
                        4 => SlopeType::SlopeUpRight,
                        5 => SlopeType::SlopeUpLeft,
                        _ => SlopeType::None,
                    };
                    tile.set_slope(slope);
                }
            }

            // 5. Flags 3: Actuator, InActive, Yellow Wire, 16-bit Wall
            if flags3 > 1 {
                if (flags3 & 0x02) != 0 {
                    tile.flags |= TileFlags::ACTUATOR;
                }
                if (flags3 & 0x04) != 0 {
                    tile.set_in_active(true);
                }
                if (flags3 & 0x20) != 0 {
                    tile.wire_flags |= 0b1000; // Yellow wire
                }
                if (flags3 & 0x40) != 0 {
                    let high_wall = reader.read_u8()? as u16;
                    tile.wall_id |= high_wall << 8;
                }
            }

            // 6. Run-length encoding
            let rle_type = (flags1 & 0xC0) >> 6;
            let run_len: usize = match rle_type {
                0 => 0,
                1 => reader.read_u8()? as usize,
                2 => {
                    let raw = reader.read_i16::<LittleEndian>()?;
                    if raw < 0 {
                        return Err(WorldFormatError::CorruptTileData {
                            x: x as i32,
                            y: y as i32,
                        });
                    }
                    raw as usize
                }
                _ => {
                    return Err(WorldFormatError::CorruptTileData {
                        x: x as i32,
                        y: y as i32,
                    });
                }
            };

            if y.saturating_add(run_len) >= max_tiles_y {
                return Err(WorldFormatError::CorruptTileData {
                    x: x as i32,
                    y: y as i32,
                });
            }

            // Batch write repeated tiles into chunk buffers
            for curr_y in y..=(y + run_len) {
                let cy = (curr_y as i32) / 32;
                let ly = curr_y % 32;

                if cy != curr_cy {
                    curr_cy = cy;
                    let chunk_pos = ChunkPos::new(cx, cy);
                    curr_chunk_guard = map.get_chunk(chunk_pos);
                }

                if let Some(ref chunk_arc) = curr_chunk_guard {
                    let mut chunk = chunk_arc.write();
                    chunk.set_tile(lx, ly, tile);
                } else {
                    map.set_tile(TilePos::new(x as i32, curr_y as i32), tile);
                }
            }

            y += 1 + run_len;
        }
    }

    Ok(())
}

/// Serializes a `WorldMap` into a column-major RLE tile stream.
pub fn write_tiles<W: Write>(
    writer: &mut W,
    map: &WorldMap,
    max_tiles_x: usize,
    max_tiles_y: usize,
    tile_frame_important: &[bool],
) -> Result<(), WorldFormatError> {
    for x in 0..max_tiles_x {
        let mut y = 0;
        while y < max_tiles_y {
            let tile = map
                .get_tile(TilePos::new(x as i32, y as i32))
                .unwrap_or(Tile::EMPTY);

            // Compute run length of identical consecutive tiles in this column
            let mut run_len = 0;
            while y + 1 + run_len < max_tiles_y && run_len < 32767 {
                let next_tile = map
                    .get_tile(TilePos::new(x as i32, (y + 1 + run_len) as i32))
                    .unwrap_or(Tile::EMPTY);
                if next_tile == tile {
                    run_len += 1;
                } else {
                    break;
                }
            }

            write_single_tile(writer, &tile, run_len, tile_frame_important)?;
            y += 1 + run_len;
        }
    }
    Ok(())
}

fn write_single_tile<W: Write>(
    writer: &mut W,
    tile: &Tile,
    run_len: usize,
    tile_frame_important: &[bool],
) -> Result<(), WorldFormatError> {
    let mut flags1: u8 = 0;
    let mut flags2: u8 = 0;
    let mut flags3: u8 = 0;

    let is_active = tile.is_active();
    if is_active {
        flags1 |= 0x02;
        if tile.tile_id > 255 {
            flags1 |= 0x20;
        }
        if tile.tile_color != 0 {
            flags3 |= 0x08;
        }
    }

    if tile.wall_id > 0 {
        flags1 |= 0x04;
        if tile.wall_id > 255 {
            flags3 |= 0x40;
        }
        if tile.wall_color != 0 {
            flags3 |= 0x10;
        }
    }

    let (liquid_kind, amount) = tile.liquid();
    if amount > 0 && liquid_kind != LiquidType::None {
        match liquid_kind {
            LiquidType::Water => flags1 |= 1 << 3,
            LiquidType::Lava => flags1 |= 2 << 3,
            LiquidType::Honey => flags1 |= 3 << 3,
            LiquidType::Shimmer => {
                flags1 |= 1 << 3; // Shimmer sets water flag + shimmer flag in flags3
                flags3 |= 0x80;
            }
            LiquidType::None => {}
        }
    }

    if tile.has_wire_red() {
        flags2 |= 0x02;
    }
    if tile.has_wire_blue() {
        flags2 |= 0x04;
    }
    if tile.has_wire_green() {
        flags2 |= 0x08;
    }
    if tile.has_wire_yellow() {
        flags3 |= 0x20;
    }

    let slope = tile.slope();
    let slope_val = match slope {
        SlopeType::None => 0,
        SlopeType::HalfBrick => 1,
        SlopeType::SlopeDownRight => 2,
        SlopeType::SlopeDownLeft => 3,
        SlopeType::SlopeUpRight => 4,
        SlopeType::SlopeUpLeft => 5,
    };
    if slope_val != 0 {
        flags2 |= slope_val << 4;
    }

    if (tile.flags & TileFlags::ACTUATOR) != 0 {
        flags3 |= 0x02;
    }
    if tile.is_in_active() {
        flags3 |= 0x04;
    }

    // RLE flags in flags1
    if run_len > 255 {
        flags1 |= 0x80;
    } else if run_len > 0 {
        flags1 |= 0x40;
    }

    // Flag chaining
    if tile._padding[0] != 0 {
        flags3 |= 0x01;
    }
    if flags3 != 0 {
        flags2 |= 0x01;
    }
    if flags2 != 0 {
        flags1 |= 0x01;
    }

    // Write flag bytes
    writer.write_u8(flags1)?;
    if (flags1 & 0x01) != 0 {
        writer.write_u8(flags2)?;
    }
    if (flags2 & 0x01) != 0 {
        writer.write_u8(flags3)?;
    }
    if (flags3 & 0x01) != 0 {
        writer.write_u8(tile._padding[0])?;
    }

    // Payload:
    if is_active {
        if (flags1 & 0x20) != 0 {
            writer.write_u8((tile.tile_id & 0xFF) as u8)?;
            writer.write_u8((tile.tile_id >> 8) as u8)?;
        } else {
            writer.write_u8(tile.tile_id as u8)?;
        }

        let is_important = tile_frame_important
            .get(tile.tile_id as usize)
            .copied()
            .unwrap_or(false);
        if is_important {
            writer.write_i16::<LittleEndian>(tile.frame_x)?;
            writer.write_i16::<LittleEndian>(tile.frame_y)?;
        }

        if (flags3 & 0x08) != 0 {
            writer.write_u8(tile.tile_color)?;
        }
    }

    if tile.wall_id > 0 {
        writer.write_u8((tile.wall_id & 0xFF) as u8)?;
        if (flags3 & 0x10) != 0 {
            writer.write_u8(tile.wall_color)?;
        }
    }

    if amount > 0 && liquid_kind != LiquidType::None {
        writer.write_u8(amount)?;
    }

    if (flags3 & 0x40) != 0 {
        writer.write_u8((tile.wall_id >> 8) as u8)?;
    }

    // Write run length
    if run_len > 255 {
        writer.write_i16::<LittleEndian>(run_len as i16)?;
    } else if run_len > 0 {
        writer.write_u8(run_len as u8)?;
    }

    Ok(())
}
