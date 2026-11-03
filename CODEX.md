# CODEX.md — Terraria-Rust (Project Horizon-T) Complete Technical Specification & Developer Guide

## 1. Project Overview & Core Mission

**Terraria-Rust (Project Horizon-T)** is a clean-room, 100% native **Rust** reimplementation of **Terraria v1.4.5.0** (build 1481 / `.wld` version 279+), inspired by the *Horizon* project's approach to Minecraft.

### Primary Objectives
1. **Zero C# / .NET / FNA Runtime Dependency:** The entire simulation, physics engine, renderer, UI, audio system, and file parser run natively in Rust (`wgpu` + `winit` + `kira`).
2. **Direct Original Asset Compatibility:** Reads unmodified `.xnb` (LZX-compressed textures and fonts) and `.xwb` (XACT WaveBank audio) files directly from a retail Terraria installation at runtime without pre-converting or bundling proprietary assets.
3. **Authentic `.wld` World Compatibility:** Parses genuine Terraria v1.4.5.0 `.wld` world files (headers, RLE-compressed tiles, walls, slopes, liquids, chests, signs, and NPCs) and saves world state safely to a separate Rust-owned file (`HorizonWorld_rust.wld`).
4. **1:1 Gameplay & Mechanical Fidelity:** Implements Terraria's 60 ticks-per-second (TPS) fixed-timestep simulation, exact combat damage/defense/knockback formulas, liquid cellular automata, RGB tile lighting, Town NPC housing and happiness pricing, grappling hooks, magic/mana mechanics, and multi-phase bosses (*Eye of Cthulhu* and *Skeletron*).

---

## 2. Critical Safety & Engineering Rules (READ FIRST)

Any agent (Codex, Gemini, or human engineer) working on this repository **MUST** obey these rules at all times:

1. **Read-Only Original Game & Reference World:**
   - **Original Terraria Directory (READ-ONLY):** `C:\Users\ستوديو طيبة\Desktop\Terraria`
   - **Original Reference World (READ-ONLY):** `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld`
   - **NEVER** modify, overwrite, or delete files inside `C:\Users\ستوديو طيبة\Desktop\Terraria` or `HorizonWorld.wld`.
2. **Safe World Persistence:**
   - All runtime world saves and modifications MUST target `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld` (with automatic `.bak` backup generation).
3. **Preserve Working Systems:**
   - Never delete or stub out existing crates, tests, or gameplay systems. Currently, the workspace has **135 passing automated tests** across unit and integration suites.
4. **Build Both Debug & Release Binaries:**
   - Always keep both `target\debug\terraria_rust.exe` (`cargo build`) and `target\release\terraria_rust.exe` (`cargo build --release`) up to date and warning-free (`cargo clippy --workspace --all-targets -- -D warnings`).

---

## 3. Workspace Architecture & Crate Map

The Rust workspace at `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust` consists of 1 binary application crate and 8 modular library crates:

```mermaid
flowchart TD
    App["apps/terraria_rust (Main Loop, Input, CLI, Orchestration)"]
    App --> Renderer["crates/renderer (wgpu 2D Batch Renderer, Atlas, HUD)"]
    App --> World["crates/world (.wld Parser/Writer, Framing, Liquids, Lighting, Housing)"]
    App --> Physics["crates/physics (AABB Collision, Slopes, Step-Up, Grapple Kinematics)"]
    App --> Entities["crates/entities (Player, Enemies, Bosses, Town NPCs, Projectiles, Items)"]
    App --> UI["crates/ui (Hotbar, Inventory, Chest, Shop, Crafting, Boss Bar)"]
    App --> Audio["crates/audio (XACT .xwb WaveBank Parser & Kira Sound Playback)"]
    App --> AssetLoader["crates/asset_loader (.xnb LZX Decoder, Texture Atlas Packer)"]
    App --> Common["crates/common (Fixed Timestep, Math Types, Shared Constants)"]

    Renderer --> AssetLoader
    Renderer --> World
    Renderer --> Entities
    Renderer --> UI
    Physics --> World
    Physics --> Entities
    Entities --> World
```

### Detailed Crate-by-Crate Reference

#### 1. `crates/common` (`terraria_common`)
- `src/lib.rs`: Shared math primitives (`Vec2`, `Rect`, `Color`), fixed 60 TPS timestep accumulator (`FixedTimestep`), and engine-wide constants (`TILE_SIZE = 16.0`).

#### 2. `crates/asset_loader` (`terraria_asset_loader`)
- `src/xnb.rs`: Native parser for Microsoft XNA `.xnb` v5 binary containers. Handles both uncompressed and **LZX-compressed** payloads (`LzxDecoder`), decoding `Texture2DReader` formats (`Color` RGBA8, DXT1/DXT3/DXT5 block decompression) into raw RGBA8 pixel buffers.
- `src/atlas.rs`: Dynamic 2D shelf-packing texture atlas (`TextureAtlas`, `4096×4096` RGBA8) with 2-pixel transparent gutter padding between sprites to prevent bilinear/mipmap texture bleeding.
- `src/manager.rs`: `AssetManager` that resolves `Content/Images/*.xnb`, preloads essential tiles (`Tiles_0..634`), trees (`Tree_Tops_*`, `Tree_Branches_*`), walls (`Wall_1..200`), backgrounds (`Background_*`), items (`Item_*`), NPCs (`NPC_*`), projectiles (`Projectile_*`), composite player layers (`Player_0_0..12`, `Player_Hair_1`, `Armor_Head_*`, `Armor_Body_*`, `Armor_Legs_*`), and UI textures (`Heart`, `Star`, `Inventory_Back`, `Chain`).

#### 3. `crates/world` (`terraria_world`)
- `src/tile.rs`: Core `Tile` struct (`tile_id: Option<u16>`, `wall_id: u16`, `liquid_amount: u8`, `liquid_type: LiquidType`, `frame_x: i16`, `frame_y: i16`, `slope: SlopeType`, `is_half_brick: bool`, `actuated: bool`, colors/wires) and `TileId` / `WallId` constants. Defines `Tile::is_solid()` (ensuring trees, furniture, torches, platforms, and bushes are passable) and `Tile::is_platform()`.
- `src/wld_parser.rs`: Binary `.wld` parser supporting Terraria v1.4.5.0 (`version >= 279`). Reads file headers, section pointers, tile frame-importance bitmasks, RLE-compressed tile columns, chests (`ChestData`), signs (`SignData`), and NPCs (`NpcData`).
- `src/save.rs`: Safe `.wld` binary serializer and atomic backup manager (`HorizonWorld_rust.wld` + `.bak`), preserving unknown trailing sections (`CreativePowers`, `Bestiary`, `JourneyPowers`) byte-for-byte.
- `src/tile_framing.rs`: Auto-tile neighbor bitmask framing (`compute_tile_frame` for `18×18` terrain grids and `compute_wall_frame` for `36×36` wall grids). `is_frame_important(id)` preserves `.wld` `frame_x`/`frame_y` for trees (`5, 72, 323, 583..=589, 596, 616, 634`), plants, and multi-tile furniture.
- `src/interaction.rs`: Mouse tile targeting (`TileTarget`), pickaxe/axe/hammer power lookups, block hardness tables, mining progress (`MiningState`), full tree felling (`fell_tree_at` for Forest, Sakura, and Willow trees), multi-tile object clearing (`clear_multitile_object`), and block/wall/torch/chest placement rules.
- `src/liquid.rs`: Cellular automata liquid engine (`LiquidSimulator`) supporting **Water**, **Lava**, **Honey**, and **Shimmer**, including horizontal equalizing, vertical falling, settling, and liquid-contact block transformations:
  - Water + Lava $\rightarrow$ **Obsidian** (`Tile 56`)
  - Water + Honey $\rightarrow$ **Crispy Honey Block** (`Tile 229`)
  - Shimmer + any liquid $\rightarrow$ **Aetherium Block** (`Tile 659`)
- `src/lighting.rs`: Multi-pass RGB tile lighting (`LightMap`), combining sky sunlight/moonlight propagation down surface columns, emissive tiles (Torches, Furnaces, Lava, Fallen Stars, Magic Projectiles), and neighborhood light decay (`0.91` air / `0.62` solid / `0.86` water).
- `src/biome.rs`: Windowed tile-count biome classifier (`BiomeType`: Forest, Underground, Cavern, Desert, Snow, Jungle, Corruption, Crimson, Dungeon).
- `src/housing.rs`: Flood-fill room validator (`validate_housing`) enforcing Terraria's exact rules (30–749 tiles total area, enclosed solid/door/platform perimeter, valid player-placed background walls, light source, flat surface item, comfort item) and persistent NPC room assignment.
- `src/chest.rs`: World chest lookup, creation, destruction protection (cannot mine non-empty chests), and 40-slot chest storage operations.

#### 4. `crates/physics` (`terraria_physics`)
- `src/collision.rs`: Sub-pixel AABB sweep collision against the tile grid, supporting:
  - **1-Tile Auto Step-Up:** Smoothly steps onto 16px ledges when walking horizontally (`velocity.y >= 0.0`).
  - **Slopes & Half-Bricks:** Exact surface height interpolation for `SlopeDownLeft`, `SlopeDownRight`, `SlopeUpLeft`, `SlopeUpRight`, and `is_half_brick` (`+8px` floor offset).
  - **One-Way Platforms (`Tile 19`):** Collides only when falling from above; pressing `S`/`Down` drops through platforms.
  - **Liquid Physics:** Submersion detection for Water (`0.5x` horizontal drag, Flipper swimming), Honey (`0.25x` viscosity + Honey regeneration buff), Lava (`50` base contact damage + *On Fire!* debuff unless immune via Obsidian Skull), and Shimmer (phasing/buoyancy).
- `src/grapple.rs`: Grappling hook projectile launch, tile attachment, multi-hook management (`Grappling Hook`, `Amethyst`..`Diamond` Gem Hooks, `Ivy Whip`, `Dual Hook`), player pull vector (`11.0..14.0 px/tick`), and jump-release momentum boost.

#### 5. `crates/entities` (`terraria_entities`)
- `src/player.rs`: Complete `Player` state:
  - Vital stats (`health`, `max_health`, `mana`, `max_mana`), `defense`, `damage_bonus`, `crit_bonus`, `mana_cost_multiplier`, `move_speed_multiplier`.
  - **Mana System:** Regeneration delay (`mana_regen_delay`) and Terraria's exact mana regeneration formula (`(max_mana / 3 + 1 + moving_bonus + mana_regen_bonus) * (mana / max_mana * 0.8 + 0.2) * 1.15 / 60`), plus *Mana Sickness* (`25%` magic damage reduction decaying over 5s when drinking mana potions).
  - **Equipment:** 3 Armor slots (Head, Body, Legs) with **Armor Set Bonuses** (Wood, Iron, Gold, Shadow, Jungle, Meteor `0 mana Space Gun`, Necro), and 5 Accessory slots (`Cloud in a Bottle`, `Hermes Boots`, `Band of Regeneration`, `Lucky Horseshoe`, `Obsidian Skull`, `Nature's Gift`).
  - **Buffs/Debuffs:** *Potion Sickness*, *Mana Sickness*, *On Fire!*, *Poisoned*, *Darkness*, *Cursed*, *Regeneration*, *Ironskin*, *Swiftness*, *Magic Power*, *Mana Regeneration*, and *Honey*.
- `src/inventory.rs` & `src/item.rs`: 50-slot inventory + 10-slot hotbar, full item database (`ItemDatabase`: tools, melee/ranged/magic weapons, armor, accessories, potions, blocks, walls, furniture, ores, bars, coins), and station-aware crafting (`CraftingSystem`: Work Bench, Furnace, Iron Anvil, Bottle/Alchemy, By Hand).
- `src/enemy.rs`: `EnemyManager` and authentic AI state machines:
  - **Fighter AI:** Zombies, Skeletons, Angry Bones (door bashing, cliff jumping, step-up).
  - **Slime AI:** Green, Blue, Red, Yellow, Black, Mother, and Dungeon Slimes (charge-up hops, water floatation).
  - **Flying AI:** Demon Eyes and Cave Bats (bouncing velocity chases).
  - **Worm AI:** Multi-segment Giant Worms (Head, Body, Tail segments with ground burrowing acceleration and unified health pool).
  - **Caster & Hovering AI:** Dark Casters (teleportation + 3-shot Water Sphere volleys) and Cursed Skulls (wall-phasing charge loops + *Cursed* debuff).
- `src/boss.rs`:
  - **Eye of Cthulhu (`NPC_4`):** 2800 HP, Phase 1 hovering + Servant of Cthulhu spawning + 3x charge attacks; transforms at 50% HP (`1400 HP`) into Phase 2 (0 defense, higher damage, rapid chain-dashes).
  - **Skeletron (`NPC_35` Head + 2× `NPC_36` Hands):** 4400 HP Head + 600 HP per Hand. Alternates between hovering/hand-swipe phase and spinning skull charge phase (defense drops to 0 while spinning; Head has +10 defense per surviving Hand).
  - **Dungeon Guardian (`NPC_68`):** Spawns if the player enters the underground Dungeon (`y > surface`, Dungeon wall) before Skeletron is defeated (`9999` HP, `9999` defense, `1000` contact damage).
- `src/town_npc.rs`: Town NPCs (`Guide`, `Merchant`, `Nurse`, `Demolitionist`, `Arms Dealer`, `Goblin Tinkerer`, `Wizard`, `Clothier`/`Old Man`), nighttime Old Man Skeletron curse dialogue, shop inventories, Nurse healing service (`1.0x` missing HP in copper coins modified by progression and happiness), and 1.4+ Biome/Neighbor Happiness price modifiers (`0.75x..1.50x`).
- `src/projectile.rs`: Ranged & Magic projectiles (`Wooden Arrow`, `Flaming Arrow`, `Unholy Arrow`, `Jester's Arrow`, `Musket Ball`, `Meteor Shot` bounce/pierce, `Shuriken`, `Throwing Knife`, `Grenade`, `Bomb`, `Dynamite`, `Gem Bolts`, `Water Bolt` 5-bounce ricochet, `Demon Scythe` exponential acceleration, `Vilethorn` 7-segment tile-piercing chain, `Magic Missile` & `Flamelash` cursor-guided homing, `Space Gun` laser).

#### 6. `crates/renderer` (`terraria_renderer`)
- `src/world_renderer.rs`: Single-pass `wgpu` 2D batched renderer (`WorldRenderer`):
  - **Parallax Sky & Biome Backgrounds:** Day/Night sky gradient, Sun/Moon arc, scrolling clouds, and multi-layer biome parallax backgrounds.
  - **Background Walls & Foreground Tiles:** Draws framed walls (`36×36` grid) and foreground tiles (`18×18` grid), including sloped triangles (`SlopeDownLeft`, `SlopeDownRight`, `SlopeUpLeft`, `SlopeUpRight`), half-bricks, liquids with alpha/surface levels, and full multi-part trees (trunks, roots, branches, and canopies for Forest `Tile 5`, Sakura `Tile 596`, and Yellow Willow `Tile 616`).
  - **13-Layer Composite Player Sprite:** Renders `Player_0_0..12`, `Player_Hair_1`, and equipped `Armor_Head_*`, `Armor_Body_*`, `Armor_Legs_*` with accurate 2D sheet indexing (`360×224` for torso/arms `Player_0_3..7` and `40×1120` for head/legs `Player_0_0..2, 10..12`), plus swing-synchronized held tools/weapons.
  - **Entities & Effects:** Enemies, multi-segment worms, bosses (with rotation and phase frames), Town NPCs, projectiles, grapple chains, dropped items, and floating combat/pickup text.
  - **Outlined HUD & Bitmap Font (`emit_text`):** Draws crisp 5×7 glyphs with a 4-directional black outline (`Utils.DrawBorderString` style), hotbar, full inventory, equipment slots, crafting list, chest grid, NPC dialogue/shop window, and boss health bar.

#### 7. `crates/audio` (`terraria_audio`)
- `src/xwb.rs` & `src/lib.rs`: Native XACT3 `.xwb` WaveBank parser extracting PCM/ADPCM sound effects directly from `Content/Wave Bank.xwb` and playing them through `kira` (`Dig_0..2`, `Tink_0..2`, `Player_Hit_0..2`, `Player_Killed`, `NPC_Hit_*`, `NPC_Killed_*`, `Item_1..29`, `Roar_0`, `Grab`, `Coins`, `Shatter`, `MaxMana`).

---

## 4. Controls, Hotkeys & CLI Verification Modes

### Gameplay Controls
| Input | Action |
| :--- | :--- |
| `A` / `D` or `Left` / `Right` | Move left / right (with automatic 1-tile step-up and slope walking) |
| `Space` or `W` | Jump (hold for variable jump height; double-jump with *Cloud in a Bottle*; swim with *Flipper*) |
| `S` or `Down` | Drop through wooden platforms |
| `E` | Fire / release Grappling Hook toward mouse cursor |
| `1` – `9`, `0` or `Mouse Wheel` | Select hotbar slot 1–10 |
| `Left Mouse Button` (Hold/Click) | Use selected item: mine tiles, chop trees, swing melee weapon, fire bow/gun/magic staff, place blocks/walls/torches, or click UI buttons |
| `Right Mouse Button` | Interact with world: open/close Doors (`Tile 10/11`), open Chests (`Tile 21`), or talk to Town NPCs |
| `Escape` or `I` | Toggle full Inventory, Equipment, and Crafting UI (and close active Chest/NPC Shop panels) |
| `H` | Quick Heal (consumes best healing potion in inventory) |
| `J` | Quick Mana (consumes best mana potion in inventory) |
| `B` | Quick Buff (consumes all buff potions in inventory) |
| `F5` | Manual save to `HorizonWorld_rust.wld` |

### Debug & Testing Hotkeys (In-Game)
| Key | Action |
| :--- | :--- |
| `F6` | Spawn *Eye of Cthulhu* boss |
| `F7` | Spawn a test Enemy near the player |
| `F8` | Cycle test Liquids (Water / Lava / Honey / Shimmer) at cursor |
| `F9` | Teleport player to the Dungeon entrance and spawn Old Man / Skeletron |
| `F10` | Grant Magic Weapons, Mana Crystals, and Armor sets for testing |

### Command-Line Arguments (`terraria_rust.exe`)
The executable supports automated verification and screenshot capture flags:
- `--screenshot <path.png>`: Launches the game, renders 120 frames of live gameplay, saves the framebuffer to `<path.png>`, and exits cleanly.
- `--test-boss`: Sets time to night, summons *Eye of Cthulhu*, equips armor/accessories, and opens a chest for Milestone 6 verification.
- `--test-grapple`: Teleports underground, fires a grappling hook, and spawns Skeletons, Cave Bats, and a Giant Worm for Milestone 7 verification.
- `--test-housing`: Spawns Town NPCs inside a valid house and opens the NPC dialogue/shop UI for Milestone 8 verification.
- `--test-skeletron`: Sets time to night, equips Shadow Armor, summons *Skeletron* (Head + 2 Hands), and fires *Water Bolt* magic projectiles for Milestone 9 verification.

---

## 5. Standard Build, Test & Verification Workflow

When making changes to the codebase, always run the following sequence from `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust`:

```powershell
# 1. Run the full workspace test suite (135 tests across all crates)
cargo test --workspace

# 2. Enforce zero compiler or Clippy warnings
cargo clippy --workspace --all-targets -- -D warnings

# 3. Build both debug and release executables
cargo build
cargo build --release

# 4. Reset HorizonWorld_rust.wld from the read-only reference world if tests mutated it
Copy-Item "C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld" `
          "C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld" -Force

# 5. Capture a live visual verification screenshot
.\target\release\terraria_rust.exe --screenshot verification_surface.png
```
