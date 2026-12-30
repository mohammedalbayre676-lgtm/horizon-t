//! Authentic Terraria floating combat text numbers, pickup labels, and bottom-left chat/event feed.

use glam::Vec2;
use terraria_core::coords::WorldPos;

/// Maximum simultaneous floating combat text entries (matches vanilla Terraria's 100-entry pool).
pub const MAX_COMBAT_TEXT_ENTRIES: usize = 100;

/// Stacking window and lifetime in 60 Hz ticks (1.5 seconds) for floating item pickup labels.
pub const PICKUP_STACK_WINDOW_TICKS: u16 = 90;

/// Default maximum visible lines stored in the bottom-left chat/announcement feed.
pub const DEFAULT_CHAT_FEED_CAPACITY: usize = 10;

/// Default lifetime of a chat/world announcement line in 60 Hz ticks (10 seconds).
pub const DEFAULT_CHAT_LINE_LIFETIME_TICKS: u16 = 600;

/// Fade-out tail duration for chat/world announcement lines in 60 Hz ticks (1 second).
pub const CHAT_FADE_TAIL_TICKS: u16 = 60;

// Iconic Terraria combat text RGBA colors.
pub const COLOR_NORMAL_DAMAGE: [u8; 4] = [255, 120, 70, 255];
pub const COLOR_CRITICAL_DAMAGE: [u8; 4] = [255, 40, 40, 255];
pub const COLOR_PLAYER_HURT: [u8; 4] = [255, 60, 60, 255];
pub const COLOR_HEAL_LIFE: [u8; 4] = [100, 255, 100, 255];
pub const COLOR_HEAL_MANA: [u8; 4] = [100, 100, 255, 255];
pub const COLOR_STATUS_INFO: [u8; 4] = [255, 240, 100, 255];
pub const COLOR_PICKUP: [u8; 4] = [255, 255, 255, 255];

// Iconic Terraria chat/world-event announcement RGB colors.
pub const CHAT_COLOR_BOSS: [u8; 3] = [175, 75, 255];
pub const CHAT_COLOR_EVENT: [u8; 3] = [50, 255, 130];
pub const CHAT_COLOR_WARNING: [u8; 3] = [255, 60, 60];
pub const CHAT_COLOR_TOWN: [u8; 3] = [50, 125, 255];
pub const CHAT_COLOR_DEFAULT: [u8; 3] = [255, 255, 255];
pub const CHAT_COLOR_DEATH: [u8; 3] = [225, 25, 25];

/// Category of floating world-space combat or status text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CombatTextKind {
    NormalDamage,
    CriticalDamage,
    PlayerHurt,
    HealLife,
    HealMana,
    StatusInfo,
    Pickup,
}

impl CombatTextKind {
    /// Returns Terraria's canonical RGBA color for this combat text category.
    #[inline]
    pub const fn default_color(self) -> [u8; 4] {
        match self {
            Self::NormalDamage => COLOR_NORMAL_DAMAGE,
            Self::CriticalDamage => COLOR_CRITICAL_DAMAGE,
            Self::PlayerHurt => COLOR_PLAYER_HURT,
            Self::HealLife => COLOR_HEAL_LIFE,
            Self::HealMana => COLOR_HEAL_MANA,
            Self::StatusInfo => COLOR_STATUS_INFO,
            Self::Pickup => COLOR_PICKUP,
        }
    }

    /// Returns Terraria's canonical lifetime in 60 Hz ticks for this combat text category.
    #[inline]
    pub const fn default_lifetime(self) -> u16 {
        match self {
            Self::CriticalDamage => 120,
            Self::StatusInfo | Self::Pickup => 75,
            Self::NormalDamage | Self::PlayerHurt | Self::HealLife | Self::HealMana => 60,
        }
    }
}

/// Converts Terraria's 16-tier item rarity (`-13`, `-12`, `-11`, `-1..=11`) into RGBA bytes (`0..=255`).
#[inline]
pub fn rarity_color_rgba(rarity: i8) -> [u8; 4] {
    let [r, g, b, a] = crate::world_renderer::rarity_color(i32::from(rarity));
    [
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8,
        (a * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// A single floating world-space combat/pickup text instance.
#[derive(Debug, Clone, PartialEq)]
pub struct CombatTextEntry {
    pub kind: CombatTextKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub alpha: f32,
    pub scale: f32,
    pub rotation: f32,
    pub life_ticks: u16,
    pub max_life_ticks: u16,
    pub text: String,
    pub color: [u8; 4],
    alpha_dir: i8,
    /// Canonical Terraria `ItemID` tracked for same-item floating pickup stacking.
    pub pickup_item_id: Option<u16>,
    /// Cumulative item count for stacked floating pickup labels (`0` for non-pickup entries).
    pub pickup_stack_count: u32,
    /// Original Terraria item rarity tier (`-13..=11`) for animated rainbow/master pickup tinting.
    pub pickup_rarity: Option<i8>,
    pickup_age_ticks: u16,
}

impl CombatTextEntry {
    /// Returns the effective RGBA color with current [`Self::alpha`] multiplied into the alpha channel.
    #[inline]
    pub fn effective_rgba(&self) -> [u8; 4] {
        let a = (f32::from(self.color[3]) * self.alpha.clamp(0.0, 1.0))
            .round()
            .clamp(0.0, 255.0) as u8;
        [self.color[0], self.color[1], self.color[2], a]
    }
}

/// Capped pool of up to [`MAX_COMBAT_TEXT_ENTRIES`] (100) floating combat text instances.
#[derive(Debug, Clone)]
pub struct CombatTextManager {
    entries: Vec<CombatTextEntry>,
    rng_state: u64,
}

impl Default for CombatTextManager {
    fn default() -> Self {
        Self::new()
    }
}

impl CombatTextManager {
    /// Creates an empty combat text pool with a deterministic initial jitter seed.
    pub fn new() -> Self {
        Self::with_seed(0x5445_5252_4152_4941)
    }

    /// Creates an empty combat text pool using an explicit deterministic jitter seed.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            entries: Vec::with_capacity(MAX_COMBAT_TEXT_ENTRIES),
            rng_state: seed.max(1),
        }
    }

    #[inline]
    fn next_signed_unit(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        ((x >> 40) as f32 / ((1u32 << 24) as f32)) * 2.0 - 1.0
    }

    fn push_entry(&mut self, entry: CombatTextEntry) -> usize {
        if self.entries.len() >= MAX_COMBAT_TEXT_ENTRIES {
            // Evict the entry closest to expiring (oldest/lowest remaining life) to stay within the 100-entry cap.
            if let Some((evict_idx, _)) = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|(_, e)| e.life_ticks)
            {
                self.entries.remove(evict_idx);
            }
        }
        self.entries.push(entry);
        self.entries.len() - 1
    }

    fn spawn_internal(
        &mut self,
        kind: CombatTextKind,
        pos: Vec2,
        text: String,
        color: [u8; 4],
    ) -> usize {
        let is_crit = kind == CombatTextKind::CriticalDamage;
        let jitter_x = self.next_signed_unit() * 1.4;
        let initial_vy = if is_crit { -8.5 } else { -7.0 };
        let initial_scale = if is_crit { 1.4 } else { 1.0 };
        let rotation = self.next_signed_unit() * if is_crit { 0.14 } else { 0.08 };
        let life = kind.default_lifetime();

        let entry = CombatTextEntry {
            kind,
            pos,
            vel: Vec2::new(jitter_x, initial_vy),
            alpha: 1.0,
            scale: initial_scale,
            rotation,
            life_ticks: life,
            max_life_ticks: life,
            text,
            color,
            alpha_dir: -1,
            pickup_item_id: None,
            pickup_stack_count: 0,
            pickup_rarity: None,
            pickup_age_ticks: 0,
        };
        self.push_entry(entry)
    }

    /// Spawns a floating damage number (`NormalDamage` orange or `CriticalDamage` bright crimson).
    pub fn spawn_damage(&mut self, pos: Vec2, amount: i32, crit: bool) -> usize {
        let kind = if crit {
            CombatTextKind::CriticalDamage
        } else {
            CombatTextKind::NormalDamage
        };
        let clamped = amount.max(0);
        self.spawn_internal(kind, pos, clamped.to_string(), kind.default_color())
    }

    /// Spawns a floating red player-hurt damage number.
    pub fn spawn_player_hurt(&mut self, pos: Vec2, amount: i32) -> usize {
        let kind = CombatTextKind::PlayerHurt;
        let clamped = amount.max(0);
        self.spawn_internal(kind, pos, clamped.to_string(), kind.default_color())
    }

    /// Spawns a floating green life-heal number (e.g., `+100`).
    pub fn spawn_heal(&mut self, pos: Vec2, amount: i32) -> usize {
        let kind = CombatTextKind::HealLife;
        let clamped = amount.max(0);
        self.spawn_internal(kind, pos, format!("+{clamped}"), kind.default_color())
    }

    /// Spawns a floating blue mana-restore number (e.g., `+50`).
    pub fn spawn_mana(&mut self, pos: Vec2, amount: i32) -> usize {
        let kind = CombatTextKind::HealMana;
        let clamped = amount.max(0);
        self.spawn_internal(kind, pos, format!("+{clamped}"), kind.default_color())
    }

    /// Spawns a floating item pickup label (with optional rarity color override).
    pub fn spawn_pickup(
        &mut self,
        pos: Vec2,
        text: impl Into<String>,
        color: Option<[u8; 4]>,
    ) -> usize {
        let kind = CombatTextKind::Pickup;
        self.spawn_internal(
            kind,
            pos,
            text.into(),
            color.unwrap_or_else(|| kind.default_color()),
        )
    }

    /// Spawns or stacks a Terraria rarity-colored floating item pickup label at `world_pos`.
    ///
    /// Uses Terraria's 16-tier rarity color via [`rarity_color_rgba`]. When an active pickup text
    /// for the same `item_id` was created or refreshed within the last
    /// [`PICKUP_STACK_WINDOW_TICKS`] (`90`) ticks, its cumulative stack count is incremented, its
    /// label updates to `"{item_name} ({total_count})"` (or plain `"{item_name}"` when `1`), its
    /// lifetime is refreshed, and it is gently nudged upward.
    pub fn spawn_item_pickup(
        &mut self,
        world_pos: WorldPos,
        item_id: u16,
        item_name: &str,
        count: u32,
        rarity: i8,
    ) -> usize {
        let added = count.max(1);
        let color = rarity_color_rgba(rarity);

        if let Some((idx, existing)) = self.entries.iter_mut().enumerate().rev().find(|(_, e)| {
            e.kind == CombatTextKind::Pickup
                && e.life_ticks > 0
                && e.pickup_item_id == Some(item_id)
                && e.pickup_age_ticks < PICKUP_STACK_WINDOW_TICKS
        }) {
            existing.pickup_stack_count = existing.pickup_stack_count.saturating_add(added);
            existing.text = if existing.pickup_stack_count > 1 {
                format!("{item_name} ({})", existing.pickup_stack_count)
            } else {
                item_name.to_string()
            };
            existing.color = color;
            existing.pickup_rarity = Some(rarity);
            existing.life_ticks = PICKUP_STACK_WINDOW_TICKS;
            existing.max_life_ticks = PICKUP_STACK_WINDOW_TICKS;
            existing.pickup_age_ticks = 0;
            existing.alpha = 1.0;
            existing.scale = 1.15;
            existing.pos.y -= 4.0;
            existing.vel.y = existing.vel.y.min(-3.5);
            return idx;
        }

        let label = if added > 1 {
            format!("{item_name} ({added})")
        } else {
            item_name.to_string()
        };
        let jitter_x = self.next_signed_unit() * 0.8;
        let entry = CombatTextEntry {
            kind: CombatTextKind::Pickup,
            pos: world_pos.0,
            vel: Vec2::new(jitter_x, -4.5),
            alpha: 1.0,
            scale: 1.0,
            rotation: 0.0,
            life_ticks: PICKUP_STACK_WINDOW_TICKS,
            max_life_ticks: PICKUP_STACK_WINDOW_TICKS,
            text: label,
            color,
            alpha_dir: -1,
            pickup_item_id: Some(item_id),
            pickup_stack_count: added,
            pickup_rarity: Some(rarity),
            pickup_age_ticks: 0,
        };
        self.push_entry(entry)
    }

    /// Spawns a floating world status label (e.g., debuff/dodge/crit status info).
    pub fn spawn_status(
        &mut self,
        pos: Vec2,
        text: impl Into<String>,
        color: Option<[u8; 4]>,
    ) -> usize {
        let kind = CombatTextKind::StatusInfo;
        self.spawn_internal(
            kind,
            pos,
            text.into(),
            color.unwrap_or_else(|| kind.default_color()),
        )
    }

    /// Advances all active combat text entries by one 60 Hz tick using Terraria's motion & scale rules.
    pub fn tick(&mut self) {
        self.entries.retain_mut(|entry| {
            if entry.life_ticks == 0 {
                return false;
            }
            entry.life_ticks -= 1;
            entry.pickup_age_ticks = entry.pickup_age_ticks.saturating_add(1);

            // Terraria upward deceleration & slight bounce near apex.
            entry.pos += entry.vel;
            entry.vel.y *= 0.92;
            entry.vel.x *= 0.96;

            if entry.kind == CombatTextKind::CriticalDamage {
                // Critical hits pulse alpha and scale smoothly while hovering.
                let step = 0.05 * f32::from(entry.alpha_dir);
                entry.alpha = (entry.alpha + step).clamp(0.65, 1.0);
                if entry.alpha <= 0.65 {
                    entry.alpha_dir = 1;
                } else if entry.alpha >= 1.0 {
                    entry.alpha_dir = -1;
                }

                // Crit scale settles with a subtle damped pulse around 1.25.
                let elapsed = f32::from(entry.max_life_ticks.saturating_sub(entry.life_ticks));
                let bounce = (elapsed * 0.25).sin() * (-elapsed * 0.03).exp() * 0.16;
                entry.scale = (1.25 + bounce).max(0.8);
            } else {
                // Normal entries settle toward 1.0 scale.
                entry.scale += (1.0 - entry.scale) * 0.15;
            }

            // Smooth fade-out and slight shrink over the final 20 ticks.
            if entry.life_ticks < 20 {
                let tail = f32::from(entry.life_ticks) / 20.0;
                entry.alpha = entry.alpha.min(tail);
                entry.scale *= 0.97;
            }

            // Gentle rotation damping back toward upright.
            entry.rotation *= 0.96;

            entry.life_ticks > 0
        });
    }

    /// Returns a read-only slice of all currently active combat text entries.
    #[inline]
    pub fn entries(&self) -> &[CombatTextEntry] {
        &self.entries
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// A single timestamped line in the bottom-left Terraria chat & world-event announcement feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatLine {
    pub text: String,
    pub color: [u8; 3],
    pub life_ticks: u16,
    pub max_life_ticks: u16,
}

impl ChatLine {
    /// Returns the opacity factor in `[0.0, 1.0]`, smoothly fading out over the last second.
    #[inline]
    pub fn alpha(&self) -> f32 {
        if self.life_ticks == 0 {
            0.0
        } else if self.life_ticks >= CHAT_FADE_TAIL_TICKS {
            1.0
        } else {
            f32::from(self.life_ticks) / f32::from(CHAT_FADE_TAIL_TICKS)
        }
    }
}

/// Bottom-left Terraria world event, boss arrival, town NPC, and multiplayer chat feed.
#[derive(Debug, Clone)]
pub struct ChatAnnouncementFeed {
    lines: Vec<ChatLine>,
    max_lines: usize,
    default_lifetime: u16,
}

impl Default for ChatAnnouncementFeed {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatAnnouncementFeed {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CHAT_FEED_CAPACITY, DEFAULT_CHAT_LINE_LIFETIME_TICKS)
    }

    pub fn with_capacity(max_lines: usize, default_lifetime: u16) -> Self {
        let cap = max_lines.max(1);
        Self {
            lines: Vec::with_capacity(cap),
            max_lines: cap,
            default_lifetime: default_lifetime.max(1),
        }
    }

    /// Appends a colored announcement line to the feed, evicting the oldest line if full.
    pub fn push(&mut self, text: impl Into<String>, color: [u8; 3]) {
        self.push_with_lifetime(text, color, self.default_lifetime);
    }

    /// Appends a colored announcement line with a custom lifetime in ticks.
    pub fn push_with_lifetime(&mut self, text: impl Into<String>, color: [u8; 3], life_ticks: u16) {
        if self.lines.len() >= self.max_lines {
            self.lines.remove(0);
        }
        let life = life_ticks.max(1);
        self.lines.push(ChatLine {
            text: text.into(),
            color,
            life_ticks: life,
            max_life_ticks: life,
        });
    }

    /// Pushes a boss spawn/defeat announcement in iconic Terraria purple (`[175, 75, 255]`).
    pub fn push_boss(&mut self, text: impl Into<String>) {
        self.push(text, CHAT_COLOR_BOSS);
    }

    /// Pushes a world event announcement in iconic Terraria green (`[50, 255, 130]`).
    pub fn push_event(&mut self, text: impl Into<String>) {
        self.push(text, CHAT_COLOR_EVENT);
    }

    /// Pushes a warning/status alert in iconic Terraria red (`[255, 60, 60]`).
    pub fn push_warning(&mut self, text: impl Into<String>) {
        self.push(text, CHAT_COLOR_WARNING);
    }

    /// Pushes a town NPC arrival/departure message in iconic Terraria blue (`[50, 125, 255]`).
    pub fn push_town(&mut self, text: impl Into<String>) {
        self.push(text, CHAT_COLOR_TOWN);
    }

    /// Advances all feed lines by one 60 Hz tick and removes expired entries.
    pub fn tick(&mut self) {
        self.lines.retain_mut(|line| {
            if line.life_ticks == 0 {
                return false;
            }
            line.life_ticks -= 1;
            line.life_ticks > 0
        });
    }

    /// Returns all currently active announcement lines in chronological order (oldest first).
    #[inline]
    pub fn lines(&self) -> &[ChatLine] {
        &self.lines
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combat_text_colors_motion_crit_pulse_and_fade() {
        let mut mgr = CombatTextManager::new();
        mgr.spawn_damage(Vec2::new(100.0, 200.0), 42, false);
        mgr.spawn_damage(Vec2::new(120.0, 200.0), 99, true);
        mgr.spawn_player_hurt(Vec2::new(80.0, 200.0), 17);
        mgr.spawn_heal(Vec2::new(90.0, 200.0), 100);
        mgr.spawn_mana(Vec2::new(95.0, 200.0), 50);
        mgr.spawn_pickup(Vec2::new(110.0, 200.0), "Zenith", None);

        assert_eq!(mgr.len(), 6);
        assert_eq!(mgr.entries()[0].color, [255, 120, 70, 255]);
        assert_eq!(mgr.entries()[0].text, "42");
        assert_eq!(mgr.entries()[1].color, [255, 40, 40, 255]);
        assert_eq!(mgr.entries()[1].text, "99");
        assert!(mgr.entries()[1].scale > mgr.entries()[0].scale);
        assert_eq!(mgr.entries()[2].color, [255, 60, 60, 255]);
        assert_eq!(mgr.entries()[3].color, [100, 255, 100, 255]);
        assert_eq!(mgr.entries()[3].text, "+100");
        assert_eq!(mgr.entries()[4].color, [100, 100, 255, 255]);
        assert_eq!(mgr.entries()[4].text, "+50");
        assert_eq!(mgr.entries()[5].text, "Zenith");

        let y0_before = mgr.entries()[0].pos.y;
        let vy0_before = mgr.entries()[0].vel.y;
        mgr.tick();
        assert!(
            mgr.entries()[0].pos.y < y0_before,
            "combat text should travel upward"
        );
        assert!(
            mgr.entries()[0].vel.y.abs() < vy0_before.abs(),
            "combat text upward velocity should decelerate"
        );

        // Advance past normal lifetime (60 ticks): normal entries expire, crit (120 ticks) survives.
        for _ in 0..60 {
            mgr.tick();
        }
        assert!(mgr
            .entries()
            .iter()
            .all(|e| e.kind == CombatTextKind::CriticalDamage || e.kind == CombatTextKind::Pickup));

        // Advance through crit lifetime: pool empties cleanly.
        for _ in 0..70 {
            mgr.tick();
        }
        assert!(mgr.is_empty());
    }

    #[test]
    fn test_combat_text_manager_pool_capped_at_100() {
        let mut mgr = CombatTextManager::new();
        for i in 0..150 {
            mgr.spawn_damage(Vec2::new(i as f32, 0.0), i, false);
            if i % 10 == 0 {
                mgr.tick();
            }
        }
        assert_eq!(mgr.len(), MAX_COMBAT_TEXT_ENTRIES);
        assert!(mgr.len() <= 100);
    }

    #[test]
    fn test_chat_announcement_feed_colors_capacity_and_fade() {
        let mut feed = ChatAnnouncementFeed::with_capacity(4, 90);
        feed.push_boss("Eye of Cthulhu has awoken!");
        feed.push_event("A Blood Moon is rising...");
        feed.push_warning("You feel an evil presence watching you...");
        feed.push_town("Andrew the Guide has arrived!");

        assert_eq!(feed.len(), 4);
        assert_eq!(feed.lines()[0].color, [175, 75, 255]);
        assert_eq!(feed.lines()[1].color, [50, 255, 130]);
        assert_eq!(feed.lines()[2].color, [255, 60, 60]);
        assert_eq!(feed.lines()[3].color, [50, 125, 255]);
        assert!((feed.lines()[0].alpha() - 1.0).abs() < 1e-6);

        // Pushing a 5th line evicts the oldest line to enforce capacity.
        feed.push("Player joined.", CHAT_COLOR_DEFAULT);
        assert_eq!(feed.len(), 4);
        assert_eq!(feed.lines()[0].text, "A Blood Moon is rising...");

        // Advance into the final 60-tick fade tail.
        for _ in 0..60 {
            feed.tick();
        }
        assert_eq!(feed.lines()[0].life_ticks, 30);
        assert!((feed.lines()[0].alpha() - 0.5).abs() < 1e-5);

        // Advance past expiration.
        for _ in 0..35 {
            feed.tick();
        }
        assert!(feed.is_empty());
    }

    #[test]
    fn test_spawn_item_pickup_stacking_separation_and_rarity_colors() {
        let mut mgr = CombatTextManager::new();
        let pos = WorldPos::new(320.0, 480.0);

        // Single pickup displays plain name (no "(1)" suffix) and white rarity 0 color.
        let idx = mgr.spawn_item_pickup(pos, 2, "Dirt Block", 1, 0);
        assert_eq!(idx, 0);
        assert_eq!(mgr.len(), 1);
        assert_eq!(mgr.entries()[0].text, "Dirt Block");
        assert_eq!(mgr.entries()[0].pickup_item_id, Some(2));
        assert_eq!(mgr.entries()[0].pickup_stack_count, 1);
        assert_eq!(mgr.entries()[0].color, [255, 255, 255, 255]);

        // Advance 20 ticks inside the 90-tick window, then pick up 4 more Dirt Blocks.
        for _ in 0..20 {
            mgr.tick();
        }
        let y_before_stack = mgr.entries()[0].pos.y;
        let life_before_stack = mgr.entries()[0].life_ticks;
        let idx2 = mgr.spawn_item_pickup(pos, 2, "Dirt Block", 4, 0);
        assert_eq!(idx2, 0, "same item_id within 90 ticks must stack in place");
        assert_eq!(mgr.len(), 1);
        assert_eq!(mgr.entries()[0].text, "Dirt Block (5)");
        assert_eq!(mgr.entries()[0].pickup_stack_count, 5);
        assert!(
            mgr.entries()[0].life_ticks > life_before_stack,
            "stacking must refresh lifetime"
        );
        assert!(
            mgr.entries()[0].pos.y < y_before_stack,
            "stacking must gently nudge pickup text upward"
        );

        // Distinct item_id spawns a separate entry with its own rarity color (Zenith = rare 10 Red).
        let zenith_idx = mgr.spawn_item_pickup(pos, 4956, "Zenith", 1, 10);
        assert_eq!(zenith_idx, 1);
        assert_eq!(mgr.len(), 2);
        assert_eq!(mgr.entries()[1].text, "Zenith");
        assert_eq!(mgr.entries()[1].color, [255, 40, 100, 255]);

        // Picking up a stacked amount of another distinct item shows count immediately.
        let gel_idx = mgr.spawn_item_pickup(pos, 23, "Gel", 3, 1);
        assert_eq!(gel_idx, 2);
        assert_eq!(mgr.entries()[2].text, "Gel (3)");
        assert_eq!(mgr.entries()[2].color, [150, 150, 255, 255]);

        // Verify all 16 Terraria rarity tiers map cleanly to expected non-zero alpha RGBA colors.
        let tiers: [i8; 16] = [-13, -12, -11, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        for tier in tiers {
            let rgba = rarity_color_rgba(tier);
            assert_eq!(rgba[3], 255, "rarity tier {tier} must be opaque");
        }
        assert_eq!(rarity_color_rgba(-11), [255, 175, 0, 255]); // Quest Amber
        assert_eq!(rarity_color_rgba(-13), [255, 70, 25, 255]); // Master Fiery Red
        assert_eq!(rarity_color_rgba(9), [5, 200, 255, 255]); // Cyan
        assert_eq!(rarity_color_rgba(11), [180, 40, 255, 255]); // Dark Purple

        // After >= 90 ticks, old pickup expires and a fresh pickup spawns cleanly.
        for _ in 0..PICKUP_STACK_WINDOW_TICKS {
            mgr.tick();
        }
        assert!(mgr.is_empty());
        mgr.spawn_item_pickup(pos, 2, "Dirt Block", 2, 0);
        assert_eq!(mgr.len(), 1);
        assert_eq!(mgr.entries()[0].text, "Dirt Block (2)");
    }
}
