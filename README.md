# Terraria-Rust (Project Horizon-T)

[![CI](https://github.com/terraria-rust/terraria-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/terraria-rust/terraria-rust/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An independent, native Rust reimplementation of Terraria, inspired by the **Horizon** project (which independently reimplements Minecraft in Rust while preserving compatibility).

> **Disclaimer**: This is an independent open-source clean-room project and is not affiliated with, endorsed by, or sponsored by Re-Logic. Terraria is a registered trademark of Re-Logic. No copyrighted game assets, decompiled code, or proprietary binaries are distributed with this project.

---

## 🎯 Objectives

- **Native Rust Performance**: Zero C#/.NET runtime overhead; native multi-threaded CPU simulation and modern GPU rendering via `wgpu`.
- **High Compatibility**: Read and render authentic Terraria `.wld` world files directly from a legitimate local installation.
- **Local Asset Loading**: Safely load and decode local XNB assets (textures, fonts, audio) with fallback to procedural placeholders.
- **Faithful Gameplay**: Accurate 60 Hz physics, collision, player locomotion, mining, crafting, inventory, and enemy simulation.
- **Modular Architecture**: Clean multi-crate Cargo workspace designed for maintainability and native Rust modding.

---

## 🏗️ Workspace Structure

```text
Terraria-Rust/
├── crates/
│   ├── core/           # Math, coordinates, tick timing, base IDs
│   ├── world_format/   # Read-only parser for Terraria .wld files (1.4.x)
│   ├── world/          # Chunk storage, spatial queries, tile modification
│   ├── renderer/       # GPU tile/sprite rendering pipeline (wgpu)
│   ├── asset_loader/   # Local XNB texture/audio parser & asset cache
│   ├── physics/        # Tile collisions, slopes, platforms, AABB separation
│   ├── player/         # Locomotion, gravity, jump, health, input handling
│   ├── items/          # Item registry, 50-slot inventory, hotbar, stacking
│   ├── crafting/       # Proximity recipe evaluation and station conditions
│   ├── entities/       # NPC & enemy state machines, pathfinding, spawning
│   ├── combat/         # Damage calculation, knockback, projectiles, i-frames
│   ├── lighting/       # Cellular automaton RGB light propagation
│   ├── liquids/        # Cellular liquid simulation (water, lava, honey)
│   ├── audio/          # Cross-platform sound and music playback
│   └── networking/     # Deterministic packet sync and client/server protocol
├── apps/
│   └── terraria_rust/  # Main native desktop application executable
├── docs/               # Architecture, reference analysis, progress, and agent logs
└── tests/              # Unit, integration, and world format compatibility fixtures
```

---

## 🚀 Building & Running

### Prerequisites
- Rust stable toolchain (1.80+ or latest stable)
- Vulkan, Metal, or DirectX 12 compatible GPU

### Commands
```bash
# Check formatting
cargo fmt --all -- --check

# Run linter
cargo clippy --workspace --all-targets -- -D warnings

# Run all test suites
cargo test --workspace

# Run application
cargo run -p terraria_rust --release
```

---

## 🧭 Compatibility Status

See [`docs/compatibility-matrix.md`](docs/compatibility-matrix.md) for detailed subsystem compatibility progress.
