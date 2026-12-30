//! Authentic Terraria 1.4.5.0 Summoner Minions, Capacity Management, and Whip Tagging.
//!
//! Provides:
//! - [`MinionKind`] covering iconic Pre-Hardmode, Hardmode, and Endgame summons
//!   (`BabySlime`, `Finch`, `Hornet`, `Imp`, `TwinsOptic`, `StardustDragon`, `StardustCell`).
//! - [`WhipTag`] with authentic summon tag bonus damage and summon critical strike chance
//!   (Snapthorn `+6`, Durendal `+9`, Morning Star `+8` + `12%` crit, Kaleidoscope `+20` + `10%` crit).
//! - [`SummonManager`] enforcing `max_minions` capacity (replacing oldest minion over cap,
//!   or extending `StardustDragon` segments), whip target locking, autonomous idle orbiting,
//!   and combat damage resolution via `terraria_combat`.

use crate::npc::Npc;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use terraria_combat::prelude::{calculate_knockback_scaled, CombatSolver, GameDifficulty};
use terraria_core::prelude::{EntityId, ItemId, ProjectileId, WorldPos};

/// Maximum target acquisition distance (in pixels) around the player.
pub const MINION_AGGRO_RANGE_PX: f32 = 600.0;

/// Default whip summon-tag duration in ticks (4 seconds at 60 TPS).
pub const WHIP_TAG_DURATION_TICKS: u32 = 240;

// --- Authentic Summon Staff Item IDs ---
pub const ITEM_SLIME_STAFF: ItemId = ItemId(1309);
pub const ITEM_FINCH_STAFF: ItemId = ItemId(4281);
pub const ITEM_HORNET_STAFF: ItemId = ItemId(2364);
pub const ITEM_IMP_STAFF: ItemId = ItemId(2365);
pub const ITEM_OPTIC_STAFF: ItemId = ItemId(2535);
pub const ITEM_STARDUST_DRAGON_STAFF: ItemId = ItemId(3531);
pub const ITEM_STARDUST_CELL_STAFF: ItemId = ItemId(3474);

// --- Authentic Whip Item IDs ---
pub const ITEM_LEATHER_WHIP: ItemId = ItemId(4672);
pub const ITEM_SNAPTHORN: ItemId = ItemId(4913);
pub const ITEM_SPINAL_TAP: ItemId = ItemId(4912);
pub const ITEM_FIRECRACKER: ItemId = ItemId(4911);
pub const ITEM_COOL_WHIP: ItemId = ItemId(4677);
pub const ITEM_DURENDAL: ItemId = ItemId(4678);
pub const ITEM_DARK_HARVEST: ItemId = ItemId(4680);
pub const ITEM_MORNING_STAR: ItemId = ItemId(4679);
pub const ITEM_KALEIDOSCOPE: ItemId = ItemId(4914);
pub const ITEM_SLIME_WHIP: ItemId = ItemId(5688);

/// Archetype of a Terraria summoner minion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MinionKind {
    /// Slime Staff (`ItemId 1309`) — hopping melee slime minion.
    BabySlime,
    /// Finch Staff (`ItemId 4281`) — swooping early-game bird minion.
    Finch,
    /// Hornet Staff (`ItemId 2364`) — ranged jungle stinger minion.
    Hornet,
    /// Imp Staff (`ItemId 2365`) — ranged underworld fireball minion (inflicts On Fire!).
    Imp,
    /// Optic Staff (`ItemId 2535`) — Hardmode mini-Twins duo (Retinamini + Spazmamini).
    TwinsOptic,
    /// Stardust Dragon Staff (`ItemId 3531`) — Endgame multi-segment piercing dragon.
    StardustDragon,
    /// Stardust Cell Staff (`ItemId 3474`) — Endgame ranged celestial cell turret.
    StardustCell,
}

impl MinionKind {
    /// Resolves a `MinionKind` from its summoning staff [`ItemId`].
    #[inline]
    pub const fn from_item_id(item_id: ItemId) -> Option<Self> {
        match item_id.0 {
            1309 => Some(Self::BabySlime),
            4281 => Some(Self::Finch),
            2364 => Some(Self::Hornet),
            2365 => Some(Self::Imp),
            2535 => Some(Self::TwinsOptic),
            3531 => Some(Self::StardustDragon),
            3474 => Some(Self::StardustCell),
            _ => None,
        }
    }

    /// Authentic Terraria summoning staff [`ItemId`].
    #[inline]
    pub const fn item_id(self) -> ItemId {
        match self {
            Self::BabySlime => ITEM_SLIME_STAFF,
            Self::Finch => ITEM_FINCH_STAFF,
            Self::Hornet => ITEM_HORNET_STAFF,
            Self::Imp => ITEM_IMP_STAFF,
            Self::TwinsOptic => ITEM_OPTIC_STAFF,
            Self::StardustDragon => ITEM_STARDUST_DRAGON_STAFF,
            Self::StardustCell => ITEM_STARDUST_CELL_STAFF,
        }
    }

    /// Authentic Terraria minion [`ProjectileId`].
    #[inline]
    pub const fn projectile_id(self) -> ProjectileId {
        match self {
            Self::BabySlime => ProjectileId(266),
            Self::Finch => ProjectileId(831),
            Self::Hornet => ProjectileId(373),
            Self::Imp => ProjectileId(375),
            Self::TwinsOptic => ProjectileId(387),
            Self::StardustDragon => ProjectileId(626),
            Self::StardustCell => ProjectileId(613),
        }
    }

    /// Display name of the minion.
    #[inline]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BabySlime => "Baby Slime",
            Self::Finch => "Baby Finch",
            Self::Hornet => "Hornet",
            Self::Imp => "Flying Imp",
            Self::TwinsOptic => "Twins (Optic)",
            Self::StardustDragon => "Stardust Dragon",
            Self::StardustCell => "Stardust Cell",
        }
    }

    /// Authentic vanilla base summon damage.
    #[inline]
    pub const fn base_damage(self) -> i32 {
        match self {
            Self::BabySlime => 8,
            Self::Finch => 7,
            Self::Hornet => 12,
            Self::Imp => 17,
            Self::TwinsOptic => 21,
            Self::StardustDragon => 40,
            Self::StardustCell => 60,
        }
    }

    /// Authentic base knockback value.
    #[inline]
    pub const fn knockback(self) -> f32 {
        match self {
            Self::BabySlime => 2.0,
            Self::Finch => 1.0,
            Self::Hornet => 2.0,
            Self::Imp => 2.0,
            Self::TwinsOptic => 4.0,
            Self::StardustDragon => 2.0,
            Self::StardustCell => 2.0,
        }
    }

    /// Minion capacity slot cost per summon cast.
    #[inline]
    pub const fn slot_cost(self) -> f32 {
        1.0
    }

    /// Cooldown in ticks between attacks.
    #[inline]
    pub const fn attack_cooldown_ticks(self) -> u32 {
        match self {
            Self::BabySlime => 20,
            Self::Finch => 18,
            Self::Hornet => 35,
            Self::Imp => 40,
            Self::TwinsOptic => 24,
            Self::StardustDragon => 12,
            Self::StardustCell => 28,
        }
    }

    /// Effective strike/shot reach in pixels.
    #[inline]
    pub const fn attack_range(self) -> f32 {
        match self {
            Self::BabySlime => 30.0,
            Self::Finch => 28.0,
            Self::Hornet => 360.0,
            Self::Imp => 380.0,
            Self::TwinsOptic => 240.0,
            Self::StardustDragon => 42.0,
            Self::StardustCell => 420.0,
        }
    }

    /// Preferred travel speed in pixels per tick.
    #[inline]
    pub const fn move_speed(self) -> f32 {
        match self {
            Self::BabySlime => 7.0,
            Self::Finch => 8.5,
            Self::Hornet => 8.0,
            Self::Imp => 8.5,
            Self::TwinsOptic => 10.0,
            Self::StardustDragon => 13.5,
            Self::StardustCell => 11.0,
        }
    }

    /// Whether the minion fires ranged attacks rather than charging directly into contact.
    #[inline]
    pub const fn is_ranged(self) -> bool {
        matches!(self, Self::Hornet | Self::Imp | Self::StardustCell)
    }

    /// Whether attacks inflict On Fire! (`Imp` fireballs).
    #[inline]
    pub const fn inflicts_on_fire(self) -> bool {
        matches!(self, Self::Imp)
    }
}

/// Active summon tag debuff applied to an NPC by a Terraria Whip.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WhipTag {
    pub bonus_damage: i32,
    pub crit_chance: f32,
    pub remaining_ticks: u32,
}

impl WhipTag {
    /// Returns the authentic Terraria summon tag parameters for a whip [`ItemId`].
    ///
    /// Highlighted parity values:
    /// - Snapthorn (`4913`): `+6` tag damage
    /// - Durendal (`4678`): `+9` tag damage
    /// - Morning Star (`4679`): `+8` tag damage + `12%` summon crit chance
    /// - Kaleidoscope (`4914`): `+20` tag damage + `10%` summon crit chance
    #[inline]
    pub const fn from_whip_item(whip_item_id: ItemId) -> Option<Self> {
        let (bonus_damage, crit_chance) = match whip_item_id.0 {
            4672 => (4, 0.0),   // Leather Whip
            5688 => (4, 0.0),   // Slime Whip (1.4.5.0)
            4913 => (6, 0.0),   // Snapthorn
            4912 => (7, 0.0),   // Spinal Tap
            4911 => (5, 0.0),   // Firecracker
            4677 => (6, 0.0),   // Cool Whip
            4678 => (9, 0.0),   // Durendal
            4680 => (10, 0.0),  // Dark Harvest
            4679 => (8, 0.12),  // Morning Star (+8 tag, 12% crit)
            4914 => (20, 0.10), // Kaleidoscope (+20 tag, 10% crit)
            _ => return None,
        };
        Some(Self {
            bonus_damage,
            crit_chance,
            remaining_ticks: WHIP_TAG_DURATION_TICKS,
        })
    }
}

/// An active autonomous summoner minion entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Minion {
    pub id: EntityId,
    pub kind: MinionKind,
    pub pos: WorldPos,
    pub vel: Vec2,
    pub base_damage: i32,
    pub attack_cooldown: u32,
    pub target_npc: Option<EntityId>,
    pub slot_cost: f32,
    /// Number of segments (`1` for standard minions; grows with each cast for `StardustDragon`).
    #[serde(default = "default_segments")]
    pub segments: u32,
}

fn default_segments() -> u32 {
    1
}

impl Minion {
    /// Creates a new minion instance with authentic defaults for `kind`.
    pub fn new(id: EntityId, kind: MinionKind, pos: WorldPos) -> Self {
        Self {
            id,
            kind,
            pos,
            vel: Vec2::ZERO,
            base_damage: kind.base_damage(),
            attack_cooldown: 0,
            target_npc: None,
            slot_cost: kind.slot_cost(),
            segments: 1,
        }
    }

    /// Computes effective pre-multiplier damage (scales with `segments` for `StardustDragon`).
    #[inline]
    pub fn effective_base_damage(&self) -> f32 {
        if self.kind == MinionKind::StardustDragon && self.segments > 1 {
            // Vanilla Terraria Stardust Dragon gains +46% base damage per extra segment.
            self.base_damage as f32 * (1.0 + 0.46 * (self.segments - 1) as f32)
        } else {
            self.base_damage as f32
        }
    }
}

/// Event emitted whenever a minion lands a combat hit on a hostile NPC.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MinionHitEvent {
    pub minion_id: EntityId,
    pub minion_kind: MinionKind,
    pub target_npc: EntityId,
    pub damage_dealt: i32,
    pub is_crit: bool,
    pub killed: bool,
    pub whip_tag_bonus: i32,
    pub hit_pos: WorldPos,
}

/// Manages a player's active minions, capacity cap, and whip target/tag state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummonManager {
    pub minions: Vec<Minion>,
    pub max_minions: u32,
    pub focused_target: Option<EntityId>,
    pub whip_tags: HashMap<EntityId, WhipTag>,
    next_minion_id: u32,
    tick_counter: u64,
}

impl Default for SummonManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SummonManager {
    /// Creates a new `SummonManager` with vanilla base capacity (`1` minion slot).
    pub fn new() -> Self {
        Self::with_capacity(1)
    }

    /// Creates a `SummonManager` with an explicit initial `max_minions` capacity.
    pub fn with_capacity(max_minions: u32) -> Self {
        Self {
            minions: Vec::new(),
            max_minions,
            focused_target: None,
            whip_tags: HashMap::new(),
            next_minion_id: 1,
            tick_counter: 0,
        }
    }

    /// Computes total minion capacity from vanilla sources:
    /// base `1` + armor bonuses + accessory bonuses + Summoning Potion (`+1`) + Bewitching Table (`+1`).
    #[inline]
    pub const fn compute_max_minions(
        armor_bonus: u32,
        accessory_bonus: u32,
        has_summoning_potion: bool,
        has_bewitching_table: bool,
    ) -> u32 {
        1 + armor_bonus
            + accessory_bonus
            + if has_summoning_potion { 1 } else { 0 }
            + if has_bewitching_table { 1 } else { 0 }
    }

    /// Returns total minion slots currently occupied.
    #[inline]
    pub fn used_slots(&self) -> f32 {
        self.minions.iter().map(|m| m.slot_cost).sum()
    }

    /// Updates `max_minions` and evicts oldest minions (or shrinks `StardustDragon` segments)
    /// if currently over the new capacity.
    pub fn set_max_minions(&mut self, max_minions: u32) {
        self.max_minions = max_minions;
        self.evict_excess_for(0.0, false);
    }

    /// Summons a minion of `kind` at `spawn_pos`, enforcing `max_minions`.
    ///
    /// - When summoning over capacity, oldest minions are evicted until space is available.
    /// - Summoning `MinionKind::StardustDragon` when one is already active appends a segment
    ///   (increasing its `segments` and `slot_cost` by 1) instead of creating a separate dragon.
    pub fn summon(&mut self, kind: MinionKind, spawn_pos: WorldPos) -> Option<EntityId> {
        if self.max_minions == 0 {
            return None;
        }
        let needed = kind.slot_cost();
        if needed > self.max_minions as f32 + 1e-4 {
            return None;
        }

        if kind == MinionKind::StardustDragon
            && self
                .minions
                .iter()
                .any(|m| m.kind == MinionKind::StardustDragon)
        {
            // Make room for +1 segment by evicting oldest non-dragon minions first.
            self.evict_excess_for(needed, true);
            let can_grow = self.used_slots() + needed <= self.max_minions as f32 + 1e-4;
            if let Some(dragon) = self
                .minions
                .iter_mut()
                .find(|m| m.kind == MinionKind::StardustDragon)
            {
                if can_grow {
                    dragon.segments += 1;
                    dragon.slot_cost += needed;
                }
                return Some(dragon.id);
            }
        }

        self.evict_excess_for(needed, false);

        let id = EntityId(self.next_minion_id);
        self.next_minion_id = self.next_minion_id.wrapping_add(1).max(1);
        let mut minion = Minion::new(id, kind, spawn_pos);
        minion.target_npc = self.focused_target;
        self.minions.push(minion);
        Some(id)
    }

    /// Convenience helper to summon directly from a staff [`ItemId`].
    pub fn summon_from_item(&mut self, item_id: ItemId, spawn_pos: WorldPos) -> Option<EntityId> {
        let kind = MinionKind::from_item_id(item_id)?;
        self.summon(kind, spawn_pos)
    }

    /// Dismisses all active minions.
    pub fn dismiss_all(&mut self) {
        self.minions.clear();
    }

    /// Dismisses all active minions of a specific `kind`.
    pub fn dismiss_kind(&mut self, kind: MinionKind) {
        self.minions.retain(|m| m.kind != kind);
    }

    /// Applies a Terraria whip strike to `npc_id`, registering the whip's summon tag bonus
    /// and locking all active minions onto `focused_target = Some(npc_id)`.
    pub fn apply_whip_strike(&mut self, npc_id: EntityId, whip_item_id: ItemId) -> Option<WhipTag> {
        let tag = WhipTag::from_whip_item(whip_item_id)?;
        self.whip_tags.insert(npc_id, tag);
        self.focused_target = Some(npc_id);
        for minion in &mut self.minions {
            minion.target_npc = Some(npc_id);
        }
        Some(tag)
    }

    /// Returns the active [`WhipTag`] currently applied to `npc_id`, if any.
    #[inline]
    pub fn active_whip_tag(&self, npc_id: EntityId) -> Option<&WhipTag> {
        self.whip_tags.get(&npc_id)
    }

    /// Advances all active minions by one tick:
    /// - Decays whip tags.
    /// - Orbits autonomously around `player_pos` when no hostile NPC is within 600px.
    /// - Locks onto `focused_target` (if alive, hostile, and within 600px) or the nearest
    ///   hostile NPC within 600px.
    /// - Moves toward targets, enforces per-minion attack cooldowns, resolves damage using
    ///   `(effective_base_damage * summon_damage_mult + whip_tag.bonus_damage)` through
    ///   `terraria_combat`, and emits [`MinionHitEvent`]s.
    pub fn step_minions(
        &mut self,
        player_pos: WorldPos,
        npcs: &mut [Npc],
        summon_damage_mult: f32,
        difficulty: u8,
    ) -> Vec<MinionHitEvent> {
        self.tick_counter = self.tick_counter.wrapping_add(1);

        // 1. Decay active whip tags.
        self.whip_tags.retain(|_, tag| {
            if tag.remaining_ticks > 1 {
                tag.remaining_ticks -= 1;
                true
            } else {
                false
            }
        });

        let player_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let max_range_sq = MINION_AGGRO_RANGE_PX * MINION_AGGRO_RANGE_PX;
        let game_difficulty = GameDifficulty::from_world_mode(difficulty);

        // 2. Validate focused target (clear if dead, friendly, or missing).
        if let Some(focused_id) = self.focused_target {
            let still_valid = npcs
                .iter()
                .any(|n| n.id == focused_id && is_valid_hostile_target(n));
            if !still_valid {
                self.focused_target = None;
            }
        }

        let mut events = Vec::new();
        let minion_count = self.minions.len().max(1);

        for idx in 0..self.minions.len() {
            self.minions[idx].attack_cooldown = self.minions[idx].attack_cooldown.saturating_sub(1);

            let target_idx = self.select_target_index(player_center, max_range_sq, npcs);

            let Some(npc_idx) = target_idx else {
                // Autonomous idle orbit around player when no enemy is within 600px.
                let minion = &mut self.minions[idx];
                minion.target_npc = None;
                let angle = self.tick_counter as f32 * 0.06
                    + (idx as f32 * std::f32::consts::TAU / minion_count as f32);
                let orbit_target =
                    player_center + Vec2::new(angle.cos() * 48.0, -44.0 + angle.sin() * 18.0);
                let delta = orbit_target - minion.pos.0;
                if delta.length() > 1200.0 {
                    minion.pos = WorldPos(orbit_target);
                    minion.vel = Vec2::ZERO;
                } else {
                    let desired_vel = delta.clamp_length_max(minion.kind.move_speed());
                    minion.vel = minion.vel.lerp(desired_vel, 0.18);
                    minion.pos.0 += minion.vel;
                }
                continue;
            };

            let target_id = npcs[npc_idx].id;
            let target_center = npcs[npc_idx].body.center();
            let minion = &mut self.minions[idx];
            minion.target_npc = Some(target_id);

            let to_target = target_center - minion.pos.0;
            let dist = to_target.length();
            let speed = minion.kind.move_speed();

            if minion.kind.is_ranged() {
                // Ranged minions hover at a comfortable standoff distance (~140px).
                let desired_pos = if dist > 1.0 {
                    target_center - to_target.normalize() * 140.0 + Vec2::new(0.0, -32.0)
                } else {
                    target_center + Vec2::new(0.0, -100.0)
                };
                let to_hover = desired_pos - minion.pos.0;
                let desired_vel = to_hover.clamp_length_max(speed);
                minion.vel = minion.vel.lerp(desired_vel, 0.22);
            } else {
                // Melee/swoop minions accelerate directly through target.
                let desired_vel = to_target.normalize_or_zero() * speed;
                minion.vel = minion.vel.lerp(desired_vel, 0.28);
            }
            minion.pos.0 += minion.vel;

            let post_dist = (target_center - minion.pos.0).length();
            if post_dist <= minion.kind.attack_range() && minion.attack_cooldown == 0 {
                minion.attack_cooldown = minion.kind.attack_cooldown_ticks();

                let scaled_base =
                    (minion.effective_base_damage() * summon_damage_mult.max(0.0)).round() as i32;
                let tag = self.whip_tags.get(&target_id).copied();
                let whip_tag_bonus = tag.map_or(0, |t| t.bonus_damage);
                let crit_chance = tag.map_or(0.0, |t| t.crit_chance);

                let raw_damage = (scaled_base + whip_tag_bonus).max(1);
                let is_crit = if crit_chance > 0.0 {
                    deterministic_unit_roll(self.tick_counter, minion.id.0, target_id.0)
                        < crit_chance
                } else {
                    false
                };

                let npc = &mut npcs[npc_idx];
                let final_damage =
                    CombatSolver::calculate_npc_damage(raw_damage, npc.defense, 0, is_crit);
                let kb_mag = calculate_knockback_scaled(
                    minion.kind.knockback(),
                    npc.knockback_resist,
                    game_difficulty,
                );
                let kb_dir = if to_target.x >= 0.0 { 1.0 } else { -1.0 };
                let kb_vec = if kb_mag > 0.0 {
                    Vec2::new(kb_dir * kb_mag, -1.5_f32.min(-kb_mag * 0.35))
                } else {
                    Vec2::ZERO
                };

                let killed = npc.take_damage(final_damage, kb_vec);
                if minion.kind.inflicts_on_fire() && !killed {
                    npc.apply_on_fire(180);
                }
                if killed && self.focused_target == Some(target_id) {
                    self.focused_target = None;
                }

                events.push(MinionHitEvent {
                    minion_id: minion.id,
                    minion_kind: minion.kind,
                    target_npc: target_id,
                    damage_dealt: final_damage,
                    is_crit,
                    killed,
                    whip_tag_bonus,
                    hit_pos: WorldPos(target_center),
                });
            }
        }

        events
    }

    fn select_target_index(
        &self,
        player_center: Vec2,
        max_range_sq: f32,
        npcs: &[Npc],
    ) -> Option<usize> {
        // Priority 1: Whip-focused target within 600px.
        if let Some(focused_id) = self.focused_target {
            if let Some(idx) = npcs.iter().position(|n| {
                n.id == focused_id
                    && is_valid_hostile_target(n)
                    && n.body.center().distance_squared(player_center) <= max_range_sq
            }) {
                return Some(idx);
            }
        }

        // Priority 2: Nearest hostile NPC within 600px.
        let mut best: Option<(usize, f32)> = None;
        for (i, npc) in npcs.iter().enumerate() {
            if !is_valid_hostile_target(npc) {
                continue;
            }
            let dist_sq = npc.body.center().distance_squared(player_center);
            if dist_sq <= max_range_sq && best.is_none_or(|(_, best_sq)| dist_sq < best_sq) {
                best = Some((i, dist_sq));
            }
        }
        best.map(|(idx, _)| idx)
    }

    fn evict_excess_for(&mut self, incoming_slots: f32, preserve_dragon: bool) {
        let cap = self.max_minions as f32 + 1e-4;
        while self.used_slots() + incoming_slots > cap {
            let victim_idx = if preserve_dragon {
                self.minions
                    .iter()
                    .position(|m| m.kind != MinionKind::StardustDragon)
            } else if !self.minions.is_empty() {
                Some(0)
            } else {
                None
            };
            let Some(idx) = victim_idx else {
                break;
            };
            if self.minions[idx].kind == MinionKind::StardustDragon
                && self.minions[idx].segments > 1
            {
                self.minions[idx].segments -= 1;
                self.minions[idx].slot_cost = (self.minions[idx].slot_cost - 1.0).max(1.0);
            } else {
                self.minions.remove(idx);
            }
        }
    }
}

#[inline]
fn is_valid_hostile_target(npc: &Npc) -> bool {
    npc.active && npc.hp > 0 && !npc.friendly && !npc.town_npc && !npc.dont_take_damage
}

#[inline]
fn deterministic_unit_roll(tick: u64, minion_id: u32, npc_id: u32) -> f32 {
    let mut z = tick
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((minion_id as u64) << 32)
        ^ (npc_id as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f32) / ((1u32 << 24) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minion_kinds_match_canonical_terraria_staff_ids() {
        let expected = [
            (MinionKind::BabySlime, ItemId(1309)),
            (MinionKind::Finch, ItemId(4281)),
            (MinionKind::Hornet, ItemId(2364)),
            (MinionKind::Imp, ItemId(2365)),
            (MinionKind::TwinsOptic, ItemId(2535)),
            (MinionKind::StardustDragon, ItemId(3531)),
            (MinionKind::StardustCell, ItemId(3474)),
        ];
        for (kind, item_id) in expected {
            assert_eq!(kind.item_id(), item_id);
            assert_eq!(MinionKind::from_item_id(item_id), Some(kind));
            assert!(kind.base_damage() > 0);
            assert!(kind.slot_cost() > 0.0);
        }
        assert_eq!(MinionKind::from_item_id(ItemId::DIRT_BLOCK), None);
    }

    #[test]
    fn whip_tags_match_exact_bonus_damage_and_crit_rates() {
        let snap = WhipTag::from_whip_item(ITEM_SNAPTHORN).unwrap();
        assert_eq!(snap.bonus_damage, 6);
        assert_eq!(snap.crit_chance, 0.0);

        let dur = WhipTag::from_whip_item(ITEM_DURENDAL).unwrap();
        assert_eq!(dur.bonus_damage, 9);
        assert_eq!(dur.crit_chance, 0.0);

        let ms = WhipTag::from_whip_item(ITEM_MORNING_STAR).unwrap();
        assert_eq!(ms.bonus_damage, 8);
        assert!((ms.crit_chance - 0.12).abs() < 1e-6);

        let kaleido = WhipTag::from_whip_item(ITEM_KALEIDOSCOPE).unwrap();
        assert_eq!(kaleido.bonus_damage, 20);
        assert!((kaleido.crit_chance - 0.10).abs() < 1e-6);
    }

    #[test]
    fn summon_manager_enforces_capacity_evicts_oldest_and_grows_stardust_dragon() {
        assert_eq!(SummonManager::compute_max_minions(0, 0, false, false), 1);
        assert_eq!(SummonManager::compute_max_minions(2, 1, true, true), 6);

        let mut mgr = SummonManager::with_capacity(2);
        let origin = WorldPos::new(100.0, 100.0);

        let id1 = mgr.summon(MinionKind::Finch, origin).unwrap();
        let id2 = mgr.summon(MinionKind::Hornet, origin).unwrap();
        assert_eq!(mgr.minions.len(), 2);
        assert!((mgr.used_slots() - 2.0).abs() < 1e-4);

        // Summoning a 3rd minion over cap=2 evicts the oldest (Finch)
        let id3 = mgr.summon(MinionKind::Imp, origin).unwrap();
        assert_eq!(mgr.minions.len(), 2);
        assert!(!mgr.minions.iter().any(|m| m.id == id1));
        assert!(mgr.minions.iter().any(|m| m.id == id2));
        assert!(mgr.minions.iter().any(|m| m.id == id3));

        // Stardust Dragon grows segments instead of creating duplicate entries
        mgr.set_max_minions(3);
        let dragon_id = mgr.summon(MinionKind::StardustDragon, origin).unwrap();
        let dragon_id2 = mgr.summon(MinionKind::StardustDragon, origin).unwrap();
        let dragon_id3 = mgr.summon(MinionKind::StardustDragon, origin).unwrap();
        assert_eq!(dragon_id, dragon_id2);
        assert_eq!(dragon_id, dragon_id3);
        let dragon = mgr.minions.iter().find(|m| m.id == dragon_id).unwrap();
        assert_eq!(dragon.segments, 3);
        assert!((dragon.slot_cost - 3.0).abs() < 1e-4);
        assert!(dragon.effective_base_damage() > dragon.base_damage as f32);
        assert!((mgr.used_slots() - 3.0).abs() < 1e-4);
    }

    #[test]
    fn minions_orbit_when_no_hostile_in_600px_and_lock_onto_whipped_target() {
        let mut mgr = SummonManager::with_capacity(2);
        let player = WorldPos::new(500.0, 500.0);
        mgr.summon(MinionKind::Hornet, player);
        mgr.summon(MinionKind::Imp, player);

        // Far enemy (> 600px away) and friendly Guide nearby
        let far_zombie = Npc::new_zombie(EntityId(10), WorldPos::new(1500.0, 500.0));
        let guide = Npc::new_guide(EntityId(11), WorldPos::new(540.0, 500.0));
        let mut npcs = vec![far_zombie, guide];

        for _ in 0..30 {
            let hits = mgr.step_minions(player, &mut npcs, 1.0, 0);
            assert!(hits.is_empty());
        }
        assert!(mgr.minions.iter().all(|m| m.target_npc.is_none()));
        assert!(mgr
            .minions
            .iter()
            .all(|m| m.pos.0.distance(player.0) < 120.0));

        // Add two enemies inside 600px: near slime (100px) and farther zombie (350px)
        let mut near_slime = Npc::new_green_slime(EntityId(20), WorldPos::new(600.0, 500.0));
        near_slime.hp = 500;
        near_slime.max_hp = 500;
        let mut tagged_zombie = Npc::new_zombie(EntityId(21), WorldPos::new(850.0, 500.0));
        tagged_zombie.hp = 500;
        tagged_zombie.max_hp = 500;
        let mut combat_npcs = vec![near_slime, tagged_zombie];

        // Strike the farther zombie with Kaleidoscope (+20 tag, 10% crit)
        let tag = mgr
            .apply_whip_strike(EntityId(21), ITEM_KALEIDOSCOPE)
            .unwrap();
        assert_eq!(tag.bonus_damage, 20);
        assert_eq!(mgr.focused_target, Some(EntityId(21)));

        let mut total_hits = Vec::new();
        for _ in 0..60 {
            total_hits.extend(mgr.step_minions(player, &mut combat_npcs, 1.5, 1));
        }

        // All minion hits must focus the whipped zombie (EntityId 21), NOT the closer slime!
        assert!(!total_hits.is_empty());
        assert!(total_hits.iter().all(|h| h.target_npc == EntityId(21)));
        assert!(total_hits.iter().all(|h| h.whip_tag_bonus == 20));
        assert_eq!(combat_npcs[0].hp, 500, "Untagged closer slime untouched");
        assert!(combat_npcs[1].hp < 500, "Tagged zombie took summon damage");
        // Imp inflicts On Fire!
        assert!(combat_npcs[1].on_fire_ticks > 0);
    }

    #[test]
    fn morning_star_tag_enables_minion_critical_strikes() {
        let mut mgr = SummonManager::with_capacity(1);
        let player = WorldPos::new(200.0, 200.0);
        mgr.summon(MinionKind::StardustDragon, WorldPos::new(250.0, 200.0));

        let mut target = Npc::new_zombie(EntityId(99), WorldPos::new(250.0, 200.0));
        target.hp = 50_000;
        target.max_hp = 50_000;
        target.defense = 10;
        let mut npcs = vec![target];

        // Without whip tag, minions never crit
        for _ in 0..200 {
            for hit in mgr.step_minions(player, &mut npcs, 1.0, 0) {
                assert!(!hit.is_crit, "Minions cannot crit without a crit whip tag");
                // Base 40 * 1.0 vs 10 defense -> 40 - 5 = 35
                assert_eq!(hit.damage_dealt, 35);
            }
        }

        // With Morning Star (+8 tag damage, 12% crit chance), crits occur and deal 2x post-defense
        let mut saw_crit = false;
        let mut saw_normal = false;
        for step in 0..600 {
            if step % 180 == 0 {
                mgr.apply_whip_strike(EntityId(99), ITEM_MORNING_STAR);
            }
            for hit in mgr.step_minions(player, &mut npcs, 1.0, 0) {
                // (40 + 8) - 5 = 43 normal, 86 crit
                if hit.is_crit {
                    assert_eq!(hit.damage_dealt, 86);
                    saw_crit = true;
                } else {
                    assert_eq!(hit.damage_dealt, 43);
                    saw_normal = true;
                }
            }
        }
        assert!(saw_crit, "Morning Star 12% tag crit should trigger");
        assert!(saw_normal);
    }
}
