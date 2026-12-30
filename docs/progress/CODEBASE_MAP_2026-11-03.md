# Verified codebase map — 2026-11-03

Read `CODEX.md` completely, then `MILESTONES.md`, `architecture.md`,
`rendering-design.md`, and `reference-analysis.md` before source changes.
The initial working tree was clean. The untouched baseline passed **148 tests**,
rather than the older documented count of 135.

## Current implementation

| Workspace member | Implemented responsibility and integration |
|---|---|
| `apps/terraria_rust` | `EngineState` owns the runtime world and subsystem state. `GameTime` supplies fixed 60 Hz steps; winit collects input and invokes simulation and rendering. |
| `core` | Typed IDs, world/tile/chunk coordinates, constants, geometry, shared enums and events. |
| `world` | 16-byte tiles in 32×32 chunks held through `Arc<RwLock<Chunk>>`; `WorldMap` uses a chunk hash map. Framing, mining, placement, housing, biome detection, orb and meteor operations. |
| `world_format` | Section-indexed world header and RLE tile parsing/writing, containers, signs, town NPCs, tile entities and rooms. `SafeWorldSaver` protects the reference path and stages Rust-owned saves. |
| `asset_loader` | Native XNB decoding through `XnbReader` and `lzxd`; selected retail texture sheets are guillotine-packed into a 4096×4096 atlas. |
| `renderer` | Culled CPU vertex/index batches, textured quads and triangles, walls/terrain/liquids, composite players, NPCs/projectiles, inventory and HUD. Window presentation and GPU readback use separate entry points. |
| `physics` | Axis-separated body integration and tile collision, platforms, half-bricks and slope surfaces. |
| `player` | Movement/jump controller, health/mana state, inventory, regeneration and player timer ownership. The app additionally orchestrates accessories and grapples. |
| `items` | Item definitions, inventory/equipment/set modifiers, coins, chest transfer helpers, shops and Nurse pricing. |
| `crafting` | Recipe registry, station proximity checks, ingredient consumption and result delivery. |
| `entities` | Dense NPC/projectile/drop collections, AI dispatch, natural spawning, movement, pickups and cleanup. Evil worms use explicit entity links and encounter IDs rather than vector adjacency. |
| `combat` | Damage/defense and knockback formulas called by application hit resolution. |
| `liquids` | Active-cell liquid simulation, viscosity, mixing reactions and player immersion sampling. |
| `lighting` | Local RGB light map with sky/emitter seeding and BFS attenuation, consumed as per-tile render tint. |
| `audio` | XNB sound-effect loading and Windows `PlaySound` playback. Music remains a state tracker. |
| `networking` | Packet length/type framing and message IDs; no complete multiplayer server/client yet. |

## Actual data flow

1. The app prefers `HorizonWorld_rust.wld`, falling back to the read-only reference world.
2. `WorldStorage` produces the runtime map, header, chests, signs, tile entities and NPC/room records.
3. Input enters `EngineState::tick`: player movement, item/UI actions, combat, world events,
   natural spawning, entity simulation, liquids, town/housing logic and lighting.
4. Player positions feed interpolation. The camera and visible chunks feed the renderer;
   atlas rectangles supply UVs, while lighting supplies colors.
5. Save requests serialize a separate runtime snapshot to the Rust-owned target.

The architecture documents also contain design intent. The running implementation does
**not** currently use the documented GPU instancing, separate render/simulation threads,
snapshot ring buffers, `cpal` wavebank playback, or complete multiplayer protocol.
The three documents' competing 16/32/64-tile chunk descriptions should not override
the actual 32×32 chunk implementation.

## Plan presented before edits

First repair verified audit defects: screenshot scene substitution, duplicate player timer
ticks, defeated bosses disappearing before progression checks, and discarded signs/tile
entities. Preserve the existing crates and all baseline tests.

Next integrate Milestone 10 using the existing IDs, world header progression fields,
world interactions, item/crafting registries, entity manager, retail asset atlas and HUD.
Use functional regressions and explicit unsaved simulation scenes, then require workspace
tests, strict Clippy, debug/release builds and inspected GPU captures before advancing.

See [Milestone 10 checkpoint](MILESTONE10_CHECKPOINT.md) for verified results and remaining work.
