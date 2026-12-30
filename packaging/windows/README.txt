Horizon-T v1.4.5.0 — Standalone Windows Release Package
=======================================================

Horizon-T is a clean-room 2D sandbox game engine written in Rust, inspired by
Terraria v1.4.5.0. This standalone package runs out of the box with built-in
original procedural pixel-art visuals, synthesized sound effects, and looping
procedural music — requiring no external Terraria installation, no retail
assets, and no Rust toolchain.

Package Manifest
----------------
- terraria_rust.exe      Standalone Windows x86_64 release executable
- README.txt             Quick-start, verified controls, CLI options & scope
- LICENSE                Project license
- THIRD_PARTY_NOTICES.md Third-party and reference attribution notices

Quick Start
-----------
1. Extract this archive to any writable folder (paths with spaces are
   supported, e.g. C:\Games\Horizon T).
2. Launch terraria_rust.exe (double-click or run from PowerShell / Command
   Prompt from any working directory).
3. Horizon-T automatically selects its built-in standalone visual & audio
   assets when launched outside a source repository and stores profiles,
   worlds, and settings in a portable `user_data` folder beside the executable.

Verified Controls
-----------------
Menus:
- Up / Down / Mouse Wheel: Navigate options and scroll long player/world lists
- Left / Right:            Cycle selectors (Settings, Host World, Creation)
- Enter / Left-Click:      Activate selected row (scaled accurately with UI Scale)
- Esc:                     Back / resume gameplay
- Backspace / Typing:      Edit text and masked password fields

Gameplay:
- A / D (or Left / Right): Move left / right
- W / Space:               Jump
- S:                       Drop through platforms (or Toggle Shop in NPC dialogue)
- Left-Click:              Use held tool/weapon/item, mine, hammer orbs/altars,
                           cast/reel fishing
- Right-Click:             Place blocks/stations, open chests, talk to NPCs,
                           toggle/unlock doors & switches, use boss summons,
                           wiring tools/actuators/pumps, activate altars
- 1-9, 0 / Mouse Wheel:    Select hotbar slot
- I:                       Toggle Inventory
- C:                       Toggle Crafting Menu
- N:                       Toggle Full-Screen World Map (drag pan, wheel zoom, Home reset)
- M:                       Toggle Mount
- Q:                       Toggle Housing Suitability Query mode
- H:                       Quick Heal potion (or Nurse Heal while in Nurse dialogue)
- T:                       Next Guide tip (while in Guide dialogue)
- L / P / R:               Loot All / Deposit All / Quick Stack (while Chest is open)
- = / - (or Numpad +/-):   Zoom camera in / out
- F5:                      Quick-save owned character, world, and map exploration
- Esc:                     Open Pause Menu (with Settings & Save and Exit)

Note: Developer debug hotkeys (F1-F4, F6-F8) are disabled in normal play and
require explicitly passing `--dev-tools`.

Settings & Persistence
----------------------
- Settings Menu controls: Music Volume, Sound Volume (independent real-time
  mixer channels), Parallax toggle, VSync toggle, and UI Scale (0.75x - 1.50x).
- World Creation supports Classic / Expert / Master / Journey difficulty,
  Small / Medium / Large size, Corruption / Crimson evil, and custom text or
  numeric seeds. (CLI `--new-world <SEED>` generates a Small Classic world.)
- Saves live under `<exe_dir>\user_data` (or `--profile-dir <DIR>`).
- World saves use OS-level cross-process file locking (`.savelock`), an
  exclusive single-process world session lock (`.sessionlock`) preventing two
  Horizon-T processes from concurrently opening/overwriting the same owned
  `.wld`, unique per-save staging temp files (`<name>.tmp.<pid>.<seq>`), and
  atomic `.wld.bak` rotation. Explicit saves trigger on `F5` and `Save & Exit`
  (no unannounced background autosave). External/legacy `.wld` files are never
  overwritten directly; saving creates an owned copy.
- Owned progression state (Jungle Temple unlock before Golem defeat, active
  Moon Lord countdown) is staged BEFORE `.wld` publication in revision-bound
  3-slot `.prog-{rev%3}.htprog` sidecars alongside native `.wld` Lunar Tower /
  event flags, ensuring coupled recovery across write failures, interruptions,
  and `.wld.bak` restoration.

Command-Line Options
--------------------
- --profile-dir <DIR>       Use a custom profile/save/settings directory
- --world <FILE>            Explicitly open a specific `.wld` file
- --new-world <SEED>        Generate and launch a fresh Small Classic world
- --host <ADDR:PORT>        Host a Horizon-T TCP co-op server (e.g. 0.0.0.0:7777)
- --join <ADDR:PORT>        Join a Horizon-T TCP co-op server (e.g. 127.0.0.1:7777)
- --password <SECRET>       Optional session password for --host or --join
- --standalone-assets       Force built-in original assets (default for package)
- --reference-assets        Opt-in local reference asset loading (dev/owner use)
- --dev-tools               Enable developer F1-F4 / F6-F8 debug shortcuts
- --licenses                Print third-party notices and exit
- --inspect-player <FILE>   Inspect a `.plr` file read-only
- --import-player <FILE>    Import a read-only copy of a `.plr` into your profile

Multiplayer Scope
-----------------
- Uses the trusted local/LAN Rust-to-Rust `Horizon-T/terrain-17` TCP protocol
  with Host & Play world selection, masked Join password entry, streamed chunks,
  shared combat/crafting/mechanisms/pumps/fishing, and persistent guest profiles.
- Retail Terraria TCP server/client interoperability is NOT supported.

Format Compatibility Scope
--------------------------
- Supported: Native `.wld` v279–v315 read/write (tiles, walls, liquids, wires,
  actuators, pumps, chests, signs, tile entities, Hardmode & Lunar Pillar flags,
  Angler quests), audited v279/v315 `.plr` prefix inspection/import with
  byte-exact source archive.
- Out of Scope: Retail Terraria TCP multiplayer, native retail `.plr` export,
  and runtime editing of archive-only later `.plr` sections (banks, extra
  loadouts, saved buffs).
