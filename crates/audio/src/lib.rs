//! Terraria audio subsystem: sound effects, spatial audio falloff, XACT Wave Bank reader, and music player.

pub mod catalog;
pub mod music;
pub mod sound;
pub mod xwb;

pub mod prelude {
    pub use crate::catalog::{
        lookup_catalog_music, lookup_catalog_sound, CatalogMusicRow, CatalogSoundRow,
        MUSIC_CATALOG, SOUND_CATALOG, TERRARIA_MUSIC_CATALOG_LEN, TERRARIA_SOUND_CATALOG_LEN,
    };
    pub use crate::music::{MusicManager, MusicTrack, MUSIC_SAMPLE_RATE};
    pub use crate::sound::{
        sound_stem_for_id_and_style, AudioEngine, AudioMixer, SoundId, MIXER_SAMPLE_RATE,
    };
    pub use crate::xwb::{
        MiniWaveFormat, WaveBankData, WaveBankEntry, WaveBankFormatTag, WaveBankHeader,
        WaveBankRegion, WaveBankSegment, XwbError, XwbReader,
    };
}
