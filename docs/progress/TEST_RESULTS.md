## v315 player interoperability verification — 2026-11-18

645 all-target tests passed, with zero failures or ignored tests. Strict Clippy, both builds, doctests and the documentation build passed. The final release executable previewed and imported the genuine v315 player, preserved the source archive byte for byte and captured the imported profile in player selection and at spawn with 100 life. Protected files matched their baseline hashes. [Evidence and limits](CODEX_V315_PLAYER_IMPORT_2026-11-18.md).

## Earlier open-source adaptation verification — 2026-11-18

640 all-target tests passed, 0 failed/ignored. Strict Clippy, both builds, documentation tests and a warning-free documentation build passed. Three final release captures were inspected; all three protected file digests stayed unchanged. External source-table comparison and independent .NET-encrypted synthetic player preview checks passed. The genuine v315 player file is rejected intentionally; retail import is not implemented. [Evidence and limits](CODEX_UPSTREAM_INTEGRATION_2026-11-18.md).

## Earlier frontend/save verification — 2026-11-18

632 all-target workspace tests passed, 0 failed/ignored; strict Clippy and debug/release builds passed. Final camera/session changes were followed by a fresh 24-test application run, also passing. Workspace documentation tests passed; nine final release captures were individually inspected. Both protected world hashes stayed unchanged. Hardware input and full parity remain unverified. [Current evidence and limits](CODEX_FRONTEND_SAVE_2026-11-18.md).

## Earlier UI repair verification — 2026-11-18

626 all-target workspace tests passed, 0 failed/ignored; strict Clippy, debug/release builds and workspace documentation checks passed. Two regenerated release captures were inspected; both protected world hashes stayed unchanged. Live desktop input remains unverified. See [UI checkpoint](CODEX_UI_REPAIR_2026-11-18.md) for commands, logs, captures and remaining boundaries.

# Test Execution Results

| Date | Suite | Passed | Failed | Skipped | Status | Details |
|---|---|---|---|---|---|---|
| 2026-10-31 | Pre-flight Environment | 2 | 0 | 0 | PASSED | Reference directory & git verification passed. |
| 2026-11-03 | Untouched workspace baseline | 148 | 0 | 0 | PASSED | Completed mandatory onboarding before source changes. |
| 2026-11-03 | Milestone 10 functional checkpoint | 169 | 0 | 0 | PASSED | Strict Clippy, debug/release builds and inspected GPU scenes; see MILESTONE10_CHECKPOINT.md for scope and remaining acceptance. |
| 2026-11-04 | Milestone 10 parity continuation | 193 | 0 | 0 | PASSED | Strict Clippy, debug/release builds and 13 inspected release captures; see MILESTONE10_PARITY_2026-11-04.md for scope and remaining acceptance. |
| 2026-11-04 | Milestone 10 resumed parity audit | 221 | 0 | 0 | PASSED | Strict Clippy, both builds, 20 live release scenes, full-health input-driven fights, shared worm health, one-time death loot, potions, pets and UV seam fixes. Retail parity acceptance remains open. |
| 2026-11-04 | Milestone 10 rewards, visuals and first-fight audit | 233 | 0 | 0 | PASSED | Strict Clippy, both builds and 28 inspected release captures; placed/mined/saved trophies and relics, vanity masks, evil size variants, native armor effects, single-hit projectile immunity fix and first-fight equipment victories. Retail parity acceptance remains open. |
| 2026-11-04 | Milestone 10 seed encounters and gravity | 244 | 0 | 0 | PASSED | Strict Clippy, both builds and 32 inspected release captures; reversed gravity, Worthy Brain/Eater and Celebration segment rules. Retail parity acceptance remains open. |
| 2026-11-04 | Milestone 10 rare reward use paths | 255 | 0 | 0 | PASSED | Strict Clippy, both builds and 36 inspected release captures; Ancient Shadow armor, Burger, Pig Man, Tentacle Spike and DOT reward preservation. |
| 2026-11-05 | Milestone 10 continued seed/stat audit | 259 | 0 | 0 | PASSED | Strict Clippy, both builds and 36 inspected release captures; Worthy sizes/spit protection and encounter bonuses, Blood Crawler stats, projectile NPC contact cleanup. Retail parity acceptance remains open. |
| 2026-11-05 | Milestone 10 saved Journey difficulty and scaling | 271 | 0 | 0 | PASSED | Strict Clippy, both builds and 41 inspected release captures; preserved power records, fractional evil encounter scaling, wound/link preservation, difficulty loot gates and copper-precise coin/bag handling. Full Journey/seed parity remains open. |
| 2026-11-05 | Milestone 10 sparse worlds and progression materials | 277 | 0 | 0 | PASSED | Strict Clippy, both builds and 43 inspected release captures; sparse Skyblock Eater flight, whole-world condition checks, once-per-scan missing-Dungeon brick/wall rewards, native icons/walls, both placement inputs and non-destructive wall updates. All 41 previous captures are byte-identical. |
| 2026-11-05 | Milestone 10 interactive Journey difficulty | 281 | 0 | 0 | PASSED | Strict Clippy, both builds and 45 inspected release captures; native Journey toggle, slider/presets, live wounded encounter changes, saved power preservation, explicit unavailable state and pointer capture through release. Endpoint click defect found in live capture and covered by a regression. Full Journey menu and retail layout qualification remain open. |
| 2026-11-05 | Milestone 10 Remix enemy definitions | 285 | 0 | 0 | PASSED | Strict Clippy, both builds and 47 inspected release captures; Remix/Zenith common-enemy stats, sizes, coins, Journey wound/link preservation and corrected Face Monster walking caps. The first-fight actor now uses a wider running path; Brain finishes at 5237 ticks, 193 HP (minimum 185), without altering equipment or combat rules. |
| 2026-11-06 | Milestone 10 heated blocks and Obsidian Skull | 290 | 0 | 0 | PASSED | Strict Clippy, both builds and 49 inspected release captures; Burning contact/DOT/regen and movement, occupied slope/half-block geometry, actuated-block exclusion, Obsidian mining, furnace recipe and inventory equipment. Skull grants one defense and fire-block protection while lava still hurts. Forty-six of 47 prior captures remain byte-identical. |
| 2026-11-06 | Milestone 10 Meteor Heads and painting | 298 | 0 | 0 | PASSED | Strict Clippy, both builds and 52 inspected release captures; independent Meteorite threshold, phasing Meteor Heads, pre/Hardmode difficulty definitions and rewards, contact On Fire and liquid extinguishing, native painting pickup/placement/mining and in-memory world round trip. Default new-world frame bitmap now includes implemented framed objects; loaded bitmaps remain verbatim. Thirty-nine of 49 prior captures are byte-identical; all changed images were inspected. |
| 2026-11-06 | Milestone 10 crater metadata and explosive gates | 303 | 0 | 0 | PASSED | Strict Clippy, both builds and 55 inspected release captures; crater paint/coating/slope/wall clearing with wire preservation and full in-memory save round trip, 36-tile persistent-object/altar exclusion, active NPC protection, Obsidian blast recovery, Hardmode-only Meteorite blasts and protected object supports. Live captures exposed missing native altar/Obsidian assets; loading and atlas assertions now cover them and common walls. Forty-three of 52 previous captures are byte-identical; changed and new scenes were inspected. |
| 2026-11-06 | Milestone 10 Meteor Shower and saved time freeze | 312 | 0 | 0 | PASSED | Strict Clippy, both builds and 57 inspected release captures. Native ore projectiles, impact damage/fire, functional-versus-vanity Meteor armor protection, one-time ore drops, NPC DOT/fire immunity/extinguishing, sparse-world fallback and saved Journey time freeze verified. All 55 earlier captures are byte-identical. Cadence/launch geometry, exact retail collision and sundial/moondial integration remain open. |
| 2026-11-06 | Milestone 10 evil crafting and Unholy Arrows | 318 | 0 | 0 | PASSED | Strict Clippy, both builds and 59 inspected release captures. Mixed-stone Furnace recipe, both placement inputs, full-object mining/support removal, atomic crafting on output overflow, ammo-slot ingredients and current Unholy Arrow recipes/firing/piercing/falloff verified. Wooden Bow base data corrected. Fifty-six of 57 earlier captures are byte-identical; changed Skeletron image inspected. Menu labels/pagination remain under audit. |
| 2026-11-06 | Milestone 10 real crafting menu and recipe access | 323 | 0 | 0 | PASSED | Strict Clippy, both builds and 61 inspected release captures. Display and click selection share actual recipe data and layout, with names/counts/ingredients/native icons, previous/next/wheel navigation, current-page Enter crafting, clamped empty/shrinking lists, inventory/world pointer capture through release and one action per click. New scene checks reach the Furnace recipe beyond page one. All 59 previous captures are byte-identical. Full retail inventory layout/controls remain unqualified. |
| 2026-11-08 | Milestone 10 target-version rules and material coverage | 328 | 0 | 0 | PASSED | Strict Clippy, both builds and 63 inspected release captures. Sparse Eater flight no longer incorrectly requires the later Skyblock seed gate; the strict density boundary updates live segments. Furnace/arrow Any Wood groups, native material placement/mining, registered sell prices and atomic deterministic atlas repacking verified. Forty-seven of 61 previous captures are byte-identical; all 14 changed and two new scenes inspected. Original world fingerprint unchanged. |
| 2026-11-08 | Milestone 10 Flaming and Jester arrow use paths | 336 | 0 | 0 | PASSED | Strict Clippy and both builds passed. Fourteen current release captures include both new arrow scenes, both crafting-menu pages, Unholy Arrow/Furnace, all four full-health combat trials, fire/impact, Skeletron and surface. Ten of 12 rerun prior scenes are byte-identical; both changed menu pages and both new scenes inspected. Sixty-five scenes are cumulatively verified; 51 retain the prior checkpoint captures. Arrow ammo-slot priority, fire/extinguishing, infinite piercing/falloff and two-substep/two-second Jester motion covered. Original world fingerprint unchanged. |
| 2026-11-08 | Milestone 10 evil trees and support recovery | 340 | 0 | 0 | PASSED | Strict Clippy and both builds passed. Sixteen current release captures include both new evil-tree scenes, natural evil terrain, wood materials, crafting/Furnace, all four combat trials, Skeletron, both new arrow types, Hardmode blast and surface. All 14 rerun prior images are byte-identical; both new scenes inspected. Sixty-seven scenes are cumulatively verified. Native evil tree art, support-based wood, real axe cadence/pickup, protected neighbor and one-time support-removal recovery tested. Original world fingerprint unchanged. |
| 2026-11-08 | Milestone 10 harvested evil wood bow use paths | 341 | 0 | 0 | PASSED | Strict Clippy and both builds passed. Twelve current release captures include both new bow scenes, evil trees, crafting-menu pages, three special arrow types, Skeletron, evil gear and surface. All ten rerun prior images are byte-identical; both new scenes inspected. Sixty-nine scenes are cumulatively verified. Real tree material is consumed by UI bow crafting and normal firing uses the registered stats/cadence and finite supplied ammo; station/ammo remain explicit fixture prerequisites. Original world fingerprint unchanged. |
| 2026-11-08 | Milestone 10 encounter retreat and split reward lifecycle | 351 | 0 | 0 | PASSED | Strict Clippy, both builds and all 71 release scenes passed. All 69 previous images are byte-identical; both new retreat scenes inspected. Separate worm/Brain retreat and depth/distance removal replace the arbitrary timer. Split isolation, pending-death traversal, no-loot despawn, abandonment without false victory and victory after an earlier split escaped are covered. All four full-health input-driven combat trials remain passing. Exact retail retreat steering, biome-cache timing and broader respawn/off-screen behavior remain unqualified. Original world fingerprint unchanged. |
| 2026-11-08 | Milestone 10 Remix Devourer length and spawn occupancy | 355 | 0 | 0 | PASSED | Strict Clippy, both builds and 15 current release captures passed. Eleven of 13 rerun prior images are byte-identical; changed Remix/Zenith and two new Classic/Remix Devourer scenes inspected. Seventy-three scenes are cumulatively verified. Double body count preserves one shared HP/loot pool; Devourer occupancy uses 3.5 slots with zero-cost bodies/tail and is exercised by the real spawn check. Other NPC costs, overall cap/cadence and full spawning parity remain open. Original world fingerprint unchanged. |
| 2026-11-09 | Milestone 10 responsive biome context | 362 | 0 | 0 | PASSED | Strict Clippy, both builds and all 74 release captures passed. All 73 previous images are byte-identical; the new walking boundary scene was inspected. Tile movement, biome-contribution edits and world replacement refresh context before the old periodic delay; raw chunk writes retain a fallback. Original world fingerprint unchanged. |
| 2026-11-09 | Milestone 10 fractional and local spawn occupancy | 365 | 0 | 0 | PASSED | Strict Clippy, both builds and 17 release captures passed, including all four combat trials. Fourteen rerun images are identical; changed Eater first/repeat trials and split scene inspected. All 74 scenes remain cumulatively verified. Audited variant/boss costs, zero-cost worm segments/hands and active-region overlap replace global physical counts. Overall spawn cap, cadence and broader conditions remain open. Original world fingerprint unchanged. |
| 2026-11-09 | Milestone 10 evil ground pools and surface scheduling | 373 | 0 | 0 | PASSED | Strict Clippy, both builds and all 76 release captures passed. Sixty-four of 74 previous images are identical; all ten changed and two new ground-pool scenes inspected. Foreground/ore/Remix pool gates, sequential Crimson/variant weights, Devourer attempt chance, day/night evil surface schedules, fractional caps, population rounding and cached independent Meteorite context verified. All four unchanged full-health combat actors passed. Other environments and activity/safe-wall/Town NPC gates remain open. Original world fingerprint unchanged. |
| 2026-11-11 | Milestone 10 safe walls and live housing feedback | 378 | 0 | 0 | PASSED | Strict Clippy, both builds and 20 current release captures passed, including all four full-health combat trials. Seventeen rerun prior images are byte-identical; new safe-spawn and real valid/invalid housing scenes inspected. Seventy-nine scenes cumulatively verified. Safe/unsafe/echo wall classification now governs housing and selected spawn cells. Fixed ignored housing flag, incorrect valid-result color and clipped feedback. Original world fingerprint unchanged. |
| 2026-11-11 | Milestone 10 special spawn gates and Shadow Candle effects | 384 | 0 | 0 | PASSED | Strict Clippy, both builds and all 82 release captures passed. All 79 previous images are byte-identical; three new tick-selected idle/held/placed effect scenes inspected. The real app supplies a 300-tick activity context, center-wall and nearby-town gates, with held/lit Shadow Candle override and native buff/item/tile art. No NPC HP or world seed is changed by these fixtures. They supply candle items/tiles and do not certify acquisition or valid furniture placement. Original world fingerprint unchanged. |
| 2026-11-11 | Milestone 10 Shadow Candle furniture, Graveyard crafting and lighting | 392 | 0 | 0 | PASSED | Strict Clippy, both builds and all 87 release captures passed. Eighty of the previous 82 images are byte-identical; two candle effect images and five new input/crafting/darkness scenes inspected. Tests exercise both placement buttons, press-edge activation, mining/pickup, background preservation, saved on/off frames, six/seven tombstone and sunflower conditions, both separate bar recipes, atomic failure and real crafting-menu clicks. Native tombstone/flame art and placed/held cyan light are present. Original world fingerprint unchanged. Full-bright player/liquid rendering found in darkness remains the next visual fix; full Graveyard behavior is not certified. |
| 2026-11-11 | Milestone 10 post-render lighting/liquid review and clean baseline | 392 | 0 | 0 | PASSED | Re-verified untouched baseline: 392 workspace tests passed, strict Clippy clean, debug and release builds passed, `baseline_check.png` captured and inspected. Verified post-candle lighting/liquid fixes against `m10-392-image-hashes.json`: 76 of 87 scenes byte-identical and all 11 changed scenes inspected (`m10-392-render-image-hashes.json`). Avatar, held items (with gravity flip), and Water/Honey now sample scene lighting (`0.05..=1.0`), Lava/Shimmer remain emissive, held Torches use tile registry light, held Torch/Shadow Candle quench on liquid contact, and `Flame_17` stays luminous. `HorizonWorld.wld` SHA-256 (`2AD86C91A8...DD86464`) unchanged. |

| 2026-11-12 | Milestone 10 final closure & logged verification | 492 | 0 | 0 | PASSED | Archived logs (`m10-final-{fmt,clippy,doc,doc-tests,tests,debug,release,sha256}.log`): `492` passed across `19` suites, `fmt --check`, `--all-features` strict Clippy, `doc --no-deps`, `--doc` tests, debug/release builds, `87` GPU release captures (`CAPTURED_SCENES=87`), `hotbar_left_held` edge-trigger fix, dead-player LMB/RMB guard, `sample_point_liquid` held-light quench, and Dryad/Clothier (`NPC_20`/`NPC_54`) preload. `HorizonWorld.wld` SHA-256 unchanged (`2AD86C91A8...DD86464`). |
## 2026-11-13 Codex runtime audit and repairs

| Checkpoint | Passed | Failed | Ignored | Evidence and limits |
|---|---|---|---|---|
| Untouched Gemini-era workspace baseline | 631 | 0 | 0 | `target/verification/codex-2026-11-13-baseline-tests.log`; old release baseline surface captured/inspected. |
| Final M11 runtime repair batch, including Snow/Ice textures | 637 | 0 | 0 | `target/verification/codex-2026-11-13-tests.log`; 18 nonempty suites, retained multi-seed combat actors. Strict Clippy and debug/release builds passed. |

Fifteen final release captures passed. Thirteen match the earlier inspected repair
captures byte-for-byte; the changed Deerclops and Brain first-trial scenes were
inspected again. Surface matches the untouched baseline. Both protected world
hashes remain `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`.

Fixes cover normal M11 boss summons, specialized loot priority/idempotence, saved
defeat flags, hotbar bags, daytime Deerclops, native Snow/Ice preloads and correct
Pearlsand conversion. The audit reopened premature M11/M12 completion claims:
event/spawn integration and persistent Hardmode progression are still incomplete.
These checks do not certify full retail parity or measured performance improvement.
See [the handoff](CODEX_TO_GEMINI_HANDOFF_2026-11-13.md) for exact logs, capture
inventory, source changes, fixture limits and next steps. The full historical
87-scene matrix was not rerun in this batch.

### Nov 13 M11 event integration checkpoint

648 workspace tests passed (0 failed/ignored), strict Clippy clean, debug and release
builds passed. Eighteen release captures passed: Blood Moon, Goblin Army, Larva and
Jungle spawn scenes inspected; fourteen rerun old scenes are byte-identical to the
prior inspected checkpoint. Both protected world hashes remain unchanged. Eleven
new tests cover real LMB/RMB item use, invalid uses, clock/freeze/march, one-time
kills including DOT/despawn/Scout boundaries, active/completed invasion Cursor
round trips, Larva mining/projectiles/multiple Queens and spawn reachability, plus
natural event probability/health boundaries. Corrected old ground-pool assertions
exclude critters and fishing monsters; Goblin weights use sequential selection.
Logs and limitations: [handoff](CODEX_TO_GEMINI_HANDOFF_2026-11-13.md), continuation
section. M11 is not accepted complete; full AI/reward/event/NPC/encounter parity
and later milestones remain open.

### Nov 14 M11 attacks, complete doors and ice-wave checkpoint

667 workspace tests passed, zero failed/ignored. Strict Clippy clean; debug/release
builds passed. All23 native release captures passed. Initial review of the663-test
batch found inverted Queen/stinger visibility and ballistic overlapping ice issues;
these were corrected before this checkpoint. The two final changed ice/debris
images were inspected; other21 match previously inspected images byte-for-byte.
Both protected world hashes remain unchanged. Logs use `codex-m11-ice-` prefix in
`target/verification`; capture runner is `codex_capture_ice.ps1`.

Coverage includes native boss attack IDs/mode damage/ownership, actual poison and
Frozen hits, equipped Bezoar immunity, one-time Hornet scaling, Queen upright/cadence,
whole door opening/closing/bashing/drop/background preservation and native Cursor
round trip, fixed-ground ice growth/hitboxes/contact persistence/expiry and debris
terrain passage. Scenes supply actors/phases/items; they do not establish completed
M11 combat, exact retail AI, all event visuals, acquisition or performance gains.
M11 remains open; see the updated Gemini handoff for the next runtime gaps.

### Nov 14 M11 Town progression and cave backdrop checkpoint

672 workspace tests passed (0 failed/ignored,18 nonempty suites); App149 tests took
354.43seconds including all existing full-health multi-seed combat actors. Strict
Clippy clean, debug/release builds passed. All25 native release captures passed:
two new Town scenes inspected, all23 older images match the667 checkpoint byte-for-byte.
Both protected world hashes unchanged; no capture panic/error/assertion matches.
Logs, binary/image/world hashes use target/verification/codex-m11-town- prefix;
runner codex_capture_town.ps1. An initial run exposed an old incorrect necklace
assertion, corrected before the final passing run; no tests removed.

New coverage exercises real natural Bound Goblin selection, walking/RMB rescue,
native saved flag/records/rooms, distinct houses/post-death return, actual Tinkerer/
Witch Doctor shop clicks/purchases and decorative-tile cave backdrop classification.
Current scenes supply progression flags/coins/terrain; they do not certify completed
M11 fights, full native shops, Reforge UI, all1.4.5.0 Town arrival rules or performance.
M11 remains open; M12–16 have not advanced. Updated Gemini handoff records exact
source changes, fixture limits and prioritized remaining work.
