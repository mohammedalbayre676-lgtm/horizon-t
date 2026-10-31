//! Terraria audio subsystem: sound effects, spatial audio falloff, and music player.

pub mod music;
pub mod sound;

pub mod prelude {
    pub use crate::music::{MusicManager, MusicTrack};
    pub use crate::sound::{AudioEngine, SoundId};
}
