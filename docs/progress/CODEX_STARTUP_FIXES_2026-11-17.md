# Startup and visual parity repairs — 2026-11-17

User acceptance supersedes earlier completion claims: menus/backgrounds/HUD differ from the supplied retail images; Escape closes the application; fresh characters inherit verification equipment; generated spawn is a small grass patch in a desert.

## Changes in this checkpoint

- `apps/terraria_rust/src/main.rs`: Escape release no longer reaches an application-exit handler. Interactive startup and Create Player reset character stats/inventory to three starter tools and empty equipment; existing loaded player data is applied afterwards. The old constructor equipment remains for existing test fixtures. Native pickaxe ID 3509 is accepted by the mining/damage path.
- Generated-world installation now updates header identity, dimensions, spawn and layers, resets entities/containers/housing/liquids, positions the character above ground, and spawns a Guide. CLI and mouse Create World share this installation path.
- `crates/world/src/worldgen.rs`: moves the desert away from the central spawn. Previously the desert covered 46–58 percent of the map, including its center; the spawn pass inserted only five grass tiles. Existing saved maps are untouched.
- Asset loader and renderer: load the local native Logo texture and display it on the main menu when available. This is only an initial visual repair, not menu parity.
- Added a regression test proving a fresh character discards verification armor/resources and resets health.

## Verification

Final-source verification completed on Nov 18: 618 tests passed across the current all-target workspace suites, strict Clippy passed, and debug/release builds passed. The release menu capture `target/verification/codex-startup-menu-after.png` was inspected: native logo is present; background, font, buttons and HUD parity remain unfinished. Escape press/release has been traced in source but has not yet been exercised through live hardware input.

Current post-check fingerprints: reference `HorizonWorld.wld` = `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`; Rust world = `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`. No pre-check fingerprint was recorded this turn, so do not claim an unchanged reference based on the historical digest. Do not restore or overwrite either file. Current test count is lower than older reported checkpoints; investigate test inventory separately before any broad parity sign-off.

Baseline workspace tests passed before edits; baseline native release capture was inspected. It reveals that the existing generic `--screenshot` path always constructs a Skeletron showcase, which is not normal-startup evidence.

An intermediate all-target workspace run passed. Final verification is tracked in `target/verification/codex-startup-verify.cmd`, with separate `codex-startup-verified-tests.log`, `codex-startup-clippy.log`, `codex-startup-debug-build.log`, and `codex-startup-release-build.log`. Do not infer completion until these logs and their exit codes have been checked.

## Outstanding work

- Live key press AND release verification; settings/resume, menu input isolation and save/exit recovery.
- Replace menu's gameplay-world background and rectangle/button typography with native reference presentation. Native font loading, parallax, HUD and minimap still need work.
- World generation remains approximate; moving the desert does not establish retail generation parity.
- Complete generated-world metadata/container generation and persistence coverage. Existing selected-player/world menu records still need real session ownership.
- Generic screenshot mode should capture the real state; isolate showcase injection behind explicit test flags.
- Keyboard Enter currently handles fewer menu actions than mouse clicks; unify action execution.
- Do not claim full project completion from this repair batch.

Protected retail installation and both existing worlds must remain preserved. No runtime save was deliberately invoked during this checkpoint.
