//! Packet serialization framing and binary streams.

use std::io::Cursor;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use thiserror::Error;
use crate::messages::PacketId;

#[derive(Error, Debug)]
pub enum PacketError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Unknown packet type: {0}")]
    UnknownPacket(u8),
}

pub struct PacketHeader {
    pub length: u16,
    pub packet_id: PacketId,
}

pub struct PacketEncoder;

impl PacketEncoder {
    pub fn encode_packet(packet_id: PacketId, payload: &[u8]) -> Vec<u8> {
        let total_length = (payload.len() + 3) as u16;
        let mut buf = Vec::with_capacity(total_length as usize);
        buf.write_u16::<LittleEndian>(total_length).unwrap();
        buf.write_u8(packet_id as u8).unwrap();
        buf.extend_from_slice(payload);
        buf
    }

    pub fn decode_header(bytes: &[u8]) -> Result<Option<(PacketHeader, usize)>, PacketError> {
        if bytes.len() < 3 {
            return Ok(None);
        }
        let mut cursor = Cursor::new(bytes);
        let length = cursor.read_u16::<LittleEndian>()?;
        let id_byte = cursor.read_u8()?;
        // Match known PacketId
        let packet_id = match id_byte {
            1 => PacketId::ConnectRequest,
            2 => PacketId::Disconnect,
            3 => PacketId::ContinueConnecting,
            4 => PacketId::PlayerInfo,
            5 => PacketId::PlayerInventorySlot,
            7 => PacketId::WorldInfo,
            8 => PacketId::RequestSection,
            10 => PacketId::TileSection,
            13 => PacketId::PlayerUpdate,
            17 => PacketId::ModifyTile,
            20 => PacketId::TileSquare,
            23 => PacketId::NpcUpdate,
            27 => PacketId::ProjectileUpdate,
            28 => PacketId::StrikeNpc,
            82 => PacketId::NetModules,
            _ => return Err(PacketError::UnknownPacket(id_byte)),
        };

        Ok(Some((
            PacketHeader { length, packet_id },
            length as usize,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_framing_encode_decode() {
        let payload = [0xAA, 0xBB, 0xCC];
        let bytes = PacketEncoder::encode_packet(PacketId::PlayerInfo, &payload);

        assert_eq!(bytes.len(), 6); // 2 len + 1 id + 3 payload
        let (header, total_len) = PacketEncoder::decode_header(&bytes).unwrap().unwrap();
        assert_eq!(total_len, 6);
        assert_eq!(header.length, 6);
        assert_eq!(header.packet_id, PacketId::PlayerInfo);
    }
}
