# CODEX.md — Terraria-Rust (Project Horizon-T) Master Technical Reference & Source Map

Current runtime mapping and verification are recorded in
`docs/progress/CODEBASE_MAP_2026-11-03.md` and
`docs/progress/MILESTONE10_PARITY_2026-11-04.md`. File sizes and older milestone
descriptions below are historical inventory notes, not full retail-parity certification.
The local reference world is format v315. Preserve existing Rust-owned saves during verification.

## 1. Mandatory Onboarding & Codebase Mapping Protocol (DO THIS FIRST)

Before writing, editing, or refactoring **any** code in this repository, you **MUST** complete this 5-step codebase mapping and verification phase:

1. **Read Documentation & Architecture Map:**
   - Read this entire `CODEX.md` file, `docs/progress/MILESTONES.md`, `docs/architecture.md`, `docs/rendering-design.md`, and `docs/reference-analysis.md`.
2. **Map the 16 Workspace Crates & Entry Points:**
   - Inspect `Cargo.toml` at the workspace root and trace how `apps/terraria_rust/src/main.rs` connects the 15 library crates (`core`, `asset_loader`, `world_format`, `world`, `lighting`, `liquids`, `physics`, `player`, `items`, `crafting`, `entities`, `combat`, `renderer`, `audio`, `networking`).
   - Read the core module boundaries in `crates/renderer/src/world_renderer.rs`, `crates/world/src/{tile.rs, tile_framing.rs, interaction.rs, housing.rs, biome.rs}`, `crates/physics/src/collision.rs`, `crates/player/src/{player_state.rs, controller.rs}`, `crates/entities/src/{npc.rs, projectile.rs, manager.rs}`, and `crates/items/src/{registry.rs, inventory.rs, shop.rs}`.
3. **Verify Baseline Build & Test Suite (135 Tests):**
   - Run `cargo test --workspace` (or `.\cargo_env.ps1 test --workspace`) and confirm all 135 existing tests pass before touching any file.
4. **Capture & Inspect a Baseline Gameplay Screenshot:**
   - Run `.\target\release\terraria_rust.exe --screenshot baseline_check.png` and inspect the output image so you understand how the renderer currently draws the sky, trees, tiles, player layers, and HUD.
5. **Produce an Internal Codebase Map & Execution Plan:**
   - Summarize how your planned changes or new features fit into the existing structs, enums, IDs (`crates/core/src/ids.rs`), and `.xnb` asset tables (`crates/asset_loader/src/manager.rs`) without breaking any existing system.

---

## 2. Project Identity, Core Goal & The "Project Horizon" Philosophy

**Terraria-Rust (Project Horizon-T)** is a 100% standalone, clean-room **Rust** reimplementation of **Terraria v1.4.5.0** (`.wld` format version 279+, build 1481).

### How Project Horizon-T Parallels "Project Horizon" (Minecraft in Rust)
Yes — the project's exact philosophical and architectural model is **Project Horizon** (the high-performance Rust reimplementation of Minecraft), applied to **Terraria**:

| Principle | Project Horizon (Minecraft) | Project Horizon-T (Terraria-Rust) |
| :--- | :--- | :--- |
| **Runtime Replacement** | Replaces heavy JVM/Java runtime with native Rust | Replaces C# / .NET / XNA / FNA runtime with native Rust (`wgpu` + `winit` + `cpal` + `rayon`) |
| **Zero Proprietary Redistribution** | Uses official client assets / data definitions | Directly loads unmodified `.xnb` (LZX textures/fonts) and `.xwb` (XACT audio) from the user's retail Terraria install at runtime |
| **Binary Save Compatibility** | Reads/writes vanilla Anvil/Region world saves | Reads/writes vanilla Terraria `.wld` (v279+) RLE-compressed world files safely via `HorizonWorld_rust.wld` |
| **Tick-Accurate Simulation** | Replicates exact 20 TPS redstone/entity/fluid rules | Replicates exact 60 TPS physics, AABB step-up/slope collision, tile framing, cellular-automata liquids, combat formulas, and AI state machines |
| **High Concurrency & Speed** | Multithreaded chunk/entity/network processing | Zero GC pauses, single-pass batched GPU rendering, `rayon`-ready chunk/lighting/liquid simulation, and foundation for high-capacity multiplayer (`crates/networking`) |

---

## 2. Complete Milestone Roadmap (Completed vs. Remaining Work)

### 2.1 Completed & Verified Milestones (Milestones 0 – 9)

- [x] **Milestone 0: Environment, Clean-Room Reference Analysis & 16-Crate Workspace**
  - Verified original Terraria v1.4.5.0 install and `.wld` v279+ binary structure.
  - Established the 16-crate modular Rust workspace (`core`, `world_format`, `world`, `asset_loader`, `renderer`, `physics`, `lighting`, `liquids`, `player`, `items`, `crafting`, `entities`, `combat`, `audio`, `networking`, and `apps/terraria_rust`).
- [x] **Milestone 1: `.wld` Binary World Parser & `.xnb` LZX Asset Decoder**
  - Implemented full `.wld` v279+ header, RLE tile unpacking, chest/sign/NPC parsing (`crates/world_format`).
  - Implemented native `.xnb` v5 LZX decompression and RGBA8 texture decoding (`crates/asset_loader`).
- [x] **Milestone 2: `wgpu` 2D Batch Renderer, Camera, Parallax Sky & Player Physics**
  - Built GPU texture atlas (`4096×4096` with 2px gutter), orthographic camera, parallax sky/clouds, and tile/wall rendering (`crates/renderer`).
  - Implemented 60 TPS player gravity, run acceleration/friction, jumping, 1-tile auto-step-up, and sloped/half-brick collision (`crates/physics`, `crates/player`).
- [x] **Milestone 3: Interactive Sandbox (Mining, Placement, Inventory, Crafting, Lighting & Safe Save)**
  - Mouse tile targeting, pickaxe/axe/hammer power, block hardness, full tree felling (Forest, Sakura, Willow), and multi-tile furniture breaking (`crates/world/src/interaction.rs`).
  - 50-slot inventory, 10-slot hotbar, dropped items with pickup magnetism, and station-aware crafting (`crates/items`, `crates/crafting`).
  - RGB cellular-automata lighting (`crates/lighting`) and atomic safe-save to `HorizonWorld_rust.wld` (`crates/world_format/src/safe_save.rs`).
- [x] **Milestone 4: Surface Enemies, Melee Combat, Knockback, I-Frames & Audio**
  - Green Slimes, Blue Slimes, and Fighter AI Zombies with day/night spawning (`crates/entities/src/npc.rs`).
  - Authentic Terraria damage variance (`±15%`), defense reduction, critical hits (`2x`), knockback resistance, and invincibility frames (`crates/combat`).
  - `.xwb` WaveBank audio extraction and `cpal` sound playback (`crates/audio`).
- [x] **Milestone 5: Liquid Cellular Automata, Flying Enemies & Ranged Projectiles**
  - Water, Lava, Honey, and Shimmer flow/settling + Obsidian (`56`), Crispy Honey (`229`), and Aetherium (`659`) block reactions (`crates/liquids`).
  - Demon Eye flying AI and ranged weapons/projectiles (Bows, Wooden/Flaming/Unholy/Jester's Arrows, Shurikens, Throwing Knives, Grenades, Bombs, Dynamite).
- [x] **Milestone 6: Eye of Cthulhu Boss, Armor, Accessories & Chest Storage**
  - Multi-phase *Eye of Cthulhu* (`NPC_4`, 2800 HP, Phase 1 hovering + Servants of Cthulhu, Phase 2 chain-dashes below 50% HP, Boss health bar, Suspicious Looking Eye summon).
  - 3 Armor slots + 5 Accessory slots (*Cloud in a Bottle*, *Hermes Boots*, *Band of Regeneration*, *Lucky Horseshoe*, *Obsidian Skull*) and interactive 40-slot world Chest UI.
- [x] **Milestone 7: Underground Exploration, Grappling Hooks & Cavern Enemies**
  - Grappling Hook physics & `Chain.xnb` rendering (Standard, Gem Hooks, Ivy Whip, Dual Hook).
  - Underground/Cavern enemies: Skeletons, Cave Bats, Red/Yellow/Black/Mother Slimes, and multi-segment burrowing **Giant Worms** (unified HP across Head, Body, and Tail segments).
  - Heart Crystals (`+20 Max HP` up to 400), Pot smashing (`Tile 28`), Cobweb slowing (`Tile 51`), and Quick Heal/Buff hotkeys (`H`/`B`).
- [x] **Milestone 8: Town NPCs, Room Housing Validation, Shops, Happiness & Biomes**
  - Flood-fill housing validator (30–749 tiles, walls, door/platform, light source, table, chair) and persistent NPC room assignment (`crates/world/src/housing.rs`).
  - Town NPCs: *Guide*, *Merchant*, *Nurse*, *Demolitionist*, *Arms Dealer*, *Goblin Tinkerer*, *Wizard*, and *Clothier*/*Old Man*.
  - Shop buying/selling, auto-condensing coin slots, Nurse healing service, 1.4.5 biome/neighbor Happiness price modifiers (`0.75x..1.50x`), and Biome detection (`crates/world/src/biome.rs`).
- [x] **Milestone 9: Magic, Mana Architecture, Armor Set Bonuses, Skeletron & Dungeon Progression**
  - Complete Mana system (`20..200` Mana, Fallen Stars, Mana Crystals, exact Terraria mana regeneration formula, Mana Potions, and *Mana Sickness* debuff).
  - Magic weapons: Amethyst..Diamond Gem Staves, *Water Bolt* (5-bounce ricochet), *Demon Scythe*, *Vilethorn* (7-segment piercing chain), *Magic Missile*, *Flamelash*, and *Space Gun* (0 mana with Meteor Armor set bonus).
  - Armor Set Bonuses (Wood, Iron, Gold, Shadow, Jungle, Meteor, Necro).
  - **Skeletron Boss** (`NPC_35` 4400 HP Head + two `NPC_36` 600 HP Hands, hand-swipe & spinning-skull AI), **Dungeon Guardian** (`NPC_68` 9999 HP/defense enforcement), and Dungeon enemies (*Angry Bones*, *Dark Caster*, *Cursed Skull*, *Dungeon Slime*).

---

### 2.2 Remaining / Unfinished Milestones (What Still Needs to Be Done)

Codex should use the following roadmap for all upcoming milestones (Milestones 10 – 16) to reach 100% Terraria 1.4.5.0 feature completion:

- [ ] **Milestone 10: Evil Biomes (Corruption & Crimson), Shadow Orbs & Evil Bosses**
  - **Shadow Orbs / Crimson Hearts (`Tile 31`):** Breaking 3 orbs with a hammer or explosives triggers world status messages and summons the biome boss. Modern **Meteorite (`Tile 37`)** events require evil-boss defeat, with nighttime landing checks; orb destruction alone must not queue a meteor.
  - **Eater of Worlds (`NPC 13, 14, 15`):** Multi-segment splitting worm boss (67 Classic/Journey or 72 Expert/Master segments; killing a middle segment splits the worm into independent worms with new heads/tails; drops *Shadow Scales* and *Demonite Ore*).
  - **Brain of Cthulhu (`NPC 266`) & Creepers (`NPC 267`):** Teleporting Crimson boss with 20 Creepers in Phase 1 and three mirrored images plus the real boss in Expert/Master Phase 2 (drops *Tissue Samples* and *Crimtane Ore*).
  - **Corruption / Crimson Enemies:** *Eater of Souls*, *Devourer*, *Face Monster*, *Blood Crawler*, *Crimera*.
- [ ] **Milestone 11: Jungle, Queen Bee, King Slime, Deerclops & Pre-Hardmode Invasions**
  - **King Slime (`NPC 50`):** Teleporting, size-scaling slime boss that spawns Blue/Spiked Slimes as it loses HP; summoned via *Slime Crown* or Slime Rain.
  - **Queen Bee (`NPC 222`):** Underground Jungle Hive boss triggered by breaking a *Larva (`Tile 231`)* or using *Abeemination*; horizontal charge sweeps, bee-swarm spawning, and toxic stinger barrages.
  - **Deerclops (`NPC 668`):** Snow biome boss with shadow hands, ice spike waves, and distance-based invulnerability.
  - **Jungle & Desert Enemies:** *Hornet*, *Man Eater*, *Snatcher*, *Jungle Bat*, *Antlion*, *Vulture*.
  - **Pre-Hardmode Events:** *Blood Moon* (Zombies open doors, *Drippler*, *Blood Zombie*) and *Goblin Army* invasion (*Goblin Peon*, *Thief*, *Warrior*, *Archer*, *Sorcerer* + progress bar).
- [ ] **Milestone 12: The Underworld, Hellstone, Wall of Flesh & Hardmode World Transformation**
  - **Underworld Biome & Enemies:** Ash blocks, Obsidian Brick ruined houses, *Hellforge (`Tile 77`)*, *Hellstone (`Tile 58`)* (spawns lava when mined in Underworld), *Fire Imp*, *Bone Serpent*, *Demon*, *Voodoo Demon* (drops *Guide Voodoo Doll*), *Lava Slime*, *Hellbat*.
  - **Wall of Flesh (`NPC 113, 114`):** Sweeps horizontally across the entire Underworld with *The Hungry* (`NPC 115`) and *Leeches* (`NPC 117`), firing eye lasers at increasing frequency as HP drops, applying the *Horrified* debuff (`Tongue` pull if player tries to escape).
  - **Hardmode World Generation Trigger:** Defeating Wall of Flesh converts the world to Hardmode, generating the diagonal **V-shape strips** of Hallow and Corruption/Crimson, unlocking Demon/Crimson Altar smashing with the *Pwnhammer* to seed Cobalt/Palladium, Mythril/Orichalcum, and Adamantite/Titanium ores.
- [ ] **Milestone 13: Wiring, Traps, Mechanisms, Minecarts, Mounts & Fishing**
  - **Wiring & Mechanisms:** Red/Blue/Green/Yellow wires, Wrenches, Wire Cutter, Actuators, Switches, Levers, Pressure Plates, 1/3/5-Second Timers, Dart Traps (`Tile 137`), Boulder Traps (`Tile 138`), Pumps, and Teleporters (`Tile 126`).
  - **Minecarts, Ropes & Mounts:** Minecart tracks (`Tile 314`), rope coils (`Tile 213`), and equippable Mounts (*Slime Mount*, *Bunny Mount*).
  - **Fishing System:** Fishing poles, bait power, liquid pool size calculation, crate catches, and *Angler* quests.
- [ ] **Milestone 14: Native `.plr` Player Save/Load & Procedural World Generator (`WorldGen`)**
  - **`.plr` Binary Compatibility:** Read and write retail Terraria `.plr` player files (AES-128 CBC `h3y_gUyZ` key decryption/encryption, inventory, equipment, buffs, hair/skin/clothes colors, map exploration data).
  - **Procedural World Generation (`WorldGen`):** Generate brand-new Small (`4200×1200`), Medium (`6400×1800`), and Large (`8400×2400`) worlds from a seed with authentic terrain passes, caves, ores, Floating Islands, Dungeon, Jungle Temple, and Underworld.
- [ ] **Milestone 15: Full Hardmode Progression (Mechanical Bosses, Plantera, Golem, Cultist & Moon Lord)**
  - **Wings & Flight Physics:** Equippable Wings with flight time, hover, and glide physics.
  - **Hardmode Bosses:** *Queen Slime*, *The Destroyer*, *The Twins* (*Retinazer* & *Spazmatism*), *Skeletron Prime*, *Plantera*, *Golem*, *Duke Fishron*, *Empress of Light*, *Lunatic Cultist*, the 4 *Lunar Pillars*, and *Moon Lord*.
- [ ] **Milestone 16: Full Horizon-Style Multiplayer Server & Optimization**
  - Expand `crates/networking` into a complete Terraria 1.4.5.0 TCP server/client protocol implementation (section tile streaming, zlib packet compression, entity/projectile delta synchronization, PvP/team sync).
  - Multithreaded chunk meshing, spatial hash broadphase collision, and GPU instancing benchmarks.

---

## 2. All Critical File System Paths & Environment Setup

### 2.1 Project, Game, World & Binary Paths

| Resource | Exact Absolute Path | Access Rule |
| :--- | :--- | :--- |
| **Rust Workspace Root** | `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust` | **READ / WRITE** |
| **Debug Executable** | `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\target\debug\terraria_rust.exe` | **BUILD TARGET** |
| **Release Executable** | `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\target\release\terraria_rust.exe` | **BUILD TARGET** |
| **Original Terraria Install** | `C:\Users\ستوديو طيبة\Desktop\Terraria` | **READ-ONLY (NEVER MODIFY)** |
| **Original Images (`.xnb`)** | `C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Images` | **READ-ONLY** |
| **Original Audio (`Wave Bank.xwb`)** | `C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Wave Bank.xwb` | **READ-ONLY** |
| **Original Reference World** | `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld` | **READ-ONLY (NEVER OVERWRITE)** |
| **Rust-Owned Active World Save** | `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld` | **READ / WRITE (Safe Save Target)** |
| **Rust World Backup File** | `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld.bak` | **READ / WRITE (Auto-Backup)** |

### 2.2 Rust Toolchain & MSVC Environment Paths (`cargo_env.ps1`)
If running in a shell where `cargo` or the MSVC linker (`link.exe`) is not automatically on `PATH`, the repository provides `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\cargo_env.ps1` with the exact host toolchain locations:

- **Cargo Binary Dir:** `C:\Rust\.cargo\bin` (`CARGO_HOME = C:\Rust\.cargo`)
- **Rustup Home:** `C:\Rust\.rustup` (`RUSTUP_HOME = C:\Rust\.rustup`)
- **MSVC Linker Bin:** `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64`
- **MSVC & Windows SDK Libs:**
  - `C:\Rust\msvc_libs\x64`
  - `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\lib\x64`
  - `C:\Program Files (x86)\Windows Kits\10\Lib\10.0.26100.0\um\x64`
  - `C:\Program Files (x86)\Windows Kits\10\Lib\10.0.26100.0\ucrt\x64`

You can run any Cargo command via:
```powershell
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\cargo_env.ps1 test --workspace
```
or directly with `cargo` when `C:\Rust\.cargo\bin` is in `PATH`.

---

## 3. Complete Source File Inventory (All 16 Workspace Crates)

The workspace is defined in `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\Cargo.toml` and contains **15 library crates** under `crates/` and **1 main application binary** under `apps/terraria_rust`.

```mermaid
flowchart TD
    App["apps/terraria_rust (Main Loop, Input, CLI, Game State)"]
    App --> Renderer["crates/renderer (wgpu 2D Batch Renderer, Camera, HUD)"]
    App --> AssetLoader["crates/asset_loader (.xnb LZX Decoder, 4096x4096 Atlas)"]
    App --> World["crates/world (Tile Map, Framing, Mining, Biome, Housing)"]
    App --> WorldFormat["crates/world_format (.wld v279+ Parser, RLE, Safe Save)"]
    App --> Lighting["crates/lighting (RGB Sunlight & Emissive Propagator)"]
    App --> Liquids["crates/liquids (Water/Lava/Honey/Shimmer Cellular Automata)"]
    App --> Physics["crates/physics (AABB Sweep, Slopes, Step-Up, Platforms)"]
    App --> Player["crates/player (Player Controller, Movement, Buffs, Mana)"]
    App --> Entities["crates/entities (NPCs, Enemies, Bosses, Town NPCs, Projectiles)"]
    App --> Items["crates/items (Item Registry, 50-Slot Inventory, NPC Shops)"]
    App --> Crafting["crates/crafting (Recipes, Station Requirements)"]
    App --> Combat["crates/combat (Damage, Crit, Defense, Knockback Formulas)"]
    App --> Audio["crates/audio (.xwb WaveBank Extractor & cpal Synth/SFX)"]
    App --> Networking["crates/networking (Multiplayer Packet Framing Foundations)"]
    App --> Core["crates/core (IDs, Coords, Constants, Events, Fixed Timestep)"]
```

### 3.1 Binary Application Crate: `apps/terraria_rust`
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `apps/terraria_rust/Cargo.toml` | 964 B | Binary dependencies (`winit 0.29`, `wgpu 0.20`, `pollster`, `image`, all 15 internal crates). |
| `apps/terraria_rust/src/game_loop.rs` | 2.4 KB | `GameLoop`: Fixed 60 TPS (`16.666ms`) accumulator loop with render interpolation alpha. |
| `apps/terraria_rust/src/main.rs` | 175.8 KB | Application entry point, `winit` event loop, CLI flag handler (`--screenshot`, `--test-boss`, `--test-grapple`, `--test-housing`, `--test-skeletron`), world initialization (`HorizonWorld_rust.wld`), 60 TPS simulation tick orchestration (player input, grappling hook kinematics, mining/placement, liquid ticking, lighting updates, enemy/boss/Town NPC spawning & AI, projectile collision, mana/health regeneration, UI click handling), and frame capture. |

### 3.2 `crates/core` (`terraria_core`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/core/src/lib.rs` | 340 B | Re-exports `constants`, `coords`, `events`, `ids`, `types`. |
| `crates/core/src/constants.rs` | 1.2 KB | Core engine constants (`TILE_SIZE = 16.0`, `TPS = 60`, gravity, terminal velocity, reach distances). |
| `crates/core/src/coords.rs` | 7.2 KB | Strongly-typed coordinate systems (`WorldPos`, `TilePos`, `ChunkPos`, pixel-to-tile conversions). |
| `crates/core/src/ids.rs` | 9.3 KB | Canonical Terraria IDs: `TileId` (`DIRT=0`, `STONE=1`, `GRASS=2`, `PLANTS=3`, `TORCH=4`, `TREES=5`, `IRON_ORE=6`, `COPPER_ORE=7`, `GOLD_ORE=8`, `SILVER_ORE=9`, `CLOSED_DOOR=10`, `OPEN_DOOR=11`, `HEART=12`, `BOTTLES=13`, `TABLE=14`, `CHAIR=15`, `ANVIL=16`, `FURNACE=17`, `WORK_BENCH=18`, `PLATFORMS=19`, `CHESTS=21`, `CORRUPT_GRASS=23`, `EBONSTONE=25`, `POTS=28`, `WOOD_BLOCK=30`, `BLUE_BRICK=41`, `GREEN_BRICK=43`, `PINK_BRICK=44`, `COBWEB=51`, `VINES=52`, `SAND=53`, `GLASS=54`, `OBSIDIAN=56`, `ASH=57`, `JUNGLE_GRASS=60`, `MUD=59`, `SNOW=147`, `ICE=161`, `CRISPY_HONEY_BLOCK=229`, `SAKURA_TREE=596`, `WILLOW_TREE=616`, `AETHERIUM_BLOCK=659`), `WallId`, `ItemId`, `NpcId`, `ProjectileId`. |
| `crates/core/src/types.rs` | 3.2 KB | Shared enums (`SlopeType`, `LiquidType`, `Direction`, `DifficultyMode`). |
| `crates/core/src/events.rs` | 1.4 KB | Decoupled simulation event bus types (`GameEvent`). |

### 3.3 `crates/asset_loader` (`terraria_asset_loader`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/asset_loader/src/lib.rs` | 348 B | Exports `AssetManager`, `TextureAtlas`, `AtlasRegion`, `DecodedTexture`, `load_xnb_texture`. |
| `crates/asset_loader/src/xnb.rs` | 12.8 KB | Native Microsoft XNA `.xnb` v5 binary reader & **LZX decompression engine** (`LzxDecoder`), decoding `Texture2DReader` surfaces (`Color` RGBA8, DXT1, DXT3, DXT5) into raw RGBA8 bytes. |
| `crates/asset_loader/src/atlas.rs` | 7.0 KB | `TextureAtlas`: Shelf-packing `4096×4096` RGBA8 GPU texture atlas builder with 2px gutter padding between entries and UV region lookup (`AtlasRegion`). |
| `crates/asset_loader/src/manager.rs` | 21.7 KB | `AssetManager`: Scans `C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Images`, loads and packs tiles (`Tiles_0..634`), trees (`Tree_Tops_0, 15, 29, 30`, `Tree_Branches_0, 29, 30`), walls (`Wall_1..200`), backgrounds (`Background_0..260`), items (`Item_*`), NPCs (`NPC_*`), projectiles (`Projectile_*`), composite player sheets (`Player_0_0..12`, `Player_Hair_1`, `Armor_Head_*`, `Armor_Body_*`, `Armor_Legs_*`), and UI icons (`Heart`, `Star`, `Inventory_Back`, `Chain`). |
| `crates/asset_loader/src/texture.rs` | 319 B | `DecodedTexture` struct (`width`, `height`, `rgba_data`). |

### 3.4 `crates/world_format` (`terraria_world_format`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/world_format/src/lib.rs` | 29.2 KB | Top-level `.wld` loader (`load_world_file`) & converter between `.wld` structures and runtime `WorldMap`. |
| `crates/world_format/src/binary.rs` | 3.0 KB | Little-endian binary reader/writer cursor with C# 7-bit encoded string length support (`read_7bit_encoded_int`, `read_csharp_string`). |
| `crates/world_format/src/header.rs` | 33.5 KB | `WorldHeader`: Parses all `.wld` v279+ header fields (magic `"relogic"`, file revision, 11 section pointers, frame-important bitmask array, world name, seed, GUID, world bounds, surface/rock layer Y levels, time/moon phase, boss downed flags `downed_boss_1/2/3`, ore tier IDs, tree/background styles, saved NPC flags). |
| `crates/world_format/src/tiles.rs` | 11.0 KB | RLE-compressed column tile decoder & encoder (4-byte header bitflags, tile ID, `frame_x`/`frame_y`, wall ID, liquid type/amount, slopes/half-bricks, wire/actuator flags). |
| `crates/world_format/src/chests.rs` | 4.0 KB | Parses and serializes `.wld` Chest records (max 8000 chests, 40 item slots each). |
| `crates/world_format/src/signs.rs` | 1.4 KB | Parses and serializes `.wld` Sign text records. |
| `crates/world_format/src/entities.rs` | 13.1 KB | Parses and serializes Town NPCs, Mobs, Tile Entities, Weighed Pressure Plates, and Town Manager room assignments, preserving trailing footer bytes verbatim. |
| `crates/world_format/src/safe_save.rs` | 5.9 KB | `SafeWorldSaver`: Enforces read-only protection on original `.wld` files, writes atomically via temp file + `.bak` backup to `HorizonWorld_rust.wld`. |
| `crates/world_format/tests/integration_tests.rs` | 10.5 KB | Round-trip `.wld` parsing, header verification, and safe-save integration tests against `HorizonWorld.wld`. |

### 3.5 `crates/world` (`terraria_world`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/world/src/lib.rs` | 789 B | Exports `Tile`, `WorldMap`, `Chunk`, `TileFraming`, `Interaction`, `Biome`, `Housing`. |
| `crates/world/src/tile.rs` | 6.9 KB | Runtime `Tile` representation, `TileFlags`, `Tile::is_solid()` (ensures trees `5, 72, 323, 583..=589, 596, 616, 634`, furniture, torches, and bushes are non-solid), `Tile::is_platform()`, `Tile::blocks_light()`. |
| `crates/world/src/world_map.rs` | 3.4 KB | `WorldMap`: Contiguous column-major/row-major grid storage with bounds-checked tile/wall/liquid accessors. |
| `crates/world/src/chunk.rs` | 3.8 KB | `Chunk` (`16×16` tile partition) dirty-flag tracking for lighting and meshing. |
| `crates/world/src/registry.rs` | 3.7 KB | `TileRegistry`: Metadata lookup for tile names, hardness, required pickaxe/axe power, and light emission. |
| `crates/world/src/tile_framing.rs` | 6.8 KB | `is_frame_important(tile_id)`, `compute_tile_frame(up, right, down, left, x, y)` (`18×18` stride Terraria layout), `compute_wall_frame` (`36×36` stride layout), and `reframe_area`. |
| `crates/world/src/interaction.rs` | 23.6 KB | `TileTarget` range/cursor calculation, `MiningState` tick progression, `damage_tile`, `fell_tree_at` (chops entire tree trunk, branches, roots, and canopy for Forest `5`, Sakura `596`, Willow `616`, Palm `323`, Gem `583..=589`), `clear_multitile_object` (clears all sibling tiles of doors, tables, chairs, chests, workbenches, pots, rubble), `place_tile`, `place_wall`, `toggle_door`. |
| `crates/world/src/biome.rs` | 10.1 KB | `BiomeDetector` & `BiomeType`: Scans surrounding tile counts (`Sand`, `Snow/Ice`, `Jungle Grass/Mud`, `Corrupt/Ebonstone`, `Crimson/Crimstone`, `Dungeon Brick`) and depth (`Surface`, `Underground`, `Cavern`, `Underworld`). |
| `crates/world/src/housing.rs` | 15.3 KB | `HousingValidator` & `HousingManager`: Flood-fill interior room check (30–749 tiles, solid frame + doors/platforms, valid player walls, light source, table/workbench, chair/bed) and Town NPC room claiming. |

### 3.6 `crates/lighting` (`terraria_lighting`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/lighting/src/lib.rs` | 250 B | Exports `LightMap`, `LightPropagator`, `RgbLight`. |
| `crates/lighting/src/light_map.rs` | 2.3 KB | `LightMap`: Per-tile RGB floating-point light buffer (`[f32; 3]`). |
| `crates/lighting/src/propagator.rs` | 6.6 KB | `LightPropagator`: Computes ambient sky light, emissive tile light (Torches `[1.0, 0.95, 0.8]`, Lava `[1.0, 0.45, 0.15]`, Furnaces, Heart Crystals), dynamic projectile/player light, and 2-pass directional attenuation. |

### 3.7 `crates/liquids` (`terraria_liquids`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/liquids/src/lib.rs` | 272 B | Exports `LiquidSimulator`, `LiquidReaction`, `LiquidUpdateResult`. |
| `crates/liquids/src/simulator.rs` | 18.5 KB | `LiquidSimulator`: Active-chunk cellular automata for **Water**, **Lava**, **Honey**, and **Shimmer** (gravity fall, horizontal pressure equalization, evaporation, and instant settle). |
| `crates/liquids/src/reactions.rs` | 1.0 KB | Liquid mixing block transformations: Water + Lava $\rightarrow$ `TileId::OBSIDIAN` (`56`), Water + Honey $\rightarrow$ `TileId::CRISPY_HONEY_BLOCK` (`229`), Shimmer + any liquid $\rightarrow$ `TileId::AETHERIUM_BLOCK` (`659`). |

### 3.8 `crates/physics` (`terraria_physics`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/physics/src/lib.rs` | 242 B | Exports `PhysicsBody`, `CollisionResult`, `resolve_tile_collisions`. |
| `crates/physics/src/body.rs` | 2.4 KB | `PhysicsBody`: Position, velocity, dimensions (`20×42` for player), grounded/slope flags, wet/lava/honey/shimmer submersion flags. |
| `crates/physics/src/collision.rs` | 18.8 KB | `resolve_tile_collisions`: Swept AABB tile resolution, **1-tile automatic step-up**, sloped surface Y-snapping (`SlopeDownLeft`, `SlopeDownRight`, `SlopeUpLeft`, `SlopeUpRight`), half-brick (`+8px`) handling, one-way platform (`Tile 19`) drop-through, and liquid drag/buoyancy modifiers. |

### 3.9 `crates/player` (`terraria_player`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/player/src/lib.rs` | 441 B | Exports `PlayerState`, `PlayerController`, `PlayerInput`, `GrappleHookState`. |
| `crates/player/src/player_state.rs` | 11.8 KB | `PlayerState`: HP (`100..500`), Mana (`20..200`), exact Terraria mana regeneration & *Mana Sickness* formula, defense calculation, active buffs/debuffs (`BuffType`), armor/accessory stat aggregation, invincibility frames (`immune_ticks`), respawn timer, and grappling hook state. |
| `crates/player/src/controller.rs` | 22.3 KB | `PlayerController`: Run acceleration, friction, jump hold & double-jump (*Cloud in a Bottle*), *Hermes Boots* sprint (`6.75 px/tick`), *Lucky Horseshoe* fall damage negation, *Obsidian Skull* lava immunity, grappling hook launch/pull/jump-release, and tool/weapon swing timers. |

### 3.10 `crates/items` (`terraria_items`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/items/src/lib.rs` | 561 B | Exports `ItemDef`, `ItemStack`, `Inventory`, `ItemRegistry`, `ShopInventory`. |
| `crates/items/src/item.rs` | 902 B | `ItemStack` (`item_id`, `count`, `prefix`), `ArmorSlot`, `UseStyle`. |
| `crates/items/src/registry.rs` | 51.3 KB | `ItemRegistry`: Complete definitions for 130+ Terraria items (pickaxes, axes, hammers, broadswords, shortswords, bows, guns, magic staves/tomes, arrows/bullets, grenades/bombs, grappling hooks, wood/iron/gold/shadow/jungle/meteor/necro armor, accessories, potions, crystals, blocks, walls, furniture, ores, bars, coins, boss summons). |
| `crates/items/src/inventory.rs` | 28.8 KB | `Inventory`: 50 main slots (0–9 hotbar), 4 coin slots (auto-condensing 100 Copper $\rightarrow$ 1 Silver $\rightarrow$ 1 Gold $\rightarrow$ 1 Platinum), 4 ammo slots, 3 armor slots + set bonus resolver (`ArmorSetBonus`), 5 accessory slots, and dedicated grapple hook slot. |
| `crates/items/src/shop.rs` | 10.8 KB | `ShopCatalog` & `HappinessCalculator`: NPC shop inventories (Merchant, Nurse, Demolitionist, Arms Dealer, Goblin Tinkerer, Wizard, Clothier) and 1.4.5 biome/crowding/neighbor happiness price modifier (`0.75x..1.50x`) + Nurse healing cost calculator. |

### 3.11 `crates/crafting` (`terraria_crafting`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/crafting/src/lib.rs` | 252 B | Exports `Recipe`, `CraftingRegistry`, `CraftingStation`. |
| `crates/crafting/src/recipe.rs` | 1.2 KB | `Recipe`: Output `ItemStack`, required ingredients, and required nearby `CraftingStation` (`None`, `WorkBench`, `Furnace`, `Anvil`, `Bottle`, `DemonAltar`). |
| `crates/crafting/src/registry.rs` | 23.0 KB | `CraftingRegistry`: 75+ authentic Terraria 1.4.5 recipes (torches, workbenches, furnaces, anvils, chests, doors, tables, chairs, platforms, smelting bars, wood/iron/gold/meteor/jungle/necro armor & tools, bows, arrows, gem staves, hooks, Mana Crystal, Suspicious Looking Eye, potions). |

### 3.12 `crates/entities` (`terraria_entities`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/entities/src/lib.rs` | 332 B | Exports `EntityManager`, `Npc`, `NpcKind`, `Projectile`, `DroppedItem`. |
| `crates/entities/src/npc.rs` | 62.6 KB | All NPC definitions, stats, and AI state machines: Slimes, Zombies, Demon Eyes, Skeletons, Cave Bats, multi-segment Giant Worms, Angry Bones, Dark Casters, Cursed Skulls, **Eye of Cthulhu** (2 phases + Servants), **Skeletron** (Head + 2 articulated Hands + spinning skull phase), **Dungeon Guardian**, and **Town NPCs** (`Guide`, `Merchant`, `Nurse`, `Demolitionist`, `Arms Dealer`, `Goblin Tinkerer`, `Wizard`, `Clothier`/`Old Man`). |
| `crates/entities/src/projectile.rs` | 24.8 KB | `Projectile` kinematics & special behaviors: arrows, bullets, shurikens, grenades/bombs/dynamite, Gem Bolts, `Water Bolt` (5-bounce ricochet), `Demon Scythe` (accelerating spin), `Vilethorn` (7-segment tile-piercing chain), `Magic Missile` & `Flamelash` (cursor-steered), `Space Gun` laser, and Dark Caster `Water Sphere`. |
| `crates/entities/src/dropped_item.rs` | 614 B | World `DroppedItem`: Gravity, tile collision, item-to-item merging, and player pickup magnetism (`42px` grab radius). |
| `crates/entities/src/manager.rs` | 24.2 KB | `EntityManager`: Spawns/despawns enemies by biome/depth/time, manages boss lifecycle and loot drops, ticks all NPCs/projectiles/items, and tracks floating combat text popups. |

### 3.13 `crates/combat` (`terraria_combat`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/combat/src/lib.rs` | 254 B | Exports `calculate_damage`, `calculate_knockback`. |
| `crates/combat/src/damage.rs` | 1.6 KB | Authentic Terraria damage formula: `max(1, round(base_damage * variance(0.85..1.15)) - ceil(defense * defense_factor))`, critical hit (`2x` after defense), and *Mana Sickness* scaling. |
| `crates/combat/src/knockback.rs` | 898 B | Knockback impulse calculation factoring in target `knockback_resist`. |

### 3.14 `crates/renderer` (`terraria_renderer`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/renderer/src/lib.rs` | 550 B | Exports `WorldRenderer`, `Camera2D`, `SpriteVertex`. |
| `crates/renderer/src/pipeline.rs` | 2.7 KB | WGSL shader & `wgpu::RenderPipeline` for textured/colored 2D quads and sloped triangles. |
| `crates/renderer/src/camera.rs` | 4.6 KB | `Camera2D`: Smooth player tracking, world boundary clamping, and screen-to-world coordinate unprojection. |
| `crates/renderer/src/color_map.rs` | 5.9 KB | Fallback tile/wall color LUTs and time-of-day sky color curves. |
| `crates/renderer/src/interpolation.rs` | 890 B | Sub-tick entity position interpolation. |
| `crates/renderer/src/world_renderer.rs` | 145.0 KB | Complete `WorldRenderer`: Sky/Sun/Moon/Cloud/Biome parallax layers; background walls (`36×36`); foreground tiles (`18×18`), sloped triangles, half-bricks, liquids, and full multi-part trees (Forest `Tile 5`, Sakura `Tile 596`, Willow `Tile 616` trunks, roots, branches, and canopies); 13-layer composite player + armor sprites; held tool swing arcs; NPCs, worms, bosses, projectiles, grapple chains, dropped items; and full UI/HUD with 4-directional black-outlined text (`emit_text`). |

### 3.15 `crates/audio` (`terraria_audio`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/audio/src/lib.rs` | 242 B | Exports `AudioEngine`, `SoundEffect`. |
| `crates/audio/src/sound.rs` | 5.1 KB | `AudioEngine`: Loads PCM/ADPCM cues from `Content/Wave Bank.xwb` with procedural fallback synthesis over `cpal` (`Dig`, `Tink`, `PlayerHit`, `NpcHit`, `NpcKilled`, `ItemSwing`, `BowShoot`, `MagicCast`, `BossRoar`, `Pickup`, `Coins`, `PotionDrink`, `ManaMax`). |
| `crates/audio/src/music.rs` | 653 B | Biome/Boss music state tracker. |

### 3.16 `crates/networking` (`terraria_networking`)
| File Path | Size | Responsibilities & Key Symbols |
| :--- | :--- | :--- |
| `crates/networking/src/lib.rs` | 254 B | Exports `PacketBuffer`, `NetMessage`. |
| `crates/networking/src/packet.rs` | 2.5 KB | Terraria length-prefixed binary packet framing (`u16` length + `u8` message ID). |
| `crates/networking/src/messages.rs` | 717 B | Protocol message ID definitions (`ConnectRequest = 1`, `PlayerInfo = 4`, `WorldData = 7`, `TileModify = 17`). |

---

## 4. Existing Design & Reference Documentation (`docs/` & `tests/`)

Codex should consult these existing documentation files in `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs` for deep background:

- `docs/reference-analysis.md` (47.8 KB): Reverse-engineered specifications of Terraria v1.4.5.0's `.wld` binary layout, `.xnb` LZX compression, physics constants, and framing rules.
- `docs/rendering-design.md` (44.3 KB): Detailed design of the `wgpu` batch renderer, texture atlas packing, UV inset math, and lighting shaders.
- `docs/architecture.md` (27.1 KB): Crate dependency rules, data-flow diagrams, and fixed-timestep architecture.
- `docs/build-and-test.md` (14.9 KB): Test harness documentation (`tests/common/physics_harness.rs`, `tests/common/world_harness.rs`, and `tests/fixtures/`).
- `docs/compatibility-matrix.md` (1.7 KB): Feature parity tracking matrix against Terraria 1.4.5.0.

---

## 5. Crucial Texture & Sprite Sheet Layout Rules

When modifying `crates/renderer/src/world_renderer.rs` or `crates/asset_loader/src/manager.rs`, keep these exact Terraria `.xnb` sprite layouts in mind:

1. **Standard Terrain Tiles (`Tiles_0.xnb`, `Tiles_2.xnb`, etc.):**
   - `16×16` pixel tiles packed on an **`18×18` pixel stride** (2px padding between cells).
   - Fully enclosed interior tiles `(up, right, down, left) == (true, true, true, true)` are at `frame_x = 18 * (1 + variant)`, `frame_y = 18`.
2. **Trees (`Tiles_5.xnb`, `Tiles_596.xnb` Sakura, `Tiles_616.xnb` Yellow Willow):**
   - Trunk/root tiles use a **`20×20` pixel sprite on a `22×22` stride** (`draw_pos = Vec2::new(px - 2.0, py)`).
   - **Canopy Tops:** Triggered at top marker frames (`fx == 22 && fy >= 198`, or `fx == 0 && fy >= 198` on vanilla/Sakura trunks).
     - Forest (`Tree_Tops_0.xnb`): `246×246` sheet $\rightarrow$ 3 columns of `80×80` canopies (stride `82px`), anchored at `(px + 8.0 - 40.0, py - 80.0 + 16.0)`.
     - Sakura (`Tree_Tops_29.xnb`) & Willow (`Tree_Tops_30.xnb`): `360×98` sheet $\rightarrow$ 3 columns of `118×96` canopies (stride `120px`), anchored at `(px + 8.0 - 59.0, py - 96.0 + 16.0)`.
   - **Leafy Side Branches:**
     - Left branch marker (`fx == 44 && fy >= 198`): Drawn from column 0 (`branch_x = 0`) of `Tree_Branches_0/29/30.xnb` (`40×40` on `42px` vertical stride) at `(px - 18.0, py - 12.0)`.
     - Right branch marker (`fx == 66 && fy >= 198`): Drawn from column 1 (`branch_x = 42`) of `Tree_Branches_0/29/30.xnb` at `(px - 7.0, py - 12.0)`.
3. **Composite Player Sprite Sheets (`Player_0_0..12.xnb`):**
   - **Single-Column Sheets (`40×1120`, 1 col × 20 rows of `40×56`):** `Player_0_0` (Head), `Player_0_1` (Eye whites), `Player_0_2` (Pupils), `Player_0_10` (Legs), `Player_0_11` (Pants), `Player_0_12` (Shoes), `Armor_Head_*`, `Armor_Legs_*`. Sample at `(0, frame_idx * 56)`.
   - **Multi-Column Torso/Arm Sheets (`360×224`, 9 cols × 4 rows of `40×56`):** `Player_0_3` (Torso), `Player_0_4` (Shoulder), `Player_0_5` (Hand), `Player_0_6` (Shirt), `Player_0_7` (Front Arm), `Armor_Body_*`.
     - Torso/Shirt (`Player_0_3`, `Player_0_6`, `Armor_Body_*`): Sample static torso at `(0, 0)`.
     - Arms (`Player_0_4`, `Player_0_5`, `Player_0_7`): Idle at `(80, 0)`, Jump at `(80, 56)`, Walk cycle at `((3 + step) * 40, 56)`, Tool/Weapon swing at `((3 + swing_step) * 40, 0)`.

---

## 6. Controls, Debug Hotkeys & CLI Verification Flags

### Gameplay Controls
- **Move:** `A` / `D` or `Left` / `Right` (automatic 1-tile step-up and slope walking)
- **Jump / Swim:** `Space` or `W` (double-jump with *Cloud in a Bottle*; swim with *Flipper*)
- **Drop Through Platform:** `S` or `Down`
- **Grappling Hook:** `E` (fires toward cursor; `Space` releases with momentum)
- **Select Hotbar Slot:** `1`–`9`, `0`, or `Mouse Wheel`
- **Primary Action (Mine / Attack / Place / Use / UI Click):** `Left Mouse Button`
- **Secondary Action (Open Door / Open Chest / Talk to NPC):** `Right Mouse Button`
- **Toggle Inventory, Equipment & Crafting:** `Escape` or `I`
- **Quick Heal / Quick Mana / Quick Buff:** `H` / `J` / `B`
- **Manual World Save (`HorizonWorld_rust.wld`):** `F5`

### In-Game Debug Hotkeys
- `F6`: Summon *Eye of Cthulhu*
- `F7`: Spawn test surface/underground Enemies near player
- `F8`: Spawn/cycle Liquids (Water / Lava / Honey / Shimmer) at cursor
- `F9`: Teleport to Dungeon entrance and summon *Skeletron*
- `F10`: Grant Magic Weapons, Mana Crystals, and Armor sets

### CLI Automated Verification Flags (`terraria_rust.exe`)
- `--screenshot <output.png>`: Runs 120 simulation/render frames, writes `<output.png>`, and exits.
- `--test-boss`: Nighttime *Eye of Cthulhu* + armor/chest verification scene.
- `--test-grapple`: Underground grappling hook + Skeleton/Cave Bat/Giant Worm verification scene.
- `--test-housing`: Town NPC house validation + shop/dialogue UI verification scene.
- `--test-skeletron`: Nighttime *Skeletron* (Head + 2 Hands) + Shadow Armor + *Water Bolt* magic verification scene.

---

## 7. Standard Commands for Codex

Run all commands from `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust`:

```powershell
# 1. Run all 135 workspace unit & integration tests
cargo test --workspace

# 2. Check for zero compiler/Clippy warnings across all targets
cargo clippy --workspace --all-targets -- -D warnings

# 3. Build both Debug and Release executables
cargo build
cargo build --release

# 4. Check the read-only reference fingerprint. Never reset an existing Rust save for verification.
Get-FileHash -LiteralPath "C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld" -Algorithm SHA256

# 5. Capture live gameplay verification screenshots
.\target\release\terraria_rust.exe --screenshot screenshot_daytime_surface_fixed.png
.\target\release\terraria_rust.exe --test-skeletron --screenshot screenshot_milestone9_magic_and_skeletron.png
```
