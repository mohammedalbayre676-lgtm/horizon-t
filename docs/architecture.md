# Horizon-T / Terraria-Rust: Engine Architecture Specification

This document provides the authoritative technical architecture, concurrency specification, coordinate systems, memory layout, subsystem sequencing, and crate decomposition for **Project Terraria-Rust** (codename **Horizon-T**): a high-performance, deterministic, memory-safe reimplementation of vanilla Terraria in modern Rust.

---

## 1. Architectural Overview & Design Philosophy

Horizon-T is engineered from first principles around five non-negotiable core pillars:

1. **Deterministic 60 Hz Simulation**: All gameplay logic, player movement, physics integration, tile interactions, liquid simulation, and mob AI advance in deterministic, discrete ticks of exactly $1/60$ second ($\approx 16.6667\text{ ms}$).
2. **Decoupled Asynchronous Rendering**: Rendering is decoupled from simulation. The graphics pipeline targets arbitrary monitor refresh rates (60 Hz, 144 Hz, 240 Hz, or uncapped VSync) using sub-pixel state interpolation ($\alpha$-blending) between simulation ticks, preventing visual stutter without desynchronizing game logic.
3. **Cache-Conscious Data-Oriented Memory Layout**: Tiles and chunks are packed to match CPU cache lines and page boundaries. Each tile occupies exactly 16 bytes, allowing an entire 32x32 chunk (1,024 tiles) to fit within 16 KB (fitting comfortably within L1D CPU cache).
4. **Vanilla 1:1 Protocol & Save Compatibility**: Complete binary compatibility with vanilla Terraria world formats (`.wld`), network packets (TCP port 7777), item IDs, tile IDs, and collision geometry.
5. **Strict Crate Boundaries & Minimal Coupling**: Clean separation of domain logic into modular crates connected via strongly typed interfaces and asynchronous event channels.

```mermaid
flowchart TD
    subgraph ClientWindowing ["Client Host & Windowing (apps/terraria_rust)"]
        WinitLoop["winit Event Loop"]
        InputPoller["Input Collector"]
        TimeAccum["Time Accumulator (Fixed 60Hz)"]
    end

    subgraph SimulationLoop ["Deterministic Simulation Loop (60 Hz Fixed Tick)"]
        direction TB
        InputSync["Input Processing"]
        PlayerPhys["Player Kinematics & Physics (crates/player & crates/physics)"]
        EntityAI["NPC & Projectile AI (crates/entities)"]
        CombatSys["Combat & Damage Resolution (crates/combat)"]
        LiquidSim["Cellular Liquid Automata (crates/liquids)"]
        TileTick["Tile Updates & Falling Blocks (crates/world)"]
        LightSim["Asynchronous BFS Light Propagation (crates/lighting)"]
        StateSnapshot["Simulation State Snapshot Export"]
        
        InputSync --> PlayerPhys --> EntityAI --> CombatSys --> LiquidSim --> TileTick --> LightSim --> StateSnapshot
    end

    subgraph MemoryStorage ["World & Registry State (Thread-Safe Shared Storage)"]
        WorldGrid["WorldMap (32x32 Chunks, 16B Tiles)"]
        Registries["Data-Driven Registries (Tile, Item, NPC)"]
    end

    subgraph MessagePassing ["Inter-Thread Communication Channels"]
        SimToRender["Snapshot RingBuffer / Double Buffer (Positions, Lights)"]
        EventChannel["Crossbeam Channel (Sounds, Particles, Damage Numbers)"]
        NetChannel["Network Packet Sync Channels"]
    end

    subgraph RenderEngine ["Render Thread & Pipeline (crates/renderer)"]
        RenderInterp["Alpha Interpolator (Previous -> Current)"]
        Camera2D["2D Camera Matrix & View Culling"]
        TilemapPass["Instanced Tilemap & Wall Pass"]
        SpritePass["Batched Sprite Pass (Player, NPCs, Items)"]
        LightComposite["Lightmap Multiplicative Composite Pass"]
        PostProcess["Screen Effects & Water Shaders"]
        WgpuPresent["wgpu SwapChain Presentation"]
        
        RenderInterp --> Camera2D --> TilemapPass --> SpritePass --> LightComposite --> PostProcess --> WgpuPresent
    end

    WinitLoop --> InputPoller
    InputPoller --> InputSync
    TimeAccum -->|Step Fixed Tick| SimulationLoop
    SimulationLoop <--> MemoryStorage
    StateSnapshot --> SimToRender
    SimulationLoop --> EventChannel
    SimToRender --> RenderInterp
```

---

## 2. Cargo Workspace Architecture

The workspace is organized as a Cargo multi-crate workspace under `crates/` and application entry points under `apps/`.

### 2.1 Workspace Manifest Layout

```
Terraria-Rust/
├── Cargo.toml                      # Root workspace manifest
├── docs/
│   └── architecture.md             # Engine architecture & design specification
├── crates/
│   ├── core/                       # Foundational types, coordinates, IDs, math, events
│   ├── world/                      # Tile grid, 32x32 chunks, world map, dirty tracking
│   ├── world_format/               # .wld binary serialization, RLE compression, save/load
│   ├── lighting/                   # Asynchronous BFS multi-color light propagation & lightmaps
│   ├── liquids/                    # Cellular automata liquid settling (Water, Lava, Honey, Shimmer)
│   ├── physics/                    # AABB swept collision, step-up, 45° slopes, platforms
│   ├── items/                      # Item definitions, inventories, prefixes, stats
│   ├── player/                     # Player state, kinematic controller, animation, buffs
│   ├── entities/                   # NPCs, projectiles, loose drops, dust, gore lifecycle
│   ├── combat/                     # Classic/Expert/Master defense formulas, crits, knockback
│   ├── crafting/                   # Recipes, crafting stations, condition checks
│   ├── networking/                 # Vanilla TCP packet serialization & client-server sync
│   ├── audio/                      # Spatial 2D sound falloff & adaptive music manager
│   ├── asset_loader/               # XNB unpacker, texture atlasing, sprite sheet frames
│   └── renderer/                   # wgpu 2D pipeline, sprite batching, light composite, camera
└── apps/
    └── terraria_rust/              # Desktop binary, winit event loop, game state manager
```

### 2.2 Crate Decomposition Matrix

| Crate Name | Primary Responsibilities | Direct Dependencies | Downstream Consumers |
| :--- | :--- | :--- | :--- |
| `crates/core` | WorldPos, TilePos, ChunkPos, Typed IDs (`TileId`, `ItemId`, `NpcId`), AABB, events, constants | `glam`, `serde`, `bytemuck` | All crates |
| `crates/world` | 16-byte packed `Tile`, 32x32 `Chunk`, `WorldMap` spatial grid, tile properties registry | `terraria_core`, `parking_lot`, `bytemuck` | `world_format`, `physics`, `lighting`, `liquids`, `renderer`, `app` |
| `crates/world_format` | Parser & writer for vanilla `.wld` files, RLE tile compression, header metadata | `terraria_core`, `terraria_world`, `byteorder`, `flate2` | `apps/terraria_rust` |
| `crates/lighting` | BFS flood-fill multi-color lighting, lightmaps, air/solid attenuation | `terraria_core`, `terraria_world`, `rayon` | `crates/renderer`, `apps/terraria_rust` |
| `crates/liquids` | Liquid cellular automata, volume transfer, reactions (Obsidian, Honey Block, Aetherium) | `terraria_core`, `terraria_world` | `apps/terraria_rust` |
| `crates/physics` | Swept AABB kinematic collision, step-up traversal, half-bricks, slopes, platforms | `terraria_core`, `terraria_world`, `glam` | `crates/player`, `crates/entities`, `apps/terraria_rust` |
| `crates/items` | Item instances, 50-slot inventory, hotbar, ammo/coin slots, item registry, prefixes | `terraria_core`, `serde` | `player`, `entities`, `crafting`, `app` |
| `crates/player` | Player controller, kinematic state, jumping, movement drag, item animation | `terraria_core`, `terraria_world`, `terraria_physics`, `terraria_items` | `apps/terraria_rust` |
| `crates/entities` | NPC mobs, town NPCs, projectiles, dropped items, dust particles, AI loops | `terraria_core`, `terraria_world`, `terraria_physics`, `terraria_items` | `apps/terraria_rust` |
| `crates/combat` | Armor mitigation (50%/75%/100%), crits, knockback impulse vectors, iframes | `terraria_core`, `glam` | `player`, `entities`, `app` |
| `crates/crafting` | Recipe definitions, crafting station proximity validation, ingredient matching | `terraria_core`, `terraria_items` | `apps/terraria_rust` |
| `crates/networking` | Vanilla TCP packet framing (length + packet_id + body), handshake, sync | `terraria_core`, `byteorder` | `apps/terraria_rust` |
| `crates/audio` | Spatial 2D audio attenuation, sound effects bank, music track sequencing | `terraria_core`, `glam` | `apps/terraria_rust` |
| `crates/asset_loader`| Vanilla XNB decompression, PNG image loaders, texture atlas packing | `terraria_core`, `image`, `byteorder` | `crates/renderer`, `apps/terraria_rust` |
| `crates/renderer` | wgpu 2D pipeline, instanced tile renderer, sprite batching, light composite shader, camera | `terraria_core`, `terraria_world`, `terraria_lighting`, `wgpu`, `winit` | `apps/terraria_rust` |
| `apps/terraria_rust` | Native binary entry point, window management, fixed 60Hz loop, snapshot interpolation | All workspace crates | Final client executable |

---

## 3. Coordinate Systems & Spatial Mathematics

Terraria-Rust operates across four rigorously defined coordinate spaces. Correct transformations between these spaces are critical for deterministic collision, correct tile sampling, and jitter-free rendering.

```
+---------------------------------------------------------------------------------------+
| Screen / Viewport Space (ScreenPos: Pixels relative to window top-left)               |
|                                                                                       |
|   to_world()  │  Camera Position & Zoom Transform                                     |
|               ▼                                                                       |
| World Space (WorldPos: Sub-pixel continuous f32 coordinates in Pixels)                |
|                                                                                       |
|   / 16.0      │  Continuous to Discrete Tile Mapping                                  |
|               ▼                                                                       |
| Tile Space (TilePos: Discrete integer i32 grid coordinates, 1 Tile = 16x16 px)        |
|                                                                                       |
|   div_euclid  │  Grouping into Chunks (32x32 Tiles)                                   |
|               ▼                                                                       |
| Chunk Space (ChunkPos: Discrete integer i32 coordinates, 1 Chunk = 512x512 px)       |
+---------------------------------------------------------------------------------------+
```

### 3.1 Mathematical Definitions

1. **World Coordinates (`WorldPos`)**:
   - Continuous 2D sub-pixel floating-point coordinates `(x: f32, y: f32)` expressed in **world pixels**.
   - Origin `(0.0, 0.0)` is the top-left boundary of the game world.
   - 1 Tile corresponds to exactly $16.0 \times 16.0$ world pixels.
   - Entities, velocity vectors, and camera positions exist in `WorldPos`.

2. **Tile Coordinates (`TilePos`)**:
   - Discrete 2D integer coordinates `(x: i32, y: i32)`.
   - Tile $(x, y)$ occupies the continuous world bounding box:
     $$\left[x \times 16.0,\; (x + 1) \times 16.0\right) \times \left[y \times 16.0,\; (y + 1) \times 16.0\right)$$
   - Conversion from world space:
     $$x_{\text{tile}} = \lfloor x_{\text{world}} / 16.0 \rfloor, \quad y_{\text{tile}} = \lfloor y_{\text{world}} / 16.0 \rfloor$$

3. **Chunk Coordinates (`ChunkPos`)**:
   - Discrete integer coordinates `(cx: i32, cy: i32)`.
   - Each chunk spans $32 \times 32$ tiles ($512.0 \times 512.0$ world pixels).
   - Conversion uses Euclidean division to properly handle negative coordinates:
     $$cx = x_{\text{tile}} \operatorname{div\_euclid} 32, \quad cy = y_{\text{tile}} \operatorname{div\_euclid} 32$$
   - Local tile coordinates within chunk $[0..31, 0..31]$:
     $$lx = x_{\text{tile}} \operatorname{rem\_euclid} 32, \quad ly = y_{\text{tile}} \operatorname{rem\_euclid} 32$$
   - Flattened 1D chunk array index:
     $$\text{index} = ly \times 32 + lx \quad (\text{range } 0..1023)$$

4. **Screen / Viewport Coordinates (`ScreenPos`)**:
   - Continuous coordinates in window client pixels where $(0, 0)$ is the top-left of the window surface.
   - Transformation to world space:
     $$\mathbf{P}_{\text{world}} = \mathbf{P}_{\text{camera}} + \frac{\mathbf{P}_{\text{screen}} - (\mathbf{S}_{\text{viewport}} \times 0.5)}{\text{zoom}}$$

---

## 4. Tile Representation & Memory Architecture

### 4.1 Packed 16-Byte `Tile` Structure

A standard Terraria Large World is $8,400 \times 2,400 = 20,160,000$ tiles. If an unoptimized tile struct uses 48 bytes, the world map would consume ~1 GB of RAM just for tile data.
Horizon-T packs all tile metadata into an exact **16-byte cache-aligned struct**, using `#[repr(C)]` and implementing `bytemuck::Pod` and `bytemuck::Zeroable` for zero-copy memory operations.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct Tile {
    pub tile_id: u16,        // 2 bytes: Tile ID (0 = none/air)
    pub frame_x: i16,        // 2 bytes: Texture sheet X offset
    pub frame_y: i16,        // 2 bytes: Texture sheet Y offset
    pub wall_id: u16,        // 2 bytes: Background wall ID (0 = none)
    pub liquid_amount: u8,   // 1 byte:  Liquid level [0..255]
    pub liquid_type: u8,     // 1 byte:  0=None, 1=Water, 2=Lava, 3=Honey, 4=Shimmer
    pub flags: u8,           // 1 byte:  bit 0: active, bits 1-3: slope, bit 4: actuator, bit 5: in_active
    pub wire_flags: u8,      // 1 byte:  bit 0: red, bit 1: green, bit 2: blue, bit 3: yellow
    pub tile_color: u8,      // 1 byte:  Paint color [0..30]
    pub wall_color: u8,      // 1 byte:  Wall paint color [0..30]
    pub _padding: [u8; 2],   // 2 bytes: Struct alignment to 16 bytes
}
```

#### Memory Budget Across World Sizes:

| World Size | Tile Dimensions | Total Tiles | Chunk Count ($32 \times 32$) | Memory Footprint (16B Tile) |
| :--- | :--- | :--- | :--- | :--- |
| **Small** | $4,200 \times 1,200$ | $5,040,000$ | $132 \times 38 = 5,016$ | **80.64 MB** |
| **Medium** | $6,400 \times 1,800$ | $11,520,000$ | $200 \times 57 = 11,400$ | **184.32 MB** |
| **Large** | $8,400 \times 2,400$ | $20,160,000$ | $263 \times 75 = 19,725$ | **322.56 MB** |

The entire large world easily resides in main memory without paging, enabling instantaneous world-wide spatial queries.

### 4.2 Chunk Layout & Cache Locality

- Each chunk stores a contiguous array: `[Tile; 1024]` ($16 \text{ KB}$).
- Chunks maintain fine-grained dirty flags:
  - `dirty_mesh`: Tile geometry or UV framing changed; GPU vertex buffers must be rebuilt.
  - `dirty_lighting`: Tile light emission or opacity changed; triggers local BFS light propagation.
  - `dirty_liquid`: Un-settled liquid present in chunk; enqueued in cellular automata simulator.
  - `dirty_disk_save`: Chunk was modified and requires serialization to disk during auto-save.

---

## 5. Simulation Loop & Concurrency Boundaries

### 5.1 Fixed 60 Hz Timestep Engine Loop

Gameplay logic is strictly deterministic and advances at 60 ticks per second ($\Delta t = 1/60\text{ s}$). The accumulator pattern is implemented in `apps/terraria_rust`:

```rust
// apps/terraria_rust/src/game_loop.rs
pub fn step_frame<F>(&mut self, mut tick_fn: F) -> f32
where
    F: FnMut(u64),
{
    let current_time = Instant::now();
    let mut frame_time = (current_time - self.last_frame_time).as_secs_f32();
    self.last_frame_time = current_time;

    // Spiral-of-death clamp (caps maximum simulation steps per frame at hitch)
    if frame_time > 0.25 {
        frame_time = 0.25;
    }

    self.accumulator += frame_time;

    while self.accumulator >= FIXED_DELTA_TIME {
        tick_fn(self.tick_count);
        self.tick_count += 1;
        self.accumulator -= FIXED_DELTA_TIME;
    }

    // Alpha blending factor [0.0..1.0] for render interpolation
    self.accumulator / FIXED_DELTA_TIME
}
```

### 5.2 Deterministic Subsystem Tick Sequencing

Each 60 Hz tick executes subsystems in a strict, deterministic sequence:

```mermaid
sequenceDiagram
    autonumber
    participant App as Main Loop
    participant Input as Input Collector
    participant Net as Network Sync
    participant Phys as Physics & Player
    participant Ent as Entity Manager
    participant Combat as Combat Solver
    participant Liquid as Liquid Simulator
    participant Light as Light Propagator
    participant Render as Render Interpolator

    App->>Input: Poll hardware inputs & cursor
    App->>Net: Drain received network packets & apply remote state
    App->>Phys: Step Player kinematics, step-up & collision
    App->>Ent: Step NPC AI, projectile kinematics & drop items
    App->>Combat: Resolve projectile/melee hitbox overlaps & apply damage
    App->>Liquid: Step active cellular automata liquid transfers & reactions
    App->>Light: Recalculate lighting for dirty chunks (BFS flood-fill)
    App->>Render: Push simulation snapshot (positions, animations, lights)
    Note over Render: Render thread interpolates state at arbitrary monitor refresh rate
```

### 5.3 Decoupling & Render Interpolation

To eliminate visual jitter on high-refresh-rate displays (120 Hz, 144 Hz, 240 Hz), positions are interpolated between the previous tick and the current tick:

$$\mathbf{P}_{\text{render}} = (1 - \alpha) \cdot \mathbf{P}_{\text{previous}} + \alpha \cdot \mathbf{P}_{\text{current}}, \quad \text{where } \alpha = \frac{\Delta t_{\text{accum}}}{\Delta t_{\text{tick}}}$$

This guarantees that:
- Physics and combat remain strictly 60 Hz deterministic.
- Visuals render at the display's native refresh rate with buttery smoothness.
- Camera tracking is free of 60 Hz judder.

---

## 6. Core Subsystem Architectures

### 6.1 Physics & Collision Engine (`crates/physics`)

- **Separated Axis Collision**: Integrates velocity along the X-axis first, resolves tile collisions and wall contacts, then integrates along the Y-axis and resolves ground/ceiling contacts.
- **Step-Up Traversal**: Entities can climb 1-tile-high obstacles (16 pixels) automatically when moving forward on the ground without jumping.
- **Slope Geometry**:
  - `HalfBrick`: Top half of tile is empty; collision boundary at $y + 8.0$.
  - `SlopeDownRight`, `SlopeDownLeft`, `SlopeUpRight`, `SlopeUpLeft`: $45^\circ$ triangular collision surfaces calculated via linear slope equations:
    $$y_{\text{surface}}(x) = y_{\text{base}} + \left(1.0 - \frac{x - x_{\text{tile}}}{16.0}\right) \times 16.0$$
- **One-Way Platforms**:
  - Entities pass upwards freely through platforms.
  - Entities land on platforms only when falling ($\mathbf{v}_y \ge 0$) and their feet were at or above the platform in the previous tick.
  - Holding Down + Jump drops through platforms.

### 6.2 Cellular Automata Liquid Simulator (`crates/liquids`)

- **Conservation of Volume**: Tiles hold liquid in range $[0..255]$. Liquid is never destroyed or duplicated during standard flow.
- **Downward Flow Priority**: Downward transfer is resolved first. If the tile below is unobstructed and has room, liquid drains completely into it.
- **Horizontal Equalization**: If downward flow is blocked, liquid divides equally between left and right neighbors.
- **Liquid Reactions**:
  - $\text{Water} + \text{Lava} \rightarrow \text{Obsidian (Tile ID 56)}$
  - $\text{Honey} + \text{Water} \rightarrow \text{Honey Block (Tile ID 229)}$
  - $\text{Honey} + \text{Lava} \rightarrow \text{Crispy Honey Block (Tile ID 230)}$
  - $\text{Shimmer} + \text{Lava} \rightarrow \text{Aetherium Block (Tile ID 659)}$
- **Active Queue**: Only tiles containing changing liquids or neighbors of modified tiles are simulated, eliminating wasteful full-world scans.

### 6.3 Asynchronous Lighting Engine (`crates/lighting`)

- **BFS Flood-Fill Propagation**: Light propagates from emitting tiles (Torches, Lava, Glowing Mushrooms) across cardinal neighbors.
- **Attenuation Coefficients**:
  - Air / Transparent tile: $\approx 0.94\times$ per tile.
  - Solid tile / Wall: $\approx 0.82\times$ per tile.
  - Water: $\approx 0.90\times$ (with blue light retention).
- **RGB Color Blending**: Full 3-channel floating-point color light propagation ($R, G, B \in [0.0..1.0]$).
- **Lightmap Texture**: Light values are uploaded to a dynamic `Rgba8Unorm` texture and sampled in the shader via bilinear filtering, producing the iconic smooth vanilla lighting gradients.

### 6.4 Combat & Defense Resolution (`crates/combat`)

Mitigated damage follows standard vanilla formulas across game modes:

$$\text{Damage}_{\text{final}} = \max\left(1, \; \text{RawDamage} - \lfloor \text{Defense} \times \text{Factor}_{\text{mode}} \rfloor\right)$$

- **Classic Mode**: $\text{Factor} = 0.50$ (Defense reduces damage by 50%).
- **Expert Mode**: $\text{Factor} = 0.75$ (Defense reduces damage by 75%).
- **Master Mode**: $\text{Factor} = 1.00$ (Defense reduces damage by 100%).
- **Critical Strikes**: Deal exactly $2.0\times$ base damage.
- **Knockback Resistance**: Knockback vector is scaled by $(1.0 - \text{KB}_{\text{res}})$.

### 6.5 Crafting Engine (`crates/crafting`)

- Recipes define output item and stack, required ingredient items and quantities, and optional required tile station (e.g. Work Bench, Furnace, Iron Anvil).
- Environmental conditions: Proximity to Water, Lava, Honey, or Graveyard biome.
- Station queries scan a $7 \times 5$ tile box centered on the player character.

### 6.6 Networking Protocol (`crates/networking`)

- Vanilla Terraria TCP packet wire framing:
  - `[Length: u16]` (Little-Endian, includes length of header + payload).
  - `[PacketId: u8]` (Vanilla packet type index).
  - `[Payload: u8[Length - 3]]` (Packet payload).
- Full compatibility with vanilla Terraria client connections on port 7777.

---

## 7. Data-Driven Registries

All game objects are identified via strongly typed numeric newtypes matching vanilla Terraria internal indices:

```rust
// crates/core/src/ids.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct TileId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct WallId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct ItemId(pub i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct NpcId(pub i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct ProjectileId(pub i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct EntityId(pub u32);
```

### 7.1 Standard Registry Index Mapping

| Type | Identifier | Numeric ID | Description |
| :--- | :--- | :--- | :--- |
| **TileId** | `TileId::DIRT` | `0` | Vanilla Dirt Block |
| **TileId** | `TileId::STONE` | `1` | Vanilla Stone Block |
| **TileId** | `TileId::TORCH` | `4` | Light-emitting Torch |
| **TileId** | `TileId::TREE` | `5` | Natural Tree Trunk / Foliage |
| **TileId** | `TileId::PLATFORMS` | `19` | Top-solid Wood Platform |
| **TileId** | `TileId::CHEST` | `21` | Storage Container (2x2 tile entity) |
| **WallId** | `WallId::STONE` | `1` | Placed Stone Wall |
| **WallId** | `WallId::DIRT_UNSAFE` | `2` | Natural underground dirt wall |
| **ItemId** | `ItemId::IRON_PICKAXE` | `1` | Mining tool |
| **ItemId** | `ItemId::DIRT_BLOCK` | `2` | Placeable dirt item |
| **ItemId** | `ItemId::TORCH` | `8` | Placeable torch item |
| **ItemId** | `ItemId::COPPER_PICKAXE` | `3507` | Starter pickaxe tool |
| **NpcId** | `NpcId::GREEN_SLIME` | `1` | Surface basic slime |
| **NpcId** | `NpcId::GUIDE` | `22` | First town NPC |
| **NpcId** | `NpcId::EYE_OF_CTHULHU`| `4` | First pre-hardmode boss |

---

## 8. Verification & File Artifacts

The architecture specification is fully realized and backed by implemented crate skeletons across the workspace:

- Root workspace: [`Cargo.toml`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/Cargo.toml)
- Core types & coordinates: [`crates/core/src/lib.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/core/src/lib.rs)
- Coordinate conversions: [`crates/core/src/coords.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/core/src/coords.rs)
- World & packed 16B tiles: [`crates/world/src/tile.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/world/src/tile.rs)
- 32x32 Chunks: [`crates/world/src/chunk.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/world/src/chunk.rs)
- World map grid: [`crates/world/src/world_map.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/world/src/world_map.rs)
- Save/load & .wld formats: [`crates/world_format/src/lib.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/world_format/src/lib.rs)
- Lighting flood fill: [`crates/lighting/src/propagator.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/lighting/src/propagator.rs)
- Liquid cellular automata: [`crates/liquids/src/simulator.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/liquids/src/simulator.rs)
- Kinematics & collision: [`crates/physics/src/collision.rs`](file:///C:/Users/ستودyo%20طيبة/Desktop/Terraria-Rust/crates/physics/src/collision.rs)
- Player state & controller: [`crates/player/src/controller.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/player/src/controller.rs)
- Entity manager: [`crates/entities/src/manager.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/entities/src/manager.rs)
- Combat & defense solver: [`crates/combat/src/damage.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/combat/src/damage.rs)
- Crafting system: [`crates/crafting/src/registry.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/crafting/src/registry.rs)
- Packet framing: [`crates/networking/src/packet.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/networking/src/packet.rs)
- Audio system: [`crates/audio/src/sound.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/audio/src/sound.rs)
- Asset loader: [`crates/asset_loader/src/xnb.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/asset_loader/src/xnb.rs)
- wgpu 2D Renderer & Camera: [`crates/renderer/src/camera.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/renderer/src/camera.rs)
- Render interpolation: [`crates/renderer/src/interpolation.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/renderer/src/interpolation.rs)
- App entry & fixed 60Hz loop: [`apps/terraria_rust/src/main.rs`](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/apps/terraria_rust/src/main.rs)
