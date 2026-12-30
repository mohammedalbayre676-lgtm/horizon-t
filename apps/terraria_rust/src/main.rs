//! Terraria-Rust (Project Horizon-T) — Main Application Entry Point.
//!
//! Milestone 3: Interactive Sandbox — Interactive Mining, Block Placement,
//! Inventory Hotbar HUD, Magnetic Dropped Items, Crafting, Lighting & Safe Saving.

mod boss_triggers;
mod checkpoint_journal;
#[cfg(test)]
mod event_capture;
mod fishing_session;
mod frontend;
mod game_loop;
mod hardmode_transition;
mod housing_ui;
mod king_slime_trial;
mod local_inventory;
mod m11_boss_trials;
mod m14_m15_acceptance;
mod magic;
mod milestone11;
mod multiplayer;
mod multiplayer_build;
mod multiplayer_combat;
mod multiplayer_loot;
mod multiplayer_persistence;
#[cfg(test)]
mod parity_e2e_v2;
#[cfg(test)]
mod parity_e2e_v3;
#[cfg(test)]
mod parity_e2e_v4;
#[cfg(test)]
mod parity_e2e_v5;
mod parity_systems;
mod player_recovery;
mod pressure_plates;
mod session_crafting;
mod slime_rain_save;
mod town_capture;
mod town_progression;
mod wiring_probe;
mod world_events;
mod world_progress_save;

#[cfg(test)]
mod startup_regressions {
    use super::*;

    #[test]
    fn imported_cli_profile_spawns_in_current_world_and_saves_without_duplicate_or_archive_loss() {
        let dir = tempfile::tempdir().unwrap();
        let hex =
            include_str!("../../../crates/player/tests/fixtures/native-v315-prefix.hex").trim();
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let source = dir.path().join("original.plr");
        std::fs::write(&source, &bytes).unwrap();
        let mut state = EngineState::new(50, 50);
        state.profiles = frontend::ProfileStore::new(dir.path().join("owned"));
        let receipt = state.profiles.import_retail(&source).unwrap();
        state.load_player_profile(&receipt.profile).unwrap();
        assert_eq!(state.player.name, "Fixture315");
        assert_eq!(state.player.body.position, state.spawn_pos);
        assert_ne!(state.player.body.position, WorldPos::new(0.0, 0.0));
        assert_eq!(
            state.active_player_path,
            Some(receipt.profile.canonicalize().unwrap())
        );
        for x in 49..=53 {
            let mut ground = terraria_world::tile::Tile::EMPTY;
            ground.set_active(true);
            state.world.set_tile(TilePos::new(x, 50), ground);
        }
        for _ in 0..12 {
            PlayerController::update(
                &mut state.player,
                &PlayerInput::default(),
                &state.world,
                &state.tile_registry,
            );
            if state.player.body.on_ground {
                break;
            }
        }
        assert!(state.player.body.on_ground);
        assert_eq!(
            state.player.hp, 100,
            "landing at spawn must not deal fall damage"
        );
        state.player.hp = 63;
        state.save_player_profile().unwrap();
        assert_eq!(state.profiles.read_players().0.len(), 1);
        assert_eq!(
            terraria_player::save::PlayerSaveData::load_from_file(&receipt.profile)
                .unwrap()
                .hp,
            63
        );
        assert_eq!(std::fs::read(&receipt.source_archive).unwrap(), bytes);
        assert_eq!(std::fs::read(source).unwrap(), bytes);
    }

    #[test]
    fn resetting_default_settings_replaces_malformed_file() {
        use terraria_core::menu_ui::{MenuScreen, MenuState};
        let dir = tempfile::tempdir().unwrap();
        let mut state = EngineState::new(50, 50);
        state.profiles = frontend::ProfileStore::new(dir.path().to_path_buf());
        let path = dir.path().join("settings.ini");
        std::fs::write(&path, b"malformed settings").unwrap();
        let mut menu = MenuState::default();
        menu.navigate_to(MenuScreen::Settings);
        menu.selected_idx = 4;
        let action = menu.activate_selected();
        let mut shown = true;
        assert!(!apply_menu_action(
            &mut state, &mut menu, &mut shown, action
        ));
        assert_eq!(state.profiles.load_settings().unwrap(), menu.settings);
        assert_eq!(
            std::fs::read(path.with_extension("bak")).unwrap(),
            b"malformed settings"
        );
    }

    #[test]
    fn replacement_confirmation_can_cancel_without_writing_any_files() {
        use terraria_core::menu_ui::{MenuAction, MenuScreen, MenuState};
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("existing_rust.wld");
        std::fs::write(&target, b"Existing world must survive").unwrap();
        let mut state = EngineState::new(50, 50);
        state.save_world_path = target.to_string_lossy().into_owned();
        state.profiles = frontend::ProfileStore::new(dir.path().join("owned"));
        state.quit_after_save = true;
        let mut menu = MenuState {
            in_game: true,
            ..Default::default()
        };
        let mut shown = true;
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut shown,
            MenuAction::RequestSaveAndExit
        ));
        assert_eq!(menu.screen, MenuScreen::ConfirmSave);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"Existing world must survive"
        );
        assert!(!state.profiles.root.exists());
        menu.selected_idx = 1;
        let cancel = menu.activate_selected();
        assert!(!apply_menu_action(
            &mut state, &mut menu, &mut shown, cancel
        ));
        assert_eq!(menu.screen, MenuScreen::PauseMenu);
        assert!(!state.quit_after_save);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"Existing world must survive"
        );
    }

    #[test]
    fn selected_files_save_and_reload_inventory_world_records_rules_and_exploration() {
        use terraria_core::menu_ui::{MenuScreen, MenuState};
        use terraria_world_format::{RoomRecord, Sign, TileEntity, TileEntityData, TownNpcRecord};
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.wld");
        let sign = Sign::new(10, 45, "Preserve this sign".into());
        let entity = TileEntity {
            type_id: 0,
            id: 7,
            x: 15,
            y: 45,
            data: TileEntityData::TrainingDummy { npc: -1 },
        };
        let world = TerrariaWorld {
            header: WorldHeader {
                world_name: "Selected world".into(),
                world_id: 4321,
                max_tiles_x: 100,
                max_tiles_y: 100,
                right_world: 1600,
                bottom_world: 1600,
                spawn_tile: TilePos::new(50, 50),
                surface_layer: 50.0,
                rock_layer: 70.0,
                game_mode: 1,
                crimson: true,
                hard_mode: true,
                is_day: false,
                ..Default::default()
            },
            map: WorldMap::new(100, 100),
            chests: Vec::new(),
            signs: vec![sign.clone()],
            entities: vec![entity.clone()],
            town_npcs: vec![TownNpcRecord {
                npc_type: 54,
                name: "Clothier".into(),
                x: 600.0,
                y: 700.0,
                homeless: false,
                home_x: 40,
                home_y: 50,
            }],
            rooms: vec![RoomRecord {
                npc_type: 54,
                home_x: 40,
                home_y: 50,
            }],
        };
        WorldStorage::save_full_to_file(&source, &world).unwrap();
        let original = std::fs::read(&source).unwrap();
        let root = dir.path().join("profiles");
        let store = frontend::ProfileStore::new(root.clone());
        let mut profile = terraria_player::save::PlayerSaveData::new("Selected player");
        profile.hp = 80;
        profile.hair = 7;
        store.create_player(&profile).unwrap();
        let mut menu = MenuState {
            players: store.read_players().0,
            worlds: vec![frontend::world_entry(
                &world.header,
                Some(source.to_string_lossy().into_owned()),
                true,
            )],
            ..Default::default()
        };
        let mut state = EngineState::new(50, 50);
        state.profiles = store;
        state.original_world_path = Some(source.to_string_lossy().into_owned());
        let mut shown = true;
        menu.navigate_to(MenuScreen::WorldSelect);
        menu.selected_idx = 1;
        let action = menu.activate_selected();
        assert!(!apply_menu_action(
            &mut state, &mut menu, &mut shown, action
        ));
        assert!(!shown);
        assert_eq!(state.player.name, "Selected player");
        assert_eq!(state.player.hp, 80);
        assert!(state.entities.crimson && state.entities.hard_mode);
        assert_eq!(state.entities.game_mode, 1);
        assert!(!state.is_daytime);
        let target = std::path::PathBuf::from(&state.save_world_path);
        assert!(target.starts_with(root.join("worlds")));
        let next = state.entities.next_entity_id();
        assert!(state
            .entities
            .npcs
            .iter()
            .all(|n| n.id != next && n.friendly));
        state.player.hp = 55;
        state.player.inventory.slots[7] = Item::new(ItemId::WOOD, 13);
        state.minimap.reveal(3, 4);
        state.minimap.reveal(99, 99);
        menu.navigate_to(MenuScreen::PauseMenu);
        menu.selected_idx = 2;
        shown = true;
        let action = menu.activate_selected();
        assert!(!apply_menu_action(
            &mut state, &mut menu, &mut shown, action
        ));
        assert_eq!(menu.screen, MenuScreen::MainMenu);
        assert!(!menu.in_game);
        assert_eq!(menu.worlds.len(), 2);
        assert!(menu.worlds[0].is_protected);
        assert!(!menu.worlds[menu.selected_world].is_protected);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        let saved = WorldStorage::load_full_from_file(&target).unwrap();
        assert_eq!(saved.signs, vec![sign]);
        assert_eq!(saved.entities, vec![entity]);
        assert_eq!(saved.header.unique_id, world.header.unique_id);
        let path = state.active_player_path.clone().unwrap();
        let saved_profile = terraria_player::save::PlayerSaveData::load_from_file(path).unwrap();
        assert_eq!(saved_profile.hp, 55);
        assert_eq!(saved_profile.hair, 7);
        assert_eq!(saved_profile.inventory[7].stack, 13);
        drop(state);
        let mut restarted = EngineState::new(50, 50);
        restarted.profiles = frontend::ProfileStore::new(root);
        menu.players = restarted.profiles.read_players().0;
        (menu.worlds, _) = restarted.worlds_for_menu();
        menu.selected_world = 0;
        assert_eq!(menu.worlds.len(), 1);
        menu.navigate_to(MenuScreen::WorldSelect);
        menu.selected_idx = 1;
        let action = menu.activate_selected();
        shown = true;
        assert!(!apply_menu_action(
            &mut restarted,
            &mut menu,
            &mut shown,
            action
        ));
        assert!(!shown);
        assert_eq!(restarted.player.hp, 55);
        assert_eq!(restarted.player.inventory.slots[7].stack, 13);
        assert_eq!(restarted.world_header.world_name, "Selected world");
        assert!(restarted.minimap.explored(3, 4));
        assert!(restarted.minimap.explored(99, 99));
        assert!(!restarted.minimap.explored(4, 4));
    }

    #[test]
    fn guide_contact_is_safe_but_hostile_contact_still_damages_player() {
        let mut state = EngineState::new(100, 100);
        state.reset_new_character("Fresh");
        state.entities.spawn_guide(state.spawn_pos);
        let mut input = InputState::default();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        state.tick(1, &PlayerInput::default(), &mut input, &camera);
        assert_eq!(
            state.player.hp, 100,
            "Guide contact must not hurt a new character"
        );
        let zombie =
            terraria_entities::npc::Npc::new_zombie(EntityId(10000), state.player.body.position);
        state.entities.npcs.push(zombie);
        state.tick(2, &PlayerInput::default(), &mut input, &camera);
        assert!(
            state.player.hp < 100,
            "Hostile contact must still apply damage"
        );
    }

    #[test]
    fn menu_creation_resets_player_and_installs_matching_world_state() {
        use terraria_core::menu_ui::{MenuAction, MenuState};
        let mut state = EngineState::new(100, 100);
        let profiles = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(profiles.path().join("owned"));
        let mut menu = MenuState::default();
        let mut visible = true;
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut visible,
            MenuAction::CreatePlayer {
                name: "New character".into(),
                difficulty: 0
            }
        ));
        assert!(state.player.inventory.armor.iter().all(|i| i.is_empty()));
        state.reset_new_character("Wrong in-memory character");
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut visible,
            MenuAction::CreateWorld {
                name: "New forest".into(),
                seed: "1450".into(),
                size: 0,
                difficulty: 0,
                crimson: false
            }
        ));
        assert!(!visible);
        assert!(menu.in_game);
        assert_eq!(state.world_header.world_name, "New forest");
        assert_eq!(
            state.world_header.max_tiles_x,
            state.world.width_tiles as i32
        );
        assert_eq!(
            state.entities.world_surface,
            state.world_header.surface_layer as f32
        );
        assert_eq!(state.player.name, "New character");
        assert!(state.player.inventory.slots[3..]
            .iter()
            .all(|i| i.is_empty()));
        assert!(!state.world_header.hard_mode);

        let first_path = std::path::PathBuf::from(&state.save_world_path);
        let first_id = state.world_header.unique_id;
        let save = MenuAction::RequestSaveAndExit;
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut visible,
            save
        ));
        let first_bytes = std::fs::read(&first_path).unwrap();
        assert!(!menu.in_game);

        let create = MenuAction::CreateWorld {
            name: "Second forest".into(),
            seed: "1450".into(),
            size: 0,
            difficulty: 0,
            crimson: false,
        };
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut visible,
            create
        ));
        let second_path = std::path::PathBuf::from(&state.save_world_path);
        assert_ne!(first_path, second_path);
        assert_ne!(first_id, state.world_header.unique_id);
        assert!(!state.needs_save_confirmation());
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut visible,
            MenuAction::RequestSaveAndExit
        ));
        assert_eq!(std::fs::read(&first_path).unwrap(), first_bytes);
        assert!(second_path.is_file());

        let store = frontend::ProfileStore::new(state.profiles.root.clone());
        let (worlds, errors) = store.read_worlds();
        assert!(errors.is_empty());
        assert_eq!(
            worlds
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            ["New forest", "Second forest"]
        );
        assert_eq!(menu.worlds.len(), 2);
    }

    #[test]
    fn new_character_clears_equipment_and_keeps_only_starter_tools() {
        let mut state = EngineState::new(100, 100);
        state.player.hp = 1;
        state.player.max_hp = 400;
        state.reset_new_character("Fresh");
        assert_eq!(state.player.name, "Fresh");
        assert_eq!(state.player.hp, 100);
        assert_eq!(state.player.max_hp, 100);
        assert_eq!(state.player.inventory.slots[0].id.0, 3507);
        assert_eq!(state.player.inventory.slots[1].id, ItemId::COPPER_PICKAXE);
        assert_eq!(state.player.inventory.slots[2].id, ItemId::COPPER_AXE);
        assert!(state.player.inventory.slots[3..]
            .iter()
            .all(|i| i.is_empty()));
        assert!(state.player.inventory.armor.iter().all(|i| i.is_empty()));
        assert!(state
            .player
            .inventory
            .accessories
            .iter()
            .all(|i| i.is_empty()));
    }
}

use game_loop::GameTime;
use glam::Vec2;
use std::sync::Arc;
use terraria_asset_loader::prelude::AssetManager;
use terraria_audio::prelude::{AudioEngine, SoundId};
use terraria_combat::prelude::{calculate_knockback, CombatSolver, GameDifficulty};
use terraria_core::constants::{world_sizes, FIXED_DELTA_TIME, TILE_SIZE};
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{EntityId, ItemId, NpcId, TileId};
use terraria_crafting::prelude::RecipeRegistry;
use terraria_entities::prelude::EntityManager;
use terraria_items::prelude::*;
use terraria_lighting::prelude::{LightMap, LightPropagator};
use terraria_liquids::prelude::LiquidSimulator;
use terraria_player::prelude::*;
use terraria_renderer::prelude::*;
use terraria_world::prelude::*;
use terraria_world_format::header::WorldHeader;
use terraria_world_format::safe_save::SafeWorldSaver;
use terraria_world_format::{TerrariaWorld, WorldStorage};
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, Event, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

fn default_profile_dir() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let repo_user_data =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../user_data");
            let running_in_workspace = exe_dir.ancestors().any(|dir| {
                dir.join("Cargo.toml").is_file() && dir.join("apps/terraria_rust").is_dir()
            });
            if running_in_workspace {
                return repo_user_data;
            }
            let portable = exe_dir.join("user_data");
            if std::fs::create_dir_all(&portable).is_ok() {
                return portable;
            }
        }
    }
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        if !local_app_data.trim().is_empty() {
            return std::path::PathBuf::from(local_app_data)
                .join("Horizon-T")
                .join("user_data");
        }
    }
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../user_data")
}

#[derive(Default)]
struct JourneyMenuState {
    open: bool,
    left_was_down: bool,
    dragging: bool,
    captured_left: bool,
}

pub struct EngineState {
    pub quit_after_save: bool,
    pub loaded_world_path: Option<String>,
    pub profiles: frontend::ProfileStore,
    pub active_player_path: Option<std::path::PathBuf>,
    pub player_template: Option<terraria_player::save::PlayerSaveData>,
    pub signs: Vec<terraria_world_format::Sign>,
    pub tile_entities: Vec<terraria_world_format::TileEntity>,
    pub minimap: terraria_core::minimap::Minimap,
    pub world: Arc<WorldMap>,
    pub tile_registry: Arc<TileRegistry>,
    pub item_registry: Arc<ItemRegistry>,
    pub crafting_registry: Arc<RecipeRegistry>,
    pub tile_interaction: TileInteractionManager,
    pub world_header: WorldHeader,
    pub original_world_path: Option<String>,
    pub save_world_path: String,
    pub player: PlayerState,
    melee_swing_item: Option<ItemId>,
    fishing_cast: Option<fishing_session::FishingCast>,
    local_respawn_ticks: u16,
    pub entities: EntityManager,
    pub liquid_sim: LiquidSimulator,
    pub wire_network: terraria_world::wiring::WiringManager,
    pressure_plates: pressure_plates::PressurePlates,
    journey_menu: JourneyMenuState,
    pub light_propagator: LightPropagator,
    pub light_map: LightMap,
    pub player_interp: RenderInterpolated<WorldPos>,
    pub audio: AudioEngine,
    pub spawn_pos: WorldPos,
    pub is_daytime: bool,
    event_progress: world_events::EventProgress,
    pub chests: Vec<terraria_world_format::Chest>,
    pub open_chest_idx: Option<usize>,
    pub chest_items_cache: [Item; 40],
    pub hermes_run_ticks: u32,
    pub double_jump_available: bool,
    pub housing: HousingManager,
    pub active_dialogue_npc: Option<EntityId>,
    pub active_npc_dialogue_override: Option<(EntityId, String)>,
    pub current_biome: BiomeType,
    pub housing_query_mode: bool,
    pub housing_feedback: Option<String>,
    pub housing_query_tile: Option<TilePos>,
    housing_query_suitable: bool,
    pub show_shop: bool,
    pub show_reforge: bool,
    pub current_guide_tip_idx: usize,
    pub net_server: Option<terraria_net::NetServer>,
    pub net_client: Option<terraria_net::NetClient>,
    remote_players: std::collections::BTreeMap<u8, PlayerState>,
    last_host_armor: [u16; 3],
    network_notice: Option<String>,
    terrain_sync: multiplayer::TerrainSync,
    guest_scene: Option<multiplayer::GuestScene>,
    guest_builders: std::collections::HashMap<u8, multiplayer_build::GuestBuilder>,
    pending_guest_saves: Vec<multiplayer_build::GuestBuilder>,
    guest_combat: std::collections::HashMap<u8, multiplayer_combat::GuestCombat>,
    combat_network_tick: u64,
    pub temple_door_unlocked: bool,
    pub moon_lord_countdown_ticks: u32,
    pub has_selected_world: bool,
    world_session_lock: Option<terraria_world_format::WorldSessionLock>,
    pub combat_text: terraria_renderer::combat_text::CombatTextManager,
    pub announcements: terraria_renderer::combat_text::ChatAnnouncementFeed,
    pub particles: terraria_renderer::particles::ParticleSystem,
    pub(crate) particles_render_buf: Vec<terraria_renderer::particles::Particle>,
    pub summons: terraria_entities::prelude::SummonManager,
    pub pylons: terraria_world::prelude::PylonNetwork,
    pub bestiary: terraria_world::prelude::BestiaryTracker,
    pub invasion_events: terraria_entities::prelude::InvasionEventManager,
    pub smart_cursor_enabled: bool,
    pub smart_cursor_target: Option<TilePos>,
    pub sim_tick_counter: u64,
    pub lazy_asset_cooldown: u32,
    pub screen_effect_time: f32,
    pub guide_lookup_open: bool,
    pub guide_lookup_material: Option<ItemId>,
    pub guide_lookup_scroll: usize,
    pub bestiary_open: bool,
    pub bestiary_filter: terraria_renderer::prelude::BestiaryFilter,
    pub bestiary_scroll: usize,
    pub bestiary_selected: Option<i16>,
    pub bestiary_search_query: String,
    pub journey_powers: terraria_renderer::prelude::JourneyPowersState,
    pub show_journey_powers: bool,
    pub achievements: terraria_renderer::prelude::AchievementTracker,
    pub show_achievements: bool,
    pub achievements_filter: terraria_renderer::prelude::AchievementFilter,
    pub achievements_scroll: usize,
    pub show_emote_wheel: bool,
    pub active_emote: Option<terraria_renderer::prelude::EmoteKind>,
    pub active_emote_ticks: u16,
    pub weather_events: terraria_world::prelude::WeatherAndEventsState,
    pub luck_state: terraria_world::prelude::TerrariaLuckState,
    pub tile_entity_store: terraria_world::prelude::TileEntityStore,
    pub town_pets: terraria_entities::prelude::TownPetRoster,
    pub golf_tracker: terraria_entities::prelude::GolfScoreTracker,
    pub active_golf_ball: Option<terraria_entities::prelude::GolfBallState>,
    pub(crate) golf_ball_tee_pos: Option<Vec2>,
    pub last_killed_npc: Option<NpcId>,
    pub recent_dps_damage: Vec<(f32, i32)>,
    pub terraria_compat_server: Option<terraria_net::terraria_session::TerrariaCompatServer>,
    pub terraria_compat_client: Option<terraria_net::terraria_session::TerrariaCompatClient>,
}

impl EngineState {
    fn load_player_profile(&mut self, path: &std::path::Path) -> Result<(), String> {
        let data = terraria_player::save::PlayerSaveData::load_from_file(path)?;
        self.player = data.clone().into_state_and_inventory().0;
        self.place_player_at_spawn();
        self.active_player_path = self.profiles.owned_player_path(path);
        self.player_template = Some(data);
        Ok(())
    }

    fn restore_exploration(&mut self) {
        if self.loaded_world_path.is_none() || self.net_client.is_some() {
            return;
        }
        if let Some(player) = &self.active_player_path {
            if let Err(error) =
                self.profiles
                    .load_exploration(player, &self.world_header, &mut self.minimap)
            {
                tracing::warn!(%error, "Could not restore map exploration");
            }
        }
    }

    fn save_exploration(&mut self) -> Result<(), String> {
        if self.net_client.is_none() {
            if let Some(player) = &self.active_player_path {
                self.profiles
                    .save_exploration(player, &self.world_header, &mut self.minimap)?;
            }
        }
        Ok(())
    }

    /// Returns the player's effective respawn world position, honoring a persistent Bed
    /// `spawn_override` (`Tile 79`) when set, else falling back to the world default `spawn_pos`.
    pub fn effective_spawn_pos(&self) -> WorldPos {
        if let Some(bed_tile) = self.player.spawn_override {
            let is_bed = self
                .world
                .get_tile(bed_tile)
                .is_some_and(|t| t.is_active() && t.tile_id == 79);
            if is_bed {
                WorldPos::new(
                    (bed_tile.x as f32 + 1.5) * TILE_SIZE,
                    (bed_tile.y + 2) as f32 * TILE_SIZE - PLAYER_HEIGHT,
                )
            } else {
                WorldPos::new(
                    bed_tile.x as f32 * TILE_SIZE,
                    bed_tile.y as f32 * TILE_SIZE - PLAYER_HEIGHT,
                )
            }
        } else {
            self.spawn_pos
        }
    }

    fn place_player_at_spawn(&mut self) {
        self.local_respawn_ticks = 0;
        self.player.body.position = self.effective_spawn_pos();
        PlayerController::keep_in_world(&mut self.player.body, &self.world);
        self.player.body.velocity = Vec2::ZERO;
        self.player.body.on_ground = false;
        let position = self.player.body.position;
        self.player.fall_start_y = position.y();
        self.player.visual_history.fill(position);
        self.player_interp = RenderInterpolated::new(position);
    }
    fn needs_save_confirmation(&self) -> bool {
        let target = std::path::Path::new(&self.save_world_path);
        if !target.exists() {
            return false;
        }
        match (
            self.loaded_world_path
                .as_ref()
                .and_then(|p| std::fs::canonicalize(p).ok()),
            target.canonicalize().ok(),
        ) {
            (Some(source), Some(target)) => source != target,
            _ => true,
        }
    }

    fn worlds_for_menu(&self) -> (Vec<terraria_core::menu_ui::WorldMenuEntry>, Vec<String>) {
        let (mut worlds, errors) = self.profiles.read_worlds();
        if let Some(path) = &self.loaded_world_path {
            if self
                .profiles
                .owned_world_path(std::path::Path::new(path))
                .is_none()
            {
                worlds.insert(
                    0,
                    frontend::world_entry(
                        &self.world_header,
                        Some(path.clone()),
                        self.save_world_path != *path,
                    ),
                );
            }
        }
        (worlds, errors)
    }

    fn use_owned_destination(&mut self, id: [u8; 16]) {
        self.save_world_path = self
            .profiles
            .world_save_path(id)
            .to_string_lossy()
            .into_owned();
    }

    fn sync_world_rules(&mut self) {
        self.entities.world_surface = self.world_header.surface_layer as f32;
        self.entities.world_rock_layer = self.world_header.rock_layer as f32;
        self.entities.game_mode = self.world_header.game_mode.clamp(0, 3) as u8;
        self.entities.crimson = self.world_header.crimson;
        self.entities.hard_mode = self.world_header.hard_mode;
        self.entities.for_the_worthy = self.world_header.get_good_world;
        self.entities.celebration_world = self.world_header.celebration_world;
        self.entities.constant_world = self.world_header.dont_starve_world;
        self.entities.remix_world = self.world_header.remix_world;
        self.entities.skyblock_flight = self.world_header.skyblock_world;
        self.entities.saved_goblin = self.world_header.saved_goblin;
        self.entities.downed_goblins = self.world_header.downed_goblins;
        self.entities.blood_moon = self.world_header.blood_moon;
        self.entities.is_daytime = self.is_daytime;
    }
    pub fn acquire_world_session_lock(
        &mut self,
        world_path: &std::path::Path,
    ) -> Result<(), String> {
        if let Some(existing) = &self.world_session_lock {
            if existing.world_path() == world_path {
                return Ok(());
            }
        }
        self.world_session_lock = None;
        let lock = terraria_world_format::WorldSessionLock::try_acquire(world_path)
            .map_err(|err| err.to_string())?;
        self.world_session_lock = Some(lock);
        Ok(())
    }

    pub fn release_world_session_lock(&mut self) {
        self.world_session_lock = None;
    }

    /// Acquires the exclusive OS session lock for an owned `.wld` FIRST, then deserializes
    /// the authoritative on-disk world snapshot while holding that lock.
    ///
    /// If reading fails, the newly acquired lock is immediately dropped so any prior session
    /// or candidate selection remains cleanly recoverable.
    pub fn load_owned_world_locked(
        &mut self,
        world_path: &std::path::Path,
    ) -> Result<TerrariaWorld, String> {
        let already_owns = self
            .world_session_lock
            .as_ref()
            .is_some_and(|existing| existing.world_path() == world_path);
        let acquired = if already_owns {
            None
        } else {
            Some(
                terraria_world_format::WorldSessionLock::try_acquire(world_path)
                    .map_err(|err| err.to_string())?,
            )
        };
        checkpoint_journal::recover_locked_world(&self.profiles.root, world_path)?;
        let loaded = WorldStorage::load_full_from_file(world_path).map_err(|e| e.to_string())?;
        if let Some(lock) = acquired {
            self.world_session_lock = Some(lock);
        }
        Ok(loaded)
    }

    pub(crate) fn world_has_tile(&self, tile_id: u16) -> bool {
        for chunk_arc in self.world.chunks.values() {
            let chunk = chunk_arc.read();
            for ly in 0..terraria_core::prelude::CHUNK_SIZE {
                for lx in 0..terraria_core::prelude::CHUNK_SIZE {
                    let t = chunk.get_tile(lx, ly);
                    if t.is_active() && t.tile_id == tile_id {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn install_loaded_world(&mut self, saved: TerrariaWorld, path: String) {
        self.install_world_records(saved);
        if let Some(owned) = self.profiles.owned_world_path(std::path::Path::new(&path)) {
            self.restore_slime_rain_progress(&owned);
            self.wire_network =
                terraria_world::wiring::WiringManager::restore_from_world(&self.world);
        }
        let progress =
            match world_progress_save::load(std::path::Path::new(&path), &self.world_header) {
                Ok(Some(record)) => record,
                Ok(None) => world_progress_save::WorldProgressRecord::default(),
                Err(error) => {
                    tracing::warn!(%error, "Could not restore world progression sidecar");
                    world_progress_save::WorldProgressRecord::default()
                }
            };
        self.loaded_world_path = Some(path);
        self.temple_door_unlocked = self.world_header.downed_golem_boss
            || progress.temple_door_unlocked
            || boss_triggers::world_has_open_lihzahrd_door(&self.world);
        self.moon_lord_countdown_ticks = progress.moon_lord_countdown_ticks;
        self.restore_active_lunar_events();
        self.has_selected_world = true;
    }

    fn install_world_records(&mut self, saved: TerrariaWorld) {
        self.fishing_cast = None;
        self.world_header = saved.header;
        self.event_progress = world_events::EventProgress::default();
        self.spawn_pos = WorldPos::new(
            self.world_header.spawn_tile.x as f32 * TILE_SIZE,
            self.world_header.spawn_tile.y as f32 * TILE_SIZE - PLAYER_HEIGHT,
        );
        self.place_player_at_spawn();
        self.minimap =
            terraria_core::minimap::Minimap::new(saved.map.width_tiles, saved.map.height_tiles);
        self.world = Arc::new(saved.map);
        self.chests = saved.chests;
        self.signs = saved.signs;
        self.tile_entities = saved.entities;
        self.open_chest_idx = None;
        self.active_dialogue_npc = None;
        self.active_npc_dialogue_override = None;
        self.show_shop = false;
        self.show_reforge = false;
        self.housing_query_mode = false;
        self.housing_query_tile = None;
        self.housing_feedback = None;
        self.housing_query_suitable = false;
        self.housing = HousingManager::new();
        self.liquid_sim = LiquidSimulator::new();
        self.wire_network = terraria_world::wiring::WiringManager::new();
        self.pressure_plates = pressure_plates::PressurePlates::default();
        self.journey_menu = JourneyMenuState::default();
        self.reset_parity_systems();
        self.weather_events.moon_phase = self.world_header.moon_phase.rem_euclid(8) as u8;
        self.entities = EntityManager::new();
        self.sync_world_rules();
        self.is_daytime = self.world_header.is_day;
        for record in saved.town_npcs {
            if matches!(record.npc_type, 105 | 106) {
                continue;
            }
            let id = self.entities.next_entity_id();
            let pos = WorldPos::new(record.x, record.y);
            let mut npc = match record.npc_type {
                22 => terraria_entities::npc::Npc::new_guide(id, pos),
                17 => terraria_entities::npc::Npc::new_merchant(id, pos),
                18 => terraria_entities::npc::Npc::new_nurse(id, pos),
                19 => terraria_entities::npc::Npc::new_arms_dealer(id, pos),
                37 => terraria_entities::npc::Npc::new_old_man(id, pos),
                38 => terraria_entities::npc::Npc::new_demolitionist(id, pos),
                54 => terraria_entities::npc::Npc::new_clothier(id, pos),
                107 => terraria_entities::npc::Npc::new_goblin_tinkerer(id, pos),
                228 => terraria_entities::npc::Npc::new_witch_doctor(id, pos),
                _ => terraria_entities::npc::Npc::new(
                    id,
                    NpcId(record.npc_type),
                    pos,
                    Vec2::new(18.0, 40.0),
                ),
            };
            npc.name = record.name;
            npc.friendly = true;
            npc.town_npc = true;
            npc.homeless = record.homeless;
            if !record.homeless {
                let home = TilePos::new(record.home_x, record.home_y);
                npc.home_tile = Some(home);
                if matches!(record.npc_type, 107 | 228)
                    && !saved
                        .rooms
                        .iter()
                        .any(|room| room.npc_type == record.npc_type)
                {
                    self.housing.assign_house(npc.npc_type, home);
                }
            }
            self.entities.npcs.push(npc);
        }
        for record in saved.rooms {
            self.housing
                .assignments
                .push(terraria_world::housing::RoomAssignment {
                    npc_type: NpcId(record.npc_type),
                    home_tile: TilePos::new(record.home_x, record.home_y),
                });
        }
        if !self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type == NpcId::GUIDE)
        {
            self.entities
                .spawn_guide(WorldPos::new(self.spawn_pos.x() + 32.0, self.spawn_pos.y()));
        }
        self.ensure_old_man();
    }

    fn ensure_old_man(&mut self) {
        let h = &self.world_header;
        if !h.downed_boss_3
            && h.dungeon_x > 0
            && h.dungeon_y > 0
            && self
                .world
                .get_tile(TilePos::new(h.dungeon_x, h.dungeon_y))
                .is_some()
            && !self
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type == NpcId::OLD_MAN && n.active)
        {
            self.entities.spawn_old_man(WorldPos::new(
                h.dungeon_x as f32 * TILE_SIZE,
                (h.dungeon_y as f32 - 1.0) * TILE_SIZE,
            ));
        }
    }

    #[cfg(test)]
    fn save_player_profile(&mut self) -> Result<(), String> {
        let data = frontend::snapshot(&self.player, self.player_template.as_ref());
        let path = if let Some(path) = self.active_player_path.as_ref() {
            self.profiles.write_player(path, &data)?;
            path.clone()
        } else {
            self.profiles.create_player(&data)?
        };
        self.active_player_path = Some(path);
        self.player_template = Some(data);
        Ok(())
    }

    pub fn install_generated_world(&mut self, generated: terraria_world::worldgen::GeneratedWorld) {
        self.fishing_cast = None;
        self.loaded_world_path = None;
        self.event_progress = world_events::EventProgress::default();
        self.signs.clear();
        self.tile_entities.clear();
        let h = generated.header;
        self.world_header = WorldHeader {
            world_name: h.world_name,
            world_seed: h.world_seed,
            world_id: h.world_id,
            world_generator_version: h.world_generator_version,
            unique_id: frontend::new_world_instance_id(),
            right_world: h.right_world,
            bottom_world: h.bottom_world,
            max_tiles_x: h.max_tiles_x,
            max_tiles_y: h.max_tiles_y,
            spawn_tile: h.spawn_tile,
            surface_layer: h.surface_layer,
            rock_layer: h.rock_layer,
            game_mode: h.game_mode,
            crimson: h.crimson,
            dungeon_x: h.dungeon_x,
            dungeon_y: h.dungeon_y,
            tree_x: h.tree_x,
            tree_style: h.tree_style,
            cave_back_x: h.cave_back_x,
            cave_back_style: h.cave_back_style,
            ice_back_style: h.ice_back_style,
            jungle_back_style: h.jungle_back_style,
            hell_back_style: h.hell_back_style,
            copper_tier_ore: h.copper_tier_ore,
            iron_tier_ore: h.iron_tier_ore,
            silver_tier_ore: h.silver_tier_ore,
            gold_tier_ore: h.gold_tier_ore,
            cobalt_tier_ore: h.cobalt_tier_ore,
            mythril_tier_ore: h.mythril_tier_ore,
            adamantite_tier_ore: h.adamantite_tier_ore,
            ..Default::default()
        };
        self.minimap = terraria_core::minimap::Minimap::new(
            generated.map.width_tiles,
            generated.map.height_tiles,
        );
        self.world = Arc::new(generated.map);
        self.spawn_pos = WorldPos::new(
            h.spawn_tile.x as f32 * TILE_SIZE,
            h.spawn_tile.y as f32 * TILE_SIZE - PLAYER_HEIGHT,
        );
        self.place_player_at_spawn();
        self.entities = EntityManager::new();
        self.sync_world_rules();
        self.entities
            .spawn_guide(WorldPos::new(self.spawn_pos.x() + 32.0, self.spawn_pos.y()));
        self.ensure_old_man();
        self.chests.clear();
        for generated_chest in generated.chests {
            let mut chest = terraria_world_format::Chest::new(
                generated_chest.x,
                generated_chest.y,
                generated_chest.name,
            );
            for (slot, (item_id, stack)) in generated_chest.items.into_iter().enumerate().take(40) {
                if slot < chest.items.len() {
                    chest.items[slot] = terraria_world_format::ChestItem {
                        id: ItemId(i32::from(item_id)),
                        stack: stack.clamp(1, i32::from(i16::MAX)) as i16,
                        prefix: 0,
                    };
                }
            }
            self.chests.push(chest);
        }
        self.temple_door_unlocked = false;
        self.moon_lord_countdown_ticks = 0;
        self.world_session_lock = None;
        self.has_selected_world = true;
        self.open_chest_idx = None;
        self.active_dialogue_npc = None;
        self.active_npc_dialogue_override = None;
        self.show_shop = false;
        self.show_reforge = false;
        self.housing = HousingManager::new();
        self.liquid_sim = LiquidSimulator::new();
        self.wire_network = terraria_world::wiring::WiringManager::new();
        self.pressure_plates = pressure_plates::PressurePlates::default();
        self.journey_menu = JourneyMenuState::default();
        self.reset_parity_systems();
        self.is_daytime = true;
        self.housing_query_mode = false;
        self.housing_query_tile = None;
        self.housing_feedback = None;
        self.housing_query_suitable = false;
    }

    /// Start a new character without inheriting verification equipment or progression.
    pub fn reset_new_character(&mut self, name: &str) {
        self.active_player_path = None;
        self.player_template = None;
        self.minimap.clear();
        self.player = PlayerState::new(name, self.spawn_pos);
        self.player.inventory.slots[0] = Item::new(ItemId::COPPER_SHORTSWORD, 1);
        self.player.inventory.slots[1] = Item::new(ItemId::COPPER_PICKAXE, 1);
        self.player.inventory.slots[2] = Item::new(ItemId::COPPER_AXE, 1);
        self.player_interp = RenderInterpolated::new(self.spawn_pos);
    }

    pub fn new(spawn_tile_x: i32, spawn_tile_y: i32) -> Self {
        let world = WorldMap::new(world_sizes::SMALL_WIDTH, world_sizes::SMALL_HEIGHT);
        Self::with_world(spawn_tile_x, spawn_tile_y, world)
    }

    fn with_world(spawn_tile_x: i32, spawn_tile_y: i32, world: WorldMap) -> Self {
        let world = Arc::new(world);
        let tile_registry = Arc::new(TileRegistry::new());
        let item_registry = Arc::new(ItemRegistry::new());
        let crafting_registry = Arc::new(RecipeRegistry::new());
        let tile_interaction = TileInteractionManager::new();

        let spawn_pos = WorldPos::new(
            spawn_tile_x as f32 * TILE_SIZE,
            (spawn_tile_y as f32 - 3.0) * TILE_SIZE,
        );

        let mut player = PlayerState::new("Player", spawn_pos);

        // Populate authentic Terraria starter loadout + Milestone 5 & 6 equipment
        player.inventory.slots[0] = Item::new(ItemId::new(3505), 1); // Copper Pickaxe
        player.inventory.slots[1] = Item::new(ItemId::new(3506), 1); // Copper Axe
        player.inventory.slots[2] = Item::new(ItemId::COPPER_SHORTSWORD, 1);
        player.inventory.slots[3] = Item::new(ItemId::new(39), 1); // Wooden Bow
        player.inventory.slots[4] = Item::new(ItemId::new(40), 100); // Wooden Arrow (100)
        player.inventory.slots[5] = Item::new(ItemId::new(42), 50); // Shuriken (50)
        player.inventory.slots[6] = Item::new(ItemId::new(8), 50); // Torch (50)
        player.inventory.slots[7] = Item::new(ItemId::new(9), 100); // Wood (100)
        player.inventory.slots[8] = Item::new(ItemId::new(3), 50); // Stone Block (50)
        player.inventory.slots[9] = Item::new(ItemId::new(43), 2); // Suspicious Looking Eye (2)
        player.inventory.slots[10] = Item::new(ItemId::new(3521), 1); // Gold Pickaxe (55% power)
        player.inventory.slots[11] = Item::new(ItemId::new(84), 1); // Grappling Hook

        // Initial equipped armor (Full Iron Armor = 7 + 2 set bonus = 9 Defense)
        player.inventory.armor[0] = Item::new(ItemId::new(90), 1); // Iron Helmet
        player.inventory.armor[1] = Item::new(ItemId::new(81), 1); // Iron Chainmail
        player.inventory.armor[2] = Item::new(ItemId::new(77), 1); // Iron Greaves

        // Initial equipped accessories
        player.inventory.accessories[0] = Item::new(ItemId::new(54), 1); // Hermes Boots
        player.inventory.accessories[1] = Item::new(ItemId::new(53), 1); // Cloud in a Bottle
        player.inventory.accessories[2] = Item::new(ItemId::new(49), 1); // Band of Regeneration

        let entities = EntityManager::new();
        let liquid_sim = LiquidSimulator::new();
        let light_propagator = LightPropagator::new();
        let light_map = LightMap::new(TilePos::new(spawn_tile_x - 50, spawn_tile_y - 50), 120, 120);
        let player_interp = RenderInterpolated::new(spawn_pos);

        let audio = AudioEngine::new();

        let default_save_path = format!(
            "{}\\Documents\\My Games\\Terraria\\Worlds\\HorizonWorld_rust.wld",
            std::env::var("USERPROFILE").unwrap_or_default()
        );

        Self {
            quit_after_save: false,
            loaded_world_path: None,
            profiles: frontend::ProfileStore::new(default_profile_dir()),
            active_player_path: None,
            player_template: None,
            signs: Vec::new(),
            tile_entities: Vec::new(),
            minimap: terraria_core::minimap::Minimap::new(world.width_tiles, world.height_tiles),
            world,
            tile_registry,
            item_registry,
            crafting_registry,
            tile_interaction,
            world_header: WorldHeader::default(),
            original_world_path: None,
            save_world_path: default_save_path,
            player,
            melee_swing_item: None,
            fishing_cast: None,
            local_respawn_ticks: 0,
            entities,
            liquid_sim,
            wire_network: terraria_world::wiring::WiringManager::new(),
            pressure_plates: pressure_plates::PressurePlates::default(),
            journey_menu: JourneyMenuState::default(),
            light_propagator,
            light_map,
            player_interp,
            audio,
            spawn_pos,
            is_daytime: true,
            event_progress: world_events::EventProgress::default(),
            chests: Vec::new(),
            open_chest_idx: None,
            chest_items_cache: [Item::EMPTY; 40],
            hermes_run_ticks: 0,
            double_jump_available: true,
            housing: HousingManager::new(),
            active_dialogue_npc: None,
            active_npc_dialogue_override: None,
            current_biome: BiomeType::Forest,
            housing_query_mode: false,
            housing_feedback: None,
            housing_query_tile: None,
            housing_query_suitable: false,
            show_shop: false,
            show_reforge: false,
            current_guide_tip_idx: 0,
            net_server: None,
            net_client: None,
            remote_players: Default::default(),
            last_host_armor: [0; 3],
            network_notice: None,
            terrain_sync: Default::default(),
            guest_scene: None,
            guest_builders: Default::default(),
            pending_guest_saves: Vec::new(),
            guest_combat: Default::default(),
            combat_network_tick: 0,
            temple_door_unlocked: false,
            moon_lord_countdown_ticks: 0,
            has_selected_world: false,
            world_session_lock: None,
            combat_text: terraria_renderer::combat_text::CombatTextManager::new(),
            announcements: terraria_renderer::combat_text::ChatAnnouncementFeed::new(),
            particles: terraria_renderer::particles::ParticleSystem::new(),
            particles_render_buf: Vec::new(),
            summons: terraria_entities::prelude::SummonManager::new(),
            pylons: terraria_world::prelude::PylonNetwork::new(),
            bestiary: terraria_world::prelude::BestiaryTracker::new(),
            invasion_events: terraria_entities::prelude::InvasionEventManager::new(),
            smart_cursor_enabled: false,
            smart_cursor_target: None,
            sim_tick_counter: 0,
            lazy_asset_cooldown: 0,
            screen_effect_time: 0.0,
            guide_lookup_open: false,
            guide_lookup_material: None,
            guide_lookup_scroll: 0,
            bestiary_open: false,
            bestiary_filter: terraria_renderer::prelude::BestiaryFilter::All,
            bestiary_scroll: 0,
            bestiary_selected: None,
            bestiary_search_query: String::new(),
            journey_powers: terraria_renderer::prelude::JourneyPowersState::new(),
            show_journey_powers: false,
            achievements: terraria_renderer::prelude::AchievementTracker::new(),
            show_achievements: false,
            achievements_filter: terraria_renderer::prelude::AchievementFilter::All,
            achievements_scroll: 0,
            show_emote_wheel: false,
            active_emote: None,
            active_emote_ticks: 0,
            weather_events: terraria_world::prelude::WeatherAndEventsState::new(),
            luck_state: terraria_world::prelude::TerrariaLuckState::default(),
            tile_entity_store: terraria_world::prelude::TileEntityStore::new(),
            town_pets: terraria_entities::prelude::TownPetRoster::new(),
            golf_tracker: terraria_entities::prelude::GolfScoreTracker::new(),
            active_golf_ball: None,
            golf_ball_tee_pos: None,
            last_killed_npc: None,
            recent_dps_damage: Vec::new(),
            terraria_compat_server: None,
            terraria_compat_client: None,
        }
    }

    pub fn sync_open_chest_from_state(&mut self) {
        if let Some(idx) = self.open_chest_idx {
            if idx < self.chests.len() {
                for (i, c_item) in self.chests[idx].items.iter().enumerate().take(40) {
                    self.chest_items_cache[i] = Item {
                        id: c_item.id,
                        stack: c_item.stack as i32,
                        prefix: c_item.prefix,
                        favorite: false,
                    };
                }
            }
        }
    }

    pub fn sync_open_chest_to_state(&mut self) {
        if let Some(idx) = self.open_chest_idx {
            if idx < self.chests.len() {
                for (i, item) in self.chest_items_cache.iter().enumerate().take(40) {
                    self.chests[idx].items[i] = terraria_world_format::ChestItem {
                        id: item.id,
                        stack: item.stack.clamp(0, i16::MAX as i32) as i16,
                        prefix: item.prefix,
                    };
                }
            }
        }
    }

    /// Checks and executes Terraria-compatible Town NPC arrival conditions.
    /// Toggles the player's equipped mount (Slimy Saddle 2430, Honeyed Goggles 2502, or Minecart on Tile 314).
    pub fn toggle_mount(&mut self) {
        if self.player.is_mounted() {
            self.player.dismount();
            return;
        }
        if self.player.inventory.has_item(ItemId::new(2430), 1)
            || self.player.inventory.has_accessory(ItemId::new(2430))
        {
            self.player.mount_slime();
            return;
        }
        if self.player.inventory.has_item(ItemId::new(2502), 1)
            || self.player.inventory.has_accessory(ItemId::new(2502))
        {
            self.player.mount_bee();
            return;
        }
        let tile_pos = WorldPos(self.player.body.center()).to_tile_pos();
        let on_track = (-1..=1).any(|dy| {
            self.world
                .get_tile(TilePos::new(tile_pos.x, tile_pos.y + dy))
                .is_some_and(|t| t.is_active() && t.tile_id == 314)
        });
        if on_track || self.player.inventory.has_item(ItemId::new(2343), 1) {
            self.player.active_mount = Some(ItemId::new(2343));
        }
    }

    pub fn check_town_npc_spawns(&mut self, tick_number: u64) {
        if !self.is_daytime || !tick_number.is_multiple_of(180) {
            return;
        }

        // 1. Guide (NPC 22)
        let has_guide = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 22 && n.active && n.hp > 0);
        if !has_guide {
            let mut free_home = None;
            for r in &self.housing.rooms {
                if !self
                    .housing
                    .assignments
                    .iter()
                    .any(|a| a.home_tile == r.home_tile)
                {
                    free_home = Some(r.home_tile);
                    break;
                }
            }
            if let Some(home) = free_home {
                let spawn_world = home.to_world_top_left();
                let guide_id = self.entities.spawn_guide(spawn_world);
                if let Some(g) = self.entities.npcs.iter_mut().find(|n| n.id == guide_id) {
                    g.home_tile = Some(home);
                    g.homeless = false;
                }
                self.housing.assignments.push(RoomAssignment {
                    npc_type: NpcId(22),
                    home_tile: home,
                });
                self.unlock_achievement("NO_HOBO");
                tracing::info!("Guide arrived and claimed room at {:?}", home);
            }
        }

        // 2. Merchant (NPC 17): Requires >= 50 Silver (5,000 copper) and an empty house
        let has_merchant = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 17 && n.active && n.hp > 0);
        if !has_merchant && self.player.inventory.total_copper_wealth() >= 5_000 {
            let mut free_home = None;
            for r in &self.housing.rooms {
                if !self
                    .housing
                    .assignments
                    .iter()
                    .any(|a| a.home_tile == r.home_tile)
                {
                    free_home = Some(r.home_tile);
                    break;
                }
            }
            if let Some(home) = free_home {
                let spawn_world = home.to_world_top_left();
                let m_id = self.entities.spawn_merchant(spawn_world);
                if let Some(m) = self.entities.npcs.iter_mut().find(|n| n.id == m_id) {
                    m.home_tile = Some(home);
                    m.homeless = false;
                }
                self.housing.assignments.push(RoomAssignment {
                    npc_type: NpcId(17),
                    home_tile: home,
                });
                self.unlock_achievement("NO_HOBO");
                tracing::info!("Merchant arrived and claimed room at {:?}", home);
            }
        }

        // 3. Nurse (NPC 18): Requires player max_hp > 100, Merchant present, and an empty house
        let has_nurse = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 18 && n.active && n.hp > 0);
        if !has_nurse && self.player.max_hp > 100 && has_merchant {
            let mut free_home = None;
            for r in &self.housing.rooms {
                if !self
                    .housing
                    .assignments
                    .iter()
                    .any(|a| a.home_tile == r.home_tile)
                {
                    free_home = Some(r.home_tile);
                    break;
                }
            }
            if let Some(home) = free_home {
                let spawn_world = home.to_world_top_left();
                let n_id = self.entities.spawn_nurse(spawn_world);
                if let Some(n) = self.entities.npcs.iter_mut().find(|n| n.id == n_id) {
                    n.home_tile = Some(home);
                    n.homeless = false;
                }
                self.housing.assignments.push(RoomAssignment {
                    npc_type: NpcId(18),
                    home_tile: home,
                });
                self.unlock_achievement("NO_HOBO");
                tracing::info!("Nurse arrived and claimed room at {:?}", home);
            }
        }

        // 4. Demolitionist (NPC 38): Requires explosive in inventory, Merchant present, and an empty house
        let has_demo = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 38 && n.active && n.hp > 0);
        let has_explosives = self.player.inventory.has_item(ItemId::new(166), 1)
            || self.player.inventory.has_item(ItemId::new(167), 1)
            || self.player.inventory.has_item(ItemId::new(168), 1);
        if !has_demo && has_explosives && has_merchant {
            let mut free_home = None;
            for r in &self.housing.rooms {
                if !self
                    .housing
                    .assignments
                    .iter()
                    .any(|a| a.home_tile == r.home_tile)
                {
                    free_home = Some(r.home_tile);
                    break;
                }
            }
            if let Some(home) = free_home {
                let spawn_world = home.to_world_top_left();
                let d_id = self.entities.spawn_demolitionist(spawn_world);
                if let Some(d) = self.entities.npcs.iter_mut().find(|n| n.id == d_id) {
                    d.home_tile = Some(home);
                    d.homeless = false;
                }
                self.housing.assignments.push(RoomAssignment {
                    npc_type: NpcId::DEMOLITIONIST,
                    home_tile: home,
                });
                tracing::info!("Demolitionist arrived and claimed room at {:?}", home);
            }
        }

        // 5. Clothier (NPC 54): Requires downed_boss_3 (Skeletron defeated) and an empty house
        let has_clothier = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 54 && n.active && n.hp > 0);
        if !has_clothier && self.world_header.downed_boss_3 {
            let mut free_home = None;
            for r in &self.housing.rooms {
                if !self
                    .housing
                    .assignments
                    .iter()
                    .any(|a| a.home_tile == r.home_tile)
                {
                    free_home = Some(r.home_tile);
                    break;
                }
            }
            if let Some(home) = free_home {
                let spawn_world = home.to_world_top_left();
                let c_id = self.entities.spawn_clothier(spawn_world);
                if let Some(cl) = self.entities.npcs.iter_mut().find(|n| n.id == c_id) {
                    cl.home_tile = Some(home);
                    cl.homeless = false;
                }
                self.housing.assignments.push(RoomAssignment {
                    npc_type: NpcId::CLOTHIER,
                    home_tile: home,
                });
                tracing::info!("Clothier arrived and claimed room at {:?}", home);
            }
        }
        self.check_m11_town_arrivals();
    }

    /// Safely saves progress to `save_world_path` without touching the original world.
    pub fn save_progress(&mut self) -> Result<String, String> {
        if self.net_client.is_some() {
            return Err("Guests cannot save the host session as a local world".into());
        }
        self.save_guest_inventories()?;
        let mut saved_rooms = Vec::new();
        for r in &self.housing.assignments {
            saved_rooms.push(terraria_world_format::RoomRecord {
                npc_type: r.npc_type.0,
                home_x: r.home_tile.x,
                home_y: r.home_tile.y,
            });
        }

        let mut full_world = TerrariaWorld {
            header: self.world_header.clone(),
            map: WorldMap::new(self.world.width_tiles, self.world.height_tiles),
            chests: self.chests.clone(),
            signs: self.signs.clone(),
            entities: self.tile_entities.clone(),
            town_npcs: self.persistent_town_npcs(),
            rooms: saved_rooms,
        };

        for x in 0..self.world.width_tiles as i32 {
            for y in 0..self.world.height_tiles as i32 {
                let pos = TilePos::new(x, y);
                if let Some(t) = self.world.get_tile(pos) {
                    full_world.map.set_tile(pos, t);
                }
            }
        }

        let target_path = std::path::Path::new(&self.save_world_path).to_path_buf();
        let orig_path = self
            .original_world_path
            .as_deref()
            .map(std::path::Path::new);

        let owns_lock = self
            .world_session_lock
            .as_ref()
            .is_some_and(|l| l.world_path() == target_path.as_path());
        let temp_session_lock = if !owns_lock
            && orig_path.is_none_or(|orig| orig != target_path.as_path())
            && self
                .profiles
                .owned_world_destination(&target_path)
                .ok()
                .flatten()
                .is_some()
        {
            Some(
                terraria_world_format::WorldSessionLock::try_acquire(&target_path)
                    .map_err(|error| error.to_string())?,
            )
        } else {
            None
        };

        let world_progress = world_progress_save::WorldProgressRecord {
            temple_door_unlocked: self.temple_door_unlocked,
            moon_lord_countdown_ticks: self.moon_lord_countdown_ticks,
        };
        let result = if let Some(target) = self.profiles.owned_world_destination(&target_path)? {
            slime_rain_save::save(
                &target,
                orig_path,
                &mut full_world,
                self.slime_rain_progress(),
                world_progress,
            )
        } else {
            full_world.header.revision = full_world
                .header
                .revision
                .checked_add(1)
                .ok_or_else(|| "World save revision exhausted".to_string())?;
            world_progress_save::stage_for_revision(
                &target_path,
                &full_world.header,
                world_progress,
            )?;
            SafeWorldSaver::save_world_safely(&target_path, orig_path, &full_world)
                .map_err(|error| error.to_string())
        };
        match result {
            Ok(p) => {
                if let Some(lock) = temp_session_lock {
                    self.world_session_lock = Some(lock);
                }
                self.world_header.revision = full_world.header.revision;
                tracing::info!("World safely saved to: {:?}", p);
                Ok(target_path.to_string_lossy().to_string())
            }
            Err(e) => {
                drop(temp_session_lock);
                tracing::error!("Failed to save world safely: {:?}", e);
                Err(e)
            }
        }
    }

    /// Coupled player + world checkpoint save used by both Save & Exit and F5 Quick-Save.
    ///
    /// Uses a write-ahead checkpoint journal (`<world>.htckpt`) with two-phase staging so neither
    /// player nor world can finish in a split-brain state across forced failures or abrupt crashes:
    /// 1. Stage & sync the player `.plr` snapshot to a unique temp file (validating destination).
    /// 2. Acquire the owned session lock (if not already held) and persist `<world>.htckpt`
    ///    binding `(target_revision, world_id, unique_id, world_existed_before, player_sha256)`.
    /// 3. Publish the coupled world `.wld` + revision-bound `.htrain` / `.htprog` transaction.
    /// 4. Commit the staged player snapshot; if commit fails, roll back `.wld` (restoring
    ///    `.wld.bak` on subsequent saves or removing the uncommitted new `.wld` on first save)
    ///    before clearing `<world>.htckpt`. If interrupted between steps 3 and 4, relaunch
    ///    reconciles `<world>.htckpt` under lock into either the complete new or complete prior
    ///    checkpoint before any player or world file is read.
    pub fn save_checkpoint(&mut self) -> Result<String, String> {
        self.save_checkpoint_inner(|_, _| Ok(()))
    }

    #[cfg(test)]
    pub(crate) fn save_checkpoint_with_post_publish_hook<F>(
        &mut self,
        after_world_publish: F,
    ) -> Result<String, String>
    where
        F: FnMut(&std::path::Path, &frontend::StagedPlayerWrite) -> Result<(), String>,
    {
        self.save_checkpoint_inner(after_world_publish)
    }

    fn save_checkpoint_inner<F>(&mut self, mut after_world_publish: F) -> Result<String, String>
    where
        F: FnMut(&std::path::Path, &frontend::StagedPlayerWrite) -> Result<(), String>,
    {
        self.sync_open_chest_to_state();
        let player_data = frontend::snapshot(&self.player, self.player_template.as_ref());
        let mut staged_player = self
            .profiles
            .stage_player_write(self.active_player_path.as_deref(), &player_data)
            .map_err(|e| format!("Player save failed: {e}"))?;

        let target_world_path = std::path::PathBuf::from(&self.save_world_path);
        let world_existed_before = target_world_path.is_file();
        let had_lock_before = self
            .world_session_lock
            .as_ref()
            .is_some_and(|l| l.world_path() == target_world_path.as_path());
        let orig_path = self
            .original_world_path
            .as_deref()
            .map(std::path::Path::new);
        let owned_world_dest = self
            .profiles
            .owned_world_destination(&target_world_path)
            .ok()
            .flatten();

        // Acquire the exclusive world session lock BEFORE writing the journal so no other process
        // can concurrently inspect or reconcile `<world>.htckpt` while this save is in flight.
        if !had_lock_before
            && orig_path.is_none_or(|orig| orig != target_world_path.as_path())
            && owned_world_dest.is_some()
        {
            match terraria_world_format::WorldSessionLock::try_acquire(&target_world_path) {
                Ok(lock) => self.world_session_lock = Some(lock),
                Err(err) => {
                    drop(staged_player);
                    return Err(format!("Save failed: {err}"));
                }
            }
        }

        let prev_revision = match WorldStorage::load_header_from_file(&target_world_path) {
            Ok(hdr) => hdr.revision,
            Err(_) => self.world_header.revision,
        };
        let target_revision = match prev_revision.checked_add(1) {
            Some(rev) => rev,
            None => {
                if !had_lock_before && !world_existed_before {
                    self.release_world_session_lock();
                }
                drop(staged_player);
                return Err("Save failed: World save revision exhausted".into());
            }
        };

        let mut wrote_journal = false;
        if let Some(ref owned_dest) = owned_world_dest {
            let staged_name = staged_player
                .temp_path()
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| "Invalid staged player filename".to_string())?
                .to_string();
            let target_name = staged_player
                .target_path()
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| "Invalid target player filename".to_string())?
                .to_string();
            let journal = checkpoint_journal::CheckpointJournal {
                target_revision,
                world_id: self.world_header.world_id,
                unique_id: self.world_header.unique_id,
                world_existed_before,
                player_sha256: staged_player.sha256(),
                staged_player_name: staged_name,
                target_player_name: target_name,
            };
            if let Err(err) = checkpoint_journal::write(owned_dest, &journal) {
                if !had_lock_before && !world_existed_before {
                    self.release_world_session_lock();
                }
                drop(staged_player);
                return Err(format!("Checkpoint journal failed: {err}"));
            }
            wrote_journal = true;
        }

        let saved_world = match self.save_progress() {
            Ok(path) => path,
            Err(err) => {
                if wrote_journal {
                    if let Some(ref owned_dest) = owned_world_dest {
                        checkpoint_journal::remove(owned_dest);
                    }
                }
                if !had_lock_before && !world_existed_before {
                    self.release_world_session_lock();
                }
                drop(staged_player);
                return Err(format!("Save failed: {err}"));
            }
        };

        let published_world_path = std::path::Path::new(&saved_world);
        let published_revision = self.world_header.revision;
        if let Err(err) = after_world_publish(published_world_path, &staged_player) {
            let rollback = checkpoint_journal::rollback_published_world(
                published_world_path,
                published_revision,
                prev_revision,
                world_existed_before,
            );
            match rollback {
                Ok(restored_rev) => {
                    self.world_header.revision = restored_rev;
                    if wrote_journal {
                        checkpoint_journal::remove(published_world_path);
                    }
                    if !had_lock_before && !world_existed_before {
                        self.release_world_session_lock();
                    }
                    drop(staged_player);
                }
                Err(_) => staged_player.disarm(),
            }
            return Err(format!("Player save commit failed: {err}"));
        }

        match staged_player.commit() {
            Ok(player_path) => {
                if wrote_journal {
                    checkpoint_journal::remove(published_world_path);
                }
                self.active_player_path = Some(player_path);
                self.player_template = Some(player_data);
                self.loaded_world_path = Some(saved_world.clone());
                Ok(saved_world)
            }
            Err(err) => {
                let rollback = checkpoint_journal::rollback_published_world(
                    published_world_path,
                    published_revision,
                    prev_revision,
                    world_existed_before,
                );
                match rollback {
                    Ok(restored_rev) => {
                        self.world_header.revision = restored_rev;
                        if wrote_journal {
                            checkpoint_journal::remove(published_world_path);
                        }
                        if !had_lock_before && !world_existed_before {
                            self.release_world_session_lock();
                        }
                        drop(staged_player);
                    }
                    Err(rb_err) => {
                        tracing::error!(
                            %rb_err,
                            "World rollback failed after player commit error; leaving checkpoint journal intact for reload recovery"
                        );
                        staged_player.disarm();
                    }
                }
                Err(format!("Player save commit failed: {err}"))
            }
        }
    }

    /// Player-facing quick-save (`F5`) handler using coupled player+world checkpoint staging.
    ///
    /// Never writes the world when player staging fails or when replacement confirmation is required.
    pub fn quick_save(&mut self) -> Result<Option<String>, String> {
        if self.needs_save_confirmation() {
            tracing::warn!("Use Save & Exit to confirm replacing the existing world");
            return Ok(None);
        }
        match self.save_checkpoint() {
            Ok(saved_path) => {
                if let Err(error) = self.save_exploration() {
                    tracing::warn!(%error, "World saved but map exploration could not be saved");
                }
                Ok(Some(saved_path))
            }
            Err(error) => {
                tracing::warn!(%error, "Quick-save aborted to keep player and world consistent");
                self.entities.status(format!("Quick-save failed: {error}"));
                Err(error)
            }
        }
    }

    /// Single deterministic 60 Hz simulation tick.
    pub fn tick(
        &mut self,
        tick_number: u64,
        input: &PlayerInput,
        input_state: &mut InputState,
        camera: &Camera2D,
    ) {
        if self.net_client.is_some() {
            self.update_network();
            if self.network_notice.is_none() && self.guest_has_terrain() {
                let hp = self.player.hp;
                if hp > 0 {
                    PlayerController::update(
                        &mut self.player,
                        input,
                        &self.world,
                        &self.tile_registry,
                    );
                    self.player.hp = hp;
                } else {
                    PlayerController::keep_in_world(&mut self.player.body, &self.world);
                }
                self.player_interp.push_tick(self.player.body.position);
                for projectile in &mut self.entities.projectiles {
                    if projectile.proj_type == terraria_core::prelude::ProjectileId::WOODEN_ARROW
                        || magic::is_gem_bolt(projectile.proj_type)
                    {
                        projectile.step(&self.world, &self.tile_registry);
                    }
                }
                self.player.item_animation_ticks =
                    self.player.item_animation_ticks.saturating_sub(1);
                self.send_guest_action(input_state, camera);
                self.update_exploration(tick_number);
            }
            return;
        }
        self.tick_local_recovery(input_state);
        let fishing_pressed = input_state.mouse_left && !input_state.fishing_button_down;
        input_state.fishing_button_down = input_state.mouse_left;
        let right_pressed = input_state.mouse_right && !input_state.right_button_down;
        input_state.right_button_down = input_state.mouse_right;
        self.advance_world_events(tick_number);
        if std::mem::take(&mut input_state.quick_heal_requested) {
            let _ = self.handle_quick_heal();
        }
        if std::mem::take(&mut input_state.quick_mana_requested) {
            let _ = self.handle_quick_mana();
        }
        if std::mem::take(&mut input_state.quick_buff_requested) {
            let _ = self.handle_quick_buff();
        }
        // 1. Process inputs & Player physics
        if self.player.is_sleeping && (input.move_axis.abs() > 0.0 || input.jump || input.down) {
            self.player.wake_from_bed();
        }
        let was_airborne = !self.player.body.on_ground;
        let jump_rising_edge = input.jump && self.player.jump_released;
        let mode = match self.world_header.game_mode {
            1 => 1,
            2 => 2,
            _ => 0,
        };
        let hp_before_physics = self.player.hp;
        let immune_before_physics = self.player.immune_time_ticks;
        PlayerController::update_with_context(
            &mut self.player,
            input,
            &self.world,
            &self.tile_registry,
            mode,
            terraria_items::loot::mix_seed(tick_number),
        );
        if self.player.body.landed_on_bouncy {
            if self.player.hp < hp_before_physics {
                self.player.hp = hp_before_physics;
                self.player.immune_time_ticks = immune_before_physics;
            }
            self.player.fall_start_y = self.player.body.position.y();
        }
        if self.journey_powers.god_mode && self.player.hp < hp_before_physics {
            self.player.hp = hp_before_physics;
        } else if self.player.is_sleeping && self.player.hp < hp_before_physics {
            self.player.wake_from_bed();
        }
        self.begin_local_knockout(input_state);
        self.step_auto_doors();
        if self.player.inventory.has_accessory(ItemId::new(54)) {
            // Hermes Boots (Item 54): Sprint acceleration after 60 continuous ground-movement ticks
            if input.move_axis.abs() > 0.0 && self.player.body.on_ground {
                self.hermes_run_ticks = self.hermes_run_ticks.saturating_add(1);
                if self.hermes_run_ticks >= 60 {
                    self.player.body.velocity.x = input.move_axis.signum() * 5.8;
                }
            } else {
                self.hermes_run_ticks = 0;
            }
        } else {
            self.hermes_run_ticks = 0;
        }

        if self.player.body.on_ground || self.player.is_grappled {
            self.double_jump_available = true;
        } else if self.player.hp > 0
            && self.double_jump_available
            && was_airborne
            && jump_rising_edge
            && self.player.inventory.has_accessory(ItemId::new(53))
        {
            // Cloud in a Bottle (Item 53): Mid-air double jump on fresh jump press
            self.player.body.velocity.y = -5.8 * self.player.gravity_sign();
            self.double_jump_available = false;
            self.player.jump_released = false;
            self.audio.play(SoundId::PlayerJump);
        }

        // Band of Regeneration (Item 49): +1 HP per second (60 ticks)
        if self.player.hp > 0
            && self.player.inventory.has_accessory(ItemId::new(49))
            && tick_number.is_multiple_of(60)
            && self.player.hp < self.player.max_hp
        {
            self.player.hp = (self.player.hp + 1).min(self.player.max_hp);
        }

        // Record player position for render interpolation
        self.player_interp.push_tick(self.player.body.position);

        // Equipment Stat Modifiers (Armor set bonuses)
        let equip_mods = self.player.equipment_stat_modifiers_with_difficulty(mode);
        self.player.max_mana_bonus = equip_mods.max_mana_bonus;
        self.player.magic_damage_mult = equip_mods.magic_damage_mult * equip_mods.all_damage_mult;
        self.player.mana_cost_mult = equip_mods.mana_cost_mult;

        // Player Natural Health & Mana Regeneration Tick (with 1.5x Bed Sleep boost)
        let is_stationary = self.player.body.velocity.length() < 0.1;
        self.player.update_health_regen(mode > 0, !is_stationary);
        if self.player.is_sleeping
            && self.player.hp > 0
            && self.player.hp < self.player.effective_max_hp()
            && terraria_world::sandbox_mechanics::BED_SLEEP_REGEN_MULT > 1.0
            && tick_number.is_multiple_of(2)
        {
            self.player.update_health_regen(mode > 0, false);
        }
        self.player.update_mana_regen(!is_stationary);

        // Advance weapon/tool swing animation ticks
        if self.player.item_animation_ticks > 0 {
            self.player.item_animation_ticks -= 1;
        }
        if self.player.item_animation_ticks == 0
            || self.melee_swing_item != Some(self.player.inventory.active_item().id)
        {
            self.melee_swing_item = None;
        }

        // Decrement action cooldown timers
        if input_state.mine_cooldown > 0 {
            input_state.mine_cooldown -= 1;
        }
        if input_state.place_cooldown > 0 {
            input_state.place_cooldown -= 1;
        }
        self.handle_local_inventory(input_state);
        self.advance_fishing(tick_number);
        let inventory_open = self.player.inventory_open;
        let crafting_pointer = !inventory_open && self.handle_session_crafting(input_state);
        let journey_pointer = self.handle_journey_difficulty_input(input_state);
        let can_use_items = self.player.can_use_items();

        // 2. Mouse Tile Targeting & Interactive Mining / Combat
        let cursor_world = camera.screen_to_world(input_state.cursor_screen_pos);
        self.update_smart_cursor_target(cursor_world);
        let target_tx = (cursor_world.x() / TILE_SIZE).floor() as i32;
        let target_ty = (cursor_world.y() / TILE_SIZE).floor() as i32;
        let target_pos = TilePos::new(target_tx, target_ty);
        let town_target = if self.player.hp > 0
            && input_state.mouse_right
            && !crafting_pointer
            && !journey_pointer
            && !self.housing_query_mode
            && !self.player.inventory_open
        {
            self.town_target_at(cursor_world)
        } else {
            None
        };
        let m11_pointer = self.handle_m11_input(
            input_state,
            crafting_pointer || journey_pointer || town_target.is_some(),
            tick_number,
        );
        if self.active_dialogue_npc.is_some() && self.town_dialogue_view().is_none() {
            self.active_dialogue_npc = None;
            self.active_npc_dialogue_override = None;
            self.show_shop = false;
            self.show_reforge = false;
        }
        let reforge_pointer = self.handle_reforge_pointer(
            input_state,
            camera,
            inventory_open
                || crafting_pointer
                || journey_pointer
                || m11_pointer
                || self.housing_query_mode
                || town_target.is_some(),
            tick_number,
        );

        let player_center = self.player.center();
        let tile_center = Vec2::new(
            (target_tx as f32 + 0.5) * TILE_SIZE,
            (target_ty as f32 + 0.5) * TILE_SIZE,
        );
        let reach_px = if self.journey_powers.placement_range_boost {
            248.0
        } else {
            88.0
        };
        let in_reach = (tile_center - player_center).length() <= reach_px; // 5.5 tiles (+10 with Journey Range Boost)

        // Steer active Magic Missiles toward cursor while left-click is held
        for proj in &mut self.entities.projectiles {
            if proj.proj_type == terraria_core::prelude::ProjectileId::MAGIC_MISSILE_PROJ
                && proj.owner_id == EntityId(0)
                && proj.active
            {
                if can_use_items && !inventory_open && input_state.mouse_left {
                    proj.target_cursor = Some(cursor_world.0);
                } else {
                    proj.target_cursor = None;
                }
            }
        }

        // Quick Grapple input (KeyE)
        if std::mem::take(&mut input_state.quick_grapple_requested) && can_use_items {
            let aim_vec = cursor_world.0 - player_center;
            // Retract existing hooks for single-hook systems
            self.entities.retract_hooks(EntityId(0));
            self.entities.spawn_grappling_hook(
                EntityId(0),
                WorldPos::new(player_center.x, player_center.y),
                aim_vec,
                terraria_core::prelude::ProjectileId::HOOK,
            );
            self.audio.play(SoundId::ItemSwing);
            tracing::info!("Fired Grappling Hook towards {:?}", aim_vec);
        }

        // Grappling Hook Kinematics & Pulling
        let latched_hooks = self.entities.get_latched_hooks(EntityId(0));
        if !latched_hooks.is_empty() && self.player.can_move() {
            let hook = latched_hooks[0];
            self.player.is_grappled = true;
            self.player.body.gravity = 0.0;
            self.player.fall_start_y = self.player.body.position.y(); // Cancels fall damage!

            let to_hook = hook.body.position.0 - player_center;
            let dist = to_hook.length();
            if dist > 18.0 {
                self.player.body.velocity = to_hook.normalize() * hook.pull_speed;
            } else {
                self.player.body.velocity = Vec2::ZERO; // Suspended at hook anchor!
            }

            if input.jump {
                self.entities.retract_hooks(EntityId(0));
                self.player.is_grappled = false;
                self.player.body.velocity.y = -5.01;
                self.player.body.gravity = 0.4;
                self.audio.play(SoundId::PlayerJump);
            }
        } else if self.player.is_grappled {
            self.player.is_grappled = false;
            self.player.body.gravity = 0.4;
        }

        // Left Click: Interactive Screen-Space UI Clicks, Weapon Swing, Ranged Firing, or Mining
        if can_use_items
            && !inventory_open
            && !crafting_pointer
            && !journey_pointer
            && !m11_pointer
            && !reforge_pointer
            && !self.housing_query_mode
            && input_state.mouse_left
            && input_state.mine_cooldown == 0
        {
            let cx = input_state.cursor_screen_pos.x;
            let cy = input_state.cursor_screen_pos.y;
            let mut ui_handled = false;

            // 1. Hotbar Slot Click (20..480, 20..62)
            if (20.0..=62.0).contains(&cy) && (20.0..=20.0 + 10.0 * 46.0).contains(&cx) {
                let rel_x = cx - 20.0;
                let slot_idx = (rel_x / 46.0) as usize;
                if slot_idx < 10 && (rel_x % 46.0) <= 42.0 {
                    self.player.inventory.select_slot(slot_idx);
                    input_state.mine_cooldown = 12;
                    ui_handled = true;
                }
            }

            // 2. Active NPC Dialogue Buttons & Shop Slots
            if !ui_handled {
                if let Some((_, _, has_shop, has_heal, has_curse)) = self.town_dialogue_view() {
                    let win_w = 420.0;
                    let win_x = (camera.viewport_size.x - win_w) * 0.5;
                    let win_y = 70.0;
                    let btn_y = win_y + 68.0;
                    let btn_h = 24.0;

                    if cy >= btn_y && cy <= btn_y + btn_h {
                        let mut btn_x = win_x + 12.0;
                        if has_shop {
                            if cx >= btn_x && cx <= btn_x + 65.0 {
                                input_state.dialogue_action_requested =
                                    Some(DialogueAction::ToggleShop);
                                input_state.mine_cooldown = 15;
                                ui_handled = true;
                            }
                            btn_x += 75.0;
                        }
                        if !ui_handled && has_heal {
                            if cx >= btn_x && cx <= btn_x + 65.0 {
                                input_state.dialogue_action_requested = Some(DialogueAction::Heal);
                                input_state.mine_cooldown = 15;
                                ui_handled = true;
                            }
                            btn_x += 75.0;
                        }
                        if !ui_handled && has_curse {
                            if cx >= btn_x && cx <= btn_x + 65.0 {
                                input_state.dialogue_action_requested = Some(DialogueAction::Curse);
                                input_state.mine_cooldown = 15;
                                ui_handled = true;
                            }
                            btn_x += 75.0;
                        }
                        if self.town_offers_reforge() {
                            btn_x += 75.0;
                        }
                        // Help Button
                        if !ui_handled && cx >= btn_x && cx <= btn_x + 60.0 {
                            input_state.dialogue_action_requested = Some(DialogueAction::NextTip);
                            input_state.mine_cooldown = 15;
                            ui_handled = true;
                        }
                        // Close Button
                        let close_x = win_x + win_w - 72.0;
                        if !ui_handled && cx >= close_x && cx <= close_x + 60.0 {
                            input_state.dialogue_action_requested = Some(DialogueAction::Close);
                            input_state.mine_cooldown = 15;
                            ui_handled = true;
                        }
                    }

                    // Town NPC Happiness Button (pixel-exact renderer layout)
                    let (h_pos, h_size) =
                        WorldRenderer::happiness_dialogue_button_rect(camera.viewport_size.x);
                    if !ui_handled
                        && cx >= h_pos.x
                        && cx <= h_pos.x + h_size.x
                        && cy >= h_pos.y
                        && cy <= h_pos.y + h_size.y
                    {
                        input_state.dialogue_action_requested = Some(DialogueAction::Happiness);
                        input_state.mine_cooldown = 15;
                        ui_handled = true;
                    }

                    // Shop Grid Slots Click
                    if !ui_handled && self.show_shop && has_shop {
                        let shop_w = 420.0;
                        let shop_x = (camera.viewport_size.x - shop_w) * 0.5;
                        let shop_y = 180.0;
                        for idx in 0..8 {
                            let col = (idx % 4) as f32;
                            let row = (idx / 4) as f32;
                            let sx = shop_x + 14.0 + col * 48.0;
                            let sy = shop_y + 10.0 + row * 52.0;
                            if cx >= sx && cx <= sx + 42.0 && cy >= sy && cy <= sy + 42.0 {
                                input_state.shop_buy_slot_requested = Some(idx);
                                input_state.mine_cooldown = 15;
                                ui_handled = true;
                                break;
                            }
                        }
                    }
                }
            }

            // 3. Open Chest Action Buttons (Loot All, Deposit All, Quick Stack)
            if !ui_handled && self.open_chest_idx.is_some() {
                let btn_x = 20.0 + 10.0 * 42.0 + 8.0;
                if cx >= btn_x && cx <= btn_x + 92.0 {
                    for i in 0..3 {
                        let by = 75.0 + (i as f32) * 32.0;
                        if cy >= by && cy <= by + 24.0 {
                            match i {
                                0 => input_state.loot_all_requested = true,
                                1 => input_state.deposit_all_requested = true,
                                _ => input_state.quick_stack_requested = true,
                            }
                            input_state.mine_cooldown = 15;
                            ui_handled = true;
                            break;
                        }
                    }
                }
            }

            let active_item_id = self.player.inventory.active_item().id;
            let is_melee_weapon = matches!(active_item_id.0, 24 | 3507 | 3508);

            if ui_handled {
                // Handled by screen-space UI button/slot click
            } else if active_item_id.0 == 1291 {
                if self.try_use_life_fruit() {
                    input_state.mine_cooldown = 15;
                }
            } else if parity_systems::shimmer_upgrade_name(active_item_id).is_some() {
                if self.try_use_shimmer_upgrade(active_item_id) {
                    input_state.mine_cooldown = 15;
                }
            } else if matches!(active_item_id.0, 1315 | 2767 | 1844 | 1958 | 3828) {
                if self.try_use_event_summon_item(active_item_id) {
                    input_state.mine_cooldown = 30;
                }
            } else if parity_systems::mount_id_for_item(active_item_id).is_some() {
                if self.try_use_mount_item(active_item_id) {
                    input_state.mine_cooldown = 20;
                }
            } else if parity_systems::endgame_sword_beam_stats(active_item_id).is_some() {
                if let Some(cd) =
                    self.try_fire_endgame_sword_beam(active_item_id, cursor_world, mode)
                {
                    input_state.mine_cooldown = cd;
                }
            } else if terraria_entities::prelude::MinionKind::from_item_id(active_item_id).is_some()
            {
                if self.try_use_summon_staff(active_item_id, cursor_world) {
                    input_state.mine_cooldown = 20;
                } else {
                    input_state.mine_cooldown = 12;
                }
            } else if parity_systems::whip_weapon_stats(active_item_id).is_some() {
                if let Some(cd) = self.try_use_whip(active_item_id, cursor_world, mode) {
                    input_state.mine_cooldown = cd;
                }
            } else if u16::try_from(active_item_id.0)
                .ok()
                .and_then(terraria_entities::prelude::BugNetKind::from_item_id)
                .is_some()
            {
                let _ = self.try_use_bug_net(active_item_id);
                self.player.item_animation_ticks = 18;
                input_state.mine_cooldown = 18;
            } else if u16::try_from(active_item_id.0)
                .ok()
                .and_then(terraria_entities::prelude::release_critter_item)
                .is_some()
            {
                if self.try_release_critter(active_item_id) {
                    input_state.mine_cooldown = 15;
                }
            } else if parity_systems::golf_club_for_item(active_item_id).is_some() {
                let aim_dir = multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
                if self.try_swing_golf_club(active_item_id, aim_dir) {
                    input_state.mine_cooldown = 20;
                }
            } else if is_melee_weapon {
                if self.player.item_animation_ticks == 0 {
                    self.melee_swing_item = Some(active_item_id);
                    let melee_anim =
                        PlayerController::effective_melee_animation_time(&self.player, 18);
                    self.player.item_animation_ticks = melee_anim;
                    if let Ok(raw_id) = u16::try_from(active_item_id.0) {
                        let prof =
                            terraria_items::item_use_catalog::resolve_item_use_profile(raw_id);
                        self.player.begin_item_use_animation(
                            raw_id,
                            prof.use_style,
                            melee_anim.min(u32::from(u16::MAX)) as u16,
                        );
                    }
                    input_state.mine_cooldown =
                        PlayerController::effective_melee_use_time(&self.player, 14);
                    self.audio.play(SoundId::ItemSwing);
                    let swing_dir =
                        if self.player.direction == terraria_core::prelude::Direction::Left {
                            -1.0
                        } else {
                            1.0
                        };
                    let swing_center =
                        WorldPos::new(player_center.x + swing_dir * 22.0, player_center.y);
                    let _ = self.slash_cuttable_tiles_in_swing(swing_center, 28.0);
                }
            } else if active_item_id == multiplayer_combat::WOODEN_BOW {
                if self
                    .player
                    .inventory
                    .consume_item(multiplayer_combat::WOODEN_ARROW, 1)
                {
                    let aim_dir =
                        multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
                    self.player.direction = multiplayer_combat::aim_direction(aim_dir);
                    multiplayer_combat::fire_wooden_arrow(
                        &mut self.entities,
                        EntityId(0),
                        player_center,
                        aim_dir,
                    );
                    self.player.begin_item_use_animation(39, 5, 18);
                    self.player.item_animation_ticks = 18;
                    input_state.mine_cooldown = 18;
                    self.audio.play(SoundId::BowShoot);
                    tracing::info!("Fired Wooden Arrow towards {:?}", aim_dir);
                }
            } else if active_item_id.0 == 42 {
                // Shuriken: Consumes 1 shuriken
                if self.player.inventory.has_item(ItemId::new(42), 1) {
                    self.player.inventory.consume_item(ItemId::new(42), 1);
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 {
                        to_cursor.normalize()
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    self.player.direction = if aim_dir.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let shuriken_vel = aim_dir * 9.0;
                    self.entities.spawn_shuriken(
                        EntityId(0),
                        WorldPos::new(player_center.x, player_center.y),
                        shuriken_vel,
                        10,  // Damage
                        2.0, // Knockback
                    );
                    self.player.begin_item_use_animation(42, 1, 15);
                    self.player.item_animation_ticks = 15;
                    input_state.mine_cooldown = 15;
                    self.audio.play(SoundId::ItemSwing);
                    tracing::info!("Threw Shuriken towards {:?}", aim_dir);
                }
            } else if active_item_id.0 == 127 {
                // Space Gun (Item 127): 0 mana if full Meteor Armor equipped, else 6 mana
                let mana_cost = if self.player.inventory.space_gun_free_mana() {
                    0
                } else {
                    6
                };
                if self.player.consume_mana(mana_cost) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 {
                        to_cursor.normalize()
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    self.player.direction = if aim_dir.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let laser_vel = aim_dir * 10.0;
                    let dmg = (17.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_laser(
                        EntityId(0),
                        WorldPos::new(player_center.x, player_center.y),
                        laser_vel,
                        dmg,
                        0.5,
                    );
                    self.player.begin_item_use_animation(127, 5, 17);
                    self.player.item_animation_ticks = 17;
                    input_state.mine_cooldown = 17;
                    self.audio.play(SoundId::SpaceGunShoot);
                    tracing::info!(
                        "Fired Space Gun Laser towards {:?} (Cost: {} mana, Dmg: {})",
                        aim_dir,
                        mana_cost,
                        dmg
                    );
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Space Gun!");
                }
            } else if active_item_id.0 == 165 {
                // Water Bolt (Item 165): 10 mana, bounces 5 times, pierces up to 10 enemies
                if self.player.consume_mana(10) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 {
                        to_cursor.normalize()
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    self.player.direction = if aim_dir.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let bolt_vel = aim_dir * 4.5;
                    let dmg = (19.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_water_bolt(
                        EntityId(0),
                        WorldPos::new(player_center.x, player_center.y),
                        bolt_vel,
                        dmg,
                        5.0,
                    );
                    self.player.begin_item_use_animation(165, 5, 17);
                    self.player.item_animation_ticks = 17;
                    input_state.mine_cooldown = 17;
                    self.audio.play(SoundId::WaterBoltShoot);
                    tracing::info!("Fired Water Bolt towards {:?} (Dmg: {})", aim_dir, dmg);
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Water Bolt!");
                }
            } else if active_item_id.0 == 64 {
                // Vilethorn (Item 64): 10 mana, passes through solid tiles
                if self.player.consume_mana(10) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 {
                        to_cursor.normalize()
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    self.player.direction = if aim_dir.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let thorn_vel = aim_dir * 8.0;
                    let dmg = (10.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_vilethorn(
                        EntityId(0),
                        WorldPos::new(player_center.x, player_center.y),
                        thorn_vel,
                        dmg,
                        1.0,
                    );
                    self.player.begin_item_use_animation(64, 5, 28);
                    self.player.item_animation_ticks = 28;
                    input_state.mine_cooldown = 28;
                    self.audio.play(SoundId::MagicShoot);
                    tracing::info!("Cast Vilethorn towards {:?} (Dmg: {})", aim_dir, dmg);
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Vilethorn!");
                }
            } else if active_item_id.0 == 113 {
                // Magic Missile (Item 113): 12 mana, steerable toward cursor while mouse is held
                if self.player.consume_mana(12) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 {
                        to_cursor.normalize()
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    self.player.direction = if aim_dir.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let missile_vel = aim_dir * 6.0;
                    let dmg = (27.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_magic_missile(
                        EntityId(0),
                        WorldPos::new(player_center.x, player_center.y),
                        missile_vel,
                        dmg,
                        5.0,
                        Some(cursor_world.0),
                    );
                    self.player.begin_item_use_animation(113, 5, 18);
                    self.player.item_animation_ticks = 18;
                    input_state.mine_cooldown = 18;
                    self.audio.play(SoundId::MagicShoot);
                    tracing::info!(
                        "Launched Magic Missile towards {:?} (Dmg: {})",
                        aim_dir,
                        dmg
                    );
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Magic Missile!");
                }
            } else if let Some(staff) = magic::GemStaff::for_item(active_item_id) {
                let aim = multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
                if staff.cast(&mut self.player, EntityId(0), aim, &mut self.entities) {
                    self.player.direction = multiplayer_combat::aim_direction(aim);
                    if let Ok(raw_id) = u16::try_from(active_item_id.0) {
                        self.player.begin_item_use_animation(
                            raw_id,
                            5,
                            u16::from(magic::CAST_TICKS),
                        );
                    }
                    self.player.item_animation_ticks = u32::from(magic::CAST_TICKS);
                    input_state.mine_cooldown = u32::from(magic::CAST_TICKS);
                    self.audio.play(SoundId::MagicShoot);
                } else {
                    input_state.mine_cooldown = 12;
                }
            } else if matches!(active_item_id.0, 166 | 167 | 168 | 235) {
                // Bomb (166), Dynamite (167), Grenade (168), Sticky Bomb (235)
                if self.player.inventory.consume_item(active_item_id, 1) {
                    let aim_dir =
                        multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
                    self.player.direction = multiplayer_combat::aim_direction(aim_dir);
                    let throw_speed = if active_item_id.0 == 167 { 4.5 } else { 5.5 };
                    let throw_vel = aim_dir * throw_speed;
                    self.entities.spawn_explosive(
                        active_item_id,
                        WorldPos::new(player_center.x, player_center.y),
                        throw_vel,
                    );
                    self.player.item_animation_ticks = 20;
                    input_state.mine_cooldown = 25;
                    self.audio.play(SoundId::ItemSwing);
                    tracing::info!(
                        "Threw explosive item {} towards {:?}",
                        active_item_id.0,
                        aim_dir
                    );
                }
            } else if terraria_entities::pets::pet_projectile(active_item_id).is_some() {
                // Vanity Pet summoning item (non-consumable)
                self.entities
                    .set_vanity_pet(Some(active_item_id), self.player.body.position);
                self.player.item_animation_ticks = 20;
                input_state.mine_cooldown = 20;
                self.audio.play(SoundId::ManaRestore);
                tracing::info!("Summoned vanity pet from item {}", active_item_id.0);
            } else if let Some(pole_power) = fishing_pole_power(active_item_id) {
                if fishing_pressed {
                    self.use_fishing_pole(target_pos, active_item_id, pole_power, tick_number);
                }
            } else if u16::try_from(active_item_id.0).ok().is_some_and(|raw_id| {
                matches!(
                    terraria_items::item_use_catalog::classify_item_action(raw_id),
                    terraria_items::item_use_catalog::ItemActionKind::MeleeWeapon { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::RangedWeapon { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::MagicWeapon { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::SummonWeapon { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::ConsumeHeal { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::ConsumeMana { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::ConsumeBuff { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::SummonMount { .. }
                        | terraria_items::item_use_catalog::ItemActionKind::SummonPet { .. }
                )
            }) {
                let outcome = self.dispatch_universal_item_use(
                    active_item_id,
                    cursor_world,
                    target_pos,
                    in_reach,
                    tick_number,
                );
                if outcome.cooldown_ticks > 0 {
                    input_state.mine_cooldown = outcome.cooldown_ticks;
                }
            } else if in_reach || self.smart_cursor_target.is_some() {
                let mine_target = self.smart_cursor_target.unwrap_or(target_pos);
                let mine_tx = mine_target.x;
                let mine_ty = mine_target.y;
                let mine_tile_center = Vec2::new(
                    (mine_tx as f32 + 0.5) * TILE_SIZE,
                    (mine_ty as f32 + 0.5) * TILE_SIZE,
                );
                let mine_in_reach = if self.smart_cursor_target.is_some() {
                    (mine_tile_center - player_center).length() <= 96.0
                } else {
                    in_reach
                };
                if mine_in_reach {
                    let (pick_power, axe_power) = match active_item_id.0 {
                        3505 | 3509 => (35, 0), // Copper Pickaxe (legacy fixture / native ID)
                        3506 => (0, 35),        // Copper Axe
                        3515 => (45, 0),        // Silver Pickaxe
                        3521 => (55, 0),        // Gold Pickaxe
                        1 => (40, 0),           // Iron Pickaxe
                        _ => (
                            self.item_registry
                                .get(active_item_id)
                                .map_or(10, |def| def.pickaxe_power),
                            self.item_registry
                                .get(active_item_id)
                                .map_or(10, |def| def.axe_power),
                        ),
                    };

                    self.melee_swing_item = (matches!(active_item_id.0, 3505..=3506 | 3509)
                        || self.item_registry.get(active_item_id).is_some_and(|def| {
                            def.pickaxe_power > 0 || def.axe_power > 0 || def.hammer_power > 0
                        }))
                    .then_some(active_item_id);
                    self.player.item_animation_ticks =
                        PlayerController::effective_melee_animation_time(&self.player, 15);
                    input_state.mine_cooldown =
                        PlayerController::effective_melee_use_time(&self.player, 4);

                    let mined_tile_id = self
                        .world
                        .get_tile(mine_target)
                        .filter(|t| t.is_active())
                        .map(|t| t.tile_id);

                    if mined_tile_id == Some(238)
                        && self.try_trigger_plantera_from_bulb(mine_target)
                    {
                        input_state.mine_cooldown = 20;
                    } else if (mined_tile_id == Some(28)
                        && self.handle_pot_break(mine_target, tick_number).is_some())
                        || (matches!(mined_tile_id, Some(82..=84))
                            && self
                                .handle_herb_harvest(mine_target, active_item_id)
                                .is_some())
                    {
                        input_state.mine_cooldown = 8;
                    } else if mined_tile_id == Some(26)
                        && self.world_header.hard_mode
                        && (active_item_id.0 == 367
                            || self
                                .item_registry
                                .get(active_item_id)
                                .is_some_and(|def| def.hammer_power >= 80))
                    {
                        if self.smash_hardmode_altar(mine_target).is_some() {
                            input_state.mine_cooldown = 15;
                        }
                    } else if mined_tile_id == Some(31) {
                        let hammer_power = self
                            .item_registry
                            .get(active_item_id)
                            .map_or(0, |def| def.hammer_power);
                        if hammer_power > 0
                            && self.try_break_evil_orb(mine_target, hammer_power, false)
                        {
                            input_state.mine_cooldown = 15;
                            self.audio.play_spatial(
                                SoundId::Dig,
                                WorldPos::new(mine_tile_center.x, mine_tile_center.y),
                                self.player.body.position,
                            );
                        }
                    } else if self.try_use_wiring_tool(mine_target, active_item_id) {
                        input_state.mine_cooldown = 10;
                    } else if let Some((drop_id, drop_count)) = self.tile_interaction.mine_tile(
                        &self.world,
                        mine_target,
                        pick_power,
                        axe_power,
                    ) {
                        if let Some(tid) = mined_tile_id {
                            self.record_mine_particles(mine_target, tid, true);
                            if tid == 5 || drop_id == ItemId::WOOD {
                                self.unlock_achievement("TIMBER");
                            }
                            if matches!(tid, 6..=9 | 22 | 166..=169 | 204) {
                                self.unlock_achievement("OOO_SHINY");
                            }
                        }
                        if matches!(mined_tile_id, Some(21 | 467)) {
                            if let Some(open_idx) = self.open_chest_idx {
                                let broken_is_open = self.chests.get(open_idx).is_some_and(|c| {
                                    (c.x == mine_tx || c.x + 1 == mine_tx)
                                        && (c.y == mine_ty || c.y + 1 == mine_ty)
                                });
                                if broken_is_open {
                                    self.sync_open_chest_to_state();
                                    self.open_chest_idx = None;
                                    tracing::info!(
                                        "Closed open chest {} after chest tile was mined",
                                        open_idx
                                    );
                                }
                            }
                        }
                        self.liquid_sim.wake_neighbors(mine_target);
                        self.audio.play_spatial(
                            SoundId::Dig,
                            WorldPos::new(mine_tx as f32 * TILE_SIZE, mine_ty as f32 * TILE_SIZE),
                            self.player.body.position,
                        );
                        let drop_pos = WorldPos::new(
                            mine_tx as f32 * TILE_SIZE + 2.0,
                            mine_ty as f32 * TILE_SIZE + 2.0,
                        );
                        let rand_vx = ((tick_number % 7) as f32 - 3.0) * 0.4;
                        self.entities.spawn_dropped_item(
                            Item::new(drop_id, drop_count),
                            drop_pos,
                            Vec2::new(rand_vx, -2.5),
                        );
                        tracing::info!(
                            "Mined tile at {:?}, dropped {}x item ID {}",
                            mine_target,
                            drop_count,
                            drop_id.0
                        );
                    } else if let Some(tid) = mined_tile_id {
                        if self.tile_interaction.damage_map.contains_key(&mine_target) {
                            self.record_mine_particles(mine_target, tid, false);
                        }
                    }
                    if self.melee_swing_item.is_some() {
                        let _ =
                            self.slash_cuttable_tiles_in_swing(WorldPos(mine_tile_center), 20.0);
                    }
                }
            }
        }

        // 2b. Combat Resolution: Weapon Hitbox vs Active NPCs
        let combat_difficulty = match self.world_header.game_mode {
            1 => GameDifficulty::Expert,
            2 => GameDifficulty::Master,
            _ => GameDifficulty::Classic,
        };
        if self.player.item_animation_ticks > 0
            && self.melee_swing_item == Some(self.player.inventory.active_item().id)
        {
            let px = self.player.body.position.x();
            let py = self.player.body.position.y();
            let is_left = self.player.direction == terraria_core::prelude::Direction::Left;
            let swing_x = if is_left { px - 28.0 } else { px + 14.0 };
            let swing_y = py - 4.0;
            let swing_w = 32.0;
            let swing_h = 48.0;
            let swing_center = WorldPos::new(swing_x + swing_w * 0.5, swing_y + swing_h * 0.5);
            let _ = self.slash_cuttable_tiles_in_swing(swing_center, 24.0);

            let active_item = self.player.inventory.active_item();
            let (base_dmg, base_kb) = match active_item.id.0 {
                757 => (85, 6.5),        // Terra Blade
                3063 => (200, 6.5),      // Meowmere
                3065 => (170, 6.5),      // Star Wrath
                4956 => (190, 6.5),      // Zenith
                3507 | 3508 => (8, 4.0), // Copper swords
                24 => (7, 3.5),          // Wooden Sword
                3505 | 3509 => (4, 2.0), // Copper Pickaxe
                3506 => (3, 2.0),        // Copper Axe
                other => u16::try_from(other)
                    .ok()
                    .and_then(terraria_items::prelude::lookup_catalog_item)
                    .filter(|cat| cat.damage > 0)
                    .map_or((2, 1.0), |cat| (cat.damage, cat.knockback.max(1.0))),
            };

            let contact_weapon = matches!(
                active_item.id.0,
                24 | 757 | 3063 | 3065 | 3505..=3509 | 4956
            ) || u16::try_from(active_item.id.0)
                .ok()
                .and_then(terraria_items::prelude::lookup_catalog_item)
                .is_some_and(|cat| cat.damage > 0 && cat.melee());
            let (damage, knockback) = if contact_weapon {
                let prefix = terraria_items::reforge::stat_modifiers(active_item.prefix);
                let damage =
                    (base_dmg as f32 * self.player.melee_damage_multiplier()).round() as i32;
                (damage.max(1), base_kb * prefix.knockback_mult)
            } else {
                (base_dmg, base_kb)
            };
            for npc in &mut self.entities.npcs {
                if !npc.active || npc.friendly || npc.invulnerable_ticks > 0 {
                    continue;
                }
                let n_pos = npc.body.position;
                let n_size = npc.body.size;

                let overlap = swing_x < n_pos.x() + n_size.x
                    && swing_x + swing_w > n_pos.x()
                    && swing_y < n_pos.y() + n_size.y
                    && swing_y + swing_h > n_pos.y();

                if overlap {
                    let is_crit = if contact_weapon {
                        self.player.roll_critical_hit(
                            terraria_items::loot::mix_seed(
                                tick_number.rotate_left(32) ^ u64::from(npc.id.0),
                            ),
                            false,
                        )
                    } else {
                        tick_number.is_multiple_of(25)
                    };
                    let dmg = CombatSolver::calculate_damage(
                        damage,
                        npc.defense,
                        GameDifficulty::Classic, // Enemy defense always uses 0.5x in Terraria
                        is_crit,
                    );
                    let kb =
                        calculate_knockback(knockback, npc.knockback_resist, self.player.direction);
                    let killed = parity_systems::apply_damage_to_npc(npc, dmg, kb, self.is_daytime);
                    if dmg > 0 {
                        let now = self.screen_effect_time;
                        self.recent_dps_damage.push((now, dmg));
                        self.recent_dps_damage.retain(|&(t, _)| now - t <= 3.0);
                    }

                    self.combat_text
                        .spawn_damage(npc.body.center(), dmg, is_crit);
                    self.particles.emit_hit_gore(
                        npc.body.center(),
                        Vec2::new(if is_left { -1.0 } else { 1.0 }, -0.3),
                        parity_systems::npc_gore_color(npc.npc_type),
                        if killed { 12 } else { 5 },
                    );
                    self.audio
                        .play_sound_id_styled(3, u16::from(npc.hit_sound_style()));
                    tracing::info!(
                        "Hit {} for {} damage (crit: {}). NPC HP: {}/{}",
                        npc.name,
                        dmg,
                        is_crit,
                        npc.hp,
                        npc.max_hp
                    );

                    if killed {
                        self.audio
                            .play_sound_id_styled(4, u16::from(npc.death_sound_style()));
                        tracing::info!("Slain {}", npc.name);
                    }
                }
            }
        }

        // 2b-2. Projectile Combat Resolution: Projectile Hitboxes vs Active NPCs
        for proj in &mut self.entities.projectiles {
            if !proj.active
                || proj.damage <= 0
                || proj.blast_radius_tiles > 0
                || multiplayer_combat::is_hostile_projectile(proj)
            {
                continue;
            }
            let p_min_x = proj.body.position.x();
            let p_max_x = p_min_x + proj.body.size.x;
            let p_min_y = proj.body.position.y();
            let p_max_y = p_min_y + proj.body.size.y;

            for npc in &mut self.entities.npcs {
                if !npc.active || npc.friendly || npc.invulnerable_ticks > 0 {
                    continue;
                }
                let n_min_x = npc.body.position.x();
                let n_max_x = n_min_x + npc.body.size.x;
                let n_min_y = npc.body.position.y();
                let n_max_y = n_min_y + npc.body.size.y;

                let overlap = p_min_x < n_max_x
                    && p_max_x > n_min_x
                    && p_min_y < n_max_y
                    && p_max_y > n_min_y;

                if overlap {
                    let is_crit = tick_number.is_multiple_of(25);
                    let dmg = CombatSolver::calculate_damage(
                        proj.damage,
                        npc.defense,
                        GameDifficulty::Classic, // Enemy defense always uses 0.5x in Terraria
                        is_crit,
                    );
                    let kb_dir = if proj.body.velocity.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let kb = calculate_knockback(proj.knockback, npc.knockback_resist, kb_dir);
                    let killed = parity_systems::apply_damage_to_npc(npc, dmg, kb, self.is_daytime);
                    if dmg > 0 {
                        let now = self.screen_effect_time;
                        self.recent_dps_damage.push((now, dmg));
                        self.recent_dps_damage.retain(|&(t, _)| now - t <= 3.0);
                    }

                    self.combat_text
                        .spawn_damage(npc.body.center(), dmg, is_crit);
                    self.particles.emit_hit_gore(
                        npc.body.center(),
                        proj.body.velocity.normalize_or_zero(),
                        parity_systems::npc_gore_color(npc.npc_type),
                        if killed { 12 } else { 5 },
                    );
                    self.audio
                        .play_sound_id_styled(3, u16::from(npc.hit_sound_style()));
                    tracing::info!(
                        "Projectile {} hit {} for {} damage! HP: {}/{}",
                        proj.proj_type.0,
                        npc.name,
                        dmg,
                        npc.hp,
                        npc.max_hp
                    );

                    if killed {
                        self.audio
                            .play_sound_id_styled(4, u16::from(npc.death_sound_style()));
                    }

                    if proj.penetrations > 0 {
                        proj.penetrations -= 1;
                        if proj.penetrations <= 0 {
                            proj.active = false;
                            break;
                        }
                    }
                }
            }
        }

        // 2c. Monster Contact Damage to Player
        if self.player.hp <= 0 {
            self.player.body.velocity = Vec2::ZERO;
        } else if !self.journey_powers.god_mode && self.player.immune_time_ticks == 0 {
            if let Some(npc) =
                multiplayer_combat::contact_enemy(&self.entities.npcs, self.player.body.aabb())
            {
                let hit =
                    multiplayer_combat::apply_contact_hit(&mut self.player, npc, mode, tick_number);
                if hit.damage > 0 {
                    let kb_dir = if npc.body.position.x() < self.player.body.position.x() {
                        1.0
                    } else {
                        -1.0
                    };
                    self.player.body.velocity = Vec2::new(kb_dir * 4.8, -3.8);

                    self.audio.play(SoundId::PlayerHit);
                    tracing::warn!(
                        "Player took {} damage from {}! Player HP: {}/{}",
                        hit.damage,
                        npc.name,
                        self.player.hp,
                        self.player.max_hp
                    );
                    self.record_player_hurt_feedback(hit.damage, kb_dir);
                }
            }
        }
        self.begin_local_knockout(input_state);

        // Right Click: Container Interaction, Boss Summoning, or Block Placement
        if self.player.can_use_items()
            && !inventory_open
            && !crafting_pointer
            && !journey_pointer
            && !m11_pointer
            && !self.housing_query_mode
            && town_target.is_none()
            && input_state.mouse_right
            && input_state.place_cooldown == 0
        {
            let active_item = *self.player.inventory.active_item();

            if active_item.id.0 == 43 {
                // 1. Suspicious Looking Eye (Boss Summoning) - Usable anywhere
                if !self.is_daytime {
                    let boss_alive = self
                        .entities
                        .npcs
                        .iter()
                        .any(|n| n.npc_type.0 == 4 && n.active);
                    if !boss_alive {
                        self.player.inventory.consume_item(ItemId::new(43), 1);
                        let p = self.player.body.position;
                        let boss_id = self
                            .entities
                            .spawn_eye_of_cthulhu(WorldPos::new(p.x() + 80.0, p.y() - 250.0));
                        self.audio.play(SoundId::Roar);
                        self.announcements.push_boss("Eye of Cthulhu has awoken!");
                        input_state.place_cooldown = 30;
                        tracing::info!("Eye of Cthulhu has awoken! (Boss ID {:?})", boss_id);
                    }
                } else {
                    tracing::info!("The Eye of Cthulhu can only be summoned at night.");
                }
            } else if matches!(active_item.id.0, 544 | 556 | 557) {
                if !self.is_daytime {
                    self.player.inventory.consume_item(active_item.id, 1);
                    let p = self.player.body.position;
                    let spawn = WorldPos::new(p.x() + 120.0, p.y() - 260.0);
                    let boss_msg = match active_item.id.0 {
                        544 => {
                            self.entities.summon_twins(spawn);
                            "The Twins have awoken!"
                        }
                        556 => {
                            self.entities.summon_destroyer(spawn, 80);
                            "The Destroyer has awoken!"
                        }
                        _ => {
                            self.entities.summon_skeletron_prime(spawn);
                            "Skeletron Prime has awoken!"
                        }
                    };
                    self.audio.play(SoundId::Roar);
                    self.announcements.push_boss(boss_msg);
                    input_state.place_cooldown = 30;
                }
            } else if active_item.id.0 == 4988 {
                self.player.inventory.consume_item(active_item.id, 1);
                let p = self.player.body.position;
                self.entities
                    .summon_queen_slime(WorldPos::new(p.x() + 80.0, p.y() - 200.0));
                self.audio.play(SoundId::Roar);
                self.announcements.push_boss("Queen Slime has awoken!");
                input_state.place_cooldown = 30;
            } else if active_item.id == ItemId::WORM_FOOD || active_item.id == ItemId::BLOODY_SPINE
            {
                if self.try_use_evil_boss_summon(active_item.id) {
                    input_state.place_cooldown = 30;
                }
            } else if active_item.id.0 == 3601 {
                if self.try_trigger_moon_lord_with_sigil(active_item.id) {
                    input_state.place_cooldown = 30;
                }
            } else if active_item.id == ItemId::MANA_CRYSTAL {
                // The same item ID is used by the recipe and inventory registry.
                if self.player.use_mana_crystal() {
                    self.player.inventory.consume_item(ItemId::MANA_CRYSTAL, 1);
                    self.audio.play(SoundId::ManaRestore);
                    self.combat_text.spawn_mana(self.player.center(), 20);
                    input_state.place_cooldown = 15;
                    tracing::info!(
                        "Used Mana Crystal! Max Mana is now {}",
                        self.player.max_mana
                    );
                }
            } else if active_item.id.0 == 110 || active_item.id.0 == 220 {
                // Mana Potions (110: Lesser 50, 220: Regular 100)
                let mana_restore = if active_item.id.0 == 110 { 50 } else { 100 };
                if self.player.mana < self.player.effective_max_mana() {
                    self.player.use_mana_potion(mana_restore);
                    self.player.inventory.consume_item(active_item.id, 1);
                    self.audio.play(SoundId::ManaRestore);
                    self.combat_text
                        .spawn_mana(self.player.center(), mana_restore);
                    input_state.place_cooldown = 15;
                    tracing::info!(
                        "Drank Mana Potion! Restored {} mana (Current: {}/{})",
                        mana_restore,
                        self.player.mana,
                        self.player.effective_max_mana()
                    );
                }
            } else if active_item.id.0 == 29 {
                // Life Crystal (Item 29): Permanently +20 Max HP up to 400
                if self.player.use_life_crystal() {
                    self.player.inventory.consume_item(ItemId::new(29), 1);
                    self.audio.play(SoundId::ManaRestore);
                    self.combat_text.spawn_heal(self.player.center(), 20);
                    input_state.place_cooldown = 15;
                    tracing::info!("Used Life Crystal! Max HP is now {}", self.player.max_hp);
                }
            } else if active_item.id.0 == 1291 {
                // Life Fruit (Item 1291): Permanently +5 Max HP from 400 up to 500
                if self.try_use_life_fruit() {
                    input_state.place_cooldown = 15;
                }
            } else if parity_systems::shimmer_upgrade_name(active_item.id).is_some() {
                // Shimmer / Torch God permanent character upgrades
                if self.try_use_shimmer_upgrade(active_item.id) {
                    input_state.place_cooldown = 15;
                }
            } else if matches!(active_item.id.0, 1315 | 2767 | 1844 | 1958 | 3828) {
                if self.try_use_event_summon_item(active_item.id) {
                    input_state.place_cooldown = 30;
                }
            } else if parity_systems::mount_id_for_item(active_item.id).is_some() {
                if self.try_use_mount_item(active_item.id) {
                    input_state.place_cooldown = 20;
                }
            } else if (active_item.id.0 == 267 && self.try_trigger_wall_of_flesh(active_item.id))
                || (active_item.id.0 == 3601
                    && self.try_trigger_moon_lord_with_sigil(active_item.id))
                || (active_item.id.0 == 4961 && self.try_trigger_empress_of_light(active_item.id))
            {
                input_state.place_cooldown = 30;
            } else if active_item.id.0 == 1991
                && in_reach
                && self.try_forage_hardmode_critter(target_pos).is_some()
            {
                self.audio.play(SoundId::Pickup);
                input_state.place_cooldown = 20;
            } else if terraria_items::prelude::is_fishing_crate(active_item.id)
                && self.try_open_fishing_crate(active_item.id, tick_number)
            {
                input_state.place_cooldown = 15;
            } else if terraria_entities::pets::pet_projectile(active_item.id).is_some() {
                // Vanity Pet summoning item (non-consumable)
                self.entities
                    .set_vanity_pet(Some(active_item.id), self.player.body.position);
                self.player.item_animation_ticks = 20;
                input_state.place_cooldown = 20;
                self.audio.play(SoundId::ManaRestore);
                tracing::info!("Summoned vanity pet from item {}", active_item.id.0);
            } else if in_reach || self.smart_cursor_target.is_some() {
                // 2. Check if clicking on an existing Chest (Tile 21 / 467) or Door (Tile 10 / 11)
                let clicked_tile = if in_reach {
                    self.world.get_tile(target_pos).filter(|t| t.is_active())
                } else {
                    None
                };
                let is_chest_tile = clicked_tile.is_some_and(|t| matches!(t.tile_id, 21 | 467));
                let clicked_chest_idx = if is_chest_tile {
                    self.chests.iter().position(|c| {
                        (c.x == target_tx || c.x + 1 == target_tx)
                            && (c.y == target_ty || c.y + 1 == target_ty)
                    })
                } else {
                    None
                };

                if let Some(c_idx) = clicked_chest_idx {
                    if self.open_chest_idx == Some(c_idx) {
                        self.sync_open_chest_to_state();
                        self.open_chest_idx = None;
                        tracing::info!("Closed chest {}", c_idx);
                    } else {
                        self.sync_open_chest_to_state();
                        self.open_chest_idx = Some(c_idx);
                        self.sync_open_chest_from_state();
                        tracing::info!("Opened chest {}", c_idx);
                    }
                    self.audio.play(SoundId::Coins);
                    input_state.place_cooldown = 15;
                } else if clicked_tile.is_some_and(|t| matches!(t.tile_id, 219 | 642))
                    && self
                        .try_use_extractinator(target_pos, active_item.id, tick_number)
                        .is_some()
                {
                    input_state.place_cooldown = 6;
                } else if clicked_tile.is_some_and(|t| t.tile_id == 79)
                    && right_pressed
                    && self.interact_with_bed(target_pos).is_some()
                {
                    input_state.place_cooldown = 15;
                } else if clicked_tile.is_some_and(|t| t.tile_id == 237)
                    && self.try_trigger_golem_at_altar(target_pos, active_item.id)
                {
                    input_state.place_cooldown = 30;
                } else if in_reach && self.try_use_wiring_tool(target_pos, active_item.id) {
                    input_state.place_cooldown = 10;
                } else if let Some(door_tile) =
                    clicked_tile.filter(|t| t.tile_id == 10 || t.tile_id == 11)
                {
                    let toggled = if door_tile.tile_id == 10 {
                        let preferred = if tile_center.x >= player_center.x {
                            1
                        } else {
                            -1
                        };
                        self.try_open_or_unlock_door(target_pos, preferred)
                    } else {
                        let mut blockers = Vec::with_capacity(
                            1 + self.entities.npcs.len() + self.remote_players.len(),
                        );
                        if self.player.hp > 0 {
                            blockers.push(self.player.body.aabb());
                        }
                        for npc in &self.entities.npcs {
                            if npc.active && npc.hp > 0 {
                                blockers.push(npc.body.aabb());
                            }
                        }
                        for remote in self.remote_players.values() {
                            if remote.hp > 0 {
                                blockers.push(remote.body.aabb());
                            }
                        }
                        terraria_world::doors::close(&self.world, target_pos, &blockers)
                    };
                    if toggled {
                        self.liquid_sim.wake_neighbors(target_pos);
                        self.light_propagator.compute_lighting(
                            &self.world,
                            &self.tile_registry,
                            &mut self.light_map,
                        );
                        self.audio.play_spatial(
                            SoundId::MechanicalToggle,
                            WorldPos::new(tile_center.x, tile_center.y),
                            self.player.body.position,
                        );
                        input_state.place_cooldown = 15;
                        tracing::info!(
                            "Toggled door at {:?} (was tile {})",
                            target_pos,
                            door_tile.tile_id
                        );
                    }
                } else if let Some(mech_tile) = clicked_tile
                    .filter(|t| terraria_world::wiring::WiringManager::accepts_click(*t))
                {
                    let actions = if !right_pressed {
                        Vec::new()
                    } else {
                        self.wire_network.interact(&self.world, target_pos)
                    };
                    if !actions.is_empty() {
                        self.apply_wiring_actions(&actions, combat_difficulty);
                        self.audio.play_spatial(
                            SoundId::MechanicalToggle,
                            WorldPos::new(tile_center.x, tile_center.y),
                            self.player.body.position,
                        );
                        self.light_propagator.compute_lighting(
                            &self.world,
                            &self.tile_registry,
                            &mut self.light_map,
                        );
                        tracing::info!(
                            "Triggered wiring mechanism tile {} at {:?} ({} actions)",
                            mech_tile.tile_id,
                            target_pos,
                            actions.len()
                        );
                    }
                } else if in_reach && active_item.id.0 == 48 {
                    // 3. Chest Placement (Item 48 -> Tile 21, 2x2 container)
                    let can_place = TileInteractionManager::can_place_tile(
                        &self.world,
                        target_pos,
                        TileId::new(21),
                        self.player.body.position,
                        self.player.body.size,
                    );
                    if can_place {
                        TileInteractionManager::place_tile(
                            &self.world,
                            target_pos,
                            TileId::new(21),
                        );
                        self.chests.push(terraria_world_format::Chest {
                            x: target_tx,
                            y: target_ty,
                            name: "Chest".to_string(),
                            items: [terraria_world_format::ChestItem::EMPTY; 40].to_vec(),
                        });
                        self.player.inventory.consume_item(active_item.id, 1);
                        self.player.item_animation_ticks = 12;
                        input_state.place_cooldown = 15;
                        self.audio.play(SoundId::Dig);
                        tracing::info!("Placed Chest at {:?}", target_pos);
                    }
                } else {
                    // 4. Standard Block, Block Swap & Multi-Tile Furniture Placement
                    let place_target = self.smart_cursor_target.unwrap_or(target_pos);
                    let place_tile_center = Vec2::new(
                        (place_target.x as f32 + 0.5) * TILE_SIZE,
                        (place_target.y as f32 + 0.5) * TILE_SIZE,
                    );
                    let place_in_reach = if self.smart_cursor_target.is_some() {
                        (place_tile_center - player_center).length() <= 96.0
                    } else {
                        in_reach
                    };
                    if place_in_reach {
                        let place_tile_id: Option<TileId> = match active_item.id.0 {
                            2 => Some(TileId::DIRT),       // Dirt Block -> Tile 0
                            3 => Some(TileId::STONE),      // Stone Block -> Tile 1
                            9 => Some(TileId::new(30)),    // Wood -> Wood Tile 30
                            8 => Some(TileId::TORCH),      // Torch -> Tile 4
                            25 => Some(TileId::new(10)),   // Wooden Door -> Tile 10 (1x3)
                            32 => Some(TileId::new(14)),   // Wooden Table -> Tile 14 (3x2)
                            33 => Some(TileId::new(17)),   // Furnace -> Tile 17 (3x2)
                            34 => Some(TileId::new(15)),   // Wooden Chair -> Tile 15 (1x2)
                            35 => Some(TileId::new(16)),   // Iron Anvil -> Tile 16 (2x1)
                            36 => Some(TileId::new(18)),   // Work Bench -> Tile 18 (2x1)
                            94 => Some(TileId::PLATFORMS), // Platform -> Tile 19
                            87 => Some(TileId::new(29)),   // Piggy Bank -> Tile 29
                            _ => self
                                .item_registry
                                .get(active_item.id)
                                .and_then(|def| def.creates_tile),
                        };

                        if let Some(tile_id) = place_tile_id {
                            let place_style = u16::try_from(active_item.id.0)
                                .ok()
                                .and_then(terraria_items::prelude::lookup_catalog_item)
                                .map_or(0, |cat| cat.place_style);
                            let (fw, fh) =
                                terraria_world::tile_object_catalog::tile_object_footprint(
                                    tile_id.0,
                                );
                            let use_multi_tile = tile_id.0 != 10
                                && (fw > 1
                                    || fh > 1
                                    || place_style > 0
                                    || terraria_world::tile_object_catalog::lookup_tile_object(
                                        tile_id.0,
                                    )
                                    .is_some_and(|o| o.width > 1 || o.height > 1));

                            if use_multi_tile
                                && terraria_world::interaction::place_multi_tile_object(
                                    &self.world,
                                    place_target,
                                    tile_id.0,
                                    place_style,
                                )
                            {
                                if matches!(tile_id.0, 21 | 467)
                                    && !self
                                        .chests
                                        .iter()
                                        .any(|c| c.x == place_target.x && c.y == place_target.y)
                                {
                                    self.chests.push(terraria_world_format::Chest {
                                        x: place_target.x,
                                        y: place_target.y,
                                        name: "Chest".to_string(),
                                        items: [terraria_world_format::ChestItem::EMPTY; 40]
                                            .to_vec(),
                                    });
                                }
                                self.liquid_sim.wake_neighbors(place_target);
                                self.player.inventory.consume_item(active_item.id, 1);
                                self.player.item_animation_ticks = 12;
                                input_state.place_cooldown = 10;
                                self.audio.play_sound_id_styled(0, 0);
                                tracing::info!(
                                    "Placed multi-tile ID {} (style {}) at {:?}",
                                    tile_id.0,
                                    place_style,
                                    place_target
                                );
                            } else {
                                let can_place = TileInteractionManager::can_place_tile(
                                    &self.world,
                                    place_target,
                                    tile_id,
                                    self.player.body.position,
                                    self.player.body.size,
                                );

                                if can_place {
                                    TileInteractionManager::place_tile(
                                        &self.world,
                                        place_target,
                                        tile_id,
                                    );
                                    self.liquid_sim.wake_neighbors(place_target);
                                    self.player.inventory.consume_item(active_item.id, 1);
                                    self.player.item_animation_ticks = 12;
                                    input_state.place_cooldown = 10;
                                    tracing::info!(
                                        "Placed tile ID {} at {:?}",
                                        tile_id.0,
                                        place_target
                                    );
                                } else if self.try_block_swap_at(
                                    place_target,
                                    active_item.id,
                                    tile_id,
                                    tick_number,
                                ) {
                                    self.player.item_animation_ticks = 12;
                                    input_state.place_cooldown = 10;
                                }
                            }
                        } else if let Some(wall_id) = self
                            .item_registry
                            .get(active_item.id)
                            .and_then(|def| def.creates_wall)
                            .filter(|w| w.0 > 0)
                        {
                            if terraria_world::wall_placement::place_wall(
                                &self.world,
                                place_target,
                                wall_id,
                            ) {
                                self.player.inventory.consume_item(active_item.id, 1);
                                self.player.item_animation_ticks = 12;
                                input_state.place_cooldown = 10;
                                self.audio.play_spatial(
                                    SoundId::Dig,
                                    WorldPos::new(place_tile_center.x, place_tile_center.y),
                                    self.player.body.position,
                                );
                                self.light_propagator.compute_lighting(
                                    &self.world,
                                    &self.tile_registry,
                                    &mut self.light_map,
                                );
                                tracing::info!(
                                    "Placed wall ID {} at {:?}",
                                    wall_id.0,
                                    place_target
                                );
                            }
                        }
                    }
                }
            }
        }

        // 2e. Chest Container Storage Commands
        if let Some(open_idx) = self.open_chest_idx {
            let keep_open = self.player.hp > 0
                && self.chests.get(open_idx).is_some_and(|chest| {
                    let chest_center = Vec2::new(
                        (chest.x as f32 + 1.0) * TILE_SIZE,
                        (chest.y as f32 + 1.0) * TILE_SIZE,
                    );
                    let in_chest_reach = (chest_center - player_center).length() <= 112.0;
                    let chest_exists = (0..=1).any(|dy| {
                        (0..=1).any(|dx| {
                            self.world
                                .get_tile(TilePos::new(chest.x + dx, chest.y + dy))
                                .is_some_and(|t| t.is_active() && matches!(t.tile_id, 21 | 467))
                        })
                    });
                    in_chest_reach && chest_exists
                });
            if !keep_open {
                self.sync_open_chest_to_state();
                self.open_chest_idx = None;
                tracing::info!("Closed open chest {} (out of reach or missing)", open_idx);
            }
        }
        if self.open_chest_idx.is_some() {
            if input_state.loot_all_requested {
                input_state.loot_all_requested = false;
                self.player
                    .inventory
                    .loot_all_from(&mut self.chest_items_cache, 9999);
                self.sync_open_chest_to_state();
                self.audio.play(SoundId::Coins);
                tracing::info!("Executed Loot All from open chest");
            }
            if input_state.deposit_all_requested {
                input_state.deposit_all_requested = false;
                self.player
                    .inventory
                    .deposit_all_into(&mut self.chest_items_cache, 9999);
                self.sync_open_chest_to_state();
                self.audio.play(SoundId::Coins);
                tracing::info!("Executed Deposit All into open chest");
            }
            if input_state.quick_stack_requested {
                input_state.quick_stack_requested = false;
                self.player
                    .inventory
                    .quick_stack_into(&mut self.chest_items_cache, 9999);
                self.sync_open_chest_to_state();
                self.audio.play(SoundId::Coins);
                tracing::info!("Executed Quick Stack into open chest");
            }
        } else {
            input_state.loot_all_requested = false;
            input_state.deposit_all_requested = false;
            input_state.quick_stack_requested = false;
        }

        // 2f. Boss Despawn Check on Dawn or Player Death
        let player_dead = self.player.hp <= 0;
        for npc in &mut self.entities.npcs {
            if npc.npc_type.0 == 4 && npc.active {
                if self.is_daytime {
                    // Eye of Cthulhu flees upward into space at dawn
                    npc.body.velocity.y = -8.0;
                    npc.body.velocity.x *= 0.95;
                    if npc.body.position.y() < self.player.body.position.y() - 800.0 {
                        npc.active = false;
                        tracing::info!("Eye of Cthulhu fled into dawn and despawned.");
                    }
                } else if player_dead {
                    npc.active = false;
                    tracing::info!("Player died, Eye of Cthulhu despawned.");
                }
            }
        }

        // 2d. Surface/Underground Monster Spawning
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        if self.journey_powers.spawn_rate > 0.001
            && !self.try_spawn_raining_slime(tick_number, surface_layer)
        {
            let spawn_passes = (self.journey_powers.spawn_rate.round() as u64).clamp(1, 4);
            for pass in 0..spawn_passes {
                self.entities.check_spawns_layer(
                    &self.world,
                    &self.tile_registry,
                    self.player.body.position,
                    self.is_daytime,
                    tick_number.wrapping_add(pass.wrapping_mul(17)),
                    surface_layer,
                );
            }
        }

        // 3. Entity updates (Summoner minions, NPCs, projectiles, dropped items magnetism and collection)
        self.step_summons(mode);
        // Skeletron & M15 Boss Defeat Progression Check (before entities.update removes hp <= 0 NPCs)
        let mut trigger_hardmode = false;
        let mut trigger_lunar_events = false;
        let mut defeated_pillars: Vec<NpcId> = Vec::new();
        let mut hardmode_soul_drops: Vec<(Item, WorldPos)> = Vec::new();
        let rock_layer_i32 = if self.world_header.rock_layer > 0.0 {
            self.world_header.rock_layer as i32
        } else {
            ((self.world.height_tiles as f64) * 0.45) as i32
        };
        let surface_layer_f64 = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer
        } else {
            f64::from(surface_layer)
        };
        let rock_layer_f64 = f64::from(rock_layer_i32);
        for npc in &self.entities.npcs {
            if npc.hp > 0 {
                continue;
            }
            if self.world_header.hard_mode
                && !npc.friendly
                && !npc.town_npc
                && !npc.loot_generated
                && !npc.despawned_without_loot
                && !matches!(
                    npc.npc_type.0,
                    4 | 13..=15
                        | 35
                        | 36
                        | 50
                        | 113..=119
                        | 125..=131
                        | 134..=136
                        | 139
                        | 222
                        | 245..=249
                        | 262..=267
                        | 370
                        | 372
                        | 396..=400
                        | 422
                        | 439
                        | 440
                        | 454
                        | 493
                        | 507
                        | 517
                        | 636
                        | 657
                        | 668
                )
            {
                let death_tile = WorldPos(npc.body.center()).to_tile_pos();
                if death_tile.y >= rock_layer_i32 {
                    let death_biome =
                        detect_biome(&self.world, death_tile, surface_layer_f64, rock_layer_f64);
                    let soul_id = match death_biome {
                        BiomeType::Hallow => Some(ItemId(520)), // Soul of Light
                        BiomeType::Corruption | BiomeType::Crimson => Some(ItemId(521)), // Soul of Night
                        _ => None,
                    };
                    if let Some(id) = soul_id {
                        let roll = terraria_items::loot::mix_seed(
                            tick_number
                                ^ (npc.id.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                                ^ (npc.npc_type.0 as u64),
                        );
                        let dropped = if self.world_header.game_mode > 0 {
                            (roll % 25) < 9 // 36% in Expert/Master
                        } else {
                            roll.is_multiple_of(5) // 20% in Classic
                        };
                        if dropped {
                            hardmode_soul_drops.push((Item::new(id, 1), npc.body.position));
                        }
                    }
                }
            }
            match npc.npc_type.0 {
                35 if !self.world_header.downed_boss_3 => {
                    self.world_header.downed_boss_3 = true;
                    tracing::info!(
                        "Skeletron defeated! downed_boss_3 = true. Dungeon is now open!"
                    );
                }
                113 => {
                    if !self.world_header.hard_mode {
                        trigger_hardmode = true;
                    }
                }
                134 => {
                    self.world_header.downed_mech_boss_1 = true;
                    self.world_header.downed_mech_boss_any = true;
                }
                125 | 126 => {
                    let other_alive = self.entities.npcs.iter().any(|o| {
                        (o.npc_type.0 == 125 || o.npc_type.0 == 126) && o.id != npc.id && o.hp > 0
                    });
                    if !other_alive {
                        self.world_header.downed_mech_boss_2 = true;
                        self.world_header.downed_mech_boss_any = true;
                    }
                }
                127 => {
                    self.world_header.downed_mech_boss_3 = true;
                    self.world_header.downed_mech_boss_any = true;
                }
                262 | 263 => {
                    self.world_header.downed_plant_boss = true;
                }
                245 => {
                    self.world_header.downed_golem_boss = true;
                }
                370 => {
                    self.world_header.downed_fishron = true;
                }
                439 => {
                    trigger_lunar_events = true;
                }
                422 | 493 | 507 | 517 => {
                    defeated_pillars.push(npc.npc_type);
                }
                398 => {
                    self.world_header.downed_moonlord = true;
                }
                657 => {
                    self.world_header.downed_queen_slime = true;
                }
                636 => {
                    self.world_header.downed_empress_of_light = true;
                }
                _ => {}
            }
        }
        if trigger_hardmode {
            let converted = self.apply_hardmode_transition();
            tracing::info!(
                converted,
                "Wall of Flesh defeated! Hardmode V-strip terrain transition applied."
            );
        }
        for (soul_item, pos) in hardmode_soul_drops {
            self.entities
                .spawn_dropped_item(soul_item, pos, Vec2::new(0.0, -2.5));
        }
        if tick_number.is_multiple_of(3600)
            && self.world_header.hard_mode
            && self.world_header.downed_mech_boss_1
            && self.world_header.downed_mech_boss_2
            && self.world_header.downed_mech_boss_3
        {
            let _ = self.try_grow_plantera_bulb(tick_number);
        }

        self.detonate_explosives(combat_difficulty);
        self.process_larva_requests();
        self.record_event_deaths();
        self.record_parity_npc_deaths();
        let guest_positions: Vec<_> = self
            .remote_players
            .values()
            .filter(|player| player.hp > 0)
            .map(|player| player.body.position)
            .collect();
        let pre_cultist_manipulator_count = if trigger_lunar_events {
            self.player
                .inventory
                .count_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR)
        } else {
            0
        };
        let pre_cultist_skip_manipulator = trigger_lunar_events
            && (self.world_header.downed_cultist || self.has_ancient_manipulator_anywhere());
        if trigger_lunar_events {
            self.world_header.downed_cultist = true;
        }
        let pre_update_item_len = self.entities.items.len();
        let (pre_pickup_copper, pre_pickup_counts) =
            if self.player.hp > 0 && !self.entities.items.is_empty() {
                let mut tracked: Vec<(ItemId, i32)> = Vec::new();
                for dropped in &self.entities.items {
                    if !dropped.active || dropped.item.is_empty() {
                        continue;
                    }
                    let id = dropped.item.id;
                    if matches!(id.0, 58 | 184 | 71..=74) {
                        continue;
                    }
                    if !tracked.iter().any(|&(existing, _)| existing == id) {
                        tracked.push((id, self.player.inventory.count_item(id)));
                    }
                }
                (self.player.inventory.total_copper_wealth(), tracked)
            } else {
                (0, Vec::new())
            };

        self.entities.update_with_targets(
            &self.world,
            &self.tile_registry,
            self.player.body.position,
            &guest_positions,
            (self.player.hp > 0).then_some(&mut self.player.inventory),
            9999,
            tick_number,
        );
        if trigger_lunar_events {
            if pre_cultist_skip_manipulator {
                // Retry Cultist kills must not duplicate Ancient Manipulator once granted, owned, stored, or placed.
                let post_count = self
                    .player
                    .inventory
                    .count_item(boss_triggers::ITEM_ANCIENT_MANIPULATOR);
                if post_count > pre_cultist_manipulator_count {
                    let _ = self.player.inventory.consume_item(
                        boss_triggers::ITEM_ANCIENT_MANIPULATOR,
                        post_count - pre_cultist_manipulator_count,
                    );
                }
                for dropped in self.entities.items.iter_mut().skip(pre_update_item_len) {
                    if dropped.item.id == boss_triggers::ITEM_ANCIENT_MANIPULATOR {
                        dropped.active = false;
                        dropped.item.stack = 0;
                    }
                }
                self.entities.items.retain(|d| d.active && d.item.stack > 0);
            }
            let spawned =
                self.start_lunar_events_after_cultist_inner(!pre_cultist_skip_manipulator);
            tracing::info!(
                spawned,
                "Lunatic Cultist defeated! Lunar Pillars event started."
            );
        }
        if self.player.hp > 0 {
            for (item_id, pre_count) in pre_pickup_counts {
                let post_count = self.player.inventory.count_item(item_id);
                if post_count > pre_count {
                    self.spawn_item_pickup_text(item_id, (post_count - pre_count) as u32);
                }
            }
            if pre_update_item_len > 0 {
                let post_copper = self.player.inventory.total_copper_wealth();
                if post_copper > pre_pickup_copper {
                    let mut rem = post_copper - pre_pickup_copper;
                    for (coin_id, unit) in [
                        (ItemId(74), 1_000_000i64),
                        (ItemId(73), 10_000i64),
                        (ItemId(72), 100i64),
                        (ItemId(71), 1i64),
                    ] {
                        let count = rem / unit;
                        if count > 0 {
                            self.spawn_item_pickup_text(
                                coin_id,
                                count.min(i64::from(u32::MAX)) as u32,
                            );
                            rem %= unit;
                        }
                    }
                }
            }
        }
        for pillar_type in defeated_pillars {
            self.record_lunar_pillar_defeat(pillar_type);
        }
        if self.moon_lord_countdown_ticks > 0 {
            let moon_lord_alive = self
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type.0 == 398);
            if moon_lord_alive {
                self.moon_lord_countdown_ticks = 0;
            } else if self.moon_lord_countdown_ticks > 1 {
                self.moon_lord_countdown_ticks -= 1;
            } else if self.player.hp > 0 {
                self.moon_lord_countdown_ticks = 0;
                let max_x = ((self.world.width_tiles as f32) * TILE_SIZE - 32.0).max(32.0);
                let p = self.player.body.position;
                let spawn_pos = WorldPos::new(p.x().clamp(32.0, max_x), (p.y() - 220.0).max(32.0));
                self.entities.summon_moon_lord(spawn_pos);
                self.audio.play(SoundId::Roar);
                self.announcements.push_boss("Moon Lord has awoken!");
                self.entities.status("Moon Lord has awoken!");
                tracing::info!(
                    ?spawn_pos,
                    "Moon Lord awoken after Celestial Pillars countdown!"
                );
            }
            // If `moon_lord_countdown_ticks == 1` while `self.player.hp <= 0` (knocked out),
            // defer awakening at 1 tick so Moon Lord spawns immediately upon respawn (and
            // survives a save/reload while knocked out) rather than vanishing into a softlock.
        }
        for effect in &self.entities.pickup_effects {
            use terraria_entities::manager::PickupEffect;
            match *effect {
                PickupEffect::Health(amount) => {
                    let healed = self.player.restore_health(amount);
                    if healed > 0 {
                        self.audio.play(SoundId::Pickup);
                        self.combat_text.spawn_heal(self.player.center(), healed);
                    }
                }
                PickupEffect::Mana(amount) => {
                    let restored = self.player.restore_mana(amount);
                    if restored > 0 {
                        self.audio.play(SoundId::ManaRestore);
                        self.combat_text.spawn_mana(self.player.center(), restored);
                    }
                }
            }
        }

        if !self.journey_powers.god_mode && self.player.hp > 0 && self.player.immune_time_ticks == 0
        {
            if let Some(hit) = multiplayer_combat::take_hostile_projectile_hit(
                &mut self.entities.projectiles,
                self.player.body.aabb(),
            ) {
                let result = multiplayer_combat::apply_projectile_hit(
                    &mut self.player,
                    hit,
                    mode,
                    tick_number,
                );
                if result.damage > 0 {
                    self.record_player_hurt_feedback(result.damage, 0.0);
                    self.audio.play(SoundId::PlayerHit);
                }
            }
        }

        // 4. Liquid cellular automata step & Wiring timers / pressure plates
        self.liquid_sim.step(&self.world);

        let timer_actions = self.wire_network.update(&self.world, 1);
        if !timer_actions.is_empty() {
            self.apply_wiring_actions(&timer_actions, combat_difficulty);
            self.light_propagator.compute_lighting(
                &self.world,
                &self.tile_registry,
                &mut self.light_map,
            );
        }

        if self.net_server.is_none() {
            let plate_actions = self.pressure_plates.pulse(
                &self.world,
                &self.tile_registry,
                &mut self.wire_network,
                &self.player,
                std::iter::empty(),
            );
            if !plate_actions.is_empty() {
                self.apply_wiring_actions(&plate_actions, combat_difficulty);
                self.light_propagator.compute_lighting(
                    &self.world,
                    &self.tile_registry,
                    &mut self.light_map,
                );
            }
        }

        // 4b. Player Liquid Contact Mechanics (Water drag, Honey drag, Lava burning)
        let liquid_state = terraria_liquids::prelude::LiquidSimulator::sample_entity_liquid(
            self.player.body.position,
            self.player.body.size,
            &self.world,
        );
        if liquid_state.in_water {
            self.player.body.gravity = 0.15; // Water buoyancy
            self.player.body.velocity.x *= 0.88; // Viscous drag
            self.player.body.velocity.y = self.player.body.velocity.y.clamp(-4.0, 4.0);
        } else if liquid_state.in_honey {
            self.player.body.gravity = 0.08; // Honey extreme buoyancy
            self.player.body.velocity.x *= 0.45; // Heavy drag
            self.player.body.velocity.y = self.player.body.velocity.y.clamp(-2.0, 2.0);
        } else if !self.player.is_grappled {
            self.player.body.gravity = 0.40; // Normal gravity
        }

        self.step_breath_and_lava_hazards();
        self.begin_local_knockout(input_state);
        self.update_network();

        // 2g. Town NPC Spawning & Biome Detection
        self.check_town_npc_spawns(tick_number);

        if tick_number.is_multiple_of(30) {
            let p_tile = self.player.body.position.to_tile_pos();
            self.current_biome = detect_biome(
                &self.world,
                p_tile,
                self.world_header.surface_layer,
                self.world_header.rock_layer,
            );
        }

        // 2h. Housing Query toggle and validation
        if std::mem::take(&mut input_state.housing_query_toggle_requested)
            && !inventory_open
            && self.player.hp > 0
        {
            self.housing_query_mode = !self.housing_query_mode;
            if self.housing_query_mode {
                self.show_reforge = false;
            }
            if !self.housing_query_mode {
                self.housing_feedback = None;
                self.housing_query_tile = None;
                self.housing_query_suitable = false;
            }
        }

        if !inventory_open && self.housing_query_mode && input_state.mouse_left {
            let res = validate_housing(&self.world, target_pos);
            let msg = res.feedback_message().to_string();
            let suitable = res.is_suitable();
            self.housing_feedback = Some(msg);
            self.housing_query_tile = Some(target_pos);
            self.housing_query_suitable = suitable;
            if suitable {
                self.audio.play(SoundId::Coins);
                if let HousingSuitability::Suitable(info) = res {
                    if !self
                        .housing
                        .rooms
                        .iter()
                        .any(|r| r.home_tile == info.home_tile)
                    {
                        self.housing.rooms.push(info);
                    }
                }
            }
        }

        // 2i. Town NPC Right-Click Interaction
        if let Some(id) = town_target.filter(|_| self.player.hp > 0) {
            let is_angler = self
                .entities
                .npcs
                .iter()
                .any(|n| n.id == id && n.active && n.npc_type.0 == 369);
            if is_angler {
                let _ = self.try_turn_in_angler_quest();
            }
            let rescued =
                self.rescue_goblin(id) || self.rescue_mechanic(id) || self.awaken_angler(id);
            if rescued || self.active_dialogue_npc != Some(id) {
                if let Some(npc_type) = self
                    .entities
                    .npcs
                    .iter()
                    .find(|n| n.id == id && n.active)
                    .map(|n| n.npc_type)
                {
                    self.bestiary.record_chat(npc_type);
                }
                self.sync_open_chest_to_state();
                self.active_dialogue_npc = Some(id);
                self.active_npc_dialogue_override = None;
                self.show_shop = false;
                self.show_reforge = false;
                self.open_chest_idx = None;
            }
        }

        // 2j. Dialogue Action Handling
        if let Some(action) = input_state.dialogue_action_requested.take() {
            match action {
                DialogueAction::ToggleShop => {
                    if self
                        .town_dialogue_view()
                        .is_some_and(|(_, _, has_shop, _, _)| has_shop)
                    {
                        self.show_shop = !self.show_shop;
                        self.show_reforge = false;
                    }
                }
                DialogueAction::Heal => {
                    if let Some(id) = self.active_dialogue_npc {
                        if let Some(_npc) = self
                            .entities
                            .npcs
                            .iter()
                            .find(|n| n.id == id && n.npc_type.0 == 18)
                        {
                            let pricing = terraria_items::prelude::NursePricingParams {
                                downed_eye_of_cthulhu: self.world_header.downed_boss_1,
                                downed_skeletron: self.world_header.downed_boss_3,
                                expert_or_master: self.world_header.game_mode > 0,
                                happiness_multiplier: self.npc_price_multiplier(id),
                                ..Default::default()
                            };
                            let hp_before = self.player.hp;
                            match terraria_items::prelude::nurse_heal_player(
                                &mut self.player.inventory,
                                &mut self.player.hp,
                                self.player.max_hp,
                                &pricing,
                            ) {
                                Ok(cost) => {
                                    let healed = self.player.hp - hp_before;
                                    if healed > 0 {
                                        self.combat_text.spawn_heal(self.player.center(), healed);
                                    }
                                    self.audio.play(SoundId::Coins);
                                    tracing::info!("Nurse healed player for {} copper", cost);
                                }
                                Err(err) => {
                                    tracing::warn!("Nurse healing failed: {}", err);
                                }
                            }
                        }
                    }
                }
                DialogueAction::NextTip => {
                    self.active_npc_dialogue_override = None;
                    self.current_guide_tip_idx =
                        (self.current_guide_tip_idx + 1) % guide_dialogue_pool().len();
                }
                DialogueAction::Happiness => {
                    let _ = self.query_active_npc_happiness();
                }
                DialogueAction::Curse => {
                    if let Some(id) = self.active_dialogue_npc {
                        if let Some(npc) = self
                            .entities
                            .npcs
                            .iter_mut()
                            .find(|n| n.id == id && n.npc_type.0 == 37)
                        {
                            if !self.is_daytime {
                                let old_man_pos = npc.body.position;
                                npc.active = false;
                                self.active_dialogue_npc = None;
                                self.active_npc_dialogue_override = None;
                                self.entities.spawn_skeletron(old_man_pos);
                                self.audio.play(SoundId::Roar);
                                tracing::info!(
                                    "Old Man's curse unleashed! Skeletron awoken at {:?}",
                                    old_man_pos
                                );
                            }
                        }
                    }
                }
                DialogueAction::Close => {
                    self.active_dialogue_npc = None;
                    self.active_npc_dialogue_override = None;
                    self.show_shop = false;
                    self.show_reforge = false;
                }
            }
        }

        // 2k. Shop Buying Action
        if let Some(slot_idx) = input_state.shop_buy_slot_requested.take() {
            if let Some(shop) = self.town_shop_view() {
                if let Some(entry) = shop.get(slot_idx) {
                    match terraria_items::prelude::buy_shop_item(
                        &mut self.player.inventory,
                        entry.item,
                        entry.price_copper,
                    ) {
                        Ok(()) => {
                            self.audio.play(SoundId::Coins);
                            tracing::info!(
                                "Bought item {:?} for {} copper",
                                entry.item.id,
                                entry.price_copper
                            );
                        }
                        Err(error) => self.entities.status(error),
                    }
                }
            }
        }

        // Dungeon Guardian Progression Gate: Trespassers inside Dungeon behind unsafe walls below surface before Skeletron are instakilled
        if !self.world_header.downed_boss_3 {
            let p_tile = self.player.body.position.to_tile_pos();
            let surface_y = if self.world_header.surface_layer > 0.0 {
                self.world_header.surface_layer as i32
            } else {
                337
            };
            let in_dungeon_zone = p_tile.y >= surface_y
                && self.current_biome == BiomeType::Dungeon
                && self
                    .world
                    .get_tile(p_tile)
                    .is_some_and(|t| matches!(t.wall_id, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99));
            if in_dungeon_zone {
                let guardian_alive = self
                    .entities
                    .npcs
                    .iter()
                    .any(|n| n.npc_type.0 == 68 && n.active);
                if !guardian_alive {
                    let guard_pos = WorldPos::new(
                        self.player.body.position.x(),
                        self.player.body.position.y() - 250.0,
                    );
                    self.entities.spawn_dungeon_guardian(guard_pos);
                    self.audio.play(SoundId::Roar);
                    tracing::warn!(
                        "Dungeon Guardian awakened to punish trespasser at {:?}",
                        p_tile
                    );
                }
            }
        } else if self.can_trigger_dungeon_cultist() {
            let p_tile = self.player.body.position.to_tile_pos();
            if (p_tile.x - self.world_header.dungeon_x).abs() <= 24
                && (p_tile.y - self.world_header.dungeon_y).abs() <= 24
            {
                self.try_trigger_lunatic_cultist();
            }
        }

        self.step_world_parity_simulation(tick_number);
        self.tick_parity_systems(tick_number);
        self.tick_parity_visuals();
        self.update_exploration(tick_number);
    }

    fn update_exploration(&mut self, tick_number: u64) {
        let player_tile = self.player.body.position.to_tile_pos();
        self.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);

        if tick_number.is_multiple_of(3) {
            self.inject_projectile_dynamic_lights();
            self.light_propagator.compute_lighting(
                &self.world,
                &self.tile_registry,
                &mut self.light_map,
            );
            for y in player_tile.y - 24..=player_tile.y + 24 {
                for x in player_tile.x - 40..=player_tile.x + 40 {
                    let light = self.light_map.get(TilePos::new(x, y));
                    if light.r.max(light.g).max(light.b) > 0.1 {
                        self.minimap.reveal(x, y);
                    }
                }
            }
        }
    }

    pub fn journey_difficulty_view(
        &self,
    ) -> Option<terraria_core::journey_ui::JourneyDifficultyView> {
        if self.world_header.game_mode != 3 {
            return None;
        }
        let base_factor = if self.world_header.version >= 220 {
            self.world_header.journey_difficulty_factor().ok()
        } else {
            None
        };
        let effective_factor = terraria_core::difficulty::world_difficulty_factor(
            self.world_header.game_mode as u8,
            base_factor.unwrap_or(0.5),
            self.world_header.get_good_world,
        );
        Some(terraria_core::journey_ui::JourneyDifficultyView {
            base_factor,
            effective_factor,
            open: self.journey_menu.open,
        })
    }

    pub fn handle_journey_difficulty_input(&mut self, input: &InputState) -> bool {
        use terraria_core::difficulty::{journey_factor_from_slider, journey_slider_from_factor};
        use terraria_core::journey_ui::{contains, preset_rect, PANEL, PRESETS, TOGGLE, TRACK};

        let Some(view) = self.journey_difficulty_view() else {
            self.journey_menu = JourneyMenuState::default();
            return false;
        };
        let p = input.cursor_screen_pos;
        if self.player.inventory_open {
            self.journey_menu.open = false;
            self.journey_menu.dragging = false;
        }
        let pressed = input.mouse_left && !self.journey_menu.left_was_down;
        self.journey_menu.left_was_down = input.mouse_left;
        let toggle = contains(TOGGLE, p.x, p.y);
        let was_dragging = self.journey_menu.dragging;
        let was_captured = self.journey_menu.captured_left;
        if pressed && toggle {
            self.journey_menu.open = !self.journey_menu.open;
            self.journey_menu.dragging = false;
            if self.journey_menu.open {
                self.player.inventory_open = false;
            }
        }
        let panel = self.journey_menu.open && contains(PANEL, p.x, p.y);
        if pressed && (toggle || panel) {
            self.journey_menu.captured_left = true;
        }
        let mut selected = None;
        if self.journey_menu.open && view.base_factor.is_some() {
            if pressed
                && contains(
                    [TRACK[0] - 5.0, TRACK[1], TRACK[2] + 10.0, TRACK[3]],
                    p.x,
                    p.y,
                )
            {
                self.journey_menu.dragging = true;
            }
            if self.journey_menu.dragging && input.mouse_left {
                let mut slider = ((p.x - TRACK[0]) / TRACK[2]).clamp(0.0, 1.0);
                for factor in PRESETS {
                    if let Some(knot) = journey_slider_from_factor(factor) {
                        if (slider - knot).abs() * TRACK[2] <= 4.0 {
                            slider = knot;
                            break;
                        }
                    }
                }
                selected = journey_factor_from_slider(slider);
            } else if pressed {
                for (index, factor) in PRESETS.into_iter().enumerate() {
                    if contains(preset_rect(index), p.x, p.y) {
                        selected = Some(factor);
                    }
                }
            }
        }
        if !input.mouse_left {
            self.journey_menu.dragging = false;
            self.journey_menu.captured_left = false;
        }
        if let Some(factor) = selected {
            if let Err(err) = self.world_header.set_journey_difficulty_factor(factor) {
                tracing::warn!(%err, "Failed to update Journey difficulty factor");
            }
        }
        toggle || panel || was_dragging || self.journey_menu.dragging || was_captured
    }

    fn apply_blast_damage(
        &mut self,
        center: Vec2,
        radius_px: f32,
        damage: i32,
        combat_difficulty: GameDifficulty,
    ) {
        if damage <= 0 {
            return;
        }
        for npc in &mut self.entities.npcs {
            if !npc.active || npc.friendly || npc.invulnerable_ticks > 0 {
                continue;
            }
            let npc_center = npc.body.center();
            if npc_center.distance(center) <= radius_px {
                let dmg =
                    CombatSolver::calculate_damage(damage, npc.defense, combat_difficulty, false);
                let kb_dir = if npc_center.x >= center.x {
                    terraria_core::prelude::Direction::Right
                } else {
                    terraria_core::prelude::Direction::Left
                };
                let kb = calculate_knockback(8.0, npc.knockback_resist, kb_dir);
                let killed = npc.take_damage(dmg, kb);
                self.combat_text.spawn_damage(npc_center, dmg, false);
                self.particles.emit_hit_gore(
                    npc_center,
                    (npc_center - center).normalize_or_zero(),
                    parity_systems::npc_gore_color(npc.npc_type),
                    if killed { 12 } else { 5 },
                );
                self.audio
                    .play_sound_id_styled(3, u16::from(npc.hit_sound_style()));
                if killed {
                    self.audio
                        .play_sound_id_styled(4, u16::from(npc.death_sound_style()));
                }
            }
        }
    }

    fn detonate_explosives(&mut self, combat_difficulty: GameDifficulty) {
        let mut detonations = Vec::new();
        for proj in &mut self.entities.projectiles {
            if proj.active && proj.blast_radius_tiles > 0 && proj.lifetime_ticks == 0 {
                proj.active = false;
                detonations.push((
                    proj.body.center(),
                    proj.blast_radius_tiles,
                    proj.destroys_tiles,
                    proj.damage,
                ));
            }
        }
        if detonations.is_empty() {
            return;
        }
        let hard_mode = self.world_header.hard_mode;
        for (center, radius_tiles, destroys_tiles, damage) in detonations {
            let center_tile = WorldPos(center).to_tile_pos();
            let rad = i32::from(radius_tiles);
            if destroys_tiles {
                for dy in -rad..=rad {
                    for dx in -rad..=rad {
                        if dx * dx + dy * dy <= rad * rad {
                            let blast_pos = TilePos::new(center_tile.x + dx, center_tile.y + dy);
                            if terraria_world::explosives::can_explode_tile(
                                &self.world,
                                blast_pos,
                                hard_mode,
                            ) {
                                if let Some(mut tile) = self.world.get_tile(blast_pos) {
                                    let old_tile_id = tile.tile_id;
                                    tile.set_active(false);
                                    tile.tile_id = 0;
                                    self.world.set_tile(blast_pos, tile);
                                    self.liquid_sim.wake_neighbors(blast_pos);
                                    if let Some((drop_id, drop_count)) =
                                        terraria_world::interaction::get_tile_drop(old_tile_id)
                                    {
                                        let drop_pos = WorldPos::new(
                                            blast_pos.x as f32 * TILE_SIZE + 2.0,
                                            blast_pos.y as f32 * TILE_SIZE + 2.0,
                                        );
                                        let vx = ((dx - dy) as f32).clamp(-2.0, 2.0) * 0.4;
                                        self.entities.spawn_dropped_item(
                                            Item::new(drop_id, drop_count),
                                            drop_pos,
                                            Vec2::new(vx, -2.0),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            self.particles
                .emit_boss_explosion(center, [255, 165, 50, 255], 16);
            self.apply_blast_damage(
                center,
                (f32::from(radius_tiles) + 0.5) * TILE_SIZE,
                damage,
                combat_difficulty,
            );
            self.audio.play_spatial(
                SoundId::Explosion,
                WorldPos(center),
                self.player.body.position,
            );
        }
        self.light_propagator.compute_lighting(
            &self.world,
            &self.tile_registry,
            &mut self.light_map,
        );
    }

    fn apply_wiring_actions(
        &mut self,
        actions: &[terraria_world::wiring::MechanismAction],
        combat_difficulty: GameDifficulty,
    ) {
        use terraria_world::wiring::MechanismAction;

        let mut teleported = false;
        for action in actions {
            match action {
                MechanismAction::ActuatorToggled { pos, .. } => {
                    self.liquid_sim.wake_neighbors(*pos);
                }
                MechanismAction::DoorToggled { origin, .. } => {
                    self.liquid_sim.wake_neighbors(*origin);
                    self.audio.play_spatial(
                        SoundId::MechanicalToggle,
                        WorldPos::new(origin.x as f32 * TILE_SIZE, origin.y as f32 * TILE_SIZE),
                        self.player.body.position,
                    );
                }
                MechanismAction::TorchToggled { .. }
                | MechanismAction::TimerToggled { .. }
                | MechanismAction::SwitchToggled { .. } => {}
                MechanismAction::PressurePlateActivated { pos } => {
                    self.audio.play_spatial(
                        SoundId::MechanicalToggle,
                        WorldPos::new(pos.x as f32 * TILE_SIZE, pos.y as f32 * TILE_SIZE),
                        self.player.body.position,
                    );
                }
                MechanismAction::FireTrap {
                    pos,
                    direction,
                    projectile_id,
                    damage,
                    ..
                } => {
                    let id = self.entities.next_entity_id();
                    let spawn_pos = WorldPos::new(
                        (pos.x as f32 + 0.5 + f32::from(direction.0) * 0.75) * TILE_SIZE,
                        (pos.y as f32 + 0.5 + f32::from(direction.1) * 0.75) * TILE_SIZE,
                    );
                    let velocity = Vec2::new(f32::from(direction.0), f32::from(direction.1)) * 8.0;
                    let mut proj = terraria_entities::projectile::Projectile::new(
                        id,
                        terraria_core::prelude::ProjectileId(*projectile_id),
                        spawn_pos,
                        velocity,
                        *damage,
                    );
                    proj.owner_id = EntityId(u32::MAX);
                    proj.body.gravity = 0.0;
                    self.entities.projectiles.push(proj);
                    self.audio.play_spatial(
                        SoundId::ItemSwing,
                        spawn_pos,
                        self.player.body.position,
                    );
                }
                MechanismAction::ExplosivesDetonated {
                    pos,
                    radius,
                    damage,
                } => {
                    let center = Vec2::new(
                        (pos.x as f32 + 0.5) * TILE_SIZE,
                        (pos.y as f32 + 0.5) * TILE_SIZE,
                    );
                    let rad = *radius as i32;
                    for dy in -rad..=rad {
                        for dx in -rad..=rad {
                            if dx * dx + dy * dy <= rad * rad {
                                self.liquid_sim
                                    .wake_neighbors(TilePos::new(pos.x + dx, pos.y + dy));
                            }
                        }
                    }
                    self.apply_blast_damage(
                        center,
                        (*radius + 0.5) * TILE_SIZE,
                        *damage,
                        combat_difficulty,
                    );
                    self.audio.play_spatial(
                        SoundId::Explosion,
                        WorldPos(center),
                        self.player.body.position,
                    );
                }
                MechanismAction::BoulderReleased { origin } => {
                    self.liquid_sim.wake_neighbors(*origin);
                    let spawn = WorldPos::new(
                        (origin.x as f32 + 1.0) * TILE_SIZE,
                        (origin.y as f32 + 1.0) * TILE_SIZE,
                    );
                    let roll_dir = if self.player.center().x < spawn.x() {
                        -2.5
                    } else {
                        2.5
                    };
                    let mut boulder = terraria_entities::projectile::Projectile::new(
                        self.entities.next_entity_id(),
                        terraria_core::prelude::ProjectileId(99),
                        spawn,
                        Vec2::new(roll_dir, 1.0),
                        70,
                    );
                    boulder.owner_id = EntityId(u32::MAX);
                    boulder.body.gravity = 0.4;
                    boulder.body.size = Vec2::splat(30.0);
                    boulder.bounces_left = 4;
                    boulder.lifetime_ticks = 300;
                    self.entities.projectiles.push(boulder);
                    self.audio
                        .play_spatial(SoundId::Dig, spawn, self.player.body.position);
                }
                MechanismAction::Teleport { from, to } => {
                    if !teleported {
                        self.handle_host_teleporter_pulse(*from, *to);
                        teleported = true;
                    }
                }
                MechanismAction::PumpTransfer {
                    inlet,
                    outlet,
                    transferred,
                } => {
                    if *transferred > 0 {
                        self.handle_pump_transfer_action(*inlet, *outlet);
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogueAction {
    ToggleShop,
    Heal,
    NextTip,
    Happiness,
    Curse,
    Close,
}

/// Key & mouse input state tracker.
#[derive(Default, Debug)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub down: bool,
    pub zoom_in: bool,
    pub zoom_out: bool,
    pub mouse_left: bool,
    fishing_button_down: bool,
    pub mouse_right: bool,
    right_button_down: bool,
    pub cursor_screen_pos: Vec2,
    pub show_crafting: bool,
    pub crafting_offset: usize,
    pub craft_requested: bool,
    pub craft_left_down: bool,
    pub inventory_left_down: bool,
    pub reforge_left_down: bool,
    pub craft_pointer_captured: bool,
    pub mine_cooldown: u32,
    pub place_cooldown: u32,
    pub craft_cooldown: u32,
    pub loot_all_requested: bool,
    pub deposit_all_requested: bool,
    pub quick_stack_requested: bool,
    pub quick_grapple_requested: bool,
    pub quick_heal_requested: bool,
    pub quick_mana_requested: bool,
    pub quick_buff_requested: bool,
    pub dialogue_action_requested: Option<DialogueAction>,
    pub housing_query_toggle_requested: bool,
    pub shop_buy_slot_requested: Option<usize>,
}

fn apply_menu_action(
    state: &mut EngineState,
    menu: &mut terraria_core::menu_ui::MenuState,
    show_menu: &mut bool,
    action: terraria_core::menu_ui::MenuAction,
) -> bool {
    match action {
        terraria_core::menu_ui::MenuAction::ApplySettings => {
            state.quit_after_save = false;
            state.audio.sfx_volume = menu.settings.sound_volume;
            state.audio.music_volume = menu.settings.music_volume;
            if let Err(error) = state.profiles.save_settings(&menu.settings) {
                menu.status_message = format!("Settings could not save: {error}");
            }
            state.audio.play(SoundId::MenuTick);
        }
        terraria_core::menu_ui::MenuAction::PlaySoundTick => {
            state.quit_after_save = false;
            state.audio.play(SoundId::MenuTick);
        }
        terraria_core::menu_ui::MenuAction::EnterSinglePlayer {
            player_idx,
            world_idx,
        } => {
            let result = (|| -> Result<(), String> {
                let player_path = menu
                    .players
                    .get(player_idx)
                    .and_then(|p| p.path.as_ref())
                    .ok_or("Select a saved player first")?
                    .clone();
                let entry = menu
                    .worlds
                    .get(world_idx)
                    .ok_or("Select a saved world or create a new one")?;
                let world_path = entry.path.clone().ok_or("Selected world has no file")?;
                state.profiles.recover_all_pending_checkpoints();
                let data = terraria_player::save::PlayerSaveData::load_from_file(&player_path)?;
                let saved = if entry.is_protected {
                    let loaded = WorldStorage::load_full_from_file(&world_path)
                        .map_err(|e| e.to_string())?;
                    state.release_world_session_lock();
                    state.original_world_path = Some(world_path.clone());
                    state.use_owned_destination(frontend::new_world_instance_id());
                    loaded
                } else {
                    let loaded =
                        state.load_owned_world_locked(std::path::Path::new(&world_path))?;
                    state.original_world_path = None;
                    state.save_world_path = world_path.clone();
                    loaded
                };
                let (player, _) = data.clone().into_state_and_inventory();
                state.player = player;
                state.install_loaded_world(saved, world_path);
                state.active_player_path = Some(player_path.into());
                state.player_template = Some(data);
                state.restore_exploration();
                menu.in_game = true;
                *show_menu = false;
                Ok(())
            })();
            if let Err(error) = result {
                menu.in_game = false;
                *show_menu = true;
                menu.status_message = format!("Cannot start game: {error}");
            }
        }
        terraria_core::menu_ui::MenuAction::ResumeGame => {
            state.quit_after_save = false;
            state.audio.play(SoundId::MenuOpen);
            *show_menu = false;
        }
        terraria_core::menu_ui::MenuAction::CreatePlayer { name, difficulty } => {
            state.reset_new_character(&name);
            let data = terraria_player::save::PlayerSaveData::from_player(&state.player)
                .with_difficulty(terraria_player::save::CharacterDifficulty::from_u8(
                    difficulty,
                ));
            match state.profiles.create_player(&data) {
                Ok(path) => {
                    let selected = path.to_string_lossy().into_owned();
                    state.active_player_path = Some(path);
                    state.player_template = Some(data);
                    menu.players = state.profiles.read_players().0;
                    menu.selected_player = menu
                        .players
                        .iter()
                        .position(|p| p.path.as_ref() == Some(&selected))
                        .unwrap_or(0);
                }
                Err(error) => {
                    menu.navigate_to(terraria_core::menu_ui::MenuScreen::PlayerCreate);
                    menu.status_message = format!("Cannot create player: {error}");
                }
            }
            state.audio.play(SoundId::MenuOpen);
        }
        terraria_core::menu_ui::MenuAction::CreateWorld {
            name,
            seed,
            size,
            difficulty,
            crimson,
        } => {
            let selected = menu
                .players
                .get(menu.selected_player)
                .and_then(|entry| entry.path.as_ref())
                .ok_or_else(|| "Select a saved player first".to_string())
                .and_then(|path| {
                    terraria_player::save::PlayerSaveData::load_from_file(path)
                        .map(|data| (path.clone(), data))
                });
            let (path, data) = match selected {
                Ok(selected) => selected,
                Err(error) => {
                    menu.in_game = false;
                    menu.navigate_to(terraria_core::menu_ui::MenuScreen::WorldCreate);
                    menu.status_message = format!("Cannot start game: {error}");
                    return false;
                }
            };
            state.player = data.clone().into_state_and_inventory().0;
            state.active_player_path = Some(path.into());
            state.player_template = Some(data);
            let wsize = match size {
                1 => terraria_world::worldgen::WorldSize::Medium,
                2 => terraria_world::worldgen::WorldSize::Large,
                _ => terraria_world::worldgen::WorldSize::Small,
            };
            let wdiff = match difficulty {
                1 => terraria_world::worldgen::WorldDifficulty::Expert,
                2 => terraria_world::worldgen::WorldDifficulty::Master,
                3 => terraria_world::worldgen::WorldDifficulty::Journey,
                _ => terraria_world::worldgen::WorldDifficulty::Classic,
            };
            let config = terraria_world::worldgen::WorldGenConfig {
                seed: 0,
                size: wsize,
                difficulty: wdiff,
                crimson,
            }
            .with_secret_seed_str(&seed);
            let is_secret_seed = config.secret_seed_profile().is_any_secret_seed();
            let gen = terraria_world::worldgen::generate_world(config);
            state.install_generated_world(gen);
            if is_secret_seed {
                state.unlock_achievement("A_RARE_REALM");
            }
            state.world_header.world_name = name;
            state.original_world_path = None;
            state.use_owned_destination(state.world_header.unique_id);
            menu.in_game = true;
            *show_menu = false;
            state.audio.play(SoundId::MenuOpen);
        }
        terraria_core::menu_ui::MenuAction::HostMultiplayer {
            bind_addr,
            password,
            world_idx,
        } => {
            if let Some(idx) = world_idx {
                let Some(entry) = menu.worlds.get(idx).cloned() else {
                    menu.status_message = "Selected host world is no longer available.".into();
                    return false;
                };
                if entry.is_protected {
                    menu.status_message =
                        "Cannot host directly from a protected read-only world.".into();
                    return false;
                }
                let Some(path) = entry.path else {
                    menu.status_message = "Selected host world has no saved path.".into();
                    return false;
                };
                match state.load_owned_world_locked(std::path::Path::new(&path)) {
                    Ok(loaded) => {
                        state.original_world_path = None;
                        state.save_world_path = path.clone();
                        state.install_loaded_world(loaded, path);
                        state.restore_exploration();
                    }
                    Err(err) => {
                        menu.status_message = format!("Could not open host world: {err}");
                        return false;
                    }
                }
            } else {
                static HOST_WORLD_SEQ: std::sync::atomic::AtomicU64 =
                    std::sync::atomic::AtomicU64::new(1);
                let seq = HOST_WORLD_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let seed_num = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(1450u64, |d| d.as_secs())
                    .wrapping_add(seq.wrapping_mul(0x9E37_79B9));
                let gen = terraria_world::worldgen::generate_world(
                    terraria_world::worldgen::WorldGenConfig {
                        seed: seed_num,
                        size: terraria_world::worldgen::WorldSize::Small,
                        difficulty: terraria_world::worldgen::WorldDifficulty::Classic,
                        crimson: false,
                    },
                );
                state.install_generated_world(gen);
                state.world_header.world_name = format!("Hosted World {}", seed_num % 100_000);
                state.original_world_path = None;
                state.use_owned_destination(state.world_header.unique_id);
            }
            let pw = (!password.is_empty()).then_some(password);
            let mut srv = state.make_host_with_password(pw);
            match srv.bind_tcp(&bind_addr) {
                Ok(_) => {
                    state.net_server = Some(srv);
                    menu.multiplayer_guest = false;
                    menu.in_game = true;
                    *show_menu = false;
                    state.audio.play(SoundId::MenuOpen);
                }
                Err(e) => {
                    menu.status_message = format!("Host failed: {}", e);
                }
            }
        }
        terraria_core::menu_ui::MenuAction::JoinMultiplayer {
            connect_addr,
            password,
        } => {
            let join_result = if password.is_empty() {
                state.connect_as_guest(&connect_addr)
            } else {
                state.connect_as_guest_with_password(&connect_addr, &password)
            };
            match join_result {
                Ok(cli) => {
                    state.net_client = Some(cli);
                    menu.multiplayer_guest = true;
                    menu.in_game = true;
                    *show_menu = false;
                }
                Err(e) => {
                    menu.status_message = format!("Join failed: {}", e);
                }
            }
        }
        terraria_core::menu_ui::MenuAction::RequestSaveAndExit => {
            *show_menu = true;
            if state.net_client.is_none() && state.needs_save_confirmation() {
                menu.navigate_to(terraria_core::menu_ui::MenuScreen::ConfirmSave);
                menu.status_message =
                    "This replaces an existing Rust world. A backup will be kept.".into();
            } else {
                menu.in_game = false;
                menu.navigate_to(terraria_core::menu_ui::MenuScreen::MainMenu);
                return apply_menu_action(
                    state,
                    menu,
                    show_menu,
                    terraria_core::menu_ui::MenuAction::SaveAndExitToMenu,
                );
            }
        }
        terraria_core::menu_ui::MenuAction::SaveAndExitToMenu => {
            if state.net_client.is_some() {
                state.end_multiplayer();
                menu.multiplayer_guest = false;
                menu.in_game = false;
                menu.navigate_to(terraria_core::menu_ui::MenuScreen::MainMenu);
                *show_menu = true;
                return state.quit_after_save;
            }
            match state.save_checkpoint() {
                Ok(path) => {
                    if let Err(error) = state.save_exploration() {
                        menu.in_game = true;
                        menu.navigate_to(terraria_core::menu_ui::MenuScreen::PauseMenu);
                        menu.status_message = format!("World saved, but map save failed: {error}");
                        *show_menu = true;
                        return false;
                    }
                    let selected = menu
                        .worlds
                        .iter()
                        .position(|entry| entry.path.as_deref() == Some(path.as_str()));
                    let entry = frontend::world_entry(&state.world_header, Some(path), false);
                    if let Some(index) = selected {
                        menu.worlds[index] = entry;
                        menu.selected_world = index;
                    } else {
                        menu.selected_world = menu.worlds.len();
                        menu.worlds.push(entry);
                    }
                    menu.players = state.profiles.read_players().0;
                    state.end_multiplayer();
                    state.release_world_session_lock();
                    state.audio.play(SoundId::MenuClose);
                    menu.in_game = false;
                    menu.navigate_to(terraria_core::menu_ui::MenuScreen::MainMenu);
                    *show_menu = true;
                    if state.quit_after_save {
                        return true;
                    }
                }
                Err(error) => {
                    menu.in_game = true;
                    menu.navigate_to(terraria_core::menu_ui::MenuScreen::PauseMenu);
                    menu.status_message = error;
                    *show_menu = true;
                }
            }
        }
        terraria_core::menu_ui::MenuAction::ExitApplication => {
            return true;
        }
        terraria_core::menu_ui::MenuAction::None => {}
    }
    tracing::info!(screen = ?menu.screen, menu_visible = *show_menu, "Menu action applied");
    false
}

fn parse_explicit_world_arg(args: &[String]) -> Result<Option<String>, String> {
    let mut explicit_flag: Option<String> = None;
    let mut positional: Option<String> = None;
    let mut i = 1usize;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--world" {
            let value = args
                .get(i + 1)
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| "--world requires a .wld file path".to_string())?;
            explicit_flag = Some(value.clone());
            i += 2;
            continue;
        }
        if matches!(
            arg,
            "--profile-dir"
                | "--new-world"
                | "--player"
                | "--host"
                | "--join"
                | "--terraria-server"
                | "--terraria-join"
                | "--password"
                | "--screenshot"
                | "--screenshot-spawn"
                | "--screenshot-menu"
                | "--screenshot-menu-screen"
                | "--screenshot-menu-size"
                | "--inspect-player"
                | "--import-player"
                | "--capture-ticks"
        ) {
            i += 2;
            continue;
        }
        if !arg.starts_with('-')
            && arg.to_ascii_lowercase().ends_with(".wld")
            && positional.is_none()
        {
            positional = Some(arg.to_string());
        }
        i += 1;
    }
    Ok(explicit_flag.or(positional))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    tracing::info!("Initializing Horizon-T / Terraria-Rust Engine...");

    let spawn_x = 2100;
    let spawn_y = 300;

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--licenses") {
        print!("{}", include_str!("../../../THIRD_PARTY_NOTICES.md"));
        return Ok(());
    }
    if let Some(index) = args.iter().position(|arg| arg == "--inspect-player") {
        let path = args
            .get(index + 1)
            .ok_or("--inspect-player requires a file path")?;
        let preview = terraria_player::retail_preview::RetailPlayerPreview::load_from_file(
            std::path::Path::new(path),
        )?;
        print!("{}", preview.report());
        return Ok(());
    }
    if let Some(index) = args.iter().position(|arg| arg == "--import-player") {
        let path = args
            .get(index + 1)
            .ok_or("--import-player requires a file path")?;
        let root = if let Some(index) = args.iter().position(|arg| arg == "--profile-dir") {
            std::path::PathBuf::from(
                args.get(index + 1)
                    .ok_or("--profile-dir requires a directory")?,
            )
        } else {
            default_profile_dir()
        };
        let result = frontend::ProfileStore::new(root).import_retail(std::path::Path::new(path))?;
        println!("Imported {:?} from native v{} into a Rust-owned profile.\nProfile: {}\nOriginal source archive: {}\n{}\nSelect this character in the menu. The original file was not changed.",
            result.name,result.source_version,result.profile.display(),result.source_archive.display(),
            terraria_player::retail_preview::RetailPlayerPreview::IMPORT_LIMITS);
        return Ok(());
    }
    let is_headless = args.iter().any(|a| a == "--headless" || a == "--test");
    let screenshot_path = args.windows(2).find_map(|w| {
        if w[0] == "--screenshot" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let recovery_capture =
        screenshot_path.is_some() && args.iter().any(|arg| arg == "--test-recovery");
    let wiring_capture = screenshot_path.is_some() && args.iter().any(|arg| arg == "--test-wiring");
    let coop_wiring_capture =
        screenshot_path.is_some() && args.iter().any(|arg| arg == "--test-coop-wiring");
    let fishing_capture =
        screenshot_path.is_some() && args.iter().any(|arg| arg == "--test-fishing");
    let neutral_capture =
        recovery_capture || wiring_capture || coop_wiring_capture || fishing_capture;
    let screenshot_spawn_path = args.windows(2).find_map(|w| {
        if w[0] == "--screenshot-spawn" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let screenshot_menu_path = args.windows(2).find_map(|w| {
        if w[0] == "--screenshot-menu" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let new_world_seed = args.windows(2).find_map(|w| {
        if w[0] == "--new-world" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let player_plr_path = args.windows(2).find_map(|w| {
        if w[0] == "--player" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let is_benchmark = args.iter().any(|a| a == "--benchmark");
    let is_benchmark_render = args.iter().any(|a| a == "--benchmark-render");
    let is_benchmark_live = args.iter().any(|a| a == "--benchmark-live");
    let is_benchmark_windowed = args.iter().any(|a| a == "--benchmark-windowed");
    let dev_tools = args.iter().any(|a| a == "--dev-tools");
    let host_addr = args.windows(2).find_map(|w| {
        if w[0] == "--host" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let join_addr = args.windows(2).find_map(|w| {
        if w[0] == "--join" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let terraria_server_addr = args.windows(2).find_map(|w| {
        if w[0] == "--terraria-server" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let terraria_join_addr = args.windows(2).find_map(|w| {
        if w[0] == "--terraria-join" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let session_password = args.windows(2).find_map(|w| {
        if w[0] == "--password" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    if host_addr.is_some() && join_addr.is_some() {
        return Err("Choose either --host or --join for this process".into());
    }
    if terraria_server_addr.is_some() && terraria_join_addr.is_some() {
        return Err("Choose either --terraria-server or --terraria-join for this process".into());
    }

    let default_world_dir = format!(
        "{}\\Documents\\My Games\\Terraria\\Worlds",
        std::env::var("USERPROFILE").unwrap_or_default()
    );
    let orig_world_path = format!("{}\\HorizonWorld.wld", default_world_dir);
    let rust_save_path = format!("{}\\HorizonWorld_rust.wld", default_world_dir);

    let is_running_in_workspace = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.parent().map(|dir| {
                dir.ancestors().any(|p| {
                    p.join("Cargo.toml").is_file() && p.join("apps/terraria_rust").is_dir()
                })
            })
        })
        .unwrap_or(false);
    let force_standalone_assets = args.iter().any(|a| a == "--standalone-assets")
        || (!is_running_in_workspace && !args.iter().any(|a| a == "--reference-assets"));
    let has_profile_dir = args.iter().any(|a| a == "--profile-dir");
    let explicit_world_arg = parse_explicit_world_arg(&args)?;
    let explicit_world_requested = explicit_world_arg.is_some();
    let needs_legacy_world_fallback = !has_profile_dir
        && (is_benchmark
            || is_benchmark_render
            || is_benchmark_live
            || is_benchmark_windowed
            || screenshot_spawn_path.is_some()
            || (screenshot_path.is_some()
                && !neutral_capture
                && !args.iter().any(|a| a.starts_with("--test-"))));

    // Clean interactive launches and isolated --profile-dir sessions never implicitly open
    // protected retail/legacy worlds from Documents\My Games\Terraria\Worlds.
    let world_path_opt = if let Some(explicit) = explicit_world_arg {
        Some(explicit)
    } else if join_addr.is_some() || new_world_seed.is_some() || !needs_legacy_world_fallback {
        None
    } else if std::path::Path::new(&rust_save_path).exists() {
        Some(rust_save_path.clone())
    } else if std::path::Path::new(&orig_world_path).exists() {
        Some(orig_world_path.clone())
    } else {
        None
    };

    let mut state = if join_addr.is_some() && world_path_opt.is_none() {
        EngineState::with_world(
            spawn_x,
            spawn_y,
            WorldMap::new_sparse(world_sizes::SMALL_WIDTH, world_sizes::SMALL_HEIGHT),
        )
    } else {
        EngineState::new(spawn_x, spawn_y)
    };
    if let Some(index) = args.iter().position(|arg| arg == "--profile-dir") {
        state.profiles = frontend::ProfileStore::new(std::path::PathBuf::from(
            args.get(index + 1)
                .ok_or("--profile-dir requires a directory")?,
        ));
    }
    if !force_standalone_assets {
        if let Some(sounds_dir) = parity_systems::find_retail_sounds_dir() {
            state.audio.load_essential_sounds(&sounds_dir);
        }
        if let Some(wb_path) = parity_systems::find_retail_wave_bank_path() {
            let _ = state.audio.load_retail_wave_bank(&wb_path);
        }
    }
    state.original_world_path = None;
    state.use_owned_destination(state.world_header.unique_id);

    if let Some(ref world_path) = world_path_opt {
        tracing::info!("Loading Terraria world file from: {}", world_path);
        let input = std::path::Path::new(world_path);
        let is_readonly_cli_tool = screenshot_path.is_some()
            || screenshot_spawn_path.is_some()
            || screenshot_menu_path.is_some()
            || is_benchmark
            || is_benchmark_render
            || is_benchmark_live
            || is_benchmark_windowed;
        let is_owned = state.profiles.owned_world_path(input).is_some();
        let load_result = if is_owned && !is_readonly_cli_tool {
            state.load_owned_world_locked(input)
        } else {
            WorldStorage::load_full_from_file(world_path).map_err(|e| format!("{e:?}"))
        };
        match load_result {
            Ok(full_world) => {
                let h = &full_world.header;
                tracing::info!(
                    "Successfully loaded world '{}' (ID: {}, Size: {}x{}, Spawn: {:?})",
                    h.world_name,
                    h.world_id,
                    h.max_tiles_x,
                    h.max_tiles_y,
                    h.spawn_tile
                );
                tracing::info!(
                    "World details: GameMode: {}, Surface: {:.1}, RockLayer: {:.1}, Crimson: {}, Seed: '{}'",
                    h.game_mode, h.surface_layer, h.rock_layer, h.crimson, h.world_seed
                );
                tracing::info!(
                    "World containers: Loaded {} chests, {} signs, {} tile entities",
                    full_world.chests.len(),
                    full_world.signs.len(),
                    full_world.entities.len()
                );

                if is_owned {
                    state.original_world_path = None;
                    state.save_world_path = world_path.clone();
                } else {
                    state.original_world_path = Some(world_path.clone());
                    state.use_owned_destination(frontend::new_world_instance_id());
                }
                state.install_loaded_world(full_world, world_path.clone());
                if !state.world_header.downed_boss_3
                    && !state.entities.npcs.iter().any(|n| n.npc_type.0 == 37)
                {
                    let old_man_pos = WorldPos::new(
                        state.world_header.dungeon_x as f32 * terraria_core::prelude::TILE_SIZE,
                        (state.world_header.dungeon_y as f32 - 1.0)
                            * terraria_core::prelude::TILE_SIZE,
                    );
                    state.entities.spawn_old_man(old_man_pos);
                    tracing::info!(
                        "Spawned Old Man guardian at Dungeon entrance {:?}",
                        old_man_pos
                    );
                }
            }
            Err(e) => {
                tracing::error!("Failed to load world file '{}': {:?}", world_path, e);
                if explicit_world_requested {
                    return Err(format!(
                        "Failed to load requested world '{}': {:?}",
                        world_path, e
                    )
                    .into());
                }
            }
        }
    }

    // Headless mode execution (for CI or automated benchmarking)
    if let Some(seed_str) = new_world_seed.as_deref() {
        let config = terraria_world::worldgen::WorldGenConfig {
            seed: 0,
            size: terraria_world::worldgen::WorldSize::Small,
            difficulty: terraria_world::worldgen::WorldDifficulty::Classic,
            crimson: false,
        }
        .with_secret_seed_str(seed_str);
        let is_secret_seed = config.secret_seed_profile().is_any_secret_seed();
        let gen = terraria_world::worldgen::generate_world(config);
        let generated_spawn = gen.header.spawn_tile;
        state.install_generated_world(gen);
        if is_secret_seed {
            state.unlock_achievement("A_RARE_REALM");
        }
        state.use_owned_destination(state.world_header.unique_id);
        tracing::info!(
            "Generated procedural Small world (seed='{}', spawn={:?})",
            seed_str,
            generated_spawn
        );
    }

    // Interactive characters must not inherit the constructor's verification kit.
    if !args.iter().any(|arg| arg.starts_with("--test-")) {
        state.reset_new_character("Player");
    }
    if let Some(plr_path) = player_plr_path.as_deref() {
        let p = std::path::Path::new(plr_path);
        if p.exists() {
            match state.load_player_profile(p) {
                Ok(()) => {
                    state.restore_exploration();
                    tracing::info!(
                        "Loaded Rust-owned character '{}' from {:?}",
                        state.player.name,
                        p
                    );
                }
                Err(e) => {
                    return Err(format!("Failed to load player file {:?}: {}", p, e).into());
                }
            }
        } else {
            return Err(format!("Player file {:?} does not exist; --player only reads existing files. Create a character from the menu.",p).into());
        }
    }

    if is_benchmark {
        let bench_input = PlayerInput {
            move_axis: 1.0,
            jump: false,
            down: false,
        };
        let mut bench_input_state = InputState::default();
        let bench_camera = Camera2D::new(glam::Vec2::new(1280.0, 720.0));
        for t in 0..60u64 {
            state.tick(t, &bench_input, &mut bench_input_state, &bench_camera);
        }
        let mut samples_ms = Vec::with_capacity(600);
        for t in 60..660u64 {
            let t0 = std::time::Instant::now();
            state.tick(t, &bench_input, &mut bench_input_state, &bench_camera);
            samples_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        samples_ms.sort_by(|a, b| a.total_cmp(b));
        let mean = samples_ms.iter().sum::<f64>() / samples_ms.len() as f64;
        let p50 = samples_ms[samples_ms.len() / 2];
        let p95 = samples_ms[(samples_ms.len() * 95) / 100];
        let p99 = samples_ms[(samples_ms.len() * 99) / 100];
        println!(
            "BENCHMARK (600 ticks, 60-tick warmup, world='{}' source='{}' {}x{} seed='{}'): mean={:.4}ms p50={:.4}ms p95={:.4}ms p99={:.4}ms",
            state.world_header.world_name,
            state.loaded_world_path.as_deref().unwrap_or("generated/in-memory"),
            state.world.width_tiles,
            state.world.height_tiles,
            state.world_header.world_seed,
            mean, p50, p95, p99
        );
        return Ok(());
    }

    if let Some(addr) = host_addr.as_deref() {
        let mut srv = state.make_host_with_password(session_password.clone());
        match srv.bind_tcp(addr) {
            Ok(bound) => {
                tracing::info!("Multiplayer host listening on {}", bound);
                state.net_server = Some(srv);
            }
            Err(e) => {
                return Err(format!("Failed to bind multiplayer host on {}: {}", addr, e).into());
            }
        }
    }

    if let Some(addr) = join_addr.as_deref() {
        let join_result = match session_password.as_deref() {
            Some(pw) => state.connect_as_guest_with_password(addr, pw),
            None => state.connect_as_guest(addr),
        };
        match join_result {
            Ok(cli) => {
                tracing::info!("Joined multiplayer host at {}", addr);
                state.net_client = Some(cli);
            }
            Err(e) => {
                return Err(format!("Failed to join multiplayer host at {}: {}", addr, e).into());
            }
        }
    }

    if let Some(addr) = terraria_server_addr.as_deref() {
        let bound = state
            .start_terraria_compat_server(addr, session_password.clone())
            .map_err(|e| format!("Failed to start Terraria315 compat server on {addr}: {e}"))?;
        tracing::info!("Terraria 1.4.5.0 (\"Terraria315\") compat server listening on {bound}");
    }

    if let Some(addr) = terraria_join_addr.as_deref() {
        let slot = state
            .connect_terraria_compat_client(addr, session_password.as_deref())
            .map_err(|e| format!("Failed to join Terraria315 compat server at {addr}: {e}"))?;
        tracing::info!("Connected to Terraria315 compat server at {addr} as player slot {slot}");
    }

    if is_headless && screenshot_path.is_none() {
        tracing::info!("Running in headless mode for 60 ticks...");
        let mut game_time = GameTime::new();
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        let mut dummy_input_state = InputState::default();
        let dummy_camera = Camera2D::new(Vec2::new(1600.0, 900.0));

        for _ in 0..60 {
            let alpha = game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
                state.tick(tick, &default_input, &mut dummy_input_state, &dummy_camera);
            });
            let _pos = state.player_interp.evaluate(alpha);
        }
        tracing::info!("Headless 60-tick execution completed successfully.");
        return Ok(());
    }

    // Interactive Window & WGPU Render Loop
    tracing::info!(
        standalone = force_standalone_assets,
        "Initializing Horizon-T AssetManager & TextureAtlas..."
    );
    let mut asset_manager = if neutral_capture {
        AssetManager::new(Some(state.profiles.root.join("recovery-preview-assets")))
    } else if force_standalone_assets {
        AssetManager::new_standalone()
    } else {
        let mut mgr = AssetManager::new(None);
        if let Err(e) = mgr.load_essential_assets() {
            tracing::warn!("Warning loading local reference assets ({}); falling back to standalone original assets", e);
        }
        if mgr.tile_to_atlas.is_empty() {
            mgr.load_standalone_original_assets();
        }
        mgr
    };

    // Dynamically scan loaded world tiles & walls near player when using reference assets
    if !neutral_capture && !force_standalone_assets {
        let p_tile = state.player.body.position.to_tile_pos();
        for cy in (p_tile.y - 60)..=(p_tile.y + 60) {
            for cx in (p_tile.x - 80)..=(p_tile.x + 80) {
                if let Some(t) = state.world.get_tile(TilePos::new(cx, cy)) {
                    if t.is_active() {
                        asset_manager.load_tile_if_exists(t.tile_id);
                    }
                    if t.wall_id > 0 {
                        asset_manager.load_wall_if_exists(t.wall_id);
                    }
                }
            }
        }
    }

    tracing::info!(
        "AssetManager loaded {} tile sheets and {} wall sheets into GPU atlas",
        asset_manager.tile_to_atlas.len(),
        asset_manager.wall_to_atlas.len()
    );
    let asset_manager = Arc::new(asset_manager);

    tracing::info!("Creating window and initializing WGPU WorldRenderer...");
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let initial_width = 1600;
    let initial_height = 900;

    let window = Arc::new(
        WindowBuilder::new()
            .with_title("Horizon-T — v1.4.5.0")
            .with_inner_size(PhysicalSize::new(initial_width, initial_height))
            .with_visible(
                screenshot_path.is_none()
                    && screenshot_spawn_path.is_none()
                    && screenshot_menu_path.is_none(),
            )
            .build(&event_loop)?,
    );

    let mut renderer = WorldRenderer::new(window.clone(), asset_manager)
        .map_err(|e| format!("Renderer init failed: {:?}", e))?;

    let mut camera = Camera2D::new(Vec2::new(initial_width as f32, initial_height as f32));
    camera.set_zoom(1.0); // Native tile scale; do not magnify every fresh session.
    camera.position = state.player.body.position;

    // Daytime Spawn Screenshot Capture Mode
    if let Some(ref path) = screenshot_spawn_path {
        tracing::info!("Stepping 60 ticks at natural world spawn to settle simulation...");
        // Position at x=2160 (showing the exact area from the user's screenshot including Forest Trees at 2146/2150/2170 and the Sakura Tree at 2175)
        state.player.body.position = WorldPos::new(2160.0 * TILE_SIZE, 285.0 * TILE_SIZE);
        state.player_interp = RenderInterpolated::new(state.player.body.position);
        let mut game_time = GameTime::new();
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        let mut dummy_input_state = InputState::default();

        for _ in 0..60 {
            game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
                state.tick(tick, &default_input, &mut dummy_input_state, &camera);
            });
        }
        camera.position = state.player.body.position;
        let player_tile = state.player.body.position.to_tile_pos();
        state.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);
        state.inject_projectile_dynamic_lights();
        state.light_propagator.compute_lighting(
            &state.world,
            &state.tile_registry,
            &mut state.light_map,
        );

        let render_options = WorldRenderOptions {
            light_map: Some(&state.light_map),
            entities: Some(&state.entities),
            cursor_highlight: None,
            show_hud: true,
            minimap: Some(&state.minimap),
            show_crafting: false,
            open_chest: None,
            active_npc_dialogue: None,
            shop_items: None,
            housing_query: None,
            ambient_tint: [1.0, 1.0, 1.0, 1.0],
            is_daytime: true,
            weather_visuals: state.build_weather_visual_state(),
            boss_health_bar: state.build_boss_health_bar_view(),
            invasion_banner: state.build_invasion_banner_view(),
            active_mining_tile: state.active_mining_crack_progress(),
            ..Default::default()
        };

        if let Ok(rgba) = renderer.render_to_rgba(
            &state.world,
            &state.tile_registry,
            &camera,
            &state.player,
            state.player.body.position,
            initial_width,
            initial_height,
            &render_options,
        ) {
            let _ = image::save_buffer(
                path,
                &rgba,
                initial_width,
                initial_height,
                image::ExtendedColorType::Rgba8,
            );
            tracing::info!("Saved daytime spawn screenshot to: {}", path);
        }
        if screenshot_path.is_none() {
            return Ok(());
        }
    }

    // GPU Render Frame-Time Benchmark Mode
    if is_benchmark_render {
        let render_options = WorldRenderOptions {
            light_map: Some(&state.light_map),
            entities: Some(&state.entities),
            show_hud: true,
            minimap: Some(&state.minimap),
            ambient_tint: state.current_biome.ambient_tint(),
            is_daytime: state.is_daytime,
            surface_layer: state.entities.world_surface,
            forest_background: state.current_biome == BiomeType::Forest && state.is_daytime,
            weather_visuals: state.build_weather_visual_state(),
            boss_health_bar: state.build_boss_health_bar_view(),
            invasion_banner: state.build_invasion_banner_view(),
            active_mining_tile: state.active_mining_crack_progress(),
            ..Default::default()
        };
        for _ in 0..15 {
            renderer.render_to_rgba(
                &state.world,
                &state.tile_registry,
                &camera,
                &state.player,
                WorldPos::ZERO,
                1280,
                720,
                &render_options,
            )?;
        }
        let mut all_frames_ms = Vec::with_capacity(360);
        for run_idx in 1..=3 {
            let mut frame_ms = Vec::with_capacity(120);
            for _ in 0..120 {
                let t0 = std::time::Instant::now();
                renderer.render_to_rgba(
                    &state.world,
                    &state.tile_registry,
                    &camera,
                    &state.player,
                    WorldPos::ZERO,
                    1280,
                    720,
                    &render_options,
                )?;
                frame_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
            }
            all_frames_ms.extend_from_slice(&frame_ms);
            frame_ms.sort_by(|a, b| a.total_cmp(b));
            let r_mean = frame_ms.iter().sum::<f64>() / frame_ms.len() as f64;
            let r_p95 = frame_ms[(frame_ms.len() * 95) / 100];
            println!(
                "RENDER RUN {}/3 (120 frames): mean={:.4}ms p95={:.4}ms",
                run_idx, r_mean, r_p95
            );
        }
        all_frames_ms.sort_by(|a, b| a.total_cmp(b));
        let mean = all_frames_ms.iter().sum::<f64>() / all_frames_ms.len() as f64;
        let p50 = all_frames_ms[all_frames_ms.len() / 2];
        let p95 = all_frames_ms[(all_frames_ms.len() * 95) / 100];
        let p99 = all_frames_ms[(all_frames_ms.len() * 99) / 100];
        println!(
            "RENDER BENCHMARK (3x120=360 frames, 15 warmup, 1280x720, world='{}' source='{}' {}x{} seed='{}', standalone_assets={}, includes CPU cull + GPU upload + render pass + RGBA readback): mean={:.4}ms p50={:.4}ms p95={:.4}ms p99={:.4}ms",
            state.world_header.world_name,
            state.loaded_world_path.as_deref().unwrap_or("generated/in-memory"),
            state.world.width_tiles,
            state.world.height_tiles,
            state.world_header.world_seed,
            force_standalone_assets,
            mean, p50, p95, p99
        );
        return Ok(());
    }

    // Interleaved Live Gameplay Loop Benchmark (CPU simulation + GPU render+readback, no VSync wait)
    if is_benchmark_live {
        let bench_input = PlayerInput {
            move_axis: 1.0,
            jump: false,
            down: false,
        };
        let mut bench_input_state = InputState::default();
        for t in 0..15u64 {
            state.tick(t, &bench_input, &mut bench_input_state, &camera);
            let render_options = WorldRenderOptions {
                light_map: Some(&state.light_map),
                entities: Some(&state.entities),
                show_hud: true,
                minimap: Some(&state.minimap),
                ambient_tint: state.current_biome.ambient_tint(),
                is_daytime: state.is_daytime,
                surface_layer: state.entities.world_surface,
                forest_background: state.current_biome == BiomeType::Forest && state.is_daytime,
                weather_visuals: state.build_weather_visual_state(),
                boss_health_bar: state.build_boss_health_bar_view(),
                invasion_banner: state.build_invasion_banner_view(),
                active_mining_tile: state.active_mining_crack_progress(),
                ..Default::default()
            };
            renderer.render_to_rgba(
                &state.world,
                &state.tile_registry,
                &camera,
                &state.player,
                WorldPos::ZERO,
                1280,
                720,
                &render_options,
            )?;
        }
        let mut sim_ms = Vec::with_capacity(360);
        let mut rnd_ms = Vec::with_capacity(360);
        let mut tot_ms = Vec::with_capacity(360);
        for f in 0..360u64 {
            let t0 = std::time::Instant::now();
            state.tick(15 + f, &bench_input, &mut bench_input_state, &camera);
            let s = t0.elapsed().as_secs_f64() * 1000.0;
            let render_options = WorldRenderOptions {
                light_map: Some(&state.light_map),
                entities: Some(&state.entities),
                show_hud: true,
                minimap: Some(&state.minimap),
                ambient_tint: state.current_biome.ambient_tint(),
                is_daytime: state.is_daytime,
                surface_layer: state.entities.world_surface,
                forest_background: state.current_biome == BiomeType::Forest && state.is_daytime,
                weather_visuals: state.build_weather_visual_state(),
                boss_health_bar: state.build_boss_health_bar_view(),
                invasion_banner: state.build_invasion_banner_view(),
                active_mining_tile: state.active_mining_crack_progress(),
                ..Default::default()
            };
            let t1 = std::time::Instant::now();
            renderer.render_to_rgba(
                &state.world,
                &state.tile_registry,
                &camera,
                &state.player,
                WorldPos::ZERO,
                1280,
                720,
                &render_options,
            )?;
            let r = t1.elapsed().as_secs_f64() * 1000.0;
            sim_ms.push(s);
            rnd_ms.push(r);
            tot_ms.push(s + r);
        }
        let peak_window_fps = tot_ms
            .windows(60)
            .map(|w| 60_000.0 / w.iter().sum::<f64>())
            .fold(0.0f64, f64::max);
        let tot_mean = tot_ms.iter().sum::<f64>() / tot_ms.len() as f64;
        let sim_mean = sim_ms.iter().sum::<f64>() / sim_ms.len() as f64;
        let rnd_mean = rnd_ms.iter().sum::<f64>() / rnd_ms.len() as f64;
        tot_ms.sort_by(|a, b| a.total_cmp(b));
        let p50 = tot_ms[tot_ms.len() / 2];
        let p95 = tot_ms[(tot_ms.len() * 95) / 100];
        let p99 = tot_ms[(tot_ms.len() * 99) / 100];
        println!(
            "INTERLEAVED SIM+READBACK BENCHMARK (360 frames, 15 warmup, 1280x720, world='{}' source='{}' {}x{} seed='{}', standalone_assets={}, excludes display presentation/VSync wait): sim_mean={:.4}ms render_readback_mean={:.4}ms combined_mean={:.4}ms p50={:.4}ms p95={:.4}ms p99={:.4}ms sim_plus_readback_hz={:.1} peak_60f_hz={:.1}",
            state.world_header.world_name,
            state.loaded_world_path.as_deref().unwrap_or("generated/in-memory"),
            state.world.width_tiles,
            state.world.height_tiles,
            state.world_header.world_seed,
            force_standalone_assets,
            sim_mean, rnd_mean, tot_mean, p50, p95, p99, 1000.0 / tot_mean, peak_window_fps
        );
        return Ok(());
    }

    // Main Menu Screenshot Capture Mode
    if let Some(ref path) = screenshot_menu_path {
        let mut preview_menu = terraria_core::menu_ui::MenuState {
            players: state.profiles.read_players().0,
            worlds: state.worlds_for_menu().0,
            settings: state.profiles.load_settings().unwrap_or_default(),
            ..Default::default()
        };
        if let Some(screen) = args
            .windows(2)
            .find_map(|w| (w[0] == "--screenshot-menu-screen").then_some(w[1].as_str()))
        {
            use terraria_core::menu_ui::MenuScreen;
            preview_menu.navigate_to(match screen {
                "main" => MenuScreen::MainMenu,
                "players" => MenuScreen::PlayerSelect,
                "player-create" => MenuScreen::PlayerCreate,
                "worlds" => MenuScreen::WorldSelect,
                "world-create" => MenuScreen::WorldCreate,
                "settings" => MenuScreen::Settings,
                "credits" => MenuScreen::Credits,
                "mp-host" => MenuScreen::MultiplayerHost,
                "mp-join" => MenuScreen::MultiplayerJoin,
                "pause" => MenuScreen::PauseMenu,
                "save-confirm" => MenuScreen::ConfirmSave,
                _ => return Err("Unknown screenshot menu screen".into()),
            });
            preview_menu.in_game = matches!(
                preview_menu.screen,
                MenuScreen::PauseMenu | MenuScreen::ConfirmSave
            );
            if preview_menu.screen == MenuScreen::ConfirmSave {
                preview_menu.status_message =
                    "This replaces an existing Rust world. A backup will be kept.".into();
            }
        }
        let (width, height) =
            if let Some(index) = args.iter().position(|arg| arg == "--screenshot-menu-size") {
                let (width, height) = args
                    .get(index + 1)
                    .and_then(|size| size.split_once('x'))
                    .ok_or("--screenshot-menu-size requires WIDTHxHEIGHT")?;
                let size = (width.parse::<u32>()?, height.parse::<u32>()?);
                if !(320..=3840).contains(&size.0) || !(240..=2160).contains(&size.1) {
                    return Err(
                        "Menu screenshot dimensions must be between 320x240 and 3840x2160".into(),
                    );
                }
                size
            } else {
                (1280, 720)
            };
        camera.set_viewport(width as f32, height as f32);
        let (title, items) = preview_menu.visible_items();
        let menu_opts = WorldRenderOptions {
            light_map: Some(&state.light_map),
            entities: Some(&state.entities),
            show_hud: false,
            ambient_tint: state.current_biome.ambient_tint(),
            is_daytime: state.is_daytime,
            surface_layer: state.entities.world_surface,
            forest_background: state.current_biome == BiomeType::Forest && state.is_daytime,
            menu_view: Some((
                title,
                &items,
                preview_menu.selected_idx,
                &preview_menu.status_message,
            )),
            menu_frontend: !preview_menu.in_game,
            ui_scale: preview_menu.settings.ui_scale,
            parallax_enabled: preview_menu.settings.parallax_enabled,
            weather_visuals: state.build_weather_visual_state(),
            ..Default::default()
        };
        let rgba = renderer.render_to_rgba(
            &state.world,
            &state.tile_registry,
            &camera,
            &state.player,
            state.player.body.position,
            width,
            height,
            &menu_opts,
        )?;
        image::save_buffer(path, &rgba, width, height, image::ExtendedColorType::Rgba8)?;
        tracing::info!("Captured menu screenshot to: {}", path);
        return Ok(());
    }

    // Screenshot Capture Mode
    if let Some(ref path) = screenshot_path {
        let king_trial = args.iter().any(|arg| arg == "--test-king-fight");
        let king_loot = args.iter().any(|arg| arg == "--test-king-loot");
        let queen_bee_trial = args.iter().any(|arg| arg == "--test-queen-bee-fight");
        let queen_bee_loot = args.iter().any(|arg| arg == "--test-queen-bee-loot");
        let deerclops_trial = args.iter().any(|arg| arg == "--test-deerclops-fight");
        let deerclops_loot = args.iter().any(|arg| arg == "--test-deerclops-loot");
        let hardmode_capture = args.iter().any(|arg| arg == "--test-hardmode-transition");
        let town_scene = [
            "--test-goblin-rescue",
            "--test-witch-doctor",
            "--test-reforge",
            "--test-reforge-bought",
            "--test-reforge-equipped",
        ]
        .iter()
        .position(|flag| args.iter().any(|arg| arg == flag));
        // Network captures leave time for the other process to initialize and exchange updates.
        let network_capture = state.net_server.is_some() || state.net_client.is_some();
        let default_capture_ticks = if state.net_server.is_some() { 150 } else { 60 };
        let capture_ticks =
            if let Some(index) = args.iter().position(|arg| arg == "--screenshot-ticks") {
                args.get(index + 1)
                    .and_then(|value| value.parse::<u32>().ok())
                    .filter(|ticks| (1..=600).contains(ticks))
                    .ok_or("--screenshot-ticks requires an integer between 1 and 600")?
            } else {
                default_capture_ticks
            };
        tracing::info!(capture_ticks, "Stepping simulation for screenshot");
        let mut game_time = GameTime::new();
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        let mut dummy_input_state = InputState::default();

        if recovery_capture {
            if network_capture {
                return Err("Recovery capture requires a local session".into());
            }
            state.prepare_recovery_capture(
                &mut camera,
                args.iter().any(|arg| arg == "--recovered"),
            )?;
        } else if wiring_capture {
            if network_capture {
                return Err("Wiring capture requires a local session".into());
            }
            state.prepare_wiring_capture(
                &mut camera,
                args.iter().any(|arg| arg == "--gate-closed"),
            )?;
        } else if coop_wiring_capture {
            if network_capture {
                return Err("Co-op wiring replay opens its own loopback socket".into());
            }
            state.prepare_coop_wiring_capture(
                &mut camera,
                args.iter().any(|arg| arg == "--guest-view"),
                args.iter().any(|arg| arg == "--pressure-plate"),
            )?;
        } else if fishing_capture {
            if network_capture {
                return Err("Fishing capture requires a local session".into());
            }
            state
                .prepare_fishing_capture(&mut camera, args.iter().any(|arg| arg == "--reel-in"))?;
        } else if king_trial || king_loot {
            if network_capture {
                return Err("King Slime trial requires a local test session".into());
            }
            let expert = args.iter().any(|arg| arg == "--expert");
            state.prepare_king_slime_trial(&mut camera, expert, king_trial)?;
        } else if queen_bee_trial || queen_bee_loot {
            if network_capture {
                return Err("Queen Bee trial requires a local test session".into());
            }
            let expert = args.iter().any(|arg| arg == "--expert");
            state.prepare_queen_bee_trial(&mut camera, expert, queen_bee_trial)?;
        } else if deerclops_trial || deerclops_loot {
            if network_capture {
                return Err("Deerclops trial requires a local test session".into());
            }
            let expert = args.iter().any(|arg| arg == "--expert");
            state.prepare_deerclops_trial(&mut camera, expert, deerclops_trial)?;
        } else if hardmode_capture {
            if network_capture {
                return Err("Hardmode transition capture requires a local test session".into());
            }
            let after = args.iter().any(|arg| arg == "--after");
            state.prepare_hardmode_transition_capture(&mut camera, after)?;
        } else if let Some(scene) = town_scene {
            if network_capture {
                return Err("Town captures require a local test session".into());
            }
            if scene < 2 {
                state.prepare_m11_town_capture(scene as u8, &mut camera)?;
            } else {
                state.prepare_m11_reforge_capture(&mut camera, scene >= 3)?;
                if scene == 4 {
                    state.equip_reforged_boots_for_capture(&camera, 425)?;
                }
            }
        } else {
            for _ in 0..capture_ticks {
                game_time.step_simulated_frame(FIXED_DELTA_TIME, |tick| {
                    state.tick(tick, &default_input, &mut dummy_input_state, &camera);
                });
                if network_capture {
                    std::thread::sleep(std::time::Duration::from_millis(16));
                }
            }
            camera.position = state.player.body.position;
        }

        if !args.iter().any(|arg| arg == "--test-skeletron") {
            let map_view = args.iter().any(|arg| arg == "--map-view").then(|| {
                terraria_core::minimap::MapView::centered(
                    WorldPos::new(state.player.center().x, state.player.center().y).to_tile_pos(),
                )
            });
            let crafting_page = (map_view.is_none()
                && args.iter().any(|arg| arg == "--crafting-view"))
            .then(|| state.session_crafting_view(0));
            if map_view.is_none()
                && crafting_page.is_none()
                && args.iter().any(|arg| arg == "--inventory-view")
            {
                state.player.inventory_open = true;
            }
            let shop = state.town_shop_view();
            let dialogue = state.town_dialogue_view();
            let map_pins = map_view.is_some().then(|| state.build_map_overlay_pins());
            let options = WorldRenderOptions {
                light_map: Some(&state.light_map),
                entities: Some(&state.entities),
                show_hud: true,
                respawn_ticks: state.respawn_time_for_hud(),
                fishing_line: state.fishing_line(),
                minimap: Some(&state.minimap),
                map_view: map_view.as_ref(),
                map_pins: map_pins.as_ref(),
                show_crafting: crafting_page.is_some(),
                crafting_page: crafting_page.as_ref(),
                remote_players: Some(&state.remote_players),
                active_npc_dialogue: dialogue
                    .as_ref()
                    .map(|(n, m, s, h, t)| (*n, m.as_str(), *s, *h, *t)),
                shop_items: shop.as_deref(),
                offers_reforge: state.town_offers_reforge(),
                reforge: state.town_reforge_view(),
                housing_query: state.housing_query_view(),
                is_daytime: state.is_daytime,
                surface_layer: state.entities.world_surface,
                forest_background: state.current_biome == BiomeType::Forest && state.is_daytime,
                weather_visuals: state.build_weather_visual_state(),
                boss_health_bar: state.build_boss_health_bar_view(),
                invasion_banner: state.build_invasion_banner_view(),
                active_mining_tile: state.active_mining_crack_progress(),
                npc_happiness_button: dialogue.is_some(),
                ..Default::default()
            };
            let rgba = renderer.render_to_rgba(
                &state.world,
                &state.tile_registry,
                &camera,
                &state.player,
                state.player.body.position,
                initial_width,
                initial_height,
                &options,
            )?;
            image::save_buffer(
                path,
                &rgba,
                initial_width,
                initial_height,
                image::ExtendedColorType::Rgba8,
            )?;
            return Ok(());
        }

        // Populate Milestone 9 showcase: Magic, Mana Stars HUD, Meteor Armor, Skeletron Boss, and Dungeon Progression
        state.is_daytime = false; // Night scene for Skeletron summon
        state.current_biome = BiomeType::Dungeon;
        state.entities.npcs.clear();
        state.entities.projectiles.clear();
        state.entities.items.clear();
        state.open_chest_idx = None;

        let p_pos = state.player.body.position;
        let p_tile = p_pos.to_tile_pos();

        // 1. Build an authentic Blue Dungeon entrance structure
        for dy in -18..=8 {
            for dx in -28..=28 {
                let tx = p_tile.x + dx;
                let ty = p_tile.y + dy;
                let mut tile = terraria_world::tile::Tile::EMPTY;
                if dy > 0 {
                    tile.set_active(true);
                    tile.set_type(TileId(41)); // Blue Dungeon Brick
                    tile.wall_id = 7; // Blue Dungeon Wall
                }
                state.world.set_tile(TilePos::new(tx, ty), tile);
            }
        }

        // Dungeon archway columns and roof
        for dy in -12..=0 {
            // Left dungeon pillar
            let mut t = terraria_world::tile::Tile::EMPTY;
            t.set_active(true);
            t.set_type(TileId(41));
            t.wall_id = 7;
            state
                .world
                .set_tile(TilePos::new(p_tile.x - 12, p_tile.y + dy), t);
            state
                .world
                .set_tile(TilePos::new(p_tile.x - 11, p_tile.y + dy), t);

            // Right dungeon pillar
            state
                .world
                .set_tile(TilePos::new(p_tile.x + 11, p_tile.y + dy), t);
            state
                .world
                .set_tile(TilePos::new(p_tile.x + 12, p_tile.y + dy), t);
        }
        // Archway roof
        for dx in -12..=12 {
            let mut t = terraria_world::tile::Tile::EMPTY;
            t.set_active(true);
            t.set_type(TileId(41));
            t.wall_id = 7;
            state
                .world
                .set_tile(TilePos::new(p_tile.x + dx, p_tile.y - 12), t);
        }
        // Background Dungeon Wall inside archway
        for dy in -11..=0 {
            for dx in -10..=10 {
                let mut t = state
                    .world
                    .get_tile(TilePos::new(p_tile.x + dx, p_tile.y + dy))
                    .unwrap_or(terraria_world::tile::Tile::EMPTY);
                t.wall_id = 7;
                state
                    .world
                    .set_tile(TilePos::new(p_tile.x + dx, p_tile.y + dy), t);
            }
        }
        // Dungeon Spikes (Tile 48) on exterior defense ledge
        for dx in [-14, -13, 13, 14] {
            let mut spike = terraria_world::tile::Tile::EMPTY;
            spike.set_active(true);
            spike.set_type(TileId(48));
            state
                .world
                .set_tile(TilePos::new(p_tile.x + dx, p_tile.y), spike);
        }

        // Torches lighting the entrance (mounted on interior of dungeon walls)
        let mut torch = terraria_world::tile::Tile::EMPTY;
        torch.set_active(true);
        torch.set_type(TileId(4));
        torch.wall_id = 7;
        torch.frame_x = 0;
        torch.frame_y = 0;
        state
            .world
            .set_tile(TilePos::new(p_tile.x - 10, p_tile.y - 6), torch);
        state
            .world
            .set_tile(TilePos::new(p_tile.x + 10, p_tile.y - 6), torch);

        // 2. Spawn Skeletron Boss (Head + Left Hand + Right Hand)
        let skel_pos = WorldPos::new(p_pos.x() + 20.0, p_pos.y() - 155.0);
        let (head_id, left_id, right_id) = state.entities.spawn_skeletron(skel_pos);
        if let Some(head) = state.entities.npcs.iter_mut().find(|n| n.id == head_id) {
            head.hp = 3520; // 80% HP
            head.max_hp = 4400;
        }
        if let Some(left) = state.entities.npcs.iter_mut().find(|n| n.id == left_id) {
            left.body.position = WorldPos::new(skel_pos.x() - 105.0, skel_pos.y() + 65.0);
        }
        if let Some(right) = state.entities.npcs.iter_mut().find(|n| n.id == right_id) {
            right.body.position = WorldPos::new(skel_pos.x() + 145.0, skel_pos.y() + 70.0);
        }

        // Old Man (NPC 37) standing flush on the dungeon floor (`y = (p_tile.y + 1) * 16.0 - 40.0`)
        let floor_world_y = ((p_tile.y + 1) as f32) * TILE_SIZE;
        let old_man_pos = WorldPos::new((p_tile.x - 6) as f32 * TILE_SIZE, floor_world_y - 40.0);
        let old_man_id = state.entities.spawn_old_man(old_man_pos);

        // Angry Bones (NPC 31) approaching flush on the dungeon floor
        let bones_pos = WorldPos::new((p_tile.x + 8) as f32 * TILE_SIZE, floor_world_y - 40.0);
        state.entities.spawn_angry_bones(bones_pos);

        // Active Magic Projectiles in flight
        let player_draw_x = (p_tile.x - 2) as f32 * TILE_SIZE;
        // Space Gun Laser beam
        state.entities.spawn_laser(
            EntityId(0),
            WorldPos::new(player_draw_x + 30.0, floor_world_y - 28.0),
            Vec2::new(10.0, -3.0),
            21,
            0.5,
        );
        // Water Bolt bouncing toward Angry Bones
        state.entities.spawn_water_bolt(
            EntityId(0),
            WorldPos::new(player_draw_x + 95.0, floor_world_y - 34.0),
            Vec2::new(4.0, -3.5),
            24,
            5.0,
        );

        // 3. Player Setup: Meteor Armor Set Bonus (Space Gun free mana) & 140/200 Mana
        state.player.max_mana = 200;
        state.player.mana = 140; // 7 full blue stars, 3 empty stars
        state.player.hp = 360;
        state.player.max_hp = 400;

        // Equip Meteor Armor
        state.player.inventory.armor[0] = Item::new(ItemId::METEOR_HELMET, 1);
        state.player.inventory.armor[1] = Item::new(ItemId::METEOR_SUIT, 1);
        state.player.inventory.armor[2] = Item::new(ItemId::METEOR_LEGGINGS, 1);

        // Hotbar magic weapons & consumables
        state.player.inventory.slots[0] = Item::new(ItemId::SPACE_GUN, 1);
        state.player.inventory.slots[1] = Item::new(ItemId::WATER_BOLT, 1);
        state.player.inventory.slots[2] = Item::new(ItemId::VILETHORN, 1);
        state.player.inventory.slots[3] = Item::new(ItemId::MAGIC_MISSILE, 1);
        state.player.inventory.slots[4] = Item::new(ItemId::RUBY_STAFF, 1);
        state.player.inventory.slots[5] = Item::new(ItemId::MANA_CRYSTAL, 5);
        state.player.inventory.slots[6] = Item::new(ItemId::MANA_POTION, 15);
        state.player.inventory.slots[7] = Item::new(ItemId::new(73), 12); // Gold coins
        state.player.inventory.select_slot(0);

        // Position player flush on the dungeon floor facing right toward Skeletron
        state.player.body.position = WorldPos::new(
            (p_tile.x - 2) as f32 * TILE_SIZE,
            floor_world_y - PLAYER_HEIGHT,
        );
        state.player.direction = terraria_core::prelude::Direction::Right;
        camera.position = WorldPos::new(
            state.player.body.position.x() + 40.0,
            state.player.body.position.y() - 40.0,
        );

        // Activate Old Man dialogue prompt with [Curse] button
        state.active_dialogue_npc = Some(old_man_id);

        // Update lighting centered on dungeon entrance & Skeletron
        let player_tile = state.player.body.position.to_tile_pos();
        state.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);
        state.inject_projectile_dynamic_lights();
        state.light_propagator.compute_lighting(
            &state.world,
            &state.tile_registry,
            &mut state.light_map,
        );

        tracing::info!(
            "Capturing Milestone 9 frame with Magic, Mana HUD, Skeletron Boss, and Dungeon to: {}",
            path
        );
        let interpolated_pos = state.player.body.position;

        let render_options = WorldRenderOptions {
            light_map: Some(&state.light_map),
            entities: Some(&state.entities),
            cursor_highlight: None,
            show_hud: true,
            minimap: Some(&state.minimap),
            show_crafting: false,
            open_chest: None,
            active_npc_dialogue: Some((
                "Old Man",
                "Please, stranger, defeat my master and free me from this curse!",
                false,
                false,
                true,
            )),
            shop_items: None,
            housing_query: None,
            ambient_tint: [0.75, 0.78, 0.95, 1.0],
            is_daytime: state.is_daytime,
            weather_visuals: state.build_weather_visual_state(),
            boss_health_bar: state.build_boss_health_bar_view(),
            invasion_banner: state.build_invasion_banner_view(),
            active_mining_tile: state.active_mining_crack_progress(),
            npc_happiness_button: true,
            ..Default::default()
        };

        match renderer.render_to_rgba(
            &state.world,
            &state.tile_registry,
            &camera,
            &state.player,
            interpolated_pos,
            initial_width,
            initial_height,
            &render_options,
        ) {
            Ok(rgba) => {
                if let Err(e) = image::save_buffer(
                    path,
                    &rgba,
                    initial_width,
                    initial_height,
                    image::ExtendedColorType::Rgba8,
                ) {
                    tracing::error!("Failed to save screenshot image: {:?}", e);
                } else {
                    tracing::info!("Successfully captured and saved screenshot to: {}", path);
                }
            }
            Err(e) => {
                tracing::error!("Render to RGBA failed: {:?}", e);
            }
        }
        return Ok(());
    }

    let mut game_time = GameTime::new();
    let mut input_state = InputState::default();
    let mut map_view: Option<terraria_core::minimap::MapView> = None;
    let mut menu = terraria_core::menu_ui::MenuState {
        multiplayer_guest: state.net_client.is_some(),
        ..Default::default()
    };
    let (players, profile_errors) = state.profiles.read_players();
    menu.players = players;
    let (worlds, world_errors) = state.worlds_for_menu();
    menu.worlds = worlds;
    match state.profiles.load_settings() {
        Ok(settings) => menu.settings = settings,
        Err(error) => menu.status_message = format!("Settings could not load: {error}"),
    }
    if let Some(error) = profile_errors.first().or(world_errors.first()) {
        menu.status_message = error.clone();
    }
    state.audio.sfx_volume = menu.settings.sound_volume;
    state.audio.music_volume = menu.settings.music_volume;
    renderer.config.present_mode = if menu.settings.vsync_enabled {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    };
    renderer.resize(window.inner_size());
    let mut applied_settings = menu.settings.clone();
    let mut show_menu = !is_headless
        && screenshot_path.is_none()
        && screenshot_spawn_path.is_none()
        && screenshot_menu_path.is_none()
        && !is_benchmark
        && !is_benchmark_render
        && !is_benchmark_windowed
        && !is_benchmark_live
        && new_world_seed.is_none()
        && host_addr.is_none()
        && join_addr.is_none()
        && terraria_server_addr.is_none()
        && terraria_join_addr.is_none();
    menu.in_game = !show_menu
        && !is_headless
        && !is_benchmark
        && !is_benchmark_render
        && !is_benchmark_windowed
        && !is_benchmark_live;

    tracing::info!("Entering main interactive event loop...");

    event_loop.run(move |event, elwt| {
        match event {
            Event::WindowEvent { event, window_id } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => {
                    map_view = None;
                    tracing::info!("Window close requested. Auto-saving progress and exiting.");
                    if menu.in_game {
                        state.quit_after_save=true;
                        if apply_menu_action(&mut state,&mut menu,&mut show_menu,terraria_core::menu_ui::MenuAction::RequestSaveAndExit) { elwt.exit(); }
                        return;
                    }
                    elwt.exit();
                }

                WindowEvent::Resized(physical_size) => {
                    renderer.resize(physical_size);
                    camera.set_viewport(physical_size.width as f32, physical_size.height as f32);
                }

                WindowEvent::ScaleFactorChanged { .. } => {
                    let size = window.inner_size();
                    renderer.resize(size);
                    camera.set_viewport(size.width as f32, size.height as f32);
                }

                WindowEvent::CursorMoved { position, .. } => {
                    let previous = input_state.cursor_screen_pos;
                    input_state.cursor_screen_pos = Vec2::new(position.x as f32, position.y as f32);
                    if let Some(view) = &mut map_view {
                        if view.dragging {
                            view.pan(input_state.cursor_screen_pos - previous, camera.viewport_size, &state.minimap);
                        }
                        return;
                    }
                    if !show_menu {
                        return;
                    }
                    if let Some(idx) = menu.hit_test(
                        (camera.viewport_size.x, camera.viewport_size.y),
                        input_state.cursor_screen_pos.x,
                        input_state.cursor_screen_pos.y,
                    ) {
                        menu.selected_idx = idx;
                    }
                }

                WindowEvent::MouseInput {
                    state: button_state,
                    button,
                    ..
                } => {
                    let is_down = button_state == ElementState::Pressed;
                    if let Some(view) = &mut map_view {
                        if button == MouseButton::Left {
                            if is_down {
                                let pins = state.build_map_overlay_pins();
                                if let Some(pin_idx) =
                                    terraria_renderer::prelude::hit_test_map_pylon_with_view(
                                        input_state.cursor_screen_pos,
                                        view,
                                        camera.viewport_size,
                                        &pins,
                                    )
                                {
                                    if state.try_teleport_to_pylon(pin_idx).is_ok() {
                                        camera.position = state.player.body.position;
                                        map_view = None;
                                    }
                                    return;
                                }
                            }
                            view.dragging = is_down;
                        }
                        return;
                    }
                    if !show_menu && is_down && button == MouseButton::Left
                        && state.handle_pillar4_panel_click(
                            input_state.cursor_screen_pos,
                            camera.viewport_size,
                            menu.settings.ui_scale,
                        )
                    {
                        input_state.mouse_left = false;
                        return;
                    }
                    if !show_menu && window.inner_size().width >= 600 && window.inner_size().height >= 400
                        && is_down && matches!(button, MouseButton::Left | MouseButton::Right)
                        && state.minimap.contains(input_state.cursor_screen_pos.x, input_state.cursor_screen_pos.y, window.inner_size().width as f32) {
                        if button == MouseButton::Left {
                            state.minimap.click(input_state.cursor_screen_pos.x, input_state.cursor_screen_pos.y, window.inner_size().width as f32);
                        }
                        input_state.mouse_left = false;
                        input_state.mouse_right = false;
                        return;
                    }
                    if show_menu {
                        if is_down && button == MouseButton::Left {
                            let Some(idx) = menu.hit_test(
                                (camera.viewport_size.x, camera.viewport_size.y),
                                input_state.cursor_screen_pos.x,
                                input_state.cursor_screen_pos.y,
                            ) else {
                                return;
                            };
                            menu.selected_idx = idx;
                            let action = menu.activate_selected();
                            if apply_menu_action(&mut state, &mut menu, &mut show_menu, action) { elwt.exit(); }
                            if !show_menu { camera.position=state.player.body.position; input_state=InputState::default(); }
                        }
                    } else {
                        match button {
                            MouseButton::Left => input_state.mouse_left = is_down,
                            MouseButton::Right => input_state.mouse_right = is_down,
                            _ => {}
                        }
                    }
                }

                WindowEvent::MouseWheel { delta, .. } => {
                    let steps = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 40.0,
                    };
                    if show_menu {
                        if steps > 0.0 {
                            menu.scroll_list_up();
                            state.audio.play(SoundId::MenuTick);
                        } else if steps < 0.0 {
                            menu.scroll_list_down();
                            state.audio.play(SoundId::MenuTick);
                        }
                        return;
                    }
                    if let Some(view) = &mut map_view {
                        view.zoom_at(steps, input_state.cursor_screen_pos, camera.viewport_size, &state.minimap);
                    } else if steps > 0.0 {
                        state.player.inventory.select_prev_slot();
                    } else if steps < 0.0 {
                        state.player.inventory.select_next_slot();
                    }
                }

                WindowEvent::Focused(false) => {
                    if let Some(view) = &mut map_view {
                        view.dragging = false;
                    }
                    input_state.left = false;
                    input_state.right = false;
                    input_state.jump = false;
                    input_state.down = false;
                    input_state.zoom_in = false;
                    input_state.zoom_out = false;
                    input_state.mouse_left = false;
                    input_state.mouse_right = false;
                }

                WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            physical_key,
                            state: key_state,
                            repeat,
                            text,
                            ..
                        },
                    ..
                } => {
                    let is_pressed = key_state == ElementState::Pressed;
                    if let Some(view) = &mut map_view {
                        if is_pressed {
                            let step = match physical_key {
                                PhysicalKey::Code(KeyCode::ArrowLeft) => Vec2::new(48.0, 0.0),
                                PhysicalKey::Code(KeyCode::ArrowRight) => Vec2::new(-48.0, 0.0),
                                PhysicalKey::Code(KeyCode::ArrowUp) => Vec2::new(0.0, 48.0),
                                PhysicalKey::Code(KeyCode::ArrowDown) => Vec2::new(0.0, -48.0),
                                _ => Vec2::ZERO,
                            };
                            view.pan(step, camera.viewport_size, &state.minimap);
                            match physical_key {
                                PhysicalKey::Code(KeyCode::KeyN | KeyCode::Escape) if !repeat => {
                                    map_view = None;
                                }
                                PhysicalKey::Code(KeyCode::Home) => {
                                    let center = state.player.center();
                                    map_view = Some(terraria_core::minimap::MapView::centered(
                                        WorldPos::new(center.x, center.y).to_tile_pos()
                                    ));
                                }
                                _ => {}
                            }
                        }
                        return;
                    }
                    if physical_key == PhysicalKey::Code(KeyCode::KeyN) && is_pressed && !repeat
                        && menu.in_game && !show_menu
                    {
                        let center = state.player.center();
                        map_view = Some(terraria_core::minimap::MapView::centered(
                            WorldPos::new(center.x, center.y).to_tile_pos()
                        ));
                        input_state = InputState {
                            cursor_screen_pos: input_state.cursor_screen_pos,
                            ..Default::default()
                        };
                        return;
                    }
                    if show_menu && is_pressed {
                        if let Some(text) = text {
                            for ch in text.chars().filter(|ch| !ch.is_control()) {
                                menu.handle_text_char(Some(ch));
                            }
                        }
                    }
                    if repeat && matches!(physical_key, PhysicalKey::Code(KeyCode::Escape | KeyCode::Enter | KeyCode::Tab | KeyCode::KeyI | KeyCode::KeyC | KeyCode::KeyH | KeyCode::KeyB | KeyCode::KeyJ | KeyCode::KeyM | KeyCode::KeyR | KeyCode::KeyG | KeyCode::KeyK | KeyCode::KeyZ | KeyCode::KeyU | KeyCode::ControlLeft | KeyCode::ControlRight | KeyCode::F1 | KeyCode::F2 | KeyCode::F3)) {
                        return;
                    }
                    if show_menu && !matches!(physical_key,
                        PhysicalKey::Code(KeyCode::Escape | KeyCode::Enter | KeyCode::Backspace | KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight)) {
                        return;
                    }
                    if !show_menu && state.net_client.is_some() && !matches!(physical_key,
                        PhysicalKey::Code(KeyCode::Escape | KeyCode::Tab | KeyCode::KeyI | KeyCode::KeyA | KeyCode::KeyD
                            | KeyCode::KeyC | KeyCode::KeyH | KeyCode::KeyM | KeyCode::Enter
                            | KeyCode::KeyW | KeyCode::KeyS | KeyCode::Space | KeyCode::ArrowLeft
                            | KeyCode::ArrowRight | KeyCode::ArrowUp | KeyCode::ArrowDown
                            | KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4
                            | KeyCode::Digit5 | KeyCode::Digit6 | KeyCode::Digit7 | KeyCode::Digit8
                            | KeyCode::Digit9 | KeyCode::Digit0
                            | KeyCode::Equal | KeyCode::Minus | KeyCode::NumpadAdd | KeyCode::NumpadSubtract))
                    {
                        return;
                    }
                    match physical_key {
                        PhysicalKey::Code(KeyCode::Tab) if is_pressed && !show_menu => {
                            state.minimap.visible = !state.minimap.visible;
                        }
                        PhysicalKey::Code(KeyCode::KeyI) if is_pressed && !show_menu => {
                            state.toggle_inventory();
                            if state.player.inventory_open {
                                input_state.show_crafting = false;
                            }
                            input_state.mouse_left = false;
                            input_state.mouse_right = false;
                        }
                        PhysicalKey::Code(KeyCode::KeyA)
                        | PhysicalKey::Code(KeyCode::ArrowLeft) => {
                            if show_menu
                                && is_pressed
                                && matches!(physical_key, PhysicalKey::Code(KeyCode::ArrowLeft))
                            {
                                let action = menu.move_left();
                                state.audio.play(SoundId::MenuTick);
                                if apply_menu_action(&mut state, &mut menu, &mut show_menu, action) {
                                    elwt.exit();
                                }
                            } else if !show_menu {
                                input_state.left = is_pressed;
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyD)
                        | PhysicalKey::Code(KeyCode::ArrowRight) => {
                            if show_menu
                                && is_pressed
                                && matches!(physical_key, PhysicalKey::Code(KeyCode::ArrowRight))
                            {
                                let action = menu.move_right();
                                state.audio.play(SoundId::MenuTick);
                                if apply_menu_action(&mut state, &mut menu, &mut show_menu, action) {
                                    elwt.exit();
                                }
                            } else if !show_menu {
                                input_state.right = is_pressed;
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyW)
                        | PhysicalKey::Code(KeyCode::Space)
                        | PhysicalKey::Code(KeyCode::ArrowUp) => {
                            if show_menu && is_pressed && matches!(physical_key, PhysicalKey::Code(KeyCode::ArrowUp)) {
                                menu.move_up();
                                state.audio.play(SoundId::MenuTick);
                            } else if !show_menu {
                                input_state.jump = is_pressed;
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyS)
                        | PhysicalKey::Code(KeyCode::ArrowDown) => {
                            if show_menu && is_pressed && matches!(physical_key, PhysicalKey::Code(KeyCode::ArrowDown)) {
                                menu.move_down();
                                state.audio.play(SoundId::MenuTick);
                            } else if !show_menu {
                                input_state.down = is_pressed;
                                if is_pressed && !repeat && matches!(physical_key, PhysicalKey::Code(KeyCode::KeyS)) && state.active_dialogue_npc.is_some() {
                                    input_state.dialogue_action_requested = Some(DialogueAction::ToggleShop);
                                }
                            }
                        }
                        PhysicalKey::Code(KeyCode::Escape) if is_pressed => {
                            if show_menu {
                                let action=menu.go_back();
                                if apply_menu_action(&mut state,&mut menu,&mut show_menu,action) { elwt.exit(); }
                                if !show_menu { camera.position=state.player.body.position; input_state=InputState::default(); }
                            } else if state.close_pillar4_panels() {
                                input_state.mouse_left = false;
                                input_state.mouse_right = false;
                            } else {
                                menu.in_game = true;
                                menu.navigate_to(terraria_core::menu_ui::MenuScreen::PauseMenu);
                                input_state = InputState::default();
                                show_menu = true;
                                tracing::info!("Pause menu opened");
                                state.audio.play(SoundId::MenuOpen);
                            }
                        }
                        PhysicalKey::Code(KeyCode::Backspace) if is_pressed && show_menu => {
                            menu.handle_text_char(None);
                        }
                        PhysicalKey::Code(KeyCode::Enter) if is_pressed && show_menu => {
                            let action = menu.activate_selected();
                            if apply_menu_action(&mut state, &mut menu, &mut show_menu, action) { elwt.exit(); }
                        if !show_menu { camera.position=state.player.body.position; input_state=InputState::default(); }
                        }

                        PhysicalKey::Code(KeyCode::Equal)
                        | PhysicalKey::Code(KeyCode::NumpadAdd) => {
                            input_state.zoom_in = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::Minus)
                        | PhysicalKey::Code(KeyCode::NumpadSubtract) => {
                            input_state.zoom_out = is_pressed;
                        }

                        // Hotbar Slot Select Keys (1..9, 0)
                        PhysicalKey::Code(KeyCode::Digit1) if is_pressed => {
                            state.player.inventory.select_slot(0)
                        }
                        PhysicalKey::Code(KeyCode::Digit2) if is_pressed => {
                            state.player.inventory.select_slot(1)
                        }
                        PhysicalKey::Code(KeyCode::Digit3) if is_pressed => {
                            state.player.inventory.select_slot(2)
                        }
                        PhysicalKey::Code(KeyCode::Digit4) if is_pressed => {
                            state.player.inventory.select_slot(3)
                        }
                        PhysicalKey::Code(KeyCode::Digit5) if is_pressed => {
                            state.player.inventory.select_slot(4)
                        }
                        PhysicalKey::Code(KeyCode::Digit6) if is_pressed => {
                            state.player.inventory.select_slot(5)
                        }
                        PhysicalKey::Code(KeyCode::Digit7) if is_pressed => {
                            state.player.inventory.select_slot(6)
                        }
                        PhysicalKey::Code(KeyCode::Digit8) if is_pressed => {
                            state.player.inventory.select_slot(7)
                        }
                        PhysicalKey::Code(KeyCode::Digit9) if is_pressed => {
                            state.player.inventory.select_slot(8)
                        }
                        PhysicalKey::Code(KeyCode::Digit0) if is_pressed => {
                            state.player.inventory.select_slot(9)
                        }

                        // Quick Grapple (KeyE)
                        PhysicalKey::Code(KeyCode::KeyE) if is_pressed => {
                            input_state.quick_grapple_requested = true;
                        }

                        // Crafting Menu Toggle / Old Man Curse (KeyC)
                        PhysicalKey::Code(KeyCode::KeyC) if is_pressed => {
                            let is_old_man_dialogue = state.active_dialogue_npc.is_some_and(|id| {
                                state.entities.npcs.iter().any(|n| n.id == id && n.active && n.npc_type.0 == 37)
                            });
                            if is_old_man_dialogue {
                                input_state.dialogue_action_requested = Some(DialogueAction::Curse);
                            } else {
                                input_state.show_crafting = !input_state.show_crafting;
                                if input_state.show_crafting {
                                    state.player.inventory_open = false;
                                    state.player.inventory_selection = None;
                                    input_state.crafting_offset = 0;
                                }
                                tracing::info!(
                                    "Crafting overlay toggled: {}",
                                    input_state.show_crafting
                                );
                            }
                        }

                        // Quick-Craft Active Recipe (Enter)
                        PhysicalKey::Code(KeyCode::Enter)
                            if is_pressed && input_state.show_crafting =>
                        {
                            input_state.craft_requested = true;
                        }

                        // Quick-Save Key (F5)
                        PhysicalKey::Code(KeyCode::F5) if is_pressed => {
                            let _ = state.quick_save();
                        }

                        // Debug Spawn Keys (gated behind --dev-tools) / Equipment Loadouts (F1-F3)
                        PhysicalKey::Code(KeyCode::F1) if is_pressed && dev_tools => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_green_slime(WorldPos::new(p.x() + 80.0, p.y() - 10.0));
                            tracing::info!("Debug spawned Green Slime (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F1) if is_pressed && !dev_tools && !show_menu => {
                            state.switch_equipment_loadout(0);
                        }
                        PhysicalKey::Code(KeyCode::F2) if is_pressed && dev_tools => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_blue_slime(WorldPos::new(p.x() + 80.0, p.y() - 10.0));
                            tracing::info!("Debug spawned Blue Slime (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F2) if is_pressed && !dev_tools && !show_menu => {
                            state.switch_equipment_loadout(1);
                        }
                        PhysicalKey::Code(KeyCode::F3) if is_pressed && dev_tools => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_zombie(WorldPos::new(p.x() + 100.0, p.y() - 20.0));
                            tracing::info!("Debug spawned Zombie (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F3) if is_pressed && !dev_tools && !show_menu => {
                            state.switch_equipment_loadout(2);
                        }
                        PhysicalKey::Code(KeyCode::F4) if is_pressed && dev_tools => {
                            state.is_daytime = !state.is_daytime;
                            tracing::info!("Toggled time: is_daytime = {}", state.is_daytime);
                        }
                        PhysicalKey::Code(KeyCode::F6) if is_pressed && dev_tools => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_demon_eye(WorldPos::new(p.x() + 120.0, p.y() - 80.0));
                            tracing::info!("Debug spawned Demon Eye (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F7) if is_pressed && dev_tools => {
                            let p = state.player.body.position.to_tile_pos();
                            let mut water = terraria_world::tile::Tile::EMPTY;
                            water.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
                            let mut lava = terraria_world::tile::Tile::EMPTY;
                            lava.set_liquid(terraria_core::prelude::LiquidType::Lava, 255);

                            state.world.set_tile(TilePos::new(p.x + 3, p.y - 1), water);
                            state.world.set_tile(TilePos::new(p.x + 3, p.y), lava);
                            state.liquid_sim.schedule_update(TilePos::new(p.x + 3, p.y - 1));
                            state.liquid_sim.schedule_update(TilePos::new(p.x + 3, p.y));
                            tracing::info!(
                                "Spawned Water + Lava test cascade at tile ({}, {})",
                                p.x + 3,
                                p.y
                            );
                        }

                        // Container Quick Commands
                        PhysicalKey::Code(KeyCode::KeyL) if is_pressed => {
                            input_state.loot_all_requested = true;
                        }
                        PhysicalKey::Code(KeyCode::KeyP) if is_pressed => {
                            input_state.deposit_all_requested = true;
                        }
                        PhysicalKey::Code(KeyCode::KeyR) if is_pressed => {
                            if state.open_chest_idx.is_some() {
                                input_state.quick_stack_requested = true;
                            } else if !repeat
                                && !show_menu
                                && state.player.hp > 0
                                && !state.player.inventory_open
                                && state.active_dialogue_npc.is_none()
                            {
                                state.try_quick_mount();
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyG) if is_pressed && !repeat && !show_menu => {
                            state.toggle_guide_lookup();
                        }
                        PhysicalKey::Code(KeyCode::KeyK) if is_pressed && !repeat && !show_menu => {
                            state.toggle_bestiary();
                        }
                        PhysicalKey::Code(KeyCode::KeyZ) if is_pressed && !repeat && !show_menu => {
                            state.toggle_journey_powers();
                        }
                        PhysicalKey::Code(KeyCode::KeyU) if is_pressed && !repeat && !show_menu => {
                            state.toggle_achievements();
                        }
                        PhysicalKey::Code(KeyCode::KeyM)
                            if is_pressed
                                && !repeat
                                && !show_menu
                                && state.player.hp > 0
                                && !state.player.inventory_open
                                && state.active_dialogue_npc.is_none() =>
                        {
                            state.toggle_mount();
                        }

                        // Debug Boss Summon Key (gated behind --dev-tools)
                        PhysicalKey::Code(KeyCode::F8) if is_pressed && dev_tools => {
                            state.is_daytime = false;
                            let p = state.player.body.position;
                            let boss_id = state
                                .entities
                                .spawn_eye_of_cthulhu(WorldPos::new(p.x() + 80.0, p.y() - 250.0));
                            state.audio.play(SoundId::Roar);
                            tracing::info!("Debug spawned Eye of Cthulhu (ID {:?})", boss_id);
                        }

                        // Housing Query Mode (KeyQ)
                        PhysicalKey::Code(KeyCode::KeyQ) if is_pressed => {
                            input_state.housing_query_toggle_requested = true;
                            tracing::info!("Toggled housing query mode");
                        }

                        // Quick Buff (KeyB), Quick Mana (KeyJ), Smart Cursor Toggle (Ctrl)
                        PhysicalKey::Code(KeyCode::KeyB) if is_pressed && !show_menu => {
                            input_state.quick_buff_requested = true;
                        }
                        PhysicalKey::Code(KeyCode::KeyJ) if is_pressed && !show_menu => {
                            input_state.quick_mana_requested = true;
                        }
                        PhysicalKey::Code(KeyCode::ControlLeft | KeyCode::ControlRight)
                            if is_pressed && !show_menu =>
                        {
                            state.smart_cursor_enabled = !state.smart_cursor_enabled;
                            if !state.smart_cursor_enabled {
                                state.smart_cursor_target = None;
                            }
                            state.audio.play(SoundId::MenuTick);
                        }

                        // Dialogue & Shop Controls
                        PhysicalKey::Code(KeyCode::KeyH) if is_pressed => {
                            if state.net_client.is_none() && state.active_dialogue_npc.is_some() {
                                input_state.dialogue_action_requested = Some(DialogueAction::Heal);
                            } else {
                                input_state.quick_heal_requested = true;
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyT) if is_pressed => {
                            if state.active_dialogue_npc.is_some() {
                                input_state.dialogue_action_requested = Some(DialogueAction::NextTip);
                            }
                        }

                        // Presses are handled above. Releasing Escape must never exit.
                        PhysicalKey::Code(KeyCode::Escape) => {}
                        _ => {}
                    }
                }

                WindowEvent::RedrawRequested => {
                    if menu.settings!=applied_settings {
                        state.audio.sfx_volume=menu.settings.sound_volume;
                        state.audio.music_volume=menu.settings.music_volume;
                        if menu.settings.vsync_enabled!=applied_settings.vsync_enabled {
                            renderer.config.present_mode=if menu.settings.vsync_enabled { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
                            renderer.resize(window.inner_size());
                        }
                        applied_settings=menu.settings.clone();
                    }
                    // 1. Process zoom input
                    if input_state.zoom_in {
                        camera.set_zoom(camera.zoom * 1.015);
                    }
                    if input_state.zoom_out {
                        camera.set_zoom(camera.zoom / 1.015);
                    }

                    // 2. Process horizontal movement axis
                    let move_axis = match (input_state.left, input_state.right) {
                        (true, false) => -1.0,
                        (false, true) => 1.0,
                        _ => 0.0,
                    };

                    let player_input = PlayerInput {
                        move_axis,
                        jump: input_state.jump,
                        down: input_state.down,
                    };

                    // 3. Step fixed 60 Hz physics simulation & obtain render alpha
                    let alpha = if (show_menu || map_view.is_some())
                        && state.net_server.is_none() && state.net_client.is_none()
                    {
                        game_time.pause_frame()
                    } else {
                        game_time.step_frame(|tick| {
                            state.tick(tick, &player_input, &mut input_state, &camera);
                        })
                    };
                    if let Some(notice) = state.network_notice.take() {
                        state.end_multiplayer();
                        map_view = None;
                        input_state = InputState::default();
                        menu.in_game = false;
                        menu.multiplayer_guest = false;
                        menu.navigate_to(terraria_core::menu_ui::MenuScreen::MainMenu);
                        menu.status_message = notice;
                        show_menu = true;
                    }

                    // 4. Sub-pixel render position interpolation
                    let interpolated_pos = state.player_interp.evaluate(alpha);

                    // 5. Camera smoothly centers on player
                    camera.position = WorldPos::new(
                        interpolated_pos.x() + PLAYER_WIDTH * 0.5,
                        interpolated_pos.y() + PLAYER_HEIGHT * 0.5,
                    );

                    // 6. Update shader animation time (shimmering metallic ores)
                    renderer.update_time(FIXED_DELTA_TIME);

                    // 7. Calculate cursor target for highlighting
                    let cursor_world = camera.screen_to_world(input_state.cursor_screen_pos);
                    let target_tx = (cursor_world.x() / TILE_SIZE).floor() as i32;
                    let target_ty = (cursor_world.y() / TILE_SIZE).floor() as i32;
                    let target_pos = TilePos::new(target_tx, target_ty);

                    let player_center = state.player.center();
                    let tile_center = Vec2::new(
                        (target_tx as f32 + 0.5) * TILE_SIZE,
                        (target_ty as f32 + 0.5) * TILE_SIZE,
                    );
                    let in_reach = (tile_center - player_center).length() <= 88.0;
                    let damage_pct = state
                        .tile_interaction
                        .damage_map
                        .get(&target_pos)
                        .copied()
                        .unwrap_or(0);

                    state.audio.master_volume = 1.0;
                    state.audio.sfx_volume = menu.settings.sound_volume.clamp(0.0, 1.0);
                    state.audio.music_volume = menu.settings.music_volume.clamp(0.0, 1.0);
                    state.audio.muted =
                        state.audio.sfx_volume <= 0.001 && state.audio.music_volume <= 0.001;
                    state.audio.sync_volumes();
                    let desired_music_id = if menu.in_game {
                        state.select_terraria_music_id()
                    } else {
                        6 // Title Classic
                    };
                    state.audio.play_music_id(desired_music_id);
                    state.audio.set_music_paused(show_menu && menu.in_game);

                    let dirty = Arc::get_mut(&mut renderer.asset_manager)
                        .is_some_and(|mgr| state.lazy_load_visible_retail_assets(mgr));
                    if dirty {
                        renderer.upload_current_atlas();
                    }

                    state.refresh_particle_render_cache();
                    let dialogue_info = state.town_dialogue_view();
                    let shop_items_vec = state.town_shop_view();
                    let housing_query = state.housing_query_view();

                    let (menu_title, menu_items) = menu.visible_items();
                    let crafting_page = (!show_menu && input_state.show_crafting && map_view.is_none())
                        .then(|| state.session_crafting_view(input_state.crafting_offset));
                    let screen_effect = if show_menu {
                        terraria_renderer::prelude::ScreenEffectState::none()
                    } else {
                        state.compute_active_screen_effect()
                    };
                    let guide_lookup_view = (!show_menu && map_view.is_none() && state.guide_lookup_open)
                        .then(|| state.build_guide_lookup_view());
                    let bestiary_browser_view = (!show_menu && map_view.is_none() && state.bestiary_open)
                        .then(|| state.build_bestiary_browser_view());
                    let achievements_panel_view = (!show_menu
                        && map_view.is_none()
                        && (state.show_achievements || state.show_emote_wheel))
                    .then(|| state.build_achievements_panel_view());
                    let info_hud = (!show_menu && map_view.is_none())
                        .then(|| state.build_info_hud_readout())
                        .flatten();
                    let map_pins = map_view.as_ref().map(|view| {
                        let mut pins = state.build_map_overlay_pins();
                        pins.hovered_pylon =
                            terraria_renderer::prelude::hit_test_map_pylon_with_view(
                                input_state.cursor_screen_pos,
                                view,
                                camera.viewport_size,
                                &pins,
                            );
                        pins
                    });
                    let render_options = WorldRenderOptions {
                        light_map: Some(&state.light_map),
                        entities: Some(&state.entities),
                        cursor_highlight: if show_menu || (state.net_client.is_some() && !state.guest_has_terrain()) {
                            None
                        } else {
                            Some((target_pos, in_reach, if state.net_client.is_some() { 0 } else { damage_pct }))
                        },
                        show_hud: !show_menu && map_view.is_none(),
                        respawn_ticks: state.respawn_time_for_hud(),
                        fishing_line: if show_menu { None } else { state.fishing_line() },
                        menu_frontend: !menu.in_game,
                        ui_scale: menu.settings.ui_scale,
                        parallax_enabled: menu.settings.parallax_enabled,
                        minimap: Some(&state.minimap),
                        map_view: map_view.as_ref(),
                        remote_players: Some(&state.remote_players),
                        surface_layer: state.entities.world_surface,
                        forest_background: state.current_biome == BiomeType::Forest && state.is_daytime,
                        journey_difficulty: if show_menu { None } else { state.journey_difficulty_view() },
                        show_crafting: crafting_page.is_some(),
                        crafting_page: crafting_page.as_ref(),
                        open_chest: if !show_menu && state.open_chest_idx.is_some() {
                            Some(&state.chest_items_cache[..])
                        } else {
                            None
                        },
                        active_npc_dialogue: if show_menu {
                            None
                        } else {
                            dialogue_info
                                .as_ref()
                                .map(|(n, m, s, h, t)| (*n, m.as_str(), *s, *h, *t))
                        },
                        shop_items: if show_menu { None } else { shop_items_vec.as_deref() },
                        offers_reforge: !show_menu && state.town_offers_reforge(),
                        reforge: if show_menu { None } else { state.town_reforge_view() },
                        housing_query: if show_menu { None } else { housing_query },
                        ambient_tint: state.current_biome.ambient_tint(),
                        is_daytime: state.is_daytime,
                        time_of_day: state.world_header.game_time as f32,
                        slime_rain: state.world_header.slime_rain_time > 0.0,
                        combat_text: if show_menu {
                            None
                        } else {
                            Some(state.combat_text.entries())
                        },
                        particles: if show_menu {
                            None
                        } else {
                            Some(state.active_particles_slice())
                        },
                        announcements: if show_menu {
                            None
                        } else {
                            Some(state.announcements.lines())
                        },
                        smart_cursor_target: if show_menu {
                            None
                        } else {
                            state.smart_cursor_target
                        },
                        echo_sight: !show_menu
                            && state.player.inventory.has_accessory(ItemId(5324)),
                        breath_ratio: if show_menu {
                            None
                        } else {
                            Some((
                                state.player.breath_state.breath,
                                state.player.breath_state.breath_max,
                            ))
                        },
                        menu_view: if show_menu {
                            Some((menu_title, &menu_items, menu.selected_idx, menu.status_message.as_str()))
                        } else if state.net_client.is_some() && !state.guest_has_terrain() {
                            Some(("JOINING WORLD", &[], 0, "Receiving terrain"))
                        } else {
                            None
                        },
                        screen_effect,
                        screen_effect_time: state.screen_effect_time,
                        guide_lookup: guide_lookup_view.as_ref(),
                        bestiary_browser: bestiary_browser_view.as_ref(),
                        journey_powers: (!show_menu && map_view.is_none())
                            .then_some(&state.journey_powers),
                        show_journey_powers: !show_menu
                            && map_view.is_none()
                            && state.show_journey_powers,
                        achievements_ui: achievements_panel_view.as_ref(),
                        achievement_toast: if show_menu {
                            None
                        } else {
                            state.achievements.active_toast()
                        },
                        map_pins: map_pins.as_ref(),
                        info_hud: info_hud.as_ref(),
                        weather_visuals: state.build_weather_visual_state(),
                        boss_health_bar: if show_menu {
                            None
                        } else {
                            state.build_boss_health_bar_view()
                        },
                        invasion_banner: if show_menu {
                            None
                        } else {
                            state.build_invasion_banner_view()
                        },
                        active_mining_tile: if show_menu {
                            None
                        } else {
                            state.active_mining_crack_progress()
                        },
                        npc_happiness_button: !show_menu && dialogue_info.is_some(),
                        ..Default::default()
                    };

                    // 8. Render complete scene
                    match renderer.render(
                        &state.world,
                        &state.tile_registry,
                        &camera,
                        &state.player,
                        interpolated_pos,
                        &render_options,
                    ) {
                        Ok(_) => {
                            if is_benchmark_windowed {
                                thread_local! {
                                    static WIN_BENCH: std::cell::RefCell<(u32, Option<std::time::Instant>, Vec<f64>)> =
                                        const { std::cell::RefCell::new((0, None, Vec::new())) };
                                }
                                WIN_BENCH.with(|cell| {
                                    let mut b = cell.borrow_mut();
                                    let now = std::time::Instant::now();
                                    if let Some(prev) = b.1 {
                                        let dt_ms = now.duration_since(prev).as_secs_f64() * 1000.0;
                                        b.0 += 1;
                                        if b.0 > 30 {
                                            b.2.push(dt_ms);
                                        }
                                    }
                                    b.1 = Some(now);
                                    if b.2.len() >= 1000 {
                                        let peak_60f_fps = b.2
                                            .windows(60)
                                            .map(|w| 60_000.0 / w.iter().sum::<f64>())
                                            .fold(0.0f64, f64::max);
                                        let mut sorted = b.2.clone();
                                        sorted.sort_by(|a, bb| a.total_cmp(bb));
                                        let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
                                        let p50 = sorted[sorted.len() / 2];
                                        let p95 = sorted[(sorted.len() * 95) / 100];
                                        let p99 = sorted[(sorted.len() * 99) / 100];
                                        println!(
                                            "WINDOWED PRESENT BENCHMARK (1000 presented frames, 30 warmup, {}x{}, world='{}' source='{}' {}x{} seed='{}', standalone_assets={}, PresentMode={:?}, includes sim+render+surface.present): mean={:.4}ms p50={:.4}ms p95={:.4}ms p99={:.4}ms avg_fps={:.1} peak_60f_fps={:.1}",
                                            window.inner_size().width,
                                            window.inner_size().height,
                                            state.world_header.world_name,
                                            state.loaded_world_path.as_deref().unwrap_or("generated/in-memory"),
                                            state.world.width_tiles,
                                            state.world.height_tiles,
                                            state.world_header.world_seed,
                                            force_standalone_assets,
                                            renderer.config.present_mode,
                                            mean,
                                            p50,
                                            p95,
                                            p99,
                                            1000.0 / mean,
                                            peak_60f_fps
                                        );
                                        elwt.exit();
                                    }
                                });
                            }
                        }
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            renderer.resize(window.inner_size());
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            tracing::error!("WGPU out of memory!");
                            elwt.exit();
                        }
                        Err(e) => {
                            tracing::warn!("Render error: {:?}", e);
                        }
                    }
                }

                _ => {}
            },

            Event::AboutToWait => {
                window.request_redraw();
            }

            _ => {}
        }
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_inspect_npcs() {
        let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
        for name in &[
            "NPC_1",
            "NPC_2",
            "NPC_3",
            "NPC_4",
            "NPC_5",
            "NPC_10",
            "NPC_11",
            "NPC_12",
            "NPC_17",
            "NPC_18",
            "NPC_19",
            "NPC_21",
            "NPC_22",
            "NPC_31",
            "NPC_32",
            "NPC_34",
            "NPC_35",
            "NPC_36",
            "NPC_37",
            "NPC_38",
            "NPC_49",
            "NPC_68",
            "Arm_Bone",
            "Wall_1",
            "Wall_2",
            "Wall_4",
            "Wall_7",
            "Tiles_0",
            "Tiles_1",
            "Tiles_2",
            "Tiles_3",
            "Tiles_4",
            "Tiles_5",
            "Tiles_10",
            "Tiles_11",
            "Tiles_14",
            "Tiles_15",
            "Tiles_16",
            "Tiles_18",
            "Tiles_19",
            "Tiles_21",
            "Tiles_28",
            "Tiles_41",
            "Tiles_48",
            "Heart",
            "Heart2",
            "Mana",
            "Chain",
            "Armor_Head_1",
            "Armor_Head_2",
            "Armor_Head_3",
            "Armor_Head_4",
            "Armor_Head_5",
            "Armor_Head_10",
            "Armor_Body_1",
            "Armor_Body_2",
            "Armor_Body_3",
            "Armor_Body_4",
            "Armor_Body_5",
            "Armor_Body_10",
            "Armor_Legs_1",
            "Armor_Legs_2",
            "Armor_Legs_3",
            "Armor_Legs_4",
            "Armor_Legs_5",
            "Armor_Legs_10",
        ] {
            let path = format!(
                r"{}\Desktop\Terraria\Content\Images\{}.xnb",
                user_profile, name
            );
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(tex) = terraria_asset_loader::prelude::XnbReader::read_texture(&bytes) {
                    println!("{}.xnb dimensions: {}x{}", name, tex.width, tex.height);
                    if name.starts_with("Wall_") {
                        // Check which 36x36 cells have 100% opaque 16x16 center at (+8, +8)
                        let mut full_cells = Vec::new();
                        for ry in 0..5 {
                            let mut row_str = String::new();
                            for rx in 0..13 {
                                let cx = rx * 36 + 8;
                                let cy = ry * 36 + 8;
                                let mut all_opaque = true;
                                for dy in 0..16 {
                                    for dx in 0..16 {
                                        let idx = ((cy + dy) * tex.width + (cx + dx)) as usize * 4;
                                        if tex.pixels[idx + 3] < 200 {
                                            all_opaque = false;
                                        }
                                    }
                                }
                                row_str.push(if all_opaque { '#' } else { '.' });
                            }
                            full_cells.push(row_str);
                        }
                        println!("  {} FULL 16x16 opaque at (+8,+8): {:?}", name, full_cells);
                    }
                    if *name == "Arm_Bone" {
                        // Check alpha along y=0..98 at x=13
                        let mut y_str = String::new();
                        for y in 0..tex.height {
                            let idx = (y * tex.width + 13) as usize * 4;
                            y_str.push(if tex.pixels[idx + 3] > 0 { '#' } else { '.' });
                        }
                        println!("  Arm_Bone vertical profile: {}", y_str);
                    }
                }
            }
        }
    }

    #[test]
    fn test_visual_bug_fixes_verification() {
        // 1. Verify essential asset coverage: Tiles 187, 185, 167, Wall 59 loaded into atlas
        let mut manager = AssetManager::new(None);
        let _ = manager.load_essential_assets();
        assert!(
            manager.get_tile_atlas_rect(187).is_some(),
            "Tiles_187 must be in atlas to prevent green/blue box fallback"
        );
        assert!(
            manager.get_tile_atlas_rect(185).is_some(),
            "Tiles_185 must be in atlas to prevent box fallback"
        );
        assert!(
            manager.get_tile_atlas_rect(167).is_some(),
            "Tiles_167 must be in atlas"
        );
        assert!(
            manager.get_wall_atlas_rect(59).is_some(),
            "Wall_59 must be in atlas"
        );

        // 2. Verify frame importance preservation
        assert!(
            terraria_world::tile_framing::is_frame_important(187),
            "Tile 187 must preserve saved frame"
        );
        assert!(
            terraria_world::tile_framing::is_frame_important(185),
            "Tile 185 must preserve saved frame"
        );
        assert!(
            terraria_world::tile_framing::is_frame_important(5),
            "Tile 5 (Trees) must preserve saved frame"
        );

        // 3. Verify player clothing layers (hands, pants, shoes) exist in atlas
        assert!(
            manager.atlas.get("Player_0_5").is_some(),
            "Hands layer in atlas"
        );
        assert!(
            manager.atlas.get("Player_0_7").is_some(),
            "Pants layer in atlas"
        );
        assert!(
            manager.atlas.get("Player_0_8").is_some(),
            "Shoes layer in atlas"
        );

        // 4. Verify tree tops canopy asset in atlas
        assert!(
            manager.atlas.get("Tree_Tops_0").is_some(),
            "Tree tops canopy in atlas"
        );
    }

    #[test]
    fn test_milestone3_interactive_sandbox_e2e() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        let rust_save_file = temp_dir.path().join("HorizonWorld_rust.wld");

        let initial_world = TerrariaWorld {
            header: WorldHeader {
                world_name: "HorizonWorld".to_string(),
                max_tiles_x: 100,
                max_tiles_y: 100,
                spawn_tile: TilePos::new(50, 50),
                ..Default::default()
            },
            map: WorldMap::new(100, 100),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        for x in 0..100 {
            for y in 50..100 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 0; // Dirt
                initial_world.map.set_tile(TilePos::new(x, y), t);
            }
        }

        terraria_world_format::WorldStorage::save_full_to_file(&orig_file, &initial_world)
            .expect("Should serialize initial test world");
        let orig_bytes = fs::read(&orig_file).unwrap();

        // 1. Initialize EngineState
        let mut state = EngineState::new(50, 50);
        state.world = Arc::new(initial_world.map);
        state.world_header = initial_world.header;
        state.original_world_path = Some(orig_file.to_string_lossy().to_string());
        state.save_world_path = rust_save_file.to_string_lossy().to_string();

        // 2. Verify starter items
        assert_eq!(state.player.inventory.slots[0].id.0, 3505); // Copper Pickaxe
        assert_eq!(state.player.inventory.slots[1].id.0, 3506); // Copper Axe
        assert_eq!(state.player.inventory.slots[7].id.0, 9); // Wood
        assert_eq!(state.player.inventory.slots[7].stack, 100);

        // 3. Walk around (horizontal movement)
        let mut input_state = InputState::default();
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        camera.position = state.player.body.position;
        let walk_input = PlayerInput {
            move_axis: 1.0,
            jump: false,
            down: false,
        };
        for tick in 0..10 {
            state.tick(tick, &walk_input, &mut input_state, &camera);
        }
        assert!(state.player.body.position.x() > 50.0 * TILE_SIZE);

        // 4. Select tool and mine a block
        state.player.inventory.select_slot(0); // Pickaxe
        let target_tile = TilePos::new(50, 50);
        assert!(state.world.get_tile(target_tile).unwrap().is_active());

        // Mine tile with 35 pickaxe power until broken (dirt hardness = 1.0 -> 100 hits)
        let mut drop_result = None;
        for _ in 0..3 {
            drop_result = state
                .tile_interaction
                .mine_tile(&state.world, target_tile, 35, 0);
        }
        assert!(
            drop_result.is_some(),
            "Dirt tile should break after 3 pickaxe hits (105 damage >= 100)"
        );
        let (drop_id, count) = drop_result.unwrap();
        assert_eq!(
            drop_id.0, 2,
            "Mining dirt should drop Dirt Block item (ID 2)"
        );
        assert!(
            !state.world.get_tile(target_tile).unwrap().is_active(),
            "Tile should now be empty"
        );

        // 5. Spawn dropped item and test magnetic collection
        let initial_dirt_count = state.player.inventory.count_item(drop_id);
        state.entities.spawn_dropped_item(
            Item::new(drop_id, count),
            WorldPos::new(
                target_tile.x as f32 * TILE_SIZE,
                target_tile.y as f32 * TILE_SIZE,
            ),
            Vec2::ZERO,
        );
        assert_eq!(state.entities.items.len(), 1);

        // Position player next to item and step physics beyond 30-tick pickup delay
        state.player.body.position = WorldPos::new(
            target_tile.x as f32 * TILE_SIZE,
            target_tile.y as f32 * TILE_SIZE - 20.0,
        );
        let idle_input = PlayerInput::default();
        for tick in 10..50 {
            state.tick(tick, &idle_input, &mut input_state, &camera);
        }
        assert_eq!(
            state.player.inventory.count_item(drop_id),
            initial_dirt_count + count
        );

        // 6. Place a block
        // Stand adjacent to target position so player body does not intersect placement tile
        state.player.body.position = WorldPos::new(48.0 * TILE_SIZE, 47.0 * TILE_SIZE);
        let place_pos = TilePos::new(50, 50);
        let can_place = TileInteractionManager::can_place_tile(
            &state.world,
            place_pos,
            TileId::STONE,
            state.player.body.position,
            state.player.body.size,
        );
        assert!(
            can_place,
            "Should be able to place block attached to adjacent ground"
        );
        TileInteractionManager::place_tile(&state.world, place_pos, TileId::STONE);
        assert!(state.world.get_tile(place_pos).unwrap().is_active());
        assert_eq!(
            state.world.get_tile(place_pos).unwrap().tile_id,
            TileId::STONE.0
        );

        // 7. Craft a basic item (Work Bench from 10 Wood)
        assert!(state.player.inventory.has_item(ItemId::new(9), 10));
        state.player.inventory.consume_item(ItemId::new(9), 10);
        state
            .player
            .inventory
            .add_item(Item::new(ItemId::new(36), 1), 9999);
        assert_eq!(state.player.inventory.count_item(ItemId::new(9)), 90); // 100 - 10 = 90 Wood
        assert!(
            state.player.inventory.has_item(ItemId::new(36), 1),
            "Player now owns crafted Work Bench"
        );

        // 8. Safe world saving
        let saved_path_str = state
            .save_progress()
            .expect("Saving progress should succeed");
        assert_eq!(saved_path_str, rust_save_file.to_string_lossy().to_string());

        // Assert original file remains 100% pristine and unmodified
        let final_orig_bytes = fs::read(&orig_file).unwrap();
        assert_eq!(
            orig_bytes, final_orig_bytes,
            "Original Terraria world file MUST NEVER be modified"
        );

        // 9. Reload progress from rust save file
        let reloaded = terraria_world_format::WorldStorage::load_full_from_file(&rust_save_file)
            .expect("Should reload rust save file");
        assert_eq!(reloaded.header.world_name, "HorizonWorld");
        let reloaded_tile = reloaded.map.get_tile(place_pos).unwrap();
        assert!(reloaded_tile.is_active());
        assert_eq!(
            reloaded_tile.tile_id,
            TileId::STONE.0,
            "Placed stone tile must persist across save/reload!"
        );
    }

    #[test]
    fn test_milestone4_combat_and_ai_e2e() {
        let mut state = EngineState::new(50, 50);
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        let mut input_state = InputState::default();
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        camera.position = state.player.body.position;

        // 1. Verify Starter Health & Mana
        assert_eq!(state.player.hp, 100);
        assert_eq!(state.player.max_hp, 100);
        assert_eq!(state.player.mana, 20);

        // 2. Spawn Green Slime and Zombie
        let player_p = state.player.body.position;
        let slime_id = state
            .entities
            .spawn_green_slime(WorldPos::new(player_p.x() + 24.0, player_p.y()));
        let zombie_id = state
            .entities
            .spawn_zombie(WorldPos::new(player_p.x() + 120.0, player_p.y()));

        assert_eq!(state.entities.npcs.len(), 2);
        let slime_initial_hp = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == slime_id)
            .unwrap()
            .hp;
        assert_eq!(slime_initial_hp, 14);

        // 3. Player attacks with Copper Broadsword (Slot 2)
        state.player.inventory.select_slot(2);
        assert_eq!(state.player.inventory.active_item().id.0, 3507); // Copper Broadsword

        // Trigger sword swing
        input_state.mouse_left = true;
        state.tick(1, &default_input, &mut input_state, &camera);

        // Verify weapon animation triggered
        assert!(state.player.item_animation_ticks > 0);

        // Verify Slime took combat damage from sword
        let slime = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == slime_id)
            .unwrap();
        assert!(
            slime.hp < 14,
            "Slime HP must decrease after sword hit, currently: {}",
            slime.hp
        );
        assert!(
            slime.body.velocity.x > 0.0,
            "Knockback must push slime away to the right"
        );
        assert!(
            slime.invulnerable_ticks > 0,
            "Slime must gain invulnerability ticks on hit"
        );

        // 4. Slay Slime and verify Loot Drops
        let (slime_pos, drops) = {
            let slime_mut = state
                .entities
                .npcs
                .iter_mut()
                .find(|n| n.id == slime_id)
                .unwrap();
            let dead = slime_mut.take_damage(20, Vec2::new(2.0, -2.0));
            assert!(dead);
            assert!(!slime_mut.active);
            (slime_mut.body.position, slime_mut.generate_drops(42))
        };
        for drop in drops {
            state
                .entities
                .spawn_dropped_item(drop, slime_pos, Vec2::new(0.0, -2.0));
        }

        // Verify drops are in world entities
        assert!(
            state.entities.items.iter().any(|i| i.item.id.0 == 23),
            "Gel must drop from slime"
        );
        assert!(
            state.entities.items.iter().any(|i| i.item.id.0 == 71),
            "Coins must drop from slime"
        );

        // 5. Enemy Contact Damage to Player
        let zombie_mut = state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.id == zombie_id)
            .unwrap();
        // Move zombie right on top of player
        zombie_mut.body.position = state.player.body.position;

        input_state.mouse_left = false;
        state.player.immune_time_ticks = 0;
        state.tick(2, &default_input, &mut input_state, &camera);

        assert!(
            state.player.hp < 100,
            "Player must take contact damage from zombie, currently: {}",
            state.player.hp
        );
        assert_eq!(
            state.player.immune_time_ticks, 40,
            "Player must gain invulnerability frames"
        );
        assert!(
            state.player.body.velocity.length() > 0.1,
            "Player must receive knockback impulse"
        );
    }

    #[test]
    fn test_milestone5_ranged_combat_and_liquids_e2e() {
        let mut state = EngineState::new(50, 50);
        let default_input = PlayerInput {
            move_axis: 0.0,
            jump: false,
            down: false,
        };
        let mut input_state = InputState::default();
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        camera.position = state.player.body.position;

        // 1. Bow & Arrow Ranged Combat
        // Starter inventory has Wooden Bow at slot 3 and Arrows at slot 4
        state.player.inventory.select_slot(3);
        assert_eq!(state.player.inventory.active_item().id.0, 39); // Wooden Bow
        let initial_arrow_count = state.player.inventory.count_item(ItemId::new(40));
        assert!(initial_arrow_count >= 50);

        // Point cursor to the right
        input_state.cursor_screen_pos = Vec2::new(1000.0, 450.0);
        input_state.mouse_left = true;
        input_state.mine_cooldown = 0;

        state.tick(1, &default_input, &mut input_state, &camera);

        // Arrow should be consumed and projectile spawned
        let new_arrow_count = state.player.inventory.count_item(ItemId::new(40));
        assert_eq!(new_arrow_count, initial_arrow_count - 1);
        assert_eq!(state.entities.projectiles.len(), 1);
        let arrow_proj = &state.entities.projectiles[0];
        assert_eq!(arrow_proj.proj_type.0, 1); // Arrow projectile
        assert!(arrow_proj.body.velocity.x > 0.0);

        // 2. Shuriken Ranged Combat
        state.player.inventory.select_slot(5);
        assert_eq!(state.player.inventory.active_item().id.0, 42); // Shuriken
        let initial_shuriken_count = state.player.inventory.count_item(ItemId::new(42));
        assert!(initial_shuriken_count >= 30);

        input_state.mine_cooldown = 0;
        state.tick(2, &default_input, &mut input_state, &camera);

        let new_shuriken_count = state.player.inventory.count_item(ItemId::new(42));
        assert_eq!(new_shuriken_count, initial_shuriken_count - 1);
        assert_eq!(state.entities.projectiles.len(), 2);
        let shuriken_proj = &state.entities.projectiles[1];
        assert_eq!(shuriken_proj.proj_type.0, 3); // Shuriken projectile
        assert_eq!(shuriken_proj.penetrations, 4);

        // 3. Demon Eye Spawning and Projectile Collision
        let player_p = state.player.body.position;
        let eye_id = state
            .entities
            .spawn_demon_eye(WorldPos::new(player_p.x() + 80.0, player_p.y() - 30.0));
        assert!(state.entities.npcs.iter().any(|n| n.id == eye_id));

        // Place arrow right on the Demon Eye
        state.entities.projectiles[0].body.position =
            WorldPos::new(player_p.x() + 80.0, player_p.y() - 30.0);
        input_state.mouse_left = false;

        let initial_eye_hp = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == eye_id)
            .unwrap()
            .hp;
        assert_eq!(initial_eye_hp, 60);

        state.tick(3, &default_input, &mut input_state, &camera);

        let damaged_eye = state.entities.npcs.iter().find(|n| n.id == eye_id).unwrap();
        assert!(
            damaged_eye.hp < 60,
            "Demon Eye HP must decrease after arrow impact, current: {}",
            damaged_eye.hp
        );
        assert!(
            damaged_eye.body.velocity.x > 0.0,
            "Demon Eye should receive knockback from arrow"
        );
        assert!(
            !state
                .entities
                .projectiles
                .iter()
                .any(|p| p.proj_type.0 == 1 && p.active),
            "Arrow should be consumed/removed from active projectiles after hit"
        );

        // 4. Liquid Simulation & Reactions (Water + Lava -> Obsidian)
        let sim_x = 30;
        let sim_y = 30;
        let mut water_tile = terraria_world::tile::Tile::EMPTY;
        water_tile.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
        let mut lava_tile = terraria_world::tile::Tile::EMPTY;
        lava_tile.set_liquid(terraria_core::prelude::LiquidType::Lava, 255);

        state.world.set_tile(TilePos::new(sim_x, sim_y), water_tile);
        state
            .world
            .set_tile(TilePos::new(sim_x, sim_y + 1), lava_tile);
        state.liquid_sim.schedule_update(TilePos::new(sim_x, sim_y));
        state
            .liquid_sim
            .schedule_update(TilePos::new(sim_x, sim_y + 1));

        // Step liquid simulation
        state.liquid_sim.step(&state.world);

        // Verify Obsidian (Tile ID 56) reaction formed
        let reacted_tile = state
            .world
            .get_tile(TilePos::new(sim_x, sim_y + 1))
            .unwrap();
        assert!(
            reacted_tile.is_active() && reacted_tile.tile_id == 56,
            "Water contacting Lava must form Obsidian (Tile ID 56)"
        );

        // 5. Player Liquid Contact Mechanics (Water drag and buoyancy)
        let p_tile = state.player.body.position.to_tile_pos();
        let mut water_contact_tile = terraria_world::tile::Tile::EMPTY;
        water_contact_tile.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
        state.world.set_tile(p_tile, water_contact_tile);

        state.tick(4, &default_input, &mut input_state, &camera);

        assert_eq!(
            state.player.body.gravity, 0.15,
            "Player gravity in water should be 0.15 (buoyancy)"
        );

        // 6. Nearby Crafting Station Detection
        let bench_pos = TilePos::new(p_tile.x + 1, p_tile.y);
        let mut bench_tile = terraria_world::tile::Tile::EMPTY;
        bench_tile.set_active(true);
        bench_tile.tile_id = 18; // Work Bench
        state.world.set_tile(bench_pos, bench_tile);

        let stations = terraria_crafting::prelude::RecipeRegistry::detect_nearby_stations(
            &state.world,
            state.player.body.position,
        );
        assert!(
            stations.contains(&TileId::new(18)),
            "Work Bench must be detected within player range"
        );

        let available_bench_recipes = state
            .crafting_registry
            .available_recipes(&state.player.inventory, &stations);
        assert!(
            available_bench_recipes.iter().any(|r| r.result.id.0 == 39),
            "Wooden Bow recipe must be available at Work Bench with wood in inventory"
        );
    }

    #[test]
    fn test_milestone6_boss_equipment_and_storage_e2e() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        let rust_save_file = temp_dir.path().join("HorizonWorld_rust.wld");

        let initial_world = TerrariaWorld {
            header: WorldHeader {
                world_name: "HorizonBossWorld".to_string(),
                max_tiles_x: 100,
                max_tiles_y: 100,
                spawn_tile: TilePos::new(50, 50),
                ..Default::default()
            },
            map: WorldMap::new(100, 100),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        for x in 0..100 {
            for y in 50..100 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 0; // Dirt
                initial_world.map.set_tile(TilePos::new(x, y), t);
            }
        }

        terraria_world_format::WorldStorage::save_full_to_file(&orig_file, &initial_world)
            .expect("Should serialize initial test world");

        let mut state = EngineState::new(50, 50);
        state.world = Arc::new(initial_world.map);
        state.world_header = initial_world.header;
        state.original_world_path = Some(orig_file.to_string_lossy().to_string());
        state.save_world_path = rust_save_file.to_string_lossy().to_string();

        let default_input = PlayerInput::default();
        let mut input_state = InputState::default();
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        camera.position = state.player.body.position;

        // 1. Armor Defense & Set Bonus Verification
        // Full Iron Armor: Helmet(2) + Chainmail(3) + Greaves(2) = 7 + Set Bonus(2) = 9
        assert_eq!(
            state.player.inventory.total_defense(),
            9,
            "Full Iron Armor must grant 7 base + 2 set bonus = 9 total defense"
        );
        assert!(state.player.inventory.has_accessory(ItemId::new(54))); // Hermes Boots
        assert!(state.player.inventory.has_accessory(ItemId::new(53))); // Cloud in a Bottle
        assert!(state.player.inventory.has_accessory(ItemId::new(49))); // Band of Regeneration

        // 2. Contact Combat with Defense Reduction
        let zombie_id = state.entities.spawn_zombie(WorldPos::new(
            state.player.body.position.x(),
            state.player.body.position.y(),
        ));
        state.player.hp = 100;
        state.player.immune_time_ticks = 0;
        state.tick(1, &default_input, &mut input_state, &camera);

        // Zombie damage 14 - (9 def * 0.5) = 14 - 4.5 = 9.5 -> 9 damage taken
        assert_eq!(
            state.player.hp, 91,
            "Player with 9 defense should take 9 damage from 14-dmg Zombie (100 - 9 = 91)"
        );

        // Remove zombie
        state.entities.npcs.retain(|n| n.id != zombie_id);

        // 3. Band of Regeneration (+1 HP after 60 ticks)
        state.tick(60, &default_input, &mut input_state, &camera);
        assert_eq!(
            state.player.hp, 92,
            "Band of Regeneration must restore 1 HP at tick 60"
        );

        // 4. Hermes Boots Sprint Acceleration
        // Place player firmly on ground (ground is at tile y=50, top of ground is 50.0 * 16.0 = 800.0)
        state.player.body.position = WorldPos::new(50.0 * TILE_SIZE, 50.0 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.tick(61, &default_input, &mut input_state, &camera);
        assert!(state.player.body.on_ground, "Player must be on ground");

        let sprint_input = PlayerInput {
            move_axis: 1.0,
            jump: false,
            down: false,
        };
        for t in 62..130 {
            state.tick(t, &sprint_input, &mut input_state, &camera);
        }
        assert!(
            state.hermes_run_ticks >= 60,
            "Hermes run ticks should reach >= 60 after continuous movement"
        );
        assert_eq!(
            state.player.body.velocity.x, 5.8,
            "Hermes Boots should accelerate player to 5.8 sprint speed"
        );

        // 5. Cloud in a Bottle Double Jump
        // Jump once to leave ground
        let jump_input = PlayerInput {
            move_axis: 0.0,
            jump: true,
            down: false,
        };
        state.tick(131, &jump_input, &mut input_state, &camera);
        assert!(!state.player.body.on_ground, "Player jumped into the air");

        // Release jump button mid-air
        state.tick(132, &default_input, &mut input_state, &camera);
        assert!(state.player.jump_released, "Jump key released");

        // Press jump again mid-air for Cloud in a Bottle double jump
        state.tick(133, &jump_input, &mut input_state, &camera);
        assert!(
            state.player.body.velocity.y <= -5.4,
            "Cloud in a Bottle should apply upward vertical impulse, got {}",
            state.player.body.velocity.y
        );
        assert!(!state.double_jump_available, "Double jump consumed");

        // 6. Suspicious Looking Eye Boss Summoning
        // Cannot summon during day
        state.is_daytime = true;
        state.player.inventory.select_slot(9); // Suspicious Looking Eye
        assert_eq!(state.player.inventory.active_item().id.0, 43);
        input_state.mouse_right = true;
        input_state.place_cooldown = 0;
        state.tick(134, &default_input, &mut input_state, &camera);
        assert!(
            !state.entities.npcs.iter().any(|n| n.npc_type.0 == 4),
            "Cannot summon Eye of Cthulhu during daytime"
        );

        // Nighttime summoning
        state.is_daytime = false;
        input_state.place_cooldown = 0;
        state.tick(135, &default_input, &mut input_state, &camera);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type.0 == 4 && n.active),
            "Eye of Cthulhu must be summoned at night"
        );
        assert_eq!(
            state.player.inventory.count_item(ItemId::new(43)),
            1,
            "Suspicious Looking Eye must be consumed"
        );

        // 7. Eye of Cthulhu Phases & Minion Spawning
        let eoc = state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type.0 == 4)
            .unwrap();
        assert_eq!(eoc.hp, 2800);
        assert_eq!(eoc.defense, 12);
        assert_eq!(eoc.damage, 15);
        assert!(eoc.boss, "Eye of Cthulhu must be flagged as boss");

        // Trigger Phase 2 transformation by reducing HP below 50%
        eoc.take_damage(1500, Vec2::ZERO);
        assert_eq!(eoc.hp, 1300);

        // Step simulation for boss AI
        input_state.mouse_right = false;
        state.tick(136, &default_input, &mut input_state, &camera);

        let eoc_p2 = state
            .entities
            .npcs
            .iter()
            .find(|n| n.npc_type.0 == 4)
            .unwrap();
        assert_eq!(eoc_p2.defense, 0, "Eye of Cthulhu Phase 2 has 0 defense");
        assert_eq!(eoc_p2.damage, 23, "Eye of Cthulhu Phase 2 has 23 damage");

        // 8. Chest Placement, Loot All, Deposit All, and Quick Stack
        state.player.body.position = WorldPos::new(50.0 * TILE_SIZE, 50.0 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        let chest_tile_pos = TilePos::new(52, 49);
        state.chests.push(terraria_world_format::Chest {
            x: chest_tile_pos.x,
            y: chest_tile_pos.y,
            name: "Test Chest".to_string(),
            items: [terraria_world_format::ChestItem::EMPTY; 40].to_vec(),
        });
        let mut chest_tile = Tile::EMPTY;
        chest_tile.set_active(true);
        chest_tile.set_type(TileId::new(21));
        state.world.set_tile(chest_tile_pos, chest_tile);

        // Open chest
        state.open_chest_idx = Some(0);
        state.chest_items_cache[0] = Item::new(ItemId::new(56), 40); // 40 Demonite Ore in chest
        state.chest_items_cache[1] = Item::new(ItemId::new(47), 25); // 25 Unholy Arrows in chest
        state.sync_open_chest_to_state();

        // Test Loot All
        input_state.loot_all_requested = true;
        state.tick(137, &default_input, &mut input_state, &camera);
        assert_eq!(
            state.player.inventory.count_item(ItemId::new(56)),
            40,
            "Player should have looted 40 Demonite Ore from chest"
        );
        assert_eq!(
            state.chest_items_cache[0],
            Item::EMPTY,
            "Chest slot 0 should now be empty"
        );

        // Test Deposit All
        input_state.deposit_all_requested = true;
        state.tick(138, &default_input, &mut input_state, &camera);
        assert!(
            state
                .chest_items_cache
                .iter()
                .any(|i| i.id.0 == 56 && i.stack > 0),
            "Demonite Ore should have been deposited back into chest"
        );

        // 9. Safe World Save and Persistence
        let save_res = state.save_progress();
        assert!(save_res.is_ok(), "Safe world saving should succeed");
        let reloaded = terraria_world_format::WorldStorage::load_full_from_file(&rust_save_file)
            .expect("Should reload world from rust save");
        assert_eq!(
            reloaded.chests.len(),
            1,
            "Persisted world must contain 1 chest"
        );
        assert_eq!(reloaded.chests[0].x, chest_tile_pos.x);
        assert_eq!(reloaded.chests[0].y, chest_tile_pos.y);
    }

    #[test]
    fn test_milestone7_underground_and_grapple_e2e() {
        let mut state = EngineState::new(50, 50);
        let mut input_state = InputState::default();
        let default_input = PlayerInput::default();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));

        // 1. Grappling Hook Launch, Latch, Pull & Suspension
        // Create a solid ceiling block 12 tiles above player
        let ceiling_tx = 50;
        let ceiling_ty = 36; // 14 tiles (224 px) above player
        let mut ceil_tile = Tile::EMPTY;
        ceil_tile.set_active(true);
        ceil_tile.set_type(TileId(1)); // Stone
        state
            .world
            .set_tile(TilePos::new(ceiling_tx, ceiling_ty), ceil_tile);

        let initial_player_y = state.player.body.position.y();

        // Fire grappling hook towards ceiling
        let hook_id = state.entities.spawn_grappling_hook(
            EntityId(0),
            state.player.body.position,
            Vec2::new(0.0, -1.0),
            terraria_core::prelude::ProjectileId::HOOK,
        );
        assert_eq!(state.entities.projectiles.len(), 1);
        assert_eq!(hook_id.0, 1);

        // Advance simulation ticks for hook flight and latching (224 px at speed 11.5 = ~20 ticks)
        for t in 0..25 {
            state.tick(200 + t, &default_input, &mut input_state, &camera);
        }

        let latched = state.entities.get_latched_hooks(EntityId(0));
        assert_eq!(
            latched.len(),
            1,
            "Grappling hook must be latched to ceiling block"
        );
        assert!(
            matches!(
                latched[0].hook_state,
                terraria_entities::projectile::HookState::Latched { .. }
            ),
            "Hook state must be Latched"
        );

        // Advance ticks while latched to verify pulling player upward
        for t in 0..15 {
            state.tick(230 + t, &default_input, &mut input_state, &camera);
        }

        assert!(
            state.player.is_grappled,
            "Player state must indicate is_grappled"
        );
        assert!(
            state.player.body.position.y() < initial_player_y - 40.0,
            "Player must have been pulled upward toward ceiling by hook"
        );
        assert_eq!(
            state.player.body.gravity, 0.0,
            "Player gravity must be 0 while grappled"
        );

        // Test Jump releases grapple and grants vertical jump impulse
        let jump_input = PlayerInput::jump_only();
        state.tick(240, &jump_input, &mut input_state, &camera);
        assert!(
            !state.player.is_grappled,
            "Jumping must release grappling hook"
        );
        assert_eq!(
            state.entities.get_latched_hooks(EntityId(0)).len(),
            0,
            "No hooks should be latched after jump release"
        );
        assert!(
            state.player.body.velocity.y < 0.0,
            "Jump release must impart upward velocity"
        );

        // 2. Pickaxe Power Restrictions: Copper (35%) vs Gold Pickaxe (55%) on Gold Ore (Tile 8)
        let gold_ore_tx = 50;
        let gold_ore_ty = 51;
        let gold_pos = TilePos::new(gold_ore_tx, gold_ore_ty);
        let mut gold_ore_tile = Tile::EMPTY;
        gold_ore_tile.set_active(true);
        gold_ore_tile.set_type(TileId(8)); // Gold Ore
        state.world.set_tile(gold_pos, gold_ore_tile);

        // Strike with the Copper Pickaxe (35 power), below the 45 power required.
        let fail_mine = state
            .tile_interaction
            .mine_tile(&state.world, gold_pos, 35, 0);
        assert_eq!(fail_mine, None);
        assert!(
            state.world.get_tile(gold_pos).unwrap().is_active(),
            "Copper Pickaxe cannot break Gold Ore"
        );

        // Strike with Gold Pickaxe (Item 3521, power 55) -> Should SUCCEED
        let mut broke = false;
        for _ in 0..6 {
            if let Some((drop_id, _)) =
                state
                    .tile_interaction
                    .mine_tile(&state.world, gold_pos, 55, 0)
            {
                assert_eq!(drop_id.0, 13, "Must drop Gold Ore item (ID 13)");
                broke = true;
                break;
            }
        }
        assert!(
            broke,
            "Gold Pickaxe (55% power) must be able to mine Gold Ore"
        );
        assert!(!state.world.get_tile(gold_pos).unwrap().is_active());

        // 3. Underground Enemy Spawning & Giant Worm Multi-Segment Physics
        let cavern_pos = WorldPos::new(50.0 * TILE_SIZE, 350.0 * TILE_SIZE);
        let skel_id = state.entities.spawn_skeleton(cavern_pos);
        let bat_id = state.entities.spawn_cave_bat(cavern_pos);
        let worm_ids = state.entities.spawn_giant_worm(cavern_pos, 6);

        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.id == skel_id && n.npc_type.0 == 21));
        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.id == bat_id && n.npc_type.0 == 49));
        assert_eq!(worm_ids.len(), 8); // Head + 6 body + Tail = 8 segments

        // Verify worm head, body, tail segments
        let head = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == worm_ids[0])
            .unwrap();
        assert_eq!(head.npc_type.0, 10);
        let tail = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == worm_ids[7])
            .unwrap();
        assert_eq!(tail.npc_type.0, 12);

        // Step simulation for underground enemies
        state.tick(250, &default_input, &mut input_state, &camera);

        // 4. Fall Damage Negation via Grapple
        state.player.hp = 100;
        state.player.fall_start_y = 100.0;
        state.player.body.position = WorldPos::new(100.0, 700.0); // 37.5 tiles fall (> 25)
        state.player.is_grappled = true;
        let dmg = state.player.check_fall_damage();
        assert_eq!(dmg, 0, "Grappling hook must negate all fall damage");
        assert_eq!(state.player.hp, 100);

        // 5. Chain & Grappling Hook Crafting
        let anvil_station = vec![TileId::new(16)];
        state.player.inventory.slots[12] = Item::new(ItemId::new(22), 5); // 5 Iron Bars
        let chain_recipes = state
            .crafting_registry
            .available_recipes(&state.player.inventory, &anvil_station);
        let chain_rec = chain_recipes
            .iter()
            .find(|r| r.result.id == ItemId::CHAIN)
            .unwrap();
        let crafted_chain = state.crafting_registry.craft(
            chain_rec,
            &mut state.player.inventory,
            &anvil_station,
            9999,
        );
        assert!(crafted_chain);
        assert!(state.player.inventory.has_item(ItemId::CHAIN, 10));

        // Add 1 Hook to craft Grappling Hook
        state
            .player
            .inventory
            .add_item(Item::new(ItemId::HOOK, 1), 99);
        let hook_recipes = state
            .crafting_registry
            .available_recipes(&state.player.inventory, &anvil_station);
        let hook_rec = hook_recipes
            .iter()
            .find(|r| r.result.id == ItemId::GRAPPLING_HOOK)
            .unwrap();
        let crafted_hook =
            state
                .crafting_registry
                .craft(hook_rec, &mut state.player.inventory, &anvil_station, 1);
        assert!(crafted_hook);
        assert!(state.player.inventory.has_item(ItemId::GRAPPLING_HOOK, 1));
    }

    #[test]
    fn test_milestone8_town_npcs_housing_and_shops_e2e() {
        let temp_dir = tempfile::tempdir().unwrap();
        let orig_file = temp_dir.path().join("HorizonWorld.wld");
        let rust_save_file = temp_dir.path().join("HorizonWorld_rust.wld");

        let initial_world = TerrariaWorld {
            header: WorldHeader {
                world_name: "HorizonTownWorld".to_string(),
                max_tiles_x: 100,
                max_tiles_y: 100,
                spawn_tile: TilePos::new(50, 50),
                ..Default::default()
            },
            map: WorldMap::new(100, 100),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };

        for x in 0..100 {
            for y in 50..100 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.set_type(TileId(0)); // Dirt
                initial_world.map.set_tile(TilePos::new(x, y), t);
            }
        }

        WorldStorage::save_full_to_file(&orig_file, &initial_world).unwrap();

        let mut state = EngineState::new(50, 48);
        state.original_world_path = Some(orig_file.to_string_lossy().to_string());
        state.save_world_path = rust_save_file.to_string_lossy().to_string();

        let loaded = WorldStorage::load_full_from_file(&orig_file).unwrap();
        state.world = Arc::new(loaded.map);
        state.world_header = loaded.header;

        // 1. Construct a valid Terraria NPC House (10x8 tiles)
        // Walls: Wood Block (Tile 30), Background: Wood Wall (Wall 4), Door: Closed Door (Tile 10)
        // Interior furniture: Table (Tile 14), Chair (Tile 15), Torch (Tile 4)
        for x in 45..=55 {
            for y in 40..=48 {
                let mut t = Tile::EMPTY;
                if x == 45 || x == 55 || y == 40 || y == 48 {
                    t.set_active(true);
                    if (x == 45 || x == 55) && (y == 45 || y == 46 || y == 47) {
                        t.set_type(TileId::CLOSED_DOOR); // 3-tile high door
                    } else {
                        t.set_type(TileId::WOOD_BLOCK);
                    }
                } else {
                    t.set_wall(terraria_core::prelude::WallId(4)); // Wood Wall
                }
                state.world.set_tile(TilePos::new(x, y), t);
            }
        }

        // Furniture placement inside house
        let mut chair = Tile::EMPTY;
        chair.set_active(true);
        chair.set_type(TileId::CHAIR);
        chair.set_wall(terraria_core::prelude::WallId(4));
        state.world.set_tile(TilePos::new(48, 47), chair);

        let mut table = Tile::EMPTY;
        table.set_active(true);
        table.set_type(TileId::TABLE);
        table.set_wall(terraria_core::prelude::WallId(4));
        state.world.set_tile(TilePos::new(50, 47), table);

        let mut torch = Tile::EMPTY;
        torch.set_active(true);
        torch.set_type(TileId::TORCH);
        torch.set_wall(terraria_core::prelude::WallId(4));
        state.world.set_tile(TilePos::new(49, 43), torch);

        // 2. Validate Housing Room
        let query_tile = TilePos::new(49, 44);
        let suitability = validate_housing(&state.world, query_tile);
        assert!(
            suitability.is_suitable(),
            "House with door, table, chair, torch, and wood walls must be suitable"
        );
        if let HousingSuitability::Suitable(info) = suitability {
            assert!(info.total_tiles >= 60 && info.total_tiles <= 750);
            state.housing.rooms.push(info);
        }

        // 3. Test Housing Validation Negative Edge Cases
        // Test missing door
        let mut no_door_tile = Tile::EMPTY;
        no_door_tile.set_active(true);
        no_door_tile.set_type(TileId::WOOD_BLOCK);
        state.world.set_tile(TilePos::new(45, 45), no_door_tile);
        state.world.set_tile(TilePos::new(45, 46), no_door_tile);
        state.world.set_tile(TilePos::new(45, 47), no_door_tile);
        state.world.set_tile(TilePos::new(55, 45), no_door_tile);
        state.world.set_tile(TilePos::new(55, 46), no_door_tile);
        state.world.set_tile(TilePos::new(55, 47), no_door_tile);
        assert_eq!(
            validate_housing(&state.world, query_tile),
            HousingSuitability::MissingDoor
        );

        // Restore doors
        let mut door_t = Tile::EMPTY;
        door_t.set_active(true);
        door_t.set_type(TileId::CLOSED_DOOR);
        state.world.set_tile(TilePos::new(45, 45), door_t);
        state.world.set_tile(TilePos::new(45, 46), door_t);
        state.world.set_tile(TilePos::new(45, 47), door_t);

        // Test missing comfort item (chair)
        state.world.set_tile(TilePos::new(48, 47), Tile::EMPTY);
        assert_eq!(
            validate_housing(&state.world, query_tile),
            HousingSuitability::MissingComfort
        );
        state.world.set_tile(TilePos::new(48, 47), chair);

        // Test missing light source (torch)
        state.world.set_tile(TilePos::new(49, 43), Tile::EMPTY);
        assert_eq!(
            validate_housing(&state.world, query_tile),
            HousingSuitability::MissingLight
        );
        state.world.set_tile(TilePos::new(49, 43), torch);

        // 4. Town NPC Arrival Conditions
        // Guide Arrival
        state.is_daytime = true;
        state.check_town_npc_spawns(180);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type.0 == 22 && n.active),
            "Guide must arrive when suitable house is vacant"
        );
        assert_eq!(state.housing.assignments.len(), 1);
        assert_eq!(state.housing.assignments[0].npc_type.0, 22);

        // Merchant Arrival: Player needs >= 50 Silver (5,000 copper) + vacant house
        // First without 50 Silver -> Merchant should NOT arrive
        state.check_town_npc_spawns(360);
        assert!(
            !state.entities.npcs.iter().any(|n| n.npc_type.0 == 17),
            "Merchant must not spawn without 50 silver"
        );

        // Add 2nd house for Merchant
        let room2_home = TilePos::new(65, 44);
        state.housing.rooms.push(RoomInfo {
            min_x: 60,
            max_x: 70,
            min_y: 40,
            max_y: 48,
            total_tiles: 80,
            home_tile: room2_home,
        });

        // Give player 60 Silver (6,000 copper)
        state.player.inventory.add_coins(6_000);
        assert!(state.player.inventory.total_copper_wealth() >= 5_000);

        state.check_town_npc_spawns(540);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type.0 == 17 && n.active),
            "Merchant must arrive when player has >= 50 Silver and a vacant house"
        );

        // Nurse Arrival: Player needs max_hp > 100 + Merchant present + vacant house
        // Add 3rd house
        let room3_home = TilePos::new(75, 44);
        state.housing.rooms.push(RoomInfo {
            min_x: 70,
            max_x: 80,
            min_y: 40,
            max_y: 48,
            total_tiles: 80,
            home_tile: room3_home,
        });

        // Player consumes Life Crystal -> max_hp = 120
        state.player.max_hp = 120;
        state.check_town_npc_spawns(720);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type.0 == 18 && n.active),
            "Nurse must arrive when player has > 100 HP, Merchant is present, and house is vacant"
        );

        // Demolitionist Arrival: Player needs explosive (Bomb/Dynamite/Grenade) + Merchant present + vacant house
        // Add 4th house
        let room4_home = TilePos::new(85, 44);
        state.housing.rooms.push(RoomInfo {
            min_x: 80,
            max_x: 90,
            min_y: 40,
            max_y: 48,
            total_tiles: 80,
            home_tile: room4_home,
        });

        // Give player 5 Bombs (Item 166)
        state.player.inventory.slots[7] = Item::new(ItemId::new(166), 5);
        state.check_town_npc_spawns(900);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type.0 == 38 && n.active),
            "Demolitionist must arrive when player carries explosives"
        );

        // 5. Merchant Shop Transactions
        let merchant_shop = terraria_items::prelude::get_npc_shop_inventory(NpcId(17));
        assert_eq!(merchant_shop.len(), 8);
        // Mining Helmet: 8 Gold = 80,000 copper
        assert_eq!(merchant_shop[0].item.id, ItemId::new(88));
        assert_eq!(merchant_shop[0].price_copper, 80_000);
        // Iron Anvil: 50 Silver = 5,000 copper
        assert_eq!(merchant_shop[1].item.id, ItemId::new(35));
        assert_eq!(merchant_shop[1].price_copper, 5_000);

        // Buy Iron Anvil (5,000 copper) with player's 6,000 copper
        let buy_res = terraria_items::prelude::buy_shop_item(
            &mut state.player.inventory,
            merchant_shop[1].item,
            merchant_shop[1].price_copper,
        );
        assert!(buy_res.is_ok());
        assert_eq!(state.player.inventory.total_copper_wealth(), 1_000); // 10 Silver remaining
        assert!(state.player.inventory.has_item(ItemId::new(35), 1));

        // 6. Nurse Healing Service
        // Damage player from 120 HP down to 60 HP (missing 60 HP)
        state.player.hp = 60;
        state.player.inventory.add_coins(10_000); // 1 Gold
                                                  // Cost with no bosses downed: 60 missing HP * 1 copper = 60 copper
        let pricing = terraria_items::prelude::NursePricingParams::default();
        let heal_res = terraria_items::prelude::nurse_heal_player(
            &mut state.player.inventory,
            &mut state.player.hp,
            state.player.max_hp,
            &pricing,
        );
        assert_eq!(heal_res, Ok(60));
        assert_eq!(state.player.hp, 120);
        assert_eq!(state.player.inventory.total_copper_wealth(), 10_940);

        // 7. Biome Detection & Ambient Tint
        let detected = detect_biome(&state.world, TilePos::new(50, 48), 50.0, 75.0);
        assert_eq!(detected, BiomeType::Forest);
        assert_eq!(detected.ambient_tint(), [1.0, 1.0, 1.0, 1.0]);

        // 8. Save and Reload Persistence for Town NPCs & Housing
        let save_path = state.save_progress().expect("Save must succeed");
        assert!(std::path::Path::new(&save_path).exists());

        let reloaded = WorldStorage::load_full_from_file(&save_path).expect("Reload must succeed");
        assert_eq!(
            reloaded.town_npcs.len(),
            4,
            "Must preserve all 4 Town NPCs in Section 5"
        );
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 22)); // Guide
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 17)); // Merchant
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 18)); // Nurse
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 38)); // Demolitionist

        assert_eq!(
            reloaded.rooms.len(),
            4,
            "Must preserve all 4 Housing assignments in Section 8"
        );
        assert!(reloaded.rooms.iter().any(|r| r.npc_type == 22));
        assert!(reloaded.rooms.iter().any(|r| r.npc_type == 17));
    }

    #[test]
    fn test_milestone9_magic_mana_skeletron_dungeon_e2e() {
        let mut state = EngineState::new(100, 100);
        let mut input_state = InputState::default();
        let default_input = PlayerInput::default();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));

        // 1. Mana Architecture & Capacity Scaling (20 -> 200 via 9 Mana Crystals)
        assert_eq!(state.player.max_mana, 20);
        assert_eq!(state.player.mana, 20);

        // Consume 9 Mana Crystals
        for i in 1..=9 {
            assert!(
                state.player.use_mana_crystal(),
                "Crystal {} should succeed",
                i
            );
            assert_eq!(state.player.max_mana, 20 + i * 20);
        }
        assert_eq!(state.player.max_mana, 200);
        assert_eq!(state.player.effective_max_mana(), 200);
        // 10th crystal must be refused (200 is cap)
        assert!(!state.player.use_mana_crystal());

        // Mana Sickness & Mana Potion (Restores 100 mana, inflicts 300 ticks sickness)
        state.player.mana = 50;
        state.player.use_mana_potion(100);
        assert_eq!(state.player.mana, 150);
        assert_eq!(state.player.mana_sickness_timer, 300);
        assert!(
            state.player.magic_damage_multiplier() < 1.0,
            "Mana Sickness must penalize magic damage"
        );

        // 2. Armor Set Bonuses
        // Meteor Armor: Space Gun 0 mana cost + 27% magic damage
        state.player.inventory.armor[0] = Item::new(ItemId::METEOR_HELMET, 1);
        state.player.inventory.armor[1] = Item::new(ItemId::METEOR_SUIT, 1);
        state.player.inventory.armor[2] = Item::new(ItemId::METEOR_LEGGINGS, 1);
        assert!(state.player.inventory.space_gun_free_mana());
        let meteor_mods = state.player.inventory.get_equipment_stat_modifiers();
        assert!((meteor_mods.magic_damage_mult - 1.27).abs() < 0.001);

        // Jungle Armor: +80 max mana, -16% mana cost, +12% magic crit
        state.player.inventory.armor[0] = Item::new(ItemId::JUNGLE_HAT, 1);
        state.player.inventory.armor[1] = Item::new(ItemId::JUNGLE_SHIRT, 1);
        state.player.inventory.armor[2] = Item::new(ItemId::JUNGLE_PANTS, 1);
        assert!(!state.player.inventory.space_gun_free_mana());
        let jungle_mods = state.player.inventory.get_equipment_stat_modifiers();
        assert_eq!(jungle_mods.max_mana_bonus, 80);
        assert!((jungle_mods.mana_cost_mult - 0.84).abs() < 0.001);

        // 3. Magic Weapon Firing & Projectiles
        // Re-equip Meteor Armor for Space Gun test
        state.player.inventory.armor[0] = Item::new(ItemId::METEOR_HELMET, 1);
        state.player.inventory.armor[1] = Item::new(ItemId::METEOR_SUIT, 1);
        state.player.inventory.armor[2] = Item::new(ItemId::METEOR_LEGGINGS, 1);

        state.player.inventory.slots[0] = Item::new(ItemId::SPACE_GUN, 1);
        state.player.inventory.select_slot(0);

        // Clear Mana Sickness for clean test
        state.player.mana_sickness_timer = 0;
        state.player.mana = 200;

        // Fire Space Gun: Cost is 0 with Meteor Armor
        input_state.mouse_left = true;
        input_state.cursor_screen_pos = Vec2::new(800.0, 360.0);
        state.tick(100, &default_input, &mut input_state, &camera);
        input_state.mouse_left = false;

        assert_eq!(
            state.player.mana, 200,
            "Space Gun must cost 0 mana with Meteor Armor"
        );
        assert_eq!(state.entities.projectiles.len(), 1);
        assert_eq!(
            state.entities.projectiles[0].proj_type.0, 20,
            "Must spawn Laser projectile"
        );

        // Fire Water Bolt: Costs 10 mana
        state.player.inventory.slots[1] = Item::new(ItemId::WATER_BOLT, 1);
        state.player.inventory.select_slot(1);
        input_state.mine_cooldown = 0;
        input_state.mouse_left = true;
        state.tick(120, &default_input, &mut input_state, &camera);
        input_state.mouse_left = false;

        assert_eq!(state.player.mana, 190, "Water Bolt must consume 10 mana");
        assert_eq!(state.entities.projectiles.len(), 2);
        assert_eq!(
            state.entities.projectiles[1].proj_type.0, 27,
            "Must spawn Water Bolt projectile"
        );
        assert_eq!(
            state.entities.projectiles[1].bounces_left, 5,
            "Water Bolt must have 5 bounces"
        );

        // 4. Old Man Dialogue & Skeletron Summoning
        state.is_daytime = false; // Night time
        let old_man_pos = WorldPos(state.player.body.position.0 + Vec2::new(48.0, 0.0));
        let old_man_id = state.entities.spawn_old_man(old_man_pos);
        let old_man_center = WorldPos(old_man_pos.0 + Vec2::new(9.0, 20.0));
        let mut camera = camera;
        camera.position = state.player.body.position;
        input_state.cursor_screen_pos = camera.world_to_screen(old_man_center);
        input_state.mouse_right = true;
        state.tick(149, &default_input, &mut input_state, &camera);
        assert_eq!(state.active_dialogue_npc, Some(old_man_id));

        // Click [Curse]
        input_state.mouse_right = false;
        input_state.mouse_left = true;
        input_state.mine_cooldown = 0;
        input_state.cursor_screen_pos =
            Vec2::new((camera.viewport_size.x - 420.0) * 0.5 + 40.0, 150.0);
        state.tick(150, &default_input, &mut input_state, &camera);
        input_state.mouse_left = false;

        // Old Man should be despawned and Skeletron spawned
        assert!(
            !state
                .entities
                .npcs
                .iter()
                .any(|n| n.id == old_man_id && n.active),
            "Old Man must despawn upon curse"
        );
        let skeletron_head = state
            .entities
            .npcs
            .iter()
            .find(|n| n.npc_type.0 == 35 && n.active);
        assert!(skeletron_head.is_some(), "Skeletron Head must spawn");
        let head = skeletron_head.unwrap();
        assert_eq!(head.hp, 4400);
        assert_eq!(head.max_hp, 4400);

        let skeletron_hands = state
            .entities
            .npcs
            .iter()
            .filter(|n| n.npc_type.0 == 36 && n.active)
            .count();
        assert_eq!(skeletron_hands, 2, "Must spawn 2 Skeletron hands");

        // 5. Skeletron Defeat & Dungeon Gate
        assert!(!state.world_header.downed_boss_3);

        // Skeletron Head dies
        if let Some(h) = state.entities.npcs.iter_mut().find(|n| n.npc_type.0 == 35) {
            h.hp = 0;
        }
        state.tick(160, &default_input, &mut input_state, &camera);
        assert!(
            state.world_header.downed_boss_3,
            "Defeating Skeletron Head must set downed_boss_3 = true"
        );

        // 6. Clothier Arrival (NPC 54)
        state.is_daytime = true; // Morning arrives after Skeletron defeat
        state.entities.spawn_guide(WorldPos::new(100.0, 100.0)); // Guide already exists in world
        let vacant_room = TilePos::new(60, 45);
        state.housing.rooms.push(RoomInfo {
            min_x: 55,
            max_x: 65,
            min_y: 40,
            max_y: 48,
            total_tiles: 80,
            home_tile: vacant_room,
        });
        state.check_town_npc_spawns(180);
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type.0 == 54 && n.active),
            "Clothier must arrive after Skeletron is defeated when vacant house exists"
        );
    }

    #[test]
    fn test_comprehensive_bug_fixes_verification() {
        // 1. Verify UI/Armor/Boss asset coverage in AssetManager
        let mut manager = AssetManager::new(None);
        let _ = manager.load_essential_assets();
        assert!(
            manager.atlas.get("Heart").is_some(),
            "Heart.xnb must be in atlas"
        );
        assert!(
            manager.atlas.get("Heart2").is_some(),
            "Heart2.xnb must be in atlas"
        );
        assert!(
            manager.atlas.get("Mana").is_some(),
            "Mana.xnb must be in atlas"
        );
        assert!(
            manager.atlas.get("Arm_Bone").is_some(),
            "Arm_Bone.xnb must be in atlas"
        );
        assert!(
            manager.atlas.get("Armor_Head_5").is_some(),
            "Meteor Helmet sheet must be in atlas"
        );
        assert!(
            manager.atlas.get("Armor_Legs_5").is_some(),
            "Meteor Leggings sheet must be in atlas"
        );

        // 2. Verify multi-tile furniture placement sets proper sub-tile frame_x, frame_y
        let world = WorldMap::new(40, 40);
        // Place a 2x2 Chest (Tile 21) at (10, 10)
        TileInteractionManager::place_tile(&world, TilePos::new(10, 10), TileId::new(21));
        assert_eq!(world.get_tile(TilePos::new(10, 10)).unwrap().frame_x, 0);
        assert_eq!(world.get_tile(TilePos::new(10, 10)).unwrap().frame_y, 0);
        assert_eq!(world.get_tile(TilePos::new(11, 10)).unwrap().frame_x, 18);
        assert_eq!(world.get_tile(TilePos::new(11, 10)).unwrap().frame_y, 0);
        assert_eq!(world.get_tile(TilePos::new(10, 11)).unwrap().frame_x, 0);
        assert_eq!(world.get_tile(TilePos::new(10, 11)).unwrap().frame_y, 18);
        assert_eq!(world.get_tile(TilePos::new(11, 11)).unwrap().frame_x, 18);
        assert_eq!(world.get_tile(TilePos::new(11, 11)).unwrap().frame_y, 18);

        // Place a 1x3 Closed Door (Tile 10) at base (15, 10) -> spans y = 8..=10
        TileInteractionManager::place_tile(&world, TilePos::new(15, 10), TileId::new(10));
        assert_eq!(world.get_tile(TilePos::new(15, 8)).unwrap().frame_y, 0);
        assert_eq!(world.get_tile(TilePos::new(15, 9)).unwrap().frame_y, 18);
        assert_eq!(world.get_tile(TilePos::new(15, 10)).unwrap().frame_y, 36);

        // 3. Verify upward tree cascade when chopping tree base
        let mut trunk = Tile::EMPTY;
        trunk.set_active(true);
        trunk.set_type(TileId::TREE);
        for y in 15..=20 {
            world.set_tile(TilePos::new(20, y), trunk);
        }
        let mut interaction = TileInteractionManager::new();
        // Chop the base at (20, 20) with 35 axe power (3 hits to exceed 100 hardness)
        let _ = interaction.mine_tile(&world, TilePos::new(20, 20), 0, 35);
        let _ = interaction.mine_tile(&world, TilePos::new(20, 20), 0, 35);
        let drop = interaction.mine_tile(&world, TilePos::new(20, 20), 0, 35);
        assert!(drop.is_some(), "Tree base should break after 3 axe swings");
        let (drop_id, drop_count) = drop.unwrap();
        assert_eq!(drop_id, ItemId::new(9), "Must drop Wood");
        assert!(
            drop_count > 3,
            "Must award bonus wood from cascaded upper trunk tiles"
        );
        for y in 15..=20 {
            assert!(
                !world.get_tile(TilePos::new(20, y)).unwrap().is_active(),
                "Tree trunk tile at y={} must be cleared by upward cascade",
                y
            );
        }

        // 4. Verify interactive screen-space UI clicks (Hotbar & Dialogue)
        let mut state = EngineState::new(50, 50);
        let mut input_state = InputState::default();
        let default_input = PlayerInput::default();
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));

        // Click Hotbar Slot 3 (index 2: x in 20 + 2*46 .. 20 + 2*46 + 42 = 112..154, y in 20..62)
        input_state.mouse_left = true;
        input_state.cursor_screen_pos = Vec2::new(125.0, 35.0);
        state.tick(1, &default_input, &mut input_state, &camera);
        assert_eq!(
            state.player.inventory.selected_slot, 2,
            "Clicking hotbar slot 3 must select index 2"
        );
    }

    #[test]
    fn test_m15_player_projectile_combat_all_bosses_e2e() {
        let mut state = EngineState::new(200, 200);
        let mut input_state = InputState::default();
        let default_input = PlayerInput::default();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let p = state.player.body.position;

        let dest = state.entities.summon_destroyer(p, 10);
        let prime = state.entities.summon_skeletron_prime(p);
        let plantera = state.entities.summon_plantera(p);
        let golem = state.entities.summon_golem(p);
        let fishron = state.entities.summon_duke_fishron(p);
        let cultist = state.entities.summon_lunatic_cultist(p);
        let qs = state.entities.summon_queen_slime(p);
        let eol = state.entities.summon_empress_of_light(p);
        let targets = [
            dest[0], prime.0, plantera, golem.0, fishron, cultist, qs, eol,
        ];

        for tick in 1..=30u64 {
            for &tid in &targets {
                if let Some(target_pos) = state
                    .entities
                    .npcs
                    .iter()
                    .find(|n| n.id == tid && n.active)
                    .map(|n| n.body.center())
                {
                    let pid = state.entities.next_entity_id();
                    let mut proj = terraria_entities::projectile::Projectile::new(
                        pid,
                        terraria_core::prelude::ProjectileId(14),
                        WorldPos(target_pos),
                        Vec2::new(0.1, 0.0),
                        500,
                    );
                    proj.body.size = Vec2::splat(32.0);
                    proj.lifetime_ticks = 10;
                    state.entities.projectiles.push(proj);
                }
            }
            state.tick(tick, &default_input, &mut input_state, &camera);
        }

        for &tid in &targets {
            if let Some(n) = state.entities.npcs.iter().find(|n| n.id == tid) {
                assert!(
                    n.hp < n.max_hp,
                    "Boss {:?} must take player projectile damage in EngineState::tick",
                    n.npc_type
                );
            }
        }
    }

    #[test]
    fn test_m13_mount_and_minecart_controls_e2e() {
        let mut state = EngineState::new(100, 100);
        assert!(!state.player.is_mounted());

        // 1. Slimy Saddle (2430)
        state.player.inventory.slots[0] = Item::new(ItemId::new(2430), 1);
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2430)));
        assert!(state.player.is_mounted());
        state.toggle_mount();
        assert!(!state.player.is_mounted());

        // 2. Honeyed Goggles (2502)
        state.player.inventory.slots[0] = Item::new(ItemId::new(2502), 1);
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2502)));
        state.toggle_mount();
        assert!(!state.player.is_mounted());

        // 3. Minecart Track (Tile 314)
        state.player.inventory.slots[0] = Item::EMPTY;
        let tpos = WorldPos(state.player.body.center()).to_tile_pos();
        let mut track = Tile::EMPTY;
        track.set_active(true);
        track.tile_id = 314;
        state.world.set_tile(tpos, track);
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2343)));
        state.toggle_mount();
        assert!(!state.player.is_mounted());
    }

    #[test]
    fn test_fixed_60hz_timestep_independent_of_render_fps() {
        let mut ticks_60 = 0u64;
        let mut gt60 = GameTime::new();
        for _ in 0..60 {
            gt60.step_simulated_frame(1.0 / 60.0, |_| ticks_60 += 1);
        }
        let mut ticks_144 = 0u64;
        let mut gt144 = GameTime::new();
        for _ in 0..144 {
            gt144.step_simulated_frame(1.0 / 144.0, |_| ticks_144 += 1);
        }
        let mut ticks_240 = 0u64;
        let mut gt240 = GameTime::new();
        for _ in 0..240 {
            gt240.step_simulated_frame(1.0 / 240.0, |_| ticks_240 += 1);
        }
        assert!((ticks_60 as i64 - 60).abs() <= 1);
        assert!((ticks_144 as i64 - 60).abs() <= 1);
        assert!((ticks_240 as i64 - 60).abs() <= 1);
    }

    #[test]
    fn test_m15_boss_progression_flags_e2e() {
        let mut state = EngineState::new(200, 200);
        let mut input_state = InputState::default();
        let default_input = PlayerInput::default();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let p = state.player.body.position;

        let dest = state.entities.summon_destroyer(p, 4);
        let plantera = state.entities.summon_plantera(p);
        let golem = state.entities.summon_golem(p);
        let qs = state.entities.summon_queen_slime(p);
        let eol = state.entities.summon_empress_of_light(p);

        for tid in [dest[0], plantera, golem.0, qs, eol] {
            if let Some(n) = state.entities.npcs.iter_mut().find(|n| n.id == tid) {
                let lethal = n.hp + n.defense + 1000;
                n.take_damage(lethal, Vec2::ZERO);
            }
        }
        state.tick(1, &default_input, &mut input_state, &camera);
        assert!(state.world_header.downed_mech_boss_1);
        assert!(state.world_header.downed_mech_boss_any);
        assert!(state.world_header.downed_plant_boss);
        assert!(state.world_header.downed_golem_boss);
        assert!(state.world_header.downed_queen_slime);
        assert!(state.world_header.downed_empress_of_light);
    }

    #[test]
    fn test_full_progression_save_reload_roundtrip_e2e() {
        // 1. Procedural world creation
        let gen =
            terraria_world::worldgen::generate_world(terraria_world::worldgen::WorldGenConfig {
                seed: 20261117,
                size: terraria_world::worldgen::WorldSize::Small,
                difficulty: terraria_world::worldgen::WorldDifficulty::Classic,
                crimson: false,
            });
        let mut state = EngineState::new(gen.header.spawn_tile.x, gen.header.spawn_tile.y);
        state.world = std::sync::Arc::new(gen.map);
        let sp = gen.header.spawn_tile.to_world_top_left();
        state.player.body.position = sp;
        state.spawn_pos = sp;

        // 2. Movement & equipment
        let mut input_state = InputState::default();
        let move_right = PlayerInput {
            move_axis: 1.0,
            jump: false,
            down: false,
        };
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let start_x = state.player.body.position.x();
        for t in 1..=30u64 {
            state.tick(t, &move_right, &mut input_state, &camera);
        }
        assert!(
            state.player.body.position.x() > start_x,
            "Player must move right"
        );

        // 3. Boss progression & Hardmode state
        state.world_header.hard_mode = true;
        let plantera = state.entities.summon_plantera(state.player.body.position);
        if let Some(n) = state.entities.npcs.iter_mut().find(|n| n.id == plantera) {
            let lethal = n.hp + n.defense + 1000;
            n.take_damage(lethal, Vec2::ZERO);
        }
        state.tick(31, &PlayerInput::default(), &mut input_state, &camera);
        assert!(state.world_header.downed_plant_boss);

        // 4. Encrypted .plr save/reload + in-memory .wld header persistence
        state.player.max_hp = 400;
        state.player.hp = 400;
        let plr_data = terraria_player::save::PlayerSaveData::from_state_and_inventory(
            &state.player,
            &state.player.inventory,
        );
        let enc_plr = plr_data.to_encrypted_plr_bytes().unwrap();
        let dec_plr =
            terraria_player::save::PlayerSaveData::from_encrypted_plr_bytes(&enc_plr).unwrap();
        assert_eq!(dec_plr.max_hp, 400);

        let mut wld_buf = std::io::Cursor::new(Vec::new());
        state.world_header.write_section_1(&mut wld_buf).unwrap();
        wld_buf.set_position(0);
        let fmt = terraria_world_format::FileFormatHeader {
            version: state.world_header.version as i32,
            magic: *b"relogic",
            file_type: 2,
            revision: 1,
            is_favorite: false,
            section_pointers: vec![0; 11],
            tile_frame_important: vec![false; 700],
        };
        let reloaded_hdr =
            terraria_world_format::WorldHeader::read_section_1(&mut wld_buf, &fmt).unwrap();
        assert!(reloaded_hdr.hard_mode);
        assert!(reloaded_hdr.downed_plant_boss);
    }

    #[test]
    fn host_play_menu_create_new_world_select_existing_and_retry_after_failed_bind() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut state = EngineState::new(32, 32);
        state.profiles = frontend::ProfileStore::new(dir.path().to_path_buf());
        state.reset_new_character("HostTester");
        state.save_player_profile().expect("save host player");

        // 1. Create and save an initial owned World A so state already has a loaded world.
        let gen_a =
            terraria_world::worldgen::generate_world(terraria_world::worldgen::WorldGenConfig {
                seed: 4242,
                size: terraria_world::worldgen::WorldSize::Custom {
                    width: 128,
                    height: 128,
                },
                difficulty: terraria_world::worldgen::WorldDifficulty::Classic,
                crimson: false,
            });
        state.install_generated_world(gen_a);
        state.world_header.world_name = "WorldAlpha".to_string();
        let world_a_uid = state.world_header.unique_id;
        state.use_owned_destination(world_a_uid);
        let world_a_path = state.save_progress().expect("save WorldAlpha");
        state.loaded_world_path = Some(world_a_path.clone());
        assert!(state.has_selected_world);

        // 2. Navigate to Host & Play and select "Create New World" (world_idx == None).
        let mut menu = terraria_core::menu_ui::MenuState {
            worlds: state.worlds_for_menu().0,
            ..Default::default()
        };
        let mut show_menu = true;
        menu.navigate_to(terraria_core::menu_ui::MenuScreen::MultiplayerHost);
        // Cycle until "Create New World" is selected.
        let mut guard = 0;
        while menu.selected_host_world().is_some() && guard < 16 {
            menu.move_right();
            guard += 1;
        }
        assert_eq!(menu.selected_host_world(), None);

        // 3. Occupy a local TCP port to force a failed bind on attempt 1.
        let blocker = std::net::TcpListener::bind("127.0.0.1:0").expect("bind blocker");
        let blocked_addr = blocker.local_addr().expect("blocker addr").to_string();
        menu.mp_host_addr = blocked_addr;
        menu.selected_idx = 3; // "Start Server"
        let failed_action = menu.activate_selected();
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut show_menu,
            failed_action
        ));
        assert!(show_menu, "Failed bind must keep user in Host & Play menu");
        assert!(state.net_server.is_none());
        assert!(
            menu.status_message.starts_with("Host failed:"),
            "Expected bind failure message, got: {}",
            menu.status_message
        );
        drop(blocker);

        // 4. Retry on a free port with "Create New World" — MUST create a distinct new owned world!
        menu.mp_host_addr = "127.0.0.1:0".to_string();
        menu.selected_idx = 3; // "Start Server"
        let create_action = menu.activate_selected();
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut show_menu,
            create_action
        ));
        assert!(!show_menu, "Successful host bind must enter gameplay");
        assert!(state.net_server.is_some());
        assert_ne!(
            state.world_header.unique_id, world_a_uid,
            "Host & Play Create New World must create a new owned world even when another world was already loaded"
        );
        assert_ne!(
            state.save_world_path, world_a_path,
            "Newly created hosted world must have its own distinct save destination"
        );

        // 5. Return to menu, select existing WorldAlpha explicitly, and verify Host loads it!
        state.end_multiplayer();
        show_menu = true;
        menu.worlds = state.worlds_for_menu().0;
        menu.navigate_to(terraria_core::menu_ui::MenuScreen::MultiplayerHost);
        let alpha_idx = menu
            .worlds
            .iter()
            .position(|w| w.name == "WorldAlpha")
            .expect("WorldAlpha must be listed in menu.worlds");
        let mut cyc = 0;
        while menu.selected_host_world() != Some(alpha_idx) && cyc < 16 {
            menu.move_right();
            cyc += 1;
        }
        assert_eq!(menu.selected_host_world(), Some(alpha_idx));
        menu.mp_host_addr = "127.0.0.1:0".to_string();
        menu.selected_idx = 3;
        let select_action = menu.activate_selected();
        assert!(!apply_menu_action(
            &mut state,
            &mut menu,
            &mut show_menu,
            select_action
        ));
        assert!(!show_menu);
        assert!(state.net_server.is_some());
        assert_eq!(state.world_header.unique_id, world_a_uid);
        assert_eq!(state.world_header.world_name, "WorldAlpha");
        state.end_multiplayer();
    }

    #[test]
    fn explicit_world_arg_parsing_handles_flag_and_positional_forms() {
        let s = |xs: &[&str]| xs.iter().map(|v| (*v).to_string()).collect::<Vec<_>>();
        assert_eq!(
            parse_explicit_world_arg(&s(&[
                "exe",
                "--world",
                "missing.wld",
                "--benchmark-windowed"
            ]))
            .unwrap(),
            Some("missing.wld".to_string())
        );
        assert_eq!(
            parse_explicit_world_arg(&s(&[
                "exe",
                "--profile-dir",
                "prof",
                "--world",
                "foo.wld",
                "--benchmark"
            ]))
            .unwrap(),
            Some("foo.wld".to_string())
        );
        assert_eq!(
            parse_explicit_world_arg(&s(&["exe", "missing.wld", "--benchmark-windowed"])).unwrap(),
            Some("missing.wld".to_string())
        );
        assert_eq!(
            parse_explicit_world_arg(&s(&[
                "exe",
                "--profile-dir",
                "prof",
                "missing.wld",
                "--benchmark"
            ]))
            .unwrap(),
            Some("missing.wld".to_string())
        );
        assert!(parse_explicit_world_arg(&s(&["exe", "--world", "--benchmark-windowed"])).is_err());
        assert!(parse_explicit_world_arg(&s(&["exe", "--world"])).is_err());
        assert_eq!(
            parse_explicit_world_arg(&s(&[
                "exe",
                "--profile-dir",
                "prof",
                "--benchmark-windowed"
            ]))
            .unwrap(),
            None
        );
    }
}
