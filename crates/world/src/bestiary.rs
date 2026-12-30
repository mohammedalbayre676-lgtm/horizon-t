//! Terraria 1.4.5.0 Bestiary progression & Enemy Banner combat bonus tracker.
//!
//! Tracks enemy kill counts, sightings, and Town NPC chats, awards an Enemy Banner
//! on every 50th kill (`kills > 0 && kills % 50 == 0`), computes authentic Classic vs
//! Expert/Master Banner combat multipliers, and reports overall Bestiary completion %.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use terraria_core::prelude::NpcId;

/// Default Terraria 1.4.5.0 Bestiary total catalog entries.
pub const DEFAULT_BESTIARY_CATALOG_SIZE: usize = 540;

/// Kills required per Enemy Banner award in vanilla Terraria.
pub const KILLS_PER_BANNER: u32 = 50;

/// Per-NPC discovery and kill record inside the Bestiary.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BestiaryEntry {
    pub kills: u32,
    pub sighted: bool,
    pub chatted: bool,
}

impl BestiaryEntry {
    /// Returns true if the player has unlocked this entry through sighting, chatting, or killing.
    #[inline]
    pub const fn is_unlocked(&self) -> bool {
        self.kills > 0 || self.sighted || self.chatted
    }

    /// Terraria 1.4 Bestiary unlock star tier (`0..=4`):
    /// - `0`: Locked
    /// - `1`: Name & portrait (`>= 1` kill, sighted, or chatted)
    /// - `2`: Basic stats (`>= 10` kills or chatted)
    /// - `3`: Drops list (`>= 25` kills)
    /// - `4`: Full drop rates (`>= 50` kills)
    #[inline]
    pub const fn unlock_tier(&self) -> u8 {
        if self.kills >= 50 {
            4
        } else if self.kills >= 25 {
            3
        } else if self.kills >= 10 || self.chatted {
            2
        } else if self.is_unlocked() {
            1
        } else {
            0
        }
    }
}

/// Result returned when recording an enemy kill in [`BestiaryTracker::record_kill`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillRecordResult {
    pub total_kills: u32,
    pub banner_awarded: bool,
    pub banners_earned_total: u32,
}

/// Combat multipliers granted by an active nearby Enemy Banner matching an attacker/target NPC.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BannerCombatMultipliers {
    /// Multiplier applied to player damage dealt to the matching enemy (`1.5` Classic / `2.0` Expert+).
    pub damage_dealt: f32,
    /// Multiplier applied to damage taken from the matching enemy (`0.75` Classic / `0.5` Expert+).
    pub damage_taken: f32,
}

impl BannerCombatMultipliers {
    pub const NEUTRAL: Self = Self {
        damage_dealt: 1.0,
        damage_taken: 1.0,
    };
}

/// Returns the authentic Terraria 1.4.5.0 Enemy Banner combat multipliers for `npc_id`
/// given the currently active nearby banner buffs (`active_banners`) and world difficulty:
/// - **Classic**: `1.5x` damage dealt, `0.75x` damage taken.
/// - **Expert / Master**: `2.0x` damage dealt, `0.5x` damage taken.
/// - **No matching banner**: `1.0x` dealt, `1.0x` taken.
#[inline]
pub fn banner_damage_multiplier(
    npc_id: NpcId,
    active_banners: &[NpcId],
    expert_or_master: bool,
) -> BannerCombatMultipliers {
    if !active_banners.contains(&npc_id) {
        return BannerCombatMultipliers::NEUTRAL;
    }
    if expert_or_master {
        BannerCombatMultipliers {
            damage_dealt: 2.0,
            damage_taken: 0.5,
        }
    } else {
        BannerCombatMultipliers {
            damage_dealt: 1.5,
            damage_taken: 0.75,
        }
    }
}

/// World-level Bestiary discovery, kill counter, and banner milestone tracker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BestiaryTracker {
    pub entries: HashMap<NpcId, BestiaryEntry>,
    pub total_catalog_entries: usize,
}

impl Default for BestiaryTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl BestiaryTracker {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            total_catalog_entries: DEFAULT_BESTIARY_CATALOG_SIZE,
        }
    }

    pub fn with_total_entries(total_catalog_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            total_catalog_entries: total_catalog_entries.max(1),
        }
    }

    /// Records a kill for `npc_id`, automatically marking it sighted and flagging
    /// `banner_awarded = true` on every 50th kill (`50, 100, 150, ...`).
    pub fn record_kill(&mut self, npc_id: NpcId) -> KillRecordResult {
        let entry = self.entries.entry(npc_id).or_default();
        entry.kills = entry.kills.saturating_add(1);
        entry.sighted = true;
        let total_kills = entry.kills;
        let banner_awarded = total_kills > 0 && total_kills.is_multiple_of(KILLS_PER_BANNER);
        KillRecordResult {
            total_kills,
            banner_awarded,
            banners_earned_total: total_kills / KILLS_PER_BANNER,
        }
    }

    /// Marks `npc_id` as sighted (e.g. critters or enemies observed within range).
    pub fn record_sight(&mut self, npc_id: NpcId) {
        let entry = self.entries.entry(npc_id).or_default();
        entry.sighted = true;
    }

    /// Marks a Town NPC as spoken to (unlocks Bestiary portrait & happiness info).
    pub fn record_chat(&mut self, npc_id: NpcId) {
        let entry = self.entries.entry(npc_id).or_default();
        entry.chatted = true;
        entry.sighted = true;
    }

    #[inline]
    pub fn entry(&self, npc_id: NpcId) -> Option<&BestiaryEntry> {
        self.entries.get(&npc_id)
    }

    #[inline]
    pub fn kill_count(&self, npc_id: NpcId) -> u32 {
        self.entries.get(&npc_id).map_or(0, |e| e.kills)
    }

    /// Total number of distinct unlocked Bestiary entries.
    pub fn unlocked_count(&self) -> usize {
        self.entries.values().filter(|e| e.is_unlocked()).count()
    }

    /// Bestiary completion percentage in `[0.0, 100.0]`.
    pub fn completion_percentage(&self) -> f32 {
        let denom = self.total_catalog_entries.max(1) as f32;
        ((self.unlocked_count() as f32 / denom) * 100.0).min(100.0)
    }

    /// Convenience alias for [`banner_damage_multiplier`].
    #[inline]
    pub fn banner_damage_multiplier(
        npc_id: NpcId,
        active_banners: &[NpcId],
        expert_or_master: bool,
    ) -> BannerCombatMultipliers {
        banner_damage_multiplier(npc_id, active_banners, expert_or_master)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bestiary_kill_milestones_award_banners_every_50_kills() {
        let mut tracker = BestiaryTracker::with_total_entries(100);
        assert_eq!(tracker.completion_percentage(), 0.0);

        for k in 1..=100u32 {
            let res = tracker.record_kill(NpcId::ZOMBIE);
            assert_eq!(res.total_kills, k);
            assert_eq!(res.banner_awarded, k == 50 || k == 100);
            assert_eq!(res.banners_earned_total, k / 50);
        }

        let entry = tracker.entry(NpcId::ZOMBIE).unwrap();
        assert_eq!(entry.kills, 100);
        assert!(entry.sighted);
        assert_eq!(entry.unlock_tier(), 4);
        assert_eq!(tracker.unlocked_count(), 1);
        assert!((tracker.completion_percentage() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn bestiary_sight_chat_and_completion_percentage() {
        let mut tracker = BestiaryTracker::with_total_entries(10);
        tracker.record_sight(NpcId::GREEN_SLIME);
        tracker.record_chat(NpcId::GUIDE);
        tracker.record_kill(NpcId::DEMON_EYE);

        assert_eq!(tracker.entry(NpcId::GREEN_SLIME).unwrap().unlock_tier(), 1);
        assert_eq!(tracker.entry(NpcId::GUIDE).unwrap().unlock_tier(), 2);
        assert!(tracker.entry(NpcId::GUIDE).unwrap().chatted);
        assert_eq!(tracker.unlocked_count(), 3);
        assert!((tracker.completion_percentage() - 30.0).abs() < 1e-5);
    }

    #[test]
    fn banner_combat_multipliers_match_classic_and_expert_master() {
        let active = [NpcId::ZOMBIE, NpcId::DEMON_EYE];

        // Classic mode with active Zombie Banner: 1.5x dealt, 0.75x taken
        let classic = BestiaryTracker::banner_damage_multiplier(NpcId::ZOMBIE, &active, false);
        assert_eq!(classic.damage_dealt, 1.5);
        assert_eq!(classic.damage_taken, 0.75);

        // Expert/Master mode with active Zombie Banner: 2.0x dealt, 0.5x taken
        let expert = BestiaryTracker::banner_damage_multiplier(NpcId::ZOMBIE, &active, true);
        assert_eq!(expert.damage_dealt, 2.0);
        assert_eq!(expert.damage_taken, 0.5);

        // Unmatched enemy gets neutral 1.0x / 1.0x
        let neutral = BestiaryTracker::banner_damage_multiplier(NpcId::SKELETON, &active, true);
        assert_eq!(neutral, BannerCombatMultipliers::NEUTRAL);
    }
}
