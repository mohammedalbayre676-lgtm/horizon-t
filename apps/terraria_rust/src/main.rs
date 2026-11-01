//! Horizon-T / Terraria-Rust main engine entry point.

mod game_loop;

use std::sync::Arc;
use game_loop::GameTime;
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

    // Check CLI argument for .wld world file path
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1].ends_with(".wld") {
        let world_path = &args[1];
        tracing::info!("Loading external Terraria world file from: {}", world_path);
        match terraria_world_format::WorldStorage::load_full_from_file(world_path) {
            Ok(full_world) => {
                let h = &full_world.header;
                tracing::info!(
                    "Successfully loaded world '{}' (ID: {}, Size: {}x{}, Spawn: {:?})",
                    h.world_name, h.world_id, h.max_tiles_x, h.max_tiles_y, h.spawn_tile
                );
                tracing::info!(
                    "World details: GameMode: {}, Surface: {:.1}, RockLayer: {:.1}, Crimson: {}, Seed: '{}'",
                    h.game_mode, h.surface_layer, h.rock_layer, h.crimson, h.world_seed
                );
                tracing::info!(
                    "World containers: Loaded {} chests, {} signs, {} tile entities",
                    full_world.chests.len(), full_world.signs.len(), full_world.entities.len()
                );
                if let Some(first_chest) = full_world.chests.first() {
                    let items_count = first_chest.items.iter().filter(|i| i.stack > 0).count();
                    tracing::info!(
                        "First chest at ({}, {}): '{}' contains {} non-empty item slots",
                        first_chest.x, first_chest.y, first_chest.name, items_count
                    );
                }
                state.world = Arc::new(full_world.map);
            }
            Err(e) => {
                tracing::error!("Failed to load world file '{}': {:?}", world_path, e);
            }
        }
    } else {
        tracing::info!("No .wld file passed via arguments; testing native WorldStorage in-memory serialization...");
        let mut save_buffer = Vec::new();
        let header = terraria_world_format::header::WorldHeader {
            world_name: "Horizon-T Demo World".to_string(),
            max_tiles_x: 200,
            max_tiles_y: 200,
            ..Default::default()
        };
        let demo_world = WorldMap::new(200, 200);
        if let Err(e) = terraria_world_format::WorldStorage::save(&mut save_buffer, &header, &demo_world) {
            tracing::error!("Failed to serialize demo world: {:?}", e);
        } else {
            tracing::info!("Demo world successfully serialized to Terraria v315 format ({} bytes)", save_buffer.len());
            let mut read_cursor = std::io::Cursor::new(save_buffer);
            match terraria_world_format::WorldStorage::load(&mut read_cursor) {
                Ok((loaded_header, _)) => {
                    tracing::info!(
                        "Terraria v315 WorldStorage verification SUCCESS: read back '{}' ({}x{})",
                        loaded_header.world_name, loaded_header.max_tiles_x, loaded_header.max_tiles_y
                    );
                }
                Err(e) => tracing::error!("Failed to deserialize verified world: {:?}", e),
            }
        }
    }

    tracing::info!("Engine initialized successfully. Running 60 Hz deterministic simulation loop...");

    // Run 60 deterministic 60 Hz ticks (1 full simulated second)
    for _ in 0..60 {
        let alpha = game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
            state.tick(tick);
            if tick % 10 == 0 || tick == 59 {
                tracing::info!(
                    "Tick #{:02}: Player pos = ({:.2}, {:.2}), falling velocity = {:.2}",
                    tick,
                    state.player.body.position.0.x,
                    state.player.body.position.0.y,
                    state.player.body.velocity.y
                );
            }
        });
        let _interpolated_pos = state.player_interp.evaluate(alpha);
    }

    tracing::info!(
        "Engine test execution completed successfully. Total ticks executed: {}",
        game_time.tick_count
    );
}
