//! Terraria v1.4.5.0 binary packet framing and serialization.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use terraria_core::prelude::{Direction, ItemId, TilePos, CHUNK_AREA};
use terraria_items::inventory_slot::SLOT_COUNT;
use terraria_items::prelude::Item;
use terraria_world::tile::Tile;
use thiserror::Error;

/// Container-era version number retained in the private Horizon-T handshake.
pub const PROTOCOL_VERSION_1_4_5_0: u32 = 315;
/// Horizon-T peers must agree on this wire format revision.
pub const VERSION_STRING_1_4_5_0: &str = "Horizon-T/terrain-17";

/// Terraria packet type IDs matching official `Terraria.ID.MessageID`.
pub const PACKET_ID_CONNECT_REQUEST: u8 = 1; // MessageID.Hello
pub const PACKET_ID_DISCONNECT: u8 = 2; // MessageID.Kick
pub const PACKET_ID_PLAYER_INFO: u8 = 4; // MessageID.SyncPlayer / PlayerInfo
pub const PACKET_ID_WORLD_DATA_HEADER: u8 = 7; // MessageID.WorldData
pub const PACKET_ID_PLAYER_SYNC: u8 = 13; // MessageID.PlayerControls
pub const PACKET_ID_PEER_DISCONNECTED: u8 = 14; // MessageID.PlayerActive
pub const PACKET_ID_TILE_CHANGE: u8 = 17; // MessageID.TileManipulation
pub const PACKET_ID_NPC_SYNC: u8 = 23; // MessageID.SyncNPC
pub const PACKET_ID_SYNC_PROJECTILE: u8 = 27; // MessageID.SyncProjectile
pub const PACKET_ID_TOGGLE_PVP: u8 = 30; // MessageID.TogglePVP
pub const PACKET_ID_CHAT_MESSAGE: u8 = 82; // MessageID.NetModules (NetTextModule)
const PACKET_ID_MECHANISM_REQUEST: u8 = 239; // Reassigned in Horizon-T/terrain-17 to free ID 253 for FishingState
const PACKET_ID_TERRAIN_CHUNK: u8 = 240; // Horizon-T extension
const PACKET_ID_BUILD_REQUEST: u8 = 241;
const PACKET_ID_GUEST_INVENTORY: u8 = 242;
const PACKET_ID_MELEE_REQUEST: u8 = 243;
const PACKET_ID_ENCOUNTER_FRAME: u8 = 244;
const PACKET_ID_BOW_REQUEST: u8 = 245;
const PACKET_ID_PROJECTILE_FRAME: u8 = 246;
const PACKET_ID_CRAFT_REQUEST: u8 = 247;
const PACKET_ID_INVENTORY_MOVE: u8 = 248;
const PACKET_ID_PEER_ARMOR: u8 = 249;
const PACKET_ID_QUICK_HEAL: u8 = 250;
const PACKET_ID_CAST_REQUEST: u8 = 251;
const PACKET_ID_USE_MANA_CRYSTAL: u8 = 252;
pub const PACKET_ID_FISHING_STATE: u8 = 253;
pub const PACKET_ID_PLAYER_TELEPORT: u8 = 254;
pub const PACKET_ID_FISHING_CAST_REQUEST: u8 = 255;
pub const MAX_ENCOUNTER_NPCS: usize = 128;
pub const MAX_ENCOUNTER_DROPS: usize = 128;
pub const MAX_VISIBLE_PROJECTILES: usize = 128;

/// Network protocol error types.
#[derive(Debug, Error)]
pub enum NetError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("UTF-8 decoding error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("Invalid frame length: {0} (must be >= 3)")]
    InvalidFrameLength(u16),
    #[error("Unknown packet ID: {0}")]
    UnknownPacketId(u8),
    #[error("Payload truncated or malformed")]
    PayloadTruncated,
    #[error("Packet exceeds maximum length: {0} bytes")]
    PacketTooLarge(usize),
    #[error("Invalid tile action: {0}")]
    InvalidAction(u8),
    #[error("Invalid direction value: {0}")]
    InvalidDirection(i8),
    #[error("Session ID {0} not found")]
    SessionNotFound(u8),
    #[error("Server is full (maximum capacity reached)")]
    ServerFull,
    #[error("Version mismatch: expected {expected}, got {got}")]
    VersionMismatch { expected: u32, got: u32 },
    #[error("Connection closed by peer")]
    ConnectionClosed,
    #[error("Disconnected: {0}")]
    Disconnected(String),
    #[error("Trailing unread bytes in payload: {0} bytes remaining")]
    TrailingBytes(usize),
    #[error("Non-finite float value in payload")]
    NonFiniteFloat,
}

/// Actions for `NetPacket::TileChange`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum TileChangeAction {
    KillTile = 0,
    PlaceTile = 1,
    KillWall = 2,
    PlaceWall = 3,
    KillTileNoItem = 4,
    PlaceWire = 5,
    KillWire = 6,
    PoundTile = 7,
    SlopeTile = 8,
    SetLiquid = 9,
}

impl TryFrom<u8> for TileChangeAction {
    type Error = NetError;

    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(Self::KillTile),
            1 => Ok(Self::PlaceTile),
            2 => Ok(Self::KillWall),
            3 => Ok(Self::PlaceWall),
            4 => Ok(Self::KillTileNoItem),
            5 => Ok(Self::PlaceWire),
            6 => Ok(Self::KillWire),
            7 => Ok(Self::PoundTile),
            8 => Ok(Self::SlopeTile),
            9 => Ok(Self::SetLiquid),
            other => Err(NetError::InvalidAction(other)),
        }
    }
}

/// Core Terraria v1.4.5.0 multiplayer packet enum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NpcView {
    pub id: u32,
    pub npc_type: i32,
    pub name: String,
    pub pos: Vec2,
    pub size: Vec2,
    pub direction: Direction,
    pub hp: i32,
    pub max_hp: i32,
    pub animation_frame: u16,
    pub rotation: f32,
    pub flags: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropView {
    pub id: u32,
    pub pos: Vec2,
    pub item: Item,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectileView {
    pub id: u32,
    pub kind: u16,
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub rotation: f32,
    pub lifetime_ticks: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestKey(pub [u8; 32]);

impl std::fmt::Debug for GuestKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("GuestKey(..)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryMove {
    pub from: u8,
    pub to: u8,
    pub expected_from: Item,
    pub expected_to: Item,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrozenView {
    pub ticks: u16,
    pub position: Vec2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestManaView {
    pub current: u16,
    pub maximum: u16,
    pub cast: bool,
    pub restored: bool,
}

impl GuestManaView {
    fn valid(self) -> bool {
        (20..=400).contains(&self.maximum) && self.current <= self.maximum
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NetPacket {
    /// Client handshake initiation packet.
    ConnectRequest {
        protocol_version: u32,
        version_string: String,
        guest_key: Option<GuestKey>,
        #[serde(default)]
        password: String,
    },
    /// Player identity, slot assignment, and difficulty.
    PlayerInfo {
        player_id: u8,
        name: String,
        difficulty: u8,
    },
    /// Continuous 60 Hz kinematic position, velocity, health, and facing sync.
    PlayerSync {
        id: u8,
        pos: Vec2,
        vel: Vec2,
        hp: i32,
        max_hp: i32,
        direction: Direction,
    },
    /// Authoritative world header and environmental constants.
    WorldDataHeader {
        time: f64,
        is_day: bool,
        moon_phase: u8,
        max_tiles_x: i32,
        max_tiles_y: i32,
        spawn_x: i32,
        spawn_y: i32,
        world_surface: f64,
        rock_layer: f64,
        world_id: i32,
        world_name: String,
        game_mode: u8,
    },
    /// Incremental tile modification, placement, destruction, and fluid update.
    TileChange {
        x: i32,
        y: i32,
        tile_id: u16,
        action: TileChangeAction,
        wall_id: u16,
        liquid: u8,
    },
    /// Host-only snapshot of one chunk, encoded with tile runs.
    TerrainChunk {
        x: i32,
        y: i32,
        tiles: Vec<Tile>,
    },
    /// A guest asks the host to use a session tool or material at a tile.
    BuildRequest {
        x: i32,
        y: i32,
        item_id: u16,
    },
    /// A guest asks the host to interact with a mechanism at a tile.
    MechanismRequest {
        x: i32,
        y: i32,
    },
    CraftRequest {
        recipe_id: u16,
    },
    InventoryMove(InventoryMove),
    /// Host-selected visible armor IDs, with zero for an empty layer.
    PeerArmor {
        player_id: u8,
        armor: [u16; 3],
    },
    /// The host reports the guest's storage in the stable inventory slot order.
    GuestInventory {
        items: Vec<Item>,
        picked_up: bool,
    },
    MeleeRequest {
        direction: Direction,
    },
    BowRequest {
        aim: Vec2,
    },
    CastRequest {
        item_id: u16,
        aim: Vec2,
    },
    ProjectileFrame {
        projectiles: Vec<ProjectileView>,
    },
    EncounterFrame {
        guest_hp: u8,
        mana: GuestManaView,
        potion_sickness_ticks: u16,
        poisoned_ticks: u16,
        frozen: Option<FrozenView>,
        npcs: Vec<NpcView>,
        drops: Vec<DropView>,
    },
    QuickHeal,
    UseManaCrystal,
    /// Server-authoritative mob / boss position and state synchronization.
    NpcSync {
        npc_id: i16,
        npc_type: i32,
        pos: Vec2,
        vel: Vec2,
        hp: i32,
        max_hp: i32,
        target: i16,
        direction: Direction,
    },
    /// Player text and system announcement message.
    ChatMessage {
        sender_id: u8,
        text: String,
    },
    /// Explicit connection termination notice.
    Disconnect {
        reason: String,
    },
    /// Notification that a peer player has disconnected.
    PeerDisconnected {
        player_id: u8,
    },
    /// Projectile spawn/update synchronization.
    SyncProjectile {
        id: u16,
        owner: u8,
        proj_type: u16,
        pos: Vec2,
        vel: Vec2,
        damage: i16,
    },
    /// Player PvP / team toggle synchronization.
    TogglePvp {
        player_id: u8,
        pvp: bool,
        team: u8,
    },
    /// Server-authoritative player teleportation.
    PlayerTeleport {
        player_id: u8,
        position: Vec2,
    },
    /// Client request to cast or reel in a fishing line at `target_tile`.
    FishingCastRequest {
        target_tile: TilePos,
    },
    /// Server-authoritative visible bobber and bite state broadcast to caster and peers.
    FishingState {
        player_id: u8,
        active: bool,
        bobber: Vec2,
        biting: bool,
    },
}

impl NetPacket {
    /// Returns the message ID header byte.
    #[inline]
    pub fn packet_id(&self) -> u8 {
        match self {
            Self::ConnectRequest { .. } => PACKET_ID_CONNECT_REQUEST,
            Self::Disconnect { .. } => PACKET_ID_DISCONNECT,
            Self::PlayerInfo { .. } => PACKET_ID_PLAYER_INFO,
            Self::WorldDataHeader { .. } => PACKET_ID_WORLD_DATA_HEADER,
            Self::PlayerSync { .. } => PACKET_ID_PLAYER_SYNC,
            Self::TileChange { .. } => PACKET_ID_TILE_CHANGE,
            Self::TerrainChunk { .. } => PACKET_ID_TERRAIN_CHUNK,
            Self::BuildRequest { .. } => PACKET_ID_BUILD_REQUEST,
            Self::MechanismRequest { .. } => PACKET_ID_MECHANISM_REQUEST,
            Self::CraftRequest { .. } => PACKET_ID_CRAFT_REQUEST,
            Self::InventoryMove(_) => PACKET_ID_INVENTORY_MOVE,
            Self::PeerArmor { .. } => PACKET_ID_PEER_ARMOR,
            Self::GuestInventory { .. } => PACKET_ID_GUEST_INVENTORY,
            Self::MeleeRequest { .. } => PACKET_ID_MELEE_REQUEST,
            Self::BowRequest { .. } => PACKET_ID_BOW_REQUEST,
            Self::CastRequest { .. } => PACKET_ID_CAST_REQUEST,
            Self::ProjectileFrame { .. } => PACKET_ID_PROJECTILE_FRAME,
            Self::EncounterFrame { .. } => PACKET_ID_ENCOUNTER_FRAME,
            Self::QuickHeal => PACKET_ID_QUICK_HEAL,
            Self::UseManaCrystal => PACKET_ID_USE_MANA_CRYSTAL,
            Self::NpcSync { .. } => PACKET_ID_NPC_SYNC,
            Self::ChatMessage { .. } => PACKET_ID_CHAT_MESSAGE,
            Self::PeerDisconnected { .. } => PACKET_ID_PEER_DISCONNECTED,
            Self::SyncProjectile { .. } => PACKET_ID_SYNC_PROJECTILE,
            Self::TogglePvp { .. } => PACKET_ID_TOGGLE_PVP,
            Self::PlayerTeleport { .. } => PACKET_ID_PLAYER_TELEPORT,
            Self::FishingCastRequest { .. } => PACKET_ID_FISHING_CAST_REQUEST,
            Self::FishingState { .. } => PACKET_ID_FISHING_STATE,
        }
    }

    /// Descriptive name for debugging and tracing.
    pub fn packet_name(&self) -> &'static str {
        match self {
            Self::ConnectRequest { .. } => "ConnectRequest",
            Self::Disconnect { .. } => "Disconnect",
            Self::PlayerInfo { .. } => "PlayerInfo",
            Self::WorldDataHeader { .. } => "WorldDataHeader",
            Self::PlayerSync { .. } => "PlayerSync",
            Self::TileChange { .. } => "TileChange",
            Self::TerrainChunk { .. } => "TerrainChunk",
            Self::BuildRequest { .. } => "BuildRequest",
            Self::MechanismRequest { .. } => "MechanismRequest",
            Self::CraftRequest { .. } => "CraftRequest",
            Self::InventoryMove(_) => "InventoryMove",
            Self::PeerArmor { .. } => "PeerArmor",
            Self::GuestInventory { .. } => "GuestInventory",
            Self::MeleeRequest { .. } => "MeleeRequest",
            Self::BowRequest { .. } => "BowRequest",
            Self::CastRequest { .. } => "CastRequest",
            Self::ProjectileFrame { .. } => "ProjectileFrame",
            Self::EncounterFrame { .. } => "EncounterFrame",
            Self::QuickHeal => "QuickHeal",
            Self::UseManaCrystal => "UseManaCrystal",
            Self::NpcSync { .. } => "NpcSync",
            Self::ChatMessage { .. } => "ChatMessage",
            Self::PeerDisconnected { .. } => "PeerDisconnected",
            Self::SyncProjectile { .. } => "SyncProjectile",
            Self::TogglePvp { .. } => "TogglePvp",
            Self::PlayerTeleport { .. } => "PlayerTeleport",
            Self::FishingCastRequest { .. } => "FishingCastRequest",
            Self::FishingState { .. } => "FishingState",
        }
    }

    /// Encodes the packet payload into a binary byte vector.
    pub fn encode_payload(&self) -> Result<Vec<u8>, NetError> {
        let mut buf = Vec::new();
        match self {
            Self::ConnectRequest {
                protocol_version,
                version_string,
                guest_key,
                password,
            } => {
                buf.write_u32::<LittleEndian>(*protocol_version)?;
                write_string(&mut buf, version_string)?;
                buf.write_u8(u8::from(guest_key.is_some()))?;
                if let Some(key) = guest_key {
                    buf.write_all(&key.0)?;
                }
                write_string(&mut buf, password)?;
            }
            Self::PlayerInfo {
                player_id,
                name,
                difficulty,
            } => {
                buf.write_u8(*player_id)?;
                write_string(&mut buf, name)?;
                buf.write_u8(*difficulty)?;
            }
            Self::PlayerSync {
                id,
                pos,
                vel,
                hp,
                max_hp,
                direction,
            } => {
                buf.write_u8(*id)?;
                buf.write_f32::<LittleEndian>(pos.x)?;
                buf.write_f32::<LittleEndian>(pos.y)?;
                buf.write_f32::<LittleEndian>(vel.x)?;
                buf.write_f32::<LittleEndian>(vel.y)?;
                buf.write_i32::<LittleEndian>(*hp)?;
                buf.write_i32::<LittleEndian>(*max_hp)?;
                buf.write_i8(direction_to_i8(*direction))?;
            }
            Self::WorldDataHeader {
                time,
                is_day,
                moon_phase,
                max_tiles_x,
                max_tiles_y,
                spawn_x,
                spawn_y,
                world_surface,
                rock_layer,
                world_id,
                world_name,
                game_mode,
            } => {
                buf.write_f64::<LittleEndian>(*time)?;
                buf.write_u8(if *is_day { 1 } else { 0 })?;
                buf.write_u8(*moon_phase)?;
                buf.write_i32::<LittleEndian>(*max_tiles_x)?;
                buf.write_i32::<LittleEndian>(*max_tiles_y)?;
                buf.write_i32::<LittleEndian>(*spawn_x)?;
                buf.write_i32::<LittleEndian>(*spawn_y)?;
                buf.write_f64::<LittleEndian>(*world_surface)?;
                buf.write_f64::<LittleEndian>(*rock_layer)?;
                buf.write_i32::<LittleEndian>(*world_id)?;
                write_string(&mut buf, world_name)?;
                buf.write_u8(*game_mode)?;
            }
            Self::TileChange {
                x,
                y,
                tile_id,
                action,
                wall_id,
                liquid,
            } => {
                buf.write_i32::<LittleEndian>(*x)?;
                buf.write_i32::<LittleEndian>(*y)?;
                buf.write_u16::<LittleEndian>(*tile_id)?;
                buf.write_u8(*action as u8)?;
                buf.write_u16::<LittleEndian>(*wall_id)?;
                buf.write_u8(*liquid)?;
            }
            Self::TerrainChunk { x, y, tiles } => {
                if tiles.len() != CHUNK_AREA {
                    return Err(NetError::PayloadTruncated);
                }
                buf.write_i32::<LittleEndian>(*x)?;
                buf.write_i32::<LittleEndian>(*y)?;
                encode_chunk_tiles(&mut buf, tiles)?;
            }
            Self::BuildRequest { x, y, item_id } => {
                buf.write_i32::<LittleEndian>(*x)?;
                buf.write_i32::<LittleEndian>(*y)?;
                buf.write_u16::<LittleEndian>(*item_id)?;
            }
            Self::MechanismRequest { x, y } => {
                buf.write_i32::<LittleEndian>(*x)?;
                buf.write_i32::<LittleEndian>(*y)?;
            }
            Self::CraftRequest { recipe_id } => {
                buf.write_u16::<LittleEndian>(*recipe_id)?;
            }
            Self::InventoryMove(request) => {
                buf.write_u8(request.from)?;
                buf.write_u8(request.to)?;
                write_item(&mut buf, request.expected_from)?;
                write_item(&mut buf, request.expected_to)?;
            }
            Self::PeerArmor { player_id, armor } => {
                buf.write_u8(*player_id)?;
                for item in armor {
                    buf.write_u16::<LittleEndian>(*item)?;
                }
            }
            Self::GuestInventory { items, picked_up } => {
                if items.len() != SLOT_COUNT {
                    return Err(NetError::PayloadTruncated);
                }
                buf.write_u8(u8::from(*picked_up))?;
                for item in items {
                    write_item(&mut buf, *item)?;
                }
            }
            Self::MeleeRequest { direction } => buf.write_i8(direction_to_i8(*direction))?,
            Self::BowRequest { aim } => {
                buf.write_f32::<LittleEndian>(aim.x)?;
                buf.write_f32::<LittleEndian>(aim.y)?;
            }
            Self::CastRequest { item_id, aim } => {
                buf.write_u16::<LittleEndian>(*item_id)?;
                buf.write_f32::<LittleEndian>(aim.x)?;
                buf.write_f32::<LittleEndian>(aim.y)?;
            }
            Self::ProjectileFrame { projectiles } => {
                if projectiles.len() > MAX_VISIBLE_PROJECTILES {
                    return Err(NetError::PayloadTruncated);
                }
                buf.write_u8(projectiles.len() as u8)?;
                for projectile in projectiles {
                    buf.write_u32::<LittleEndian>(projectile.id)?;
                    buf.write_u16::<LittleEndian>(projectile.kind)?;
                    for component in [
                        projectile.pos.x,
                        projectile.pos.y,
                        projectile.vel.x,
                        projectile.vel.y,
                        projectile.size.x,
                        projectile.size.y,
                        projectile.rotation,
                    ] {
                        buf.write_f32::<LittleEndian>(component)?;
                    }
                    buf.write_u32::<LittleEndian>(projectile.lifetime_ticks)?;
                }
            }
            Self::EncounterFrame {
                guest_hp,
                mana,
                potion_sickness_ticks,
                poisoned_ticks,
                frozen,
                npcs,
                drops,
            } => {
                if npcs.len() > MAX_ENCOUNTER_NPCS
                    || drops.len() > MAX_ENCOUNTER_DROPS
                    || *guest_hp > 100
                    || !mana.valid()
                {
                    return Err(NetError::PayloadTruncated);
                }
                buf.write_u8(*guest_hp)?;
                buf.write_u16::<LittleEndian>(mana.current)?;
                buf.write_u16::<LittleEndian>(mana.maximum)?;
                buf.write_u8(u8::from(mana.cast))?;
                buf.write_u8(u8::from(mana.restored))?;
                buf.write_u16::<LittleEndian>(*potion_sickness_ticks)?;
                buf.write_u16::<LittleEndian>(*poisoned_ticks)?;
                if let Some(view) = frozen {
                    if view.ticks == 0 || !view.position.is_finite() {
                        return Err(NetError::PayloadTruncated);
                    }
                    buf.write_u16::<LittleEndian>(view.ticks)?;
                    buf.write_f32::<LittleEndian>(view.position.x)?;
                    buf.write_f32::<LittleEndian>(view.position.y)?;
                } else {
                    buf.write_u16::<LittleEndian>(0)?;
                }
                buf.write_u8(npcs.len() as u8)?;
                for npc in npcs {
                    npc.encode(&mut buf)?;
                }
                buf.write_u8(drops.len() as u8)?;
                for drop in drops {
                    buf.write_u32::<LittleEndian>(drop.id)?;
                    buf.write_f32::<LittleEndian>(drop.pos.x)?;
                    buf.write_f32::<LittleEndian>(drop.pos.y)?;
                    write_item(&mut buf, drop.item)?;
                }
            }
            Self::QuickHeal | Self::UseManaCrystal => {}
            Self::NpcSync {
                npc_id,
                npc_type,
                pos,
                vel,
                hp,
                max_hp,
                target,
                direction,
            } => {
                buf.write_i16::<LittleEndian>(*npc_id)?;
                buf.write_i32::<LittleEndian>(*npc_type)?;
                buf.write_f32::<LittleEndian>(pos.x)?;
                buf.write_f32::<LittleEndian>(pos.y)?;
                buf.write_f32::<LittleEndian>(vel.x)?;
                buf.write_f32::<LittleEndian>(vel.y)?;
                buf.write_i32::<LittleEndian>(*hp)?;
                buf.write_i32::<LittleEndian>(*max_hp)?;
                buf.write_i16::<LittleEndian>(*target)?;
                buf.write_i8(direction_to_i8(*direction))?;
            }
            Self::ChatMessage { sender_id, text } => {
                buf.write_u8(*sender_id)?;
                write_string(&mut buf, text)?;
            }
            Self::Disconnect { reason } => {
                write_string(&mut buf, reason)?;
            }
            Self::PeerDisconnected { player_id } => {
                buf.write_u8(*player_id)?;
            }
            Self::SyncProjectile {
                id,
                owner,
                proj_type,
                pos,
                vel,
                damage,
            } => {
                buf.write_u16::<LittleEndian>(*id)?;
                buf.write_u8(*owner)?;
                buf.write_u16::<LittleEndian>(*proj_type)?;
                buf.write_f32::<LittleEndian>(pos.x)?;
                buf.write_f32::<LittleEndian>(pos.y)?;
                buf.write_f32::<LittleEndian>(vel.x)?;
                buf.write_f32::<LittleEndian>(vel.y)?;
                buf.write_i16::<LittleEndian>(*damage)?;
            }
            Self::TogglePvp {
                player_id,
                pvp,
                team,
            } => {
                buf.write_u8(*player_id)?;
                buf.write_u8(if *pvp { 1 } else { 0 })?;
                buf.write_u8(*team)?;
            }
            Self::PlayerTeleport {
                player_id,
                position,
            } => {
                buf.write_u8(*player_id)?;
                buf.write_f32::<LittleEndian>(position.x)?;
                buf.write_f32::<LittleEndian>(position.y)?;
            }
            Self::FishingCastRequest { target_tile } => {
                buf.write_i32::<LittleEndian>(target_tile.x)?;
                buf.write_i32::<LittleEndian>(target_tile.y)?;
            }
            Self::FishingState {
                player_id,
                active,
                bobber,
                biting,
            } => {
                buf.write_u8(*player_id)?;
                buf.write_u8(u8::from(*active))?;
                buf.write_f32::<LittleEndian>(bobber.x)?;
                buf.write_f32::<LittleEndian>(bobber.y)?;
                buf.write_u8(u8::from(*biting))?;
            }
        }
        Ok(buf)
    }

    /// Decodes a packet payload given the message ID and payload byte slice.
    pub fn decode_payload(packet_id: u8, payload: &[u8]) -> Result<Self, NetError> {
        let mut cursor = Cursor::new(payload);
        let packet = match packet_id {
            PACKET_ID_CONNECT_REQUEST => {
                let protocol_version = cursor.read_u32::<LittleEndian>()?;
                let version_string = read_string(&mut cursor)?;
                let guest_key =
                    if cursor.position() == payload.len() as u64 || !read_flag(&mut cursor)? {
                        None
                    } else {
                        let mut bytes = [0; 32];
                        cursor.read_exact(&mut bytes)?;
                        Some(GuestKey(bytes))
                    };
                let password = if cursor.position() == payload.len() as u64 {
                    String::new()
                } else {
                    read_string(&mut cursor)?
                };
                Ok(Self::ConnectRequest {
                    protocol_version,
                    version_string,
                    guest_key,
                    password,
                })
            }
            PACKET_ID_DISCONNECT => {
                let reason = read_string(&mut cursor)?;
                Ok(Self::Disconnect { reason })
            }
            PACKET_ID_PLAYER_INFO => {
                let player_id = cursor.read_u8()?;
                let name = read_string(&mut cursor)?;
                let difficulty = cursor.read_u8()?;
                Ok(Self::PlayerInfo {
                    player_id,
                    name,
                    difficulty,
                })
            }
            PACKET_ID_WORLD_DATA_HEADER => {
                let time = cursor.read_f64::<LittleEndian>()?;
                let is_day = cursor.read_u8()? != 0;
                let moon_phase = cursor.read_u8()?;
                let max_tiles_x = cursor.read_i32::<LittleEndian>()?;
                let max_tiles_y = cursor.read_i32::<LittleEndian>()?;
                let spawn_x = cursor.read_i32::<LittleEndian>()?;
                let spawn_y = cursor.read_i32::<LittleEndian>()?;
                let world_surface = cursor.read_f64::<LittleEndian>()?;
                let rock_layer = cursor.read_f64::<LittleEndian>()?;
                let world_id = cursor.read_i32::<LittleEndian>()?;
                let world_name = read_string(&mut cursor)?;
                let game_mode = cursor.read_u8()?;
                Ok(Self::WorldDataHeader {
                    time,
                    is_day,
                    moon_phase,
                    max_tiles_x,
                    max_tiles_y,
                    spawn_x,
                    spawn_y,
                    world_surface,
                    rock_layer,
                    world_id,
                    world_name,
                    game_mode,
                })
            }
            PACKET_ID_PLAYER_SYNC => {
                let id = cursor.read_u8()?;
                let px = read_finite_f32(&mut cursor)?;
                let py = read_finite_f32(&mut cursor)?;
                let vx = read_finite_f32(&mut cursor)?;
                let vy = read_finite_f32(&mut cursor)?;
                let hp = cursor.read_i32::<LittleEndian>()?;
                let max_hp = cursor.read_i32::<LittleEndian>()?;
                let dir_byte = cursor.read_i8()?;
                let direction = i8_to_direction(dir_byte)?;
                Ok(Self::PlayerSync {
                    id,
                    pos: Vec2::new(px, py),
                    vel: Vec2::new(vx, vy),
                    hp,
                    max_hp,
                    direction,
                })
            }
            PACKET_ID_TILE_CHANGE => {
                let x = cursor.read_i32::<LittleEndian>()?;
                let y = cursor.read_i32::<LittleEndian>()?;
                let tile_id = cursor.read_u16::<LittleEndian>()?;
                let action = TileChangeAction::try_from(cursor.read_u8()?)?;
                let wall_id = cursor.read_u16::<LittleEndian>()?;
                let liquid = cursor.read_u8()?;
                Ok(Self::TileChange {
                    x,
                    y,
                    tile_id,
                    action,
                    wall_id,
                    liquid,
                })
            }
            PACKET_ID_TERRAIN_CHUNK => {
                let x = cursor.read_i32::<LittleEndian>()?;
                let y = cursor.read_i32::<LittleEndian>()?;
                let tiles = decode_chunk_tiles(&mut cursor)?;
                Ok(Self::TerrainChunk { x, y, tiles })
            }
            PACKET_ID_BUILD_REQUEST => Ok(Self::BuildRequest {
                x: cursor.read_i32::<LittleEndian>()?,
                y: cursor.read_i32::<LittleEndian>()?,
                item_id: cursor.read_u16::<LittleEndian>()?,
            }),
            PACKET_ID_MECHANISM_REQUEST => Ok(Self::MechanismRequest {
                x: cursor.read_i32::<LittleEndian>()?,
                y: cursor.read_i32::<LittleEndian>()?,
            }),
            PACKET_ID_CRAFT_REQUEST => Ok(Self::CraftRequest {
                recipe_id: cursor.read_u16::<LittleEndian>()?,
            }),
            PACKET_ID_INVENTORY_MOVE => Ok(Self::InventoryMove(InventoryMove {
                from: cursor.read_u8()?,
                to: cursor.read_u8()?,
                expected_from: read_item(&mut cursor)?,
                expected_to: read_item(&mut cursor)?,
            })),
            PACKET_ID_PEER_ARMOR => Ok(Self::PeerArmor {
                player_id: cursor.read_u8()?,
                armor: [
                    cursor.read_u16::<LittleEndian>()?,
                    cursor.read_u16::<LittleEndian>()?,
                    cursor.read_u16::<LittleEndian>()?,
                ],
            }),
            PACKET_ID_GUEST_INVENTORY => {
                let picked_up = read_flag(&mut cursor)?;
                let items = (0..SLOT_COUNT)
                    .map(|_| read_item(&mut cursor))
                    .collect::<Result<_, _>>()?;
                Ok(Self::GuestInventory { items, picked_up })
            }
            PACKET_ID_MELEE_REQUEST => Ok(Self::MeleeRequest {
                direction: i8_to_direction(cursor.read_i8()?)?,
            }),
            PACKET_ID_BOW_REQUEST => Ok(Self::BowRequest {
                aim: Vec2::new(read_finite_f32(&mut cursor)?, read_finite_f32(&mut cursor)?),
            }),
            PACKET_ID_CAST_REQUEST => Ok(Self::CastRequest {
                item_id: cursor.read_u16::<LittleEndian>()?,
                aim: Vec2::new(read_finite_f32(&mut cursor)?, read_finite_f32(&mut cursor)?),
            }),
            PACKET_ID_PROJECTILE_FRAME => {
                let count = usize::from(cursor.read_u8()?);
                if count > MAX_VISIBLE_PROJECTILES {
                    return Err(NetError::PayloadTruncated);
                }
                let projectiles = (0..count)
                    .map(|_| {
                        let id = cursor.read_u32::<LittleEndian>()?;
                        let kind = cursor.read_u16::<LittleEndian>()?;
                        let pos =
                            Vec2::new(read_finite_f32(&mut cursor)?, read_finite_f32(&mut cursor)?);
                        let vel =
                            Vec2::new(read_finite_f32(&mut cursor)?, read_finite_f32(&mut cursor)?);
                        let size =
                            Vec2::new(read_finite_f32(&mut cursor)?, read_finite_f32(&mut cursor)?);
                        let rotation = read_finite_f32(&mut cursor)?;
                        let lifetime_ticks = cursor.read_u32::<LittleEndian>()?;
                        if kind == 0 || size.min_element() <= 0.0 || size.max_element() > 4096.0 {
                            return Err(NetError::PayloadTruncated);
                        }
                        Ok(ProjectileView {
                            id,
                            kind,
                            pos,
                            vel,
                            size,
                            rotation,
                            lifetime_ticks,
                        })
                    })
                    .collect::<Result<_, NetError>>()?;
                Ok(Self::ProjectileFrame { projectiles })
            }
            PACKET_ID_ENCOUNTER_FRAME => {
                let guest_hp = cursor.read_u8()?;
                let mana = GuestManaView {
                    current: cursor.read_u16::<LittleEndian>()?,
                    maximum: cursor.read_u16::<LittleEndian>()?,
                    cast: read_flag(&mut cursor)?,
                    restored: read_flag(&mut cursor)?,
                };
                let potion_sickness_ticks = cursor.read_u16::<LittleEndian>()?;
                let poisoned_ticks = cursor.read_u16::<LittleEndian>()?;
                let frozen_ticks = cursor.read_u16::<LittleEndian>()?;
                let frozen = if frozen_ticks > 0 {
                    Some(FrozenView {
                        ticks: frozen_ticks,
                        position: Vec2::new(
                            read_finite_f32(&mut cursor)?,
                            read_finite_f32(&mut cursor)?,
                        ),
                    })
                } else {
                    None
                };
                let count = usize::from(cursor.read_u8()?);
                if count > MAX_ENCOUNTER_NPCS || guest_hp > 100 || !mana.valid() {
                    return Err(NetError::PayloadTruncated);
                }
                let npcs = (0..count)
                    .map(|_| NpcView::decode(&mut cursor))
                    .collect::<Result<_, _>>()?;
                let drop_count = usize::from(cursor.read_u8()?);
                if drop_count > MAX_ENCOUNTER_DROPS {
                    return Err(NetError::PayloadTruncated);
                }
                let drops = (0..drop_count)
                    .map(|_| {
                        let id = cursor.read_u32::<LittleEndian>()?;
                        let pos =
                            Vec2::new(read_finite_f32(&mut cursor)?, read_finite_f32(&mut cursor)?);
                        let item = read_item(&mut cursor)?;
                        if item.is_empty() {
                            return Err(NetError::PayloadTruncated);
                        }
                        Ok(DropView { id, pos, item })
                    })
                    .collect::<Result<_, _>>()?;
                Ok(Self::EncounterFrame {
                    guest_hp,
                    mana,
                    potion_sickness_ticks,
                    poisoned_ticks,
                    frozen,
                    npcs,
                    drops,
                })
            }
            PACKET_ID_QUICK_HEAL => Ok(Self::QuickHeal),
            PACKET_ID_USE_MANA_CRYSTAL => Ok(Self::UseManaCrystal),
            PACKET_ID_NPC_SYNC => {
                let npc_id = cursor.read_i16::<LittleEndian>()?;
                let npc_type = cursor.read_i32::<LittleEndian>()?;
                let px = read_finite_f32(&mut cursor)?;
                let py = read_finite_f32(&mut cursor)?;
                let vx = read_finite_f32(&mut cursor)?;
                let vy = read_finite_f32(&mut cursor)?;
                let hp = cursor.read_i32::<LittleEndian>()?;
                let max_hp = cursor.read_i32::<LittleEndian>()?;
                let target = cursor.read_i16::<LittleEndian>()?;
                let dir_byte = cursor.read_i8()?;
                let direction = i8_to_direction(dir_byte)?;
                Ok(Self::NpcSync {
                    npc_id,
                    npc_type,
                    pos: Vec2::new(px, py),
                    vel: Vec2::new(vx, vy),
                    hp,
                    max_hp,
                    target,
                    direction,
                })
            }
            PACKET_ID_CHAT_MESSAGE => {
                let sender_id = cursor.read_u8()?;
                let text = read_string(&mut cursor)?;
                Ok(Self::ChatMessage { sender_id, text })
            }
            PACKET_ID_PEER_DISCONNECTED => {
                let player_id = cursor.read_u8()?;
                Ok(Self::PeerDisconnected { player_id })
            }
            PACKET_ID_SYNC_PROJECTILE => {
                let id = cursor.read_u16::<LittleEndian>()?;
                let owner = cursor.read_u8()?;
                let proj_type = cursor.read_u16::<LittleEndian>()?;
                let px = read_finite_f32(&mut cursor)?;
                let py = read_finite_f32(&mut cursor)?;
                let vx = read_finite_f32(&mut cursor)?;
                let vy = read_finite_f32(&mut cursor)?;
                let damage = cursor.read_i16::<LittleEndian>()?;
                Ok(Self::SyncProjectile {
                    id,
                    owner,
                    proj_type,
                    pos: Vec2::new(px, py),
                    vel: Vec2::new(vx, vy),
                    damage,
                })
            }
            PACKET_ID_TOGGLE_PVP => {
                let player_id = cursor.read_u8()?;
                let pvp = cursor.read_u8()? != 0;
                let team = cursor.read_u8()?;
                Ok(Self::TogglePvp {
                    player_id,
                    pvp,
                    team,
                })
            }
            PACKET_ID_PLAYER_TELEPORT => {
                let player_id = cursor.read_u8()?;
                let px = read_finite_f32(&mut cursor)?;
                let py = read_finite_f32(&mut cursor)?;
                Ok(Self::PlayerTeleport {
                    player_id,
                    position: Vec2::new(px, py),
                })
            }
            PACKET_ID_FISHING_CAST_REQUEST => {
                let x = cursor.read_i32::<LittleEndian>()?;
                let y = cursor.read_i32::<LittleEndian>()?;
                Ok(Self::FishingCastRequest {
                    target_tile: TilePos::new(x, y),
                })
            }
            PACKET_ID_FISHING_STATE => {
                let player_id = cursor.read_u8()?;
                let active = read_flag(&mut cursor)?;
                let bx = read_finite_f32(&mut cursor)?;
                let by = read_finite_f32(&mut cursor)?;
                let biting = read_flag(&mut cursor)?;
                Ok(Self::FishingState {
                    player_id,
                    active,
                    bobber: Vec2::new(bx, by),
                    biting,
                })
            }
            other => Err(NetError::UnknownPacketId(other)),
        }?;
        let remaining = payload.len().saturating_sub(cursor.position() as usize);
        if remaining > 0 {
            return Err(NetError::TrailingBytes(remaining));
        }
        Ok(packet)
    }

    /// Encodes this packet into a complete Terraria length-prefixed binary wire frame.
    /// Wire format: `[Length: u16 LE (includes header + payload)][PacketId: u8][Payload: bytes...]`.
    pub fn encode_frame(&self) -> Result<Vec<u8>, NetError> {
        let payload = self.encode_payload()?;
        let total_length = payload.len() + 3;
        if total_length > u16::MAX as usize {
            return Err(NetError::PacketTooLarge(total_length));
        }

        let mut frame = Vec::with_capacity(total_length);
        frame.write_u16::<LittleEndian>(total_length as u16)?;
        frame.write_u8(self.packet_id())?;
        frame.extend_from_slice(&payload);
        Ok(frame)
    }

    /// Attempts to decode a single length-prefixed frame from a streaming byte buffer.
    /// Returns:
    /// - `Ok(Some((packet, bytes_consumed)))` if a complete frame was decoded.
    /// - `Ok(None)` if more bytes are needed.
    /// - `Err(NetError)` if the frame length or payload is invalid.
    pub fn decode_frame(bytes: &[u8]) -> Result<Option<(Self, usize)>, NetError> {
        if bytes.len() < 3 {
            return Ok(None);
        }

        let mut cursor = Cursor::new(bytes);
        let total_length = cursor.read_u16::<LittleEndian>()? as usize;
        if total_length < 3 {
            return Err(NetError::InvalidFrameLength(total_length as u16));
        }

        if bytes.len() < total_length {
            return Ok(None); // Incomplete frame, wait for more data
        }

        let packet_id = cursor.read_u8()?;
        let payload = &bytes[3..total_length];
        let packet = Self::decode_payload(packet_id, payload)?;
        Ok(Some((packet, total_length)))
    }
}

fn write_item(writer: &mut impl Write, item: Item) -> Result<(), NetError> {
    let item = if item.is_empty() { Item::EMPTY } else { item };
    writer.write_i32::<LittleEndian>(item.id.0)?;
    writer.write_i32::<LittleEndian>(item.stack)?;
    writer.write_u8(item.prefix)?;
    writer.write_u8(u8::from(item.favorite))?;
    Ok(())
}

fn read_flag(reader: &mut impl Read) -> Result<bool, NetError> {
    match reader.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(NetError::PayloadTruncated),
    }
}

fn read_item(reader: &mut impl Read) -> Result<Item, NetError> {
    let item = Item {
        id: ItemId(reader.read_i32::<LittleEndian>()?),
        stack: reader.read_i32::<LittleEndian>()?,
        prefix: reader.read_u8()?,
        favorite: read_flag(reader)?,
    };
    if item != Item::EMPTY && (item.id.0 < 1 || item.stack < 1) {
        return Err(NetError::PayloadTruncated);
    }
    Ok(item)
}

impl NpcView {
    pub const FRIENDLY: u8 = 1 << 0;
    pub const BOSS: u8 = 1 << 1;
    pub const HIT_FLASH: u8 = 1 << 2;

    fn encode(&self, writer: &mut impl Write) -> Result<(), NetError> {
        if self.name.len() > 160 {
            return Err(NetError::PayloadTruncated);
        }
        writer.write_u32::<LittleEndian>(self.id)?;
        writer.write_i32::<LittleEndian>(self.npc_type)?;
        write_string(writer, &self.name)?;
        for value in [
            self.pos.x,
            self.pos.y,
            self.size.x,
            self.size.y,
            self.rotation,
        ] {
            writer.write_f32::<LittleEndian>(value)?;
        }
        writer.write_i8(direction_to_i8(self.direction))?;
        writer.write_i32::<LittleEndian>(self.hp)?;
        writer.write_i32::<LittleEndian>(self.max_hp)?;
        writer.write_u16::<LittleEndian>(self.animation_frame)?;
        writer.write_u8(self.flags)?;
        Ok(())
    }

    fn decode(reader: &mut impl Read) -> Result<Self, NetError> {
        let id = reader.read_u32::<LittleEndian>()?;
        let npc_type = reader.read_i32::<LittleEndian>()?;
        let name = read_string(reader)?;
        let pos = Vec2::new(read_finite_f32(reader)?, read_finite_f32(reader)?);
        let size = Vec2::new(read_finite_f32(reader)?, read_finite_f32(reader)?);
        let rotation = read_finite_f32(reader)?;
        let direction = i8_to_direction(reader.read_i8()?)?;
        let hp = reader.read_i32::<LittleEndian>()?;
        let max_hp = reader.read_i32::<LittleEndian>()?;
        let animation_frame = reader.read_u16::<LittleEndian>()?;
        let flags = reader.read_u8()?;
        if name.len() > 160
            || size.min_element() <= 0.0
            || size.max_element() > 4096.0
            || hp < 1
            || hp > max_hp
            || flags & !0b111 != 0
        {
            return Err(NetError::PayloadTruncated);
        }
        Ok(Self {
            id,
            npc_type,
            name,
            pos,
            size,
            direction,
            hp,
            max_hp,
            animation_frame,
            rotation,
            flags,
        })
    }
}

fn encode_chunk_tiles(writer: &mut impl Write, mut tiles: &[Tile]) -> std::io::Result<()> {
    while let Some((tile, rest)) = tiles.split_first() {
        let run = 1 + rest.iter().take_while(|next| *next == tile).count();
        writer.write_u16::<LittleEndian>(run as u16)?;
        writer.write_u16::<LittleEndian>(tile.tile_id)?;
        writer.write_i16::<LittleEndian>(tile.frame_x)?;
        writer.write_i16::<LittleEndian>(tile.frame_y)?;
        writer.write_u16::<LittleEndian>(tile.wall_id)?;
        writer.write_all(&[
            tile.liquid_amount,
            tile.liquid_type,
            tile.flags,
            tile.wire_flags,
            tile.tile_color,
            tile.wall_color,
            tile._padding[0],
            tile._padding[1],
        ])?;
        tiles = &tiles[run..];
    }
    Ok(())
}

fn decode_chunk_tiles(reader: &mut impl Read) -> Result<Vec<Tile>, NetError> {
    let mut tiles = Vec::with_capacity(CHUNK_AREA);
    while tiles.len() < CHUNK_AREA {
        let run = usize::from(reader.read_u16::<LittleEndian>()?);
        if run == 0 || run > CHUNK_AREA - tiles.len() {
            return Err(NetError::PayloadTruncated);
        }
        let tile = Tile {
            tile_id: reader.read_u16::<LittleEndian>()?,
            frame_x: reader.read_i16::<LittleEndian>()?,
            frame_y: reader.read_i16::<LittleEndian>()?,
            wall_id: reader.read_u16::<LittleEndian>()?,
            liquid_amount: reader.read_u8()?,
            liquid_type: reader.read_u8()?,
            flags: reader.read_u8()?,
            wire_flags: reader.read_u8()?,
            tile_color: reader.read_u8()?,
            wall_color: reader.read_u8()?,
            _padding: [reader.read_u8()?, reader.read_u8()?],
        };
        tiles.resize(tiles.len() + run, tile);
    }
    Ok(tiles)
}

#[inline]
fn direction_to_i8(dir: Direction) -> i8 {
    match dir {
        Direction::Left => -1,
        Direction::Right => 1,
    }
}

#[inline]
fn i8_to_direction(val: i8) -> Result<Direction, NetError> {
    match val {
        -1 => Ok(Direction::Left),
        1 => Ok(Direction::Right),
        other => Err(NetError::InvalidDirection(other)),
    }
}

fn write_string<W: Write>(writer: &mut W, s: &str) -> std::io::Result<()> {
    let bytes = s.as_bytes();
    writer.write_u16::<LittleEndian>(bytes.len() as u16)?;
    writer.write_all(bytes)?;
    Ok(())
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, NetError> {
    let len = reader.read_u16::<LittleEndian>()? as usize;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    let s = String::from_utf8(buf)?;
    Ok(s)
}

#[inline]
fn read_finite_f32<R: Read>(reader: &mut R) -> Result<f32, NetError> {
    let val = reader.read_f32::<LittleEndian>()?;
    if !val.is_finite() {
        return Err(NetError::NonFiniteFloat);
    }
    Ok(val)
}
