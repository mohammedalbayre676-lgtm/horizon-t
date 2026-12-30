# Horizon-T

[![CI](https://github.com/mohammedalbayre676-lgtm/horizon-t/actions/workflows/ci.yml/badge.svg)](https://github.com/mohammedalbayre676-lgtm/horizon-t/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Horizon-T** is a 100% pure-Rust, MIT-licensed, clean-room 2D sandbox engine and binary format/protocol tooling workspace targeting **Terraria 1.4.5.0 (`curRelease 315`)** compatibility.

> **Clean-Room & Legal Notice:** Horizon-T is an independent open-source project and is not affiliated with, endorsed by, or sponsored by Re-Logic. Terraria is a registered trademark of Re-Logic. **Zero copyrighted game assets, `.xnb` textures, `.xwb` audio, localized prose, or decompiled code are bundled or redistributed.** Packaged builds run 100% standalone with original procedural pixel art and synthesized audio; optional read-only local asset loading (`--reference-assets`) reads only from a user's own local installation.

---

## Standalone Preview (100% Original Procedural Assets)

| Standalone Title Menu | Standalone Generated World (Smooth 4-Corner RGB Lighting) |
|---|---|
| ![Horizon-T Title Menu](docs/images/standalone_menu.png) | ![Horizon-T Standalone World](docs/images/standalone_world.png) |

---

## Key Capabilities & Reusable Rust Crates

Horizon-T is structured as a **17-crate Cargo workspace** verified with **1,109 passing tests (`0` failed, `0` ignored)** across 26 suites and strict zero-warning `clippy`/`rustdoc`/`rustfmt` CI gates:

- **Binary Format & Protocol Tooling (Clean-Room Pure Rust)**
  - `terraria_world_format`: Binary `.wld` (v279–v315) world parser/writer with header, section preservation, tile/wall/coating RLE, chests, signs, tile entities, and atomic `.wld.bak` + write-ahead `.htckpt` safe-save recovery.
  - `terraria_asset_loader`: Pure-Rust XNA `.xnb` LZX texture & audio decoder with lazy viewport caching and zero-probe standalone fallback atlas generation.
  - `terraria_audio`: Clean-room XACT `Wave Bank.xwb` (`WBND` v46, PCM8/PCM16/MS-ADPCM across all 104 music tracks) streaming reader + standalone synthesized SFX/music `waveOut` mixer.
  - `terraria_player`: FIPS-197 AES-128-CBC `.plr` binary codec, 58-slot inventory, 4 personal banks, 3 equipment loadouts, 16 wing tiers, dashes, 64 mounts, and 388 active buff classifications.
  - `terraria_net`: Coexisting trusted Rust-to-Rust co-op protocol (`Horizon-T/terrain-17`) and **155 / 155 active typed Terraria 1.4.5.0 (`curRelease 315`) binary `MessageID` codecs** (`162/162` exhaustive ID coverage, raw RFC 1951 Deflate `TileSection(10)`, all 11 v315 `TileEntity` types, `NetModules(82)`), verified live over loopback TCP against `TerrariaServer.exe` v1.4.5.0 (`720,000` tiles, `1,200+` live frames, `0` decode errors).
- **Gameplay, WorldGen & `wgpu` Rendering**
  - Canonical Terraria 1.4.5.0 numeric catalogs (`6,144` items, `3,660` explicit `Item.SetDefaults`/`DefaultTo*` profiles, `753` tiles × `26` `Main.tile*` flags, `357` `TileObjectData` multi-tile footprints, `367` walls, `2,835` recipes with crafting stations & `TILE_COUNTS_AS`, `25` Town NPC shops, `338` NPCs / `1,090` drop rules, `761` NPCs across `125` AI styles & `697` sprite frame counts, `1,106` projectiles across `194` AI styles & `1,107` sprite frame counts, `97` prefixes, `13` Secret Seeds, `115` achievements).
  - Full progression from fresh start through Hardmode, all 11 invasion/moon/special events, wiring logic gates & sensors, weather/wind/7-source luck, Extractinator, Pots + Coin Portals, Herbs, Proximity Arena Station Auras, Bed 5x sleep, Floating Islands, Enchanted Sword Shrines, Dungeon Biome Chests, Shadow Chests, and Gem Trees.
  - Modern `wgpu` 2D batch renderer with smooth 4-corner RGB Color Lighting, 12-mode WGSL biome/event shaders, multi-tile UV slicing, animated NPC/projectile spritesheets + physics gore, layered player/wings/mounts/dyes/weapon animations, mining crack overlays, floating rarity-colored pickup text, full-stat tooltips, and Boss Health Bar / Invasion Banner HUDs.

---

## Workspace Structure

```text
horizon-t/
├── apps/
│   └── terraria_rust/     # Main desktop executable, game loop, menus, CLI & E2E suites
├── crates/
│   ├── core/              # Math, coordinates, tick timing, canonical IDs, UI state
│   ├── world_format/      # .wld (v279-v315) binary parser/writer & atomic safe-save
│   ├── world/             # Chunks, WorldGen, 13 secret seeds, wiring, 753-tile flags, sandbox mechanics
│   ├── items/             # 6,144-item catalog, 3,660 use profiles, shops, prefixes, inventory
│   ├── crafting/          # 2,835 recipes, crafting station inheritance, Shimmer transmutation
│   ├── entities/          # 761 NPCs, 1,106 projectiles, 125/194 AI styles, ammo, gore, events
│   ├── combat/            # Crit-after-defense, armor penetration, variance & knockback
│   ├── physics/           # AABB collision, slopes, platforms, bouncy blocks
│   ├── player/            # Locomotion, wings, mounts, 388 buffs, AES-128-CBC .plr codec
│   ├── lighting/          # RGB cellular LightMap, 24 torches, dynamic projectile lighting
│   ├── liquids/           # 4-liquid cellular automata (Water/Lava/Honey/Shimmer) & tile melting
│   ├── asset_loader/      # XNA .xnb LZX decoder, lazy cache & standalone procedural atlas
│   ├── audio/             # Pure-Rust XACT .xwb ADPCM decoder & standalone PCM mixer
│   ├── renderer/          # wgpu 2D renderer, smooth 4-corner RGB lighting, WGSL shaders, HUD/UI
│   ├── net/               # Horizon-T/terrain-17 TCP + 155/155 typed Terraria 1.4.5.0 protocol
│   └── networking/        # Shared networking primitives
├── docs/                  # Parity report, compatibility matrix, milestones & architecture docs
├── packaging/             # Release packaging README
└── scripts/               # Deterministic Windows x86-64 release packaging script
```

---

## Building & Testing

### Prerequisites
- Rust stable toolchain (`1.80+`)
- Vulkan, DirectX 12, or Metal compatible GPU

### Commands
```powershell
# Format & strict lint check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run the full workspace test suite (1,109 tests)
cargo test --workspace --all-targets

# Build & run standalone release binary (zero retail dependencies)
cargo run -p terraria_rust --release

# Optional: load your own local read-only retail assets
cargo run -p terraria_rust --release -- --reference-assets

# Optional: build deterministic Windows x86-64 release ZIP
.\scripts\package_windows_release.ps1 -OutputZip "$PWD\horizon-t-v1.4.5.0-windows-x86_64.zip"
```

---

## Documentation & Verification

- [Terraria 1.4.5.0 Parity Report](docs/TERRARIA_PARITY_REPORT.md) — Complete subsystem audit, verified metrics, and honest clean-room boundaries
- [Compatibility Matrix](docs/compatibility-matrix.md) — Per-subsystem format and behavioral status
- [Milestones](docs/progress/MILESTONES.md) & [Status](docs/progress/STATUS.md) — Development history and verification checkpoints
- [License (MIT)](LICENSE) & [Third-Party Notices](THIRD_PARTY_NOTICES.md)
