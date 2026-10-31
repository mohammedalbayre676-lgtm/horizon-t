//! Vanilla Terraria packet message definitions and packet IDs.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum PacketId {
    ConnectRequest = 1,
    Disconnect = 2,
    ContinueConnecting = 3,
    PlayerInfo = 4,
    PlayerInventorySlot = 5,
    WorldInfo = 7,
    RequestSection = 8,
    TileSection = 10,
    TileFrameSection = 11,
    PlayerUpdate = 13,
    PlayerActive = 14,
    PlayerHp = 16,
    ModifyTile = 17,
    TimeSet = 18,
    DoorToggle = 19,
    TileSquare = 20,
    ItemDrop = 21,
    ItemOwner = 22,
    NpcUpdate = 23,
    StrikeNpc = 28,
    ProjectileUpdate = 27,
    ChatText = 25,
    SyncEquipment = 5,
    NetModules = 82,
}
