# Map exploration persistence — 2026-11-18

The minimap remembers discoveries for each Rust-owned character and world. Save & Exit writes the map after a successful world save, and F5 follows the same world replacement confirmation rules. An error saving exploration leaves Save & Exit at the pause menu so the player can retry. The menu restores exploration after loading the selected character and world. The local `--player` path also restores it when the profile belongs to the configured store. Joined multiplayer sessions start and remain in memory for this feature.

Discoveries live beside the owned character in `<profile-dir>/players`, keyed by its filename, world ID and world instance ID. Separately generated worlds receive independent instance IDs, including when their terrain seeds match. The `.htmap` sidecar uses magic `HTMAP\x01\0\0`, little-endian width and height, and one packed bit per tile in row-major order. The reader validates dimensions, length and unused padding bits before applying any discoveries. A file lock serializes the merge and replacement. The previous file is retained as a `.bak`. Keep the `.htmap` files with their player when moving an owned profile between stores.

## Verification

- The menu regression loaded selected files, revealed tiles, used Save & Exit, reopened the saved session and found the two discoveries with neighboring fog intact. The world metadata and original input file were checked in the same test.
- The storage regression checked concurrent saves, isolation across characters and world instances, the packed file size and handling of invalid padding.
- The release capture pair under `target/verification` uses the same world and imported verification profile. `map-restore-f26847abac244eaaa2acafe0047a21ac.blank.png` shows the area discovered at spawn. `map-restore-f26847abac244eaaa2acafe0047a21ac.restored.png` displays 540 additional terrain pixels beyond the spawn discovery area from a test sidecar. Both images were inspected. The captures used the screenshot command, and the menu regression separately tested writing the sidecar.
- `cargo test --workspace --all-targets` passed all 646 tests, with zero failures and zero ignored. Strict workspace Clippy, debug and release builds, workspace doctests, and the documentation build passed. Detailed outputs are in the `codex-startup-*.log` and `codex-map-*.log` files under `target/verification`.

The protected retail world, existing Rust world and genuine retail player file retained the SHA-256 fingerprints recorded in [the v315 player checkpoint](CODEX_V315_PLAYER_IMPORT_2026-11-18.md).

## Remaining work

The focus here was local minimap persistence. Fullscreen map navigation, retail map interoperability and live desktop input acceptance remain open. This checkpoint covers an owned-profile sidecar and the existing minimap renderer. Keep the original project acceptance gaps open in the main handoff.
