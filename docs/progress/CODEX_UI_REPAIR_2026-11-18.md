# UI and fresh-game repairs — 2026-11-18

This continues the user-requested repair of the difference between the Rust game and supplied retail screenshots. It is not a full-project parity sign-off.

## Implemented

- Local menus/pause stop simulation without accumulating catch-up time; multiplayer sessions remain ticking. Pause clears held gameplay input. Escape release does not exit, and repeat Escape/Enter/Tab events are ignored.
- Mouse and keyboard Enter share `apply_menu_action`. Keyboard text is delivered to the selected editable menu field. Clicks outside menu rows/gaps no longer activate the previously selected action. Menu keys/wheel do not change gameplay controls. Save failure leaves the pause interface open with an error. Closing a frontend window does not save a world.
- Native `Mouse_Text.xnb` first-page font decoding, including DXT3 texture decoding, glyph rectangles/cropping/kerning, outlined menu labels and HUD labels. The first 213 Latin-page glyphs are supported; this does not establish complete Unicode/font-page or RTL support. No retail fonts are redistributed.
- Native logo, sky, clouds, mountain and forest background assets replace the frontend's gameplay-world preview. Surface forest gameplay uses the same native layers with distinct horizontal parallax factors. Other biomes/night/parallax vertical alignment remain incomplete.
- Native blue/yellow inventory slots and starter-tool sprites replace flat drawn frames.
- New characters have three starter tools and empty equipment. Create World installs matching world metadata and clears old NPC/container/housing/liquid state. The desert no longer crosses the central spawn.
- Generated forest trees now provide real supported world tiles and harvestable wood, with native canopy/branch frames and spawn clearance. World generation remains approximate.
- Friendly NPCs no longer hurt players by contact or receive ordinary player melee/projectile damage. Harmless zero-damage NPCs are excluded from contact damage. Explicit special friendly-NPC killing items remain a separate parity requirement.
- Session minimap: native golden frame, black unexplored area, lit nearby discovery, player position indicator, bounded zoom/reset buttons, Tab visibility, panel input capture, and reset on new character/world. Discovery is session-only; native map-file persistence and fullscreen map remain unfinished. Palette/marker presentation is approximate.

## Evidence and checks

**Final combined verification completed:** 626 all-target workspace tests passed, 0 failed/ignored; strict Clippy passed; debug and release builds passed; workspace documentation tests completed successfully. Both fresh release captures listed below were regenerated from the final binary and inspected. `git diff --check` passed. The two world fingerprints below remained identical before and after this batch. No interactive desktop-input acceptance is claimed.

- Prior source: 622 all-target tests, strict Clippy and both builds passed. Added Guide contact, forest generation, and minimap regressions pass in focused runs and in the final 626-test suite.
- Final combined command script: `target/verification/codex-startup-verify.cmd`; logs have `codex-startup-verified-tests`, `codex-startup-clippy`, `codex-startup-debug-build`, `codex-startup-release-build` prefixes.
- Native release captures inspected: `target/verification/codex-forest-menu-final.png` and `target/verification/codex-forest-minimap-final.png`. The fresh-game capture shows starter tools, 100 HP, a tree, forest layers and the minimap. New world was generated in memory; existing worlds were not overwritten.
- Native desktop capture repeatedly timed out. Subsequent Computer Use also reported a latched physical-Escape stop. Do not claim hardware pause/resume acceptance. Continue with deterministic checks/native screenshot captures until desktop control can be resumed safely.
- Protected reference digest recorded before this batch: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`; Rust-owned world: `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`. Preserve both files; never reset them to a historical digest.

## Resume priorities

1. Preserve the final gate logs/captures; rerun relevant gates when source changes.
2. Complete persistent player/world menu records, selection/loading, settings persistence and safe session save/exit. Existing placeholder entries do not prove file-backed workflows.
3. Verify live Escape press/release, resume/settings, text editing and mouse/keyboard navigation once desktop capture/input is usable.
4. Complete minimap persistence, fullscreen map, UI scale behavior, palette and markers. Night/other biome backgrounds, native appearance customization and exact framing/terrain parity remain open.
5. Audit test inventory and disconnected app modules before any broad milestone acceptance: current counts are lower than historical Gemini/Codex checkpoints. Passing the present suite does not prove all older coverage remains compiled.

Retail installation/reference assets remain read-only. No world save was deliberately invoked by this batch's verification. The verification game processes launched by Codex were stopped directly to avoid triggering window-close save handlers.
