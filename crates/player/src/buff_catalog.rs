//! Complete Terraria 1.4.5.0 buff & debuff interoperability catalog (all 388 canonical `BuffID`s).

/// Metadata row describing a canonical Terraria 1.4.5.0 `BuffID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogBuffRow {
    /// Canonical 1-based Terraria `BuffID`.
    pub id: u16,
    /// Human-readable buff or debuff name.
    pub name: &'static str,
    /// Bitflags: 0=debuff, 1=no_save, 2=no_time_display, 3=pvp, 4=light_pet, 5=vanity_pet.
    pub flags: u8,
}

impl CatalogBuffRow {
    /// Returns `true` if this buff is classified as a negative debuff.
    #[inline]
    pub const fn is_debuff(&self) -> bool {
        (self.flags & 0x01) != 0
    }
    /// Returns `true` if this buff is not persisted to player save files.
    #[inline]
    pub const fn no_save(&self) -> bool {
        (self.flags & 0x02) != 0
    }
    /// Returns `true` if this buff hides its remaining duration timer.
    #[inline]
    pub const fn no_time_display(&self) -> bool {
        (self.flags & 0x04) != 0
    }
    /// Returns `true` if this buff can be inflicted in PvP.
    #[inline]
    pub const fn pvp(&self) -> bool {
        (self.flags & 0x08) != 0
    }
    /// Returns `true` if this buff summons a light pet.
    #[inline]
    pub const fn light_pet(&self) -> bool {
        (self.flags & 0x10) != 0
    }
    /// Returns `true` if this buff summons a vanity pet.
    #[inline]
    pub const fn vanity_pet(&self) -> bool {
        (self.flags & 0x20) != 0
    }
}

/// Total number of canonical Terraria 1.4.5.0 buffs in [`BUFF_CATALOG`].
pub const TERRARIA_BUFF_CATALOG_LEN: usize = 388;

/// Sorted static table of all 388 canonical Terraria 1.4.5.0 `BuffID`s.
pub const BUFF_CATALOG: &[CatalogBuffRow] = &[
    CatalogBuffRow {
        id: 1,
        name: "Obsidian Skin",
        flags: 0,
    },
    CatalogBuffRow {
        id: 2,
        name: "Regeneration",
        flags: 0,
    },
    CatalogBuffRow {
        id: 3,
        name: "Swiftness",
        flags: 0,
    },
    CatalogBuffRow {
        id: 4,
        name: "Gills",
        flags: 0,
    },
    CatalogBuffRow {
        id: 5,
        name: "Ironskin",
        flags: 0,
    },
    CatalogBuffRow {
        id: 6,
        name: "Mana Regeneration",
        flags: 0,
    },
    CatalogBuffRow {
        id: 7,
        name: "Magic Power",
        flags: 0,
    },
    CatalogBuffRow {
        id: 8,
        name: "Featherfall",
        flags: 0,
    },
    CatalogBuffRow {
        id: 9,
        name: "Spelunker",
        flags: 0,
    },
    CatalogBuffRow {
        id: 10,
        name: "Invisibility",
        flags: 0,
    },
    CatalogBuffRow {
        id: 11,
        name: "Shine",
        flags: 0,
    },
    CatalogBuffRow {
        id: 12,
        name: "Night Owl",
        flags: 0,
    },
    CatalogBuffRow {
        id: 13,
        name: "Battle",
        flags: 0,
    },
    CatalogBuffRow {
        id: 14,
        name: "Thorns",
        flags: 0,
    },
    CatalogBuffRow {
        id: 15,
        name: "Water Walking",
        flags: 0,
    },
    CatalogBuffRow {
        id: 16,
        name: "Archery",
        flags: 0,
    },
    CatalogBuffRow {
        id: 17,
        name: "Hunter",
        flags: 0,
    },
    CatalogBuffRow {
        id: 18,
        name: "Gravitation",
        flags: 0,
    },
    CatalogBuffRow {
        id: 19,
        name: "Shadow Orb",
        flags: 20,
    },
    CatalogBuffRow {
        id: 20,
        name: "Poisoned",
        flags: 11,
    },
    CatalogBuffRow {
        id: 21,
        name: "Potion Sickness",
        flags: 1,
    },
    CatalogBuffRow {
        id: 22,
        name: "Darkness",
        flags: 3,
    },
    CatalogBuffRow {
        id: 23,
        name: "Cursed",
        flags: 3,
    },
    CatalogBuffRow {
        id: 24,
        name: "On Fire",
        flags: 11,
    },
    CatalogBuffRow {
        id: 25,
        name: "Tipsy",
        flags: 1,
    },
    CatalogBuffRow {
        id: 26,
        name: "Well Fed",
        flags: 0,
    },
    CatalogBuffRow {
        id: 27,
        name: "Fairy Blue",
        flags: 20,
    },
    CatalogBuffRow {
        id: 28,
        name: "Werewolf",
        flags: 7,
    },
    CatalogBuffRow {
        id: 29,
        name: "Clairvoyance",
        flags: 6,
    },
    CatalogBuffRow {
        id: 30,
        name: "Bleeding",
        flags: 11,
    },
    CatalogBuffRow {
        id: 31,
        name: "Confused",
        flags: 11,
    },
    CatalogBuffRow {
        id: 32,
        name: "Slow",
        flags: 1,
    },
    CatalogBuffRow {
        id: 33,
        name: "Weak",
        flags: 1,
    },
    CatalogBuffRow {
        id: 34,
        name: "Merfolk",
        flags: 7,
    },
    CatalogBuffRow {
        id: 35,
        name: "Silenced",
        flags: 3,
    },
    CatalogBuffRow {
        id: 36,
        name: "Broken Armor",
        flags: 9,
    },
    CatalogBuffRow {
        id: 37,
        name: "Horrified",
        flags: 7,
    },
    CatalogBuffRow {
        id: 38,
        name: "The Tongue",
        flags: 7,
    },
    CatalogBuffRow {
        id: 39,
        name: "Cursed Inferno",
        flags: 11,
    },
    CatalogBuffRow {
        id: 40,
        name: "Pet Bunny",
        flags: 36,
    },
    CatalogBuffRow {
        id: 41,
        name: "Baby Penguin",
        flags: 36,
    },
    CatalogBuffRow {
        id: 42,
        name: "Pet Turtle",
        flags: 36,
    },
    CatalogBuffRow {
        id: 43,
        name: "Paladins Shield",
        flags: 7,
    },
    CatalogBuffRow {
        id: 44,
        name: "Frostburn",
        flags: 11,
    },
    CatalogBuffRow {
        id: 45,
        name: "Baby Eater",
        flags: 36,
    },
    CatalogBuffRow {
        id: 46,
        name: "Chilled",
        flags: 3,
    },
    CatalogBuffRow {
        id: 47,
        name: "Frozen",
        flags: 3,
    },
    CatalogBuffRow {
        id: 48,
        name: "Honey",
        flags: 2,
    },
    CatalogBuffRow {
        id: 49,
        name: "Pygmies",
        flags: 4,
    },
    CatalogBuffRow {
        id: 50,
        name: "Baby Skeletron Head",
        flags: 32,
    },
    CatalogBuffRow {
        id: 51,
        name: "Baby Hornet",
        flags: 32,
    },
    CatalogBuffRow {
        id: 52,
        name: "Tiki Spirit",
        flags: 32,
    },
    CatalogBuffRow {
        id: 53,
        name: "Pet Lizard",
        flags: 32,
    },
    CatalogBuffRow {
        id: 54,
        name: "Pet Parrot",
        flags: 32,
    },
    CatalogBuffRow {
        id: 55,
        name: "Baby Truffle",
        flags: 32,
    },
    CatalogBuffRow {
        id: 56,
        name: "Pet Sapling",
        flags: 32,
    },
    CatalogBuffRow {
        id: 57,
        name: "Wisp",
        flags: 16,
    },
    CatalogBuffRow {
        id: 58,
        name: "Rapid Healing",
        flags: 2,
    },
    CatalogBuffRow {
        id: 59,
        name: "Shadow Dodge",
        flags: 2,
    },
    CatalogBuffRow {
        id: 60,
        name: "Leaf Crystal",
        flags: 6,
    },
    CatalogBuffRow {
        id: 61,
        name: "Baby Dinosaur",
        flags: 32,
    },
    CatalogBuffRow {
        id: 62,
        name: "Ice Barrier",
        flags: 6,
    },
    CatalogBuffRow {
        id: 63,
        name: "Panic",
        flags: 2,
    },
    CatalogBuffRow {
        id: 64,
        name: "Baby Slime",
        flags: 6,
    },
    CatalogBuffRow {
        id: 65,
        name: "Eyeball Spring",
        flags: 32,
    },
    CatalogBuffRow {
        id: 66,
        name: "Baby Snowman",
        flags: 32,
    },
    CatalogBuffRow {
        id: 67,
        name: "Burning",
        flags: 3,
    },
    CatalogBuffRow {
        id: 68,
        name: "Suffocation",
        flags: 7,
    },
    CatalogBuffRow {
        id: 69,
        name: "Ichor",
        flags: 11,
    },
    CatalogBuffRow {
        id: 70,
        name: "Venom",
        flags: 11,
    },
    CatalogBuffRow {
        id: 71,
        name: "Weapon Imbue Venom",
        flags: 0,
    },
    CatalogBuffRow {
        id: 72,
        name: "Midas",
        flags: 3,
    },
    CatalogBuffRow {
        id: 73,
        name: "Weapon Imbue Cursed Flames",
        flags: 0,
    },
    CatalogBuffRow {
        id: 74,
        name: "Weapon Imbue Fire",
        flags: 0,
    },
    CatalogBuffRow {
        id: 75,
        name: "Weapon Imbue Gold",
        flags: 0,
    },
    CatalogBuffRow {
        id: 76,
        name: "Weapon Imbue Ichor",
        flags: 0,
    },
    CatalogBuffRow {
        id: 77,
        name: "Weapon Imbue Nanites",
        flags: 0,
    },
    CatalogBuffRow {
        id: 78,
        name: "Weapon Imbue Confetti",
        flags: 0,
    },
    CatalogBuffRow {
        id: 79,
        name: "Weapon Imbue Poison",
        flags: 0,
    },
    CatalogBuffRow {
        id: 80,
        name: "Blackout",
        flags: 3,
    },
    CatalogBuffRow {
        id: 81,
        name: "Pet Spider",
        flags: 36,
    },
    CatalogBuffRow {
        id: 82,
        name: "Squashling",
        flags: 36,
    },
    CatalogBuffRow {
        id: 83,
        name: "Ravens",
        flags: 4,
    },
    CatalogBuffRow {
        id: 84,
        name: "Black Cat",
        flags: 32,
    },
    CatalogBuffRow {
        id: 85,
        name: "Cursed Sapling",
        flags: 32,
    },
    CatalogBuffRow {
        id: 86,
        name: "Water Candle",
        flags: 1,
    },
    CatalogBuffRow {
        id: 87,
        name: "Campfire",
        flags: 3,
    },
    CatalogBuffRow {
        id: 88,
        name: "Chaos State",
        flags: 3,
    },
    CatalogBuffRow {
        id: 89,
        name: "Heart Lamp",
        flags: 3,
    },
    CatalogBuffRow {
        id: 90,
        name: "Rudolph",
        flags: 0,
    },
    CatalogBuffRow {
        id: 91,
        name: "Puppy",
        flags: 32,
    },
    CatalogBuffRow {
        id: 92,
        name: "Baby Grinch",
        flags: 32,
    },
    CatalogBuffRow {
        id: 93,
        name: "Ammo Box",
        flags: 6,
    },
    CatalogBuffRow {
        id: 94,
        name: "Mana Sickness",
        flags: 3,
    },
    CatalogBuffRow {
        id: 95,
        name: "Beetle Endurance1",
        flags: 6,
    },
    CatalogBuffRow {
        id: 96,
        name: "Beetle Endurance2",
        flags: 6,
    },
    CatalogBuffRow {
        id: 97,
        name: "Beetle Endurance3",
        flags: 6,
    },
    CatalogBuffRow {
        id: 98,
        name: "Beetle Might1",
        flags: 6,
    },
    CatalogBuffRow {
        id: 99,
        name: "Beetle Might2",
        flags: 6,
    },
    CatalogBuffRow {
        id: 100,
        name: "Beetle Might3",
        flags: 6,
    },
    CatalogBuffRow {
        id: 101,
        name: "Fairy Red",
        flags: 20,
    },
    CatalogBuffRow {
        id: 102,
        name: "Fairy Green",
        flags: 20,
    },
    CatalogBuffRow {
        id: 103,
        name: "Wet",
        flags: 11,
    },
    CatalogBuffRow {
        id: 104,
        name: "Mining",
        flags: 0,
    },
    CatalogBuffRow {
        id: 105,
        name: "Heartreach",
        flags: 0,
    },
    CatalogBuffRow {
        id: 106,
        name: "Calm",
        flags: 0,
    },
    CatalogBuffRow {
        id: 107,
        name: "Builder",
        flags: 0,
    },
    CatalogBuffRow {
        id: 108,
        name: "Titan",
        flags: 0,
    },
    CatalogBuffRow {
        id: 109,
        name: "Flipper",
        flags: 0,
    },
    CatalogBuffRow {
        id: 110,
        name: "Summoning",
        flags: 0,
    },
    CatalogBuffRow {
        id: 111,
        name: "Dangersense",
        flags: 0,
    },
    CatalogBuffRow {
        id: 112,
        name: "Ammo Reservation",
        flags: 0,
    },
    CatalogBuffRow {
        id: 113,
        name: "Lifeforce",
        flags: 0,
    },
    CatalogBuffRow {
        id: 114,
        name: "Endurance",
        flags: 0,
    },
    CatalogBuffRow {
        id: 115,
        name: "Rage",
        flags: 0,
    },
    CatalogBuffRow {
        id: 116,
        name: "Inferno",
        flags: 0,
    },
    CatalogBuffRow {
        id: 117,
        name: "Wrath",
        flags: 0,
    },
    CatalogBuffRow {
        id: 118,
        name: "Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 119,
        name: "Lovestruck",
        flags: 11,
    },
    CatalogBuffRow {
        id: 120,
        name: "Stinky",
        flags: 11,
    },
    CatalogBuffRow {
        id: 121,
        name: "Fishing",
        flags: 0,
    },
    CatalogBuffRow {
        id: 122,
        name: "Sonar",
        flags: 0,
    },
    CatalogBuffRow {
        id: 123,
        name: "Crate",
        flags: 0,
    },
    CatalogBuffRow {
        id: 124,
        name: "Warmth",
        flags: 0,
    },
    CatalogBuffRow {
        id: 125,
        name: "Hornet Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 126,
        name: "Imp Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 127,
        name: "Zephyr Fish",
        flags: 32,
    },
    CatalogBuffRow {
        id: 128,
        name: "Bunny Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 129,
        name: "Pigron Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 130,
        name: "Slime Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 131,
        name: "Turtle Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 132,
        name: "Bee Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 133,
        name: "Spider Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 134,
        name: "Twin Eyes Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 135,
        name: "Pirate Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 136,
        name: "Mini Minotaur",
        flags: 36,
    },
    CatalogBuffRow {
        id: 137,
        name: "Slimed",
        flags: 11,
    },
    CatalogBuffRow {
        id: 138,
        name: "Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 139,
        name: "Sharknado Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 140,
        name: "UFO Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 141,
        name: "UFO Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 142,
        name: "Drill Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 143,
        name: "Scutlix Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 144,
        name: "Electrified",
        flags: 3,
    },
    CatalogBuffRow {
        id: 145,
        name: "Moon Leech",
        flags: 1,
    },
    CatalogBuffRow {
        id: 146,
        name: "Sunflower",
        flags: 3,
    },
    CatalogBuffRow {
        id: 147,
        name: "Monster Banner",
        flags: 3,
    },
    CatalogBuffRow {
        id: 148,
        name: "Rabies",
        flags: 1,
    },
    CatalogBuffRow {
        id: 149,
        name: "Webbed",
        flags: 1,
    },
    CatalogBuffRow {
        id: 150,
        name: "Bewitched",
        flags: 6,
    },
    CatalogBuffRow {
        id: 151,
        name: "Soul Drain",
        flags: 0,
    },
    CatalogBuffRow {
        id: 152,
        name: "Magic Lantern",
        flags: 16,
    },
    CatalogBuffRow {
        id: 153,
        name: "Shadow Flame",
        flags: 1,
    },
    CatalogBuffRow {
        id: 154,
        name: "Baby Face Monster",
        flags: 32,
    },
    CatalogBuffRow {
        id: 155,
        name: "Crimson Heart",
        flags: 16,
    },
    CatalogBuffRow {
        id: 156,
        name: "Stoned",
        flags: 1,
    },
    CatalogBuffRow {
        id: 157,
        name: "Peace Candle",
        flags: 1,
    },
    CatalogBuffRow {
        id: 158,
        name: "Star In Bottle",
        flags: 3,
    },
    CatalogBuffRow {
        id: 159,
        name: "Sharpened",
        flags: 6,
    },
    CatalogBuffRow {
        id: 160,
        name: "Dazed",
        flags: 1,
    },
    CatalogBuffRow {
        id: 161,
        name: "Deadly Sphere",
        flags: 6,
    },
    CatalogBuffRow {
        id: 162,
        name: "Unicorn Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 163,
        name: "Obstructed",
        flags: 7,
    },
    CatalogBuffRow {
        id: 164,
        name: "Vortex Debuff",
        flags: 3,
    },
    CatalogBuffRow {
        id: 165,
        name: "Dryads Ward",
        flags: 4,
    },
    CatalogBuffRow {
        id: 166,
        name: "Minecart Mech",
        flags: 0,
    },
    CatalogBuffRow {
        id: 167,
        name: "Minecart Mech Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 168,
        name: "Cute Fishron Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 169,
        name: "Bone Javelin",
        flags: 1,
    },
    CatalogBuffRow {
        id: 170,
        name: "Solar Shield1",
        flags: 6,
    },
    CatalogBuffRow {
        id: 171,
        name: "Solar Shield2",
        flags: 6,
    },
    CatalogBuffRow {
        id: 172,
        name: "Solar Shield3",
        flags: 6,
    },
    CatalogBuffRow {
        id: 173,
        name: "Nebula Up Life1",
        flags: 0,
    },
    CatalogBuffRow {
        id: 174,
        name: "Nebula Up Life2",
        flags: 0,
    },
    CatalogBuffRow {
        id: 175,
        name: "Nebula Up Life3",
        flags: 0,
    },
    CatalogBuffRow {
        id: 176,
        name: "Nebula Up Mana1",
        flags: 0,
    },
    CatalogBuffRow {
        id: 177,
        name: "Nebula Up Mana2",
        flags: 0,
    },
    CatalogBuffRow {
        id: 178,
        name: "Nebula Up Mana3",
        flags: 0,
    },
    CatalogBuffRow {
        id: 179,
        name: "Nebula Up Dmg1",
        flags: 0,
    },
    CatalogBuffRow {
        id: 180,
        name: "Nebula Up Dmg2",
        flags: 0,
    },
    CatalogBuffRow {
        id: 181,
        name: "Nebula Up Dmg3",
        flags: 0,
    },
    CatalogBuffRow {
        id: 182,
        name: "Stardust Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 183,
        name: "Stardust Minion Bleed",
        flags: 1,
    },
    CatalogBuffRow {
        id: 184,
        name: "Minecart Wood",
        flags: 0,
    },
    CatalogBuffRow {
        id: 185,
        name: "Minecart Wood Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 186,
        name: "Dryads Ward Debuff",
        flags: 5,
    },
    CatalogBuffRow {
        id: 187,
        name: "Stardust Guardian Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 188,
        name: "Stardust Dragon Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 189,
        name: "Daybreak",
        flags: 1,
    },
    CatalogBuffRow {
        id: 190,
        name: "Suspicious Tentacle",
        flags: 16,
    },
    CatalogBuffRow {
        id: 191,
        name: "Companion Cube",
        flags: 32,
    },
    CatalogBuffRow {
        id: 192,
        name: "Sugar Rush",
        flags: 0,
    },
    CatalogBuffRow {
        id: 193,
        name: "Basilisk Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 194,
        name: "Wind Pushed",
        flags: 3,
    },
    CatalogBuffRow {
        id: 195,
        name: "Withered Armor",
        flags: 3,
    },
    CatalogBuffRow {
        id: 196,
        name: "Withered Weapon",
        flags: 3,
    },
    CatalogBuffRow {
        id: 197,
        name: "Ogre Spit",
        flags: 3,
    },
    CatalogBuffRow {
        id: 198,
        name: "Parry Damage Buff",
        flags: 2,
    },
    CatalogBuffRow {
        id: 199,
        name: "No Building",
        flags: 7,
    },
    CatalogBuffRow {
        id: 200,
        name: "Pet DD2 Gato",
        flags: 36,
    },
    CatalogBuffRow {
        id: 201,
        name: "Pet DD2 Ghost",
        flags: 20,
    },
    CatalogBuffRow {
        id: 202,
        name: "Pet DD2 Dragon",
        flags: 36,
    },
    CatalogBuffRow {
        id: 203,
        name: "Betsys Curse",
        flags: 1,
    },
    CatalogBuffRow {
        id: 204,
        name: "Oiled",
        flags: 1,
    },
    CatalogBuffRow {
        id: 205,
        name: "Ballista Panic",
        flags: 2,
    },
    CatalogBuffRow {
        id: 206,
        name: "Well Fed2",
        flags: 0,
    },
    CatalogBuffRow {
        id: 207,
        name: "Well Fed3",
        flags: 0,
    },
    CatalogBuffRow {
        id: 208,
        name: "Desert Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 209,
        name: "Desert Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 210,
        name: "Fish Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 211,
        name: "Fish Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 212,
        name: "Golf Cart Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 213,
        name: "Bat Of Light",
        flags: 6,
    },
    CatalogBuffRow {
        id: 214,
        name: "Vampire Frog",
        flags: 6,
    },
    CatalogBuffRow {
        id: 215,
        name: "Cat Bast",
        flags: 3,
    },
    CatalogBuffRow {
        id: 216,
        name: "Baby Bird",
        flags: 4,
    },
    CatalogBuffRow {
        id: 217,
        name: "Upbeat Star",
        flags: 36,
    },
    CatalogBuffRow {
        id: 218,
        name: "Sugar Glider",
        flags: 32,
    },
    CatalogBuffRow {
        id: 219,
        name: "Shark Pup",
        flags: 36,
    },
    CatalogBuffRow {
        id: 220,
        name: "Bee Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 221,
        name: "Bee Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 222,
        name: "Ladybug Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 223,
        name: "Ladybug Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 224,
        name: "Pigron Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 225,
        name: "Pigron Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 226,
        name: "Sunflower Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 227,
        name: "Sunflower Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 228,
        name: "Hell Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 229,
        name: "Hell Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 230,
        name: "Witch Broom",
        flags: 0,
    },
    CatalogBuffRow {
        id: 231,
        name: "Shroom Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 232,
        name: "Shroom Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 233,
        name: "Amethyst Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 234,
        name: "Amethyst Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 235,
        name: "Topaz Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 236,
        name: "Topaz Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 237,
        name: "Sapphire Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 238,
        name: "Sapphire Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 239,
        name: "Emerald Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 240,
        name: "Emerald Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 241,
        name: "Ruby Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 242,
        name: "Ruby Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 243,
        name: "Diamond Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 244,
        name: "Diamond Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 245,
        name: "Amber Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 246,
        name: "Amber Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 247,
        name: "Beetle Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 248,
        name: "Beetle Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 249,
        name: "Meowmere Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 250,
        name: "Meowmere Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 251,
        name: "Party Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 252,
        name: "Party Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 253,
        name: "Pirate Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 254,
        name: "Pirate Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 255,
        name: "Steampunk Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 256,
        name: "Steampunk Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 257,
        name: "Lucky",
        flags: 0,
    },
    CatalogBuffRow {
        id: 258,
        name: "Lil Harpy",
        flags: 36,
    },
    CatalogBuffRow {
        id: 259,
        name: "Fennec Fox",
        flags: 36,
    },
    CatalogBuffRow {
        id: 260,
        name: "Glittery Butterfly",
        flags: 36,
    },
    CatalogBuffRow {
        id: 261,
        name: "Baby Imp",
        flags: 36,
    },
    CatalogBuffRow {
        id: 262,
        name: "Baby Red Panda",
        flags: 36,
    },
    CatalogBuffRow {
        id: 263,
        name: "Storm Tiger",
        flags: 6,
    },
    CatalogBuffRow {
        id: 264,
        name: "Plantero",
        flags: 36,
    },
    CatalogBuffRow {
        id: 265,
        name: "Flamingo",
        flags: 0,
    },
    CatalogBuffRow {
        id: 266,
        name: "Dynamite Kitten",
        flags: 36,
    },
    CatalogBuffRow {
        id: 267,
        name: "Baby Werewolf",
        flags: 36,
    },
    CatalogBuffRow {
        id: 268,
        name: "Shadow Mimic",
        flags: 36,
    },
    CatalogBuffRow {
        id: 269,
        name: "Coffin Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 270,
        name: "Coffin Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 271,
        name: "Smolstar",
        flags: 6,
    },
    CatalogBuffRow {
        id: 272,
        name: "Digging Mole Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 273,
        name: "Digging Mole Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 274,
        name: "Volt Bunny",
        flags: 36,
    },
    CatalogBuffRow {
        id: 275,
        name: "Painted Horse Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 276,
        name: "Majestic Horse Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 277,
        name: "Dark Horse Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 278,
        name: "Pogo Stick Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 279,
        name: "Pirate Ship Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 280,
        name: "Spooky Wood Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 281,
        name: "Santank Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 282,
        name: "Wall Of Flesh Goat Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 283,
        name: "Dark Mage Book Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 284,
        name: "King Slime Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 285,
        name: "Eye Of Cthulhu Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 286,
        name: "Eater Of Worlds Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 287,
        name: "Brain Of Cthulhu Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 288,
        name: "Skeletron Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 289,
        name: "Queen Bee Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 290,
        name: "Destroyer Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 291,
        name: "Twins Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 292,
        name: "Skeletron Prime Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 293,
        name: "Plantera Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 294,
        name: "Golem Pet",
        flags: 20,
    },
    CatalogBuffRow {
        id: 295,
        name: "Duke Fishron Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 296,
        name: "Lunatic Cultist Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 297,
        name: "Moon Lord Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 298,
        name: "Fairy Queen Pet",
        flags: 20,
    },
    CatalogBuffRow {
        id: 299,
        name: "Pumpking Pet",
        flags: 20,
    },
    CatalogBuffRow {
        id: 300,
        name: "Everscream Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 301,
        name: "Ice Queen Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 302,
        name: "Martian Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 303,
        name: "DD2 Ogre Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 304,
        name: "DD2 Betsy Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 305,
        name: "Lava Shark Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 306,
        name: "Titanium Storm",
        flags: 0,
    },
    CatalogBuffRow {
        id: 307,
        name: "Bland Whip Enemy Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 308,
        name: "Sword Whip Player Buff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 309,
        name: "Sword Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 310,
        name: "Scythe Whip Enemy Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 311,
        name: "Scythe Whip Player Buff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 312,
        name: "Cool Whip Player Buff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 313,
        name: "Flame Whip Enemy Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 314,
        name: "Thorn Whip Player Buff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 315,
        name: "Thorn Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 316,
        name: "Rainbow Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 317,
        name: "Queen Slime Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 318,
        name: "Queen Slime Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 319,
        name: "Mace Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 320,
        name: "Gel Balloon Buff",
        flags: 11,
    },
    CatalogBuffRow {
        id: 321,
        name: "Brain Of Confusion Buff",
        flags: 3,
    },
    CatalogBuffRow {
        id: 322,
        name: "Empress Blade",
        flags: 6,
    },
    CatalogBuffRow {
        id: 323,
        name: "On Fire3",
        flags: 9,
    },
    CatalogBuffRow {
        id: 324,
        name: "Frostburn2",
        flags: 9,
    },
    CatalogBuffRow {
        id: 325,
        name: "Flinx Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 326,
        name: "Bone Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 327,
        name: "Bernie Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 328,
        name: "Glommer Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 329,
        name: "Deerclops Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 330,
        name: "Pig Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 331,
        name: "Chester Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 332,
        name: "Neutral Hunger",
        flags: 1,
    },
    CatalogBuffRow {
        id: 333,
        name: "Hunger",
        flags: 1,
    },
    CatalogBuffRow {
        id: 334,
        name: "Starving",
        flags: 5,
    },
    CatalogBuffRow {
        id: 335,
        name: "Abigail Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 336,
        name: "Hearty Meal",
        flags: 0,
    },
    CatalogBuffRow {
        id: 337,
        name: "Tentacle Spike",
        flags: 0,
    },
    CatalogBuffRow {
        id: 338,
        name: "Fart Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 339,
        name: "Fart Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 340,
        name: "Cool Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 341,
        name: "Dual Slime Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 342,
        name: "Wolf Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 343,
        name: "Biome Sight",
        flags: 0,
    },
    CatalogBuffRow {
        id: 344,
        name: "Blood Butcherer",
        flags: 1,
    },
    CatalogBuffRow {
        id: 345,
        name: "Junimo Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 346,
        name: "Terra Fart Minecart",
        flags: 0,
    },
    CatalogBuffRow {
        id: 347,
        name: "Terra Fart Minecart Legacy Unused",
        flags: 0,
    },
    CatalogBuffRow {
        id: 348,
        name: "War Table",
        flags: 6,
    },
    CatalogBuffRow {
        id: 349,
        name: "Blue Chicken Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 350,
        name: "Shadow Candle",
        flags: 1,
    },
    CatalogBuffRow {
        id: 351,
        name: "Spiffo",
        flags: 36,
    },
    CatalogBuffRow {
        id: 352,
        name: "Caveling Gardener",
        flags: 36,
    },
    CatalogBuffRow {
        id: 353,
        name: "Shimmer",
        flags: 7,
    },
    CatalogBuffRow {
        id: 354,
        name: "Dirtiest Block",
        flags: 36,
    },
    CatalogBuffRow {
        id: 355,
        name: "Dead Cells Mushroom Boi Minion",
        flags: 6,
    },
    CatalogBuffRow {
        id: 356,
        name: "Dead Cells Swarm Biter",
        flags: 36,
    },
    CatalogBuffRow {
        id: 357,
        name: "Cob Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 358,
        name: "Corrupt Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 359,
        name: "Crimson Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 360,
        name: "Meteor Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 361,
        name: "Flower Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 362,
        name: "Eel Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 363,
        name: "Constellation Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 364,
        name: "Moon Lord Whip NPC Debuff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 365,
        name: "Cob Whip Player Buff",
        flags: 0,
    },
    CatalogBuffRow {
        id: 366,
        name: "Dead Cells Potion Station",
        flags: 6,
    },
    CatalogBuffRow {
        id: 367,
        name: "Flower Whip NPC Debuff Proc",
        flags: 0,
    },
    CatalogBuffRow {
        id: 368,
        name: "Moon Lord Whip NPC Debuff Proc",
        flags: 0,
    },
    CatalogBuffRow {
        id: 369,
        name: "Meteor Whip NPC Debuff Proc",
        flags: 0,
    },
    CatalogBuffRow {
        id: 370,
        name: "Velociraptor Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 371,
        name: "Pufferfish",
        flags: 36,
    },
    CatalogBuffRow {
        id: 372,
        name: "Axe Fairy Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 373,
        name: "Boulder Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 374,
        name: "Rat Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 375,
        name: "Hemorrhage",
        flags: 0,
    },
    CatalogBuffRow {
        id: 376,
        name: "Torch God Potion",
        flags: 0,
    },
    CatalogBuffRow {
        id: 377,
        name: "Bat Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 378,
        name: "Roller Skates Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 379,
        name: "Roller Skates Green Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 380,
        name: "Roller Skates White Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 381,
        name: "Roller Skates Pink Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 382,
        name: "Rainbow Boulder Pet",
        flags: 36,
    },
    CatalogBuffRow {
        id: 383,
        name: "Kite",
        flags: 0,
    },
    CatalogBuffRow {
        id: 384,
        name: "Pixie Mount",
        flags: 0,
    },
    CatalogBuffRow {
        id: 385,
        name: "Palworld Minion Cattiva",
        flags: 6,
    },
    CatalogBuffRow {
        id: 386,
        name: "Palworld Minion Foxsparks",
        flags: 6,
    },
    CatalogBuffRow {
        id: 387,
        name: "Palworld Pet Chillet",
        flags: 0,
    },
    CatalogBuffRow {
        id: 388,
        name: "Palworld Pet Chillet Ignis",
        flags: 0,
    },
];

/// Looks up a canonical Terraria 1.4.5.0 buff row by `BuffID`.
#[inline]
pub fn lookup_catalog_buff(id: u16) -> Option<&'static CatalogBuffRow> {
    BUFF_CATALOG
        .binary_search_by_key(&id, |r| r.id)
        .ok()
        .map(|i| &BUFF_CATALOG[i])
}
