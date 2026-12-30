//! Timed player buffs and debuffs covering Terraria 1.4.5.0 positive buffs,
//! environmental station buffs, mount buffs, and combat/biome debuffs.

use crate::buff_catalog::{lookup_catalog_buff, CatalogBuffRow};
use crate::player_state::PlayerState;
use serde::{Deserialize, Serialize};

/// Looks up full Terraria 1.4.5.0 metadata for any canonical `BuffID` (`1..=388`).
#[inline]
pub fn buff_catalog_info(id: u16) -> Option<&'static CatalogBuffRow> {
    lookup_catalog_buff(id)
}

/// Returns the canonical display name for any Terraria 1.4.5.0 `BuffID` (`1..=388`).
#[inline]
pub fn buff_display_name(id: u16) -> Option<&'static str> {
    lookup_catalog_buff(id).map(|row| row.name)
}

/// Returns `true` if `id` is flagged as a negative debuff in [`crate::buff_catalog::BUFF_CATALOG`].
#[inline]
pub fn is_catalog_debuff(id: u16) -> bool {
    lookup_catalog_buff(id).is_some_and(CatalogBuffRow::is_debuff)
}

/// Returns `true` if `id` is flagged as `no_save` in [`crate::buff_catalog::BUFF_CATALOG`].
#[inline]
pub fn is_catalog_buff_no_save(id: u16) -> bool {
    lookup_catalog_buff(id).is_some_and(CatalogBuffRow::no_save)
}

/// Returns `true` if `id` is flagged as `no_time_display` in [`crate::buff_catalog::BUFF_CATALOG`].
#[inline]
pub fn is_catalog_buff_no_time_display(id: u16) -> bool {
    lookup_catalog_buff(id).is_some_and(CatalogBuffRow::no_time_display)
}

/// Returns `true` if `id` can be applied in PvP according to [`crate::buff_catalog::BUFF_CATALOG`].
#[inline]
pub fn is_catalog_buff_pvp(id: u16) -> bool {
    lookup_catalog_buff(id).is_some_and(CatalogBuffRow::pvp)
}

/// Returns `true` if `id` represents a light pet buff in [`crate::buff_catalog::BUFF_CATALOG`].
#[inline]
pub fn is_catalog_light_pet_buff(id: u16) -> bool {
    lookup_catalog_buff(id).is_some_and(CatalogBuffRow::light_pet)
}

/// Returns `true` if `id` represents a vanity pet buff in [`crate::buff_catalog::BUFF_CATALOG`].
#[inline]
pub fn is_catalog_vanity_pet_buff(id: u16) -> bool {
    lookup_catalog_buff(id).is_some_and(CatalogBuffRow::vanity_pet)
}

/// High-level semantic category for every canonical Terraria 1.4.5.0 `BuffID` (`1..=388`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuffCategory {
    Buff,
    Debuff,
    Food,
    Flask,
    ArenaStation,
    Mount,
    Minion,
    Pet,
    LightPet,
}

/// Classifies any canonical Terraria 1.4.5.0 `BuffID` (`1..=388`) into its [`BuffCategory`].
pub fn classify_buff_category(buff_id: u16) -> BuffCategory {
    // 1. Food tiers
    if matches!(buff_id, 26 | 206 | 207) {
        return BuffCategory::Food;
    }
    // 2. All 8 Weapon Imbue Flasks
    if matches!(buff_id, 71 | 73..=79) {
        return BuffCategory::Flask;
    }
    // 3. Arena & Furniture Station Buffs
    if matches!(
        buff_id,
        29 | 86 | 87 | 89 | 93 | 146 | 147 | 150 | 157 | 158 | 159 | 192 | 215 | 348 | 350 | 366
    ) {
        return BuffCategory::ArenaStation;
    }
    // 4. Mounts & Minecarts (catalog lookup + minecart/legacy mount buff IDs)
    if crate::mount_catalog::lookup_catalog_mount_by_buff(buff_id).is_some()
        || matches!(
            buff_id,
            90 | 118
                | 128..=132
                | 138
                | 141..=143
                | 162
                | 166..=168
                | 184..=185
                | 193
                | 208..=212
                | 220..=256
                | 265
                | 269..=270
                | 272..=273
                | 275..=283
                | 305
                | 318
                | 338..=339
                | 342
                | 346..=347
                | 370
                | 374
                | 377..=381
                | 384
        )
    {
        return BuffCategory::Mount;
    }
    // 5. Summoned Minion Buffs
    if matches!(
        buff_id,
        49 | 64 | 83 | 125 | 126 | 133
            ..=135
                | 139
                | 140
                | 161
                | 182
                | 187
                | 188
                | 213
                | 214
                | 216
                | 263
                | 271
                | 322
                | 325
                | 335
                | 355
                | 385
                | 386
    ) {
        return BuffCategory::Minion;
    }
    // 6. Light Pets & Vanity Pets (from catalog flags + 1.4.5 Palworld pets)
    if let Some(row) = lookup_catalog_buff(buff_id) {
        if row.light_pet() {
            return BuffCategory::LightPet;
        }
        if row.vanity_pet() || matches!(buff_id, 387 | 388) {
            return BuffCategory::Pet;
        }
        // Positive passive/equipment buffs that vanilla marks non-cancelable
        if matches!(buff_id, 28 | 34 | 43 | 321) {
            return BuffCategory::Buff;
        }
        // Whip enemy tag debuffs and catalog-flagged negative debuffs
        if row.is_debuff()
            || matches!(
                buff_id,
                307 | 309 | 310 | 313 | 315 | 316 | 319 | 326 | 340 | 357..=364 | 367..=369 | 375
            )
        {
            return BuffCategory::Debuff;
        }
    }
    BuffCategory::Buff
}

/// Legacy 21-variant debuff enum preserved for 100% backward compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Debuff {
    Poisoned,
    Darkness,
    Cursed,
    Bleeding,
    Confused,
    Slow,
    Weak,
    Silenced,
    BrokenArmor,
    PotionSickness,
    Burning,
    OnFire,
    ShadowCandle,
    Slimed,
    Chilled,
    Frozen,
    Honey,
    ManaSickness,
    SlimeMount,
    BeeMount,
    Horrified,
}

impl Debuff {
    pub fn icon_id(self) -> u16 {
        match self {
            Self::ShadowCandle => 350,
            Self::Burning => 67,
            Self::OnFire => 24,
            Self::Poisoned => 20,
            Self::PotionSickness => 21,
            Self::Darkness => 22,
            Self::Cursed => 23,
            Self::Bleeding => 30,
            Self::Confused => 31,
            Self::Slow => 32,
            Self::Weak => 33,
            Self::Silenced => 35,
            Self::BrokenArmor => 36,
            Self::Horrified => 37,
            Self::Chilled => 46,
            Self::Frozen => 47,
            Self::Honey => 48,
            Self::ManaSickness => 94,
            Self::SlimeMount => 118,
            Self::BeeMount => 130,
            Self::Slimed => 137,
        }
    }

    pub fn from_icon_id(id: u16) -> Option<Self> {
        match id {
            20 => Some(Self::Poisoned),
            21 => Some(Self::PotionSickness),
            22 => Some(Self::Darkness),
            23 => Some(Self::Cursed),
            24 => Some(Self::OnFire),
            30 => Some(Self::Bleeding),
            31 => Some(Self::Confused),
            32 => Some(Self::Slow),
            33 => Some(Self::Weak),
            35 => Some(Self::Silenced),
            36 => Some(Self::BrokenArmor),
            37 => Some(Self::Horrified),
            46 => Some(Self::Chilled),
            47 => Some(Self::Frozen),
            48 => Some(Self::Honey),
            67 => Some(Self::Burning),
            94 => Some(Self::ManaSickness),
            118 => Some(Self::SlimeMount),
            130 => Some(Self::BeeMount),
            137 => Some(Self::Slimed),
            350 => Some(Self::ShadowCandle),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::ShadowCandle => "Shadow Candle",
            Self::Burning => "Burning",
            Self::OnFire => "On Fire!",
            Self::Poisoned => "Poisoned",
            Self::PotionSickness => "Potion Sickness",
            Self::Darkness => "Darkness",
            Self::Cursed => "Cursed",
            Self::Bleeding => "Bleeding",
            Self::Confused => "Confused",
            Self::Slow => "Slow",
            Self::Weak => "Weak",
            Self::Silenced => "Silenced",
            Self::BrokenArmor => "Broken Armor",
            Self::Horrified => "Horrified",
            Self::Chilled => "Chilled",
            Self::Frozen => "Frozen",
            Self::Honey => "Honey",
            Self::ManaSickness => "Mana Sickness",
            Self::SlimeMount => "Slime Mount",
            Self::BeeMount => "Bee Mount",
            Self::Slimed => "Slimed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveDebuff {
    pub kind: Debuff,
    pub ticks: u32,
}

/// Comprehensive Terraria 1.4.5.0 positive buffs, station/arena buffs, mount buffs,
/// and Hardmode/Endgame debuffs with exact vanilla `BuffID`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuffKind {
    // --- Positive Potion & Food Buffs ---
    ObsidianSkin,
    Regeneration,
    Swiftness,
    Gills,
    Ironskin,
    ManaRegeneration,
    MagicPower,
    Featherfall,
    Spelunker,
    Invisibility,
    Shine,
    NightOwl,
    Battle,
    Thorns,
    WaterWalking,
    Archery,
    Hunter,
    Gravitation,
    Tipsy,
    WellFed,
    Clairvoyance,
    Panic,
    WaterCandle,
    Campfire,
    HeartLantern,
    AmmoBox,
    Mining,
    Heartreach,
    Calm,
    Builder,
    Titan,
    Flipper,
    Summoning,
    Dangersense,
    AmmoReservation,
    Lifeforce,
    Endurance,
    Rage,
    Inferno,
    Wrath,
    Warmth,
    MinecartMount,
    UfoMount,
    Sunflower,
    Banner,
    Bewitched,
    PeaceCandle,
    StarInABottle,
    Sharpened,
    UnicornMount,
    DryadsBlessing,
    CuteFishronMount,
    SugarRush,
    PlentySatisfied,
    ExquisitelyStuffed,
    BastStatue,
    Luck,
    WitchBroomMount,
    // --- Additional Terraria 1.4.5.0 Debuffs ---
    CursedInferno,
    Frostburn,
    Suffocation,
    Ichor,
    Venom,
    ChaosState,
    Wet,
    Electrified,
    FeralBite,
    Shadowflame,
    Stoned,
    MightyWind,
    CreativeShock,
    Oiled,
    Shimmering,
}

impl BuffKind {
    /// All defined [`BuffKind`] variants (73 variants; combined with 21 [`Debuff`] variants = 94 total).
    pub const ALL: &'static [BuffKind] = &[
        Self::ObsidianSkin,
        Self::Regeneration,
        Self::Swiftness,
        Self::Gills,
        Self::Ironskin,
        Self::ManaRegeneration,
        Self::MagicPower,
        Self::Featherfall,
        Self::Spelunker,
        Self::Invisibility,
        Self::Shine,
        Self::NightOwl,
        Self::Battle,
        Self::Thorns,
        Self::WaterWalking,
        Self::Archery,
        Self::Hunter,
        Self::Gravitation,
        Self::Tipsy,
        Self::WellFed,
        Self::Clairvoyance,
        Self::Panic,
        Self::WaterCandle,
        Self::Campfire,
        Self::HeartLantern,
        Self::AmmoBox,
        Self::Mining,
        Self::Heartreach,
        Self::Calm,
        Self::Builder,
        Self::Titan,
        Self::Flipper,
        Self::Summoning,
        Self::Dangersense,
        Self::AmmoReservation,
        Self::Lifeforce,
        Self::Endurance,
        Self::Rage,
        Self::Inferno,
        Self::Wrath,
        Self::Warmth,
        Self::MinecartMount,
        Self::UfoMount,
        Self::Sunflower,
        Self::Banner,
        Self::Bewitched,
        Self::PeaceCandle,
        Self::StarInABottle,
        Self::Sharpened,
        Self::UnicornMount,
        Self::DryadsBlessing,
        Self::CuteFishronMount,
        Self::SugarRush,
        Self::PlentySatisfied,
        Self::ExquisitelyStuffed,
        Self::BastStatue,
        Self::Luck,
        Self::WitchBroomMount,
        Self::CursedInferno,
        Self::Frostburn,
        Self::Suffocation,
        Self::Ichor,
        Self::Venom,
        Self::ChaosState,
        Self::Wet,
        Self::Electrified,
        Self::FeralBite,
        Self::Shadowflame,
        Self::Stoned,
        Self::MightyWind,
        Self::CreativeShock,
        Self::Oiled,
        Self::Shimmering,
    ];

    /// Exact Terraria 1.4.5.0 `BuffID`.
    pub const fn buff_id(self) -> u16 {
        match self {
            Self::ObsidianSkin => 1,
            Self::Regeneration => 2,
            Self::Swiftness => 3,
            Self::Gills => 4,
            Self::Ironskin => 5,
            Self::ManaRegeneration => 6,
            Self::MagicPower => 7,
            Self::Featherfall => 8,
            Self::Spelunker => 9,
            Self::Invisibility => 10,
            Self::Shine => 11,
            Self::NightOwl => 12,
            Self::Battle => 13,
            Self::Thorns => 14,
            Self::WaterWalking => 15,
            Self::Archery => 16,
            Self::Hunter => 17,
            Self::Gravitation => 18,
            Self::Tipsy => 25,
            Self::WellFed => 26,
            Self::Clairvoyance => 29,
            Self::CursedInferno => 39,
            Self::Frostburn => 44,
            Self::Panic => 63,
            Self::Suffocation => 68,
            Self::Ichor => 69,
            Self::Venom => 70,
            Self::WaterCandle => 86,
            Self::Campfire => 87,
            Self::ChaosState => 88,
            Self::HeartLantern => 89,
            Self::AmmoBox => 93,
            Self::Wet => 103,
            Self::Mining => 104,
            Self::Heartreach => 105,
            Self::Calm => 106,
            Self::Builder => 107,
            Self::Titan => 108,
            Self::Flipper => 109,
            Self::Summoning => 110,
            Self::Dangersense => 111,
            Self::AmmoReservation => 112,
            Self::Lifeforce => 113,
            Self::Endurance => 114,
            Self::Rage => 115,
            Self::Inferno => 116,
            Self::Wrath => 117,
            Self::Warmth => 124,
            Self::MinecartMount => 126,
            Self::UfoMount => 141,
            Self::Electrified => 144,
            Self::Sunflower => 146,
            Self::Banner => 147,
            Self::FeralBite => 148,
            Self::Bewitched => 150,
            Self::Shadowflame => 153,
            Self::Stoned => 156,
            Self::PeaceCandle => 157,
            Self::StarInABottle => 158,
            Self::Sharpened => 159,
            Self::UnicornMount => 162,
            Self::DryadsBlessing => 165,
            Self::CuteFishronMount => 168,
            Self::SugarRush => 192,
            Self::MightyWind => 194,
            Self::CreativeShock => 199,
            Self::Oiled => 204,
            Self::PlentySatisfied => 206,
            Self::ExquisitelyStuffed => 207,
            Self::BastStatue => 215,
            Self::Luck => 257,
            Self::WitchBroomMount => 265,
            Self::Shimmering => 353,
        }
    }

    /// Resolves a Terraria 1.4.5.0 `BuffID` back to its [`BuffKind`].
    pub const fn from_buff_id(id: u16) -> Option<Self> {
        match id {
            1 => Some(Self::ObsidianSkin),
            2 => Some(Self::Regeneration),
            3 => Some(Self::Swiftness),
            4 => Some(Self::Gills),
            5 => Some(Self::Ironskin),
            6 => Some(Self::ManaRegeneration),
            7 => Some(Self::MagicPower),
            8 => Some(Self::Featherfall),
            9 => Some(Self::Spelunker),
            10 => Some(Self::Invisibility),
            11 => Some(Self::Shine),
            12 => Some(Self::NightOwl),
            13 => Some(Self::Battle),
            14 => Some(Self::Thorns),
            15 => Some(Self::WaterWalking),
            16 => Some(Self::Archery),
            17 => Some(Self::Hunter),
            18 => Some(Self::Gravitation),
            25 => Some(Self::Tipsy),
            26 => Some(Self::WellFed),
            29 => Some(Self::Clairvoyance),
            39 => Some(Self::CursedInferno),
            44 => Some(Self::Frostburn),
            63 => Some(Self::Panic),
            68 => Some(Self::Suffocation),
            69 => Some(Self::Ichor),
            70 => Some(Self::Venom),
            86 => Some(Self::WaterCandle),
            87 => Some(Self::Campfire),
            88 => Some(Self::ChaosState),
            89 => Some(Self::HeartLantern),
            93 => Some(Self::AmmoBox),
            103 => Some(Self::Wet),
            104 => Some(Self::Mining),
            105 => Some(Self::Heartreach),
            106 => Some(Self::Calm),
            107 => Some(Self::Builder),
            108 => Some(Self::Titan),
            109 => Some(Self::Flipper),
            110 => Some(Self::Summoning),
            111 => Some(Self::Dangersense),
            112 => Some(Self::AmmoReservation),
            113 => Some(Self::Lifeforce),
            114 => Some(Self::Endurance),
            115 => Some(Self::Rage),
            116 => Some(Self::Inferno),
            117 => Some(Self::Wrath),
            124 => Some(Self::Warmth),
            126 => Some(Self::MinecartMount),
            141 => Some(Self::UfoMount),
            144 => Some(Self::Electrified),
            146 => Some(Self::Sunflower),
            147 => Some(Self::Banner),
            148 => Some(Self::FeralBite),
            150 => Some(Self::Bewitched),
            153 => Some(Self::Shadowflame),
            156 => Some(Self::Stoned),
            157 => Some(Self::PeaceCandle),
            158 => Some(Self::StarInABottle),
            159 => Some(Self::Sharpened),
            162 => Some(Self::UnicornMount),
            165 => Some(Self::DryadsBlessing),
            168 => Some(Self::CuteFishronMount),
            192 => Some(Self::SugarRush),
            194 => Some(Self::MightyWind),
            199 => Some(Self::CreativeShock),
            204 => Some(Self::Oiled),
            206 => Some(Self::PlentySatisfied),
            207 => Some(Self::ExquisitelyStuffed),
            215 => Some(Self::BastStatue),
            257 => Some(Self::Luck),
            265 => Some(Self::WitchBroomMount),
            353 => Some(Self::Shimmering),
            _ => None,
        }
    }

    /// Display name matching vanilla Terraria 1.4.5.0.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ObsidianSkin => "Obsidian Skin",
            Self::Regeneration => "Regeneration",
            Self::Swiftness => "Swiftness",
            Self::Gills => "Gills",
            Self::Ironskin => "Ironskin",
            Self::ManaRegeneration => "Mana Regeneration",
            Self::MagicPower => "Magic Power",
            Self::Featherfall => "Featherfall",
            Self::Spelunker => "Spelunker",
            Self::Invisibility => "Invisibility",
            Self::Shine => "Shine",
            Self::NightOwl => "Night Owl",
            Self::Battle => "Battle",
            Self::Thorns => "Thorns",
            Self::WaterWalking => "Water Walking",
            Self::Archery => "Archery",
            Self::Hunter => "Hunter",
            Self::Gravitation => "Gravitation",
            Self::Tipsy => "Tipsy",
            Self::WellFed => "Well Fed",
            Self::Clairvoyance => "Clairvoyance",
            Self::Panic => "Panic!",
            Self::WaterCandle => "Water Candle",
            Self::Campfire => "Cozy Fire",
            Self::HeartLantern => "Heart Lamp",
            Self::AmmoBox => "Ammo Box",
            Self::Mining => "Mining",
            Self::Heartreach => "Heartreach",
            Self::Calm => "Calm",
            Self::Builder => "Builder",
            Self::Titan => "Titan",
            Self::Flipper => "Flipper",
            Self::Summoning => "Summoning",
            Self::Dangersense => "Dangersense",
            Self::AmmoReservation => "Ammo Reservation",
            Self::Lifeforce => "Lifeforce",
            Self::Endurance => "Endurance",
            Self::Rage => "Rage",
            Self::Inferno => "Inferno",
            Self::Wrath => "Wrath",
            Self::Warmth => "Warmth",
            Self::MinecartMount => "Minecart",
            Self::UfoMount => "UFO Mount",
            Self::Sunflower => "Happy!",
            Self::Banner => "Banner",
            Self::Bewitched => "Bewitched",
            Self::PeaceCandle => "Peace Candle",
            Self::StarInABottle => "Star in a Bottle",
            Self::Sharpened => "Sharpened",
            Self::UnicornMount => "Unicorn Mount",
            Self::DryadsBlessing => "Dryad's Blessing",
            Self::CuteFishronMount => "Cute Fishron Mount",
            Self::SugarRush => "Sugar Rush",
            Self::PlentySatisfied => "Plenty Satisfied",
            Self::ExquisitelyStuffed => "Exquisitely Stuffed",
            Self::BastStatue => "Bast Defense",
            Self::Luck => "Lucky",
            Self::WitchBroomMount => "Witch's Broom",
            Self::CursedInferno => "Cursed Inferno",
            Self::Frostburn => "Frostburn",
            Self::Suffocation => "Suffocation",
            Self::Ichor => "Ichor",
            Self::Venom => "Acid Venom",
            Self::ChaosState => "Chaos State",
            Self::Wet => "Wet",
            Self::Electrified => "Electrified",
            Self::FeralBite => "Feral Bite",
            Self::Shadowflame => "Shadowflame",
            Self::Stoned => "Stoned",
            Self::MightyWind => "Mighty Wind",
            Self::CreativeShock => "Creative Shock",
            Self::Oiled => "Oiled",
            Self::Shimmering => "Shimmering",
        }
    }

    /// Returns `true` if this entry is a negative debuff.
    pub const fn is_debuff(self) -> bool {
        matches!(
            self,
            Self::CursedInferno
                | Self::Frostburn
                | Self::Suffocation
                | Self::Ichor
                | Self::Venom
                | Self::ChaosState
                | Self::Wet
                | Self::Electrified
                | Self::FeralBite
                | Self::Shadowflame
                | Self::Stoned
                | Self::MightyWind
                | Self::CreativeShock
                | Self::Oiled
                | Self::Shimmering
        )
    }

    /// Returns `true` if this debuff deals damage over time and halts life regeneration.
    pub const fn is_damaging_debuff(self) -> bool {
        matches!(
            self,
            Self::CursedInferno
                | Self::Frostburn
                | Self::Suffocation
                | Self::Venom
                | Self::Electrified
                | Self::Shadowflame
        )
    }
}

/// Active timed buff entry stored on [`PlayerState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveBuff {
    pub kind: BuffKind,
    pub ticks: u32,
}

/// Aggregated stat modifiers derived from all currently active [`BuffKind`] entries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuffStatModifiers {
    /// Flat defense bonus (+8 Ironskin, +5 Bast Statue, +8 Dryad's Blessing, -4 Tipsy, +2/+3/+4 food).
    pub defense_bonus: i32,
    /// Universal damage multiplier (1.0 base; +0.10 Wrath, +0.20 Feral Bite).
    pub damage_mult: f32,
    /// Magic damage multiplier (1.0 base; +0.20 Magic Power, +0.05 Clairvoyance).
    pub magic_damage_mult: f32,
    /// Ranged arrow damage & velocity multiplier (1.0 base; +0.20 Archery).
    pub ranged_arrow_mult: f32,
    /// Flat critical strike chance bonus percentage (+10.0 Rage).
    pub crit_bonus: f32,
    /// Fractional damage reduction (0.10 Endurance).
    pub damage_reduction: f32,
    /// Movement speed multiplier (1.0 base; +0.25 Swiftness, +0.10 Sunflower, +0.20 Sugar Rush).
    pub move_speed_mult: f32,
    /// Maximum HP multiplier (1.0 base; 1.20 Lifeforce).
    pub max_hp_mult: f32,
    /// Bonus minion slots (+1 Summoning, +1 Bewitched).
    pub extra_minions: i32,
    /// Mining tool use-time multiplier (lower is faster: 0.75 Mining, 0.80 Sugar Rush).
    pub mining_speed_mult: f32,
    /// Life regeneration bonus in Terraria half-HP/s units (+4 Regeneration = +2 HP/s, +1 Campfire, +2 Heart Lantern).
    pub regen_bonus: i32,
    /// Defense penalty from Ichor debuff (-15 when active, 0 otherwise).
    pub ichor_defense_penalty: i32,
    pub featherfall: bool,
    pub obsidian_skin: bool,
    pub gills: bool,
    pub water_walking: bool,
    pub mana_regen: bool,
    pub flipper: bool,
    pub thorns: bool,
    pub ammo_reservation: bool,
    pub warmth: bool,
    pub inferno: bool,
    pub builder: bool,
    pub star_in_a_bottle: bool,
    pub luck_bonus: f32,
    /// Bonus sentry slots (+1 War Table / Strategist).
    pub extra_sentries: i32,
    /// Flat armor penetration bonus (+12 Sharpened).
    pub armor_penetration_bonus: i32,
    /// Melee swing speed multiplier (1.0 base; +0.10 Tipsy, +0.10..+0.30 Beetle Might).
    pub melee_speed_mult: f32,
    /// Active Flask weapon imbue `BuffID` (`71`, `73..=79`), if any.
    pub flask_imbue_id: Option<u16>,
    /// Damage-over-time rate in HP/second contributed by active damaging debuffs.
    pub dot_dps: f32,
    /// True when an active debuff halts natural life regeneration (e.g. Bleeding, Poisoned, On Fire!).
    pub halts_life_regen: bool,
    /// True when movement is locked by crowd control (Frozen, Webbed, Stoned).
    pub immobilizes: bool,
    /// True when item usage is blocked (Cursed, Frozen, Webbed, Stoned).
    pub blocks_items: bool,
    /// True when magic casting is blocked (Silenced).
    pub blocks_magic: bool,
    /// True when horizontal movement input is reversed (Confused).
    pub reverses_controls: bool,
    /// True when total defense is halved (Broken Armor, Withered Armor).
    pub halves_defense: bool,
    /// True when player vision radius is reduced (Darkness, Blackout, Obstructed).
    pub vision_reduced: bool,
    /// True when healing potions are on cooldown (Potion Sickness).
    pub blocks_healing_potions: bool,
    /// True when lifesteal effects are suppressed (Moon Bite / Moon Leech).
    pub blocks_lifesteal: bool,
    /// True when block placement/mining is suppressed (Creative Shock).
    pub blocks_building: bool,
    /// True when Rod of Discord teleports inflict self-damage (Chaos State).
    pub chaos_state: bool,
    /// True when fire-based DoTs deal bonus damage (Oiled).
    pub oiled: bool,
    /// True when magic damage is penalized by recent mana potion consumption (Mana Sickness).
    pub mana_sickness: bool,
    /// Fishing power bonus (+15 Fishing Potion).
    pub fishing_power_bonus: i32,
}

impl Default for BuffStatModifiers {
    fn default() -> Self {
        Self {
            defense_bonus: 0,
            damage_mult: 1.0,
            magic_damage_mult: 1.0,
            ranged_arrow_mult: 1.0,
            crit_bonus: 0.0,
            damage_reduction: 0.0,
            move_speed_mult: 1.0,
            max_hp_mult: 1.0,
            extra_minions: 0,
            mining_speed_mult: 1.0,
            regen_bonus: 0,
            ichor_defense_penalty: 0,
            featherfall: false,
            obsidian_skin: false,
            gills: false,
            water_walking: false,
            mana_regen: false,
            flipper: false,
            thorns: false,
            ammo_reservation: false,
            warmth: false,
            inferno: false,
            builder: false,
            star_in_a_bottle: false,
            luck_bonus: 0.0,
            extra_sentries: 0,
            armor_penetration_bonus: 0,
            melee_speed_mult: 1.0,
            flask_imbue_id: None,
            dot_dps: 0.0,
            halts_life_regen: false,
            immobilizes: false,
            blocks_items: false,
            blocks_magic: false,
            reverses_controls: false,
            halves_defense: false,
            vision_reduced: false,
            blocks_healing_potions: false,
            blocks_lifesteal: false,
            blocks_building: false,
            chaos_state: false,
            oiled: false,
            mana_sickness: false,
            fishing_power_bonus: 0,
        }
    }
}

/// Evaluates canonical Terraria 1.4.5.0 stat modifiers for any `BuffID` (`1..=388`).
pub fn catalog_buff_modifiers(buff_id: u16) -> BuffStatModifiers {
    let mut mods = BuffStatModifiers::default();
    match buff_id {
        // --- Core Potion & Utility Buffs ---
        1 => mods.obsidian_skin = true,
        2 => mods.regen_bonus = 4,        // Regeneration (+2 HP/s)
        3 => mods.move_speed_mult = 1.25, // Swiftness
        4 => mods.gills = true,
        5 => mods.defense_bonus = 8, // Ironskin
        6 => mods.mana_regen = true,
        7 => mods.magic_damage_mult = 1.20, // Magic Power
        8 => mods.featherfall = true,
        14 => mods.thorns = true,
        15 => mods.water_walking = true,
        16 => mods.ranged_arrow_mult = 1.20, // Archery
        25 => {
            // Tipsy: -4 def, +10% melee speed/dmg, +2% crit
            mods.defense_bonus = -4;
            mods.melee_speed_mult = 1.10;
            mods.crit_bonus = 2.0;
        }
        // --- All 3 Food Tiers ---
        26 => {
            // Well Fed (Tier 1)
            mods.defense_bonus = 2;
            mods.damage_mult = 1.05;
            mods.crit_bonus = 2.0;
            mods.melee_speed_mult = 1.05;
            mods.move_speed_mult = 1.20;
            mods.mining_speed_mult = 0.95;
        }
        206 => {
            // Plenty Satisfied (Tier 2)
            mods.defense_bonus = 3;
            mods.damage_mult = 1.075;
            mods.crit_bonus = 3.0;
            mods.melee_speed_mult = 1.075;
            mods.move_speed_mult = 1.30;
            mods.mining_speed_mult = 0.90;
        }
        207 => {
            // Exquisitely Stuffed (Tier 3)
            mods.defense_bonus = 4;
            mods.damage_mult = 1.10;
            mods.crit_bonus = 4.0;
            mods.melee_speed_mult = 1.10;
            mods.move_speed_mult = 1.40;
            mods.mining_speed_mult = 0.85;
        }
        // --- Werewolf / Ice Barrier / Honey / Rapid Healing / Panic / Beetle / Solar / Nebula ---
        28 => {
            // Werewolf
            mods.defense_bonus = 3;
            mods.melee_speed_mult = 1.051;
            mods.damage_mult = 1.051;
            mods.crit_bonus = 2.0;
            mods.regen_bonus = 1;
        }
        48 => mods.regen_bonus = 2,         // Honey (+1 HP/s)
        58 => mods.regen_bonus = 6,         // Rapid Healing (Palladium)
        62 => mods.damage_reduction = 0.25, // Ice Barrier (Frozen Turtle Shell)
        63 => mods.move_speed_mult = 2.0,   // Panic! (+100% move speed)
        // --- All 8 Weapon Imbue Flasks ---
        71 | 73..=79 => mods.flask_imbue_id = Some(buff_id),
        // --- Arena & Furniture Station Buffs ---
        29 => {
            // Clairvoyance (Crystal Ball)
            mods.magic_damage_mult = 1.05;
            mods.crit_bonus = 2.0;
        }
        87 => mods.regen_bonus = 1,               // Campfire (+0.5 HP/s)
        89 => mods.regen_bonus = 2,               // Heart Lamp (+1 HP/s)
        93 | 112 => mods.ammo_reservation = true, // Ammo Box / Ammo Reservation
        146 => mods.move_speed_mult = 1.10,       // Sunflower (Happy!)
        150 | 110 => mods.extra_minions = 1,      // Bewitched / Summoning
        151 => mods.regen_bonus = 3,              // Soul Drain (Life Drain)
        158 => mods.star_in_a_bottle = true,      // Star in a Bottle
        159 => mods.armor_penetration_bonus = 12, // Sharpened
        192 => {
            // Sugar Rush (Slice of Cake)
            mods.move_speed_mult = 1.20;
            mods.mining_speed_mult = 0.80;
        }
        215 => mods.defense_bonus = 5,  // Bast Defense
        348 => mods.extra_sentries = 1, // Strategist (War Table)
        // --- Beetle Endurance & Might / Solar Shield / Nebula Boosters ---
        95 => mods.damage_reduction = 0.15,
        96 => mods.damage_reduction = 0.30,
        97 => mods.damage_reduction = 0.45,
        98 => {
            mods.damage_mult = 1.10;
            mods.melee_speed_mult = 1.10;
        }
        99 => {
            mods.damage_mult = 1.20;
            mods.melee_speed_mult = 1.20;
        }
        100 => {
            mods.damage_mult = 1.30;
            mods.melee_speed_mult = 1.30;
        }
        170..=172 => mods.damage_reduction = 0.30, // Solar Shield 1..3
        173 => mods.regen_bonus = 6,
        174 => mods.regen_bonus = 12,
        175 => mods.regen_bonus = 18,
        176..=178 => mods.mana_regen = true,
        179 => mods.damage_mult = 1.15,
        180 => mods.damage_mult = 1.30,
        181 => mods.damage_mult = 1.45,
        // --- Combat, Exploration & Utility Potions ---
        104 => mods.mining_speed_mult = 0.75, // Mining
        107 => mods.builder = true,
        109 => mods.flipper = true,
        113 => mods.max_hp_mult = 1.20,      // Lifeforce
        114 => mods.damage_reduction = 0.10, // Endurance
        115 => mods.crit_bonus = 10.0,       // Rage
        116 => mods.inferno = true,
        117 => mods.damage_mult = 1.10,       // Wrath
        121 => mods.fishing_power_bonus = 15, // Fishing Potion
        124 => mods.warmth = true,
        165 => {
            // Dryad's Blessing
            mods.defense_bonus = 8;
            mods.regen_bonus = 6;
            mods.thorns = true;
        }
        257 => mods.luck_bonus = 0.20,       // Lucky
        308 => mods.melee_speed_mult = 1.25, // Durendal's Blessing
        311 => mods.melee_speed_mult = 1.35, // Harvest Time (Dark Harvest)
        314 => mods.melee_speed_mult = 1.20, // Jungle's Fury (Snapthorn)
        321 => {
            // Cerebral Mindtrick (Brain of Confusion)
            mods.crit_bonus = 10.0;
            mods.damage_mult = 1.10;
        }
        // --- DoT & Crowd-Control Debuffs ---
        20 => {
            // Poisoned
            mods.dot_dps = 2.0;
            mods.halts_life_regen = true;
        }
        21 => mods.blocks_healing_potions = true, // Potion Sickness
        22 | 80 | 163 => mods.vision_reduced = true, // Darkness / Blackout / Obstructed
        23 => mods.blocks_items = true,           // Cursed
        24 => {
            // On Fire!
            mods.dot_dps = 4.0;
            mods.halts_life_regen = true;
        }
        30 => mods.halts_life_regen = true,      // Bleeding
        31 => mods.reverses_controls = true,     // Confused
        32 | 137 => mods.move_speed_mult = 0.50, // Slow / Slimed
        33 => {
            // Weak
            mods.defense_bonus = -4;
            mods.damage_mult = 0.949;
            mods.melee_speed_mult = 0.949;
            mods.move_speed_mult = 0.90;
        }
        35 => mods.blocks_magic = true,         // Silenced
        36 | 195 => mods.halves_defense = true, // Broken Armor / Withered Armor
        39 => {
            // Cursed Inferno
            mods.dot_dps = 12.0;
            mods.halts_life_regen = true;
        }
        44 => {
            // Frostburn
            mods.dot_dps = 8.0;
            mods.halts_life_regen = true;
        }
        46 => mods.move_speed_mult = 0.75, // Chilled
        47 | 149 | 156 => {
            // Frozen / Webbed / Stoned
            mods.move_speed_mult = 0.0;
            mods.immobilizes = true;
            mods.blocks_items = true;
        }
        67 => {
            // Burning (hot blocks)
            mods.dot_dps = 30.0;
            mods.halts_life_regen = true;
            mods.move_speed_mult = 0.50;
        }
        68 => {
            // Suffocation
            mods.dot_dps = 20.0;
            mods.halts_life_regen = true;
        }
        69 => mods.ichor_defense_penalty = -15, // Ichor
        70 => {
            // Acid Venom
            mods.dot_dps = 15.0;
            mods.halts_life_regen = true;
        }
        88 => mods.chaos_state = true,   // Chaos State
        94 => mods.mana_sickness = true, // Mana Sickness
        144 => {
            // Electrified
            mods.dot_dps = 4.0;
            mods.halts_life_regen = true;
        }
        145 => mods.blocks_lifesteal = true, // Moon Bite (Moon Leech)
        148 => {
            // Feral Bite (Rabies)
            mods.damage_mult = 1.20;
            mods.halts_life_regen = true;
        }
        153 => {
            // Shadowflame
            mods.dot_dps = 15.0;
            mods.halts_life_regen = true;
        }
        189 => {
            // Daybreak
            mods.dot_dps = 25.0;
            mods.halts_life_regen = true;
        }
        196 => mods.damage_mult = 0.50,     // Withered Weapon
        199 => mods.blocks_building = true, // Creative Shock
        203 => mods.defense_bonus = -40,    // Betsy's Curse (-40 defense)
        204 => mods.oiled = true,           // Oiled
        323 => {
            // Hellfire (On Fire 3)
            mods.dot_dps = 15.0;
            mods.halts_life_regen = true;
        }
        324 => {
            // Frostbite (Frostburn 2)
            mods.dot_dps = 25.0;
            mods.halts_life_regen = true;
        }
        _ => {}
    }
    mods
}

fn merge_catalog_buff_modifiers(dst: &mut BuffStatModifiers, src: &BuffStatModifiers) {
    dst.defense_bonus += src.defense_bonus;
    dst.damage_mult += src.damage_mult - 1.0;
    dst.magic_damage_mult += src.magic_damage_mult - 1.0;
    dst.ranged_arrow_mult += src.ranged_arrow_mult - 1.0;
    dst.crit_bonus += src.crit_bonus;
    dst.damage_reduction += src.damage_reduction;
    if src.move_speed_mult == 0.0 {
        dst.move_speed_mult = 0.0;
    } else if (src.move_speed_mult - 1.0).abs() > 1e-6 {
        dst.move_speed_mult = if src.move_speed_mult > 1.0 {
            dst.move_speed_mult + (src.move_speed_mult - 1.0)
        } else {
            dst.move_speed_mult * src.move_speed_mult
        };
    }
    if src.max_hp_mult > dst.max_hp_mult {
        dst.max_hp_mult = src.max_hp_mult;
    }
    dst.extra_minions += src.extra_minions;
    dst.mining_speed_mult *= src.mining_speed_mult;
    dst.regen_bonus += src.regen_bonus;
    dst.ichor_defense_penalty = dst.ichor_defense_penalty.min(src.ichor_defense_penalty);
    dst.featherfall |= src.featherfall;
    dst.obsidian_skin |= src.obsidian_skin;
    dst.gills |= src.gills;
    dst.water_walking |= src.water_walking;
    dst.mana_regen |= src.mana_regen;
    dst.flipper |= src.flipper;
    dst.thorns |= src.thorns;
    dst.ammo_reservation |= src.ammo_reservation;
    dst.warmth |= src.warmth;
    dst.inferno |= src.inferno;
    dst.builder |= src.builder;
    dst.star_in_a_bottle |= src.star_in_a_bottle;
    dst.luck_bonus += src.luck_bonus;
    dst.extra_sentries += src.extra_sentries;
    dst.armor_penetration_bonus += src.armor_penetration_bonus;
    dst.melee_speed_mult += src.melee_speed_mult - 1.0;
    if src.flask_imbue_id.is_some() {
        dst.flask_imbue_id = src.flask_imbue_id;
    }
    dst.dot_dps += src.dot_dps;
    dst.halts_life_regen |= src.halts_life_regen;
    dst.immobilizes |= src.immobilizes;
    dst.blocks_items |= src.blocks_items;
    dst.blocks_magic |= src.blocks_magic;
    dst.reverses_controls |= src.reverses_controls;
    dst.halves_defense |= src.halves_defense;
    dst.vision_reduced |= src.vision_reduced;
    dst.blocks_healing_potions |= src.blocks_healing_potions;
    dst.blocks_lifesteal |= src.blocks_lifesteal;
    dst.blocks_building |= src.blocks_building;
    dst.chaos_state |= src.chaos_state;
    dst.oiled |= src.oiled;
    dst.mana_sickness |= src.mana_sickness;
    dst.fishing_power_bonus += src.fishing_power_bonus;
}

/// Computes aggregated [`BuffStatModifiers`] from a slice of active buffs.
pub fn compute_buff_stat_modifiers(buffs: &[ActiveBuff]) -> BuffStatModifiers {
    let mut mods = BuffStatModifiers::default();
    let mut food_tier: i32 = 0;

    for active in buffs {
        if active.ticks == 0 {
            continue;
        }
        match active.kind {
            BuffKind::ObsidianSkin => mods.obsidian_skin = true,
            BuffKind::Regeneration => mods.regen_bonus += 4, // +2 HP/s
            BuffKind::Swiftness => mods.move_speed_mult += 0.25,
            BuffKind::Gills => mods.gills = true,
            BuffKind::Ironskin => mods.defense_bonus += 8,
            BuffKind::ManaRegeneration => mods.mana_regen = true,
            BuffKind::MagicPower => mods.magic_damage_mult += 0.20,
            BuffKind::Featherfall => mods.featherfall = true,
            BuffKind::Thorns => mods.thorns = true,
            BuffKind::WaterWalking => mods.water_walking = true,
            BuffKind::Archery => mods.ranged_arrow_mult += 0.20,
            BuffKind::Tipsy => mods.defense_bonus -= 4,
            BuffKind::WellFed => food_tier = food_tier.max(1),
            BuffKind::PlentySatisfied => food_tier = food_tier.max(2),
            BuffKind::ExquisitelyStuffed => food_tier = food_tier.max(3),
            BuffKind::Clairvoyance => mods.magic_damage_mult += 0.05,
            BuffKind::Panic => mods.move_speed_mult += 1.0,
            BuffKind::Campfire => mods.regen_bonus += 1, // +0.5 HP/s
            BuffKind::HeartLantern => mods.regen_bonus += 2, // +1 HP/s
            BuffKind::AmmoBox | BuffKind::AmmoReservation => mods.ammo_reservation = true,
            BuffKind::Mining => mods.mining_speed_mult *= 0.75,
            BuffKind::Builder => mods.builder = true,
            BuffKind::Flipper => mods.flipper = true,
            BuffKind::Summoning => mods.extra_minions += 1,
            BuffKind::Bewitched => mods.extra_minions += 1,
            BuffKind::Lifeforce => mods.max_hp_mult = 1.20,
            BuffKind::Endurance => mods.damage_reduction += 0.10,
            BuffKind::Rage => mods.crit_bonus += 10.0,
            BuffKind::Inferno => mods.inferno = true,
            BuffKind::Wrath => mods.damage_mult += 0.10,
            BuffKind::Warmth => mods.warmth = true,
            BuffKind::Sunflower => mods.move_speed_mult += 0.10,
            BuffKind::StarInABottle => mods.star_in_a_bottle = true,
            BuffKind::DryadsBlessing => {
                mods.defense_bonus += 8;
                mods.regen_bonus += 6;
            }
            BuffKind::SugarRush => {
                mods.move_speed_mult += 0.20;
                mods.mining_speed_mult *= 0.80;
            }
            BuffKind::BastStatue => mods.defense_bonus += 5,
            BuffKind::Luck => mods.luck_bonus += 0.20,
            BuffKind::Ichor => mods.ichor_defense_penalty = -15,
            BuffKind::FeralBite => mods.damage_mult += 0.20,
            _ => {}
        }
    }

    if food_tier > 0 {
        mods.defense_bonus += food_tier + 1;
    }

    mods
}

impl PlayerState {
    pub fn has_debuff(&self, kind: Debuff) -> bool {
        self.debuffs.iter().any(|b| b.kind == kind && b.ticks > 0)
    }

    pub fn debuff_ticks(&self, kind: Debuff) -> u32 {
        self.debuffs
            .iter()
            .find(|b| b.kind == kind)
            .map_or(0, |b| b.ticks)
    }

    pub fn apply_debuff(&mut self, kind: Debuff, ticks: u32) {
        if kind == Debuff::Poisoned
            && self
                .inventory
                .has_accessory(terraria_core::prelude::ItemId(887))
        {
            return;
        }
        if self.equipment_stat_modifiers().fire_immunity
            && (kind == Debuff::OnFire || kind == Debuff::Burning)
        {
            return;
        }
        if let Some(buff) = self.debuffs.iter_mut().find(|b| b.kind == kind) {
            buff.ticks = buff.ticks.max(ticks);
        } else {
            self.debuffs.push(ActiveDebuff { kind, ticks });
        }
    }

    pub fn remove_debuff(&mut self, kind: Debuff) {
        self.debuffs.retain(|b| b.kind != kind);
    }

    /// Returns `true` if the specified [`BuffKind`] is currently active on the player.
    pub fn has_buff(&self, kind: BuffKind) -> bool {
        self.buffs.iter().any(|b| b.kind == kind && b.ticks > 0)
    }

    /// Returns remaining ticks for the specified [`BuffKind`], or `0` if inactive.
    pub fn buff_ticks(&self, kind: BuffKind) -> u32 {
        self.buffs
            .iter()
            .find(|b| b.kind == kind)
            .map_or(0, |b| b.ticks)
    }

    /// Applies or refreshes a [`BuffKind`] for `ticks` (taking the max duration if already active).
    pub fn apply_buff(&mut self, kind: BuffKind, ticks: u32) {
        if ticks == 0 {
            return;
        }
        // Food buffs are mutually exclusive in Terraria: keep only the newest food tier buff
        if matches!(
            kind,
            BuffKind::WellFed | BuffKind::PlentySatisfied | BuffKind::ExquisitelyStuffed
        ) {
            self.buffs.retain(|b| {
                !matches!(
                    b.kind,
                    BuffKind::WellFed | BuffKind::PlentySatisfied | BuffKind::ExquisitelyStuffed
                ) || b.kind == kind
            });
        }
        if let Some(buff) = self.buffs.iter_mut().find(|b| b.kind == kind) {
            buff.ticks = buff.ticks.max(ticks);
        } else {
            self.buffs.push(ActiveBuff { kind, ticks });
        }
    }

    /// Removes the specified [`BuffKind`] if present.
    pub fn remove_buff(&mut self, kind: BuffKind) {
        self.buffs.retain(|b| b.kind != kind);
    }

    /// Applies any canonical Terraria 1.4.5.0 `BuffID` (`1..=388`) for `ticks`.
    ///
    /// Maps directly into [`Self::buffs`] or [`Self::debuffs`] when a typed variant exists,
    /// and stores all remaining catalog buffs (Flasks, War Table, Beetle Endurance/Might,
    /// Betsy's Curse, Hellfire, Frostbite, etc.) in [`Self::catalog_buffs`].
    pub fn apply_catalog_buff(&mut self, buff_id: u16, ticks: u32) {
        if ticks == 0 || lookup_catalog_buff(buff_id).is_none() {
            return;
        }
        if let Some(kind) = BuffKind::from_buff_id(buff_id) {
            self.apply_buff(kind, ticks);
            return;
        }
        if let Some(debuff) = Debuff::from_icon_id(buff_id) {
            self.apply_debuff(debuff, ticks);
            return;
        }
        // Weapon Imbue Flasks are mutually exclusive in Terraria
        if matches!(buff_id, 71 | 73..=79) {
            self.catalog_buffs
                .retain(|&(id, _)| !matches!(id, 71 | 73..=79) || id == buff_id);
        }
        if let Some(entry) = self.catalog_buffs.iter_mut().find(|(id, _)| *id == buff_id) {
            entry.1 = entry.1.max(ticks);
        } else {
            self.catalog_buffs.push((buff_id, ticks));
        }
    }

    /// Returns `true` if canonical `buff_id` (`1..=388`) is currently active on the player.
    pub fn has_catalog_buff(&self, buff_id: u16) -> bool {
        if let Some(kind) = BuffKind::from_buff_id(buff_id) {
            if self.has_buff(kind) {
                return true;
            }
        }
        if let Some(debuff) = Debuff::from_icon_id(buff_id) {
            if self.has_debuff(debuff) {
                return true;
            }
        }
        self.catalog_buffs
            .iter()
            .any(|&(id, ticks)| id == buff_id && ticks > 0)
    }

    /// Removes canonical `buff_id` from all active buff containers.
    pub fn remove_catalog_buff(&mut self, buff_id: u16) {
        if let Some(kind) = BuffKind::from_buff_id(buff_id) {
            self.remove_buff(kind);
        }
        if let Some(debuff) = Debuff::from_icon_id(buff_id) {
            self.remove_debuff(debuff);
        }
        self.catalog_buffs.retain(|&(id, _)| id != buff_id);
    }

    /// Computes aggregated stat modifiers from all currently active [`BuffKind`] and catalog buffs.
    pub fn buff_stat_modifiers(&self) -> BuffStatModifiers {
        let mut mods = compute_buff_stat_modifiers(&self.buffs);
        for &(id, ticks) in &self.catalog_buffs {
            if ticks > 0 {
                let extra = catalog_buff_modifiers(id);
                merge_catalog_buff_modifiers(&mut mods, &extra);
            }
        }
        mods
    }

    /// Returns `true` if any active [`BuffKind`] debuff is currently dealing DoT.
    pub fn has_damaging_buff_debuff(&self) -> bool {
        self.buffs
            .iter()
            .any(|b| b.ticks > 0 && b.kind.is_damaging_debuff())
    }

    /// Ticks all active [`BuffKind`] entries, applying DoT debuffs and decrementing timers.
    pub fn tick_buffs(&mut self) {
        if self.hp <= 0 {
            return;
        }
        self.buff_dot_tick = self.buff_dot_tick.wrapping_add(1);
        let oiled = self.has_buff(BuffKind::Oiled);

        // Cursed Inferno: 12 HP/s (1 HP every 5 ticks; +12.5 HP/s when Oiled)
        if self.has_buff(BuffKind::CursedInferno) && self.buff_dot_tick.is_multiple_of(5) {
            let dmg = if oiled { 2 } else { 1 };
            self.hp = (self.hp - dmg).max(0);
        }
        // Frostburn: 8 HP/s (2 HP every 15 ticks)
        if self.has_buff(BuffKind::Frostburn) && self.buff_dot_tick.is_multiple_of(15) {
            let dmg = if oiled { 4 } else { 2 };
            self.hp = (self.hp - dmg).max(0);
        }
        // Venom: 15 HP/s (1 HP every 4 ticks)
        if self.has_buff(BuffKind::Venom) && self.buff_dot_tick.is_multiple_of(4) {
            self.hp = (self.hp - 1).max(0);
        }
        // Shadowflame: 15 HP/s (1 HP every 4 ticks)
        if self.has_buff(BuffKind::Shadowflame) && self.buff_dot_tick.is_multiple_of(4) {
            let dmg = if oiled { 2 } else { 1 };
            self.hp = (self.hp - dmg).max(0);
        }
        // Electrified: 4 HP/s stationary (1 HP every 15 ticks)
        if self.has_buff(BuffKind::Electrified) && self.buff_dot_tick.is_multiple_of(15) {
            self.hp = (self.hp - 1).max(0);
        }
        // Suffocation: 20 HP/s (1 HP every 3 ticks)
        if self.has_buff(BuffKind::Suffocation) && self.buff_dot_tick.is_multiple_of(3) {
            self.hp = (self.hp - 1).max(0);
        }

        for buff in &mut self.buffs {
            buff.ticks = buff.ticks.saturating_sub(1);
        }
        self.buffs.retain(|b| b.ticks > 0);
        for (_, ticks) in &mut self.catalog_buffs {
            *ticks = ticks.saturating_sub(1);
        }
        self.catalog_buffs.retain(|&(_, ticks)| ticks > 0);
        // Clamp HP if Lifeforce expired
        let eff_max = self.effective_max_hp();
        if self.hp > eff_max {
            self.hp = eff_max;
        }
    }

    pub fn tick_debuffs(&mut self) {
        if self.hp <= 0 {
            self.on_fire_damage_count = 0;
            self.burning_damage_count = 0;
            self.poison_damage_count = 0;
            self.honey_regen_count = 0;
            return;
        }
        if self
            .inventory
            .has_accessory(terraria_core::prelude::ItemId(887))
        {
            self.remove_debuff(Debuff::Poisoned);
            self.poison_damage_count = 0;
        }
        if self.equipment_stat_modifiers().fire_immunity {
            self.remove_debuff(Debuff::OnFire);
            self.remove_debuff(Debuff::Burning);
            self.on_fire_damage_count = 0;
            self.burning_damage_count = 0;
        }
        if self.has_debuff(Debuff::OnFire) {
            self.on_fire_damage_count += 1;
            if self.on_fire_damage_count >= 15 {
                self.hp = (self.hp - 1).max(0);
                self.on_fire_damage_count = 0;
            }
        } else {
            self.on_fire_damage_count = 0;
        }
        if self.has_debuff(Debuff::Burning) {
            self.burning_damage_count += 1;
            if self.burning_damage_count >= 2 {
                self.hp = (self.hp - 1).max(0);
                self.burning_damage_count = 0;
            }
        } else {
            self.burning_damage_count = 0;
        }
        if self.has_debuff(Debuff::Poisoned) {
            self.poison_damage_count += 1;
            if self.poison_damage_count >= 30 {
                if self.hp > 0 {
                    self.hp = (self.hp - 1).max(0);
                }
                self.poison_damage_count = 0;
            }
        } else {
            self.poison_damage_count = 0;
        }
        if self.has_debuff(Debuff::Honey) {
            self.honey_regen_count += 1;
            if self.honey_regen_count >= 60 {
                let eff_max = self.effective_max_hp();
                if self.hp > 0 && self.hp < eff_max {
                    self.hp = (self.hp + 1).min(eff_max);
                }
                self.honey_regen_count = 0;
            }
            if !self.has_debuff(Debuff::Poisoned)
                && !self.has_debuff(Debuff::OnFire)
                && !self.has_debuff(Debuff::Bleeding)
                && !self.has_debuff(Debuff::Burning)
            {
                self.health_regen_time = (self.health_regen_time + 2).min(3600);
            }
        } else {
            self.honey_regen_count = 0;
        }
        if let Some(b) = self.debuffs.iter().find(|b| b.kind == Debuff::ManaSickness) {
            self.mana_sickness_timer = b.ticks;
        } else if self.mana_sickness_timer > 0 {
            self.mana_sickness_timer = self.mana_sickness_timer.saturating_sub(1);
        }
        if let Some(food) = &mut self.food {
            food.ticks = food.ticks.saturating_sub(1);
            if food.ticks == 0 {
                self.food = None;
            }
        }
        for buff in &mut self.debuffs {
            buff.ticks = buff.ticks.saturating_sub(1);
        }
        self.debuffs.retain(|b| b.ticks > 0);
        self.tick_buffs();
    }

    /// Expert Brain contact: Creepers always apply one effect; the Brain rolls 1/3.
    /// Weights total 81. Master durations are 25% longer, including 1.4.5 Bleeding.
    pub fn apply_brain_contact_debuff(&mut self, creeper: bool, master: bool, roll: u64) {
        if !creeper && !roll.is_multiple_of(3) {
            return;
        }
        let bucket = (roll / 3) % 81;
        let (kind, min, max) = match bucket {
            0..=10 => (Debuff::Poisoned, 314, 630),
            11..=21 => (Debuff::Darkness, 180, 360),
            22..=23 => (Debuff::Cursed, 44, 90),
            24..=34 => (Debuff::Bleeding, 900, 1788),
            35..=36 => (Debuff::Confused, 90, 180),
            37..=47 => (Debuff::Slow, 314, 630),
            48..=58 => (Debuff::Weak, 674, 1350),
            59..=69 => (Debuff::Silenced, 90, 180),
            _ => (Debuff::BrokenArmor, 584, 1170),
        };
        let ticks = min + ((roll >> 16) % (max - min + 1) as u64) as u32;
        self.apply_debuff(kind, if master { ticks * 5 / 4 } else { ticks });
    }

    pub fn effective_defense(&self) -> i32 {
        self.effective_defense_with_difficulty(u8::from(self.inventory.demon_heart_used))
    }

    pub fn effective_defense_with_difficulty(&self, mode: u8) -> i32 {
        let buff_mods = self.buff_stat_modifiers();
        // Avoid double-counting food defense if both self.food and a food BuffKind are set
        let buff_food_def = if self.has_buff(BuffKind::ExquisitelyStuffed) {
            4
        } else if self.has_buff(BuffKind::PlentySatisfied) {
            3
        } else if self.has_buff(BuffKind::WellFed) {
            2
        } else {
            0
        };
        let food_def = if self.food_tier() > 0 {
            i32::from(self.food_tier()) + 1
        } else {
            0
        };
        let extra_buff_def = buff_mods.defense_bonus - buff_food_def + food_def.max(buff_food_def);

        let defense = self.inventory.total_defense_with_difficulty(mode)
            + extra_buff_def
            + buff_mods.ichor_defense_penalty
            + self.permanent_upgrades.defense_bonus()
            - if self.has_debuff(Debuff::Weak) { 4 } else { 0 };
        if self.has_debuff(Debuff::BrokenArmor) {
            defense.max(0) / 2
        } else {
            defense.max(0)
        }
    }

    /// Effective melee swing speed multiplier including Weak (-5.1%).
    pub fn melee_speed_multiplier(&self) -> f32 {
        let mut base = self.equipment_stat_modifiers().melee_speed_mult;
        if self.has_buff(BuffKind::Tipsy) {
            base += 0.10;
        }
        if self.has_debuff(Debuff::Weak) {
            base * 0.949
        } else {
            base
        }
    }

    /// Aggregated player movement speed multiplier including equipment, buffs, and debuffs.
    pub fn movement_speed_multiplier(&self) -> f32 {
        let buff_mods = self.buff_stat_modifiers();
        let mut mult =
            self.equipment_stat_modifiers().movement_speed_mult * buff_mods.move_speed_mult;
        if self.has_debuff(Debuff::Slow) {
            mult *= 0.5;
        }
        if self.has_debuff(Debuff::Slimed) {
            mult *= 0.5;
        }
        if self.has_debuff(Debuff::Chilled) {
            mult *= 0.75;
        }
        if self.has_debuff(Debuff::Burning) {
            mult *= 0.5;
        }
        if self.has_debuff(Debuff::Weak) {
            mult *= 0.9;
        }
        if self.has_debuff(Debuff::Frozen) || self.has_buff(BuffKind::Stoned) {
            mult = 0.0;
        }
        mult
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use terraria_core::prelude::WorldPos;

    #[test]
    fn contact_effects_cover_weighted_table_refresh_and_expire() {
        let mut player = PlayerState::new("Buff test", WorldPos::new(0.0, 0.0));
        for bucket in 0..81 {
            player.apply_brain_contact_debuff(true, false, bucket * 3);
        }
        assert_eq!(player.debuffs.len(), 9);
        assert!(
            player
                .debuffs
                .iter()
                .find(|b| b.kind == Debuff::Bleeding)
                .unwrap()
                .ticks
                >= 900
        );
        player.debuffs.clear();
        player.apply_debuff(Debuff::Poisoned, 60);
        player.apply_debuff(Debuff::Poisoned, 30);
        for _ in 0..60 {
            player.tick_debuffs();
        }
        assert_eq!(player.hp, 98);
        assert!(player.debuffs.is_empty());
        player.apply_debuff(Debuff::Silenced, 5);
        assert!(!player.consume_mana(1));
    }

    #[test]
    fn dead_player_stops_debuff_ticks_poison_refresh_is_periodic_and_weak_reduces_melee_speed() {
        let mut player = PlayerState::new("Buffs", WorldPos::new(0.0, 0.0));
        assert!((player.melee_speed_multiplier() - 1.0).abs() < 1e-6);
        player.apply_debuff(Debuff::Weak, 60);
        assert!((player.melee_speed_multiplier() - 0.949).abs() < 1e-6);

        // Short Poisoned refreshes do not burst-damage every tick.
        player.debuffs.clear();
        for _ in 0..29 {
            player.apply_debuff(Debuff::Poisoned, 2);
            player.tick_debuffs();
        }
        assert_eq!(player.hp, 100);
        player.apply_debuff(Debuff::Poisoned, 2);
        player.tick_debuffs();
        assert_eq!(player.hp, 99);

        // Dead players do not tick debuffs or food timers.
        player.hp = 0;
        player.apply_debuff(Debuff::Burning, 10);
        player.food = Some(crate::food::FoodBuff {
            tier: 3,
            ticks: 100,
        });
        for _ in 0..5 {
            player.tick_debuffs();
        }
        assert_eq!(player.hp, 0);
        assert!(player.has_debuff(Debuff::Burning));
        assert_eq!(player.food.unwrap().ticks, 100);
    }

    #[test]
    fn m11_buffs_and_debuffs_parity() {
        let mut player = PlayerState::new("M11", WorldPos::ZERO);

        // Chilled (0.75x) & Slimed (0.5x)
        assert!((player.movement_speed_multiplier() - 1.0).abs() < 1e-4);
        player.apply_debuff(Debuff::Chilled, 300);
        assert!((player.movement_speed_multiplier() - 0.75).abs() < 1e-4);
        player.apply_debuff(Debuff::Slimed, 300);
        assert!((player.movement_speed_multiplier() - 0.375).abs() < 1e-4);

        // Frozen stops all movement and item usage
        player.apply_debuff(Debuff::Frozen, 60);
        assert_eq!(player.movement_speed_multiplier(), 0.0);
        assert!(!player.can_move());
        assert!(!player.can_use_items());
        player.remove_debuff(Debuff::Frozen);
        player.remove_debuff(Debuff::Chilled);
        player.remove_debuff(Debuff::Slimed);
        assert!(player.can_move());
        assert!(player.can_use_items());

        // Honey Buff: +1 HP/sec life regen and +2 natural health_regen_time per tick
        player.hp = 50;
        player.health_regen_time = 0;
        player.apply_debuff(Debuff::Honey, 120);
        for _ in 0..60 {
            player.tick_debuffs();
        }
        assert_eq!(player.hp, 51); // 1 HP healed after 60 ticks
        assert_eq!(player.health_regen_time, 120); // 60 * 2 = 120 natural regen time

        // Mana Sickness timer sync
        player.apply_debuff(Debuff::ManaSickness, 300);
        player.tick_debuffs();
        assert_eq!(player.mana_sickness_timer, 300);
        assert!(player.has_debuff(Debuff::ManaSickness));

        // Mount buffs
        player.mount_slime();
        assert!(player.is_mounted());
        assert!(player.has_debuff(Debuff::SlimeMount));
        assert_eq!(Debuff::SlimeMount.icon_id(), 118);

        player.mount_bee();
        assert!(player.is_mounted());
        assert!(!player.has_debuff(Debuff::SlimeMount));
        assert!(player.has_debuff(Debuff::BeeMount));
        assert_eq!(Debuff::BeeMount.icon_id(), 130);

        player.dismount();
        assert!(!player.is_mounted());
        assert!(!player.has_debuff(Debuff::BeeMount));
    }

    #[test]
    fn test_horrified_debuff_and_fire_immunity() {
        let mut player = PlayerState::new("Horrified and Molten", WorldPos::ZERO);
        assert_eq!(Debuff::Horrified.icon_id(), 37);
        assert_eq!(Debuff::Horrified.name(), "Horrified");

        player.apply_debuff(Debuff::Horrified, 600);
        assert!(player.has_debuff(Debuff::Horrified));

        // Before molten armor: player catches fire
        player.apply_debuff(Debuff::OnFire, 120);
        player.apply_debuff(Debuff::Burning, 60);
        assert!(player.has_debuff(Debuff::OnFire));
        assert!(player.has_debuff(Debuff::Burning));

        // Equip Molten Armor -> grants fire immunity
        player.inventory.armor = [
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(231), 1),
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(232), 1),
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(233), 1),
        ];
        assert!(player.equipment_stat_modifiers().fire_immunity);

        // tick_debuffs clears existing OnFire and Burning
        player.tick_debuffs();
        assert!(!player.has_debuff(Debuff::OnFire));
        assert!(!player.has_debuff(Debuff::Burning));
        assert!(player.has_debuff(Debuff::Horrified)); // Other debuffs persist

        // New fire applications are blocked
        player.apply_debuff(Debuff::OnFire, 120);
        player.apply_debuff(Debuff::Burning, 60);
        assert!(!player.has_debuff(Debuff::OnFire));
        assert!(!player.has_debuff(Debuff::Burning));
    }

    #[test]
    fn all_buff_ids_are_unique_and_roundtrip() {
        assert!(BuffKind::ALL.len() >= 59);
        let mut ids = HashSet::new();
        for &kind in BuffKind::ALL {
            let id = kind.buff_id();
            assert!(ids.insert(id), "Duplicate BuffID {id} for {kind:?}");
            assert_eq!(BuffKind::from_buff_id(id), Some(kind));
            assert!(!kind.name().is_empty());
        }
        // Spot-check exact Terraria 1.4.5.0 BuffIDs
        assert_eq!(BuffKind::ObsidianSkin.buff_id(), 1);
        assert_eq!(BuffKind::Ironskin.buff_id(), 5);
        assert_eq!(BuffKind::CursedInferno.buff_id(), 39);
        assert_eq!(BuffKind::Ichor.buff_id(), 69);
        assert_eq!(BuffKind::Lifeforce.buff_id(), 113);
        assert_eq!(BuffKind::Endurance.buff_id(), 114);
        assert_eq!(BuffKind::Rage.buff_id(), 115);
        assert_eq!(BuffKind::Wrath.buff_id(), 117);
        assert_eq!(BuffKind::BastStatue.buff_id(), 215);
        assert_eq!(BuffKind::Luck.buff_id(), 257);
        assert_eq!(BuffKind::Shimmering.buff_id(), 353);
    }

    #[test]
    fn buff_stat_modifiers_integrate_with_defense_hp_dr_speed_and_damage() {
        let mut p = PlayerState::new("BuffedHero", WorldPos::ZERO);
        p.max_hp = 500;
        p.hp = 500;

        // Defense: Ironskin (+8) + Bast Statue (+5) = 13; Ichor (-15) clamps at 0
        p.apply_buff(BuffKind::Ironskin, 3600);
        p.apply_buff(BuffKind::BastStatue, 3600);
        assert_eq!(p.effective_defense(), 13);
        p.apply_buff(BuffKind::Ichor, 600);
        assert_eq!(p.buff_stat_modifiers().ichor_defense_penalty, -15);
        assert_eq!(p.effective_defense(), 0);
        p.remove_buff(BuffKind::Ichor);

        // Lifeforce: 500 * 1.20 = 600 effective max HP
        p.apply_buff(BuffKind::Lifeforce, 3600);
        assert_eq!(p.effective_max_hp(), 600);

        // Endurance: 10% damage reduction (100 -> 90)
        p.apply_buff(BuffKind::Endurance, 3600);
        let hit = p.receive_hit(100, 1);
        assert_eq!(hit.damage, 90);

        // Wrath, MagicPower, Archery, Rage, Swiftness, Sunflower, Summoning, Mining, Regen
        p.apply_buff(BuffKind::Wrath, 3600);
        p.apply_buff(BuffKind::MagicPower, 3600);
        p.apply_buff(BuffKind::Archery, 3600);
        p.apply_buff(BuffKind::Rage, 3600);
        p.apply_buff(BuffKind::Swiftness, 3600);
        p.apply_buff(BuffKind::Sunflower, 3600);
        p.apply_buff(BuffKind::Summoning, 3600);
        p.apply_buff(BuffKind::Mining, 3600);
        p.apply_buff(BuffKind::Regeneration, 3600);
        p.apply_buff(BuffKind::Campfire, 3600);
        p.apply_buff(BuffKind::HeartLantern, 3600);

        let mods = p.buff_stat_modifiers();
        assert!((mods.damage_mult - 1.10).abs() < 1e-4);
        assert!((mods.magic_damage_mult - 1.20).abs() < 1e-4);
        assert!((mods.ranged_arrow_mult - 1.20).abs() < 1e-4);
        assert!((mods.crit_bonus - 10.0).abs() < 1e-4);
        assert!((mods.move_speed_mult - 1.35).abs() < 1e-4);
        assert_eq!(mods.extra_minions, 1);
        assert!((mods.mining_speed_mult - 0.75).abs() < 1e-4);
        assert_eq!(mods.regen_bonus, 7); // 4 + 1 + 2
        assert_eq!(p.max_minions(), 2); // 1 base + 1 Summoning
        assert!((p.movement_speed_multiplier() - 1.35).abs() < 1e-4);
    }

    #[test]
    fn hardmode_dot_debuffs_tick_and_expire() {
        let mut p = PlayerState::new("Cursed", WorldPos::ZERO);
        p.hp = 100;
        p.apply_buff(BuffKind::CursedInferno, 60);
        for _ in 0..60 {
            p.tick_debuffs();
        }
        // 60 ticks / 5 = 12 HP lost in 1 second
        assert_eq!(p.hp, 88);
        assert!(!p.has_buff(BuffKind::CursedInferno));
    }

    #[test]
    fn all_388_catalog_buffs_resolve_with_accurate_names_and_flags() {
        use crate::buff_catalog::{BUFF_CATALOG, TERRARIA_BUFF_CATALOG_LEN};

        assert_eq!(BUFF_CATALOG.len(), TERRARIA_BUFF_CATALOG_LEN);
        assert_eq!(TERRARIA_BUFF_CATALOG_LEN, 388);
        assert!(buff_catalog_info(0).is_none());
        assert!(buff_display_name(0).is_none());

        let mut seen = HashSet::new();
        for row in BUFF_CATALOG {
            assert!(seen.insert(row.id), "duplicate catalog BuffID {}", row.id);
            let info = buff_catalog_info(row.id).expect("every catalog BuffID must resolve");
            assert_eq!(info, row);
            assert_eq!(buff_display_name(row.id), Some(row.name));
            assert!(!row.name.is_empty());
            assert_eq!(is_catalog_debuff(row.id), row.is_debuff());
            assert_eq!(is_catalog_buff_no_save(row.id), row.no_save());
            assert_eq!(
                is_catalog_buff_no_time_display(row.id),
                row.no_time_display()
            );
            assert_eq!(is_catalog_buff_pvp(row.id), row.pvp());
            assert_eq!(is_catalog_light_pet_buff(row.id), row.light_pet());
            assert_eq!(is_catalog_vanity_pet_buff(row.id), row.vanity_pet());
        }

        // Spot-check canonical buffs, debuffs, light pets, and vanity pets
        assert_eq!(buff_display_name(1), Some("Obsidian Skin"));
        assert!(!is_catalog_debuff(1));
        assert_eq!(buff_display_name(20), Some("Poisoned"));
        assert!(is_catalog_debuff(20));
        assert!(is_catalog_buff_pvp(20));
        assert!(is_catalog_buff_no_save(20));
        assert!(is_catalog_light_pet_buff(19)); // Shadow Orb
        assert!(is_catalog_buff_no_time_display(19));
        assert!(is_catalog_vanity_pet_buff(40)); // Pet Bunny
        assert_eq!(buff_display_name(388), Some("Palworld Pet Chillet Ignis"));
    }

    #[test]
    fn all_388_buff_ids_classify_and_evaluate_catalog_stat_modifiers() {
        use crate::buff_catalog::BUFF_CATALOG;

        let mut category_counts = std::collections::HashMap::new();
        for row in BUFF_CATALOG {
            let cat = classify_buff_category(row.id);
            *category_counts.entry(cat).or_insert(0usize) += 1;
            let _mods = catalog_buff_modifiers(row.id);
        }
        assert_eq!(category_counts.values().sum::<usize>(), 388);
        assert_eq!(category_counts.get(&BuffCategory::Food), Some(&3));
        assert_eq!(category_counts.get(&BuffCategory::Flask), Some(&8));
        assert!(
            category_counts
                .get(&BuffCategory::ArenaStation)
                .copied()
                .unwrap_or(0)
                >= 14
        );
        assert!(
            category_counts
                .get(&BuffCategory::Mount)
                .copied()
                .unwrap_or(0)
                >= 50
        );
        assert!(
            category_counts
                .get(&BuffCategory::Minion)
                .copied()
                .unwrap_or(0)
                >= 20
        );
        assert!(
            category_counts
                .get(&BuffCategory::Pet)
                .copied()
                .unwrap_or(0)
                >= 40
        );
        assert!(
            category_counts
                .get(&BuffCategory::LightPet)
                .copied()
                .unwrap_or(0)
                >= 10
        );
        assert!(
            category_counts
                .get(&BuffCategory::Debuff)
                .copied()
                .unwrap_or(0)
                >= 40
        );

        // Food tiers: Well Fed (26), Plenty Satisfied (206), Exquisitely Stuffed (207)
        assert_eq!(catalog_buff_modifiers(26).defense_bonus, 2);
        assert_eq!(catalog_buff_modifiers(206).defense_bonus, 3);
        assert_eq!(catalog_buff_modifiers(207).defense_bonus, 4);

        // All 8 Flasks
        for flask_id in [71u16, 73, 74, 75, 76, 77, 78, 79] {
            assert_eq!(classify_buff_category(flask_id), BuffCategory::Flask);
            assert_eq!(
                catalog_buff_modifiers(flask_id).flask_imbue_id,
                Some(flask_id)
            );
        }

        // Arena stations & Beetle buffs
        assert_eq!(catalog_buff_modifiers(87).regen_bonus, 1); // Campfire
        assert_eq!(catalog_buff_modifiers(89).regen_bonus, 2); // Heart Lamp
        assert!(catalog_buff_modifiers(93).ammo_reservation); // Ammo Box
        assert!(catalog_buff_modifiers(94).mana_sickness); // Mana Sickness
        assert!((catalog_buff_modifiers(95).damage_reduction - 0.15).abs() < 1e-4);
        assert!((catalog_buff_modifiers(96).damage_reduction - 0.30).abs() < 1e-4);
        assert!((catalog_buff_modifiers(97).damage_reduction - 0.45).abs() < 1e-4);
        assert!((catalog_buff_modifiers(146).move_speed_mult - 1.10).abs() < 1e-4); // Sunflower
        assert_eq!(catalog_buff_modifiers(150).extra_minions, 1); // Bewitched
        assert!(catalog_buff_modifiers(158).star_in_a_bottle); // Star in a Bottle
        assert_eq!(catalog_buff_modifiers(159).armor_penetration_bonus, 12); // Sharpened
        assert_eq!(catalog_buff_modifiers(215).defense_bonus, 5); // Bast Defense
        assert_eq!(catalog_buff_modifiers(348).extra_sentries, 1); // War Table

        // DoT & crowd-control debuffs
        for (debuff_id, min_dps) in [
            (20u16, 2.0),
            (24, 4.0),
            (39, 12.0),
            (44, 8.0),
            (70, 15.0),
            (153, 15.0),
            (189, 25.0),
            (323, 15.0),
            (324, 25.0),
        ] {
            let m = catalog_buff_modifiers(debuff_id);
            assert!(
                m.dot_dps >= min_dps,
                "Debuff {debuff_id} expected dps >= {min_dps}"
            );
            assert!(m.halts_life_regen);
        }
        assert!(catalog_buff_modifiers(47).immobilizes); // Frozen
        assert!(catalog_buff_modifiers(149).immobilizes); // Webbed
        assert!(catalog_buff_modifiers(156).immobilizes); // Stoned
        assert!(catalog_buff_modifiers(31).reverses_controls); // Confused
        assert!(catalog_buff_modifiers(35).blocks_magic); // Silenced
        assert!(catalog_buff_modifiers(23).blocks_items); // Cursed
        assert!(catalog_buff_modifiers(36).halves_defense); // Broken Armor
        assert!(catalog_buff_modifiers(22).vision_reduced); // Darkness
        assert!(catalog_buff_modifiers(80).vision_reduced); // Blackout
        assert!(catalog_buff_modifiers(88).chaos_state); // Chaos State
        assert!(catalog_buff_modifiers(21).blocks_healing_potions); // Potion Sickness
        assert!(catalog_buff_modifiers(145).blocks_lifesteal); // Moon Bite
        assert!(catalog_buff_modifiers(199).blocks_building); // Creative Shock
        assert_eq!(catalog_buff_modifiers(203).defense_bonus, -40); // Betsy's Curse

        // PlayerState catalog_buffs aggregation + mutual-exclusion Flasks
        let mut p = PlayerState::new("CatalogHero", WorldPos::ZERO);
        p.apply_catalog_buff(76, 3600); // Flask of Ichor
        p.apply_catalog_buff(348, 3600); // War Table (+1 sentry)
        p.apply_catalog_buff(97, 3600); // Beetle Endurance 3 (45% DR)
        assert!(p.has_catalog_buff(76));
        assert!(p.has_catalog_buff(348));
        let mods = p.buff_stat_modifiers();
        assert_eq!(mods.flask_imbue_id, Some(76));
        assert_eq!(mods.extra_sentries, 1);
        assert!((mods.damage_reduction - 0.45).abs() < 1e-4);

        // Drinking another Flask replaces the prior Flask
        p.apply_catalog_buff(73, 3600); // Flask of Cursed Flames
        assert!(!p.has_catalog_buff(76));
        assert!(p.has_catalog_buff(73));
        assert_eq!(p.buff_stat_modifiers().flask_imbue_id, Some(73));
    }
}
