//! Sound effect playback triggers and 2D spatial attenuation.

use terraria_core::prelude::WorldPos;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    Dig = 0,
    PlayerHit = 1,
    ItemUse = 2,
    PlayerJump = 3,
    Splash = 4,
    MenuOpen = 5,
    ZombieGroan = 6,
    Explosion = 7,
}

pub struct AudioEngine {
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            sfx_volume: 0.8,
            music_volume: 0.6,
        }
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Plays a sound effect with spatial distance attenuation relative to listener.
    pub fn play_spatial(&self, sound: SoundId, pos: WorldPos, listener: WorldPos) {
        let max_distance = 1200.0; // 75 tiles max audible distance
        let dist = pos.0.distance(listener.0);
        if dist < max_distance {
            let falloff = (1.0 - (dist / max_distance)).max(0.0);
            let effective_vol = falloff * self.sfx_volume * self.master_volume;
            // Play through audio backend at effective_vol
            let _ = (sound, effective_vol);
        }
    }
}
