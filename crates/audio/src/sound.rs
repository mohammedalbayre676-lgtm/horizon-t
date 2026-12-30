//! Sound effect playback triggers, standalone PCM16 synthesis, real-time mixing, and 2D spatial attenuation.

use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use terraria_asset_loader::prelude::XnbReader;
use terraria_core::prelude::WorldPos;

use crate::music::{MusicManager, MusicTrack};
use crate::xwb::{decode_ms_adpcm_to_i16, decode_pcm_to_i16, XwbReader};

/// Sample rate used for built-in synthesized standalone sound effects (22050 Hz mono PCM16).
pub const STANDALONE_SAMPLE_RATE: u32 = 22_050;

/// Output sample rate used by the real-time stereo PCM16 software mixer.
pub const MIXER_SAMPLE_RATE: u32 = 22_050;

/// Maximum simultaneous overlapping sound effect voices mixed in real time.
pub const MAX_ACTIVE_SFX_VOICES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    Dig = 0,
    PlayerHit = 1,
    ItemSwing = 2,
    PlayerJump = 3,
    Splash = 4,
    MenuOpen = 5,
    ZombieGroan = 6,
    Explosion = 7,
    NpcHit = 8,
    NpcKilled = 9,
    Coins = 10,
    BowShoot = 11,
    Roar = 12,
    SkeletonHit = 13,
    SkeletonKilled = 14,
    MagicShoot = 15,
    ManaRestore = 16,
    SpaceGunShoot = 17,
    WaterBoltShoot = 18,
    Pickup = 19,
    PotionDrink = 20,
    MechanicalToggle = 21,
    MenuClose = 22,
    MenuTick = 23,
    PlayerKilled = 24,
    Tink = 25,
    Shatter = 26,
    BossRoar2 = 27,
    BossRoar3 = 28,
    Stinger = 29,
    QueenBeeDash = 30,
    Reforge = 31,
    BestReforge = 32,
    DeerclopsScream = 33,
    DeerclopsHit = 34,
    DeerclopsDeath = 35,
    DeerclopsIceAttack = 36,
    DeerclopsRubbleAttack = 37,
    DeerclopsStep = 38,
    WallOfFleshRoar = 39,
    WallOfFleshHit = 40,
    DemonScythe = 41,
    FireImpShoot = 42,
    AltarSmash = 43,
    FleshHit = 44,
    WallOfFleshDeath = 45,
    DoorOpen = 46,
    DoorClose = 47,
    ChestOpen = 48,
    WingFlap = 49,
    Dash = 50,
    Shimmer = 51,
    PylonTeleport = 52,
    WhipCrack = 53,
    GunShoot = 54,
    Drown = 55,
    MagicMirror = 56,
    Clentaminator = 57,
    BannerAward = 58,
    LifeFruit = 59,
}

impl SoundId {
    /// Every `SoundId` variant in numeric order.
    pub const ALL: &'static [Self] = &[
        Self::Dig,
        Self::PlayerHit,
        Self::ItemSwing,
        Self::PlayerJump,
        Self::Splash,
        Self::MenuOpen,
        Self::ZombieGroan,
        Self::Explosion,
        Self::NpcHit,
        Self::NpcKilled,
        Self::Coins,
        Self::BowShoot,
        Self::Roar,
        Self::SkeletonHit,
        Self::SkeletonKilled,
        Self::MagicShoot,
        Self::ManaRestore,
        Self::SpaceGunShoot,
        Self::WaterBoltShoot,
        Self::Pickup,
        Self::PotionDrink,
        Self::MechanicalToggle,
        Self::MenuClose,
        Self::MenuTick,
        Self::PlayerKilled,
        Self::Tink,
        Self::Shatter,
        Self::BossRoar2,
        Self::BossRoar3,
        Self::Stinger,
        Self::QueenBeeDash,
        Self::Reforge,
        Self::BestReforge,
        Self::DeerclopsScream,
        Self::DeerclopsHit,
        Self::DeerclopsDeath,
        Self::DeerclopsIceAttack,
        Self::DeerclopsRubbleAttack,
        Self::DeerclopsStep,
        Self::WallOfFleshRoar,
        Self::WallOfFleshHit,
        Self::DemonScythe,
        Self::FireImpShoot,
        Self::AltarSmash,
        Self::FleshHit,
        Self::WallOfFleshDeath,
        Self::DoorOpen,
        Self::DoorClose,
        Self::ChestOpen,
        Self::WingFlap,
        Self::Dash,
        Self::Shimmer,
        Self::PylonTeleport,
        Self::WhipCrack,
        Self::GunShoot,
        Self::Drown,
        Self::MagicMirror,
        Self::Clentaminator,
        Self::BannerAward,
        Self::LifeFruit,
    ];

    /// Maps any of the 70 canonical Terraria 1.4.5.0 `SoundID`s (`0..=69`) to its exact
    /// [`SoundId`] or closest standalone synthesized equivalent.
    pub const fn from_terraria_sound_id(sound_id: u16) -> Self {
        match sound_id {
            0 => Self::Dig,                                     // Dig
            1 => Self::PlayerHit,                               // Player Hit
            2 => Self::ItemSwing,                               // Item
            3 => Self::NpcHit,                                  // NPC Hit
            4 => Self::NpcKilled,                               // NPC Killed
            5 => Self::PlayerKilled,                            // Player Killed
            6 => Self::Dig,                                     // Grass
            7 => Self::Pickup,                                  // Grab
            8 => Self::DoorOpen,                                // Door Open
            9 => Self::DoorClose,                               // Door Closed
            10 => Self::MenuOpen,                               // Menu Open
            11 => Self::MenuClose,                              // Menu Close
            12 => Self::MenuTick,                               // Menu Tick
            13 => Self::Shatter,                                // Shatter
            14 => Self::ZombieGroan,                            // Zombie Moan
            15 => Self::Roar,                                   // Roar
            16 => Self::PlayerJump,                             // Double Jump
            17 => Self::Dash,                                   // Run
            18 => Self::Coins,                                  // Coins
            19 => Self::Splash,                                 // Splash
            20 => Self::PlayerHit,                              // Female Hit
            21 => Self::Tink,                                   // Tink
            22 => Self::ChestOpen,                              // Unlock
            23 => Self::Drown,                                  // Drown
            24 => Self::MenuTick,                               // Chat
            25 => Self::ManaRestore,                            // Max Mana
            26 => Self::ZombieGroan,                            // Mummy
            27 => Self::Shimmer,                                // Pixie
            28 => Self::MechanicalToggle,                       // Mech
            29 => Self::ZombieGroan,                            // Zombie
            30 | 31 | 33 => Self::NpcHit,                       // Duck, Frog, Critter
            32 | 44 | 46 | 67 | 68 | 69 => Self::WingFlap, // Bird, Seagull, Owl, Cockatiel, Macaw, Toucan
            34 | 35 | 39 | 45 => Self::Splash,             // Waterfall, Lavafall, Drip, Dolphin
            36 | 65 => Self::BossRoar2,                    // Force Roar, Queen Slime
            37 => Self::MagicShoot,                        // Meowmere
            38 => Self::Coins,                             // Coin Pickup
            40 => Self::MenuTick,                          // Camera
            41 => Self::BossRoar3,                         // Moon Lord
            42 => Self::MechanicalToggle,                  // Trackable
            43 => Self::Explosion,                         // Thunder
            47..=52 => Self::Shimmer,                      // Guitar C/D/Em/G/Bm/Am
            53 | 57 | 58 | 59 => Self::Tink,               // Drum Hi Hat / Cymbal1 / Cymbal2
            54 | 55 | 56 | 60 | 61 | 62 => Self::DeerclopsStep, // Drum Toms / Kick / Snare
            63 => Self::MagicMirror,                       // Research
            64 => Self::BannerAward,                       // Research Complete
            66 => Self::Roar,                              // Clown
            _ => Self::ItemSwing,
        }
    }
}

/// Maps a Terraria 1.4.5.0 `SoundID` (`0..=69`) and `style` index to its canonical retail
/// `Content/Sounds/` filename stem (without the `.xnb` extension).
pub fn sound_stem_for_id_and_style(sound_id: u16, style: u16) -> Option<String> {
    let stem = match sound_id {
        0 => format!("Dig_{style}"),
        1 => format!("Player_Hit_{style}"),
        2 => format!("Item_{style}"),
        3 => format!("NPC_Hit_{style}"),
        4 => format!("NPC_Killed_{style}"),
        5 => "Player_Killed".to_string(),
        6 => "Grass".to_string(),
        7 => "Grab".to_string(),
        8 => "Door_Opened".to_string(),
        9 => "Door_Closed".to_string(),
        10 => "Menu_Open".to_string(),
        11 => "Menu_Close".to_string(),
        12 => "Menu_Tick".to_string(),
        13 => "Shatter".to_string(),
        14 => format!("Zombie_{style}"),
        15 => format!("Roar_{style}"),
        16 => "Double_Jump".to_string(),
        17 => "Run".to_string(),
        18 => format!("Coin_{style}"),
        19 => format!("Splash_{style}"),
        20 => format!("Female_Hit_{style}"),
        21 => format!("Tink_{style}"),
        22 => "Unlock".to_string(),
        23 => "Drown".to_string(),
        24 => "Chat".to_string(),
        25 => "MaxMana".to_string(),
        26 => format!("Mummy_{style}"),
        27 => "Pixie".to_string(),
        28 => "Mech_0".to_string(),
        29 => format!("Zombie_{style}"),
        30 => format!("Duck_{style}"),
        31 => "Frog".to_string(),
        32 => "Bird".to_string(),
        33 => "Critter".to_string(),
        34 => "Waterfall".to_string(),
        35 => "Lavafall".to_string(),
        36 => "ForceRoar".to_string(),
        37 => "Meowmere".to_string(),
        38 => "CoinPickup".to_string(),
        39 => format!("Drip_{style}"),
        40 => "Camera".to_string(),
        41 => "MoonLord".to_string(),
        42 => "Trackable".to_string(),
        43 | 62 => format!("Thunder_{style}"),
        44 => "Seagull".to_string(),
        45 => "Dolphin".to_string(),
        46 => "Owl".to_string(),
        47..=52 => format!("Item_{}", 133 + (sound_id - 47)),
        53..=61 => format!("Item_{}", 139 + (sound_id - 53)),
        63 => format!("Research_{style}"),
        64 => "Research_3".to_string(),
        65 => format!("Zombie_{}", 115 + (style % 3)),
        66 => format!("Zombie_{}", 121 + (style % 3)),
        67 => format!("Zombie_{}", 126 + (style % 2)),
        68 => format!("Zombie_{}", 128 + (style % 2)),
        69 => "Zombie_130".to_string(),
        _ => return None,
    };
    Some(stem)
}

/// Encodes interleaved 16-bit signed PCM samples into a standard RIFF/WAVE buffer.
pub fn encode_wav_pcm16(sample_rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let ch = channels.max(1);
    let rate = sample_rate.max(1);
    let block_align = ch.saturating_mul(2);
    let byte_rate = rate.saturating_mul(u32::from(block_align));
    let data_size = (samples.len().saturating_mul(2)).min(u32::MAX as usize) as u32;
    let riff_size = 36u32.saturating_add(data_size);

    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&ch.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes()); // 16-bit

    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    for &sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

/// Decoded uncompressed 16-bit PCM audio extracted from a RIFF/WAVE buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedPcm16 {
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

/// Parses an uncompressed PCM16 RIFF/WAVE buffer into raw `i16` samples and metadata.
pub fn decode_wav_pcm16(wav: &[u8]) -> Option<DecodedPcm16> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }

    let mut fmt_info: Option<(u16, u32)> = None;
    let mut data_range: Option<std::ops::Range<usize>> = None;
    let mut offset = 12usize;

    while offset + 8 <= wav.len() {
        let chunk_id = &wav[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            wav[offset + 4],
            wav[offset + 5],
            wav[offset + 6],
            wav[offset + 7],
        ]) as usize;
        let payload_start = offset + 8;
        let payload_end = payload_start.checked_add(chunk_size)?;
        if payload_end > wav.len() {
            return None;
        }

        if chunk_id == b"fmt " {
            if chunk_size < 16 {
                return None;
            }
            let audio_format = u16::from_le_bytes([wav[payload_start], wav[payload_start + 1]]);
            let channels = u16::from_le_bytes([wav[payload_start + 2], wav[payload_start + 3]]);
            let sample_rate = u32::from_le_bytes([
                wav[payload_start + 4],
                wav[payload_start + 5],
                wav[payload_start + 6],
                wav[payload_start + 7],
            ]);
            let bits_per_sample =
                u16::from_le_bytes([wav[payload_start + 14], wav[payload_start + 15]]);
            if audio_format != 1 || bits_per_sample != 16 || channels == 0 || sample_rate == 0 {
                return None;
            }
            fmt_info = Some((channels, sample_rate));
        } else if chunk_id == b"data" {
            if !chunk_size.is_multiple_of(2) {
                return None;
            }
            data_range = Some(payload_start..payload_end);
        }

        offset = payload_end.saturating_add(chunk_size & 1);
    }

    let (channels, sample_rate) = fmt_info?;
    let data_range = data_range?;
    let samples = wav[data_range]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes(*b))
        .collect();

    Some(DecodedPcm16 {
        sample_rate,
        channels,
        samples,
    })
}

/// Decodes a RIFF/WAVE sound buffer (PCM16, PCM8, or MS-ADPCM) into stereo interleaved PCM16 at
/// [`MIXER_SAMPLE_RATE`] for caching and real-time mixing.
fn decode_wav_to_mixer_stereo(wav: &[u8]) -> Option<Vec<i16>> {
    if let Some(decoded) = decode_wav_pcm16(wav) {
        let stereo =
            resample_pcm16_to_mixer_stereo(decoded.sample_rate, decoded.channels, &decoded.samples);
        return (!stereo.is_empty()).then_some(stereo);
    }

    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }

    let mut fmt_info: Option<(u16, u16, u32, u16, u16)> = None;
    let mut data_range: Option<std::ops::Range<usize>> = None;
    let mut offset = 12usize;

    while offset + 8 <= wav.len() {
        let chunk_id = &wav[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            wav[offset + 4],
            wav[offset + 5],
            wav[offset + 6],
            wav[offset + 7],
        ]) as usize;
        let payload_start = offset + 8;
        let payload_end = payload_start.checked_add(chunk_size)?;
        if payload_end > wav.len() {
            return None;
        }

        if chunk_id == b"fmt " {
            if chunk_size < 16 {
                return None;
            }
            let audio_format = u16::from_le_bytes([wav[payload_start], wav[payload_start + 1]]);
            let channels = u16::from_le_bytes([wav[payload_start + 2], wav[payload_start + 3]]);
            let sample_rate = u32::from_le_bytes([
                wav[payload_start + 4],
                wav[payload_start + 5],
                wav[payload_start + 6],
                wav[payload_start + 7],
            ]);
            let block_align =
                u16::from_le_bytes([wav[payload_start + 12], wav[payload_start + 13]]);
            let bits_per_sample =
                u16::from_le_bytes([wav[payload_start + 14], wav[payload_start + 15]]);
            if channels == 0 || sample_rate == 0 {
                return None;
            }
            fmt_info = Some((
                audio_format,
                channels,
                sample_rate,
                block_align,
                bits_per_sample,
            ));
        } else if chunk_id == b"data" {
            data_range = Some(payload_start..payload_end);
        }

        offset = payload_end.saturating_add(chunk_size & 1);
    }

    let (audio_format, channels, sample_rate, block_align, bits_per_sample) = fmt_info?;
    let raw_data = &wav[data_range?];
    let samples = match audio_format {
        1 => decode_pcm_to_i16(raw_data, bits_per_sample, channels).ok()?,
        2 => decode_ms_adpcm_to_i16(raw_data, channels, block_align).ok()?,
        _ => return None,
    };
    let stereo = resample_pcm16_to_mixer_stereo(sample_rate, channels, &samples);
    (!stereo.is_empty()).then_some(stereo)
}

/// Scales every little-endian 16-bit PCM sample in a RIFF/WAVE buffer by `gain` (clamped to `[0.0, 1.0]`).
///
/// Validates the RIFF/WAVE header, locates the `fmt ` chunk (requiring uncompressed PCM format `1`
/// and `16`-bit sample width) and `data` chunk, and returns a cloned WAV buffer with rounded,
/// `i16`-clamped samples. Returns `None` if the WAV header or chunks are invalid or unsupported.
pub fn scale_wav_pcm16(wav: &[u8], gain: f32) -> Option<Vec<u8>> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }

    let mut found_pcm16_fmt = false;
    let mut data_range: Option<std::ops::Range<usize>> = None;
    let mut offset = 12usize;

    while offset + 8 <= wav.len() {
        let chunk_id = &wav[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            wav[offset + 4],
            wav[offset + 5],
            wav[offset + 6],
            wav[offset + 7],
        ]) as usize;
        let payload_start = offset + 8;
        let payload_end = payload_start.checked_add(chunk_size)?;
        if payload_end > wav.len() {
            return None;
        }

        if chunk_id == b"fmt " {
            if chunk_size < 16 {
                return None;
            }
            let audio_format = u16::from_le_bytes([wav[payload_start], wav[payload_start + 1]]);
            let bits_per_sample =
                u16::from_le_bytes([wav[payload_start + 14], wav[payload_start + 15]]);
            if audio_format != 1 || bits_per_sample != 16 {
                return None;
            }
            found_pcm16_fmt = true;
        } else if chunk_id == b"data" {
            if !chunk_size.is_multiple_of(2) {
                return None;
            }
            data_range = Some(payload_start..payload_end);
        }

        offset = payload_end.saturating_add(chunk_size & 1);
    }

    if !found_pcm16_fmt {
        return None;
    }
    let data_range = data_range?;
    let clamped_gain = if gain.is_nan() {
        0.0
    } else {
        gain.clamp(0.0, 1.0)
    };

    let mut scaled_wav = wav.to_vec();
    for sample_bytes in scaled_wav[data_range].as_chunks_mut::<2>().0 {
        let sample = i16::from_le_bytes(*sample_bytes);
        let scaled = (f32::from(sample) * clamped_gain)
            .round()
            .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
        *sample_bytes = scaled.to_le_bytes();
    }

    Some(scaled_wav)
}

// -----------------------------------------------------------------------------
// Standalone Retro PCM16 Sound Effect Synthesizer
// -----------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum SfxWave {
    Sine,
    Triangle,
    SoftSquare,
    Saw,
}

impl SfxWave {
    #[inline]
    fn eval(self, phase: f32) -> f32 {
        let frac = phase.fract();
        let angle = frac * TAU;
        match self {
            Self::Sine => angle.sin(),
            Self::Triangle => {
                if frac < 0.25 {
                    4.0 * frac
                } else if frac < 0.75 {
                    2.0 - 4.0 * frac
                } else {
                    4.0 * frac - 4.0
                }
            }
            Self::SoftSquare => {
                0.78 * angle.sin() + 0.26 * (3.0 * angle).sin() + 0.12 * (5.0 * angle).sin()
            }
            Self::Saw => {
                0.64 * angle.sin() - 0.32 * (2.0 * angle).sin() + 0.20 * (3.0 * angle).sin()
            }
        }
    }
}

struct SynthRng(u32);

impl SynthRng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    #[inline]
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        ((x >> 8) as f32 / 8_388_608.0) - 1.0
    }
}

fn render_mono_sfx(duration_secs: f32, mut generator: impl FnMut(f32, f32) -> f32) -> Vec<u8> {
    let sample_count = (duration_secs * STANDALONE_SAMPLE_RATE as f32)
        .round()
        .max(64.0) as usize;
    let rate = STANDALONE_SAMPLE_RATE as f32;
    let fade_in = (0.002 * rate).max(1.0);
    let fade_out = (0.006 * rate).max(1.0);
    let mut samples = Vec::with_capacity(sample_count);

    for i in 0..sample_count {
        let t = i as f32 / rate;
        let p = i as f32 / sample_count as f32;
        let edge_in = (i as f32 / fade_in).min(1.0);
        let edge_out = ((sample_count.saturating_sub(1 + i)) as f32 / fade_out).min(1.0);
        let raw = generator(t, p) * edge_in * edge_out;
        let clamped = raw.clamp(-1.0, 1.0);
        let pcm = (clamped * f32::from(i16::MAX))
            .round()
            .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
        samples.push(pcm);
    }

    encode_wav_pcm16(STANDALONE_SAMPLE_RATE, 1, &samples)
}

struct SweepSpec {
    f0: f32,
    f1: f32,
    duration: f32,
    wave: SfxWave,
    noise_mix: f32,
    lp_alpha: f32,
    decay: f32,
    gain: f32,
    seed: u32,
}

fn synth_sweep(spec: SweepSpec) -> Vec<u8> {
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let mut rng = SynthRng::new(spec.seed);
    let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;

    render_mono_sfx(spec.duration, |_t, p| {
        let freq = spec.f0 + (spec.f1 - spec.f0) * p;
        phase += freq * inv_rate;
        let tone = spec.wave.eval(phase);
        let n = rng.next_f32();
        lp += spec.lp_alpha * (n - lp);
        let env = (-p * spec.decay).exp() * (1.0 - p).powf(0.4);
        ((tone * (1.0 - spec.noise_mix)) + (lp * spec.noise_mix)) * env * spec.gain
    })
}

fn synth_arpeggio(
    notes_hz: &[f32],
    note_dur: f32,
    wave: SfxWave,
    shimmer: f32,
    gain: f32,
) -> Vec<u8> {
    let total_dur = note_dur * notes_hz.len().max(1) as f32;
    let mut phase = 0.0_f32;
    let mut overtone_phase = 0.0_f32;
    let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;

    render_mono_sfx(total_dur, |t, _p| {
        let idx = ((t / note_dur) as usize).min(notes_hz.len().saturating_sub(1));
        let local = (t - idx as f32 * note_dur) / note_dur;
        let hz = notes_hz[idx];
        phase += hz * inv_rate;
        overtone_phase += hz * 2.0 * inv_rate;
        let attack = (local / 0.05).min(1.0);
        let env = attack * (-local * 3.5).exp() * (1.0 - local * 0.6);
        let base = wave.eval(phase);
        let bell = SfxWave::Sine.eval(overtone_phase) * shimmer;
        (base + bell) * env * gain
    })
}

struct RoarSpec {
    f0: f32,
    f1: f32,
    lfo_hz: f32,
    fm_depth: f32,
    duration: f32,
    grit: f32,
    gain: f32,
    seed: u32,
}

fn synth_roar(spec: RoarSpec) -> Vec<u8> {
    let mut phase = 0.0_f32;
    let mut sub_phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let mut rng = SynthRng::new(spec.seed);
    let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;

    render_mono_sfx(spec.duration, |t, p| {
        let base_hz = spec.f0 + (spec.f1 - spec.f0) * p;
        let vibrato = (TAU * spec.lfo_hz * t).sin() * spec.fm_depth;
        let freq = (base_hz + vibrato).max(32.0);
        phase += freq * inv_rate;
        sub_phase += (freq * 0.5) * inv_rate;
        let raw_noise = rng.next_f32();
        lp += 0.14 * (raw_noise - lp);

        let attack = (p / 0.08).min(1.0);
        let env = attack * (1.0 - p).powf(0.75);
        let body = SfxWave::Saw.eval(phase) * 0.55 + SfxWave::SoftSquare.eval(sub_phase) * 0.35;
        let growl = body + lp * spec.grit;
        (growl * 1.4).tanh() * env * spec.gain
    })
}

fn synth_metallic_ping(f1: f32, f2: f32, duration: f32, sparkle_hz: f32, gain: f32) -> Vec<u8> {
    render_mono_sfx(duration, |t, p| {
        let env1 = (-p * 5.2).exp();
        let env2 = (-p * 9.0).exp();
        let mod_term = 0.45 * (TAU * f2 * t).sin() * env2;
        let primary = (TAU * f1 * t + mod_term).sin() * env1;
        let harmonic = (TAU * sparkle_hz * t).sin() * env2 * 0.38;
        (primary * 0.72 + harmonic) * gain
    })
}

/// Synthesizes a distinct, pleasant retro PCM16 mono 22050 Hz WAV buffer for `sound`.
pub fn synthesize_sound_wav(sound: SoundId) -> Vec<u8> {
    match sound {
        // UI & Menu
        SoundId::MenuTick => synth_metallic_ping(1320.0, 2640.0, 0.048, 3960.0, 0.52),
        SoundId::MenuOpen => synth_arpeggio(
            &[523.25, 659.25, 783.99],
            0.048,
            SfxWave::Triangle,
            0.25,
            0.52,
        ),
        SoundId::MenuClose => synth_arpeggio(
            &[783.99, 659.25, 523.25],
            0.048,
            SfxWave::Triangle,
            0.20,
            0.50,
        ),
        SoundId::MechanicalToggle => synth_sweep(SweepSpec {
            f0: 920.0,
            f1: 310.0,
            duration: 0.055,
            wave: SfxWave::SoftSquare,
            noise_mix: 0.28,
            lp_alpha: 0.45,
            decay: 8.5,
            gain: 0.52,
            seed: 21,
        }),

        // Digging, Mining, Swinging, Movement & Water
        SoundId::Dig => synth_sweep(SweepSpec {
            f0: 165.0,
            f1: 58.0,
            duration: 0.095,
            wave: SfxWave::Triangle,
            noise_mix: 0.58,
            lp_alpha: 0.22,
            decay: 5.5,
            gain: 0.65,
            seed: 101,
        }),
        SoundId::Tink => synth_metallic_ping(1860.0, 2940.0, 0.11, 4120.0, 0.58),
        SoundId::Shatter => synth_sweep(SweepSpec {
            f0: 2100.0,
            f1: 420.0,
            duration: 0.21,
            wave: SfxWave::Triangle,
            noise_mix: 0.72,
            lp_alpha: 0.65,
            decay: 4.5,
            gain: 0.64,
            seed: 26,
        }),
        SoundId::ItemSwing => synth_sweep(SweepSpec {
            f0: 520.0,
            f1: 170.0,
            duration: 0.125,
            wave: SfxWave::Triangle,
            noise_mix: 0.46,
            lp_alpha: 0.32,
            decay: 3.4,
            gain: 0.56,
            seed: 202,
        }),
        SoundId::PlayerJump => synth_sweep(SweepSpec {
            f0: 230.0,
            f1: 650.0,
            duration: 0.125,
            wave: SfxWave::Triangle,
            noise_mix: 0.08,
            lp_alpha: 0.35,
            decay: 2.6,
            gain: 0.56,
            seed: 303,
        }),
        SoundId::Splash => {
            let mut rng = SynthRng::new(404);
            let mut lp = 0.0_f32;
            render_mono_sfx(0.24, |t, p| {
                let n = rng.next_f32();
                let cutoff = (0.35 * (1.0 - p * 0.7)).clamp(0.05, 0.45);
                lp += cutoff * (n - lp);
                let bubble = (TAU * (380.0 + 260.0 * p) * t).sin() * 0.22 * (-p * 5.0).exp();
                let env = (p / 0.06).min(1.0) * (-p * 3.8).exp();
                (lp * 0.85 + bubble) * env * 0.65
            })
        }

        // Loot, Economy & Consumables
        SoundId::Coins => synth_arpeggio(&[987.77, 1318.51], 0.085, SfxWave::Sine, 0.48, 0.55),
        SoundId::Pickup => synth_arpeggio(&[587.33, 880.0], 0.042, SfxWave::Triangle, 0.22, 0.50),
        SoundId::PotionDrink => synth_arpeggio(
            &[330.0, 440.0, 392.0, 523.25],
            0.052,
            SfxWave::Sine,
            0.15,
            0.52,
        ),
        SoundId::ManaRestore => synth_arpeggio(
            &[659.25, 880.0, 1046.50, 1318.51],
            0.055,
            SfxWave::Sine,
            0.38,
            0.50,
        ),
        SoundId::Reforge => {
            let mut rng = SynthRng::new(3131);
            render_mono_sfx(0.25, |t, p| {
                let anvil =
                    (TAU * 1580.0 * t + 0.6 * (TAU * 2390.0 * t).sin()).sin() * (-p * 4.8).exp();
                let ring = (TAU * 3160.0 * t).sin() * (-p * 7.0).exp() * 0.32;
                let strike = rng.next_f32() * (-p * 28.0).exp() * 0.35;
                (anvil * 0.65 + ring + strike) * 0.65
            })
        }
        SoundId::BestReforge => {
            let mut rng = SynthRng::new(3232);
            let notes = [783.99_f32, 987.77, 1174.66, 1567.98];
            render_mono_sfx(0.38, |t, p| {
                let idx = ((t / 0.095) as usize).min(notes.len() - 1);
                let hz = notes[idx];
                let anvil = (TAU * 1720.0 * t).sin() * (-p * 8.0).exp() * 0.45;
                let chime = (TAU * hz * t).sin() * (-p * 2.5).exp() * 0.50
                    + (TAU * hz * 2.0 * t).sin() * (-p * 3.8).exp() * 0.25;
                let spark = rng.next_f32() * (-p * 32.0).exp() * 0.25;
                (anvil + chime + spark) * 0.66
            })
        }

        // Combat & Weapons
        SoundId::BowShoot => synth_sweep(SweepSpec {
            f0: 360.0,
            f1: 115.0,
            duration: 0.14,
            wave: SfxWave::Triangle,
            noise_mix: 0.24,
            lp_alpha: 0.30,
            decay: 4.2,
            gain: 0.60,
            seed: 11,
        }),
        SoundId::MagicShoot => synth_sweep(SweepSpec {
            f0: 980.0,
            f1: 390.0,
            duration: 0.18,
            wave: SfxWave::Sine,
            noise_mix: 0.12,
            lp_alpha: 0.50,
            decay: 3.6,
            gain: 0.55,
            seed: 15,
        }),
        SoundId::SpaceGunShoot => synth_sweep(SweepSpec {
            f0: 1480.0,
            f1: 240.0,
            duration: 0.14,
            wave: SfxWave::SoftSquare,
            noise_mix: 0.06,
            lp_alpha: 0.40,
            decay: 4.5,
            gain: 0.52,
            seed: 17,
        }),
        SoundId::WaterBoltShoot => synth_sweep(SweepSpec {
            f0: 620.0,
            f1: 980.0,
            duration: 0.17,
            wave: SfxWave::Sine,
            noise_mix: 0.22,
            lp_alpha: 0.28,
            decay: 3.4,
            gain: 0.55,
            seed: 18,
        }),
        SoundId::Explosion => synth_sweep(SweepSpec {
            f0: 120.0,
            f1: 28.0,
            duration: 0.48,
            wave: SfxWave::Saw,
            noise_mix: 0.78,
            lp_alpha: 0.14,
            decay: 3.2,
            gain: 0.78,
            seed: 707,
        }),
        SoundId::Stinger => synth_sweep(SweepSpec {
            f0: 1250.0,
            f1: 540.0,
            duration: 0.095,
            wave: SfxWave::Saw,
            noise_mix: 0.18,
            lp_alpha: 0.45,
            decay: 5.0,
            gain: 0.52,
            seed: 29,
        }),
        SoundId::QueenBeeDash => synth_sweep(SweepSpec {
            f0: 310.0,
            f1: 720.0,
            duration: 0.22,
            wave: SfxWave::Saw,
            noise_mix: 0.25,
            lp_alpha: 0.35,
            decay: 2.8,
            gain: 0.58,
            seed: 30,
        }),
        SoundId::DemonScythe => synth_sweep(SweepSpec {
            f0: 690.0,
            f1: 210.0,
            duration: 0.24,
            wave: SfxWave::Saw,
            noise_mix: 0.28,
            lp_alpha: 0.32,
            decay: 2.9,
            gain: 0.58,
            seed: 41,
        }),
        SoundId::FireImpShoot => synth_sweep(SweepSpec {
            f0: 440.0,
            f1: 140.0,
            duration: 0.20,
            wave: SfxWave::SoftSquare,
            noise_mix: 0.42,
            lp_alpha: 0.25,
            decay: 3.8,
            gain: 0.60,
            seed: 42,
        }),
        SoundId::AltarSmash => synth_sweep(SweepSpec {
            f0: 420.0,
            f1: 68.0,
            duration: 0.34,
            wave: SfxWave::Saw,
            noise_mix: 0.68,
            lp_alpha: 0.35,
            decay: 3.6,
            gain: 0.72,
            seed: 43,
        }),

        // Hits, Deaths & Creatures
        SoundId::PlayerHit => synth_sweep(SweepSpec {
            f0: 290.0,
            f1: 110.0,
            duration: 0.13,
            wave: SfxWave::SoftSquare,
            noise_mix: 0.32,
            lp_alpha: 0.28,
            decay: 4.8,
            gain: 0.64,
            seed: 1001,
        }),
        SoundId::PlayerKilled => synth_arpeggio(
            &[392.0, 329.63, 261.63, 196.0],
            0.095,
            SfxWave::SoftSquare,
            0.12,
            0.60,
        ),
        SoundId::NpcHit => synth_sweep(SweepSpec {
            f0: 360.0,
            f1: 145.0,
            duration: 0.085,
            wave: SfxWave::Triangle,
            noise_mix: 0.36,
            lp_alpha: 0.34,
            decay: 6.0,
            gain: 0.58,
            seed: 808,
        }),
        SoundId::NpcKilled => synth_sweep(SweepSpec {
            f0: 320.0,
            f1: 72.0,
            duration: 0.19,
            wave: SfxWave::Saw,
            noise_mix: 0.44,
            lp_alpha: 0.26,
            decay: 3.8,
            gain: 0.62,
            seed: 909,
        }),
        SoundId::SkeletonHit => synth_metallic_ping(980.0, 1470.0, 0.075, 2240.0, 0.55),
        SoundId::SkeletonKilled => synth_sweep(SweepSpec {
            f0: 1120.0,
            f1: 260.0,
            duration: 0.22,
            wave: SfxWave::Triangle,
            noise_mix: 0.52,
            lp_alpha: 0.50,
            decay: 4.0,
            gain: 0.60,
            seed: 14,
        }),
        SoundId::ZombieGroan => synth_roar(RoarSpec {
            f0: 150.0,
            f1: 105.0,
            lfo_hz: 9.0,
            fm_depth: 18.0,
            duration: 0.34,
            grit: 0.22,
            gain: 0.54,
            seed: 606,
        }),
        SoundId::FleshHit => synth_sweep(SweepSpec {
            f0: 210.0,
            f1: 82.0,
            duration: 0.10,
            wave: SfxWave::Triangle,
            noise_mix: 0.52,
            lp_alpha: 0.20,
            decay: 5.5,
            gain: 0.64,
            seed: 44,
        }),

        // Boss Roars & Signatures
        SoundId::Roar => synth_roar(RoarSpec {
            f0: 145.0,
            f1: 68.0,
            lfo_hz: 16.0,
            fm_depth: 26.0,
            duration: 0.52,
            grit: 0.35,
            gain: 0.70,
            seed: 1212,
        }),
        SoundId::BossRoar2 => synth_roar(RoarSpec {
            f0: 185.0,
            f1: 84.0,
            lfo_hz: 22.0,
            fm_depth: 34.0,
            duration: 0.56,
            grit: 0.38,
            gain: 0.70,
            seed: 2727,
        }),
        SoundId::BossRoar3 => synth_roar(RoarSpec {
            f0: 115.0,
            f1: 52.0,
            lfo_hz: 13.0,
            fm_depth: 22.0,
            duration: 0.62,
            grit: 0.42,
            gain: 0.72,
            seed: 2828,
        }),
        SoundId::DeerclopsScream => synth_roar(RoarSpec {
            f0: 360.0,
            f1: 165.0,
            lfo_hz: 28.0,
            fm_depth: 52.0,
            duration: 0.46,
            grit: 0.30,
            gain: 0.66,
            seed: 3333,
        }),
        SoundId::DeerclopsHit => synth_sweep(SweepSpec {
            f0: 240.0,
            f1: 95.0,
            duration: 0.14,
            wave: SfxWave::SoftSquare,
            noise_mix: 0.45,
            lp_alpha: 0.24,
            decay: 4.8,
            gain: 0.64,
            seed: 3434,
        }),
        SoundId::DeerclopsDeath => synth_roar(RoarSpec {
            f0: 280.0,
            f1: 56.0,
            lfo_hz: 18.0,
            fm_depth: 40.0,
            duration: 0.66,
            grit: 0.45,
            gain: 0.72,
            seed: 3535,
        }),
        SoundId::DeerclopsIceAttack => synth_metallic_ping(1420.0, 2180.0, 0.26, 3640.0, 0.60),
        SoundId::DeerclopsRubbleAttack => synth_sweep(SweepSpec {
            f0: 180.0,
            f1: 44.0,
            duration: 0.30,
            wave: SfxWave::Saw,
            noise_mix: 0.70,
            lp_alpha: 0.18,
            decay: 3.4,
            gain: 0.70,
            seed: 3737,
        }),
        SoundId::DeerclopsStep => synth_sweep(SweepSpec {
            f0: 98.0,
            f1: 38.0,
            duration: 0.16,
            wave: SfxWave::Sine,
            noise_mix: 0.42,
            lp_alpha: 0.12,
            decay: 5.5,
            gain: 0.68,
            seed: 3838,
        }),
        SoundId::WallOfFleshRoar => synth_roar(RoarSpec {
            f0: 108.0,
            f1: 48.0,
            lfo_hz: 19.0,
            fm_depth: 28.0,
            duration: 0.65,
            grit: 0.48,
            gain: 0.74,
            seed: 3939,
        }),
        SoundId::WallOfFleshHit => synth_sweep(SweepSpec {
            f0: 190.0,
            f1: 72.0,
            duration: 0.12,
            wave: SfxWave::Saw,
            noise_mix: 0.50,
            lp_alpha: 0.22,
            decay: 5.0,
            gain: 0.65,
            seed: 4040,
        }),
        SoundId::WallOfFleshDeath => synth_roar(RoarSpec {
            f0: 165.0,
            f1: 36.0,
            lfo_hz: 11.0,
            fm_depth: 32.0,
            duration: 0.75,
            grit: 0.55,
            gain: 0.76,
            seed: 4545,
        }),

        // Doors, Chests, Mobility, Shimmer, Pylons & Iconic Gameplay SFX (46..=59)
        SoundId::DoorOpen => {
            let mut rng = SynthRng::new(4646);
            let mut lp = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.16, |_t, p| {
                let freq = 145.0 + 210.0 * p;
                phase += freq * inv_rate;
                let n = rng.next_f32();
                lp += 0.20 * (n - lp);
                let latch = if p < 0.14 {
                    (1.0 - p / 0.14) * SfxWave::SoftSquare.eval(phase * 3.1) * 0.45
                } else {
                    0.0
                };
                let creak = SfxWave::Triangle.eval(phase) * 0.52 + lp * 0.34;
                let env = (p / 0.06).min(1.0) * (-p * 3.6).exp();
                (creak + latch) * env * 0.62
            })
        }
        SoundId::DoorClose => synth_sweep(SweepSpec {
            f0: 275.0,
            f1: 74.0,
            duration: 0.145,
            wave: SfxWave::Triangle,
            noise_mix: 0.50,
            lp_alpha: 0.18,
            decay: 5.2,
            gain: 0.68,
            seed: 4747,
        }),
        SoundId::ChestOpen => {
            let mut rng = SynthRng::new(4848);
            let mut lp = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.21, |t, p| {
                let freq = 190.0 + 185.0 * p;
                phase += freq * inv_rate;
                let n = rng.next_f32();
                lp += 0.25 * (n - lp);
                let latch_click = (TAU * 1640.0 * t).sin() * (-p * 18.0).exp() * 0.55;
                let hinge = (SfxWave::Saw.eval(phase) * 0.28 + lp * 0.32) * (-p * 4.0).exp();
                let glint =
                    (TAU * 1174.66 * t).sin() * (p * 1.4).min(1.0) * (-p * 4.5).exp() * 0.26;
                (latch_click + hinge + glint) * 0.64
            })
        }
        SoundId::WingFlap => {
            let mut rng = SynthRng::new(4949);
            let mut lp = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.18, |_t, p| {
                let freq = 195.0 - 105.0 * p;
                phase += freq * inv_rate;
                let n = rng.next_f32();
                let alpha =
                    (0.14 + 0.22 * (1.0 - (p - 0.35).abs() * 2.0).max(0.0)).clamp(0.08, 0.38);
                lp += alpha * (n - lp);
                let swell = (p / 0.28).min(1.0) * (1.0 - p).powf(0.85);
                let body = SfxWave::Triangle.eval(phase) * 0.30 + lp * 0.85;
                body * swell * 0.62
            })
        }
        SoundId::Dash => synth_sweep(SweepSpec {
            f0: 940.0,
            f1: 175.0,
            duration: 0.165,
            wave: SfxWave::SoftSquare,
            noise_mix: 0.54,
            lp_alpha: 0.42,
            decay: 4.4,
            gain: 0.64,
            seed: 5050,
        }),
        SoundId::Shimmer => synth_arpeggio(
            &[659.25, 830.61, 987.77, 1318.51, 1661.22],
            0.082,
            SfxWave::Sine,
            0.52,
            0.54,
        ),
        SoundId::PylonTeleport => {
            let mut phase = 0.0_f32;
            let mut fifth_phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.36, |t, p| {
                let freq = 360.0 + 1080.0 * p * p;
                phase += freq * inv_rate;
                fifth_phase += freq * 1.5 * inv_rate;
                let fm = 0.38 * (TAU * (freq * 2.0) * t).sin() * (1.0 - p * 0.5);
                let core = (phase * TAU + fm).sin() * 0.58;
                let harmonic = SfxWave::Triangle.eval(fifth_phase) * 0.28;
                let sparkle = (TAU * 2637.02 * t).sin() * (p * 2.0).min(1.0) * 0.18;
                let env = (p / 0.08).min(1.0) * (1.0 - p).powf(0.55);
                (core + harmonic + sparkle) * env * 0.60
            })
        }
        SoundId::WhipCrack => {
            let mut rng = SynthRng::new(5353);
            let mut prev_n = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.19, |_t, p| {
                let freq = 240.0 + 480.0 * p;
                phase += freq * inv_rate;
                let n = rng.next_f32();
                let hp_noise = (n - prev_n) * 0.5;
                prev_n = n;
                let swoosh =
                    SfxWave::Triangle.eval(phase) * (1.0 - (p - 0.35).abs() * 2.4).max(0.0) * 0.42;
                let crack = if p >= 0.52 {
                    let local = (p - 0.52) / 0.48;
                    let burst = (-local * 14.0).exp();
                    (hp_noise * 1.15 + SfxWave::Saw.eval(phase * 3.5) * 0.45) * burst
                } else {
                    0.0
                };
                (swoosh + crack).clamp(-1.0, 1.0) * 0.72
            })
        }
        SoundId::GunShoot => {
            let mut rng = SynthRng::new(5454);
            let mut lp = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.155, |_t, p| {
                let freq = 350.0 * (-p * 9.0).exp() + 54.0;
                phase += freq * inv_rate;
                let n = rng.next_f32();
                lp += 0.55 * (n - lp);
                let crack = n * (-p * 24.0).exp() * 0.65;
                let body = (SfxWave::SoftSquare.eval(phase) * 0.55 + lp * 0.65) * (-p * 7.0).exp();
                ((crack + body) * 1.2).tanh() * 0.72
            })
        }
        SoundId::Drown => {
            let mut rng = SynthRng::new(5555);
            let mut lp = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.32, |t, p| {
                let wobble = (TAU * 13.5 * t).sin() * 34.0;
                let freq = (165.0 - 90.0 * p + wobble).max(48.0);
                phase += freq * inv_rate;
                let n = rng.next_f32();
                lp += 0.09 * (n - lp);
                let bubble = SfxWave::Sine.eval(phase) * 0.62 + lp * 0.48;
                let env = (p / 0.08).min(1.0) * (1.0 - p).powf(0.65);
                bubble * env * 0.66
            })
        }
        SoundId::MagicMirror => synth_arpeggio(
            &[523.25, 659.25, 783.99, 1046.50, 1567.98],
            0.078,
            SfxWave::Triangle,
            0.46,
            0.55,
        ),
        SoundId::Clentaminator => {
            let mut rng = SynthRng::new(5757);
            let mut lp = 0.0_f32;
            let mut phase = 0.0_f32;
            let inv_rate = 1.0 / STANDALONE_SAMPLE_RATE as f32;
            render_mono_sfx(0.26, |_t, p| {
                let freq = 620.0 - 85.0 * p;
                phase += freq * inv_rate;
                let n = rng.next_f32();
                lp += 0.48 * (n - lp);
                let mist = n - lp * 0.35;
                let jet = SfxWave::Sine.eval(phase) * 0.16 + mist * 0.78;
                let env = (p / 0.10).min(1.0) * (1.0 - p).powf(0.50);
                jet * env * 0.58
            })
        }
        SoundId::BannerAward => synth_arpeggio(
            &[523.25, 659.25, 783.99, 1046.50],
            0.092,
            SfxWave::SoftSquare,
            0.34,
            0.58,
        ),
        SoundId::LifeFruit => synth_arpeggio(
            &[587.33, 739.99, 880.0, 1174.66, 1479.98],
            0.078,
            SfxWave::Sine,
            0.44,
            0.56,
        ),
    }
}

// -----------------------------------------------------------------------------
// Real-Time Stereo PCM16 Software Mixer (Simultaneous SFX + Music)
// -----------------------------------------------------------------------------

struct SfxVoice {
    samples: Vec<i16>,
    channels: u16,
    step: f64,
    pos: f64,
    gain: f32,
    pre_scaled: bool,
}

impl SfxVoice {
    fn from_decoded(decoded: DecodedPcm16, gain: f32, pre_scaled: bool) -> Option<Self> {
        let channels = decoded.channels.max(1);
        let frame_count = decoded.samples.len() / usize::from(channels);
        if frame_count == 0 {
            return None;
        }
        let step = f64::from(decoded.sample_rate.max(1)) / f64::from(MIXER_SAMPLE_RATE);
        Some(Self {
            samples: decoded.samples,
            channels,
            step,
            pos: 0.0,
            gain: gain.clamp(0.0, 1.0),
            pre_scaled,
        })
    }

    fn frame_count(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }

    fn sample_and_advance(&mut self) -> Option<(f32, f32)> {
        let frames = self.frame_count();
        let idx0 = self.pos as usize;
        if idx0 >= frames {
            return None;
        }
        let idx1 = (idx0 + 1).min(frames - 1);
        let frac = (self.pos - idx0 as f64) as f32;
        self.pos += self.step;

        let ch = usize::from(self.channels);
        let inv_scale = 1.0 / f32::from(i16::MAX);
        if ch == 1 {
            let s0 = f32::from(self.samples[idx0]) * inv_scale;
            let s1 = f32::from(self.samples[idx1]) * inv_scale;
            let s = s0 + (s1 - s0) * frac;
            Some((s, s))
        } else {
            let l0 = f32::from(self.samples[idx0 * ch]) * inv_scale;
            let l1 = f32::from(self.samples[idx1 * ch]) * inv_scale;
            let r0 = f32::from(self.samples[idx0 * ch + 1]) * inv_scale;
            let r1 = f32::from(self.samples[idx1 * ch + 1]) * inv_scale;
            Some((l0 + (l1 - l0) * frac, r0 + (r1 - r0) * frac))
        }
    }

    fn is_finished(&self) -> bool {
        (self.pos as usize) >= self.frame_count()
    }
}

#[inline]
fn soft_limit(x: f32) -> f32 {
    let abs = x.abs();
    if abs <= 0.85 {
        x
    } else {
        x.signum() * (0.85 + 0.15 * ((abs - 0.85) / 0.15).tanh())
    }
}

/// Crossfade duration in seconds used when blending retail wave bank music streams.
const RETAIL_MUSIC_CROSSFADE_SECONDS: f32 = 0.35;

/// Maps a Terraria `MusicTrack` (1-based `MusicID`) to its 0-based `Wave Bank.xwb` entry index.
#[inline]
pub fn music_track_wave_bank_index(track: MusicTrack) -> Option<usize> {
    (track.id() as usize).checked_sub(1)
}

/// Converts and resamples interleaved PCM16 audio (`sample_rate`, `channels`) into
/// interleaved stereo PCM16 at [`MIXER_SAMPLE_RATE`] (`22_050` Hz, 2 channels).
///
/// - Mono (`channels == 1`) is duplicated cleanly onto both left and right channels.
/// - Stereo (`channels == 2`) preserves left/right separation.
/// - Multi-channel streams (`channels > 2`) extract the front-left/front-right stereo pair.
/// - Exact 2:1 downsampling (e.g. Terraria's 44,100 Hz retail wave bank -> 22,050 Hz mixer)
///   uses a 2-sample box average to attenuate high-frequency aliasing.
/// - Arbitrary sample rates use linear interpolation.
pub fn resample_pcm16_to_mixer_stereo(
    sample_rate: u32,
    channels: u16,
    samples: &[i16],
) -> Vec<i16> {
    if sample_rate == 0 || channels == 0 || samples.is_empty() {
        return Vec::new();
    }
    let ch = usize::from(channels);
    let src_frames = samples.len() / ch;
    if src_frames == 0 {
        return Vec::new();
    }

    if sample_rate == MIXER_SAMPLE_RATE {
        if ch == 2 {
            return samples[..src_frames * 2].to_vec();
        }
        let mut out = Vec::with_capacity(src_frames * 2);
        if ch == 1 {
            for &s in &samples[..src_frames] {
                out.push(s);
                out.push(s);
            }
        } else {
            for frame in 0..src_frames {
                out.push(samples[frame * ch]);
                out.push(samples[frame * ch + 1]);
            }
        }
        return out;
    }

    // Fast, anti-aliased 2:1 downsampling path for 44,100 Hz -> 22,050 Hz retail Terraria tracks.
    if sample_rate == MIXER_SAMPLE_RATE * 2 {
        let dst_frames = (src_frames / 2).max(1);
        let mut out = Vec::with_capacity(dst_frames * 2);
        for dst in 0..dst_frames {
            let f0 = dst * 2;
            let f1 = (f0 + 1).min(src_frames - 1);
            if ch == 1 {
                let avg = ((i32::from(samples[f0]) + i32::from(samples[f1])) / 2) as i16;
                out.push(avg);
                out.push(avg);
            } else {
                let avg_l =
                    ((i32::from(samples[f0 * ch]) + i32::from(samples[f1 * ch])) / 2) as i16;
                let avg_r = ((i32::from(samples[f0 * ch + 1]) + i32::from(samples[f1 * ch + 1]))
                    / 2) as i16;
                out.push(avg_l);
                out.push(avg_r);
            }
        }
        return out;
    }

    let dst_frames = (((src_frames as u128) * u128::from(MIXER_SAMPLE_RATE))
        / u128::from(sample_rate))
    .max(1) as usize;
    let step = f64::from(sample_rate) / f64::from(MIXER_SAMPLE_RATE);
    let mut out = Vec::with_capacity(dst_frames * 2);

    for dst in 0..dst_frames {
        let src_pos = dst as f64 * step;
        let idx0 = (src_pos as usize).min(src_frames - 1);
        let idx1 = (idx0 + 1).min(src_frames - 1);
        let frac = (src_pos - idx0 as f64) as f32;

        if ch == 1 {
            let s0 = f32::from(samples[idx0]);
            let s1 = f32::from(samples[idx1]);
            let s = (s0 + (s1 - s0) * frac)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            out.push(s);
            out.push(s);
        } else {
            let l0 = f32::from(samples[idx0 * ch]);
            let l1 = f32::from(samples[idx1 * ch]);
            let r0 = f32::from(samples[idx0 * ch + 1]);
            let r1 = f32::from(samples[idx1 * ch + 1]);
            let l = (l0 + (l1 - l0) * frac)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            let r = (r0 + (r1 - r0) * frac)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            out.push(l);
            out.push(r);
        }
    }

    out
}

/// Looping stereo PCM16 music stream decoded on demand from an attached retail `Wave Bank.xwb`.
struct RetailMusicStream {
    samples: Arc<[i16]>,
    frame_pos: usize,
    loop_start: usize,
    loop_end: usize,
    total_frames_played: u64,
}

impl RetailMusicStream {
    fn new(samples: Vec<i16>, loop_start: usize, loop_end: usize) -> Option<Self> {
        let frames = samples.len() / 2;
        if frames == 0 {
            return None;
        }
        let clamped_start = loop_start.min(frames - 1);
        let clamped_end = if loop_end > clamped_start && loop_end <= frames {
            loop_end
        } else {
            frames
        };
        Some(Self {
            samples: samples.into(),
            frame_pos: 0,
            loop_start: clamped_start,
            loop_end: clamped_end,
            total_frames_played: 0,
        })
    }

    #[inline]
    fn next_stereo_frame(&mut self) -> (f32, f32) {
        let frames = self.samples.len() / 2;
        if frames == 0 {
            return (0.0, 0.0);
        }
        let idx = self.frame_pos % frames;
        let inv = 1.0 / f32::from(i16::MAX);
        let l = f32::from(self.samples[idx * 2]) * inv;
        let r = f32::from(self.samples[idx * 2 + 1]) * inv;
        self.frame_pos += 1;
        if self.frame_pos >= self.loop_end {
            self.frame_pos = self.loop_start;
        }
        self.total_frames_played = self.total_frames_played.wrapping_add(1);
        (l, r)
    }
}

/// Real-time stereo PCM16 mixer combining multiple simultaneous SFX cues and looping music.
pub struct AudioMixer {
    master_volume: f32,
    sfx_volume: f32,
    music_volume: f32,
    muted: bool,
    voices: Vec<SfxVoice>,
    music: MusicManager,
    current_track: Option<MusicTrack>,
    retail_music: Option<RetailMusicStream>,
    previous_retail_music: Option<RetailMusicStream>,
    retail_fade_progress: f32,
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            sfx_volume: 0.8,
            music_volume: 0.6,
            muted: false,
            voices: Vec::new(),
            music: MusicManager::new(),
            current_track: None,
            retail_music: None,
            previous_retail_music: None,
            retail_fade_progress: 1.0,
        }
    }
}

impl AudioMixer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates live volume controls and mute state.
    pub fn set_volumes(&mut self, master: f32, sfx: f32, music: f32, muted: bool) {
        self.master_volume = if master.is_finite() {
            master.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.sfx_volume = if sfx.is_finite() {
            sfx.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.music_volume = if music.is_finite() {
            music.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.muted = muted;
    }

    fn push_voice(&mut self, voice: SfxVoice) {
        if self.voices.len() >= MAX_ACTIVE_SFX_VOICES {
            self.voices.remove(0);
        }
        self.voices.push(voice);
    }

    /// Enqueues a WAV buffer whose PCM16 samples have already been scaled by effective gain.
    pub fn push_wav_pre_scaled(&mut self, wav: &[u8]) -> bool {
        let Some(decoded) = decode_wav_pcm16(wav) else {
            return false;
        };
        let Some(voice) = SfxVoice::from_decoded(decoded, 1.0, true) else {
            return false;
        };
        self.push_voice(voice);
        true
    }

    /// Enqueues a raw WAV buffer to be scaled dynamically by `master_volume * sfx_volume * gain`.
    pub fn push_wav_with_gain(&mut self, wav: &[u8], spatial_gain: f32) -> bool {
        let Some(decoded) = decode_wav_pcm16(wav) else {
            return false;
        };
        let Some(voice) = SfxVoice::from_decoded(decoded, spatial_gain, false) else {
            return false;
        };
        self.push_voice(voice);
        true
    }

    /// Enqueues stereo interleaved PCM16 samples at [`MIXER_SAMPLE_RATE`] scaled dynamically by
    /// `master_volume * sfx_volume * spatial_gain`.
    pub fn push_stereo_pcm16(&mut self, samples: Vec<i16>, spatial_gain: f32) -> bool {
        let decoded = DecodedPcm16 {
            sample_rate: MIXER_SAMPLE_RATE,
            channels: 2,
            samples,
        };
        let Some(voice) = SfxVoice::from_decoded(decoded, spatial_gain, false) else {
            return false;
        };
        self.push_voice(voice);
        true
    }

    pub fn set_music_track(&mut self, track: Option<MusicTrack>) {
        if self.current_track == track && self.retail_music.is_none() {
            return;
        }
        self.set_music_track_with_retail(track, None);
    }

    fn set_music_track_with_retail(
        &mut self,
        track: Option<MusicTrack>,
        retail: Option<RetailMusicStream>,
    ) {
        let switching_to_retail = retail.is_some();
        let had_retail = self.retail_music.is_some();
        self.current_track = track;
        if had_retail || switching_to_retail {
            self.previous_retail_music = self.retail_music.take();
            self.retail_music = retail;
            self.retail_fade_progress = 0.0;
        }
        // When a retail XWB stream owns playback, fade out synthesized music smoothly;
        // otherwise hand off directly to the standalone chiptune synthesizer.
        if switching_to_retail {
            self.music.set_track(None);
        } else {
            self.music.set_track(track);
        }
    }

    pub fn current_music_track(&self) -> Option<MusicTrack> {
        self.current_track
    }

    /// Returns `true` when the active background music track is streaming from an attached retail `.xwb`.
    pub fn is_playing_retail_music(&self) -> bool {
        self.retail_music.is_some()
    }

    pub fn set_music_paused(&mut self, paused: bool) {
        self.music.set_paused(paused);
    }

    pub fn is_music_paused(&self) -> bool {
        self.music.is_paused()
    }

    pub fn music_sample_position(&self) -> u64 {
        if let Some(stream) = &self.retail_music {
            stream.total_frames_played
        } else {
            self.music.sample_position()
        }
    }

    pub fn active_sfx_count(&self) -> usize {
        self.voices.len()
    }

    #[inline]
    fn next_music_stereo_frame(&mut self) -> (f32, f32) {
        if self.music.is_paused() {
            return (0.0, 0.0);
        }
        let (synth_l, synth_r) = self.music.next_stereo_frame();
        if self.retail_music.is_none() && self.previous_retail_music.is_none() {
            return (synth_l, synth_r);
        }
        let fade_step = 1.0 / (MIXER_SAMPLE_RATE as f32 * RETAIL_MUSIC_CROSSFADE_SECONDS).max(1.0);
        if self.retail_fade_progress < 1.0 {
            self.retail_fade_progress = (self.retail_fade_progress + fade_step).min(1.0);
        }
        let f = self.retail_fade_progress;
        let (cur_l, cur_r) = self
            .retail_music
            .as_mut()
            .map_or((0.0, 0.0), RetailMusicStream::next_stereo_frame);
        let (prev_l, prev_r) = if f < 1.0 {
            self.previous_retail_music
                .as_mut()
                .map_or((0.0, 0.0), RetailMusicStream::next_stereo_frame)
        } else {
            self.previous_retail_music = None;
            (0.0, 0.0)
        };
        (
            synth_l + prev_l * (1.0 - f) + cur_l * f,
            synth_r + prev_r * (1.0 - f) + cur_r * f,
        )
    }

    /// Renders stereo interleaved PCM16 samples into `out` (each stereo frame is `[left, right]`).
    pub fn mix_stereo_i16(&mut self, out: &mut [i16]) {
        if self.voices.is_empty()
            && self.music.current_track.is_none()
            && self.music.fade_progress >= 1.0
            && self.retail_music.is_none()
            && self.previous_retail_music.is_none()
        {
            out.fill(0);
            return;
        }

        let music_gain = if self.muted {
            0.0
        } else {
            (self.master_volume * self.music_volume).clamp(0.0, 1.0)
        };
        let live_sfx_gain = if self.muted {
            0.0
        } else {
            (self.master_volume * self.sfx_volume).clamp(0.0, 1.0)
        };

        for pair in out.as_chunks_mut::<2>().0 {
            let (ml, mr) = self.next_music_stereo_frame();
            let mut sum_l = ml * music_gain;
            let mut sum_r = mr * music_gain;

            for voice in &mut self.voices {
                if let Some((vl, vr)) = voice.sample_and_advance() {
                    let g = if self.muted {
                        0.0
                    } else if voice.pre_scaled {
                        voice.gain
                    } else {
                        voice.gain * live_sfx_gain
                    };
                    sum_l += vl * g;
                    sum_r += vr * g;
                }
            }

            if self.muted {
                pair[0] = 0;
                pair[1] = 0;
            } else {
                pair[0] = (soft_limit(sum_l) * f32::from(i16::MAX))
                    .round()
                    .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                    as i16;
                pair[1] = (soft_limit(sum_r) * f32::from(i16::MAX))
                    .round()
                    .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                    as i16;
            }
        }

        self.voices.retain(|v| !v.is_finished());
    }
}

// -----------------------------------------------------------------------------
// Windows `winmm` waveOut Real-Time Stereo Output Thread
// -----------------------------------------------------------------------------

#[cfg(windows)]
mod win_audio {
    use super::{AudioMixer, MIXER_SAMPLE_RATE};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc, Mutex};
    use std::thread::JoinHandle;
    use std::time::Duration;

    type HWaveOut = *mut c_void;
    type MmResult = u32;

    const MMSYSERR_NOERROR: MmResult = 0;
    pub const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
    const WAVE_FORMAT_PCM: u16 = 1;
    const CALLBACK_NULL: u32 = 0;
    const WHDR_DONE: u32 = 0x0000_0001;

    const NUM_BUFFERS: usize = 4;
    const FRAMES_PER_BUFFER: usize = 512;
    const SAMPLES_PER_BUFFER: usize = FRAMES_PER_BUFFER * 2;

    #[allow(dead_code, non_snake_case)]
    #[repr(C, packed)]
    struct WaveFormatEx {
        wFormatTag: u16,
        nChannels: u16,
        nSamplesPerSec: u32,
        nAvgBytesPerSec: u32,
        nBlockAlign: u16,
        wBitsPerSample: u16,
        cbSize: u16,
    }

    #[allow(dead_code, non_snake_case)]
    #[repr(C)]
    struct WaveHdr {
        lpData: *mut u8,
        dwBufferLength: u32,
        dwBytesRecorded: u32,
        dwUser: usize,
        dwFlags: u32,
        dwLoops: u32,
        lpNext: *mut WaveHdr,
        reserved: usize,
    }

    #[allow(non_snake_case)]
    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            phwo: *mut HWaveOut,
            uDeviceID: u32,
            pwfx: *const WaveFormatEx,
            dwCallback: usize,
            dwInstance: usize,
            fdwOpen: u32,
        ) -> MmResult;
        fn waveOutPrepareHeader(hwo: HWaveOut, pwh: *mut WaveHdr, cbwh: u32) -> MmResult;
        fn waveOutWrite(hwo: HWaveOut, pwh: *mut WaveHdr, cbwh: u32) -> MmResult;
        fn waveOutUnprepareHeader(hwo: HWaveOut, pwh: *mut WaveHdr, cbwh: u32) -> MmResult;
        fn waveOutReset(hwo: HWaveOut) -> MmResult;
        fn waveOutClose(hwo: HWaveOut) -> MmResult;
    }

    struct BufferSlot {
        samples: Box<[i16]>,
        hdr: Box<WaveHdr>,
        prepared: bool,
    }

    impl BufferSlot {
        fn new() -> Self {
            let mut samples = vec![0i16; SAMPLES_PER_BUFFER].into_boxed_slice();
            let hdr = Box::new(WaveHdr {
                lpData: samples.as_mut_ptr().cast::<u8>(),
                dwBufferLength: (samples.len() * std::mem::size_of::<i16>()) as u32,
                dwBytesRecorded: 0,
                dwUser: 0,
                dwFlags: 0,
                dwLoops: 0,
                lpNext: std::ptr::null_mut(),
                reserved: 0,
            });
            Self {
                samples,
                hdr,
                prepared: false,
            }
        }
    }

    pub struct WaveOutHandle {
        shutdown: Arc<AtomicBool>,
        thread: Option<JoinHandle<()>>,
    }

    impl Drop for WaveOutHandle {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::Release);
            if let Some(handle) = self.thread.take() {
                let _ = handle.join();
            }
        }
    }

    /// Starts the real-time `waveOut` stereo mixer thread for `device_id`.
    /// Returns `Err(mmresult)` cleanly if no audio output device is available.
    pub fn try_start_wave_out(
        mixer: Arc<Mutex<AudioMixer>>,
        device_id: u32,
    ) -> Result<WaveOutHandle, MmResult> {
        let shutdown = Arc::new(AtomicBool::new(false));
        let shutdown_thread = Arc::clone(&shutdown);
        let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), MmResult>>(1);

        let thread = std::thread::Builder::new()
            .name("horizon-t-audio-mixer".to_string())
            .spawn(move || {
                let wfx = WaveFormatEx {
                    wFormatTag: WAVE_FORMAT_PCM,
                    nChannels: 2,
                    nSamplesPerSec: MIXER_SAMPLE_RATE,
                    nAvgBytesPerSec: MIXER_SAMPLE_RATE * 4,
                    nBlockAlign: 4,
                    wBitsPerSample: 16,
                    cbSize: 0,
                };

                let mut hwo: HWaveOut = std::ptr::null_mut();
                let open_res =
                    unsafe { waveOutOpen(&mut hwo, device_id, &wfx, 0, 0, CALLBACK_NULL) };
                if open_res != MMSYSERR_NOERROR || hwo.is_null() {
                    let err = if open_res == MMSYSERR_NOERROR {
                        1
                    } else {
                        open_res
                    };
                    let _ = init_tx.send(Err(err));
                    return;
                }
                let _ = init_tx.send(Ok(()));

                let hdr_size = std::mem::size_of::<WaveHdr>() as u32;
                let mut slots: Vec<BufferSlot> =
                    (0..NUM_BUFFERS).map(|_| BufferSlot::new()).collect();

                let mut stream_ok = true;
                for slot in &mut slots {
                    {
                        let mut guard = mixer.lock().unwrap_or_else(|e| e.into_inner());
                        guard.mix_stereo_i16(&mut slot.samples);
                    }
                    slot.hdr.lpData = slot.samples.as_mut_ptr().cast::<u8>();
                    slot.hdr.dwBufferLength =
                        (slot.samples.len() * std::mem::size_of::<i16>()) as u32;
                    slot.hdr.dwFlags = 0;
                    slot.hdr.dwLoops = 0;

                    let hdr_ptr = slot.hdr.as_mut() as *mut WaveHdr;
                    let prep = unsafe { waveOutPrepareHeader(hwo, hdr_ptr, hdr_size) };
                    if prep != MMSYSERR_NOERROR {
                        stream_ok = false;
                        break;
                    }
                    slot.prepared = true;
                    let write = unsafe { waveOutWrite(hwo, hdr_ptr, hdr_size) };
                    if write != MMSYSERR_NOERROR {
                        stream_ok = false;
                        break;
                    }
                }

                while stream_ok && !shutdown_thread.load(Ordering::Acquire) {
                    let mut submitted_any = false;
                    for slot in &mut slots {
                        let flags = unsafe { std::ptr::read_volatile(&slot.hdr.dwFlags) };
                        if (flags & WHDR_DONE) == 0 {
                            continue;
                        }
                        let hdr_ptr = slot.hdr.as_mut() as *mut WaveHdr;
                        if slot.prepared {
                            unsafe {
                                waveOutUnprepareHeader(hwo, hdr_ptr, hdr_size);
                            }
                            slot.prepared = false;
                        }

                        {
                            let mut guard = mixer.lock().unwrap_or_else(|e| e.into_inner());
                            guard.mix_stereo_i16(&mut slot.samples);
                        }

                        slot.hdr.lpData = slot.samples.as_mut_ptr().cast::<u8>();
                        slot.hdr.dwBufferLength =
                            (slot.samples.len() * std::mem::size_of::<i16>()) as u32;
                        slot.hdr.dwFlags = 0;
                        slot.hdr.dwLoops = 0;

                        let prep = unsafe { waveOutPrepareHeader(hwo, hdr_ptr, hdr_size) };
                        if prep != MMSYSERR_NOERROR {
                            stream_ok = false;
                            break;
                        }
                        slot.prepared = true;
                        let write = unsafe { waveOutWrite(hwo, hdr_ptr, hdr_size) };
                        if write != MMSYSERR_NOERROR {
                            stream_ok = false;
                            break;
                        }
                        submitted_any = true;
                    }

                    if !submitted_any {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                }

                unsafe {
                    waveOutReset(hwo);
                    for slot in &mut slots {
                        if slot.prepared {
                            let hdr_ptr = slot.hdr.as_mut() as *mut WaveHdr;
                            waveOutUnprepareHeader(hwo, hdr_ptr, hdr_size);
                            slot.prepared = false;
                        }
                    }
                    waveOutClose(hwo);
                }
            })
            .map_err(|_| 1u32)?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(WaveOutHandle {
                shutdown,
                thread: Some(thread),
            }),
            Ok(Err(code)) => {
                let _ = thread.join();
                Err(code)
            }
            Err(_) => {
                let _ = thread.join();
                Err(1)
            }
        }
    }
}

#[cfg(windows)]
#[allow(dead_code)]
enum OutputState {
    NotStarted,
    Active(win_audio::WaveOutHandle),
    Unavailable,
}

const MIN_AUDIBLE_GAIN: f32 = 0.001;
const UNITY_GAIN_THRESHOLD: f32 = 0.999;

pub struct AudioEngine {
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub muted: bool,
    sound_buffers: HashMap<SoundId, Vec<u8>>,
    retail_sounds_dir: Option<PathBuf>,
    lazy_sound_cache: HashMap<String, Vec<i16>>,
    missing_sounds: HashSet<String>,
    wave_bank: Option<Arc<XwbReader>>,
    active_music_id: Option<u16>,
    mixer: Arc<Mutex<AudioMixer>>,
    #[cfg(windows)]
    output: Mutex<OutputState>,
    headless: bool,
}

impl Default for AudioEngine {
    fn default() -> Self {
        let mut engine = Self {
            master_volume: 1.0,
            sfx_volume: 0.8,
            music_volume: 0.6,
            muted: false,
            sound_buffers: HashMap::new(),
            retail_sounds_dir: None,
            lazy_sound_cache: HashMap::new(),
            missing_sounds: HashSet::new(),
            wave_bank: None,
            active_music_id: None,
            mixer: Arc::new(Mutex::new(AudioMixer::new())),
            #[cfg(windows)]
            output: Mutex::new(OutputState::NotStarted),
            headless: false,
        };
        engine.load_standalone_sounds();
        engine.sync_volumes();
        engine
    }
}

impl AudioEngine {
    /// Creates an audio engine pre-populated with standalone synthesized retro sound effects.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an audio engine explicitly configured with standalone synthesized sound effects.
    pub fn new_standalone() -> Self {
        Self::new()
    }

    /// Creates a standalone audio engine with OS device output disabled (safe for headless tests/servers).
    pub fn new_headless() -> Self {
        let mut engine = Self::new();
        engine.headless = true;
        engine
    }

    /// Synthesizes and loads built-in PCM16 mono 22050 Hz WAV buffers for every `SoundId`.
    pub fn load_standalone_sounds(&mut self) {
        for &id in SoundId::ALL {
            self.sound_buffers.insert(id, synthesize_sound_wav(id));
        }
    }

    /// Loads essential authentic sound effects from the Terraria Sounds directory, overriding
    /// standalone synthesized buffers whenever authentic `.xnb` files are available, and attaches
    /// `sounds_dir` for lazy on-demand loading of all remaining retail `Content/Sounds/*.xnb`
    /// cues.
    pub fn load_essential_sounds(&mut self, sounds_dir: &Path) {
        if self.retail_sounds_dir.as_deref() != Some(sounds_dir) {
            self.retail_sounds_dir = Some(sounds_dir.to_path_buf());
            self.lazy_sound_cache.clear();
            self.missing_sounds.clear();
        }
        let sound_mappings = [
            (SoundId::ItemSwing, "Item_1.xnb"),
            (SoundId::MechanicalToggle, "Mech_0.xnb"),
            (SoundId::Dig, "Dig_0.xnb"),
            (SoundId::PlayerHit, "Player_Hit_0.xnb"),
            (SoundId::PlayerJump, "Double_Jump.xnb"),
            (SoundId::Splash, "Splash_0.xnb"),
            (SoundId::MenuOpen, "Menu_Open.xnb"),
            (SoundId::MenuClose, "Menu_Close.xnb"),
            (SoundId::MenuTick, "Menu_Tick.xnb"),
            (SoundId::Explosion, "Item_14.xnb"),
            (SoundId::NpcHit, "NPC_Hit_1.xnb"),
            (SoundId::NpcKilled, "NPC_Killed_1.xnb"),
            (SoundId::Coins, "Coins.xnb"),
            (SoundId::Pickup, "Grab.xnb"),
            (SoundId::PotionDrink, "Item_3.xnb"),
            (SoundId::ZombieGroan, "Zombie_0.xnb"),
            (SoundId::BowShoot, "Item_5.xnb"),
            (SoundId::Roar, "Roar_0.xnb"),
            (SoundId::BossRoar2, "Roar_1.xnb"),
            (SoundId::SkeletonHit, "NPC_Hit_2.xnb"),
            (SoundId::SkeletonKilled, "NPC_Killed_2.xnb"),
            (SoundId::MagicShoot, "Item_8.xnb"),
            (SoundId::ManaRestore, "Item_29.xnb"),
            (SoundId::SpaceGunShoot, "Item_12.xnb"),
            (SoundId::WaterBoltShoot, "Item_21.xnb"),
            (SoundId::PlayerKilled, "Player_Killed.xnb"),
            (SoundId::Tink, "Tink_0.xnb"),
            (SoundId::Shatter, "Shatter.xnb"),
            (SoundId::BossRoar3, "Roar_2.xnb"),
            (SoundId::Stinger, "Item_17.xnb"),
            (SoundId::QueenBeeDash, "Item_97.xnb"),
            (SoundId::Reforge, "Custom/best_reforge.xnb"),
            (SoundId::BestReforge, "Custom/best_reforge.xnb"),
            (SoundId::DeerclopsScream, "Custom/deerclops_scream_0.xnb"),
            (SoundId::DeerclopsHit, "Custom/deerclops_hit_0.xnb"),
            (SoundId::DeerclopsDeath, "Custom/deerclops_death.xnb"),
            (
                SoundId::DeerclopsIceAttack,
                "Custom/deerclops_ice_attack_0.xnb",
            ),
            (
                SoundId::DeerclopsRubbleAttack,
                "Custom/deerclops_rubble_attack.xnb",
            ),
            (SoundId::DeerclopsStep, "Custom/deerclops_step.xnb"),
            (SoundId::WallOfFleshRoar, "Roar_0.xnb"),
            (SoundId::WallOfFleshHit, "NPC_Hit_8.xnb"),
            (SoundId::DemonScythe, "Item_8.xnb"),
            (SoundId::FireImpShoot, "Item_20.xnb"),
            (SoundId::AltarSmash, "Shatter.xnb"),
            (SoundId::FleshHit, "NPC_Hit_8.xnb"),
            (SoundId::WallOfFleshDeath, "NPC_Killed_10.xnb"),
            (SoundId::DoorOpen, "Door_Opened.xnb"),
            (SoundId::DoorClose, "Door_Closed.xnb"),
            (SoundId::ChestOpen, "Unlock.xnb"),
            (SoundId::WingFlap, "Item_32.xnb"),
            (SoundId::Dash, "Item_24.xnb"),
            (SoundId::Shimmer, "Item_176.xnb"),
            (SoundId::Shimmer, "Shimmer1.xnb"),
            (SoundId::PylonTeleport, "Item_6.xnb"),
            (SoundId::WhipCrack, "Item_153.xnb"),
            (SoundId::GunShoot, "Item_11.xnb"),
            (SoundId::Drown, "Drown.xnb"),
            (SoundId::MagicMirror, "Item_6.xnb"),
            (SoundId::Clentaminator, "Item_34.xnb"),
            (SoundId::BannerAward, "MaxMana.xnb"),
            (SoundId::LifeFruit, "Item_4.xnb"),
        ];

        for (id, filename) in sound_mappings {
            let path = filename
                .split('/')
                .fold(sounds_dir.to_path_buf(), |acc, part| acc.join(part));
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(wav) = XnbReader::read_sound_effect(&bytes) {
                    tracing::info!("Loaded authentic sound {:?} ({} KB)", id, wav.len() / 1024);
                    self.sound_buffers.insert(id, wav);
                }
            }
        }
    }

    /// Loads the 60 essential authentic retail sound effects from `sounds_dir` and enables lazy
    /// on-demand decoding for all remaining retail `.xnb` files under `sounds_dir` (including
    /// styled `Item_*`, `NPC_Hit_*`, `NPC_Killed_*`, `Zombie_*`, `Research_*`, `Thunder_*`, and
    /// `Custom/*` cues).
    pub fn load_retail_sounds_from_dir(&mut self, sounds_dir: &Path) {
        self.load_essential_sounds(sounds_dir);
    }

    /// Detaches any retail `Content/Sounds/` directory and clears lazy/negative sound caches,
    /// restoring strict zero-disk-probe standalone sound playback.
    pub fn clear_retail_sounds_dir(&mut self) {
        self.retail_sounds_dir = None;
        self.lazy_sound_cache.clear();
        self.missing_sounds.clear();
    }

    /// Returns `true` when a retail `Content/Sounds/` directory is attached for lazy SFX loading.
    #[inline]
    pub fn has_retail_sounds_dir(&self) -> bool {
        self.retail_sounds_dir.is_some()
    }

    /// Returns the number of lazily decoded retail sound stems currently cached in memory.
    #[inline]
    pub fn lazy_sound_cache_len(&self) -> usize {
        self.lazy_sound_cache.len()
    }

    /// Returns `true` if `stem` has already been lazily decoded and cached in memory.
    pub fn is_lazy_sound_cached(&self, stem: &str) -> bool {
        let clean = stem.strip_suffix(".xnb").unwrap_or(stem);
        self.lazy_sound_cache.contains_key(clean)
    }

    /// Returns the number of retail sound stems negatively cached as missing on disk.
    #[inline]
    pub fn missing_sound_count(&self) -> usize {
        self.missing_sounds.len()
    }

    /// Returns `true` if `stem` was probed in `retail_sounds_dir` and negatively cached as missing.
    pub fn is_sound_marked_missing(&self, stem: &str) -> bool {
        let clean = stem.strip_suffix(".xnb").unwrap_or(stem);
        self.missing_sounds.contains(clean)
    }

    /// Maps a Terraria 1.4.5.0 `SoundID` and `style` to its canonical retail filename stem.
    #[inline]
    pub fn sound_stem_for_id_and_style(sound_id: u16, style: u16) -> Option<String> {
        sound_stem_for_id_and_style(sound_id, style)
    }

    /// Lazily opens a retail Terraria `Content/Wave Bank.xwb` archive for on-demand music decoding.
    ///
    /// Only reads the compact header and entry metadata tables (never buffering the ~495 MB
    /// wave payload into RAM), and is strictly opt-in so standalone mode performs zero disk probes.
    /// Returns the number of wave entries present in the opened bank.
    pub fn load_retail_wave_bank(&mut self, wave_bank_path: &Path) -> Result<usize, String> {
        let reader = XwbReader::open(wave_bank_path)?;
        Ok(self.attach_retail_wave_bank(reader))
    }

    /// Attaches an already-opened [`XwbReader`] to this engine and returns its entry count.
    ///
    /// If a music track is already playing, attempts to upgrade live playback to the matching
    /// retail wave bank entry (falling back seamlessly to synthesized chiptune if unsupported).
    pub fn attach_retail_wave_bank(&mut self, reader: XwbReader) -> usize {
        let entry_count = reader.entry_count();
        let bank = Arc::new(reader);
        self.wave_bank = Some(Arc::clone(&bank));

        let active_track = self.current_music_track();
        if let Some(track) = active_track {
            let retail_stream = self
                .active_music_id
                .and_then(crate::catalog::lookup_catalog_music)
                .and_then(|row| {
                    Self::decode_retail_music_stream_by_index(
                        &bank,
                        usize::from(row.xwb_index),
                        row.name,
                    )
                })
                .or_else(|| Self::decode_retail_music_stream(&bank, track));
            if retail_stream.is_some() {
                let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
                mixer.set_music_track_with_retail(Some(track), retail_stream);
            }
        }
        entry_count
    }

    /// Detaches any retail wave bank and reverts active music playback cleanly to synthesized chiptune.
    pub fn clear_retail_wave_bank(&mut self) {
        self.wave_bank = None;
        let active_track = self.current_music_track();
        let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        if mixer.is_playing_retail_music() {
            mixer.set_music_track_with_retail(active_track, None);
        }
    }

    /// Returns `true` if a retail XACT wave bank is currently attached.
    #[inline]
    pub fn has_retail_wave_bank(&self) -> bool {
        self.wave_bank.is_some()
    }

    /// Returns the number of entries in the attached retail wave bank, or `0` in standalone mode.
    #[inline]
    pub fn retail_wave_bank_entry_count(&self) -> usize {
        self.wave_bank.as_ref().map_or(0, |bank| bank.entry_count())
    }

    /// Returns `true` when the active music track is currently streaming decoded PCM16 from an attached `.xwb`.
    pub fn is_playing_retail_music(&self) -> bool {
        let mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.is_playing_retail_music()
    }

    fn decode_retail_music_stream(
        bank: &XwbReader,
        track: MusicTrack,
    ) -> Option<RetailMusicStream> {
        let entry_idx = music_track_wave_bank_index(track)?;
        Self::decode_retail_music_stream_by_index(bank, entry_idx, &format!("{track:?}"))
    }

    fn decode_retail_music_stream_by_index(
        bank: &XwbReader,
        entry_idx: usize,
        label: &str,
    ) -> Option<RetailMusicStream> {
        let (sample_rate, channels, raw_samples) = match bank.read_entry_pcm16(entry_idx) {
            Ok(decoded) => decoded,
            Err(err) => {
                tracing::warn!(
                    "Retail XWB decode unavailable for {} (entry {}): {}; falling back to synthesized chiptune",
                    label,
                    entry_idx,
                    err
                );
                return None;
            }
        };
        let stereo_samples = resample_pcm16_to_mixer_stereo(sample_rate, channels, &raw_samples);
        let dst_frames = stereo_samples.len() / 2;
        if dst_frames == 0 {
            return None;
        }
        let (loop_start, loop_end) = bank
            .entry_info(entry_idx)
            .filter(|info| info.loop_region.length > 0 && sample_rate > 0)
            .map_or((0, dst_frames), |info| {
                let start = ((u128::from(info.loop_region.offset) * u128::from(MIXER_SAMPLE_RATE))
                    / u128::from(sample_rate)) as usize;
                let len = ((u128::from(info.loop_region.length) * u128::from(MIXER_SAMPLE_RATE))
                    / u128::from(sample_rate)) as usize;
                let end = start.saturating_add(len).min(dst_frames);
                if start < end {
                    (start, end)
                } else {
                    (0, dst_frames)
                }
            });
        RetailMusicStream::new(stereo_samples, loop_start, loop_end)
    }

    /// Synchronizes public volume and mute fields into the live real-time mixer.
    pub fn sync_volumes(&self) {
        let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.set_volumes(
            self.master_volume,
            self.sfx_volume,
            self.music_volume,
            self.muted,
        );
    }

    fn ensure_output_started(&self) {
        if self.headless {
            return;
        }
        #[cfg(windows)]
        {
            let mut state = self.output.lock().unwrap_or_else(|e| e.into_inner());
            if matches!(*state, OutputState::NotStarted) {
                match win_audio::try_start_wave_out(Arc::clone(&self.mixer), win_audio::WAVE_MAPPER)
                {
                    Ok(handle) => {
                        *state = OutputState::Active(handle);
                    }
                    Err(code) => {
                        tracing::warn!(
                            "Audio output device unavailable (waveOutOpen error {}); continuing silently",
                            code
                        );
                        *state = OutputState::Unavailable;
                    }
                }
            }
        }
    }

    /// Maximum audible distance in world pixels (75 tiles).
    pub const MAX_SPATIAL_DISTANCE: f32 = 1200.0;

    /// Computes linear spatial distance attenuation in `[0.0, 1.0]` relative to `listener`.
    pub fn spatial_attenuation(pos: WorldPos, listener: WorldPos) -> f32 {
        let dist = pos.0.distance(listener.0);
        if !dist.is_finite() || dist >= Self::MAX_SPATIAL_DISTANCE {
            0.0
        } else {
            (1.0 - (dist / Self::MAX_SPATIAL_DISTANCE)).clamp(0.0, 1.0)
        }
    }

    /// Computes effective SFX playback gain in `[0.0, 1.0]`, returning `0.0` when muted.
    pub fn effective_gain(&self, spatial_attenuation: f32) -> f32 {
        if self.muted {
            return 0.0;
        }
        let gain = self.master_volume * self.sfx_volume * spatial_attenuation;
        if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Computes effective background music gain in `[0.0, 1.0]`, independent of `sfx_volume`.
    pub fn effective_music_gain(&self) -> f32 {
        if self.muted {
            return 0.0;
        }
        let gain = self.master_volume * self.music_volume;
        if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn prepare_playback_wav(&self, sound: SoundId, spatial_attenuation: f32) -> Option<Vec<u8>> {
        let effective_gain = self.effective_gain(spatial_attenuation);
        if effective_gain <= MIN_AUDIBLE_GAIN {
            return None;
        }
        let wav = self.sound_buffers.get(&sound)?;
        if effective_gain < UNITY_GAIN_THRESHOLD {
            scale_wav_pcm16(wav, effective_gain).or_else(|| Some(wav.clone()))
        } else {
            Some(wav.clone())
        }
    }

    fn play_with_attenuation(&self, sound: SoundId, spatial_attenuation: f32) {
        self.sync_volumes();
        let Some(wav) = self.prepare_playback_wav(sound, spatial_attenuation) else {
            return;
        };
        {
            let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
            mixer.push_wav_pre_scaled(&wav);
        }
        self.ensure_output_started();
    }

    /// Plays a sound effect globally with master and SFX gain scaling.
    pub fn play(&self, sound: SoundId) {
        self.play_with_attenuation(sound, 1.0);
    }

    /// Plays a canonical Terraria 1.4.5.0 `SoundID` (`0..=69`) via [`SoundId::from_terraria_sound_id`].
    pub fn play_sound_id(&mut self, sound_id: u16) {
        let mapped = SoundId::from_terraria_sound_id(sound_id);
        self.play(mapped);
    }

    /// Lazily loads (if needed), caches, and plays a retail `.xnb` sound effect stem (such as
    /// `"Item_100"`, `"NPC_Hit_1"`, `"Research_0"`, or `"Custom/abigail_summon"`) from the
    /// attached `retail_sounds_dir`.
    ///
    /// - In standalone mode (`retail_sounds_dir.is_none()`), immediately returns `false` with
    ///   ZERO disk probes and never populates `lazy_sound_cache` or `missing_sounds`.
    /// - Negatively caches missing stems in `missing_sounds` so absent files are never re-probed.
    /// - Returns `true` if the retail stem was decoded/cached and routed to the mixer.
    pub fn play_retail_sound_stem(&mut self, stem: &str) -> bool {
        let clean = stem.strip_suffix(".xnb").unwrap_or(stem);
        if clean.is_empty() {
            return false;
        }
        let Some(dir) = self.retail_sounds_dir.as_ref() else {
            return false;
        };

        if !self.lazy_sound_cache.contains_key(clean) {
            if self.missing_sounds.contains(clean) {
                return false;
            }
            let parts: Vec<&str> = clean.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
            if parts.is_empty() || parts.iter().any(|&p| p == "." || p == "..") {
                return false;
            }
            let mut path = dir.clone();
            for part in &parts[..parts.len() - 1] {
                path.push(part);
            }
            path.push(format!("{}.xnb", parts[parts.len() - 1]));

            let decoded = std::fs::read(&path)
                .ok()
                .and_then(|bytes| XnbReader::read_sound_effect(&bytes).ok())
                .and_then(|wav| decode_wav_to_mixer_stereo(&wav));

            match decoded {
                Some(stereo_samples) => {
                    self.lazy_sound_cache
                        .insert(clean.to_string(), stereo_samples);
                }
                None => {
                    self.missing_sounds.insert(clean.to_string());
                    return false;
                }
            }
        }

        let Some(samples) = self.lazy_sound_cache.get(clean).cloned() else {
            return false;
        };
        self.sync_volumes();
        if self.effective_gain(1.0) > MIN_AUDIBLE_GAIN {
            {
                let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
                mixer.push_stereo_pcm16(samples, 1.0);
            }
            self.ensure_output_started();
        }
        true
    }

    /// Plays a canonical Terraria 1.4.5.0 `SoundID` + `style` pair.
    ///
    /// When a retail `Content/Sounds/` directory is attached, lazily loads and plays the exact
    /// styled `.xnb` cue via [`sound_stem_for_id_and_style`] and [`Self::play_retail_sound_stem`].
    /// In standalone mode (zero disk probes) or if the specific retail stem is unavailable, falls
    /// back seamlessly to standalone synthesized [`Self::play_sound_id`].
    pub fn play_sound_id_styled(&mut self, sound_id: u16, style: u16) {
        if self.retail_sounds_dir.is_some() {
            if let Some(stem) = sound_stem_for_id_and_style(sound_id, style) {
                if self.play_retail_sound_stem(&stem) {
                    return;
                }
            }
        }
        self.play_sound_id(sound_id);
    }

    /// Plays a sound effect with spatial distance attenuation relative to listener.
    pub fn play_spatial(&self, sound: SoundId, pos: WorldPos, listener: WorldPos) {
        let attenuation = Self::spatial_attenuation(pos, listener);
        self.play_with_attenuation(sound, attenuation);
    }

    /// Plays a canonical Terraria 1.4.5.0 `MusicID` (`1..=104`, or `0` to stop music).
    ///
    /// When a retail `Wave Bank.xwb` is attached, decodes the exact
    /// [`crate::catalog::CatalogMusicRow::xwb_index`] entry on demand; otherwise falls back
    /// seamlessly to standalone synthesized [`MusicTrack::from_terraria_music_id`].
    pub fn play_music_id(&mut self, music_id: u16) {
        if music_id == 0 {
            self.set_music_track(None);
            return;
        }
        self.sync_volumes();
        let fallback_track = MusicTrack::from_terraria_music_id(music_id);
        let already_same_id = self.active_music_id == Some(music_id)
            && self.current_music_track() == Some(fallback_track)
            && (self.wave_bank.is_none() || self.is_playing_retail_music());
        if already_same_id {
            if !self.muted {
                self.ensure_output_started();
            }
            return;
        }

        let retail_stream = self.wave_bank.as_ref().and_then(|bank| {
            let row = crate::catalog::lookup_catalog_music(music_id)?;
            Self::decode_retail_music_stream_by_index(bank, usize::from(row.xwb_index), row.name)
        });

        self.active_music_id = Some(music_id);
        {
            let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
            mixer.set_music_track_with_retail(Some(fallback_track), retail_stream);
        }
        if !self.muted {
            self.ensure_output_started();
        }
    }

    /// Selects the active background music track (or `None` to fade out to silence).
    ///
    /// When a retail `Wave Bank.xwb` is attached via [`Self::load_retail_wave_bank`], decodes and
    /// resamples the matching wave bank entry to [`MIXER_SAMPLE_RATE`] stereo on demand, falling
    /// back automatically to synthesized chiptune if the entry uses an unsupported codec or fails.
    pub fn set_music_track(&mut self, track: Option<MusicTrack>) {
        self.sync_volumes();
        let target_music_id = track.map(|t| t.id() as u16);
        let already_active = {
            let mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
            mixer.current_music_track() == track && self.active_music_id == target_music_id
        };
        if already_active {
            if track.is_some() && !self.muted {
                self.ensure_output_started();
            }
            return;
        }

        // Decode outside the mixer lock so real-time audio mixing never blocks on disk I/O.
        let retail_stream = track.and_then(|t| {
            let bank = self.wave_bank.as_ref()?;
            Self::decode_retail_music_stream(bank, t)
        });

        self.active_music_id = target_music_id;
        {
            let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
            mixer.set_music_track_with_retail(track, retail_stream);
        }
        if track.is_some() && !self.muted {
            self.ensure_output_started();
        }
    }

    /// Returns the currently active background music track, if any.
    pub fn current_music_track(&self) -> Option<MusicTrack> {
        let mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.current_music_track()
    }

    /// Pauses or resumes background music playback independently of sound effects.
    pub fn set_music_paused(&mut self, paused: bool) {
        self.sync_volumes();
        let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.set_music_paused(paused);
    }

    /// Returns whether background music playback is currently paused.
    pub fn is_music_paused(&self) -> bool {
        let mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.is_music_paused()
    }

    /// Renders mixed stereo PCM16 frames directly from the live mixer (syncing volumes first).
    pub fn mix_samples(&self, out_stereo: &mut [i16]) {
        self.sync_volumes();
        let mut mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.mix_stereo_i16(out_stereo);
    }

    /// Returns the number of currently active overlapping SFX voices in the mixer.
    pub fn active_sfx_count(&self) -> usize {
        let mixer = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        mixer.active_sfx_count()
    }

    pub fn is_sound_loaded(&self, sound: SoundId) -> bool {
        self.sound_buffers.contains_key(&sound)
    }

    pub fn sound_buffer(&self, sound: SoundId) -> Option<&[u8]> {
        self.sound_buffers.get(&sound).map(Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_engine_load_and_spatial() {
        let mut engine = AudioEngine::new_headless();
        let base = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds");
        if base.exists() {
            engine.load_essential_sounds(base);
            assert!(engine.is_sound_loaded(SoundId::ItemSwing));
            assert!(engine.is_sound_loaded(SoundId::MechanicalToggle));
            assert!(engine.is_sound_loaded(SoundId::PlayerJump));
            assert!(engine.is_sound_loaded(SoundId::Splash));
            assert!(engine.is_sound_loaded(SoundId::MenuOpen));
            assert!(engine.is_sound_loaded(SoundId::MenuClose));
            assert!(engine.is_sound_loaded(SoundId::MenuTick));
            assert!(engine.is_sound_loaded(SoundId::Explosion));
            assert!(engine.is_sound_loaded(SoundId::NpcHit));
            assert!(engine.is_sound_loaded(SoundId::NpcKilled));
            assert!(engine.is_sound_loaded(SoundId::MagicShoot));
            assert!(engine.is_sound_loaded(SoundId::SpaceGunShoot));
            assert!(engine.is_sound_loaded(SoundId::PlayerKilled));
            assert!(engine.is_sound_loaded(SoundId::Tink));
            assert!(engine.is_sound_loaded(SoundId::Shatter));
        }

        // Test spatial falloff logic
        let listener = WorldPos::new(100.0, 100.0);
        let near = WorldPos::new(120.0, 100.0);
        let far = WorldPos::new(2000.0, 100.0);

        engine.play_spatial(SoundId::ItemSwing, near, listener);
        engine.play_spatial(SoundId::ItemSwing, far, listener);
    }

    #[test]
    fn test_m11_essential_sounds_load() {
        let mut engine = AudioEngine::new_headless();
        let base = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds");
        if base.exists() {
            engine.load_essential_sounds(base);
            assert!(engine.is_sound_loaded(SoundId::BossRoar3));
            assert!(engine.is_sound_loaded(SoundId::Stinger));
            assert!(engine.is_sound_loaded(SoundId::QueenBeeDash));
            assert!(engine.is_sound_loaded(SoundId::Reforge));
            assert!(engine.is_sound_loaded(SoundId::BestReforge));
            assert!(engine.is_sound_loaded(SoundId::DeerclopsScream));
            assert!(engine.is_sound_loaded(SoundId::DeerclopsHit));
            assert!(engine.is_sound_loaded(SoundId::DeerclopsDeath));
            assert!(engine.is_sound_loaded(SoundId::DeerclopsIceAttack));
            assert!(engine.is_sound_loaded(SoundId::DeerclopsRubbleAttack));
            assert!(engine.is_sound_loaded(SoundId::DeerclopsStep));
        }
    }

    #[test]
    fn test_m12_essential_sounds_load() {
        let mut engine = AudioEngine::new_headless();
        let base = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds");
        if base.exists() {
            engine.load_essential_sounds(base);
            assert!(engine.is_sound_loaded(SoundId::WallOfFleshRoar));
            assert!(engine.is_sound_loaded(SoundId::WallOfFleshHit));
            assert!(engine.is_sound_loaded(SoundId::DemonScythe));
            assert!(engine.is_sound_loaded(SoundId::FireImpShoot));
            assert!(engine.is_sound_loaded(SoundId::AltarSmash));
            assert!(engine.is_sound_loaded(SoundId::FleshHit));
            assert!(engine.is_sound_loaded(SoundId::WallOfFleshDeath));
        }
    }

    fn make_test_wav(
        audio_format: u16,
        bits_per_sample: u16,
        fmt_extra_bytes: usize,
        extra_chunk: Option<(&[u8; 4], &[u8])>,
        samples: &[i16],
    ) -> Vec<u8> {
        let fmt_size = 16 + fmt_extra_bytes;
        let data_size = samples.len() * 2;
        let extra_len =
            extra_chunk.map_or(0, |(_, payload)| 8 + payload.len() + (payload.len() & 1));
        let riff_size = (4 + 8 + fmt_size + extra_len + 8 + data_size) as u32;

        let mut wav = Vec::with_capacity(8 + riff_size as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&riff_size.to_le_bytes());
        wav.extend_from_slice(b"WAVE");

        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&(fmt_size as u32).to_le_bytes());
        wav.extend_from_slice(&audio_format.to_le_bytes()); // wFormatTag
        wav.extend_from_slice(&1u16.to_le_bytes()); // nChannels = 1
        wav.extend_from_slice(&44100u32.to_le_bytes()); // nSamplesPerSec
        wav.extend_from_slice(&88200u32.to_le_bytes()); // nAvgBytesPerSec
        wav.extend_from_slice(&2u16.to_le_bytes()); // nBlockAlign
        wav.extend_from_slice(&bits_per_sample.to_le_bytes()); // wBitsPerSample
        wav.resize(wav.len() + fmt_extra_bytes, 0);

        if let Some((tag, payload)) = extra_chunk {
            wav.extend_from_slice(tag);
            wav.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            wav.extend_from_slice(payload);
            if !payload.len().is_multiple_of(2) {
                wav.push(0);
            }
        }

        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data_size as u32).to_le_bytes());
        for &s in samples {
            wav.extend_from_slice(&s.to_le_bytes());
        }
        wav
    }

    fn read_wav_samples(wav: &[u8]) -> Vec<i16> {
        let mut offset = 12usize;
        while offset + 8 <= wav.len() {
            let chunk_id = &wav[offset..offset + 4];
            let chunk_size = u32::from_le_bytes([
                wav[offset + 4],
                wav[offset + 5],
                wav[offset + 6],
                wav[offset + 7],
            ]) as usize;
            let start = offset + 8;
            let end = start + chunk_size;
            if chunk_id == b"data" {
                return wav[start..end]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| i16::from_le_bytes(*b))
                    .collect();
            }
            offset = end + (chunk_size & 1);
        }
        panic!("WAV buffer missing data chunk");
    }

    #[test]
    fn test_scale_wav_pcm16_gains_and_validation() {
        let samples = [0i16, 1000, -1000, 16384, -16384, i16::MAX, i16::MIN];
        let wav = make_test_wav(1, 16, 2, Some((b"JUNK", b"abc")), &samples);

        // Gain 0.0 silences every sample
        let silent = scale_wav_pcm16(&wav, 0.0).expect("valid PCM16 WAV");
        assert_eq!(read_wav_samples(&silent), vec![0; samples.len()]);

        // Gain 0.5 halves every sample with rounding & clamping
        let half = scale_wav_pcm16(&wav, 0.5).expect("valid PCM16 WAV");
        assert_eq!(
            read_wav_samples(&half),
            vec![0, 500, -500, 8192, -8192, 16384, -16384]
        );

        // Gain 1.0 preserves every sample identically
        let unity = scale_wav_pcm16(&wav, 1.0).expect("valid PCM16 WAV");
        assert_eq!(read_wav_samples(&unity), samples);

        // Out-of-range gains clamp to [0.0, 1.0]
        let clamped_low = scale_wav_pcm16(&wav, -2.0).expect("valid PCM16 WAV");
        assert_eq!(read_wav_samples(&clamped_low), vec![0; samples.len()]);
        let clamped_high = scale_wav_pcm16(&wav, 3.0).expect("valid PCM16 WAV");
        assert_eq!(read_wav_samples(&clamped_high), samples);

        // Rejects invalid headers, non-PCM format, non-16-bit width, and truncated data
        assert!(scale_wav_pcm16(b"NOT_A_WAV", 0.5).is_none());
        let ieee_float_wav = make_test_wav(3, 16, 0, None, &samples);
        assert!(scale_wav_pcm16(&ieee_float_wav, 0.5).is_none());
        let pcm8_wav = make_test_wav(1, 8, 0, None, &samples);
        assert!(scale_wav_pcm16(&pcm8_wav, 0.5).is_none());
        assert!(scale_wav_pcm16(&wav[..wav.len() - 3], 0.5).is_none());
    }

    #[test]
    fn test_spatial_distance_falloff_and_mute_suppression() {
        let samples = [10000i16, -10000, 20000, -20000];
        let wav = make_test_wav(1, 16, 0, None, &samples);

        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;
        engine.sfx_volume = 1.0;
        engine.sound_buffers.insert(SoundId::Dig, wav);

        let listener = WorldPos::new(500.0, 500.0);

        // 0 px distance -> attenuation 1.0 (unity, unscaled)
        let at_listener = AudioEngine::spatial_attenuation(listener, listener);
        assert!((at_listener - 1.0).abs() < 1e-6);
        let prepared_near = engine
            .prepare_playback_wav(SoundId::Dig, at_listener)
            .expect("audible at listener");
        assert_eq!(read_wav_samples(&prepared_near), samples);

        // Mid-distance (600 px = half of 1200 px) -> attenuation 0.5 -> samples halved
        let mid_pos = WorldPos::new(1100.0, 500.0);
        let at_mid = AudioEngine::spatial_attenuation(mid_pos, listener);
        assert!((at_mid - 0.5).abs() < 1e-6);
        let prepared_mid = engine
            .prepare_playback_wav(SoundId::Dig, at_mid)
            .expect("audible at mid distance");
        assert_eq!(
            read_wav_samples(&prepared_mid),
            vec![5000, -5000, 10000, -10000]
        );

        // Beyond max distance (1200 px and 1500 px) -> attenuation 0.0 -> suppressed
        let at_max = AudioEngine::spatial_attenuation(WorldPos::new(1700.0, 500.0), listener);
        let beyond_max = AudioEngine::spatial_attenuation(WorldPos::new(2000.0, 500.0), listener);
        assert_eq!(at_max, 0.0);
        assert_eq!(beyond_max, 0.0);
        assert!(engine.prepare_playback_wav(SoundId::Dig, at_max).is_none());
        assert!(engine
            .prepare_playback_wav(SoundId::Dig, beyond_max)
            .is_none());

        // Master/SFX volume scaling applies to global playback too
        engine.master_volume = 0.5;
        engine.sfx_volume = 0.5; // effective = 0.25
        let prepared_quarter = engine
            .prepare_playback_wav(SoundId::Dig, 1.0)
            .expect("audible at 0.25 gain");
        assert_eq!(
            read_wav_samples(&prepared_quarter),
            vec![2500, -2500, 5000, -5000]
        );

        // Mute suppression (via `muted` flag and via <= 0.001 gain)
        engine.muted = true;
        assert_eq!(engine.effective_gain(1.0), 0.0);
        assert!(engine.prepare_playback_wav(SoundId::Dig, 1.0).is_none());
        engine.play(SoundId::Dig);
        engine.play_spatial(SoundId::Dig, listener, listener);

        engine.muted = false;
        engine.master_volume = 0.0005;
        engine.sfx_volume = 1.0;
        assert!(engine.prepare_playback_wav(SoundId::Dig, 1.0).is_none());
    }

    #[test]
    fn test_all_sound_ids_have_valid_synthesized_pcm16_wav_in_standalone_mode() {
        let engine = AudioEngine::new_standalone();
        assert_eq!(SoundId::ALL.len(), 60);
        assert!(!engine.has_retail_wave_bank());
        assert_eq!(engine.retail_wave_bank_entry_count(), 0);

        for &id in SoundId::ALL {
            assert!(
                engine.is_sound_loaded(id),
                "standalone engine missing sound {id:?}"
            );
            let wav = engine
                .sound_buffer(id)
                .expect("standalone sound buffer present");
            let decoded = decode_wav_pcm16(wav).expect("valid PCM16 RIFF/WAVE");
            assert_eq!(decoded.sample_rate, STANDALONE_SAMPLE_RATE);
            assert_eq!(decoded.channels, 1);
            assert!(
                decoded.samples.len() >= 512,
                "sound {id:?} unexpectedly short"
            );
            assert!(
                decoded.samples.iter().any(|&s| s.abs() > 300),
                "sound {id:?} should have audible non-zero energy"
            );
            assert!(
                scale_wav_pcm16(wav, 0.5).is_some(),
                "sound {id:?} must validate under scale_wav_pcm16"
            );
        }

        // Key sound signatures are distinct.
        assert_ne!(
            engine.sound_buffer(SoundId::MenuTick),
            engine.sound_buffer(SoundId::Dig)
        );
        assert_ne!(
            engine.sound_buffer(SoundId::MenuOpen),
            engine.sound_buffer(SoundId::MenuClose)
        );
        assert_ne!(
            engine.sound_buffer(SoundId::Coins),
            engine.sound_buffer(SoundId::Roar)
        );
    }

    #[test]
    fn test_overlapping_sfx_and_music_mixing_volumes_mute_and_pause() {
        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;

        // 1. Music audible even when sfx_volume == 0.0 (independent controls).
        engine.sfx_volume = 0.0;
        engine.music_volume = 0.8;
        engine.set_music_track(Some(MusicTrack::Title));
        engine.play(SoundId::Coins);
        assert_eq!(engine.active_sfx_count(), 0);

        let mut music_only = vec![0i16; 4096];
        engine.mix_samples(&mut music_only);
        let music_energy: i64 = music_only.iter().map(|&s| i64::from(s).abs()).sum();
        assert!(
            music_energy > 50_000,
            "music should mix audibly at music_volume=0.8"
        );

        // 2. Pause music -> exact silence while SFX can still play independently.
        engine.set_music_paused(true);
        assert!(engine.is_music_paused());
        let mut paused_silence = vec![7i16; 1024];
        engine.mix_samples(&mut paused_silence);
        assert!(paused_silence.iter().all(|&s| s == 0));

        engine.sfx_volume = 0.9;
        engine.play(SoundId::Coins);
        engine.play(SoundId::PlayerJump);
        assert_eq!(engine.active_sfx_count(), 2);

        let mut sfx_while_paused = vec![0i16; 1024];
        engine.mix_samples(&mut sfx_while_paused);
        assert!(sfx_while_paused.iter().any(|&s| s.abs() > 400));

        // 3. Resume music + overlap multiple SFX simultaneously.
        engine.set_music_paused(false);
        assert!(!engine.is_music_paused());
        engine.music_volume = 0.7;
        engine.play(SoundId::MenuOpen);
        engine.play(SoundId::Reforge);
        assert!(engine.active_sfx_count() >= 2);

        let mut combined = vec![0i16; 2048];
        engine.mix_samples(&mut combined);
        assert!(combined.iter().any(|&s| s.abs() > 500));

        // 4. SFX audible when music_volume == 0.0.
        engine.music_volume = 0.0;
        engine.play(SoundId::Dig);
        let mut sfx_only = vec![0i16; 1024];
        engine.mix_samples(&mut sfx_only);
        assert!(sfx_only.iter().any(|&s| s.abs() > 300));

        // 5. Muting silences BOTH active SFX and active music cleanly.
        engine.music_volume = 0.9;
        engine.sfx_volume = 0.9;
        engine.play(SoundId::Explosion);
        engine.muted = true;
        let mut muted_buf = vec![123i16; 1024];
        engine.mix_samples(&mut muted_buf);
        assert!(muted_buf.iter().all(|&s| s == 0));
    }

    #[test]
    fn test_headless_and_unavailable_audio_device_fail_gracefully() {
        // Headless engine never panics on playback or track transitions.
        let mut headless = AudioEngine::new_headless();
        headless.set_music_track(Some(MusicTrack::OverworldDay));
        headless.play(SoundId::MenuTick);
        headless.play_spatial(
            SoundId::Splash,
            WorldPos::new(10.0, 10.0),
            WorldPos::new(20.0, 10.0),
        );
        headless.set_music_paused(true);
        headless.set_music_track(None);

        // On Windows, opening an invalid/unavailable waveOut device ID must return Err without panicking.
        #[cfg(windows)]
        {
            let mixer = Arc::new(Mutex::new(AudioMixer::new()));
            let result = win_audio::try_start_wave_out(mixer, 0x7FFF_FFFE);
            assert!(
                result.is_err(),
                "invalid waveOut device ID should fail gracefully"
            );
        }
    }

    #[test]
    fn test_expanded_sfx_ids_46_to_59_are_exact_and_distinct() {
        let new_sfx: &[(SoundId, usize)] = &[
            (SoundId::DoorOpen, 46),
            (SoundId::DoorClose, 47),
            (SoundId::ChestOpen, 48),
            (SoundId::WingFlap, 49),
            (SoundId::Dash, 50),
            (SoundId::Shimmer, 51),
            (SoundId::PylonTeleport, 52),
            (SoundId::WhipCrack, 53),
            (SoundId::GunShoot, 54),
            (SoundId::Drown, 55),
            (SoundId::MagicMirror, 56),
            (SoundId::Clentaminator, 57),
            (SoundId::BannerAward, 58),
            (SoundId::LifeFruit, 59),
        ];

        // Existing 0..=45 and new 46..=59 are contiguous and untouched.
        for (idx, &id) in SoundId::ALL.iter().enumerate() {
            assert_eq!(id as usize, idx, "SoundId::{id:?} numeric value drifted");
        }
        assert_eq!(SoundId::Dig as usize, 0);
        assert_eq!(SoundId::WallOfFleshDeath as usize, 45);
        for &(id, expected) in new_sfx {
            assert_eq!(id as usize, expected);
        }

        let engine = AudioEngine::new_headless();
        let buffers: Vec<(SoundId, &[u8])> = new_sfx
            .iter()
            .map(|&(id, _)| {
                let buf = engine
                    .sound_buffer(id)
                    .expect("new SFX must be pre-synthesized in standalone");
                let decoded = decode_wav_pcm16(buf).expect("valid PCM16 WAV");
                assert_eq!(decoded.sample_rate, STANDALONE_SAMPLE_RATE);
                assert_eq!(decoded.channels, 1);
                assert!(
                    decoded.samples.iter().any(|&s| s.abs() > 400),
                    "new SFX {id:?} must have audible energy"
                );
                (id, buf)
            })
            .collect();

        // Every new SFX has a unique synthesized waveform.
        for i in 0..buffers.len() {
            for j in (i + 1)..buffers.len() {
                assert_ne!(
                    buffers[i].1, buffers[j].1,
                    "new SFX {:?} and {:?} synthesized identical buffers",
                    buffers[i].0, buffers[j].0
                );
            }
        }
    }

    #[test]
    fn test_resample_pcm16_to_mixer_stereo_conversions() {
        // Empty / invalid inputs produce empty output safely.
        assert!(resample_pcm16_to_mixer_stereo(0, 2, &[100, 200]).is_empty());
        assert!(resample_pcm16_to_mixer_stereo(44_100, 0, &[100, 200]).is_empty());
        assert!(resample_pcm16_to_mixer_stereo(44_100, 2, &[]).is_empty());

        // Mono at MIXER_SAMPLE_RATE duplicates to identical L/R stereo.
        let mono_same = resample_pcm16_to_mixer_stereo(MIXER_SAMPLE_RATE, 1, &[1000, -2000, 3000]);
        assert_eq!(mono_same, vec![1000, 1000, -2000, -2000, 3000, 3000]);

        // Stereo 44,100 Hz -> 22,050 Hz halves frame count with clean 2-sample box average.
        let stereo_44k = vec![1000, -1000, 3000, -3000, 4000, 0, 8000, 4000];
        let down = resample_pcm16_to_mixer_stereo(MIXER_SAMPLE_RATE * 2, 2, &stereo_44k);
        assert_eq!(down, vec![2000, -2000, 6000, 2000]);

        // Mono 11,025 Hz -> 22,050 Hz doubles frame count and duplicates L/R.
        let mono_11k = vec![0i16, 1000, 2000, 3000];
        let up = resample_pcm16_to_mixer_stereo(MIXER_SAMPLE_RATE / 2, 1, &mono_11k);
        assert_eq!(up.len(), 8 * 2);
        for pair in up.as_chunks::<2>().0 {
            assert_eq!(pair[0], pair[1]);
        }
        assert_eq!(up[0], 0);
        assert_eq!(up[2], 500);
        assert_eq!(up[4], 1000);

        // Multi-channel (4ch) extracts front-left / front-right pair cleanly.
        let quad = vec![111, 222, 333, 444, -111, -222, -333, -444];
        let quad_stereo = resample_pcm16_to_mixer_stereo(MIXER_SAMPLE_RATE, 4, &quad);
        assert_eq!(quad_stereo, vec![111, 222, -111, -222]);
    }

    struct TestXwbEntry {
        format_tag: crate::xwb::WaveBankFormatTag,
        channels: u16,
        sample_rate: u32,
        block_align: u16,
        bits_per_sample: u16,
        duration_samples: u32,
        payload: Vec<u8>,
    }

    fn build_test_xwb_file_bytes(entries: &[TestXwbEntry]) -> Vec<u8> {
        use crate::xwb::{
            MiniWaveFormat, WaveBankRegion, WAVEBANK_TYPE_STREAMING, XWB_BANK_DATA_SIZE,
            XWB_BANK_NAME_SIZE, XWB_HEADER_SIZE, XWB_MAGIC, XWB_STANDARD_ENTRY_META_SIZE,
            XWB_VERSION_46,
        };

        let entry_count = entries.len() as u32;
        let bank_data_offset = XWB_HEADER_SIZE as u32;
        let bank_data_len = XWB_BANK_DATA_SIZE as u32;
        let meta_offset = bank_data_offset + bank_data_len;
        let meta_len = entry_count * XWB_STANDARD_ENTRY_META_SIZE;
        let alignment = 2048u32;
        let wave_data_offset = (meta_offset + meta_len).div_ceil(alignment) * alignment;

        let mut wave_blob = Vec::new();
        let mut play_regions = Vec::with_capacity(entries.len());
        for entry in entries {
            let off = wave_blob.len() as u32;
            let len = entry.payload.len() as u32;
            wave_blob.extend_from_slice(&entry.payload);
            while !wave_blob.len().is_multiple_of(4) {
                wave_blob.push(0);
            }
            play_regions.push(WaveBankRegion {
                offset: off,
                length: len,
            });
        }

        let mut out = Vec::new();
        out.extend_from_slice(&XWB_MAGIC);
        out.extend_from_slice(&XWB_VERSION_46.to_le_bytes());
        out.extend_from_slice(&44u32.to_le_bytes());
        let segments = [
            WaveBankRegion {
                offset: bank_data_offset,
                length: bank_data_len,
            },
            WaveBankRegion {
                offset: meta_offset,
                length: meta_len,
            },
            WaveBankRegion::default(),
            WaveBankRegion::default(),
            WaveBankRegion {
                offset: wave_data_offset,
                length: wave_blob.len() as u32,
            },
        ];
        for seg in segments {
            out.extend_from_slice(&seg.offset.to_le_bytes());
            out.extend_from_slice(&seg.length.to_le_bytes());
        }

        out.extend_from_slice(&WAVEBANK_TYPE_STREAMING.to_le_bytes());
        out.extend_from_slice(&entry_count.to_le_bytes());
        let mut bank_name = [0u8; XWB_BANK_NAME_SIZE];
        bank_name[..8].copy_from_slice(b"WaveBank");
        out.extend_from_slice(&bank_name);
        out.extend_from_slice(&XWB_STANDARD_ENTRY_META_SIZE.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&alignment.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u64.to_le_bytes());

        for (entry, region) in entries.iter().zip(play_regions.iter()) {
            let flags_and_duration = entry.duration_samples << 4;
            let fmt_word = MiniWaveFormat::pack(
                entry.format_tag,
                entry.channels,
                entry.sample_rate,
                entry.block_align,
                entry.bits_per_sample,
            )
            .expect("valid MiniWaveFormat");
            out.extend_from_slice(&flags_and_duration.to_le_bytes());
            out.extend_from_slice(&fmt_word.to_le_bytes());
            out.extend_from_slice(&region.offset.to_le_bytes());
            out.extend_from_slice(&region.length.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&entry.duration_samples.to_le_bytes());
        }

        out.resize(wave_data_offset as usize, 0);
        out.extend_from_slice(&wave_blob);
        out
    }

    #[test]
    fn test_retail_xwb_integration_playback_looping_and_codec_fallback() {
        use crate::xwb::WaveBankFormatTag;

        // Entry 0 (OverworldDay = id 1): Stereo 44,100 Hz PCM16 distinctive L/R tone.
        let mut entry0_bytes = Vec::new();
        let entry0_frames = 512u32;
        for i in 0..entry0_frames {
            let l = ((i as f32 * 0.25).sin() * 20_000.0) as i16;
            let r = ((i as f32 * 0.25).cos() * 14_000.0) as i16;
            entry0_bytes.extend_from_slice(&l.to_le_bytes());
            entry0_bytes.extend_from_slice(&r.to_le_bytes());
        }

        // Entry 1 (Eerie = id 2): Mono 11,025 Hz PCM8 tone (tests upsampling + mono->stereo).
        let entry1_frames = 128u32;
        let entry1_bytes: Vec<u8> = (0..entry1_frames)
            .map(|i| {
                let s = ((i as f32 * 0.35).sin() * 90.0 + 128.0).clamp(0.0, 255.0);
                s as u8
            })
            .collect();

        // Entry 2 (Night = id 3): Unsupported proprietary XMA -> must fall back to synthesized chiptune.
        // Entry 3 (Underground = id 4): Unsupported proprietary WMA -> must fall back to synthesized chiptune.
        let xwb_bytes = build_test_xwb_file_bytes(&[
            TestXwbEntry {
                format_tag: WaveBankFormatTag::Pcm,
                channels: 2,
                sample_rate: 44_100,
                block_align: 4,
                bits_per_sample: 16,
                duration_samples: entry0_frames,
                payload: entry0_bytes,
            },
            TestXwbEntry {
                format_tag: WaveBankFormatTag::Pcm,
                channels: 1,
                sample_rate: 11_025,
                block_align: 1,
                bits_per_sample: 8,
                duration_samples: entry1_frames,
                payload: entry1_bytes,
            },
            TestXwbEntry {
                format_tag: WaveBankFormatTag::Xma,
                channels: 2,
                sample_rate: 44_100,
                block_align: 4,
                bits_per_sample: 16,
                duration_samples: 64,
                payload: vec![0u8; 64],
            },
            TestXwbEntry {
                format_tag: WaveBankFormatTag::Wma,
                channels: 2,
                sample_rate: 44_100,
                block_align: 4,
                bits_per_sample: 16,
                duration_samples: 64,
                payload: vec![0u8; 64],
            },
        ]);

        let unique_name = format!("terraria_rust_test_wave_bank_{}.xwb", std::process::id());
        let temp_path = std::env::temp_dir().join(unique_name);
        std::fs::write(&temp_path, &xwb_bytes).expect("write synthetic temp .xwb");

        // 1. Standalone engine never probes disk and starts with no retail wave bank.
        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;
        engine.music_volume = 1.0;
        assert!(!engine.has_retail_wave_bank());
        assert_eq!(engine.retail_wave_bank_entry_count(), 0);
        assert!(!engine.is_playing_retail_music());

        // Missing file path fails cleanly without panicking.
        let missing_path = std::env::temp_dir().join("nonexistent_terraria_wave_bank_404.xwb");
        assert!(engine.load_retail_wave_bank(&missing_path).is_err());
        assert!(!engine.has_retail_wave_bank());

        // 2. Start OverworldDay in standalone synth first, then attach retail wave bank lazily.
        engine.set_music_track(Some(MusicTrack::OverworldDay));
        assert!(!engine.is_playing_retail_music());

        let count = engine
            .load_retail_wave_bank(&temp_path)
            .expect("synthetic XWB opens lazily");
        assert_eq!(count, 4);
        assert!(engine.has_retail_wave_bank());
        assert_eq!(engine.retail_wave_bank_entry_count(), 4);
        assert!(
            engine.is_playing_retail_music(),
            "attaching wave bank upgrades active track to retail playback"
        );

        // Mix well past the 256-frame resampled track length to verify seamless looping & non-zero output.
        let mut retail_buf = vec![0i16; 16_384];
        engine.mix_samples(&mut retail_buf);
        let tail = &retail_buf[retail_buf.len() - 1024..];
        assert!(
            tail.iter().any(|&s| s.abs() > 1_000),
            "looped retail stereo PCM16 should remain audible past initial track length"
        );
        // Stereo channels differ on entry 0 (sin vs cos).
        assert!(
            tail.as_chunks::<2>()
                .0
                .iter()
                .any(|pair| pair[0] != pair[1]),
            "stereo separation should be preserved from retail entry 0"
        );

        // 3. Switch to mono 11,025 Hz PCM8 entry 1 (Eerie) -> resampled stereo L == R.
        engine.set_music_track(Some(MusicTrack::Eerie));
        assert!(engine.is_playing_retail_music());
        let mut fade_skip = vec![0i16; 20_000];
        engine.mix_samples(&mut fade_skip);
        let mut mono_buf = vec![0i16; 1024];
        engine.mix_samples(&mut mono_buf);
        assert!(mono_buf.iter().any(|&s| s.abs() > 500));
        assert!(mono_buf
            .as_chunks::<2>()
            .0
            .iter()
            .all(|pair| pair[0] == pair[1]));

        // Pause freezes retail stream to exact silence.
        engine.set_music_paused(true);
        let mut paused = vec![42i16; 512];
        engine.mix_samples(&mut paused);
        assert!(paused.iter().all(|&s| s == 0));
        engine.set_music_paused(false);

        // 4. Unsupported proprietary codecs (XMA / WMA) & out-of-bounds entries fall back to synthesized chiptune.
        for fallback_track in [
            MusicTrack::Night,
            MusicTrack::Underground,
            MusicTrack::Aether,
        ] {
            engine.set_music_track(Some(fallback_track));
            assert!(
                !engine.is_playing_retail_music(),
                "{fallback_track:?} should fall back to synthesized chiptune"
            );
            assert_eq!(engine.current_music_track(), Some(fallback_track));
            let mut synth_buf = vec![0i16; 4096];
            engine.mix_samples(&mut synth_buf);
            assert!(
                synth_buf.iter().any(|&s| s.abs() > 300),
                "synthesized chiptune fallback for {fallback_track:?} must be audible"
            );
        }

        // 5. Detaching wave bank reverts active retail track cleanly.
        engine.set_music_track(Some(MusicTrack::OverworldDay));
        assert!(engine.is_playing_retail_music());
        engine.clear_retail_wave_bank();
        assert!(!engine.has_retail_wave_bank());
        assert!(!engine.is_playing_retail_music());
        assert_eq!(engine.current_music_track(), Some(MusicTrack::OverworldDay));

        let _ = std::fs::remove_file(&temp_path);
    }

    #[test]
    fn test_all_70_sound_ids_and_104_music_ids_play_cleanly() {
        use crate::catalog::{
            lookup_catalog_music, lookup_catalog_sound, MUSIC_CATALOG, SOUND_CATALOG,
            TERRARIA_MUSIC_CATALOG_LEN, TERRARIA_SOUND_CATALOG_LEN,
        };
        use crate::xwb::WaveBankFormatTag;

        assert_eq!(SOUND_CATALOG.len(), TERRARIA_SOUND_CATALOG_LEN);
        assert_eq!(TERRARIA_SOUND_CATALOG_LEN, 70);
        assert_eq!(MUSIC_CATALOG.len(), TERRARIA_MUSIC_CATALOG_LEN);
        assert_eq!(TERRARIA_MUSIC_CATALOG_LEN, 104);

        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;
        engine.sfx_volume = 1.0;
        engine.music_volume = 0.8;

        // Every one of the 70 canonical SoundIDs resolves and mixes audible PCM16 output.
        for row in SOUND_CATALOG {
            assert_eq!(lookup_catalog_sound(row.id), Some(row));
            assert!(!row.name.is_empty());
            let mapped = SoundId::from_terraria_sound_id(row.id);
            let buf = engine
                .sound_buffer(mapped)
                .expect("mapped SoundId must have a synthesized buffer");
            assert!(decode_wav_pcm16(buf).is_some());

            engine.play_sound_id(row.id);
            assert!(engine.active_sfx_count() >= 1);
            let mut mixed = vec![0i16; 512];
            engine.mix_samples(&mut mixed);
            assert!(
                mixed.iter().any(|&s| s.abs() > 100),
                "SoundID {} ({}) must produce audible mixed output",
                row.id,
                row.name
            );
        }

        // Every one of the 104 canonical MusicIDs resolves and mixes audible stereo output.
        engine.sfx_volume = 0.0;
        let mut drain = vec![0i16; 4096];
        engine.mix_samples(&mut drain);

        for row in MUSIC_CATALOG {
            assert_eq!(lookup_catalog_music(row.id), Some(row));
            engine.play_music_id(row.id);
            assert_eq!(
                engine.current_music_track(),
                Some(MusicTrack::from_terraria_music_id(row.id))
            );
            let mut music_buf = vec![0i16; 1024];
            engine.mix_samples(&mut music_buf);
            assert!(
                music_buf.iter().any(|&s| s.abs() > 50),
                "MusicID {} ({}) must mix audible stereo music",
                row.id,
                row.name
            );
        }

        // Verify play_music_id uses exact CatalogMusicRow::xwb_index when a retail XWB is loaded.
        let mut entry_bytes = Vec::new();
        for i in 0..256u32 {
            let s = ((i as f32 * 0.3).sin() * 18_000.0) as i16;
            entry_bytes.extend_from_slice(&s.to_le_bytes());
            entry_bytes.extend_from_slice(&s.to_le_bytes());
        }
        let entries = vec![
            TestXwbEntry {
                format_tag: WaveBankFormatTag::Pcm,
                channels: 2,
                sample_rate: MIXER_SAMPLE_RATE,
                block_align: 4,
                bits_per_sample: 16,
                duration_samples: 256,
                payload: entry_bytes.clone(),
            },
            TestXwbEntry {
                format_tag: WaveBankFormatTag::Pcm,
                channels: 2,
                sample_rate: MIXER_SAMPLE_RATE,
                block_align: 4,
                bits_per_sample: 16,
                duration_samples: 256,
                payload: entry_bytes,
            },
        ];
        let xwb_bytes = build_test_xwb_file_bytes(&entries);
        let temp_path = std::env::temp_dir().join(format!(
            "terraria_rust_catalog_music_test_{}.xwb",
            std::process::id()
        ));
        std::fs::write(&temp_path, &xwb_bytes).expect("write temp xwb");

        engine
            .load_retail_wave_bank(&temp_path)
            .expect("open temp xwb");
        engine.play_music_id(2); // Eerie -> xwb_index = 1
        assert!(engine.is_playing_retail_music());
        // Out-of-bounds entry falls back seamlessly to standalone synthesizer.
        engine.play_music_id(104); // Skeletron -> xwb_index = 103 (> 2 entries)
        assert!(!engine.is_playing_retail_music());
        assert_eq!(engine.current_music_track(), Some(MusicTrack::Boss1));
        engine.play_music_id(0); // Stop music
        assert_eq!(engine.current_music_track(), None);

        let _ = std::fs::remove_file(&temp_path);
    }

    fn build_uncompressed_sound_xnb(sample_rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let reader_name = "Microsoft.Xna.Framework.Content.SoundEffectReader";
        let block_align = channels.saturating_mul(2);
        let byte_rate = sample_rate.saturating_mul(u32::from(block_align));
        let pcm_len = (samples.len() * 2) as u32;

        let mut out = Vec::with_capacity(96 + pcm_len as usize);
        out.extend_from_slice(b"XNBw");
        out.push(5); // version 5
        out.push(0); // uncompressed flags
        out.extend_from_slice(&0u32.to_le_bytes()); // file size patched below

        // Type readers (1 reader)
        out.push(1);
        out.push(reader_name.len() as u8);
        out.extend_from_slice(reader_name.as_bytes());
        out.extend_from_slice(&0i32.to_le_bytes());

        // Shared resources = 0, primary reader = 1
        out.push(0);
        out.push(1);

        // WAVEFORMATEX (18 bytes)
        out.extend_from_slice(&18u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        out.extend_from_slice(&0u16.to_le_bytes()); // cbSize

        // PCM data payload
        out.extend_from_slice(&pcm_len.to_le_bytes());
        for &s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }

        // Loop start, loop length, duration ms
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(samples.len() as u32 / u32::from(channels)).to_le_bytes());
        out.extend_from_slice(&100u32.to_le_bytes());

        let total_len = out.len() as u32;
        out[6..10].copy_from_slice(&total_len.to_le_bytes());
        out
    }

    #[test]
    fn test_sound_stem_mapping_and_standalone_zero_disk_probes() {
        assert_eq!(sound_stem_for_id_and_style(0, 2).as_deref(), Some("Dig_2"));
        assert_eq!(
            sound_stem_for_id_and_style(2, 100).as_deref(),
            Some("Item_100")
        );
        assert_eq!(
            sound_stem_for_id_and_style(3, 1).as_deref(),
            Some("NPC_Hit_1")
        );
        assert_eq!(
            sound_stem_for_id_and_style(4, 1).as_deref(),
            Some("NPC_Killed_1")
        );
        assert_eq!(sound_stem_for_id_and_style(7, 0).as_deref(), Some("Grab"));
        assert_eq!(
            sound_stem_for_id_and_style(8, 0).as_deref(),
            Some("Door_Opened")
        );
        assert_eq!(
            sound_stem_for_id_and_style(14, 1).as_deref(),
            Some("Zombie_1")
        );
        assert_eq!(
            sound_stem_for_id_and_style(18, 3).as_deref(),
            Some("Coin_3")
        );
        assert_eq!(
            sound_stem_for_id_and_style(28, 0).as_deref(),
            Some("Mech_0")
        );
        assert_eq!(
            sound_stem_for_id_and_style(43, 0).as_deref(),
            Some("Thunder_0")
        );
        assert_eq!(
            sound_stem_for_id_and_style(62, 0).as_deref(),
            Some("Thunder_0")
        );
        assert_eq!(
            sound_stem_for_id_and_style(63, 0).as_deref(),
            Some("Research_0")
        );
        assert_eq!(sound_stem_for_id_and_style(999, 0), None);

        // Standalone engine: ZERO disk probes, empty caches, seamless synthesized fallback
        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;
        engine.sfx_volume = 1.0;
        assert!(!engine.has_retail_sounds_dir());
        assert!(!engine.play_retail_sound_stem("Item_100"));
        assert!(!engine.play_retail_sound_stem("Custom/abigail_summon"));
        assert_eq!(engine.lazy_sound_cache_len(), 0);
        assert_eq!(engine.missing_sound_count(), 0);

        for (sound_id, style) in [
            (0u16, 1u16),
            (2, 100),
            (3, 1),
            (4, 1),
            (14, 1),
            (43, 0),
            (63, 0),
        ] {
            engine.play_sound_id_styled(sound_id, style);
            assert!(engine.active_sfx_count() >= 1);
            let mut mixed = vec![0i16; 512];
            engine.mix_samples(&mut mixed);
            assert!(
                mixed.iter().any(|&s| s.abs() > 100),
                "standalone styled fallback for ({sound_id}, {style}) must be audible"
            );
        }

        assert_eq!(
            engine.lazy_sound_cache_len(),
            0,
            "standalone mode must never populate lazy_sound_cache"
        );
        assert_eq!(
            engine.missing_sound_count(),
            0,
            "standalone mode must never probe disk or populate missing_sounds"
        );
    }

    #[test]
    fn test_lazy_sound_loader_synthetic_dir_caches_and_negatively_caches() {
        let dir =
            std::env::temp_dir().join(format!("horizon_t_lazy_sfx_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Custom")).expect("create temp sounds dir");

        let tone: Vec<i16> = (0..512)
            .map(|i| ((i as f32 * 0.25).sin() * 18_000.0) as i16)
            .collect();
        std::fs::write(
            dir.join("Item_100.xnb"),
            build_uncompressed_sound_xnb(22_050, 1, &tone),
        )
        .expect("write Item_100.xnb");
        std::fs::write(
            dir.join("Custom").join("spark_cue.xnb"),
            build_uncompressed_sound_xnb(44_100, 2, &tone),
        )
        .expect("write Custom/spark_cue.xnb");

        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;
        engine.sfx_volume = 1.0;
        engine.load_retail_sounds_from_dir(&dir);
        assert!(engine.has_retail_sounds_dir());
        assert_eq!(engine.lazy_sound_cache_len(), 0);

        // Styled lookup lazily decodes Item_100.xnb and mixes audible PCM16 output
        engine.play_sound_id_styled(2, 100);
        assert!(engine.is_lazy_sound_cached("Item_100"));
        assert_eq!(engine.lazy_sound_cache_len(), 1);
        assert_eq!(engine.missing_sound_count(), 0);

        let mut mixed = vec![0i16; 512];
        engine.mix_samples(&mut mixed);
        assert!(mixed.iter().any(|&s| s.abs() > 1_000));

        // Direct custom stem under subdirectory loads lazily
        assert!(engine.play_retail_sound_stem("Custom/spark_cue"));
        assert!(engine.is_lazy_sound_cached("Custom/spark_cue"));
        assert_eq!(engine.lazy_sound_cache_len(), 2);

        // Missing stem is negatively cached; styled fallback still synthesizes audibly
        assert!(!engine.play_retail_sound_stem("Item_9999"));
        assert!(engine.is_sound_marked_missing("Item_9999"));
        assert_eq!(engine.missing_sound_count(), 1);
        engine.play_sound_id_styled(2, 9999);
        assert!(engine.active_sfx_count() >= 1);

        // Even if the file appears later, negative cache skips re-probing
        std::fs::write(
            dir.join("Item_9999.xnb"),
            build_uncompressed_sound_xnb(22_050, 1, &tone),
        )
        .expect("write late Item_9999.xnb");
        assert!(!engine.play_retail_sound_stem("Item_9999"));
        assert!(!engine.is_lazy_sound_cached("Item_9999"));

        // Clearing retail dir restores standalone state cleanly
        engine.clear_retail_sounds_dir();
        assert!(!engine.has_retail_sounds_dir());
        assert_eq!(engine.lazy_sound_cache_len(), 0);
        assert_eq!(engine.missing_sound_count(), 0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_optional_readonly_retail_sounds_lazy_styled_loader() {
        let sounds_dir = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds");
        if !sounds_dir.exists() {
            return;
        }

        let mut engine = AudioEngine::new_headless();
        engine.master_volume = 1.0;
        engine.sfx_volume = 1.0;
        engine.load_retail_sounds_from_dir(sounds_dir);
        assert!(engine.has_retail_sounds_dir());

        let styled_cases: &[(u16, u16, &str)] = &[
            (2, 1, "Item_1"),
            (2, 100, "Item_100"),
            (3, 1, "NPC_Hit_1"),
            (4, 1, "NPC_Killed_1"),
            (14, 1, "Zombie_1"),
            (63, 0, "Research_0"),
            (43, 0, "Thunder_0"),
        ];

        for &(sound_id, style, expected_stem) in styled_cases {
            engine.play_sound_id_styled(sound_id, style);
            assert!(
                engine.is_lazy_sound_cached(expected_stem),
                "Retail sound {expected_stem}.xnb must lazily decode and cache"
            );
            assert!(engine.active_sfx_count() >= 1);
            let mut mixed = vec![0i16; 1024];
            engine.mix_samples(&mut mixed);
            assert!(
                mixed.iter().any(|&s| s.abs() > 10),
                "Retail sound {expected_stem} should mix non-silent PCM16 frames"
            );
        }

        assert_eq!(engine.lazy_sound_cache_len(), styled_cases.len());
        assert_eq!(engine.missing_sound_count(), 0);

        // Nested Custom/ retail sound effect also loads on demand
        assert!(engine.play_retail_sound_stem("Custom/abigail_summon"));
        assert!(engine.is_lazy_sound_cached("Custom/abigail_summon"));
    }
}
