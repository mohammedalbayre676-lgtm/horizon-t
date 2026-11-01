//! Horizon-T / Terraria-Rust main engine entry point.
//!
//! Features:
//! - Deterministic 60 Hz simulation loop (physics, cellular automata liquids, lighting).
//! - Sub-pixel render interpolation for high-refresh-rate jitter-free display.
//! - Interactive winit event loop and hardware-accelerated WGPU tile map & entity renderer.
//! - Full support for genuine vanilla Terraria v315 `.wld` world files.

mod game_loop;

use std::sync::Arc;
use game_loop::GameTime;
use glam::Vec2;
use terraria_asset_loader::prelude::*;
use terraria_core::constants::{world_sizes, FIXED_DELTA_TIME, TILE_SIZE};
use terraria_core::coords::WorldPos;
use terraria_entities::prelude::*;
use terraria_lighting::prelude::*;
use terraria_liquids::prelude::*;
use terraria_player::prelude::*;
use terraria_renderer::prelude::*;
use terraria_world::prelude::*;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, Event, KeyEvent, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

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
    pub fn new(spawn_tile_x: i32, spawn_tile_y: i32) -> Self {
        let world = Arc::new(WorldMap::new(world_sizes::SMALL_WIDTH, world_sizes::SMALL_HEIGHT));
        let tile_registry = Arc::new(TileRegistry::new());
        let spawn_pos = WorldPos::new(
            spawn_tile_x as f32 * TILE_SIZE,
            (spawn_tile_y as f32 - 3.0) * TILE_SIZE,
        );
        let player = PlayerState::new("Player", spawn_pos);
        let entities = EntityManager::new();
        let liquid_sim = LiquidSimulator::new();
        let light_propagator = LightPropagator::new();
        let light_map = LightMap::new(
            spawn_pos.to_tile_pos(),
            100,
            100,
        );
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
    pub fn tick(&mut self, tick_number: u64, input: &PlayerInput) {
        // 1. Process inputs & Player physics
        PlayerController::update(&mut self.player, input, &self.world, &self.tile_registry);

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

/// Key input state tracker.
#[derive(Default, Debug)]
struct InputState {
    left: bool,
    right: bool,
    jump: bool,
    down: bool,
    zoom_in: bool,
    zoom_out: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    tracing::info!("Initializing Horizon-T / Terraria-Rust Engine...");

    let mut spawn_x = 2100;
    let mut spawn_y = 300;

    let args: Vec<String> = std::env::args().collect();
    let is_headless = args.iter().any(|a| a == "--headless" || a == "--test");
    let screenshot_path = args.windows(2).find_map(|w| {
        if w[0] == "--screenshot" {
            Some(w[1].clone())
        } else {
            None
        }
    });

    // Resolve world file path
    let default_world_path = format!(
        "{}\\Documents\\My Games\\Terraria\\Worlds\\HorizonWorld.wld",
        std::env::var("USERPROFILE").unwrap_or_default()
    );

    let world_path_opt = if args.len() > 1 && args[1].ends_with(".wld") {
        Some(args[1].clone())
    } else if std::path::Path::new(&default_world_path).exists() {
        Some(default_world_path)
    } else {
        None
    };

    let mut state = EngineState::new(spawn_x, spawn_y);

    if let Some(ref world_path) = world_path_opt {
        tracing::info!("Loading Terraria world file from: {}", world_path);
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

                spawn_x = h.spawn_tile.x;
                spawn_y = h.spawn_tile.y;
                let spawn_pos = WorldPos::new(
                    spawn_x as f32 * TILE_SIZE,
                    (spawn_y as f32 - 3.0) * TILE_SIZE,
                );
                state.player.body.position = spawn_pos;
                state.player_interp = RenderInterpolated::new(spawn_pos);
                state.world = Arc::new(full_world.map);
            }
            Err(e) => {
                tracing::error!("Failed to load world file '{}': {:?}", world_path, e);
            }
        }
    } else {
        tracing::info!("No .wld file found; testing native WorldStorage in-memory serialization...");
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
            tracing::info!(
                "Demo world successfully serialized to Terraria v315 format ({} bytes)",
                save_buffer.len()
            );
        }
    }

    // Headless mode execution (for CI or automated benchmarking)
    if is_headless {
        tracing::info!("Running in headless mode for 60 ticks...");
        let mut game_time = GameTime::new();
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        for _ in 0..60 {
            let alpha = game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
                state.tick(tick, &default_input);
            });
            let _pos = state.player_interp.evaluate(alpha);
        }
        tracing::info!("Headless 60-tick execution completed successfully.");
        return Ok(());
    }

    // Interactive Window & WGPU Render Loop
    tracing::info!("Initializing Terraria AssetManager & TextureAtlas...");
    let mut asset_manager = AssetManager::new(None);
    if let Err(e) = asset_manager.load_essential_assets() {
        tracing::warn!("Warning loading essential assets: {}", e);
    }
    tracing::info!(
        "AssetManager loaded {} tile sheets and {} wall sheets into GPU atlas",
        asset_manager.tile_to_atlas.len(),
        asset_manager.wall_to_atlas.len()
    );
    let asset_manager = Arc::new(asset_manager);

    tracing::info!("Creating window and initializing WGPU WorldRenderer...");
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let initial_width = 1600;
    let initial_height = 900;

    let window = Arc::new(
        WindowBuilder::new()
            .with_title("Horizon-T (Terraria-Rust) — 60+ FPS Authentically Textured WGPU Renderer")
            .with_inner_size(PhysicalSize::new(initial_width, initial_height))
            .build(&event_loop)?,
    );

    let mut renderer = WorldRenderer::new(window.clone(), asset_manager.clone())
        .map_err(|e| format!("Renderer init failed: {:?}", e))?;

    let mut camera = Camera2D::new(Vec2::new(initial_width as f32, initial_height as f32));
    camera.set_zoom(2.0); // 2.0x standard Terraria 1080p zoom
    camera.position = state.player.body.position;

    if let Some(ref path) = screenshot_path {
        tracing::info!("Capturing frame to screenshot: {}", path);
        let interpolated_pos = state.player.body.position;
        match renderer.render_to_rgba(
            &state.world,
            &state.tile_registry,
            &camera,
            &state.player,
            interpolated_pos,
            initial_width,
            initial_height,
        ) {
            Ok(rgba) => {
                if let Err(e) = image::save_buffer(
                    path,
                    &rgba,
                    initial_width,
                    initial_height,
                    image::ExtendedColorType::Rgba8,
                ) {
                    tracing::error!("Failed to save screenshot image: {:?}", e);
                } else {
                    tracing::info!("Successfully captured and saved screenshot to: {}", path);
                }
            }
            Err(e) => {
                tracing::error!("Render to RGBA failed: {:?}", e);
            }
        }
        return Ok(());
    }

    let mut game_time = GameTime::new();
    let mut input_state = InputState::default();

    tracing::info!("Entering main event loop...");

    event_loop.run(move |event, elwt| {
        match event {
            Event::WindowEvent { event, window_id } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => {
                    tracing::info!("Window close requested. Shutting down.");
                    elwt.exit();
                }

                WindowEvent::Resized(physical_size) => {
                    renderer.resize(physical_size);
                    camera.set_viewport(physical_size.width as f32, physical_size.height as f32);
                }

                WindowEvent::ScaleFactorChanged { .. } => {
                    let size = window.inner_size();
                    renderer.resize(size);
                    camera.set_viewport(size.width as f32, size.height as f32);
                }

                WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            physical_key,
                            state: key_state,
                            ..
                        },
                    ..
                } => {
                    let is_pressed = key_state == ElementState::Pressed;
                    match physical_key {
                        PhysicalKey::Code(KeyCode::KeyA) | PhysicalKey::Code(KeyCode::ArrowLeft) => {
                            input_state.left = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::KeyD) | PhysicalKey::Code(KeyCode::ArrowRight) => {
                            input_state.right = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::KeyW)
                        | PhysicalKey::Code(KeyCode::Space)
                        | PhysicalKey::Code(KeyCode::ArrowUp) => {
                            input_state.jump = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::KeyS) | PhysicalKey::Code(KeyCode::ArrowDown) => {
                            input_state.down = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::Equal) | PhysicalKey::Code(KeyCode::NumpadAdd) => {
                            input_state.zoom_in = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::Minus)
                        | PhysicalKey::Code(KeyCode::NumpadSubtract) => {
                            input_state.zoom_out = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::Escape) => {
                            elwt.exit();
                        }
                        _ => {}
                    }
                }

                WindowEvent::RedrawRequested => {
                    // 1. Process zoom input
                    if input_state.zoom_in {
                        camera.set_zoom(camera.zoom * 1.015);
                    }
                    if input_state.zoom_out {
                        camera.set_zoom(camera.zoom / 1.015);
                    }

                    // 2. Process horizontal movement axis
                    let move_axis = match (input_state.left, input_state.right) {
                        (true, false) => -1.0,
                        (false, true) => 1.0,
                        _ => 0.0,
                    };

                    let player_input = PlayerInput {
                        move_axis,
                        jump: input_state.jump,
                        down: input_state.down,
                    };

                    // 3. Step fixed 60 Hz physics simulation & obtain render alpha
                    let alpha = game_time.step_frame(|tick| {
                        state.tick(tick, &player_input);
                    });

                    // 4. Sub-pixel render position interpolation
                    let interpolated_pos = state.player_interp.evaluate(alpha);

                    // 5. Camera smoothly centers on player
                    camera.position = WorldPos::new(
                        interpolated_pos.x() + PLAYER_WIDTH * 0.5,
                        interpolated_pos.y() + PLAYER_HEIGHT * 0.5,
                    );

                    // 6. Update shader animation time (shimmering metallic ores)
                    renderer.update_time(FIXED_DELTA_TIME);

                    // 7. Render complete scene
                    match renderer.render(
                        &state.world,
                        &state.tile_registry,
                        &camera,
                        &state.player,
                        interpolated_pos,
                    ) {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            renderer.resize(window.inner_size());
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            tracing::error!("WGPU out of memory!");
                            elwt.exit();
                        }
                        Err(e) => {
                            tracing::warn!("Render error: {:?}", e);
                        }
                    }
                }

                _ => {}
            },

            Event::AboutToWait => {
                window.request_redraw();
            }

            _ => {}
        }
    })?;

    Ok(())
}
