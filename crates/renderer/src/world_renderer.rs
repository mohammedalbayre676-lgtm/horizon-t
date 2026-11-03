//! High-performance 2D WGPU tile map, liquid, and entity renderer.
//!
//! Features:
//! - Full Terraria XNB texture atlas integration (Dirt, Stone, Grass, Trees, Walls, Ores, Player).
//! - 47-state bitmask autotiler with slope geometry mapping.
//! - Tree trunk framing and leafy canopy rendering via `Tree_Tops_0`.
//! - Layered, direction-aware Terraria player character animation.
//! - Frustum culling and sub-pixel render interpolation.

use glam::{Mat4, Vec2};
use std::sync::Arc;
use terraria_asset_loader::prelude::{AssetManager, AtlasRect};
use terraria_core::constants::TILE_SIZE;
use terraria_core::coords::{ChunkPos, TilePos, WorldPos};
use terraria_core::ids::WallId;
use terraria_core::types::{Direction, SlopeType};
use terraria_entities::prelude::EntityManager;
use terraria_items::prelude::Inventory;
use terraria_lighting::prelude::{LightColor, LightMap};
use terraria_player::prelude::{PlayerState, PLAYER_WIDTH};
use terraria_world::prelude::{
    compute_tile_frame, is_frame_important, Tile, TileRegistry, WorldMap,
};
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::camera::Camera2D;
use crate::color_map::{get_liquid_color, get_tile_color, get_wall_color, player_colors};
use crate::pipeline::{CameraUniform, Vertex2D, SHADER_SOURCE};

/// Dynamic visual layer and HUD configuration.
#[derive(Clone)]
pub struct WorldRenderOptions<'a> {
    pub light_map: Option<&'a LightMap>,
    pub entities: Option<&'a EntityManager>,
    pub cursor_highlight: Option<(TilePos, bool, i32)>, // (tile, in_reach, damage_percent)
    pub show_hud: bool,
    pub show_crafting: bool,
    pub open_chest: Option<&'a [terraria_items::prelude::Item]>,
    pub active_npc_dialogue: Option<(&'a str, &'a str, bool, bool, bool)>, // (npc_name, text, has_shop, has_heal, has_curse)
    pub shop_items: Option<&'a [terraria_items::prelude::ShopItem]>,
    pub housing_query: Option<(TilePos, &'a str, bool)>, // (tile, message, is_suitable)
    pub ambient_tint: [f32; 4],
    pub is_daytime: bool,
}

impl<'a> Default for WorldRenderOptions<'a> {
    fn default() -> Self {
        Self {
            light_map: None,
            entities: None,
            cursor_highlight: None,
            show_hud: false,
            show_crafting: false,
            open_chest: None,
            active_npc_dialogue: None,
            shop_items: None,
            housing_query: None,
            ambient_tint: [1.0, 1.0, 1.0, 1.0],
            is_daytime: true,
        }
    }
}

/// Returns a 5x7 bitmap (7 rows of 5-bit row masks, MSB on left) for ASCII characters 32..=126.
fn glyph_5x7(c: char) -> [u8; 7] {
    match c {
        'A' | 'a' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' | 'b' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' | 'c' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' | 'd' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' | 'e' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' | 'f' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' | 'g' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' | 'h' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' | 'i' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' | 'j' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' | 'k' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' | 'l' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' | 'm' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' | 'n' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | 'o' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' | 'p' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' | 'q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' | 'r' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' | 's' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' | 't' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' | 'u' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' | 'v' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' | 'w' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' | 'x' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' | 'y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' | 'z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '\'' => [0b00100, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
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
    pub animation_time: f32,
}

impl WorldRenderer {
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
            animation_time: 0.0,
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

impl WorldRenderer {
    /// Resizes the surface and updates swapchain configuration.
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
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

        let (min_tx, min_ty, max_tx, max_ty) =
            camera.visible_tile_bounds(world.width_tiles as i32, world.height_tiles as i32, 2);

        let min_cx = min_tx.div_euclid(32);
        let max_cx = max_tx.div_euclid(32);
        let min_cy = min_ty.div_euclid(32);
        let max_cy = max_ty.div_euclid(32);

        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        let white_rect = self.asset_manager.atlas.white_rect();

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
                                    WallId(tile.wall_id),
                                    options.light_map,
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

        // Sub-pass C: Liquids (Water, Lava, Honey, Shimmer)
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
                                self.emit_liquid(TilePos::new(tx, ty), tile);
                            }
                        }
                    }
                }
            }
        }

        // Sub-pass D: Dropped Items, NPCs & Projectiles
        if let Some(entities) = options.entities {
            self.emit_dropped_items(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_npcs(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_projectiles(entities, atlas_w, atlas_h, white_rect, options.light_map);
        }

        // Sub-pass E: Target Cursor & Mining Damage Overlay
        if let Some((target_pos, in_reach, damage_pct)) = options.cursor_highlight {
            self.emit_cursor_highlight(
                target_pos, in_reach, damage_pct, atlas_w, atlas_h, white_rect,
            );
        }

        // Sub-pass F: Player Character Composite Model & Held Item
        self.emit_player(
            player,
            interpolated_player_pos,
            atlas_w,
            atlas_h,
            white_rect,
        );

        // Sub-pass G: Screen-Space Hotbar HUD & Health/Mana Bars
        if options.show_hud {
            self.emit_hotbar_hud(camera, player, atlas_w, atlas_h, white_rect);
            self.emit_equipment_ui(camera, player, atlas_w, atlas_h, white_rect);

            if let Some(entities) = options.entities {
                if let Some(boss) = entities.npcs.iter().find(|n| n.boss && n.active && n.hp > 0) {
                    self.emit_boss_bar(camera, boss, atlas_w, atlas_h, white_rect);
                }
            }

            if let Some(chest_items) = options.open_chest {
                self.emit_chest_ui(camera, chest_items, atlas_w, atlas_h, white_rect);
            }
        }

        // Sub-pass H: Screen-Space Crafting Menu
        if options.show_crafting {
            self.emit_crafting_menu(camera, &player.inventory, white_rect, atlas_w, atlas_h);
        }

        // Sub-pass I: Dialogue & Shop UI
        if let Some((npc_name, text, has_shop, has_heal, has_curse)) = options.active_npc_dialogue {
            self.emit_dialogue_ui(camera, npc_name, text, has_shop, has_heal, has_curse, white_rect);
            if let Some(shop_items) = options.shop_items {
                self.emit_shop_ui(camera, shop_items, atlas_w, atlas_h, white_rect);
            }
        }

        // Sub-pass J: Housing Query floating banner
        if let Some((query_pos, feedback, is_suitable)) = options.housing_query {
            self.emit_housing_query_ui(camera, query_pos, feedback, is_suitable, white_rect);
        }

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

        // 4. Dispatch Render Pass
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Frame Command Encoder"),
            });

        {
            let sky_color = if options.is_daytime {
                wgpu::Color {
                    r: (0.42 * options.ambient_tint[0] as f64).clamp(0.0, 1.0),
                    g: (0.68 * options.ambient_tint[1] as f64).clamp(0.0, 1.0),
                    b: (0.94 * options.ambient_tint[2] as f64).clamp(0.0, 1.0),
                    a: 1.0,
                }
            } else {
                wgpu::Color {
                    r: (0.04 * options.ambient_tint[0] as f64).clamp(0.02, 0.12),
                    g: (0.05 * options.ambient_tint[1] as f64).clamp(0.03, 0.16),
                    b: (0.14 * options.ambient_tint[2] as f64).clamp(0.06, 0.28),
                    a: 1.0,
                }
            };
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("World Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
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

            if index_count > 0 {
                render_pass.set_pipeline(&self.render_pipeline);
                render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                render_pass.set_bind_group(1, &self.diffuse_bind_group, &[]);
                render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                render_pass
                    .set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..index_count as u32, 0, 0..1);
            }
        }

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

        let (min_tx, min_ty, max_tx, max_ty) =
            camera.visible_tile_bounds(world.width_tiles as i32, world.height_tiles as i32, 2);

        let min_cx = min_tx.div_euclid(32);
        let max_cx = max_tx.div_euclid(32);
        let min_cy = min_ty.div_euclid(32);
        let max_cy = max_ty.div_euclid(32);

        let atlas_w = self.asset_manager.atlas.width as f32;
        let atlas_h = self.asset_manager.atlas.height as f32;
        let white_rect = self.asset_manager.atlas.white_rect();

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
                                    WallId(tile.wall_id),
                                    options.light_map,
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

        // Sub-pass C: Liquids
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
                                self.emit_liquid(TilePos::new(tx, ty), tile);
                            }
                        }
                    }
                }
            }
        }

        // Sub-pass D: Dropped Items, NPCs & Projectiles
        if let Some(entities) = options.entities {
            self.emit_dropped_items(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_npcs(entities, atlas_w, atlas_h, white_rect, options.light_map);
            self.emit_projectiles(entities, atlas_w, atlas_h, white_rect, options.light_map);
        }

        // Sub-pass E: Cursor Target & Mining Damage Overlay
        if let Some((target_pos, in_reach, damage_pct)) = options.cursor_highlight {
            self.emit_cursor_highlight(
                target_pos, in_reach, damage_pct, atlas_w, atlas_h, white_rect,
            );
        }

        // Sub-pass F: Player & Held Tool
        self.emit_player(
            player,
            interpolated_player_pos,
            atlas_w,
            atlas_h,
            white_rect,
        );

        // Sub-pass G: Screen-Space Hotbar HUD & Health/Mana Bars
        if options.show_hud {
            self.emit_hotbar_hud(camera, player, atlas_w, atlas_h, white_rect);
            self.emit_equipment_ui(camera, player, atlas_w, atlas_h, white_rect);

            if let Some(entities) = options.entities {
                if let Some(boss) = entities.npcs.iter().find(|n| n.boss && n.active && n.hp > 0) {
                    self.emit_boss_bar(camera, boss, atlas_w, atlas_h, white_rect);
                }
            }

            if let Some(chest_items) = options.open_chest {
                self.emit_chest_ui(camera, chest_items, atlas_w, atlas_h, white_rect);
            }
        }

        // Sub-pass H: Screen-Space Crafting Menu
        if options.show_crafting {
            self.emit_crafting_menu(camera, &player.inventory, white_rect, atlas_w, atlas_h);
        }

        // Sub-pass I: Dialogue & Shop UI
        if let Some((npc_name, text, has_shop, has_heal, has_curse)) = options.active_npc_dialogue {
            self.emit_dialogue_ui(camera, npc_name, text, has_shop, has_heal, has_curse, white_rect);
            if let Some(shop_items) = options.shop_items {
                self.emit_shop_ui(camera, shop_items, atlas_w, atlas_h, white_rect);
            }
        }

        // Sub-pass J: Housing Query floating banner
        if let Some((query_pos, feedback, is_suitable)) = options.housing_query {
            self.emit_housing_query_ui(camera, query_pos, feedback, is_suitable, white_rect);
        }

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

        {
            let sky_color = if options.is_daytime {
                wgpu::Color {
                    r: (0.42 * options.ambient_tint[0] as f64).clamp(0.0, 1.0),
                    g: (0.68 * options.ambient_tint[1] as f64).clamp(0.0, 1.0),
                    b: (0.94 * options.ambient_tint[2] as f64).clamp(0.0, 1.0),
                    a: 1.0,
                }
            } else {
                wgpu::Color {
                    r: (0.04 * options.ambient_tint[0] as f64).clamp(0.02, 0.12),
                    g: (0.05 * options.ambient_tint[1] as f64).clamp(0.03, 0.16),
                    b: (0.14 * options.ambient_tint[2] as f64).clamp(0.06, 0.28),
                    a: 1.0,
                }
            };
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Capture Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &capture_view,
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

            if index_count > 0 {
                render_pass.set_pipeline(&self.render_pipeline);
                render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
                render_pass.set_bind_group(1, &self.diffuse_bind_group, &[]);
                render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                render_pass
                    .set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..index_count as u32, 0, 0..1);
            }
        }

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
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x1, y0],
            uv: [u1, v0],
            color,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x1, y1],
            uv: [u1, v1],
            color,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [x0, y1],
            uv: [u0, v1],
            color,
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
        let base_index = self.cpu_vertices.len() as u32;

        self.cpu_vertices.push(Vertex2D {
            position: [p0.x, p0.y],
            uv: uv0,
            color,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [p1.x, p1.y],
            uv: uv1,
            color,
        });
        self.cpu_vertices.push(Vertex2D {
            position: [p2.x, p2.y],
            uv: uv2,
            color,
        });

        self.cpu_indices
            .extend_from_slice(&[base_index, base_index + 1, base_index + 2]);
    }

    /// Emits a background wall tile using genuine Terraria wall framing.
    #[inline]
    fn emit_wall(
        &mut self,
        pos: TilePos,
        wall_id: WallId,
        light_map: Option<&LightMap>,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let px = pos.x as f32 * TILE_SIZE;
        let py = pos.y as f32 * TILE_SIZE;

        let wall_rect = self.asset_manager.get_wall_atlas_rect(wall_id.0);
        let (uv, base_tint) = match wall_rect {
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

        let tint = if let Some(lm) = light_map {
            let l = lm.get(pos);
            [
                base_tint[0] * (l.r * 0.85).clamp(0.04, 1.0),
                base_tint[1] * (l.g * 0.85).clamp(0.04, 1.0),
                base_tint[2] * (l.b * 0.85).clamp(0.04, 1.0),
                base_tint[3],
            ]
        } else {
            base_tint
        };

        self.emit_quad(Vec2::new(px, py), Vec2::splat(TILE_SIZE), uv, tint);
    }

    /// Emits a foreground solid tile, tree trunk & crown, or sloped geometry.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn emit_tile(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        tile: &Tile,
        _registry: &TileRegistry,
        light_map: Option<&LightMap>,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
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

        let tile_rect = self.asset_manager.get_tile_atlas_rect(tile.tile_id);
        let (uv_rect, base_tint) = match tile_rect {
            Some(rect) => {
                let uv = rect.sub_uv(fx as i32, fy as i32, 16, 16, atlas_w, atlas_h);
                (uv, [1.0, 1.0, 1.0, 1.0])
            }
            None => {
                let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
                let color = get_tile_color(tile_id, pos.x, pos.y, self.animation_time);
                (white_uv, color)
            }
        };

        let tint = if let Some(lm) = light_map {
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

        // Tree trunk, roots, leafy side branches & canopy specialized handling (Forest, Sakura, Yellow Willow, Ash, Gem)
        if matches!(tile.tile_id, 5 | 596 | 616 | 634 | 583..=589) {
            let (branch_sheet, tops_sheet, crown_w, crown_h, crown_stride, crown_dx, crown_dy) =
                match tile.tile_id {
                    596 => ("Tree_Branches_29", "Tree_Tops_29", 118, 96, 120, -51.0, -80.0),
                    616 => ("Tree_Branches_30", "Tree_Tops_30", 118, 96, 120, -51.0, -80.0),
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
                let tree_uv = rect.sub_uv(sample_fx, sample_fy, 20, 20, atlas_w, atlas_h);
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

        let [u0, v0, u1, v1] = uv_rect;

        match tile.slope() {
            SlopeType::None => {
                let draw_y = match tile.tile_id {
                    73 | 82 | 83 | 84 | 185 | 186 | 187 => py + 2.0,
                    _ => py,
                };
                self.emit_quad(Vec2::new(px, draw_y), Vec2::splat(TILE_SIZE), uv_rect, tint);
            }

            SlopeType::HalfBrick => {
                // Top half is air, bottom half is solid.
                // Preserve top surface features (like grass turf) on the half-brick:
                let half_v1 = v0 + (v1 - v0) * 0.5;
                self.emit_quad(
                    Vec2::new(px, py + TILE_SIZE * 0.5),
                    Vec2::new(TILE_SIZE, TILE_SIZE * 0.5),
                    [u0, v0, u1, half_v1],
                    tint,
                );
            }

            SlopeType::SlopeDownRight => {
                // Solid on Left and Bottom: slopes down from (px, py) to (px + 16, py + 16)
                self.emit_triangle(
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    Vec2::new(px, py + TILE_SIZE),
                    [u0, v0],
                    [u1, v0],
                    [u0, v1],
                    tint,
                );
            }

            SlopeType::SlopeDownLeft => {
                // Solid on Right and Bottom: slopes down from (px + 16, py) to (px, py + 16)
                self.emit_triangle(
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    Vec2::new(px, py + TILE_SIZE),
                    [u1, v0],
                    [u1, v1],
                    [u0, v0],
                    tint,
                );
            }

            SlopeType::SlopeUpRight => {
                self.emit_triangle(
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    [u0, v0],
                    [u1, v0],
                    [u1, v1],
                    tint,
                );
            }

            SlopeType::SlopeUpLeft => {
                self.emit_triangle(
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px, py + TILE_SIZE),
                    [u0, v0],
                    [u1, v0],
                    [u0, v1],
                    tint,
                );
            }
        }
    }

    /// Emits a liquid simulation cell.
    #[inline]
    fn emit_liquid(&mut self, pos: TilePos, tile: &Tile) {
        let (kind, amount) = tile.liquid();
        if amount == 0 {
            return;
        }

        let px = pos.x as f32 * TILE_SIZE;
        let py = pos.y as f32 * TILE_SIZE;
        let fill_ratio = amount as f32 / 255.0;
        let height = fill_ratio * TILE_SIZE;
        let top_offset = TILE_SIZE - height;

        let color = get_liquid_color(kind);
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
    }

    /// Emits the player character using authentic layered Terraria sprite sheets.
    fn emit_player(
        &mut self,
        player: &PlayerState,
        render_pos: WorldPos,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let px = render_pos.x();
        let py = render_pos.y();

        // 1. Determine animation frame: Frame 0 = idle, Frame 5 = in air, Frames 6..19 = walking
        let is_in_air = player.body.velocity.y.abs() > 0.1;
        let is_moving = player.body.velocity.x.abs() > 0.1;

        let frame_idx = if is_in_air {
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

        // Check equipped armor in slots 0 (Head), 1 (Body), 2 (Legs)
        let head_item_id = player.inventory.armor[0].id.0;
        let body_item_id = player.inventory.armor[1].id.0;
        let legs_item_id = player.inventory.armor[2].id.0;

        let head_armor_tex = match head_item_id {
            89 => Some("Armor_Head_1"),  // Copper Helmet
            90 => Some("Armor_Head_2"),  // Iron Helmet
            91 => Some("Armor_Head_3"),  // Silver Helmet
            92 => Some("Armor_Head_4"),  // Gold Helmet
            102 => Some("Armor_Head_5"), // Shadow Helmet
            151 => Some("Armor_Head_7"), // Necro Helmet
            123 => Some("Armor_Head_10"), // Meteor Helmet
            _ => None,
        };

        let legs_armor_tex = match legs_item_id {
            76 => Some("Armor_Legs_1"),  // Copper Greaves
            77 => Some("Armor_Legs_2"),  // Iron Greaves
            78 => Some("Armor_Legs_3"),  // Silver Greaves
            79 => Some("Armor_Legs_4"),  // Gold Greaves
            100 => Some("Armor_Legs_5"), // Shadow Greaves
            153 => Some("Armor_Legs_7"), // Necro Greaves
            125 => Some("Armor_Legs_10"), // Meteor Leggings
            _ => None,
        };

        let shirt_color = match body_item_id {
            80 => [0.85, 0.52, 0.28, 1.0],  // Copper Chainmail
            81 => [0.75, 0.78, 0.82, 1.0],  // Iron Chainmail
            82 => [0.88, 0.92, 0.96, 1.0],  // Silver Chainmail
            83 => [0.95, 0.82, 0.25, 1.0],  // Gold Chainmail
            101 => [0.42, 0.28, 0.68, 1.0], // Shadow Scalemail
            152 => [0.78, 0.76, 0.68, 1.0], // Necro Breastplate
            124 => [0.72, 0.35, 0.28, 1.0], // Meteor Suit
            _ => player_colors::SHIRT,
        };

        let legs_layer_name = legs_armor_tex.unwrap_or("Player_0_11");
        let legs_tint = if legs_armor_tex.is_some() {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            player_colors::PANTS
        };

        let head_top_layer = head_armor_tex.unwrap_or("Player_Hair_1");
        let head_top_tint = if head_armor_tex.is_some() {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            player_colors::HAIR
        };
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
        let (arm_col, arm_row): (i32, i32) = if player.item_animation_ticks > 0 {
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

        // Terraria player layers drawn back-to-front with exact (col_x, row_y) per sheet layout:
        let layers: [(&str, [f32; 4], i32, i32); 12] = [
            ("Player_0_10", player_colors::SKIN, 0, frame_y),        // Legs skin (40x1120)
            (legs_layer_name, legs_tint, 0, frame_y),                // Pants or Armor Greaves (40x1120)
            ("Player_0_12", player_colors::SHOES, 0, frame_y),       // Shoes (40x1120)
            ("Player_0_3", player_colors::SKIN, 0, 0),               // Torso skin (360x224, col 0 row 0)
            ("Player_0_6", shirt_color, 0, 0),                       // Shirt / Breastplate (360x224, col 0 row 0)
            ("Player_0_4", shirt_color, arm_col_x, arm_row_y),       // Undershirt / Shoulder (360x224)
            ("Player_0_0", player_colors::SKIN, 0, frame_y),         // Head (40x1120)
            ("Player_0_1", player_colors::EYE_WHITE, 0, frame_y),    // Eye white (40x1120)
            ("Player_0_2", player_colors::EYE_PUPIL, 0, frame_y),    // Eye pupil (40x1120)
            (head_top_layer, head_top_tint, 0, head_top_frame_y),    // Hair (40x784) or Armor Helmet (40x1120)
            ("Player_0_7", player_colors::SKIN, arm_col_x, arm_row_y), // Front Arm skin (360x224)
            ("Player_0_5", player_colors::SKIN, arm_col_x, arm_row_y), // Front Hand (360x224)
        ];

        let mut rendered_any_layer = false;

        let hit_flash = player.immune_time_ticks > 0 && (player.immune_time_ticks % 6 < 3);

        for (layer_name, tint, col_x, row_y) in layers {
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
                self.emit_quad(sprite_top_left, sprite_size, uv, draw_tint);
                rendered_any_layer = true;
            }
        }

        // Fallback procedural model if layer textures are absent
        if !rendered_any_layer {
            let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
            self.emit_quad(
                Vec2::new(px, py),
                Vec2::new(PLAYER_WIDTH, 14.0),
                white_uv,
                player_colors::HAIR,
            );
            self.emit_quad(
                Vec2::new(px, py + 14.0),
                Vec2::new(PLAYER_WIDTH, 16.0),
                white_uv,
                player_colors::SHIRT,
            );
            self.emit_quad(
                Vec2::new(px, py + 30.0),
                Vec2::new(PLAYER_WIDTH, 12.0),
                white_uv,
                player_colors::PANTS,
            );
        }

        // Draw held tool / weapon / block when swinging or holding a torch
        self.emit_held_item(player, render_pos, atlas_w, atlas_h, white_rect);
    }

    /// Renders held tool or weapon in the player's hands during active swing animation or when holding a light source.
    fn emit_held_item(
        &mut self,
        player: &PlayerState,
        render_pos: WorldPos,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let active_item = player.inventory.active_item();
        if !active_item.is_empty() {
            let item_id = active_item.id.0 as u16;
            // In Terraria, tools/weapons are only drawn while actively swinging/using, except held Torches (ID 8).
            if player.item_animation_ticks == 0 && item_id != 8 {
                return;
            }

            let px = render_pos.x();
            let py = render_pos.y();
            let is_facing_left = player.direction == Direction::Left;

            let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

            let (mut item_uv, item_size) =
                if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                    (
                        r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                        Vec2::new(r.width as f32, r.height as f32),
                    )
                } else {
                    (white_uv, Vec2::new(16.0, 16.0))
                };

            if is_facing_left {
                item_uv.swap(0, 2);
            }

            let (draw_pos, draw_size) = if player.item_animation_ticks > 0 {
                // Interactive weapon/tool swing arc
                let swing_progress = (player.item_animation_ticks as f32 / 18.0).clamp(0.0, 1.0);
                let arc_x = if is_facing_left {
                    px - 14.0 - swing_progress * 12.0
                } else {
                    px + 12.0 + swing_progress * 12.0
                };
                let arc_y = py + 2.0 + (1.0 - swing_progress) * 16.0;
                (
                    Vec2::new(arc_x, arc_y),
                    item_size.max(Vec2::new(20.0, 20.0)),
                )
            } else {
                let hand_x = if is_facing_left { px - 6.0 } else { px + 14.0 };
                let hand_y = py + 14.0;
                (
                    Vec2::new(hand_x, hand_y),
                    item_size.min(Vec2::new(14.0, 14.0)),
                )
            };

            self.emit_quad(draw_pos, draw_size, item_uv, [1.0, 1.0, 1.0, 1.0]);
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
            let light_factor = [
                light.r.clamp(0.25, 1.0),
                light.g.clamp(0.25, 1.0),
                light.b.clamp(0.25, 1.0),
                1.0,
            ];
            let hit_flash = npc.invulnerable_ticks > 0;

            // Draw bone chain connecting Head to Hand
            if let Some(head) = entities.npcs.iter().find(|n| n.npc_type.0 == 35 && n.active) {
                let head_center = Vec2::new(head.body.position.x() + 57.0, head.body.position.y() + 66.0);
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
                        self.emit_triangle(bp0, bp1, bp2, [bone_uv[0], bone_uv[1]], [bone_uv[2], bone_uv[1]], [bone_uv[2], bone_uv[3]], [light_factor[0], light_factor[1], light_factor[2], 1.0]);
                        self.emit_triangle(bp0, bp2, bp3, [bone_uv[0], bone_uv[1]], [bone_uv[2], bone_uv[3]], [bone_uv[0], bone_uv[3]], [light_factor[0], light_factor[1], light_factor[2], 1.0]);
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

            self.emit_triangle(p0, p1, p2, [uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], tint);
            self.emit_triangle(p0, p2, p3, [uv[0], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]], tint);
        }

        for npc in &entities.npcs {
            if (!npc.active && npc.hp <= 0) || npc.npc_type.0 == 36 {
                continue;
            }

            let pos = npc.body.position;
            let tile_pos = pos.to_tile_pos();
            let light = light_map.map_or(LightColor::WHITE, |lm| lm.get(tile_pos));
            let light_factor = [
                light.r.clamp(0.25, 1.0),
                light.g.clamp(0.25, 1.0),
                light.b.clamp(0.25, 1.0),
                1.0,
            ];

            let hit_flash = npc.invulnerable_ticks > 0;

            match npc.npc_type.0 {
                // Slime (NPC ID 1)
                1 => {
                    let draw_pos = Vec2::new(pos.x() - 4.0, pos.y() - 6.0);
                    let size = Vec2::new(32.0, 26.0);
                    let frame_y = if npc.animation_frame == 0 { 0 } else { 26 };

                    let uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(1) {
                        r.sub_uv(0, frame_y, 32, 26, atlas_w, atlas_h)
                    } else {
                        white_uv
                    };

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
                    let draw_pos = Vec2::new(pos.x() - 10.0, pos.y() - 6.0);
                    let size = Vec2::new(38.0, 48.0);
                    let frame_y = (npc.animation_frame % 3) as i32 * 48;

                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(3) {
                            let sub = r.sub_uv(0, frame_y, 38, 48, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };

                    // Flip UV horizontally if facing left
                    if npc.direction == Direction::Left {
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

                // Demon Eye (NPC ID 2)
                2 => {
                    let draw_pos = Vec2::new(pos.x() - 4.0, pos.y() - 4.0);
                    let size = Vec2::new(38.0, 24.0);
                    let frame_y = (npc.animation_frame % 2) as i32 * 24;

                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(2) {
                            let sub = r.sub_uv(0, frame_y, 38, 24, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };

                    if npc.direction == Direction::Left {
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

                    if npc.direction == Direction::Left {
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

                    if npc.direction == Direction::Left {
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

                    self.emit_triangle(p0, p1, p2, [uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], tint);
                    self.emit_triangle(p0, p2, p3, [uv[0], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]], tint);
                }

                // Dungeon Monsters: Angry Bones (31: 40x56), Dark Caster (34: 28x30), Cursed Skull (32: 40x56)
                31 | 32 | 34 => {
                    let (draw_pos, size, frame_y, (w, h)) = match npc.npc_type.0 {
                        31 => (Vec2::new(pos.x() - 11.0, pos.y() - 14.0), Vec2::new(40.0, 56.0), (npc.animation_frame % 15) as i32 * 56, (40, 56)),
                        34 => (Vec2::new(pos.x() - 5.0, pos.y() + 10.0), Vec2::new(28.0, 30.0), (npc.animation_frame % 3) as i32 * 30, (28, 30)),
                        32 => (Vec2::new(pos.x() - 7.0, pos.y() - 14.0), Vec2::new(40.0, 56.0), (npc.animation_frame % 6) as i32 * 56, (40, 56)),
                        _ => (Vec2::new(pos.x(), pos.y()), Vec2::new(32.0, 32.0), 0, (32, 32)),
                    };

                    let (mut uv0, mut uv1) = if let Some(r) = self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16) {
                        let sub = r.sub_uv(0, frame_y, w, h, atlas_w, atlas_h);
                        ([sub[0], sub[1]], [sub[2], sub[3]])
                    } else {
                        ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                    };

                    if npc.direction == Direction::Left {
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

                // Town NPCs: Guide (22), Merchant (17), Nurse (18), Demolitionist (19), Old Man (37), Clothier (38)
                17 | 18 | 19 | 22 | 37 | 38 => {
                    let (w, max_frames): (u32, u32) = match npc.npc_type.0 {
                        22 => (40, 26),
                        17 => (40, 25),
                        18 => (40, 23),
                        19 => (40, 25),
                        37 => (40, 21), // Old Man: 40x1176 = 21 frames of 56px
                        38 => (52, 25), // Clothier: 52x1400 = 25 frames of 56px
                        _ => (40, 20),
                    };
                    // Soles of Town NPC shoes sit at y=54 of the 56px frame; hitbox height is 40px -> offset y by -14.0
                    let draw_pos = Vec2::new(pos.x() - (w as f32 - 18.0) * 0.5, pos.y() - 14.0);
                    let size = Vec2::new(w as f32, 56.0);
                    let frame_y = (npc.animation_frame % max_frames) as i32 * 56;

                    let (mut uv0, mut uv1) =
                        if let Some(r) = self.asset_manager.get_npc_atlas_rect(npc.npc_type.0 as i16) {
                            let sub = r.sub_uv(0, frame_y, w, 56, atlas_w, atlas_h);
                            ([sub[0], sub[1]], [sub[2], sub[3]])
                        } else {
                            ([white_uv[0], white_uv[1]], [white_uv[2], white_uv[3]])
                        };

                    if npc.direction == Direction::Left {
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

                _ => {}
            }

            // Health bar if damaged (skip for bosses, which have the bottom-center boss bar)
            if !npc.boss && npc.hp < npc.max_hp && npc.hp > 0 {
                let bar_w = 28.0;
                let bar_h = 4.0;
                let bar_pos = Vec2::new(pos.x() + (npc.body.size.x - bar_w) * 0.5, pos.y() - 10.0);
                let fill_pct = (npc.hp as f32 / npc.max_hp.max(1) as f32).clamp(0.0, 1.0);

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
                    Vec2::new((bar_w - 2.0) * fill_pct, bar_h - 2.0),
                    white_uv,
                    [0.2, 0.85, 0.2, 1.0],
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
            let tint = [light_factor[0], light_factor[1], light_factor[2], 1.0];

            let (uv, size) = if let Some(r) = self.asset_manager.get_projectile_atlas_rect(proj_id)
            {
                (
                    r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                    Vec2::new(r.width as f32, r.height as f32),
                )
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
            if proj_id == 13 || proj_id == 230 || proj_id == 235 || proj_id == 236 {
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

            // In Terraria, arrow & hook sprites point upward/right, so add FRAC_PI_2 to align with velocity
            let angle = if proj_id == 1 || proj_id == 13 || proj_id == 20 || proj_id == 27 || proj_id == 122 || proj_id == 123 || proj_id == 124 || proj_id == 230 || proj_id == 235 || proj_id == 236 {
                proj.rotation + std::f32::consts::FRAC_PI_2
            } else {
                proj.rotation
            };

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
                p2,
                p3,
                p0,
                [uv[2], uv[3]],
                [uv[0], uv[3]],
                [uv[0], uv[1]],
                tint,
            );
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

    /// Emits a screen-space axis-aligned quad mapped through inverse camera view-projection.
    #[inline]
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

    /// Emits the authentic 10-slot Terraria hotbar HUD, Top-Right Life Hearts, and Vertical Mana Stars.
    pub fn emit_hotbar_hud(
        &mut self,
        camera: &Camera2D,
        player: &PlayerState,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let inventory = &player.inventory;
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let slot_size = Vec2::new(42.0, 42.0);
        let slot_spacing = 46.0;
        let start_pos = Vec2::new(20.0, 20.0);

        for i in 0..10 {
            let slot_x = start_pos.x + (i as f32) * slot_spacing;
            let slot_y = start_pos.y;
            let slot_screen = Vec2::new(slot_x, slot_y);

            let is_selected = inventory.selected_slot == i;

            // Slot Background (dark translucent panel)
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

            // Slot key number at top-left (1..9, 0)
            let key_label = if i == 9 { "0" } else { &format!("{}", i + 1) };
            let key_color = if is_selected {
                [1.0, 0.92, 0.35, 1.0]
            } else {
                [0.75, 0.80, 0.88, 0.85]
            };
            self.emit_text(
                camera,
                Vec2::new(slot_x + 4.0, slot_y + 4.0),
                key_label,
                1.2,
                key_color,
                white_uv,
            );

            // Item Icon inside slot
            if let Some(item) = inventory.get_slot(i) {
                let icon_pos = Vec2::new(slot_x + 9.0, slot_y + 9.0);
                let icon_size = Vec2::new(24.0, 24.0);
                let item_id = item.id.0 as u16;

                let (icon_uv, icon_tint) =
                    if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                        (
                            r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h),
                            [1.0, 1.0, 1.0, 1.0],
                        )
                    } else {
                        match item_id {
                            3505 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Pickaxe
                            3506 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Axe
                            3507 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Sword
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
                        }
                    };

                self.emit_screen_quad(camera, icon_pos, icon_size, icon_uv, icon_tint);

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

        // Authentic Top-Right Life Hearts HUD (`Heart.xnb` / `Heart2.xnb`, 20 HP per heart)
        let num_hearts = (player.max_hp / 20).clamp(5, 20);
        let hearts_per_row = 10;
        let heart_size = 20.0;
        let heart_spacing = 22.0;
        let hearts_right = camera.viewport_size.x - 42.0;
        let hearts_start_x = hearts_right - (hearts_per_row.min(num_hearts) as f32) * heart_spacing;
        let heart_rect = self.asset_manager.atlas.get("Heart").copied();

        let life_label = format!("Life: {}/{}", player.hp, player.max_hp);
        self.emit_text(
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
            let heart_hp = player.hp - i * 20;

            let uv = if let Some(hr) = heart_rect {
                hr.sub_uv(0, 0, hr.width, hr.height, atlas_w, atlas_h)
            } else {
                white_uv
            };

            let (scale_factor, tint) = if heart_hp >= 20 {
                (1.0, [1.0, 1.0, 1.0, 1.0])
            } else if heart_hp > 0 {
                let frac = (heart_hp as f32 / 20.0).clamp(0.4, 0.95);
                (0.75 + 0.25 * frac, [1.0, 0.7, 0.7, 0.9])
            } else {
                (0.75, [0.35, 0.15, 0.18, 0.45])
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

        // Authentic Vertical Mana Stars HUD along the right edge of the screen
        let num_stars = (player.effective_max_mana() / 20).clamp(1, 10);
        let star_size = 20.0;
        let star_x = camera.viewport_size.x - 28.0;
        let star_base_y = 26.0;
        let mana_rect = self.asset_manager.atlas.get("Mana").copied();

        self.emit_text(
            camera,
            Vec2::new(star_x - 6.0, 8.0),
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

    /// Emits the authentic crafting menu overlay.
    pub fn emit_crafting_menu(
        &mut self,
        camera: &Camera2D,
        inventory: &Inventory,
        white_rect: AtlasRect,
        _atlas_w: f32,
        _atlas_h: f32,
    ) {
        let white_uv = white_rect.sub_uv(
            0,
            0,
            16,
            16,
            self.asset_manager.atlas.width as f32,
            self.asset_manager.atlas.height as f32,
        );
        let menu_screen = Vec2::new(20.0, 75.0);
        let menu_size = Vec2::new(250.0, 165.0);

        self.emit_screen_quad(
            camera,
            menu_screen,
            menu_size,
            white_uv,
            [0.1, 0.12, 0.18, 0.92],
        );
        self.emit_screen_quad(
            camera,
            menu_screen,
            Vec2::new(menu_size.x, 2.0),
            white_uv,
            [0.85, 0.7, 0.2, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(menu_screen.x, menu_screen.y + menu_size.y - 2.0),
            Vec2::new(menu_size.x, 2.0),
            white_uv,
            [0.85, 0.7, 0.2, 1.0],
        );

        self.emit_text(
            camera,
            Vec2::new(menu_screen.x + 10.0, menu_screen.y + 6.0),
            "Crafting",
            1.4,
            [1.0, 0.90, 0.35, 1.0],
            white_uv,
        );

        let recipes: [(&str, [f32; 4], bool); 4] = [
            (
                "Work Bench (10 Wood)",
                [0.75, 0.5, 0.25, 1.0],
                inventory.has_item(terraria_core::prelude::ItemId::new(9), 10),
            ),
            (
                "Torches x3 (1 Gel, 1 Wood)",
                [1.0, 0.9, 0.3, 1.0],
                inventory.has_item(terraria_core::prelude::ItemId::new(23), 1)
                    && inventory.has_item(terraria_core::prelude::ItemId::new(9), 1),
            ),
            (
                "Platforms x2 (1 Wood)",
                [0.7, 0.5, 0.3, 1.0],
                inventory.has_item(terraria_core::prelude::ItemId::new(9), 1),
            ),
            (
                "Wooden Sword (7 Wood)",
                [0.8, 0.6, 0.4, 1.0],
                inventory.has_item(terraria_core::prelude::ItemId::new(9), 7),
            ),
        ];

        for (idx, (label, color, can_craft)) in recipes.iter().enumerate() {
            let row_y = menu_screen.y + 24.0 + (idx as f32) * 32.0;
            let icon_pos = Vec2::new(menu_screen.x + 10.0, row_y);
            let icon_size = Vec2::new(22.0, 22.0);

            let row_bg_color = if *can_craft {
                [0.15, 0.3, 0.2, 0.7]
            } else {
                [0.2, 0.2, 0.2, 0.4]
            };
            self.emit_screen_quad(
                camera,
                Vec2::new(menu_screen.x + 6.0, row_y - 2.0),
                Vec2::new(menu_size.x - 12.0, 26.0),
                white_uv,
                row_bg_color,
            );

            let icon_tint = if *can_craft {
                *color
            } else {
                [color[0] * 0.4, color[1] * 0.4, color[2] * 0.4, 0.6]
            };
            self.emit_screen_quad(camera, icon_pos, icon_size, white_uv, icon_tint);

            let text_color = if *can_craft {
                [0.95, 0.98, 0.95, 1.0]
            } else {
                [0.65, 0.65, 0.68, 0.85]
            };
            self.emit_text(
                camera,
                Vec2::new(menu_screen.x + 38.0, row_y + 6.0),
                label,
                1.2,
                text_color,
                white_uv,
            );

            if *can_craft {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(menu_screen.x + menu_size.x - 22.0, row_y + 5.0),
                    Vec2::new(10.0, 10.0),
                    white_uv,
                    [0.2, 0.9, 0.3, 0.9],
                );
            }
        }
    }

    /// Emits the authentic large bottom-center Terraria Boss Health Bar.
    pub fn emit_boss_bar(
        &mut self,
        camera: &Camera2D,
        boss: &terraria_entities::prelude::Npc,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let bar_w = 420.0;
        let bar_h = 24.0;
        let bar_x = (camera.viewport_size.x - bar_w) * 0.5;
        let bar_y = camera.viewport_size.y - 48.0;

        // Background dark metallic frame
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x - 3.0, bar_y - 3.0),
            Vec2::new(bar_w + 6.0, bar_h + 6.0),
            white_uv,
            [0.08, 0.10, 0.14, 0.95],
        );

        // Golden metallic border
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x - 1.5, bar_y - 1.5),
            Vec2::new(bar_w + 3.0, 1.5),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x - 1.5, bar_y + bar_h),
            Vec2::new(bar_w + 3.0, 1.5),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x - 1.5, bar_y - 1.5),
            Vec2::new(1.5, bar_h + 3.0),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(bar_x + bar_w, bar_y - 1.5),
            Vec2::new(1.5, bar_h + 3.0),
            white_uv,
            [0.85, 0.72, 0.25, 1.0],
        );

        // Health fill gradient (Crimson / Violet for Cthulhu & Skeletron)
        let fill_pct = (boss.hp as f32 / boss.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let fill_w = bar_w * fill_pct;
        if fill_w > 0.0 {
            let phase2 = boss.hp <= boss.max_hp / 2;
            let bar_color = if phase2 {
                [0.95, 0.20, 0.30, 1.0]
            } else {
                [0.85, 0.25, 0.45, 1.0]
            };
            self.emit_screen_quad(
                camera,
                Vec2::new(bar_x, bar_y),
                Vec2::new(fill_w, bar_h),
                white_uv,
                bar_color,
            );
        }

        // Left boss icon
        let icon_size = Vec2::new(32.0, 32.0);
        let icon_pos = Vec2::new(bar_x - 38.0, bar_y - 4.0);
        let icon_uv = if let Some(r) = self.asset_manager.get_npc_atlas_rect(boss.npc_type.0 as i16) {
            if boss.npc_type.0 == 35 {
                r.sub_uv(0, 0, 114, 132, atlas_w, atlas_h)
            } else {
                let f_y = if boss.hp <= boss.max_hp / 2 { 3 * 166 } else { 0 };
                r.sub_uv(0, f_y, 110, 166, atlas_w, atlas_h)
            }
        } else {
            white_uv
        };
        self.emit_screen_quad(camera, icon_pos, icon_size, icon_uv, [1.0, 1.0, 1.0, 1.0]);

        // Boss Name & HP label centered on bar
        let boss_text = format!("{}: {}/{}", boss.name, boss.hp, boss.max_hp);
        let text_w = (boss_text.len() as f32) * 6.0 * 1.5;
        self.emit_text(
            camera,
            Vec2::new(bar_x + (bar_w - text_w) * 0.5, bar_y + 7.0),
            &boss_text,
            1.5,
            [1.0, 1.0, 1.0, 1.0],
            white_uv,
        );
    }

    /// Emits the equipment panel (3 Armor slots, 5 Accessory slots, Total Defense badge).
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
        let slot_w = 34.0;
        let slot_h = 34.0;

        // Render 3 Armor Slots (Head, Body, Legs) vertically
        for (i, item) in player.inventory.armor.iter().enumerate() {
            let sy = eq_y + (i as f32) * 38.0;
            let spos = Vec2::new(eq_right - slot_w, sy);

            self.emit_screen_quad(camera, spos, Vec2::new(slot_w, slot_h), white_uv, [0.12, 0.15, 0.22, 0.90]);
            self.emit_screen_quad(camera, spos, Vec2::new(slot_w, 1.5), white_uv, [0.65, 0.70, 0.85, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(spos.x, spos.y + slot_h - 1.5), Vec2::new(slot_w, 1.5), white_uv, [0.65, 0.70, 0.85, 0.9]);
            self.emit_screen_quad(camera, spos, Vec2::new(1.5, slot_h), white_uv, [0.65, 0.70, 0.85, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(spos.x + slot_w - 1.5, spos.y), Vec2::new(1.5, slot_h), white_uv, [0.65, 0.70, 0.85, 0.9]);

            if !item.is_empty() {
                let item_id = item.id.0 as u16;
                let (uv, tint) = if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                    (r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h), [1.0, 1.0, 1.0, 1.0])
                } else {
                    (white_uv, [0.8, 0.7, 0.4, 1.0])
                };
                self.emit_screen_quad(camera, Vec2::new(spos.x + 4.0, spos.y + 4.0), Vec2::new(slot_w - 8.0, slot_h - 8.0), uv, tint);
            }
        }

        // Render 5 Accessory Slots vertically next to armor
        for (i, item) in player.inventory.accessories.iter().enumerate() {
            let sy = eq_y + (i as f32) * 38.0;
            let spos = Vec2::new(eq_right - slot_w - 38.0, sy);

            self.emit_screen_quad(camera, spos, Vec2::new(slot_w, slot_h), white_uv, [0.10, 0.18, 0.18, 0.90]);
            self.emit_screen_quad(camera, spos, Vec2::new(slot_w, 1.5), white_uv, [0.4, 0.75, 0.75, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(spos.x, spos.y + slot_h - 1.5), Vec2::new(slot_w, 1.5), white_uv, [0.4, 0.75, 0.75, 0.9]);
            self.emit_screen_quad(camera, spos, Vec2::new(1.5, slot_h), white_uv, [0.4, 0.75, 0.75, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(spos.x + slot_w - 1.5, spos.y), Vec2::new(1.5, slot_h), white_uv, [0.4, 0.75, 0.75, 0.9]);

            if !item.is_empty() {
                let item_id = item.id.0 as u16;
                let (uv, tint) = if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                    (r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h), [1.0, 1.0, 1.0, 1.0])
                } else {
                    (white_uv, [0.3, 0.8, 0.9, 1.0])
                };
                self.emit_screen_quad(camera, Vec2::new(spos.x + 4.0, spos.y + 4.0), Vec2::new(slot_w - 8.0, slot_h - 8.0), uv, tint);
            }
        }

        // Total Defense Badge
        let def_badge_pos = Vec2::new(eq_right - slot_w - 38.0, eq_y + 5.0 * 38.0 + 4.0);
        self.emit_screen_quad(camera, def_badge_pos, Vec2::new(72.0, 22.0), white_uv, [0.12, 0.14, 0.18, 0.95]);
        self.emit_screen_quad(camera, def_badge_pos, Vec2::new(72.0, 1.5), white_uv, [0.85, 0.75, 0.25, 1.0]);
        // Defense shield icon
        self.emit_screen_quad(camera, Vec2::new(def_badge_pos.x + 4.0, def_badge_pos.y + 4.0), Vec2::new(14.0, 14.0), white_uv, [0.95, 0.85, 0.3, 1.0]);
        let def_str = format!("{} DEF", player.inventory.total_defense());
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
                self.emit_screen_quad(camera, spos, Vec2::new(slot_w, slot_h), white_uv, [0.15, 0.18, 0.26, 0.88]);
                self.emit_screen_quad(camera, spos, Vec2::new(slot_w, 1.2), white_uv, [0.35, 0.42, 0.55, 0.8]);
                self.emit_screen_quad(camera, Vec2::new(sx, sy + slot_h - 1.2), Vec2::new(slot_w, 1.2), white_uv, [0.35, 0.42, 0.55, 0.8]);
                self.emit_screen_quad(camera, spos, Vec2::new(1.2, slot_h), white_uv, [0.35, 0.42, 0.55, 0.8]);
                self.emit_screen_quad(camera, Vec2::new(sx + slot_w - 1.2, sy), Vec2::new(1.2, slot_h), white_uv, [0.35, 0.42, 0.55, 0.8]);

                let item = &chest_items[idx];
                if !item.is_empty() {
                    let item_id = item.id.0 as u16;
                    let (uv, tint) = if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                        (r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h), [1.0, 1.0, 1.0, 1.0])
                    } else {
                        (white_uv, [0.8, 0.8, 0.8, 1.0])
                    };
                    self.emit_screen_quad(camera, Vec2::new(sx + 5.0, sy + 5.0), Vec2::new(slot_w - 10.0, slot_h - 10.0), uv, tint);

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
            self.emit_screen_quad(camera, bpos, Vec2::new(bsize.x, 1.2), white_uv, [0.8, 0.7, 0.3, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(bpos.x, bpos.y + bsize.y - 1.2), Vec2::new(bsize.x, 1.2), white_uv, [0.8, 0.7, 0.3, 0.9]);
            self.emit_screen_quad(camera, bpos, Vec2::new(1.2, bsize.y), white_uv, [0.8, 0.7, 0.3, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(bpos.x + bsize.x - 1.2, bpos.y), Vec2::new(1.2, bsize.y), white_uv, [0.8, 0.7, 0.3, 0.9]);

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
        white_rect: AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, self.asset_manager.atlas.width as f32, self.asset_manager.atlas.height as f32);
        let win_w = 420.0;
        let win_h = 100.0;
        let win_x = (camera.viewport_size.x - win_w) * 0.5;
        let win_y = 70.0;
        let win_pos = Vec2::new(win_x, win_y);

        // Window background
        self.emit_screen_quad(camera, win_pos, Vec2::new(win_w, win_h), white_uv, [0.08, 0.10, 0.16, 0.94]);

        // Golden metallic border
        self.emit_screen_quad(camera, win_pos, Vec2::new(win_w, 2.0), white_uv, [0.85, 0.72, 0.25, 1.0]);
        self.emit_screen_quad(camera, Vec2::new(win_x, win_y + win_h - 2.0), Vec2::new(win_w, 2.0), white_uv, [0.85, 0.72, 0.25, 1.0]);
        self.emit_screen_quad(camera, win_pos, Vec2::new(2.0, win_h), white_uv, [0.85, 0.72, 0.25, 1.0]);
        self.emit_screen_quad(camera, Vec2::new(win_x + win_w - 2.0, win_y), Vec2::new(2.0, win_h), white_uv, [0.85, 0.72, 0.25, 1.0]);

        // NPC Name header banner
        let header_pos = Vec2::new(win_x + 12.0, win_y + 8.0);
        self.emit_screen_quad(camera, header_pos, Vec2::new(160.0, 18.0), white_uv, [0.18, 0.22, 0.32, 0.95]);
        self.emit_screen_quad(camera, header_pos, Vec2::new(3.0, 18.0), white_uv, [0.95, 0.80, 0.25, 1.0]);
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
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), bsize, white_uv, [0.15, 0.35, 0.20, 0.95]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(bsize.x, 1.2), white_uv, [0.3, 0.85, 0.4, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y + bsize.y - 1.2), Vec2::new(bsize.x, 1.2), white_uv, [0.3, 0.85, 0.4, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(1.2, bsize.y), white_uv, [0.3, 0.85, 0.4, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x + bsize.x - 1.2, btn_y), Vec2::new(1.2, bsize.y), white_uv, [0.3, 0.85, 0.4, 0.9]);
            self.emit_text(camera, Vec2::new(btn_x + 16.0, btn_y + 8.0), "Shop", 1.25, [0.85, 1.0, 0.85, 1.0], white_uv);
            btn_x += 75.0;
        }

        if has_heal {
            let bsize = Vec2::new(65.0, btn_h);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), bsize, white_uv, [0.40, 0.15, 0.18, 0.95]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(bsize.x, 1.2), white_uv, [0.9, 0.35, 0.4, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y + bsize.y - 1.2), Vec2::new(bsize.x, 1.2), white_uv, [0.9, 0.35, 0.4, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(1.2, bsize.y), white_uv, [0.9, 0.35, 0.4, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x + bsize.x - 1.2, btn_y), Vec2::new(1.2, bsize.y), white_uv, [0.9, 0.35, 0.4, 0.9]);
            self.emit_text(camera, Vec2::new(btn_x + 16.0, btn_y + 8.0), "Heal", 1.25, [1.0, 0.85, 0.85, 1.0], white_uv);
            btn_x += 75.0;
        }

        if has_curse {
            let bsize = Vec2::new(65.0, btn_h);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), bsize, white_uv, [0.45, 0.12, 0.35, 0.95]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(bsize.x, 1.2), white_uv, [0.9, 0.3, 0.8, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y + bsize.y - 1.2), Vec2::new(bsize.x, 1.2), white_uv, [0.9, 0.3, 0.8, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(1.2, bsize.y), white_uv, [0.9, 0.3, 0.8, 0.9]);
            self.emit_screen_quad(camera, Vec2::new(btn_x + bsize.x - 1.2, btn_y), Vec2::new(1.2, bsize.y), white_uv, [0.9, 0.3, 0.8, 0.9]);
            self.emit_text(camera, Vec2::new(btn_x + 13.0, btn_y + 8.0), "Curse", 1.25, [1.0, 0.85, 1.0, 1.0], white_uv);
            btn_x += 75.0;
        }

        // Help Button
        let help_size = Vec2::new(60.0, btn_h);
        self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), help_size, white_uv, [0.18, 0.25, 0.40, 0.95]);
        self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(help_size.x, 1.2), white_uv, [0.4, 0.65, 0.9, 0.9]);
        self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y + help_size.y - 1.2), Vec2::new(help_size.x, 1.2), white_uv, [0.4, 0.65, 0.9, 0.9]);
        self.emit_screen_quad(camera, Vec2::new(btn_x, btn_y), Vec2::new(1.2, help_size.y), white_uv, [0.4, 0.65, 0.9, 0.9]);
        self.emit_screen_quad(camera, Vec2::new(btn_x + help_size.x - 1.2, btn_y), Vec2::new(1.2, help_size.y), white_uv, [0.4, 0.65, 0.9, 0.9]);
        self.emit_text(camera, Vec2::new(btn_x + 15.0, btn_y + 8.0), "Help", 1.25, [0.85, 0.92, 1.0, 1.0], white_uv);

        // Close Button on far right
        let close_pos = Vec2::new(win_x + win_w - 72.0, btn_y);
        let close_size = Vec2::new(60.0, btn_h);
        self.emit_screen_quad(camera, close_pos, close_size, white_uv, [0.22, 0.22, 0.26, 0.95]);
        self.emit_screen_quad(camera, close_pos, Vec2::new(close_size.x, 1.2), white_uv, [0.65, 0.65, 0.70, 0.9]);
        self.emit_screen_quad(camera, Vec2::new(close_pos.x, close_pos.y + close_size.y - 1.2), Vec2::new(close_size.x, 1.2), white_uv, [0.65, 0.65, 0.70, 0.9]);
        self.emit_screen_quad(camera, close_pos, Vec2::new(1.2, close_size.y), white_uv, [0.65, 0.65, 0.70, 0.9]);
        self.emit_screen_quad(camera, Vec2::new(close_pos.x + close_size.x - 1.2, close_pos.y), Vec2::new(1.2, close_size.y), white_uv, [0.65, 0.65, 0.70, 0.9]);
        self.emit_text(camera, Vec2::new(close_pos.x + 12.0, close_pos.y + 8.0), "Close", 1.25, [0.92, 0.92, 0.95, 1.0], white_uv);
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
        self.emit_screen_quad(camera, Vec2::new(shop_x, shop_y), Vec2::new(shop_w, shop_h), white_uv, [0.07, 0.09, 0.14, 0.95]);

        // Metallic border
        self.emit_screen_quad(camera, Vec2::new(shop_x, shop_y), Vec2::new(shop_w, 2.0), white_uv, [0.75, 0.65, 0.3, 1.0]);
        self.emit_screen_quad(camera, Vec2::new(shop_x, shop_y + shop_h - 2.0), Vec2::new(shop_w, 2.0), white_uv, [0.75, 0.65, 0.3, 1.0]);
        self.emit_screen_quad(camera, Vec2::new(shop_x, shop_y), Vec2::new(2.0, shop_h), white_uv, [0.75, 0.65, 0.3, 1.0]);
        self.emit_screen_quad(camera, Vec2::new(shop_x + shop_w - 2.0, shop_y), Vec2::new(2.0, shop_h), white_uv, [0.75, 0.65, 0.3, 1.0]);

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
            self.emit_screen_quad(camera, spos, Vec2::new(slot_w, slot_h), white_uv, [0.14, 0.17, 0.25, 0.92]);
            self.emit_screen_quad(camera, spos, Vec2::new(slot_w, 1.2), white_uv, [0.45, 0.55, 0.70, 0.85]);
            self.emit_screen_quad(camera, Vec2::new(sx, sy + slot_h - 1.2), Vec2::new(slot_w, 1.2), white_uv, [0.45, 0.55, 0.70, 0.85]);
            self.emit_screen_quad(camera, spos, Vec2::new(1.2, slot_h), white_uv, [0.45, 0.55, 0.70, 0.85]);
            self.emit_screen_quad(camera, Vec2::new(sx + slot_w - 1.2, sy), Vec2::new(1.2, slot_h), white_uv, [0.45, 0.55, 0.70, 0.85]);

            // Item Icon
            let item_id = shop_entry.item.id.0 as u16;
            let (uv, tint) = if let Some(r) = self.asset_manager.get_item_atlas_rect(item_id) {
                (r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h), [1.0, 1.0, 1.0, 1.0])
            } else {
                (white_uv, [0.85, 0.85, 0.35, 1.0])
            };
            self.emit_screen_quad(camera, Vec2::new(sx + 5.0, sy + 5.0), Vec2::new(slot_w - 10.0, slot_h - 10.0), uv, tint);

            // Coin denomination label & color badge
            let (price_str, coin_tint) = if shop_entry.price_copper >= 10_000 {
                (format!("{}G", shop_entry.price_copper / 10_000), [0.95, 0.85, 0.25, 1.0])
            } else if shop_entry.price_copper >= 100 {
                (format!("{}S", shop_entry.price_copper / 100), [0.85, 0.90, 0.95, 1.0])
            } else {
                (format!("{}C", shop_entry.price_copper), [0.90, 0.60, 0.35, 1.0])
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
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, self.asset_manager.atlas.width as f32, self.asset_manager.atlas.height as f32);
        let world_pos = query_pos.to_world_top_left();
        let screen_pos = camera.world_to_screen(world_pos);

        let banner_w = 240.0;
        let banner_h = 28.0;
        let bx = screen_pos.x - banner_w * 0.5;
        let by = (screen_pos.y - 40.0).max(10.0);
        let bpos = Vec2::new(bx, by);

        // Banner background
        self.emit_screen_quad(camera, bpos, Vec2::new(banner_w, banner_h), white_uv, [0.08, 0.10, 0.15, 0.95]);

        let border_tint = if is_suitable {
            [0.25, 0.90, 0.35, 1.0] // Vibrant emerald
        } else {
            [0.95, 0.30, 0.25, 1.0] // Warning crimson
        };

        // Banner border
        self.emit_screen_quad(camera, bpos, Vec2::new(banner_w, 1.5), white_uv, border_tint);
        self.emit_screen_quad(camera, Vec2::new(bx, by + banner_h - 1.5), Vec2::new(banner_w, 1.5), white_uv, border_tint);
        self.emit_screen_quad(camera, bpos, Vec2::new(1.5, banner_h), white_uv, border_tint);
        self.emit_screen_quad(camera, Vec2::new(bx + banner_w - 1.5, by), Vec2::new(1.5, banner_h), white_uv, border_tint);

        // Indicator status icon
        self.emit_screen_quad(camera, Vec2::new(bx + 8.0, by + 6.0), Vec2::new(16.0, 16.0), white_uv, border_tint);

        // Housing feedback text
        let short_fb: String = feedback.chars().take(32).collect();
        self.emit_text(
            camera,
            Vec2::new(bx + 28.0, by + 10.0),
            &short_fb,
            1.15,
            [0.95, 0.95, 0.98, 1.0],
            white_uv,
        );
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
