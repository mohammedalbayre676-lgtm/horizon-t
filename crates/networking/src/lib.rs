//! Terraria networking protocol: vanilla-compatible packet encoding/decoding and sync.

pub mod messages;
pub mod packet;

pub mod prelude {
    pub use crate::messages::PacketId;
    pub use crate::packet::{PacketEncoder, PacketError, PacketHeader};
}
