# Multi-Agent Engineering Worklog — Terraria-Rust / Project Horizon-T

- **Coordinator**: Principal Coordinator (`Gemini 3.8 Flash`, host `Model: inherit`, `swarm` models check verified `gemini-3.8-flash-high` available)
- **Delegation Mechanism**: Native `define_subagent` / `invoke_subagent` / `send_message` with `Model: "inherit"` (20 live persistent specialist subagent conversations, single coordinator-owned Cargo `test`/`clippy`/`build`/release-capture queue to avoid target-dir contention).
- **Protected Assets & Invariants**:
  - Original Terraria install (`C:\Users\ستوديو طيبة\Desktop\Terraria`): strictly read-only.
  - Original reference world (`HorizonWorld.wld`): strictly read-only, SHA-256 `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`.
  - Authorized Rust save (`HorizonWorld_rust.wld`): never reset/delete/corrupt; synthetic in-memory/Cursor tests only.
  - Target version: Terraria `v1.4.5.0` (`.wld` v315). Avoid `1.4.5.4` sparse-world Eater changes and `1.4.5.6` bar-candle rules.

## 20-Role Active Specialist Roster & Wave 1 (Full 20-Agent Audit & Dependency Mapping)

| Role | Subagent Type | Conversation ID | Access | Current Assignment | Current Model | Status |
|---|---|---|---|---|---|---|
| 01 Architecture & Integration Reviewer | `spec_01_arch_reviewer` | `fb784b27-182c-4811-b91b-e3b4cd86002f` | Read-only | Completed M10 runtime audit & M10-P1..P4 vs M11-16 matrix | `inherit` (Gemini 3.8 Flash) | Done (Audit Ready) |
| 02 Version-Specific Reference Researcher | `spec_02_ref_researcher` | `adf60221-df87-49c9-8a98-26e85a6a2649` | Read-only | Verify `v1.4.5.0` specs for Eater/Crimera, Graveyard, Shadow Candle, Meteor, despawns, death/respawn | `inherit` (Gemini 3.8 Flash) | Running |
| 03 World Format & Safe-Save Engineer | `spec_03_world_format` | `3bd302a6-f967-4ce8-b5e3-497140d6002f` | Audit (`crates/world_format`) | Audit `.wld` v315 tile 646 / tombstone / evil preservation & `safe_save.rs` | `inherit` (Gemini 3.8 Flash) | Running |
| 04 Native Player Save Engineer | `spec_04_player_save` | `7ace7430-8b91-414b-9ef3-26e85a6a2649` | Research (M14 `.plr`) | Bounded `v1.4.5.0` `.plr` vs `.map`/encryption research & M10 player persistence check | `inherit` (Gemini 3.8 Flash) | Running |
| 05 Procedural World Generation Engineer | `spec_05_world_gen` | `0a0d3515-8aaf-47fb-8ec0-e3723f0602fc` | Research (M14 worldgen) | Completed M14 dependency/trap research (chunks, framing, `WorldHeader`) | `inherit` (Gemini 3.8 Flash) | Done (M14 Prep Ready) |
| 06 Biomes, World Events & Progression | `spec_06_biomes_events` | `e687b0d1-9b9f-41e3-bdc8-093beecb0289` | Audit (`biome`/`special`/`meteor`) | Completed Meteor, biome cache, Graveyard & special-seed audit | `inherit` (Gemini 3.8 Flash) | Done (Audit Ready) |
| 07 Physics & Collision Engineer | `spec_07_physics` | `0edbf374-6270-4ad8-aaee-85c65a48d8ed` | Audit (`crates/physics`) | Audit slopes, half-bricks, gravity flip, knockback clipping & projectile collisions | `inherit` (Gemini 3.8 Flash) | Running |
| 08 Liquids & Environmental Interaction | `spec_08_liquids` | `62405fa8-6dd8-4a08-91b4-4a258a93f560` | Audit (`crates/liquids`) | Audit immersion, `touches_liquid`, active-cell wake on mining/impact, M13 pool readiness | `inherit` (Gemini 3.8 Flash) | Running |
| 09 Lighting & Scene Effects Engineer | `spec_09_lighting_fx` | `f3f95a8a-3b45-4595-ae8c-4386638e6016` | Audit (`lighting`, `scene_effects`) | Audit Shadow Candle hosts, flicker/particles, wet/range limits, Graveyard visuals | `inherit` (Gemini 3.8 Flash) | Running |
| 10 Graphics & Native Asset Engineer | `spec_10_graphics_assets` | `d76516df-7d7a-4356-86f3-e5069cd33b42` | Audit (`asset_loader`, renderer) | Audit XNB sprites/frames for M10 mobs/pets/tombstones/flames & recent lighting visuals | `inherit` (Gemini 3.8 Flash) | Running |
| 11 Player State, Buffs & Equipment | `spec_11_player_state` | `b0950e33-a88c-4a1f-a7c1-48914eb0d590` | Audit (`crates/player`) | Completed M10 death/respawn, input-use & player/inventory audit | `inherit` (Gemini 3.8 Flash) | Done (Audit Ready) |
| 12 Items, Inventory & Economy Engineer | `spec_12_items_economy` | `ae245dd6-2f56-4c3b-bdfe-bc728e98c71e` | Audit (`crates/items`, drops) | Audit evil loot, bags, orbs, arrows, acquisition/drop rates, real input-use paths | `inherit` (Gemini 3.8 Flash) | Running |
| 13 Crafting & Acquisition Engineer | `spec_13_crafting` | `e94a5825-e527-4b08-8d4f-e208a61f1180` | Audit (`crates/crafting`, UI) | Audit station/Ecto Mist/altar gates, ingredient groups, real crafting UI paths | `inherit` (Gemini 3.8 Flash) | Running |
| 14 Ordinary Enemy AI & Spawning | `spec_14_enemy_spawning` | `e914138b-a5dd-4b09-b39b-e9b3411fae97` | Audit (`entities` non-boss) | Completed Eater/Crimera AI, spawns, occupancy, despawns & meteor audit | `inherit` (Gemini 3.8 Flash) | Done (Audit Ready) |
| 15 Boss & Encounter Engineer | `spec_15_bosses` | `3784857a-efbc-42f5-b8c3-adbd78496e3e` | Audit (`entities` bosses) | Completed EoW/BoC/Devourer/Skeletron & combat-trial audit | `inherit` (Gemini 3.8 Flash) | Done (Audit Ready) |
| 16 Town NPC & Housing Engineer | `spec_16_town_npc` | `f3ebfa6c-915e-4204-9f3a-f3c470bb091c` | Audit (`housing`, `shop`, NPCs) | Audit safe-wall housing, evil proximity, Arms Dealer/Dryad triggers & shops | `inherit` (Gemini 3.8 Flash) | Running |
| 17 Mechanisms, Transport & Fishing | `spec_17_mechanisms_fish` | `77f28e78-5949-4ed8-9396-447e8c71ae49` | Research (M13 readiness) | Bounded research on wire bits/actuators in `Tile`/`.wld` & liquid pool interfaces | `inherit` (Gemini 3.8 Flash) | Running |
| 18 Multiplayer & Protocol Engineer | `spec_18_multiplayer` | `b1d637dc-9cd1-42bf-8be6-f8fd7bb38e61` | Research (M16 readiness) | Bounded audit of `crates/networking` vs `EngineState` sync & `HorizonWorld_rust.wld` authority | `inherit` (Gemini 3.8 Flash) | Running |
| 19 Audio & Player-Facing UI Engineer | `spec_19_audio_ui` | `46bf3a5a-99d9-4c63-bc1a-91bdd328f3e2` | Audit (`crates/audio`, UI) | Audit M10 SFX/music triggers & crafting/inventory/housing/buff UI interactions | `inherit` (Gemini 3.8 Flash) | Running |
| 20 Independent QA & Performance | `spec_20_qa_perf` | `5c5df880-98bb-4927-846a-b82325d72c9a` | Read-only (QA/PNG/Logs) | Challenge M10 combat/capture fixtures & PNG evidence (`evil_trial.rs` + captures) | `inherit` (Gemini 3.8 Flash) | Running |

*Central Integration Rule*: `apps/terraria_rust/src/main.rs`, `crates/renderer/src/world_renderer.rs`, and core ID/registry definitions remain coordinator-gated or single-owner handed off sequentially.
