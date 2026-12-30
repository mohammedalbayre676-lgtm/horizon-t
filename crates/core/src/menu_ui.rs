//! Complete Horizon-T frontend & pause menu state machine.

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Frontend application title displayed on the Main Menu.
pub const APP_TITLE: &str = "HORIZON-T";
/// Frontend version tag for Horizon-T.
pub const APP_VERSION: &str = "v1.4.5.0";
/// Maximum number of player/world entries displayed simultaneously in scrollable lists.
pub const MAX_VISIBLE_LIST_ROWS: usize = 6;
/// Row label indicating hidden list entries above the current scroll window.
pub const SCROLL_MORE_ABOVE_LABEL: &str = "[More above...]";
/// Row label indicating hidden list entries below the current scroll window.
pub const SCROLL_MORE_BELOW_LABEL: &str = "[More below...]";

/// Shared screen-space geometry for drawing and clicking menu rows.
#[derive(Debug, Clone, Copy)]
pub struct MenuLayout {
    pub title_y: f32,
    pub status_y: f32,
    pub scale: f32,
    row_origin: Vec2,
    row_size: Vec2,
    row_stride: f32,
    rows: usize,
}

impl MenuLayout {
    pub fn new(viewport: Vec2, rows: usize) -> Self {
        Self::new_scaled(viewport, rows, 1.0)
    }

    pub fn new_scaled(viewport: Vec2, rows: usize, ui_scale: f32) -> Self {
        let requested_scale = if ui_scale.is_finite() {
            ui_scale.clamp(0.75, 1.5)
        } else {
            1.0
        };
        let preferred_width = 420.0_f32;
        let preferred_stride = 52.0;
        let preferred_height = 104.0 + rows as f32 * preferred_stride + 40.0;
        let max_fit_scale = (viewport.y - 16.0).max(1.0) / preferred_height;
        let scale = requested_scale.min(max_fit_scale);
        let title_y = (viewport.y * 0.12)
            .max(36.0)
            .min((viewport.y - 8.0 - preferred_height * scale).max(0.0));
        let width = (preferred_width * requested_scale).min((viewport.x * 0.92_f32).max(1.0));
        let row_y = title_y + 104.0 * scale;
        let row_stride = preferred_stride * scale;
        Self {
            title_y,
            status_y: row_y + rows as f32 * row_stride + 16.0 * scale,
            scale,
            row_origin: Vec2::new((viewport.x - width) * 0.5, row_y),
            row_size: Vec2::new(width, 42.0 * scale),
            row_stride,
            rows,
        }
    }

    pub fn row(&self, index: usize) -> (Vec2, Vec2) {
        (
            self.row_origin + Vec2::new(0.0, index as f32 * self.row_stride),
            self.row_size,
        )
    }

    pub fn row_at(&self, cursor: Vec2) -> Option<usize> {
        (0..self.rows).find(|&index| {
            let (origin, size) = self.row(index);
            cursor.cmpge(origin).all() && cursor.cmplt(origin + size).all()
        })
    }
}

/// Active menu screen in the frontend or in-game pause overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuScreen {
    MainMenu,
    PlayerSelect,
    PlayerCreate,
    WorldSelect,
    WorldCreate,
    MultiplayerMenu,
    MultiplayerHost,
    MultiplayerJoin,
    Settings,
    Credits,
    PauseMenu,
    ConfirmSave,
}

/// Summary entry for a selectable player character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerMenuEntry {
    pub name: String,
    pub difficulty_label: String,
    pub max_hp: i32,
    pub max_mana: i32,
    pub path: Option<String>,
}

/// Summary entry for a selectable world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldMenuEntry {
    pub name: String,
    pub size_label: String,
    pub difficulty_label: String,
    pub evil_label: String,
    pub path: Option<String>,
    pub is_protected: bool,
}

/// Persistent player-facing settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameSettings {
    pub music_volume: f32,
    pub sound_volume: f32,
    pub parallax_enabled: bool,
    pub vsync_enabled: bool,
    pub ui_scale: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            music_volume: 0.75,
            sound_volume: 1.0,
            parallax_enabled: true,
            vsync_enabled: true,
            ui_scale: 1.0,
        }
    }
}

/// High-level action emitted by menu interactions for the runtime to execute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    None,
    PlaySoundTick,
    ApplySettings,
    EnterSinglePlayer {
        player_idx: usize,
        world_idx: usize,
    },
    CreatePlayer {
        name: String,
        difficulty: u8,
    },
    CreateWorld {
        name: String,
        seed: String,
        size: u8,
        difficulty: u8,
        crimson: bool,
    },
    HostMultiplayer {
        bind_addr: String,
        password: String,
        world_idx: Option<usize>,
    },
    JoinMultiplayer {
        connect_addr: String,
        password: String,
    },
    ResumeGame,
    RequestSaveAndExit,
    SaveAndExitToMenu,
    ExitApplication,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListRowKind {
    MoreAbove,
    EmptyPlaceholder,
    Entry(usize),
    MoreBelow,
    PlaySelected,
    CreateNew,
    Back,
}

fn build_list_rows(item_count: usize, scroll_offset: usize) -> Vec<ListRowKind> {
    let mut rows = Vec::new();
    if item_count == 0 {
        rows.push(ListRowKind::EmptyPlaceholder);
    } else {
        let max_offset = item_count.saturating_sub(MAX_VISIBLE_LIST_ROWS);
        let offset = scroll_offset.min(max_offset);
        let visible = item_count.min(MAX_VISIBLE_LIST_ROWS);
        if offset > 0 {
            rows.push(ListRowKind::MoreAbove);
        }
        for i in offset..(offset + visible) {
            rows.push(ListRowKind::Entry(i));
        }
        if offset + visible < item_count {
            rows.push(ListRowKind::MoreBelow);
        }
    }
    rows.push(ListRowKind::PlaySelected);
    rows.push(ListRowKind::CreateNew);
    rows.push(ListRowKind::Back);
    rows
}

/// Complete state of the frontend & pause menus.
#[derive(Debug, Clone)]
pub struct MenuState {
    pub screen: MenuScreen,
    pub previous_screen: MenuScreen,
    pub selected_idx: usize,
    pub status_message: String,
    pub players: Vec<PlayerMenuEntry>,
    pub selected_player: usize,
    pub player_scroll_offset: usize,
    pub worlds: Vec<WorldMenuEntry>,
    pub selected_world: usize,
    pub world_scroll_offset: usize,
    // Player creation fields
    pub new_player_name: String,
    pub new_player_difficulty: u8, // 0 Classic, 1 Mediumcore, 2 Hardcore, 3 Journey
    // World creation fields
    pub new_world_name: String,
    pub new_world_seed: String,
    pub new_world_size: u8,       // 0 Small, 1 Medium, 2 Large
    pub new_world_difficulty: u8, // 0 Classic, 1 Expert, 2 Master, 3 Journey
    pub new_world_crimson: bool,
    // Multiplayer fields
    pub host_world_idx: usize,
    pub mp_host_addr: String,
    pub mp_join_addr: String,
    pub mp_password: String,
    pub mp_return_to_host: bool,
    pub multiplayer_guest: bool,
    // Settings
    pub settings: GameSettings,
    pub in_game: bool,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            screen: MenuScreen::MainMenu,
            previous_screen: MenuScreen::MainMenu,
            selected_idx: 0,
            status_message: String::new(),
            players: Vec::new(),
            selected_player: 0,
            player_scroll_offset: 0,
            worlds: Vec::new(),
            selected_world: 0,
            world_scroll_offset: 0,
            new_player_name: "Hero".to_string(),
            new_player_difficulty: 0,
            new_world_name: "New Horizon".to_string(),
            new_world_seed: "1450".to_string(),
            new_world_size: 0,
            new_world_difficulty: 0,
            new_world_crimson: false,
            host_world_idx: 0,
            mp_host_addr: "127.0.0.1:7777".to_string(),
            mp_join_addr: "127.0.0.1:7777".to_string(),
            mp_password: String::new(),
            mp_return_to_host: false,
            multiplayer_guest: false,
            settings: GameSettings::default(),
            in_game: false,
        }
    }
}

impl MenuState {
    /// Returns the configured non-empty multiplayer host password, if any.
    pub fn host_password(&self) -> Option<&str> {
        (!self.mp_password.is_empty()).then_some(self.mp_password.as_str())
    }

    fn masked_password(&self) -> String {
        if self.mp_password.is_empty() {
            "(none)".to_string()
        } else {
            "*".repeat(self.mp_password.chars().count())
        }
    }

    /// Returns indices into `self.worlds` for owned (non-protected) worlds eligible to host.
    fn hostable_world_indices(&self) -> Vec<usize> {
        self.worlds
            .iter()
            .enumerate()
            .filter_map(|(i, w)| (!w.is_protected).then_some(i))
            .collect()
    }

    /// Resolves `self.host_world_idx` into `Some(world_idx)` in `self.worlds`, or `None` for
    /// `"Create New World"`.
    pub fn selected_host_world(&self) -> Option<usize> {
        let hostable = self.hostable_world_indices();
        hostable.get(self.host_world_idx).copied()
    }

    /// Computes screen-space menu row geometry for an explicit row count honoring `settings.ui_scale`.
    pub fn layout_for_rows(&self, viewport: (f32, f32), rows: usize) -> MenuLayout {
        MenuLayout::new_scaled(
            Vec2::new(viewport.0, viewport.1),
            rows,
            self.settings.ui_scale,
        )
    }

    /// Computes screen-space menu row geometry honoring `settings.ui_scale`.
    pub fn layout(&self, viewport: Vec2) -> MenuLayout {
        self.layout_for_rows((viewport.x, viewport.y), self.visible_items().1.len())
    }

    /// Hit-tests screen-space cursor coordinates against the active screen's scaled menu rows.
    pub fn hit_test(&self, viewport: (f32, f32), cursor_x: f32, cursor_y: f32) -> Option<usize> {
        let rows = self.visible_items().1.len();
        self.layout_for_rows(viewport, rows)
            .row_at(Vec2::new(cursor_x, cursor_y))
    }

    pub fn row_at(&self, viewport: Vec2, cursor: Vec2) -> Option<usize> {
        self.hit_test((viewport.x, viewport.y), cursor.x, cursor.y)
    }

    /// Returns the title and button labels for the active screen.
    pub fn visible_items(&self) -> (&'static str, Vec<String>) {
        match self.screen {
            MenuScreen::MainMenu => (
                APP_TITLE,
                vec![
                    "Single Player".to_string(),
                    "Multiplayer".to_string(),
                    "Settings".to_string(),
                    "Credits".to_string(),
                    "Exit".to_string(),
                ],
            ),
            MenuScreen::PlayerSelect => {
                let rows = build_list_rows(self.players.len(), self.player_scroll_offset);
                let total = self.players.len();
                let items = rows
                    .into_iter()
                    .map(|kind| match kind {
                        ListRowKind::MoreAbove => SCROLL_MORE_ABOVE_LABEL.to_string(),
                        ListRowKind::EmptyPlaceholder => "Player: None".to_string(),
                        ListRowKind::Entry(i) => {
                            let p = &self.players[i];
                            let marker = if i == self.selected_player { "* " } else { "" };
                            format!(
                                "{marker}Player {} of {total}: {} ({})",
                                i + 1,
                                p.name,
                                p.difficulty_label
                            )
                        }
                        ListRowKind::MoreBelow => SCROLL_MORE_BELOW_LABEL.to_string(),
                        ListRowKind::PlaySelected => "Play Selected Player".to_string(),
                        ListRowKind::CreateNew => "New Player".to_string(),
                        ListRowKind::Back => "Back".to_string(),
                    })
                    .collect();
                ("SELECT PLAYER", items)
            }
            MenuScreen::PlayerCreate => {
                let diff = match self.new_player_difficulty {
                    1 => "Mediumcore",
                    2 => "Hardcore",
                    3 => "Journey",
                    _ => "Classic",
                };
                (
                    "CREATE PLAYER",
                    vec![
                        format!("Name: {}_", self.new_player_name),
                        format!("Difficulty: {}", diff),
                        "Create".to_string(),
                        "Back".to_string(),
                    ],
                )
            }
            MenuScreen::WorldSelect => {
                let rows = build_list_rows(self.worlds.len(), self.world_scroll_offset);
                let total = self.worlds.len();
                let items = rows
                    .into_iter()
                    .map(|kind| match kind {
                        ListRowKind::MoreAbove => SCROLL_MORE_ABOVE_LABEL.to_string(),
                        ListRowKind::EmptyPlaceholder => "World: None".to_string(),
                        ListRowKind::Entry(i) => {
                            let w = &self.worlds[i];
                            let marker = if i == self.selected_world { "* " } else { "" };
                            let source = if w.is_protected {
                                " [Read-only source]"
                            } else {
                                ""
                            };
                            format!(
                                "{marker}World {} of {total}: {}{} ({})",
                                i + 1,
                                w.name,
                                source,
                                w.size_label
                            )
                        }
                        ListRowKind::MoreBelow => SCROLL_MORE_BELOW_LABEL.to_string(),
                        ListRowKind::PlaySelected => "Play Selected World".to_string(),
                        ListRowKind::CreateNew => "New World".to_string(),
                        ListRowKind::Back => "Back".to_string(),
                    })
                    .collect();
                ("SELECT WORLD", items)
            }
            MenuScreen::WorldCreate => {
                let size = match self.new_world_size {
                    1 => "Medium",
                    2 => "Large",
                    _ => "Small",
                };
                let diff = match self.new_world_difficulty {
                    1 => "Expert",
                    2 => "Master",
                    3 => "Journey",
                    _ => "Classic",
                };
                let evil = if self.new_world_crimson {
                    "Crimson"
                } else {
                    "Corruption"
                };
                (
                    "CREATE WORLD",
                    vec![
                        format!("Name: {}_", self.new_world_name),
                        format!("Seed: {}_", self.new_world_seed),
                        format!("Size: {}", size),
                        format!("Difficulty: {}", diff),
                        format!("Evil: {}", evil),
                        "Create & Play".to_string(),
                        "Back".to_string(),
                    ],
                )
            }
            MenuScreen::MultiplayerMenu => (
                "MULTIPLAYER",
                vec![
                    "Host & Play".to_string(),
                    "Join via IP".to_string(),
                    "Back".to_string(),
                ],
            ),
            MenuScreen::MultiplayerHost => {
                let world_label = match self.selected_host_world() {
                    Some(world_idx) => format!("World: {}", self.worlds[world_idx].name),
                    None => "World: Create New World".to_string(),
                };
                (
                    "HOST & PLAY",
                    vec![
                        world_label,
                        format!("Bind Address: {}_", self.mp_host_addr),
                        format!("Password: {}", self.masked_password()),
                        "Start Server".to_string(),
                        "Back".to_string(),
                    ],
                )
            }
            MenuScreen::MultiplayerJoin => (
                "JOIN SERVER",
                vec![
                    format!("Address: {}_", self.mp_join_addr),
                    format!("Password: {}", self.masked_password()),
                    "Connect".to_string(),
                    "Back".to_string(),
                ],
            ),
            MenuScreen::Settings => (
                "SETTINGS",
                vec![
                    format!(
                        "Music Volume: {}%",
                        (self.settings.music_volume * 100.0) as i32
                    ),
                    format!(
                        "Sound Volume: {}%",
                        (self.settings.sound_volume * 100.0) as i32
                    ),
                    format!(
                        "Parallax: {}",
                        if self.settings.parallax_enabled {
                            "On"
                        } else {
                            "Off"
                        }
                    ),
                    format!(
                        "VSync: {}",
                        if self.settings.vsync_enabled {
                            "On"
                        } else {
                            "Off"
                        }
                    ),
                    "Reset Defaults".to_string(),
                    "Back".to_string(),
                ],
            ),
            MenuScreen::Credits => (
                "CREDITS",
                vec![
                    "Horizon-T — Clean-Room Rust Sandbox Engine".to_string(),
                    "Engine & Gameplay: Project Horizon-T Contributors".to_string(),
                    "Tile Framing Reference: TerraFirma (MIT)".to_string(),
                    "Player Format References: Gopheria & Terraria-Plr-Editor".to_string(),
                    "Back".to_string(),
                ],
            ),
            MenuScreen::ConfirmSave => (
                "REPLACE EXISTING WORLD?",
                vec!["Save with backup".into(), "Cancel".into()],
            ),
            MenuScreen::PauseMenu => (
                "PAUSED",
                vec![
                    "Resume".to_string(),
                    "Settings".to_string(),
                    if self.multiplayer_guest {
                        "Disconnect"
                    } else {
                        "Save & Exit"
                    }
                    .to_string(),
                ],
            ),
        }
    }

    fn move_list_down(
        item_count: usize,
        scroll_offset: &mut usize,
        selected_item: &mut usize,
        selected_idx: &mut usize,
    ) {
        let max_offset = item_count.saturating_sub(MAX_VISIBLE_LIST_ROWS);
        *scroll_offset = (*scroll_offset).min(max_offset);
        let rows = build_list_rows(item_count, *scroll_offset);
        if rows.is_empty() {
            return;
        }
        let current = (*selected_idx).min(rows.len() - 1);
        match rows[current] {
            ListRowKind::Entry(i) => {
                if i + 1 < item_count && rows.get(current + 1) == Some(&ListRowKind::MoreBelow) {
                    *scroll_offset = (*scroll_offset + 1).min(max_offset);
                    let updated = build_list_rows(item_count, *scroll_offset);
                    if let Some(pos) = updated.iter().position(|&r| r == ListRowKind::Entry(i + 1))
                    {
                        *selected_idx = pos;
                    }
                    *selected_item = i + 1;
                    return;
                }
                let next = (current + 1) % rows.len();
                *selected_idx = next;
                if let ListRowKind::Entry(next_item) = rows[next] {
                    *selected_item = next_item;
                }
            }
            ListRowKind::Back => {
                *scroll_offset = 0;
                *selected_idx = 0;
                if item_count > 0 {
                    *selected_item = 0;
                }
            }
            _ => {
                let next = (current + 1) % rows.len();
                *selected_idx = next;
                if let ListRowKind::Entry(next_item) = rows[next] {
                    *selected_item = next_item;
                }
            }
        }
    }

    fn move_list_up(
        item_count: usize,
        scroll_offset: &mut usize,
        selected_item: &mut usize,
        selected_idx: &mut usize,
    ) {
        let max_offset = item_count.saturating_sub(MAX_VISIBLE_LIST_ROWS);
        *scroll_offset = (*scroll_offset).min(max_offset);
        let rows = build_list_rows(item_count, *scroll_offset);
        if rows.is_empty() {
            return;
        }
        let current = (*selected_idx).min(rows.len() - 1);
        match rows[current] {
            ListRowKind::Entry(i) => {
                if i > 0 && current > 0 && rows.get(current - 1) == Some(&ListRowKind::MoreAbove) {
                    *scroll_offset = scroll_offset.saturating_sub(1);
                    let updated = build_list_rows(item_count, *scroll_offset);
                    if let Some(pos) = updated.iter().position(|&r| r == ListRowKind::Entry(i - 1))
                    {
                        *selected_idx = pos;
                    }
                    *selected_item = i - 1;
                    return;
                }
                if current == 0 {
                    *selected_idx = rows.len() - 1;
                } else {
                    *selected_idx = current - 1;
                    if let ListRowKind::Entry(prev_item) = rows[*selected_idx] {
                        *selected_item = prev_item;
                    }
                }
            }
            ListRowKind::PlaySelected
                if current >= 2 && rows.get(current - 1) == Some(&ListRowKind::MoreBelow) =>
            {
                *selected_idx = current - 2;
                if let ListRowKind::Entry(prev_item) = rows[*selected_idx] {
                    *selected_item = prev_item;
                }
            }
            _ => {
                if current == 0 {
                    *selected_idx = rows.len() - 1;
                } else {
                    *selected_idx = current - 1;
                    if let ListRowKind::Entry(prev_item) = rows[*selected_idx] {
                        *selected_item = prev_item;
                    }
                }
            }
        }
    }

    /// Scrolls the active `PlayerSelect` or `WorldSelect` list window up by one entry.
    pub fn scroll_list_up(&mut self) {
        match self.screen {
            MenuScreen::PlayerSelect => {
                self.player_scroll_offset = self.player_scroll_offset.saturating_sub(1);
                let len = build_list_rows(self.players.len(), self.player_scroll_offset).len();
                self.selected_idx = self.selected_idx.min(len.saturating_sub(1));
            }
            MenuScreen::WorldSelect => {
                self.world_scroll_offset = self.world_scroll_offset.saturating_sub(1);
                let len = build_list_rows(self.worlds.len(), self.world_scroll_offset).len();
                self.selected_idx = self.selected_idx.min(len.saturating_sub(1));
            }
            _ => {}
        }
    }

    /// Scrolls the active `PlayerSelect` or `WorldSelect` list window down by one entry.
    pub fn scroll_list_down(&mut self) {
        match self.screen {
            MenuScreen::PlayerSelect => {
                let max_offset = self.players.len().saturating_sub(MAX_VISIBLE_LIST_ROWS);
                self.player_scroll_offset = (self.player_scroll_offset + 1).min(max_offset);
                let len = build_list_rows(self.players.len(), self.player_scroll_offset).len();
                self.selected_idx = self.selected_idx.min(len.saturating_sub(1));
            }
            MenuScreen::WorldSelect => {
                let max_offset = self.worlds.len().saturating_sub(MAX_VISIBLE_LIST_ROWS);
                self.world_scroll_offset = (self.world_scroll_offset + 1).min(max_offset);
                let len = build_list_rows(self.worlds.len(), self.world_scroll_offset).len();
                self.selected_idx = self.selected_idx.min(len.saturating_sub(1));
            }
            _ => {}
        }
    }

    pub fn move_up(&mut self) {
        match self.screen {
            MenuScreen::PlayerSelect => {
                let count = self.players.len();
                Self::move_list_up(
                    count,
                    &mut self.player_scroll_offset,
                    &mut self.selected_player,
                    &mut self.selected_idx,
                );
            }
            MenuScreen::WorldSelect => {
                let count = self.worlds.len();
                Self::move_list_up(
                    count,
                    &mut self.world_scroll_offset,
                    &mut self.selected_world,
                    &mut self.selected_idx,
                );
            }
            _ => {
                let (_, items) = self.visible_items();
                if !items.is_empty() {
                    self.selected_idx = if self.selected_idx == 0 {
                        items.len() - 1
                    } else {
                        self.selected_idx - 1
                    };
                }
            }
        }
    }

    pub fn move_down(&mut self) {
        match self.screen {
            MenuScreen::PlayerSelect => {
                let count = self.players.len();
                Self::move_list_down(
                    count,
                    &mut self.player_scroll_offset,
                    &mut self.selected_player,
                    &mut self.selected_idx,
                );
            }
            MenuScreen::WorldSelect => {
                let count = self.worlds.len();
                Self::move_list_down(
                    count,
                    &mut self.world_scroll_offset,
                    &mut self.selected_world,
                    &mut self.selected_idx,
                );
            }
            _ => {
                let (_, items) = self.visible_items();
                if !items.is_empty() {
                    self.selected_idx = (self.selected_idx + 1) % items.len();
                }
            }
        }
    }

    /// Decrements/cycles the currently selected option row to the left.
    pub fn move_left(&mut self) -> MenuAction {
        match (self.screen, self.selected_idx) {
            (MenuScreen::MultiplayerHost, 0) => {
                let choices = self.hostable_world_indices().len() + 1;
                let current = self.host_world_idx.min(choices - 1);
                self.host_world_idx = if current == 0 {
                    choices - 1
                } else {
                    current - 1
                };
                MenuAction::PlaySoundTick
            }
            (MenuScreen::PlayerCreate, 1) => {
                self.new_player_difficulty = (self.new_player_difficulty + 3) % 4;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 2) => {
                self.new_world_size = (self.new_world_size + 2) % 3;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 3) => {
                self.new_world_difficulty = (self.new_world_difficulty + 3) % 4;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 4) => {
                self.new_world_crimson = !self.new_world_crimson;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::Settings, 0) => {
                self.settings.music_volume =
                    (((self.settings.music_volume - 0.25) * 4.0).round() / 4.0).clamp(0.0, 1.0);
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 1) => {
                self.settings.sound_volume =
                    (((self.settings.sound_volume - 0.25) * 4.0).round() / 4.0).clamp(0.0, 1.0);
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 2) => {
                self.settings.parallax_enabled = !self.settings.parallax_enabled;
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 3) => {
                self.settings.vsync_enabled = !self.settings.vsync_enabled;
                MenuAction::ApplySettings
            }
            _ => MenuAction::None,
        }
    }

    /// Increments/cycles the currently selected option row to the right.
    pub fn move_right(&mut self) -> MenuAction {
        match (self.screen, self.selected_idx) {
            (MenuScreen::MultiplayerHost, 0) => {
                let choices = self.hostable_world_indices().len() + 1;
                let current = self.host_world_idx.min(choices - 1);
                self.host_world_idx = (current + 1) % choices;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::PlayerCreate, 1) => {
                self.new_player_difficulty = (self.new_player_difficulty + 1) % 4;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 2) => {
                self.new_world_size = (self.new_world_size + 1) % 3;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 3) => {
                self.new_world_difficulty = (self.new_world_difficulty + 1) % 4;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 4) => {
                self.new_world_crimson = !self.new_world_crimson;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::Settings, 0) => {
                self.settings.music_volume =
                    (((self.settings.music_volume + 0.25) * 4.0).round() / 4.0).clamp(0.0, 1.0);
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 1) => {
                self.settings.sound_volume =
                    (((self.settings.sound_volume + 0.25) * 4.0).round() / 4.0).clamp(0.0, 1.0);
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 2) => {
                self.settings.parallax_enabled = !self.settings.parallax_enabled;
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 3) => {
                self.settings.vsync_enabled = !self.settings.vsync_enabled;
                MenuAction::ApplySettings
            }
            _ => MenuAction::None,
        }
    }

    pub fn navigate_to(&mut self, next: MenuScreen) {
        self.previous_screen = self.screen;
        self.screen = next;
        self.selected_idx = 0;
        match next {
            MenuScreen::PlayerSelect => {
                let max_offset = self.players.len().saturating_sub(MAX_VISIBLE_LIST_ROWS);
                self.player_scroll_offset = self.player_scroll_offset.min(max_offset);
            }
            MenuScreen::WorldSelect => {
                let max_offset = self.worlds.len().saturating_sub(MAX_VISIBLE_LIST_ROWS);
                self.world_scroll_offset = self.world_scroll_offset.min(max_offset);
            }
            MenuScreen::MultiplayerHost => {
                let max_choice = self.hostable_world_indices().len();
                self.host_world_idx = self.host_world_idx.min(max_choice);
            }
            _ => {}
        }
    }

    pub fn go_back(&mut self) -> MenuAction {
        match self.screen {
            MenuScreen::MainMenu => MenuAction::None,
            MenuScreen::PlayerSelect | MenuScreen::MultiplayerMenu | MenuScreen::Credits => {
                self.navigate_to(MenuScreen::MainMenu);
                MenuAction::PlaySoundTick
            }
            MenuScreen::PlayerCreate => {
                self.navigate_to(MenuScreen::PlayerSelect);
                MenuAction::PlaySoundTick
            }
            MenuScreen::WorldSelect => {
                self.navigate_to(MenuScreen::PlayerSelect);
                MenuAction::PlaySoundTick
            }
            MenuScreen::WorldCreate => {
                self.navigate_to(MenuScreen::WorldSelect);
                MenuAction::PlaySoundTick
            }
            MenuScreen::MultiplayerHost | MenuScreen::MultiplayerJoin => {
                self.navigate_to(MenuScreen::MultiplayerMenu);
                MenuAction::PlaySoundTick
            }
            MenuScreen::Settings => {
                let target = if self.in_game {
                    MenuScreen::PauseMenu
                } else {
                    MenuScreen::MainMenu
                };
                self.navigate_to(target);
                MenuAction::PlaySoundTick
            }
            MenuScreen::PauseMenu => MenuAction::ResumeGame,
            MenuScreen::ConfirmSave => {
                self.navigate_to(MenuScreen::PauseMenu);
                MenuAction::PlaySoundTick
            }
        }
    }

    /// Handles typing a character or backspace into the active text field if any.
    pub fn handle_text_char(&mut self, ch: Option<char>) {
        let target: Option<&mut String> = match (self.screen, self.selected_idx) {
            (MenuScreen::PlayerCreate, 0) => Some(&mut self.new_player_name),
            (MenuScreen::WorldCreate, 0) => Some(&mut self.new_world_name),
            (MenuScreen::WorldCreate, 1) => Some(&mut self.new_world_seed),
            (MenuScreen::MultiplayerHost, 1) => Some(&mut self.mp_host_addr),
            (MenuScreen::MultiplayerHost, 2) => Some(&mut self.mp_password),
            (MenuScreen::MultiplayerJoin, 0) => Some(&mut self.mp_join_addr),
            (MenuScreen::MultiplayerJoin, 1) => Some(&mut self.mp_password),
            _ => None,
        };
        if let Some(buf) = target {
            match ch {
                Some(c) if !c.is_control() && buf.len() < 32 => buf.push(c),
                None => {
                    buf.pop();
                }
                _ => {}
            }
        }
    }

    /// Activates the currently selected button and returns the resulting `MenuAction`.
    pub fn activate_selected(&mut self) -> MenuAction {
        match self.screen {
            MenuScreen::PlayerSelect => {
                let rows = build_list_rows(self.players.len(), self.player_scroll_offset);
                return match rows.get(self.selected_idx).copied() {
                    Some(ListRowKind::MoreAbove) => {
                        self.scroll_list_up();
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::MoreBelow) => {
                        self.scroll_list_down();
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::EmptyPlaceholder) => MenuAction::PlaySoundTick,
                    Some(ListRowKind::Entry(i)) => {
                        self.selected_player = i;
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::PlaySelected) => {
                        if self.players.is_empty() {
                            self.status_message = "Create a player first.".into();
                            return MenuAction::None;
                        }
                        self.navigate_to(MenuScreen::WorldSelect);
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::CreateNew) => {
                        self.navigate_to(MenuScreen::PlayerCreate);
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::Back) => self.go_back(),
                    None => MenuAction::None,
                };
            }
            MenuScreen::WorldSelect => {
                let rows = build_list_rows(self.worlds.len(), self.world_scroll_offset);
                return match rows.get(self.selected_idx).copied() {
                    Some(ListRowKind::MoreAbove) => {
                        self.scroll_list_up();
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::MoreBelow) => {
                        self.scroll_list_down();
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::EmptyPlaceholder) => MenuAction::PlaySoundTick,
                    Some(ListRowKind::Entry(i)) => {
                        self.selected_world = i;
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::PlaySelected) => {
                        if self.worlds.is_empty() {
                            self.status_message = "Create a world first.".into();
                            return MenuAction::None;
                        }
                        self.in_game = true;
                        MenuAction::EnterSinglePlayer {
                            player_idx: self.selected_player,
                            world_idx: self.selected_world,
                        }
                    }
                    Some(ListRowKind::CreateNew) => {
                        self.navigate_to(MenuScreen::WorldCreate);
                        MenuAction::PlaySoundTick
                    }
                    Some(ListRowKind::Back) => self.go_back(),
                    None => MenuAction::None,
                };
            }
            _ => {}
        }

        match (self.screen, self.selected_idx) {
            // Main Menu
            (MenuScreen::MainMenu, 0) => {
                self.mp_return_to_host = false;
                self.navigate_to(MenuScreen::PlayerSelect);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::MainMenu, 1) => {
                self.navigate_to(MenuScreen::MultiplayerMenu);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::MainMenu, 2) => {
                self.navigate_to(MenuScreen::Settings);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::MainMenu, 3) => {
                self.navigate_to(MenuScreen::Credits);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::MainMenu, 4) => MenuAction::ExitApplication,

            // Player Create
            (MenuScreen::PlayerCreate, 1) => {
                self.new_player_difficulty = (self.new_player_difficulty + 1) % 4;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::PlayerCreate, 2) => {
                let name = self.new_player_name.trim().to_string();
                if name.is_empty() {
                    self.status_message = "Player name cannot be empty.".to_string();
                    MenuAction::PlaySoundTick
                } else {
                    let diff = self.new_player_difficulty;
                    self.navigate_to(MenuScreen::WorldSelect);
                    MenuAction::CreatePlayer {
                        name,
                        difficulty: diff,
                    }
                }
            }
            (MenuScreen::PlayerCreate, 3) => self.go_back(),

            // World Create
            (MenuScreen::WorldCreate, 2) => {
                self.new_world_size = (self.new_world_size + 1) % 3;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 3) => {
                self.new_world_difficulty = (self.new_world_difficulty + 1) % 4;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 4) => {
                self.new_world_crimson = !self.new_world_crimson;
                MenuAction::PlaySoundTick
            }
            (MenuScreen::WorldCreate, 5) => {
                if self.new_world_name.trim().is_empty() {
                    self.status_message = "Enter a world name.".into();
                    return MenuAction::None;
                }
                self.in_game = true;
                MenuAction::CreateWorld {
                    name: self.new_world_name.clone(),
                    seed: self.new_world_seed.clone(),
                    size: self.new_world_size,
                    difficulty: self.new_world_difficulty,
                    crimson: self.new_world_crimson,
                }
            }
            (MenuScreen::WorldCreate, 6) => self.go_back(),

            // Multiplayer Menu
            (MenuScreen::MultiplayerMenu, 0) => {
                self.navigate_to(MenuScreen::MultiplayerHost);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::MultiplayerMenu, 1) => {
                self.navigate_to(MenuScreen::MultiplayerJoin);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::MultiplayerMenu, 2) => self.go_back(),

            // Multiplayer Host
            (MenuScreen::MultiplayerHost, 0) => self.move_right(),
            (MenuScreen::MultiplayerHost, 3) => {
                self.status_message.clear();
                MenuAction::HostMultiplayer {
                    bind_addr: self.mp_host_addr.clone(),
                    password: self.mp_password.clone(),
                    world_idx: self.selected_host_world(),
                }
            }
            (MenuScreen::MultiplayerHost, 4) => self.go_back(),

            // Multiplayer Join
            (MenuScreen::MultiplayerJoin, 2) => {
                self.status_message.clear();
                MenuAction::JoinMultiplayer {
                    connect_addr: self.mp_join_addr.clone(),
                    password: self.mp_password.clone(),
                }
            }
            (MenuScreen::MultiplayerJoin, 3) => self.go_back(),

            // Settings
            (MenuScreen::Settings, 0) => {
                self.settings.music_volume =
                    ((self.settings.music_volume + 0.25) * 4.0).round() / 4.0;
                if self.settings.music_volume > 1.01 {
                    self.settings.music_volume = 0.0;
                }
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 1) => {
                self.settings.sound_volume =
                    ((self.settings.sound_volume + 0.25) * 4.0).round() / 4.0;
                if self.settings.sound_volume > 1.01 {
                    self.settings.sound_volume = 0.0;
                }
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 2) => {
                self.settings.parallax_enabled = !self.settings.parallax_enabled;
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 3) => {
                self.settings.vsync_enabled = !self.settings.vsync_enabled;
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 4) => {
                self.settings = GameSettings::default();
                self.status_message = "Settings reset to defaults.".to_string();
                MenuAction::ApplySettings
            }
            (MenuScreen::Settings, 5) => self.go_back(),

            // Credits
            (MenuScreen::Credits, 4) => self.go_back(),

            // Pause Menu
            (MenuScreen::PauseMenu, 0) => MenuAction::ResumeGame,
            (MenuScreen::PauseMenu, 1) => {
                self.navigate_to(MenuScreen::Settings);
                MenuAction::PlaySoundTick
            }
            (MenuScreen::PauseMenu, 2) => MenuAction::RequestSaveAndExit,
            (MenuScreen::ConfirmSave, 0) => {
                self.in_game = false;
                self.navigate_to(MenuScreen::MainMenu);
                MenuAction::SaveAndExitToMenu
            }
            (MenuScreen::ConfirmSave, 1) => self.go_back(),

            _ => MenuAction::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_world(name: &str, is_protected: bool) -> WorldMenuEntry {
        WorldMenuEntry {
            name: name.to_string(),
            size_label: "Small".to_string(),
            difficulty_label: "Classic".to_string(),
            evil_label: "Corruption".to_string(),
            path: Some(format!("{name}.wld")),
            is_protected,
        }
    }

    fn sample_player(name: &str) -> PlayerMenuEntry {
        PlayerMenuEntry {
            name: name.to_string(),
            difficulty_label: "Classic".to_string(),
            max_hp: 100,
            max_mana: 20,
            path: Some(format!("{name}.plr")),
        }
    }

    #[test]
    fn compact_world_creation_rows_fit_and_receive_pointer_input() {
        let mut menu = MenuState::default();
        menu.navigate_to(MenuScreen::WorldCreate);
        let rows = menu.visible_items().1.len();
        for viewport in [Vec2::new(640.0, 360.0), Vec2::new(320.0, 240.0)] {
            let layout = MenuLayout::new(viewport, rows);
            assert!(layout.status_y < viewport.y);
            for index in 0..rows {
                let (origin, size) = layout.row(index);
                assert!(origin.cmpge(Vec2::ZERO).all());
                assert!((origin + size).cmple(viewport).all());
                assert_eq!(layout.row_at(origin + size * 0.5), Some(index));
            }
            let (first, size) = layout.row(0);
            let (second, _) = layout.row(1);
            let gap = Vec2::new(first.x + 1.0, (first.y + size.y + second.y) * 0.5);
            assert_eq!(layout.row_at(gap), None);
            let (back, size) = layout.row(rows - 1);
            menu.selected_idx = menu.row_at(viewport, back + size * 0.5).unwrap();
            assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
            assert_eq!(menu.screen, MenuScreen::WorldSelect);
            menu.navigate_to(MenuScreen::WorldCreate);
        }
    }

    #[test]
    fn empty_frontend_requires_real_records_and_world_name_is_editable() {
        let mut menu = MenuState::default();
        assert!(menu.players.is_empty() && menu.worlds.is_empty());
        menu.navigate_to(MenuScreen::PlayerSelect);
        menu.selected_idx = 1;
        assert_eq!(menu.activate_selected(), MenuAction::None);
        assert_eq!(menu.screen, MenuScreen::PlayerSelect);
        menu.navigate_to(MenuScreen::WorldSelect);
        menu.selected_idx = 1;
        assert_eq!(menu.activate_selected(), MenuAction::None);
        menu.navigate_to(MenuScreen::WorldCreate);
        menu.new_world_name.clear();
        menu.handle_text_char(Some('A'));
        assert_eq!(menu.new_world_name, "A");
        menu.selected_idx = 1;
        menu.new_world_seed.clear();
        menu.handle_text_char(Some('7'));
        menu.selected_idx = 5;
        assert!(matches!(
            menu.activate_selected(),
            MenuAction::CreateWorld { name, seed, .. } if name == "A" && seed == "7"
        ));
    }

    #[test]
    fn menu_navigation_and_back_preserve_expected_screens() {
        let mut m = MenuState::default();
        assert_eq!(m.screen, MenuScreen::MainMenu);

        // Main -> PlayerSelect -> WorldSelect -> WorldCreate -> Back -> Back -> Back -> Main
        assert_eq!(m.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(m.screen, MenuScreen::PlayerSelect);

        m.players.push(sample_player("Saved player"));
        m.selected_idx = 1; // Play Selected Player -> WorldSelect
        assert_eq!(m.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(m.screen, MenuScreen::WorldSelect);

        m.selected_idx = 2; // New World -> WorldCreate
        assert_eq!(m.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(m.screen, MenuScreen::WorldCreate);

        m.go_back();
        assert_eq!(m.screen, MenuScreen::WorldSelect);
        m.go_back();
        assert_eq!(m.screen, MenuScreen::PlayerSelect);
        m.go_back();
        assert_eq!(m.screen, MenuScreen::MainMenu);
    }

    #[test]
    fn menu_multiplayer_password_is_masked_and_settings_reset_works() {
        let mut m = MenuState::default();
        m.navigate_to(MenuScreen::MultiplayerHost);
        m.selected_idx = 2; // Password row
        for c in "secret".chars() {
            m.handle_text_char(Some(c));
        }
        let (_, items) = m.visible_items();
        assert!(items[2].contains("******"));
        assert!(!items[2].contains("secret"));

        m.navigate_to(MenuScreen::Settings);
        m.selected_idx = 0;
        m.activate_selected();
        assert_ne!(
            m.settings.music_volume,
            GameSettings::default().music_volume
        );
        m.selected_idx = 4;
        m.activate_selected();
        assert_eq!(m.settings, GameSettings::default());
    }

    #[test]
    fn host_multiplayer_accepts_non_empty_password_and_masks_display() {
        let mut menu = MenuState::default();
        menu.navigate_to(MenuScreen::MultiplayerHost);
        assert_eq!(menu.host_password(), None);
        let (_, initial_items) = menu.visible_items();
        assert_eq!(initial_items[0], "World: Create New World");
        assert_eq!(initial_items[1], "Bind Address: 127.0.0.1:7777_");
        assert_eq!(initial_items[2], "Password: (none)");
        assert_eq!(initial_items[3], "Start Server");
        assert_eq!(initial_items[4], "Back");

        menu.selected_idx = 2;
        for ch in "horizon-pw!".chars() {
            menu.handle_text_char(Some(ch));
        }
        menu.handle_text_char(None);
        assert_eq!(menu.host_password(), Some("horizon-pw"));

        let (_, masked_items) = menu.visible_items();
        assert_eq!(masked_items[2], "Password: **********");
        assert!(!masked_items[2].contains("horizon-pw"));

        menu.status_message = "stale warning".to_string();
        menu.selected_idx = 3; // Start Server
        let action = menu.activate_selected();
        assert_eq!(
            action,
            MenuAction::HostMultiplayer {
                bind_addr: "127.0.0.1:7777".to_string(),
                password: "horizon-pw".to_string(),
                world_idx: None,
            }
        );
        assert!(menu.status_message.is_empty());
    }

    #[test]
    fn main_menu_uses_horizon_t_branding_and_credits_round_trip() {
        let mut menu = MenuState::default();
        let (title, items) = menu.visible_items();
        assert_eq!(title, "HORIZON-T");
        assert_ne!(title, "TERRARIA");
        assert_eq!(APP_VERSION, "v1.4.5.0");
        assert_eq!(
            items,
            [
                "Single Player",
                "Multiplayer",
                "Settings",
                "Credits",
                "Exit",
            ]
        );

        // Open Credits via row index 3
        menu.selected_idx = 3;
        assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(menu.screen, MenuScreen::Credits);
        let (credits_title, credits_items) = menu.visible_items();
        assert_eq!(credits_title, "CREDITS");
        assert_eq!(
            credits_items,
            [
                "Horizon-T — Clean-Room Rust Sandbox Engine",
                "Engine & Gameplay: Project Horizon-T Contributors",
                "Tile Framing Reference: TerraFirma (MIT)",
                "Player Format References: Gopheria & Terraria-Plr-Editor",
                "Back",
            ]
        );

        // Selectable Back row returns to MainMenu
        menu.selected_idx = 4;
        assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(menu.screen, MenuScreen::MainMenu);

        // Esc / go_back also returns cleanly from Credits to MainMenu
        menu.selected_idx = 3;
        assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(menu.screen, MenuScreen::Credits);
        assert_eq!(menu.go_back(), MenuAction::PlaySoundTick);
        assert_eq!(menu.screen, MenuScreen::MainMenu);

        // Exit moved cleanly to index 4
        menu.selected_idx = 4;
        assert_eq!(menu.activate_selected(), MenuAction::ExitApplication);
    }

    #[test]
    fn join_multiplayer_accepts_masked_password_and_emits_connect_action() {
        let mut menu = MenuState::default();
        menu.navigate_to(MenuScreen::MultiplayerJoin);
        let (title, initial_items) = menu.visible_items();
        assert_eq!(title, "JOIN SERVER");
        assert_eq!(
            initial_items,
            [
                "Address: 127.0.0.1:7777_",
                "Password: (none)",
                "Connect",
                "Back",
            ]
        );

        // Edit password on row 1 with typing and backspace
        menu.selected_idx = 1;
        for ch in "starlight!".chars() {
            menu.handle_text_char(Some(ch));
        }
        menu.handle_text_char(None);
        assert_eq!(menu.mp_password, "starlight");

        let (_, masked_items) = menu.visible_items();
        assert_eq!(masked_items[1], "Password: *********");
        assert!(!masked_items[1].contains("starlight"));

        // Connect on row 2 emits JoinMultiplayer with connect_addr and password
        menu.status_message = "previous error".to_string();
        menu.selected_idx = 2;
        assert_eq!(
            menu.activate_selected(),
            MenuAction::JoinMultiplayer {
                connect_addr: "127.0.0.1:7777".to_string(),
                password: "starlight".to_string(),
            }
        );
        assert!(menu.status_message.is_empty());

        // Back on row 3 returns to MultiplayerMenu
        menu.selected_idx = 3;
        assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(menu.screen, MenuScreen::MultiplayerMenu);
    }

    #[test]
    fn menu_layout_applies_clamped_ui_scale_and_fits_small_viewports() {
        let mut menu = MenuState::default();
        let desktop = Vec2::new(1280.0, 720.0);

        menu.settings.ui_scale = 0.75;
        let small = menu.layout(desktop);
        menu.settings.ui_scale = 1.0;
        let normal = menu.layout(desktop);
        menu.settings.ui_scale = 1.5;
        let large = menu.layout(desktop);

        assert!(small.scale < normal.scale && normal.scale < large.scale);
        assert!(small.row(0).1.y < normal.row(0).1.y && normal.row(0).1.y < large.row(0).1.y);
        assert!(small.row(0).1.x < normal.row(0).1.x && normal.row(0).1.x < large.row(0).1.x);

        // Out-of-range scales clamp to [0.75, 1.5], and non-finite falls back to 1.0
        menu.settings.ui_scale = 0.2;
        assert!((menu.layout(desktop).scale - small.scale).abs() < 1e-6);
        menu.settings.ui_scale = 2.5;
        assert!((menu.layout(desktop).scale - large.scale).abs() < 1e-6);
        menu.settings.ui_scale = f32::NAN;
        assert!((menu.layout(desktop).scale - normal.scale).abs() < 1e-6);

        // Compact viewports must still fit all WorldCreate rows and hit-test cleanly
        menu.navigate_to(MenuScreen::WorldCreate);
        let rows = menu.visible_items().1.len();
        for ui_scale in [0.2_f32, 0.75, 1.0, 1.5, 2.5] {
            menu.settings.ui_scale = ui_scale;
            for viewport in [Vec2::new(640.0, 360.0), Vec2::new(320.0, 240.0)] {
                let layout = menu.layout(viewport);
                assert!(layout.status_y < viewport.y);
                for index in 0..rows {
                    let (origin, size) = layout.row(index);
                    assert!(origin.cmpge(Vec2::ZERO).all());
                    assert!((origin + size).cmple(viewport).all());
                    assert_eq!(menu.row_at(viewport, origin + size * 0.5), Some(index));
                }
            }
        }
    }

    #[test]
    fn player_and_world_select_overflow_scrolling_stays_bounded_and_usable() {
        let mut menu = MenuState {
            players: (0..10)
                .map(|i| sample_player(&format!("Hero {i}")))
                .collect(),
            worlds: (0..12)
                .map(|i| sample_world(&format!("Realm {i}"), false))
                .collect(),
            ..Default::default()
        };

        // PlayerSelect with 10 entries windows to MAX_VISIBLE_LIST_ROWS + scroll markers.
        menu.navigate_to(MenuScreen::PlayerSelect);
        let (_, p_items) = menu.visible_items();
        assert!(!p_items.iter().any(|s| s == SCROLL_MORE_ABOVE_LABEL));
        assert!(p_items.iter().any(|s| s == SCROLL_MORE_BELOW_LABEL));
        assert_eq!(p_items.len(), MAX_VISIBLE_LIST_ROWS + 1 + 3);

        // Step down through all 10 players to select Hero 9.
        for _ in 0..9 {
            menu.move_down();
        }
        assert_eq!(menu.selected_player, 9);
        assert_eq!(menu.player_scroll_offset, 10 - MAX_VISIBLE_LIST_ROWS);
        let (_, p_bottom) = menu.visible_items();
        assert_eq!(p_bottom[0], SCROLL_MORE_ABOVE_LABEL);
        assert!(!p_bottom.iter().any(|s| s == SCROLL_MORE_BELOW_LABEL));
        assert!(p_bottom.iter().any(|s| s.contains("Hero 9")));

        // Enter WorldSelect via Play Selected Player.
        menu.move_down(); // Play Selected Player
        assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(menu.screen, MenuScreen::WorldSelect);

        // WorldSelect with 12 worlds windows cleanly and fits inside 640x360.
        let (_, w_top) = menu.visible_items();
        assert!(!w_top.iter().any(|s| s == SCROLL_MORE_ABOVE_LABEL));
        assert!(w_top.iter().any(|s| s == SCROLL_MORE_BELOW_LABEL));
        assert_eq!(w_top.len(), MAX_VISIBLE_LIST_ROWS + 1 + 3);

        let compact = Vec2::new(640.0, 360.0);
        let top_layout = menu.layout(compact);
        assert!(top_layout.status_y < compact.y);

        // Step down across all 12 worlds: mid-scroll shows BOTH indicators.
        for _ in 0..7 {
            menu.move_down();
        }
        assert_eq!(menu.selected_world, 7);
        assert!(menu.world_scroll_offset > 0);
        let (_, w_mid) = menu.visible_items();
        assert_eq!(w_mid[0], SCROLL_MORE_ABOVE_LABEL);
        assert!(w_mid.iter().any(|s| s == SCROLL_MORE_BELOW_LABEL));
        assert_eq!(w_mid.len(), MAX_VISIBLE_LIST_ROWS + 2 + 3);
        let mid_layout = menu.layout(compact);
        assert!(mid_layout.status_y < compact.y);

        // Continue to last world (index 11) and launch Single Player.
        for _ in 0..4 {
            menu.move_down();
        }
        assert_eq!(menu.selected_world, 11);
        assert_eq!(menu.world_scroll_offset, 12 - MAX_VISIBLE_LIST_ROWS);
        let (_, w_bottom) = menu.visible_items();
        assert_eq!(w_bottom[0], SCROLL_MORE_ABOVE_LABEL);
        assert!(!w_bottom.iter().any(|s| s == SCROLL_MORE_BELOW_LABEL));
        assert!(w_bottom.iter().any(|s| s.contains("Realm 11")));

        // Clicking [More above...] scrolls upward by 1.
        menu.selected_idx = 0;
        assert_eq!(menu.activate_selected(), MenuAction::PlaySoundTick);
        assert_eq!(menu.world_scroll_offset, 12 - MAX_VISIBLE_LIST_ROWS - 1);

        // Step back up from Entry(5) to Entry(0) cleanly (5 steps).
        menu.selected_idx = 1; // First visible entry (Entry(5) at offset 5)
        for _ in 0..5 {
            menu.move_up();
        }
        assert_eq!(menu.world_scroll_offset, 0);
        assert_eq!(menu.selected_world, 0);
        assert_eq!(menu.selected_idx, 0);

        // Select world 11 again and confirm EnterSinglePlayer carries scrolled indices.
        for _ in 0..11 {
            menu.move_down();
        }
        menu.move_down(); // Play Selected World
        assert_eq!(
            menu.activate_selected(),
            MenuAction::EnterSinglePlayer {
                player_idx: 9,
                world_idx: 11,
            }
        );
    }

    #[test]
    fn multiplayer_host_cycles_owned_worlds_and_emits_world_idx() {
        let mut menu = MenuState {
            worlds: vec![
                sample_world("Protected Retail", true),
                sample_world("Horizon Valley", false),
                sample_world("Sky Citadel", false),
            ],
            ..Default::default()
        };
        menu.navigate_to(MenuScreen::MultiplayerHost);

        // Initial selection skips protected world and picks owned world at index 1.
        let (_, items0) = menu.visible_items();
        assert_eq!(items0[0], "World: Horizon Valley");
        assert_eq!(menu.selected_host_world(), Some(1));

        // Cycle right -> second owned world (index 2).
        assert_eq!(menu.move_right(), MenuAction::PlaySoundTick);
        assert_eq!(menu.visible_items().1[0], "World: Sky Citadel");
        assert_eq!(menu.selected_host_world(), Some(2));

        // Start Server with owned world index 2.
        menu.selected_idx = 1; // Bind Address
        menu.mp_host_addr = "0.0.0.0:7778".to_string();
        menu.selected_idx = 2; // Password
        for ch in "pass".chars() {
            menu.handle_text_char(Some(ch));
        }
        menu.selected_idx = 3; // Start Server
        assert_eq!(
            menu.activate_selected(),
            MenuAction::HostMultiplayer {
                bind_addr: "0.0.0.0:7778".to_string(),
                password: "pass".to_string(),
                world_idx: Some(2),
            }
        );

        // Cycle right from Sky Citadel -> Create New World (None).
        menu.selected_idx = 0;
        assert_eq!(menu.move_right(), MenuAction::PlaySoundTick);
        assert_eq!(menu.visible_items().1[0], "World: Create New World");
        assert_eq!(menu.selected_host_world(), None);

        menu.selected_idx = 3;
        assert_eq!(
            menu.activate_selected(),
            MenuAction::HostMultiplayer {
                bind_addr: "0.0.0.0:7778".to_string(),
                password: "pass".to_string(),
                world_idx: None,
            }
        );

        // Cycle right wraps back to Horizon Valley (index 1); cycle left returns to Create New World.
        menu.selected_idx = 0;
        assert_eq!(menu.move_right(), MenuAction::PlaySoundTick);
        assert_eq!(menu.selected_host_world(), Some(1));
        assert_eq!(menu.move_left(), MenuAction::PlaySoundTick);
        assert_eq!(menu.selected_host_world(), None);
    }

    #[test]
    fn hit_test_matches_scaled_layout_across_scales_and_viewports() {
        let mut menu = MenuState {
            worlds: (0..12)
                .map(|i| sample_world(&format!("World {i}"), false))
                .collect(),
            ..Default::default()
        };

        let screens = [
            MenuScreen::MainMenu,
            MenuScreen::WorldSelect,
            MenuScreen::MultiplayerHost,
            MenuScreen::PauseMenu,
        ];

        for screen in screens {
            menu.navigate_to(screen);
            let rows = menu.visible_items().1.len();

            for ui_scale in [0.75_f32, 1.0, 1.5] {
                menu.settings.ui_scale = ui_scale;
                for viewport in [(640.0_f32, 360.0_f32), (1600.0_f32, 900.0_f32)] {
                    let expected_layout =
                        MenuLayout::new_scaled(Vec2::new(viewport.0, viewport.1), rows, ui_scale);
                    assert!(expected_layout.status_y < viewport.1);

                    for index in 0..rows {
                        let (origin, size) = expected_layout.row(index);
                        assert!(origin.x >= 0.0 && origin.y >= 0.0);
                        assert!(origin.x + size.x <= viewport.0 + 1e-3);
                        assert!(origin.y + size.y <= viewport.1 + 1e-3);

                        // Center and inset corners must hit-test to exact row index.
                        let center = origin + size * 0.5;
                        assert_eq!(menu.hit_test(viewport, center.x, center.y), Some(index));
                        assert_eq!(
                            menu.hit_test(viewport, origin.x + 1.0, origin.y + 1.0),
                            Some(index)
                        );
                        assert_eq!(
                            menu.hit_test(
                                viewport,
                                origin.x + size.x - 1.0,
                                origin.y + size.y - 1.0
                            ),
                            Some(index)
                        );
                    }

                    // Gaps between rows and points outside buttons must return None.
                    if rows >= 2 {
                        let (r0, s0) = expected_layout.row(0);
                        let (r1, _) = expected_layout.row(1);
                        let gap_y = (r0.y + s0.y + r1.y) * 0.5;
                        assert_eq!(menu.hit_test(viewport, r0.x + s0.x * 0.5, gap_y), None);
                    }
                    assert_eq!(menu.hit_test(viewport, 0.0, 0.0), None);
                    assert_eq!(
                        menu.hit_test(viewport, viewport.0 - 1.0, viewport.1 - 1.0),
                        None
                    );
                }
            }
        }
    }
}
