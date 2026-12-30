//! Full Terraria 1.4.5.0 interactive UI panels, view models, hit-testing, and HUD rendering.
//!
//! Includes five complete UI subsystems rendered cleanly onto screen space via [`WorldRenderer`]:
//!
//! 1. **Guide Crafting Lookup UI** ([`GuideLookupView`], [`GuideLookupEntry`], [`hit_test_guide_lookup`])
//! 2. **In-Game Bestiary Browser UI** ([`BestiaryBrowserView`], [`BestiaryBrowserEntry`], [`BestiaryFilter`], [`hit_test_bestiary`])
//! 3. **Full Journey Mode Powers UI** ([`JourneyPowersState`], [`JourneyPowerAction`], [`JourneyTimePreset`], [`JourneyWeatherKind`], [`hit_test_journey_powers`])
//! 4. **Achievements & Emotes Tracker** ([`AchievementTracker`], [`AchievementDef`], [`AchievementCategory`], [`AchievementToast`], [`EmoteKind`], [`AchievementsPanelView`])
//! 5. **Fullscreen Map Pylons & Entity Pins** ([`MapOverlayPins`], [`MapPylonPin`], [`MapEntityPin`], [`MapPinKind`], [`hit_test_map_pylon`])

use crate::camera::Camera2D;
use crate::world_renderer::WorldRenderer;
use glam::Vec2;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use terraria_core::coords::TilePos;
use terraria_core::minimap::MapView;
use terraria_world::pylons::PylonKind;

/// Axis-aligned screen-space rectangle `(x, y, width, height)` in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiRect {
    /// Left X coordinate in screen pixels.
    pub x: f32,
    /// Top Y coordinate in screen pixels.
    pub y: f32,
    /// Width in screen pixels.
    pub w: f32,
    /// Height in screen pixels.
    pub h: f32,
}

impl UiRect {
    /// Creates a new screen-space rectangle.
    #[inline]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// Returns `true` if `point` lies inside `[x, x + w) x [y, y + h)`.
    #[inline]
    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.x
            && point.x < self.x + self.w
            && point.y >= self.y
            && point.y < self.y + self.h
    }

    /// Returns the rectangle as `[x, y, w, h]`.
    #[inline]
    pub const fn as_array(self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
}

/// Computes rendered pixel width for [`WorldRenderer::emit_text`].
#[inline]
fn text_pixel_width(text: &str, scale: f32) -> f32 {
    text.chars()
        .map(|ch| if ch == ' ' { 4.0 * scale } else { 6.0 * scale })
        .sum()
}

/// Truncates `text` with `"..."` if its rendered pixel width exceeds `max_width`.
fn fit_text(text: &str, scale: f32, max_width: f32) -> String {
    if text_pixel_width(text, scale) <= max_width {
        return text.to_string();
    }
    let ellipsis = "...";
    let ellipsis_w = text_pixel_width(ellipsis, scale);
    let mut out = String::new();
    let mut width = 0.0;
    for ch in text.chars() {
        let cw = if ch == ' ' { 4.0 * scale } else { 6.0 * scale };
        if width + cw + ellipsis_w > max_width {
            break;
        }
        out.push(ch);
        width += cw;
    }
    out.push_str(ellipsis);
    out
}

#[inline]
fn clamp_ui_scale(ui_scale: f32) -> f32 {
    if ui_scale.is_finite() {
        ui_scale.clamp(0.65, 2.0)
    } else {
        1.0
    }
}

// ============================================================================
// 1. Guide Crafting Lookup UI
// ============================================================================

/// Single recipe match displayed inside the Guide's Crafting Lookup panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideLookupEntry {
    /// Crafted output item ID (used for item icon lookup).
    pub result_item_id: u16,
    /// Display name of the crafted result item.
    pub result_name: String,
    /// Crafted stack count.
    pub result_count: u32,
    /// Required crafting station name (e.g. `"Work Bench"`, `"By Hand"`).
    pub required_station: String,
    /// Formatted ingredients list (e.g. `"Wood x10, Torch x2"`).
    pub ingredients: String,
}

/// View model for the Guide NPC's Crafting Lookup panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideLookupView {
    /// Whether the panel is open and visible.
    pub open: bool,
    /// Placed material item ID inside the Guide's lookup slot.
    pub material_item_id: Option<u16>,
    /// Display name of the placed material item.
    pub material_name: String,
    /// All matching recipes containing the placed material.
    pub recipes: Vec<GuideLookupEntry>,
    /// Index of the top visible recipe row.
    pub scroll_offset: usize,
    /// Number of visible recipe rows rendered per page.
    pub visible_rows: usize,
}

impl Default for GuideLookupView {
    fn default() -> Self {
        Self {
            open: false,
            material_item_id: None,
            material_name: String::new(),
            recipes: Vec::new(),
            scroll_offset: 0,
            visible_rows: 6,
        }
    }
}

impl GuideLookupView {
    /// Creates an open Guide Crafting Lookup view populated with a material and matching recipes.
    pub fn with_material(
        material_item_id: u16,
        material_name: impl Into<String>,
        recipes: Vec<GuideLookupEntry>,
    ) -> Self {
        Self {
            open: true,
            material_item_id: Some(material_item_id),
            material_name: material_name.into(),
            recipes,
            scroll_offset: 0,
            visible_rows: 6,
        }
    }

    /// Maximum valid scroll offset for the current recipe list.
    #[inline]
    pub fn max_scroll(&self) -> usize {
        let rows = self.visible_rows.max(1);
        self.recipes.len().saturating_sub(rows)
    }

    /// Scrolls the recipe list up by one row.
    #[inline]
    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    /// Scrolls the recipe list down by one row.
    #[inline]
    pub fn scroll_down(&mut self) {
        self.scroll_offset = (self.scroll_offset + 1).min(self.max_scroll());
    }

    /// Returns the currently visible window of matching recipes.
    pub fn visible_slice(&self) -> &[GuideLookupEntry] {
        let rows = self.visible_rows.max(1);
        let start = self.scroll_offset.min(self.recipes.len());
        let end = (start + rows).min(self.recipes.len());
        &self.recipes[start..end]
    }
}

/// Click action produced by [`hit_test_guide_lookup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideLookupAction {
    /// Player clicked the material slot to place or swap an item.
    ClickMaterialSlot,
    /// Player clicked the Scroll Up button.
    ScrollUp,
    /// Player clicked the Scroll Down button.
    ScrollDown,
    /// Player clicked recipe row at absolute index inside [`GuideLookupView::recipes`].
    SelectRecipe(usize),
    /// Player clicked the Close (`X`) button.
    Close,
}

/// Computed screen-space hit-test geometry for the Guide Crafting Lookup panel.
#[derive(Debug, Clone, Copy)]
pub struct GuideLookupLayout {
    /// Outer panel frame.
    pub panel: UiRect,
    /// Close button in the top-right corner.
    pub close_button: UiRect,
    /// Interactive material placement slot.
    pub material_slot: UiRect,
    /// Scroll Up button.
    pub scroll_up: UiRect,
    /// Scroll Down button.
    pub scroll_down: UiRect,
    /// Top-left of the first recipe row.
    pub list_origin: Vec2,
    /// Width of each recipe row.
    pub row_width: f32,
    /// Height of each recipe row.
    pub row_height: f32,
    /// Vertical gap between recipe rows.
    pub row_gap: f32,
    /// Effective UI scale factor.
    pub scale: f32,
}

impl GuideLookupLayout {
    /// Computes responsive screen-space layout for the Guide Crafting Lookup panel.
    pub fn compute(viewport: Vec2, ui_scale: f32) -> Self {
        let scale = clamp_ui_scale(ui_scale);
        let w = (460.0 * scale).min((viewport.x - 24.0).max(260.0));
        let h = (388.0 * scale).min((viewport.y - 24.0).max(240.0));
        let x = ((viewport.x - w) * 0.5).max(12.0);
        let y = (86.0 * scale).min((viewport.y - h - 12.0).max(12.0));
        let pad = 14.0 * scale;
        let close_sz = 24.0 * scale;
        let slot_sz = 44.0 * scale;
        let btn_w = 88.0 * scale;
        let btn_h = 24.0 * scale;
        let footer_y = y + h - btn_h - 10.0 * scale;
        let list_y = y + 96.0 * scale;
        let row_h = 38.0 * scale;
        let row_gap = 4.0 * scale;

        Self {
            panel: UiRect::new(x, y, w, h),
            close_button: UiRect::new(
                x + w - close_sz - 10.0 * scale,
                y + 8.0 * scale,
                close_sz,
                close_sz,
            ),
            material_slot: UiRect::new(x + pad, y + 40.0 * scale, slot_sz, slot_sz),
            scroll_up: UiRect::new(x + pad, footer_y, btn_w, btn_h),
            scroll_down: UiRect::new(x + w - pad - btn_w, footer_y, btn_w, btn_h),
            list_origin: Vec2::new(x + pad, list_y),
            row_width: w - pad * 2.0,
            row_height: row_h,
            row_gap,
            scale,
        }
    }

    /// Returns the screen-space rectangle for visible row index `row_idx`.
    #[inline]
    pub fn recipe_row(&self, row_idx: usize) -> UiRect {
        UiRect::new(
            self.list_origin.x,
            self.list_origin.y + row_idx as f32 * (self.row_height + self.row_gap),
            self.row_width,
            self.row_height,
        )
    }
}

/// Hit-tests a screen click against the Guide Crafting Lookup panel.
pub fn hit_test_guide_lookup(
    view: &GuideLookupView,
    click: Vec2,
    viewport: Vec2,
    ui_scale: f32,
) -> Option<GuideLookupAction> {
    if !view.open {
        return None;
    }
    let layout = GuideLookupLayout::compute(viewport, ui_scale);
    if !layout.panel.contains(click) {
        return None;
    }
    if layout.close_button.contains(click) {
        return Some(GuideLookupAction::Close);
    }
    if layout.material_slot.contains(click) {
        return Some(GuideLookupAction::ClickMaterialSlot);
    }
    if layout.scroll_up.contains(click) {
        return Some(GuideLookupAction::ScrollUp);
    }
    if layout.scroll_down.contains(click) {
        return Some(GuideLookupAction::ScrollDown);
    }
    let visible = view.visible_slice();
    let start = view.scroll_offset.min(view.recipes.len());
    for idx in 0..visible.len() {
        if layout.recipe_row(idx).contains(click) {
            return Some(GuideLookupAction::SelectRecipe(start + idx));
        }
    }
    None
}

// ============================================================================
// 2. In-Game Bestiary Browser UI
// ============================================================================

/// Kills required per Enemy Banner milestone in vanilla Terraria 1.4.5.0.
pub const BESTIARY_KILLS_PER_BANNER: u32 = 50;

/// Category filter tabs for the in-game Bestiary browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BestiaryFilter {
    /// All catalog entries.
    #[default]
    All,
    /// Only entries unlocked by sighting, chatting, or killing.
    Unlocked,
    /// Boss encounters.
    Bosses,
    /// Friendly Town NPCs.
    TownNpcs,
    /// Invasion, Moon, and Weather event enemies.
    Events,
}

impl BestiaryFilter {
    /// Ordered list of all 5 filter tabs.
    pub const ALL_TABS: [Self; 5] = [
        Self::All,
        Self::Unlocked,
        Self::Bosses,
        Self::TownNpcs,
        Self::Events,
    ];

    /// Short tab label.
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Unlocked => "Unlocked",
            Self::Bosses => "Bosses",
            Self::TownNpcs => "Town NPCs",
            Self::Events => "Events",
        }
    }
}

/// Single NPC entry rendered inside the Bestiary browser list and detail pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BestiaryBrowserEntry {
    /// Authentic Terraria NPC ID (for sprite/portrait lookup).
    pub npc_id: i16,
    /// Display name of the NPC.
    pub name: String,
    /// Total player kill count recorded in the Bestiary.
    pub kills: u32,
    /// Whether the NPC has been sighted nearby.
    pub sighted: bool,
    /// Whether the player has spoken to this Town NPC.
    pub chatted: bool,
    /// Whether this NPC is a Boss.
    pub is_boss: bool,
    /// Whether this NPC is a friendly Town NPC.
    pub is_town_npc: bool,
    /// Whether this NPC belongs to a world Event (Blood Moon, Goblin Army, etc.).
    pub is_event: bool,
    /// Maximum HP displayed at tier `>= 2`.
    pub max_hp: i32,
    /// Defense stat displayed at tier `>= 2`.
    pub defense: i32,
    /// Contact/base damage displayed at tier `>= 2`.
    pub damage: i32,
    /// Coin drop value in copper coins (`100` = 1 Silver, `10000` = 1 Gold).
    pub coin_value_copper: u32,
    /// Habitat / biome summary text.
    pub biome_summary: String,
    /// Loot / drops summary displayed at tier `>= 3`.
    pub drops_summary: String,
}

impl BestiaryBrowserEntry {
    /// Returns `true` if this entry is discovered via kill, sighting, or chat.
    #[inline]
    pub const fn is_unlocked(&self) -> bool {
        self.kills > 0 || self.sighted || self.chatted
    }

    /// Terraria 1.4.5.0 Bestiary 4-star unlock tier (`0..=4`):
    /// - `0`: Locked
    /// - `1`: Name & portrait (`>= 1` kill, sighted, or chatted)
    /// - `2`: Basic stats (`>= 10` kills or chatted)
    /// - `3`: Drops list (`>= 25` kills)
    /// - `4`: Full drop rates & banner mastery (`>= 50` kills)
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

    /// Progress toward the next Enemy Banner: `(kills % 50, 50)`.
    #[inline]
    pub const fn banner_progress(&self) -> (u32, u32) {
        (
            self.kills % BESTIARY_KILLS_PER_BANNER,
            BESTIARY_KILLS_PER_BANNER,
        )
    }

    /// Total Enemy Banners earned from this NPC (`kills / 50`).
    #[inline]
    pub const fn banners_earned(&self) -> u32 {
        self.kills / BESTIARY_KILLS_PER_BANNER
    }

    /// Formats a copper coin value into compact Terraria notation (`1p 2g 35s 40c`).
    pub fn format_coin_value(copper: u32) -> String {
        if copper == 0 {
            return "0c".to_string();
        }
        let plat = copper / 1_000_000;
        let gold = (copper / 10_000) % 100;
        let silver = (copper / 100) % 100;
        let cop = copper % 100;
        let mut parts = Vec::with_capacity(4);
        if plat > 0 {
            parts.push(format!("{plat}p"));
        }
        if gold > 0 {
            parts.push(format!("{gold}g"));
        }
        if silver > 0 {
            parts.push(format!("{silver}s"));
        }
        if cop > 0 {
            parts.push(format!("{cop}c"));
        }
        parts.join(" ")
    }
}

/// View model for the in-game Bestiary browser window.
#[derive(Debug, Clone)]
pub struct BestiaryBrowserView {
    /// Whether the Bestiary panel is open.
    pub open: bool,
    /// Active category filter tab.
    pub filter: BestiaryFilter,
    /// Live search filter string (matched case-insensitively against NPC name and biome).
    pub search_query: String,
    /// Total catalog denominator used for overall completion %.
    pub total_catalog_entries: usize,
    /// Total unlocked catalog numerator (if `None`, derived from `entries`).
    pub unlocked_override: Option<usize>,
    /// Populated Bestiary entry list.
    pub entries: Vec<BestiaryBrowserEntry>,
    /// Currently selected entry index into [`Self::entries`].
    pub selected_index: Option<usize>,
    /// First visible filtered row index.
    pub scroll_offset: usize,
    /// Number of visible list rows per page.
    pub visible_rows: usize,
}

impl Default for BestiaryBrowserView {
    fn default() -> Self {
        Self {
            open: false,
            filter: BestiaryFilter::All,
            search_query: String::new(),
            total_catalog_entries: 540,
            unlocked_override: None,
            entries: Vec::new(),
            selected_index: None,
            scroll_offset: 0,
            visible_rows: 8,
        }
    }
}

impl BestiaryBrowserView {
    /// Number of unlocked Bestiary entries.
    pub fn unlocked_count(&self) -> usize {
        self.unlocked_override
            .unwrap_or_else(|| self.entries.iter().filter(|e| e.is_unlocked()).count())
    }

    /// Overall Bestiary completion percentage in `[0.0, 100.0]`.
    pub fn completion_percent(&self) -> f32 {
        let denom = self.total_catalog_entries.max(1) as f32;
        ((self.unlocked_count() as f32 / denom) * 100.0).clamp(0.0, 100.0)
    }

    /// Returns indices into [`Self::entries`] matching both `self.filter` and `self.search_query`.
    pub fn filtered_indices(&self) -> Vec<usize> {
        let needle = self.search_query.trim().to_ascii_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                let tab_match = match self.filter {
                    BestiaryFilter::All => true,
                    BestiaryFilter::Unlocked => entry.is_unlocked(),
                    BestiaryFilter::Bosses => entry.is_boss,
                    BestiaryFilter::TownNpcs => entry.is_town_npc,
                    BestiaryFilter::Events => entry.is_event,
                };
                if !tab_match {
                    return false;
                }
                if needle.is_empty() {
                    return true;
                }
                entry.name.to_ascii_lowercase().contains(&needle)
                    || entry.biome_summary.to_ascii_lowercase().contains(&needle)
            })
            .map(|(idx, _)| idx)
            .collect()
    }

    /// Returns the currently selected Bestiary entry, if any.
    pub fn selected_entry(&self) -> Option<&BestiaryBrowserEntry> {
        self.selected_index.and_then(|idx| self.entries.get(idx))
    }

    /// Applies a [`BestiaryAction`] directly to this view model.
    pub fn apply_action(&mut self, action: BestiaryAction) {
        match action {
            BestiaryAction::SelectFilter(filter) => {
                self.filter = filter;
                self.scroll_offset = 0;
            }
            BestiaryAction::SelectEntry(idx) => {
                if idx < self.entries.len() {
                    self.selected_index = Some(idx);
                }
            }
            BestiaryAction::ScrollUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(1);
            }
            BestiaryAction::ScrollDown => {
                let count = self.filtered_indices().len();
                let max_scroll = count.saturating_sub(self.visible_rows.max(1));
                self.scroll_offset = (self.scroll_offset + 1).min(max_scroll);
            }
            BestiaryAction::Close => {
                self.open = false;
            }
        }
    }
}

/// Interactive click action returned by [`hit_test_bestiary`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BestiaryAction {
    /// Player clicked a category filter tab.
    SelectFilter(BestiaryFilter),
    /// Player clicked an entry row (absolute index into [`BestiaryBrowserView::entries`]).
    SelectEntry(usize),
    /// Player clicked Scroll Up.
    ScrollUp,
    /// Player clicked Scroll Down.
    ScrollDown,
    /// Player clicked Close (`X`).
    Close,
}

/// Computed screen-space geometry for the Bestiary browser panel.
#[derive(Debug, Clone, Copy)]
pub struct BestiaryLayout {
    /// Outer panel frame.
    pub panel: UiRect,
    /// Close button.
    pub close_button: UiRect,
    /// Filter tab rectangles matching [`BestiaryFilter::ALL_TABS`].
    pub tabs: [UiRect; 5],
    /// Search bar box.
    pub search_bar: UiRect,
    /// Left-hand scrollable list frame.
    pub list_rect: UiRect,
    /// Right-hand detail pane frame.
    pub detail_rect: UiRect,
    /// Scroll Up button.
    pub scroll_up: UiRect,
    /// Scroll Down button.
    pub scroll_down: UiRect,
    /// Height per list row.
    pub row_height: f32,
    /// Vertical gap per list row.
    pub row_gap: f32,
    /// Effective UI scale.
    pub scale: f32,
}

impl BestiaryLayout {
    /// Computes responsive screen-space geometry for the Bestiary browser.
    pub fn compute(viewport: Vec2, ui_scale: f32) -> Self {
        let scale = clamp_ui_scale(ui_scale);
        let w = (740.0 * scale).min((viewport.x - 24.0).max(460.0));
        let h = (470.0 * scale).min((viewport.y - 24.0).max(320.0));
        let x = ((viewport.x - w) * 0.5).max(12.0);
        let y = ((viewport.y - h) * 0.5).max(12.0);
        let pad = 14.0 * scale;
        let close_sz = 24.0 * scale;

        let tab_y = y + 40.0 * scale;
        let tab_h = 24.0 * scale;
        let tab_gap = 6.0 * scale;
        let total_tab_w = w - pad * 2.0;
        let tab_w = (total_tab_w - tab_gap * 4.0) / 5.0;
        let tabs = [
            UiRect::new(x + pad, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + tab_gap), tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + tab_gap) * 2.0, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + tab_gap) * 3.0, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + tab_gap) * 4.0, tab_y, tab_w, tab_h),
        ];

        let search_bar = UiRect::new(
            x + pad,
            tab_y + tab_h + 8.0 * scale,
            total_tab_w,
            24.0 * scale,
        );
        let body_y = search_bar.y + search_bar.h + 10.0 * scale;
        let footer_h = 26.0 * scale;
        let body_h = (y + h - body_y - footer_h - 14.0 * scale).max(120.0);
        let list_w = (total_tab_w * 0.54).floor();
        let detail_x = x + pad + list_w + 10.0 * scale;
        let detail_w = (x + w - pad - detail_x).max(140.0);

        let btn_w = 84.0 * scale;
        let footer_y = body_y + body_h + 6.0 * scale;

        Self {
            panel: UiRect::new(x, y, w, h),
            close_button: UiRect::new(
                x + w - close_sz - 10.0 * scale,
                y + 8.0 * scale,
                close_sz,
                close_sz,
            ),
            tabs,
            search_bar,
            list_rect: UiRect::new(x + pad, body_y, list_w, body_h),
            detail_rect: UiRect::new(detail_x, body_y, detail_w, body_h),
            scroll_up: UiRect::new(x + pad, footer_y, btn_w, footer_h - 2.0 * scale),
            scroll_down: UiRect::new(
                x + pad + list_w - btn_w,
                footer_y,
                btn_w,
                footer_h - 2.0 * scale,
            ),
            row_height: 36.0 * scale,
            row_gap: 4.0 * scale,
            scale,
        }
    }

    /// Screen-space rectangle for visible list row `row_idx`.
    #[inline]
    pub fn row_rect(&self, row_idx: usize) -> UiRect {
        UiRect::new(
            self.list_rect.x + 4.0 * self.scale,
            self.list_rect.y + 4.0 * self.scale + row_idx as f32 * (self.row_height + self.row_gap),
            self.list_rect.w - 8.0 * self.scale,
            self.row_height,
        )
    }
}

/// Hit-tests a screen click against the Bestiary browser panel.
pub fn hit_test_bestiary(
    view: &BestiaryBrowserView,
    click: Vec2,
    viewport: Vec2,
    ui_scale: f32,
) -> Option<BestiaryAction> {
    if !view.open {
        return None;
    }
    let layout = BestiaryLayout::compute(viewport, ui_scale);
    if !layout.panel.contains(click) {
        return None;
    }
    if layout.close_button.contains(click) {
        return Some(BestiaryAction::Close);
    }
    for (tab_idx, rect) in layout.tabs.iter().enumerate() {
        if rect.contains(click) {
            return Some(BestiaryAction::SelectFilter(
                BestiaryFilter::ALL_TABS[tab_idx],
            ));
        }
    }
    if layout.scroll_up.contains(click) {
        return Some(BestiaryAction::ScrollUp);
    }
    if layout.scroll_down.contains(click) {
        return Some(BestiaryAction::ScrollDown);
    }
    let filtered = view.filtered_indices();
    let max_rows = view.visible_rows.max(1);
    let start = view.scroll_offset.min(filtered.len());
    let end = (start + max_rows).min(filtered.len());
    for (row_idx, &entry_idx) in filtered[start..end].iter().enumerate() {
        if layout.row_rect(row_idx).contains(click) {
            return Some(BestiaryAction::SelectEntry(entry_idx));
        }
    }
    None
}

// ============================================================================
// 3. Full Journey Mode Powers UI
// ============================================================================

/// Four authentic Terraria 1.4.5.0 Journey Mode clock presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JourneyTimePreset {
    /// Dawn (`4:30 AM`, daytime `0.0` ticks).
    Dawn,
    /// Noon (`12:00 PM`, daytime `27000.0` ticks).
    Noon,
    /// Dusk (`7:30 PM`, nighttime `0.0` ticks).
    Dusk,
    /// Midnight (`12:00 AM`, nighttime `16200.0` ticks).
    Midnight,
}

impl JourneyTimePreset {
    /// Ordered array of all 4 Journey Mode clock presets.
    pub const ALL: [Self; 4] = [Self::Dawn, Self::Noon, Self::Dusk, Self::Midnight];

    /// Display label for the button.
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dawn => "Dawn",
            Self::Noon => "Noon",
            Self::Dusk => "Dusk",
            Self::Midnight => "Midnight",
        }
    }

    /// Authentic Terraria clock string.
    #[inline]
    pub const fn clock_label(self) -> &'static str {
        match self {
            Self::Dawn => "4:30 AM",
            Self::Noon => "12:00 PM",
            Self::Dusk => "7:30 PM",
            Self::Midnight => "12:00 AM",
        }
    }

    /// Returns `(is_daytime, time_of_day_ticks)` for this preset.
    #[inline]
    pub const fn terraria_time(self) -> (bool, f32) {
        match self {
            Self::Dawn => (true, 0.0),
            Self::Noon => (true, 27_000.0),
            Self::Dusk => (false, 0.0),
            Self::Midnight => (false, 16_200.0),
        }
    }
}

/// Weather intensity tier mapped from the Journey Mode rain slider (`0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JourneyWeatherKind {
    /// Dry clear skies (`rain < 0.05`).
    Clear,
    /// Light drizzle (`0.05..0.35`).
    Drizzle,
    /// Steady rainfall (`0.35..0.75`).
    Rain,
    /// Heavy monsoon storm (`>= 0.75`).
    Monsoon,
}

impl JourneyWeatherKind {
    /// Classifies a normalized rain intensity (`0.0..=1.0`).
    #[inline]
    pub fn from_rain_strength(rain: f32) -> Self {
        let r = rain.clamp(0.0, 1.0);
        if r < 0.05 {
            Self::Clear
        } else if r < 0.35 {
            Self::Drizzle
        } else if r < 0.75 {
            Self::Rain
        } else {
            Self::Monsoon
        }
    }

    /// Canonical rain intensity for this weather preset.
    #[inline]
    pub const fn rain_strength(self) -> f32 {
        match self {
            Self::Clear => 0.0,
            Self::Drizzle => 0.25,
            Self::Rain => 0.60,
            Self::Monsoon => 1.0,
        }
    }

    /// Human-readable weather label.
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Drizzle => "Drizzle",
            Self::Rain => "Rain",
            Self::Monsoon => "Monsoon",
        }
    }
}

/// Result returned by [`JourneyPowersState::research_item`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResearchResult {
    /// Item ID that was sacrificed for research.
    pub item_id: u16,
    /// Updated cumulative researched count.
    pub total_researched: u32,
    /// Required sacrifice count to unlock infinite duplication.
    pub required: u32,
    /// `true` if this call crossed the unlock threshold for the first time.
    pub newly_unlocked: bool,
    /// `true` if this item is now unlocked in the Duplication menu.
    pub is_unlocked: bool,
}

/// Complete Terraria 1.4.5.0 Journey Mode Powers state and Research/Duplication ledger.
#[derive(Debug, Clone, PartialEq)]
pub struct JourneyPowersState {
    /// Invulnerability / God Mode toggle.
    pub god_mode: bool,
    /// Freezes the world day/night clock.
    pub freeze_time: bool,
    /// Last explicitly applied clock preset.
    pub active_time_preset: Option<JourneyTimePreset>,
    /// Clock rate multiplier (`1.0` normal or `24.0` fast-forward).
    pub time_rate: f32,
    /// Wind speed in `[-1.0, 1.0]` (`< 0` West, `> 0` East).
    pub wind_speed: f32,
    /// Freezes wind speed against natural drift.
    pub freeze_wind: bool,
    /// Rain strength in `[0.0, 1.0]`.
    pub rain_strength: f32,
    /// Freezes weather state against natural transitions.
    pub freeze_rain: bool,
    /// Increases block/wall placement reach (`+10` tiles).
    pub placement_range_boost: bool,
    /// Enemy spawn rate multiplier in `[0.0, 10.0]` (`0.0` disables spawns).
    pub spawn_rate: f32,
    /// Disables Corruption, Crimson, and Hallow biome spread.
    pub disable_infection_spread: bool,
    /// Enemy difficulty factor (`0.5` Journey, `1.0` Classic, `2.0` Expert, `3.0` Master).
    pub difficulty: f32,
    /// Cumulative researched sacrifice counts keyed by `item_id`.
    pub research_counts: BTreeMap<u16, u32>,
}

impl Default for JourneyPowersState {
    fn default() -> Self {
        Self {
            god_mode: false,
            freeze_time: false,
            active_time_preset: None,
            time_rate: 1.0,
            wind_speed: 0.0,
            freeze_wind: false,
            rain_strength: 0.0,
            freeze_rain: false,
            placement_range_boost: false,
            spawn_rate: 1.0,
            disable_infection_spread: false,
            difficulty: 0.5,
            research_counts: BTreeMap::new(),
        }
    }
}

impl JourneyPowersState {
    /// Canonical Journey Mode difficulty presets (`0.5x`, `1.0x`, `2.0x`, `3.0x`).
    pub const DIFFICULTY_PRESETS: [f32; 4] = [0.5, 1.0, 2.0, 3.0];

    /// Creates a fresh Journey Mode Powers state with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the derived weather kind from `self.rain_strength`.
    #[inline]
    pub fn weather_kind(&self) -> JourneyWeatherKind {
        JourneyWeatherKind::from_rain_strength(self.rain_strength)
    }

    /// Returns the difficulty tier label for `self.difficulty`.
    pub fn difficulty_label(&self) -> &'static str {
        if self.difficulty < 0.75 {
            "Journey"
        } else if self.difficulty < 1.5 {
            "Classic"
        } else if self.difficulty < 2.5 {
            "Expert"
        } else {
            "Master"
        }
    }

    /// Returns the authentic Terraria 1.4.5.0 `Sacrifices.tsv` sacrifice count needed to unlock
    /// duplication for `item_id` across the full 6,144-item catalog.
    #[inline]
    pub fn research_required(item_id: u16) -> u32 {
        u32::from(terraria_items::full_catalog::lookup_research_count(item_id))
    }

    /// Sacrifices `count` copies of `item_id` toward Journey Mode Duplication research.
    pub fn research_item(&mut self, item_id: u16, count: u32) -> ResearchResult {
        let required = Self::research_required(item_id);
        let entry = self.research_counts.entry(item_id).or_insert(0);
        let was_unlocked = *entry >= required;
        *entry = entry.saturating_add(count).min(required);
        let total_researched = *entry;
        let is_unlocked = total_researched >= required;
        ResearchResult {
            item_id,
            total_researched,
            required,
            newly_unlocked: !was_unlocked && is_unlocked,
            is_unlocked,
        }
    }

    /// Returns `true` if `item_id` has completed research and can be duplicated infinitely.
    #[inline]
    pub fn is_unlocked(&self, item_id: u16) -> bool {
        self.research_counts.get(&item_id).copied().unwrap_or(0) >= Self::research_required(item_id)
    }

    /// Returns all sorted item IDs currently unlocked for infinite Duplication.
    pub fn duplication_unlocked_ids(&self) -> Vec<u16> {
        self.research_counts
            .iter()
            .filter_map(|(&id, &count)| (count >= Self::research_required(id)).then_some(id))
            .collect()
    }

    /// Applies an interactive [`JourneyPowerAction`] to this state.
    pub fn apply_action(&mut self, action: JourneyPowerAction) {
        match action {
            JourneyPowerAction::ToggleGodMode => self.god_mode = !self.god_mode,
            JourneyPowerAction::ToggleFreezeTime => self.freeze_time = !self.freeze_time,
            JourneyPowerAction::SetTimePreset(preset) => self.active_time_preset = Some(preset),
            JourneyPowerAction::SetTimeRate(rate) => self.time_rate = rate.clamp(1.0, 24.0),
            JourneyPowerAction::SetWindSpeed(speed) => self.wind_speed = speed.clamp(-1.0, 1.0),
            JourneyPowerAction::ToggleFreezeWind => self.freeze_wind = !self.freeze_wind,
            JourneyPowerAction::SetRainStrength(rain) => self.rain_strength = rain.clamp(0.0, 1.0),
            JourneyPowerAction::ToggleFreezeRain => self.freeze_rain = !self.freeze_rain,
            JourneyPowerAction::TogglePlacementRangeBoost => {
                self.placement_range_boost = !self.placement_range_boost;
            }
            JourneyPowerAction::SetSpawnRate(rate) => self.spawn_rate = rate.clamp(0.0, 10.0),
            JourneyPowerAction::ToggleDisableInfectionSpread => {
                self.disable_infection_spread = !self.disable_infection_spread;
            }
            JourneyPowerAction::SetDifficulty(diff) => self.difficulty = diff.clamp(0.5, 3.0),
            JourneyPowerAction::DuplicateItem(_) | JourneyPowerAction::Close => {}
        }
    }
}

/// Interactive click action returned by [`hit_test_journey_powers`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JourneyPowerAction {
    /// Toggle God Mode invulnerability.
    ToggleGodMode,
    /// Toggle Freeze Time.
    ToggleFreezeTime,
    /// Jump clock to Dawn, Noon, Dusk, or Midnight.
    SetTimePreset(JourneyTimePreset),
    /// Switch time progression multiplier (`1.0` or `24.0`).
    SetTimeRate(f32),
    /// Set wind speed in `[-1.0, 1.0]`.
    SetWindSpeed(f32),
    /// Toggle Freeze Wind.
    ToggleFreezeWind,
    /// Set rain strength in `[0.0, 1.0]`.
    SetRainStrength(f32),
    /// Toggle Freeze Rain.
    ToggleFreezeRain,
    /// Toggle Placement Range Boost.
    TogglePlacementRangeBoost,
    /// Set enemy spawn rate multiplier in `[0.0, 10.0]`.
    SetSpawnRate(f32),
    /// Toggle Disable Infection Spread.
    ToggleDisableInfectionSpread,
    /// Set enemy difficulty (`0.5`, `1.0`, `2.0`, `3.0`, or continuous slider value).
    SetDifficulty(f32),
    /// Duplicate an unlocked item by ID.
    DuplicateItem(u16),
    /// Close the Journey Powers panel.
    Close,
}

/// Computed screen-space geometry for the full Journey Mode Powers panel.
#[derive(Debug, Clone, Copy)]
pub struct JourneyPowersLayout {
    /// Outer panel frame.
    pub panel: UiRect,
    /// Close (`X`) button.
    pub close_button: UiRect,
    /// God Mode toggle button.
    pub god_mode_btn: UiRect,
    /// Placement Range Boost toggle button.
    pub range_boost_btn: UiRect,
    /// Disable Infection Spread toggle button.
    pub infection_btn: UiRect,
    /// Freeze Time toggle button.
    pub freeze_time_btn: UiRect,
    /// Time Rate `1x` button.
    pub time_1x_btn: UiRect,
    /// Time Rate `24x` button.
    pub time_24x_btn: UiRect,
    /// Four time preset buttons (`Dawn`, `Noon`, `Dusk`, `Midnight`).
    pub time_presets: [UiRect; 4],
    /// Wind Speed slider track (`-1.0..=1.0`).
    pub wind_slider: UiRect,
    /// Freeze Wind toggle button.
    pub freeze_wind_btn: UiRect,
    /// Rain Strength slider track (`0.0..=1.0`).
    pub rain_slider: UiRect,
    /// Freeze Rain toggle button.
    pub freeze_rain_btn: UiRect,
    /// Spawn Rate slider track (`0.0..=10.0`).
    pub spawn_slider: UiRect,
    /// Enemy Difficulty slider track (`0.5..=3.0`).
    pub difficulty_slider: UiRect,
    /// Four difficulty preset buttons (`0.5x`, `1x`, `2x`, `3x`).
    pub difficulty_presets: [UiRect; 4],
    /// Duplication shelf origin `(x, y)` for unlocked item buttons.
    pub dup_origin: Vec2,
    /// Duplication slot size in pixels.
    pub dup_slot_size: f32,
    /// Duplication slot spacing in pixels.
    pub dup_slot_gap: f32,
    /// Number of duplication slots displayed per row.
    pub dup_cols: usize,
    /// Effective UI scale.
    pub scale: f32,
}

impl JourneyPowersLayout {
    /// Computes screen-space layout for the Journey Mode Powers panel.
    pub fn compute(viewport: Vec2, ui_scale: f32) -> Self {
        let scale = clamp_ui_scale(ui_scale);
        let w = (430.0 * scale).min((viewport.x - 24.0).max(320.0));
        let h = (488.0 * scale).min((viewport.y - 24.0).max(360.0));
        let x = (18.0 * scale).min((viewport.x - w).max(8.0));
        let y = (74.0 * scale).min((viewport.y - h - 8.0).max(8.0));
        let pad = 12.0 * scale;
        let inner_w = w - pad * 2.0;
        let close_sz = 22.0 * scale;

        // Row 1: Personal power toggles (God Mode, Reach, Spread)
        let row1_y = y + 38.0 * scale;
        let gap = 6.0 * scale;
        let third_w = (inner_w - gap * 2.0) / 3.0;
        let btn_h = 26.0 * scale;
        let god_mode_btn = UiRect::new(x + pad, row1_y, third_w, btn_h);
        let range_boost_btn = UiRect::new(x + pad + third_w + gap, row1_y, third_w, btn_h);
        let infection_btn = UiRect::new(x + pad + (third_w + gap) * 2.0, row1_y, third_w, btn_h);

        // Row 2: Time Freeze + 1x / 24x
        let row2_y = row1_y + btn_h + 18.0 * scale;
        let freeze_w = (inner_w * 0.46).floor();
        let rate_w = ((inner_w - freeze_w - gap * 2.0) * 0.5).floor();
        let freeze_time_btn = UiRect::new(x + pad, row2_y, freeze_w, btn_h);
        let time_1x_btn = UiRect::new(x + pad + freeze_w + gap, row2_y, rate_w, btn_h);
        let time_24x_btn = UiRect::new(
            x + pad + freeze_w + gap * 2.0 + rate_w,
            row2_y,
            rate_w,
            btn_h,
        );

        // Row 3: 4 Time Presets
        let row3_y = row2_y + btn_h + 6.0 * scale;
        let quarter_w = (inner_w - gap * 3.0) / 4.0;
        let time_presets = [
            UiRect::new(x + pad, row3_y, quarter_w, btn_h),
            UiRect::new(x + pad + (quarter_w + gap), row3_y, quarter_w, btn_h),
            UiRect::new(x + pad + (quarter_w + gap) * 2.0, row3_y, quarter_w, btn_h),
            UiRect::new(x + pad + (quarter_w + gap) * 3.0, row3_y, quarter_w, btn_h),
        ];

        // Weather sliders (Wind + Rain) with Freeze buttons on right
        let slider_h = 18.0 * scale;
        let freeze_side_w = 88.0 * scale;
        let weather_slider_w = (inner_w - freeze_side_w - gap).max(120.0);

        let wind_y = row3_y + btn_h + 26.0 * scale;
        let wind_slider = UiRect::new(x + pad, wind_y, weather_slider_w, slider_h);
        let freeze_wind_btn = UiRect::new(
            x + pad + weather_slider_w + gap,
            wind_y - 3.0 * scale,
            freeze_side_w,
            24.0 * scale,
        );

        let rain_y = wind_y + 38.0 * scale;
        let rain_slider = UiRect::new(x + pad, rain_y, weather_slider_w, slider_h);
        let freeze_rain_btn = UiRect::new(
            x + pad + weather_slider_w + gap,
            rain_y - 3.0 * scale,
            freeze_side_w,
            24.0 * scale,
        );

        // Enemy Spawn Rate slider
        let spawn_y = rain_y + 38.0 * scale;
        let spawn_slider = UiRect::new(x + pad, spawn_y, inner_w, slider_h);

        // Enemy Difficulty slider + 4 preset buttons
        let diff_y = spawn_y + 38.0 * scale;
        let difficulty_slider = UiRect::new(x + pad, diff_y, inner_w, slider_h);
        let diff_btn_y = diff_y + slider_h + 6.0 * scale;
        let difficulty_presets = [
            UiRect::new(x + pad, diff_btn_y, quarter_w, 22.0 * scale),
            UiRect::new(
                x + pad + (quarter_w + gap),
                diff_btn_y,
                quarter_w,
                22.0 * scale,
            ),
            UiRect::new(
                x + pad + (quarter_w + gap) * 2.0,
                diff_btn_y,
                quarter_w,
                22.0 * scale,
            ),
            UiRect::new(
                x + pad + (quarter_w + gap) * 3.0,
                diff_btn_y,
                quarter_w,
                22.0 * scale,
            ),
        ];

        // Duplication unlocked item shelf
        let dup_y = diff_btn_y + 42.0 * scale;
        let dup_slot_size = 34.0 * scale;
        let dup_slot_gap = 6.0 * scale;
        let dup_cols = ((inner_w + dup_slot_gap) / (dup_slot_size + dup_slot_gap))
            .floor()
            .max(1.0) as usize;

        Self {
            panel: UiRect::new(x, y, w, h),
            close_button: UiRect::new(
                x + w - close_sz - 8.0 * scale,
                y + 8.0 * scale,
                close_sz,
                close_sz,
            ),
            god_mode_btn,
            range_boost_btn,
            infection_btn,
            freeze_time_btn,
            time_1x_btn,
            time_24x_btn,
            time_presets,
            wind_slider,
            freeze_wind_btn,
            rain_slider,
            freeze_rain_btn,
            spawn_slider,
            difficulty_slider,
            difficulty_presets,
            dup_origin: Vec2::new(x + pad, dup_y),
            dup_slot_size,
            dup_slot_gap,
            dup_cols,
            scale,
        }
    }

    /// Screen-space rectangle for duplication slot `index`.
    #[inline]
    pub fn duplication_slot_rect(&self, index: usize) -> UiRect {
        let col = index % self.dup_cols.max(1);
        let row = index / self.dup_cols.max(1);
        UiRect::new(
            self.dup_origin.x + col as f32 * (self.dup_slot_size + self.dup_slot_gap),
            self.dup_origin.y + row as f32 * (self.dup_slot_size + self.dup_slot_gap),
            self.dup_slot_size,
            self.dup_slot_size,
        )
    }
}

/// Hit-tests a mouse click on the Journey Mode Powers panel and returns the triggered action.
pub fn hit_test_journey_powers(
    state: &JourneyPowersState,
    click: Vec2,
    viewport: Vec2,
    ui_scale: f32,
) -> Option<JourneyPowerAction> {
    let layout = JourneyPowersLayout::compute(viewport, ui_scale);
    if !layout.panel.contains(click) {
        return None;
    }
    if layout.close_button.contains(click) {
        return Some(JourneyPowerAction::Close);
    }
    if layout.god_mode_btn.contains(click) {
        return Some(JourneyPowerAction::ToggleGodMode);
    }
    if layout.range_boost_btn.contains(click) {
        return Some(JourneyPowerAction::TogglePlacementRangeBoost);
    }
    if layout.infection_btn.contains(click) {
        return Some(JourneyPowerAction::ToggleDisableInfectionSpread);
    }
    if layout.freeze_time_btn.contains(click) {
        return Some(JourneyPowerAction::ToggleFreezeTime);
    }
    if layout.time_1x_btn.contains(click) {
        return Some(JourneyPowerAction::SetTimeRate(1.0));
    }
    if layout.time_24x_btn.contains(click) {
        return Some(JourneyPowerAction::SetTimeRate(24.0));
    }
    for (idx, rect) in layout.time_presets.iter().enumerate() {
        if rect.contains(click) {
            return Some(JourneyPowerAction::SetTimePreset(
                JourneyTimePreset::ALL[idx],
            ));
        }
    }
    if layout.freeze_wind_btn.contains(click) {
        return Some(JourneyPowerAction::ToggleFreezeWind);
    }
    if layout.wind_slider.contains(click) {
        let t = ((click.x - layout.wind_slider.x) / layout.wind_slider.w.max(1.0)).clamp(0.0, 1.0);
        return Some(JourneyPowerAction::SetWindSpeed(t * 2.0 - 1.0));
    }
    if layout.freeze_rain_btn.contains(click) {
        return Some(JourneyPowerAction::ToggleFreezeRain);
    }
    if layout.rain_slider.contains(click) {
        let t = ((click.x - layout.rain_slider.x) / layout.rain_slider.w.max(1.0)).clamp(0.0, 1.0);
        return Some(JourneyPowerAction::SetRainStrength(t));
    }
    if layout.spawn_slider.contains(click) {
        let t =
            ((click.x - layout.spawn_slider.x) / layout.spawn_slider.w.max(1.0)).clamp(0.0, 1.0);
        return Some(JourneyPowerAction::SetSpawnRate(t * 10.0));
    }
    if layout.difficulty_slider.contains(click) {
        let t = ((click.x - layout.difficulty_slider.x) / layout.difficulty_slider.w.max(1.0))
            .clamp(0.0, 1.0);
        return Some(JourneyPowerAction::SetDifficulty(0.5 + t * 2.5));
    }
    for (idx, rect) in layout.difficulty_presets.iter().enumerate() {
        if rect.contains(click) {
            return Some(JourneyPowerAction::SetDifficulty(
                JourneyPowersState::DIFFICULTY_PRESETS[idx],
            ));
        }
    }
    let unlocked = state.duplication_unlocked_ids();
    let max_slots = layout.dup_cols * 2;
    for (idx, &item_id) in unlocked.iter().take(max_slots).enumerate() {
        if layout.duplication_slot_rect(idx).contains(click) {
            return Some(JourneyPowerAction::DuplicateItem(item_id));
        }
    }
    None
}

// ============================================================================
// 4. Achievements (115 Terraria 1.4.5.0 Milestones) & Emotes Tracker
// ============================================================================

/// Total number of authentic Terraria milestone achievements tracked in [`ACHIEVEMENT_CATALOG`].
pub const TERRARIA_ACHIEVEMENT_COUNT: usize = 115;

/// Terraria achievement classification categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AchievementCategory {
    /// Boss and notable enemy defeats.
    Slayer,
    /// Crafting, equipment, and treasure milestones.
    Collector,
    /// World exploration, biomes, and town NPCs.
    Explorer,
    /// Events, Angler quests, and special challenges.
    Challenger,
}

impl AchievementCategory {
    /// Ordered array of all 4 Terraria achievement categories.
    pub const ALL: [Self; 4] = [
        Self::Slayer,
        Self::Collector,
        Self::Explorer,
        Self::Challenger,
    ];

    /// Display label.
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Slayer => "Slayer",
            Self::Collector => "Collector",
            Self::Explorer => "Explorer",
            Self::Challenger => "Challenger",
        }
    }

    /// Accent color used on badges and toast frames.
    #[inline]
    pub const fn accent_color(self) -> [f32; 4] {
        match self {
            Self::Slayer => [0.92, 0.30, 0.28, 1.0],
            Self::Collector => [0.95, 0.78, 0.25, 1.0],
            Self::Explorer => [0.32, 0.82, 0.56, 1.0],
            Self::Challenger => [0.64, 0.48, 0.96, 1.0],
        }
    }
}

/// Filter options for the Achievements tracker panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AchievementFilter {
    /// Show all 115 achievements.
    #[default]
    All,
    /// Show only unlocked achievements.
    Unlocked,
    /// Show only Slayer achievements.
    Slayer,
    /// Show only Collector achievements.
    Collector,
    /// Show only Explorer achievements.
    Explorer,
    /// Show only Challenger achievements.
    Challenger,
}

impl AchievementFilter {
    /// Ordered tab list for the Achievements panel.
    pub const ALL_TABS: [Self; 6] = [
        Self::All,
        Self::Unlocked,
        Self::Slayer,
        Self::Collector,
        Self::Explorer,
        Self::Challenger,
    ];

    /// Short tab label.
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Unlocked => "Done",
            Self::Slayer => "Slayer",
            Self::Collector => "Collector",
            Self::Explorer => "Explorer",
            Self::Challenger => "Challenger",
        }
    }
}

/// Static definition of a single Terraria milestone achievement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AchievementDef {
    /// Canonical internal identifier (e.g. `"TIMBER"`, `"EYE_ON_YOU"`).
    pub id: &'static str,
    /// Authentic Terraria achievement title.
    pub name: &'static str,
    /// Authentic Terraria milestone description.
    pub description: &'static str,
    /// Category badge (`Slayer`, `Collector`, `Explorer`, or `Challenger`).
    pub category: AchievementCategory,
}

const fn ach(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: AchievementCategory,
) -> AchievementDef {
    AchievementDef {
        id,
        name,
        description,
        category,
    }
}

/// Complete catalog of 115 authentic Terraria milestone achievements.
pub const ACHIEVEMENT_CATALOG: [AchievementDef; TERRARIA_ACHIEVEMENT_COUNT] = [
    ach(
        "TIMBER",
        "Timber!!",
        "Chop down your first tree.",
        AchievementCategory::Collector,
    ),
    ach(
        "NO_HOBO",
        "No Hobo",
        "Build a house suitable enough for your first town NPC to move into.",
        AchievementCategory::Explorer,
    ),
    ach(
        "STOP_HAMMER_TIME",
        "Stop! Hammer Time!",
        "Obtain your first hammer via crafting or otherwise.",
        AchievementCategory::Collector,
    ),
    ach(
        "OOO_SHINY",
        "Ooo! Shiny!",
        "Mine your first nugget of ore with a pickaxe.",
        AchievementCategory::Explorer,
    ),
    ach(
        "HEART_BREAKER",
        "Heart Breaker",
        "Discover and smash your first heart crystal underground.",
        AchievementCategory::Explorer,
    ),
    ach(
        "HEAVY_METAL",
        "Heavy Metal",
        "Obtain an anvil made from iron or lead.",
        AchievementCategory::Collector,
    ),
    ach(
        "I_AM_LOOT",
        "I Am Loot!",
        "Discover a golden chest underground and take a peek at its contents.",
        AchievementCategory::Explorer,
    ),
    ach(
        "STAR_POWER",
        "Star Power",
        "Craft a mana crystal out of fallen stars, and consume it.",
        AchievementCategory::Collector,
    ),
    ach(
        "HOLD_ON_TIGHT",
        "Hold on Tight!",
        "Equip your first grappling hook.",
        AchievementCategory::Collector,
    ),
    ach(
        "EYE_ON_YOU",
        "Eye on You",
        "Defeat the Eye of Cthulhu, an ocular menace who only appears at night.",
        AchievementCategory::Slayer,
    ),
    ach(
        "SMASHING_POPPET",
        "Smashing, Poppet!",
        "Using explosives or your trusty hammer, smash a Shadow Orb or Crimson Heart.",
        AchievementCategory::Explorer,
    ),
    ach(
        "WORM_FODDER",
        "Worm Fodder",
        "Defeat the Eater of Worlds, a massive worm who dwells in the corruption.",
        AchievementCategory::Slayer,
    ),
    ach(
        "MASTERMIND",
        "Mastermind",
        "Defeat the Brain of Cthulhu, an enormous demon brain haunting the crimson.",
        AchievementCategory::Slayer,
    ),
    ach(
        "WHERES_MY_HONEY",
        "Where's My Honey?",
        "Discover a large bee's hive deep in the jungle.",
        AchievementCategory::Explorer,
    ),
    ach(
        "STING_OPERATION",
        "Sting Operation",
        "Defeat the Queen Bee, the matriarch of the jungle hives.",
        AchievementCategory::Slayer,
    ),
    ach(
        "BONED",
        "Boned",
        "Defeat Skeletron, the cursed guardian of the dungeon.",
        AchievementCategory::Slayer,
    ),
    ach(
        "DUNGEON_HEIST",
        "Dungeon Heist",
        "Steal a key from the dungeon's undead denizens and unlock a golden chest.",
        AchievementCategory::Explorer,
    ),
    ach(
        "ITS_GETTING_HOT_IN_HERE",
        "It's Getting Hot in Here",
        "Spelunk deep enough to reach the molten underworld.",
        AchievementCategory::Explorer,
    ),
    ach(
        "MINER_FOR_FIRE",
        "Miner for Fire",
        "Craft a molten pickaxe using the hottest of materials.",
        AchievementCategory::Collector,
    ),
    ach(
        "STILL_HUNGRY",
        "Still Hungry",
        "Defeat the Wall of Flesh, the master and core of the world.",
        AchievementCategory::Slayer,
    ),
    ach(
        "ITS_HARD",
        "It's Hard!",
        "Unleash the ancient spirits of light and darkness across your world.",
        AchievementCategory::Explorer,
    ),
    ach(
        "BEGONE_EVIL",
        "Begone, Evil!",
        "Smash a demon or crimson altar with a powerful, holy hammer.",
        AchievementCategory::Explorer,
    ),
    ach(
        "EXTRA_SHINY",
        "Extra Shiny!",
        "Mine a powerful ore that has been newly blessed upon your world.",
        AchievementCategory::Explorer,
    ),
    ach(
        "HEAD_IN_THE_CLOUDS",
        "Head in the Clouds",
        "Equip a pair of Wings.",
        AchievementCategory::Collector,
    ),
    ach(
        "LIKE_A_BOSS",
        "Like a Boss",
        "Obtain a boss-summoning item.",
        AchievementCategory::Collector,
    ),
    ach(
        "BUCKETS_OF_BOLTS",
        "Buckets of Bolts",
        "Defeat the Twins, the Destroyer, and Skeletron Prime.",
        AchievementCategory::Slayer,
    ),
    ach(
        "DRAX_ATTAX",
        "Drax Attax",
        "Craft a drax or pickaxe axe using hallowed bars and mechanical souls.",
        AchievementCategory::Collector,
    ),
    ach(
        "PHOTOSYNTHESIS",
        "Photosynthesis",
        "Mine chlorophyte, an organic ore found deep among jungle flora.",
        AchievementCategory::Explorer,
    ),
    ach(
        "GET_A_LIFE",
        "Get a Life",
        "Consume a life fruit growing in the subterranean jungle.",
        AchievementCategory::Collector,
    ),
    ach(
        "THE_GREAT_SOUTHERN_PLANTKILL",
        "The Great Southern Plantkill",
        "Defeat Plantera, the overgrown monstrosity of the jungle's depths.",
        AchievementCategory::Slayer,
    ),
    ach(
        "TEMPLE_RAIDER",
        "Temple Raider",
        "Breach the impenetrable walls of the jungle temple.",
        AchievementCategory::Explorer,
    ),
    ach(
        "LIHZAHRDIAN_IDOL",
        "Lihzahrdian Idol",
        "Defeat Golem, the stone-faced warrior of the lihzahrd tribe.",
        AchievementCategory::Slayer,
    ),
    ach(
        "ROBBING_THE_GRAVE",
        "Robbing the Grave",
        "Obtain a rare treasure from a monster in the post-Plantera dungeon.",
        AchievementCategory::Explorer,
    ),
    ach(
        "BIG_BOOTY",
        "Big Booty",
        "Unlock one of the dungeon's mysterious biome chests.",
        AchievementCategory::Explorer,
    ),
    ach(
        "FISH_OUT_OF_WATER",
        "Fish Out of Water",
        "Defeat Duke Fishron, mutant terror of the sea.",
        AchievementCategory::Slayer,
    ),
    ach(
        "OBSESSIVE_DEVOTION",
        "Obsessive Devotion",
        "Defeat the Ancient Cultist, fanatical leader of the dungeon coven.",
        AchievementCategory::Slayer,
    ),
    ach(
        "STAR_DESTROYER",
        "Star Destroyer",
        "Defeat the four celestial towers of the moon.",
        AchievementCategory::Slayer,
    ),
    ach(
        "CHAMPION_OF_TERRARIA",
        "Champion of Terraria",
        "Defeat the Moon Lord.",
        AchievementCategory::Slayer,
    ),
    ach(
        "BLOODBATH",
        "Bloodbath",
        "Survive a blood moon, a nocturnal event where the rivers run red.",
        AchievementCategory::Challenger,
    ),
    ach(
        "SLIPPERY_SHINOBI",
        "Slippery Shinobi",
        "Defeat King Slime, the lord of all things slimy.",
        AchievementCategory::Slayer,
    ),
    ach(
        "GOBLIN_PUNTER",
        "Goblin Punter",
        "Triumph over a goblin invasion.",
        AchievementCategory::Slayer,
    ),
    ach(
        "WALK_THE_PLANK",
        "Walk the Plank",
        "Triumph over a pirate invasion.",
        AchievementCategory::Slayer,
    ),
    ach(
        "KILL_THE_SUN",
        "Kill the Sun",
        "Survive a solar eclipse, a day darker than night.",
        AchievementCategory::Challenger,
    ),
    ach(
        "DO_YOU_WANT_TO_SLAY_A_SNOWMAN",
        "Do You Want to Slay a Snowman?",
        "Triumph over the frost legion.",
        AchievementCategory::Slayer,
    ),
    ach(
        "TIN_FOIL_HATTER",
        "Tin-Foil Hatter",
        "Triumph over a martian invasion.",
        AchievementCategory::Slayer,
    ),
    ach(
        "BALEFUL_HARVEST",
        "Baleful Harvest",
        "Reach the 15th wave of a pumpkin moon.",
        AchievementCategory::Challenger,
    ),
    ach(
        "ICE_SCREAM",
        "Ice Scream",
        "Reach the 15th wave of a frost moon.",
        AchievementCategory::Challenger,
    ),
    ach(
        "STICKY_SITUATION",
        "Sticky Situation",
        "Survive the slime rain, where gelatinous organisms fall from the sky.",
        AchievementCategory::Challenger,
    ),
    ach(
        "REAL_ESTATE_AGENT",
        "Real Estate Agent",
        "Have all possible town NPCs living in your world.",
        AchievementCategory::Explorer,
    ),
    ach(
        "NOT_THE_BEES",
        "Not the Bees!",
        "Fire a Bee Gun while wearing a full set of Bee Armor.",
        AchievementCategory::Challenger,
    ),
    ach(
        "JEEPERS_CREEPERS",
        "Jeepers Creepers",
        "Stumble into a spider cavern in the underground.",
        AchievementCategory::Explorer,
    ),
    ach(
        "FUNKYTOWN",
        "Funkytown",
        "Build or encounter a glowing mushroom field above the surface.",
        AchievementCategory::Explorer,
    ),
    ach(
        "INTO_ORBIT",
        "Into Orbit",
        "You can only go down from here! Reach the top of the world.",
        AchievementCategory::Explorer,
    ),
    ach(
        "ROCK_BOTTOM",
        "Rock Bottom",
        "The only way is up! Reach the very bottom of the world.",
        AchievementCategory::Explorer,
    ),
    ach(
        "MECHA_MAYHEM",
        "Mecha Mayhem",
        "Defeat the Twins, Destroyer, and Skeletron Prime simultaneously.",
        AchievementCategory::Challenger,
    ),
    ach(
        "GELATIN_WORLD_TOUR",
        "Gelatin World Tour",
        "Defeat every type of slime there is!",
        AchievementCategory::Slayer,
    ),
    ach(
        "FASHION_STATEMENT",
        "Fashion Statement",
        "Equip armor or vanity clothing in all three social slots.",
        AchievementCategory::Collector,
    ),
    ach(
        "VEHICULAR_MANSLAUGHTER",
        "Vehicular Manslaughter",
        "Defeat an enemy by running it over with a minecart.",
        AchievementCategory::Challenger,
    ),
    ach(
        "BULLDOZER",
        "Bulldozer",
        "Destroy a total of 10,000 tiles.",
        AchievementCategory::Challenger,
    ),
    ach(
        "THERE_ARE_SOME_WHO_CALL_HIM",
        "There are Some Who Call Him...",
        "Kill Tim.",
        AchievementCategory::Slayer,
    ),
    ach(
        "DECEIVER_OF_FOOLS",
        "Deceiver of Fools",
        "Kill a nymph.",
        AchievementCategory::Slayer,
    ),
    ach(
        "SWORD_OF_THE_HERO",
        "Sword of the Hero",
        "Obtain a Terra Blade, forged from blades of light and darkness.",
        AchievementCategory::Collector,
    ),
    ach(
        "LUCKY_BREAK",
        "Lucky Break",
        "Survive a long fall with just a sliver of health remaining.",
        AchievementCategory::Challenger,
    ),
    ach(
        "THROWING_LINES",
        "Throwing Lines",
        "Throw a yoyo.",
        AchievementCategory::Challenger,
    ),
    ach(
        "DYE_HARD",
        "Dye Hard",
        "Equip a dye in every possible dye slot.",
        AchievementCategory::Collector,
    ),
    ach(
        "SICK_THROW",
        "Sick Throw",
        "Obtain the Terrarian.",
        AchievementCategory::Collector,
    ),
    ach(
        "THE_FREQUENT_FLYER",
        "The Frequent Flyer",
        "Spend over 1 gold being treated by the nurse.",
        AchievementCategory::Challenger,
    ),
    ach(
        "THE_CAVALRY",
        "The Cavalry",
        "Equip a mount.",
        AchievementCategory::Collector,
    ),
    ach(
        "COMPLETELY_AWESOME",
        "Completely Awesome",
        "Obtain a minishark.",
        AchievementCategory::Collector,
    ),
    ach(
        "TIL_DEATH",
        "Til Death...",
        "Kill the groom.",
        AchievementCategory::Slayer,
    ),
    ach(
        "ARCHAEOLOGIST",
        "Archaeologist",
        "Kill Doctor Bones.",
        AchievementCategory::Slayer,
    ),
    ach(
        "PRETTY_IN_PINK",
        "Pretty in Pink",
        "Kill pinky.",
        AchievementCategory::Slayer,
    ),
    ach(
        "RAINBOW_ROAD",
        "Rainbow Road",
        "Fire a rainbow gun while riding on a unicorn.",
        AchievementCategory::Challenger,
    ),
    ach(
        "MARATHON_MEDALIST",
        "Marathon Medalist",
        "Travel a total of 26.2 miles on foot.",
        AchievementCategory::Explorer,
    ),
    ach(
        "SERVANT_IN_TRAINING",
        "Servant-in-Training",
        "Complete your 1st quest for the angler.",
        AchievementCategory::Challenger,
    ),
    ach(
        "GOOD_LITTLE_SLAVE",
        "Good Little Slave",
        "Complete your 10th quest for the angler.",
        AchievementCategory::Challenger,
    ),
    ach(
        "TROUT_MONKEY",
        "Trout Monkey",
        "Complete your 25th quest for the angler.",
        AchievementCategory::Challenger,
    ),
    ach(
        "FAST_AND_FISHIOUS",
        "Fast and Fishious",
        "Complete your 50th quest for the angler.",
        AchievementCategory::Challenger,
    ),
    ach(
        "SUPREME_HELPER_MINION",
        "Supreme Helper Minion!",
        "Complete a grand total of 200 quests for the angler!",
        AchievementCategory::Challenger,
    ),
    ach(
        "TOPPED_OFF",
        "Topped Off",
        "Attain maximum health and mana possible without accessories or buffs.",
        AchievementCategory::Collector,
    ),
    ach(
        "SLAYER_OF_WORLDS",
        "Slayer of Worlds",
        "Defeat every boss in Terraria.",
        AchievementCategory::Slayer,
    ),
    ach(
        "YOU_CAN_DO_IT",
        "You Can Do It!",
        "Survive your character's first full night.",
        AchievementCategory::Explorer,
    ),
    ach(
        "MATCHING_ATTIRE",
        "Matching Attire",
        "Equip armor in all three armor slots: head, chest, and feet.",
        AchievementCategory::Collector,
    ),
    ach(
        "BENCHED",
        "Benched",
        "Craft your first work bench.",
        AchievementCategory::Collector,
    ),
    ach(
        "FAE_FLAYER",
        "Fae Flayer",
        "Defeat the Empress of Light.",
        AchievementCategory::Slayer,
    ),
    ach(
        "JUST_DESSERTS",
        "Just Desserts",
        "Defeat Queen Slime, sovereign of all that jiggles.",
        AchievementCategory::Slayer,
    ),
    ach(
        "DONT_DREAD_ON_ME",
        "Don't Dread on Me",
        "Defeat the Dreadnautilus beneath the sanguine seas.",
        AchievementCategory::Slayer,
    ),
    ach(
        "HERO_OF_ETHERIA",
        "Hero of Etheria",
        "Repel the strongest forces of the Old One's Army.",
        AchievementCategory::Slayer,
    ),
    ach(
        "INFINITY_PLUS_ONE_SWORD",
        "Infinity +1 Sword",
        "Obtain the Zenith, the culmination of a journey forged into the ultimate sword.",
        AchievementCategory::Collector,
    ),
    ach(
        "BOOTS_OF_THE_HERO",
        "Boots of the Hero",
        "Obtain the Terraspark Boots, forged from the finest boots of fire and ice.",
        AchievementCategory::Collector,
    ),
    ach(
        "A_RATHER_BLUSTERY_DAY",
        "A Rather Blustery Day",
        "Fly a kite on a windy day.",
        AchievementCategory::Explorer,
    ),
    ach(
        "QUIET_NEIGHBORHOOD",
        "Quiet Neighborhood",
        "Enter a misty graveyard filled with the surly dead.",
        AchievementCategory::Explorer,
    ),
    ach(
        "HOT_REELS",
        "Hot Reels!",
        "Drop a lure in a pool of lava for a pre-fried haul!",
        AchievementCategory::Explorer,
    ),
    ach(
        "HELIOPHOBIA",
        "Heliophobia",
        "Trick a gnome into turning into stone!",
        AchievementCategory::Challenger,
    ),
    ach(
        "LEADING_LANDLORD",
        "Leading Landlord",
        "Meet with a tenant who is as happy as they possibly can be!",
        AchievementCategory::Explorer,
    ),
    ach(
        "FEELING_PETTY",
        "Feeling Petty",
        "Deliver headpats to the town pet.",
        AchievementCategory::Explorer,
    ),
    ach(
        "HEY_LISTEN",
        "Hey! Listen!",
        "Encounter a fairy.",
        AchievementCategory::Explorer,
    ),
    ach(
        "JOLLY_JAMBOREE",
        "Jolly Jamboree",
        "Throw a party in your town!",
        AchievementCategory::Explorer,
    ),
    ach(
        "DEAD_MEN_TELL_NO_TALES",
        "Dead Men Tell No Tales",
        "Open a Dead Man's Chest and face the consequences.",
        AchievementCategory::Challenger,
    ),
    ach(
        "TORCH_GOD",
        "Torch God",
        "Invoke the wrath of the Torch God and survive to earn its blessing.",
        AchievementCategory::Challenger,
    ),
    ach(
        "AN_EYE_FOR_AN_EYE",
        "An Eye For An Eye",
        "Defeat Deerclops, the chilly one-eyed monstrosity.",
        AchievementCategory::Slayer,
    ),
    ach(
        "FEAST_OF_MIDAS",
        "Feast of Midas",
        "Obtain Golden Delight, the highest quality meal.",
        AchievementCategory::Collector,
    ),
    ach(
        "BLACK_MIRROR",
        "Black Mirror",
        "Obtain the Cell Phone. You'll never leave home without it again.",
        AchievementCategory::Collector,
    ),
    ach(
        "ANKHUMULATION_COMPLETE",
        "Ankhumulation Complete",
        "Obtain the Ankh Shield, protection from unpleasant maladies.",
        AchievementCategory::Collector,
    ),
    ach(
        "A_SHIMMER_IN_THE_DARK",
        "A Shimmer In The Dark",
        "Shimmer an item into another item.",
        AchievementCategory::Explorer,
    ),
    ach(
        "UNUSUAL_SURVIVAL_STRATEGIES",
        "Unusual Survival Strategies",
        "Delay death from drowning by drinking water.",
        AchievementCategory::Challenger,
    ),
    ach(
        "THE_GREAT_SLIME_MITOSIS",
        "The Great Slime Mitosis",
        "Find all of the town slimes and have them move in!",
        AchievementCategory::Explorer,
    ),
    ach(
        "AND_GOOD_RIDDANCE",
        "And Good Riddance!",
        "Completely purify all Corruption, Crimson, and Hallow from your world.",
        AchievementCategory::Explorer,
    ),
    ach(
        "TO_INFINITY_AND_BEYOND",
        "To Infinity... and Beyond!",
        "Fly a Kwad Racer into outer space.",
        AchievementCategory::Challenger,
    ),
    ach(
        "A_RARE_REALM",
        "A Rare Realm",
        "Explore one of Terraria's secret world seeds.",
        AchievementCategory::Explorer,
    ),
    ach(
        "IT_CAN_TALK",
        "It Can Talk?!",
        "Build a house in a mushroom biome and have the Truffle move in.",
        AchievementCategory::Explorer,
    ),
    ach(
        "WATCH_YOUR_STEP",
        "Watch Your Step!",
        "Become a victim to a nasty underground trap.",
        AchievementCategory::Challenger,
    ),
    ach(
        "YOU_AND_WHAT_ARMY",
        "You and What Army?",
        "Command nine summoned minions simultaneously.",
        AchievementCategory::Challenger,
    ),
    ach(
        "PRISMANCER",
        "Prismancer",
        "Obtain a rainbow rod.",
        AchievementCategory::Collector,
    ),
    ach(
        "GLORIOUS_GOLDEN_POLE",
        "Glorious Golden Pole",
        "Obtain a golden fishing rod.",
        AchievementCategory::Collector,
    ),
];

/// Timed HUD banner displayed when a player unlocks a Terraria achievement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementToast {
    /// Unlocked achievement ID.
    pub achievement_id: &'static str,
    /// Achievement title.
    pub name: String,
    /// Achievement description.
    pub description: String,
    /// Category accent color selector.
    pub category: AchievementCategory,
    /// Remaining display ticks (at 60 ticks/sec).
    pub remaining_ticks: u16,
    /// Total lifetime ticks for fade envelope calculation.
    pub max_ticks: u16,
}

impl AchievementToast {
    /// Default toast banner duration (`300` ticks = `5.0` seconds at 60 FPS).
    pub const DEFAULT_TICKS: u16 = 300;

    /// Constructs a new HUD toast banner for `def`.
    pub fn from_def(def: &AchievementDef) -> Self {
        Self {
            achievement_id: def.id,
            name: def.name.to_string(),
            description: def.description.to_string(),
            category: def.category,
            remaining_ticks: Self::DEFAULT_TICKS,
            max_ticks: Self::DEFAULT_TICKS,
        }
    }

    /// Advances the toast lifetime by one tick; returns `true` while still visible.
    #[inline]
    pub fn tick(&mut self) -> bool {
        self.remaining_ticks = self.remaining_ticks.saturating_sub(1);
        self.remaining_ticks > 0
    }

    /// Computes smooth fade-in / hold / fade-out opacity in `[0.0, 1.0]`.
    pub fn alpha(&self) -> f32 {
        if self.remaining_ticks == 0 || self.max_ticks == 0 {
            return 0.0;
        }
        let elapsed = self.max_ticks.saturating_sub(self.remaining_ticks);
        if elapsed < 20 {
            elapsed as f32 / 20.0
        } else if self.remaining_ticks < 30 {
            self.remaining_ticks as f32 / 30.0
        } else {
            1.0
        }
    }
}

/// Persistent achievement unlock ledger and timed HUD toast queue.
#[derive(Debug, Clone, Default)]
pub struct AchievementTracker {
    unlocked: BTreeSet<String>,
    active_toast: Option<AchievementToast>,
    toast_queue: VecDeque<AchievementToast>,
}

impl AchievementTracker {
    /// Creates an empty tracker with 0 unlocked achievements.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the complete 115-entry Terraria achievement catalog.
    #[inline]
    pub const fn catalog() -> &'static [AchievementDef; TERRARIA_ACHIEVEMENT_COUNT] {
        &ACHIEVEMENT_CATALOG
    }

    /// Finds an achievement definition by canonical ID or exact title (case-insensitive).
    pub fn find(id_or_name: &str) -> Option<&'static AchievementDef> {
        ACHIEVEMENT_CATALOG.iter().find(|def| {
            def.id.eq_ignore_ascii_case(id_or_name) || def.name.eq_ignore_ascii_case(id_or_name)
        })
    }

    /// Unlocks an achievement by ID or title, enqueueing an [`AchievementToast`] on first unlock.
    ///
    /// Returns `true` if the achievement existed and was newly unlocked.
    pub fn unlock(&mut self, id_or_name: &str) -> bool {
        let Some(def) = Self::find(id_or_name) else {
            return false;
        };
        if !self.unlocked.insert(def.id.to_string()) {
            return false;
        }
        let toast = AchievementToast::from_def(def);
        if self.active_toast.is_none() {
            self.active_toast = Some(toast);
        } else {
            self.toast_queue.push_back(toast);
        }
        true
    }

    /// Returns `true` if `id_or_name` has been unlocked.
    pub fn is_unlocked(&self, id_or_name: &str) -> bool {
        Self::find(id_or_name).is_some_and(|def| self.unlocked.contains(def.id))
    }

    /// Total number of unlocked achievements.
    #[inline]
    pub fn unlocked_count(&self) -> usize {
        self.unlocked.len()
    }

    /// Total number of achievements in the catalog (`115`).
    #[inline]
    pub const fn total_count(&self) -> usize {
        TERRARIA_ACHIEVEMENT_COUNT
    }

    /// Overall achievement completion percentage in `[0.0, 100.0]`.
    #[inline]
    pub fn completion_percent(&self) -> f32 {
        (self.unlocked.len() as f32 / TERRARIA_ACHIEVEMENT_COUNT as f32) * 100.0
    }

    /// Returns the currently displayed HUD unlock toast, if any.
    #[inline]
    pub fn active_toast(&self) -> Option<&AchievementToast> {
        self.active_toast.as_ref()
    }

    /// Advances the active toast by one tick, promoting the next queued toast when finished.
    pub fn tick_toasts(&mut self) {
        let expired = self
            .active_toast
            .as_mut()
            .is_some_and(|toast| !toast.tick());
        if expired {
            self.active_toast = self.toast_queue.pop_front();
        }
    }

    /// Returns catalog indices matching `filter`.
    pub fn filtered_indices(&self, filter: AchievementFilter) -> Vec<usize> {
        ACHIEVEMENT_CATALOG
            .iter()
            .enumerate()
            .filter(|(_, def)| match filter {
                AchievementFilter::All => true,
                AchievementFilter::Unlocked => self.unlocked.contains(def.id),
                AchievementFilter::Slayer => def.category == AchievementCategory::Slayer,
                AchievementFilter::Collector => def.category == AchievementCategory::Collector,
                AchievementFilter::Explorer => def.category == AchievementCategory::Explorer,
                AchievementFilter::Challenger => def.category == AchievementCategory::Challenger,
            })
            .map(|(idx, _)| idx)
            .collect()
    }
}

/// 24 core Terraria player/NPC chat-bubble emotes selectable from the Emote Wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EmoteKind {
    Smile,
    Cry,
    Angry,
    Heart,
    Skull,
    Boss,
    Pickaxe,
    Potion,
    Cloud,
    Sun,
    Moon,
    Party,
    ThumbsUp,
    Laugh,
    Sweat,
    Sleep,
    Sword,
    Bow,
    Fishing,
    Money,
    Ghost,
    Slime,
    Star,
    Question,
}

impl EmoteKind {
    /// Complete ordered list of all 24 emotes.
    pub const ALL: [Self; 24] = [
        Self::Smile,
        Self::Cry,
        Self::Angry,
        Self::Heart,
        Self::Skull,
        Self::Boss,
        Self::Pickaxe,
        Self::Potion,
        Self::Cloud,
        Self::Sun,
        Self::Moon,
        Self::Party,
        Self::ThumbsUp,
        Self::Laugh,
        Self::Sweat,
        Self::Sleep,
        Self::Sword,
        Self::Bow,
        Self::Fishing,
        Self::Money,
        Self::Ghost,
        Self::Slime,
        Self::Star,
        Self::Question,
    ];

    /// Short display label.
    #[inline]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Smile => "Smile",
            Self::Cry => "Cry",
            Self::Angry => "Angry",
            Self::Heart => "Heart",
            Self::Skull => "Skull",
            Self::Boss => "Boss",
            Self::Pickaxe => "Pickaxe",
            Self::Potion => "Potion",
            Self::Cloud => "Cloud",
            Self::Sun => "Sun",
            Self::Moon => "Moon",
            Self::Party => "Party",
            Self::ThumbsUp => "Good",
            Self::Laugh => "Laugh",
            Self::Sweat => "Sweat",
            Self::Sleep => "Sleep",
            Self::Sword => "Sword",
            Self::Bow => "Bow",
            Self::Fishing => "Fish",
            Self::Money => "Coins",
            Self::Ghost => "Ghost",
            Self::Slime => "Slime",
            Self::Star => "Star",
            Self::Question => "Huh?",
        }
    }

    /// Compact ASCII glyph tag for crisp bitmap UI rendering.
    #[inline]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Smile => ":)",
            Self::Cry => ":'(",
            Self::Angry => ">:(",
            Self::Heart => "<3",
            Self::Skull => "X_X",
            Self::Boss => "BOSS",
            Self::Pickaxe => "PICK",
            Self::Potion => "HP+",
            Self::Cloud => "CLD",
            Self::Sun => "SUN",
            Self::Moon => "MOON",
            Self::Party => "PTY!",
            Self::ThumbsUp => "+1",
            Self::Laugh => ":D",
            Self::Sweat => "';)",
            Self::Sleep => "ZZZ",
            Self::Sword => "SWD",
            Self::Bow => "BOW",
            Self::Fishing => "FSH",
            Self::Money => "GOLD",
            Self::Ghost => "BOO",
            Self::Slime => "SLM",
            Self::Star => "* *",
            Self::Question => "???",
        }
    }

    /// Accent swatch color for this emote button.
    #[inline]
    pub const fn accent_color(self) -> [f32; 4] {
        match self {
            Self::Smile | Self::Laugh | Self::Sun | Self::Star | Self::Money => {
                [0.98, 0.82, 0.25, 1.0]
            }
            Self::Cry | Self::Cloud | Self::Fishing | Self::Slime | Self::Sweat => {
                [0.36, 0.78, 0.98, 1.0]
            }
            Self::Angry | Self::Heart | Self::Boss | Self::Potion => [0.95, 0.30, 0.32, 1.0],
            Self::Skull | Self::Ghost | Self::Moon | Self::Sleep => [0.76, 0.74, 0.92, 1.0],
            Self::Party => [0.96, 0.45, 0.88, 1.0],
            Self::ThumbsUp | Self::Bow => [0.34, 0.88, 0.48, 1.0],
            Self::Pickaxe | Self::Sword => [0.82, 0.84, 0.90, 1.0],
            Self::Question => [0.95, 0.65, 0.28, 1.0],
        }
    }
}

/// View model passed to [`WorldRenderer`] for rendering the Achievements & Emotes panel.
#[derive(Debug, Clone)]
pub struct AchievementsPanelView<'a> {
    /// Whether the Achievements panel is visible.
    pub open: bool,
    /// Borrowed achievement tracker holding unlock state.
    pub tracker: &'a AchievementTracker,
    /// Active filter tab.
    pub filter: AchievementFilter,
    /// Top visible achievement row index.
    pub scroll_offset: usize,
    /// Visible rows per page (defaults to `7`).
    pub visible_rows: usize,
    /// Whether the 24-emote quick wheel is open.
    pub show_emote_wheel: bool,
    /// Currently active/highlighted player emote, if any.
    pub active_emote: Option<EmoteKind>,
}

/// Interactive click action for the Achievements & Emotes UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AchievementsPanelAction {
    /// Player clicked a category filter tab.
    SelectFilter(AchievementFilter),
    /// Player clicked Scroll Up.
    ScrollUp,
    /// Player clicked Scroll Down.
    ScrollDown,
    /// Player clicked the Emotes tab/toggle button.
    ToggleEmoteWheel,
    /// Player selected an emote from the 24-emote wheel.
    SelectEmote(EmoteKind),
    /// Player closed the Achievements panel.
    Close,
}

/// Computed screen-space layout for the Achievements & Emotes overlay.
#[derive(Debug, Clone, Copy)]
pub struct AchievementsPanelLayout {
    /// Main achievements frame.
    pub panel: UiRect,
    /// Close (`X`) button.
    pub close_button: UiRect,
    /// Emote Wheel toggle button.
    pub emote_toggle_btn: UiRect,
    /// Six filter tabs matching [`AchievementFilter::ALL_TABS`].
    pub tabs: [UiRect; 6],
    /// Scrollable achievement list frame.
    pub list_rect: UiRect,
    /// Scroll Up button.
    pub scroll_up: UiRect,
    /// Scroll Down button.
    pub scroll_down: UiRect,
    /// Emote wheel grid panel (6 columns x 4 rows = 24 emotes).
    pub emote_panel: UiRect,
    /// Row height inside the achievements list.
    pub row_height: f32,
    /// Row gap inside the achievements list.
    pub row_gap: f32,
    /// Effective UI scale.
    pub scale: f32,
}

impl AchievementsPanelLayout {
    /// Computes screen-space geometry for the Achievements & Emotes panel.
    pub fn compute(viewport: Vec2, ui_scale: f32) -> Self {
        let scale = clamp_ui_scale(ui_scale);
        let w = (580.0 * scale).min((viewport.x - 24.0).max(400.0));
        let h = (446.0 * scale).min((viewport.y - 24.0).max(320.0));
        let x = ((viewport.x - w) * 0.5).max(12.0);
        let y = ((viewport.y - h) * 0.5).max(12.0);
        let pad = 12.0 * scale;
        let close_sz = 22.0 * scale;
        let inner_w = w - pad * 2.0;

        let tab_y = y + 38.0 * scale;
        let tab_h = 22.0 * scale;
        let gap = 5.0 * scale;
        let tab_w = (inner_w - gap * 5.0) / 6.0;
        let tabs = [
            UiRect::new(x + pad, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + gap), tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + gap) * 2.0, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + gap) * 3.0, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + gap) * 4.0, tab_y, tab_w, tab_h),
            UiRect::new(x + pad + (tab_w + gap) * 5.0, tab_y, tab_w, tab_h),
        ];

        let list_y = tab_y + tab_h + 10.0 * scale;
        let footer_h = 24.0 * scale;
        let list_h = (y + h - list_y - footer_h - 14.0 * scale).max(120.0);
        let footer_y = list_y + list_h + 6.0 * scale;
        let btn_w = 88.0 * scale;

        // Emote wheel anchored below-right or centered cleanly over viewport bottom.
        let emote_w = 342.0 * scale;
        let emote_h = 196.0 * scale;
        let emote_x = ((viewport.x - emote_w) * 0.5).max(12.0);
        let emote_y = (viewport.y - emote_h - 32.0 * scale).max(12.0);

        Self {
            panel: UiRect::new(x, y, w, h),
            close_button: UiRect::new(
                x + w - close_sz - 8.0 * scale,
                y + 8.0 * scale,
                close_sz,
                close_sz,
            ),
            emote_toggle_btn: UiRect::new(
                x + w - close_sz - 96.0 * scale,
                y + 8.0 * scale,
                82.0 * scale,
                close_sz,
            ),
            tabs,
            list_rect: UiRect::new(x + pad, list_y, inner_w, list_h),
            scroll_up: UiRect::new(x + pad, footer_y, btn_w, footer_h),
            scroll_down: UiRect::new(x + w - pad - btn_w, footer_y, btn_w, footer_h),
            emote_panel: UiRect::new(emote_x, emote_y, emote_w, emote_h),
            row_height: 42.0 * scale,
            row_gap: 4.0 * scale,
            scale,
        }
    }

    /// Screen-space rectangle for visible achievement row `row_idx`.
    #[inline]
    pub fn row_rect(&self, row_idx: usize) -> UiRect {
        UiRect::new(
            self.list_rect.x + 4.0 * self.scale,
            self.list_rect.y + 4.0 * self.scale + row_idx as f32 * (self.row_height + self.row_gap),
            self.list_rect.w - 8.0 * self.scale,
            self.row_height,
        )
    }

    /// Screen-space rectangle for emote slot `index` (`0..24`, 6x4 grid).
    #[inline]
    pub fn emote_cell_rect(&self, index: usize) -> UiRect {
        let col = index % 6;
        let row = index / 6;
        let pad = 10.0 * self.scale;
        let gap = 5.0 * self.scale;
        let cell_w = (self.emote_panel.w - pad * 2.0 - gap * 5.0) / 6.0;
        let cell_h = 34.0 * self.scale;
        UiRect::new(
            self.emote_panel.x + pad + col as f32 * (cell_w + gap),
            self.emote_panel.y + 32.0 * self.scale + row as f32 * (cell_h + gap),
            cell_w,
            cell_h,
        )
    }
}

/// Hit-tests a click against the 24-emote quick wheel.
pub fn hit_test_emote_wheel(click: Vec2, viewport: Vec2, ui_scale: f32) -> Option<EmoteKind> {
    let layout = AchievementsPanelLayout::compute(viewport, ui_scale);
    if !layout.emote_panel.contains(click) {
        return None;
    }
    for (idx, &emote) in EmoteKind::ALL.iter().enumerate() {
        if layout.emote_cell_rect(idx).contains(click) {
            return Some(emote);
        }
    }
    None
}

/// Hit-tests a click against the Achievements & Emotes panel.
pub fn hit_test_achievements_panel(
    view: &AchievementsPanelView<'_>,
    click: Vec2,
    viewport: Vec2,
    ui_scale: f32,
) -> Option<AchievementsPanelAction> {
    if view.show_emote_wheel {
        if let Some(emote) = hit_test_emote_wheel(click, viewport, ui_scale) {
            return Some(AchievementsPanelAction::SelectEmote(emote));
        }
    }
    if !view.open {
        return None;
    }
    let layout = AchievementsPanelLayout::compute(viewport, ui_scale);
    if !layout.panel.contains(click) {
        return None;
    }
    if layout.close_button.contains(click) {
        return Some(AchievementsPanelAction::Close);
    }
    if layout.emote_toggle_btn.contains(click) {
        return Some(AchievementsPanelAction::ToggleEmoteWheel);
    }
    for (idx, rect) in layout.tabs.iter().enumerate() {
        if rect.contains(click) {
            return Some(AchievementsPanelAction::SelectFilter(
                AchievementFilter::ALL_TABS[idx],
            ));
        }
    }
    if layout.scroll_up.contains(click) {
        return Some(AchievementsPanelAction::ScrollUp);
    }
    if layout.scroll_down.contains(click) {
        return Some(AchievementsPanelAction::ScrollDown);
    }
    None
}

// ============================================================================
// 5. Fullscreen Map Pylon Pins & Entity Markers
// ============================================================================

/// Visual kind of entity or landmark icon drawn on the fullscreen world map (`M`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapPinKind {
    /// Friendly Town NPC head marker.
    TownNpc,
    /// Active Boss skull icon.
    Boss,
    /// Local player marker.
    LocalPlayer,
    /// Remote multiplayer peer marker.
    RemotePlayer,
    /// World spawn / bed marker.
    SpawnPoint,
    /// Last death tombstone marker.
    DeathMarker,
}

/// Placed Teleportation Pylon pin rendered on the fullscreen map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapPylonPin {
    /// Pylon biome kind (`Forest`, `Jungle`, `Hallow`, ..., `Universal`).
    pub kind: PylonKind,
    /// World tile coordinates of the Pylon.
    pub tile_pos: TilePos,
    /// Label displayed near the Pylon crystal icon.
    pub label: String,
    /// Whether this Pylon currently satisfies biome + NPC activation requirements.
    pub active: bool,
}

impl MapPylonPin {
    /// Creates a new map Pylon pin using the canonical [`PylonKind::name`].
    pub fn new(kind: PylonKind, tile_pos: TilePos, active: bool) -> Self {
        Self {
            kind,
            tile_pos,
            label: kind.name().to_string(),
            active,
        }
    }
}

/// Entity or landmark marker rendered on the fullscreen map.
#[derive(Debug, Clone, PartialEq)]
pub struct MapEntityPin {
    /// Icon category (`TownNpc`, `Boss`, `LocalPlayer`, `RemotePlayer`, etc.).
    pub kind: MapPinKind,
    /// Position in world tile coordinates.
    pub tile_pos: Vec2,
    /// Short name label.
    pub label: String,
    /// Icon tint color (`[r, g, b, a]`).
    pub color: [f32; 4],
}

/// Collection of Pylons and entity markers overlaid onto the fullscreen map (`M`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapOverlayPins {
    /// Placed Pylons eligible for map display and click-to-teleport.
    pub pylons: Vec<MapPylonPin>,
    /// Town NPC, Boss, and Player markers.
    pub entities: Vec<MapEntityPin>,
    /// Optional index into [`Self::pylons`] currently hovered by the cursor.
    pub hovered_pylon: Option<usize>,
}

/// Returns the authentic glowing crystal RGBA color for each of the 9 Terraria Pylons.
#[inline]
pub const fn pylon_biome_color(kind: PylonKind) -> [f32; 4] {
    match kind {
        PylonKind::Forest => [0.28, 0.88, 0.36, 1.0],
        PylonKind::Jungle => [0.46, 0.94, 0.22, 1.0],
        PylonKind::Hallow => [0.94, 0.44, 0.96, 1.0],
        PylonKind::Cavern => [0.88, 0.66, 0.28, 1.0],
        PylonKind::Ocean => [0.22, 0.74, 0.98, 1.0],
        PylonKind::Desert => [0.98, 0.80, 0.30, 1.0],
        PylonKind::Snow => [0.64, 0.92, 1.00, 1.0],
        PylonKind::Mushroom => [0.26, 0.50, 1.00, 1.0],
        PylonKind::Universal => [1.00, 0.96, 0.70, 1.0],
    }
}

/// Default click radius (in screen pixels) for clicking a Pylon pin on the fullscreen map.
pub const MAP_PYLON_HIT_RADIUS_PX: f32 = 16.0;

/// Hit-tests a fullscreen map click against [`MapOverlayPins::pylons`] projected onto `map_rect`
/// (`[x, y, width, height]`) over `world_tiles = (world_width, world_height)`.
///
/// Returns `Some(index)` of the closest Pylon pin within [`MAP_PYLON_HIT_RADIUS_PX`].
pub fn hit_test_map_pylon(
    click_screen_pos: Vec2,
    map_rect: [f32; 4],
    world_tiles: (u32, u32),
    pins: &MapOverlayPins,
) -> Option<usize> {
    if world_tiles.0 == 0 || world_tiles.1 == 0 || map_rect[2] <= 0.0 || map_rect[3] <= 0.0 {
        return None;
    }
    let max_dist_sq = MAP_PYLON_HIT_RADIUS_PX * MAP_PYLON_HIT_RADIUS_PX;
    let world_w = world_tiles.0 as f32;
    let world_h = world_tiles.1 as f32;
    let mut best: Option<(usize, f32)> = None;

    for (idx, pylon) in pins.pylons.iter().enumerate() {
        let px = map_rect[0] + ((pylon.tile_pos.x as f32 + 0.5) / world_w) * map_rect[2];
        let py = map_rect[1] + ((pylon.tile_pos.y as f32 + 0.5) / world_h) * map_rect[3];
        let dist_sq = click_screen_pos.distance_squared(Vec2::new(px, py));
        if dist_sq <= max_dist_sq && best.is_none_or(|(_, d)| dist_sq < d) {
            best = Some((idx, dist_sq));
        }
    }
    best.map(|(idx, _)| idx)
}

/// Hit-tests a fullscreen map click against [`MapOverlayPins::pylons`] using a pan/zoom [`MapView`].
///
/// Matches the exact pan/zoom projection used by [`WorldRenderer`] when drawing fullscreen map pins.
pub fn hit_test_map_pylon_with_view(
    click_screen_pos: Vec2,
    view: &MapView,
    viewport: Vec2,
    pins: &MapOverlayPins,
) -> Option<usize> {
    let max_dist_sq = MAP_PYLON_HIT_RADIUS_PX * MAP_PYLON_HIT_RADIUS_PX;
    let mut best: Option<(usize, f32)> = None;
    for (idx, pylon) in pins.pylons.iter().enumerate() {
        let tile = Vec2::new(pylon.tile_pos.x as f32 + 0.5, pylon.tile_pos.y as f32 + 0.5);
        let screen = view.pixel_at(tile, viewport);
        let dist_sq = click_screen_pos.distance_squared(screen);
        if dist_sq <= max_dist_sq && best.is_none_or(|(_, d)| dist_sq < d) {
            best = Some((idx, dist_sq));
        }
    }
    best.map(|(idx, _)| idx)
}

// ============================================================================
// WorldRenderer Integration (Screen-Space Rendering of All 5 UI Overlays)
// ============================================================================

impl WorldRenderer {
    fn emit_ui_panel_frame(
        &mut self,
        camera: &Camera2D,
        rect: UiRect,
        border_color: [f32; 4],
        bg_color: [f32; 4],
        white_uv: [f32; 4],
    ) {
        self.emit_screen_quad(
            camera,
            Vec2::new(rect.x - 2.0, rect.y - 2.0),
            Vec2::new(rect.w + 4.0, rect.h + 4.0),
            white_uv,
            border_color,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(rect.x, rect.y),
            Vec2::new(rect.w, rect.h),
            white_uv,
            bg_color,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_ui_button(
        &mut self,
        camera: &Camera2D,
        rect: UiRect,
        label: &str,
        text_scale: f32,
        bg_color: [f32; 4],
        text_color: [f32; 4],
        white_uv: [f32; 4],
    ) {
        self.emit_screen_quad(
            camera,
            Vec2::new(rect.x, rect.y),
            Vec2::new(rect.w, rect.h),
            white_uv,
            bg_color,
        );
        let fitted = fit_text(label, text_scale, (rect.w - 8.0).max(8.0));
        let lw = text_pixel_width(&fitted, text_scale);
        let tx = rect.x + (rect.w - lw) * 0.5;
        let ty = rect.y + (rect.h - 7.0 * text_scale) * 0.5;
        self.emit_text(
            camera,
            Vec2::new(tx, ty),
            &fitted,
            text_scale,
            text_color,
            white_uv,
        );
    }

    /// Renders the Guide NPC's Crafting Lookup panel.
    pub(crate) fn emit_guide_lookup_ui(
        &mut self,
        camera: &Camera2D,
        view: &GuideLookupView,
        ui_scale: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_uv: [f32; 4],
    ) {
        if !view.open {
            return;
        }
        let layout = GuideLookupLayout::compute(camera.viewport_size, ui_scale);
        let s = layout.scale;
        self.emit_ui_panel_frame(
            camera,
            layout.panel,
            [0.86, 0.72, 0.26, 0.98],
            [0.08, 0.11, 0.22, 0.96],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(layout.panel.x + 14.0 * s, layout.panel.y + 12.0 * s),
            "Guide Crafting Lookup",
            1.25 * s,
            [1.0, 0.92, 0.42, 1.0],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.close_button,
            "X",
            1.1 * s,
            [0.52, 0.16, 0.18, 0.96],
            [1.0; 4],
            white_uv,
        );

        // Material slot & material name
        self.emit_ui_panel_frame(
            camera,
            layout.material_slot,
            [0.55, 0.72, 0.95, 1.0],
            [0.14, 0.20, 0.36, 0.96],
            white_uv,
        );
        if let Some(item_id) = view.material_item_id {
            if let Some(icon) = self.asset_manager.get_item_atlas_rect(item_id).copied() {
                let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                    layout.material_slot.x + 5.0 * s,
                    layout.material_slot.y + 5.0 * s,
                    layout.material_slot.w - 10.0 * s,
                    layout.material_slot.h - 10.0 * s,
                    icon.width as f32,
                    icon.height as f32,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(ix, iy),
                    Vec2::new(iw, ih),
                    icon.sub_uv(0, 0, icon.width, icon.height, atlas_w, atlas_h),
                    [1.0; 4],
                );
            }
        }
        let info_x = layout.material_slot.x + layout.material_slot.w + 12.0 * s;
        let info_w = layout.panel.x + layout.panel.w - info_x - 14.0 * s;
        let mat_title = if view.material_name.is_empty() {
            "Place a material to inspect recipes".to_string()
        } else {
            format!("Material: {}", view.material_name)
        };
        self.emit_text(
            camera,
            Vec2::new(info_x, layout.material_slot.y + 6.0 * s),
            &fit_text(&mat_title, 1.05 * s, info_w),
            1.05 * s,
            [0.96, 0.98, 1.0, 1.0],
            white_uv,
        );
        let count_line = format!("Matching Recipes: {}", view.recipes.len());
        self.emit_text(
            camera,
            Vec2::new(info_x, layout.material_slot.y + 24.0 * s),
            &count_line,
            0.9 * s,
            [0.74, 0.85, 0.96, 1.0],
            white_uv,
        );

        // Matching recipe rows
        let visible = view.visible_slice();
        if visible.is_empty() {
            self.emit_text(
                camera,
                Vec2::new(
                    layout.list_origin.x + 6.0 * s,
                    layout.list_origin.y + 12.0 * s,
                ),
                "No recipes use this item.",
                1.0 * s,
                [0.75, 0.78, 0.86, 1.0],
                white_uv,
            );
        }
        for (row_idx, entry) in visible.iter().enumerate() {
            let rect = layout.recipe_row(row_idx);
            self.emit_screen_quad(
                camera,
                Vec2::new(rect.x, rect.y),
                Vec2::new(rect.w, rect.h),
                white_uv,
                [0.12, 0.18, 0.30, 0.90],
            );
            if let Some(icon) = self
                .asset_manager
                .get_item_atlas_rect(entry.result_item_id)
                .copied()
            {
                let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                    rect.x + 5.0 * s,
                    rect.y + 5.0 * s,
                    28.0 * s,
                    28.0 * s,
                    icon.width as f32,
                    icon.height as f32,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(ix, iy),
                    Vec2::new(iw, ih),
                    icon.sub_uv(0, 0, icon.width, icon.height, atlas_w, atlas_h),
                    [1.0; 4],
                );
            }
            let text_x = rect.x + 38.0 * s;
            let text_w = (rect.w - 44.0 * s).max(40.0);
            let title = if entry.result_count > 1 {
                format!(
                    "{} x{} [{}]",
                    entry.result_name, entry.result_count, entry.required_station
                )
            } else {
                format!("{} [{}]", entry.result_name, entry.required_station)
            };
            self.emit_text(
                camera,
                Vec2::new(text_x, rect.y + 5.0 * s),
                &fit_text(&title, 0.95 * s, text_w),
                0.95 * s,
                [0.98, 0.96, 0.80, 1.0],
                white_uv,
            );
            self.emit_text(
                camera,
                Vec2::new(text_x, rect.y + 21.0 * s),
                &fit_text(&entry.ingredients, 0.8 * s, text_w),
                0.8 * s,
                [0.76, 0.84, 0.92, 1.0],
                white_uv,
            );
        }

        // Scroll footer
        let can_up = view.scroll_offset > 0;
        let can_down = view.scroll_offset < view.max_scroll();
        self.emit_ui_button(
            camera,
            layout.scroll_up,
            "Scroll Up",
            0.9 * s,
            if can_up {
                [0.20, 0.30, 0.48, 0.96]
            } else {
                [0.12, 0.14, 0.20, 0.90]
            },
            if can_up {
                [1.0; 4]
            } else {
                [0.5, 0.5, 0.55, 1.0]
            },
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.scroll_down,
            "Scroll Down",
            0.9 * s,
            if can_down {
                [0.20, 0.30, 0.48, 0.96]
            } else {
                [0.12, 0.14, 0.20, 0.90]
            },
            if can_down {
                [1.0; 4]
            } else {
                [0.5, 0.5, 0.55, 1.0]
            },
            white_uv,
        );
    }

    /// Renders the in-game Bestiary browser window.
    pub(crate) fn emit_bestiary_browser_ui(
        &mut self,
        camera: &Camera2D,
        view: &BestiaryBrowserView,
        ui_scale: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_uv: [f32; 4],
    ) {
        if !view.open {
            return;
        }
        let layout = BestiaryLayout::compute(camera.viewport_size, ui_scale);
        let s = layout.scale;
        self.emit_ui_panel_frame(
            camera,
            layout.panel,
            [0.44, 0.72, 0.96, 0.98],
            [0.06, 0.09, 0.18, 0.97],
            white_uv,
        );

        let header = format!(
            "Bestiary  {}/{} ({:.1}%)",
            view.unlocked_count(),
            view.total_catalog_entries,
            view.completion_percent()
        );
        self.emit_text(
            camera,
            Vec2::new(layout.panel.x + 14.0 * s, layout.panel.y + 12.0 * s),
            &header,
            1.25 * s,
            [0.95, 0.92, 0.45, 1.0],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.close_button,
            "X",
            1.1 * s,
            [0.54, 0.16, 0.18, 0.96],
            [1.0; 4],
            white_uv,
        );

        // Filter tabs
        for (idx, &tab) in BestiaryFilter::ALL_TABS.iter().enumerate() {
            let active = view.filter == tab;
            self.emit_ui_button(
                camera,
                layout.tabs[idx],
                tab.label(),
                0.9 * s,
                if active {
                    [0.26, 0.44, 0.72, 1.0]
                } else {
                    [0.12, 0.16, 0.28, 0.94]
                },
                if active {
                    [1.0, 0.96, 0.72, 1.0]
                } else {
                    [0.82, 0.88, 0.96, 1.0]
                },
                white_uv,
            );
        }

        // Search box display
        self.emit_screen_quad(
            camera,
            Vec2::new(layout.search_bar.x, layout.search_bar.y),
            Vec2::new(layout.search_bar.w, layout.search_bar.h),
            white_uv,
            [0.10, 0.13, 0.22, 0.96],
        );
        let search_label = if view.search_query.is_empty() {
            "Search: (type to filter by name or biome)".to_string()
        } else {
            format!("Search: {}", view.search_query)
        };
        self.emit_text(
            camera,
            Vec2::new(layout.search_bar.x + 8.0 * s, layout.search_bar.y + 7.0 * s),
            &fit_text(&search_label, 0.9 * s, layout.search_bar.w - 16.0 * s),
            0.9 * s,
            if view.search_query.is_empty() {
                [0.58, 0.66, 0.78, 1.0]
            } else {
                [1.0, 0.96, 0.78, 1.0]
            },
            white_uv,
        );

        // Left list + Right detail panes
        self.emit_screen_quad(
            camera,
            Vec2::new(layout.list_rect.x, layout.list_rect.y),
            Vec2::new(layout.list_rect.w, layout.list_rect.h),
            white_uv,
            [0.09, 0.12, 0.22, 0.92],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(layout.detail_rect.x, layout.detail_rect.y),
            Vec2::new(layout.detail_rect.w, layout.detail_rect.h),
            white_uv,
            [0.09, 0.13, 0.24, 0.94],
        );

        let filtered = view.filtered_indices();
        let max_rows = view.visible_rows.max(1);
        let start = view.scroll_offset.min(filtered.len());
        let end = (start + max_rows).min(filtered.len());
        for (row_idx, &entry_idx) in filtered[start..end].iter().enumerate() {
            let entry = &view.entries[entry_idx];
            let rect = layout.row_rect(row_idx);
            let selected = view.selected_index == Some(entry_idx);
            self.emit_screen_quad(
                camera,
                Vec2::new(rect.x, rect.y),
                Vec2::new(rect.w, rect.h),
                white_uv,
                if selected {
                    [0.24, 0.36, 0.56, 0.98]
                } else {
                    [0.13, 0.18, 0.30, 0.88]
                },
            );
            let tier = entry.unlock_tier();
            let stars = format!(
                "{}{}",
                "*".repeat(usize::from(tier)),
                "-".repeat(usize::from(4u8.saturating_sub(tier)))
            );
            let title = if entry.is_unlocked() {
                entry.name.as_str()
            } else {
                "???"
            };
            self.emit_text(
                camera,
                Vec2::new(rect.x + 8.0 * s, rect.y + 5.0 * s),
                &fit_text(title, 0.95 * s, rect.w - 78.0 * s),
                0.95 * s,
                if entry.is_unlocked() {
                    [0.98, 0.98, 1.0, 1.0]
                } else {
                    [0.55, 0.60, 0.68, 1.0]
                },
                white_uv,
            );
            self.emit_text(
                camera,
                Vec2::new(rect.x + rect.w - 52.0 * s, rect.y + 5.0 * s),
                &stars,
                0.95 * s,
                [1.0, 0.86, 0.28, 1.0],
                white_uv,
            );
            let (bp, denom) = entry.banner_progress();
            let sub = format!("Kills: {}  Banner: {bp}/{denom}", entry.kills);
            self.emit_text(
                camera,
                Vec2::new(rect.x + 8.0 * s, rect.y + 20.0 * s),
                &fit_text(&sub, 0.78 * s, rect.w - 16.0 * s),
                0.78 * s,
                [0.72, 0.82, 0.92, 1.0],
                white_uv,
            );
        }

        // Detail panel
        let dx = layout.detail_rect.x + 12.0 * s;
        let dw = layout.detail_rect.w - 24.0 * s;
        let mut dy = layout.detail_rect.y + 12.0 * s;
        if let Some(entry) = view.selected_entry() {
            if let Some(rect) = self.asset_manager.get_npc_atlas_rect(entry.npc_id).copied() {
                let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                    dx,
                    dy,
                    44.0 * s,
                    44.0 * s,
                    rect.width as f32,
                    rect.height as f32,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(ix, iy),
                    Vec2::new(iw, ih),
                    rect.sub_uv(0, 0, rect.width, rect.height, atlas_w, atlas_h),
                    if entry.is_unlocked() {
                        [1.0; 4]
                    } else {
                        [0.08, 0.08, 0.12, 1.0]
                    },
                );
            }
            let tier = entry.unlock_tier();
            let title = if entry.is_unlocked() {
                entry.name.as_str()
            } else {
                "Unknown Creature"
            };
            self.emit_text(
                camera,
                Vec2::new(dx + 52.0 * s, dy + 6.0 * s),
                &fit_text(title, 1.1 * s, (dw - 52.0 * s).max(40.0)),
                1.1 * s,
                [1.0, 0.94, 0.54, 1.0],
                white_uv,
            );
            self.emit_text(
                camera,
                Vec2::new(dx + 52.0 * s, dy + 24.0 * s),
                &format!("Tier {tier}/4  Kills: {}", entry.kills),
                0.85 * s,
                [0.80, 0.88, 0.98, 1.0],
                white_uv,
            );
            dy += 56.0 * s;

            let (bp, denom) = entry.banner_progress();
            let lines = if tier >= 2 {
                vec![
                    format!(
                        "HP: {}   DEF: {}   DMG: {}",
                        entry.max_hp, entry.defense, entry.damage
                    ),
                    format!(
                        "Value: {}   Banners: {} ({bp}/{denom})",
                        BestiaryBrowserEntry::format_coin_value(entry.coin_value_copper),
                        entry.banners_earned()
                    ),
                    format!("Biome: {}", entry.biome_summary),
                    if tier >= 3 {
                        format!("Drops: {}", entry.drops_summary)
                    } else {
                        "Drops: Reach 25 kills (Tier 3) to reveal".to_string()
                    },
                ]
            } else {
                vec![
                    "Stats: Reach 10 kills (Tier 2) to reveal".to_string(),
                    format!("Banner Progress: {bp}/{denom}"),
                    format!("Biome: {}", entry.biome_summary),
                ]
            };
            for line in lines {
                self.emit_text(
                    camera,
                    Vec2::new(dx, dy),
                    &fit_text(&line, 0.88 * s, dw),
                    0.88 * s,
                    [0.90, 0.93, 0.98, 1.0],
                    white_uv,
                );
                dy += 22.0 * s;
            }
        } else {
            self.emit_text(
                camera,
                Vec2::new(dx, dy),
                "Select an entry to inspect stats & drops.",
                0.9 * s,
                [0.72, 0.78, 0.88, 1.0],
                white_uv,
            );
        }

        let can_up = view.scroll_offset > 0;
        let can_down = end < filtered.len();
        self.emit_ui_button(
            camera,
            layout.scroll_up,
            "Up",
            0.9 * s,
            if can_up {
                [0.20, 0.30, 0.48, 0.96]
            } else {
                [0.12, 0.14, 0.20, 0.90]
            },
            if can_up {
                [1.0; 4]
            } else {
                [0.5, 0.5, 0.55, 1.0]
            },
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.scroll_down,
            "Down",
            0.9 * s,
            if can_down {
                [0.20, 0.30, 0.48, 0.96]
            } else {
                [0.12, 0.14, 0.20, 0.90]
            },
            if can_down {
                [1.0; 4]
            } else {
                [0.5, 0.5, 0.55, 1.0]
            },
            white_uv,
        );
    }

    /// Renders the full Terraria 1.4.5.0 Journey Mode Powers control panel.
    pub(crate) fn emit_journey_powers_ui(
        &mut self,
        camera: &Camera2D,
        state: &JourneyPowersState,
        ui_scale: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_uv: [f32; 4],
    ) {
        let layout = JourneyPowersLayout::compute(camera.viewport_size, ui_scale);
        let s = layout.scale;
        self.emit_ui_panel_frame(
            camera,
            layout.panel,
            [0.90, 0.72, 0.24, 0.98],
            [0.07, 0.09, 0.20, 0.97],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(layout.panel.x + 12.0 * s, layout.panel.y + 11.0 * s),
            "Journey Mode Powers",
            1.2 * s,
            [1.0, 0.90, 0.40, 1.0],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.close_button,
            "X",
            1.0 * s,
            [0.52, 0.16, 0.18, 0.96],
            [1.0; 4],
            white_uv,
        );

        let toggle_bg = |on: bool| {
            if on {
                [0.22, 0.52, 0.32, 1.0]
            } else {
                [0.15, 0.18, 0.34, 0.96]
            }
        };
        self.emit_ui_button(
            camera,
            layout.god_mode_btn,
            if state.god_mode {
                "God: ON"
            } else {
                "God: OFF"
            },
            0.88 * s,
            toggle_bg(state.god_mode),
            [1.0; 4],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.range_boost_btn,
            if state.placement_range_boost {
                "Reach: +10"
            } else {
                "Reach: Std"
            },
            0.88 * s,
            toggle_bg(state.placement_range_boost),
            [1.0; 4],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.infection_btn,
            if state.disable_infection_spread {
                "Spread: OFF"
            } else {
                "Spread: ON"
            },
            0.85 * s,
            toggle_bg(state.disable_infection_spread),
            [1.0; 4],
            white_uv,
        );

        // Time section
        self.emit_text(
            camera,
            Vec2::new(
                layout.panel.x + 12.0 * s,
                layout.freeze_time_btn.y - 13.0 * s,
            ),
            &format!("Time ({:.0}x)", state.time_rate),
            0.85 * s,
            [0.82, 0.90, 1.0, 1.0],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.freeze_time_btn,
            if state.freeze_time {
                "Time: Frozen"
            } else {
                "Time: Running"
            },
            0.85 * s,
            toggle_bg(state.freeze_time),
            [1.0; 4],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.time_1x_btn,
            "1x",
            0.9 * s,
            toggle_bg(state.time_rate < 12.0),
            [1.0; 4],
            white_uv,
        );
        self.emit_ui_button(
            camera,
            layout.time_24x_btn,
            "24x",
            0.9 * s,
            toggle_bg(state.time_rate >= 12.0),
            [1.0; 4],
            white_uv,
        );
        for (idx, &preset) in JourneyTimePreset::ALL.iter().enumerate() {
            let active = state.active_time_preset == Some(preset);
            self.emit_ui_button(
                camera,
                layout.time_presets[idx],
                preset.label(),
                0.85 * s,
                if active {
                    [0.44, 0.36, 0.14, 1.0]
                } else {
                    [0.14, 0.18, 0.34, 0.96]
                },
                [1.0; 4],
                white_uv,
            );
        }

        // Sliders helper closure
        let emit_slider = |renderer: &mut Self, track: UiRect, label: &str, t: f32| {
            renderer.emit_text(
                camera,
                Vec2::new(track.x, track.y - 13.0 * s),
                label,
                0.85 * s,
                [0.85, 0.90, 1.0, 1.0],
                white_uv,
            );
            renderer.emit_screen_quad(
                camera,
                Vec2::new(track.x, track.y + track.h * 0.35),
                Vec2::new(track.w, 6.0 * s),
                white_uv,
                [0.18, 0.22, 0.38, 1.0],
            );
            let frac = t.clamp(0.0, 1.0);
            renderer.emit_screen_quad(
                camera,
                Vec2::new(track.x, track.y + track.h * 0.35),
                Vec2::new(track.w * frac, 6.0 * s),
                white_uv,
                [0.36, 0.70, 0.96, 1.0],
            );
            let knob_x = track.x + track.w * frac - 4.0 * s;
            renderer.emit_screen_quad(
                camera,
                Vec2::new(knob_x, track.y),
                Vec2::new(8.0 * s, track.h),
                white_uv,
                [1.0, 0.86, 0.30, 1.0],
            );
        };

        emit_slider(
            self,
            layout.wind_slider,
            &format!("Wind Speed: {:+.2}", state.wind_speed),
            (state.wind_speed + 1.0) * 0.5,
        );
        self.emit_ui_button(
            camera,
            layout.freeze_wind_btn,
            if state.freeze_wind {
                "Locked"
            } else {
                "Freeze"
            },
            0.82 * s,
            toggle_bg(state.freeze_wind),
            [1.0; 4],
            white_uv,
        );

        emit_slider(
            self,
            layout.rain_slider,
            &format!(
                "Rain: {:.0}% ({})",
                state.rain_strength * 100.0,
                state.weather_kind().label()
            ),
            state.rain_strength,
        );
        self.emit_ui_button(
            camera,
            layout.freeze_rain_btn,
            if state.freeze_rain {
                "Locked"
            } else {
                "Freeze"
            },
            0.82 * s,
            toggle_bg(state.freeze_rain),
            [1.0; 4],
            white_uv,
        );

        emit_slider(
            self,
            layout.spawn_slider,
            &format!("Enemy Spawn Rate: {:.1}x", state.spawn_rate),
            state.spawn_rate / 10.0,
        );

        emit_slider(
            self,
            layout.difficulty_slider,
            &format!(
                "Difficulty: {:.2}x ({})",
                state.difficulty,
                state.difficulty_label()
            ),
            (state.difficulty - 0.5) / 2.5,
        );
        for (idx, (&preset, label)) in JourneyPowersState::DIFFICULTY_PRESETS
            .iter()
            .zip(["0.5x", "1.0x", "2.0x", "3.0x"])
            .enumerate()
        {
            let active = (state.difficulty - preset).abs() < 0.05;
            self.emit_ui_button(
                camera,
                layout.difficulty_presets[idx],
                label,
                0.85 * s,
                if active {
                    [0.44, 0.36, 0.14, 1.0]
                } else {
                    [0.14, 0.18, 0.34, 0.96]
                },
                [1.0; 4],
                white_uv,
            );
        }

        // Duplication shelf
        let unlocked = state.duplication_unlocked_ids();
        self.emit_text(
            camera,
            Vec2::new(layout.dup_origin.x, layout.dup_origin.y - 14.0 * s),
            &format!("Duplication ({} unlocked)", unlocked.len()),
            0.88 * s,
            [0.98, 0.90, 0.48, 1.0],
            white_uv,
        );
        let max_slots = layout.dup_cols * 2;
        for (idx, &item_id) in unlocked.iter().take(max_slots).enumerate() {
            let slot = layout.duplication_slot_rect(idx);
            self.emit_screen_quad(
                camera,
                Vec2::new(slot.x, slot.y),
                Vec2::new(slot.w, slot.h),
                white_uv,
                [0.16, 0.24, 0.42, 0.95],
            );
            if let Some(icon) = self.asset_manager.get_item_atlas_rect(item_id).copied() {
                let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                    slot.x + 3.0 * s,
                    slot.y + 3.0 * s,
                    slot.w - 6.0 * s,
                    slot.h - 6.0 * s,
                    icon.width as f32,
                    icon.height as f32,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(ix, iy),
                    Vec2::new(iw, ih),
                    icon.sub_uv(0, 0, icon.width, icon.height, atlas_w, atlas_h),
                    [1.0; 4],
                );
            } else {
                self.emit_text(
                    camera,
                    Vec2::new(slot.x + 4.0 * s, slot.y + 12.0 * s),
                    &item_id.to_string(),
                    0.75 * s,
                    [1.0; 4],
                    white_uv,
                );
            }
        }
    }

    /// Renders the Achievements tracker panel and optional 24-emote quick wheel.
    pub(crate) fn emit_achievements_panel_ui(
        &mut self,
        camera: &Camera2D,
        view: &AchievementsPanelView<'_>,
        ui_scale: f32,
        white_uv: [f32; 4],
    ) {
        let layout = AchievementsPanelLayout::compute(camera.viewport_size, ui_scale);
        let s = layout.scale;

        if view.open {
            self.emit_ui_panel_frame(
                camera,
                layout.panel,
                [0.92, 0.76, 0.28, 0.98],
                [0.07, 0.09, 0.19, 0.97],
                white_uv,
            );
            let title = format!(
                "Achievements  {}/{} ({:.1}%)",
                view.tracker.unlocked_count(),
                view.tracker.total_count(),
                view.tracker.completion_percent()
            );
            self.emit_text(
                camera,
                Vec2::new(layout.panel.x + 12.0 * s, layout.panel.y + 11.0 * s),
                &title,
                1.15 * s,
                [1.0, 0.92, 0.42, 1.0],
                white_uv,
            );
            self.emit_ui_button(
                camera,
                layout.emote_toggle_btn,
                "Emotes",
                0.85 * s,
                if view.show_emote_wheel {
                    [0.32, 0.50, 0.78, 1.0]
                } else {
                    [0.16, 0.22, 0.36, 0.96]
                },
                [1.0; 4],
                white_uv,
            );
            self.emit_ui_button(
                camera,
                layout.close_button,
                "X",
                1.0 * s,
                [0.52, 0.16, 0.18, 0.96],
                [1.0; 4],
                white_uv,
            );

            for (idx, &tab) in AchievementFilter::ALL_TABS.iter().enumerate() {
                let active = view.filter == tab;
                self.emit_ui_button(
                    camera,
                    layout.tabs[idx],
                    tab.label(),
                    0.82 * s,
                    if active {
                        [0.26, 0.42, 0.72, 1.0]
                    } else {
                        [0.12, 0.16, 0.28, 0.95]
                    },
                    [1.0; 4],
                    white_uv,
                );
            }

            self.emit_screen_quad(
                camera,
                Vec2::new(layout.list_rect.x, layout.list_rect.y),
                Vec2::new(layout.list_rect.w, layout.list_rect.h),
                white_uv,
                [0.09, 0.12, 0.22, 0.92],
            );

            let filtered = view.tracker.filtered_indices(view.filter);
            let max_rows = view.visible_rows.max(1);
            let start = view.scroll_offset.min(filtered.len());
            let end = (start + max_rows).min(filtered.len());
            for (row_idx, &cat_idx) in filtered[start..end].iter().enumerate() {
                let def = &ACHIEVEMENT_CATALOG[cat_idx];
                let unlocked = view.tracker.is_unlocked(def.id);
                let rect = layout.row_rect(row_idx);
                self.emit_screen_quad(
                    camera,
                    Vec2::new(rect.x, rect.y),
                    Vec2::new(rect.w, rect.h),
                    white_uv,
                    if unlocked {
                        [0.16, 0.26, 0.36, 0.96]
                    } else {
                        [0.11, 0.14, 0.22, 0.90]
                    },
                );
                // Category color bar on left
                self.emit_screen_quad(
                    camera,
                    Vec2::new(rect.x, rect.y),
                    Vec2::new(5.0 * s, rect.h),
                    white_uv,
                    if unlocked {
                        def.category.accent_color()
                    } else {
                        [0.30, 0.34, 0.42, 0.9]
                    },
                );
                let status = if unlocked { "[DONE]" } else { "[LOCK]" };
                self.emit_text(
                    camera,
                    Vec2::new(rect.x + 12.0 * s, rect.y + 5.0 * s),
                    &fit_text(def.name, 0.95 * s, rect.w - 86.0 * s),
                    0.95 * s,
                    if unlocked {
                        [1.0, 0.94, 0.56, 1.0]
                    } else {
                        [0.72, 0.76, 0.84, 1.0]
                    },
                    white_uv,
                );
                self.emit_text(
                    camera,
                    Vec2::new(rect.x + rect.w - 60.0 * s, rect.y + 5.0 * s),
                    status,
                    0.85 * s,
                    if unlocked {
                        [0.36, 0.92, 0.52, 1.0]
                    } else {
                        [0.54, 0.58, 0.68, 1.0]
                    },
                    white_uv,
                );
                self.emit_text(
                    camera,
                    Vec2::new(rect.x + 12.0 * s, rect.y + 22.0 * s),
                    &fit_text(def.description, 0.78 * s, rect.w - 22.0 * s),
                    0.78 * s,
                    [0.76, 0.82, 0.90, 1.0],
                    white_uv,
                );
            }

            let can_up = view.scroll_offset > 0;
            let can_down = end < filtered.len();
            self.emit_ui_button(
                camera,
                layout.scroll_up,
                "Scroll Up",
                0.85 * s,
                if can_up {
                    [0.20, 0.30, 0.48, 0.96]
                } else {
                    [0.12, 0.14, 0.20, 0.90]
                },
                if can_up {
                    [1.0; 4]
                } else {
                    [0.5, 0.5, 0.55, 1.0]
                },
                white_uv,
            );
            self.emit_ui_button(
                camera,
                layout.scroll_down,
                "Scroll Down",
                0.85 * s,
                if can_down {
                    [0.20, 0.30, 0.48, 0.96]
                } else {
                    [0.12, 0.14, 0.20, 0.90]
                },
                if can_down {
                    [1.0; 4]
                } else {
                    [0.5, 0.5, 0.55, 1.0]
                },
                white_uv,
            );
        }

        // 24-emote quick wheel
        if view.show_emote_wheel {
            self.emit_ui_panel_frame(
                camera,
                layout.emote_panel,
                [0.52, 0.82, 0.98, 0.98],
                [0.06, 0.10, 0.20, 0.96],
                white_uv,
            );
            self.emit_text(
                camera,
                Vec2::new(
                    layout.emote_panel.x + 10.0 * s,
                    layout.emote_panel.y + 10.0 * s,
                ),
                "Emotes (24)",
                1.0 * s,
                [0.95, 0.96, 1.0, 1.0],
                white_uv,
            );
            for (idx, &emote) in EmoteKind::ALL.iter().enumerate() {
                let cell = layout.emote_cell_rect(idx);
                let is_active = view.active_emote == Some(emote);
                self.emit_ui_button(
                    camera,
                    cell,
                    emote.glyph(),
                    0.8 * s,
                    if is_active {
                        [0.30, 0.46, 0.70, 1.0]
                    } else {
                        [0.12, 0.16, 0.28, 0.95]
                    },
                    emote.accent_color(),
                    white_uv,
                );
            }
        }
    }

    /// Renders a timed Terraria achievement unlock toast banner near the top-center of the viewport.
    pub(crate) fn emit_achievement_toast(
        &mut self,
        camera: &Camera2D,
        toast: &AchievementToast,
        ui_scale: f32,
        white_uv: [f32; 4],
    ) {
        let alpha = toast.alpha();
        if alpha <= 0.01 {
            return;
        }
        let s = clamp_ui_scale(ui_scale);
        let w = (360.0 * s).min((camera.viewport_size.x - 24.0).max(240.0));
        let h = 62.0 * s;
        let x = (camera.viewport_size.x - w) * 0.5;
        let y = 18.0 * s;
        let rect = UiRect::new(x, y, w, h);
        let mut accent = toast.category.accent_color();
        accent[3] = alpha;
        self.emit_ui_panel_frame(
            camera,
            rect,
            accent,
            [0.08, 0.10, 0.20, 0.94 * alpha],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(x + 12.0 * s, y + 8.0 * s),
            &format!("ACHIEVEMENT UNLOCKED [{}]", toast.category.label()),
            0.8 * s,
            accent,
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(x + 12.0 * s, y + 23.0 * s),
            &fit_text(&toast.name, 1.05 * s, w - 24.0 * s),
            1.05 * s,
            [1.0, 0.95, 0.56, alpha],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(x + 12.0 * s, y + 41.0 * s),
            &fit_text(&toast.description, 0.78 * s, w - 24.0 * s),
            0.78 * s,
            [0.86, 0.90, 0.98, alpha],
            white_uv,
        );
    }

    /// Renders Teleportation Pylon crystals and Town NPC / Boss / Player pins on the fullscreen map.
    pub(crate) fn emit_fullscreen_map_pins(
        &mut self,
        camera: &Camera2D,
        view: &MapView,
        pins: &MapOverlayPins,
        white_uv: [f32; 4],
    ) {
        let viewport = camera.viewport_size;
        let pulse = 0.75 + 0.25 * (self.animation_time * 4.0).sin();

        // 1. Entity markers (Town NPC heads, Boss skulls, Players, Spawn/Death markers)
        for pin in &pins.entities {
            let screen = view.pixel_at(pin.tile_pos, viewport).round();
            if screen.x < 0.0
                || screen.y < 36.0
                || screen.x > viewport.x
                || screen.y > viewport.y - 34.0
            {
                continue;
            }
            match pin.kind {
                MapPinKind::Boss => {
                    // Crimson boss skull emblem
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::splat(9.0),
                        Vec2::splat(18.0),
                        white_uv,
                        [0.12, 0.02, 0.03, 0.96],
                    );
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::splat(7.0),
                        Vec2::splat(14.0),
                        white_uv,
                        [0.92, 0.18, 0.20, 1.0],
                    );
                    self.emit_screen_quad(
                        camera,
                        screen + Vec2::new(-4.0, -3.0),
                        Vec2::splat(3.0),
                        white_uv,
                        [0.08, 0.02, 0.02, 1.0],
                    );
                    self.emit_screen_quad(
                        camera,
                        screen + Vec2::new(1.0, -3.0),
                        Vec2::splat(3.0),
                        white_uv,
                        [0.08, 0.02, 0.02, 1.0],
                    );
                }
                MapPinKind::TownNpc => {
                    // Warm framed Town NPC head badge
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::splat(6.0),
                        Vec2::splat(12.0),
                        white_uv,
                        [0.06, 0.08, 0.14, 0.95],
                    );
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::splat(4.5),
                        Vec2::splat(9.0),
                        white_uv,
                        pin.color,
                    );
                }
                MapPinKind::LocalPlayer | MapPinKind::RemotePlayer => {
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::splat(6.0),
                        Vec2::splat(12.0),
                        white_uv,
                        [0.04, 0.06, 0.10, 0.95],
                    );
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::splat(4.0),
                        Vec2::splat(8.0),
                        white_uv,
                        pin.color,
                    );
                }
                MapPinKind::SpawnPoint | MapPinKind::DeathMarker => {
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::new(6.0, 2.0),
                        Vec2::new(12.0, 4.0),
                        white_uv,
                        pin.color,
                    );
                    self.emit_screen_quad(
                        camera,
                        screen - Vec2::new(2.0, 6.0),
                        Vec2::new(4.0, 12.0),
                        white_uv,
                        pin.color,
                    );
                }
            }
            if !pin.label.is_empty() {
                let lw = text_pixel_width(&pin.label, 0.85);
                self.emit_text(
                    camera,
                    Vec2::new(screen.x - lw * 0.5, screen.y + 10.0),
                    &pin.label,
                    0.85,
                    [0.95, 0.96, 1.0, 0.95],
                    white_uv,
                );
            }
        }

        // 2. Placed Teleportation Pylon crystals (rendered above NPC icons for easy clicking)
        for (idx, pylon) in pins.pylons.iter().enumerate() {
            let tile = Vec2::new(pylon.tile_pos.x as f32 + 0.5, pylon.tile_pos.y as f32 + 0.5);
            let screen = view.pixel_at(tile, viewport).round();
            if screen.x < 0.0
                || screen.y < 36.0
                || screen.x > viewport.x
                || screen.y > viewport.y - 34.0
            {
                continue;
            }
            let hovered = pins.hovered_pylon == Some(idx);
            let mut color = pylon_biome_color(pylon.kind);
            if !pylon.active {
                color = [color[0] * 0.45, color[1] * 0.45, color[2] * 0.45, 0.85];
            }
            let halo_size = if hovered { 22.0 } else { 18.0 };
            let halo_alpha = if hovered {
                0.55
            } else if pylon.active {
                0.32 * pulse
            } else {
                0.12
            };
            // Glowing crystal aura
            self.emit_screen_quad(
                camera,
                screen - Vec2::splat(halo_size * 0.5),
                Vec2::splat(halo_size),
                white_uv,
                [color[0], color[1], color[2], halo_alpha],
            );
            // Dark crystal outline
            self.emit_screen_quad(
                camera,
                screen - Vec2::new(5.0, 9.0),
                Vec2::new(10.0, 18.0),
                white_uv,
                [0.05, 0.07, 0.12, 0.98],
            );
            // Glowing crystal core
            self.emit_screen_quad(
                camera,
                screen - Vec2::new(3.5, 7.5),
                Vec2::new(7.0, 15.0),
                white_uv,
                color,
            );
            // Inner bright specular highlight
            self.emit_screen_quad(
                camera,
                screen - Vec2::new(1.5, 4.5),
                Vec2::new(3.0, 6.0),
                white_uv,
                [1.0, 1.0, 1.0, if pylon.active { 0.85 } else { 0.30 }],
            );
            let label = if hovered && pylon.active {
                format!("{} (Click to Teleport)", pylon.label)
            } else {
                pylon.label.clone()
            };
            let lw = text_pixel_width(&label, 0.9);
            self.emit_text(
                camera,
                Vec2::new(screen.x - lw * 0.5, screen.y + 12.0),
                &label,
                0.9,
                if hovered {
                    [1.0, 0.96, 0.52, 1.0]
                } else {
                    [0.92, 0.96, 1.0, 0.96]
                },
                white_uv,
            );
        }
    }
}

// ============================================================================
// 6. 12-Piece Informational Accessories HUD Readout
// ============================================================================

/// Live 12-piece Terraria 1.4.5.0 Informational Accessories HUD readout displayed
/// beneath the top-right minimap frame (Watches, Weather Radio, Sextant, Fisherman's
/// Pocket Guide, Metal Detector, Stopwatch, DPS Meter, Tally Counter, Lifeform Analyzer,
/// Radar, Depth Meter, and Compass).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InfoHudReadout {
    /// Watch / GPS / PDA / Cell Phone / Shellphone time readout (e.g. `"12:00 PM"`).
    pub time_text: Option<String>,
    /// Weather Radio readout (e.g. `"Clear, Wind 5 mph"`).
    pub weather_text: Option<String>,
    /// Sextant moon phase readout (e.g. `"Full Moon"`).
    pub moon_phase_text: Option<String>,
    /// Fisherman's Pocket Guide readout (e.g. `"Fishing Power: 50%"`).
    pub fishing_power_text: Option<String>,
    /// Metal Detector treasure readout (e.g. `"Life Crystal nearby!"`).
    pub metal_detector_text: Option<String>,
    /// Stopwatch player speed readout (e.g. `"25 mph"`).
    pub stopwatch_text: Option<String>,
    /// DPS Meter rolling damage readout (e.g. `"142 DPS"`).
    pub dps_text: Option<String>,
    /// Tally Counter last-killed enemy count (e.g. `"Zombie: 12"`).
    pub tally_text: Option<String>,
    /// Lifeform Analyzer rarest nearby creature (e.g. `"No rare creatures"`).
    pub lifeform_text: Option<String>,
    /// Radar nearby hostile enemy count (e.g. `"3 enemies nearby"`).
    pub radar_text: Option<String>,
    /// Depth Meter layer & elevation (e.g. `"42' Surface"`).
    pub depth_text: Option<String>,
    /// Compass horizontal offset from world center (e.g. `"120' East"`).
    pub compass_text: Option<String>,
}

impl InfoHudReadout {
    /// Returns all currently active informational readout lines in canonical top-to-bottom order.
    pub fn active_lines(&self) -> Vec<&str> {
        [
            self.time_text.as_deref(),
            self.weather_text.as_deref(),
            self.moon_phase_text.as_deref(),
            self.fishing_power_text.as_deref(),
            self.metal_detector_text.as_deref(),
            self.stopwatch_text.as_deref(),
            self.dps_text.as_deref(),
            self.tally_text.as_deref(),
            self.lifeform_text.as_deref(),
            self.radar_text.as_deref(),
            self.depth_text.as_deref(),
            self.compass_text.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

impl WorldRenderer {
    /// Renders the 12-piece Terraria Informational Accessories HUD beneath the top-right minimap.
    pub(crate) fn emit_info_hud(
        &mut self,
        camera: &Camera2D,
        readout: &InfoHudReadout,
        minimap_visible: bool,
        ui_scale: f32,
        white_uv: [f32; 4],
    ) {
        let lines = readout.active_lines();
        if lines.is_empty() {
            return;
        }
        let scale = clamp_ui_scale(ui_scale);
        let text_scale = 1.05 * scale;
        let pad_x = 8.0 * scale;
        let pad_y = 6.0 * scale;
        let line_h = 15.0 * scale;
        let max_panel_w = (250.0 * scale).min((camera.viewport_size.x - 24.0).max(150.0));

        let widest_text = lines
            .iter()
            .map(|line| text_pixel_width(line, text_scale))
            .fold(0.0_f32, f32::max);
        let panel_w = (widest_text + pad_x * 2.0)
            .clamp(132.0 * scale, max_panel_w)
            .min((camera.viewport_size.x - 16.0).max(120.0));
        let panel_h = pad_y * 2.0 + (lines.len() as f32) * line_h;

        let (minimap_left, minimap_top) =
            terraria_core::minimap::Minimap::frame_origin(camera.viewport_size.x);
        let right_edge = if minimap_visible {
            (minimap_left + 250.0).min(camera.viewport_size.x - 8.0)
        } else {
            camera.viewport_size.x - 16.0 * scale
        };
        let panel_x = (right_edge - panel_w).max(8.0);
        let panel_y = if minimap_visible {
            minimap_top + 256.0
        } else {
            (minimap_top + 8.0).max(92.0 * scale)
        };
        let max_y = (camera.viewport_size.y - panel_h - 8.0).max(8.0);
        let panel_y = panel_y.min(max_y);

        // Dark semi-transparent Terraria-style backing pill with crisp subtle border
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x, panel_y),
            Vec2::new(panel_w, panel_h),
            white_uv,
            [0.05, 0.07, 0.13, 0.74],
        );
        let border = 1.5 * scale;
        let border_col = [0.30, 0.42, 0.68, 0.65];
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x, panel_y),
            Vec2::new(panel_w, border),
            white_uv,
            border_col,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x, panel_y + panel_h - border),
            Vec2::new(panel_w, border),
            white_uv,
            border_col,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x, panel_y),
            Vec2::new(border, panel_h),
            white_uv,
            border_col,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel_x + panel_w - border, panel_y),
            Vec2::new(border, panel_h),
            white_uv,
            border_col,
        );

        let max_text_w = (panel_w - pad_x * 2.0).max(40.0);
        for (idx, line) in lines.iter().enumerate() {
            let clipped = fit_text(line, text_scale, max_text_w);
            let y = panel_y + pad_y + (idx as f32) * line_h + 2.0 * scale;
            // Subtle drop shadow for readability over bright sky/snow biomes
            self.emit_text(
                camera,
                Vec2::new(panel_x + pad_x + 1.0, y + 1.0),
                &clipped,
                text_scale,
                [0.02, 0.03, 0.06, 0.85],
                white_uv,
            );
            self.emit_text(
                camera,
                Vec2::new(panel_x + pad_x, y),
                &clipped,
                text_scale,
                [0.95, 0.96, 1.0, 1.0],
                white_uv,
            );
        }
    }
}

// ============================================================================
// 7. Boss Health Bar & Invasion / Event Progress Banner Views (Terraria 1.4.5.0)
// ============================================================================

/// Normalizes a progress input that may be either a `0.0..=1.0` ratio or a `0.0..=100.0`
/// percentage into a clamped `[0.0, 1.0]` fill ratio.
#[inline]
pub fn normalize_progress_ratio(value: f32) -> f32 {
    if !value.is_finite() || value <= 0.0 {
        0.0
    } else if value > 1.0 {
        (value / 100.0).clamp(0.0, 1.0)
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// View model for the Terraria 1.4.5.0 Bottom-Center Boss Health Bar HUD.
#[derive(Debug, Clone, PartialEq)]
pub struct BossHealthBarView {
    /// Boss display name shown centered on the health bar.
    pub name: String,
    /// Current boss hit points.
    pub hp: f32,
    /// Maximum boss hit points.
    pub max_hp: f32,
    /// Optional canonical Terraria boss head sprite ID (`NPC_Head_Boss_{id}`).
    pub boss_head_id: Option<u16>,
    /// Primary RGBA accent color for the HP fill bar (e.g., crimson `[0.86, 0.18, 0.26, 1.0]`).
    pub accent_color: [f32; 4],
}

impl Default for BossHealthBarView {
    fn default() -> Self {
        Self {
            name: String::new(),
            hp: 0.0,
            max_hp: 1.0,
            boss_head_id: None,
            accent_color: [0.86, 0.18, 0.26, 1.0],
        }
    }
}

impl BossHealthBarView {
    /// Returns the clamped boss health ratio in `[0.0, 1.0]`.
    #[inline]
    pub fn hp_ratio(&self) -> f32 {
        if !self.hp.is_finite() || !self.max_hp.is_finite() || self.max_hp <= 0.0 {
            0.0
        } else {
            (self.hp / self.max_hp).clamp(0.0, 1.0)
        }
    }

    /// Formats the crisp centered readout string `"Name  HP / MaxHP"`.
    pub fn label_text(&self) -> String {
        let cur = self.hp.max(0.0).round() as i64;
        let max = self.max_hp.max(1.0).round() as i64;
        format!("{}  {} / {}", self.name, cur, max)
    }
}

/// View model for the Terraria 1.4.5.0 Bottom-Right Invasion & Event Progress Banner.
#[derive(Debug, Clone, PartialEq)]
pub struct InvasionBannerView {
    /// Invasion or moon event title (e.g., `"Goblin Army"`, `"Old One's Army"`, `"Pumpkin Moon"`).
    pub title: String,
    /// Completion progress (`0.0..=1.0` ratio or `0.0..=100.0` percentage).
    pub progress_pct: f32,
    /// Optional wave counter for multi-wave events (Pumpkin Moon, Frost Moon, Old One's Army).
    pub wave: Option<u8>,
    /// Optional secondary bar label (e.g., `"Eternia Crystal"`).
    pub secondary_label: Option<String>,
    /// Optional secondary bar fill (`0.0..=1.0` ratio or `0.0..=100.0` percentage).
    pub secondary_pct: Option<f32>,
    /// Accent border and progress fill RGBA color for the event theme.
    pub accent_color: [f32; 4],
}

impl Default for InvasionBannerView {
    fn default() -> Self {
        Self {
            title: String::new(),
            progress_pct: 0.0,
            wave: None,
            secondary_label: None,
            secondary_pct: None,
            accent_color: [0.72, 0.28, 0.88, 1.0],
        }
    }
}

impl InvasionBannerView {
    /// Returns the normalized primary completion ratio in `[0.0, 1.0]`.
    #[inline]
    pub fn primary_ratio(&self) -> f32 {
        normalize_progress_ratio(self.progress_pct)
    }

    /// Returns the normalized secondary bar ratio in `[0.0, 1.0]` when a secondary bar is active.
    #[inline]
    pub fn secondary_ratio(&self) -> Option<f32> {
        self.secondary_pct.map(normalize_progress_ratio)
    }

    /// Returns the formatted header text including `"Wave N"` when `wave` is `Some`.
    pub fn header_text(&self) -> String {
        match self.wave {
            Some(w) => format!("{} - Wave {w}", self.title),
            None => self.title.clone(),
        }
    }
}

/// Screen-space layout geometry for the bottom-center [`BossHealthBarView`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossHealthBarLayout {
    /// Outer ornate frame rectangle.
    pub frame: UiRect,
    /// Inner health fill track rectangle.
    pub fill_track: UiRect,
    /// Left boss emblem / head badge rectangle.
    pub icon_rect: UiRect,
    /// Effective clamped UI scale factor.
    pub scale: f32,
}

impl BossHealthBarLayout {
    /// Computes responsive bottom-center boss bar bounds that stay clear of bottom-right banners.
    pub fn compute(viewport: Vec2, ui_scale: f32) -> Self {
        let scale = clamp_ui_scale(ui_scale);
        let max_w = (viewport.x * 0.50).max(200.0).min(viewport.x - 32.0);
        let bar_w = (460.0 * scale).min(max_w);
        let bar_h = 34.0 * scale;
        let bar_x = ((viewport.x - bar_w) * 0.5).max(16.0);
        let bar_y = (viewport.y - bar_h - 32.0 * scale).max(8.0);
        let icon_dim = 28.0 * scale;
        let icon_rect = UiRect::new(
            bar_x + 5.0 * scale,
            bar_y + (bar_h - icon_dim) * 0.5,
            icon_dim,
            icon_dim,
        );
        let track_x = icon_rect.x + icon_rect.w + 6.0 * scale;
        let track_w = (bar_x + bar_w - 8.0 * scale - track_x).max(40.0);
        let track_h = (bar_h - 10.0 * scale).max(10.0);
        let fill_track = UiRect::new(track_x, bar_y + (bar_h - track_h) * 0.5, track_w, track_h);
        Self {
            frame: UiRect::new(bar_x, bar_y, bar_w, bar_h),
            fill_track,
            icon_rect,
            scale,
        }
    }
}

/// Screen-space layout geometry for the bottom-right [`InvasionBannerView`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvasionBannerLayout {
    /// Outer banner container rectangle.
    pub panel: UiRect,
    /// Primary event progress bar track.
    pub primary_track: UiRect,
    /// Optional secondary bar track (e.g., Eternia Crystal HP).
    pub secondary_track: Option<UiRect>,
    /// Effective clamped UI scale factor.
    pub scale: f32,
}

impl InvasionBannerLayout {
    /// Computes responsive bottom-right invasion banner bounds clear of hotbar, minimap, and boss bar.
    pub fn compute(viewport: Vec2, ui_scale: f32, has_secondary: bool) -> Self {
        let scale = clamp_ui_scale(ui_scale);
        let panel_w = (244.0 * scale).min((viewport.x * 0.28).max(180.0));
        let panel_h = if has_secondary {
            76.0 * scale
        } else {
            48.0 * scale
        };
        let panel_x = (viewport.x - panel_w - 20.0 * scale).max(8.0);
        let panel_y = (viewport.y - panel_h - 20.0 * scale).max(8.0);
        let pad_x = 10.0 * scale;
        let track_w = (panel_w - pad_x * 2.0).max(40.0);
        let primary_track = UiRect::new(
            panel_x + pad_x,
            panel_y + 24.0 * scale,
            track_w,
            13.0 * scale,
        );
        let secondary_track = has_secondary.then(|| {
            UiRect::new(
                panel_x + pad_x,
                panel_y + 54.0 * scale,
                track_w,
                11.0 * scale,
            )
        });
        Self {
            panel: UiRect::new(panel_x, panel_y, panel_w, panel_h),
            primary_track,
            secondary_track,
            scale,
        }
    }
}

impl WorldRenderer {
    /// Renders the authentic Terraria 1.4.5.0 bottom-center Boss Health Bar from a [`BossHealthBarView`].
    pub(crate) fn emit_boss_health_bar_view(
        &mut self,
        camera: &Camera2D,
        view: &BossHealthBarView,
        ui_scale: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: terraria_asset_loader::prelude::AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let layout = BossHealthBarLayout::compute(camera.viewport_size, ui_scale);
        let scale = layout.scale;
        let frame = layout.frame;
        let track = layout.fill_track;
        let ratio = view.hp_ratio();
        let accent = if view.accent_color[3] > 0.01 {
            view.accent_color
        } else {
            [0.86, 0.18, 0.26, 1.0]
        };
        let highlight = [
            (accent[0] + 0.22).min(1.0),
            (accent[1] + 0.24).min(1.0),
            (accent[2] + 0.20).min(1.0),
            0.55,
        ];

        // Ornate dark-slate outer backing with gold trim
        let pad = 3.0 * scale;
        self.emit_screen_quad(
            camera,
            Vec2::new(frame.x - pad, frame.y - pad),
            Vec2::new(frame.w + pad * 2.0, frame.h + pad * 2.0),
            white_uv,
            [0.07, 0.08, 0.13, 0.94],
        );
        let gold = [0.88, 0.74, 0.28, 1.0];
        let border = (2.0 * scale).max(1.5);
        self.emit_screen_quad(
            camera,
            Vec2::new(frame.x - border * 0.5, frame.y - border * 0.5),
            Vec2::new(frame.w + border, border),
            white_uv,
            gold,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(frame.x - border * 0.5, frame.y + frame.h - border * 0.5),
            Vec2::new(frame.w + border, border),
            white_uv,
            gold,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(frame.x - border * 0.5, frame.y - border * 0.5),
            Vec2::new(border, frame.h + border),
            white_uv,
            gold,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(frame.x + frame.w - border * 0.5, frame.y - border * 0.5),
            Vec2::new(border, frame.h + border),
            white_uv,
            gold,
        );

        // Dark inner HP trough
        self.emit_screen_quad(
            camera,
            Vec2::new(track.x, track.y),
            Vec2::new(track.w, track.h),
            white_uv,
            [0.09, 0.06, 0.11, 0.95],
        );

        // Proportional accent HP fill + glossy top strip
        let fill_w = track.w * ratio;
        if fill_w > 0.0 {
            self.emit_screen_quad(
                camera,
                Vec2::new(track.x, track.y),
                Vec2::new(fill_w, track.h),
                white_uv,
                accent,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(track.x, track.y),
                Vec2::new(fill_w, (track.h * 0.34).max(3.0)),
                white_uv,
                highlight,
            );
        }

        // Overlay retail UI_BossBar texture if loaded in atlas
        if let Some(rect) = self
            .asset_manager
            .atlas
            .get("UI/UI_BossBar")
            .or_else(|| self.asset_manager.atlas.get("UI_BossBar"))
            .copied()
        {
            self.emit_screen_quad(
                camera,
                Vec2::new(frame.x, frame.y),
                Vec2::new(frame.w, frame.h),
                [rect.u0, rect.v0, rect.u1, rect.v1],
                [1.0, 1.0, 1.0, 1.0],
            );
        }

        // Boss head badge on the left
        let icon = layout.icon_rect;
        let head_rect = view.boss_head_id.and_then(|id| {
            let key = format!("NPC_Head_Boss_{id}");
            self.asset_manager.atlas.get(&key).copied()
        });
        if let Some(r) = head_rect {
            let uv = r.sub_uv(0, 0, r.width, r.height, atlas_w, atlas_h);
            self.emit_screen_quad(
                camera,
                Vec2::new(icon.x, icon.y),
                Vec2::new(icon.w, icon.h),
                uv,
                [1.0, 1.0, 1.0, 1.0],
            );
        } else {
            // Stylized framed boss crest emblem fallback
            self.emit_screen_quad(
                camera,
                Vec2::new(icon.x, icon.y),
                Vec2::new(icon.w, icon.h),
                white_uv,
                [0.14, 0.12, 0.18, 0.96],
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(icon.x + 3.0 * scale, icon.y + 3.0 * scale),
                Vec2::new(
                    (icon.w - 6.0 * scale).max(4.0),
                    (icon.h - 6.0 * scale).max(4.0),
                ),
                white_uv,
                accent,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(icon.x + 8.0 * scale, icon.y + 8.0 * scale),
                Vec2::new(
                    (icon.w - 16.0 * scale).max(2.0),
                    (icon.h - 16.0 * scale).max(2.0),
                ),
                white_uv,
                gold,
            );
        }

        // Centered boss name + HP / MaxHP text with crisp drop shadow
        let label = view.label_text();
        let text_scale = 1.35 * scale;
        let clipped = fit_text(&label, text_scale, (track.w - 8.0 * scale).max(40.0));
        let text_w = text_pixel_width(&clipped, text_scale);
        let text_x = track.x + (track.w - text_w) * 0.5;
        let text_y = track.y + (track.h - 7.0 * text_scale) * 0.5;
        self.emit_text(
            camera,
            Vec2::new(text_x + 1.0, text_y + 1.0),
            &clipped,
            text_scale,
            [0.04, 0.04, 0.08, 0.92],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(text_x, text_y),
            &clipped,
            text_scale,
            [1.0, 1.0, 1.0, 1.0],
            white_uv,
        );
    }

    /// Renders the authentic Terraria 1.4.5.0 bottom-right Invasion & Event Progress Banner
    /// (with optional `Wave N` header and secondary Eternia Crystal HP bar).
    pub(crate) fn emit_invasion_banner_view(
        &mut self,
        camera: &Camera2D,
        view: &InvasionBannerView,
        ui_scale: f32,
        atlas_w: f32,
        atlas_h: f32,
        white_rect: terraria_asset_loader::prelude::AtlasRect,
    ) {
        let white_uv = white_rect.sub_uv(0, 0, 16, 16, atlas_w, atlas_h);
        let has_secondary = view.secondary_pct.is_some();
        let layout = InvasionBannerLayout::compute(camera.viewport_size, ui_scale, has_secondary);
        let scale = layout.scale;
        let panel = layout.panel;
        let accent = if view.accent_color[3] > 0.01 {
            view.accent_color
        } else {
            [0.72, 0.28, 0.88, 1.0]
        };
        let border_col = [
            (accent[0] * 0.95 + 0.10).min(1.0),
            (accent[1] * 0.95 + 0.10).min(1.0),
            (accent[2] * 0.95 + 0.10).min(1.0),
            1.0,
        ];

        // Dark translucent slate container + accent border
        self.emit_screen_quad(
            camera,
            Vec2::new(panel.x, panel.y),
            Vec2::new(panel.w, panel.h),
            white_uv,
            [0.07, 0.09, 0.15, 0.94],
        );
        let bw = (2.0 * scale).max(1.5);
        self.emit_screen_quad(
            camera,
            Vec2::new(panel.x, panel.y),
            Vec2::new(panel.w, bw),
            white_uv,
            border_col,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel.x, panel.y + panel.h - bw),
            Vec2::new(panel.w, bw),
            white_uv,
            border_col,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel.x, panel.y),
            Vec2::new(bw, panel.h),
            white_uv,
            border_col,
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(panel.x + panel.w - bw, panel.y),
            Vec2::new(bw, panel.h),
            white_uv,
            border_col,
        );

        // Header line: Event Title (+ Wave N) on left, percentage on right
        let primary_ratio = view.primary_ratio();
        let pct_int = (primary_ratio * 100.0).round() as i32;
        let pct_str = format!("{pct_int}%");
        let text_scale = 1.05 * scale;
        let pct_w = text_pixel_width(&pct_str, text_scale);
        let pad_x = 10.0 * scale;
        let header_max_w = (panel.w - pad_x * 2.0 - pct_w - 8.0 * scale).max(40.0);
        let header = fit_text(&view.header_text(), text_scale, header_max_w);
        let header_y = panel.y + 7.0 * scale;
        self.emit_text(
            camera,
            Vec2::new(panel.x + pad_x, header_y),
            &header,
            text_scale,
            [0.96, 0.94, 1.0, 1.0],
            white_uv,
        );
        self.emit_text(
            camera,
            Vec2::new(panel.x + panel.w - pct_w - pad_x, header_y),
            &pct_str,
            text_scale,
            [0.92, 0.86, 1.0, 1.0],
            white_uv,
        );

        // Primary progress track & fill
        let track = layout.primary_track;
        self.emit_screen_quad(
            camera,
            Vec2::new(track.x, track.y),
            Vec2::new(track.w, track.h),
            white_uv,
            [0.12, 0.14, 0.22, 0.96],
        );
        let fill_w = track.w * primary_ratio;
        if fill_w > 0.0 {
            self.emit_screen_quad(
                camera,
                Vec2::new(track.x, track.y),
                Vec2::new(fill_w, track.h),
                white_uv,
                accent,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(track.x, track.y),
                Vec2::new(fill_w, (track.h * 0.30).max(2.0)),
                white_uv,
                [
                    (accent[0] + 0.24).min(1.0),
                    (accent[1] + 0.24).min(1.0),
                    (accent[2] + 0.24).min(1.0),
                    0.78,
                ],
            );
        }

        // Optional secondary bar (e.g., Eternia Crystal HP during Old One's Army)
        if let (Some(sec_track), Some(sec_ratio)) = (layout.secondary_track, view.secondary_ratio())
        {
            let sec_scale = 0.92 * scale;
            let sec_pct = format!("{}%", (sec_ratio * 100.0).round() as i32);
            let sec_pct_w = text_pixel_width(&sec_pct, sec_scale);
            let sec_label = view.secondary_label.as_deref().unwrap_or("Crystal HP");
            let sec_clipped = fit_text(
                sec_label,
                sec_scale,
                (panel.w - pad_x * 2.0 - sec_pct_w - 6.0 * scale).max(40.0),
            );
            let sec_label_y = panel.y + 41.0 * scale;
            self.emit_text(
                camera,
                Vec2::new(panel.x + pad_x, sec_label_y),
                &sec_clipped,
                sec_scale,
                [0.72, 0.94, 1.0, 0.98],
                white_uv,
            );
            self.emit_text(
                camera,
                Vec2::new(panel.x + panel.w - sec_pct_w - pad_x, sec_label_y),
                &sec_pct,
                sec_scale,
                [0.76, 0.96, 1.0, 0.98],
                white_uv,
            );
            self.emit_screen_quad(
                camera,
                Vec2::new(sec_track.x, sec_track.y),
                Vec2::new(sec_track.w, sec_track.h),
                white_uv,
                [0.10, 0.16, 0.24, 0.96],
            );
            let sec_fill_w = sec_track.w * sec_ratio;
            if sec_fill_w > 0.0 {
                self.emit_screen_quad(
                    camera,
                    Vec2::new(sec_track.x, sec_track.y),
                    Vec2::new(sec_fill_w, sec_track.h),
                    white_uv,
                    [0.20, 0.78, 0.94, 1.0],
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(sec_track.x, sec_track.y),
                    Vec2::new(sec_fill_w, (sec_track.h * 0.30).max(2.0)),
                    white_uv,
                    [0.64, 0.95, 1.0, 0.78],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn guide_lookup_scrolling_and_hit_testing() {
        let recipes = (0..10)
            .map(|i| GuideLookupEntry {
                result_item_id: 100 + i as u16,
                result_name: format!("Recipe {i}"),
                result_count: 1,
                required_station: "Work Bench".to_string(),
                ingredients: "Wood x10".to_string(),
            })
            .collect();
        let mut view = GuideLookupView::with_material(9, "Wood", recipes);
        assert_eq!(view.visible_slice().len(), 6);
        assert_eq!(view.max_scroll(), 4);

        let viewport = Vec2::new(1280.0, 720.0);
        let layout = GuideLookupLayout::compute(viewport, 1.0);

        let slot_center = Vec2::new(
            layout.material_slot.x + layout.material_slot.w * 0.5,
            layout.material_slot.y + layout.material_slot.h * 0.5,
        );
        assert_eq!(
            hit_test_guide_lookup(&view, slot_center, viewport, 1.0),
            Some(GuideLookupAction::ClickMaterialSlot)
        );

        let down_center = Vec2::new(
            layout.scroll_down.x + layout.scroll_down.w * 0.5,
            layout.scroll_down.y + layout.scroll_down.h * 0.5,
        );
        assert_eq!(
            hit_test_guide_lookup(&view, down_center, viewport, 1.0),
            Some(GuideLookupAction::ScrollDown)
        );
        view.scroll_down();
        assert_eq!(view.scroll_offset, 1);

        let row0 = layout.recipe_row(0);
        let row0_center = Vec2::new(row0.x + row0.w * 0.5, row0.y + row0.h * 0.5);
        assert_eq!(
            hit_test_guide_lookup(&view, row0_center, viewport, 1.0),
            Some(GuideLookupAction::SelectRecipe(1))
        );

        let close_center = Vec2::new(
            layout.close_button.x + layout.close_button.w * 0.5,
            layout.close_button.y + layout.close_button.h * 0.5,
        );
        assert_eq!(
            hit_test_guide_lookup(&view, close_center, viewport, 1.0),
            Some(GuideLookupAction::Close)
        );

        view.scroll_up();
        assert_eq!(view.scroll_offset, 0);
    }

    #[test]
    fn bestiary_filtering_four_star_tiers_and_hit_testing() {
        let mut view = BestiaryBrowserView {
            open: true,
            total_catalog_entries: 100,
            entries: vec![
                BestiaryBrowserEntry {
                    npc_id: 1,
                    name: "Green Slime".to_string(),
                    kills: 73,
                    sighted: true,
                    chatted: false,
                    is_boss: false,
                    is_town_npc: false,
                    is_event: false,
                    max_hp: 14,
                    defense: 0,
                    damage: 6,
                    coin_value_copper: 25,
                    biome_summary: "Forest".to_string(),
                    drops_summary: "Gel, Slime Staff".to_string(),
                },
                BestiaryBrowserEntry {
                    npc_id: 4,
                    name: "Eye of Cthulhu".to_string(),
                    kills: 1,
                    sighted: true,
                    chatted: false,
                    is_boss: true,
                    is_town_npc: false,
                    is_event: false,
                    max_hp: 2800,
                    defense: 12,
                    damage: 15,
                    coin_value_copper: 30_000,
                    biome_summary: "Night Surface".to_string(),
                    drops_summary: "Demonite Ore, Binoculars".to_string(),
                },
                BestiaryBrowserEntry {
                    npc_id: 22,
                    name: "Guide".to_string(),
                    kills: 0,
                    sighted: true,
                    chatted: true,
                    is_boss: false,
                    is_town_npc: true,
                    is_event: false,
                    max_hp: 250,
                    defense: 15,
                    damage: 10,
                    coin_value_copper: 0,
                    biome_summary: "Forest".to_string(),
                    drops_summary: "Green Cap".to_string(),
                },
                BestiaryBrowserEntry {
                    npc_id: 26,
                    name: "Goblin Peon".to_string(),
                    kills: 0,
                    sighted: false,
                    chatted: false,
                    is_boss: false,
                    is_town_npc: false,
                    is_event: true,
                    max_hp: 60,
                    defense: 4,
                    damage: 12,
                    coin_value_copper: 150,
                    biome_summary: "Goblin Army".to_string(),
                    drops_summary: "Spiky Ball".to_string(),
                },
            ],
            ..Default::default()
        };

        // 4-star unlock tier & banner math
        assert_eq!(view.entries[0].unlock_tier(), 4);
        assert_eq!(view.entries[0].banner_progress(), (23, 50));
        assert_eq!(view.entries[0].banners_earned(), 1);
        assert_eq!(view.entries[1].unlock_tier(), 1);
        assert_eq!(view.entries[2].unlock_tier(), 2); // chatted Town NPC
        assert_eq!(view.entries[3].unlock_tier(), 0); // locked
        assert_eq!(view.unlocked_count(), 3);
        assert!((view.completion_percent() - 3.0).abs() < 1e-4);
        assert_eq!(BestiaryBrowserEntry::format_coin_value(30_000), "3g");
        assert_eq!(
            BestiaryBrowserEntry::format_coin_value(1_020_304),
            "1p 2g 3s 4c"
        );

        // Filter tabs + search query
        assert_eq!(view.filtered_indices(), vec![0, 1, 2, 3]);
        view.filter = BestiaryFilter::Bosses;
        assert_eq!(view.filtered_indices(), vec![1]);
        view.filter = BestiaryFilter::Unlocked;
        assert_eq!(view.filtered_indices(), vec![0, 1, 2]);
        view.search_query = "slime".to_string();
        assert_eq!(view.filtered_indices(), vec![0]);
        view.search_query.clear();

        // Hit-test tab and row selection
        let viewport = Vec2::new(1280.0, 720.0);
        let layout = BestiaryLayout::compute(viewport, 1.0);
        let bosses_tab = layout.tabs[2];
        assert_eq!(
            hit_test_bestiary(
                &view,
                Vec2::new(bosses_tab.x + 10.0, bosses_tab.y + 10.0),
                viewport,
                1.0
            ),
            Some(BestiaryAction::SelectFilter(BestiaryFilter::Bosses))
        );
        let row0 = layout.row_rect(0);
        assert_eq!(
            hit_test_bestiary(
                &view,
                Vec2::new(row0.x + 10.0, row0.y + 10.0),
                viewport,
                1.0
            ),
            Some(BestiaryAction::SelectEntry(0))
        );
    }

    #[test]
    fn journey_powers_research_duplication_and_action_hit_tests() {
        let mut powers = JourneyPowersState::new();
        // Delegates directly to terraria_items::full_catalog::lookup_research_count across all 6,144 items
        for id in [2u16, 8, 9, 22, 327, 4017, 4871, 4956] {
            assert_eq!(
                JourneyPowersState::research_required(id),
                u32::from(terraria_items::full_catalog::lookup_research_count(id))
            );
        }
        assert_eq!(JourneyPowersState::research_required(327), 3); // Golden Key
        assert_eq!(JourneyPowersState::research_required(4017), 5); // Chocolate Chip Cookie
        assert_eq!(JourneyPowersState::research_required(4871), 25); // Vanity Tree Sakura Seed
        assert_eq!(JourneyPowersState::research_required(4956), 1); // Zenith

        assert!(!powers.is_unlocked(4871)); // Requires 25
        let partial = powers.research_item(4871, 10);
        assert!(!partial.is_unlocked);
        assert!(!partial.newly_unlocked);
        assert_eq!(partial.total_researched, 10);
        assert_eq!(partial.required, 25);

        let complete = powers.research_item(4871, 20);
        assert!(complete.is_unlocked);
        assert!(complete.newly_unlocked);
        assert_eq!(complete.total_researched, 25);

        // Repeat research does not re-trigger newly_unlocked
        let repeat = powers.research_item(4871, 5);
        assert!(repeat.is_unlocked);
        assert!(!repeat.newly_unlocked);

        powers.research_item(4956, 1);
        assert_eq!(powers.duplication_unlocked_ids(), vec![4871, 4956]);

        // Hit-testing every interactive Journey power category
        let viewport = Vec2::new(1280.0, 720.0);
        let layout = JourneyPowersLayout::compute(viewport, 1.0);
        let center = |r: UiRect| Vec2::new(r.x + r.w * 0.5, r.y + r.h * 0.5);

        let action = hit_test_journey_powers(&powers, center(layout.god_mode_btn), viewport, 1.0);
        assert_eq!(action, Some(JourneyPowerAction::ToggleGodMode));
        powers.apply_action(action.unwrap());
        assert!(powers.god_mode);

        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.time_presets[1]), viewport, 1.0),
            Some(JourneyPowerAction::SetTimePreset(JourneyTimePreset::Noon))
        );
        assert_eq!(JourneyTimePreset::Noon.terraria_time(), (true, 27_000.0));
        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.time_24x_btn), viewport, 1.0),
            Some(JourneyPowerAction::SetTimeRate(24.0))
        );
        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.infection_btn), viewport, 1.0),
            Some(JourneyPowerAction::ToggleDisableInfectionSpread)
        );
        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.difficulty_presets[3]), viewport, 1.0),
            Some(JourneyPowerAction::SetDifficulty(3.0))
        );
        assert_eq!(
            hit_test_journey_powers(
                &powers,
                center(layout.duplication_slot_rect(1)),
                viewport,
                1.0
            ),
            Some(JourneyPowerAction::DuplicateItem(4956))
        );

        // Weather classification
        powers.apply_action(JourneyPowerAction::SetRainStrength(0.85));
        assert_eq!(powers.weather_kind(), JourneyWeatherKind::Monsoon);

        // Continuous slider & freeze toggle hit-tests
        if let Some(JourneyPowerAction::SetWindSpeed(w)) =
            hit_test_journey_powers(&powers, center(layout.wind_slider), viewport, 1.0)
        {
            assert!(w.abs() < 0.05);
        } else {
            panic!("expected SetWindSpeed hit on wind slider");
        }
        if let Some(JourneyPowerAction::SetSpawnRate(rate)) =
            hit_test_journey_powers(&powers, center(layout.spawn_slider), viewport, 1.0)
        {
            assert!((rate - 5.0).abs() < 0.2);
        } else {
            panic!("expected SetSpawnRate hit on spawn slider");
        }
        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.freeze_wind_btn), viewport, 1.0),
            Some(JourneyPowerAction::ToggleFreezeWind)
        );
        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.freeze_rain_btn), viewport, 1.0),
            Some(JourneyPowerAction::ToggleFreezeRain)
        );
        assert_eq!(
            hit_test_journey_powers(&powers, center(layout.close_button), viewport, 1.0),
            Some(JourneyPowerAction::Close)
        );
    }

    #[test]
    fn all_115_achievements_toasts_and_24_emotes_are_complete() {
        assert_eq!(TERRARIA_ACHIEVEMENT_COUNT, 115);
        assert_eq!(ACHIEVEMENT_CATALOG.len(), 115);
        assert_eq!(EmoteKind::ALL.len(), 24);

        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for def in &ACHIEVEMENT_CATALOG {
            assert!(!def.id.is_empty());
            assert!(!def.name.is_empty());
            assert!(!def.description.is_empty());
            assert!(ids.insert(def.id), "duplicate achievement id: {}", def.id);
            assert!(
                names.insert(def.name),
                "duplicate achievement name: {}",
                def.name
            );
        }

        // Verify iconic milestones explicitly exist
        for key in [
            "TIMBER",
            "BENCHED",
            "NO_HOBO",
            "STOP_HAMMER_TIME",
            "EYE_ON_YOU",
            "WORM_FODDER",
            "MASTERMIND",
            "SMASHING_POPPET",
            "IT_CAN_TALK",
            "INTO_ORBIT",
            "ROCK_BOTTOM",
            "STILL_HUNGRY",
            "ITS_HARD",
            "BEGONE_EVIL",
            "EXTRA_SHINY",
            "MECHA_MAYHEM",
            "THE_GREAT_SOUTHERN_PLANTKILL",
            "TEMPLE_RAIDER",
            "LIHZAHRDIAN_IDOL",
            "FISH_OUT_OF_WATER",
            "SLAYER_OF_WORLDS",
            "CHAMPION_OF_TERRARIA",
            "INFINITY_PLUS_ONE_SWORD",
            "BOOTS_OF_THE_HERO",
            "TORCH_GOD",
            "DEAD_MEN_TELL_NO_TALES",
        ] {
            assert!(
                AchievementTracker::find(key).is_some(),
                "missing expected achievement: {key}"
            );
        }

        // Unlocking, duplicate protection, completion %, and queued toast lifecycle
        let mut tracker = AchievementTracker::new();
        assert_eq!(tracker.unlocked_count(), 0);
        assert!(tracker.unlock("TIMBER"));
        assert!(!tracker.unlock("TIMBER")); // duplicate does not re-trigger
        assert!(tracker.unlock("Champion of Terraria"));
        assert_eq!(tracker.unlocked_count(), 2);
        assert!((tracker.completion_percent() - (200.0 / 115.0)).abs() < 1e-4);

        assert_eq!(tracker.active_toast().unwrap().achievement_id, "TIMBER");
        for _ in 0..AchievementToast::DEFAULT_TICKS {
            tracker.tick_toasts();
        }
        // Second queued toast automatically takes over
        assert_eq!(
            tracker.active_toast().unwrap().achievement_id,
            "CHAMPION_OF_TERRARIA"
        );
        for _ in 0..AchievementToast::DEFAULT_TICKS {
            tracker.tick_toasts();
        }
        assert!(tracker.active_toast().is_none());

        // Emote wheel hit-testing for all 24 slots
        let viewport = Vec2::new(1280.0, 720.0);
        let layout = AchievementsPanelLayout::compute(viewport, 1.0);
        for (idx, &expected) in EmoteKind::ALL.iter().enumerate() {
            let cell = layout.emote_cell_rect(idx);
            let hit = hit_test_emote_wheel(
                Vec2::new(cell.x + cell.w * 0.5, cell.y + cell.h * 0.5),
                viewport,
                1.0,
            );
            assert_eq!(hit, Some(expected));
        }

        // Achievements panel hit-testing (filter tabs, emote toggle, scroll, close)
        let panel_view = AchievementsPanelView {
            open: true,
            tracker: &tracker,
            filter: AchievementFilter::All,
            scroll_offset: 0,
            visible_rows: 7,
            show_emote_wheel: false,
            active_emote: None,
        };
        let center = |r: UiRect| Vec2::new(r.x + r.w * 0.5, r.y + r.h * 0.5);
        assert_eq!(
            hit_test_achievements_panel(&panel_view, center(layout.tabs[2]), viewport, 1.0),
            Some(AchievementsPanelAction::SelectFilter(
                AchievementFilter::Slayer
            ))
        );
        assert_eq!(
            hit_test_achievements_panel(
                &panel_view,
                center(layout.emote_toggle_btn),
                viewport,
                1.0
            ),
            Some(AchievementsPanelAction::ToggleEmoteWheel)
        );
        assert_eq!(
            hit_test_achievements_panel(&panel_view, center(layout.scroll_down), viewport, 1.0),
            Some(AchievementsPanelAction::ScrollDown)
        );
        assert_eq!(
            hit_test_achievements_panel(&panel_view, center(layout.close_button), viewport, 1.0),
            Some(AchievementsPanelAction::Close)
        );
    }

    #[test]
    fn fullscreen_map_pylon_pin_hit_testing_rect_and_view() {
        let pins = MapOverlayPins {
            pylons: vec![
                MapPylonPin::new(PylonKind::Forest, TilePos::new(1000, 300), true),
                MapPylonPin::new(PylonKind::Ocean, TilePos::new(3900, 320), true),
                MapPylonPin::new(PylonKind::Cavern, TilePos::new(2100, 900), false),
            ],
            entities: vec![MapEntityPin {
                kind: MapPinKind::Boss,
                tile_pos: Vec2::new(2100.0, 260.0),
                label: "Eye of Cthulhu".to_string(),
                color: [0.95, 0.2, 0.2, 1.0],
            }],
            hovered_pylon: None,
        };

        // 1. Linear map_rect projection hit-test
        let map_rect = [100.0, 50.0, 1000.0, 600.0];
        let world_tiles = (4200, 1200);
        let ocean_click = Vec2::new(
            100.0 + (3900.5 / 4200.0) * 1000.0 + 3.0,
            50.0 + (320.5 / 1200.0) * 600.0 - 2.0,
        );
        assert_eq!(
            hit_test_map_pylon(ocean_click, map_rect, world_tiles, &pins),
            Some(1)
        );
        assert_eq!(
            hit_test_map_pylon(Vec2::new(10.0, 10.0), map_rect, world_tiles, &pins),
            None
        );

        // 2. MapView pan/zoom projection hit-test
        let viewport = Vec2::new(1280.0, 720.0);
        let map_view = MapView::centered(TilePos::new(1000, 300));
        let forest_screen = map_view.pixel_at(Vec2::new(1000.5, 300.5), viewport);
        assert_eq!(
            hit_test_map_pylon_with_view(
                forest_screen + Vec2::new(4.0, -4.0),
                &map_view,
                viewport,
                &pins
            ),
            Some(0)
        );

        // Distinct biome colors across all 9 Pylons
        let colors: Vec<[f32; 4]> = PylonKind::ALL
            .iter()
            .map(|&k| pylon_biome_color(k))
            .collect();
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(colors[i], colors[j]);
            }
        }
    }

    #[test]
    fn info_hud_readout_preserves_canonical_order_for_all_12_lines() {
        let empty = InfoHudReadout::default();
        assert!(empty.active_lines().is_empty());

        let full = InfoHudReadout {
            time_text: Some("12:00 PM".to_string()),
            weather_text: Some("Clear, Wind 5 mph".to_string()),
            moon_phase_text: Some("Full Moon".to_string()),
            fishing_power_text: Some("Fishing Power: 50%".to_string()),
            metal_detector_text: Some("Life Crystal nearby!".to_string()),
            stopwatch_text: Some("25 mph".to_string()),
            dps_text: Some("150 DPS".to_string()),
            tally_text: Some("Zombie: 12".to_string()),
            lifeform_text: Some("Nymph".to_string()),
            radar_text: Some("3 enemies nearby".to_string()),
            depth_text: Some("42' Surface".to_string()),
            compass_text: Some("120' East".to_string()),
        };
        let lines = full.active_lines();
        assert_eq!(lines.len(), 12);
        assert_eq!(lines[0], "12:00 PM");
        assert_eq!(lines[11], "120' East");
    }

    #[test]
    fn boss_health_bar_and_invasion_banner_views_and_non_overlapping_hud_layout() {
        let boss = BossHealthBarView {
            name: "Eye of Cthulhu".to_string(),
            hp: 1400.0,
            max_hp: 2800.0,
            boss_head_id: Some(0),
            accent_color: [0.86, 0.18, 0.26, 1.0],
        };
        assert!((boss.hp_ratio() - 0.5).abs() < 1e-6);
        assert_eq!(boss.label_text(), "Eye of Cthulhu  1400 / 2800");

        let zero_boss = BossHealthBarView {
            name: "Invalid".to_string(),
            hp: -10.0,
            max_hp: 0.0,
            ..Default::default()
        };
        assert_eq!(zero_boss.hp_ratio(), 0.0);

        let ooa = InvasionBannerView {
            title: "Old One's Army".to_string(),
            progress_pct: 65.0,
            wave: Some(5),
            secondary_label: Some("Eternia Crystal".to_string()),
            secondary_pct: Some(0.82),
            accent_color: [0.68, 0.28, 0.90, 1.0],
        };
        assert!((ooa.primary_ratio() - 0.65).abs() < 1e-5);
        assert!((ooa.secondary_ratio().unwrap() - 0.82).abs() < 1e-5);
        assert_eq!(ooa.header_text(), "Old One's Army - Wave 5");

        let goblins = InvasionBannerView {
            title: "Goblin Army".to_string(),
            progress_pct: 0.42,
            wave: None,
            secondary_label: None,
            secondary_pct: None,
            accent_color: [0.72, 0.28, 0.88, 1.0],
        };
        assert!((goblins.primary_ratio() - 0.42).abs() < 1e-5);
        assert_eq!(goblins.header_text(), "Goblin Army");
        assert!(goblins.secondary_ratio().is_none());

        // Verify bottom-center Boss Bar and bottom-right Invasion Banner never collide with each other,
        // the top-left hotbar, or the top-right minimap across standard desktop viewports.
        for viewport in [Vec2::new(1280.0, 720.0), Vec2::new(1920.0, 1080.0)] {
            let boss_layout = BossHealthBarLayout::compute(viewport, 1.0);
            let banner_layout = InvasionBannerLayout::compute(viewport, 1.0, true);
            assert!(banner_layout.secondary_track.is_some());
            assert!(
                boss_layout.frame.x + boss_layout.frame.w < banner_layout.panel.x,
                "boss bar {:?} overlaps invasion banner {:?} at {viewport:?}",
                boss_layout.frame,
                banner_layout.panel
            );
            assert!(boss_layout.frame.y > 300.0);
            assert!(banner_layout.panel.y > 300.0);
        }
    }
}
