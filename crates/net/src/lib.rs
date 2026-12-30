//! Terraria v1.4.5.0 Multiplayer Protocol & Client/Server Sync Engine (`terraria_net`).
//!
//! Provides binary packet framing, serialization, session transport (in-memory and TCP),
//! authoritative server slot management, and client synchronization state machines.

pub mod client;
pub mod packet;
pub mod server;
pub mod terraria_protocol;
pub mod terraria_session;
pub mod transport;

pub use client::{ClientConnectionState, ClientEvent, NetClient, PeerPlayerState};
pub use packet::{
    NetError, NetPacket, TileChangeAction, PACKET_ID_CHAT_MESSAGE, PACKET_ID_CONNECT_REQUEST,
    PACKET_ID_DISCONNECT, PACKET_ID_FISHING_CAST_REQUEST, PACKET_ID_FISHING_STATE,
    PACKET_ID_NPC_SYNC, PACKET_ID_PEER_DISCONNECTED, PACKET_ID_PLAYER_INFO, PACKET_ID_PLAYER_SYNC,
    PACKET_ID_PLAYER_TELEPORT, PACKET_ID_SYNC_PROJECTILE, PACKET_ID_TILE_CHANGE,
    PACKET_ID_TOGGLE_PVP, PACKET_ID_WORLD_DATA_HEADER, PROTOCOL_VERSION_1_4_5_0,
    VERSION_STRING_1_4_5_0,
};
pub use server::{NetServer, ServerEvent, ServerPlayerState, SessionState};
pub use terraria_protocol::{
    is_unused_message_id, EmoteBubbleDetails, MessageId, NetBestiaryUpdate,
    NetCreativePowerPayload, NetLiquidEntry, NetTeleportPylonEvent, NetworkText, ProtocolError,
    QuickStackChestsPayload, TeDisplayDollSyncData, TerrariaPacket, TerrariaProtocolError,
    TileEntityShareData, TileSectionBlock, TileSectionChest, TileSectionEntity, TileSectionSign,
    TileSectionTile, TrackedProjectileRef, NET_MODULE_AMBIENCE, NET_MODULE_BANNERS,
    NET_MODULE_BESTIARY, NET_MODULE_CRAFTING_REQUESTS, NET_MODULE_CREATIVE_POWERS,
    NET_MODULE_CREATIVE_POWER_PERMISSIONS, NET_MODULE_CREATIVE_UNLOCKS_REPORT, NET_MODULE_LIQUID,
    NET_MODULE_PARTICLES, NET_MODULE_PING, NET_MODULE_TELEPORT_PYLON, NET_MODULE_TEXT,
    TERRARIA_ACTIVE_MESSAGE_ID_COUNT, TERRARIA_CUR_RELEASE, TERRARIA_MESSAGE_ID_COUNT,
    TERRARIA_VERSION_STRING,
};
pub use terraria_session::{
    SessionError, TerrariaCompatClient, TerrariaCompatServer, TerrariaCompatServerConfig,
    TerrariaHandshakeResult,
};
pub use transport::{InMemoryEndpoint, SessionTransport, TcpEndpoint};

/// Convenience re-exports for multiplayer networking.
pub mod prelude {
    pub use super::client::{ClientConnectionState, ClientEvent, NetClient, PeerPlayerState};
    pub use super::packet::{
        NetError, NetPacket, TileChangeAction, PROTOCOL_VERSION_1_4_5_0, VERSION_STRING_1_4_5_0,
    };
    pub use super::server::{NetServer, ServerEvent, ServerPlayerState, SessionState};
    pub use super::terraria_protocol::{
        is_unused_message_id, EmoteBubbleDetails, MessageId, NetBestiaryUpdate,
        NetCreativePowerPayload, NetLiquidEntry, NetTeleportPylonEvent, NetworkText, ProtocolError,
        QuickStackChestsPayload, TeDisplayDollSyncData, TerrariaPacket, TerrariaProtocolError,
        TileEntityShareData, TileSectionBlock, TileSectionChest, TileSectionEntity,
        TileSectionSign, TileSectionTile, TrackedProjectileRef, NET_MODULE_AMBIENCE,
        NET_MODULE_BANNERS, NET_MODULE_BESTIARY, NET_MODULE_CRAFTING_REQUESTS,
        NET_MODULE_CREATIVE_POWERS, NET_MODULE_CREATIVE_POWER_PERMISSIONS,
        NET_MODULE_CREATIVE_UNLOCKS_REPORT, NET_MODULE_LIQUID, NET_MODULE_PARTICLES,
        NET_MODULE_PING, NET_MODULE_TELEPORT_PYLON, NET_MODULE_TEXT,
        TERRARIA_ACTIVE_MESSAGE_ID_COUNT, TERRARIA_CUR_RELEASE, TERRARIA_MESSAGE_ID_COUNT,
        TERRARIA_VERSION_STRING,
    };
    pub use super::terraria_session::{
        SessionError, TerrariaCompatClient, TerrariaCompatServer, TerrariaCompatServerConfig,
        TerrariaHandshakeResult,
    };
    pub use super::transport::{InMemoryEndpoint, SessionTransport, TcpEndpoint};
}

#[cfg(test)]
mod tests {
    #[test]
    fn terrain_chunk_roundtrip_includes_all_tile_fields_and_rejects_bad_runs() {
        use crate::NetPacket;
        use terraria_core::prelude::CHUNK_AREA;
        use terraria_world::tile::Tile;

        let mut tiles = vec![Tile::EMPTY; CHUNK_AREA];
        tiles[17] = Tile {
            tile_id: 701,
            frame_x: 18,
            frame_y: 54,
            wall_id: 311,
            liquid_amount: 142,
            liquid_type: 3,
            flags: 5,
            wire_flags: 9,
            tile_color: 10,
            wall_color: 12,
            _padding: [3, 0],
        };
        let packet = NetPacket::TerrainChunk { x: 10, y: 2, tiles };
        let frame = packet.encode_frame().unwrap();
        assert!(frame.len() < 128);
        assert_eq!(
            NetPacket::decode_frame(&frame).unwrap(),
            Some((packet.clone(), frame.len()))
        );

        let mut bad = packet.encode_payload().unwrap();
        bad[8..10].copy_from_slice(&0_u16.to_le_bytes());
        assert!(NetPacket::decode_payload(packet.packet_id(), &bad).is_err());
        bad[8..10].copy_from_slice(&(CHUNK_AREA as u16 + 1).to_le_bytes());
        assert!(NetPacket::decode_payload(packet.packet_id(), &bad).is_err());
    }
    use super::*;
    use glam::Vec2;
    use terraria_core::prelude::{Direction, TilePos};

    fn sample_world_header() -> NetPacket {
        NetPacket::WorldDataHeader {
            time: 13500.0,
            is_day: true,
            moon_phase: 0,
            max_tiles_x: 8400,
            max_tiles_y: 2400,
            spawn_x: 4200,
            spawn_y: 1200,
            world_surface: 700.0,
            rock_layer: 1100.0,
            world_id: 12345678,
            world_name: "HorizonWorld_rust".to_string(),
            game_mode: 0,
        }
    }

    #[test]
    fn test_packet_roundtrip_all_variants() {
        let packets = vec![
            NetPacket::ConnectRequest {
                protocol_version: PROTOCOL_VERSION_1_4_5_0,
                version_string: VERSION_STRING_1_4_5_0.to_string(),
                guest_key: Some(crate::packet::GuestKey([31; 32])),
                password: "secret-password".to_string(),
            },
            NetPacket::ConnectRequest {
                protocol_version: PROTOCOL_VERSION_1_4_5_0,
                version_string: VERSION_STRING_1_4_5_0.to_string(),
                guest_key: None,
                password: String::new(),
            },
            NetPacket::PlayerInfo {
                player_id: 3,
                name: "HorizonPlayer".to_string(),
                difficulty: 1,
            },
            NetPacket::PlayerSync {
                id: 3,
                pos: Vec2::new(1420.5, 850.25),
                vel: Vec2::new(3.5, -7.0),
                hp: 175,
                max_hp: 200,
                direction: Direction::Right,
            },
            sample_world_header(),
            NetPacket::TileChange {
                x: 1050,
                y: 420,
                tile_id: 1,
                action: TileChangeAction::PlaceTile,
                wall_id: 0,
                liquid: 0,
            },
            NetPacket::NpcSync {
                npc_id: 42,
                npc_type: 1,
                pos: Vec2::new(500.0, 300.0),
                vel: Vec2::new(-1.0, 0.0),
                hp: 50,
                max_hp: 50,
                target: 0,
                direction: Direction::Left,
            },
            NetPacket::ChatMessage {
                sender_id: 0,
                text: "Welcome to Horizon-T multiplayer!".to_string(),
            },
            NetPacket::Disconnect {
                reason: "Kicked by server: Invalid protocol frame".to_string(),
            },
            NetPacket::PeerDisconnected { player_id: 2 },
            NetPacket::SyncProjectile {
                id: 17,
                owner: 1,
                proj_type: 4,
                pos: Vec2::new(120.0, 240.0),
                vel: Vec2::new(6.5, -2.0),
                damage: 25,
            },
            NetPacket::TogglePvp {
                player_id: 1,
                pvp: true,
                team: 3,
            },
            NetPacket::PlayerTeleport {
                player_id: 2,
                position: Vec2::new(640.5, 320.25),
            },
            NetPacket::MechanismRequest { x: 12, y: 34 },
            NetPacket::FishingCastRequest {
                target_tile: TilePos::new(145, 82),
            },
            NetPacket::FishingState {
                player_id: 2,
                active: true,
                bobber: Vec2::new(2320.5, 1312.25),
                biting: true,
            },
            NetPacket::FishingState {
                player_id: 2,
                active: false,
                bobber: Vec2::ZERO,
                biting: false,
            },
        ];

        for pkt in packets {
            let frame = pkt.encode_frame().expect("Failed to encode frame");
            let decoded = NetPacket::decode_frame(&frame)
                .expect("Failed to decode frame")
                .expect("Frame was incomplete");
            assert_eq!(decoded.0, pkt, "Packet mismatch for {}", pkt.packet_name());
            assert_eq!(decoded.1, frame.len(), "Consumed bytes mismatch");
        }
    }

    #[test]
    fn test_frame_streaming_and_split_buffers() {
        let pkt = NetPacket::ChatMessage {
            sender_id: 2,
            text: "Testing partial buffer streaming".to_string(),
        };
        let frame = pkt.encode_frame().unwrap();

        // 1. Incomplete frame (less than 3 header bytes)
        assert_eq!(NetPacket::decode_frame(&frame[..2]).unwrap(), None);

        // 2. Incomplete payload (half the frame)
        let half = frame.len() / 2;
        assert_eq!(NetPacket::decode_frame(&frame[..half]).unwrap(), None);

        // 3. Complete frame
        let (decoded, consumed) = NetPacket::decode_frame(&frame).unwrap().unwrap();
        assert_eq!(decoded, pkt);
        assert_eq!(consumed, frame.len());

        // 4. Multiple frames packed back-to-back in a single buffer
        let mut stream_buf = Vec::new();
        stream_buf.extend_from_slice(&frame);
        stream_buf.extend_from_slice(&frame);

        let (pkt1, c1) = NetPacket::decode_frame(&stream_buf).unwrap().unwrap();
        assert_eq!(pkt1, pkt);
        assert_eq!(c1, frame.len());

        let (pkt2, c2) = NetPacket::decode_frame(&stream_buf[c1..]).unwrap().unwrap();
        assert_eq!(pkt2, pkt);
        assert_eq!(c2, frame.len());
    }

    #[test]
    fn test_client_server_handshake() {
        let mut server = NetServer::new(sample_world_header());
        let mut client = server
            .connect_in_memory("Alice")
            .expect("Failed to connect client");

        assert_eq!(client.state(), ClientConnectionState::Handshaking);
        assert_eq!(server.connected_count(), 0);

        // Server tick processes ConnectRequest and replies with PlayerInfo + WorldDataHeader
        let server_events = server.tick().expect("Server tick failed");
        assert_eq!(server_events.len(), 1);
        match &server_events[0] {
            ServerEvent::ClientConnected {
                player_id,
                name,
                guest_key,
            } => {
                assert_eq!(*player_id, 0);
                assert_eq!(name, "Alice");
                assert_eq!(*guest_key, None);
            }
            other => panic!("Unexpected server event: {:?}", other),
        }
        assert_eq!(server.connected_count(), 1);

        // Client tick processes PlayerInfo and WorldDataHeader and enters Connected state
        let client_events = client.tick().expect("Client tick failed");
        assert!(client.is_connected());
        assert_eq!(client.player_id(), Some(0));
        assert_eq!(client.state(), ClientConnectionState::Connected);

        let has_connected_event = client_events
            .iter()
            .any(|e| matches!(e, ClientEvent::Connected { assigned_id: 0, .. }));
        assert!(has_connected_event, "Client did not emit Connected event");
    }

    #[test]
    fn test_multiplayer_position_sync() {
        let mut server = NetServer::new(sample_world_header());
        let mut client_alice = server.connect_in_memory("Alice").unwrap();
        let mut client_bob = server.connect_in_memory("Bob").unwrap();

        // Perform initial handshake
        server.tick().unwrap();
        client_alice.tick().unwrap();
        client_bob.tick().unwrap();

        assert_eq!(client_alice.player_id(), Some(0));
        assert_eq!(client_bob.player_id(), Some(1));

        // Alice sends a kinematic position update
        let target_pos = Vec2::new(1250.0, 600.0);
        let target_vel = Vec2::new(2.5, -4.0);
        client_alice
            .send_player_sync(target_pos, target_vel, 190, 200, Direction::Right)
            .unwrap();

        // Server ticks: receives Alice's position, updates state, and relays to Bob
        let server_events = server.tick().unwrap();
        let moved_event = server_events.iter().find_map(|e| match e {
            ServerEvent::PlayerMoved {
                player_id,
                pos,
                vel,
                hp,
                max_hp,
                direction,
            } => Some((*player_id, *pos, *vel, *hp, *max_hp, *direction)),
            _ => None,
        });
        assert_eq!(
            moved_event,
            Some((0, target_pos, target_vel, 190, 200, Direction::Right))
        );

        // Server authoritative player state reflects Alice's update
        let alice_state = server.player(0).expect("Alice state missing");
        assert_eq!(alice_state.pos, target_pos);
        assert_eq!(alice_state.vel, target_vel);
        assert_eq!(alice_state.hp, 190);

        // Bob ticks: receives peer sync for Alice (slot 0)
        let bob_events = client_bob.tick().unwrap();
        let peer_sync_received = bob_events.iter().any(|e| match e {
            ClientEvent::PeerPlayerSync(NetPacket::PlayerSync {
                id, pos, vel, hp, ..
            }) => *id == 0 && *pos == target_pos && *vel == target_vel && *hp == 190,
            _ => false,
        });
        assert!(
            peer_sync_received,
            "Bob did not receive Alice's position sync"
        );

        // Bob's local peer tracking reflects Alice's update
        let peer_alice = client_bob.peer(0).expect("Bob not tracking Alice");
        assert_eq!(peer_alice.pos, target_pos);
        assert_eq!(peer_alice.vel, target_vel);
        assert_eq!(peer_alice.hp, 190);
    }

    #[test]
    fn test_tile_change_broadcast() {
        let mut server = NetServer::new(sample_world_header());
        let mut client1 = server.connect_in_memory("Miner").unwrap();
        let mut client2 = server.connect_in_memory("Builder").unwrap();

        server.tick().unwrap();
        client1.tick().unwrap();
        client2.tick().unwrap();

        // Miner modifies a tile
        client1
            .send_tile_change(250, 180, 1, TileChangeAction::PlaceTile, 0, 0)
            .unwrap();

        // Server processes and emits TileModified event
        let server_events = server.tick().unwrap();
        let tile_event = server_events.iter().find_map(|e| match e {
            ServerEvent::TileModified {
                player_id,
                x,
                y,
                tile_id,
                action,
                ..
            } => Some((*player_id, *x, *y, *tile_id, *action)),
            _ => None,
        });
        assert_eq!(
            tile_event,
            Some((0, 250, 180, 1, TileChangeAction::PlaceTile))
        );

        // Builder receives the tile change
        let builder_events = client2.tick().unwrap();
        let received_tile = builder_events.iter().any(|e| match e {
            ClientEvent::TileChanged(NetPacket::TileChange {
                x,
                y,
                tile_id,
                action,
                ..
            }) => *x == 250 && *y == 180 && *tile_id == 1 && *action == TileChangeAction::PlaceTile,
            _ => false,
        });
        assert!(received_tile, "Builder did not receive TileChanged packet");
    }

    #[test]
    fn test_chat_relay() {
        let mut server = NetServer::new(sample_world_header());
        let mut client1 = server.connect_in_memory("Alice").unwrap();
        let mut client2 = server.connect_in_memory("Bob").unwrap();

        server.tick().unwrap();
        client1.tick().unwrap();
        client2.tick().unwrap();

        // Alice sends chat
        let msg = "Hello from Alice!";
        client1.send_chat(msg).unwrap();

        // Server tick relays chat
        let server_events = server.tick().unwrap();
        let chat_event = server_events.iter().find_map(|e| match e {
            ServerEvent::ChatMessage { sender_id, text } => Some((*sender_id, text.clone())),
            _ => None,
        });
        assert_eq!(chat_event, Some((0, msg.to_string())));

        // Bob receives chat
        let bob_events = client2.tick().unwrap();
        let bob_chat = bob_events.iter().find_map(|e| match e {
            ClientEvent::ChatMessage { sender_id, text } => Some((*sender_id, text.clone())),
            _ => None,
        });
        assert_eq!(bob_chat, Some((0, msg.to_string())));
    }

    #[test]
    fn test_client_disconnect() {
        let mut server = NetServer::new(sample_world_header());
        let mut client1 = server.connect_in_memory("Alice").unwrap();
        let mut client2 = server.connect_in_memory("Bob").unwrap();

        server.tick().unwrap();
        client1.tick().unwrap();
        client2.tick().unwrap();
        assert_eq!(server.connected_count(), 2);

        // Alice disconnects
        client1.disconnect("Going to sleep").unwrap();
        assert_eq!(client1.state(), ClientConnectionState::Disconnected);

        // Server processes disconnect
        let server_events = server.tick().unwrap();
        let dc_event = server_events.iter().find_map(|e| match e {
            ServerEvent::ClientDisconnected { player_id, reason } => {
                Some((*player_id, reason.clone()))
            }
            _ => None,
        });
        assert_eq!(dc_event, Some((0, "Going to sleep".to_string())));
        assert_eq!(server.connected_count(), 1);
        assert!(!server.is_slot_connected(0));
        assert!(server.is_slot_connected(1));

        // Slot 0 is now freed and can be reused for the next player
        let mut client3 = server.connect_in_memory("Charlie").unwrap();
        server.tick().unwrap();
        client3.tick().unwrap();
        assert_eq!(client3.player_id(), Some(0));
        assert_eq!(server.connected_count(), 2);
    }

    #[test]
    fn test_tcp_loopback_handshake_and_sync() {
        let mut server = NetServer::new(sample_world_header());
        let bind_addr = server
            .bind_tcp("127.0.0.1:0")
            .expect("Failed to bind TCP listener");

        // Client connects to TCP loopback
        let addr_str = bind_addr.to_string();
        let mut client =
            NetClient::connect_tcp(&addr_str, "TcpGamer").expect("Failed to connect via TCP");

        // Poll server and client ticks until TCP loopback handshake completes
        for _ in 0..20 {
            server.tick().unwrap();
            client.tick().unwrap();
            if client.is_connected() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }

        assert!(client.is_connected());
        assert_eq!(client.player_id(), Some(0));

        // Client sends chat over TCP
        client.send_chat("Ping over loopback TCP!").unwrap();

        // Server receives chat (poll briefly for TCP loopback delivery)
        let mut chat_found = false;
        for _ in 0..20 {
            let server_events = server.tick().unwrap();
            if server_events.iter().any(|e| match e {
                ServerEvent::ChatMessage { text, .. } => text == "Ping over loopback TCP!",
                _ => false,
            }) {
                chat_found = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(chat_found, "Server did not receive chat over TCP");
    }

    #[test]
    fn test_decode_payload_rejects_trailing_bytes_and_non_finite_floats() {
        let pkt = NetPacket::PeerDisconnected { player_id: 1 };
        let mut payload = pkt.encode_payload().unwrap();
        payload.push(0x99);
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_PEER_DISCONNECTED, &payload),
            Err(NetError::TrailingBytes(1))
        ));

        let nan_player_sync = NetPacket::PlayerSync {
            id: 0,
            pos: Vec2::new(f32::NAN, 10.0),
            vel: Vec2::ZERO,
            hp: 100,
            max_hp: 100,
            direction: Direction::Right,
        };
        let payload = nan_player_sync.encode_payload().unwrap();
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_PLAYER_SYNC, &payload),
            Err(NetError::NonFiniteFloat)
        ));

        let inf_npc_sync = NetPacket::NpcSync {
            npc_id: 1,
            npc_type: 1,
            pos: Vec2::new(0.0, f32::INFINITY),
            vel: Vec2::ZERO,
            hp: 50,
            max_hp: 50,
            target: 0,
            direction: Direction::Left,
        };
        let payload = inf_npc_sync.encode_payload().unwrap();
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_NPC_SYNC, &payload),
            Err(NetError::NonFiniteFloat)
        ));

        let nan_proj = NetPacket::SyncProjectile {
            id: 1,
            owner: 0,
            proj_type: 2,
            pos: Vec2::ZERO,
            vel: Vec2::new(f32::NEG_INFINITY, 0.0),
            damage: 10,
        };
        let payload = nan_proj.encode_payload().unwrap();
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_SYNC_PROJECTILE, &payload),
            Err(NetError::NonFiniteFloat)
        ));

        let nan_teleport = NetPacket::PlayerTeleport {
            player_id: 1,
            position: Vec2::new(f32::NAN, 42.0),
        };
        let payload = nan_teleport.encode_payload().unwrap();
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_PLAYER_TELEPORT, &payload),
            Err(NetError::NonFiniteFloat)
        ));

        let nan_fishing = NetPacket::FishingState {
            player_id: 0,
            active: true,
            bobber: Vec2::new(f32::NAN, 16.0),
            biting: false,
        };
        let payload = nan_fishing.encode_payload().unwrap();
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_FISHING_STATE, &payload),
            Err(NetError::NonFiniteFloat)
        ));

        let inf_fishing = NetPacket::FishingState {
            player_id: 0,
            active: true,
            bobber: Vec2::new(16.0, f32::INFINITY),
            biting: true,
        };
        let payload = inf_fishing.encode_payload().unwrap();
        assert!(matches!(
            NetPacket::decode_payload(PACKET_ID_FISHING_STATE, &payload),
            Err(NetError::NonFiniteFloat)
        ));
    }

    #[test]
    fn test_peer_disconnect_notifies_remaining_client() {
        let mut server = NetServer::new(sample_world_header());
        let mut client1 = server.connect_in_memory("Alice").unwrap();
        let mut client2 = server.connect_in_memory("Bob").unwrap();

        server.tick().unwrap();
        client1.tick().unwrap();
        client2.tick().unwrap();
        assert!(client1.is_connected());
        assert!(client2.is_connected());

        // Client 1 disconnects
        client1.disconnect("Bye").unwrap();
        server.tick().unwrap();

        // Client 2 remains connected and receives PeerDisconnected for slot 0
        let bob_events = client2.tick().unwrap();
        assert!(client2.is_connected());
        assert!(bob_events
            .iter()
            .any(|e| matches!(e, ClientEvent::PeerDisconnected { player_id: 0 })));
    }

    #[test]
    fn test_live_multiplayer_gameplay_sync_actions() {
        let mut server = NetServer::new(sample_world_header());
        let addr = server.bind_tcp("127.0.0.1:0").unwrap().to_string();

        let mut client0 = NetClient::connect_tcp(&addr, "PlayerZero").unwrap();
        let mut client1 = NetClient::connect_tcp(&addr, "PlayerOne").unwrap();

        for _ in 0..20 {
            server.tick().unwrap();
            client0.tick().unwrap();
            client1.tick().unwrap();
            if client0.is_connected() && client1.is_connected() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(client0.is_connected());
        assert!(client1.is_connected());
        assert_eq!(client0.player_id(), Some(0));
        assert_eq!(client1.player_id(), Some(1));

        // Client 0 sends PlayerSync, TileChange, SyncProjectile, TogglePvp, ChatMessage
        client0
            .send_player_sync(
                Vec2::new(100.0, 200.0),
                Vec2::new(2.0, -1.0),
                120,
                150,
                Direction::Left,
            )
            .unwrap();
        client0
            .send_tile_change(10, 20, 3, TileChangeAction::PlaceTile, 0, 0)
            .unwrap();
        client0
            .send(NetPacket::SyncProjectile {
                id: 7,
                owner: 0,
                proj_type: 12,
                pos: Vec2::new(110.0, 205.0),
                vel: Vec2::new(8.0, 0.0),
                damage: 30,
            })
            .unwrap();
        client0
            .send(NetPacket::TogglePvp {
                player_id: 0,
                pvp: true,
                team: 2,
            })
            .unwrap();
        client0.send_chat("Hello from client 0!").unwrap();

        // Server broadcasts NpcSync
        let npc_pkt = NetPacket::NpcSync {
            npc_id: 5,
            npc_type: 1,
            pos: Vec2::new(300.0, 400.0),
            vel: Vec2::new(1.0, 0.0),
            hp: 45,
            max_hp: 50,
            target: 0,
            direction: Direction::Right,
        };
        server.sync_npc(&npc_pkt).unwrap();

        let mut got_player_sync = false;
        let mut got_tile_changed = false;
        let mut got_proj_synced = false;
        let mut got_pvp_toggled = false;
        let mut got_chat = false;
        let mut got_npc_synced = false;

        for _ in 0..20 {
            server.tick().unwrap();
            for ev in client1.tick().unwrap() {
                match ev {
                    ClientEvent::PeerPlayerSync(_) => got_player_sync = true,
                    ClientEvent::TileChanged(_) => got_tile_changed = true,
                    ClientEvent::ProjectileSynced(_) => got_proj_synced = true,
                    ClientEvent::PvpToggled {
                        player_id: 0,
                        pvp: true,
                        team: 2,
                    } => got_pvp_toggled = true,
                    ClientEvent::ChatMessage {
                        sender_id: 0,
                        ref text,
                    } if text == "Hello from client 0!" => got_chat = true,
                    ClientEvent::NpcSynced(_) => got_npc_synced = true,
                    _ => {}
                }
            }
            if got_player_sync
                && got_tile_changed
                && got_proj_synced
                && got_pvp_toggled
                && got_chat
                && got_npc_synced
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        assert!(got_player_sync, "Client 1 did not receive PeerPlayerSync");
        assert!(got_tile_changed, "Client 1 did not receive TileChanged");
        assert!(got_proj_synced, "Client 1 did not receive ProjectileSynced");
        assert!(got_pvp_toggled, "Client 1 did not receive PvpToggled");
        assert!(got_chat, "Client 1 did not receive ChatMessage");
        assert!(got_npc_synced, "Client 1 did not receive NpcSynced");

        // Client 0 disconnects; Client 1 remains connected and receives PeerDisconnected { player_id: 0 }
        client0.disconnect("Leaving").unwrap();
        let mut got_peer_disconnected = false;
        for _ in 0..20 {
            server.tick().unwrap();
            for ev in client1.tick().unwrap() {
                if matches!(ev, ClientEvent::PeerDisconnected { player_id: 0 }) {
                    got_peer_disconnected = true;
                }
            }
            if got_peer_disconnected {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(client1.is_connected());
        assert!(
            got_peer_disconnected,
            "Client 1 did not receive PeerDisconnected {{ player_id: 0 }}"
        );
    }

    #[test]
    fn test_password_auth_tcp_loopback() {
        let mut server = NetServer::new(sample_world_header());
        assert!(!server.requires_password());
        server.set_password(Some(String::new()));
        assert!(!server.requires_password());
        server.set_password(Some("horizon-secret".to_string()));
        assert!(server.requires_password());

        let addr = server.bind_tcp("127.0.0.1:0").unwrap().to_string();

        // 1. Empty password is rejected without assigning a player ID or emitting join/leave events
        let mut no_pass_client = NetClient::connect_tcp(&addr, "NoPass").unwrap();
        let mut rejected_reason = None;
        for _ in 0..30 {
            let server_events = server.tick().unwrap();
            assert!(
                !server_events
                    .iter()
                    .any(|e| matches!(e, ServerEvent::ClientConnected { .. })),
                "Unauthenticated client must not emit ClientConnected"
            );
            assert!(
                !server_events
                    .iter()
                    .any(|e| matches!(e, ServerEvent::ClientDisconnected { .. })),
                "Rejected handshaking client must not emit ClientDisconnected"
            );
            for ev in no_pass_client.tick().unwrap() {
                if let ClientEvent::Disconnected { reason } = ev {
                    rejected_reason = Some(reason);
                }
            }
            if rejected_reason.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(
            rejected_reason.as_deref(),
            Some("Incorrect server password")
        );
        assert_eq!(no_pass_client.state(), ClientConnectionState::Disconnected);
        assert_eq!(no_pass_client.player_id(), None);
        assert!(!no_pass_client.is_connected());
        assert_eq!(server.connected_count(), 0);

        // 2. Wrong password is also rejected cleanly
        let mut wrong_pass_client =
            NetClient::connect_tcp_with_password(&addr, "WrongPass", "bad-secret").unwrap();
        let mut wrong_reason = None;
        for _ in 0..30 {
            let server_events = server.tick().unwrap();
            assert!(!server_events
                .iter()
                .any(|e| matches!(e, ServerEvent::ClientConnected { .. })));
            assert!(!server_events
                .iter()
                .any(|e| matches!(e, ServerEvent::ClientDisconnected { .. })));
            for ev in wrong_pass_client.tick().unwrap() {
                if let ClientEvent::Disconnected { reason } = ev {
                    wrong_reason = Some(reason);
                }
            }
            if wrong_reason.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(wrong_reason.as_deref(), Some("Incorrect server password"));
        assert_eq!(
            wrong_pass_client.state(),
            ClientConnectionState::Disconnected
        );
        assert_eq!(wrong_pass_client.player_id(), None);
        assert_eq!(server.connected_count(), 0);

        // 3. Matching password is accepted and assigned slot 0
        let mut good_client =
            NetClient::connect_tcp_with_password(&addr, "Authorized", "horizon-secret").unwrap();
        let mut joined = false;
        for _ in 0..30 {
            for ev in server.tick().unwrap() {
                if matches!(ev, ServerEvent::ClientConnected { player_id: 0, .. }) {
                    joined = true;
                }
            }
            good_client.tick().unwrap();
            if joined && good_client.is_connected() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(joined);
        assert!(good_client.is_connected());
        assert_eq!(good_client.player_id(), Some(0));
        assert_eq!(server.connected_count(), 1);

        // 4. Matching password with GuestKey is accepted and preserves key
        let expected_key = crate::packet::GuestKey([77; 32]);
        let mut keyed_client = NetClient::connect_tcp_with_key_and_password(
            &addr,
            "KeyedGuest",
            Some(expected_key),
            "horizon-secret",
        )
        .unwrap();
        let mut keyed_joined = false;
        for _ in 0..30 {
            for ev in server.tick().unwrap() {
                if let ServerEvent::ClientConnected {
                    player_id: 1,
                    guest_key,
                    ..
                } = ev
                {
                    assert_eq!(guest_key, Some(expected_key));
                    keyed_joined = true;
                }
            }
            keyed_client.tick().unwrap();
            if keyed_joined && keyed_client.is_connected() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(keyed_joined);
        assert!(keyed_client.is_connected());
        assert_eq!(keyed_client.player_id(), Some(1));
        assert_eq!(server.connected_count(), 2);
    }

    #[test]
    fn test_teleport_player_tcp_loopback() {
        let mut server = NetServer::new(sample_world_header());
        let addr = server.bind_tcp("127.0.0.1:0").unwrap().to_string();

        let mut client0 = NetClient::connect_tcp(&addr, "Teleporter").unwrap();
        let mut client1 = NetClient::connect_tcp(&addr, "Observer").unwrap();

        for _ in 0..30 {
            server.tick().unwrap();
            client0.tick().unwrap();
            client1.tick().unwrap();
            if client0.is_connected()
                && client1.is_connected()
                && client0
                    .player_id()
                    .is_some_and(|id0| client1.peer(id0).is_some())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(client0.is_connected());
        assert!(client1.is_connected());
        let id0 = client0.player_id().expect("client0 missing player_id");
        let id1 = client1.player_id().expect("client1 missing player_id");
        assert_ne!(id0, id1);

        // Reject non-finite teleport targets
        assert!(matches!(
            server.teleport_player(id0, Vec2::new(f32::NAN, 128.0)),
            Err(NetError::NonFiniteFloat)
        ));

        // Authoritatively teleport client0
        let target_pos = Vec2::new(2400.5, 912.25);
        server.teleport_player(id0, target_pos).unwrap();

        // Server's tracked peer state updates immediately
        let state0 = server.player(id0).expect("Player 0 state missing");
        assert_eq!(state0.pos, target_pos);
        assert_eq!(state0.vel, Vec2::ZERO);

        // Both the teleported guest and the observing peer receive PlayerTeleport over TCP
        let mut guest_teleported = None;
        let mut peer_teleported = None;
        for _ in 0..30 {
            server.tick().unwrap();
            for ev in client0.tick().unwrap() {
                if let ClientEvent::PlayerTeleport {
                    player_id,
                    position,
                } = ev
                {
                    guest_teleported = Some((player_id, position));
                }
            }
            for ev in client1.tick().unwrap() {
                if let ClientEvent::PlayerTeleport {
                    player_id,
                    position,
                } = ev
                {
                    peer_teleported = Some((player_id, position));
                }
            }
            if guest_teleported.is_some() && peer_teleported.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        assert_eq!(guest_teleported, Some((id0, target_pos)));
        assert_eq!(peer_teleported, Some((id0, target_pos)));
        let observed_peer0 = client1.peer(id0).expect("Observer not tracking player 0");
        assert_eq!(observed_peer0.pos, target_pos);
        assert_eq!(observed_peer0.vel, Vec2::ZERO);

        // Teleporting a non-session ID (e.g. host ID u8::MAX) also broadcasts cleanly to all guests
        let host_target = Vec2::new(512.0, 256.0);
        server.teleport_player(u8::MAX, host_target).unwrap();
        let mut guest_saw_host_tp = false;
        let mut observer_saw_host_tp = false;
        for _ in 0..30 {
            server.tick().unwrap();
            for ev in client0.tick().unwrap() {
                if ev
                    == (ClientEvent::PlayerTeleport {
                        player_id: u8::MAX,
                        position: host_target,
                    })
                {
                    guest_saw_host_tp = true;
                }
            }
            for ev in client1.tick().unwrap() {
                if ev
                    == (ClientEvent::PlayerTeleport {
                        player_id: u8::MAX,
                        position: host_target,
                    })
                {
                    observer_saw_host_tp = true;
                }
            }
            if guest_saw_host_tp && observer_saw_host_tp {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(
            guest_saw_host_tp,
            "Guest 0 did not receive host PlayerTeleport"
        );
        assert!(
            observer_saw_host_tp,
            "Guest 1 did not receive host PlayerTeleport"
        );
    }

    #[test]
    fn test_coop_fishing_packets_tcp_loopback() {
        let mut server = NetServer::new(sample_world_header());
        let addr = server.bind_tcp("127.0.0.1:0").unwrap().to_string();

        let mut angler = NetClient::connect_tcp(&addr, "Angler").unwrap();
        let mut observer = NetClient::connect_tcp(&addr, "Observer").unwrap();

        for _ in 0..30 {
            server.tick().unwrap();
            angler.tick().unwrap();
            observer.tick().unwrap();
            if angler.is_connected() && observer.is_connected() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(angler.is_connected());
        assert!(observer.is_connected());
        let angler_id = angler.player_id().expect("angler missing player_id");
        let observer_id = observer.player_id().expect("observer missing player_id");
        assert_ne!(angler_id, observer_id);

        // Reject non-finite bobber positions at broadcast time
        assert!(matches!(
            server.broadcast_fishing_state(angler_id, true, Vec2::new(f32::NAN, 128.0), false),
            Err(NetError::NonFiniteFloat)
        ));

        // Client sends cast request at target water tile
        let target_tile = TilePos::new(210, 95);
        angler.send_fishing_cast_request(target_tile).unwrap();

        // Client-spoofed FishingState must be ignored by server
        angler
            .send(NetPacket::FishingState {
                player_id: angler_id,
                active: true,
                bobber: Vec2::new(999.0, 999.0),
                biting: true,
            })
            .unwrap();

        let mut received_cast = None;
        for _ in 0..30 {
            for ev in server.tick().unwrap() {
                if let ServerEvent::FishingCastRequest {
                    player_id,
                    target_tile,
                } = ev
                {
                    received_cast = Some((player_id, target_tile));
                }
            }
            // Spoofed client FishingState must not be echoed to peers
            for ev in observer.tick().unwrap() {
                assert!(
                    !matches!(ev, ClientEvent::FishingState { .. }),
                    "Client-sent FishingState must be ignored by server"
                );
            }
            if received_cast.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(received_cast, Some((angler_id, target_tile)));

        // Server broadcasts authoritative cast bobber + bite + reel-in state to caster and observer
        let bobber_cast = Vec2::new(3368.0, 1524.5);
        let bobber_bite = Vec2::new(3368.0, 1528.0);
        server
            .broadcast_fishing_state(angler_id, true, bobber_cast, false)
            .unwrap();
        server
            .broadcast_fishing_state(angler_id, true, bobber_bite, true)
            .unwrap();
        server
            .broadcast_fishing_state(angler_id, false, bobber_bite, false)
            .unwrap();

        let expected = vec![
            ClientEvent::FishingState {
                player_id: angler_id,
                active: true,
                bobber: bobber_cast,
                biting: false,
            },
            ClientEvent::FishingState {
                player_id: angler_id,
                active: true,
                bobber: bobber_bite,
                biting: true,
            },
            ClientEvent::FishingState {
                player_id: angler_id,
                active: false,
                bobber: bobber_bite,
                biting: false,
            },
        ];

        let mut angler_states = Vec::new();
        let mut observer_states = Vec::new();
        for _ in 0..30 {
            server.tick().unwrap();
            for ev in angler.tick().unwrap() {
                if matches!(ev, ClientEvent::FishingState { .. }) {
                    angler_states.push(ev);
                }
            }
            for ev in observer.tick().unwrap() {
                if matches!(ev, ClientEvent::FishingState { .. }) {
                    observer_states.push(ev);
                }
            }
            if angler_states.len() == expected.len() && observer_states.len() == expected.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        assert_eq!(angler_states, expected);
        assert_eq!(observer_states, expected);
    }
}
