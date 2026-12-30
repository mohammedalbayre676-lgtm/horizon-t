//! Authentic Terraria 1.4.5.0 binary TCP wire protocol codec (`MessageID 0..=161`).
//!
//! Framing layout:
//! - `length: u16` (little-endian, total frame byte length INCLUDING these 2 length bytes; minimum `3`)
//! - `message_id: u8` (`Terraria.ID.MessageID`, all 162 IDs `0..=161`)
//! - `payload: [u8; length - 3]`
//!
//! All strings use .NET `BinaryWriter` / `BinaryReader` 7-bit length-prefixed UTF-8 encoding.
//! `TileSection (10)` payloads support authentic RLE tile compression wrapped in RFC 1951 raw
//! Deflate (`flate2::write::DeflateEncoder` / `flate2::read::DeflateDecoder`, matching .NET
//! `System.IO.Compression.DeflateStream`).
//! This module coexists alongside the private `Horizon-T/terrain-17` multiplayer engine without
//! altering any existing `NetPacket` behavior.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::{Cursor, Read, Write};
use terraria_core::prelude::{LiquidType, SlopeType, TilePos};
use terraria_world::tile::Tile;
use terraria_world::tile_framing::is_frame_important;
use terraria_world::world_map::WorldMap;
use thiserror::Error;

/// Official Terraria 1.4.5.0 release number (`Terraria.Main.curRelease`).
pub const TERRARIA_CUR_RELEASE: u32 = 315;

/// Official Terraria 1.4.5.0 handshake version string (`"Terraria" + Main.curRelease`).
pub const TERRARIA_VERSION_STRING: &str = "Terraria315";

/// Total number of official Terraria 1.4.5.0 `Terraria.ID.MessageID` values (`0..=161`).
pub const TERRARIA_MESSAGE_ID_COUNT: usize = 162;

/// Number of active non-unused Terraria 1.4.5.0 `MessageID` values (`162 - 7 = 155`).
pub const TERRARIA_ACTIVE_MESSAGE_ID_COUNT: usize = 155;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetLiquidModule`.
pub const NET_MODULE_LIQUID: u16 = 0;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetTextModule`.
pub const NET_MODULE_TEXT: u16 = 1;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetPingModule`.
pub const NET_MODULE_PING: u16 = 2;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetAmbienceModule`.
pub const NET_MODULE_AMBIENCE: u16 = 3;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetBestiaryModule`.
pub const NET_MODULE_BESTIARY: u16 = 4;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetCreativePowersModule`.
pub const NET_MODULE_CREATIVE_POWERS: u16 = 5;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetCreativeUnlocksPlayerReportModule`.
pub const NET_MODULE_CREATIVE_UNLOCKS_REPORT: u16 = 6;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetTeleportPylonModule`.
pub const NET_MODULE_TELEPORT_PYLON: u16 = 7;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetParticlesModule`.
pub const NET_MODULE_PARTICLES: u16 = 8;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetCreativePowerPermissionsModule`.
pub const NET_MODULE_CREATIVE_POWER_PERMISSIONS: u16 = 9;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetBannersModule`.
pub const NET_MODULE_BANNERS: u16 = 10;

/// Official `NetModules (82)` identifier for `Terraria.GameContent.NetModules.NetCraftingRequestsModule`.
pub const NET_MODULE_CRAFTING_REQUESTS: u16 = 11;

/// Minimum valid TCP frame size (`2`-byte length prefix + `1`-byte message ID).
pub const MIN_FRAME_LEN: usize = 3;

/// Maximum valid TCP frame size encodable in a `u16` length prefix.
pub const MAX_FRAME_LEN: usize = u16::MAX as usize;

/// Maximum uncompressed byte budget allowed when inflating a `TileSection (10)` payload.
const MAX_TILE_SECTION_DECOMPRESSED_BYTES: u64 = 4 * 1024 * 1024;

/// Maximum tile count allowed in a single decoded `TileSectionBlock`.
const MAX_TILE_SECTION_TILES: usize = 250_000;

/// Maximum nesting depth allowed when decoding recursive `NetworkText` substitutions.
const MAX_NETWORK_TEXT_DEPTH: u8 = 8;

/// Terraria 1.4.5.0 `Terraria.ID.MessageID` numeric identifiers (complete `0..=161` table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MessageId {
    NeverCalled = 0,
    ConnectRequest = 1,
    Disconnect = 2,
    PlayerIndex = 3,
    PlayerInfo = 4,
    SyncEquipment = 5,
    RequestWorldData = 6,
    WorldData = 7,
    RequestTileData = 8,
    StatusText = 9,
    TileSection = 10,
    TileFrameSection = 11,
    PlayerSpawn = 12,
    PlayerControls = 13,
    PlayerActive = 14,
    Unknown15 = 15,
    PlayerHp = 16,
    TileManipulation = 17,
    TimeSet = 18,
    DoorUse = 19,
    TileSquare = 20,
    SyncItem = 21,
    ItemOwner = 22,
    SyncNpc = 23,
    UnusedMeleeStrike = 24,
    Unused25 = 25,
    Unused26 = 26,
    SyncProjectile = 27,
    NpcStrike = 28,
    KillProjectile = 29,
    TogglePvp = 30,
    RequestChestOpen = 31,
    SyncChestItem = 32,
    SyncPlayerChest = 33,
    ChestUpdates = 34,
    PlayerHeal = 35,
    SyncPlayerZone = 36,
    RequestPassword = 37,
    SendPassword = 38,
    ReleaseItemOwnership = 39,
    SyncTalkNpc = 40,
    ItemRotationAndAnimation = 41,
    PlayerMana = 42,
    ManaEffect = 43,
    Unknown44 = 44,
    TeamChange = 45,
    OpenSignRequest = 46,
    OpenSignResponse = 47,
    LiquidUpdate = 48,
    InitialSpawn = 49,
    PlayerBuffs = 50,
    MiscDataSync = 51,
    LockAndUnlock = 52,
    AddNpcBuff = 53,
    NpcBuffs = 54,
    AddPlayerBuffPvP = 55,
    UniqueTownNpcInfoSyncRequest = 56,
    Unknown57 = 57,
    InstrumentSound = 58,
    HitSwitch = 59,
    Unknown60 = 60,
    SpawnBossUseLicenseStartEvent = 61,
    Unknown62 = 62,
    SyncTilePaintOrCoating = 63,
    SyncWallPaintOrCoating = 64,
    TeleportEntity = 65,
    Unknown66 = 66,
    Unknown67 = 67,
    ClientUuid = 68,
    ChestName = 69,
    BugCatching = 70,
    BugReleasing = 71,
    TravelMerchantItems = 72,
    RequestTeleportationByServer = 73,
    AnglerQuest = 74,
    AnglerQuestFinished = 75,
    QuestsCountSync = 76,
    TemporaryAnimation = 77,
    InvasionProgressReport = 78,
    PlaceObject = 79,
    SyncPlayerChestIndex = 80,
    CombatTextInt = 81,
    NetModules = 82,
    Unused83 = 83,
    PlayerStealth = 84,
    QuickStackChests = 85,
    TileEntitySharing = 86,
    TileEntityPlacement = 87,
    ItemTweaker = 88,
    ItemFrameTryPlacing = 89,
    InstancedItem = 90,
    SyncEmoteBubble = 91,
    SyncExtraValue = 92,
    SocialHandshake = 93,
    DevCommands = 94,
    MurderSomeoneElsesPortal = 95,
    TeleportPlayerThroughPortal = 96,
    AchievementMessageNpcKilled = 97,
    AchievementMessageEventHappened = 98,
    MinionRestTargetUpdate = 99,
    TeleportNpcThroughPortal = 100,
    UpdateTowerShieldStrengths = 101,
    NebulaLevelupRequest = 102,
    MoonlordHorror = 103,
    ShopOverride = 104,
    GemLockToggle = 105,
    PoofOfSmoke = 106,
    SmartTextMessage = 107,
    WiredCannonShot = 108,
    MassWireOperation = 109,
    MassWireOperationPay = 110,
    ToggleParty = 111,
    SpecialFx = 112,
    CrystalInvasionStart = 113,
    CrystalInvasionWipeAllTheThingsss = 114,
    MinionAttackTargetUpdate = 115,
    CrystalInvasionSendWaitTime = 116,
    PlayerHurtV2 = 117,
    PlayerDeathV2 = 118,
    CombatTextString = 119,
    Emoji = 120,
    TeDisplayDollDataSync = 121,
    RequestTileEntityInteraction = 122,
    WeaponsRackTryPlacing = 123,
    TeHatRackItemSync = 124,
    SyncTilePicking = 125,
    SyncRevengeMarker = 126,
    RemoveRevengeMarker = 127,
    LandGolfBallInCup = 128,
    FinishedConnectingToServer = 129,
    FishOutNpc = 130,
    TamperWithNpc = 131,
    PlayLegacySound = 132,
    FoodPlatterTryPlacing = 133,
    UpdatePlayerLuckFactors = 134,
    DeadPlayer = 135,
    SyncCavernMonsterType = 136,
    RequestNpcBuffRemoval = 137,
    ClientSyncedInventory = 138,
    SetCountsAsHostForGameplay = 139,
    SetMiscEventValues = 140,
    RequestLucyPopup = 141,
    SyncProjectileTrackers = 142,
    CrystalInvasionRequestedToSkipWaitTime = 143,
    RequestQuestEffect = 144,
    SyncItemsWithShimmer = 145,
    ShimmerActions = 146,
    SyncLoadout = 147,
    SyncItemCannotBeTakenByEnemies = 148,
    DeadCellsDisplayJarTryPlacing = 149,
    SpectatePlayer = 150,
    SyncItemDespawn = 151,
    ItemUseSound = 152,
    NpcDebuffDamage = 153,
    Ping = 154,
    SyncChestSize = 155,
    TeLeashedEntityAnchorPlaceItem = 156,
    TeamChangeFromUi = 157,
    ExtraSpawnSectionLoaded = 158,
    RequestSection = 159,
    ItemPosition = 160,
    HostToken = 161,
}

impl MessageId {
    /// Returns the wire `u8` value of this message ID.
    #[inline]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Returns the official Terraria 1.4.5.0 `Terraria.ID.MessageID` field name.
    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::NeverCalled => "NeverCalled",
            Self::ConnectRequest => "Hello",
            Self::Disconnect => "Kick",
            Self::PlayerIndex => "PlayerInfo",
            Self::PlayerInfo => "SyncPlayer",
            Self::SyncEquipment => "SyncEquipment",
            Self::RequestWorldData => "RequestWorldData",
            Self::WorldData => "WorldData",
            Self::RequestTileData => "SpawnTileData",
            Self::StatusText => "StatusTextSize",
            Self::TileSection => "TileSection",
            Self::TileFrameSection => "TileFrameSection",
            Self::PlayerSpawn => "PlayerSpawn",
            Self::PlayerControls => "PlayerControls",
            Self::PlayerActive => "PlayerActive",
            Self::Unknown15 => "Unknown15",
            Self::PlayerHp => "PlayerLifeMana",
            Self::TileManipulation => "TileManipulation",
            Self::TimeSet => "SetTime",
            Self::DoorUse => "ToggleDoorState",
            Self::TileSquare => "AreaTileChange",
            Self::SyncItem => "SyncItem",
            Self::ItemOwner => "ItemOwner",
            Self::SyncNpc => "SyncNPC",
            Self::UnusedMeleeStrike => "UnusedMeleeStrike",
            Self::Unused25 => "Unused25",
            Self::Unused26 => "Unused26",
            Self::SyncProjectile => "SyncProjectile",
            Self::NpcStrike => "DamageNPC",
            Self::KillProjectile => "KillProjectile",
            Self::TogglePvp => "TogglePVP",
            Self::RequestChestOpen => "RequestChestOpen",
            Self::SyncChestItem => "SyncChestItem",
            Self::SyncPlayerChest => "SyncPlayerChest",
            Self::ChestUpdates => "ChestUpdates",
            Self::PlayerHeal => "PlayerHeal",
            Self::SyncPlayerZone => "SyncPlayerZone",
            Self::RequestPassword => "RequestPassword",
            Self::SendPassword => "SendPassword",
            Self::ReleaseItemOwnership => "ReleaseItemOwnership",
            Self::SyncTalkNpc => "SyncTalkNPC",
            Self::ItemRotationAndAnimation => "ItemRotationAndAnimation",
            Self::PlayerMana => "Unknown42",
            Self::ManaEffect => "ManaEffect",
            Self::Unknown44 => "Unknown44",
            Self::TeamChange => "TeamChange",
            Self::OpenSignRequest => "OpenSignRequest",
            Self::OpenSignResponse => "OpenSignResponse",
            Self::LiquidUpdate => "LiquidUpdate",
            Self::InitialSpawn => "InitialSpawn",
            Self::PlayerBuffs => "PlayerBuffs",
            Self::MiscDataSync => "MiscDataSync",
            Self::LockAndUnlock => "LockAndUnlock",
            Self::AddNpcBuff => "AddNPCBuff",
            Self::NpcBuffs => "NPCBuffs",
            Self::AddPlayerBuffPvP => "AddPlayerBuffPvP",
            Self::UniqueTownNpcInfoSyncRequest => "UniqueTownNPCInfoSyncRequest",
            Self::Unknown57 => "Unknown57",
            Self::InstrumentSound => "InstrumentSound",
            Self::HitSwitch => "HitSwitch",
            Self::Unknown60 => "Unknown60",
            Self::SpawnBossUseLicenseStartEvent => "SpawnBossUseLicenseStartEvent",
            Self::Unknown62 => "Unknown62",
            Self::SyncTilePaintOrCoating => "SyncTilePaintOrCoating",
            Self::SyncWallPaintOrCoating => "SyncWallPaintOrCoating",
            Self::TeleportEntity => "TeleportEntity",
            Self::Unknown66 => "Unknown66",
            Self::Unknown67 => "Unknown67",
            Self::ClientUuid => "Unknown68",
            Self::ChestName => "ChestName",
            Self::BugCatching => "BugCatching",
            Self::BugReleasing => "BugReleasing",
            Self::TravelMerchantItems => "TravelMerchantItems",
            Self::RequestTeleportationByServer => "RequestTeleportationByServer",
            Self::AnglerQuest => "AnglerQuest",
            Self::AnglerQuestFinished => "AnglerQuestFinished",
            Self::QuestsCountSync => "QuestsCountSync",
            Self::TemporaryAnimation => "TemporaryAnimation",
            Self::InvasionProgressReport => "InvasionProgressReport",
            Self::PlaceObject => "PlaceObject",
            Self::SyncPlayerChestIndex => "SyncPlayerChestIndex",
            Self::CombatTextInt => "CombatTextInt",
            Self::NetModules => "NetModules",
            Self::Unused83 => "Unused83",
            Self::PlayerStealth => "PlayerStealth",
            Self::QuickStackChests => "QuickStackChests",
            Self::TileEntitySharing => "TileEntitySharing",
            Self::TileEntityPlacement => "TileEntityPlacement",
            Self::ItemTweaker => "ItemTweaker",
            Self::ItemFrameTryPlacing => "ItemFrameTryPlacing",
            Self::InstancedItem => "InstancedItem",
            Self::SyncEmoteBubble => "SyncEmoteBubble",
            Self::SyncExtraValue => "SyncExtraValue",
            Self::SocialHandshake => "SocialHandshake",
            Self::DevCommands => "DevCommands",
            Self::MurderSomeoneElsesPortal => "MurderSomeoneElsesPortal",
            Self::TeleportPlayerThroughPortal => "TeleportPlayerThroughPortal",
            Self::AchievementMessageNpcKilled => "AchievementMessageNPCKilled",
            Self::AchievementMessageEventHappened => "AchievementMessageEventHappened",
            Self::MinionRestTargetUpdate => "MinionRestTargetUpdate",
            Self::TeleportNpcThroughPortal => "TeleportNPCThroughPortal",
            Self::UpdateTowerShieldStrengths => "UpdateTowerShieldStrengths",
            Self::NebulaLevelupRequest => "NebulaLevelupRequest",
            Self::MoonlordHorror => "MoonlordHorror",
            Self::ShopOverride => "ShopOverride",
            Self::GemLockToggle => "GemLockToggle",
            Self::PoofOfSmoke => "PoofOfSmoke",
            Self::SmartTextMessage => "SmartTextMessage",
            Self::WiredCannonShot => "WiredCannonShot",
            Self::MassWireOperation => "MassWireOperation",
            Self::MassWireOperationPay => "MassWireOperationPay",
            Self::ToggleParty => "ToggleParty",
            Self::SpecialFx => "SpecialFX",
            Self::CrystalInvasionStart => "CrystalInvasionStart",
            Self::CrystalInvasionWipeAllTheThingsss => "CrystalInvasionWipeAllTheThingsss",
            Self::MinionAttackTargetUpdate => "MinionAttackTargetUpdate",
            Self::CrystalInvasionSendWaitTime => "CrystalInvasionSendWaitTime",
            Self::PlayerHurtV2 => "PlayerHurtV2",
            Self::PlayerDeathV2 => "PlayerDeathV2",
            Self::CombatTextString => "CombatTextString",
            Self::Emoji => "Emoji",
            Self::TeDisplayDollDataSync => "TEDisplayDollDataSync",
            Self::RequestTileEntityInteraction => "RequestTileEntityInteraction",
            Self::WeaponsRackTryPlacing => "WeaponsRackTryPlacing",
            Self::TeHatRackItemSync => "TEHatRackItemSync",
            Self::SyncTilePicking => "SyncTilePicking",
            Self::SyncRevengeMarker => "SyncRevengeMarker",
            Self::RemoveRevengeMarker => "RemoveRevengeMarker",
            Self::LandGolfBallInCup => "LandGolfBallInCup",
            Self::FinishedConnectingToServer => "FinishedConnectingToServer",
            Self::FishOutNpc => "FishOutNPC",
            Self::TamperWithNpc => "TamperWithNPC",
            Self::PlayLegacySound => "PlayLegacySound",
            Self::FoodPlatterTryPlacing => "FoodPlatterTryPlacing",
            Self::UpdatePlayerLuckFactors => "UpdatePlayerLuckFactors",
            Self::DeadPlayer => "DeadPlayer",
            Self::SyncCavernMonsterType => "SyncCavernMonsterType",
            Self::RequestNpcBuffRemoval => "RequestNPCBuffRemoval",
            Self::ClientSyncedInventory => "ClientSyncedInventory",
            Self::SetCountsAsHostForGameplay => "SetCountsAsHostForGameplay",
            Self::SetMiscEventValues => "SetMiscEventValues",
            Self::RequestLucyPopup => "RequestLucyPopup",
            Self::SyncProjectileTrackers => "SyncProjectileTrackers",
            Self::CrystalInvasionRequestedToSkipWaitTime => {
                "CrystalInvasionRequestedToSkipWaitTime"
            }
            Self::RequestQuestEffect => "RequestQuestEffect",
            Self::SyncItemsWithShimmer => "SyncItemsWithShimmer",
            Self::ShimmerActions => "ShimmerActions",
            Self::SyncLoadout => "SyncLoadout",
            Self::SyncItemCannotBeTakenByEnemies => "SyncItemCannotBeTakenByEnemies",
            Self::DeadCellsDisplayJarTryPlacing => "DeadCellsDisplayJarTryPlacing",
            Self::SpectatePlayer => "SpectatePlayer",
            Self::SyncItemDespawn => "SyncItemDespawn",
            Self::ItemUseSound => "ItemUseSound",
            Self::NpcDebuffDamage => "NPCDebuffDamage",
            Self::Ping => "Ping",
            Self::SyncChestSize => "SyncChestSize",
            Self::TeLeashedEntityAnchorPlaceItem => "TELeashedEntityAnchorPlaceItem",
            Self::TeamChangeFromUi => "TeamChangeFromUI",
            Self::ExtraSpawnSectionLoaded => "ExtraSpawnSectionLoaded",
            Self::RequestSection => "RequestSection",
            Self::ItemPosition => "ItemPosition",
            Self::HostToken => "HostToken",
        }
    }

    /// Converts a wire `u8` message ID into a known [`MessageId`] variant (`0..=161`).
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::NeverCalled),
            1 => Some(Self::ConnectRequest),
            2 => Some(Self::Disconnect),
            3 => Some(Self::PlayerIndex),
            4 => Some(Self::PlayerInfo),
            5 => Some(Self::SyncEquipment),
            6 => Some(Self::RequestWorldData),
            7 => Some(Self::WorldData),
            8 => Some(Self::RequestTileData),
            9 => Some(Self::StatusText),
            10 => Some(Self::TileSection),
            11 => Some(Self::TileFrameSection),
            12 => Some(Self::PlayerSpawn),
            13 => Some(Self::PlayerControls),
            14 => Some(Self::PlayerActive),
            15 => Some(Self::Unknown15),
            16 => Some(Self::PlayerHp),
            17 => Some(Self::TileManipulation),
            18 => Some(Self::TimeSet),
            19 => Some(Self::DoorUse),
            20 => Some(Self::TileSquare),
            21 => Some(Self::SyncItem),
            22 => Some(Self::ItemOwner),
            23 => Some(Self::SyncNpc),
            24 => Some(Self::UnusedMeleeStrike),
            25 => Some(Self::Unused25),
            26 => Some(Self::Unused26),
            27 => Some(Self::SyncProjectile),
            28 => Some(Self::NpcStrike),
            29 => Some(Self::KillProjectile),
            30 => Some(Self::TogglePvp),
            31 => Some(Self::RequestChestOpen),
            32 => Some(Self::SyncChestItem),
            33 => Some(Self::SyncPlayerChest),
            34 => Some(Self::ChestUpdates),
            35 => Some(Self::PlayerHeal),
            36 => Some(Self::SyncPlayerZone),
            37 => Some(Self::RequestPassword),
            38 => Some(Self::SendPassword),
            39 => Some(Self::ReleaseItemOwnership),
            40 => Some(Self::SyncTalkNpc),
            41 => Some(Self::ItemRotationAndAnimation),
            42 => Some(Self::PlayerMana),
            43 => Some(Self::ManaEffect),
            44 => Some(Self::Unknown44),
            45 => Some(Self::TeamChange),
            46 => Some(Self::OpenSignRequest),
            47 => Some(Self::OpenSignResponse),
            48 => Some(Self::LiquidUpdate),
            49 => Some(Self::InitialSpawn),
            50 => Some(Self::PlayerBuffs),
            51 => Some(Self::MiscDataSync),
            52 => Some(Self::LockAndUnlock),
            53 => Some(Self::AddNpcBuff),
            54 => Some(Self::NpcBuffs),
            55 => Some(Self::AddPlayerBuffPvP),
            56 => Some(Self::UniqueTownNpcInfoSyncRequest),
            57 => Some(Self::Unknown57),
            58 => Some(Self::InstrumentSound),
            59 => Some(Self::HitSwitch),
            60 => Some(Self::Unknown60),
            61 => Some(Self::SpawnBossUseLicenseStartEvent),
            62 => Some(Self::Unknown62),
            63 => Some(Self::SyncTilePaintOrCoating),
            64 => Some(Self::SyncWallPaintOrCoating),
            65 => Some(Self::TeleportEntity),
            66 => Some(Self::Unknown66),
            67 => Some(Self::Unknown67),
            68 => Some(Self::ClientUuid),
            69 => Some(Self::ChestName),
            70 => Some(Self::BugCatching),
            71 => Some(Self::BugReleasing),
            72 => Some(Self::TravelMerchantItems),
            73 => Some(Self::RequestTeleportationByServer),
            74 => Some(Self::AnglerQuest),
            75 => Some(Self::AnglerQuestFinished),
            76 => Some(Self::QuestsCountSync),
            77 => Some(Self::TemporaryAnimation),
            78 => Some(Self::InvasionProgressReport),
            79 => Some(Self::PlaceObject),
            80 => Some(Self::SyncPlayerChestIndex),
            81 => Some(Self::CombatTextInt),
            82 => Some(Self::NetModules),
            83 => Some(Self::Unused83),
            84 => Some(Self::PlayerStealth),
            85 => Some(Self::QuickStackChests),
            86 => Some(Self::TileEntitySharing),
            87 => Some(Self::TileEntityPlacement),
            88 => Some(Self::ItemTweaker),
            89 => Some(Self::ItemFrameTryPlacing),
            90 => Some(Self::InstancedItem),
            91 => Some(Self::SyncEmoteBubble),
            92 => Some(Self::SyncExtraValue),
            93 => Some(Self::SocialHandshake),
            94 => Some(Self::DevCommands),
            95 => Some(Self::MurderSomeoneElsesPortal),
            96 => Some(Self::TeleportPlayerThroughPortal),
            97 => Some(Self::AchievementMessageNpcKilled),
            98 => Some(Self::AchievementMessageEventHappened),
            99 => Some(Self::MinionRestTargetUpdate),
            100 => Some(Self::TeleportNpcThroughPortal),
            101 => Some(Self::UpdateTowerShieldStrengths),
            102 => Some(Self::NebulaLevelupRequest),
            103 => Some(Self::MoonlordHorror),
            104 => Some(Self::ShopOverride),
            105 => Some(Self::GemLockToggle),
            106 => Some(Self::PoofOfSmoke),
            107 => Some(Self::SmartTextMessage),
            108 => Some(Self::WiredCannonShot),
            109 => Some(Self::MassWireOperation),
            110 => Some(Self::MassWireOperationPay),
            111 => Some(Self::ToggleParty),
            112 => Some(Self::SpecialFx),
            113 => Some(Self::CrystalInvasionStart),
            114 => Some(Self::CrystalInvasionWipeAllTheThingsss),
            115 => Some(Self::MinionAttackTargetUpdate),
            116 => Some(Self::CrystalInvasionSendWaitTime),
            117 => Some(Self::PlayerHurtV2),
            118 => Some(Self::PlayerDeathV2),
            119 => Some(Self::CombatTextString),
            120 => Some(Self::Emoji),
            121 => Some(Self::TeDisplayDollDataSync),
            122 => Some(Self::RequestTileEntityInteraction),
            123 => Some(Self::WeaponsRackTryPlacing),
            124 => Some(Self::TeHatRackItemSync),
            125 => Some(Self::SyncTilePicking),
            126 => Some(Self::SyncRevengeMarker),
            127 => Some(Self::RemoveRevengeMarker),
            128 => Some(Self::LandGolfBallInCup),
            129 => Some(Self::FinishedConnectingToServer),
            130 => Some(Self::FishOutNpc),
            131 => Some(Self::TamperWithNpc),
            132 => Some(Self::PlayLegacySound),
            133 => Some(Self::FoodPlatterTryPlacing),
            134 => Some(Self::UpdatePlayerLuckFactors),
            135 => Some(Self::DeadPlayer),
            136 => Some(Self::SyncCavernMonsterType),
            137 => Some(Self::RequestNpcBuffRemoval),
            138 => Some(Self::ClientSyncedInventory),
            139 => Some(Self::SetCountsAsHostForGameplay),
            140 => Some(Self::SetMiscEventValues),
            141 => Some(Self::RequestLucyPopup),
            142 => Some(Self::SyncProjectileTrackers),
            143 => Some(Self::CrystalInvasionRequestedToSkipWaitTime),
            144 => Some(Self::RequestQuestEffect),
            145 => Some(Self::SyncItemsWithShimmer),
            146 => Some(Self::ShimmerActions),
            147 => Some(Self::SyncLoadout),
            148 => Some(Self::SyncItemCannotBeTakenByEnemies),
            149 => Some(Self::DeadCellsDisplayJarTryPlacing),
            150 => Some(Self::SpectatePlayer),
            151 => Some(Self::SyncItemDespawn),
            152 => Some(Self::ItemUseSound),
            153 => Some(Self::NpcDebuffDamage),
            154 => Some(Self::Ping),
            155 => Some(Self::SyncChestSize),
            156 => Some(Self::TeLeashedEntityAnchorPlaceItem),
            157 => Some(Self::TeamChangeFromUi),
            158 => Some(Self::ExtraSpawnSectionLoaded),
            159 => Some(Self::RequestSection),
            160 => Some(Self::ItemPosition),
            161 => Some(Self::HostToken),
            _ => None,
        }
    }
}

/// Returns `true` only for Terraria 1.4.5.0's 7 genuinely no-op/unused `MessageID` values
/// (`0, 15, 25, 26, 44, 67, 83`) which have no handler in either `NetMessage.SendData` or
/// `MessageBuffer.GetData`.
///
/// All other `155` active `MessageID` values decode into dedicated typed [`TerrariaPacket`]
/// variants rather than falling back to [`TerrariaPacket::Raw`].
pub const fn is_unused_message_id(id: MessageId) -> bool {
    matches!(
        id,
        MessageId::NeverCalled
            | MessageId::Unknown15
            | MessageId::Unused25
            | MessageId::Unused26
            | MessageId::Unknown44
            | MessageId::Unknown67
            | MessageId::Unused83
    )
}

/// Type alias matching Terraria protocol naming conventions.
pub type TerrariaProtocolError = ProtocolError;

/// Errors returned while decoding or validating Terraria 1.4.5.0 wire frames.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    #[error("incomplete TCP frame (need {needed:?} total bytes)")]
    Incomplete { needed: Option<usize> },
    #[error("invalid frame length {0} (must be >= {MIN_FRAME_LEN})")]
    InvalidFrameLength(u16),
    #[error("encoded frame length {0} exceeds maximum {MAX_FRAME_LEN}")]
    FrameTooLarge(usize),
    #[error("unknown or unsupported Terraria MessageID: {0}")]
    UnknownMessageId(u8),
    #[error("unexpected end of payload")]
    UnexpectedEof,
    #[error("malformed .NET 7-bit encoded length integer")]
    Invalid7BitInt,
    #[error("invalid UTF-8 string in payload")]
    InvalidUtf8,
    #[error("non-finite floating point value in payload")]
    NonFiniteFloat,
    #[error("trailing unread bytes in frame payload: {0}")]
    TrailingBytes(usize),
    #[error("NetworkText substitution recursion limit exceeded")]
    RecursionLimitExceeded,
    #[error("invalid field value: {0}")]
    InvalidField(&'static str),
    #[error("compression or decompression error: {0}")]
    Compression(String),
}

/// Writes an unsigned 32-bit integer using .NET `BinaryWriter.Write7BitEncodedInt` format.
pub fn write_7bit_encoded_int(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Reads an unsigned 32-bit integer using .NET `BinaryReader.Read7BitEncodedInt` format.
pub fn read_7bit_encoded_int(cursor: &mut Cursor<&[u8]>) -> Result<u32, ProtocolError> {
    let mut result = 0u32;
    let mut shift = 0u32;
    for byte_idx in 0..5 {
        let byte = cursor.read_u8().map_err(|_| ProtocolError::UnexpectedEof)?;
        if byte_idx == 4 && (byte & 0xF0) != 0 {
            return Err(ProtocolError::Invalid7BitInt);
        }
        result |= u32::from(byte & 0x7F) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err(ProtocolError::Invalid7BitInt)
}

/// Writes a .NET 7-bit length-prefixed UTF-8 string.
pub fn write_7bit_string(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    write_7bit_encoded_int(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

/// Reads a .NET 7-bit length-prefixed UTF-8 string.
pub fn read_7bit_string(cursor: &mut Cursor<&[u8]>) -> Result<String, ProtocolError> {
    let len = read_7bit_encoded_int(cursor)? as usize;
    let pos = cursor.position() as usize;
    let remaining = cursor.get_ref().len().saturating_sub(pos);
    if len > remaining || len > MAX_FRAME_LEN {
        return Err(ProtocolError::UnexpectedEof);
    }
    let mut buf = vec![0u8; len];
    cursor
        .read_exact(&mut buf)
        .map_err(|_| ProtocolError::UnexpectedEof)?;
    String::from_utf8(buf).map_err(|_| ProtocolError::InvalidUtf8)
}

/// Mode byte for Terraria `Terraria.Localization.NetworkText`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum NetworkTextMode {
    Literal = 0,
    Formattable = 1,
    LocalizationKey = 2,
}

impl NetworkTextMode {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Literal),
            1 => Some(Self::Formattable),
            2 => Some(Self::LocalizationKey),
            _ => None,
        }
    }
}

/// Terraria `NetworkText` supporting literal strings, format templates, and localization keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkText {
    pub mode: NetworkTextMode,
    pub text: String,
    pub substitutions: Vec<NetworkText>,
}

impl NetworkText {
    pub fn literal(text: impl Into<String>) -> Self {
        Self {
            mode: NetworkTextMode::Literal,
            text: text.into(),
            substitutions: Vec::new(),
        }
    }

    pub fn from_key(key: impl Into<String>, substitutions: Vec<NetworkText>) -> Self {
        Self {
            mode: NetworkTextMode::LocalizationKey,
            text: key.into(),
            substitutions,
        }
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.push(self.mode as u8);
        write_7bit_string(out, &self.text);
        if self.mode != NetworkTextMode::Literal {
            let count = self.substitutions.len().min(u8::MAX as usize);
            out.push(count as u8);
            for sub in &self.substitutions[..count] {
                sub.encode(out);
            }
        }
    }

    pub fn decode(cursor: &mut Cursor<&[u8]>) -> Result<Self, ProtocolError> {
        Self::decode_depth(cursor, 0)
    }

    fn decode_depth(cursor: &mut Cursor<&[u8]>, depth: u8) -> Result<Self, ProtocolError> {
        if depth > MAX_NETWORK_TEXT_DEPTH {
            return Err(ProtocolError::RecursionLimitExceeded);
        }
        let raw_mode = read_u8(cursor)?;
        let mode = NetworkTextMode::from_u8(raw_mode)
            .ok_or(ProtocolError::InvalidField("NetworkTextMode"))?;
        let text = read_7bit_string(cursor)?;
        let mut substitutions = Vec::new();
        if mode != NetworkTextMode::Literal {
            let count = usize::from(read_u8(cursor)?);
            substitutions.reserve(count);
            for _ in 0..count {
                substitutions.push(Self::decode_depth(cursor, depth + 1)?);
            }
        }
        Ok(Self {
            mode,
            text,
            substitutions,
        })
    }
}

/// Terraria `Terraria.DataStructures.PlayerDeathReason` bitmask-encoded structure.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlayerDeathReason {
    pub source_player_index: Option<i16>,
    pub source_npc_index: Option<i16>,
    pub source_projectile_local_index: Option<i16>,
    pub source_other_index: Option<u8>,
    pub source_projectile_type: Option<i16>,
    pub source_item_type: Option<i16>,
    pub source_item_prefix: Option<u8>,
    pub custom_reason: Option<String>,
}

impl PlayerDeathReason {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut bits = 0u8;
        if self.source_player_index.is_some() {
            bits |= 1 << 0;
        }
        if self.source_npc_index.is_some() {
            bits |= 1 << 1;
        }
        if self.source_projectile_local_index.is_some() {
            bits |= 1 << 2;
        }
        if self.source_other_index.is_some() {
            bits |= 1 << 3;
        }
        if self.source_projectile_type.is_some() {
            bits |= 1 << 4;
        }
        if self.source_item_type.is_some() {
            bits |= 1 << 5;
        }
        if self.source_item_prefix.is_some() {
            bits |= 1 << 6;
        }
        if self.custom_reason.is_some() {
            bits |= 1 << 7;
        }
        out.push(bits);

        if let Some(v) = self.source_player_index {
            let _ = out.write_i16::<LittleEndian>(v);
        }
        if let Some(v) = self.source_npc_index {
            let _ = out.write_i16::<LittleEndian>(v);
        }
        if let Some(v) = self.source_projectile_local_index {
            let _ = out.write_i16::<LittleEndian>(v);
        }
        if let Some(v) = self.source_other_index {
            out.push(v);
        }
        if let Some(v) = self.source_projectile_type {
            let _ = out.write_i16::<LittleEndian>(v);
        }
        if let Some(v) = self.source_item_type {
            let _ = out.write_i16::<LittleEndian>(v);
        }
        if let Some(v) = self.source_item_prefix {
            out.push(v);
        }
        if let Some(ref s) = self.custom_reason {
            write_7bit_string(out, s);
        }
    }

    pub fn decode(cursor: &mut Cursor<&[u8]>) -> Result<Self, ProtocolError> {
        let bits = read_u8(cursor)?;
        Ok(Self {
            source_player_index: if (bits & (1 << 0)) != 0 {
                Some(read_i16(cursor)?)
            } else {
                None
            },
            source_npc_index: if (bits & (1 << 1)) != 0 {
                Some(read_i16(cursor)?)
            } else {
                None
            },
            source_projectile_local_index: if (bits & (1 << 2)) != 0 {
                Some(read_i16(cursor)?)
            } else {
                None
            },
            source_other_index: if (bits & (1 << 3)) != 0 {
                Some(read_u8(cursor)?)
            } else {
                None
            },
            source_projectile_type: if (bits & (1 << 4)) != 0 {
                Some(read_i16(cursor)?)
            } else {
                None
            },
            source_item_type: if (bits & (1 << 5)) != 0 {
                Some(read_i16(cursor)?)
            } else {
                None
            },
            source_item_prefix: if (bits & (1 << 6)) != 0 {
                Some(read_u8(cursor)?)
            } else {
                None
            },
            custom_reason: if (bits & (1 << 7)) != 0 {
                Some(read_7bit_string(cursor)?)
            } else {
                None
            },
        })
    }
}

/// Serialized tile entity body carried when `TileEntitySharing (86)` indicates an entity is present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileEntityShareData {
    /// Tile entity type discriminator (`TrainingDummy = 0`, `ItemFrame = 1`, `LogicSensor = 2`,
    /// `DisplayDoll = 3`, `WeaponsRack = 4`, `HatRack = 5`, `FoodPlatter = 6`, `TeleportationPylon = 7`, etc.).
    pub entity_type: u8,
    pub tile_x: i16,
    pub tile_y: i16,
    /// Subtype-specific serialized tile entity fields (`TileEntity.WriteExtraData`).
    pub extra_data: Vec<u8>,
}

/// Terraria `Terraria.DataStructures.TrackedProjectileReference` wire entry used by
/// `SyncProjectileTrackers (142)` for persistent Piggy Bank and Void Bag trackers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackedProjectileRef {
    pub owner_index: u8,
    pub projectile_identity: i16,
    pub projectile_type: i16,
}

impl TrackedProjectileRef {
    /// Encodes an optional tracked projectile reference (`-1i16` when absent; `owner, identity, type` when present).
    pub fn encode_opt(value: Option<Self>, out: &mut Vec<u8>) {
        match value {
            None => {
                let _ = out.write_i16::<LittleEndian>(-1);
            }
            Some(entry) => {
                let _ = out.write_i16::<LittleEndian>(i16::from(entry.owner_index));
                let _ = out.write_i16::<LittleEndian>(entry.projectile_identity);
                let _ = out.write_i16::<LittleEndian>(entry.projectile_type);
            }
        }
    }

    /// Decodes an optional tracked projectile reference.
    pub fn decode_opt(cursor: &mut Cursor<&[u8]>) -> Result<Option<Self>, ProtocolError> {
        let raw_owner = read_i16(cursor)?;
        if raw_owner == -1 {
            return Ok(None);
        }
        let owner_index = u8::try_from(raw_owner)
            .map_err(|_| ProtocolError::InvalidField("TrackedProjectileRef owner_index"))?;
        let projectile_identity = read_i16(cursor)?;
        let projectile_type = read_i16(cursor)?;
        Ok(Some(Self {
            owner_index,
            projectile_identity,
            projectile_type,
        }))
    }
}

/// A single tile cell inside a [`TileSectionBlock`] (`MessageID 10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileSectionTile {
    pub active: bool,
    pub tile_id: u16,
    pub frame_x: i16,
    pub frame_y: i16,
    pub wall_id: u16,
    pub liquid_amount: u8,
    pub liquid_type: u8,
    pub slope: u8,
    pub actuator: bool,
    pub in_active: bool,
    pub wire_flags: u8,
    pub tile_color: u8,
    pub wall_color: u8,
    pub coating_flags: u8,
}

impl Default for TileSectionTile {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl TileSectionTile {
    /// Empty air cell with no wall, liquid, wire, or coatings.
    pub const EMPTY: Self = Self {
        active: false,
        tile_id: 0,
        frame_x: -1,
        frame_y: -1,
        wall_id: 0,
        liquid_amount: 0,
        liquid_type: 0,
        slope: 0,
        actuator: false,
        in_active: false,
        wire_flags: 0,
        tile_color: 0,
        wall_color: 0,
        coating_flags: 0,
    };

    /// Converts a world-grid [`Tile`] into its canonical wire-serializable representation.
    pub fn from_world_tile(tile: &Tile) -> Self {
        let active = tile.is_active();
        let tile_id = if active { tile.tile_id } else { 0 };
        let (frame_x, frame_y) = if active && is_frame_important(tile_id) {
            (tile.frame_x, tile.frame_y)
        } else {
            (-1, -1)
        };
        let (liquid_type, liquid_amount) = if tile.liquid_amount > 0 && tile.liquid_type != 0 {
            (tile.liquid_type.min(4), tile.liquid_amount)
        } else {
            (0, 0)
        };
        Self {
            active,
            tile_id,
            frame_x,
            frame_y,
            wall_id: tile.wall_id,
            liquid_amount,
            liquid_type,
            slope: if active { tile.slope() as u8 } else { 0 },
            actuator: tile.has_actuator(),
            in_active: tile.is_in_active(),
            wire_flags: tile.wire_flags & 0x0F,
            tile_color: if active { tile.tile_color } else { 0 },
            wall_color: if tile.wall_id != 0 {
                tile.wall_color
            } else {
                0
            },
            coating_flags: tile._padding[0] & 0x1E,
        }
    }

    /// Reconstructs a [`Tile`] from this wire tile entry.
    pub fn to_world_tile(&self) -> Tile {
        let mut tile = Tile::EMPTY;
        if self.active {
            tile.set_active(true);
            tile.tile_id = self.tile_id;
            if is_frame_important(self.tile_id) {
                tile.frame_x = self.frame_x;
                tile.frame_y = self.frame_y;
            }
            tile.set_slope(match self.slope {
                1 => SlopeType::HalfBrick,
                2 => SlopeType::SlopeDownRight,
                3 => SlopeType::SlopeDownLeft,
                4 => SlopeType::SlopeUpRight,
                5 => SlopeType::SlopeUpLeft,
                _ => SlopeType::None,
            });
            tile.tile_color = self.tile_color;
        }
        tile.wall_id = self.wall_id;
        if self.wall_id != 0 {
            tile.wall_color = self.wall_color;
        }
        if self.liquid_amount > 0 && self.liquid_type != 0 {
            let kind = match self.liquid_type {
                1 => LiquidType::Water,
                2 => LiquidType::Lava,
                3 => LiquidType::Honey,
                4 => LiquidType::Shimmer,
                _ => LiquidType::None,
            };
            tile.set_liquid(kind, self.liquid_amount);
        }
        tile.set_actuator(self.actuator);
        tile.set_in_active(self.in_active);
        tile.wire_flags = self.wire_flags & 0x0F;
        tile._padding[0] = self.coating_flags & 0x1E;
        tile
    }

    /// Normalizes fields so wire-identical tiles always compare equal during RLE compression.
    fn canonical(self) -> Self {
        let active = self.active;
        let tile_id = if active { self.tile_id } else { 0 };
        let (frame_x, frame_y) = if active && is_frame_important(tile_id) {
            (self.frame_x, self.frame_y)
        } else {
            (-1, -1)
        };
        let (liquid_type, liquid_amount) = if self.liquid_amount > 0 && self.liquid_type != 0 {
            (self.liquid_type.min(4), self.liquid_amount)
        } else {
            (0, 0)
        };
        Self {
            active,
            tile_id,
            frame_x,
            frame_y,
            wall_id: self.wall_id,
            liquid_amount,
            liquid_type,
            slope: if active { self.slope.min(5) } else { 0 },
            actuator: self.actuator,
            in_active: self.in_active,
            wire_flags: self.wire_flags & 0x0F,
            tile_color: if active { self.tile_color } else { 0 },
            wall_color: if self.wall_id != 0 {
                self.wall_color
            } else {
                0
            },
            coating_flags: self.coating_flags & 0x1E,
        }
    }
}

/// Serialized chest summary trailing a `TileSection (10)` uncompressed tile block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSectionChest {
    pub id: i16,
    pub tile_x: i16,
    pub tile_y: i16,
    pub name: String,
}

/// Serialized sign entry trailing a `TileSection (10)` uncompressed tile block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSectionSign {
    pub id: i16,
    pub tile_x: i16,
    pub tile_y: i16,
    pub text: String,
}

/// Serialized tile entity entry trailing a `TileSection (10)` uncompressed tile block
/// (`TileEntity.Write(writer, te, networkSend: false)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSectionEntity {
    pub entity_type: u8,
    pub id: i32,
    pub tile_x: i16,
    pub tile_y: i16,
    /// Type-specific `WriteExtraData(..., networkSend: false)` payload for Terraria v315.
    pub extra_data: Vec<u8>,
}

/// Rectangular tile block carried by `MessageID 10` (`TileSection`).
///
/// Uses authentic Terraria 1.4.4+/1.4.5.0 4-byte flag RLE tile serialization compressed with
/// RFC 1951 raw Deflate (`flate2::write::DeflateEncoder` / `flate2::read::DeflateDecoder`),
/// matching .NET `Ionic.Zlib.DeflateStream` / `NetMessage.CompressTileBlock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSectionBlock {
    pub start_x: i32,
    pub start_y: i32,
    pub width: u16,
    pub height: u16,
    /// Row-major tiles (`len == width as usize * height as usize`).
    pub tiles: Vec<TileSectionTile>,
    /// Chest headers located inside this tile section (`NetMessage._compressChestList`).
    pub chests: Vec<TileSectionChest>,
    /// Sign entries located inside this tile section (`NetMessage._compressSignList`).
    pub signs: Vec<TileSectionSign>,
    /// Tile entities located inside this tile section (`NetMessage._compressEntities`).
    pub tile_entities: Vec<TileSectionEntity>,
}

impl TileSectionBlock {
    /// Creates a validated [`TileSectionBlock`] with row-major tile storage.
    pub fn new(
        start_x: i32,
        start_y: i32,
        width: u16,
        height: u16,
        tiles: Vec<TileSectionTile>,
    ) -> Result<Self, TerrariaProtocolError> {
        if width == 0 || height == 0 {
            return Err(ProtocolError::InvalidField(
                "TileSectionBlock width/height must be > 0",
            ));
        }
        let expected = usize::from(width)
            .checked_mul(usize::from(height))
            .ok_or(ProtocolError::InvalidField("TileSectionBlock dimensions"))?;
        if expected > MAX_TILE_SECTION_TILES || tiles.len() != expected {
            return Err(ProtocolError::InvalidField("TileSectionBlock tile count"));
        }
        Ok(Self {
            start_x,
            start_y,
            width,
            height,
            tiles,
            chests: Vec::new(),
            signs: Vec::new(),
            tile_entities: Vec::new(),
        })
    }

    /// Returns the tile at local block offset `(local_x, local_y)`.
    pub fn get(&self, local_x: u16, local_y: u16) -> Option<&TileSectionTile> {
        if local_x >= self.width || local_y >= self.height {
            return None;
        }
        let idx = usize::from(local_y) * usize::from(self.width) + usize::from(local_x);
        self.tiles.get(idx)
    }

    /// Extracts a rectangular tile region from a [`WorldMap`].
    ///
    /// Coordinates outside the map bounds are filled with [`TileSectionTile::EMPTY`].
    pub fn from_world_map(
        world: &WorldMap,
        start_x: i32,
        start_y: i32,
        width: u16,
        height: u16,
    ) -> Result<Self, TerrariaProtocolError> {
        if width == 0 || height == 0 {
            return Err(ProtocolError::InvalidField(
                "TileSectionBlock width/height must be > 0",
            ));
        }
        let total = usize::from(width)
            .checked_mul(usize::from(height))
            .ok_or(ProtocolError::InvalidField("TileSectionBlock dimensions"))?;
        if total > MAX_TILE_SECTION_TILES {
            return Err(ProtocolError::InvalidField("TileSectionBlock tile count"));
        }
        let mut tiles = Vec::with_capacity(total);
        for dy in 0..i32::from(height) {
            for dx in 0..i32::from(width) {
                let pos = TilePos::new(start_x + dx, start_y + dy);
                let cell = world
                    .get_tile(pos)
                    .map(|t| TileSectionTile::from_world_tile(&t))
                    .unwrap_or(TileSectionTile::EMPTY);
                tiles.push(cell);
            }
        }
        Ok(Self {
            start_x,
            start_y,
            width,
            height,
            tiles,
            chests: Vec::new(),
            signs: Vec::new(),
            tile_entities: Vec::new(),
        })
    }

    /// Applies every in-bounds tile in this section block into `world`, returning how many tiles
    /// were written.
    pub fn apply_to_world_map(&self, world: &WorldMap) -> usize {
        let mut written = 0usize;
        for dy in 0..usize::from(self.height) {
            for dx in 0..usize::from(self.width) {
                let idx = dy * usize::from(self.width) + dx;
                if let Some(cell) = self.tiles.get(idx) {
                    let pos = TilePos::new(self.start_x + dx as i32, self.start_y + dy as i32);
                    if world.set_tile(pos, cell.to_world_tile()) {
                        written += 1;
                    }
                }
            }
        }
        written
    }

    /// Encodes the uncompressed Terraria 1.4.5.0 RLE tile block stream.
    pub fn encode_uncompressed(&self) -> Result<Vec<u8>, TerrariaProtocolError> {
        if self.width == 0 || self.height == 0 {
            return Err(ProtocolError::InvalidField(
                "TileSectionBlock width/height must be > 0",
            ));
        }
        let expected = usize::from(self.width)
            .checked_mul(usize::from(self.height))
            .ok_or(ProtocolError::InvalidField("TileSectionBlock dimensions"))?;
        if self.tiles.len() != expected
            || self.width > i16::MAX as u16
            || self.height > i16::MAX as u16
        {
            return Err(ProtocolError::InvalidField("TileSectionBlock dimensions"));
        }

        let mut out = Vec::with_capacity(18 + expected.min(4096));
        let _ = out.write_i32::<LittleEndian>(self.start_x);
        let _ = out.write_i32::<LittleEndian>(self.start_y);
        let _ = out.write_i16::<LittleEndian>(self.width as i16);
        let _ = out.write_i16::<LittleEndian>(self.height as i16);

        let mut idx = 0usize;
        while idx < self.tiles.len() {
            let tile = self.tiles[idx].canonical();
            let mut rle = 0u16;
            while idx + 1 + usize::from(rle) < self.tiles.len()
                && rle < u16::MAX
                && self.tiles[idx + 1 + usize::from(rle)].canonical() == tile
            {
                rle += 1;
            }

            let mut flags1 = 0u8;
            let mut flags2 = 0u8;
            let mut flags3 = 0u8;
            let flags4 = tile.coating_flags & 0x1E;

            if tile.active {
                flags1 |= 0x02;
                if tile.tile_id > 255 {
                    flags1 |= 0x20;
                }
                if tile.slope != 0 {
                    flags2 |= (tile.slope.min(5) & 0x07) << 4;
                }
                if tile.tile_color != 0 {
                    flags3 |= 0x08;
                }
            }

            if tile.wall_id != 0 {
                flags1 |= 0x04;
                if tile.wall_id > 255 {
                    flags3 |= 0x40;
                }
                if tile.wall_color != 0 {
                    flags3 |= 0x10;
                }
            }

            if tile.liquid_amount > 0 && tile.liquid_type != 0 {
                match tile.liquid_type {
                    1 => flags1 |= 0x08, // Water
                    2 => flags1 |= 0x10, // Lava
                    3 => flags1 |= 0x18, // Honey
                    4 => {
                        flags1 |= 0x08; // Shimmer uses liquid bit + flags3 bit 7
                        flags3 |= 0x80;
                    }
                    _ => {}
                }
            }

            if (tile.wire_flags & 0b0001) != 0 {
                flags2 |= 0x02; // red
            }
            if (tile.wire_flags & 0b0100) != 0 {
                flags2 |= 0x04; // blue
            }
            if (tile.wire_flags & 0b0010) != 0 {
                flags2 |= 0x08; // green
            }
            if (tile.wire_flags & 0b1000) != 0 {
                flags3 |= 0x20; // yellow
            }

            if tile.actuator {
                flags3 |= 0x02;
            }
            if tile.in_active {
                flags3 |= 0x04;
            }

            if rle > 255 {
                flags1 |= 0x80;
            } else if rle > 0 {
                flags1 |= 0x40;
            }

            if flags4 != 0 {
                flags3 |= 0x01;
            }
            if flags3 != 0 {
                flags2 |= 0x01;
            }
            if flags2 != 0 {
                flags1 |= 0x01;
            }

            out.push(flags1);
            if (flags1 & 0x01) != 0 {
                out.push(flags2);
                if (flags2 & 0x01) != 0 {
                    out.push(flags3);
                    if (flags3 & 0x01) != 0 {
                        out.push(flags4);
                    }
                }
            }

            if tile.active {
                if tile.tile_id > 255 {
                    let _ = out.write_u16::<LittleEndian>(tile.tile_id);
                } else {
                    out.push(tile.tile_id as u8);
                }
                if is_frame_important(tile.tile_id) {
                    let _ = out.write_i16::<LittleEndian>(tile.frame_x);
                    let _ = out.write_i16::<LittleEndian>(tile.frame_y);
                }
                if (flags3 & 0x08) != 0 {
                    out.push(tile.tile_color);
                }
            }

            if tile.wall_id != 0 {
                out.push((tile.wall_id & 0xFF) as u8);
                if (flags3 & 0x10) != 0 {
                    out.push(tile.wall_color);
                }
            }

            if (flags1 & 0x18) != 0 {
                out.push(tile.liquid_amount);
            }

            if (flags3 & 0x40) != 0 {
                out.push((tile.wall_id >> 8) as u8);
            }

            if rle > 255 {
                let _ = out.write_u16::<LittleEndian>(rle);
            } else if rle > 0 {
                out.push(rle as u8);
            }

            idx += 1 + usize::from(rle);
        }

        // Authentic Terraria trailing section tables: chests, signs, tile entities
        let chest_count = i16::try_from(self.chests.len())
            .map_err(|_| ProtocolError::InvalidField("TileSectionBlock chest count"))?;
        let _ = out.write_i16::<LittleEndian>(chest_count);
        for chest in &self.chests {
            let _ = out.write_i16::<LittleEndian>(chest.id);
            let _ = out.write_i16::<LittleEndian>(chest.tile_x);
            let _ = out.write_i16::<LittleEndian>(chest.tile_y);
            write_7bit_string(&mut out, &chest.name);
        }

        let sign_count = i16::try_from(self.signs.len())
            .map_err(|_| ProtocolError::InvalidField("TileSectionBlock sign count"))?;
        let _ = out.write_i16::<LittleEndian>(sign_count);
        for sign in &self.signs {
            let _ = out.write_i16::<LittleEndian>(sign.id);
            let _ = out.write_i16::<LittleEndian>(sign.tile_x);
            let _ = out.write_i16::<LittleEndian>(sign.tile_y);
            write_7bit_string(&mut out, &sign.text);
        }

        let te_count = i16::try_from(self.tile_entities.len())
            .map_err(|_| ProtocolError::InvalidField("TileSectionBlock tile entity count"))?;
        let _ = out.write_i16::<LittleEndian>(te_count);
        for te in &self.tile_entities {
            out.push(te.entity_type);
            let _ = out.write_i32::<LittleEndian>(te.id);
            let _ = out.write_i16::<LittleEndian>(te.tile_x);
            let _ = out.write_i16::<LittleEndian>(te.tile_y);
            out.extend_from_slice(&te.extra_data);
        }

        Ok(out)
    }

    /// Decodes an uncompressed Terraria 1.4.5.0 RLE tile block stream.
    pub fn decode_uncompressed(raw: &[u8]) -> Result<Self, TerrariaProtocolError> {
        let mut cursor = Cursor::new(raw);
        let start_x = read_i32(&mut cursor)?;
        let start_y = read_i32(&mut cursor)?;
        let width_i16 = read_i16(&mut cursor)?;
        let height_i16 = read_i16(&mut cursor)?;
        if width_i16 <= 0 || height_i16 <= 0 {
            return Err(ProtocolError::InvalidField(
                "TileSectionBlock width/height must be > 0",
            ));
        }
        let width = width_i16 as u16;
        let height = height_i16 as u16;
        let total_tiles = usize::from(width)
            .checked_mul(usize::from(height))
            .ok_or(ProtocolError::InvalidField("TileSectionBlock dimensions"))?;
        if total_tiles > MAX_TILE_SECTION_TILES {
            return Err(ProtocolError::InvalidField("TileSectionBlock tile count"));
        }

        let mut tiles = Vec::with_capacity(total_tiles);
        while tiles.len() < total_tiles {
            let flags1 = read_u8(&mut cursor)?;
            let flags2 = if (flags1 & 0x01) != 0 {
                read_u8(&mut cursor)?
            } else {
                0
            };
            let flags3 = if (flags2 & 0x01) != 0 {
                read_u8(&mut cursor)?
            } else {
                0
            };
            let flags4 = if (flags3 & 0x01) != 0 {
                read_u8(&mut cursor)?
            } else {
                0
            };

            let mut tile = TileSectionTile::EMPTY;

            if (flags1 & 0x02) != 0 {
                tile.active = true;
                tile.tile_id = if (flags1 & 0x20) != 0 {
                    read_u16(&mut cursor)?
                } else {
                    u16::from(read_u8(&mut cursor)?)
                };
                if is_frame_important(tile.tile_id) {
                    tile.frame_x = read_i16(&mut cursor)?;
                    tile.frame_y = read_i16(&mut cursor)?;
                }
                if (flags3 & 0x08) != 0 {
                    tile.tile_color = read_u8(&mut cursor)?;
                }
                tile.slope = ((flags2 >> 4) & 0x07).min(5);
            }

            if (flags1 & 0x04) != 0 {
                tile.wall_id = u16::from(read_u8(&mut cursor)?);
                if (flags3 & 0x10) != 0 {
                    tile.wall_color = read_u8(&mut cursor)?;
                }
            }

            let liquid_bits = (flags1 & 0x18) >> 3;
            if liquid_bits != 0 {
                tile.liquid_amount = read_u8(&mut cursor)?;
                tile.liquid_type = if (flags3 & 0x80) != 0 {
                    4 // Shimmer
                } else {
                    liquid_bits
                };
            }

            if (flags3 & 0x40) != 0 {
                let high = u16::from(read_u8(&mut cursor)?);
                tile.wall_id |= high << 8;
            }

            let mut wire_flags = 0u8;
            if (flags2 & 0x02) != 0 {
                wire_flags |= 0b0001; // red
            }
            if (flags2 & 0x08) != 0 {
                wire_flags |= 0b0010; // green
            }
            if (flags2 & 0x04) != 0 {
                wire_flags |= 0b0100; // blue
            }
            if (flags3 & 0x20) != 0 {
                wire_flags |= 0b1000; // yellow
            }
            tile.wire_flags = wire_flags;
            tile.actuator = (flags3 & 0x02) != 0;
            tile.in_active = (flags3 & 0x04) != 0;
            tile.coating_flags = flags4 & 0x1E;

            let rle = match flags1 & 0xC0 {
                0x00 => 0usize,
                0x40 => usize::from(read_u8(&mut cursor)?),
                0x80 => usize::from(read_u16(&mut cursor)?),
                _ => {
                    return Err(ProtocolError::InvalidField("TileSectionBlock RLE mode"));
                }
            };

            let run_len = 1 + rle;
            if tiles.len() + run_len > total_tiles {
                return Err(ProtocolError::InvalidField("TileSectionBlock RLE overflow"));
            }
            for _ in 0..run_len {
                tiles.push(tile);
            }
        }

        // Authentic Terraria 1.4.5.0 trailing chest, sign, and tile entity lists
        let mut chests = Vec::new();
        let mut signs = Vec::new();
        let mut tile_entities = Vec::new();

        if (cursor.position() as usize) < raw.len() {
            let chest_count = read_i16(&mut cursor)?;
            if chest_count < 0 {
                return Err(ProtocolError::InvalidField(
                    "TileSectionBlock trailing chest count",
                ));
            }
            chests.reserve(chest_count as usize);
            for _ in 0..chest_count {
                let id = read_i16(&mut cursor)?;
                let tile_x = read_i16(&mut cursor)?;
                let tile_y = read_i16(&mut cursor)?;
                let name = read_7bit_string(&mut cursor)?;
                chests.push(TileSectionChest {
                    id,
                    tile_x,
                    tile_y,
                    name,
                });
            }

            let sign_count = read_i16(&mut cursor)?;
            if sign_count < 0 {
                return Err(ProtocolError::InvalidField(
                    "TileSectionBlock trailing sign count",
                ));
            }
            signs.reserve(sign_count as usize);
            for _ in 0..sign_count {
                let id = read_i16(&mut cursor)?;
                let tile_x = read_i16(&mut cursor)?;
                let tile_y = read_i16(&mut cursor)?;
                let text = read_7bit_string(&mut cursor)?;
                signs.push(TileSectionSign {
                    id,
                    tile_x,
                    tile_y,
                    text,
                });
            }

            let te_count = read_i16(&mut cursor)?;
            if te_count < 0 {
                return Err(ProtocolError::InvalidField(
                    "TileSectionBlock trailing tile entity count",
                ));
            }
            tile_entities.reserve(te_count as usize);
            for _ in 0..te_count {
                let entity_type = read_u8(&mut cursor)?;
                let id = read_i32(&mut cursor)?;
                let tile_x = read_i16(&mut cursor)?;
                let tile_y = read_i16(&mut cursor)?;
                let extra_start = cursor.position() as usize;
                skip_tile_entity_extra_data_v315(&mut cursor, entity_type)?;
                let extra_end = cursor.position() as usize;
                tile_entities.push(TileSectionEntity {
                    entity_type,
                    id,
                    tile_x,
                    tile_y,
                    extra_data: raw[extra_start..extra_end].to_vec(),
                });
            }
        }

        Ok(Self {
            start_x,
            start_y,
            width,
            height,
            tiles,
            chests,
            signs,
            tile_entities,
        })
    }

    /// Encodes and compresses this block using RFC 1951 raw Deflate (matching .NET `DeflateStream`).
    pub fn encode_tile_section_payload(&self) -> Result<Vec<u8>, TerrariaProtocolError> {
        let uncompressed = self.encode_uncompressed()?;
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&uncompressed)
            .map_err(|e| ProtocolError::Compression(e.to_string()))?;
        encoder
            .finish()
            .map_err(|e| ProtocolError::Compression(e.to_string()))
    }

    /// Decompresses an RFC 1951 raw-Deflate `TileSection (10)` payload into a [`TileSectionBlock`].
    pub fn decode_tile_section_payload(compressed: &[u8]) -> Result<Self, TerrariaProtocolError> {
        let mut decoder =
            DeflateDecoder::new(compressed).take(MAX_TILE_SECTION_DECOMPRESSED_BYTES + 1);
        let mut uncompressed = Vec::new();
        decoder
            .read_to_end(&mut uncompressed)
            .map_err(|e| ProtocolError::Compression(e.to_string()))?;
        if uncompressed.len() as u64 > MAX_TILE_SECTION_DECOMPRESSED_BYTES {
            return Err(ProtocolError::Compression(
                "TileSection decompressed payload exceeds safety limit".to_string(),
            ));
        }
        Self::decode_uncompressed(&uncompressed)
    }

    /// Wraps this tile block into an authentic raw-Deflate [`TerrariaPacket::TileSection`] (`MessageID 10`).
    pub fn to_packet(&self) -> Result<TerrariaPacket, TerrariaProtocolError> {
        let data = self.encode_tile_section_payload()?;
        Ok(TerrariaPacket::TileSection { data })
    }

    /// Decodes a [`TerrariaPacket::TileSection`] into a [`TileSectionBlock`].
    pub fn from_packet(packet: &TerrariaPacket) -> Result<Self, TerrariaProtocolError> {
        match packet {
            TerrariaPacket::TileSection { data } => Self::decode_tile_section_payload(data),
            _ => Err(ProtocolError::InvalidField(
                "expected TerrariaPacket::TileSection",
            )),
        }
    }
}

/// Advances `cursor` past `TileEntity.ReadExtraData(reader, 315, networkSend: false)` for all
/// 11 registered Terraria 1.4.5.0 tile entity types (`0..=10`).
fn skip_tile_entity_extra_data_v315(
    cursor: &mut Cursor<&[u8]>,
    entity_type: u8,
) -> Result<(), ProtocolError> {
    fn skip_item_triplet(cursor: &mut Cursor<&[u8]>) -> Result<(), ProtocolError> {
        let _net_id = read_i16(cursor)?;
        let _prefix = read_u8(cursor)?;
        let _stack = read_i16(cursor)?;
        Ok(())
    }

    match entity_type {
        // 0: TETrainingDummy -> i16 npc
        0 => {
            let _npc = read_i16(cursor)?;
        }
        // 1: TEItemFrame, 4: TEWeaponsRack, 6: TEFoodPlatter, 8: TEDeadCellsDisplayJar
        1 | 4 | 6 | 8 => {
            skip_item_triplet(cursor)?;
        }
        // 2: TELogicSensor (networkSend = false) -> u8 logicCheck, bool On
        2 => {
            let _logic_check = read_u8(cursor)?;
            let _on = read_bool(cursor)?;
        }
        // 3: TEDisplayDoll (v315: 9 equip, 9 dyes, 1 misc, plus _pose byte)
        3 => {
            let items_lo = read_u8(cursor)?;
            let dyes_lo = read_u8(cursor)?;
            let _pose = read_u8(cursor)?;
            let misc_hi = read_u8(cursor)?;
            let equip_mask = u16::from(items_lo) | if (misc_hi & 0x02) != 0 { 256 } else { 0 };
            for i in 0..9u16 {
                if (equip_mask & (1 << i)) != 0 {
                    skip_item_triplet(cursor)?;
                }
            }
            let dyes_mask = u16::from(dyes_lo) | if (misc_hi & 0x04) != 0 { 256 } else { 0 };
            for i in 0..9u16 {
                if (dyes_mask & (1 << i)) != 0 {
                    skip_item_triplet(cursor)?;
                }
            }
            if (misc_hi & 0x01) != 0 {
                skip_item_triplet(cursor)?;
            }
        }
        // 5: TEHatRack -> BitsByte(items[0..2], dyes[0..2])
        5 => {
            let bits = read_u8(cursor)?;
            for i in 0..4u8 {
                if (bits & (1 << i)) != 0 {
                    skip_item_triplet(cursor)?;
                }
            }
        }
        // 7: TETeleportationPylon -> no extra data
        7 => {}
        // 9: TEKiteAnchor, 10: TECritterAnchor (TELeashedEntityAnchorWithItem) -> i16 itemType
        9 | 10 => {
            let _item_type = read_i16(cursor)?;
        }
        _ => {
            return Err(ProtocolError::InvalidField(
                "TileSectionBlock unknown TileEntity type",
            ));
        }
    }
    Ok(())
}

/// Single tile liquid change inside `NetLiquidModule` (`module_id = 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetLiquidEntry {
    pub tile_x: u16,
    pub tile_y: u16,
    pub liquid_amount: u8,
    pub liquid_type: u8,
}

/// Encodes a `NetLiquidModule` (`module_id = 0`) payload (`u16 count`, `[i32 packed_xy, u8 amt, u8 type]`).
pub fn encode_liquid_module(entries: &[NetLiquidEntry]) -> Result<Vec<u8>, ProtocolError> {
    let count = u16::try_from(entries.len())
        .map_err(|_| ProtocolError::InvalidField("NetLiquidModule entry count"))?;
    let mut out = Vec::with_capacity(2 + entries.len() * 6);
    let _ = out.write_u16::<LittleEndian>(count);
    for entry in entries {
        let packed = (i32::from(entry.tile_x) << 16) | i32::from(entry.tile_y);
        let _ = out.write_i32::<LittleEndian>(packed);
        out.push(entry.liquid_amount);
        out.push(entry.liquid_type);
    }
    Ok(out)
}

/// Decodes a `NetLiquidModule` (`module_id = 0`) payload into [`NetLiquidEntry`] records.
pub fn decode_liquid_module(data: &[u8]) -> Result<Vec<NetLiquidEntry>, ProtocolError> {
    let mut cursor = Cursor::new(data);
    let count = usize::from(read_u16(&mut cursor)?);
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let packed = read_i32(&mut cursor)?;
        let liquid_amount = read_u8(&mut cursor)?;
        let liquid_type = read_u8(&mut cursor)?;
        entries.push(NetLiquidEntry {
            tile_x: ((packed >> 16) & 0xFFFF) as u16,
            tile_y: (packed & 0xFFFF) as u16,
            liquid_amount,
            liquid_type,
        });
    }
    let consumed = cursor.position() as usize;
    if consumed < data.len() {
        return Err(ProtocolError::TrailingBytes(data.len() - consumed));
    }
    Ok(entries)
}

/// Decoded payload of `NetBestiaryModule` (`module_id = 4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetBestiaryUpdate {
    /// `BestiaryUnlockType.KillCount = 0`: `i16 npc_net_id`, 7-bit-encoded `i32 kill_count`.
    KillCount { npc_net_id: i16, kill_count: i32 },
    /// `BestiaryUnlockType.Sight = 1`: `i16 npc_net_id`.
    Sight { npc_net_id: i16 },
    /// `BestiaryUnlockType.Chat = 2`: `i16 npc_net_id`.
    Chat { npc_net_id: i16 },
}

/// Encodes a `NetBestiaryModule` (`module_id = 4`) payload.
pub fn encode_bestiary_module(update: NetBestiaryUpdate) -> Vec<u8> {
    let mut out = Vec::with_capacity(8);
    match update {
        NetBestiaryUpdate::KillCount {
            npc_net_id,
            kill_count,
        } => {
            out.push(0);
            let _ = out.write_i16::<LittleEndian>(npc_net_id);
            write_7bit_encoded_int(&mut out, kill_count as u32);
        }
        NetBestiaryUpdate::Sight { npc_net_id } => {
            out.push(1);
            let _ = out.write_i16::<LittleEndian>(npc_net_id);
        }
        NetBestiaryUpdate::Chat { npc_net_id } => {
            out.push(2);
            let _ = out.write_i16::<LittleEndian>(npc_net_id);
        }
    }
    out
}

/// Decodes a `NetBestiaryModule` (`module_id = 4`) payload.
pub fn decode_bestiary_module(data: &[u8]) -> Result<NetBestiaryUpdate, ProtocolError> {
    let mut cursor = Cursor::new(data);
    let kind = read_u8(&mut cursor)?;
    let npc_net_id = read_i16(&mut cursor)?;
    let update = match kind {
        0 => {
            let kill_count = read_7bit_encoded_int(&mut cursor)? as i32;
            NetBestiaryUpdate::KillCount {
                npc_net_id,
                kill_count,
            }
        }
        1 => NetBestiaryUpdate::Sight { npc_net_id },
        2 => NetBestiaryUpdate::Chat { npc_net_id },
        _ => return Err(ProtocolError::InvalidField("NetBestiaryModule kind")),
    };
    let consumed = cursor.position() as usize;
    if consumed < data.len() {
        return Err(ProtocolError::TrailingBytes(data.len() - consumed));
    }
    Ok(update)
}

/// Decoded payload of `NetCreativePowersModule` (`module_id = 5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetCreativePowerPayload {
    pub power_id: u16,
    pub data: Vec<u8>,
}

/// Encodes a `NetCreativePowersModule` (`module_id = 5`) payload.
pub fn encode_creative_powers_module(power_id: u16, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + data.len());
    let _ = out.write_u16::<LittleEndian>(power_id);
    out.extend_from_slice(data);
    out
}

/// Decodes a `NetCreativePowersModule` (`module_id = 5`) payload.
pub fn decode_creative_powers_module(
    data: &[u8],
) -> Result<NetCreativePowerPayload, ProtocolError> {
    let mut cursor = Cursor::new(data);
    let power_id = read_u16(&mut cursor)?;
    let rest = read_remaining(&mut cursor);
    Ok(NetCreativePowerPayload {
        power_id,
        data: rest,
    })
}

/// Decoded payload of `NetTeleportPylonModule` (`module_id = 7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetTeleportPylonEvent {
    /// `0 = PylonWasAdded`, `1 = PylonWasRemoved`, `2 = PlayerRequestsTeleport`.
    pub sub_packet: u8,
    pub tile_x: i16,
    pub tile_y: i16,
    pub pylon_type: u8,
}

/// Encodes a `NetTeleportPylonModule` (`module_id = 7`) payload.
pub fn encode_teleport_pylon_module(event: NetTeleportPylonEvent) -> Vec<u8> {
    let mut out = Vec::with_capacity(6);
    out.push(event.sub_packet);
    let _ = out.write_i16::<LittleEndian>(event.tile_x);
    let _ = out.write_i16::<LittleEndian>(event.tile_y);
    out.push(event.pylon_type);
    out
}

/// Decodes a `NetTeleportPylonModule` (`module_id = 7`) payload.
pub fn decode_teleport_pylon_module(data: &[u8]) -> Result<NetTeleportPylonEvent, ProtocolError> {
    let mut cursor = Cursor::new(data);
    let sub_packet = read_u8(&mut cursor)?;
    if sub_packet > 2 {
        return Err(ProtocolError::InvalidField(
            "NetTeleportPylonModule sub_packet",
        ));
    }
    let tile_x = read_i16(&mut cursor)?;
    let tile_y = read_i16(&mut cursor)?;
    let pylon_type = read_u8(&mut cursor)?;
    let consumed = cursor.position() as usize;
    if consumed < data.len() {
        return Err(ProtocolError::TrailingBytes(data.len() - consumed));
    }
    Ok(NetTeleportPylonEvent {
        sub_packet,
        tile_x,
        tile_y,
        pylon_type,
    })
}

/// Bidirectional Terraria 1.4.5.0 payload for `QuickStackChests (85)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickStackChestsPayload {
    /// Client-to-server (`QuickStacking.WriteNetInventorySlots` + `smart_stack` bool).
    ClientSlots { slots: Vec<i16>, smart_stack: bool },
    /// Server-to-client (`QuickStacking.WriteBlockedChestList`).
    BlockedChests { chest_ids: Vec<u16> },
}

/// Optional active-bubble body for `SyncEmoteBubble (91)` when `anchor_type != 255`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmoteBubbleDetails {
    pub entity_id: u16,
    pub lifetime_ticks: u16,
    pub emote: u8,
    pub metadata: Option<i16>,
}

/// Value body carried by `TEDisplayDollDataSync (121)` (`TEDisplayDoll.WriteData`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeDisplayDollSyncData {
    /// `command == 2`: sets mannequin pose byte (`u8`).
    Pose(u8),
    /// `command` in `0` (equip), `1` (dye), `3` (misc): syncs item `(item_id, stack, prefix)`.
    Item {
        item_id: u16,
        stack: u16,
        prefix: u8,
    },
}

/// Decodes a client-to-server `NetTextModule (module_id = 1)` chat payload `(command, text)`.
pub fn decode_client_chat_module(data: &[u8]) -> Result<(String, String), ProtocolError> {
    let mut cursor = Cursor::new(data);
    let command = read_7bit_string(&mut cursor)?;
    let text = read_7bit_string(&mut cursor)?;
    let consumed = cursor.position() as usize;
    if consumed < data.len() {
        return Err(ProtocolError::TrailingBytes(data.len() - consumed));
    }
    Ok((command, text))
}

/// Decodes a server-to-client `NetTextModule (module_id = 1)` chat broadcast `(author_id, text, rgb)`.
pub fn decode_server_chat_module(data: &[u8]) -> Result<(u8, NetworkText, [u8; 3]), ProtocolError> {
    let mut cursor = Cursor::new(data);
    let author_id = read_u8(&mut cursor)?;
    let text = NetworkText::decode(&mut cursor)?;
    let color = read_rgb(&mut cursor)?;
    let consumed = cursor.position() as usize;
    if consumed < data.len() {
        return Err(ProtocolError::TrailingBytes(data.len() - consumed));
    }
    Ok((author_id, text, color))
}

/// Complete Terraria 1.4.5.0 wire packet enumeration covering all 162 `MessageID 0..=161` values.
#[derive(Debug, Clone, PartialEq)]
pub enum TerrariaPacket {
    /// `MessageID 1` — Client handshake carrying `"Terraria315"`.
    ConnectRequest { version: String },
    /// `MessageID 2` — Server kick / disconnect reason.
    Disconnect { reason: NetworkText },
    /// `MessageID 3` — Server assigns player slot index.
    PlayerIndex {
        player_id: u8,
        server_wants_to_run_check_bytes: bool,
    },
    /// `MessageID 4` — Player appearance, voice, name, colors, and difficulty flags.
    PlayerInfo {
        player_id: u8,
        skin_variant: u8,
        voice_variant: u8,
        voice_pitch_offset: f32,
        hair: u8,
        name: String,
        hair_dye: u8,
        hide_visuals: u8,
        hide_visuals2: u8,
        hide_misc: u8,
        hair_color: [u8; 3],
        skin_color: [u8; 3],
        eye_color: [u8; 3],
        shirt_color: [u8; 3],
        under_shirt_color: [u8; 3],
        pants_color: [u8; 3],
        shoe_color: [u8; 3],
        difficulty_flags: u8,
        torch_flags: u8,
        extra_flags: u8,
    },
    /// `MessageID 5` — Sync a single player inventory/armor/loadout slot.
    SyncEquipment {
        player_id: u8,
        slot: i16,
        stack: i16,
        prefix: u8,
        net_id: i16,
        /// `BitsByte`: bit 0 = `favorited`, bit 1 = `indicateBlockedSlot`.
        flags: u8,
    },
    /// `MessageID 6` — Client requests world header metadata.
    RequestWorldData,
    /// `MessageID 7` — Full Terraria 1.4.5.0 (`curRelease 315`) world metadata header.
    WorldData {
        time: i32,
        day_and_moon_info: u8,
        moon_phase: u8,
        max_tiles_x: i16,
        max_tiles_y: i16,
        spawn_x: i16,
        spawn_y: i16,
        world_surface: i16,
        rock_layer: i16,
        world_id: i32,
        world_name: String,
        game_mode: u8,
        world_unique_id: [u8; 16],
        world_generator_version: u64,
        moon_type: u8,
        /// Forest tree background variants (`treeBG1..=treeBG4`).
        tree_bg: [u8; 4],
        corrupt_bg: u8,
        jungle_bg: u8,
        snow_bg: u8,
        hallow_bg: u8,
        crimson_bg: u8,
        desert_bg: u8,
        ocean_bg: u8,
        mushroom_bg: u8,
        underworld_bg: u8,
        ice_back_style: u8,
        jungle_back_style: u8,
        hell_back_style: u8,
        wind_speed_target: f32,
        cloud_count: u8,
        tree_x: [i32; 3],
        tree_style: [u8; 4],
        cave_back_x: [i32; 3],
        cave_back_style: [u8; 4],
        /// `TreeTopsInfo._variations` (`AreaId.Count == 13` bytes in Terraria 1.4.5.0).
        tree_tops: [u8; 13],
        rain_intensity: f32,
        /// 10 `BitsByte` flags covering bosses, events, special seeds, town slimes, and 1.4.5.0 seeds.
        world_flags: [u8; 10],
        sundial_cooldown: u8,
        moondial_cooldown: u8,
        /// `[Copper, Iron, Silver, Gold, Cobalt, Mythril, Adamantite]` saved ore tile IDs.
        ore_tiers: [i16; 7],
        invasion_type: i8,
        lobby_id: u64,
        sandstorm_severity: f32,
        /// `ExtraSpawnPointManager.extraSpawnPoints` (`u8 count` + `(i16, i16)` pairs).
        extra_spawn_points: Vec<(i16, i16)>,
    },
    /// `MessageID 8` — Client requests initial tile sections around spawn (with team for team-spawn seeds).
    RequestTileData {
        spawn_x: i32,
        spawn_y: i32,
        team: u8,
    },
    /// `MessageID 9` — Server progress/status text during world load.
    StatusText {
        status_max: i32,
        text: NetworkText,
        flags: u8,
    },
    /// `MessageID 10` — RFC 1951 raw-Deflate compressed tile section stream (`NetMessage.CompressTileBlock`).
    TileSection { data: Vec<u8> },
    /// `MessageID 11` — Instructs client to frame a rectangular region of tile sections.
    TileFrameSection {
        start_x: i16,
        start_y: i16,
        end_x: i16,
        end_y: i16,
    },
    /// `MessageID 12` — Player spawn / respawn event.
    PlayerSpawn {
        player_id: u8,
        spawn_x: i16,
        spawn_y: i16,
        respawn_timer: i32,
        number_of_deaths_pve: i16,
        number_of_deaths_pvp: i16,
        team: u8,
        context: u8,
    },
    /// `MessageID 13` — Player input bitflags, position, and conditional velocity/mount/return/camera fields.
    PlayerControls {
        player_id: u8,
        control_flags: u8,
        pulley_flags: u8,
        misc_flags: u8,
        sleeping_flags: u8,
        selected_item: u8,
        position: [f32; 2],
        velocity: Option<[f32; 2]>,
        /// Present when `pulley_flags & 0x80 != 0` (`Mount.Type`).
        mount_type: Option<u16>,
        potion_of_return: Option<([f32; 2], [f32; 2])>,
        /// Present when `sleeping_flags & 0x20 != 0` (`netCameraTarget`).
        net_camera_target: Option<[f32; 2]>,
    },
    /// `MessageID 14` — Player slot active / inactive status.
    PlayerActive { player_id: u8, active: bool },
    /// `MessageID 16` — Player current & maximum HP.
    PlayerHp {
        player_id: u8,
        stat_life: i16,
        stat_life_max: i16,
    },
    /// `MessageID 17` — Single tile/wall/wire/slope edit.
    TileManipulation {
        action: u8,
        tile_x: i16,
        tile_y: i16,
        flags1: i16,
        flags2: u8,
    },
    /// `MessageID 18` — Day/night clock synchronization.
    TimeSet {
        day_time: bool,
        time: i32,
        sun_mod_y: i16,
        moon_mod_y: i16,
    },
    /// `MessageID 19` — Door/trapdoor/tall-gate toggle.
    DoorUse {
        change_type: u8,
        tile_x: i16,
        tile_y: i16,
        direction: u8,
    },
    /// `MessageID 20` — Rectangular tile square update.
    TileSquare {
        tile_x: i16,
        tile_y: i16,
        width: u8,
        height: u8,
        change_type: u8,
        tile_data: Vec<u8>,
    },
    /// `MessageID 21` — World item drop synchronization.
    SyncItem {
        item_id: i16,
        position: [f32; 2],
        velocity: [f32; 2],
        stack: i16,
        prefix: u8,
        no_delay: u8,
        net_id: i16,
    },
    /// `MessageID 22` — World item ownership & position update.
    ItemOwner {
        item_id: i16,
        owner: u8,
        position: [f32; 2],
    },
    /// `MessageID 23` — Full NPC state, conditional AI/scaling slots, variable-width HP, and catchable owner.
    SyncNpc {
        npc_id: i16,
        position: [f32; 2],
        velocity: [f32; 2],
        target: u16,
        flags1: u8,
        flags2: u8,
        ai: [Option<f32>; 4],
        net_id: i16,
        /// Present when `flags2 & 0x01 != 0` (`statsScaledForThisManyPlayers`).
        player_count: Option<u8>,
        /// Present when `flags2 & 0x04 != 0` (`strengthMultiplier`).
        strength_multiplier: Option<f32>,
        life: Option<i32>,
        /// Present for catchable critter NPCs (`Main.npcCatchable[type]`) as a trailing byte.
        release_owner: Option<u8>,
    },
    /// `MessageID 24` — Legacy melee strike (`UnusedMeleeStrike`, active in `SendData`/`GetData`).
    UnusedMeleeStrike { npc_id: i16, player_id: u8 },
    /// `MessageID 27` — Projectile creation and update packet.
    SyncProjectile {
        identity: i16,
        position: [f32; 2],
        velocity: [f32; 2],
        owner: u8,
        proj_type: i16,
        ai: [Option<f32>; 3],
        banner_id: Option<u16>,
        damage: Option<i16>,
        knockback: Option<f32>,
        original_damage: Option<i16>,
        uuid: Option<i16>,
    },
    /// `MessageID 28` — Strike / damage an NPC.
    NpcStrike {
        npc_id: i16,
        damage: i16,
        knockback: f32,
        hit_direction: u8,
        crit: bool,
    },
    /// `MessageID 29` — Destroy projectile owned by a player.
    KillProjectile { identity: i16, owner: u8 },
    /// `MessageID 30` — Toggle player PvP flag.
    TogglePvp { player_id: u8, pvp: bool },
    /// `MessageID 31` — Request to open a world chest at tile coordinates.
    RequestChestOpen { tile_x: i16, tile_y: i16 },
    /// `MessageID 32` — Sync a single slot inside a world chest.
    SyncChestItem {
        chest_id: i16,
        slot: u8,
        stack: i16,
        prefix: u8,
        net_id: i16,
    },
    /// `MessageID 33` — Open/close/rename active chest for a player.
    SyncPlayerChest {
        chest_id: i16,
        chest_x: i16,
        chest_y: i16,
        name: Option<String>,
    },
    /// `MessageID 34` — Place or destroy a chest / dresser / storage furniture tile.
    ChestUpdates {
        action: u8,
        tile_x: i16,
        tile_y: i16,
        style: i16,
        chest_id: i16,
    },
    /// `MessageID 35` — Broadcast player health recovery effect.
    PlayerHeal { player_id: u8, heal_amount: i16 },
    /// `MessageID 36` — Sync player biome/zone bitfields (`zone1..zone5` + `townNPCs` byte).
    SyncPlayerZone { player_id: u8, zone_flags: [u8; 6] },
    /// `MessageID 37` — Server challenges client for the server password.
    RequestPassword,
    /// `MessageID 38` — Client submits server password during authentication.
    SendPassword { password: String },
    /// `MessageID 39` — Server releases ownership reservation of a dropped world item.
    ReleaseItemOwnership { item_id: i16 },
    /// `MessageID 40` — Sync which Town NPC a player is currently speaking to (`-1` = none).
    SyncTalkNpc { player_id: u8, npc_index: i16 },
    /// `MessageID 41` — Sync a player's active item rotation angle and animation countdown ticks.
    ItemRotationAndAnimation {
        player_id: u8,
        item_rotation: f32,
        item_animation: i16,
    },
    /// `MessageID 42` — Player current & maximum mana.
    PlayerMana {
        player_id: u8,
        stat_mana: i16,
        stat_mana_max: i16,
    },
    /// `MessageID 43` — Broadcast player mana restoration visual popup.
    ManaEffect { player_id: u8, mana_amount: i16 },
    /// `MessageID 45` — Change a player's PvP team (`0..=5`).
    TeamChange { player_id: u8, team: u8 },
    /// `MessageID 46` — Client requests the text of a sign at tile coordinates `(tile_x, tile_y)`.
    OpenSignRequest { tile_x: i16, tile_y: i16 },
    /// `MessageID 47` — Server responds with sign text, or client submits an edited sign entry.
    OpenSignResponse {
        sign_id: i16,
        tile_x: i16,
        tile_y: i16,
        text: String,
        player_id: u8,
        sign_flags: u8,
    },
    /// `MessageID 48` — Authoritative single-tile liquid level & liquid type update.
    ///
    /// `liquid_type` follows Terraria `LiquidID` (`0 = Water, 1 = Lava, 2 = Honey, 3 = Shimmer`).
    LiquidUpdate {
        tile_x: i16,
        tile_y: i16,
        liquid_amount: u8,
        liquid_type: u8,
    },
    /// `MessageID 49` — Server signals client to perform initial spawn into world.
    InitialSpawn,
    /// `MessageID 50` — Sync a player's active buff list (zero-terminated `u16` sequence).
    PlayerBuffs { player_id: u8, buffs: Vec<u16> },
    /// `MessageID 51` — Trigger miscellaneous NPC/world event effects (Skeletron spawn, Sundial, Moondial, Mimic smoke).
    MiscDataSync { player_id: u8, misc_type: u8 },
    /// `MessageID 52` — Lock or unlock a chest or temple door (`1 = UnlockChest, 2 = UnlockDoor, 3 = LockChest`).
    LockAndUnlock {
        lock_type: u8,
        tile_x: i16,
        tile_y: i16,
    },
    /// `MessageID 53` — Add/apply a buff or debuff to an NPC.
    AddNpcBuff {
        npc_id: i16,
        buff_type: u16,
        time_ticks: i16,
    },
    /// `MessageID 54` — Sync an NPC's active `(buff_type, time_ticks)` list (zero-terminated).
    NpcBuffs { npc_id: i16, buffs: Vec<(u16, u16)> },
    /// `MessageID 55` — Apply a PvP buff to another player (`AddPlayerBuffPvP`).
    AddPlayerBuffPvP {
        player_id: u8,
        buff_type: u16,
        time_ticks: i32,
    },
    /// `MessageID 56` — Request (`info: None`) or sync (`info: Some((name, variation_index))`) a Town NPC's unique name and variation.
    UniqueTownNpcInfoSyncRequest {
        npc_id: i16,
        info: Option<(String, i32)>,
    },
    /// `MessageID 57` — World good/evil/crimson spread percentages (`WorldGen.tGood/tEvil/tBlood`).
    WorldBiomePercentages { good: u8, evil: u8, blood: u8 },
    /// `MessageID 58` — Play a musical instrument note (Harp, Bell, Guitar, Drum) at pitch `note`.
    InstrumentSound { player_id: u8, note: f32 },
    /// `MessageID 59` — Trigger a wired switch / lever / pressure plate at `(tile_x, tile_y)`.
    HitSwitch { tile_x: i16, tile_y: i16 },
    /// `MessageID 60` — Town NPC housing coordinates and homeless status (`NPC.homeTileX/Y/homeless`).
    NpcHomeUpdate {
        npc_id: i16,
        home_x: i16,
        home_y: i16,
        homeless: u8,
    },
    /// `MessageID 61` — Spawn a boss, use a town pet license, or start an invasion/event.
    SpawnBossUseLicenseStartEvent {
        player_id: i16,
        event_or_boss_type: i16,
    },
    /// `MessageID 62` — Player ninja/shadow/brain-of-confusion dodge trigger.
    PlayerDodge { player_id: u8, dodge_type: u8 },
    /// `MessageID 63` — Sync foreground tile paint color (`coat_type = 0`) or coating
    /// (`coat_type = 1` illuminant/fullbright, `coat_type = 2` echo/invisible).
    SyncTilePaintOrCoating {
        tile_x: i16,
        tile_y: i16,
        color: u8,
        coat_type: u8,
    },
    /// `MessageID 64` — Sync background wall paint color (`coat_type = 0`) or coating
    /// (`coat_type = 1` illuminant/fullbright, `coat_type = 2` echo/invisible).
    SyncWallPaintOrCoating {
        tile_x: i16,
        tile_y: i16,
        color: u8,
        coat_type: u8,
    },
    /// `MessageID 65` — Teleport a player or NPC entity with optional extra style metadata.
    TeleportEntity {
        flags: u8,
        target_id: i16,
        position: [f32; 2],
        style: u8,
        extra_info: Option<i32>,
    },
    /// `MessageID 66` — Heal another player (Spectre Hood / Vampire Knives lifesteal).
    PlayerHealOther { player_id: u8, heal_amount: i16 },
    /// `MessageID 68` — Client unique identifier string (`Main.clientUUID`) sent during handshake.
    ClientUuid { uuid: String },
    /// `MessageID 69` — Sync or update the custom name of a world chest.
    ChestName {
        chest_id: i16,
        tile_x: i16,
        tile_y: i16,
        name: String,
    },
    /// `MessageID 70` — Player caught a critter NPC with a bug net.
    BugCatching { npc_id: i16, player_id: u8 },
    /// `MessageID 71` — Player released a critter item back into the world as an NPC.
    BugReleasing {
        x: i32,
        y: i32,
        npc_type: i16,
        style: u8,
    },
    /// `MessageID 72` — Sync the Traveling Merchant's active shop inventory item IDs.
    TravelMerchantItems { items: Vec<i16> },
    /// `MessageID 73` — Request server-initiated teleportation (`0 = TeleportationPotion, 1 = MagicConch, 2 = DemonConch, 3 = Shellphone`).
    RequestTeleportationByServer { teleport_type: u8 },
    /// `MessageID 74` — Sync the current daily Angler quest index and completion status.
    AnglerQuest { quest_index: u8, completed: bool },
    /// `MessageID 75` — Notify server that the client completed today's Angler fishing quest.
    AnglerQuestFinished,
    /// `MessageID 76` — Sync a player's cumulative Angler quest completions and Golfer score.
    QuestsCountSync {
        player_id: u8,
        angler_quests_finished: i32,
        golfer_score_accumulated: i32,
    },
    /// `MessageID 77` — Spawn a temporary tile animation at `(tile_x, tile_y)`.
    TemporaryAnimation {
        animation_type: i16,
        tile_type: u16,
        tile_x: i16,
        tile_y: i16,
    },
    /// `MessageID 78` — Report invasion or moon event progress bar and wave counter.
    InvasionProgressReport {
        progress: i32,
        max_progress: i32,
        icon: i8,
        wave: i8,
    },
    /// `MessageID 79` — Place a multi-tile furniture/object tile with style and orientation.
    PlaceObject {
        tile_x: i16,
        tile_y: i16,
        tile_type: i16,
        style: i16,
        alternate: u8,
        random: i8,
        direction: bool,
    },
    /// `MessageID 80` — Sync the active chest index currently opened by `player_id`.
    SyncPlayerChestIndex { player_id: u8, chest_id: i16 },
    /// `MessageID 81` — Floating integer combat text broadcast.
    CombatTextInt {
        position: [f32; 2],
        color: [u8; 3],
        amount: i32,
    },
    /// `MessageID 82` — Multiplexed `NetModule` frame (e.g. `NetTextModule = 1`).
    NetModules { module_id: u16, data: Vec<u8> },
    /// `MessageID 84` — Sync player stealth factor (Shroomite / Vortex armor).
    PlayerStealth { player_id: u8, stealth: f32 },
    /// `MessageID 85` — Bidirectional Terraria 1.4.5.0 quick-stack request or blocked-chest list.
    QuickStackChests { payload: QuickStackChestsPayload },
    /// `MessageID 86` — Share or remove (`entity: None`) a world tile entity by ID.
    TileEntitySharing {
        tile_entity_id: i32,
        entity: Option<TileEntityShareData>,
    },
    /// `MessageID 87` — Place a new tile entity of `tile_entity_type` at `(tile_x, tile_y)`.
    TileEntityPlacement {
        tile_x: i16,
        tile_y: i16,
        tile_entity_type: u8,
    },
    /// `MessageID 88` — Bitmask-encoded property overrides for a dropped world item.
    ItemTweaker {
        item_id: i16,
        color: Option<u32>,
        damage: Option<u16>,
        knockback: Option<f32>,
        use_animation: Option<u16>,
        use_time: Option<u16>,
        shoot: Option<i16>,
        shoot_speed: Option<f32>,
        width: Option<i16>,
        height: Option<i16>,
        scale: Option<f32>,
        ammo: Option<i16>,
        use_ammo: Option<i16>,
        not_ammo: Option<bool>,
    },
    /// `MessageID 89` — Request placing an item into an Item Frame tile entity.
    ItemFrameTryPlacing {
        tile_x: i16,
        tile_y: i16,
        net_id: i16,
        prefix: u8,
        stack: i16,
    },
    /// `MessageID 90` — Client-instanced world item drop (e.g., Expert Treasure Bags).
    InstancedItem {
        item_id: i16,
        position: [f32; 2],
        velocity: [f32; 2],
        stack: i16,
        prefix: u8,
        no_delay: u8,
        net_id: i16,
    },
    /// `MessageID 91` — Sync or clear (`anchor_type == 255`, `details: None`) an in-world emote bubble.
    SyncEmoteBubble {
        emote_id: i32,
        anchor_type: u8,
        details: Option<EmoteBubbleDetails>,
    },
    /// `MessageID 92` — Sync extra coin value stored on an NPC (`NPC.extraValue`).
    SyncExtraValue {
        npc_index: i16,
        extra_value: i32,
        position: [f32; 2],
    },
    /// `MessageID 93` — Social platform handshake payload (`SocialAPI.Network`).
    SocialHandshake { data: Vec<u8> },
    /// `MessageID 94` — Developer command payload (`command, arg1, arg2, arg3`).
    DevCommands {
        command: String,
        arg1: i32,
        arg2: f32,
        arg3: f32,
    },
    /// `MessageID 95` — Destroy another player's Portal Gun portal.
    MurderSomeoneElsesPortal {
        portal_owner: u16,
        portal_color_index: u8,
    },
    /// `MessageID 96` — Teleport a player through a Portal Gun portal.
    TeleportPlayerThroughPortal {
        player_id: u8,
        portal_color_index: i16,
        new_position: [f32; 2],
        velocity: [f32; 2],
    },
    /// `MessageID 97` — Notify client of an NPC kill for achievement tracking.
    AchievementMessageNpcKilled { npc_net_id: i16 },
    /// `MessageID 98` — Notify client of a gameplay event for achievement tracking.
    AchievementMessageEventHappened { event_id: i16 },
    /// `MessageID 99` — Sync a summoner player's minion rest target coordinates.
    MinionRestTargetUpdate {
        player_id: u8,
        target_position: [f32; 2],
    },
    /// `MessageID 100` — Teleport an NPC through a Portal Gun portal.
    TeleportNpcThroughPortal {
        npc_id: u16,
        portal_color_index: i16,
        new_position: [f32; 2],
        velocity: [f32; 2],
    },
    /// `MessageID 101` — Sync remaining shield kill counts for the four Celestial Pillars.
    UpdateTowerShieldStrengths {
        solar_shield: u16,
        vortex_shield: u16,
        nebula_shield: u16,
        stardust_shield: u16,
    },
    /// `MessageID 102` — Request Nebula armor booster buff level-up at `origin`.
    NebulaLevelupRequest {
        player_id: u8,
        levelup_type: u16,
        origin: [f32; 2],
    },
    /// `MessageID 103` — Sync Moon Lord impending-doom countdown ticks.
    MoonlordHorror {
        max_moonlord_countdown: i32,
        moonlord_countdown: i32,
    },
    /// `MessageID 104` — Override an NPC shop slot's item, price, and flags.
    ShopOverride {
        slot: u8,
        item_type: i16,
        stack: i16,
        prefix: u8,
        value: i32,
        flags: u8,
    },
    /// `MessageID 105` — Toggle a Gem Lock wiring trigger at `(tile_x, tile_y)`.
    GemLockToggle { tile_x: i16, tile_y: i16, on: bool },
    /// `MessageID 106` — Spawn a smoke gore puff at a packed `HalfVector2` coordinate.
    PoofOfSmoke { packed_position: u32 },
    /// `MessageID 107` — Colored `NetworkText` smart chat/server message with length limit.
    SmartTextMessage {
        color: [u8; 3],
        text: NetworkText,
        message_length_limit: i16,
    },
    /// `MessageID 108` — Fire a wired Cannon, Bunny Cannon, or Snowball Launcher.
    WiredCannonShot {
        damage: i16,
        knockback: f32,
        tile_x: i16,
        tile_y: i16,
        angle: i16,
        ammo: i16,
        player_id: u8,
    },
    /// `MessageID 109` — Perform a Grand Design mass wire placement/cut operation.
    MassWireOperation {
        start_x: i16,
        start_y: i16,
        end_x: i16,
        end_y: i16,
        tool_mode: u8,
    },
    /// `MessageID 110` — Deduct wire or actuators consumed by a mass wire operation.
    MassWireOperationPay {
        item_type: i16,
        quantity: i16,
        player_id: u8,
    },
    /// `MessageID 111` — Toggle the Birthday Party event (`BirthdayParty.ToggleManualParty`).
    ToggleParty,
    /// `MessageID 112` — Trigger special world particle/growth effects (trees, fairies, etc.).
    SpecialFx {
        fx_type: u8,
        tile_x: i32,
        tile_y: i32,
        height: u8,
        gore_id: i16,
        extra: u8,
    },
    /// `MessageID 113` — Start Old One's Army invasion at the Eternia Crystal stand.
    CrystalInvasionStart { tile_x: i16, tile_y: i16 },
    /// `MessageID 114` — Clear all Old One's Army invasion entities and crystals (`CrystalInvasionWipeAllTheThingsss`).
    CrystalInvasionWipeAll,
    /// `MessageID 115` — Update a player's targeted NPC index for summon minions (`-1` = none).
    MinionAttackTargetUpdate {
        player_id: u8,
        minion_attack_target_npc: i16,
    },
    /// `MessageID 116` — Sync remaining wait time between Old One's Army waves.
    CrystalInvasionSendWaitTime { time_left: i32 },
    /// `MessageID 117` — Modern player hurt packet carrying `PlayerDeathReason`.
    PlayerHurtV2 {
        player_id: u8,
        reason: PlayerDeathReason,
        damage: i16,
        hit_direction: u8,
        flags: u8,
        cooldown_counter: i8,
    },
    /// `MessageID 118` — Modern player death packet carrying `PlayerDeathReason`.
    PlayerDeathV2 {
        player_id: u8,
        reason: PlayerDeathReason,
        damage: i16,
        hit_direction: u8,
        pvp: bool,
    },
    /// `MessageID 119` — Floating localized/string combat text broadcast.
    CombatTextString {
        position: [f32; 2],
        color: [u8; 3],
        text: NetworkText,
    },
    /// `MessageID 120` — Player triggered an emoji emote from the emote menu.
    Emoji { player_id: u8, emote_id: u8 },
    /// `MessageID 121` — Sync an equipment/dye/misc slot or pose on a Mannequin (`TEDisplayDoll`).
    TeDisplayDollDataSync {
        player_id: u8,
        tile_entity_id: i32,
        slot: u8,
        /// `0 = equip`, `1 = dye`, `2 = pose`, `3 = misc`.
        command: u8,
        data: TeDisplayDollSyncData,
    },
    /// `MessageID 122` — Request interactive edit lock on a tile entity.
    RequestTileEntityInteraction { tile_entity_id: i32, player_id: u8 },
    /// `MessageID 123` — Request placing an item onto a Weapon Rack tile entity.
    WeaponsRackTryPlacing {
        tile_x: i16,
        tile_y: i16,
        net_id: i16,
        prefix: u8,
        stack: i16,
    },
    /// `MessageID 124` — Sync a hat (`slot 0..=1`) or dye (`slot 2..=3`) slot on a Hat Rack (`TEHatRack`).
    TeHatRackItemSync {
        player_id: u8,
        tile_entity_id: i32,
        slot: u8,
        item_id: u16,
        stack: u16,
        prefix: u8,
    },
    /// `MessageID 125` — Sync incremental pickaxe tile damage cracks across peers.
    SyncTilePicking {
        player_id: u8,
        tile_x: i16,
        tile_y: i16,
        pick_damage: u8,
    },
    /// `MessageID 126` — Sync an enemy coin-loss revenge marker (`CoinLossRevengeSystem`).
    SyncRevengeMarker {
        unique_id: i32,
        position: [f32; 2],
        npc_net_id: i32,
        npc_hp_percent: f32,
        npc_type: i32,
        npc_ai_style: i32,
        coin_value: i32,
        base_value: f32,
        spawned_from_statue: bool,
    },
    /// `MessageID 127` — Remove an existing coin-loss revenge marker by `unique_id`.
    RemoveRevengeMarker { unique_id: i32 },
    /// `MessageID 128` — Broadcast a golf ball landing in a golf cup.
    LandGolfBallInCup {
        player_id: u8,
        tile_x: u16,
        tile_y: u16,
        hits: u16,
        projectile_id: u16,
    },
    /// `MessageID 129` — Server signals that initial world/tile sync is finished.
    FinishedConnectingToServer,
    /// `MessageID 130` — Spawn a fished-up enemy or critter NPC at `(tile_x, tile_y)`.
    FishOutNpc {
        tile_x: u16,
        tile_y: u16,
        npc_type: i16,
    },
    /// `MessageID 131` — Adjust NPC immunity timer and originating player (`NPC.SetImmune`).
    TamperWithNpc {
        npc_id: u16,
        immunity: Option<(i32, i16)>,
    },
    /// `MessageID 132` — Play a legacy positional sound effect with optional style, volume, and pitch overrides.
    PlayLegacySound {
        position: [f32; 2],
        sound_index: u16,
        style: Option<i32>,
        volume_scale: Option<f32>,
        pitch_offset: Option<f32>,
    },
    /// `MessageID 133` — Request placing a food item onto a Plate (`TEFoodPlatter`).
    FoodPlatterTryPlacing {
        tile_x: i16,
        tile_y: i16,
        net_id: i16,
        prefix: u8,
        stack: i16,
    },
    /// `MessageID 134` — Sync a player's Terraria 1.4.5.0 luck modifiers.
    UpdatePlayerLuckFactors {
        player_id: u8,
        ladybug_luck_time_left: i32,
        torch_luck: f32,
        luck_potion: u8,
        has_garden_gnome_nearby: bool,
        broken_mirror_bad_luck: bool,
        equipment_based_luck_bonus: f32,
        coin_luck: f32,
        kite_luck_level: u8,
    },
    /// `MessageID 135` — Notify peers that a player is currently dead.
    DeadPlayer { player_id: u8 },
    /// `MessageID 136` — Sync the 6 cavern monster type IDs (`NPC.cavernMonsterType`).
    SyncCavernMonsterType { monster_types: [u16; 6] },
    /// `MessageID 137` — Request removing a specific buff from an NPC.
    RequestNpcBuffRemoval { npc_id: i16, buff_type: u16 },
    /// `MessageID 138` — Signal that the client finished syncing inventory changes on this tick.
    ClientSyncedInventory,
    /// `MessageID 139` — Designate whether a player counts as host for gameplay mechanics.
    SetCountsAsHostForGameplay { player_id: u8, counts_as_host: bool },
    /// `MessageID 140` — Sync miscellaneous world event values (such as credits roll remaining ticks).
    SetMiscEventValues { event_id: u8, value: i32 },
    /// `MessageID 141` — Trigger a "Lucy the Axe" contextual dialogue popup.
    RequestLucyPopup {
        source: u8,
        variation: u8,
        velocity: [f32; 2],
        position: [i32; 2],
    },
    /// `MessageID 142` — Sync a player's persistent Piggy Bank and Void Lens projectile trackers.
    SyncProjectileTrackers {
        player_id: u8,
        piggy_bank: Option<TrackedProjectileRef>,
        void_lens: Option<TrackedProjectileRef>,
    },
    /// `MessageID 143` — Request skipping the inter-wave countdown during Old One's Army.
    CrystalInvasionRequestedToSkipWaitTime,
    /// `MessageID 144` — Request broadcasting a quest completion visual effect.
    RequestQuestEffect,
    /// `MessageID 145` — Sync a dropped world item with Aether Shimmer transformation state.
    SyncItemsWithShimmer {
        item_id: i16,
        position: [f32; 2],
        velocity: [f32; 2],
        stack: i16,
        prefix: u8,
        no_delay: u8,
        net_id: i16,
        shimmered: bool,
        shimmer_time: f32,
    },
    /// `MessageID 146` — Sync Aether Shimmer transmutation (`action 0`: pos), coin luck (`action 1`: pos + amount), or splash (`action >= 2`).
    ShimmerActions {
        action: u8,
        position: Option<[f32; 2]>,
        amount: Option<i32>,
    },
    /// `MessageID 147` — Sync active equipment loadout (`0..=2`) and accessory visibility bitmask.
    SyncLoadout {
        player_id: u8,
        loadout_index: u8,
        accessory_visibility: u16,
    },
    /// `MessageID 148` — Sync a dropped world item with its enemy-pickup immunity timer (`time_left`).
    SyncItemCannotBeTakenByEnemies {
        item_id: i16,
        position: [f32; 2],
        velocity: [f32; 2],
        stack: i16,
        prefix: u8,
        no_delay: u8,
        net_id: i16,
        time_left: u8,
    },
    /// `MessageID 149` — Request placing an item into a Dead Cells Display Jar (Terraria 1.4.5.0).
    DeadCellsDisplayJarTryPlacing {
        tile_x: i16,
        tile_y: i16,
        net_id: i16,
        prefix: u8,
        stack: i16,
    },
    /// `MessageID 150` — Notify peers which player slot `player_id` is currently spectating (`-1` = none).
    SpectatePlayer {
        player_id: u8,
        spectated_player_id: i16,
    },
    /// `MessageID 151` — Notify clients that dropped item `item_id` has despawned (Terraria 1.4.5.0).
    SyncItemDespawn { item_id: i16 },
    /// `MessageID 152` — Broadcast a player's item-use sound cue in Terraria 1.4.5.0.
    ItemUseSound { player_id: u8 },
    /// `MessageID 153` — Broadcast periodic debuff damage tick applied to an NPC.
    NpcDebuffDamage { npc_id: u8, damage: i16 },
    /// `MessageID 154` — Empty keepalive / round-trip ping packet echoed by the server.
    Ping,
    /// `MessageID 155` — Sync dynamic slot capacity of a world chest.
    SyncChestSize { chest_id: i16, max_items: u16 },
    /// `MessageID 156` — Place an item on a Leashed Entity Anchor tile entity (Terraria 1.4.5.0).
    TeLeashedEntityAnchorPlaceItem {
        tile_x: i16,
        tile_y: i16,
        item_type: i16,
    },
    /// `MessageID 157` — Change a player's PvP team directly from the multiplayer UI (Terraria 1.4.5.0).
    TeamChangeFromUi { player_id: u8, team: u8 },
    /// `MessageID 158` — Signal that extra spawn sections finished loading for `player_id` (Terraria 1.4.5.0).
    ExtraSpawnSectionLoaded { player_id: u8 },
    /// `MessageID 159` — Client requests a specific `200x150` tile section `(section_x, section_y)`.
    RequestSection { section_x: i16, section_y: i16 },
    /// `MessageID 160` — Lightweight world-item position update in Terraria 1.4.5.0.
    ItemPosition { item_id: i16, position: [f32; 2] },
    /// `MessageID 161` — Host authentication / session token in Terraria 1.4.5.0.
    HostToken { token: String },
    /// Lossless raw catch-all frame covering Terraria 1.4.5.0's 7 genuinely no-op `MessageID`s.
    Raw { id: MessageId, payload: Vec<u8> },
}

impl TerrariaPacket {
    /// Returns the authentic Terraria 1.4.5.0 [`MessageId`] for this packet.
    pub const fn message_id(&self) -> MessageId {
        match self {
            Self::ConnectRequest { .. } => MessageId::ConnectRequest,
            Self::Disconnect { .. } => MessageId::Disconnect,
            Self::PlayerIndex { .. } => MessageId::PlayerIndex,
            Self::PlayerInfo { .. } => MessageId::PlayerInfo,
            Self::SyncEquipment { .. } => MessageId::SyncEquipment,
            Self::RequestWorldData => MessageId::RequestWorldData,
            Self::WorldData { .. } => MessageId::WorldData,
            Self::RequestTileData { .. } => MessageId::RequestTileData,
            Self::StatusText { .. } => MessageId::StatusText,
            Self::TileSection { .. } => MessageId::TileSection,
            Self::TileFrameSection { .. } => MessageId::TileFrameSection,
            Self::PlayerSpawn { .. } => MessageId::PlayerSpawn,
            Self::PlayerControls { .. } => MessageId::PlayerControls,
            Self::PlayerActive { .. } => MessageId::PlayerActive,
            Self::PlayerHp { .. } => MessageId::PlayerHp,
            Self::TileManipulation { .. } => MessageId::TileManipulation,
            Self::TimeSet { .. } => MessageId::TimeSet,
            Self::DoorUse { .. } => MessageId::DoorUse,
            Self::TileSquare { .. } => MessageId::TileSquare,
            Self::SyncItem { .. } => MessageId::SyncItem,
            Self::ItemOwner { .. } => MessageId::ItemOwner,
            Self::SyncNpc { .. } => MessageId::SyncNpc,
            Self::UnusedMeleeStrike { .. } => MessageId::UnusedMeleeStrike,
            Self::SyncProjectile { .. } => MessageId::SyncProjectile,
            Self::NpcStrike { .. } => MessageId::NpcStrike,
            Self::KillProjectile { .. } => MessageId::KillProjectile,
            Self::TogglePvp { .. } => MessageId::TogglePvp,
            Self::RequestChestOpen { .. } => MessageId::RequestChestOpen,
            Self::SyncChestItem { .. } => MessageId::SyncChestItem,
            Self::SyncPlayerChest { .. } => MessageId::SyncPlayerChest,
            Self::ChestUpdates { .. } => MessageId::ChestUpdates,
            Self::PlayerHeal { .. } => MessageId::PlayerHeal,
            Self::SyncPlayerZone { .. } => MessageId::SyncPlayerZone,
            Self::RequestPassword => MessageId::RequestPassword,
            Self::SendPassword { .. } => MessageId::SendPassword,
            Self::ReleaseItemOwnership { .. } => MessageId::ReleaseItemOwnership,
            Self::SyncTalkNpc { .. } => MessageId::SyncTalkNpc,
            Self::ItemRotationAndAnimation { .. } => MessageId::ItemRotationAndAnimation,
            Self::PlayerMana { .. } => MessageId::PlayerMana,
            Self::ManaEffect { .. } => MessageId::ManaEffect,
            Self::TeamChange { .. } => MessageId::TeamChange,
            Self::OpenSignRequest { .. } => MessageId::OpenSignRequest,
            Self::OpenSignResponse { .. } => MessageId::OpenSignResponse,
            Self::LiquidUpdate { .. } => MessageId::LiquidUpdate,
            Self::InitialSpawn => MessageId::InitialSpawn,
            Self::PlayerBuffs { .. } => MessageId::PlayerBuffs,
            Self::MiscDataSync { .. } => MessageId::MiscDataSync,
            Self::LockAndUnlock { .. } => MessageId::LockAndUnlock,
            Self::AddNpcBuff { .. } => MessageId::AddNpcBuff,
            Self::NpcBuffs { .. } => MessageId::NpcBuffs,
            Self::AddPlayerBuffPvP { .. } => MessageId::AddPlayerBuffPvP,
            Self::UniqueTownNpcInfoSyncRequest { .. } => MessageId::UniqueTownNpcInfoSyncRequest,
            Self::WorldBiomePercentages { .. } => MessageId::Unknown57,
            Self::InstrumentSound { .. } => MessageId::InstrumentSound,
            Self::HitSwitch { .. } => MessageId::HitSwitch,
            Self::NpcHomeUpdate { .. } => MessageId::Unknown60,
            Self::SpawnBossUseLicenseStartEvent { .. } => MessageId::SpawnBossUseLicenseStartEvent,
            Self::PlayerDodge { .. } => MessageId::Unknown62,
            Self::SyncTilePaintOrCoating { .. } => MessageId::SyncTilePaintOrCoating,
            Self::SyncWallPaintOrCoating { .. } => MessageId::SyncWallPaintOrCoating,
            Self::TeleportEntity { .. } => MessageId::TeleportEntity,
            Self::PlayerHealOther { .. } => MessageId::Unknown66,
            Self::ClientUuid { .. } => MessageId::ClientUuid,
            Self::ChestName { .. } => MessageId::ChestName,
            Self::BugCatching { .. } => MessageId::BugCatching,
            Self::BugReleasing { .. } => MessageId::BugReleasing,
            Self::TravelMerchantItems { .. } => MessageId::TravelMerchantItems,
            Self::RequestTeleportationByServer { .. } => MessageId::RequestTeleportationByServer,
            Self::AnglerQuest { .. } => MessageId::AnglerQuest,
            Self::AnglerQuestFinished => MessageId::AnglerQuestFinished,
            Self::QuestsCountSync { .. } => MessageId::QuestsCountSync,
            Self::TemporaryAnimation { .. } => MessageId::TemporaryAnimation,
            Self::InvasionProgressReport { .. } => MessageId::InvasionProgressReport,
            Self::PlaceObject { .. } => MessageId::PlaceObject,
            Self::SyncPlayerChestIndex { .. } => MessageId::SyncPlayerChestIndex,
            Self::CombatTextInt { .. } => MessageId::CombatTextInt,
            Self::NetModules { .. } => MessageId::NetModules,
            Self::PlayerStealth { .. } => MessageId::PlayerStealth,
            Self::QuickStackChests { .. } => MessageId::QuickStackChests,
            Self::TileEntitySharing { .. } => MessageId::TileEntitySharing,
            Self::TileEntityPlacement { .. } => MessageId::TileEntityPlacement,
            Self::ItemTweaker { .. } => MessageId::ItemTweaker,
            Self::ItemFrameTryPlacing { .. } => MessageId::ItemFrameTryPlacing,
            Self::InstancedItem { .. } => MessageId::InstancedItem,
            Self::SyncEmoteBubble { .. } => MessageId::SyncEmoteBubble,
            Self::SyncExtraValue { .. } => MessageId::SyncExtraValue,
            Self::SocialHandshake { .. } => MessageId::SocialHandshake,
            Self::DevCommands { .. } => MessageId::DevCommands,
            Self::MurderSomeoneElsesPortal { .. } => MessageId::MurderSomeoneElsesPortal,
            Self::TeleportPlayerThroughPortal { .. } => MessageId::TeleportPlayerThroughPortal,
            Self::AchievementMessageNpcKilled { .. } => MessageId::AchievementMessageNpcKilled,
            Self::AchievementMessageEventHappened { .. } => {
                MessageId::AchievementMessageEventHappened
            }
            Self::MinionRestTargetUpdate { .. } => MessageId::MinionRestTargetUpdate,
            Self::TeleportNpcThroughPortal { .. } => MessageId::TeleportNpcThroughPortal,
            Self::UpdateTowerShieldStrengths { .. } => MessageId::UpdateTowerShieldStrengths,
            Self::NebulaLevelupRequest { .. } => MessageId::NebulaLevelupRequest,
            Self::MoonlordHorror { .. } => MessageId::MoonlordHorror,
            Self::ShopOverride { .. } => MessageId::ShopOverride,
            Self::GemLockToggle { .. } => MessageId::GemLockToggle,
            Self::PoofOfSmoke { .. } => MessageId::PoofOfSmoke,
            Self::SmartTextMessage { .. } => MessageId::SmartTextMessage,
            Self::WiredCannonShot { .. } => MessageId::WiredCannonShot,
            Self::MassWireOperation { .. } => MessageId::MassWireOperation,
            Self::MassWireOperationPay { .. } => MessageId::MassWireOperationPay,
            Self::ToggleParty => MessageId::ToggleParty,
            Self::SpecialFx { .. } => MessageId::SpecialFx,
            Self::CrystalInvasionStart { .. } => MessageId::CrystalInvasionStart,
            Self::CrystalInvasionWipeAll => MessageId::CrystalInvasionWipeAllTheThingsss,
            Self::MinionAttackTargetUpdate { .. } => MessageId::MinionAttackTargetUpdate,
            Self::CrystalInvasionSendWaitTime { .. } => MessageId::CrystalInvasionSendWaitTime,
            Self::PlayerHurtV2 { .. } => MessageId::PlayerHurtV2,
            Self::PlayerDeathV2 { .. } => MessageId::PlayerDeathV2,
            Self::CombatTextString { .. } => MessageId::CombatTextString,
            Self::Emoji { .. } => MessageId::Emoji,
            Self::TeDisplayDollDataSync { .. } => MessageId::TeDisplayDollDataSync,
            Self::RequestTileEntityInteraction { .. } => MessageId::RequestTileEntityInteraction,
            Self::WeaponsRackTryPlacing { .. } => MessageId::WeaponsRackTryPlacing,
            Self::TeHatRackItemSync { .. } => MessageId::TeHatRackItemSync,
            Self::SyncTilePicking { .. } => MessageId::SyncTilePicking,
            Self::SyncRevengeMarker { .. } => MessageId::SyncRevengeMarker,
            Self::RemoveRevengeMarker { .. } => MessageId::RemoveRevengeMarker,
            Self::LandGolfBallInCup { .. } => MessageId::LandGolfBallInCup,
            Self::FinishedConnectingToServer => MessageId::FinishedConnectingToServer,
            Self::FishOutNpc { .. } => MessageId::FishOutNpc,
            Self::TamperWithNpc { .. } => MessageId::TamperWithNpc,
            Self::PlayLegacySound { .. } => MessageId::PlayLegacySound,
            Self::FoodPlatterTryPlacing { .. } => MessageId::FoodPlatterTryPlacing,
            Self::UpdatePlayerLuckFactors { .. } => MessageId::UpdatePlayerLuckFactors,
            Self::DeadPlayer { .. } => MessageId::DeadPlayer,
            Self::SyncCavernMonsterType { .. } => MessageId::SyncCavernMonsterType,
            Self::RequestNpcBuffRemoval { .. } => MessageId::RequestNpcBuffRemoval,
            Self::ClientSyncedInventory => MessageId::ClientSyncedInventory,
            Self::SetCountsAsHostForGameplay { .. } => MessageId::SetCountsAsHostForGameplay,
            Self::SetMiscEventValues { .. } => MessageId::SetMiscEventValues,
            Self::RequestLucyPopup { .. } => MessageId::RequestLucyPopup,
            Self::SyncProjectileTrackers { .. } => MessageId::SyncProjectileTrackers,
            Self::CrystalInvasionRequestedToSkipWaitTime => {
                MessageId::CrystalInvasionRequestedToSkipWaitTime
            }
            Self::RequestQuestEffect => MessageId::RequestQuestEffect,
            Self::SyncItemsWithShimmer { .. } => MessageId::SyncItemsWithShimmer,
            Self::ShimmerActions { .. } => MessageId::ShimmerActions,
            Self::SyncLoadout { .. } => MessageId::SyncLoadout,
            Self::SyncItemCannotBeTakenByEnemies { .. } => {
                MessageId::SyncItemCannotBeTakenByEnemies
            }
            Self::DeadCellsDisplayJarTryPlacing { .. } => MessageId::DeadCellsDisplayJarTryPlacing,
            Self::SpectatePlayer { .. } => MessageId::SpectatePlayer,
            Self::SyncItemDespawn { .. } => MessageId::SyncItemDespawn,
            Self::ItemUseSound { .. } => MessageId::ItemUseSound,
            Self::NpcDebuffDamage { .. } => MessageId::NpcDebuffDamage,
            Self::Ping => MessageId::Ping,
            Self::SyncChestSize { .. } => MessageId::SyncChestSize,
            Self::TeLeashedEntityAnchorPlaceItem { .. } => {
                MessageId::TeLeashedEntityAnchorPlaceItem
            }
            Self::TeamChangeFromUi { .. } => MessageId::TeamChangeFromUi,
            Self::ExtraSpawnSectionLoaded { .. } => MessageId::ExtraSpawnSectionLoaded,
            Self::RequestSection { .. } => MessageId::RequestSection,
            Self::ItemPosition { .. } => MessageId::ItemPosition,
            Self::HostToken { .. } => MessageId::HostToken,
            Self::Raw { id, .. } => *id,
        }
    }

    /// Constructs a canonical Terraria 1.4.5.0 `"Terraria315"` connect request packet.
    pub fn connect_1_4_5_0() -> Self {
        Self::ConnectRequest {
            version: TERRARIA_VERSION_STRING.to_string(),
        }
    }

    /// Constructs a client-to-server `NetModules (82)` `NetTextModule` `"Say"` chat packet.
    pub fn chat_client_say(text: &str) -> Self {
        let mut data = Vec::with_capacity(8 + text.len());
        write_7bit_string(&mut data, "Say");
        write_7bit_string(&mut data, text);
        Self::NetModules {
            module_id: NET_MODULE_TEXT,
            data,
        }
    }

    /// Constructs a server-to-client `NetModules (82)` `NetTextModule` broadcast chat packet.
    pub fn chat_server_broadcast(author_id: u8, text: NetworkText, color: [u8; 3]) -> Self {
        let mut data = Vec::with_capacity(16 + text.text.len());
        data.push(author_id);
        text.encode(&mut data);
        data.extend_from_slice(&color);
        Self::NetModules {
            module_id: NET_MODULE_TEXT,
            data,
        }
    }

    /// Encodes this packet into a length-prefixed Terraria TCP frame (`[u16 len][u8 id][payload]`).
    ///
    /// Frames exceeding `u16::MAX` bytes are rejected by [`Self::try_encode_frame`]; this method
    /// panics only if the caller constructs a frame larger than 65,535 bytes.
    pub fn encode_frame(&self) -> Vec<u8> {
        self.try_encode_frame()
            .expect("TerrariaPacket frame exceeds 65535-byte TCP frame limit")
    }

    /// Fallible variant of [`Self::encode_frame`] validating the `u16` frame size limit.
    pub fn try_encode_frame(&self) -> Result<Vec<u8>, ProtocolError> {
        let mut frame = Vec::with_capacity(64);
        frame.extend_from_slice(&[0u8, 0u8]); // placeholder for u16 total length
        frame.push(self.message_id().as_u8());
        self.encode_payload(&mut frame);

        let total_len = frame.len();
        if total_len > MAX_FRAME_LEN {
            return Err(ProtocolError::FrameTooLarge(total_len));
        }
        let len_bytes = (total_len as u16).to_le_bytes();
        frame[0] = len_bytes[0];
        frame[1] = len_bytes[1];
        Ok(frame)
    }

    /// Decodes a single length-prefixed Terraria TCP frame from `buf`.
    ///
    /// Returns `Ok((packet, consumed_bytes))` on success, `Err(ProtocolError::Incomplete { .. })`
    /// if more bytes are needed from the TCP stream, or a specific [`ProtocolError`] on malformed data.
    pub fn decode_frame(buf: &[u8]) -> Result<(Self, usize), ProtocolError> {
        if buf.len() < 2 {
            return Err(ProtocolError::Incomplete { needed: Some(2) });
        }
        let frame_len = u16::from_le_bytes([buf[0], buf[1]]);
        if (frame_len as usize) < MIN_FRAME_LEN {
            return Err(ProtocolError::InvalidFrameLength(frame_len));
        }
        let frame_len_usize = usize::from(frame_len);
        if buf.len() < frame_len_usize {
            return Err(ProtocolError::Incomplete {
                needed: Some(frame_len_usize),
            });
        }

        let raw_id = buf[2];
        let msg_id = MessageId::from_u8(raw_id).ok_or(ProtocolError::UnknownMessageId(raw_id))?;
        let payload = &buf[3..frame_len_usize];
        let mut cursor = Cursor::new(payload);
        let packet = Self::decode_payload(msg_id, &mut cursor)?;
        let consumed_payload = cursor.position() as usize;
        if consumed_payload < payload.len() {
            return Err(ProtocolError::TrailingBytes(
                payload.len() - consumed_payload,
            ));
        }
        Ok((packet, frame_len_usize))
    }

    fn encode_payload(&self, out: &mut Vec<u8>) {
        match self {
            Self::ConnectRequest { version } => {
                write_7bit_string(out, version);
            }
            Self::Disconnect { reason } => {
                reason.encode(out);
            }
            Self::PlayerIndex {
                player_id,
                server_wants_to_run_check_bytes,
            } => {
                out.push(*player_id);
                out.push(u8::from(*server_wants_to_run_check_bytes));
            }
            Self::PlayerInfo {
                player_id,
                skin_variant,
                voice_variant,
                voice_pitch_offset,
                hair,
                name,
                hair_dye,
                hide_visuals,
                hide_visuals2,
                hide_misc,
                hair_color,
                skin_color,
                eye_color,
                shirt_color,
                under_shirt_color,
                pants_color,
                shoe_color,
                difficulty_flags,
                torch_flags,
                extra_flags,
            } => {
                out.push(*player_id);
                out.push(*skin_variant);
                out.push(*voice_variant);
                let _ = out.write_f32::<LittleEndian>(*voice_pitch_offset);
                out.push(*hair);
                write_7bit_string(out, name);
                out.push(*hair_dye);
                out.push(*hide_visuals);
                out.push(*hide_visuals2);
                out.push(*hide_misc);
                out.extend_from_slice(hair_color);
                out.extend_from_slice(skin_color);
                out.extend_from_slice(eye_color);
                out.extend_from_slice(shirt_color);
                out.extend_from_slice(under_shirt_color);
                out.extend_from_slice(pants_color);
                out.extend_from_slice(shoe_color);
                out.push(*difficulty_flags);
                out.push(*torch_flags);
                out.push(*extra_flags);
            }
            Self::SyncEquipment {
                player_id,
                slot,
                stack,
                prefix,
                net_id,
                flags,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*slot);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(*flags);
            }
            Self::RequestWorldData => {}
            Self::WorldData {
                time,
                day_and_moon_info,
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
                world_unique_id,
                world_generator_version,
                moon_type,
                tree_bg,
                corrupt_bg,
                jungle_bg,
                snow_bg,
                hallow_bg,
                crimson_bg,
                desert_bg,
                ocean_bg,
                mushroom_bg,
                underworld_bg,
                ice_back_style,
                jungle_back_style,
                hell_back_style,
                wind_speed_target,
                cloud_count,
                tree_x,
                tree_style,
                cave_back_x,
                cave_back_style,
                tree_tops,
                rain_intensity,
                world_flags,
                sundial_cooldown,
                moondial_cooldown,
                ore_tiers,
                invasion_type,
                lobby_id,
                sandstorm_severity,
                extra_spawn_points,
            } => {
                let _ = out.write_i32::<LittleEndian>(*time);
                out.push(*day_and_moon_info);
                out.push(*moon_phase);
                let _ = out.write_i16::<LittleEndian>(*max_tiles_x);
                let _ = out.write_i16::<LittleEndian>(*max_tiles_y);
                let _ = out.write_i16::<LittleEndian>(*spawn_x);
                let _ = out.write_i16::<LittleEndian>(*spawn_y);
                let _ = out.write_i16::<LittleEndian>(*world_surface);
                let _ = out.write_i16::<LittleEndian>(*rock_layer);
                let _ = out.write_i32::<LittleEndian>(*world_id);
                write_7bit_string(out, world_name);
                out.push(*game_mode);
                out.extend_from_slice(world_unique_id);
                let _ = out.write_u64::<LittleEndian>(*world_generator_version);
                out.push(*moon_type);
                out.extend_from_slice(tree_bg);
                out.push(*corrupt_bg);
                out.push(*jungle_bg);
                out.push(*snow_bg);
                out.push(*hallow_bg);
                out.push(*crimson_bg);
                out.push(*desert_bg);
                out.push(*ocean_bg);
                out.push(*mushroom_bg);
                out.push(*underworld_bg);
                out.push(*ice_back_style);
                out.push(*jungle_back_style);
                out.push(*hell_back_style);
                let _ = out.write_f32::<LittleEndian>(*wind_speed_target);
                out.push(*cloud_count);
                for &x in tree_x {
                    let _ = out.write_i32::<LittleEndian>(x);
                }
                out.extend_from_slice(tree_style);
                for &x in cave_back_x {
                    let _ = out.write_i32::<LittleEndian>(x);
                }
                out.extend_from_slice(cave_back_style);
                out.extend_from_slice(tree_tops);
                let _ = out.write_f32::<LittleEndian>(*rain_intensity);
                out.extend_from_slice(world_flags);
                out.push(*sundial_cooldown);
                out.push(*moondial_cooldown);
                for &tier in ore_tiers {
                    let _ = out.write_i16::<LittleEndian>(tier);
                }
                let _ = out.write_i8(*invasion_type);
                let _ = out.write_u64::<LittleEndian>(*lobby_id);
                let _ = out.write_f32::<LittleEndian>(*sandstorm_severity);
                let extra_count = extra_spawn_points.len().min(u8::MAX as usize);
                out.push(extra_count as u8);
                for &(ex, ey) in &extra_spawn_points[..extra_count] {
                    let _ = out.write_i16::<LittleEndian>(ex);
                    let _ = out.write_i16::<LittleEndian>(ey);
                }
            }
            Self::RequestTileData {
                spawn_x,
                spawn_y,
                team,
            } => {
                let _ = out.write_i32::<LittleEndian>(*spawn_x);
                let _ = out.write_i32::<LittleEndian>(*spawn_y);
                out.push(*team);
            }
            Self::StatusText {
                status_max,
                text,
                flags,
            } => {
                let _ = out.write_i32::<LittleEndian>(*status_max);
                text.encode(out);
                out.push(*flags);
            }
            Self::TileSection { data } => {
                out.extend_from_slice(data);
            }
            Self::TileFrameSection {
                start_x,
                start_y,
                end_x,
                end_y,
            } => {
                let _ = out.write_i16::<LittleEndian>(*start_x);
                let _ = out.write_i16::<LittleEndian>(*start_y);
                let _ = out.write_i16::<LittleEndian>(*end_x);
                let _ = out.write_i16::<LittleEndian>(*end_y);
            }
            Self::PlayerSpawn {
                player_id,
                spawn_x,
                spawn_y,
                respawn_timer,
                number_of_deaths_pve,
                number_of_deaths_pvp,
                team,
                context,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*spawn_x);
                let _ = out.write_i16::<LittleEndian>(*spawn_y);
                let _ = out.write_i32::<LittleEndian>(*respawn_timer);
                let _ = out.write_i16::<LittleEndian>(*number_of_deaths_pve);
                let _ = out.write_i16::<LittleEndian>(*number_of_deaths_pvp);
                out.push(*team);
                out.push(*context);
            }
            Self::PlayerControls {
                player_id,
                control_flags,
                pulley_flags,
                misc_flags,
                sleeping_flags,
                selected_item,
                position,
                velocity,
                mount_type,
                potion_of_return,
                net_camera_target,
            } => {
                let mut p_flags = *pulley_flags & !(0x04 | 0x80);
                if velocity.is_some() {
                    p_flags |= 0x04;
                }
                if mount_type.is_some() {
                    p_flags |= 0x80;
                }
                let mut m_flags = *misc_flags & !0x40;
                if potion_of_return.is_some() {
                    m_flags |= 0x40;
                }
                let mut s_flags = *sleeping_flags & !0x20;
                if net_camera_target.is_some() {
                    s_flags |= 0x20;
                }
                out.push(*player_id);
                out.push(*control_flags);
                out.push(p_flags);
                out.push(m_flags);
                out.push(s_flags);
                out.push(*selected_item);
                write_vec2(out, *position);
                if let Some(vel) = velocity {
                    write_vec2(out, *vel);
                }
                if let Some(mount) = mount_type {
                    let _ = out.write_u16::<LittleEndian>(*mount);
                }
                if let Some((orig, home)) = potion_of_return {
                    write_vec2(out, *orig);
                    write_vec2(out, *home);
                }
                if let Some(cam) = net_camera_target {
                    write_vec2(out, *cam);
                }
            }
            Self::PlayerActive { player_id, active } => {
                out.push(*player_id);
                out.push(u8::from(*active));
            }
            Self::PlayerHp {
                player_id,
                stat_life,
                stat_life_max,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*stat_life);
                let _ = out.write_i16::<LittleEndian>(*stat_life_max);
            }
            Self::TileManipulation {
                action,
                tile_x,
                tile_y,
                flags1,
                flags2,
            } => {
                out.push(*action);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*flags1);
                out.push(*flags2);
            }
            Self::TimeSet {
                day_time,
                time,
                sun_mod_y,
                moon_mod_y,
            } => {
                out.push(u8::from(*day_time));
                let _ = out.write_i32::<LittleEndian>(*time);
                let _ = out.write_i16::<LittleEndian>(*sun_mod_y);
                let _ = out.write_i16::<LittleEndian>(*moon_mod_y);
            }
            Self::DoorUse {
                change_type,
                tile_x,
                tile_y,
                direction,
            } => {
                out.push(*change_type);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*direction);
            }
            Self::TileSquare {
                tile_x,
                tile_y,
                width,
                height,
                change_type,
                tile_data,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*width);
                out.push(*height);
                out.push(*change_type);
                out.extend_from_slice(tile_data);
            }
            Self::SyncItem {
                item_id,
                position,
                velocity,
                stack,
                prefix,
                no_delay,
                net_id,
            } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
                write_vec2(out, *position);
                write_vec2(out, *velocity);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                out.push(*no_delay);
                let _ = out.write_i16::<LittleEndian>(*net_id);
            }
            Self::ItemOwner {
                item_id,
                owner,
                position,
            } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
                out.push(*owner);
                write_vec2(out, *position);
            }
            Self::SyncNpc {
                npc_id,
                position,
                velocity,
                target,
                flags1,
                flags2,
                ai,
                net_id,
                player_count,
                strength_multiplier,
                life,
                release_owner,
            } => {
                let mut f1 = *flags1 & !0xBC; // clear bits 2..=5 (AI) and bit 7 (lifeMax)
                for (i, slot) in ai.iter().enumerate() {
                    if slot.is_some() {
                        f1 |= 1 << (2 + i);
                    }
                }
                if life.is_none() {
                    f1 |= 0x80;
                }
                let mut f2 = *flags2 & !(0x01 | 0x04);
                if player_count.is_some() {
                    f2 |= 0x01;
                }
                if strength_multiplier.is_some() {
                    f2 |= 0x04;
                }

                let _ = out.write_i16::<LittleEndian>(*npc_id);
                write_vec2(out, *position);
                write_vec2(out, *velocity);
                let _ = out.write_u16::<LittleEndian>(*target);
                out.push(f1);
                out.push(f2);
                for slot in ai.iter().flatten() {
                    let _ = out.write_f32::<LittleEndian>(*slot);
                }
                let _ = out.write_i16::<LittleEndian>(*net_id);
                if let Some(players) = player_count {
                    out.push(*players);
                }
                if let Some(mult) = strength_multiplier {
                    let _ = out.write_f32::<LittleEndian>(*mult);
                }
                if let Some(hp) = life {
                    if let Ok(hp_i8) = i8::try_from(*hp) {
                        out.push(1);
                        let _ = out.write_i8(hp_i8);
                    } else if let Ok(hp_i16) = i16::try_from(*hp) {
                        out.push(2);
                        let _ = out.write_i16::<LittleEndian>(hp_i16);
                    } else {
                        out.push(4);
                        let _ = out.write_i32::<LittleEndian>(*hp);
                    }
                }
                if let Some(owner) = release_owner {
                    out.push(*owner);
                }
            }
            Self::UnusedMeleeStrike { npc_id, player_id } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                out.push(*player_id);
            }
            Self::SyncProjectile {
                identity,
                position,
                velocity,
                owner,
                proj_type,
                ai,
                banner_id,
                damage,
                knockback,
                original_damage,
                uuid,
            } => {
                let f2 = u8::from(ai[2].is_some());
                let mut f1 = 0u8;
                if ai[0].is_some() {
                    f1 |= 1 << 0;
                }
                if ai[1].is_some() {
                    f1 |= 1 << 1;
                }
                if f2 != 0 {
                    f1 |= 1 << 2;
                }
                if banner_id.is_some() {
                    f1 |= 1 << 3;
                }
                if damage.is_some() {
                    f1 |= 1 << 4;
                }
                if knockback.is_some() {
                    f1 |= 1 << 5;
                }
                if original_damage.is_some() {
                    f1 |= 1 << 6;
                }
                if uuid.is_some() {
                    f1 |= 1 << 7;
                }

                let _ = out.write_i16::<LittleEndian>(*identity);
                write_vec2(out, *position);
                write_vec2(out, *velocity);
                out.push(*owner);
                let _ = out.write_i16::<LittleEndian>(*proj_type);
                out.push(f1);
                if f2 != 0 {
                    out.push(f2);
                }
                if let Some(v) = ai[0] {
                    let _ = out.write_f32::<LittleEndian>(v);
                }
                if let Some(v) = ai[1] {
                    let _ = out.write_f32::<LittleEndian>(v);
                }
                if let Some(v) = banner_id {
                    let _ = out.write_u16::<LittleEndian>(*v);
                }
                if let Some(v) = damage {
                    let _ = out.write_i16::<LittleEndian>(*v);
                }
                if let Some(v) = knockback {
                    let _ = out.write_f32::<LittleEndian>(*v);
                }
                if let Some(v) = original_damage {
                    let _ = out.write_i16::<LittleEndian>(*v);
                }
                if let Some(v) = uuid {
                    let _ = out.write_i16::<LittleEndian>(*v);
                }
                if let Some(v) = ai[2] {
                    let _ = out.write_f32::<LittleEndian>(v);
                }
            }
            Self::NpcStrike {
                npc_id,
                damage,
                knockback,
                hit_direction,
                crit,
            } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                let _ = out.write_i16::<LittleEndian>(*damage);
                let _ = out.write_f32::<LittleEndian>(*knockback);
                out.push(*hit_direction);
                out.push(u8::from(*crit));
            }
            Self::KillProjectile { identity, owner } => {
                let _ = out.write_i16::<LittleEndian>(*identity);
                out.push(*owner);
            }
            Self::TogglePvp { player_id, pvp } => {
                out.push(*player_id);
                out.push(u8::from(*pvp));
            }
            Self::RequestChestOpen { tile_x, tile_y } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
            }
            Self::SyncChestItem {
                chest_id,
                slot,
                stack,
                prefix,
                net_id,
            } => {
                let _ = out.write_i16::<LittleEndian>(*chest_id);
                out.push(*slot);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                let _ = out.write_i16::<LittleEndian>(*net_id);
            }
            Self::SyncPlayerChest {
                chest_id,
                chest_x,
                chest_y,
                name,
            } => {
                let _ = out.write_i16::<LittleEndian>(*chest_id);
                let _ = out.write_i16::<LittleEndian>(*chest_x);
                let _ = out.write_i16::<LittleEndian>(*chest_y);
                match name {
                    None => out.push(0),
                    Some(s) if s.is_empty() => out.push(255),
                    Some(s) => {
                        let name_len = s.chars().count().clamp(1, 20) as u8;
                        out.push(name_len);
                        write_7bit_string(out, s);
                    }
                }
            }
            Self::RequestPassword => {}
            Self::SendPassword { password } => {
                write_7bit_string(out, password);
            }
            Self::ReleaseItemOwnership { item_id } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
            }
            Self::ChestUpdates {
                action,
                tile_x,
                tile_y,
                style,
                chest_id,
            } => {
                out.push(*action);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*style);
                let _ = out.write_i16::<LittleEndian>(*chest_id);
            }
            Self::PlayerHeal {
                player_id,
                heal_amount,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*heal_amount);
            }
            Self::SyncPlayerZone {
                player_id,
                zone_flags,
            } => {
                out.push(*player_id);
                out.extend_from_slice(zone_flags);
            }
            Self::SyncTalkNpc {
                player_id,
                npc_index,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*npc_index);
            }
            Self::ItemRotationAndAnimation {
                player_id,
                item_rotation,
                item_animation,
            } => {
                out.push(*player_id);
                let _ = out.write_f32::<LittleEndian>(*item_rotation);
                let _ = out.write_i16::<LittleEndian>(*item_animation);
            }
            Self::PlayerMana {
                player_id,
                stat_mana,
                stat_mana_max,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*stat_mana);
                let _ = out.write_i16::<LittleEndian>(*stat_mana_max);
            }
            Self::ManaEffect {
                player_id,
                mana_amount,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*mana_amount);
            }
            Self::TeamChange { player_id, team } => {
                out.push(*player_id);
                out.push(*team);
            }
            Self::OpenSignRequest { tile_x, tile_y } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
            }
            Self::OpenSignResponse {
                sign_id,
                tile_x,
                tile_y,
                text,
                player_id,
                sign_flags,
            } => {
                let _ = out.write_i16::<LittleEndian>(*sign_id);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                write_7bit_string(out, text);
                out.push(*player_id);
                out.push(*sign_flags);
            }
            Self::LiquidUpdate {
                tile_x,
                tile_y,
                liquid_amount,
                liquid_type,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*liquid_amount);
                out.push(*liquid_type);
            }
            Self::InitialSpawn => {}
            Self::PlayerBuffs { player_id, buffs } => {
                out.push(*player_id);
                for &buff in buffs {
                    if buff != 0 {
                        let _ = out.write_u16::<LittleEndian>(buff);
                    }
                }
                let _ = out.write_u16::<LittleEndian>(0);
            }
            Self::MiscDataSync {
                player_id,
                misc_type,
            } => {
                out.push(*player_id);
                out.push(*misc_type);
            }
            Self::LockAndUnlock {
                lock_type,
                tile_x,
                tile_y,
            } => {
                out.push(*lock_type);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
            }
            Self::AddNpcBuff {
                npc_id,
                buff_type,
                time_ticks,
            } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                let _ = out.write_u16::<LittleEndian>(*buff_type);
                let _ = out.write_i16::<LittleEndian>(*time_ticks);
            }
            Self::NpcBuffs { npc_id, buffs } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                for &(buff_type, time_ticks) in buffs {
                    if buff_type != 0 && time_ticks != 0 {
                        let _ = out.write_u16::<LittleEndian>(buff_type);
                        let _ = out.write_u16::<LittleEndian>(time_ticks);
                    }
                }
                let _ = out.write_u16::<LittleEndian>(0);
            }
            Self::AddPlayerBuffPvP {
                player_id,
                buff_type,
                time_ticks,
            } => {
                out.push(*player_id);
                let _ = out.write_u16::<LittleEndian>(*buff_type);
                let _ = out.write_i32::<LittleEndian>(*time_ticks);
            }
            Self::UniqueTownNpcInfoSyncRequest { npc_id, info } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                if let Some((name, variation_index)) = info {
                    write_7bit_string(out, name);
                    let _ = out.write_i32::<LittleEndian>(*variation_index);
                }
            }
            Self::WorldBiomePercentages { good, evil, blood } => {
                out.push(*good);
                out.push(*evil);
                out.push(*blood);
            }
            Self::InstrumentSound { player_id, note } => {
                out.push(*player_id);
                let _ = out.write_f32::<LittleEndian>(*note);
            }
            Self::HitSwitch { tile_x, tile_y } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
            }
            Self::NpcHomeUpdate {
                npc_id,
                home_x,
                home_y,
                homeless,
            } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                let _ = out.write_i16::<LittleEndian>(*home_x);
                let _ = out.write_i16::<LittleEndian>(*home_y);
                out.push(*homeless);
            }
            Self::SpawnBossUseLicenseStartEvent {
                player_id,
                event_or_boss_type,
            } => {
                let _ = out.write_i16::<LittleEndian>(*player_id);
                let _ = out.write_i16::<LittleEndian>(*event_or_boss_type);
            }
            Self::PlayerDodge {
                player_id,
                dodge_type,
            } => {
                out.push(*player_id);
                out.push(*dodge_type);
            }
            Self::SyncTilePaintOrCoating {
                tile_x,
                tile_y,
                color,
                coat_type,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*color);
                out.push(*coat_type);
            }
            Self::SyncWallPaintOrCoating {
                tile_x,
                tile_y,
                color,
                coat_type,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*color);
                out.push(*coat_type);
            }
            Self::TeleportEntity {
                flags,
                target_id,
                position,
                style,
                extra_info,
            } => {
                let mut f = *flags & !0x08;
                if extra_info.is_some() {
                    f |= 0x08;
                }
                out.push(f);
                let _ = out.write_i16::<LittleEndian>(*target_id);
                write_vec2(out, *position);
                out.push(*style);
                if let Some(extra) = extra_info {
                    let _ = out.write_i32::<LittleEndian>(*extra);
                }
            }
            Self::PlayerHealOther {
                player_id,
                heal_amount,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*heal_amount);
            }
            Self::ClientUuid { uuid } => {
                write_7bit_string(out, uuid);
            }
            Self::ChestName {
                chest_id,
                tile_x,
                tile_y,
                name,
            } => {
                let _ = out.write_i16::<LittleEndian>(*chest_id);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                write_7bit_string(out, name);
            }
            Self::BugCatching { npc_id, player_id } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                out.push(*player_id);
            }
            Self::BugReleasing {
                x,
                y,
                npc_type,
                style,
            } => {
                let _ = out.write_i32::<LittleEndian>(*x);
                let _ = out.write_i32::<LittleEndian>(*y);
                let _ = out.write_i16::<LittleEndian>(*npc_type);
                out.push(*style);
            }
            Self::TravelMerchantItems { items } => {
                for &item_id in items {
                    let _ = out.write_i16::<LittleEndian>(item_id);
                }
            }
            Self::RequestTeleportationByServer { teleport_type } => {
                out.push(*teleport_type);
            }
            Self::AnglerQuest {
                quest_index,
                completed,
            } => {
                out.push(*quest_index);
                out.push(u8::from(*completed));
            }
            Self::AnglerQuestFinished => {}
            Self::QuestsCountSync {
                player_id,
                angler_quests_finished,
                golfer_score_accumulated,
            } => {
                out.push(*player_id);
                let _ = out.write_i32::<LittleEndian>(*angler_quests_finished);
                let _ = out.write_i32::<LittleEndian>(*golfer_score_accumulated);
            }
            Self::TemporaryAnimation {
                animation_type,
                tile_type,
                tile_x,
                tile_y,
            } => {
                let _ = out.write_i16::<LittleEndian>(*animation_type);
                let _ = out.write_u16::<LittleEndian>(*tile_type);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
            }
            Self::InvasionProgressReport {
                progress,
                max_progress,
                icon,
                wave,
            } => {
                let _ = out.write_i32::<LittleEndian>(*progress);
                let _ = out.write_i32::<LittleEndian>(*max_progress);
                let _ = out.write_i8(*icon);
                let _ = out.write_i8(*wave);
            }
            Self::PlaceObject {
                tile_x,
                tile_y,
                tile_type,
                style,
                alternate,
                random,
                direction,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*tile_type);
                let _ = out.write_i16::<LittleEndian>(*style);
                out.push(*alternate);
                let _ = out.write_i8(*random);
                out.push(u8::from(*direction));
            }
            Self::SyncPlayerChestIndex {
                player_id,
                chest_id,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*chest_id);
            }
            Self::NetModules { module_id, data } => {
                let _ = out.write_u16::<LittleEndian>(*module_id);
                out.extend_from_slice(data);
            }
            Self::PlayerStealth { player_id, stealth } => {
                out.push(*player_id);
                let _ = out.write_f32::<LittleEndian>(*stealth);
            }
            Self::QuickStackChests { payload } => match payload {
                QuickStackChestsPayload::ClientSlots { slots, smart_stack } => {
                    let _ = out.write_i32::<LittleEndian>(slots.len() as i32);
                    for &slot in slots {
                        let _ = out.write_i16::<LittleEndian>(slot);
                    }
                    out.push(u8::from(*smart_stack));
                }
                QuickStackChestsPayload::BlockedChests { chest_ids } => {
                    let _ = out.write_i32::<LittleEndian>(chest_ids.len() as i32);
                    for &chest_id in chest_ids {
                        let _ = out.write_u16::<LittleEndian>(chest_id);
                    }
                }
            },
            Self::TileEntitySharing {
                tile_entity_id,
                entity,
            } => {
                let _ = out.write_i32::<LittleEndian>(*tile_entity_id);
                match entity {
                    None => out.push(0),
                    Some(te) => {
                        out.push(1);
                        out.push(te.entity_type);
                        let _ = out.write_i16::<LittleEndian>(te.tile_x);
                        let _ = out.write_i16::<LittleEndian>(te.tile_y);
                        out.extend_from_slice(&te.extra_data);
                    }
                }
            }
            Self::TileEntityPlacement {
                tile_x,
                tile_y,
                tile_entity_type,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*tile_entity_type);
            }
            Self::ItemTweaker {
                item_id,
                color,
                damage,
                knockback,
                use_animation,
                use_time,
                shoot,
                shoot_speed,
                width,
                height,
                scale,
                ammo,
                use_ammo,
                not_ammo,
            } => {
                let mut f2 = 0u8;
                if width.is_some() {
                    f2 |= 1 << 0;
                }
                if height.is_some() {
                    f2 |= 1 << 1;
                }
                if scale.is_some() {
                    f2 |= 1 << 2;
                }
                if ammo.is_some() {
                    f2 |= 1 << 3;
                }
                if use_ammo.is_some() {
                    f2 |= 1 << 4;
                }
                if not_ammo.is_some() {
                    f2 |= 1 << 5;
                }
                let mut f1 = 0u8;
                if color.is_some() {
                    f1 |= 1 << 0;
                }
                if damage.is_some() {
                    f1 |= 1 << 1;
                }
                if knockback.is_some() {
                    f1 |= 1 << 2;
                }
                if use_animation.is_some() {
                    f1 |= 1 << 3;
                }
                if use_time.is_some() {
                    f1 |= 1 << 4;
                }
                if shoot.is_some() {
                    f1 |= 1 << 5;
                }
                if shoot_speed.is_some() {
                    f1 |= 1 << 6;
                }
                if f2 != 0 {
                    f1 |= 1 << 7;
                }

                let _ = out.write_i16::<LittleEndian>(*item_id);
                out.push(f1);
                if let Some(v) = color {
                    let _ = out.write_u32::<LittleEndian>(*v);
                }
                if let Some(v) = damage {
                    let _ = out.write_u16::<LittleEndian>(*v);
                }
                if let Some(v) = knockback {
                    let _ = out.write_f32::<LittleEndian>(*v);
                }
                if let Some(v) = use_animation {
                    let _ = out.write_u16::<LittleEndian>(*v);
                }
                if let Some(v) = use_time {
                    let _ = out.write_u16::<LittleEndian>(*v);
                }
                if let Some(v) = shoot {
                    let _ = out.write_i16::<LittleEndian>(*v);
                }
                if let Some(v) = shoot_speed {
                    let _ = out.write_f32::<LittleEndian>(*v);
                }
                if f2 != 0 {
                    out.push(f2);
                    if let Some(v) = width {
                        let _ = out.write_i16::<LittleEndian>(*v);
                    }
                    if let Some(v) = height {
                        let _ = out.write_i16::<LittleEndian>(*v);
                    }
                    if let Some(v) = scale {
                        let _ = out.write_f32::<LittleEndian>(*v);
                    }
                    if let Some(v) = ammo {
                        let _ = out.write_i16::<LittleEndian>(*v);
                    }
                    if let Some(v) = use_ammo {
                        let _ = out.write_i16::<LittleEndian>(*v);
                    }
                    if let Some(v) = not_ammo {
                        out.push(u8::from(*v));
                    }
                }
            }
            Self::ItemFrameTryPlacing {
                tile_x,
                tile_y,
                net_id,
                prefix,
                stack,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(*prefix);
                let _ = out.write_i16::<LittleEndian>(*stack);
            }
            Self::InstancedItem {
                item_id,
                position,
                velocity,
                stack,
                prefix,
                no_delay,
                net_id,
            } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
                write_vec2(out, *position);
                write_vec2(out, *velocity);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                out.push(*no_delay);
                let _ = out.write_i16::<LittleEndian>(*net_id);
            }
            Self::SyncEmoteBubble {
                emote_id,
                anchor_type,
                details,
            } => {
                let _ = out.write_i32::<LittleEndian>(*emote_id);
                out.push(*anchor_type);
                if *anchor_type != 255 {
                    if let Some(d) = details {
                        let _ = out.write_u16::<LittleEndian>(d.entity_id);
                        let _ = out.write_u16::<LittleEndian>(d.lifetime_ticks);
                        out.push(d.emote);
                        if let Some(metadata) = d.metadata {
                            let _ = out.write_i16::<LittleEndian>(metadata);
                        }
                    }
                }
            }
            Self::SyncExtraValue {
                npc_index,
                extra_value,
                position,
            } => {
                let _ = out.write_i16::<LittleEndian>(*npc_index);
                let _ = out.write_i32::<LittleEndian>(*extra_value);
                write_vec2(out, *position);
            }
            Self::SocialHandshake { data } => {
                out.extend_from_slice(data);
            }
            Self::DevCommands {
                command,
                arg1,
                arg2,
                arg3,
            } => {
                write_7bit_string(out, command);
                let _ = out.write_i32::<LittleEndian>(*arg1);
                let _ = out.write_f32::<LittleEndian>(*arg2);
                let _ = out.write_f32::<LittleEndian>(*arg3);
            }
            Self::MurderSomeoneElsesPortal {
                portal_owner,
                portal_color_index,
            } => {
                let _ = out.write_u16::<LittleEndian>(*portal_owner);
                out.push(*portal_color_index);
            }
            Self::TeleportPlayerThroughPortal {
                player_id,
                portal_color_index,
                new_position,
                velocity,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*portal_color_index);
                write_vec2(out, *new_position);
                write_vec2(out, *velocity);
            }
            Self::AchievementMessageNpcKilled { npc_net_id } => {
                let _ = out.write_i16::<LittleEndian>(*npc_net_id);
            }
            Self::AchievementMessageEventHappened { event_id } => {
                let _ = out.write_i16::<LittleEndian>(*event_id);
            }
            Self::MinionRestTargetUpdate {
                player_id,
                target_position,
            } => {
                out.push(*player_id);
                write_vec2(out, *target_position);
            }
            Self::TeleportNpcThroughPortal {
                npc_id,
                portal_color_index,
                new_position,
                velocity,
            } => {
                let _ = out.write_u16::<LittleEndian>(*npc_id);
                let _ = out.write_i16::<LittleEndian>(*portal_color_index);
                write_vec2(out, *new_position);
                write_vec2(out, *velocity);
            }
            Self::UpdateTowerShieldStrengths {
                solar_shield,
                vortex_shield,
                nebula_shield,
                stardust_shield,
            } => {
                let _ = out.write_u16::<LittleEndian>(*solar_shield);
                let _ = out.write_u16::<LittleEndian>(*vortex_shield);
                let _ = out.write_u16::<LittleEndian>(*nebula_shield);
                let _ = out.write_u16::<LittleEndian>(*stardust_shield);
            }
            Self::NebulaLevelupRequest {
                player_id,
                levelup_type,
                origin,
            } => {
                out.push(*player_id);
                let _ = out.write_u16::<LittleEndian>(*levelup_type);
                write_vec2(out, *origin);
            }
            Self::MoonlordHorror {
                max_moonlord_countdown,
                moonlord_countdown,
            } => {
                let _ = out.write_i32::<LittleEndian>(*max_moonlord_countdown);
                let _ = out.write_i32::<LittleEndian>(*moonlord_countdown);
            }
            Self::ShopOverride {
                slot,
                item_type,
                stack,
                prefix,
                value,
                flags,
            } => {
                out.push(*slot);
                let _ = out.write_i16::<LittleEndian>(*item_type);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                let _ = out.write_i32::<LittleEndian>(*value);
                out.push(*flags);
            }
            Self::GemLockToggle { tile_x, tile_y, on } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(u8::from(*on));
            }
            Self::PoofOfSmoke { packed_position } => {
                let _ = out.write_u32::<LittleEndian>(*packed_position);
            }
            Self::SmartTextMessage {
                color,
                text,
                message_length_limit,
            } => {
                out.extend_from_slice(color);
                text.encode(out);
                let _ = out.write_i16::<LittleEndian>(*message_length_limit);
            }
            Self::WiredCannonShot {
                damage,
                knockback,
                tile_x,
                tile_y,
                angle,
                ammo,
                player_id,
            } => {
                let _ = out.write_i16::<LittleEndian>(*damage);
                let _ = out.write_f32::<LittleEndian>(*knockback);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*angle);
                let _ = out.write_i16::<LittleEndian>(*ammo);
                out.push(*player_id);
            }
            Self::MassWireOperation {
                start_x,
                start_y,
                end_x,
                end_y,
                tool_mode,
            } => {
                let _ = out.write_i16::<LittleEndian>(*start_x);
                let _ = out.write_i16::<LittleEndian>(*start_y);
                let _ = out.write_i16::<LittleEndian>(*end_x);
                let _ = out.write_i16::<LittleEndian>(*end_y);
                out.push(*tool_mode);
            }
            Self::MassWireOperationPay {
                item_type,
                quantity,
                player_id,
            } => {
                let _ = out.write_i16::<LittleEndian>(*item_type);
                let _ = out.write_i16::<LittleEndian>(*quantity);
                out.push(*player_id);
            }
            Self::ToggleParty => {}
            Self::SpecialFx {
                fx_type,
                tile_x,
                tile_y,
                height,
                gore_id,
                extra,
            } => {
                out.push(*fx_type);
                let _ = out.write_i32::<LittleEndian>(*tile_x);
                let _ = out.write_i32::<LittleEndian>(*tile_y);
                out.push(*height);
                let _ = out.write_i16::<LittleEndian>(*gore_id);
                out.push(*extra);
            }
            Self::CrystalInvasionStart { tile_x, tile_y } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
            }
            Self::CrystalInvasionWipeAll => {}
            Self::MinionAttackTargetUpdate {
                player_id,
                minion_attack_target_npc,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*minion_attack_target_npc);
            }
            Self::CrystalInvasionSendWaitTime { time_left } => {
                let _ = out.write_i32::<LittleEndian>(*time_left);
            }
            Self::PlayerHurtV2 {
                player_id,
                reason,
                damage,
                hit_direction,
                flags,
                cooldown_counter,
            } => {
                out.push(*player_id);
                reason.encode(out);
                let _ = out.write_i16::<LittleEndian>(*damage);
                out.push(*hit_direction);
                out.push(*flags);
                let _ = out.write_i8(*cooldown_counter);
            }
            Self::PlayerDeathV2 {
                player_id,
                reason,
                damage,
                hit_direction,
                pvp,
            } => {
                out.push(*player_id);
                reason.encode(out);
                let _ = out.write_i16::<LittleEndian>(*damage);
                out.push(*hit_direction);
                out.push(u8::from(*pvp));
            }
            Self::CombatTextInt {
                position,
                color,
                amount,
            } => {
                write_vec2(out, *position);
                out.extend_from_slice(color);
                let _ = out.write_i32::<LittleEndian>(*amount);
            }
            Self::CombatTextString {
                position,
                color,
                text,
            } => {
                write_vec2(out, *position);
                out.extend_from_slice(color);
                text.encode(out);
            }
            Self::Emoji {
                player_id,
                emote_id,
            } => {
                out.push(*player_id);
                out.push(*emote_id);
            }
            Self::TeDisplayDollDataSync {
                player_id,
                tile_entity_id,
                slot,
                command,
                data,
            } => {
                out.push(*player_id);
                let _ = out.write_i32::<LittleEndian>(*tile_entity_id);
                out.push(*slot);
                out.push(*command);
                match data {
                    TeDisplayDollSyncData::Pose(pose) => out.push(*pose),
                    TeDisplayDollSyncData::Item {
                        item_id,
                        stack,
                        prefix,
                    } => {
                        let _ = out.write_u16::<LittleEndian>(*item_id);
                        let _ = out.write_u16::<LittleEndian>(*stack);
                        out.push(*prefix);
                    }
                }
            }
            Self::RequestTileEntityInteraction {
                tile_entity_id,
                player_id,
            } => {
                let _ = out.write_i32::<LittleEndian>(*tile_entity_id);
                out.push(*player_id);
            }
            Self::WeaponsRackTryPlacing {
                tile_x,
                tile_y,
                net_id,
                prefix,
                stack,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(*prefix);
                let _ = out.write_i16::<LittleEndian>(*stack);
            }
            Self::TeHatRackItemSync {
                player_id,
                tile_entity_id,
                slot,
                item_id,
                stack,
                prefix,
            } => {
                out.push(*player_id);
                let _ = out.write_i32::<LittleEndian>(*tile_entity_id);
                out.push(*slot);
                let _ = out.write_u16::<LittleEndian>(*item_id);
                let _ = out.write_u16::<LittleEndian>(*stack);
                out.push(*prefix);
            }
            Self::SyncTilePicking {
                player_id,
                tile_x,
                tile_y,
                pick_damage,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                out.push(*pick_damage);
            }
            Self::SyncRevengeMarker {
                unique_id,
                position,
                npc_net_id,
                npc_hp_percent,
                npc_type,
                npc_ai_style,
                coin_value,
                base_value,
                spawned_from_statue,
            } => {
                let _ = out.write_i32::<LittleEndian>(*unique_id);
                write_vec2(out, *position);
                let _ = out.write_i32::<LittleEndian>(*npc_net_id);
                let _ = out.write_f32::<LittleEndian>(*npc_hp_percent);
                let _ = out.write_i32::<LittleEndian>(*npc_type);
                let _ = out.write_i32::<LittleEndian>(*npc_ai_style);
                let _ = out.write_i32::<LittleEndian>(*coin_value);
                let _ = out.write_f32::<LittleEndian>(*base_value);
                out.push(u8::from(*spawned_from_statue));
            }
            Self::RemoveRevengeMarker { unique_id } => {
                let _ = out.write_i32::<LittleEndian>(*unique_id);
            }
            Self::LandGolfBallInCup {
                player_id,
                tile_x,
                tile_y,
                hits,
                projectile_id,
            } => {
                out.push(*player_id);
                let _ = out.write_u16::<LittleEndian>(*tile_x);
                let _ = out.write_u16::<LittleEndian>(*tile_y);
                let _ = out.write_u16::<LittleEndian>(*hits);
                let _ = out.write_u16::<LittleEndian>(*projectile_id);
            }
            Self::FinishedConnectingToServer => {}
            Self::FishOutNpc {
                tile_x,
                tile_y,
                npc_type,
            } => {
                let _ = out.write_u16::<LittleEndian>(*tile_x);
                let _ = out.write_u16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*npc_type);
            }
            Self::TamperWithNpc { npc_id, immunity } => {
                let _ = out.write_u16::<LittleEndian>(*npc_id);
                match immunity {
                    None => out.push(0),
                    Some((immunity_time, immunity_from_player)) => {
                        out.push(1);
                        let _ = out.write_i32::<LittleEndian>(*immunity_time);
                        let _ = out.write_i16::<LittleEndian>(*immunity_from_player);
                    }
                }
            }
            Self::PlayLegacySound {
                position,
                sound_index,
                style,
                volume_scale,
                pitch_offset,
            } => {
                let mut flags = 0u8;
                if style.is_some() {
                    flags |= 1 << 0;
                }
                if volume_scale.is_some() {
                    flags |= 1 << 1;
                }
                if pitch_offset.is_some() {
                    flags |= 1 << 2;
                }
                write_vec2(out, *position);
                let _ = out.write_u16::<LittleEndian>(*sound_index);
                out.push(flags);
                if let Some(v) = style {
                    let _ = out.write_i32::<LittleEndian>(*v);
                }
                if let Some(v) = volume_scale {
                    let _ = out.write_f32::<LittleEndian>(*v);
                }
                if let Some(v) = pitch_offset {
                    let _ = out.write_f32::<LittleEndian>(*v);
                }
            }
            Self::FoodPlatterTryPlacing {
                tile_x,
                tile_y,
                net_id,
                prefix,
                stack,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(*prefix);
                let _ = out.write_i16::<LittleEndian>(*stack);
            }
            Self::UpdatePlayerLuckFactors {
                player_id,
                ladybug_luck_time_left,
                torch_luck,
                luck_potion,
                has_garden_gnome_nearby,
                broken_mirror_bad_luck,
                equipment_based_luck_bonus,
                coin_luck,
                kite_luck_level,
            } => {
                out.push(*player_id);
                let _ = out.write_i32::<LittleEndian>(*ladybug_luck_time_left);
                let _ = out.write_f32::<LittleEndian>(*torch_luck);
                out.push(*luck_potion);
                out.push(u8::from(*has_garden_gnome_nearby));
                out.push(u8::from(*broken_mirror_bad_luck));
                let _ = out.write_f32::<LittleEndian>(*equipment_based_luck_bonus);
                let _ = out.write_f32::<LittleEndian>(*coin_luck);
                out.push(*kite_luck_level);
            }
            Self::DeadPlayer { player_id } => {
                out.push(*player_id);
            }
            Self::SyncCavernMonsterType { monster_types } => {
                for &monster_id in monster_types {
                    let _ = out.write_u16::<LittleEndian>(monster_id);
                }
            }
            Self::RequestNpcBuffRemoval { npc_id, buff_type } => {
                let _ = out.write_i16::<LittleEndian>(*npc_id);
                let _ = out.write_u16::<LittleEndian>(*buff_type);
            }
            Self::ClientSyncedInventory => {}
            Self::SetCountsAsHostForGameplay {
                player_id,
                counts_as_host,
            } => {
                out.push(*player_id);
                out.push(u8::from(*counts_as_host));
            }
            Self::SetMiscEventValues { event_id, value } => {
                out.push(*event_id);
                let _ = out.write_i32::<LittleEndian>(*value);
            }
            Self::RequestLucyPopup {
                source,
                variation,
                velocity,
                position,
            } => {
                out.push(*source);
                out.push(*variation);
                write_vec2(out, *velocity);
                let _ = out.write_i32::<LittleEndian>(position[0]);
                let _ = out.write_i32::<LittleEndian>(position[1]);
            }
            Self::SyncProjectileTrackers {
                player_id,
                piggy_bank,
                void_lens,
            } => {
                out.push(*player_id);
                TrackedProjectileRef::encode_opt(*piggy_bank, out);
                TrackedProjectileRef::encode_opt(*void_lens, out);
            }
            Self::CrystalInvasionRequestedToSkipWaitTime => {}
            Self::RequestQuestEffect => {}
            Self::SyncItemsWithShimmer {
                item_id,
                position,
                velocity,
                stack,
                prefix,
                no_delay,
                net_id,
                shimmered,
                shimmer_time,
            } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
                write_vec2(out, *position);
                write_vec2(out, *velocity);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                out.push(*no_delay);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(u8::from(*shimmered));
                let _ = out.write_f32::<LittleEndian>(*shimmer_time);
            }
            Self::ShimmerActions {
                action,
                position,
                amount,
            } => {
                out.push(*action);
                match *action {
                    0 => {
                        write_vec2(out, position.unwrap_or([0.0, 0.0]));
                    }
                    1 => {
                        write_vec2(out, position.unwrap_or([0.0, 0.0]));
                        let _ = out.write_i32::<LittleEndian>(amount.unwrap_or(0));
                    }
                    _ => {}
                }
            }
            Self::SyncLoadout {
                player_id,
                loadout_index,
                accessory_visibility,
            } => {
                out.push(*player_id);
                out.push(*loadout_index);
                let _ = out.write_u16::<LittleEndian>(*accessory_visibility);
            }
            Self::SyncItemCannotBeTakenByEnemies {
                item_id,
                position,
                velocity,
                stack,
                prefix,
                no_delay,
                net_id,
                time_left,
            } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
                write_vec2(out, *position);
                write_vec2(out, *velocity);
                let _ = out.write_i16::<LittleEndian>(*stack);
                out.push(*prefix);
                out.push(*no_delay);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(*time_left);
            }
            Self::DeadCellsDisplayJarTryPlacing {
                tile_x,
                tile_y,
                net_id,
                prefix,
                stack,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*net_id);
                out.push(*prefix);
                let _ = out.write_i16::<LittleEndian>(*stack);
            }
            Self::SpectatePlayer {
                player_id,
                spectated_player_id,
            } => {
                out.push(*player_id);
                let _ = out.write_i16::<LittleEndian>(*spectated_player_id);
            }
            Self::SyncItemDespawn { item_id } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
            }
            Self::ItemUseSound { player_id } => {
                out.push(*player_id);
            }
            Self::NpcDebuffDamage { npc_id, damage } => {
                out.push(*npc_id);
                let _ = out.write_i16::<LittleEndian>(*damage);
            }
            Self::Ping => {}
            Self::SyncChestSize {
                chest_id,
                max_items,
            } => {
                let _ = out.write_i16::<LittleEndian>(*chest_id);
                let _ = out.write_u16::<LittleEndian>(*max_items);
            }
            Self::TeLeashedEntityAnchorPlaceItem {
                tile_x,
                tile_y,
                item_type,
            } => {
                let _ = out.write_i16::<LittleEndian>(*tile_x);
                let _ = out.write_i16::<LittleEndian>(*tile_y);
                let _ = out.write_i16::<LittleEndian>(*item_type);
            }
            Self::TeamChangeFromUi { player_id, team } => {
                out.push(*player_id);
                out.push(*team);
            }
            Self::ExtraSpawnSectionLoaded { player_id } => {
                out.push(*player_id);
            }
            Self::RequestSection {
                section_x,
                section_y,
            } => {
                let _ = out.write_i16::<LittleEndian>(*section_x);
                let _ = out.write_i16::<LittleEndian>(*section_y);
            }
            Self::ItemPosition { item_id, position } => {
                let _ = out.write_i16::<LittleEndian>(*item_id);
                write_vec2(out, *position);
            }
            Self::HostToken { token } => {
                write_7bit_string(out, token);
            }
            Self::Raw { payload, .. } => {
                out.extend_from_slice(payload);
            }
        }
    }

    fn decode_payload(
        msg_id: MessageId,
        cursor: &mut Cursor<&[u8]>,
    ) -> Result<Self, ProtocolError> {
        match msg_id {
            MessageId::ConnectRequest => Ok(Self::ConnectRequest {
                version: read_7bit_string(cursor)?,
            }),
            MessageId::Disconnect => Ok(Self::Disconnect {
                reason: NetworkText::decode(cursor)?,
            }),
            MessageId::PlayerIndex => Ok(Self::PlayerIndex {
                player_id: read_u8(cursor)?,
                server_wants_to_run_check_bytes: read_bool(cursor)?,
            }),
            MessageId::PlayerInfo => Ok(Self::PlayerInfo {
                player_id: read_u8(cursor)?,
                skin_variant: read_u8(cursor)?,
                voice_variant: read_u8(cursor)?,
                voice_pitch_offset: read_finite_f32(cursor)?,
                hair: read_u8(cursor)?,
                name: read_7bit_string(cursor)?,
                hair_dye: read_u8(cursor)?,
                hide_visuals: read_u8(cursor)?,
                hide_visuals2: read_u8(cursor)?,
                hide_misc: read_u8(cursor)?,
                hair_color: read_rgb(cursor)?,
                skin_color: read_rgb(cursor)?,
                eye_color: read_rgb(cursor)?,
                shirt_color: read_rgb(cursor)?,
                under_shirt_color: read_rgb(cursor)?,
                pants_color: read_rgb(cursor)?,
                shoe_color: read_rgb(cursor)?,
                difficulty_flags: read_u8(cursor)?,
                torch_flags: read_u8(cursor)?,
                extra_flags: read_u8(cursor)?,
            }),
            MessageId::SyncEquipment => Ok(Self::SyncEquipment {
                player_id: read_u8(cursor)?,
                slot: read_i16(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                net_id: read_i16(cursor)?,
                flags: read_u8(cursor)?,
            }),
            MessageId::RequestWorldData => Ok(Self::RequestWorldData),
            MessageId::WorldData => {
                let time = read_i32(cursor)?;
                let day_and_moon_info = read_u8(cursor)?;
                let moon_phase = read_u8(cursor)?;
                let max_tiles_x = read_i16(cursor)?;
                let max_tiles_y = read_i16(cursor)?;
                let spawn_x = read_i16(cursor)?;
                let spawn_y = read_i16(cursor)?;
                let world_surface = read_i16(cursor)?;
                let rock_layer = read_i16(cursor)?;
                let world_id = read_i32(cursor)?;
                let world_name = read_7bit_string(cursor)?;
                let game_mode = read_u8(cursor)?;
                let mut world_unique_id = [0u8; 16];
                cursor
                    .read_exact(&mut world_unique_id)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                let world_generator_version = read_u64(cursor)?;
                let moon_type = read_u8(cursor)?;
                let mut tree_bg = [0u8; 4];
                cursor
                    .read_exact(&mut tree_bg)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                let corrupt_bg = read_u8(cursor)?;
                let jungle_bg = read_u8(cursor)?;
                let snow_bg = read_u8(cursor)?;
                let hallow_bg = read_u8(cursor)?;
                let crimson_bg = read_u8(cursor)?;
                let desert_bg = read_u8(cursor)?;
                let ocean_bg = read_u8(cursor)?;
                let mushroom_bg = read_u8(cursor)?;
                let underworld_bg = read_u8(cursor)?;
                let ice_back_style = read_u8(cursor)?;
                let jungle_back_style = read_u8(cursor)?;
                let hell_back_style = read_u8(cursor)?;
                let wind_speed_target = read_finite_f32(cursor)?;
                let cloud_count = read_u8(cursor)?;
                let tree_x = [read_i32(cursor)?, read_i32(cursor)?, read_i32(cursor)?];
                let mut tree_style = [0u8; 4];
                cursor
                    .read_exact(&mut tree_style)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                let cave_back_x = [read_i32(cursor)?, read_i32(cursor)?, read_i32(cursor)?];
                let mut cave_back_style = [0u8; 4];
                cursor
                    .read_exact(&mut cave_back_style)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                let mut tree_tops = [0u8; 13];
                cursor
                    .read_exact(&mut tree_tops)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                let rain_intensity = read_finite_f32(cursor)?;
                let mut world_flags = [0u8; 10];
                cursor
                    .read_exact(&mut world_flags)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                let sundial_cooldown = read_u8(cursor)?;
                let moondial_cooldown = read_u8(cursor)?;
                let ore_tiers = [
                    read_i16(cursor)?,
                    read_i16(cursor)?,
                    read_i16(cursor)?,
                    read_i16(cursor)?,
                    read_i16(cursor)?,
                    read_i16(cursor)?,
                    read_i16(cursor)?,
                ];
                let invasion_type = read_i8(cursor)?;
                let lobby_id = read_u64(cursor)?;
                let sandstorm_severity = read_finite_f32(cursor)?;
                let extra_count = usize::from(read_u8(cursor)?);
                let mut extra_spawn_points = Vec::with_capacity(extra_count);
                for _ in 0..extra_count {
                    extra_spawn_points.push((read_i16(cursor)?, read_i16(cursor)?));
                }
                Ok(Self::WorldData {
                    time,
                    day_and_moon_info,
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
                    world_unique_id,
                    world_generator_version,
                    moon_type,
                    tree_bg,
                    corrupt_bg,
                    jungle_bg,
                    snow_bg,
                    hallow_bg,
                    crimson_bg,
                    desert_bg,
                    ocean_bg,
                    mushroom_bg,
                    underworld_bg,
                    ice_back_style,
                    jungle_back_style,
                    hell_back_style,
                    wind_speed_target,
                    cloud_count,
                    tree_x,
                    tree_style,
                    cave_back_x,
                    cave_back_style,
                    tree_tops,
                    rain_intensity,
                    world_flags,
                    sundial_cooldown,
                    moondial_cooldown,
                    ore_tiers,
                    invasion_type,
                    lobby_id,
                    sandstorm_severity,
                    extra_spawn_points,
                })
            }
            MessageId::RequestTileData => Ok(Self::RequestTileData {
                spawn_x: read_i32(cursor)?,
                spawn_y: read_i32(cursor)?,
                team: read_u8(cursor)?,
            }),
            MessageId::StatusText => Ok(Self::StatusText {
                status_max: read_i32(cursor)?,
                text: NetworkText::decode(cursor)?,
                flags: read_u8(cursor)?,
            }),
            MessageId::TileSection => Ok(Self::TileSection {
                data: read_remaining(cursor),
            }),
            MessageId::TileFrameSection => Ok(Self::TileFrameSection {
                start_x: read_i16(cursor)?,
                start_y: read_i16(cursor)?,
                end_x: read_i16(cursor)?,
                end_y: read_i16(cursor)?,
            }),
            MessageId::PlayerSpawn => Ok(Self::PlayerSpawn {
                player_id: read_u8(cursor)?,
                spawn_x: read_i16(cursor)?,
                spawn_y: read_i16(cursor)?,
                respawn_timer: read_i32(cursor)?,
                number_of_deaths_pve: read_i16(cursor)?,
                number_of_deaths_pvp: read_i16(cursor)?,
                team: read_u8(cursor)?,
                context: read_u8(cursor)?,
            }),
            MessageId::PlayerControls => {
                let player_id = read_u8(cursor)?;
                let control_flags = read_u8(cursor)?;
                let pulley_flags = read_u8(cursor)?;
                let misc_flags = read_u8(cursor)?;
                let sleeping_flags = read_u8(cursor)?;
                let selected_item = read_u8(cursor)?;
                let position = read_vec2(cursor)?;
                let velocity = if (pulley_flags & 0x04) != 0 {
                    Some(read_vec2(cursor)?)
                } else {
                    None
                };
                let mount_type = if (pulley_flags & 0x80) != 0 {
                    Some(read_u16(cursor)?)
                } else {
                    None
                };
                let potion_of_return = if (misc_flags & 0x40) != 0 {
                    let orig = read_vec2(cursor)?;
                    let home = read_vec2(cursor)?;
                    Some((orig, home))
                } else {
                    None
                };
                let net_camera_target = if (sleeping_flags & 0x20) != 0 {
                    Some(read_vec2(cursor)?)
                } else {
                    None
                };
                Ok(Self::PlayerControls {
                    player_id,
                    control_flags,
                    pulley_flags,
                    misc_flags,
                    sleeping_flags,
                    selected_item,
                    position,
                    velocity,
                    mount_type,
                    potion_of_return,
                    net_camera_target,
                })
            }
            MessageId::PlayerActive => Ok(Self::PlayerActive {
                player_id: read_u8(cursor)?,
                active: read_bool(cursor)?,
            }),
            MessageId::PlayerHp => Ok(Self::PlayerHp {
                player_id: read_u8(cursor)?,
                stat_life: read_i16(cursor)?,
                stat_life_max: read_i16(cursor)?,
            }),
            MessageId::TileManipulation => Ok(Self::TileManipulation {
                action: read_u8(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                flags1: read_i16(cursor)?,
                flags2: read_u8(cursor)?,
            }),
            MessageId::TimeSet => Ok(Self::TimeSet {
                day_time: read_bool(cursor)?,
                time: read_i32(cursor)?,
                sun_mod_y: read_i16(cursor)?,
                moon_mod_y: read_i16(cursor)?,
            }),
            MessageId::DoorUse => Ok(Self::DoorUse {
                change_type: read_u8(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                direction: read_u8(cursor)?,
            }),
            MessageId::TileSquare => {
                let tile_x = read_i16(cursor)?;
                let tile_y = read_i16(cursor)?;
                let width = read_u8(cursor)?;
                let height = read_u8(cursor)?;
                let change_type = read_u8(cursor)?;
                let tile_data = read_remaining(cursor);
                Ok(Self::TileSquare {
                    tile_x,
                    tile_y,
                    width,
                    height,
                    change_type,
                    tile_data,
                })
            }
            MessageId::SyncItem => Ok(Self::SyncItem {
                item_id: read_i16(cursor)?,
                position: read_vec2(cursor)?,
                velocity: read_vec2(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                no_delay: read_u8(cursor)?,
                net_id: read_i16(cursor)?,
            }),
            MessageId::ItemOwner => Ok(Self::ItemOwner {
                item_id: read_i16(cursor)?,
                owner: read_u8(cursor)?,
                position: read_vec2(cursor)?,
            }),
            MessageId::SyncNpc => {
                let npc_id = read_i16(cursor)?;
                let position = read_vec2(cursor)?;
                let velocity = read_vec2(cursor)?;
                let target = read_u16(cursor)?;
                let flags1 = read_u8(cursor)?;
                let flags2 = read_u8(cursor)?;
                let mut ai = [None; 4];
                for (i, slot) in ai.iter_mut().enumerate() {
                    if (flags1 & (1 << (2 + i))) != 0 {
                        *slot = Some(read_finite_f32(cursor)?);
                    }
                }
                let net_id = read_i16(cursor)?;
                let player_count = if (flags2 & 0x01) != 0 {
                    Some(read_u8(cursor)?)
                } else {
                    None
                };
                let strength_multiplier = if (flags2 & 0x04) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let life = if (flags1 & 0x80) == 0 {
                    let life_bytes = read_u8(cursor)?;
                    let hp = match life_bytes {
                        1 => i32::from(read_i8(cursor)?),
                        2 => i32::from(read_i16(cursor)?),
                        4 => read_i32(cursor)?,
                        _ => return Err(ProtocolError::InvalidField("SyncNpc life_bytes")),
                    };
                    Some(hp)
                } else {
                    None
                };
                let release_owner = if (cursor.position() as usize) < cursor.get_ref().len() {
                    Some(read_u8(cursor)?)
                } else {
                    None
                };
                Ok(Self::SyncNpc {
                    npc_id,
                    position,
                    velocity,
                    target,
                    flags1,
                    flags2,
                    ai,
                    net_id,
                    player_count,
                    strength_multiplier,
                    life,
                    release_owner,
                })
            }
            MessageId::UnusedMeleeStrike => Ok(Self::UnusedMeleeStrike {
                npc_id: read_i16(cursor)?,
                player_id: read_u8(cursor)?,
            }),
            MessageId::SyncProjectile => {
                let identity = read_i16(cursor)?;
                let position = read_vec2(cursor)?;
                let velocity = read_vec2(cursor)?;
                let owner = read_u8(cursor)?;
                let proj_type = read_i16(cursor)?;
                let f1 = read_u8(cursor)?;
                let f2 = if (f1 & (1 << 2)) != 0 {
                    read_u8(cursor)?
                } else {
                    0
                };
                let ai0 = if (f1 & (1 << 0)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let ai1 = if (f1 & (1 << 1)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let banner_id = if (f1 & (1 << 3)) != 0 {
                    Some(read_u16(cursor)?)
                } else {
                    None
                };
                let damage = if (f1 & (1 << 4)) != 0 {
                    Some(read_i16(cursor)?)
                } else {
                    None
                };
                let knockback = if (f1 & (1 << 5)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let original_damage = if (f1 & (1 << 6)) != 0 {
                    Some(read_i16(cursor)?)
                } else {
                    None
                };
                let uuid = if (f1 & (1 << 7)) != 0 {
                    Some(read_i16(cursor)?)
                } else {
                    None
                };
                let ai2 = if (f2 & (1 << 0)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                Ok(Self::SyncProjectile {
                    identity,
                    position,
                    velocity,
                    owner,
                    proj_type,
                    ai: [ai0, ai1, ai2],
                    banner_id,
                    damage,
                    knockback,
                    original_damage,
                    uuid,
                })
            }
            MessageId::NpcStrike => Ok(Self::NpcStrike {
                npc_id: read_i16(cursor)?,
                damage: read_i16(cursor)?,
                knockback: read_finite_f32(cursor)?,
                hit_direction: read_u8(cursor)?,
                crit: read_bool(cursor)?,
            }),
            MessageId::KillProjectile => Ok(Self::KillProjectile {
                identity: read_i16(cursor)?,
                owner: read_u8(cursor)?,
            }),
            MessageId::TogglePvp => Ok(Self::TogglePvp {
                player_id: read_u8(cursor)?,
                pvp: read_bool(cursor)?,
            }),
            MessageId::RequestChestOpen => Ok(Self::RequestChestOpen {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
            }),
            MessageId::SyncChestItem => Ok(Self::SyncChestItem {
                chest_id: read_i16(cursor)?,
                slot: read_u8(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                net_id: read_i16(cursor)?,
            }),
            MessageId::SyncPlayerChest => {
                let chest_id = read_i16(cursor)?;
                let chest_x = read_i16(cursor)?;
                let chest_y = read_i16(cursor)?;
                let name_len = read_u8(cursor)?;
                let name = match name_len {
                    0 => None,
                    1..=20 => Some(read_7bit_string(cursor)?),
                    255 => Some(String::new()),
                    _ => return Err(ProtocolError::InvalidField("SyncPlayerChest name_len")),
                };
                Ok(Self::SyncPlayerChest {
                    chest_id,
                    chest_x,
                    chest_y,
                    name,
                })
            }
            MessageId::ChestUpdates => Ok(Self::ChestUpdates {
                action: read_u8(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                style: read_i16(cursor)?,
                chest_id: read_i16(cursor)?,
            }),
            MessageId::PlayerHeal => Ok(Self::PlayerHeal {
                player_id: read_u8(cursor)?,
                heal_amount: read_i16(cursor)?,
            }),
            MessageId::SyncPlayerZone => {
                let player_id = read_u8(cursor)?;
                let mut zone_flags = [0u8; 6];
                cursor
                    .read_exact(&mut zone_flags)
                    .map_err(|_| ProtocolError::UnexpectedEof)?;
                Ok(Self::SyncPlayerZone {
                    player_id,
                    zone_flags,
                })
            }
            MessageId::RequestPassword => Ok(Self::RequestPassword),
            MessageId::SendPassword => Ok(Self::SendPassword {
                password: read_7bit_string(cursor)?,
            }),
            MessageId::ReleaseItemOwnership => Ok(Self::ReleaseItemOwnership {
                item_id: read_i16(cursor)?,
            }),
            MessageId::SyncTalkNpc => Ok(Self::SyncTalkNpc {
                player_id: read_u8(cursor)?,
                npc_index: read_i16(cursor)?,
            }),
            MessageId::ItemRotationAndAnimation => Ok(Self::ItemRotationAndAnimation {
                player_id: read_u8(cursor)?,
                item_rotation: read_finite_f32(cursor)?,
                item_animation: read_i16(cursor)?,
            }),
            MessageId::PlayerMana => Ok(Self::PlayerMana {
                player_id: read_u8(cursor)?,
                stat_mana: read_i16(cursor)?,
                stat_mana_max: read_i16(cursor)?,
            }),
            MessageId::ManaEffect => Ok(Self::ManaEffect {
                player_id: read_u8(cursor)?,
                mana_amount: read_i16(cursor)?,
            }),
            MessageId::TeamChange => Ok(Self::TeamChange {
                player_id: read_u8(cursor)?,
                team: read_u8(cursor)?,
            }),
            MessageId::OpenSignRequest => Ok(Self::OpenSignRequest {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
            }),
            MessageId::OpenSignResponse => Ok(Self::OpenSignResponse {
                sign_id: read_i16(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                text: read_7bit_string(cursor)?,
                player_id: read_u8(cursor)?,
                sign_flags: read_u8(cursor)?,
            }),
            MessageId::LiquidUpdate => Ok(Self::LiquidUpdate {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                liquid_amount: read_u8(cursor)?,
                liquid_type: read_u8(cursor)?,
            }),
            MessageId::InitialSpawn => Ok(Self::InitialSpawn),
            MessageId::PlayerBuffs => {
                let player_id = read_u8(cursor)?;
                let mut buffs = Vec::new();
                loop {
                    let buff_type = read_u16(cursor)?;
                    if buff_type == 0 {
                        break;
                    }
                    buffs.push(buff_type);
                }
                Ok(Self::PlayerBuffs { player_id, buffs })
            }
            MessageId::MiscDataSync => Ok(Self::MiscDataSync {
                player_id: read_u8(cursor)?,
                misc_type: read_u8(cursor)?,
            }),
            MessageId::LockAndUnlock => Ok(Self::LockAndUnlock {
                lock_type: read_u8(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
            }),
            MessageId::AddNpcBuff => Ok(Self::AddNpcBuff {
                npc_id: read_i16(cursor)?,
                buff_type: read_u16(cursor)?,
                time_ticks: read_i16(cursor)?,
            }),
            MessageId::NpcBuffs => {
                let npc_id = read_i16(cursor)?;
                let mut buffs = Vec::new();
                loop {
                    let buff_type = read_u16(cursor)?;
                    if buff_type == 0 {
                        break;
                    }
                    let time_ticks = read_u16(cursor)?;
                    buffs.push((buff_type, time_ticks));
                }
                Ok(Self::NpcBuffs { npc_id, buffs })
            }
            MessageId::AddPlayerBuffPvP => Ok(Self::AddPlayerBuffPvP {
                player_id: read_u8(cursor)?,
                buff_type: read_u16(cursor)?,
                time_ticks: read_i32(cursor)?,
            }),
            MessageId::UniqueTownNpcInfoSyncRequest => {
                let npc_id = read_i16(cursor)?;
                let info = if (cursor.position() as usize) < cursor.get_ref().len() {
                    let name = read_7bit_string(cursor)?;
                    let variation_index = read_i32(cursor)?;
                    Some((name, variation_index))
                } else {
                    None
                };
                Ok(Self::UniqueTownNpcInfoSyncRequest { npc_id, info })
            }
            MessageId::Unknown57 => Ok(Self::WorldBiomePercentages {
                good: read_u8(cursor)?,
                evil: read_u8(cursor)?,
                blood: read_u8(cursor)?,
            }),
            MessageId::InstrumentSound => Ok(Self::InstrumentSound {
                player_id: read_u8(cursor)?,
                note: read_finite_f32(cursor)?,
            }),
            MessageId::HitSwitch => Ok(Self::HitSwitch {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
            }),
            MessageId::Unknown60 => Ok(Self::NpcHomeUpdate {
                npc_id: read_i16(cursor)?,
                home_x: read_i16(cursor)?,
                home_y: read_i16(cursor)?,
                homeless: read_u8(cursor)?,
            }),
            MessageId::SpawnBossUseLicenseStartEvent => Ok(Self::SpawnBossUseLicenseStartEvent {
                player_id: read_i16(cursor)?,
                event_or_boss_type: read_i16(cursor)?,
            }),
            MessageId::Unknown62 => Ok(Self::PlayerDodge {
                player_id: read_u8(cursor)?,
                dodge_type: read_u8(cursor)?,
            }),
            MessageId::SyncTilePaintOrCoating => Ok(Self::SyncTilePaintOrCoating {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                color: read_u8(cursor)?,
                coat_type: read_u8(cursor)?,
            }),
            MessageId::SyncWallPaintOrCoating => Ok(Self::SyncWallPaintOrCoating {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                color: read_u8(cursor)?,
                coat_type: read_u8(cursor)?,
            }),
            MessageId::TeleportEntity => {
                let flags = read_u8(cursor)?;
                let target_id = read_i16(cursor)?;
                let position = read_vec2(cursor)?;
                let style = read_u8(cursor)?;
                let extra_info = if (flags & 0x08) != 0 {
                    Some(read_i32(cursor)?)
                } else {
                    None
                };
                Ok(Self::TeleportEntity {
                    flags,
                    target_id,
                    position,
                    style,
                    extra_info,
                })
            }
            MessageId::Unknown66 => Ok(Self::PlayerHealOther {
                player_id: read_u8(cursor)?,
                heal_amount: read_i16(cursor)?,
            }),
            MessageId::ClientUuid => Ok(Self::ClientUuid {
                uuid: read_7bit_string(cursor)?,
            }),
            MessageId::ChestName => Ok(Self::ChestName {
                chest_id: read_i16(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                name: read_7bit_string(cursor)?,
            }),
            MessageId::BugCatching => Ok(Self::BugCatching {
                npc_id: read_i16(cursor)?,
                player_id: read_u8(cursor)?,
            }),
            MessageId::BugReleasing => Ok(Self::BugReleasing {
                x: read_i32(cursor)?,
                y: read_i32(cursor)?,
                npc_type: read_i16(cursor)?,
                style: read_u8(cursor)?,
            }),
            MessageId::TravelMerchantItems => {
                let rem = cursor
                    .get_ref()
                    .len()
                    .saturating_sub(cursor.position() as usize);
                if !rem.is_multiple_of(2) {
                    return Err(ProtocolError::InvalidField(
                        "TravelMerchantItems odd payload length",
                    ));
                }
                let mut items = Vec::with_capacity(rem / 2);
                while (cursor.position() as usize) < cursor.get_ref().len() {
                    items.push(read_i16(cursor)?);
                }
                Ok(Self::TravelMerchantItems { items })
            }
            MessageId::RequestTeleportationByServer => Ok(Self::RequestTeleportationByServer {
                teleport_type: read_u8(cursor)?,
            }),
            MessageId::AnglerQuest => Ok(Self::AnglerQuest {
                quest_index: read_u8(cursor)?,
                completed: read_bool(cursor)?,
            }),
            MessageId::AnglerQuestFinished => Ok(Self::AnglerQuestFinished),
            MessageId::QuestsCountSync => Ok(Self::QuestsCountSync {
                player_id: read_u8(cursor)?,
                angler_quests_finished: read_i32(cursor)?,
                golfer_score_accumulated: read_i32(cursor)?,
            }),
            MessageId::TemporaryAnimation => Ok(Self::TemporaryAnimation {
                animation_type: read_i16(cursor)?,
                tile_type: read_u16(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
            }),
            MessageId::InvasionProgressReport => Ok(Self::InvasionProgressReport {
                progress: read_i32(cursor)?,
                max_progress: read_i32(cursor)?,
                icon: read_i8(cursor)?,
                wave: read_i8(cursor)?,
            }),
            MessageId::PlaceObject => Ok(Self::PlaceObject {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                tile_type: read_i16(cursor)?,
                style: read_i16(cursor)?,
                alternate: read_u8(cursor)?,
                random: read_i8(cursor)?,
                direction: read_bool(cursor)?,
            }),
            MessageId::SyncPlayerChestIndex => Ok(Self::SyncPlayerChestIndex {
                player_id: read_u8(cursor)?,
                chest_id: read_i16(cursor)?,
            }),
            MessageId::NetModules => {
                let module_id = read_u16(cursor)?;
                let data = read_remaining(cursor);
                Ok(Self::NetModules { module_id, data })
            }
            MessageId::PlayerStealth => Ok(Self::PlayerStealth {
                player_id: read_u8(cursor)?,
                stealth: read_finite_f32(cursor)?,
            }),
            MessageId::QuickStackChests => {
                let raw_count = read_i32(cursor)?;
                let count = usize::try_from(raw_count)
                    .map_err(|_| ProtocolError::InvalidField("QuickStackChests count"))?;
                let rem = cursor
                    .get_ref()
                    .len()
                    .saturating_sub(cursor.position() as usize);
                if rem == count.saturating_mul(2).saturating_add(1) {
                    let mut slots = Vec::with_capacity(count);
                    for _ in 0..count {
                        slots.push(read_i16(cursor)?);
                    }
                    let smart_stack = read_bool(cursor)?;
                    Ok(Self::QuickStackChests {
                        payload: QuickStackChestsPayload::ClientSlots { slots, smart_stack },
                    })
                } else if rem == count.saturating_mul(2) {
                    let mut chest_ids = Vec::with_capacity(count);
                    for _ in 0..count {
                        chest_ids.push(read_u16(cursor)?);
                    }
                    Ok(Self::QuickStackChests {
                        payload: QuickStackChestsPayload::BlockedChests { chest_ids },
                    })
                } else {
                    Err(ProtocolError::InvalidField("QuickStackChests payload size"))
                }
            }
            MessageId::TileEntitySharing => {
                let tile_entity_id = read_i32(cursor)?;
                let present = read_bool(cursor)?;
                let entity = if present {
                    let entity_type = read_u8(cursor)?;
                    let tile_x = read_i16(cursor)?;
                    let tile_y = read_i16(cursor)?;
                    let extra_data = read_remaining(cursor);
                    Some(TileEntityShareData {
                        entity_type,
                        tile_x,
                        tile_y,
                        extra_data,
                    })
                } else {
                    None
                };
                Ok(Self::TileEntitySharing {
                    tile_entity_id,
                    entity,
                })
            }
            MessageId::TileEntityPlacement => Ok(Self::TileEntityPlacement {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                tile_entity_type: read_u8(cursor)?,
            }),
            MessageId::ItemTweaker => {
                let item_id = read_i16(cursor)?;
                let f1 = read_u8(cursor)?;
                let color = if (f1 & (1 << 0)) != 0 {
                    Some(read_u32(cursor)?)
                } else {
                    None
                };
                let damage = if (f1 & (1 << 1)) != 0 {
                    Some(read_u16(cursor)?)
                } else {
                    None
                };
                let knockback = if (f1 & (1 << 2)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let use_animation = if (f1 & (1 << 3)) != 0 {
                    Some(read_u16(cursor)?)
                } else {
                    None
                };
                let use_time = if (f1 & (1 << 4)) != 0 {
                    Some(read_u16(cursor)?)
                } else {
                    None
                };
                let shoot = if (f1 & (1 << 5)) != 0 {
                    Some(read_i16(cursor)?)
                } else {
                    None
                };
                let shoot_speed = if (f1 & (1 << 6)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let (width, height, scale, ammo, use_ammo, not_ammo) = if (f1 & (1 << 7)) != 0 {
                    let f2 = read_u8(cursor)?;
                    let width = if (f2 & (1 << 0)) != 0 {
                        Some(read_i16(cursor)?)
                    } else {
                        None
                    };
                    let height = if (f2 & (1 << 1)) != 0 {
                        Some(read_i16(cursor)?)
                    } else {
                        None
                    };
                    let scale = if (f2 & (1 << 2)) != 0 {
                        Some(read_finite_f32(cursor)?)
                    } else {
                        None
                    };
                    let ammo = if (f2 & (1 << 3)) != 0 {
                        Some(read_i16(cursor)?)
                    } else {
                        None
                    };
                    let use_ammo = if (f2 & (1 << 4)) != 0 {
                        Some(read_i16(cursor)?)
                    } else {
                        None
                    };
                    let not_ammo = if (f2 & (1 << 5)) != 0 {
                        Some(read_bool(cursor)?)
                    } else {
                        None
                    };
                    (width, height, scale, ammo, use_ammo, not_ammo)
                } else {
                    (None, None, None, None, None, None)
                };
                Ok(Self::ItemTweaker {
                    item_id,
                    color,
                    damage,
                    knockback,
                    use_animation,
                    use_time,
                    shoot,
                    shoot_speed,
                    width,
                    height,
                    scale,
                    ammo,
                    use_ammo,
                    not_ammo,
                })
            }
            MessageId::ItemFrameTryPlacing => Ok(Self::ItemFrameTryPlacing {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                net_id: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                stack: read_i16(cursor)?,
            }),
            MessageId::InstancedItem => Ok(Self::InstancedItem {
                item_id: read_i16(cursor)?,
                position: read_vec2(cursor)?,
                velocity: read_vec2(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                no_delay: read_u8(cursor)?,
                net_id: read_i16(cursor)?,
            }),
            MessageId::SyncEmoteBubble => {
                let emote_id = read_i32(cursor)?;
                let anchor_type = read_u8(cursor)?;
                let details = if anchor_type == 255 {
                    None
                } else {
                    let entity_id = read_u16(cursor)?;
                    let lifetime_ticks = read_u16(cursor)?;
                    let emote = read_u8(cursor)?;
                    let metadata = if (cursor.position() as usize) < cursor.get_ref().len() {
                        Some(read_i16(cursor)?)
                    } else {
                        None
                    };
                    Some(EmoteBubbleDetails {
                        entity_id,
                        lifetime_ticks,
                        emote,
                        metadata,
                    })
                };
                Ok(Self::SyncEmoteBubble {
                    emote_id,
                    anchor_type,
                    details,
                })
            }
            MessageId::SyncExtraValue => Ok(Self::SyncExtraValue {
                npc_index: read_i16(cursor)?,
                extra_value: read_i32(cursor)?,
                position: read_vec2(cursor)?,
            }),
            MessageId::SocialHandshake => Ok(Self::SocialHandshake {
                data: read_remaining(cursor),
            }),
            MessageId::DevCommands => Ok(Self::DevCommands {
                command: read_7bit_string(cursor)?,
                arg1: read_i32(cursor)?,
                arg2: read_finite_f32(cursor)?,
                arg3: read_finite_f32(cursor)?,
            }),
            MessageId::MurderSomeoneElsesPortal => Ok(Self::MurderSomeoneElsesPortal {
                portal_owner: read_u16(cursor)?,
                portal_color_index: read_u8(cursor)?,
            }),
            MessageId::TeleportPlayerThroughPortal => Ok(Self::TeleportPlayerThroughPortal {
                player_id: read_u8(cursor)?,
                portal_color_index: read_i16(cursor)?,
                new_position: read_vec2(cursor)?,
                velocity: read_vec2(cursor)?,
            }),
            MessageId::AchievementMessageNpcKilled => Ok(Self::AchievementMessageNpcKilled {
                npc_net_id: read_i16(cursor)?,
            }),
            MessageId::AchievementMessageEventHappened => {
                Ok(Self::AchievementMessageEventHappened {
                    event_id: read_i16(cursor)?,
                })
            }
            MessageId::MinionRestTargetUpdate => Ok(Self::MinionRestTargetUpdate {
                player_id: read_u8(cursor)?,
                target_position: read_vec2(cursor)?,
            }),
            MessageId::TeleportNpcThroughPortal => Ok(Self::TeleportNpcThroughPortal {
                npc_id: read_u16(cursor)?,
                portal_color_index: read_i16(cursor)?,
                new_position: read_vec2(cursor)?,
                velocity: read_vec2(cursor)?,
            }),
            MessageId::UpdateTowerShieldStrengths => Ok(Self::UpdateTowerShieldStrengths {
                solar_shield: read_u16(cursor)?,
                vortex_shield: read_u16(cursor)?,
                nebula_shield: read_u16(cursor)?,
                stardust_shield: read_u16(cursor)?,
            }),
            MessageId::NebulaLevelupRequest => Ok(Self::NebulaLevelupRequest {
                player_id: read_u8(cursor)?,
                levelup_type: read_u16(cursor)?,
                origin: read_vec2(cursor)?,
            }),
            MessageId::MoonlordHorror => Ok(Self::MoonlordHorror {
                max_moonlord_countdown: read_i32(cursor)?,
                moonlord_countdown: read_i32(cursor)?,
            }),
            MessageId::ShopOverride => Ok(Self::ShopOverride {
                slot: read_u8(cursor)?,
                item_type: read_i16(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                value: read_i32(cursor)?,
                flags: read_u8(cursor)?,
            }),
            MessageId::GemLockToggle => Ok(Self::GemLockToggle {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                on: read_bool(cursor)?,
            }),
            MessageId::PoofOfSmoke => Ok(Self::PoofOfSmoke {
                packed_position: read_u32(cursor)?,
            }),
            MessageId::SmartTextMessage => Ok(Self::SmartTextMessage {
                color: read_rgb(cursor)?,
                text: NetworkText::decode(cursor)?,
                message_length_limit: read_i16(cursor)?,
            }),
            MessageId::WiredCannonShot => Ok(Self::WiredCannonShot {
                damage: read_i16(cursor)?,
                knockback: read_finite_f32(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                angle: read_i16(cursor)?,
                ammo: read_i16(cursor)?,
                player_id: read_u8(cursor)?,
            }),
            MessageId::MassWireOperation => Ok(Self::MassWireOperation {
                start_x: read_i16(cursor)?,
                start_y: read_i16(cursor)?,
                end_x: read_i16(cursor)?,
                end_y: read_i16(cursor)?,
                tool_mode: read_u8(cursor)?,
            }),
            MessageId::MassWireOperationPay => Ok(Self::MassWireOperationPay {
                item_type: read_i16(cursor)?,
                quantity: read_i16(cursor)?,
                player_id: read_u8(cursor)?,
            }),
            MessageId::ToggleParty => Ok(Self::ToggleParty),
            MessageId::SpecialFx => Ok(Self::SpecialFx {
                fx_type: read_u8(cursor)?,
                tile_x: read_i32(cursor)?,
                tile_y: read_i32(cursor)?,
                height: read_u8(cursor)?,
                gore_id: read_i16(cursor)?,
                extra: read_u8(cursor)?,
            }),
            MessageId::CrystalInvasionStart => Ok(Self::CrystalInvasionStart {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
            }),
            MessageId::CrystalInvasionWipeAllTheThingsss => Ok(Self::CrystalInvasionWipeAll),
            MessageId::MinionAttackTargetUpdate => Ok(Self::MinionAttackTargetUpdate {
                player_id: read_u8(cursor)?,
                minion_attack_target_npc: read_i16(cursor)?,
            }),
            MessageId::CrystalInvasionSendWaitTime => Ok(Self::CrystalInvasionSendWaitTime {
                time_left: read_i32(cursor)?,
            }),
            MessageId::PlayerHurtV2 => Ok(Self::PlayerHurtV2 {
                player_id: read_u8(cursor)?,
                reason: PlayerDeathReason::decode(cursor)?,
                damage: read_i16(cursor)?,
                hit_direction: read_u8(cursor)?,
                flags: read_u8(cursor)?,
                cooldown_counter: read_i8(cursor)?,
            }),
            MessageId::PlayerDeathV2 => Ok(Self::PlayerDeathV2 {
                player_id: read_u8(cursor)?,
                reason: PlayerDeathReason::decode(cursor)?,
                damage: read_i16(cursor)?,
                hit_direction: read_u8(cursor)?,
                pvp: read_bool(cursor)?,
            }),
            MessageId::CombatTextInt => Ok(Self::CombatTextInt {
                position: read_vec2(cursor)?,
                color: read_rgb(cursor)?,
                amount: read_i32(cursor)?,
            }),
            MessageId::CombatTextString => Ok(Self::CombatTextString {
                position: read_vec2(cursor)?,
                color: read_rgb(cursor)?,
                text: NetworkText::decode(cursor)?,
            }),
            MessageId::Emoji => Ok(Self::Emoji {
                player_id: read_u8(cursor)?,
                emote_id: read_u8(cursor)?,
            }),
            MessageId::TeDisplayDollDataSync => {
                let player_id = read_u8(cursor)?;
                let tile_entity_id = read_i32(cursor)?;
                let slot = read_u8(cursor)?;
                let command = read_u8(cursor)?;
                let data = if command == 2 {
                    TeDisplayDollSyncData::Pose(read_u8(cursor)?)
                } else {
                    TeDisplayDollSyncData::Item {
                        item_id: read_u16(cursor)?,
                        stack: read_u16(cursor)?,
                        prefix: read_u8(cursor)?,
                    }
                };
                Ok(Self::TeDisplayDollDataSync {
                    player_id,
                    tile_entity_id,
                    slot,
                    command,
                    data,
                })
            }
            MessageId::RequestTileEntityInteraction => Ok(Self::RequestTileEntityInteraction {
                tile_entity_id: read_i32(cursor)?,
                player_id: read_u8(cursor)?,
            }),
            MessageId::WeaponsRackTryPlacing => Ok(Self::WeaponsRackTryPlacing {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                net_id: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                stack: read_i16(cursor)?,
            }),
            MessageId::TeHatRackItemSync => Ok(Self::TeHatRackItemSync {
                player_id: read_u8(cursor)?,
                tile_entity_id: read_i32(cursor)?,
                slot: read_u8(cursor)?,
                item_id: read_u16(cursor)?,
                stack: read_u16(cursor)?,
                prefix: read_u8(cursor)?,
            }),
            MessageId::SyncTilePicking => Ok(Self::SyncTilePicking {
                player_id: read_u8(cursor)?,
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                pick_damage: read_u8(cursor)?,
            }),
            MessageId::SyncRevengeMarker => Ok(Self::SyncRevengeMarker {
                unique_id: read_i32(cursor)?,
                position: read_vec2(cursor)?,
                npc_net_id: read_i32(cursor)?,
                npc_hp_percent: read_finite_f32(cursor)?,
                npc_type: read_i32(cursor)?,
                npc_ai_style: read_i32(cursor)?,
                coin_value: read_i32(cursor)?,
                base_value: read_finite_f32(cursor)?,
                spawned_from_statue: read_bool(cursor)?,
            }),
            MessageId::RemoveRevengeMarker => Ok(Self::RemoveRevengeMarker {
                unique_id: read_i32(cursor)?,
            }),
            MessageId::LandGolfBallInCup => Ok(Self::LandGolfBallInCup {
                player_id: read_u8(cursor)?,
                tile_x: read_u16(cursor)?,
                tile_y: read_u16(cursor)?,
                hits: read_u16(cursor)?,
                projectile_id: read_u16(cursor)?,
            }),
            MessageId::FinishedConnectingToServer => Ok(Self::FinishedConnectingToServer),
            MessageId::FishOutNpc => Ok(Self::FishOutNpc {
                tile_x: read_u16(cursor)?,
                tile_y: read_u16(cursor)?,
                npc_type: read_i16(cursor)?,
            }),
            MessageId::TamperWithNpc => {
                let npc_id = read_u16(cursor)?;
                let flag = read_u8(cursor)?;
                let immunity = match flag {
                    0 => None,
                    1 => Some((read_i32(cursor)?, read_i16(cursor)?)),
                    _ => return Err(ProtocolError::InvalidField("TamperWithNpc flag")),
                };
                Ok(Self::TamperWithNpc { npc_id, immunity })
            }
            MessageId::PlayLegacySound => {
                let position = read_vec2(cursor)?;
                let sound_index = read_u16(cursor)?;
                let flags = read_u8(cursor)?;
                let style = if (flags & (1 << 0)) != 0 {
                    Some(read_i32(cursor)?)
                } else {
                    None
                };
                let volume_scale = if (flags & (1 << 1)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                let pitch_offset = if (flags & (1 << 2)) != 0 {
                    Some(read_finite_f32(cursor)?)
                } else {
                    None
                };
                Ok(Self::PlayLegacySound {
                    position,
                    sound_index,
                    style,
                    volume_scale,
                    pitch_offset,
                })
            }
            MessageId::FoodPlatterTryPlacing => Ok(Self::FoodPlatterTryPlacing {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                net_id: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                stack: read_i16(cursor)?,
            }),
            MessageId::UpdatePlayerLuckFactors => Ok(Self::UpdatePlayerLuckFactors {
                player_id: read_u8(cursor)?,
                ladybug_luck_time_left: read_i32(cursor)?,
                torch_luck: read_finite_f32(cursor)?,
                luck_potion: read_u8(cursor)?,
                has_garden_gnome_nearby: read_bool(cursor)?,
                broken_mirror_bad_luck: read_bool(cursor)?,
                equipment_based_luck_bonus: read_finite_f32(cursor)?,
                coin_luck: read_finite_f32(cursor)?,
                kite_luck_level: read_u8(cursor)?,
            }),
            MessageId::DeadPlayer => Ok(Self::DeadPlayer {
                player_id: read_u8(cursor)?,
            }),
            MessageId::SyncCavernMonsterType => Ok(Self::SyncCavernMonsterType {
                monster_types: [
                    read_u16(cursor)?,
                    read_u16(cursor)?,
                    read_u16(cursor)?,
                    read_u16(cursor)?,
                    read_u16(cursor)?,
                    read_u16(cursor)?,
                ],
            }),
            MessageId::RequestNpcBuffRemoval => Ok(Self::RequestNpcBuffRemoval {
                npc_id: read_i16(cursor)?,
                buff_type: read_u16(cursor)?,
            }),
            MessageId::ClientSyncedInventory => Ok(Self::ClientSyncedInventory),
            MessageId::SetCountsAsHostForGameplay => Ok(Self::SetCountsAsHostForGameplay {
                player_id: read_u8(cursor)?,
                counts_as_host: read_bool(cursor)?,
            }),
            MessageId::SetMiscEventValues => Ok(Self::SetMiscEventValues {
                event_id: read_u8(cursor)?,
                value: read_i32(cursor)?,
            }),
            MessageId::RequestLucyPopup => Ok(Self::RequestLucyPopup {
                source: read_u8(cursor)?,
                variation: read_u8(cursor)?,
                velocity: read_vec2(cursor)?,
                position: [read_i32(cursor)?, read_i32(cursor)?],
            }),
            MessageId::SyncProjectileTrackers => Ok(Self::SyncProjectileTrackers {
                player_id: read_u8(cursor)?,
                piggy_bank: TrackedProjectileRef::decode_opt(cursor)?,
                void_lens: TrackedProjectileRef::decode_opt(cursor)?,
            }),
            MessageId::CrystalInvasionRequestedToSkipWaitTime => {
                Ok(Self::CrystalInvasionRequestedToSkipWaitTime)
            }
            MessageId::RequestQuestEffect => Ok(Self::RequestQuestEffect),
            MessageId::SyncItemsWithShimmer => Ok(Self::SyncItemsWithShimmer {
                item_id: read_i16(cursor)?,
                position: read_vec2(cursor)?,
                velocity: read_vec2(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                no_delay: read_u8(cursor)?,
                net_id: read_i16(cursor)?,
                shimmered: read_bool(cursor)?,
                shimmer_time: read_finite_f32(cursor)?,
            }),
            MessageId::ShimmerActions => {
                let action = read_u8(cursor)?;
                let (position, amount) = match action {
                    0 => (Some(read_vec2(cursor)?), None),
                    1 => (Some(read_vec2(cursor)?), Some(read_i32(cursor)?)),
                    _ => (None, None),
                };
                Ok(Self::ShimmerActions {
                    action,
                    position,
                    amount,
                })
            }
            MessageId::SyncLoadout => Ok(Self::SyncLoadout {
                player_id: read_u8(cursor)?,
                loadout_index: read_u8(cursor)?,
                accessory_visibility: read_u16(cursor)?,
            }),
            MessageId::SyncItemCannotBeTakenByEnemies => Ok(Self::SyncItemCannotBeTakenByEnemies {
                item_id: read_i16(cursor)?,
                position: read_vec2(cursor)?,
                velocity: read_vec2(cursor)?,
                stack: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                no_delay: read_u8(cursor)?,
                net_id: read_i16(cursor)?,
                time_left: read_u8(cursor)?,
            }),
            MessageId::DeadCellsDisplayJarTryPlacing => Ok(Self::DeadCellsDisplayJarTryPlacing {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                net_id: read_i16(cursor)?,
                prefix: read_u8(cursor)?,
                stack: read_i16(cursor)?,
            }),
            MessageId::SpectatePlayer => Ok(Self::SpectatePlayer {
                player_id: read_u8(cursor)?,
                spectated_player_id: read_i16(cursor)?,
            }),
            MessageId::SyncItemDespawn => Ok(Self::SyncItemDespawn {
                item_id: read_i16(cursor)?,
            }),
            MessageId::ItemUseSound => Ok(Self::ItemUseSound {
                player_id: read_u8(cursor)?,
            }),
            MessageId::NpcDebuffDamage => Ok(Self::NpcDebuffDamage {
                npc_id: read_u8(cursor)?,
                damage: read_i16(cursor)?,
            }),
            MessageId::Ping => Ok(Self::Ping),
            MessageId::SyncChestSize => Ok(Self::SyncChestSize {
                chest_id: read_i16(cursor)?,
                max_items: read_u16(cursor)?,
            }),
            MessageId::TeLeashedEntityAnchorPlaceItem => Ok(Self::TeLeashedEntityAnchorPlaceItem {
                tile_x: read_i16(cursor)?,
                tile_y: read_i16(cursor)?,
                item_type: read_i16(cursor)?,
            }),
            MessageId::TeamChangeFromUi => Ok(Self::TeamChangeFromUi {
                player_id: read_u8(cursor)?,
                team: read_u8(cursor)?,
            }),
            MessageId::ExtraSpawnSectionLoaded => Ok(Self::ExtraSpawnSectionLoaded {
                player_id: read_u8(cursor)?,
            }),
            MessageId::RequestSection => Ok(Self::RequestSection {
                section_x: read_i16(cursor)?,
                section_y: read_i16(cursor)?,
            }),
            MessageId::ItemPosition => Ok(Self::ItemPosition {
                item_id: read_i16(cursor)?,
                position: read_vec2(cursor)?,
            }),
            MessageId::HostToken => Ok(Self::HostToken {
                token: read_7bit_string(cursor)?,
            }),
            unused_id @ (MessageId::NeverCalled
            | MessageId::Unknown15
            | MessageId::Unused25
            | MessageId::Unused26
            | MessageId::Unknown44
            | MessageId::Unknown67
            | MessageId::Unused83) => Ok(Self::Raw {
                id: unused_id,
                payload: read_remaining(cursor),
            }),
        }
    }
}

fn write_vec2(out: &mut Vec<u8>, v: [f32; 2]) {
    let _ = out.write_f32::<LittleEndian>(v[0]);
    let _ = out.write_f32::<LittleEndian>(v[1]);
}

fn read_u8(cursor: &mut Cursor<&[u8]>) -> Result<u8, ProtocolError> {
    cursor.read_u8().map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_i8(cursor: &mut Cursor<&[u8]>) -> Result<i8, ProtocolError> {
    cursor.read_i8().map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_bool(cursor: &mut Cursor<&[u8]>) -> Result<bool, ProtocolError> {
    Ok(read_u8(cursor)? != 0)
}

fn read_i16(cursor: &mut Cursor<&[u8]>) -> Result<i16, ProtocolError> {
    cursor
        .read_i16::<LittleEndian>()
        .map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_u16(cursor: &mut Cursor<&[u8]>) -> Result<u16, ProtocolError> {
    cursor
        .read_u16::<LittleEndian>()
        .map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_i32(cursor: &mut Cursor<&[u8]>) -> Result<i32, ProtocolError> {
    cursor
        .read_i32::<LittleEndian>()
        .map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_u32(cursor: &mut Cursor<&[u8]>) -> Result<u32, ProtocolError> {
    cursor
        .read_u32::<LittleEndian>()
        .map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_u64(cursor: &mut Cursor<&[u8]>) -> Result<u64, ProtocolError> {
    cursor
        .read_u64::<LittleEndian>()
        .map_err(|_| ProtocolError::UnexpectedEof)
}

fn read_finite_f32(cursor: &mut Cursor<&[u8]>) -> Result<f32, ProtocolError> {
    let val = cursor
        .read_f32::<LittleEndian>()
        .map_err(|_| ProtocolError::UnexpectedEof)?;
    if !val.is_finite() {
        return Err(ProtocolError::NonFiniteFloat);
    }
    Ok(val)
}

fn read_vec2(cursor: &mut Cursor<&[u8]>) -> Result<[f32; 2], ProtocolError> {
    Ok([read_finite_f32(cursor)?, read_finite_f32(cursor)?])
}

fn read_rgb(cursor: &mut Cursor<&[u8]>) -> Result<[u8; 3], ProtocolError> {
    let mut rgb = [0u8; 3];
    cursor
        .read_exact(&mut rgb)
        .map_err(|_| ProtocolError::UnexpectedEof)?;
    Ok(rgb)
}

fn read_remaining(cursor: &mut Cursor<&[u8]>) -> Vec<u8> {
    let pos = cursor.position() as usize;
    let slice = cursor.get_ref();
    let rest = slice[pos.min(slice.len())..].to_vec();
    cursor.set_position(slice.len() as u64);
    rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_id_constants_match_terraria_1_4_5_0() {
        let expected: &[(MessageId, u8)] = &[
            (MessageId::ConnectRequest, 1),
            (MessageId::Disconnect, 2),
            (MessageId::PlayerIndex, 3),
            (MessageId::PlayerInfo, 4),
            (MessageId::SyncEquipment, 5),
            (MessageId::RequestWorldData, 6),
            (MessageId::WorldData, 7),
            (MessageId::RequestTileData, 8),
            (MessageId::StatusText, 9),
            (MessageId::TileSection, 10),
            (MessageId::TileFrameSection, 11),
            (MessageId::PlayerSpawn, 12),
            (MessageId::PlayerControls, 13),
            (MessageId::PlayerActive, 14),
            (MessageId::PlayerHp, 16),
            (MessageId::TileManipulation, 17),
            (MessageId::TimeSet, 18),
            (MessageId::DoorUse, 19),
            (MessageId::TileSquare, 20),
            (MessageId::SyncItem, 21),
            (MessageId::ItemOwner, 22),
            (MessageId::SyncNpc, 23),
            (MessageId::SyncProjectile, 27),
            (MessageId::NpcStrike, 28),
            (MessageId::KillProjectile, 29),
            (MessageId::TogglePvp, 30),
            (MessageId::RequestChestOpen, 31),
            (MessageId::SyncChestItem, 32),
            (MessageId::SyncPlayerChest, 33),
            (MessageId::RequestPassword, 37),
            (MessageId::SendPassword, 38),
            (MessageId::PlayerMana, 42),
            (MessageId::PlayerBuffs, 50),
            (MessageId::AddPlayerBuffPvP, 55),
            (MessageId::ClientUuid, 68),
            (MessageId::CombatTextInt, 81),
            (MessageId::NetModules, 82),
            (MessageId::PlayerHurtV2, 117),
            (MessageId::PlayerDeathV2, 118),
            (MessageId::CombatTextString, 119),
            (MessageId::FinishedConnectingToServer, 129),
            (MessageId::SyncLoadout, 147),
            (MessageId::Ping, 154),
            (MessageId::HostToken, 161),
        ];

        for &(id, num) in expected {
            assert_eq!(id.as_u8(), num);
            assert_eq!(MessageId::from_u8(num), Some(id));
        }
        assert_eq!(TERRARIA_CUR_RELEASE, 315);
        assert_eq!(TERRARIA_VERSION_STRING, "Terraria315");
        assert_eq!(TERRARIA_MESSAGE_ID_COUNT, 162);
    }

    #[test]
    fn test_all_162_message_ids_exhaustive_lookup_and_roundtrip() {
        let mut seen_names = std::collections::HashSet::new();
        for raw in 0u8..=161 {
            let id = MessageId::from_u8(raw)
                .unwrap_or_else(|| panic!("MessageId {raw} must exist in Terraria 1.4.5.0"));
            assert_eq!(id.as_u8(), raw);
            let name = id.canonical_name();
            assert!(!name.is_empty(), "MessageId {raw} must have canonical name");
            assert!(
                seen_names.insert(name),
                "Duplicate canonical name {name} at MessageId {raw}"
            );
        }
        assert_eq!(seen_names.len(), TERRARIA_MESSAGE_ID_COUNT);
        for raw in 162u8..=255 {
            assert_eq!(
                MessageId::from_u8(raw),
                None,
                "ID {raw} must be None beyond 161"
            );
        }
        assert_eq!(MessageId::NeverCalled.canonical_name(), "NeverCalled");
        assert_eq!(MessageId::ConnectRequest.canonical_name(), "Hello");
        assert_eq!(MessageId::CombatTextInt.canonical_name(), "CombatTextInt");
        assert_eq!(
            MessageId::CombatTextString.canonical_name(),
            "CombatTextString"
        );
        assert_eq!(MessageId::Ping.canonical_name(), "Ping");
        assert_eq!(MessageId::HostToken.canonical_name(), "HostToken");

        // Verify all 7 genuinely unused/no-op MessageIDs round-trip losslessly via TerrariaPacket::Raw
        let expected_unused: [u8; 7] = [0, 15, 25, 26, 44, 67, 83];
        let mut unused_found = Vec::new();
        for raw in 0u8..=161 {
            let id = MessageId::from_u8(raw).unwrap();
            if is_unused_message_id(id) {
                unused_found.push(raw);
                let sample_payload = vec![raw, 0xAA, 0x55, raw.wrapping_mul(3)];
                let raw_pkt = TerrariaPacket::Raw {
                    id,
                    payload: sample_payload,
                };
                let frame = raw_pkt.encode_frame();
                let (decoded, consumed) = TerrariaPacket::decode_frame(&frame)
                    .unwrap_or_else(|e| panic!("Raw MessageID {raw} failed decode: {e}"));
                assert_eq!(consumed, frame.len());
                assert_eq!(decoded, raw_pkt);
            }
        }
        assert_eq!(unused_found.as_slice(), &expected_unused);
        assert_eq!(
            TERRARIA_MESSAGE_ID_COUNT - unused_found.len(),
            TERRARIA_ACTIVE_MESSAGE_ID_COUNT
        );
    }

    #[test]
    fn test_7bit_string_encoding_short_long_and_unicode() {
        for sample in [
            "",
            "Terraria315",
            &"A".repeat(127),
            &"B".repeat(128),
            &"C".repeat(16_384),
            "Terraria ★ 世界 1.4.5.0",
        ] {
            let mut buf = Vec::new();
            write_7bit_string(&mut buf, sample);
            let mut cursor = Cursor::new(buf.as_slice());
            let decoded = read_7bit_string(&mut cursor).expect("7-bit string roundtrip");
            assert_eq!(decoded, sample);
            assert_eq!(cursor.position() as usize, buf.len());
        }

        // Verify exact wire bytes for "Terraria315" (11 bytes -> 0x0B prefix)
        let mut wire = Vec::new();
        write_7bit_string(&mut wire, TERRARIA_VERSION_STRING);
        assert_eq!(wire[0], 11);
        assert_eq!(&wire[1..], b"Terraria315");
    }

    #[test]
    fn test_all_terraria_packets_roundtrip() {
        let packets = vec![
            TerrariaPacket::connect_1_4_5_0(),
            TerrariaPacket::Disconnect {
                reason: NetworkText::from_key(
                    "CLI.KickMessage",
                    vec![NetworkText::literal("Invalid version")],
                ),
            },
            TerrariaPacket::PlayerIndex {
                player_id: 2,
                server_wants_to_run_check_bytes: true,
            },
            TerrariaPacket::PlayerInfo {
                player_id: 2,
                skin_variant: 4,
                voice_variant: 1,
                voice_pitch_offset: -0.15,
                hair: 17,
                name: "GuideHero".to_string(),
                hair_dye: 1,
                hide_visuals: 0x0F,
                hide_visuals2: 0x03,
                hide_misc: 0x01,
                hair_color: [215, 90, 55],
                skin_color: [255, 195, 160],
                eye_color: [65, 120, 210],
                shirt_color: [175, 165, 140],
                under_shirt_color: [160, 180, 215],
                pants_color: [110, 95, 80],
                shoe_color: [75, 55, 45],
                difficulty_flags: 0x01,
                torch_flags: 0x04,
                extra_flags: 0x02,
            },
            TerrariaPacket::SyncEquipment {
                player_id: 2,
                slot: 0,
                stack: 1,
                prefix: 81,
                net_id: 4956,
                flags: 0x01,
            },
            TerrariaPacket::RequestWorldData,
            TerrariaPacket::WorldData {
                time: 27_000,
                day_and_moon_info: 0x01,
                moon_phase: 3,
                max_tiles_x: 8400,
                max_tiles_y: 2400,
                spawn_x: 4200,
                spawn_y: 650,
                world_surface: 720,
                rock_layer: 1050,
                world_id: 987_654_321,
                world_name: "TerraPrime 1.4.5".to_string(),
                game_mode: 2,
                world_unique_id: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
                world_generator_version: 1_450_000,
                moon_type: 1,
                tree_bg: [2, 3, 1, 0],
                corrupt_bg: 1,
                jungle_bg: 0,
                snow_bg: 3,
                hallow_bg: 2,
                crimson_bg: 1,
                desert_bg: 1,
                ocean_bg: 2,
                mushroom_bg: 1,
                underworld_bg: 2,
                ice_back_style: 1,
                jungle_back_style: 2,
                hell_back_style: 3,
                wind_speed_target: 0.35,
                cloud_count: 18,
                tree_x: [2000, 4000, 6000],
                tree_style: [0, 1, 2, 3],
                cave_back_x: [1800, 3900, 6100],
                cave_back_style: [1, 2, 3, 4],
                tree_tops: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
                rain_intensity: 0.25,
                world_flags: [0x7F, 0x15, 0x09, 0x04, 0x01, 0x02, 0x10, 0x20, 0x40, 0x80],
                sundial_cooldown: 4,
                moondial_cooldown: 2,
                ore_tiers: [7, 6, 9, 8, 107, 108, 111],
                invasion_type: 1,
                lobby_id: 0xDEAD_BEEF_CAFE_BABE,
                sandstorm_severity: 0.5,
                extra_spawn_points: vec![(3200, 640), (5200, 660)],
            },
            TerrariaPacket::RequestTileData {
                spawn_x: 4200,
                spawn_y: 650,
                team: 2,
            },
            TerrariaPacket::StatusText {
                status_max: 100,
                text: NetworkText::literal("Receiving tile data: 50%"),
                flags: 1,
            },
            TerrariaPacket::TileSection {
                data: vec![0x78, 0x9C, 0x01, 0x02, 0x03, 0x04],
            },
            TerrariaPacket::TileFrameSection {
                start_x: 10,
                start_y: 4,
                end_x: 15,
                end_y: 8,
            },
            TerrariaPacket::PlayerSpawn {
                player_id: 2,
                spawn_x: 4200,
                spawn_y: 650,
                respawn_timer: 0,
                number_of_deaths_pve: 3,
                number_of_deaths_pvp: 1,
                team: 2,
                context: 2,
            },
            TerrariaPacket::PlayerControls {
                player_id: 2,
                control_flags: 0x25,
                pulley_flags: 0x85,
                misc_flags: 0x41,
                sleeping_flags: 0x20,
                selected_item: 3,
                position: [67_200.5, 10_400.25],
                velocity: Some([4.5, -6.25]),
                mount_type: Some(12),
                potion_of_return: Some(([100.0, 200.0], [4200.0, 650.0])),
                net_camera_target: Some([67_216.0, 10_384.0]),
            },
            TerrariaPacket::PlayerControls {
                player_id: 1,
                control_flags: 0x01,
                pulley_flags: 0x00,
                misc_flags: 0x00,
                sleeping_flags: 0x01,
                selected_item: 0,
                position: [128.0, 256.0],
                velocity: None,
                mount_type: None,
                potion_of_return: None,
                net_camera_target: None,
            },
            TerrariaPacket::PlayerActive {
                player_id: 2,
                active: true,
            },
            TerrariaPacket::PlayerHp {
                player_id: 2,
                stat_life: 400,
                stat_life_max: 500,
            },
            TerrariaPacket::TileManipulation {
                action: 1,
                tile_x: 1200,
                tile_y: 512,
                flags1: 30,
                flags2: 2,
            },
            TerrariaPacket::TimeSet {
                day_time: false,
                time: 12_345,
                sun_mod_y: -12,
                moon_mod_y: 8,
            },
            TerrariaPacket::DoorUse {
                change_type: 0,
                tile_x: 4210,
                tile_y: 648,
                direction: 1,
            },
            TerrariaPacket::TileSquare {
                tile_x: 4200,
                tile_y: 645,
                width: 3,
                height: 3,
                change_type: 0,
                tile_data: vec![0xAA, 0xBB, 0xCC],
            },
            TerrariaPacket::SyncItem {
                item_id: 12,
                position: [3200.0, 1600.0],
                velocity: [1.5, -3.0],
                stack: 99,
                prefix: 0,
                no_delay: 1,
                net_id: 2,
            },
            TerrariaPacket::ItemOwner {
                item_id: 12,
                owner: 255,
                position: [3200.0, 1600.0],
            },
            TerrariaPacket::SyncNpc {
                npc_id: 7,
                position: [8000.0, 2400.0],
                velocity: [-2.0, 0.5],
                target: 2,
                flags1: 0x01 | (1 << 2) | (1 << 4) | (1 << 5),
                flags2: 0x01 | 0x02 | 0x04,
                ai: [Some(1.0), None, Some(-45.5), Some(3.0)],
                net_id: 4, // Eye of Cthulhu
                player_count: Some(3),
                strength_multiplier: Some(1.35),
                life: Some(2800),
                release_owner: Some(2),
            },
            TerrariaPacket::SyncNpc {
                npc_id: 8,
                position: [900.0, 300.0],
                velocity: [0.0, 0.0],
                target: 0,
                flags1: 0x80, // lifeMax set (life: None)
                flags2: 0x00,
                ai: [None, None, None, None],
                net_id: 1,
                player_count: None,
                strength_multiplier: None,
                life: None,
                release_owner: None,
            },
            TerrariaPacket::SyncProjectile {
                identity: 45,
                position: [1024.0, 512.0],
                velocity: [12.0, -4.0],
                owner: 2,
                proj_type: 14,
                ai: [Some(0.5), None, Some(2.25)],
                banner_id: Some(7),
                damage: Some(42),
                knockback: Some(3.5),
                original_damage: Some(38),
                uuid: Some(901),
            },
            TerrariaPacket::NpcStrike {
                npc_id: 7,
                damage: 88,
                knockback: 4.5,
                hit_direction: 2,
                crit: true,
            },
            TerrariaPacket::KillProjectile {
                identity: 45,
                owner: 2,
            },
            TerrariaPacket::TogglePvp {
                player_id: 2,
                pvp: true,
            },
            TerrariaPacket::RequestChestOpen {
                tile_x: 4195,
                tile_y: 650,
            },
            TerrariaPacket::SyncChestItem {
                chest_id: 3,
                slot: 14,
                stack: 25,
                prefix: 0,
                net_id: 28,
            },
            TerrariaPacket::SyncPlayerChest {
                chest_id: 3,
                chest_x: 4195,
                chest_y: 650,
                name: Some("Boss Loot".to_string()),
            },
            TerrariaPacket::SyncPlayerChest {
                chest_id: -1,
                chest_x: 0,
                chest_y: 0,
                name: None,
            },
            TerrariaPacket::RequestPassword,
            TerrariaPacket::SendPassword {
                password: "terraria-1450-secret".to_string(),
            },
            TerrariaPacket::PlayerMana {
                player_id: 2,
                stat_mana: 180,
                stat_mana_max: 200,
            },
            TerrariaPacket::PlayerBuffs {
                player_id: 2,
                buffs: vec![2, 5, 114, 215],
            },
            TerrariaPacket::AddPlayerBuffPvP {
                player_id: 2,
                buff_type: 2, // Regeneration
                time_ticks: 18_000,
            },
            TerrariaPacket::ClientUuid {
                uuid: "11223344-5566-4777-8888-99aabbccddee".to_string(),
            },
            TerrariaPacket::NetModules {
                module_id: 1, // NetTextModule
                data: vec![0, 5, b'H', b'e', b'l', b'l', b'o'],
            },
            TerrariaPacket::PlayerHurtV2 {
                player_id: 2,
                reason: PlayerDeathReason {
                    source_npc_index: Some(7),
                    source_other_index: None,
                    custom_reason: Some("slain by Eye of Cthulhu".to_string()),
                    ..PlayerDeathReason::default()
                },
                damage: 34,
                hit_direction: 0,
                flags: 0x01,
                cooldown_counter: -1,
            },
            TerrariaPacket::PlayerDeathV2 {
                player_id: 2,
                reason: PlayerDeathReason {
                    source_player_index: Some(1),
                    source_item_type: Some(4956),
                    source_item_prefix: Some(81),
                    ..PlayerDeathReason::default()
                },
                damage: 512,
                hit_direction: 2,
                pvp: true,
            },
            TerrariaPacket::CombatTextInt {
                position: [1200.0, 640.0],
                color: [255, 120, 70],
                amount: 147,
            },
            TerrariaPacket::CombatTextString {
                position: [1240.0, 620.0],
                color: [100, 255, 180],
                text: NetworkText::literal("CRITICAL!"),
            },
            TerrariaPacket::FinishedConnectingToServer,
            TerrariaPacket::SyncLoadout {
                player_id: 2,
                loadout_index: 1,
                accessory_visibility: 0x03FF,
            },
            TerrariaPacket::Ping,
            TerrariaPacket::Raw {
                id: MessageId::Unused83,
                payload: vec![0xDE, 0xAD, 0xBE, 0xEF],
            },
        ];

        for pkt in packets {
            let frame = pkt.encode_frame();
            let declared_len = u16::from_le_bytes([frame[0], frame[1]]) as usize;
            assert_eq!(declared_len, frame.len());
            assert_eq!(frame[2], pkt.message_id().as_u8());

            let (decoded, consumed) =
                TerrariaPacket::decode_frame(&frame).expect("valid frame decodes");
            assert_eq!(consumed, frame.len());
            assert_eq!(decoded, pkt);
        }
    }

    #[test]
    fn test_fragmented_stream_and_back_to_back_frames() {
        let p1 = TerrariaPacket::connect_1_4_5_0();
        let p2 = TerrariaPacket::SyncLoadout {
            player_id: 0,
            loadout_index: 2,
            accessory_visibility: 0x0015,
        };
        let f1 = p1.encode_frame();
        let f2 = p2.encode_frame();

        // Empty and 1-byte buffers return Incomplete
        assert_eq!(
            TerrariaPacket::decode_frame(&[]),
            Err(ProtocolError::Incomplete { needed: Some(2) })
        );
        assert_eq!(
            TerrariaPacket::decode_frame(&f1[..1]),
            Err(ProtocolError::Incomplete { needed: Some(2) })
        );

        // Every partial prefix of f1 returns Incomplete with exact total length needed
        for cut in 2..f1.len() {
            assert_eq!(
                TerrariaPacket::decode_frame(&f1[..cut]),
                Err(ProtocolError::Incomplete {
                    needed: Some(f1.len())
                })
            );
        }

        // Back-to-back stream decodes both packets cleanly
        let mut stream = Vec::new();
        stream.extend_from_slice(&f1);
        stream.extend_from_slice(&f2);

        let (d1, c1) = TerrariaPacket::decode_frame(&stream).unwrap();
        assert_eq!(d1, p1);
        assert_eq!(c1, f1.len());

        let (d2, c2) = TerrariaPacket::decode_frame(&stream[c1..]).unwrap();
        assert_eq!(d2, p2);
        assert_eq!(c2, f2.len());
    }

    #[test]
    fn test_invalid_truncated_and_malformed_frames_rejected() {
        // Frame length < 3 is rejected
        assert_eq!(
            TerrariaPacket::decode_frame(&[0, 0, 1]),
            Err(ProtocolError::InvalidFrameLength(0))
        );
        assert_eq!(
            TerrariaPacket::decode_frame(&[2, 0, 1]),
            Err(ProtocolError::InvalidFrameLength(2))
        );

        // Unknown message ID is rejected
        assert_eq!(
            TerrariaPacket::decode_frame(&[3, 0, 250]),
            Err(ProtocolError::UnknownMessageId(250))
        );

        // Truncated payload inside declared frame length is rejected
        let truncated_hp = [5u8, 0, MessageId::PlayerHp.as_u8(), 0, 100]; // missing 3 bytes
        assert_eq!(
            TerrariaPacket::decode_frame(&truncated_hp),
            Err(ProtocolError::UnexpectedEof)
        );

        // Trailing garbage bytes inside declared frame length are rejected
        let mut extra = TerrariaPacket::RequestWorldData.encode_frame();
        extra.push(0x99);
        let new_len = (extra.len() as u16).to_le_bytes();
        extra[0] = new_len[0];
        extra[1] = new_len[1];
        assert_eq!(
            TerrariaPacket::decode_frame(&extra),
            Err(ProtocolError::TrailingBytes(1))
        );

        // Non-finite floats in payload are rejected
        let nan_pkt = TerrariaPacket::CombatTextInt {
            position: [f32::NAN, 100.0],
            color: [255, 0, 0],
            amount: 50,
        };
        let nan_frame = nan_pkt.encode_frame();
        assert_eq!(
            TerrariaPacket::decode_frame(&nan_frame),
            Err(ProtocolError::NonFiniteFloat)
        );
    }

    #[test]
    fn test_tile_section_deflate_rle_and_world_map_roundtrip() {
        let world = WorldMap::new(64, 64);

        // Fill ground layer with dirt + stone walls to exercise >255-tile RLE runs
        for y in 20..56 {
            for x in 4..60 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 0; // Dirt
                t.wall_id = 2; // Dirt Wall
                world.set_tile(TilePos::new(x, y), t);
            }
        }

        // High tile ID (>255) + frame-important torch + chest + slopes + wires + paints + coatings + 4 liquids
        let mut torch = Tile::EMPTY;
        torch.set_active(true);
        torch.tile_id = 4; // Frame-important Torch
        torch.frame_x = 22;
        torch.frame_y = 44;
        torch.tile_color = 15;
        torch.wall_id = 311; // High wall ID (>255)
        torch.wall_color = 9;
        torch.set_wire_red(true);
        torch.set_wire_green(true);
        torch.set_wire_blue(true);
        torch.set_wire_yellow(true);
        torch.set_actuator(true);
        torch.set_in_active(true);
        torch.set_invisible_block(true);
        torch.set_fullbright_wall(true);
        world.set_tile(TilePos::new(10, 19), torch);

        let mut high_tile = Tile::EMPTY;
        high_tile.set_active(true);
        high_tile.tile_id = 701; // >255 frame-important tile
        high_tile.frame_x = 18;
        high_tile.frame_y = 36;
        high_tile.set_slope(SlopeType::SlopeDownLeft);
        high_tile.set_fullbright_block(true);
        high_tile.set_invisible_wall(true);
        world.set_tile(TilePos::new(11, 19), high_tile);

        for (dx, (liq, amt)) in [
            (LiquidType::Water, 200u8),
            (LiquidType::Lava, 150u8),
            (LiquidType::Honey, 100u8),
            (LiquidType::Shimmer, 255u8),
        ]
        .into_iter()
        .enumerate()
        {
            let mut pool = Tile::EMPTY;
            pool.set_liquid(liq, amt);
            world.set_tile(TilePos::new(12 + dx as i32, 19), pool);
        }

        let block = TileSectionBlock::from_world_map(&world, 4, 16, 56, 40)
            .expect("extract section from WorldMap");
        let compressed = block
            .encode_tile_section_payload()
            .expect("raw-Deflate encode");
        assert!(
            compressed.len() < 256,
            "RLE + raw-Deflate must compress 2240 tiles tightly, got {} bytes",
            compressed.len()
        );

        // Wrap in MessageID 10 TCP frame and decode end-to-end
        let pkt = block.to_packet().expect("to TileSection packet");
        let frame = pkt.encode_frame();
        let (decoded_pkt, consumed) = TerrariaPacket::decode_frame(&frame).unwrap();
        assert_eq!(consumed, frame.len());
        let decoded_block = TileSectionBlock::from_packet(&decoded_pkt)
            .expect("raw-Deflate decode from TileSection packet");
        assert_eq!(decoded_block.start_x, 4);
        assert_eq!(decoded_block.start_y, 16);
        assert_eq!(decoded_block.width, 56);
        assert_eq!(decoded_block.height, 40);

        let target_world = WorldMap::new(64, 64);
        let written = decoded_block.apply_to_world_map(&target_world);
        assert_eq!(written, 56 * 40);

        assert_eq!(target_world.get_tile(TilePos::new(10, 19)), Some(torch));
        assert_eq!(target_world.get_tile(TilePos::new(11, 19)), Some(high_tile));
        assert_eq!(
            target_world
                .get_tile(TilePos::new(12, 19))
                .unwrap()
                .liquid(),
            (LiquidType::Water, 200)
        );
        assert_eq!(
            target_world
                .get_tile(TilePos::new(13, 19))
                .unwrap()
                .liquid(),
            (LiquidType::Lava, 150)
        );
        assert_eq!(
            target_world
                .get_tile(TilePos::new(14, 19))
                .unwrap()
                .liquid(),
            (LiquidType::Honey, 100)
        );
        assert_eq!(
            target_world
                .get_tile(TilePos::new(15, 19))
                .unwrap()
                .liquid(),
            (LiquidType::Shimmer, 255)
        );

        let dirt_sample = target_world.get_tile(TilePos::new(35, 40)).unwrap();
        assert!(dirt_sample.is_active());
        assert_eq!(dirt_sample.tile_id, 0);
        assert_eq!(dirt_sample.wall_id, 2);

        // Corrupt Deflate payload is cleanly rejected
        assert!(matches!(
            TileSectionBlock::decode_tile_section_payload(&[0xFF, 0x00, 0x11, 0x22]),
            Err(ProtocolError::Compression(_))
        ));
    }

    #[test]
    fn test_net_text_module_chat_roundtrip() {
        let c2s = TerrariaPacket::chat_client_say("Hello Terraria 1.4.5.0!");
        let frame = c2s.encode_frame();
        let (decoded, _) = TerrariaPacket::decode_frame(&frame).unwrap();
        match decoded {
            TerrariaPacket::NetModules { module_id, data } => {
                assert_eq!(module_id, NET_MODULE_TEXT);
                let (cmd, text) = decode_client_chat_module(&data).unwrap();
                assert_eq!(cmd, "Say");
                assert_eq!(text, "Hello Terraria 1.4.5.0!");
            }
            other => panic!("unexpected packet: {other:?}"),
        }

        let s2c = TerrariaPacket::chat_server_broadcast(
            2,
            NetworkText::literal("Welcome adventurer"),
            [255, 240, 20],
        );
        let frame = s2c.encode_frame();
        let (decoded, _) = TerrariaPacket::decode_frame(&frame).unwrap();
        match decoded {
            TerrariaPacket::NetModules { module_id, data } => {
                assert_eq!(module_id, NET_MODULE_TEXT);
                let (author, text, color) = decode_server_chat_module(&data).unwrap();
                assert_eq!(author, 2);
                assert_eq!(text, NetworkText::literal("Welcome adventurer"));
                assert_eq!(color, [255, 240, 20]);
            }
            other => panic!("unexpected packet: {other:?}"),
        }
    }

    #[test]
    fn test_expanded_34_typed_terraria_1_4_5_0_packets_roundtrip() {
        let packets = vec![
            TerrariaPacket::ChestUpdates {
                action: 0,
                tile_x: 420,
                tile_y: 210,
                style: 1,
                chest_id: 7,
            },
            TerrariaPacket::PlayerHeal {
                player_id: 2,
                heal_amount: 150,
            },
            TerrariaPacket::SyncPlayerZone {
                player_id: 2,
                zone_flags: [0x15, 0x2A, 0x44, 0x81, 0x03, 0x05],
            },
            TerrariaPacket::SyncTalkNpc {
                player_id: 2,
                npc_index: 18,
            },
            TerrariaPacket::TeamChange {
                player_id: 2,
                team: 3,
            },
            TerrariaPacket::LiquidUpdate {
                tile_x: 312,
                tile_y: 145,
                liquid_amount: 224,
                liquid_type: 3, // Shimmer
            },
            TerrariaPacket::InitialSpawn,
            TerrariaPacket::AddNpcBuff {
                npc_id: 14,
                buff_type: 24, // On Fire!
                time_ticks: 360,
            },
            TerrariaPacket::NpcBuffs {
                npc_id: 14,
                buffs: vec![(24, 360), (39, 180), (69, 600)],
            },
            TerrariaPacket::HitSwitch {
                tile_x: 1024,
                tile_y: 512,
            },
            TerrariaPacket::SpawnBossUseLicenseStartEvent {
                player_id: 0,
                event_or_boss_type: 4, // Eye of Cthulhu
            },
            TerrariaPacket::SyncTilePaintOrCoating {
                tile_x: 80,
                tile_y: 42,
                color: 13,
                coat_type: 0,
            },
            TerrariaPacket::SyncWallPaintOrCoating {
                tile_x: 80,
                tile_y: 42,
                color: 1,
                coat_type: 1, // Illuminant coating
            },
            TerrariaPacket::TeleportEntity {
                flags: 0x09, // NPC + extra_info
                target_id: 2,
                position: [1280.5, 640.25],
                style: 4,
                extra_info: Some(42),
            },
            TerrariaPacket::TeleportEntity {
                flags: 0x00, // Player, no extra_info
                target_id: 0,
                position: [512.0, 256.0],
                style: 1,
                extra_info: None,
            },
            TerrariaPacket::ChestName {
                chest_id: 7,
                tile_x: 420,
                tile_y: 210,
                name: "Hardmode Ores".to_string(),
            },
            TerrariaPacket::BugCatching {
                npc_id: 19,
                player_id: 2,
            },
            TerrariaPacket::BugReleasing {
                x: 6400,
                y: 3200,
                npc_type: 355, // Firefly
                style: 0,
            },
            TerrariaPacket::TravelMerchantItems {
                items: vec![2214, 2215, 2216, 2266, 2269, 3118],
            },
            TerrariaPacket::AnglerQuest {
                quest_index: 12,
                completed: true,
            },
            TerrariaPacket::InvasionProgressReport {
                progress: 65,
                max_progress: 120,
                icon: 1,
                wave: 0,
            },
            TerrariaPacket::PlaceObject {
                tile_x: 300,
                tile_y: 120,
                tile_type: 18,
                style: 0,
                alternate: 1,
                random: -1,
                direction: true,
            },
            TerrariaPacket::SyncEmoteBubble {
                emote_id: 77,
                anchor_type: 1,
                details: Some(EmoteBubbleDetails {
                    entity_id: 2,
                    lifetime_ticks: 360,
                    emote: 15,
                    metadata: None,
                }),
            },
            TerrariaPacket::UpdateTowerShieldStrengths {
                solar_shield: 100,
                vortex_shield: 75,
                nebula_shield: 50,
                stardust_shield: 0,
            },
            TerrariaPacket::SpecialFx {
                fx_type: 1,
                tile_x: 500,
                tile_y: 220,
                height: 12,
                gore_id: 910,
                extra: 0,
            },
            TerrariaPacket::CrystalInvasionStart {
                tile_x: 640,
                tile_y: 300,
            },
            TerrariaPacket::SyncTilePicking {
                player_id: 2,
                tile_x: 50,
                tile_y: 30,
                pick_damage: 45,
            },
            TerrariaPacket::DeadPlayer { player_id: 3 },
            TerrariaPacket::ShimmerActions {
                action: 1,
                position: Some([2048.0, 1024.0]),
                amount: Some(10_000),
            },
            TerrariaPacket::ItemUseSound { player_id: 2 },
            TerrariaPacket::NpcDebuffDamage {
                npc_id: 14,
                damage: 24,
            },
            TerrariaPacket::SyncChestSize {
                chest_id: 7,
                max_items: 40,
            },
            TerrariaPacket::RequestSection {
                section_x: 2,
                section_y: 1,
            },
            TerrariaPacket::ItemPosition {
                item_id: 33,
                position: [912.5, 480.75],
            },
            TerrariaPacket::HostToken {
                token: "terraria-1450-host-secret".to_string(),
            },
        ];

        // Verify 34 distinct newly-typed MessageIDs round-trip cleanly (76 typed total >= 70)
        let mut distinct_ids = std::collections::HashSet::new();
        for pkt in packets {
            distinct_ids.insert(pkt.message_id());
            let frame = pkt.encode_frame();
            let declared_len = u16::from_le_bytes([frame[0], frame[1]]) as usize;
            assert_eq!(declared_len, frame.len());
            assert_eq!(frame[2], pkt.message_id().as_u8());

            let (decoded, consumed) =
                TerrariaPacket::decode_frame(&frame).expect("newly typed frame must decode");
            assert_eq!(consumed, frame.len());
            assert_eq!(decoded, pkt);
        }
        assert_eq!(distinct_ids.len(), 34);
    }

    #[test]
    fn test_100_percent_active_155_message_ids_typed_and_7_unused_raw() {
        let all_active_packets = vec![
            // 1..=24
            TerrariaPacket::connect_1_4_5_0(),
            TerrariaPacket::Disconnect {
                reason: NetworkText::literal("Bye"),
            },
            TerrariaPacket::PlayerIndex {
                player_id: 1,
                server_wants_to_run_check_bytes: false,
            },
            TerrariaPacket::PlayerInfo {
                player_id: 1,
                skin_variant: 0,
                voice_variant: 1,
                voice_pitch_offset: 0.0,
                hair: 5,
                name: "TerraTester".to_string(),
                hair_dye: 0,
                hide_visuals: 0,
                hide_visuals2: 0,
                hide_misc: 0,
                hair_color: [200, 100, 50],
                skin_color: [255, 210, 180],
                eye_color: [50, 120, 220],
                shirt_color: [100, 150, 200],
                under_shirt_color: [90, 90, 90],
                pants_color: [80, 60, 40],
                shoe_color: [40, 30, 20],
                difficulty_flags: 0,
                torch_flags: 0,
                extra_flags: 0,
            },
            TerrariaPacket::SyncEquipment {
                player_id: 1,
                slot: 0,
                stack: 1,
                prefix: 81,
                net_id: 4956,
                flags: 0,
            },
            TerrariaPacket::RequestWorldData,
            TerrariaPacket::WorldData {
                time: 13_500,
                day_and_moon_info: 1,
                moon_phase: 0,
                max_tiles_x: 4200,
                max_tiles_y: 1200,
                spawn_x: 2100,
                spawn_y: 350,
                world_surface: 400,
                rock_layer: 600,
                world_id: 315,
                world_name: "ParityWorld".to_string(),
                game_mode: 0,
                world_unique_id: [7; 16],
                world_generator_version: 315,
                moon_type: 0,
                tree_bg: [0; 4],
                corrupt_bg: 0,
                jungle_bg: 0,
                snow_bg: 0,
                hallow_bg: 0,
                crimson_bg: 0,
                desert_bg: 0,
                ocean_bg: 0,
                mushroom_bg: 0,
                underworld_bg: 0,
                ice_back_style: 0,
                jungle_back_style: 0,
                hell_back_style: 0,
                wind_speed_target: 0.1,
                cloud_count: 10,
                tree_x: [1000, 2000, 3000],
                tree_style: [0, 1, 2, 3],
                cave_back_x: [1000, 2000, 3000],
                cave_back_style: [0, 1, 2, 3],
                tree_tops: [0; 13],
                rain_intensity: 0.0,
                world_flags: [0; 10],
                sundial_cooldown: 0,
                moondial_cooldown: 0,
                ore_tiers: [7, 6, 9, 8, 107, 108, 111],
                invasion_type: 0,
                lobby_id: 0,
                sandstorm_severity: 0.0,
                extra_spawn_points: vec![],
            },
            TerrariaPacket::RequestTileData {
                spawn_x: 2100,
                spawn_y: 350,
                team: 0,
            },
            TerrariaPacket::StatusText {
                status_max: 10,
                text: NetworkText::literal("Loading"),
                flags: 0,
            },
            TerrariaPacket::TileSection {
                data: vec![1, 2, 3],
            },
            TerrariaPacket::TileFrameSection {
                start_x: 0,
                start_y: 0,
                end_x: 1,
                end_y: 1,
            },
            TerrariaPacket::PlayerSpawn {
                player_id: 1,
                spawn_x: 100,
                spawn_y: 100,
                respawn_timer: 0,
                number_of_deaths_pve: 0,
                number_of_deaths_pvp: 0,
                team: 0,
                context: 1,
            },
            TerrariaPacket::PlayerControls {
                player_id: 1,
                control_flags: 0,
                pulley_flags: 0,
                misc_flags: 0,
                sleeping_flags: 0,
                selected_item: 0,
                position: [160.0, 320.0],
                velocity: None,
                mount_type: None,
                potion_of_return: None,
                net_camera_target: None,
            },
            TerrariaPacket::PlayerActive {
                player_id: 1,
                active: true,
            },
            TerrariaPacket::PlayerHp {
                player_id: 1,
                stat_life: 100,
                stat_life_max: 100,
            },
            TerrariaPacket::TileManipulation {
                action: 1,
                tile_x: 50,
                tile_y: 50,
                flags1: 1,
                flags2: 0,
            },
            TerrariaPacket::TimeSet {
                day_time: true,
                time: 27_000,
                sun_mod_y: 0,
                moon_mod_y: 0,
            },
            TerrariaPacket::DoorUse {
                change_type: 0,
                tile_x: 51,
                tile_y: 50,
                direction: 1,
            },
            TerrariaPacket::TileSquare {
                tile_x: 50,
                tile_y: 50,
                width: 1,
                height: 1,
                change_type: 0,
                tile_data: vec![0x01],
            },
            TerrariaPacket::SyncItem {
                item_id: 1,
                position: [10.0, 20.0],
                velocity: [0.5, -1.0],
                stack: 5,
                prefix: 0,
                no_delay: 0,
                net_id: 2,
            },
            TerrariaPacket::ItemOwner {
                item_id: 1,
                owner: 1,
                position: [10.0, 20.0],
            },
            TerrariaPacket::SyncNpc {
                npc_id: 1,
                position: [200.0, 300.0],
                velocity: [1.0, 0.0],
                target: 0,
                flags1: 0x80,
                flags2: 0,
                ai: [None, None, None, None],
                net_id: 1,
                player_count: None,
                strength_multiplier: None,
                life: None,
                release_owner: None,
            },
            TerrariaPacket::UnusedMeleeStrike {
                npc_id: 1,
                player_id: 0,
            },
            // 27..=43
            TerrariaPacket::SyncProjectile {
                identity: 1,
                position: [10.0, 20.0],
                velocity: [3.0, 4.0],
                owner: 1,
                proj_type: 1,
                ai: [None, None, None],
                banner_id: None,
                damage: Some(15),
                knockback: None,
                original_damage: None,
                uuid: None,
            },
            TerrariaPacket::NpcStrike {
                npc_id: 1,
                damage: 20,
                knockback: 2.0,
                hit_direction: 1,
                crit: false,
            },
            TerrariaPacket::KillProjectile {
                identity: 1,
                owner: 1,
            },
            TerrariaPacket::TogglePvp {
                player_id: 1,
                pvp: false,
            },
            TerrariaPacket::RequestChestOpen {
                tile_x: 20,
                tile_y: 30,
            },
            TerrariaPacket::SyncChestItem {
                chest_id: 0,
                slot: 0,
                stack: 10,
                prefix: 0,
                net_id: 9,
            },
            TerrariaPacket::SyncPlayerChest {
                chest_id: 0,
                chest_x: 20,
                chest_y: 30,
                name: None,
            },
            TerrariaPacket::ChestUpdates {
                action: 0,
                tile_x: 20,
                tile_y: 30,
                style: 0,
                chest_id: 0,
            },
            TerrariaPacket::PlayerHeal {
                player_id: 1,
                heal_amount: 50,
            },
            TerrariaPacket::SyncPlayerZone {
                player_id: 1,
                zone_flags: [1, 2, 3, 4, 5, 6],
            },
            TerrariaPacket::RequestPassword,
            TerrariaPacket::SendPassword {
                password: "pw".to_string(),
            },
            TerrariaPacket::ReleaseItemOwnership { item_id: 42 },
            TerrariaPacket::SyncTalkNpc {
                player_id: 1,
                npc_index: 3,
            },
            TerrariaPacket::ItemRotationAndAnimation {
                player_id: 1,
                item_rotation: 1.25,
                item_animation: 18,
            },
            TerrariaPacket::PlayerMana {
                player_id: 1,
                stat_mana: 120,
                stat_mana_max: 200,
            },
            TerrariaPacket::ManaEffect {
                player_id: 1,
                mana_amount: 100,
            },
            // 45..=59
            TerrariaPacket::TeamChange {
                player_id: 1,
                team: 2,
            },
            TerrariaPacket::OpenSignRequest {
                tile_x: 120,
                tile_y: 80,
            },
            TerrariaPacket::OpenSignResponse {
                sign_id: 4,
                tile_x: 120,
                tile_y: 80,
                text: "Beware the Dungeon!".to_string(),
                player_id: 1,
                sign_flags: 0x01,
            },
            TerrariaPacket::LiquidUpdate {
                tile_x: 10,
                tile_y: 10,
                liquid_amount: 128,
                liquid_type: 0,
            },
            TerrariaPacket::InitialSpawn,
            TerrariaPacket::PlayerBuffs {
                player_id: 1,
                buffs: vec![2],
            },
            TerrariaPacket::MiscDataSync {
                player_id: 1,
                misc_type: 3, // Sundial
            },
            TerrariaPacket::LockAndUnlock {
                lock_type: 1,
                tile_x: 240,
                tile_y: 180,
            },
            TerrariaPacket::AddNpcBuff {
                npc_id: 2,
                buff_type: 24,
                time_ticks: 300,
            },
            TerrariaPacket::NpcBuffs {
                npc_id: 2,
                buffs: vec![(24, 300)],
            },
            TerrariaPacket::AddPlayerBuffPvP {
                player_id: 1,
                buff_type: 2,
                time_ticks: 600,
            },
            TerrariaPacket::UniqueTownNpcInfoSyncRequest {
                npc_id: 5,
                info: None,
            },
            TerrariaPacket::UniqueTownNpcInfoSyncRequest {
                npc_id: 5,
                info: Some(("Andrew".to_string(), 2)),
            },
            TerrariaPacket::WorldBiomePercentages {
                good: 4,
                evil: 12,
                blood: 0,
            },
            TerrariaPacket::InstrumentSound {
                player_id: 1,
                note: 0.75,
            },
            TerrariaPacket::HitSwitch {
                tile_x: 10,
                tile_y: 12,
            },
            TerrariaPacket::NpcHomeUpdate {
                npc_id: 3,
                home_x: 120,
                home_y: 45,
                homeless: 0,
            },
            // 61..=82
            TerrariaPacket::SpawnBossUseLicenseStartEvent {
                player_id: 1,
                event_or_boss_type: 4,
            },
            TerrariaPacket::PlayerDodge {
                player_id: 1,
                dodge_type: 1,
            },
            TerrariaPacket::SyncTilePaintOrCoating {
                tile_x: 10,
                tile_y: 12,
                color: 5,
                coat_type: 0,
            },
            TerrariaPacket::SyncWallPaintOrCoating {
                tile_x: 10,
                tile_y: 12,
                color: 1,
                coat_type: 1,
            },
            TerrariaPacket::TeleportEntity {
                flags: 0,
                target_id: 1,
                position: [100.0, 200.0],
                style: 0,
                extra_info: None,
            },
            TerrariaPacket::PlayerHealOther {
                player_id: 1,
                heal_amount: 35,
            },
            TerrariaPacket::ClientUuid {
                uuid: "00000000-0000-4000-8000-000000000315".to_string(),
            },
            TerrariaPacket::ChestName {
                chest_id: 0,
                tile_x: 10,
                tile_y: 12,
                name: "Loot".to_string(),
            },
            TerrariaPacket::BugCatching {
                npc_id: 9,
                player_id: 1,
            },
            TerrariaPacket::BugReleasing {
                x: 100,
                y: 200,
                npc_type: 355,
                style: 0,
            },
            TerrariaPacket::TravelMerchantItems {
                items: vec![2214, 2215],
            },
            TerrariaPacket::RequestTeleportationByServer { teleport_type: 2 },
            TerrariaPacket::AnglerQuest {
                quest_index: 5,
                completed: false,
            },
            TerrariaPacket::AnglerQuestFinished,
            TerrariaPacket::QuestsCountSync {
                player_id: 1,
                angler_quests_finished: 42,
                golfer_score_accumulated: 2050,
            },
            TerrariaPacket::TemporaryAnimation {
                animation_type: 1,
                tile_type: 21,
                tile_x: 80,
                tile_y: 45,
            },
            TerrariaPacket::InvasionProgressReport {
                progress: 10,
                max_progress: 100,
                icon: 1,
                wave: 0,
            },
            TerrariaPacket::PlaceObject {
                tile_x: 10,
                tile_y: 12,
                tile_type: 18,
                style: 0,
                alternate: 0,
                random: 0,
                direction: true,
            },
            TerrariaPacket::SyncPlayerChestIndex {
                player_id: 1,
                chest_id: 7,
            },
            TerrariaPacket::CombatTextInt {
                position: [10.0, 20.0],
                color: [255, 0, 0],
                amount: 99,
            },
            TerrariaPacket::NetModules {
                module_id: NET_MODULE_TEXT,
                data: vec![1, 2, 3],
            },
            // 84..=124
            TerrariaPacket::PlayerStealth {
                player_id: 1,
                stealth: 0.35,
            },
            TerrariaPacket::QuickStackChests {
                payload: QuickStackChestsPayload::ClientSlots {
                    slots: vec![10, 14, 22],
                    smart_stack: true,
                },
            },
            TerrariaPacket::QuickStackChests {
                payload: QuickStackChestsPayload::BlockedChests {
                    chest_ids: vec![3, 12],
                },
            },
            TerrariaPacket::TileEntitySharing {
                tile_entity_id: 100,
                entity: None,
            },
            TerrariaPacket::TileEntitySharing {
                tile_entity_id: 101,
                entity: Some(TileEntityShareData {
                    entity_type: 1,
                    tile_x: 320,
                    tile_y: 180,
                    extra_data: vec![0x10, 0x20, 0x30],
                }),
            },
            TerrariaPacket::TileEntityPlacement {
                tile_x: 320,
                tile_y: 180,
                tile_entity_type: 3,
            },
            TerrariaPacket::ItemTweaker {
                item_id: 19,
                color: Some(0xFFAA_BBCC),
                damage: Some(120),
                knockback: Some(6.5),
                use_animation: Some(16),
                use_time: Some(14),
                shoot: Some(132),
                shoot_speed: Some(12.5),
                width: Some(40),
                height: Some(40),
                scale: Some(1.35),
                ammo: Some(0),
                use_ammo: Some(40),
                not_ammo: Some(true),
            },
            TerrariaPacket::ItemTweaker {
                item_id: 20,
                color: None,
                damage: Some(50),
                knockback: None,
                use_animation: None,
                use_time: None,
                shoot: None,
                shoot_speed: None,
                width: None,
                height: None,
                scale: None,
                ammo: None,
                use_ammo: None,
                not_ammo: None,
            },
            TerrariaPacket::ItemFrameTryPlacing {
                tile_x: 110,
                tile_y: 60,
                net_id: 4956,
                prefix: 81,
                stack: 1,
            },
            TerrariaPacket::InstancedItem {
                item_id: 33,
                position: [512.0, 256.0],
                velocity: [0.0, -2.5],
                stack: 1,
                prefix: 0,
                no_delay: 1,
                net_id: 3319,
            },
            TerrariaPacket::SyncEmoteBubble {
                emote_id: 1,
                anchor_type: 1,
                details: Some(EmoteBubbleDetails {
                    entity_id: 1,
                    lifetime_ticks: 180,
                    emote: 5,
                    metadata: None,
                }),
            },
            TerrariaPacket::SyncEmoteBubble {
                emote_id: 2,
                anchor_type: 255,
                details: None,
            },
            TerrariaPacket::SyncExtraValue {
                npc_index: 12,
                extra_value: 25_000,
                position: [640.0, 480.0],
            },
            TerrariaPacket::SocialHandshake {
                data: vec![0x14, 0x50, 0x03, 0x15],
            },
            TerrariaPacket::DevCommands {
                command: "/setserverping".to_string(),
                arg1: 0,
                arg2: 40.0,
                arg3: 0.0,
            },
            TerrariaPacket::MurderSomeoneElsesPortal {
                portal_owner: 2,
                portal_color_index: 1,
            },
            TerrariaPacket::TeleportPlayerThroughPortal {
                player_id: 1,
                portal_color_index: 1,
                new_position: [900.0, 300.0],
                velocity: [8.0, -4.0],
            },
            TerrariaPacket::AchievementMessageNpcKilled { npc_net_id: 398 },
            TerrariaPacket::AchievementMessageEventHappened { event_id: 14 },
            TerrariaPacket::MinionRestTargetUpdate {
                player_id: 1,
                target_position: [1024.0, 512.0],
            },
            TerrariaPacket::TeleportNpcThroughPortal {
                npc_id: 15,
                portal_color_index: 0,
                new_position: [950.0, 310.0],
                velocity: [-5.0, 2.0],
            },
            TerrariaPacket::UpdateTowerShieldStrengths {
                solar_shield: 100,
                vortex_shield: 100,
                nebula_shield: 100,
                stardust_shield: 100,
            },
            TerrariaPacket::NebulaLevelupRequest {
                player_id: 1,
                levelup_type: 173,
                origin: [1200.0, 400.0],
            },
            TerrariaPacket::MoonlordHorror {
                max_moonlord_countdown: 3600,
                moonlord_countdown: 1800,
            },
            TerrariaPacket::ShopOverride {
                slot: 3,
                item_type: 2214,
                stack: 1,
                prefix: 0,
                value: 50_000,
                flags: 1,
            },
            TerrariaPacket::GemLockToggle {
                tile_x: 400,
                tile_y: 200,
                on: true,
            },
            TerrariaPacket::PoofOfSmoke {
                packed_position: 0x0190_00C8,
            },
            TerrariaPacket::SmartTextMessage {
                color: [255, 220, 60],
                text: NetworkText::literal("Impending doom approaches..."),
                message_length_limit: -1,
            },
            TerrariaPacket::WiredCannonShot {
                damage: 300,
                knockback: 8.5,
                tile_x: 350,
                tile_y: 120,
                angle: 45,
                ammo: 929,
                player_id: 1,
            },
            TerrariaPacket::MassWireOperation {
                start_x: 100,
                start_y: 100,
                end_x: 120,
                end_y: 115,
                tool_mode: 0x05,
            },
            TerrariaPacket::MassWireOperationPay {
                item_type: 530,
                quantity: 35,
                player_id: 1,
            },
            TerrariaPacket::ToggleParty,
            TerrariaPacket::SpecialFx {
                fx_type: 1,
                tile_x: 50,
                tile_y: 60,
                height: 8,
                gore_id: 910,
                extra: 2,
            },
            TerrariaPacket::CrystalInvasionStart {
                tile_x: 200,
                tile_y: 100,
            },
            TerrariaPacket::CrystalInvasionWipeAll,
            TerrariaPacket::MinionAttackTargetUpdate {
                player_id: 1,
                minion_attack_target_npc: 17,
            },
            TerrariaPacket::CrystalInvasionSendWaitTime { time_left: 1800 },
            TerrariaPacket::PlayerHurtV2 {
                player_id: 1,
                reason: PlayerDeathReason::default(),
                damage: 25,
                hit_direction: 1,
                flags: 0,
                cooldown_counter: -1,
            },
            TerrariaPacket::PlayerDeathV2 {
                player_id: 1,
                reason: PlayerDeathReason::default(),
                damage: 999,
                hit_direction: 1,
                pvp: false,
            },
            TerrariaPacket::CombatTextString {
                position: [10.0, 20.0],
                color: [255, 255, 0],
                text: NetworkText::literal("DODGE"),
            },
            TerrariaPacket::Emoji {
                player_id: 1,
                emote_id: 42,
            },
            TerrariaPacket::TeDisplayDollDataSync {
                player_id: 1,
                tile_entity_id: 11,
                slot: 2,
                command: 0,
                data: TeDisplayDollSyncData::Item {
                    item_id: 4982,
                    stack: 1,
                    prefix: 0,
                },
            },
            TerrariaPacket::TeDisplayDollDataSync {
                player_id: 1,
                tile_entity_id: 11,
                slot: 0,
                command: 2,
                data: TeDisplayDollSyncData::Pose(4),
            },
            TerrariaPacket::RequestTileEntityInteraction {
                tile_entity_id: 11,
                player_id: 1,
            },
            TerrariaPacket::WeaponsRackTryPlacing {
                tile_x: 210,
                tile_y: 95,
                net_id: 757,
                prefix: 81,
                stack: 1,
            },
            TerrariaPacket::TeHatRackItemSync {
                player_id: 1,
                tile_entity_id: 12,
                slot: 2,
                item_id: 239,
                stack: 1,
                prefix: 0,
            },
            // 125..=161
            TerrariaPacket::SyncTilePicking {
                player_id: 1,
                tile_x: 10,
                tile_y: 12,
                pick_damage: 30,
            },
            TerrariaPacket::SyncRevengeMarker {
                unique_id: 77,
                position: [1400.0, 720.0],
                npc_net_id: 21,
                npc_hp_percent: 0.65,
                npc_type: 21,
                npc_ai_style: 3,
                coin_value: 12_500,
                base_value: 150.0,
                spawned_from_statue: false,
            },
            TerrariaPacket::RemoveRevengeMarker { unique_id: 77 },
            TerrariaPacket::LandGolfBallInCup {
                player_id: 1,
                tile_x: 310,
                tile_y: 140,
                hits: 2,
                projectile_id: 721,
            },
            TerrariaPacket::FinishedConnectingToServer,
            TerrariaPacket::FishOutNpc {
                tile_x: 420,
                tile_y: 210,
                npc_type: 618,
            },
            TerrariaPacket::TamperWithNpc {
                npc_id: 14,
                immunity: None,
            },
            TerrariaPacket::TamperWithNpc {
                npc_id: 14,
                immunity: Some((30, 1)),
            },
            TerrariaPacket::PlayLegacySound {
                position: [800.0, 400.0],
                sound_index: 2,
                style: Some(14),
                volume_scale: Some(0.85),
                pitch_offset: Some(-0.15),
            },
            TerrariaPacket::PlayLegacySound {
                position: [800.0, 400.0],
                sound_index: 4,
                style: None,
                volume_scale: None,
                pitch_offset: None,
            },
            TerrariaPacket::FoodPlatterTryPlacing {
                tile_x: 215,
                tile_y: 95,
                net_id: 4011,
                prefix: 0,
                stack: 1,
            },
            TerrariaPacket::UpdatePlayerLuckFactors {
                player_id: 1,
                ladybug_luck_time_left: 7200,
                torch_luck: 0.2,
                luck_potion: 2,
                has_garden_gnome_nearby: true,
                broken_mirror_bad_luck: false,
                equipment_based_luck_bonus: 0.05,
                coin_luck: 0.15,
                kite_luck_level: 1,
            },
            TerrariaPacket::DeadPlayer { player_id: 1 },
            TerrariaPacket::SyncCavernMonsterType {
                monster_types: [21, 31, 44, 49, 51, 60],
            },
            TerrariaPacket::RequestNpcBuffRemoval {
                npc_id: 14,
                buff_type: 24,
            },
            TerrariaPacket::ClientSyncedInventory,
            TerrariaPacket::SetCountsAsHostForGameplay {
                player_id: 0,
                counts_as_host: true,
            },
            TerrariaPacket::SetMiscEventValues {
                event_id: 0,
                value: 14_400,
            },
            TerrariaPacket::RequestLucyPopup {
                source: 2,
                variation: 3,
                velocity: [1.5, -2.0],
                position: [1200, 640],
            },
            TerrariaPacket::SyncProjectileTrackers {
                player_id: 1,
                piggy_bank: Some(TrackedProjectileRef {
                    owner_index: 1,
                    projectile_identity: 12,
                    projectile_type: 525,
                }),
                void_lens: None,
            },
            TerrariaPacket::CrystalInvasionRequestedToSkipWaitTime,
            TerrariaPacket::RequestQuestEffect,
            TerrariaPacket::SyncItemsWithShimmer {
                item_id: 24,
                position: [2048.0, 960.0],
                velocity: [0.0, -1.25],
                stack: 1,
                prefix: 0,
                no_delay: 0,
                net_id: 5335,
                shimmered: true,
                shimmer_time: 0.75,
            },
            TerrariaPacket::ShimmerActions {
                action: 0,
                position: Some([2048.0, 960.0]),
                amount: None,
            },
            TerrariaPacket::ShimmerActions {
                action: 1,
                position: Some([2048.0, 960.0]),
                amount: Some(100),
            },
            TerrariaPacket::SyncLoadout {
                player_id: 1,
                loadout_index: 0,
                accessory_visibility: 0,
            },
            TerrariaPacket::SyncItemCannotBeTakenByEnemies {
                item_id: 25,
                position: [1024.0, 512.0],
                velocity: [1.0, -3.0],
                stack: 50,
                prefix: 0,
                no_delay: 0,
                net_id: 73,
                time_left: 240,
            },
            TerrariaPacket::DeadCellsDisplayJarTryPlacing {
                tile_x: 225,
                tile_y: 95,
                net_id: 5400,
                prefix: 0,
                stack: 1,
            },
            TerrariaPacket::SpectatePlayer {
                player_id: 1,
                spectated_player_id: 0,
            },
            TerrariaPacket::SyncItemDespawn { item_id: 24 },
            TerrariaPacket::ItemUseSound { player_id: 1 },
            TerrariaPacket::NpcDebuffDamage {
                npc_id: 14,
                damage: 12,
            },
            TerrariaPacket::Ping,
            TerrariaPacket::SyncChestSize {
                chest_id: 0,
                max_items: 40,
            },
            TerrariaPacket::TeLeashedEntityAnchorPlaceItem {
                tile_x: 230,
                tile_y: 95,
                item_type: 5450,
            },
            TerrariaPacket::TeamChangeFromUi {
                player_id: 1,
                team: 4,
            },
            TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 1 },
            TerrariaPacket::RequestSection {
                section_x: 3,
                section_y: 2,
            },
            TerrariaPacket::ItemPosition {
                item_id: 24,
                position: [500.0, 250.0],
            },
            TerrariaPacket::HostToken {
                token: "host-315".to_string(),
            },
        ];

        let mut covered_active_ids = std::collections::HashSet::new();
        for pkt in all_active_packets {
            let id = pkt.message_id();
            assert!(
                !is_unused_message_id(id),
                "Active packet {id:?} must not be marked unused"
            );
            assert!(
                !matches!(pkt, TerrariaPacket::Raw { .. }),
                "Active packet {id:?} must be typed"
            );

            let frame = pkt.encode_frame();
            let declared_len = u16::from_le_bytes([frame[0], frame[1]]) as usize;
            assert_eq!(declared_len, frame.len());
            assert_eq!(frame[2], id.as_u8());

            let (decoded, consumed) = TerrariaPacket::decode_frame(&frame)
                .unwrap_or_else(|e| panic!("MessageID {} ({id:?}) decode failed: {e}", id.as_u8()));
            assert_eq!(consumed, frame.len());
            assert!(
                !matches!(decoded, TerrariaPacket::Raw { .. }),
                "MessageID {} ({id:?}) fell back to Raw instead of typed decode",
                id.as_u8()
            );
            assert_eq!(decoded, pkt);
            covered_active_ids.insert(id);
        }

        // Exhaustively verify all 162 MessageIDs: 149 typed active + 13 unused Raw = 162
        let mut unused_count = 0usize;
        for raw in 0u8..=161 {
            let id = MessageId::from_u8(raw).unwrap();
            if is_unused_message_id(id) {
                assert!(
                    !covered_active_ids.contains(&id),
                    "Unused MessageID {raw} ({id:?}) must not be in active set"
                );
                let raw_pkt = TerrariaPacket::Raw {
                    id,
                    payload: vec![raw, 0x5A, 0xA5],
                };
                let frame = raw_pkt.encode_frame();
                let (decoded, consumed) = TerrariaPacket::decode_frame(&frame).unwrap();
                assert_eq!(consumed, frame.len());
                assert_eq!(decoded, raw_pkt);
                unused_count += 1;
            } else {
                assert!(
                    covered_active_ids.contains(&id),
                    "Active MessageID {raw} ({id:?}) is missing from exhaustive typed test!"
                );
            }
        }
        assert_eq!(covered_active_ids.len(), TERRARIA_ACTIVE_MESSAGE_ID_COUNT);
        assert_eq!(covered_active_ids.len(), 155);
        assert_eq!(unused_count, 7);
        assert_eq!(
            covered_active_ids.len() + unused_count,
            TERRARIA_MESSAGE_ID_COUNT
        );

        // Verify error validation on newly added codecs
        let bad_rot = TerrariaPacket::ItemRotationAndAnimation {
            player_id: 0,
            item_rotation: f32::NAN,
            item_animation: 10,
        }
        .encode_frame();
        assert_eq!(
            TerrariaPacket::decode_frame(&bad_rot),
            Err(ProtocolError::NonFiniteFloat)
        );

        let bad_tamper = [6u8, 0, MessageId::TamperWithNpc.as_u8(), 1, 0, 2];
        assert_eq!(
            TerrariaPacket::decode_frame(&bad_tamper),
            Err(ProtocolError::InvalidField("TamperWithNpc flag"))
        );

        let bad_luck = TerrariaPacket::UpdatePlayerLuckFactors {
            player_id: 0,
            ladybug_luck_time_left: 0,
            torch_luck: f32::INFINITY,
            luck_potion: 0,
            has_garden_gnome_nearby: false,
            broken_mirror_bad_luck: false,
            equipment_based_luck_bonus: 0.0,
            coin_luck: 0.0,
            kite_luck_level: 0,
        }
        .encode_frame();
        assert_eq!(
            TerrariaPacket::decode_frame(&bad_luck),
            Err(ProtocolError::NonFiniteFloat)
        );
    }

    #[test]
    fn test_retail_1_4_5_0_golden_wire_byte_layouts_and_net_modules() {
        // 1. SyncEquipment(5): 3 header + 9 payload = 12 bytes
        let eq = TerrariaPacket::SyncEquipment {
            player_id: 0,
            slot: 1,
            stack: 2,
            prefix: 3,
            net_id: 3507,
            flags: 0x01,
        };
        let eq_frame = eq.encode_frame();
        assert_eq!(eq_frame.len(), 12);
        assert_eq!(eq_frame[2], 5);
        assert_eq!(eq_frame[11], 0x01);

        // 2. RequestTileData(8): 3 header + 9 payload (i32, i32, u8 team) = 12 bytes
        let rtd = TerrariaPacket::RequestTileData {
            spawn_x: 2100,
            spawn_y: 350,
            team: 3,
        };
        let rtd_frame = rtd.encode_frame();
        assert_eq!(rtd_frame.len(), 12);
        assert_eq!(rtd_frame[2], 8);
        assert_eq!(rtd_frame[11], 3);

        // 3. PlayerSpawn(12): 3 header + 15 payload (u8, i16, i16, i32, i16, i16, u8 team, u8 ctx) = 18 bytes
        let sp = TerrariaPacket::PlayerSpawn {
            player_id: 0,
            spawn_x: 2100,
            spawn_y: 350,
            respawn_timer: 0,
            number_of_deaths_pve: 0,
            number_of_deaths_pvp: 0,
            team: 2,
            context: 1,
        };
        let sp_frame = sp.encode_frame();
        assert_eq!(sp_frame.len(), 18);
        assert_eq!(sp_frame[16], 2);
        assert_eq!(sp_frame[17], 1);

        // 4. PlayerBuffs(50) zero-terminated u16 list: [len(2), id(50), pid(1), 2u16, 5u16, 0u16] = 10 bytes
        let pb = TerrariaPacket::PlayerBuffs {
            player_id: 0,
            buffs: vec![2, 5],
        };
        let pb_frame = pb.encode_frame();
        assert_eq!(pb_frame, vec![10, 0, 50, 0, 2, 0, 5, 0, 0, 0]);

        // 5. NpcBuffs(54) zero-terminated (u16, u16) pairs: [len(2), id(54), npc(2), (24,300), 0u16] = 11 bytes
        let nb = TerrariaPacket::NpcBuffs {
            npc_id: 7,
            buffs: vec![(24, 300)],
        };
        let nb_frame = nb.encode_frame();
        assert_eq!(nb_frame, vec![11, 0, 54, 7, 0, 24, 0, 44, 1, 0, 0]);

        // 6. WorldData(7) exact byte size: 3 header + 158 fixed + (1 + world_name.len()) + 4 * extra_spawns
        let wd = TerrariaPacket::WorldData {
            time: 13_500,
            day_and_moon_info: 1,
            moon_phase: 0,
            max_tiles_x: 4200,
            max_tiles_y: 1200,
            spawn_x: 2100,
            spawn_y: 350,
            world_surface: 400,
            rock_layer: 600,
            world_id: 12345,
            world_name: "Test".to_string(),
            game_mode: 0,
            world_unique_id: [0; 16],
            world_generator_version: 315,
            moon_type: 0,
            tree_bg: [0; 4],
            corrupt_bg: 0,
            jungle_bg: 0,
            snow_bg: 0,
            hallow_bg: 0,
            crimson_bg: 0,
            desert_bg: 0,
            ocean_bg: 0,
            mushroom_bg: 0,
            underworld_bg: 0,
            ice_back_style: 0,
            jungle_back_style: 0,
            hell_back_style: 0,
            wind_speed_target: 0.0,
            cloud_count: 0,
            tree_x: [0; 3],
            tree_style: [0; 4],
            cave_back_x: [0; 3],
            cave_back_style: [0; 4],
            tree_tops: [0; 13],
            rain_intensity: 0.0,
            world_flags: [0; 10],
            sundial_cooldown: 0,
            moondial_cooldown: 0,
            ore_tiers: [7, 6, 9, 8, 107, 108, 111],
            invasion_type: 0,
            lobby_id: 0,
            sandstorm_severity: 0.0,
            extra_spawn_points: vec![(100, 200)],
        };
        let wd_frame = wd.encode_frame();
        assert_eq!(wd_frame.len(), 3 + 158 + 5 + 4);

        // 7. TileSection(10) has NO leading compressed boolean byte and round-trips chests, signs, & all 11 TE types
        let mut section = TileSectionBlock::new(10, 20, 2, 2, vec![TileSectionTile::EMPTY; 4])
            .expect("valid 2x2 section");
        section.chests.push(TileSectionChest {
            id: 0,
            tile_x: 10,
            tile_y: 20,
            name: "Starter".to_string(),
        });
        section.signs.push(TileSectionSign {
            id: 1,
            tile_x: 11,
            tile_y: 20,
            text: "Hello v315".to_string(),
        });
        // Add DisplayDoll (type 3, pose=2, equip slot 8 & misc slot 0 set -> bits 0x03 in misc_hi)
        // + Pylon (type 7) + CritterAnchor (type 10)
        section.tile_entities.push(TileSectionEntity {
            entity_type: 3,
            id: 10,
            tile_x: 10,
            tile_y: 21,
            extra_data: vec![
                0x00, 0x00, 0x02,
                0x03, // items_lo, dyes_lo, pose=2, misc_hi=(bit0 misc + bit1 equip8)
                0x01, 0x00, 0x00, 0x01, 0x00, // equip[8]: net_id=1, prefix=0, stack=1
                0x02, 0x00, 0x00, 0x01, 0x00, // misc[0]: net_id=2, prefix=0, stack=1
            ],
        });
        section.tile_entities.push(TileSectionEntity {
            entity_type: 7,
            id: 11,
            tile_x: 11,
            tile_y: 21,
            extra_data: vec![],
        });
        section.tile_entities.push(TileSectionEntity {
            entity_type: 10,
            id: 12,
            tile_x: 11,
            tile_y: 20,
            extra_data: 42i16.to_le_bytes().to_vec(),
        });
        let sec_pkt = section.to_packet().expect("encode raw deflate TileSection");
        let sec_frame = sec_pkt.encode_frame();
        // Verify payload bytes start directly with raw deflate (matches encode_tile_section_payload)
        assert_eq!(
            &sec_frame[3..],
            section.encode_tile_section_payload().unwrap().as_slice()
        );
        let (sec_dec_pkt, _) = TerrariaPacket::decode_frame(&sec_frame).unwrap();
        let sec_dec = TileSectionBlock::from_packet(&sec_dec_pkt).unwrap();
        assert_eq!(sec_dec, section);

        // 8. Ping(154) is exact 3-byte empty frame [3, 0, 154]
        assert_eq!(TerrariaPacket::Ping.encode_frame(), vec![3, 0, 154]);

        // 9. NetModules(82) helpers: Liquid(0), Bestiary(4), CreativePowers(5), TeleportPylon(7)
        let liq_entries = vec![NetLiquidEntry {
            tile_x: 120,
            tile_y: 340,
            liquid_amount: 255,
            liquid_type: 3,
        }];
        let liq_bytes = encode_liquid_module(&liq_entries).unwrap();
        assert_eq!(decode_liquid_module(&liq_bytes).unwrap(), liq_entries);

        for bestiary in [
            NetBestiaryUpdate::KillCount {
                npc_net_id: 4,
                kill_count: 150,
            },
            NetBestiaryUpdate::Sight { npc_net_id: 22 },
            NetBestiaryUpdate::Chat { npc_net_id: 22 },
        ] {
            let b = encode_bestiary_module(bestiary);
            assert_eq!(decode_bestiary_module(&b).unwrap(), bestiary);
        }

        let cp = encode_creative_powers_module(7, &[0x01, 0x02]);
        assert_eq!(
            decode_creative_powers_module(&cp).unwrap(),
            NetCreativePowerPayload {
                power_id: 7,
                data: vec![0x01, 0x02]
            }
        );

        let pylon = NetTeleportPylonEvent {
            sub_packet: 0,
            tile_x: 500,
            tile_y: 250,
            pylon_type: 1,
        };
        let pb_bytes = encode_teleport_pylon_module(pylon);
        assert_eq!(decode_teleport_pylon_module(&pb_bytes).unwrap(), pylon);
    }
}
