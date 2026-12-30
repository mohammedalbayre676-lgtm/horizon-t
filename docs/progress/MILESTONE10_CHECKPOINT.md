# Milestone 10 functional checkpoint — 2026-11-03

Historical record. See the [2026-11-04 continuation](MILESTONE10_PARITY_2026-11-04.md)
for current verification, corrected meteor policy, loot and save preservation.

## Verification

- Baseline: **148 existing tests passed**, no source changes before onboarding was complete.
- Current workspace: **169 tests passed**, zero failures. Original tests remain present.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed with zero warnings.
- Debug and release builds: passed; both application executables updated.
- GPU captures: surface, Skeletron regression, Eater, split Eater, Brain phase 1,
  Brain phase 2, evil enemies and meteor crater were captured and inspected.
- Logs are local build artifacts under `target/verification/`.

The original reference world's SHA-256 before and after work was:

```text
2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464
```

No original installation files were edited. Verification scenes change an in-memory world
copy and return before interactive autosave. Existing Rust-owned saves were not reset.
Synthetic persistence tests use temporary fixtures, not the active/reference world files.

## Implemented functional paths

- Hammer or explosive destruction of complete Tile 31 objects, preserving walls/wires/liquids.
  All four quadrants identify the same object; removed objects cannot count twice.
  Heart versus orb style selects the boss. Counts/messages and pending meteor state persist.
- A 50-segment Eater with per-segment health, explicit predecessor/successor/encounter IDs,
  splitting into independent heads/tails after middle-segment death, and an aggregate HUD.
  Reordering and compacting NPC storage cannot join separate worms or heal segments.
- Brain phase 1 with 20 encounter-owned Creepers and a damage shield until the last dies;
  teleporting, phase 2 open-brain frames, three mirrored images plus the real boss, and loot.
- Eater of Souls, Devourer, Crimera, Face Monster and ground/wall Blood Crawler behavior.
  Natural evil spawn selection is connected to the actual biome detector.
- Nighttime deferred meteor impacts, protected spatial search, a mineable Tile 37 crater,
  connected tree removal, status messages and retry when no valid site exists.
- Wooden Hammer, Worm Food/Bloody Spine recipes and biome-restricted right-click summons.
  Bomb/Dynamite/Grenade fuses, movement and blast damage; only terrain explosives break orbs.
- Orb firearm rewards consume Musket Balls and fire bullets. Demonite/Crimtane/Meteorite
  ore can be smelted at a Furnace.

Combat-path tests send actual application projectiles through NPC hit resolution and
verify progression/material drops for both evil bosses. Those tests reduce target health
to keep them bounded; they do not establish retail difficulty or time-to-kill parity.

## Audit fixes included

- Plain `--screenshot` now captures the loaded world after 120 ticks. Skeletron arena
  construction requires `--test-skeletron`; the original `baseline_check.png` records
  the previous incorrectly substituted arena.
- Player swing and immunity timers decrement once, through the player controller.
- Boss kills update flags before dead NPC cleanup; despawned worms cannot award victory.
- Friendly NPCs, harmless hooks and enemy-owned projectiles are excluded from player attacks.
- The app retains loaded signs/tile entities during saves and allocates unique loaded NPC IDs.
- Natural spawns support valid terrain missing registry entries, start above the floor,
  and choose enemies using the spawn-cycle counter instead of divisibility of a 120-tick schedule.
- UV frame requests stay inside their allocated atlas sheet, preventing neighboring asset bleed.
- Day/night time advances and is reflected in the world header; fatal blast/liquid/fall damage
  reaches the common respawn path as well as contact damage.

## Reproduction

From the workspace root in PowerShell:

```powershell
.\cargo_env.ps1 test --workspace
.\cargo_env.ps1 clippy --workspace --all-targets '--' '-D' warnings
.\cargo_env.ps1 build
.\cargo_env.ps1 build --release
.\target\release\terraria_rust.exe --screenshot m10_surface.png
.\target\release\terraria_rust.exe --test-skeletron --screenshot m10_skeletron.png
.\target\release\terraria_rust.exe --test-eater --screenshot m10_eater.png
.\target\release\terraria_rust.exe --test-eater-split --screenshot m10_eater_split.png
.\target\release\terraria_rust.exe --test-brain --screenshot m10_brain.png
.\target\release\terraria_rust.exe --test-brain-phase2 --screenshot m10_brain_phase2.png
.\target\release\terraria_rust.exe --test-evil-enemies --screenshot m10_enemies.png
.\target\release\terraria_rust.exe --test-meteor --screenshot m10_meteor.png
```

Quote `'--'` when passing compiler/test arguments through the PowerShell wrapper.
Check `$LASTEXITCODE`: the pre-existing wrapper does not itself propagate Cargo failures
as the PowerShell process exit code. The verification above inspected actual Cargo results.

Evil boss/enemy captures explicitly build **unsaved test arenas**, summon through real
orb progression, advance simulation and assert the expected boss state before rendering.
The split and second-phase scenes script segment/Creeper deaths to exercise those paths.
The meteor scene calls the real protected impact search on the loaded runtime world.
Plain surface capture performs no arena construction or loadout substitution.

Local asset inspection is available through:

```powershell
.\cargo_env.ps1 run -p terraria_asset_loader --example inspect_assets '--' NPC_13 NPC_266 Tiles_31
```

Decoded retail images remain in ignored `target/asset-inspection/`; do not redistribute them.

## Remaining acceptance work

This is a functional checkpoint, **not certification of complete Terraria 1.4.5 parity**.
The roadmap remains unchecked for that reason. Before progressing to Milestone 11:

1. Qualify ordinary unscripted evil-biome encounters and refine retail AI timing, spawn
   weighting, drop probabilities and alternate difficulty/seed behavior. Orb rewards currently
   repeat the guaranteed firearm/ammunition pair rather than the full randomized loot table.
2. Resolve the intended meteor policy: this implementation follows the explicit project
   requirement that orb/heart destruction queues a nighttime meteor. Modern retail gating
   differs; do not silently claim this policy is exact retail behavior.
3. Continue the existing-system audit. In particular, full world-save preservation still
   needs unmodeled header fields and sections such as pressure plates, bestiary and Journey
   state. Retaining signs/tile entities fixes only the application-level discard.
4. Milestones 11–16 remain unimplemented by this change. Do not mark those complete or
   replace existing systems with stand-ins to satisfy the roadmap.

Public numeric-ID cross-checks used the primary
[tModLoader NPCID](https://docs.tmodloader.net/docs/stable/class_n_p_c_i_d.html) and
[ItemID](https://docs.tmodloader.net/docs/stable/class_item_i_d.html) references.
Sprite layouts were verified by decoding the user's read-only local retail assets.
