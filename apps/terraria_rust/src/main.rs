//! Horizon-T / Terraria-Rust main engine entry point.

mod game_loop;

use std::sync::Arc;
use game_loop::GameTime;
use parking_lot::RwLock;
use terraria_core::prelude::*;
use terraria_entities::prelude::*;
use terraria_lighting::prelude::*;
use terraria_liquids::prelude::*;
use terraria_player::prelude::*;
use terraria_renderer::prelude::*;
use terraria_world::prelude::*;

pub struct EngineState {
    pub world: Arc<WorldMap>,
    pub tile_registry: Arc<TileRegistry>,
    pub player: PlayerState,
    pub entities: EntityManager,
    pub liquid_sim: LiquidSimulator,
    pub light_propagator: LightPropagator,
    pub light_map: LightMap,
    pub player_interp: RenderInterpolated<WorldPos>,
}

impl EngineState {
    pub fn new() -> Self {
        let world = Arc::new(WorldMap::new(world_sizes::SMALL_WIDTH, world_sizes::SMALL_HEIGHT));
        let tile_registry = Arc::new(TileRegistry::new());
        let spawn_pos = WorldPos::new(2100.0 * TILE_SIZE, 300.0 * TILE_SIZE);
        let player = PlayerState::new("Player", spawn_pos);
        let entities = EntityManager::new();
        let liquid_sim = LiquidSimulator::new();
        let light_propagator = LightPropagator::new();
        let light_map = LightMap::new(TilePos::new(2050, 250), 100, 100);
        let player_interp = RenderInterpolated::new(spawn_pos);

        Self {
            world,
            tile_registry,
            player,
            entities,
            liquid_sim,
            light_propagator,
            light_map,
            player_interp,
        }
    }

    /// Single deterministic 60 Hz simulation tick.
    pub fn tick(&mut self, tick_number: u64) {
        // 1. Process inputs & Player physics
        let input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        PlayerController::update(&mut self.player, &input, &self.world, &self.tile_registry);

        // Record player position for render interpolation
        self.player_interp.push_tick(self.player.body.position);

        // 2. Entity updates (NPCs, projectiles, drops)
        self.entities.update(&self.world, &self.tile_registry);

        // 3. Liquid cellular automata step
        self.liquid_sim.step(&self.world);

        // 4. Lighting updates (periodic or dirty-based)
        if tick_number % 3 == 0 {
            self.light_propagator.compute_lighting(
                &self.world,
                &self.tile_registry,
                &mut self.light_map,
            );
        }
    }
}

fn main() {
    tracing_subscriber::fmt::init();
    tracing::info!("Initializing Horizon-T / Terraria-Rust Engine...");

    let mut state = EngineState::new();
    let mut game_time = GameTime::new();

    tracing::info!("Engine initialized successfully. Running test tick loop...");

    // Run sample deterministic ticks
    for _ in 0..60 {
        let alpha = game_time.step_frame(|tick| {
            state.tick(tick);
        });
        let _interpolated_pos = state.player_interp.evaluate(alpha);
    }

    tracing::info!(
        "Engine test execution completed successfully. Total ticks executed: {}",
        game_time.tick_count
    );
}
