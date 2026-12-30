# Milestone 10 parity continuation — 2026-11-04

This supersedes the 169-test functional checkpoint. Milestone 10 remains open;
Milestones 11–16 have not been implemented or accepted by this continuation.

## Verified checkpoint (updated 2026-11-11)

- 392 workspace tests passed; zero failures. Existing tests remain present.
- Strict workspace/all-target Clippy passed with zero warnings.
- Debug and release builds passed; both executables are updated.
- Eighty-seven inspected GPU scenes cover surface, natural evil terrain, orb weapons,
  inventory, evil rewards, evil gear, Classic/Expert Eater, split Eater, Brain,
  Brain phase 2, evil enemies, meteor, Skeletron, two complete combat trials and
  four vanity pets, trophy/relic placement, two masks, small/big enemy variants,
  both armor effects, two first-fight equipment trials, four Worthy/Celebration encounters,
  Ancient Shadow armor, rare rewards/food, Pig Man, Tentacle Spike, four Journey
  encounters, one Legendary encounter, sparse Skyblock flight, no-Dungeon materials,
  two interactive Journey difficulty scenes, Remix/Zenith enemies, two heated-block scenes,
  natural Meteor Heads, contact fire, the Sea of Silence painting, crater metadata
  pre/Hardmode explosive gates, Meteor Shower, an unprotected meteor impact,
  mixed-stone/mixed-wood Furnace placement, Unholy Arrow crafting/firing, two actual
  crafting-menu pages, sparse Eater flight without a seed flag, all eight Any Wood
  alternatives, Flaming/Jester arrow use paths, both evil tree types, evil wood bows
  both evil-boss retreat scenes, Classic/Remix Devourers, a live biome-edge walk
  and both evil ground pools below the player-biome threshold, safe-wall spawn
  protection, actual valid/invalid housing queries and three special-spawn effect
  scenes, candle placement/toggling/mining, both evil-bar candle recipes and a
  candle darkness scene. All 87 scenes were recaptured, including all four unchanged
  full-health combat actors. Eighty of the previous 82 images are byte-identical;
  two candle effect images and five new scenes were inspected.
  Images: workspace-root `m10_current_*.png`.
- Current logs: `target/verification/m10-current-{tests,clippy,debug,release}.log`
  and `capture-current-*.log`. Historical 221-test logs remain `m10-resume-*.log`;
  the 193-test logs remain `m10-final-*.log`.
- Original world SHA-256 remains
  `2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`.

Screenshots run real simulation/rendering, but the explicit test scenes script
loadouts, positioning and selected deaths. The natural-evil scene uses existing
terrain and real hammer destruction with a preset counter and temporary immunity.
The four combat trials start with full-health bosses and use ordinary movement,
aiming, weapon use and consumable healing. They neither force NPC deaths nor
grant immunity. A respawn counter rejects deaths, including simultaneous boss
victory/player death. Two supplied Meteor armor/Space Gun/potion loadouts model
repeat fights. Two additional trials use Gold armor and pre-evil-boss equipment:
Ball O' Hurt for Eater and purchased Minishark for Brain, with real ammunition/healing
consumption. The current captures display the run's tick/HP results; older numeric
results are superseded when spawn behavior changes. These qualify
controlled combat with first-fight equipment, not acquiring that equipment in an
ordinary playthrough. The previous Brain actor had a narrow survival margin and
died after the Face Monster movement correction. Its revised ordinary movement
uses a wider arena path for sustained running; this is not multi-seed qualification.
A Musket actor and an earlier Minishark actor died; they
were not counted as passing qualification.
These are controlled arenas, not an unscripted complete playthrough or exact
retail timing certification. Scenes return before autosave; no active save was reset.

## Changes since the first checkpoint

- Eater uses 67 Classic/Journey or 72 Expert/Master segments, difficulty-specific
  combat statistics, independent split links and isolated-fragment cleanup.
  Brain/Creepers use difficulty-specific statistics, shield transitions,
  Expert/Master mirages and contact debuffs.
- First orb/heart guarantees the firearm/ammunition pair; subsequent objects use
  the five-entry reward table. Guns consume ammo. Rotted Fork/shockwave,
  Ball O' Hurt/chain, Crimson Rod/rain and both light pets have live use paths.
- Modern meteor gating now follows evil-boss defeat rather than orb destruction:
  first defeat queues a meteor, repeat defeats can queue another, and midnight
  checks enforce the boss gate, surface-ore cap and protected impact locations.
  This intentionally corrects the older roadmap's historical orb-trigger policy.
- Expert/Master bags, Scarf damage reduction, Brain of Confusion dodge/retaliation,
  contact debuffs, Panic Necklace and Band of Starpower are functional. Hostile
  projectiles now damage the player through the same hit path as contact damage.
- Inventory/equipment/ammo slots can be manipulated in the live UI. Evil tools
  and armor recipes, statistics, set bonuses and health regeneration were corrected.
- Native armor body sheets now load from the retail Armor directory. Correct
  Meteor/Crimson/Shadow/Jungle head/body/leg IDs replace incorrect Cobalt sprites
  and tinted-shirt substitutes. Canonical starter/NPC/item IDs were audited.
- Lighting checks terrain above the viewport, respects surface depth and nighttime,
  and supports transient light pets. Underground gaps no longer expose sky color.
- Save round trips preserve unmodeled header tail data, persistent NPC records,
  shimmer NPC data, pressure plates, bestiary, Journey sections and tile coatings.
  An in-memory integration test compares preserved sections of the actual v315
  reference file byte-for-byte without writing that file.

## Work completed during this resume

- Biome scans now cover 169x124 tiles, acquiring each chunk once. Evil detection
  requires 300 qualifying tiles, includes infected sand/ice/jungle variants and
  accounts for Hallow/sunflower suppression. Snow/desert use 1500 tiles; Jungle
  uses 140 vegetation tiles rather than mud or harvested wood.
- Mining uses registered tool cadence and power. Evil pickaxes also deal melee
  damage. Remaining Copper Axe/Broadsword registry IDs were corrected.
- Falling and self-inflicted blasts use defense, immunity and accessory effects;
  water/honey/shimmer and Lucky Horseshoe cancel fall damage. Zero-knockback hits
  preserve momentum instead of freezing worms and bosses.
- Eater uncoils at spawn, has larger Expert/Master segments and difficulty-scaled
  movement, and follows a ballistic arc near the player in air. Vile Spit uses
  head/body eligibility, depth/background-wall restrictions, line of sight and
  increased firing frequency as head health falls. Expert/Master explosives
  receive the 80% reduction before defense.
- Creepers have independent approach/charge/return state. Biome escape tracking
  has a separate counter and cannot overwrite their attack timers.
- Devourers have shared health, distinct head/body/tail defenses and damage, and
  10–14 segments. Giant Worms now share health too. Their links survive storage
  reordering; losing the head despawns followers without loot or new heads.
- NPC deaths have one reward resolver. Shared worms pay once; Eater partial
  kills pay per-segment coins and materials. The final Expert/Master segment's
  money is paid by its bag, without duplication. Eater victory also awards
  healing potions. Evil materials use chance rolls instead of guaranteed drops.
- Evil spawn positions/species use seeded rolls rather than a repeating rotation.
  The exact retail conditional spawn weights remain unqualified.
- Hearts/mana stars restore stats through pickup events even with a full inventory.
  Healing potions work through H and item use, consume stock and enforce 3600 ticks
  of Potion Sickness. Native debuff icons show remaining time. The placed-bottle
  recipe produces one Healing Potion from two Lesser potions and a Glowing Mushroom.
- Native vanity companions are usable: Baby Eater, Baby Face Monster, Eater of
  Worms and Spider Brain. One vanity pet can coexist with one light pet. Master
  boss pet drops are separate 25% rolls. Walking companions land/fly back to their
  owner; the segmented companion keeps a linked trail.
- Frame UVs use texel centers, removing atlas-padding seams at fractional zoom.
  Missing material/currency sprites were added, including Rotten Chunk, Vertebra,
  Worm Tooth and gold/platinum coins.
- Evil trophies and Master relics now place through both mouse actions, consume
  one item only on success, retain native style/facing frames through save/load,
  and recover once when any component is mined. Removing a relic support drops
  the complete object without clearing adjacent objects. Placement validates all
  cells, backing walls or floor support, liquids, bounds and player overlap before
  writing. Native relic pedestals and floating statues render separately.
- Three vanity armor slots are accessible through the inventory. Both boss masks
  use native head sheets; social equipment changes appearance without altering
  defense or functional set bonuses. Shadow afterimages/native dust and Crimson
  red bubbles/regeneration pulses are connected. Their history/particle storage
  is bounded and resets across teleports; precise retail particle timing is unqualified.
- Little/normal/big Eater of Souls and Crimera now have their distinct negative
  network variant IDs, difficulty-specific life/damage/defense/knockback/money,
  collision size and native sprite scale. Natural seeded spawning checks their
  complete hitboxes; exact retail variant weights remain unqualified.
- Single-hit projectiles now ignore and do not apply the NPC piercing/melee
  immunity timer. The final hit of a piercing projectile follows the same rule.
  Independent rapid bullets no longer lose damage to an unrelated cooldown.
  Regression tests cover simultaneous/adjacent bullets, existing immunity,
  absence of newly applied immunity and continued protection against piercing hits.
- Worthy/Zenith encounters upgrade ordinary difficulty, use 40 Creepers, the
  Brain's defense/damage/movement changes, opaque damaged-phase mirages and
  forced inverted gravity during phase two. Reversed player gravity supports
  ceiling landing, jumping, fall damage, liquid gravity and native sprite inversion.
  Gravity restores after the encounter; leaving the top of the world is fatal.
- Worthy Eater segments retain extra defense when split; heads/body spit follow
  the Worthy underground/wall rules, and defeated heads release a spitting Big
  Eater with the active-boss stat bonus. Celebration-only segments and hitboxes
  are half size; Worthy takes precedence. Tests cover these rules and real tick
  integration. Seed screenshot scenes script setup; the inverted-Brain scene
  grants temporary immunity and is visual/physics evidence, not a combat trial.
- Worthy Eater head/body/tail sizes and the Brain's size now use their native
  scale changes. Split promotion updates head/body size without changing the
  segment's center. Worthy Vile Spit moves faster and cannot be destroyed above
  surface. Eaters of Souls already present when the boss appears now gain the
  encounter bonus and fire once per second; the bonus ends proportionally without
  healing them when the encounter ends. Their firing timer is separate from animation.
- Ancient Shadow armor drops one of three pieces from a shared chance roll.
  Its pieces mix with modern Shadow armor for defense/crit/movement bonuses;
  complete visible sets use native sheets and faceless afterimages. Mixed visual
  sets retain functional bonuses without incorrectly emitting a matching-set trail.
- Evil enemies now roll Tentacle Spike and Monster Meat independently, with the
  Constant/Zenith drop-rate changes; Eaters/Crimeras can also drop Burgers.
  Tentacle Spike embeds once per swing, supports five independently expiring
  nine-second stacks and deals three DPS per stack without defense or hit-immunity
  side effects. Shared-worm/boss DOT deaths reach the reward/progression pass once.
- Burger can be consumed with either mouse action or B, grants eight minutes of
  Exquisitely Stuffed, applies combat/movement/mining/Expert-regeneration bonuses,
  shows the native icon and can be canceled there. Monster Meat activates Pig Man
  through the existing one-vanity-pet path, with native walking/flying frames.
  Food strips now use one animation frame for inventory/drop icons.
- Blood Crawler forms use eight defense and difficulty-specific knockback
  resistance. Vile Spit is consumed by player contact without generating enemy loot.
- Journey's saved power record now decodes the two-part difficulty slider mapping.
  Updating it preserves other power bytes; unsupported/truncated/duplicate records
  reject edits atomically. Synthetic full-world serialization round-trips the change
  in memory. The read-only reference remains byte-identical through its existing test.
- Evil encounter definitions scale from 0.5x through fractional Journey settings
  and the Worthy factor upgrade. Live changes preserve wounds, phases, linked
  segments and pending shared damage. Worm health bars track their adjusted total.
  Expert/Master AI and reward gates use the effective factor while retaining raw
  Journey world mode. Coin values retain copper precision, including the final
  Eater segment/bag handoff and Legendary values. Exact fractional/boss rounding
  and broader Journey behavior still require retail qualification.

- Whole-world chunk scans count real active tiles without padded chunk cells and
  detect Dungeon material/altar presence. Sparse worlds let Eater heads
  steer through open sky; the cached condition refresh updates existing segments.
  Evil-boss completion in worlds lacking Dungeon material awards one matching
  brick palette (500–600) and three cursed wall stacks (400–500 each), once until
  the next condition refresh. Dungeon presence suppresses the award in all modes.
  All palettes have native icons/terrain/walls. Both mouse actions place them;
  failed placement preserves stock, and walls preserve foreground/liquids/wires/coatings.
  The additional scenes use small synthetic worlds in memory, with a scripted
  defeat for material presentation; they do not establish combat qualification.
  The Eater density rule now applies without the Skyblock seed flag, matching
  1.4.5.0; the seed-only restriction belongs to 1.4.5.4. Exactly 10% active tiles
  disables flight, and the ordinary update refreshes already spawned segments.

- Journey worlds expose an in-game difficulty panel using the native toggle icon.
  The slider and presets update the preserved power record and live evil encounters.
  Wounds/phases/links persist; unavailable record schemas disable editing. Pointer
  capture blocks world actions until release, including dragging outside the panel.
  This implements difficulty controls, not every Journey power or retail UI layout.

- Remix/Zenith enemy definitions apply the seed's size/stat/coin changes once,
  including variants and live Journey templates. Shared Devourer health and pending
  damage survive rescaling. Face Monster walking caps distinguish ordinary and
  Remix worlds. Flyer rushing/retail timing remain unqualified.
- Meteorite and other hot blocks apply Burning at occupied surfaces, including
  half-blocks, slopes and ceilings; actuated blocks do not burn. Burning deals
  30 HP/s, bypasses defense/contact immunity and suppresses regeneration while
  slowing movement. Native buff/dust assets display the effect. Obsidian mining
  requires 55% pickaxe power and drops item 173. Twenty Obsidian at a Furnace crafts
  the Obsidian Skull, which equips through inventory, adds one defense and prevents
  fire-block Burning. Tests verify that it grants no lava immunity.
- Meteorite independently checks 75 nearby active blocks without overriding the evil
  biome used by boss leashes. Meteor Heads phase through terrain, use pre/Hardmode
  difficulty definitions and drop ore/coins plus the 1.4.5.0 Sea of Silence painting.
  Successful contact can apply On Fire; its four HP/s damage bypasses contact immunity
  and the Obsidian Skull, while water/honey/Shimmer extinguish it. Native sprites,
  buff icons, flame particles and lights are loaded. Exact steering/spawn weights
  and fractional Hardmode coin rounding remain unqualified.
- The native six-by-four Sea of Silence painting has ordinary pickup, wall-backed
  placement and one-item mining recovery. Its frame survives a full in-memory world
  round trip. That test exposed the incomplete default new-world framing bitmap;
  new defaults now use the implemented framing table. Loaded bitmaps remain intact.
- Craters clear replaced foreground slopes/paint/coatings and background walls,
  retaining wires. A full in-memory save round trip verifies this metadata.
  A chunk-batched 36-tile scan excludes altars, containers, display objects, logs,
  pylons and Dungeon/Lihzahrd bricks; active enemies now join town NPC crash protection.
  The bounded site search/crater shape remains a conservative clean-room model,
  not the exact retail density/search/three-ring algorithm.
- Bombs now recover Obsidian and, only in Hardmode, Meteorite. Supports below
  implemented protected containers/altars/display objects survive blasts. Native
  altar and Obsidian sheets replace fallback colors exposed by the new captures;
  atlas tests cover these sheets and common walls. Wider explosion/furniture and
  wall removal behavior remains part of the general compatibility audit.
- Meteor Shower now replaces a failed crash probabilistically, or guarantees the
  replacement below the sparse-world threshold. The latter also applies without
  the seed flag for the 1.4.5.0 target; the seed-only restriction arrived later.
  Native projectile 1078 uses its three ore frames, flame dust, dynamic light and
  the target version's 60-second lifetime. Impact uses a four-by-four damage area,
  difficulty-specific player/NPC damage, fire and one-time ore drops. Functional
  Meteor armor protects the player; vanity armor does not. NPC fire uses the
  existing death/shared-life paths, respects current fire-immune definitions and
  extinguishes in water/honey/Shimmer.
- Saved Journey time-freeze power is read without rewriting its records. It pauses
  world time and new shower emissions; existing projectiles continue moving.
  The finite shower budget/one-emission-per-step launch model is functional but
  its cadence, geometry and exact retail collision need qualification. A tested
  cancellation flag exists; actual sundial/moondial interactions await that system.
- Furnace crafting accepts Stone/Ebonstone/Crimstone/Pearlstone, including mixed
  stacks without double spending ingredient groups. Atomic crafting rejects a
  full result inventory without consuming materials. Availability includes ammo
  slots, and live craft commands use the result's registered stack limit.
  Furnaces place as supported 3x2 objects through both inputs, and mining any cell
  or its support recovers one Furnace. Native material/object icons are loaded.
- Unholy Arrows use the 1.4.5.0 tooth/vertebra recipes, ordinary UI crafting and
  Wooden Bow ammunition selection. Native projectile 4 pierces four times, loses
  damage after each hit and respects shared NPC immunity even on its final hit.
  Wooden Bow/Arrow base damage, speed, knockback and cadence now use item definitions.
  Broader arrow coverage/physics and full metadata qualification remain open.
- The crafting overlay now renders the same available recipes used by click
  selection: actual names, quantities, ingredients and native item icons replace
  fixed labels. Previous/next buttons and wheel navigation reach the full current
  list; Enter crafts the first recipe on the displayed page. Shared layout data
  keeps hit targets aligned. Empty/shrinking lists clamp safely. Pointer capture
  precedes inventory slots and blocks both world actions through release, including
  after closing the overlay. One action per click prevents a held click from crafting
  a different item when its predecessor disappears. The Unholy Arrow fixture now
  releases the menu click before firing, like real input. These qualify the current
  simplified C overlay, not the complete retail inventory layout or hold-to-craft controls.

### Reproducing additional scenes

```powershell
.\target\release\terraria_rust.exe --test-crafting-menu --screenshot m10_current_crafting-menu.png
.\target\release\terraria_rust.exe --test-crafting-page --screenshot m10_current_crafting-page.png
.\target\release\terraria_rust.exe --test-evil-furnace --screenshot m10_current_evil-furnace.png
.\target\release\terraria_rust.exe --test-unholy-arrows --screenshot m10_current_unholy-arrows.png
.\target\release\terraria_rust.exe --test-meteor-shower --screenshot m10_current_meteor-shower.png
.\target\release\terraria_rust.exe --test-meteor-impact --screenshot m10_current_meteor-impact.png
.\target\release\terraria_rust.exe --test-meteor-terrain --screenshot m10_current_meteor-terrain.png
.\target\release\terraria_rust.exe --test-meteor-bomb --screenshot m10_current_meteor-bomb.png
.\target\release\terraria_rust.exe --test-meteor-bomb-hard --screenshot m10_current_meteor-bomb-hard.png
.\target\release\terraria_rust.exe --test-meteor-heads --screenshot m10_current_meteor-heads.png
.\target\release\terraria_rust.exe --test-meteor-fire --screenshot m10_current_meteor-fire.png
.\target\release\terraria_rust.exe --test-meteor-art --screenshot m10_current_meteor-art.png
.\target\release\terraria_rust.exe --test-meteor-burning --screenshot m10_current_meteor-burning.png
.\target\release\terraria_rust.exe --test-obsidian-skull --screenshot m10_current_obsidian-skull.png
.\target\release\terraria_rust.exe --test-remix-evil --screenshot m10_current_remix-evil.png
.\target\release\terraria_rust.exe --test-zenith-evil --screenshot m10_current_zenith-evil.png
.\target\release\terraria_rust.exe --test-journey-controls --screenshot m10_current_journey-controls.png
.\target\release\terraria_rust.exe --test-journey-worthy-controls --screenshot m10_current_journey-worthy-controls.png
.\target\release\terraria_rust.exe --test-skyblock-eater --screenshot m10_current_skyblock-eater.png
.\target\release\terraria_rust.exe --test-dungeon-rewards --screenshot m10_current_dungeon-rewards.png
.\target\release\terraria_rust.exe --test-eater-expert --screenshot m10_resume_eater-expert.png
.\target\release\terraria_rust.exe --test-eater-trial --screenshot m10_resume_eater-trial.png
.\target\release\terraria_rust.exe --test-brain-trial --screenshot m10_resume_brain-trial.png
.\target\release\terraria_rust.exe --test-pet-baby-eater --screenshot m10_resume_pet-baby-eater.png
.\target\release\terraria_rust.exe --test-pet-face-monster --screenshot m10_resume_pet-face-monster.png
.\target\release\terraria_rust.exe --test-pet-eater-worm --screenshot m10_resume_pet-eater-worm.png
.\target\release\terraria_rust.exe --test-pet-spider-brain --screenshot m10_resume_pet-spider-brain.png
.\target\release\terraria_rust.exe --test-evil-decorations --screenshot m10_current_evil-decorations.png
.\target\release\terraria_rust.exe --test-eater-mask --screenshot m10_current_eater-mask.png
.\target\release\terraria_rust.exe --test-brain-mask --screenshot m10_current_brain-mask.png
.\target\release\terraria_rust.exe --test-evil-variants --screenshot m10_current_evil-variants.png
.\target\release\terraria_rust.exe --test-shadow-effects --screenshot m10_current_shadow-effects.png
.\target\release\terraria_rust.exe --test-crimson-effects --screenshot m10_current_crimson-effects.png
.\target\release\terraria_rust.exe --test-eater-first-trial --screenshot m10_current_eater-first-trial.png
.\target\release\terraria_rust.exe --test-brain-first-trial --screenshot m10_current_brain-first-trial.png
```

## Remaining acceptance

- Qualify exact retail AI timing/steering and spawn conditions/weights.
  Enemy size variants are implemented. Current movement is a clean-room behavioral model; successful
  combat trials do not prove tick-for-tick equivalence.
- Complete remaining alternate-seed rules, Remix conditions and Meteor Shower qualification.
  Remix common-enemy size/stats/coins and Face Monster walking caps are implemented;
  exact flyer rushing behavior, spawn weights and broader Remix progression remain.
  Sparse Skyblock Eater flight and shower replacement are implemented. Qualify
  the shower cadence/launch geometry, exact collision and sundial/moondial integration;
  audit the remaining pre-1.4.5.4 sparse-world rules that apply without the seed flag.
  Qualify the added Legendary/fractional scaling against retail rounding, implement
  the full Journey power menu/retail layout and expand scaling beyond evil definitions.
  The Worthy/Celebration and saved-Journey rules above are implemented; full seed
  and Journey parity remain open.
- Complete exhaustive metadata/drop-condition checks, including special-world
  progression rewards. The rare enemy reward/use paths above are functional;
  exact retail pet motion, particle timing and all item/stat interactions are not certified.
- Continue the remaining recipe-group, ranged-ammunition and retail inventory
  layout/control audit; the fixed-label and first-four access defects are fixed.
- Qualify equipment acquisition and ordinary unscripted encounters. Continue
  the broader existing-system audit; previous milestone labels do not establish
  exhaustive Terraria parity.
- Continue sequentially into Milestones 11–16 after Milestone 10 acceptance.

### Next bounded audits

- Qualify biome scan geometry and retail refresh cadence beyond the prompt
  tile-movement and mutation invalidation now implemented.
- Continue spawn scheduling outside ordinary pre-Hardmode evil surface biomes.
  Those surface schedules and implemented enemy costs/local occupancy are audited
  below. Other environments retain the existing eight-slot/120-tick scheduler.
- Continue spawn tile/biome conditions, rates/weights, player activity/safe-wall
  conditions and Remix flyer rushing. Later-version special-seed rules require
  explicit separation from the 1.4.5.0 target.
- Resolved and inspected (2026-11-11): avatar/held-item and Water/Honey scene lighting
  (`0.05..=1.0`), emissive Lava/Shimmer retention, inverted-gravity held-item flip,
  held Torch registry emission, liquid-contact held Torch/Candle quench, and luminous
  placed/held `Flame_17` candle flames (`m10-392-render-image-hashes.json`). Still open:
  full furniture-host support, candle particle/flicker, exact wet/range boundaries, and
  Graveyard visual/spawn/death-drop qualification.
- Qualify retreat steering, cached biome timing, off-screen despawn handling and
  the wider player death/respawn lifecycle against retail behavior.
- Continue evil wood equipment/recipe coverage beyond bows. Broader tree physics,
  drop quantities, mushroom/gem rewards and non-evil tree visuals remain open.
- Continue remaining recipe/metadata and ranged-weapon checks beyond the four
  currently supported early arrows and Wooden Bow.
- Continue remaining 1.4.5.0 sparse-world progression and alternate-seed checks.

The earlier self-inflicted explosion immunity audit was scoped too broadly:
the 1.4.5.0 notes about undodgeable damage and individual immunity frames are
under Paladin's Shield and concern its damage-redirection behavior. They do not
justify disabling ordinary Brain dodge for explosions or falls. No such damage
change was made. Paladin's Shield/multiplayer remain later-milestone work.

The Furnace and Wooden Arrow recipes now explicitly accept Any Wood (regular,
Ebonwood, Rich Mahogany, Pearlwood, Shadewood, Spooky, Boreal, Palm and Ash).
Mixed alternatives consume exactly the required total, while insufficient stock,
Dynasty Wood and Bamboo are rejected without resource loss. A Wooden Bow still
requires ordinary Wood. The crafting menu names grouped ingredients correctly.
All eight added materials have native icons, placement metadata and terrain
textures; both input buttons place them, and mining recovers their own item.
The live Furnace fixture consumes mixed Ebonwood/Shadewood and mixed stone.
Registered base values now produce the reference sell prices: Furnace 60 copper,
Wooden Bow 20, Wooden Arrow 1 and Unholy Arrow 8. Unholy Arrow uses white rarity.

Adding the native wood sheets exposed atlas fragmentation. Initialization now
rebuilds the existing 4096-square atlas in deterministic size order before GPU
upload, preserving every previously inserted texture and adding the wood sheets.
Repacking copies exact RGBA rows, retains white texels, and commits only after all
entries fit; a failed replacement leaves pixels and rectangles intact. This is an
asset-coverage fix, not a measured frame-rate improvement or complete atlas audit.

Flaming and Jester's Arrows now craft in batches of ten from Wooden Arrows plus
one Torch/Fallen Star and fire through ordinary Wooden Bow input. All four early
arrow types use their registered damage, knockback, velocity and native projectile.
Bow consumption prioritizes the actual ammo slot, including when identical ammo
also exists in the main inventory. Flaming hits have a one-in-three chance to
apply 180 ticks of On Fire; Water, Honey and Shimmer extinguish on actual body/pool
overlap without changing damage, while Lava does not. Extinguishing runs before
hit resolution as well as during movement, so a submerged shot cannot ignite a target.
Jester's Arrow has no gravity, two movement substeps per tick, a two-second life,
unlimited piercing with ten-percent damage falloff, and shared NPC immunity.
Substeps stop at intervening solid tiles. Native sprites, enchanted/fire dust and
dynamic light are present; exact retail particle trajectories and general arrow
collision/timing qualification remain open. The window title now names the product
without the obsolete Milestone 9 label.

Tree material resolution now follows the connected trunk to its supporting block
before harvest. Corruption/Crimson grass (including infected Jungle grass) yields
Ebonwood/Shadewood; standard Jungle, Snow and Hallow supports resolve their wood
types, and Palm/Ash tree IDs resolve directly. Vanity trees preserve their native
appearance while using the correct support-based wood. Ordinary Tile 5 trees on
evil grass use native purple/red trunk, branch and crown art rather than forest
art. Live fixtures use real Copper Axe cadence, collect 24 wood from their preset
tree and leave the neighboring tree standing. The preset tree's quantity reflects
the existing felling model; it does not certify retail random wood yields.
Mining a supporting block now also clears the tree's base and recovers its wood
once, instead of leaving a floating base and losing the tree drops. Material is
resolved before support removal. Existing terrain metadata survives, with normal
neighbor reframing. Corrupt and Crimson grass also recover Dirt when mined.

Ebonwood/Shadewood bows now craft from ten of their own wood at a Work Bench,
use native icons/held sprites, and fire all four supported arrows. Their base
damage is eight, use time 28 ticks, velocity 6.6 and sell price 20 copper. Live
acquisition fixtures harvest and collect the tree material, consume ten wood
through the crafting menu, select the crafted bow and fire through ordinary
input. A Wooden Arrow produces a 13-damage shot and consumes one of twenty
supplied arrows; the supplied station/ammo are explicitly part of the fixture.
This verifies the harvested-material use path, not acquiring every prerequisite
in an unscripted playthrough. Wooden Bow retains its own 30-tick cadence.

Eater/Devourer now remain engaged in either Corruption or Crimson. Outside both,
their heads descend instead of pursuing a player above. They can resume ordinary
behavior if the player returns before the retreat boundary. A fleeing worm is
removed when its head reaches the midpoint between the rock layer and true world
bottom; removal follows only that linked fragment. Brain retreats outside Crimson
and despawns beyond 6000 pixels of taxicab distance, removing its own Creepers.
The arbitrary five-second removal is gone. Brain mirages keep updating while it
retreats. Descent acceleration remains a clean-room model, not measured retail kinematics.

Retreat preserves positive HP and explicitly marks removal without kill loot.
A pending segment death stops fragment traversal, preserving the new split beyond
the gap. Abandoned encounters cannot turn an earlier segment death into victory.
Conversely, a previously escaped fragment no longer blocks victory when the final
remaining worm is killed; rewards still occur once. The previous non-victory
despawn regression remains present, with additional tests for both event orders,
split/encounter isolation, boundary behavior, recovery and full-health live descent.

Remix Devourers now double only their body segments: one head and one tail remain,
giving 18–26 total segments against the ordinary 10–14. Links, one shared life pool,
Journey wounds and one-time rewards persist. Seeded coverage checks both lengths,
13 points of shared damage, one tooth stack and 182 copper of Classic Remix coin
value, followed by no repeated reward. The live fixtures retain full 100/130 shared
HP while allowing ordinary player contact damage. Natural spawn occupancy counts
a Devourer head as 3.5 slots and its body/tail as zero, so physical segment count
no longer blocks otherwise eligible spawns. Fractional occupancy crosses the
existing limit correctly. This does not certify other NPC slot costs or the
prototype eight-slot limit, 120-tick check cadence, spawn rates or full conditions.

## Reference evidence

Canonical IDs were cross-checked against the public tModLoader
[ItemID](https://docs.tmodloader.net/docs/stable/class_item_i_d.html),
[NPCID](https://docs.tmodloader.net/docs/stable/class_n_p_c_i_d.html) and
[ArmorIDs](https://docs.tmodloader.net/docs/stable/class_armor_i_ds.html) tables.
Behavior/statistic checks used the community-maintained official wiki pages for
[Eater of Worlds](https://terraria.wiki.gg/wiki/Eater_of_Worlds),
[Brain of Cthulhu](https://terraria.wiki.gg/wiki/Brain_of_Cthulhu),
[Meteorite](https://terraria.wiki.gg/wiki/Meteorite_(biome)),
[Treasure Bag](https://terraria.wiki.gg/wiki/Treasure_Bag),
[health regeneration](https://terraria.wiki.gg/wiki/Health_regeneration),
[Shadow armor](https://terraria.wiki.gg/wiki/Shadow_armor) and
[Crimson armor](https://terraria.wiki.gg/wiki/Crimson_armor).
Additional checks used [Devourer](https://terraria.wiki.gg/wiki/Devourer),
[Healing Potion](https://terraria.wiki.gg/wiki/Healing_Potion),
[Brain in a Jar](https://terraria.wiki.gg/wiki/Brain_in_a_Jar) and the public
[BuffID](https://docs.tmodloader.net/docs/stable/class_buff_i_d.html) table.
Sprite layouts were inspected by decoding locally supplied, read-only retail assets.
Decoration style/orientation frames were cross-checked against TEdit's public
[tile metadata](https://github.com/TEdit/Terraria-Map-Editor/blob/main/src/TEdit.Terraria/Data/tiles.json).
Single-hit immunity semantics were cross-checked against the public
[Projectile API](https://docs.tmodloader.net/docs/stable/class_projectile.html).
Rare rewards and behavior checks additionally used the official community wiki's
[Ancient Shadow armor](https://terraria.wiki.gg/wiki/Ancient_Shadow_armor),
[Tentacle Spike](https://terraria.wiki.gg/wiki/Tentacle_Spike),
[Monster Meat](https://terraria.wiki.gg/wiki/Monster_Meat),
[Well Fed](https://terraria.wiki.gg/wiki/Well_Fed) and
[For the Worthy](https://terraria.wiki.gg/wiki/For_the_Worthy) references.
Journey serialization/mapping checks used TEdit's public
[power record schema](https://github.com/TEdit/Terraria-Map-Editor/blob/main/src/TEdit.Terraria/CreativePowers.cs)
and [slider value mapping](https://github.com/TEdit/Terraria-Map-Editor/blob/main/src/TEdit/ViewModel/CreativePowersViewModel.cs).
Difficulty factor/coin checks used [Difficulty](https://terraria.wiki.gg/wiki/Difficulty).
Sparse-world and missing-Dungeon rules were checked against
[Skyblock](https://terraria.wiki.gg/wiki/Skyblock) and the Eater reference above.
Additional checks used [Remix](https://terraria.wiki.gg/wiki/Remix),
[Face Monster](https://terraria.wiki.gg/wiki/Face_Monster),
[debuffs](https://terraria.wiki.gg/wiki/Debuffs) and
[Obsidian Skull](https://terraria.wiki.gg/wiki/Obsidian_Skull).
Meteor encounter checks additionally used [Meteor Head](https://terraria.wiki.gg/wiki/Meteor_Head)
and [The Sea of Silence](https://terraria.wiki.gg/wiki/The_Sea_of_Silence).
Crater/blast checks used [Meteor](https://terraria.wiki.gg/wiki/Meteor),
[Meteorite](https://terraria.wiki.gg/wiki/Meteorite) and
[explosion-proof objects](https://terraria.wiki.gg/wiki/Explosion-proof_objects).
Shower/fire checks used [Meteor Shower](https://terraria.wiki.gg/wiki/Meteor_Shower),
[On Fire](https://terraria.wiki.gg/wiki/On_Fire!) and the version-specific history
on those pages. Sparse-world version boundaries used
[Skyblock](https://terraria.wiki.gg/wiki/Skyblock).
Crafting/ammunition checks used [Furnace](https://terraria.wiki.gg/wiki/Furnace),
[alternative ingredients](https://terraria.wiki.gg/wiki/Alternative_crafting_ingredients),
[Unholy Arrow](https://terraria.wiki.gg/wiki/Unholy_Arrow),
[Wooden Bow](https://terraria.wiki.gg/wiki/Wooden_Bow),
[Wooden Arrow](https://terraria.wiki.gg/wiki/Wooden_Arrow) and
[ammunition](https://terraria.wiki.gg/wiki/Ammunition_items).
The sparse-rule version boundary is recorded in
[1.4.5.4](https://terraria.wiki.gg/wiki/1.4.5.4); damage-note scope was checked against
[Paladin's Shield](https://terraria.wiki.gg/wiki/Paladin%27s_Shield) and
[Brain of Confusion](https://terraria.wiki.gg/wiki/Brain_of_Confusion).
Arrow checks additionally used [Flaming Arrow](https://terraria.wiki.gg/wiki/Flaming_Arrow),
[Jester's Arrow](https://terraria.wiki.gg/wiki/Jester%27s_Arrow) and the public
[DustID](https://docs.tmodloader.net/docs/stable/class_dust_i_d.html) metadata.
Tree material rules used [Woods](https://terraria.wiki.gg/wiki/Woods), public
TileID metadata and inspection of the supplied native tree sprite sheets.
Evil bow statistics/recipes used [Ebonwood Bow](https://terraria.wiki.gg/wiki/Ebonwood_Bow)
and [Shadewood Bow](https://terraria.wiki.gg/wiki/Shadewood_Bow).
Retreat checks used the Eater reference and
[NPC spawning/despawning](https://terraria.wiki.gg/wiki/NPC_spawning), including
the Eater page's footnote defining the depth boundary against the true world bottom.
Devourer length and occupancy checks used [Devourer](https://terraria.wiki.gg/wiki/Devourer)
and the NPC spawning slot tables.

### Biome refresh checkpoint (362 tests)

The app refreshes biome context after player movement before item actions and
again after world updates before the encounter leash. The cache tracks player
tile, a weak world identity and biome-contribution revision. Ordinary tile edits
invalidate only when their biome contribution changes; unrelated liquid, paint,
wall and wire changes reuse the scan. Sunflower origin frames also participate.
Direct legacy chunk edits retain a 30-tick fallback, deduplicated within one tick.
Tests cover the exact 300-tile edge, stationary edits through the real tick,
world replacement with an equal revision, ownership and raw chunk fallback.
The unsaved live fixture walks across the edge and starts Eater retreat within
12 ticks. This fixes the stale-context delay without certifying the entire
retail biome refresh cadence or scan model.

### Local spawn occupancy checkpoint (365 tests)

Evil flyer variants cost 0.85/1/1.15 slots regardless of Remix visual scaling.
Eater heads cost five each, including split fragments; body/tail pieces cost zero.
Devourers retain 3.5 slots. Giant Worm body/tail and Skeletron hands also cost zero.
Existing Eye, Skeletron, Mother Slime, Dark Caster, Cursed Skull and Cave Bat costs
are registered. Natural spawning counts only NPC active regions overlapping the
ordinary 20 by 42 player hitbox; each region is 504 by 315 tiles centered on its NPC.
Boundary tests cover both axes and both edges, fractional threshold crossings,
split heads and a distant population through the actual spawn check. This does
not change the prototype eight-slot cap or 120-tick cadence, implement the physical
200-instance pool, or certify future enemy definitions. Costs and region geometry
were checked against [NPC spawning](https://terraria.wiki.gg/wiki/NPC_spawning).

### Ground pools and surface scheduling checkpoint (373 tests)

Ground eligibility is independent of player biome for the usual infected ground
types. Demonite/Crimtane require the matching player biome; Lesion/Flesh blocks
require Remix. Ordinary Stone does not become evil spawning ground just because
the player is in an evil biome. Crimson selects Blood Crawler first (1/8 without
a wall, 25/32 with a wall), then Face Monster from half the remainder, then Crimera.
Flyer size selection preserves sequential Little/Big rolls (3:2:4 weights).
Devourer attempts use 1/65, or 1/25 below Surface with Remix; they are not restricted
to Underground. These gates do not yet implement the separate activity, safe-wall,
Town NPC and Shadow Candle conditions.

Ordinary pre-Hardmode, non-Remix evil surface biomes now roll each tick with
day/night base rates of 1/390 and 1/234 and caps of six and seven. Low-population
adjustments preserve both passes and per-step floor rounding; Worthy adjustments
are applied before population adjustments. Other environments retain the previous
scheduler pending their audit. The first Brain combat test exposed the old forced
two-second/eight-slot schedule after pool changes. Correcting the game schedule
restored all four combat checks without changing their actors, health, equipment,
healing or acceptance limits. The Devourer fixture now checks its linked creature
separately from unrelated naturally spawned NPCs, retaining full HP/link/slot checks.

The app supplies cached primary and Meteorite context to spawning. One chunk scan
collects both flags; meteor-tile edits invalidate that cache. The 74/75-block and
removal thresholds retain Corruption independently. This avoids a new biome scan
every tick and prevents overlapping Meteorite from using the evil surface schedule.
Two unsaved live fixtures use ordinary ticks to spawn enemies from a single
infected row while the player is still in Forest. Pool and scheduling facts used
[NPC spawning details](https://terraria.wiki.gg/wiki/NPC_spawning/Details) and
[NPC spawning](https://terraria.wiki.gg/wiki/NPC_spawning).

### Safe walls and housing feedback checkpoint (378 tests)

The 1.4.5.0 wall classification now distinguishes safe, unsafe and echo variants
through ID 366. Natural occurrence alone is not a reliable classifier: Living Leaf
is safe, while Unbreakable Wall is unsafe. Unknown IDs are not assumed safe.
Housing rejects unsafe evil, Dungeon and cave walls instead of treating every
nonzero wall other than Dirt as valid. Ground spawning rejects a safe wall at the
selected air cell; the existing airborne Meteor Head path also checks its selected
cell. This does not yet qualify the complete retail spawn-position search.

The documented `--test-housing` flag had been ignored and produced a surface image.
It now prepares furnished safe/unsafe rooms and exercises the ordinary housing
toggle/click input. `--test-housing-valid` shows the positive result. The UI retains
the validator's typed suitability instead of looking for the word `suitable` in
feedback that actually says `valid housing`. Screenshot rendering now includes the
same query view. Banners display complete feedback, size to its text and stay within
the viewport. Both green/red results and safe-wall spawning are live verified.
These fixes do not certify the entire housing algorithm, evil-score exclusion or
all furniture and room-shape rules. Classification used the public
[Wall IDs](https://terraria.wiki.gg/wiki/Wall_IDs) safe column and the
[Main.wallHouse documentation](https://docs.tmodloader.net/docs/stable/class_main.html).

### Special spawn effects checkpoint (384 tests)

The app records directional/jump/down input, movement and active item use, with
quick healing/food also recording activity. A 300-tick boundary is checked through
real idle and movement ticks. The spawner separately checks the wall at the
player's center and active friendly Town NPC centers within the documented
240 by 150 rectangle. These gates apply to Devourer and the existing Giant Worm
branch, while other ordinary pools remain available. Legacy standalone spawning
calls have no player input history and assume recent activity; the game supplies
the actual history through `SpawnContext`.

Selecting Shadow Candle 5322 or standing near a lit tile 646 applies native buff
350 and bypasses all three special gates. Unselected inventory items do not apply
the effect. Off frames, range edges, tile-edit cache invalidation and buff expiry
are tested. Placed effects use a cached 170 by 125 tile rectangle around the
player center independently of the primary biome. Exact retail pixel-boundary
rounding and future conveyor/Auto Select activity remain unqualified.

Three unsaved scenes find a bounded eligible attempt in a temporary manager and
then execute that actual scheduled app tick with an idle player, safe player wall
and supplied Guide. The blocked scene falls back to the ordinary ground pool;
supplied held and lit-tile modes permit the Devourer. The world seed and NPC health
are not changed. These originally qualified effects only. The supplied placed
fixture was converted to a supported Work Bench in the checkpoint below.
Native item, full-height tile and buff assets are
loaded and held art keeps its original aspect ratio. References used
[Devourer](https://terraria.wiki.gg/wiki/Devourer),
[Shadow Candle](https://terraria.wiki.gg/wiki/Shadow_Candle), its 1.4.5.0 history,
and the public BuffID/TileID tables.

### Candle furniture, crafting and light checkpoint (392 tests)

Both mouse buttons now place Shadow Candle 5322 on flat furniture rather than
ordinary Stone. Right-click activation uses a press edge, so holding the button
does not repeatedly toggle it or consume another item. Lit/off frames persist
through an in-memory save round trip; tile 646 was missing from the default
frame-importance table for newly constructed worlds. Loaded world bitmaps remain
verbatim. Placement and mining preserve walls, wall paint, wires and wall coatings.
Positive pickaxe power removes the candle in one hit; normal dropped-item delay,
movement and pickup recover one item. Removing a Work Bench recovers each supported
candle once. Wider furniture-host destruction still needs qualification.

The two recipes separately require three Demonite Bars or three Crimtane Bars,
one Torch, a Work Bench and Ecto Mist. Mixed evil bars do not substitute. Availability
and actual crafting both receive the environment, and failed station/environment,
ingredient or full-inventory checks leave inventory unchanged. The existing crafting
API defaults to no Ecto Mist. UI display and clicks use the cached real scene context.
Seven whole tombstones (28 cells) within the 170 by 125 scene rectangle enable this
crafting condition; each sunflower subtracts four cells. Tombstone edits invalidate
the existing biome cache, and the same placed-effects scan collects both candle and
Ecto Mist context. Real ticks check six graves, seven suppressed by a sunflower,
removal of that sunflower, menu crafting with each bar and normal placement.
These scenes supply the tombstones and ingredients; they do not qualify death-drop
acquisition, Graveyard fog, spawn pools or every Graveyard recipe.

Blue rarity, 9999 stacking and a one-Gold sell price are registered; real shop-sale
tests recover the expected copper. Bar placement support is explicitly excluded:
the public candle history introduces that in 1.4.5.6, after the 1.4.5.0 target.
Native tombstone art replaces fallback blocks found during screenshot inspection.
Native `Flame_17` pixels match the local `ItemFlame_5322` texture; lit/held candles
draw that overlay while unlit candles do not. Dim cyan light uses (0.2, 0.3, 0.32),
derived from the public color/intensity table. Placed light works in water; selected
held light stops on player/liquid overlap and resumes when dry. The existing pixel
liquid-surface geometry also gates the held flame. Exact retail wet detection,
flicker, particles and light propagation are not certified.

All 87 release scenes passed after tests, strict Clippy and both builds (`m10-current-gate.log`),
and the subsequent rendering fixes (player/held-item lighting + inverted-gravity flip, Water/Honey
scene light, emissive Lava/Shimmer, held Torch registry emission, liquid-contact quench, and
luminous `Flame_17` candle flames) updated 11 of 87 scenes while 76 remained byte-identical
(`m10-392-render-image-hashes.json`). All 11 changed images and `baseline_check.png` are now
reviewed and accepted, and the original world fingerprint (`2AD86C91A8AEF35AEBDE765F9AA89C09BEAE91E6C3A44274B836AF5DBDD86464`) is unchanged. Recipe, economy and version facts
used [Shadow Candle](https://terraria.wiki.gg/wiki/Shadow_Candle),
[Candles](https://terraria.wiki.gg/wiki/Candles),
[Graveyard](https://terraria.wiki.gg/wiki/Graveyard),
[Ecto Mist](https://terraria.wiki.gg/wiki/Ecto_Mist) and
[Light sources](https://terraria.wiki.gg/wiki/Light_sources).
