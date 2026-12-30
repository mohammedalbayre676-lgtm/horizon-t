//! Item prefix classification, reforge pool logic, and cost calculation.
//!
//! Provides authentic Terraria reforging with standard Universal, Melee (including Whips),
//! Ranged, Magic, Accessory, and v1.4.5.0 Summoner prefix pools.

use terraria_core::prelude::ItemId;

/// Strongly-typed vanilla Terraria 1.4.5.0 prefix IDs (0..=97).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ItemPrefix {
    None = 0,
    // Universal weapon modifiers (1..=15)
    Large = 1,
    Massive = 2,
    Dangerous = 3,
    Savage = 4,
    Sharp = 5,
    Pointy = 6,
    Tiny = 7,
    Terrible = 8,
    Small = 9,
    Dull = 10,
    Unhappy = 11,
    Bulky = 12,
    Shameful = 13,
    Heavy = 14,
    Light = 15,
    // Common weapon modifiers (16..=25)
    Sighted = 16,
    Rapid = 17,
    HastyCommon = 18,
    Intimidating = 19,
    DeadlyCommon = 20,
    Staunch = 21,
    Awful = 22,
    Lethargic = 23,
    Awkward = 24,
    Powerful = 25,
    // Magic modifiers (26..=35, 83)
    Mystic = 26,
    Adept = 27,
    Masterful = 28,
    Inept = 29,
    Ignorant = 30,
    Deranged = 31,
    Intense = 32,
    Taboo = 33,
    Celestial = 34,
    Furious = 35,
    // Melee modifiers (36..=51, 81)
    Keen = 36,
    Superior = 37,
    Forceful = 38,
    Broken = 39,
    Damaged = 40,
    Shoddy = 41,
    QuickMelee = 42,
    Deadly = 43,
    Agile = 44,
    Nimble = 45,
    Murderous = 46,
    Slow = 47,
    Sluggish = 48,
    Lazy = 49,
    Annoying = 50,
    Nasty = 51,
    // Ranged modifiers (52..=61, 82)
    Manic = 52,
    Hurtful = 53,
    Strong = 54,
    Unpleasant = 55,
    Weak = 56,
    Ruthless = 57,
    Frenzied = 58,
    Godly = 59,
    Demonic = 60,
    Zealous = 61,
    // Accessory modifiers (62..=80)
    Hard = 62,
    Guarding = 63,
    Armored = 64,
    Warding = 65,
    Arcane = 66,
    Precise = 67,
    Lucky = 68,
    Jagged = 69,
    Spiked = 70,
    Angry = 71,
    Menacing = 72,
    Brisk = 73,
    Fleeting = 74,
    Hasty = 75,
    Quick = 76,
    Wild = 77,
    Rash = 78,
    Intrepid = 79,
    Violent = 80,
    // Top-tier class modifiers (81..=84)
    Legendary = 81,
    Unreal = 82,
    Mythical = 83,
    Legendary2 = 84,
    // Exact Terraria v1.4.5.0 Summoner / Whip modifiers (85..=97)
    Fabled = 85,
    Loyal = 86,
    Worthy = 87,
    Focused = 88,
    Patient = 89,
    Rabid = 90,
    IllTempered = 91,
    Petty = 92,
    Feeble = 93,
    Skittish = 94,
    Eager = 95,
    Ballistic = 96,
    Scraggling = 97,
}

impl ItemPrefix {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Large),
            2 => Some(Self::Massive),
            3 => Some(Self::Dangerous),
            4 => Some(Self::Savage),
            5 => Some(Self::Sharp),
            6 => Some(Self::Pointy),
            7 => Some(Self::Tiny),
            8 => Some(Self::Terrible),
            9 => Some(Self::Small),
            10 => Some(Self::Dull),
            11 => Some(Self::Unhappy),
            12 => Some(Self::Bulky),
            13 => Some(Self::Shameful),
            14 => Some(Self::Heavy),
            15 => Some(Self::Light),
            16 => Some(Self::Sighted),
            17 => Some(Self::Rapid),
            18 => Some(Self::HastyCommon),
            19 => Some(Self::Intimidating),
            20 => Some(Self::DeadlyCommon),
            21 => Some(Self::Staunch),
            22 => Some(Self::Awful),
            23 => Some(Self::Lethargic),
            24 => Some(Self::Awkward),
            25 => Some(Self::Powerful),
            26 => Some(Self::Mystic),
            27 => Some(Self::Adept),
            28 => Some(Self::Masterful),
            29 => Some(Self::Inept),
            30 => Some(Self::Ignorant),
            31 => Some(Self::Deranged),
            32 => Some(Self::Intense),
            33 => Some(Self::Taboo),
            34 => Some(Self::Celestial),
            35 => Some(Self::Furious),
            36 => Some(Self::Keen),
            37 => Some(Self::Superior),
            38 => Some(Self::Forceful),
            39 => Some(Self::Broken),
            40 => Some(Self::Damaged),
            41 => Some(Self::Shoddy),
            42 => Some(Self::QuickMelee),
            43 => Some(Self::Deadly),
            44 => Some(Self::Agile),
            45 => Some(Self::Nimble),
            46 => Some(Self::Murderous),
            47 => Some(Self::Slow),
            48 => Some(Self::Sluggish),
            49 => Some(Self::Lazy),
            50 => Some(Self::Annoying),
            51 => Some(Self::Nasty),
            52 => Some(Self::Manic),
            53 => Some(Self::Hurtful),
            54 => Some(Self::Strong),
            55 => Some(Self::Unpleasant),
            56 => Some(Self::Weak),
            57 => Some(Self::Ruthless),
            58 => Some(Self::Frenzied),
            59 => Some(Self::Godly),
            60 => Some(Self::Demonic),
            61 => Some(Self::Zealous),
            62 => Some(Self::Hard),
            63 => Some(Self::Guarding),
            64 => Some(Self::Armored),
            65 => Some(Self::Warding),
            66 => Some(Self::Arcane),
            67 => Some(Self::Precise),
            68 => Some(Self::Lucky),
            69 => Some(Self::Jagged),
            70 => Some(Self::Spiked),
            71 => Some(Self::Angry),
            72 => Some(Self::Menacing),
            73 => Some(Self::Brisk),
            74 => Some(Self::Fleeting),
            75 => Some(Self::Hasty),
            76 => Some(Self::Quick),
            77 => Some(Self::Wild),
            78 => Some(Self::Rash),
            79 => Some(Self::Intrepid),
            80 => Some(Self::Violent),
            81 => Some(Self::Legendary),
            82 => Some(Self::Unreal),
            83 => Some(Self::Mythical),
            84 => Some(Self::Legendary2),
            85 => Some(Self::Fabled),
            86 => Some(Self::Loyal),
            87 => Some(Self::Worthy),
            88 => Some(Self::Focused),
            89 => Some(Self::Patient),
            90 => Some(Self::Rabid),
            91 => Some(Self::IllTempered),
            92 => Some(Self::Petty),
            93 => Some(Self::Feeble),
            94 => Some(Self::Skittish),
            95 => Some(Self::Eager),
            96 => Some(Self::Ballistic),
            97 => Some(Self::Scraggling),
            _ => None,
        }
    }

    pub fn to_u8(self) -> u8 {
        self as u8
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Large => "Large",
            Self::Massive => "Massive",
            Self::Dangerous => "Dangerous",
            Self::Savage => "Savage",
            Self::Sharp => "Sharp",
            Self::Pointy => "Pointy",
            Self::Tiny => "Tiny",
            Self::Terrible => "Terrible",
            Self::Small => "Small",
            Self::Dull => "Dull",
            Self::Unhappy => "Unhappy",
            Self::Bulky => "Bulky",
            Self::Shameful => "Shameful",
            Self::Heavy => "Heavy",
            Self::Light => "Light",
            Self::Sighted => "Sighted",
            Self::Rapid => "Rapid",
            Self::HastyCommon => "Hasty",
            Self::Intimidating => "Intimidating",
            Self::DeadlyCommon => "Deadly",
            Self::Staunch => "Staunch",
            Self::Awful => "Awful",
            Self::Lethargic => "Lethargic",
            Self::Awkward => "Awkward",
            Self::Powerful => "Powerful",
            Self::Mystic => "Mystic",
            Self::Adept => "Adept",
            Self::Masterful => "Masterful",
            Self::Inept => "Inept",
            Self::Ignorant => "Ignorant",
            Self::Deranged => "Deranged",
            Self::Intense => "Intense",
            Self::Taboo => "Taboo",
            Self::Celestial => "Celestial",
            Self::Furious => "Furious",
            Self::Keen => "Keen",
            Self::Superior => "Superior",
            Self::Forceful => "Forceful",
            Self::Broken => "Broken",
            Self::Damaged => "Damaged",
            Self::Shoddy => "Shoddy",
            Self::QuickMelee => "Quick",
            Self::Deadly => "Deadly",
            Self::Agile => "Agile",
            Self::Nimble => "Nimble",
            Self::Murderous => "Murderous",
            Self::Slow => "Slow",
            Self::Sluggish => "Sluggish",
            Self::Lazy => "Lazy",
            Self::Annoying => "Annoying",
            Self::Nasty => "Nasty",
            Self::Manic => "Manic",
            Self::Hurtful => "Hurtful",
            Self::Strong => "Strong",
            Self::Unpleasant => "Unpleasant",
            Self::Weak => "Weak",
            Self::Ruthless => "Ruthless",
            Self::Frenzied => "Frenzied",
            Self::Godly => "Godly",
            Self::Demonic => "Demonic",
            Self::Zealous => "Zealous",
            Self::Hard => "Hard",
            Self::Guarding => "Guarding",
            Self::Armored => "Armored",
            Self::Warding => "Warding",
            Self::Arcane => "Arcane",
            Self::Precise => "Precise",
            Self::Lucky => "Lucky",
            Self::Jagged => "Jagged",
            Self::Spiked => "Spiked",
            Self::Angry => "Angry",
            Self::Menacing => "Menacing",
            Self::Brisk => "Brisk",
            Self::Fleeting => "Fleeting",
            Self::Hasty => "Hasty",
            Self::Quick => "Quick",
            Self::Wild => "Wild",
            Self::Rash => "Rash",
            Self::Intrepid => "Intrepid",
            Self::Violent => "Violent",
            Self::Legendary => "Legendary",
            Self::Unreal => "Unreal",
            Self::Mythical => "Mythical",
            Self::Legendary2 => "Legendary",
            Self::Fabled => "Fabled",
            Self::Loyal => "Loyal",
            Self::Worthy => "Worthy",
            Self::Focused => "Focused",
            Self::Patient => "Patient",
            Self::Rabid => "Rabid",
            Self::IllTempered => "Ill-Tempered",
            Self::Petty => "Petty",
            Self::Feeble => "Feeble",
            Self::Skittish => "Skittish",
            Self::Eager => "Eager",
            Self::Ballistic => "Ballistic",
            Self::Scraggling => "Scraggling",
        }
    }
}

/// Category determining which prefixes can be rolled during reforging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefixPool {
    None,
    Universal,
    Melee,
    Ranged,
    Magic,
    Summon,
    Accessory,
}

impl PrefixPool {
    /// Returns the slice of valid prefix IDs for this pool.
    pub fn prefixes(self) -> &'static [u8] {
        match self {
            Self::None => &[],
            Self::Universal => &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            Self::Melee => &[
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, // Universal
                36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, // Melee
                59, 60, 61, // Godly, Demonic, Zealous
                81, // Legendary (Best Melee / Best Whip)
            ],
            Self::Ranged => &[
                1, 2, 3, 4, 5, // Universal
                16, 17, 18, 19, 20, 21, 22, 23, 24, 25, // Common
                52, 53, 54, 55, 56, 57, 58, 59, 60, 61, // Ranged
                82, // Unreal (Best Ranged)
            ],
            Self::Magic => &[
                1, 2, 3, 4, 5, // Universal
                26, 27, 28, 29, 30, 31, 32, 33, 34, 35, // Magic
                59, 60, 61, // Godly, Demonic, Zealous
                83, // Mythical (Best Magic)
            ],
            // Exact Terraria v1.4.5.0 dedicated summoner weapon pool (minion staves and sentries).
            // Whips stay on the Melee pool.
            Self::Summon => &[
                57, // Ruthless
                59, // Godly
                60, // Demonic
                85, // Fabled (Best Summon)
                86, // Loyal
                87, // Worthy
                88, // Focused
                89, // Patient
                90, // Rabid
                91, // Ill-Tempered
                92, // Petty
                93, // Feeble
                94, // Skittish
                95, // Eager
                96, // Ballistic
                97, // Scraggling
            ],
            Self::Accessory => &[
                62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
            ],
        }
    }

    /// Modifier IDs whose effects are implemented and can be sold by the reforge service.
    pub fn available_reforges(self, current: u8) -> impl Iterator<Item = u8> + Clone {
        self.prefixes().iter().copied().filter(move |&id| {
            id != current && stat_modifiers(id) != PrefixStatModifiers::default()
        })
    }
}

/// Identifies the appropriate prefix pool for an item ID.
///
/// In Terraria v1.4.5.0, Whips (`Snapthorn`, `Slime Whip`, etc.) stay strictly on
/// the Melee prefix pool (`Legendary`), while minion/sentry summons roll on the
/// dedicated Summon pool (`Fabled`, `Loyal`, `Worthy`, etc.).
pub fn determine_prefix_pool(item_id: ItemId) -> PrefixPool {
    // 1. Accessories (including wings & endgame mobility/combat accessories)
    if matches!(
        item_id.0,
        18 | 49
            | 53
            | 54
            | 111
            | 128
            | 158
            | 187
            | 193
            | 211
            | 212
            | 223
            | 268
            | 397
            | 405
            | 407
            | 486
            | 489..=493
            | 555
            | 748
            | 785
            | 786
            | 821..=823
            | 863
            | 898
            | 906..=908
            | 977
            | 984
            | 1132
            | 1158
            | 1162
            | 1165
            | 1290
            | 1515
            | 1578
            | 1613
            | 1830
            | 1862
            | 1866
            | 1871
            | 2609
            | 2770
            | 2998
            | 3090
            | 3097
            | 3110
            | 3212
            | 3213
            | 3223
            | 3224
            | 3333
            | 3360
            | 3468..=3471
            | 4038
            | 4823
            | 4954
            | 4978
            | 4989
            | 5000
            | 5010
            | 5098
            | 5100
            | 5113
    ) {
        return PrefixPool::Accessory;
    }

    // 2. Whips: Stay strictly on Melee pool in Terraria v1.4.5.0!
    if matches!(
        item_id.0,
        4672 | 4678 | 4679 | 4680 | 4911 | 4912 | 4913 | 4914 | 5688
    ) {
        return PrefixPool::Melee;
    }

    // 3. Summon weapons (minion staves and sentries)
    if matches!(
        item_id.0,
        1157 | 1309 | 2364 | 2365 | 2535 | 2621 | 3531 | 3539 | 3540 | 4273 | 4281 | 5119
    ) {
        return PrefixPool::Summon;
    }

    // 4. Magic weapons
    if matches!(
        item_id.0,
        64 | 113 | 127 | 165 | 742..=744 | 1121 | 1256 | 3541 | 3542 | 5118
    ) {
        return PrefixPool::Magic;
    }

    // 5. Ranged weapons
    if matches!(
        item_id.0,
        44 | 95 | 96 | 98 | 160 | 796 | 800 | 986 | 1553 | 2888 | 3930 | 4381 | 5117
    ) {
        return PrefixPool::Ranged;
    }

    // 6. Melee weapons (swords, spears, boomerangs, yoyos, flails, axes, Zenith tree)
    if matches!(
        item_id.0,
        4 | 24
            | 45
            | 46
            | 65
            | 121
            | 155
            | 162
            | 190
            | 191
            | 273
            | 368
            | 653
            | 674
            | 675
            | 757
            | 795
            | 801
            | 802
            | 921
            | 989
            | 1123
            | 1826
            | 2880
            | 3018
            | 3063
            | 3065
            | 3279
            | 3280
            | 3282
            | 3285
            | 3287
            | 3507
            | 3508
            | 4956
            | 5094
            | 5095
            | 5687
    ) {
        return PrefixPool::Melee;
    }

    // 7. Universal tools with damage
    if matches!(
        item_id.0,
        1 | 103 | 104 | 196 | 654 | 797 | 798 | 922 | 3506 | 3509 | 3515 | 3521
    ) {
        return PrefixPool::Universal;
    }

    PrefixPool::None
}

/// Stat modifications granted by an active prefix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrefixStatModifiers {
    pub damage_mult: f32,
    pub knockback_mult: f32,
    pub speed_mult: f32,
    pub crit_bonus: i32,
    pub mana_mult: f32,
    pub size_mult: f32,
    pub defense_bonus: i32,
    pub movement_speed_mult: f32,
    pub melee_speed_mult: f32,
    pub max_mana_bonus: i32,
    pub armor_penetration: i32,
    pub summon_tag_damage: i32,
    pub value_mult: f32,
}

impl Default for PrefixStatModifiers {
    fn default() -> Self {
        Self {
            damage_mult: 1.0,
            knockback_mult: 1.0,
            speed_mult: 1.0,
            crit_bonus: 0,
            mana_mult: 1.0,
            size_mult: 1.0,
            defense_bonus: 0,
            movement_speed_mult: 1.0,
            melee_speed_mult: 1.0,
            max_mana_bonus: 0,
            armor_penetration: 0,
            summon_tag_damage: 0,
            value_mult: 1.0,
        }
    }
}

/// Evaluates prefix stat multipliers and bonuses based on vanilla data.
pub fn stat_modifiers(prefix: u8) -> PrefixStatModifiers {
    let mut mods = PrefixStatModifiers::default();
    match prefix {
        // Universal / Melee / Ranged / Magic tiers
        81 => {
            // Legendary (Melee & Whips)
            mods.damage_mult = 1.15;
            mods.speed_mult = 0.90;
            mods.crit_bonus = 5;
            mods.size_mult = 1.10;
            mods.knockback_mult = 1.15;
            mods.value_mult = 2.10;
        }
        82 => {
            // Unreal (Ranged)
            mods.damage_mult = 1.15;
            mods.speed_mult = 0.90;
            mods.crit_bonus = 5;
            mods.knockback_mult = 1.15;
            mods.value_mult = 2.10;
        }
        83 => {
            // Mythical (Magic)
            mods.damage_mult = 1.15;
            mods.speed_mult = 0.90;
            mods.crit_bonus = 5;
            mods.mana_mult = 0.90;
            mods.knockback_mult = 1.15;
            mods.value_mult = 2.10;
        }
        84 => {
            // Legendary2 (Terrarian yoyo)
            mods.damage_mult = 1.17;
            mods.knockback_mult = 1.17;
            mods.crit_bonus = 8;
            mods.value_mult = 2.10;
        }
        // Exact Terraria v1.4.5.0 Summoner / Whip modifiers (85..=97)
        85 => {
            // Fabled (Top-tier Summoner / Whip)
            mods.damage_mult = 1.15;
            mods.knockback_mult = 1.15;
            mods.speed_mult = 0.90;
            mods.armor_penetration = 10;
            mods.summon_tag_damage = 3;
            mods.value_mult = 2.10;
        }
        86 => {
            // Loyal
            mods.damage_mult = 1.10;
            mods.knockback_mult = 1.05;
            mods.armor_penetration = 5;
            mods.summon_tag_damage = 3;
            mods.value_mult = 1.70;
        }
        87 => {
            // Worthy
            mods.damage_mult = 1.15;
            mods.armor_penetration = 8;
            mods.value_mult = 1.60;
        }
        88 => {
            // Focused
            mods.damage_mult = 1.10;
            mods.summon_tag_damage = 3;
            mods.value_mult = 1.40;
        }
        89 => {
            // Patient
            mods.speed_mult = 0.95;
            mods.value_mult = 1.15;
        }
        90 => {
            // Rabid
            mods.damage_mult = 1.10;
            mods.speed_mult = 0.90;
            mods.knockback_mult = 0.90;
            mods.value_mult = 1.25;
        }
        91 => {
            // Ill-Tempered
            mods.speed_mult = 0.95;
            mods.value_mult = 1.10;
        }
        92 => {
            // Petty
            mods.damage_mult = 0.70;
            mods.value_mult = 0.70;
        }
        93 => {
            // Feeble
            mods.damage_mult = 0.75;
            mods.value_mult = 0.75;
        }
        94 => {
            // Skittish
            mods.damage_mult = 0.85;
            mods.speed_mult = 0.90;
            mods.value_mult = 0.85;
        }
        95 => {
            // Eager
            mods.speed_mult = 0.80;
            mods.value_mult = 1.35;
        }
        96 => {
            // Ballistic
            mods.speed_mult = 0.95;
            mods.damage_mult = 1.05;
            mods.summon_tag_damage = 5;
            mods.value_mult = 1.45;
        }
        97 => {
            // Scraggling
            mods.speed_mult = 1.25;
            mods.value_mult = 0.80;
        }
        // Universal / Common / Weapon modifiers
        5 => {
            // Sharp
            mods.damage_mult = 1.15;
            mods.value_mult = 1.25;
        }
        14 => {
            // Heavy
            mods.speed_mult = 1.10;
            mods.knockback_mult = 1.15;
            mods.value_mult = 1.05;
        }
        15 => {
            // Light
            mods.speed_mult = 0.85;
            mods.knockback_mult = 0.90;
            mods.value_mult = 1.10;
        }
        54 => {
            // Strong
            mods.knockback_mult = 1.15;
            mods.value_mult = 1.15;
        }
        57 => {
            // Ruthless
            mods.damage_mult = 1.18;
            mods.knockback_mult = 0.90;
            mods.value_mult = 1.10;
        }
        59 => {
            // Godly
            mods.damage_mult = 1.15;
            mods.crit_bonus = 5;
            mods.knockback_mult = 1.15;
            mods.value_mult = 1.80;
        }
        60 => {
            // Demonic
            mods.damage_mult = 1.15;
            mods.crit_bonus = 5;
            mods.value_mult = 1.60;
        }
        61 => {
            // Zealous
            mods.crit_bonus = 5;
            mods.value_mult = 1.20;
        }
        // Accessories
        62 => {
            mods.defense_bonus = 1;
            mods.value_mult = 1.15;
        }
        63 => {
            mods.defense_bonus = 2;
            mods.value_mult = 1.30;
        }
        64 => {
            mods.defense_bonus = 3;
            mods.value_mult = 1.45;
        }
        65 => {
            // Warding
            mods.defense_bonus = 4;
            mods.value_mult = 1.65;
        }
        66 => {
            // Arcane
            mods.max_mana_bonus = 20;
            mods.value_mult = 1.40;
        }
        67 => {
            mods.crit_bonus = 2;
            mods.value_mult = 1.30;
        }
        68 => {
            // Lucky
            mods.crit_bonus = 4;
            mods.value_mult = 1.65;
        }
        69 => {
            mods.damage_mult = 1.01;
            mods.value_mult = 1.15;
        }
        70 => {
            mods.damage_mult = 1.02;
            mods.value_mult = 1.30;
        }
        71 => {
            mods.damage_mult = 1.03;
            mods.value_mult = 1.45;
        }
        72 => {
            // Menacing
            mods.damage_mult = 1.04;
            mods.value_mult = 1.65;
        }
        73 => {
            mods.movement_speed_mult = 1.01;
            mods.value_mult = 1.15;
        }
        74 => {
            mods.movement_speed_mult = 1.02;
            mods.value_mult = 1.30;
        }
        75 => {
            mods.movement_speed_mult = 1.03;
            mods.value_mult = 1.45;
        }
        76 => {
            // Quick
            mods.movement_speed_mult = 1.04;
            mods.value_mult = 1.65;
        }
        77 => {
            mods.melee_speed_mult = 1.01;
            mods.value_mult = 1.15;
        }
        78 => {
            mods.melee_speed_mult = 1.02;
            mods.value_mult = 1.30;
        }
        79 => {
            mods.melee_speed_mult = 1.03;
            mods.value_mult = 1.45;
        }
        80 => {
            // Violent
            mods.melee_speed_mult = 1.04;
            mods.value_mult = 1.65;
        }
        _ => {}
    }
    mods
}

/// Calculates reforge price in copper coins matching Terraria formula:
/// `floor(floor(base_value * value_multiplier) / 3) * happiness_multiplier`.
pub fn reforge_cost(base_value: i32, prefix: u8, happiness_mult: f32) -> i64 {
    if base_value <= 0 {
        return 0;
    }
    let value_mult = stat_modifiers(prefix).value_mult;
    let modified_value = (base_value as f64 * value_mult as f64).round();
    let base_cost = (modified_value / 3.0).floor();
    let final_cost = (base_cost * happiness_mult as f64).floor();
    (final_cost as i64).max(1)
}

/// Rolls a new prefix from the item's legitimate pool, ensuring change when possible.
pub fn roll_reforge_prefix(item_id: ItemId, current_prefix: u8, seed: u64) -> u8 {
    let mut candidates = determine_prefix_pool(item_id).available_reforges(current_prefix);
    let count = candidates.clone().count();
    if count == 0 {
        return 0;
    }
    let roll = crate::loot::mix_seed(seed) as usize;
    candidates.nth(roll % count).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_pools_properly_classify_whips_summons_and_accessories() {
        // Whips stay strictly on the Melee pool in v1.4.5.0
        assert_eq!(determine_prefix_pool(ItemId::SNAPTHORN), PrefixPool::Melee);
        assert_eq!(determine_prefix_pool(ItemId::SLIME_WHIP), PrefixPool::Melee);

        // Minion and Sentry summons roll on the dedicated Summon pool
        assert_eq!(
            determine_prefix_pool(ItemId::SLIME_STAFF),
            PrefixPool::Summon
        );
        assert_eq!(
            determine_prefix_pool(ItemId::HORNET_STAFF),
            PrefixPool::Summon
        );
        assert_eq!(
            determine_prefix_pool(ItemId::VAMPIRE_FROG_STAFF),
            PrefixPool::Summon
        );
        assert_eq!(
            determine_prefix_pool(ItemId::HOUNDIUS_SHOOTIUS),
            PrefixPool::Summon
        );

        // Accessories roll on the Accessory pool
        assert_eq!(
            determine_prefix_pool(ItemId::ROCKET_BOOTS),
            PrefixPool::Accessory
        );
        assert_eq!(
            determine_prefix_pool(ItemId::ROYAL_GEL),
            PrefixPool::Accessory
        );
        assert_eq!(
            determine_prefix_pool(ItemId::HIVE_PACK),
            PrefixPool::Accessory
        );
        assert_eq!(
            determine_prefix_pool(ItemId::BONE_HELM),
            PrefixPool::Accessory
        );

        // Non-reforgeable items return None
        assert_eq!(determine_prefix_pool(ItemId::DIRT_BLOCK), PrefixPool::None);
        assert_eq!(
            determine_prefix_pool(ItemId::KING_SLIME_BAG),
            PrefixPool::None
        );
    }

    #[test]
    fn reforge_cost_calculation_applies_value_mult_and_one_third_rule() {
        let base_value = 100_000; // 10 Gold (e.g. Tinkerer's Workshop / Minishark)

        // Without prefix (multiplier = 1.0): floor(100,000 / 3) = 33,333 copper
        assert_eq!(reforge_cost(base_value, 0, 1.0), 33_333);

        // With Legendary / Legendary2 / Fabled (value_mult = 2.10): floor(210,000 / 3) = 70,000 copper
        assert_eq!(reforge_cost(base_value, 81, 1.0), 70_000);
        assert_eq!(reforge_cost(base_value, 84, 1.0), 70_000);
        assert_eq!(reforge_cost(base_value, 85, 1.0), 70_000);

        // Discounted happiness multiplier (0.85): 70,000 * 0.85 = 59,500
        assert_eq!(reforge_cost(base_value, 81, 0.85), 59_500);
    }

    #[test]
    fn roll_reforge_prefix_picks_valid_pool_modifiers() {
        for seed in 0..100 {
            // Slime Whip rolls melee prefixes (including Legendary = 81)
            let whip_prefix = roll_reforge_prefix(ItemId::SLIME_WHIP, 0, seed);
            assert!(PrefixPool::Melee.prefixes().contains(&whip_prefix));

            // Slime Staff rolls v1.4.5.0 summon prefixes (85..=97 plus 57/59/60)
            let summon_prefix = roll_reforge_prefix(ItemId::SLIME_STAFF, 0, seed);
            assert!(PrefixPool::Summon.prefixes().contains(&summon_prefix));
            assert_ne!(
                summon_prefix, 84,
                "Summon pool must never roll Legendary2 (84)"
            );

            // Rocket Boots roll accessory prefixes
            let acc_prefix = roll_reforge_prefix(ItemId::ROCKET_BOOTS, 0, seed);
            assert!(PrefixPool::Accessory.prefixes().contains(&acc_prefix));
        }

        // Rolling with an existing prefix changes to a different one
        let next = roll_reforge_prefix(ItemId::SLIME_STAFF, 85, 42);
        assert_ne!(next, 85);
    }

    #[test]
    fn exact_1450_prefix_ids_0_through_97_round_trip_and_stats() {
        // Exhaustive 0..=97 round-trip
        for id in 0u8..=97 {
            let prefix = ItemPrefix::from_u8(id).unwrap_or_else(|| panic!("Missing prefix {id}"));
            assert_eq!(prefix.to_u8(), id);
            if id == 0 {
                assert_eq!(prefix.name(), "");
            } else {
                assert!(!prefix.name().is_empty(), "Empty name for prefix {id}");
            }
        }
        assert!(ItemPrefix::from_u8(98).is_none());
        assert!(ItemPrefix::from_u8(255).is_none());

        // Exact 1.4.5.0 IDs 84..=97
        assert_eq!(ItemPrefix::from_u8(84), Some(ItemPrefix::Legendary2));
        assert_eq!(ItemPrefix::from_u8(85), Some(ItemPrefix::Fabled));
        assert_eq!(ItemPrefix::from_u8(86), Some(ItemPrefix::Loyal));
        assert_eq!(ItemPrefix::from_u8(87), Some(ItemPrefix::Worthy));
        assert_eq!(ItemPrefix::from_u8(88), Some(ItemPrefix::Focused));
        assert_eq!(ItemPrefix::from_u8(89), Some(ItemPrefix::Patient));
        assert_eq!(ItemPrefix::from_u8(90), Some(ItemPrefix::Rabid));
        assert_eq!(ItemPrefix::from_u8(91), Some(ItemPrefix::IllTempered));
        assert_eq!(ItemPrefix::from_u8(92), Some(ItemPrefix::Petty));
        assert_eq!(ItemPrefix::from_u8(93), Some(ItemPrefix::Feeble));
        assert_eq!(ItemPrefix::from_u8(94), Some(ItemPrefix::Skittish));
        assert_eq!(ItemPrefix::from_u8(95), Some(ItemPrefix::Eager));
        assert_eq!(ItemPrefix::from_u8(96), Some(ItemPrefix::Ballistic));
        assert_eq!(ItemPrefix::from_u8(97), Some(ItemPrefix::Scraggling));

        // Verify key stat values for 84..=97
        let leg2 = stat_modifiers(84);
        assert!((leg2.damage_mult - 1.17).abs() < 1e-4);
        assert!((leg2.knockback_mult - 1.17).abs() < 1e-4);
        assert_eq!(leg2.crit_bonus, 8);

        let fabled = stat_modifiers(85);
        assert!((fabled.damage_mult - 1.15).abs() < 1e-4);
        assert!((fabled.knockback_mult - 1.15).abs() < 1e-4);
        assert!((fabled.speed_mult - 0.90).abs() < 1e-4);
        assert!((fabled.value_mult - 2.10).abs() < 1e-4);

        let loyal = stat_modifiers(86);
        assert!((loyal.damage_mult - 1.10).abs() < 1e-4);
        assert!((loyal.knockback_mult - 1.05).abs() < 1e-4);

        assert!((stat_modifiers(87).damage_mult - 1.15).abs() < 1e-4);
        assert!((stat_modifiers(88).damage_mult - 1.10).abs() < 1e-4);
        assert!((stat_modifiers(89).speed_mult - 0.95).abs() < 1e-4);
        assert!((stat_modifiers(90).damage_mult - 1.10).abs() < 1e-4);
        assert!((stat_modifiers(90).speed_mult - 0.90).abs() < 1e-4);
        assert!((stat_modifiers(91).speed_mult - 0.95).abs() < 1e-4);
        assert!((stat_modifiers(92).damage_mult - 0.70).abs() < 1e-4);
        assert!((stat_modifiers(93).damage_mult - 0.75).abs() < 1e-4);
        assert!((stat_modifiers(94).damage_mult - 0.85).abs() < 1e-4);
        assert!((stat_modifiers(94).speed_mult - 0.90).abs() < 1e-4);
        assert!((stat_modifiers(95).speed_mult - 0.80).abs() < 1e-4);
        assert!((stat_modifiers(96).speed_mult - 0.95).abs() < 1e-4);
        assert!((stat_modifiers(96).damage_mult - 1.05).abs() < 1e-4);
        assert!((stat_modifiers(97).speed_mult - 1.25).abs() < 1e-4);

        // Summon pool contains all true 1.4.5.0 IDs 85..=97
        for id in 85u8..=97 {
            assert!(
                PrefixPool::Summon.prefixes().contains(&id),
                "Summon pool missing {id}"
            );
        }
    }
}
