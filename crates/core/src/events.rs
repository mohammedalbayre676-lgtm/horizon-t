//! Engine-wide event channels and decoupled messages.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use crate::coords::{TilePos, WorldPos};
use crate::ids::{EntityId, ItemId, TileId};

/// Events emitted by the simulation loop towards renderer / audio / network systems.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineEvent {
    /// A tile was modified or broken at the specified position.
    TileModified {
        pos: TilePos,
        old_id: TileId,
        new_id: TileId,
    },
    /// A sound effect should be played at a world location.
    PlaySound {
        sound_id: u32,
        pos: Option<WorldPos>,
        volume: f32,
        pitch: f32,
    },
    /// Combat damage number spawned at world location.
    DamageDealt {
        target: EntityId,
        damage: i32,
        crit: bool,
        pos: WorldPos,
    },
    /// Item spawned in the world as a loose drop.
    ItemDropped {
        item_id: ItemId,
        stack: i32,
        pos: WorldPos,
        velocity: Vec2,
    },
    /// Camera shake or screen impulse event.
    ScreenShake {
        intensity: f32,
        duration_ticks: u32,
    },
}

/// Commands emitted by client UI / input systems to the simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimulationCommand {
    PlayerMove {
        move_x: f32,
        jump: bool,
    },
    PlayerUseItem {
        cursor_world_pos: WorldPos,
    },
    PlayerInteractTile {
        pos: TilePos,
    },
    PlayerSwapInventory {
        slot_a: usize,
        slot_b: usize,
    },
}
