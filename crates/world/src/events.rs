//! World events state machines, natural scheduling triggers, and progression tracking (v1.4.5.0).
//!
//! Covers Blood Moon, Slime Rain, and Goblin Army invasions.

use serde::{Deserialize, Serialize};
use terraria_core::prelude::ItemId;

// ============================================================================
// Blood Moon
// ============================================================================

pub const BLOODY_TEAR_ITEM_ID: ItemId = ItemId(4271);
pub const BLOOD_MOON_MIN_HP: i32 = 120;
pub const BLOOD_MOON_RISING_MSG: &str = "The Blood Moon is rising...";

/// State tracker for the Blood Moon night event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BloodMoonEvent {
    pub active: bool,
    #[serde(default)]
    pub celebration_world: bool,
}

impl BloodMoonEvent {
    pub const fn new() -> Self {
        Self {
            active: false,
            celebration_world: false,
        }
    }

    /// Evaluates natural Blood Moon trigger at dusk (1/9 chance when player max HP >= 120,
    /// not already active, and moon phase is not a New Moon).
    pub fn roll_dusk_trigger(&mut self, roll: u64, player_max_hp: i32, moon_phase: i32) -> bool {
        // Moon phase 4 is New Moon in Terraria; natural blood moons do not rise on a new moon.
        if self.active || player_max_hp <= BLOOD_MOON_MIN_HP || moon_phase == 4 {
            return false;
        }
        if roll.is_multiple_of(if self.celebration_world { 6 } else { 9 }) {
            self.active = true;
            true
        } else {
            false
        }
    }

    /// Forces a Blood Moon using Bloody Tear (Item 4271).
    /// Can only be summoned during the night and when a Blood Moon is not already in progress.
    pub fn force_trigger(&mut self, is_daytime: bool) -> bool {
        if is_daytime || self.active {
            return false;
        }
        self.active = true;
        true
    }

    /// Ticks the Blood Moon. When dawn arrives (is_daytime == true), the Blood Moon automatically ends.
    /// Returns true if a Blood Moon was active and has now concluded.
    pub fn tick(&mut self, is_daytime: bool) -> bool {
        if self.active && is_daytime {
            self.active = false;
            true
        } else {
            false
        }
    }
}

// ============================================================================
// Slime Rain
// ============================================================================

pub const SLIME_RAIN_FIRST_KILL_TARGET: i32 = 150;
pub const SLIME_RAIN_REPEAT_KILL_TARGET: i32 = 75;
pub const SLIME_RAIN_MIN_DURATION_TICKS: f64 = 9.0 * 3600.0; // 32,400 ticks (9 in-game hours)
pub const SLIME_RAIN_MAX_DURATION_TICKS: f64 = 15.0 * 3600.0; // 54,000 ticks (15 in-game hours)
pub const SLIME_RAIN_MIN_HP: i32 = 140;
pub const SLIME_RAIN_COOLDOWN_DAYS: i32 = 7;
pub const SLIME_RAIN_DEFAULT_COOLDOWN_TICKS: f64 = 7.0 * 54_000.0; // 378,000 ticks (~7 in-game days)

pub const SLIME_RAIN_START_MSG: &str = "Slime is falling from the sky!";
pub const KING_SLIME_AWOKEN_MSG: &str = "King Slime has awoken!";
pub const SLIME_RAIN_STOPPED_MSG: &str = "Slime has stopped falling from the sky.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlimeRainKillResult {
    /// Slime Rain is not active; kill ignored.
    Inactive,
    /// Progress update towards spawning King Slime.
    Progress { current: i32, target: i32 },
    /// Kill threshold reached: King Slime must spawn!
    SpawnKingSlime,
    /// King Slime has already been spawned during this Slime Rain event.
    AlreadySpawned,
}

/// State tracker for the daytime Slime Rain event.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlimeRainEvent {
    pub active: bool,
    pub time_left: f64,
    pub slime_kills: i32,
    pub king_slime_spawned: bool,
    #[serde(default)]
    pub cooldown_ticks: f64,
    #[serde(default)]
    pub downed_slime_king: bool,
}

impl Default for SlimeRainEvent {
    fn default() -> Self {
        Self {
            active: false,
            time_left: 0.0,
            slime_kills: 0,
            king_slime_spawned: false,
            cooldown_ticks: 0.0,
            downed_slime_king: false,
        }
    }
}

impl SlimeRainEvent {
    pub const fn new() -> Self {
        Self {
            active: false,
            time_left: 0.0,
            slime_kills: 0,
            king_slime_spawned: false,
            cooldown_ticks: 0.0,
            downed_slime_king: false,
        }
    }

    /// Evaluates triggering Slime Rain during the daytime.
    /// Duration is clamped between 9 and 15 in-game hours (32,400 to 54,000 ticks).
    pub fn try_start(&mut self, is_daytime: bool, duration_ticks: f64) -> bool {
        if !is_daytime || self.active {
            return false;
        }
        let duration =
            duration_ticks.clamp(SLIME_RAIN_MIN_DURATION_TICKS, SLIME_RAIN_MAX_DURATION_TICKS);
        self.active = true;
        self.time_left = duration;
        self.slime_kills = 0;
        self.king_slime_spawned = false;
        true
    }

    /// Checks whether natural Slime Rain can be rolled/started.
    /// Conditions:
    /// - Daytime only (`is_daytime == true`)
    /// - Not already active
    /// - At least one player with max HP > 140
    /// - Cooldown after previous rain expired (`cooldown_ticks <= 0.0`)
    #[inline]
    pub fn is_eligible(&self, is_daytime: bool, player_max_hp: i32) -> bool {
        is_daytime
            && !self.active
            && player_max_hp > SLIME_RAIN_MIN_HP
            && self.cooldown_ticks <= 0.0
    }

    /// Evaluates natural daytime Slime Rain scheduling check.
    /// Odds:
    /// - Pre-King Slime: 1/14 (~7.14%)
    /// - Repeat pre-Hardmode: 1/21 (~4.76%)
    /// - Hardmode: 1/30 (~3.33%)
    pub fn roll_day_trigger(
        &mut self,
        roll: u64,
        is_daytime: bool,
        player_max_hp: i32,
        downed_slime_king: bool,
        hard_mode: bool,
        duration_ticks: f64,
    ) -> bool {
        if !self.is_eligible(is_daytime, player_max_hp) {
            return false;
        }
        let denominator = if downed_slime_king || self.downed_slime_king {
            if hard_mode {
                30
            } else {
                21
            }
        } else {
            14
        };
        if roll.is_multiple_of(denominator) {
            self.try_start(is_daytime, duration_ticks)
        } else {
            false
        }
    }

    /// Explicitly sets the remaining cooldown ticks before another Slime Rain can occur naturally.
    pub fn set_cooldown(&mut self, ticks: f64) {
        self.cooldown_ticks = ticks.max(0.0);
    }

    /// Resets the cooldown to zero, allowing immediate natural eligibility.
    pub fn reset_cooldown(&mut self) {
        self.cooldown_ticks = 0.0;
    }

    /// Evaluates whether an active Slime Rain can spawn live rain slimes at the given location and conditions.
    ///
    /// Requires:
    /// - Slime Rain is actively running (`self.active`)
    /// - Target location is on the surface (`player_y < surface_layer`)
    /// - `spawn_roll` passes the rain frequency gate (e.g. 1 in 3 chance / roll % 3 == 0)
    #[inline]
    pub fn active_rain_spawn_ready(
        &self,
        is_daytime: bool,
        player_y: f64,
        surface_layer: f64,
        spawn_roll: u32,
    ) -> bool {
        if !self.active || player_y >= surface_layer {
            return false;
        }
        let rate_divisor = if is_daytime { 3 } else { 5 };
        spawn_roll.is_multiple_of(rate_divisor)
    }

    /// Checks if the player position qualifies for surface-level Slime Rain drops.
    #[inline]
    pub fn is_rain_spawn_zone(&self, player_y: f64, surface_layer: f64) -> bool {
        self.active && player_y < surface_layer
    }

    /// Records a slime kill during Slime Rain.
    /// Tracks slime kills toward King Slime spawn: 150 first time, 75 after King Slime is defeated.
    pub fn record_slime_kill(&mut self, downed_slime_king: bool) -> SlimeRainKillResult {
        if !self.active {
            return SlimeRainKillResult::Inactive;
        }
        if self.king_slime_spawned {
            return SlimeRainKillResult::AlreadySpawned;
        }
        self.slime_kills += 1;
        let target = if downed_slime_king || self.downed_slime_king {
            SLIME_RAIN_REPEAT_KILL_TARGET
        } else {
            SLIME_RAIN_FIRST_KILL_TARGET
        };
        if self.slime_kills >= target {
            self.king_slime_spawned = true;
            SlimeRainKillResult::SpawnKingSlime
        } else {
            SlimeRainKillResult::Progress {
                current: self.slime_kills,
                target,
            }
        }
    }

    /// Defeating King Slime ends the Slime Rain early and sets cooldown.
    pub fn on_king_slime_defeated(&mut self) -> bool {
        if self.active {
            self.active = false;
            self.time_left = 0.0;
            self.downed_slime_king = true;
            self.cooldown_ticks = SLIME_RAIN_DEFAULT_COOLDOWN_TICKS;
            true
        } else {
            false
        }
    }

    /// Advances the event and cooldown timers by `delta_ticks`.
    /// Decrements `cooldown_ticks` when cooldown is active.
    /// Returns true if the Slime Rain naturally timed out and ended.
    pub fn tick(&mut self, delta_ticks: f64) -> bool {
        if self.cooldown_ticks > 0.0 {
            self.cooldown_ticks = (self.cooldown_ticks - delta_ticks).max(0.0);
        }
        if !self.active {
            return false;
        }
        self.time_left -= delta_ticks;
        if self.time_left <= 0.0 {
            self.active = false;
            self.time_left = 0.0;
            self.cooldown_ticks = SLIME_RAIN_DEFAULT_COOLDOWN_TICKS;
            true
        } else {
            false
        }
    }
}

// ============================================================================
// Goblin Army
// ============================================================================

pub const GOBLIN_BATTLE_STANDARD_ITEM_ID: ItemId = ItemId(361);
pub const GOBLIN_ARMY_MIN_HP: i32 = 200;
pub const INVASION_TYPE_GOBLIN: i32 = 1;
pub const MIN_TOWN_NPCS_FOR_TARGET: usize = 2;
pub const INVASION_AREA_RADIUS: f64 = 160.0; // 160 tiles = 2560 pixels

pub const GOBLIN_APPROACHING_WEST_MSG: &str = "A goblin army is approaching from the west!";
pub const GOBLIN_APPROACHING_EAST_MSG: &str = "A goblin army is approaching from the east!";
pub const GOBLIN_ARRIVED_MSG: &str = "The goblin army has arrived!";
pub const GOBLIN_DEFEATED_MSG: &str = "The goblin army has been defeated!";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoblinArmyKillResult {
    Inactive,
    Progress { remaining: i32, total: i32 },
    Defeated,
}

/// State tracker for the Goblin Army invasion event.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GoblinArmyEvent {
    pub active: bool,
    pub invasion_size: i32,
    pub invasion_size_start: i32,
    pub invasion_delay: i32,
    pub invasion_x: f64,
    pub downed_goblins: bool,
    #[serde(default)]
    pub hard_mode: bool,
    #[serde(default)]
    pub target_x: f64,
}

impl Default for GoblinArmyEvent {
    fn default() -> Self {
        Self {
            active: false,
            invasion_size: 0,
            invasion_size_start: 0,
            invasion_delay: 0,
            invasion_x: 0.0,
            downed_goblins: false,
            hard_mode: false,
            target_x: 0.0,
        }
    }
}

impl GoblinArmyEvent {
    pub const fn new() -> Self {
        Self {
            active: false,
            invasion_size: 0,
            invasion_size_start: 0,
            invasion_delay: 0,
            invasion_x: 0.0,
            downed_goblins: false,
            hard_mode: false,
            target_x: 0.0,
        }
    }

    /// Authentic goblin invasion size: 80 + 40 per player (minimum 1 player = 120).
    pub const fn calculate_size(player_count: i32) -> i32 {
        let players = if player_count < 1 { 1 } else { player_count };
        80 + 40 * players
    }

    /// Evaluates natural Goblin Army invasion check at dawn (4:30 AM).
    /// Conditions:
    /// - At least one Shadow Orb / Crimson Heart smashed
    /// - At least one player max HP >= 200
    /// - No active invasion
    /// - Not recently defeated (invasion_delay <= 0)
    /// - First invasion 1/3; repeat pre-Hardmode invasions 1/30.
    pub fn roll_dawn_trigger(
        &mut self,
        roll: u64,
        shadow_orb_smashed: bool,
        player_max_hp: i32,
        player_count: i32,
        world_width: f64,
        from_west: bool,
    ) -> bool {
        if self.active
            || !shadow_orb_smashed
            || player_max_hp < GOBLIN_ARMY_MIN_HP
            || self.invasion_delay > 0
        {
            return false;
        }
        let denominator = if self.downed_goblins {
            if self.hard_mode {
                60
            } else {
                30
            }
        } else {
            3
        };
        if roll.is_multiple_of(denominator) {
            self.start_invasion(player_count, world_width, from_west);
            true
        } else {
            false
        }
    }

    /// Forces a Goblin Army invasion using Goblin Battle Standard (Item 361).
    /// Requires player max HP >= 200 and no active invasion.
    pub fn force_trigger(
        &mut self,
        player_max_hp: i32,
        player_count: i32,
        world_width: f64,
        from_west: bool,
    ) -> bool {
        if self.active || player_max_hp < GOBLIN_ARMY_MIN_HP {
            return false;
        }
        self.start_invasion(player_count, world_width, from_west);
        true
    }

    fn start_invasion(&mut self, player_count: i32, world_width: f64, from_west: bool) {
        let size = Self::calculate_size(player_count);
        self.active = true;
        self.invasion_size = size;
        self.invasion_size_start = size;
        self.invasion_x = if from_west { 0.0 } else { world_width.max(0.0) };
        if self.target_x == 0.0 {
            self.target_x = world_width.max(0.0) / 2.0;
        }
    }

    /// Starts invasion with an explicit destination target coordinate (e.g. town area).
    pub fn start_invasion_with_target(
        &mut self,
        player_count: i32,
        world_width: f64,
        from_west: bool,
        target_x: f64,
    ) {
        self.target_x = target_x;
        self.start_invasion(player_count, world_width, from_west);
    }

    /// Evaluates the invasion destination: defaults to `world_spawn_x`, but if town NPCs
    /// are clustered elsewhere with >= 2 NPCs, targets the primary town cluster.
    ///
    /// If multiple town clusters qualify (each with >= 2 NPCs), chooses the cluster with the
    /// most NPCs; in the event of a tie, selects the one closest to `world_spawn_x`.
    pub fn choose_target_x(world_spawn_x: f64, town_clusters: &[(f64, usize)]) -> f64 {
        let mut best: Option<(f64, usize, f64)> = None;
        for &(center_x, count) in town_clusters {
            if count < MIN_TOWN_NPCS_FOR_TARGET {
                continue;
            }
            let dist = (center_x - world_spawn_x).abs();
            match best {
                None => best = Some((center_x, count, dist)),
                Some((_, best_count, best_dist)) => {
                    if count > best_count || (count == best_count && dist < best_dist) {
                        best = Some((center_x, count, dist));
                    }
                }
            }
        }
        best.map(|(center, _, _)| center).unwrap_or(world_spawn_x)
    }

    /// Sets or updates the target destination x-coordinate for the army march.
    pub fn set_target_x(&mut self, target_x: f64) {
        self.target_x = target_x;
    }

    /// Evaluates natural Goblin Army invasion check at dawn (4:30 AM) with town-area targeting.
    #[allow(clippy::too_many_arguments)]
    pub fn roll_dawn_trigger_with_target(
        &mut self,
        roll: u64,
        shadow_orb_smashed: bool,
        player_max_hp: i32,
        player_count: i32,
        world_width: f64,
        from_west: bool,
        target_x: f64,
    ) -> bool {
        self.target_x = target_x;
        self.roll_dawn_trigger(
            roll,
            shadow_orb_smashed,
            player_max_hp,
            player_count,
            world_width,
            from_west,
        )
    }

    /// Forces a Goblin Army invasion with specific target destination.
    pub fn force_trigger_with_target(
        &mut self,
        player_max_hp: i32,
        player_count: i32,
        world_width: f64,
        from_west: bool,
        target_x: f64,
    ) -> bool {
        self.target_x = target_x;
        self.force_trigger(player_max_hp, player_count, world_width, from_west)
    }

    /// Records a goblin slain during the invasion.
    /// Tracks invasion progress from `invasion_size_start` down to 0.
    /// When size reaches 0, marks completed and sets `downed_goblins = true`.
    pub fn record_goblin_kill(&mut self) -> GoblinArmyKillResult {
        if !self.active {
            return GoblinArmyKillResult::Inactive;
        }
        self.invasion_size = (self.invasion_size - 1).max(0);
        if self.invasion_size == 0 {
            self.active = false;
            self.downed_goblins = true;
            self.invasion_delay = 0; // The next natural roll occurs at the next dawn.
            GoblinArmyKillResult::Defeated
        } else {
            GoblinArmyKillResult::Progress {
                remaining: self.invasion_size,
                total: self.invasion_size_start,
            }
        }
    }

    /// Current progress fraction from 0.0 to 1.0.
    pub fn progress_fraction(&self) -> f32 {
        if !self.active || self.invasion_size_start <= 0 {
            0.0
        } else {
            let killed = self.invasion_size_start - self.invasion_size;
            (killed as f32 / self.invasion_size_start as f32).clamp(0.0, 1.0)
        }
    }

    /// Advances invasion march towards `target_x` at `speed`.
    /// Returns true once the army has arrived at spawn (within 1.0 tile).
    pub fn update_position(&mut self, target_x: f64, speed: f64) -> bool {
        if !self.active {
            return false;
        }
        self.target_x = target_x;
        let diff = target_x - self.invasion_x;
        if diff.abs() <= speed {
            self.invasion_x = target_x;
        } else if diff > 0.0 {
            self.invasion_x += speed;
        } else {
            self.invasion_x -= speed;
        }
        self.has_arrived(target_x)
    }

    /// Advances invasion march towards `self.target_x` at `speed`.
    /// Returns true once the army has arrived at the target (within 1.0 tile).
    pub fn update_march(&mut self, speed: f64) -> bool {
        self.update_position(self.target_x, speed)
    }

    /// Coordinates are in tiles, matching the native world header. Arrival means reaching spawn.
    pub fn has_arrived(&self, target_x: f64) -> bool {
        self.active && (self.invasion_x - target_x).abs() <= 1.0
    }

    /// Checks if the invasion has arrived at its configured target.
    pub fn has_arrived_target(&self) -> bool {
        self.has_arrived(self.target_x)
    }

    /// Checks if the specified x coordinate is within active invasion spawn range of `target_x`
    /// (within 160 tiles / 2560 px).
    pub fn is_in_invasion_zone(&self, x: f64, target_x: f64) -> bool {
        self.active && (x - target_x).abs() <= INVASION_AREA_RADIUS
    }

    /// Decrements invasion cooldown delay (called at dawn).
    pub fn tick_dawn_delay(&mut self) {
        if self.invasion_delay > 0 {
            self.invasion_delay -= 1;
        }
    }
}

// ============================================================================
// Consolidated World Events Manager
// ============================================================================

/// Consolidated manager coordinating Blood Moon, Slime Rain, and Goblin Army events.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct WorldEventsManager {
    pub blood_moon: BloodMoonEvent,
    pub slime_rain: SlimeRainEvent,
    pub goblin_army: GoblinArmyEvent,
}

impl WorldEventsManager {
    pub const fn new() -> Self {
        Self {
            blood_moon: BloodMoonEvent::new(),
            slime_rain: SlimeRainEvent::new(),
            goblin_army: GoblinArmyEvent::new(),
        }
    }

    /// Handles time-of-day transitions:
    /// - At dusk (`was_daytime && !is_daytime`): tests Blood Moon 1/9 trigger.
    /// - At dawn (`!was_daytime && is_daytime`): ends Blood Moon, ticks Goblin delay, tests Goblin 1/3 trigger.
    #[allow(clippy::too_many_arguments)]
    pub fn handle_day_transition(
        &mut self,
        is_daytime: bool,
        was_daytime: bool,
        player_max_hp: i32,
        player_count: i32,
        shadow_orb_smashed: bool,
        moon_phase: i32,
        world_width: f64,
        seed: u64,
    ) -> Option<&'static str> {
        if was_daytime && !is_daytime {
            // Dusk transition -> 7:30 PM
            if self
                .blood_moon
                .roll_dusk_trigger(seed, player_max_hp, moon_phase)
            {
                return Some(BLOOD_MOON_RISING_MSG);
            }
        } else if !was_daytime && is_daytime {
            // Dawn transition -> 4:30 AM
            self.blood_moon.tick(true);
            self.goblin_army.tick_dawn_delay();
            let from_west = (seed >> 16).is_multiple_of(2);
            if self.goblin_army.roll_dawn_trigger(
                seed,
                shadow_orb_smashed,
                player_max_hp,
                player_count,
                world_width,
                from_west,
            ) {
                return Some(if from_west {
                    GOBLIN_APPROACHING_WEST_MSG
                } else {
                    GOBLIN_APPROACHING_EAST_MSG
                });
            }
        }
        None
    }

    /// Handles time-of-day transitions with town cluster support for Goblin Army targeting:
    /// - At dusk (`was_daytime && !is_daytime`): tests Blood Moon 1/9 trigger.
    /// - At dawn (`!was_daytime && is_daytime`): ends Blood Moon, ticks Goblin delay, tests Goblin 1/3 trigger targeting town.
    #[allow(clippy::too_many_arguments)]
    pub fn handle_day_transition_with_towns(
        &mut self,
        is_daytime: bool,
        was_daytime: bool,
        player_max_hp: i32,
        player_count: i32,
        shadow_orb_smashed: bool,
        moon_phase: i32,
        world_width: f64,
        world_spawn_x: f64,
        town_clusters: &[(f64, usize)],
        seed: u64,
    ) -> Option<&'static str> {
        let target_x = GoblinArmyEvent::choose_target_x(world_spawn_x, town_clusters);
        self.goblin_army.target_x = target_x;
        self.handle_day_transition(
            is_daytime,
            was_daytime,
            player_max_hp,
            player_count,
            shadow_orb_smashed,
            moon_phase,
            world_width,
            seed,
        )
    }

    /// Evaluates daytime Slime Rain scheduling.
    pub fn try_schedule_slime_rain(
        &mut self,
        roll: u64,
        is_daytime: bool,
        player_max_hp: i32,
        downed_slime_king: bool,
        hard_mode: bool,
        duration_ticks: f64,
    ) -> Option<&'static str> {
        if self.slime_rain.roll_day_trigger(
            roll,
            is_daytime,
            player_max_hp,
            downed_slime_king,
            hard_mode,
            duration_ticks,
        ) {
            Some(SLIME_RAIN_START_MSG)
        } else {
            None
        }
    }

    /// Ticks active event timers and cooldowns by `delta_ticks`.
    pub fn tick(&mut self, delta_ticks: f64, is_daytime: bool) {
        self.blood_moon.tick(is_daytime);
        self.slime_rain.tick(delta_ticks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_invasion_odds_change_only_after_defeat_and_in_hardmode() {
        for (downed, hard, denominator) in [(false, false, 3), (true, false, 30), (true, true, 60)]
        {
            let mut successes = 0;
            for roll in 0..60 {
                let mut army = GoblinArmyEvent::new();
                army.downed_goblins = downed;
                army.hard_mode = hard;
                successes += i32::from(army.roll_dawn_trigger(roll, true, 200, 1, 4200.0, false));
                if army.active {
                    assert_eq!(army.invasion_x, 4200.0);
                }
            }
            assert_eq!(successes, 60 / denominator);
        }
    }

    #[test]
    fn blood_moon_requires_more_than_120_health_and_honors_special_seed_odds() {
        for (celebration, denominator) in [(false, 9), (true, 6)] {
            let mut successes = 0;
            for roll in 0..18 {
                let mut moon = BloodMoonEvent::new();
                moon.celebration_world = celebration;
                assert!(!moon.roll_dusk_trigger(roll, 120, 0));
                assert!(!moon.roll_dusk_trigger(roll, 140, 4));
                successes += i32::from(moon.roll_dusk_trigger(roll, 140, 0));
            }
            assert_eq!(successes, 18 / denominator);
        }
    }

    #[test]
    fn test_blood_moon_triggers_and_transitions() {
        let mut bm = BloodMoonEvent::new();
        assert!(!bm.active);

        // Player max HP < 120: cannot trigger naturally even on roll % 9 == 0
        assert!(!bm.roll_dusk_trigger(0, 100, 0));
        assert!(!bm.active);

        // Moon phase 4 (New Moon): cannot trigger naturally
        assert!(!bm.roll_dusk_trigger(0, 200, 4));
        assert!(!bm.active);

        // Non-matching roll (e.g. 5 % 9 != 0): cannot trigger
        assert!(!bm.roll_dusk_trigger(5, 200, 0));
        assert!(!bm.active);

        // Valid conditions (HP >= 120, not new moon, roll % 9 == 0): triggers!
        assert!(!bm.roll_dusk_trigger(18, 120, 0));
        assert!(bm.roll_dusk_trigger(18, 140, 0));
        assert!(bm.active);

        // While active, cannot trigger again
        assert!(!bm.roll_dusk_trigger(9, 200, 0));

        // Ticking during night keeps Blood Moon active
        assert!(!bm.tick(false));
        assert!(bm.active);

        // Dawn arrival (is_daytime == true) ends Blood Moon
        assert!(bm.tick(true));
        assert!(!bm.active);

        // Bloody Tear forced trigger: cannot force during daytime
        assert!(!bm.force_trigger(true));
        assert!(!bm.active);

        // Bloody Tear forced trigger: forces during night
        assert!(bm.force_trigger(false));
        assert!(bm.active);
        // Cannot force again while already active
        assert!(!bm.force_trigger(false));
    }

    #[test]
    fn test_slime_rain_triggers_kills_and_termination() {
        let mut sr = SlimeRainEvent::new();
        assert!(!sr.active);

        // Cannot start at night
        assert!(!sr.try_start(false, 40000.0));
        assert!(!sr.active);

        // Starts during daytime; duration clamped to 9-15 hours
        assert!(sr.try_start(true, 10000.0)); // < 32400 ticks
        assert!(sr.active);
        assert_eq!(sr.time_left, SLIME_RAIN_MIN_DURATION_TICKS);

        // First time: requires 150 kills to spawn King Slime
        for i in 1..150 {
            assert_eq!(
                sr.record_slime_kill(false),
                SlimeRainKillResult::Progress {
                    current: i,
                    target: 150,
                }
            );
        }
        assert_eq!(
            sr.record_slime_kill(false),
            SlimeRainKillResult::SpawnKingSlime
        );
        assert!(sr.king_slime_spawned);

        // Subsequent kills during same rain are marked AlreadySpawned
        assert_eq!(
            sr.record_slime_kill(false),
            SlimeRainKillResult::AlreadySpawned
        );

        // Defeating King Slime ends Slime Rain early
        assert!(sr.on_king_slime_defeated());
        assert!(!sr.active);
        assert_eq!(sr.time_left, 0.0);

        // Repeat Slime Rain after King Slime previously defeated requires only 75 kills
        assert!(sr.try_start(true, 50000.0));
        for i in 1..75 {
            assert_eq!(
                sr.record_slime_kill(true),
                SlimeRainKillResult::Progress {
                    current: i,
                    target: 75,
                }
            );
        }
        assert_eq!(
            sr.record_slime_kill(true),
            SlimeRainKillResult::SpawnKingSlime
        );

        // Event timer natural expiration
        assert!(!sr.tick(1000.0));
        assert!(sr.active);
        assert!(sr.tick(50000.0));
        assert!(!sr.active);
    }

    #[test]
    fn test_goblin_army_size_natural_and_forced_triggers_and_completion() {
        let mut ga = GoblinArmyEvent::new();
        assert!(!ga.active);

        // Size calculation: 80 + 40 * players
        assert_eq!(GoblinArmyEvent::calculate_size(0), 120);
        assert_eq!(GoblinArmyEvent::calculate_size(1), 120);
        assert_eq!(GoblinArmyEvent::calculate_size(2), 160);
        assert_eq!(GoblinArmyEvent::calculate_size(4), 240);

        // Natural dawn: fails if shadow orb not smashed
        assert!(!ga.roll_dawn_trigger(0, false, 200, 1, 2000.0, true));

        // Natural dawn: fails if player max HP < 200
        assert!(!ga.roll_dawn_trigger(0, true, 180, 1, 2000.0, true));

        // Natural dawn: fails if roll % 3 != 0
        assert!(!ga.roll_dawn_trigger(1, true, 200, 1, 2000.0, true));

        // Natural dawn: succeeds with orb smashed, HP >= 200, roll % 3 == 0
        assert!(ga.roll_dawn_trigger(3, true, 200, 1, 2000.0, true));
        assert!(ga.active);
        assert_eq!(ga.invasion_size, 120);
        assert_eq!(ga.invasion_size_start, 120);

        // Marching to spawn: starts at 0.0 (from west), moves toward 2000.0
        assert_eq!(ga.invasion_x, 0.0);
        // Test with spawn further away (e.g. 5000.0 > 2560.0)
        ga.invasion_x = 0.0;
        assert!(!ga.has_arrived(5000.0));
        ga.update_position(5000.0, 3000.0);
        assert_eq!(ga.invasion_x, 3000.0);
        assert!(!ga.has_arrived(5000.0));
        assert!(ga.update_position(5000.0, 3000.0));
        assert_eq!(ga.invasion_x, 5000.0);

        // Progress kills down to 0
        for _ in 0..119 {
            assert!(matches!(
                ga.record_goblin_kill(),
                GoblinArmyKillResult::Progress { .. }
            ));
        }
        assert_eq!(ga.progress_fraction(), 119.0 / 120.0);
        assert_eq!(ga.record_goblin_kill(), GoblinArmyKillResult::Defeated);
        assert!(!ga.active);
        assert!(ga.downed_goblins);
        assert_eq!(ga.invasion_delay, 0);
        ga.invasion_delay = 7; // A retained external cooldown still blocks natural rolls.

        // While invasion_delay > 0, cannot naturally trigger
        assert!(!ga.roll_dawn_trigger(0, true, 400, 1, 2000.0, true));

        // Forced trigger with Goblin Battle Standard works regardless of shadow orb or delay (if HP >= 200)
        assert!(ga.force_trigger(200, 2, 2000.0, false));
        assert!(ga.active);
        assert_eq!(ga.invasion_size, 160); // 80 + 40 * 2
    }

    #[test]
    fn test_world_events_manager_day_night_cycle() {
        let mut mgr = WorldEventsManager::new();

        // Dawn transition with roll matching Goblin Army (roll % 3 == 0)
        let dawn_msg = mgr.handle_day_transition(
            true,   // is_daytime
            false,  // was_daytime
            200,    // player_max_hp
            1,      // player_count
            true,   // shadow_orb_smashed
            0,      // moon_phase
            2000.0, // spawn_x
            6,      // seed (6 % 3 == 0)
        );
        assert!(dawn_msg.is_some());
        assert!(mgr.goblin_army.active);

        // Reset goblin army to test dusk
        mgr.goblin_army.active = false;

        // Dusk transition with roll matching Blood Moon (seed % 9 == 0)
        let dusk_msg = mgr.handle_day_transition(
            false,  // is_daytime
            true,   // was_daytime
            200,    // player_max_hp
            1,      // player_count
            true,   // shadow_orb_smashed
            0,      // moon_phase
            2000.0, // spawn_x
            18,     // seed (18 % 9 == 0)
        );
        assert_eq!(dusk_msg, Some(BLOOD_MOON_RISING_MSG));
        assert!(mgr.blood_moon.active);
    }

    #[test]
    fn test_slime_rain_natural_eligibility_and_cooldown() {
        let mut sr = SlimeRainEvent::new();

        // HP <= 140 is ineligible
        assert!(!sr.is_eligible(true, 100));
        assert!(!sr.is_eligible(true, 140));

        // Nighttime is ineligible
        assert!(!sr.is_eligible(false, 200));

        // Valid HP > 140 and daytime -> eligible!
        assert!(sr.is_eligible(true, 141));
        assert!(sr.is_eligible(true, 400));

        // Scheduling roll: pre-King Slime uses denominator 14
        let mut successes_pre_boss = 0;
        for roll in 0..140 {
            let mut test_sr = SlimeRainEvent::new();
            if test_sr.roll_day_trigger(roll, true, 200, false, false, 36000.0) {
                successes_pre_boss += 1;
                assert!(test_sr.active);
            }
        }
        assert_eq!(successes_pre_boss, 10); // 140 / 14 = 10

        // Scheduling roll: post-King Slime pre-HM uses denominator 21
        let mut successes_post_boss = 0;
        for roll in 0..210 {
            let mut test_sr = SlimeRainEvent::new();
            if test_sr.roll_day_trigger(roll, true, 200, true, false, 36000.0) {
                successes_post_boss += 1;
            }
        }
        assert_eq!(successes_post_boss, 10); // 210 / 21 = 10

        // Scheduling roll: Hardmode uses denominator 30
        let mut successes_hm = 0;
        for roll in 0..300 {
            let mut test_sr = SlimeRainEvent::new();
            if test_sr.roll_day_trigger(roll, true, 200, true, true, 36000.0) {
                successes_hm += 1;
            }
        }
        assert_eq!(successes_hm, 10); // 300 / 30 = 10

        // Defeating King Slime sets cooldown and downed flag
        sr.try_start(true, 40000.0);
        assert!(sr.active);
        assert!(sr.on_king_slime_defeated());
        assert!(!sr.active);
        assert!(sr.downed_slime_king);
        assert_eq!(sr.cooldown_ticks, SLIME_RAIN_DEFAULT_COOLDOWN_TICKS);

        // While on cooldown, ineligible even with high HP during daytime
        assert!(!sr.is_eligible(true, 400));
        assert!(!sr.roll_day_trigger(0, true, 400, true, false, 36000.0));

        // Ticking reduces cooldown
        sr.tick(100_000.0);
        assert_eq!(
            sr.cooldown_ticks,
            SLIME_RAIN_DEFAULT_COOLDOWN_TICKS - 100_000.0
        );

        // Reset cooldown restores eligibility
        sr.reset_cooldown();
        assert_eq!(sr.cooldown_ticks, 0.0);
        assert!(sr.is_eligible(true, 200));

        // Natural event timeout sets cooldown
        sr.try_start(true, 32400.0);
        assert!(sr.tick(32400.0));
        assert!(!sr.active);
        assert_eq!(sr.cooldown_ticks, SLIME_RAIN_DEFAULT_COOLDOWN_TICKS);
    }

    #[test]
    fn test_slime_rain_active_rain_spawn_ready() {
        let mut sr = SlimeRainEvent::new();
        let surface_layer = 100.0;

        // Inactive event never spawns
        assert!(!sr.active_rain_spawn_ready(true, 50.0, surface_layer, 0));
        assert!(!sr.is_rain_spawn_zone(50.0, surface_layer));

        // Start event
        sr.try_start(true, 40000.0);
        assert!(sr.active);

        // Below surface (underground/caverns: y >= surface_layer) does NOT spawn rain slimes
        assert!(!sr.active_rain_spawn_ready(true, 100.0, surface_layer, 0));
        assert!(!sr.active_rain_spawn_ready(true, 150.0, surface_layer, 0));
        assert!(!sr.is_rain_spawn_zone(100.0, surface_layer));

        // On surface (y < surface_layer): is valid spawn zone
        assert!(sr.is_rain_spawn_zone(50.0, surface_layer));

        // Daytime frequency gating (rate divisor 3)
        assert!(sr.active_rain_spawn_ready(true, 50.0, surface_layer, 0));
        assert!(sr.active_rain_spawn_ready(true, 50.0, surface_layer, 3));
        assert!(sr.active_rain_spawn_ready(true, 50.0, surface_layer, 6));
        assert!(!sr.active_rain_spawn_ready(true, 50.0, surface_layer, 1));
        assert!(!sr.active_rain_spawn_ready(true, 50.0, surface_layer, 2));

        // Nighttime frequency gating (rate divisor 5)
        assert!(sr.active_rain_spawn_ready(false, 50.0, surface_layer, 0));
        assert!(sr.active_rain_spawn_ready(false, 50.0, surface_layer, 5));
        assert!(!sr.active_rain_spawn_ready(false, 50.0, surface_layer, 3));
    }

    #[test]
    fn test_goblin_army_town_area_targeting() {
        let world_spawn_x = 2100.0;

        // No town clusters: defaults to world spawn
        assert_eq!(
            GoblinArmyEvent::choose_target_x(world_spawn_x, &[]),
            world_spawn_x
        );

        // Cluster with only 1 NPC (< MIN_TOWN_NPCS_FOR_TARGET = 2): ignored, falls back to spawn
        let single_npc_cluster = [(800.0, 1)];
        assert_eq!(
            GoblinArmyEvent::choose_target_x(world_spawn_x, &single_npc_cluster),
            world_spawn_x
        );

        // Valid town cluster with >= 2 NPCs: targets town center!
        let valid_town = [(850.0, 3)];
        assert_eq!(
            GoblinArmyEvent::choose_target_x(world_spawn_x, &valid_town),
            850.0
        );

        // Multiple town clusters: targets the larger town
        let multiple_towns = [(850.0, 2), (3200.0, 4)];
        assert_eq!(
            GoblinArmyEvent::choose_target_x(world_spawn_x, &multiple_towns),
            3200.0
        );

        // Multiple town clusters with equal size: targets cluster closest to world spawn
        let tied_towns = [(1000.0, 3), (2500.0, 3)]; // 2500 is 400 tiles away; 1000 is 1100 tiles away
        assert_eq!(
            GoblinArmyEvent::choose_target_x(world_spawn_x, &tied_towns),
            2500.0
        );

        // Goblin army march towards town target
        let mut ga = GoblinArmyEvent::new();
        let town_target_x = 1200.0;
        assert!(ga.roll_dawn_trigger_with_target(
            3,
            true,
            200,
            1,
            4200.0,
            true, // from west (starts at 0.0)
            town_target_x,
        ));
        assert_eq!(ga.invasion_x, 0.0);
        assert_eq!(ga.target_x, town_target_x);
        assert!(!ga.has_arrived_target());

        // March toward town
        ga.update_march(600.0);
        assert_eq!(ga.invasion_x, 600.0);
        assert!(!ga.has_arrived_target());

        ga.update_march(600.0);
        assert_eq!(ga.invasion_x, 1200.0);
        assert!(ga.has_arrived_target());

        // Invasion zone checks (160 tiles radius around town target)
        assert!(ga.is_in_invasion_zone(1200.0, town_target_x));
        assert!(ga.is_in_invasion_zone(1200.0 + 160.0, town_target_x));
        assert!(ga.is_in_invasion_zone(1200.0 - 160.0, town_target_x));
        assert!(!ga.is_in_invasion_zone(1200.0 + 161.0, town_target_x));
        assert!(!ga.is_in_invasion_zone(world_spawn_x, town_target_x)); // World spawn is outside town invasion zone

        // Forced trigger with target
        let mut ga2 = GoblinArmyEvent::new();
        assert!(ga2.force_trigger_with_target(200, 2, 4200.0, false, 900.0));
        assert_eq!(ga2.target_x, 900.0);
        assert_eq!(ga2.invasion_x, 4200.0); // from east
    }

    #[test]
    fn test_world_events_manager_with_towns_and_slime_rain() {
        let mut mgr = WorldEventsManager::new();

        // Scheduling Slime Rain via manager
        let rain_msg = mgr.try_schedule_slime_rain(0, true, 200, false, false, 36000.0);
        assert_eq!(rain_msg, Some(SLIME_RAIN_START_MSG));
        assert!(mgr.slime_rain.active);

        // Manager tick advances slime rain timer
        mgr.tick(1000.0, true);
        assert_eq!(mgr.slime_rain.time_left, 35000.0);

        // Day transition with town cluster targeting
        let town_clusters = [(750.0, 3)];
        let dawn_msg = mgr.handle_day_transition_with_towns(
            true,
            false,
            200,
            1,
            true,
            0,
            4200.0,
            2100.0,
            &town_clusters,
            6,
        );
        assert!(dawn_msg.is_some());
        assert!(mgr.goblin_army.active);
        assert_eq!(mgr.goblin_army.target_x, 750.0);
    }
}
