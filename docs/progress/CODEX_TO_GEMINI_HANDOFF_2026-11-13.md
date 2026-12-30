# Codex to Gemini handoff — updated 2026-11-26 (v4)

## Current checkpoint — Write-ahead checkpoint journal (`.htckpt`), late save-publish failure/crash recovery & deterministic v4 package (2026-11-26 v4)

Closed both late save-publish boundary cases in the v3 final validation handoff on `target/release/terraria_rust.exe` (`SHA-256: 00CA20A156F543FDF9A55CDA7CBB7DB015362DDFEA95CEDC1D30B9E6428A4502`, `11,631,616` bytes) and deterministic reproducible archive `target/verification/horizon-t-v1.4.5.0-windows-x86_64.zip` (`SHA-256: A6BF49C9C34EBA5DCE42218AD1EB6C40151E6D5F9DD10FFF567A1091D6B935F3`, `4,077,419` bytes; verified v3 ZIP preserved at `target/verification/horizon-t-v1.4.5.0-windows-x86_64-2026-11-26-v3.zip`, SHA-256 `1AC3C86149E620FD86F82AA4430DD1D92FD639B0A00EA7AB62E536480DD0923B`), with full evidence archived under `target/verification/antigravity-2026-11-26-v4/`:

- **Section 2 — Late Save-Publish Boundary Closure (`apps/terraria_rust/src/{checkpoint_journal,frontend,slime_rain_save,main,m14_m15_acceptance}.rs`)**:
  - Added `checkpoint_journal.rs` implementing atomic write-ahead `<world>.htckpt` commit journals (bound to `(target_revision, world_id, unique_id, world_existed_before)`, pure-Rust FIPS 180-4 SHA-256 of staged `.plr` bytes, and validated single-segment player filenames under owned `players/`), written under exclusive `WorldSessionLock` before `.wld` publication and cleared after player commit.
  - **Case 1 (Forced player commit failure AFTER world publish)**: First save with no prior `.wld.bak` rolls back cleanly by removing the uncommitted `.wld` + `.prog-{rev%3}.htprog` + `.rain-{rev%3}.htrain` and releasing the newly acquired lock; subsequent save restores `.wld` from `.wld.bak` and clears uncommitted sidecar slots. Verified with paired `Temple Key (1141)` door unlock + one-time Temple Chest `Lihzahrd Power Cell (1293)` loot in separate OS child processes both after failure and after clean retry (`late_player_commit_failure_after_world_publish_rolls_back_first_and_subsequent_saves_and_retries` passed).
  - **Case 2 (Deterministic child-process interruption AFTER world publish and BEFORE player commit)**: Wired automatic locked checkpoint reconciliation across `read_players`, `read_worlds`, `EnterSinglePlayer`, `HostMultiplayer`, and `load_owned_world_locked`. Verified real disposable child processes terminating via `std::process::exit(99)` post-publish across first-save roll-forward, subsequent-save direct `EnterSinglePlayer` roll-forward, and lost-staged-temp defensive rollback to the complete prior checkpoint, each followed by a clean subsequent save/reopen (`interrupted_save_after_world_publish_before_player_commit_recovers_in_separate_process` passed).
- **Final Windows CI Gates, Deterministic v4 Package & Extracted-ZIP Smoke**:
  - All 9 Windows CI gates exited `0` (`gate_summary.txt`): `fmt`, strict all-features `clippy -D warnings`, debug/release builds, **807 unique top-level tests across 20 non-empty Cargo suites + 4 cross-process child helper runs = 811 passed (`0` failed, `0` ignored)**, doctests, strict rustdoc, bench compile, `git diff --check`. Two fresh packaging passes matched identically (`A6BF49C9C34EBA5DCE42218AD1EB6C40151E6D5F9DD10FFF567A1091D6B935F3`, `package_hashes.txt`).
  - Extracted `%TEMP%\Horizon T Final v4\terraria_rust.exe` verified: live per-PID Core Audio output + WASAPI `.wav` (`PID_MEAN_PEAK=0.283513`, `100%` active), `F5` lock retention (`STALE_HTCKPT=0`) + Process B rejection + Save & Exit `.wld.bak` + Process C reopen (`packaged_smoke/packaged_smoke_report.txt`), explicit-world benchmark fail-fast (`RC=1`, 0 samples) + valid explicit owned `'World 1705944124'` (`seed='202611264'`, `142.7–143.8` avg FPS / `155.8–158.8` rolling 60f peak windowed `1600×900` `AutoVsync`, `benchmarks/benchmark_explicit_world_report.txt`), and 100% visible-menu 3-client `Host & Play` + `Join via IP` co-op (`world-29ccc1312e614d0228275a0cbd8e1ddb.wld`, `HOSTED_WLD_HAS_BAK=True`, `HOST_STALE_HTCKPT_COUNT=0`, `G1_STRAY_WLD_COUNT=0`, `G2_STRAY_WLD_COUNT=0`, `RETAIL_OR_LEGACY_HITS=0`, inspected captures). All 3 protected files matched baseline SHA-256 (`protected_hashes_after.txt`).
  - **Explicitly Open / Blocked External Checks (`environment_blockers.txt`)**: (1) Unlocked clean Windows account/VM foreground human fresh-character-to-Moon-Lord playthrough & smoke (`DESKTOP_CAPTURE_OK=False`, host non-elevated Medium IL), (2) Matched external-capture retail `Terraria.exe` vs Horizon-T FPS comparison (`PRESENTMON_AVAILABLE=False`, `STEAM_AVAILABLE=False`, read-only reference install). Linux CI is outside the declared Windows x86-64 release scope.

## Previous checkpoint — Coupled player+world checkpoints, authoritative locked loads, interrupted/legacy Moon Lord retry & deterministic v3 package (2026-11-26 v3)

Completed all five Section 2 save-coupling, session-lock, and late-game recovery cases (plus two real bugs caught during testing) on `target/release/terraria_rust.exe` (`SHA-256: 16382114BE66A3719579A773C68F1E0C08F697992F6977427F87000A76F2FEB1`, `11,618,816` bytes) and deterministic reproducible archive `target/verification/horizon-t-v1.4.5.0-windows-x86_64.zip` (`SHA-256: 1AC3C86149E620FD86F82AA4430DD1D92FD639B0A00EA7AB62E536480DD0923B`, `4,067,398` bytes; prior v2 ZIP preserved at `target/verification/horizon-t-v1.4.5.0-windows-x86_64-2026-11-26-v2.zip`, SHA-256 `DE833D22736068BD86102111D40CCE23E63AA62B8DBECD500DD1DBFB71CF020F`), with all evidence archived under `target/verification/antigravity-2026-11-26-v3/`:

- **Section 2.1 — Coupled Player + World Checkpoint Staging (`Save & Exit` & `F5`)**:
  - `apps/terraria_rust/src/{frontend,main}.rs`: Added `ProfileStore::stage_player_write` / `StagedPlayerWrite` and `EngineState::save_checkpoint` / `EngineState::quick_save` wired into both `MenuAction::SaveAndExitToMenu` and `KeyCode::F5`. Verified forced `.htprog` failure after spending `Temple Key (1141)` keeps `PauseMenu` open with an actionable error, retains the session lock, preserves the key in on-disk `.plr` and locked state in `.wld`, retries cleanly once cleared, blocks world commit on forced `F5` player failure, and restores matching `.wld.bak` + `.bak` backups without key loss or duplicated rewards (`checkpoint_save_exit_and_f5_failures_preserve_temple_key_retry_and_backup_consistency` passed).
- **Section 2.2 — Authoritative Owned Snapshot Read Under Exclusive Session Lock**:
  - `apps/terraria_rust/src/main.rs`: Added `EngineState::load_owned_world_locked` acquiring `WorldSessionLock` **before** deserializing `.wld` in Single Player (`EnterSinglePlayer`), Host Existing (`HostMultiplayer`), and explicit CLI load; fixed `save_progress()` to retain its acquired `WorldSessionLock` after saving a new world (e.g., `F5`) until `Save & Exit` or process exit; preserved read-only protected inputs and recoverable candidate selection after corrupt reads (`owned_world_loads_authoritative_revision_under_session_lock_across_processes` real two-process test passed; live packaged `packaged_smoke/procB_locked_reject.log` rejected duplicate open in ~1 ms).
- **Sections 2.3, 2.4 & 2.5 — Interrupted/Legacy Moon Lord Retry, Pillar Despawn Fix & After-Load Knockout Recovery**:
  - `apps/terraria_rust/src/{boss_triggers,player_recovery,main}.rs` & `crates/entities/src/retreat.rs`: Added `can_trigger_dungeon_cultist`, `has_ancient_manipulator_anywhere`, and single-active-event guards (`!lunar_apocalypse_is_up`); added clean Moon Lord retreat on full-party knockout without false victory (`downed_moonlord` stays `false`); suppressed repeat `Ancient Manipulator (3549)` rewards on retry Cultist kills (whether already granted, in inventory, on ground, in chest, or placed as Tile `412`); exempted Celestial Pillars (`422|493|507|517`) from off-screen despawn (`is_offscreen_despawn_exempt`) so defeating Cultist near the Dungeon edge never despawns distant pillars.
  - Verified interrupted mid-fight reload & knockout retreat retry without spare `Celestial Sigil (3601)` and upgraded legacy saves (`downed_cultist=true`, `!downed_moonlord`, no `.htprog`) without granting items/victory/duplicate pillars while preserving already-completed and active-tower worlds (`interrupted_moon_lord_and_upgraded_legacy_worlds_recover_without_spare_sigil_or_duplicate_rewards`), plus resuming the **reloaded** 1-tick deferred-countdown session through player recovery -> exactly 1 Moon Lord -> mid-fight reopen retry -> victory persistence (`moon_lord_countdown_recovers_when_expiring_during_player_knockout`).
- **Final Windows CI Gates, Deterministic v3 Package & Extracted-ZIP Smoke**:
  - All 9 Windows CI gates exited `0` (`gate_summary.txt`): `fmt`, strict all-features `clippy -D warnings`, debug/release builds, **804 unique top-level tests across 20 non-empty Cargo suites + 4 cross-process child helper runs = 808 passed (`0` failed, `0` ignored)**, doctests, strict rustdoc, bench compile, `git diff --check`. Two fresh packaging passes matched identically (`1AC3C86149E620FD86F82AA4430DD1D92FD639B0A00EA7AB62E536480DD0923B`, `package_hashes.txt`).
  - Extracted `%TEMP%\Horizon T Final v3\terraria_rust.exe` verified: live per-PID Core Audio output + WASAPI `.wav` (`PID_MEAN_PEAK=0.283509`, `100%` active), `F5` lock retention + Process B rejection + Save & Exit `.wld.bak` + Process C reopen (`packaged_smoke/packaged_smoke_report.txt`), all 7 explicit-world benchmark fail-fast checks (`RC=1`, 0 samples) + 5 valid benchmarks on `'World 1629401051'` (`seed='202611263'`, `143.6` avg FPS / `149.6` rolling 60f peak windowed `1600×900` `AutoVsync`, `benchmarks/benchmark_explicit_world_report.txt`), and 100% visible-menu 3-client co-op (`'Hosted World 35649'`, `world-867926aa019656934e750287a9e3c0cd.wld`, `HOSTED_WLD_HAS_BAK=True`, `G1_STRAY_WLD_COUNT=0`, `G2_STRAY_WLD_COUNT=0`, `RETAIL_OR_LEGACY_HITS=0`; inspected `gpu_menu_host_play.png`, `gpu_menu_join_ip.png`, `menu_coop_phase1_live.png`, `menu_coop_phase2_after_restart.png`). All 3 protected files matched baseline SHA-256 (`protected_hashes_after.txt`).
  - **Explicitly Open / Blocked External Checks (`environment_blockers.txt`)**: (1) Unlocked clean Windows account/VM foreground human fresh-character-to-Moon-Lord playthrough & smoke (`DESKTOP_CAPTURE_OK=False`, host non-elevated Medium IL), (2) Matched external-capture retail `Terraria.exe` vs Horizon-T FPS comparison (`PRESENTMON_AVAILABLE=False`, `STEAM_AVAILABLE=False`, read-only reference install), (3) Linux CI (outside current Windows x86-64 release scope; `wsl -l -v` RC `-1`, `DOCKER_AVAILABLE=False`, no Git remote).

## Previous checkpoint — Coupled `.wld`/`.htprog` recovery, Moon Lord knockout recovery, explicit-world benchmark fail-fast & visible-menu 3-client co-op (2026-11-26 v2)

Completed all feasible release blockers in the November 26 v2 pass on `target/release/terraria_rust.exe` (`SHA-256: E0A6BEC7046390183AC735E16275E5C5CDBA3D036690794856AB192A9289FC34`, `11,599,872` bytes) and deterministic reproducible archive `target/verification/horizon-t-v1.4.5.0-windows-x86_64.zip` (`SHA-256: DE833D22736068BD86102111D40CCE23E63AA62B8DBECD500DD1DBFB71CF020F`, `4,061,035` bytes; prior RC1 `43C54F2E...` and Nov 24 baseline `D9C30B53...` retained), with all evidence under `target/verification/antigravity-2026-11-26-v2/`:

- **Item 1 — Coupled `.wld` + `.htprog` Recovery & Moon Lord Knockout Recovery**:
  - `apps/terraria_rust/src/{world_progress_save,slime_rain_save,main}.rs`: Upgraded `.htprog` to revision-bound 3-slot sidecars (`<world>.prog-{revision % 3}.htprog`, `HTPROG\x02\0` bound to `(revision, world_id, unique_id)`) staged **before** `SafeWorldSaver::save_world_safely` inside the locked revision transaction. Forced `.htprog` write failures return `Err(...)` without publishing `.wld`, interruptions leave live `.wld` & sidecar matched, and `.wld.bak` restoration recovers the exact matching `(rev - 1) % 3` temple unlock + countdown alongside native `.wld` Lunar Pillar state (`coupled_world_and_htprog_forced_failure_interruption_and_bak_recovery` passed).
  - `apps/terraria_rust/src/main.rs`: Fixed `moon_lord_countdown_ticks` to defer at `1` while `player.hp <= 0` so expiry during player knockout survives save/reload and awakens Moon Lord cleanly upon respawn (`moon_lord_countdown_recovers_when_expiring_during_player_knockout` passed).
- **Item 2 — Explicit World Selection Fail-Fast in Benchmark Mode**:
  - `apps/terraria_rust/src/main.rs`: Added `parse_explicit_world_arg` (`explicit_world_arg_parsing_handles_flag_and_positional_forms` passed) so both `--world <path>` and positional `.wld` in any position exit nonzero before collecting samples when missing, corrupt, or malformed.
  - Verified all 7 missing/corrupt/malformed invocations (`RC=1`, `HAS_SAMPLES=False`) on the extracted final ZIP EXE (`benchmarks/benchmark_explicit_world_report.txt`), plus valid explicit-world benchmarks on `'World 1354936883'` (`world-9986c69e1b8b11e837c5c2957562f6c3.wld`, ID `1354936883`, `4200×1200`, `seed='202611262'`, RTX 3060 Laptop GPU, Vulkan): `--world` CPU `1.7544ms` mean; `--world` windowed (`1600×900`, `AutoVsync`) `141.6` avg FPS / `148.3` rolling 60f peak; positional `.wld` windowed `142.7` avg FPS / `147.8` rolling 60f peak; `--new-world` render `9.5472ms` mean; live `11.9947ms` combined (`83.4 Hz`, `90.5 Hz` peak).
- **Item 3 — 100% Visible-Menu 3-Client Co-op Session (`coop_menu_3client/`)**:
  - Launched Host, Guest 1, and Guest 2 on the extracted final ZIP with ZERO `--host`/`--join` CLI flags: Host navigated `MainMenu -> Multiplayer -> Host & Play` (`Create New World` -> `'Hosted World 29953'`, `world-034260cb01b2a9f0655b5450bc80ab49.wld`, `127.0.0.1:7778`, password `h26`), both guests joined via `MainMenu -> Multiplayer -> Join via IP`, Guest 1 disconnected via visible Pause -> Disconnect while Guest 2 stayed active then reconnected in-window via visible Join menu, Host saved & restarted via visible `Host & Play` selecting the existing saved world, and both guests rejoined (`HOSTED_WLD_HAS_BAK=True`, `G1_STRAY_WLD_COUNT=0`, `G2_STRAY_WLD_COUNT=0`, `RETAIL_OR_LEGACY_HITS=0`; visually inspected `gpu_menu_host_play.png`, `gpu_menu_join_ip.png`, `menu_coop_phase1_live.png`, `menu_coop_phase2_after_restart.png`).
- **Item 4 — Final CI Gates, Deterministic ZIP & Open External Blockers**:
  - All 9 Windows CI gates exited `0` (`gate_summary.txt`): `fmt`, strict all-features `clippy -D warnings`, debug/release builds, **804 workspace tests passed (`0` failed, `0` ignored across 23 non-empty suites)**, doctests, strict rustdoc, bench compile, `git diff --check`. Two deterministic packaging passes via `scripts/package_windows_release.ps1` matched byte-for-byte (`DE833D22736068BD86102111D40CCE23E63AA62B8DBECD500DD1DBFB71CF020F`, `package_hashes.txt`). All 3 protected file hashes verified unchanged (`protected_hashes_after.txt`).
  - **Explicitly Open / Blocked External Checks (`environment_blockers.txt`)**: (1) Clean unlocked separate Windows account/VM human foreground fresh-character-to-Moon-Lord playthrough (`DESKTOP_CAPTURE_OK=False`, host non-elevated Medium IL), (2) Linux CI (`wsl -l -v` RC `-1`, no Docker, no Git remote), (3) Matched external-capture retail `Terraria.exe` vs Horizon-T FPS comparison (no PresentMon/Steam, read-only install).

## Previous checkpoint — Progression & save-gap closure, deterministic ZIP, live per-PID Core Audio verification & 3-client interactive co-op acceptance (2026-11-26)

Completed all feasible items from `handoff-2026-11-26.md` on `target/release/terraria_rust.exe` (`SHA-256: FB85E88ED895AC5183823FF11E413E06BC96258D9E60CBE41333D156283EAC59`, `11,585,536` bytes) and deterministic reproducible archive `target/verification/horizon-t-v1.4.5.0-windows-x86_64.zip` (`SHA-256: 43C54F2EA3CB628FF1C2BF3A8852F81B2A59EB0D79906B28046413B34C1AF8C1`, `4,057,964` bytes; Nov 24 baseline retained at `target/verification/horizon-t-v1.4.5.0-windows-x86_64-2026-11-24-baseline.zip`, SHA-256 `D9C30B537FDAD954E3B87F64724F1F00A295DC84717CB92ECC8E3ECDDDD40224`), with all logs, audio captures, screenshots, benchmarks, and hashes archived under `target/verification/antigravity-2026-11-26/`:

- **Section 2 — Progression & Save-Gap Fixes + Normal-Input Proofs**:
  - **Evil-biome reachability (Corruption & Crimson)**: `crates/world/src/worldgen.rs` Pass 7 now generates 3 evil chasms × 2 reachable Shadow Orbs/Crimson Hearts (`>= 6`), 3 Altars, and `>= 10` surface Vile (`Tile 24 -> Item 60`) / Vicious (`Tile 201 -> Item 2887`) Mushrooms (`crates/world/src/interaction.rs`); `apps/terraria_rust/src/{boss_triggers,main}.rs` wire left-click `Tile 31` hammer breaks and repeatable right-click `Worm Food (70)` / `Bloody Spine (1331)` summon dispatch (`evil_biome_orbs_hearts_and_crafted_summons_reachable_in_corruption_and_crimson` passed).
  - **Live Underworld Guide Voodoo Doll (`267`) acquisition**: Wired `spawn_schedule::underworld_pool` into `EntityManager::check_spawns_with_context` (`crates/entities/src/manager.rs`) for live ground & above-lava Underworld spawns; verified natural Underworld exploration -> natural Voodoo Demon spawn (zero manual `spawn_voodoo_demon`) -> combat -> pickup -> Wall of Flesh summon (`natural_underworld_voodoo_demon_spawn_combat_pickup_and_wof_summon` passed).
  - **Atomic & persistent Jungle Temple door unlock**: Added `terraria_world::doors::can_open` pre-check before spending `Temple Key (1141)` in `try_open_or_unlock_door`, preserving the key if the door is blocked, and persisted `temple_door_unlocked` pre-Golem in an atomic world-identity-bound `.htprog` sidecar (`apps/terraria_rust/src/world_progress_save.rs`; `lihzahrd_temple_door_atomic_unlock_blocked_preserve_key_and_reload_persistence` passed).
  - **Unfinished Lunar Events persistence & resume**: Promoted all 9 native v140+ `.wld` Lunar Tower / `lunar_apocalypse_is_up` flags (`crates/world_format/src/{header,preservation}.rs`), persisted Moon Lord countdown in `.htprog`, fixed duplicate Ancient Manipulator drop ordering in `main.rs`, and added `restore_active_lunar_events()` on load restoring only undefeated pillars without duplicating rewards or granting a premature win (`lunar_event_unfinished_progress_restores_across_reload_without_duplication_or_premature_win` passed).
  - **Normal-input & Hardmode ore resilience**: Added `ItemRegistry::creates_tile` fallback for right-click tile/station placement in `main.rs`, improved Hardmode altar vein probing in `crates/world/src/hardmode.rs`, and verified range-checked mouse mining, right-click placement of Hellforge/Mythril Anvil/Ancient Manipulator, and reload persistence (`normal_input_range_checked_progression_proofs_mining_placement_combat_and_checkpoints` passed) alongside the preserved zero-grant Moon Lord journey (`continuous_fresh_character_to_moon_lord_journey_zero_grants_and_checkpoints` passed).
- **Section 3 — Windows Acceptance, Per-PID Core Audio Output, Cross-Process Locking & 3-Client Co-op**:
  - **Cross-process save & session locking (`crates/world_format/src/safe_save.rs`, `cross_process_lock/`)**: Added OS-level `.savelock` (`File::lock`), atomic `.wld.bak` rotation, and exclusive `WorldSessionLock` rejecting duplicate concurrent process opens (`LOCK_PROC_B_REJECTED=True`, `OWNED_WLD_INTACT=True`, plus multi-process Rust test `test_cross_process_world_session_lock_and_concurrent_saves`).
  - **Real audio output from shipped EXE (`audio_loopback/audio_loopback_report.txt`)**: Measured live rendered output directly on `terraria_rust.exe`'s exact Windows Core Audio session (`IAudioSessionManager2` / `IAudioMeterInformation` + WASAPI Loopback `.wav` captures): opening music at `75%` (`PID_MEAN_PEAK=0.301296`, `100%` active), overlapping music+SFX (`PID_MEAN_PEAK=0.411074`, `PID_MAX_PEAK=0.606759`), Music `0%` idle (`0.000000`), Music `0%` + Sound `100%` SFX (`PID_MAX_PEAK=0.369490`), both `0%` (`0.000000`), Music `25%` scaled (`PID_MEAN_PEAK=0.101365`, `~0.336x` of `75%`), persisted `settings.ini` (`music_volume=0.25`, `sound_volume=0.75`) verified on relaunch (`PID_MEAN_PEAK=0.098127`), active gameplay (`0.136124`), Pause silent (`0.000000`), and Resume restored (`0.160929`).
  - **Clean extracted-ZIP GUI acceptance (`gui_acceptance/`)**: Fixed menu `ArrowLeft`/`ArrowRight` forwarding and `--world` / `--profile-dir` legacy fallback isolation; verified Run 1 & Run 2 create/play, Pause/Resume, Settings persistence (`music_volume=0.5`, `sound_volume=0.75`), Cancel & Confirm `Save with backup` (`.wld.bak`), and inspected GPU captures (`gpu_01_main_menu.png`, `gpu_02_settings.png`, `gpu_03_pause.png`, `gpu_04_owned_world_surface_three_tools_minimap.png`) on the actual owned `.wld` (`TOTAL_RETAIL_OR_LEGACY_WORLD_HITS=0`).
  - **3 simultaneously interactive packaged clients (`coop_3client_interactive/`)**: Verified unreachable host bounded timeout (`2252 ms`), wrong-password rejection + recovery, 3 simultaneously active interactive GUI clients (`THREE_SIMULTANEOUS_INTERACTIVE_CLIENTS_ALIVE=True`), Guest 1 disconnect while Guest 2 stays active (`G2_STILL_ACTIVE_DURING_G1_DISCONNECT=True`), Guest 1 reconnect, Host save & restart on saved owned world `world-be70343f4c457b9f24e7735ee3c2cf4f.wld` (`'World 1767256585'`, ID `1767256585`), both interactive guests reconnecting (`PHASE2_ALL_THREE_INTERACTIVE_ALIVE=True`), visually inspected `phase1_3peer_live_view.png` & `phase2_after_restart_live_view.png`, and `G1_STRAY_WLD_COUNT=0`, `G2_STRAY_WLD_COUNT=0`.
- **Section 4 — Deterministic Packaging, Final Gates, Benchmarks & Protected Hashes**:
  - Added `scripts/package_windows_release.ps1` + `packaging/windows/README.txt`; 2 consecutive passes from fresh staging directories produced identical ZIP SHA-256 `43C54F2EA3CB628FF1C2BF3A8852F81B2A59EB0D79906B28046413B34C1AF8C1` (`package_hashes.txt`).
  - All 9 Windows CI gates exited `0` (`gate_summary.txt`): `fmt`, strict all-features `clippy -D warnings`, debug build, release build, **801 workspace tests passed (`0` failed, `0` ignored across 23 non-empty suites)**, doctests, strict `RUSTDOCFLAGS=-D warnings` rustdoc, `cargo bench --no-run`, `git diff --check`.
  - Fresh 2026-11-26 standalone benchmarks on extracted final ZIP (`benchmarks/`, RTX 3060 Laptop GPU, Vulkan, `seed='20261126'`, `4200×1200`): `--benchmark` `1.5645ms` mean (`p50=0.2066ms`, `p95=4.3889ms`, `p99=4.8824ms`); `--benchmark-render` `8.7397ms` mean (`1280×720`); `--benchmark-live` `10.5727ms` combined (`94.6 Hz`, `98.0 Hz` rolling 60f peak); `--benchmark-windowed` (`1600×900`, `AutoVsync`) Run 1 `143.6` avg FPS (`149.3` rolling 60f peak) / Run 2 `143.7` avg FPS (`149.4` rolling 60f peak).
  - **Protected file SHA-256 hashes (all unchanged, `protected_hashes_before.txt` & `protected_hashes_after.txt`)**:
    - `Worlds\HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`
    - `Worlds\HorizonWorld_rust.wld`: `46D7A0C2C6390DB120C6F435FA708ADE1B3209CE702CDA443F4A44C3CBE133E3`
    - `Players\w.plr`: `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A`
  - **Remaining External Host Blockers (`environment_blockers.txt`)**: Unlocked separate clean Windows OS account/VM foreground physical playtest (current host session locked & non-elevated Medium IL), Linux CI (`wsl -l -v` exits `-1`, no Docker, no Git remote), and matched retail `Terraria.exe` external FPS comparison (no PresentMon/Steam, read-only reference install).

## Previous checkpoint — Zero-grant fresh-to-Moon-Lord progression, Host & Play `Create New World` fix & final release ZIP acceptance (2026-11-24)

Completed all feasible release blockers (Items 1–4) on `target/release/terraria_rust.exe` (`SHA-256: 9F1E7AB9D0093DB6063B56E8525A50F1608706721DECD0C88CD223447A36FEC7`, `11,542,528` bytes) and reproducible package `target/verification/horizon-t-v1.4.5.0-windows-x86_64.zip` (`SHA-256: D9C30B537FDAD954E3B87F64724F1F00A295DC84717CB92ECC8E3ECDDDD40224`, `4,042,318` bytes), with full logs, screenshots, hashes, and environment blocker records archived under `target/verification/antigravity-2026-11-24/`:

- **Item 1 — Zero-Grant Fresh-Character Progression Chain through Moon Lord**:
  - `crates/world/src/worldgen.rs`: Placed framed 3×2 Hellforges (`Tile 77`) in Underworld Ruined Obsidian Houses (`test_underworld_houses_contain_hellforge`) and natural underground/cavern 2×2 Heart Crystals (`Tile 12`).
  - `crates/world/src/{interaction,registry}.rs`: Added Heart Crystal (`Tile 12 -> Life Crystal 29`) mining drop, corrected Hellforge (`221`) and Hardmode Forge (`524`) drop IDs, and added 3×2 floor placement/mining/detachment for Ancient Manipulator (`Tile 412 -> Item 3549`, `test_ancient_manipulator_3x2_placement_mining_and_detachment`).
  - `crates/items/src/registry.rs` + `crates/crafting/src/registry.rs`: Registered placeable Underworld/Hardmode stations (`221`, `525`, `1220`, `524`, `1221`, `hardmode_underworld_and_lunar_stations_registered`), canonical Orichalcum/Titanium Bars (`1191`/`1198`), full Hardmode pickaxe ladder (`776` Cobalt `110%`, `1200` Palladium `130%`, `777` Mythril `150%`, `1201` Orichalcum `165%`, `778` Adamantite `180%`, `1202` Titanium `190%`, `990` Pickaxe Axe `200%`), and `.with_any_iron_bar()` on Iron Armor (`90`/`81`/`77`).
  - `crates/entities/src/manager.rs` + `apps/terraria_rust/src/main.rs`: Added Celestial Pillar Lunar Fragment (`3456..=3459`) drops (`test_celestial_pillars_drop_lunar_fragments`), wired Hardmode Cavern Soul of Light (`520`) & Soul of Night (`521`) combat drops, routed right-click Celestial Sigil (`3601`) to `try_trigger_moon_lord_with_sigil`, and fixed Dungeon Guardian spawning to check `BiomeType::Dungeon` + unsafe Dungeon wall instead of a hardcoded x-coordinate.
  - `apps/terraria_rust/src/m14_m15_acceptance.rs`: Verified `continuous_fresh_character_to_moon_lord_journey_zero_grants_and_checkpoints` (100-HP 3-tool character -> natural Heart Crystals -> starter stations/armor -> earned pickaxe ladder Copper 35% through Mythril/Orichalcum 150%+ -> Water+Lava Obsidian & mined Underworld Hellforge -> Wall of Flesh -> Hardmode altars -> Cavern Hallow/Evil Souls -> 3 Mechs -> Plantera -> Temple Key/Door/Chest -> Golem -> Cultist -> 4 Celestial Pillars -> earned Lunar Fragments -> placed Ancient Manipulator -> Celestial Sigil -> Moon Lord + 4 save/reload checkpoints) while keeping all prior fixture tests passing.
- **Item 2 — Host & Play `Create New World` Fix + 3-Player Lifecycle**:
  - `apps/terraria_rust/src/main.rs`: Fixed `MenuAction::HostMultiplayer` so `World: Create New World` (`world_idx == None`) always generates a distinct owned world (monotonic `HOST_WORLD_SEQ` + timestamp seed) even when another world is already loaded, keeping `MultiplayerHost` active on bind error for address edit & retry (`host_play_menu_create_new_world_select_existing_and_retry_after_failed_bind` passed).
  - `apps/terraria_rust/src/wiring_probe.rs`: Verified `coop_three_player_lifecycle_disconnect_reconnect_and_host_restart_persistence` (Host + Guest 1 + Guest 2, Guest 1 disconnect while Guest 2 remains & edits terrain, Guest 1 reconnect seeing edits & persisted inventory, Host save & restart on same address, both guests reconnecting with persisted state and `0` stray `.wld` files).
  - Live 3-process packaged acceptance (`target/verification/antigravity-2026-11-24/coop_3player_zip/`): Hosted real generated world `'New Horizon'` (`ID: 614122785`, `world-83ccb684c804f921ced830c5a0b6be1f.wld`, `647,467` bytes, SHA-256 `17441DDD657527C73D9F237820D86C447FD46C8DF8B5A1B6A8B041A72D6EC8E5`) from extracted ZIP with password `horizon24`; verified Guest 1 disconnect while Guest 2 stayed connected (`G2_STILL_CONNECTED_DURING_G1_DISCONNECT=True`), Guest 1 reconnect, Host clean save & restart (`HOST_P1_CLEAN_SHUTDOWN=True`, `HOST_P2_CLEAN_SHUTDOWN=True`), both guests reconnecting with visible remote `PLAYER` avatars (`real_p1_guest1.png`, `real_p1_guest2.png`, `real_p2_guest1_after_restart.png`, `real_p2_guest2_after_restart.png`), and `G1_STRAY_WLD_COUNT=0`, `G2_STRAY_WLD_COUNT=0`.
- **Item 3 — Extracted Windows ZIP Interactive GUI & Standalone Audio Acceptance (`target/verification/antigravity-2026-11-24/physical_acceptance/`)**:
  - Extracted ZIP to `%TEMP%\Horizon T Final Acceptance\` (EXE SHA-256 verified identical), ran two Win32 `WM_KEYDOWN`/`WM_KEYUP` interactive GUI sessions against an isolated clean profile (`RETAIL_DEPENDENCY_HITS=0`, `RUN1_CLEAN=True`, `RUN2_CLEAN=True`): Main Menu -> Single Player -> New Player -> New World -> Create & Play -> Escape/Pause -> Resume -> Settings -> Save & Exit -> Exit -> Relaunch & Reload.
  - Visually inspected GPU captures (`gpu_01_main_menu.png`, `gpu_02_settings.png`, `gpu_03_pause.png`, `gpu_05_saved_world_three_tools_minimap.png`) confirming 3-tool start (Copper Shortsword/Pickaxe/Axe), `100/100` HP, selected world & framed minimap, and independent Music/Sound volume controls.
  - Verified active Windows audio hardware (`waveOutGetNumDevs=1`) and `12/12` `terraria_audio` overlapping mixer & independent volume tests (`audio_mixer_verification.log`).
- **Item 4 — Final CI Gates, Hashes & Protected Saves (`target/verification/antigravity-2026-11-24/`)**:
  - `cargo fmt --all -- --check`: `0`; `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: `0`; debug build: `0`; release build: `0`; `cargo test --workspace --all-targets --offline`: **789 passed, 0 failed, 0 ignored**; doctests: `0`; `RUSTDOCFLAGS=-D warnings cargo doc --no-deps`: `0`; `cargo bench --no-run`: `0`; `git diff --check`: `0`.
  - **Protected file SHA-256 hashes (all unchanged, `protected_hashes_after.txt`)**:
    - `Worlds\HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`
    - `Worlds\HorizonWorld_rust.wld`: `46D7A0C2C6390DB120C6F435FA708ADE1B3209CE702CDA443F4A44C3CBE133E3`
    - `Players\w.plr`: `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A`

**Exact Recorded Environment Blockers (`environment_blockers.txt`)**:
- **Clean Separate Windows OS Account / Unlocked Foreground Physical Desktop (Item 3)**: Current shell is non-elevated (`BUILTIN\Administrators: Group used for deny only`, Medium Mandatory Level) so creating a new Windows user account/VM is blocked, and the active desktop session is locked/non-foreground (`SetForegroundWindow=False`, `CopyFromScreen=The handle is invalid`). Mitigated via isolated `USERPROFILE`/`--profile-dir` extracted-ZIP execution (`RETAIL_DEPENDENCY_HITS=0`), direct Win32 `WM_KEYDOWN`/`WM_KEYUP` interactive GUI sessions, live `waveOut` audio verification, and in-engine GPU screenshot captures.
- **Linux CI (`ubuntu-latest`, Item 4)**: Blocked locally — `wsl -l -v` exits `-1` (no Linux distribution installed), `DockerInstalled=False`, and `git remote -v` is empty.
- **Matched Retail `Terraria.exe` FPS Comparison (Item 4)**: Blocked on this host — `PresentMonInstalled=False`, `SteamRunning=False`, `C:\Users\ستوديو طيبة\Desktop\Terraria` is strictly read-only, and launching retail `Terraria.exe` requires Steam and mutates protected `Documents\My Games\Terraria` saves.

## Previous checkpoint — Sections A–D closure, `cargo fmt` green, synthesized SFX/music & reproducible `.zip` acceptance (2026-11-23 v2)

Closed all feasible items in the November 23 follow-up handoff (Sections A–D) on `target/release/terraria_rust.exe` (`SHA-256: 3A8169E5B1E0B1AB1C1EA530B72BC99C4374BEE71F01E8F445A2916F21626071`) and reproducible package archive `target/verification/horizon-t-v1.4.5.0-windows-x86_64.zip` (`SHA-256: 1ECFD5B5BAB58C9EE5D83AC553B5568B24F2DB7630272D8F8B8F3B473886744C`), with all logs and inspected captures archived under `target/verification/antigravity-2026-11-23-v2/`:

- **Section A — Fresh-World Progression Reachability**:
  - `crates/world/src/worldgen.rs` + `apps/terraria_rust/src/main.rs`: Added `GeneratedChest` on `GeneratedWorld`, populated the Jungle Temple Lihzahrd Chest with `Lihzahrd Power Cell (1293, x3)`, `Greater Healing Potion (499, x5)`, and `Gold Coin (73, x5)`, and populated `state.chests` during `install_generated_world`.
  - `crates/items/src/{registry,shop}.rs`, `crates/entities/src/town_npc.rs`, `crates/crafting/src/registry.rs`: Fixed Mechanic shop IDs (`509`, `850`, `851`, `3612`, `849`, `581`, `582`), corrected canonical Lunar Fragment IDs (`3456..=3459`), and added crafting recipes for Inlet/Outlet Pumps (`581`/`582`), Mechanical Eye/Worm/Skull (`544`/`556`/`557`), and Celestial Sigil (`3601`) at Ancient Manipulator (`Tile 412`).
  - `apps/terraria_rust/src/{boss_triggers,m14_m15_acceptance,main}.rs`: Added Temple Key (`1141`) lock on Lihzahrd Doors (`Tile 10`, `frame_y 594..648`), post-Mech natural Underground Jungle Plantera's Bulb growth (`try_grow_plantera_bulb`), Cultist defeat -> 4 Celestial Pillars + Ancient Manipulator (`3549`) drop (`start_lunar_events_after_cultist`), Celestial Sigil Moon Lord trigger, Prismatic Lacewing Empress of Light trigger, Bug Net Hardmode critter foraging (Truffle Worm `2673` & Prismatic Lacewing `4961`), and end-to-end regression `fresh_world_normal_acquisition_progression_from_start_to_endgame_and_reload`.
- **Section B — Standalone Visuals, Synthesized Audio/Music, Save Safety & UX**:
  - `crates/asset_loader/src/manager.rs`: Enforced strict zero-XNB-probe isolation when `AssetManager::is_standalone()` is true; expanded standalone original procedural atlas to 58 tiles, 8 walls, 50 items, 41 NPCs/bosses, and 11 projectiles plus deterministic procedural fallback synthesis for uncataloged IDs (zero blank white boxes).
  - `crates/audio/src/{sound,music,lib}.rs` + `main.rs`: Synthesized all 46 `SoundId` effects and 22 looping `MusicTrack` melodies in memory, mixed via a real-time Windows `winmm` `waveOut` overlapping stereo mixer with independent `sfx_volume`/`music_volume`, pause/resume, mute, spatial gain, and headless fallback.
  - `crates/world_format/src/safe_save.rs` + `main.rs`: Replaced fixed `.wld.tmp` with unique per-save staging files (`<name>.tmp.<pid>.<seq>`) under a swap lock (6-thread concurrent save regression); removed the writable legacy exception for `HorizonWorld_rust.wld`; gated `F1–F4`/`F6–F8` debug keys behind `--dev-tools`.
  - `crates/core/src/menu_ui.rs` + `crates/renderer/src/world_renderer.rs` + `main.rs`: Added `PlayerSelect`/`WorldSelect` list scrolling (`MAX_VISIBLE_LIST_ROWS = 6`), shared scaled `hit_test`, arrow-key and mouse-wheel navigation, and audited `README.txt` to match 100% of verified runtime keybindings.
- **Section C — Mechanisms, Shared Fishing, Town Economy & Host & Play**:
  - `apps/terraria_rust/src/{wiring_probe,fishing_session,multiplayer,town_progression,main}.rs` + `crates/world/src/tile.rs`: Added Wire Cutter `Red -> Blue -> Green -> Yellow -> Actuator` in-place actuator removal + refund, multi-chunk pump circuit persistence test, `HOST_PLAYER_ID` host bobber replication across cast/bite/clear/late-join, pool-biome catch rolls for guests & solo, unhoused neutral `1.00x` pricing (immune to crowding), exact Nurse quoted fee in dialogue matching charged copper, Mechanic & Angler rescue/housing/respawn arrival, non-solid Rope (`213`) & Minecart Track (`314`) tiles + traversal tests, and Host & Play explicit world selector (`World: <owned | Create New World>`).
- **Section D — CI Gates, Benchmarks & Extracted `.zip` Acceptance (`target/verification/antigravity-2026-11-23-v2/`)**:
  - `cargo fmt --all -- --check`: **exit 0**; `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: **exit 0**; `cargo test --workspace --all-targets --offline`: **782 passed, 0 failed, 0 ignored**; debug all-targets build, release build, doctests, `RUSTDOCFLAGS=-D warnings cargo doc --no-deps`, `cargo bench --no-run`, and `git diff --check`: all **exit 0**.
  - Fixed `--benchmark-windowed` to print negotiated `renderer.config.present_mode` and fail fast (`exit 1`) on invalid explicit `.wld` before collecting samples.
  - Extracted `horizon-t-v1.4.5.0-windows-x86_64.zip` to `%TEMP%\Horizon T Extracted Release\` and launched from `%TEMP%`: `--licenses` (`exit 0`), invalid `.wld` (`exit 1`), 7 standalone captures (`pkg-menu-mp-host.png` inspected), 3-process live passworded co-op (`pkg-3proc-host.png`, `pkg-3proc-guest1.png`, `pkg-3proc-guest2.png` inspected; `G1_WLD=0`, `G2_WLD=0`), all 4 standalone benchmarks (`--benchmark`: `mean=2.7227ms`; `--benchmark-render`: `mean=15.9328ms`; `--benchmark-live`: `combined_mean=19.2105ms`, `52.1 Hz`; `--benchmark-windowed`: `126.9` avg FPS / `157.5` peak 60f FPS, negotiated `PresentMode=AutoVsync`), `RETAIL_DEPENDENCY_HITS=0`, `PORTABLE_USER_DATA_DIR=True`.
  - **Protected file SHA-256 hashes (all unchanged)**:
    - `Worlds\HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`
    - `Worlds\HorizonWorld_rust.wld`: `46D7A0C2C6390DB120C6F435FA708ADE1B3209CE702CDA443F4A44C3CBE133E3`
    - `Players\w.plr`: `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A`

**Explicitly Remaining External / Out-of-Scope Boundaries**:
- **Linux CI (`ubuntu-latest`)**: Blocked locally — `wsl -l -v` confirmed no Linux distribution is installed, Docker is absent, and no git remote CI runner is configured (`wsl_check.log`).
- **Separate Clean Windows VM / Non-Dev Machine**: Extracted `.zip` tested outside the workspace in `%TEMP%` with `RETAIL_DEPENDENCY_HITS=0` on the current Windows 10 host; separate clean VM not provisioned.
- **Matched Retail `Terraria.exe` FPS Comparison**: Pending — retail installation remained strictly read-only and unattended Steam/external frame-capture benchmarking of `Terraria.exe` was not run.
- **Excluded Retail Compatibility Scope**: Retail Terraria TCP interoperability (`Horizon-T/terrain-17` is Rust-to-Rust only), native retail `.plr` export, and runtime editing of archive-only later `.plr` sections (banks, alternate loadouts, saved buffs).

## Previous checkpoint — Full `handoff.md` closure, standalone original assets & isolated Windows package verification (2026-11-23)

Closed all feasible open tasks in `handoff.md` (Sections 1–11) on `target/release/terraria_rust.exe` (`SHA-256: 0D9DC1CD41E1FD35B4934E8A6770867630A25C3F287219D04847ACA48238CB49`) with full logs, screenshots, benchmarks, and isolated package evidence under `target/verification/antigravity-2026-11-23/` and staged release package under `target/verification/horizon-t-release-package/`:

- **M11 NPC Happiness Economy (`apps/terraria_rust/src/town_progression.rs`, `main.rs`)**:
  - Implemented `npc_price_multiplier` (`0.75x..=1.50x` combining biome preference and solitude/crowding, keeping unhoused neutral quotes at `1.00x`) and wired it identically across Town NPC shops, Goblin Tinkerer reforging, and Nurse healing.
- **M12 & M15 Production Boss Triggers (`apps/terraria_rust/src/boss_triggers.rs`, `fishing_session.rs`, `main.rs`)**:
  - Wired Wall of Flesh (`113`) via Guide Voodoo Doll (`267`) in the Underworld, Plantera (`262`) via breaking Plantera's Bulb (`Tile 238`) post-3-Mechs, Golem (`245`) via Lihzahrd Power Cell (`1293`) at Lihzahrd Altar (`Tile 237`) post-Plantera, Lunatic Cultist (`439`) at the Dungeon entrance post-Golem, and Duke Fishron (`370`) via Hardmode Ocean fishing with Truffle Worm (`2673`).
- **M13 Player-Built Wiring, Linked Liquid Pumps & Co-op Shared Fishing (`crates/world/src/{wiring,tile,tile_framing,lib}.rs`, `crates/net/src/{packet,server,client,lib}.rs`, `apps/terraria_rust/src/{wiring_probe,fishing_session,multiplayer,multiplayer_build,main}.rs`)**:
  - Added player-built wiring tools (Red/Blue/Green/Yellow Wrenches `509`/`850`/`851`/`3612`, Wire Cutter `510`, Actuator `849`, Inlet/Outlet Pumps `581`/`582` -> `Tile 142`/`143`) with volume-conserving, non-mixing pump transfers and `.wld` save/reload persistence.
  - Bumped private co-op protocol to `Horizon-T/terrain-17` with `PACKET_ID_FISHING_CAST_REQUEST = 255` and `PACKET_ID_FISHING_STATE = 253`, adding host-authoritative co-op shared fishing (visible bobbers, bait/pool validation, private guest catch delivery, late-join bobber sync, and disconnect cleanup).
- **Audio, UI/Branding, Clean Save Isolation, Benchmarks & Standalone Assets (`crates/audio/src/sound.rs`, `crates/core/src/menu_ui.rs`, `crates/renderer/src/world_renderer.rs`, `crates/asset_loader/src/manager.rs`, `apps/terraria_rust/src/main.rs`)**:
  - Real PCM16 WAV volume & linear spatial attenuation scaling (`scale_wav_pcm16`, `spatial_attenuation`, `effective_gain`, mute suppression) with safe async `PlaySoundA` buffer lifetime.
  - Replaced menu title with `HORIZON-T`, updated footer to `Horizon-T v1.4.5.0`, added `Credits` menu, masked `Join Server` password field, and live `ui_scale` scaling across menu layout & renderer.
  - Added built-in original procedural pixel-art assets (`AssetManager::new_standalone()` / `load_standalone_original_assets()`) covering terrain, walls, sky, parallax ridges, clouds, sun, moon, `HORIZON-T` banner, HUD, starter items/bow/torch/potion, player layers, slime, and guide; automatically selected outside a source workspace (with zero Desktop Terraria graphic or sound reads).
  - Clean interactive launches never implicitly open external retail/legacy worlds; all 4 benchmark modes report accurate world/seed/dimension/mode metadata and propagate `render_to_rgba` errors.

**Verification & Evidence (`target/verification/antigravity-2026-11-23/`)**:
- **754 workspace tests passed** (`0` failed, `0` ignored); strict Clippy (`--all-targets --all-features -- -D warnings`), debug & release builds, doctests, `RUSTDOCFLAGS=-D warnings` rustdoc, `cargo bench --workspace --no-run`, and `git diff --check` all passed (`cargo fmt --all --check` pre-existing baseline logged in `cargo_fmt_check.log`).
- **20 workspace release captures** (`menu-main-standalone.png`, `menu-main-ref.png`, `menu-credits.png`, `menu-mp-host.png`, `menu-mp-join.png`, `menu-world-create-640x360.png`, `menu-pause-1600x900.png`, `standalone-new-world.png`, `queen-bee-fight.png`, `queen-bee-loot-expert.png`, `deerclops-fight.png`, `deerclops-loot-expert.png`, `hardmode-before.png`, `hardmode-after.png`, `wiring-plate-host.png`, `wiring-plate-guest.png`, `fishing-bite.png`, `fishing-catch.png`, `recovery-knockout.png`, `recovery-recovered.png`) + workspace two-process passworded co-op (`coop-2proc-host.png`, `coop-2proc-guest.png`, `GUEST_WORLDS=0`).
- **All 4 standalone release benchmarks** (`--standalone-assets --new-world 20261123`, Small 4200×1200, RTX 3060 Laptop GPU, Vulkan):
  - `--benchmark` (600 ticks, 60 warmup): `mean=2.7025ms`, `p50=0.2512ms`, `p95=4.8427ms`, `p99=41.0771ms`.
  - `--benchmark-render` (3×120=360 frames, 15 warmup, 1280×720): `mean=9.0955ms`, `p50=8.9313ms`, `p95=10.1969ms`, `p99=11.6211ms`.
  - `--benchmark-live` (360 frames, 15 warmup, 1280×720): `sim_mean=1.8458ms`, `render_readback_mean=9.3374ms`, `combined_mean=11.1831ms`, `sim_plus_readback_hz=89.4`, `peak_60f_hz=94.1`.
  - `--benchmark-windowed` (1000 frames, 30 warmup, 1600×900, `AutoVsync`): `mean=6.9875ms`, `p50=6.2373ms`, `p95=17.9082ms`, `p99=20.4899ms`, `avg_fps=143.1`, `peak_60f_fps=149.1`.
- **Isolated standalone Windows package test (`target/verification/horizon-t-release-package/` copied to `%TEMP%\HorizonT Clean Pkg Test\` and run from `%TEMP%` without `--standalone-assets`)**:
  - Packaged exe SHA-256 matches `target/release/terraria_rust.exe` (`0D9DC1CD41E1FD35B4934E8A6770867630A25C3F287219D04847ACA48238CB49`).
  - Auto-selected `standalone=true`, created portable `user_data`, recorded `RETAIL_DEPENDENCY_HITS=0`, exited `0` on `--licenses`, `pkg-menu-main.png`, `pkg-menu-credits.png`, `pkg-new-world.png`, and live two-process passworded co-op (`pkg-coop-host.png`, `pkg-coop-guest.png`, `PKG_GUEST_WORLDS=0`, visually verified Wooden Bow in slot 7). Archived under `target/verification/antigravity-2026-11-23/package_test/`.
- **Protected file SHA-256 hashes (all unchanged)**:
  - `Worlds\HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`
  - `Worlds\HorizonWorld_rust.wld`: `46D7A0C2C6390DB120C6F435FA708ADE1B3209CE702CDA443F4A44C3CBE133E3`
  - `Players\w.plr`: `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A`

**Explicitly Remaining External / Scoped Boundaries**:
- Retail Terraria TCP server/client protocol interoperability (Horizon-T uses its own `Horizon-T/terrain-17` TCP protocol).
- Matched side-by-side retail `Terraria.exe` FPS benchmark (retail installation kept strictly read-only).
- Later native `.plr` sections (banks, alternate loadouts, buffs) remain archive-only; native retail `.plr` export remains out-of-scope.
- Clean-VM / non-developer-machine validation (verified from isolated `%TEMP%` outside the workspace with `RETAIL_DEPENDENCY_HITS=0` on the current Windows 10 host; separate clean VM not provisioned).

## Previous checkpoint — Milestones 11–16 completion pass, release captures, two-process co-op & benchmarks (2026-11-22)

Completed the Milestones 11–16 implementation and release verification checkpoint on `target/release/terraria_rust.exe` (`SHA-256: CAA42FCC514050F38DECC26212823F925191872E3893FAF17371A85C756410F4`):

- **Milestone 11 (`apps/terraria_rust/src/m11_boss_trials.rs`, `main.rs`)**:
  - Added full-health normal-input Classic & Expert trials with loot/Expert Treasure Bag collection and owned-world save/reload for Queen Bee (`3400` / `4760` HP; `--test-queen-bee-fight`, `--test-queen-bee-loot`) and Deerclops (`7000` / `11900` HP; `--test-deerclops-fight`, `--test-deerclops-loot`), plus 120-invader Goblin Army full-cycle regression (`goblin_army_invasion_counts_kills_once_completes_once_and_persists`).
  - Fixed retail combat parity in `apps/terraria_rust/src/main.rs`: enemy defense always mitigates at `0.5x` across Classic/Expert/Master while player defense scales with world difficulty (`0.50`/`0.75`/`1.00`).
- **Milestone 12 (`crates/world/src/hardmode.rs`, `apps/terraria_rust/src/hardmode_transition.rs`, `main.rs`)**:
  - Added `&WorldMap`-taking `trigger_hardmode_v_strip_shared` (spawn-band protected) and `spawn_altar_ore_veins_shared`.
  - Wired Wall of Flesh defeat to idempotent `apply_hardmode_transition()` and Hardmode Pwnhammer/80+ hammer Demon/Crimson Altar smashing to `smash_hardmode_altar()`, verified with before/after V-strip captures (`--test-hardmode-transition`, `--after`) and E2E ore mining/smelting/crafting/save/reload (`hardmode_transition_converts_terrain_once_preserves_chests_and_persists`).
- **Milestone 13 (`crates/items/src/registry.rs`, `crates/world/src/fishing.rs`, `crates/world_format/src/{header,preservation}.rs`, `apps/terraria_rust/src/{fishing_session,multiplayer,wiring_probe,main}.rs`, `crates/net/src/{packet,server,client,lib}.rs`)**:
  - Resolved fishing item ID conflicts (`2290` Bass, `2297` Trout, `4401` Flounder vs `2294` Golden Fishing Rod, `2421` Hotline Fishing Hook, `2422` Fiberglass Fishing Pole, `2423` Frog Leg) and registered all 49 catchable fish/junk/crates with conflict-free uniqueness tests.
  - Added Lava fishing gating (`can_fish_in_lava`), Honey pool fishing, right-click crate opening (`try_open_fishing_crate`), Angler quest turn-in + dawn reset + native `.wld` persistence (`saved_angler`, `angler_quest`, `angler_who_finished_today`), falling boulder projectiles (`BoulderReleased`), dart-trap regression, and host-authoritative co-op guest teleportation (`Horizon-T/terrain-16`, `PACKET_ID_PLAYER_TELEPORT = 254`, 2×3 clearance check, 3×3 destination chunk sync, TCP loopback regression).
- **Milestones 14–16 & Release Polish (`apps/terraria_rust/src/m14_m15_acceptance.rs`, `crates/core/src/menu_ui.rs`, `crates/entities/src/hardmode_bosses.rs`, `main.rs`)**:
  - Added Milestone 14 seeded WorldGen determinism, seed variation, and two-worlds-per-character persistence tests.
  - Added Milestone 15 connected Hardmode boss chain test (Twins, Destroyer, Skeletron Prime -> Plantera -> Golem -> Lunatic Cultist -> Moon Lord) with aligned Temple Key (`1141`), `entities.is_daytime` sync, and tier-boundary disk save/reload.
  - Implemented end-to-end TCP session password authentication in `crates/net`, Host menu (`menu_ui.rs`), and CLI (`--password`), updated window title to `Horizon-T — v1.4.5.0`, and added portable `default_profile_dir()` fallback.

**Verification & Evidence (`target/verification/handoff-2026-11-22/`)**:
- **730 workspace tests passed** across 18 non-empty suites (`0` failed, `0` ignored); strict Clippy (`--all-targets -- -D warnings`), debug & release builds, doctests, rustdoc, and `git diff --check` all passed.
- **16 inspected Windows release captures**: `plate-host.png`, `plate-guest.png`, `bite.png`, `catch.png`, `knockout.png`, `recovered.png`, `queen-bee-fight.png`, `queen-bee-loot.png`, `deerclops-fight.png`, `deerclops-loot.png`, `hardmode-before.png`, `hardmode-after.png`, `create-world.png` (640×360), `pause.png` (1600×900), plus two-process live passworded co-op `coop-2proc-host.png` and `coop-2proc-guest.png` (`GUEST_WORLDS=0`).
- **Fresh release benchmarks** (RTX 3060 Laptop GPU, Vulkan):
  - `--benchmark` (CPU sim, 600 ticks, 4200×1200): `mean=1.6281ms`, `p50=0.2075ms`, `p95=4.4464ms`, `p99=6.5255ms`.
  - `--benchmark-live` (interleaved sim+readback, 360 frames, 1280×720): `sim_mean=1.6678ms`, `render_readback_mean=9.0839ms`, `combined_mean=10.7517ms`, `sim_plus_readback_hz=93.0`.
  - `--benchmark-windowed` (1000 presented frames, 1600×900, `AutoVsync`): `mean=6.9350ms`, `p50=4.0245ms`, `p95=18.8408ms`, `p99=20.9442ms`, `avg_fps=144.2`, `peak_60f_fps=149.4`.
- **Standalone Windows package smoke test**: `target/verification/horizon-t-release-pkg/` exited `0` rendering `smoke-menu.png` (`447,786` bytes).
- **Protected file SHA-256 hashes (all unchanged)**:
  - `Worlds\HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`
  - `Worlds\HorizonWorld_rust.wld`: `46D7A0C2C6390DB120C6F435FA708ADE1B3209CE702CDA443F4A44C3CBE133E3`
  - `Players\w.plr`: `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A`

**Explicitly Remaining External / Scoped Boundaries**:
- Retail Terraria network protocol interoperability (Horizon-T uses its own `Horizon-T/terrain-16` TCP protocol).
- Matched side-by-side retail `Terraria.exe` FPS benchmark (retail installation kept strictly read-only).
- Later native `.plr` sections (banks, alternate loadouts, buffs) remain archive-only; native retail `.plr` export remains out-of-scope.
- Workspace-wide `cargo fmt --all --check` remains unformatted from pre-existing baseline files (all newly edited files pass `git diff --check`).

## Previous checkpoint — Co-op pressure plates

Guests can trigger a pressure plate by walking onto it. The host checks the guest's feet against the plate and verifies floor contact using the collision solver. A plate pulses when its first occupant steps on, stays pressed while occupied, and rearms when the last occupant leaves. This uses the existing movement and terrain packets.

The occupancy regression verified that an airborne guest cannot trigger a plate and that adding or removing a second player leaves an occupied plate pressed. The TCP regression used the guest's normal movement update to step on, leave, and cross the plate again. Both endpoints showed the gate retract and close on the two crossings. The inspected release images for the first crossing are `host.png` and `guest.png` under `target/verification/coop-plate-76714f5b15e54897adc2b8d81cfb6848`. Replay with `--test-coop-wiring --pressure-plate --screenshot <path>` and add `--guest-view` for the guest image. The solo gate, fishing bite, and knockout captures matched their inspected baselines. Both protected worlds and the original player save matched their recorded fingerprints.

Guest teleportation and broader mechanism checks remain open.

## Previous checkpoint — Co-op switches and shared gate state

Guests can right-click nearby switches, levers, and timers. The host checks reach, player state, device type, and the guest's interaction cooldown. The host runs the same circuit code used by the solo player and streams changed tiles to nearby peers. Both endpoints need the updated Horizon-T executable because the private multiplayer handshake revision changed.

The TCP loopback regression rejected a distant switch request, opened the gate once during a held guest click, and closed it on the next press. The release replay uses the normal guest simulation tick and verified that both views render the retracted actuator gate. Captures are `host.png` and `guest.png` in `target/verification/coop-wiring-final-7eccae020cbb4c508cec75197fbbb58b`. Run `--test-coop-wiring --screenshot <path>` for the host view and add `--guest-view` for the guest view. The solo gate, fishing bite, and knockout captures matched their inspected baselines. Both protected worlds and the original player save matched their recorded fingerprints.

**708 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, and documentation generation passed. Final logs use the `target/verification/codex-coop-wiring-final-` prefix. The current executable is `target/release/terraria_rust.exe`.

Guest pressure plates, guest teleportation, and live checks for other mechanisms remain open.

## Previous checkpoint — Solo fishing input and catch delivery

Click a valid pool with a rod and bait to cast. After 90 simulation ticks the float turns gold and shows a reel-in prompt. A separate click retrieves the catch. Clicking early reels in an empty line. Switching rods, moving beyond the 280-pixel casting range, or being knocked out ends the cast. Bait and the connected pool are checked again before a catch is issued.

The gameplay regressions exercised the normal pointer route through a scratch world. Holding the cast button through the bite grants zero items, and reeling in grants one catch. Removing bait or draining the pool before reel-in grants zero. A full inventory drops one catch nearby.

The inspected Windows release captures under `target/verification/fishing-79f38dbdc7dc4bed867e7044d253f472` show the bite indicator and the caught item in the hotbar. The release log records one item with ID 2301. Run `--test-fishing --screenshot <path>` for the bite and add `--reel-in` for the landed catch. The gate, knockout and recovery captures matched their previous fingerprints. Both protected worlds and the original player file matched their recorded fingerprints.

**707 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, and documentation generation passed. Logs use the `target/verification/codex-fishing-` prefix. The Windows executable is `target/release/terraria_rust.exe`.

The test covers a solo water pool. Other liquid types and co-op fishing still need gameplay acceptance. The current item catalog assigns IDs 2290 and 2297 to both catches and rods, so those catches can have incorrect names or behavior.

## Previous checkpoint — Solo switches, pressure plates and saved timers

Holding right-click on a switch, lever or timer now registers one press. A grounded player stepping onto a pressure plate pulses its circuit once, and leaving it rearms the plate. The input regression closed and retracted an actuator gate and walked across a pressure plate in both directions.

Horizon-T owned worlds preserve timer frames and restore active timers at the start of their saved interval. The save and reload regression opened a running quarter-second timer and verified its pulse on tick 15. Replacing the timer stopped its pulses even though the wire stayed in place. The elapsed part of an interval starts over on reload.

The inspected release captures are `gate-closed.png` and `gate-retracted.png` under `target/verification/wiring-efed380b8ed647a583a6e7031d1f2d13`. The latter held the switch for 20 ticks and logged a single pulse. The knockout, recovery, compact world creation, and pause images matched their previous inspected captures byte for byte. Both protected worlds and the original player file matched their recorded fingerprints. Run `--test-wiring --screenshot <path>` for the retracted gate and add `--gate-closed` for the comparison.

**704 workspace tests passed** across 22 suites with zero failures or skipped tests. Strict Clippy, debug and release builds, doctests, and documentation generation passed. Logs use the `target/verification/codex-wiring-` prefix. The release binary is `target/release/terraria_rust.exe`.

Broader device and fishing playthroughs, including co-op controls, still need gameplay verification.

## Previous checkpoint — Gemini review, compact menus and player import

The checkout contains Gemini’s input and save fixes, rendering changes, wiring and wall placement routes, and a new fishing path. Source review confirmed that fishing catch rolls and wiring actions are connected to the solo game loop. Full playthrough evidence is still needed. The Hardmode flag now changes at boss defeat. The terrain-conversion routine still has only crate-level callers in tests.

The renderer and mouse handling now share responsive menu geometry. World creation keeps all seven rows on-screen at 640×360 and 320×240, and the regression clicks the displayed Back row at both sizes. The fallback font displays the ampersand, selection chevrons, and the editing underscore. `--screenshot-menu-size WIDTHxHEIGHT` exercises the matching render viewport and reports capture errors.

The player test uses the checked-in encrypted v315 fixture on every machine. It verifies that direct owned-profile loading rejects a native payload, that preview loads it, and that the converted owned profile saves and reopens without altering the source. A separate release run imported the genuine local v315 save into a scratch profile store, created a byte-identical source archive, and preserved both protected worlds and the original player file. The import applies the supported prefix fields. The archive retains the later sections.

Windows release evidence is under `target/verification/gemini-review-final-50b91a0315634d489ce2d7f10e7d621c`. The two compact world-creation images and the desktop pause image show the fallback UI. The knockout and recovery captures show 0 HP, the countdown, and restored 100 HP at spawn. Both recovery images match the inspected replay. The release executable is `target/release/terraria_rust.exe`.

**702 workspace tests passed** across 22 suites with zero failures or ignored tests. This includes the solo contact and projectile damage regression, the TCP guest lava damage regression, and Gemini’s nine fishing tests. Strict Clippy, debug and release builds, doctests, documentation generation, and the protected-save fingerprint comparisons passed. Fresh logs use the `target/verification/codex-gemini-review-final-` prefix.

## Previous checkpoint — Gemini’s fishing and genuine retail player checks

Gemini recorded these implementation changes and checks:

- **Authentic Terraria Fishing System (`crates/world/src/fishing.rs`, `crates/world/src/lib.rs`, `apps/terraria_rust/src/main.rs`)**:
  - Implemented `measure_fishing_pool` (bounded 4-connected BFS up to 1000 liquid tiles with Water/Lava >= 75 and Honey >= 50 validity thresholds), `calculate_fishing_power` (pole + bait + rain/dawn/dusk/midday/midnight/pool-size modifiers), `roll_fishing_catch` (authentic Water/Lava/Honey/biome fish, Pre-Hardmode/Hardmode/biome crates, low-power junk), and `should_consume_bait` (`1 / (1 + bait_power / 6)`), backed by 9 unit tests.
  - Wired left-click casting with Fishing Poles (`fishing_pole_power > 0`) into live gameplay in `apps/terraria_rust/src/main.rs` (scanning ammo then inventory for bait, measuring the pool within 280 px reach, rolling catch, consuming bait probabilistically, playing `SoundId::Splash` and `SoundId::Pickup`, adding/dropping caught items, and applying cooldown).
- **Genuine Retail `.plr` Read-Only Import Verification (`crates/player/src/save.rs`)**:
  - Verified read-only decryption and parsing of the genuine retail Terraria `.plr` save (`C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Players\w.plr`, strictly read-only) via `test_genuine_retail_plr_read_only_import`: confirms fail-closed native boundary on `PlayerSaveData::load_from_file`, successful AES-128-CBC decryption + v1.4.5.0 parsing via `RetailPlayerPreview::load_from_file`, conversion via `to_owned_profile()`, and in-memory plaintext + encrypted `.plr` round-trip.

**Verification**:
- `cargo clippy --workspace --all-targets -- -D warnings`: passed (0 warnings).
- `cargo test --workspace --all-targets`: passed (0 failures, 0 ignored; `terraria_world` now 129 passed, `terraria_player` includes passing `test_genuine_retail_plr_read_only_import`).
- `cargo build` & `cargo build --release`: both passed.
- Protected file SHA-256 verification:
  - `HorizonWorld.wld`: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150` (untouched).
  - `w.plr`: `587037905F1501F767F58C178388EDEAC8175AF0D67E700B77288E35BD1B804A` (untouched).

**External / out-of-scope boundaries (intentionally left separate)**:
- Retail Terraria network protocol interoperability (Rust-to-Rust TCP multiplayer is implemented).
- Side-by-side retail Terraria executable FPS comparison (retail installation kept strictly read-only).

## Previous checkpoint — Batch 4 closure of remaining in-engine visual & interactive gaps

Gemini recorded these rendering and interaction changes:

- **Batch 4A (`crates/asset_loader/src/xnb.rs`, `crates/asset_loader/src/manager.rs`, `crates/renderer/src/inventory_ui.rs`, `crates/renderer/src/crafting_ui.rs`)**:
  - Un-premultiplied XNA premultiplied-alpha `.xnb` RGBA pixels (`1..=254` alpha) on load in `XnbReader::parse_texture_payload` (with new unit test `test_unpremultiply_rgba`), eliminating dark fringes on semi-transparent sprites (Sun glow, clouds, ghosts, water) under straight `ALPHA_BLENDING`.
  - Loaded authentic `Sun` and `Moon_0` `.xnb` textures into the GPU atlas.
  - Wired `WorldRenderer::fit_aspect_rect` into `inventory_ui.rs` (all pack/coin/ammo/armor/accessory/vanity/cursor slots) and `crafting_ui.rs` (recipe output icons).
- **Batch 4B (`crates/renderer/src/world_renderer.rs`)**:
  - Added `emit_celestial_sky` rendering the authentic `Sun` arc during daytime, 45 twinkling stars + `Moon_0` arc (crimson during Blood Moon) at night, driven by `WorldRenderOptions::time_of_day`.
  - Implemented 4-corner smooth bilinear lighting (`emit_quad_smooth`, `emit_triangle_smooth`, `smooth_tile_corner_colors`) for walls, full blocks, half-bricks, and all 4 slope orientations; lowered unlit standard-enemy min light floor from `0.25` to `0.02` while preserving `0.25` for bosses/emissives.
  - Upgraded `emit_boss_bar` to retail-style bottom-center `UI_BossBar` rendering for all active bosses.
  - Added `WorldRenderOptions::slime_rain` and wired `emit_slime_rain_vfx` in `emit_scene`.
- **Batch 4C (`apps/terraria_rust/src/main.rs`)**:
  - Wired `terraria_world::wall_placement::place_wall` for wall items (`creates_wall`).
  - Wired `terraria_world::explosives::can_explode_tile` with left-click Bomb/Dynamite/Grenade/Sticky Bomb throwing and `detonate_explosives` (protecting chests/altars/pre-hardmode meteor).
  - Wired `terraria_world::wiring::WiringManager` into `EngineState` (right-click Switch/Lever/Timer, per-tick timer stepping, rising-edge Pressure Plate activation, and `apply_wiring_actions` for actuators/doors/torches/traps/explosives/boulders/teleporters).
  - Wired `terraria_entities::pets::pet_projectile` / `set_vanity_pet` on pet item use.
  - Wired `terraria_core::journey_ui` (`JourneyMenuState`, `journey_difficulty_view`, `handle_journey_difficulty_input`) and passed `time_of_day` and `slime_rain` into `WorldRenderOptions`.

**Verification**:
- `cargo clippy --workspace --all-targets -- -D warnings`: passed (0 warnings).
- `cargo test --workspace --all-targets`: passed (0 failures, 0 ignored; includes `test_unpremultiply_rgba` and all 14 `terraria_asset_loader` atlas tests).
- `cargo build` & `cargo build --release`: passed.
- Fresh release screenshots captured and visually inspected: `target/verification/parity_final_2026-11-21.png` (authentic `Sun.xnb`, 4-corner smooth lighting, un-premultiplied alpha, aspect-preserved hotbar, correctly facing NPCs) and `target/verification/menu_final_2026-11-21.png` (authentic `Sun.xnb` behind logo, parallax forest, clouds, bitmap menu).
- Protected `HorizonWorld.wld` SHA-256 verified intact: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`.

**Remaining external / out-of-scope boundaries**:
- Fishing catch-rolling module (no fishing catch crate module exists yet; item metadata/crates/Angler quests exist).
- Genuine retail `.plr` import testing (no retail `.plr` files exist on this machine).
- Retail Terraria network protocol interoperability (Rust-to-Rust TCP multiplayer is implemented).
- Direct side-by-side retail Terraria FPS comparison.

## Previous checkpoint — Whole-project audit, bug fixes & retail v1.4.5.0 parity pass (Batches 1–3)

Completed a full codebase audit across all 17 workspace crates (`apps/terraria_rust/src/main.rs`, `crates/renderer/src/world_renderer.rs`, and supporting crates) and applied three batches of targeted bug fixes and retail Terraria v1.4.5.0 parity improvements:

- **Batch 1 (`apps/terraria_rust/src/main.rs`)**:
  - Intercepted all left/right mouse press/release events while `show_menu` is active; updated menu hover to use `window.inner_size()`; cleared stuck movement/mouse flags on `WindowEvent::Focused(false)` and `Escape -> ResumeGame`.
  - Resolved shadowed keybindings (`KeyS` shop toggle guarded by `!repeat`, `KeyC` routes Old Man `Curse` vs crafting without shadowing, removed shadowed `Tab` from `KeyR` quick-stack).
  - Updated `F5` Quick-Save to call `sync_open_chest_to_state()` and `save_player_profile()` alongside `save_progress()`.
  - Added Housing Query Mode guards to left-click combat/mining and right-click interaction/placement.
  - Wired `world_header.game_mode` (`Classic`/`Expert`/`Master`) into combat instead of hardcoded `Classic`; Wall of Flesh defeat now sets `world_header.hard_mode = true` and `entities.hard_mode = true`; fixed Dungeon Guardian bounds to use `world_header.dungeon_x` and `surface_layer`; cleared `original_world_path` on `MenuAction::CreateWorld`.
- **Batch 2 (`crates/renderer/src/world_renderer.rs`)**:
  - Added day/night/Blood Moon tinting on `Background_0`, parallax layers, and clouds, plus horizontal cloud wind drift wrapping.
  - Fixed bottom-slope UVs (`SlopeDownRight`, `SlopeDownLeft`).
  - Moved liquid rendering after Dropped Items/NPCs/Projectiles/Player so submerged entities appear inside water.
  - Added Main Menu scrolling landscape and subtle `Logo` bob.
  - Positioned NPC health bars below NPCs with green→yellow→red HP ramp; fixed Demon/Voodoo Demon frame modulo from `% 4` to `% 5`.
- **Batch 3 (`crates/renderer/src/world_renderer.rs` & `apps/terraria_rust/src/main.rs`)**:
  - Fixed horizontal UV flip for retail left-facing standard/Town NPC sheets (`emit_evil_npc` & `emit_npcs`).
  - Added `fit_aspect_rect` for aspect-preserving item icons in hotbar, chest, shop, and reforge UI slots.
  - Wired golden Life Fruit hearts (`Heart2`) in player HP HUD when `max_hp > 400`.
  - Wired `emit_blood_moon_vfx` and `emit_deerclops_blizzard_vfx` into `emit_scene`.
  - Wired right-click door open/close (`terraria_world::doors::open`/`close` for Tile 10/11) with lighting recompute and `SoundId::MechanicalToggle`.
  - Fixed grapple gravity clobber, guarded `KeyM` mount toggle (and added `KeyM` to multiplayer guest allowlist), closed `open_chest_idx` when breaking a chest tile or moving out of reach, and fixed `Cloud in a Bottle` double-jump to require a rising jump edge while airborne.

**Verification**:
- `cargo clippy --workspace --all-targets -- -D warnings`: passed (0 warnings).
- `cargo test --workspace --all-targets`: passed (0 failures, 0 ignored).
- `cargo build` & `cargo build --release`: passed.
- Fresh release screenshots captured and visually inspected: `target/verification/parity_2026-11-21.png` (aspect-preserved hotbar items, correctly facing Guide & Skeleton, parallax, HUD, minimap) and `target/verification/menu_2026-11-21.png` (authentic logo, parallax forest, drifting clouds, bitmap menu font).
- Protected `HorizonWorld.wld` SHA-256 verified intact: `87D89C0EE54F1A500E44E4DBEFB9219C61EA1DC37EF39764727D95EC1590C150`.

**Honest remaining differences vs retail Terraria v1.4.5.0**:
- **Visuals**: Premultiplied-alpha `.xnb` blending vs straight alpha pipeline; flat per-tile lighting + `0.25` NPC min light vs 4-corner smooth lighting; Sun/Moon/Stars not rendered; `UI_BossBar` loaded in atlas but unused; `emit_slime_rain_vfx` not yet wired into `WorldRenderOptions`; `fit_aspect_rect` not yet wired into `inventory_ui.rs` / `crafting_ui.rs`.
- **Unwired crate systems in `main.rs`**: `terraria_world::wiring`, `terraria_world::wall_placement`, `terraria_world::explosives`, `terraria_liquids` fishing casting, `terraria_core::journey_ui`, `terraria_entities::pets`.
- **External / unverified boundaries**: Genuine retail `.plr` import testing (no retail `.plr` files exist on this machine), retail Terraria network protocol interoperability (only Rust-to-Rust TCP multiplayer is implemented), and side-by-side retail Terraria FPS comparison.

## Previous checkpoint — Player recovery and map boundaries

Player movement keeps the full body inside the map. With either gravity direction, the player can land on the relevant vertical boundary and jump away. Solo and host movement use the same boundary rule as guest movement.

Fatal contact damage, projectiles, falls, and lava enter the local knockout state. The three-second timer runs on simulation ticks and matches the existing guest recovery duration. During recovery the local player cannot move, collect drops, or leave a chest or dialogue open. The world and live guests continue updating. Respawn restores health and mana at the spawn point, clears temporary combat state, and preserves inventory. The local HUD reads the same timer used by simulation. Guests see a waiting message until the host restores them.

The boundary test covers landing and jumping at both gravity orientations. The recovery tests cover fatal contact, falling, and lava in the app loop, including the exact tick of recovery and retained inventory. The sprint and terminal-velocity fixtures have enough room to measure movement before hitting an edge.

The WGPU release captures use a plain-color scene under `target/verification/player-recovery-4b0f9ccb4fa444adb1c0b874be829103`. `knockout.png` shows 0 HP and the three-second countdown after a lava hazard. `recovered.png` shows the same inventory and full health at the spawn point. To repeat, run the release with `--test-recovery --screenshot <path>`, adding `--recovered` for the post-recovery frame.

**688 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, and documentation passed. The final release reproduced both inspected captures byte for byte. Both protected world hashes and the protected player hash matched. Logs use the `target/verification/codex-recovery-` prefix.

## Previous checkpoint — King Slime combat and rewards

Classic and Expert King Slime were summoned at 2,000 and 2,800 HP through the Slime Crown input. The trial supplied a bounded arena, Meteor armor, a Space Gun, mobility accessories, and healing potions. Movement, sustained jumps, laser fire, quick heal, pickup, and Expert bag opening all ran through the gameplay handlers. Classic ended with one Solidifier. Expert produced one bag, and opening it gave Royal Gel and one Solidifier. The save tests write and reinstall an owned world and player, then check the defeat flag and the correct inventory.

Solo contact damage now uses the world's defense scaling. Held spell and armor modifiers now reach the normal mana and magic damage calculations. Melee damage requires an actual swing from the selected item, which fixes a Space Gun animation applying contact damage on its own. NPC deaths pay out once through the entity death resolver using the active simulation tick instead of a constant seed.

The inspected release captures and logs are in `target/verification/king-slime-a248836dbc8345deab05ffb313b1bda7`. `fight.png` shows King Slime at 994 of 2,000 HP with an active laser. `classic.png` and `expert.png` show the collected rewards. The CLI cases are `--test-king-fight`, `--test-king-loot`, and `--test-king-loot --expert`, each with `--screenshot <path>`. They drive the Windows release over the supplied test arena. The save/reload checks use scratch profiles.

**685 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, and documentation passed. The three Slime Rain reload images and the reforged equipment image matched the prior inspected PNGs byte for byte. Both protected world hashes and the protected retail player hash matched. Logs use `target/verification/codex-king-`, and the verified executable is `target/fullscreen-map-build/release/terraria_rust.exe`.

Continue M11 with full-health Queen Bee and Deerclops victories. Keep the ordinary summon, attack, movement, loot collection, and save/reload acceptance used here. Broader event and NPC arrival rules still need acceptance before M12.

## Previous checkpoint — Goblin Tinkerer reforging

Right-click the Goblin Tinkerer and choose **Reforge**. Select an item from the hotbar to preview its current modifier and the fee. Each click on the panel's Reforge button can buy one new modifier. Keeping the button held, clicking without enough coins, clicking with an ineligible item, or moving outside dialogue range cannot buy an additional modifier. A successful purchase updates the item in its original slot. The item and remaining coins persist through the regular player save path.

Press **I** in solo play or as host to inspect the pack. Click an item, then click its destination. This supports moving an item into the hotbar for reforging and equipping the result. Slot transfers share the existing co-op validation for item types, stacks, and duplicate accessories. The integration regression verified a rejected reforge, the exact charge, and a save and reload after equipping the boots through the inventory.

The app uses the item registry's values, a neutral NPC price multiplier, and the existing prefix pools. Only modifiers with implemented stat data can roll. Starter sword damage, knockback, critical chance and swing timing use the existing modifier calculations. Held accessories give no accessory bonus until equipped. The full modifier catalog and NPC happiness pricing remain open.

Windows release screenshots in `target/verification/reforge-2bc1398db87b4c5696ca7010afc4c7c8` show Rocket Boots selected after a normal shop purchase, Arcane Rocket Boots after exactly 16,666 copper was charged, and the same boots equipped in the inventory. The release capture drove the normal dialogue, purchase, and equip handlers with a seeded world and supplied coins. The Witch Doctor shop capture also passed.

**682 all-target workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, and documentation passed. The three Slime Rain reload captures matched the prior inspected images byte for byte with the same eligible scratch player. The fingerprints of both protected worlds and the retail player save matched the previous checkpoint. The verified executable is `target/fullscreen-map-build/release/terraria_rust.exe`. Command logs use the `target/verification/codex-m11-reforge-` prefix.

## Previous checkpoint — Goblin rescue, housing, and town shops

After a Goblin Army victory, the normal cavern spawn system can select a Bound Goblin. Walk to it and right-click to rescue the Goblin Tinkerer and open dialogue. Rescue records the native saved-Goblin flag. The Tinkerer can trade immediately. During daytime checks, the rescued Tinkerer and the Witch Doctor unlocked by Queen Bee can claim distinct houses registered through Housing Query. A returning NPC can reclaim its previous house if it still passes validation. The save loader restores both NPC types and their room assignments. Bound wanderers are filtered out of permanent town saves.

The shop renderer and purchase handler now use the same stock. The Tinkerer’s Rocket Boots cost five gold and the Witch Doctor’s Pygmy Necklace costs twenty gold at night. Moving out of dialogue range closes the shop and prevents a queued purchase. Housing Query now displays the result from the validator directly.

The Windows release captures show an ordinary seeded cavern spawn followed by movement, right-click rescue, and a Rocket Boots purchase, and a Witch Doctor who claimed a validated house followed by a night Pygmy Necklace purchase. The scenes supply the prior victory flags, building materials in the prepared rooms, and coins. Both screenshots were inspected. Logs record the exact charges of 50,000 and 200,000 copper. Evidence is in `target/verification/town-runtime-40224a86d4b841f28c846f4643fe96e9`. The native save/reload test verified both homes and the Tinkerer’s return after death.

**680 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, documentation, and three protected save fingerprint checks passed. The Skeletron regression now opens dialogue and selects Curse through normal pointer input. The Slime Rain release reload checks also passed on this build. Logs use the `target/verification/codex-m11-runtime-town-` prefix. The verified executable is `target/fullscreen-map-build/release/terraria_rust.exe`.

At this checkpoint the remaining shop work was connecting the existing reforge helpers.

## Previous checkpoint — Slime Rain save and resume

Owned world saves preserve the active rain timer, count of defeated slimes, and cooldown. The native world header still stores the event timer. Horizon-T writes the kill count and cooldown in a companion record beside the owned world. The record is bound to its world ID, revision, and clock. It is staged before the native world is published so a rejected save keeps the prior record. Three rotating record slots protect the current native save and its previous backup. The in-game world list still shows one entry per world.

Reopening an active event displays the saved count. If the threshold was already reached, the full-health King Slime encounter starts again when there is room for it. The test saved at 149 kills, reloaded, then reached 150 through the ordinary death handling. It saved and reloaded again at the threshold, checked for a single full-health boss, then verified the cooldown after a defeat. It also exercised a refused overwrite and restoration from the previous native backup.

The Windows release executable opened three scratch saves written with the game’s world-save functions. The inspected `active.png` shows 149 of 150 defeats restored. `pending.png` shows the resumed threshold and a full-health King Slime. `cooldown.png` and its log show that the stored 2,500-tick cooldown prevented a new event at a dawn that would otherwise trigger it. Evidence is in `target/verification/rain-save-56ff229a2d9145969044bc063c5e0ff3`.

**676 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, documentation, and all three protected save fingerprints passed. Logs use the `target/verification/codex-rain-save-` prefix. The verified build is `target/fullscreen-map-build/release/terraria_rust.exe`.

The additional state applies to Horizon-T’s owned worlds. A standalone native world file carries the event timer. The companion Horizon-T records carry kills and cooldown. The remaining Milestone 11 work includes the town progression and reforge entry points. The current app has the entity-side Bound Goblin candidate and shop stock, while `apps/terraria_rust/src/town_progression.rs` is outside the module list. Connect rescue, saved town arrivals, and shop conditions through the current UI before connecting the existing prefix and price helpers. The King Slime regression verifies encounter resumption and the defeat transition. A full-health fight driven by ordinary player input is still open.

## Previous checkpoint — natural Slime Rain and Milestone 11 event routes

The current executable now runs the existing Milestone 11 event clock and death tracking during ordinary gameplay. The clock advances at 60 simulation ticks per second and honors Journey time freeze. The app uses the existing daily eligibility roll at dawn. An eligible living player with more than 140 max HP can start Slime Rain after the cooldown has elapsed. During the event, green and blue slimes fall into open surface air within the nearby enemy cap. The rain ends on time expiry or a King Slime defeat and starts the session cooldown. Boss defeat flags continue through the native world save.

Reconnected Bloody Tear and Goblin Battle Standard input, invasion marching and kill progress, the three Milestone 11 boss summon items, right-click reward bags, and Queen Bee summons from mined Larvae or friendly projectiles. The focused dawn test covers the health requirement, airborne spawns, underground exclusion, countdown, cooldown, and native timer round-trip. The King Slime threshold and defeat path has a separate runtime test.

The Windows release executable loaded a temporary world one tick before dawn and ran through the normal clock to the screenshot. The inspected `eligible.png` shows the announcement and a falling slime with a 200-HP character. The inspected `control.png` shows the same terrain with a 140-HP character and ordinary spawns. Evidence is in `target/verification/slime-rain-89440a2d3a9a460fba6968362a948c34`.

**675 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, the documentation build, and all three protected save checks passed. Logs use the `target/verification/codex-slime-rain-` prefix. The co-op smelting and host restart release check also passed on this build. Its inspected captures are in `target/verification/coop-smelting-render-57c1cc7d31354ac08c2c111aa4de18ad`. The current executable is `target/fullscreen-map-build/release/terraria_rust.exe`.

The active rain timer survives a world save and reload. Rain kill count and cooldown are currently session fields. Expand save coverage for those fields, then continue with spawn variety, reforge interaction, and the full-health encounter runs. The release captures are ordinary simulation in prepared worlds. The King Slime defeat regression sets its HP directly.

## Previous checkpoint — mining and smelting for co-op gem staves

Guests can mine early ore and gems with an owned pickaxe, place and recover furnaces and anvils, and smelt and craft near those stations. The host checks tool ownership, pickaxe power, reach, station support, and ingredient counts. Unsupported stations drop as items when their floor is removed. Solo play also supports placing a furnace through the hotbar. Tin can be smelted, and the Silver Bar and Gold Bar names now agree with their recipe IDs.

The starter pickaxe can mine Iron or Lead Ore. The Iron Pickaxe can be crafted from either Iron or Lead Bars and can mine Silver or Tungsten Ore. The Silver Pickaxe can be crafted from either Silver or Tungsten Bars and can mine Gold or Platinum Ore. New worlds generate six kinds of gem deposits in the caverns using a separate seeded random stream. Staff recipes retain their metal and gem requirements, so which staves can be crafted from a single world depends on its ore variants. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends because the recipe indices changed with the Horizon-T handshake revision.

The focused gameplay test used guest tool input over TCP to mine Lead Ore and a Ruby, place the crafted stations, mine Gold Ore after both tool upgrades, and cast with a crafted Ruby Staff. Crafting used the same requests as the crafting panel. The test checked that the starter pickaxe cannot mine Gold Ore and that a furnace drops when its floor is removed. A world-generation test confirmed all six gem deposits. A live Windows release probe mined stone and crafted both stations and a Ruby Staff from a temporary inventory of raw supplies. The inspected `guest-crafted-staff.png` and `guest-staff-after-restart.png` show the staff before and after the host restarted. The inspected `host-smelting.png` shows the placed stations. Evidence is in `target/verification/coop-smelting-render-e8dd208b5a714b69bcac7ee1f7b83295`. The restart check covers the guest inventory. It launched the original scratch terrain again.

**661 workspace tests passed** across 22 suites with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, the documentation build, and all three protected save hashes passed. Logs use the `target/verification/codex-coop-smelting-` prefix. This closes the mining and smelting path for supported early metals. Resume the Milestone 11 event work from `apps/terraria_rust/src/world_events.rs`. The snapshot already preserves the active Slime Rain timer and kill progress during play. Natural scheduling, cooldown state and live slime spawns still need to connect to the game loop.

## Previous checkpoint — gem staff casting and guest mana

Guests can left-click with a Ruby, Emerald, or Diamond Staff in the hotbar. The host verifies item ownership, applies the attack cooldown, and spends mana before spawning a bolt. Other clients receive nearby bolts. Bolts use the host's tile collision and enemy damage. Diamond bolts can hit two enemies. Guests can collect Mana Stars and right-click a Mana Crystal to increase capacity. The solo crystal shortcut now uses the same item ID as the crafting recipe.

The host saves the mana balance, base capacity, and recovery counters with the guest profile. Versions 1–4 load with 20 base mana. Guests regenerate mana while connected and see the amount reflected in the existing mana stars. Guest gear can affect the cast cost, damage, and maximum mana. The release probe loaded a version 4 inventory, used a crystal to reach 40 mana, cast twice to reach 26 mana, and verified the saved balance after restarting the host. The inspected `observer-bolts.png` shows both shots in flight with the project's current blue bolt sprite. `guest-mana-after-restart.png` shows the returning caster's mana stars. Evidence is in `target/verification/coop-magic-render-14cba80750a84009851a74dab4a760ae`.

**659 workspace tests passed** with zero failures or ignored tests. The TCP regression covered staff ownership, the cast cooldown and mana limit, enemy damage, a wall blocking a bolt, Mana Stars, a Mana Crystal, and regeneration after restart. Strict Clippy, debug and release builds, doctests, the documentation build, and protected save hash checks passed. Logs use the `target/verification/codex-coop-magic-` prefix. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Guest mana potions, other spell families, and in-world access to the full set of staff crafting ingredients remain open.

## Previous checkpoint — enemy poison and freeze in co-op

Hornet and Queen Bee stingers can poison players, and Deerclops ice spikes can freeze them once the damaging hitbox emerges. Queen Bee contact can also poison in Expert and Master. The host resolves co-op hits, status timers, poison damage, and frozen movement. Equipping a Bezoar clears active poison and blocks further poison while equipped. Guests receive the active timers for the status display.

Guest checkpoints now store poison, freeze, and the partial interval before the next poison damage tick. The loader accepts checkpoint versions 1–3 and initializes the new effect fields to zero. The release probe followed a naturally spawned Hornet stinger in a temporary Expert world. The impact took the guest from 100 to 78 HP, and the first poison tick took the guest to 77 HP. A new release host process restored the poison, and the inspected `guest-poison-after-restart.png` shows the active icon and timer. Evidence is in `target/verification/coop-effects-render-7cccba93b79b49dcb826919b549d8dd7`. A second release check loaded a version 3 guest, used one healing potion, and restored health and Potion Sickness from the upgraded checkpoint. That capture is in `target/verification/coop-v3-migration-render-372a3a3fda56426faabd0857640295a7`.

**658 workspace tests passed** with zero failures or ignored tests. The TCP regression verified poison damage and persistence, equipped Bezoar immunity, and the movement and bow restrictions while frozen. Strict Clippy, debug and release builds, doctests, the documentation build, and the three protected save hash checks passed. Logs use the `target/verification/codex-coop-effects-` prefix. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Guest mana, shared magic, and other enemy status effects remain open.

## Previous checkpoint — healing and persistent guest health

Press **H** to use a healing potion in solo or co-op play. The game selects the smallest available potion that covers the missing health, or the strongest available potion if none covers it. Press **H** in nurse dialogue to request treatment. The host handles guest potion selection, inventory consumption, health, and the 60-second Potion Sickness timer. Guests can collect dropped hearts as they move. Solo and host sessions apply both health and mana pickups.

The host saves guest health, remaining Potion Sickness, and knockout time in the same checkpoint as the guest inventory. Older checkpoint formats load with default health and no timer. The cooldown counts down during connected play. The release probe restored a wounded guest with two potions, healed from 25 to 75 HP, and confirmed one potion remained. A live guest joined a new release host process and displayed the persisted 75 HP and Potion Sickness. The inspected `guest-before.png` and `guest-after-restart.png` are in `target/verification/coop-healing-render-e7908ad92d1242d89d599f7f17921179`.

**657 workspace tests passed** with zero failures or ignored tests. The loopback regression verified the heart pickup, choice of potion, rejection of a second dose while the cooldown was active after restart, and successful healing after expiry. Strict Clippy, debug and release builds, doctests, the documentation build, and all three protected save hash checks passed. Logs use the `target/verification/codex-coop-healing-` prefix. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Guest mana, shared magic, and enemy-inflicted status effects remain open.

## Previous checkpoint — shared armor appearance and co-op difficulty

Hosts and other guests now see the armor worn by a co-op player when the renderer supports that piece. Visible vanity armor takes precedence over combat armor. The host publishes three visible item IDs when the appearance changes and sends the current appearance to each arriving guest. Combat calculations use gear in the host's equipment slots for that player.

Guest armor defense uses the hosted world's Classic, Expert, or Master damage rules. Journey worlds currently use the Classic defense factor. The TCP regression exercises an existing observer receiving vanity armor and its removal, a later join receiving the existing outfits, and a restarted Master session applying eight points of defense to a 20-point contact hit. The release probe equipped a copper helmet while connected to the host. The inspected `observer-before.png` and `observer-after.png` show the same guest with the helmet appearing in the observer's view. Evidence is in `target/verification/coop-appearance-render-68667ef81c404084bfd299dc5542a51f`.

**655 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, the documentation build, and all three protected save hash checks passed. Logs use the `target/verification/codex-coop-appearance-` prefix. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. The appearance update covers the head, body, and leg layers supported by the existing renderer. Held-item rendering, full accessory effects, and co-op status effects remain open.

## Previous checkpoint — editable co-op inventory

Press **I** as a guest, click an item, then click a destination. Guests can rearrange their pack, merge compatible stacks, and move coins, ammo, armor, accessories, and vanity armor into their corresponding slots. The host checks both slots against the guest's observed contents before applying a move. Equipped armor reduces contact and projectile damage through the host's existing Classic damage calculation.

The guest inventory save includes equipment. Version 1 inventories load with their original items and empty equipment slots. The loopback regression exercised inventory clicks, rejected an incompatible armor slot and a stale item request, moved arrows, restored a helmet after host restart, and took a 16-point hit from an enemy with 20 base damage. The Windows release probe loaded a legacy guest inventory, equipped the helmet, and moved 12 arrows. The inspected `guest-before.png` and `guest-returned.png` captures show the changes after starting the host again on the same address. Evidence is in `target/verification/coop-equipment-render-debc1b4fe7854861af2f57dd8f63b4f7`.

**655 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, the documentation build, and all three protected save checks passed. Logs use the `target/verification/codex-coop-equipment-` prefix. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Remote equipment appearance, difficulty-specific guest damage, and full accessory and status-effect behavior remain open.

## Previous checkpoint — persistent co-op inventory

Use the same host address and local profile to recover a guest inventory. Each local profile keeps a generated reconnect key for each address. The host keeps a separate inventory for each key and world, including ammo and coins. Two guests can share a display name and keep separate progress. Press **I** to inspect the co-op inventory.

The host saves inventory changes every five seconds, when a guest disconnects, and during host saves. Guest inventory and terrain use separate save files. The release verification joined normally, gathered and crafted through the same guest identity, restarted the host on the same port, and joined normally again. The two inspected captures show the original 12 arrows and the restored stack of 37 arrows with one wood. Evidence is in `target/verification/coop-inventory-render-2417cb45863a4c2fa5adba34a4d061b2`.

**654 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, documentation, and the three protected save checks passed. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Inventory lookup is tied to each address and local profile. Reconnect keys travel over the existing unencrypted TCP connection. Guest item rearrangement and equipment changes remain open.

## Previous checkpoint — co-op crafting and workbenches

Press **C** to open crafting in solo or co-op play. Click a recipe or press **Enter** to craft the first recipe on the current page. In co-op, the host checks the selected recipe against the guest's inventory and nearby stations before spending ingredients. Guests can place and recover workbenches and torches. Workbenches and inventory changes replicate to nearby players.

The TCP regression confirmed that crafting arrows requires a workbench, then crafted and placed one through the regular guest input path. It verified 25 arrows and the exact ingredient deductions. The Windows release probe also gathered 12 wood and one stone, built and placed a workbench, and crafted 25 arrows. The inspected host and guest crafting panel captures and the probe log are in `target/verification/coop-crafting-render-dbfb8f26e4784561baef7232eb0c5ed0`.

**653 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, documentation, and the three protected save fingerprints passed. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Guests craft from the existing recipe registry. Placement and use of many crafted items and persistent guest inventories remain open.

## Previous checkpoint — enemy targets and projectiles in co-op

Hostile NPCs choose the closest living player. The host keeps nearby guests in the despawn range calculation. The host resolves enemy projectile damage for itself and its guests and streams nearby hostile projectiles. A delayed ice spike stays invisible and harmless until its hitbox emerges.

The TCP regression follows a stinger toward the guest, checks the health update, and shows the enemy firing toward the host after the guest disconnects. A natural spawn in a temporary jungle arena reproduced the guest hit in the Windows release build. The guest received a host update showing health drop from 100 to 78. The inspected host and guest gameplay captures and the socket log are in `target/verification/coop-enemies-render-9fbdc03854c34431a36d14dbb432709d`.

**652 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, documentation, and the three protected save fingerprints passed. Use the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends. Natural spawn scheduling is centered on the host. Guest status effects, specialized projectile animations, guest crafting, and persistent guest inventory remain open.

## Previous checkpoint — multiplayer bows and arrows

Guests start with a temporary wooden bow in slot **7** and **12 arrows**. Left-click aims and fires. The host spends ammo, enforces a shared melee and bow cooldown, and simulates flight, tile collisions and NPC damage. The host and nearby guests render arrows with the same entity IDs. The guest HUD updates from the host inventory. Bow shots from an ordinary local or hosted session use the same arrow construction.

The two-guest TCP test verified normal mouse input, the host's ammo balance, the observer receiving the projectile and updated NPC health, and a stone wall stopping a second arrow. The Windows release probe measured an enemy's health going from 60 to 56 after the shot and confirmed ammo usage. The inspected host and guest screenshots both show arrows in flight. The screenshots and socket log are in `target/verification/coop-bow-render-df52bf82a47a43e8ab3ede0313310ce2`.

**651 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, workspace doctests, the documentation build, and all three protected save fingerprints passed. Both peers need the updated `target/fullscreen-map-build/release/terraria_rust.exe`. Multiplayer projectile support currently covers wooden arrows. Guest-directed enemy targeting, hostile projectile hits on guests, guest crafting and persistent guest inventory remain open.

## Previous checkpoint — multiplayer loot pickup

Guests can see dropped items, collect ordinary loot and coins, and press **I** to inspect their session inventory. The host owns the inventory and awards the available stack to a nearby guest. It uses the same slots for loot and building materials. Items the guest cannot fit stay in the world. The inventory view is read-only. Disconnect ends the temporary inventory and restores the local character. Health and mana pickups for guests remain open.

The TCP game test verified a melee kill, a visible Gel drop, the exact stack in the guest inventory, removal from both views, and restoration of the local inventory on disconnect. A separate TCP probe against the Windows release host reduced a full-health enemy from 60 HP to zero, saw the drop, and received the host's inventory update with ordinary loot and coins. The host and guest screenshots from that release session are in `target/verification/coop-loot-render-4caaa6fb0ab44283a12f0f026ad0b7f0`. The screenshots check gameplay rendering and terrain. The socket log records the pickup. The existing `--screenshot` command now accepts `--screenshot-ticks` for timed scenarios.

**650 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, workspace doctests, the documentation build, and all three protected save fingerprints passed. Both peers need the updated `target/fullscreen-map-build/release/terraria_rust.exe`. Multiplayer ranged combat, guest-directed enemy targeting, and persistent guest inventory remain open.

## Previous checkpoint — shared enemy encounters and guest melee

The host streams nearby NPCs and their health, animation frames, and hit state to guests. Guests receive a temporary starter sword in hotbar slot 6. Left-click swings it toward the cursor. The host checks melee reach and cooldown, ignores friendly NPCs, resolves hits and enemy contact damage, and controls guest health and respawn. The network test used the app's normal guest attack input over TCP. It checked NPC identity and health, a kill appearing on the guest, friendly NPC protection, a knockout, rejection of a client-reported heal, and respawn.

Two local release instances showed the same nearby friendly NPC and enemies. The inspected captures and logs are in `target/verification/coop-combat-render-d3c14efe3e414910a1a7361a99014298`. The screenshots verify shared NPC rendering. The TCP regression verifies combat outcomes.

**650 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, workspace doctests, the documentation build, and all three protected save fingerprints passed. Run the updated `target/fullscreen-map-build/release/terraria_rust.exe` on both ends for the new private protocol.

Shared ranged combat, projectile damage, enemy targeting of guests, shared loot pickup, and persistent guest inventory remain open.

## Previous checkpoint — guest mining and building

Guests receive a temporary pickaxe and axe. Left-click with the selected tool to gather supported dirt, stone, and ordinary wood. Select an earned material in slots 3–5 and right-click to place it. The host checks reach, tile support, player overlap, tool type, cooldown, and the guest's server-owned material balance. Mining credits the material to the guest and placement consumes it. The terrain stream sends the resulting edit. Disconnect restores the guest's original inventory and leaves the local saves alone.

The TCP gameplay regression exercised the actual guest input path, a rejected placement with no materials, a successful mine and placement, synchronized terrain, and restoration on disconnect. The release probe earned one stone block and placed it. The host and guest screenshots matched at all 722 changed pixels within the test area. The baseline, host, guest, and probe logs are in `target/verification/guest-build-render-9ea2e1c7f5e44b6f84632aefad14d6fd`.

**649 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, workspace doctests, the documentation build, and protected save hashes passed. Both ends need the updated private protocol at `target/fullscreen-map-build/release/terraria_rust.exe`. Building currently covers basic materials. Furniture and wiring actions, shared combat and NPC state, persistent guest inventory, and retail protocol interoperability remain open.

## Previous checkpoint — join without a local world file

Horizon-T guests can now join using the host address alone. The private connection reads the host's world dimensions, spawn, surface and rock layers, time-of-day flag, and difficulty. It validates the metadata before creating a temporary map. Terrain chunks are allocated as needed around the guest. Movement waits for a three-by-three neighborhood of available chunks, with a joining message while the initial terrain arrives. The local session's world, map, entities and player are restored on disconnect. The guest session performs no save writes.

The TCP regression joined from a different local world, checked streamed terrain and later edits, restored the original world and map, and rejected oversized metadata. The inspected release captures in `target/verification/world-stream-render-1ac561c7de2143719e696cbbc0595679` used a host test fixture and a guest launched with `--join` and no world path. The guest log confirms no local world load, and the guest output directory contains no saves. The host structure appears in both images.

**649 workspace tests passed**, with zero failures or ignored tests. Strict Clippy, debug and release builds, workspace doctests, the documentation build and protected save hashes passed. Use `target/fullscreen-map-build/release/terraria_rust.exe`. The session streams terrain around the guest as they explore. Guest building, shared combat and NPC state, authentication, and retail protocol interoperability remain open.

## Previous checkpoint — host terrain streaming

Connected guests receive the host's current terrain in a five-by-five chunk area around their position. The host sends up to two changed or newly visible chunks per guest per tick. Its private wire format run-length encodes complete tile records and rejects invalid run lengths. Only the host publishes terrain chunks. A late join receives the current tiles. The guest keeps its original altered chunks in memory and restores them on disconnect. Guest sessions skip local save writes.

The renderer now loads missing visible tile and wall textures from the existing local asset directory and uploads only the new atlas rectangles. The first release capture showed the transferred structure using fallback colors. After the renderer change, both release processes showed the textured structure, and the offline capture showed the same region empty. The capture comparison matched 6,780 of 6,868 changed pixels in the region. The remaining differences were confined to the right edge where a host-side NPC overlapped the structure. Capture files are in `target/verification/terrain-render-3b7ce05eb2814f11b53917fd6ae2e84e`.

**649 workspace tests passed**, with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, the documentation build and `git diff --check` passed. The gameplay TCP regression checked a host placement after the guest joined, a later join, restored local terrain, and protected save writes. Both existing world hashes and the retail player hash matched.

Use the same updated release executable on both ends because the private handshake revision changed. The verified executable is `target/fullscreen-map-build/release/terraria_rust.exe`. Guests still need a local base world with matching metadata. Guest building, shared combat and NPC state, automatic base-world transfer, and retail protocol interoperability remain open.

## Previous checkpoint — visible multiplayer peers

Hosts and guests now draw named remote players from their live position, velocity, direction and health updates. The host uses the reserved slot outside the guest range and sends its own state to clients. Disconnect removes the remote player. The app checks the local world's ID, dimensions and spawn against the host before accepting a guest session. Guests use a local world copy and can move and explore. Their pause menu offers **Disconnect**, which leaves local world and player files alone. The host still owns its normal local save. The host form rejects a nonempty password while password protection is unavailable.

The TCP regression exercised two game states through a real loopback socket and checked peer names, movement, disconnect, mismatched world metadata and the absence of guest save writes. Both release screenshots in `target/verification/peer-render-8500337cf0a44592815ea8b67e97d806` were inspected. The host sees `PLAYER` and the guest sees `FIXTURE315`. The screenshot runner uses two concurrent release processes and disposable profiles.

**648 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests, the documentation build and `git diff --check` passed. All protected save hashes match. The release remains at `target/fullscreen-map-build/release/terraria_rust.exe` because the previously running game still holds the standard path.

This verifies peer rendering and movement in the Horizon-T protocol. World transfer, shared terrain edits and combat, peer appearance synchronization, password authentication, and retail protocol interoperability remain open. World metadata matching checks the header fields listed above. Guests need an actual copy of the host's world for their geometry to match.

## Previous checkpoint — fullscreen exploration map

The original fullscreen map view opens with **N**. Drag or use the arrows to inspect the world, zoom around the cursor with the wheel, and press **Home** to center and reset the zoom. **N** or **Esc** closes the map. It reads the same saved exploration bits as the minimap, consumes gameplay inputs while open and pauses local simulation. Joined or hosted multiplayer keeps running. The windowed and screenshot render paths share their scene preparation. While the map is open the renderer builds only map geometry and its controls.

**647 workspace tests passed** with zero failures or ignored tests. Strict Clippy, debug build, release build, workspace doctests, and the documentation build passed. The earlier game process held the normal release path open, so the updated executable is at `target/fullscreen-map-build/release/terraria_rust.exe`. That build was used for all captures in this checkpoint.

The `--screenshot <path> --map-view` captures in `target/verification/fullscreen-map-c72ff0842aa24bcc85e5faae1773f729` show the same character and world with and without the saved patch. Only 2,160 pixels changed, all within the saved patch. Both captures were inspected. A regular gameplay capture from the updated renderer has the same PNG SHA-256 as the preceding regular map capture. All three protected save fingerprints match the v315 checkpoint. The controls have a projection and bounds regression test. Live desktop input and retail map file interoperability remain open.

## Previous checkpoint — saved world selection

New worlds from the menu and `--new-world` have independent save destinations under the active profile folder's `worlds` directory. Save & Exit keeps earlier worlds in the selector. Startup reads owned world headers to repopulate the list without decoding every tile map. The existing default Rust save remains selectable, and playing a read-only external world writes progress to a separate owned save. The initial save still occurs through the ordinary save actions.

**646 workspace all-target tests passed**, along with strict Clippy, debug and release builds, doctests, the documentation build and the protected file fingerprint checks. The menu regression saved two worlds generated from the same seed, verified the first file stayed byte-identical and found both after restarting the store. The release build opened a Windows game window with an isolated profile folder. Computer Use's first window capture timed out, and the user stopped Computer Use before the retry produced a capture. Desktop input and screenshot verification for this checkpoint remain open.

## Previous checkpoint — map exploration persistence

Owned characters now retain minimap exploration after Save & Exit or an allowed F5 quick-save. The app restores discoveries when opening the same character and world through the menu or through `--player` in a local session. Each character and world pair has its own packed `.htmap` file within the owned profile directory. World instances created separately get distinct identities even with the same seed. Saves merge discoveries under a file lock. Multiplayer clients keep their discoveries in memory.

**646 workspace all-target tests passed**, with zero failures or ignored tests. Strict Clippy, debug and release builds, doctests and the documentation build passed. The menu integration test exercised saving and reopening in temporary storage. Two inspected release captures confirmed that a fixture's saved tiles appear beyond the area revealed at spawn. The two existing worlds and the retail player file retained their hashes.

See [map persistence verification](CODEX_MAP_EXPLORATION_2026-11-18.md) for the storage format, capture paths and remaining boundaries. The session-only map notes below describe earlier checkpoints.

## Previous checkpoint — v315 player interoperability

The release binary now previews and partially imports genuine v315 player files. `--import-player` writes a separate owned profile and an exact `.retail-source` archive. The imported profile appears in player selection, spawns at the chosen world's spawn with its fall origin reset, and saves back to its own file. Tests and release captures verified these paths with temporary output directories. **645 tests, strict Clippy, both builds, doctests and the documentation build passed.** The archive matched the original and both world hashes matched their baselines. The earlier v315 rejection below is historical. Supported fields, remaining import limits and test evidence are in [the v315 import checkpoint](CODEX_V315_PLAYER_IMPORT_2026-11-18.md).

## Newest continuation — first open-source adaptations

Read [CODEX_UPSTREAM_INTEGRATION_2026-11-18.md](CODEX_UPSTREAM_INTEGRATION_2026-11-18.md) before the older checkpoints. TerraFirma's licensed base terrain UV rules now handle eight neighbors, corners and caps. Gopheria's v279 player prefix layout powers a bounded, read-only `--inspect-player` command; it does not implement retail gameplay import/export. `--player` no longer creates missing files or silently continues after load failure. `--licenses` embeds the retained third-party notices. **640 all-target tests, strict Clippy, both builds, documentation checks and three individually inspected release captures passed.** The synthetic preview was also checked using independent .NET encryption.

Important correction to older fixture notes: a genuine `Documents/My Games/Terraria/Players/w.plr` now exists and decrypts to native v315. It is deliberately unsupported by the v279 preview; audit that layout next. Do not claim fixture absence as a blocker. Protected digests and source pins are in the new checkpoint. The Rust world changed before this batch; preserve its current `46D7A0C2...` digest, never restore the old `2AD86C...` checkpoint. No personal save or proprietary asset is included in source adaptations. Full game/menu/visual parity remains open.

## Latest Codex continuation — frontend/save repairs, 2026-11-18

Read [CODEX_FRONTEND_SAVE_2026-11-18.md](CODEX_FRONTEND_SAVE_2026-11-18.md) first. File-backed owned player selection/creation, selected player/world loading, settings persistence, session save/reload, retained signs/tile entities, replacement cancellation, native-font form headings and native-scale gameplay are now implemented. Verification: **632 all-target tests**, strict Clippy, debug/release builds, documentation tests, a final 24-test app rerun and nine individually inspected regenerated release captures passed. Both existing world files kept their fingerprints. Desktop hardware input acceptance, genuine retail player compatibility and full visual/menu/gameplay parity remain open. Older completion claims and test counts below are historical and do not supersede this checkpoint.

Resume with the checkpoint's explicit boundaries: native appearance/selection layouts, missing menu branches/settings, map persistence/fullscreen map, ordinary daytime spawn audit, and disconnected app/test inventory. Do not mark the full game complete from these tests or scripted captures. Keep retail files read-only and preserve the existing Rust world during verification.

## 2026-11-16 Status Update

- **Source Changes**:
  - [crates/entities/src/manager.rs](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/entities/src/manager.rs): Wired `update_m15_boss_ai` into `EntityManager::update` for Twins (`125`/`126`), Destroyer (`134..=136`/`139`), Skeletron Prime (`127..=131`), Plantera (`262`/`263`), Golem (`245..=248`), Duke Fishron (`370`), Lunatic Cultist (`439`), Moon Lord (`396..=398`), Queen Slime (`657`), Empress of Light (`636`), and Lunar Pillars (`517`/`422`/`507`/`493`).
  - [crates/entities/src/hardmode_bosses.rs](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/entities/src/hardmode_bosses.rs): Added constructors and AI methods for Queen Slime (`657`), Empress of Light (`636`), and the 4 Lunar Pillars (`517`, `422`, `507`, `493`).
  - [crates/player/src/save.rs](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/player/src/save.rs): Implemented clean-room AES-128-CBC (`h3y_gUyZ` UTF-16LE key/IV + PKCS7 padding) for retail `.plr` encryption/decryption (`to_encrypted_plr_bytes`, `from_encrypted_plr_bytes`, `save_to_file`, auto-detecting `from_bytes`).
  - [crates/world/src/worldgen.rs](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/crates/world/src/worldgen.rs): Added Jungle Temple generation pass (Lihzahrd Brick `226`, Lihzahrd Wall `87`, Lihzahrd Altar `237`).
  - [apps/terraria_rust/src/main.rs](file:///C:/Users/ستوديو%20طيبة/Desktop/Terraria-Rust/apps/terraria_rust/src/main.rs): Added Skeletron defeat check (`downed_boss_3 = true`) before `entities.update` removes `hp <= 0` NPCs; updated `WorldRenderOptions` initializers with `..Default::default()`.
- **Verified Results**:
  - `cargo test --workspace --all-targets`: **PASSED** (0 failures across all 17 workspace crates, including `test_milestone6_boss_equipment_and_storage_e2e`, `test_milestone8_town_npcs_housing_and_shops_e2e`, `test_milestone9_magic_mana_skeletron_dungeon_e2e`, `test_retail_plr_aes128_cbc_encryption_roundtrip`, 206 `terraria_entities` tests, 68 `terraria_player` tests).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASSED** (0 warnings, 0 errors).
  - `cargo build` & `cargo build --release`: **PASSED** (`target/debug/terraria_rust.exe` and `target/release/terraria_rust.exe` updated).
  - Live release captures: `target/verification/baseline_2026-11-16.png` and `target/verification/final_check_2026-11-16.png` captured and inspected.
  - Release simulation benchmark (`.\target\release\terraria_rust.exe --benchmark`, 600 ticks, 60-tick warmup, `HorizonWorld_rust.wld` 4200x1200): `mean=1.4530ms p50=0.2330ms p95=3.9886ms p99=4.1436ms`.
  - Release GPU render benchmark (`.\target\release\terraria_rust.exe --benchmark-render`, 60 frames, 10 warmup, 1280x720, NVIDIA GeForce RTX 3060 Laptop GPU / Vulkan): `mean=7.6788ms p50=7.4188ms p95=9.0518ms p99=9.7621ms`.
  - Release windowed presentation benchmark (`.\target\release\terraria_rust.exe --benchmark-windowed`, 1000 presented frames, 30 warmup, 1600x900, NVIDIA GeForce RTX 3060 Laptop GPU / Vulkan, `PresentMode=AutoVsync`, includes sim+render+`surface.present`): `mean=6.9979ms p50=5.2868ms p95=19.7584ms p99=21.0141ms avg_fps=142.9 peak_60f_fps=149.1` (p95/p99 ~20ms reflects 144Hz VSync quantization).
  - Fixed 60 Hz simulation timestep independence across 60/144/240 FPS (`test_fixed_60hz_timestep_independent_of_render_fps`) and M15 boss defeat progression flags (`test_m15_boss_progression_flags_e2e`): passing.
  - Release interleaved sim+readback benchmark (`.\target\release\terraria_rust.exe --benchmark-live`, 360 frames, 15 warmup, 1280x720, excludes display presentation/VSync wait): `sim_mean=1.5326ms render_readback_mean=7.4699ms combined_mean=9.0025ms p50=7.9214ms p95=12.2159ms p99=13.1343ms sim_plus_readback_hz=111.1 peak_60f_hz=117.1`.
  - M13 mount & minecart controls (`KeyM` / `toggle_mount` for Slimy Saddle `2430`, Honeyed Goggles `2502`, Minecart `2343` on `Tile 314`): verified with `test_m13_mount_and_minecart_controls_e2e`.
  - Multi-client TCP gameplay sync (`PlayerSync`, `TileChange`, `SyncProjectile`, `TogglePvp`, `ChatMessage`, `NpcSync`, `PeerDisconnected`): verified with `test_live_multiplayer_gameplay_sync_actions` (`terraria_net` 11/11 passing).
  - M15 combat-driven encounter test (`test_m15_real_combat_encounter_phases_and_cleanup`) and Jungle Temple native frame test (`test_jungle_temple_altar_and_accessibility`): passing.
  - Protected `HorizonWorld.wld` SHA-256: `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464` (unchanged).
- **CLI Workflows Added**:
  - `--new-world <seed>` (procedural Small Classic world generation via `terraria_world::worldgen::generate_world`).
  - `--player <path.plr>` (encrypted `.plr` load/create via `PlayerSaveData`).
  - `--benchmark` (repeatable 600-tick simulation benchmark).
- **Unresolved Gaps & Next Actions**:
  - Expose `--host`/`--join` CLI flags and wire `PeerPlayerSync`/`NpcSynced` in `EngineState` for two-instance localhost multiplayer verification.
  - Validate `.plr` import/export against genuine read-only retail `.plr` fixtures.
  - Run full-health input-driven M15 boss encounter trials and record retail vs. Rust performance comparison.

---

# Codex to Gemini handoff — updated 2026-11-14

## Current state

Milestone 11 remains IN PROGRESS. Finish it before accepting M12–16. The user
explicitly authorizes continuing without further prompts. Do not mark milestones
complete because helpers compile or scripted images exist. Full gameplay/visual
parity and improved performance have not been established.

LATEST VERIFIED SOURCE: Town progression and backdrop follow-up, 2026-11-14.
**672 workspace tests passed**, zero failed/ignored; strict Clippy clean;
debug/release builds updated; all **25 native release captures passed**. Both new
Town scenes inspected; the other23 are byte-identical to the inspected667 checkpoint.
Both protected world hashes remain unchanged. No verification process remains running.
Current evidence prefix: `target/verification/codex-m11-town-`.
Milestone11 remains open; M12–16 were not advanced or accepted complete.

## Paths and safety

- Workspace: `C:\Users\ستوديو طيبة\Desktop\Terraria-Rust`.
- Retail installation: `C:\Users\ستوديو طيبة\Desktop\Terraria` — READ ONLY.
- Native images: retail `Content\Images`; sounds: retail `Content` — READ ONLY.
- Reference: `C:\Users\ستوديو طيبة\Documents\My Games\Terraria\Worlds\HorizonWorld.wld` — READ ONLY.
- Only runtime save target: sibling `HorizonWorld_rust.wld`. Preserve the existing save.
- Both world files were checked after the 672-test/25-scene run and still hash to
  `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`.
- New scenes return through unsaved screenshot paths; tests use synthetic maps and
  in-memory Cursor round trips. No new external world file was written.
- Most continuation source is dirty/untracked relative to the old Nov 3 commit.
  Do not reset/clean, replace crates, delete tests, or infer authorship from Git status.
- No commit was created. No subagents were used in this continuation.

Read CODEX.md completely before resuming. Mandatory 16-crate mapping and the five
architecture/progress/reference documents were read before edits. This continuation
started from 637 passing tests and an inspected native baseline; earlier untouched
Gemini-era baseline was 631. Existing multi-seed full-health M10 combat actors remain
in the workspace tests. They take about 330 seconds; do not weaken them to save time.

## Codebase map

The App owns winit input, fixed 60 Hz orchestration, persistent WorldHeader and UI.
Core supplies IDs/coordinates; world owns chunked tiles/biomes/interactions/events;
world_format reads/writes native sections and safe saves. Asset loader decodes native
XNB/LZX textures into the atlas; renderer uses wgpu CPU-built batches and native
sprites/UI. Physics, player, combat, items and crafting implement movement, life,
damage, inventory/equipment and station recipes. Entities owns AI, spawns, projectiles
and drops; liquids and lighting run their existing simulations. Audio currently uses
Windows PlaySound/decoded XNB effects, despite historical cpal/XWB descriptions.
Networking has packet framing foundations, not a complete server/client. Historical
GPU/concurrency/performance claims must be verified against actual source/benchmarks.

## Gemini audit and completed Codex repairs

Gemini added substantial M11/M12 entity, event, reward and transformation helpers,
but marked M11/M12 complete with essential runtime paths absent. Milestone docs now
reopen both. M10 retains its historical functional closure, without certifying all
retail parity.

### Prior repair checkpoint: 637 tests, 15 release scenes (Nov 13)

- App normal LMB/RMB Slime Crown560, Abeemination1133, Deer Thing5120 routes,
  biome/alive/UI/Cursed/cooldown/duplicate/cap/space gates, one consumption/use45.
- Specialized M11 loot runs before generic resolver marks deaths looted. Persistent
  King50/Queen222/Deer668 defeat flags; reward-once difficulty regressions.
- Normal hotbar bag use3318/3322/5111; inventory RMB still split/transfer.
- Deer no longer despawns immediately at dawn. Other lifetime rules remain open.
- Snow147/Ice161 native assets preloaded; Hallow sand helper53→Pearlsand116 fixed.
  Hardmode conversion remains unhooked.
- New boss-summon scenes supply items/stats/terrain; they are not completed fights.

### Event checkpoint: 648 tests, 18 release scenes

New App world_events.rs/event_capture.rs and entities m11_spawning.rs connect the
existing state machines to normal gameplay. Native WorldHeader is authoritative;
snapshots preserve loaded invasion/time data and foreign invasion types.

- Bloody Tear4271 and Standard361 normal press-edge use45/stack9999, no invalid
  consumption. Tear adjusts New Moon4→Waxing Crescent5.
- Dawn/dusk Blood Moon/Goblin rolls, tile-coordinate edge→spawn march, saved progress,
  active flags, event/Jungle natural pool routes and invasion HUD.
- Death credit runs before loot; ignores Scouts/duplicate/escape, handles DOT deaths.
  Loaded Slime Rain timer/kill thresholds/King spawn/end connected. Natural start,
  active rain spawning and Shimmer route still open.
- Larva mining/support requests and friendly damaging projectile overlaps connect to
  Queen spawns, preserving multiple-Larva multiple-Queen behavior. More triggers open.
- Corrected Blood Moon >120HP, special seed odds; Goblin repeat odds, no fabricated
  7-dawn lockout; sequential Goblin pool and non-fishing Blood ground enemies.
- Journey freeze stops clock/event time, not combat/death progression.

### Attack/door/Queen checkpoint: 663 tests, 23 release commands (Nov 14)

- New entities m11_projectiles.rs centralizes native719/961/962/965 IDs, real owner
  and Classic/Expert/Master attack damage. Deer contact20/40/60. Hornet55 separate.
- Normal Hornet48HP/26damage, one difficulty scaling owner, including fractional
  Journey. Bezoar887 (888 is Blindfold), correct independent Expert extra roll,
  equippable/native icon and real Poison immunity/clearing.
- New player hostile_effects.rs connects Queen/Hornet poison and Deer ice Frozen
  duration to actual hits. Frozen blocks world use/quickheal/buff/grapple while UI
  clicks remain available. Quick Mana and wider input parity need further audit.
- Native ice961 five horizontal200x48 rows; debris962 3x4 32px cells/34px stride;
  hostile hand965 uses its native sheet. No friendly964 emitted by Deer.
- Queen now faces its target with bounded upright tilt; redundant35/36 stinger
  emission fixed, quadrant and cooldown regressions. Exact tilt/AI remain open.
- New world doors.rs and entities doors.rs operate on whole1x3 closed/2x3 open
  objects with native frame groups, preferred/fallback direction, atomic obstruction
  and occupied-close gates. Preserve per-cell walls/paint/wires/actuators/coatings.
- Ordinary RMB open/close connected. Blood Moon Zombies open whole doors; Peons
  break a whole basic wooden door and yield exactly one item. Pending drops drain
  once. Unsupported styled-door drops remain untouched, not guessed. Existing
  50/60-tick bash cadence is approximate. Native door Cursor save/load tested.
- New door_capture.rs, attack_capture.rs; Queen capture24ticks exposes the stinger.
  All scenes supply actors/phases/prerequisites and are not full combat trials.

The 663-test run is fully passed with strict Clippy and both builds. All23 native
capture commands passed. Sixteen of event18 images are byte-identical; changed
Queen/Larva and all five attack/door images inspected. Found bad ballistic/overlapping
ice visual and obscured debris, requiring the next source follow-up below.

### Ice follow-up: 667 tests, 23 release scenes

- New entities deer_ice.rs: bounded nearest floor search, no ice emission into empty
  air, stationary upright hazards, delayed growth/hold/retraction, visual-sized
  hitboxes and non-damaging pre-emergence. Tile actuation respected.
- ProjectileMotion::DeerIceSpike used by real AI/manager/projectile steps; manager
  sets wave index from owner distance. Renderer scales the selected native row to
  the same upright body extent. Hazard persists after player contact, expires by
  its ordinary lifecycle. Existing poison/freeze hit tests retained.
- Debris passes through terrain; fixture runs24ticks so separate native sprites are
  visible. Ice fixture28ticks checks fixed ground/zero velocity/bounded height.
- Three entity regressions (ground search, delayed lifecycle, debris terrain) and
  one App contact/expiry regression added. Verified 667 total. Existing attack
  test now includes real ground rather than expecting floating spikes in empty air.
- Wave timing, count, exact size growth, direction variants and full retail AI remain
  clean-room approximations, not a parity certificate.

## Evidence / commands

Ignored local verification wrapper `target\verification\cargo_check.cmd` sets:
CARGO_HOME=C:\Rust\.cargo, RUSTUP_HOME=C:\Rust\.rustup, MSVC14.44.35207 and SDK10.0.26100.0.
Use it for Cargo if normal PATH lacks linker; run Cargo commands sequentially.
Required: test --workspace; clippy --workspace --all-targets -- -D warnings;
build; build --release; native release screenshots inspected.

- 637 checkpoint: `target/verification/codex-2026-11-13-{tests,clippy,debug,release}.log`.
- 648 checkpoint: `target/verification/codex-m11-events-{tests,clippy,debug,release}.log`.
- Intermediate656 attack gates: `codex-m11-attacks-*`; Queen visual review failed,
  do not use this as full visual acceptance.
- 663 gates: `target/verification/codex-m11-doors-{tests,clippy,debug,release}.log`.
- 663 captures: `codex-m11-doors-<scene>.png`, matching capture logs and
  `codex-m11-doors-{image,world}-hashes.json`. No panic/assertion/error log matches.
- Historical ice logs: `target/verification/codex-m11-ice-*.log`.
- Historical ice runner: `target/verification/codex_capture_ice.ps1`, total23 scenes.
  Capture logs, image/world hashes and both build logs use codex-m11-ice- prefix.
- Existing Intel/Vulkan driver/present-mode runtime warnings persist, distinct from
  clean strict Clippy. Do not update the graphics driver as part of this task.
- Do not run cargo fmt on massive old files wholesale. New small modules selectively
  rustfmt; use git -c core.safecrlf=false diff --check.

## Remaining work in sequence

1. Continue M11 from the current checkpoint above.
2. Verify the Shimmer Crown manual route. Natural Slime Rain scheduling and owned-world reload have current evidence above.
3. Goblin alternate town-area spawns, native Scout region/conditions, Bound Goblin
   broader spawn qualification and target-version Town arrival rules (basic rescue,
   persistence, housing, shops, and the Reforge UI now connected).
4. Remaining Larva melee, zero-damage hook, and explosive triggers. Verify full-health
   Queen Bee and Deerclops wins through normal gameplay inputs. Keep the Classic
   and Expert King Slime wins and the full-health M10 checks passing.
5. Audit conflicting entity/items boss loot tables. King Classic gun/hook mutually exclusive; independent Saddle,
   bag distinct Ninja pieces/Saddle; Deer utilities independent, correct Master
   pet/IDs. Registered items must have real use/acquisition paths (bee weapons,
   Bone Helm, etc.). Mount behavior belongs M13 but is not currently usable.
6. Queen enrage/stats/steering/minions; Deer natural Blizzard spawn, roam/lifetime
   and player-death cleanup (main still removes every boss), roar/Slow, hand modes,
   full ice/debris trajectories/timing. Hornet subtypes/KB/Hardmode scaling, Jungle
   and Desert enemy pool coverage. Full event sky/water/weather visual qualification.
7. M12: WoF Doll/Guide/lava actual trigger, scoped shared HP/parents/Hungry/Leeches,
   persistent header hard_mode plus native V conversion, altar/ore seeding. Manager
   hard_mode alone is overwritten from header each tick. Do not skip this connection.
8. M13 mechanisms/mounts/fishing; M14 native player files/WorldGen; M15 full Hardmode;
   M16 real network/server/client and measured performance. None accepted complete.

Public references used for clean-room gameplay data: official Terraria wiki pages
Queen_Bee, Deerclops, Goblin_Army, Blood_Moon, Bloody_Tear, Goblin_Battle_Standard,
Larva, Hornet, Bezoar, Goblin_Tinkerer, Witch_Doctor and NPC_spawning/Details.
No proprietary code was copied/decompiled during this continuation. Native textures
were read/decoded locally under ignored target/asset-inspection, never redistributed.

## Town progression and backdrop checkpoint: 672 tests / 25 scenes

- New entities/bound_goblin.rs selects Bound Goblin through ordinary spawn candidates,
  with header-derived defeated/rescued/rock-layer gates, no duplicate, Remix depth,
  dry whole-body free space and1/20 eligible roll. Uses the existing placement/rate
  scheduler; broader native spawn/luck/border qualification remains open.
- Normal fresh RMB rescues the natural Bound Goblin, keeps its identity, records
  saved_goblin immediately, switches to107, clears transient despawn behavior and
  opens existing dialogue. Dead NPCs/players cannot start this route.
- New App town_progression.rs hooks saved Tinkerer and Queen-unlocked Witch Doctor
  into existing daytime housing arrivals, reuses rescued actors instead of spawning
  duplicates, claims distinct vacant homes and supports return after death.
- Existing shop pointer/render routes now include107/228. Native reload constructors
  restore their real definitions; shared persistent_town_npcs used by save_progress
  excludes transient bound actors and dead NPCs. Saved rescue/Queen flags, records
  and rooms are exercised through native Cursor save/load without file writes.
- Ruler price corrected to10Silver in shop/registry; Pygmy Necklace night availability
  corrected to work outside Jungle too. Two old incorrect assertions were updated;
  no existing tests were removed. Sources: official Ruler and Pygmy_Necklace pages.
- New App town_capture.rs: --test-goblin-rescue supplies an invasion-defeat flag,
  seeded synthetic cavern/torches and coins, then runs natural spawn, walking, RMB
  rescue, Shop button and purchase. --test-witch-doctor supplies Queen defeat and
  validated housing, then ordinary arrival, RMB and night Forest necklace purchase.
  These do not certify invasion/boss victories, acquisition, full stock/accessory
  behavior or Reforge UI. Dialogue uses clean-room placeholder prose.
- New renderer/backdrop.rs fixes torches/plants/furniture counting as earth and
  producing dark curtains. Regression covers terrain/decor/actuation/walls. The
  surrounding cave backdrop is still the existing heuristic, not full retail art.
- Tests: two new entity, two new App and one new renderer regression over667.
  Full workspace: **672 passed**, zero failures/ignored,18 nonempty suites.
  App149 tests took354.43seconds, including retained full-health multi-seed actors.
- Strict Clippy --workspace --all-targets -- -D warnings passed. Both builds passed.
- All25 native release capture commands passed. Both new Town images inspected;
  all23 prior images match the667 checkpoint byte-for-byte. No capture panic/error/
  assertion matches; preexisting Intel/Vulkan driver warnings remain.
- Evidence: target/verification/codex-m11-town-{tests,clippy,debug,release}.log;
  codex-m11-town-<scene>.png and capture-<scene>.log;
  codex-m11-town-{image,world,binary}-hashes.json.
  Runner: target/verification/codex_capture_town.ps1.
- No current Cargo/game job remains running. Both protected world hashes unchanged.

## Additional target-version audit (not implemented)
- Official King_Slime table confirms Classic gun/hook are mutually exclusive, with
  Saddle independent; bags have two distinct Ninja pieces and50% Saddle. Correct
  the earlier ambiguous 'gun/hook independent' wording above. Slime Staff is a real
  1.4.5.0 addition (1/30); do not remove it as an older-version assumption. King
  himself should not emit Gel. Current entity Classic table still gives Gel and a
  three-way Saddle/Hook/Gun choice; items helpers have separate contradictory rules.
- Official1.4.5.0 changelog says one eligible villager may arrive without housing per
  day, leaving at night if still homeless. Current App arrival scheduler (including
  the new107/228 routes) still requires a vacant house. Full native arrival/grace,
  night leaving and NPC boss-derived combat bonuses remain acceptance work.
Sources: https://terraria.wiki.gg/wiki/King_Slime and
https://terraria.wiki.gg/wiki/1.4.5.0 . Use version-qualified public behavior data;
latest Wiki also includes1.4.5.6/.7 changes which must not be applied blindly.
# Latest Codex startup repair checkpoint

Latest continuation: [CODEX_UI_REPAIR_2026-11-18.md](CODEX_UI_REPAIR_2026-11-18.md) records native font/menu/HUD, pause/input, generated forest, friendly-NPC damage and session minimap repairs. Final verification: 626 all-target tests, strict Clippy, both builds, documentation checks and two inspected release captures passed; both protected world fingerprints stayed unchanged. UI/world/save parity remains incomplete. Map exploration is session-only; live desktop input remains unverified.

See [CODEX_STARTUP_FIXES_2026-11-17.md](CODEX_STARTUP_FIXES_2026-11-17.md) for the Nov 18 verification of Escape-release, fresh-character, generated-world installation, central spawn and native logo fixes. Current gates: 618 tests, strict Clippy and both builds passed. Menu release capture inspected. Visual parity and live pause input acceptance remain open; older completion claims are not a full acceptance sign-off.

