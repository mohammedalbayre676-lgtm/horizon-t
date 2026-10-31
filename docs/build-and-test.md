# Build, Testing, and Integration Governance

## 1. Executive Summary & Quality Mandate

**Project Terraria-Rust / Horizon-T** is a high-performance, memory-safe, clean-room implementation of the Terraria 1.4+ server and game engine runtime in Rust. 

To maintain parity with vanilla Terraria while achieving predictable sub-millisecond 60 Hz tick times, zero undefined behavior, and absolute protocol/world file compatibility, this repository enforces a rigorous build, testing, and continuous integration governance model.

Every commit and pull request must satisfy:
1. Zero compiler errors and zero compiler warnings.
2. Canonical code formatting enforced by `cargo fmt --all -- --check`.
3. Strict static analysis through `cargo clippy --workspace --all-targets -- -D warnings`.
4. 100% pass rate across unit, integration, and compatibility regression fixture test suites.
5. Deterministic simulation execution across Windows (`x86_64-pc-windows-msvc`) and Linux (`x86_64-unknown-linux-gnu`).

---

## 2. Workspace Toolchain & Build Standards

### 2.1 Compiler and Rust Edition
- **Rust Toolchain:** Stable (MSRV: Rust 1.80.0 or higher).
- **Rust Edition:** 2021 (with forward compatibility for 2024 edition).
- **Target Triples:**
  - `x86_64-pc-windows-msvc` (Tier 1 Primary Host / Target)
  - `x86_64-unknown-linux-gnu` (Tier 1 Production Server Target)
  - `aarch64-unknown-linux-gnu` (ARM64 Server Target)

### 2.2 Workspace Architecture
The repository is arranged as a multi-crate Cargo workspace matching `Cargo.toml`:
- `terraria_core` (`crates/core`): Core math (`Vec2`, `Rect`, `AABB`), coordinate types, bitflags, global constants.
- `terraria_world` (`crates/world`): Tile chunk storage, chunk streaming, spatial queries.
- `terraria_world_format` (`crates/world_format`): `.wld` 1.4 binary deserialization/serialization, RLE compression, header verification.
- `terraria_physics` (`crates/physics`): Collision detection (AABB, half-tiles, 4 slope variants, stairs), movement vectors, step-up logic.
- `terraria_liquids` (`crates/liquids`): Cellular automata liquid simulation, water/lava/honey settling, fluid flow rates.
- `terraria_lighting` (`crates/lighting`): Multicolor cellular lighting decay algorithm.
- `terraria_items` (`crates/items`): Item definitions, modifiers, inventory slots, prefix calculations.
- `terraria_player` (`crates/player`): Player state, movement physics controller, buffs, accessory evaluation.
- `terraria_entities` (`crates/entities`): NPC AI, projectiles, tile entities.
- `terraria_combat` (`crates/combat`): Damage calculation, knockback vectors, defense/armor formulas, invulnerability frames.
- `terraria_crafting` (`crates/crafting`): Recipe registry, crafting station proximity validation.
- `terraria_networking` (`crates/networking`): NetMessage packet codec (140+ Terraria packets), client/server framing, socket runtime.
- `terraria_audio` (`crates/audio`): Sound effect triggers, ambient soundscapes, soundtrack playback.
- `terraria_asset_loader` (`crates/asset_loader`): Texture parsing, sprite sheets, XNB asset extraction.
- `terraria_renderer` (`crates/renderer`): Batch 2D sprite rendering, tile mesh assembly, parallax background.
- `terraria_rust` (`apps/terraria_rust`): Executable entry point, game loop, windowing integration.
- `tests/fixtures`: Gold-standard fixture assets for world formats, physics regression cases, and packets.
- `tests/common`: Shared test harness utilities (`WorldFixtureLoader`, `PhysicsHarness`), assertion macros, and test runner fixtures.

### 2.3 Cargo Build Profiles
Standardized cargo profiles optimize test compile times while retaining runtime performance in CI and local benchmarking:

```toml
# Dev profile: optimized for fast incremental compilation
[profile.dev]
opt-level = 0
debug = true
split-debuginfo = "unpacked"

# Test profile inherits from dev with optimization for simulation loops
[profile.test]
opt-level = 1

# Bench profile: maximum optimization with symbol visibility
[profile.bench]
opt-level = 3
lto = "thin"
codegen-units = 1

# Production Release profile
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```

---

## 3. Formatting, Linting, and Code Hygiene

### 3.1 Workspace Formatting Standards
Formatting is strictly enforced. Developers and CI use the standard `rustfmt` toolchain with workspace-level configuration.

Verify formatting locally before pushing:
```powershell
cargo fmt --all -- --check
```

Format all workspace crates automatically:
```powershell
cargo fmt --all
```

Configuration guidelines (`rustfmt.toml`):
- Line width: 100 characters max.
- Indentation: 4 spaces (no tabs).
- Reorder imports alphabetically (`reorder_imports = true`).
- Newline style: Unix (`\n`) across all operating systems.

### 3.2 Clippy Linting Standards
Clippy acts as the first line of defense against logic bugs, memory leaks, suboptimal allocations, and API misuse.

The mandatory lint command executed on every workspace target is:
```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

#### Denied Lint Categories
- `-D warnings` (treat all warnings as fatal errors).
- `clippy::correctness` (critical bugs, invalid math, UB risks).
- `clippy::suspicious` (suspicious operations, likely bugs).
- `clippy::perf` (unnecessary allocations, inefficient clone chains).
- `clippy::undocumented_unsafe_blocks` (every `unsafe` block must include a `// SAFETY:` rationale).

#### Selective Pedantic Lints
- Enforced: `clippy::explicit_iter_loop`, `clippy::redundant_closure_for_method_calls`, `clippy::match_same_arms`, `clippy::semicolon_if_nothing_returned`.
- Production Code Policy: `unwrap()` and `expect()` are forbidden in non-test paths of core networking and world loading; idiomatic error handling via `Result<T, TerrariaError>` is required.

### 3.3 Documentation Hygiene
Public APIs must have doc comments (`///`). Code examples in documentation must compile and pass tests:
```powershell
cargo test --doc --workspace
cargo doc --workspace --no-deps --document-private-items
```

### 3.4 Pre-Commit Git Hook
Developers can enable automatic verification prior to committing:
Create `.git/hooks/pre-commit`:
```bash
#!/usr/bin/env bash
set -e

echo "=== [Pre-commit] Checking formatting ==="
cargo fmt --all -- --check

echo "=== [Pre-commit] Running Clippy ==="
cargo clippy --workspace --all-targets -- -D warnings

echo "=== [Pre-commit] Running Unit Tests ==="
cargo test --workspace --lib
```

---

## 4. Test Taxonomy & Strategy

Testing is structured into five distinct verification tiers:

```
+-------------------------------------------------------------+
| TIER 5: Micro & Macro Benchmarks (Criterion, Throughput)    |
+-------------------------------------------------------------+
| TIER 4: Property-Based & Fuzzing (proptest, cargo-fuzz)     |
+-------------------------------------------------------------+
| TIER 3: Compatibility Fixture Tests (.wld, Physics Goldens) |
+-------------------------------------------------------------+
| TIER 2: Integration Tests (Multi-crate, E2E Server Tick)   |
+-------------------------------------------------------------+
| TIER 1: Unit Tests (Lib & Bin Isolated Logic)              |
+-------------------------------------------------------------+
```

### 4.1 Tier 1: Unit Tests (`cargo test --lib --bins`)
- **Scope:** Individual functions, structs, math primitives, and packet framing.
- **Characteristics:** Zero filesystem access, deterministic, in-memory execution, sub-second total runtime.
- **Examples:**
  - Coordinate system conversions (`WorldTilePos` <-> `ScreenPos` <-> `ChunkIndex`).
  - Tile bitmask manipulation (active, wall, liquid type, slope shape).
  - Packet header serialization / variable-byte length parsing.

### 4.2 Tier 2: Integration Tests (`cargo test --test integration_*`)
- **Scope:** Cross-crate workflows and subsystem boundary verification.
- **Characteristics:** Runs server tick pipelines, chunk generation pipelines, packet handling dispatchers.
- **Key Test Scenarios:**
  - Client join handshake sequence: `ConnectRequest` -> `WorldData` -> `PlayerInfo` -> `SpawnPlayer`.
  - Chunk streaming around an entity moving across section boundaries.
  - Tick dispatch: Ensuring 60 updates per second clock accuracy and ECS update order.

### 4.3 Tier 3: Compatibility Fixture Tests (`cargo test --test world_fixtures`, `cargo test --test physics_fixtures`)
Parity with vanilla Terraria 1.4 requires byte-exact or semantically identical handling of external data:
- **World Parsing Fixture Suite:**
  - Reads vanilla `.wld` files spanning different world sizes (Small: 4200x1200, Medium: 6400x1800, Large: 8400x2400).
  - Validates RLE run-length decompression algorithms against known tile patterns.
  - Validates header flag parsing (world ID, GUID, name, spawn coordinates, world difficulty, game mode, defeated bosses).
  - Round-trip validation: `deserialize(bytes) -> serialize(struct) -> deserialize(bytes) == original`.
- **Physics Fixture Suite:**
  - Tests collision response against the 5 primary tile geometries:
    1. Full Solid Tile (`Slope::None`).
    2. Half-Block Tile (`Tile::HalfBlock`).
    3. Left-to-Right Down Slope (`Slope::SlopeDownRight`).
    4. Right-to-Left Down Slope (`Slope::SlopeDownLeft`).
    5. Up Slopes (`Slope::SlopeUpRight`, `Slope::SlopeUpLeft`).
    6. Stepping / Stairs: Stepping up 0.5-tile height differentials without velocity loss.
  - Fluid dynamics: Liquid settling rates, Honey/Water/Lava velocity damping factors.

### 4.4 Tier 4: Property-Based Testing & Fuzzing
- **`proptest` Suites:**
  - Arbitrary tile run generation -> serialize RLE -> deserialize -> verify equality.
  - Arbitrary packet payload -> verify safe error handling on truncated or corrupt input (no panics, no out-of-bounds reads).
- **`cargo-fuzz` (LLVM libFuzzer):**
  - Targets: Packet deserializer entry points and `.wld` section parser.

### 4.5 Tier 5: Benchmarks (`cargo bench`)
Benchmarks measure hot-path regressions using `criterion`:
- Tile lookup latency in dense vs sparse chunk grids.
- Collision spatial hash / AABB sweep query time per frame.
- Liquid step simulation for 10,000 active liquid units.
- World load time: Budget < 1.5s for Large (8400x2400) maps.

---

## 5. Test Fixture Directory Layout & Runner Helpers

### 5.1 Fixture Directory Architecture
The fixtures reside in `tests/fixtures/`:

```
tests/fixtures/
├── worlds/
│   ├── README.md                          # Fixture documentation & source provenance
│   ├── minimal_v1449.wld                  # Minimal valid 1.4.4.9 world for fast sanity checks
│   ├── corrupted_header_magic.wld         # Intentionally malformed magic number
│   ├── truncated_tile_section.wld         # Stream ending prematurely during RLE stream
│   ├── world_header_schema.json           # JSON golden schema of expected header fields
│   └── tile_rle_patterns.bin              # Synthetic RLE test stream with maximum run-lengths
├── physics/
│   ├── README.md                          # Physics test specification & reference frames
│   ├── flat_ground_friction.json          # Movement deceleration and terminal velocity test
│   ├── slope_step_stairs.json             # Slope navigation & stair step-up tests
│   ├── aabb_tile_penetration.json         # High-velocity tunneling prevention scenarios
│   └── fluid_viscosity_drag.json          # Honey vs water vs lava deceleration profiles
└── packets/
    ├── README.md                          # Packet captures & message definitions
    ├── 01_connect_request.bin             # Client Hello packet payload
    ├── 07_world_data_header.bin           # World info broadcast payload
    └── malformed_fuzz_seed.bin            # Malformed payloads for fuzz regression
```

### 5.2 Test Runner Harnesses (`tests/common/`)

Shared test harnesses isolate boilerplate and provide deterministic execution:

1. **`tests/common/world_harness.rs` (`WorldFixtureLoader`)**:
   - Locates fixture files relative to `CARGO_MANIFEST_DIR`.
   - Loads binary fixtures and handles decompression.
   - Provides snapshot assertion helpers (`assert_header_matches!`, `assert_tile_slice_eq!`).

2. **`tests/common/physics_harness.rs` (`PhysicsHarness`)**:
   - Instantiates a deterministic 60 Hz physics world.
   - Places test entities with specified bounding boxes (`AABB`), positions, and initial velocities.
   - Ticks the simulation step-by-step for $N$ frames (`harness.step(frames)`).
   - Records entity trajectory histories and verifies against JSON golden files with configurable tolerances ($\epsilon = 10^{-4}$).

3. **`tests/common/mod.rs`**:
   - Re-exports common testing assertions, fixture paths, and mock world factories.

---

## 6. Continuous Integration (CI) Workflow Governance

### 6.1 GitHub Actions Workflow Structure
The CI workflow defined in `.github/workflows/ci.yml` runs on every pull request and push to `main` / `master`.

Key design pillars:
- **Matrix execution:** Ubuntu (`ubuntu-latest`) and Windows (`windows-latest`).
- **Parallel gating stages:**
  1. **Formatting & Lint Job (`lint`):** Validates `cargo fmt` and `cargo clippy`. Fails fast if style or lint checks fail.
  2. **Test Job (`test`):** Compiles all targets and runs the entire test suite on both OS environments.
  3. **Documentation Job (`doc`):** Ensures docs build without broken links or invalid code snippets.
  4. **Benchmark Verification (`bench-check`):** Verifies that criterion benchmarks compile without warnings (`cargo bench --no-run`).
- **Intelligent Caching:** Uses `actions-rust-lang/setup-rust-toolchain@v1` or `Swatinem/rust-cache@v2` for Cargo registry and build target caching, reducing CI turnaround time to < 3 minutes.

### 6.2 Standard Verification Commands Matrix

| Task | Command | CI Step |
|---|---|---|
| **Formatting** | `cargo fmt --all -- --check` | `lint` |
| **Linting** | `cargo clippy --workspace --all-targets -- -D warnings` | `lint` |
| **Workspace Build** | `cargo build --workspace --all-targets` | `test` |
| **Unit & Integration Tests** | `cargo test --workspace --all-targets` | `test` |
| **Doc Tests** | `cargo test --doc --workspace` | `doc` |
| **Documentation Build** | `cargo doc --workspace --no-deps` | `doc` |
| **Benchmark Compilation** | `cargo bench --workspace --no-run` | `bench-check` |

---

## 7. Developer Onboarding Quickstart

To run the full suite locally before raising a Pull Request:

```powershell
# 1. Format check
cargo fmt --all -- --check

# 2. Strict linting check
cargo clippy --workspace --all-targets -- -D warnings

# 3. Complete test suite run
cargo test --workspace --all-targets

# 4. Optional: Run fixture tests specifically
cargo test --test world_fixtures
cargo test --test physics_fixtures
```
