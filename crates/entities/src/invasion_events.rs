//! Terraria 1.4.5.0 Invasion, Moon, Crossover, and Special Events.
//!
//! Pure-Rust deterministic state machines, enemy spawn pools, wave progression,
//! multi-phase boss AIs, and authentic loot tables covering:
//! 1. **Pirate Invasion** (`Pirate Map` `1315`, Flying Dutchman `491` + 4 Cannons `492`)
//! 2. **Solar Eclipse** (`Solar Tablet` `2767` or 5% dawn post-Mech, Mothron `477` + Eggs `478` + Baby `479`)
//! 3. **Pumpkin Moon** (`Pumpkin Moon Medallion` `1844`, 15 waves, Mourning Wood `325`, Pumpking `327` + Scythes `328`)
//! 4. **Frost Moon** (`Naughty Present` `1958`, 20 waves, Everscream `344`, Santa-NK1 `346`, Ice Queen `345`)
//! 5. **Martian Madness** (Martian Probe `399` scan & escape post-Golem, Martian Saucer `392`/`393`/`394`/`395`)
//! 6. **Old One's Army** (Eternia Crystal `3828` on Stand `3816`, Tiers 1–3, Portals, Etherian Mana, Sentries, Dark Mage `564`/`565`, Ogre `576`/`577`, Betsy `551`)
//! 7. **Torch God Event** (`>= 101` underground torches -> 101 aimed torch projectiles -> Torch God's Favor `5043`)

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{ItemId, NpcId, ProjectileId, TilePos, WorldPos};
use terraria_items::loot::mix_seed;
use terraria_items::prelude::Item;
use terraria_world::prelude::{BiomeType, WorldMap};

// ============================================================================
// Canonical Terraria 1.4.5.0 Constants (Verified Against Repo Catalogs)
// ============================================================================

// --- Summon & Currency Items ---
pub const ITEM_PIRATE_MAP: ItemId = ItemId(1315);
pub const ITEM_SOLAR_TABLET: ItemId = ItemId(2767);
pub const ITEM_PUMPKIN_MOON_MEDALLION: ItemId = ItemId(1844);
pub const ITEM_NAUGHTY_PRESENT: ItemId = ItemId(1958);
pub const ITEM_ETERNIA_CRYSTAL_STAND: ItemId = ItemId(3816);
pub const ITEM_DEFENDER_MEDAL: ItemId = ItemId(3817);
pub const ITEM_ETERNIA_CRYSTAL: ItemId = ItemId(3828);
pub const ITEM_TORCH_GODS_FAVOR: ItemId = ItemId(5043);
pub const ITEM_GOLD_COIN: ItemId = ItemId(73);
pub const ITEM_SILVER_COIN: ItemId = ItemId(72);

// --- Pirate Invasion NPCs & Drops ---
pub const NPC_PIRATE_DECKHAND: NpcId = NpcId(212);
pub const NPC_PIRATE_CORSAIR: NpcId = NpcId(213);
pub const NPC_PIRATE_DEADEYE: NpcId = NpcId(214);
pub const NPC_PIRATE_CROSSBOWER: NpcId = NpcId(215);
pub const NPC_PIRATE_CAPTAIN: NpcId = NpcId(216);
/// Canonical Terraria `NPCID.Parrot` (`252`).
pub const NPC_PARROT: NpcId = NpcId(252);
pub const NPC_FLYING_DUTCHMAN: NpcId = NpcId(491);
pub const NPC_FLYING_DUTCHMAN_CANNON: NpcId = NpcId(492);

pub const ITEM_CUTLASS: ItemId = ItemId(672);
pub const ITEM_DISCOUNT_CARD: ItemId = ItemId(854);
pub const ITEM_LUCKY_COIN: ItemId = ItemId(855);
pub const ITEM_COIN_GUN: ItemId = ItemId(905);
/// Canonical `PirateShipMountItem` ("The Black Spot", Master Mode drop).
pub const ITEM_THE_BLACK_SPOT: ItemId = ItemId(4792);

// --- Solar Eclipse NPCs & Drops ---
pub const NPC_VAMPIRE_BAT: NpcId = NpcId(158);
pub const NPC_VAMPIRE: NpcId = NpcId(159);
pub const NPC_FRANKENSTEIN: NpcId = NpcId(162);
pub const NPC_SWAMP_THING: NpcId = NpcId(166);
pub const NPC_EYEZOR: NpcId = NpcId(251);
pub const NPC_REAPER: NpcId = NpcId(253);
pub const NPC_BUTCHER: NpcId = NpcId(460);
pub const NPC_CREATURE_FROM_THE_DEEP: NpcId = NpcId(461);
pub const NPC_FRITZ: NpcId = NpcId(462);
pub const NPC_NAILHEAD: NpcId = NpcId(463);
pub const NPC_PSYCHO: NpcId = NpcId(466);
pub const NPC_DEADLY_SPHERE: NpcId = NpcId(467);
pub const NPC_DR_MAN_FLY: NpcId = NpcId(468);
pub const NPC_THE_POSSESSED: NpcId = NpcId(469);
pub const NPC_MOTHRON: NpcId = NpcId(477);
pub const NPC_MOTHRON_EGG: NpcId = NpcId(478);
pub const NPC_MOTHRON_SPAWN: NpcId = NpcId(479);

pub const ITEM_BROKEN_HERO_SWORD: ItemId = ItemId(1570);
pub const ITEM_MOTH_WINGS: ItemId = ItemId(2770);
/// Canonical `TheEyeOfCthulhu` yoyo (`3292`).
pub const ITEM_THE_EYE_OF_CTHULHU_YOYO: ItemId = ItemId(3292);

// --- Pumpkin Moon NPCs & Drops ---
pub const NPC_SCARECROW: NpcId = NpcId(305);
pub const NPC_HEADLESS_HORSEMAN: NpcId = NpcId(315);
pub const NPC_MOURNING_WOOD: NpcId = NpcId(325);
pub const NPC_SPLINTERLING: NpcId = NpcId(326);
pub const NPC_PUMPKING: NpcId = NpcId(327);
pub const NPC_PUMPKING_SCYTHE: NpcId = NpcId(328);
pub const NPC_HELLHOUND: NpcId = NpcId(329);
pub const NPC_POLTERGEIST: NpcId = NpcId(330);

pub const ITEM_SPOOKY_WOOD: ItemId = ItemId(1729);
pub const ITEM_BAT_SCEPTER: ItemId = ItemId(1801);
pub const ITEM_RAVEN_STAFF: ItemId = ItemId(1802);
pub const ITEM_THE_HORSEMANS_BLADE: ItemId = ItemId(1826);
pub const ITEM_STAKE_LAUNCHER: ItemId = ItemId(1835);
pub const ITEM_NECROMANTIC_SCROLL: ItemId = ItemId(1845);
pub const ITEM_WITCHS_BROOM: ItemId = ItemId(4444);
/// Canonical `ScytheWhip` ("Dark Harvest").
pub const ITEM_DARK_HARVEST: ItemId = ItemId(4680);
/// Canonical `SpookyWoodMountItem` ("Hexxed Branch", Master Mode drop).
pub const ITEM_HEXXED_BRANCH: ItemId = ItemId(4793);

// --- Frost Moon NPCs & Drops ---
pub const NPC_ZOMBIE_ELF: NpcId = NpcId(338);
pub const NPC_PRESENT_MIMIC: NpcId = NpcId(341);
pub const NPC_GINGERBREAD_MAN: NpcId = NpcId(342);
pub const NPC_YETI: NpcId = NpcId(343);
pub const NPC_EVERSCREAM: NpcId = NpcId(344);
pub const NPC_ICE_QUEEN: NpcId = NpcId(345);
pub const NPC_SANTA_NK1: NpcId = NpcId(346);
pub const NPC_ELF_COPTER: NpcId = NpcId(347);
pub const NPC_NUTCRACKER: NpcId = NpcId(348);
pub const NPC_ELF_ARCHER: NpcId = NpcId(350);
pub const NPC_KRAMPUS: NpcId = NpcId(351);
pub const NPC_FLOCKO: NpcId = NpcId(352);

pub const ITEM_FESTIVE_WINGS: ItemId = ItemId(1871);
pub const ITEM_ELF_MELTER: ItemId = ItemId(1910);
pub const ITEM_CHAIN_GUN: ItemId = ItemId(1929);
pub const ITEM_RAZORPINE: ItemId = ItemId(1930);
pub const ITEM_BLIZZARD_STAFF: ItemId = ItemId(1931);
pub const ITEM_SNOWMAN_CANNON: ItemId = ItemId(1946);
pub const ITEM_NORTH_POLE: ItemId = ItemId(1947);

// --- Martian Madness NPCs & Drops ---
pub const NPC_BRAIN_SCRAMBLER: NpcId = NpcId(381);
pub const NPC_RAY_GUNNER: NpcId = NpcId(382);
pub const NPC_MARTIAN_OFFICER: NpcId = NpcId(383);
pub const NPC_GRAY_GRUNT: NpcId = NpcId(385);
pub const NPC_MARTIAN_ENGINEER: NpcId = NpcId(386);
pub const NPC_TESLA_TURRET: NpcId = NpcId(387);
pub const NPC_MARTIAN_DRONE: NpcId = NpcId(388);
pub const NPC_GIGAZAPPER: NpcId = NpcId(389);
pub const NPC_SCUTLIX_GUNNER: NpcId = NpcId(390);
pub const NPC_SCUTLIX: NpcId = NpcId(391);
pub const NPC_MARTIAN_SAUCER: NpcId = NpcId(392);
pub const NPC_MARTIAN_SAUCER_TURRET: NpcId = NpcId(393);
pub const NPC_MARTIAN_SAUCER_CANNON: NpcId = NpcId(394);
pub const NPC_MARTIAN_SAUCER_CORE: NpcId = NpcId(395);
pub const NPC_MARTIAN_PROBE: NpcId = NpcId(399);
pub const NPC_MARTIAN_WALKER: NpcId = NpcId(520);

pub const ITEM_XENO_STAFF: ItemId = ItemId(2749);
pub const ITEM_COSMIC_CAR_KEY: ItemId = ItemId(2769);
pub const ITEM_LASER_MACHINEGUN: ItemId = ItemId(2795);
pub const ITEM_ELECTROSPHERE_LAUNCHER: ItemId = ItemId(2796);
pub const ITEM_XENOPOPPER: ItemId = ItemId(2797);
pub const ITEM_INFLUX_WAVER: ItemId = ItemId(2880);

// --- Old One's Army (DD2) NPCs & Drops ---
pub const NPC_BETSY: NpcId = NpcId(551);
pub const NPC_DD2_GOBLIN_T1: NpcId = NpcId(552);
pub const NPC_DD2_GOBLIN_T2: NpcId = NpcId(553);
pub const NPC_DD2_GOBLIN_T3: NpcId = NpcId(554);
pub const NPC_DD2_BOMBER_T1: NpcId = NpcId(555);
pub const NPC_DD2_BOMBER_T2: NpcId = NpcId(556);
pub const NPC_DD2_BOMBER_T3: NpcId = NpcId(557);
pub const NPC_DD2_WYVERN_T1: NpcId = NpcId(558);
pub const NPC_DD2_WYVERN_T2: NpcId = NpcId(559);
pub const NPC_DD2_WYVERN_T3: NpcId = NpcId(560);
pub const NPC_DD2_JAVELIN_T1: NpcId = NpcId(561);
pub const NPC_DD2_JAVELIN_T2: NpcId = NpcId(562);
pub const NPC_DD2_JAVELIN_T3: NpcId = NpcId(563);
pub const NPC_DARK_MAGE_T1: NpcId = NpcId(564);
pub const NPC_DARK_MAGE_T3: NpcId = NpcId(565);
pub const NPC_DD2_SKELETON_T1: NpcId = NpcId(566);
pub const NPC_DD2_SKELETON_T3: NpcId = NpcId(567);
pub const NPC_DD2_WITHER_BEAST_T2: NpcId = NpcId(568);
pub const NPC_DD2_WITHER_BEAST_T3: NpcId = NpcId(569);
pub const NPC_DD2_DRAKIN_T2: NpcId = NpcId(570);
pub const NPC_DD2_DRAKIN_T3: NpcId = NpcId(571);
pub const NPC_DD2_KOBOLD_T2: NpcId = NpcId(572);
pub const NPC_DD2_KOBOLD_T3: NpcId = NpcId(573);
pub const NPC_OGRE_T2: NpcId = NpcId(576);
pub const NPC_OGRE_T3: NpcId = NpcId(577);
pub const NPC_DD2_LIGHTNING_BUG_T3: NpcId = NpcId(578);

/// Canonical `DD2SquireBetsySword` ("Flying Dragon").
pub const ITEM_FLYING_DRAGON: ItemId = ItemId(3827);
/// Canonical `MonkStaffT3` ("Sky Dragon's Fury").
pub const ITEM_SKY_DRAGONS_FURY: ItemId = ItemId(3858);
/// Canonical `DD2BetsyBow` ("Aerial Bane").
pub const ITEM_AERIAL_BANE: ItemId = ItemId(3859);
/// Canonical `ApprenticeStaffT3` ("Betsy's Wrath").
pub const ITEM_BETSYS_WRATH: ItemId = ItemId(3870);
/// Canonical `BetsyWings` ("Betsy's Wings").
pub const ITEM_BETSYS_WINGS: ItemId = ItemId(3883);
/// Canonical `DarkMageBookMountItem` ("Dark Mage's Tome").
pub const ITEM_DARK_MAGES_TOME: ItemId = ItemId(4796);

// --- Event Boss & Special Projectiles ---
pub const PROJ_SPIKY_BALL: ProjectileId = ProjectileId(24);
pub const PROJ_ROCKET_I: ProjectileId = ProjectileId(134);
pub const PROJ_CANNONBALL_HOSTILE: ProjectileId = ProjectileId(240);
pub const PROJ_FLAMING_WOOD: ProjectileId = ProjectileId(325);
pub const PROJ_GREEK_FIRE_1: ProjectileId = ProjectileId(326);
pub const PROJ_GREEK_FIRE_2: ProjectileId = ProjectileId(327);
pub const PROJ_GREEK_FIRE_3: ProjectileId = ProjectileId(328);
pub const PROJ_FLAMING_SCYTHE: ProjectileId = ProjectileId(329);
pub const PROJ_PINE_NEEDLE_HOSTILE: ProjectileId = ProjectileId(345);
pub const PROJ_ORNAMENT_HOSTILE: ProjectileId = ProjectileId(346);
pub const PROJ_FROST_WAVE: ProjectileId = ProjectileId(348);
pub const PROJ_FROST_SHARD: ProjectileId = ProjectileId(349);
pub const PROJ_PRESENT: ProjectileId = ProjectileId(351);
pub const PROJ_SAUCER_DEATHRAY: ProjectileId = ProjectileId(447);
pub const PROJ_SAUCER_MISSILE: ProjectileId = ProjectileId(448);
pub const PROJ_SAUCER_LASER: ProjectileId = ProjectileId(449);
pub const PROJ_DD2_OGRE_STOMP: ProjectileId = ProjectileId(670);
pub const PROJ_DD2_DARK_MAGE_RAISE: ProjectileId = ProjectileId(673);
pub const PROJ_DD2_DARK_MAGE_HEAL: ProjectileId = ProjectileId(674);
pub const PROJ_DD2_DARK_MAGE_BOLT: ProjectileId = ProjectileId(675);
pub const PROJ_DD2_OGRE_SPIT: ProjectileId = ProjectileId(676);
pub const PROJ_DD2_OGRE_SMASH: ProjectileId = ProjectileId(683);
pub const PROJ_DD2_BETSY_FIREBALL: ProjectileId = ProjectileId(686);
pub const PROJ_DD2_BETSY_FLAME_BREATH: ProjectileId = ProjectileId(687);
pub const PROJ_TORCH_GOD: ProjectileId = ProjectileId(949);

// --- Torch Item IDs for Torch God's Favor Biome Swap ---
pub const TILE_TORCH: u16 = 4;
pub const ITEM_TORCH_NORMAL: ItemId = ItemId(8);
pub const ITEM_TORCH_ICE: ItemId = ItemId(974);
pub const ITEM_TORCH_CORRUPT: ItemId = ItemId(433);
pub const ITEM_TORCH_CRIMSON: ItemId = ItemId(4383);
pub const ITEM_TORCH_HALLOWED: ItemId = ItemId(4384);
pub const ITEM_TORCH_JUNGLE: ItemId = ItemId(4385);
pub const ITEM_TORCH_DESERT: ItemId = ItemId(4387);
pub const ITEM_TORCH_MUSHROOM: ItemId = ItemId(523);
pub const ITEM_TORCH_DEMON: ItemId = ItemId(432);
pub const ITEM_TORCH_BONE: ItemId = ItemId(3004);
pub const ITEM_TORCH_AETHER: ItemId = ItemId(5353);

// ============================================================================
// Common Simulation Event Output Types
// ============================================================================

/// Identifies an event miniboss or boss encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventBossKind {
    FlyingDutchman,
    Mothron,
    MourningWood,
    Pumpking,
    Everscream,
    SantaNk1,
    IceQueen,
    MartianSaucer,
    DarkMage,
    Ogre,
    Betsy,
}

impl EventBossKind {
    /// Returns the primary Terraria `NPCID` for this boss.
    pub const fn npc_id(self) -> NpcId {
        match self {
            Self::FlyingDutchman => NPC_FLYING_DUTCHMAN,
            Self::Mothron => NPC_MOTHRON,
            Self::MourningWood => NPC_MOURNING_WOOD,
            Self::Pumpking => NPC_PUMPKING,
            Self::Everscream => NPC_EVERSCREAM,
            Self::SantaNk1 => NPC_SANTA_NK1,
            Self::IceQueen => NPC_ICE_QUEEN,
            Self::MartianSaucer => NPC_MARTIAN_SAUCER_CORE,
            Self::DarkMage => NPC_DARK_MAGE_T1,
            Self::Ogre => NPC_OGRE_T2,
            Self::Betsy => NPC_BETSY,
        }
    }
}

/// Identifies which major invasion or special event is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ActiveInvasionKind {
    #[default]
    None,
    PirateInvasion,
    SolarEclipse,
    PumpkinMoon,
    FrostMoon,
    MartianMadness,
    OldOnesArmy,
    TorchGod,
}

/// A hostile or event projectile emitted during a boss or event AI tick.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EventProjectileSpawn {
    pub projectile_id: ProjectileId,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub damage: i32,
}

/// An NPC spawn emitted by a wave, portal, or boss ability.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EventNpcSpawn {
    pub npc_type: NpcId,
    pub position: WorldPos,
    pub velocity: Vec2,
}

/// Aggregated simulation output for a single boss or event tick.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventTickOutput {
    pub spawned_npcs: Vec<EventNpcSpawn>,
    pub spawned_projectiles: Vec<EventProjectileSpawn>,
    pub dropped_items: Vec<Item>,
    pub status_messages: Vec<String>,
    pub event_completed: bool,
    pub event_failed: bool,
}

// ============================================================================
// 1. Pirate Invasion & Flying Dutchman
// ============================================================================

/// Phase state for the Flying Dutchman (`491` + 4 Cannons `492`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlyingDutchmanPhase {
    /// Phase 1: hovers overhead firing broadsides and deploying pirate crew.
    HoverBroadside,
    /// Phase 2 (`<= 2` cannons alive): faster strafing and rapid staggered barrages.
    RapidBarrage,
}

/// Simulation state for a single Flying Dutchman broadside cannon (`492`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DutchmanCannon {
    pub hp: i32,
    pub max_hp: i32,
    pub offset_x: i32,
}

impl DutchmanCannon {
    pub const fn is_alive(self) -> bool {
        self.hp > 0
    }
}

/// Simulation state machine for the **Flying Dutchman** (`491` + 4 Cannons `492`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlyingDutchmanState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub game_mode: u8,
    pub cannons: [DutchmanCannon; 4],
    pub phase: FlyingDutchmanPhase,
    pub tick_counter: u32,
}

impl FlyingDutchmanState {
    /// Spawns a Flying Dutchman with 4 mode-scaled broadside cannons.
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let cannon_hp = match game_mode {
            2 => 6_000,
            1 => 4_000,
            _ => 2_000,
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            game_mode,
            cannons: [
                DutchmanCannon {
                    hp: cannon_hp,
                    max_hp: cannon_hp,
                    offset_x: -96,
                },
                DutchmanCannon {
                    hp: cannon_hp,
                    max_hp: cannon_hp,
                    offset_x: -32,
                },
                DutchmanCannon {
                    hp: cannon_hp,
                    max_hp: cannon_hp,
                    offset_x: 32,
                },
                DutchmanCannon {
                    hp: cannon_hp,
                    max_hp: cannon_hp,
                    offset_x: 96,
                },
            ],
            phase: FlyingDutchmanPhase::HoverBroadside,
            tick_counter: 0,
        }
    }

    /// Number of remaining active cannons (`0..=4`).
    pub fn alive_cannons(&self) -> usize {
        self.cannons.iter().filter(|c| c.is_alive()).count()
    }

    /// Applies damage to one of the 4 broadside cannons (`index` in `0..4`).
    /// Returns `true` if the Flying Dutchman was defeated by this hit.
    pub fn damage_cannon(&mut self, index: usize, amount: i32) -> bool {
        if !self.active || index >= self.cannons.len() || amount <= 0 {
            return false;
        }
        let cannon = &mut self.cannons[index];
        cannon.hp = (cannon.hp - amount).max(0);
        let alive = self.alive_cannons();
        if alive <= 2 && alive > 0 {
            self.phase = FlyingDutchmanPhase::RapidBarrage;
        }
        if alive == 0 {
            self.active = false;
            return true;
        }
        false
    }

    /// Advances the Flying Dutchman 2-phase hover/broadside AI by one tick.
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active {
            return out;
        }
        self.tick_counter += 1;
        let alive = self.alive_cannons();
        if alive == 0 {
            self.active = false;
            return out;
        }
        self.phase = if alive <= 2 {
            FlyingDutchmanPhase::RapidBarrage
        } else {
            FlyingDutchmanPhase::HoverBroadside
        };

        let hover_speed = match self.phase {
            FlyingDutchmanPhase::HoverBroadside => 4.2,
            FlyingDutchmanPhase::RapidBarrage => 6.4,
        };
        let target = Vec2::new(player_pos.0.x, player_pos.0.y - 180.0);
        let delta = target - self.position.0;
        let desired = delta.normalize_or_zero() * hover_speed;
        self.velocity = self.velocity.lerp(desired, 0.12);
        self.position.0 += self.velocity;

        let fire_interval = match self.phase {
            FlyingDutchmanPhase::HoverBroadside => 75,
            FlyingDutchmanPhase::RapidBarrage => 45,
        };
        let dmg = match self.game_mode {
            2 => 180,
            1 => 120,
            _ => 60,
        };

        if self.tick_counter.is_multiple_of(fire_interval) {
            for cannon in &self.cannons {
                if !cannon.is_alive() {
                    continue;
                }
                let origin = WorldPos(self.position.0 + Vec2::new(cannon.offset_x as f32, 24.0));
                let dir = (player_pos.0 - origin.0).normalize_or_zero();
                let vel = Vec2::new(dir.x * 7.5, (dir.y * 7.5).min(4.5) - 2.0);
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_CANNONBALL_HOSTILE,
                    position: origin,
                    velocity: vel,
                    damage: dmg,
                });
            }
        }

        let crew_interval = match self.phase {
            FlyingDutchmanPhase::HoverBroadside => 150,
            FlyingDutchmanPhase::RapidBarrage => 110,
        };
        if self.tick_counter.is_multiple_of(crew_interval) {
            let crew = match (self.tick_counter / crew_interval) % 4 {
                0 => NPC_PIRATE_DECKHAND,
                1 => NPC_PIRATE_CORSAIR,
                2 => NPC_PIRATE_CROSSBOWER,
                _ => NPC_PIRATE_DEADEYE,
            };
            out.spawned_npcs.push(EventNpcSpawn {
                npc_type: crew,
                position: WorldPos(self.position.0 + Vec2::new(0.0, 36.0)),
                velocity: Vec2::new(0.0, 2.0),
            });
        }
        out
    }
}

/// Generates authentic **Flying Dutchman** (`491`) drops:
/// Cutlass (`672`), Discount Card (`854`), Lucky Coin (`855`), Coin Gun (`905`),
/// and **The Black Spot** (`4792`) in Master Mode.
pub fn generate_flying_dutchman_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4455_5443_484D_414E);
    let mut drops = vec![Item::new(ITEM_GOLD_COIN, 5 + (roll % 6) as i32)];

    // High-value rare pirate loot table (Coin Gun, Lucky Coin, Discount Card, Cutlass)
    let rare_roll = (roll >> 8) % 100;
    if rare_roll < 5 {
        drops.push(Item::new(ITEM_COIN_GUN, 1));
    } else if rare_roll < 15 {
        drops.push(Item::new(ITEM_LUCKY_COIN, 1));
    } else if rare_roll < 30 {
        drops.push(Item::new(ITEM_DISCOUNT_CARD, 1));
    } else if rare_roll < 70 {
        drops.push(Item::new(ITEM_CUTLASS, 1));
    }

    // Master Mode exclusive mount: The Black Spot (4792, 25% chance)
    if game_mode >= 2 && (roll >> 16).is_multiple_of(4) {
        drops.push(Item::new(ITEM_THE_BLACK_SPOT, 1));
    }
    drops
}

/// State tracker for the Hardmode **Pirate Invasion** (`Pirate Map` `1315`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PirateInvasion {
    pub active: bool,
    pub progress_points: u32,
    pub target_points: u32,
    pub dutchman_spawned: bool,
    pub dutchman: Option<FlyingDutchmanState>,
    pub defeated_once: bool,
}

impl Default for PirateInvasion {
    fn default() -> Self {
        Self::new()
    }
}

impl PirateInvasion {
    pub const fn new() -> Self {
        Self {
            active: false,
            progress_points: 0,
            target_points: 180,
            dutchman_spawned: false,
            dutchman: None,
            defeated_once: false,
        }
    }

    /// Calculates total Pirate Invasion kill points (`120 + 60 * players`).
    pub const fn required_points(players: usize) -> u32 {
        let count = if players == 0 { 1 } else { players as u32 };
        120 + 60 * count
    }

    /// Starts the Pirate Invasion via `Pirate Map` (`1315`) or natural Hardmode trigger.
    pub fn start(&mut self, players: usize) -> bool {
        if self.active {
            return false;
        }
        self.active = true;
        self.progress_points = 0;
        self.target_points = Self::required_points(players);
        self.dutchman_spawned = false;
        self.dutchman = None;
        true
    }

    /// Returns completion percentage clamped to `0..=100`.
    pub fn progress_percent(&self) -> u8 {
        if !self.active || self.target_points == 0 {
            return 0;
        }
        ((self.progress_points.saturating_mul(100)) / self.target_points).min(100) as u8
    }

    /// Returns the authentic Pirate Invasion enemy pool.
    pub fn spawn_pool(&self) -> &'static [NpcId] {
        &[
            NPC_PIRATE_DECKHAND,
            NPC_PIRATE_CORSAIR,
            NPC_PIRATE_DEADEYE,
            NPC_PIRATE_CROSSBOWER,
            NPC_PIRATE_CAPTAIN,
            NPC_PARROT,
        ]
    }

    /// Records a pirate enemy defeat and returns `true` if the invasion completes.
    pub fn record_kill(&mut self, npc_id: NpcId) -> bool {
        if !self.active {
            return false;
        }
        let pts = match npc_id.0 {
            212..=215 | 252 => 1,
            216 => 5,
            491 => 10,
            _ => return false,
        };
        self.progress_points = self.progress_points.saturating_add(pts);
        if self.progress_points >= self.target_points {
            self.active = false;
            self.dutchman = None;
            self.defeated_once = true;
            return true;
        }
        false
    }

    /// Spawns a Flying Dutchman once the invasion reaches `>= 50%` progress.
    pub fn try_spawn_dutchman(&mut self, player_pos: WorldPos, game_mode: u8) -> bool {
        if !self.active || self.dutchman.is_some() || self.progress_percent() < 50 {
            return false;
        }
        let spawn_pos = WorldPos(player_pos.0 + Vec2::new(0.0, -240.0));
        self.dutchman = Some(FlyingDutchmanState::spawn(spawn_pos, game_mode));
        self.dutchman_spawned = true;
        true
    }
}

// ============================================================================
// 2. Solar Eclipse & Mothron
// ============================================================================

/// AI phase state machine for **Mothron** (`477`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MothronPhase {
    Hover,
    /// Executes 3 consecutive high-speed dashes at the player.
    ChargeDash {
        dashes_remaining: u8,
    },
    /// Pauses and lays 1–3 Mothron Eggs (`478`).
    LayingEggs {
        eggs_remaining: u8,
    },
}

/// Active **Mothron Egg** (`478`) counting down to hatch into a **Baby Mothron** (`479`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MothronEggState {
    pub position: WorldPos,
    pub hp: i32,
    pub hatch_ticks_remaining: u32,
}

/// Simulation state for **Mothron** (`477`), its eggs (`478`), and hatched babies (`479`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MothronState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub phase: MothronPhase,
    pub phase_ticks: u32,
    pub eggs: Vec<MothronEggState>,
}

impl MothronState {
    /// Spawns Mothron (`477`) with mode-scaled HP (`6,000` Classic / `12,000` Expert / `18,000` Master).
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 18_000,
            1 => 12_000,
            _ => 6_000,
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            hp,
            max_hp: hp,
            game_mode,
            phase: MothronPhase::Hover,
            phase_ticks: 0,
            eggs: Vec::new(),
        }
    }

    /// Advances Mothron's 3-dash + egg-laying + egg-hatching cycle by one tick.
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();

        // Always tick laid eggs so they hatch into Baby Mothrons (479)
        let mut remaining_eggs = Vec::with_capacity(self.eggs.len());
        for mut egg in self.eggs.drain(..) {
            if egg.hp <= 0 {
                continue;
            }
            if egg.hatch_ticks_remaining <= 1 {
                out.spawned_npcs.push(EventNpcSpawn {
                    npc_type: NPC_MOTHRON_SPAWN,
                    position: egg.position,
                    velocity: Vec2::new(0.0, -3.0),
                });
            } else {
                egg.hatch_ticks_remaining -= 1;
                remaining_eggs.push(egg);
            }
        }
        self.eggs = remaining_eggs;

        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }

        self.phase_ticks += 1;
        let to_player = player_pos.0 - self.position.0;

        match self.phase {
            MothronPhase::Hover => {
                let desired = (to_player + Vec2::new(0.0, -110.0)).normalize_or_zero() * 5.2;
                self.velocity = self.velocity.lerp(desired, 0.12);
                self.position.0 += self.velocity;
                if self.phase_ticks >= 60 {
                    self.phase = MothronPhase::ChargeDash {
                        dashes_remaining: 3,
                    };
                    self.phase_ticks = 0;
                }
            }
            MothronPhase::ChargeDash { dashes_remaining } => {
                if self.phase_ticks == 1 {
                    self.velocity = to_player.normalize_or_zero() * 14.5;
                }
                self.position.0 += self.velocity;
                self.velocity *= 0.96;
                if self.phase_ticks >= 35 {
                    self.phase_ticks = 0;
                    if dashes_remaining > 1 {
                        self.phase = MothronPhase::ChargeDash {
                            dashes_remaining: dashes_remaining - 1,
                        };
                    } else {
                        self.phase = MothronPhase::LayingEggs { eggs_remaining: 3 };
                    }
                }
            }
            MothronPhase::LayingEggs { eggs_remaining } => {
                self.velocity *= 0.85;
                self.position.0 += self.velocity;
                if self.phase_ticks >= 25 {
                    self.phase_ticks = 0;
                    let egg_pos = WorldPos(self.position.0 + Vec2::new(0.0, 20.0));
                    let egg_hp = match self.game_mode {
                        2 => 600,
                        1 => 400,
                        _ => 200,
                    };
                    self.eggs.push(MothronEggState {
                        position: egg_pos,
                        hp: egg_hp,
                        hatch_ticks_remaining: 180,
                    });
                    out.spawned_npcs.push(EventNpcSpawn {
                        npc_type: NPC_MOTHRON_EGG,
                        position: egg_pos,
                        velocity: Vec2::ZERO,
                    });
                    if eggs_remaining > 1 {
                        self.phase = MothronPhase::LayingEggs {
                            eggs_remaining: eggs_remaining - 1,
                        };
                    } else {
                        self.phase = MothronPhase::Hover;
                    }
                }
            }
        }
        out
    }
}

/// Generates authentic **Mothron** (`477`) drops:
/// **Broken Hero Sword** (`1570`), **The Eye of Cthulhu** yoyo (`3292`, post-Plantera),
/// and **Mothron Wings** (`2770`, post-Plantera).
pub fn generate_mothron_drops(downed_plantera: bool, game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4D4F_5448_524F_4E00);
    let mut drops = vec![Item::new(ITEM_GOLD_COIN, 5)];

    // Broken Hero Sword (1570): 25% Classic / ~44% Expert+
    let bhs_pct = if game_mode >= 1 { 44 } else { 25 };
    if (roll % 100) < bhs_pct {
        drops.push(Item::new(ITEM_BROKEN_HERO_SWORD, 1));
    }

    if downed_plantera {
        // The Eye of Cthulhu yoyo (3292): 33% Classic / 55% Expert+
        let yoyo_pct = if game_mode >= 1 { 55 } else { 33 };
        if ((roll >> 8) % 100) < yoyo_pct {
            drops.push(Item::new(ITEM_THE_EYE_OF_CTHULHU_YOYO, 1));
        }
        // Mothron Wings (2770): 5% Classic / 10% Expert+
        let wings_pct = if game_mode >= 1 { 10 } else { 5 };
        if ((roll >> 16) % 100) < wings_pct {
            drops.push(Item::new(ITEM_MOTH_WINGS, 1));
        }
    }
    drops
}

/// State tracker for the Hardmode daytime **Solar Eclipse** event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolarEclipse {
    pub active: bool,
    pub downed_any_mech: bool,
    pub downed_all_mechs: bool,
    pub downed_plantera: bool,
    pub mothron: Option<MothronState>,
}

impl Default for SolarEclipse {
    fn default() -> Self {
        Self::new()
    }
}

impl SolarEclipse {
    pub const fn new() -> Self {
        Self {
            active: false,
            downed_any_mech: false,
            downed_all_mechs: false,
            downed_plantera: false,
            mothron: None,
        }
    }

    /// Evaluates natural dawn trigger (`5%` = `1/20` chance when at least one Mechanical Boss is defeated).
    pub fn roll_dawn_trigger(&mut self, roll: u64, downed_any_mech: bool) -> bool {
        self.downed_any_mech |= downed_any_mech;
        if self.active || !self.downed_any_mech {
            return false;
        }
        if roll.is_multiple_of(20) {
            self.active = true;
            return true;
        }
        false
    }

    /// Forces a Solar Eclipse using `Solar Tablet` (`2767`) during daytime.
    pub fn trigger_with_tablet(&mut self, is_daytime: bool) -> bool {
        if !is_daytime || self.active {
            return false;
        }
        self.active = true;
        true
    }

    /// Returns the progression-scaled Solar Eclipse enemy spawn pool.
    pub fn spawn_pool(&self) -> Vec<NpcId> {
        let mut pool = vec![
            NPC_FRANKENSTEIN,
            NPC_SWAMP_THING,
            NPC_VAMPIRE_BAT,
            NPC_VAMPIRE,
            NPC_EYEZOR,
            NPC_CREATURE_FROM_THE_DEEP,
            NPC_FRITZ,
            NPC_THE_POSSESSED,
        ];
        if self.downed_all_mechs {
            pool.push(NPC_REAPER);
            pool.push(NPC_MOTHRON);
        }
        if self.downed_plantera {
            pool.push(NPC_BUTCHER);
            pool.push(NPC_NAILHEAD);
            pool.push(NPC_DEADLY_SPHERE);
            pool.push(NPC_PSYCHO);
            pool.push(NPC_DR_MAN_FLY);
        }
        pool
    }

    /// Ticks the Solar Eclipse; automatically concludes at dusk (`is_daytime == false`).
    pub fn tick(&mut self, is_daytime: bool) -> bool {
        if self.active && !is_daytime {
            self.active = false;
            self.mothron = None;
            return true;
        }
        false
    }
}

// ============================================================================
// 3. Pumpkin Moon (15 Waves), Mourning Wood & Pumpking
// ============================================================================

/// Cumulative per-wave point thresholds for Pumpkin Moon Waves 1–14 (Wave 15 is Final Wave).
pub const PUMPKIN_MOON_WAVE_THRESHOLDS: [u32; 15] = [
    25,
    40,
    50,
    80,
    100,
    140,
    180,
    220,
    280,
    350,
    450,
    600,
    750,
    1000,
    u32::MAX,
];

/// Attack state for **Mourning Wood** (`325`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MourningWoodPhase {
    Advancing,
    FlamingWoodVolley,
    GreekFireBarrage,
}

/// Simulation state for **Mourning Wood** (`325`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MourningWoodState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub phase: MourningWoodPhase,
    pub tick_counter: u32,
}

impl MourningWoodState {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 22_950,
            1 => 18_000,
            _ => 14_000,
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            hp,
            max_hp: hp,
            game_mode,
            phase: MourningWoodPhase::Advancing,
            tick_counter: 0,
        }
    }

    /// Advances Mourning Wood AI (Flaming Wood `325` + Greek Fire `326..=328`).
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.tick_counter += 1;
        let to_player = player_pos.0 - self.position.0;
        let cycle = self.tick_counter % 240;

        self.phase = if cycle < 100 {
            MourningWoodPhase::Advancing
        } else if cycle < 170 {
            MourningWoodPhase::FlamingWoodVolley
        } else {
            MourningWoodPhase::GreekFireBarrage
        };

        let dmg = match self.game_mode {
            2 => 160,
            1 => 110,
            _ => 65,
        };

        match self.phase {
            MourningWoodPhase::Advancing => {
                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.velocity = Vec2::new(dir_x * 2.6, 0.0);
                self.position.0 += self.velocity;
            }
            MourningWoodPhase::FlamingWoodVolley => {
                self.velocity = Vec2::ZERO;
                if self.tick_counter.is_multiple_of(12) {
                    let dir = to_player.normalize_or_zero();
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_FLAMING_WOOD,
                        position: self.position,
                        velocity: dir * 9.5,
                        damage: dmg,
                    });
                }
            }
            MourningWoodPhase::GreekFireBarrage => {
                self.velocity = Vec2::ZERO;
                if self.tick_counter.is_multiple_of(15) {
                    let variant = match (self.tick_counter / 15) % 3 {
                        0 => PROJ_GREEK_FIRE_1,
                        1 => PROJ_GREEK_FIRE_2,
                        _ => PROJ_GREEK_FIRE_3,
                    };
                    let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: variant,
                        position: WorldPos(self.position.0 + Vec2::new(0.0, -32.0)),
                        velocity: Vec2::new(dir_x * 4.8, -6.5),
                        damage: dmg,
                    });
                }
            }
        }
        out
    }
}

/// Generates authentic **Mourning Wood** (`325`) drops:
/// Spooky Wood (`1729`), Necromantic Scroll (`1845`), Stake Launcher (`1835`),
/// Witch's Broom (`4444` Expert+), and Hexxed Branch (`4793` Master).
pub fn generate_mourning_wood_drops(wave: u8, game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4D4F_5552_4E49_4E47 ^ (wave as u64));
    let spooky_wood = 30 + (roll % 21) as i32;
    let mut drops = vec![
        Item::new(ITEM_SPOOKY_WOOD, spooky_wood),
        Item::new(ITEM_GOLD_COIN, 5),
    ];

    // Wave-scaled drop chance: 100% by Wave 15
    let drop_chance_pct = if wave >= 15 {
        100
    } else {
        (15 + (wave as u64) * 5).min(95)
    };
    if ((roll >> 8) % 100) < drop_chance_pct {
        const POOL: [ItemId; 2] = [ITEM_NECROMANTIC_SCROLL, ITEM_STAKE_LAUNCHER];
        drops.push(Item::new(POOL[((roll >> 16) as usize) % POOL.len()], 1));
    }
    if game_mode >= 1 && ((roll >> 24) % 100) < (drop_chance_pct / 4).max(10) {
        drops.push(Item::new(ITEM_WITCHS_BROOM, 1));
    }
    if game_mode >= 2 && ((roll >> 32) % 100) < (drop_chance_pct / 4).max(10) {
        drops.push(Item::new(ITEM_HEXXED_BRANCH, 1));
    }
    drops
}

/// Authentic 3-face attack states of **Pumpking** (`327` + Scythes `328`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PumpkingFace {
    /// Face 0: Fires homing Flaming Scythes (`329`).
    FlamingScythes,
    /// Face 1: Rains Greek Fire (`326..=328`) from overhead.
    GreekFire,
    /// Face 2: Rapid twin-blade slashes with Pumpking Scythe hands (`328`).
    BladeSlash,
}

/// Simulation state for **Pumpking** (`327`) and its twin scythe hands (`328`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PumpkingState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub left_blade_pos: WorldPos,
    pub right_blade_pos: WorldPos,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub face: PumpkingFace,
    pub face_ticks: u32,
}

impl PumpkingState {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 44_625,
            1 => 35_000,
            _ => 26_000,
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            left_blade_pos: WorldPos(position.0 + Vec2::new(-90.0, 20.0)),
            right_blade_pos: WorldPos(position.0 + Vec2::new(90.0, 20.0)),
            hp,
            max_hp: hp,
            game_mode,
            face: PumpkingFace::FlamingScythes,
            face_ticks: 0,
        }
    }

    /// Advances Pumpking's 3 face-cycling attack states (`FlamingScythes` -> `GreekFire` -> `BladeSlash`).
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.face_ticks += 1;
        if self.face_ticks > 120 {
            self.face_ticks = 1;
            self.face = match self.face {
                PumpkingFace::FlamingScythes => PumpkingFace::GreekFire,
                PumpkingFace::GreekFire => PumpkingFace::BladeSlash,
                PumpkingFace::BladeSlash => PumpkingFace::FlamingScythes,
            };
        }

        let target = Vec2::new(player_pos.0.x, player_pos.0.y - 160.0);
        let desired = (target - self.position.0).normalize_or_zero() * 6.0;
        self.velocity = self.velocity.lerp(desired, 0.14);
        self.position.0 += self.velocity;

        let dmg = match self.game_mode {
            2 => 180,
            1 => 125,
            _ => 75,
        };

        match self.face {
            PumpkingFace::FlamingScythes => {
                self.left_blade_pos = WorldPos(self.position.0 + Vec2::new(-95.0, 15.0));
                self.right_blade_pos = WorldPos(self.position.0 + Vec2::new(95.0, 15.0));
                if self.face_ticks.is_multiple_of(30) {
                    let dir = (player_pos.0 - self.position.0).normalize_or_zero();
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_FLAMING_SCYTHE,
                        position: self.position,
                        velocity: dir * 8.5,
                        damage: dmg,
                    });
                }
            }
            PumpkingFace::GreekFire => {
                self.left_blade_pos = WorldPos(self.position.0 + Vec2::new(-75.0, -30.0));
                self.right_blade_pos = WorldPos(self.position.0 + Vec2::new(75.0, -30.0));
                if self.face_ticks.is_multiple_of(15) {
                    let spread = ((self.face_ticks as f32 / 15.0) - 4.0) * 1.1;
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_GREEK_FIRE_1,
                        position: WorldPos(self.position.0 + Vec2::new(0.0, 24.0)),
                        velocity: Vec2::new(spread, 4.5),
                        damage: dmg,
                    });
                }
            }
            PumpkingFace::BladeSlash => {
                // Lunges twin blades alternately toward the player
                let slash_vec = (player_pos.0 - self.position.0).clamp_length_max(160.0);
                if (self.face_ticks / 20).is_multiple_of(2) {
                    self.left_blade_pos = WorldPos(self.position.0 + slash_vec);
                    self.right_blade_pos = WorldPos(self.position.0 + Vec2::new(90.0, 10.0));
                } else {
                    self.right_blade_pos = WorldPos(self.position.0 + slash_vec);
                    self.left_blade_pos = WorldPos(self.position.0 + Vec2::new(-90.0, 10.0));
                }
                if self.face_ticks.is_multiple_of(40) {
                    out.spawned_npcs.push(EventNpcSpawn {
                        npc_type: NPC_PUMPKING_SCYTHE,
                        position: self.left_blade_pos,
                        velocity: (player_pos.0 - self.left_blade_pos.0).normalize_or_zero() * 9.0,
                    });
                }
            }
        }
        out
    }
}

/// Generates authentic **Pumpking** (`327`) drops:
/// The Horseman's Blade (`1826`), Raven Staff (`1802`), Bat Scepter (`1801`),
/// and Dark Harvest (`4680`).
pub fn generate_pumpking_drops(wave: u8, _game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x5055_4D50_4B49_4E47 ^ (wave as u64));
    let mut drops = vec![Item::new(ITEM_GOLD_COIN, 10)];
    let drop_chance_pct = if wave >= 15 {
        100
    } else {
        (12 + (wave as u64) * 6).min(95)
    };
    if ((roll >> 8) % 100) < drop_chance_pct {
        const WEAPONS: [ItemId; 4] = [
            ITEM_THE_HORSEMANS_BLADE,
            ITEM_RAVEN_STAFF,
            ITEM_BAT_SCEPTER,
            ITEM_DARK_HARVEST,
        ];
        drops.push(Item::new(
            WEAPONS[((roll >> 16) as usize) % WEAPONS.len()],
            1,
        ));
    }
    drops
}

/// State tracker for the 15-wave nighttime **Pumpkin Moon** event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PumpkinMoon {
    pub active: bool,
    pub wave: u8,
    pub wave_points: u32,
    pub total_points: u32,
    pub reached_final_wave: bool,
}

impl Default for PumpkinMoon {
    fn default() -> Self {
        Self::new()
    }
}

impl PumpkinMoon {
    pub const MAX_WAVE: u8 = 15;

    pub const fn new() -> Self {
        Self {
            active: false,
            wave: 0,
            wave_points: 0,
            total_points: 0,
            reached_final_wave: false,
        }
    }

    /// Starts Pumpkin Moon using `Pumpkin Moon Medallion` (`1844`) at night.
    pub fn start(&mut self, is_daytime: bool) -> bool {
        if is_daytime || self.active {
            return false;
        }
        self.active = true;
        self.wave = 1;
        self.wave_points = 0;
        self.total_points = 0;
        self.reached_final_wave = false;
        true
    }

    /// Point threshold required to advance from the current wave.
    pub fn current_wave_threshold(&self) -> u32 {
        let idx = self.wave.saturating_sub(1).min(Self::MAX_WAVE - 1) as usize;
        PUMPKIN_MOON_WAVE_THRESHOLDS[idx]
    }

    /// Point value awarded for defeating a Pumpkin Moon enemy.
    pub const fn kill_points(npc_id: NpcId) -> u32 {
        match npc_id.0 {
            305..=314 => 1,
            326 => 2,
            329 => 4,
            330 => 8,
            315 => 25,
            325 => 75,
            327 => 150,
            _ => 0,
        }
    }

    /// Records a kill and advances waves cleanly up to Wave 15. Returns the new wave number.
    pub fn record_kill(&mut self, npc_id: NpcId) -> u8 {
        if !self.active {
            return 0;
        }
        let pts = Self::kill_points(npc_id);
        if pts == 0 {
            return self.wave;
        }
        self.total_points = self.total_points.saturating_add(pts);
        self.wave_points = self.wave_points.saturating_add(pts);
        while self.wave < Self::MAX_WAVE {
            let threshold = self.current_wave_threshold();
            if self.wave_points >= threshold {
                self.wave_points -= threshold;
                self.wave += 1;
                if self.wave >= Self::MAX_WAVE {
                    self.reached_final_wave = true;
                }
            } else {
                break;
            }
        }
        self.wave
    }

    /// Returns active spawn pool for the current Pumpkin Moon wave.
    pub fn spawn_pool(&self) -> Vec<NpcId> {
        let mut pool = vec![NPC_SCARECROW];
        if self.wave >= 2 {
            pool.push(NPC_SPLINTERLING);
        }
        if self.wave >= 3 {
            pool.push(NPC_HELLHOUND);
        }
        if self.wave >= 4 {
            pool.push(NPC_MOURNING_WOOD);
        }
        if self.wave >= 5 {
            pool.push(NPC_POLTERGEIST);
        }
        if self.wave >= 6 {
            pool.push(NPC_HEADLESS_HORSEMAN);
        }
        if self.wave >= 7 {
            pool.push(NPC_PUMPKING);
        }
        pool
    }

    /// Ends Pumpkin Moon automatically at dawn (`is_daytime == true`).
    pub fn tick(&mut self, is_daytime: bool) -> bool {
        if self.active && is_daytime {
            self.active = false;
            return true;
        }
        false
    }
}

// ============================================================================
// 4. Frost Moon (20 Waves), Everscream, Santa-NK1 & Ice Queen
// ============================================================================

/// Per-wave point thresholds for Frost Moon Waves 1–19 (Wave 20 is Final Wave).
pub const FROST_MOON_WAVE_THRESHOLDS: [u32; 20] = [
    25,
    40,
    50,
    80,
    100,
    140,
    180,
    220,
    280,
    350,
    420,
    500,
    600,
    720,
    860,
    1020,
    1200,
    1400,
    1650,
    u32::MAX,
];

/// Attack state for **Everscream** (`344`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EverscreamPhase {
    Advancing,
    PineNeedleSpray,
    OrnamentToss,
}

/// Simulation state for **Everscream** (`344`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EverscreamState {
    pub active: bool,
    pub position: WorldPos,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub phase: EverscreamPhase,
    pub tick_counter: u32,
}

impl EverscreamState {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 21_450,
            1 => 16_900,
            _ => 13_000,
        };
        Self {
            active: true,
            position,
            hp,
            max_hp: hp,
            game_mode,
            phase: EverscreamPhase::Advancing,
            tick_counter: 0,
        }
    }

    /// Advances Everscream AI (Pine Needles `345` + Ornaments `346`).
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.tick_counter += 1;
        let to_player = player_pos.0 - self.position.0;
        let cycle = self.tick_counter % 210;
        self.phase = if cycle < 80 {
            EverscreamPhase::Advancing
        } else if cycle < 150 {
            EverscreamPhase::PineNeedleSpray
        } else {
            EverscreamPhase::OrnamentToss
        };

        let dmg = match self.game_mode {
            2 => 150,
            1 => 100,
            _ => 60,
        };

        match self.phase {
            EverscreamPhase::Advancing => {
                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.position.0.x += dir_x * 2.4;
            }
            EverscreamPhase::PineNeedleSpray => {
                if self.tick_counter.is_multiple_of(8) {
                    let dir = to_player.normalize_or_zero();
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_PINE_NEEDLE_HOSTILE,
                        position: self.position,
                        velocity: dir * 10.5,
                        damage: dmg,
                    });
                }
            }
            EverscreamPhase::OrnamentToss => {
                if self.tick_counter.is_multiple_of(18) {
                    let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_ORNAMENT_HOSTILE,
                        position: WorldPos(self.position.0 + Vec2::new(0.0, -30.0)),
                        velocity: Vec2::new(dir_x * 4.2, -7.0),
                        damage: dmg,
                    });
                }
            }
        }
        out
    }
}

/// Generates authentic **Everscream** (`344`) drops: Razorpine (`1930`) and Festive Wings (`1871`).
pub fn generate_everscream_drops(wave: u8, _game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4556_4552_5343_5245 ^ (wave as u64));
    let mut drops = vec![Item::new(ITEM_GOLD_COIN, 5)];
    let pct = if wave >= 20 {
        100
    } else {
        (10 + (wave as u64) * 4).min(90)
    };
    if ((roll >> 8) % 100) < pct {
        let item = if ((roll >> 16) & 1) == 0 {
            ITEM_RAZORPINE
        } else {
            ITEM_FESTIVE_WINGS
        };
        drops.push(Item::new(item, 1));
    }
    drops
}

/// Attack state for **Santa-NK1** (`346`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SantaNk1Attack {
    ChainGun,
    Missiles,
    SpikyBalls,
    Presents,
}

/// Simulation state for **Santa-NK1** (`346`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SantaNk1State {
    pub active: bool,
    pub position: WorldPos,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub face_destroyed: bool,
    pub attack: SantaNk1Attack,
    pub tick_counter: u32,
}

impl SantaNk1State {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 29_700,
            1 => 23_400,
            _ => 18_000,
        };
        Self {
            active: true,
            position,
            hp,
            max_hp: hp,
            game_mode,
            face_destroyed: false,
            attack: SantaNk1Attack::ChainGun,
            tick_counter: 0,
        }
    }

    /// Advances Santa-NK1 AI (Chain Gun, Missiles, Spiky Balls, Parachuting Presents).
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.tick_counter += 1;
        self.face_destroyed = self.hp * 2 <= self.max_hp;

        let to_player = player_pos.0 - self.position.0;
        let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
        self.position.0.x += dir_x * if self.face_destroyed { 2.8 } else { 2.0 };

        self.attack = match (self.tick_counter / 60) % 4 {
            0 => SantaNk1Attack::ChainGun,
            1 => SantaNk1Attack::Missiles,
            2 => SantaNk1Attack::SpikyBalls,
            _ => SantaNk1Attack::Presents,
        };

        let dmg = match self.game_mode {
            2 => 165,
            1 => 115,
            _ => 70,
        };
        let dir = to_player.normalize_or_zero();

        match self.attack {
            SantaNk1Attack::ChainGun if self.tick_counter.is_multiple_of(8) => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: ProjectileId(14), // Bullet
                    position: self.position,
                    velocity: dir * 13.0,
                    damage: dmg,
                });
            }
            SantaNk1Attack::Missiles if self.tick_counter.is_multiple_of(20) => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_ROCKET_I,
                    position: WorldPos(self.position.0 + Vec2::new(0.0, -24.0)),
                    velocity: dir * 9.0,
                    damage: dmg + 20,
                });
            }
            SantaNk1Attack::SpikyBalls if self.tick_counter.is_multiple_of(15) => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_SPIKY_BALL,
                    position: self.position,
                    velocity: Vec2::new(dir_x * 4.5, -5.0),
                    damage: dmg,
                });
            }
            SantaNk1Attack::Presents if self.tick_counter.is_multiple_of(20) => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_PRESENT,
                    position: WorldPos(self.position.0 + Vec2::new(0.0, -40.0)),
                    velocity: Vec2::new(dir_x * 3.0, -6.5),
                    damage: dmg + 10,
                });
            }
            _ => {}
        }
        out
    }
}

/// Generates authentic **Santa-NK1** (`346`) drops: Chain Gun (`1929`) and Elf Melter (`1910`).
pub fn generate_santa_nk1_drops(wave: u8, _game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x5341_4E54_414E_4B31 ^ (wave as u64));
    let mut drops = vec![Item::new(ITEM_GOLD_COIN, 8)];
    let pct = if wave >= 20 {
        100
    } else {
        (10 + (wave as u64) * 4).min(90)
    };
    if ((roll >> 8) % 100) < pct {
        let item = if ((roll >> 16) & 1) == 0 {
            ITEM_CHAIN_GUN
        } else {
            ITEM_ELF_MELTER
        };
        drops.push(Item::new(item, 1));
    }
    drops
}

/// Attack state for **Ice Queen** (`345`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IceQueenPhase {
    HoverFrostWave,
    SpinFrostShards,
    OverheadFrostShower,
}

/// Simulation state for **Ice Queen** (`345`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IceQueenState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub phase: IceQueenPhase,
    pub rotation: f32,
    pub tick_counter: u32,
}

impl IceQueenState {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 56_100,
            1 => 44_200,
            _ => 34_000,
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            hp,
            max_hp: hp,
            game_mode,
            phase: IceQueenPhase::HoverFrostWave,
            rotation: 0.0,
            tick_counter: 0,
        }
    }

    /// Advances Ice Queen AI (Hover Frost Wave `348`, Spin Spray `349`, Overhead Frost Shards `349`).
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.tick_counter += 1;
        let cycle = self.tick_counter % 240;
        self.phase = if cycle < 90 {
            IceQueenPhase::HoverFrostWave
        } else if cycle < 165 {
            IceQueenPhase::SpinFrostShards
        } else {
            IceQueenPhase::OverheadFrostShower
        };

        let dmg = match self.game_mode {
            2 => 170,
            1 => 120,
            _ => 72,
        };

        match self.phase {
            IceQueenPhase::HoverFrostWave => {
                let target = Vec2::new(player_pos.0.x + 180.0, player_pos.0.y - 120.0);
                let desired = (target - self.position.0).normalize_or_zero() * 7.5;
                self.velocity = self.velocity.lerp(desired, 0.14);
                self.position.0 += self.velocity;
                if self.tick_counter.is_multiple_of(22) {
                    let dir = (player_pos.0 - self.position.0).normalize_or_zero();
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_FROST_WAVE,
                        position: self.position,
                        velocity: dir * 10.0,
                        damage: dmg,
                    });
                }
            }
            IceQueenPhase::SpinFrostShards => {
                self.velocity *= 0.88;
                self.position.0 += self.velocity;
                self.rotation += 0.35;
                if self.tick_counter.is_multiple_of(10) {
                    let angle = self.rotation;
                    let dir = Vec2::new(angle.cos(), angle.sin());
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_FROST_SHARD,
                        position: self.position,
                        velocity: dir * 8.0,
                        damage: dmg,
                    });
                }
            }
            IceQueenPhase::OverheadFrostShower => {
                let target = Vec2::new(player_pos.0.x, player_pos.0.y - 220.0);
                let desired = (target - self.position.0).normalize_or_zero() * 8.5;
                self.velocity = self.velocity.lerp(desired, 0.16);
                self.position.0 += self.velocity;
                if self.tick_counter.is_multiple_of(12) {
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_FROST_SHARD,
                        position: self.position,
                        velocity: Vec2::new(0.0, 9.0),
                        damage: dmg,
                    });
                }
            }
        }
        out
    }
}

/// Generates authentic **Ice Queen** (`345`) drops:
/// Blizzard Staff (`1931`), North Pole (`1947`), and Snowman Cannon (`1946`).
pub fn generate_ice_queen_drops(wave: u8, _game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4943_4551_5545_454E ^ (wave as u64));
    let mut drops = vec![Item::new(ITEM_GOLD_COIN, 12)];
    let pct = if wave >= 20 {
        100
    } else {
        (12 + (wave as u64) * 4).min(95)
    };
    if ((roll >> 8) % 100) < pct {
        const WEAPONS: [ItemId; 3] = [ITEM_BLIZZARD_STAFF, ITEM_NORTH_POLE, ITEM_SNOWMAN_CANNON];
        drops.push(Item::new(
            WEAPONS[((roll >> 16) as usize) % WEAPONS.len()],
            1,
        ));
    }
    drops
}

/// State tracker for the 20-wave nighttime **Frost Moon** event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrostMoon {
    pub active: bool,
    pub wave: u8,
    pub wave_points: u32,
    pub total_points: u32,
    pub reached_final_wave: bool,
}

impl Default for FrostMoon {
    fn default() -> Self {
        Self::new()
    }
}

impl FrostMoon {
    pub const MAX_WAVE: u8 = 20;

    pub const fn new() -> Self {
        Self {
            active: false,
            wave: 0,
            wave_points: 0,
            total_points: 0,
            reached_final_wave: false,
        }
    }

    /// Starts Frost Moon using `Naughty Present` (`1958`) at night.
    pub fn start(&mut self, is_daytime: bool) -> bool {
        if is_daytime || self.active {
            return false;
        }
        self.active = true;
        self.wave = 1;
        self.wave_points = 0;
        self.total_points = 0;
        self.reached_final_wave = false;
        true
    }

    pub fn current_wave_threshold(&self) -> u32 {
        let idx = self.wave.saturating_sub(1).min(Self::MAX_WAVE - 1) as usize;
        FROST_MOON_WAVE_THRESHOLDS[idx]
    }

    pub const fn kill_points(npc_id: NpcId) -> u32 {
        match npc_id.0 {
            338..=340 | 342 => 2,
            341 | 350 | 352 => 4,
            347..=349 => 8,
            343 | 351 => 18,
            344 => 50,
            346 => 100,
            345 => 150,
            _ => 0,
        }
    }

    /// Records a Frost Moon kill and advances waves cleanly up to Wave 20.
    pub fn record_kill(&mut self, npc_id: NpcId) -> u8 {
        if !self.active {
            return 0;
        }
        let pts = Self::kill_points(npc_id);
        if pts == 0 {
            return self.wave;
        }
        self.total_points = self.total_points.saturating_add(pts);
        self.wave_points = self.wave_points.saturating_add(pts);
        while self.wave < Self::MAX_WAVE {
            let threshold = self.current_wave_threshold();
            if self.wave_points >= threshold {
                self.wave_points -= threshold;
                self.wave += 1;
                if self.wave >= Self::MAX_WAVE {
                    self.reached_final_wave = true;
                }
            } else {
                break;
            }
        }
        self.wave
    }

    /// Returns active Frost Moon spawn pool for the current wave.
    pub fn spawn_pool(&self) -> Vec<NpcId> {
        let mut pool = vec![NPC_ZOMBIE_ELF, NPC_GINGERBREAD_MAN];
        if self.wave >= 2 {
            pool.push(NPC_ELF_ARCHER);
            pool.push(NPC_PRESENT_MIMIC);
        }
        if self.wave >= 4 {
            pool.push(NPC_EVERSCREAM);
            pool.push(NPC_NUTCRACKER);
        }
        if self.wave >= 6 {
            pool.push(NPC_ELF_COPTER);
            pool.push(NPC_YETI);
        }
        if self.wave >= 7 {
            pool.push(NPC_SANTA_NK1);
            pool.push(NPC_KRAMPUS);
        }
        if self.wave >= 9 {
            pool.push(NPC_FLOCKO);
        }
        if self.wave >= 11 {
            pool.push(NPC_ICE_QUEEN);
        }
        pool
    }

    /// Ends Frost Moon automatically at dawn (`is_daytime == true`).
    pub fn tick(&mut self, is_daytime: bool) -> bool {
        if self.active && is_daytime {
            self.active = false;
            return true;
        }
        false
    }
}

// ============================================================================
// 5. Martian Madness, Martian Probe & Martian Saucer
// ============================================================================

/// Lifecycle state for a post-Golem **Martian Probe** (`399`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MartianProbePhase {
    Patrolling,
    ScanningPlayer,
    EscapingUpward,
    Escaped,
    Destroyed,
}

/// Simulation state for a **Martian Probe** (`399`) that triggers Martian Madness upon escaping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MartianProbeState {
    pub position: WorldPos,
    pub hp: i32,
    pub phase: MartianProbePhase,
    pub escape_ticks: u32,
}

impl MartianProbeState {
    pub const fn spawn(position: WorldPos) -> Self {
        Self {
            position,
            hp: 500,
            phase: MartianProbePhase::Patrolling,
            escape_ticks: 0,
        }
    }

    /// Advances the Martian Probe; returns `true` on the tick it escapes skyward to trigger Martian Madness.
    pub fn tick(&mut self, player_pos: WorldPos, downed_golem: bool) -> bool {
        if !downed_golem || self.hp <= 0 {
            if self.hp <= 0 {
                self.phase = MartianProbePhase::Destroyed;
            }
            return false;
        }
        match self.phase {
            MartianProbePhase::Patrolling => {
                if self.position.0.distance(player_pos.0) <= 320.0 {
                    self.phase = MartianProbePhase::ScanningPlayer;
                    self.escape_ticks = 0;
                }
                false
            }
            MartianProbePhase::ScanningPlayer => {
                self.escape_ticks += 1;
                if self.escape_ticks >= 20 {
                    self.phase = MartianProbePhase::EscapingUpward;
                    self.escape_ticks = 0;
                }
                false
            }
            MartianProbePhase::EscapingUpward => {
                self.position.0.y -= 12.0;
                self.escape_ticks += 1;
                if self.escape_ticks >= 60 {
                    self.phase = MartianProbePhase::Escaped;
                    return true;
                }
                false
            }
            MartianProbePhase::Escaped | MartianProbePhase::Destroyed => false,
        }
    }
}

/// Combat phase for the **Martian Saucer** (`392`/`393`/`394`/`395`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MartianSaucerPhase {
    /// Phase 1: 2 Laser Turrets (`393`) + 2 Missile Cannons (`394`) protect the Core (`395`).
    TurretsActive,
    /// Phase 2: All turrets destroyed; Core (`395`) exposed and sweeps continuous Deathrays (`447`).
    CoreDeathraySweep,
}

/// Simulation state for the **Martian Saucer** boss (`392` hull + `393`/`394` turrets + `395` core).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MartianSaucerState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub game_mode: u8,
    pub turret_hp: [i32; 2],
    pub cannon_hp: [i32; 2],
    pub core_hp: i32,
    pub core_max_hp: i32,
    pub phase: MartianSaucerPhase,
    pub sweep_dir: f32,
    pub tick_counter: u32,
}

impl MartianSaucerState {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let (turret, cannon, core) = match game_mode {
            2 => (10_000, 7_000, 20_000),
            1 => (7_500, 5_250, 15_000),
            _ => (5_000, 3_500, 10_000),
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            game_mode,
            turret_hp: [turret; 2],
            cannon_hp: [cannon; 2],
            core_hp: core,
            core_max_hp: core,
            phase: MartianSaucerPhase::TurretsActive,
            sweep_dir: 1.0,
            tick_counter: 0,
        }
    }

    pub fn alive_weapons(&self) -> usize {
        self.turret_hp.iter().filter(|&&hp| hp > 0).count()
            + self.cannon_hp.iter().filter(|&&hp| hp > 0).count()
    }

    /// Applies damage to one of the 4 outer weapons (`0..2` = Laser Turrets `393`, `2..4` = Missile Cannons `394`).
    pub fn damage_weapon(&mut self, index: usize, amount: i32) {
        if !self.active || amount <= 0 {
            return;
        }
        match index {
            0 | 1 => self.turret_hp[index] = (self.turret_hp[index] - amount).max(0),
            2 | 3 => self.cannon_hp[index - 2] = (self.cannon_hp[index - 2] - amount).max(0),
            _ => {}
        }
        if self.alive_weapons() == 0 {
            self.phase = MartianSaucerPhase::CoreDeathraySweep;
        }
    }

    /// Applies damage to the Martian Saucer Core (`395`); only vulnerable in Phase 2 (`CoreDeathraySweep`).
    /// Returns `true` if the Martian Saucer was defeated.
    pub fn damage_core(&mut self, amount: i32) -> bool {
        if !self.active || self.phase != MartianSaucerPhase::CoreDeathraySweep || amount <= 0 {
            return false;
        }
        self.core_hp = (self.core_hp - amount).max(0);
        if self.core_hp == 0 {
            self.active = false;
            return true;
        }
        false
    }

    /// Advances the Martian Saucer 2-phase AI by one tick.
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active {
            return out;
        }
        self.tick_counter += 1;
        if self.alive_weapons() == 0 {
            self.phase = MartianSaucerPhase::CoreDeathraySweep;
        }

        let dmg = match self.game_mode {
            2 => 200,
            1 => 140,
            _ => 80,
        };

        match self.phase {
            MartianSaucerPhase::TurretsActive => {
                let target = Vec2::new(player_pos.0.x, player_pos.0.y - 200.0);
                let desired = (target - self.position.0).normalize_or_zero() * 5.8;
                self.velocity = self.velocity.lerp(desired, 0.12);
                self.position.0 += self.velocity;

                if self.tick_counter.is_multiple_of(30) {
                    let dir = (player_pos.0 - self.position.0).normalize_or_zero();
                    for (idx, &hp) in self.turret_hp.iter().enumerate() {
                        if hp > 0 {
                            let ox = if idx == 0 { -45.0 } else { 45.0 };
                            out.spawned_projectiles.push(EventProjectileSpawn {
                                projectile_id: PROJ_SAUCER_LASER,
                                position: WorldPos(self.position.0 + Vec2::new(ox, 16.0)),
                                velocity: dir * 11.5,
                                damage: dmg,
                            });
                        }
                    }
                }
                if self.tick_counter.is_multiple_of(55) {
                    let dir = (player_pos.0 - self.position.0).normalize_or_zero();
                    for (idx, &hp) in self.cannon_hp.iter().enumerate() {
                        if hp > 0 {
                            let ox = if idx == 0 { -65.0 } else { 65.0 };
                            out.spawned_projectiles.push(EventProjectileSpawn {
                                projectile_id: PROJ_SAUCER_MISSILE,
                                position: WorldPos(self.position.0 + Vec2::new(ox, 22.0)),
                                velocity: dir * 8.5,
                                damage: dmg + 15,
                            });
                        }
                    }
                }
            }
            MartianSaucerPhase::CoreDeathraySweep => {
                // Phase 2: rapid horizontal Deathray sweeps back and forth above the player
                if self.tick_counter.is_multiple_of(90) {
                    self.sweep_dir = -self.sweep_dir;
                }
                let target_y = player_pos.0.y - 210.0;
                let dy = (target_y - self.position.0.y).clamp(-6.0, 6.0);
                self.velocity = Vec2::new(self.sweep_dir * 8.8, dy);
                self.position.0 += self.velocity;

                if self.tick_counter.is_multiple_of(10) {
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_SAUCER_DEATHRAY,
                        position: WorldPos(self.position.0 + Vec2::new(0.0, 32.0)),
                        velocity: Vec2::new(0.0, 14.0),
                        damage: dmg + 40,
                    });
                }
            }
        }
        out
    }
}

/// Generates authentic **Martian Saucer** (`395`) drops:
/// Cosmic Car Key (`2769`), Influx Waver (`2880`), Laser Machinegun (`2795`),
/// Electrosphere Launcher (`2796`), Xenopopper (`2797`), and Xeno Staff (`2749`).
pub fn generate_martian_saucer_drops(_game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4D41_5254_4941_4E00);
    const POOL: [ItemId; 6] = [
        ITEM_COSMIC_CAR_KEY,
        ITEM_INFLUX_WAVER,
        ITEM_LASER_MACHINEGUN,
        ITEM_ELECTROSPHERE_LAUNCHER,
        ITEM_XENOPOPPER,
        ITEM_XENO_STAFF,
    ];
    vec![
        Item::new(POOL[(roll as usize) % POOL.len()], 1),
        Item::new(ITEM_GOLD_COIN, 10),
    ]
}

/// State tracker for the post-Golem **Martian Madness** invasion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MartianMadness {
    pub active: bool,
    pub progress_points: u32,
    pub target_points: u32,
    pub probe: Option<MartianProbeState>,
    pub saucer: Option<MartianSaucerState>,
    pub defeated_once: bool,
}

impl Default for MartianMadness {
    fn default() -> Self {
        Self::new()
    }
}

impl MartianMadness {
    pub const fn new() -> Self {
        Self {
            active: false,
            progress_points: 0,
            target_points: 200,
            probe: None,
            saucer: None,
            defeated_once: false,
        }
    }

    pub const fn required_points(players: usize) -> u32 {
        let count = if players == 0 { 1 } else { players as u32 };
        160 + 40 * count
    }

    /// Spawns a Martian Probe (`399`) if Golem is defeated and Martian Madness is not active.
    pub fn spawn_probe(&mut self, position: WorldPos, downed_golem: bool) -> bool {
        if !downed_golem || self.active || self.probe.is_some() {
            return false;
        }
        self.probe = Some(MartianProbeState::spawn(position));
        true
    }

    /// Advances the active Martian Probe; starts Martian Madness if the probe escapes upward!
    pub fn tick_probe(&mut self, player_pos: WorldPos, downed_golem: bool, players: usize) -> bool {
        let escaped = self
            .probe
            .as_mut()
            .is_some_and(|p| p.tick(player_pos, downed_golem));
        if escaped {
            self.probe = None;
            return self.start(players);
        }
        if self
            .probe
            .as_ref()
            .is_some_and(|p| p.phase == MartianProbePhase::Destroyed)
        {
            self.probe = None;
        }
        false
    }

    /// Directly starts Martian Madness with player-scaled kill target.
    pub fn start(&mut self, players: usize) -> bool {
        if self.active {
            return false;
        }
        self.active = true;
        self.progress_points = 0;
        self.target_points = Self::required_points(players);
        self.saucer = None;
        true
    }

    pub fn progress_percent(&self) -> u8 {
        if !self.active || self.target_points == 0 {
            return 0;
        }
        ((self.progress_points.saturating_mul(100)) / self.target_points).min(100) as u8
    }

    /// Returns the authentic Martian Madness enemy pool.
    pub fn spawn_pool(&self) -> &'static [NpcId] {
        &[
            NPC_BRAIN_SCRAMBLER,
            NPC_RAY_GUNNER,
            NPC_MARTIAN_OFFICER,
            NPC_GRAY_GRUNT,
            NPC_MARTIAN_ENGINEER,
            NPC_TESLA_TURRET,
            NPC_MARTIAN_DRONE,
            NPC_GIGAZAPPER,
            NPC_SCUTLIX_GUNNER,
            NPC_SCUTLIX,
            NPC_MARTIAN_WALKER,
        ]
    }

    /// Records a Martian enemy kill and completes the invasion at `100%`.
    pub fn record_kill(&mut self, npc_id: NpcId) -> bool {
        if !self.active {
            return false;
        }
        let pts = match npc_id.0 {
            381 | 382 | 383 | 385 | 386 | 387 | 388 | 389 | 390 | 391 => 1,
            520 => 3,
            395 => 10,
            _ => return false,
        };
        self.progress_points = self.progress_points.saturating_add(pts);
        if self.progress_points >= self.target_points {
            self.active = false;
            self.saucer = None;
            self.defeated_once = true;
            return true;
        }
        false
    }

    pub fn try_spawn_saucer(&mut self, player_pos: WorldPos, game_mode: u8) -> bool {
        if !self.active || self.saucer.is_some() || self.progress_percent() < 30 {
            return false;
        }
        self.saucer = Some(MartianSaucerState::spawn(
            WorldPos(player_pos.0 + Vec2::new(0.0, -240.0)),
            game_mode,
        ));
        true
    }
}

// ============================================================================
// 6. Old One's Army (Dungeon Defenders 2 Crossover — Tiers 1, 2, 3)
// ============================================================================

/// Old One's Army progression tier (`Tier1`: 5 waves, `Tier2`/`Tier3`: 7 waves).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OldOnesArmyTier {
    /// Pre-Mechanical Bosses: 5 waves, Dark Mage (`564`) boss on Wave 5.
    Tier1,
    /// Post-Mechanical Bosses: 7 waves, Ogre (`576`) boss on Wave 7.
    Tier2,
    /// Post-Golem: 7 waves, Dark Mage T3 (`565`), Ogre T3 (`577`), and Betsy (`551`) on Wave 7.
    Tier3,
}

impl OldOnesArmyTier {
    /// Determines the active tier from world progression flags.
    pub const fn from_progression(downed_any_mech: bool, downed_golem: bool) -> Self {
        if downed_golem {
            Self::Tier3
        } else if downed_any_mech {
            Self::Tier2
        } else {
            Self::Tier1
        }
    }

    pub const fn total_waves(self) -> u8 {
        match self {
            Self::Tier1 => 5,
            Self::Tier2 | Self::Tier3 => 7,
        }
    }

    pub const fn crystal_max_hp(self) -> i32 {
        match self {
            Self::Tier1 => 1_000,
            Self::Tier2 => 2_000,
            Self::Tier3 => 3_000,
        }
    }

    /// Total Defender Medals (`3817`) awarded for clearing a given wave (`1..=total_waves`).
    pub const fn wave_clear_medals(self, cleared_wave: u8) -> i32 {
        match (self, cleared_wave) {
            (Self::Tier1, 3) => 1,
            (Self::Tier1, 4) => 1,
            (Self::Tier1, 5) => 3,
            (Self::Tier2, 4) => 2,
            (Self::Tier2, 5) => 3,
            (Self::Tier2, 6) => 5,
            (Self::Tier2, 7) => 15,
            (Self::Tier3, 4) => 5,
            (Self::Tier3, 5) => 10,
            (Self::Tier3, 6) => 25,
            (Self::Tier3, 7) => 60,
            _ => 0,
        }
    }

    /// Kills required to finish a given wave in this tier.
    pub const fn kills_for_wave(self, wave: u8) -> u32 {
        let base = match self {
            Self::Tier1 => 12,
            Self::Tier2 => 18,
            Self::Tier3 => 24,
        };
        base + (wave as u32) * 6
    }
}

/// Tavernkeep Etherian Mana sentry varieties placeable during Old One's Army.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dd2SentryKind {
    Flameburst,
    Ballista,
    LightningAura,
    ExplosiveTrap,
}

/// An active Tavernkeep sentry placed during Old One's Army.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlacedDd2Sentry {
    pub kind: Dd2SentryKind,
    pub tier: OldOnesArmyTier,
    pub position: WorldPos,
    pub cooldown_ticks: u32,
}

/// Simulation state for **Dark Mage** (`564` T1 / `565` T3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DarkMageState {
    pub active: bool,
    pub tier: OldOnesArmyTier,
    pub position: WorldPos,
    pub hp: i32,
    pub max_hp: i32,
    pub tick_counter: u32,
}

impl DarkMageState {
    pub fn spawn(position: WorldPos, tier: OldOnesArmyTier) -> Self {
        let hp = if tier == OldOnesArmyTier::Tier3 {
            4_000
        } else {
            800
        };
        Self {
            active: true,
            position,
            tier,
            hp,
            max_hp: hp,
            tick_counter: 0,
        }
    }

    pub const fn npc_id(&self) -> NpcId {
        if matches!(self.tier, OldOnesArmyTier::Tier3) {
            NPC_DARK_MAGE_T3
        } else {
            NPC_DARK_MAGE_T1
        }
    }

    /// Advances Dark Mage AI (Dark Energy Bolt `675`, Skeleton Summon `673`, Ally Heal `674`).
    pub fn tick(&mut self, target_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.tick_counter += 1;
        let dmg = if self.tier == OldOnesArmyTier::Tier3 {
            90
        } else {
            40
        };
        let dir = (target_pos.0 - self.position.0).normalize_or_zero();

        match self.tick_counter % 150 {
            40 => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_DD2_DARK_MAGE_BOLT,
                    position: self.position,
                    velocity: dir * 7.5,
                    damage: dmg,
                });
            }
            90 => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_DD2_DARK_MAGE_RAISE,
                    position: self.position,
                    velocity: Vec2::ZERO,
                    damage: 0,
                });
                let skel = if self.tier == OldOnesArmyTier::Tier3 {
                    NPC_DD2_SKELETON_T3
                } else {
                    NPC_DD2_SKELETON_T1
                };
                out.spawned_npcs.push(EventNpcSpawn {
                    npc_type: skel,
                    position: WorldPos(self.position.0 + Vec2::new(24.0, 0.0)),
                    velocity: Vec2::ZERO,
                });
            }
            140 => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_DD2_DARK_MAGE_HEAL,
                    position: self.position,
                    velocity: Vec2::ZERO,
                    damage: 0,
                });
            }
            _ => {}
        }
        out
    }
}

/// Simulation state for **Ogre** (`576` T2 / `577` T3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OgreState {
    pub active: bool,
    pub tier: OldOnesArmyTier,
    pub position: WorldPos,
    pub hp: i32,
    pub max_hp: i32,
    pub tick_counter: u32,
}

impl OgreState {
    pub fn spawn(position: WorldPos, tier: OldOnesArmyTier) -> Self {
        let hp = if tier == OldOnesArmyTier::Tier3 {
            13_000
        } else {
            5_000
        };
        Self {
            active: true,
            tier,
            position,
            hp,
            max_hp: hp,
            tick_counter: 0,
        }
    }

    pub const fn npc_id(&self) -> NpcId {
        if matches!(self.tier, OldOnesArmyTier::Tier3) {
            NPC_OGRE_T3
        } else {
            NPC_OGRE_T2
        }
    }

    /// Advances Ogre AI (Club Smash `683`, Ogre Spit `676`, Leap Stomp `670`).
    pub fn tick(&mut self, target_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.tick_counter += 1;
        let to_target = target_pos.0 - self.position.0;
        let dir_x = if to_target.x >= 0.0 { 1.0 } else { -1.0 };
        self.position.0.x += dir_x * 1.8;

        let dmg = if self.tier == OldOnesArmyTier::Tier3 {
            95
        } else {
            70
        };

        match self.tick_counter % 150 {
            45 => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_DD2_OGRE_SMASH,
                    position: WorldPos(self.position.0 + Vec2::new(dir_x * 48.0, 0.0)),
                    velocity: Vec2::new(dir_x * 3.0, 0.0),
                    damage: dmg + 15,
                });
            }
            95 => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_DD2_OGRE_SPIT,
                    position: WorldPos(self.position.0 + Vec2::new(0.0, -24.0)),
                    velocity: to_target.normalize_or_zero() * 7.0,
                    damage: dmg - 10,
                });
            }
            145 => {
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_DD2_OGRE_STOMP,
                    position: self.position,
                    velocity: Vec2::ZERO,
                    damage: dmg + 20,
                });
            }
            _ => {}
        }
        out
    }
}

/// Attack state for **Betsy** (`551`), Tier 3 Wave 7 boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BetsyPhase {
    HoverFireballs,
    FireBreathSweep,
    SwoopDash,
    SummonWyvern,
}

/// Simulation state for **Betsy** (`551`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetsyState {
    pub active: bool,
    pub position: WorldPos,
    pub velocity: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub game_mode: u8,
    pub phase: BetsyPhase,
    pub phase_ticks: u32,
}

impl BetsyState {
    pub fn spawn(position: WorldPos, game_mode: u8) -> Self {
        let hp = match game_mode {
            2 => 82_875,
            1 => 65_000,
            _ => 50_000,
        };
        Self {
            active: true,
            position,
            velocity: Vec2::ZERO,
            hp,
            max_hp: hp,
            game_mode,
            phase: BetsyPhase::HoverFireballs,
            phase_ticks: 0,
        }
    }

    /// Advances Betsy AI (Fireball volley `686`, Fire Breath sweep `687`, Swoop Dash, Etherian Wyvern summon `560`).
    pub fn tick(&mut self, player_pos: WorldPos) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active || self.hp <= 0 {
            self.active = false;
            return out;
        }
        self.phase_ticks += 1;
        if self.phase_ticks > 90 {
            self.phase_ticks = 1;
            self.phase = match self.phase {
                BetsyPhase::HoverFireballs => BetsyPhase::FireBreathSweep,
                BetsyPhase::FireBreathSweep => BetsyPhase::SwoopDash,
                BetsyPhase::SwoopDash => BetsyPhase::SummonWyvern,
                BetsyPhase::SummonWyvern => BetsyPhase::HoverFireballs,
            };
        }

        let to_player = player_pos.0 - self.position.0;
        let dmg = match self.game_mode {
            2 => 180,
            1 => 125,
            _ => 80,
        };

        match self.phase {
            BetsyPhase::HoverFireballs => {
                let desired = (to_player + Vec2::new(0.0, -170.0)).normalize_or_zero() * 6.0;
                self.velocity = self.velocity.lerp(desired, 0.14);
                self.position.0 += self.velocity;
                if self.phase_ticks.is_multiple_of(22) {
                    let dir = to_player.normalize_or_zero();
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_DD2_BETSY_FIREBALL,
                        position: self.position,
                        velocity: dir * 9.5,
                        damage: dmg,
                    });
                }
            }
            BetsyPhase::FireBreathSweep => {
                let dir_x = if to_player.x >= 0.0 { 1.0 } else { -1.0 };
                self.velocity = Vec2::new(dir_x * 6.5, 0.0);
                self.position.0 += self.velocity;
                if self.phase_ticks.is_multiple_of(10) {
                    out.spawned_projectiles.push(EventProjectileSpawn {
                        projectile_id: PROJ_DD2_BETSY_FLAME_BREATH,
                        position: WorldPos(self.position.0 + Vec2::new(dir_x * 40.0, 20.0)),
                        velocity: Vec2::new(dir_x * 6.0, 5.0),
                        damage: dmg,
                    });
                }
            }
            BetsyPhase::SwoopDash => {
                if self.phase_ticks == 1 || self.phase_ticks == 46 {
                    self.velocity = to_player.normalize_or_zero() * 14.0;
                }
                self.position.0 += self.velocity;
                self.velocity *= 0.97;
            }
            BetsyPhase::SummonWyvern => {
                self.velocity *= 0.9;
                self.position.0 += self.velocity;
                if self.phase_ticks == 30 {
                    out.spawned_npcs.push(EventNpcSpawn {
                        npc_type: NPC_DD2_WYVERN_T3,
                        position: WorldPos(self.position.0 + Vec2::new(0.0, 28.0)),
                        velocity: Vec2::new(0.0, 2.0),
                    });
                }
            }
        }
        out
    }
}

/// Generates authentic **Betsy** (`551`) drops:
/// Betsy's Wrath (`3870`), Sky Dragon's Fury (`3858`), Aerial Bane (`3859`),
/// Flying Dragon (`3827`), Betsy's Wings (`3883`), and Defender Medals (`3817`).
pub fn generate_betsy_drops(game_mode: u8, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed ^ 0x4245_5453_5935_3531);
    const WEAPONS: [ItemId; 4] = [
        ITEM_BETSYS_WRATH,
        ITEM_SKY_DRAGONS_FURY,
        ITEM_AERIAL_BANE,
        ITEM_FLYING_DRAGON,
    ];
    let mut drops = vec![
        Item::new(WEAPONS[(roll as usize) % WEAPONS.len()], 1),
        Item::new(ITEM_DEFENDER_MEDAL, if game_mode >= 1 { 40 } else { 30 }),
        Item::new(ITEM_GOLD_COIN, 10),
    ];
    // Betsy's Wings (3883): 25% Classic / 33% Expert+
    let wings_mod = if game_mode >= 1 { 3 } else { 4 };
    if (roll >> 8).is_multiple_of(wings_mod) {
        drops.push(Item::new(ITEM_BETSYS_WINGS, 1));
    }
    drops
}

/// State tracker for the **Old One's Army** (Dungeon Defenders 2) crossover event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OldOnesArmy {
    pub active: bool,
    pub tier: OldOnesArmyTier,
    pub wave: u8,
    pub wave_kills: u32,
    pub crystal_stand_pos: WorldPos,
    pub left_portal_pos: WorldPos,
    pub right_portal_pos: WorldPos,
    pub crystal_hp: i32,
    pub crystal_max_hp: i32,
    pub etherian_mana: u32,
    pub sentries: Vec<PlacedDd2Sentry>,
    pub dark_mage: Option<DarkMageState>,
    pub ogre: Option<OgreState>,
    pub betsy: Option<BetsyState>,
    pub total_medals_earned: i32,
    pub portal_toggle: bool,
    pub completed_tier1: bool,
    pub completed_tier2: bool,
    pub completed_tier3: bool,
}

impl Default for OldOnesArmy {
    fn default() -> Self {
        Self::new()
    }
}

impl OldOnesArmy {
    pub const ETHERIAN_MANA_SENTRY_COST: u32 = 10;
    pub const PORTAL_OFFSET_PX: f32 = 120.0 * 16.0;

    pub const fn new() -> Self {
        Self {
            active: false,
            tier: OldOnesArmyTier::Tier1,
            wave: 0,
            wave_kills: 0,
            crystal_stand_pos: WorldPos(Vec2::ZERO),
            left_portal_pos: WorldPos(Vec2::ZERO),
            right_portal_pos: WorldPos(Vec2::ZERO),
            crystal_hp: 1_000,
            crystal_max_hp: 1_000,
            etherian_mana: 0,
            sentries: Vec::new(),
            dark_mage: None,
            ogre: None,
            betsy: None,
            total_medals_earned: 0,
            portal_toggle: false,
            completed_tier1: false,
            completed_tier2: false,
            completed_tier3: false,
        }
    }

    /// Starts Old One's Army by placing an `Eternia Crystal` (`3828`) on an `Eternia Crystal Stand` (`3816`).
    pub fn start_at_stand(&mut self, stand_pos: WorldPos, tier: OldOnesArmyTier) -> bool {
        if self.active {
            return false;
        }
        self.active = true;
        self.tier = tier;
        self.wave = 1;
        self.wave_kills = 0;
        self.crystal_stand_pos = stand_pos;
        self.left_portal_pos = WorldPos(stand_pos.0 + Vec2::new(-Self::PORTAL_OFFSET_PX, -32.0));
        self.right_portal_pos = WorldPos(stand_pos.0 + Vec2::new(Self::PORTAL_OFFSET_PX, -32.0));
        self.crystal_max_hp = tier.crystal_max_hp();
        self.crystal_hp = self.crystal_max_hp;
        self.etherian_mana = 10; // Starting Etherian Mana for first sentry
        self.sentries.clear();
        self.dark_mage = None;
        self.ogre = None;
        self.betsy = None;
        self.total_medals_earned = 0;
        self.portal_toggle = false;
        true
    }

    /// Places a Tavernkeep defense sentry by spending `10` Etherian Mana.
    pub fn try_place_sentry(&mut self, kind: Dd2SentryKind, position: WorldPos) -> bool {
        if !self.active || self.etherian_mana < Self::ETHERIAN_MANA_SENTRY_COST {
            return false;
        }
        self.etherian_mana -= Self::ETHERIAN_MANA_SENTRY_COST;
        self.sentries.push(PlacedDd2Sentry {
            kind,
            tier: self.tier,
            position,
            cooldown_ticks: 0,
        });
        true
    }

    /// Picks the next alternating Mysterious Portal (left/right) and enemy ID for the current wave & tier.
    pub fn next_portal_spawn(&mut self) -> Option<EventNpcSpawn> {
        if !self.active {
            return None;
        }
        self.portal_toggle = !self.portal_toggle;
        let pos = if self.portal_toggle {
            self.left_portal_pos
        } else {
            self.right_portal_pos
        };
        let pool = self.wave_enemy_pool();
        let idx = (self.wave_kills as usize + usize::from(self.portal_toggle)) % pool.len();
        let vel_x = if self.portal_toggle { 2.5 } else { -2.5 };
        Some(EventNpcSpawn {
            npc_type: pool[idx],
            position: pos,
            velocity: Vec2::new(vel_x, 0.0),
        })
    }

    /// Returns the tier- and wave-appropriate DD2 enemy pool.
    pub fn wave_enemy_pool(&self) -> Vec<NpcId> {
        match self.tier {
            OldOnesArmyTier::Tier1 => {
                let mut v = vec![NPC_DD2_GOBLIN_T1, NPC_DD2_BOMBER_T1];
                if self.wave >= 2 {
                    v.push(NPC_DD2_JAVELIN_T1);
                }
                if self.wave >= 3 {
                    v.push(NPC_DD2_WYVERN_T1);
                }
                if self.wave >= 5 {
                    v.push(NPC_DARK_MAGE_T1);
                }
                v
            }
            OldOnesArmyTier::Tier2 => {
                let mut v = vec![
                    NPC_DD2_GOBLIN_T2,
                    NPC_DD2_BOMBER_T2,
                    NPC_DD2_JAVELIN_T2,
                    NPC_DD2_WYVERN_T2,
                ];
                if self.wave >= 4 {
                    v.push(NPC_DD2_KOBOLD_T2);
                    v.push(NPC_DD2_DRAKIN_T2);
                }
                if self.wave >= 5 {
                    v.push(NPC_DD2_WITHER_BEAST_T2);
                    v.push(NPC_DARK_MAGE_T1);
                }
                if self.wave >= 7 {
                    v.push(NPC_OGRE_T2);
                }
                v
            }
            OldOnesArmyTier::Tier3 => {
                let mut v = vec![
                    NPC_DD2_GOBLIN_T3,
                    NPC_DD2_BOMBER_T3,
                    NPC_DD2_JAVELIN_T3,
                    NPC_DD2_WYVERN_T3,
                    NPC_DD2_KOBOLD_T3,
                    NPC_DD2_DRAKIN_T3,
                    NPC_DD2_WITHER_BEAST_T3,
                    NPC_DD2_LIGHTNING_BUG_T3,
                ];
                if self.wave >= 4 {
                    v.push(NPC_DARK_MAGE_T3);
                }
                if self.wave >= 6 {
                    v.push(NPC_OGRE_T3);
                }
                if self.wave >= 7 {
                    v.push(NPC_BETSY);
                }
                v
            }
        }
    }

    /// Applies enemy damage to the Eternia Crystal. If HP reaches `0`, the invasion fails immediately.
    pub fn damage_crystal(&mut self, amount: i32) -> bool {
        if !self.active || amount <= 0 {
            return false;
        }
        self.crystal_hp = (self.crystal_hp - amount).max(0);
        if self.crystal_hp == 0 {
            self.active = false;
            self.sentries.clear();
            self.dark_mage = None;
            self.ogre = None;
            self.betsy = None;
            return true;
        }
        false
    }

    /// Records an Old One's Army enemy defeat, granting Etherian Mana, advancing waves, spawning bosses,
    /// and issuing Defender Medal (`3817`) rewards upon wave clears and final victory.
    pub fn record_kill(&mut self, npc_id: NpcId, game_mode: u8, seed: u64) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active {
            return out;
        }

        // Boss kill handling for Tier 3 Wave 7 Betsy
        if npc_id == NPC_BETSY && self.tier == OldOnesArmyTier::Tier3 && self.wave == 7 {
            self.betsy = None;
            let medals = self.tier.wave_clear_medals(7);
            self.total_medals_earned += medals;
            if medals > 0 {
                out.dropped_items
                    .push(Item::new(ITEM_DEFENDER_MEDAL, medals));
            }
            out.dropped_items
                .extend(generate_betsy_drops(game_mode, seed));
            self.completed_tier3 = true;
            self.active = false;
            self.sentries.clear();
            out.event_completed = true;
            out.status_messages
                .push("The Old One's Army has been defeated!".to_string());
            return out;
        }

        self.wave_kills += 1;
        if self.wave_kills.is_multiple_of(2) {
            self.etherian_mana = self.etherian_mana.saturating_add(5);
        }

        let target_kills = self.tier.kills_for_wave(self.wave);
        if self.wave_kills >= target_kills {
            let cleared = self.wave;
            let medals = self.tier.wave_clear_medals(cleared);
            if medals > 0 {
                self.total_medals_earned += medals;
                out.dropped_items
                    .push(Item::new(ITEM_DEFENDER_MEDAL, medals));
            }
            if cleared >= self.tier.total_waves() {
                match self.tier {
                    OldOnesArmyTier::Tier1 => self.completed_tier1 = true,
                    OldOnesArmyTier::Tier2 => self.completed_tier2 = true,
                    OldOnesArmyTier::Tier3 => self.completed_tier3 = true,
                }
                self.active = false;
                self.sentries.clear();
                out.event_completed = true;
                out.status_messages
                    .push("The Old One's Army has been defeated!".to_string());
            } else {
                self.wave += 1;
                self.wave_kills = 0;
                self.spawn_wave_bosses(game_mode);
            }
        }
        out
    }

    fn spawn_wave_bosses(&mut self, game_mode: u8) {
        match (self.tier, self.wave) {
            (OldOnesArmyTier::Tier1, 5) => {
                self.dark_mage = Some(DarkMageState::spawn(
                    self.right_portal_pos,
                    OldOnesArmyTier::Tier1,
                ));
            }
            (OldOnesArmyTier::Tier2, 5) => {
                self.dark_mage = Some(DarkMageState::spawn(
                    self.left_portal_pos,
                    OldOnesArmyTier::Tier2,
                ));
            }
            (OldOnesArmyTier::Tier2, 7) => {
                self.ogre = Some(OgreState::spawn(
                    self.right_portal_pos,
                    OldOnesArmyTier::Tier2,
                ));
            }
            (OldOnesArmyTier::Tier3, 4) => {
                self.dark_mage = Some(DarkMageState::spawn(
                    self.left_portal_pos,
                    OldOnesArmyTier::Tier3,
                ));
            }
            (OldOnesArmyTier::Tier3, 6) => {
                self.ogre = Some(OgreState::spawn(
                    self.right_portal_pos,
                    OldOnesArmyTier::Tier3,
                ));
            }
            (OldOnesArmyTier::Tier3, 7) => {
                self.betsy = Some(BetsyState::spawn(
                    WorldPos(self.crystal_stand_pos.0 + Vec2::new(0.0, -260.0)),
                    game_mode,
                ));
            }
            _ => {}
        }
    }
}

// ============================================================================
// 7. Torch God Event & Torch God's Favor (5043)
// ============================================================================

/// Minimum placed torches near an underground player required to awaken The Torch God.
pub const TORCH_GOD_TRIGGER_COUNT: usize = 101;
/// Horizontal tile scan half-radius around the player when counting nearby torches.
pub const TORCH_GOD_SCAN_RADIUS_X: i32 = 60;
/// Vertical tile scan half-radius around the player when counting nearby torches.
pub const TORCH_GOD_SCAN_RADIUS_Y: i32 = 45;
/// Ticks between consecutive torch launches during the Torch God event.
pub const TORCH_GOD_FIRE_INTERVAL_TICKS: u32 = 12;

/// State tracker for **The Torch God** underground survival event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TorchGodEvent {
    pub active: bool,
    pub queued_torches: Vec<TilePos>,
    pub extinguished_torches: Vec<TilePos>,
    pub shots_fired: usize,
    pub tick_counter: u32,
    pub cooldown_after_last_shot: u32,
    pub favor_unlocked: bool,
}

impl Default for TorchGodEvent {
    fn default() -> Self {
        Self::new()
    }
}

impl TorchGodEvent {
    pub const fn new() -> Self {
        Self {
            active: false,
            queued_torches: Vec::new(),
            extinguished_torches: Vec::new(),
            shots_fired: 0,
            tick_counter: 0,
            cooldown_after_last_shot: 0,
            favor_unlocked: false,
        }
    }

    /// Scans the world around `player_tile` for active placed Torches (`TileId 4`).
    pub fn find_nearby_torches(world: &WorldMap, player_tile: TilePos) -> Vec<TilePos> {
        let min_x = (player_tile.x - TORCH_GOD_SCAN_RADIUS_X).max(0);
        let max_x = (player_tile.x + TORCH_GOD_SCAN_RADIUS_X).min(world.width_tiles as i32 - 1);
        let min_y = (player_tile.y - TORCH_GOD_SCAN_RADIUS_Y).max(0);
        let max_y = (player_tile.y + TORCH_GOD_SCAN_RADIUS_Y).min(world.height_tiles as i32 - 1);

        let mut found = Vec::new();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let pos = TilePos::new(x, y);
                if world
                    .get_tile(pos)
                    .is_some_and(|t| t.is_active() && t.tile_id == TILE_TORCH)
                {
                    found.push(pos);
                }
            }
        }
        found
    }

    /// Checks underground (`player_tile.y >= surface_layer`) + `>= 101` nearby torches + no Favor active,
    /// and starts the Torch God event if eligible.
    pub fn try_trigger(
        &mut self,
        world: &WorldMap,
        player_tile: TilePos,
        surface_layer: i32,
        has_favor: bool,
    ) -> bool {
        if self.active || has_favor || self.favor_unlocked || player_tile.y < surface_layer {
            return false;
        }
        let torches = Self::find_nearby_torches(world, player_tile);
        if torches.len() < TORCH_GOD_TRIGGER_COUNT {
            return false;
        }
        self.active = true;
        self.queued_torches = torches.into_iter().take(TORCH_GOD_TRIGGER_COUNT).collect();
        self.extinguished_torches.clear();
        self.shots_fired = 0;
        self.tick_counter = 0;
        self.cooldown_after_last_shot = 0;
        true
    }

    /// Cancels the Torch God event if the player dies before surviving all 101 shots.
    pub fn on_player_death(&mut self) {
        self.active = false;
        self.queued_torches.clear();
        self.extinguished_torches.clear();
        self.shots_fired = 0;
        self.tick_counter = 0;
        self.cooldown_after_last_shot = 0;
    }

    /// Advances the Torch God event by one tick: extinguishes torches sequentially, fires aimed
    /// `Torch God` (`949`) projectiles at the player, and awards **Torch God's Favor** (`5043`)
    /// after surviving all 101 shots.
    pub fn tick(
        &mut self,
        world: &WorldMap,
        player_pos: WorldPos,
        game_mode: u8,
    ) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if !self.active {
            return out;
        }
        self.tick_counter += 1;

        if self.shots_fired < self.queued_torches.len() {
            if self
                .tick_counter
                .is_multiple_of(TORCH_GOD_FIRE_INTERVAL_TICKS)
            {
                let torch_tile = self.queued_torches[self.shots_fired];
                self.shots_fired += 1;
                self.extinguished_torches.push(torch_tile);

                // Extinguish the placed torch tile in the world (frame_x shifted into unlit columns)
                if let Some(mut tile) = world.get_tile(torch_tile) {
                    if tile.is_active() && tile.tile_id == TILE_TORCH {
                        tile.frame_x = 66;
                        world.set_tile(torch_tile, tile);
                    }
                }

                let origin = torch_tile.to_world_center();
                let dir = (player_pos.0 - origin.0).normalize_or_zero();
                let dmg = match game_mode {
                    2 => 120,
                    1 => 80,
                    _ => 40,
                };
                out.spawned_projectiles.push(EventProjectileSpawn {
                    projectile_id: PROJ_TORCH_GOD,
                    position: origin,
                    velocity: dir * 7.2,
                    damage: dmg,
                });
            }
        } else {
            self.cooldown_after_last_shot += 1;
            if self.cooldown_after_last_shot >= 60 {
                // Re-light extinguished torches upon survival & award Torch God's Favor (5043)!
                for &torch_tile in &self.extinguished_torches {
                    if let Some(mut tile) = world.get_tile(torch_tile) {
                        if tile.is_active() && tile.tile_id == TILE_TORCH {
                            tile.frame_x = 0;
                            world.set_tile(torch_tile, tile);
                        }
                    }
                }
                self.active = false;
                self.favor_unlocked = true;
                out.event_completed = true;
                out.dropped_items.push(Item::new(ITEM_TORCH_GODS_FAVOR, 1));
                out.status_messages
                    .push("The Torch God's Favor has been bestowed upon you!".to_string());
            }
        }
        out
    }

    /// Resolves the biome-swapped torch item ID when Torch God's Favor (`5043`) is active.
    pub const fn swap_torch_for_biome(favor_enabled: bool, biome: BiomeType) -> ItemId {
        if !favor_enabled {
            return ITEM_TORCH_NORMAL;
        }
        match biome {
            BiomeType::Snow => ITEM_TORCH_ICE,
            BiomeType::Desert => ITEM_TORCH_DESERT,
            BiomeType::Jungle => ITEM_TORCH_JUNGLE,
            BiomeType::Corruption => ITEM_TORCH_CORRUPT,
            BiomeType::Crimson => ITEM_TORCH_CRIMSON,
            BiomeType::Hallow => ITEM_TORCH_HALLOWED,
            BiomeType::Dungeon => ITEM_TORCH_BONE,
            BiomeType::Underworld => ITEM_TORCH_DEMON,
            BiomeType::Forest => ITEM_TORCH_NORMAL,
        }
    }
}

// ============================================================================
// Unified Invasion & Special Event Coordinator
// ============================================================================

/// Coordinates all 7 Terraria 1.4.5.0 Invasion, Moon, Crossover, and Special Events.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InvasionEventManager {
    pub pirate: PirateInvasion,
    pub solar_eclipse: SolarEclipse,
    pub pumpkin_moon: PumpkinMoon,
    pub frost_moon: FrostMoon,
    pub martian_madness: MartianMadness,
    pub old_ones_army: OldOnesArmy,
    pub torch_god: TorchGodEvent,
}

impl InvasionEventManager {
    pub const fn new() -> Self {
        Self {
            pirate: PirateInvasion::new(),
            solar_eclipse: SolarEclipse::new(),
            pumpkin_moon: PumpkinMoon::new(),
            frost_moon: FrostMoon::new(),
            martian_madness: MartianMadness::new(),
            old_ones_army: OldOnesArmy::new(),
            torch_god: TorchGodEvent::new(),
        }
    }

    /// Returns the primary currently active event (if any).
    pub const fn active_event(&self) -> ActiveInvasionKind {
        if self.pirate.active {
            ActiveInvasionKind::PirateInvasion
        } else if self.solar_eclipse.active {
            ActiveInvasionKind::SolarEclipse
        } else if self.pumpkin_moon.active {
            ActiveInvasionKind::PumpkinMoon
        } else if self.frost_moon.active {
            ActiveInvasionKind::FrostMoon
        } else if self.martian_madness.active {
            ActiveInvasionKind::MartianMadness
        } else if self.old_ones_army.active {
            ActiveInvasionKind::OldOnesArmy
        } else if self.torch_god.active {
            ActiveInvasionKind::TorchGod
        } else {
            ActiveInvasionKind::None
        }
    }

    /// Attempts to summon an event using its canonical Terraria summon item ID.
    pub fn try_use_summon_item(
        &mut self,
        item_id: ItemId,
        is_daytime: bool,
        players: usize,
        stand_pos: WorldPos,
        dd2_tier: OldOnesArmyTier,
    ) -> bool {
        match item_id {
            ITEM_PIRATE_MAP => self.pirate.start(players),
            ITEM_SOLAR_TABLET => self.solar_eclipse.trigger_with_tablet(is_daytime),
            ITEM_PUMPKIN_MOON_MEDALLION => self.pumpkin_moon.start(is_daytime),
            ITEM_NAUGHTY_PRESENT => self.frost_moon.start(is_daytime),
            ITEM_ETERNIA_CRYSTAL => self.old_ones_army.start_at_stand(stand_pos, dd2_tier),
            _ => false,
        }
    }

    /// Routes an enemy kill to whichever invasion/moon/DD2 event is active.
    pub fn on_enemy_killed(&mut self, npc_id: NpcId, game_mode: u8, seed: u64) -> EventTickOutput {
        let mut out = EventTickOutput::default();
        if self.pirate.active && self.pirate.record_kill(npc_id) {
            out.event_completed = true;
            out.status_messages
                .push("The pirates have been defeated!".to_string());
        }
        if self.pumpkin_moon.active {
            self.pumpkin_moon.record_kill(npc_id);
        }
        if self.frost_moon.active {
            self.frost_moon.record_kill(npc_id);
        }
        if self.martian_madness.active && self.martian_madness.record_kill(npc_id) {
            out.event_completed = true;
            out.status_messages
                .push("The Martians have been defeated!".to_string());
        }
        if self.old_ones_army.active {
            let dd2_out = self.old_ones_army.record_kill(npc_id, game_mode, seed);
            out.dropped_items.extend(dd2_out.dropped_items);
            out.status_messages.extend(dd2_out.status_messages);
            out.event_completed |= dd2_out.event_completed;
        }
        out
    }

    /// Ticks day/night transitions for time-bounded events (Solar Eclipse, Pumpkin Moon, Frost Moon).
    pub fn tick_time_of_day(&mut self, is_daytime: bool) {
        self.solar_eclipse.tick(is_daytime);
        self.pumpkin_moon.tick(is_daytime);
        self.frost_moon.tick(is_daytime);
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::prelude::Tile;

    #[test]
    fn test_pirate_invasion_progress_flying_dutchman_and_drops() {
        let mut mgr = InvasionEventManager::new();
        assert!(mgr.try_use_summon_item(
            ITEM_PIRATE_MAP,
            true,
            1,
            WorldPos::new(0.0, 0.0),
            OldOnesArmyTier::Tier1
        ));
        assert_eq!(mgr.active_event(), ActiveInvasionKind::PirateInvasion);
        assert_eq!(mgr.pirate.target_points, 180); // 120 + 60 * 1
        assert_eq!(PirateInvasion::required_points(3), 300); // 120 + 60 * 3

        let pool = mgr.pirate.spawn_pool();
        for expected in [
            NPC_PIRATE_DECKHAND,
            NPC_PIRATE_CORSAIR,
            NPC_PIRATE_DEADEYE,
            NPC_PIRATE_CROSSBOWER,
            NPC_PIRATE_CAPTAIN,
            NPC_PARROT,
        ] {
            assert!(pool.contains(&expected));
        }

        // Reach 50% (90 points -> 18 Pirate Captains) and spawn Flying Dutchman
        for _ in 0..18 {
            mgr.pirate.record_kill(NPC_PIRATE_CAPTAIN);
        }
        assert_eq!(mgr.pirate.progress_percent(), 50);
        let player = WorldPos::new(500.0, 500.0);
        assert!(mgr.pirate.try_spawn_dutchman(player, 2));

        let dutchman = mgr.pirate.dutchman.as_mut().unwrap();
        assert_eq!(dutchman.alive_cannons(), 4);
        assert_eq!(dutchman.phase, FlyingDutchmanPhase::HoverBroadside);

        // Tick Phase 1 broadsides & crew drops
        let mut fired_cannonball = false;
        let mut dropped_crew = false;
        for _ in 0..160 {
            let out = dutchman.tick(player);
            if out
                .spawned_projectiles
                .iter()
                .any(|p| p.projectile_id == PROJ_CANNONBALL_HOSTILE)
            {
                fired_cannonball = true;
            }
            if !out.spawned_npcs.is_empty() {
                dropped_crew = true;
            }
        }
        assert!(fired_cannonball && dropped_crew);

        // Destroy 2 cannons -> Phase 2 RapidBarrage
        assert!(!dutchman.damage_cannon(0, 6_000));
        assert!(!dutchman.damage_cannon(1, 6_000));
        assert_eq!(dutchman.phase, FlyingDutchmanPhase::RapidBarrage);
        assert!(!dutchman.damage_cannon(2, 6_000));
        assert!(dutchman.damage_cannon(3, 6_000)); // All 4 cannons destroyed -> defeated!
        assert!(!dutchman.active);

        // Verify full Master Mode Flying Dutchman loot table across seeds
        let mut saw_coin_gun = false;
        let mut saw_lucky = false;
        let mut saw_discount = false;
        let mut saw_cutlass = false;
        let mut saw_black_spot = false;
        for seed in 0..400 {
            for item in generate_flying_dutchman_drops(2, seed) {
                match item.id {
                    ITEM_COIN_GUN => saw_coin_gun = true,
                    ITEM_LUCKY_COIN => saw_lucky = true,
                    ITEM_DISCOUNT_CARD => saw_discount = true,
                    ITEM_CUTLASS => saw_cutlass = true,
                    ITEM_THE_BLACK_SPOT => saw_black_spot = true,
                    _ => {}
                }
            }
        }
        assert!(saw_coin_gun && saw_lucky && saw_discount && saw_cutlass && saw_black_spot);

        // Finish remaining invasion progress
        for _ in 0..9 {
            mgr.on_enemy_killed(NPC_FLYING_DUTCHMAN, 2, 1);
        }
        assert!(!mgr.pirate.active);
        assert!(mgr.pirate.defeated_once);
    }

    #[test]
    fn test_solar_eclipse_trigger_mothron_3dash_eggs_and_drops() {
        let mut eclipse = SolarEclipse::new();
        // Cannot trigger naturally before any Mechanical Boss
        assert!(!eclipse.roll_dawn_trigger(0, false));
        // 5% (1/20) chance post-mech
        assert!(!eclipse.roll_dawn_trigger(1, true));
        assert!(eclipse.roll_dawn_trigger(20, true));
        assert!(eclipse.active);
        // Ends at dusk
        assert!(eclipse.tick(false));
        assert!(!eclipse.active);

        // Solar Tablet requires daytime
        assert!(!eclipse.trigger_with_tablet(false));
        assert!(eclipse.trigger_with_tablet(true));
        eclipse.downed_all_mechs = true;
        eclipse.downed_plantera = true;
        let pool = eclipse.spawn_pool();
        for id in [
            NPC_FRANKENSTEIN,
            NPC_SWAMP_THING,
            NPC_VAMPIRE,
            NPC_REAPER,
            NPC_EYEZOR,
            NPC_NAILHEAD,
            NPC_DEADLY_SPHERE,
            NPC_PSYCHO,
            NPC_DR_MAN_FLY,
            NPC_BUTCHER,
            NPC_MOTHRON,
        ] {
            assert!(pool.contains(&id), "Missing Solar Eclipse enemy {id:?}");
        }

        // Mothron 3-dash + egg-lay + egg-hatch cycle
        let mut mothron = MothronState::spawn(WorldPos::new(200.0, 200.0), 1);
        let player = WorldPos::new(600.0, 400.0);
        let mut saw_dash = false;
        let mut eggs_laid = 0usize;
        let mut babies_hatched = 0usize;
        for _ in 0..450 {
            let out = mothron.tick(player);
            if matches!(mothron.phase, MothronPhase::ChargeDash { .. }) {
                saw_dash = true;
            }
            for s in out.spawned_npcs {
                if s.npc_type == NPC_MOTHRON_EGG {
                    eggs_laid += 1;
                } else if s.npc_type == NPC_MOTHRON_SPAWN {
                    babies_hatched += 1;
                }
            }
        }
        assert!(saw_dash, "Mothron must execute 3-dash phase");
        assert!(eggs_laid >= 3, "Mothron must lay Mothron Eggs (478)");
        assert!(
            babies_hatched >= 3,
            "Mothron Eggs must hatch into Baby Mothrons (479)"
        );

        let mut saw_bhs = false;
        let mut saw_yoyo = false;
        let mut saw_wings = false;
        for seed in 0..300 {
            for item in generate_mothron_drops(true, 1, seed) {
                if item.id == ITEM_BROKEN_HERO_SWORD {
                    saw_bhs = true;
                } else if item.id == ITEM_THE_EYE_OF_CTHULHU_YOYO {
                    saw_yoyo = true;
                } else if item.id == ITEM_MOTH_WINGS {
                    saw_wings = true;
                }
            }
        }
        assert!(saw_bhs && saw_yoyo && saw_wings);
    }

    #[test]
    fn test_pumpkin_moon_15_waves_mourning_wood_and_pumpking() {
        let mut pm = PumpkinMoon::new();
        assert!(!pm.start(true)); // Night only
        assert!(pm.start(false));
        assert_eq!(pm.wave, 1);
        assert_eq!(pm.current_wave_threshold(), 25);

        // Advance all the way to Wave 15 via authentic boss/enemy kills
        let total_needed: u32 = PUMPKIN_MOON_WAVE_THRESHOLDS[..14].iter().sum();
        let pumpking_kills = total_needed.div_ceil(150);
        for _ in 0..pumpking_kills {
            pm.record_kill(NPC_PUMPKING);
        }
        assert_eq!(pm.wave, 15);
        assert!(pm.reached_final_wave);
        assert!(pm.spawn_pool().contains(&NPC_MOURNING_WOOD));
        assert!(pm.spawn_pool().contains(&NPC_PUMPKING));

        // Mourning Wood emits both Flaming Wood and Greek Fire
        let mut mw = MourningWoodState::spawn(WorldPos::new(100.0, 400.0), 2);
        let player = WorldPos::new(400.0, 400.0);
        let mut saw_flaming_wood = false;
        let mut saw_greek_fire = false;
        for _ in 0..240 {
            let out = mw.tick(player);
            for p in out.spawned_projectiles {
                if p.projectile_id == PROJ_FLAMING_WOOD {
                    saw_flaming_wood = true;
                } else if matches!(
                    p.projectile_id,
                    PROJ_GREEK_FIRE_1 | PROJ_GREEK_FIRE_2 | PROJ_GREEK_FIRE_3
                ) {
                    saw_greek_fire = true;
                }
            }
        }
        assert!(saw_flaming_wood && saw_greek_fire);

        // Pumpking cycles through all 3 face states
        let mut pk = PumpkingState::spawn(WorldPos::new(300.0, 200.0), 1);
        let mut saw_scythe_face = false;
        let mut saw_greek_face = false;
        let mut saw_blade_face = false;
        let mut saw_scythe_proj = false;
        for _ in 0..380 {
            let out = pk.tick(player);
            match pk.face {
                PumpkingFace::FlamingScythes => saw_scythe_face = true,
                PumpkingFace::GreekFire => saw_greek_face = true,
                PumpkingFace::BladeSlash => saw_blade_face = true,
            }
            if out
                .spawned_projectiles
                .iter()
                .any(|p| p.projectile_id == PROJ_FLAMING_SCYTHE)
            {
                saw_scythe_proj = true;
            }
        }
        assert!(saw_scythe_face && saw_greek_face && saw_blade_face && saw_scythe_proj);

        // Drop tables
        let mut saw_spooky = false;
        let mut saw_scroll = false;
        let mut saw_hexxed = false;
        for seed in 0..200 {
            for item in generate_mourning_wood_drops(15, 2, seed) {
                match item.id {
                    ITEM_SPOOKY_WOOD => saw_spooky = true,
                    ITEM_NECROMANTIC_SCROLL => saw_scroll = true,
                    ITEM_HEXXED_BRANCH => saw_hexxed = true,
                    _ => {}
                }
            }
        }
        assert!(saw_spooky && saw_scroll && saw_hexxed);

        let mut saw_blade = false;
        let mut saw_raven = false;
        let mut saw_bat = false;
        let mut saw_harvest = false;
        for seed in 0..200 {
            for item in generate_pumpking_drops(15, 1, seed) {
                match item.id {
                    ITEM_THE_HORSEMANS_BLADE => saw_blade = true,
                    ITEM_RAVEN_STAFF => saw_raven = true,
                    ITEM_BAT_SCEPTER => saw_bat = true,
                    ITEM_DARK_HARVEST => saw_harvest = true,
                    _ => {}
                }
            }
        }
        assert!(saw_blade && saw_raven && saw_bat && saw_harvest);
        assert!(pm.tick(true)); // Ends at dawn
    }

    #[test]
    fn test_frost_moon_20_waves_everscream_santa_nk1_and_ice_queen() {
        let mut fm = FrostMoon::new();
        assert!(!fm.start(true));
        assert!(fm.start(false));
        assert_eq!(fm.wave, 1);

        let total_needed: u32 = FROST_MOON_WAVE_THRESHOLDS[..19].iter().sum();
        for _ in 0..total_needed.div_ceil(150) {
            fm.record_kill(NPC_ICE_QUEEN);
        }
        assert_eq!(fm.wave, 20);
        assert!(fm.reached_final_wave);

        let player = WorldPos::new(500.0, 500.0);

        // Everscream: Pine Needles + Ornaments
        let mut ever = EverscreamState::spawn(WorldPos::new(200.0, 500.0), 1);
        let (mut saw_pine, mut saw_ornament) = (false, false);
        for _ in 0..220 {
            for p in ever.tick(player).spawned_projectiles {
                if p.projectile_id == PROJ_PINE_NEEDLE_HOSTILE {
                    saw_pine = true;
                } else if p.projectile_id == PROJ_ORNAMENT_HOSTILE {
                    saw_ornament = true;
                }
            }
        }
        assert!(saw_pine && saw_ornament);

        // Santa-NK1: Chain Gun, Missiles, Spiky Balls, Presents
        let mut santa = SantaNk1State::spawn(WorldPos::new(250.0, 500.0), 1);
        let (mut saw_bullet, mut saw_missile, mut saw_spiky, mut saw_present) =
            (false, false, false, false);
        for _ in 0..250 {
            for p in santa.tick(player).spawned_projectiles {
                match p.projectile_id {
                    ProjectileId(14) => saw_bullet = true,
                    PROJ_ROCKET_I => saw_missile = true,
                    PROJ_SPIKY_BALL => saw_spiky = true,
                    PROJ_PRESENT => saw_present = true,
                    _ => {}
                }
            }
        }
        assert!(saw_bullet && saw_missile && saw_spiky && saw_present);

        // Ice Queen: Frost Wave + Frost Shards across hover/spin/shower
        let mut iq = IceQueenState::spawn(WorldPos::new(350.0, 300.0), 1);
        let (mut saw_wave, mut saw_shard) = (false, false);
        for _ in 0..250 {
            for p in iq.tick(player).spawned_projectiles {
                if p.projectile_id == PROJ_FROST_WAVE {
                    saw_wave = true;
                } else if p.projectile_id == PROJ_FROST_SHARD {
                    saw_shard = true;
                }
            }
        }
        assert!(saw_wave && saw_shard);

        // Drops
        let mut items = Vec::new();
        for seed in 0..100 {
            items.extend(generate_everscream_drops(20, 1, seed));
            items.extend(generate_santa_nk1_drops(20, 1, seed));
            items.extend(generate_ice_queen_drops(20, 1, seed));
        }
        for id in [
            ITEM_RAZORPINE,
            ITEM_FESTIVE_WINGS,
            ITEM_CHAIN_GUN,
            ITEM_ELF_MELTER,
            ITEM_BLIZZARD_STAFF,
            ITEM_NORTH_POLE,
            ITEM_SNOWMAN_CANNON,
        ] {
            assert!(
                items.iter().any(|i| i.id == id),
                "Missing Frost Moon drop {id:?}"
            );
        }
    }

    #[test]
    fn test_martian_madness_probe_escape_and_saucer_2phase() {
        let mut mm = MartianMadness::new();
        let player = WorldPos::new(1000.0, 400.0);
        // Probe requires Golem defeated
        assert!(!mm.spawn_probe(WorldPos::new(1100.0, 350.0), false));
        assert!(mm.spawn_probe(WorldPos::new(1100.0, 350.0), true));

        let mut triggered = false;
        for _ in 0..100 {
            if mm.tick_probe(player, true, 1) {
                triggered = true;
                break;
            }
        }
        assert!(triggered && mm.active);

        // Progress to 30% -> spawn Martian Saucer
        for _ in 0..60 {
            mm.record_kill(NPC_MARTIAN_OFFICER);
        }
        assert!(mm.try_spawn_saucer(player, 1));
        let saucer = mm.saucer.as_mut().unwrap();
        assert_eq!(saucer.phase, MartianSaucerPhase::TurretsActive);
        // Core is invulnerable while turrets live
        assert!(!saucer.damage_core(99_999));

        let mut saw_laser = false;
        let mut saw_missile = false;
        for _ in 0..70 {
            for p in saucer.tick(player).spawned_projectiles {
                if p.projectile_id == PROJ_SAUCER_LASER {
                    saw_laser = true;
                } else if p.projectile_id == PROJ_SAUCER_MISSILE {
                    saw_missile = true;
                }
            }
        }
        assert!(saw_laser && saw_missile);

        // Destroy all 4 turrets/cannons -> Phase 2 Deathray sweep
        for i in 0..4 {
            saucer.damage_weapon(i, 20_000);
        }
        assert_eq!(saucer.phase, MartianSaucerPhase::CoreDeathraySweep);
        let mut saw_deathray = false;
        for _ in 0..30 {
            if saucer
                .tick(player)
                .spawned_projectiles
                .iter()
                .any(|p| p.projectile_id == PROJ_SAUCER_DEATHRAY)
            {
                saw_deathray = true;
            }
        }
        assert!(saw_deathray);
        assert!(saucer.damage_core(20_000));

        // Verify all 6 Martian Saucer drops
        let mut drops = Vec::new();
        for seed in 0..150 {
            drops.extend(generate_martian_saucer_drops(1, seed));
        }
        for id in [
            ITEM_COSMIC_CAR_KEY,
            ITEM_INFLUX_WAVER,
            ITEM_LASER_MACHINEGUN,
            ITEM_ELECTROSPHERE_LAUNCHER,
            ITEM_XENOPOPPER,
            ITEM_XENO_STAFF,
        ] {
            assert!(
                drops.iter().any(|i| i.id == id),
                "Missing Saucer drop {id:?}"
            );
        }
    }

    #[test]
    fn test_old_ones_army_all_3_tiers_sentries_bosses_and_betsy() {
        let stand = WorldPos::new(2000.0, 800.0);

        // Tier 1: 5 waves, Dark Mage on Wave 5, Etherian Mana + Sentries + Crystal HP
        let mut ooa = OldOnesArmy::new();
        assert!(ooa.start_at_stand(stand, OldOnesArmyTier::Tier1));
        assert_eq!(ooa.tier.total_waves(), 5);
        assert_eq!(ooa.crystal_hp, 1_000);
        assert!(ooa.try_place_sentry(Dd2SentryKind::Flameburst, stand));
        assert_eq!(ooa.sentries.len(), 1);
        assert!(!ooa.try_place_sentry(Dd2SentryKind::Ballista, stand)); // Needs 10 mana

        // Verify alternating two-sided portals
        let s1 = ooa.next_portal_spawn().unwrap();
        let s2 = ooa.next_portal_spawn().unwrap();
        assert_ne!(s1.position.0.x, s2.position.0.x);

        // Clear all 5 Tier 1 waves
        while ooa.active {
            ooa.record_kill(NPC_DD2_GOBLIN_T1, 0, 42);
        }
        assert!(ooa.completed_tier1);
        assert_eq!(ooa.total_medals_earned, 5);

        // Tier 3: 7 waves, Dark Mage T3 -> Ogre T3 -> Betsy on Wave 7
        assert!(ooa.start_at_stand(stand, OldOnesArmyTier::Tier3));
        assert_eq!(ooa.tier.total_waves(), 7);
        while ooa.active && ooa.wave < 7 {
            ooa.record_kill(NPC_DD2_GOBLIN_T3, 1, 77);
        }
        assert_eq!(ooa.wave, 7);
        assert!(ooa.dark_mage.is_some());
        assert!(ooa.ogre.is_some());
        assert!(ooa.betsy.is_some());

        // Exercise Dark Mage, Ogre, and Betsy AIs
        let target = WorldPos::new(2200.0, 800.0);
        let mut dm_bolt = false;
        let mut dm_heal = false;
        let mut dm_skel = false;
        for _ in 0..160 {
            let out = ooa.dark_mage.as_mut().unwrap().tick(target);
            for p in out.spawned_projectiles {
                if p.projectile_id == PROJ_DD2_DARK_MAGE_BOLT {
                    dm_bolt = true;
                } else if p.projectile_id == PROJ_DD2_DARK_MAGE_HEAL {
                    dm_heal = true;
                }
            }
            if !out.spawned_npcs.is_empty() {
                dm_skel = true;
            }
        }
        assert!(dm_bolt && dm_heal && dm_skel);

        let mut ogre_stomp = false;
        let mut ogre_spit = false;
        let mut ogre_smash = false;
        for _ in 0..160 {
            let out = ooa.ogre.as_mut().unwrap().tick(target);
            for p in out.spawned_projectiles {
                match p.projectile_id {
                    PROJ_DD2_OGRE_STOMP => ogre_stomp = true,
                    PROJ_DD2_OGRE_SPIT => ogre_spit = true,
                    PROJ_DD2_OGRE_SMASH => ogre_smash = true,
                    _ => {}
                }
            }
        }
        assert!(ogre_stomp && ogre_spit && ogre_smash);

        let mut betsy_fireball = false;
        let mut betsy_breath = false;
        let mut betsy_wyvern = false;
        for _ in 0..380 {
            let out = ooa.betsy.as_mut().unwrap().tick(target);
            for p in out.spawned_projectiles {
                if p.projectile_id == PROJ_DD2_BETSY_FIREBALL {
                    betsy_fireball = true;
                } else if p.projectile_id == PROJ_DD2_BETSY_FLAME_BREATH {
                    betsy_breath = true;
                }
            }
            if out
                .spawned_npcs
                .iter()
                .any(|n| n.npc_type == NPC_DD2_WYVERN_T3)
            {
                betsy_wyvern = true;
            }
        }
        assert!(betsy_fireball && betsy_breath && betsy_wyvern);

        // Defeating Betsy completes Tier 3 and drops Betsy loot + Defender Medals
        let win = ooa.record_kill(NPC_BETSY, 1, 99);
        assert!(win.event_completed);
        assert!(ooa.completed_tier3);
        assert!(win
            .dropped_items
            .iter()
            .any(|i| i.id == ITEM_DEFENDER_MEDAL));

        let mut betsy_drops = Vec::new();
        for seed in 0..150 {
            betsy_drops.extend(generate_betsy_drops(1, seed));
        }
        for id in [
            ITEM_BETSYS_WRATH,
            ITEM_SKY_DRAGONS_FURY,
            ITEM_AERIAL_BANE,
            ITEM_FLYING_DRAGON,
            ITEM_BETSYS_WINGS,
        ] {
            assert!(
                betsy_drops.iter().any(|i| i.id == id),
                "Missing Betsy drop {id:?}"
            );
        }

        // Crystal destruction fails the event
        assert!(ooa.start_at_stand(stand, OldOnesArmyTier::Tier2));
        assert!(ooa.damage_crystal(2_000));
        assert!(!ooa.active);
    }

    #[test]
    fn test_torch_god_101_torches_extinguish_projectiles_and_favor_reward() {
        let world = WorldMap::new(160, 120);
        let surface_layer = 40;
        let player_tile = TilePos::new(80, 80);

        // Place 100 torches first -> must NOT trigger
        let mut torch_tile = Tile::EMPTY;
        torch_tile.set_active(true);
        torch_tile.tile_id = TILE_TORCH;
        for i in 0..100 {
            let x = 60 + (i % 20);
            let y = 70 + (i / 20);
            world.set_tile(TilePos::new(x, y), torch_tile);
        }

        let mut tg = TorchGodEvent::new();
        assert!(!tg.try_trigger(&world, player_tile, surface_layer, false));

        // Add 101st torch -> cannot trigger above surface, triggers underground!
        world.set_tile(TilePos::new(85, 75), torch_tile);
        assert!(!tg.try_trigger(&world, TilePos::new(80, 20), surface_layer, false));
        assert!(!tg.try_trigger(&world, player_tile, surface_layer, true)); // Already has favor
        assert!(tg.try_trigger(&world, player_tile, surface_layer, false));
        assert!(tg.active);
        assert_eq!(tg.queued_torches.len(), TORCH_GOD_TRIGGER_COUNT);

        // Survive all 101 sequential shots + settle ticks
        let player_pos = player_tile.to_world_center();
        let mut total_proj = 0usize;
        let mut reward = None;
        for _ in 0..1400 {
            let out = tg.tick(&world, player_pos, 1);
            total_proj += out
                .spawned_projectiles
                .iter()
                .filter(|p| p.projectile_id == PROJ_TORCH_GOD)
                .count();
            if out.event_completed {
                reward = out
                    .dropped_items
                    .into_iter()
                    .find(|i| i.id == ITEM_TORCH_GODS_FAVOR);
                break;
            }
        }
        assert_eq!(total_proj, 101);
        assert_eq!(reward.map(|i| i.id), Some(ITEM_TORCH_GODS_FAVOR));
        assert!(tg.favor_unlocked);
        assert!(!tg.active);

        // Verify permanent biome-torch auto-swap unlock
        assert_eq!(
            TorchGodEvent::swap_torch_for_biome(false, BiomeType::Snow),
            ITEM_TORCH_NORMAL
        );
        assert_eq!(
            TorchGodEvent::swap_torch_for_biome(true, BiomeType::Snow),
            ITEM_TORCH_ICE
        );
        assert_eq!(
            TorchGodEvent::swap_torch_for_biome(true, BiomeType::Jungle),
            ITEM_TORCH_JUNGLE
        );
        assert_eq!(
            TorchGodEvent::swap_torch_for_biome(true, BiomeType::Desert),
            ITEM_TORCH_DESERT
        );
    }
}
