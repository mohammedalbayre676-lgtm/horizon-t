//! Sound effect playback triggers, audio loading, and 2D spatial attenuation.

use std::collections::HashMap;
use std::path::Path;
use terraria_asset_loader::prelude::XnbReader;
use terraria_core::prelude::WorldPos;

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
}

#[cfg(windows)]
mod win_audio {
    use std::ffi::c_void;

    const SND_ASYNC: u32 = 0x0001;
    const SND_MEMORY: u32 = 0x0004;

    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundA(pszSound: *const u8, hmod: *mut c_void, fdwSound: u32) -> i32;
    }

    pub fn play_wav_memory(wav_data: &[u8]) {
        unsafe {
            PlaySoundA(
                wav_data.as_ptr(),
                std::ptr::null_mut(),
                SND_ASYNC | SND_MEMORY,
            );
        }
    }
}

pub struct AudioEngine {
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    sound_buffers: HashMap<SoundId, Vec<u8>>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            sfx_volume: 0.8,
            music_volume: 0.6,
            sound_buffers: HashMap::new(),
        }
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads essential authentic sound effects from the Terraria Sounds directory.
    pub fn load_essential_sounds(&mut self, sounds_dir: &Path) {
        let sound_mappings = [
            (SoundId::ItemSwing, "Item_1.xnb"),
            (SoundId::Dig, "Dig_0.xnb"),
            (SoundId::PlayerHit, "Player_Hit_0.xnb"),
            (SoundId::NpcHit, "NPC_Hit_1.xnb"),
            (SoundId::NpcKilled, "NPC_Killed_1.xnb"),
            (SoundId::Coins, "Coins.xnb"),
            (SoundId::ZombieGroan, "Zombie_0.xnb"),
            (SoundId::BowShoot, "Item_5.xnb"),
            (SoundId::Roar, "Roar_0.xnb"),
            (SoundId::SkeletonHit, "NPC_Hit_2.xnb"),
            (SoundId::SkeletonKilled, "NPC_Killed_2.xnb"),
            (SoundId::MagicShoot, "Item_8.xnb"),
            (SoundId::ManaRestore, "Item_29.xnb"),
            (SoundId::SpaceGunShoot, "Item_12.xnb"),
            (SoundId::WaterBoltShoot, "Item_21.xnb"),
        ];

        for (id, filename) in sound_mappings {
            let path = sounds_dir.join(filename);
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(wav) = XnbReader::read_sound_effect(&bytes) {
                    tracing::info!("Loaded authentic sound {:?} ({} KB)", id, wav.len() / 1024);
                    self.sound_buffers.insert(id, wav);
                }
            }
        }
    }

    /// Plays a sound effect globally.
    pub fn play(&self, sound: SoundId) {
        if let Some(wav) = self.sound_buffers.get(&sound) {
            #[cfg(windows)]
            win_audio::play_wav_memory(wav);
            #[cfg(not(windows))]
            let _ = wav;
        }
    }

    /// Plays a sound effect with spatial distance attenuation relative to listener.
    pub fn play_spatial(&self, sound: SoundId, pos: WorldPos, listener: WorldPos) {
        let max_distance = 1200.0; // 75 tiles max audible distance
        let dist = pos.0.distance(listener.0);
        if dist < max_distance {
            let falloff = (1.0 - (dist / max_distance)).max(0.0);
            let effective_vol = falloff * self.sfx_volume * self.master_volume;
            if effective_vol > 0.05 {
                self.play(sound);
            }
        }
    }

    pub fn is_sound_loaded(&self, sound: SoundId) -> bool {
        self.sound_buffers.contains_key(&sound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_engine_load_and_spatial() {
        let mut engine = AudioEngine::new();
        let base = Path::new(r"C:\Users\ستوديو طيبة\Desktop\Terraria\Content\Sounds");
        if base.exists() {
            engine.load_essential_sounds(base);
            assert!(engine.is_sound_loaded(SoundId::ItemSwing));
            assert!(engine.is_sound_loaded(SoundId::NpcHit));
            assert!(engine.is_sound_loaded(SoundId::NpcKilled));
            assert!(engine.is_sound_loaded(SoundId::MagicShoot));
            assert!(engine.is_sound_loaded(SoundId::SpaceGunShoot));
        }

        // Test spatial falloff logic
        let listener = WorldPos::new(100.0, 100.0);
        let near = WorldPos::new(120.0, 100.0);
        let far = WorldPos::new(2000.0, 100.0);

        engine.play_spatial(SoundId::ItemSwing, near, listener);
        engine.play_spatial(SoundId::ItemSwing, far, listener);
    }
}
