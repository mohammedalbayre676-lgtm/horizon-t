# Frontend and session-save repairs — 2026-11-18

This continues the user-requested menu, fresh-game and visual repairs. It is not a full Terraria parity sign-off. This checkpoint supersedes the earlier 626-test UI checkpoint for the files changed here; older milestone/completion claims remain historical.

## Implemented

- Player selection lists actual Rust-owned profiles from workspace `user_data/players`. Creation writes a uniquely named encrypted profile; user names are not treated as paths. Corrupt profiles are reported instead of becoming selectable placeholder records. Player writes are restricted to the owned directory and keep a backup.
- Playing a selected world loads the selected player and world files before entering gameplay. Creating a world also loads the selected saved character, rather than silently using an unrelated character in memory. Empty lists cannot launch a placeholder session.
- Player/world creation supports editable names and world seeds. Fresh characters retain only the three starter tools, 100 HP and empty equipment from the prior repair.
- Settings persist to versioned `user_data/settings.ini`; malformed values are reported. Volume changes update the audio properties, VSync reconfigures the window surface, and parallax controls background scrolling. Reset Defaults writes even when the in-memory values already equal defaults. UI scale is stored but does not yet drive layout; music playback is not certified by setting its volume property.
- Save-and-exit writes the current player profile and world. World snapshots retain signs and tile entities, as well as chests, residents and housing records. Player snapshots preserve appearance, difficulty and spawn metadata from the loaded profile. Reload restores world difficulty, evil, Hardmode and seed rules to the entity manager, with unique resident IDs.
- Saving a newly generated/imported world over an existing Rust world presents a replacement confirmation. Cancel leaves the files untouched and returns to pause. Window-close save failures retain the session and display an error. Individual writes use temporary files and backups; player/world saving is not one cross-file transaction.
- Frontend selection, creation and settings screens share the native forest landscape. The main menu uses the native logo/font and a small version footer. In-game pause keeps the gameplay view behind its overlay.
- Form headings now use the native font, long labels fit their panels, and the forced 2x camera zoom has been removed. Fresh sessions use native tile scale. Direct CLI gameplay sessions are recognized as in-game for close/save handling; benchmark sessions remain excluded.
- Native menu capture scenarios are available through `--screenshot-menu-screen main|players|player-create|worlds|world-create|settings|pause|save-confirm` together with `--screenshot-menu <path>`. These capture routes do not invoke save actions.

## Verification

Final combined verification: **632 all-target workspace tests passed, 0 failed/ignored; strict Clippy passed; debug and release builds passed.** After the final camera/session initialization changes, all 24 application tests were rerun and passed. Workspace documentation tests passed. Nine captures were regenerated from the final release binary and individually inspected. `git diff --check` passed. Both world fingerprints listed below remained unchanged after verification.

- Commands/logs: `target/verification/codex-startup-verify.cmd` runs workspace all-target tests, strict Clippy and both builds sequentially. Its logs are `codex-startup-verified-tests.log`, `codex-startup-clippy.log`, `codex-startup-debug-build.log` and `codex-startup-release-build.log`.
- Final app rerun: `target/verification/codex-frontend-final-app-tests.log`; documentation tests: `codex-frontend-doc-tests.log`; documentation build: `codex-frontend-doc-build.log`. The documentation build passed without warnings after correcting one pre-existing unescaped `ai_state[2]` documentation reference in `crates/entities/src/deerclops.rs`.
- Inspected release images: `target/verification/frontend-main.png`, `frontend-players.png`, `frontend-player-create.png`, `frontend-worlds.png`, `frontend-world-create.png`, `frontend-settings.png`, `frontend-pause.png`, `frontend-save-confirm.png`, and `frontend-fresh.png`. Menu captures are 1280x720; fresh gameplay is 1600x900. The empty player list reflects the real owned-profile directory; no fake profile was created to decorate it. Form headings/long labels were corrected after inspecting an initial capture pass, then all nine were regenerated and inspected.

New meaningful regression coverage includes profile/settings restart, selected-file session save/reload with inventory and world records, selected-character use when creating a world, malformed-settings recovery, and cancellation without writes. Save tests use temporary directories, not the user's active worlds.

## Protected paths and resume boundaries

- Retail installation and assets: `C:\Users\ستوديو طيبة\Desktop\Terraria` — read-only.
- Reference world: `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld` — read-only. Before verification: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`.
- Existing Rust world: `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld_rust.wld` — preserve during verification. Before verification: `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`.
- No retail player-file compatibility claim follows from a self-generated encrypted round-trip. A genuine retail fixture remains necessary.
- Physical desktop input/pause interaction remains unverified: earlier desktop capture timed out and Computer Use later reported a latched physical-Escape stop. Native screenshot inspection and deterministic input/state tests do not replace that acceptance check.
- Menus remain incomplete compared with retail: appearance editing/portraits, full selection layouts/scrolling, achievements, Workshop, credits, localization, UI scale and complete settings coverage remain. Minimap discovery is session-only; fullscreen/persistent map exploration and exact HUD/background/WorldGen parity remain open.
- The fresh capture still shows approximate terrain/trees/background alignment and an unexpected daytime surface hostile; inspect ordinary spawn rules during the gameplay audit. Passing the menu/save regressions does not certify those systems.
- Audit disconnected application modules and historical test coverage before broad milestone acceptance. Present test counts alone do not certify M10–16 or the complete game.
