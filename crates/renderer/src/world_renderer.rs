//! High-performance 2D WGPU tile map, liquid, and entity renderer.
//!
//! Features:
//! - Full Terraria XNB texture atlas integration (Dirt, Stone, Grass, Trees, Walls, Ores, Player).
//! - 47-state bitmask autotiler with slope geometry mapping.
//! - Tree trunk framing and leafy canopy rendering via `Tree_Tops_0`.
//! - Layered, direction-aware Terraria player character animation.
//! - Frustum culling and sub-pixel render interpolation.

use glam::{Mat4, Vec2};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, OnceLock};
use terraria_asset_loader::prelude::{AssetManager, AtlasRect};
use terraria_core::constants::TILE_SIZE;
use terraria_core::coords::{ChunkPos, TilePos, WorldPos};
use terraria_core::ids::WallId;
use terraria_core::menu_ui::{
    MenuLayout, APP_TITLE, APP_VERSION, SCROLL_MORE_ABOVE_LABEL, SCROLL_MORE_BELOW_LABEL,
};
use terraria_core::minimap::{MapView, Minimap};
use terraria_core::types::{Direction, LiquidType, SlopeType};
use terraria_entities::prelude::EntityManager;
use terraria_lighting::prelude::{LightColor, LightMap};
use terraria_player::prelude::{PlayerState, PLAYER_WIDTH};
use terraria_world::prelude::{
    compute_tile_frame, is_frame_important, Tile, TileRegistry, WorldMap,
};
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::camera::Camera2D;
use crate::color_map::{get_liquid_color, get_tile_color, get_wall_color, player_colors};
use crate::pipeline::{CameraUniform, PostProcessPipeline, Vertex2D, SHADER_SOURCE};

#[derive(Clone, Copy)]
pub struct ReforgeView<'a> {
    pub item: &'a terraria_items::prelude::Item,
    pub item_name: Option<&'a str>,
    pub cost: Option<i64>,
    pub affordable: bool,
}

/// Atmospheric weather, celestial, and biome background visual parameters passed via [`WorldRenderOptions`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeatherVisualState {
    /// Precipitation intensity in `0.0..=1.0` (slanted rain streaks or snow in Snow biome).
    pub rain_intensity: f32,
    /// Horizontal wind velocity factor in `-1.0..=1.0` driving rain slant and snow/sand drift.
    pub wind_speed: f32,
    /// Whether the camera is in a Snow / Tundra biome (renders drifting snowflakes when raining).
    pub is_snow_biome: bool,
    /// Whether a Desert Sandstorm is actively blowing.
    pub is_sandstorm: bool,
    /// Whether a Lantern Night celebratory sky event is active.
    pub is_lantern_night: bool,
    /// Whether a Blood Moon event is active.
    pub is_blood_moon: bool,
    /// Whether a daytime Solar Eclipse event is active.
    pub is_eclipse: bool,
    /// Current lunar cycle phase (`0..=7`: `0`=Full, `4`=New).
    pub moon_phase: u8,
    /// Optional explicit `Background_{id}` atlas override for biome parallax scrolling.
    pub biome_bg_id: Option<u16>,
}

/// Dynamic visual layer and HUD configuration.
#[derive(Clone)]
pub struct WorldRenderOptions<'a> {
    pub menu_frontend: bool,
    pub parallax_enabled: bool,
    pub minimap: Option<&'a Minimap>,
    pub map_view: Option<&'a MapView>,
    pub remote_players: Option<&'a BTreeMap<u8, PlayerState>>,
    pub forest_background: bool,
    pub journey_difficulty: Option<terraria_core::journey_ui::JourneyDifficultyView>,
    pub goblin_invasion_progress: Option<f32>,
    pub light_map: Option<&'a LightMap>,
    pub entities: Option<&'a EntityManager>,
    pub cursor_highlight: Option<(TilePos, bool, i32)>, // (tile, in_reach, damage_percent)
    pub fishing_line: Option<(WorldPos, bool)>,
    pub show_hud: bool,
    pub respawn_ticks: Option<u16>,
    pub show_crafting: bool,
    pub crafting_page: Option<&'a terraria_core::crafting_ui::CraftingView>,
    pub open_chest: Option<&'a [terraria_items::prelude::Item]>,
    pub active_npc_dialogue: Option<(&'a str, &'a str, bool, bool, bool)>, // (npc_name, text, has_shop, has_heal, has_curse)
    pub shop_items: Option<&'a [terraria_items::prelude::ShopItem]>,
    pub offers_reforge: bool,
    pub reforge: Option<ReforgeView<'a>>,
    pub housing_query: Option<(TilePos, &'a str, bool)>, // (tile, message, is_suitable)
    pub ambient_tint: [f32; 4],
    pub is_daytime: bool,
    pub time_of_day: f32,
    pub slime_rain: bool,
    pub surface_layer: f32,
    pub menu_view: Option<(&'a str, &'a [String], usize, &'a str)>,
    pub ui_scale: f32,
    pub combat_text: Option<&'a [crate::combat_text::CombatTextEntry]>,
    pub particles: Option<&'a [crate::particles::Particle]>,
    pub announcements: Option<&'a [crate::combat_text::ChatLine]>,
    pub smart_cursor_target: Option<TilePos>,
    pub echo_sight: bool,
    pub breath_ratio: Option<(i32, i32)>, // (breath, breath_max)
    /// Active WGSL biome, monolith, weather, or event screen post-processing shader state.
    pub screen_effect: crate::shaders::ScreenEffectState,
    /// Animation clock (seconds) forwarded to [`crate::shaders::POST_PROCESS_WGSL`].
    pub screen_effect_time: f32,
    /// Optional Guide NPC Crafting Lookup panel state.
    pub guide_lookup: Option<&'a crate::terraria_ui::GuideLookupView>,
    /// Optional in-game Bestiary browser state.
    pub bestiary_browser: Option<&'a crate::terraria_ui::BestiaryBrowserView>,
    /// Optional full Journey Mode Powers state.
    pub journey_powers: Option<&'a crate::terraria_ui::JourneyPowersState>,
    /// Controls visibility of the full Journey Mode Powers panel when `journey_powers` is `Some`.
    pub show_journey_powers: bool,
    /// Optional Achievements & Emotes panel view.
    pub achievements_ui: Option<&'a crate::terraria_ui::AchievementsPanelView<'a>>,
    /// Optional timed HUD achievement unlock toast banner.
    pub achievement_toast: Option<&'a crate::terraria_ui::AchievementToast>,
    /// Optional Teleportation Pylons and Town NPC / Boss pins overlaid onto the fullscreen map (`M`).
    pub map_pins: Option<&'a crate::terraria_ui::MapOverlayPins>,
    /// Optional 12-piece Informational Accessories HUD readout displayed beneath the minimap.
    pub info_hud: Option<&'a crate::terraria_ui::InfoHudReadout>,
    /// Atmospheric weather, celestial phase, and biome parallax background visual state.
    pub weather_visuals: WeatherVisualState,
    /// Optional explicit bottom-center Boss Health Bar view (overrides automatic entity scan when `Some`).
    pub boss_health_bar: Option<crate::terraria_ui::BossHealthBarView>,
    /// Optional explicit bottom-right Invasion / Event Progress Banner view (overrides `goblin_invasion_progress` when `Some`).
    pub invasion_banner: Option<crate::terraria_ui::InvasionBannerView>,
    /// Optional actively mined tile and normalized damage progress (`0.0..=1.0`) for progressive 4-stage crack overlays.
    pub active_mining_tile: Option<(TilePos, f32)>,
    /// Whether the Town NPC dialogue window displays a clickable `"Happiness"` button.
    pub npc_happiness_button: bool,
}

impl<'a> Default for WorldRenderOptions<'a> {
    fn default() -> Self {
        Self {
            menu_frontend: false,
            parallax_enabled: true,
            minimap: None,
            map_view: None,
            remote_players: None,
            forest_background: false,
            journey_difficulty: None,
            goblin_invasion_progress: None,
            light_map: None,
            entities: None,
            cursor_highlight: None,
            fishing_line: None,
            show_hud: false,
            respawn_ticks: None,
            show_crafting: false,
            crafting_page: None,
            open_chest: None,
            active_npc_dialogue: None,
            shop_items: None,
            offers_reforge: false,
            reforge: None,
            housing_query: None,
            ambient_tint: [1.0, 1.0, 1.0, 1.0],
            is_daytime: true,
            time_of_day: 16200.0,
            slime_rain: false,
            surface_layer: 250.0,
            menu_view: None,
            ui_scale: 1.0,
            combat_text: None,
            particles: None,
            announcements: None,
            smart_cursor_target: None,
            echo_sight: false,
            breath_ratio: None,
            screen_effect: crate::shaders::ScreenEffectState::default(),
            screen_effect_time: 0.0,
            guide_lookup: None,
            bestiary_browser: None,
            journey_powers: None,
            show_journey_powers: false,
            achievements_ui: None,
            achievement_toast: None,
            map_pins: None,
            info_hud: None,
            weather_visuals: WeatherVisualState::default(),
            boss_health_bar: None,
            invasion_banner: None,
            active_mining_tile: None,
            npc_happiness_button: false,
        }
    }
}

/// Returns a 5x7 bitmap (7 rows of 5-bit row masks, MSB on left) for ASCII characters 32..=126.
fn glyph_5x7(c: char) -> [u8; 7] {
    match c {
        'A' | 'a' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' | 'b' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' | 'c' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' | 'd' => [
            0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
        ],
        'E' | 'e' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' | 'f' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' | 'g' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' | 'h' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' | 'i' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' | 'j' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100,
        ],
        'K' | 'k' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' | 'l' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' | 'm' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' | 'n' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' | 'o' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' | 'p' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' | 'q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' | 'r' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' | 's' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' | 't' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' | 'u' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' | 'v' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' | 'w' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
        'X' | 'x' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' | 'y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' | 'z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        ':' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
        ],
        ';' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b01000,
        ],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100,
        ],
        ',' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000,
        ],
        '!' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '?' => [
            0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '(' => [
            0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010,
        ],
        ')' => [
            0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000,
        ],
        '\'' => [
            0b00100, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
        '%' => [
            0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011,
        ],
        '&' => [
            0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101,
        ],
        '<' => [
            0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010,
        ],
        '>' => [
            0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000,
        ],
        '*' => [
            0b00000, 0b10101, 0b01110, 0b11111, 0b01110, 0b10101, 0b00000,
        ],
        '[' => [
            0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110,
        ],
        ']' => [
            0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110,
        ],
        '_' => [0, 0, 0, 0, 0, 0, 0b11111],
        _ => [0; 7],
    }
}

/// Orchestrates full-scene 2D hardware-accelerated rendering for Terraria-Rust.
pub struct WorldRenderer {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub size: PhysicalSize<u32>,
    pub render_pipeline: wgpu::RenderPipeline,
    pub post_process: PostProcessPipeline,

    pub camera_buffer: wgpu::Buffer,
    pub camera_bind_group: wgpu::BindGroup,
    pub camera_uniform: CameraUniform,

    pub diffuse_texture: wgpu::Texture,
    pub diffuse_bind_group: wgpu::BindGroup,

    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub vertex_capacity: usize,
    pub index_capacity: usize,

    pub cpu_vertices: Vec<Vertex2D>,
    pub cpu_indices: Vec<u32>,

    pub asset_manager: Arc<AssetManager>,
    missing_terrain_textures: HashSet<(u16, bool)>,
    terrain_loads_left: u8,
    pub animation_time: f32,
    pub pet_facing_left: std::collections::HashMap<u32, bool>,
}

impl WorldRenderer {
    fn emit_evil_npc(
        &mut self,
        npc: &terraria_entities::npc::Npc,
        atlas_w: f32,
        atlas_h: f32,
        light: [f32; 4],
    ) {
        let Some(rect) = self
            .asset_manager
            .get_npc_atlas_rect(npc.npc_type.0 as i16)
            .copied()
        else {
            return;
        };
        // Frame counts checked against the local retail sheets; spacing is included in each row.
        let frames = match npc.npc_type.0 {
            6 | 173 => 4,
            23 => 2,
            181 => 16,
            239 => 5,
            240 | 266 => 8,
            _ => 1,
        };
        let height = rect.height / frames;
        let frame = if npc.npc_type.0 == 266 {
            npc.animation_frame % 4 + if npc.ai_state[0] == 1.0 { 4 } else { 0 }
        } else {
            npc.animation_frame % frames
        };
        let mut uv = rect.sub_uv(
            0,
            (frame * height) as i32,
            rect.width,
            height,
            atlas_w,
            atlas_h,
        );
        if !matches!(npc.npc_type.0, 7..=15 | 266 | 267) && npc.direction == Direction::Right {
            uv.swap(0, 2);
        }
        let scale = if matches!(npc.npc_type.0, 13..=15) && matches!(npc.game_mode, 1 | 2) {
            1.2
        } else {
            1.0
        };
        let size = Vec2::new(rect.width as f32, height as f32) * scale * npc.visual_scale;
        if npc.npc_type.0 == 266 {
            let alpha = if npc.for_the_worthy && npc.hp < npc.max_hp {
                1.0
            } else {
                ((1.0 - npc.hp as f32 / npc.max_hp as f32) * 1.6).clamp(0.03, 1.0)
            };
            for position in &npc.mirage_positions {
                let center = position.0 + npc.body.size * 0.5;
                self.emit_quad(
                    center - size * 0.5,
                    size,
                    uv,
                    [light[0], light[1] * 0.65, light[2], alpha],
                );
            }
        }
        let mut color = if npc.invulnerable_ticks > 0 {
            [1.0, 0.45, 0.45, 1.0]
        } else {
            light
        };
        color[3] *= npc.tint[3];
        let center = npc.body.center();
        let (sin, cos) = npc.rotation.sin_cos();
        let corner = |x: f32, y: f32| center + Vec2::new(x * cos - y * sin, x * sin + y * cos);
        let half = size * 0.5;
        let a = corner(-half.x, -half.y);
        let b = corner(half.x, -half.y);
        let c = corner(half.x, half.y);
        let d = corner(-half.x, half.y);
        self.emit_triangle(
            a,
            b,
            c,
            [uv[0], uv[1]],
            [uv[2], uv[1]],
            [uv[2], uv[3]],
            color,
        );
        self.emit_triangle(
            a,
            c,
            d,
            [uv[0], uv[1]],
            [uv[2], uv[3]],
            [uv[0], uv[3]],
            color,
        );
    }

    const INITIAL_VERTEX_CAPACITY: usize = 65_536;
    const INITIAL_INDEX_CAPACITY: usize = 98_304;

    /// Initializes WGPU graphics context, surface, pipelines, and dynamic buffers.
    pub async fn new_async(
        window: Arc<Window>,
        asset_manager: Arc<AssetManager>,
    ) -> Result<Self, String> {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance
            .create_surface(window)
            .map_err(|e| format!("Failed to create surface: {:?}", e))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| "Failed to find a compatible graphics adapter".to_string())?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Terraria World Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                },
                None,
            )
            .await
            .map_err(|e| format!("Failed to create device: {:?}", e))?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // 1. Camera Uniform Buffer & Bind Group
        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update(Mat4::orthographic_lh(
            0.0,
            width as f32,
            height as f32,
            0.0,
            -1000.0,
            1000.0,
        ));

        let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Camera Uniform Buffer"),
            size: std::mem::size_of::<CameraUniform>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        queue.write_buffer(&camera_buffer, 0, bytemuck::cast_slice(&[camera_uniform]));

        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Camera Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        // 2. Upload Texture Atlas
        let atlas_w = asset_manager.atlas.width;
        let atlas_h = asset_manager.atlas.height;

        let diffuse_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Terraria Texture Atlas"),
            size: wgpu::Extent3d {
                width: atlas_w,
                height: atlas_h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &diffuse_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &asset_manager.atlas.pixels,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(atlas_w * 4),
                rows_per_image: Some(atlas_h),
            },
            wgpu::Extent3d {
                width: atlas_w,
                height: atlas_h,
                depth_or_array_layers: 1,
            },
        );

        let diffuse_texture_view =
            diffuse_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let diffuse_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let diffuse_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Diffuse Texture Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let diffuse_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Diffuse Bind Group"),
            layout: &diffuse_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&diffuse_texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&diffuse_sampler),
                },
            ],
        });

        // 3. Render Pipeline Creation
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Tile Shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SOURCE.into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Tile Pipeline Layout"),
            bind_group_layouts: &[&camera_bind_group_layout, &diffuse_bind_group_layout],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Tile Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex2D::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        let post_process = PostProcessPipeline::new(&device, surface_format, width, height);

        // 4. Initial Vertex and Index Buffers
        let vertex_capacity = Self::INITIAL_VERTEX_CAPACITY;
        let index_capacity = Self::INITIAL_INDEX_CAPACITY;

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Dynamic Vertex Buffer"),
            size: (vertex_capacity * std::mem::size_of::<Vertex2D>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Dynamic Index Buffer"),
            size: (index_capacity * std::mem::size_of::<u32>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Ok(Self {
            surface,
            device,
            queue,
            config,
            size,
            render_pipeline,
            post_process,
            camera_buffer,
            camera_bind_group,
            camera_uniform,
            diffuse_texture,
            diffuse_bind_group,
            vertex_buffer,
            index_buffer,
            vertex_capacity,
            index_capacity,
            cpu_vertices: Vec::with_capacity(vertex_capacity),
            cpu_indices: Vec::with_capacity(index_capacity),
            asset_manager,
            missing_terrain_textures: HashSet::new(),
            terrain_loads_left: 0,
            animation_time: 0.0,
            pet_facing_left: std::collections::HashMap::new(),
        })
    }

    /// Synchronous constructor wrapping `new_async`.
    pub fn new(window: Arc<Window>, asset_manager: Arc<AssetManager>) -> Result<Self, String> {
        block_on(Self::new_async(window, asset_manager))
    }
}

/// Minimal zero-dependency synchronous runner for blocking on WGPU initialization futures.
fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};

    struct ThreadWaker(std::thread::Thread);
    impl Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }

    let thread = std::thread::current();
    let waker = Waker::from(Arc::new(ThreadWaker(thread)));
    let mut cx = Context::from_waker(&waker);
    let mut pinned = Box::pin(fut);
    loop {
        match pinned.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[cfg(test)]
pub(crate) fn block_on_for_tests<F: std::future::Future>(fut: F) -> F::Output {
    block_on(fut)
}

impl WorldRenderer {
    /// Resizes the surface and updates swapchain configuration.
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.post_process
                .ensure_scene_target(&self.device, new_size.width, new_size.height);
        }
    }

    /// Re-uploads `atlas` pixels into the renderer's GPU texture atlas after lazy asset inserts.
    pub fn update_atlas(&mut self, atlas: &terraria_asset_loader::atlas::TextureAtlas) {
        if atlas.width == 0 || atlas.height == 0 {
            return;
        }
        self.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.diffuse_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas.pixels,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(atlas.width * 4),
                rows_per_image: Some(atlas.height),
            },
            wgpu::Extent3d {
                width: atlas.width,
                height: atlas.height,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Re-uploads the renderer's owned [`AssetManager::atlas`] into the GPU texture atlas.
    pub fn upload_current_atlas(&mut self) {
        let atlas = &self.asset_manager.atlas;
        if atlas.width == 0 || atlas.height == 0 {
            return;
        }
        self.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.diffuse_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas.pixels,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(atlas.width * 4),
                rows_per_image: Some(atlas.height),
            },
            wgpu::Extent3d {
                width: atlas.width,
                height: atlas.height,
                depth_or_array_layers: 1,
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_frame_passes(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        target_width: u32,
        target_height: u32,
        sky_color: wgpu::Color,
        world_index_end: usize,
        total_index_count: usize,
        is_fullscreen_map: bool,
        options: &WorldRenderOptions<'_>,
    ) {
        let use_post_process = !is_fullscreen_map && options.screen_effect.is_active();
        if !use_post_process {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("World Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(sky_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if total_index_count > 0 {
                render_pass.set_pipeline(&self.render_pipeline);
                render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                render_pass.set_bind_group(1, &self.diffuse_bind_group, &[]);
                render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                render_pass
                    .set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..total_index_count as u32, 0, 0..1);
            }
            return;
        }

        // Two-pass WGSL post-processing:
        // Pass 1 renders world geometry into the offscreen scene texture.
        // Pass 2 runs POST_PROCESS_WGSL onto the target and draws crisp HUD/UI on top.
        self.post_process
            .ensure_scene_target(&self.device, target_width, target_height);
        let effect_time = if options.screen_effect_time > 0.0 {
            options.screen_effect_time
        } else {
            self.animation_time
        };
        let uniform = options.screen_effect.to_uniform(
            effect_time,
            [target_width.max(1) as f32, target_height.max(1) as f32],
        );
        self.post_process.update_uniform(&self.queue, &uniform);

        {
            let mut world_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Offscreen World Scene Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.post_process.scene_view(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(sky_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if world_index_end > 0 {
                world_pass.set_pipeline(&self.render_pipeline);
                world_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                world_pass.set_bind_group(1, &self.diffuse_bind_group, &[]);
                world_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                world_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                world_pass.draw_indexed(0..world_index_end as u32, 0, 0..1);
            }
        }

        {
            let mut composite_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Post-Process + Crisp HUD Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.post_process.draw_into_pass(&mut composite_pass);

            if total_index_count > world_index_end {
                composite_pass.set_pipeline(&self.render_pipeline);
                composite_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                composite_pass.set_bind_group(1, &self.diffuse_bind_group, &[]);
                composite_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                composite_pass
                    .set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                composite_pass.draw_indexed(
                    world_index_end as u32..total_index_count as u32,
                    0,
                    0..1,
                );
            }
        }
    }

    /// Advances animation timer for dynamic ore shimmering.
    #[inline]
    pub fn update_time(&mut self, delta_seconds: f32) {
        self.animation_time += delta_seconds;
        if self.animation_time > 10_000.0 {
            self.animation_time = 0.0;
        }
    }

    /// Renders a complete frame: background walls, foreground tiles, liquids, drops, and player.
    pub fn render(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        camera: &Camera2D,
        player: &PlayerState,
        interpolated_player_pos: WorldPos,
        options: &WorldRenderOptions,
    ) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // 1. Update Camera Uniform
        self.camera_uniform.update(camera.projection_matrix());
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );

        // 2. Prepare CPU Batches with Fast Viewport Culling
        self.cpu_vertices.clear();
        self.cpu_indices.clear();

        let (atmosphere, world_index_end, is_fullscreen_map) = self.emit_scene(
            world,
            registry,
            camera,
            player,
            interpolated_player_pos,
            options,
        );

        // 3. Upload Dynamic Geometry to GPU
        let vertex_count = self.cpu_vertices.len();
        let index_count = self.cpu_indices.len();

        if index_count > 0 {
            self.ensure_buffer_capacity(vertex_count, index_count);
            self.queue.write_buffer(
                &self.vertex_buffer,
                0,
                bytemuck::cast_slice(&self.cpu_vertices),
            );
            self.queue.write_buffer(
                &self.index_buffer,
                0,
                bytemuck::cast_slice(&self.cpu_indices),
            );
        }

        // 4. Dispatch Render Pass(es)
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Frame Command Encoder"),
            });

        let sky_color = self.compute_sky_clear_color(options, atmosphere);
        self.encode_frame_passes(
            &mut encoder,
            &view,
            self.config.width,
            self.config.height,
            sky_color,
            world_index_end,
            index_count,
            is_fullscreen_map,
            options,
        );

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    /// Renders a single frame to an off-screen RGBA buffer (for automated screenshots & differential testing).
    #[allow(clippy::too_many_arguments)]
    pub fn render_to_rgba(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        camera: &Camera2D,
        player: &PlayerState,
        interpolated_player_pos: WorldPos,
        width: u32,
        height: u32,
        options: &WorldRenderOptions,
    ) -> Result<Vec<u8>, String> {
        self.camera_uniform.update(camera.projection_matrix());
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );

        self.cpu_vertices.clear();
        self.cpu_indices.clear();

        let (atmosphere, world_index_end, is_fullscreen_map) = self.emit_scene(
            world,
            registry,
            camera,
            player,
            interpolated_player_pos,
            options,
        );

        let vertex_count = self.cpu_vertices.len();
        let index_count = self.cpu_indices.len();
        if index_count > 0 {
            self.ensure_buffer_capacity(vertex_count, index_count);
            self.queue.write_buffer(
                &self.vertex_buffer,
                0,
                bytemuck::cast_slice(&self.cpu_vertices),
            );
            self.queue.write_buffer(
                &self.index_buffer,
                0,
                bytemuck::cast_slice(&self.cpu_indices),
            );
        }

        // 2. Offscreen texture target
        let capture_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Capture Texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let capture_view = capture_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let unpadded_bytes_per_row = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row_padding = (align - unpadded_bytes_per_row % align) % align;
        let padded_bytes_per_row = unpadded_bytes_per_row + padded_bytes_per_row_padding;

        let output_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Capture Buffer"),
            size: (padded_bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Capture Encoder"),
            });

        let sky_color = self.compute_sky_clear_color(options, atmosphere);
        self.encode_frame_passes(
            &mut encoder,
            &capture_view,
            width,
            height,
            sky_color,
            world_index_end,
            index_count,
            is_fullscreen_map,
            options,
        );

        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: &capture_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &output_buffer,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        self.queue.submit(std::iter::once(encoder.finish()));

        let buffer_slice = output_buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|e| format!("{:?}", e))?
            .map_err(|e| format!("Buffer map failed: {:?}", e))?;

        let mapped_data = buffer_slice.get_mapped_range();
        let is_bgra = self.config.format == wgpu::TextureFormat::Bgra8UnormSrgb
            || self.config.format == wgpu::TextureFormat::Bgra8Unorm;

        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for row in 0..height {
            let row_start = (row * padded_bytes_per_row) as usize;
            let row_end = row_start + (width * 4) as usize;
            let row_bytes = &mapped_data[row_start..row_end];
            if is_bgra {
                for chunk in row_bytes.as_chunks::<4>().0 {
                    rgba.push(chunk[2]);
                    rgba.push(chunk[1]);
                    rgba.push(chunk[0]);
                    rgba.push(chunk[3]);
                }
            } else {
                rgba.extend_from_slice(row_bytes);
            }
        }

        drop(mapped_data);
        output_buffer.unmap();

        Ok(rgba)
    }

    /// Emits a single colored/textured axis-aligned quad into the CPU batch.
    #[inline]
    pub fn emit_quad(&mut self, top_left: Vec2, size: Vec2, uv_rect: [f32; 4], color: [f32; 4]) {
        let base_index = self.cpu_vertices.len() as u32;

        let [u0, v0, u1, v1] = uv_rect;
        let x0 = top_left.x;
        let y0 = top_left.y;
        let x1 = top_left.x + size.x;
        let y1 = top_left.y + size.y;

        self.cpu_vertices.push(Vertex2D {
            position: [x0, y0],
            uv: [u0, v0],
            color,
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x1, y0],
            uv: [u1, v0],
            color,
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x1, y1],
            uv: [u1, v1],
            color,
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x0, y1],
            uv: [u0, v1],
            color,
            desat: 0.0,
        });

        self.cpu_indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index + 2,
            base_index + 3,
            base_index,
        ]);
    }

    /// Emits an axis-aligned quad with independent 4-corner vertex colors `[tl, tr, br, bl]`
    /// for smooth bilinear tile lighting across block boundaries.
    #[inline]
    pub fn emit_quad_smooth(
        &mut self,
        top_left: Vec2,
        size: Vec2,
        uv_rect: [f32; 4],
        colors: [[f32; 4]; 4],
    ) {
        let base_index = self.cpu_vertices.len() as u32;

        let [u0, v0, u1, v1] = uv_rect;
        let x0 = top_left.x;
        let y0 = top_left.y;
        let x1 = top_left.x + size.x;
        let y1 = top_left.y + size.y;

        self.cpu_vertices.push(Vertex2D {
            position: [x0, y0],
            uv: [u0, v0],
            color: colors[0],
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x1, y0],
            uv: [u1, v0],
            color: colors[1],
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x1, y1],
            uv: [u1, v1],
            color: colors[2],
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x0, y1],
            uv: [u0, v1],
            color: colors[3],
            desat: 0.0,
        });

        self.cpu_indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index + 2,
            base_index + 3,
            base_index,
        ]);
    }

    /// Emits an axis-aligned quad with independent 4-corner vertex colors `[tl, tr, br, bl]`
    /// interpolated smoothly across the quad by the GPU.
    #[inline]
    pub fn emit_quad_corner_colors(
        &mut self,
        pos: Vec2,
        size: Vec2,
        uv: [f32; 4],
        corners: [[f32; 4]; 4],
    ) {
        self.emit_quad_smooth(pos, size, uv, corners);
    }

    /// Emits a single triangle into the CPU batch (used for slopes).
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn emit_triangle(
        &mut self,
        p0: Vec2,
        p1: Vec2,
        p2: Vec2,
        uv0: [f32; 2],
        uv1: [f32; 2],
        uv2: [f32; 2],
        color: [f32; 4],
    ) {
        self.emit_triangle_smooth(p0, p1, p2, uv0, uv1, uv2, [color, color, color]);
    }

    /// Emits a single triangle with per-vertex colors for smooth-lit sloped tiles.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn emit_triangle_smooth(
        &mut self,
        p0: Vec2,
        p1: Vec2,
        p2: Vec2,
        uv0: [f32; 2],
        uv1: [f32; 2],
        uv2: [f32; 2],
        colors: [[f32; 4]; 3],
    ) {
        let base_index = self.cpu_vertices.len() as u32;

        self.cpu_vertices.push(Vertex2D {
            position: [p0.x, p0.y],
            uv: uv0,
            color: colors[0],
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [p1.x, p1.y],
            uv: uv1,
            color: colors[1],
            desat: 0.0,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [p2.x, p2.y],
            uv: uv2,
            color: colors[2],
            desat: 0.0,
        });

        self.cpu_indices
            .extend_from_slice(&[base_index, base_index + 1, base_index + 2]);
    }

    /// Emits a quad centered at `center` with `size`, rotated by `rotation` radians clockwise.
    pub fn emit_rotated_quad(
        &mut self,
        center: Vec2,
        size: Vec2,
        uv: [f32; 4],
        color: [f32; 4],
        rotation: f32,
    ) {
        let (sin, cos) = rotation.sin_cos();
        let corner = |x: f32, y: f32| center + Vec2::new(x * cos - y * sin, x * sin + y * cos);
        let half = size * 0.5;
        let a = corner(-half.x, -half.y);
        let b = corner(half.x, -half.y);
        let c = corner(half.x, half.y);
        let d = corner(-half.x, half.y);
        self.emit_triangle(
            a,
            b,
            c,
            [uv[0], uv[1]],
            [uv[2], uv[1]],
            [uv[2], uv[3]],
            color,
        );
        self.emit_triangle(
            a,
            c,
            d,
            [uv[0], uv[1]],
            [uv[2], uv[3]],
            [uv[0], uv[3]],
            color,
        );
    }

    fn emit_jittered_flame(
        &mut self,
        top_left: Vec2,
        size: Vec2,
        uv: [f32; 4],
        seed: u32,
        pivot_rot: Option<(Vec2, f32)>,
    ) {
        let flame_color = [1.0, 0.96, 0.92, 100.0 / 255.0];
        let step = (self.animation_time * 12.0) as u32;
        for pass in 0u32..7 {
            let h1 = seed
                .wrapping_mul(1_664_525)
                .wrapping_add(step.wrapping_mul(22_695_477))
                .wrapping_add(pass.wrapping_mul(1_013_904_223));
            let h2 = h1.wrapping_mul(214_013).wrapping_add(2_531_011);
            let dx = (((h1 >> 16) % 17) as f32 - 8.0) * 0.125;
            let dy = (((h2 >> 16) % 17) as f32 - 8.0) * 0.125;
            let base_center = top_left + size * 0.5 + Vec2::new(dx, dy);
            if let Some((pivot, rot)) = pivot_rot {
                let (sin, cos) = rot.sin_cos();
                let rel = base_center - pivot;
                let rot_center =
                    pivot + Vec2::new(rel.x * cos - rel.y * sin, rel.x * sin + rel.y * cos);
                self.emit_rotated_quad(rot_center, size, uv, flame_color, rot);
            } else {
                self.emit_quad(base_center - size * 0.5, size, uv, flame_color);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_underground_backdrop(
        &mut self,
        world: &WorldMap,
        min_tx: i32,
        min_ty: i32,
        max_tx: i32,
        max_ty: i32,
        surface_layer: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let surface_ty = surface_layer.floor() as i32;
        if max_ty < surface_ty {
            return;
        }
        let world_h = world.height_tiles as i32;
        let scan_top = (surface_ty.max(min_ty - 48)).clamp(0, world_h - 1);
        let scan_bot = (max_ty + 24).clamp(0, world_h - 1);
        if scan_bot < scan_top {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let backdrop_color = [0.012, 0.009, 0.018, 1.0];

        let cols = (max_tx - min_tx + 1).max(0) as usize;
        if cols == 0 {
            return;
        }
        let mut col_has_earth = vec![false; cols];
        let mut col_first_y = vec![None::<i32>; cols];

        for (i, tx) in (min_tx..=max_tx).enumerate() {
            let (earth, first) = crate::backdrop::column_terrain(world, tx, scan_top, scan_bot);
            col_has_earth[i] = earth;
            col_first_y[i] = first;
        }

        let mut span_start_tx: Option<i32> = None;
        let mut span_top_ty = 0i32;

        for (i, tx) in (min_tx..=max_tx).enumerate() {
            let lo = i.saturating_sub(2);
            let hi = (i + 2).min(cols.saturating_sub(1));
            let near_earth = col_has_earth[i] || (lo..=hi).any(|j| col_has_earth[j]);
            let col_top = if near_earth {
                let raw_top = col_first_y[i]
                    .or_else(|| (lo..=hi).filter_map(|j| col_first_y[j]).min())
                    .unwrap_or(surface_ty)
                    .max(surface_ty);
                if raw_top <= max_ty {
                    Some(raw_top.max(min_ty))
                } else {
                    None
                }
            } else {
                None
            };

            match (span_start_tx, col_top) {
                (Some(_), Some(top)) if top == span_top_ty => {}
                (Some(start), next) => {
                    let x = start as f32 * TILE_SIZE;
                    let w = (tx - start) as f32 * TILE_SIZE;
                    let y = span_top_ty as f32 * TILE_SIZE;
                    let h = (max_ty + 1 - span_top_ty) as f32 * TILE_SIZE;
                    if h > 0.0 {
                        self.emit_quad(Vec2::new(x, y), Vec2::new(w, h), white_uv, backdrop_color);
                    }
                    span_start_tx = next.map(|_| tx);
                    if let Some(top) = next {
                        span_top_ty = top;
                    }
                }
                (None, Some(top)) => {
                    span_start_tx = Some(tx);
                    span_top_ty = top;
                }
                (None, None) => {}
            }
        }

        if let Some(start) = span_start_tx {
            let x = start as f32 * TILE_SIZE;
            let w = (max_tx + 1 - start) as f32 * TILE_SIZE;
            let y = span_top_ty as f32 * TILE_SIZE;
            let h = (max_ty + 1 - span_top_ty) as f32 * TILE_SIZE;
            if h > 0.0 {
                self.emit_quad(Vec2::new(x, y), Vec2::new(w, h), white_uv, backdrop_color);
            }
        }
    }

    fn scan_sky_atmosphere(
        &self,
        world: &WorldMap,
        camera: &Camera2D,
        surface_layer: f32,
    ) -> SkyAtmosphereState {
        let cam_tile = camera.position.to_tile_pos();
        let world_w = world.width_tiles as i32;
        let world_h = world.height_tiles as i32;
        let min_tx = (cam_tile.x - 85).max(0);
        let max_tx = (cam_tile.x + 85).min(world_w - 1);
        let min_ty = (cam_tile.y - 62).max(0);
        let max_ty = (cam_tile.y + 62).min(world_h - 1);

        let mut grave_score = 0i32;
        let mut snow_count = 0i32;
        let mut sand_count = 0i32;
        let mut jungle_count = 0i32;
        let mut corrupt_count = 0i32;
        let mut crimson_count = 0i32;
        let mut hallow_count = 0i32;
        let mut dungeon_count = 0i32;
        let mut mushroom_count = 0i32;
        let mut shimmer_count = 0i32;
        let mut aetherium_count = 0i32;
        let mut sunflower_count = 0i32;

        for cy in min_ty.div_euclid(32)..=max_ty.div_euclid(32) {
            for cx in min_tx.div_euclid(32)..=max_tx.div_euclid(32) {
                let Some(chunk_lock) = world.get_chunk(ChunkPos::new(cx, cy)) else {
                    continue;
                };
                let chunk = chunk_lock.read();
                let x0 = (cx * 32).max(min_tx);
                let x1 = ((cx + 1) * 32 - 1).min(max_tx);
                let y0 = (cy * 32).max(min_ty);
                let y1 = ((cy + 1) * 32 - 1).min(max_ty);
                for ty in y0..=y1 {
                    let ly = ty.rem_euclid(32) as usize;
                    for tx in x0..=x1 {
                        let tile = chunk.get_tile(tx.rem_euclid(32) as usize, ly);
                        if tile.liquid_amount > 0 && tile.liquid().0 == LiquidType::Shimmer {
                            shimmer_count += 1;
                        }
                        if !tile.is_active() || tile.is_in_active() {
                            continue;
                        }
                        match tile.tile_id {
                            85 => grave_score += 1,
                            27 if tile.frame_y == 0
                                && tile.frame_x >= 0
                                && tile.frame_x % 36 == 0 =>
                            {
                                grave_score -= 4;
                                sunflower_count += 1;
                            }
                            70..=72 => mushroom_count += 1,
                            664 => aetherium_count += 1,
                            147 | 161 => snow_count += 1,
                            163 => {
                                snow_count += 1;
                                corrupt_count += 1;
                            }
                            200 => {
                                snow_count += 1;
                                crimson_count += 1;
                            }
                            164 => {
                                snow_count += 1;
                                hallow_count += 1;
                            }
                            53 | 396 | 397 => sand_count += 1,
                            112 | 398 | 400 => {
                                sand_count += 1;
                                corrupt_count += 1;
                            }
                            234 | 399 | 401 => {
                                sand_count += 1;
                                crimson_count += 1;
                            }
                            116 | 402 | 403 => {
                                sand_count += 1;
                                hallow_count += 1;
                            }
                            60..=62 | 69 | 74 | 226 | 384 => jungle_count += 1,
                            23..=25 | 32 | 661 => corrupt_count += 1,
                            199 | 201 | 203 | 352 | 662 => crimson_count += 1,
                            109 | 110 | 113 | 115 | 117 | 492 => hallow_count += 1,
                            41 | 43 | 44 => dungeon_count += 1,
                            _ => {}
                        }
                    }
                }
            }
        }

        if terraria_world::scene_effects::scan_scene_effects(world, cam_tile).ecto_mist {
            grave_score = grave_score.max(28);
        }
        let (graveyard_strength, lightning_flash) = if grave_score < 16 {
            (0.0, 0.0)
        } else {
            let strength = ((grave_score - 16) as f32 / 20.0).clamp(0.0, 1.0);
            let cycle = self.animation_time % 11.0;
            let lightning = if strength > 0.35 && cycle < 0.22 {
                (1.0 - cycle / 0.22) * strength * 0.45
            } else {
                0.0
            };
            (strength, lightning)
        };

        let evil_suppression = hallow_count + sunflower_count * 80;
        let corrupt_net = corrupt_count - evil_suppression;
        let crimson_net = crimson_count - evil_suppression;
        let hallow_net = hallow_count - (corrupt_count + crimson_count);
        let is_ocean_edge = world_w >= 1000
            && (cam_tile.y as f32) < surface_layer + 40.0
            && (cam_tile.x < 380 || cam_tile.x > world_w - 380);

        let biome = if shimmer_count >= 20 || aetherium_count >= 15 {
            SkyBiome::Aether
        } else if world_h >= 600 && cam_tile.y >= world_h - 180 {
            SkyBiome::Underworld
        } else if mushroom_count >= 100 {
            SkyBiome::Mushroom
        } else if dungeon_count >= 250 {
            SkyBiome::Dungeon
        } else if corrupt_net >= 300 || crimson_net >= 300 {
            if corrupt_net >= crimson_net {
                SkyBiome::Corruption
            } else {
                SkyBiome::Crimson
            }
        } else if hallow_net >= 125 {
            SkyBiome::Hallow
        } else if jungle_count >= 140 {
            SkyBiome::Jungle
        } else if is_ocean_edge {
            SkyBiome::Ocean
        } else if snow_count >= 1500 {
            SkyBiome::Snow
        } else if sand_count >= 1500 {
            SkyBiome::Desert
        } else {
            SkyBiome::Forest
        };

        SkyAtmosphereState {
            graveyard_strength,
            lightning_flash,
            biome,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_graveyard_vfx(
        &mut self,
        camera: &Camera2D,
        world_vertex_end: usize,
        graveyard_strength: f32,
        lightning_flash: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if graveyard_strength <= 0.0 {
            return;
        }
        let desat = (graveyard_strength * 0.65).clamp(0.0, 0.72);
        for v in &mut self.cpu_vertices[..world_vertex_end] {
            v.desat = desat;
        }

        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        if graveyard_strength >= 0.45 {
            let mist_alpha = ((graveyard_strength - 0.35) * 0.28).clamp(0.04, 0.20);
            let vw = camera.viewport_size.x;
            let vh = camera.viewport_size.y;
            for band in 0..4 {
                let drift = ((self.animation_time * (14.0 + band as f32 * 5.0))
                    + band as f32 * 210.0)
                    % (vw + 320.0)
                    - 160.0;
                let y = vh * (0.58 + band as f32 * 0.10);
                let h = vh * 0.18;
                self.emit_screen_quad(
                    camera,
                    Vec2::new(drift - vw * 0.25, y),
                    Vec2::new(vw * 0.75, h),
                    white_uv,
                    [
                        0.58,
                        0.62,
                        0.68,
                        mist_alpha * (0.7 + (band % 2) as f32 * 0.3),
                    ],
                );
            }
        }
        if lightning_flash > 0.01 {
            self.emit_screen_quad(
                camera,
                Vec2::ZERO,
                camera.viewport_size,
                white_uv,
                [0.86, 0.90, 1.0, lightning_flash * 0.22],
            );
        }
    }

    fn compute_sky_clear_color(
        &self,
        options: &WorldRenderOptions,
        atmosphere: SkyAtmosphereState,
    ) -> wgpu::Color {
        let [mut r, mut g, mut b] = compute_sky_clear_rgb(
            options.is_daytime,
            options.time_of_day,
            options.ambient_tint,
            atmosphere.biome,
            atmosphere.graveyard_strength,
            atmosphere.lightning_flash,
        );
        if options.weather_visuals.is_eclipse && options.is_daytime {
            r = (r * 0.32 + 0.08).clamp(0.0, 1.0);
            g = (g * 0.24 + 0.04).clamp(0.0, 1.0);
            b = (b * 0.18 + 0.02).clamp(0.0, 1.0);
        } else if options.weather_visuals.is_blood_moon && !options.is_daytime {
            r = (r.max(0.30)).clamp(0.0, 1.0);
            g = (g * 0.35).clamp(0.0, 1.0);
            b = (b * 0.35).clamp(0.0, 1.0);
        }
        wgpu::Color { r, g, b, a: 1.0 }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_hud_and_overlays(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        options: &WorldRenderOptions,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        // Sub-pass G: Screen-Space Floating Combat Text, Hotbar HUD & Health/Mana Bars (or Menu Overlay)
        if options.menu_view.is_none() {
            if let Some(entries) = options.combat_text {
                self.emit_combat_text(camera, entries, atlas_w, atlas_h, white_rect);
            }
        }

        if let Some((title, items, selected_idx, status_msg)) = options.menu_view {
            self.emit_main_menu_scaled(
                camera,
                (title, items, selected_idx, status_msg),
                white_uv,
                options.menu_frontend,
                options.ui_scale,
            );
        } else if options.show_hud {
            if let Some(ref banner) = options.invasion_banner {
                self.emit_invasion_banner_view(
                    camera,
                    banner,
                    options.ui_scale,
                    atlas_w,
                    atlas_h,
                    white_rect,
                );
            } else if let Some(progress) = options.goblin_invasion_progress {
                self.emit_invasion_progress_bar(
                    camera,
                    "Goblin Army",
                    progress,
                    atlas_w,
                    atlas_h,
                    white_rect,
                );
            }
            self.emit_hotbar_hud_with_options(
                camera,
                player,
                options.breath_ratio,
                atlas_w,
                atlas_h,
                white_rect,
            );
            if player.inventory_open {
                self.emit_equipment_ui(camera, player, atlas_w, atlas_h, white_rect);
            }
            self.emit_journey_difficulty(
                camera,
                options.journey_difficulty,
                atlas_w,
                atlas_h,
                white_uv,
            );
            if let Some(ref boss_view) = options.boss_health_bar {
                self.emit_boss_health_bar_view(
                    camera,
                    boss_view,
                    options.ui_scale,
                    atlas_w,
                    atlas_h,
                    white_rect,
                );
            }
            if let Some(entities) = options.entities {
                for (row, (message, _)) in entities.status_messages.iter().enumerate() {
                    self.emit_text(
                        camera,
                        Vec2::new(24.0, camera.viewport_size.y - 160.0 + row as f32 * 20.0),
                        message,
                        1.5,
                        [0.85, 0.65, 1.0, 1.0],
                        white_uv,
                    );
                }
                if options.boss_health_bar.is_none() {
                    let active_boss = entities.boss_hud_snapshot().or_else(|| {
                        entities
                            .npcs
                            .iter()
                            .find(|n| {
                                n.active
                                    && n.hp > 0
                                    && (n.boss
                                        || matches!(
                                            n.npc_type.0,
                                            4 | 13
                                                | 35
                                                | 50
                                                | 113
                                                | 125
                                                | 126
                                                | 127
                                                | 134
                                                | 222
                                                | 245
                                                | 262
                                                | 266
                                                | 370
                                                | 398
                                                | 636
                                                | 657
                                                | 668
                                        ))
                            })
                            .cloned()
                    });
                    if let Some(boss) = active_boss {
                        self.emit_boss_bar(camera, &boss, atlas_w, atlas_h, white_rect);
                    }
                }
            }

            if let Some(chest_items) = options.open_chest {
                self.emit_chest_ui(camera, chest_items, atlas_w, atlas_h, white_rect);
            }
        }

        // Sub-pass H: Screen-Space Crafting Menu
        if options.show_crafting {
            if let Some(page) = options.crafting_page {
                self.emit_crafting_menu(camera, page, white_rect, atlas_w, atlas_h);
            }
        }

        // Sub-pass I: Dialogue & Shop UI
        if let Some((npc_name, text, has_shop, has_heal, has_curse)) = options.active_npc_dialogue {
            self.emit_dialogue_ui_inner(
                camera,
                npc_name,
                text,
                has_shop,
                has_heal,
                has_curse,
                options.offers_reforge,
                options.npc_happiness_button,
                white_rect,
            );
            if let Some(shop_items) = options.shop_items {
                self.emit_shop_ui(camera, shop_items, atlas_w, atlas_h, white_rect);
            }
            if let Some(reforge) = options.reforge {
                self.emit_reforge_ui(camera, reforge, atlas_w, atlas_h, white_rect);
            }
        }

        // Debuffs and active positive buffs below Crafting/Chest panels when inventory is closed
        if options.show_hud && !player.inventory_open {
            let panel_below_hotbar = options.open_chest.is_some()
                || (options.show_crafting && options.crafting_page.is_some());
            let mut debuff_camera = *camera;
            if panel_below_hotbar {
                debuff_camera.position = WorldPos::new(
                    camera.position.x(),
                    camera.position.y() + 196.0 / camera.zoom,
                );
            }
            self.emit_debuffs(&debuff_camera, player, atlas_w, atlas_h, white_uv);
            self.emit_active_buffs(&debuff_camera, player, atlas_w, atlas_h, white_uv);
        }

        // Bottom-left Terraria chat & world-event announcements
        if options.menu_view.is_none() {
            if let Some(lines) = options.announcements {
                self.emit_announcements(camera, lines, atlas_w, atlas_h, white_rect);
            }
        }

        // Sub-pass J: Housing Query floating banner
        if let Some((query_pos, feedback, is_suitable)) = options.housing_query {
            self.emit_housing_query_ui(camera, query_pos, feedback, is_suitable, white_rect);
        }

        // Hovered item tooltip in HUD / Inventory / Chest / Shop with authentic Terraria rarity colors
        if options.show_hud && options.menu_view.is_none() && player.cursor_item.is_empty() {
            if let Some(hovered_item) = hovered_hud_or_inventory_item(camera, player, options) {
                self.emit_item_tooltip(camera, player.inventory_cursor, hovered_item, white_uv);
            }
        }

        // Sub-pass K: Death / Respawn HUD overlay
        if player.hp <= 0 && options.show_hud && options.menu_view.is_none() {
            self.emit_screen_quad(
                camera,
                Vec2::ZERO,
                camera.viewport_size,
                white_uv,
                [0.06, 0.01, 0.02, 0.44],
            );
            let box_w = 340.0;
            let box_h = 78.0;
            let box_pos = Vec2::new(
                (camera.viewport_size.x - box_w) * 0.5,
                camera.viewport_size.y * 0.42,
            );
            self.emit_screen_quad(
                camera,
                box_pos,
                Vec2::new(box_w, box_h),
                white_uv,
                [0.08, 0.05, 0.08, 0.88],
            );
            self.emit_screen_quad(
                camera,
                box_pos,
                Vec2::new(box_w, 2.0),
                white_uv,
                [0.75, 0.18, 0.22, 0.95],
            );
            let title = "KNOCKED OUT";
            self.emit_text(
                camera,
                Vec2::new(
                    box_pos.x + (box_w - title.len() as f32 * 12.0) * 0.5,
                    box_pos.y + 18.0,
                ),
                title,
                2.0,
                [0.95, 0.28, 0.28, 1.0],
                white_uv,
            );
            let timer_str = options.respawn_ticks.map_or_else(
                || "WAITING TO RESPAWN".to_string(),
                |ticks| {
                    let seconds = u32::from(ticks).div_ceil(terraria_core::constants::TICK_RATE);
                    format!("RESPAWN IN {seconds}S")
                },
            );
            self.emit_text(
                camera,
                Vec2::new(
                    box_pos.x + (box_w - timer_str.len() as f32 * 8.4) * 0.5,
                    box_pos.y + 48.0,
                ),
                &timer_str,
                1.4,
                [0.92, 0.88, 0.86, 0.95],
                white_uv,
            );
        }

        // Sub-pass L: Full Terraria 1.4.5.0 UI Overlays (Guide Lookup, Bestiary, Journey Powers,
        // Achievements & Emotes, and Achievement Unlock Toast Banner).
        if options.menu_view.is_none() {
            if let Some(guide) = options.guide_lookup {
                self.emit_guide_lookup_ui(
                    camera,
                    guide,
                    options.ui_scale,
                    atlas_w,
                    atlas_h,
                    white_uv,
                );
            }
            if let Some(bestiary) = options.bestiary_browser {
                self.emit_bestiary_browser_ui(
                    camera,
                    bestiary,
                    options.ui_scale,
                    atlas_w,
                    atlas_h,
                    white_uv,
                );
            }
            if options.show_journey_powers {
                if let Some(powers) = options.journey_powers {
                    self.emit_journey_powers_ui(
                        camera,
                        powers,
                        options.ui_scale,
                        atlas_w,
                        atlas_h,
                        white_uv,
                    );
                }
            }
            if let Some(achievements_ui) = options.achievements_ui {
                self.emit_achievements_panel_ui(
                    camera,
                    achievements_ui,
                    options.ui_scale,
                    white_uv,
                );
            }
            if let Some(toast) = options.achievement_toast {
                self.emit_achievement_toast(camera, toast, options.ui_scale, white_uv);
            }
            if options.show_hud {
                if let Some(info_hud) = options.info_hud {
                    let minimap_visible = options.minimap.is_some_and(|m| {
                        m.visible
                            && camera.viewport_size.x >= 600.0
                            && camera.viewport_size.y >= 400.0
                    });
                    self.emit_info_hud(
                        camera,
                        info_hud,
                        minimap_visible,
                        options.ui_scale,
                        white_uv,
                    );
                }
            }
        }
    }

    /// Load visible terrain assets into the existing atlas without re-uploading its other sheets.
    fn terrain_texture(&mut self, id: u16, is_wall: bool) -> Option<AtlasRect> {
        let lookup = |assets: &AssetManager| {
            if is_wall {
                assets.get_wall_atlas_rect(id).copied()
            } else {
                assets.get_tile_atlas_rect(id).copied()
            }
        };
        if let Some(rect) = lookup(&self.asset_manager) {
            return Some(rect);
        }
        if self.terrain_loads_left == 0 || self.missing_terrain_textures.contains(&(id, is_wall)) {
            return None;
        }
        let assets = Arc::get_mut(&mut self.asset_manager)?;
        self.terrain_loads_left -= 1;
        if is_wall {
            assets.load_wall_if_exists(id);
        } else {
            assets.load_tile_if_exists(id);
        }
        let Some(rect) = lookup(assets) else {
            self.missing_terrain_textures.insert((id, is_wall));
            return None;
        };
        let stride = assets.atlas.width * 4;
        let offset = u64::from(rect.pixel_y) * u64::from(stride) + u64::from(rect.pixel_x) * 4;
        self.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.diffuse_texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: rect.pixel_x,
                    y: rect.pixel_y,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &assets.atlas.pixels,
            wgpu::ImageDataLayout {
                offset,
                bytes_per_row: Some(stride),
                rows_per_image: Some(rect.height),
            },
            wgpu::Extent3d {
                width: rect.width,
                height: rect.height,
                depth_or_array_layers: 1,
            },
        );
        Some(rect)
    }

    /// Emits a background wall tile using genuine Terraria wall framing, paint, and coatings.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn emit_wall(
        &mut self,
        pos: TilePos,
        tile: &Tile,
        light_map: Option<&LightMap>,
        echo_sight: bool,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let has_paint_or_coating =
            tile.wall_color != 0 || tile.invisible_wall() || tile.fullbright_wall();
        let (paint_tint, is_fullbright) = if has_paint_or_coating {
            let Some(resolved) = resolve_paint_and_coating(
                tile.wall_color,
                tile.invisible_wall(),
                tile.fullbright_wall(),
                echo_sight,
            ) else {
                return;
            };
            resolved
        } else {
            ([1.0, 1.0, 1.0], false)
        };

        let wall_id = WallId(tile.wall_id);
        let px = pos.x as f32 * TILE_SIZE;
        let py = pos.y as f32 * TILE_SIZE;

        let wall_rect = self.terrain_texture(wall_id.0, true);
        let (uv, mut base_tint) = match wall_rect {
            Some(rect) => {
                // In Terraria's Wall_X.xnb (468x180 = 13x5 grid of 36x36 cells),
                // row 1, columns 1..=3 are the 3 fully enclosed seamless interior wall variations,
                // and the 16x16 core of each 36x36 cell sits at offset (+8, +8)!
                let var = (pos.x.wrapping_mul(17) ^ pos.y.wrapping_mul(31)).abs() % 3;
                let fx = (1 + var) * 36 + 8;
                let fy = 36 + 8;
                (
                    rect.sub_uv(fx, fy, 16, 16, atlas_w, atlas_h),
                    [0.78, 0.78, 0.78, 1.0],
                )
            }
            None => {
                let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
                let color = get_wall_color(wall_id);
                (white_uv, color)
            }
        };

        if has_paint_or_coating {
            base_tint[0] *= paint_tint[0];
            base_tint[1] *= paint_tint[1];
            base_tint[2] *= paint_tint[2];
        }

        if let Some(lm) = light_map {
            let corners = smooth_tile_corner_colors(lm, pos, base_tint, is_fullbright, 0.85, 0.04);
            self.emit_quad_corner_colors(Vec2::new(px, py), Vec2::splat(TILE_SIZE), uv, corners);
        } else {
            self.emit_quad(Vec2::new(px, py), Vec2::splat(TILE_SIZE), uv, base_tint);
        }
    }

    /// Emits a foreground solid tile, tree trunk & crown, or sloped geometry with paint and coatings.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn emit_tile(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        tile: &Tile,
        _registry: &TileRegistry,
        light_map: Option<&LightMap>,
        echo_sight: bool,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let has_paint_or_coating =
            tile.tile_color != 0 || tile.invisible_block() || tile.fullbright_block();
        let (paint_tint, is_fullbright) = if has_paint_or_coating {
            let Some(resolved) = resolve_paint_and_coating(
                tile.tile_color,
                tile.invisible_block(),
                tile.fullbright_block(),
                echo_sight,
            ) else {
                return;
            };
            resolved
        } else {
            ([1.0, 1.0, 1.0], false)
        };

        let px = pos.x as f32 * TILE_SIZE;
        let py = pos.y as f32 * TILE_SIZE;
        let tile_id = tile.tile_type();

        let (fx, fy) = if tile.frame_x >= 0 && tile.frame_y >= 0 {
            (tile.frame_x, tile.frame_y)
        } else if is_frame_important(tile.tile_id) {
            (0, 0)
        } else {
            compute_tile_frame(world, pos.x, pos.y)
        };

        let tile_rect = self.terrain_texture(tile.tile_id, false);
        let (_, cell_h) = multi_tile_cell_size(tile.tile_id, fy);
        let (uv_rect, mut base_tint) = match tile_rect {
            Some(rect) => {
                let uv = compute_multi_tile_uv_rect(rect, tile.tile_id, fx, fy, atlas_w, atlas_h);
                (uv, [1.0, 1.0, 1.0, 1.0])
            }
            None => {
                let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
                let color = get_tile_color(tile_id, pos.x, pos.y, self.animation_time);
                (white_uv, color)
            }
        };

        if has_paint_or_coating {
            base_tint[0] *= paint_tint[0];
            base_tint[1] *= paint_tint[1];
            base_tint[2] *= paint_tint[2];
        }

        let effective_light_map = if is_fullbright { None } else { light_map };
        let mut tint = if let Some(lm) = effective_light_map {
            let l = lm.get(pos);
            [
                base_tint[0] * l.r.clamp(0.05, 1.0),
                base_tint[1] * l.g.clamp(0.05, 1.0),
                base_tint[2] * l.b.clamp(0.05, 1.0),
                base_tint[3],
            ]
        } else {
            base_tint
        };
        if tile.is_in_active() {
            tint[0] *= 0.4;
            tint[1] *= 0.4;
            tint[2] *= 0.4;
        }

        if tile.tile_id == 617 {
            self.emit_relic(pos, tile, tint);
            return;
        }
        if tile.tile_id == 646 {
            if let Some(rect) = self.asset_manager.get_tile_atlas_rect(646) {
                let uv = rect.sub_uv(i32::from(fx), 0, 16, 20, atlas_w, atlas_h);
                self.emit_quad(Vec2::new(px, py - 4.0), Vec2::new(16.0, 20.0), uv, tint);
                if fx == 0 && fy == 0 {
                    if let Some(flame) = self.asset_manager.atlas.get("Flame_17") {
                        let fw = flame.width.min(18);
                        let fh = flame.height.min(22);
                        let flame_uv = flame.sub_uv(0, 0, fw, fh, atlas_w, atlas_h);
                        let seed = (pos.x as u32).wrapping_mul(73_856_093)
                            ^ (pos.y as u32).wrapping_mul(19_349_663);
                        self.emit_jittered_flame(
                            Vec2::new(px - 1.0, py - 4.0),
                            Vec2::new(fw as f32, fh as f32),
                            flame_uv,
                            seed,
                            None,
                        );
                    }
                }
            }
            return;
        }

        // Tree trunk, roots, leafy side branches & canopy specialized handling (Forest, Sakura, Yellow Willow, Ash, Gem)
        if matches!(tile.tile_id, 5 | 596 | 616 | 634 | 583..=589) {
            let evil_tree = if tile.tile_id == 5 {
                terraria_world::trees::tree_support(world, pos)
                    .and_then(|p| world.get_tile(p))
                    .map(|t| t.tile_id)
            } else {
                None
            };
            let (branch_sheet, tops_sheet, crown_w, crown_h, crown_stride, crown_dx, crown_dy) =
                match tile.tile_id {
                    596 => (
                        "Tree_Branches_29",
                        "Tree_Tops_29",
                        118,
                        96,
                        120,
                        -51.0,
                        -80.0,
                    ),
                    616 => (
                        "Tree_Branches_30",
                        "Tree_Tops_30",
                        118,
                        96,
                        120,
                        -51.0,
                        -80.0,
                    ),
                    _ if matches!(evil_tree, Some(23 | 661)) => {
                        ("Tree_Branches_1", "Tree_Tops_1", 80, 80, 82, -32.0, -64.0)
                    }
                    _ if matches!(evil_tree, Some(199 | 662)) => {
                        ("Tree_Branches_5", "Tree_Tops_5", 80, 80, 82, -32.0, -64.0)
                    }
                    _ => ("Tree_Branches_0", "Tree_Tops_0", 80, 80, 82, -32.0, -64.0),
                };

            if fy >= 198 && (fx == 44 || fx == 66) {
                // Leafy side branches live in Tree_Branches_*.xnb (84x126 = 2 cols x 3 rows of 42x42)
                if let Some(branch_rect) = self.asset_manager.atlas.get(branch_sheet) {
                    let branch_row = ((fy as i32 - 198) / 22).clamp(0, 2);
                    let col_x = if fx == 44 { 0 } else { 42 };
                    let branch_uv =
                        branch_rect.sub_uv(col_x, branch_row * 42, 40, 40, atlas_w, atlas_h);
                    // Left branch is in col (trunk_x - 1) with right-end at dx=37 -> draw_x = px - 18.0
                    // Right branch is in col (trunk_x + 1) with left-end at dx=4 -> draw_x = px - 7.0
                    let draw_x = if fx == 44 { px - 18.0 } else { px - 7.0 };
                    self.emit_quad(
                        Vec2::new(draw_x, py - 12.0),
                        Vec2::new(40.0, 40.0),
                        branch_uv,
                        tint,
                    );
                }
            } else if let Some(rect) = tile_rect {
                // Trunk, root flares, and bare branches in Tiles_5 / Tiles_596 / Tiles_616.
                // Top trunk markers (fx == 22, fy >= 198) are blank in the trunk sheet; sample standard bark (0, fy - 198).
                let (sample_fx, sample_fy) = if fy >= 198 && fx == 22 {
                    (0, (fy as i32 - 198).max(0))
                } else {
                    (fx as i32, fy as i32)
                };
                let style = match evil_tree {
                    Some(23 | 661) => 1,
                    Some(199 | 662) => 6,
                    _ => 0,
                };
                let tree_uv =
                    rect.sub_uv(sample_fx + style * 176, sample_fy, 20, 20, atlas_w, atlas_h);
                self.emit_quad(
                    Vec2::new(px - 2.0, py),
                    Vec2::new(20.0, 20.0),
                    tree_uv,
                    tint,
                );
            }

            // Tree Canopy Foliage Crown: render on the top-most trunk tile (fx <= 22 and no tree tile above)
            let has_tree_above = match world.get_tile(TilePos::new(pos.x, pos.y - 1)) {
                Some(t) => t.is_active() && matches!(t.tile_id, 5 | 596 | 616 | 634 | 583..=589),
                None => false,
            };
            if !has_tree_above && fx <= 22 && ((fy as i32) < 132 || (fy as i32) >= 198) {
                if let Some(tops_rect) = self.asset_manager.atlas.get(tops_sheet) {
                    let crown_var = (pos.x.abs() % 3) * crown_stride;
                    let crown_uv =
                        tops_rect.sub_uv(crown_var, 0, crown_w, crown_h, atlas_w, atlas_h);
                    self.emit_quad(
                        Vec2::new(px + crown_dx, py + crown_dy),
                        Vec2::new(crown_w as f32, crown_h as f32),
                        crown_uv,
                        tint,
                    );
                }
            }
            return;
        }

        // Short grass plants & flowers (Tiles_3.xnb has 16x20 cells that root 4px into the grass surface below)
        if tile.tile_id == 3 {
            if let Some(rect) = tile_rect {
                let plant_uv = rect.sub_uv(fx as i32, fy as i32, 16, 20, atlas_w, atlas_h);
                self.emit_quad(Vec2::new(px, py), Vec2::new(16.0, 20.0), plant_uv, tint);
                return;
            }
        }

        let mut corners = if let Some(lm) = light_map {
            smooth_tile_corner_colors(lm, pos, base_tint, is_fullbright, 1.0, 0.05)
        } else {
            [base_tint; 4]
        };
        if tile.is_in_active() {
            for c in &mut corners {
                c[0] *= 0.4;
                c[1] *= 0.4;
                c[2] *= 0.4;
            }
        }

        let draw_y = match tile.tile_id {
            27 | 73 | 82 | 83 | 84 | 85 | 185 | 186 | 187 => py + 2.0,
            _ => py,
        };
        let draw_h = if matches!(tile.tile_id, 13 | 26) && cell_h == 18 {
            18.0
        } else {
            TILE_SIZE
        };
        let slope = tile.slope();
        let origin = if slope == SlopeType::None {
            Vec2::new(px, draw_y)
        } else {
            Vec2::new(px, py)
        };
        match tile_slope_geometry(slope, origin, draw_h, uv_rect, corners) {
            TileSlopeGeometry::Quad {
                top_left,
                size,
                uv,
                colors,
            } => {
                self.emit_quad_corner_colors(top_left, size, uv, colors);
            }
            TileSlopeGeometry::Triangle {
                positions,
                uvs,
                colors,
            } => {
                self.emit_triangle_smooth(
                    positions[0],
                    positions[1],
                    positions[2],
                    uvs[0],
                    uvs[1],
                    uvs[2],
                    colors,
                );
            }
        }
    }

    /// Emits a liquid simulation cell with animated surface ripple & foam shimmer highlight.
    #[inline]
    fn emit_liquid(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        tile: &Tile,
        light_map: Option<&LightMap>,
        ambient_tint: [f32; 4],
        weather_blood_moon: bool,
    ) {
        let (kind, amount) = tile.liquid();
        if amount == 0 {
            return;
        }

        let px = pos.x as f32 * TILE_SIZE;
        let py = pos.y as f32 * TILE_SIZE;
        let fill_ratio = amount as f32 / 255.0;
        let height = fill_ratio * TILE_SIZE;
        let top_offset = TILE_SIZE - height;

        let mut color = get_liquid_color(kind);
        if kind == terraria_core::types::LiquidType::Water {
            color[3] = 0.44;
            // Blood Moon water turns dark crimson
            let is_blood_moon = weather_blood_moon
                || (ambient_tint[0] > ambient_tint[1] * 1.4 && ambient_tint[0] > 0.6);
            if is_blood_moon {
                color = [0.82, 0.12, 0.16, 0.52];
            }
        }
        // Water and Honey receive scene light; emissive Lava/Shimmer keep their glow.
        let light = match (kind, light_map) {
            (
                terraria_core::types::LiquidType::Lava | terraria_core::types::LiquidType::Shimmer,
                _,
            )
            | (_, None) => LightColor::WHITE,
            (_, Some(map)) => map.get(pos),
        };
        for (channel, level) in color[..3].iter_mut().zip([light.r, light.g, light.b]) {
            *channel *= level.clamp(0.05, 1.0);
        }
        let white_uv = self.asset_manager.atlas.white_rect().sub_uv(
            0,
            0,
            16,
            16,
            self.asset_manager.atlas.width as f32,
            self.asset_manager.atlas.height as f32,
        );

        self.emit_quad(
            Vec2::new(px, py + top_offset),
            Vec2::new(TILE_SIZE, height),
            white_uv,
            color,
        );

        let above_empty = world
            .get_tile(TilePos::new(pos.x, pos.y - 1))
            .is_none_or(|t| t.liquid_amount == 0);
        if above_empty {
            let ripple = 0.5
                + 0.5
                    * (self.animation_time * 3.8 + pos.x as f32 * 0.85 + pos.y as f32 * 0.3).sin();
            let boost = 0.18 + ripple * 0.18;
            let surface_color = match kind {
                LiquidType::Lava => [
                    (color[0] + 0.25 + ripple * 0.15).min(1.0),
                    (color[1] + 0.30 + ripple * 0.22).min(1.0),
                    (color[2] + 0.08 + ripple * 0.10).min(1.0),
                    (color[3] + 0.25).min(0.92),
                ],
                LiquidType::Shimmer => [
                    (0.76 + 0.24 * (self.animation_time * 3.0 + pos.x as f32).sin())
                        .clamp(0.0, 1.0),
                    (0.62 + 0.32 * (self.animation_time * 2.4 + pos.x as f32 * 0.7).cos())
                        .clamp(0.0, 1.0),
                    1.0,
                    0.85,
                ],
                _ => [
                    (color[0] + boost + 0.08).min(1.0),
                    (color[1] + boost + 0.14).min(1.0),
                    (color[2] + boost + 0.06).min(1.0),
                    (color[3] + 0.30).min(0.86),
                ],
            };
            let surface_h = height.min(2.0);
            self.emit_quad(
                Vec2::new(px, py + top_offset),
                Vec2::new(TILE_SIZE, surface_h),
                white_uv,
                surface_color,
            );
            // Animated foam / specular glint sliding gently across the liquid meniscus
            let glint_x = (self.animation_time * 10.0 + pos.x as f32 * 5.0).rem_euclid(10.0);
            let glint_w = (4.0 + ripple * 3.0).min(TILE_SIZE - glint_x);
            if glint_w > 1.0 && height >= 2.0 {
                let glint_alpha =
                    (0.28 + ripple * 0.36) * light.r.max(light.g).max(light.b).clamp(0.25, 1.0);
                self.emit_quad(
                    Vec2::new(px + glint_x, py + top_offset),
                    Vec2::new(glint_w, 1.25),
                    white_uv,
                    [1.0, 1.0, 1.0, glint_alpha],
                );
            }
        }
    }

    /// Emits animated downward-flowing translucent waterfall strips for any solid or half-block tile
    /// horizontally adjacent to a liquid tile with open air underneath.
    #[allow(clippy::too_many_arguments)]
    fn emit_waterfalls(
        &mut self,
        world: &WorldMap,
        min_tx: i32,
        min_ty: i32,
        max_tx: i32,
        max_ty: i32,
        light_map: Option<&LightMap>,
        is_blood_moon: bool,
        white_uv: [f32; 4],
    ) {
        let world_h = world.height_tiles as i32;
        let flow_phase = (self.animation_time * 48.0).rem_euclid(TILE_SIZE);

        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let Some((kind, fall_tx, is_half_block)) =
                    detect_waterfall_source(world, TilePos::new(tx, ty))
                else {
                    continue;
                };

                let base_color = match kind {
                    LiquidType::Water if is_blood_moon => [0.80, 0.14, 0.18, 0.42],
                    LiquidType::Water => [0.24, 0.62, 0.96, 0.40],
                    LiquidType::Lava => [1.0, 0.38, 0.08, 0.62],
                    LiquidType::Honey => [0.96, 0.74, 0.14, 0.56],
                    LiquidType::Shimmer => {
                        let pulse = 0.5 + 0.5 * (self.animation_time * 3.2 + tx as f32).sin();
                        [0.64 + pulse * 0.28, 0.44 + pulse * 0.34, 1.0, 0.56]
                    }
                    LiquidType::None => continue,
                };
                let emissive = matches!(kind, LiquidType::Lava | LiquidType::Shimmer);
                let strip_w = if is_half_block { 6.0 } else { 4.0 };

                // For half-block waterfalls, emit the horizontal lip stream crossing the top of the block.
                if is_half_block {
                    let lip_x = tx as f32 * TILE_SIZE;
                    let lip_y = ty as f32 * TILE_SIZE + TILE_SIZE * 0.5 - 3.0;
                    let l = if emissive {
                        LightColor::WHITE
                    } else {
                        light_map.map_or(LightColor::WHITE, |lm| lm.get(TilePos::new(tx, ty)))
                    };
                    let lip_col = [
                        base_color[0] * l.r.clamp(0.12, 1.0),
                        base_color[1] * l.g.clamp(0.12, 1.0),
                        base_color[2] * l.b.clamp(0.12, 1.0),
                        base_color[3],
                    ];
                    self.emit_quad(
                        Vec2::new(lip_x, lip_y),
                        Vec2::new(TILE_SIZE, 4.0),
                        white_uv,
                        lip_col,
                    );
                }

                // Cascade downward up to 14 tiles until hitting a solid block or liquid pool.
                let start_y = if is_half_block { ty } else { ty + 1 };
                let strip_x = if is_half_block {
                    if fall_tx < tx {
                        fall_tx as f32 * TILE_SIZE + TILE_SIZE - strip_w
                    } else {
                        fall_tx as f32 * TILE_SIZE
                    }
                } else {
                    fall_tx as f32 * TILE_SIZE + (TILE_SIZE - strip_w) * 0.5
                };

                for step in 0..14i32 {
                    let cy = start_y + step;
                    if cy >= world_h {
                        break;
                    }
                    let cell_pos = TilePos::new(fall_tx, cy);
                    if let Some(cell) = world.get_tile(cell_pos) {
                        if cell.is_solid() || cell.liquid_amount > 0 {
                            // Emit gentle splash foam on impact
                            let foam_y = cy as f32 * TILE_SIZE - 2.0;
                            self.emit_quad(
                                Vec2::new(strip_x - 2.0, foam_y),
                                Vec2::new(strip_w + 4.0, 2.5),
                                white_uv,
                                [
                                    (base_color[0] + 0.30).min(1.0),
                                    (base_color[1] + 0.30).min(1.0),
                                    (base_color[2] + 0.30).min(1.0),
                                    (base_color[3] + 0.25).min(0.82),
                                ],
                            );
                            break;
                        }
                    }
                    let l = if emissive {
                        LightColor::WHITE
                    } else {
                        light_map.map_or(LightColor::WHITE, |lm| lm.get(cell_pos))
                    };
                    let fade = (1.0 - step as f32 / 16.0).clamp(0.25, 1.0);
                    let col = [
                        base_color[0] * l.r.clamp(0.10, 1.0),
                        base_color[1] * l.g.clamp(0.10, 1.0),
                        base_color[2] * l.b.clamp(0.10, 1.0),
                        base_color[3] * fade,
                    ];
                    let seg_y = cy as f32 * TILE_SIZE;
                    self.emit_quad(
                        Vec2::new(strip_x, seg_y),
                        Vec2::new(strip_w, TILE_SIZE),
                        white_uv,
                        col,
                    );
                    // Scrolling bright water-streak foam highlight moving downward with animation_time
                    let streak_y = seg_y + ((flow_phase + step as f32 * 5.0) % (TILE_SIZE - 4.0));
                    self.emit_quad(
                        Vec2::new(strip_x + 1.0, streak_y),
                        Vec2::new((strip_w - 2.0).max(1.5), 5.0),
                        white_uv,
                        [
                            (col[0] + 0.32).min(1.0),
                            (col[1] + 0.34).min(1.0),
                            (col[2] + 0.32).min(1.0),
                            (col[3] + 0.22).min(0.85),
                        ],
                    );
                }
            }
        }
    }

    /// Emits the player character using authentic layered Terraria sprite sheets.
    fn emit_player(
        &mut self,
        player: &PlayerState,
        world: &WorldMap,
        render_pos: WorldPos,
        white_rect: AtlasRect,
        light_map: Option<&LightMap>,
    ) {
        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        let light = light_map.map_or(LightColor::WHITE, |map| {
            map.get(WorldPos(render_pos.0 + player.body.size * 0.5).to_tile_pos())
        });
        let tint = [
            light.r.clamp(0.05, 1.0),
            light.g.clamp(0.05, 1.0),
            light.b.clamp(0.05, 1.0),
            1.0,
        ];
        if is_dashing_speed(player.body.velocity.x) {
            let shadow_armor = player.visible_evil_armor() == Some(false);
            for (index, alpha) in [(9, 0.14_f32), (6, 0.24), (3, 0.36), (1, 0.48)] {
                let pos = player.visual_history[index];
                let dist_sq = pos.0.distance_squared(render_pos.0);
                if (1.0..192.0 * 192.0).contains(&dist_sq) {
                    let ghost_tint = if shadow_armor {
                        [0.52 * tint[0], 0.40 * tint[1], 0.86 * tint[2], alpha]
                    } else {
                        [0.66 * tint[0], 0.88 * tint[1], tint[2], alpha]
                    };
                    self.emit_player_sprite(player, pos, atlas_w, atlas_h, white_rect, ghost_tint);
                }
            }
        } else if player.visible_evil_armor() == Some(false)
            && player.body.velocity.length_squared() > 0.25
        {
            for (index, alpha) in [(8, 0.12), (5, 0.20), (2, 0.30)] {
                let pos = player.visual_history[index];
                if pos.0.distance_squared(render_pos.0) < 128.0 * 128.0 {
                    self.emit_player_sprite(
                        player,
                        pos,
                        atlas_w,
                        atlas_h,
                        white_rect,
                        [0.40 * tint[0], 0.30 * tint[1], 0.62 * tint[2], alpha],
                    );
                }
            }
        }
        self.emit_armor_particles(player, light_map);
        if player.visible_evil_armor() == Some(true) && player.regeneration_pulse_ticks > 0 {
            let alpha = player.regeneration_pulse_ticks as f32 / 12.0 * 0.15;
            for offset in [
                Vec2::X * 2.0,
                Vec2::NEG_X * 2.0,
                Vec2::Y * 2.0,
                Vec2::NEG_Y * 2.0,
            ] {
                self.emit_player_sprite(
                    player,
                    WorldPos(render_pos.0 + offset),
                    atlas_w,
                    atlas_h,
                    white_rect,
                    [tint[0], 0.12 * tint[1], 0.12 * tint[2], alpha],
                );
            }
        }
        self.emit_player_sprite(player, render_pos, atlas_w, atlas_h, white_rect, tint);
        if !player.is_sleeping {
            let first_held_vertex = self.cpu_vertices.len();
            let active_id = if player.use_anim_ticks > 0 && player.active_use_item_id > 0 {
                player.active_use_item_id
            } else {
                player.inventory.active_item().id.0 as u16
            };
            let flame_dry = !matches!(active_id, 8 | 5322)
                || !terraria_world::scene_effects::touches_liquid(world, player.body.aabb());
            self.emit_held_item(player, render_pos, white_rect, flame_dry, tint);
            if player.inverted_gravity {
                let center_y = render_pos.y() + player.body.size.y * 0.5;
                for vertex in &mut self.cpu_vertices[first_held_vertex..] {
                    vertex.position[1] = 2.0 * center_y - vertex.position[1];
                }
            }
        }
    }

    fn emit_player_sprite(
        &mut self,
        player: &PlayerState,
        render_pos: WorldPos,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        visual_tint: [f32; 4],
    ) {
        let first_vertex = self.cpu_vertices.len();
        let px = render_pos.x();
        let py = render_pos.y();

        // 1. Determine animation frame: Frame 0 = idle, Frame 5 = in air, Frames 6..19 = walking
        let is_in_air = !player.is_sleeping && player.body.velocity.y.abs() > 0.1;
        let is_moving = !player.is_sleeping && player.body.velocity.x.abs() > 0.1;

        let frame_idx = if player.is_sleeping {
            0
        } else if is_in_air {
            5
        } else if is_moving {
            ((px / 6.0).abs() as i32 % 14) + 6
        } else {
            0
        };

        let frame_h = 56;
        let frame_w = 40;
        let frame_y = frame_idx * frame_h;

        // Player sprite is 40x56 centered around the 20x42 hitbox.
        // Soles of the shoes sit at row 53 of the 56px frame.
        // py - 11.0 + 53.0 = py + 42.0 (flush on ground surface).
        let sprite_top_left = Vec2::new(px - 10.0, py - 11.0);
        let sprite_size = Vec2::new(40.0, 56.0);

        let is_facing_left = player.direction == Direction::Left;

        // Layer 1: Active mount rendered beneath/behind player feet.
        if !player.is_sleeping && player.is_mounted() {
            self.emit_player_mount(
                player,
                render_pos,
                is_in_air,
                is_moving,
                is_facing_left,
                atlas_w,
                atlas_h,
                white_rect,
                visual_tint,
            );
        }

        // Layer 2: Retail `Wings_{slot}` or stylized animated wing quads behind player torso.
        if !player.is_sleeping
            && (terraria_player::wings::player_has_wings(player)
                || equipped_catalog_wing_slot(player).is_some())
        {
            self.emit_player_wings(
                player,
                render_pos,
                is_in_air,
                is_facing_left,
                atlas_w,
                atlas_h,
                white_rect,
                visual_tint,
            );
        }

        let [head_item_id, body_item_id, legs_item_id] = player
            .remote_armor
            .unwrap_or_else(|| std::array::from_fn(|slot| player.inventory.visible_armor(slot)))
            .map(|id| id.0);

        let head_dye = armor_dye_tint(
            player.get_armor_dye(0).map_or(0, |d| d.0),
            self.animation_time,
        );
        let body_dye = armor_dye_tint(
            player.get_armor_dye(1).map_or(0, |d| d.0),
            self.animation_time,
        );
        let legs_dye = armor_dye_tint(
            player.get_armor_dye(2).map_or(0, |d| d.0),
            self.animation_time,
        );

        let mul_rgba = |a: [f32; 4], b: [f32; 4]| -> [f32; 4] {
            [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
        };

        let head_armor_tex: Option<String> =
            resolve_armor_head_key(&self.asset_manager, head_item_id);
        let legs_armor_tex: Option<String> =
            resolve_armor_legs_key(&self.asset_manager, legs_item_id);
        let body_armor_tex: Option<String> =
            resolve_armor_body_key(&self.asset_manager, body_item_id);

        let base_shirt_color = if body_armor_tex.is_some() {
            [1.0; 4]
        } else {
            match body_item_id {
                80 => [0.85, 0.52, 0.28, 1.0],  // Copper Chainmail
                81 => [0.75, 0.78, 0.82, 1.0],  // Iron Chainmail
                82 => [0.88, 0.92, 0.96, 1.0],  // Silver Chainmail
                83 => [0.95, 0.82, 0.25, 1.0],  // Gold Chainmail
                101 => [0.42, 0.28, 0.68, 1.0], // Shadow Scalemail
                152 => [0.78, 0.76, 0.68, 1.0], // Necro Breastplate
                124 => [0.72, 0.35, 0.28, 1.0], // Meteor Suit
                _ => player_colors::SHIRT,
            }
        };
        let shirt_color = mul_rgba(base_shirt_color, body_dye);

        let legs_layer_name = legs_armor_tex.as_deref().unwrap_or("Player_0_11");
        let legs_tint = mul_rgba(
            if legs_armor_tex.is_some() {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                player_colors::PANTS
            },
            legs_dye,
        );
        let shoes_tint = mul_rgba(player_colors::SHOES, legs_dye);

        let custom_hair_key = format!("Player_Hair_{}", player.hair_style.saturating_add(1));
        let hair_layer = if self.asset_manager.atlas.get(&custom_hair_key).is_some() {
            custom_hair_key.as_str()
        } else {
            "Player_Hair_1"
        };
        let hair_rgb = [
            f32::from(player.hair_color[0]) / 255.0,
            f32::from(player.hair_color[1]) / 255.0,
            f32::from(player.hair_color[2]) / 255.0,
            1.0,
        ];
        let head_top_layer = head_armor_tex.as_deref().unwrap_or(hair_layer);
        let head_top_tint = mul_rgba(
            if head_armor_tex.is_some() {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                hair_rgb
            },
            head_dye,
        );
        let head_top_frame_y = if head_armor_tex.is_some() {
            frame_y
        } else if frame_idx >= 6 {
            (frame_idx - 6) * frame_h
        } else {
            0
        };

        // Player_0_3..8 are 360x224 composite sheets (9 cols x 4 rows of 40x56).
        // Col 0 Row 0 is the upright torso/shirt;
        // Row 0 Col 2 (80, 0) is the idle arm resting at the player's side;
        // Row 0 Cols 3..=6 are overhead/forward item swing postures;
        // Row 1 Col 2 (80, 56) is the raised jump arm; Row 1 Cols 3..=6 are walking arm swing postures.
        let (arm_col, arm_row): (i32, i32) = if player.is_sleeping {
            (2, 0)
        } else if player.use_anim_ticks > 0 {
            let t = player.use_anim_progress();
            let swing_col = 3 + ((t * 3.99).floor() as i32).clamp(0, 3);
            (swing_col, 0)
        } else if player.item_animation_ticks > 0 {
            let swing_col = 3 + ((18 - player.item_animation_ticks.clamp(0, 18) as i32) * 3 / 18);
            (swing_col, 0)
        } else if is_in_air {
            (2, 1)
        } else if is_moving {
            let walk_col = match ((frame_idx - 6) / 3) % 4 {
                0 => 3,
                1 => 4,
                2 => 5,
                _ => 6,
            };
            (walk_col, 1)
        } else {
            (2, 0)
        };
        let arm_col_x = arm_col * frame_w;
        let arm_row_y = arm_row * frame_h;

        let body_armor_name = body_armor_tex.as_deref().unwrap_or("");
        let body_armor_arm_tint = mul_rgba([1.0; 4], body_dye);

        // Layer 3: Terraria player body + hair + armor layers drawn back-to-front:
        let layers: [(&str, [f32; 4], i32, i32); 13] = [
            ("Player_0_10", player_colors::SKIN, 0, frame_y), // Legs skin (40x1120)
            (legs_layer_name, legs_tint, 0, frame_y),         // Pants or Armor Greaves (40x1120)
            ("Player_0_12", shoes_tint, 0, frame_y),          // Shoes (40x1120)
            ("Player_0_3", player_colors::SKIN, 0, 0),        // Torso skin (360x224, col 0 row 0)
            (
                body_armor_tex.as_deref().unwrap_or("Player_0_6"),
                shirt_color,
                0,
                0,
            ), // Native breastplate or shirt
            ("Player_0_4", shirt_color, arm_col_x, arm_row_y), // Undershirt / Shoulder (360x224)
            ("Player_0_0", player_colors::SKIN, 0, frame_y),  // Head (40x1120)
            ("Player_0_1", player_colors::EYE_WHITE, 0, frame_y), // Eye white (40x1120)
            ("Player_0_2", player_colors::EYE_PUPIL, 0, frame_y), // Eye pupil (40x1120)
            (head_top_layer, head_top_tint, 0, head_top_frame_y), // Hair (40x784) or Armor Helmet (40x1120)
            ("Player_0_7", player_colors::SKIN, arm_col_x, arm_row_y), // Front Arm skin (360x224)
            ("Player_0_5", player_colors::SKIN, arm_col_x, arm_row_y), // Front Hand (360x224)
            (body_armor_name, body_armor_arm_tint, arm_col_x, arm_row_y), // Native armor arm/glove over skin
        ];

        let mut rendered_any_layer = false;

        let hit_flash = player.immune_time_ticks > 0 && (player.immune_time_ticks % 6 < 3);

        for (layer_name, tint, col_x, row_y) in layers {
            if layer_name.is_empty() {
                continue;
            }
            // Ancient Shadow afterimages contain armor, without a face or body.
            if head_item_id == 956 && visual_tint[3] < 1.0 && layer_name.starts_with("Player_") {
                continue;
            }
            if layer_name == "Player_0_12" && legs_armor_tex.is_some() {
                continue;
            }
            if let Some(rect) = self.asset_manager.atlas.get(layer_name) {
                let mut uv = rect.sub_uv(
                    col_x,
                    row_y,
                    frame_w as u32,
                    frame_h as u32,
                    atlas_w,
                    atlas_h,
                );
                if is_facing_left {
                    // Mirror UV horizontally
                    uv.swap(0, 2);
                }
                let draw_tint = if hit_flash {
                    [1.0, 0.35, 0.35, tint[3]]
                } else {
                    tint
                };
                let draw_tint = std::array::from_fn(|i| draw_tint[i] * visual_tint[i]);
                self.emit_quad(sprite_top_left, sprite_size, uv, draw_tint);
                rendered_any_layer = true;
            }
        }

        // Fallback procedural model if layer textures are absent (also supports translucent dash afterimages)
        let suppress_ancient_shadow_body = head_item_id == 956 && visual_tint[3] < 1.0;
        if !rendered_any_layer && !suppress_ancient_shadow_body && visual_tint[3] > 0.01 {
            let tinted = |color: [f32; 4]| std::array::from_fn(|i| color[i] * visual_tint[i]);
            let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
            self.emit_quad(
                Vec2::new(px, py),
                Vec2::new(PLAYER_WIDTH, 14.0),
                white_uv,
                tinted(head_top_tint),
            );
            self.emit_quad(
                Vec2::new(px, py + 14.0),
                Vec2::new(PLAYER_WIDTH, 16.0),
                white_uv,
                tinted(shirt_color),
            );
            self.emit_quad(
                Vec2::new(px, py + 30.0),
                Vec2::new(PLAYER_WIDTH, 12.0),
                white_uv,
                tinted(legs_tint),
            );
        }

        // Layer 4: Bed Sleeping Pose — rotate player horizontally (±PI/2) resting on the bed.
        if player.is_sleeping {
            let sleep_rot = compute_sleeping_pose_rotation(true, player.direction);
            let (sin, cos) = sleep_rot.sin_cos();
            let pivot = Vec2::new(px + PLAYER_WIDTH * 0.5, py + player.body.size.y * 0.62);
            let settle = Vec2::new(0.0, 6.0);
            for vertex in &mut self.cpu_vertices[first_vertex..] {
                let rel = Vec2::new(vertex.position[0] - pivot.x, vertex.position[1] - pivot.y);
                let rotated = Vec2::new(rel.x * cos - rel.y * sin, rel.x * sin + rel.y * cos);
                vertex.position[0] = pivot.x + rotated.x + settle.x;
                vertex.position[1] = pivot.y + rotated.y + settle.y;
            }
        }

        if player.inverted_gravity {
            let center_y = render_pos.y() + player.body.size.y * 0.5;
            for vertex in &mut self.cpu_vertices[first_vertex..] {
                vertex.position[1] = 2.0 * center_y - vertex.position[1];
            }
        }
    }

    /// Emits the active mount behind/under the player's feet (`Mount_{id}` sprite or stylized silhouette).
    #[allow(clippy::too_many_arguments)]
    fn emit_player_mount(
        &mut self,
        player: &PlayerState,
        render_pos: WorldPos,
        is_in_air: bool,
        is_moving: bool,
        is_facing_left: bool,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        visual_tint: [f32; 4],
    ) {
        let mount_id = resolve_player_mount_id(player).unwrap_or(3);
        let mul_tint = |c: [f32; 4]| -> [f32; 4] {
            [
                (c[0] * visual_tint[0]).clamp(0.0, 1.0),
                (c[1] * visual_tint[1]).clamp(0.0, 1.0),
                (c[2] * visual_tint[2]).clamp(0.0, 1.0),
                (c[3] * visual_tint[3]).clamp(0.0, 1.0),
            ]
        };
        let feet_x = render_pos.x() + PLAYER_WIDTH * 0.5;
        let feet_y = render_pos.y() + player.body.size.y;

        let key_primary = format!("Mount_{mount_id}");
        let key_back = format!("Mount_Back_{mount_id}");
        if let Some(rect) = self
            .asset_manager
            .atlas
            .get(&key_primary)
            .or_else(|| self.asset_manager.atlas.get(&key_back))
            .copied()
        {
            let frame_count = if rect.height >= rect.width.max(32) * 2 {
                (rect.height / rect.width.max(32)).clamp(2, 14)
            } else {
                1
            };
            let frame_idx = if frame_count <= 1 {
                0
            } else if is_in_air {
                ((self.animation_time * 12.0).floor() as u32) % frame_count
            } else if is_moving {
                ((self.animation_time * 10.0).floor() as u32) % frame_count
            } else {
                0
            };
            let frame_h = (rect.height / frame_count).max(1);
            let frame_y = (frame_idx * frame_h).min(rect.height.saturating_sub(frame_h));
            let mut uv = rect.sub_uv(0, frame_y as i32, rect.width, frame_h, atlas_w, atlas_h);
            if is_facing_left {
                uv.swap(0, 2);
            }
            let size = Vec2::new(rect.width as f32, frame_h as f32);
            let top_left = Vec2::new(feet_x - size.x * 0.5, feet_y - size.y * 0.72);
            self.emit_quad(top_left, size, uv, visual_tint);
            return;
        }

        // Stylized fallback mount silhouette beneath player feet keyed by canonical MountID.
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let dir = if is_facing_left { -1.0_f32 } else { 1.0_f32 };
        let bob = if is_moving || is_in_air {
            (self.animation_time * 12.0).sin() * 1.5
        } else {
            0.0
        };
        match mount_id {
            // Slime Mount (3) / Winged Slime (43/49)
            3 | 49 => {
                self.emit_quad(
                    Vec2::new(feet_x - 18.0, feet_y - 12.0 + bob),
                    Vec2::new(36.0, 16.0),
                    white_uv,
                    mul_tint([0.16, 0.52, 0.94, 0.84]),
                );
                self.emit_quad(
                    Vec2::new(feet_x - 12.0, feet_y - 9.0 + bob),
                    Vec2::new(10.0, 4.0),
                    white_uv,
                    mul_tint([0.76, 0.92, 1.0, 0.72]),
                );
            }
            // Minecart (6)
            6 => {
                self.emit_quad(
                    Vec2::new(feet_x - 16.0, feet_y - 8.0),
                    Vec2::new(32.0, 10.0),
                    white_uv,
                    mul_tint([0.38, 0.40, 0.46, 0.98]),
                );
                self.emit_quad(
                    Vec2::new(feet_x - 12.0, feet_y + 1.0),
                    Vec2::new(6.0, 6.0),
                    white_uv,
                    mul_tint([0.20, 0.22, 0.26, 1.0]),
                );
                self.emit_quad(
                    Vec2::new(feet_x + 6.0, feet_y + 1.0),
                    Vec2::new(6.0, 6.0),
                    white_uv,
                    mul_tint([0.20, 0.22, 0.26, 1.0]),
                );
            }
            // UFO (7) / Drill Containment Unit (8)
            7 | 8 => {
                self.emit_quad(
                    Vec2::new(feet_x - 22.0, feet_y - 6.0 + bob),
                    Vec2::new(44.0, 10.0),
                    white_uv,
                    mul_tint([0.52, 0.58, 0.66, 0.96]),
                );
                self.emit_quad(
                    Vec2::new(feet_x - 10.0, feet_y + 3.0 + bob),
                    Vec2::new(20.0, 4.0),
                    white_uv,
                    mul_tint([0.26, 0.92, 1.0, 0.85]),
                );
            }
            // Bee (5)
            5 => {
                self.emit_quad(
                    Vec2::new(feet_x - 16.0, feet_y - 10.0 + bob),
                    Vec2::new(32.0, 14.0),
                    white_uv,
                    mul_tint([0.96, 0.80, 0.16, 0.96]),
                );
                self.emit_quad(
                    Vec2::new(feet_x - 4.0, feet_y - 10.0 + bob),
                    Vec2::new(6.0, 14.0),
                    white_uv,
                    mul_tint([0.16, 0.14, 0.12, 0.96]),
                );
            }
            // Unicorn (10)
            10 => {
                self.emit_quad(
                    Vec2::new(feet_x - 20.0, feet_y - 12.0 + bob),
                    Vec2::new(40.0, 15.0),
                    white_uv,
                    mul_tint([0.96, 0.94, 0.98, 0.98]),
                );
                self.emit_quad(
                    Vec2::new(feet_x + dir * 18.0 - 4.0, feet_y - 20.0 + bob),
                    Vec2::new(8.0, 10.0),
                    white_uv,
                    mul_tint([1.0, 0.86, 0.32, 0.96]),
                );
            }
            // Witch's Broom (43)
            43 => {
                self.emit_quad(
                    Vec2::new(feet_x - 22.0, feet_y - 4.0 + bob),
                    Vec2::new(44.0, 4.0),
                    white_uv,
                    mul_tint([0.52, 0.34, 0.18, 0.98]),
                );
                self.emit_quad(
                    Vec2::new(feet_x - dir * 18.0 - 6.0, feet_y - 7.0 + bob),
                    Vec2::new(12.0, 10.0),
                    white_uv,
                    mul_tint([0.86, 0.68, 0.28, 0.95]),
                );
            }
            // Generic mount steed silhouette
            _ => {
                self.emit_quad(
                    Vec2::new(feet_x - 19.0, feet_y - 11.0 + bob),
                    Vec2::new(38.0, 14.0),
                    white_uv,
                    mul_tint([0.56, 0.38, 0.26, 0.94]),
                );
                self.emit_quad(
                    Vec2::new(feet_x - 10.0, feet_y - 13.0 + bob),
                    Vec2::new(20.0, 4.0),
                    white_uv,
                    mul_tint([0.78, 0.24, 0.22, 0.95]),
                );
            }
        }
    }

    /// Emits retail `Wings_{slot}` (sliced across vertical animation frames) or stylized layered
    /// wing quads behind the player's torso, flapping dynamically while airborne.
    #[allow(clippy::too_many_arguments)]
    fn emit_player_wings(
        &mut self,
        player: &PlayerState,
        render_pos: WorldPos,
        is_in_air: bool,
        is_facing_left: bool,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        visual_tint: [f32; 4],
    ) {
        if let Some(wing_slot) = equipped_catalog_wing_slot(player) {
            let key = format!("Wings_{wing_slot}");
            if let Some(rect) = self.asset_manager.atlas.get(&key).copied() {
                let frame_count: u8 = if rect.height >= 200 {
                    4
                } else if rect.height >= 100 {
                    (rect.height / 56).clamp(1, 6) as u8
                } else {
                    1
                };
                let frame_idx = wing_frame_index(
                    is_in_air,
                    player.body.velocity.y,
                    self.animation_time,
                    frame_count,
                );
                let frame_h = (rect.height / u32::from(frame_count.max(1))).max(1);
                let frame_y =
                    (u32::from(frame_idx) * frame_h).min(rect.height.saturating_sub(frame_h));
                let mut uv = rect.sub_uv(0, frame_y as i32, rect.width, frame_h, atlas_w, atlas_h);
                if is_facing_left {
                    uv.swap(0, 2);
                }
                let size = Vec2::new(rect.width as f32, frame_h as f32);
                let back_offset = if is_facing_left { 6.0 } else { -6.0 };
                let top_left = Vec2::new(
                    render_pos.x() + PLAYER_WIDTH * 0.5 - size.x * 0.5 + back_offset,
                    render_pos.y() + player.body.size.y * 0.5 - size.y * 0.55,
                );
                self.emit_quad(top_left, size, uv, visual_tint);
                return;
            }
        }

        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let wing_id = equipped_wing_item_id(player).unwrap_or(493);
        let (primary, accent) = wing_palette_for_item(wing_id, self.animation_time);
        let mul_tint = |c: [f32; 4]| -> [f32; 4] {
            [
                (c[0] * visual_tint[0]).clamp(0.0, 1.0),
                (c[1] * visual_tint[1]).clamp(0.0, 1.0),
                (c[2] * visual_tint[2]).clamp(0.0, 1.0),
                (c[3] * visual_tint[3]).clamp(0.0, 1.0),
            ]
        };
        let back_dir = if is_facing_left { 1.0_f32 } else { -1.0_f32 };
        let anchor = Vec2::new(
            render_pos.x() + PLAYER_WIDTH * 0.5 + back_dir * 4.0,
            render_pos.y() + 16.0,
        );
        let flap = compute_wing_flap_angle(is_in_air, player.body.velocity.y, self.animation_time);
        let span_scale = if is_in_air { 1.0 } else { 0.68 };

        // Far-side wing silhouette (subtle darker depth layer behind near wing)
        let far_angle = back_dir * (-flap * 0.85 - 0.14);
        let far_center = anchor
            + Vec2::new(
                back_dir * (10.5 * span_scale),
                -4.0 * span_scale + flap * 4.5,
            );
        let far_color = mul_tint([
            primary[0] * 0.70,
            primary[1] * 0.70,
            primary[2] * 0.76,
            primary[3] * 0.90,
        ]);
        self.emit_rotated_quad(
            far_center,
            Vec2::new(20.0 * span_scale, 9.0 * span_scale),
            white_uv,
            far_color,
            far_angle,
        );

        // Near-side lower secondary pinion feathers
        let lower_angle = back_dir * (-flap * 0.72 - 0.42);
        let lower_center =
            anchor + Vec2::new(back_dir * (9.5 * span_scale), 3.5 * span_scale + flap * 4.0);
        self.emit_rotated_quad(
            lower_center,
            Vec2::new(17.0 * span_scale, 7.5 * span_scale),
            white_uv,
            mul_tint(accent),
            lower_angle,
        );

        // Near-side primary upper wing blade
        let upper_angle = back_dir * (-flap - 0.08);
        let upper_center = anchor
            + Vec2::new(
                back_dir * (12.5 * span_scale),
                -3.0 * span_scale + flap * 6.5,
            );
        self.emit_rotated_quad(
            upper_center,
            Vec2::new(23.0 * span_scale, 9.5 * span_scale),
            white_uv,
            mul_tint(primary),
            upper_angle,
        );

        // Bright leading-edge wing highlight strip
        let highlight_center = upper_center + Vec2::new(back_dir * 1.0, -2.2 * span_scale);
        let highlight_color = mul_tint([
            (accent[0] + 0.20).min(1.0),
            (accent[1] + 0.20).min(1.0),
            (accent[2] + 0.20).min(1.0),
            0.88,
        ]);
        self.emit_rotated_quad(
            highlight_center,
            Vec2::new(19.0 * span_scale, 3.0 * span_scale),
            white_uv,
            highlight_color,
            upper_angle,
        );
    }

    /// Renders held tool, weapon, or consumable in the player's hands using authentic Terraria
    /// `useStyle` animations (`1`=Swing, `2`=Drink, `3`/`13`=Thrust, `4`=HoldUp, `5`=Shoot, `9`=Eat)
    /// or static hand hold for light sources (Torches / Candles).
    fn emit_held_item(
        &mut self,
        player: &PlayerState,
        render_pos: WorldPos,
        white_rect: AtlasRect,
        candle_dry: bool,
        light: [f32; 4],
    ) {
        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        let active_item = player.inventory.active_item();

        let (item_id, animating, use_style, progress) = if player.use_anim_ticks > 0 {
            let id = if player.active_use_item_id > 0 {
                player.active_use_item_id
            } else {
                active_item.id.0 as u16
            };
            if id == 0 {
                return;
            }
            let style = if player.active_use_style > 0 {
                player.active_use_style
            } else {
                terraria_items::item_use_catalog::resolve_item_use_profile(id).use_style
            };
            (id, true, style, player.use_anim_progress())
        } else if !active_item.is_empty() {
            let id = active_item.id.0 as u16;
            if player.item_animation_ticks > 0 {
                let style =
                    terraria_items::item_use_catalog::resolve_item_use_profile(id).use_style;
                let t = (1.0 - (player.item_animation_ticks as f32 / 18.0)).clamp(0.0, 1.0);
                (id, true, style, t)
            } else if matches!(id, 8 | 5322) {
                (id, false, 0, 0.0)
            } else {
                return;
            }
        } else {
            return;
        };

        let px = render_pos.x();
        let py = render_pos.y();
        let is_facing_left = player.direction == Direction::Left;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        let (mut item_uv, item_size, has_sprite) =
            if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                (
                    r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                    Vec2::new(r.width as f32, r.height as f32),
                    true,
                )
            } else {
                (white_uv, Vec2::new(22.0, 6.0), false)
            };

        if is_facing_left {
            item_uv.swap(0, 2);
        }

        let draw_tint = if has_sprite {
            light
        } else {
            let rare_col = terraria_items::full_catalog::lookup_catalog_item(item_id)
                .map_or([0.82, 0.86, 0.92, 1.0], |row| {
                    rarity_color(i32::from(row.rare))
                });
            [
                rare_col[0] * light[0],
                rare_col[1] * light[1],
                rare_col[2] * light[2],
                light[3],
            ]
        };

        let (draw_size, pivot_rot, base_top_left) = if animating {
            let size = if matches!(item_id, 8 | 5322) || !has_sprite {
                item_size
            } else {
                let scale = (20.0 / item_size.max_element().max(1.0)).max(1.0);
                item_size * scale
            };
            let xf = compute_weapon_use_transform(
                use_style,
                progress,
                player.direction,
                render_pos,
                size,
                None,
            );
            let final_size = size * xf.scale;
            self.emit_rotated_quad(xf.center, final_size, item_uv, draw_tint, xf.rotation);
            (
                final_size,
                Some((xf.pivot, xf.rotation)),
                xf.center - final_size * 0.5,
            )
        } else {
            let size = item_size;
            let hand_x = if is_facing_left {
                px - size.x + 2.0
            } else {
                px + 18.0
            };
            let hand_y = py + 24.0 - size.y;
            let pos = Vec2::new(hand_x, hand_y);
            self.emit_quad(pos, size, item_uv, draw_tint);
            (size, None, pos)
        };

        if matches!(item_id, 8 | 5322) && candle_dry {
            let flame_rect = match item_id {
                8 => self
                    .asset_manager
                    .atlas
                    .get("ItemFlame_8")
                    .or_else(|| self.asset_manager.atlas.get("Flame_0")),
                _ => self
                    .asset_manager
                    .atlas
                    .get("ItemFlame_5322")
                    .or_else(|| self.asset_manager.atlas.get("Flame_17")),
            };
            if let Some(flame) = flame_rect {
                let mut uv = flame.sub_uv(0, 0, flame.width, flame.height, atlas_w, atlas_h);
                if is_facing_left {
                    uv.swap(0, 2);
                }
                let fw = flame.width as f32;
                let fh = flame.height as f32;
                let offset = if (fw - item_size.x).abs() < 0.5 && (fh - item_size.y).abs() < 0.5 {
                    Vec2::ZERO
                } else {
                    Vec2::new((draw_size.x - fw) * 0.5, -2.0)
                };
                self.emit_jittered_flame(
                    base_top_left + offset,
                    Vec2::new(fw, fh),
                    uv,
                    u32::from(item_id),
                    pivot_rot,
                );
            }
        }
    }

    /// Emits dropped items with gentle vertical floating bob and authentic item sprites.
    pub fn emit_dropped_items(
        &mut self,
        entities: &EntityManager,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        light_map: Option<&LightMap>,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        for item_entity in &entities.items {
            if !item_entity.active {
                continue;
            }
            let pos = item_entity.body.position;
            let tile_pos = pos.to_tile_pos();
            let light = light_map.map_or(LightColor::WHITE, |lm| lm.get(tile_pos));
            let light_factor = [
                light.r.clamp(0.2, 1.0),
                light.g.clamp(0.2, 1.0),
                light.b.clamp(0.2, 1.0),
                1.0,
            ];

            let bob = (self.animation_time * 5.0).sin() * 2.0;
            let draw_pos = Vec2::new(pos.x(), pos.y() + bob);
            let item_id = item_entity.item.id.0 as u16;

            let (uv, tint, size) = if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id)
            {
                (
                    r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                    [1.0, 1.0, 1.0, 1.0],
                    Vec2::new(r.width.min(16) as f32, r.height.min(16) as f32),
                )
            } else {
                let (fallback_uv, fallback_tint) = match item_id {
                    2 => {
                        if let Some(r) = self.asset_manager.get_tile_atlas_rect(0) {
                            (
                                r.sub_uv(18, 18, 14, 14, atlas_w, atlas_h),
                                [0.85, 0.65, 0.45, 1.0],
                            )
                        } else {
                            (white_uv, [0.6, 0.4, 0.2, 1.0])
                        }
                    }
                    3 => {
                        if let Some(r) = self.asset_manager.get_tile_atlas_rect(1) {
                            (
                                r.sub_uv(18, 18, 14, 14, atlas_w, atlas_h),
                                [0.75, 0.75, 0.75, 1.0],
                            )
                        } else {
                            (white_uv, [0.5, 0.5, 0.5, 1.0])
                        }
                    }
                    9 => (white_uv, [0.65, 0.45, 0.25, 1.0]),
                    8 => (white_uv, [1.0, 0.85, 0.2, 1.0]),
                    23 => (white_uv, [0.2, 0.55, 0.95, 0.85]),
                    _ => (white_uv, [0.9, 0.9, 0.9, 1.0]),
                };
                (fallback_uv, fallback_tint, Vec2::new(14.0, 14.0))
            };

            let combined_tint = [
                tint[0] * light_factor[0],
                tint[1] * light_factor[1],
                tint[2] * light_factor[2],
                tint[3],
            ];

            self.emit_quad(draw_pos, size, uv, combined_tint);
        }
    }

    /// Emitsauthentic Terraria monster and Town NPC sprites with animation, lighting, and health bars.
    pub fn emit_npcs(
        &mut self,
        entities: &EntityManager,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        light_map: Option<&LightMap>,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        // Pre-pass: Draw Skeletron Hands (36) and Arm Bones FIRST so they appear behind Skeletron's Head (35)
        for npc in &entities.npcs {
            if (!npc.active && npc.hp <= 0) || npc.npc_type.0 != 36 {
                continue;
            }
            let pos = npc.body.position;
            let tile_pos = pos.to_tile_pos();
            let light = light_map.map_or(LightColor::WHITE, |lm| lm.get(tile_pos));
            // Bosses and glowing/emissive underworld/magic enemies stay readable;
            // standard enemies darken naturally in pitch-black caves like retail Terraria.
            let min_light = if npc.boss
                || matches!(
                    npc.npc_type.0,
                    4 | 13
                        ..=15
                            | 23
                            | 24
                            | 29
                            | 32
                            | 34
                            | 35
                            | 36
                            | 45
                            | 50
                            | 59
                            | 60
                            | 62
                            | 66
                            | 113
                            | 114
                            | 125
                            | 126
                            | 127
                            | 134
                            | 222
                            | 245
                            | 262
                            | 266
                            | 370
                            | 398
                            | 636
                            | 657
                            | 668
                ) {
                0.25
            } else {
                0.02
            };
            let light_factor = [
                light.r.clamp(min_light, 1.0),
                light.g.clamp(min_light, 1.0),
                light.b.clamp(min_light, 1.0),
                1.0,
            ];
            let hit_flash = npc.invulnerable_ticks > 0;

            // Draw bone chain connecting Head to Hand
            if let Some(head) = entities
                .npcs
                .iter()
                .find(|n| n.npc_type.0 == 35 && n.active)
            {
                let head_center =
                    Vec2::new(head.body.position.x() + 57.0, head.body.position.y() + 66.0);
                let hand_center = Vec2::new(pos.x() + 29.0, pos.y() + 39.0);
                let arm_vec = hand_center - head_center;
                let arm_len = arm_vec.length();
                if arm_len > 15.0 {
                    let arm_dir = arm_vec.normalize();
                    let num_bones = 3;
                    let step = arm_len / (num_bones as f32 + 1.0);
                    let bone_uv = if let Some(br) = self.asset_manager.atlas.get("Arm_Bone") {
                        br.sub_uv(0, 0, 26, 36, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    let bone_angle = arm_dir.y.atan2(arm_dir.x) + std::f32::consts::FRAC_PI_2;
                    let b_cos = bone_angle.cos();
                    let b_sin = bone_angle.sin();
                    let b_rot = |center: Vec2, dx: f32, dy: f32| -> Vec2 {
                        Vec2::new(
                            center.x + (dx * b_cos - dy * b_sin),
                            center.y + (dx * b_sin + dy * b_cos),
                        )
                    };
                    for b in 1..=num_bones {
                        let b_center = head_center + arm_dir * (b as f32 * step);
                        let bp0 = b_rot(b_center, -10.0, -16.0);
                        let bp1 = b_rot(b_center, 10.0, -16.0);
                        let bp2 = b_rot(b_center, 10.0, 16.0);
                        let bp3 = b_rot(b_center, -10.0, 16.0);
                        self.emit_triangle(
                            bp0,
                            bp1,
                            bp2,
                            [bone_uv[0], bone_uv[1]],
                            [bone_uv[2], bone_uv[1]],
                            [bone_uv[2], bone_uv[3]],
                            [light_factor[0], light_factor[1], light_factor[2], 1.0],
                        );
                        self.emit_triangle(
                            bp0,
                            bp2,
                            bp3,
                            [bone_uv[0], bone_uv[1]],
                            [bone_uv[2], bone_uv[3]],
                            [bone_uv[0], bone_uv[3]],
                            [light_factor[0], light_factor[1], light_factor[2], 1.0],
                        );
                    }
                }
            }

            // Skeletron Hand quad (58x78 px per frame, 2 frames in 58x156)
            let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(36) {
                r.sub_uv(0, 0, 58, 78, atlas_w, atlas_h)
            } else {
                white_uv
            };
            if npc.ai_state[0] > 0.0 {
                uv.swap(0, 2); // Mirror right hand horizontally
            }

            let tint = if hit_flash {
                [1.0, 0.45, 0.45, 1.0]
            } else {
                [light_factor[0], light_factor[1], light_factor[2], 1.0]
            };

            let center = Vec2::new(pos.x() + 29.0, pos.y() + 39.0);
            let half_w = 29.0;
            let half_h = 39.0;
            let angle = npc.rotation;
            let cos = angle.cos();
            let sin = angle.sin();
            let rotate_pt = |dx: f32, dy: f32| -> Vec2 {
                Vec2::new(
                    center.x + (dx * cos - dy * sin),
                    center.y + (dx * sin + dy * cos),
                )
            };
            let p0 = rotate_pt(-half_w, -half_h);
            let p1 = rotate_pt(half_w, -half_h);
            let p2 = rotate_pt(half_w, half_h);
            let p3 = rotate_pt(-half_w, half_h);

            self.emit_triangle(
                p0,
                p1,
                p2,
                [uv[0], uv[1]],
                [uv[2], uv[1]],
                [uv[2], uv[3]],
                tint,
            );
            self.emit_triangle(
                p0,
                p2,
                p3,
                [uv[0], uv[1]],
                [uv[2], uv[3]],
                [uv[0], uv[3]],
                tint,
            );
        }

        // Pre-pass: Draw Wall of Flesh vertical flesh wall column (WallOfFlesh) spanning behind Mouth & Eyes,
        // and fleshy tendrils connecting The Hungry (115) to the Wall of Flesh
        for npc in &entities.npcs {
            if (!npc.active && npc.hp <= 0) || npc.npc_type.0 != 113 {
                continue;
            }
            let mouth_center = npc.body.center();
            let tile_pos = npc.body.position.to_tile_pos();
            let light = light_map.map_or(LightColor::WHITE, |lm| lm.get(tile_pos));
            let light_factor = [
                light.r.clamp(0.25, 1.0),
                light.g.clamp(0.25, 1.0),
                light.b.clamp(0.25, 1.0),
                1.0,
            ];
            let hit_flash = npc.invulnerable_ticks > 0;
            let tint = if hit_flash {
                [1.0, 0.45, 0.45, 1.0]
            } else {
                [
                    npc.tint[0] * light_factor[0],
                    npc.tint[1] * light_factor[1],
                    npc.tint[2] * light_factor[2],
                    1.0,
                ]
            };

            if let Some(r) = self.asset_manager.atlas.get("WallOfFlesh") {
                let wall_w = 190.0;
                let wall_h = 420.0;
                let mut uv = r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h);
                let moving_right = npc.direction == Direction::Right;
                if !moving_right {
                    uv.swap(0, 2);
                }
                let wall_x = if moving_right {
                    mouth_center.x - 120.0
                } else {
                    mouth_center.x - wall_w + 120.0
                };

                // Span 3 vertical segments (-420, 0, +420) so the wall seamlessly covers the cavern height
                for seg in -1..=1 {
                    let seg_y = mouth_center.y + (seg as f32 * wall_h) - (wall_h * 0.5);
                    self.emit_quad(
                        Vec2::new(wall_x, seg_y),
                        Vec2::new(wall_w, wall_h),
                        uv,
                        tint,
                    );
                }
            }
        }

        // Draw fleshy tendrils connecting attached The Hungry (115) to Wall of Flesh
        for npc in &entities.npcs {
            if (!npc.active && npc.hp <= 0) || npc.npc_type.0 != 115 {
                continue;
            }
            if let Some(pred_id) = npc.predecessor {
                if let Some(mouth) = entities.npcs.iter().find(|n| n.id == pred_id && n.active) {
                    let hungry_center = npc.body.center();
                    let mouth_center = mouth.body.center();
                    let moving_right = mouth.direction == Direction::Right;
                    let anchor_x = if moving_right {
                        mouth_center.x - 40.0
                    } else {
                        mouth_center.x + 40.0
                    };
                    let anchor = Vec2::new(anchor_x, hungry_center.y);
                    let tendril_vec = hungry_center - anchor;
                    let tendril_len = tendril_vec.length();
                    if tendril_len > 10.0 {
                        let tendril_dir = tendril_vec.normalize();
                        let normal = Vec2::new(-tendril_dir.y, tendril_dir.x) * 4.0;
                        let p0 = anchor + normal;
                        let p1 = anchor - normal;
                        let p2 = hungry_center - normal;
                        let p3 = hungry_center + normal;
                        let light = light_map.map_or(LightColor::WHITE, |lm| {
                            lm.get(WorldPos(hungry_center).to_tile_pos())
                        });
                        let t_tint = [
                            0.65 * light.r.clamp(0.25, 1.0),
                            0.15 * light.g.clamp(0.25, 1.0),
                            0.20 * light.b.clamp(0.25, 1.0),
                            1.0,
                        ];
                        self.emit_triangle(
                            p0,
                            p1,
                            p2,
                            [white_uv[0], white_uv[1]],
                            [white_uv[2], white_uv[1]],
                            [white_uv[2], white_uv[3]],
                            t_tint,
                        );
                        self.emit_triangle(
                            p0,
                            p2,
                            p3,
                            [white_uv[0], white_uv[1]],
                            [white_uv[2], white_uv[3]],
                            [white_uv[0], white_uv[3]],
                            t_tint,
                        );
                    }
                }
            }
        }

        let mut id_to_idx = std::collections::HashMap::with_capacity(entities.npcs.len());
        for (idx, npc) in entities.npcs.iter().enumerate() {
            id_to_idx.insert(npc.id, idx);
        }
        let mut worm_depth = vec![0usize; entities.npcs.len()];
        for (idx, npc) in entities.npcs.iter().enumerate() {
            if matches!(npc.npc_type.0, 7..=15 | 117..=119) {
                let mut depth = 0usize;
                let mut cur = npc.predecessor;
                while let Some(pred_id) = cur {
                    depth += 1;
                    if depth >= entities.npcs.len() {
                        break;
                    }
                    cur = id_to_idx
                        .get(&pred_id)
                        .and_then(|&p_idx| entities.npcs[p_idx].predecessor);
                }
                worm_depth[idx] = depth;
            }
        }
        let mut draw_order: Vec<usize> = (0..entities.npcs.len()).collect();
        draw_order.sort_by_key(|&i| std::cmp::Reverse(worm_depth[i]));

        for idx in draw_order {
            let npc = &entities.npcs[idx];
            if (!npc.active && npc.hp <= 0) || npc.npc_type.0 == 36 {
                continue;
            }
            if npc.on_fire_ticks > 0 {
                self.emit_fire_trail(
                    npc.body.center(),
                    Vec2::new(0.0, 3.0),
                    npc.on_fire_ticks / 4,
                );
            }

            let pos = npc.body.position;
            let tile_pos = pos.to_tile_pos();
            let light = light_map.map_or(LightColor::WHITE, |lm| lm.get(tile_pos));
            // Bosses and glowing/emissive underworld/magic enemies stay readable;
            // standard enemies darken naturally in pitch-black caves like retail Terraria.
            let min_light = if npc.boss
                || matches!(
                    npc.npc_type.0,
                    4 | 13
                        ..=15
                            | 23
                            | 24
                            | 29
                            | 32
                            | 34
                            | 35
                            | 36
                            | 45
                            | 50
                            | 59
                            | 60
                            | 62
                            | 66
                            | 113
                            | 114
                            | 125
                            | 126
                            | 127
                            | 134
                            | 222
                            | 245
                            | 262
                            | 266
                            | 370
                            | 398
                            | 636
                            | 657
                            | 668
                ) {
                0.25
            } else {
                0.02
            };
            let light_factor = [
                light.r.clamp(min_light, 1.0),
                light.g.clamp(min_light, 1.0),
                light.b.clamp(min_light, 1.0),
                1.0,
            ];

            let hit_flash = npc.invulnerable_ticks > 0;

            match npc.npc_type.0 {
                6..=9 | 13..=15 | 23 | 173 | 181 | 239 | 240 | 266 | 267 | 666 => {
                    self.emit_evil_npc(npc, atlas_w, atlas_h, light_factor);
                }
                // Slime (NPC ID 1)
                1 => {
                    let frame_u8 = if npc.anim_frame > 0 {
                        npc.anim_frame
                    } else {
                        (npc.animation_frame % 2) as u8
                    };
                    let (uv, size) = if let Some(r) = self.asset_manager.get_npc_atlas_rect(1) {
                        compute_npc_sprite_frame_slice(
                            *r,
                            1,
                            frame_u8,
                            npc.direction == Direction::Right,
                            atlas_w,
                            atlas_h,
                        )
                    } else {
                        (white_uv, Vec2::new(32.0, 26.0))
                    };
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + npc.body.size.y - size.y,
                    );

                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Zombie (NPC ID 3)
                3 => {
                    let frame_u8 = if npc.anim_frame > 0 {
                        npc.anim_frame
                    } else {
                        (npc.animation_frame % 3) as u8
                    };
                    let facing_right = npc.direction == Direction::Right;
                    let (uv, size) = if let Some(r) = self.asset_manager.get_npc_atlas_rect(3) {
                        compute_npc_sprite_frame_slice(
                            *r,
                            3,
                            frame_u8,
                            facing_right,
                            atlas_w,
                            atlas_h,
                        )
                    } else {
                        (white_uv, Vec2::new(38.0, 48.0))
                    };
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + npc.body.size.y - size.y,
                    );

                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Demon Eye (NPC ID 2)
                2 => {
                    let frame_u8 = if npc.anim_frame > 0 {
                        npc.anim_frame
                    } else {
                        (npc.animation_frame % 2) as u8
                    };
                    let facing_right = npc.direction == Direction::Right;
                    let (uv, size) = if let Some(r) = self.asset_manager.get_npc_atlas_rect(2) {
                        compute_npc_sprite_frame_slice(
                            *r,
                            2,
                            frame_u8,
                            facing_right,
                            atlas_w,
                            atlas_h,
                        )
                    } else {
                        (white_uv, Vec2::new(38.0, 24.0))
                    };
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + (npc.body.size.y - size.y) * 0.5,
                    );
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Eye of Cthulhu Boss (NPC ID 4)
                4 => {
                    let frame_idx = (npc.animation_frame % 6) as i32;
                    let frame_y = frame_idx * 166;
                    let uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(4) {
                        r.sub_uv(0, frame_y, 110, 166, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };

                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    // Rotated quad centered at Eye's center
                    let center = Vec2::new(pos.x() + 50.0, pos.y() + 55.0);
                    let half_w = 55.0;
                    let half_h = 83.0;
                    let angle = npc.rotation;
                    let cos = angle.cos();
                    let sin = angle.sin();
                    let rotate_pt = |dx: f32, dy: f32| -> Vec2 {
                        Vec2::new(
                            center.x + (dx * cos - dy * sin),
                            center.y + (dx * sin + dy * cos),
                        )
                    };
                    let p0 = rotate_pt(-half_w, -half_h);
                    let p1 = rotate_pt(half_w, -half_h);
                    let p2 = rotate_pt(half_w, half_h);
                    let p3 = rotate_pt(-half_w, half_h);

                    self.emit_triangle(
                        p0,
                        p1,
                        p2,
                        [uv[0], uv[1]],
                        [uv[2], uv[1]],
                        [uv[2], uv[3]],
                        tint,
                    );
                    self.emit_triangle(
                        p0,
                        p2,
                        p3,
                        [uv[0], uv[1]],
                        [uv[2], uv[3]],
                        [uv[0], uv[3]],
                        tint,
                    );
                }

                // Servant of Cthulhu (NPC ID 5)
                5 => {
                    let frame_y = (npc.animation_frame % 2) as i32 * 32;
                    let uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(5) {
                        r.sub_uv(0, frame_y, 20, 32, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };

                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    let center = Vec2::new(pos.x() + 10.0, pos.y() + 10.0);
                    let half_w = 10.0;
                    let half_h = 16.0;
                    let angle = npc.rotation;
                    let cos = angle.cos();
                    let sin = angle.sin();
                    let rotate_pt = |dx: f32, dy: f32| -> Vec2 {
                        Vec2::new(
                            center.x + (dx * cos - dy * sin),
                            center.y + (dx * sin + dy * cos),
                        )
                    };
                    let p0 = rotate_pt(-half_w, -half_h);
                    let p1 = rotate_pt(half_w, -half_h);
                    let p2 = rotate_pt(half_w, half_h);
                    let p3 = rotate_pt(-half_w, half_h);

                    self.emit_triangle(
                        p0,
                        p1,
                        p2,
                        [uv[0], uv[1]],
                        [uv[2], uv[1]],
                        [uv[2], uv[3]],
                        tint,
                    );
                    self.emit_triangle(
                        p0,
                        p2,
                        p3,
                        [uv[0], uv[1]],
                        [uv[2], uv[3]],
                        [uv[0], uv[3]],
                        tint,
                    );
                }

                // Skeleton (NPC ID 21: 40x56 px, 15 frames)
                21 => {
                    let draw_pos = Vec2::new(pos.x() - 11.0, pos.y() - 14.0);
                    let size = Vec2::new(40.0, 56.0);
                    let frame_y = (npc.animation_frame % 15) as i32 * 56;

                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(21) {
                            let sub = r.sub_uv(0, frame_y, 40, 56, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };

                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }

                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Cave Bat (NPC ID 49: 44x40 px, 4 frames)
                49 => {
                    let draw_pos = Vec2::new(pos.x() - 11.0, pos.y() - 11.0);
                    let size = Vec2::new(44.0, 40.0);
                    let frame_y = (npc.animation_frame % 4) as i32 * 40;

                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(49) {
                            let sub = r.sub_uv(0, frame_y, 44, 40, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };

                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }

                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Giant Worm Head (10), Body (11), Tail (12): 18x30 px rotated quad
                10..=12 => {
                    let uv = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        r.sub_uv(0, 0, 18, 30, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };

                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    let center = Vec2::new(pos.x() + 9.0, pos.y() + 9.0);
                    let half_w = 9.0;
                    let half_h = 15.0;
                    let angle = npc.rotation;
                    let cos = angle.cos();
                    let sin = angle.sin();
                    let rotate_pt = |dx: f32, dy: f32| -> Vec2 {
                        Vec2::new(
                            center.x + (dx * cos - dy * sin),
                            center.y + (dx * sin + dy * cos),
                        )
                    };
                    let p0 = rotate_pt(-half_w, -half_h);
                    let p1 = rotate_pt(half_w, -half_h);
                    let p2 = rotate_pt(half_w, half_h);
                    let p3 = rotate_pt(-half_w, half_h);

                    self.emit_triangle(
                        p0,
                        p1,
                        p2,
                        [uv[0], uv[1]],
                        [uv[2], uv[1]],
                        [uv[2], uv[3]],
                        tint,
                    );
                    self.emit_triangle(
                        p0,
                        p2,
                        p3,
                        [uv[0], uv[1]],
                        [uv[2], uv[3]],
                        [uv[0], uv[3]],
                        tint,
                    );
                }

                // Skeletron Head (35: 114x132 px per frame, 2 frames) and Dungeon Guardian (68: 80x102 px)
                35 | 68 => {
                    let (uv, half_w, half_h, center) = if npc.npc_type.0 == 35 {
                        let frame_y = if npc.ai_state[1] > 0.0 { 132 } else { 0 };
                        let u = if let Some(r) = self.asset_manager.get_npc_atlas_rect(35) {
                            r.sub_uv(0, frame_y, 114, 132, atlas_w, atlas_h)
                        } else {
                            white_uv
                        };
                        (u, 57.0, 66.0, Vec2::new(pos.x() + 57.0, pos.y() + 66.0))
                    } else {
                        let u = if let Some(r) = self.asset_manager.get_npc_atlas_rect(68) {
                            r.sub_uv(0, 0, 80, 102, atlas_w, atlas_h)
                        } else {
                            white_uv
                        };
                        (u, 40.0, 51.0, Vec2::new(pos.x() + 40.0, pos.y() + 51.0))
                    };

                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    let angle = npc.rotation;
                    let cos = angle.cos();
                    let sin = angle.sin();
                    let rotate_pt = |dx: f32, dy: f32| -> Vec2 {
                        Vec2::new(
                            center.x + (dx * cos - dy * sin),
                            center.y + (dx * sin + dy * cos),
                        )
                    };
                    let p0 = rotate_pt(-half_w, -half_h);
                    let p1 = rotate_pt(half_w, -half_h);
                    let p2 = rotate_pt(half_w, half_h);
                    let p3 = rotate_pt(-half_w, half_h);

                    self.emit_triangle(
                        p0,
                        p1,
                        p2,
                        [uv[0], uv[1]],
                        [uv[2], uv[1]],
                        [uv[2], uv[3]],
                        tint,
                    );
                    self.emit_triangle(
                        p0,
                        p2,
                        p3,
                        [uv[0], uv[1]],
                        [uv[2], uv[3]],
                        [uv[0], uv[3]],
                        tint,
                    );
                }

                // Dungeon Monsters: Angry Bones (31: 40x56), Dark Caster (34: 28x30), Cursed Skull (32: 40x56)
                31 | 32 | 34 => {
                    let (draw_pos, size, frame_y, (w, h)) = match npc.npc_type.0 {
                        31 => (
                            Vec2::new(pos.x() - 11.0, pos.y() - 14.0),
                            Vec2::new(40.0, 56.0),
                            (npc.animation_frame % 15) as i32 * 56,
                            (40, 56),
                        ),
                        32 => (
                            Vec2::new(pos.x() - 11.0, pos.y() - 14.0),
                            Vec2::new(40.0, 56.0),
                            (npc.animation_frame % 6) as i32 * 56,
                            (40, 56),
                        ),
                        34 => (
                            Vec2::new(pos.x() - 1.0, pos.y() - 1.0),
                            Vec2::new(28.0, 30.0),
                            (npc.animation_frame % 3) as i32 * 30,
                            (28, 30),
                        ),
                        _ => (
                            Vec2::new(pos.x(), pos.y()),
                            Vec2::new(32.0, 32.0),
                            0,
                            (32, 32),
                        ),
                    };

                    let (mut uv0, mut uv1) = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        let sub = r.sub_uv(0, frame_y, w, h, atlas_w, atlas_h);
                        ([sub[0], sub[1]], [sub[2], sub[3]])
                    } else {
                        ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                    };

                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }

                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Ghost (NPC ID 316, Graveyard)
                316 => {
                    let rect = self
                        .asset_manager
                        .get_npc_atlas_rect(316)
                        .or_else(|| self.asset_manager.atlas.get("Ghost"))
                        .copied();
                    let (mut uv, size) = if let Some(r) = rect {
                        let frames = if r.height >= 120 { 4u32 } else { 1u32 };
                        let fh = (r.height / frames).max(1);
                        let fy = (npc.animation_frame % frames) as i32 * fh as i32;
                        (
                            r.sub_uv(0, fy, r.width, fh, atlas_w, atlas_h),
                            Vec2::new(r.width as f32, fh as f32) * npc.visual_scale,
                        )
                    } else {
                        (white_uv, npc.body.size)
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 0.85]
                    } else {
                        [
                            light_factor[0],
                            light_factor[1],
                            light_factor[2],
                            0.78 * npc.tint[3],
                        ]
                    };
                    let rot = if npc.rotation.abs() > 0.001 {
                        npc.rotation
                    } else {
                        (npc.body.velocity.x * 0.05).clamp(-0.25, 0.25)
                    };
                    self.emit_rotated_quad(npc.body.center(), size, uv, tint, rot);
                }

                // Moss / Maggot Zombie (NPC ID 631, Graveyard)
                631 => {
                    let (mut uv, size) = if let Some(r) = self.asset_manager.get_npc_atlas_rect(631)
                    {
                        let frames = if r.height >= 120 { 3u32 } else { 1u32 };
                        let fh = (r.height / frames).max(1);
                        let fy = (npc.animation_frame % frames) as i32 * fh as i32;
                        (
                            r.sub_uv(0, fy, r.width, fh, atlas_w, atlas_h),
                            Vec2::new(r.width as f32, fh as f32) * npc.visual_scale,
                        )
                    } else {
                        (white_uv, npc.body.size)
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + npc.body.size.y - size.y + 2.0,
                    );
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // King Slime (NPC ID 50: 174x120 px per frame, 6 frames in 174x720)
                50 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(174.0, 120.0) * scale;
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + npc.body.size.y - size.y,
                    );
                    let frame = (npc.animation_frame % 6) as i32;
                    let body_uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(50) {
                        r.sub_uv(0, frame * 120, 174, 120, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };

                    // 1. Draw Trapped Ninja inside the slime body (rendered first so translucent slime overlays him)
                    if let Some(ninja_rect) = self.asset_manager.atlas.get("Ninja") {
                        let ninja_size = Vec2::new(30.0, 44.0) * scale;
                        let ninja_pos = Vec2::new(
                            draw_pos.x + (size.x - ninja_size.x) * 0.5,
                            draw_pos.y + size.y * 0.52 - ninja_size.y * 0.5,
                        );
                        let ninja_uv = ninja_rect.sub_uv(
                            0,
                            0,
                            ninja_rect.width,
                            ninja_rect.height,
                            atlas_w,
                            atlas_h,
                        );
                        let ninja_tint = [
                            light_factor[0] * 0.90,
                            light_factor[1] * 0.90,
                            light_factor[2] * 0.90,
                            0.95,
                        ];
                        self.emit_quad(ninja_pos, ninja_size, ninja_uv, ninja_tint);
                    }

                    // 2. King Slime translucent blue body
                    let body_tint = if hit_flash {
                        [1.0, 0.45, 0.45, 0.85]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            0.82 * npc.tint[3],
                        ]
                    };
                    self.emit_quad(draw_pos, size, body_uv, body_tint);

                    // 3. Royal Golden Crown (Extra_39: 82x56) resting on top of King Slime's head
                    if let Some(crown_rect) = self.asset_manager.atlas.get("Extra_39") {
                        let crown_scale = scale * 0.65;
                        let crown_size = Vec2::new(82.0, 56.0) * crown_scale;
                        let crown_pos = Vec2::new(
                            draw_pos.x + (size.x - crown_size.x) * 0.5,
                            draw_pos.y - crown_size.y * 0.35,
                        );
                        let crown_uv = crown_rect.sub_uv(
                            0,
                            0,
                            crown_rect.width,
                            crown_rect.height,
                            atlas_w,
                            atlas_h,
                        );
                        let crown_tint = if hit_flash {
                            [1.0, 0.65, 0.65, 1.0]
                        } else {
                            [light_factor[0], light_factor[1], light_factor[2], 1.0]
                        };
                        self.emit_quad(crown_pos, crown_size, crown_uv, crown_tint);
                    }
                }

                // Spiked Slime (NPC ID 535: 40x34 px per frame, 2 frames in 40x68)
                535 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(40.0, 34.0) * scale;
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + npc.body.size.y - size.y,
                    );
                    let frame_y = if npc.animation_frame == 0 { 0 } else { 34 };
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(535) {
                        r.sub_uv(0, frame_y, 40, 34, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Left {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Queen Bee (NPC ID 222: 172x152 px per frame, 12 frames in 172x1824)
                222 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(172.0, 152.0) * scale;
                    let frame = if npc.animation_frame > 0 {
                        (npc.animation_frame % 12) as i32
                    } else if npc.ai_state[0] == 0.0 {
                        4 + ((self.animation_time * 16.0) as u32 % 8) as i32
                    } else {
                        ((self.animation_time * 12.0) as u32 % 4) as i32
                    };
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(222) {
                        r.sub_uv(0, frame * 152, 172, 152, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    self.emit_rotated_quad(npc.body.center(), size, uv, tint, npc.rotation);
                }

                // Bee minions (210: 16x18 px, 4 frames; 211: 10x12 px, 4 frames)
                210 | 211 => {
                    let (w, h) = if npc.npc_type.0 == 211 {
                        (10, 12)
                    } else {
                        (16, 18)
                    };
                    let frame = (npc.animation_frame % 4) as i32;
                    let mut uv = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        r.sub_uv(0, frame * h, w, h as u32, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(w as f32, h as f32) * scale;
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    self.emit_rotated_quad(npc.body.center(), size, uv, tint, npc.rotation);
                }

                // Deerclops (NPC ID 668: 218x240 px, 5 cols x 5 rows in 1090x1200)
                668 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(218.0, 240.0) * scale;
                    let col = (npc.animation_frame % 5) as i32 * 218;
                    let row = ((npc.animation_frame / 5) % 5) as i32 * 240;
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(668) {
                        r.sub_uv(col, row, 218, 240, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + npc.body.size.y - size.y + 4.0,
                    );
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Goblin Army: Peon (26), Thief (27), Warrior (28), Sorcerer (29), Scout (73), Archer (111)
                26..=29 | 73 | 111 => {
                    let (w, h) = if npc.npc_type.0 == 111 {
                        (56, 56)
                    } else {
                        (40, 56)
                    };
                    let (mut uv0, mut uv1) = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        let total_frames = (r.height / h).max(1);
                        let frame_y = (npc.animation_frame % total_frames) as i32 * h as i32;
                        let sub = r.sub_uv(0, frame_y, w, h, atlas_w, atlas_h);
                        ([sub[0], sub[1]], [sub[2], sub[3]])
                    } else {
                        ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                    };

                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }

                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    let draw_pos = Vec2::new(
                        pos.x() - (w as f32 - npc.body.size.x) * 0.5,
                        pos.y() + npc.body.size.y - h as f32,
                    );
                    let size = Vec2::new(w as f32, h as f32);
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Chaos Ball (NPC ID 30: 16x16 px)
                30 => {
                    let uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(30) {
                        r.sub_uv(0, 0, 16, 16, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    let tint = if hit_flash {
                        [1.0, 0.60, 0.60, 1.0]
                    } else {
                        [
                            0.85 * light_factor[0],
                            0.35 * light_factor[1],
                            0.95 * light_factor[2],
                            0.90,
                        ]
                    };
                    let draw_pos = Vec2::new(pos.x() - 1.0, pos.y() - 1.0);
                    let size = Vec2::new(16.0, 16.0);
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Wall of Flesh Mouth (NPC ID 113: 142x106 px per frame, 2 frames in 142x212)
                113 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(142.0, 106.0) * scale;
                    let frame_y = if npc.ai_state[0] > 100.0
                        || (npc.hp as f32 / npc.max_hp.max(1) as f32) < 0.25
                    {
                        106
                    } else {
                        0
                    };
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(113) {
                        r.sub_uv(0, frame_y, 142, 106, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + (npc.body.size.y - size.y) * 0.5,
                    );
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Wall of Flesh Eye (NPC ID 114: 130x106 px per frame, 2 frames in 130x212)
                114 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(130.0, 106.0) * scale;
                    let frame_y = if npc.ai_state[0] > 60.0
                        || (npc.hp as f32 / npc.max_hp.max(1) as f32) < 0.50
                    {
                        106
                    } else {
                        0
                    };
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(114) {
                        r.sub_uv(0, frame_y, 130, 106, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    let draw_pos = Vec2::new(
                        pos.x() + (npc.body.size.x - size.x) * 0.5,
                        pos.y() + (npc.body.size.y - size.y) * 0.5,
                    );
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // The Hungry (Attached, NPC ID 115: 44x38 px per frame, 3 frames in 44x114)
                115 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(44.0, 38.0) * scale;
                    let frame_y = (npc.animation_frame % 3) as i32 * 38;
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(115) {
                        r.sub_uv(0, frame_y, 44, 38, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    let rot = if npc.rotation.abs() > 0.001 {
                        npc.rotation
                    } else if npc.direction == Direction::Right {
                        0.0
                    } else {
                        std::f32::consts::PI
                    };
                    self.emit_rotated_quad(npc.body.center(), size, uv, tint, rot);
                }

                // The Hungry (Detached, NPC ID 116: 110x100 px per frame, 3 frames in 110x300)
                116 => {
                    let scale = if npc.visual_scale > 0.05 {
                        npc.visual_scale
                    } else {
                        1.0
                    };
                    let size = Vec2::new(55.0, 50.0) * scale;
                    let frame_y = (npc.animation_frame % 3) as i32 * 100;
                    let mut uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(116) {
                        r.sub_uv(0, frame_y, 110, 100, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    if npc.direction == Direction::Right {
                        uv.swap(0, 2);
                    }
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    let rot = if npc.rotation.abs() > 0.001 {
                        npc.rotation
                    } else {
                        npc.body.velocity.y.atan2(npc.body.velocity.x)
                    };
                    self.emit_rotated_quad(npc.body.center(), size, uv, tint, rot);
                }

                // Leech Head (117), Body (118), Tail (119): 18x30 px rotated worm quads
                117..=119 => {
                    let uv = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        r.sub_uv(0, 0, 18, 30, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    self.emit_rotated_quad(
                        npc.body.center(),
                        Vec2::new(18.0, 30.0),
                        uv,
                        tint,
                        npc.rotation,
                    );
                }

                // Fire Imp (NPC ID 24: 54x56 px per frame, 10 frames in 54x560)
                24 => {
                    let (w, h) = (54u32, 56u32);
                    let frame_y = (npc.animation_frame % 10) as i32 * 56;
                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(24) {
                            let sub = r.sub_uv(0, frame_y, w, h, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };
                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }
                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };
                    let draw_pos = Vec2::new(
                        pos.x() - (w as f32 - npc.body.size.x) * 0.5,
                        pos.y() + npc.body.size.y - h as f32,
                    );
                    self.emit_quad(draw_pos, Vec2::new(w as f32, h as f32), uv, tint);
                }

                // Burning Sphere (NPC ID 25: 16x16 px)
                25 => {
                    let uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(25) {
                        r.sub_uv(0, 0, 16, 16, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    let tint = if hit_flash {
                        [1.0, 0.60, 0.60, 1.0]
                    } else {
                        [1.0, 0.65 * light_factor[1], 0.20 * light_factor[2], 0.95]
                    };
                    self.emit_rotated_quad(
                        npc.body.center(),
                        Vec2::splat(16.0),
                        uv,
                        tint,
                        npc.rotation,
                    );
                }

                // Lava Slime (NPC ID 59: 32x26 px per frame, 2 frames in 32x52)
                59 => {
                    let draw_pos = Vec2::new(pos.x() - 4.0, pos.y() - 2.0);
                    let size = Vec2::new(32.0, 26.0);
                    let frame_y = if npc.animation_frame == 0 { 0 } else { 26 };
                    let uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(59) {
                        r.sub_uv(0, frame_y, 32, 26, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [1.0, 0.40 * light_factor[1], 0.10 * light_factor[2], 0.95]
                    };
                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Hellbat (NPC ID 60: 44x40 px per frame, 4 frames in 44x160)
                60 => {
                    let (w, h) = (44u32, 40u32);
                    let frame_y = (npc.animation_frame % 4) as i32 * 40;
                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(60) {
                            let sub = r.sub_uv(0, frame_y, w, h, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };
                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }
                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };
                    let draw_pos = Vec2::new(
                        pos.x() - (w as f32 - npc.body.size.x) * 0.5,
                        pos.y() + (npc.body.size.y - h as f32) * 0.5,
                    );
                    self.emit_quad(draw_pos, Vec2::new(w as f32, h as f32), uv, tint);
                }

                // Demon (62: 86x62 px, 5 frames in 86x310) & Voodoo Demon (66: 86x88 px, 5 frames in 86x440)
                62 | 66 => {
                    let (w, h) = if npc.npc_type.0 == 66 {
                        (86u32, 88u32)
                    } else {
                        (86u32, 62u32)
                    };
                    let frame_y = (npc.animation_frame % 5) as i32 * h as i32;
                    let (mut uv0, mut uv1) = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        let sub = r.sub_uv(0, frame_y, w, h, atlas_w, atlas_h);
                        ([sub[0], sub[1]], [sub[2], sub[3]])
                    } else {
                        ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                    };
                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }
                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.45, 0.45, 1.0]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    let draw_pos =
                        Vec2::new(pos.x() - (w as f32 - npc.body.size.x) * 0.5, pos.y() - 10.0);
                    self.emit_quad(draw_pos, Vec2::new(w as f32, h as f32), uv, tint);
                }

                // Town NPCs: Merchant (17), Nurse (18), Arms Dealer (19), Dryad (20), Guide (22), Old Man (37), Demolitionist (38), Clothier (54), Bound Goblin (105), Goblin Tinkerer (107), Wizard (108), Witch Doctor (228)
                17 | 18 | 19 | 20 | 22 | 37 | 38 | 54 | 105 | 107 | 108 | 228 => {
                    let (fallback_w, fallback_h, fallback_frames): (u32, u32, u32) =
                        match npc.npc_type.0 {
                            17 => (40, 56, 25),  // Merchant
                            18 => (40, 56, 23),  // Nurse
                            19 => (40, 56, 25),  // Arms Dealer
                            20 => (40, 56, 25),  // Dryad
                            22 => (40, 56, 26),  // Guide
                            37 => (40, 56, 21),  // Old Man
                            38 => (40, 56, 25),  // Demolitionist
                            54 => (48, 58, 23),  // Clothier
                            105 => (32, 36, 1),  // Bound Goblin
                            107 => (40, 56, 25), // Goblin Tinkerer
                            108 => (40, 64, 23), // Wizard
                            228 => (50, 56, 26), // Witch Doctor
                            _ => (40, 56, 20),
                        };
                    let (mut uv0, mut uv1, w, h) = if let Some(r) =
                        self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16)
                    {
                        let h = if npc.npc_type.0 == 105 {
                            36.min(r.height)
                        } else if npc.npc_type.0 == 54 && r.height >= 58 && r.height % 58 == 0 {
                            58
                        } else if r.height >= 56 && r.height % 56 == 0 {
                            56
                        } else {
                            (r.height / fallback_frames.max(1)).max(1)
                        };
                        let max_frames = (r.height / h).max(1);
                        let active_frame = if npc.anim_frame > 0 {
                            u32::from(npc.anim_frame)
                        } else {
                            npc.animation_frame
                        };
                        let frame_y = (active_frame % max_frames) as i32 * h as i32;
                        let sub = r.sub_uv(0, frame_y, r.width, h, atlas_w, atlas_h);
                        ([sub[0], sub[1]], [sub[2], sub[3]], r.width, h)
                    } else {
                        (
                            [white_uv[0], white_uv[1]],
                            [white_uv[2], white_uv[3]],
                            fallback_w,
                            fallback_h,
                        )
                    };
                    // Soles of Town NPC shoes sit at bottom of frame; align with bottom of hitbox
                    let floor_offset = if npc.npc_type.0 == 105 { 2.0 } else { 0.0 };
                    let draw_pos = Vec2::new(
                        pos.x() - (w as f32 - npc.body.size.x) * 0.5,
                        pos.y() + npc.body.size.y - h as f32 + floor_offset,
                    );
                    let size = Vec2::new(w as f32, h as f32);

                    // Retail Town NPC sheets face left by default; flip horizontally when facing right
                    if npc.direction == Direction::Right {
                        std::mem::swap(&mut uv0[0], &mut uv1[0]);
                    }

                    let uv = [uv0[0], uv0[1], uv1[0], uv1[1]];
                    let tint = if hit_flash {
                        [1.0, 0.35, 0.35, 1.0]
                    } else {
                        [light_factor[0], light_factor[1], light_factor[2], 1.0]
                    };

                    self.emit_quad(draw_pos, size, uv, tint);
                }

                // Universal catalog NPC / negative netID renderer with exact vertical spritesheet slicing
                _ => {
                    let npc_i16 = i16::try_from(npc.npc_type.0).unwrap_or(0);
                    let sprite_id = resolve_npc_base_sprite_id(npc_i16);
                    let facing_right = npc.direction == Direction::Right
                        || (npc.body.velocity.x > 0.15 && npc.direction != Direction::Left);
                    let effective_frame = if npc.anim_frame > 0 {
                        npc.anim_frame
                    } else {
                        (npc.animation_frame
                            % u32::from(
                                terraria_entities::sprite_frames::npc_sprite_frame_count(npc_i16)
                                    .max(1),
                            )) as u8
                    };
                    let (uv, base_size) = if let Some(r) = self
                        .asset_manager
                        .get_npc_atlas_rect(npc_i16)
                        .or_else(|| self.asset_manager.get_npc_atlas_rect(sprite_id))
                    {
                        compute_npc_sprite_frame_slice(
                            *r,
                            npc_i16,
                            effective_frame,
                            facing_right,
                            atlas_w,
                            atlas_h,
                        )
                    } else {
                        (
                            white_uv,
                            Vec2::new(npc.body.size.x.max(16.0), npc.body.size.y.max(16.0)),
                        )
                    };
                    let size = base_size * npc.visual_scale.max(0.1);
                    let tint = if hit_flash {
                        [1.0, 0.38, 0.38, npc.tint[3]]
                    } else {
                        [
                            npc.tint[0] * light_factor[0],
                            npc.tint[1] * light_factor[1],
                            npc.tint[2] * light_factor[2],
                            npc.tint[3],
                        ]
                    };
                    if npc.rotation.abs() > 1e-4 {
                        let center = pos.0 + npc.body.size * 0.5;
                        self.emit_rotated_quad(center, size, uv, tint, npc.rotation);
                    } else {
                        let draw_pos = Vec2::new(
                            pos.x() + (npc.body.size.x - size.x) * 0.5,
                            pos.y() + npc.body.size.y - size.y,
                        );
                        self.emit_quad(draw_pos, size, uv, tint);
                    }
                }
            }

            // Health bar if damaged (skip for bosses, which have the bottom-center boss bar)
            if !npc.boss && npc.hp < npc.max_hp && npc.hp > 0 {
                let bar_w = 28.0;
                let bar_h = 4.0;
                let bar_pos = Vec2::new(
                    pos.x() + (npc.body.size.x - bar_w) * 0.5,
                    pos.y() + npc.body.size.y + 4.0,
                );
                let hp_ratio = (npc.hp as f32 / npc.max_hp.max(1) as f32).clamp(0.0, 1.0);
                let fill_color = if hp_ratio > 0.5 {
                    let t = (hp_ratio - 0.5) * 2.0;
                    [0.95 - 0.75 * t, 0.90, 0.15, 1.0]
                } else {
                    let t = hp_ratio * 2.0;
                    [0.95, 0.15 + 0.75 * t, 0.15, 1.0]
                };

                // Background
                self.emit_quad(
                    bar_pos,
                    Vec2::new(bar_w, bar_h),
                    white_uv,
                    [0.0, 0.0, 0.0, 0.8],
                );
                // Fill
                self.emit_quad(
                    Vec2::new(bar_pos.x + 1.0, bar_pos.y + 1.0),
                    Vec2::new((bar_w - 2.0) * hp_ratio, bar_h - 2.0),
                    white_uv,
                    fill_color,
                );
            }
        }
    }

    /// Emits flying projectiles (arrows with ballistic orientation, spinning shurikens).
    pub fn emit_projectiles(
        &mut self,
        entities: &EntityManager,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        light_map: Option<&LightMap>,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        for proj in &entities.projectiles {
            if !proj.active {
                continue;
            }
            let pos = proj.body.position;
            let proj_id = proj.proj_type.0 as u16;
            if matches!(proj_id, 2 | 1078) {
                self.emit_fire_trail(
                    proj.body.center(),
                    proj.body.velocity,
                    proj.lifetime_ticks / 4,
                );
            }
            if proj_id == 5 {
                self.emit_enchanted_trail(
                    proj.body.center(),
                    proj.body.velocity,
                    proj.lifetime_ticks / 4,
                );
            }
            if let terraria_entities::evil_weapons::ProjectileMotion::SpearShockwave { age, aim } =
                proj.motion
            {
                let center = proj.body.center();
                let normal = Vec2::new(-aim.y, aim.x);
                let alpha = (1.0 - age as f32 / 8.0).max(0.0);
                let expand = 1.0 + age as f32 * 0.08;
                let w_uv = [white_uv[0], white_uv[1]];
                let segments = 6usize;
                for (band_lead, band_trail, color) in [
                    (
                        16.0 * expand,
                        4.0 * expand,
                        [0.42, 0.22, 0.68, alpha * 0.35],
                    ),
                    (
                        13.0 * expand,
                        6.0 * expand,
                        [0.76, 0.52, 0.94, alpha * 0.65],
                    ),
                    (
                        11.0 * expand,
                        8.0 * expand,
                        [0.96, 0.90, 1.00, alpha * 0.85],
                    ),
                ] {
                    for s in 0..segments {
                        let t0 = (s as f32 / segments as f32) * 2.0 - 1.0;
                        let t1 = ((s + 1) as f32 / segments as f32) * 2.0 - 1.0;
                        let arc0 = 1.0 - t0 * t0;
                        let arc1 = 1.0 - t1 * t1;
                        let lat0 = t0 * 24.0 * expand;
                        let lat1 = t1 * 24.0 * expand;
                        let f0 =
                            center + normal * lat0 + aim * (band_lead * arc0 - 6.0 * (1.0 - arc0));
                        let f1 =
                            center + normal * lat1 + aim * (band_lead * arc1 - 6.0 * (1.0 - arc1));
                        let b1 = center
                            + normal * lat1
                            + aim * (band_trail * arc1 - 10.0 * (1.0 - arc1));
                        let b0 = center
                            + normal * lat0
                            + aim * (band_trail * arc0 - 10.0 * (1.0 - arc0));
                        let seg_alpha = color[3] * (0.3 + 0.7 * (arc0 + arc1) * 0.5);
                        let seg_col = [color[0], color[1], color[2], seg_alpha];
                        self.emit_triangle(f0, f1, b1, w_uv, w_uv, w_uv, seg_col);
                        self.emit_triangle(f0, b1, b0, w_uv, w_uv, w_uv, seg_col);
                    }
                }
                continue;
            }

            let light_factor = if let Some(lm) = light_map {
                let l = lm.get(pos.to_tile_pos());
                [
                    l.r.clamp(0.15, 1.0),
                    l.g.clamp(0.15, 1.0),
                    l.b.clamp(0.15, 1.0),
                ]
            } else {
                [1.0, 1.0, 1.0]
            };
            if let terraria_entities::evil_weapons::ProjectileMotion::VanityPet {
                age,
                airborne,
                trail,
            } = proj.motion
            {
                self.emit_vanity_pet(proj, age, airborne, &trail, light_factor);
                continue;
            }
            let tint = if matches!(proj_id, 18 | 500) {
                [1.0; 4]
            } else {
                [light_factor[0], light_factor[1], light_factor[2], 1.0]
            };

            let (uv, size) = if let Some(r) = self.asset_manager.get_projectile_atlas_rect(proj_id)
            {
                if proj_id == 962 {
                    // Native debris sheet: 3 columns by 4 rows, 32px cells on a 34px stride.
                    let frame = proj.id.0 % 12;
                    (
                        r.sub_uv(
                            (frame % 3 * 34) as i32,
                            (frame / 3 * 34) as i32,
                            32,
                            32,
                            atlas_w,
                            atlas_h,
                        ),
                        Vec2::splat(32.0),
                    )
                } else {
                    let special_anim = match proj.motion {
                        terraria_entities::evil_weapons::ProjectileMotion::LightPet { age }
                            if proj_id == 500 =>
                        {
                            Some((4u32, age))
                        }
                        terraria_entities::evil_weapons::ProjectileMotion::RainCloud { age } => {
                            Some((6u32, age))
                        }
                        _ if proj_id == 1078 => Some((
                            3u32,
                            ((self.animation_time * 60.0) as u32)
                                .wrapping_add(proj.lifetime_ticks)
                                .wrapping_add(proj.id.0.wrapping_mul(5)),
                        )),
                        _ if proj_id == 961 => Some((5u32, proj.id.0.wrapping_mul(6))),
                        _ => None,
                    };
                    if let Some((frames, age)) = special_anim {
                        let height = (r.height / frames.max(1)).max(1);
                        let drawn_height = if proj_id == 1078 {
                            16.min(height)
                        } else {
                            height
                        };
                        let draw_size = if proj_id == 961
                            && matches!(
                                proj.motion,
                                terraria_entities::evil_weapons::ProjectileMotion::DeerIceSpike { .. }
                            ) {
                            // Native row is horizontal; the anchored hazard rotates it upright.
                            Vec2::new(proj.body.size.y, proj.body.size.x)
                        } else {
                            Vec2::new(r.width as f32, drawn_height as f32)
                        };
                        (
                            r.sub_uv(
                                0,
                                ((age / 6 % frames) * height) as i32,
                                r.width,
                                drawn_height,
                                atlas_w,
                                atlas_h,
                            ),
                            draw_size,
                        )
                    } else {
                        compute_projectile_sprite_frame_slice(
                            *r,
                            i16::try_from(proj.proj_type.0).unwrap_or(0),
                            proj.anim_frame,
                            atlas_w,
                            atlas_h,
                        )
                    }
                }
            } else {
                (white_uv, proj.body.size)
            };

            let center = Vec2::new(
                pos.x() + proj.body.size.x * 0.5,
                pos.y() + proj.body.size.y * 0.5,
            );
            let half_w = size.x * 0.5;
            let half_h = size.y * 0.5;

            // Grappling Hook Chain rendering
            if matches!(proj_id, 13 | 25 | 230 | 235 | 236) {
                let chain_uv = if let Some(cr) = self.asset_manager.atlas.get("Chain") {
                    cr.sub_uv(0, 0, 12, 12, atlas_w, atlas_h)
                } else {
                    white_uv
                };

                let from = proj.origin_pos.0;
                let to = center;
                let chain_vec = to - from;
                let chain_len = chain_vec.length();
                if chain_len > 10.0 {
                    let chain_dir = chain_vec.normalize();
                    let step = 10.0;
                    let num_links = (chain_len / step) as usize;
                    for link_idx in 0..num_links {
                        let link_center = from + chain_dir * (link_idx as f32 * step + 5.0);
                        let l_angle = chain_dir.y.atan2(chain_dir.x) + std::f32::consts::FRAC_PI_2;
                        let l_cos = l_angle.cos();
                        let l_sin = l_angle.sin();
                        let l_rot = |dx: f32, dy: f32| -> Vec2 {
                            Vec2::new(
                                link_center.x + (dx * l_cos - dy * l_sin),
                                link_center.y + (dx * l_sin + dy * l_cos),
                            )
                        };
                        let lp0 = l_rot(-6.0, -6.0);
                        let lp1 = l_rot(6.0, -6.0);
                        let lp2 = l_rot(6.0, 6.0);
                        let lp3 = l_rot(-6.0, 6.0);

                        self.emit_triangle(
                            lp0,
                            lp1,
                            lp2,
                            [chain_uv[0], chain_uv[1]],
                            [chain_uv[2], chain_uv[1]],
                            [chain_uv[2], chain_uv[3]],
                            tint,
                        );
                        self.emit_triangle(
                            lp2,
                            lp3,
                            lp0,
                            [chain_uv[2], chain_uv[3]],
                            [chain_uv[0], chain_uv[3]],
                            [chain_uv[0], chain_uv[1]],
                            tint,
                        );
                    }
                }
            }

            // Align arrow & hook sprites with +FRAC_PI_2; rotate other projectiles along explicit angle or velocity.
            let angle = if proj_id == 1078 && proj.rotation == 0.0 {
                if proj.body.velocity.length_squared() > 0.01 {
                    proj.body.velocity.y.atan2(proj.body.velocity.x) + std::f32::consts::FRAC_PI_2
                } else {
                    self.animation_time * 4.5 + proj.id.0 as f32
                }
            } else {
                compute_projectile_rotation(proj_id, proj.rotation, proj.body.velocity)
            };

            let _ = (half_w, half_h);
            self.emit_rotated_quad(center, size, uv, tint, angle);
        }
    }

    /// Emits physics-driven gore debris pieces (`Gore_{id}` sprites when loaded, else rotating tinted quads)
    /// with linear fade-out over the final 60 ticks.
    pub fn emit_gores(
        &mut self,
        gores: &[terraria_entities::manager::GorePiece],
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
        light_map: Option<&LightMap>,
    ) {
        if gores.is_empty() {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        for gore in gores {
            if gore.life_ticks == 0 {
                continue;
            }
            let alpha = gore_fade_alpha(gore.life_ticks, gore.color[3]);
            if alpha <= 0.005 {
                continue;
            }
            let light = light_map.map_or(LightColor::WHITE, |lm| lm.get(gore.pos.to_tile_pos()));
            let lr = light.r.clamp(0.08, 1.0);
            let lg = light.g.clamp(0.08, 1.0);
            let lb = light.b.clamp(0.08, 1.0);

            let gore_key = format!("Gore_{}", gore.gore_id);
            if let Some(rect) = self.asset_manager.atlas.get(&gore_key).copied() {
                let uv = rect.sub_uv(0, 0, rect.width, rect.height, atlas_w, atlas_h);
                let size = Vec2::new(rect.width as f32, rect.height as f32);
                self.emit_rotated_quad(gore.pos.0, size, uv, [lr, lg, lb, alpha], gore.rotation);
            } else {
                let r = (f32::from(gore.color[0]) / 255.0) * lr;
                let g = (f32::from(gore.color[1]) / 255.0) * lg;
                let b = (f32::from(gore.color[2]) / 255.0) * lb;
                let body_size = Vec2::new(9.0, 6.0);
                self.emit_rotated_quad(
                    gore.pos.0,
                    body_size,
                    white_uv,
                    [r, g, b, alpha],
                    gore.rotation,
                );
                let hi_col = [
                    (r * 1.25).min(1.0),
                    (g * 1.25).min(1.0),
                    (b * 1.25).min(1.0),
                    alpha * 0.75,
                ];
                self.emit_rotated_quad(
                    gore.pos.0,
                    Vec2::new(4.5, 3.0),
                    white_uv,
                    hi_col,
                    gore.rotation,
                );
            }
        }
    }

    /// Emits tile targeting highlight box and mining damage crack overlay.
    pub fn emit_cursor_highlight(
        &mut self,
        target_pos: TilePos,
        in_reach: bool,
        damage_percent: i32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let px = target_pos.x as f32 * TILE_SIZE;
        let py = target_pos.y as f32 * TILE_SIZE;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        let border_color = if in_reach {
            [0.1, 0.9, 1.0, 0.85] // Bright cyan when in range
        } else {
            [0.9, 0.2, 0.2, 0.45] // Translucent red when out of reach
        };

        // Draw 1.5px border
        self.emit_quad(
            Vec2::new(px, py),
            Vec2::new(TILE_SIZE, 1.5),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px, py + TILE_SIZE - 1.5),
            Vec2::new(TILE_SIZE, 1.5),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px, py),
            Vec2::new(1.5, TILE_SIZE),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px + TILE_SIZE - 1.5, py),
            Vec2::new(1.5, TILE_SIZE),
            white_uv,
            border_color,
        );

        if damage_percent > 0 {
            let alpha = (damage_percent as f32 / 100.0).clamp(0.0, 0.7);
            self.emit_quad(
                Vec2::new(px + 2.0, py + 2.0),
                Vec2::new(TILE_SIZE - 4.0, TILE_SIZE - 4.0),
                white_uv,
                [0.0, 0.0, 0.0, alpha],
            );
        }
    }

    /// Emits a progressive 4-stage mining crack overlay over `tile_pos` in world space.
    ///
    /// Uses `TileCracks` from the loaded texture atlas when available, falling back to crisp
    /// escalating procedural pixel fracture segments across stages `0..=3`.
    pub fn emit_mining_crack_overlay(
        &mut self,
        tile_pos: TilePos,
        damage_progress: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let Some(stage) = mining_crack_stage(damage_progress) else {
            return;
        };
        let px = tile_pos.x as f32 * TILE_SIZE;
        let py = tile_pos.y as f32 * TILE_SIZE;

        if let Some(rect) = self.asset_manager.atlas.get("TileCracks").copied() {
            let uv = if rect.height >= 64 {
                // Vanilla Terraria TileCracks.xnb: 6 columns (variations) x 4 rows (stages), 18x18 stride.
                let cell_stride_y = if rect.height >= 72 {
                    18
                } else {
                    (rect.height / 4).max(1)
                };
                let cell_stride_x = if rect.width >= 108 {
                    18
                } else {
                    (rect.width / 6).max(16)
                };
                let cols = (rect.width / cell_stride_x).max(1) as i32;
                let col = tile_pos
                    .x
                    .wrapping_mul(31)
                    .wrapping_add(tile_pos.y.wrapping_mul(17))
                    .rem_euclid(cols) as u32;
                let sx = (col * cell_stride_x) as i32;
                let sy = (u32::from(stage) * cell_stride_y) as i32;
                rect.sub_uv(sx, sy, 16, 16, atlas_w, atlas_h)
            } else if rect.width >= 64 {
                // Horizontal 4-stage strip fallback.
                let cell_stride_x = (rect.width / 4).max(1);
                let sx = (u32::from(stage) * cell_stride_x) as i32;
                rect.sub_uv(
                    sx,
                    0,
                    cell_stride_x.min(16),
                    rect.height.min(16),
                    atlas_w,
                    atlas_h,
                )
            } else {
                rect.sub_uv(
                    0,
                    0,
                    rect.width.min(16),
                    rect.height.min(16),
                    atlas_w,
                    atlas_h,
                )
            };
            self.emit_quad(
                Vec2::new(px, py),
                Vec2::splat(TILE_SIZE),
                uv,
                [1.0, 1.0, 1.0, 0.92],
            );
            return;
        }

        // Crisp procedural pixel fracture segments escalating across stages 0..=3.
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let flip_x = ((tile_pos.x.wrapping_mul(13) ^ tile_pos.y.wrapping_mul(29)) & 1) != 0;
        let flip_y = ((tile_pos.x.wrapping_mul(7) ^ tile_pos.y.wrapping_mul(19)) & 2) != 0;
        let crack_alpha = match stage {
            0 => 0.68_f32,
            1 => 0.78,
            2 => 0.86,
            _ => 0.94,
        };
        let dark = [0.05, 0.04, 0.06, crack_alpha];
        let rim = [0.85, 0.88, 0.94, crack_alpha * 0.24];

        if stage >= 3 {
            self.emit_quad(
                Vec2::new(px + 1.0, py + 1.0),
                Vec2::splat(TILE_SIZE - 2.0),
                white_uv,
                [0.04, 0.03, 0.05, 0.22],
            );
        }

        let mut emit_seg = |rx: f32, ry: f32, rw: f32, rh: f32, color: [f32; 4]| {
            let x = if flip_x {
                px + (TILE_SIZE - rx - rw)
            } else {
                px + rx
            };
            let y = if flip_y {
                py + (TILE_SIZE - ry - rh)
            } else {
                py + ry
            };
            self.emit_quad(Vec2::new(x, y), Vec2::new(rw, rh), white_uv, color);
        };

        // Stage 0: subtle central hairline crack
        let stage0: &[(f32, f32, f32, f32)] = &[
            (7.0, 7.0, 2.0, 2.0),
            (5.0, 6.0, 2.0, 1.0),
            (9.0, 8.0, 2.0, 1.0),
            (7.0, 9.0, 1.0, 2.0),
        ];
        for &(x, y, w, h) in stage0 {
            emit_seg(x, y, w, h, dark);
        }

        // Stage 1: branching mid-tile fissures
        if stage >= 1 {
            let stage1: &[(f32, f32, f32, f32)] = &[
                (4.0, 4.0, 1.5, 2.0),
                (10.0, 9.0, 2.0, 1.5),
                (6.0, 11.0, 2.0, 1.0),
                (8.0, 5.0, 2.0, 1.0),
                (10.0, 4.0, 1.5, 1.5),
            ];
            for &(x, y, w, h) in stage1 {
                emit_seg(x, y, w, h, dark);
            }
        }

        // Stage 2: deep fractured web extending toward tile edges with crisp edge highlights
        if stage >= 2 {
            let stage2: &[(f32, f32, f32, f32)] = &[
                (2.0, 3.0, 2.0, 1.5),
                (11.5, 2.0, 2.0, 2.0),
                (12.0, 10.0, 2.0, 1.5),
                (4.0, 12.0, 2.0, 1.5),
                (3.0, 8.0, 2.0, 1.5),
                (9.0, 11.0, 1.5, 2.5),
            ];
            for &(x, y, w, h) in stage2 {
                emit_seg(x + 1.0, y, w, h, rim);
                emit_seg(x, y, w, h, dark);
            }
        }

        // Stage 3: shattered fractures reaching all edges + chipped center cavity
        if stage >= 3 {
            let stage3: &[(f32, f32, f32, f32)] = &[
                (0.5, 2.0, 2.0, 1.5),
                (13.5, 1.0, 2.0, 1.5),
                (13.5, 11.5, 2.0, 2.0),
                (1.5, 13.0, 2.5, 2.0),
                (1.0, 8.5, 2.0, 1.5),
                (10.0, 13.5, 2.0, 2.0),
                (6.5, 6.5, 3.0, 3.0),
            ];
            for &(x, y, w, h) in stage3 {
                emit_seg(x + 1.0, y, w, h, rim);
                emit_seg(x, y, w, h, dark);
            }
        }
    }

    /// Emits Terraria's golden-yellow 2px Smart Cursor highlight box around a 16x16 world tile.
    pub fn emit_smart_cursor_highlight(
        &mut self,
        target_pos: TilePos,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let px = target_pos.x as f32 * TILE_SIZE;
        let py = target_pos.y as f32 * TILE_SIZE;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let border_color = [1.0, 0.92, 0.20, 0.95];
        let thickness = 2.0;

        self.emit_quad(
            Vec2::new(px, py),
            Vec2::new(TILE_SIZE, thickness),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px, py + TILE_SIZE - thickness),
            Vec2::new(TILE_SIZE, thickness),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px, py + thickness),
            Vec2::new(thickness, TILE_SIZE - thickness * 2.0),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px + TILE_SIZE - thickness, py + thickness),
            Vec2::new(thickness, TILE_SIZE - thickness * 2.0),
            white_uv,
            border_color,
        );
        self.emit_quad(
            Vec2::new(px + thickness, py + thickness),
            Vec2::new(TILE_SIZE - thickness * 2.0, TILE_SIZE - thickness * 2.0),
            white_uv,
            [1.0, 0.92, 0.20, 0.14],
        );
    }

    /// Emits active world-space particles (`TileDust`, `TorchFlame`, liquid splashes, weather, boss explosions).
    #[allow(clippy::too_many_arguments)]
    pub fn emit_particles(
        &mut self,
        camera: &Camera2D,
        particles: &[crate::particles::Particle],
        light_map: Option<&LightMap>,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if particles.is_empty() {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let (view_min, view_max) = camera.view_bounds();
        let min_x = view_min.x() - 32.0;
        let max_x = view_max.x() + 32.0;
        let min_y = view_min.y() - 32.0;
        let max_y = view_max.y() + 32.0;

        for particle in particles {
            if !particle.is_alive() || particle.size <= 0.0 {
                continue;
            }
            let pos = particle.pos;
            if pos.x < min_x || pos.x > max_x || pos.y < min_y || pos.y > max_y {
                continue;
            }
            let rgba = particle.effective_rgba();
            if rgba[3] == 0 {
                continue;
            }
            let mut color = [
                f32::from(rgba[0]) / 255.0,
                f32::from(rgba[1]) / 255.0,
                f32::from(rgba[2]) / 255.0,
                f32::from(rgba[3]) / 255.0,
            ];
            if !particle.emissive {
                if let Some(lm) = light_map {
                    let l = lm.get(WorldPos(pos).to_tile_pos());
                    color[0] *= l.r.clamp(0.05, 1.0);
                    color[1] *= l.g.clamp(0.05, 1.0);
                    color[2] *= l.b.clamp(0.05, 1.0);
                }
            }
            let size = particle.size;
            let half = size * 0.5;
            self.emit_quad(
                Vec2::new(pos.x - half, pos.y - half),
                Vec2::splat(size),
                white_uv,
                color,
            );
        }
    }

    /// Emits floating world-space combat numbers and pickup labels projected into crisp screen space.
    pub fn emit_combat_text(
        &mut self,
        camera: &Camera2D,
        entries: &[crate::combat_text::CombatTextEntry],
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if entries.is_empty() {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;

        for entry in entries {
            if entry.life_ticks == 0 || entry.text.is_empty() {
                continue;
            }
            let rgba = entry.effective_rgba();
            if rgba[3] == 0 {
                continue;
            }
            let screen_pos = camera.world_to_screen(WorldPos(entry.pos));
            let draw_scale = (entry.scale * 1.5).clamp(0.5, 4.0);
            let text_units: f32 = entry
                .text
                .chars()
                .map(|ch| if ch == ' ' { 4.0 } else { 6.0 })
                .sum();
            let text_w = text_units * draw_scale;
            let text_h = 7.0 * draw_scale;
            if screen_pos.x + text_w < -32.0
                || screen_pos.x - text_w > vw + 32.0
                || screen_pos.y + text_h < -32.0
                || screen_pos.y - text_h > vh + 32.0
            {
                continue;
            }
            let draw_pos = Vec2::new(screen_pos.x - text_w * 0.5, screen_pos.y - text_h * 0.5);
            let alpha_f = f32::from(rgba[3]) / 255.0;
            let color = match entry.pickup_rarity {
                Some(r @ (-13 | -12)) => {
                    let anim = rarity_color_animated(i32::from(r), self.animation_time);
                    [anim[0], anim[1], anim[2], alpha_f]
                }
                _ => [
                    f32::from(rgba[0]) / 255.0,
                    f32::from(rgba[1]) / 255.0,
                    f32::from(rgba[2]) / 255.0,
                    alpha_f,
                ],
            };
            self.emit_text(camera, draw_pos, &entry.text, draw_scale, color, white_uv);
        }
    }

    /// Emits up to 8 recent non-expired bottom-left Terraria chat & world-event announcements stacked upward.
    pub fn emit_announcements(
        &mut self,
        camera: &Camera2D,
        lines: &[crate::combat_text::ChatLine],
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if lines.is_empty() {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let screen_h = camera.viewport_size.y;
        let text_scale = 1.4;

        for (idx, line) in select_visible_announcements(lines).into_iter().enumerate() {
            let alpha = line.alpha().clamp(0.0, 1.0);
            if alpha <= 0.001 {
                continue;
            }
            let pos = Vec2::new(18.0, (screen_h - 30.0 - idx as f32 * 20.0).max(8.0));
            let color = [
                f32::from(line.color[0]) / 255.0,
                f32::from(line.color[1]) / 255.0,
                f32::from(line.color[2]) / 255.0,
                alpha,
            ];
            self.emit_text(camera, pos, &line.text, text_scale, color, white_uv);
        }
    }

    /// Emits active positive buffs (and Hardmode debuffs stored in `player.buffs`) directly after `emit_debuffs`.
    fn emit_active_buffs(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        atlas_w: f32,
        atlas_h: f32,
        white: [f32; 4],
    ) {
        if player.buffs.is_empty() {
            return;
        }
        let start_index = player.debuffs.iter().filter(|b| b.ticks > 0).count()
            + usize::from(player.food.is_some_and(|f| f.ticks > 0));

        for (drawn, buff) in player.buffs.iter().filter(|b| b.ticks > 0).enumerate() {
            let slot_idx = start_index + drawn;
            let col = slot_idx % 11;
            let row = slot_idx / 11;
            let position = Vec2::new(22.0 + col as f32 * 40.0, 78.0 + row as f32 * 48.0);
            let is_debuff = buff.kind.is_debuff();

            // Subtle Terraria blue/gold frame for positive buffs; crimson frame for debuffs
            let (bg_color, outer_border, inner_border) = if is_debuff {
                (
                    [0.26, 0.07, 0.10, 0.88],
                    [0.92, 0.34, 0.34, 0.92],
                    [0.58, 0.18, 0.22, 0.80],
                )
            } else {
                (
                    [0.09, 0.18, 0.36, 0.88],
                    [0.86, 0.76, 0.36, 0.92],
                    [0.34, 0.64, 0.96, 0.84],
                )
            };

            // Outer frame & subtle fill
            self.emit_screen_quad(camera, position, Vec2::splat(32.0), white, bg_color);
            let b = 1.5;
            self.emit_screen_quad(camera, position, Vec2::new(32.0, b), white, outer_border);
            self.emit_screen_quad(
                camera,
                position + Vec2::new(0.0, 32.0 - b),
                Vec2::new(32.0, b),
                white,
                outer_border,
            );
            self.emit_screen_quad(
                camera,
                position + Vec2::new(0.0, b),
                Vec2::new(b, 32.0 - b * 2.0),
                white,
                outer_border,
            );
            self.emit_screen_quad(
                camera,
                position + Vec2::new(32.0 - b, b),
                Vec2::new(b, 32.0 - b * 2.0),
                white,
                outer_border,
            );
            // Subtle inner accent highlight along top edge
            self.emit_screen_quad(
                camera,
                position + Vec2::new(2.0, 2.0),
                Vec2::new(28.0, 1.0),
                white,
                inner_border,
            );

            // Native Buff_{id} icon if present in atlas, otherwise crisp 2-letter monogram fallback
            let icon_name = format!("Buff_{}", buff.kind.buff_id());
            if let Some(rect) = self.asset_manager.atlas.get(&icon_name).copied() {
                self.emit_screen_quad(
                    camera,
                    position + Vec2::splat(2.0),
                    Vec2::splat(28.0),
                    rect.sub_uv(
                        0,
                        0,
                        rect.width.min(32),
                        rect.height.min(32),
                        atlas_w,
                        atlas_h,
                    ),
                    [1.0; 4],
                );
            } else {
                let monogram: String = buff
                    .kind
                    .name()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .take(2)
                    .map(|c| c.to_ascii_uppercase())
                    .collect();
                let label_color = if is_debuff {
                    [1.0, 0.72, 0.72, 1.0]
                } else {
                    [0.92, 0.96, 1.0, 1.0]
                };
                self.emit_text(
                    camera,
                    position + Vec2::new(8.0, 10.0),
                    &monogram,
                    1.35,
                    label_color,
                    white,
                );
            }

            // Compact duration label directly below icon ("5m", "30s")
            let duration = format_buff_duration(buff.ticks);
            self.emit_text(
                camera,
                position + Vec2::new(2.0, 34.0),
                &duration,
                0.9,
                if is_debuff {
                    [1.0, 0.80, 0.80, 1.0]
                } else {
                    [0.95, 0.96, 1.0, 1.0]
                },
                white,
            );

            // Hover tooltip showing full buff name & remaining duration
            let cursor = player.inventory_cursor - position;
            if cursor.cmpge(Vec2::ZERO).all() && cursor.cmplt(Vec2::splat(32.0)).all() {
                let label = format!("{}: {duration}", buff.kind.name());
                self.emit_screen_quad(
                    camera,
                    position + Vec2::new(0.0, 48.0),
                    Vec2::new(label.len() as f32 * 6.0 + 12.0, 22.0),
                    white,
                    [0.04, 0.06, 0.12, 0.96],
                );
                self.emit_text(
                    camera,
                    position + Vec2::new(6.0, 54.0),
                    &label,
                    1.0,
                    [1.0; 4],
                    white,
                );
            }
        }
    }

    /// Renders the Horizon-T interactive Menu overlay over the live world backdrop.
    #[inline]
    pub fn emit_main_menu(
        &mut self,
        camera: &Camera2D,
        menu: (&str, &[String], usize, &str),
        white_uv: [f32; 4],
        frontend: bool,
    ) {
        self.emit_main_menu_scaled(camera, menu, white_uv, frontend, 1.0);
    }

    /// Renders the Horizon-T interactive Menu overlay with an explicit UI scale factor.
    pub fn emit_main_menu_scaled(
        &mut self,
        camera: &Camera2D,
        menu: (&str, &[String], usize, &str),
        white_uv: [f32; 4],
        frontend: bool,
        ui_scale: f32,
    ) {
        let (title, items, selected_idx, status_msg) = menu;
        let is_main_title = title == APP_TITLE || title == "HORIZON-T" || title == "TERRARIA";
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        if frontend {
            self.emit_menu_landscape(camera);
        }
        // Subtle dark backdrop tint for readability
        self.emit_screen_quad(
            camera,
            Vec2::ZERO,
            Vec2::new(vw, vh),
            white_uv,
            [0.03, 0.05, 0.12, if is_main_title { 0.0 } else { 0.45 }],
        );

        let layout = MenuLayout::new_scaled(camera.viewport_size, items.len(), ui_scale);
        let title_scale =
            (3.6 * layout.scale).min((vw * 0.9) / self.menu_label_width(title, 1.0).max(1.0));
        let title_w = self.menu_label_width(title, title_scale);
        let title_x = (vw - title_w) * 0.5;
        let title_y = layout.title_y;
        let native_logo = if is_main_title {
            self.asset_manager.atlas.get("Logo").copied()
        } else {
            None
        };
        if let Some(logo) = native_logo {
            let width = (vw * 0.32).min(620.0) * layout.scale;
            let height = width * logo.height as f32 / logo.width as f32;
            let logo_bob = (self.animation_time * 1.4).sin() * 4.0;
            self.emit_screen_quad(
                camera,
                Vec2::new(
                    (vw - width) * 0.5,
                    (title_y - height * 0.5).max(10.0) + logo_bob,
                ),
                Vec2::new(width, height),
                [logo.u0, logo.v0, logo.u1, logo.v1],
                [1.0; 4],
            );
        } else {
            self.emit_menu_label(
                camera,
                Vec2::new(title_x, title_y),
                title,
                title_scale,
                [1.0; 4],
                white_uv,
            );
        }
        if is_main_title {
            let ver_scale = (1.4 * layout.scale).clamp(1.0, 2.2);
            let ver_text = format!("Horizon-T {APP_VERSION}");
            self.emit_menu_label(
                camera,
                Vec2::new(10.0, (vh - 10.0 * ver_scale - 10.0).max(0.0)),
                &ver_text,
                ver_scale,
                [1.0; 4],
                white_uv,
            );
        }

        for (idx, label) in items.iter().enumerate() {
            let (origin, size) = layout.row(idx);
            let Vec2 { x: start_x, y } = origin;
            let Vec2 { x: btn_w, y: btn_h } = size;
            let is_sel = idx == selected_idx;
            let is_scroll_hint =
                label == SCROLL_MORE_ABOVE_LABEL || label == SCROLL_MORE_BELOW_LABEL;
            let bg_color = if is_sel {
                [0.18, 0.28, 0.55, 0.92]
            } else if is_scroll_hint {
                [0.07, 0.11, 0.24, 0.72]
            } else {
                [0.09, 0.14, 0.30, 0.82]
            };
            let border_color = if is_sel {
                [0.98, 0.84, 0.25, 1.0]
            } else if is_scroll_hint {
                [0.34, 0.48, 0.70, 0.72]
            } else {
                [0.40, 0.52, 0.78, 0.85]
            };
            // Frontend entries float over the landscape; forms and pause menus retain panels.
            if !is_main_title {
                let border = (2.0 * layout.scale).clamp(1.0, 3.0);
                self.emit_screen_quad(
                    camera,
                    Vec2::new(start_x - border, y - border),
                    Vec2::new(btn_w + border * 2.0, btn_h + border * 2.0),
                    white_uv,
                    border_color,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(start_x, y),
                    Vec2::new(btn_w, btn_h),
                    white_uv,
                    bg_color,
                );
            }

            let display = if is_sel && !is_main_title {
                format!("> {label} <")
            } else {
                label.clone()
            };
            let desired_scale = if is_main_title { 3.2 } else { 2.2 } * layout.scale;
            let text_scale =
                desired_scale.min((btn_w * 0.94) / self.menu_label_width(&display, 1.0).max(1.0));
            let text_w = self.menu_label_width(&display, text_scale);
            let text_x = start_x + (btn_w - text_w) * 0.5;
            let text_y = y + (btn_h - 7.0 * text_scale) * 0.5;
            let text_color = if is_sel {
                [1.0, 0.92, 0.30, 1.0]
            } else if is_scroll_hint {
                [0.72, 0.84, 1.0, 0.95]
            } else {
                [0.92, 0.95, 1.0, 1.0]
            };
            self.emit_menu_label(
                camera,
                Vec2::new(text_x, text_y),
                &display,
                text_scale,
                text_color,
                white_uv,
            );
        }

        if !status_msg.is_empty() {
            let st_scale = (1.6 * layout.scale)
                .min((vw * 0.9) / self.menu_label_width(status_msg, 1.0).max(1.0));
            let st_w = self.menu_label_width(status_msg, st_scale);
            self.emit_menu_label(
                camera,
                Vec2::new((vw - st_w) * 0.5, layout.status_y),
                status_msg,
                st_scale,
                [0.85, 0.90, 1.0, 0.95],
                white_uv,
            );
        }
    }

    fn emit_menu_landscape(&mut self, camera: &Camera2D) {
        let white_rect = self.asset_manager.atlas.white_rect();
        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        self.emit_landscape(
            camera,
            self.animation_time * 24.0,
            true,
            [1.0; 4],
            27000.0,
            false,
            SkyBiome::Forest,
            0.0,
            0.0,
            1.0,
            &WeatherVisualState::default(),
            atlas_w,
            atlas_h,
            white_rect,
        );
    }

    fn emit_scene(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        camera: &Camera2D,
        player: &PlayerState,
        interpolated_player_pos: WorldPos,
        options: &WorldRenderOptions<'_>,
    ) -> (SkyAtmosphereState, usize, bool) {
        let white_rect = self.asset_manager.atlas.white_rect();
        if let (Some(map), Some(view)) = (options.minimap, options.map_view) {
            self.emit_fullscreen_map(
                world,
                camera,
                player,
                map,
                view,
                options.map_pins,
                white_rect,
            );
            if let Some(toast) = options.achievement_toast {
                let white_uv = [white_rect.u0, white_rect.v0, white_rect.u1, white_rect.v1];
                self.emit_achievement_toast(camera, toast, options.ui_scale, white_uv);
            }
            return (SkyAtmosphereState::default(), 0, true);
        }
        self.terrain_loads_left = 12;

        let (min_tx, min_ty, max_tx, max_ty) =
            camera.visible_tile_bounds(world.width_tiles as i32, world.height_tiles as i32, 2);

        let min_cx = min_tx.div_euclid(32);
        let max_cx = max_tx.div_euclid(32);
        let min_cy = min_ty.div_euclid(32);
        let max_cy = max_ty.div_euclid(32);

        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;

        let atmosphere = self.scan_sky_atmosphere(world, camera, options.surface_layer);

        let cam_ty = camera.position.y() / TILE_SIZE;
        let sky_vis = ((options.surface_layer + 24.0 - cam_ty) / 36.0).clamp(0.0, 1.0);
        let is_blood_moon = options.weather_visuals.is_blood_moon
            || options.entities.is_some_and(|e| e.blood_moon)
            || (options.ambient_tint[0] > options.ambient_tint[1] * 1.4
                && options.ambient_tint[0] > 0.6);

        if options.forest_background {
            self.emit_landscape(
                camera,
                if options.parallax_enabled {
                    camera.position.x()
                } else {
                    0.0
                },
                options.is_daytime,
                options.ambient_tint,
                options.time_of_day,
                is_blood_moon,
                atmosphere.biome,
                atmosphere.graveyard_strength,
                atmosphere.lightning_flash,
                sky_vis,
                &options.weather_visuals,
                atlas_w,
                atlas_h,
                white_rect,
            );
        } else {
            self.emit_sky_gradient(
                camera,
                options.is_daytime,
                options.time_of_day,
                options.ambient_tint,
                atmosphere.biome,
                is_blood_moon,
                options.weather_visuals.is_eclipse,
                atmosphere.graveyard_strength,
                atmosphere.lightning_flash,
                sky_vis,
                atlas_w,
                atlas_h,
                white_rect,
            );
            self.emit_celestial_sky(
                camera,
                options.is_daytime,
                options.time_of_day,
                is_blood_moon,
                &options.weather_visuals,
                sky_vis,
                atlas_w,
                atlas_h,
                white_rect,
            );
            if options.parallax_enabled && sky_vis > 0.01 {
                self.emit_biome_parallax_layers(
                    camera,
                    camera.position.x(),
                    options.is_daytime,
                    options.ambient_tint,
                    is_blood_moon,
                    atmosphere.biome,
                    &options.weather_visuals,
                    sky_vis,
                    atlas_w,
                    atlas_h,
                    white_rect,
                );
            }
        }

        // A cave without a placed wall still has an underground backdrop.
        self.emit_underground_backdrop(
            world,
            min_tx,
            min_ty,
            max_tx,
            max_ty,
            options.surface_layer,
            atlas_w,
            atlas_h,
            white_rect,
        );

        // Sub-pass A: Background Walls
        for cy in min_cy..=max_cy {
            for cx in min_cx..=max_cx {
                if let Some(chunk_lock) = world.get_chunk(ChunkPos::new(cx, cy)) {
                    let chunk = chunk_lock.read();
                    let chunk_min_x = (cx * 32).max(min_tx);
                    let chunk_max_x = ((cx + 1) * 32 - 1).min(max_tx);
                    let chunk_min_y = (cy * 32).max(min_ty);
                    let chunk_max_y = ((cy + 1) * 32 - 1).min(max_ty);

                    for ty in chunk_min_y..=chunk_max_y {
                        let ly = ty.rem_euclid(32) as usize;
                        for tx in chunk_min_x..=chunk_max_x {
                            let lx = tx.rem_euclid(32) as usize;
                            let tile = chunk.get_tile(lx, ly);
                            if tile.wall_id > 0 {
                                self.emit_wall(
                                    TilePos::new(tx, ty),
                                    tile,
                                    options.light_map,
                                    options.echo_sight,
                                    atlas_w,
                                    atlas_h,
                                    white_rect,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Sub-pass B: Solid Foreground Tiles & Slopes
        for cy in min_cy..=max_cy {
            for cx in min_cx..=max_cx {
                if let Some(chunk_lock) = world.get_chunk(ChunkPos::new(cx, cy)) {
                    let chunk = chunk_lock.read();
                    let chunk_min_x = (cx * 32).max(min_tx);
                    let chunk_max_x = ((cx + 1) * 32 - 1).min(max_tx);
                    let chunk_min_y = (cy * 32).max(min_ty);
                    let chunk_max_y = ((cy + 1) * 32 - 1).min(max_ty);

                    for ty in chunk_min_y..=chunk_max_y {
                        let ly = ty.rem_euclid(32) as usize;
                        for tx in chunk_min_x..=chunk_max_x {
                            let lx = tx.rem_euclid(32) as usize;
                            let tile = chunk.get_tile(lx, ly);
                            if tile.is_active() {
                                self.emit_tile(
                                    world,
                                    TilePos::new(tx, ty),
                                    tile,
                                    registry,
                                    options.light_map,
                                    options.echo_sight,
                                    atlas_w,
                                    atlas_h,
                                    white_rect,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Sub-pass C: Dropped Items, NPCs, Projectiles & Physics Gore Debris
        if let Some(entities) = options.entities {
            self.emit_dropped_items(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_npcs(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_tentacle_spikes(entities, options.light_map);
            self.emit_projectiles(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_gores(
                &entities.gores,
                atlas_w,
                atlas_h,
                white_rect,
                options.light_map,
            );
        }

        // Sub-pass D: Progressive Mining Crack Overlay, Target Cursor & Smart Cursor
        if let Some((mining_pos, progress)) = options.active_mining_tile {
            self.emit_mining_crack_overlay(mining_pos, progress, atlas_w, atlas_h, white_rect);
        }
        if let Some((target_pos, in_reach, damage_pct)) = options.cursor_highlight {
            self.emit_cursor_highlight(
                target_pos, in_reach, damage_pct, atlas_w, atlas_h, white_rect,
            );
        }
        if let Some(smart_pos) = options.smart_cursor_target {
            self.emit_smart_cursor_highlight(smart_pos, atlas_w, atlas_h, white_rect);
        }

        // Sub-pass E: Player Character Composite Model & Held Item
        if player.hp > 0 {
            self.emit_player(
                player,
                world,
                interpolated_player_pos,
                white_rect,
                options.light_map,
            );
        }
        if let Some(peers) = options.remote_players {
            let white_uv = [white_rect.u0, white_rect.v0, white_rect.u1, white_rect.v1];
            for peer in peers.values().filter(|peer| peer.hp > 0) {
                let center = camera.world_to_screen(WorldPos(peer.center()));
                if center.cmplt(-Vec2::splat(40.0)).any()
                    || center.cmpgt(camera.viewport_size + Vec2::splat(40.0)).any()
                {
                    continue;
                }
                self.emit_player(
                    peer,
                    world,
                    peer.body.position,
                    white_rect,
                    options.light_map,
                );
                let name: String = peer
                    .name
                    .chars()
                    .filter(|ch| !ch.is_control())
                    .take(24)
                    .collect();
                let head = camera.world_to_screen(WorldPos(Vec2::new(
                    peer.center().x,
                    peer.body.position.y() - 14.0,
                )));
                let pos = head - Vec2::new(name.chars().count() as f32 * 3.6, 10.0);
                self.emit_text(camera, pos, &name, 1.2, [0.74, 0.93, 1.0, 1.0], white_uv);
            }
        }

        // Sub-pass F: Liquids (Water, Lava, Honey, Shimmer) rendered after NPCs & Player for proper submersion
        for cy in min_cy..=max_cy {
            for cx in min_cx..=max_cx {
                if let Some(chunk_lock) = world.get_chunk(ChunkPos::new(cx, cy)) {
                    let chunk = chunk_lock.read();
                    let chunk_min_x = (cx * 32).max(min_tx);
                    let chunk_max_x = ((cx + 1) * 32 - 1).min(max_tx);
                    let chunk_min_y = (cy * 32).max(min_ty);
                    let chunk_max_y = ((cy + 1) * 32 - 1).min(max_ty);

                    for ty in chunk_min_y..=chunk_max_y {
                        let ly = ty.rem_euclid(32) as usize;
                        for tx in chunk_min_x..=chunk_max_x {
                            let lx = tx.rem_euclid(32) as usize;
                            let tile = chunk.get_tile(lx, ly);
                            if tile.liquid_amount > 0 {
                                self.emit_liquid(
                                    world,
                                    TilePos::new(tx, ty),
                                    tile,
                                    options.light_map,
                                    options.ambient_tint,
                                    is_blood_moon,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Animated Waterfalls flowing off solid/half-block edges adjacent to liquids
        let white_uv_wf = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        self.emit_waterfalls(
            world,
            min_tx,
            min_ty,
            max_tx,
            max_ty,
            options.light_map,
            is_blood_moon,
            white_uv_wf,
        );

        if let Some((float, ready)) = options.fishing_line.filter(|_| player.hp > 0) {
            let line_start = interpolated_player_pos.0 + player.body.size * Vec2::new(0.5, 0.35);
            let line_end = float.0;
            let normal = (line_end - line_start).perp().normalize_or_zero() * 0.65;
            let uv = [white_rect.u0, white_rect.v0];
            let tint = [0.91, 0.95, 0.98, 0.9];
            self.emit_triangle(
                line_start - normal,
                line_end - normal,
                line_end + normal,
                uv,
                uv,
                uv,
                tint,
            );
            self.emit_triangle(
                line_end + normal,
                line_start + normal,
                line_start - normal,
                uv,
                uv,
                uv,
                tint,
            );
            let marker = if ready {
                [1.0, 0.69, 0.12, 1.0]
            } else {
                [0.14, 0.78, 0.77, 1.0]
            };
            let white_uv = [uv[0], uv[1], white_rect.u1, white_rect.v1];
            self.emit_quad(
                line_end - Vec2::new(4.0, 4.0),
                Vec2::new(8.0, 5.0),
                white_uv,
                marker,
            );
            if ready && options.show_hud {
                let label = "Click to reel in";
                let scale = 1.4;
                let point = camera.world_to_screen(float)
                    - Vec2::new(label.len() as f32 * scale * 3.0, 24.0);
                self.emit_text(camera, point, label, scale, marker, white_uv);
            }
        }

        if let Some(particles) = options.particles {
            self.emit_particles(
                camera,
                particles,
                options.light_map,
                atlas_w,
                atlas_h,
                white_rect,
            );
        }

        let world_vertex_end = self.cpu_vertices.len();
        self.emit_graveyard_vfx(
            camera,
            world_vertex_end,
            atmosphere.graveyard_strength,
            atmosphere.lightning_flash,
            atlas_w,
            atlas_h,
            white_rect,
        );

        if options.menu_view.is_none() {
            let blood_moon_active = is_blood_moon && !options.is_daytime;
            if blood_moon_active {
                self.emit_blood_moon_vfx(camera, 1.0, white_rect, atlas_w, atlas_h);
            }
            if let Some(entities) = options.entities {
                if entities
                    .npcs
                    .iter()
                    .any(|npc| npc.active && npc.npc_type.0 == 668)
                {
                    self.emit_deerclops_blizzard_vfx(camera, 0.85, white_rect, atlas_w, atlas_h);
                }
            }
            if options.slime_rain {
                self.emit_slime_rain_vfx(camera, atlas_w, atlas_h, white_rect);
            }
            self.emit_weather_visuals(
                camera,
                &options.weather_visuals,
                options.is_daytime,
                is_blood_moon,
                sky_vis,
                atlas_w,
                atlas_h,
                white_rect,
            );
        }

        let world_index_end = self.cpu_indices.len();
        self.emit_hud_and_overlays(camera, player, options, atlas_w, atlas_h, white_rect);
        if let Some(map) = options
            .minimap
            .filter(|_| options.show_hud && options.menu_view.is_none())
        {
            self.emit_minimap(world, camera, player, map, white_rect);
        }
        (atmosphere, world_index_end, false)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_fullscreen_map(
        &mut self,
        world: &WorldMap,
        camera: &Camera2D,
        player: &PlayerState,
        map: &Minimap,
        view: &MapView,
        map_pins: Option<&crate::terraria_ui::MapOverlayPins>,
        white_rect: AtlasRect,
    ) {
        let viewport = camera.viewport_size;
        let white = [white_rect.u0, white_rect.v0, white_rect.u1, white_rect.v1];
        let fog = [0.018, 0.030, 0.049, 1.0];
        self.emit_screen_quad(camera, Vec2::ZERO, viewport, white, fog);

        let (width, height) = map.dimensions();
        let bounds = Vec2::new(width as f32, height as f32);
        let min = view
            .tile_at(Vec2::ZERO, viewport)
            .floor()
            .clamp(Vec2::ZERO, bounds)
            .as_ivec2();
        let max = view
            .tile_at(viewport, viewport)
            .ceil()
            .clamp(Vec2::ZERO, bounds)
            .as_ivec2();
        let scale = view.tile_scale(viewport);
        let origin = view.pixel_at(Vec2::ZERO, viewport);
        for y in min.y..max.y {
            let mut color = None;
            let mut start = min.x;
            for x in min.x..=max.x {
                let next = (x < max.x)
                    .then(|| map_tile_color(world, map, x, y))
                    .flatten();
                if next == color {
                    continue;
                }
                if let Some(fill) = color {
                    let a = (origin + Vec2::new(start as f32, y as f32) * scale).round();
                    let b = (origin + Vec2::new(x as f32, y as f32 + 1.0) * scale).round();
                    self.emit_screen_quad(camera, a, b - a, white, fill);
                }
                start = x;
                color = next;
            }
        }

        let player_tile = player.center() / TILE_SIZE;
        let marker = view.pixel_at(player_tile, viewport).round();
        if marker.cmpge(Vec2::ZERO).all() && marker.cmplt(viewport).all() {
            self.emit_screen_quad(
                camera,
                marker - Vec2::splat(6.0),
                Vec2::splat(12.0),
                white,
                fog,
            );
            self.emit_screen_quad(
                camera,
                marker - Vec2::splat(4.0),
                Vec2::splat(8.0),
                white,
                [1.0, 0.72, 0.29, 1.0],
            );
        }

        if let Some(pins) = map_pins {
            self.emit_fullscreen_map_pins(camera, view, pins, white);
        }

        let bar = [0.04, 0.074, 0.115, 1.0];
        let title = [0.89, 0.96, 1.0, 1.0];
        let help = [0.62, 0.75, 0.83, 1.0];
        let footer_y = (viewport.y - 34.0).max(35.0);
        self.emit_screen_quad(camera, Vec2::ZERO, Vec2::new(viewport.x, 36.0), white, bar);
        self.emit_screen_quad(
            camera,
            Vec2::new(0.0, footer_y),
            Vec2::new(viewport.x, 34.0),
            white,
            bar,
        );
        self.emit_text(
            camera,
            Vec2::new(16.0, 12.0),
            "WORLD MAP",
            2.0,
            title,
            white,
        );
        self.emit_text(
            camera,
            Vec2::new(16.0, footer_y + 10.0),
            "DRAG OR ARROWS TO PAN   WHEEL TO ZOOM   HOME TO CENTER   N / ESC TO CLOSE",
            ((viewport.x - 32.0) / 450.0).clamp(0.65, 1.6),
            help,
            white,
        );
    }

    fn emit_minimap(
        &mut self,
        world: &WorldMap,
        camera: &Camera2D,
        player: &PlayerState,
        map: &Minimap,
        white_rect: AtlasRect,
    ) {
        if !map.visible || camera.viewport_size.x < 600.0 || camera.viewport_size.y < 400.0 {
            return;
        }
        let (left, top) = terraria_core::minimap::Minimap::frame_origin(camera.viewport_size.x);
        let white = [white_rect.u0, white_rect.v0, white_rect.u1, white_rect.v1];
        self.emit_screen_quad(
            camera,
            Vec2::new(left, top),
            Vec2::splat(250.0),
            white,
            [0.0, 0.0, 0.0, 1.0],
        );
        if let Some(rect) = self
            .asset_manager
            .atlas
            .get("UI/Minimap/Golden/MinimapFrame")
            .copied()
        {
            self.emit_screen_quad(
                camera,
                Vec2::new(left, top),
                Vec2::splat(250.0),
                [rect.u0, rect.v0, rect.u1, rect.v1],
                [1.0; 4],
            );
        }
        let origin = Vec2::new(left + 8.0, top + 8.0);
        let size = Vec2::new(234.0, 220.0);
        self.emit_screen_quad(camera, origin, size, white, [0.0, 0.0, 0.0, 1.0]);
        let pixel = f32::from(map.zoom);
        let cols = (size.x / pixel) as i32;
        let rows = (size.y / pixel) as i32;
        let center = WorldPos::new(player.center().x, player.center().y).to_tile_pos();
        let black = [0.0, 0.0, 0.0, 1.0];
        for row in 0..rows {
            let mut last = black;
            let mut start = 0;
            for col in 0..=cols {
                let x = center.x + col - cols / 2;
                let y = center.y + row - rows / 2;
                let color = if col < cols {
                    map_tile_color(world, map, x, y).unwrap_or(black)
                } else {
                    black
                };
                if color != last || col == cols {
                    if last != black {
                        self.emit_screen_quad(
                            camera,
                            origin + Vec2::new(start as f32 * pixel, row as f32 * pixel),
                            Vec2::new((col - start) as f32 * pixel, pixel),
                            white,
                            last,
                        );
                    }
                    start = col;
                    last = color;
                }
            }
        }
        self.emit_screen_quad(
            camera,
            origin + Vec2::new((cols / 2) as f32 * pixel, (rows / 2) as f32 * pixel),
            Vec2::splat(3.0),
            white,
            [1.0, 0.9, 0.3, 1.0],
        );
        for (name, x) in [
            ("MinimapButton_Reset", 75.0),
            ("MinimapButton_ZoomOut", 108.0),
            ("MinimapButton_ZoomIn", 141.0),
        ] {
            if let Some(rect) = self
                .asset_manager
                .atlas
                .get(&format!("UI/Minimap/Golden/{name}"))
                .copied()
            {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(left + x, top + 228.0),
                    Vec2::splat(22.0),
                    [rect.u0, rect.v0, rect.u1, rect.v1],
                    [1.0; 4],
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_celestial_sky(
        &mut self,
        camera: &Camera2D,
        is_daytime: bool,
        time_of_day: f32,
        is_blood_moon: bool,
        weather: &WeatherVisualState,
        sky_vis: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if sky_vis <= 0.01 {
            return;
        }
        let width = camera.viewport_size.x;
        let height = camera.viewport_size.y;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        if is_daytime {
            let t = (time_of_day / 54000.0).clamp(0.0, 1.0);
            let sun_x = width * (0.08 + 0.84 * t);
            let sun_y = height * (0.48 - 0.36 * (4.0 * t * (1.0 - t)));

            if weather.is_eclipse {
                // Daytime Solar Eclipse: fiery corona rings around an occluded obsidian disc
                let pulse = 0.88 + 0.12 * (self.animation_time * 3.5).sin();
                let eclipse_layers: &[(f32, [f32; 4])] = &[
                    (78.0, [1.0, 0.42, 0.08, 0.22 * pulse * sky_vis]),
                    (58.0, [1.0, 0.62, 0.16, 0.48 * pulse * sky_vis]),
                    (46.0, [1.0, 0.82, 0.34, 0.88 * sky_vis]),
                    (36.0, [0.05, 0.04, 0.07, 0.98 * sky_vis]),
                    (28.0, [0.02, 0.02, 0.03, sky_vis]),
                ];
                for &(dim, col) in eclipse_layers {
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(sun_x - dim * 0.5, sun_y - dim * 0.5),
                        Vec2::splat(dim),
                        white_uv,
                        col,
                    );
                }
            } else if let Some(rect) = self
                .asset_manager
                .atlas
                .get("Sun")
                .or_else(|| self.asset_manager.atlas.get("Sun2"))
                .or_else(|| self.asset_manager.atlas.get("Sun3"))
                .copied()
            {
                let size = Vec2::new(rect.width as f32, rect.height as f32);
                self.emit_screen_quad(
                    camera,
                    Vec2::new(sun_x - size.x * 0.5, sun_y - size.y * 0.5),
                    size,
                    [rect.u0, rect.v0, rect.u1, rect.v1],
                    [1.0, 1.0, 1.0, sky_vis],
                );
            } else {
                // Layered Terraria-style golden Sun with soft outer glow and bright core
                let layers: &[(f32, [f32; 4])] = &[
                    (72.0, [1.0, 0.88, 0.36, 0.16 * sky_vis]),
                    (52.0, [1.0, 0.91, 0.42, 0.34 * sky_vis]),
                    (36.0, [1.0, 0.93, 0.44, 0.94 * sky_vis]),
                    (26.0, [1.0, 0.97, 0.70, 0.98 * sky_vis]),
                    (16.0, [1.0, 1.0, 0.90, sky_vis]),
                ];
                for &(dim, col) in layers {
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(sun_x - dim * 0.5, sun_y - dim * 0.5),
                        Vec2::splat(dim),
                        white_uv,
                        col,
                    );
                }
            }
        } else {
            // Nighttime: 45 deterministic twinkling stars across the upper sky
            for i in 0u32..45 {
                let h1 = i.wrapping_mul(2_654_435_761) ^ 0x9E37_79B9;
                let h2 = h1.wrapping_mul(2_246_822_519) ^ (h1 >> 13);
                let h3 = h2.wrapping_mul(3_266_489_917) ^ (h2 >> 16);
                let sx = ((h1 & 0xFFFF) as f32 / 65535.0) * width;
                let sy = ((h2 & 0xFFFF) as f32 / 65535.0) * (height * 0.55);
                let speed = 1.2 + ((h3 & 0xFF) as f32 / 255.0) * 2.4;
                let phase = ((h3 >> 8) & 0xFF) as f32 * 0.025;
                let twinkle =
                    0.35 + 0.65 * (0.5 + 0.5 * (self.animation_time * speed + phase).sin());
                let alpha = (twinkle * 0.88 * sky_vis).clamp(0.0, 1.0);
                let star_size = if i % 5 == 0 { 3.0 } else { 2.0 };
                let color = match i % 4 {
                    0 => [0.95, 0.97, 1.0, alpha],
                    1 => [0.80, 0.88, 1.0, alpha],
                    2 => [1.0, 0.95, 0.82, alpha],
                    _ => [0.90, 0.94, 1.0, alpha],
                };
                self.emit_screen_quad(
                    camera,
                    Vec2::new(sx, sy),
                    Vec2::splat(star_size),
                    white_uv,
                    color,
                );
                if i % 5 == 0 {
                    let glint_alpha = alpha * 0.45;
                    let glint_col = [color[0], color[1], color[2], glint_alpha];
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(sx - 2.0, sy + 1.0),
                        Vec2::new(7.0, 1.0),
                        white_uv,
                        glint_col,
                    );
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(sx + 1.0, sy - 2.0),
                        Vec2::new(1.0, 7.0),
                        white_uv,
                        glint_col,
                    );
                }
            }

            // 8-Phase Moon arc across the night sky
            let t = (time_of_day / 32400.0).clamp(0.0, 1.0);
            let moon_x = width * (0.08 + 0.84 * t);
            let moon_y = height * (0.48 - 0.36 * (4.0 * t * (1.0 - t)));
            let moon_phase = weather.moon_phase % 8;
            let illum = moon_phase_illumination(moon_phase);
            let moon_tint = if is_blood_moon {
                [0.95, 0.25, 0.25, 0.96 * sky_vis]
            } else {
                [0.92, 0.94, 1.0, (0.55 + 0.42 * illum) * sky_vis]
            };

            let phase_key = format!("Moon_{moon_phase}");
            let exact_phase_rect = if moon_phase != 0 {
                self.asset_manager.atlas.get(&phase_key).copied()
            } else {
                None
            };
            let moon_rect =
                exact_phase_rect.or_else(|| self.asset_manager.atlas.get("Moon_0").copied());

            if let Some(rect) = moon_rect {
                let is_8_frame_sheet = rect.height >= 320;
                let (frame_y, frame_h, needs_phase_mask) = if is_8_frame_sheet {
                    let fh = (rect.height / 8).max(1);
                    (u32::from(moon_phase) * fh, fh, false)
                } else {
                    (
                        0,
                        rect.height.min(50),
                        exact_phase_rect.is_none() && moon_phase != 0,
                    )
                };
                let frame_w = rect.width.min(50);
                let uv = rect.sub_uv(0, frame_y as i32, frame_w, frame_h, atlas_w, atlas_h);
                let size = Vec2::new(frame_w as f32, frame_h as f32);
                self.emit_screen_quad(
                    camera,
                    Vec2::new(moon_x - size.x * 0.5, moon_y - size.y * 0.5),
                    size,
                    uv,
                    moon_tint,
                );
                if needs_phase_mask {
                    self.emit_moon_phase_shadow_mask(
                        camera,
                        Vec2::new(moon_x, moon_y),
                        size.x.min(size.y),
                        moon_phase,
                        is_blood_moon,
                        sky_vis,
                        white_uv,
                    );
                }
            } else {
                let halo_col = if is_blood_moon {
                    [0.88, 0.16, 0.18, (0.14 + 0.12 * illum) * sky_vis]
                } else {
                    [0.72, 0.80, 0.98, (0.10 + 0.14 * illum) * sky_vis]
                };
                self.emit_screen_quad(
                    camera,
                    Vec2::new(moon_x - 28.0, moon_y - 28.0),
                    Vec2::splat(56.0),
                    white_uv,
                    halo_col,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(moon_x - 18.0, moon_y - 18.0),
                    Vec2::splat(36.0),
                    white_uv,
                    moon_tint,
                );
                let inner_col = if is_blood_moon {
                    [1.0, 0.38, 0.34, 0.95 * sky_vis]
                } else {
                    [0.98, 0.99, 1.0, 0.96 * sky_vis]
                };
                self.emit_screen_quad(
                    camera,
                    Vec2::new(moon_x - 13.0, moon_y - 13.0),
                    Vec2::splat(26.0),
                    white_uv,
                    inner_col,
                );
                let crater_col = if is_blood_moon {
                    [0.65, 0.12, 0.14, 0.55 * sky_vis]
                } else {
                    [0.74, 0.78, 0.86, 0.55 * sky_vis]
                };
                self.emit_screen_quad(
                    camera,
                    Vec2::new(moon_x - 7.0, moon_y - 5.0),
                    Vec2::splat(6.0),
                    white_uv,
                    crater_col,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(moon_x + 3.0, moon_y + 4.0),
                    Vec2::splat(5.0),
                    white_uv,
                    crater_col,
                );
                if moon_phase != 0 {
                    self.emit_moon_phase_shadow_mask(
                        camera,
                        Vec2::new(moon_x, moon_y),
                        36.0,
                        moon_phase,
                        is_blood_moon,
                        sky_vis,
                        white_uv,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_moon_phase_shadow_mask(
        &mut self,
        camera: &Camera2D,
        center: Vec2,
        diameter: f32,
        moon_phase: u8,
        is_blood_moon: bool,
        sky_vis: f32,
        white_uv: [f32; 4],
    ) {
        let phase = moon_phase % 8;
        if phase == 0 {
            return;
        }
        let shadow_col = if is_blood_moon {
            [0.24, 0.04, 0.06, 0.84 * sky_vis]
        } else {
            [0.04, 0.06, 0.14, 0.86 * sky_vis]
        };
        let half = diameter * 0.5;
        let (x_off, shadow_w) = match phase {
            1 => (half * 0.45, diameter * 0.28), // Waning Gibbous (right shadow)
            2 => (0.0, half),                    // Third Quarter (right half shadowed)
            3 => (-half * 0.40, diameter * 0.72), // Waning Crescent
            4 => (-half, diameter),              // New Moon (full shadow)
            5 => (-half, diameter * 0.72),       // Waxing Crescent (left shadowed)
            6 => (-half, half),                  // First Quarter (left half shadowed)
            _ => (-half, diameter * 0.28),       // Waxing Gibbous (thin left shadow)
        };
        self.emit_screen_quad(
            camera,
            Vec2::new(center.x + x_off, center.y - half),
            Vec2::new(shadow_w, diameter),
            white_uv,
            shadow_col,
        );
    }

    /// Emits a seamless 3-stop per-vertex vertical sky gradient (`zenith -> mid-sky -> horizon haze`)
    /// across the entire viewport using two joined smooth-colored quads sharing exact midpoint colors,
    /// eliminating any abrupt mid-sky horizontal seam in both standalone and retail-asset modes.
    #[allow(clippy::too_many_arguments)]
    fn emit_sky_gradient(
        &mut self,
        camera: &Camera2D,
        is_daytime: bool,
        time_of_day: f32,
        ambient_tint: [f32; 4],
        biome: SkyBiome,
        is_blood_moon: bool,
        is_eclipse: bool,
        graveyard_strength: f32,
        lightning_flash: f32,
        sky_vis: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let vis = if matches!(biome, SkyBiome::Aether | SkyBiome::Mushroom) {
            sky_vis.max(0.45)
        } else {
            sky_vis
        }
        .clamp(0.0, 1.0);
        if vis <= 0.01 {
            return;
        }
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        let mid_y = vh * 0.55;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

        let (zenith_rgb, mid_rgb, horizon_rgb) = compute_sky_gradient_stops(
            is_daytime,
            time_of_day,
            ambient_tint,
            biome,
            is_blood_moon,
            is_eclipse,
            graveyard_strength,
            lightning_flash,
        );
        let zenith = [zenith_rgb[0], zenith_rgb[1], zenith_rgb[2], vis];
        let mid = [mid_rgb[0], mid_rgb[1], mid_rgb[2], vis];
        let horizon = [horizon_rgb[0], horizon_rgb[1], horizon_rgb[2], vis];

        self.emit_screen_quad_smooth(
            camera,
            Vec2::ZERO,
            Vec2::new(vw, mid_y),
            white_uv,
            [zenith, zenith, mid, mid],
        );
        self.emit_screen_quad_smooth(
            camera,
            Vec2::new(0.0, mid_y),
            Vec2::new(vw, vh - mid_y),
            white_uv,
            [mid, mid, horizon, horizon],
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_landscape(
        &mut self,
        camera: &Camera2D,
        parallax_x: f32,
        is_daytime: bool,
        ambient_tint: [f32; 4],
        time_of_day: f32,
        is_blood_moon: bool,
        biome: SkyBiome,
        graveyard_strength: f32,
        lightning_flash: f32,
        sky_vis: f32,
        weather: &WeatherVisualState,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        let (twilight_warmth, _horizon_glow) = twilight_blend_factors(is_daytime, time_of_day);
        let (biome_sky_mul, _biome_horizon) = biome_sky_palette(biome, is_daytime);
        let base_tint = if weather.is_eclipse && is_daytime {
            [0.34, 0.24, 0.18]
        } else if is_daytime {
            let tw = twilight_warmth * 0.42;
            [
                (1.0 * (1.0 - tw) + 1.08 * tw) * biome_sky_mul[0],
                (1.0 * (1.0 - tw) + 0.72 * tw) * biome_sky_mul[1],
                (1.0 * (1.0 - tw) + 0.68 * tw) * biome_sky_mul[2],
            ]
        } else if is_blood_moon {
            [0.55, 0.18, 0.20]
        } else {
            let tw = twilight_warmth * 0.35;
            [
                (0.22 * (1.0 - tw) + 0.48 * tw) * biome_sky_mul[0],
                (0.25 * (1.0 - tw) + 0.30 * tw) * biome_sky_mul[1],
                (0.38 * (1.0 - tw) + 0.42 * tw) * biome_sky_mul[2],
            ]
        };
        let sky_tint = [
            (base_tint[0] * ambient_tint[0]).clamp(0.0, 1.0),
            (base_tint[1] * ambient_tint[1]).clamp(0.0, 1.0),
            (base_tint[2] * ambient_tint[2]).clamp(0.0, 1.0),
            sky_vis.clamp(0.0, 1.0),
        ];

        // 1. Seamless full-viewport per-vertex vertical sky gradient (zenith -> mid-sky -> horizon).
        self.emit_sky_gradient(
            camera,
            is_daytime,
            time_of_day,
            ambient_tint,
            biome,
            is_blood_moon,
            weather.is_eclipse,
            graveyard_strength,
            lightning_flash,
            sky_vis,
            atlas_w,
            atlas_h,
            white_rect,
        );
        // 2. Sun / Solar Eclipse / Moon & twinkling stars layered cleanly in the sky.
        self.emit_celestial_sky(
            camera,
            is_daytime,
            time_of_day,
            is_blood_moon,
            weather,
            sky_vis,
            atlas_w,
            atlas_h,
            white_rect,
        );
        if sky_vis <= 0.01 {
            return;
        }
        // 3. Optional non-sky custom biome parallax sheet.
        // Never draw `Background_0` here: it is an opaque full-sky backdrop whose dark top edge
        // would create a crisp horizontal seam across the middle of the sky behind the mountains.
        if let Some(bg_id) = weather
            .biome_bg_id
            .filter(|&id| !matches!(id, 0 | 7 | 328 | 329))
        {
            let key = format!("Background_{bg_id}");
            if let Some(rect) = self
                .asset_manager
                .get_background_atlas_rect(bg_id)
                .or_else(|| self.asset_manager.atlas.get(&key))
                .copied()
            {
                let layer_h = vh * 0.72;
                let layer_w = (layer_h * rect.width as f32 / rect.height.max(1) as f32).max(64.0);
                let mut x = -(parallax_x * 0.15).rem_euclid(layer_w);
                while x < vw {
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(x, vh * 0.28),
                        Vec2::new(layer_w, layer_h),
                        [rect.u0, rect.v0, rect.u1, rect.v1],
                        sky_tint,
                    );
                    x += layer_w;
                }
            }
        }
        for (name, top, height, factor) in [
            ("Background_7", 0.25, 0.75, 0.15),
            ("Background_329", 0.40, 0.60, 0.22),
            ("Background_328", 0.50, 0.70, 0.30),
        ] {
            let Some(rect) = self.asset_manager.atlas.get(name).copied() else {
                continue;
            };
            let layer_h = vh * height;
            let layer_w = layer_h * rect.width as f32 / rect.height as f32;
            let mut x = -(parallax_x * factor).rem_euclid(layer_w);
            while x < vw {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(x, vh * top),
                    Vec2::new(layer_w, layer_h),
                    [rect.u0, rect.v0, rect.u1, rect.v1],
                    sky_tint,
                );
                x += layer_w;
            }
        }
        let cloud_tint = if is_daytime && twilight_warmth > 0.01 && !is_blood_moon {
            let tw = twilight_warmth * 0.55;
            [
                (sky_tint[0] * (1.0 - tw) + 1.0 * tw).clamp(0.0, 1.0),
                (sky_tint[1] * (1.0 - tw) + 0.66 * tw).clamp(0.0, 1.0),
                (sky_tint[2] * (1.0 - tw) + 0.62 * tw).clamp(0.0, 1.0),
                sky_vis.clamp(0.0, 1.0),
            ]
        } else {
            sky_tint
        };
        let wind_mul = 1.0 + weather.wind_speed.clamp(-1.0, 1.0) * 1.6;
        for (name, x_frac, y_frac, speed) in [
            ("Cloud_0", 0.04_f32, 0.06_f32, 8.0_f32),
            ("Cloud_1", 0.66, 0.04, 12.0),
            ("Cloud_2", 0.82, 0.18, 6.0),
        ] {
            let Some(rect) = self.asset_manager.atlas.get(name).copied() else {
                continue;
            };
            let cloud_size = Vec2::new(rect.width as f32, rect.height as f32) * (vw / 1280.0);
            let span = (vw + cloud_size.x).max(1.0);
            let cx = (vw * x_frac + cloud_size.x + self.animation_time * speed * wind_mul)
                .rem_euclid(span)
                - cloud_size.x;
            self.emit_screen_quad(
                camera,
                Vec2::new(cx, vh * y_frac),
                cloud_size,
                [rect.u0, rect.v0, rect.u1, rect.v1],
                cloud_tint,
            );
        }
    }

    /// Emits scrolling far (`0.15x`) and near (`0.30x`) biome parallax background silhouettes
    /// (or explicit non-sky `Background_{id}` atlas texture when loaded) behind the world terrain.
    #[allow(clippy::too_many_arguments)]
    fn emit_biome_parallax_layers(
        &mut self,
        camera: &Camera2D,
        parallax_x: f32,
        is_daytime: bool,
        ambient_tint: [f32; 4],
        is_blood_moon: bool,
        biome: SkyBiome,
        weather: &WeatherVisualState,
        sky_vis: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if sky_vis <= 0.01 {
            return;
        }
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        let day_scale = if weather.is_eclipse && is_daytime {
            0.35_f32
        } else if is_daytime {
            1.0
        } else if is_blood_moon {
            0.52
        } else {
            0.30
        };

        // Prefer loaded retail/standalone non-sky Background_{id} texture when specified.
        // Skip `bg_id == 0` (`Background_0` is an opaque full-sky backdrop, not a parallax ridge layer).
        if let Some(bg_id) = weather.biome_bg_id.filter(|&id| id != 0) {
            let key = format!("Background_{bg_id}");
            if let Some(rect) = self
                .asset_manager
                .get_background_atlas_rect(bg_id)
                .or_else(|| self.asset_manager.atlas.get(&key))
                .copied()
            {
                let tint = [
                    (ambient_tint[0] * day_scale).clamp(0.08, 1.0),
                    (ambient_tint[1] * day_scale * if is_blood_moon { 0.45 } else { 1.0 })
                        .clamp(0.05, 1.0),
                    (ambient_tint[2] * day_scale * if is_blood_moon { 0.48 } else { 1.0 })
                        .clamp(0.06, 1.0),
                    sky_vis * 0.92,
                ];
                let layer_h = vh * 0.68;
                let layer_w = (layer_h * rect.width as f32 / rect.height.max(1) as f32).max(64.0);
                let mut x = -(parallax_x * 0.15).rem_euclid(layer_w);
                while x < vw {
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(x, vh * 0.32),
                        Vec2::new(layer_w, layer_h),
                        [rect.u0, rect.v0, rect.u1, rect.v1],
                        tint,
                    );
                    x += layer_w;
                }
                return;
            }
        }

        // For Forest nighttime/twilight, smoothly reuse the transparent-sky Forest mountain layers
        // when present in the atlas so day/night mountain horizons remain completely continuous.
        if biome == SkyBiome::Forest && self.asset_manager.atlas.get("Background_7").is_some() {
            let tint = [
                (ambient_tint[0] * day_scale).clamp(0.08, 1.0),
                (ambient_tint[1] * day_scale * if is_blood_moon { 0.45 } else { 1.0 })
                    .clamp(0.05, 1.0),
                (ambient_tint[2] * day_scale * if is_blood_moon { 0.48 } else { 1.0 })
                    .clamp(0.06, 1.0),
                sky_vis.clamp(0.0, 1.0),
            ];
            for (name, top, height, factor) in [
                ("Background_7", 0.25, 0.75, 0.15),
                ("Background_329", 0.40, 0.60, 0.22),
                ("Background_328", 0.50, 0.70, 0.30),
            ] {
                let Some(rect) = self.asset_manager.atlas.get(name).copied() else {
                    continue;
                };
                let layer_h = vh * height;
                let layer_w = layer_h * rect.width as f32 / rect.height.max(1) as f32;
                let mut x = -(parallax_x * factor).rem_euclid(layer_w);
                while x < vw {
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(x, vh * top),
                        Vec2::new(layer_w, layer_h),
                        [rect.u0, rect.v0, rect.u1, rect.v1],
                        tint,
                    );
                    x += layer_w;
                }
            }
            return;
        }

        // Crisp layered procedural biome silhouette ridges at 0.15x (far) and 0.30x (near) parallax.
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let (far_rgb, near_rgb, peak_sharpness) = match biome {
            SkyBiome::Snow => ([0.62, 0.74, 0.88], [0.46, 0.60, 0.76], 1.35_f32),
            SkyBiome::Desert => ([0.78, 0.62, 0.38], [0.66, 0.48, 0.26], 0.55),
            SkyBiome::Jungle => ([0.20, 0.46, 0.32], [0.14, 0.34, 0.22], 0.90),
            SkyBiome::Corruption => ([0.34, 0.24, 0.48], [0.22, 0.16, 0.34], 1.25),
            SkyBiome::Crimson => ([0.48, 0.18, 0.20], [0.34, 0.12, 0.14], 1.15),
            SkyBiome::Hallow => ([0.58, 0.48, 0.78], [0.44, 0.36, 0.66], 0.85),
            SkyBiome::Ocean => ([0.26, 0.56, 0.68], [0.18, 0.44, 0.58], 0.35),
            _ => ([0.30, 0.48, 0.54], [0.18, 0.38, 0.30], 0.80),
        };

        let layers = [
            (0.15_f32, 0.54_f32, 0.14_f32, far_rgb, 0.34_f32, 56.0_f32),
            (0.30_f32, 0.66_f32, 0.11_f32, near_rgb, 0.44_f32, 42.0_f32),
        ];
        for (factor, base_y_frac, amp_frac, rgb, alpha, seg_w) in layers {
            let tint = [
                (rgb[0] * day_scale * ambient_tint[0]).clamp(0.04, 1.0),
                (rgb[1] * day_scale * ambient_tint[1] * if is_blood_moon { 0.45 } else { 1.0 })
                    .clamp(0.03, 1.0),
                (rgb[2] * day_scale * ambient_tint[2] * if is_blood_moon { 0.48 } else { 1.0 })
                    .clamp(0.04, 1.0),
                alpha * sky_vis,
            ];
            let scroll = parallax_x * factor;
            let first_col = (scroll / seg_w).floor() as i32 - 1;
            let num_cols = (vw / seg_w).ceil() as i32 + 3;
            for col in first_col..(first_col + num_cols) {
                let x = col as f32 * seg_w - scroll;
                let w1 = (col as f32 * 0.55 * peak_sharpness).sin();
                let w2 = (col as f32 * 1.17 + 1.3).cos() * 0.45;
                let ridge = (w1 * 0.65 + w2 * 0.35).abs();
                let top_y = vh * (base_y_frac - ridge * amp_frac);
                let col_h = (vh - top_y).max(1.0);
                self.emit_screen_quad(
                    camera,
                    Vec2::new(x, top_y),
                    Vec2::new(seg_w + 1.0, col_h),
                    white_uv,
                    tint,
                );
            }
        }
    }

    /// Emits deterministic camera-wrapped weather & sky event visuals: slanted rain streaks,
    /// drifting snowflakes, desert sandstorm haze/streaks, and rising Lantern Night sky lanterns.
    #[allow(clippy::too_many_arguments)]
    fn emit_weather_visuals(
        &mut self,
        camera: &Camera2D,
        weather: &WeatherVisualState,
        is_daytime: bool,
        is_blood_moon: bool,
        sky_vis: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        if sky_vis <= 0.01 {
            return;
        }
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let rain = weather.rain_intensity.clamp(0.0, 1.0);
        let wind = weather.wind_speed.clamp(-1.0, 1.0);
        let cam_x = camera.position.x();
        let cam_y = camera.position.y();

        // 1. Slanted rain streaks or drifting Snow Biome snowflakes
        if rain > 0.01 {
            if weather.is_snow_biome {
                let count = (24.0 + rain * 72.0) as u32;
                for i in 0..count {
                    let h1 = i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let h2 = h1.wrapping_mul(2_246_822_519) ^ (h1 >> 13);
                    let u1 = ((h1 & 0xFFFF) as f32) / 65535.0;
                    let u2 = ((h2 & 0xFFFF) as f32) / 65535.0;
                    let fall_speed = 55.0 + u1 * 65.0;
                    let sway = (self.animation_time * (1.8 + u2 * 1.4) + u1 * 12.0).sin() * 18.0;
                    let sx = (u1 * (vw + 60.0) + self.animation_time * wind * 95.0 + sway
                        - cam_x * 0.65)
                        .rem_euclid(vw + 60.0)
                        - 30.0;
                    let sy = (u2 * (vh + 40.0) + self.animation_time * fall_speed - cam_y * 0.65)
                        .rem_euclid(vh + 40.0)
                        - 20.0;
                    let size = 2.0 + (i % 3) as f32;
                    let alpha = (0.45 + 0.42 * rain) * sky_vis;
                    self.emit_screen_quad(
                        camera,
                        Vec2::new(sx, sy),
                        Vec2::splat(size),
                        white_uv,
                        [0.94, 0.97, 1.0, alpha],
                    );
                }
            } else {
                let count = (28.0 + rain * 84.0) as u32;
                let slant_angle = -wind * 0.42;
                let rain_rgb = if is_blood_moon && !is_daytime {
                    [0.92, 0.28, 0.30]
                } else {
                    [0.70, 0.84, 0.98]
                };
                for i in 0..count {
                    let h1 = i.wrapping_mul(2_654_435_761) ^ 0x517C_C1B7;
                    let h2 = h1.wrapping_mul(1_597_334_677) ^ (h1 >> 15);
                    let u1 = ((h1 & 0xFFFF) as f32) / 65535.0;
                    let u2 = ((h2 & 0xFFFF) as f32) / 65535.0;
                    let fall_speed = 440.0 + u1 * 210.0;
                    let vx = wind * 240.0;
                    let sx = (u1 * (vw + 80.0) + self.animation_time * vx - cam_x * 0.75)
                        .rem_euclid(vw + 80.0)
                        - 40.0;
                    let sy = (u2 * (vh + 60.0) + self.animation_time * fall_speed - cam_y * 0.75)
                        .rem_euclid(vh + 60.0)
                        - 30.0;
                    let streak_len = 12.0 + u2 * 10.0;
                    let alpha = (0.28 + 0.42 * rain) * sky_vis;
                    self.emit_screen_rotated_quad(
                        camera,
                        Vec2::new(sx, sy),
                        Vec2::new(1.5, streak_len),
                        white_uv,
                        [rain_rgb[0], rain_rgb[1], rain_rgb[2], alpha],
                        slant_angle,
                    );
                }
            }
        }

        // 2. Desert Sandstorm sweeping golden haze & wind-blown sand streaks
        if weather.is_sandstorm {
            let haze_alpha = 0.16 * sky_vis;
            self.emit_screen_quad(
                camera,
                Vec2::ZERO,
                Vec2::new(vw, vh),
                white_uv,
                [0.86, 0.68, 0.34, haze_alpha],
            );
            let dir = if wind.abs() > 0.05 {
                wind.signum()
            } else {
                1.0
            };
            for i in 0u32..48 {
                let h1 = i.wrapping_mul(2_246_822_519) ^ 0xA24B_AED4;
                let h2 = h1.wrapping_mul(3_266_489_917) ^ (h1 >> 14);
                let u1 = ((h1 & 0xFFFF) as f32) / 65535.0;
                let u2 = ((h2 & 0xFFFF) as f32) / 65535.0;
                let speed_x = dir * (360.0 + u1 * 240.0);
                let speed_y = 35.0 + u2 * 45.0;
                let sx = (u1 * (vw + 120.0) + self.animation_time * speed_x - cam_x * 0.8)
                    .rem_euclid(vw + 120.0)
                    - 60.0;
                let sy = (u2 * (vh + 40.0) + self.animation_time * speed_y - cam_y * 0.6)
                    .rem_euclid(vh + 40.0)
                    - 20.0;
                let len = 18.0 + u1 * 26.0;
                self.emit_screen_rotated_quad(
                    camera,
                    Vec2::new(sx, sy),
                    Vec2::new(len, 2.0),
                    white_uv,
                    [0.94, 0.78, 0.44, (0.32 + u2 * 0.28) * sky_vis],
                    dir * 0.10,
                );
            }
        }

        // 3. Lantern Night celebratory rising golden sky lanterns
        if weather.is_lantern_night && !is_daytime {
            for i in 0u32..18 {
                let h1 = i.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let h2 = h1.wrapping_mul(2_654_435_761) ^ (h1 >> 12);
                let u1 = ((h1 & 0xFFFF) as f32) / 65535.0;
                let u2 = ((h2 & 0xFFFF) as f32) / 65535.0;
                let rise_speed = 18.0 + u2 * 22.0;
                let sway = (self.animation_time * (0.9 + u1 * 0.8) + i as f32 * 1.7).sin() * 14.0;
                let lx = (u1 * (vw + 80.0) + self.animation_time * wind * 14.0 + sway
                    - cam_x * 0.12)
                    .rem_euclid(vw + 80.0)
                    - 40.0;
                let ly = (vh + 30.0)
                    - ((u2 * (vh + 60.0) + self.animation_time * rise_speed) % (vh + 60.0));
                let glow_pulse = 0.82 + 0.18 * (self.animation_time * 3.4 + i as f32).sin();
                // Warm outer lantern glow
                self.emit_screen_quad(
                    camera,
                    Vec2::new(lx - 7.0, ly - 8.0),
                    Vec2::new(14.0, 16.0),
                    white_uv,
                    [1.0, 0.64, 0.20, 0.24 * glow_pulse * sky_vis],
                );
                // Paper lantern shell
                self.emit_screen_quad(
                    camera,
                    Vec2::new(lx - 3.5, ly - 4.5),
                    Vec2::new(7.0, 9.0),
                    white_uv,
                    [1.0, 0.82, 0.34, 0.90 * sky_vis],
                );
                // Warm flame core
                self.emit_screen_quad(
                    camera,
                    Vec2::new(lx - 1.5, ly - 1.5),
                    Vec2::new(3.0, 4.0),
                    white_uv,
                    [1.0, 0.97, 0.76, 0.96 * glow_pulse * sky_vis],
                );
            }
        }
    }

    fn menu_label_width(&self, text: &str, scale: f32) -> f32 {
        if let Some(font) = self.asset_manager.menu_font.as_ref() {
            text.chars()
                .filter_map(|c| font.glyphs.get(&c).or_else(|| font.glyphs.get(&'?')))
                .map(|g| g.kerning.iter().sum::<f32>() + font.spacing)
                .sum::<f32>()
                * scale
                * 0.65
        } else {
            text.chars().count() as f32 * 6.0 * scale
        }
    }

    fn emit_menu_label(
        &mut self,
        camera: &Camera2D,
        pos: Vec2,
        text: &str,
        scale: f32,
        color: [f32; 4],
        white_uv: [f32; 4],
    ) {
        let Some(rect) = self.asset_manager.atlas.get("Font/MouseText").copied() else {
            self.emit_text(camera, pos, text, scale, color, white_uv);
            return;
        };
        let scale = scale * 0.65;
        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        for (offset, tint) in [
            (Vec2::new(-1.0, 0.0), [0.0, 0.0, 0.0, color[3]]),
            (Vec2::new(1.0, 0.0), [0.0, 0.0, 0.0, color[3]]),
            (Vec2::new(0.0, -1.0), [0.0, 0.0, 0.0, color[3]]),
            (Vec2::new(0.0, 1.0), [0.0, 0.0, 0.0, color[3]]),
            (Vec2::ZERO, color),
        ] {
            let mut x = pos.x;
            for ch in text.chars() {
                let Some(font) = self.asset_manager.menu_font.as_ref() else {
                    break;
                };
                let spacing = font.spacing;
                let Some(glyph) = font
                    .glyphs
                    .get(&ch)
                    .or_else(|| font.glyphs.get(&'?'))
                    .copied()
                else {
                    continue;
                };
                x += glyph.kerning[0] * scale;
                let [gx, gy, w, h] = glyph.bounds;
                let uv = rect.sub_uv(gx, gy, w.max(0) as u32, h.max(0) as u32, atlas_w, atlas_h);
                self.emit_screen_quad(
                    camera,
                    Vec2::new(
                        x + glyph.crop[0] as f32 * scale,
                        pos.y + glyph.crop[1] as f32 * scale,
                    ) + offset,
                    Vec2::new(w as f32, h as f32) * scale,
                    uv,
                    tint,
                );
                x += (glyph.kerning[1] + glyph.kerning[2] + spacing) * scale;
            }
        }
    }

    pub fn emit_screen_quad(
        &mut self,
        camera: &Camera2D,
        screen_pos: Vec2,
        screen_size: Vec2,
        uv_rect: [f32; 4],
        color: [f32; 4],
    ) {
        let world_pos = camera.screen_to_world(screen_pos);
        let world_size = screen_size / camera.zoom;
        self.emit_quad(
            Vec2::new(world_pos.x(), world_pos.y()),
            world_size,
            uv_rect,
            color,
        );
    }

    pub fn emit_screen_quad_smooth(
        &mut self,
        camera: &Camera2D,
        screen_pos: Vec2,
        screen_size: Vec2,
        uv_rect: [f32; 4],
        colors: [[f32; 4]; 4],
    ) {
        let world_pos = camera.screen_to_world(screen_pos);
        let world_size = screen_size / camera.zoom;
        self.emit_quad_smooth(
            Vec2::new(world_pos.x(), world_pos.y()),
            world_size,
            uv_rect,
            colors,
        );
    }

    /// Emits a rotated quad positioned and sized in screen-space coordinates.
    pub fn emit_screen_rotated_quad(
        &mut self,
        camera: &Camera2D,
        screen_center: Vec2,
        screen_size: Vec2,
        uv_rect: [f32; 4],
        color: [f32; 4],
        rotation: f32,
    ) {
        let world_center = camera.screen_to_world(screen_center).0;
        let world_size = screen_size / camera.zoom;
        self.emit_rotated_quad(world_center, world_size, uv_rect, color, rotation);
    }

    /// Renders crisp 5x7 bitmap text in screen space with a 4-directional Terraria border outline.
    pub fn emit_text(
        &mut self,
        camera: &Camera2D,
        screen_pos: Vec2,
        text: &str,
        scale: f32,
        color: [f32; 4],
        white_uv: [f32; 4],
    ) {
        let shadow_color = [0.0, 0.0, 0.0, color[3] * 0.92];
        let passes = [
            ((-scale, 0.0), shadow_color),
            ((scale, 0.0), shadow_color),
            ((0.0, -scale), shadow_color),
            ((0.0, scale), shadow_color),
            ((scale, scale), shadow_color),
            ((0.0, 0.0), color),
        ];
        for ((ox, oy), pass_color) in passes {
            let mut cursor_x = screen_pos.x + ox;
            let base_y = screen_pos.y + oy;
            for ch in text.chars() {
                if ch == ' ' {
                    cursor_x += 4.0 * scale;
                    continue;
                }
                let rows = glyph_5x7(ch);
                for (r, &row_bits) in rows.iter().enumerate() {
                    if row_bits == 0 {
                        continue;
                    }
                    let mut col = 0;
                    while col < 5 {
                        if (row_bits & (1 << (4 - col))) != 0 {
                            let start_col = col;
                            while col < 5 && (row_bits & (1 << (4 - col))) != 0 {
                                col += 1;
                            }
                            let run_len = (col - start_col) as f32;
                            self.emit_screen_quad(
                                camera,
                                Vec2::new(
                                    cursor_x + (start_col as f32) * scale,
                                    base_y + (r as f32) * scale,
                                ),
                                Vec2::new(run_len * scale, scale),
                                white_uv,
                                pass_color,
                            );
                        } else {
                            col += 1;
                        }
                    }
                }
                cursor_x += 6.0 * scale;
            }
        }
    }

    /// Fits a sprite of native dimensions `(sprite_w, sprite_h)` proportionally inside
    /// a bounding box `(slot_x, slot_y, max_w, max_h)`, centered within the box.
    #[inline]
    pub(crate) fn fit_aspect_rect(
        slot_x: f32,
        slot_y: f32,
        max_w: f32,
        max_h: f32,
        sprite_w: f32,
        sprite_h: f32,
    ) -> (f32, f32, f32, f32) {
        let sw = sprite_w.max(1.0);
        let sh = sprite_h.max(1.0);
        let scale = (max_w / sw).min(max_h / sh);
        let draw_w = sw * scale;
        let draw_h = sh * scale;
        let draw_x = slot_x + (max_w - draw_w) * 0.5;
        let draw_y = slot_y + (max_h - draw_h) * 0.5;
        (draw_x, draw_y, draw_w, draw_h)
    }

    /// Emits the authentic 10-slot Terraria hotbar HUD, Top-Right Life Hearts, and Vertical Mana Stars.
    pub fn emit_hotbar_hud(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        self.emit_hotbar_hud_with_options(camera, player, None, atlas_w, atlas_h, white_rect);
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_hotbar_hud_with_options(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        breath_ratio: Option<(i32, i32)>,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let inventory = &player.inventory;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let slot_size = Vec2::new(42.0, 42.0);
        let slot_spacing = 46.0;
        let start_pos = Vec2::new(20.0, 20.0);

        // Authentic Terraria active hotbar item name above hotbar tinted by item rarity
        if !player.inventory_open {
            let active_item = inventory.active_item();
            if !active_item.is_empty() {
                let (label, rare) = resolve_item_label_and_rarity(*active_item);
                let title_color = rarity_color_animated(rare, self.animation_time);
                self.emit_text(
                    camera,
                    Vec2::new(start_pos.x, 5.0),
                    &label,
                    1.2,
                    title_color,
                    white_uv,
                );
            }
        }

        for i in 0..10 {
            let slot_x = start_pos.x + (i as f32) * slot_spacing;
            let slot_y = start_pos.y;
            let slot_screen = Vec2::new(slot_x, slot_y);

            let is_selected = inventory.selected_slot == i;

            let slot_asset = if is_selected {
                "Inventory_Back14"
            } else {
                "Inventory_Back"
            };
            if let Some(rect) = self.asset_manager.atlas.get(slot_asset).copied() {
                self.emit_screen_quad(
                    camera,
                    slot_screen,
                    slot_size,
                    [rect.u0, rect.v0, rect.u1, rect.v1],
                    [1.0; 4],
                );
            } else {
                // Fallback for installations without native inventory frames.
                self.emit_screen_quad(
                    camera,
                    slot_screen,
                    slot_size,
                    white_uv,
                    [0.15, 0.18, 0.25, 0.85],
                );

                // Border: bright gold if selected, metallic blue-grey if unselected
                let border_color = if is_selected {
                    [1.0, 0.85, 0.1, 1.0]
                } else {
                    [0.35, 0.42, 0.55, 0.8]
                };
                let b_thick = if is_selected { 2.0 } else { 1.5 };

                self.emit_screen_quad(
                    camera,
                    slot_screen,
                    Vec2::new(slot_size.x, b_thick),
                    white_uv,
                    border_color,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(slot_x, slot_y + slot_size.y - b_thick),
                    Vec2::new(slot_size.x, b_thick),
                    white_uv,
                    border_color,
                );
                self.emit_screen_quad(
                    camera,
                    slot_screen,
                    Vec2::new(b_thick, slot_size.y),
                    white_uv,
                    border_color,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(slot_x + slot_size.x - b_thick, slot_y),
                    Vec2::new(b_thick, slot_size.y),
                    white_uv,
                    border_color,
                );
            }
            // Slot key number at top-left (1..9, 0)
            let key_label = if i == 9 { "0" } else { &format!("{}", i + 1) };
            let key_color = if is_selected {
                [1.0, 0.92, 0.35, 1.0]
            } else {
                [0.75, 0.80, 0.88, 0.85]
            };
            self.emit_menu_label(
                camera,
                Vec2::new(slot_x + 4.0, slot_y + 4.0),
                key_label,
                1.2,
                key_color,
                white_uv,
            );

            // Item Icon inside slot (aspect-preserving, centered within 28x28 inner box)
            if let Some(item) = inventory.get_slot(i) {
                let item_id = item.id.0 as u16;

                let (icon_uv, icon_tint, sprite_w, sprite_h) =
                    if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                        (
                            r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                            [1.0, 1.0, 1.0, 1.0],
                            r.width as f32,
                            r.height as f32,
                        )
                    } else {
                        let (uv, tint) = match item_id {
                            3509 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Pickaxe
                            3506 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Axe
                            3508 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Sword
                            2 => {
                                // Dirt Block
                                if let Some(r) = self.asset_manager.get_tile_atlas_rect(0) {
                                    (
                                        r.sub_uv(18, 18, 16, 16, atlas_w, atlas_h),
                                        [1.0, 1.0, 1.0, 1.0],
                                    )
                                } else {
                                    (white_uv, [0.6, 0.4, 0.2, 1.0])
                                }
                            }
                            3 => {
                                // Stone Block
                                if let Some(r) = self.asset_manager.get_tile_atlas_rect(1) {
                                    (
                                        r.sub_uv(18, 18, 16, 16, atlas_w, atlas_h),
                                        [1.0, 1.0, 1.0, 1.0],
                                    )
                                } else {
                                    (white_uv, [0.55, 0.55, 0.55, 1.0])
                                }
                            }
                            9 => (white_uv, [0.65, 0.45, 0.25, 1.0]), // Wood
                            8 => (white_uv, [1.0, 0.9, 0.3, 1.0]),    // Torch
                            36 => (white_uv, [0.75, 0.5, 0.25, 1.0]), // Work Bench
                            23 => (white_uv, [0.25, 0.6, 1.0, 0.9]),  // Gel
                            _ => (white_uv, [0.8, 0.8, 0.8, 1.0]),
                        };
                        (uv, tint, 16.0, 16.0)
                    };

                let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                    slot_x + 7.0,
                    slot_y + 7.0,
                    28.0,
                    28.0,
                    sprite_w,
                    sprite_h,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(ix, iy),
                    Vec2::new(iw, ih),
                    icon_uv,
                    icon_tint,
                );

                // Stack count indicator at bottom-right if stack > 1
                if item.stack > 1 {
                    let stack_str = format!("{}", item.stack);
                    let text_w = (stack_str.len() as f32) * 6.0 * 1.25;
                    self.emit_text(
                        camera,
                        Vec2::new(
                            slot_x + slot_size.x - text_w - 3.0,
                            slot_y + slot_size.y - 11.0,
                        ),
                        &stack_str,
                        1.25,
                        [1.0, 1.0, 1.0, 0.98],
                        white_uv,
                    );
                }
            }
        }

        if player.inventory_open {
            self.emit_inventory_panel(camera, player, atlas_w, atlas_h, white_uv);
        }

        // Authentic Top-Right Life Hearts HUD (`Heart.xnb` = 20 HP, Life Fruit `Heart2.xnb`/`heart_gold` = 25 HP)
        let num_hearts = total_heart_slots(player.max_hp);
        let golden_hearts = golden_heart_count(player.max_hp).min(num_hearts);
        let hearts_per_row = 10;
        let heart_size = 20.0;
        let heart_spacing = 22.0;
        let hearts_right = camera.viewport_size.x - 42.0;
        let hearts_start_x = hearts_right - (hearts_per_row.min(num_hearts) as f32) * heart_spacing;
        let heart_rect = self.asset_manager.atlas.get("Heart").copied();
        let dedicated_gold_rect = self
            .asset_manager
            .atlas
            .get("Heart2")
            .or_else(|| self.asset_manager.atlas.get("heart_gold"))
            .copied();
        let has_dedicated_gold = dedicated_gold_rect.is_some();
        let heart2_rect = dedicated_gold_rect.or(heart_rect);
        let gold_cap = if player.max_hp > 500 {
            (player.max_hp / num_hearts.max(1)).max(25)
        } else {
            25
        };

        let life_label = format!("Life: {}/{}", player.hp, player.max_hp);
        self.emit_menu_label(
            camera,
            Vec2::new(hearts_start_x, 8.0),
            &life_label,
            1.4,
            [0.95, 0.95, 0.95, 0.98],
            white_uv,
        );

        for i in 0..num_hearts {
            let row = i / hearts_per_row;
            let col = i % hearts_per_row;
            let hx = hearts_start_x + (col as f32) * heart_spacing;
            let hy = 24.0 + (row as f32) * 22.0;
            let hpos = Vec2::new(hx, hy);
            let is_golden = i < golden_hearts;
            let heart_cap = if is_golden { gold_cap } else { 20 };
            let prev_hp = if is_golden {
                i * gold_cap
            } else {
                golden_hearts * gold_cap + (i - golden_hearts) * 20
            };
            let heart_hp = player.hp - prev_hp;

            let active_rect = if is_golden { heart2_rect } else { heart_rect };
            let uv = if let Some(hr) = active_rect {
                hr.sub_uv(0, 0, hr.width, hr.height, atlas_w, atlas_h)
            } else {
                white_uv
            };

            let (scale_factor, tint) = if heart_hp >= heart_cap {
                let full_tint = if is_golden && !has_dedicated_gold {
                    [1.0, 0.85, 0.25, 1.0]
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                };
                (1.0, full_tint)
            } else if heart_hp > 0 {
                let frac = (heart_hp as f32 / heart_cap as f32).clamp(0.4, 0.95);
                let partial_tint = if is_golden {
                    if !has_dedicated_gold {
                        [1.0, 0.85, 0.25, 0.9]
                    } else {
                        [1.0, 0.88, 0.65, 0.9]
                    }
                } else {
                    [1.0, 0.7, 0.7, 0.9]
                };
                (0.75 + 0.25 * frac, partial_tint)
            } else {
                let empty_tint = if is_golden {
                    [0.38, 0.30, 0.12, 0.45]
                } else {
                    [0.35, 0.15, 0.18, 0.45]
                };
                (0.75, empty_tint)
            };

            let draw_size = heart_size * scale_factor;
            let offset = (heart_size - draw_size) * 0.5;
            self.emit_screen_quad(
                camera,
                Vec2::new(hpos.x + offset, hpos.y + offset),
                Vec2::new(draw_size, draw_size),
                uv,
                tint,
            );
        }

        // Underwater Breath Bubbles HUD directly beneath the heart grid when breath < breath_max
        if let Some((breath, breath_max)) = breath_ratio {
            let (bubble_count, last_partial) = breath_bubble_count(breath, breath_max);
            if bubble_count > 0 {
                let heart_rows = (num_hearts + hearts_per_row - 1) / hearts_per_row;
                let bubble_size = 14.0;
                let bubble_spacing = 18.0;
                let bubbles_y = 24.0 + (heart_rows as f32) * 22.0 + 4.0;
                let bubbles_start_x = hearts_right - 10.0 * bubble_spacing;
                let bubble_rect = self.asset_manager.atlas.get("Bubble").copied();

                for idx in 0..bubble_count {
                    let scale = if idx + 1 == bubble_count {
                        0.55 + 0.45 * last_partial
                    } else {
                        1.0
                    };
                    let draw_dim = bubble_size * scale;
                    let inset = (bubble_size - draw_dim) * 0.5;
                    let bpos = Vec2::new(
                        bubbles_start_x + (idx as f32) * bubble_spacing + inset,
                        bubbles_y + inset,
                    );
                    if let Some(br) = bubble_rect {
                        let buv = br.sub_uv(0, 0, br.width, br.height, atlas_w, atlas_h);
                        self.emit_screen_quad(
                            camera,
                            bpos,
                            Vec2::splat(draw_dim),
                            buv,
                            [1.0, 1.0, 1.0, 0.95],
                        );
                    } else {
                        // Outer ocean-blue rim
                        self.emit_screen_quad(
                            camera,
                            bpos,
                            Vec2::splat(draw_dim),
                            white_uv,
                            [0.12, 0.44, 0.72, 0.92],
                        );
                        // Bright cyan oxygen core
                        let inner_pad = (draw_dim * 0.14).max(1.0);
                        let inner_dim = (draw_dim - inner_pad * 2.0).max(2.0);
                        self.emit_screen_quad(
                            camera,
                            bpos + Vec2::splat(inner_pad),
                            Vec2::splat(inner_dim),
                            white_uv,
                            [0.35, 0.85, 1.0, 0.92],
                        );
                        // Specular shine highlight at top-left
                        let shine = (draw_dim * 0.28).max(2.0);
                        self.emit_screen_quad(
                            camera,
                            bpos + Vec2::splat(inner_pad + 1.0),
                            Vec2::splat(shine),
                            white_uv,
                            [0.88, 0.98, 1.0, 0.92],
                        );
                    }
                }
            }
        }

        // Authentic Vertical Mana Stars HUD along the right edge of the screen
        let num_stars = (player.effective_max_mana() / 20).clamp(1, 10);
        let star_size = 20.0;
        let star_x = camera.viewport_size.x - 28.0;
        let star_base_y = 26.0;
        let mana_rect = self.asset_manager.atlas.get("Mana").copied();

        self.emit_menu_label(
            camera,
            Vec2::new(
                (camera.viewport_size.x - self.menu_label_width("Mana", 1.25) - 4.0).max(0.0),
                8.0,
            ),
            "Mana",
            1.25,
            [0.65, 0.85, 1.0, 0.98],
            white_uv,
        );

        for i in 0..num_stars {
            let star_y = star_base_y + i as f32 * (star_size + 2.0);
            let star_pos = Vec2::new(star_x, star_y);
            let star_value = (i + 1) * 20;

            let uv = if let Some(mr) = mana_rect {
                mr.sub_uv(0, 0, mr.width, mr.height, atlas_w, atlas_h)
            } else {
                white_uv
            };

            let star_tint = if player.mana >= star_value {
                [1.0, 1.0, 1.0, 1.0]
            } else if player.mana > i * 20 {
                [0.65, 0.80, 1.0, 0.80]
            } else {
                [0.25, 0.30, 0.45, 0.45]
            };

            self.emit_screen_quad(
                camera,
                star_pos,
                Vec2::new(star_size, star_size),
                uv,
                star_tint,
            );
        }
    }

    /// Emits the authentic retail Terraria bottom-center Boss Health Bar (`UI_BossBar` with fallback).
    pub fn emit_boss_bar(
        &mut self,
        camera: &Camera2D,
        boss: &terraria_entities::prelude::Npc,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let bar_w = 460.0;
        let bar_h = 34.0;
        let bar_x = (camera.viewport_size.x - bar_w) * 0.5;
        let bar_y = camera.viewport_size.y - 68.0;

        let fill_pct = (boss.hp as f32 / boss.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let phase2 = boss.hp <= boss.max_hp / 2;
        let fill_color = if phase2 {
            [0.95, 0.18, 0.22, 1.0]
        } else {
            [0.86, 0.18, 0.26, 1.0]
        };
        let fill_highlight = if phase2 {
            [1.0, 0.45, 0.42, 0.55]
        } else {
            [1.0, 0.42, 0.48, 0.45]
        };

        let boss_bar_rect = self
            .asset_manager
            .atlas
            .get("UI/UI_BossBar")
            .or_else(|| self.asset_manager.atlas.get("UI_BossBar"))
            .copied();

        let (icon_pos, icon_size) = if let Some(rect) = boss_bar_rect {
            let trough_x = bar_x + 38.0;
            let trough_y = bar_y + 7.0;
            let trough_w = bar_w - 50.0;
            let trough_h = bar_h - 14.0;

            // Dark inner trough behind the fill
            self.emit_screen_quad(
                camera,
                Vec2::new(trough_x, trough_y),
                Vec2::new(trough_w, trough_h),
                white_uv,
                [0.08, 0.06, 0.10, 0.92],
            );

            // Smooth crimson HP fill bar
            let fill_w = trough_w * fill_pct;
            if fill_w > 0.0 {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(trough_x, trough_y),
                    Vec2::new(fill_w, trough_h),
                    white_uv,
                    fill_color,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(trough_x, trough_y),
                    Vec2::new(fill_w, (trough_h * 0.35).max(3.0)),
                    white_uv,
                    fill_highlight,
                );
            }

            // Retail UI_BossBar ornate frame overlay
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x, bar_y),
                Vec2::new(bar_w, bar_h),
                [rect.u0, rect.v0, rect.u1, rect.v1],
                [1.0, 1.0, 1.0, 1.0],
            );

            (Vec2::new(bar_x + 5.0, bar_y + 3.0), Vec2::splat(28.0))
        } else {
            // Crisp framed retail-style fallback
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x - 3.0, bar_y - 3.0),
                Vec2::new(bar_w + 6.0, bar_h + 6.0),
                white_uv,
                [0.08, 0.10, 0.14, 0.95],
            );

            let gold = [0.85, 0.72, 0.25, 1.0];
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x - 1.5, bar_y - 1.5),
                Vec2::new(bar_w + 3.0, 2.0),
                white_uv,
                gold,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x - 1.5, bar_y + bar_h - 0.5),
                Vec2::new(bar_w + 3.0, 2.0),
                white_uv,
                gold,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x - 1.5, bar_y - 1.5),
                Vec2::new(2.0, bar_h + 3.0),
                white_uv,
                gold,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x + bar_w - 0.5, bar_y - 1.5),
                Vec2::new(2.0, bar_h + 3.0),
                white_uv,
                gold,
            );

            let fill_w = (bar_w - 4.0) * fill_pct;
            if fill_w > 0.0 {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(bar_x + 2.0, bar_y + 2.0),
                    Vec2::new(fill_w, bar_h - 4.0),
                    white_uv,
                    fill_color,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(bar_x + 2.0, bar_y + 2.0),
                    Vec2::new(fill_w, ((bar_h - 4.0) * 0.35).max(4.0)),
                    white_uv,
                    fill_highlight,
                );
            }

            (Vec2::new(bar_x - 40.0, bar_y + 1.0), Vec2::splat(32.0))
        };

        // Left boss icon
        let icon_uv = if let Some(r) = self
            .asset_manager
            .get_npc_atlas_rect(boss.npc_type.0 as i16)
        {
            if matches!(boss.npc_type.0, 13..=15 | 266) {
                let height = if boss.npc_type.0 == 266 {
                    r.height / 8
                } else {
                    r.height
                };
                r.sub_uv(0, 0, r.width, height, atlas_w, atlas_h)
            } else if boss.npc_type.0 == 35 {
                r.sub_uv(0, 0, 114, 132, atlas_w, atlas_h)
            } else if boss.npc_type.0 == 50 {
                // King Slime: 174x120 frame 0
                r.sub_uv(0, 0, r.width, (r.height / 6).min(120), atlas_w, atlas_h)
            } else if boss.npc_type.0 == 222 {
                // Queen Bee: 172x152 frame 0
                r.sub_uv(0, 0, r.width, (r.height / 12).min(152), atlas_w, atlas_h)
            } else if boss.npc_type.0 == 668 {
                // Deerclops: 218x240 frame 0
                r.sub_uv(0, 0, 218.min(r.width), 240.min(r.height), atlas_w, atlas_h)
            } else if matches!(boss.npc_type.0, 113 | 114) {
                // Wall of Flesh: NPC_Head_Boss_7 or NPC_113 top frame
                if let Some(head) = self.asset_manager.atlas.get("NPC_Head_Boss_7") {
                    head.sub_uv(0, 0, head.width, head.height, atlas_w, atlas_h)
                } else {
                    let fh = (r.height / 2).min(106);
                    r.sub_uv(0, 0, r.width, fh, atlas_w, atlas_h)
                }
            } else {
                let f_y = if phase2 { 3 * 166 } else { 0 };
                r.sub_uv(0, f_y, 110, 166, atlas_w, atlas_h)
            }
        } else {
            white_uv
        };
        self.emit_screen_quad(camera, icon_pos, icon_size, icon_uv, [1.0, 1.0, 1.0, 1.0]);

        // Boss Name & HP label centered on bar with subtle shadow for crisp contrast
        let boss_text = format!("{}  {} / {}", boss.name, boss.hp, boss.max_hp);
        let text_scale = 1.5;
        let text_w = (boss_text.len() as f32) * 6.0 * text_scale;
        let text_x = bar_x + (bar_w - text_w) * 0.5;
        let text_y = bar_y + (bar_h - 7.0 * text_scale) * 0.5;
        self.emit_text(
            camera,
            Vec2::new(text_x + 1.0, text_y + 1.0),
            &boss_text,
            text_scale,
            [0.05, 0.05, 0.08, 0.90],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(text_x, text_y),
            &boss_text,
            text_scale,
            [1.0, 1.0, 1.0, 1.0],
            white_uv,
        );
    }

    /// Emits the Total Defense badge while inventory is open (armor & accessory slots live in `inventory_ui`).
    pub fn emit_equipment_ui(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        // Positioned cleanly to the left of the vertical Mana Stars column (`star_x = viewport_size.x - 28.0`)
        let eq_right = camera.viewport_size.x - 36.0;
        let eq_y = 74.0;

        // Total Defense Badge
        let def_badge_pos = Vec2::new(eq_right - 72.0, eq_y + 5.0 * 38.0 + 4.0);
        self.emit_screen_quad(
            camera,
            def_badge_pos,
            Vec2::new(72.0, 22.0),
            white_uv,
            [0.12, 0.14, 0.18, 0.95],
        );
        self.emit_screen_quad(
            camera,
            def_badge_pos,
            Vec2::new(72.0, 1.5),
            white_uv,
            [0.85, 0.75, 0.25, 1.0],
        );
        // Defense shield icon
        self.emit_screen_quad(
            camera,
            Vec2::new(def_badge_pos.x + 4.0, def_badge_pos.y + 4.0),
            Vec2::new(14.0, 14.0),
            white_uv,
            [0.95, 0.85, 0.3, 1.0],
        );
        let def_str = format!("{} DEF", player.effective_defense());
        self.emit_text(
            camera,
            Vec2::new(def_badge_pos.x + 22.0, def_badge_pos.y + 7.0),
            &def_str,
            1.2,
            [1.0, 0.92, 0.45, 1.0],
            white_uv,
        );
    }

    /// Emits the authentic 40-slot Chest storage UI overlay ($10 \times 4$ grid with Loot/Deposit/QuickStack buttons).
    pub fn emit_chest_ui(
        &mut self,
        camera: &Camera2D,
        chest_items: &[terraria_items::prelude::Item],
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let grid_x = 20.0;
        let grid_y = 75.0;
        let slot_w = 38.0;
        let slot_h = 38.0;
        let slot_spacing_x = 42.0;
        let slot_spacing_y = 42.0;

        // Container frame background
        self.emit_screen_quad(
            camera,
            Vec2::new(grid_x - 6.0, grid_y - 6.0),
            Vec2::new(10.0 * slot_spacing_x + 108.0, 4.0 * slot_spacing_y + 12.0),
            white_uv,
            [0.10, 0.12, 0.18, 0.94],
        );

        // Header border
        self.emit_screen_quad(
            camera,
            Vec2::new(grid_x - 6.0, grid_y - 6.0),
            Vec2::new(10.0 * slot_spacing_x + 108.0, 2.0),
            white_uv,
            [0.75, 0.60, 0.25, 1.0],
        );

        // Render 40 slots (10 columns x 4 rows)
        for row in 0..4 {
            for col in 0..10 {
                let idx = row * 10 + col;
                if idx >= chest_items.len() {
                    continue;
                }
                let sx = grid_x + (col as f32) * slot_spacing_x;
                let sy = grid_y + (row as f32) * slot_spacing_y;
                let spos = Vec2::new(sx, sy);

                // Slot background & border
                self.emit_screen_quad(
                    camera,
                    spos,
                    Vec2::new(slot_w, slot_h),
                    white_uv,
                    [0.15, 0.18, 0.26, 0.88],
                );
                self.emit_screen_quad(
                    camera,
                    spos,
                    Vec2::new(slot_w, 1.2),
                    white_uv,
                    [0.35, 0.42, 0.55, 0.8],
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(sx, sy + slot_h - 1.2),
                    Vec2::new(slot_w, 1.2),
                    white_uv,
                    [0.35, 0.42, 0.55, 0.8],
                );
                self.emit_screen_quad(
                    camera,
                    spos,
                    Vec2::new(1.2, slot_h),
                    white_uv,
                    [0.35, 0.42, 0.55, 0.8],
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(sx + slot_w - 1.2, sy),
                    Vec2::new(1.2, slot_h),
                    white_uv,
                    [0.35, 0.42, 0.55, 0.8],
                );

                let item = &chest_items[idx];
                if !item.is_empty() {
                    let item_id = item.id.0 as u16;
                    let (uv, tint, sprite_w, sprite_h) =
                        if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                            (
                                r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                                [1.0, 1.0, 1.0, 1.0],
                                r.width as f32,
                                r.height as f32,
                            )
                        } else {
                            (white_uv, [0.8, 0.8, 0.8, 1.0], 16.0, 16.0)
                        };
                    let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                        sx + 5.0,
                        sy + 5.0,
                        slot_w - 10.0,
                        slot_h - 10.0,
                        sprite_w,
                        sprite_h,
                    );
                    self.emit_screen_quad(camera, Vec2::new(ix, iy), Vec2::new(iw, ih), uv, tint);

                    if item.stack > 1 {
                        let stack_str = format!("{}", item.stack);
                        let text_w = (stack_str.len() as f32) * 6.0 * 1.15;
                        self.emit_text(
                            camera,
                            Vec2::new(sx + slot_w - text_w - 2.0, sy + slot_h - 10.0),
                            &stack_str,
                            1.15,
                            [1.0, 1.0, 1.0, 0.95],
                            white_uv,
                        );
                    }
                }
            }
        }

        // Action Buttons: Loot All, Deposit All, Quick Stack
        let btn_x = grid_x + 10.0 * slot_spacing_x + 8.0;
        let btn_labels = ["Loot All", "Deposit All", "Quick Stack"];
        for (i, label) in btn_labels.iter().enumerate() {
            let by = grid_y + (i as f32) * 32.0;
            let bpos = Vec2::new(btn_x, by);
            let bsize = Vec2::new(92.0, 24.0);

            // Button body
            self.emit_screen_quad(camera, bpos, bsize, white_uv, [0.18, 0.22, 0.32, 0.95]);
            // Button border
            self.emit_screen_quad(
                camera,
                bpos,
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.8, 0.7, 0.3, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(bpos.x, bpos.y + bsize.y - 1.2),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.8, 0.7, 0.3, 0.9],
            );
            self.emit_screen_quad(
                camera,
                bpos,
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.8, 0.7, 0.3, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(bpos.x + bsize.x - 1.2, bpos.y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.8, 0.7, 0.3, 0.9],
            );

            self.emit_text(
                camera,
                Vec2::new(bpos.x + 6.0, bpos.y + 8.0),
                label,
                1.15,
                [0.95, 0.92, 0.75, 1.0],
                white_uv,
            );
        }
    }

    /// Emits the authentic NPC dialogue window with header banner, dialogue box, and interactive action buttons.
    #[allow(clippy::too_many_arguments)]
    pub fn emit_dialogue_ui(
        &mut self,
        camera: &Camera2D,
        npc_name: &str,
        text: &str,
        has_shop: bool,
        has_heal: bool,
        has_curse: bool,
        offers_reforge: bool,
        white_rect: AtlasRect,
    ) {
        self.emit_dialogue_ui_inner(
            camera,
            npc_name,
            text,
            has_shop,
            has_heal,
            has_curse,
            offers_reforge,
            false,
            white_rect,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_dialogue_ui_inner(
        &mut self,
        camera: &Camera2D,
        npc_name: &str,
        text: &str,
        has_shop: bool,
        has_heal: bool,
        has_curse: bool,
        offers_reforge: bool,
        show_happiness: bool,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(
            0,
            0,
            16,
            16,
            self.asset_manager.atlas.width as f32,
            self.asset_manager.atlas.height as f32,
        );
        let win_w = 420.0;
        let win_h = 100.0;
        let win_x = (camera.viewport_size.x - win_w) * 0.5;
        let win_y = 70.0;
        let win_pos = Vec2::new(win_x, win_y);

        // Window background
        self.emit_screen_quad(
            camera,
            win_pos,
            Vec2::new(win_w, win_h),
            white_uv,
            [0.08, 0.10, 0.16, 0.94],
        );

        // Golden metallic border
        self.emit_screen_quad(
            camera,
            win_pos,
            Vec2::new(win_w, 2.0),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(win_x, win_y + win_h - 2.0),
            Vec2::new(win_w, 2.0),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );
        self.emit_screen_quad(
            camera,
            win_pos,
            Vec2::new(2.0, win_h),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(win_x + win_w - 2.0, win_y),
            Vec2::new(2.0, win_h),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );

        // NPC Name header banner
        let header_pos = Vec2::new(win_x + 12.0, win_y + 8.0);
        self.emit_screen_quad(
            camera,
            header_pos,
            Vec2::new(160.0, 18.0),
            white_uv,
            [0.18, 0.22, 0.32, 0.95],
        );
        self.emit_screen_quad(
            camera,
            header_pos,
            Vec2::new(3.0, 18.0),
            white_uv,
            [0.95, 0.80, 0.25, 1.0],
        );
        self.emit_text(
            camera,
            Vec2::new(header_pos.x + 8.0, header_pos.y + 4.0),
            npc_name,
            1.35,
            [1.0, 0.92, 0.45, 1.0],
            white_uv,
        );

        // Dialogue text wrapped cleanly across 2 lines
        let chars: Vec<char> = text.chars().collect();
        let line1: String = chars.iter().take(52).collect();
        let line2: String = chars.iter().skip(52).take(52).collect();
        self.emit_text(
            camera,
            Vec2::new(win_x + 14.0, win_y + 34.0),
            &line1,
            1.2,
            [0.92, 0.92, 0.95, 0.98],
            white_uv,
        );
        if !line2.is_empty() {
            self.emit_text(
                camera,
                Vec2::new(win_x + 14.0, win_y + 48.0),
                &line2,
                1.2,
                [0.88, 0.88, 0.92, 0.95],
                white_uv,
            );
        }

        // Action buttons
        let mut btn_x = win_x + 12.0;
        let btn_y = win_y + 68.0;
        let btn_h = 24.0;

        if has_shop {
            let bsize = Vec2::new(65.0, btn_h);
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                bsize,
                white_uv,
                [0.15, 0.35, 0.20, 0.95],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.3, 0.85, 0.4, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y + bsize.y - 1.2),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.3, 0.85, 0.4, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.3, 0.85, 0.4, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x + bsize.x - 1.2, btn_y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.3, 0.85, 0.4, 0.9],
            );
            self.emit_text(
                camera,
                Vec2::new(btn_x + 16.0, btn_y + 8.0),
                "Shop",
                1.25,
                [0.85, 1.0, 0.85, 1.0],
                white_uv,
            );
            btn_x += 75.0;
        }

        if has_heal {
            let bsize = Vec2::new(65.0, btn_h);
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                bsize,
                white_uv,
                [0.40, 0.15, 0.18, 0.95],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.9, 0.35, 0.4, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y + bsize.y - 1.2),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.9, 0.35, 0.4, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.9, 0.35, 0.4, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x + bsize.x - 1.2, btn_y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.9, 0.35, 0.4, 0.9],
            );
            self.emit_text(
                camera,
                Vec2::new(btn_x + 16.0, btn_y + 8.0),
                "Heal",
                1.25,
                [1.0, 0.85, 0.85, 1.0],
                white_uv,
            );
            btn_x += 75.0;
        }

        if has_curse {
            let bsize = Vec2::new(65.0, btn_h);
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                bsize,
                white_uv,
                [0.45, 0.12, 0.35, 0.95],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.9, 0.3, 0.8, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y + bsize.y - 1.2),
                Vec2::new(bsize.x, 1.2),
                white_uv,
                [0.9, 0.3, 0.8, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x, btn_y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.9, 0.3, 0.8, 0.9],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(btn_x + bsize.x - 1.2, btn_y),
                Vec2::new(1.2, bsize.y),
                white_uv,
                [0.9, 0.3, 0.8, 0.9],
            );
            self.emit_text(
                camera,
                Vec2::new(btn_x + 13.0, btn_y + 8.0),
                "Curse",
                1.25,
                [1.0, 0.85, 1.0, 1.0],
                white_uv,
            );
            btn_x += 75.0;
        }

        if offers_reforge {
            let (pos, size) = Self::reforge_dialogue_button_rect(camera.viewport_size.x);
            self.emit_screen_quad(camera, pos, size, white_uv, [0.43, 0.34, 0.16, 0.95]);
            self.emit_screen_quad(
                camera,
                pos,
                Vec2::new(size.x, 1.2),
                white_uv,
                [0.86, 0.72, 0.33, 1.0],
            );
            self.emit_text(
                camera,
                pos + Vec2::new(7.0, 8.0),
                "Reforge",
                1.25,
                [1.0, 0.94, 0.68, 1.0],
                white_uv,
            );
            btn_x += 75.0;
        }

        // Help Button
        let help_size = Vec2::new(60.0, btn_h);
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x, btn_y),
            help_size,
            white_uv,
            [0.18, 0.25, 0.40, 0.95],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x, btn_y),
            Vec2::new(help_size.x, 1.2),
            white_uv,
            [0.4, 0.65, 0.9, 0.9],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x, btn_y + help_size.y - 1.2),
            Vec2::new(help_size.x, 1.2),
            white_uv,
            [0.4, 0.65, 0.9, 0.9],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x, btn_y),
            Vec2::new(1.2, help_size.y),
            white_uv,
            [0.4, 0.65, 0.9, 0.9],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x + help_size.x - 1.2, btn_y),
            Vec2::new(1.2, help_size.y),
            white_uv,
            [0.4, 0.65, 0.9, 0.9],
        );
        self.emit_text(
            camera,
            Vec2::new(btn_x + 15.0, btn_y + 8.0),
            "Help",
            1.25,
            [0.85, 0.92, 1.0, 1.0],
            white_uv,
        );

        // Optional Town NPC Happiness Button cleanly left of Close
        if show_happiness {
            let (h_pos, h_size) = happiness_dialogue_button_rect(camera.viewport_size.x);
            self.emit_screen_quad(camera, h_pos, h_size, white_uv, [0.38, 0.24, 0.14, 0.95]);
            self.emit_screen_quad(
                camera,
                h_pos,
                Vec2::new(h_size.x, 1.2),
                white_uv,
                [0.95, 0.72, 0.35, 0.95],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(h_pos.x, h_pos.y + h_size.y - 1.2),
                Vec2::new(h_size.x, 1.2),
                white_uv,
                [0.95, 0.72, 0.35, 0.95],
            );
            self.emit_screen_quad(
                camera,
                h_pos,
                Vec2::new(1.2, h_size.y),
                white_uv,
                [0.95, 0.72, 0.35, 0.95],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(h_pos.x + h_size.x - 1.2, h_pos.y),
                Vec2::new(1.2, h_size.y),
                white_uv,
                [0.95, 0.72, 0.35, 0.95],
            );
            self.emit_text(
                camera,
                h_pos + Vec2::new(10.0, 8.0),
                "Happiness",
                1.2,
                [1.0, 0.95, 0.80, 1.0],
                white_uv,
            );
        }

        // Close Button on far right
        let close_pos = Vec2::new(win_x + win_w - 72.0, btn_y);
        let close_size = Vec2::new(60.0, btn_h);
        self.emit_screen_quad(
            camera,
            close_pos,
            close_size,
            white_uv,
            [0.22, 0.22, 0.26, 0.95],
        );
        self.emit_screen_quad(
            camera,
            close_pos,
            Vec2::new(close_size.x, 1.2),
            white_uv,
            [0.65, 0.65, 0.70, 0.9],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(close_pos.x, close_pos.y + close_size.y - 1.2),
            Vec2::new(close_size.x, 1.2),
            white_uv,
            [0.65, 0.65, 0.70, 0.9],
        );
        self.emit_screen_quad(
            camera,
            close_pos,
            Vec2::new(1.2, close_size.y),
            white_uv,
            [0.65, 0.65, 0.70, 0.9],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(close_pos.x + close_size.x - 1.2, close_pos.y),
            Vec2::new(1.2, close_size.y),
            white_uv,
            [0.65, 0.65, 0.70, 0.9],
        );
        self.emit_text(
            camera,
            Vec2::new(close_pos.x + 12.0, close_pos.y + 8.0),
            "Close",
            1.25,
            [0.92, 0.92, 0.95, 1.0],
            white_uv,
        );
    }

    /// Emits the authentic NPC shop grid overlay with price badges in Gold, Silver, and Copper.
    pub fn emit_shop_ui(
        &mut self,
        camera: &Camera2D,
        shop_items: &[terraria_items::prelude::ShopItem],
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let shop_w = 420.0;
        let shop_h = 120.0;
        let shop_x = (camera.viewport_size.x - shop_w) * 0.5;
        let shop_y = 180.0;

        // Container background
        self.emit_screen_quad(
            camera,
            Vec2::new(shop_x, shop_y),
            Vec2::new(shop_w, shop_h),
            white_uv,
            [0.07, 0.09, 0.14, 0.95],
        );

        // Metallic border
        self.emit_screen_quad(
            camera,
            Vec2::new(shop_x, shop_y),
            Vec2::new(shop_w, 2.0),
            white_uv,
            [0.75, 0.65, 0.3, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(shop_x, shop_y + shop_h - 2.0),
            Vec2::new(shop_w, 2.0),
            white_uv,
            [0.75, 0.65, 0.3, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(shop_x, shop_y),
            Vec2::new(2.0, shop_h),
            white_uv,
            [0.75, 0.65, 0.3, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(shop_x + shop_w - 2.0, shop_y),
            Vec2::new(2.0, shop_h),
            white_uv,
            [0.75, 0.65, 0.3, 1.0],
        );

        let slot_w = 42.0;
        let slot_h = 42.0;
        let spacing_x = 48.0;
        let spacing_y = 52.0;

        for (idx, shop_entry) in shop_items.iter().enumerate().take(8) {
            let col = (idx % 4) as f32;
            let row = (idx / 4) as f32;
            let sx = shop_x + 14.0 + col * spacing_x;
            let sy = shop_y + 10.0 + row * spacing_y;
            let spos = Vec2::new(sx, sy);

            // Slot background & border
            self.emit_screen_quad(
                camera,
                spos,
                Vec2::new(slot_w, slot_h),
                white_uv,
                [0.14, 0.17, 0.25, 0.92],
            );
            self.emit_screen_quad(
                camera,
                spos,
                Vec2::new(slot_w, 1.2),
                white_uv,
                [0.45, 0.55, 0.70, 0.85],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(sx, sy + slot_h - 1.2),
                Vec2::new(slot_w, 1.2),
                white_uv,
                [0.45, 0.55, 0.70, 0.85],
            );
            self.emit_screen_quad(
                camera,
                spos,
                Vec2::new(1.2, slot_h),
                white_uv,
                [0.45, 0.55, 0.70, 0.85],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(sx + slot_w - 1.2, sy),
                Vec2::new(1.2, slot_h),
                white_uv,
                [0.45, 0.55, 0.70, 0.85],
            );

            // Item Icon
            let item_id = shop_entry.item.id.0 as u16;
            let (uv, tint, sprite_w, sprite_h) =
                if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                    (
                        r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                        [1.0, 1.0, 1.0, 1.0],
                        r.width as f32,
                        r.height as f32,
                    )
                } else {
                    (white_uv, [0.85, 0.85, 0.35, 1.0], 16.0, 16.0)
                };
            let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                sx + 5.0,
                sy + 5.0,
                slot_w - 10.0,
                slot_h - 10.0,
                sprite_w,
                sprite_h,
            );
            self.emit_screen_quad(camera, Vec2::new(ix, iy), Vec2::new(iw, ih), uv, tint);

            // Coin denomination label & color badge
            let (price_str, coin_tint) = if shop_entry.price_copper >= 10_000 {
                (
                    format!("{}G", shop_entry.price_copper / 10_000),
                    [0.95, 0.85, 0.25, 1.0],
                )
            } else if shop_entry.price_copper >= 100 {
                (
                    format!("{}S", shop_entry.price_copper / 100),
                    [0.85, 0.90, 0.95, 1.0],
                )
            } else {
                (
                    format!("{}C", shop_entry.price_copper),
                    [0.90, 0.60, 0.35, 1.0],
                )
            };
            self.emit_text(
                camera,
                Vec2::new(sx + 4.0, sy + slot_h - 10.0),
                &price_str,
                1.1,
                coin_tint,
                white_uv,
            );
        }
    }

    /// Emits the authentic housing validation feedback banner above a queried room or tile.
    pub fn emit_housing_query_ui(
        &mut self,
        camera: &Camera2D,
        query_pos: TilePos,
        feedback: &str,
        is_suitable: bool,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(
            0,
            0,
            16,
            16,
            self.asset_manager.atlas.width as f32,
            self.asset_manager.atlas.height as f32,
        );
        let world_pos = query_pos.to_world_top_left();
        let screen_pos = camera.world_to_screen(world_pos);

        let text_units: f32 = feedback
            .chars()
            .map(|ch| if ch == ' ' { 4.0 } else { 6.0 })
            .sum();
        let banner_w = (text_units * 1.15 + 40.0)
            .max(240.0)
            .min((camera.viewport_size.x - 16.0).max(1.0));
        let text_scale = ((banner_w - 40.0).max(1.0) / text_units.max(1.0)).min(1.15);
        let banner_h = 28.0;
        let bx = (screen_pos.x - banner_w * 0.5)
            .clamp(8.0, (camera.viewport_size.x - banner_w - 8.0).max(8.0));
        let by =
            (screen_pos.y - 40.0).clamp(8.0, (camera.viewport_size.y - banner_h - 8.0).max(8.0));
        let bpos = Vec2::new(bx, by);

        // Banner background
        self.emit_screen_quad(
            camera,
            bpos,
            Vec2::new(banner_w, banner_h),
            white_uv,
            [0.08, 0.10, 0.15, 0.95],
        );

        let border_tint = if is_suitable {
            [0.25, 0.90, 0.35, 1.0] // Vibrant emerald
        } else {
            [0.95, 0.30, 0.25, 1.0] // Warning crimson
        };

        // Banner border
        self.emit_screen_quad(
            camera,
            bpos,
            Vec2::new(banner_w, 1.5),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bx, by + banner_h - 1.5),
            Vec2::new(banner_w, 1.5),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            bpos,
            Vec2::new(1.5, banner_h),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bx + banner_w - 1.5, by),
            Vec2::new(1.5, banner_h),
            white_uv,
            border_tint,
        );

        // Indicator status icon
        self.emit_screen_quad(
            camera,
            Vec2::new(bx + 8.0, by + 6.0),
            Vec2::new(16.0, 16.0),
            white_uv,
            border_tint,
        );

        // Housing feedback text
        self.emit_text(
            camera,
            Vec2::new(bx + 28.0, by + (banner_h - 7.0 * text_scale) * 0.5),
            feedback,
            text_scale,
            [0.95, 0.95, 0.98, 1.0],
            white_uv,
        );
    }

    /// Emits the authentic Goblin Army / invasion event progress meter in the bottom-right HUD area.
    pub fn emit_invasion_progress_bar(
        &mut self,
        camera: &Camera2D,
        title: &str,
        progress: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let bar_w = 230.0;
        let bar_h = 44.0;
        let bar_x = (camera.viewport_size.x - bar_w - 24.0).max(8.0);
        let bar_y = (camera.viewport_size.y - bar_h - 24.0).max(8.0);
        let bar_pos = Vec2::new(bar_x, bar_y);

        // Container background
        self.emit_screen_quad(
            camera,
            bar_pos,
            Vec2::new(bar_w, bar_h),
            white_uv,
            [0.08, 0.10, 0.16, 0.94],
        );

        // Purple-metallic invasion border
        let border_tint = [0.65, 0.38, 0.85, 1.0];
        self.emit_screen_quad(
            camera,
            bar_pos,
            Vec2::new(bar_w, 2.0),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x, bar_y + bar_h - 2.0),
            Vec2::new(bar_w, 2.0),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            bar_pos,
            Vec2::new(2.0, bar_h),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x + bar_w - 2.0, bar_y),
            Vec2::new(2.0, bar_h),
            white_uv,
            border_tint,
        );

        // Title and percentage text
        let pct = (progress.clamp(0.0, 1.0) * 100.0).round() as i32;
        let pct_str = format!("{}%", pct);
        self.emit_text(
            camera,
            Vec2::new(bar_x + 10.0, bar_y + 6.0),
            title,
            1.15,
            [0.95, 0.92, 0.98, 1.0],
            white_uv,
        );
        let pct_w = pct_str.len() as f32 * 6.0 * 1.15;
        self.emit_text(
            camera,
            Vec2::new(bar_x + bar_w - pct_w - 10.0, bar_y + 6.0),
            &pct_str,
            1.15,
            [0.85, 0.75, 1.0, 1.0],
            white_uv,
        );

        // Inner progress track background
        let track_x = bar_x + 10.0;
        let track_y = bar_y + 22.0;
        let track_w = bar_w - 20.0;
        let track_h = 14.0;
        self.emit_screen_quad(
            camera,
            Vec2::new(track_x, track_y),
            Vec2::new(track_w, track_h),
            white_uv,
            [0.12, 0.14, 0.20, 0.95],
        );

        // Progress fill
        let fill_w = track_w * progress.clamp(0.0, 1.0);
        if fill_w > 0.0 {
            self.emit_screen_quad(
                camera,
                Vec2::new(track_x, track_y),
                Vec2::new(fill_w, track_h),
                white_uv,
                [0.72, 0.28, 0.88, 1.0],
            );
            // Highlight shine strip on top half
            self.emit_screen_quad(
                camera,
                Vec2::new(track_x, track_y),
                Vec2::new(fill_w, 3.0),
                white_uv,
                [0.90, 0.60, 1.0, 0.85],
            );
        }

        // Inner track border
        let track_border = [0.35, 0.25, 0.45, 0.90];
        self.emit_screen_quad(
            camera,
            Vec2::new(track_x, track_y),
            Vec2::new(track_w, 1.0),
            white_uv,
            track_border,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(track_x, track_y + track_h - 1.0),
            Vec2::new(track_w, 1.0),
            white_uv,
            track_border,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(track_x, track_y),
            Vec2::new(1.0, track_h),
            white_uv,
            track_border,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(track_x + track_w - 1.0, track_y),
            Vec2::new(1.0, track_h),
            white_uv,
            track_border,
        );
    }

    fn emit_reforge_ui(
        &mut self,
        camera: &Camera2D,
        view: ReforgeView<'_>,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let (panel_pos, panel_size) = Self::reforge_panel_rect(camera.viewport_size.x);
        let (panel_x, panel_y) = (panel_pos.x, panel_pos.y);
        let (panel_w, panel_h) = (panel_size.x, panel_size.y);

        // Container background
        self.emit_screen_quad(
            camera,
            panel_pos,
            Vec2::new(panel_w, panel_h),
            white_uv,
            [0.08, 0.10, 0.16, 0.94],
        );

        // Golden metallic border
        let border_tint = [0.85, 0.72, 0.25, 1.0];
        self.emit_screen_quad(
            camera,
            panel_pos,
            Vec2::new(panel_w, 2.0),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x, panel_y + panel_h - 2.0),
            Vec2::new(panel_w, 2.0),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            panel_pos,
            Vec2::new(2.0, panel_h),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x + panel_w - 2.0, panel_y),
            Vec2::new(2.0, panel_h),
            white_uv,
            border_tint,
        );

        // Reforge header banner
        let header_pos = Vec2::new(panel_x + 10.0, panel_y + 8.0);
        self.emit_screen_quad(
            camera,
            header_pos,
            Vec2::new(120.0, 16.0),
            white_uv,
            [0.18, 0.22, 0.32, 0.95],
        );
        self.emit_screen_quad(
            camera,
            header_pos,
            Vec2::new(3.0, 16.0),
            white_uv,
            [0.95, 0.80, 0.25, 1.0],
        );
        self.emit_text(
            camera,
            Vec2::new(header_pos.x + 8.0, header_pos.y + 3.0),
            "Reforge",
            1.2,
            [1.0, 0.92, 0.45, 1.0],
            white_uv,
        );

        // Reforge item slot
        let slot_x = panel_x + 12.0;
        let slot_y = panel_y + 32.0;
        let slot_w = 46.0;
        let slot_h = 46.0;
        let slot_pos = Vec2::new(slot_x, slot_y);

        // Slot background & border
        self.emit_screen_quad(
            camera,
            slot_pos,
            Vec2::new(slot_w, slot_h),
            white_uv,
            [0.14, 0.17, 0.25, 0.92],
        );
        let slot_border = [0.45, 0.55, 0.70, 0.85];
        self.emit_screen_quad(
            camera,
            slot_pos,
            Vec2::new(slot_w, 1.5),
            white_uv,
            slot_border,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(slot_x, slot_y + slot_h - 1.5),
            Vec2::new(slot_w, 1.5),
            white_uv,
            slot_border,
        );
        self.emit_screen_quad(
            camera,
            slot_pos,
            Vec2::new(1.5, slot_h),
            white_uv,
            slot_border,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(slot_x + slot_w - 1.5, slot_y),
            Vec2::new(1.5, slot_h),
            white_uv,
            slot_border,
        );

        if !view.item.is_empty() {
            let it = view.item;
            let item_id = it.id.0 as u16;
            let (uv, tint, sprite_w, sprite_h) =
                if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                    (
                        r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                        [1.0, 1.0, 1.0, 1.0],
                        r.width as f32,
                        r.height as f32,
                    )
                } else {
                    (white_uv, [0.85, 0.85, 0.35, 1.0], 16.0, 16.0)
                };
            let (ix, iy, iw, ih) =
                Self::fit_aspect_rect(slot_x + 7.0, slot_y + 7.0, 32.0, 32.0, sprite_w, sprite_h);
            self.emit_screen_quad(camera, Vec2::new(ix, iy), Vec2::new(iw, ih), uv, tint);

            // Display item name with prefix formatting
            let prefix = terraria_items::prelude::ItemPrefix::from_u8(it.prefix);
            let prefix_name = prefix.map_or("", |p| p.name());
            let fallback_name = format!("Item #{}", it.id.0);
            let base_name = view.item_name.unwrap_or(&fallback_name);
            let full_name = if !prefix_name.is_empty() {
                format!("{} {}", prefix_name, base_name)
            } else {
                base_name.to_string()
            };

            let base_rare = hud_item_registry().get(it.id).map_or(0, |def| def.rare);
            let effective_rare = effective_item_rarity(base_rare, it.prefix);
            let name_tint = rarity_color_animated(effective_rare, self.animation_time);

            self.emit_text(
                camera,
                Vec2::new(panel_x + 68.0, panel_y + 36.0),
                &full_name,
                1.15,
                name_tint,
                white_uv,
            );
        } else {
            // Placeholder text when slot is empty
            self.emit_text(
                camera,
                Vec2::new(panel_x + 68.0, panel_y + 38.0),
                "No item selected",
                1.05,
                [0.60, 0.65, 0.72, 0.75],
                white_uv,
            );
        }

        // Reforge Action Button
        let (btn_pos, btn_size) = Self::reforge_button_rect(camera.viewport_size.x);
        let (btn_x, btn_y) = (btn_pos.x, btn_pos.y);
        let (btn_w, btn_h) = (btn_size.x, btn_size.y);

        let (btn_bg, btn_border, btn_text_tint) = if view.affordable {
            (
                [0.18, 0.38, 0.22, 0.95],
                [0.35, 0.85, 0.45, 1.0],
                [1.0, 0.95, 0.50, 1.0],
            )
        } else {
            (
                [0.16, 0.18, 0.22, 0.75],
                [0.32, 0.36, 0.44, 0.60],
                [0.55, 0.58, 0.62, 0.70],
            )
        };

        self.emit_screen_quad(camera, btn_pos, Vec2::new(btn_w, btn_h), white_uv, btn_bg);
        self.emit_screen_quad(camera, btn_pos, Vec2::new(btn_w, 1.2), white_uv, btn_border);
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x, btn_y + btn_h - 1.2),
            Vec2::new(btn_w, 1.2),
            white_uv,
            btn_border,
        );
        self.emit_screen_quad(camera, btn_pos, Vec2::new(1.2, btn_h), white_uv, btn_border);
        self.emit_screen_quad(
            camera,
            Vec2::new(btn_x + btn_w - 1.2, btn_y),
            Vec2::new(1.2, btn_h),
            white_uv,
            btn_border,
        );

        let btn_label = "Reforge";
        let label_w = btn_label.len() as f32 * 6.0 * 1.1;
        self.emit_text(
            camera,
            Vec2::new(btn_x + (btn_w - label_w) * 0.5, btn_y + 5.0),
            btn_label,
            1.1,
            btn_text_tint,
            white_uv,
        );

        // Reforge cost breakdown (Platinum, Gold, Silver, Copper)
        if let Some(reforge_cost_copper) = view.cost {
            let plat = reforge_cost_copper / 1_000_000;
            let gold = (reforge_cost_copper % 1_000_000) / 10_000;
            let silver = (reforge_cost_copper % 10_000) / 100;
            let copper = reforge_cost_copper % 100;

            let mut cost_x = btn_x + btn_w + 12.0;
            let cost_y = btn_y + 6.0;

            if plat > 0 {
                let p_str = format!("{}P", plat);
                self.emit_text(
                    camera,
                    Vec2::new(cost_x, cost_y),
                    &p_str,
                    1.1,
                    [0.85, 0.90, 0.98, 1.0],
                    white_uv,
                );
                cost_x += p_str.len() as f32 * 6.0 * 1.1 + 6.0;
            }
            if gold > 0 {
                let g_str = format!("{}G", gold);
                self.emit_text(
                    camera,
                    Vec2::new(cost_x, cost_y),
                    &g_str,
                    1.1,
                    [0.95, 0.85, 0.25, 1.0],
                    white_uv,
                );
                cost_x += g_str.len() as f32 * 6.0 * 1.1 + 6.0;
            }
            if silver > 0 {
                let s_str = format!("{}S", silver);
                self.emit_text(
                    camera,
                    Vec2::new(cost_x, cost_y),
                    &s_str,
                    1.1,
                    [0.85, 0.90, 0.95, 1.0],
                    white_uv,
                );
                cost_x += s_str.len() as f32 * 6.0 * 1.1 + 6.0;
            }
            if copper > 0 || (plat == 0 && gold == 0 && silver == 0) {
                let c_str = format!("{}C", copper);
                self.emit_text(
                    camera,
                    Vec2::new(cost_x, cost_y),
                    &c_str,
                    1.1,
                    [0.90, 0.60, 0.35, 1.0],
                    white_uv,
                );
            }
        }
        let message = match (view.item.is_empty(), view.cost, view.affordable) {
            (true, _, _) | (_, Some(_), true) => "Select an item in the hotbar.",
            (_, None, _) => "This item cannot be reforged.",
            (_, Some(_), false) => "Not enough coins.",
        };
        self.emit_text(
            camera,
            panel_pos + Vec2::new(12.0, 96.0),
            message,
            1.1,
            [0.85, 0.88, 0.97, 1.0],
            white_uv,
        );
    }

    /// Town dialogue's Reforge button follows the Tinkerer's Shop button.
    pub fn reforge_dialogue_button_rect(viewport_width: f32) -> (Vec2, Vec2) {
        (
            Vec2::new((viewport_width - 420.0) * 0.5 + 87.0, 138.0),
            Vec2::new(65.0, 24.0),
        )
    }

    /// Returns the screen-space `(top_left, size)` rectangle of the Town NPC `"Happiness"` button.
    pub fn happiness_dialogue_button_rect(viewport_width: f32) -> (Vec2, Vec2) {
        happiness_dialogue_button_rect(viewport_width)
    }

    pub fn reforge_panel_rect(viewport_width: f32) -> (Vec2, Vec2) {
        (
            Vec2::new((viewport_width - 420.0) * 0.5, 180.0),
            Vec2::new(420.0, 116.0),
        )
    }

    pub fn reforge_button_rect(viewport_width: f32) -> (Vec2, Vec2) {
        let (pos, _) = Self::reforge_panel_rect(viewport_width);
        (pos + Vec2::new(68.0, 60.0), Vec2::new(80.0, 24.0))
    }

    /// Emits authentic Slime Rain weather particles drifting diagonally downwards across the screen.
    pub fn emit_slime_rain_vfx(
        &mut self,
        camera: &Camera2D,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let slime_uv = self
            .asset_manager
            .get_npc_atlas_rect(1)
            .map(|r| r.sub_uv(0, 0, 32, 26, atlas_w, atlas_h))
            .unwrap_or(white_uv);

        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        let num_slimes = 28;

        for i in 0..num_slimes {
            let seed = (i as f32 * 137.5) % 1000.0;
            let speed_y = 120.0 + (seed % 80.0);
            let drift_x = (seed % 40.0) - 20.0;

            let y = ((self.animation_time * speed_y + seed * 7.0) % (vh + 60.0)) - 30.0;
            let x = ((seed * 19.0 + self.animation_time * drift_x) % (vw + 80.0)) - 40.0;
            let size = Vec2::new(20.0, 16.0) * (0.65 + (seed % 30.0) / 60.0);

            // Varied slime colors: Blue, Green, Purple
            let tint = match i % 3 {
                0 => [0.25, 0.55, 0.95, 0.75], // Blue slime
                1 => [0.35, 0.85, 0.35, 0.75], // Green slime
                _ => [0.75, 0.30, 0.85, 0.75], // Purple slime
            };

            self.emit_screen_quad(camera, Vec2::new(x, y), size, slime_uv, tint);
        }
    }

    /// Emits dense snow flurry blizzard streaks and shadowy insanity vignette during Deerclops encounter.
    pub fn emit_deerclops_blizzard_vfx(
        &mut self,
        camera: &Camera2D,
        intensity: f32,
        white_rect: AtlasRect,
        atlas_w: f32,
        atlas_h: f32,
    ) {
        if intensity <= 0.01 {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;

        // 1. Swirling fast diagonal blizzard streaks
        let num_flakes = (40.0 * intensity.clamp(0.2, 1.0)) as usize;
        for i in 0..num_flakes {
            let seed = (i as f32 * 83.17) % 500.0;
            let speed_x = 220.0 + (seed % 100.0);
            let speed_y = 180.0 + (seed % 60.0);

            let x = ((self.animation_time * speed_x + seed * 13.0) % (vw + 100.0)) - 50.0;
            let y = ((self.animation_time * speed_y + seed * 9.0) % (vh + 80.0)) - 40.0;
            let flake_w = 4.0 + (seed % 6.0);
            let flake_h = 2.0;

            let alpha = (0.35 + (seed % 30.0) / 100.0) * intensity;
            self.emit_screen_quad(
                camera,
                Vec2::new(x, y),
                Vec2::new(flake_w, flake_h),
                white_uv,
                [0.92, 0.95, 1.0, alpha],
            );
        }

        // 2. Insanity shadowy vignette creeping in at viewport borders
        let border_thickness = 40.0 * intensity;
        let insanity_tint = [0.25, 0.12, 0.35, 0.40 * intensity];
        // Top edge
        self.emit_screen_quad(
            camera,
            Vec2::ZERO,
            Vec2::new(vw, border_thickness),
            white_uv,
            insanity_tint,
        );
        // Bottom edge
        self.emit_screen_quad(
            camera,
            Vec2::new(0.0, vh - border_thickness),
            Vec2::new(vw, border_thickness),
            white_uv,
            insanity_tint,
        );
        // Left edge
        self.emit_screen_quad(
            camera,
            Vec2::ZERO,
            Vec2::new(border_thickness, vh),
            white_uv,
            insanity_tint,
        );
        // Right edge
        self.emit_screen_quad(
            camera,
            Vec2::new(vw - border_thickness, 0.0),
            Vec2::new(border_thickness, vh),
            white_uv,
            insanity_tint,
        );
    }

    /// Emits atmospheric Blood Moon crimson haze and vignette overlay.
    pub fn emit_blood_moon_vfx(
        &mut self,
        camera: &Camera2D,
        intensity: f32,
        white_rect: AtlasRect,
        atlas_w: f32,
        atlas_h: f32,
    ) {
        if intensity <= 0.01 {
            return;
        }
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;

        // Subtle ominous crimson wash across viewport
        let haze_tint = [0.85, 0.10, 0.15, 0.12 * intensity];
        self.emit_screen_quad(camera, Vec2::ZERO, Vec2::new(vw, vh), white_uv, haze_tint);

        // Dark crimson border vignette
        let border_t = 30.0 * intensity;
        let border_tint = [0.60, 0.05, 0.10, 0.28 * intensity];
        self.emit_screen_quad(
            camera,
            Vec2::ZERO,
            Vec2::new(vw, border_t),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(0.0, vh - border_t),
            Vec2::new(vw, border_t),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::ZERO,
            Vec2::new(border_t, vh),
            white_uv,
            border_tint,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(vw - border_t, 0.0),
            Vec2::new(border_t, vh),
            white_uv,
            border_tint,
        );
    }

    /// Renders a full-stat Terraria 1.4.5.0 rarity-colored tooltip box near the hovered slot cursor.
    fn emit_item_tooltip(
        &mut self,
        camera: &Camera2D,
        cursor: Vec2,
        item: terraria_items::prelude::Item,
        white_uv: [f32; 4],
    ) {
        if item.is_empty() {
            return;
        }
        let Ok(item_id_u16) = u16::try_from(item.id.0) else {
            return;
        };
        let mut lines =
            format_item_tooltip_lines(item_id_u16, item.prefix, item.stack.max(1) as u32, false);
        if lines.is_empty() {
            return;
        }
        let base_rare = terraria_items::full_catalog::lookup_catalog_item(item_id_u16)
            .map_or(0, |row| i32::from(row.rare));
        let eff_rare = effective_item_rarity(base_rare, item.prefix);
        let title_color = rarity_color_animated(eff_rare, self.animation_time);
        lines[0].1 = title_color;

        let title_scale = 1.15;
        let body_scale = 1.0;
        let line_width = |s: &str, scale: f32| -> f32 {
            s.chars()
                .map(|ch| if ch == ' ' { 4.0 } else { 6.0 })
                .sum::<f32>()
                * scale
        };
        let max_w = lines
            .iter()
            .enumerate()
            .map(|(idx, (text, _))| {
                line_width(text, if idx == 0 { title_scale } else { body_scale })
            })
            .fold(92.0_f32, f32::max);
        let box_w = max_w + 18.0;
        let body_lines = lines.len().saturating_sub(1);
        let box_h = 10.0 + 16.0 + (body_lines as f32) * 13.5 + 4.0;

        let vw = camera.viewport_size.x;
        let vh = camera.viewport_size.y;
        let bx = (cursor.x + 16.0).clamp(8.0, (vw - box_w - 8.0).max(8.0));
        let by = (cursor.y + 16.0).clamp(8.0, (vh - box_h - 8.0).max(8.0));
        let bpos = Vec2::new(bx, by);

        // Dark translucent tooltip panel with crisp border and rarity accent top bar
        self.emit_screen_quad(
            camera,
            bpos,
            Vec2::new(box_w, box_h),
            white_uv,
            [0.05, 0.07, 0.14, 0.94],
        );
        let border = [0.24, 0.30, 0.45, 0.85];
        self.emit_screen_quad(
            camera,
            Vec2::new(bx, by + box_h - 1.0),
            Vec2::new(box_w, 1.0),
            white_uv,
            border,
        );
        self.emit_screen_quad(camera, bpos, Vec2::new(1.0, box_h), white_uv, border);
        self.emit_screen_quad(
            camera,
            Vec2::new(bx + box_w - 1.0, by),
            Vec2::new(1.0, box_h),
            white_uv,
            border,
        );
        self.emit_screen_quad(
            camera,
            bpos,
            Vec2::new(box_w, 2.0),
            white_uv,
            [title_color[0], title_color[1], title_color[2], 0.92],
        );

        let mut y = by + 7.0;
        for (idx, (text, color)) in lines.iter().enumerate() {
            let scale = if idx == 0 { title_scale } else { body_scale };
            self.emit_text(
                camera,
                Vec2::new(bx + 9.0, y),
                text,
                scale,
                *color,
                white_uv,
            );
            y += if idx == 0 { 16.0 } else { 13.5 };
        }
    }

    /// Dynamically resizes GPU vertex and index buffers when batch sizes exceed current capacity.
    fn ensure_buffer_capacity(&mut self, required_vertices: usize, required_indices: usize) {
        let mut realloc_vertices = false;
        let mut realloc_indices = false;

        while self.vertex_capacity < required_vertices {
            self.vertex_capacity = (self.vertex_capacity * 2).max(Self::INITIAL_VERTEX_CAPACITY);
            realloc_vertices = true;
        }

        while self.index_capacity < required_indices {
            self.index_capacity = (self.index_capacity * 2).max(Self::INITIAL_INDEX_CAPACITY);
            realloc_indices = true;
        }

        if realloc_vertices {
            self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Dynamic Vertex Buffer (Resized)"),
                size: (self.vertex_capacity * std::mem::size_of::<Vertex2D>())
                    as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        if realloc_indices {
            self.index_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Dynamic Index Buffer (Resized)"),
                size: (self.index_capacity * std::mem::size_of::<u32>()) as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
    }
}

/// Computes smooth 4-corner `[tl, tr, br, bl]` RGB light levels for a tile using authentic
/// Terraria "Color" lighting interpolation.
///
/// - When `illuminant` is `true` (Illuminant Paint / Coating), returns fullbright `[[1.0, 1.0, 1.0]; 4]`.
/// - Otherwise, averages the 4 neighboring [`LightMap`] cells touching each vertex
///   (e.g. top-left averages `(x-1, y-1)`, `(x, y-1)`, `(x-1, y)`, `(x, y)`) and blends
///   `0.5 * center + 0.5 * corner_avg` so sharp dark/bright cave contrast remains crisp while
///   blocky stair-step shadow boundaries smooth out seamlessly.
#[inline]
pub fn compute_tile_corner_lights(
    light_map: &LightMap,
    pos: TilePos,
    illuminant: bool,
) -> [[f32; 3]; 4] {
    if illuminant {
        return [[1.0, 1.0, 1.0]; 4];
    }
    let sample = |dx: i32, dy: i32| light_map.get(TilePos::new(pos.x + dx, pos.y + dy));
    let l_c = sample(0, 0);
    let l_l = sample(-1, 0);
    let l_r = sample(1, 0);
    let l_u = sample(0, -1);
    let l_d = sample(0, 1);
    let l_tl = sample(-1, -1);
    let l_tr = sample(1, -1);
    let l_bl = sample(-1, 1);
    let l_br = sample(1, 1);

    let blend_corner = |a: LightColor, b: LightColor, c_adj: LightColor| -> [f32; 3] {
        let avg_r = (a.r + b.r + c_adj.r + l_c.r) * 0.25;
        let avg_g = (a.g + b.g + c_adj.g + l_c.g) * 0.25;
        let avg_b = (a.b + b.b + c_adj.b + l_c.b) * 0.25;
        [
            (0.5 * l_c.r + 0.5 * avg_r).clamp(0.0, 1.0),
            (0.5 * l_c.g + 0.5 * avg_g).clamp(0.0, 1.0),
            (0.5 * l_c.b + 0.5 * avg_b).clamp(0.0, 1.0),
        ]
    };

    [
        blend_corner(l_tl, l_u, l_l), // Top-Left
        blend_corner(l_u, l_tr, l_r), // Top-Right
        blend_corner(l_r, l_d, l_br), // Bottom-Right
        blend_corner(l_l, l_bl, l_d), // Bottom-Left
    ]
}

/// Computes progressive 4-stage mining crack index (`Some(0..=3)`) from normalized tile damage
/// progress (`0.0..=1.0`), returning `None` when `damage_progress <= 0.01` (or `NaN`).
#[inline]
pub const fn mining_crack_stage(damage_progress: f32) -> Option<u8> {
    if damage_progress.is_nan() || damage_progress <= 0.01 {
        None
    } else if damage_progress < 0.25 {
        Some(0)
    } else if damage_progress < 0.50 {
        Some(1)
    } else if damage_progress < 0.75 {
        Some(2)
    } else {
        Some(3)
    }
}

/// Returns the screen-space `(top_left, size)` rectangle of the Town NPC `"Happiness"` button
/// inside the NPC dialogue window (placed cleanly left of `"Close"` with zero overlap against
/// Shop, Heal, Curse, Reforge, Help, or Close buttons).
#[inline]
pub fn happiness_dialogue_button_rect(viewport_w: f32) -> (Vec2, Vec2) {
    let win_x = (viewport_w - 420.0) * 0.5;
    (Vec2::new(win_x + 254.0, 138.0), Vec2::new(86.0, 24.0))
}

/// Computes smooth 4-corner `[tl, tr, br, bl]` RGBA vertex colors for a tile or wall using
/// [`compute_tile_corner_lights`] multiplied cleanly by `base_tint` (preserving paint & alpha).
#[inline]
fn smooth_tile_corner_colors(
    lm: &LightMap,
    pos: TilePos,
    base_tint: [f32; 4],
    illuminant: bool,
    scale: f32,
    min_light: f32,
) -> [[f32; 4]; 4] {
    let corner_lights = compute_tile_corner_lights(lm, pos, illuminant);
    let effective_scale = if illuminant { 1.0 } else { scale };
    let effective_min = if illuminant { 1.0 } else { min_light };
    corner_lights.map(|rgb| {
        [
            base_tint[0] * (rgb[0] * effective_scale).clamp(effective_min, 1.0),
            base_tint[1] * (rgb[1] * effective_scale).clamp(effective_min, 1.0),
            base_tint[2] * (rgb[2] * effective_scale).clamp(effective_min, 1.0),
            base_tint[3],
        ]
    })
}

fn map_tile_color(world: &WorldMap, map: &Minimap, x: i32, y: i32) -> Option<[f32; 4]> {
    if !map.explored(x, y) {
        return None;
    }
    let tile = world.get_tile(TilePos::new(x, y))?;
    let color = if tile.is_active() {
        get_tile_color(terraria_core::ids::TileId(tile.tile_id), x, y, 0.0)
    } else if tile.liquid_amount > 0 {
        [0.1, 0.3, 0.8, 1.0]
    } else if tile.wall_id > 0 {
        get_wall_color(WallId(tile.wall_id))
    } else {
        [0.3, 0.45, 0.85, 1.0]
    };
    Some(color)
}

/// Resolves Terraria paint tint (`[r, g, b]` in `0.0..=1.0`) and fullbright flag for a tile or wall.
///
/// Returns `None` when Echo Coating hides the tile/wall (`invisible && !echo_sight`).
/// Fast-paths immediately when `paint_id == 0 && !invisible && !fullbright`.
#[inline]
pub(crate) fn resolve_paint_and_coating(
    paint_id: u8,
    invisible: bool,
    fullbright: bool,
    echo_sight: bool,
) -> Option<([f32; 3], bool)> {
    if paint_id == 0 && !invisible && !fullbright {
        return Some(([1.0, 1.0, 1.0], false));
    }
    let (painted_rgba, effective_light) = crate::paint::apply_paint_and_coatings(
        [255, 255, 255, 255],
        [0.0, 0.0, 0.0],
        paint_id,
        invisible,
        fullbright,
        echo_sight,
    )?;
    let tint = [
        f32::from(painted_rgba[0]) / 255.0,
        f32::from(painted_rgba[1]) / 255.0,
        f32::from(painted_rgba[2]) / 255.0,
    ];
    let is_fullbright = fullbright
        || crate::paint::is_illuminant_paint(paint_id)
        || (effective_light[0] >= 1.0 && effective_light[1] >= 1.0 && effective_light[2] >= 1.0);
    Some((tint, is_fullbright))
}

/// Computes total life heart icons shown in the HUD (`5..=20`).
#[inline]
pub(crate) fn total_heart_slots(max_hp: i32) -> i32 {
    (max_hp / 20).clamp(5, 20)
}

/// Computes how many of the 20 life hearts are Life Fruit golden hearts (`0..=20`).
/// Each 5 max HP above 400 replaces one red heart with a golden heart.
#[inline]
pub(crate) fn golden_heart_count(max_hp: i32) -> i32 {
    ((max_hp - 400).max(0) / 5).min(20)
}

/// Computes the number of visible oxygen bubbles (`0..=10`) and the fractional fill (`0.0..=1.0`)
/// of the leading bubble for a `(breath, breath_max)` pair.
///
/// Returns `(0, 0.0)` when breath is full (`breath >= breath_max`), depleted (`breath <= 0`),
/// or `breath_max <= 0`.
#[inline]
pub(crate) fn breath_bubble_count(breath: i32, breath_max: i32) -> (usize, f32) {
    if breath_max <= 0 || breath >= breath_max {
        return (0, 0.0);
    }
    let clamped = breath.clamp(0, breath_max);
    if clamped == 0 {
        return (0, 0.0);
    }
    let exact = (clamped as f32 / breath_max as f32) * 10.0;
    let count = (exact.ceil() as usize).clamp(1, 10);
    let partial = (exact - (count - 1) as f32).clamp(0.15, 1.0);
    (count, partial)
}

/// Formats a 60 Hz buff duration in ticks into Terraria's compact HUD label (`"1h"`, `"5m"`, `"30s"`).
pub(crate) fn format_buff_duration(ticks: u32) -> String {
    let seconds = ticks.div_ceil(60);
    if seconds >= 3600 {
        format!("{}h", seconds / 3600)
    } else if seconds >= 60 {
        format!("{}m", seconds / 60)
    } else {
        format!("{seconds}s")
    }
}

/// Selects up to 8 most-recent non-expired announcements in bottom-to-top display order (newest first).
pub(crate) fn select_visible_announcements(
    lines: &[crate::combat_text::ChatLine],
) -> Vec<&crate::combat_text::ChatLine> {
    lines
        .iter()
        .rev()
        .filter(|l| l.life_ticks > 0 && !l.text.is_empty())
        .take(8)
        .collect()
}

/// Resolves the `(cell_width, cell_height)` in pixels for a single cell of `tile_id` at `frame_y`.
///
/// Queries [`terraria_world::tile_object_catalog::lookup_tile_object`] for multi-tile `coord_width`
/// (defaulting to `16px`) while preserving Terraria's `18px` tall cells for Tiles `13` and `26`.
#[inline]
pub fn multi_tile_cell_size(tile_id: u16, frame_y: i16) -> (u32, u32) {
    let cell_w = terraria_world::tile_object_catalog::lookup_tile_object(tile_id)
        .map_or(16u32, |obj| u32::from(obj.coord_width).max(1));
    let cell_h = match tile_id {
        26 if frame_y >= 18 => 18u32,
        13 => 18u32,
        _ => 16u32,
    };
    (cell_w, cell_h)
}

/// Computes the exact atlas UV rectangle `[u0, v0, u1, v1]` for a tile cell `(frame_x, frame_y)`.
///
/// - Standalone `<= 18x18` single-cell fallback textures are sampled unclipped so procedural
///   16x16 fallback tiles are never distorted when multi-tile `frame_x/frame_y` offsets are non-zero.
/// - Multi-cell spritesheets (`width > 18 || height > 18`) inspect
///   [`terraria_world::tile_framing::is_frame_important`] and
///   [`terraria_world::tile_object_catalog::lookup_tile_object`] and slice
///   `(frame_x.max(0), frame_y.max(0), coord_width, cell_h)` clamped safely within the atlas entry.
#[inline]
pub fn compute_multi_tile_uv_rect(
    atlas_rect: AtlasRect,
    tile_id: u16,
    frame_x: i16,
    frame_y: i16,
    atlas_w: f32,
    atlas_h: f32,
) -> [f32; 4] {
    if atlas_rect.width <= 18 && atlas_rect.height <= 18 {
        let w = atlas_rect.width.clamp(1, 16);
        let h = atlas_rect.height.clamp(1, 16);
        return atlas_rect.sub_uv(0, 0, w, h, atlas_w, atlas_h);
    }

    let (cell_w, cell_h) = if is_frame_important(tile_id) {
        multi_tile_cell_size(tile_id, frame_y)
    } else {
        (16u32, 16u32)
    };
    let sx = i32::from(frame_x).max(0);
    let sy = i32::from(frame_y).max(0);
    atlas_rect.sub_uv(sx, sy, cell_w, cell_h, atlas_w, atlas_h)
}

/// Maps negative Terraria NPC netIDs (e.g., Green Slime `-3`, Zombie variants, Demon Eye variants)
/// back to their shared base `NPC_{id}` sprite sheet ID.
#[inline]
pub const fn resolve_npc_base_sprite_id(npc_type: i16) -> i16 {
    if npc_type >= 0 {
        return npc_type;
    }
    match npc_type {
        -10..=-1 | -15..=-11 | -25..=-24 => 1,
        -45..=-26 => 3,
        -55..=-46 => 2,
        -65..=-56 => 42,
        _ => 1,
    }
}

/// Computes the exact vertical spritesheet UV slice `[u0, v0, u1, v1]` and unscaled frame size
/// `(sprite_w, frame_pixel_h)` for an animated NPC using [`terraria_entities::sprite_frames::npc_sprite_frame_count`].
///
/// - Skips vertical slicing when `frame_count > 1` and the atlas entry is a tiny 1-frame fallback
///   (`height <= 24` or `< 6px` per sliced frame) so fallback icons are never vertically crushed.
/// - Mirrors horizontally (`u0 <-> u1`) when `facing_right` is `true` (retail Terraria NPC sheets
///   face left by default).
#[inline]
pub fn compute_npc_sprite_frame_slice(
    atlas_rect: AtlasRect,
    npc_type: i16,
    anim_frame: u8,
    facing_right: bool,
    atlas_w: f32,
    atlas_h: f32,
) -> ([f32; 4], Vec2) {
    let frame_count =
        u32::from(terraria_entities::sprite_frames::npc_sprite_frame_count(npc_type).max(1));
    let skip_slice =
        frame_count > 1 && (atlas_rect.height <= 24 || atlas_rect.height / frame_count < 6);
    let (frame_y, frame_h) = if skip_slice || frame_count <= 1 {
        (0u32, atlas_rect.height.max(1))
    } else {
        let frame_idx = u32::from(anim_frame) % frame_count;
        let fh = (atlas_rect.height / frame_count).max(1);
        let fy = (frame_idx * fh).min(atlas_rect.height.saturating_sub(fh));
        (fy, fh)
    };

    let mut uv = atlas_rect.sub_uv(
        0,
        frame_y as i32,
        atlas_rect.width.max(1),
        frame_h,
        atlas_w,
        atlas_h,
    );
    if facing_right {
        uv.swap(0, 2);
    }
    (uv, Vec2::new(atlas_rect.width as f32, frame_h as f32))
}

/// Computes the exact vertical spritesheet UV slice `[u0, v0, u1, v1]` and frame dimensions
/// `(sprite_w, frame_pixel_h)` for a projectile using
/// [`terraria_entities::sprite_frames::proj_sprite_frame_count`].
///
/// Skips vertical slicing when the atlas entry is a compact 1-frame fallback (`height <= 24` or
/// `< 4px` per frame when `frame_count > 1`).
#[inline]
pub fn compute_projectile_sprite_frame_slice(
    atlas_rect: AtlasRect,
    proj_type: i16,
    anim_frame: u8,
    atlas_w: f32,
    atlas_h: f32,
) -> ([f32; 4], Vec2) {
    let frame_count =
        u32::from(terraria_entities::sprite_frames::proj_sprite_frame_count(proj_type).max(1));
    let skip_slice =
        frame_count <= 1 || atlas_rect.height <= 24 || atlas_rect.height / frame_count < 4;
    let (frame_y, frame_h) = if skip_slice {
        (0u32, atlas_rect.height.max(1))
    } else {
        let frame_idx = u32::from(anim_frame) % frame_count;
        let fh = (atlas_rect.height / frame_count).max(1);
        let fy = (frame_idx * fh).min(atlas_rect.height.saturating_sub(fh));
        (fy, fh)
    };
    let uv = atlas_rect.sub_uv(
        0,
        frame_y as i32,
        atlas_rect.width.max(1),
        frame_h,
        atlas_w,
        atlas_h,
    );
    (uv, Vec2::new(atlas_rect.width as f32, frame_h as f32))
}

/// Computes the rendered rotation angle (radians) for a projectile sprite.
///
/// Arrows and grappling hooks add `+FRAC_PI_2` because retail Terraria sprites point upward;
/// other projectiles use `explicit_rotation` when set or align smoothly along `velocity.y.atan2(velocity.x)`.
#[inline]
pub fn compute_projectile_rotation(proj_id: u16, explicit_rotation: f32, velocity: Vec2) -> f32 {
    let needs_upward_offset = matches!(
        proj_id,
        1 | 2 | 4 | 5 | 13 | 20 | 27 | 122 | 123 | 124 | 230 | 235 | 236 | 245
    );
    let base_angle = if explicit_rotation.abs() > 1e-4 {
        explicit_rotation
    } else if velocity.length_squared() > 1e-4 {
        velocity.y.atan2(velocity.x)
    } else {
        0.0
    };
    if needs_upward_offset {
        base_angle + std::f32::consts::FRAC_PI_2
    } else {
        base_angle
    }
}

/// Computes the linear fade-out alpha in `0.0..=1.0` for a physics [`terraria_entities::manager::GorePiece`]
/// over its final 60 ticks, modulated by `base_alpha`.
#[inline]
pub fn gore_fade_alpha(life_ticks: u16, base_alpha: u8) -> f32 {
    let fade = (f32::from(life_ticks) / 60.0).clamp(0.0, 1.0);
    fade * (f32::from(base_alpha) / 255.0)
}

/// Resolved tile mesh geometry for full blocks, half-blocks, and all 4 Terraria slope orientations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileSlopeGeometry {
    Quad {
        top_left: Vec2,
        size: Vec2,
        uv: [f32; 4],
        colors: [[f32; 4]; 4],
    },
    Triangle {
        positions: [Vec2; 3],
        uvs: [[f32; 2]; 3],
        colors: [[f32; 4]; 3],
    },
}

/// Computes authentic Terraria tile geometry for full tiles, bottom-half blocks (`16x8px`),
/// and triangular sloped half-tiles (`SlopeDownRight`, `SlopeDownLeft`, `SlopeUpRight`, `SlopeUpLeft`).
#[inline]
pub fn tile_slope_geometry(
    slope: SlopeType,
    origin: Vec2,
    tile_height: f32,
    uv_rect: [f32; 4],
    corners: [[f32; 4]; 4],
) -> TileSlopeGeometry {
    let [u0, v0, u1, v1] = uv_rect;
    let px = origin.x;
    let py = origin.y;

    match slope {
        SlopeType::None => TileSlopeGeometry::Quad {
            top_left: origin,
            size: Vec2::new(TILE_SIZE, tile_height),
            uv: uv_rect,
            colors: corners,
        },
        SlopeType::HalfBrick => {
            // Top half is air, bottom half (16x8px) is solid while preserving top surface texture UVs.
            let half_v1 = v0 + (v1 - v0) * 0.5;
            let mid_l = [
                (corners[0][0] + corners[3][0]) * 0.5,
                (corners[0][1] + corners[3][1]) * 0.5,
                (corners[0][2] + corners[3][2]) * 0.5,
                corners[0][3],
            ];
            let mid_r = [
                (corners[1][0] + corners[2][0]) * 0.5,
                (corners[1][1] + corners[2][1]) * 0.5,
                (corners[1][2] + corners[2][2]) * 0.5,
                corners[1][3],
            ];
            TileSlopeGeometry::Quad {
                top_left: Vec2::new(px, py + TILE_SIZE * 0.5),
                size: Vec2::new(TILE_SIZE, TILE_SIZE * 0.5),
                uv: [u0, v0, u1, half_v1],
                colors: [mid_l, mid_r, corners[2], corners[3]],
            }
        }
        SlopeType::SlopeDownRight => {
            // Solid on Left and Bottom: slopes down from (px, py) to (px + 16, py + 16).
            TileSlopeGeometry::Triangle {
                positions: [
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    Vec2::new(px, py + TILE_SIZE),
                ],
                uvs: [[u0, v0], [u1, v1], [u0, v1]],
                colors: [corners[0], corners[2], corners[3]],
            }
        }
        SlopeType::SlopeDownLeft => {
            // Solid on Right and Bottom: slopes down from (px + 16, py) to (px, py + 16).
            TileSlopeGeometry::Triangle {
                positions: [
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    Vec2::new(px, py + TILE_SIZE),
                ],
                uvs: [[u1, v0], [u1, v1], [u0, v1]],
                colors: [corners[1], corners[2], corners[3]],
            }
        }
        SlopeType::SlopeUpRight => {
            // Solid on Top and Right: ceiling slopes up from (px, py) to (px + 16, py + 16).
            TileSlopeGeometry::Triangle {
                positions: [
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                ],
                uvs: [[u0, v0], [u1, v0], [u1, v1]],
                colors: [corners[0], corners[1], corners[2]],
            }
        }
        SlopeType::SlopeUpLeft => {
            // Solid on Top and Left: ceiling slopes up from (px, py + 16) to (px + 16, py).
            TileSlopeGeometry::Triangle {
                positions: [
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px, py + TILE_SIZE),
                ],
                uvs: [[u0, v0], [u1, v0], [u0, v1]],
                colors: [corners[0], corners[1], corners[3]],
            }
        }
    }
}

/// Returns authentic Terraria 1.4.5.0 item rarity RGBA colors (`Terraria.ID.ItemRarityID` / `Colors`).
///
/// Covers all standard tiers (`-1..=11`) and special tiers (`-11` Amber Quest, `-12` Rainbow Expert,
/// `-13` Fiery Red Master).
#[inline]
pub fn rarity_color(rare: i32) -> [f32; 4] {
    match rare {
        -13 => [1.0, 70.0 / 255.0, 25.0 / 255.0, 1.0], // Fiery Red (Master)
        -12 => [1.0, 90.0 / 255.0, 200.0 / 255.0, 1.0], // Rainbow (Expert)
        -11 => [1.0, 175.0 / 255.0, 0.0, 1.0],         // Amber (Quest)
        -1 => [130.0 / 255.0, 130.0 / 255.0, 130.0 / 255.0, 1.0], // Gray (Trash)
        0 => [1.0, 1.0, 1.0, 1.0],                     // White
        1 => [150.0 / 255.0, 150.0 / 255.0, 1.0, 1.0], // Blue
        2 => [150.0 / 255.0, 1.0, 150.0 / 255.0, 1.0], // Green
        3 => [1.0, 200.0 / 255.0, 150.0 / 255.0, 1.0], // Orange
        4 => [1.0, 150.0 / 255.0, 150.0 / 255.0, 1.0], // Light Red
        5 => [1.0, 150.0 / 255.0, 1.0, 1.0],           // Pink
        6 => [210.0 / 255.0, 160.0 / 255.0, 1.0, 1.0], // Light Purple
        7 => [150.0 / 255.0, 1.0, 10.0 / 255.0, 1.0],  // Lime
        8 => [1.0, 1.0, 10.0 / 255.0, 1.0],            // Yellow
        9 => [5.0 / 255.0, 200.0 / 255.0, 1.0, 1.0],   // Cyan
        10 => [1.0, 40.0 / 255.0, 100.0 / 255.0, 1.0], // Red (Dark Red)
        11 => [180.0 / 255.0, 40.0 / 255.0, 1.0, 1.0], // Purple (Dark Purple)
        r if r > 11 => [180.0 / 255.0, 40.0 / 255.0, 1.0, 1.0],
        _ => [1.0, 1.0, 1.0, 1.0],
    }
}

/// Time-animated variant of [`rarity_color`] cycling Expert Rainbow (`-12`) across the rainbow
/// spectrum and pulsing Master Fiery Red (`-13`) between crimson and molten amber.
#[inline]
pub fn rarity_color_animated(rare: i32, anim_time: f32) -> [f32; 4] {
    match rare {
        -12 => {
            // Smooth Terraria DiscoColor rainbow cycle
            let hue = (anim_time * 0.45).rem_euclid(1.0) * 6.0;
            let sector = hue.floor() as i32;
            let f = hue - hue.floor();
            let q = 1.0 - f;
            let (r, g, b) = match sector {
                0 => (1.0, f, 0.0),
                1 => (q, 1.0, 0.0),
                2 => (0.0, 1.0, f),
                3 => (0.0, q, 1.0),
                4 => (f, 0.0, 1.0),
                _ => (1.0, 0.0, q),
            };
            // Keep pastel/high legibility like Terraria DiscoColor
            [0.35 + r * 0.65, 0.35 + g * 0.65, 0.35 + b * 0.65, 1.0]
        }
        -13 => {
            // Terraria Master Mode fiery red-orange pulse
            let pulse = 0.5 + 0.5 * (anim_time * 4.2).sin();
            [1.0, 0.16 + pulse * 0.46, 0.06 + pulse * 0.08, 1.0]
        }
        _ => rarity_color(rare),
    }
}

/// Applies authentic Terraria prefix rarity tier adjustment (`-2..=+2`) while keeping special
/// rarities (`-13`, `-12`, `-11`) unchanged.
#[inline]
pub(crate) fn effective_item_rarity(base_rare: i32, prefix: u8) -> i32 {
    if prefix == 0 || matches!(base_rare, -13..=-11) {
        return base_rare;
    }
    let mult = terraria_items::reforge::stat_modifiers(prefix).value_mult;
    let delta = if mult >= 1.2 {
        2
    } else if mult >= 1.05 {
        1
    } else if mult <= 0.8 {
        -2
    } else if mult <= 0.95 {
        -1
    } else {
        0
    };
    (base_rare + delta).clamp(-1, 11)
}

fn hud_item_registry() -> &'static terraria_items::prelude::ItemRegistry {
    static REGISTRY: OnceLock<terraria_items::prelude::ItemRegistry> = OnceLock::new();
    REGISTRY.get_or_init(terraria_items::prelude::ItemRegistry::new)
}

fn resolve_item_label_and_rarity(item: terraria_items::prelude::Item) -> (String, i32) {
    let reg = hud_item_registry();
    let (base_name, base_rare) = reg.get(item.id).map_or_else(
        || (format!("Item #{}", item.id.0), 0),
        |def| (def.name.clone(), def.rare),
    );
    let prefix = terraria_items::prelude::ItemPrefix::from_u8(item.prefix)
        .filter(|p| *p != terraria_items::prelude::ItemPrefix::None)
        .map(|p| p.name());
    let name = match prefix {
        Some(p) if !p.is_empty() => format!("{p} {base_name}"),
        _ => base_name,
    };
    let label = if item.stack > 1 {
        format!("{name} ({})", item.stack)
    } else {
        name
    };
    (label, effective_item_rarity(base_rare, item.prefix))
}

/// Maps Terraria weapon/tool `use_time` (in 60 Hz ticks) to its canonical speed tier label.
#[inline]
fn terraria_speed_tier_label(use_time: u16) -> &'static str {
    if use_time <= 8 {
        "Insanely fast speed"
    } else if use_time <= 20 {
        "Very fast speed"
    } else if use_time <= 25 {
        "Fast speed"
    } else if use_time <= 30 {
        "Average speed"
    } else if use_time <= 35 {
        "Slow speed"
    } else if use_time <= 45 {
        "Very slow speed"
    } else if use_time <= 55 {
        "Extremely slow speed"
    } else {
        "Snail speed"
    }
}

/// Maps Terraria weapon knockback to its canonical knockback tier label.
#[inline]
fn terraria_knockback_tier_label(knockback: f32) -> &'static str {
    if knockback <= 0.0 {
        "No knockback"
    } else if knockback <= 1.5 {
        "Extremely weak knockback"
    } else if knockback <= 3.0 {
        "Very weak knockback"
    } else if knockback <= 4.0 {
        "Weak knockback"
    } else if knockback <= 6.0 {
        "Average knockback"
    } else if knockback <= 7.0 {
        "Strong knockback"
    } else if knockback <= 9.0 {
        "Very strong knockback"
    } else if knockback <= 11.0 {
        "Extremely strong knockback"
    } else {
        "Insane knockback"
    }
}

/// Formats a coin sell value in copper into Terraria's `"Sell value: ..."` string and
/// highest-denomination coin color.
fn format_coin_sell_value(sell_copper: i64) -> (String, [f32; 4]) {
    let plat = sell_copper / 1_000_000;
    let gold = (sell_copper / 10_000) % 100;
    let silver = (sell_copper / 100) % 100;
    let copper = sell_copper % 100;

    let mut parts = Vec::with_capacity(4);
    if plat > 0 {
        parts.push(format!("{plat} platinum"));
    }
    if gold > 0 {
        parts.push(format!("{gold} gold"));
    }
    if silver > 0 {
        parts.push(format!("{silver} silver"));
    }
    if copper > 0 || parts.is_empty() {
        parts.push(format!("{copper} copper"));
    }

    let color = if plat > 0 {
        [0.86, 0.90, 0.92, 1.0]
    } else if gold > 0 {
        [1.0, 0.86, 0.30, 1.0]
    } else if silver > 0 {
        [0.78, 0.84, 0.88, 1.0]
    } else {
        [0.92, 0.56, 0.32, 1.0]
    };
    (format!("Sell value: {}", parts.join(" ")), color)
}

/// Formats authentic Terraria 1.4.5.0 hover tooltip lines `(text, rgba)` for any of the `6,144`
/// cataloged items using [`terraria_items::full_catalog::lookup_catalog_item`],
/// [`terraria_items::item_use_catalog::resolve_item_use_profile`], and
/// [`terraria_items::reforge::ItemPrefix`].
pub fn format_item_tooltip_lines(
    item_id: u16,
    prefix_id: u8,
    stack: u32,
    is_material: bool,
) -> Vec<(String, [f32; 4])> {
    let stat_col = [0.92, 0.94, 0.98, 1.0];
    let badge_col = [0.82, 0.88, 0.96, 1.0];
    let heal_col = [0.68, 0.96, 0.72, 1.0];
    let mana_col = [0.62, 0.82, 1.0, 1.0];
    let bonus_col = [0.55, 0.95, 0.55, 1.0];

    let Some(row) = terraria_items::full_catalog::lookup_catalog_item(item_id) else {
        let title = if stack > 1 {
            format!("Item #{item_id} ({stack})")
        } else {
            format!("Item #{item_id}")
        };
        return vec![(title, rarity_color(0))];
    };

    let profile = terraria_items::item_use_catalog::resolve_item_use_profile(item_id);
    let mods = terraria_items::reforge::stat_modifiers(prefix_id);
    let prefix_name = terraria_items::reforge::ItemPrefix::from_u8(prefix_id)
        .filter(|p| *p != terraria_items::reforge::ItemPrefix::None)
        .map(terraria_items::reforge::ItemPrefix::name)
        .filter(|s| !s.is_empty());

    let prefixed_name = match prefix_name {
        Some(p) => format!("{p} {}", row.name),
        None => row.name.to_string(),
    };
    let header = if stack > 1 {
        format!("{prefixed_name} ({stack})")
    } else {
        prefixed_name
    };
    let eff_rare = effective_item_rarity(i32::from(row.rare), prefix_id);
    let mut lines = vec![(header, rarity_color(eff_rare))];

    // Armor & Accessory metadata
    let is_armor = row.head_slot >= 0 || row.body_slot >= 0 || row.leg_slot >= 0;
    let is_equipable = row.accessory() || is_armor || row.wing_slot >= 0;
    if is_equipable {
        lines.push(("Equipable".to_string(), badge_col));
    }
    if row.defense > 0 {
        lines.push((format!("{} defense", row.defense), stat_col));
    }
    if mods.defense_bonus > 0 {
        lines.push((format!("+{} defense", mods.defense_bonus), bonus_col));
    }

    // Damage, class, critical strike chance, speed tier, knockback tier
    if row.damage > 0 {
        let eff_damage = ((row.damage as f32) * mods.damage_mult).round().max(1.0) as i32;
        let class_label = if row.melee() {
            "melee"
        } else if row.ranged() {
            "ranged"
        } else if row.magic() {
            "magic"
        } else if row.summon() {
            "summon"
        } else if row.pick > 0 || row.axe > 0 || row.hammer > 0 {
            "melee"
        } else {
            ""
        };
        if class_label.is_empty() {
            lines.push((format!("{eff_damage} damage"), stat_col));
        } else {
            lines.push((format!("{eff_damage} {class_label} damage"), stat_col));
        }

        if row.ammo == 0 {
            if !row.summon() {
                let crit_chance = (4 + i32::from(profile.crit_bonus) + mods.crit_bonus).max(0);
                lines.push((format!("{crit_chance}% critical strike chance"), stat_col));
            }
            if row.use_time > 0 {
                let eff_use_time =
                    ((f32::from(row.use_time) * mods.speed_mult).round().max(1.0)) as u16;
                lines.push((
                    terraria_speed_tier_label(eff_use_time).to_string(),
                    stat_col,
                ));
            }
            let eff_kb = (row.knockback * mods.knockback_mult).max(0.0);
            lines.push((terraria_knockback_tier_label(eff_kb).to_string(), stat_col));
        }
    }

    if row.mana > 0 {
        let eff_mana = ((f32::from(row.mana) * mods.mana_mult).round().max(1.0)) as i32;
        lines.push((format!("Uses {eff_mana} mana"), mana_col));
    }

    // Tool powers (axe raw units multiply by 5 for Terraria tooltip percentage)
    if row.pick > 0 {
        lines.push((format!("{}% pickaxe power", row.pick), stat_col));
    }
    if row.axe > 0 {
        lines.push((format!("{}% axe power", u32::from(row.axe) * 5), stat_col));
    }
    if row.hammer > 0 {
        lines.push((format!("{}% hammer power", row.hammer), stat_col));
    }
    if row.fishing_pole > 0 {
        lines.push((format!("{}% fishing power", row.fishing_pole), stat_col));
    }
    if row.bait > 0 {
        lines.push((format!("{}% bait power", row.bait), stat_col));
    }
    if row.ammo > 0 {
        lines.push(("Ammo".to_string(), badge_col));
    }

    // Consumable & restoration lines
    if row.heal_life > 0 {
        lines.push((format!("Restores {} life", row.heal_life), heal_col));
    }
    if row.heal_mana > 0 {
        lines.push((format!("Restores {} mana", row.heal_mana), mana_col));
    }
    if row.consumable() {
        lines.push(("Consumable".to_string(), badge_col));
    }

    // Material badge
    if is_material {
        lines.push(("Material".to_string(), badge_col));
    }

    // Coin sell value (`value / 5` when effective `value >= 5`)
    let base_value = i64::from(row.value.max(0));
    let eff_value = if prefix_id != 0 {
        ((base_value as f64) * f64::from(mods.value_mult)).round() as i64
    } else {
        base_value
    };
    if eff_value >= 5 {
        lines.push(format_coin_sell_value(eff_value / 5));
    }

    lines
}

fn hovered_hud_or_inventory_item(
    camera: &Camera2D,
    player: &PlayerState,
    options: &WorldRenderOptions<'_>,
) -> Option<terraria_items::prelude::Item> {
    let cursor = player.inventory_cursor;

    // 1. Hotbar slots (0..10 at x = 20 + i*46, y = 20, 42x42)
    for i in 0..10 {
        let sx = 20.0 + (i as f32) * 46.0;
        let sy = 20.0;
        if cursor.x >= sx && cursor.x < sx + 42.0 && cursor.y >= sy && cursor.y < sy + 42.0 {
            return player
                .inventory
                .get_slot(i)
                .copied()
                .filter(|it| !it.is_empty());
        }
    }

    // 2. Open inventory panel slots (pack, coins, ammo, armor, accessories, vanity)
    if player.inventory_open {
        if let Some(slot) = crate::inventory_ui::inventory_slot_at(player, cursor) {
            let it = slot.get(&player.inventory);
            if !it.is_empty() {
                return Some(it);
            }
        }
    }

    // 3. Open chest grid slots (10x4 at grid_x = 20, grid_y = 75, spacing = 42, slot = 38)
    if let Some(chest_items) = options.open_chest {
        for row in 0..4 {
            for col in 0..10 {
                let idx = row * 10 + col;
                if idx >= chest_items.len() {
                    continue;
                }
                let sx = 20.0 + (col as f32) * 42.0;
                let sy = 75.0 + (row as f32) * 42.0;
                if cursor.x >= sx && cursor.x < sx + 38.0 && cursor.y >= sy && cursor.y < sy + 38.0
                {
                    let it = chest_items[idx];
                    if !it.is_empty() {
                        return Some(it);
                    }
                }
            }
        }
    }

    // 4. Open NPC shop slots
    if options.active_npc_dialogue.is_some() {
        if let Some(shop_items) = options.shop_items {
            let shop_x = (camera.viewport_size.x - 420.0) * 0.5;
            let shop_y = 180.0;
            for (idx, entry) in shop_items.iter().enumerate().take(8) {
                let col = (idx % 4) as f32;
                let row = (idx / 4) as f32;
                let sx = shop_x + 14.0 + col * 48.0;
                let sy = shop_y + 10.0 + row * 52.0;
                if cursor.x >= sx
                    && cursor.x < sx + 42.0
                    && cursor.y >= sy
                    && cursor.y < sy + 42.0
                    && !entry.item.is_empty()
                {
                    return Some(entry.item);
                }
            }
        }
    }

    None
}

/// Returns `true` when horizontal velocity exceeds Terraria's dash afterimage threshold (`|vx| > 8.5`).
#[inline]
pub(crate) fn is_dashing_speed(velocity_x: f32) -> bool {
    velocity_x.abs() > 8.5
}

/// Returns the first equipped wing accessory item ID in active accessory slots, if any.
pub(crate) fn equipped_wing_item_id(player: &PlayerState) -> Option<i32> {
    let difficulty = u8::from(player.demon_heart_used || player.inventory.demon_heart_used);
    let active_slots = player.active_accessory_slots(difficulty);
    player.inventory.accessories[..active_slots]
        .iter()
        .filter(|item| !item.is_empty())
        .find(|item| terraria_player::wings::wing_stats_for_item(item.id).is_some())
        .map(|item| item.id.0)
}

/// Computes stylized `(primary, accent)` RGBA colors for an equipped Terraria wing item.
pub(crate) fn wing_palette_for_item(item_id: i32, anim_time: f32) -> ([f32; 4], [f32; 4]) {
    match item_id {
        4978 => ([0.88, 0.92, 0.98, 0.96], [0.68, 0.80, 0.95, 0.95]), // Fledgling Wings
        492 => ([0.42, 0.14, 0.26, 0.96], [0.85, 0.22, 0.34, 0.95]),  // Demon Wings
        493 => ([0.98, 0.96, 0.90, 0.98], [1.0, 0.88, 0.48, 0.95]),   // Angel Wings
        2494 | 2609 => ([0.18, 0.72, 0.78, 0.95], [0.46, 0.95, 0.88, 0.95]), // Fin / Fishron Wings
        748 => ([0.95, 0.72, 0.98, 0.95], [0.76, 0.96, 1.0, 0.95]),   // Fairy Wings
        761 => ([0.62, 0.66, 0.74, 0.98], [1.0, 0.54, 0.16, 0.95]),   // Jetpack
        785 | 786 | 822 => ([0.72, 0.90, 1.0, 0.96], [0.45, 0.76, 0.98, 0.95]), // Frozen / Harpy Wings
        1162 => ([0.24, 0.74, 0.34, 0.96], [0.58, 0.92, 0.42, 0.95]),           // Leaf Wings
        1165 => ([0.28, 0.22, 0.36, 0.96], [0.52, 0.38, 0.66, 0.95]),           // Bat Wings
        1515 => ([0.96, 0.84, 0.24, 0.95], [0.30, 0.24, 0.16, 0.95]),           // Bee Wings
        821 | 3883 => ([0.96, 0.36, 0.14, 0.96], [1.0, 0.78, 0.22, 0.96]), // Flame / Betsy Wings
        3468 => ([1.0, 0.44, 0.12, 0.98], [1.0, 0.86, 0.26, 0.98]),        // Solar Wings
        3469 => ([0.12, 0.68, 0.74, 0.96], [0.36, 1.0, 0.84, 0.96]),       // Vortex Booster
        3470 => ([0.76, 0.26, 0.88, 0.96], [1.0, 0.56, 0.98, 0.96]),       // Nebula Mantle
        3471 => ([0.24, 0.76, 1.0, 0.98], [0.80, 0.96, 1.0, 0.98]),        // Stardust Wings
        4823 | 4954 => {
            // Empress Wings / Celestial Starboard prismatic rainbow glow
            let c1 = rarity_color_animated(-12, anim_time);
            let c2 = rarity_color_animated(-12, anim_time + 0.5);
            ([c1[0], c1[1], c1[2], 0.96], [c2[0], c2[1], c2[2], 0.96])
        }
        _ => ([0.92, 0.94, 0.98, 0.95], [0.76, 0.84, 0.96, 0.92]),
    }
}

/// Computes stylized wing rotation angle (radians): compact folded behind torso on ground,
/// vigorous upward flapping when ascending, and gentle glide flutter when descending.
#[inline]
pub(crate) fn compute_wing_flap_angle(is_in_air: bool, velocity_y: f32, anim_time: f32) -> f32 {
    if !is_in_air {
        -0.92
    } else if velocity_y < -0.5 {
        (anim_time * 18.0).sin() * 0.68 + 0.12
    } else {
        (anim_time * 7.5).sin() * 0.24 + 0.26
    }
}

/// Resolves the active retail `Wings_{slot}` vertical frame index (`0..frame_count`) for wings.
///
/// - Grounded (`!is_in_air`): frame `0` (folded resting wings).
/// - Ascending (`velocity_y < -0.25`): cycles continuously across `0..frame_count` at ~14 Hz.
/// - Gliding / descending (`velocity_y >= -0.25`): holds the open glide frame (`2.min(frame_count - 1)`).
#[inline]
pub fn wing_frame_index(is_in_air: bool, velocity_y: f32, anim_time: f32, frame_count: u8) -> u8 {
    let count = frame_count.max(1);
    if !is_in_air || count == 1 {
        0
    } else if velocity_y < -0.25 {
        let step = (anim_time.max(0.0) * 14.0).floor() as u32;
        (step % u32::from(count)) as u8
    } else {
        2u8.min(count - 1)
    }
}

/// Returns the first equipped wing accessory's canonical `wing_slot` (`Wings_{slot}`) if present.
pub(crate) fn equipped_catalog_wing_slot(player: &PlayerState) -> Option<u16> {
    let difficulty = u8::from(player.demon_heart_used || player.inventory.demon_heart_used);
    let active_slots = player.active_accessory_slots(difficulty);
    for item in &player.inventory.accessories[..active_slots] {
        if item.is_empty() {
            continue;
        }
        if let Some(row) = terraria_items::full_catalog::lookup_catalog_item(item.id.0 as u16) {
            if row.wing_slot > 0 {
                return Some(row.wing_slot as u16);
            }
        }
    }
    None
}

/// Resolves the active canonical `MountID` for a mounted player from `active_mount_id`,
/// `active_mount` catalog metadata, or legacy mount item mappings.
pub(crate) fn resolve_player_mount_id(player: &PlayerState) -> Option<u16> {
    if let Some(id) = player.active_mount_id {
        return Some(id);
    }
    let item_id = player.active_mount?.0;
    if let Some(row) = terraria_items::full_catalog::lookup_catalog_item(item_id as u16) {
        if row.mount_type >= 0 {
            return Some(row.mount_type as u16);
        }
    }
    match item_id {
        2430 => Some(3),  // Slimy Saddle -> Slime
        2428 => Some(4),  // Hardy Saddle -> Turtle
        2502 => Some(5),  // Honeyed Goggles -> Bee
        2343 => Some(6),  // Minecart
        2769 => Some(7),  // Cosmic Car Key -> UFO
        3260 => Some(10), // Blessed Apple -> Unicorn
        4794 => Some(43), // Witch's Broom
        4444 => Some(48), // Shrimpy Truffle -> Cute Fishron
        _ => Some(3),
    }
}

fn resolve_armor_head_key(assets: &AssetManager, item_id: i32) -> Option<String> {
    if item_id <= 0 {
        return None;
    }
    if let Some(row) = terraria_items::full_catalog::lookup_catalog_item(item_id as u16) {
        if row.head_slot >= 0 {
            let key = format!("Armor_Head_{}", row.head_slot);
            if assets.atlas.get(&key).is_some() {
                return Some(key);
            }
        }
    }
    let fallback = match item_id {
        89 => Some("Armor_Head_1"),
        90 => Some("Armor_Head_2"),
        91 => Some("Armor_Head_3"),
        92 => Some("Armor_Head_4"),
        102 => Some("Armor_Head_5"),
        956 => Some("Armor_Head_74"),
        151 => Some("Armor_Head_7"),
        123 => Some("Armor_Head_6"),
        228 => Some("Armor_Head_8"),
        792 => Some("Armor_Head_57"),
        2104 => Some("Armor_Head_146"),
        2111 => Some("Armor_Head_153"),
        _ => None,
    }?;
    assets.atlas.get(fallback).map(|_| fallback.to_string())
}

fn resolve_armor_body_key(assets: &AssetManager, item_id: i32) -> Option<String> {
    if item_id <= 0 {
        return None;
    }
    if let Some(row) = terraria_items::full_catalog::lookup_catalog_item(item_id as u16) {
        if row.body_slot >= 0 {
            let flat = format!("Armor_{}", row.body_slot);
            if assets.atlas.get(&flat).is_some() {
                return Some(flat);
            }
            let nested = format!("Armor/Armor_{}", row.body_slot);
            if assets.atlas.get(&nested).is_some() {
                return Some(nested);
            }
        }
    }
    let fallback = match item_id {
        80 => Some("Armor_1"),
        81 => Some("Armor_2"),
        82 => Some("Armor_3"),
        83 => Some("Armor_4"),
        101 => Some("Armor_5"),
        124 => Some("Armor_6"),
        152 => Some("Armor_7"),
        229 => Some("Armor_8"),
        793 => Some("Armor_37"),
        957 => Some("Armor_48"),
        _ => None,
    }?;
    assets.atlas.get(fallback).map(|_| fallback.to_string())
}

fn resolve_armor_legs_key(assets: &AssetManager, item_id: i32) -> Option<String> {
    if item_id <= 0 {
        return None;
    }
    if let Some(row) = terraria_items::full_catalog::lookup_catalog_item(item_id as u16) {
        if row.leg_slot >= 0 {
            let key = format!("Armor_Legs_{}", row.leg_slot);
            if assets.atlas.get(&key).is_some() {
                return Some(key);
            }
        }
    }
    let fallback = match item_id {
        76 => Some("Armor_Legs_1"),
        77 => Some("Armor_Legs_2"),
        78 => Some("Armor_Legs_3"),
        79 => Some("Armor_Legs_4"),
        100 => Some("Armor_Legs_5"),
        958 => Some("Armor_Legs_44"),
        153 => Some("Armor_Legs_7"),
        125 => Some("Armor_Legs_6"),
        230 => Some("Armor_Legs_8"),
        794 => Some("Armor_Legs_35"),
        _ => None,
    }?;
    assets.atlas.get(fallback).map(|_| fallback.to_string())
}

/// Computes the RGBA tint modulation for an equipped Terraria armor dye item ID (`0` = undyed).
#[inline]
pub fn armor_dye_tint(dye_item_id: i32, anim_time: f32) -> [f32; 4] {
    if dye_item_id <= 0 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    match dye_item_id {
        1007 | 1038 => [1.0, 0.36, 0.36, 1.0],  // Red / Bright Red Dye
        1019 => [0.76, 0.22, 0.24, 1.0],        // Red and Black Dye
        1008 | 1039 => [1.0, 0.62, 0.28, 1.0],  // Orange / Bright Orange Dye
        1020 => [0.78, 0.44, 0.18, 1.0],        // Orange and Black Dye
        1009 | 1040 => [1.0, 0.94, 0.34, 1.0],  // Yellow / Bright Yellow Dye
        1021 => [0.78, 0.72, 0.22, 1.0],        // Yellow and Black Dye
        1010 | 1041 => [0.64, 1.0, 0.34, 1.0],  // Lime / Bright Lime Dye
        1022 => [0.44, 0.76, 0.22, 1.0],        // Lime and Black Dye
        1011 | 1042 => [0.34, 0.94, 0.44, 1.0], // Green / Bright Green Dye
        1023 => [0.20, 0.68, 0.28, 1.0],        // Green and Black Dye
        1012 | 1043 => [0.28, 0.94, 0.76, 1.0], // Teal / Bright Teal Dye
        1024 => [0.18, 0.66, 0.54, 1.0],        // Teal and Black Dye
        1013 | 1044 => [0.32, 0.94, 1.0, 1.0],  // Cyan / Bright Cyan Dye
        1025 => [0.20, 0.66, 0.74, 1.0],        // Cyan and Black Dye
        1014 | 1045 => [0.46, 0.78, 1.0, 1.0],  // Sky Blue / Bright Sky Blue Dye
        1026 => [0.28, 0.52, 0.76, 1.0],        // Sky Blue and Black Dye
        1015 | 1046 => [0.42, 0.52, 1.0, 1.0],  // Blue / Bright Blue Dye
        1027 => [0.24, 0.30, 0.74, 1.0],        // Blue and Black Dye
        1016 | 1047 => [0.72, 0.42, 1.0, 1.0],  // Purple / Bright Purple Dye
        1028 => [0.48, 0.26, 0.72, 1.0],        // Purple and Black Dye
        1017 | 1048 => [0.92, 0.44, 1.0, 1.0],  // Violet / Bright Violet Dye
        1029 => [0.64, 0.26, 0.72, 1.0],        // Violet and Black Dye
        1018 | 1049 => [1.0, 0.48, 0.78, 1.0],  // Pink / Bright Pink Dye
        1030 => [0.76, 0.28, 0.54, 1.0],        // Pink and Black Dye
        1031 | 1032 => {
            let p = 0.5 + 0.5 * (anim_time * 5.0).sin();
            [1.0, 0.48 + p * 0.36, 0.16 + p * 0.14, 1.0]
        }
        1033 | 1034 => {
            let p = 0.5 + 0.5 * (anim_time * 5.0).sin();
            [0.34 + p * 0.32, 1.0, 0.30 + p * 0.22, 1.0]
        }
        1035 | 1036 => {
            let p = 0.5 + 0.5 * (anim_time * 5.0).sin();
            [0.34 + p * 0.24, 0.68 + p * 0.28, 1.0, 1.0]
        }
        1037 => [0.84, 0.88, 0.94, 1.0], // Silver Dye
        1050 => [0.28, 0.28, 0.32, 1.0], // Black Dye
        3556 => [0.12, 0.12, 0.15, 1.0], // Shadow Dye
        1063 | 1064 | 3560 => rarity_color_animated(-12, anim_time), // Rainbow Dyes
        _ => {
            // Deterministic vibrant fallback tint for any other dye ID
            let h = (dye_item_id as u32).wrapping_mul(2_654_435_761);
            let r = 0.45 + ((h & 0xFF) as f32 / 255.0) * 0.55;
            let g = 0.45 + (((h >> 8) & 0xFF) as f32 / 255.0) * 0.55;
            let b = 0.45 + (((h >> 16) & 0xFF) as f32 / 255.0) * 0.55;
            [r, g, b, 1.0]
        }
    }
}

/// Computes the player body rotation in radians for bed sleeping (`±PI/2` when sleeping, `0.0` otherwise).
#[inline]
pub const fn compute_sleeping_pose_rotation(is_sleeping: bool, direction: Direction) -> f32 {
    if !is_sleeping {
        0.0
    } else {
        match direction {
            Direction::Right => -std::f32::consts::FRAC_PI_2,
            Direction::Left => std::f32::consts::FRAC_PI_2,
        }
    }
}

/// World-space transform for an actively used weapon, tool, or consumable item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponUseTransform {
    /// World-space center of the rendered weapon/item quad.
    pub center: Vec2,
    /// Rotation angle in radians applied to the rendered item quad.
    pub rotation: f32,
    /// Scale factor applied to the base item size (`1.0` nominal).
    pub scale: f32,
    /// Shoulder/hand pivot point in world space.
    pub pivot: Vec2,
}

/// Computes the world-space transform for Terraria's `ItemUseStyleID` animations.
///
/// - `1` (Swing): sweeps overhead arc from `-115°` to `+45°` (mirrored by `direction`).
/// - `3` / `13` (Shortsword / Thrust / Rapier): extends forward with peak extension at `progress = 0.5`.
/// - `5` (Shoot / Bow / Gun / Staff / HoldOut): holds extended toward `aim_angle` (or facing direction)
///   with a subtle recoil kick at the beginning of use.
/// - `2` / `4` / `9` (Drink / HoldUp / Eat): lifts the item smoothly toward the player's mouth or overhead.
pub fn compute_weapon_use_transform(
    use_style: u8,
    progress: f32,
    direction: Direction,
    player_pos: WorldPos,
    item_size: Vec2,
    aim_angle: Option<f32>,
) -> WeaponUseTransform {
    let t = progress.clamp(0.0, 1.0);
    let facing_left = direction == Direction::Left;
    let dir_sign = if facing_left { -1.0_f32 } else { 1.0_f32 };
    let pivot = Vec2::new(
        player_pos.x() + if facing_left { 6.0 } else { 14.0 },
        player_pos.y() + 20.0,
    );

    match use_style {
        // Shortsword / Rapier thrust: peaks forward at t = 0.5.
        3 | 13 => {
            let thrust = 1.0 - (2.0 * t - 1.0).abs();
            let reach = 4.0 + thrust * (item_size.x.max(18.0) * 0.85);
            let center = pivot + Vec2::new(dir_sign * reach, 2.0);
            let rotation = dir_sign * std::f32::consts::FRAC_PI_4;
            WeaponUseTransform {
                center,
                rotation,
                scale: 1.0,
                pivot,
            }
        }
        // Shoot / HoldOut (Bow, Gun, Staff): aimed outward with initial recoil kick.
        5 => {
            let aim = aim_angle.unwrap_or(if facing_left {
                std::f32::consts::PI
            } else {
                0.0
            });
            let recoil = (1.0 - (t * 3.0).min(1.0)) * 4.5;
            let aim_dir = Vec2::new(aim.cos(), aim.sin());
            let extend = item_size.x.max(16.0) * 0.48 - recoil;
            let center = pivot + aim_dir * extend;
            let rotation = if facing_left {
                aim - std::f32::consts::PI
            } else {
                aim
            };
            WeaponUseTransform {
                center,
                rotation,
                scale: 1.0,
                pivot,
            }
        }
        // HoldUp (Life Crystal, Boss Summons): lift above head.
        4 => {
            let lift = (t * std::f32::consts::PI).sin();
            let center = pivot + Vec2::new(dir_sign * 4.0, -14.0 - lift * 10.0);
            WeaponUseTransform {
                center,
                rotation: 0.0,
                scale: 1.0,
                pivot,
            }
        }
        // Drink / Eat (Potions, Food): lift toward mouth and tilt inward.
        2 | 9 => {
            let lift = (t * std::f32::consts::PI).sin();
            let center = pivot + Vec2::new(dir_sign * (8.0 - lift * 3.5), -5.0 - lift * 6.5);
            let rotation = -dir_sign * lift * 0.55;
            WeaponUseTransform {
                center,
                rotation,
                scale: 1.0,
                pivot,
            }
        }
        // Swing (default / useStyle == 1): authentic Terraria -115° to +45° overhead arc.
        _ => {
            let start_rad = (-115.0_f32).to_radians();
            let end_rad = (45.0_f32).to_radians();
            let arc_rad = start_rad + (end_rad - start_rad) * t;
            let rotation = dir_sign * arc_rad;
            let rel = Vec2::new(dir_sign * item_size.x * 0.42, -item_size.y * 0.42);
            let (sin, cos) = rotation.sin_cos();
            let rot_rel = Vec2::new(rel.x * cos - rel.y * sin, rel.x * sin + rel.y * cos);
            WeaponUseTransform {
                center: pivot + rot_rel,
                rotation,
                scale: 1.0,
                pivot,
            }
        }
    }
}

/// Returns normalized lunar illumination in `0.0..=1.0` for Terraria's 8-phase moon cycle (`0..=7`).
///
/// - `0` = Full Moon (`1.0`)
/// - `1` / `7` = Gibbous (`0.75`)
/// - `2` / `6` = Quarter (`0.50`)
/// - `3` / `5` = Crescent (`0.25`)
/// - `4` = New Moon (`0.0`)
#[inline]
pub const fn moon_phase_illumination(moon_phase: u8) -> f32 {
    match moon_phase % 8 {
        0 => 1.0,
        1 | 7 => 0.75,
        2 | 6 => 0.50,
        3 | 5 => 0.25,
        _ => 0.0,
    }
}

/// Detects whether `pos` is a solid or half-block tile horizontally adjacent to a liquid tile with
/// open air underneath for animated waterfall rendering.
///
/// Returns `Some((liquid_kind, fall_column_tx, is_half_block))` when a waterfall should cascade.
pub fn detect_waterfall_source(world: &WorldMap, pos: TilePos) -> Option<(LiquidType, i32, bool)> {
    let tile = world.get_tile(pos)?;
    if !tile.is_active() || tile.is_in_active() || !tile.is_solid() {
        return None;
    }
    let is_half = tile.slope() == SlopeType::HalfBrick;
    for dx in [-1i32, 1i32] {
        let Some(adj) = world.get_tile(TilePos::new(pos.x + dx, pos.y)) else {
            continue;
        };
        let (kind, amount) = adj.liquid();
        if amount < 32 || kind == LiquidType::None {
            continue;
        }
        if is_half {
            let far_tx = pos.x - dx;
            let far_open = world
                .get_tile(TilePos::new(far_tx, pos.y))
                .is_none_or(|t| !t.is_solid() && t.liquid_amount == 0);
            let below_far_open = world
                .get_tile(TilePos::new(far_tx, pos.y + 1))
                .is_none_or(|t| !t.is_solid());
            if far_open && below_far_open {
                return Some((kind, far_tx, true));
            }
        } else {
            let below_air = world
                .get_tile(TilePos::new(pos.x, pos.y + 1))
                .is_none_or(|t| !t.is_solid() && t.liquid_amount == 0);
            if below_air {
                return Some((kind, pos.x, false));
            }
        }
    }
    None
}

/// Sky and horizon atmosphere biome classification used by `compute_sky_clear_color` and `emit_landscape`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkyBiome {
    #[default]
    Forest,
    Snow,
    Desert,
    Jungle,
    Ocean,
    Mushroom,
    Hallow,
    Aether,
    Corruption,
    Crimson,
    Dungeon,
    Underworld,
}

#[derive(Debug, Clone, Copy, Default)]
struct SkyAtmosphereState {
    graveyard_strength: f32,
    lightning_flash: f32,
    biome: SkyBiome,
}

#[inline]
fn smoothstep01(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Computes smooth `(twilight_warmth, horizon_glow)` factors in `0.0..=1.0` for dawn & dusk transitions.
///
/// - Daytime spans `0.0..=54000.0` (4:30 AM -> 7:30 PM), with sunrise twilight during `0..8400`
///   and sunset twilight during `45600..54000`.
/// - Nighttime spans `0.0..=32400.0` (7:30 PM -> 4:30 AM), with residual afterglow near `0..4200`
///   and pre-dawn glow near `28200..32400`.
pub(crate) fn twilight_blend_factors(is_daytime: bool, time_of_day: f32) -> (f32, f32) {
    if is_daytime {
        let t = time_of_day.clamp(0.0, 54_000.0);
        let dawn = if t < 8_400.0 {
            smoothstep01(1.0 - t / 8_400.0)
        } else {
            0.0
        };
        let dusk = if t > 45_600.0 {
            smoothstep01((t - 45_600.0) / 8_400.0)
        } else {
            0.0
        };
        let warmth = dawn.max(dusk);
        let glow = (warmth * 1.15).clamp(0.0, 1.0);
        (warmth, glow)
    } else {
        let t = time_of_day.clamp(0.0, 32_400.0);
        let afterglow = if t < 4_200.0 {
            smoothstep01(1.0 - t / 4_200.0)
        } else {
            0.0
        };
        let predawn = if t > 28_200.0 {
            smoothstep01((t - 28_200.0) / 4_200.0)
        } else {
            0.0
        };
        let peak = afterglow.max(predawn);
        (peak * 0.55, peak * 0.72)
    }
}

/// Returns `(sky_multiplier, horizon_atmosphere_rgb)` for each biome's sky & horizon tinting.
pub(crate) fn biome_sky_palette(biome: SkyBiome, is_daytime: bool) -> ([f32; 3], [f32; 3]) {
    match biome {
        SkyBiome::Forest => ([1.0, 1.0, 1.0], [0.68, 0.86, 0.98]),
        SkyBiome::Snow => ([0.86, 0.95, 1.08], [0.78, 0.91, 1.0]),
        SkyBiome::Desert => ([1.10, 0.97, 0.78], [1.0, 0.80, 0.46]),
        SkyBiome::Jungle => ([0.84, 1.06, 0.86], [0.38, 0.82, 0.56]),
        SkyBiome::Ocean => ([0.84, 1.04, 1.10], [0.32, 0.84, 0.96]),
        SkyBiome::Mushroom => (
            if is_daytime {
                [0.42, 0.52, 0.96]
            } else {
                [0.48, 0.62, 1.18]
            },
            [0.18, 0.36, 0.96],
        ),
        SkyBiome::Hallow => ([1.06, 0.88, 1.10], [0.92, 0.64, 0.98]),
        SkyBiome::Aether => ([0.62, 0.44, 0.96], [0.66, 0.30, 0.94]),
        SkyBiome::Corruption => ([0.78, 0.68, 0.96], [0.48, 0.30, 0.68]),
        SkyBiome::Crimson => ([1.06, 0.68, 0.68], [0.76, 0.24, 0.28]),
        SkyBiome::Dungeon => ([0.72, 0.76, 0.94], [0.34, 0.38, 0.56]),
        SkyBiome::Underworld => ([1.12, 0.54, 0.34], [0.88, 0.30, 0.14]),
    }
}

/// Computes the three seamless vertical sky gradient RGB stops `(zenith, mid_sky, horizon)`
/// for per-vertex GPU interpolation across the full viewport.
#[allow(clippy::too_many_arguments)]
pub fn compute_sky_gradient_stops(
    is_daytime: bool,
    time_of_day: f32,
    ambient_tint: [f32; 4],
    biome: SkyBiome,
    is_blood_moon: bool,
    is_eclipse: bool,
    graveyard_strength: f32,
    lightning_flash: f32,
) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (twilight_warmth, horizon_glow) = twilight_blend_factors(is_daytime, time_of_day);
    let (biome_mul, biome_horizon) = biome_sky_palette(biome, is_daytime);
    let lerp3 = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };

    let (mut zenith, mut mid, mut horizon) = if is_eclipse && is_daytime {
        ([0.10, 0.07, 0.06], [0.22, 0.15, 0.11], [0.40, 0.24, 0.14])
    } else if is_blood_moon && !is_daytime {
        ([0.18, 0.02, 0.04], [0.38, 0.05, 0.08], [0.62, 0.11, 0.14])
    } else if is_daytime {
        let z = lerp3(
            [0.23, 0.53, 0.91],
            [0.28, 0.25, 0.54],
            twilight_warmth * 0.85,
        );
        let m = lerp3(
            [0.47, 0.76, 0.97],
            [0.88, 0.50, 0.48],
            twilight_warmth * 0.85,
        );
        let base_h = lerp3(
            [0.78, 0.92, 1.00],
            biome_horizon,
            if biome == SkyBiome::Forest {
                0.22
            } else {
                0.55
            },
        );
        let h = lerp3(base_h, [1.00, 0.70, 0.46], horizon_glow * 0.82);
        (z, m, h)
    } else {
        let z = lerp3([0.025, 0.035, 0.11], [0.14, 0.10, 0.26], twilight_warmth);
        let m = lerp3([0.055, 0.080, 0.20], [0.28, 0.15, 0.30], twilight_warmth);
        let base_h = lerp3(
            [0.11, 0.15, 0.29],
            [
                biome_horizon[0] * 0.38,
                biome_horizon[1] * 0.38,
                biome_horizon[2] * 0.44,
            ],
            if biome == SkyBiome::Forest {
                0.18
            } else {
                0.45
            },
        );
        let h = lerp3(base_h, [0.54, 0.28, 0.34], horizon_glow * 0.75);
        (z, m, h)
    };

    if !(is_eclipse && is_daytime) && !(is_blood_moon && !is_daytime) {
        for c in 0..3 {
            zenith[c] = (zenith[c] * biome_mul[c] * ambient_tint[c]).clamp(0.0, 1.0);
            mid[c] = (mid[c] * biome_mul[c] * ambient_tint[c]).clamp(0.0, 1.0);
            horizon[c] = (horizon[c] * ambient_tint[c]).clamp(0.0, 1.0);
        }
    }

    if matches!(biome, SkyBiome::Aether) && !is_blood_moon {
        zenith = lerp3(zenith, [0.18, 0.10, 0.40], 0.55);
        mid = lerp3(mid, [0.34, 0.18, 0.62], 0.55);
        horizon = lerp3(horizon, [0.66, 0.30, 0.94], 0.55);
    } else if matches!(biome, SkyBiome::Mushroom) && !is_blood_moon {
        zenith = lerp3(zenith, [0.05, 0.09, 0.30], 0.55);
        mid = lerp3(mid, [0.10, 0.19, 0.52], 0.55);
        horizon = lerp3(horizon, [0.18, 0.36, 0.96], 0.50);
    }

    let apply_atmosphere = |rgb: &mut [f32; 3]| {
        if graveyard_strength > 0.0 {
            let s = graveyard_strength.clamp(0.0, 1.0);
            let desat = (s * 0.65).clamp(0.0, 0.72);
            let darken = if is_daytime { 1.0 - s * 0.38 } else { 1.0 };
            let luma = (0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2]) * darken;
            for ch in rgb.iter_mut() {
                *ch = ((*ch * darken) * (1.0 - desat) + luma * desat).clamp(0.0, 1.0);
            }
        }
        if lightning_flash > 0.0 {
            let lf = lightning_flash * 0.35;
            rgb[0] = (rgb[0] + lf).clamp(0.0, 1.0);
            rgb[1] = (rgb[1] + lf).clamp(0.0, 1.0);
            rgb[2] = (rgb[2] + lf * 1.15).clamp(0.0, 1.0);
        }
    };
    apply_atmosphere(&mut zenith);
    apply_atmosphere(&mut mid);
    apply_atmosphere(&mut horizon);

    (zenith, mid, horizon)
}

/// Computes normalized RGB sky clear color incorporating smooth dawn/dusk orange-pink twilight,
/// biome atmospheric tinting, Blood Moon override, graveyard desaturation, and lightning flash.
pub(crate) fn compute_sky_clear_rgb(
    is_daytime: bool,
    time_of_day: f32,
    ambient_tint: [f32; 4],
    biome: SkyBiome,
    graveyard_strength: f32,
    lightning_flash: f32,
) -> [f64; 3] {
    let (twilight_warmth, _) = twilight_blend_factors(is_daytime, time_of_day);
    let (biome_mul, _) = biome_sky_palette(biome, is_daytime);
    let is_blood_moon =
        !is_daytime && ambient_tint[0] > ambient_tint[1] * 1.4 && ambient_tint[0] > 0.6;

    let (mut r, mut g, mut b) = if is_daytime {
        // Blend midday azure sky smoothly toward warm orange-pink sunrise/sunset twilight.
        let tw = f64::from(twilight_warmth);
        let day_r = 0.42 * (1.0 - tw) + 0.86 * tw;
        let day_g = 0.68 * (1.0 - tw) + 0.46 * tw;
        let day_b = 0.94 * (1.0 - tw) + 0.52 * tw;
        (
            (day_r * f64::from(biome_mul[0]) * f64::from(ambient_tint[0])).clamp(0.0, 1.0),
            (day_g * f64::from(biome_mul[1]) * f64::from(ambient_tint[1])).clamp(0.0, 1.0),
            (day_b * f64::from(biome_mul[2]) * f64::from(ambient_tint[2])).clamp(0.0, 1.0),
        )
    } else if is_blood_moon {
        (
            (0.38 * f64::from(ambient_tint[0])).clamp(0.18, 0.65),
            (0.04 * f64::from(ambient_tint[1])).clamp(0.01, 0.08),
            (0.06 * f64::from(ambient_tint[2])).clamp(0.02, 0.10),
        )
    } else {
        // Smooth night sky with subtle dusky violet-pink twilight near dusk/dawn edges.
        let tw = f64::from(twilight_warmth);
        let base_r = 0.04 * (1.0 - tw) + 0.24 * tw;
        let base_g = 0.05 * (1.0 - tw) + 0.12 * tw;
        let base_b = 0.14 * (1.0 - tw) + 0.28 * tw;
        (
            (base_r * f64::from(biome_mul[0]) * f64::from(ambient_tint[0])).clamp(0.02, 0.36),
            (base_g * f64::from(biome_mul[1]) * f64::from(ambient_tint[1])).clamp(0.02, 0.28),
            (base_b * f64::from(biome_mul[2]) * f64::from(ambient_tint[2])).clamp(0.06, 0.44),
        )
    };

    if matches!(biome, SkyBiome::Aether) && !is_blood_moon {
        r = (r * 0.55 + 0.16).clamp(0.0, 1.0);
        g = (g * 0.45 + 0.08).clamp(0.0, 1.0);
        b = (b * 0.60 + 0.28).clamp(0.0, 1.0);
    } else if matches!(biome, SkyBiome::Mushroom) && !is_blood_moon {
        r = (r * 0.50 + 0.04).clamp(0.0, 1.0);
        g = (g * 0.55 + 0.08).clamp(0.0, 1.0);
        b = (b * 0.70 + 0.26).clamp(0.0, 1.0);
    }

    if graveyard_strength > 0.0 {
        let s = f64::from(graveyard_strength);
        let desat = (s * 0.65).clamp(0.0, 0.72);
        let darken = if is_daytime { 1.0 - s * 0.38 } else { 1.0 };
        let luma = (0.299 * r + 0.587 * g + 0.114 * b) * darken;
        r = (r * darken) * (1.0 - desat) + luma * desat;
        g = (g * darken) * (1.0 - desat) + luma * desat;
        b = (b * darken) * (1.0 - desat) + luma * desat;
    }
    if lightning_flash > 0.0 {
        let lf = f64::from(lightning_flash) * 0.35;
        r = (r + lf).clamp(0.0, 1.0);
        g = (g + lf).clamp(0.0, 1.0);
        b = (b + lf * 1.15).clamp(0.0, 1.0);
    }
    [r, g, b]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_text::{ChatAnnouncementFeed, ChatLine, CHAT_COLOR_DEFAULT};
    use crate::paint::paint_id;

    #[test]
    fn test_world_render_options_default_has_safe_optional_defaults() {
        let opts = WorldRenderOptions::default();
        assert!(opts.combat_text.is_none());
        assert!(opts.particles.is_none());
        assert!(opts.announcements.is_none());
        assert!(opts.smart_cursor_target.is_none());
        assert!(!opts.echo_sight);
        assert!(opts.breath_ratio.is_none());
        assert!(!opts.show_hud);
        assert!(opts.parallax_enabled);
        assert!((opts.ui_scale - 1.0).abs() < f32::EPSILON);
        assert!(!opts.screen_effect.is_active());
        assert_eq!(opts.screen_effect_time, 0.0);
        assert!(opts.guide_lookup.is_none());
        assert!(opts.bestiary_browser.is_none());
        assert!(opts.journey_powers.is_none());
        assert!(!opts.show_journey_powers);
        assert!(opts.achievements_ui.is_none());
        assert!(opts.active_mining_tile.is_none());
        assert!(!opts.npc_happiness_button);
        assert!(opts.achievement_toast.is_none());
        assert!(opts.map_pins.is_none());
        assert!(opts.info_hud.is_none());
        assert_eq!(opts.weather_visuals, WeatherVisualState::default());
        assert!(opts.boss_health_bar.is_none());
        assert!(opts.invasion_banner.is_none());
    }

    #[test]
    fn test_golden_hearts_and_total_heart_slots() {
        assert_eq!(total_heart_slots(100), 5);
        assert_eq!(total_heart_slots(200), 10);
        assert_eq!(total_heart_slots(400), 20);
        assert_eq!(total_heart_slots(450), 20);
        assert_eq!(total_heart_slots(500), 20);
        assert_eq!(total_heart_slots(600), 20);

        assert_eq!(golden_heart_count(100), 0);
        assert_eq!(golden_heart_count(400), 0);
        assert_eq!(golden_heart_count(405), 1);
        assert_eq!(golden_heart_count(450), 10);
        assert_eq!(golden_heart_count(500), 20);
        assert_eq!(golden_heart_count(600), 20);
    }

    #[test]
    fn test_breath_bubble_count_and_partial_fill() {
        assert_eq!(breath_bubble_count(200, 200), (0, 0.0));
        assert_eq!(breath_bubble_count(250, 200), (0, 0.0));
        assert_eq!(breath_bubble_count(0, 200), (0, 0.0));
        assert_eq!(breath_bubble_count(-10, 200), (0, 0.0));
        assert_eq!(breath_bubble_count(100, 0), (0, 0.0));

        let (count_full_sub, part_full_sub) = breath_bubble_count(199, 200);
        assert_eq!(count_full_sub, 10);
        assert!(part_full_sub > 0.9);

        let (count_half, part_half) = breath_bubble_count(100, 200);
        assert_eq!(count_half, 5);
        assert!((part_half - 1.0).abs() < 1e-5);

        let (count_mid, part_mid) = breath_bubble_count(150, 200);
        assert_eq!(count_mid, 8);
        assert!((part_mid - 0.5).abs() < 1e-5);

        let (count_low, part_low) = breath_bubble_count(10, 200);
        assert_eq!(count_low, 1);
        assert!((part_low - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_resolve_paint_and_coating_fast_path_echo_illuminant_and_paint() {
        // Unpainted & uncoated fast path
        assert_eq!(
            resolve_paint_and_coating(paint_id::NONE, false, false, false),
            Some(([1.0, 1.0, 1.0], false))
        );

        // Echo Coating hides without Echo Sight and reveals with Echo Sight
        assert_eq!(
            resolve_paint_and_coating(paint_id::NONE, true, false, false),
            None
        );
        assert_eq!(
            resolve_paint_and_coating(paint_id::NONE, true, false, true),
            Some(([1.0, 1.0, 1.0], false))
        );

        // Illuminant Coating and PaintID::ILLUMINANT both force fullbright
        assert_eq!(
            resolve_paint_and_coating(paint_id::NONE, false, true, false),
            Some(([1.0, 1.0, 1.0], true))
        );
        assert_eq!(
            resolve_paint_and_coating(paint_id::ILLUMINANT, false, false, false),
            Some(([1.0, 1.0, 1.0], true))
        );

        // Red paint shifts vertex tint strongly toward red while staying normalized in 0..=1
        let (red_tint, red_fb) =
            resolve_paint_and_coating(paint_id::RED, false, false, false).unwrap();
        assert!(!red_fb);
        assert!(red_tint[0] > red_tint[1] && red_tint[0] > red_tint[2]);
        assert!(red_tint.iter().all(|c| (0.0..=1.0).contains(c)));

        // Shadow paint crushes tint near black
        let (shadow_tint, _) =
            resolve_paint_and_coating(paint_id::SHADOW, false, false, false).unwrap();
        assert!(shadow_tint[0] < 0.08 && shadow_tint[1] < 0.08 && shadow_tint[2] < 0.08);

        // Combined deep paint + Illuminant Coating + Echo Coating
        assert_eq!(
            resolve_paint_and_coating(paint_id::DEEP_BLUE, true, true, false),
            None
        );
        let (deep_blue, fb) =
            resolve_paint_and_coating(paint_id::DEEP_BLUE, true, true, true).unwrap();
        assert!(fb);
        assert!(deep_blue[2] > deep_blue[0] && deep_blue[2] > deep_blue[1]);
    }

    #[test]
    fn test_format_buff_duration_and_visible_announcements() {
        assert_eq!(format_buff_duration(1), "1s");
        assert_eq!(format_buff_duration(60), "1s");
        assert_eq!(format_buff_duration(1_800), "30s");
        assert_eq!(format_buff_duration(3_540), "59s");
        assert_eq!(format_buff_duration(3_600), "1m");
        assert_eq!(format_buff_duration(18_000), "5m");
        assert_eq!(format_buff_duration(216_000), "1h");

        let mut feed = ChatAnnouncementFeed::with_capacity(12, 600);
        for i in 1..=10 {
            feed.push(format!("Event #{i}"), CHAT_COLOR_DEFAULT);
        }
        let visible = select_visible_announcements(feed.lines());
        assert_eq!(visible.len(), 8);
        assert_eq!(visible[0].text, "Event #10");
        assert_eq!(visible[7].text, "Event #3");

        // Expired and empty lines are skipped
        let mixed = vec![
            ChatLine {
                text: "Alive Old".to_string(),
                color: CHAT_COLOR_DEFAULT,
                life_ticks: 100,
                max_life_ticks: 600,
            },
            ChatLine {
                text: "Expired".to_string(),
                color: CHAT_COLOR_DEFAULT,
                life_ticks: 0,
                max_life_ticks: 600,
            },
            ChatLine {
                text: String::new(),
                color: CHAT_COLOR_DEFAULT,
                life_ticks: 100,
                max_life_ticks: 600,
            },
            ChatLine {
                text: "Alive New".to_string(),
                color: CHAT_COLOR_DEFAULT,
                life_ticks: 45,
                max_life_ticks: 600,
            },
        ];
        let filtered = select_visible_announcements(&mixed);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].text, "Alive New");
        assert_eq!(filtered[1].text, "Alive Old");
    }

    #[test]
    fn test_rarity_color_all_terraria_tiers_and_animation() {
        let all_tiers = [-13, -12, -11, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        let colors: Vec<(i32, [f32; 4])> = all_tiers
            .iter()
            .map(|&tier| {
                let c = rarity_color(tier);
                assert!(
                    c.iter().all(|ch| (0.0..=1.0).contains(ch)),
                    "rarity {tier} color out of [0, 1]: {c:?}"
                );
                assert!((c[3] - 1.0).abs() < f32::EPSILON);
                (tier, c)
            })
            .collect();

        // All 16 authentic Terraria rarities are pairwise distinct.
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(
                    colors[i].1, colors[j].1,
                    "rarities {} and {} collided on {:?}",
                    colors[i].0, colors[j].0, colors[i].1
                );
            }
        }

        // Spot-check canonical Terraria rarity channels.
        let gray = rarity_color(-1);
        assert!((gray[0] - gray[1]).abs() < 1e-6 && gray[0] < 0.6);
        assert_eq!(rarity_color(0), [1.0, 1.0, 1.0, 1.0]); // White
        let blue = rarity_color(1);
        assert!(blue[2] > blue[0] && blue[2] > blue[1]);
        let green = rarity_color(2);
        assert!(green[1] > green[0] && green[1] > green[2]);
        let cyan = rarity_color(9);
        assert!(cyan[2] > cyan[0] && cyan[1] > 0.7);
        let amber = rarity_color(-11);
        assert!(amber[0] > 0.9 && amber[1] > 0.6 && amber[2] < 0.05);
        let fiery = rarity_color(-13);
        assert!(fiery[0] > 0.95 && fiery[1] < 0.35 && fiery[2] < 0.15);

        // Expert Rainbow (-12) and Master Fiery Red (-13) animate cleanly over time.
        assert_ne!(
            rarity_color_animated(-12, 0.0),
            rarity_color_animated(-12, 0.7)
        );
        assert_ne!(
            rarity_color_animated(-13, 0.0),
            rarity_color_animated(-13, 0.4)
        );
        assert_eq!(rarity_color_animated(7, 2.5), rarity_color(7));

        // Prefix rarity shift preserves special rarities and promotes Legendary (+2).
        assert_eq!(effective_item_rarity(4, 0), 4);
        assert_eq!(effective_item_rarity(4, 81), 6); // Legendary shifts Light Red -> Light Purple
        assert_eq!(effective_item_rarity(-12, 81), -12); // Expert Rainbow preserved
        assert_eq!(effective_item_rarity(-13, 81), -13); // Master Fiery Red preserved
        assert_eq!(effective_item_rarity(-11, 81), -11); // Quest Amber preserved
    }

    #[test]
    fn test_tile_slope_geometry_full_half_block_and_all_four_slopes() {
        let origin = Vec2::new(160.0, 320.0);
        let uv = [0.25_f32, 0.50, 0.50, 0.75];
        let corners = [
            [1.0, 0.2, 0.2, 1.0], // TL
            [0.2, 1.0, 0.2, 1.0], // TR
            [0.2, 0.2, 1.0, 1.0], // BR
            [1.0, 1.0, 0.2, 1.0], // BL
        ];

        // Full block (16x16)
        match tile_slope_geometry(SlopeType::None, origin, TILE_SIZE, uv, corners) {
            TileSlopeGeometry::Quad {
                top_left,
                size,
                uv: out_uv,
                colors,
            } => {
                assert_eq!(top_left, origin);
                assert_eq!(size, Vec2::new(16.0, 16.0));
                assert_eq!(out_uv, uv);
                assert_eq!(colors, corners);
            }
            other => panic!("expected Quad for SlopeType::None, got {other:?}"),
        }

        // Half-block renders bottom half 16x8px with top-half UVs and averaged mid-edge colors.
        match tile_slope_geometry(SlopeType::HalfBrick, origin, TILE_SIZE, uv, corners) {
            TileSlopeGeometry::Quad {
                top_left,
                size,
                uv: out_uv,
                colors,
            } => {
                assert_eq!(top_left, Vec2::new(160.0, 328.0));
                assert_eq!(size, Vec2::new(16.0, 8.0));
                assert_eq!(out_uv, [0.25, 0.50, 0.50, 0.625]);
                assert!((colors[0][0] - 1.0).abs() < 1e-6);
                assert!((colors[0][1] - 0.6).abs() < 1e-6);
                assert_eq!(colors[2], corners[2]);
                assert_eq!(colors[3], corners[3]);
            }
            other => panic!("expected Quad for SlopeType::HalfBrick, got {other:?}"),
        }

        // All 4 slope orientations emit right-triangle half-tiles with area == 128 px^2.
        let triangle_area = |pts: [Vec2; 3]| -> f32 {
            let a = pts[1] - pts[0];
            let b = pts[2] - pts[0];
            0.5 * (a.x * b.y - a.y * b.x).abs()
        };

        let cases = [
            (
                SlopeType::SlopeDownRight,
                [
                    Vec2::new(160.0, 320.0),
                    Vec2::new(176.0, 336.0),
                    Vec2::new(160.0, 336.0),
                ],
                [corners[0], corners[2], corners[3]],
            ),
            (
                SlopeType::SlopeDownLeft,
                [
                    Vec2::new(176.0, 320.0),
                    Vec2::new(176.0, 336.0),
                    Vec2::new(160.0, 336.0),
                ],
                [corners[1], corners[2], corners[3]],
            ),
            (
                SlopeType::SlopeUpRight,
                [
                    Vec2::new(160.0, 320.0),
                    Vec2::new(176.0, 320.0),
                    Vec2::new(176.0, 336.0),
                ],
                [corners[0], corners[1], corners[2]],
            ),
            (
                SlopeType::SlopeUpLeft,
                [
                    Vec2::new(160.0, 320.0),
                    Vec2::new(176.0, 320.0),
                    Vec2::new(160.0, 336.0),
                ],
                [corners[0], corners[1], corners[3]],
            ),
        ];

        for (slope, expected_pts, expected_cols) in cases {
            match tile_slope_geometry(slope, origin, TILE_SIZE, uv, corners) {
                TileSlopeGeometry::Triangle {
                    positions, colors, ..
                } => {
                    assert_eq!(positions, expected_pts, "vertices mismatch for {slope:?}");
                    assert_eq!(colors, expected_cols, "colors mismatch for {slope:?}");
                    assert!(
                        (triangle_area(positions) - 128.0).abs() < 1e-4,
                        "area for {slope:?} must be half of 16x16 tile"
                    );
                }
                other => panic!("expected Triangle for {slope:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn test_wings_and_dash_visual_helpers() {
        assert!(!is_dashing_speed(0.0));
        assert!(!is_dashing_speed(8.5));
        assert!(is_dashing_speed(8.6));
        assert!(is_dashing_speed(-12.0));

        let mut player = PlayerState::new("Winged", WorldPos::ZERO);
        assert!(equipped_wing_item_id(&player).is_none());
        player.inventory.accessories[0] =
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(3468), 1); // Solar Wings
        assert!(terraria_player::wings::player_has_wings(&player));
        assert_eq!(equipped_wing_item_id(&player), Some(3468));

        // Grounded angle stays folded; airborne ascending flaps actively over time.
        let grounded_a = compute_wing_flap_angle(false, 0.0, 0.0);
        let grounded_b = compute_wing_flap_angle(false, 0.0, 1.0);
        assert!((grounded_a - grounded_b).abs() < 1e-6);

        let air_a = compute_wing_flap_angle(true, -3.5, 0.0);
        let air_b = compute_wing_flap_angle(true, -3.5, 0.09);
        assert!((air_a - air_b).abs() > 0.4);

        // Distinct iconic wing palettes.
        let (solar_p, _) = wing_palette_for_item(3468, 0.0);
        let (stardust_p, _) = wing_palette_for_item(3471, 0.0);
        assert!(solar_p[0] > solar_p[2]);
        assert!(stardust_p[2] > stardust_p[0]);
    }

    #[test]
    fn test_twilight_transitions_and_biome_sky_atmosphere() {
        // Midday and midnight have zero twilight warmth; dawn and dusk peak smoothly.
        let (midday_w, midday_g) = twilight_blend_factors(true, 27_000.0);
        assert_eq!((midday_w, midday_g), (0.0, 0.0));
        let (midnight_w, midnight_g) = twilight_blend_factors(false, 16_200.0);
        assert_eq!((midnight_w, midnight_g), (0.0, 0.0));

        let (dawn_w, dawn_g) = twilight_blend_factors(true, 900.0);
        let (dusk_w, dusk_g) = twilight_blend_factors(true, 53_100.0);
        assert!(dawn_w > 0.7 && dawn_g > 0.8);
        assert!(dusk_w > 0.7 && dusk_g > 0.8);

        // Dawn/dusk clear sky warms significantly compared to midday azure.
        let midday_rgb =
            compute_sky_clear_rgb(true, 27_000.0, [1.0; 4], SkyBiome::Forest, 0.0, 0.0);
        let dusk_rgb = compute_sky_clear_rgb(true, 53_400.0, [1.0; 4], SkyBiome::Forest, 0.0, 0.0);
        assert!(
            dusk_rgb[0] > midday_rgb[0] + 0.25 && dusk_rgb[2] < midday_rgb[2] - 0.20,
            "dusk should warm red and soften blue: midday={midday_rgb:?}, dusk={dusk_rgb:?}"
        );

        // Every showcased biome produces a distinct horizon atmosphere color.
        let showcased = [
            SkyBiome::Forest,
            SkyBiome::Snow,
            SkyBiome::Desert,
            SkyBiome::Jungle,
            SkyBiome::Ocean,
            SkyBiome::Mushroom,
            SkyBiome::Hallow,
            SkyBiome::Aether,
        ];
        let horizons: Vec<(SkyBiome, [f32; 3])> = showcased
            .iter()
            .map(|&b| (b, biome_sky_palette(b, true).1))
            .collect();
        for i in 0..horizons.len() {
            for j in (i + 1)..horizons.len() {
                assert_ne!(
                    horizons[i].1, horizons[j].1,
                    "biomes {:?} and {:?} share identical horizon color",
                    horizons[i].0, horizons[j].0
                );
            }
        }
    }

    #[test]
    fn test_compute_multi_tile_uv_rect_furniture_and_fallback_clamping() {
        let atlas_w = 1024.0_f32;
        let atlas_h = 1024.0_f32;
        let make_rect = |px: u32, py: u32, w: u32, h: u32| AtlasRect {
            u0: px as f32 / atlas_w,
            v0: py as f32 / atlas_h,
            u1: (px + w) as f32 / atlas_w,
            v1: (py + h) as f32 / atlas_h,
            pixel_x: px,
            pixel_y: py,
            width: w,
            height: h,
        };

        // 1. Work Bench (Tile 18, 2x1 on 36x18 sheet)
        let wb_rect = make_rect(100, 200, 36, 18);
        let wb_left = compute_multi_tile_uv_rect(wb_rect, 18, 0, 0, atlas_w, atlas_h);
        let wb_right = compute_multi_tile_uv_rect(wb_rect, 18, 18, 0, atlas_w, atlas_h);
        assert_eq!(
            wb_left,
            [
                100.5 / atlas_w,
                200.5 / atlas_h,
                115.5 / atlas_w,
                215.5 / atlas_h
            ]
        );
        assert_eq!(
            wb_right,
            [
                118.5 / atlas_w,
                200.5 / atlas_h,
                133.5 / atlas_w,
                215.5 / atlas_h
            ]
        );
        assert!(wb_left[2] < wb_right[0]);

        // 2. Chest (Tile 21, 2x2 on 36x36 sheet)
        let chest_rect = make_rect(64, 64, 36, 36);
        let mut chest_uvs = Vec::new();
        for fy in [0i16, 18] {
            for fx in [0i16, 18] {
                let uv = compute_multi_tile_uv_rect(chest_rect, 21, fx, fy, atlas_w, atlas_h);
                assert!(uv[0] >= chest_rect.u0 && uv[2] <= chest_rect.u1);
                assert!(uv[1] >= chest_rect.v0 && uv[3] <= chest_rect.v1);
                assert!(((uv[2] - uv[0]) * atlas_w - 15.0).abs() < 1e-4);
                assert!(((uv[3] - uv[1]) * atlas_h - 15.0).abs() < 1e-4);
                chest_uvs.push(uv);
            }
        }
        assert_eq!(chest_uvs.len(), 4);
        for i in 0..chest_uvs.len() {
            for j in (i + 1)..chest_uvs.len() {
                assert_ne!(chest_uvs[i], chest_uvs[j]);
            }
        }

        // 3. Furnace (Tile 17, 3x2 on 54x36 sheet)
        let furnace_rect = make_rect(128, 32, 54, 36);
        let mut furnace_uvs = Vec::new();
        for fy in [0i16, 18] {
            for fx in [0i16, 18, 36] {
                let uv = compute_multi_tile_uv_rect(furnace_rect, 17, fx, fy, atlas_w, atlas_h);
                assert!(uv[0] >= furnace_rect.u0 && uv[2] <= furnace_rect.u1);
                assert!(uv[1] >= furnace_rect.v0 && uv[3] <= furnace_rect.v1);
                furnace_uvs.push(uv);
            }
        }
        assert_eq!(furnace_uvs.len(), 6);
        for i in 0..furnace_uvs.len() {
            for j in (i + 1)..furnace_uvs.len() {
                assert_ne!(furnace_uvs[i], furnace_uvs[j]);
            }
        }

        // 4. Bed (Tile 79, 4x2 on 72x36 sheet)
        let bed_rect = make_rect(256, 128, 72, 36);
        let mut bed_uvs = Vec::new();
        for fy in [0i16, 18] {
            for fx in [0i16, 18, 36, 54] {
                let uv = compute_multi_tile_uv_rect(bed_rect, 79, fx, fy, atlas_w, atlas_h);
                assert!(uv[0] >= bed_rect.u0 && uv[2] <= bed_rect.u1);
                assert!(uv[1] >= bed_rect.v0 && uv[3] <= bed_rect.v1);
                bed_uvs.push(uv);
            }
        }
        assert_eq!(bed_uvs.len(), 8);
        for i in 0..bed_uvs.len() {
            for j in (i + 1)..bed_uvs.len() {
                assert_ne!(bed_uvs[i], bed_uvs[j]);
            }
        }

        // 5. Out-of-bounds frame_x/frame_y safely clamp within atlas bounds without collapsing width
        for (fx, fy) in [(-36i16, -18i16), (999, 999), (-1, 500)] {
            let uv = compute_multi_tile_uv_rect(wb_rect, 18, fx, fy, atlas_w, atlas_h);
            assert!(uv[0] >= wb_rect.u0 && uv[2] <= wb_rect.u1);
            assert!(uv[1] >= wb_rect.v0 && uv[3] <= wb_rect.v1);
            assert!(((uv[2] - uv[0]) * atlas_w - 15.0).abs() < 1e-4);
            assert!(((uv[3] - uv[1]) * atlas_h - 15.0).abs() < 1e-4);
        }

        // 6. Standalone 16x16 fallback sheet is never clipped or distorted even for non-zero frames
        let fallback_16 = make_rect(400, 400, 16, 16);
        let expected_full = [
            400.5 / atlas_w,
            400.5 / atlas_h,
            415.5 / atlas_w,
            415.5 / atlas_h,
        ];
        assert_eq!(
            compute_multi_tile_uv_rect(fallback_16, 18, 18, 0, atlas_w, atlas_h),
            expected_full
        );
        assert_eq!(
            compute_multi_tile_uv_rect(fallback_16, 79, 54, 18, atlas_w, atlas_h),
            expected_full
        );
    }

    #[test]
    fn test_npc_and_projectile_sprite_slicing_and_gore_fade() {
        let atlas_w = 2048.0_f32;
        let atlas_h = 2048.0_f32;
        let make_rect = |px: u32, py: u32, w: u32, h: u32| AtlasRect {
            u0: px as f32 / atlas_w,
            v0: py as f32 / atlas_h,
            u1: (px + w) as f32 / atlas_w,
            v1: (py + h) as f32 / atlas_h,
            pixel_x: px,
            pixel_y: py,
            width: w,
            height: h,
        };

        // Guide (NPC 22, 26 frames on 40x1456 retail sheet): exact 40x56 aspect ratio, horizontal flip
        let guide_rect = make_rect(20, 20, 40, 26 * 56);
        let (uv0_l, sz0) =
            compute_npc_sprite_frame_slice(guide_rect, 22, 0, false, atlas_w, atlas_h);
        let (uv0_r, _) = compute_npc_sprite_frame_slice(guide_rect, 22, 0, true, atlas_w, atlas_h);
        let (uv5_l, sz5) =
            compute_npc_sprite_frame_slice(guide_rect, 22, 5, false, atlas_w, atlas_h);
        let (uv26_l, _) =
            compute_npc_sprite_frame_slice(guide_rect, 22, 26, false, atlas_w, atlas_h);
        assert_eq!(sz0, Vec2::new(40.0, 56.0));
        assert_eq!(sz5, Vec2::new(40.0, 56.0));
        assert_eq!(uv0_l[0], uv0_r[2]);
        assert_eq!(uv0_l[2], uv0_r[0]);
        assert!(
            uv5_l[1] > uv0_l[3],
            "frame 5 must sit strictly below frame 0"
        );
        assert_eq!(uv26_l, uv0_l, "frame 26 must wrap to frame 0");

        // Demon Eye (NPC 2, 2 frames on 38x48 sheet)
        let eye_rect = make_rect(100, 100, 38, 48);
        let (eye_f0, eye_sz) =
            compute_npc_sprite_frame_slice(eye_rect, 2, 0, false, atlas_w, atlas_h);
        let (eye_f1, _) = compute_npc_sprite_frame_slice(eye_rect, 2, 1, false, atlas_w, atlas_h);
        assert_eq!(eye_sz, Vec2::new(38.0, 24.0));
        assert!(eye_f1[1] > eye_f0[3]);

        // Tiny fallback <= 24px tall skips vertical slicing
        let tiny_fallback = make_rect(200, 200, 20, 20);
        let (_, tiny_sz) =
            compute_npc_sprite_frame_slice(tiny_fallback, 2, 1, false, atlas_w, atlas_h);
        assert_eq!(tiny_sz, Vec2::new(20.0, 20.0));

        // Negative netIDs map to base NPC sprites
        assert_eq!(resolve_npc_base_sprite_id(-3), 1);
        assert_eq!(resolve_npc_base_sprite_id(-26), 3);
        assert_eq!(resolve_npc_base_sprite_id(-46), 2);

        // Projectiles: Flamelash (Proj 34, 6 frames on 16x96) & Blue Fairy (Proj 72, 4 frames on 18x72)
        let flamelash_rect = make_rect(300, 300, 16, 96);
        let (fl_f0, fl_sz) =
            compute_projectile_sprite_frame_slice(flamelash_rect, 34, 0, atlas_w, atlas_h);
        let (fl_f3, _) =
            compute_projectile_sprite_frame_slice(flamelash_rect, 34, 3, atlas_w, atlas_h);
        assert_eq!(fl_sz, Vec2::new(16.0, 16.0));
        assert!(fl_f3[1] > fl_f0[3]);

        // Compact 16x16 projectile fallback skips vertical slicing
        let proj_fb = make_rect(400, 400, 16, 16);
        let (_, proj_fb_sz) =
            compute_projectile_sprite_frame_slice(proj_fb, 34, 2, atlas_w, atlas_h);
        assert_eq!(proj_fb_sz, Vec2::new(16.0, 16.0));

        // Velocity-aligned projectile rotation
        let right_angle = compute_projectile_rotation(34, 0.0, Vec2::new(8.0, 0.0));
        assert!(right_angle.abs() < 1e-5);
        let down_angle = compute_projectile_rotation(34, 0.0, Vec2::new(0.0, 8.0));
        assert!((down_angle - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        let arrow_right = compute_projectile_rotation(1, 0.0, Vec2::new(10.0, 0.0));
        assert!((arrow_right - std::f32::consts::FRAC_PI_2).abs() < 1e-5);

        // Physics gore linear fade-out over the last 60 ticks
        assert!((gore_fade_alpha(120, 255) - 1.0).abs() < 1e-5);
        assert!((gore_fade_alpha(60, 255) - 1.0).abs() < 1e-5);
        assert!((gore_fade_alpha(30, 255) - 0.5).abs() < 1e-5);
        assert!((gore_fade_alpha(0, 255) - 0.0).abs() < 1e-5);
    }

    #[test]
    fn test_layered_player_wing_frames_weapon_use_styles_dyes_and_sleep_pose() {
        // 1. Wing frame selection (4-frame sheet)
        assert_eq!(wing_frame_index(false, 0.0, 0.0, 4), 0);
        assert_eq!(wing_frame_index(false, 0.0, 2.5, 4), 0);
        assert_eq!(wing_frame_index(true, 2.0, 0.5, 4), 2); // Gliding holds frame 2
        let mut seen = [false; 4];
        for step in 0..20 {
            let f = wing_frame_index(true, -4.0, step as f32 * 0.05, 4);
            assert!(f < 4);
            seen[usize::from(f)] = true;
        }
        assert!(
            seen.iter().all(|&s| s),
            "ascending wings must cycle all 4 frames"
        );

        // 2. Weapon useStyle transforms
        let pos = WorldPos::new(100.0, 200.0);
        let item_size = Vec2::new(32.0, 32.0);

        // useStyle 1 (Swing): sweeps -115° to +45° (mirrored by facing)
        let sw_r0 = compute_weapon_use_transform(1, 0.0, Direction::Right, pos, item_size, None);
        let sw_r1 = compute_weapon_use_transform(1, 1.0, Direction::Right, pos, item_size, None);
        assert!((sw_r0.rotation - (-115.0_f32).to_radians()).abs() < 1e-4);
        assert!((sw_r1.rotation - (45.0_f32).to_radians()).abs() < 1e-4);

        let sw_l0 = compute_weapon_use_transform(1, 0.0, Direction::Left, pos, item_size, None);
        let sw_l1 = compute_weapon_use_transform(1, 1.0, Direction::Left, pos, item_size, None);
        assert!((sw_l0.rotation - 115.0_f32.to_radians()).abs() < 1e-4);
        assert!((sw_l1.rotation - (-45.0_f32).to_radians()).abs() < 1e-4);

        // useStyle 3 (Shortsword Thrust): peaks forward at t = 0.5
        let th_0 = compute_weapon_use_transform(3, 0.0, Direction::Right, pos, item_size, None);
        let th_mid = compute_weapon_use_transform(3, 0.5, Direction::Right, pos, item_size, None);
        let th_1 = compute_weapon_use_transform(3, 1.0, Direction::Right, pos, item_size, None);
        assert!(th_mid.center.x > th_0.center.x + 15.0);
        assert!(th_mid.center.x > th_1.center.x + 15.0);

        let th_l_mid = compute_weapon_use_transform(3, 0.5, Direction::Left, pos, item_size, None);
        assert!(th_l_mid.center.x < th_l_mid.pivot.x - 15.0);

        // useStyle 5 (Shoot / Aim): points toward aim with recoil at t = 0.0
        let aim_0 =
            compute_weapon_use_transform(5, 0.0, Direction::Right, pos, item_size, Some(-0.25));
        let aim_mid =
            compute_weapon_use_transform(5, 0.6, Direction::Right, pos, item_size, Some(-0.25));
        assert!((aim_mid.rotation - (-0.25)).abs() < 1e-5);
        assert!(
            aim_mid.center.distance(aim_mid.pivot) > aim_0.center.distance(aim_0.pivot),
            "recoil at start of shot should retract weapon relative to steady hold"
        );

        // useStyle 2 / 4 / 9 (Drink / HoldUp / Eat): lifts item above shoulder during use
        for style in [2u8, 4, 9] {
            let lift =
                compute_weapon_use_transform(style, 0.5, Direction::Right, pos, item_size, None);
            assert!(
                lift.center.y < lift.pivot.y - 8.0,
                "useStyle {style} should raise item toward head/mouth"
            );
        }

        // 3. Bed sleeping pose rotation
        assert_eq!(compute_sleeping_pose_rotation(false, Direction::Right), 0.0);
        assert_eq!(compute_sleeping_pose_rotation(false, Direction::Left), 0.0);
        assert!(
            (compute_sleeping_pose_rotation(true, Direction::Right) + std::f32::consts::FRAC_PI_2)
                .abs()
                < 1e-6
        );
        assert!(
            (compute_sleeping_pose_rotation(true, Direction::Left) - std::f32::consts::FRAC_PI_2)
                .abs()
                < 1e-6
        );

        // 4. Armor dye tint modulation
        assert_eq!(armor_dye_tint(0, 0.0), [1.0, 1.0, 1.0, 1.0]);
        let red_dye = armor_dye_tint(1007, 0.0);
        assert!(red_dye[0] > red_dye[1] && red_dye[0] > red_dye[2]);
        let shadow_dye = armor_dye_tint(3556, 0.0);
        assert!(shadow_dye[0] < 0.2 && shadow_dye[1] < 0.2 && shadow_dye[2] < 0.2);
        assert_ne!(armor_dye_tint(1063, 0.0), armor_dye_tint(1063, 0.7));
    }

    #[test]
    fn test_weather_moon_phases_and_waterfall_detection() {
        let w = WeatherVisualState::default();
        assert_eq!(w.rain_intensity, 0.0);
        assert_eq!(w.wind_speed, 0.0);
        assert!(!w.is_snow_biome);
        assert!(!w.is_sandstorm);
        assert!(!w.is_lantern_night);
        assert!(!w.is_blood_moon);
        assert!(!w.is_eclipse);
        assert_eq!(w.moon_phase, 0);
        assert!(w.biome_bg_id.is_none());

        // 8-phase moon illumination curve
        assert!((moon_phase_illumination(0) - 1.0).abs() < 1e-6);
        assert!((moon_phase_illumination(1) - 0.75).abs() < 1e-6);
        assert!((moon_phase_illumination(2) - 0.50).abs() < 1e-6);
        assert!((moon_phase_illumination(3) - 0.25).abs() < 1e-6);
        assert!((moon_phase_illumination(4) - 0.0).abs() < 1e-6);
        assert!((moon_phase_illumination(5) - 0.25).abs() < 1e-6);
        assert!((moon_phase_illumination(6) - 0.50).abs() < 1e-6);
        assert!((moon_phase_illumination(7) - 0.75).abs() < 1e-6);

        // Waterfall source detection: half-block overflow and solid ledge with air below
        let world = WorldMap::new(32, 32);
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 200);
        world.set_tile(TilePos::new(10, 10), water);

        let mut half_dam = Tile::EMPTY;
        half_dam.set_active(true);
        half_dam.tile_id = 1;
        half_dam.set_slope(SlopeType::HalfBrick);
        world.set_tile(TilePos::new(11, 10), half_dam);
        assert_eq!(
            detect_waterfall_source(&world, TilePos::new(11, 10)),
            Some((LiquidType::Water, 12, true))
        );

        // Solid ledge adjacent to lava with open air underneath triggers lava fall
        let mut lava = Tile::EMPTY;
        lava.set_liquid(LiquidType::Lava, 180);
        world.set_tile(TilePos::new(5, 10), lava);

        let mut ledge = Tile::EMPTY;
        ledge.set_active(true);
        ledge.tile_id = 1;
        world.set_tile(TilePos::new(6, 10), ledge);
        assert_eq!(
            detect_waterfall_source(&world, TilePos::new(6, 10)),
            Some((LiquidType::Lava, 6, false))
        );

        // Adding a solid tile underneath the solid ledge stops seepage waterfall
        world.set_tile(TilePos::new(6, 11), ledge);
        assert_eq!(detect_waterfall_source(&world, TilePos::new(6, 10)), None);
    }

    #[test]
    fn test_compute_sky_gradient_stops_seamless_day_twilight_and_night() {
        let (z_day, m_day, h_day) = compute_sky_gradient_stops(
            true,
            27_000.0,
            [1.0; 4],
            SkyBiome::Forest,
            false,
            false,
            0.0,
            0.0,
        );
        // Daytime sky transitions smoothly from deeper zenith azure -> bright mid-sky -> pale horizon haze.
        assert!(z_day[2] > z_day[0], "zenith should be azure blue");
        assert!(m_day[0] > z_day[0] && h_day[0] > m_day[0]);
        assert!(m_day[1] > z_day[1] && h_day[1] > m_day[1]);
        assert!(h_day[2] >= m_day[2] && m_day[2] >= z_day[2]);

        // Sunset warms horizon significantly compared to midday.
        let (_z_dusk, m_dusk, h_dusk) = compute_sky_gradient_stops(
            true,
            53_200.0,
            [1.0; 4],
            SkyBiome::Forest,
            false,
            false,
            0.0,
            0.0,
        );
        assert!(
            h_dusk[0] > h_dusk[2] + 0.30,
            "sunset horizon should glow warm"
        );
        assert!(m_dusk[0] > m_day[0] + 0.25);

        // Nighttime Blood Moon produces dark crimson zenith -> bright crimson horizon.
        let (z_bm, m_bm, h_bm) = compute_sky_gradient_stops(
            false,
            16_200.0,
            [1.0; 4],
            SkyBiome::Forest,
            true,
            false,
            0.0,
            0.0,
        );
        assert!(z_bm[0] < m_bm[0] && m_bm[0] < h_bm[0]);
        assert!(h_bm[0] > h_bm[1] * 3.0);

        // All channels remain clamped within 0.0..=1.0 across biomes and states.
        for &(day, tod, bm, ec) in &[
            (true, 16_200.0, false, false),
            (true, 16_200.0, false, true),
            (false, 16_200.0, false, false),
            (false, 500.0, false, false),
        ] {
            for biome in [
                SkyBiome::Forest,
                SkyBiome::Desert,
                SkyBiome::Snow,
                SkyBiome::Hallow,
                SkyBiome::Aether,
                SkyBiome::Mushroom,
            ] {
                let (z, m, h) =
                    compute_sky_gradient_stops(day, tod, [1.0; 4], biome, bm, ec, 0.5, 0.4);
                for stop in [z, m, h] {
                    for ch in stop {
                        assert!((0.0..=1.0).contains(&ch), "out of range channel: {stop:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn test_compute_tile_corner_lights_torch_boundary_and_illuminant() {
        let mut lm = LightMap::new(TilePos::new(0, 0), 8, 8);
        // Dark cave on left (x <= 3), warm torch glow on right (x >= 4, especially at (4, 3)).
        lm.set(TilePos::new(3, 3), LightColor::new(0.4, 0.3, 0.2));
        lm.set(TilePos::new(4, 3), LightColor::new(1.0, 0.8, 0.4));
        lm.set(TilePos::new(4, 2), LightColor::new(0.8, 0.6, 0.3));
        lm.set(TilePos::new(3, 2), LightColor::new(0.2, 0.15, 0.1));

        let corners = compute_tile_corner_lights(&lm, TilePos::new(3, 3), false);
        let [tl, tr, br, bl] = corners;

        // Top-right faces the brightest torch cells (4,3) and (4,2), so it is strictly brighter than top-left & bottom-left.
        assert!(tr[0] > tl[0] && tr[1] > tl[1] && tr[2] > tl[2]);
        assert!(tr[0] > bl[0] && br[0] > bl[0]);
        // Warm RGB tint preserved on torch-facing corner (R > G > B).
        assert!(tr[0] > tr[1] && tr[1] > tr[2]);

        // Exact formula check on top-right: 0.5 * center + 0.5 * avg(u, tr, r, c)
        let expected_tr_r = 0.5 * 0.4 + 0.5 * ((0.2 + 0.8 + 1.0 + 0.4) * 0.25);
        assert!(
            (tr[0] - expected_tr_r).abs() < 1e-5,
            "expected TR red {expected_tr_r}, got {}",
            tr[0]
        );

        // Illuminant coating returns fullbright [1.0, 1.0, 1.0] on all 4 corners even in pitch darkness.
        let fullbright = compute_tile_corner_lights(&lm, TilePos::new(1, 1), true);
        assert_eq!(fullbright, [[1.0, 1.0, 1.0]; 4]);
    }

    #[test]
    fn test_mining_crack_stage_thresholds() {
        assert_eq!(mining_crack_stage(-0.5), None);
        assert_eq!(mining_crack_stage(0.0), None);
        assert_eq!(mining_crack_stage(0.01), None);
        assert_eq!(mining_crack_stage(f32::NAN), None);
        assert_eq!(mining_crack_stage(0.02), Some(0));
        assert_eq!(mining_crack_stage(0.24), Some(0));
        assert_eq!(mining_crack_stage(0.25), Some(1));
        assert_eq!(mining_crack_stage(0.49), Some(1));
        assert_eq!(mining_crack_stage(0.50), Some(2));
        assert_eq!(mining_crack_stage(0.74), Some(2));
        assert_eq!(mining_crack_stage(0.75), Some(3));
        assert_eq!(mining_crack_stage(1.0), Some(3));
    }

    #[test]
    fn test_format_item_tooltip_lines_canonical_items_and_prefixes() {
        // 1. Zenith (4956) — base & Legendary (81)
        let zenith = format_item_tooltip_lines(4956, 0, 1, false);
        assert_eq!(zenith[0].0, "Zenith");
        assert_eq!(zenith[0].1, rarity_color(10));
        let z_texts: Vec<&str> = zenith.iter().map(|(s, _)| s.as_str()).collect();
        assert!(z_texts.contains(&"190 melee damage"), "got: {z_texts:?}");
        assert!(
            z_texts.contains(&"14% critical strike chance"),
            "got: {z_texts:?}"
        );
        assert!(z_texts.contains(&"Insanely fast speed"), "got: {z_texts:?}");
        assert!(z_texts.contains(&"Strong knockback"), "got: {z_texts:?}");
        assert!(z_texts.contains(&"Sell value: 20 gold"), "got: {z_texts:?}");

        let leg_zenith = format_item_tooltip_lines(4956, 81, 1, false);
        assert_eq!(leg_zenith[0].0, "Legendary Zenith");
        assert_eq!(leg_zenith[0].1, rarity_color(11)); // Rarity 10 shifted +2 clamped to 11
        let lz_texts: Vec<&str> = leg_zenith.iter().map(|(s, _)| s.as_str()).collect();
        assert!(lz_texts.contains(&"219 melee damage"), "got: {lz_texts:?}");
        assert!(
            lz_texts.contains(&"19% critical strike chance"),
            "got: {lz_texts:?}"
        );
        assert!(
            lz_texts.contains(&"Very strong knockback"),
            "got: {lz_texts:?}"
        );
        assert!(
            lz_texts.contains(&"Sell value: 42 gold"),
            "got: {lz_texts:?}"
        );

        // 2. Copper Pickaxe (3509)
        let pick = format_item_tooltip_lines(3509, 0, 1, false);
        assert_eq!(pick[0].0, "Copper Pickaxe");
        let p_texts: Vec<&str> = pick.iter().map(|(s, _)| s.as_str()).collect();
        assert!(p_texts.contains(&"4 melee damage"), "got: {p_texts:?}");
        assert!(p_texts.contains(&"35% pickaxe power"), "got: {p_texts:?}");
        assert!(p_texts.contains(&"Very fast speed"), "got: {p_texts:?}");
        assert!(p_texts.contains(&"No knockback"), "got: {p_texts:?}");
        assert!(
            p_texts.contains(&"Sell value: 1 silver"),
            "got: {p_texts:?}"
        );

        // 3. Lesser Healing Potion (28)
        let pot = format_item_tooltip_lines(28, 0, 5, true);
        assert_eq!(pot[0].0, "Lesser Healing Potion (5)");
        let pot_texts: Vec<&str> = pot.iter().map(|(s, _)| s.as_str()).collect();
        assert!(
            pot_texts.contains(&"Restores 50 life"),
            "got: {pot_texts:?}"
        );
        assert!(pot_texts.contains(&"Consumable"), "got: {pot_texts:?}");
        assert!(pot_texts.contains(&"Material"), "got: {pot_texts:?}");
        assert!(
            pot_texts.contains(&"Sell value: 60 copper"),
            "got: {pot_texts:?}"
        );

        // 4. Hermes Boots (54) — base & Warding (65)
        let boots = format_item_tooltip_lines(54, 0, 1, false);
        assert_eq!(boots[0].0, "Hermes Boots");
        assert_eq!(boots[0].1, rarity_color(1));
        let b_texts: Vec<&str> = boots.iter().map(|(s, _)| s.as_str()).collect();
        assert!(b_texts.contains(&"Equipable"), "got: {b_texts:?}");
        assert!(b_texts.contains(&"Sell value: 1 gold"), "got: {b_texts:?}");

        let warding_boots = format_item_tooltip_lines(54, 65, 1, false);
        assert_eq!(warding_boots[0].0, "Warding Hermes Boots");
        assert!(warding_boots.iter().any(|(s, _)| s == "+4 defense"));

        // 5. Dirt Block (2) — zero value omits Sell value line, material flag included
        let dirt = format_item_tooltip_lines(2, 0, 99, true);
        assert_eq!(dirt[0].0, "Dirt Block (99)");
        let d_texts: Vec<&str> = dirt.iter().map(|(s, _)| s.as_str()).collect();
        assert!(d_texts.contains(&"Consumable"), "got: {d_texts:?}");
        assert!(d_texts.contains(&"Material"), "got: {d_texts:?}");
        assert!(
            !d_texts.iter().any(|s| s.starts_with("Sell value:")),
            "zero-value Dirt Block should omit sell value: {d_texts:?}"
        );

        // 6. Copper Axe (3506) — raw axe power 7 displays as 35% axe power
        let axe = format_item_tooltip_lines(3506, 0, 1, false);
        assert!(axe.iter().any(|(s, _)| s == "35% axe power"));
    }

    #[test]
    fn test_happiness_dialogue_button_rect_layout_non_overlapping() {
        for viewport_w in [800.0_f32, 1280.0, 1920.0] {
            let win_x = (viewport_w - 420.0) * 0.5;
            let (h_pos, h_size) = happiness_dialogue_button_rect(viewport_w);
            assert_eq!(
                (h_pos, h_size),
                WorldRenderer::happiness_dialogue_button_rect(viewport_w)
            );
            assert_eq!(h_pos.y, 138.0);
            assert_eq!(h_size.y, 24.0);
            assert!(h_size.x >= 80.0);

            // Must stay strictly inside the 420px dialogue window and clear of Reforge, Help (max x = win_x + 222), and Close (x = win_x + 348).
            let (reforge_pos, reforge_size) =
                WorldRenderer::reforge_dialogue_button_rect(viewport_w);
            let help_right_worst_case = win_x + 222.0;
            let close_left = win_x + 420.0 - 72.0;
            assert!(h_pos.x > reforge_pos.x + reforge_size.x);
            assert!(h_pos.x > help_right_worst_case);
            assert!(h_pos.x + h_size.x < close_left);
        }
    }
}
