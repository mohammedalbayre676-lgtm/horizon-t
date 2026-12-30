//! Small scratch world for exercising wiring through the normal game loop.

use super::*;
use terraria_net::NetClient;
use terraria_world::wiring::{
    place_actuator, place_inlet_pump, place_outlet_pump, place_pressure_plate, place_switch,
    place_wire, remove_actuator, remove_wire, WireColor,
};

const FLOOR_Y: i32 = 36;
const SWITCH_POS: TilePos = TilePos::new(20, 34);
const PLATE_POS: TilePos = TilePos::new(20, FLOOR_Y - 1);
const GATE_X: i32 = 25;

const ITEM_RED_WRENCH: ItemId = ItemId(509);
const ITEM_WIRE_CUTTER: ItemId = ItemId(510);
const ITEM_WIRE: ItemId = ItemId(530);
const ITEM_INLET_PUMP: ItemId = ItemId(581);
const ITEM_OUTLET_PUMP: ItemId = ItemId(582);
const ITEM_ACTUATOR: ItemId = ItemId(849);
const ITEM_BLUE_WRENCH: ItemId = ItemId(850);
const ITEM_GREEN_WRENCH: ItemId = ItemId(851);
const ITEM_YELLOW_WRENCH: ItemId = ItemId(3612);

/// Deterministic channel removal priority for `ITEM_WIRE_CUTTER (510)`:
/// Red -> Blue -> Green -> Yellow, before falling through to in-place actuator removal.
const WIRE_CUTTER_PRIORITY: [WireColor; 4] = [
    WireColor::Red,
    WireColor::Blue,
    WireColor::Green,
    WireColor::Yellow,
];

fn arena() -> EngineState {
    arena_with_width(96)
}

fn arena_with_width(width: usize) -> EngineState {
    let height = 64;
    let mut state = EngineState::with_world(16, FLOOR_Y, WorldMap::new(width, height));
    state.player.inventory = Inventory::new();
    state.world_header.max_tiles_x = width as i32;
    state.world_header.max_tiles_y = height as i32;
    state.world_header.right_world = width as i32 * TILE_SIZE as i32;
    state.world_header.bottom_world = height as i32 * TILE_SIZE as i32;
    state.world_header.spawn_tile = TilePos::new(16, FLOOR_Y);
    state.world_header.surface_layer = f64::from(FLOOR_Y);
    state.world_header.rock_layer = 52.0;
    state.world_header.dungeon_x = 0;
    state.sync_world_rules();
    state.spawn_pos = WorldPos::new(16.0 * TILE_SIZE, FLOOR_Y as f32 * TILE_SIZE - PLAYER_HEIGHT);
    state.place_player_at_spawn();
    let mut stone = Tile::EMPTY;
    stone.set_type(TileId::STONE);
    stone.set_active(true);
    for x in 0..width as i32 {
        for y in FLOOR_Y..height as i32 {
            state.world.set_tile(TilePos::new(x, y), stone);
        }
    }
    state
}

fn switch_gate(state: &EngineState) {
    place_switch(&state.world, SWITCH_POS);
    wire_gate(state, SWITCH_POS);
}

fn wire_gate(state: &EngineState, source: TilePos) {
    for x in source.x..=GATE_X {
        place_wire(&state.world, TilePos::new(x, source.y), WireColor::Red);
    }
    for y in 31..FLOOR_Y {
        let pos = TilePos::new(GATE_X, y);
        let mut tile = state.world.get_tile(pos).unwrap();
        tile.set_type(TileId::STONE);
        tile.set_active(true);
        state.world.set_tile(pos, tile);
        place_actuator(&state.world, pos);
        place_wire(&state.world, pos, WireColor::Red);
    }
}

fn gate_has_state(state: &EngineState, retracted: bool) -> bool {
    (31..FLOOR_Y).all(|y| {
        state
            .world
            .get_tile(TilePos::new(GATE_X, y))
            .is_some_and(|tile| {
                tile.is_active() && tile.is_in_active() == retracted && tile.is_solid() != retracted
            })
    })
}

struct CoopGate {
    host: EngineState,
    guest: EngineState,
    camera: Camera2D,
    guest_input: InputState,
    guest_movement: PlayerInput,
    tick: u64,
}

impl CoopGate {
    fn connect(camera: Camera2D, pressure_plate: bool) -> Result<Self, String> {
        let mut host = arena();
        if pressure_plate {
            host.world_header.spawn_tile.x = PLATE_POS.x - 1;
            place_pressure_plate(&host.world, PLATE_POS);
            wire_gate(&host, PLATE_POS);
        } else {
            switch_gate(&host);
        }
        host.player.name = "Host".into();
        host.player.body.position.0.x -= 32.0;
        let mut server = host.make_host();
        let address = server
            .bind_tcp("127.0.0.1:0")
            .map_err(|error| error.to_string())?;
        host.net_server = Some(server);
        let mut guest = arena();
        guest.player.name = "Guest".into();
        guest.net_client = Some(
            NetClient::connect_tcp(&address.to_string(), &guest.player.name)
                .map_err(|error| error.to_string())?,
        );
        let mut session = Self {
            host,
            guest,
            guest_input: InputState {
                cursor_screen_pos: camera.world_to_screen(SWITCH_POS.to_world_center()),
                ..Default::default()
            },
            guest_movement: PlayerInput::idle(),
            camera,
            tick: 0,
        };
        session.wait_for(|session| {
            session.guest.guest_has_terrain()
                && session.host.remote_players.contains_key(&0)
                && session.gate_matches(false)
        })?;
        Ok(session)
    }

    fn step(&mut self) {
        self.tick += 1;
        self.host.update_network();
        self.guest.tick(
            self.tick,
            &self.guest_movement,
            &mut self.guest_input,
            &self.camera,
        );
        std::thread::sleep(std::time::Duration::from_millis(4));
    }

    fn wait_for(&mut self, ready: impl Fn(&Self) -> bool) -> Result<(), String> {
        for _ in 0..180 {
            self.step();
            if ready(self) {
                return Ok(());
            }
        }
        Err("Co-op wiring did not synchronize before the replay timed out".into())
    }

    fn gate_matches(&self, retracted: bool) -> bool {
        gate_has_state(&self.host, retracted) && gate_has_state(&self.guest, retracted)
    }

    fn press_and_hold_switch(&mut self) -> Result<(), String> {
        self.guest_input.mouse_right = true;
        self.wait_for(|session| session.gate_matches(true))?;
        for _ in 0..25 {
            self.step();
        }
        if !self.gate_matches(true) {
            return Err("Holding the guest switch toggled the circuit again".into());
        }
        Ok(())
    }

    fn walk_onto_plate(&mut self) -> Result<(), String> {
        self.guest_movement.move_axis = 1.0;
        let center = PLATE_POS.to_world_center().x();
        self.wait_for(|session| session.guest.player.center().x >= center - 4.0)?;
        self.guest_movement = PlayerInput::idle();
        self.wait_for(|session| session.gate_matches(true))?;
        for _ in 0..15 {
            self.step();
        }
        let feet = WorldPos(self.guest.player.center()).to_tile_pos();
        if feet.x != PLATE_POS.x || !self.gate_matches(true) {
            return Err("The guest did not settle on the pressed plate".into());
        }
        Ok(())
    }
}

impl EngineState {
    pub(super) fn prepare_coop_wiring_capture(
        &mut self,
        camera: &mut Camera2D,
        guest_view: bool,
        pressure_plate: bool,
    ) -> Result<(), String> {
        camera.position = TilePos::new(22, 32).to_world_center();
        camera.set_zoom(2.0);
        let mut replay = CoopGate::connect(*camera, pressure_plate)?;
        if pressure_plate {
            replay.walk_onto_plate()?;
        } else {
            replay.press_and_hold_switch()?;
        }
        *self = if guest_view {
            replay.guest
        } else {
            replay.host
        };
        self.entities.status(match (guest_view, pressure_plate) {
            (false, false) => "Host view: guest retracted gate",
            (true, false) => "Guest view: gate retracted",
            (false, true) => "Host view: guest pressed plate",
            (true, true) => "Guest view: plate opened gate",
        });
        Ok(())
    }

    pub(super) fn prepare_wiring_capture(
        &mut self,
        camera: &mut Camera2D,
        closed: bool,
    ) -> Result<(), String> {
        *self = arena();
        switch_gate(self);
        camera.position = TilePos::new(22, 32).to_world_center();
        camera.set_zoom(2.0);
        let mut pointer = InputState {
            mouse_right: !closed,
            cursor_screen_pos: camera.world_to_screen(SWITCH_POS.to_world_center()),
            ..Default::default()
        };
        for tick in 1..=20 {
            self.tick(tick, &PlayerInput::idle(), &mut pointer, camera);
        }
        if !gate_has_state(self, !closed) {
            return Err("Wiring capture gate did not reach its expected state".into());
        }
        self.entities.status(if closed {
            "Gate closed"
        } else {
            "Gate retracted"
        });
        Ok(())
    }

    fn refund_wiring_item(&mut self, item_id: ItemId) {
        let max_stack = self
            .item_registry
            .get(item_id)
            .map_or(9999, |def| def.max_stack);
        if let Some(overflow) = self
            .player
            .inventory
            .add_item(Item::new(item_id, 1), max_stack)
        {
            self.entities.spawn_dropped_item(
                overflow,
                WorldPos(self.player.center()),
                Vec2::new(0.0, -2.0),
            );
        }
    }

    /// Uses a player-held wiring tool (Wrenches, Wire Cutter, Actuator, Inlet/Outlet Pump)
    /// at `target`, consuming items only on successful placement and playing spatial audio.
    ///
    /// `ITEM_WIRE_CUTTER (510)` removes one wire channel per click in deterministic priority
    /// order (`Red -> Blue -> Green -> Yellow`), refunding one `ITEM_WIRE (530)` per cut.
    /// When no wires remain on `target` and an actuator is present, it removes the actuator
    /// in place (clearing both actuator and actuated/in-active state), refunds one
    /// `ITEM_ACTUATOR (849)` (or drops it nearby if the inventory is full), and plays
    /// `SoundId::Dig`.
    pub(crate) fn try_use_wiring_tool(&mut self, target: TilePos, item_id: ItemId) -> bool {
        if !self.world.in_bounds(target) {
            return false;
        }
        let sound = match item_id {
            ITEM_RED_WRENCH | ITEM_BLUE_WRENCH | ITEM_GREEN_WRENCH | ITEM_YELLOW_WRENCH => {
                let color = match item_id {
                    ITEM_BLUE_WRENCH => WireColor::Blue,
                    ITEM_GREEN_WRENCH => WireColor::Green,
                    ITEM_YELLOW_WRENCH => WireColor::Yellow,
                    _ => WireColor::Red,
                };
                if self.player.inventory.has_item(ITEM_WIRE, 1)
                    && place_wire(&self.world, target, color)
                {
                    self.player.inventory.consume_item(ITEM_WIRE, 1);
                    Some(SoundId::MechanicalToggle)
                } else {
                    None
                }
            }
            ITEM_WIRE_CUTTER => {
                if WIRE_CUTTER_PRIORITY
                    .into_iter()
                    .any(|color| remove_wire(&self.world, target, color))
                {
                    self.refund_wiring_item(ITEM_WIRE);
                    Some(SoundId::MechanicalToggle)
                } else if remove_actuator(&self.world, target) {
                    self.refund_wiring_item(ITEM_ACTUATOR);
                    Some(SoundId::Dig)
                } else {
                    None
                }
            }
            ITEM_ACTUATOR => {
                if self.player.inventory.has_item(ITEM_ACTUATOR, 1)
                    && place_actuator(&self.world, target)
                {
                    self.player.inventory.consume_item(ITEM_ACTUATOR, 1);
                    Some(SoundId::MechanicalToggle)
                } else {
                    None
                }
            }
            ITEM_INLET_PUMP | ITEM_OUTLET_PUMP => {
                let footprint_clear =
                    [(0, 0), (1, 0), (0, 1), (1, 1)]
                        .into_iter()
                        .all(|(dx, dy)| {
                            self.world
                                .get_tile(TilePos::new(target.x + dx, target.y + dy))
                                .is_some_and(|tile| !tile.is_active())
                        });
                if self.player.inventory.has_item(item_id, 1) && footprint_clear {
                    let placed = if item_id == ITEM_INLET_PUMP {
                        place_inlet_pump(&self.world, target)
                    } else {
                        place_outlet_pump(&self.world, target)
                    };
                    if placed {
                        self.player.inventory.consume_item(item_id, 1);
                        self.liquid_sim
                            .wake_rect(target, TilePos::new(target.x + 1, target.y + 1));
                        Some(SoundId::MechanicalToggle)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(sound) = sound {
            self.player.item_animation_ticks = 12;
            self.audio
                .play_spatial(sound, target.to_world_center(), self.player.body.position);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::ProjectileId;
    use terraria_net::NetPacket;
    use terraria_world::wiring::{
        place_dart_trap, place_teleporter, place_timer, TimerInterval, TrapType,
    };

    #[test]
    fn guest_switch_pulses_once_and_synchronizes_gate_state() {
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut session = CoopGate::connect(camera, false).unwrap();
        let distant = TilePos::new(65, SWITCH_POS.y);
        place_switch(&session.host.world, distant);
        session
            .guest
            .net_client
            .as_mut()
            .unwrap()
            .send(NetPacket::MechanismRequest {
                x: distant.x,
                y: distant.y,
            })
            .unwrap();
        for _ in 0..20 {
            session.step();
        }
        assert_eq!(session.host.world.get_tile(distant).unwrap().frame_x, 0);
        session.press_and_hold_switch().unwrap();
        let daylight = session.guest.light_map.get(TilePos::new(GATE_X - 1, 30));
        assert!(
            daylight.r > 0.5,
            "the streamed gate must be visible in daylight"
        );
        session.guest_input.mouse_right = false;
        session.step();
        session.guest_input.mouse_right = true;
        session
            .wait_for(|session| session.gate_matches(false))
            .unwrap();
    }

    #[test]
    fn guest_can_step_off_and_rearm_a_pressure_plate() {
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut session = CoopGate::connect(camera, true).unwrap();
        session.walk_onto_plate().unwrap();
        session.guest_movement.move_axis = 1.0;
        session
            .wait_for(|session| {
                WorldPos(session.guest.player.center()).to_tile_pos().x >= PLATE_POS.x + 2
            })
            .unwrap();
        assert!(session.gate_matches(true));
        session.guest_movement.move_axis = -1.0;
        session
            .wait_for(|session| session.gate_matches(false))
            .unwrap();
    }

    #[test]
    fn switch_uses_one_pulse_per_press_and_plate_rearms_after_leaving() {
        let mut state = arena();
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        state.prepare_wiring_capture(&mut camera, false).unwrap();
        let mut pointer = InputState {
            cursor_screen_pos: camera.world_to_screen(SWITCH_POS.to_world_center()),
            ..Default::default()
        };
        state.tick(21, &PlayerInput::idle(), &mut pointer, &camera);
        pointer.mouse_right = true;
        state.tick(22, &PlayerInput::idle(), &mut pointer, &camera);
        assert!(gate_has_state(&state, false));

        let plate = TilePos::new(13, FLOOR_Y - 1);
        let output = TilePos::new(9, FLOOR_Y - 1);
        place_pressure_plate(&state.world, plate);
        for x in output.x..=plate.x {
            place_wire(&state.world, TilePos::new(x, plate.y), WireColor::Blue);
        }
        let mut block = state.world.get_tile(output).unwrap();
        block.set_type(TileId::STONE);
        block.set_active(true);
        state.world.set_tile(output, block);
        place_actuator(&state.world, output);
        pointer.mouse_right = false;

        let mut tick = 22;
        let mut move_until = |state: &mut EngineState, axis, target: TilePos| {
            let motion = PlayerInput {
                move_axis: axis,
                ..PlayerInput::idle()
            };
            for _ in 0..180 {
                tick += 1;
                state.tick(tick, &motion, &mut pointer, &camera);
                if WorldPos(state.player.center()).to_tile_pos().x == target.x {
                    return;
                }
            }
            panic!("Player did not reach column {}", target.x);
        };
        move_until(&mut state, -1.0, TilePos::new(12, plate.y));
        assert!(state.world.get_tile(output).unwrap().is_in_active());
        move_until(&mut state, 1.0, TilePos::new(14, plate.y));
        assert!(state.world.get_tile(output).unwrap().is_solid());
    }

    #[test]
    fn active_timer_restarts_at_saved_interval_and_stops_when_replaced() {
        let root = tempfile::tempdir().unwrap();
        let mut state = arena();
        state.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        state.use_owned_destination(frontend::new_world_instance_id());
        let timer = TilePos::new(20, 34);
        let output = TilePos::new(25, 34);
        place_timer(&state.world, timer, TimerInterval::QuarterSecond);
        for x in timer.x..=output.x {
            place_wire(&state.world, TilePos::new(x, timer.y), WireColor::Green);
        }
        let mut block = state.world.get_tile(output).unwrap();
        block.set_type(TileId::STONE);
        block.set_active(true);
        state.world.set_tile(output, block);
        place_actuator(&state.world, output);
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = state.player.body.position;
        let mut pointer = InputState {
            mouse_right: true,
            cursor_screen_pos: camera.world_to_screen(timer.to_world_center()),
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut pointer, &camera);
        assert_eq!(state.wire_network.timers[&timer].current_tick, 1);
        let path = state.save_progress().unwrap();
        let saved = WorldStorage::load_full_from_file(&path).unwrap();
        let mut resumed = arena();
        resumed.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        resumed.install_loaded_world(saved, path);
        let restored = resumed.wire_network.timers[&timer];
        assert_eq!(restored.interval, TimerInterval::QuarterSecond);
        assert_eq!(restored.current_tick, 0);

        let mut pointer = InputState::default();
        for tick in 1..=14 {
            resumed.tick(tick, &PlayerInput::idle(), &mut pointer, &camera);
            assert!(resumed.world.get_tile(output).unwrap().is_solid());
        }
        resumed.tick(15, &PlayerInput::idle(), &mut pointer, &camera);
        assert!(resumed.world.get_tile(output).unwrap().is_in_active());
        let mut replaced = resumed.world.get_tile(timer).unwrap();
        replaced.set_type(TileId::STONE);
        resumed.world.set_tile(timer, replaced);
        for tick in 16..=31 {
            resumed.tick(tick, &PlayerInput::idle(), &mut pointer, &camera);
        }
        assert!(!resumed.wire_network.timers.contains_key(&timer));
        assert!(resumed.world.get_tile(output).unwrap().is_in_active());
    }

    #[test]
    fn coop_guest_teleport_syncs_position_and_blocks_obstructed_pad() {
        let mut host = arena_with_width(192);
        host.player.name = "Host".into();
        host.player.body.position =
            WorldPos::new(6.0 * TILE_SIZE, FLOOR_Y as f32 * TILE_SIZE - PLAYER_HEIGHT);

        let pad_a = TilePos::new(15, FLOOR_Y);
        let pad_b = TilePos::new(150, FLOOR_Y);
        let switch_a = TilePos::new(16, FLOOR_Y - 2);
        let switch_b = TilePos::new(151, FLOOR_Y - 2);
        place_teleporter(&host.world, pad_a);
        place_teleporter(&host.world, pad_b);
        place_switch(&host.world, switch_a);
        place_switch(&host.world, switch_b);
        for y in switch_a.y..=FLOOR_Y {
            place_wire(&host.world, TilePos::new(switch_a.x, y), WireColor::Red);
            place_wire(&host.world, TilePos::new(switch_b.x, y), WireColor::Red);
        }
        for x in switch_a.x..=switch_b.x {
            place_wire(&host.world, TilePos::new(x, FLOOR_Y), WireColor::Red);
        }

        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);

        let mut guest = arena();
        guest.player.name = "Guest".into();
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());

        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut guest_input = InputState::default();
        let mut tick = 0u64;
        for _ in 0..180 {
            tick += 1;
            host.update_network();
            camera.position = guest.player.body.position;
            guest.tick(tick, &PlayerInput::idle(), &mut guest_input, &camera);
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(guest.guest_has_terrain());
        assert!(host.remote_players.contains_key(&0));
        assert!(
            !guest.world.chunks.contains_key(&pad_b.to_chunk_pos()),
            "destination chunk should not be streamed before teleport"
        );

        // Guest stands on Pad A and triggers the wired switch.
        camera.position = guest.player.body.position;
        guest_input.mouse_right = true;
        guest_input.cursor_screen_pos = camera.world_to_screen(switch_a.to_world_center());
        tick += 1;
        host.update_network();
        guest.tick(tick, &PlayerInput::idle(), &mut guest_input, &camera);
        guest_input.mouse_right = false;

        let mut arrived = false;
        for _ in 0..180 {
            tick += 1;
            host.update_network();
            camera.position = guest.player.body.position;
            guest.tick(tick, &PlayerInput::idle(), &mut guest_input, &camera);
            let guest_tx = WorldPos(guest.player.center()).to_tile_pos().x;
            let host_tx = WorldPos(host.remote_players[&0].center()).to_tile_pos().x;
            if (pad_b.x..=pad_b.x + 2).contains(&guest_tx)
                && (pad_b.x..=pad_b.x + 2).contains(&host_tx)
                && guest.guest_has_terrain()
            {
                arrived = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(arrived, "guest did not synchronize teleport to Pad B");
        assert!(guest.world.chunks.contains_key(&pad_b.to_chunk_pos()));
        assert_eq!(guest.world.get_tile(pad_b).unwrap().tile_id, 235);
        assert_eq!(guest.player.hp, 100);

        // Subsequent movement messages must keep the guest near Pad B (no snap-back).
        let walk_right = PlayerInput {
            move_axis: 1.0,
            ..PlayerInput::idle()
        };
        for i in 0..20 {
            tick += 1;
            host.update_network();
            camera.position = guest.player.body.position;
            let motion = if i < 6 {
                &walk_right
            } else {
                &PlayerInput::idle()
            };
            guest.tick(tick, motion, &mut guest_input, &camera);
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(WorldPos(guest.player.center()).to_tile_pos().x >= pad_b.x);
        assert!(WorldPos(host.remote_players[&0].center()).to_tile_pos().x >= pad_b.x);

        // Obstruct Pad A with solid stone and verify teleportation to it is rejected.
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.set_type(TileId::STONE);
        host.world
            .set_tile(TilePos::new(pad_a.x, pad_a.y - 1), stone);
        host.world
            .set_tile(TilePos::new(pad_a.x + 1, pad_a.y - 1), stone);

        assert!(!host.teleport_remote_player(0, pad_a));
        assert!(!host.teleport_remote_player(0, TilePos::new(-2, 2)));

        // Re-center guest on Pad B and pulse switch_b; obstructed Pad A must reject the transfer.
        let pad_b_pos = WorldPos::new(
            (pad_b.x as f32 + 1.5) * TILE_SIZE - guest.player.body.size.x * 0.5,
            pad_b.y as f32 * TILE_SIZE - guest.player.body.size.y,
        );
        guest.player.body.position = pad_b_pos;
        guest.player.body.velocity = Vec2::ZERO;
        for _ in 0..10 {
            tick += 1;
            host.update_network();
            guest.tick(tick, &PlayerInput::idle(), &mut guest_input, &camera);
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        camera.position = guest.player.body.position;
        guest_input.mouse_right = true;
        guest_input.cursor_screen_pos = camera.world_to_screen(switch_b.to_world_center());
        tick += 1;
        host.update_network();
        guest.tick(tick, &PlayerInput::idle(), &mut guest_input, &camera);
        guest_input.mouse_right = false;
        for _ in 0..20 {
            tick += 1;
            host.update_network();
            guest.tick(tick, &PlayerInput::idle(), &mut guest_input, &camera);
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(WorldPos(guest.player.center()).to_tile_pos().x >= pad_b.x);
        assert!(WorldPos(host.remote_players[&0].center()).to_tile_pos().x >= pad_b.x);
    }

    #[test]
    fn dart_trap_respects_cooldown_direction_and_spawns_hostile_projectile() {
        let mut state = arena();
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = state.player.body.position;

        // Right-facing Dart Trap on Red wire
        let switch_right = TilePos::new(19, 34);
        let trap_right = TilePos::new(24, 34);
        place_switch(&state.world, switch_right);
        place_dart_trap(&state.world, trap_right, TrapType::Dart, 1);
        for x in switch_right.x..=trap_right.x {
            place_wire(&state.world, TilePos::new(x, 34), WireColor::Red);
        }

        // Left-facing Dart Trap on Blue wire
        let switch_left = TilePos::new(19, 32);
        let trap_left = TilePos::new(24, 32);
        place_switch(&state.world, switch_left);
        place_dart_trap(&state.world, trap_left, TrapType::Dart, 0);
        for x in switch_left.x..=trap_left.x {
            place_wire(&state.world, TilePos::new(x, 32), WireColor::Blue);
        }

        let mut pointer = InputState {
            mouse_right: true,
            cursor_screen_pos: camera.world_to_screen(switch_right.to_world_center()),
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut pointer, &camera);

        let right_dart = state
            .entities
            .projectiles
            .iter()
            .find(|p| p.active && p.proj_type == ProjectileId(10))
            .expect("first wire pulse should spawn a Poison Dart projectile");
        assert_eq!(right_dart.owner_id, EntityId(u32::MAX));
        assert_eq!(right_dart.damage, TrapType::Dart.damage());
        assert!(right_dart.body.velocity.x > 0.0);
        assert_eq!(right_dart.body.velocity.y, 0.0);
        assert!(state.wire_network.trap_cooldowns.contains_key(&trap_right));

        // Re-pulsing during cooldown must not spawn another projectile.
        state.entities.projectiles.clear();
        pointer.mouse_right = false;
        state.tick(2, &PlayerInput::idle(), &mut pointer, &camera);
        pointer.mouse_right = true;
        state.tick(3, &PlayerInput::idle(), &mut pointer, &camera);
        assert!(
            state.entities.projectiles.is_empty(),
            "dart trap must respect cooldown between pulses"
        );

        // Advance until cooldown expires, then pulse again.
        pointer.mouse_right = false;
        let mut tick = 3u64;
        for _ in 0..TrapType::Dart.cooldown_ticks() {
            tick += 1;
            state.tick(tick, &PlayerInput::idle(), &mut pointer, &camera);
        }
        assert!(!state.wire_network.trap_cooldowns.contains_key(&trap_right));
        pointer.mouse_right = true;
        tick += 1;
        state.tick(tick, &PlayerInput::idle(), &mut pointer, &camera);
        assert_eq!(
            state
                .entities
                .projectiles
                .iter()
                .filter(|p| p.active && p.proj_type == ProjectileId(10) && p.body.velocity.x > 0.0)
                .count(),
            1,
            "dart trap should fire again after cooldown expires"
        );

        // Trigger the left-facing Dart Trap on Blue wire and verify leftward velocity.
        state.entities.projectiles.clear();
        pointer.mouse_right = false;
        tick += 1;
        state.tick(tick, &PlayerInput::idle(), &mut pointer, &camera);
        pointer.mouse_right = true;
        pointer.cursor_screen_pos = camera.world_to_screen(switch_left.to_world_center());
        tick += 1;
        state.tick(tick, &PlayerInput::idle(), &mut pointer, &camera);
        let left_dart = state
            .entities
            .projectiles
            .iter()
            .find(|p| p.active && p.proj_type == ProjectileId(10))
            .expect("left-facing dart trap should fire on blue wire pulse");
        assert_eq!(left_dart.owner_id, EntityId(u32::MAX));
        assert!(left_dart.body.velocity.x < 0.0);
        assert_eq!(left_dart.body.velocity.y, 0.0);
    }

    #[test]
    fn player_built_wiring_actuators_and_linked_pumps_conserve_liquid_and_persist() {
        use terraria_core::prelude::LiquidType;
        use terraria_world::wiring::{MechanismAction, TILE_INLET_PUMP, TILE_OUTLET_PUMP};

        fn sum_water(
            world: &WorldMap,
            xs: std::ops::RangeInclusive<i32>,
            ys: std::ops::RangeInclusive<i32>,
        ) -> u32 {
            let mut total = 0u32;
            for y in ys {
                for x in xs.clone() {
                    if let Some(tile) = world
                        .get_tile(TilePos::new(x, y))
                        .filter(|tile| tile.liquid().0 == LiquidType::Water)
                    {
                        total += u32::from(tile.liquid_amount);
                    }
                }
            }
            total
        }

        let root = tempfile::tempdir().unwrap();
        let mut state = arena();
        state.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        state.use_owned_destination(frontend::new_world_instance_id());

        let mut stone = Tile::EMPTY;
        stone.set_type(TileId::STONE);
        stone.set_active(true);

        // Two sealed stone basins above FLOOR_Y: inlet basin (18..=21) and outlet basin (26..=29).
        for y in 33..=35 {
            for wall_x in [17, 22, 25, 30] {
                state.world.set_tile(TilePos::new(wall_x, y), stone);
            }
        }
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        for y in 34..=35 {
            for x in 18..=21 {
                state.world.set_tile(TilePos::new(x, y), water);
            }
        }

        let switch_pos = TilePos::new(23, 34);
        let actuated_block = TilePos::new(24, 34);
        let inlet = TilePos::new(19, 34);
        let outlet = TilePos::new(27, 34);
        state.world.set_tile(actuated_block, stone);
        place_switch(&state.world, switch_pos);

        state.player.inventory.slots[0] = Item::new(ITEM_RED_WRENCH, 1);
        state.player.inventory.slots[1] = Item::new(ITEM_WIRE_CUTTER, 1);
        state.player.inventory.slots[2] = Item::new(ITEM_WIRE, 40);
        state.player.inventory.slots[3] = Item::new(ITEM_ACTUATOR, 2);
        state.player.inventory.slots[4] = Item::new(ITEM_INLET_PUMP, 2);
        state.player.inventory.slots[5] = Item::new(ITEM_OUTLET_PUMP, 2);

        // Place Inlet Pump, Outlet Pump, and Actuator via wiring tools; duplicates must not spend items.
        assert!(state.try_use_wiring_tool(inlet, ITEM_INLET_PUMP));
        assert_eq!(state.player.inventory.count_item(ITEM_INLET_PUMP), 1);
        assert!(!state.try_use_wiring_tool(inlet, ITEM_INLET_PUMP));
        assert_eq!(state.player.inventory.count_item(ITEM_INLET_PUMP), 1);

        assert!(state.try_use_wiring_tool(outlet, ITEM_OUTLET_PUMP));
        assert_eq!(state.player.inventory.count_item(ITEM_OUTLET_PUMP), 1);
        assert!(!state.try_use_wiring_tool(outlet, ITEM_OUTLET_PUMP));
        assert_eq!(state.player.inventory.count_item(ITEM_OUTLET_PUMP), 1);

        assert!(state.try_use_wiring_tool(actuated_block, ITEM_ACTUATOR));
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 1);
        assert!(!state.try_use_wiring_tool(actuated_block, ITEM_ACTUATOR));
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 1);

        // Wire inlet pump -> switch -> actuated block -> outlet pump with Red Wrench (9 tiles).
        for x in inlet.x..=outlet.x {
            assert!(state.try_use_wiring_tool(TilePos::new(x, 34), ITEM_RED_WRENCH));
        }
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 31);

        // Duplicate wire placement must fail and never double-spend Wire.
        assert!(!state.try_use_wiring_tool(switch_pos, ITEM_RED_WRENCH));
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 31);

        // Wire Cutter removes 1 wire and refunds exactly 1 Wire to inventory.
        let stray = TilePos::new(23, 33);
        assert!(state.try_use_wiring_tool(stray, ITEM_RED_WRENCH));
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 30);
        assert!(state.try_use_wiring_tool(stray, ITEM_WIRE_CUTTER));
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 31);
        assert_eq!(state.world.get_tile(stray).unwrap().wire_flags, 0);
        assert!(!state.try_use_wiring_tool(stray, ITEM_WIRE_CUTTER));
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 31);

        let total_water_before = sum_water(&state.world, 0..=95, 0..=63);
        assert_eq!(total_water_before, 8 * 255);
        assert_eq!(sum_water(&state.world, 26..=29, 33..=35), 0);

        // Trigger switch -> actuator toggles block inactive & pump moves liquid conserving volume.
        let actions = state.wire_network.interact(&state.world, switch_pos);
        assert!(actions.contains(&MechanismAction::ActuatorToggled {
            pos: actuated_block,
            in_active: true,
        }));
        assert!(state.world.get_tile(actuated_block).unwrap().is_in_active());
        assert!(actions.iter().any(|action| matches!(
            action,
            MechanismAction::PumpTransfer {
                inlet: act_inlet,
                outlet: act_outlet,
                transferred,
            } if *act_inlet == inlet && *act_outlet == outlet && *transferred > 0
        )));

        state.handle_pump_transfer_action(inlet, outlet);
        for _ in 0..20 {
            state.liquid_sim.step(&state.world);
        }

        let total_water_after = sum_water(&state.world, 0..=95, 0..=63);
        let inlet_water_after = sum_water(&state.world, 18..=21, 33..=35);
        let outlet_water_after = sum_water(&state.world, 26..=29, 33..=35);
        assert_eq!(
            total_water_after, total_water_before,
            "pump transfer and liquid settling must conserve exact liquid volume"
        );
        assert!(outlet_water_after > 0, "liquid must arrive at outlet pump");
        assert!(
            inlet_water_after < total_water_before,
            "liquid must be drawn from inlet basin"
        );

        // Save owned scratch world and reload to verify pumps, wires, actuators, and liquids persist.
        let path = state.save_progress().unwrap();
        let saved = WorldStorage::load_full_from_file(&path).unwrap();
        let mut resumed = arena();
        resumed.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        resumed.install_loaded_world(saved, path);

        for dy in 0..2 {
            for dx in 0..2 {
                let in_tile = resumed
                    .world
                    .get_tile(TilePos::new(inlet.x + dx, inlet.y + dy))
                    .unwrap();
                assert!(in_tile.is_active());
                assert_eq!(in_tile.tile_id, TILE_INLET_PUMP);
                assert_eq!(in_tile.frame_x, (dx * 18) as i16);
                assert_eq!(in_tile.frame_y, (dy * 18) as i16);

                let out_tile = resumed
                    .world
                    .get_tile(TilePos::new(outlet.x + dx, outlet.y + dy))
                    .unwrap();
                assert!(out_tile.is_active());
                assert_eq!(out_tile.tile_id, TILE_OUTLET_PUMP);
                assert_eq!(out_tile.frame_x, (dx * 18) as i16);
                assert_eq!(out_tile.frame_y, (dy * 18) as i16);
            }
        }
        for x in inlet.x..=outlet.x {
            let wired = resumed.world.get_tile(TilePos::new(x, 34)).unwrap();
            assert_ne!(
                wired.wire_flags & WireColor::Red.mask(),
                0,
                "red wire at x={x} must persist across reload"
            );
        }
        let reloaded_actuated = resumed.world.get_tile(actuated_block).unwrap();
        assert!(reloaded_actuated.has_actuator());
        assert!(reloaded_actuated.is_in_active());
        assert_eq!(
            sum_water(&resumed.world, 0..=95, 0..=63),
            total_water_before
        );
        assert_eq!(
            sum_water(&resumed.world, 26..=29, 33..=35),
            outlet_water_after
        );
    }

    #[test]
    fn coop_shared_fishing_casts_bites_delivers_private_catch_and_cancels_on_disconnect() {
        use terraria_core::prelude::LiquidType;
        use terraria_world::fishing::item_ids::ALL_CATCH_IDS;

        const WOOD_POLE: ItemId = ItemId(2289);
        const WORM_BAIT: ItemId = ItemId(2002);

        fn caught_count(inventory: &Inventory) -> i32 {
            ALL_CATCH_IDS
                .iter()
                .map(|&id| inventory.count_item(ItemId(i32::from(id))))
                .sum()
        }

        let mut host = arena();
        host.player.name = "Host".into();
        host.player.inventory = Inventory::new();
        host.player.body.position.0.x -= 48.0;

        // Carve a valid 24x8 (192-tile) water pool within 280px of spawn.
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        for x in 20..44 {
            host.world.set_tile(TilePos::new(x, FLOOR_Y), Tile::EMPTY);
            for y in (FLOOR_Y + 1)..(FLOOR_Y + 9) {
                host.world.set_tile(TilePos::new(x, y), water);
            }
        }
        let pool_target = TilePos::new(23, FLOOR_Y + 1);

        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);

        let mut caster = arena();
        caster.player.name = "Fisher".into();
        caster.net_client = Some(NetClient::connect_tcp(&address, &caster.player.name).unwrap());

        let mut observer = arena();
        observer.player.name = "Observer".into();
        observer.net_client =
            Some(NetClient::connect_tcp(&address, &observer.player.name).unwrap());

        for _ in 0..180 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            if caster.guest_has_terrain()
                && observer.guest_has_terrain()
                && host.remote_players.len() == 2
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        assert!(caster.guest_has_terrain() && observer.guest_has_terrain());
        let caster_id = caster.net_client.as_ref().unwrap().player_id().unwrap();

        // Keep observer away from caster's drop pickup radius so only caster receives the gear.
        observer.player.body.position.0.x -= 64.0;
        for _ in 0..12 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }

        let drop_pos = WorldPos(caster.player.center() - Vec2::splat(8.0));
        for item in [Item::new(WOOD_POLE, 1), Item::new(WORM_BAIT, 10)] {
            host.entities.spawn_dropped_item(item, drop_pos, Vec2::ZERO);
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        }
        for _ in 0..120 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            if caster.player.inventory.count_item(WOOD_POLE) == 1
                && caster.player.inventory.count_item(WORM_BAIT) == 10
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert_eq!(caster.player.inventory.count_item(WOOD_POLE), 1);
        assert_eq!(caster.player.inventory.count_item(WORM_BAIT), 10);
        assert_eq!(observer.player.inventory.count_item(WOOD_POLE), 0);
        assert!(host.player.inventory.slots.iter().all(Item::is_empty));

        let rod_slot = caster
            .player
            .inventory
            .slots
            .iter()
            .take(10)
            .position(|item| item.id == WOOD_POLE)
            .expect("fishing pole should occupy a hotbar slot");
        caster.player.inventory.select_slot(rod_slot);

        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = caster.player.body.position;
        let mut caster_input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera.world_to_screen(pool_target.to_world_center()),
            ..Default::default()
        };
        caster.send_guest_action(&mut caster_input, &camera);

        let mut cast_visible = false;
        for _ in 0..120 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            if caster
                .coop_fishing_line()
                .is_some_and(|(_, biting)| !biting)
                && observer
                    .coop_bobber(caster_id)
                    .is_some_and(|(_, biting)| !biting)
            {
                cast_visible = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            cast_visible,
            "guest cast bobber must synchronize to both caster and observer"
        );
        assert_eq!(caster.fishing_line(), caster.coop_fishing_line());
        assert!(observer.coop_fishing_line().is_none());
        assert!(host.coop_bobber(caster_id).is_some());

        // Release left click and wait for the 90-tick host-authoritative bite cue.
        caster_input.mouse_left = false;
        caster.send_guest_action(&mut caster_input, &camera);

        let mut bite_visible = false;
        for _ in 0..160 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            if caster.coop_fishing_line().is_some_and(|(_, biting)| biting)
                && observer
                    .coop_bobber(caster_id)
                    .is_some_and(|(_, biting)| biting)
            {
                bite_visible = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(
            bite_visible,
            "bite cue must broadcast to both casting guest and observer"
        );
        assert_eq!(caught_count(&caster.player.inventory), 0);
        assert_eq!(caster.player.inventory.count_item(WORM_BAIT), 10);

        // Reel in on bite -> 1 catch delivered ONLY to caster's private inventory, bait <= 1 spent.
        caster_input.mouse_left = true;
        caster.send_guest_action(&mut caster_input, &camera);

        let mut reeled_in = false;
        for _ in 0..120 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            if caster.coop_fishing_line().is_none()
                && observer.coop_bobber(caster_id).is_none()
                && caught_count(&caster.player.inventory) == 1
            {
                reeled_in = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            reeled_in,
            "reeling on bite must clear bobber and deliver one private catch to caster"
        );
        assert_eq!(caught_count(&caster.player.inventory), 1);
        let bait_after = caster.player.inventory.count_item(WORM_BAIT);
        assert!(
            (9..=10).contains(&bait_after),
            "bait must be consumed at most once, remaining={bait_after}"
        );
        assert!(host.player.inventory.slots.iter().all(Item::is_empty));
        assert!(host.player.inventory.ammo.iter().all(Item::is_empty));
        assert_eq!(caught_count(&observer.player.inventory), 0);

        // Start a second cast, then disconnect caster -> host & observer clear active bobber.
        caster_input.mouse_left = false;
        caster.send_guest_action(&mut caster_input, &camera);
        caster_input.mouse_left = true;
        caster.send_guest_action(&mut caster_input, &camera);

        let mut second_cast_visible = false;
        for _ in 0..120 {
            host.update_network();
            caster.update_network();
            observer.update_network();
            if caster.coop_fishing_line().is_some()
                && observer.coop_bobber(caster_id).is_some()
                && host.coop_bobber(caster_id).is_some()
            {
                second_cast_visible = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(second_cast_visible, "second cast should become visible");

        caster.end_multiplayer();
        let mut cleared_on_disconnect = false;
        for _ in 0..120 {
            host.update_network();
            observer.update_network();
            if host.coop_bobber(caster_id).is_none() && observer.coop_bobber(caster_id).is_none() {
                cleared_on_disconnect = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            cleared_on_disconnect,
            "disconnecting a fishing guest must clear their bobber on host and observers"
        );
        assert!(!host.terrain_sync.guest_fishing.contains_key(&caster_id));
        assert!(host.coop_bobber(caster_id).is_none());
        assert!(observer.coop_bobber(caster_id).is_none());

        observer.end_multiplayer();
        host.end_multiplayer();
    }

    #[test]
    fn wire_cutter_removes_wires_in_color_order_then_removes_actuator_and_refunds() {
        let mut state = arena();
        let target = TilePos::new(22, FLOOR_Y - 1);
        let mut stone = Tile::EMPTY;
        stone.set_type(TileId::STONE);
        stone.set_active(true);
        state.world.set_tile(target, stone);

        state.player.inventory.slots[0] = Item::new(ITEM_RED_WRENCH, 1);
        state.player.inventory.slots[1] = Item::new(ITEM_BLUE_WRENCH, 1);
        state.player.inventory.slots[2] = Item::new(ITEM_GREEN_WRENCH, 1);
        state.player.inventory.slots[3] = Item::new(ITEM_YELLOW_WRENCH, 1);
        state.player.inventory.slots[4] = Item::new(ITEM_WIRE_CUTTER, 1);
        state.player.inventory.slots[5] = Item::new(ITEM_WIRE, 2);
        state.player.inventory.slots[6] = Item::new(ITEM_ACTUATOR, 1);

        // Place Red + Blue wire + Actuator on the tile and mark it actuated (in-active).
        assert!(state.try_use_wiring_tool(target, ITEM_RED_WRENCH));
        assert!(state.try_use_wiring_tool(target, ITEM_BLUE_WRENCH));
        assert!(state.try_use_wiring_tool(target, ITEM_ACTUATOR));
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 0);
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 0);

        let mut actuated = state.world.get_tile(target).unwrap();
        actuated.set_in_active(true);
        state.world.set_tile(target, actuated);
        let before = state.world.get_tile(target).unwrap();
        assert!(before.has_wire_red());
        assert!(before.has_wire_blue());
        assert!(before.has_actuator());
        assert!(before.is_in_active());

        // Click 1: removes Red wire first, refunds 1 Wire, keeps Blue + Actuator.
        assert!(state.try_use_wiring_tool(target, ITEM_WIRE_CUTTER));
        let after_click_1 = state.world.get_tile(target).unwrap();
        assert!(!after_click_1.has_wire_red());
        assert!(after_click_1.has_wire_blue());
        assert!(after_click_1.has_actuator());
        assert!(after_click_1.is_in_active());
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 1);
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 0);

        // Click 2: removes Blue wire second, refunds 1 Wire, keeps Actuator.
        assert!(state.try_use_wiring_tool(target, ITEM_WIRE_CUTTER));
        let after_click_2 = state.world.get_tile(target).unwrap();
        assert!(!after_click_2.has_wire_red());
        assert!(!after_click_2.has_wire_blue());
        assert_eq!(after_click_2.wire_flags, 0);
        assert!(after_click_2.has_actuator());
        assert!(after_click_2.is_in_active());
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 2);
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 0);

        // Click 3: no wires remain -> removes in-place Actuator, clears in-active, refunds 1 Actuator.
        assert!(state.try_use_wiring_tool(target, ITEM_WIRE_CUTTER));
        let after_click_3 = state.world.get_tile(target).unwrap();
        assert!(!after_click_3.has_actuator());
        assert!(!after_click_3.is_in_active());
        assert!(after_click_3.is_solid());
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 2);
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 1);

        // Click 4: nothing left to cut or remove; no extra items refunded.
        assert!(!state.try_use_wiring_tool(target, ITEM_WIRE_CUTTER));
        assert_eq!(state.player.inventory.count_item(ITEM_WIRE), 2);
        assert_eq!(state.player.inventory.count_item(ITEM_ACTUATOR), 1);

        // Verify full 4-color priority order (Red -> Blue -> Green -> Yellow) and overflow drop.
        let all_channels = TilePos::new(23, FLOOR_Y - 1);
        state.world.set_tile(all_channels, stone);
        state.player.inventory.slots[5] = Item::new(ITEM_WIRE, 4);
        assert!(state.try_use_wiring_tool(all_channels, ITEM_YELLOW_WRENCH));
        assert!(state.try_use_wiring_tool(all_channels, ITEM_GREEN_WRENCH));
        assert!(state.try_use_wiring_tool(all_channels, ITEM_BLUE_WRENCH));
        assert!(state.try_use_wiring_tool(all_channels, ITEM_RED_WRENCH));
        assert!(state.try_use_wiring_tool(all_channels, ITEM_ACTUATOR));

        assert!(state.try_use_wiring_tool(all_channels, ITEM_WIRE_CUTTER));
        let t1 = state.world.get_tile(all_channels).unwrap();
        assert!(
            !t1.has_wire_red() && t1.has_wire_blue() && t1.has_wire_green() && t1.has_wire_yellow()
        );

        assert!(state.try_use_wiring_tool(all_channels, ITEM_WIRE_CUTTER));
        let t2 = state.world.get_tile(all_channels).unwrap();
        assert!(!t2.has_wire_blue() && t2.has_wire_green() && t2.has_wire_yellow());

        assert!(state.try_use_wiring_tool(all_channels, ITEM_WIRE_CUTTER));
        let t3 = state.world.get_tile(all_channels).unwrap();
        assert!(!t3.has_wire_green() && t3.has_wire_yellow());

        assert!(state.try_use_wiring_tool(all_channels, ITEM_WIRE_CUTTER));
        let t4 = state.world.get_tile(all_channels).unwrap();
        assert_eq!(t4.wire_flags, 0);
        assert!(t4.has_actuator());

        // Full inventory drops the refunded actuator nearby.
        state
            .player
            .inventory
            .slots
            .fill(Item::new(ItemId::STONE_BLOCK, 9999));
        let drops_before = state.entities.items.len();
        assert!(state.try_use_wiring_tool(all_channels, ITEM_WIRE_CUTTER));
        assert!(!state.world.get_tile(all_channels).unwrap().has_actuator());
        assert_eq!(state.entities.items.len(), drops_before + 1);
        assert_eq!(
            state.entities.items.last().unwrap().item,
            Item::new(ITEM_ACTUATOR, 1)
        );
    }

    #[test]
    fn multi_chunk_pump_circuit_conserves_liquid_across_pulses_and_reloads_for_host_and_guest() {
        use terraria_core::prelude::LiquidType;
        use terraria_world::wiring::{MechanismAction, TILE_INLET_PUMP, TILE_OUTLET_PUMP};

        fn sum_liquid(
            world: &WorldMap,
            kind: LiquidType,
            xs: std::ops::RangeInclusive<i32>,
            ys: std::ops::RangeInclusive<i32>,
        ) -> u32 {
            let mut total = 0u32;
            for y in ys {
                for x in xs.clone() {
                    if let Some(tile) = world
                        .get_tile(TilePos::new(x, y))
                        .filter(|tile| tile.liquid().0 == kind)
                    {
                        total += u32::from(tile.liquid_amount);
                    }
                }
            }
            total
        }

        let root = tempfile::tempdir().unwrap();
        let mut host = arena_with_width(128);
        host.world_header.spawn_tile = TilePos::new(40, FLOOR_Y);
        host.spawn_pos =
            WorldPos::new(40.0 * TILE_SIZE, FLOOR_Y as f32 * TILE_SIZE - PLAYER_HEIGHT);
        host.place_player_at_spawn();
        host.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        host.use_owned_destination(frontend::new_world_instance_id());
        host.player.name = "Host".into();

        let mut stone = Tile::EMPTY;
        stone.set_type(TileId::STONE);
        stone.set_active(true);

        // Sealed basins in distinct chunks (>32 tiles apart):
        // - Inlet water basin in Chunk (0, 1): x=18..=21, y=34..=35
        // - Outlet water basin in Chunk (2, 1): x=65..=68, y=34..=35
        // - Lava non-mixing basin in Chunk (2, 1): x=74..=77, y=34..=35
        for y in 33..=35 {
            for wall_x in [17, 22, 64, 69, 73, 78] {
                host.world.set_tile(TilePos::new(wall_x, y), stone);
            }
        }
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        for y in 34..=35 {
            for x in 18..=21 {
                host.world.set_tile(TilePos::new(x, y), water);
            }
        }
        let mut lava = Tile::EMPTY;
        lava.set_liquid(LiquidType::Lava, 255);
        for y in 34..=35 {
            for x in 74..=77 {
                host.world.set_tile(TilePos::new(x, y), lava);
            }
        }

        let inlet = TilePos::new(19, 34);
        let outlet = TilePos::new(66, 34);
        let lava_outlet = TilePos::new(75, 34);
        let switch_pos = TilePos::new(40, 34);
        let mix_switch = TilePos::new(42, 33);
        assert!(outlet.x - inlet.x > 32);
        assert_ne!(inlet.to_chunk_pos(), outlet.to_chunk_pos());

        place_switch(&host.world, switch_pos);
        place_switch(&host.world, mix_switch);

        host.player.inventory.slots[0] = Item::new(ITEM_RED_WRENCH, 1);
        host.player.inventory.slots[1] = Item::new(ITEM_BLUE_WRENCH, 1);
        host.player.inventory.slots[2] = Item::new(ITEM_WIRE, 200);
        host.player.inventory.slots[3] = Item::new(ITEM_INLET_PUMP, 1);
        host.player.inventory.slots[4] = Item::new(ITEM_OUTLET_PUMP, 2);

        // Place pumps and wire both circuits via player wiring tools.
        assert!(host.try_use_wiring_tool(inlet, ITEM_INLET_PUMP));
        assert!(host.try_use_wiring_tool(outlet, ITEM_OUTLET_PUMP));
        assert!(host.try_use_wiring_tool(lava_outlet, ITEM_OUTLET_PUMP));
        for x in inlet.x..=outlet.x {
            assert!(host.try_use_wiring_tool(TilePos::new(x, 34), ITEM_RED_WRENCH));
        }
        for x in inlet.x..=lava_outlet.x {
            assert!(host.try_use_wiring_tool(TilePos::new(x, 33), ITEM_BLUE_WRENCH));
        }
        assert!(host.try_use_wiring_tool(inlet, ITEM_BLUE_WRENCH));
        assert!(host.try_use_wiring_tool(lava_outlet, ITEM_BLUE_WRENCH));

        let total_water_before = sum_liquid(&host.world, LiquidType::Water, 0..=127, 0..=63);
        let total_lava_before = sum_liquid(&host.world, LiquidType::Lava, 0..=127, 0..=63);
        assert_eq!(total_water_before, 8 * 255);
        assert_eq!(total_lava_before, 8 * 255);

        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);

        let mut guest = arena();
        guest.player.name = "PumpGuest".into();
        guest.net_client = Some(NetClient::connect_tcp(&address, &guest.player.name).unwrap());

        for _ in 0..180 {
            host.update_network();
            guest.update_network();
            if guest.guest_has_terrain() && host.remote_players.contains_key(&0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert!(guest.guest_has_terrain());
        assert!(guest.world.chunks.contains_key(&inlet.to_chunk_pos()));
        assert!(guest.world.chunks.contains_key(&outlet.to_chunk_pos()));

        // Non-mixing check: pulsing Water inlet -> Lava outlet on Blue wire transfers 0 liquid.
        let mix_actions = host.wire_network.interact(&host.world, mix_switch);
        assert!(
            !mix_actions
                .iter()
                .any(|action| matches!(action, MechanismAction::PumpTransfer { .. })),
            "pumps must not mix water into an incompatible lava outlet"
        );
        assert_eq!(
            sum_liquid(&host.world, LiquidType::Water, 0..=127, 0..=63),
            total_water_before
        );
        assert_eq!(
            sum_liquid(&host.world, LiquidType::Lava, 74..=77, 33..=35),
            total_lava_before
        );
        assert_eq!(
            sum_liquid(&host.world, LiquidType::Water, 74..=77, 33..=35),
            0
        );

        // Run 3 repeated pulses across chunks and verify monotonic transfer & exact conservation.
        let mut prev_outlet_water = 0u32;
        for pulse in 0..3 {
            let actions = host.wire_network.interact(&host.world, switch_pos);
            assert!(
                actions.iter().any(|action| matches!(
                    action,
                    MechanismAction::PumpTransfer {
                        inlet: act_inlet,
                        outlet: act_outlet,
                        transferred,
                    } if *act_inlet == inlet && *act_outlet == outlet && *transferred > 0
                )),
                "pulse {pulse} must transfer water across chunks"
            );
            host.handle_pump_transfer_action(inlet, outlet);
            for _ in 0..24 {
                host.liquid_sim.step(&host.world);
            }
            assert_eq!(
                sum_liquid(&host.world, LiquidType::Water, 0..=127, 0..=63),
                total_water_before,
                "water volume must remain exactly conserved on pulse {pulse}"
            );
            assert_eq!(
                sum_liquid(&host.world, LiquidType::Lava, 0..=127, 0..=63),
                total_lava_before,
                "lava volume must remain untouched on pulse {pulse}"
            );
            let outlet_now = sum_liquid(&host.world, LiquidType::Water, 65..=68, 33..=35);
            assert!(
                outlet_now > prev_outlet_water,
                "pulse {pulse} must deliver additional water to outlet basin ({outlet_now} <= {prev_outlet_water})"
            );
            prev_outlet_water = outlet_now;
        }

        let host_inlet_water = sum_liquid(&host.world, LiquidType::Water, 18..=21, 33..=35);
        let host_outlet_water = sum_liquid(&host.world, LiquidType::Water, 65..=68, 33..=35);
        assert_eq!(host_inlet_water + host_outlet_water, total_water_before);
        assert!(host_inlet_water < total_water_before);
        assert!(host_outlet_water > 0);

        // Stream settled affected chunks to the TCP guest and verify exact match.
        let mut guest_synced = false;
        for _ in 0..180 {
            host.update_network();
            guest.update_network();
            let guest_inlet = sum_liquid(&guest.world, LiquidType::Water, 18..=21, 33..=35);
            let guest_outlet = sum_liquid(&guest.world, LiquidType::Water, 65..=68, 33..=35);
            let guest_lava = sum_liquid(&guest.world, LiquidType::Lava, 74..=77, 33..=35);
            if guest_inlet == host_inlet_water
                && guest_outlet == host_outlet_water
                && guest_lava == total_lava_before
            {
                guest_synced = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert!(
            guest_synced,
            "guest did not receive updated multi-chunk pump liquids"
        );
        assert_eq!(
            guest.world.get_tile(inlet).unwrap().tile_id,
            TILE_INLET_PUMP
        );
        assert_eq!(
            guest.world.get_tile(outlet).unwrap().tile_id,
            TILE_OUTLET_PUMP
        );

        // Save host world to `.wld` and reload into a fresh EngineState.
        let path = host.save_progress().unwrap();
        let saved = WorldStorage::load_full_from_file(&path).unwrap();
        let mut resumed = arena_with_width(128);
        resumed.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        resumed.install_loaded_world(saved, path);

        for dy in 0..2 {
            for dx in 0..2 {
                let in_tile = resumed
                    .world
                    .get_tile(TilePos::new(inlet.x + dx, inlet.y + dy))
                    .unwrap();
                assert!(in_tile.is_active());
                assert_eq!(in_tile.tile_id, TILE_INLET_PUMP);
                assert_eq!(in_tile.frame_x, (dx * 18) as i16);
                assert_eq!(in_tile.frame_y, (dy * 18) as i16);

                let out_tile = resumed
                    .world
                    .get_tile(TilePos::new(outlet.x + dx, outlet.y + dy))
                    .unwrap();
                assert!(out_tile.is_active());
                assert_eq!(out_tile.tile_id, TILE_OUTLET_PUMP);
                assert_eq!(out_tile.frame_x, (dx * 18) as i16);
                assert_eq!(out_tile.frame_y, (dy * 18) as i16);
            }
        }
        assert_eq!(
            sum_liquid(&resumed.world, LiquidType::Water, 0..=127, 0..=63),
            total_water_before
        );
        assert_eq!(
            sum_liquid(&resumed.world, LiquidType::Water, 18..=21, 33..=35),
            host_inlet_water
        );
        assert_eq!(
            sum_liquid(&resumed.world, LiquidType::Water, 65..=68, 33..=35),
            host_outlet_water
        );
        assert_eq!(
            sum_liquid(&resumed.world, LiquidType::Lava, 74..=77, 33..=35),
            total_lava_before
        );

        guest.end_multiplayer();
        host.end_multiplayer();
    }

    #[test]
    fn coop_host_bobber_replicates_to_guest_and_guest_uses_pool_biome_with_multiple_lines() {
        use terraria_core::prelude::LiquidType;
        use terraria_world::fishing::item_ids::{
            ALL_CATCH_IDS, ARMORED_CAVEFISH, BRAMBLE_CRATE, DOUBLE_COD, JUNGLE_CRATE, NEON_TETRA,
            RED_SNAPPER, SALMON, SPECULAR_FISH, TROUT, TUNA, VARIEGATED_LARDFISH,
        };

        const GOLDEN_ROD: ItemId = ItemId(2294);
        const MASTER_BAIT: ItemId = ItemId(2676);
        const FOREST_ONLY_CATCHES: [u16; 6] = [
            TROUT,
            SALMON,
            TUNA,
            RED_SNAPPER,
            ARMORED_CAVEFISH,
            SPECULAR_FISH,
        ];
        const JUNGLE_ONLY_CATCHES: [u16; 5] = [
            NEON_TETRA,
            VARIEGATED_LARDFISH,
            DOUBLE_COD,
            JUNGLE_CRATE,
            BRAMBLE_CRATE,
        ];

        fn caught_count(inventory: &Inventory) -> i32 {
            ALL_CATCH_IDS
                .iter()
                .map(|&id| inventory.count_item(ItemId(i32::from(id))))
                .sum()
        }

        let mut host = arena_with_width(256);
        host.player.name = "Host".into();
        host.current_biome = BiomeType::Forest;
        host.player.inventory = Inventory::new();
        host.player.inventory.slots[0] = Item::new(GOLDEN_ROD, 1);
        host.player.inventory.ammo[0] = Item::new(MASTER_BAIT, 25);

        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);

        // Forest pool near host spawn (x=16): 24x8 = 192 tiles.
        for x in 20..44 {
            host.world.set_tile(TilePos::new(x, FLOOR_Y), Tile::EMPTY);
            for y in (FLOOR_Y + 1)..(FLOOR_Y + 9) {
                host.world.set_tile(TilePos::new(x, y), water);
            }
        }
        let host_pool_target = TilePos::new(23, FLOOR_Y + 1);

        // Remote Jungle biome (>84 tiles away from Forest pool) with a 30x10 = 300-tile pool.
        let mut jungle_grass = Tile::EMPTY;
        jungle_grass.set_active(true);
        jungle_grass.tile_id = 60;
        for x in 140..210 {
            for y in FLOOR_Y..64 {
                host.world.set_tile(TilePos::new(x, y), jungle_grass);
            }
        }
        for x in 170..200 {
            host.world.set_tile(TilePos::new(x, FLOOR_Y), Tile::EMPTY);
            for y in (FLOOR_Y + 1)..(FLOOR_Y + 11) {
                host.world.set_tile(TilePos::new(x, y), water);
            }
        }
        let jungle_pool_target = TilePos::new(174, FLOOR_Y + 1);

        assert_eq!(
            detect_biome(
                &host.world,
                host_pool_target,
                host.world_header.surface_layer,
                host.world_header.rock_layer,
            ),
            BiomeType::Forest
        );
        assert_eq!(
            detect_biome(
                &host.world,
                jungle_pool_target,
                host.world_header.surface_layer,
                host.world_header.rock_layer,
            ),
            BiomeType::Jungle
        );

        let mut server = host.make_host();
        let address = server.bind_tcp("127.0.0.1:0").unwrap().to_string();
        host.net_server = Some(server);

        let mut guest1 = arena();
        guest1.player.name = "JungleGuest".into();
        guest1.net_client = Some(NetClient::connect_tcp(&address, &guest1.player.name).unwrap());

        let mut guest2 = arena();
        guest2.player.name = "ObserverGuest".into();
        guest2.net_client = Some(NetClient::connect_tcp(&address, &guest2.player.name).unwrap());

        for _ in 0..180 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            if guest1.guest_has_terrain()
                && guest2.guest_has_terrain()
                && host.remote_players.len() == 2
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert!(guest1.guest_has_terrain() && guest2.guest_has_terrain());
        let guest1_id = guest1.net_client.as_ref().unwrap().player_id().unwrap();
        let guest2_id = guest2.net_client.as_ref().unwrap().player_id().unwrap();
        assert_ne!(multiplayer::HOST_PLAYER_ID, guest1_id);
        assert_ne!(multiplayer::HOST_PLAYER_ID, guest2_id);

        // Phase 1: Host casts in Forest -> both guests observe active -> ready -> cleared.
        host.use_fishing_pole(host_pool_target, GOLDEN_ROD, 50, 1);
        assert!(host
            .coop_bobber(multiplayer::HOST_PLAYER_ID)
            .is_some_and(|(_, biting)| !biting));

        let mut host_cast_replicated = false;
        for _ in 0..120 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            if guest1
                .coop_bobber(multiplayer::HOST_PLAYER_ID)
                .is_some_and(|(_, biting)| !biting)
                && guest2
                    .coop_bobber(multiplayer::HOST_PLAYER_ID)
                    .is_some_and(|(_, biting)| !biting)
            {
                host_cast_replicated = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            host_cast_replicated,
            "both guests must observe the host's active bobber"
        );
        assert!(guest1.fishing_line().is_none());
        assert!(guest2.fishing_line().is_none());

        host.advance_fishing(91);
        assert!(host
            .coop_bobber(multiplayer::HOST_PLAYER_ID)
            .is_some_and(|(_, biting)| biting));

        let mut host_bite_replicated = false;
        for _ in 0..120 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            if guest1
                .coop_bobber(multiplayer::HOST_PLAYER_ID)
                .is_some_and(|(_, biting)| biting)
                && guest2
                    .coop_bobber(multiplayer::HOST_PLAYER_ID)
                    .is_some_and(|(_, biting)| biting)
            {
                host_bite_replicated = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            host_bite_replicated,
            "both guests must observe the host's bite-ready bobber state"
        );

        host.use_fishing_pole(host_pool_target, GOLDEN_ROD, 50, 92);
        assert!(host.fishing_line().is_none());
        assert!(host.coop_bobber(multiplayer::HOST_PLAYER_ID).is_none());

        let mut host_clear_replicated = false;
        for _ in 0..120 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            if guest1.coop_bobber(multiplayer::HOST_PLAYER_ID).is_none()
                && guest2.coop_bobber(multiplayer::HOST_PLAYER_ID).is_none()
            {
                host_clear_replicated = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            host_clear_replicated,
            "both guests must clear the host's bobber after host reels in"
        );

        // Phase 2: Teleport guest1 to the Jungle pool, equip gear, cast simultaneously with host,
        // and verify late-joining guest receives BOTH active lines.
        assert!(host.teleport_remote_player(guest1_id, TilePos::new(166, FLOOR_Y)));
        let mut guest1_in_jungle = false;
        for _ in 0..180 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            let gx = WorldPos(guest1.player.center()).to_tile_pos().x;
            if (165..=169).contains(&gx) && guest1.guest_has_terrain() {
                guest1_in_jungle = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        assert!(
            guest1_in_jungle,
            "guest1 must reach the Jungle fishing pool"
        );

        let drop_pos = WorldPos(guest1.player.center() - Vec2::splat(8.0));
        for item in [Item::new(GOLDEN_ROD, 1), Item::new(MASTER_BAIT, 25)] {
            host.entities.spawn_dropped_item(item, drop_pos, Vec2::ZERO);
            host.entities.items.last_mut().unwrap().pickup_delay_ticks = 0;
        }
        for _ in 0..120 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            if guest1.player.inventory.count_item(GOLDEN_ROD) == 1
                && guest1.player.inventory.count_item(MASTER_BAIT) == 25
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(guest1.player.inventory.count_item(GOLDEN_ROD), 1);
        assert_eq!(guest1.player.inventory.count_item(MASTER_BAIT), 25);

        let rod_slot = guest1
            .player
            .inventory
            .slots
            .iter()
            .take(10)
            .position(|item| item.id == GOLDEN_ROD)
            .expect("guest1 rod must occupy a hotbar slot");
        guest1.player.inventory.select_slot(rod_slot);

        let mut guest1_camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        guest1_camera.position = guest1.player.body.position;
        let mut guest1_input = InputState {
            mouse_left: true,
            cursor_screen_pos: guest1_camera.world_to_screen(jungle_pool_target.to_world_center()),
            ..Default::default()
        };

        // Host casts in Forest while guest1 casts in Jungle simultaneously.
        host.use_fishing_pole(host_pool_target, GOLDEN_ROD, 50, 200);
        host.advance_fishing(290);
        guest1.send_guest_action(&mut guest1_input, &guest1_camera);

        let mut both_lines_visible = false;
        for _ in 0..120 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            if host
                .coop_bobber(multiplayer::HOST_PLAYER_ID)
                .is_some_and(|(_, biting)| biting)
                && host.coop_bobber(guest1_id).is_some()
                && guest1
                    .coop_bobber(multiplayer::HOST_PLAYER_ID)
                    .is_some_and(|(_, biting)| biting)
                && guest1.coop_fishing_line().is_some()
                && guest2
                    .coop_bobber(multiplayer::HOST_PLAYER_ID)
                    .is_some_and(|(_, biting)| biting)
                && guest2.coop_bobber(guest1_id).is_some()
            {
                both_lines_visible = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            both_lines_visible,
            "host and guest1 bobbers must coexist and replicate simultaneously"
        );
        let (host_bobber_pos, _) = guest2.coop_bobber(multiplayer::HOST_PLAYER_ID).unwrap();
        let (guest1_bobber_pos, _) = guest2.coop_bobber(guest1_id).unwrap();
        assert!(host_bobber_pos.x() < 50.0 * TILE_SIZE);
        assert!(guest1_bobber_pos.x() > 160.0 * TILE_SIZE);

        // Late-joining guest must immediately receive both the host's and guest1's active bobbers.
        let mut late_guest = arena();
        late_guest.player.name = "LateJoiner".into();
        late_guest.net_client =
            Some(NetClient::connect_tcp(&address, &late_guest.player.name).unwrap());
        let mut late_synced = false;
        for _ in 0..180 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            late_guest.update_network();
            if late_guest.guest_has_terrain()
                && late_guest
                    .coop_bobber(multiplayer::HOST_PLAYER_ID)
                    .is_some_and(|(_, biting)| biting)
                && late_guest.coop_bobber(guest1_id).is_some()
            {
                late_synced = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            late_synced,
            "late-joining guest must receive both host and active guest bobbers"
        );
        assert!(late_guest.coop_fishing_line().is_none());

        // Clearing host's line must not clear guest1's active line on any peer.
        host.use_fishing_pole(host_pool_target, GOLDEN_ROD, 50, 291);
        let mut host_cleared_only = false;
        for _ in 0..120 {
            host.update_network();
            guest1.update_network();
            guest2.update_network();
            late_guest.update_network();
            if guest1.coop_bobber(multiplayer::HOST_PLAYER_ID).is_none()
                && late_guest
                    .coop_bobber(multiplayer::HOST_PLAYER_ID)
                    .is_none()
                && guest1.coop_fishing_line().is_some()
                && late_guest.coop_bobber(guest1_id).is_some()
            {
                host_cleared_only = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            host_cleared_only,
            "reeling in the host's line must preserve guest1's active bobber"
        );

        // Phase 3: Guest1 reels catches from the Jungle pool while host stays in Forest.
        assert_eq!(host.current_biome, BiomeType::Forest);
        let mut caught_jungle_exclusive = false;
        for attempt in 0..12 {
            if attempt > 0 {
                guest1_input.mouse_left = false;
                guest1.send_guest_action(&mut guest1_input, &guest1_camera);
                guest1_input.mouse_left = true;
                guest1.send_guest_action(&mut guest1_input, &guest1_camera);
                let mut cast_active = false;
                for _ in 0..120 {
                    host.update_network();
                    guest1.update_network();
                    guest2.update_network();
                    late_guest.update_network();
                    if guest1.coop_fishing_line().is_some() {
                        cast_active = true;
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                assert!(
                    cast_active,
                    "guest1 attempt {attempt} cast did not activate"
                );
            }

            guest1_input.mouse_left = false;
            guest1.send_guest_action(&mut guest1_input, &guest1_camera);
            let mut bite_ready = false;
            for _ in 0..200 {
                host.update_network();
                guest1.update_network();
                guest2.update_network();
                late_guest.update_network();
                if guest1.coop_fishing_line().is_some_and(|(_, biting)| biting) {
                    bite_ready = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(bite_ready, "guest1 attempt {attempt} did not reach bite");

            let before_catches = caught_count(&guest1.player.inventory);
            guest1_input.mouse_left = true;
            guest1.send_guest_action(&mut guest1_input, &guest1_camera);
            let mut reeled = false;
            for _ in 0..120 {
                host.update_network();
                guest1.update_network();
                guest2.update_network();
                late_guest.update_network();
                if guest1.coop_fishing_line().is_none()
                    && caught_count(&guest1.player.inventory) == before_catches + 1
                {
                    reeled = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(reeled, "guest1 attempt {attempt} did not deliver catch");

            for forest_id in FOREST_ONLY_CATCHES {
                assert_eq!(
                    guest1
                        .player
                        .inventory
                        .count_item(ItemId(i32::from(forest_id))),
                    0,
                    "guest fishing in Jungle must never roll Forest-only fish {forest_id}"
                );
            }
            if JUNGLE_ONLY_CATCHES
                .iter()
                .any(|&id| guest1.player.inventory.count_item(ItemId(i32::from(id))) > 0)
            {
                caught_jungle_exclusive = true;
                break;
            }
        }
        assert!(
            caught_jungle_exclusive,
            "guest fishing in Jungle pool must roll Jungle-biome catches even while host is in Forest"
        );

        late_guest.end_multiplayer();
        guest2.end_multiplayer();
        guest1.end_multiplayer();
        host.end_multiplayer();
    }

    #[test]
    fn coop_three_player_lifecycle_disconnect_reconnect_and_host_restart_persistence() {
        let dir = tempfile::tempdir().expect("tempdir");
        let host_root = dir.path().join("host_profile");
        let g1_root = dir.path().join("guest1_profile");
        let g2_root = dir.path().join("guest2_profile");

        let mut host = arena_with_width(128);
        host.profiles = frontend::ProfileStore::new(host_root.clone());
        host.world_header.world_name = "TriLifecycleWorld".into();
        host.world_header.world_id = 77_301;
        host.world_header.unique_id = [0x31; 16];
        host.original_world_path = None;
        host.use_owned_destination(host.world_header.unique_id);
        let hosted_world_path = host.save_progress().expect("save initial hosted world");
        host.loaded_world_path = Some(hosted_world_path.clone());
        host.player.name = "HostAlpha".into();

        let mut srv = host.make_host_with_password(Some("tri-secret".into()));
        let addr = srv.bind_tcp("127.0.0.1:0").expect("bind host").to_string();
        host.net_server = Some(srv);

        let connect_guest = |name: &str, profile: std::path::PathBuf, host_addr: &str| {
            let mut g = EngineState::with_world(16, 30, WorldMap::new_sparse(128, 64));
            g.profiles = frontend::ProfileStore::new(profile);
            g.player.name = name.into();
            g.net_client = Some(
                g.connect_as_guest_with_password(host_addr, "tri-secret")
                    .expect("guest connect"),
            );
            g
        };

        let mut g1 = connect_guest("GuestOne", g1_root.clone(), &addr);
        let mut g2 = connect_guest("GuestTwo", g2_root.clone(), &addr);

        for _ in 0..160 {
            host.update_network();
            g1.update_network();
            g2.update_network();
            if g1.guest_has_terrain()
                && g2.guest_has_terrain()
                && host.remote_players.len() == 2
                && !g1.remote_players.is_empty()
                && !g2.remote_players.is_empty()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(host.remote_players.len(), 2, "Host must see both guests");
        assert!(g1.guest_has_terrain() && g2.guest_has_terrain());

        // Gameplay: Guest 1 mines a real Stone tile at (15, FLOOR_Y) so its earned inventory & world edit persist!
        let g1_mine_target = TilePos::new(15, FLOOR_Y);
        let mut stone_tile = Tile::EMPTY;
        stone_tile.set_active(true);
        stone_tile.tile_id = 1; // Stone Block -> drops ItemId::STONE_BLOCK (3)
        host.world.set_tile(g1_mine_target, stone_tile);
        let stone_before = g1.player.inventory.count_item(ItemId::STONE_BLOCK);
        let g1_cam = Camera2D {
            position: g1.player.body.position,
            viewport_size: Vec2::new(1280.0, 720.0),
            zoom: 1.0,
        };
        let mut g1_input = InputState {
            cursor_screen_pos: g1_cam.world_to_screen(g1_mine_target.to_world_center()),
            mouse_left: true,
            ..Default::default()
        };
        g1.player.inventory.select_slot(0); // Copper Pickaxe
        for _ in 0..100 {
            g1.send_guest_action(&mut g1_input, &g1_cam);
            host.update_network();
            g1.update_network();
            g2.update_network();
            if g1.player.inventory.count_item(ItemId::STONE_BLOCK) > stone_before {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let g1_stone_after = g1.player.inventory.count_item(ItemId::STONE_BLOCK);
        assert!(
            g1_stone_after > stone_before,
            "Host must grant Guest 1 Stone Block from mining (before={stone_before}, after={g1_stone_after})"
        );

        // Guest 1 disconnects cleanly while Guest 2 stays connected and mines a real floor tile!
        g1.end_multiplayer();
        for _ in 0..60 {
            host.update_network();
            g2.update_network();
            if host.remote_players.len() == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(
            host.remote_players.len(),
            1,
            "Guest 2 must stay connected after Guest 1 leaves"
        );

        // Guest 2 mines a tile at (18, FLOOR_Y) while Guest 1 is offline.
        let mine_target = TilePos::new(18, FLOOR_Y);
        assert!(host.world.get_tile(mine_target).unwrap().is_active());
        let g2_cam = Camera2D {
            position: g2.player.body.position,
            viewport_size: Vec2::new(1280.0, 720.0),
            zoom: 1.0,
        };
        let mut g2_input = InputState {
            cursor_screen_pos: g2_cam.world_to_screen(mine_target.to_world_center()),
            mouse_left: true,
            ..Default::default()
        };
        g2.player.inventory.select_slot(0); // Copper Pickaxe
        for _ in 0..80 {
            g2.send_guest_action(&mut g2_input, &g2_cam);
            host.update_network();
            g2.update_network();
            if !host.world.get_tile(mine_target).unwrap().is_active() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            !host.world.get_tile(mine_target).unwrap().is_active(),
            "Guest 2 must be able to mine terrain while Guest 1 is disconnected"
        );

        // Guest 1 reconnects to the still-running Host -> recovers inventory & sees Guest 2's mined tile!
        let mut g1_rejoined = connect_guest("GuestOne", g1_root.clone(), &addr);
        for _ in 0..160 {
            host.update_network();
            g1_rejoined.update_network();
            g2.update_network();
            if g1_rejoined.guest_has_terrain()
                && g1_rejoined.player.inventory.count_item(ItemId::STONE_BLOCK) == g1_stone_after
                && !g1_rejoined
                    .world
                    .get_tile(mine_target)
                    .is_some_and(|t| t.is_active())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(
            g1_rejoined.player.inventory.count_item(ItemId::STONE_BLOCK),
            g1_stone_after,
            "Reconnected Guest 1 must recover persisted inventory"
        );
        assert!(
            !g1_rejoined
                .world
                .get_tile(mine_target)
                .is_some_and(|t| t.is_active()),
            "Reconnected Guest 1 must observe Guest 2's terrain edit"
        );

        // Host saves & shuts down, then restarts from the exact saved hosted world file!
        g1_rejoined.end_multiplayer();
        g2.end_multiplayer();
        for _ in 0..40 {
            host.update_network();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        host.save_progress()
            .expect("save hosted world before restart");
        host.end_multiplayer();

        let mut host_restarted = EngineState::new(16, 30);
        host_restarted.profiles = frontend::ProfileStore::new(host_root);
        let reloaded = WorldStorage::load_full_from_file(&hosted_world_path)
            .expect("reload hosted world after restart");
        host_restarted.original_world_path = None;
        host_restarted.save_world_path = hosted_world_path.clone();
        host_restarted.install_loaded_world(reloaded, hosted_world_path);
        assert_eq!(host_restarted.world_header.world_name, "TriLifecycleWorld");
        assert_eq!(host_restarted.world_header.world_id, 77_301);
        assert!(
            !host_restarted
                .world
                .get_tile(mine_target)
                .is_some_and(|t| t.is_active()),
            "Mined terrain must persist across host restart"
        );

        let mut srv2 = host_restarted.make_host_with_password(Some("tri-secret".into()));
        let addr2 = srv2
            .bind_tcp(&addr)
            .expect("rebind host on same address")
            .to_string();
        host_restarted.net_server = Some(srv2);

        let mut g1_after = connect_guest("GuestOne", g1_root.clone(), &addr2);
        let mut g2_after = connect_guest("GuestTwo", g2_root.clone(), &addr2);
        for _ in 0..160 {
            host_restarted.update_network();
            g1_after.update_network();
            g2_after.update_network();
            if g1_after.guest_has_terrain()
                && g2_after.guest_has_terrain()
                && g1_after.player.inventory.count_item(ItemId::STONE_BLOCK) == g1_stone_after
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(
            g1_after.player.inventory.count_item(ItemId::STONE_BLOCK),
            g1_stone_after,
            "Guest 1 inventory must persist across host restart"
        );
        assert!(
            !g2_after
                .world
                .get_tile(mine_target)
                .is_some_and(|t| t.is_active()),
            "Guest 2 must see persisted mined terrain after host restart"
        );

        // Verify zero stray .wld files were ever created in either guest's profile directory.
        for g_dir in [&g1_root, &g2_root] {
            let worlds_dir = g_dir.join("Worlds");
            if worlds_dir.exists() {
                assert_eq!(
                    std::fs::read_dir(&worlds_dir).unwrap().count(),
                    0,
                    "Guest profile {:?} must contain zero local .wld files",
                    g_dir
                );
            }
        }

        g1_after.end_multiplayer();
        g2_after.end_multiplayer();
        host_restarted.end_multiplayer();
    }
}
