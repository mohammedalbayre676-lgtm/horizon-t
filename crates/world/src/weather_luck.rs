//! Dynamic Terraria 1.4.5.0 weather, atmospheric events, and Luck mechanics.
//!
//! Covers wind speed (mph), rain/thunderstorm/blizzard/sandstorm, Windy Days,
//! Lantern Nights, Parties, 8-phase lunar cycle, and the exact `TerrariaLuckState`
//! aggregation and `Player.RollLuck` reroll formula.

use serde::{Deserialize, Serialize};

/// Dynamic weather, atmospheric events, and lunar cycle state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeatherAndEventsState {
    /// Normalized wind velocity in `-1.0..=1.0` (`wind_mph = wind_speed * 50.0`).
    pub wind_speed: f32,
    /// Current rain intensity in `0.0..=1.0`.
    pub rain_intensity: f32,
    /// Remaining duration of active rain in simulation ticks.
    pub rain_time_remaining: u32,
    /// Whether a Desert Sandstorm is currently active.
    pub sandstorm_active: bool,
    /// Whether a celebratory Lantern Night is currently active.
    pub lantern_night_active: bool,
    /// Whether a Lantern Night is queued for the next dusk (e.g. after defeating a boss).
    pub lantern_night_pending: bool,
    /// Whether a Town NPC Party is currently active.
    pub party_active: bool,
    /// Current lunar phase (`0..=7`: 0 = Full Moon, 4 = New Moon).
    pub moon_phase: u8,
    #[serde(default = "default_true")]
    last_is_daytime: bool,
}

fn default_true() -> bool {
    true
}

impl Default for WeatherAndEventsState {
    fn default() -> Self {
        Self::new()
    }
}

impl WeatherAndEventsState {
    /// Creates a calm, clear daytime weather state on a Full Moon (`moon_phase = 0`).
    pub const fn new() -> Self {
        Self {
            wind_speed: 0.0,
            rain_intensity: 0.0,
            rain_time_remaining: 0,
            sandstorm_active: false,
            lantern_night_active: false,
            lantern_night_pending: false,
            party_active: false,
            moon_phase: 0,
            last_is_daytime: true,
        }
    }

    /// Returns signed wind speed in Terraria miles per hour (`-50.0..=50.0`).
    #[inline]
    pub fn wind_mph(&self) -> f32 {
        self.wind_speed.clamp(-1.0, 1.0) * 50.0
    }

    /// Returns `true` when rain is currently falling.
    #[inline]
    pub fn is_raining(&self) -> bool {
        self.rain_intensity > 0.0 || self.rain_time_remaining > 0
    }

    /// Returns `true` during a Terraria Thunderstorm (raining with `|wind_mph| >= 32.0`).
    #[inline]
    pub fn is_thunderstorm(&self) -> bool {
        self.is_raining() && self.wind_mph().abs() >= 32.0
    }

    /// Returns `true` when standing in a Snow biome during rain.
    #[inline]
    pub fn is_blizzard(&self, in_snow: bool) -> bool {
        in_snow && self.is_raining()
    }

    /// Returns `true` when standing in a Desert biome during an active Sandstorm.
    #[inline]
    pub fn is_sandstorm(&self, in_desert: bool) -> bool {
        in_desert && self.sandstorm_active
    }

    /// Returns `true` during a Terraria Windy Day (`|wind_mph| >= 20.0`).
    #[inline]
    pub fn is_windy_day(&self) -> bool {
        self.wind_mph().abs() >= 20.0
    }

    /// Queues a celebratory Lantern Night for the next dusk when a boss or invasion is defeated.
    #[inline]
    pub fn on_boss_defeated(&mut self) {
        self.lantern_night_pending = true;
    }

    /// Starts rain for `duration_ticks` with initial `intensity` clamped to `0.05..=1.0`.
    pub fn start_rain(&mut self, duration_ticks: u32, intensity: f32) {
        self.rain_time_remaining = duration_ticks;
        self.rain_intensity = if duration_ticks > 0 {
            intensity.clamp(0.05, 1.0)
        } else {
            0.0
        };
    }

    /// Advances weather timers, wind drift, dusk/dawn Lantern Night transitions, and moon phase by one tick.
    pub fn step_tick(&mut self, is_daytime: bool, rng_seed: u64) {
        // 1. Update rain timer & intensity fade
        if self.rain_time_remaining > 0 {
            self.rain_time_remaining -= 1;
            if self.rain_intensity <= 0.0 {
                self.rain_intensity = 0.25;
            }
            if self.rain_time_remaining == 0 {
                self.rain_intensity = 0.0;
            }
        } else if self.rain_intensity > 0.0 {
            self.rain_intensity = (self.rain_intensity - 0.01).max(0.0);
        }

        // 2. Day <-> Night transitions
        if self.last_is_daytime && !is_daytime {
            // Dusk: advance moon phase (0..=7) and activate pending Lantern Night
            self.moon_phase = (self.moon_phase + 1) % 8;
            if self.lantern_night_pending {
                self.lantern_night_active = true;
                self.lantern_night_pending = false;
            } else {
                self.lantern_night_active = false;
            }
        } else if !self.last_is_daytime && is_daytime {
            // Dawn: Lantern Night and Party conclude; evaluate daytime wind & Sandstorm
            self.lantern_night_active = false;
            self.party_active = false;

            let mixed = splitmix64(rng_seed ^ u64::from(self.moon_phase));
            let wind_unit = ((mixed & 0xFFFF) as f32 / 32767.5) - 1.0; // -1.0..=1.0
            self.wind_speed = wind_unit.clamp(-1.0, 1.0);
            self.sandstorm_active =
                self.wind_mph().abs() >= 30.0 && (mixed >> 16).is_multiple_of(4);
        }

        self.last_is_daytime = is_daytime;
    }
}

#[inline]
const fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Complete Terraria 1.4.5.0 player luck state matching `Terraria.Player.RecalculateLuck`
/// and `Terraria.Player.RollLuck`.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct TerrariaLuckState {
    /// Biome torch luck in `-0.2..=+0.2`.
    pub torch_luck: f32,
    /// Ladybug interaction luck in `-0.4..=+0.4`.
    pub ladybug_luck: f32,
    /// Garden Gnome nearby (`+0.2`).
    pub garden_gnome_nearby: bool,
    /// Active Luck Potion tier (`0=0.0, 1=0.1 Lesser, 2=0.2 Standard, 3=0.3 Greater`).
    pub luck_potion_tier: u8,
    /// Permanent Galaxy Pearl consumed (`+0.03`).
    pub galaxy_pearl: bool,
    /// Active Lantern Night (`+0.3`).
    pub lantern_night: bool,
    /// Shimmered Coin Luck in `0.0..=0.2`.
    pub coin_luck: f32,
}

impl TerrariaLuckState {
    /// Computes total combined Terraria luck score across all 7 canonical luck sources.
    #[inline]
    pub fn total_luck(&self) -> f32 {
        let potion = match self.luck_potion_tier {
            0 => 0.0,
            1 => 0.1,
            2 => 0.2,
            _ => 0.3,
        };
        let gnome = if self.garden_gnome_nearby { 0.2 } else { 0.0 };
        let pearl = if self.galaxy_pearl { 0.03 } else { 0.0 };
        let lantern = if self.lantern_night { 0.3 } else { 0.0 };

        self.torch_luck.clamp(-0.2, 0.2)
            + self.ladybug_luck.clamp(-0.4, 0.4)
            + gnome
            + potion
            + pearl
            + lantern
            + self.coin_luck.clamp(0.0, 0.2)
    }

    /// Evaluates a `1 / denom` drop/event roll modified by `luck` using Terraria's
    /// positive/negative luck reroll formula (`Player.RollLuck`).
    ///
    /// - `luck == 0.0`: succeeds iff `roll_a % denom == 0`.
    /// - `luck > 0.0`: if the initial roll misses, grants a favorable reroll scaled by `luck`
    ///   using `roll_b` (always rerolling when `luck >= 1.0`).
    /// - `luck < 0.0`: if the initial roll hits, forces a penalty confirmation reroll scaled by
    ///   `-luck` using `roll_b` (requiring both rolls to succeed when `luck <= -1.0`).
    pub fn roll_luck(denom: u32, luck: f32, roll_a: u32, roll_b: u32) -> bool {
        if denom == 0 {
            return false;
        }
        if denom == 1 {
            return true;
        }

        let hit_a = roll_a.is_multiple_of(denom);
        if luck > 0.0 {
            if hit_a {
                return true;
            }
            let pos = luck.clamp(0.0, 1.0);
            if pos >= 1.0 {
                return roll_b.is_multiple_of(denom);
            }
            let scaled_denom = ((denom as f32) / pos).round().max(denom as f32) as u32;
            roll_b.is_multiple_of(scaled_denom)
        } else if luck < 0.0 {
            if !hit_a {
                return false;
            }
            let neg = (-luck).clamp(0.0, 1.0);
            if neg >= 1.0 {
                return roll_b.is_multiple_of(denom);
            }
            if roll_b.is_multiple_of(denom) {
                return true;
            }
            let gate = ((roll_b / denom) % 1000) as f32 / 1000.0;
            gate >= neg
        } else {
            hit_a
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_states_wind_thunderstorm_blizzard_sandstorm_and_lantern_night() {
        let mut w = WeatherAndEventsState::new();
        assert_eq!(w.wind_mph(), 0.0);
        assert!(!w.is_raining());
        assert!(!w.is_windy_day());
        assert!(!w.is_thunderstorm());
        assert!(!w.is_blizzard(true));
        assert!(!w.is_sandstorm(true));

        // Windy day at |wind_mph| >= 20
        w.wind_speed = 0.40;
        assert!((w.wind_mph() - 20.0).abs() < 1e-4);
        assert!(w.is_windy_day());
        assert!(!w.is_thunderstorm());

        // Start rain + strong wind -> Thunderstorm & Blizzard in Snow
        w.wind_speed = -0.70; // -35 mph
        w.start_rain(3, 0.8);
        assert!(w.is_raining());
        assert!(w.is_thunderstorm());
        assert!(w.is_blizzard(true));
        assert!(!w.is_blizzard(false));

        // Sandstorm only in Desert
        w.sandstorm_active = true;
        assert!(w.is_sandstorm(true));
        assert!(!w.is_sandstorm(false));

        // Boss defeat queues Lantern Night for next dusk
        w.on_boss_defeated();
        assert!(w.lantern_night_pending);
        assert!(!w.lantern_night_active);

        // Daytime ticks decrement rain
        w.step_tick(true, 1);
        w.step_tick(true, 2);
        assert_eq!(w.rain_time_remaining, 1);
        assert!(w.is_raining());

        // Transition to dusk: moon phase increments, Lantern Night activates, rain finishes
        w.step_tick(false, 3);
        assert_eq!(w.moon_phase, 1);
        assert!(w.lantern_night_active);
        assert!(!w.lantern_night_pending);
        assert!(!w.is_raining());

        // Transition back to dawn: Lantern Night ends
        w.step_tick(true, 4);
        assert!(!w.lantern_night_active);
    }

    #[test]
    fn luck_state_sums_all_sources_and_roll_luck_matches_positive_negative_rerolls() {
        let luck = TerrariaLuckState {
            torch_luck: 0.25,          // clamps to 0.2
            ladybug_luck: 0.4,         // 0.4
            garden_gnome_nearby: true, // 0.2
            luck_potion_tier: 3,       // 0.3
            galaxy_pearl: true,        // 0.03
            lantern_night: true,       // 0.3
            coin_luck: 0.25,           // clamps to 0.2
        };
        assert!((luck.total_luck() - 1.63).abs() < 1e-4);

        let bad_luck = TerrariaLuckState {
            torch_luck: -0.5,   // clamps to -0.2
            ladybug_luck: -0.5, // clamps to -0.4
            ..Default::default()
        };
        assert!((bad_luck.total_luck() - (-0.6)).abs() < 1e-4);

        // Edge denominators
        assert!(!TerrariaLuckState::roll_luck(0, 1.0, 0, 0));
        assert!(TerrariaLuckState::roll_luck(1, -1.0, 5, 7));

        // Neutral luck: purely roll_a % denom == 0
        assert!(TerrariaLuckState::roll_luck(10, 0.0, 0, 1));
        assert!(!TerrariaLuckState::roll_luck(10, 0.0, 1, 0));

        // Positive luck rescues misses via roll_b
        assert!(TerrariaLuckState::roll_luck(10, 0.5, 1, 0));
        assert!(TerrariaLuckState::roll_luck(10, 1.0, 3, 20));
        assert!(!TerrariaLuckState::roll_luck(10, 1.0, 3, 7));

        // Negative luck cancels hits unless reroll also passes
        assert!(!TerrariaLuckState::roll_luck(10, -1.0, 0, 1));
        assert!(TerrariaLuckState::roll_luck(10, -1.0, 0, 20));
        assert!(!TerrariaLuckState::roll_luck(10, -0.5, 0, 1));

        // Statistical monotonicity over 10,000 deterministic samples for 1/10 drop
        let mut neutral_hits = 0u32;
        let mut pos_hits = 0u32;
        let mut neg_hits = 0u32;
        for i in 0..10_000u32 {
            let a = i;
            let b = i.wrapping_mul(2654435761) >> 16;
            if TerrariaLuckState::roll_luck(10, 0.0, a, b) {
                neutral_hits += 1;
            }
            if TerrariaLuckState::roll_luck(10, 0.5, a, b) {
                pos_hits += 1;
            }
            if TerrariaLuckState::roll_luck(10, -0.5, a, b) {
                neg_hits += 1;
            }
        }
        assert_eq!(neutral_hits, 1000);
        assert!(
            pos_hits > neutral_hits,
            "pos={pos_hits} <= neutral={neutral_hits}"
        );
        assert!(
            neg_hits < neutral_hits,
            "neg={neg_hits} >= neutral={neutral_hits}"
        );
    }
}
