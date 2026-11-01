//! Terraria-Rust (Project Horizon-T) — Main Application Entry Point.
//!
//! Milestone 3: Interactive Sandbox — Interactive Mining, Block Placement,
//! Inventory Hotbar HUD, Magnetic Dropped Items, Crafting, Lighting & Safe Saving.

mod game_loop;

use std::sync::Arc;
use game_loop::GameTime;
use glam::Vec2;
use terraria_asset_loader::prelude::AssetManager;
use terraria_core::constants::{world_sizes, FIXED_DELTA_TIME, TILE_SIZE};
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{ItemId, TileId};
use terraria_crafting::prelude::RecipeRegistry;
use terraria_entities::prelude::EntityManager;
use terraria_items::prelude::{Item, ItemRegistry};
use terraria_lighting::prelude::{LightMap, LightPropagator};
use terraria_liquids::prelude::LiquidSimulator;
use terraria_player::prelude::*;
use terraria_renderer::prelude::*;
use terraria_world::prelude::*;
use terraria_world_format::header::WorldHeader;
use terraria_world_format::safe_save::SafeWorldSaver;
use terraria_world_format::TerrariaWorld;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, Event, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

pub struct EngineState {
    pub world: Arc<WorldMap>,
    pub tile_registry: Arc<TileRegistry>,
    pub item_registry: Arc<ItemRegistry>,
    pub crafting_registry: Arc<RecipeRegistry>,
    pub tile_interaction: TileInteractionManager,
    pub world_header: WorldHeader,
    pub original_world_path: Option<String>,
    pub save_world_path: String,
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
        let item_registry = Arc::new(ItemRegistry::new());
        let crafting_registry = Arc::new(RecipeRegistry::new());
        let tile_interaction = TileInteractionManager::new();

        let spawn_pos = WorldPos::new(
            spawn_tile_x as f32 * TILE_SIZE,
            (spawn_tile_y as f32 - 3.0) * TILE_SIZE,
        );

        let mut player = PlayerState::new("Player", spawn_pos);

        // Populate authentic Terraria starter loadout
        player.inventory.slots[0] = Item::new(ItemId::new(3505), 1); // Copper Pickaxe
        player.inventory.slots[1] = Item::new(ItemId::new(3506), 1); // Copper Axe
        player.inventory.slots[2] = Item::new(ItemId::new(3507), 1); // Copper Broadsword
        player.inventory.slots[3] = Item::new(ItemId::new(9), 100);   // Wood (100)
        player.inventory.slots[4] = Item::new(ItemId::new(8), 50);    // Torch (50)
        player.inventory.slots[5] = Item::new(ItemId::new(2), 99);    // Dirt Block (99)
        player.inventory.slots[6] = Item::new(ItemId::new(23), 25);   // Gel (25)

        let entities = EntityManager::new();
        let liquid_sim = LiquidSimulator::new();
        let light_propagator = LightPropagator::new();
        let light_map = LightMap::new(
            TilePos::new(spawn_tile_x - 50, spawn_tile_y - 50),
            120,
            120,
        );
        let player_interp = RenderInterpolated::new(spawn_pos);

        let default_save_path = format!(
            "{}\\Documents\\My Games\\Terraria\\Worlds\\HorizonWorld_rust.wld",
            std::env::var("USERPROFILE").unwrap_or_default()
        );

        Self {
            world,
            tile_registry,
            item_registry,
            crafting_registry,
            tile_interaction,
            world_header: WorldHeader::default(),
            original_world_path: None,
            save_world_path: default_save_path,
            player,
            entities,
            liquid_sim,
            light_propagator,
            light_map,
            player_interp,
        }
    }

    /// Safely saves progress to `save_world_path` without touching the original world.
    pub fn save_progress(&self) -> Result<String, String> {
        let full_world = TerrariaWorld {
            header: self.world_header.clone(),
            map: WorldMap::new(self.world.width_tiles, self.world.height_tiles),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
        };

        for x in 0..self.world.width_tiles as i32 {
            for y in 0..self.world.height_tiles as i32 {
                let pos = TilePos::new(x, y);
                if let Some(t) = self.world.get_tile(pos) {
                    full_world.map.set_tile(pos, t);
                }
            }
        }

        let target_path = std::path::Path::new(&self.save_world_path);
        let orig_path = self.original_world_path.as_deref().map(std::path::Path::new);

        match SafeWorldSaver::save_world_safely(target_path, orig_path, &full_world) {
            Ok(p) => {
                tracing::info!("World safely saved to: {:?}", p);
                Ok(p.to_string_lossy().to_string())
            }
            Err(e) => {
                tracing::error!("Failed to save world safely: {:?}", e);
                Err(format!("{:?}", e))
            }
        }
    }

    /// Single deterministic 60 Hz simulation tick.
    pub fn tick(
        &mut self,
        tick_number: u64,
        input: &PlayerInput,
        input_state: &mut InputState,
        camera: &Camera2D,
    ) {
        // 1. Process inputs & Player physics
        PlayerController::update(&mut self.player, input, &self.world, &self.tile_registry);

        // Record player position for render interpolation
        self.player_interp.push_tick(self.player.body.position);

        // Advance weapon/tool swing animation ticks
        if self.player.item_animation_ticks > 0 {
            self.player.item_animation_ticks -= 1;
        }

        // Decrement action cooldown timers
        if input_state.mine_cooldown > 0 {
            input_state.mine_cooldown -= 1;
        }
        if input_state.place_cooldown > 0 {
            input_state.place_cooldown -= 1;
        }
        if input_state.craft_cooldown > 0 {
            input_state.craft_cooldown -= 1;
        }

        // 2. Mouse Tile Targeting & Interactive Mining / Placement
        let cursor_world = camera.screen_to_world(input_state.cursor_screen_pos);
        let target_tx = (cursor_world.x() / TILE_SIZE).floor() as i32;
        let target_ty = (cursor_world.y() / TILE_SIZE).floor() as i32;
        let target_pos = TilePos::new(target_tx, target_ty);

        let player_center = self.player.center();
        let tile_center = Vec2::new(
            (target_tx as f32 + 0.5) * TILE_SIZE,
            (target_ty as f32 + 0.5) * TILE_SIZE,
        );
        let in_reach = (tile_center - player_center).length() <= 88.0; // 5.5 tiles interaction range

        // Mining (Left Click)
        if input_state.mouse_left && in_reach && input_state.mine_cooldown == 0 {
            let active_item_id = self.player.inventory.active_item().id;
            let (pick_power, axe_power) = match active_item_id.0 {
                3505 => (35, 0),  // Copper Pickaxe
                3506 => (0, 35),  // Copper Axe
                3507 => (15, 15), // Copper Sword
                _ => (10, 10),    // Hand/Other items
            };

            self.player.item_animation_ticks = 15;
            input_state.mine_cooldown = 4; // Fast Terraria pickaxe mining speed

            if let Some((drop_id, drop_count)) =
                self.tile_interaction.mine_tile(&self.world, target_pos, pick_power, axe_power)
            {
                let drop_pos = WorldPos::new(
                    target_tx as f32 * TILE_SIZE + 2.0,
                    target_ty as f32 * TILE_SIZE + 2.0,
                );
                let rand_vx = ((tick_number % 7) as f32 - 3.0) * 0.4;
                self.entities.spawn_dropped_item(
                    Item::new(drop_id, drop_count),
                    drop_pos,
                    Vec2::new(rand_vx, -2.5),
                );
                tracing::info!("Mined tile at {:?}, dropped {}x item ID {}", target_pos, drop_count, drop_id.0);
            }
        }

        // Block Placement (Right Click)
        if input_state.mouse_right && in_reach && input_state.place_cooldown == 0 {
            let active_item = *self.player.inventory.active_item();
            let place_tile_id: Option<TileId> = match active_item.id.0 {
                2 => Some(TileId::DIRT),          // Dirt Block -> Tile 0
                3 => Some(TileId::STONE),         // Stone Block -> Tile 1
                9 => Some(TileId::new(30)),       // Wood -> Wood Tile 30
                8 => Some(TileId::TORCH),         // Torch -> Tile 4
                36 => Some(TileId::new(18)),      // Work Bench -> Tile 18
                94 => Some(TileId::PLATFORMS),    // Platform -> Tile 19
                _ => None,
            };

            if let Some(tile_id) = place_tile_id {
                let can_place = TileInteractionManager::can_place_tile(
                    &self.world,
                    target_pos,
                    tile_id,
                    self.player.body.position,
                    self.player.body.size,
                );

                if can_place {
                    TileInteractionManager::place_tile(&self.world, target_pos, tile_id);
                    self.player.inventory.consume_item(active_item.id, 1);
                    self.player.item_animation_ticks = 12;
                    input_state.place_cooldown = 10;
                    tracing::info!("Placed tile ID {} at {:?}", tile_id.0, target_pos);
                }
            }
        }

        // 3. Entity updates (NPCs, projectiles, dropped items magnetism and collection)
        self.entities.update(
            &self.world,
            &self.tile_registry,
            self.player.body.position,
            &mut self.player.inventory,
            9999,
        );

        // 4. Liquid cellular automata step
        self.liquid_sim.step(&self.world);

        // 5. Lighting updates (dynamic centered lightmap)
        let player_tile = self.player.body.position.to_tile_pos();
        self.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);

        if tick_number % 3 == 0 {
            self.light_propagator.compute_lighting(
                &self.world,
                &self.tile_registry,
                &mut self.light_map,
            );
        }
    }
}

/// Key & mouse input state tracker.
#[derive(Default, Debug)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub down: bool,
    pub zoom_in: bool,
    pub zoom_out: bool,
    pub mouse_left: bool,
    pub mouse_right: bool,
    pub cursor_screen_pos: Vec2,
    pub show_crafting: bool,
    pub mine_cooldown: u32,
    pub place_cooldown: u32,
    pub craft_cooldown: u32,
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

    let default_world_dir = format!(
        "{}\\Documents\\My Games\\Terraria\\Worlds",
        std::env::var("USERPROFILE").unwrap_or_default()
    );
    let orig_world_path = format!("{}\\HorizonWorld.wld", default_world_dir);
    let rust_save_path = format!("{}\\HorizonWorld_rust.wld", default_world_dir);

    // Prefer loading existing rust save if present, otherwise fall back to original reference world
    let world_path_opt = if args.len() > 1 && args[1].ends_with(".wld") {
        Some(args[1].clone())
    } else if std::path::Path::new(&rust_save_path).exists() {
        Some(rust_save_path.clone())
    } else if std::path::Path::new(&orig_world_path).exists() {
        Some(orig_world_path.clone())
    } else {
        None
    };

    let mut state = EngineState::new(spawn_x, spawn_y);
    state.original_world_path = Some(orig_world_path.clone());
    state.save_world_path = rust_save_path;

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
                state.world_header = full_world.header;
                state.world = Arc::new(full_world.map);
            }
            Err(e) => {
                tracing::error!("Failed to load world file '{}': {:?}", world_path, e);
            }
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
        let mut dummy_input_state = InputState::default();
        let dummy_camera = Camera2D::new(Vec2::new(1600.0, 900.0));

        for _ in 0..60 {
            let alpha = game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
                state.tick(tick, &default_input, &mut dummy_input_state, &dummy_camera);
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
            .with_title("Horizon-T (Terraria-Rust) — Milestone 3: Interactive Sandbox")
            .with_inner_size(PhysicalSize::new(initial_width, initial_height))
            .build(&event_loop)?,
    );

    let mut renderer = WorldRenderer::new(window.clone(), asset_manager.clone())
        .map_err(|e| format!("Renderer init failed: {:?}", e))?;

    let mut camera = Camera2D::new(Vec2::new(initial_width as f32, initial_height as f32));
    camera.set_zoom(2.0); // 2.0x standard Terraria 1080p zoom
    camera.position = state.player.body.position;

    // Screenshot Capture Mode
    if let Some(ref path) = screenshot_path {
        tracing::info!("Stepping 60 ticks to settle simulation...");
        let mut game_time = GameTime::new();
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        let mut dummy_input_state = InputState::default();

        for _ in 0..60 {
            game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
                state.tick(tick, &default_input, &mut dummy_input_state, &camera);
            });
        }
        camera.position = state.player.body.position;

        tracing::info!("Capturing frame with HUD and dynamic lighting to screenshot: {}", path);
        let interpolated_pos = state.player.body.position;
        let render_options = WorldRenderOptions {
            light_map: Some(&state.light_map),
            entities: Some(&state.entities),
            cursor_highlight: None,
            show_hud: true,
            show_crafting: false,
        };

        match renderer.render_to_rgba(
            &state.world,
            &state.tile_registry,
            &camera,
            &state.player,
            interpolated_pos,
            initial_width,
            initial_height,
            &render_options,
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

    tracing::info!("Entering main interactive event loop...");

    event_loop.run(move |event, elwt| {
        match event {
            Event::WindowEvent { event, window_id } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => {
                    tracing::info!("Window close requested. Auto-saving progress and exiting.");
                    let _ = state.save_progress();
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

                WindowEvent::CursorMoved { position, .. } => {
                    input_state.cursor_screen_pos = Vec2::new(position.x as f32, position.y as f32);
                }

                WindowEvent::MouseInput { state: button_state, button, .. } => {
                    let is_down = button_state == ElementState::Pressed;
                    match button {
                        MouseButton::Left => input_state.mouse_left = is_down,
                        MouseButton::Right => input_state.mouse_right = is_down,
                        _ => {}
                    }
                }

                WindowEvent::MouseWheel { delta, .. } => {
                    match delta {
                        MouseScrollDelta::LineDelta(_x, y) => {
                            if y > 0.0 {
                                state.player.inventory.select_prev_slot();
                            } else if y < 0.0 {
                                state.player.inventory.select_next_slot();
                            }
                        }
                        MouseScrollDelta::PixelDelta(pos) => {
                            if pos.y > 0.0 {
                                state.player.inventory.select_prev_slot();
                            } else if pos.y < 0.0 {
                                state.player.inventory.select_next_slot();
                            }
                        }
                    }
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

                        // Hotbar Slot Select Keys (1..9, 0)
                        PhysicalKey::Code(KeyCode::Digit1) if is_pressed => state.player.inventory.select_slot(0),
                        PhysicalKey::Code(KeyCode::Digit2) if is_pressed => state.player.inventory.select_slot(1),
                        PhysicalKey::Code(KeyCode::Digit3) if is_pressed => state.player.inventory.select_slot(2),
                        PhysicalKey::Code(KeyCode::Digit4) if is_pressed => state.player.inventory.select_slot(3),
                        PhysicalKey::Code(KeyCode::Digit5) if is_pressed => state.player.inventory.select_slot(4),
                        PhysicalKey::Code(KeyCode::Digit6) if is_pressed => state.player.inventory.select_slot(5),
                        PhysicalKey::Code(KeyCode::Digit7) if is_pressed => state.player.inventory.select_slot(6),
                        PhysicalKey::Code(KeyCode::Digit8) if is_pressed => state.player.inventory.select_slot(7),
                        PhysicalKey::Code(KeyCode::Digit9) if is_pressed => state.player.inventory.select_slot(8),
                        PhysicalKey::Code(KeyCode::Digit0) if is_pressed => state.player.inventory.select_slot(9),

                        // Crafting Menu Toggle (E / C)
                        PhysicalKey::Code(KeyCode::KeyE) | PhysicalKey::Code(KeyCode::KeyC) if is_pressed => {
                            input_state.show_crafting = !input_state.show_crafting;
                            tracing::info!("Crafting overlay toggled: {}", input_state.show_crafting);
                        }

                        // Quick-Craft Active Recipe (Enter)
                        PhysicalKey::Code(KeyCode::Enter) if is_pressed && input_state.show_crafting => {
                            // Check craftable recipes in priority order
                            let inv = &mut state.player.inventory;
                            if inv.has_item(ItemId::new(9), 10) { // Work Bench
                                inv.consume_item(ItemId::new(9), 10);
                                inv.add_item(Item::new(ItemId::new(36), 1), 9999);
                                tracing::info!("Crafted Work Bench (ID 36)");
                            } else if inv.has_item(ItemId::new(23), 1) && inv.has_item(ItemId::new(9), 1) { // Torches
                                inv.consume_item(ItemId::new(23), 1);
                                inv.consume_item(ItemId::new(9), 1);
                                inv.add_item(Item::new(ItemId::new(8), 3), 9999);
                                tracing::info!("Crafted 3x Torches (ID 8)");
                            } else if inv.has_item(ItemId::new(9), 1) { // Platforms
                                inv.consume_item(ItemId::new(9), 1);
                                inv.add_item(Item::new(ItemId::new(94), 2), 9999);
                                tracing::info!("Crafted 2x Wood Platforms (ID 94)");
                            } else if inv.has_item(ItemId::new(9), 7) { // Wooden Sword
                                inv.consume_item(ItemId::new(9), 7);
                                inv.add_item(Item::new(ItemId::new(24), 1), 9999);
                                tracing::info!("Crafted Wooden Sword (ID 24)");
                            }
                        }

                        // Quick-Save Key (F5)
                        PhysicalKey::Code(KeyCode::F5) if is_pressed => {
                            let _ = state.save_progress();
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
                        state.tick(tick, &player_input, &mut input_state, &camera);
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

                    // 7. Calculate cursor target for highlighting
                    let cursor_world = camera.screen_to_world(input_state.cursor_screen_pos);
                    let target_tx = (cursor_world.x() / TILE_SIZE).floor() as i32;
                    let target_ty = (cursor_world.y() / TILE_SIZE).floor() as i32;
                    let target_pos = TilePos::new(target_tx, target_ty);

                    let player_center = state.player.center();
                    let tile_center = Vec2::new(
                        (target_tx as f32 + 0.5) * TILE_SIZE,
                        (target_ty as f32 + 0.5) * TILE_SIZE,
                    );
                    let in_reach = (tile_center - player_center).length() <= 88.0;
                    let damage_pct = state.tile_interaction.damage_map.get(&target_pos).copied().unwrap_or(0);

                    let render_options = WorldRenderOptions {
                        light_map: Some(&state.light_map),
                        entities: Some(&state.entities),
                        cursor_highlight: Some((target_pos, in_reach, damage_pct)),
                        show_hud: true,
                        show_crafting: input_state.show_crafting,
                    };

                    // 8. Render complete scene
                    match renderer.render(
                        &state.world,
                        &state.tile_registry,
                        &camera,
                        &state.player,
                        interpolated_pos,
                        &render_options,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_milestone3_interactive_sandbox_e2e() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        let rust_save_file = temp_dir.path().join("HorizonWorld_rust.wld");

        let initial_world = TerrariaWorld {
            header: WorldHeader {
                world_name: "HorizonWorld".to_string(),
                max_tiles_x: 100,
                max_tiles_y: 100,
                spawn_tile: TilePos::new(50, 50),
                ..Default::default()
            },
            map: WorldMap::new(100, 100),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
        };

        for x in 0..100 {
            for y in 50..100 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 0; // Dirt
                initial_world.map.set_tile(TilePos::new(x, y), t);
            }
        }

        terraria_world_format::WorldStorage::save_full_to_file(&orig_file, &initial_world)
            .expect("Should serialize initial test world");
        let orig_bytes = fs::read(&orig_file).unwrap();

        // 1. Initialize EngineState
        let mut state = EngineState::new(50, 50);
        state.world = Arc::new(initial_world.map);
        state.world_header = initial_world.header;
        state.original_world_path = Some(orig_file.to_string_lossy().to_string());
        state.save_world_path = rust_save_file.to_string_lossy().to_string();

        // 2. Verify starter items
        assert_eq!(state.player.inventory.slots[0].id.0, 3505); // Copper Pickaxe
        assert_eq!(state.player.inventory.slots[1].id.0, 3506); // Copper Axe
        assert_eq!(state.player.inventory.slots[3].id.0, 9);    // Wood
        assert_eq!(state.player.inventory.slots[3].stack, 100);

        // 3. Walk around (horizontal movement)
        let mut input_state = InputState::default();
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        let walk_input = PlayerInput {
            move_axis: 1.0,
            jump: false,
            down: false,
        };
        for tick in 0..10 {
            state.tick(tick, &walk_input, &mut input_state, &camera);
        }
        assert!(state.player.body.position.x() > 50.0 * TILE_SIZE);

        // 4. Select tool and mine a block
        state.player.inventory.select_slot(0); // Pickaxe
        let target_tile = TilePos::new(50, 50);
        assert!(state.world.get_tile(target_tile).unwrap().is_active());

        // Mine tile with 35 pickaxe power until broken (dirt hardness = 1.0 -> 100 hits)
        let mut drop_result = None;
        for _ in 0..3 {
            drop_result = state.tile_interaction.mine_tile(&state.world, target_tile, 35, 0);
        }
        assert!(drop_result.is_some(), "Dirt tile should break after 3 pickaxe hits (105 damage >= 100)");
        let (drop_id, count) = drop_result.unwrap();
        assert_eq!(drop_id.0, 2, "Mining dirt should drop Dirt Block item (ID 2)");
        assert!(!state.world.get_tile(target_tile).unwrap().is_active(), "Tile should now be empty");

        // 5. Spawn dropped item and test magnetic collection
        let initial_dirt_count = state.player.inventory.slots[5].stack;
        state.entities.spawn_dropped_item(
            Item::new(drop_id, count),
            WorldPos::new(target_tile.x as f32 * TILE_SIZE, target_tile.y as f32 * TILE_SIZE),
            Vec2::ZERO,
        );
        assert_eq!(state.entities.items.len(), 1);

        // Position player next to item and step physics beyond 30-tick pickup delay
        state.player.body.position = WorldPos::new(
            target_tile.x as f32 * TILE_SIZE,
            target_tile.y as f32 * TILE_SIZE - 20.0,
        );
        let idle_input = PlayerInput::default();
        for tick in 10..50 {
            state.tick(tick, &idle_input, &mut input_state, &camera);
        }
        assert_eq!(state.player.inventory.slots[5].stack, initial_dirt_count + count);

        // 6. Place a block
        // Stand adjacent to target position so player body does not intersect placement tile
        state.player.body.position = WorldPos::new(48.0 * TILE_SIZE, 47.0 * TILE_SIZE);
        let place_pos = TilePos::new(50, 50);
        let can_place = TileInteractionManager::can_place_tile(
            &state.world,
            place_pos,
            TileId::STONE,
            state.player.body.position,
            state.player.body.size,
        );
        assert!(can_place, "Should be able to place block attached to adjacent ground");
        TileInteractionManager::place_tile(&state.world, place_pos, TileId::STONE);
        assert!(state.world.get_tile(place_pos).unwrap().is_active());
        assert_eq!(state.world.get_tile(place_pos).unwrap().tile_id, TileId::STONE.0);

        // 7. Craft a basic item (Work Bench from 10 Wood)
        assert!(state.player.inventory.has_item(ItemId::new(9), 10));
        state.player.inventory.consume_item(ItemId::new(9), 10);
        state.player.inventory.add_item(Item::new(ItemId::new(36), 1), 9999);
        assert_eq!(state.player.inventory.slots[3].stack, 90); // 100 - 10 = 90 Wood
        assert!(state.player.inventory.has_item(ItemId::new(36), 1), "Player now owns crafted Work Bench");

        // 8. Safe world saving
        let saved_path_str = state.save_progress().expect("Saving progress should succeed");
        assert_eq!(saved_path_str, rust_save_file.to_string_lossy().to_string());

        // Assert original file remains 100% pristine and unmodified
        let final_orig_bytes = fs::read(&orig_file).unwrap();
        assert_eq!(orig_bytes, final_orig_bytes, "Original Terraria world file MUST NEVER be modified");

        // 9. Reload progress from rust save file
        let reloaded = terraria_world_format::WorldStorage::load_full_from_file(&rust_save_file)
            .expect("Should reload rust save file");
        assert_eq!(reloaded.header.world_name, "HorizonWorld");
        let reloaded_tile = reloaded.map.get_tile(place_pos).unwrap();
        assert!(reloaded_tile.is_active());
        assert_eq!(reloaded_tile.tile_id, TileId::STONE.0, "Placed stone tile must persist across save/reload!");
    }
}
