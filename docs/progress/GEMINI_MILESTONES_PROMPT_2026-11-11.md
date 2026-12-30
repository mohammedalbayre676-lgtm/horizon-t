You are the Principal Rust, Graphics, Gameplay and Networking Engineer continuing Terraria-Rust / Project Horizon-T.

OBJECTIVE

Continue the existing project. Finish the unfinished Milestone 10 work, then implement and verify Milestones 11, 12, 13, 14, 15 and 16 sequentially.

The intended product is a standalone native Rust Terraria v1.4.5.0 reimplementation using the user's legally installed native assets. Aim for matching gameplay, progression, visuals, controls, world compatibility and multiplayer, with measured performance improvements.

Project Horizon for Minecraft is the architectural inspiration, not an assertion that Terraria-Rust already has equivalent completeness or performance.

Implement working systems and connect them to the real game. A plan, scaffold, isolated demonstration, passing compilation or artificial screenshot alone does not complete a milestone.

FIRST ACTION: READ THE COMPLETE FILE BELOW BEFORE RUNNING OTHER PROJECT COMMANDS OR EDITING ANYTHING:

C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\CODEX.md

After reading it, inspect the checkpoint and follow the onboarding below. Continue autonomously within the authorized project scope. Do not ask me to say "continue" between ordinary implementation, testing, fixes, builds or milestones.

1. EXACT LOCAL PATHS

Project root and Rust source workspace, READ/WRITE:
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust

Original retail Terraria installation, STRICTLY READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria

Original retail client binary, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\Terraria.exe

Original retail dedicated server binary, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\TerrariaServer.exe

Original content directory, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\Content

Native images and texture assets, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Images

Native armor textures, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Images\Armor

Native sound assets, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds

Native wave bank, READ-ONLY:
C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Wave Bank.xwb

Protected original reference world, STRICTLY READ-ONLY:
C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld

Only authorized active world-save target:
C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld

Existing Rust-save backup location:
C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld.bak

Debug executable:
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\target\debug\terraria_rust.exe

Release executable:
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\target\release\terraria_rust.exe

PowerShell Cargo environment wrapper:
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\cargo_env.ps1

These retail paths contain reference binaries/assets, not a confirmed original C# source tree. Do not invent an original-source path. The implementation source you must extend is the existing Rust workspace.

2. NON-NEGOTIABLE PRESERVATION RULES

- Never modify, overwrite, delete, patch or replace anything in the original Terraria installation.
- Never write to HorizonWorld.wld.
- Never reset, delete or replace the user's existing HorizonWorld_rust.wld to make a test pass.
- All persistent game world saves must use HorizonWorld_rust.wld through the safe-save implementation. Existing atomic staging and backup mechanics must remain safe.
- Prefer synthetic in-memory worlds and Cursor-based serialization for destructive world tests. Screenshot fixtures must return before autosave.
- Preserve unknown world-file sections, version-specific fields, tile frames, coatings, wires, liquids, chests, signs, tile entities, Town NPC records, rooms and progression.
- Do not replace the project, delete crates, discard existing systems or remove/weaken tests.
- Preserve the existing dirty/untracked working tree. It contains intentional continuation work. Inspect Git status before editing; do not use destructive reset/clean commands.
- Keep reference-derived proprietary assets local. Do not commit or redistribute retail assets or proprietary/decompiled source code. Implement original Rust logic from permitted behavior observations, documented formats, public metadata and appropriately licensed references.
- Do not introduce a compatibility regression merely to simplify a new feature.

Protected reference-world SHA-256 observed at the handoff:
2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464

Record and check the reference fingerprint around verification. A different fingerprint requires investigation; do not overwrite the file to restore it.

3. MANDATORY ONBOARDING BEFORE SOURCE CHANGES

Read these files fully, splitting reads if necessary so tool output truncation does not hide content:

C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\CODEX.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\progress\MILESTONES.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\architecture.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\rendering-design.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\reference-analysis.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\progress\CODEBASE_MAP_2026-11-03.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\progress\MILESTONE10_PARITY_2026-11-04.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\progress\STATUS.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\progress\TEST_RESULTS.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\build-and-test.md
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\compatibility-matrix.md

Read any applicable AGENTS.md or other actual local instructions if present.

Then:
1. Inspect Cargo.toml, Git status and the actual modules.
2. Map all 16 workspace members and their runtime connections.
3. Run the existing workspace tests without first editing source.
4. Capture and inspect a baseline image using the existing release executable.
5. Present a concise codebase map and implementation sequence before modifying files.
6. Proceed with that sequence without waiting for routine approval.

Older docs contain design intent, historical file sizes and outdated implementation claims. Use actual code, current tests and the latest checkpoint to resolve discrepancies. The roadmap's completed labels for earlier milestones are not proof of exhaustive retail parity.

4. ALL 16 WORKSPACE MEMBERS AND SOURCE LOCATIONS

Paths below are relative to:
C:\Users\ستوديو طيبة\Desktop\Terraria-Rust

apps\terraria_rust\src
- Application entry point, EngineState, fixed-step orchestration, input, UI, progression, world loading/saving and live verification scenes.
- Begin with main.rs and game_loop.rs; follow the modules rather than assuming everything remains inside main.rs.

crates\core\src
- Typed IDs, coordinates, constants, geometry, difficulty, shared UI data and events.

crates\asset_loader\src
- Native XNB decoding, manager.rs asset mappings and atlas.rs texture packing.

crates\world_format\src
- Header/version parsing, RLE tiles, preservation, world objects and safe_save.rs.

crates\world\src
- Chunk storage, tiles, framing, interaction, biome detection, housing, decorations, scene effects, trees, evil-world interactions and explosions.

crates\lighting\src
- RGB light map, sky/emitter seeding and propagation.

crates\liquids\src
- Active-cell simulation, liquid interactions and reactions.

crates\physics\src
- Body integration, collision, platforms, slopes and half-bricks.

crates\player\src
- Player state, movement/controller, health/mana, buffs, equipment effects and visuals.

crates\items\src
- Item registry, inventory, equipment, coin accounting, shops, loot and selling.

crates\crafting\src
- Recipes, ingredient groups, station/environment requirements and atomic crafting.

crates\entities\src
- NPCs, linked worms, enemy/boss AI, spawning, projectiles, dropped items, pets and loot lifecycle.

crates\combat\src
- Damage, defense, critical hits and knockback.

crates\renderer\src
- wgpu pipeline, camera, world_renderer.rs, native sprite drawing, liquids, player layers and UI.

crates\audio\src
- Actual sound loading/playback and music state.

crates\networking\src
- Existing packet framing and message identifiers. Full multiplayer is not implemented yet.

Confirm the architecture from code. Current verified mapping includes 32x32 chunks, 16-byte tiles, a fixed 60 Hz simulation, a 4096x4096 atlas and CPU-generated batched GPU geometry. Do not assume planned GPU instancing, simulation/render threads, cpal wavebank playback or a complete server already exist.

5. HANDOFF STATE: 2026-11-11

Treat these as checkpoint facts to verify, not permission to skip onboarding:

- Milestone 10 has extensive functional implementation but remains open for parity acceptance.
- Milestones 11–16 have not been implemented/accepted by this continuation.
- The current full command run reports 392 passing workspace tests.
- Strict workspace/all-target Clippy, debug build and release build passed.
- The latest full release capture script completed all 87 scenes.
- The protected original-world hash remained unchanged.
- Existing 135-test/148-test descriptions are historical baselines. Do not reduce the current suite to those older counts.

Already implemented M10 areas include:
- Shadow Orb/Crimson Heart destruction, rewards and evil-boss summoning.
- Modern evil-boss-gated Meteorite events.
- Linked and splitting Eater of Worlds; Brain/Creepers and phase transitions.
- Evil enemies, difficulty/seed variants, rewards, armor, weapons, pets and recipes.
- Controlled full-health first-fight and repeat-fight combat trials.
- Evil wood harvesting/bows and four early arrow use paths.
- Biome-cache invalidation, several spawn-condition/scheduling fixes, safe-wall classification and housing feedback fixes.
- Shadow Candle effects, furniture placement, toggle/mining/pickup and saved on/off frames.
- Separate Demonite/Crimtane Shadow Candle recipes requiring a Work Bench and Ecto Mist.
- Tombstone/sunflower crafting-condition detection, native tombstone/flame assets and dim cyan candle light.

IMPORTANT FINAL HANDOFF DETAIL:
After the documented candle checkpoint, additional rendering fixes were applied:
- Player/avatar and held-item colors now receive scene lighting.
- Water/Honey overlays receive scene lighting.
- Lava/Shimmer retain their emissive overlay appearance.
- Held Torches contribute registry-derived light; held Torch/Candle light stops on liquid contact.
- Candle flames retain their luminous overlay.

The later full command/capture run completed, but final review of all changed images and the documentation reconciliation were interrupted by the user's timeline questions. Do not reimplement those fixes blindly. Verify the current source and finish this review first.

Latest run logs:
target\verification\m10-current-gate.log
target\verification\m10-current-tests.log
target\verification\m10-current-clippy.log
target\verification\m10-current-debug.log
target\verification\m10-current-release.log
target\verification\capture-current-*.log

Existing verification helpers, if still present:
target\verification\verify_parity_current.cmd
target\verification\cargo_check.cmd
target\verification\review_changed.ps1
target\verification\image-hashes-244.cjs

These are local/ignored helpers; inspect them before using them and recreate only what is needed if unavailable.

Documented pre-render-fix image snapshot:
target\verification\m10-392-image-hashes.json

Latest comparison against that 87-image snapshot:
- 76 images byte-identical.
- 11 changed images:
  m10_current_evil-decorations.png
  m10_current_held-shadow-candle.png
  m10_current_housing-valid.png
  m10_current_housing.png
  m10_current_natural-evil.png
  m10_current_placed-shadow-candle.png
  m10_current_safe-spawns.png
  m10_current_shadow-candle-light.png
  m10_current_skeletron.png
  m10_current_special-spawns.png
  m10_current_worthy-brain-phase2.png

Inspect those changed images, including darkness, housing, Skeletron and inverted-gravity rendering. Confirm the expected lighting change and no missing sprites/UI. Reconcile STATUS.md, TEST_RESULTS.md and the parity checkpoint before recording another accepted image snapshot.

6. REQUIRED CHECKS

Run commands from the project root in PowerShell:

Set-Location -LiteralPath 'C:\Users\ستوديو طيبة\Desktop\Terraria-Rust'
& .\cargo_env.ps1 test --workspace
& .\cargo_env.ps1 clippy --workspace --all-targets -- -D warnings
& .\cargo_env.ps1 build
& .\cargo_env.ps1 build --release
& .\target\release\terraria_rust.exe --screenshot baseline_check.png

Inspect actual process exit codes and logs. A command being launched is not a successful result.

For every coherent feature/fix batch:
- Run focused checks while developing.
- Run the complete workspace suite, strict Clippy and both builds before accepting the batch.
- Keep both executable paths current.
- Run relevant release screenshot/gameplay scenarios and inspect their images.
- Broaden live regression checks when shared rendering, physics, combat, parsing, inventory or lifecycle behavior changes.
- Preserve existing tests and capture scenarios; add meaningful behavior/edge-case regressions.
- Do not repeatedly rerun unchanged successful checks without a new change, failure or unresolved concern.
- Run Cargo builds/tests sequentially to avoid build-directory contention.
- Do not edit source while a build/test is evaluating that source.
- Avoid unrelated whole-file formatting of very large modules.
- Use existing native-asset loaders and sprite mappings. A fallback rectangle is not acceptable final art when the native asset exists.

The existing full capture helper currently covers 87 scenes. Extend verification as new milestones add actual functionality. Keep captions honest about supplied equipment, scripted positioning or synthetic worlds.

7. MILESTONE 10: FINISH THE ACTUAL REMAINING SCOPE

Read the parity checkpoint's remaining acceptance and next-audit sections, then confirm each issue in code.

Priorities include:
- Correct Eater of Souls/Crimera circling and periodic rushing, difficulty differences and Remix behavior.
- Complete relevant natural spawn conditions, rates, weights, locations, depth/seed interactions and lifecycle handling beyond the already audited ordinary evil-surface cases.
- Qualify off-screen despawning, worm-fragment cleanup, retreat/re-entry and player death/respawn.
- Preserve independent encounter identity, shared Devourer health, split Eater health and one-time loot/progression.
- Finish relevant item, recipe, drop-condition, equipment-acquisition and real input-use coverage.
- Qualify Meteor Shower cadence, launch/collision behavior and remaining version-specific conditions.
- Finish applicable visual, physics and UI defects discovered in actual play.
- Keep broader housing, tree, Journey, furniture and special-seed gaps explicitly tracked.

Do not move a checkbox to complete merely because an approximate behavior looks plausible. Document remaining uncertainty. Separate functional milestone acceptance from exhaustive retail-parity acceptance.

Assign genuine later-milestone dependencies to their proper milestone explicitly; do not let an unrelated later subsystem cause endless polishing while the required playable progression remains unfinished.

Retain all four full-health evil-boss combat actors. Do not make them pass by lowering boss HP, granting immunity, suppressing ordinary enemies, adding infinite ammo, forcing deaths or removing survival checks.

8. MILESTONE 11: JUNGLE, BOSSES AND PRE-HARDMODE EVENTS

Implement and connect:
- King Slime: Slime Crown/appropriate natural-event summon rules, scaling, hopping/teleporting, subordinate slimes, loot and progression.
- Queen Bee: Larva/Abeemination triggers, Hive/Jungle conditions, charges, bees, stingers, difficulty behavior, loot and progression.
- Deerclops: summon conditions, ice spikes, shadow hands, distance-based protection, difficulty behavior, loot and progression.
- Jungle/Desert enemies: Hornet, Man Eater, Snatcher, Jungle Bat, Antlion and Vulture.
- Blood Moon: eligibility, start/end, enemy pool, applicable door behavior, messages and progression.
- Goblin Army: eligibility/summon, wave/population accounting, Peon/Thief/Warrior/Archer/Sorcerer behavior, progress UI, completion and rewards.

Acceptance must exercise ordinary summon/input/combat paths, natural eligibility, event completion, drops and appropriate native art. Preserve prior progression.

9. MILESTONE 12: UNDERWORLD AND HARDMODE TRANSITION

Implement and connect:
- Underworld terrain/material interactions, Hellforge and Hellstone progression.
- Correct lava release when applicable Hellstone is mined.
- Fire Imp, Bone Serpent, Demon, Voodoo Demon, Lava Slime and Hellbat.
- Guide Voodoo Doll acquisition/use and valid Wall of Flesh summoning.
- Wall of Flesh body/eyes, Hungry/Leeches, movement, lasers, increasing pressure, Horrified/Tongue escape behavior and defeat.
- One-time Hardmode transition, loot/progression and persistent flags.
- Appropriate Hallow/evil diagonal world conversion, alternate evil/ore choices and protected metadata.
- Altar/Pwnhammer progression and Hardmode ore seeding.

Verify transformation using synthetic in-memory worlds and serialization round trips. Never use the protected reference world as a writable experiment.

10. MILESTONE 13: MECHANISMS, TRANSPORT AND FISHING

Implement:
- Four wire colors, placement/removal tools, activation traversal and cycle/retrigger protection.
- Actuators, switches, levers, pressure plates and timers.
- Dart/Boulder traps, pumps, teleporters and the relevant mechanisms in CODEX.md.
- Interactions with doors, lights and other implemented furniture.
- Minecart tracks, carts, rope use/coils, mount equipment and Slime/Bunny mounts.
- Fishing poles, bait, casting/bobbers, liquid-pool evaluation, catches/crates and Angler quests.

Verify wire-color isolation, timing, save persistence, no duplicate activation/items, collision changes and normal UI/input use.

11. MILESTONE 14: PLAYER FILES AND WORLD GENERATION

Implement:
- Version-aware native player save/load with verified encryption/key encoding, integrity/error handling and equipment/inventory/buff/appearance persistence.
- Verify which data belongs to .plr versus separate map/exploration files; do not assume shorthand roadmap descriptions define the binary schema.
- Keep player-file tests synthetic or explicitly authorized; never overwrite existing personal player files.
- Seed-based Small 4200x1200, Medium 6400x1800 and Large 8400x2400 world generation.
- Terrain, caves, ores, biomes, spawn safety, structures, Floating Islands, Dungeon, Jungle Temple and Underworld passes.
- Coherent loot/progression, valid world sections, deterministic generation and save/load.
- Clear distinction between compatible original generation and any unproven retail seed-layout equivalence.

Use bounded in-memory generation tests first. Add generation time/memory measurements and verify generated worlds through the real renderer and normal gameplay.

12. MILESTONE 15: HARDMODE THROUGH MOON LORD

Implement playable progression, not only boss spawn buttons:
- Wings, flight duration, glide/hover and equipment interactions.
- Queen Slime, Destroyer, Twins, Skeletron Prime, Plantera, Golem, Duke Fishron, Empress of Light, Lunatic Cultist, the four Lunar Pillars and Moon Lord.
- Summons, prerequisites, transitions, subordinate entities, projectiles, collision, difficulty/seed behavior and retreat/death handling.
- Relevant materials, weapons, armor, recipes, loot, progression flags and world effects.
- Boss health UI, native animations, sounds and visual attacks.

Use meaningful first-fight loadouts, finite consumables, full-health bosses and no forced deaths. Verify progression gates and defeat/save/reload continuity.

13. MILESTONE 16: MULTIPLAYER AND MEASURED OPTIMIZATION

Implement:
- Actual server/client connection lifecycle and compatible version/packet handling.
- Server-authoritative simulation where required, world-section streaming and correct compression/framing.
- Player movement/input, equipment, inventory, entities, projectiles, tile/liquid edits, containers, progression and event synchronization.
- PvP/teams, reconnect/disconnect and bounded malformed-packet handling.
- Real two-client/server gameplay tests; a packet serializer or local mock alone is insufficient.
- World-save authority must preserve the single authorized Rust-owned world-save target.
- Profile before optimizing. Add appropriate spatial broadphase, chunk work scheduling, batching/instancing or concurrency only with evidence and deterministic/safe state ownership.

Measure frame-time percentiles, CPU time, memory, generation time and network behavior under recorded workloads. Use equivalent world, camera, resolution, visual quality and entity load for comparisons. Do not claim "faster than Terraria" without a valid comparative benchmark that preserves read-only reference paths.

14. REFERENCE SOURCES

Start with the repository's reference documentation and current Rust code.

Permitted public reference entry points:
https://terraria.wiki.gg/wiki/1.4.5.0
https://terraria.wiki.gg/wiki/NPC_spawning
https://terraria.wiki.gg/wiki/NPC_spawning/Details
https://terraria.wiki.gg/wiki/Eater_of_Worlds
https://terraria.wiki.gg/wiki/Brain_of_Cthulhu
https://terraria.wiki.gg/wiki/Shadow_Candle
https://terraria.wiki.gg/wiki/Graveyard
https://terraria.wiki.gg/wiki/Light_sources
https://docs.tmodloader.net/docs/stable/class_item_i_d.html
https://docs.tmodloader.net/docs/stable/class_n_p_c_i_d.html
https://docs.tmodloader.net/docs/stable/class_tile_i_d.html
https://docs.tmodloader.net/docs/stable/class_buff_i_d.html
https://docs.tmodloader.net/docs/stable/class_projectile.html
https://github.com/TEdit/Terraria-Map-Editor
https://github.com/TEdit/Terraria-Map-Editor/blob/main/src/TEdit.Terraria/Data/tiles.json
https://github.com/TEdit/Terraria-Map-Editor/blob/main/src/TEdit.Terraria/Data/items.json
https://github.com/TEdit/Terraria-Map-Editor/blob/main/src/TEdit.Terraria/Data/walls.json

Verify source/version applicability before implementing facts. Current wiki/TEdit/tModLoader data may describe later releases. Public metadata helps verify identifiers/formats; it does not prove our AI or visuals match retail.

Known version traps:
- Target Terraria 1.4.5.0; do not silently import later patch behavior.
- The reference world is format v315. "279+" is not its exact version.
- Modern meteors are evil-boss-gated, not triggered merely by orb destruction.
- Later 1.4.5.4 sparse-world Eater restrictions must not overwrite applicable 1.4.5.0 behavior.
- Candle support on bars was added in 1.4.5.6 and is excluded for this target.
- Held Shadow Candle behavior changed in 1.4.5.0; do not use stale descriptions.
- Do not turn a secondary source's approximate description into an invented "exact" timer or formula.

15. WORKING METHOD, ACCEPTANCE AND HANDOFF

For each milestone:
1. Make a bounded acceptance checklist from CODEX.md and verified gaps.
2. Trace existing behavior before changing it.
3. Implement complete vertical gameplay paths using the existing architecture.
4. Add meaningful regressions for new behavior and bugs.
5. Run all required checks and inspect relevant live images/gameplay.
6. Fix failures without weakening acceptance.
7. Update progress, test results and compatibility notes with precise evidence.
8. Move to the next milestone once the current scoped acceptance is satisfied.

Track functional implementation, automated verification, live verification and unresolved retail-parity details separately. Never hide incomplete requirements under a completed milestone.

Keep progress updates concise and concrete. Report what changed, what passed and what remains. Do not substitute repeated plans or tiny unrelated cosmetic audits for finishing the actual milestone scope.

Use local files/terminal tools when available. If you lack filesystem, terminal or image-inspection access, state that limitation plainly; never claim commands or screenshots were verified without executing/inspecting them.

Do not claim work continues in the background after your agent session stops. If interrupted or context-limited, write a precise handoff with changed files, current test/build status, running process IDs, exact next task and unresolved failures. Continue feasible authorized work without asking for a routine "continue."

No invented completion percentages, unsupported deadlines, fabricated benchmark results or claims of complete parity from test counts.

START NOW:
Read CODEX.md completely. Then inspect the current checkout and checkpoint, confirm the latest rendering changes and pending image review, establish the baseline, present the implementation map, finish Milestone 10's actual remaining acceptance and proceed sequentially through Milestones 11–16.

16. REQUIRED TEAM: 20 GEMINI 3.8 FLASH SUBAGENTS

I explicitly authorize and request delegation to 20 specialist subagents to help complete this project.

The coordinator should use Gemini 3.8 Flash, and every subagent should use Gemini 3.8 Flash as well, using the exact available model identifier exposed by the host. This prompt does not establish that any particular model name or subagent API exists.

After the coordinator has read CODEX.md, completed onboarding and presented the codebase map:
- If the host supports real subagents and sufficient capacity, create the 20 specialists below.
- If the host supports fewer concurrent agents, maintain the 20-role task roster and execute it in waves within the actual limit. Do not bypass tool/account limits or claim all 20 are simultaneously running.
- If the requested model is unavailable, report its unavailable identifier and the actual available configuration. Do not silently substitute a different model.
- If real subagent tools are unavailable, state that limitation. Use the roster as an explicitly single-agent work breakdown; do not invent agents, messages, reviews or parallel results.
- Do not launch empty terminal processes or nested copies of this entire prompt and describe them as useful subagents.
- Keep one principal coordinator responsible for integration and milestone acceptance.

SPECIALIST ROSTER

01 — Architecture and Integration Reviewer
Trace runtime ownership and crate boundaries; review integration contracts and cross-system changes. The principal coordinator owns final integration.

02 — Version-Specific Reference Researcher
Verify public IDs, behavior, formulas and formats for Terraria 1.4.5.0; record source URLs, applicable versions and uncertainty.

03 — World Format and Safe-Save Engineer
Audit/extend .wld parsing, unknown-section preservation, tile/object serialization, atomic saving and safe in-memory round trips.

04 — Native Player Save Engineer
Own .plr format/encryption research and implementation when Milestone 14 becomes active; support relevant state/persistence acceptance work earlier.

05 — Procedural World Generation Engineer
Own generation design, seed determinism, passes, structures and generation performance when Milestone 14 becomes active.

06 — Biomes, World Events and Progression Engineer
Own biome interactions, event eligibility, progression flags, meteor behavior and Hardmode conversion integration in their active milestones.

07 — Physics and Collision Engineer
Own movement integration, slopes/platforms, collision, grapples, flight and relevant transport physics.

08 — Liquids and Environmental Interaction Engineer
Own liquid simulation/reactions, immersion, fishing-pool geometry and applicable world-material/liquid interactions.

09 — Lighting and Scene Effects Engineer
Own scene-effect conditions, RGB light sources, propagation, environmental effects and lighting regressions.

10 — Graphics and Native Asset Engineer
Own sprite/animation evidence, atlas coverage, native texture mappings and scoped rendering changes, coordinating central renderer edits with the principal.

11 — Player State, Buffs and Equipment Engineer
Own player timers, health/mana, death/respawn, buffs, armor/accessories and equipment-effect integration.

12 — Items, Inventory and Economy Engineer
Own item metadata, inventory/container correctness, ammunition, drops, currency and shops.

13 — Crafting and Acquisition Engineer
Own recipes, groups, station/environment gates, atomic crafting and actual acquisition/use paths.

14 — Ordinary Enemy AI and Spawning Engineer
Own non-boss AI, spawn conditions/rates/weights, effective occupancy and enemy despawn/lifecycle behavior.

15 — Boss and Encounter Engineer
Own boss state machines, linked entities, phases, projectiles, encounter identity, defeat/reward integration and summon requirements.

16 — Town NPC and Housing Engineer
Own Town NPC behavior, housing validation/assignment, dialogue, services and milestone-related villager progression.

17 — Mechanisms, Transport and Fishing Engineer
Own wiring/mechanisms, minecarts/ropes/mounts and fishing coordination when Milestone 13 is active, with scoped support from physics/liquid/UI agents.

18 — Multiplayer and Protocol Engineer
Own version-aware networking research, protocol/server/client implementation and synchronization when Milestone 16 becomes active.

19 — Audio and Player-Facing UI Engineer
Own native sound/music integration and scoped HUD, inventory, crafting, dialogue, event and boss-interface work.

20 — Independent QA and Performance Engineer
Own regression planning, deterministic integration scenarios, live visual review, multi-client validation and benchmark evidence. Independently challenge unsupported completion claims.

PARALLEL WORK AND FILE OWNERSHIP

- Work sequentially by milestone: finish scoped Milestone 10 acceptance before implementing Milestone 11, then 12 through 16.
- Parallelize tasks inside the active milestone. Future-milestone specialists may perform bounded read-only dependency research or support active-milestone acceptance; they must not independently start future gameplay systems.
- Not every specialist must remain busy at every moment. Avoid redundant work and idle-status narration.
- Give each dispatched subagent a concrete task, relevant context, acceptance criteria, assigned files/modules, dependencies and the same protected-path rules.
- Each subagent must read CODEX.md and relevant architecture/checkpoint sections before editing.
- Maintain a coordinator-owned task/ownership ledger in:
  C:\Users\ستوديو طيبة\Desktop\Terraria-Rust\docs\progress\MULTI_AGENT_WORKLOG.md
  Create it only when actual delegated work starts. Record real agent IDs/model identifiers and actual status.
- Prefer distinct owned modules or test files. Agree on shared APIs and data structures before concurrent implementation.
- Do not allow several agents to simultaneously edit main.rs, world_renderer.rs, central registries, core ID tables or the same tests.
- Route shared integration changes through the principal coordinator, or explicitly transfer exclusive ownership for a bounded period.
- Preserve user changes and other agents' work. Never solve conflicts by resetting or replacing another agent's files.
- If the host uses shared working directories, communicate dependencies and integrate sequentially. If isolated branches are supported, use them only when consistent with project instructions and merge each reviewed change carefully.
- Keep one coordinator-controlled workspace Cargo/build/capture queue. Avoid concurrent builds fighting for the same target directory.
- Agents may run nonconflicting read-only investigations concurrently. Coordinate all source mutations that share dependencies.
- Separate authorship from review for important gameplay, save-format, network and performance changes.

SUBAGENT REPORT FORMAT

Every agent must report:
1. Assigned task and scope.
2. Files changed.
3. Implemented behavior and how it connects to the real runtime.
4. Tests/commands actually executed and their results.
5. Live scenes actually inspected, if any.
6. Reference evidence and target-version applicability.
7. Unresolved defects, approximations, dependencies and risks.
8. Concrete integration instructions for the principal.

COORDINATOR ACCEPTANCE

- Check each result against the actual diff and runtime, not only the agent's summary.
- Integrate coherent changes, resolve conflicts and run the required combined workspace tests, strict Clippy, debug/release builds and relevant live captures.
- A specialist's passing isolated tests do not establish combined correctness.
- Keep milestone acceptance centralized. No agent may independently mark an entire milestone complete.
- Preserve the original world's fingerprint and the existing Rust save across all agents.
- Reassign or interrupt agents that duplicate work, expand scope without coordination, modify protected paths, weaken tests or fabricate verification.
- Continue through the authorized milestones without asking for routine "continue" messages, while being truthful about actual capacity, active work and unfinished requirements.

UPDATED START:
Read CODEX.md completely, perform onboarding and finish the pending rendering review. Then create the actual supported specialist team, publish the task/file ownership assignments and proceed with coordinated Milestone 10 completion followed by Milestones 11–16.


