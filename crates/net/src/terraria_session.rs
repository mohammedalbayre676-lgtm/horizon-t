//! Pure-Rust TCP session engine implementing the Terraria 1.4.5.0 (`"Terraria315"`) wire lifecycle.
//!
//! Provides [`TerrariaCompatServer`] and [`TerrariaCompatClient`] built directly on top of
//! [`crate::terraria_protocol`] (`MessageID 0..=161`) and RFC 1951 raw-Deflate compressed
//! [`TileSectionBlock`] streaming. Coexists alongside `Horizon-T/terrain-17` without altering
//! [`crate::NetServer`] or [`crate::NetClient`].

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use terraria_core::prelude::{ChunkPos, LiquidType, SlopeType, TilePos, CHUNK_AREA, CHUNK_SIZE};
use terraria_world::tile::Tile;
use terraria_world::world_map::WorldMap;
use thiserror::Error;

use crate::terraria_protocol::{
    decode_client_chat_module, NetworkText, ProtocolError, TerrariaPacket, TileSectionBlock,
    MAX_FRAME_LEN, NET_MODULE_TEXT, TERRARIA_VERSION_STRING,
};

/// Errors produced by [`TerrariaCompatServer`] and [`TerrariaCompatClient`].
#[derive(Debug, Error)]
pub enum SessionError {
    #[error("TCP I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Terraria wire protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("disconnected by remote peer: {0}")]
    Disconnected(String),
    #[error("unexpected packet during handshake: {0:?}")]
    UnexpectedPacket(Box<TerrariaPacket>),
    #[error("operation timed out waiting for {0}")]
    Timeout(&'static str),
    #[error("remote TCP peer closed the connection unexpectedly")]
    ConnectionClosed,
}

/// Configuration for [`TerrariaCompatServer`].
#[derive(Debug, Clone)]
pub struct TerrariaCompatServerConfig {
    pub world_name: String,
    pub world_id: i32,
    pub max_tiles_x: i16,
    pub max_tiles_y: i16,
    pub spawn_x: i16,
    pub spawn_y: i16,
    pub game_mode: u8,
    pub password: Option<String>,
    pub max_players: u8,
}

impl Default for TerrariaCompatServerConfig {
    fn default() -> Self {
        Self {
            world_name: "TerrariaCompatWorld".to_string(),
            world_id: 1_450_315,
            max_tiles_x: 128,
            max_tiles_y: 64,
            spawn_x: 64,
            spawn_y: 24,
            game_mode: 0,
            password: None,
            max_players: 8,
        }
    }
}

/// Completed Terraria 1.4.5.0 client handshake state returned by [`TerrariaCompatClient::connect`].
#[derive(Debug, Clone)]
pub struct TerrariaHandshakeResult {
    /// Assigned player slot (`0..max_players`).
    pub player_index: u8,
    /// Authoritative `WorldData (7)` packet sent by the server.
    pub world_data: TerrariaPacket,
    /// `StatusText (9)` progress packets received during world load.
    pub status_texts: Vec<TerrariaPacket>,
    /// Decoded `TileSection (10)` blocks received around spawn.
    pub tile_sections: Vec<TileSectionBlock>,
    /// Initial `TimeSet (18)` packet received during world sync, if any.
    pub initial_time: Option<TerrariaPacket>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeerStage {
    AwaitingHello,
    AwaitingPassword,
    SyncingProfile,
    AwaitingPlayerSpawn,
    InGame,
}

#[derive(Debug, Clone)]
struct SignEntry {
    sign_id: i16,
    text: String,
    sign_flags: u8,
}

#[derive(Debug, Default)]
struct WorldSessionState {
    signs: HashMap<(i16, i16), SignEntry>,
    next_sign_id: i16,
    locked_tiles: HashSet<(i16, i16)>,
    party_active: bool,
}

struct ServerState {
    peers: HashMap<u64, PeerState>,
    used_slots: Vec<bool>,
    world_state: WorldSessionState,
    disconnected_ids: Vec<u64>,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
struct PlayerLuckFactors {
    ladybug_luck_time_left: i32,
    torch_luck: f32,
    luck_potion: u8,
    has_garden_gnome_nearby: bool,
    broken_mirror_bad_luck: bool,
    equipment_based_luck_bonus: f32,
    coin_luck: f32,
    kite_luck_level: u8,
}

struct PeerState {
    stream: TcpStream,
    stage: PeerStage,
    player_slot: Option<u8>,
    player_info: Option<TerrariaPacket>,
    hp: (i16, i16),
    mana: (i16, i16),
    team: u8,
    client_uuid: Option<String>,
    host_token: Option<String>,
    equipment: HashMap<i16, (i16, u8, i16, u8)>,
    luck_factors: Option<PlayerLuckFactors>,
    extra_spawn_loaded: bool,
    read_buf: Vec<u8>,
    write_buf: Vec<u8>,
    write_offset: usize,
    closing: bool,
}

impl PeerState {
    fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            stage: PeerStage::AwaitingHello,
            player_slot: None,
            player_info: None,
            hp: (100, 100),
            mana: (20, 20),
            team: 0,
            client_uuid: None,
            host_token: None,
            equipment: HashMap::new(),
            luck_factors: None,
            extra_spawn_loaded: false,
            read_buf: Vec::with_capacity(4096),
            write_buf: Vec::with_capacity(4096),
            write_offset: 0,
            closing: false,
        }
    }

    fn queue_packet(&mut self, packet: &TerrariaPacket) {
        if let Ok(frame) = packet.try_encode_frame() {
            self.write_buf.extend_from_slice(&frame);
        }
    }

    fn flush_writes(&mut self) -> Result<bool, std::io::Error> {
        while self.write_offset < self.write_buf.len() {
            match self.stream.write(&self.write_buf[self.write_offset..]) {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        ErrorKind::WriteZero,
                        "peer closed during write",
                    ));
                }
                Ok(n) => {
                    self.write_offset += n;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    return Ok(false);
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        self.write_buf.clear();
        self.write_offset = 0;
        Ok(true)
    }

    fn default_player_info(&self, slot: u8) -> TerrariaPacket {
        self.player_info
            .clone()
            .unwrap_or_else(|| default_player_info_packet(slot, &format!("Player{slot}")))
    }
}

/// Pure-Rust localhost-testable TCP server speaking Terraria 1.4.5.0 (`"Terraria315"`).
pub struct TerrariaCompatServer {
    local_addr: SocketAddr,
    world: Arc<WorldMap>,
    shutdown_flag: Arc<AtomicBool>,
    connected_players: Arc<AtomicUsize>,
    worker: Option<JoinHandle<()>>,
}

impl TerrariaCompatServer {
    /// Binds a Terraria 1.4.5.0 compatibility server backed by an authoritative [`WorldMap`].
    pub fn bind(
        bind_addr: &str,
        config: TerrariaCompatServerConfig,
        world: Arc<WorldMap>,
    ) -> Result<Self, SessionError> {
        let listener = TcpListener::bind(bind_addr)?;
        listener.set_nonblocking(true)?;
        let local_addr = listener.local_addr()?;

        let shutdown_flag = Arc::new(AtomicBool::new(false));
        let connected_players = Arc::new(AtomicUsize::new(0));

        let loop_shutdown = Arc::clone(&shutdown_flag);
        let loop_connected = Arc::clone(&connected_players);
        let loop_world = Arc::clone(&world);

        let worker = thread::Builder::new()
            .name(format!("terraria-compat-server-{local_addr}"))
            .spawn(move || {
                run_server_loop(listener, config, loop_world, loop_shutdown, loop_connected);
            })?;

        Ok(Self {
            local_addr,
            world,
            shutdown_flag,
            connected_players,
            worker: Some(worker),
        })
    }

    /// Binds a Terraria 1.4.5.0 server with a generated flat test [`WorldMap`] matching `config`.
    pub fn bind_default_world(
        bind_addr: &str,
        config: TerrariaCompatServerConfig,
    ) -> Result<Self, SessionError> {
        let width = usize::try_from(config.max_tiles_x.max(16)).unwrap_or(128);
        let height = usize::try_from(config.max_tiles_y.max(16)).unwrap_or(64);
        let mut world = WorldMap::new(width, height);
        let surface_y = i32::from(config.spawn_y).clamp(1, (height as i32) - 1);
        for cy in 0..world.height_chunks {
            for cx in 0..world.width_chunks {
                let mut tiles = [Tile::EMPTY; CHUNK_AREA];
                for ly in 0..CHUNK_SIZE {
                    let wy = (cy * CHUNK_SIZE + ly) as i32;
                    if wy < surface_y || wy >= height as i32 {
                        continue;
                    }
                    let tile_id = if wy == surface_y {
                        2 // Forest Grass
                    } else if wy < surface_y + 6 {
                        0 // Dirt
                    } else {
                        1 // Stone
                    };
                    let wall_id = if wy > surface_y { 2 } else { 0 };
                    for lx in 0..CHUNK_SIZE {
                        let wx = (cx * CHUNK_SIZE + lx) as i32;
                        if wx >= width as i32 {
                            continue;
                        }
                        let mut tile = Tile::EMPTY;
                        tile.set_active(true);
                        tile.tile_id = tile_id;
                        tile.wall_id = wall_id;
                        tiles[ly * CHUNK_SIZE + lx] = tile;
                    }
                }
                world.install_chunk_tiles(ChunkPos::new(cx as i32, cy as i32), &tiles);
            }
        }
        Self::bind(bind_addr, config, Arc::new(world))
    }

    /// Returns the bound local TCP socket address.
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Returns a shared handle to the server's authoritative [`WorldMap`].
    pub fn world(&self) -> Arc<WorldMap> {
        Arc::clone(&self.world)
    }

    /// Returns the number of currently active in-game players.
    pub fn connected_player_count(&self) -> usize {
        self.connected_players.load(Ordering::Acquire)
    }

    /// Gracefully stops the server event loop and joins its worker thread.
    pub fn shutdown(&mut self) {
        self.shutdown_flag.store(true, Ordering::Release);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for TerrariaCompatServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run_server_loop(
    listener: TcpListener,
    config: TerrariaCompatServerConfig,
    world: Arc<WorldMap>,
    shutdown_flag: Arc<AtomicBool>,
    connected_players: Arc<AtomicUsize>,
) {
    let mut next_conn_id: u64 = 1;
    let max_slots = config.max_players.max(1);
    let mut state = ServerState {
        peers: HashMap::new(),
        used_slots: vec![false; usize::from(max_slots)],
        world_state: WorldSessionState::default(),
        disconnected_ids: Vec::new(),
    };
    let mut read_scratch = [0u8; 8192];

    while !shutdown_flag.load(Ordering::Acquire) {
        let mut did_work = false;
        state.disconnected_ids.clear();

        // 1. Accept any pending incoming TCP connections
        loop {
            match listener.accept() {
                Ok((stream, _addr)) => {
                    let _ = stream.set_nonblocking(true);
                    let _ = stream.set_nodelay(true);
                    let conn_id = next_conn_id;
                    next_conn_id += 1;
                    state.peers.insert(conn_id, PeerState::new(stream));
                    did_work = true;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        // 2. Poll incoming data and decode packets from each peer
        let conn_ids: Vec<u64> = state.peers.keys().copied().collect();
        let mut inbound_packets: Vec<(u64, TerrariaPacket)> = Vec::new();

        for conn_id in &conn_ids {
            let Some(peer) = state.peers.get_mut(conn_id) else {
                continue;
            };
            if peer.closing {
                continue;
            }
            loop {
                match peer.stream.read(&mut read_scratch) {
                    Ok(0) => {
                        state.disconnected_ids.push(*conn_id);
                        did_work = true;
                        break;
                    }
                    Ok(n) => {
                        peer.read_buf.extend_from_slice(&read_scratch[..n]);
                        did_work = true;
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                    Err(_) => {
                        state.disconnected_ids.push(*conn_id);
                        did_work = true;
                        break;
                    }
                }
            }

            if !state.disconnected_ids.contains(conn_id) {
                loop {
                    match TerrariaPacket::decode_frame(&peer.read_buf) {
                        Ok((pkt, consumed)) => {
                            peer.read_buf.drain(..consumed);
                            inbound_packets.push((*conn_id, pkt));
                            did_work = true;
                        }
                        Err(ProtocolError::Incomplete { .. }) => break,
                        Err(err) => {
                            peer.queue_packet(&TerrariaPacket::Disconnect {
                                reason: NetworkText::literal(format!("Protocol error: {err}")),
                            });
                            peer.closing = true;
                            did_work = true;
                            break;
                        }
                    }
                }
            }
        }

        // 3. Process decoded packets through the Terraria 1.4.5.0 state machine
        for (conn_id, packet) in inbound_packets {
            handle_server_packet(conn_id, packet, &config, &world, &mut state);
        }

        // 4. Flush pending writes and clean up closing/disconnected peers
        let all_ids: Vec<u64> = state.peers.keys().copied().collect();
        for conn_id in all_ids {
            if state.disconnected_ids.contains(&conn_id) {
                continue;
            }
            let Some(peer) = state.peers.get_mut(&conn_id) else {
                continue;
            };
            match peer.flush_writes() {
                Ok(flushed_all) => {
                    if peer.closing && flushed_all {
                        let _ = peer.stream.shutdown(Shutdown::Write);
                        state.disconnected_ids.push(conn_id);
                    }
                }
                Err(_) => {
                    state.disconnected_ids.push(conn_id);
                }
            }
        }

        // 5. Remove disconnected peers, free slots, and notify remaining InGame peers
        state.disconnected_ids.sort_unstable();
        state.disconnected_ids.dedup();
        let to_remove = std::mem::take(&mut state.disconnected_ids);
        for conn_id in to_remove {
            if let Some(peer) = state.peers.remove(&conn_id) {
                let _ = peer.stream.shutdown(Shutdown::Both);
                if let Some(slot) = peer.player_slot {
                    if let Some(flag) = state.used_slots.get_mut(usize::from(slot)) {
                        *flag = false;
                    }
                    if peer.stage == PeerStage::InGame {
                        let inactive = TerrariaPacket::PlayerActive {
                            player_id: slot,
                            active: false,
                        };
                        broadcast_to_in_game(&mut state.peers, None, &inactive);
                    }
                }
            }
        }

        let active_count = state
            .peers
            .values()
            .filter(|p| p.stage == PeerStage::InGame && !p.closing)
            .count();
        connected_players.store(active_count, Ordering::Release);

        if !did_work {
            thread::sleep(Duration::from_millis(1));
        }
    }

    // Graceful shutdown: notify all connected peers
    for (_, mut peer) in state.peers {
        if !peer.closing {
            peer.queue_packet(&TerrariaPacket::Disconnect {
                reason: NetworkText::literal("Server shutting down"),
            });
            let _ = peer.flush_writes();
        }
        let _ = peer.stream.shutdown(Shutdown::Both);
    }
    connected_players.store(0, Ordering::Release);
}

fn handle_server_packet(
    conn_id: u64,
    packet: TerrariaPacket,
    config: &TerrariaCompatServerConfig,
    world: &WorldMap,
    state: &mut ServerState,
) {
    let peers = &mut state.peers;
    let used_slots = &mut state.used_slots;
    let world_state = &mut state.world_state;
    let disconnected_ids = &mut state.disconnected_ids;

    let Some(stage) = peers.get(&conn_id).map(|p| p.stage) else {
        return;
    };

    match (stage, packet) {
        // Step 1: ConnectRequest(1) version check
        (PeerStage::AwaitingHello, TerrariaPacket::ConnectRequest { version }) => {
            if version != TERRARIA_VERSION_STRING {
                if let Some(peer) = peers.get_mut(&conn_id) {
                    peer.queue_packet(&TerrariaPacket::Disconnect {
                        reason: NetworkText::literal(format!(
                            "Incompatible protocol version: expected {TERRARIA_VERSION_STRING}, got {version}"
                        )),
                    });
                    peer.closing = true;
                }
                return;
            }

            let requires_password = config.password.as_deref().is_some_and(|p| !p.is_empty());
            if requires_password {
                if let Some(peer) = peers.get_mut(&conn_id) {
                    peer.stage = PeerStage::AwaitingPassword;
                    peer.queue_packet(&TerrariaPacket::RequestPassword);
                }
            } else {
                assign_slot_and_begin_sync(conn_id, peers, used_slots);
            }
        }

        // Step 2: Optional Password Challenge (37 -> 38)
        (PeerStage::AwaitingPassword, TerrariaPacket::SendPassword { password }) => {
            let expected = config.password.as_deref().unwrap_or("");
            if password != expected {
                if let Some(peer) = peers.get_mut(&conn_id) {
                    peer.queue_packet(&TerrariaPacket::Disconnect {
                        reason: NetworkText::literal("Incorrect server password"),
                    });
                    peer.closing = true;
                }
            } else {
                assign_slot_and_begin_sync(conn_id, peers, used_slots);
            }
        }

        // Clean client-initiated Disconnect(2) at any stage
        (_, TerrariaPacket::Disconnect { .. }) => {
            disconnected_ids.push(conn_id);
        }

        // Ping(154) echo at any authenticated stage
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::Ping,
        ) => {
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.queue_packet(&TerrariaPacket::Ping);
            }
        }

        // ClientUuid(68) registration at any authenticated stage
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::ClientUuid { uuid },
        ) => {
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.client_uuid = Some(uuid);
            }
        }

        // HostToken(161) registration & acknowledgment at any authenticated stage
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::HostToken { token },
        ) => {
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.host_token = Some(token.clone());
                peer.queue_packet(&TerrariaPacket::HostToken { token });
            }
        }

        // RequestSection(159) -> stream requested compressed TileSection(10) + TileFrameSection(11)
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::RequestSection {
                section_x,
                section_y,
            },
        ) => {
            let world_w = world.width_tiles.min(i32::MAX as usize) as i32;
            let world_h = world.height_tiles.min(i32::MAX as usize) as i32;
            let start_x = i32::from(section_x).saturating_mul(200);
            let start_y = i32::from(section_y).saturating_mul(150);
            if start_x >= 0 && start_y >= 0 && start_x < world_w && start_y < world_h {
                let block_w = (world_w - start_x).clamp(1, 200) as u16;
                let block_h = (world_h - start_y).clamp(1, 150) as u16;
                let mut section_packets = Vec::new();
                collect_fitted_tile_sections(
                    world,
                    start_x,
                    start_y,
                    block_w,
                    block_h,
                    &mut section_packets,
                );
                if let Some(peer) = peers.get_mut(&conn_id) {
                    let slot = peer.player_slot.unwrap_or(0);
                    for pkt in &section_packets {
                        peer.queue_packet(pkt);
                    }
                    peer.queue_packet(&TerrariaPacket::TileFrameSection {
                        start_x: section_x,
                        start_y: section_y,
                        end_x: section_x,
                        end_y: section_y,
                    });
                    peer.queue_packet(&TerrariaPacket::ExtraSpawnSectionLoaded { player_id: slot });
                }
            }
        }

        // ExtraSpawnSectionLoaded(158) -> record on peer, acknowledge sender & relay in-game
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::ExtraSpawnSectionLoaded { .. },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            let ack = TerrariaPacket::ExtraSpawnSectionLoaded { player_id: slot };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.extra_spawn_loaded = true;
                peer.queue_packet(&ack);
            }
            if stage == PeerStage::InGame {
                broadcast_to_in_game(peers, Some(conn_id), &ack);
            }
        }

        // Step 4: Player profile sync packets (4, 16, 42, 5)
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::PlayerInfo {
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
                ..
            },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            let normalized = TerrariaPacket::PlayerInfo {
                player_id: slot,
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
            };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.player_info = Some(normalized.clone());
            }
            if stage == PeerStage::InGame {
                broadcast_to_in_game(peers, Some(conn_id), &normalized);
            }
        }
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::PlayerHp {
                stat_life,
                stat_life_max,
                ..
            },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.hp = (stat_life, stat_life_max);
            }
            if stage == PeerStage::InGame {
                broadcast_to_in_game(
                    peers,
                    Some(conn_id),
                    &TerrariaPacket::PlayerHp {
                        player_id: slot,
                        stat_life,
                        stat_life_max,
                    },
                );
            }
        }
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::PlayerMana {
                stat_mana,
                stat_mana_max,
                ..
            },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.mana = (stat_mana, stat_mana_max);
            }
            if stage == PeerStage::InGame {
                broadcast_to_in_game(
                    peers,
                    Some(conn_id),
                    &TerrariaPacket::PlayerMana {
                        player_id: slot,
                        stat_mana,
                        stat_mana_max,
                    },
                );
            }
        }
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::SyncEquipment {
                slot: item_slot,
                stack,
                prefix,
                net_id,
                flags,
                ..
            },
        ) => {
            let Some(player_slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.equipment
                    .insert(item_slot, (stack, prefix, net_id, flags));
            }
            if stage == PeerStage::InGame {
                broadcast_to_in_game(
                    peers,
                    Some(conn_id),
                    &TerrariaPacket::SyncEquipment {
                        player_id: player_slot,
                        slot: item_slot,
                        stack,
                        prefix,
                        net_id,
                        flags,
                    },
                );
            }
        }

        // Step 5: RequestWorldData(6) -> WorldData(7)
        (PeerStage::SyncingProfile, TerrariaPacket::RequestWorldData) => {
            let world_data = build_world_data_packet(config);
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.queue_packet(&world_data);
            }
        }

        // Step 6: RequestTileData(8) -> StatusText(9) + compressed TileSection(10) + TileFrameSection(11) + TimeSet(18) + InitialSpawn(49)
        (
            PeerStage::SyncingProfile,
            TerrariaPacket::RequestTileData {
                spawn_x,
                spawn_y,
                team,
            },
        ) => {
            let world_w = world.width_tiles.min(i32::MAX as usize) as i32;
            let world_h = world.height_tiles.min(i32::MAX as usize) as i32;
            let block_w = world_w.clamp(1, 200);
            let block_h = world_h.clamp(1, 150);
            let start_x = (spawn_x - block_w / 2).clamp(0, (world_w - block_w).max(0));
            let start_y = (spawn_y - block_h / 2).clamp(0, (world_h - block_h).max(0));

            let mut section_packets = Vec::new();
            collect_fitted_tile_sections(
                world,
                start_x,
                start_y,
                block_w as u16,
                block_h as u16,
                &mut section_packets,
            );

            let sec_start_x = (start_x / 200) as i16;
            let sec_start_y = (start_y / 150) as i16;
            let sec_end_x = ((start_x + block_w - 1) / 200) as i16;
            let sec_end_y = ((start_y + block_h - 1) / 150) as i16;

            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.team = team;
                peer.queue_packet(&TerrariaPacket::StatusText {
                    status_max: section_packets.len() as i32,
                    text: NetworkText::from_key("LegacyInterface.44", vec![]),
                    flags: 0,
                });
                for pkt in &section_packets {
                    peer.queue_packet(pkt);
                }
                peer.queue_packet(&TerrariaPacket::TileFrameSection {
                    start_x: sec_start_x,
                    start_y: sec_start_y,
                    end_x: sec_end_x,
                    end_y: sec_end_y,
                });
                peer.queue_packet(&TerrariaPacket::TimeSet {
                    day_time: true,
                    time: 13_500,
                    sun_mod_y: 0,
                    moon_mod_y: 0,
                });
                peer.queue_packet(&TerrariaPacket::InitialSpawn);
                peer.stage = PeerStage::AwaitingPlayerSpawn;
            }
        }

        // Step 7: PlayerSpawn(12) -> enters InGame, sends FinishedConnectingToServer(129), syncs PlayerActive(14) + PlayerInfo(4)
        (
            PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::PlayerSpawn {
                spawn_x,
                spawn_y,
                respawn_timer,
                number_of_deaths_pve,
                number_of_deaths_pvp,
                team,
                context,
                ..
            },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            let was_joining = stage == PeerStage::AwaitingPlayerSpawn;

            // Snapshot existing in-game peers to send to the newly joined player
            let existing_peers_packets: Vec<TerrariaPacket> = if was_joining {
                peers
                    .iter()
                    .filter(|(&id, p)| id != conn_id && p.stage == PeerStage::InGame && !p.closing)
                    .filter_map(|(_, p)| {
                        let peer_slot = p.player_slot?;
                        Some([
                            TerrariaPacket::PlayerActive {
                                player_id: peer_slot,
                                active: true,
                            },
                            p.default_player_info(peer_slot),
                        ])
                    })
                    .flatten()
                    .collect()
            } else {
                Vec::new()
            };

            let joiner_info = if let Some(peer) = peers.get_mut(&conn_id) {
                peer.stage = PeerStage::InGame;
                peer.team = team;
                if was_joining {
                    peer.queue_packet(&TerrariaPacket::FinishedConnectingToServer);
                }
                for pkt in existing_peers_packets {
                    peer.queue_packet(&pkt);
                }
                peer.default_player_info(slot)
            } else {
                return;
            };

            let active_pkt = TerrariaPacket::PlayerActive {
                player_id: slot,
                active: true,
            };
            let spawn_pkt = TerrariaPacket::PlayerSpawn {
                player_id: slot,
                spawn_x,
                spawn_y,
                respawn_timer,
                number_of_deaths_pve,
                number_of_deaths_pvp,
                team,
                context,
            };

            if was_joining {
                broadcast_to_in_game(peers, Some(conn_id), &active_pkt);
                broadcast_to_in_game(peers, Some(conn_id), &joiner_info);
            }
            broadcast_to_in_game(peers, Some(conn_id), &spawn_pkt);
        }

        // Step 8: Live gameplay packet relays & authoritative world mutation
        (
            PeerStage::InGame,
            TerrariaPacket::PlayerControls {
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
                ..
            },
        ) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                let relayed = TerrariaPacket::PlayerControls {
                    player_id: slot,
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
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (
            PeerStage::InGame,
            TerrariaPacket::TileManipulation {
                action,
                tile_x,
                tile_y,
                flags1,
                flags2,
            },
        ) => {
            apply_tile_manipulation(world, action, tile_x, tile_y, flags1, flags2);
            let relayed = TerrariaPacket::TileManipulation {
                action,
                tile_x,
                tile_y,
                flags1,
                flags2,
            };
            broadcast_to_in_game(peers, Some(conn_id), &relayed);
        }
        (
            PeerStage::InGame,
            TerrariaPacket::LiquidUpdate {
                tile_x,
                tile_y,
                liquid_amount,
                liquid_type,
            },
        ) => {
            apply_liquid_update(world, tile_x, tile_y, liquid_amount, liquid_type);
            let relayed = TerrariaPacket::LiquidUpdate {
                tile_x,
                tile_y,
                liquid_amount,
                liquid_type,
            };
            broadcast_to_in_game(peers, Some(conn_id), &relayed);
        }
        (
            PeerStage::InGame,
            TerrariaPacket::SyncTilePaintOrCoating {
                tile_x,
                tile_y,
                color,
                coat_type,
            },
        ) => {
            apply_tile_paint_or_coating(world, tile_x, tile_y, color, coat_type);
            let relayed = TerrariaPacket::SyncTilePaintOrCoating {
                tile_x,
                tile_y,
                color,
                coat_type,
            };
            broadcast_to_in_game(peers, Some(conn_id), &relayed);
        }
        (
            PeerStage::InGame,
            TerrariaPacket::SyncWallPaintOrCoating {
                tile_x,
                tile_y,
                color,
                coat_type,
            },
        ) => {
            apply_wall_paint_or_coating(world, tile_x, tile_y, color, coat_type);
            let relayed = TerrariaPacket::SyncWallPaintOrCoating {
                tile_x,
                tile_y,
                color,
                coat_type,
            };
            broadcast_to_in_game(peers, Some(conn_id), &relayed);
        }
        (
            PeerStage::InGame,
            TerrariaPacket::TeamChange { team, .. } | TerrariaPacket::TeamChangeFromUi { team, .. },
        ) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                if let Some(peer) = peers.get_mut(&conn_id) {
                    peer.team = team;
                }
                let relayed = TerrariaPacket::TeamChange {
                    player_id: slot,
                    team,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (
            PeerStage::InGame,
            TerrariaPacket::ItemRotationAndAnimation {
                item_rotation,
                item_animation,
                ..
            },
        ) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                let relayed = TerrariaPacket::ItemRotationAndAnimation {
                    player_id: slot,
                    item_rotation,
                    item_animation,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (PeerStage::InGame, TerrariaPacket::OpenSignRequest { tile_x, tile_y }) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            let response = match world_state.signs.get(&(tile_x, tile_y)) {
                Some(entry) => TerrariaPacket::OpenSignResponse {
                    sign_id: entry.sign_id,
                    tile_x,
                    tile_y,
                    text: entry.text.clone(),
                    player_id: slot,
                    sign_flags: entry.sign_flags,
                },
                None => TerrariaPacket::OpenSignResponse {
                    sign_id: -1,
                    tile_x,
                    tile_y,
                    text: String::new(),
                    player_id: slot,
                    sign_flags: 0,
                },
            };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.queue_packet(&response);
            }
        }
        (
            PeerStage::InGame,
            TerrariaPacket::OpenSignResponse {
                sign_id,
                tile_x,
                tile_y,
                text,
                sign_flags,
                ..
            },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            let resolved_sign_id = if let Some(existing) = world_state.signs.get(&(tile_x, tile_y))
            {
                if sign_id >= 0 {
                    sign_id
                } else {
                    existing.sign_id
                }
            } else if sign_id >= 0 {
                world_state.next_sign_id = world_state.next_sign_id.max(sign_id.saturating_add(1));
                sign_id
            } else {
                let id = world_state.next_sign_id;
                world_state.next_sign_id = world_state.next_sign_id.saturating_add(1);
                id
            };
            world_state.signs.insert(
                (tile_x, tile_y),
                SignEntry {
                    sign_id: resolved_sign_id,
                    text: text.clone(),
                    sign_flags,
                },
            );
            let relayed = TerrariaPacket::OpenSignResponse {
                sign_id: resolved_sign_id,
                tile_x,
                tile_y,
                text,
                player_id: slot,
                sign_flags,
            };
            broadcast_to_in_game(peers, Some(conn_id), &relayed);
        }
        (
            PeerStage::InGame,
            TerrariaPacket::LockAndUnlock {
                lock_type,
                tile_x,
                tile_y,
            },
        ) => {
            match lock_type {
                3 => {
                    world_state.locked_tiles.insert((tile_x, tile_y));
                }
                1 | 2 => {
                    world_state.locked_tiles.remove(&(tile_x, tile_y));
                }
                _ => {}
            }
            let relayed = TerrariaPacket::LockAndUnlock {
                lock_type,
                tile_x,
                tile_y,
            };
            broadcast_to_in_game(peers, Some(conn_id), &relayed);
        }
        (PeerStage::InGame, TerrariaPacket::ToggleParty) => {
            world_state.party_active = !world_state.party_active;
            broadcast_to_in_game(peers, Some(conn_id), &TerrariaPacket::ToggleParty);
        }
        (PeerStage::InGame, TerrariaPacket::Emoji { emote_id, .. }) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                let relayed = TerrariaPacket::Emoji {
                    player_id: slot,
                    emote_id,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (
            PeerStage::InGame,
            TerrariaPacket::LandGolfBallInCup {
                tile_x,
                tile_y,
                hits,
                projectile_id,
                ..
            },
        ) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                let relayed = TerrariaPacket::LandGolfBallInCup {
                    player_id: slot,
                    tile_x,
                    tile_y,
                    hits,
                    projectile_id,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (
            PeerStage::SyncingProfile | PeerStage::AwaitingPlayerSpawn | PeerStage::InGame,
            TerrariaPacket::UpdatePlayerLuckFactors {
                ladybug_luck_time_left,
                torch_luck,
                luck_potion,
                has_garden_gnome_nearby,
                broken_mirror_bad_luck,
                equipment_based_luck_bonus,
                coin_luck,
                kite_luck_level,
                ..
            },
        ) => {
            let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) else {
                return;
            };
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.luck_factors = Some(PlayerLuckFactors {
                    ladybug_luck_time_left,
                    torch_luck,
                    luck_potion,
                    has_garden_gnome_nearby,
                    broken_mirror_bad_luck,
                    equipment_based_luck_bonus,
                    coin_luck,
                    kite_luck_level,
                });
            }
            if stage == PeerStage::InGame {
                let relayed = TerrariaPacket::UpdatePlayerLuckFactors {
                    player_id: slot,
                    ladybug_luck_time_left,
                    torch_luck,
                    luck_potion,
                    has_garden_gnome_nearby,
                    broken_mirror_bad_luck,
                    equipment_based_luck_bonus,
                    coin_luck,
                    kite_luck_level,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (PeerStage::InGame, TerrariaPacket::BugCatching { npc_id, .. }) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                let relayed = TerrariaPacket::BugCatching {
                    npc_id,
                    player_id: slot,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }
        (PeerStage::InGame, pkt @ TerrariaPacket::SyncNpc { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::SyncProjectile { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::NpcStrike { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::HitSwitch { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::TeleportEntity { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::ChestName { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::SyncEmoteBubble { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::PlayLegacySound { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::SyncItemsWithShimmer { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::ShimmerActions { .. })
        | (PeerStage::InGame, pkt @ TerrariaPacket::SyncItemDespawn { .. }) => {
            broadcast_to_in_game(peers, Some(conn_id), &pkt);
        }
        (PeerStage::InGame, TerrariaPacket::NetModules { module_id, data }) => {
            if module_id == NET_MODULE_TEXT {
                let slot = peers.get(&conn_id).and_then(|p| p.player_slot).unwrap_or(0);
                if let Ok((_cmd, text)) = decode_client_chat_module(&data) {
                    let chat_broadcast = TerrariaPacket::chat_server_broadcast(
                        slot,
                        NetworkText::literal(text),
                        [255, 255, 255],
                    );
                    broadcast_to_in_game(peers, Some(conn_id), &chat_broadcast);
                    return;
                }
            }
            broadcast_to_in_game(
                peers,
                Some(conn_id),
                &TerrariaPacket::NetModules { module_id, data },
            );
        }
        (
            PeerStage::InGame,
            TerrariaPacket::SyncLoadout {
                loadout_index,
                accessory_visibility,
                ..
            },
        ) => {
            if let Some(slot) = peers.get(&conn_id).and_then(|p| p.player_slot) {
                let relayed = TerrariaPacket::SyncLoadout {
                    player_id: slot,
                    loadout_index,
                    accessory_visibility,
                };
                broadcast_to_in_game(peers, Some(conn_id), &relayed);
            }
        }

        // Unsolicited packet during Hello/Password -> kick cleanly
        (PeerStage::AwaitingHello | PeerStage::AwaitingPassword, _) => {
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.queue_packet(&TerrariaPacket::Disconnect {
                    reason: NetworkText::literal("Unexpected packet before authentication"),
                });
                peer.closing = true;
            }
        }

        // Other optional gameplay messages accepted without disrupting session
        _ => {}
    }
}

fn assign_slot_and_begin_sync(
    conn_id: u64,
    peers: &mut HashMap<u64, PeerState>,
    used_slots: &mut [bool],
) {
    let free_slot = used_slots.iter().position(|&used| !used);
    match free_slot {
        Some(slot_idx) => {
            used_slots[slot_idx] = true;
            let slot = slot_idx as u8;
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.player_slot = Some(slot);
                peer.stage = PeerStage::SyncingProfile;
                peer.queue_packet(&TerrariaPacket::PlayerIndex {
                    player_id: slot,
                    server_wants_to_run_check_bytes: false,
                });
            }
        }
        None => {
            if let Some(peer) = peers.get_mut(&conn_id) {
                peer.queue_packet(&TerrariaPacket::Disconnect {
                    reason: NetworkText::literal("Server is full"),
                });
                peer.closing = true;
            }
        }
    }
}

fn broadcast_to_in_game(
    peers: &mut HashMap<u64, PeerState>,
    exclude: Option<u64>,
    packet: &TerrariaPacket,
) {
    for (&id, peer) in peers.iter_mut() {
        if Some(id) != exclude && peer.stage == PeerStage::InGame && !peer.closing {
            peer.queue_packet(packet);
        }
    }
}

fn collect_fitted_tile_sections(
    world: &WorldMap,
    start_x: i32,
    start_y: i32,
    width: u16,
    height: u16,
    out: &mut Vec<TerrariaPacket>,
) {
    let Ok(block) = TileSectionBlock::from_world_map(world, start_x, start_y, width, height) else {
        return;
    };
    if let Ok(packet) = block.to_packet() {
        if packet
            .try_encode_frame()
            .is_ok_and(|f| f.len() <= MAX_FRAME_LEN)
        {
            out.push(packet);
            return;
        }
    }
    if height > 1 {
        let top_h = height / 2;
        let bottom_h = height - top_h;
        collect_fitted_tile_sections(world, start_x, start_y, width, top_h, out);
        collect_fitted_tile_sections(
            world,
            start_x,
            start_y + i32::from(top_h),
            width,
            bottom_h,
            out,
        );
    }
}

fn build_world_data_packet(config: &TerrariaCompatServerConfig) -> TerrariaPacket {
    let surface = config.spawn_y.max(1);
    let rock = (config.max_tiles_y / 2).max(surface);
    TerrariaPacket::WorldData {
        time: 13_500,
        day_and_moon_info: 0x01, // dayTime = true
        moon_phase: 0,
        max_tiles_x: config.max_tiles_x,
        max_tiles_y: config.max_tiles_y,
        spawn_x: config.spawn_x,
        spawn_y: config.spawn_y,
        world_surface: surface,
        rock_layer: rock,
        world_id: config.world_id,
        world_name: config.world_name.clone(),
        game_mode: config.game_mode,
        world_unique_id: *b"HORIZON-T-315-V1",
        world_generator_version: 1_450_000,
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
        cloud_count: 8,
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
        extra_spawn_points: Vec::new(),
    }
}

fn apply_tile_manipulation(
    world: &WorldMap,
    action: u8,
    tile_x: i16,
    tile_y: i16,
    flags1: i16,
    _flags2: u8,
) {
    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
    let Some(mut tile) = world.get_tile(pos) else {
        return;
    };

    match action {
        0 | 4 => {
            // KillTile / KillTileNoItem (flags1 == 0 means success)
            if flags1 == 0 {
                tile.set_active(false);
                tile.tile_id = 0;
                tile.frame_x = -1;
                tile.frame_y = -1;
                tile.set_slope(SlopeType::None);
                tile.set_in_active(false);
            }
        }
        1 | 21 => {
            // PlaceTile / ReplaceTile
            tile.set_active(true);
            tile.tile_id = flags1.max(0) as u16;
            tile.frame_x = 0;
            tile.frame_y = 0;
        }
        2 => {
            // KillWall
            if flags1 == 0 {
                tile.wall_id = 0;
            }
        }
        3 | 22 => {
            // PlaceWall / ReplaceWall
            tile.wall_id = flags1.max(0) as u16;
        }
        5 => tile.set_wire_red(true),
        6 => tile.set_wire_red(false),
        7 => {
            let next = match tile.slope() {
                SlopeType::None => SlopeType::HalfBrick,
                SlopeType::HalfBrick => SlopeType::SlopeDownRight,
                SlopeType::SlopeDownRight => SlopeType::SlopeDownLeft,
                SlopeType::SlopeDownLeft => SlopeType::SlopeUpRight,
                SlopeType::SlopeUpRight => SlopeType::SlopeUpLeft,
                SlopeType::SlopeUpLeft => SlopeType::None,
            };
            tile.set_slope(next);
        }
        8 => tile.set_actuator(true),
        9 => tile.set_actuator(false),
        10 => tile.set_wire_blue(true),
        11 => tile.set_wire_blue(false),
        12 => tile.set_wire_green(true),
        13 => tile.set_wire_green(false),
        14 => {
            let slope = match flags1 {
                1 => SlopeType::HalfBrick,
                2 => SlopeType::SlopeDownRight,
                3 => SlopeType::SlopeDownLeft,
                4 => SlopeType::SlopeUpRight,
                5 => SlopeType::SlopeUpLeft,
                _ => SlopeType::None,
            };
            tile.set_slope(slope);
        }
        16 => tile.set_wire_yellow(true),
        17 => tile.set_wire_yellow(false),
        _ => return,
    }

    world.set_tile(pos, tile);
}

fn apply_liquid_update(
    world: &WorldMap,
    tile_x: i16,
    tile_y: i16,
    liquid_amount: u8,
    liquid_type: u8,
) {
    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
    let Some(mut tile) = world.get_tile(pos) else {
        return;
    };
    if liquid_amount == 0 {
        tile.set_liquid(LiquidType::None, 0);
    } else {
        let kind = match liquid_type {
            0 => LiquidType::Water,
            1 => LiquidType::Lava,
            2 => LiquidType::Honey,
            3 => LiquidType::Shimmer,
            _ => LiquidType::Water,
        };
        tile.set_liquid(kind, liquid_amount);
    }
    world.set_tile(pos, tile);
}

fn apply_tile_paint_or_coating(
    world: &WorldMap,
    tile_x: i16,
    tile_y: i16,
    color: u8,
    coat_type: u8,
) {
    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
    let Some(mut tile) = world.get_tile(pos) else {
        return;
    };
    match coat_type {
        0 => tile.tile_color = color,
        1 => tile.set_fullbright_block(color != 0),
        2 => tile.set_invisible_block(color != 0),
        _ => return,
    }
    world.set_tile(pos, tile);
}

fn apply_wall_paint_or_coating(
    world: &WorldMap,
    tile_x: i16,
    tile_y: i16,
    color: u8,
    coat_type: u8,
) {
    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
    let Some(mut tile) = world.get_tile(pos) else {
        return;
    };
    match coat_type {
        0 => tile.wall_color = color,
        1 => tile.set_fullbright_wall(color != 0),
        2 => tile.set_invisible_wall(color != 0),
        _ => return,
    }
    world.set_tile(pos, tile);
}

fn default_player_info_packet(player_id: u8, name: &str) -> TerrariaPacket {
    TerrariaPacket::PlayerInfo {
        player_id,
        skin_variant: 0,
        voice_variant: 1,
        voice_pitch_offset: 0.0,
        hair: 1,
        name: name.to_string(),
        hair_dye: 0,
        hide_visuals: 0,
        hide_visuals2: 0,
        hide_misc: 0,
        hair_color: [215, 90, 55],
        skin_color: [255, 195, 160],
        eye_color: [105, 90, 75],
        shirt_color: [175, 165, 140],
        under_shirt_color: [160, 180, 215],
        pants_color: [255, 230, 175],
        shoe_color: [160, 105, 60],
        difficulty_flags: 0,
        torch_flags: 0,
        extra_flags: 0,
    }
}

/// Pure-Rust TCP client speaking Terraria 1.4.5.0 (`"Terraria315"`).
#[derive(Debug)]
pub struct TerrariaCompatClient {
    stream: TcpStream,
    player_index: u8,
    recv_buf: Vec<u8>,
    pending_packets: VecDeque<TerrariaPacket>,
}

impl TerrariaCompatClient {
    /// Connects to a Terraria 1.4.5.0 server and executes the complete `"Terraria315"` handshake.
    pub fn connect(
        addr: impl ToSocketAddrs,
        player_name: &str,
        password: Option<&str>,
    ) -> Result<(Self, TerrariaHandshakeResult), SessionError> {
        Self::connect_with_version(addr, TERRARIA_VERSION_STRING, player_name, password)
    }

    /// Connects with an explicit handshake version string (e.g. `"Terraria315"` or an older string
    /// to test server version rejection).
    pub fn connect_with_version(
        addr: impl ToSocketAddrs,
        version: &str,
        player_name: &str,
        password: Option<&str>,
    ) -> Result<(Self, TerrariaHandshakeResult), SessionError> {
        let mut stream = TcpStream::connect(addr)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;

        let mut recv_buf = Vec::with_capacity(8192);

        // 1. Send ConnectRequest(1)
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::ConnectRequest {
                version: version.to_string(),
            },
        )?;

        // 2. Receive RequestPassword(37) / Disconnect(2) / PlayerIndex(3)
        let player_index = loop {
            match read_packet_blocking(&mut stream, &mut recv_buf)? {
                TerrariaPacket::RequestPassword => {
                    write_packet_blocking(
                        &mut stream,
                        &TerrariaPacket::SendPassword {
                            password: password.unwrap_or("").to_string(),
                        },
                    )?;
                }
                TerrariaPacket::Disconnect { reason } => {
                    return Err(SessionError::Disconnected(reason.text));
                }
                TerrariaPacket::PlayerIndex { player_id, .. } => break player_id,
                other => return Err(SessionError::UnexpectedPacket(Box::new(other))),
            }
        };

        // 3. Send PlayerInfo(4), ClientUuid(68), PlayerHp(16), PlayerMana(42), PlayerBuffs(50),
        //    SyncLoadout(147), SyncEquipment(5), RequestWorldData(6)
        write_packet_blocking(
            &mut stream,
            &default_player_info_packet(player_index, player_name),
        )?;
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::ClientUuid {
                uuid: format!("00000000-0000-4000-8000-0000000003{:02x}", player_index),
            },
        )?;
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::PlayerHp {
                player_id: player_index,
                stat_life: 100,
                stat_life_max: 100,
            },
        )?;
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::PlayerMana {
                player_id: player_index,
                stat_mana: 20,
                stat_mana_max: 20,
            },
        )?;
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::PlayerBuffs {
                player_id: player_index,
                buffs: Vec::new(),
            },
        )?;
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::SyncLoadout {
                player_id: player_index,
                loadout_index: 0,
                accessory_visibility: 0,
            },
        )?;
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::SyncEquipment {
                player_id: player_index,
                slot: 0,
                stack: 1,
                prefix: 0,
                net_id: 3507, // Copper Shortsword
                flags: 0,
            },
        )?;
        write_packet_blocking(&mut stream, &TerrariaPacket::RequestWorldData)?;

        // 4. Receive WorldData(7)
        let (world_data, spawn_x, spawn_y) = loop {
            match read_packet_blocking(&mut stream, &mut recv_buf)? {
                pkt @ TerrariaPacket::WorldData { .. } => {
                    let (sx, sy) = match &pkt {
                        TerrariaPacket::WorldData {
                            spawn_x, spawn_y, ..
                        } => (*spawn_x, *spawn_y),
                        _ => unreachable!(),
                    };
                    break (pkt, sx, sy);
                }
                TerrariaPacket::Disconnect { reason } => {
                    return Err(SessionError::Disconnected(reason.text));
                }
                _ => {}
            }
        };

        // 5. Send RequestTileData(8)
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::RequestTileData {
                spawn_x: i32::from(spawn_x),
                spawn_y: i32::from(spawn_y),
                team: 0,
            },
        )?;

        // 6. Receive StatusText(9), TileSection(10), TileFrameSection(11), TimeSet(18),
        //    world entity syncs, and InitialSpawn(49) (or FinishedConnectingToServer(129))
        let mut status_texts = Vec::new();
        let mut tile_sections = Vec::new();
        let mut initial_time = None;
        let mut pending_packets = VecDeque::new();
        loop {
            match read_packet_blocking(&mut stream, &mut recv_buf)? {
                pkt @ TerrariaPacket::StatusText { .. } => {
                    status_texts.push(pkt);
                }
                pkt @ TerrariaPacket::TileSection { .. } => {
                    tile_sections.push(TileSectionBlock::from_packet(&pkt)?);
                }
                pkt @ TerrariaPacket::TimeSet { .. } => {
                    initial_time = Some(pkt);
                }
                TerrariaPacket::InitialSpawn | TerrariaPacket::FinishedConnectingToServer => break,
                TerrariaPacket::Disconnect { reason } => {
                    return Err(SessionError::Disconnected(reason.text));
                }
                other => {
                    pending_packets.push_back(other);
                }
            }
        }

        // 7. Send PlayerSpawn(12)
        write_packet_blocking(
            &mut stream,
            &TerrariaPacket::PlayerSpawn {
                player_id: player_index,
                spawn_x,
                spawn_y,
                respawn_timer: 0,
                number_of_deaths_pve: 0,
                number_of_deaths_pvp: 0,
                team: 0,
                context: 1, // SpawningIntoWorld
            },
        )?;

        stream.set_nonblocking(true)?;

        let client = Self {
            stream,
            player_index,
            recv_buf,
            pending_packets,
        };
        let result = TerrariaHandshakeResult {
            player_index,
            world_data,
            status_texts,
            tile_sections,
            initial_time,
        };
        Ok((client, result))
    }

    /// Returns the player slot assigned by the server during handshake.
    pub fn player_index(&self) -> u8 {
        self.player_index
    }

    /// Encodes and writes a single [`TerrariaPacket`] frame to the TCP stream.
    pub fn send_packet(&mut self, packet: &TerrariaPacket) -> Result<(), SessionError> {
        let frame = packet.try_encode_frame()?;
        let mut written = 0usize;
        let deadline = Instant::now() + Duration::from_secs(2);
        while written < frame.len() {
            match self.stream.write(&frame[written..]) {
                Ok(0) => return Err(SessionError::ConnectionClosed),
                Ok(n) => written += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return Err(SessionError::Timeout("socket write"));
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(SessionError::Io(e)),
            }
        }
        Ok(())
    }

    /// Non-blocking poll that reads all currently available frames from the server.
    pub fn poll_packets(&mut self) -> Result<Vec<TerrariaPacket>, SessionError> {
        let mut out = Vec::new();
        while let Some(pkt) = self.pending_packets.pop_front() {
            out.push(pkt);
        }
        self.pump_nonblocking_reads()?;
        while let Some(pkt) = self.try_pop_decoded_frame()? {
            out.push(pkt);
        }
        Ok(out)
    }

    /// Sends a `TileManipulation (17)` edit request to the server.
    pub fn send_tile_edit(
        &mut self,
        action: u8,
        tile_x: i16,
        tile_y: i16,
        flags1: i16,
        flags2: u8,
    ) -> Result<(), SessionError> {
        self.send_packet(&TerrariaPacket::TileManipulation {
            action,
            tile_x,
            tile_y,
            flags1,
            flags2,
        })
    }

    /// Sends a `NetModules (82)` `NetTextModule` chat message to the server.
    pub fn send_chat(&mut self, message: &str) -> Result<(), SessionError> {
        self.send_packet(&TerrariaPacket::chat_client_say(message))
    }

    /// Sends a `Ping (154)` packet and waits up to `timeout` for the matching echo, returning RTT.
    ///
    /// Any unrelated gameplay packets that arrive while waiting are preserved for the next
    /// [`Self::poll_packets`] call.
    pub fn ping(&mut self, timeout: Duration) -> Result<Duration, SessionError> {
        let started = Instant::now();
        self.send_packet(&TerrariaPacket::Ping)?;

        let deadline = started + timeout;
        loop {
            self.pump_nonblocking_reads()?;
            while let Some(pkt) = self.try_pop_decoded_frame()? {
                if pkt == TerrariaPacket::Ping {
                    return Ok(started.elapsed());
                }
                self.pending_packets.push_back(pkt);
            }
            if Instant::now() >= deadline {
                return Err(SessionError::Timeout("Ping(154) echo"));
            }
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// Sends a `Disconnect (2)` frame and cleanly shuts down the TCP connection.
    pub fn disconnect(mut self, reason: &str) -> Result<(), SessionError> {
        let _ = self.send_packet(&TerrariaPacket::Disconnect {
            reason: NetworkText::literal(reason),
        });
        let _ = self.stream.shutdown(Shutdown::Both);
        Ok(())
    }

    fn pump_nonblocking_reads(&mut self) -> Result<(), SessionError> {
        let mut scratch = [0u8; 8192];
        loop {
            match self.stream.read(&mut scratch) {
                Ok(0) => {
                    if self.recv_buf.is_empty() {
                        return Err(SessionError::ConnectionClosed);
                    }
                    break;
                }
                Ok(n) => self.recv_buf.extend_from_slice(&scratch[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(SessionError::Io(e)),
            }
        }
        Ok(())
    }

    fn try_pop_decoded_frame(&mut self) -> Result<Option<TerrariaPacket>, SessionError> {
        match TerrariaPacket::decode_frame(&self.recv_buf) {
            Ok((pkt, consumed)) => {
                self.recv_buf.drain(..consumed);
                Ok(Some(pkt))
            }
            Err(ProtocolError::Incomplete { .. }) => Ok(None),
            Err(e) => Err(SessionError::Protocol(e)),
        }
    }
}

fn write_packet_blocking(
    stream: &mut TcpStream,
    packet: &TerrariaPacket,
) -> Result<(), SessionError> {
    let frame = packet.try_encode_frame()?;
    stream.write_all(&frame)?;
    stream.flush()?;
    Ok(())
}

fn read_packet_blocking(
    stream: &mut TcpStream,
    recv_buf: &mut Vec<u8>,
) -> Result<TerrariaPacket, SessionError> {
    let mut scratch = [0u8; 4096];
    loop {
        match TerrariaPacket::decode_frame(recv_buf) {
            Ok((pkt, consumed)) => {
                recv_buf.drain(..consumed);
                return Ok(pkt);
            }
            Err(ProtocolError::Incomplete { .. }) => {}
            Err(e) => return Err(SessionError::Protocol(e)),
        }
        match stream.read(&mut scratch) {
            Ok(0) => return Err(SessionError::ConnectionClosed),
            Ok(n) => recv_buf.extend_from_slice(&scratch[..n]),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(SessionError::Io(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terraria_protocol::decode_server_chat_module;

    fn wait_for_packet<F>(
        client: &mut TerrariaCompatClient,
        timeout: Duration,
        mut predicate: F,
    ) -> TerrariaPacket
    where
        F: FnMut(&TerrariaPacket) -> bool,
    {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if let Ok(pkts) = client.poll_packets() {
                for pkt in pkts {
                    if predicate(&pkt) {
                        return pkt;
                    }
                }
            }
            thread::sleep(Duration::from_millis(2));
        }
        panic!("timed out waiting for expected packet");
    }

    #[test]
    fn test_terraria315_two_client_tcp_lifecycle_tiles_chat_controls_and_ping() {
        let config = TerrariaCompatServerConfig {
            world_name: "Terra315_Loopback".to_string(),
            world_id: 424_242,
            max_tiles_x: 96,
            max_tiles_y: 48,
            spawn_x: 48,
            spawn_y: 20,
            game_mode: 1,
            password: None,
            max_players: 4,
        };
        let mut server = TerrariaCompatServer::bind_default_world("127.0.0.1:0", config)
            .expect("bind TerrariaCompatServer");
        let addr = server.local_addr();

        // Client 1 connects & completes full Terraria315 handshake
        let (mut alice, alice_hs) =
            TerrariaCompatClient::connect(addr, "Alice", None).expect("Alice handshake");
        assert_eq!(alice_hs.player_index, 0);
        assert_eq!(alice.player_index(), 0);
        match &alice_hs.world_data {
            TerrariaPacket::WorldData {
                world_name,
                world_id,
                max_tiles_x,
                max_tiles_y,
                spawn_x,
                spawn_y,
                game_mode,
                ..
            } => {
                assert_eq!(world_name, "Terra315_Loopback");
                assert_eq!(*world_id, 424_242);
                assert_eq!((*max_tiles_x, *max_tiles_y), (96, 48));
                assert_eq!((*spawn_x, *spawn_y), (48, 20));
                assert_eq!(*game_mode, 1);
            }
            other => panic!("expected WorldData, got {other:?}"),
        }
        assert!(alice_hs.initial_time.is_some());
        assert!(
            !alice_hs.tile_sections.is_empty(),
            "Must receive at least one compressed TileSection(10)"
        );

        // Apply decoded TileSection(10) blocks into a fresh client WorldMap and verify terrain
        let client_world = WorldMap::new(96, 48);
        for section in &alice_hs.tile_sections {
            section.apply_to_world_map(&client_world);
        }
        let surface_tile = client_world.get_tile(TilePos::new(48, 20)).unwrap();
        assert!(surface_tile.is_active());
        assert_eq!(surface_tile.tile_id, 2); // Forest Grass
        let sky_tile = client_world.get_tile(TilePos::new(48, 10)).unwrap();
        assert!(!sky_tile.is_active());

        // Client 2 connects & completes handshake
        let (mut bob, bob_hs) =
            TerrariaCompatClient::connect(addr, "Bob", None).expect("Bob handshake");
        assert_eq!(bob_hs.player_index, 1);

        // Alice receives Bob's PlayerActive(14) + PlayerInfo(4)
        let bob_active = wait_for_packet(&mut alice, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::PlayerActive {
                    player_id: 1,
                    active: true
                }
            )
        });
        assert_eq!(
            bob_active,
            TerrariaPacket::PlayerActive {
                player_id: 1,
                active: true,
            }
        );

        // Alice edits a tile (PlaceTile: tile_id 30 = Wood Block at 48, 18)
        alice.send_tile_edit(1, 48, 18, 30, 0).unwrap();
        let relayed_tile = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::TileManipulation {
                    action: 1,
                    tile_x: 48,
                    tile_y: 18,
                    flags1: 30,
                    flags2: 0
                }
            )
        });
        assert!(matches!(
            relayed_tile,
            TerrariaPacket::TileManipulation { flags1: 30, .. }
        ));
        // Authoritative server WorldMap was mutated by TileManipulation(17)
        let server_tile = server.world().get_tile(TilePos::new(48, 18)).unwrap();
        assert!(server_tile.is_active());
        assert_eq!(server_tile.tile_id, 30);

        // Alice sends PlayerControls(13) -> Bob receives it with player_id = 0
        alice
            .send_packet(&TerrariaPacket::PlayerControls {
                player_id: 0,
                control_flags: 0x05,
                pulley_flags: 0x04,
                misc_flags: 0x00,
                sleeping_flags: 0x00,
                selected_item: 2,
                position: [768.0, 320.0],
                velocity: Some([3.5, -2.0]),
                mount_type: None,
                potion_of_return: None,
                net_camera_target: None,
            })
            .unwrap();
        let relayed_ctrl = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::PlayerControls {
                    player_id: 0,
                    selected_item: 2,
                    ..
                }
            )
        });
        assert!(matches!(
            relayed_ctrl,
            TerrariaPacket::PlayerControls {
                velocity: Some([vx, vy]),
                ..
            } if (vx - 3.5).abs() < 1e-4 && (vy + 2.0).abs() < 1e-4
        ));

        // Alice sends NetModules(82) text chat -> Bob receives server NetTextModule broadcast
        alice.send_chat("Hello from Terraria 1.4.5.0!").unwrap();
        let chat_pkt = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::NetModules {
                    module_id: NET_MODULE_TEXT,
                    ..
                }
            )
        });
        match chat_pkt {
            TerrariaPacket::NetModules { data, .. } => {
                let (author, text, color) = decode_server_chat_module(&data).unwrap();
                assert_eq!(author, 0);
                assert_eq!(text, NetworkText::literal("Hello from Terraria 1.4.5.0!"));
                assert_eq!(color, [255, 255, 255]);
            }
            other => panic!("unexpected packet: {other:?}"),
        }

        // Alice sends SyncLoadout(147) -> Bob receives it
        alice
            .send_packet(&TerrariaPacket::SyncLoadout {
                player_id: 0,
                loadout_index: 2,
                accessory_visibility: 0x00FF,
            })
            .unwrap();
        let loadout = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::SyncLoadout {
                    player_id: 0,
                    loadout_index: 2,
                    accessory_visibility: 0x00FF
                }
            )
        });
        assert!(matches!(loadout, TerrariaPacket::SyncLoadout { .. }));

        // Ping(154) round-trip echo
        let rtt = alice
            .ping(Duration::from_secs(2))
            .expect("Ping(154) round-trip must succeed");
        assert!(rtt < Duration::from_secs(2));

        // Clean disconnect: Alice disconnects -> Bob receives PlayerActive(14) active=false for slot 0
        alice.disconnect("Done exploring").unwrap();
        let dc_active = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::PlayerActive {
                    player_id: 0,
                    active: false
                }
            )
        });
        assert_eq!(
            dc_active,
            TerrariaPacket::PlayerActive {
                player_id: 0,
                active: false,
            }
        );

        bob.disconnect("Goodbye").unwrap();
        server.shutdown();
    }

    #[test]
    fn test_terraria_version_mismatch_rejected_with_disconnect() {
        let config = TerrariaCompatServerConfig {
            max_tiles_x: 32,
            max_tiles_y: 32,
            spawn_x: 16,
            spawn_y: 16,
            ..TerrariaCompatServerConfig::default()
        };
        let mut server =
            TerrariaCompatServer::bind_default_world("127.0.0.1:0", config).expect("bind server");
        let addr = server.local_addr();

        let err =
            TerrariaCompatClient::connect_with_version(addr, "Terraria279", "OldClient", None)
                .expect_err("Terraria279 must be rejected by Terraria315 server");
        match err {
            SessionError::Disconnected(reason) => {
                assert!(
                    reason.contains("Terraria315") && reason.contains("Terraria279"),
                    "unexpected disconnect reason: {reason}"
                );
            }
            other => panic!("expected SessionError::Disconnected, got {other:?}"),
        }
        assert_eq!(server.connected_player_count(), 0);
        server.shutdown();
    }

    #[test]
    fn test_terraria_password_challenge_accepts_right_and_rejects_wrong() {
        let config = TerrariaCompatServerConfig {
            max_tiles_x: 32,
            max_tiles_y: 32,
            spawn_x: 16,
            spawn_y: 16,
            password: Some("moonlord-1450".to_string()),
            ..TerrariaCompatServerConfig::default()
        };
        let mut server =
            TerrariaCompatServer::bind_default_world("127.0.0.1:0", config).expect("bind server");
        let addr = server.local_addr();

        // Wrong password rejected with Disconnect(2)
        let bad = TerrariaCompatClient::connect(addr, "Intruder", Some("wrong-pass"))
            .expect_err("wrong password must be rejected");
        match bad {
            SessionError::Disconnected(reason) => {
                assert!(
                    reason.to_lowercase().contains("password"),
                    "unexpected disconnect reason: {reason}"
                );
            }
            other => panic!("expected SessionError::Disconnected, got {other:?}"),
        }

        // Empty password rejected with Disconnect(2)
        let empty = TerrariaCompatClient::connect(addr, "NoPass", None)
            .expect_err("missing password must be rejected");
        assert!(matches!(empty, SessionError::Disconnected(_)));

        // Correct password succeeds end-to-end
        let (client, hs) = TerrariaCompatClient::connect(addr, "Trusted", Some("moonlord-1450"))
            .expect("correct password must succeed");
        assert_eq!(hs.player_index, 0);
        client.disconnect("Leaving").unwrap();
        server.shutdown();
    }

    #[test]
    fn test_terraria315_expanded_relays_world_mutations_request_section_and_host_token() {
        let config = TerrariaCompatServerConfig {
            world_name: "ExpandedRelayWorld".to_string(),
            world_id: 991_450,
            max_tiles_x: 96,
            max_tiles_y: 48,
            spawn_x: 48,
            spawn_y: 20,
            game_mode: 0,
            password: None,
            max_players: 4,
        };
        let mut server = TerrariaCompatServer::bind_default_world("127.0.0.1:0", config)
            .expect("bind TerrariaCompatServer");
        let addr = server.local_addr();

        let (mut alice, _) =
            TerrariaCompatClient::connect(addr, "Alice", None).expect("Alice connect");
        let (mut bob, _) = TerrariaCompatClient::connect(addr, "Bob", None).expect("Bob connect");

        // Wait until Alice sees Bob active in-game
        let _ = wait_for_packet(&mut alice, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::PlayerActive {
                    player_id: 1,
                    active: true
                }
            )
        });

        // 1. LiquidUpdate(48): mutates authoritative WorldMap liquid & relays to Bob
        alice
            .send_packet(&TerrariaPacket::LiquidUpdate {
                tile_x: 48,
                tile_y: 19,
                liquid_amount: 210,
                liquid_type: 3, // Shimmer
            })
            .unwrap();
        let bob_liquid = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::LiquidUpdate {
                    tile_x: 48,
                    tile_y: 19,
                    liquid_amount: 210,
                    liquid_type: 3
                }
            )
        });
        assert!(matches!(bob_liquid, TerrariaPacket::LiquidUpdate { .. }));
        let server_liq_tile = server.world().get_tile(TilePos::new(48, 19)).unwrap();
        assert_eq!(server_liq_tile.liquid(), (LiquidType::Shimmer, 210));

        // 2. SyncTilePaintOrCoating(63) & SyncWallPaintOrCoating(64): mutate paint/coating & relay
        alice
            .send_packet(&TerrariaPacket::SyncTilePaintOrCoating {
                tile_x: 48,
                tile_y: 20,
                color: 14,
                coat_type: 0, // Paint color
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::SyncTilePaintOrCoating {
                    tile_x: 48,
                    tile_y: 20,
                    color: 14,
                    coat_type: 0
                }
            )
        });

        alice
            .send_packet(&TerrariaPacket::SyncTilePaintOrCoating {
                tile_x: 48,
                tile_y: 20,
                color: 1,
                coat_type: 1, // Illuminant coating
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::SyncTilePaintOrCoating {
                    tile_x: 48,
                    tile_y: 20,
                    color: 1,
                    coat_type: 1
                }
            )
        });

        alice
            .send_packet(&TerrariaPacket::SyncWallPaintOrCoating {
                tile_x: 48,
                tile_y: 22,
                color: 7,
                coat_type: 0, // Wall paint color
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::SyncWallPaintOrCoating {
                    tile_x: 48,
                    tile_y: 22,
                    color: 7,
                    coat_type: 0
                }
            )
        });

        let painted_tile = server.world().get_tile(TilePos::new(48, 20)).unwrap();
        assert_eq!(painted_tile.tile_color, 14);
        assert!(painted_tile.fullbright_block());
        let painted_wall = server.world().get_tile(TilePos::new(48, 22)).unwrap();
        assert_eq!(painted_wall.wall_color, 7);

        // 3. TeamChange(45), HitSwitch(59), TeleportEntity(65), ChestName(69), BugCatching(70),
        //    SyncEmoteBubble(91), and ShimmerActions(146) live relays
        alice
            .send_packet(&TerrariaPacket::TeamChange {
                player_id: 99, // server normalizes to Alice's slot 0
                team: 2,
            })
            .unwrap();
        let relayed_team = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::TeamChange {
                    player_id: 0,
                    team: 2
                }
            )
        });
        assert_eq!(
            relayed_team,
            TerrariaPacket::TeamChange {
                player_id: 0,
                team: 2
            }
        );

        alice
            .send_packet(&TerrariaPacket::HitSwitch {
                tile_x: 50,
                tile_y: 19,
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::HitSwitch {
                    tile_x: 50,
                    tile_y: 19
                }
            )
        });

        alice
            .send_packet(&TerrariaPacket::TeleportEntity {
                flags: 0x08,
                target_id: 0,
                position: [768.0, 288.0],
                style: 2,
                extra_info: Some(7),
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::TeleportEntity {
                    target_id: 0,
                    style: 2,
                    extra_info: Some(7),
                    ..
                }
            )
        });

        alice
            .send_packet(&TerrariaPacket::ChestName {
                chest_id: 1,
                tile_x: 45,
                tile_y: 19,
                name: "Base Vault".to_string(),
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::ChestName {
                    chest_id: 1,
                    ref name,
                    ..
                } if name == "Base Vault"
            )
        });

        alice
            .send_packet(&TerrariaPacket::BugCatching {
                npc_id: 12,
                player_id: 99, // normalized to slot 0
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::BugCatching {
                    npc_id: 12,
                    player_id: 0
                }
            )
        });

        alice
            .send_packet(&TerrariaPacket::SyncEmoteBubble {
                emote_id: 55,
                anchor_type: 1,
                details: Some(crate::terraria_protocol::EmoteBubbleDetails {
                    entity_id: 0,
                    lifetime_ticks: 300,
                    emote: 21,
                    metadata: None,
                }),
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::SyncEmoteBubble {
                    emote_id: 55,
                    details: Some(crate::terraria_protocol::EmoteBubbleDetails { emote: 21, .. }),
                    ..
                }
            )
        });

        alice
            .send_packet(&TerrariaPacket::ShimmerActions {
                action: 1,
                position: Some([768.0, 304.0]),
                amount: Some(500),
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::ShimmerActions {
                    action: 1,
                    amount: Some(500),
                    ..
                }
            )
        });

        // 4. RequestSection(159) -> server streams compressed TileSection(10) containing live edits
        bob.send_packet(&TerrariaPacket::RequestSection {
            section_x: 0,
            section_y: 0,
        })
        .unwrap();
        let section_pkt = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(p, TerrariaPacket::TileSection { .. })
        });
        let block = TileSectionBlock::from_packet(&section_pkt)
            .expect("RequestSection response must decode as compressed TileSectionBlock");
        let synced_world = WorldMap::new(96, 48);
        block.apply_to_world_map(&synced_world);
        assert_eq!(
            synced_world
                .get_tile(TilePos::new(48, 19))
                .unwrap()
                .liquid(),
            (LiquidType::Shimmer, 210)
        );
        let synced_painted = synced_world.get_tile(TilePos::new(48, 20)).unwrap();
        assert_eq!(synced_painted.tile_color, 14);
        assert!(synced_painted.fullbright_block());

        // 5. HostToken(161) round-trip over live TCP
        alice
            .send_packet(&TerrariaPacket::HostToken {
                token: "host-session-token-315".to_string(),
            })
            .unwrap();
        let echoed_token = wait_for_packet(&mut alice, Duration::from_secs(2), |p| {
            matches!(p, TerrariaPacket::HostToken { .. })
        });
        assert_eq!(
            echoed_token,
            TerrariaPacket::HostToken {
                token: "host-session-token-315".to_string(),
            }
        );

        alice.disconnect("Done").unwrap();
        bob.disconnect("Done").unwrap();
        server.shutdown();
    }

    #[test]
    fn test_terraria315_newly_typed_live_relays_tcp_loopback() {
        let config = TerrariaCompatServerConfig {
            world_name: "LiveRelaysPass4".to_string(),
            world_id: 1_450_999,
            max_tiles_x: 96,
            max_tiles_y: 48,
            spawn_x: 48,
            spawn_y: 20,
            game_mode: 0,
            password: None,
            max_players: 4,
        };
        let mut server = TerrariaCompatServer::bind_default_world("127.0.0.1:0", config)
            .expect("bind TerrariaCompatServer");
        let addr = server.local_addr();

        let (mut alice, _) =
            TerrariaCompatClient::connect(addr, "Alice", None).expect("Alice connect");
        let (mut bob, _) = TerrariaCompatClient::connect(addr, "Bob", None).expect("Bob connect");

        // Ensure both clients are InGame before testing live relays
        let _ = wait_for_packet(&mut alice, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::PlayerActive {
                    player_id: 1,
                    active: true
                }
            )
        });

        // 1. OpenSignResponse(47) edit + peer broadcast, followed by OpenSignRequest(46) server lookup
        alice
            .send_packet(&TerrariaPacket::OpenSignResponse {
                sign_id: 3,
                tile_x: 48,
                tile_y: 19,
                text: "Welcome to 1.4.5.0!".to_string(),
                player_id: 99, // normalized by server to Alice's slot 0
                sign_flags: 0x01,
            })
            .unwrap();
        let relayed_sign = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::OpenSignResponse {
                    sign_id: 3,
                    tile_x: 48,
                    tile_y: 19,
                    player_id: 0,
                    ..
                }
            )
        });
        assert_eq!(
            relayed_sign,
            TerrariaPacket::OpenSignResponse {
                sign_id: 3,
                tile_x: 48,
                tile_y: 19,
                text: "Welcome to 1.4.5.0!".to_string(),
                player_id: 0,
                sign_flags: 0x01,
            }
        );

        bob.send_packet(&TerrariaPacket::OpenSignRequest {
            tile_x: 48,
            tile_y: 19,
        })
        .unwrap();
        let fetched_sign = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::OpenSignResponse {
                    sign_id: 3,
                    tile_x: 48,
                    tile_y: 19,
                    player_id: 1,
                    ..
                }
            )
        });
        assert_eq!(
            fetched_sign,
            TerrariaPacket::OpenSignResponse {
                sign_id: 3,
                tile_x: 48,
                tile_y: 19,
                text: "Welcome to 1.4.5.0!".to_string(),
                player_id: 1,
                sign_flags: 0x01,
            }
        );

        // 2. LockAndUnlock(52): lock chest (3) and unlock chest (1)
        alice
            .send_packet(&TerrariaPacket::LockAndUnlock {
                lock_type: 3,
                tile_x: 45,
                tile_y: 19,
            })
            .unwrap();
        let locked = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::LockAndUnlock {
                    lock_type: 3,
                    tile_x: 45,
                    tile_y: 19
                }
            )
        });
        assert_eq!(
            locked,
            TerrariaPacket::LockAndUnlock {
                lock_type: 3,
                tile_x: 45,
                tile_y: 19,
            }
        );

        alice
            .send_packet(&TerrariaPacket::LockAndUnlock {
                lock_type: 1,
                tile_x: 45,
                tile_y: 19,
            })
            .unwrap();
        let _ = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::LockAndUnlock {
                    lock_type: 1,
                    tile_x: 45,
                    tile_y: 19
                }
            )
        });

        // 3. ItemRotationAndAnimation(41) normalized relay
        alice
            .send_packet(&TerrariaPacket::ItemRotationAndAnimation {
                player_id: 77,
                item_rotation: 1.5,
                item_animation: 22,
            })
            .unwrap();
        let relayed_rot = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::ItemRotationAndAnimation {
                    player_id: 0,
                    item_animation: 22,
                    ..
                }
            )
        });
        assert!(matches!(
            relayed_rot,
            TerrariaPacket::ItemRotationAndAnimation {
                player_id: 0,
                item_rotation,
                item_animation: 22
            } if (item_rotation - 1.5).abs() < 1e-5
        ));

        // 4. ToggleParty(111) server toggle + relay
        alice.send_packet(&TerrariaPacket::ToggleParty).unwrap();
        let relayed_party = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(p, TerrariaPacket::ToggleParty)
        });
        assert_eq!(relayed_party, TerrariaPacket::ToggleParty);

        // 5. LandGolfBallInCup(128) normalized relay
        alice
            .send_packet(&TerrariaPacket::LandGolfBallInCup {
                player_id: 88,
                tile_x: 52,
                tile_y: 20,
                hits: 3,
                projectile_id: 721,
            })
            .unwrap();
        let relayed_golf = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::LandGolfBallInCup {
                    player_id: 0,
                    hits: 3,
                    ..
                }
            )
        });
        assert_eq!(
            relayed_golf,
            TerrariaPacket::LandGolfBallInCup {
                player_id: 0,
                tile_x: 52,
                tile_y: 20,
                hits: 3,
                projectile_id: 721,
            }
        );

        // 6. UpdatePlayerLuckFactors(134) normalized relay
        alice
            .send_packet(&TerrariaPacket::UpdatePlayerLuckFactors {
                player_id: 88,
                ladybug_luck_time_left: 5400,
                torch_luck: 0.2,
                luck_potion: 3,
                has_garden_gnome_nearby: true,
                broken_mirror_bad_luck: false,
                equipment_based_luck_bonus: 0.05,
                coin_luck: 0.2,
                kite_luck_level: 1,
            })
            .unwrap();
        let relayed_luck = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::UpdatePlayerLuckFactors {
                    player_id: 0,
                    ladybug_luck_time_left: 5400,
                    luck_potion: 3,
                    has_garden_gnome_nearby: true,
                    ..
                }
            )
        });
        assert!(matches!(
            relayed_luck,
            TerrariaPacket::UpdatePlayerLuckFactors {
                player_id: 0,
                coin_luck,
                ..
            } if (coin_luck - 0.2).abs() < 1e-5
        ));

        // 7. SyncItemsWithShimmer(145) relay
        alice
            .send_packet(&TerrariaPacket::SyncItemsWithShimmer {
                item_id: 17,
                position: [768.0, 312.0],
                velocity: [0.0, -1.5],
                stack: 1,
                prefix: 0,
                no_delay: 0,
                net_id: 5335,
                shimmered: true,
                shimmer_time: 0.75,
            })
            .unwrap();
        let relayed_shimmer_item = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::SyncItemsWithShimmer {
                    item_id: 17,
                    shimmered: true,
                    ..
                }
            )
        });
        assert!(matches!(
            relayed_shimmer_item,
            TerrariaPacket::SyncItemsWithShimmer {
                item_id: 17,
                net_id: 5335,
                shimmered: true,
                shimmer_time,
                ..
            } if (shimmer_time - 0.75).abs() < 1e-5
        ));

        // 8. SyncItemDespawn(151) relay
        alice
            .send_packet(&TerrariaPacket::SyncItemDespawn { item_id: 17 })
            .unwrap();
        let relayed_despawn = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(p, TerrariaPacket::SyncItemDespawn { item_id: 17 })
        });
        assert_eq!(
            relayed_despawn,
            TerrariaPacket::SyncItemDespawn { item_id: 17 }
        );

        // 9. Emoji(120) normalized relay
        alice
            .send_packet(&TerrariaPacket::Emoji {
                player_id: 99,
                emote_id: 42,
            })
            .unwrap();
        let relayed_emoji = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::Emoji {
                    player_id: 0,
                    emote_id: 42
                }
            )
        });
        assert_eq!(
            relayed_emoji,
            TerrariaPacket::Emoji {
                player_id: 0,
                emote_id: 42,
            }
        );

        // 10. PlayLegacySound(132) relay
        alice
            .send_packet(&TerrariaPacket::PlayLegacySound {
                position: [768.0, 320.0],
                sound_index: 2,
                style: Some(14),
                volume_scale: Some(0.9),
                pitch_offset: Some(-0.1),
            })
            .unwrap();
        let relayed_sound = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(
                p,
                TerrariaPacket::PlayLegacySound {
                    sound_index: 2,
                    style: Some(14),
                    ..
                }
            )
        });
        assert!(matches!(
            relayed_sound,
            TerrariaPacket::PlayLegacySound {
                sound_index: 2,
                style: Some(14),
                volume_scale: Some(v),
                pitch_offset: Some(po),
                ..
            } if (v - 0.9).abs() < 1e-5 && (po + 0.1).abs() < 1e-5
        ));

        // 11. ExtraSpawnSectionLoaded(158) server ack + peer relay
        alice
            .send_packet(&TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 99 })
            .unwrap();
        let ack_extra = wait_for_packet(&mut alice, Duration::from_secs(2), |p| {
            matches!(p, TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 0 })
        });
        assert_eq!(
            ack_extra,
            TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 0 }
        );
        let relayed_extra = wait_for_packet(&mut bob, Duration::from_secs(2), |p| {
            matches!(p, TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 0 })
        });
        assert_eq!(
            relayed_extra,
            TerrariaPacket::ExtraSpawnSectionLoaded { player_id: 0 }
        );

        alice.disconnect("Done").unwrap();
        bob.disconnect("Done").unwrap();
        server.shutdown();
    }
}
