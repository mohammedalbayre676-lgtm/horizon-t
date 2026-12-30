//! Music track selector and standalone synthesized chiptune/ambient playback.

use std::f32::consts::TAU;

use crate::sound::encode_wav_pcm16;

/// Sample rate used by the standalone music synthesizer (matches the audio mixer).
pub const MUSIC_SAMPLE_RATE: u32 = 22_050;

/// Duration of crossfade transitions between music tracks, in seconds.
const CROSSFADE_SECONDS: f32 = 0.35;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MusicTrack {
    OverworldDay = 1,
    Eerie = 2,
    Night = 3,
    Underground = 4,
    Boss1 = 5,
    Title = 6,
    Jungle = 7,
    Corruption = 8,
    TheHallow = 9,
    UndergroundCorruption = 10,
    UndergroundHallow = 11,
    Boss2 = 12,
    Boss3 = 13,
    Snow = 14,
    Space = 15,
    Crimson = 16,
    Boss4 = 17,
    AltOverworldDay = 18,
    Rain = 19,
    Ice = 20,
    Desert = 21,
    Ocean = 22,
    Dungeon = 23,
    Plantera = 24,
    Boss5 = 25,
    Temple = 26,
    Eclipse = 27,
    Mushroom = 29,
    PumpkinMoon = 30,
    FrostMoon = 32,
    UndergroundCrimson = 33,
    LunarBoss = 34,
    PirateInvasion = 35,
    Underworld = 36,
    MartianMadness = 37,
    MoonLord = 38,
    GoblinInvasion = 39,
    Sandstorm = 40,
    OldOnesArmy = 41,
    SpaceDay = 42,
    OceanNight = 43,
    WindyDay = 44,
    TownDay = 46,
    TownNight = 47,
    SlimeRain = 48,
    JourneysEnd = 50,
    Graveyard = 52,
    UndergroundJungle = 54,
    EmpressOfLight = 57,
    QueenSlime = 58,
    UndergroundDesert = 61,
    Deerclops = 90,
    Aether = 91,
}

impl MusicTrack {
    #[allow(non_upper_case_globals)]
    pub const QueenBee: Self = Self::Boss5;
    #[allow(non_upper_case_globals)]
    pub const Hallow: Self = Self::TheHallow;
    #[allow(non_upper_case_globals)]
    pub const Hell: Self = Self::Underworld;

    /// All distinct music track variants supported by the standalone synthesizer.
    pub const ALL: &'static [Self] = &[
        Self::OverworldDay,
        Self::Eerie,
        Self::Night,
        Self::Underground,
        Self::Boss1,
        Self::Title,
        Self::Jungle,
        Self::Corruption,
        Self::TheHallow,
        Self::UndergroundCorruption,
        Self::UndergroundHallow,
        Self::Boss2,
        Self::Boss3,
        Self::Snow,
        Self::Space,
        Self::Crimson,
        Self::Boss4,
        Self::AltOverworldDay,
        Self::Rain,
        Self::Ice,
        Self::Desert,
        Self::Ocean,
        Self::Dungeon,
        Self::Plantera,
        Self::Boss5,
        Self::Temple,
        Self::Eclipse,
        Self::Mushroom,
        Self::PumpkinMoon,
        Self::FrostMoon,
        Self::UndergroundCrimson,
        Self::LunarBoss,
        Self::PirateInvasion,
        Self::Underworld,
        Self::MartianMadness,
        Self::MoonLord,
        Self::GoblinInvasion,
        Self::Sandstorm,
        Self::OldOnesArmy,
        Self::SpaceDay,
        Self::OceanNight,
        Self::WindyDay,
        Self::TownDay,
        Self::TownNight,
        Self::SlimeRain,
        Self::JourneysEnd,
        Self::Graveyard,
        Self::UndergroundJungle,
        Self::EmpressOfLight,
        Self::QueenSlime,
        Self::UndergroundDesert,
        Self::Deerclops,
        Self::Aether,
    ];

    #[inline]
    pub const fn id(self) -> u32 {
        self as u32
    }

    /// Resolves a Terraria `MusicID` numeric identifier to its `MusicTrack` variant.
    pub const fn from_id(id: u32) -> Option<Self> {
        match id {
            1 => Some(Self::OverworldDay),
            2 => Some(Self::Eerie),
            3 => Some(Self::Night),
            4 => Some(Self::Underground),
            5 => Some(Self::Boss1),
            6 => Some(Self::Title),
            7 => Some(Self::Jungle),
            8 => Some(Self::Corruption),
            9 => Some(Self::TheHallow),
            10 => Some(Self::UndergroundCorruption),
            11 => Some(Self::UndergroundHallow),
            12 => Some(Self::Boss2),
            13 => Some(Self::Boss3),
            14 => Some(Self::Snow),
            15 => Some(Self::Space),
            16 => Some(Self::Crimson),
            17 => Some(Self::Boss4),
            18 => Some(Self::AltOverworldDay),
            19 => Some(Self::Rain),
            20 => Some(Self::Ice),
            21 => Some(Self::Desert),
            22 => Some(Self::Ocean),
            23 => Some(Self::Dungeon),
            24 => Some(Self::Plantera),
            25 => Some(Self::Boss5),
            26 => Some(Self::Temple),
            27 => Some(Self::Eclipse),
            29 => Some(Self::Mushroom),
            30 => Some(Self::PumpkinMoon),
            32 => Some(Self::FrostMoon),
            33 => Some(Self::UndergroundCrimson),
            34 => Some(Self::LunarBoss),
            35 => Some(Self::PirateInvasion),
            36 => Some(Self::Underworld),
            37 => Some(Self::MartianMadness),
            38 => Some(Self::MoonLord),
            39 => Some(Self::GoblinInvasion),
            40 => Some(Self::Sandstorm),
            41 => Some(Self::OldOnesArmy),
            42 => Some(Self::SpaceDay),
            43 => Some(Self::OceanNight),
            44 => Some(Self::WindyDay),
            46 => Some(Self::TownDay),
            47 => Some(Self::TownNight),
            48 => Some(Self::SlimeRain),
            50 => Some(Self::JourneysEnd),
            52 => Some(Self::Graveyard),
            54 => Some(Self::UndergroundJungle),
            57 => Some(Self::EmpressOfLight),
            58 => Some(Self::QueenSlime),
            61 => Some(Self::UndergroundDesert),
            90 => Some(Self::Deerclops),
            91 => Some(Self::Aether),
            _ => None,
        }
    }

    /// Maps any of the 104 canonical Terraria 1.4.5.0 `MusicID`s (`1..=104`) to its exact
    /// [`MusicTrack`] or closest standalone synthesized equivalent (routing Boss, Event,
    /// Town, Ambient, and Otherworld tracks cleanly).
    pub const fn from_terraria_music_id(music_id: u16) -> Self {
        match music_id {
            1 => Self::OverworldDay,
            2 => Self::Eerie,
            3 => Self::Night,
            4 => Self::Underground,
            5 => Self::Boss1,
            6 => Self::Title,
            7 => Self::Jungle,
            8 => Self::Corruption,
            9 => Self::TheHallow,
            10 => Self::UndergroundCorruption,
            11 => Self::UndergroundHallow,
            12 => Self::Boss2,
            13 => Self::Boss3,
            14 => Self::Snow,
            15 => Self::Space,
            16 => Self::Crimson,
            17 => Self::Boss4,
            18 => Self::AltOverworldDay,
            19 => Self::Rain,
            20 => Self::Ice,
            21 => Self::Desert,
            22 => Self::Ocean,
            23 => Self::Dungeon,
            24 => Self::Plantera,
            25 => Self::Boss5,
            26 => Self::Temple,
            27 => Self::Eclipse,
            28 => Self::Rain, // Rain Ambience
            29 => Self::Mushroom,
            30 => Self::PumpkinMoon,
            31 => Self::Underground, // Underground Alt
            32 => Self::FrostMoon,
            33 => Self::UndergroundCrimson,
            34 => Self::LunarBoss,
            35 => Self::PirateInvasion,
            36 => Self::Underworld,
            37 => Self::MartianMadness,
            38 => Self::MoonLord,
            39 => Self::GoblinInvasion,
            40 => Self::Sandstorm,
            41 => Self::OldOnesArmy,
            42 => Self::SpaceDay,
            43 => Self::OceanNight,
            44 => Self::WindyDay,
            45 => Self::WindyDay, // Wind Ambience
            46 => Self::TownDay,
            47 => Self::TownNight,
            48 => Self::SlimeRain,
            49 => Self::AltOverworldDay,  // Overworld Day Remix
            50 | 51 => Self::JourneysEnd, // Journey's Beginning (With Intro / Loop)
            52 => Self::Rain,             // Storm
            53 => Self::Graveyard,
            54 => Self::UndergroundJungle,
            55 => Self::Jungle, // Jungle Night
            56 => Self::QueenSlime,
            57 => Self::EmpressOfLight,
            58 => Self::Boss2, // Duke Fishron
            59 => Self::Rain,  // Morning Rain
            60 => Self::Title, // Title Alt
            61 => Self::UndergroundDesert,
            // Otherworld soundtrack routing (62..=88)
            62 => Self::Rain,
            63 => Self::AltOverworldDay,
            64 => Self::Night,
            65 => Self::Underground,
            66 => Self::Desert,
            67 => Self::Ocean,
            68 => Self::Mushroom,
            69 => Self::Dungeon,
            70 => Self::Space,
            71 => Self::Underworld,
            72 => Self::Snow,
            73 => Self::Corruption,
            74 => Self::UndergroundCorruption,
            75 => Self::Crimson,
            76 => Self::UndergroundCrimson,
            77 => Self::Ice,
            78 => Self::UndergroundHallow,
            79 => Self::Eerie,
            80 => Self::Boss2,
            81 => Self::Boss1,
            82 => Self::GoblinInvasion, // Otherworld Invasion
            83 => Self::LunarBoss,
            84 => Self::MoonLord,
            85 => Self::Plantera,
            86 => Self::Jungle,
            87 => Self::Boss2, // Otherworld Wall of Flesh
            88 => Self::TheHallow,
            // Terraria 1.4.0..1.4.5.0 additions (89..=104)
            89 => Self::JourneysEnd,
            90 => Self::Deerclops,
            91 => Self::Aether,
            92 => Self::Boss3,            // Destroyer
            93 => Self::Boss1,            // King Slime
            94 => Self::Boss4,            // Lunatic Cultist
            95 | 96 => Self::Boss5,       // Queen Bee Alt / Queen Bee
            97 => Self::Boss2,            // Twins
            98 => Self::Boss1,            // Skeletron Prime
            99 => Self::Boss1,            // Eater of Worlds
            100 | 101 => Self::Boss3,     // Torch God Vocals / Instrumental
            102 | 103 => Self::SlimeRain, // Rainbow Boulder Start / Loop
            104 => Self::Boss1,           // Skeletron
            _ => Self::OverworldDay,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum WaveShape {
    Sine,
    Triangle,
    SoftSquare,
    WarmSaw,
    Bell,
}

#[derive(Debug, Clone, Copy)]
struct TrackPattern {
    bpm: f32,
    lead: [u8; 16],
    harmony: [u8; 16],
    bass: [u8; 16],
    lead_wave: WaveShape,
    harmony_wave: WaveShape,
    bass_wave: WaveShape,
    percussive: bool,
    stereo_width: f32,
}

fn midi_to_hz(note: u8) -> f32 {
    440.0 * 2.0_f32.powf((f32::from(note) - 69.0) / 12.0)
}

#[inline]
fn sample_wave(shape: WaveShape, phase: f32) -> f32 {
    let frac = phase.fract();
    let angle = frac * TAU;
    match shape {
        WaveShape::Sine => angle.sin(),
        WaveShape::Triangle => {
            if frac < 0.25 {
                4.0 * frac
            } else if frac < 0.75 {
                2.0 - 4.0 * frac
            } else {
                4.0 * frac - 4.0
            }
        }
        WaveShape::SoftSquare => {
            // Band-softened square wave (fundamental + odd harmonics) for warm retro timbre.
            0.78 * angle.sin() + 0.26 * (3.0 * angle).sin() + 0.12 * (5.0 * angle).sin()
        }
        WaveShape::WarmSaw => {
            0.65 * angle.sin() - 0.32 * (2.0 * angle).sin() + 0.20 * (3.0 * angle).sin()
                - 0.12 * (4.0 * angle).sin()
        }
        WaveShape::Bell => {
            // Crisp FM-like crystalline chime.
            let modulator = 0.35 * (2.0 * angle).sin();
            0.75 * (angle + modulator).sin() + 0.25 * (3.0 * angle).sin()
        }
    }
}

fn track_pattern(track: MusicTrack) -> TrackPattern {
    match track {
        MusicTrack::Title => TrackPattern {
            bpm: 108.0,
            lead: [
                60, 64, 67, 72, 71, 67, 64, 67, 69, 72, 76, 74, 72, 67, 64, 62,
            ],
            harmony: [55, 0, 60, 0, 59, 0, 62, 0, 57, 0, 60, 0, 55, 0, 59, 0],
            bass: [48, 48, 0, 48, 43, 43, 0, 43, 45, 45, 0, 45, 43, 43, 47, 43],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.30,
        },
        MusicTrack::OverworldDay => TrackPattern {
            bpm: 116.0,
            lead: [
                67, 71, 74, 76, 74, 71, 69, 67, 69, 71, 74, 79, 76, 74, 71, 69,
            ],
            harmony: [62, 67, 0, 67, 62, 66, 0, 62, 64, 67, 0, 71, 67, 66, 62, 0],
            bass: [43, 0, 50, 0, 47, 0, 50, 0, 48, 0, 52, 0, 50, 0, 45, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Triangle,
            percussive: false,
            stereo_width: 0.28,
        },
        MusicTrack::Night => TrackPattern {
            bpm: 80.0,
            lead: [69, 0, 72, 71, 69, 0, 64, 0, 65, 0, 69, 67, 64, 0, 62, 0],
            harmony: [
                57, 60, 64, 60, 57, 60, 64, 60, 53, 57, 60, 57, 52, 55, 59, 55,
            ],
            bass: [45, 0, 0, 45, 40, 0, 0, 40, 41, 0, 0, 41, 40, 0, 43, 0],
            lead_wave: WaveShape::Sine,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.35,
        },
        MusicTrack::Eerie => TrackPattern {
            bpm: 76.0,
            lead: [62, 0, 66, 0, 68, 66, 0, 62, 60, 0, 66, 0, 70, 0, 64, 0],
            harmony: [50, 56, 0, 54, 50, 0, 56, 0, 48, 54, 0, 56, 52, 0, 50, 0],
            bass: [38, 0, 0, 44, 38, 0, 0, 0, 36, 0, 0, 42, 38, 0, 0, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.40,
        },
        MusicTrack::Underground => TrackPattern {
            bpm: 90.0,
            lead: [62, 65, 69, 0, 67, 65, 62, 0, 60, 62, 65, 69, 72, 69, 65, 0],
            harmony: [50, 57, 0, 53, 55, 0, 50, 57, 48, 55, 0, 53, 50, 57, 0, 50],
            bass: [38, 0, 38, 0, 45, 0, 38, 0, 36, 0, 43, 0, 38, 0, 41, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.32,
        },
        MusicTrack::Jungle => TrackPattern {
            bpm: 124.0,
            lead: [
                64, 67, 71, 69, 71, 74, 71, 67, 64, 69, 71, 76, 74, 71, 67, 69,
            ],
            harmony: [59, 0, 64, 62, 0, 67, 64, 0, 57, 0, 64, 67, 0, 64, 62, 59],
            bass: [40, 40, 47, 0, 43, 0, 47, 45, 40, 40, 45, 0, 43, 45, 47, 0],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.32,
        },
        MusicTrack::UndergroundJungle => TrackPattern {
            bpm: 106.0,
            lead: [
                59, 62, 66, 64, 66, 71, 69, 66, 62, 66, 69, 71, 66, 64, 62, 59,
            ],
            harmony: [54, 0, 59, 0, 57, 0, 62, 0, 54, 59, 0, 61, 57, 0, 54, 0],
            bass: [35, 35, 42, 0, 38, 0, 42, 40, 35, 0, 42, 40, 38, 0, 37, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: true,
            stereo_width: 0.35,
        },
        MusicTrack::Corruption => TrackPattern {
            bpm: 98.0,
            lead: [
                61, 62, 66, 61, 60, 61, 64, 61, 61, 62, 67, 66, 64, 62, 61, 59,
            ],
            harmony: [54, 55, 0, 54, 53, 54, 0, 54, 54, 55, 0, 57, 55, 0, 54, 0],
            bass: [
                42, 42, 43, 42, 40, 42, 43, 42, 42, 42, 45, 43, 42, 40, 42, 39,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::WarmSaw,
            percussive: false,
            stereo_width: 0.30,
        },
        MusicTrack::UndergroundCorruption => TrackPattern {
            bpm: 92.0,
            lead: [
                56, 57, 61, 56, 55, 56, 60, 56, 56, 61, 62, 61, 57, 56, 54, 56,
            ],
            harmony: [49, 0, 54, 49, 48, 0, 53, 49, 49, 54, 0, 56, 54, 0, 49, 0],
            bass: [37, 37, 0, 38, 37, 37, 0, 35, 37, 37, 0, 40, 38, 37, 35, 37],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.34,
        },
        MusicTrack::TheHallow => TrackPattern {
            bpm: 118.0,
            lead: [
                63, 67, 70, 74, 75, 74, 70, 67, 68, 72, 75, 79, 77, 75, 72, 70,
            ],
            harmony: [
                58, 63, 67, 63, 58, 62, 65, 62, 60, 63, 68, 63, 58, 62, 67, 62,
            ],
            bass: [51, 0, 55, 0, 50, 0, 53, 0, 48, 0, 51, 0, 46, 0, 50, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.38,
        },
        MusicTrack::UndergroundHallow => TrackPattern {
            bpm: 106.0,
            lead: [
                70, 74, 77, 81, 79, 77, 74, 70, 72, 75, 79, 82, 81, 79, 75, 74,
            ],
            harmony: [
                58, 62, 65, 70, 58, 62, 65, 70, 60, 63, 67, 72, 62, 65, 69, 74,
            ],
            bass: [46, 0, 53, 0, 46, 0, 50, 0, 48, 0, 55, 0, 50, 0, 53, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Triangle,
            percussive: false,
            stereo_width: 0.42,
        },
        MusicTrack::Crimson => TrackPattern {
            bpm: 96.0,
            lead: [
                63, 64, 67, 63, 62, 63, 66, 63, 63, 67, 68, 67, 64, 63, 62, 60,
            ],
            harmony: [51, 57, 0, 55, 51, 56, 0, 54, 51, 57, 0, 58, 56, 0, 51, 0],
            bass: [
                39, 39, 45, 39, 38, 39, 44, 39, 39, 39, 46, 45, 42, 39, 38, 39,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.30,
        },
        MusicTrack::UndergroundCrimson => TrackPattern {
            bpm: 88.0,
            lead: [
                56, 59, 62, 56, 55, 56, 61, 56, 56, 62, 63, 61, 59, 56, 55, 54,
            ],
            harmony: [44, 50, 0, 49, 44, 0, 50, 47, 44, 50, 0, 51, 49, 0, 44, 0],
            bass: [32, 32, 0, 38, 32, 32, 0, 37, 32, 32, 0, 39, 38, 35, 32, 0],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.34,
        },
        MusicTrack::Underworld => TrackPattern {
            bpm: 84.0,
            lead: [
                60, 61, 64, 67, 68, 67, 64, 61, 60, 64, 67, 72, 68, 67, 64, 61,
            ],
            harmony: [
                48, 52, 55, 52, 49, 52, 56, 52, 48, 52, 55, 60, 56, 55, 52, 49,
            ],
            bass: [
                36, 36, 37, 36, 36, 36, 40, 37, 36, 36, 43, 41, 40, 37, 36, 35,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::WarmSaw,
            percussive: false,
            stereo_width: 0.28,
        },
        MusicTrack::Graveyard => TrackPattern {
            bpm: 68.0,
            lead: [64, 0, 67, 66, 64, 0, 62, 0, 60, 0, 64, 62, 59, 0, 57, 0],
            harmony: [
                52, 55, 59, 55, 52, 55, 59, 55, 48, 52, 55, 52, 47, 50, 54, 50,
            ],
            bass: [40, 0, 0, 40, 38, 0, 0, 38, 36, 0, 0, 36, 35, 0, 38, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.36,
        },
        MusicTrack::Boss1 => TrackPattern {
            bpm: 152.0,
            lead: [
                64, 67, 71, 76, 74, 71, 69, 67, 64, 67, 72, 76, 75, 71, 69, 66,
            ],
            harmony: [
                52, 59, 64, 59, 55, 59, 62, 59, 52, 60, 64, 60, 54, 59, 63, 59,
            ],
            bass: [
                40, 40, 47, 40, 43, 43, 47, 43, 48, 48, 52, 48, 47, 47, 51, 47,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.26,
        },
        MusicTrack::Boss2 => TrackPattern {
            bpm: 160.0,
            lead: [
                69, 72, 76, 75, 76, 79, 76, 72, 69, 71, 72, 76, 81, 79, 76, 74,
            ],
            harmony: [
                57, 64, 69, 64, 56, 64, 68, 64, 57, 60, 64, 69, 62, 65, 69, 65,
            ],
            bass: [
                45, 45, 52, 45, 44, 44, 52, 44, 45, 45, 48, 45, 47, 47, 50, 47,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.25,
        },
        MusicTrack::Boss3 => TrackPattern {
            bpm: 156.0,
            lead: [
                62, 65, 69, 74, 72, 69, 67, 65, 62, 65, 70, 74, 73, 69, 67, 64,
            ],
            harmony: [
                50, 57, 62, 57, 53, 57, 60, 57, 50, 58, 62, 58, 52, 57, 61, 57,
            ],
            bass: [
                38, 38, 45, 38, 41, 41, 45, 41, 46, 46, 50, 46, 45, 45, 49, 45,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.26,
        },
        MusicTrack::Boss5 => TrackPattern {
            bpm: 166.0,
            lead: [
                66, 69, 73, 72, 73, 78, 75, 73, 66, 68, 69, 73, 76, 73, 71, 69,
            ],
            harmony: [
                54, 61, 66, 61, 56, 61, 66, 61, 54, 57, 61, 66, 59, 62, 66, 61,
            ],
            bass: [
                42, 42, 49, 42, 45, 45, 49, 45, 42, 42, 47, 45, 44, 44, 49, 42,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.30,
        },
        MusicTrack::GoblinInvasion => TrackPattern {
            bpm: 144.0,
            lead: [
                67, 70, 74, 70, 72, 74, 77, 74, 67, 70, 75, 74, 72, 70, 69, 67,
            ],
            harmony: [
                55, 62, 67, 62, 58, 62, 65, 62, 55, 63, 67, 63, 57, 62, 66, 62,
            ],
            bass: [
                43, 43, 50, 43, 46, 46, 50, 46, 48, 48, 51, 48, 50, 50, 45, 43,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.28,
        },
        MusicTrack::SlimeRain => TrackPattern {
            bpm: 132.0,
            lead: [72, 0, 76, 79, 76, 0, 72, 74, 76, 0, 79, 84, 79, 76, 74, 72],
            harmony: [
                60, 64, 67, 64, 60, 64, 67, 64, 65, 69, 72, 69, 67, 71, 74, 71,
            ],
            bass: [48, 0, 55, 0, 48, 0, 52, 0, 53, 0, 57, 0, 55, 0, 50, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.30,
        },
        MusicTrack::Deerclops => TrackPattern {
            bpm: 134.0,
            lead: [
                60, 63, 67, 72, 71, 67, 63, 62, 60, 63, 68, 72, 70, 68, 67, 63,
            ],
            harmony: [
                48, 55, 60, 55, 50, 55, 59, 55, 48, 56, 60, 56, 51, 55, 58, 55,
            ],
            bass: [
                36, 36, 43, 36, 38, 38, 43, 38, 44, 44, 48, 44, 43, 43, 47, 43,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.34,
        },
        MusicTrack::Snow => TrackPattern {
            bpm: 102.0,
            lead: [
                72, 76, 79, 76, 74, 71, 67, 71, 72, 74, 76, 81, 79, 76, 74, 72,
            ],
            harmony: [60, 0, 67, 0, 59, 0, 62, 0, 60, 0, 64, 0, 59, 0, 67, 0],
            bass: [48, 0, 55, 0, 47, 0, 50, 0, 45, 0, 52, 0, 43, 0, 50, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Triangle,
            percussive: false,
            stereo_width: 0.36,
        },
        MusicTrack::Space => TrackPattern {
            bpm: 74.0,
            lead: [74, 0, 81, 0, 79, 76, 0, 74, 72, 0, 79, 0, 76, 74, 0, 69],
            harmony: [62, 69, 0, 67, 62, 0, 69, 64, 60, 67, 0, 64, 62, 0, 69, 0],
            bass: [38, 0, 0, 45, 43, 0, 0, 40, 36, 0, 0, 43, 38, 0, 0, 45],
            lead_wave: WaveShape::Sine,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.46,
        },
        MusicTrack::Boss4 => TrackPattern {
            bpm: 158.0,
            lead: [
                67, 70, 74, 77, 75, 74, 70, 69, 67, 72, 74, 79, 77, 75, 74, 70,
            ],
            harmony: [
                55, 62, 67, 62, 58, 62, 65, 62, 55, 63, 67, 63, 57, 62, 66, 62,
            ],
            bass: [
                43, 43, 50, 43, 46, 46, 50, 46, 48, 48, 51, 48, 45, 45, 50, 45,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.28,
        },
        MusicTrack::AltOverworldDay => TrackPattern {
            bpm: 114.0,
            lead: [
                65, 69, 72, 74, 72, 69, 67, 65, 67, 69, 72, 77, 74, 72, 69, 67,
            ],
            harmony: [60, 65, 0, 65, 60, 64, 0, 60, 62, 65, 0, 69, 65, 64, 60, 0],
            bass: [41, 0, 48, 0, 45, 0, 48, 0, 46, 0, 50, 0, 48, 0, 43, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.30,
        },
        MusicTrack::Rain => TrackPattern {
            bpm: 94.0,
            lead: [64, 67, 71, 69, 67, 64, 62, 0, 64, 69, 71, 74, 71, 67, 64, 0],
            harmony: [
                55, 59, 62, 59, 55, 59, 62, 59, 57, 60, 64, 60, 55, 59, 62, 59,
            ],
            bass: [40, 0, 47, 0, 43, 0, 47, 0, 45, 0, 48, 0, 43, 0, 47, 0],
            lead_wave: WaveShape::Sine,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.38,
        },
        MusicTrack::Ice => TrackPattern {
            bpm: 100.0,
            lead: [
                75, 72, 79, 75, 74, 70, 77, 74, 72, 68, 75, 72, 70, 67, 74, 70,
            ],
            harmony: [63, 0, 70, 67, 62, 0, 69, 65, 60, 0, 67, 63, 58, 0, 65, 62],
            bass: [48, 0, 55, 0, 46, 0, 53, 0, 44, 0, 51, 0, 43, 0, 50, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.42,
        },
        MusicTrack::Desert => TrackPattern {
            bpm: 112.0,
            lead: [
                62, 63, 66, 69, 70, 69, 66, 63, 62, 66, 69, 74, 70, 69, 66, 62,
            ],
            harmony: [50, 57, 0, 54, 58, 57, 0, 51, 50, 57, 0, 62, 58, 0, 54, 0],
            bass: [38, 38, 45, 0, 39, 38, 45, 0, 38, 38, 46, 45, 38, 0, 45, 39],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.30,
        },
        MusicTrack::Ocean => TrackPattern {
            bpm: 96.0,
            lead: [
                69, 73, 76, 74, 73, 69, 66, 69, 71, 74, 78, 76, 74, 73, 71, 69,
            ],
            harmony: [
                57, 61, 64, 61, 57, 61, 64, 61, 59, 62, 66, 62, 61, 64, 68, 64,
            ],
            bass: [45, 0, 52, 0, 45, 0, 49, 0, 47, 0, 54, 0, 49, 0, 52, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.40,
        },
        MusicTrack::Dungeon => TrackPattern {
            bpm: 108.0,
            lead: [
                60, 63, 66, 67, 66, 63, 60, 59, 60, 63, 68, 67, 66, 63, 62, 59,
            ],
            harmony: [
                48, 55, 54, 51, 48, 55, 54, 47, 48, 56, 55, 51, 50, 55, 53, 47,
            ],
            bass: [
                36, 36, 42, 43, 36, 36, 42, 35, 36, 36, 44, 43, 38, 38, 43, 35,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.32,
        },
        MusicTrack::Plantera => TrackPattern {
            bpm: 174.0,
            lead: [
                64, 67, 70, 71, 74, 71, 70, 67, 64, 71, 74, 76, 75, 74, 71, 67,
            ],
            harmony: [
                52, 59, 62, 59, 55, 62, 64, 62, 52, 59, 64, 62, 54, 59, 63, 59,
            ],
            bass: [
                40, 40, 43, 46, 47, 47, 46, 43, 40, 40, 47, 50, 49, 47, 45, 43,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.28,
        },
        MusicTrack::Temple => TrackPattern {
            bpm: 118.0,
            lead: [
                58, 61, 65, 66, 65, 61, 58, 57, 58, 63, 65, 70, 68, 65, 63, 61,
            ],
            harmony: [46, 0, 53, 54, 46, 0, 53, 45, 46, 51, 0, 58, 56, 0, 53, 49],
            bass: [
                34, 34, 41, 34, 34, 34, 42, 33, 34, 34, 41, 39, 34, 41, 39, 37,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.30,
        },
        MusicTrack::Eclipse => TrackPattern {
            bpm: 138.0,
            lead: [
                61, 64, 67, 70, 67, 64, 61, 60, 61, 67, 70, 73, 72, 70, 67, 64,
            ],
            harmony: [
                49, 55, 58, 55, 49, 55, 58, 48, 49, 56, 61, 58, 55, 58, 61, 55,
            ],
            bass: [
                37, 37, 43, 37, 37, 40, 43, 36, 37, 37, 44, 43, 40, 37, 36, 37,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.32,
        },
        MusicTrack::Mushroom => TrackPattern {
            bpm: 122.0,
            lead: [
                66, 70, 73, 78, 75, 73, 70, 68, 66, 71, 75, 78, 80, 78, 75, 73,
            ],
            harmony: [54, 61, 0, 66, 59, 63, 0, 61, 54, 61, 0, 68, 63, 0, 61, 58],
            bass: [42, 0, 49, 46, 47, 0, 51, 47, 42, 0, 49, 51, 44, 0, 49, 46],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.40,
        },
        MusicTrack::PumpkinMoon => TrackPattern {
            bpm: 148.0,
            lead: [
                62, 65, 69, 68, 69, 73, 74, 69, 65, 68, 69, 74, 77, 76, 73, 69,
            ],
            harmony: [
                50, 57, 61, 57, 50, 57, 62, 57, 53, 57, 60, 57, 52, 57, 61, 57,
            ],
            bass: [
                38, 38, 45, 38, 38, 38, 46, 45, 41, 41, 45, 41, 40, 40, 45, 37,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.31,
        },
        MusicTrack::FrostMoon => TrackPattern {
            bpm: 154.0,
            lead: [
                71, 74, 78, 83, 81, 78, 76, 74, 71, 74, 79, 83, 82, 78, 76, 73,
            ],
            harmony: [
                59, 66, 71, 66, 62, 66, 69, 66, 59, 67, 71, 67, 61, 66, 70, 66,
            ],
            bass: [
                47, 47, 54, 47, 50, 50, 54, 50, 43, 43, 50, 43, 42, 42, 49, 42,
            ],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.35,
        },
        MusicTrack::LunarBoss => TrackPattern {
            bpm: 146.0,
            lead: [
                63, 66, 70, 75, 73, 70, 68, 66, 63, 68, 70, 77, 75, 73, 70, 67,
            ],
            harmony: [
                51, 58, 63, 58, 54, 58, 61, 58, 51, 59, 63, 59, 53, 58, 62, 58,
            ],
            bass: [
                39, 39, 46, 39, 42, 42, 46, 42, 44, 44, 47, 44, 41, 41, 46, 41,
            ],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.38,
        },
        MusicTrack::PirateInvasion => TrackPattern {
            bpm: 142.0,
            lead: [
                69, 72, 74, 76, 74, 72, 69, 67, 69, 72, 76, 79, 76, 74, 72, 69,
            ],
            harmony: [
                57, 64, 60, 64, 55, 62, 59, 62, 57, 64, 60, 67, 62, 65, 64, 59,
            ],
            bass: [
                45, 52, 45, 52, 43, 50, 43, 50, 45, 52, 48, 55, 50, 47, 45, 43,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.28,
        },
        MusicTrack::MartianMadness => TrackPattern {
            bpm: 150.0,
            lead: [
                72, 75, 78, 75, 79, 82, 79, 75, 72, 76, 79, 84, 82, 78, 75, 73,
            ],
            harmony: [
                60, 66, 63, 66, 60, 67, 63, 67, 60, 64, 67, 72, 66, 63, 60, 61,
            ],
            bass: [
                48, 48, 54, 48, 48, 48, 55, 51, 48, 48, 52, 55, 54, 51, 48, 49,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.40,
        },
        MusicTrack::MoonLord => TrackPattern {
            bpm: 164.0,
            lead: [
                60, 63, 67, 72, 73, 72, 67, 63, 60, 65, 67, 75, 73, 72, 71, 67,
            ],
            harmony: [
                48, 55, 60, 55, 49, 55, 61, 55, 48, 56, 60, 56, 47, 55, 59, 55,
            ],
            bass: [
                36, 36, 43, 36, 37, 37, 43, 37, 36, 36, 44, 43, 35, 35, 43, 35,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.42,
        },
        MusicTrack::Sandstorm => TrackPattern {
            bpm: 136.0,
            lead: [
                64, 65, 68, 71, 72, 71, 68, 65, 64, 68, 71, 76, 72, 71, 68, 64,
            ],
            harmony: [
                52, 59, 56, 59, 53, 60, 56, 60, 52, 59, 64, 59, 53, 56, 59, 52,
            ],
            bass: [
                40, 40, 47, 41, 40, 40, 48, 47, 40, 40, 47, 52, 48, 47, 44, 41,
            ],
            lead_wave: WaveShape::WarmSaw,
            harmony_wave: WaveShape::SoftSquare,
            bass_wave: WaveShape::WarmSaw,
            percussive: true,
            stereo_width: 0.34,
        },
        MusicTrack::OldOnesArmy => TrackPattern {
            bpm: 140.0,
            lead: [
                65, 69, 72, 77, 76, 72, 69, 67, 65, 70, 74, 77, 79, 77, 74, 72,
            ],
            harmony: [
                53, 60, 65, 60, 55, 60, 64, 60, 53, 58, 62, 58, 55, 60, 65, 60,
            ],
            bass: [
                41, 41, 48, 41, 43, 43, 48, 43, 46, 46, 50, 46, 48, 48, 43, 41,
            ],
            lead_wave: WaveShape::SoftSquare,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::Triangle,
            percussive: true,
            stereo_width: 0.29,
        },
        MusicTrack::SpaceDay => TrackPattern {
            bpm: 86.0,
            lead: [76, 0, 83, 81, 79, 0, 76, 74, 76, 0, 81, 83, 86, 0, 83, 79],
            harmony: [64, 71, 0, 69, 67, 0, 71, 64, 64, 69, 0, 71, 67, 0, 71, 64],
            bass: [40, 0, 47, 0, 43, 0, 50, 0, 45, 0, 52, 0, 43, 0, 47, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.45,
        },
        MusicTrack::OceanNight => TrackPattern {
            bpm: 72.0,
            lead: [66, 0, 70, 73, 71, 0, 66, 0, 68, 0, 71, 75, 73, 0, 70, 0],
            harmony: [
                54, 58, 61, 58, 54, 58, 61, 58, 56, 59, 63, 59, 54, 58, 61, 58,
            ],
            bass: [42, 0, 0, 49, 42, 0, 0, 46, 44, 0, 0, 51, 42, 0, 0, 49],
            lead_wave: WaveShape::Sine,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.44,
        },
        MusicTrack::WindyDay => TrackPattern {
            bpm: 120.0,
            lead: [
                74, 78, 81, 78, 76, 74, 71, 74, 76, 78, 81, 86, 83, 81, 78, 76,
            ],
            harmony: [62, 66, 69, 0, 64, 67, 71, 0, 62, 66, 69, 74, 67, 71, 74, 0],
            bass: [50, 0, 57, 0, 47, 0, 54, 0, 45, 0, 52, 0, 50, 0, 54, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Triangle,
            percussive: false,
            stereo_width: 0.36,
        },
        MusicTrack::TownDay => TrackPattern {
            bpm: 104.0,
            lead: [
                60, 64, 67, 69, 67, 64, 62, 60, 62, 64, 67, 72, 69, 67, 64, 62,
            ],
            harmony: [
                55, 60, 64, 60, 55, 59, 62, 59, 57, 60, 64, 60, 55, 59, 62, 59,
            ],
            bass: [48, 0, 55, 0, 43, 0, 50, 0, 45, 0, 52, 0, 43, 0, 47, 0],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.26,
        },
        MusicTrack::TownNight => TrackPattern {
            bpm: 78.0,
            lead: [64, 0, 67, 69, 67, 0, 62, 0, 60, 0, 64, 67, 64, 0, 60, 0],
            harmony: [
                52, 55, 60, 55, 50, 55, 59, 55, 48, 52, 57, 52, 50, 55, 59, 55,
            ],
            bass: [40, 0, 47, 0, 38, 0, 45, 0, 36, 0, 43, 0, 38, 0, 43, 0],
            lead_wave: WaveShape::Sine,
            harmony_wave: WaveShape::Bell,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.34,
        },
        MusicTrack::JourneysEnd => TrackPattern {
            bpm: 110.0,
            lead: [
                67, 71, 74, 79, 78, 74, 71, 74, 72, 76, 79, 83, 81, 79, 76, 74,
            ],
            harmony: [
                55, 62, 67, 62, 59, 62, 66, 62, 60, 64, 67, 64, 62, 66, 69, 66,
            ],
            bass: [43, 0, 50, 0, 47, 0, 54, 0, 48, 0, 55, 0, 50, 0, 54, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::Triangle,
            percussive: false,
            stereo_width: 0.38,
        },
        MusicTrack::EmpressOfLight => TrackPattern {
            bpm: 170.0,
            lead: [
                75, 79, 82, 87, 86, 82, 79, 77, 75, 80, 84, 87, 89, 87, 84, 82,
            ],
            harmony: [
                63, 70, 75, 70, 62, 70, 74, 70, 60, 68, 72, 68, 65, 70, 74, 70,
            ],
            bass: [
                51, 51, 58, 51, 50, 50, 58, 50, 48, 48, 56, 48, 46, 46, 53, 46,
            ],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.44,
        },
        MusicTrack::QueenSlime => TrackPattern {
            bpm: 145.0,
            lead: [
                70, 74, 77, 82, 81, 77, 74, 72, 70, 75, 79, 82, 84, 82, 79, 77,
            ],
            harmony: [
                58, 65, 70, 65, 60, 65, 69, 65, 63, 67, 70, 67, 65, 69, 72, 69,
            ],
            bass: [
                46, 46, 53, 46, 48, 48, 53, 48, 51, 51, 55, 51, 53, 53, 48, 46,
            ],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Triangle,
            bass_wave: WaveShape::SoftSquare,
            percussive: true,
            stereo_width: 0.36,
        },
        MusicTrack::UndergroundDesert => TrackPattern {
            bpm: 98.0,
            lead: [
                57, 58, 61, 64, 65, 64, 61, 58, 57, 61, 64, 69, 65, 64, 61, 57,
            ],
            harmony: [45, 52, 0, 49, 53, 52, 0, 46, 45, 52, 0, 57, 53, 0, 49, 0],
            bass: [33, 33, 40, 0, 34, 33, 40, 0, 33, 33, 41, 40, 33, 0, 40, 34],
            lead_wave: WaveShape::Triangle,
            harmony_wave: WaveShape::WarmSaw,
            bass_wave: WaveShape::Sine,
            percussive: true,
            stereo_width: 0.33,
        },
        MusicTrack::Aether => TrackPattern {
            bpm: 82.0,
            lead: [
                73, 77, 80, 85, 84, 80, 77, 75, 73, 78, 82, 85, 87, 85, 82, 80,
            ],
            harmony: [
                61, 68, 73, 68, 63, 68, 72, 68, 66, 70, 73, 70, 68, 72, 75, 72,
            ],
            bass: [49, 0, 56, 0, 48, 0, 55, 0, 46, 0, 54, 0, 44, 0, 51, 0],
            lead_wave: WaveShape::Bell,
            harmony_wave: WaveShape::Sine,
            bass_wave: WaveShape::Sine,
            percussive: false,
            stereo_width: 0.48,
        },
    }
}

/// Renders one stereo sample `(left, right)` in approximately `[-0.6, 0.6]` for `track` at `sample_pos`.
pub fn synthesize_track_frame(track: MusicTrack, sample_pos: u64, sample_rate: u32) -> (f32, f32) {
    let rate = sample_rate.max(1) as f32;
    let pattern = track_pattern(track);
    let step_samples = ((rate * 60.0) / (pattern.bpm * 2.0)).round().max(1.0) as u64;
    let step = ((sample_pos / step_samples) % 16) as usize;
    let local_pos = (sample_pos % step_samples) as f32;
    let local = local_pos / step_samples as f32;
    let t = local_pos / rate;

    // Smooth zero-click envelope per musical step.
    let attack = (local / 0.04).min(1.0);
    let release = ((1.0 - local) / 0.08).min(1.0);
    let decay = (1.0 - local).powf(0.65);
    let env = attack * release * decay;

    let lead_sample = if pattern.lead[step] != 0 {
        let hz = midi_to_hz(pattern.lead[step]);
        sample_wave(pattern.lead_wave, hz * t) * env * 0.24
    } else {
        0.0
    };

    let harmony_sample = if pattern.harmony[step] != 0 {
        let hz = midi_to_hz(pattern.harmony[step]);
        let harm_env = attack * release * (1.0 - local).powf(0.85);
        sample_wave(pattern.harmony_wave, hz * t) * harm_env * 0.14
    } else {
        0.0
    };

    let bass_sample = if pattern.bass[step] != 0 {
        let hz = midi_to_hz(pattern.bass[step]);
        let bass_env = (local / 0.03).min(1.0) * release * (1.0 - local * 0.5);
        sample_wave(pattern.bass_wave, hz * t) * bass_env * 0.22
    } else {
        0.0
    };

    let drum_sample = if pattern.percussive {
        if step.is_multiple_of(4) {
            // Soft retro kick drum pitch drop.
            let kick_env = (-local * 14.0).exp() * release;
            let kick_hz = 110.0 * (-local * 8.0).exp() + 42.0;
            (TAU * kick_hz * t).sin() * kick_env * 0.14
        } else if step.is_multiple_of(2) {
            // Subtle high-frequency metallic hat pulse.
            let hat_env = (-local * 26.0).exp() * release;
            let noise_hash =
                ((sample_pos.wrapping_mul(1_103_515_245).wrapping_add(12_345)) >> 16) & 0x7fff;
            let white = (noise_hash as f32 / 16_384.0) - 1.0;
            white * hat_env * 0.05
        } else {
            0.0
        }
    } else {
        0.0
    };

    let width = pattern.stereo_width.clamp(0.0, 0.5);
    let left =
        lead_sample * (1.0 + width) + harmony_sample * (1.0 - width) + bass_sample + drum_sample;
    let right =
        lead_sample * (1.0 - width) + harmony_sample * (1.0 + width) + bass_sample + drum_sample;
    (left, right)
}

/// Synthesizes `frames` stereo frames (interleaved L/R `i16`, length `frames * 2`) for `track`.
pub fn synthesize_track_stereo_pcm16(track: MusicTrack, frames: usize) -> Vec<i16> {
    let mut out = Vec::with_capacity(frames * 2);
    for idx in 0..frames {
        let (l, r) = synthesize_track_frame(track, idx as u64, MUSIC_SAMPLE_RATE);
        let l_i16 = (l * f32::from(i16::MAX))
            .round()
            .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
        let r_i16 = (r * f32::from(i16::MAX))
            .round()
            .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
        out.push(l_i16);
        out.push(r_i16);
    }
    out
}

/// Synthesizes a standalone RIFF/WAVE stereo PCM16 loop for `track` lasting `duration_secs`.
pub fn synthesize_track_wav(track: MusicTrack, duration_secs: f32) -> Vec<u8> {
    let secs = if duration_secs.is_finite() {
        duration_secs.clamp(0.05, 30.0)
    } else {
        1.0
    };
    let frames = (secs * MUSIC_SAMPLE_RATE as f32).round() as usize;
    let samples = synthesize_track_stereo_pcm16(track, frames);
    encode_wav_pcm16(MUSIC_SAMPLE_RATE, 2, &samples)
}

/// Stateful music player managing active track, smooth crossfades, and pause/resume.
#[derive(Debug, Clone)]
pub struct MusicManager {
    pub current_track: Option<MusicTrack>,
    pub fade_progress: f32,
    pub paused: bool,
    previous_track: Option<MusicTrack>,
    sample_pos: u64,
    previous_sample_pos: u64,
    sample_rate: u32,
}

impl Default for MusicManager {
    fn default() -> Self {
        Self {
            current_track: None,
            fade_progress: 1.0,
            paused: false,
            previous_track: None,
            sample_pos: 0,
            previous_sample_pos: 0,
            sample_rate: MUSIC_SAMPLE_RATE,
        }
    }
}

impl MusicManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Transitions smoothly to `track` (or fades out to silence if `None`).
    pub fn set_track(&mut self, track: Option<MusicTrack>) {
        if self.current_track == track {
            return;
        }
        self.previous_track = self.current_track;
        self.previous_sample_pos = self.sample_pos;
        self.current_track = track;
        self.sample_pos = 0;
        self.fade_progress = 0.0;
    }

    /// Pauses or resumes music synthesis while preserving playback position.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    #[inline]
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    #[inline]
    pub fn sample_position(&self) -> u64 {
        self.sample_pos
    }

    /// Advances the synthesizer by one stereo sample frame in `[-1.0, 1.0]`.
    pub fn next_stereo_frame(&mut self) -> (f32, f32) {
        if self.paused {
            return (0.0, 0.0);
        }

        let fade_step = 1.0 / (self.sample_rate as f32 * CROSSFADE_SECONDS).max(1.0);
        if self.fade_progress < 1.0 {
            self.fade_progress = (self.fade_progress + fade_step).min(1.0);
        }

        let cur = if let Some(track) = self.current_track {
            let frame = synthesize_track_frame(track, self.sample_pos, self.sample_rate);
            self.sample_pos = self.sample_pos.wrapping_add(1);
            frame
        } else {
            (0.0, 0.0)
        };

        if self.fade_progress < 1.0 {
            let prev = if let Some(prev_track) = self.previous_track {
                let frame =
                    synthesize_track_frame(prev_track, self.previous_sample_pos, self.sample_rate);
                self.previous_sample_pos = self.previous_sample_pos.wrapping_add(1);
                frame
            } else {
                (0.0, 0.0)
            };
            let f = self.fade_progress;
            (
                prev.0 * (1.0 - f) + cur.0 * f,
                prev.1 * (1.0 - f) + cur.1 * f,
            )
        } else {
            self.previous_track = None;
            cur
        }
    }

    /// Renders stereo interleaved PCM16 samples scaled by `gain` in `[0.0, 1.0]`.
    pub fn render_stereo_i16(&mut self, out: &mut [i16], gain: f32) {
        let clamped_gain = if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        };
        for pair in out.as_chunks_mut::<2>().0 {
            let (l, r) = self.next_stereo_frame();
            pair[0] = (l * clamped_gain * f32::from(i16::MAX))
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            pair[1] = (r * clamped_gain * f32::from(i16::MAX))
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::{decode_wav_pcm16, scale_wav_pcm16};

    #[test]
    fn test_m11_music_tracks_match_vanilla_ids() {
        assert_eq!(MusicTrack::Boss1 as u32, 5);
        assert_eq!(MusicTrack::Boss5 as u32, 25);
        assert_eq!(MusicTrack::QueenBee as u32, 25);
        assert_eq!(MusicTrack::QueenBee.id(), 25);
        assert_eq!(MusicTrack::GoblinInvasion as u32, 39);
        assert_eq!(MusicTrack::SlimeRain as u32, 48);
        assert_eq!(MusicTrack::UndergroundJungle as u32, 54);
        assert_eq!(MusicTrack::Deerclops as u32, 90);
    }

    #[test]
    fn test_m12_music_tracks_match_vanilla_ids() {
        assert_eq!(MusicTrack::Hallow as u32, 9);
        assert_eq!(MusicTrack::TheHallow as u32, 9);
        assert_eq!(MusicTrack::UndergroundHallow as u32, 11);
        assert_eq!(MusicTrack::Boss2 as u32, 12);
        assert_eq!(MusicTrack::Underworld as u32, 36);
        assert_eq!(MusicTrack::Hell as u32, 36);
        assert_eq!(MusicTrack::Underworld.id(), 36);
    }

    #[test]
    fn test_all_music_tracks_synthesize_valid_non_zero_pcm16_wav() {
        for &track in MusicTrack::ALL {
            let wav = synthesize_track_wav(track, 0.25);
            let decoded = decode_wav_pcm16(&wav).expect("valid synthesized music WAV");
            assert_eq!(decoded.sample_rate, MUSIC_SAMPLE_RATE);
            assert_eq!(decoded.channels, 2);
            assert!(!decoded.samples.is_empty());
            assert!(
                decoded.samples.iter().any(|&s| s.abs() > 200),
                "track {track:?} should synthesize audible non-zero samples"
            );
            assert!(
                scale_wav_pcm16(&wav, 0.5).is_some(),
                "track {track:?} WAV must pass PCM16 validation"
            );
        }

        // Distinct tracks produce distinct waveforms.
        let title = synthesize_track_stereo_pcm16(MusicTrack::Title, 2048);
        let boss1 = synthesize_track_stereo_pcm16(MusicTrack::Boss1, 2048);
        let underground = synthesize_track_stereo_pcm16(MusicTrack::Underground, 2048);
        assert_ne!(title, boss1);
        assert_ne!(title, underground);
        assert_ne!(boss1, underground);
    }

    #[test]
    fn test_music_manager_crossfade_and_pause_resume() {
        let mut manager = MusicManager::new();
        assert_eq!(manager.current_track, None);

        // Start Title track -> smooth fade-in from 0.0 to 1.0.
        manager.set_track(Some(MusicTrack::Title));
        assert_eq!(manager.current_track, Some(MusicTrack::Title));
        assert_eq!(manager.fade_progress, 0.0);

        let mut buf = vec![0i16; 4096];
        manager.render_stereo_i16(&mut buf, 0.8);
        assert!(buf.iter().any(|&s| s.abs() > 100));
        assert!(manager.fade_progress > 0.0);

        // Advance past crossfade duration so fade finishes cleanly.
        let mut fade_buf = vec![0i16; 16_384];
        manager.render_stereo_i16(&mut fade_buf, 0.8);
        assert!((manager.fade_progress - 1.0).abs() < 1e-6);

        // Pause freezes position and outputs exact silence.
        manager.set_paused(true);
        let paused_pos = manager.sample_position();
        let mut silent = vec![99i16; 1024];
        manager.render_stereo_i16(&mut silent, 1.0);
        assert!(silent.iter().all(|&s| s == 0));
        assert_eq!(manager.sample_position(), paused_pos);

        // Resume continues from exact paused position with audible output.
        manager.set_paused(false);
        let mut resumed = vec![0i16; 2048];
        manager.render_stereo_i16(&mut resumed, 0.8);
        assert!(resumed.iter().any(|&s| s.abs() > 100));
        assert_eq!(manager.sample_position(), paused_pos + 1024);

        // Smooth transition to Boss1 starts crossfade at 0.0.
        manager.set_track(Some(MusicTrack::Boss1));
        assert_eq!(manager.current_track, Some(MusicTrack::Boss1));
        assert_eq!(manager.fade_progress, 0.0);
        let mut crossfade = vec![0i16; 2048];
        manager.render_stereo_i16(&mut crossfade, 0.8);
        assert!(crossfade.iter().any(|&s| s.abs() > 100));
        assert!(manager.fade_progress > 0.0 && manager.fade_progress < 1.0);
    }

    #[test]
    fn test_expanded_terraria_music_ids_and_from_id_roundtrip() {
        let expected: &[(MusicTrack, u32)] = &[
            (MusicTrack::Snow, 14),
            (MusicTrack::Space, 15),
            (MusicTrack::Boss4, 17),
            (MusicTrack::AltOverworldDay, 18),
            (MusicTrack::Rain, 19),
            (MusicTrack::Ice, 20),
            (MusicTrack::Desert, 21),
            (MusicTrack::Ocean, 22),
            (MusicTrack::Dungeon, 23),
            (MusicTrack::Plantera, 24),
            (MusicTrack::Temple, 26),
            (MusicTrack::Eclipse, 27),
            (MusicTrack::Mushroom, 29),
            (MusicTrack::PumpkinMoon, 30),
            (MusicTrack::FrostMoon, 32),
            (MusicTrack::LunarBoss, 34),
            (MusicTrack::PirateInvasion, 35),
            (MusicTrack::MartianMadness, 37),
            (MusicTrack::MoonLord, 38),
            (MusicTrack::Sandstorm, 40),
            (MusicTrack::OldOnesArmy, 41),
            (MusicTrack::SpaceDay, 42),
            (MusicTrack::OceanNight, 43),
            (MusicTrack::WindyDay, 44),
            (MusicTrack::TownDay, 46),
            (MusicTrack::TownNight, 47),
            (MusicTrack::JourneysEnd, 50),
            (MusicTrack::EmpressOfLight, 57),
            (MusicTrack::QueenSlime, 58),
            (MusicTrack::UndergroundDesert, 61),
            (MusicTrack::Aether, 91),
        ];

        for &(track, id) in expected {
            assert_eq!(track.id(), id, "MusicTrack::{track:?} ID mismatch");
            assert_eq!(MusicTrack::from_id(id), Some(track));
        }

        // Every track in MusicTrack::ALL has a unique numeric ID and round-trips via from_id.
        let mut seen_ids = std::collections::HashSet::new();
        for &track in MusicTrack::ALL {
            assert!(
                seen_ids.insert(track.id()),
                "duplicate MusicTrack ID {}",
                track.id()
            );
            assert_eq!(MusicTrack::from_id(track.id()), Some(track));
        }
        assert_eq!(MusicTrack::from_id(0), None);
        assert_eq!(MusicTrack::from_id(999), None);
    }

    #[test]
    fn test_all_music_tracks_have_pairwise_distinct_waveforms() {
        let waves: Vec<(MusicTrack, Vec<i16>)> = MusicTrack::ALL
            .iter()
            .map(|&track| (track, synthesize_track_stereo_pcm16(track, 1024)))
            .collect();

        for i in 0..waves.len() {
            for j in (i + 1)..waves.len() {
                assert_ne!(
                    waves[i].1, waves[j].1,
                    "tracks {:?} and {:?} synthesized identical waveforms",
                    waves[i].0, waves[j].0
                );
            }
        }
    }

    #[test]
    fn test_all_104_terraria_music_catalog_ids_resolve_and_synthesize() {
        use crate::catalog::{lookup_catalog_music, MUSIC_CATALOG, TERRARIA_MUSIC_CATALOG_LEN};

        assert_eq!(MUSIC_CATALOG.len(), TERRARIA_MUSIC_CATALOG_LEN);
        assert_eq!(TERRARIA_MUSIC_CATALOG_LEN, 104);

        for row in MUSIC_CATALOG {
            assert_eq!(lookup_catalog_music(row.id), Some(row));
            assert!(!row.name.is_empty());
            let track = MusicTrack::from_terraria_music_id(row.id);
            let samples = synthesize_track_stereo_pcm16(track, 256);
            assert_eq!(samples.len(), 512);
            assert!(
                samples.iter().any(|&s| s.abs() > 100),
                "MusicID {} ({}) -> {:?} must synthesize audible output",
                row.id,
                row.name,
                track
            );
        }

        // Spot-check canonical 1.4.5.0 mappings including Town, Boss, and Otherworld tracks
        assert_eq!(
            MusicTrack::from_terraria_music_id(1),
            MusicTrack::OverworldDay
        );
        assert_eq!(MusicTrack::from_terraria_music_id(46), MusicTrack::TownDay);
        assert_eq!(
            MusicTrack::from_terraria_music_id(53),
            MusicTrack::Graveyard
        );
        assert_eq!(
            MusicTrack::from_terraria_music_id(56),
            MusicTrack::QueenSlime
        );
        assert_eq!(
            MusicTrack::from_terraria_music_id(57),
            MusicTrack::EmpressOfLight
        );
        assert_eq!(MusicTrack::from_terraria_music_id(84), MusicTrack::MoonLord);
        assert_eq!(MusicTrack::from_terraria_music_id(91), MusicTrack::Aether);
        assert_eq!(MusicTrack::from_terraria_music_id(104), MusicTrack::Boss1);
        assert_eq!(
            MusicTrack::from_terraria_music_id(0),
            MusicTrack::OverworldDay
        );
    }
}
