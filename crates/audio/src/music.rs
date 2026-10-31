//! Music track selector based on biome, event, and boss conditions.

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
}

pub struct MusicManager {
    pub current_track: Option<MusicTrack>,
    pub fade_progress: f32,
}

impl Default for MusicManager {
    fn default() -> Self {
        Self {
            current_track: None,
            fade_progress: 1.0,
        }
    }
}
