//! High-performance 2D WGPU tile map, liquid, and entity renderer.
//!
//! Features:
//! - Full Terraria XNB texture atlas integration (Dirt, Stone, Grass, Trees, Walls, Ores, Player).
//! - 47-state bitmask autotiler with slope geometry mapping.
//! - Tree trunk framing and leafy canopy rendering via `Tree_Tops_0`.
//! - Layered, direction-aware Terraria player character animation.
//! - Frustum culling and sub-pixel render interpolation.

use std::sync::Arc;
use glam::{Mat4, Vec2};
use terraria_asset_loader::prelude::{AssetManager, AtlasRect};
use terraria_core::constants::TILE_SIZE;
use terraria_core::coords::{ChunkPos, TilePos, WorldPos};
use terraria_core::ids::WallId;
use terraria_core::types::{Direction, SlopeType};
use terraria_entities::prelude::EntityManager;
use terraria_items::prelude::Inventory;
use terraria_lighting::prelude::{LightColor, LightMap};
use terraria_player::prelude::{PlayerState, PLAYER_WIDTH};
use terraria_world::prelude::{compute_tile_frame, is_frame_important, Tile, TileRegistry, WorldMap};
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::camera::Camera2D;
use crate::color_map::{get_liquid_color, get_tile_color, get_wall_color, player_colors};
use crate::pipeline::{CameraUniform, Vertex2D, SHADER_SOURCE};

/// Dynamic visual layer and HUD configuration.
#[derive(Default, Clone)]
pub struct WorldRenderOptions<'a> {
    pub light_map: Option<&'a LightMap>,
    pub entities: Option<&'a EntityManager>,
    pub cursor_highlight: Option<(TilePos, bool, i32)>, // (tile, in_reach, damage_percent)
    pub show_hud: bool,
    pub show_crafting: bool,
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
    pub async fn new_async(window: Arc<Window>, asset_manager: Arc<AssetManager>) -> Result<Self, String> {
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

        queue.write_buffer(
            &camera_buffer,
            0,
            bytemuck::cast_slice(&[camera_uniform]),
        );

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
                                self.emit_wall(TilePos::new(tx, ty), WallId(tile.wall_id), options.light_map, atlas_w, atlas_h, white_rect);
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
                                self.emit_tile(world, TilePos::new(tx, ty), &tile, registry, options.light_map, atlas_w, atlas_h, white_rect);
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
                                self.emit_liquid(TilePos::new(tx, ty), &tile);
                            }
                        }
                    }
                }
            }
        }

        // Sub-pass D: Dropped Items
        if let Some(entities) = options.entities {
            self.emit_dropped_items(entities, atlas_w, atlas_h, white_rect, options.light_map);
        }

        // Sub-pass E: Target Cursor & Mining Damage Overlay
        if let Some((target_pos, in_reach, damage_pct)) = options.cursor_highlight {
            self.emit_cursor_highlight(target_pos, in_reach, damage_pct, atlas_w, atlas_h, white_rect);
        }

        // Sub-pass F: Player Character Composite Model & Held Item
        self.emit_player(player, interpolated_player_pos, atlas_w, atlas_h, white_rect);

        // Sub-pass G: Screen-Space Hotbar HUD
        if options.show_hud {
            self.emit_hotbar_hud(camera, &player.inventory, atlas_w, atlas_h, white_rect);
        }

        // Sub-pass H: Screen-Space Crafting Menu
        if options.show_crafting {
            self.emit_crafting_menu(camera, &player.inventory, white_rect, atlas_w, atlas_h);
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
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("World Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // Terraria classic sky cyan-blue clear color
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.42,
                            g: 0.68,
                            b: 0.94,
                            a: 1.0,
                        }),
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
                render_pass.set_index_buffer(
                    self.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..index_count as u32, 0, 0..1);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    /// Renders a single frame to an off-screen RGBA buffer (for automated screenshots & differential testing).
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
                                self.emit_wall(TilePos::new(tx, ty), WallId(tile.wall_id), options.light_map, atlas_w, atlas_h, white_rect);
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
                                self.emit_tile(world, TilePos::new(tx, ty), &tile, registry, options.light_map, atlas_w, atlas_h, white_rect);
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
                                self.emit_liquid(TilePos::new(tx, ty), &tile);
                            }
                        }
                    }
                }
            }
        }

        // Sub-pass D: Dropped Items
        if let Some(entities) = options.entities {
            self.emit_dropped_items(entities, atlas_w, atlas_h, white_rect, options.light_map);
        }

        // Sub-pass E: Cursor Target & Mining Damage Overlay
        if let Some((target_pos, in_reach, damage_pct)) = options.cursor_highlight {
            self.emit_cursor_highlight(target_pos, in_reach, damage_pct, atlas_w, atlas_h, white_rect);
        }

        // Sub-pass F: Player & Held Tool
        self.emit_player(player, interpolated_player_pos, atlas_w, atlas_h, white_rect);

        // Sub-pass G: Screen-Space Hotbar HUD
        if options.show_hud {
            self.emit_hotbar_hud(camera, &player.inventory, atlas_w, atlas_h, white_rect);
        }

        // Sub-pass H: Screen-Space Crafting Menu
        if options.show_crafting {
            self.emit_crafting_menu(camera, &player.inventory, white_rect, atlas_w, atlas_h);
        }

        let vertex_count = self.cpu_vertices.len();
        let index_count = self.cpu_indices.len();
        if index_count > 0 {
            self.ensure_buffer_capacity(vertex_count, index_count);
            self.queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&self.cpu_vertices));
            self.queue.write_buffer(&self.index_buffer, 0, bytemuck::cast_slice(&self.cpu_indices));
        }

        // 2. Offscreen texture target
        let capture_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Capture Texture"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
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

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Capture Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Capture Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &capture_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.42,
                            g: 0.68,
                            b: 0.94,
                            a: 1.0,
                        }),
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
                render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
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
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );

        self.queue.submit(std::iter::once(encoder.finish()));

        let buffer_slice = output_buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv().map_err(|e| format!("{:?}", e))?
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
                for chunk in row_bytes.chunks_exact(4) {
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

        self.cpu_indices.extend_from_slice(&[base_index, base_index + 1, base_index + 2]);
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
                let fx = ((pos.x.abs() % 13) * 36) as i32;
                let fy = ((pos.y.abs() % 5) * 36) as i32;
                (rect.sub_uv(fx, fy, 16, 16, atlas_w, atlas_h), [0.75, 0.75, 0.75, 1.0])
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

        let (fx, fy) = if tile.frame_x >= 0 && is_frame_important(tile.tile_id) {
            (tile.frame_x, tile.frame_y)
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

        let [u0, v0, u1, v1] = uv_rect;

        match tile.slope() {
            SlopeType::None => {
                self.emit_quad(
                    Vec2::new(px, py),
                    Vec2::splat(TILE_SIZE),
                    uv_rect,
                    tint,
                );

                // Tree Canopy Foliage Crown
                if tile.tile_id == 5 {
                    let has_tree_above = match world.get_tile(TilePos::new(pos.x, pos.y - 1)) {
                        Some(t) => t.is_active() && t.tile_id == 5,
                        None => false,
                    };
                    if !has_tree_above {
                        if let Some(tops_rect) = self.asset_manager.atlas.get("Tree_Tops_0") {
                            let crown_var = ((pos.x.abs() % 3) * 82) as i32;
                            let crown_uv = tops_rect.sub_uv(crown_var, 0, 80, 80, atlas_w, atlas_h);
                            self.emit_quad(
                                Vec2::new(px - 32.0, py - 68.0),
                                Vec2::new(80.0, 80.0),
                                crown_uv,
                                [1.0, 1.0, 1.0, 1.0],
                            );
                        }
                    }
                }
            }

            SlopeType::HalfBrick => {
                let half_v0 = v0 + (v1 - v0) * 0.5;
                self.emit_quad(
                    Vec2::new(px, py + TILE_SIZE * 0.5),
                    Vec2::new(TILE_SIZE, TILE_SIZE * 0.5),
                    [u0, half_v0, u1, v1],
                    tint,
                );
            }

            SlopeType::SlopeDownRight => {
                self.emit_triangle(
                    Vec2::new(px + TILE_SIZE, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    Vec2::new(px, py + TILE_SIZE),
                    [u1, v0],
                    [u1, v1],
                    [u0, v1],
                    tint,
                );
            }

            SlopeType::SlopeDownLeft => {
                self.emit_triangle(
                    Vec2::new(px, py),
                    Vec2::new(px + TILE_SIZE, py + TILE_SIZE),
                    Vec2::new(px, py + TILE_SIZE),
                    [u0, v0],
                    [u1, v1],
                    [u0, v1],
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

        // Player sprite is 40x56 centered around the 20x42 hitbox
        let sprite_top_left = Vec2::new(px - 10.0, py - 12.0);
        let sprite_size = Vec2::new(40.0, 56.0);

        let is_facing_left = player.direction == Direction::Left;

        // Terraria player layers drawn back-to-front
        let layers = [
            ("Player_0_3", player_colors::SKIN),        // Torso skin
            ("Player_0_7", player_colors::PANTS),       // Pants
            ("Player_0_8", player_colors::SHOES),       // Shoes
            ("Player_0_6", player_colors::SHIRT),       // Shirt / sleeves
            ("Player_0_5", player_colors::SKIN),        // Hands
            ("Player_0_0", player_colors::SKIN),        // Head
            ("Player_0_1", player_colors::EYE_WHITE),   // Eye white
            ("Player_0_2", player_colors::EYE_PUPIL),   // Pupil
            ("Player_0_11", player_colors::HAIR),       // Hair
        ];

        let mut rendered_any_layer = false;

        for (layer_name, tint) in layers {
            if let Some(rect) = self.asset_manager.atlas.get(layer_name) {
                let mut uv = rect.sub_uv(0, frame_y, frame_w as u32, frame_h as u32, atlas_w, atlas_h);
                if is_facing_left {
                    // Mirror UV horizontally
                    let tmp = uv[0];
                    uv[0] = uv[2];
                    uv[2] = tmp;
                }
                self.emit_quad(sprite_top_left, sprite_size, uv, tint);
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

        // Draw held tool / weapon / block
        self.emit_held_item(player, render_pos, atlas_w, atlas_h, white_rect);
    }

    /// Renders held tool or weapon in the player's hands with interactive swing arc.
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
            let px = render_pos.x();
            let py = render_pos.y();
            let is_facing_left = player.direction == Direction::Left;

            let swing_progress = if player.item_animation_ticks > 0 {
                (player.item_animation_ticks as f32 / 15.0).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let hand_x = if is_facing_left {
                px - 4.0 - swing_progress * 10.0
            } else {
                px + 14.0 + swing_progress * 10.0
            };
            let hand_y = py + 16.0 - swing_progress * 8.0;

            let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);

            let (item_size, item_color) = match active_item.id.0 {
                3505 => (Vec2::new(14.0, 14.0), [0.85, 0.55, 0.3, 1.0]), // Copper Pickaxe
                3506 => (Vec2::new(14.0, 14.0), [0.85, 0.55, 0.3, 1.0]), // Copper Axe
                3507 => (Vec2::new(16.0, 16.0), [0.85, 0.55, 0.3, 1.0]), // Copper Sword
                2 => (Vec2::new(12.0, 12.0), [0.6, 0.4, 0.2, 1.0]),      // Dirt
                3 => (Vec2::new(12.0, 12.0), [0.55, 0.55, 0.55, 1.0]),   // Stone
                9 => (Vec2::new(12.0, 12.0), [0.65, 0.45, 0.25, 1.0]),   // Wood
                8 => (Vec2::new(8.0, 14.0), [1.0, 0.9, 0.3, 1.0]),       // Torch
                _ => (Vec2::new(12.0, 12.0), [0.9, 0.9, 0.9, 1.0]),
            };

            self.emit_quad(Vec2::new(hand_x, hand_y), item_size, white_uv, item_color);
        }
    }

    /// Emits dropped items with gentle vertical floating bob and lighting.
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
            let size = Vec2::new(14.0, 14.0);

            let (uv, tint) = match item_entity.item.id.0 {
                2 => { // Dirt Block
                    if let Some(r) = self.asset_manager.get_tile_atlas_rect(0) {
                        (r.sub_uv(18, 18, 14, 14, atlas_w, atlas_h), [0.85, 0.65, 0.45, 1.0])
                    } else {
                        (white_uv, [0.6, 0.4, 0.2, 1.0])
                    }
                }
                3 => { // Stone Block
                    if let Some(r) = self.asset_manager.get_tile_atlas_rect(1) {
                        (r.sub_uv(18, 18, 14, 14, atlas_w, atlas_h), [0.75, 0.75, 0.75, 1.0])
                    } else {
                        (white_uv, [0.5, 0.5, 0.5, 1.0])
                    }
                }
                9 => (white_uv, [0.65, 0.45, 0.25, 1.0]), // Wood
                8 => (white_uv, [1.0, 0.85, 0.2, 1.0]),   // Torch
                23 => (white_uv, [0.2, 0.55, 0.95, 0.85]), // Gel
                _ => (white_uv, [0.9, 0.9, 0.9, 1.0]),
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
        self.emit_quad(Vec2::new(px, py), Vec2::new(TILE_SIZE, 1.5), white_uv, border_color);
        self.emit_quad(Vec2::new(px, py + TILE_SIZE - 1.5), Vec2::new(TILE_SIZE, 1.5), white_uv, border_color);
        self.emit_quad(Vec2::new(px, py), Vec2::new(1.5, TILE_SIZE), white_uv, border_color);
        self.emit_quad(Vec2::new(px + TILE_SIZE - 1.5, py), Vec2::new(1.5, TILE_SIZE), white_uv, border_color);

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
        self.emit_quad(Vec2::new(world_pos.x(), world_pos.y()), world_size, uv_rect, color);
    }

    /// Emits the authentic 10-slot Terraria hotbar HUD.
    pub fn emit_hotbar_hud(
        &mut self,
        camera: &Camera2D,
        inventory: &Inventory,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: AtlasRect,
    ) {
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

            self.emit_screen_quad(camera, slot_screen, Vec2::new(slot_size.x, b_thick), white_uv, border_color);
            self.emit_screen_quad(camera, Vec2::new(slot_x, slot_y + slot_size.y - b_thick), Vec2::new(slot_size.x, b_thick), white_uv, border_color);
            self.emit_screen_quad(camera, slot_screen, Vec2::new(b_thick, slot_size.y), white_uv, border_color);
            self.emit_screen_quad(camera, Vec2::new(slot_x + slot_size.x - b_thick, slot_y), Vec2::new(b_thick, slot_size.y), white_uv, border_color);

            // Item Icon inside slot
            if let Some(item) = inventory.get_slot(i) {
                let icon_pos = Vec2::new(slot_x + 9.0, slot_y + 9.0);
                let icon_size = Vec2::new(24.0, 24.0);

                let (icon_uv, icon_tint) = match item.id.0 {
                    3505 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Pickaxe
                    3506 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Axe
                    3507 => (white_uv, [0.85, 0.55, 0.3, 1.0]), // Copper Sword
                    2 => { // Dirt Block
                        if let Some(r) = self.asset_manager.get_tile_atlas_rect(0) {
                            (r.sub_uv(18, 18, 16, 16, atlas_w, atlas_h), [1.0, 1.0, 1.0, 1.0])
                        } else {
                            (white_uv, [0.6, 0.4, 0.2, 1.0])
                        }
                    }
                    3 => { // Stone Block
                        if let Some(r) = self.asset_manager.get_tile_atlas_rect(1) {
                            (r.sub_uv(18, 18, 16, 16, atlas_w, atlas_h), [1.0, 1.0, 1.0, 1.0])
                        } else {
                            (white_uv, [0.55, 0.55, 0.55, 1.0])
                        }
                    }
                    9 => (white_uv, [0.65, 0.45, 0.25, 1.0]),  // Wood
                    8 => (white_uv, [1.0, 0.9, 0.3, 1.0]),      // Torch
                    36 => (white_uv, [0.75, 0.5, 0.25, 1.0]),   // Work Bench
                    23 => (white_uv, [0.25, 0.6, 1.0, 0.9]),    // Gel
                    _ => (white_uv, [0.8, 0.8, 0.8, 1.0]),
                };

                self.emit_screen_quad(camera, icon_pos, icon_size, icon_uv, icon_tint);

                // Stack count indicator: render stack pip or bar if > 1
                if item.stack > 1 {
                    let pip_pos = Vec2::new(slot_x + slot_size.x - 12.0, slot_y + slot_size.y - 10.0);
                    self.emit_screen_quad(camera, pip_pos, Vec2::new(8.0, 6.0), white_uv, [1.0, 1.0, 1.0, 0.9]);
                }
            }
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
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, self.asset_manager.atlas.width as f32, self.asset_manager.atlas.height as f32);
        let menu_screen = Vec2::new(20.0, 75.0);
        let menu_size = Vec2::new(230.0, 150.0);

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

        let recipes: [(&str, [f32; 4], bool); 4] = [
            ("Work Bench (10 Wood)", [0.75, 0.5, 0.25, 1.0], inventory.has_item(terraria_core::prelude::ItemId::new(9), 10)),
            ("Torches x3 (1 Gel, 1 Wood)", [1.0, 0.9, 0.3, 1.0], inventory.has_item(terraria_core::prelude::ItemId::new(23), 1) && inventory.has_item(terraria_core::prelude::ItemId::new(9), 1)),
            ("Platforms x2 (1 Wood)", [0.7, 0.5, 0.3, 1.0], inventory.has_item(terraria_core::prelude::ItemId::new(9), 1)),
            ("Wooden Sword (7 Wood)", [0.8, 0.6, 0.4, 1.0], inventory.has_item(terraria_core::prelude::ItemId::new(9), 7)),
        ];

        for (idx, (_label, color, can_craft)) in recipes.iter().enumerate() {
            let row_y = menu_screen.y + 12.0 + (idx as f32) * 32.0;
            let icon_pos = Vec2::new(menu_screen.x + 12.0, row_y);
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

            if *can_craft {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(menu_screen.x + menu_size.x - 24.0, row_y + 4.0),
                    Vec2::new(12.0, 12.0),
                    white_uv,
                    [0.2, 0.9, 0.3, 0.9],
                );
            }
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
                size: (self.vertex_capacity * std::mem::size_of::<Vertex2D>()) as wgpu::BufferAddress,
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
