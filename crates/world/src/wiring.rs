//! 4-Color Wire Network, Signal Propagation & Mechanism Activation.
//!
//! Vanilla Terraria v1.4.5.0 parity for:
//! - 4 distinct wire channels: Red (0b0001), Green (0b0010), Blue (0b0100), Yellow (0b1000).
//! - BFS breadth-first search signal propagation across connected wires of matching color.
//! - Triggers: Switches (Tile 136), Levers (Tile 132), Pressure Plates (Tile 135), Timers (Tile 144).
//! - Mechanisms:
//!   - Actuators: Toggles `TileFlags::IN_ACTIVE` on foreground blocks (ghosting/making passable).
//!   - Dart Traps (Tile 137): Fires poison dart, super dart, flame, spiky ball, or spear with direction & cooldown.
//!   - Explosives (Tile 141): Detonates 10-tile radius blast, respecting terrain blast rules.
//!   - Boulders (Tile 138): Releases 2x2 boulder from resting state.
//!   - Teleporters (Tile 235): Links paired teleporter pads on the same wire circuit.
//!   - Doors (Tile 10/11): Toggles open/closed state.
//!   - Torches (Tile 4): Toggles lit/unlit state.
//!   - Inlet & Outlet Pumps (Tiles 142/143): Transfers liquid volume-conservingly between linked 2x2 pumps.

use crate::tile::Tile;
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use terraria_core::prelude::{TilePos, CHUNK_SIZE};

/// Tile ID for the 2x2 Inlet Pump mechanism.
pub const TILE_INLET_PUMP: u16 = 142;
/// Tile ID for the 2x2 Outlet Pump mechanism.
pub const TILE_OUTLET_PUMP: u16 = 143;

const PUMP_OFFSETS: [(i32, i32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

/// The four distinct wire colors in Terraria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WireColor {
    Red,
    Green,
    Blue,
    Yellow,
}

impl WireColor {
    pub const ALL: [WireColor; 4] = [
        WireColor::Red,
        WireColor::Green,
        WireColor::Blue,
        WireColor::Yellow,
    ];

    #[inline]
    pub const fn mask(self) -> u8 {
        match self {
            Self::Red => 0b0001,
            Self::Green => 0b0010,
            Self::Blue => 0b0100,
            Self::Yellow => 0b1000,
        }
    }

    #[inline]
    pub const fn from_mask(mask: u8) -> Option<Self> {
        match mask {
            0b0001 => Some(Self::Red),
            0b0010 => Some(Self::Green),
            0b0100 => Some(Self::Blue),
            0b1000 => Some(Self::Yellow),
            _ => None,
        }
    }
}

/// Projectile trap styles identified by Tile 137 framing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrapType {
    Dart,
    SuperDart,
    Flame,
    SpikyBall,
    Spear,
}

impl TrapType {
    pub fn from_frame_y(frame_y: i16) -> Self {
        match frame_y / 18 {
            0 => Self::Dart,
            1 => Self::SuperDart,
            2 => Self::Flame,
            3 => Self::SpikyBall,
            4 => Self::Spear,
            _ => Self::Dart,
        }
    }

    pub fn cooldown_ticks(self) -> u32 {
        match self {
            Self::Dart => 200,      // ~3.33 seconds at 60 fps
            Self::SuperDart => 200, // ~3.33 seconds
            Self::Flame => 180,     // 3.00 seconds
            Self::SpikyBall => 300, // 5.00 seconds
            Self::Spear => 90,      // 1.50 seconds
        }
    }

    pub fn damage(self) -> i32 {
        match self {
            Self::Dart => 40,
            Self::SuperDart => 70,
            Self::Flame => 80,
            Self::SpikyBall => 75,
            Self::Spear => 90,
        }
    }

    pub fn projectile_id(self) -> i32 {
        match self {
            Self::Dart => 10,      // Poison Dart
            Self::SuperDart => 98, // Super Poison Dart
            Self::Flame => 188,    // Flame Trap
            Self::SpikyBall => 99, // Spiky Ball
            Self::Spear => 100,    // Spear Trap
        }
    }
}

/// Timer frequency styles for Tile 144.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TimerInterval {
    QuarterSecond,
    HalfSecond,
    OneSecond,
    ThreeSecond,
    FiveSecond,
}

impl TimerInterval {
    pub fn from_frame_y(frame_y: i16) -> Self {
        match frame_y / 18 {
            0 => Self::OneSecond,
            1 => Self::ThreeSecond,
            2 => Self::FiveSecond,
            3 => Self::HalfSecond,
            4 => Self::QuarterSecond,
            _ => Self::OneSecond,
        }
    }

    pub fn ticks(self) -> u32 {
        match self {
            Self::QuarterSecond => 15,
            Self::HalfSecond => 30,
            Self::OneSecond => 60,
            Self::ThreeSecond => 180,
            Self::FiveSecond => 300,
        }
    }
}

/// State tracking for an active ticking Timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerState {
    pub pos: TilePos,
    pub interval: TimerInterval,
    pub current_tick: u32,
    pub active: bool,
}

impl TimerState {
    pub fn new(pos: TilePos, frame_y: i16) -> Self {
        Self {
            pos,
            interval: TimerInterval::from_frame_y(frame_y),
            current_tick: 0,
            active: true,
        }
    }
}

/// Actions produced when a wire signal strikes a mechanism.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MechanismAction {
    /// Actuator toggled a block's solidity / in_active state.
    ActuatorToggled { pos: TilePos, in_active: bool },
    /// Dart Trap or other projectile trap fired.
    FireTrap {
        pos: TilePos,
        trap_type: TrapType,
        direction: (i8, i8),
        projectile_id: i32,
        damage: i32,
    },
    /// Explosives detonated, clearing terrain in radius.
    ExplosivesDetonated {
        pos: TilePos,
        radius: f32,
        damage: i32,
    },
    /// Boulder released from support.
    BoulderReleased { origin: TilePos },
    /// Teleporters activated, linking two pads.
    Teleport { from: TilePos, to: TilePos },
    /// Door toggled open or closed.
    DoorToggled { origin: TilePos, open: bool },
    /// Torch toggled on (lit) or off (unlit).
    TorchToggled { pos: TilePos, is_lit: bool },
    /// Timer toggled on or off.
    TimerToggled { pos: TilePos, active: bool },
    /// Switch or Lever toggled on or off.
    SwitchToggled { pos: TilePos, state: bool },
    /// Pressure plate stepped on / activated.
    PressurePlateActivated { pos: TilePos },
    /// Linked liquid pumps transferred liquid from an inlet pump to an outlet pump.
    PumpTransfer {
        inlet: TilePos,
        outlet: TilePos,
        transferred: u32,
    },
}

/// Manages wire signal propagation, mechanism activations, timers, and trap cooldowns.
#[derive(Debug, Clone, Default)]
pub struct WiringManager {
    /// Active registered timers ticking in the world.
    pub timers: HashMap<TilePos, TimerState>,
    /// Cooldown remaining for traps (in ticks).
    pub trap_cooldowns: HashMap<TilePos, u32>,
}

impl WiringManager {
    pub fn accepts_click(tile: Tile) -> bool {
        tile.is_active() && !tile.is_in_active() && matches!(tile.tile_id, 132 | 136 | 144)
    }

    pub fn interact(&mut self, world: &WorldMap, pos: TilePos) -> Vec<MechanismAction> {
        match world
            .get_tile(pos)
            .filter(|tile| Self::accepts_click(*tile))
        {
            Some(tile) if tile.tile_id == 144 => self.toggle_timer(world, pos),
            Some(_) => self.trigger_switch(world, pos),
            None => Vec::new(),
        }
    }

    pub fn new() -> Self {
        Self {
            timers: HashMap::new(),
            trap_cooldowns: HashMap::new(),
        }
    }

    /// Register timers marked on in an owned world, starting a new interval.
    pub fn restore_from_world(world: &WorldMap) -> Self {
        let mut wiring = Self::new();
        for (chunk_pos, chunk) in &world.chunks {
            let origin = chunk_pos.min_tile_pos();
            for (index, tile) in chunk.read().tiles.iter().enumerate() {
                if running_timer(*tile) {
                    let pos = TilePos::new(
                        origin.x + (index % CHUNK_SIZE) as i32,
                        origin.y + (index / CHUNK_SIZE) as i32,
                    );
                    if world.in_bounds(pos) {
                        wiring
                            .timers
                            .insert(pos, TimerState::new(pos, tile.frame_y));
                    }
                }
            }
        }
        wiring
    }

    /// Triggers a Switch (136) or Lever (132), toggling its visual frame and pulsing
    /// all connected wire channels present on its tile.
    pub fn trigger_switch(&mut self, world: &WorldMap, pos: TilePos) -> Vec<MechanismAction> {
        let mut actions = Vec::new();
        let Some(mut tile) = world.get_tile(pos).filter(|t| t.is_active()) else {
            return actions;
        };
        if matches!(tile.tile_id, 136 | 132) {
            tile.frame_x = if tile.frame_x == 0 { 18 } else { 0 };
            world.set_tile(pos, tile);
            actions.push(MechanismAction::SwitchToggled {
                pos,
                state: tile.frame_x > 0,
            });
            actions.extend(self.pulse_wire(world, pos, None));
        }
        actions
    }

    /// Triggers a Pressure Plate (135), emitting an activation event and pulsing
    /// all connected wire channels present on its tile.
    pub fn trigger_pressure_plate(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
    ) -> Vec<MechanismAction> {
        let mut actions = Vec::new();
        let Some(_tile) = world
            .get_tile(pos)
            .filter(|t| t.is_active() && t.tile_id == 135)
        else {
            return actions;
        };
        actions.push(MechanismAction::PressurePlateActivated { pos });
        let wire_pulse = self.pulse_wire(world, pos, None);
        actions.extend(wire_pulse);
        actions
    }

    /// Toggles a Timer (144) on or off via player interaction.
    pub fn toggle_timer(&mut self, world: &WorldMap, pos: TilePos) -> Vec<MechanismAction> {
        let mut actions = Vec::new();
        let Some(mut tile) = world
            .get_tile(pos)
            .filter(|t| t.is_active() && t.tile_id == 144)
        else {
            return actions;
        };
        let active = self.timers.remove(&pos).is_some();
        if active {
            tile.frame_x = 0;
        } else {
            tile.frame_x = 18;
            self.timers.insert(pos, TimerState::new(pos, tile.frame_y));
        }
        world.set_tile(pos, tile);
        actions.push(MechanismAction::TimerToggled {
            pos,
            active: !active,
        });
        actions
    }

    /// Ticks the wiring subsystem forward by `dt_ticks`, advancing timers and trap cooldowns.
    pub fn update(&mut self, world: &WorldMap, dt_ticks: u32) -> Vec<MechanismAction> {
        let mut actions = Vec::new();

        // Decrement trap cooldowns
        self.trap_cooldowns.retain(|_, cd| {
            *cd = cd.saturating_sub(dt_ticks);
            *cd > 0
        });

        // Advance active timers
        let mut ready_timers = Vec::new();
        self.timers.retain(|pos, timer| {
            let Some(tile) = world.get_tile(*pos).filter(|tile| running_timer(*tile)) else {
                return false;
            };
            if timer.interval != TimerInterval::from_frame_y(tile.frame_y) {
                return false;
            }
            if timer.active {
                let interval = timer.interval.ticks();
                let elapsed = timer.current_tick.saturating_add(dt_ticks);
                timer.current_tick = elapsed % interval;
                if elapsed >= interval {
                    ready_timers.push(*pos);
                }
            }
            true
        });

        ready_timers.sort_unstable_by_key(|pos| (pos.y, pos.x));
        for pos in ready_timers {
            if world.get_tile(pos).is_some_and(running_timer) {
                actions.extend(self.pulse_wire(world, pos, None));
            }
        }

        actions
    }

    /// Initiates a wire signal pulse starting at `trigger_pos`.
    ///
    /// If `color` is `Some(c)`, pulses that specific wire color.
    /// If `color` is `None`, pulses all wire colors present at `trigger_pos`.
    pub fn pulse_wire(
        &mut self,
        world: &WorldMap,
        trigger_pos: TilePos,
        color: Option<WireColor>,
    ) -> Vec<MechanismAction> {
        let mut actions = Vec::new();
        let Some(tile) = world.get_tile(trigger_pos) else {
            return actions;
        };

        if let Some(c) = color {
            if (tile.wire_flags & c.mask()) != 0 {
                actions.extend(self.pulse_wire_color(world, trigger_pos, c));
            }
        } else {
            for c in WireColor::ALL {
                if (tile.wire_flags & c.mask()) != 0 {
                    actions.extend(self.pulse_wire_color(world, trigger_pos, c));
                }
            }
        }

        actions
    }

    /// BFS signal propagation across connected wires of a specific `WireColor`.
    pub fn pulse_wire_color(
        &mut self,
        world: &WorldMap,
        start_pos: TilePos,
        color: WireColor,
    ) -> Vec<MechanismAction> {
        let mut actions = Vec::new();
        let mut visited: HashSet<TilePos> = HashSet::new();
        let mut queue: VecDeque<TilePos> = VecDeque::new();
        let mut activated_objects: HashSet<(u16, TilePos)> = HashSet::new();
        let mut teleporters: Vec<TilePos> = Vec::new();
        let mut inlet_pumps: HashSet<TilePos> = HashSet::new();
        let mut outlet_pumps: HashSet<TilePos> = HashSet::new();

        queue.push_back(start_pos);
        visited.insert(start_pos);

        while let Some(pos) = queue.pop_front() {
            let Some(mut tile) = world.get_tile(pos) else {
                continue;
            };

            // 1. Actuator toggle
            if tile.has_actuator() && tile.is_active() {
                let now_in_active = !tile.is_in_active();
                tile.set_in_active(now_in_active);
                world.set_tile(pos, tile);
                actions.push(MechanismAction::ActuatorToggled {
                    pos,
                    in_active: now_in_active,
                });
            }

            // 2. Tile mechanisms by ID
            if tile.is_active() {
                match tile.tile_id {
                    // Dart Trap / Projectile Traps
                    137 => {
                        let cd = self.trap_cooldowns.get(&pos).copied().unwrap_or(0);
                        if cd == 0 {
                            let direction = match tile.frame_x {
                                0 => (-1, 0),
                                18 => (1, 0),
                                36 => (0, 1),
                                54 => (0, -1),
                                _ => (-1, 0),
                            };
                            let trap_type = TrapType::from_frame_y(tile.frame_y);
                            self.trap_cooldowns.insert(pos, trap_type.cooldown_ticks());
                            actions.push(MechanismAction::FireTrap {
                                pos,
                                trap_type,
                                direction,
                                projectile_id: trap_type.projectile_id(),
                                damage: trap_type.damage(),
                            });
                        }
                    }
                    // Explosives
                    141 => {
                        if activated_objects.insert((141, pos)) {
                            let radius = 10.0f32;
                            let damage = 500;
                            let rad_i = radius as i32;
                            for dy in -rad_i..=rad_i {
                                for dx in -rad_i..=rad_i {
                                    if dx * dx + dy * dy <= rad_i * rad_i {
                                        let blast_pos = TilePos::new(pos.x + dx, pos.y + dy);
                                        if crate::explosives::can_explode_tile(
                                            world, blast_pos, false,
                                        ) {
                                            world.set_tile(blast_pos, Tile::EMPTY);
                                        }
                                    }
                                }
                            }
                            world.set_tile(pos, Tile::EMPTY);
                            actions.push(MechanismAction::ExplosivesDetonated {
                                pos,
                                radius,
                                damage,
                            });
                        }
                    }
                    // Boulder (2x2)
                    138 => {
                        let col = (tile.frame_x.max(0) / 18 % 2) as i32;
                        let row = (tile.frame_y.max(0) / 18 % 2) as i32;
                        let origin = TilePos::new(pos.x - col, pos.y - row);
                        if activated_objects.insert((138, origin)) {
                            for dy in 0..2 {
                                for dx in 0..2 {
                                    world.set_tile(
                                        TilePos::new(origin.x + dx, origin.y + dy),
                                        Tile::EMPTY,
                                    );
                                }
                            }
                            actions.push(MechanismAction::BoulderReleased { origin });
                        }
                    }
                    // Teleporter (3x1)
                    235 => {
                        let col = (tile.frame_x.max(0) / 18 % 3) as i32;
                        let origin = TilePos::new(pos.x - col, pos.y);
                        if !teleporters.contains(&origin) {
                            teleporters.push(origin);
                        }
                    }
                    // Closed Door (10, 1x3)
                    10 => {
                        let row = (tile.frame_y.max(0) / 18 % 3) as i32;
                        let origin = TilePos::new(pos.x, pos.y - row);
                        if activated_objects.insert((10, origin)) {
                            let opened = crate::doors::open(world, origin, 1)
                                || crate::doors::open(world, origin, -1);
                            if opened {
                                actions.push(MechanismAction::DoorToggled { origin, open: true });
                            }
                        }
                    }
                    // Open Door (11, 2x3)
                    11 => {
                        let left = pos.x - (i32::from(tile.frame_x.max(0)) % 36) / 18;
                        let top = pos.y - (i32::from(tile.frame_y.max(0)) / 18) % 3;
                        let origin = TilePos::new(left, top);
                        if activated_objects.insert((10, origin)) {
                            let closed = crate::doors::close(world, origin, &[]);
                            if closed {
                                actions.push(MechanismAction::DoorToggled {
                                    origin,
                                    open: false,
                                });
                            }
                        }
                    }
                    // Torch (4)
                    4 => {
                        if activated_objects.insert((4, pos)) {
                            let is_lit = tile.frame_x < 66;
                            if is_lit {
                                tile.frame_x += 66;
                            } else {
                                tile.frame_x = tile.frame_x.saturating_sub(66);
                            }
                            world.set_tile(pos, tile);
                            actions.push(MechanismAction::TorchToggled {
                                pos,
                                is_lit: !is_lit,
                            });
                        }
                    }
                    // Timer (144) toggled by external wire signal
                    144 if pos != start_pos && activated_objects.insert((144, pos)) => {
                        let active = tile.frame_x >= 18;
                        if active {
                            tile.frame_x = 0;
                            self.timers.remove(&pos);
                        } else {
                            tile.frame_x = 18;
                            self.timers.insert(pos, TimerState::new(pos, tile.frame_y));
                        }
                        world.set_tile(pos, tile);
                        actions.push(MechanismAction::TimerToggled {
                            pos,
                            active: !active,
                        });
                    }
                    // Inlet Pump (142, 2x2)
                    TILE_INLET_PUMP if !tile.is_in_active() => {
                        inlet_pumps.insert(pump_origin(pos, tile));
                    }
                    // Outlet Pump (143, 2x2)
                    TILE_OUTLET_PUMP if !tile.is_in_active() => {
                        outlet_pumps.insert(pump_origin(pos, tile));
                    }
                    _ => {}
                }
            }

            // 3. BFS neighbor propagation (cardinal directions)
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                let npos = TilePos::new(pos.x + dx, pos.y + dy);
                if world.in_bounds(npos) && visited.insert(npos) {
                    if let Some(ntile) = world.get_tile(npos) {
                        if (ntile.wire_flags & color.mask()) != 0 {
                            queue.push_back(npos);
                        }
                    }
                }
            }
        }

        // 4. Pair teleporters reached on this circuit
        if teleporters.len() >= 2 {
            for i in 0..(teleporters.len() - 1) {
                let a = teleporters[i];
                let b = teleporters[i + 1];
                actions.push(MechanismAction::Teleport { from: a, to: b });
                actions.push(MechanismAction::Teleport { from: b, to: a });
            }
        }

        // 5. Pair unique inlet and outlet pumps reached on this wire channel
        if !inlet_pumps.is_empty() && !outlet_pumps.is_empty() {
            let mut inlets: Vec<TilePos> = inlet_pumps.into_iter().collect();
            let mut outlets: Vec<TilePos> = outlet_pumps.into_iter().collect();
            inlets.sort_unstable_by_key(|p| (p.y, p.x));
            outlets.sort_unstable_by_key(|p| (p.y, p.x));

            for &inlet in &inlets {
                for &outlet in &outlets {
                    let transferred = execute_pump_transfer(world, inlet, outlet);
                    if transferred > 0 {
                        actions.push(MechanismAction::PumpTransfer {
                            inlet,
                            outlet,
                            transferred,
                        });
                    }
                }
            }
        }

        actions
    }
}

fn running_timer(tile: Tile) -> bool {
    tile.is_active() && tile.tile_id == 144 && tile.frame_x == 18
}

fn pump_origin(pos: TilePos, tile: Tile) -> TilePos {
    let col = (tile.frame_x.max(0) / 18 % 2) as i32;
    let row = (tile.frame_y.max(0) / 18 % 2) as i32;
    TilePos::new(pos.x - col, pos.y - row)
}

fn read_pump_cells(
    world: &WorldMap,
    origin: TilePos,
    expected_tile_id: u16,
) -> Option<[(TilePos, Tile); 4]> {
    let mut cells = [(TilePos::new(0, 0), Tile::EMPTY); 4];
    for (slot, (dx, dy)) in cells.iter_mut().zip(PUMP_OFFSETS) {
        let pos = TilePos::new(origin.x + dx, origin.y + dy);
        let tile = world.get_tile(pos)?;
        if !tile.is_active() || tile.is_in_active() || tile.tile_id != expected_tile_id {
            return None;
        }
        *slot = (pos, tile);
    }
    Some(cells)
}

/// Executes a deterministic, volume-conserving liquid transfer from a 2x2 Inlet Pump
/// (`TILE_INLET_PUMP`) to a 2x2 Outlet Pump (`TILE_OUTLET_PUMP`).
///
/// Returns the total liquid units transferred (`0` if either pump is missing/broken,
/// the inlet is empty, the outlet is full, or the outlet contains incompatible liquid).
pub fn execute_pump_transfer(world: &WorldMap, inlet: TilePos, outlet: TilePos) -> u32 {
    let Some(mut inlet_cells) = read_pump_cells(world, inlet, TILE_INLET_PUMP) else {
        return 0;
    };
    let Some(mut outlet_cells) = read_pump_cells(world, outlet, TILE_OUTLET_PUMP) else {
        return 0;
    };

    let Some(liquid_type) = inlet_cells.iter().find_map(|(_, tile)| {
        (tile.liquid_amount > 0 && tile.liquid_type != 0).then_some(tile.liquid_type)
    }) else {
        return 0;
    };

    let orig_inlet = inlet_cells;
    let orig_outlet = outlet_cells;
    let mut total_transferred: u32 = 0;

    for (_, in_tile) in &mut inlet_cells {
        if in_tile.liquid_amount == 0 || in_tile.liquid_type != liquid_type {
            continue;
        }
        for (_, out_tile) in &mut outlet_cells {
            if in_tile.liquid_amount == 0 {
                break;
            }
            let compatible = out_tile.liquid_amount == 0 || out_tile.liquid_type == liquid_type;
            if !compatible || out_tile.liquid_amount == u8::MAX {
                continue;
            }
            let space = u8::MAX - out_tile.liquid_amount;
            let moved = in_tile.liquid_amount.min(space);
            if moved > 0 {
                in_tile.liquid_amount -= moved;
                if in_tile.liquid_amount == 0 {
                    in_tile.liquid_type = 0;
                }
                out_tile.liquid_type = liquid_type;
                out_tile.liquid_amount += moved;
                total_transferred += u32::from(moved);
            }
        }
    }

    if total_transferred > 0 {
        for ((pos, tile), (_, orig)) in inlet_cells.iter().zip(orig_inlet.iter()) {
            if tile != orig {
                world.set_tile(*pos, *tile);
            }
        }
        for ((pos, tile), (_, orig)) in outlet_cells.iter().zip(orig_outlet.iter()) {
            if tile != orig {
                world.set_tile(*pos, *tile);
            }
        }
    }

    total_transferred
}

// ---------------------------------------------------------------------------
// Wire and Mechanism Placement Helpers
// ---------------------------------------------------------------------------

/// Places a wire of the given `color` on the tile at `pos`.
pub fn place_wire(world: &WorldMap, pos: TilePos, color: WireColor) -> bool {
    let Some(mut tile) = world.get_tile(pos) else {
        return false;
    };
    if (tile.wire_flags & color.mask()) != 0 {
        return false;
    }
    tile.wire_flags |= color.mask();
    world.set_tile(pos, tile)
}

/// Removes a wire of the given `color` from the tile at `pos`.
pub fn remove_wire(world: &WorldMap, pos: TilePos, color: WireColor) -> bool {
    let Some(mut tile) = world.get_tile(pos) else {
        return false;
    };
    if (tile.wire_flags & color.mask()) == 0 {
        return false;
    }
    tile.wire_flags &= !color.mask();
    world.set_tile(pos, tile)
}

/// Places an actuator on the tile at `pos`.
pub fn place_actuator(world: &WorldMap, pos: TilePos) -> bool {
    let Some(mut tile) = world.get_tile(pos) else {
        return false;
    };
    if tile.has_actuator() {
        return false;
    }
    tile.set_actuator(true);
    world.set_tile(pos, tile)
}

/// Removes an actuator from the tile at `pos`.
pub fn remove_actuator(world: &WorldMap, pos: TilePos) -> bool {
    let Some(mut tile) = world.get_tile(pos) else {
        return false;
    };
    if !tile.has_actuator() {
        return false;
    }
    tile.set_actuator(false);
    tile.set_in_active(false);
    world.set_tile(pos, tile)
}

/// Places a 1x1 Switch (Tile 136).
pub fn place_switch(world: &WorldMap, pos: TilePos) -> bool {
    let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
    tile.set_active(true);
    tile.tile_id = 136;
    tile.frame_x = 0;
    tile.frame_y = 0;
    world.set_tile(pos, tile)
}

/// Places a 1x1 Pressure Plate (Tile 135).
pub fn place_pressure_plate(world: &WorldMap, pos: TilePos) -> bool {
    let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
    tile.set_active(true);
    tile.tile_id = 135;
    tile.frame_x = 0;
    tile.frame_y = 0;
    world.set_tile(pos, tile)
}

/// Places a 1x1 Timer (Tile 144) configured with the given `interval`.
pub fn place_timer(world: &WorldMap, pos: TilePos, interval: TimerInterval) -> bool {
    let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
    tile.set_active(true);
    tile.tile_id = 144;
    tile.frame_x = 0;
    tile.frame_y = match interval {
        TimerInterval::OneSecond => 0,
        TimerInterval::ThreeSecond => 18,
        TimerInterval::FiveSecond => 36,
        TimerInterval::HalfSecond => 54,
        TimerInterval::QuarterSecond => 72,
    };
    world.set_tile(pos, tile)
}

/// Places a 1x1 Dart Trap (Tile 137) with direction and trap type.
/// `direction`: 0 = left, 1 = right, 2 = down, 3 = up.
pub fn place_dart_trap(world: &WorldMap, pos: TilePos, trap_type: TrapType, direction: u8) -> bool {
    let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
    tile.set_active(true);
    tile.tile_id = 137;
    tile.frame_x = match direction {
        0 => 0,
        1 => 18,
        2 => 36,
        _ => 54,
    };
    tile.frame_y = match trap_type {
        TrapType::Dart => 0,
        TrapType::SuperDart => 18,
        TrapType::Flame => 36,
        TrapType::SpikyBall => 54,
        TrapType::Spear => 72,
    };
    world.set_tile(pos, tile)
}

/// Places a 1x1 Explosives block (Tile 141).
pub fn place_explosives(world: &WorldMap, pos: TilePos) -> bool {
    let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
    tile.set_active(true);
    tile.tile_id = 141;
    tile.frame_x = 0;
    tile.frame_y = 0;
    world.set_tile(pos, tile)
}

/// Places a 2x2 Boulder (Tile 138) with top-left at `pos`.
pub fn place_boulder(world: &WorldMap, pos: TilePos) -> bool {
    for dy in 0..2 {
        for dx in 0..2 {
            let p = TilePos::new(pos.x + dx, pos.y + dy);
            let mut tile = world.get_tile(p).unwrap_or(Tile::EMPTY);
            tile.set_active(true);
            tile.tile_id = 138;
            tile.frame_x = (dx * 18) as i16;
            tile.frame_y = (dy * 18) as i16;
            world.set_tile(p, tile);
        }
    }
    true
}

/// Places a 3x1 Teleporter pad (Tile 235) with top-left at `pos`.
pub fn place_teleporter(world: &WorldMap, pos: TilePos) -> bool {
    for dx in 0..3 {
        let p = TilePos::new(pos.x + dx, pos.y);
        let mut tile = world.get_tile(p).unwrap_or(Tile::EMPTY);
        tile.set_active(true);
        tile.tile_id = 235;
        tile.frame_x = (dx * 18) as i16;
        tile.frame_y = 0;
        world.set_tile(p, tile);
    }
    true
}

fn place_pump(world: &WorldMap, origin: TilePos, tile_id: u16) -> bool {
    for (dx, dy) in PUMP_OFFSETS {
        let p = TilePos::new(origin.x + dx, origin.y + dy);
        if world.get_tile(p).is_none() {
            return false;
        }
    }
    for (dx, dy) in PUMP_OFFSETS {
        let p = TilePos::new(origin.x + dx, origin.y + dy);
        let mut tile = world.get_tile(p).unwrap_or(Tile::EMPTY);
        tile.set_active(true);
        tile.set_in_active(false);
        tile.tile_id = tile_id;
        tile.frame_x = (dx * 18) as i16;
        tile.frame_y = (dy * 18) as i16;
        if !world.set_tile(p, tile) {
            return false;
        }
    }
    true
}

/// Places a 2x2 Inlet Pump (`TILE_INLET_PUMP` = 142) with top-left at `origin`.
pub fn place_inlet_pump(world: &WorldMap, origin: TilePos) -> bool {
    place_pump(world, origin, TILE_INLET_PUMP)
}

/// Places a 2x2 Outlet Pump (`TILE_OUTLET_PUMP` = 143) with top-left at `origin`.
pub fn place_outlet_pump(world: &WorldMap, origin: TilePos) -> bool {
    place_pump(world, origin, TILE_OUTLET_PUMP)
}

// ---------------------------------------------------------------------------
// Logic Gates, Logic Sensors & Conveyor Belts (Terraria 1.3.1+ / 1.4.5.0)
// ---------------------------------------------------------------------------

/// Tile ID for Clockwise Conveyor Belt (pushes entities & items right, `+2.0` px/tick).
pub const TILE_CONVEYOR_BELT_CW: u16 = 421;
/// Tile ID for Counter-Clockwise Conveyor Belt (pushes entities & items left, `-2.0` px/tick).
pub const TILE_CONVEYOR_BELT_CCW: u16 = 422;

/// Boolean logic gate variants in Terraria (`TileID::LogicGate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicGateKind {
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Xnor,
}

/// Lamp states stacked vertically above a Terraria Logic Gate (`TileID::LogicGateLamp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicLampState {
    Off,
    On,
    Faulty,
}

/// Runtime state of a placed Logic Gate and its stacked input lamps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicGateNode {
    pub pos: TilePos,
    pub kind: LogicGateKind,
    pub lamps: Vec<LogicLampState>,
    pub last_output: bool,
}

impl LogicGateKind {
    /// Evaluates the deterministic truth table over non-faulty lamps.
    ///
    /// Matches vanilla Terraria rules, including `Xor` (`exactly 1 lamp On`) and
    /// `Xnor` (`not exactly 1 lamp On`).
    pub fn evaluate_lamps(self, lamps: &[LogicLampState]) -> bool {
        let total = lamps
            .iter()
            .filter(|&&l| l != LogicLampState::Faulty)
            .count();
        if total == 0 {
            return false;
        }
        let on_count = lamps.iter().filter(|&&l| l == LogicLampState::On).count();
        match self {
            Self::And => on_count == total,
            Self::Or => on_count >= 1,
            Self::Xor => on_count == 1,
            Self::Nand => on_count < total,
            Self::Nor => on_count == 0,
            Self::Xnor => on_count != 1,
        }
    }
}

/// Evaluates a Terraria Logic Gate node and returns `true` when it emits a wire pulse.
///
/// - **Faulty Lamp Gate**: if any lamp is [`LogicLampState::Faulty`], triggers probabilistically
///   with `P(fire) = on_lamps / total_non_faulty_lamps` (`rng_roll < P(fire)`).
/// - **Standard Gate**: computes the deterministic boolean output from [`LogicGateKind`] and emits
///   a wire pulse iff the output transitions from `node.last_output`.
pub fn evaluate_logic_gate(node: &mut LogicGateNode, rng_roll: f32) -> bool {
    let has_faulty = node.lamps.contains(&LogicLampState::Faulty);
    if has_faulty {
        let total_non_faulty = node
            .lamps
            .iter()
            .filter(|&&l| l != LogicLampState::Faulty)
            .count();
        if total_non_faulty == 0 {
            node.last_output = false;
            return false;
        }
        let on_lamps = node
            .lamps
            .iter()
            .filter(|&&l| l == LogicLampState::On)
            .count();
        let probability = on_lamps as f32 / total_non_faulty as f32;
        let fired = rng_roll.clamp(0.0, 1.0) < probability;
        node.last_output = fired;
        return fired;
    }

    let next_output = node.kind.evaluate_lamps(&node.lamps);
    let emitted_pulse = next_output != node.last_output;
    node.last_output = next_output;
    emitted_pulse
}

/// Terraria Logic Sensor variants (`TileID::LogicSensor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicSensorKind {
    Day,
    Night,
    PlayerAbove,
    Water,
    Lava,
    Honey,
    Liquid,
}

/// Environmental inputs sampled by [`evaluate_logic_sensor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LogicSensorContext {
    pub is_daytime: bool,
    pub player_above: bool,
    pub has_water: bool,
    pub has_lava: bool,
    pub has_honey: bool,
}

/// Evaluates whether a Terraria [`LogicSensorKind`] condition is currently active.
#[inline]
pub const fn evaluate_logic_sensor(kind: LogicSensorKind, ctx: &LogicSensorContext) -> bool {
    match kind {
        LogicSensorKind::Day => ctx.is_daytime,
        LogicSensorKind::Night => !ctx.is_daytime,
        LogicSensorKind::PlayerAbove => ctx.player_above,
        LogicSensorKind::Water => ctx.has_water,
        LogicSensorKind::Lava => ctx.has_lava,
        LogicSensorKind::Honey => ctx.has_honey,
        LogicSensorKind::Liquid => ctx.has_water || ctx.has_lava || ctx.has_honey,
    }
}

/// Returns horizontal conveyor belt push velocity in pixels/tick for `tile_id`.
///
/// - `421` (`TILE_CONVEYOR_BELT_CW`, Clockwise): `+2.0`
/// - `422` (`TILE_CONVEYOR_BELT_CCW`, Counter-Clockwise): `-2.0`
/// - Any other tile: `0.0`
#[inline]
pub const fn conveyor_belt_velocity(tile_id: u16) -> f32 {
    match tile_id {
        TILE_CONVEYOR_BELT_CW => 2.0,
        TILE_CONVEYOR_BELT_CCW => -2.0,
        _ => 0.0,
    }
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_color_wire_isolation() {
        let world = WorldMap::new(20, 20);
        let mut wiring = WiringManager::new();

        // Switch at (5, 5) connected via RED wire to Dart Trap 1 at (10, 5)
        place_switch(&world, TilePos::new(5, 5));
        place_dart_trap(&world, TilePos::new(10, 5), TrapType::Dart, 0);
        for x in 5..=10 {
            place_wire(&world, TilePos::new(x, 5), WireColor::Red);
        }

        // Switch at (5, 6) connected via GREEN wire to Dart Trap 2 at (10, 6)
        place_switch(&world, TilePos::new(5, 6));
        place_dart_trap(&world, TilePos::new(10, 6), TrapType::Flame, 1);
        for x in 5..=10 {
            place_wire(&world, TilePos::new(x, 6), WireColor::Green);
        }

        // Coexisting wires at (7, 5): has BOTH Red and Green wire
        place_wire(&world, TilePos::new(7, 5), WireColor::Green);

        // 1. Trigger Switch 1 (Red wire circuit)
        let actions = wiring.trigger_switch(&world, TilePos::new(5, 5));
        assert!(actions.contains(&MechanismAction::SwitchToggled {
            pos: TilePos::new(5, 5),
            state: true,
        }));
        assert!(
            actions.iter().any(|a| matches!(a, MechanismAction::FireTrap { pos, trap_type: TrapType::Dart, .. } if *pos == TilePos::new(10, 5))),
            "Dart Trap 1 on Red wire must fire"
        );
        assert!(
            !actions.iter().any(|a| matches!(a, MechanismAction::FireTrap { pos, .. } if *pos == TilePos::new(10, 6))),
            "Dart Trap 2 on Green wire must NOT fire from Red pulse"
        );

        // 2. Trigger Switch 2 (Green wire circuit)
        let actions2 = wiring.trigger_switch(&world, TilePos::new(5, 6));
        assert!(
            actions2.iter().any(|a| matches!(a, MechanismAction::FireTrap { pos, trap_type: TrapType::Flame, .. } if *pos == TilePos::new(10, 6))),
            "Dart Trap 2 on Green wire must fire"
        );
    }

    #[test]
    fn test_actuator_toggles_solidity_and_ghosted_state() {
        let world = WorldMap::new(10, 10);
        let mut wiring = WiringManager::new();

        let pos = TilePos::new(5, 5);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1; // Stone
        world.set_tile(pos, stone);

        place_actuator(&world, pos);
        place_wire(&world, pos, WireColor::Blue);

        // Initially stone block is active and solid
        assert!(world.get_tile(pos).unwrap().is_solid());
        assert!(!world.get_tile(pos).unwrap().is_in_active());

        // Signal Blue wire
        let actions = wiring.pulse_wire(&world, pos, Some(WireColor::Blue));
        assert_eq!(
            actions,
            vec![MechanismAction::ActuatorToggled {
                pos,
                in_active: true,
            }]
        );

        // Block is now in_active (ghosted / passable)
        let toggled = world.get_tile(pos).unwrap();
        assert!(toggled.is_in_active());
        assert!(!toggled.is_solid(), "Actuated block must not be solid");

        // Second pulse restores solidity
        let actions2 = wiring.pulse_wire(&world, pos, Some(WireColor::Blue));
        assert_eq!(
            actions2,
            vec![MechanismAction::ActuatorToggled {
                pos,
                in_active: false,
            }]
        );
        let restored = world.get_tile(pos).unwrap();
        assert!(!restored.is_in_active());
        assert!(
            restored.is_solid(),
            "De-actuated block must become solid again"
        );
    }

    #[test]
    fn test_timer_progression_and_ticking() {
        let world = WorldMap::new(20, 20);
        let mut wiring = WiringManager::new();

        let timer_pos = TilePos::new(5, 5);
        let trap_pos = TilePos::new(10, 5);
        place_timer(&world, timer_pos, TimerInterval::OneSecond); // 60 ticks
        place_dart_trap(&world, trap_pos, TrapType::Dart, 0);

        for x in 5..=10 {
            place_wire(&world, TilePos::new(x, 5), WireColor::Red);
        }

        // Toggle timer ON
        let tog = wiring.toggle_timer(&world, timer_pos);
        assert_eq!(
            tog,
            vec![MechanismAction::TimerToggled {
                pos: timer_pos,
                active: true,
            }]
        );
        assert!(wiring.timers.contains_key(&timer_pos));

        // Advance by 50 ticks (not ready yet: 50 < 60)
        let act1 = wiring.update(&world, 50);
        assert!(act1.is_empty());

        // Advance by remaining 10 ticks (reaches 60 -> pulses!)
        let act2 = wiring.update(&world, 10);
        assert!(
            act2.iter()
                .any(|a| matches!(a, MechanismAction::FireTrap { pos, .. } if *pos == trap_pos)),
            "Trap must fire when 1-second timer completes its cycle"
        );
    }

    #[test]
    fn test_trap_cooldown_prevents_rapid_fire() {
        let world = WorldMap::new(10, 10);
        let mut wiring = WiringManager::new();

        let trap_pos = TilePos::new(5, 5);
        place_dart_trap(&world, trap_pos, TrapType::SuperDart, 1);
        place_wire(&world, trap_pos, WireColor::Yellow);

        // 1. First trigger fires
        let act1 = wiring.pulse_wire(&world, trap_pos, Some(WireColor::Yellow));
        assert!(
            act1.iter().any(|a| matches!(a, MechanismAction::FireTrap { pos, trap_type: TrapType::SuperDart, .. } if *pos == trap_pos)),
            "First pulse must fire Super Dart Trap"
        );
        assert_eq!(wiring.trap_cooldowns.get(&trap_pos), Some(&200));

        // 2. Second trigger immediately fails due to cooldown
        let act2 = wiring.pulse_wire(&world, trap_pos, Some(WireColor::Yellow));
        assert!(act2.is_empty(), "Trap on cooldown must not fire");

        // 3. Advance time by 200 ticks
        wiring.update(&world, 200);
        assert_eq!(wiring.trap_cooldowns.get(&trap_pos), None);

        // 4. Third trigger succeeds again
        let act3 = wiring.pulse_wire(&world, trap_pos, Some(WireColor::Yellow));
        assert!(act3
            .iter()
            .any(|a| matches!(a, MechanismAction::FireTrap { pos, .. } if *pos == trap_pos)));
    }

    #[test]
    fn test_teleporter_pair_activation() {
        let world = WorldMap::new(40, 20);
        let mut wiring = WiringManager::new();

        let pad_a = TilePos::new(5, 10);
        let pad_b = TilePos::new(25, 10);
        place_teleporter(&world, pad_a);
        place_teleporter(&world, pad_b);

        // Connect pad A and pad B via Blue wire along y = 10
        for x in 5..=27 {
            place_wire(&world, TilePos::new(x, 10), WireColor::Blue);
        }

        // Pulse the circuit
        let actions = wiring.pulse_wire(&world, pad_a, Some(WireColor::Blue));
        assert!(actions.contains(&MechanismAction::Teleport {
            from: pad_a,
            to: pad_b,
        }));
        assert!(actions.contains(&MechanismAction::Teleport {
            from: pad_b,
            to: pad_a,
        }));
    }

    #[test]
    fn test_explosives_and_boulder_mechanisms() {
        let world = WorldMap::new(30, 30);
        let mut wiring = WiringManager::new();

        // 1. Explosives at (15, 15) surrounded by stone (1)
        for dy in -5..=5 {
            for dx in -5..=5 {
                let p = TilePos::new(15 + dx, 15 + dy);
                let mut stone = Tile::EMPTY;
                stone.set_active(true);
                stone.tile_id = 1;
                world.set_tile(p, stone);
            }
        }
        let exp_pos = TilePos::new(15, 15);
        place_explosives(&world, exp_pos);
        place_wire(&world, exp_pos, WireColor::Red);

        let exp_act = wiring.pulse_wire(&world, exp_pos, Some(WireColor::Red));
        assert!(exp_act.iter().any(
            |a| matches!(a, MechanismAction::ExplosivesDetonated { pos, .. } if *pos == exp_pos)
        ));
        assert!(!world.get_tile(exp_pos).unwrap().is_active());
        assert!(!world.get_tile(TilePos::new(16, 15)).unwrap().is_active());

        // 2. Boulder at (5, 5)
        let boulder_pos = TilePos::new(5, 5);
        place_boulder(&world, boulder_pos);
        place_wire(&world, boulder_pos, WireColor::Green);

        let bld_act = wiring.pulse_wire(&world, boulder_pos, Some(WireColor::Green));
        assert!(bld_act.contains(&MechanismAction::BoulderReleased {
            origin: boulder_pos
        }));
        for dy in 0..2 {
            for dx in 0..2 {
                assert!(!world
                    .get_tile(TilePos::new(5 + dx, 5 + dy))
                    .unwrap()
                    .is_active());
            }
        }
    }

    #[test]
    fn test_torch_and_door_toggling() {
        let world = WorldMap::new(20, 20);
        let mut wiring = WiringManager::new();

        // 1. Torch at (5, 5)
        let torch_pos = TilePos::new(5, 5);
        let mut torch = Tile::EMPTY;
        torch.set_active(true);
        torch.tile_id = 4;
        torch.frame_x = 0; // Lit
        world.set_tile(torch_pos, torch);
        place_wire(&world, torch_pos, WireColor::Red);

        // Pulse red wire -> turns OFF
        let act1 = wiring.pulse_wire(&world, torch_pos, Some(WireColor::Red));
        assert_eq!(
            act1,
            vec![MechanismAction::TorchToggled {
                pos: torch_pos,
                is_lit: false,
            }]
        );
        assert_eq!(world.get_tile(torch_pos).unwrap().frame_x, 66);

        // Pulse red wire again -> turns ON
        let act2 = wiring.pulse_wire(&world, torch_pos, Some(WireColor::Red));
        assert_eq!(
            act2,
            vec![MechanismAction::TorchToggled {
                pos: torch_pos,
                is_lit: true,
            }]
        );
        assert_eq!(world.get_tile(torch_pos).unwrap().frame_x, 0);

        // 2. Closed Door at (10, 5)
        let door_pos = TilePos::new(10, 5);
        for dy in 0..3 {
            let p = TilePos::new(10, 5 + dy);
            let mut d = Tile::EMPTY;
            d.set_active(true);
            d.tile_id = 10;
            d.frame_x = 0;
            d.frame_y = (dy * 18) as i16;
            world.set_tile(p, d);
            place_wire(&world, p, WireColor::Red);
        }

        // Pulse opens door
        let act3 = wiring.pulse_wire(&world, door_pos, Some(WireColor::Red));
        assert!(act3.contains(&MechanismAction::DoorToggled {
            origin: door_pos,
            open: true,
        }));
        assert_eq!(world.get_tile(door_pos).unwrap().tile_id, 11);
    }

    fn set_pump_liquid(
        world: &WorldMap,
        origin: TilePos,
        liquid: terraria_core::prelude::LiquidType,
        amounts: [u8; 4],
    ) {
        for ((dx, dy), amount) in PUMP_OFFSETS.into_iter().zip(amounts) {
            let p = TilePos::new(origin.x + dx, origin.y + dy);
            let mut tile = world.get_tile(p).unwrap();
            tile.set_liquid(liquid, amount);
            world.set_tile(p, tile);
        }
    }

    fn sum_pump_liquid(world: &WorldMap, origin: TilePos) -> u32 {
        PUMP_OFFSETS
            .into_iter()
            .map(|(dx, dy)| {
                let p = TilePos::new(origin.x + dx, origin.y + dy);
                u32::from(world.get_tile(p).unwrap().liquid_amount)
            })
            .sum()
    }

    #[test]
    fn test_pump_linked_volume_conserving_transfer_and_deduplication() {
        use terraria_core::prelude::LiquidType;

        let world = WorldMap::new(32, 32);
        let mut wiring = WiringManager::new();

        let inlet = TilePos::new(4, 6);
        let outlet = TilePos::new(16, 6);
        assert!(place_inlet_pump(&world, inlet));
        assert!(place_outlet_pump(&world, outlet));

        // Verify 2x2 frame coordinates (18px step)
        for (dx, dy) in PUMP_OFFSETS {
            let in_tile = world
                .get_tile(TilePos::new(inlet.x + dx, inlet.y + dy))
                .unwrap();
            assert_eq!(in_tile.tile_id, TILE_INLET_PUMP);
            assert_eq!(in_tile.frame_x, (dx * 18) as i16);
            assert_eq!(in_tile.frame_y, (dy * 18) as i16);

            let out_tile = world
                .get_tile(TilePos::new(outlet.x + dx, outlet.y + dy))
                .unwrap();
            assert_eq!(out_tile.tile_id, TILE_OUTLET_PUMP);
            assert_eq!(out_tile.frame_x, (dx * 18) as i16);
            assert_eq!(out_tile.frame_y, (dy * 18) as i16);
        }

        // Fill inlet with 600 units of water across its 4 cells
        set_pump_liquid(&world, inlet, LiquidType::Water, [200, 150, 100, 150]);

        // Wire ALL 4 cells of both pumps on Red channel (tests multi-tile deduplication)
        for (dx, dy) in PUMP_OFFSETS {
            place_wire(
                &world,
                TilePos::new(inlet.x + dx, inlet.y + dy),
                WireColor::Red,
            );
            place_wire(
                &world,
                TilePos::new(outlet.x + dx, outlet.y + dy),
                WireColor::Red,
            );
        }
        // Connect bottom-right of inlet to bottom-left of outlet
        for x in (inlet.x + 1)..=outlet.x {
            place_wire(&world, TilePos::new(x, inlet.y + 1), WireColor::Red);
        }

        // Pulse from a non-origin corner of the inlet pump
        let actions = wiring.pulse_wire(
            &world,
            TilePos::new(inlet.x + 1, inlet.y + 1),
            Some(WireColor::Red),
        );

        let pump_actions: Vec<_> = actions
            .iter()
            .filter(|a| matches!(a, MechanismAction::PumpTransfer { .. }))
            .collect();
        assert_eq!(
            pump_actions,
            vec![&MechanismAction::PumpTransfer {
                inlet,
                outlet,
                transferred: 600,
            }]
        );
        assert_eq!(sum_pump_liquid(&world, inlet), 0);
        assert_eq!(sum_pump_liquid(&world, outlet), 600);
        for (dx, dy) in PUMP_OFFSETS {
            let t = world
                .get_tile(TilePos::new(inlet.x + dx, inlet.y + dy))
                .unwrap();
            assert_eq!(t.liquid_type, 0);
            assert_eq!(t.liquid_amount, 0);
        }
    }

    #[test]
    fn test_pump_empty_inlet_full_outlet_and_partial_transfer() {
        use terraria_core::prelude::LiquidType;

        let world = WorldMap::new(32, 32);
        let mut wiring = WiringManager::new();

        let inlet = TilePos::new(4, 4);
        let outlet = TilePos::new(12, 4);
        assert!(place_inlet_pump(&world, inlet));
        assert!(place_outlet_pump(&world, outlet));
        for x in inlet.x..=outlet.x {
            place_wire(&world, TilePos::new(x, 4), WireColor::Blue);
        }

        // 1. Empty inlet transfers nothing
        let empty_actions = wiring.pulse_wire(&world, inlet, Some(WireColor::Blue));
        assert!(empty_actions.is_empty());

        // 2. Full outlet (4 * 255 = 1020) blocks transfer completely
        set_pump_liquid(&world, inlet, LiquidType::Water, [100, 100, 100, 100]);
        set_pump_liquid(&world, outlet, LiquidType::Water, [255, 255, 255, 255]);
        let full_actions = wiring.pulse_wire(&world, inlet, Some(WireColor::Blue));
        assert!(full_actions.is_empty());
        assert_eq!(sum_pump_liquid(&world, inlet), 400);
        assert_eq!(sum_pump_liquid(&world, outlet), 1020);

        // 3. Partial transfer: outlet has 155 units of free space (200+255+255+155 = 865 -> 155 space)
        set_pump_liquid(&world, outlet, LiquidType::Water, [200, 255, 255, 155]);
        let before_total = sum_pump_liquid(&world, inlet) + sum_pump_liquid(&world, outlet);
        let partial_actions = wiring.pulse_wire(&world, inlet, Some(WireColor::Blue));
        assert_eq!(
            partial_actions,
            vec![MechanismAction::PumpTransfer {
                inlet,
                outlet,
                transferred: 155,
            }]
        );
        assert_eq!(sum_pump_liquid(&world, outlet), 1020);
        assert_eq!(sum_pump_liquid(&world, inlet), 245);
        assert_eq!(
            sum_pump_liquid(&world, inlet) + sum_pump_liquid(&world, outlet),
            before_total
        );
    }

    #[test]
    fn test_pump_broken_pump_and_wire_channel_isolation() {
        use terraria_core::prelude::LiquidType;

        let world = WorldMap::new(32, 32);
        let mut wiring = WiringManager::new();

        let inlet = TilePos::new(4, 4);
        let outlet = TilePos::new(12, 4);
        assert!(place_inlet_pump(&world, inlet));
        assert!(place_outlet_pump(&world, outlet));
        set_pump_liquid(&world, inlet, LiquidType::Water, [255, 0, 0, 0]);

        // 1. Wrong wire channel isolation: Red on inlet, Green on outlet
        for x in inlet.x..=8 {
            place_wire(&world, TilePos::new(x, 4), WireColor::Red);
        }
        for x in 8..=outlet.x {
            place_wire(&world, TilePos::new(x, 4), WireColor::Green);
        }
        let iso_actions = wiring.pulse_wire(&world, inlet, Some(WireColor::Red));
        assert!(iso_actions.is_empty());
        assert_eq!(sum_pump_liquid(&world, inlet), 255);
        assert_eq!(sum_pump_liquid(&world, outlet), 0);

        // 2. Connect on Red, then break one cell of the outlet pump
        for x in inlet.x..=outlet.x {
            place_wire(&world, TilePos::new(x, 4), WireColor::Red);
        }
        world.set_tile(TilePos::new(outlet.x + 1, outlet.y + 1), Tile::EMPTY);
        let broken_actions = wiring.pulse_wire(&world, inlet, Some(WireColor::Red));
        assert!(broken_actions.is_empty());
        assert_eq!(sum_pump_liquid(&world, inlet), 255);
        assert_eq!(sum_pump_liquid(&world, outlet), 0);
    }

    #[test]
    fn test_pump_incompatible_liquids_never_mix() {
        use terraria_core::prelude::LiquidType;

        let world = WorldMap::new(32, 32);
        let mut wiring = WiringManager::new();

        let inlet = TilePos::new(4, 4);
        let outlet = TilePos::new(12, 4);
        assert!(place_inlet_pump(&world, inlet));
        assert!(place_outlet_pump(&world, outlet));
        for x in inlet.x..=outlet.x {
            place_wire(&world, TilePos::new(x, 4), WireColor::Yellow);
        }

        // All 4 outlet cells contain Lava while inlet contains Water -> zero transfer
        set_pump_liquid(&world, inlet, LiquidType::Water, [200, 100, 0, 0]);
        set_pump_liquid(&world, outlet, LiquidType::Lava, [50, 50, 50, 50]);
        let blocked = wiring.pulse_wire(&world, inlet, Some(WireColor::Yellow));
        assert!(blocked.is_empty());
        assert_eq!(sum_pump_liquid(&world, inlet), 300);
        assert_eq!(sum_pump_liquid(&world, outlet), 200);

        // If two outlet cells are empty and two hold Lava, Water only fills the empty cells
        set_pump_liquid(&world, outlet, LiquidType::Lava, [50, 0, 50, 0]);
        let partial = wiring.pulse_wire(&world, inlet, Some(WireColor::Yellow));
        assert_eq!(
            partial,
            vec![MechanismAction::PumpTransfer {
                inlet,
                outlet,
                transferred: 300,
            }]
        );
        assert_eq!(sum_pump_liquid(&world, inlet), 0);
        // Lava cells (0,0) and (0,1) remain untouched Lava(50)
        assert_eq!(
            world
                .get_tile(TilePos::new(outlet.x, outlet.y))
                .unwrap()
                .liquid(),
            (LiquidType::Lava, 50)
        );
        assert_eq!(
            world
                .get_tile(TilePos::new(outlet.x, outlet.y + 1))
                .unwrap()
                .liquid(),
            (LiquidType::Lava, 50)
        );
        // Empty cells (1,0) and (1,1) received Water(255) and Water(45)
        assert_eq!(
            world
                .get_tile(TilePos::new(outlet.x + 1, outlet.y))
                .unwrap()
                .liquid(),
            (LiquidType::Water, 255)
        );
        assert_eq!(
            world
                .get_tile(TilePos::new(outlet.x + 1, outlet.y + 1))
                .unwrap()
                .liquid(),
            (LiquidType::Water, 45)
        );
    }

    #[test]
    fn test_pump_multiple_inlets_and_outlets_deterministic_order() {
        use terraria_core::prelude::LiquidType;

        let world = WorldMap::new(32, 32);
        let mut wiring = WiringManager::new();

        let inlet_a = TilePos::new(2, 4);
        let inlet_b = TilePos::new(2, 10);
        let outlet_a = TilePos::new(14, 4);
        let outlet_b = TilePos::new(14, 10);

        assert!(place_inlet_pump(&world, inlet_a));
        assert!(place_inlet_pump(&world, inlet_b));
        assert!(place_outlet_pump(&world, outlet_a));
        assert!(place_outlet_pump(&world, outlet_b));

        // inlet_a has 1020 water; outlet_a already has 820 (200 capacity left); outlet_b is empty
        // inlet_b has 300 water
        set_pump_liquid(&world, inlet_a, LiquidType::Water, [255, 255, 255, 255]);
        set_pump_liquid(&world, inlet_b, LiquidType::Water, [150, 150, 0, 0]);
        set_pump_liquid(&world, outlet_a, LiquidType::Water, [255, 255, 255, 55]);

        // Connect all four pumps on Green wire
        for x in 2..=14 {
            place_wire(&world, TilePos::new(x, 4), WireColor::Green);
            place_wire(&world, TilePos::new(x, 10), WireColor::Green);
        }
        for y in 4..=10 {
            place_wire(&world, TilePos::new(8, y), WireColor::Green);
        }

        let total_before = sum_pump_liquid(&world, inlet_a)
            + sum_pump_liquid(&world, inlet_b)
            + sum_pump_liquid(&world, outlet_a)
            + sum_pump_liquid(&world, outlet_b);

        let actions = wiring.pulse_wire(&world, TilePos::new(8, 7), Some(WireColor::Green));
        assert_eq!(
            actions,
            vec![
                MechanismAction::PumpTransfer {
                    inlet: inlet_a,
                    outlet: outlet_a,
                    transferred: 200,
                },
                MechanismAction::PumpTransfer {
                    inlet: inlet_a,
                    outlet: outlet_b,
                    transferred: 820,
                },
                MechanismAction::PumpTransfer {
                    inlet: inlet_b,
                    outlet: outlet_b,
                    transferred: 200,
                },
            ]
        );

        assert_eq!(sum_pump_liquid(&world, inlet_a), 0);
        assert_eq!(sum_pump_liquid(&world, inlet_b), 100);
        assert_eq!(sum_pump_liquid(&world, outlet_a), 1020);
        assert_eq!(sum_pump_liquid(&world, outlet_b), 1020);

        let total_after = sum_pump_liquid(&world, inlet_a)
            + sum_pump_liquid(&world, inlet_b)
            + sum_pump_liquid(&world, outlet_a)
            + sum_pump_liquid(&world, outlet_b);
        assert_eq!(total_before, total_after);
    }

    #[test]
    fn test_pump_cross_chunk_transfer() {
        use terraria_core::prelude::LiquidType;

        // 64x64 world spans 2x2 chunks (CHUNK_SIZE = 32)
        let world = WorldMap::new(64, 64);
        let mut wiring = WiringManager::new();

        let inlet = TilePos::new(4, 4); // Chunk (0, 0)
        let outlet = TilePos::new(40, 40); // Chunk (1, 1)
        assert_ne!(inlet.to_chunk_pos(), outlet.to_chunk_pos());

        assert!(place_inlet_pump(&world, inlet));
        assert!(place_outlet_pump(&world, outlet));
        set_pump_liquid(&world, inlet, LiquidType::Honey, [120, 80, 60, 40]);

        for x in inlet.x..=outlet.x {
            place_wire(&world, TilePos::new(x, inlet.y), WireColor::Red);
        }
        for y in inlet.y..=outlet.y {
            place_wire(&world, TilePos::new(outlet.x, y), WireColor::Red);
        }

        let actions = wiring.pulse_wire(&world, inlet, Some(WireColor::Red));
        assert_eq!(
            actions,
            vec![MechanismAction::PumpTransfer {
                inlet,
                outlet,
                transferred: 300,
            }]
        );
        assert_eq!(sum_pump_liquid(&world, inlet), 0);
        assert_eq!(sum_pump_liquid(&world, outlet), 300);
        assert_eq!(
            world.get_tile(outlet).unwrap().liquid(),
            (LiquidType::Honey, 255)
        );
        assert_eq!(
            world
                .get_tile(TilePos::new(outlet.x + 1, outlet.y))
                .unwrap()
                .liquid(),
            (LiquidType::Honey, 45)
        );
    }

    #[test]
    fn logic_gates_faulty_lamps_sensors_and_conveyor_belts() {
        // 1. All 6 Logic Gate kinds truth tables & edge-triggered pulse emission
        let all_off = vec![LogicLampState::Off, LogicLampState::Off];
        let one_on = vec![LogicLampState::On, LogicLampState::Off];
        let all_on = vec![LogicLampState::On, LogicLampState::On];

        assert!(!LogicGateKind::And.evaluate_lamps(&all_off));
        assert!(!LogicGateKind::And.evaluate_lamps(&one_on));
        assert!(LogicGateKind::And.evaluate_lamps(&all_on));

        assert!(!LogicGateKind::Or.evaluate_lamps(&all_off));
        assert!(LogicGateKind::Or.evaluate_lamps(&one_on));
        assert!(LogicGateKind::Or.evaluate_lamps(&all_on));

        assert!(!LogicGateKind::Xor.evaluate_lamps(&all_off));
        assert!(LogicGateKind::Xor.evaluate_lamps(&one_on));
        assert!(!LogicGateKind::Xor.evaluate_lamps(&all_on));

        assert!(LogicGateKind::Nand.evaluate_lamps(&all_off));
        assert!(LogicGateKind::Nand.evaluate_lamps(&one_on));
        assert!(!LogicGateKind::Nand.evaluate_lamps(&all_on));

        assert!(LogicGateKind::Nor.evaluate_lamps(&all_off));
        assert!(!LogicGateKind::Nor.evaluate_lamps(&one_on));
        assert!(!LogicGateKind::Nor.evaluate_lamps(&all_on));

        assert!(LogicGateKind::Xnor.evaluate_lamps(&all_off));
        assert!(!LogicGateKind::Xnor.evaluate_lamps(&one_on));
        assert!(LogicGateKind::Xnor.evaluate_lamps(&all_on));

        // Edge-triggered pulse: pulses only when output state changes
        let mut gate = LogicGateNode {
            pos: TilePos::new(5, 5),
            kind: LogicGateKind::And,
            lamps: all_off.clone(),
            last_output: false,
        };
        assert!(!evaluate_logic_gate(&mut gate, 0.5));
        gate.lamps = all_on.clone();
        assert!(evaluate_logic_gate(&mut gate, 0.5)); // false -> true emits pulse
        assert!(gate.last_output);
        assert!(!evaluate_logic_gate(&mut gate, 0.5)); // stays true -> no duplicate pulse
        gate.lamps = one_on;
        assert!(evaluate_logic_gate(&mut gate, 0.5)); // true -> false emits pulse
        assert!(!gate.last_output);

        // 2. Faulty Lamp probabilistic gate: 1 On out of 4 non-faulty = 0.25 probability
        let mut faulty = LogicGateNode {
            pos: TilePos::new(6, 5),
            kind: LogicGateKind::And,
            lamps: vec![
                LogicLampState::On,
                LogicLampState::Off,
                LogicLampState::Off,
                LogicLampState::Off,
                LogicLampState::Faulty,
            ],
            last_output: false,
        };
        assert!(evaluate_logic_gate(&mut faulty, 0.10));
        assert!(evaluate_logic_gate(&mut faulty, 0.24));
        assert!(!evaluate_logic_gate(&mut faulty, 0.25));
        assert!(!evaluate_logic_gate(&mut faulty, 0.90));

        // Faulty lamp with no non-faulty lamps never triggers
        faulty.lamps = vec![LogicLampState::Faulty];
        assert!(!evaluate_logic_gate(&mut faulty, 0.0));

        // 3. All 7 Logic Sensors
        let day_ctx = LogicSensorContext {
            is_daytime: true,
            player_above: true,
            has_water: true,
            has_lava: false,
            has_honey: false,
        };
        assert!(evaluate_logic_sensor(LogicSensorKind::Day, &day_ctx));
        assert!(!evaluate_logic_sensor(LogicSensorKind::Night, &day_ctx));
        assert!(evaluate_logic_sensor(
            LogicSensorKind::PlayerAbove,
            &day_ctx
        ));
        assert!(evaluate_logic_sensor(LogicSensorKind::Water, &day_ctx));
        assert!(!evaluate_logic_sensor(LogicSensorKind::Lava, &day_ctx));
        assert!(!evaluate_logic_sensor(LogicSensorKind::Honey, &day_ctx));
        assert!(evaluate_logic_sensor(LogicSensorKind::Liquid, &day_ctx));

        let night_honey_ctx = LogicSensorContext {
            is_daytime: false,
            player_above: false,
            has_water: false,
            has_lava: true,
            has_honey: true,
        };
        assert!(!evaluate_logic_sensor(
            LogicSensorKind::Day,
            &night_honey_ctx
        ));
        assert!(evaluate_logic_sensor(
            LogicSensorKind::Night,
            &night_honey_ctx
        ));
        assert!(evaluate_logic_sensor(
            LogicSensorKind::Lava,
            &night_honey_ctx
        ));
        assert!(evaluate_logic_sensor(
            LogicSensorKind::Honey,
            &night_honey_ctx
        ));
        assert!(evaluate_logic_sensor(
            LogicSensorKind::Liquid,
            &night_honey_ctx
        ));

        // 4. Conveyor Belts (421 CW = +2.0, 422 CCW = -2.0)
        assert_eq!(conveyor_belt_velocity(421), 2.0);
        assert_eq!(conveyor_belt_velocity(422), -2.0);
        assert_eq!(conveyor_belt_velocity(1), 0.0);
    }
}
