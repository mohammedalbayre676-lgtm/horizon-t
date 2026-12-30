//! Client network session manager, handshake state machine, and sync dispatcher.

use crate::packet::{
    NetError, NetPacket, TileChangeAction, PROTOCOL_VERSION_1_4_5_0, VERSION_STRING_1_4_5_0,
};
use crate::transport::{SessionTransport, TcpEndpoint};
use glam::Vec2;
use std::collections::HashMap;
use std::net::TcpStream;
use terraria_core::prelude::{Direction, TilePos};

/// Client connection status state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientConnectionState {
    Disconnected,
    Connecting,
    Handshaking,
    Connected,
}

/// Peer player state tracked on the client.
#[derive(Debug, Clone, PartialEq)]
pub struct PeerPlayerState {
    pub id: u8,
    pub name: String,
    pub difficulty: u8,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub direction: Direction,
    pub visible_armor: [u16; 3],
}

/// High-level client events emitted by `NetClient::tick()`.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientEvent {
    /// Server accepted connection and provided assigned slot ID and world data header.
    Connected {
        assigned_id: u8,
        world_header: NetPacket,
    },
    /// A peer player updated their kinematic position, velocity, and health.
    PeerPlayerSync(NetPacket),
    PeerArmor {
        player_id: u8,
        armor: [u16; 3],
    },
    /// A peer player joined the world or updated their profile info.
    PeerPlayerJoined {
        player_id: u8,
        name: String,
    },
    /// World tile was modified (mined, placed, hammered, or fluid level changed).
    TileChanged(NetPacket),
    /// Authoritative terrain received from the host.
    TerrainChunk(NetPacket),
    GuestInventory(NetPacket),
    EncounterFrame(NetPacket),
    ProjectileFrame(NetPacket),
    /// Server synchronized an NPC mob / boss state.
    NpcSynced(NetPacket),
    /// Incoming text or announcement message.
    ChatMessage {
        sender_id: u8,
        text: String,
    },
    /// Server closed connection or kicked client.
    Disconnected {
        reason: String,
    },
    /// A peer player disconnected from the server.
    PeerDisconnected {
        player_id: u8,
    },
    /// A projectile was spawned or updated.
    ProjectileSynced(NetPacket),
    /// A player toggled PvP or team.
    PvpToggled {
        player_id: u8,
        pvp: bool,
        team: u8,
    },
    /// Server authoritatively teleported a player (this client or a peer).
    PlayerTeleport {
        player_id: u8,
        position: Vec2,
    },
    /// Server-authoritative visible fishing bobber and bite state for a player.
    FishingState {
        player_id: u8,
        active: bool,
        bobber: Vec2,
        biting: bool,
    },
}

/// Terraria v1.4.5.0 multiplayer client.
pub struct NetClient {
    player_id: Option<u8>,
    player_name: String,
    state: ClientConnectionState,
    transport: SessionTransport,
    world_header: Option<NetPacket>,
    peer_players: HashMap<u8, PeerPlayerState>,
}

impl NetClient {
    /// Connects to a remote server over TCP and initiates the protocol handshake.
    pub fn connect_tcp(addr: &str, player_name: &str) -> Result<Self, NetError> {
        Self::connect_tcp_with_key_and_password(addr, player_name, None, "")
    }

    /// Connects to a remote server over TCP with a session password.
    pub fn connect_tcp_with_password(
        addr: &str,
        player_name: &str,
        password: &str,
    ) -> Result<Self, NetError> {
        Self::connect_tcp_with_key_and_password(addr, player_name, None, password)
    }

    pub fn connect_tcp_with_key(
        addr: &str,
        player_name: &str,
        guest_key: Option<crate::packet::GuestKey>,
    ) -> Result<Self, NetError> {
        Self::connect_tcp_with_key_and_password(addr, player_name, guest_key, "")
    }

    /// Connects to a remote server over TCP with both an optional guest key and a session password.
    pub fn connect_tcp_with_key_and_password(
        addr: &str,
        player_name: &str,
        guest_key: Option<crate::packet::GuestKey>,
        password: &str,
    ) -> Result<Self, NetError> {
        let stream = TcpStream::connect(addr)?;
        let endpoint = TcpEndpoint::new(stream)?;
        let transport = SessionTransport::Tcp(endpoint);
        Self::from_transport_with_key_and_password(transport, player_name, guest_key, password)
    }

    /// Initializes a client from an existing `SessionTransport` (in-memory or pre-opened TCP).
    pub fn from_transport(
        transport: SessionTransport,
        player_name: &str,
    ) -> Result<Self, NetError> {
        Self::from_transport_with_key_and_password(transport, player_name, None, "")
    }

    /// Initializes a client from an existing `SessionTransport` with a session password.
    pub fn from_transport_with_password(
        transport: SessionTransport,
        player_name: &str,
        password: &str,
    ) -> Result<Self, NetError> {
        Self::from_transport_with_key_and_password(transport, player_name, None, password)
    }

    fn from_transport_with_key_and_password(
        mut transport: SessionTransport,
        player_name: &str,
        guest_key: Option<crate::packet::GuestKey>,
        password: &str,
    ) -> Result<Self, NetError> {
        // Transmit initial Terraria v1.4.5.0 ConnectRequest (MessageID.Hello)
        let handshake = NetPacket::ConnectRequest {
            protocol_version: PROTOCOL_VERSION_1_4_5_0,
            version_string: VERSION_STRING_1_4_5_0.to_string(),
            guest_key,
            password: password.to_string(),
        };
        transport.send(&handshake)?;

        Ok(Self {
            player_id: None,
            player_name: player_name.to_string(),
            state: ClientConnectionState::Handshaking,
            transport,
            world_header: None,
            peer_players: HashMap::new(),
        })
    }

    /// Current connection state.
    #[inline]
    pub fn state(&self) -> ClientConnectionState {
        self.state
    }

    /// Returns true if client has fully completed handshake and joined world.
    #[inline]
    pub fn is_connected(&self) -> bool {
        self.state == ClientConnectionState::Connected && self.transport.is_connected()
    }

    /// Server-assigned player slot ID (0..254), available once handshake completes.
    #[inline]
    pub fn player_id(&self) -> Option<u8> {
        self.player_id
    }

    /// Player display name.
    #[inline]
    pub fn player_name(&self) -> &str {
        &self.player_name
    }

    /// Authoritative world data header received from server.
    #[inline]
    pub fn world_header(&self) -> Option<&NetPacket> {
        self.world_header.as_ref()
    }

    /// State of a specific peer player.
    pub fn peer(&self, id: u8) -> Option<&PeerPlayerState> {
        self.peer_players.get(&id)
    }

    /// Map of all currently tracked peer players in the session.
    #[inline]
    pub fn peers(&self) -> &HashMap<u8, PeerPlayerState> {
        &self.peer_players
    }

    /// Transmits a raw `NetPacket` over the transport.
    pub fn send(&mut self, packet: NetPacket) -> Result<(), NetError> {
        self.transport.send(&packet)
    }

    /// Transmits 60 Hz kinematic position, velocity, and health update.
    pub fn send_player_sync(
        &mut self,
        pos: Vec2,
        vel: Vec2,
        hp: i32,
        max_hp: i32,
        direction: Direction,
    ) -> Result<(), NetError> {
        let id = self.player_id.unwrap_or(0);
        self.send(NetPacket::PlayerSync {
            id,
            pos,
            vel,
            hp,
            max_hp,
            direction,
        })
    }

    /// Transmits tile modification, placement, or destruction update.
    pub fn send_tile_change(
        &mut self,
        x: i32,
        y: i32,
        tile_id: u16,
        action: TileChangeAction,
        wall_id: u16,
        liquid: u8,
    ) -> Result<(), NetError> {
        self.send(NetPacket::TileChange {
            x,
            y,
            tile_id,
            action,
            wall_id,
            liquid,
        })
    }

    /// Transmits a public chat message.
    pub fn send_chat(&mut self, text: &str) -> Result<(), NetError> {
        let sender_id = self.player_id.unwrap_or(0);
        self.send(NetPacket::ChatMessage {
            sender_id,
            text: text.to_string(),
        })
    }

    /// Requests that the server cast or reel in the local player's fishing line at `target_tile`.
    pub fn send_fishing_cast_request(&mut self, target_tile: TilePos) -> Result<(), NetError> {
        self.send(NetPacket::FishingCastRequest { target_tile })
    }

    /// Gracefully disconnects from the server with a reason.
    pub fn disconnect(&mut self, reason: &str) -> Result<(), NetError> {
        let dc = NetPacket::Disconnect {
            reason: reason.to_string(),
        };
        let _ = self.transport.send(&dc);
        self.transport.close();
        self.state = ClientConnectionState::Disconnected;
        Ok(())
    }

    /// Polls the network transport, handles handshake progression, updates peer state,
    /// and returns all newly received `ClientEvent`s.
    pub fn tick(&mut self) -> Result<Vec<ClientEvent>, NetError> {
        if !self.transport.is_connected() {
            if self.state != ClientConnectionState::Disconnected {
                self.state = ClientConnectionState::Disconnected;
                return Ok(vec![ClientEvent::Disconnected {
                    reason: "Connection closed by remote host".to_string(),
                }]);
            }
            return Ok(Vec::new());
        }

        let packets = self.transport.poll_incoming()?;
        let mut events = Vec::new();

        for packet in packets {
            match packet {
                NetPacket::PlayerInfo {
                    player_id,
                    name,
                    difficulty,
                } => {
                    if self.player_id.is_none() {
                        // Slot assigned by server
                        self.player_id = Some(player_id);

                        // Acknowledge slot and confirm player name to server
                        let confirm_info = NetPacket::PlayerInfo {
                            player_id,
                            name: self.player_name.clone(),
                            difficulty,
                        };
                        let _ = self.transport.send(&confirm_info);

                        if let Some(header) = &self.world_header {
                            self.state = ClientConnectionState::Connected;
                            events.push(ClientEvent::Connected {
                                assigned_id: player_id,
                                world_header: header.clone(),
                            });
                        }
                    } else if Some(player_id) == self.player_id {
                        // Echo or self-state update, no action required
                    } else {
                        // Peer joined or updated info
                        self.peer_players
                            .entry(player_id)
                            .and_modify(|p| {
                                p.name = name.clone();
                                p.difficulty = difficulty;
                            })
                            .or_insert_with(|| PeerPlayerState {
                                id: player_id,
                                name: name.clone(),
                                difficulty,
                                pos: Vec2::ZERO,
                                vel: Vec2::ZERO,
                                hp: 100,
                                max_hp: 100,
                                direction: Direction::Right,
                                visible_armor: [0; 3],
                            });
                        events.push(ClientEvent::PeerPlayerJoined { player_id, name });
                    }
                }
                NetPacket::WorldDataHeader { .. } => {
                    self.world_header = Some(packet.clone());
                    if let Some(assigned_id) = self.player_id {
                        self.state = ClientConnectionState::Connected;
                        events.push(ClientEvent::Connected {
                            assigned_id,
                            world_header: packet,
                        });
                    }
                }
                NetPacket::PlayerSync {
                    id,
                    pos,
                    vel,
                    hp,
                    max_hp,
                    direction,
                } => {
                    if Some(id) != self.player_id {
                        let peer = self
                            .peer_players
                            .entry(id)
                            .or_insert_with(|| PeerPlayerState {
                                id,
                                name: format!("Player_{}", id),
                                difficulty: 0,
                                pos,
                                vel,
                                hp,
                                max_hp,
                                direction,
                                visible_armor: [0; 3],
                            });
                        peer.pos = pos;
                        peer.vel = vel;
                        peer.hp = hp;
                        peer.max_hp = max_hp;
                        peer.direction = direction;

                        events.push(ClientEvent::PeerPlayerSync(NetPacket::PlayerSync {
                            id,
                            pos,
                            vel,
                            hp,
                            max_hp,
                            direction,
                        }));
                    }
                }
                NetPacket::TileChange { .. } => {
                    events.push(ClientEvent::TileChanged(packet));
                }
                NetPacket::TerrainChunk { .. } => {
                    if self.is_connected() {
                        events.push(ClientEvent::TerrainChunk(packet));
                    }
                }
                NetPacket::GuestInventory { .. } if self.is_connected() => {
                    events.push(ClientEvent::GuestInventory(packet));
                }
                NetPacket::PeerArmor { player_id, armor } => {
                    if self.is_connected() {
                        if let Some(peer) = self.peer_players.get_mut(&player_id) {
                            peer.visible_armor = armor;
                            events.push(ClientEvent::PeerArmor { player_id, armor });
                        }
                    }
                }
                NetPacket::BuildRequest { .. }
                | NetPacket::MechanismRequest { .. }
                | NetPacket::CraftRequest { .. }
                | NetPacket::InventoryMove(_)
                | NetPacket::QuickHeal
                | NetPacket::CastRequest { .. }
                | NetPacket::UseManaCrystal
                | NetPacket::FishingCastRequest { .. }
                | NetPacket::GuestInventory { .. } => {}
                NetPacket::EncounterFrame { .. } if self.is_connected() => {
                    events.push(ClientEvent::EncounterFrame(packet));
                }
                NetPacket::ProjectileFrame { .. } if self.is_connected() => {
                    events.push(ClientEvent::ProjectileFrame(packet));
                }
                NetPacket::MeleeRequest { .. }
                | NetPacket::BowRequest { .. }
                | NetPacket::ProjectileFrame { .. }
                | NetPacket::EncounterFrame { .. } => {}
                NetPacket::NpcSync { .. } => {
                    events.push(ClientEvent::NpcSynced(packet));
                }
                NetPacket::ChatMessage { sender_id, text } => {
                    events.push(ClientEvent::ChatMessage { sender_id, text });
                }
                NetPacket::Disconnect { reason } => {
                    self.state = ClientConnectionState::Disconnected;
                    self.transport.close();
                    events.push(ClientEvent::Disconnected { reason });
                }
                NetPacket::ConnectRequest { .. } => {
                    // Clients do not process ConnectRequest
                }
                NetPacket::PeerDisconnected { player_id } => {
                    self.peer_players.remove(&player_id);
                    events.push(ClientEvent::PeerDisconnected { player_id });
                }
                NetPacket::SyncProjectile { .. } => {
                    events.push(ClientEvent::ProjectileSynced(packet));
                }
                NetPacket::TogglePvp {
                    player_id,
                    pvp,
                    team,
                } => {
                    events.push(ClientEvent::PvpToggled {
                        player_id,
                        pvp,
                        team,
                    });
                }
                NetPacket::PlayerTeleport {
                    player_id,
                    position,
                } => {
                    if self.is_connected() {
                        if Some(player_id) != self.player_id {
                            if let Some(peer) = self.peer_players.get_mut(&player_id) {
                                peer.pos = position;
                                peer.vel = Vec2::ZERO;
                            }
                        }
                        events.push(ClientEvent::PlayerTeleport {
                            player_id,
                            position,
                        });
                    }
                }
                NetPacket::FishingState {
                    player_id,
                    active,
                    bobber,
                    biting,
                } => {
                    if self.is_connected() {
                        events.push(ClientEvent::FishingState {
                            player_id,
                            active,
                            bobber,
                            biting,
                        });
                    }
                }
            }
        }

        Ok(events)
    }
}
