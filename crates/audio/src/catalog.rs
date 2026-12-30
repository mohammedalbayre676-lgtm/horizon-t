//! Complete Terraria 1.4.5.0 audio ID catalog (all 104 `MusicID`s and all 70 `SoundID`s).

/// Metadata row describing a canonical Terraria 1.4.5.0 `MusicID` and its XWB wave-bank index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogMusicRow {
    /// Canonical 1-based Terraria `MusicID`.
    pub id: u16,
    /// Human-readable track name.
    pub name: &'static str,
    /// 0-based entry index inside retail `Wave Bank.xwb`.
    pub xwb_index: u16,
}

/// Metadata row describing a canonical Terraria 1.4.5.0 `SoundID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogSoundRow {
    /// Canonical 0-based Terraria `SoundID`.
    pub id: u16,
    /// Human-readable sound effect category name.
    pub name: &'static str,
}

/// Total number of canonical Terraria 1.4.5.0 music tracks in [`MUSIC_CATALOG`].
pub const TERRARIA_MUSIC_CATALOG_LEN: usize = 104;
/// Total number of canonical Terraria 1.4.5.0 sound effects in [`SOUND_CATALOG`].
pub const TERRARIA_SOUND_CATALOG_LEN: usize = 70;

/// Sorted static table of all 104 canonical Terraria 1.4.5.0 `MusicID`s.
pub const MUSIC_CATALOG: &[CatalogMusicRow] = &[
    CatalogMusicRow {
        id: 1,
        name: "Overworld Day",
        xwb_index: 0,
    },
    CatalogMusicRow {
        id: 2,
        name: "Eerie",
        xwb_index: 1,
    },
    CatalogMusicRow {
        id: 3,
        name: "Overworld Night",
        xwb_index: 2,
    },
    CatalogMusicRow {
        id: 4,
        name: "Underground",
        xwb_index: 3,
    },
    CatalogMusicRow {
        id: 5,
        name: "Boss1",
        xwb_index: 4,
    },
    CatalogMusicRow {
        id: 6,
        name: "Title Classic",
        xwb_index: 5,
    },
    CatalogMusicRow {
        id: 7,
        name: "Jungle Day",
        xwb_index: 6,
    },
    CatalogMusicRow {
        id: 8,
        name: "Corruption",
        xwb_index: 7,
    },
    CatalogMusicRow {
        id: 9,
        name: "Hallow",
        xwb_index: 8,
    },
    CatalogMusicRow {
        id: 10,
        name: "Underground Corruption",
        xwb_index: 9,
    },
    CatalogMusicRow {
        id: 11,
        name: "Underground Hallow",
        xwb_index: 10,
    },
    CatalogMusicRow {
        id: 12,
        name: "Boss2",
        xwb_index: 11,
    },
    CatalogMusicRow {
        id: 13,
        name: "Boss3",
        xwb_index: 12,
    },
    CatalogMusicRow {
        id: 14,
        name: "Snow",
        xwb_index: 13,
    },
    CatalogMusicRow {
        id: 15,
        name: "Space Night",
        xwb_index: 14,
    },
    CatalogMusicRow {
        id: 16,
        name: "Crimson",
        xwb_index: 15,
    },
    CatalogMusicRow {
        id: 17,
        name: "Golem",
        xwb_index: 16,
    },
    CatalogMusicRow {
        id: 18,
        name: "Overworld Day Alt",
        xwb_index: 17,
    },
    CatalogMusicRow {
        id: 19,
        name: "Rain",
        xwb_index: 18,
    },
    CatalogMusicRow {
        id: 20,
        name: "Ice",
        xwb_index: 19,
    },
    CatalogMusicRow {
        id: 21,
        name: "Desert",
        xwb_index: 20,
    },
    CatalogMusicRow {
        id: 22,
        name: "Ocean Day",
        xwb_index: 21,
    },
    CatalogMusicRow {
        id: 23,
        name: "Dungeon",
        xwb_index: 22,
    },
    CatalogMusicRow {
        id: 24,
        name: "Plantera",
        xwb_index: 23,
    },
    CatalogMusicRow {
        id: 25,
        name: "Boss5",
        xwb_index: 24,
    },
    CatalogMusicRow {
        id: 26,
        name: "Temple",
        xwb_index: 25,
    },
    CatalogMusicRow {
        id: 27,
        name: "Eclipse",
        xwb_index: 26,
    },
    CatalogMusicRow {
        id: 28,
        name: "Rain Ambience",
        xwb_index: 27,
    },
    CatalogMusicRow {
        id: 29,
        name: "Mushroom",
        xwb_index: 28,
    },
    CatalogMusicRow {
        id: 30,
        name: "Pumpkin Moon",
        xwb_index: 29,
    },
    CatalogMusicRow {
        id: 31,
        name: "Underground Alt",
        xwb_index: 30,
    },
    CatalogMusicRow {
        id: 32,
        name: "Frost Moon",
        xwb_index: 31,
    },
    CatalogMusicRow {
        id: 33,
        name: "Underground Crimson",
        xwb_index: 32,
    },
    CatalogMusicRow {
        id: 34,
        name: "Lunar Pillars",
        xwb_index: 33,
    },
    CatalogMusicRow {
        id: 35,
        name: "Pirate Invasion",
        xwb_index: 34,
    },
    CatalogMusicRow {
        id: 36,
        name: "Underworld",
        xwb_index: 35,
    },
    CatalogMusicRow {
        id: 37,
        name: "Martian Madness",
        xwb_index: 36,
    },
    CatalogMusicRow {
        id: 38,
        name: "Moon Lord",
        xwb_index: 37,
    },
    CatalogMusicRow {
        id: 39,
        name: "Goblin Army",
        xwb_index: 38,
    },
    CatalogMusicRow {
        id: 40,
        name: "Sandstorm",
        xwb_index: 39,
    },
    CatalogMusicRow {
        id: 41,
        name: "Old Ones Army",
        xwb_index: 40,
    },
    CatalogMusicRow {
        id: 42,
        name: "Space Day",
        xwb_index: 41,
    },
    CatalogMusicRow {
        id: 43,
        name: "Ocean Night",
        xwb_index: 42,
    },
    CatalogMusicRow {
        id: 44,
        name: "Windy Day",
        xwb_index: 43,
    },
    CatalogMusicRow {
        id: 45,
        name: "Wind Ambience",
        xwb_index: 44,
    },
    CatalogMusicRow {
        id: 46,
        name: "Town Day",
        xwb_index: 45,
    },
    CatalogMusicRow {
        id: 47,
        name: "Town Night",
        xwb_index: 46,
    },
    CatalogMusicRow {
        id: 48,
        name: "Slime Rain",
        xwb_index: 47,
    },
    CatalogMusicRow {
        id: 49,
        name: "Overworld Day Remix",
        xwb_index: 48,
    },
    CatalogMusicRow {
        id: 50,
        name: "Title Journeys Beginning With Intro",
        xwb_index: 49,
    },
    CatalogMusicRow {
        id: 51,
        name: "Title Journeys Beginning",
        xwb_index: 50,
    },
    CatalogMusicRow {
        id: 52,
        name: "Storm",
        xwb_index: 51,
    },
    CatalogMusicRow {
        id: 53,
        name: "Graveyard",
        xwb_index: 52,
    },
    CatalogMusicRow {
        id: 54,
        name: "Underground Jungle",
        xwb_index: 53,
    },
    CatalogMusicRow {
        id: 55,
        name: "Jungle Night",
        xwb_index: 54,
    },
    CatalogMusicRow {
        id: 56,
        name: "Queen Slime",
        xwb_index: 55,
    },
    CatalogMusicRow {
        id: 57,
        name: "Empress Of Light",
        xwb_index: 56,
    },
    CatalogMusicRow {
        id: 58,
        name: "Duke Fishron",
        xwb_index: 57,
    },
    CatalogMusicRow {
        id: 59,
        name: "Morning Rain",
        xwb_index: 58,
    },
    CatalogMusicRow {
        id: 60,
        name: "Title Alt",
        xwb_index: 59,
    },
    CatalogMusicRow {
        id: 61,
        name: "Underground Desert",
        xwb_index: 60,
    },
    CatalogMusicRow {
        id: 62,
        name: "Otherworld Rain",
        xwb_index: 61,
    },
    CatalogMusicRow {
        id: 63,
        name: "Otherworldd Day",
        xwb_index: 62,
    },
    CatalogMusicRow {
        id: 64,
        name: "Otherworld Night",
        xwb_index: 63,
    },
    CatalogMusicRow {
        id: 65,
        name: "Otherworld Underground",
        xwb_index: 64,
    },
    CatalogMusicRow {
        id: 66,
        name: "Otherworld Desert",
        xwb_index: 65,
    },
    CatalogMusicRow {
        id: 67,
        name: "Otherworld Ocean",
        xwb_index: 66,
    },
    CatalogMusicRow {
        id: 68,
        name: "Otherworld Mushroom",
        xwb_index: 67,
    },
    CatalogMusicRow {
        id: 69,
        name: "Otherworld Dungeon",
        xwb_index: 68,
    },
    CatalogMusicRow {
        id: 70,
        name: "Otherworld Space",
        xwb_index: 69,
    },
    CatalogMusicRow {
        id: 71,
        name: "Otherworld Underworld",
        xwb_index: 70,
    },
    CatalogMusicRow {
        id: 72,
        name: "Otherworld Snow",
        xwb_index: 71,
    },
    CatalogMusicRow {
        id: 73,
        name: "Otherworld Corruption",
        xwb_index: 72,
    },
    CatalogMusicRow {
        id: 74,
        name: "Otherworld Underground Corruption",
        xwb_index: 73,
    },
    CatalogMusicRow {
        id: 75,
        name: "Otherworld Crimson",
        xwb_index: 74,
    },
    CatalogMusicRow {
        id: 76,
        name: "Otherworld Underground Crimson",
        xwb_index: 75,
    },
    CatalogMusicRow {
        id: 77,
        name: "Otherworld Ice",
        xwb_index: 76,
    },
    CatalogMusicRow {
        id: 78,
        name: "Otherworld Underground Hallow",
        xwb_index: 77,
    },
    CatalogMusicRow {
        id: 79,
        name: "Otherworld Eerie",
        xwb_index: 78,
    },
    CatalogMusicRow {
        id: 80,
        name: "Otherworld Boss2",
        xwb_index: 79,
    },
    CatalogMusicRow {
        id: 81,
        name: "Otherworld Boss1",
        xwb_index: 80,
    },
    CatalogMusicRow {
        id: 82,
        name: "Otherworld Invasion",
        xwb_index: 81,
    },
    CatalogMusicRow {
        id: 83,
        name: "Otherworld Lunar Pillars",
        xwb_index: 82,
    },
    CatalogMusicRow {
        id: 84,
        name: "Otherworld Moon Lord",
        xwb_index: 83,
    },
    CatalogMusicRow {
        id: 85,
        name: "Otherworld Plantera",
        xwb_index: 84,
    },
    CatalogMusicRow {
        id: 86,
        name: "Otherworld Jungle",
        xwb_index: 85,
    },
    CatalogMusicRow {
        id: 87,
        name: "Otherworld Wall Of Flesh",
        xwb_index: 86,
    },
    CatalogMusicRow {
        id: 88,
        name: "Otherworld Hallow",
        xwb_index: 87,
    },
    CatalogMusicRow {
        id: 89,
        name: "Journeys End",
        xwb_index: 88,
    },
    CatalogMusicRow {
        id: 90,
        name: "Deerclops",
        xwb_index: 89,
    },
    CatalogMusicRow {
        id: 91,
        name: "Aether",
        xwb_index: 90,
    },
    CatalogMusicRow {
        id: 92,
        name: "Destroyer",
        xwb_index: 91,
    },
    CatalogMusicRow {
        id: 93,
        name: "King Slime",
        xwb_index: 92,
    },
    CatalogMusicRow {
        id: 94,
        name: "Lunatic Cultist",
        xwb_index: 93,
    },
    CatalogMusicRow {
        id: 95,
        name: "Queen Bee Alt",
        xwb_index: 94,
    },
    CatalogMusicRow {
        id: 96,
        name: "Queen Bee",
        xwb_index: 95,
    },
    CatalogMusicRow {
        id: 97,
        name: "Twins",
        xwb_index: 96,
    },
    CatalogMusicRow {
        id: 98,
        name: "Skeletron Prime",
        xwb_index: 97,
    },
    CatalogMusicRow {
        id: 99,
        name: "Eater Of Worlds",
        xwb_index: 98,
    },
    CatalogMusicRow {
        id: 100,
        name: "Torch God Vocals",
        xwb_index: 99,
    },
    CatalogMusicRow {
        id: 101,
        name: "Torch God Instrumental",
        xwb_index: 100,
    },
    CatalogMusicRow {
        id: 102,
        name: "Rainbow Boulder Start",
        xwb_index: 101,
    },
    CatalogMusicRow {
        id: 103,
        name: "Rainbow Boulder Loop",
        xwb_index: 102,
    },
    CatalogMusicRow {
        id: 104,
        name: "Skeletron",
        xwb_index: 103,
    },
];

/// Sorted static table of all 70 canonical Terraria 1.4.5.0 `SoundID`s.
pub const SOUND_CATALOG: &[CatalogSoundRow] = &[
    CatalogSoundRow { id: 0, name: "Dig" },
    CatalogSoundRow {
        id: 1,
        name: "Player Hit",
    },
    CatalogSoundRow {
        id: 2,
        name: "Item",
    },
    CatalogSoundRow {
        id: 3,
        name: "NPC Hit",
    },
    CatalogSoundRow {
        id: 4,
        name: "NPC Killed",
    },
    CatalogSoundRow {
        id: 5,
        name: "Player Killed",
    },
    CatalogSoundRow {
        id: 6,
        name: "Grass",
    },
    CatalogSoundRow {
        id: 7,
        name: "Grab",
    },
    CatalogSoundRow {
        id: 8,
        name: "Door Open",
    },
    CatalogSoundRow {
        id: 9,
        name: "Door Closed",
    },
    CatalogSoundRow {
        id: 10,
        name: "Menu Open",
    },
    CatalogSoundRow {
        id: 11,
        name: "Menu Close",
    },
    CatalogSoundRow {
        id: 12,
        name: "Menu Tick",
    },
    CatalogSoundRow {
        id: 13,
        name: "Shatter",
    },
    CatalogSoundRow {
        id: 14,
        name: "Zombie Moan",
    },
    CatalogSoundRow {
        id: 15,
        name: "Roar",
    },
    CatalogSoundRow {
        id: 16,
        name: "Double Jump",
    },
    CatalogSoundRow {
        id: 17,
        name: "Run",
    },
    CatalogSoundRow {
        id: 18,
        name: "Coins",
    },
    CatalogSoundRow {
        id: 19,
        name: "Splash",
    },
    CatalogSoundRow {
        id: 20,
        name: "Female Hit",
    },
    CatalogSoundRow {
        id: 21,
        name: "Tink",
    },
    CatalogSoundRow {
        id: 22,
        name: "Unlock",
    },
    CatalogSoundRow {
        id: 23,
        name: "Drown",
    },
    CatalogSoundRow {
        id: 24,
        name: "Chat",
    },
    CatalogSoundRow {
        id: 25,
        name: "Max Mana",
    },
    CatalogSoundRow {
        id: 26,
        name: "Mummy",
    },
    CatalogSoundRow {
        id: 27,
        name: "Pixie",
    },
    CatalogSoundRow {
        id: 28,
        name: "Mech",
    },
    CatalogSoundRow {
        id: 29,
        name: "Zombie",
    },
    CatalogSoundRow {
        id: 30,
        name: "Duck",
    },
    CatalogSoundRow {
        id: 31,
        name: "Frog",
    },
    CatalogSoundRow {
        id: 32,
        name: "Bird",
    },
    CatalogSoundRow {
        id: 33,
        name: "Critter",
    },
    CatalogSoundRow {
        id: 34,
        name: "Waterfall",
    },
    CatalogSoundRow {
        id: 35,
        name: "Lavafall",
    },
    CatalogSoundRow {
        id: 36,
        name: "Force Roar",
    },
    CatalogSoundRow {
        id: 37,
        name: "Meowmere",
    },
    CatalogSoundRow {
        id: 38,
        name: "Coin Pickup",
    },
    CatalogSoundRow {
        id: 39,
        name: "Drip",
    },
    CatalogSoundRow {
        id: 40,
        name: "Camera",
    },
    CatalogSoundRow {
        id: 41,
        name: "Moon Lord",
    },
    CatalogSoundRow {
        id: 42,
        name: "Trackable",
    },
    CatalogSoundRow {
        id: 43,
        name: "Thunder",
    },
    CatalogSoundRow {
        id: 44,
        name: "Seagull",
    },
    CatalogSoundRow {
        id: 45,
        name: "Dolphin",
    },
    CatalogSoundRow {
        id: 46,
        name: "Owl",
    },
    CatalogSoundRow {
        id: 47,
        name: "Guitar C",
    },
    CatalogSoundRow {
        id: 48,
        name: "Guitar D",
    },
    CatalogSoundRow {
        id: 49,
        name: "Guitar Em",
    },
    CatalogSoundRow {
        id: 50,
        name: "Guitar G",
    },
    CatalogSoundRow {
        id: 51,
        name: "Guitar Bm",
    },
    CatalogSoundRow {
        id: 52,
        name: "Guitar Am",
    },
    CatalogSoundRow {
        id: 53,
        name: "Drum Hi Hat",
    },
    CatalogSoundRow {
        id: 54,
        name: "Drum Tom High",
    },
    CatalogSoundRow {
        id: 55,
        name: "Drum Tom Low",
    },
    CatalogSoundRow {
        id: 56,
        name: "Drum Tom Mid",
    },
    CatalogSoundRow {
        id: 57,
        name: "Drum Closed Hi Hat",
    },
    CatalogSoundRow {
        id: 58,
        name: "Drum Cymbal1",
    },
    CatalogSoundRow {
        id: 59,
        name: "Drum Cymbal2",
    },
    CatalogSoundRow {
        id: 60,
        name: "Drum Kick",
    },
    CatalogSoundRow {
        id: 61,
        name: "Drum Tama Snare",
    },
    CatalogSoundRow {
        id: 62,
        name: "Drum Floor Tom",
    },
    CatalogSoundRow {
        id: 63,
        name: "Research",
    },
    CatalogSoundRow {
        id: 64,
        name: "Research Complete",
    },
    CatalogSoundRow {
        id: 65,
        name: "Queen Slime",
    },
    CatalogSoundRow {
        id: 66,
        name: "Clown",
    },
    CatalogSoundRow {
        id: 67,
        name: "Cockatiel",
    },
    CatalogSoundRow {
        id: 68,
        name: "Macaw",
    },
    CatalogSoundRow {
        id: 69,
        name: "Toucan",
    },
];

/// Looks up a canonical Terraria 1.4.5.0 music track row by `MusicID`.
#[inline]
pub fn lookup_catalog_music(id: u16) -> Option<&'static CatalogMusicRow> {
    MUSIC_CATALOG
        .binary_search_by_key(&id, |r| r.id)
        .ok()
        .map(|i| &MUSIC_CATALOG[i])
}

/// Looks up a canonical Terraria 1.4.5.0 sound effect row by `SoundID`.
#[inline]
pub fn lookup_catalog_sound(id: u16) -> Option<&'static CatalogSoundRow> {
    SOUND_CATALOG
        .binary_search_by_key(&id, |r| r.id)
        .ok()
        .map(|i| &SOUND_CATALOG[i])
}
