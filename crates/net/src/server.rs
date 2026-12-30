//! Server session manager, client ID allocator, and packet relay engine.

use crate::client::NetClient;
use crate::packet::{
    NetError, NetPacket, TileChangeAction, PROTOCOL_VERSION_1_4_5_0, VERSION_STRING_1_4_5_0,
};
use crate::transport::{SessionTransport, TcpEndpoint};
use glam::Vec2;
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener};
use terraria_core::prelude::{Direction, TilePos};

/// Handshake connection state for a server session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Handshaking,
    Connected,
}

/// Server-side authoritative state of a connected player.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerPlayerState {
    pub id: u8,
    pub name: String,
    pub difficulty: u8,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub direction: Direction,
    pub connected: bool,
}

impl ServerPlayerState {
    /// Creates a default player state for a newly assigned slot.
    pub fn new(id: u8, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            difficulty: 0,
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            hp: 100,
            max_hp: 100,
            direction: Direction::Right,
            connected: true,
        }
    }

    /// Converts this state into a 60 Hz kinematic `PlayerSync` packet.
    pub fn to_sync_packet(&self) -> NetPacket {
        NetPacket::PlayerSync {
            id: self.id,
            pos: self.pos,
            vel: self.vel,
            hp: self.hp,
            max_hp: self.max_hp,
            direction: self.direction,
        }
    }
}

/// A connected client session managed by `NetServer`.
#[derive(Debug)]
pub struct ServerSession {
    pub player_id: u8,
    pub name: String,
    pub transport: SessionTransport,
    pub state: SessionState,
    pub player_state: ServerPlayerState,
    frozen_position: Option<Vec2>,
}

/// High-level events emitted by `NetServer::tick()`.
#[derive(Debug, Clone, PartialEq)]
pub enum ServerEvent {
    /// Client completed handshake and joined the server.
    ClientConnected {
        player_id: u8,
        name: String,
        guest_key: Option<crate::packet::GuestKey>,
    },
    /// Client transmitted an authoritative position/health update.
    PlayerMoved {
        player_id: u8,
        pos: Vec2,
        vel: Vec2,
        hp: i32,
        max_hp: i32,
        direction: Direction,
    },
    /// Client modified world tile/wall/wire/liquid.
    TileModified {
        player_id: u8,
        x: i32,
        y: i32,
        tile_id: u16,
        action: TileChangeAction,
        wall_id: u16,
        liquid: u8,
    },
    /// The application can validate an edit against world and session state.
    BuildRequested {
        player_id: u8,
        x: i32,
        y: i32,
        item_id: u16,
    },
    MechanismRequested {
        player_id: u8,
        x: i32,
        y: i32,
    },
    CraftRequested {
        player_id: u8,
        recipe_id: u16,
    },
    InventoryMoveRequested {
        player_id: u8,
        request: crate::packet::InventoryMove,
    },
    QuickHealRequested {
        player_id: u8,
    },
    MeleeRequested {
        player_id: u8,
        direction: Direction,
    },
    BowRequested {
        player_id: u8,
        aim: Vec2,
    },
    CastRequested {
        player_id: u8,
        item_id: u16,
        aim: Vec2,
    },
    ManaCrystalRequested {
        player_id: u8,
    },
    /// Client requested a fishing cast or reel-in at `target_tile`.
    FishingCastRequest {
        player_id: u8,
        target_tile: TilePos,
    },
    /// Server or authoritative client synchronized an NPC.
    NpcSynced {
        npc_id: i16,
        npc_type: i32,
        pos: Vec2,
        hp: i32,
    },
    /// Player or server sent a chat message.
    ChatMessage {
        sender_id: u8,
        text: String,
    },
    /// Client disconnected or connection dropped.
    ClientDisconnected {
        player_id: u8,
        reason: String,
    },
}

/// Terraria v1.4.5.0 authoritative multiplayer server.
pub struct NetServer {
    world_header: NetPacket,
    max_players: usize,
    tcp_listener: Option<TcpListener>,
    sessions: HashMap<u8, ServerSession>,
    host_combat: bool,
    password: Option<String>,
}

impl NetServer {
    /// Initializes a new server with the authoritative world header.
    pub fn new(world_header: NetPacket) -> Self {
        Self {
            world_header,
            max_players: 255,
            tcp_listener: None,
            sessions: HashMap::new(),
            host_combat: false,
            password: None,
        }
    }

    /// Sets or clears the optional session password required during client handshake.
    /// An empty or `None` password disables password authentication.
    pub fn set_password(&mut self, password: Option<String>) {
        self.password = password.filter(|p| !p.is_empty());
    }

    /// Returns true if clients must supply a non-empty password to join.
    #[inline]
    pub fn requires_password(&self) -> bool {
        self.password.as_deref().is_some_and(|p| !p.is_empty())
    }

    /// Keep health and enemy state under the application host's control.
    pub fn enable_host_combat(&mut self) {
        self.host_combat = true;
    }

    pub fn set_player_health(&mut self, client_id: u8, hp: u8) {
        if let Some(session) = self.sessions.get_mut(&client_id) {
            session.player_state.hp = i32::from(hp.min(100));
        }
    }

    pub fn set_frozen_position(&mut self, client_id: u8, position: Option<Vec2>) {
        if let Some(session) = self.sessions.get_mut(&client_id) {
            session.frozen_position = position;
            if let Some(position) = position {
                session.player_state.pos = position;
                session.player_state.vel = Vec2::ZERO;
            }
        }
    }

    /// Maximum simultaneous player slots (default 255).
    #[inline]
    pub fn max_players(&self) -> usize {
        self.max_players
    }

    /// Sets the maximum simultaneous player capacity.
    pub fn set_max_players(&mut self, max: usize) {
        self.max_players = max.min(255);
    }

    /// Number of currently active sessions.
    #[inline]
    pub fn connected_count(&self) -> usize {
        self.sessions
            .values()
            .filter(|s| s.state == SessionState::Connected)
            .count()
    }

    /// Returns a reference to a player state if connected.
    pub fn player(&self, client_id: u8) -> Option<&ServerPlayerState> {
        self.sessions.get(&client_id).map(|s| &s.player_state)
    }

    /// Returns a map of all player states.
    pub fn players(&self) -> HashMap<u8, &ServerPlayerState> {
        self.sessions
            .iter()
            .map(|(&id, s)| (id, &s.player_state))
            .collect()
    }

    /// Returns true if the client ID has an active connection.
    pub fn is_slot_connected(&self, client_id: u8) -> bool {
        self.sessions
            .get(&client_id)
            .map(|s| s.state == SessionState::Connected && s.transport.is_connected())
            .unwrap_or(false)
    }

    /// Authoritative world data header.
    #[inline]
    pub fn world_header(&self) -> &NetPacket {
        &self.world_header
    }

    /// Updates authoritative world data header.
    pub fn set_world_header(&mut self, header: NetPacket) {
        self.world_header = header;
    }

    /// Binds a TCP listener socket on the specified address in non-blocking mode.
    pub fn bind_tcp(&mut self, addr: &str) -> Result<SocketAddr, NetError> {
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        let local_addr = listener.local_addr()?;
        self.tcp_listener = Some(listener);
        log::info!("NetServer listening on TCP {}", local_addr);
        Ok(local_addr)
    }

    /// Establishes an in-memory client connection, bypassing OS network sockets.
    /// Returns the initialized `NetClient`.
    pub fn connect_in_memory(&mut self, player_name: &str) -> Result<NetClient, NetError> {
        self.connect_in_memory_with_password(player_name, "")
    }

    /// Establishes an in-memory client connection with a session password.
    pub fn connect_in_memory_with_password(
        &mut self,
        player_name: &str,
        password: &str,
    ) -> Result<NetClient, NetError> {
        let slot = self.allocate_slot().ok_or(NetError::ServerFull)?;
        let (client_transport, server_transport) = SessionTransport::in_memory_pair();

        let session = ServerSession {
            player_id: slot,
            name: player_name.to_string(),
            transport: server_transport,
            state: SessionState::Handshaking,
            player_state: ServerPlayerState::new(slot, player_name),
            frozen_position: None,
        };
        self.sessions.insert(slot, session);

        let client =
            NetClient::from_transport_with_password(client_transport, player_name, password)?;
        Ok(client)
    }

    /// Broadcasts a packet to all connected clients, optionally excluding one slot.
    pub fn broadcast(&mut self, packet: &NetPacket, exclude: Option<u8>) {
        for (&slot, session) in &mut self.sessions {
            if Some(slot) != exclude && session.state == SessionState::Connected {
                let _ = session.transport.send(packet);
            }
        }
    }

    /// Sends a packet directly to a specific connected client.
    pub fn send_to(&mut self, client_id: u8, packet: &NetPacket) -> Result<(), NetError> {
        let session = self
            .sessions
            .get_mut(&client_id)
            .ok_or(NetError::SessionNotFound(client_id))?;
        session.transport.send(packet)
    }

    /// Synchronizes an authoritative NPC entity and broadcasts to all clients.
    pub fn sync_npc(&mut self, npc_packet: &NetPacket) -> Result<(), NetError> {
        self.broadcast(npc_packet, None);
        Ok(())
    }

    /// Authoritatively teleports a player to `position`, updating the server's tracked
    /// player state (if stored) and broadcasting `PlayerTeleport` to the target guest
    /// and all connected peers.
    pub fn teleport_player(&mut self, player_id: u8, position: Vec2) -> Result<(), NetError> {
        if !position.is_finite() {
            return Err(NetError::NonFiniteFloat);
        }
        if let Some(session) = self.sessions.get_mut(&player_id) {
            session.player_state.pos = position;
            session.player_state.vel = Vec2::ZERO;
            if session.frozen_position.is_some() {
                session.frozen_position = Some(position);
            }
        }
        let packet = NetPacket::PlayerTeleport {
            player_id,
            position,
        };
        self.broadcast(&packet, None);
        Ok(())
    }

    /// Broadcasts authoritative fishing bobber and bite state to all connected peers
    /// (both the caster and observers), keeping catch inventory private.
    pub fn broadcast_fishing_state(
        &mut self,
        player_id: u8,
        active: bool,
        bobber: Vec2,
        biting: bool,
    ) -> Result<(), NetError> {
        if !bobber.is_finite() {
            return Err(NetError::NonFiniteFloat);
        }
        let packet = NetPacket::FishingState {
            player_id,
            active,
            bobber,
            biting,
        };
        self.broadcast(&packet, None);
        Ok(())
    }

    /// Disconnects a client with a specified reason.
    pub fn disconnect_client(&mut self, client_id: u8, reason: &str) -> Result<(), NetError> {
        if let Some(mut session) = self.sessions.remove(&client_id) {
            let dc_packet = NetPacket::Disconnect {
                reason: reason.to_string(),
            };
            let _ = session.transport.send(&dc_packet);
            session.transport.close();
            Ok(())
        } else {
            Err(NetError::SessionNotFound(client_id))
        }
    }

    /// Finds the first free slot ID in `0..self.max_players`.
    fn allocate_slot(&self) -> Option<u8> {
        (0..(self.max_players as u8)).find(|&slot| !self.sessions.contains_key(&slot))
    }

    /// Main server tick loop: accepts incoming TCP connections, polls client packets,
    /// advances handshakes, updates player state, broadcasts changes, and emits events.
    pub fn tick(&mut self) -> Result<Vec<ServerEvent>, NetError> {
        // 1. Accept new TCP connections
        self.accept_incoming_tcp();

        let mut events = Vec::new();
        let mut to_broadcast: Vec<(Option<u8>, NetPacket)> = Vec::new();
        let mut to_send_direct: Vec<(u8, NetPacket)> = Vec::new();
        let mut disconnected_slots: Vec<(u8, String)> = Vec::new();
        let mut newly_connected: Vec<u8> = Vec::new();

        // 2. Poll all active sessions
        for (&slot, session) in &mut self.sessions {
            if !session.transport.is_connected() {
                disconnected_slots.push((slot, "Connection closed by remote host".to_string()));
                continue;
            }

            let incoming = match session.transport.poll_incoming() {
                Ok(pkts) => pkts,
                Err(e) => {
                    disconnected_slots.push((slot, format!("Transport error: {}", e)));
                    continue;
                }
            };

            for packet in incoming {
                if session.state == SessionState::Handshaking
                    && !matches!(
                        packet,
                        NetPacket::ConnectRequest { .. } | NetPacket::Disconnect { .. }
                    )
                {
                    log::warn!(
                        "Session {} sent {} while handshaking; rejected",
                        slot,
                        packet.packet_name()
                    );
                    continue;
                }

                match packet {
                    NetPacket::ConnectRequest {
                        protocol_version,
                        version_string,
                        guest_key,
                        password,
                    } => {
                        if session.state != SessionState::Handshaking {
                            continue;
                        }
                        if protocol_version != PROTOCOL_VERSION_1_4_5_0
                            || version_string != VERSION_STRING_1_4_5_0
                        {
                            to_send_direct.push((
                                slot,
                                NetPacket::Disconnect {
                                    reason: format!(
                                        "Version mismatch: expected {} ({}), got {} ({})",
                                        PROTOCOL_VERSION_1_4_5_0,
                                        VERSION_STRING_1_4_5_0,
                                        protocol_version,
                                        version_string
                                    ),
                                },
                            ));
                            disconnected_slots
                                .push((slot, "Protocol version mismatch".to_string()));
                            break;
                        } else if self
                            .password
                            .as_deref()
                            .is_some_and(|expected| !expected.is_empty() && password != expected)
                        {
                            to_send_direct.push((
                                slot,
                                NetPacket::Disconnect {
                                    reason: "Incorrect server password".to_string(),
                                },
                            ));
                            disconnected_slots
                                .push((slot, "Incorrect server password".to_string()));
                            break;
                        } else {
                            session.state = SessionState::Connected;
                            newly_connected.push(slot);

                            // Send slot assignment confirmation
                            to_send_direct.push((
                                slot,
                                NetPacket::PlayerInfo {
                                    player_id: slot,
                                    name: session.name.clone(),
                                    difficulty: session.player_state.difficulty,
                                },
                            ));

                            // Send authoritative world data header
                            to_send_direct.push((slot, self.world_header.clone()));

                            events.push(ServerEvent::ClientConnected {
                                player_id: slot,
                                name: session.name.clone(),
                                guest_key,
                            });
                        }
                    }
                    NetPacket::PlayerInfo {
                        player_id: _,
                        name,
                        difficulty,
                    } => {
                        session.name = name.clone();
                        session.player_state.name = name.clone();
                        session.player_state.difficulty = difficulty;

                        // Relay new/updated player info to all other players
                        to_broadcast.push((
                            Some(slot),
                            NetPacket::PlayerInfo {
                                player_id: slot,
                                name,
                                difficulty,
                            },
                        ));
                    }
                    NetPacket::PlayerSync {
                        id: _,
                        pos,
                        vel,
                        hp,
                        max_hp,
                        direction,
                    } => {
                        let (pos, vel) = session
                            .frozen_position
                            .map_or((pos, vel), |position| (position, Vec2::ZERO));
                        session.player_state.pos = pos;
                        session.player_state.vel = vel;
                        if !self.host_combat {
                            session.player_state.hp = hp;
                            session.player_state.max_hp = max_hp;
                        }
                        let hp = session.player_state.hp;
                        let max_hp = session.player_state.max_hp;
                        session.player_state.direction = direction;

                        // Authoritative broadcast: ensure slot ID matches session
                        let authoritative_sync = NetPacket::PlayerSync {
                            id: slot,
                            pos,
                            vel,
                            hp,
                            max_hp,
                            direction,
                        };
                        to_broadcast.push((Some(slot), authoritative_sync));

                        events.push(ServerEvent::PlayerMoved {
                            player_id: slot,
                            pos,
                            vel,
                            hp,
                            max_hp,
                            direction,
                        });
                    }
                    NetPacket::TileChange {
                        x,
                        y,
                        tile_id,
                        action,
                        wall_id,
                        liquid,
                    } => {
                        let tile_packet = NetPacket::TileChange {
                            x,
                            y,
                            tile_id,
                            action,
                            wall_id,
                            liquid,
                        };
                        to_broadcast.push((Some(slot), tile_packet));

                        events.push(ServerEvent::TileModified {
                            player_id: slot,
                            x,
                            y,
                            tile_id,
                            action,
                            wall_id,
                            liquid,
                        });
                    }
                    NetPacket::NpcSync {
                        npc_id,
                        npc_type,
                        pos,
                        vel,
                        hp,
                        max_hp,
                        target,
                        direction,
                    } => {
                        if self.host_combat {
                            continue;
                        }
                        let npc_pkt = NetPacket::NpcSync {
                            npc_id,
                            npc_type,
                            pos,
                            vel,
                            hp,
                            max_hp,
                            target,
                            direction,
                        };
                        to_broadcast.push((Some(slot), npc_pkt));

                        events.push(ServerEvent::NpcSynced {
                            npc_id,
                            npc_type,
                            pos,
                            hp,
                        });
                    }
                    NetPacket::ChatMessage { sender_id: _, text } => {
                        let chat_pkt = NetPacket::ChatMessage {
                            sender_id: slot,
                            text: text.clone(),
                        };
                        to_broadcast.push((None, chat_pkt));

                        events.push(ServerEvent::ChatMessage {
                            sender_id: slot,
                            text,
                        });
                    }
                    NetPacket::Disconnect { reason } => {
                        disconnected_slots.push((slot, reason));
                    }
                    NetPacket::WorldDataHeader { .. } => {
                        // Clients cannot push world data headers to server
                        log::warn!(
                            "Client {} attempted to send WorldDataHeader; rejected",
                            slot
                        );
                    }
                    NetPacket::TerrainChunk { .. }
                    | NetPacket::GuestInventory { .. }
                    | NetPacket::PeerArmor { .. }
                    | NetPacket::ProjectileFrame { .. }
                    | NetPacket::EncounterFrame { .. }
                    | NetPacket::PlayerTeleport { .. }
                    | NetPacket::FishingState { .. } => {
                        // Only the host publishes authoritative snapshots, teleports, and fishing state.
                    }
                    NetPacket::FishingCastRequest { target_tile } => {
                        events.push(ServerEvent::FishingCastRequest {
                            player_id: slot,
                            target_tile,
                        });
                    }
                    NetPacket::MeleeRequest { direction } => {
                        events.push(ServerEvent::MeleeRequested {
                            player_id: slot,
                            direction,
                        });
                    }
                    NetPacket::BowRequest { aim } => {
                        events.push(ServerEvent::BowRequested {
                            player_id: slot,
                            aim,
                        });
                    }
                    NetPacket::CastRequest { item_id, aim } => {
                        events.push(ServerEvent::CastRequested {
                            player_id: slot,
                            item_id,
                            aim,
                        })
                    }
                    NetPacket::UseManaCrystal => {
                        events.push(ServerEvent::ManaCrystalRequested { player_id: slot })
                    }
                    NetPacket::BuildRequest { x, y, item_id } => {
                        events.push(ServerEvent::BuildRequested {
                            player_id: slot,
                            x,
                            y,
                            item_id,
                        });
                    }
                    NetPacket::MechanismRequest { x, y } => {
                        events.push(ServerEvent::MechanismRequested {
                            player_id: slot,
                            x,
                            y,
                        });
                    }
                    NetPacket::CraftRequest { recipe_id } => {
                        events.push(ServerEvent::CraftRequested {
                            player_id: slot,
                            recipe_id,
                        });
                    }
                    NetPacket::InventoryMove(request) => {
                        events.push(ServerEvent::InventoryMoveRequested {
                            player_id: slot,
                            request,
                        });
                    }
                    NetPacket::QuickHeal => {
                        events.push(ServerEvent::QuickHealRequested { player_id: slot })
                    }
                    NetPacket::PeerDisconnected { .. } => {
                        log::warn!(
                            "Client {} attempted to send PeerDisconnected; rejected",
                            slot
                        );
                    }
                    NetPacket::SyncProjectile {
                        id,
                        owner: _,
                        proj_type,
                        pos,
                        vel,
                        damage,
                    } => {
                        if self.host_combat {
                            continue;
                        }
                        to_broadcast.push((
                            Some(slot),
                            NetPacket::SyncProjectile {
                                id,
                                owner: slot,
                                proj_type,
                                pos,
                                vel,
                                damage,
                            },
                        ));
                    }
                    NetPacket::TogglePvp {
                        player_id: _,
                        pvp,
                        team,
                    } => {
                        to_broadcast.push((
                            Some(slot),
                            NetPacket::TogglePvp {
                                player_id: slot,
                                pvp,
                                team,
                            },
                        ));
                    }
                }
            }
        }

        // 3. Send peer catch-up for newly connected clients
        for &new_slot in &newly_connected {
            let new_player_name = self
                .sessions
                .get(&new_slot)
                .map(|s| s.name.clone())
                .unwrap_or_default();
            let new_player_diff = self
                .sessions
                .get(&new_slot)
                .map(|s| s.player_state.difficulty)
                .unwrap_or(0);

            for (&other_slot, other_sess) in &self.sessions {
                if other_slot != new_slot && other_sess.state == SessionState::Connected {
                    // Send other player info and sync to newcomer
                    to_send_direct.push((
                        new_slot,
                        NetPacket::PlayerInfo {
                            player_id: other_slot,
                            name: other_sess.name.clone(),
                            difficulty: other_sess.player_state.difficulty,
                        },
                    ));
                    to_send_direct.push((new_slot, other_sess.player_state.to_sync_packet()));

                    // Send newcomer's info to other player
                    to_send_direct.push((
                        other_slot,
                        NetPacket::PlayerInfo {
                            player_id: new_slot,
                            name: new_player_name.clone(),
                            difficulty: new_player_diff,
                        },
                    ));
                }
            }
        }

        // 4. Dispatch targeted messages
        for (target_slot, packet) in to_send_direct {
            if let Some(session) = self.sessions.get_mut(&target_slot) {
                let _ = session.transport.send(&packet);
            }
        }

        // 5. Dispatch broadcasts
        for (exclude, packet) in to_broadcast {
            for (&slot, session) in &mut self.sessions {
                if Some(slot) != exclude && session.state == SessionState::Connected {
                    let _ = session.transport.send(&packet);
                }
            }
        }

        // 6. Handle disconnected slots
        for (slot, reason) in disconnected_slots {
            if let Some(mut session) = self.sessions.remove(&slot) {
                let was_connected = session.state == SessionState::Connected;
                session.transport.close();
                if was_connected {
                    self.broadcast(&NetPacket::PeerDisconnected { player_id: slot }, None);
                    events.push(ServerEvent::ClientDisconnected {
                        player_id: slot,
                        reason: reason.clone(),
                    });
                }
            }
        }

        Ok(events)
    }

    /// Internal helper to accept non-blocking TCP connections.
    fn accept_incoming_tcp(&mut self) {
        if let Some(listener) = &self.tcp_listener {
            loop {
                match listener.accept() {
                    Ok((stream, addr)) => {
                        log::info!("Incoming TCP connection from {}", addr);
                        if let Some(slot) = self.allocate_slot() {
                            match TcpEndpoint::new(stream) {
                                Ok(ep) => {
                                    let session = ServerSession {
                                        player_id: slot,
                                        name: String::new(),
                                        transport: SessionTransport::Tcp(ep),
                                        state: SessionState::Handshaking,
                                        player_state: ServerPlayerState::new(slot, ""),
                                        frozen_position: None,
                                    };
                                    self.sessions.insert(slot, session);
                                }
                                Err(e) => {
                                    log::error!("Failed to initialize TCP session: {}", e);
                                }
                            }
                        } else {
                            log::warn!("Server full; rejecting connection from {}", addr);
                            if let Ok(mut ep) = TcpEndpoint::new(stream) {
                                let dc = NetPacket::Disconnect {
                                    reason: "Server is full".to_string(),
                                };
                                let _ = ep.send(&dc);
                                ep.close();
                            }
                        }
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                    Err(e) => {
                        log::error!("TCP accept error: {}", e);
                        break;
                    }
                }
            }
        }
    }
}
