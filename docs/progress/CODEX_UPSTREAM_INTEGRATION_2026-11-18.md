# First open-source adaptations — 2026-11-18

User authorized starting selective reuse after the open-source project search. This is a first integration batch, not a completed game or full retail compatibility claim.

## Adapted code

**TerraFirma:** cloned read-only into ignored `target/verification/upstream/TerraFirma`, revision `d573458d59302f7cbd6153f042e2f7ca723b0173`. Its BSD-2-Clause `src/uvrules.cpp` base framing table is adapted in `crates/world/src/tile_framing.rs`. Previously the implementation advertised diagonal framing but only inspected four cardinal neighbors. It now samples eight neighbors and selects native base regions for corners, paired diagonal gaps, thin strips and caps. Existing deterministic variation is retained rather than drawing gameplay RNG. Saved frame-important furniture frames remain preserved. Specialized grass, material blending, cactus, large tiles and wall rules are not imported; existing approximate material connectivity remains.

An independent source-table comparison verified all 21 rules and all 63 frame pairs against the pinned TerraFirma source. Log: `target/verification/upstream-framing-table-check.txt`. Regressions cover paired diagonal gaps, thin caps, actual world-cell diagonal changes, deterministic repeatability and existing saved furniture frames. Prior corner expectations were corrected against the upstream table rather than retained as authoritative.

**Gopheria:** inspected MIT-licensed `player/player.go` and LICENSE from its main branch. Retrieved source hash and full license are in `THIRD_PARTY_NOTICES.md`. The v279 player prefix layout is adapted into `crates/player/src/retail_preview.rs`, with local bounds checks and explicit version rejection. It reads the native version-before-magic header, eight favorite bytes, TimeSpan ticks, appearance flags, stats, permanent-upgrade flags, colors, 20 equipment records, 10 dyes and all 58 inventory/coin/ammo records. Later bytes are retained as an opaque tail. No heuristic loadout scanning or retail writing is adopted.

Use `target/release/terraria_rust.exe --inspect-player <path>` for a read-only preview before any world, audio or graphical initialization. Only version 279 is currently accepted. The output explicitly says later sections are not validated or imported. Tests use a synthetic prefix, not a complete genuine retail file. Runtime import/export remains unfinished.

The audit confirmed that the existing `PlayerSaveData` serializer writes a private Rust-owned payload despite its `.plr` extension and version tag. AES encryption does not make that payload retail-compatible. Existing owned profiles remain readable. Generic loading now distinguishes native payloads and gives an actionable preview message. The misleading encryption round-trip test name and module/version comments were corrected.

`--player` is now read-only: a missing argument file is no longer created in the caller's chosen path, and load failure no longer silently launches a default character. Use the existing character-creation menu for new owned profiles. `--licenses` prints the embedded adaptation notices without starting the game. License notices must remain with distributed adaptations.

**Reviewed but not imported:** `terraria-world-rs` revision `177a0747c7a59edee212e973ab03c4503999d027` explicitly reports testing only on v279. It is not substituted for our v315 world parser. Terrustaria is not imported: its 1.4.5.8 target and documented source-porting provenance need separate review against this checkout's clean-room requirement. TEdit, TShock and GPL/AGPL alternatives are not added as dependencies.

## Verification

Before edits, 632 all-target workspace tests passed and `target/verification/upstream-baseline.png` was captured from the existing release binary and inspected. Focused player-preview tests (4) and framing tests (5) passed. Final combined verification: **640 all-target workspace tests passed, 0 failed/ignored; strict Clippy, debug/release builds, workspace documentation tests and a warning-free documentation build passed.** `git diff --check` passed. All three protected file fingerprints below remained unchanged after tests, commands and captures.

- Combined gates: `target/verification/codex-startup-verify.cmd`, with `codex-startup-verified-tests.log`, `codex-startup-clippy.log`, `codex-startup-debug-build.log` and `codex-startup-release-build.log`. Baseline: `codex-upstream-baseline-tests.log`; documentation: `codex-upstream-doc-tests.log` and `codex-upstream-doc-build.log`.
- Final release captures regenerated and individually inspected: `target/verification/upstream-framing-fresh.png` (1600x900, in-memory seed 1450), `upstream-framing-loaded.png` (1600x900, existing Rust world read-only) and `upstream-menu.png` (1280x720). Terrain cap/corner changes are visible; no screenshot capture invoked world saving. Specialized grass blending and daytime hostile spawns remain approximate/unresolved. Hardware interaction acceptance is not claimed.
- CLI integration tests exercise unsupported-version rejection before window startup, missing arguments, embedded notices, read-only source preservation and missing `--player` paths without file creation.
- A separate synthetic v279 prefix was constructed with .NET `BinaryWriter` and encrypted using .NET AES-CBC, independently of our private serializer and AES writer. The final release `--inspect-player` command correctly reported its 100/100 HP, 20/20 mana, 12-second play time, three starter-tool records and unparsed tail. Artifact/log: `target/verification/upstream-v279-prefix.plr` / `upstream-preview-v279.log`. This is still a synthetic prefix, not a complete genuine retail file.
- The real local v315 `w.plr` was passed to the final release preview; it failed explicitly with unsupported-version status, as intended (`upstream-preview-v315.log`). `--licenses` succeeded (`upstream-licenses.log`). No source or profile files were written by these commands.

## Current protected-file evidence

Do not reset the Rust world to the previous checkpoint's digest: it changed before this batch started.

- Reference `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`.
- Existing Rust save `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld`: `46D7A0C2C6390DB120C6F435FA708ADE1B3209CE702CDA443F4A44C3CBE133E3`.
- A genuine retail player now exists: `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Players\w.plr`, SHA-256 `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A`. Read-only .NET AES decryption confirms native version 315 and the `relogic` header. This supersedes earlier handoff statements that no retail player fixture exists. It does not establish parser support: the new preview intentionally rejects v315.
- Retail installation/assets remain strictly read-only. All cloned sources, downloaded material and diagnostic images stay under ignored `target/verification`; no proprietary assets or personal save bytes are added to the repository.

## Resume

1. Audit the v315 player layout with the available genuine local fixture before adding version support or gameplay import. Preserve all unsupported equipment, loadouts, banks, buffs, Journey data and opaque sections; do not convert silently to the smaller runtime model.
2. Improve specialized grass/material blending and native terrain connectivity using the licensed reference, preserving notices and validating screenshots.
3. Continue the frontend checkpoint's open work: complete menus/appearance, settings/UI scale, map persistence/fullscreen map, ordinary daytime spawns, and disconnected app/test inventory. Hardware input and complete retail parity remain unverified.
