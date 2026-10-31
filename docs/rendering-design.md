# Horizon-T (Terraria-Rust): World Rendering & Asset Systems Technical Design

**Author:** Agent 03 — World Rendering and Asset Systems  
**Project:** Terraria-Rust / Horizon-T  
**Date:** October 2026  
**Status:** Approved Architecture Specification  
**Target Crates:** `crates/renderer`, `crates/asset_loader`  

---

## 1. Executive Summary & Architecture Overview

The rendering and asset pipeline for **Horizon-T (Terraria-Rust)** is engineered to deliver a locked 60–144+ FPS 2D sandbox experience across Windows, Linux, macOS, and WebAssembly targets using pure Rust and modern graphics APIs via `wgpu`. 

The architecture bridges two fundamental challenges:
1. **Extreme Tile Density & Performance:** A single 4K viewport at 1.0x zoom spans 240×135 tiles (32,400 active quads), scaling to over 100,000 quads under 0.5x zoom when accounting for multiple visual passes (background walls, solid tiles, liquid simulations, lighting overlays, and foliage). Traditional naive sprite-by-sprite draw calls would saturate CPU-GPU draw queues. Horizon-T solves this through **instanced quad batching**, GPU-driven spatial culling, dynamic ring buffers, and WGSL shader vertex deformation.
2. **Faithful Asset & Framing Compatibility:** Terraria relies on a proprietary XNA/FNA content pipeline (`.xnb` compressed containers using Microsoft LZX compression) coupled with an iconic 18×18 sprite sheet layout (16×16 tile geometry with a 2-pixel gutter) and an 8-neighbor autotiling matrix. Horizon-T implements a native, zero-C-dependency Rust parser for XNB containers and LZX decompression, unified with a procedural fallback generator for standalone development without game assets.

### 1.1 High-Level Architecture Diagram

```mermaid
flowchart TD
    subgraph Client ["Client Engine (Main Loop & Windowing)"]
        WINIT["winit Window / Event Loop"]
        GAME_WORLD["World State (Chunks / Tiles / Entities)"]
    end

    subgraph AssetSystem ["Asset Loader Subsystem (crates/asset_loader)"]
        LOCAL_DISK["Local Terraria Content (/Content/Images)"]
        PROC_GEN["Procedural Fallback Generator"]
        XNB_PARSER["Native XNB Parser"]
        LZX_DEC["LZX Bitstream Decompressor"]
        ATLAS_MGR["Dynamic Texture Atlas (Bin Packing)"]
        FRAME_LUT["Tile Framing Engine (8-Neighbor 256-LUT)"]
    end

    subgraph RenderSystem ["Renderer Subsystem (crates/renderer)"]
        GPU_CTX["wgpu Device / Queue / Surface"]
        CAM["Orthographic Camera 2D (Pixel-Snapped)"]
        CULLER["Frustum & Chunk AABB Culler"]
        BATCHER["Batched Tile Instance Builder"]
        RING_BUF["Dynamic Instance Ring Buffer"]
        WGSL_PIPE["WGSL Pipelines (Tile / Liquid / Light / Sprite)"]
        SWAPCHAIN["Swapchain Target / Present"]
    end

    WINIT -->|"Resize / DPI Scale"| GPU_CTX
    WINIT -->|"Resize / DPI Scale"| CAM
    LOCAL_DISK --> XNB_PARSER
    XNB_PARSER --> LZX_DEC
    LZX_DEC -->|"RGBA8 Decoded Pixels"| ATLAS_MGR
    PROC_GEN -->|"Fallback RGBA8 Pixels"| ATLAS_MGR

    GAME_WORLD -->|"Tile Types & Positions"| FRAME_LUT
    FRAME_LUT -->|"Calculated (frameX, frameY)"| BATCHER
    CAM -->|"View-Proj Matrix & AABB"| CULLER
    GAME_WORLD -->|"Visible Tile Grid"| CULLER
    CULLER -->|"Visible Tiles"| BATCHER
    ATLAS_MGR -->|"Atlas BindGroups & UVs"| BATCHER
    BATCHER -->|"Instance Data Upload"| RING_BUF
    CAM -->|"CameraUniform Buffer"| WGSL_PIPE
    RING_BUF -->|"Draw Instanced"| WGSL_PIPE
    WGSL_PIPE --> SWAPCHAIN
```

### 1.2 Core Design Tenets
* **Zero-Allocation Hot Path:** Tile instance extraction, framing lookups, and vertex instance generation operate entirely on pre-allocated reusable vector buffers and ring buffers. No dynamic heap allocations occur during frame rendering.
* **Separation of Concerns:** `crates/asset_loader` owns decoding, caching, and CPU-side atlas packing; `crates/renderer` owns GPU resources, pipelines, shaders, instance buffers, and render passes.
* **Pixel-Snapping Precision:** Camera translation matrix utilizes sub-pixel snapping to eliminate edge shimmering, bilinear filtering blur, and tile seams under floating-point camera motion.
* **Graceful Degradation:** The game boots immediately with high-fidelity procedural 16×16 and 18×18 textures if genuine Terraria `.xnb` files are absent, enabling seamless isolated crate testing and open-source contribution.

---

## 2. wgpu-Based 2D Batched Tile Renderer

### 2.1 Instanced Quad Architecture

Rendering millions of tiles per second in `wgpu` mandates minimizing draw calls and CPU-to-GPU state switching. Rather than uploading 4 full vertices per tile (which wastes memory on redundant positions and UV corners), Horizon-T employs **Hardware Instanced Quads with On-the-Fly Shader Expansion**:

1. **Vertex Geometry:** A single static unit quad vertex buffer (4 vertices, 6 indices) or procedural vertex generation via `@builtin(vertex_index)` in WGSL.
2. **Per-Instance Buffer:** A contiguous buffer of `TileInstance` structs, representing each visible tile quad with its world position, UV bounds, 4-corner smooth lighting colors, texture array/atlas slice, and geometric flags (half-block, slopes).
3. **Hardware Instanced Draw:** A single draw call (`draw_indexed(0..6, 0, 0..instance_count)`) renders up to tens of thousands of tiles per layer in a single command.

```
       Unit Quad (0..1, 0..1)                Instance Data Uploaded Per Visible Tile
    (0,0)---------------(1,0)           ┌──────────────────────────────────────────────┐
      |  \                |             │ Position: (x, y) [f32; 2]                    │
      |    \              |             │ Size: (width, height) [f32; 2]               │
      |      \  Tri 1     |     +       │ UV Bounds: (u_min, v_min, u_max, v_max)      │
      |        \          |             │ Lighting: 4x RGBA (TopLeft, TopRight, etc.)  │
      |  Tri 2   \        |             │ Atlas Layer / Slice: u32                     │
      |            \      |             │ Framing Flags: Slope / HalfBlock / Flips     │
    (0,1)---------------(1,1)           └──────────────────────────────────────────────┘
```

### 2.2 Memory Layout & Struct Alignment

To satisfy WebGPU / WGSL uniform and vertex buffer alignment rules (`std140` / `std430`), the instance structure is carefully packed and aligned:

```rust
/// GPU Instance structure representing a single rendered tile quad.
/// Memory layout: Exactly 64 bytes (cache-line aligned, power of two).
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TileInstance {
    /// World position of the tile top-left corner in pixels: [world_x, world_y].
    pub position: [f32; 2],

    /// Rendered dimensions of the tile quad in pixels: [width, height].
    /// Standard full tile: [16.0, 16.0]. Half block: [16.0, 8.0].
    pub size: [f32; 2],

    /// Normalized texture atlas coordinates: [u_min, v_min, u_max, v_max].
    pub uv_rect: [f32; 4],

    /// Smooth corner lighting colors: packed 32-bit RGBA (Unorm8x4) for each corner.
    /// Order: [Top-Left, Top-Right, Bottom-Left, Bottom-Right].
    /// Using packed u32 reduces instance footprint from 64 bytes to 48 bytes!
    pub corner_colors: [u32; 4],

    /// Texture array slice or atlas page index.
    pub texture_layer: u32,

    /// Bitflags encoding slope shapes, flip-x, flip-y, and wall pass.
    /// Bits 0..3: SlopeType (0=Full, 1=HalfBlock, 2=SlopeNW, 3=SlopeNE, 4=SlopeSW, 5=SlopeSE).
    /// Bit 4: FlipX.
    /// Bit 5: FlipY.
    /// Bit 6: Wall layer (disables slope clipping).
    pub flags: u32,

    /// Padding to align struct size to 64 bytes (cache-line boundary).
    pub _padding: [u32; 2],
}
```

#### Vertex Buffer Layout Descriptor (`wgpu::VertexBufferLayout`)

The instance buffer layout informs `wgpu` how to step through memory per instance:

```rust
impl TileInstance {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &[
            // position: [f32; 2] -> Float32x2 (Offset 0)
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            },
            // size: [f32; 2] -> Float32x2 (Offset 8)
            wgpu::VertexAttribute {
                offset: 8,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x2,
            },
            // uv_rect: [f32; 4] -> Float32x4 (Offset 16)
            wgpu::VertexAttribute {
                offset: 16,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x4,
            },
            // corner_colors: [u32; 4] -> Uint32x4 (Offset 32)
            wgpu::VertexAttribute {
                offset: 32,
                shader_location: 3,
                format: wgpu::VertexFormat::Uint32x4,
            },
            // texture_layer: u32 -> Uint32 (Offset 48)
            wgpu::VertexAttribute {
                offset: 48,
                shader_location: 4,
                format: wgpu::VertexFormat::Uint32,
            },
            // flags: u32 -> Uint32 (Offset 52)
            wgpu::VertexAttribute {
                offset: 52,
                shader_location: 5,
                format: wgpu::VertexFormat::Uint32,
            },
        ],
    };
}
```

### 2.3 WGSL Shader Implementation (`tile.wgsl`)

The shader receives instance attributes, handles slope deformation or UV clipping, interpolates the 4 corner lighting values smoothly across the quad, and samples from a `texture_2d_array` with point/nearest filtering.

```wgsl
// ============================================================================
// Camera Uniform Buffer
// ============================================================================
struct CameraUniform {
    view_proj: mat4x4<f32>,
    viewport_size: vec2<f32>,
    zoom: f32,
    pixel_snap: f32, // 1.0 = enabled, 0.0 = disabled
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var tile_textures: texture_2d_array<f32>;

@group(1) @binding(1)
var tile_sampler: sampler;

// ============================================================================
// Vertex & Instance Inputs
// ============================================================================
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) local_pos: vec2<f32>, // Local 0.0..1.0 within quad
    @location(4) @interpolate(flat) slope_type: u32,
};

// Corner offsets for a unit quad (expanded from vertex_index 0..5)
// Indices: [0, 1, 2, 2, 1, 3] -> Quad (0,0)-(1,0)-(0,1)-(1,1)
const QUAD_CORNER_X = array<f32, 6>(0.0, 1.0, 0.0, 0.0, 1.0, 1.0);
const QUAD_CORNER_Y = array<f32, 6>(0.0, 0.0, 1.0, 1.0, 0.0, 1.0);

fn unpack_unorm4x8(packed_color: u32) -> vec4<f32> {
    let r = f32(packed_color & 0xFFu) / 255.0;
    let g = f32((packed_color >> 8u) & 0xFFu) / 255.0;
    let b = f32((packed_color >> 16u) & 0xFFu) / 255.0;
    let a = f32((packed_color >> 24u) & 0xFFu) / 255.0;
    return vec4<f32>(r, g, b, a);
}

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_id: u32,
    @location(0) inst_pos: vec2<f32>,
    @location(1) inst_size: vec2<f32>,
    @location(2) inst_uv_rect: vec4<f32>, // u_min, v_min, u_max, v_max
    @location(3) inst_corner_colors: vec4<u32>, // TL, TR, BL, BR
    @location(4) inst_layer: u32,
    @location(5) inst_flags: u32,
) -> VertexOutput {
    var out: VertexOutput;

    let corner_x = QUAD_CORNER_X[vertex_id];
    let corner_y = QUAD_CORNER_Y[vertex_id];
    var local_coord = vec2<f32>(corner_x, corner_y);

    let slope_type = inst_flags & 0x0Fu;
    var adjusted_size = inst_size;

    // Half-block height reduction: Y size becomes 8.0, position shifted down by 8px
    var adjusted_pos = inst_pos;
    if (slope_type == 1u) {
        adjusted_size.y = inst_size.y * 0.5;
        adjusted_pos.y = inst_pos.y + inst_size.y * 0.5;
    }

    // World-space vertex position
    var world_pos = adjusted_pos + local_coord * adjusted_size;

    // Screen pixel snapping (eliminates sub-pixel jitter during smooth camera motion)
    if (camera.pixel_snap > 0.5) {
        world_pos = floor(world_pos * camera.zoom + 0.001) / camera.zoom;
    }

    // Transform through 2D Orthographic Projection
    out.clip_position = camera.view_proj * vec4<f32>(world_pos, 0.0, 1.0);

    // UV Interpolation
    let u = mix(inst_uv_rect.x, inst_uv_rect.z, corner_x);
    let v = mix(inst_uv_rect.y, inst_uv_rect.w, corner_y);
    out.uv = vec2<f32>(u, v);

    // Bilinear 4-Corner Smooth Lighting Interpolation
    let c_tl = unpack_unorm4x8(inst_corner_colors.x);
    let c_tr = unpack_unorm4x8(inst_corner_colors.y);
    let c_bl = unpack_unorm4x8(inst_corner_colors.z);
    let c_br = unpack_unorm4x8(inst_corner_colors.w);
    let top_color = mix(c_tl, c_tr, corner_x);
    let bot_color = mix(c_bl, c_br, corner_x);
    out.color = mix(top_color, bot_color, corner_y);

    out.layer = inst_layer;
    out.local_pos = local_coord;
    out.slope_type = slope_type;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Slope Geometry Discard
    // Slope 2: Northwest Wedge (diagonal from (0,0) to (1,1), keep bottom-right: local_y > local_x)
    // Slope 3: Northeast Wedge (diagonal from (1,0) to (0,1), keep bottom-left: local_y > (1.0 - local_x))
    // Slope 4: Southwest Wedge (diagonal, keep top-right: local_y < (1.0 - local_x))
    // Slope 5: Southeast Wedge (diagonal, keep top-left: local_y < local_x)
    switch (in.slope_type) {
        case 2u: {
            if (in.local_pos.y < in.local_pos.x) { discard; }
        }
        case 3u: {
            if (in.local_pos.y < (1.0 - in.local_pos.x)) { discard; }
        }
        case 4u: {
            if (in.local_pos.y > (1.0 - in.local_pos.x)) { discard; }
        }
        case 5u: {
            if (in.local_pos.y > in.local_pos.x) { discard; }
        }
        default: {}
    }

    // Sample texture array with Nearest-Neighbor filtering
    let tex_sample = textureSample(tile_textures, tile_sampler, in.uv, in.layer);

    // Alpha test discard for invisible pixels
    if (tex_sample.a < 0.05) {
        discard;
    }

    // Modulate texture color with smooth vertex lighting
    return tex_sample * in.color;
}
```

### 2.4 Multi-Pass Render Pipeline

To mirror Terraria's visual depth and correct depth sorting without expensive z-sorting, the frame is rendered across 6 ordered sub-passes:

```
Pass 1: Sky & Parallax Backgrounds  (Rendered with camera parallax scale: 0.1x - 0.7x)
Pass 2: Background Wall Layer        (Instanced quads, darkened ambient light 0.75x)
Pass 3: Solid Tiles & Slopes         (Instanced quads, primary foreground)
Pass 4: Liquid Simulation Layer      (Instanced quads with UV sine wave ripple & alpha 0.8)
Pass 5: Dynamic Entities & Particles (Sprites: Player, NPCs, Projectiles, Item Drops)
Pass 6: UI & Debug HUD Layer         (Screen-space pixel-perfect projection)
```

---

## 3. Camera Matrix & Viewport Management

### 3.1 2D Orthographic Projection Derivation

Terraria's game world uses a standard 2D top-down convention:
* **Origin $(0, 0)$:** World top-left corner.
* **$+X$ Axis:** Increases to the right.
* **$+Y$ Axis:** Increases downwards.

WebGPU Normalized Device Coordinates (NDC) require:
* $X \in [-1.0, +1.0]$ from left to right.
* $Y \in [-1.0, +1.0]$ from bottom to top (hence $Y$ is inverted relative to world space).
* $Z \in [0.0, 1.0]$ from near to far plane.

Given:
* Viewport physical dimensions: $W_{\text{px}}, H_{\text{px}}$
* Camera center position in world pixels: $C_x, C_y$
* Zoom scale factor: $s \in [0.5, 4.0]$
* Visible world width: $V_w = \frac{W_{\text{px}}}{s}$
* Visible world height: $V_h = \frac{H_{\text{px}}}{s}$

The transformation from world pixel coordinate $(P_x, P_y)$ to NDC $(N_x, N_y)$ is given by:

$$N_x = \frac{2 \cdot s}{W_{\text{px}}} (P_x - C_x)$$

$$N_y = -\frac{2 \cdot s}{H_{\text{px}}} (P_y - C_y)$$

$$N_z = 0.5$$

Expressed in standard $4 \times 4$ column-major matrix format:

$$M_{\text{view\_proj}} = \begin{bmatrix}
\frac{2 s}{W_{\text{px}}} & 0 & 0 & -\frac{2 s C_x}{W_{\text{px}}} \\
0 & -\frac{2 s}{H_{\text{px}}} & 0 & \frac{2 s C_y}{H_{\text{px}}} \\
0 & 0 & 1 & 0 \\
0 & 0 & 0 & 1
\end{bmatrix}$$

### 3.2 Pixel-Snapping and Anti-Shimmering

In pixel-art renderers, when the camera moves by fractional sub-pixel amounts (e.g., $C_x = 100.32$), nearest-neighbor texel sampling snaps unevenly across tile borders. This creates high-frequency edge flickering and distorted tile widths.

Horizon-T solves this through **Projection-Space Sub-Pixel Snapping**:
```rust
impl Camera2D {
    /// Computes the pixel-snapped camera center to preserve crisp pixel-art geometry.
    pub fn snapped_center(&self) -> (f32, f32) {
        let snapped_x = (self.center_x * self.zoom).round() / self.zoom;
        let snapped_y = (self.center_y * self.zoom).round() / self.zoom;
        (snapped_x, snapped_y)
    }

    /// Generates the 4x4 View-Projection matrix for wgpu.
    pub fn build_view_projection_matrix(&self) -> [[f32; 4]; 4] {
        let (cx, cy) = self.snapped_center();
        let sx = 2.0 * self.zoom / self.viewport_width.max(1.0);
        let sy = -2.0 * self.zoom / self.viewport_height.max(1.0); // Negative to invert Y
        let tx = -cx * sx;
        let ty = -cy * sy;

        // Column-major array layout
        [
            [sx,  0.0, 0.0, 0.0], // Column 0
            [0.0, sy,  0.0, 0.0], // Column 1
            [0.0, 0.0, 1.0, 0.0], // Column 2
            [tx,  ty,  0.0, 1.0], // Column 3
        ]
    }
}
```

### 3.3 Dynamic Viewport & Resize Handling

When `winit` emits `WindowEvent::Resized(physical_size)` or `ScaleFactorChanged`:
1. **Zero-Size Guard:** If `physical_size.width == 0` or `height == 0` (e.g. window minimized), surface reconfiguration is skipped to prevent driver crashes.
2. **Surface Reconfigure:** `surface.configure(&device, &config)` is called with updated physical dimensions.
3. **Camera Viewport Update:** `camera.set_viewport(width, height)`.
4. **Uniform Buffer Refresh:** New matrix written to GPU staging queue via `queue.write_buffer()`.

### 3.4 Spatial Frustum Culling

To avoid sending unnecessary tiles to the GPU, Horizon-T calculates the exact bounding box of visible tile coordinates with a safety margin of 2 tiles (to prevent pop-in during sub-tile framing):

$$\text{min\_tile\_x} = \max\left(0, \left\lfloor \frac{C_x - \frac{W_{\text{px}}}{2s}}{16} \right\rfloor - 2 \right)$$

$$\text{max\_tile\_x} = \min\left(W_{\text{world}} - 1, \left\lceil \frac{C_x + \frac{W_{\text{px}}}{2s}}{16} \right\rceil + 2 \right)$$

$$\text{min\_tile\_y} = \max\left(0, \left\lfloor \frac{C_y - \frac{H_{\text{px}}}{2s}}{16} \right\rfloor - 2 \right)$$

$$\text{max\_tile\_y} = \min\left(H_{\text{world}} - 1, \left\lceil \frac{C_y + \frac{H_{\text{px}}}{2s}}{16} \right\rceil + 2 \right)$$

For mouse interaction and tile destruction, screen pixel coordinates $(S_x, S_y)$ are converted back to world tile coordinates:

$$\text{World}_x = C_x + \frac{S_x - \frac{W_{\text{px}}}{2}}{s}, \quad \text{Tile}_x = \left\lfloor \frac{\text{World}_x}{16} \right\rfloor$$

$$\text{World}_y = C_y + \frac{S_y - \frac{H_{\text{px}}}{2}}{s}, \quad \text{Tile}_y = \left\lfloor \frac{\text{World}_y}{16} \right\rfloor$$

---

## 4. Tile Framing Rules & Autotiling Engine

### 4.1 The 18×18 Sprite Sheet Anatomy

In Terraria, all standard tile textures (such as `Tiles_0.xnb` for Dirt) are formatted as a 2D sheet of tile cells:
* **World Tile Footprint:** $16 \times 16$ screen pixels.
* **Sprite Sheet Tile Cell:** $18 \times 18$ pixels.
* **Gutter (Padding):** $2$ pixels between adjacent frames (or 1px border replication on all sides).
* **Sprite Sheet Dimensions:** 16 columns ($16 \times 18 = 288$ pixels) by 15 rows ($15 \times 18 = 270$ pixels).
* **UV Step Stride:** 
  $$\text{frame\_x} = \text{col} \times 18, \quad \text{frame\_y} = \text{row} \times 18$$
  The sampled sub-rectangle inside the sheet is `[frame_x, frame_y, frame_x + 16, frame_y + 16]`.

```
  |<---- 18 px stride ---->|
  +------------------------+--
  | [16x16 Tile Content]  | 2px gutter
  |                       | (prevents bilinear bleeding)
  +------------------------+--
```

### 4.2 Standard Terraria 3×3 Autotiling Matrix

The standard 16×15 tile sheet organizes frames by neighbor connectivity and visual variety:

| Sheet Region | Columns | Rows | Neighbor Configuration Description |
| :--- | :--- | :--- | :--- |
| **Top-Left Corner** | Col 0 | Row 0 | Connected South and East only. |
| **Top Edge** | Col 1 | Row 0 | Connected South, West, and East. |
| **Top-Right Corner** | Col 2 | Row 0 | Connected South and West only. |
| **Left Edge** | Col 0 | Row 1 | Connected North, South, and East. |
| **Solid Center (3×3 Variations)** | Cols 1..3 | Rows 1..3 | Completely surrounded (all 8 neighbors solid). Terraria provides 9 distinct center variants for organic visual variety! |
| **Right Edge** | Col 2 | Row 1 | Connected North, South, and West. |
| **Bottom-Left Corner** | Col 0 | Row 2 | Connected North and East only. |
| **Bottom Edge** | Col 1 | Row 2 | Connected North, West, and East. |
| **Bottom-Right Corner** | Col 2 | Row 2 | Connected North and West only. |
| **Single Vertical Strip** | Col 3 | Rows 0..2 | Connected North and South; open East and West. |
| **Single Horizontal Strip** | Cols 0..2 | Row 3 | Connected West and East; open North and South. |
| **Isolated Block** | Col 3 | Row 3 | No connections (standalone single tile). |
| **Inside Corners (Inverted)** | Cols 4..7 | Rows 0..3 | Solid blocks with 1 open diagonal neighbor. |

### 4.3 8-Neighbor Bitmask & 256-Entry Look-Up Table (LUT)

To frame tiles in $O(1)$ time per tile per frame, an 8-bit neighbor bitmask is evaluated:

```
        [NW: Bit 4]    [ N: Bit 0]    [NE: Bit 5]
        [ W: Bit 2]    [Tile (x,y)]   [ E: Bit 3]
        [SW: Bit 6]    [ S: Bit 1]    [SE: Bit 7]
```

$$\text{Bitmask} = (N \ll 0) \mid (S \ll 1) \mid (W \ll 2) \mid (E \ll 3) \mid (NW \ll 4) \mid (NE \ll 5) \mid (SW \ll 6) \mid (SE \ll 7)$$

Notice: Diagonal bits ($NW, NE, SW, SE$) are only considered valid if their adjacent cardinal neighbors are also solid (e.g., $NW$ is only evaluated if both $N$ and $W$ are solid). This canonicalizes the 256 theoretical states into 47 standard Wang/Blob autotiling configurations.

#### Deterministic Variant Selection

For tiles that have multiple aesthetic variants (e.g., solid center tiles with 9 variations), Horizon-T computes a deterministic spatial hash from the world tile coordinates:

```rust
#[inline(always)]
pub fn tile_hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x85EBCA6B) ^ (y as u32).wrapping_mul(0xC2B2AE35);
    h = (h ^ (h >> 16)).wrapping_mul(0x7FEB352D);
    h ^ (h >> 15)
}

/// Chooses from variants (e.g. 3 center variations) without storing state
pub fn select_variant(x: i32, y: i32, num_variants: u32) -> u32 {
    tile_hash(x, y) % num_variants
}
```

---

## 5. Texture Atlas & Asset Management Subsystem

### 5.1 Procedural Fallback Generator

When running in an environment without original Terraria game assets (such as continuous integration or fresh developer checkouts), `crates/asset_loader` features a deterministic procedural texture generator:

* **Tile 0 (Dirt):** Base earthy brown (`#855C33`) modulated by high-frequency pseudo-random cellular noise with darker bottom border shading.
* **Tile 1 (Stone):** Neutral rock gray (`#787878`) with simulated Voronoi fractures and highlight fissures.
* **Tile 2 (Grass):** Dirt base with a vibrant top 4-pixel organic green fringe (`#42A82B`).
* **Tile 19 (Wood Platforms):** Horizontal wooden plank grain with 1-pixel support edges.
* **Missing Asset Texture:** Classic $16 \times 16$ magenta (`#FF00FF`) and black (`#000000`) 2×2 checkerboard grid.

Every procedural texture is generated with standard $18 \times 18$ frame spacing across the canonical 16×15 grid, ensuring identical UV layout and framing compatibility.

```rust
pub struct ProceduralTileGenerator;

impl ProceduralTileGenerator {
    pub const SHEET_WIDTH: u32 = 288;
    pub const SHEET_HEIGHT: u32 = 270;

    pub fn generate_dirt() -> Vec<u8> {
        let mut buffer = vec![0u8; (Self::SHEET_WIDTH * Self::SHEET_HEIGHT * 4) as usize];
        // Populate 16x15 frames with procedural noise and borders
        for col in 0..16 {
            for row in 0..15 {
                Self::fill_frame(&mut buffer, col, row, [133, 92, 51, 255], [105, 71, 37, 255]);
            }
        }
        buffer
    }
}
```

### 5.2 Native Terraria XNB Decompression & Parser

Terraria packages its visual assets as Microsoft XNA Content Pipeline binaries (`.xnb`). Horizon-T implements a native Rust parser capable of unpacking both uncompressed and LZX-compressed containers.

#### 5.2.1 XNB Binary Format Specification

```
Offset  Size     Type     Description
--------------------------------------------------------------------------
0x00    3 bytes  ASCII    Magic identifier: "XNB" (0x58, 0x4E, 0x42)
0x03    1 byte   char     Target platform: 'w' (Windows PC / DirectX)
0x04    1 byte   uint8    XNB Format Version: 0x05 (XNA Game Studio 4.0)
0x05    1 byte   uint8    Flags:
                          Bit 0 (0x01): HiDef profile (1) or Reach (0)
                          Bit 7 (0x80): Compressed with LZX compression
0x06    4 bytes  uint32   Total file size including header (Little-Endian)
--------------------------------------------------------------------------
IF COMPRESSED (Flags & 0x80 != 0):
0x0A    4 bytes  uint32   Decompressed payload size (Little-Endian)
0x0E    N bytes  Binary   LZX compressed bitstream blocks (64KB sliding window)
--------------------------------------------------------------------------
DECOMPRESSED PAYLOAD:
- Type Reader Manifest:
  * 7-bit encoded int: Number of Type Readers
  * For each reader:
    - Pascal String: Reader type name (e.g., "Microsoft.Xna.Framework.Content.Texture2DReader")
    - Int32: Reader version number
  * 7-bit encoded int: Number of shared resources (typically 0 for textures)
- Primary Asset Object (Texture2DReader):
  * 7-bit encoded int: Object type index + 1
  * Int32: SurfaceFormat (0 = SurfaceFormat.Color / RGBA32)
  * UInt32: Width in pixels (e.g., 288)
  * UInt32: Height in pixels (e.g., 270)
  * UInt32: Mipmap count (1 for 2D sprites)
  * UInt32: Data size in bytes (Width * Height * 4)
  * Raw Byte Array: [R, G, B, A] uncompressed pixel data!
```

#### 5.2.2 LZX Decompression Engine

Microsoft LZX is an LZ77 variant with dynamic Huffman coding using a sliding window of 64KB ($2^{16}$ bytes, window parameter $16$). Horizon-T embeds a zero-dependency Rust implementation of the LZX decompressor:

* **Block Types:** Verbatim Blocks, Aligned Offset Blocks, and Uncompressed Blocks.
* **Huffman Trees:** Pre-tree (20 elements, 3 bits), Main tree (up to 656 elements), Length tree (249 elements), and Aligned offset tree (8 elements).
* **Intel E8/E9 Call Translation:** LZX includes an optional x86 CALL instruction preprocessor. In XNB textures, the file payload size disables or preserves this translation safely.

### 5.3 Dynamic Texture Atlas Manager

With over 600 tile types and 300 wall types, loading individual GPU textures would trigger thousands of descriptor bind switches. 

Horizon-T utilizes **`wgpu::TextureViewDimension::D2Array`** (Texture Array Layers) combined with **2D Bin Packing**:
* **Uniform Tile Sheets:** Fixed $288 \times 270$ tile sheets are placed directly into slices of a single `Texture2DArray` (e.g., 2048×2048 with 64 slices).
* **Irregular Sprites:** Loose entity sprites, items, and UI icons are packed into 2048×2048 dynamic atlas pages using a Guillotine rectangle-packing algorithm.
* **Atlas Allocation Cache:** Returns a lightweight `AtlasHandle` containing `(layer_index, uv_min, uv_max)`.

---

## 6. Crate Architecture & Public Interfaces

The rendering stack is divided into two distinct crates within the Horizon-T workspace:
1. `crates/renderer`: Low-level graphics pipeline, GPU context, shaders, batching, camera, and window integration.
2. `crates/asset_loader`: File I/O, XNB unpacking, LZX decompression, procedural generation, framing tables, and texture atlasing.

```
crates/
├── asset_loader/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── xnb/
│       │   ├── mod.rs
│       │   ├── header.rs
│       │   ├── lzx.rs
│       │   └── texture.rs
│       ├── procedural/
│       │   ├── mod.rs
│       │   └── generator.rs
│       ├── framing/
│       │   ├── mod.rs
│       │   ├── bitmask.rs
│       │   ├── lut.rs
│       │   └── rules.rs
│       └── atlas/
│           ├── mod.rs
│           ├── packer.rs
│           └── registry.rs
└── renderer/
    ├── Cargo.toml
    └── src/
        ├── lib.rs
        ├── gpu/
        │   ├── mod.rs
        │   ├── context.rs
        │   └── surface.rs
        ├── camera/
        │   ├── mod.rs
        │   ├── camera2d.rs
        │   └── uniform.rs
        ├── batcher/
        │   ├── mod.rs
        │   ├── tile_batcher.rs
        │   ├── instance.rs
        │   └── ring_buffer.rs
        ├── pipeline/
        │   ├── mod.rs
        │   ├── tile_pipeline.rs
        │   └── shaders/
        │       ├── tile.wgsl
        │       └── lighting.wgsl
        └── lighting/
            ├── mod.rs
            └── smooth_light.rs
```

### 6.1 `crates/asset_loader` Interface Specification

#### `Cargo.toml`
```toml
[package]
name = "asset_loader"
version = "0.1.0"
edition = "2024"

[dependencies]
thiserror = "2.0"
log = "0.4"
bytemuck = { version = "1.20", features = ["derive"] }
image = { version = "0.25", default-features = false, features = ["png"] }
```

#### `crates/asset_loader/src/lib.rs`
```rust
pub mod atlas;
pub mod framing;
pub mod procedural;
pub mod xnb;

pub use atlas::{AtlasHandle, TextureAtlasRegistry};
pub use framing::{NeighborBitmask, SlopeType, TileFrameTable};
pub use procedural::ProceduralTileGenerator;
pub use xnb::{XnbError, XnbTexture, read_xnb_texture};
```

#### `crates/asset_loader/src/xnb/mod.rs`
```rust
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub mod errors {
    use super::*;

    #[derive(Error, Debug)]
    pub enum XnbError {
        #[error("Invalid XNB magic identifier (expected 'XNB', found {0:?})")]
        InvalidMagic([u8; 3]),

        #[error("Unsupported target platform '{0}'")]
        UnsupportedPlatform(char),

        #[error("Unsupported XNB format version {0} (expected version 5)")]
        UnsupportedVersion(u8),

        #[error("LZX decompression error: {0}")]
        DecompressionFailed(String),

        #[error("Type reader not supported: {0}")]
        UnsupportedTypeReader(String),

        #[error("IO Error: {0}")]
        Io(#[from] std::io::Error),
    }
}

pub use errors::XnbError;

/// Decoded uncompressed 2D texture from an XNB container.
#[derive(Clone, Debug)]
pub struct XnbTexture {
    pub width: u32,
    pub height: u32,
    pub mipmap_count: u32,
    /// Raw uncompressed 32-bit RGBA pixel buffer (len = width * height * 4).
    pub rgba_pixels: Vec<u8>,
}

/// Reads and decompresses a Texture2D from an XNB file on disk.
pub fn read_xnb_texture<P: AsRef<Path>>(path: P) -> Result<XnbTexture, XnbError> {
    let data = std::fs::read(path)?;
    parse_xnb_texture_from_memory(&data)
}

/// Parses an in-memory XNB byte buffer into raw RGBA pixels.
pub fn parse_xnb_texture_from_memory(bytes: &[u8]) -> Result<XnbTexture, XnbError>;
```

#### `crates/asset_loader/src/framing/mod.rs`
```rust
/// Slope and half-block shapes supported by Terraria's geometry engine.
#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SlopeType {
    None = 0,
    HalfBlock = 1,
    SlopeNW = 2,
    SlopeNE = 3,
    SlopeSW = 4,
    SlopeSE = 5,
}

/// 8-neighbor spatial connectivity query.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct NeighborBitmask {
    pub north: bool,
    pub south: bool,
    pub west: bool,
    pub east: bool,
    pub north_west: bool,
    pub north_east: bool,
    pub south_west: bool,
    pub south_east: bool,
}

impl NeighborBitmask {
    /// Packs the 8 neighbors into an 8-bit integer mask.
    pub fn to_bitmask(self) -> u8 {
        let mut mask = 0u8;
        if self.north { mask |= 1 << 0; }
        if self.south { mask |= 1 << 1; }
        if self.west  { mask |= 1 << 2; }
        if self.east  { mask |= 1 << 3; }
        // Diagonals valid only if both adjacent cardinals exist
        if self.north_west && self.north && self.west  { mask |= 1 << 4; }
        if self.north_east && self.north && self.east  { mask |= 1 << 5; }
        if self.south_west && self.south && self.west  { mask |= 1 << 6; }
        if self.south_east && self.south && self.east  { mask |= 1 << 7; }
        mask
    }
}

/// Table for converting 8-neighbor bitmasks into pixel offsets (frameX, frameY).
pub struct TileFrameTable;

impl TileFrameTable {
    /// Computes the pixel coordinate (frameX, frameY) in the 18x18 sheet for a tile.
    pub fn get_frame_coord(
        tile_type: u16,
        neighbors: NeighborBitmask,
        world_x: i32,
        world_y: i32,
    ) -> (i16, i16);
}
```

---

### 6.2 `crates/renderer` Interface Specification

#### `Cargo.toml`
```toml
[package]
name = "renderer"
version = "0.1.0"
edition = "2024"

[dependencies]
asset_loader = { path = "../asset_loader" }
wgpu = "24.0"
winit = { version = "0.30", default-features = false, features = ["rwh_06"] }
bytemuck = { version = "1.20", features = ["derive"] }
log = "0.4"
thiserror = "2.0"
```

#### `crates/renderer/src/lib.rs`
```rust
pub mod batcher;
pub mod camera;
pub mod gpu;
pub mod lighting;
pub mod pipeline;

pub use batcher::{TileBatcher, TileInstance};
pub use camera::Camera2D;
pub use gpu::GpuContext;
pub use pipeline::TilePipeline;

/// Main high-level renderer orchestrator for Horizon-T.
pub struct WorldRenderer {
    pub gpu: GpuContext,
    pub camera: Camera2D,
    pub tile_batcher: TileBatcher,
    pub tile_pipeline: TilePipeline,
}

impl WorldRenderer {
    /// Initializes wgpu device, queue, surface, camera, and render pipelines.
    pub async fn new(window: std::sync::Arc<winit::window::Window>) -> Result<Self, gpu::GpuError>;

    /// Handles window resizing and surface reconfiguration.
    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>);

    /// Begins a new frame, clears buffers, and prepares batching.
    pub fn begin_frame(&mut self);

    /// Submits visible tile instances and dispatches draw calls to swapchain.
    pub fn render_frame(&mut self) -> Result<(), wgpu::SurfaceError>;
}
```

#### `crates/renderer/src/camera/camera2d.rs`
```rust
/// 2D Orthographic Camera with pixel-snapping and arbitrary zoom.
#[derive(Clone, Debug)]
pub struct Camera2D {
    pub center_x: f32,
    pub center_y: f32,
    pub zoom: f32,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub pixel_snapping_enabled: bool,
}

impl Camera2D {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            zoom: 1.0,
            viewport_width: width,
            viewport_height: height,
            pixel_snapping_enabled: true,
        }
    }

    /// Sets the physical window viewport size.
    pub fn set_viewport(&mut self, width: f32, height: f32) {
        self.viewport_width = width;
        self.viewport_height = height;
    }

    /// Translates camera center by world-space delta.
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.center_x += dx;
        self.center_y += dy;
    }

    /// Sets zoom scale with clamping (0.25x to 8.0x).
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.25, 8.0);
    }

    /// Computes world-space tile index bounds visible inside the current frustum.
    pub fn visible_tile_bounds(
        &self,
        world_width_tiles: i32,
        world_height_tiles: i32,
    ) -> (i32, i32, i32, i32) {
        let half_w = (self.viewport_width / (2.0 * self.zoom)).ceil();
        let half_h = (self.viewport_height / (2.0 * self.zoom)).ceil();

        let min_x = (((self.center_x - half_w) / 16.0).floor() as i32 - 2).max(0);
        let max_x = (((self.center_x + half_w) / 16.0).ceil() as i32 + 2).min(world_width_tiles - 1);
        let min_y = (((self.center_y - half_h) / 16.0).floor() as i32 - 2).max(0);
        let max_y = (((self.center_y + half_h) / 16.0).ceil() as i32 + 2).min(world_height_tiles - 1);

        (min_x, min_y, max_x, max_y)
    }

    /// Converts physical screen coordinates to world pixel coordinates.
    pub fn screen_to_world(&self, screen_x: f32, screen_y: f32) -> (f32, f32) {
        let (cx, cy) = if self.pixel_snapping_enabled {
            ((self.center_x * self.zoom).round() / self.zoom, (self.center_y * self.zoom).round() / self.zoom)
        } else {
            (self.center_x, self.center_y)
        };

        let world_x = cx + (screen_x - self.viewport_width * 0.5) / self.zoom;
        let world_y = cy + (screen_y - self.viewport_height * 0.5) / self.zoom;
        (world_x, world_y)
    }

    /// Generates 4x4 matrix for WGSL uniform upload.
    pub fn build_matrix(&self) -> [[f32; 4]; 4];
}
```

#### `crates/renderer/src/batcher/tile_batcher.rs`
```rust
use super::instance::TileInstance;

/// Accumulates tile instances per frame and uploads them to a dynamic GPU buffer.
pub struct TileBatcher {
    instances: Vec<TileInstance>,
    gpu_instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
}

impl TileBatcher {
    pub const INITIAL_CAPACITY: usize = 32_768; // Accommodates 4K at 1.0x zoom

    pub fn new(device: &wgpu::Device) -> Self;

    /// Clears CPU instance vector without deallocating capacity.
    pub fn clear(&mut self) {
        self.instances.clear();
    }

    /// Pushes a tile quad to the active batch.
    #[inline(always)]
    pub fn push_tile(&mut self, instance: TileInstance) {
        self.instances.push(instance);
    }

    /// Ensures the GPU instance buffer is large enough, then writes CPU instances.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue);

    /// Dispatches instanced draw call within an active render pass.
    pub fn draw<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>);
}
```

---

## 7. End-to-End Walkthrough & Integration Example

The following self-contained integration illustrates how `crates/renderer` and `crates/asset_loader` collaborate in the core game loop:

```rust
use std::sync::Arc;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::window::WindowBuilder;

use asset_loader::{
    NeighborBitmask, ProceduralTileGenerator, SlopeType, TileFrameTable, read_xnb_texture
};
use renderer::{Camera2D, TileBatcher, TileInstance, WorldRenderer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let window = Arc::new(WindowBuilder::new()
        .with_title("Horizon-T (Terraria-Rust)")
        .with_inner_size(winit::dpi::PhysicalSize::new(1920, 1080))
        .build(&event_loop)?);

    // 1. Initialize GPU World Renderer
    let mut renderer = WorldRenderer::new(window.clone()).await?;

    // 2. Load Texture Asset (Try Native XNB first, fallback to Procedural Generator)
    let dirt_texture = match read_xnb_texture("Content/Images/Tiles_0.xnb") {
        Ok(xnb) => {
            println!("Loaded genuine Terraria Dirt sheet: {}x{}", xnb.width, xnb.height);
            xnb.rgba_pixels
        }
        Err(err) => {
            eprintln!("XNB not found ({:?}), utilizing procedural fallback...", err);
            ProceduralTileGenerator::generate_dirt()
        }
    };

    // 3. Populate Texture Array / Atlas
    renderer.upload_tile_sheet(0, &dirt_texture, 288, 270);

    // 4. Main Event Loop
    event_loop.run(move |event, target| {
        match event {
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                renderer.resize(size);
            }
            Event::WindowEvent { event: WindowEvent::RedrawRequested, .. } => {
                renderer.begin_frame();

                // Compute visible frustum bounds
                let (min_x, min_y, max_x, max_y) = renderer.camera.visible_tile_bounds(4200, 1200);

                // Collect visible tiles and compute autotiling frames
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        // Sample neighbor connectivity from game world
                        let neighbors = NeighborBitmask {
                            north: y > 0,
                            south: true,
                            west: x > 0,
                            east: true,
                            north_west: true,
                            north_east: true,
                            south_west: true,
                            south_east: true,
                        };

                        let (frame_x, frame_y) = TileFrameTable::get_frame_coord(0, neighbors, x, y);

                        // UV normalized bounds inside 288x270 sheet
                        let u_min = frame_x as f32 / 288.0;
                        let v_min = frame_y as f32 / 270.0;
                        let u_max = (frame_x + 16) as f32 / 288.0;
                        let v_max = (frame_y + 16) as f32 / 270.0;

                        // Smooth lighting colors for 4 corners (Packed 0xAABBGGRR)
                        let corner_light = 0xFFFFFFFF; // Full bright white light

                        renderer.tile_batcher.push_tile(TileInstance {
                            position: [x as f32 * 16.0, y as f32 * 16.0],
                            size: [16.0, 16.0],
                            uv_rect: [u_min, v_min, u_max, v_max],
                            corner_colors: [corner_light, corner_light, corner_light, corner_light],
                            texture_layer: 0,
                            flags: SlopeType::None as u32,
                            _padding: [0, 0],
                        });
                    }
                }

                // Upload instances and present frame
                if let Err(e) = renderer.render_frame() {
                    eprintln!("Render frame error: {:?}", e);
                }
            }
            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        }
    })?;

    Ok(())
}
```

---

## 8. Performance Targets & Verification Strategy

| Metric | Target | Verification Method |
| :--- | :--- | :--- |
| **Framerate (1080p, 1.0x Zoom)** | Solid 144 FPS ($< 6.94\text{ ms}/\text{frame}$) | Tracy GPU Profiler / `wgpu::QuerySet` timestamp queries. |
| **Framerate (4K, 0.5x Zoom, 100k quads)** | Solid 60 FPS ($< 16.6\text{ ms}/\text{frame}$) | Stress test benchmark with all 6 render passes active. |
| **Instance Upload Bandwidth** | $< 2.5\text{ MB}/\text{frame}$ (at 40,000 tiles) | Zero per-frame allocations; dynamic ring buffer reuse. |
| **XNB Parse & Decompress Time** | $< 1.2\text{ ms}$ per 288×270 texture | Criterion benchmarks on `Tiles_0.xnb` LZX decompression. |
| **Tile Seam / Shimmering** | 0 visible artifacts during smooth pan | Visual unit tests with pixel diff verification under fractional camera movement. |
