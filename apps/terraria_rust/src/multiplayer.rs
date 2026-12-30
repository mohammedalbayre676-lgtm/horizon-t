//! Live Horizon-T peer movement and session boundaries.
use super::multiplayer_persistence::{GuestVitals, GUEST_BASE_MANA, GUEST_MAX_HP};
use super::{
    multiplayer_build, multiplayer_combat, multiplayer_loot, Camera2D, EngineState, InputState,
    SoundId,
};
use glam::Vec2;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use terraria_combat::prelude::GameDifficulty;
use terraria_core::constants::world_sizes;
use terraria_core::minimap::Minimap;
use terraria_core::prelude::{
    ChunkPos, Direction, ItemId, TilePos, WorldPos, CHUNK_AREA, TILE_SIZE,
};
use terraria_entities::prelude::EntityManager;
use terraria_lighting::prelude::LightMap;
use terraria_net::packet::{FrozenView, GuestManaView, InventoryMove};
use terraria_net::{ClientEvent, NetPacket, NetServer, ServerEvent};
use terraria_physics::collision::CollisionSolver;
use terraria_player::buffs::Debuff;
use terraria_player::prelude::{PlayerState, PLAYER_HEIGHT};
use terraria_renderer::interpolation::RenderInterpolated;
use terraria_world::prelude::{BiomeType, TileRegistry, WorldMap};
use terraria_world::tile::Tile;
use terraria_world::wiring::{MechanismAction, WiringManager};

/// Reserved peer ID for the co-op host across replicated packets (`PlayerInfo`,
/// `PlayerSync`, `PeerArmor`, `PlayerTeleport`, and `FishingState`).
/// The server allocates guest client slots `0..=254`, so `u8::MAX` never collides with a guest.
pub(crate) const HOST_PLAYER_ID: u8 = u8::MAX;
const TERRAIN_RADIUS: i32 = 2;
const TERRAIN_DIAMETER: i32 = 2 * TERRAIN_RADIUS + 1;
const CHUNKS_PER_GUEST_TICK: usize = 2;
const GUEST_SAVE_INTERVAL: u64 = 300;
const TELEPORT_ACK_GRACE_TICKS: u8 = 20;
const TELEPORT_ACK_RADIUS_TILES: f32 = 2.5;

fn apply_remote_armor(player: &mut PlayerState, armor: [u16; 3]) {
    player.remote_armor = Some(armor.map(|id| ItemId(i32::from(id))));
}

fn sync_effect(player: &mut PlayerState, kind: Debuff, ticks: u16) {
    player.remove_debuff(kind);
    if ticks > 0 {
        player.apply_debuff(kind, u32::from(ticks));
    }
}

#[derive(Default)]
pub(crate) struct TerrainSync {
    guests: HashMap<u8, GuestStream>,
    last_teleport_pulse_tick: Option<u64>,
    teleported_this_pulse: BTreeSet<u8>,
    pub(crate) guest_fishing: HashMap<u8, super::fishing_session::GuestFishingCast>,
    pub(crate) coop_bobbers: HashMap<u8, (WorldPos, bool)>,
}

pub(crate) struct GuestScene {
    world: Arc<WorldMap>,
    minimap: Minimap,
    entities: EntityManager,
    light: LightMap,
    player: PlayerState,
    interpolation: RenderInterpolated<WorldPos>,
    spawn: WorldPos,
    day: bool,
    biome: BiomeType,
}

#[derive(Default)]
struct GuestStream {
    center: Option<ChunkPos>,
    next: i32,
    sent: HashMap<ChunkPos, u64>,
    pending_teleport: Option<(Vec2, u8)>,
}

impl TerrainSync {
    fn tick_pending_teleports(&mut self) {
        for stream in self.guests.values_mut() {
            if let Some((_, ticks)) = &mut stream.pending_teleport {
                *ticks = ticks.saturating_sub(1);
                if *ticks == 0 {
                    stream.pending_teleport = None;
                }
            }
        }
    }

    fn accept_guest_movement(&mut self, guest: u8, pos: Vec2) -> bool {
        let Some(stream) = self.guests.get_mut(&guest) else {
            return true;
        };
        let Some((target, _)) = stream.pending_teleport else {
            return true;
        };
        let max_dist_sq = (TILE_SIZE * TELEPORT_ACK_RADIUS_TILES).powi(2);
        if pos.distance_squared(target) <= max_dist_sq {
            stream.pending_teleport = None;
            true
        } else {
            false
        }
    }

    fn stream_chunks_for_peer(
        &mut self,
        server: &mut NetServer,
        world: &WorldMap,
        guest: u8,
        center: ChunkPos,
    ) {
        let stream = self.guests.entry(guest).or_default();
        if stream.center != Some(center) {
            stream.center = Some(center);
            stream.next = TERRAIN_RADIUS * (TERRAIN_DIAMETER + 1);
            stream.sent.retain(|pos, _| {
                (pos.x - center.x).abs() <= TERRAIN_RADIUS
                    && (pos.y - center.y).abs() <= TERRAIN_RADIUS
            });
        }
        const IMMEDIATE_OFFSETS: [(i32, i32); 9] = [
            (0, 0),
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ];
        for (dx, dy) in IMMEDIATE_OFFSETS {
            let pos = ChunkPos::new(center.x + dx, center.y + dy);
            let Some(handle) = world.get_chunk(pos) else {
                continue;
            };
            let chunk = handle.read();
            let revision = chunk.revision();
            if stream.sent.get(&pos) == Some(&revision) {
                continue;
            }
            let packet = NetPacket::TerrainChunk {
                x: pos.x,
                y: pos.y,
                tiles: chunk.tiles.to_vec(),
            };
            drop(chunk);
            if server.send_to(guest, &packet).is_err() {
                break;
            }
            stream.sent.insert(pos, revision);
        }
    }

    fn send_nearby(
        &mut self,
        server: &mut NetServer,
        world: &WorldMap,
        guest: u8,
        center: ChunkPos,
    ) {
        let stream = self.guests.entry(guest).or_default();
        if stream.center != Some(center) {
            stream.center = Some(center);
            stream.next = TERRAIN_RADIUS * (TERRAIN_DIAMETER + 1);
            stream.sent.retain(|pos, _| {
                (pos.x - center.x).abs() <= TERRAIN_RADIUS
                    && (pos.y - center.y).abs() <= TERRAIN_RADIUS
            });
        }
        let area = TERRAIN_DIAMETER * TERRAIN_DIAMETER;
        let mut sent = 0;
        for _ in 0..area {
            let i = stream.next;
            stream.next = (i + 1) % area;
            let pos = ChunkPos::new(
                center.x + i % TERRAIN_DIAMETER - TERRAIN_RADIUS,
                center.y + i / TERRAIN_DIAMETER - TERRAIN_RADIUS,
            );
            let Some(handle) = world.get_chunk(pos) else {
                continue;
            };
            let chunk = handle.read();
            let revision = chunk.revision();
            if stream.sent.get(&pos) == Some(&revision) {
                continue;
            }
            let packet = NetPacket::TerrainChunk {
                x: pos.x,
                y: pos.y,
                tiles: chunk.tiles.to_vec(),
            };
            drop(chunk);
            if server.send_to(guest, &packet).is_err() {
                break;
            }
            stream.sent.insert(pos, revision);
            sent += 1;
            if sent == CHUNKS_PER_GUEST_TICK {
                break;
            }
        }
    }

    fn stream_affected_chunks(
        &mut self,
        server: &mut NetServer,
        world: &WorldMap,
        origins: &[TilePos],
    ) {
        let mut affected = BTreeSet::new();
        for &origin in origins {
            for dy in 0..=1 {
                for dx in 0..=1 {
                    let pos = TilePos::new(origin.x + dx, origin.y + dy);
                    if world.in_bounds(pos) {
                        let chunk = pos.to_chunk_pos();
                        affected.insert((chunk.x, chunk.y));
                    }
                }
            }
        }
        for (&guest, stream) in &mut self.guests {
            let Some(center) = stream.center else {
                continue;
            };
            for &(cx, cy) in &affected {
                if (cx - center.x).abs() > TERRAIN_RADIUS || (cy - center.y).abs() > TERRAIN_RADIUS
                {
                    continue;
                }
                let pos = ChunkPos::new(cx, cy);
                let Some(handle) = world.get_chunk(pos) else {
                    continue;
                };
                let chunk = handle.read();
                let revision = chunk.revision();
                if stream.sent.get(&pos) == Some(&revision) {
                    continue;
                }
                let packet = NetPacket::TerrainChunk {
                    x: pos.x,
                    y: pos.y,
                    tiles: chunk.tiles.to_vec(),
                };
                drop(chunk);
                if server.send_to(guest, &packet).is_ok() {
                    stream.sent.insert(pos, revision);
                }
            }
        }
    }
}

impl EngineState {
    pub(crate) fn connect_as_guest(
        &self,
        address: &str,
    ) -> Result<terraria_net::NetClient, String> {
        self.connect_as_guest_with_password(address, "")
    }

    pub(crate) fn connect_as_guest_with_password(
        &self,
        address: &str,
        password: &str,
    ) -> Result<terraria_net::NetClient, String> {
        let key = super::multiplayer_persistence::join_key(
            &self.profiles,
            self.active_player_path.as_deref(),
            address,
        )?;
        terraria_net::NetClient::connect_tcp_with_key_and_password(
            address,
            &self.player.name,
            Some(key),
            password,
        )
        .map_err(|error| error.to_string())
    }

    pub(crate) fn save_guest_inventories(&mut self) -> Result<(), String> {
        let mut failure = None;
        for guest in self.guest_builders.values_mut() {
            if let Err(error) = guest.checkpoint() {
                failure.get_or_insert(error);
            }
        }
        self.pending_guest_saves
            .retain_mut(|guest| match guest.checkpoint() {
                Ok(()) => false,
                Err(error) => {
                    failure.get_or_insert(error);
                    true
                }
            });
        failure.map_or(Ok(()), |error| {
            Err(format!("Co-op inventory save failed: {error}"))
        })
    }

    fn begin_guest_scene(&mut self, header: NetPacket) -> Result<(), &'static str> {
        let NetPacket::WorldDataHeader {
            max_tiles_x,
            max_tiles_y,
            spawn_x,
            spawn_y,
            world_surface,
            rock_layer,
            is_day,
            game_mode,
            ..
        } = header
        else {
            return Err("Host sent invalid world metadata");
        };
        if self.guest_scene.is_some() {
            return Err("Host sent more than one world header");
        }
        if !(1..=world_sizes::LARGE_WIDTH as i32).contains(&max_tiles_x)
            || !(1..=world_sizes::LARGE_HEIGHT as i32).contains(&max_tiles_y)
            || !(0..max_tiles_x).contains(&spawn_x)
            || !(0..max_tiles_y).contains(&spawn_y)
            || !(0.0..=f64::from(max_tiles_y)).contains(&world_surface)
            || !(world_surface..=f64::from(max_tiles_y)).contains(&rock_layer)
            || game_mode > 3
        {
            return Err("Host world dimensions, spawn, or terrain metadata are invalid");
        }

        let world = Arc::new(WorldMap::new_sparse(
            max_tiles_x as usize,
            max_tiles_y as usize,
        ));
        let minimap = Minimap::new(world.width_tiles, world.height_tiles);
        let mut entities = EntityManager::new();
        entities.world_surface = world_surface as f32;
        entities.world_rock_layer = rock_layer as f32;
        entities.game_mode = game_mode;
        let spawn = WorldPos::new(
            spawn_x as f32 * TILE_SIZE,
            (spawn_y as f32 * TILE_SIZE - PLAYER_HEIGHT).max(0.0),
        );
        let light = LightMap::new(TilePos::new(spawn_x - 60, spawn_y - 45), 120, 120);
        self.guest_scene = Some(GuestScene {
            world: std::mem::replace(&mut self.world, world),
            minimap: std::mem::replace(&mut self.minimap, minimap),
            entities: std::mem::replace(&mut self.entities, entities),
            light: std::mem::replace(&mut self.light_map, light),
            player: self.player.clone(),
            interpolation: std::mem::replace(
                &mut self.player_interp,
                RenderInterpolated::new(spawn),
            ),
            spawn: std::mem::replace(&mut self.spawn_pos, spawn),
            day: std::mem::replace(&mut self.is_daytime, is_day),
            biome: std::mem::replace(&mut self.current_biome, BiomeType::Forest),
        });
        self.place_player_at_spawn();
        self.player.inventory = multiplayer_build::starting_inventory();
        self.player.inventory_open = false;
        self.player.coop_inventory = true;
        self.player.inventory_selection = None;
        self.player.cursor_item.clear();
        self.player.debuffs.clear();
        self.player.food = None;
        self.player.hp = i32::from(GUEST_MAX_HP);
        self.player.max_hp = i32::from(GUEST_MAX_HP);
        self.player.mana = i32::from(GUEST_BASE_MANA);
        self.player.max_mana = i32::from(GUEST_BASE_MANA);
        self.player.max_mana_bonus = 0;
        self.terrain_sync.coop_bobbers.clear();
        tracing::info!(
            width = max_tiles_x,
            height = max_tiles_y,
            "Receiving host world terrain"
        );
        Ok(())
    }

    fn receive_guest_chunk(&mut self, pos: ChunkPos, tiles: &[Tile]) {
        if self.guest_scene.is_none() || !self.world.contains_chunk_position(pos) {
            return;
        }
        let center = WorldPos(self.player.center()).to_tile_pos().to_chunk_pos();
        // A position update can cross a boundary before in-flight terrain arrives.
        if (pos.x - center.x).abs() > TERRAIN_RADIUS + 1
            || (pos.y - center.y).abs() > TERRAIN_RADIUS + 1
        {
            return;
        }
        let Ok(tiles) = <&[Tile; CHUNK_AREA]>::try_from(tiles) else {
            return;
        };
        if let Some(world) = Arc::get_mut(&mut self.world) {
            world.install_chunk_tiles(pos, tiles);
        } else {
            self.network_notice = Some("The streamed world is unavailable.".into());
        }
    }

    pub(crate) fn guest_has_terrain(&self) -> bool {
        if self.guest_scene.is_none() {
            return false;
        }
        let center = WorldPos(self.player.center()).to_tile_pos().to_chunk_pos();
        (-1..=1).all(|y| {
            (-1..=1).all(|x| {
                let pos = ChunkPos::new(center.x + x, center.y + y);
                !self.world.contains_chunk_position(pos) || self.world.chunks.contains_key(&pos)
            })
        })
    }

    pub(crate) fn send_guest_action(&mut self, input: &mut InputState, camera: &Camera2D) {
        self.player.inventory_cursor = input.cursor_screen_pos;
        let left_pressed = input.mouse_left && !input.inventory_left_down;
        input.inventory_left_down = input.mouse_left;
        let right_pressed = input.mouse_right && !input.right_button_down;
        input.right_button_down = input.mouse_right;
        input.mine_cooldown = input.mine_cooldown.saturating_sub(1);
        if std::mem::take(&mut input.quick_heal_requested) && self.player.can_use_items() {
            if let Some(client) = &mut self.net_client {
                let _ = client.send(NetPacket::QuickHeal);
            }
        }
        if self.player.inventory_open {
            if left_pressed && self.player.hp > 0 {
                self.click_guest_inventory(input.cursor_screen_pos);
            }
            return;
        }
        if !self.player.can_use_items() || self.handle_session_crafting(input) {
            return;
        }
        if input.mouse_right {
            let pos = camera
                .screen_to_world(input.cursor_screen_pos)
                .to_tile_pos();
            if self
                .world
                .get_tile(pos)
                .is_some_and(WiringManager::accepts_click)
            {
                if right_pressed && multiplayer_build::within_reach(&self.player, pos) {
                    if let Some(client) = &mut self.net_client {
                        let _ = client.send(NetPacket::MechanismRequest { x: pos.x, y: pos.y });
                    }
                }
                return;
            }
        }
        let active = self.player.inventory.active_item().id;
        if terraria_items::prelude::fishing_pole_power(active).is_some() {
            if left_pressed {
                let target_pos = camera
                    .screen_to_world(input.cursor_screen_pos)
                    .to_tile_pos();
                if let Some(client) = &mut self.net_client {
                    let _ = client.send_fishing_cast_request(target_pos);
                }
                self.player.item_animation_ticks = 20;
            }
            return;
        }
        if input.mine_cooldown > 0 {
            return;
        }
        if input.mouse_left && super::magic::GemStaff::for_item(active).is_some() {
            let aim = multiplayer_combat::aim_from_cursor(
                camera.screen_to_world(input.cursor_screen_pos).0,
                self.player.center(),
            );
            if let Some(client) = &mut self.net_client {
                let _ = client.send(NetPacket::CastRequest {
                    item_id: active.0 as u16,
                    aim,
                });
            }
            self.player.direction = multiplayer_combat::aim_direction(aim);
            input.mine_cooldown = u32::from(super::magic::CAST_TICKS);
            return;
        }
        if input.mouse_right && active == ItemId::MANA_CRYSTAL {
            if let Some(client) = &mut self.net_client {
                let _ = client.send(NetPacket::UseManaCrystal);
            }
            input.mine_cooldown = 15;
            return;
        }
        if input.mouse_left
            && self.player.inventory.active_item().id == multiplayer_combat::WOODEN_BOW
        {
            if self
                .player
                .inventory
                .has_item(multiplayer_combat::WOODEN_ARROW, 1)
            {
                let aim = multiplayer_combat::aim_from_cursor(
                    camera.screen_to_world(input.cursor_screen_pos).0,
                    self.player.center(),
                );
                if let Some(client) = &mut self.net_client {
                    let _ = client.send(NetPacket::BowRequest { aim });
                }
                self.player.direction = multiplayer_combat::aim_direction(aim);
                self.player.item_animation_ticks = u32::from(multiplayer_combat::SWING_TICKS);
                input.mine_cooldown = u32::from(multiplayer_combat::SWING_TICKS);
                self.audio.play(SoundId::BowShoot);
            }
            return;
        }
        if input.mouse_left
            && self.player.inventory.active_item().id == multiplayer_combat::STARTER_SWORD
        {
            let cursor = camera.screen_to_world(input.cursor_screen_pos);
            let direction = if cursor.x() < self.player.center().x {
                Direction::Left
            } else {
                Direction::Right
            };
            if let Some(client) = &mut self.net_client {
                let _ = client.send(NetPacket::MeleeRequest { direction });
            }
            self.player.direction = direction;
            self.player.item_animation_ticks = u32::from(multiplayer_combat::SWING_TICKS);
            input.mine_cooldown = u32::from(multiplayer_combat::SWING_TICKS);
            self.audio.play(SoundId::ItemSwing);
            return;
        }
        let Some(item_id) = multiplayer_build::selected_build_item(
            &self.item_registry,
            self.player.inventory.active_item().id,
            input.mouse_left,
            input.mouse_right,
        ) else {
            return;
        };
        let pos = camera
            .screen_to_world(input.cursor_screen_pos)
            .to_tile_pos();
        if !self.world.in_bounds(pos) || !multiplayer_build::within_reach(&self.player, pos) {
            return;
        }
        if let Some(client) = &mut self.net_client {
            let _ = client.send(NetPacket::BuildRequest {
                x: pos.x,
                y: pos.y,
                item_id,
            });
        }
        input.mine_cooldown = u32::from(multiplayer_build::BUILD_INTERVAL);
        self.player.item_animation_ticks = 12;
    }

    fn click_guest_inventory(&mut self, cursor: Vec2) {
        let previous = self.player.inventory_selection.take();
        let Some(slot) = terraria_renderer::inventory_ui::inventory_slot_at(&self.player, cursor)
        else {
            return;
        };
        let item = slot.get(&self.player.inventory);
        if let Some((from, expected_from)) = previous {
            if from != slot {
                if let Some(client) = &mut self.net_client {
                    let _ = client.send(NetPacket::InventoryMove(InventoryMove {
                        from: from.index(),
                        to: slot.index(),
                        expected_from,
                        expected_to: item,
                    }));
                }
            }
        } else if !item.is_empty() {
            self.player.inventory_selection = Some((slot, item));
        }
    }

    pub(crate) fn make_host(&self) -> NetServer {
        self.make_host_with_password(None)
    }

    pub(crate) fn make_host_with_password(&self, password: Option<String>) -> NetServer {
        let mut server = NetServer::new(NetPacket::WorldDataHeader {
            time: 0.0,
            is_day: self.is_daytime,
            moon_phase: self.world_header.moon_phase as u8,
            max_tiles_x: self.world.width_tiles as i32,
            max_tiles_y: self.world.height_tiles as i32,
            spawn_x: self.world_header.spawn_tile.x,
            spawn_y: self.world_header.spawn_tile.y,
            world_surface: self.world_header.surface_layer,
            rock_layer: self.world_header.rock_layer,
            world_id: self.world_header.world_id,
            world_name: self.world_header.world_name.clone(),
            game_mode: self.world_header.game_mode as u8,
        });
        server.set_password(password);
        server.enable_host_combat();
        server
    }

    /// Authoritatively teleports a connected guest to `dest_tile` if the 2x3 space above
    /// the destination pad is clear, sending `PlayerTeleport` and streaming destination chunks.
    pub(crate) fn teleport_remote_player(&mut self, player_id: u8, dest_tile: TilePos) -> bool {
        if !has_clear_teleporter_landing(&self.world, dest_tile) {
            return false;
        }
        let Some(actor) = self.remote_players.get_mut(&player_id) else {
            return false;
        };
        let Some(server) = self.net_server.as_mut() else {
            return false;
        };
        let dest_pos = teleporter_landing_pos(dest_tile, actor.body.size);
        if server.teleport_player(player_id, dest_pos.0).is_err() {
            return false;
        }
        actor.body.position = dest_pos;
        actor.body.velocity = Vec2::ZERO;
        actor.fall_start_y = dest_pos.y();
        actor.visual_history.fill(dest_pos);
        let dest_chunk = WorldPos(actor.center()).to_tile_pos().to_chunk_pos();
        self.terrain_sync
            .guests
            .entry(player_id)
            .or_default()
            .pending_teleport = Some((dest_pos.0, TELEPORT_ACK_GRACE_TICKS));
        self.terrain_sync
            .stream_chunks_for_peer(server, &self.world, player_id, dest_chunk);
        true
    }

    /// Processes a linked teleporter wire pulse from `from_pad` to `to_pad` for grounded
    /// local and remote players, rejecting obstructed destinations and preventing bounce-back
    /// within the same pulse.
    pub(crate) fn handle_host_teleporter_pulse(&mut self, from_pad: TilePos, to_pad: TilePos) {
        if !has_clear_teleporter_landing(&self.world, to_pad) {
            return;
        }
        if self.terrain_sync.last_teleport_pulse_tick != Some(self.combat_network_tick) {
            self.terrain_sync.last_teleport_pulse_tick = Some(self.combat_network_tick);
            self.terrain_sync.teleported_this_pulse.clear();
        }
        if !self
            .terrain_sync
            .teleported_this_pulse
            .contains(&HOST_PLAYER_ID)
            && is_standing_on_teleporter(
                &self.player,
                from_pad,
                &self.world,
                &self.tile_registry,
                true,
            )
        {
            let dest = teleporter_landing_pos(to_pad, self.player.body.size);
            self.player.body.position = dest;
            self.player.body.velocity = Vec2::ZERO;
            self.player.fall_start_y = dest.y();
            self.player.visual_history.fill(dest);
            self.player_interp = RenderInterpolated::new(dest);
            self.audio.play(SoundId::ManaRestore);
            if let Some(server) = &mut self.net_server {
                let _ = server.teleport_player(HOST_PLAYER_ID, dest.0);
            }
            self.terrain_sync
                .teleported_this_pulse
                .insert(HOST_PLAYER_ID);
        }

        let guests_to_teleport: Vec<u8> = self
            .remote_players
            .iter()
            .filter(|(id, player)| {
                !self.terrain_sync.teleported_this_pulse.contains(id)
                    && is_standing_on_teleporter(
                        player,
                        from_pad,
                        &self.world,
                        &self.tile_registry,
                        false,
                    )
            })
            .map(|(&id, _)| id)
            .collect();
        for guest_id in guests_to_teleport {
            if self.teleport_remote_player(guest_id, to_pad) {
                self.terrain_sync.teleported_this_pulse.insert(guest_id);
                self.audio.play_spatial(
                    SoundId::ManaRestore,
                    to_pad.to_world_center(),
                    self.player.body.position,
                );
            }
        }
    }

    /// Returns the local player's active fishing bobber position and bite state in both
    /// solo and co-op sessions.
    pub(crate) fn coop_fishing_line(&self) -> Option<(WorldPos, bool)> {
        if let Some(client) = &self.net_client {
            let local_id = client.player_id()?;
            return self.terrain_sync.coop_bobbers.get(&local_id).copied();
        }
        self.fishing_line()
    }

    /// Returns the active synced fishing bobber for `player_id`, if any.
    #[cfg(test)]
    pub(crate) fn coop_bobber(&self, player_id: u8) -> Option<(WorldPos, bool)> {
        self.terrain_sync.coop_bobbers.get(&player_id).copied()
    }

    /// Wakes liquids around both 2x2 pump footprints and streams updated chunks to guests.
    pub(crate) fn handle_pump_transfer_action(&mut self, inlet: TilePos, outlet: TilePos) {
        self.liquid_sim
            .wake_rect(inlet, TilePos::new(inlet.x + 1, inlet.y + 1));
        self.liquid_sim
            .wake_rect(outlet, TilePos::new(outlet.x + 1, outlet.y + 1));
        self.audio.play_spatial(
            SoundId::Splash,
            outlet.to_world_center(),
            self.player.body.position,
        );
        if let Some(server) = &mut self.net_server {
            self.terrain_sync
                .stream_affected_chunks(server, &self.world, &[inlet, outlet]);
        }
    }

    pub(crate) fn update_network(&mut self) {
        let mut mechanism_actions = Vec::new();
        let mut fishing_requests = Vec::new();
        if let Some(server) = &mut self.net_server {
            self.combat_network_tick = self.combat_network_tick.wrapping_add(1);
            self.terrain_sync.tick_pending_teleports();
            self.guest_builders
                .values_mut()
                .for_each(multiplayer_build::GuestBuilder::advance_tick);
            match server.tick() {
                Ok(events) => {
                    let mut quick_heals = BTreeSet::new();
                    let mut successful_casts = BTreeSet::new();
                    let mut consumed_crystals = BTreeSet::new();
                    for event in events {
                        match event {
                            ServerEvent::ClientConnected {
                                player_id,
                                guest_key,
                                ..
                            } => {
                                let mut builder = multiplayer_build::GuestBuilder::default();
                                if let Some(key) = guest_key {
                                    use super::multiplayer_persistence::GuestInventoryFile;
                                    let inventory = GuestInventoryFile::open(
                                        &self.profiles,
                                        &self.world_header,
                                        key,
                                    );
                                    let (save, items) = match inventory {
                                        Ok(data) => data,
                                        Err(error) => {
                                            tracing::warn!(%error, "Could not open returning guest inventory");
                                            let _ = server.disconnect_client(player_id, "Your co-op inventory is open elsewhere or could not be read.");
                                            server.broadcast(
                                                &NetPacket::PeerDisconnected { player_id },
                                                None,
                                            );
                                            continue;
                                        }
                                    };
                                    builder =
                                        multiplayer_build::GuestBuilder::persistent(save, items);
                                    let _ =
                                        server.send_to(player_id, &builder.inventory_packet(false));
                                }
                                let _ = server.send_to(
                                    player_id,
                                    &NetPacket::PlayerInfo {
                                        player_id: HOST_PLAYER_ID,
                                        name: self.player.name.clone(),
                                        difficulty: 0,
                                    },
                                );
                                let _ = server.send_to(
                                    player_id,
                                    &NetPacket::PeerArmor {
                                        player_id: HOST_PLAYER_ID,
                                        armor: multiplayer_build::visible_armor(
                                            &self.player.inventory,
                                        ),
                                    },
                                );
                                for (&peer_id, peer) in &self.guest_builders {
                                    let _ = server.send_to(
                                        player_id,
                                        &NetPacket::PeerArmor {
                                            player_id: peer_id,
                                            armor: peer.visible_armor(),
                                        },
                                    );
                                }
                                for (&fisher_id, &(bobber, biting)) in
                                    &self.terrain_sync.coop_bobbers
                                {
                                    let _ = server.send_to(
                                        player_id,
                                        &NetPacket::FishingState {
                                            player_id: fisher_id,
                                            active: true,
                                            bobber: bobber.0,
                                            biting,
                                        },
                                    );
                                }
                                let armor = builder.visible_armor();
                                if armor != [0; 3] {
                                    server.broadcast(
                                        &NetPacket::PeerArmor { player_id, armor },
                                        Some(player_id),
                                    );
                                }
                                let vitals = builder.vitals();
                                server.set_player_health(player_id, vitals.hp);
                                self.guest_builders.insert(player_id, builder);
                                self.guest_combat.insert(
                                    player_id,
                                    multiplayer_combat::GuestCombat::with_respawn_ticks(
                                        vitals.respawn_ticks,
                                    ),
                                );
                            }
                            ServerEvent::PlayerMoved {
                                player_id,
                                pos,
                                vel,
                                direction,
                                ..
                            } => {
                                let Some(peer) = server.player(player_id) else {
                                    continue;
                                };
                                if !self.terrain_sync.accept_guest_movement(player_id, pos) {
                                    continue;
                                }
                                let returning = !self.remote_players.contains_key(&player_id);
                                update_peer(
                                    &mut self.remote_players,
                                    &self.world,
                                    &peer.name,
                                    NetPacket::PlayerSync {
                                        id: player_id,
                                        pos,
                                        vel,
                                        hp: peer.hp,
                                        max_hp: peer.max_hp,
                                        direction,
                                    },
                                );
                                if returning {
                                    if let (Some(actor), Some(builder)) = (
                                        self.remote_players.get_mut(&player_id),
                                        self.guest_builders.get(&player_id),
                                    ) {
                                        let saved = builder.vitals();
                                        actor.max_mana = i32::from(saved.max_mana);
                                        actor.mana = i32::from(saved.mana);
                                        actor.mana_regen_delay = f32::from(saved.mana_regen_delay);
                                        actor.mana_regen_count = i32::from(saved.mana_regen_count);
                                        builder.update_equipment(actor);
                                        sync_effect(
                                            actor,
                                            Debuff::PotionSickness,
                                            saved.potion_sickness_ticks,
                                        );
                                        sync_effect(actor, Debuff::Poisoned, saved.poisoned_ticks);
                                        sync_effect(actor, Debuff::Frozen, saved.frozen_ticks);
                                        actor.poison_damage_count = saved.poison_damage_count;
                                    }
                                }
                            }
                            ServerEvent::ClientDisconnected { player_id, .. } => {
                                self.remote_players.remove(&player_id);
                                self.terrain_sync.guests.remove(&player_id);
                                if let Some(cast) =
                                    self.terrain_sync.guest_fishing.remove(&player_id)
                                {
                                    let bobber = self
                                        .terrain_sync
                                        .coop_bobbers
                                        .remove(&player_id)
                                        .map_or_else(
                                            || cast.target.to_world_center().0,
                                            |(pos, _)| pos.0,
                                        );
                                    let _ = server
                                        .broadcast_fishing_state(player_id, false, bobber, false);
                                } else {
                                    self.terrain_sync.coop_bobbers.remove(&player_id);
                                }
                                if let Some(mut builder) = self.guest_builders.remove(&player_id) {
                                    if let Err(error) = builder.checkpoint() {
                                        tracing::warn!(%error, "Deferring disconnected guest inventory save");
                                        self.pending_guest_saves.push(builder);
                                    }
                                }
                                self.guest_combat.remove(&player_id);
                            }
                            ServerEvent::MeleeRequested {
                                player_id,
                                direction,
                            } => {
                                if let (Some(combat), Some(actor)) = (
                                    self.guest_combat.get_mut(&player_id),
                                    self.remote_players.get(&player_id),
                                ) {
                                    combat.swing(actor, direction, &mut self.entities.npcs);
                                }
                            }
                            ServerEvent::BowRequested { player_id, aim } => {
                                if let (Some(combat), Some(actor), Some(builder)) = (
                                    self.guest_combat.get_mut(&player_id),
                                    self.remote_players.get(&player_id),
                                    self.guest_builders.get_mut(&player_id),
                                ) {
                                    if combat.shoot(
                                        player_id,
                                        actor,
                                        builder,
                                        aim,
                                        &mut self.entities,
                                    ) {
                                        let _ = server
                                            .send_to(player_id, &builder.inventory_packet(false));
                                    }
                                }
                            }
                            ServerEvent::CastRequested {
                                player_id,
                                item_id,
                                aim,
                            } => {
                                if let (Some(combat), Some(actor), Some(builder)) = (
                                    self.guest_combat.get_mut(&player_id),
                                    self.remote_players.get_mut(&player_id),
                                    self.guest_builders.get(&player_id),
                                ) {
                                    if combat.cast(
                                        player_id,
                                        actor,
                                        builder,
                                        ItemId(i32::from(item_id)),
                                        aim,
                                        &mut self.entities,
                                    ) {
                                        successful_casts.insert(player_id);
                                    }
                                }
                            }
                            ServerEvent::ManaCrystalRequested { player_id } => {
                                if let (Some(actor), Some(builder)) = (
                                    self.remote_players.get_mut(&player_id),
                                    self.guest_builders.get_mut(&player_id),
                                ) {
                                    if builder.use_mana_crystal(actor) {
                                        consumed_crystals.insert(player_id);
                                        let _ = server
                                            .send_to(player_id, &builder.inventory_packet(false));
                                    }
                                }
                            }
                            ServerEvent::BuildRequested {
                                player_id,
                                x,
                                y,
                                item_id,
                            } => {
                                if let (Some(builder), Some(actor)) = (
                                    self.guest_builders.get_mut(&player_id),
                                    self.remote_players.get(&player_id),
                                ) {
                                    let occupants = std::iter::once(&self.player).chain(
                                        self.remote_players
                                            .iter()
                                            .filter(|(id, _)| **id != player_id)
                                            .map(|(_, peer)| peer),
                                    );
                                    let pos = TilePos::new(x, y);
                                    if let Some(leftover) = builder.apply(
                                        &self.item_registry,
                                        &self.world,
                                        &mut self.tile_interaction,
                                        (pos, item_id),
                                        actor,
                                        occupants,
                                    ) {
                                        self.liquid_sim.wake_neighbors(pos);
                                        let _ = server
                                            .send_to(player_id, &builder.inventory_packet(false));
                                        if let Some(item) = leftover {
                                            self.entities.spawn_dropped_item(
                                                item,
                                                pos.to_world_top_left(),
                                                Vec2::new(0.0, -2.5),
                                            );
                                        }
                                    }
                                }
                            }
                            ServerEvent::MechanismRequested { player_id, x, y } => {
                                let pos = TilePos::new(x, y);
                                if let (Some(actor), Some(builder)) = (
                                    self.remote_players.get(&player_id),
                                    self.guest_builders.get_mut(&player_id),
                                ) {
                                    if self
                                        .world
                                        .get_tile(pos)
                                        .is_some_and(WiringManager::accepts_click)
                                        && builder.use_mechanism(actor, pos)
                                    {
                                        let actions = self.wire_network.interact(&self.world, pos);
                                        tracing::info!(
                                            player_id,
                                            ?pos,
                                            actions = actions.len(),
                                            "Guest triggered wiring mechanism"
                                        );
                                        mechanism_actions.extend(actions);
                                    }
                                }
                            }
                            ServerEvent::CraftRequested {
                                player_id,
                                recipe_id,
                            } => {
                                if let (Some(builder), Some(actor)) = (
                                    self.guest_builders.get_mut(&player_id),
                                    self.remote_players.get(&player_id),
                                ) {
                                    if builder.craft(
                                        &self.crafting_registry,
                                        &self.item_registry,
                                        &self.world,
                                        actor,
                                        recipe_id,
                                    ) {
                                        let _ = server
                                            .send_to(player_id, &builder.inventory_packet(false));
                                    }
                                }
                            }
                            ServerEvent::InventoryMoveRequested { player_id, request } => {
                                if let Some(builder) = self.guest_builders.get_mut(&player_id) {
                                    let previous_armor = builder.visible_armor();
                                    if self
                                        .remote_players
                                        .get(&player_id)
                                        .is_some_and(|actor| actor.hp > 0)
                                        && builder.move_item(&self.item_registry, request)
                                    {
                                        let _ = server
                                            .send_to(player_id, &builder.inventory_packet(false));
                                        let armor = builder.visible_armor();
                                        if armor != previous_armor {
                                            server.broadcast(
                                                &NetPacket::PeerArmor { player_id, armor },
                                                Some(player_id),
                                            );
                                        }
                                    }
                                }
                            }
                            ServerEvent::QuickHealRequested { player_id } => {
                                quick_heals.insert(player_id);
                            }
                            ServerEvent::FishingCastRequest {
                                player_id,
                                target_tile,
                            } => {
                                fishing_requests.push((player_id, target_tile));
                            }
                            _ => {}
                        }
                    }
                    mechanism_actions.extend(self.pressure_plates.pulse(
                        &self.world,
                        &self.tile_registry,
                        &mut self.wire_network,
                        &self.player,
                        self.remote_players.values(),
                    ));
                    if server.connected_count() > 0 {
                        let pickups = multiplayer_loot::collect(
                            &mut self.entities.items,
                            self.player.center(),
                            &mut self.remote_players,
                            &mut self.guest_builders,
                            &self.item_registry,
                        );
                        for &id in &pickups.inventory {
                            let _ = server
                                .send_to(id, &self.guest_builders[&id].inventory_packet(true));
                        }
                        let world_mode = self.world_header.game_mode as u8;
                        for (&guest, player) in &mut self.remote_players {
                            if let Some(builder) = self.guest_builders.get(&guest) {
                                apply_remote_armor(player, builder.visible_armor());
                                builder.update_equipment(player);
                            }
                            let was_frozen = player.has_debuff(Debuff::Frozen);
                            let was_poisoned = player.has_debuff(Debuff::Poisoned);
                            let in_lava = player.hp > 0
                                && player.immune_time_ticks <= 1
                                && terraria_liquids::prelude::LiquidSimulator::sample_entity_liquid(
                                    player.body.position,
                                    player.body.size,
                                    &self.world,
                                )
                                .in_lava;
                            let respawn_ticks =
                                self.guest_combat.get_mut(&guest).map_or(0, |combat| {
                                    combat.advance(
                                        player,
                                        &self.entities.npcs,
                                        &mut self.entities.projectiles,
                                        multiplayer_combat::GuestCombatFrame {
                                            world_mode,
                                            tick: self.combat_network_tick,
                                            spawn: self.spawn_pos,
                                            in_lava,
                                        },
                                    );
                                    combat.respawn_ticks()
                                });
                            if player.mana < player.effective_max_mana() {
                                player.update_mana_regen(
                                    player.body.velocity.length_squared() >= 0.01,
                                );
                            } else {
                                player.mana_regen_delay = 0.0;
                                player.mana_regen_count = 0;
                            }
                            let mana = GuestManaView {
                                current: player.mana as u16,
                                maximum: player.effective_max_mana() as u16,
                                cast: successful_casts.contains(&guest),
                                restored: consumed_crystals.contains(&guest)
                                    || pickups.mana_restored.contains(&guest),
                            };
                            let potion_requested = quick_heals.contains(&guest);
                            let mut drank_potion = false;
                            let poisoned_ticks = player.debuff_ticks(Debuff::Poisoned) as u16;
                            let frozen_ticks = player.debuff_ticks(Debuff::Frozen) as u16;
                            let frozen = (frozen_ticks > 0).then_some(FrozenView {
                                ticks: frozen_ticks,
                                position: player.body.position.0,
                            });
                            server.set_frozen_position(guest, frozen.map(|view| view.position));
                            if frozen.is_some() {
                                player.body.velocity = Vec2::ZERO;
                            }
                            let mut potion_sickness_ticks =
                                player.debuff_ticks(Debuff::PotionSickness) as u16;
                            if let Some(builder) = self.guest_builders.get_mut(&guest) {
                                drank_potion = potion_requested && builder.quick_heal(player);
                                if drank_potion {
                                    let _ = server.send_to(guest, &builder.inventory_packet(false));
                                    potion_sickness_ticks =
                                        player.debuff_ticks(Debuff::PotionSickness) as u16;
                                }
                                builder.remember_vitals(GuestVitals {
                                    hp: player.hp as u8,
                                    potion_sickness_ticks,
                                    respawn_ticks,
                                    poisoned_ticks,
                                    frozen_ticks,
                                    poison_damage_count: if poisoned_ticks > 0 {
                                        player.poison_damage_count
                                    } else {
                                        0
                                    },
                                    mana: mana.current,
                                    max_mana: player.max_mana as u16,
                                    mana_regen_delay: player.mana_regen_delay.ceil() as u16,
                                    mana_regen_count: player.mana_regen_count as u8,
                                });
                            }
                            let health_changed = server
                                .player(guest)
                                .is_some_and(|state| state.hp != player.hp);
                            if health_changed {
                                server.set_player_health(guest, player.hp as u8);
                                server.broadcast(
                                    &NetPacket::PlayerSync {
                                        id: guest,
                                        pos: player.body.position.0,
                                        vel: player.body.velocity,
                                        hp: player.hp,
                                        max_hp: player.max_hp,
                                        direction: player.direction,
                                    },
                                    Some(guest),
                                );
                            }
                            if health_changed
                                || was_frozen != frozen.is_some()
                                || was_poisoned != (poisoned_ticks > 0)
                                || drank_potion
                                || pickups.restorative_collected
                                || mana.cast
                                || mana.restored
                                || !pickups.inventory.is_empty()
                                || self.combat_network_tick.is_multiple_of(6)
                            {
                                let npcs = multiplayer_combat::snapshots(
                                    &self.entities.npcs,
                                    player.center(),
                                );
                                let drops = multiplayer_loot::snapshots(
                                    &self.entities.items,
                                    player.center(),
                                );
                                let _ = server.send_to(
                                    guest,
                                    &NetPacket::EncounterFrame {
                                        guest_hp: player.hp as u8,
                                        mana,
                                        potion_sickness_ticks,
                                        poisoned_ticks,
                                        frozen,
                                        npcs,
                                        drops,
                                    },
                                );
                            }
                            if self.combat_network_tick.is_multiple_of(3) {
                                let frame = self.guest_combat.get_mut(&guest).and_then(|combat| {
                                    combat.projectile_frame(
                                        &self.entities.projectiles,
                                        player.center(),
                                    )
                                });
                                if let Some(frame) = frame {
                                    let _ = server.send_to(guest, &frame);
                                }
                            }
                            let center = WorldPos(player.center()).to_tile_pos().to_chunk_pos();
                            self.terrain_sync
                                .send_nearby(server, &self.world, guest, center);
                        }
                        server.broadcast(
                            &NetPacket::PlayerSync {
                                id: HOST_PLAYER_ID,
                                pos: self.player.body.position.0,
                                vel: self.player.body.velocity,
                                hp: self.player.hp,
                                max_hp: self.player.max_hp,
                                direction: self.player.direction,
                            },
                            None,
                        );
                        let armor = multiplayer_build::visible_armor(&self.player.inventory);
                        if armor != self.last_host_armor {
                            server.broadcast(
                                &NetPacket::PeerArmor {
                                    player_id: HOST_PLAYER_ID,
                                    armor,
                                },
                                None,
                            );
                            self.last_host_armor = armor;
                        }
                    }
                }
                Err(error) => tracing::warn!(%error, "Host network tick failed"),
            }
        }

        if self.net_server.is_some() {
            let tick = self.combat_network_tick;
            for (guest_id, target_tile) in fishing_requests {
                self.handle_guest_fishing_request(guest_id, target_tile, tick);
            }
            self.advance_guest_fishing(tick);
        }

        if !mechanism_actions.is_empty() {
            let host_pos_before = self.player.body.position;
            self.apply_wiring_actions(
                &mechanism_actions,
                GameDifficulty::from_world_mode(self.world_header.game_mode as u8),
            );
            if self.player.body.position != host_pos_before {
                if self.terrain_sync.last_teleport_pulse_tick != Some(self.combat_network_tick) {
                    self.terrain_sync.last_teleport_pulse_tick = Some(self.combat_network_tick);
                    self.terrain_sync.teleported_this_pulse.clear();
                }
                self.terrain_sync
                    .teleported_this_pulse
                    .insert(HOST_PLAYER_ID);
            }
            for action in &mechanism_actions {
                match *action {
                    MechanismAction::Teleport { from, to } => {
                        self.handle_host_teleporter_pulse(from, to);
                    }
                    MechanismAction::PumpTransfer {
                        inlet,
                        outlet,
                        transferred,
                    } if transferred > 0 => {
                        self.handle_pump_transfer_action(inlet, outlet);
                    }
                    _ => {}
                }
            }
            self.light_propagator.compute_lighting(
                &self.world,
                &self.tile_registry,
                &mut self.light_map,
            );
        }

        for (pos, item) in self.tile_interaction.detached_drops.drain(..) {
            self.entities.spawn_dropped_item(
                terraria_items::prelude::Item::new(item, 1),
                pos.to_world_top_left(),
                Vec2::new(0.0, -2.5),
            );
        }

        if self.net_server.is_some() && self.combat_network_tick.is_multiple_of(GUEST_SAVE_INTERVAL)
        {
            if let Err(error) = self.save_guest_inventories() {
                tracing::warn!(%error);
            }
        }

        let Some(client) = &mut self.net_client else {
            return;
        };
        let events = match client.tick() {
            Ok(events) => events,
            Err(error) => {
                self.network_notice = Some(format!("Lost connection: {error}"));
                return;
            }
        };
        for event in events {
            match event {
                ClientEvent::Connected { world_header, .. } => {
                    if let Err(error) = self.begin_guest_scene(world_header) {
                        self.network_notice = Some(error.into());
                        return;
                    }
                }
                ClientEvent::PeerPlayerSync(packet @ NetPacket::PlayerSync { id, .. }) => {
                    let peer = self.net_client.as_ref().and_then(|client| client.peer(id));
                    let name = peer.map_or("", |peer| peer.name.as_str());
                    update_peer(&mut self.remote_players, &self.world, name, packet);
                    if let (Some(player), Some(peer)) = (self.remote_players.get_mut(&id), peer) {
                        apply_remote_armor(player, peer.visible_armor);
                    }
                }
                ClientEvent::PeerArmor { player_id, armor } => {
                    if let Some(player) = self.remote_players.get_mut(&player_id) {
                        apply_remote_armor(player, armor);
                    }
                }
                ClientEvent::PeerDisconnected { player_id } => {
                    self.remote_players.remove(&player_id);
                    self.terrain_sync.coop_bobbers.remove(&player_id);
                }
                ClientEvent::TerrainChunk(NetPacket::TerrainChunk { x, y, tiles }) => {
                    self.receive_guest_chunk(ChunkPos::new(x, y), &tiles);
                }
                ClientEvent::GuestInventory(NetPacket::GuestInventory { items, picked_up })
                    if self.guest_scene.is_some() =>
                {
                    multiplayer_build::update_inventory(&mut self.player.inventory, items);
                    if self
                        .player
                        .inventory_selection
                        .is_some_and(|(slot, expected)| {
                            slot.get(&self.player.inventory) != expected
                        })
                    {
                        self.player.inventory_selection = None;
                    }
                    if picked_up {
                        self.audio.play(SoundId::Pickup);
                    }
                }
                ClientEvent::ProjectileFrame(NetPacket::ProjectileFrame { projectiles })
                    if self.guest_scene.is_some() =>
                {
                    self.entities.projectiles = projectiles
                        .into_iter()
                        .map(multiplayer_combat::receive_projectile)
                        .collect();
                }
                ClientEvent::Disconnected { reason } => {
                    self.network_notice = Some(format!("Disconnected: {reason}"));
                    return;
                }
                ClientEvent::EncounterFrame(NetPacket::EncounterFrame {
                    guest_hp,
                    mana,
                    potion_sickness_ticks,
                    poisoned_ticks,
                    frozen,
                    npcs,
                    drops,
                }) if self.guest_scene.is_some() => {
                    let hp = i32::from(guest_hp);
                    let gained_health = self.player.hp > 0 && hp > self.player.hp;
                    if hp < self.player.hp {
                        self.audio.play(SoundId::PlayerHit);
                    } else if hp > 0 && self.player.hp <= 0 {
                        self.place_player_at_spawn();
                    }
                    self.player.hp = hp;
                    self.player.mana = i32::from(mana.current);
                    self.player.max_mana = i32::from(mana.maximum);
                    if mana.cast {
                        self.audio.play(SoundId::MagicShoot);
                        self.player.item_animation_ticks = u32::from(super::magic::CAST_TICKS);
                    } else if mana.restored {
                        self.audio.play(SoundId::ManaRestore);
                    }
                    let previous_sickness = self.player.debuff_ticks(Debuff::PotionSickness);
                    sync_effect(
                        &mut self.player,
                        Debuff::PotionSickness,
                        potion_sickness_ticks,
                    );
                    sync_effect(&mut self.player, Debuff::Poisoned, poisoned_ticks);
                    sync_effect(
                        &mut self.player,
                        Debuff::Frozen,
                        frozen.map_or(0, |view| view.ticks),
                    );
                    if let Some(view) = frozen {
                        self.player.body.position = WorldPos(view.position);
                        self.player.body.velocity = Vec2::ZERO;
                    }
                    if gained_health {
                        let sound = if previous_sickness == 0 && potion_sickness_ticks > 0 {
                            SoundId::PotionDrink
                        } else {
                            SoundId::Pickup
                        };
                        self.audio.play(sound);
                    }
                    self.entities.npcs =
                        npcs.into_iter().map(multiplayer_combat::receive).collect();
                    self.entities.items =
                        drops.into_iter().map(multiplayer_loot::receive).collect();
                }
                ClientEvent::PlayerTeleport {
                    player_id,
                    position,
                } if self.guest_scene.is_some() => {
                    let dest = WorldPos(position);
                    let is_local = self
                        .net_client
                        .as_ref()
                        .and_then(terraria_net::NetClient::player_id)
                        == Some(player_id);
                    if is_local {
                        self.player.body.position = dest;
                        self.player.body.velocity = Vec2::ZERO;
                        self.player.fall_start_y = position.y;
                        self.player.visual_history.fill(dest);
                        self.player_interp = RenderInterpolated::new(dest);
                        self.audio.play(SoundId::ManaRestore);
                    } else if let Some(remote) = self.remote_players.get_mut(&player_id) {
                        remote.body.position = dest;
                        remote.body.velocity = Vec2::ZERO;
                        remote.fall_start_y = position.y;
                        remote.visual_history.fill(dest);
                    }
                }
                ClientEvent::FishingState {
                    player_id,
                    active,
                    bobber,
                    biting,
                } if self.guest_scene.is_some() => {
                    if active {
                        self.terrain_sync
                            .coop_bobbers
                            .insert(player_id, (WorldPos(bobber), biting));
                    } else {
                        self.terrain_sync.coop_bobbers.remove(&player_id);
                    }
                }
                _ => {}
            }
        }
        if let Some(client) = self
            .net_client
            .as_mut()
            .filter(|client| client.is_connected())
        {
            let _ = client.send_player_sync(
                self.player.body.position.0,
                self.player.body.velocity,
                self.player.hp,
                self.player.max_hp,
                self.player.direction,
            );
        }
    }

    pub(crate) fn end_multiplayer(&mut self) {
        if let Some(mut client) = self.net_client.take() {
            let _ = client.disconnect("Left session");
        }
        if let Some(local) = self.guest_scene.take() {
            self.world = local.world;
            self.minimap = local.minimap;
            self.entities = local.entities;
            self.light_map = local.light;
            self.player = local.player;
            self.player_interp = local.interpolation;
            self.spawn_pos = local.spawn;
            self.is_daytime = local.day;
            self.current_biome = local.biome;
        }
        self.terrain_sync.guests.clear();
        self.terrain_sync.last_teleport_pulse_tick = None;
        self.terrain_sync.teleported_this_pulse.clear();
        self.terrain_sync.guest_fishing.clear();
        self.terrain_sync.coop_bobbers.clear();
        if let Err(error) = self.save_guest_inventories() {
            tracing::warn!(%error, "Retaining unsaved guest data for retry");
        }
        self.pending_guest_saves.extend(
            self.guest_builders
                .drain()
                .map(|(_, guest)| guest)
                .filter(|guest| guest.has_unsaved_items()),
        );
        self.guest_combat.clear();
        self.net_server = None;
        self.remote_players.clear();
        self.last_host_armor = [0; 3];
        self.network_notice = None;
    }
}

fn has_clear_teleporter_landing(world: &WorldMap, dest_tile: TilePos) -> bool {
    if !world.in_bounds(dest_tile) {
        return false;
    }
    let Some(min_y) = dest_tile.y.checked_sub(3) else {
        return false;
    };
    let Some(max_x) = dest_tile.x.checked_add(1) else {
        return false;
    };
    for y in min_y..dest_tile.y {
        for x in dest_tile.x..=max_x {
            if !world
                .get_tile(TilePos::new(x, y))
                .is_some_and(|tile| !tile.is_solid())
            {
                return false;
            }
        }
    }
    true
}

fn teleporter_landing_pos(dest_tile: TilePos, body_size: Vec2) -> WorldPos {
    WorldPos::new(
        (dest_tile.x as f32 + 1.5) * TILE_SIZE - body_size.x * 0.5,
        dest_tile.y as f32 * TILE_SIZE - body_size.y,
    )
}

fn is_standing_on_teleporter(
    player: &PlayerState,
    pad: TilePos,
    world: &WorldMap,
    tile_registry: &TileRegistry,
    local: bool,
) -> bool {
    if player.hp <= 0 {
        return false;
    }
    let grounded = (local && player.body.on_ground)
        || CollisionSolver::has_floor_contact(&player.body, world, tile_registry);
    if !grounded {
        return false;
    }
    let feet_x = ((player.body.position.x() + player.body.size.x * 0.5) / TILE_SIZE).floor() as i32;
    let feet_y = ((player.body.position.y() + player.body.size.y) / TILE_SIZE).floor() as i32;
    (pad.x..=pad.x + 2).contains(&feet_x) && (feet_y == pad.y || feet_y == pad.y - 1)
}

fn update_peer(
    players: &mut BTreeMap<u8, PlayerState>,
    world: &WorldMap,
    name: &str,
    packet: NetPacket,
) {
    let NetPacket::PlayerSync {
        id,
        pos,
        vel,
        hp,
        max_hp,
        direction,
    } = packet
    else {
        return;
    };
    let edge = Vec2::new(world.width_tiles as f32, world.height_tiles as f32) * TILE_SIZE;
    if !pos.cmpge(Vec2::ZERO).all() || !pos.cmplt(edge).all() {
        players.remove(&id);
        return;
    }
    let name = if name.is_empty() { "Peer" } else { name };
    let player = players
        .entry(id)
        .or_insert_with(|| PlayerState::new(name, WorldPos(pos)));
    if player.name != name {
        name.clone_into(&mut player.name);
    }
    player.body.position = WorldPos(pos);
    player.body.velocity = vel;
    player.hp = hp;
    player.max_hp = max_hp;
    player.direction = direction;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{apply_menu_action, Camera2D, InputState, PlayerInput};
    use terraria_core::menu_ui::{MenuScreen, MenuState};
    use terraria_core::prelude::{EntityId, ItemId, NpcId, ProjectileId, TileId};
    use terraria_entities::npc::Npc;
    use terraria_entities::prelude::Projectile;
    use terraria_items::inventory_slot::InventorySlot;
    use terraria_items::prelude::Item;
    use terraria_net::NetClient;
    use terraria_world::interaction::TileInteractionManager;

    #[test]
    fn tcp_host_applies_lava_damage_and_immunity_to_guest() {
        let mut host = EngineState::with_world(20, 20, WorldMap::new(64, 64));
        host.world_header.spawn_tile = TilePos::new(20, 20);
        host.world_header.surface_layer = 24.0;
        host.world_header.rock_layer = 42.0;
        let mut guest = EngineState::with_world(20, 20, WorldMap::new(64, 64));
        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());
        for _ in 0..120 {
            host.update_network();
            guest.update_network();
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(guest.guest_has_terrain());
        let hazard = WorldPos(host.remote_players[&0].center()).to_tile_pos();
        let mut lava = Tile::EMPTY;
        lava.set_liquid(terraria_core::types::LiquidType::Lava, 255);
        host.world.set_tile(hazard, lava);
        host.update_network();
        assert_eq!(host.remote_players[&0].hp, 50);
        assert_eq!(host.remote_players[&0].immune_time_ticks, 40);
        for _ in 0..120 {
            guest.update_network();
            if guest.player.hp == 50 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(guest.player.hp, 50);
        for _ in 0..39 {
            host.update_network();
            guest.update_network();
            assert_eq!(host.remote_players[&0].hp, 50);
        }
        host.update_network();
        assert_eq!(host.remote_players[&0].hp, 0);
        assert_eq!(
            host.guest_combat[&0].respawn_ticks(),
            crate::multiplayer_persistence::KNOCKOUT_TICKS
        );
    }

    #[test]
    fn tcp_guest_gem_staff_obeys_mana_obstacles_and_save_state() {
        let directory = tempfile::tempdir().unwrap();
        let mut host = EngineState::new(50, 50);
        host.profiles = crate::frontend::ProfileStore::new(directory.path().join("host"));
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        host.world_header.world_id = 88;
        host.world_header.unique_id = [0x5c; 16];
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId::STONE);
        for x in 44..72 {
            host.world.set_tile(TilePos::new(x, 50), stone);
        }
        for y in 44..50 {
            host.world.set_tile(TilePos::new(60, y), stone);
        }
        host.player.body.position = WorldPos::new(720.0, 758.0);
        let start = |host: &mut EngineState| {
            let mut server = host.make_host();
            let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
            host.net_server = Some(server);
            address
        };
        let address = start(&mut host);
        let mut guest = EngineState::new(51, 50);
        guest.profiles = crate::frontend::ProfileStore::new(directory.path().join("guest"));
        let key =
            crate::multiplayer_persistence::join_key(&guest.profiles, None, &address).unwrap();
        guest.net_client = Some(guest.connect_as_guest(&address).unwrap());
        let mut observer = EngineState::new(52, 50);
        observer.net_client = Some(NetClient::connect_tcp(&address, "Observer").unwrap());
        for _ in 0..120 {
            host.update_network();
            guest.update_network();
            observer.update_network();
            if guest.guest_has_terrain()
                && observer.guest_has_terrain()
                && host.remote_players.len() == 2
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(guest.guest_has_terrain() && observer.guest_has_terrain());
        observer.player.body.position = WorldPos::new(1060.0, 758.0);
        observer.update_network();
        let drop_position = WorldPos(guest.player.center() - Vec2::splat(8.0));
        let drop = |host: &mut EngineState, id| {
            host.entities
                .spawn_dropped_item(Item::new(id, 1), drop_position, Vec2::ZERO);
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        };
        drop(&mut host, ItemId::RUBY_STAFF);
        drop(&mut host, ItemId::MANA_CRYSTAL);
        for _ in 0..120 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.count_item(ItemId::MANA_CRYSTAL) == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(guest.player.mana, 20);
        let staff = guest
            .player
            .inventory
            .slots
            .iter()
            .position(|item| item.id == ItemId::RUBY_STAFF)
            .unwrap();
        let crystal = guest
            .player
            .inventory
            .slots
            .iter()
            .position(|item| item.id == ItemId::MANA_CRYSTAL)
            .unwrap();
        guest.player.inventory.select_slot(staff);

        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = guest.player.body.position;
        let idle = PlayerInput::default();
        let mut host_input = InputState::default();
        let spell_target = WorldPos::new(870.0, guest.player.center().y);
        let hp = |state: &EngineState, id| {
            state
                .entities
                .npcs
                .iter()
                .find(|npc| npc.id == id)
                .map(|npc| npc.hp)
        };
        let make_target = |id, x| {
            let mut npc = Npc::new(id, NpcId(1), WorldPos::new(x, 768.0), Vec2::new(24.0, 30.0));
            npc.hp = 60;
            npc.max_hp = 60;
            npc
        };
        let front = EntityId(61_000);
        let behind = EntityId(61_001);
        host.entities
            .npcs
            .extend([make_target(front, 868.0), make_target(behind, 984.0)]);
        let cast = |guest: &mut EngineState| {
            let mut input = InputState {
                mouse_left: true,
                cursor_screen_pos: camera.world_to_screen(spell_target),
                ..Default::default()
            };
            guest.send_guest_action(&mut input, &camera);
        };
        guest
            .net_client
            .as_mut()
            .unwrap()
            .send(NetPacket::CastRequest {
                item_id: ItemId::DIAMOND_STAFF.0 as u16,
                aim: Vec2::X,
            })
            .unwrap();
        cast(&mut guest);
        cast(&mut guest);
        let mut observer_saw_bolt = false;
        for tick in 1..24 {
            host.tick(tick, &idle, &mut host_input, &camera);
            guest.update_network();
            observer.update_network();
            observer_saw_bolt |= observer
                .entities
                .projectiles
                .iter()
                .any(|bolt| bolt.proj_type == ProjectileId::RUBY_BOLT);
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(observer_saw_bolt);
        assert_eq!(guest.player.mana, 13);
        assert_eq!(observer.player.mana, 20);
        assert!(hp(&host, front).is_some_and(|hp| hp < 60));
        host.entities.npcs.retain(|npc| npc.id != front);

        cast(&mut guest);
        for tick in 24..48 {
            host.tick(tick, &idle, &mut host_input, &camera);
            guest.update_network();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(guest.player.mana, 6);
        assert_eq!(hp(&host, behind), Some(60));
        assert!(host
            .entities
            .projectiles
            .iter()
            .all(|p| p.proj_type != ProjectileId::RUBY_BOLT));
        cast(&mut guest);
        for _ in 0..12 {
            host.update_network();
            guest.update_network();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(guest.player.mana, 6);
        assert!(host.entities.projectiles.is_empty());

        drop(&mut host, ItemId(184));
        for _ in 0..14 {
            host.update_network();
            guest.update_network();
        }
        assert_eq!(guest.player.mana, 20);
        assert_eq!(guest.player.inventory.count_item(ItemId(184)), 0);
        guest.player.inventory.select_slot(crystal);
        let mut use_crystal = InputState {
            mouse_right: true,
            ..Default::default()
        };
        guest.send_guest_action(&mut use_crystal, &camera);
        for _ in 0..18 {
            host.update_network();
            guest.update_network();
        }
        assert_eq!(guest.player.effective_max_mana(), 40);
        assert_eq!(guest.player.inventory.count_item(ItemId::MANA_CRYSTAL), 0);
        guest.player.inventory.select_slot(staff);
        cast(&mut guest);
        for _ in 0..18 {
            host.update_network();
            guest.update_network();
        }
        assert_eq!(guest.player.mana, 33);

        host.end_multiplayer();
        guest.end_multiplayer();
        observer.end_multiplayer();
        host.entities.projectiles.clear();
        let restarted = start(&mut host);
        guest.net_client = Some(
            NetClient::connect_tcp_with_key(&restarted, "Returning caster", Some(key)).unwrap(),
        );
        for _ in 0..120 {
            host.update_network();
            guest.update_network();
            if guest.guest_has_terrain() && guest.player.effective_max_mana() == 40 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(guest.player.effective_max_mana(), 40);
        assert_eq!(guest.player.mana, 33);
        for _ in 0..120 {
            host.update_network();
            guest.update_network();
        }
        assert!(guest.player.mana > 33);
    }

    #[test]
    fn tcp_enemy_effects_apply_damage_lock_movement_and_respect_equipment() {
        fn pump(
            host: &mut EngineState,
            guest: &mut EngineState,
            ready: impl Fn(&EngineState) -> bool,
        ) {
            for _ in 0..120 {
                host.update_network();
                guest.update_network();
                if ready(guest) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(4));
            }
            panic!(
                "Guest status did not reach the expected checkpoint: hp {}",
                guest.player.hp
            );
        }

        let directory = tempfile::tempdir().unwrap();
        let mut host = EngineState::new(50, 50);
        host.profiles = crate::frontend::ProfileStore::new(directory.path().join("host"));
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        host.world_header.game_mode = 1;
        host.world_header.world_id = 86;
        host.world_header.unique_id = [0x5a; 16];
        host.player.body.position = WorldPos::new(1100.0, 800.0);
        let start_host = |host: &mut EngineState| {
            let mut server = host.make_host();
            let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
            host.net_server = Some(server);
            address
        };
        let address = start_host(&mut host);
        let mut guest = EngineState::new(51, 50);
        guest.profiles = crate::frontend::ProfileStore::new(directory.path().join("guest"));
        let key =
            crate::multiplayer_persistence::join_key(&guest.profiles, None, &address).unwrap();
        guest.net_client = Some(guest.connect_as_guest(&address).unwrap());
        pump(&mut host, &mut guest, EngineState::guest_has_terrain);

        let attack = |host: &mut EngineState, id, kind| {
            let position = host.remote_players[&0].body.position;
            let mut projectile =
                Projectile::new(EntityId(id), ProjectileId(kind), position, Vec2::ZERO, 10);
            projectile.owner_id = EntityId(20_500);
            host.entities.projectiles.push(projectile);
        };
        attack(&mut host, 75_010, 55);
        pump(&mut host, &mut guest, |guest| {
            guest.player.hp == 90 && guest.player.has_debuff(Debuff::Poisoned)
        });
        pump(&mut host, &mut guest, |guest| guest.player.hp == 89);

        host.end_multiplayer();
        guest.end_multiplayer();
        let restarted = start_host(&mut host);
        guest.net_client = Some(
            NetClient::connect_tcp_with_key(&restarted, "Returning guest", Some(key)).unwrap(),
        );
        pump(&mut host, &mut guest, |guest| {
            guest.guest_has_terrain()
                && guest.player.hp == 89
                && guest.player.has_debuff(Debuff::Poisoned)
        });

        let bezoar = Item::new(ItemId(887), 1);
        host.entities.spawn_dropped_item(
            bezoar,
            WorldPos(guest.player.center() - Vec2::splat(8.0)),
            Vec2::ZERO,
        );
        host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        pump(&mut host, &mut guest, |guest| {
            guest.player.inventory.count_item(bezoar.id) == 1
        });
        assert!(guest.player.has_debuff(Debuff::Poisoned));
        let index = guest
            .player
            .inventory
            .slots
            .iter()
            .position(|&item| item == bezoar)
            .unwrap();
        let source = Vec2::new(
            26.0 + (index % 10) as f32 * 46.0,
            88.0 + (index / 10) as f32 * 46.0,
        );
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input = InputState::default();
        guest.player.inventory_open = true;
        for position in [source, Vec2::new(516.0, 226.0)] {
            input.cursor_screen_pos = position;
            input.mouse_left = true;
            guest.send_guest_action(&mut input, &camera);
            input.mouse_left = false;
            guest.send_guest_action(&mut input, &camera);
        }
        guest.player.inventory_open = false;
        pump(&mut host, &mut guest, |guest| {
            guest.player.inventory.accessories[0] == bezoar
                && !guest.player.has_debuff(Debuff::Poisoned)
        });
        attack(&mut host, 75_011, 719);
        pump(&mut host, &mut guest, |guest| guest.player.hp == 79);
        assert!(!guest.player.has_debuff(Debuff::Poisoned));

        attack(&mut host, 75_012, 961);
        pump(&mut host, &mut guest, |guest| {
            guest.player.hp == 69 && guest.player.has_debuff(Debuff::Frozen)
        });
        let anchor = guest.player.body.position;
        let movement = PlayerInput {
            move_axis: 1.0,
            jump: true,
            down: false,
        };
        guest.tick(1, &movement, &mut input, &camera);
        assert_eq!(guest.player.body.position, anchor);
        let reported = anchor.0 + Vec2::new(48.0, 0.0);
        let client = guest.net_client.as_mut().unwrap();
        client
            .send_player_sync(reported, Vec2::X, 69, 100, Direction::Right)
            .unwrap();
        client.send(NetPacket::BowRequest { aim: Vec2::X }).unwrap();
        for _ in 0..5 {
            host.update_network();
            guest.update_network();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(host.remote_players[&0].body.position, anchor);
        assert_eq!(host.remote_players[&0].body.velocity, Vec2::ZERO);
        assert!(host.entities.projectiles.iter().all(|p| !p.active));
        pump(&mut host, &mut guest, |guest| {
            !guest.player.has_debuff(Debuff::Frozen)
        });
        guest
            .net_client
            .as_mut()
            .unwrap()
            .send_player_sync(reported, Vec2::X, 69, 100, Direction::Right)
            .unwrap();
        for _ in 0..5 {
            host.update_network();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(host.remote_players[&0].body.position, WorldPos(reported));
    }

    #[test]
    fn tcp_guest_heals_and_keeps_damage_and_potion_cooldown_after_restart() {
        fn pump(
            host: &mut EngineState,
            guest: &mut EngineState,
            ready: impl Fn(&EngineState) -> bool,
        ) {
            for _ in 0..120 {
                host.update_network();
                guest.update_network();
                if ready(guest) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(4));
            }
            panic!(
                "Guest state did not reach the expected checkpoint: hp {}",
                guest.player.hp
            );
        }

        let directory = tempfile::tempdir().unwrap();
        let host_profiles = crate::frontend::ProfileStore::new(directory.path().join("host"));
        let mut host = EngineState::new(50, 50);
        host.profiles = host_profiles;
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        host.world_header.world_id = 85;
        host.world_header.unique_id = [0x59; 16];
        host.player.body.position = WorldPos::new(1100.0, 800.0);
        let start_host = |host: &mut EngineState| {
            let mut server = host.make_host();
            let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
            host.net_server = Some(server);
            address
        };
        let address = start_host(&mut host);
        let mut guest = EngineState::new(51, 50);
        guest.profiles = crate::frontend::ProfileStore::new(directory.path().join("guest"));
        let key =
            crate::multiplayer_persistence::join_key(&guest.profiles, None, &address).unwrap();
        guest.net_client = Some(guest.connect_as_guest(&address).unwrap());
        pump(&mut host, &mut guest, EngineState::guest_has_terrain);

        let lesser = ItemId(28);
        let greater = ItemId(188);
        let heart = ItemId(58);
        let at_guest = WorldPos(guest.player.center() - Vec2::splat(8.0));
        let drop_at_guest = |host: &mut EngineState, id, count| {
            host.entities
                .spawn_dropped_item(Item::new(id, count), at_guest, Vec2::ZERO);
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        };
        let spawn_contact = |host: &mut EngineState, position, id| {
            let mut enemy = Npc::new(EntityId(id), NpcId(1), position, Vec2::splat(20.0));
            enemy.damage = 60;
            host.entities.npcs.push(enemy);
        };
        spawn_contact(&mut host, guest.player.body.position, 70_020);
        drop_at_guest(&mut host, lesser, 2);
        drop_at_guest(&mut host, greater, 1);
        pump(&mut host, &mut guest, |guest| {
            guest.player.hp == 40 && guest.player.inventory.count_item(greater) == 1
        });
        host.entities.npcs.clear();

        drop_at_guest(&mut host, heart, 1);
        pump(&mut host, &mut guest, |guest| guest.player.hp == 60);
        assert!(host.entities.items.is_empty());
        assert_eq!(guest.player.inventory.count_item(heart), 0);

        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let use_heal = |guest: &mut EngineState| {
            let mut input = InputState {
                quick_heal_requested: true,
                ..Default::default()
            };
            guest.send_guest_action(&mut input, &camera);
            assert!(!input.quick_heal_requested);
        };
        use_heal(&mut guest);
        pump(&mut host, &mut guest, |guest| {
            guest.player.hp == 100 && guest.player.has_debuff(Debuff::PotionSickness)
        });
        assert_eq!(guest.player.inventory.count_item(lesser), 1);
        assert_eq!(guest.player.inventory.count_item(greater), 1);

        spawn_contact(&mut host, guest.player.body.position, 70_021);
        pump(&mut host, &mut guest, |guest| guest.player.hp == 40);
        host.entities.npcs.clear();
        host.end_multiplayer();
        guest.end_multiplayer();
        let restarted = start_host(&mut host);
        guest.net_client = Some(
            NetClient::connect_tcp_with_key(&restarted, "Returning guest", Some(key)).unwrap(),
        );
        pump(&mut host, &mut guest, |guest| {
            guest.guest_has_terrain()
                && guest.player.hp == 40
                && guest.player.has_debuff(Debuff::PotionSickness)
        });
        use_heal(&mut guest);
        for _ in 0..18 {
            host.update_network();
            guest.update_network();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert_eq!(guest.player.hp, 40);
        assert_eq!(guest.player.inventory.count_item(lesser), 1);
        assert_eq!(guest.player.inventory.count_item(greater), 1);

        let actor = host.remote_players.get_mut(&0).unwrap();
        actor.remove_debuff(Debuff::PotionSickness);
        actor.apply_debuff(Debuff::PotionSickness, 1);
        pump(&mut host, &mut guest, |guest| {
            !guest.player.has_debuff(Debuff::PotionSickness)
        });
        use_heal(&mut guest);
        pump(&mut host, &mut guest, |guest| {
            guest.player.hp == 100 && guest.player.inventory.count_item(greater) == 0
        });
        assert_eq!(guest.player.inventory.count_item(lesser), 1);
    }

    #[test]
    fn tcp_guest_inventory_returns_after_reconnect_and_host_restart() {
        let directory = tempfile::tempdir().unwrap();
        let host_profiles = directory.path().join("host");
        let guest_profiles = directory.path().join("guest");
        let make_host_state = |world_id| {
            let mut state = EngineState::new(50, 50);
            state.profiles = crate::frontend::ProfileStore::new(host_profiles.clone());
            state.world = Arc::new(WorldMap::new(256, 192));
            state.world_header.spawn_tile = TilePos::new(50, 50);
            state.world_header.surface_layer = 70.0;
            state.world_header.rock_layer = 100.0;
            state.world_header.world_id = world_id;
            state.world_header.unique_id = [0x41; 16];
            state
        };
        let start_host = |state: &mut EngineState| {
            let mut server = state.make_host();
            let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
            state.net_server = Some(server);
            address
        };
        let join = |host: &mut EngineState, guest: &mut EngineState| {
            for _ in 0..100 {
                host.update_network();
                guest.update_network();
                if guest.guest_has_terrain()
                    && guest
                        .net_client
                        .as_ref()
                        .is_some_and(NetClient::is_connected)
                {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            panic!("Guest did not finish joining: {:?}", guest.network_notice);
        };
        let mut host = make_host_state(71);
        let address = start_host(&mut host);
        let mut guest = EngineState::new(51, 50);
        guest.player.name = "Same Display Name".into();
        guest.profiles = crate::frontend::ProfileStore::new(guest_profiles.clone());
        let saved_local_wood = guest.player.inventory.count_item(ItemId::WOOD);
        let key =
            crate::multiplayer_persistence::join_key(&guest.profiles, None, &address).unwrap();
        guest.net_client = Some(guest.connect_as_guest(&address).unwrap());
        join(&mut host, &mut guest);

        let item_position = WorldPos(guest.player.center() - Vec2::splat(8.0));
        let helmet = Item::new(ItemId(231), 1);
        let vanity = Item::new(ItemId(89), 1);
        for item in [
            Item::new(ItemId::WOOD, 7),
            Item::new(multiplayer_combat::WOODEN_ARROW, 25),
            helmet,
            vanity,
        ] {
            host.entities
                .spawn_dropped_item(item, item_position, Vec2::ZERO);
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        }
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.count_item(vanity.id) == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 7);
        assert_eq!(
            guest
                .player
                .inventory
                .count_item(multiplayer_combat::WOODEN_ARROW),
            37
        );

        let pack_index = guest
            .player
            .inventory
            .slots
            .iter()
            .position(|&item| item == helmet)
            .unwrap();
        let source = Vec2::new(
            26.0 + (pack_index % 10) as f32 * 46.0,
            88.0 + (pack_index / 10) as f32 * 46.0,
        );
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        guest.player.inventory_open = true;
        let mut input = InputState::default();
        let mut click = |guest: &mut EngineState, pos| {
            input.cursor_screen_pos = pos;
            input.mouse_left = true;
            guest.send_guest_action(&mut input, &camera);
            input.mouse_left = false;
            guest.send_guest_action(&mut input, &camera);
        };
        click(&mut guest, source);
        assert_eq!(
            guest.player.inventory_selection,
            Some((InventorySlot::Pack(pack_index), helmet))
        );
        click(&mut guest, Vec2::new(517.0, 134.0)); // Wrong armor slot.
        click(&mut guest, source);
        click(&mut guest, Vec2::new(517.0, 88.0));
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.armor[0] == helmet {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(
            guest.player.inventory.armor,
            [helmet, Item::EMPTY, Item::EMPTY]
        );
        assert_eq!(guest.player.inventory.slots[pack_index], Item::EMPTY);

        // A stale view cannot unequip an item after its slot contents have changed.
        guest
            .net_client
            .as_mut()
            .unwrap()
            .send(NetPacket::InventoryMove(InventoryMove {
                from: InventorySlot::Armor(0).index(),
                to: InventorySlot::Pack(pack_index).index(),
                expected_from: Item::new(ItemId(730), 1),
                expected_to: Item::EMPTY,
            }))
            .unwrap();
        click(&mut guest, Vec2::new(576.0, 88.0));
        click(&mut guest, Vec2::new(576.0, 134.0));
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if !guest.player.inventory.ammo[1].is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.inventory.ammo[0], Item::EMPTY);
        assert_eq!(
            guest.player.inventory.ammo[1],
            Item::new(multiplayer_combat::WOODEN_ARROW, 37)
        );
        assert_eq!(guest.player.inventory.armor[0], helmet);
        guest.player.inventory_open = false;

        host.player.inventory.armor = [Item::new(ItemId(90), 1), Item::EMPTY, Item::EMPTY];
        host.player.inventory.vanity_armor = [Item::EMPTY; 3];
        let mut same_name = EngineState::new(52, 50);
        same_name.player.name = guest.player.name.clone();
        same_name.profiles =
            crate::frontend::ProfileStore::new(directory.path().join("other-guest"));
        same_name.net_client = Some(same_name.connect_as_guest(&address).unwrap());
        join(&mut host, &mut same_name);
        assert_eq!(same_name.player.inventory.count_item(ItemId::WOOD), 0);
        let worn = Some([helmet.id, ItemId::NONE, ItemId::NONE]);
        assert_eq!(host.remote_players[&0].remote_armor, worn);
        assert_eq!(same_name.remote_players[&0].remote_armor, worn);
        assert_eq!(
            same_name.remote_players[&HOST_PLAYER_ID].remote_armor,
            Some([ItemId(90), ItemId::NONE, ItemId::NONE])
        );
        assert_eq!(same_name.player.inventory.armor[0], Item::EMPTY);

        let vanity_index = guest
            .player
            .inventory
            .slots
            .iter()
            .position(|&item| item == vanity)
            .unwrap();
        let vanity_source = Vec2::new(
            26.0 + (vanity_index % 10) as f32 * 46.0,
            88.0 + (vanity_index / 10) as f32 * 46.0,
        );
        let vanity_slot = Vec2::new(641.0, 89.0);
        guest.player.inventory_open = true;
        let costume = Some([vanity.id, ItemId::NONE, ItemId::NONE]);
        for (from, to, expected) in [
            (vanity_source, vanity_slot, costume),
            (vanity_slot, vanity_source, worn),
        ] {
            click(&mut guest, from);
            click(&mut guest, to);
            for _ in 0..100 {
                host.update_network();
                guest.update_network();
                same_name.update_network();
                if same_name.remote_players[&0].remote_armor == expected {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert_eq!(host.remote_players[&0].remote_armor, expected);
            assert_eq!(same_name.remote_players[&0].remote_armor, expected);
            assert_eq!(guest.player.inventory.armor[0], helmet);
        }
        guest.player.inventory_open = false;
        same_name.end_multiplayer();

        let mut duplicate =
            NetClient::connect_tcp_with_key(&address, "Other Name", Some(key)).unwrap();
        let mut rejected = false;
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            rejected = match duplicate.tick() {
                Ok(events) => events.iter().any(|event| matches!(
                    event, ClientEvent::Disconnected { reason } if reason.contains("inventory is open")
                )),
                Err(_) => !duplicate.is_connected(),
            };
            if rejected {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(rejected);
        assert!(guest.net_client.as_ref().unwrap().is_connected());

        guest.end_multiplayer();
        assert_eq!(
            guest.player.inventory.count_item(ItemId::WOOD),
            saved_local_wood
        );
        for _ in 0..100 {
            host.update_network();
            if host.remote_players.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(host.remote_players.is_empty());
        guest.net_client = Some(guest.connect_as_guest(&address).unwrap());
        join(&mut host, &mut guest);
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 7);
        assert_eq!(
            guest
                .player
                .inventory
                .count_item(multiplayer_combat::WOODEN_ARROW),
            37
        );

        let item_position = WorldPos(guest.player.center() - Vec2::splat(8.0));
        host.entities
            .spawn_dropped_item(Item::new(ItemId::WOOD, 1), item_position, Vec2::ZERO);
        host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.count_item(ItemId::WOOD) == 8 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 8);

        host.end_multiplayer();
        guest.end_multiplayer();
        drop(host);

        let mut restarted = make_host_state(71);
        restarted.world_header.game_mode = 2;
        let restarted_address = start_host(&mut restarted);
        guest.net_client = Some(
            NetClient::connect_tcp_with_key(&restarted_address, "Renamed", Some(key)).unwrap(),
        );
        join(&mut restarted, &mut guest);
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 8);
        assert_eq!(guest.player.inventory.armor[0], helmet);
        assert_eq!(guest.player.inventory.ammo[1].stack, 37);
        assert_eq!(
            guest
                .player
                .inventory
                .count_item(multiplayer_combat::WOODEN_ARROW),
            37
        );
        let mut contact = Npc::new(
            EntityId(70_003),
            NpcId(1),
            guest.player.body.position,
            Vec2::splat(20.0),
        );
        contact.damage = 20;
        restarted.entities.npcs.push(contact);
        for _ in 0..100 {
            restarted.update_network();
            guest.update_network();
            if guest.player.hp < 100 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // Eight points of defense absorb eight damage on Master.
        assert_eq!(guest.player.hp, 88);
        guest.end_multiplayer();
        restarted.end_multiplayer();

        let mut other_world = make_host_state(72);
        let other_address = start_host(&mut other_world);
        guest.net_client =
            Some(NetClient::connect_tcp_with_key(&other_address, "Renamed", Some(key)).unwrap());
        join(&mut other_world, &mut guest);
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 0);
        assert_eq!(
            guest
                .player
                .inventory
                .count_item(multiplayer_combat::WOODEN_ARROW),
            12
        );
    }

    #[test]
    fn tcp_guest_mines_smelted_ore_upgrades_tools_and_crafts_staff() {
        fn pump(host: &mut EngineState, guest: &mut EngineState, ticks: usize) {
            for _ in 0..ticks {
                host.update_network();
                guest.update_network();
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }

        fn craft(host: &mut EngineState, guest: &mut EngineState, item: ItemId, times: usize) {
            let recipe_id = guest
                .crafting_registry
                .recipes
                .iter()
                .position(|recipe| recipe.result.id == item)
                .unwrap() as u16;
            for _ in 0..times {
                guest
                    .net_client
                    .as_mut()
                    .unwrap()
                    .send(NetPacket::CraftRequest { recipe_id })
                    .unwrap();
                pump(host, guest, 9);
            }
        }

        fn use_item(
            host: &mut EngineState,
            guest: &mut EngineState,
            id: ItemId,
            target: TilePos,
            placing: bool,
            attempts: usize,
        ) {
            let slot = guest
                .player
                .inventory
                .slots
                .iter()
                .position(|item| item.id == id)
                .unwrap_or_else(|| panic!("Guest does not have item {id:?}"));
            let slot = if slot < 10 {
                slot
            } else {
                let inventory = &guest.player.inventory;
                guest
                    .net_client
                    .as_mut()
                    .unwrap()
                    .send(NetPacket::InventoryMove(InventoryMove {
                        from: slot as u8,
                        to: 1,
                        expected_from: inventory.slots[slot],
                        expected_to: inventory.slots[1],
                    }))
                    .unwrap();
                pump(host, guest, 9);
                assert_eq!(guest.player.inventory.slots[1].id, id);
                1
            };
            guest.player.inventory.select_slot(slot);
            let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
            camera.position = guest.player.body.position;
            for _ in 0..attempts {
                let mut input = InputState {
                    mouse_left: !placing,
                    mouse_right: placing,
                    cursor_screen_pos: camera.world_to_screen(target.to_world_top_left())
                        + Vec2::splat(8.0),
                    ..Default::default()
                };
                guest.send_guest_action(&mut input, &camera);
                pump(host, guest, 9);
            }
        }

        let mut host = EngineState::new(50, 50);
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        let put_tile = |pos, kind| {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.set_type(kind);
            host.world.set_tile(pos, tile);
        };
        for x in 44..62 {
            put_tile(TilePos::new(x, 50), TileId::STONE);
        }
        let (lead, tungsten, gold, ruby) = (
            TilePos::new(48, 46),
            TilePos::new(49, 46),
            TilePos::new(51, 46),
            TilePos::new(52, 46),
        );
        for (pos, kind) in [(lead, 167), (tungsten, 168), (gold, 8), (ruby, 64)] {
            put_tile(pos, TileId(kind));
        }

        let mut guest = EngineState::new(50, 50);
        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        guest.net_client = Some(NetClient::connect_tcp(&address, "Miner").unwrap());
        for _ in 0..100 {
            pump(&mut host, &mut guest, 1);
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
        }
        assert!(guest.guest_has_terrain());

        let near_guest = WorldPos(guest.player.center() - Vec2::splat(8.0));
        for (item, stack) in [
            (9, 21),
            (3, 20),
            (23, 1),
            (700, 50),
            (701, 47),
            (13, 39),
            (178, 7),
        ] {
            host.entities.spawn_dropped_item(
                Item::new(ItemId(item), stack),
                near_guest,
                Vec2::ZERO,
            );
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
            pump(&mut host, &mut guest, 9);
        }
        let copper = ItemId::COPPER_PICKAXE;
        use_item(&mut host, &mut guest, copper, gold, false, 6);
        assert!(host.world.get_tile(gold).unwrap().is_active());
        use_item(&mut host, &mut guest, copper, lead, false, 5);
        use_item(&mut host, &mut guest, copper, ruby, false, 3);
        assert_eq!(guest.player.inventory.count_item(ItemId(700)), 51);
        assert_eq!(guest.player.inventory.count_item(ItemId(178)), 8);

        craft(&mut host, &mut guest, ItemId(36), 1);
        let bench = TilePos::new(52, 49);
        use_item(&mut host, &mut guest, ItemId(36), bench, true, 1);
        craft(&mut host, &mut guest, ItemId::TORCH, 1);
        craft(&mut host, &mut guest, ItemId(33), 1);
        let furnace = TilePos::new(46, 48);
        use_item(&mut host, &mut guest, ItemId(33), furnace, true, 1);
        for dx in 0..3 {
            for dy in 0..2 {
                let pos = TilePos::new(furnace.x + dx, furnace.y + dy);
                let tile = guest.world.get_tile(pos).unwrap();
                assert!(tile.is_active() && tile.tile_id == 17);
            }
        }
        craft(&mut host, &mut guest, ItemId(704), 17);
        assert_eq!(guest.player.inventory.count_item(ItemId(704)), 17);
        craft(&mut host, &mut guest, ItemId::IRON_ANVIL, 1);
        use_item(
            &mut host,
            &mut guest,
            ItemId::IRON_ANVIL,
            TilePos::new(49, 49),
            true,
            1,
        );
        craft(&mut host, &mut guest, ItemId::IRON_PICKAXE, 1);
        use_item(
            &mut host,
            &mut guest,
            ItemId::IRON_PICKAXE,
            tungsten,
            false,
            5,
        );
        assert_eq!(guest.player.inventory.count_item(ItemId(701)), 48);
        craft(&mut host, &mut guest, ItemId(705), 12);
        craft(&mut host, &mut guest, ItemId::SILVER_PICKAXE, 1);
        use_item(
            &mut host,
            &mut guest,
            ItemId::SILVER_PICKAXE,
            gold,
            false,
            5,
        );
        assert_eq!(guest.player.inventory.count_item(ItemId(13)), 40);
        craft(&mut host, &mut guest, ItemId(19), 10);
        craft(&mut host, &mut guest, ItemId::RUBY_STAFF, 1);
        assert_eq!(guest.player.inventory.count_item(ItemId::RUBY_STAFF), 1);
        assert_eq!(guest.player.inventory.count_item(ItemId(19)), 0);
        assert_eq!(guest.player.inventory.count_item(ItemId(178)), 0);

        use_item(
            &mut host,
            &mut guest,
            ItemId::RUBY_STAFF,
            TilePos::new(55, 46),
            false,
            1,
        );
        assert!(guest.player.mana < 20);
        use_item(
            &mut host,
            &mut guest,
            copper,
            TilePos::new(46, 50),
            false,
            5,
        );
        assert!(!host.world.get_tile(furnace).unwrap().is_active());
        assert_eq!(
            host.entities
                .items
                .iter()
                .filter(|drop| drop.item.id == ItemId(33))
                .count(),
            1
        );
    }

    #[test]
    fn tcp_guest_crafts_and_places_workbench_then_replenishes_arrows() {
        let mut host = EngineState::new(50, 50);
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(TileId::STONE);
        for x in 44..62 {
            host.world.set_tile(TilePos::new(x, 50), floor);
        }
        let mut guest = EngineState::new(52, 50);
        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        guest.net_client = Some(NetClient::connect_tcp(&address, "Crafter").unwrap());
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(guest.guest_has_terrain());
        assert!(host.remote_players.contains_key(&0));

        let near_guest = WorldPos(guest.player.center() - Vec2::splat(8.0));
        for item in [
            Item::new(ItemId::WOOD, 11),
            Item::new(ItemId::STONE_BLOCK, 1),
        ] {
            host.entities
                .spawn_dropped_item(item, near_guest, Vec2::ZERO);
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        }
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.count_item(ItemId::WOOD) == 11 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 11);
        assert_eq!(guest.player.inventory.count_item(ItemId::STONE_BLOCK), 1);

        let arrows = multiplayer_combat::WOODEN_ARROW;
        let recipe_id = host
            .crafting_registry
            .recipes
            .iter()
            .position(|recipe| recipe.result.id == arrows)
            .unwrap() as u16;
        guest
            .net_client
            .as_mut()
            .unwrap()
            .send(NetPacket::CraftRequest { recipe_id })
            .unwrap();
        for _ in 0..12 {
            host.update_network();
            guest.update_network();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let starting_arrows = guest.player.inventory.count_item(arrows);
        assert_eq!(starting_arrows, 12);
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 11);
        assert!(!guest
            .session_crafting_view(0)
            .rows
            .iter()
            .any(|row| row.item == arrows));

        let click_row = |state: &EngineState, item| {
            let row = state
                .session_crafting_view(0)
                .rows
                .iter()
                .position(|row| row.item == item)
                .unwrap();
            let [x, y, _, _] = terraria_core::crafting_ui::row_rect(row);
            InputState {
                mouse_left: true,
                show_crafting: true,
                cursor_screen_pos: Vec2::new(x + 10.0, y + 10.0),
                ..Default::default()
            }
        };
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = guest.player.body.position;
        let idle = PlayerInput::default();
        let bench = ItemId(36);
        guest.tick(1, &idle, &mut click_row(&guest, bench), &camera);
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.count_item(bench) == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.inventory.count_item(bench), 1);
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 1);

        let bench_slot = guest.player.inventory.slots[..10]
            .iter()
            .position(|slot| slot.id == bench)
            .unwrap();
        guest.player.inventory.select_slot(bench_slot);
        let left = TilePos::new(54, 49);
        let right = TilePos::new(55, 49);
        let mut place = InputState {
            mouse_right: true,
            cursor_screen_pos: camera.world_to_screen(left.to_world_top_left()) + Vec2::splat(8.0),
            ..Default::default()
        };
        for tick in 2..100 {
            host.update_network();
            guest.tick(tick, &idle, &mut place, &camera);
            if guest
                .world
                .get_tile(right)
                .is_some_and(|tile| tile.tile_type() == TileId::WORK_BENCH)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        for position in [left, right] {
            assert_eq!(
                host.world.get_tile(position).unwrap().tile_type(),
                TileId::WORK_BENCH
            );
            assert_eq!(
                guest.world.get_tile(position),
                host.world.get_tile(position)
            );
        }
        assert_eq!(guest.player.inventory.count_item(bench), 0);

        for _ in 0..8 {
            host.update_network();
            guest.update_network();
        }
        guest.tick(100, &idle, &mut click_row(&guest, arrows), &camera);
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.inventory.count_item(arrows) > starting_arrows {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(
            guest.player.inventory.count_item(arrows),
            starting_arrows + 25
        );
        assert_eq!(guest.player.inventory.count_item(ItemId::WOOD), 0);
        assert_eq!(guest.player.inventory.count_item(ItemId::STONE_BLOCK), 0);
    }

    #[test]
    fn tcp_hostile_projectile_targets_nearby_guest_then_host_after_disconnect() {
        let mut host = EngineState::new(50, 50);
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId::STONE);
        for x in 28..58 {
            host.world.set_tile(TilePos::new(x, 50), stone);
        }
        host.player.body.position = WorldPos::new(510.0, 758.0);
        host.player.inventory = terraria_items::prelude::Inventory::new();

        let mut guest = EngineState::new(52, 50);
        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        guest.net_client = Some(NetClient::connect_tcp(&address, "Guest").unwrap());
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(guest.guest_has_terrain());
        assert!(host.remote_players.contains_key(&0));

        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input = InputState::default();
        let idle = PlayerInput::default();
        let hornet_id = EntityId(75_000);
        let guest_center = guest.player.center();
        let mut winding_up = Projectile::new(
            EntityId(75_001),
            ProjectileId(961),
            WorldPos(guest_center),
            Vec2::ZERO,
            26,
        );
        winding_up.owner_id = hornet_id;
        winding_up.set_deer_ice_spike(guest_center, 3);
        host.entities.projectiles.push(winding_up);
        for _ in 0..6 {
            host.update_network();
            guest.update_network();
        }
        assert_eq!(guest.player.hp, 100);
        assert!(guest.network_notice.is_none());
        assert!(guest.entities.projectiles.is_empty());
        assert!(host.entities.projectiles.pop().unwrap().active);

        let origin = WorldPos::new(711.0, 728.0);
        let ready_hornet = || {
            let mut hornet = Npc::new_hornet(hornet_id, origin);
            hornet.ai_state[0] = 139.0;
            hornet
        };
        let hornet_hp = ready_hornet().hp;
        host.entities.npcs.push(ready_hornet());

        let mut saw_guest_bound_shot = false;
        for tick in 1..45 {
            host.tick(tick, &idle, &mut input, &camera);
            guest.update_network();
            saw_guest_bound_shot |= guest
                .entities
                .projectiles
                .iter()
                .any(|p| p.proj_type.0 == 55 && p.body.velocity.x > 0.0);
            if guest.player.hp < 100 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(saw_guest_bound_shot);
        assert_eq!(guest.player.hp, 78);
        assert_eq!(host.remote_players[&0].hp, 78);
        assert_eq!(host.player.hp, 100);
        assert_eq!(
            host.entities
                .npcs
                .iter()
                .find(|npc| npc.id == hornet_id)
                .unwrap()
                .hp,
            hornet_hp
        );

        guest.end_multiplayer();
        for _ in 0..100 {
            host.update_network();
            if host.remote_players.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(host.remote_players.is_empty());
        host.entities.npcs.retain(|npc| npc.id != hornet_id);
        host.entities.npcs.push(ready_hornet());
        host.entities.projectiles.clear();
        host.tick(45, &idle, &mut input, &camera);
        assert!(host
            .entities
            .projectiles
            .iter()
            .any(|p| { p.active && p.owner_id == hornet_id && p.body.velocity.x < 0.0 }));
        for tick in 46..85 {
            host.tick(tick, &idle, &mut input, &camera);
        }
        assert_eq!(host.player.hp, 78);
    }

    #[test]
    fn tcp_guest_bow_uses_host_ammo_and_collisions() {
        let mut host = EngineState::new(50, 50);
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId::STONE);
        for x in 44..72 {
            host.world.set_tile(TilePos::new(x, 50), stone);
        }
        for y in 44..50 {
            host.world.set_tile(TilePos::new(60, y), stone);
        }
        host.player.body.position = WorldPos::new(720.0, 758.0);

        let mut shooter = EngineState::new(52, 50);
        let mut observer = EngineState::new(53, 50);
        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        shooter.net_client = Some(NetClient::connect_tcp(&address, "Shooter").unwrap());
        observer.net_client = Some(NetClient::connect_tcp(&address, "Observer").unwrap());
        for _ in 0..100 {
            host.update_network();
            shooter.update_network();
            observer.update_network();
            if shooter.guest_has_terrain()
                && observer.guest_has_terrain()
                && host.remote_players.len() == 2
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(shooter.guest_has_terrain());
        assert!(observer.guest_has_terrain());
        assert_eq!(host.remote_players.len(), 2);

        let size = Vec2::new(24.0, 30.0);
        let open_id = EntityId(60_000);
        let protected_id = EntityId(60_001);
        let front = WorldPos::new(868.0, 768.0);
        let behind_wall = WorldPos::new(980.0, 768.0);
        host.entities.npcs.extend([
            Npc::new(open_id, NpcId(1), front, size),
            Npc::new(protected_id, NpcId(1), behind_wall, size),
        ]);
        let visible_hp = |state: &EngineState, id| {
            state
                .entities
                .npcs
                .iter()
                .find(|npc| npc.id == id)
                .map(|npc| npc.hp)
        };
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = shooter.player.body.position;
        shooter.player.inventory.select_slot(6);
        let ammo = multiplayer_combat::WOODEN_ARROW;
        let starting_ammo = shooter.player.inventory.count_item(ammo);
        assert!(starting_ammo > 2);
        let mut bow_input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera
                .world_to_screen(WorldPos::new(front.x(), shooter.player.center().y)),
            ..Default::default()
        };
        let idle = PlayerInput::default();
        let mut host_input = InputState::default();
        shooter
            .net_client
            .as_mut()
            .unwrap()
            .send(NetPacket::BowRequest { aim: Vec2::ZERO })
            .unwrap();
        shooter.tick(1, &idle, &mut bow_input, &camera);
        shooter
            .net_client
            .as_mut()
            .unwrap()
            .send(NetPacket::BowRequest { aim: Vec2::X })
            .unwrap();

        let mut shooter_saw_arrow = false;
        let mut observer_saw_arrow = false;
        for tick in 2..48 {
            host.tick(tick, &idle, &mut host_input, &camera);
            shooter.update_network();
            observer.update_network();
            shooter_saw_arrow |= !shooter.entities.projectiles.is_empty();
            observer_saw_arrow |= !observer.entities.projectiles.is_empty();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(shooter_saw_arrow && observer_saw_arrow);
        assert_eq!(shooter.player.inventory.count_item(ammo), starting_ammo - 1);
        assert_eq!(observer.player.inventory.count_item(ammo), starting_ammo);
        assert_eq!(visible_hp(&host, open_id), Some(12));
        assert_eq!(visible_hp(&observer, open_id), Some(12));
        assert!(host.entities.projectiles.is_empty());
        assert!(observer.entities.projectiles.is_empty());

        host.entities.npcs.retain(|npc| npc.id != open_id);
        bow_input.mine_cooldown = 0;
        shooter.tick(48, &idle, &mut bow_input, &camera);
        for tick in 49..91 {
            host.tick(tick, &idle, &mut host_input, &camera);
            shooter.update_network();
            observer.update_network();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(shooter.player.inventory.count_item(ammo), starting_ammo - 2);
        assert_eq!(visible_hp(&host, protected_id), Some(20));
        assert!(host.entities.projectiles.is_empty());
        assert!(observer.entities.projectiles.is_empty());
    }

    #[test]
    fn tcp_guest_melee_pickup_and_contact_use_host_state() {
        let mut host = EngineState::new(50, 50);
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(TileId::STONE);
        for x in 45..66 {
            host.world.set_tile(TilePos::new(x, 50), floor);
        }

        let mut guest = EngineState::new(52, 50);
        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());

        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(guest.guest_has_terrain());
        assert!(host.remote_players.contains_key(&0));

        let enemy_id = EntityId(70_000);
        let friendly_id = EntityId(70_001);
        let target = WorldPos(guest.player.body.position.0 + Vec2::new(30.0, 6.0));
        let mut enemy = Npc::new(enemy_id, NpcId(1), target, Vec2::splat(20.0));
        enemy.hp = 8;
        enemy.defense = 0;
        let mut friendly = Npc::new(friendly_id, NpcId(22), target, Vec2::splat(20.0));
        friendly.friendly = true;
        let friendly_hp = friendly.hp;
        host.entities.npcs.extend([enemy, friendly]);
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.entities.npcs.len() == 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.entities.npcs.len(), 2);
        assert_eq!(guest.entities.npcs[0].id, enemy_id);
        assert_eq!(guest.entities.npcs[0].hp, 8);
        assert_eq!(guest.entities.npcs[0].body.position, target);
        assert_eq!(guest.entities.npcs[1].id, friendly_id);
        assert!(guest.entities.npcs[1].friendly);

        camera.position = guest.player.body.position;
        guest.player.inventory.select_slot(5);
        assert_eq!(
            guest.player.inventory.active_item().id,
            multiplayer_combat::STARTER_SWORD
        );
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera.world_to_screen(target),
            ..Default::default()
        };
        guest.tick(1, &PlayerInput::default(), &mut input, &camera);
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.entities.npcs.len() == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(host.entities.npcs[0].hp, 0);
        assert_eq!(host.entities.npcs[1].hp, friendly_hp);
        assert_eq!(guest.entities.npcs.len(), 1);
        assert_eq!(guest.entities.npcs[0].id, friendly_id);

        host.player.body.position = WorldPos::new(1_000.0, 758.0);
        let mut host_input = InputState::default();
        let mut guest_input = InputState::default();
        let gel = ItemId(23);
        for tick in 2..20 {
            host.tick(tick, &PlayerInput::default(), &mut host_input, &camera);
            guest.update_network();
            if guest.entities.items.iter().any(|drop| drop.item.id == gel) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let observed_drop = guest
            .entities
            .items
            .iter()
            .find(|drop| drop.item.id == gel)
            .unwrap();
        let gel_stack = observed_drop.item.stack;
        let drop_id = observed_drop.id;
        assert!(host.entities.items.iter().any(|drop| drop.id == drop_id));
        assert_eq!(guest.player.inventory.count_item(gel), 0);

        for tick in 20..140 {
            host.tick(tick, &PlayerInput::default(), &mut host_input, &camera);
            guest.tick(tick, &PlayerInput::default(), &mut guest_input, &camera);
            if guest.player.inventory.count_item(gel) > 0
                && !guest.entities.items.iter().any(|drop| drop.id == drop_id)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.inventory.count_item(gel), gel_stack);
        assert_eq!(host.player.inventory.count_item(gel), 0);
        assert!(!host.entities.items.iter().any(|drop| drop.id == drop_id));
        assert!(!guest.entities.items.iter().any(|drop| drop.id == drop_id));
        assert_eq!(
            guest.player.inventory.active_item().id,
            multiplayer_combat::STARTER_SWORD
        );

        let mut contact = Npc::new(
            EntityId(70_002),
            NpcId(1),
            guest.player.body.position,
            Vec2::splat(20.0),
        );
        contact.damage = 120;
        host.entities.npcs.push(contact);
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.player.hp == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.player.hp, 0);
        assert_eq!(host.remote_players[&0].hp, 0);
        assert_eq!(host.net_server.as_ref().unwrap().player(0).unwrap().hp, 0);
        host.entities.npcs.pop();

        let reported_velocity = Vec2::new(3.0, 0.0);
        guest
            .net_client
            .as_mut()
            .unwrap()
            .send_player_sync(
                guest.player.body.position.0,
                reported_velocity,
                100,
                200,
                Direction::Left,
            )
            .unwrap();
        for _ in 0..100 {
            host.update_network();
            if host.remote_players[&0].body.velocity == reported_velocity {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(host.remote_players[&0].body.velocity, reported_velocity);
        assert_eq!(host.remote_players[&0].hp, 0);
        assert_eq!(host.remote_players[&0].max_hp, 100);

        for _ in 0..200 {
            host.update_network();
            guest.update_network();
            if guest.player.hp == 100 {
                break;
            }
        }
        assert_eq!(guest.player.hp, 100);
        assert_eq!(guest.player.body.position, guest.spawn_pos);
        assert_eq!(host.net_server.as_ref().unwrap().player(0).unwrap().hp, 100);
        guest.end_multiplayer();
        assert_eq!(guest.player.inventory.count_item(gel), 0);
    }

    #[test]
    fn tcp_peers_share_terrain_and_movement_without_guest_save_writes() {
        let mut host = EngineState::new(50, 50);
        let mut guest = EngineState::new(52, 50);
        host.world = Arc::new(WorldMap::new(256, 192));
        host.world_header.spawn_tile = TilePos::new(50, 50);
        host.world_header.surface_layer = 70.0;
        host.world_header.rock_layer = 100.0;
        let mut floor = Tile::EMPTY;
        floor.set_active(true);
        floor.set_type(TileId::STONE);
        for x in 45..66 {
            host.world.set_tile(TilePos::new(x, 50), floor);
        }
        host.player.name = "Aster".into();
        guest.player.name = "Juniper".into();
        let dir = tempfile::tempdir().unwrap();
        guest.profiles = crate::frontend::ProfileStore::new(dir.path().join("profiles"));
        let save_path = dir.path().join("owned.wld");
        std::fs::write(&save_path, b"Existing local world").unwrap();
        guest.save_world_path = save_path.to_string_lossy().into_owned();
        let edited_tile = TilePos::new(58, 40);
        let guest_original = guest.world.get_tile(edited_tile).unwrap();
        assert!(!guest_original.is_active());
        let original_world = Arc::clone(&guest.world);
        guest.minimap.reveal(edited_tile.x, edited_tile.y);
        let original_position = guest.player.body.position;
        let original_item = guest.player.inventory.slots[0];

        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());

        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input = InputState::default();
        host.update_network();
        guest.tick(1, &PlayerInput::default(), &mut input, &camera);
        assert!(!guest.guest_has_terrain());
        for tick in 1..100 {
            host.update_network();
            guest.tick(tick, &PlayerInput::default(), &mut input, &camera);
            if host
                .remote_players
                .get(&0)
                .is_some_and(|peer| peer.name == "Juniper")
                && guest.remote_players.contains_key(&HOST_PLAYER_ID)
                && guest.guest_has_terrain()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(host.remote_players[&0].name, "Juniper");
        assert_eq!(guest.remote_players[&HOST_PLAYER_ID].name, "Aster");
        assert_eq!(
            (guest.world.width_tiles, guest.world.height_tiles),
            (256, 192)
        );
        assert!(guest.world.chunks.len() <= 25);
        assert!(!Arc::ptr_eq(&guest.world, &original_world));
        assert_eq!(
            guest.remote_players[&HOST_PLAYER_ID].body.position,
            host.player.body.position
        );

        // The center chunk already reached the guest. An ordinary host edit must
        // advance its revision and replace the tile on that same connection.
        assert!(TileInteractionManager::place_tile(
            &host.world,
            edited_tile,
            TileId::STONE
        ));
        let placed_tile = host.world.get_tile(edited_tile).unwrap();
        assert!(placed_tile.is_active());
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.world.get_tile(edited_tile) == Some(placed_tile) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.world.get_tile(edited_tile), Some(placed_tile));

        let mine = TilePos::new(53, 50);
        let place = TilePos::new(54, 49);
        let mut build_camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        build_camera.position = guest.player.body.position;
        let stone_request = NetPacket::BuildRequest {
            x: place.x,
            y: place.y,
            item_id: ItemId::STONE_BLOCK.0 as u16,
        };
        guest
            .net_client
            .as_mut()
            .unwrap()
            .send(stone_request)
            .unwrap();
        for _ in 0..10 {
            host.update_network();
            guest.update_network();
        }
        assert!(!host.world.get_tile(place).unwrap().is_active());

        let mut build_input = InputState {
            mouse_left: true,
            cursor_screen_pos: build_camera.world_to_screen(mine.to_world_top_left())
                + Vec2::splat(8.0),
            ..Default::default()
        };
        assert_eq!(
            guest.player.inventory.active_item().id,
            ItemId::COPPER_PICKAXE
        );
        for tick in 100..230 {
            guest.tick(
                tick,
                &PlayerInput::default(),
                &mut build_input,
                &build_camera,
            );
            host.update_network();
            if guest.player.inventory.count_item(ItemId::STONE_BLOCK) == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!host.world.get_tile(mine).unwrap().is_active());
        assert_eq!(guest.player.inventory.count_item(ItemId::STONE_BLOCK), 1);

        guest.player.inventory.select_slot(3);
        build_input.mouse_left = false;
        build_input.mouse_right = true;
        build_input.cursor_screen_pos =
            build_camera.world_to_screen(place.to_world_top_left()) + Vec2::splat(8.0);
        for tick in 230..360 {
            guest.tick(
                tick,
                &PlayerInput::default(),
                &mut build_input,
                &build_camera,
            );
            host.update_network();
            if guest.player.inventory.count_item(ItemId::STONE_BLOCK) == 0
                && guest
                    .world
                    .get_tile(place)
                    .is_some_and(|tile| tile.is_active())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(host.world.get_tile(place).unwrap().is_active());
        assert_eq!(guest.world.get_tile(place), host.world.get_tile(place));
        assert_eq!(guest.player.inventory.count_item(ItemId::STONE_BLOCK), 0);

        host.player.body.position = WorldPos::new(820.0, 742.0);
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.remote_players[&HOST_PLAYER_ID].body.position == host.player.body.position {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(
            guest.remote_players[&HOST_PLAYER_ID].body.position,
            host.player.body.position
        );
        assert!(guest.save_progress().is_err());

        let mut menu = MenuState {
            multiplayer_guest: true,
            in_game: true,
            ..Default::default()
        };
        menu.navigate_to(MenuScreen::PauseMenu);
        menu.selected_idx = 2;
        assert_eq!(menu.visible_items().1[2], "Disconnect");
        let action = menu.activate_selected();
        let mut visible = true;
        assert!(!apply_menu_action(
            &mut guest,
            &mut menu,
            &mut visible,
            action
        ));
        assert_eq!(menu.screen, MenuScreen::MainMenu);
        assert!(guest.remote_players.is_empty());
        assert_eq!(guest.world.get_tile(edited_tile), Some(guest_original));
        assert!(Arc::ptr_eq(&guest.world, &original_world));
        assert!(guest.minimap.explored(edited_tile.x, edited_tile.y));
        assert_eq!(guest.player.body.position, original_position);
        assert_eq!(guest.player.inventory.slots[0], original_item);
        assert!(!guest.profiles.root.exists());
        assert_eq!(std::fs::read(save_path).unwrap(), b"Existing local world");

        for _ in 0..100 {
            host.update_network();
            if host.remote_players.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(host.remote_players.is_empty());

        // A later connection gets the current terrain without replaying an edit journal.
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.world.get_tile(edited_tile) == Some(placed_tile) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(guest.world.get_tile(edited_tile), Some(placed_tile));
        guest.end_multiplayer();
        assert_eq!(guest.world.get_tile(edited_tile), Some(guest_original));

        let mut invalid = host.net_server.as_ref().unwrap().world_header().clone();
        if let NetPacket::WorldDataHeader { max_tiles_x, .. } = &mut invalid {
            *max_tiles_x = i32::MAX;
        }
        host.net_server.as_mut().unwrap().set_world_header(invalid);
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());
        for _ in 0..100 {
            host.update_network();
            guest.update_network();
            if guest.network_notice.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(guest.network_notice.as_deref().unwrap().contains("invalid"));
        assert!(guest.guest_scene.is_none());
        assert!(Arc::ptr_eq(&guest.world, &original_world));
        assert!(guest.remote_players.is_empty());
    }

    #[test]
    fn make_host_with_password_enforces_password_on_tcp_join() {
        let mut host = EngineState::with_world(20, 20, WorldMap::new(64, 64));
        host.world_header.spawn_tile = TilePos::new(20, 20);
        host.world_header.surface_layer = 24.0;
        host.world_header.rock_layer = 42.0;

        assert!(!host.make_host().requires_password());
        let mut server = host.make_host_with_password(Some("horizon-secret".into()));
        assert!(server.requires_password());
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);

        let mut wrong = EngineState::with_world(20, 20, WorldMap::new(64, 64));
        wrong.net_client =
            Some(NetClient::connect_tcp_with_password(&address, "Intruder", "wrong-pass").unwrap());
        for _ in 0..80 {
            host.update_network();
            wrong.update_network();
            if wrong.network_notice.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(wrong
            .network_notice
            .as_deref()
            .is_some_and(|msg| msg.contains("password")));
        assert!(host.remote_players.is_empty());

        let mut allowed = EngineState::with_world(20, 20, WorldMap::new(64, 64));
        allowed.net_client =
            Some(NetClient::connect_tcp_with_password(&address, "Ally", "horizon-secret").unwrap());
        for _ in 0..120 {
            host.update_network();
            allowed.update_network();
            if allowed.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(allowed.guest_has_terrain());
        assert!(host.remote_players.contains_key(&0));
        assert!(allowed.network_notice.is_none());
    }
}
