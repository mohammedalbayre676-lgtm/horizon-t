# Project Terraria-Rust: Agent Registry

This document lists all 20 specialized agent roles defined for Project Horizon-T, their ownership scope, assigned models, and activation status.

| ID | Agent Name | Subsystem / Role Scope | Platform Subagent Type | Status |
|---|---|---|---|---|
| **01** | Reference Analysis & Compatibility | Safe inspection of Terraria reference installation, formats, and reverse-compatibility research | `agent-01-ref-analysis` | **ACTIVE** |
| **02** | Rust Engine Architecture | Cargo workspace, coordinate systems, tick timing, shared crate interfaces | `agent-02-architecture` | **ACTIVE** |
| **03** | World Rendering & Asset Systems | wgpu/winit 2D renderer, tile batching, camera, local XNB asset loader | `agent-03-rendering` | **ACTIVE** |
| **04** | Build, Testing & Integration | Build scripts, CI pipelines, formatting/clippy standards, regression suites | `agent-04-build-test` | **ACTIVE** |
| **05** | Terraria World Compatibility | Read-only `.wld` parser (version 279+), header/tile/chest/NPC deserialization | `agent-05-world-compat` | Defined (Ready for M1) |
| **06** | Tile and Chunk Systems | Spatial chunk indexing (32x32 tiles), dirty rects, fast queries, tile storage | `agent-06-tile-chunk` | Defined |
| **07** | Player Movement | Locomotion, gravity acceleration, jump mechanics, interaction reach | `agent-07-player-move` | Defined |
| **08** | Physics and Collision | AABB collision, slopes, half-bricks, platforms, velocity resolution | `agent-08-physics` | Defined |
| **09** | Item and Inventory Systems | Item registry, 50-slot inventory, hotbar, ammo/coin slots, stacking | `agent-09-items-inv` | Defined |
| **10** | Crafting and Recipes | Proximity crafting evaluations, stations (furnace, anvil, etc.), requirements | `agent-10-crafting` | Defined |
| **11** | NPC and Enemy AI | Spawning algorithm, AI state machines (fighter, flyer, worm), dialogue | `agent-11-npc-ai` | Defined |
| **12** | Combat and Weapons | Damage calculation, defense factor, knockback, projectiles, i-frames | `agent-12-combat` | Defined |
| **13** | World Generation | Procedural terrain passes, caves, ore veins, structures, biomes | `agent-13-world-gen` | Defined |
| **14** | Lighting and Effects | Cellular automaton RGB light propagation, daylight cycle, light attenuation | `agent-14-lighting` | Defined |
| **15** | Liquid Simulation | Cellular liquid flow (water, lava, honey, shimmer), mixing reactions | `agent-15-liquids` | Defined |
| **16** | UI and Menus | HUD (hearts, mana stars), inventory UI, tooltips, dialogs, main menus | `agent-16-ui-menus` | Defined |
| **17** | Audio | Sound effect pool, ambient audio, music track triggers, rodio/cpal integration | `agent-17-audio` | Defined |
| **18** | Multiplayer and Networking | Client-server architecture, packet serialization, delta compression | `agent-18-multiplayer` | Defined |
| **19** | Optimization and Profiling | CPU/GPU profiling, criterion benchmarks, memory baselines, frame timing | `agent-19-optimization` | Defined |
| **20** | QA and Release Engineering | Compatibility matrix, regression suites, automated tests, release packaging | `agent-20-qa-release` | Defined |
