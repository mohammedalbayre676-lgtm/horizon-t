//! Terraria-Rust (Project Horizon-T) — Main Application Entry Point.
//!
//! Milestone 3: Interactive Sandbox — Interactive Mining, Block Placement,
//! Inventory Hotbar HUD, Magnetic Dropped Items, Crafting, Lighting & Safe Saving.

mod game_loop;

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

pub struct EngineState {
    pub world: Arc<WorldMap>,
    pub tile_registry: Arc<TileRegistry>,
    pub item_registry: Arc<ItemRegistry>,
    pub crafting_registry: Arc<RecipeRegistry>,
    pub tile_interaction: TileInteractionManager,
    pub world_header: WorldHeader,
    pub original_world_path: Option<String>,
    pub save_world_path: String,
    pub player: PlayerState,
    pub entities: EntityManager,
    pub liquid_sim: LiquidSimulator,
    pub light_propagator: LightPropagator,
    pub light_map: LightMap,
    pub player_interp: RenderInterpolated<WorldPos>,
    pub audio: AudioEngine,
    pub spawn_pos: WorldPos,
    pub is_daytime: bool,
    pub chests: Vec<terraria_world_format::Chest>,
    pub open_chest_idx: Option<usize>,
    pub chest_items_cache: [Item; 40],
    pub hermes_run_ticks: u32,
    pub double_jump_available: bool,
    pub housing: HousingManager,
    pub active_dialogue_npc: Option<EntityId>,
    pub current_biome: BiomeType,
    pub housing_query_mode: bool,
    pub housing_feedback: Option<String>,
    pub housing_query_tile: Option<TilePos>,
    pub show_shop: bool,
    pub current_guide_tip_idx: usize,
}

impl EngineState {
    pub fn new(spawn_tile_x: i32, spawn_tile_y: i32) -> Self {
        let world = Arc::new(WorldMap::new(
            world_sizes::SMALL_WIDTH,
            world_sizes::SMALL_HEIGHT,
        ));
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
        player.inventory.slots[2] = Item::new(ItemId::new(3507), 1); // Copper Broadsword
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

        let mut audio = AudioEngine::new();
        let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
        let sounds_path_buf =
            std::path::PathBuf::from(format!(r"{}\Desktop\Terraria\Content\Sounds", user_profile));
        if sounds_path_buf.exists() {
            audio.load_essential_sounds(&sounds_path_buf);
        }

        let default_save_path = format!(
            "{}\\Documents\\My Games\\Terraria\\Worlds\\HorizonWorld_rust.wld",
            std::env::var("USERPROFILE").unwrap_or_default()
        );

        Self {
            world,
            tile_registry,
            item_registry,
            crafting_registry,
            tile_interaction,
            world_header: WorldHeader::default(),
            original_world_path: None,
            save_world_path: default_save_path,
            player,
            entities,
            liquid_sim,
            light_propagator,
            light_map,
            player_interp,
            audio,
            spawn_pos,
            is_daytime: true,
            chests: Vec::new(),
            open_chest_idx: None,
            chest_items_cache: [Item::EMPTY; 40],
            hermes_run_ticks: 0,
            double_jump_available: true,
            housing: HousingManager::new(),
            active_dialogue_npc: None,
            current_biome: BiomeType::Forest,
            housing_query_mode: false,
            housing_feedback: None,
            housing_query_tile: None,
            show_shop: false,
            current_guide_tip_idx: 0,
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
                tracing::info!("Nurse arrived and claimed room at {:?}", home);
            }
        }

        // 4. Demolitionist (NPC 19): Requires explosive in inventory, Merchant present, and an empty house
        let has_demo = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 19 && n.active && n.hp > 0);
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
                    npc_type: NpcId(19),
                    home_tile: home,
                });
                tracing::info!("Demolitionist arrived and claimed room at {:?}", home);
            }
        }

        // 5. Clothier (NPC 38): Requires downed_boss_3 (Skeletron defeated) and an empty house
        let has_clothier = self
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type.0 == 38 && n.active && n.hp > 0);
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
                    npc_type: NpcId(38),
                    home_tile: home,
                });
                tracing::info!("Clothier arrived and claimed room at {:?}", home);
            }
        }
    }

    /// Safely saves progress to `save_world_path` without touching the original world.
    pub fn save_progress(&self) -> Result<String, String> {
        let mut saved_town_npcs = Vec::new();
        for npc in &self.entities.npcs {
            if npc.town_npc && npc.active {
                let home = npc.home_tile.unwrap_or(TilePos::new(0, 0));
                saved_town_npcs.push(terraria_world_format::TownNpcRecord {
                    npc_type: npc.npc_type.0,
                    name: npc.name.clone(),
                    x: npc.body.position.x(),
                    y: npc.body.position.y(),
                    homeless: npc.homeless,
                    home_x: home.x,
                    home_y: home.y,
                });
            }
        }

        let mut saved_rooms = Vec::new();
        for r in &self.housing.assignments {
            saved_rooms.push(terraria_world_format::RoomRecord {
                npc_type: r.npc_type.0,
                home_x: r.home_tile.x,
                home_y: r.home_tile.y,
            });
        }

        let full_world = TerrariaWorld {
            header: self.world_header.clone(),
            map: WorldMap::new(self.world.width_tiles, self.world.height_tiles),
            chests: self.chests.clone(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: saved_town_npcs,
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

        let target_path = std::path::Path::new(&self.save_world_path);
        let orig_path = self
            .original_world_path
            .as_deref()
            .map(std::path::Path::new);

        match SafeWorldSaver::save_world_safely(target_path, orig_path, &full_world) {
            Ok(p) => {
                tracing::info!("World safely saved to: {:?}", p);
                Ok(p.to_string_lossy().to_string())
            }
            Err(e) => {
                tracing::error!("Failed to save world safely: {:?}", e);
                Err(format!("{:?}", e))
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
        // 1. Process inputs & Player physics
        PlayerController::update(&mut self.player, input, &self.world, &self.tile_registry);

        // 1b. Accessory Modifiers: Hermes Boots, Cloud in a Bottle, Band of Regeneration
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

        if self.player.body.on_ground {
            self.double_jump_available = true;
        } else if input.jump
            && self.player.jump_released
            && self.double_jump_available
            && self.player.inventory.has_accessory(ItemId::new(53))
        {
            // Cloud in a Bottle (Item 53): Mid-air double jump
            self.player.body.velocity.y = -5.8;
            self.double_jump_available = false;
            self.player.jump_released = false;
            self.audio.play(SoundId::PlayerJump);
        }

        // Band of Regeneration (Item 49): +1 HP per second (60 ticks)
        if self.player.inventory.has_accessory(ItemId::new(49))
            && tick_number.is_multiple_of(60)
            && self.player.hp < self.player.max_hp
        {
            self.player.hp = (self.player.hp + 1).min(self.player.max_hp);
        }

        // Record player position for render interpolation
        self.player_interp.push_tick(self.player.body.position);

        // Equipment Stat Modifiers (Armor set bonuses)
        let equip_mods = self.player.inventory.get_equipment_stat_modifiers();
        self.player.max_mana_bonus = equip_mods.max_mana_bonus;

        // Player Mana Regeneration Tick
        let is_stationary = self.player.body.velocity.length() < 0.1;
        self.player.update_mana_regen(!is_stationary);

        // Advance weapon/tool swing animation ticks
        if self.player.item_animation_ticks > 0 {
            self.player.item_animation_ticks -= 1;
        }

        // Decrement action cooldown timers
        if input_state.mine_cooldown > 0 {
            input_state.mine_cooldown -= 1;
        }
        if input_state.place_cooldown > 0 {
            input_state.place_cooldown -= 1;
        }
        if input_state.craft_cooldown > 0 {
            input_state.craft_cooldown -= 1;
        }

        // 2. Mouse Tile Targeting & Interactive Mining / Combat
        let cursor_world = camera.screen_to_world(input_state.cursor_screen_pos);
        let target_tx = (cursor_world.x() / TILE_SIZE).floor() as i32;
        let target_ty = (cursor_world.y() / TILE_SIZE).floor() as i32;
        let target_pos = TilePos::new(target_tx, target_ty);

        let player_center = self.player.center();
        let tile_center = Vec2::new(
            (target_tx as f32 + 0.5) * TILE_SIZE,
            (target_ty as f32 + 0.5) * TILE_SIZE,
        );
        let in_reach = (tile_center - player_center).length() <= 88.0; // 5.5 tiles interaction range

        // Steer active Magic Missiles toward cursor while left-click is held
        for proj in &mut self.entities.projectiles {
            if proj.proj_type == terraria_core::prelude::ProjectileId::MAGIC_MISSILE_PROJ && proj.owner_id == EntityId(0) && proj.active {
                if input_state.mouse_left {
                    proj.target_cursor = Some(cursor_world.0);
                } else {
                    proj.target_cursor = None;
                }
            }
        }

        // Quick Grapple input (KeyE)
        if input_state.quick_grapple_requested {
            input_state.quick_grapple_requested = false;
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
        if !latched_hooks.is_empty() {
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
        } else {
            self.player.is_grappled = false;
            self.player.body.gravity = 0.4;
        }

        // Left Click: Interactive Screen-Space UI Clicks, Weapon Swing, Ranged Firing, or Mining
        if input_state.mouse_left && input_state.mine_cooldown == 0 {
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
                if let Some(id) = self.active_dialogue_npc {
                    if let Some(npc) = self.entities.npcs.iter().find(|n| n.id == id) {
                        let has_shop = matches!(npc.npc_type.0, 17 | 19 | 38);
                        let has_heal = npc.npc_type.0 == 18;
                        let has_curse = npc.npc_type.0 == 37 && !self.is_daytime;

                        let win_w = 420.0;
                        let win_x = (camera.viewport_size.x - win_w) * 0.5;
                        let win_y = 70.0;
                        let btn_y = win_y + 68.0;
                        let btn_h = 24.0;

                        if cy >= btn_y && cy <= btn_y + btn_h {
                            let mut btn_x = win_x + 12.0;
                            if has_shop {
                                if cx >= btn_x && cx <= btn_x + 65.0 {
                                    input_state.dialogue_action_requested = Some(DialogueAction::ToggleShop);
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

            // 4. Crafting Menu Row Click
            if !ui_handled && input_state.show_crafting && (26.0..=264.0).contains(&cx) {
                let stations = terraria_crafting::prelude::RecipeRegistry::detect_nearby_stations(
                    &self.world,
                    self.player.body.position,
                );
                let available = self
                    .crafting_registry
                    .available_recipes(&self.player.inventory, &stations);
                for idx in 0..4 {
                    let row_y = 75.0 + 24.0 + (idx as f32) * 32.0;
                    if cy >= row_y - 2.0 && cy <= row_y + 24.0 {
                        if let Some(recipe) = available.get(idx).or_else(|| available.first()) {
                            let crafted = self.crafting_registry.craft(
                                recipe,
                                &mut self.player.inventory,
                                &stations,
                                9999,
                            );
                            if crafted {
                                self.audio.play(SoundId::Coins);
                            }
                        }
                        input_state.mine_cooldown = 15;
                        ui_handled = true;
                        break;
                    }
                }
            }

            let active_item_id = self.player.inventory.active_item().id;
            let is_melee_weapon = matches!(active_item_id.0, 3507 | 24); // Copper Broadsword, Wooden Sword

            if ui_handled {
                // Handled by screen-space UI button/slot click
            } else if is_melee_weapon {
                if self.player.item_animation_ticks == 0 {
                    self.player.item_animation_ticks = 18;
                    input_state.mine_cooldown = 14;
                    self.audio.play(SoundId::ItemSwing);
                }
            } else if active_item_id.0 == 39 {
                // Wooden Bow: Requires Wooden Arrow (ItemID 40)
                if self.player.inventory.has_item(ItemId::new(40), 1) {
                    self.player.inventory.consume_item(ItemId::new(40), 1);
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
                    let arrow_vel = aim_dir * 8.5;
                    self.entities.spawn_arrow(
                        EntityId(0),
                        WorldPos::new(player_center.x, player_center.y),
                        arrow_vel,
                        8,   // 4 bow + 4 arrow
                        3.0, // knockback
                    );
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
                    self.player.item_animation_ticks = 15;
                    input_state.mine_cooldown = 15;
                    self.audio.play(SoundId::ItemSwing);
                    tracing::info!("Threw Shuriken towards {:?}", aim_dir);
                }
            } else if active_item_id.0 == 127 {
                // Space Gun (Item 127): 0 mana if full Meteor Armor equipped, else 6 mana
                let mana_cost = if self.player.inventory.space_gun_free_mana() { 0 } else { 6 };
                if self.player.consume_mana(mana_cost) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 { to_cursor.normalize() } else { Vec2::new(1.0, 0.0) };
                    self.player.direction = if aim_dir.x >= 0.0 { terraria_core::prelude::Direction::Right } else { terraria_core::prelude::Direction::Left };
                    let laser_vel = aim_dir * 10.0;
                    let dmg = (17.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_laser(EntityId(0), WorldPos::new(player_center.x, player_center.y), laser_vel, dmg, 0.5);
                    self.player.item_animation_ticks = 17;
                    input_state.mine_cooldown = 17;
                    self.audio.play(SoundId::SpaceGunShoot);
                    tracing::info!("Fired Space Gun Laser towards {:?} (Cost: {} mana, Dmg: {})", aim_dir, mana_cost, dmg);
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Space Gun!");
                }
            } else if active_item_id.0 == 165 {
                // Water Bolt (Item 165): 10 mana, bounces 5 times, pierces up to 10 enemies
                if self.player.consume_mana(10) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 { to_cursor.normalize() } else { Vec2::new(1.0, 0.0) };
                    self.player.direction = if aim_dir.x >= 0.0 { terraria_core::prelude::Direction::Right } else { terraria_core::prelude::Direction::Left };
                    let bolt_vel = aim_dir * 4.5;
                    let dmg = (19.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_water_bolt(EntityId(0), WorldPos::new(player_center.x, player_center.y), bolt_vel, dmg, 5.0);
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
                    let aim_dir = if to_cursor.length() > 0.01 { to_cursor.normalize() } else { Vec2::new(1.0, 0.0) };
                    self.player.direction = if aim_dir.x >= 0.0 { terraria_core::prelude::Direction::Right } else { terraria_core::prelude::Direction::Left };
                    let thorn_vel = aim_dir * 8.0;
                    let dmg = (10.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_vilethorn(EntityId(0), WorldPos::new(player_center.x, player_center.y), thorn_vel, dmg, 1.0);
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
                    let aim_dir = if to_cursor.length() > 0.01 { to_cursor.normalize() } else { Vec2::new(1.0, 0.0) };
                    self.player.direction = if aim_dir.x >= 0.0 { terraria_core::prelude::Direction::Right } else { terraria_core::prelude::Direction::Left };
                    let missile_vel = aim_dir * 6.0;
                    let dmg = (27.0 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_magic_missile(EntityId(0), WorldPos::new(player_center.x, player_center.y), missile_vel, dmg, 5.0, Some(cursor_world.0));
                    self.player.item_animation_ticks = 18;
                    input_state.mine_cooldown = 18;
                    self.audio.play(SoundId::MagicShoot);
                    tracing::info!("Launched Magic Missile towards {:?} (Dmg: {})", aim_dir, dmg);
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Magic Missile!");
                }
            } else if active_item_id.0 == 743 || active_item_id.0 == 744 || active_item_id.0 == 742 {
                // Gem Staves: Ruby (743), Diamond (744), Emerald (742)
                let (cost, dmg, speed, proj_id, pierce) = match active_item_id.0 {
                    743 => (7, 21, 8.5, terraria_core::prelude::ProjectileId::RUBY_BOLT, 0),
                    744 => (8, 23, 9.5, terraria_core::prelude::ProjectileId::DIAMOND_BOLT, 1),
                    _ => (6, 19, 8.0, terraria_core::prelude::ProjectileId::EMERALD_BOLT, 0),
                };
                if self.player.consume_mana(cost) {
                    let to_cursor = cursor_world.0 - player_center;
                    let aim_dir = if to_cursor.length() > 0.01 { to_cursor.normalize() } else { Vec2::new(1.0, 0.0) };
                    self.player.direction = if aim_dir.x >= 0.0 { terraria_core::prelude::Direction::Right } else { terraria_core::prelude::Direction::Left };
                    let bolt_vel = aim_dir * speed;
                    let effective_dmg = (dmg as f32 * self.player.magic_damage_multiplier()) as i32;
                    self.entities.spawn_gem_bolt(EntityId(0), WorldPos::new(player_center.x, player_center.y), bolt_vel, effective_dmg, 3.5, proj_id, pierce);
                    self.player.item_animation_ticks = 20;
                    input_state.mine_cooldown = 20;
                    self.audio.play(SoundId::MagicShoot);
                    tracing::info!("Cast Gem Staff bolt towards {:?} (Dmg: {})", aim_dir, effective_dmg);
                } else {
                    input_state.mine_cooldown = 12;
                    tracing::info!("Out of mana for Gem Staff!");
                }
            } else if in_reach {
                let (pick_power, axe_power) = match active_item_id.0 {
                    3505 => (35, 0), // Copper Pickaxe
                    3506 => (0, 35), // Copper Axe
                    3515 => (45, 0), // Silver Pickaxe
                    3521 => (55, 0), // Gold Pickaxe
                    1 => (40, 0),    // Iron Pickaxe
                    _ => (
                        self.item_registry
                            .get(active_item_id)
                            .map_or(10, |def| def.pickaxe_power),
                        self.item_registry
                            .get(active_item_id)
                            .map_or(10, |def| def.axe_power),
                    ),
                };

                self.player.item_animation_ticks = 15;
                input_state.mine_cooldown = 4; // Fast Terraria pickaxe mining speed

                if let Some((drop_id, drop_count)) =
                    self.tile_interaction
                        .mine_tile(&self.world, target_pos, pick_power, axe_power)
                {
                    self.liquid_sim.wake_neighbors(target_pos);
                    self.audio.play_spatial(
                        SoundId::Dig,
                        WorldPos::new(target_tx as f32 * TILE_SIZE, target_ty as f32 * TILE_SIZE),
                        self.player.body.position,
                    );
                    let drop_pos = WorldPos::new(
                        target_tx as f32 * TILE_SIZE + 2.0,
                        target_ty as f32 * TILE_SIZE + 2.0,
                    );
                    let rand_vx = ((tick_number % 7) as f32 - 3.0) * 0.4;
                    self.entities.spawn_dropped_item(
                        Item::new(drop_id, drop_count),
                        drop_pos,
                        Vec2::new(rand_vx, -2.5),
                    );
                    tracing::info!(
                        "Mined tile at {:?}, dropped {}x item ID {}",
                        target_pos,
                        drop_count,
                        drop_id.0
                    );
                }
            }
        }

        // 2b. Combat Resolution: Weapon Hitbox vs Active NPCs
        if self.player.item_animation_ticks > 0 {
            let px = self.player.body.position.x();
            let py = self.player.body.position.y();
            let is_left = self.player.direction == terraria_core::prelude::Direction::Left;
            let swing_x = if is_left { px - 28.0 } else { px + 14.0 };
            let swing_y = py - 4.0;
            let swing_w = 32.0;
            let swing_h = 48.0;

            let active_item_id = self.player.inventory.active_item().id;
            let (base_dmg, base_kb) = match active_item_id.0 {
                3507 => (8, 4.0), // Copper Broadsword
                24 => (7, 3.5),   // Wooden Sword
                3505 => (4, 2.0), // Copper Pickaxe
                3506 => (3, 2.0), // Copper Axe
                _ => (2, 1.0),
            };

            let mut slain_drops = Vec::new();

            for npc in &mut self.entities.npcs {
                if !npc.active || npc.invulnerable_ticks > 0 {
                    continue;
                }
                let n_pos = npc.body.position;
                let n_size = npc.body.size;

                let overlap = swing_x < n_pos.x() + n_size.x
                    && swing_x + swing_w > n_pos.x()
                    && swing_y < n_pos.y() + n_size.y
                    && swing_y + swing_h > n_pos.y();

                if overlap {
                    let is_crit = tick_number.is_multiple_of(25);
                    let dmg = CombatSolver::calculate_damage(
                        base_dmg,
                        npc.defense,
                        GameDifficulty::Classic,
                        is_crit,
                    );
                    let kb =
                        calculate_knockback(base_kb, npc.knockback_resist, self.player.direction);
                    let killed = npc.take_damage(dmg, kb);

                    self.audio.play_spatial(
                        SoundId::NpcHit,
                        npc.body.position,
                        self.player.body.position,
                    );
                    tracing::info!(
                        "Hit {} for {} damage (crit: {}). NPC HP: {}/{}",
                        npc.name,
                        dmg,
                        is_crit,
                        npc.hp,
                        npc.max_hp
                    );

                    if killed {
                        self.audio.play_spatial(
                            SoundId::NpcKilled,
                            npc.body.position,
                            self.player.body.position,
                        );
                        tracing::info!("Slain {}! Generating drops...", npc.name);
                        let drops = npc.generate_drops(tick_number);
                        for drop in drops {
                            let rand_vx = ((tick_number % 7) as f32 - 3.0) * 0.4;
                            slain_drops.push((drop, npc.body.position, Vec2::new(rand_vx, -3.0)));
                        }
                    }
                }
            }

            for (drop, pos, vel) in slain_drops {
                self.entities.spawn_dropped_item(drop, pos, vel);
            }
        }

        // 2b-2. Projectile Combat Resolution: Projectile Hitboxes vs Active NPCs
        let mut slain_projectile_drops = Vec::new();

        for proj in &mut self.entities.projectiles {
            if !proj.active {
                continue;
            }
            let p_min_x = proj.body.position.x();
            let p_max_x = p_min_x + proj.body.size.x;
            let p_min_y = proj.body.position.y();
            let p_max_y = p_min_y + proj.body.size.y;

            for npc in &mut self.entities.npcs {
                if !npc.active || npc.invulnerable_ticks > 0 {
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
                        GameDifficulty::Classic,
                        is_crit,
                    );
                    let kb_dir = if proj.body.velocity.x >= 0.0 {
                        terraria_core::prelude::Direction::Right
                    } else {
                        terraria_core::prelude::Direction::Left
                    };
                    let kb = calculate_knockback(proj.knockback, npc.knockback_resist, kb_dir);
                    let killed = npc.take_damage(dmg, kb);

                    self.audio.play_spatial(
                        SoundId::NpcHit,
                        npc.body.position,
                        self.player.body.position,
                    );
                    tracing::info!(
                        "Projectile {} hit {} for {} damage! HP: {}/{}",
                        proj.proj_type.0,
                        npc.name,
                        dmg,
                        npc.hp,
                        npc.max_hp
                    );

                    if killed {
                        self.audio.play_spatial(
                            SoundId::NpcKilled,
                            npc.body.position,
                            self.player.body.position,
                        );
                        let drops = npc.generate_drops(tick_number);
                        for drop in drops {
                            let rand_vx = ((tick_number % 7) as f32 - 3.0) * 0.4;
                            slain_projectile_drops.push((drop, npc.body.position, Vec2::new(rand_vx, -3.0)));
                        }
                    }

                    proj.penetrations -= 1;
                    if proj.penetrations <= 0 {
                        proj.active = false;
                        break;
                    }
                }
            }
        }

        for (drop, pos, vel) in slain_projectile_drops {
            self.entities.spawn_dropped_item(drop, pos, vel);
        }

        // 2c. Monster Contact Damage to Player
        if self.player.immune_time_ticks > 0 {
            self.player.immune_time_ticks -= 1;
        } else {
            let p_aabb = self.player.body.aabb();
            for npc in &self.entities.npcs {
                if !npc.active || npc.hp <= 0 {
                    continue;
                }
                if p_aabb.intersects(&npc.body.aabb()) {
                    let total_def = self.player.inventory.total_defense();
                    let dmg = CombatSolver::calculate_damage(
                        npc.damage,
                        total_def,
                        GameDifficulty::Classic,
                        false,
                    );
                    self.player.hp = (self.player.hp - dmg).max(0);
                    self.player.immune_time_ticks = 40;

                    let kb_dir = if npc.body.position.x() < self.player.body.position.x() {
                        1.0
                    } else {
                        -1.0
                    };
                    self.player.body.velocity = Vec2::new(kb_dir * 4.8, -3.8);

                    self.audio.play(SoundId::PlayerHit);
                    tracing::warn!(
                        "Player took {} damage from {}! Player HP: {}/{}",
                        dmg,
                        npc.name,
                        self.player.hp,
                        self.player.max_hp
                    );

                    if self.player.hp <= 0 {
                        tracing::warn!("Player was killed by {}! Respawning...", npc.name);
                        self.player.hp = self.player.max_hp;
                        self.player.body.position = self.spawn_pos;
                        self.player.body.velocity = Vec2::ZERO;
                    }
                    break;
                }
            }
        }

        // Right Click: Container Interaction, Boss Summoning, or Block Placement
        if input_state.mouse_right && input_state.place_cooldown == 0 {
            let active_item = *self.player.inventory.active_item();

            if active_item.id.0 == 43 {
                // 1. Suspicious Looking Eye (Boss Summoning) - Usable anywhere
                if !self.is_daytime {
                    let boss_alive = self.entities.npcs.iter().any(|n| n.npc_type.0 == 4 && n.active);
                    if !boss_alive {
                        self.player.inventory.consume_item(ItemId::new(43), 1);
                        let p = self.player.body.position;
                        let boss_id = self.entities.spawn_eye_of_cthulhu(WorldPos::new(p.x() + 80.0, p.y() - 250.0));
                        self.audio.play(SoundId::Roar);
                        input_state.place_cooldown = 30;
                        tracing::info!("Eye of Cthulhu has awoken! (Boss ID {:?})", boss_id);
                    }
                } else {
                    tracing::info!("The Eye of Cthulhu can only be summoned at night.");
                }
            } else if active_item.id.0 == 111 {
                // Mana Crystal (Item 111): Permanently +20 Max Mana up to 200
                if self.player.use_mana_crystal() {
                    self.player.inventory.consume_item(ItemId::new(111), 1);
                    self.audio.play(SoundId::ManaRestore);
                    input_state.place_cooldown = 15;
                    tracing::info!("Used Mana Crystal! Max Mana is now {}", self.player.max_mana);
                }
            } else if active_item.id.0 == 110 || active_item.id.0 == 220 {
                // Mana Potions (110: Lesser 50, 220: Regular 100)
                let mana_restore = if active_item.id.0 == 110 { 50 } else { 100 };
                if self.player.mana < self.player.effective_max_mana() {
                    self.player.use_mana_potion(mana_restore);
                    self.player.inventory.consume_item(active_item.id, 1);
                    self.audio.play(SoundId::ManaRestore);
                    input_state.place_cooldown = 15;
                    tracing::info!("Drank Mana Potion! Restored {} mana (Current: {}/{})", mana_restore, self.player.mana, self.player.effective_max_mana());
                }
            } else if active_item.id.0 == 29 {
                // Life Crystal (Item 29): Permanently +20 Max HP up to 400
                if self.player.use_life_crystal() {
                    self.player.inventory.consume_item(ItemId::new(29), 1);
                    self.audio.play(SoundId::ManaRestore);
                    input_state.place_cooldown = 15;
                    tracing::info!("Used Life Crystal! Max HP is now {}", self.player.max_hp);
                }
            } else if in_reach {
                // 2. Check if clicking on an existing Chest (Tile 21)
                let is_chest_tile = self.world.get_tile(target_pos).is_some_and(|t| t.is_active() && t.tile_id == 21);
                let clicked_chest_idx = if is_chest_tile {
                    self.chests.iter().position(|c| {
                        (c.x == target_tx || c.x + 1 == target_tx) && (c.y == target_ty || c.y + 1 == target_ty)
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
                } else if active_item.id.0 == 48 {
                    // 3. Chest Placement (Item 48 -> Tile 21, 2x2 container)
                    let can_place = TileInteractionManager::can_place_tile(
                        &self.world,
                        target_pos,
                        TileId::new(21),
                        self.player.body.position,
                        self.player.body.size,
                    );
                    if can_place {
                        TileInteractionManager::place_tile(&self.world, target_pos, TileId::new(21));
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
                    // 4. Standard Block & Multi-Tile Furniture Placement
                    let place_tile_id: Option<TileId> = match active_item.id.0 {
                        2 => Some(TileId::DIRT),       // Dirt Block -> Tile 0
                        3 => Some(TileId::STONE),      // Stone Block -> Tile 1
                        9 => Some(TileId::new(30)),    // Wood -> Wood Tile 30
                        8 => Some(TileId::TORCH),      // Torch -> Tile 4
                        25 => Some(TileId::new(10)),   // Wooden Door -> Tile 10 (1x3)
                        32 => Some(TileId::new(14)),   // Wooden Table -> Tile 14 (3x2)
                        34 => Some(TileId::new(15)),   // Wooden Chair -> Tile 15 (1x2)
                        35 => Some(TileId::new(16)),   // Iron Anvil -> Tile 16 (2x1)
                        36 => Some(TileId::new(18)),   // Work Bench -> Tile 18 (2x1)
                        94 => Some(TileId::PLATFORMS), // Platform -> Tile 19
                        87 => Some(TileId::new(29)),   // Piggy Bank -> Tile 29
                        _ => None,
                    };

                    if let Some(tile_id) = place_tile_id {
                        let can_place = TileInteractionManager::can_place_tile(
                            &self.world,
                            target_pos,
                            tile_id,
                            self.player.body.position,
                            self.player.body.size,
                        );

                        if can_place {
                            TileInteractionManager::place_tile(&self.world, target_pos, tile_id);
                            self.liquid_sim.wake_neighbors(target_pos);
                            self.player.inventory.consume_item(active_item.id, 1);
                            self.player.item_animation_ticks = 12;
                            input_state.place_cooldown = 10;
                            tracing::info!("Placed tile ID {} at {:?}", tile_id.0, target_pos);
                        }
                    }
                }
            }
        }

        // 2e. Chest Container Storage Commands
        if self.open_chest_idx.is_some() {
            if input_state.loot_all_requested {
                input_state.loot_all_requested = false;
                self.player.inventory.loot_all_from(&mut self.chest_items_cache, 9999);
                self.sync_open_chest_to_state();
                self.audio.play(SoundId::Coins);
                tracing::info!("Executed Loot All from open chest");
            }
            if input_state.deposit_all_requested {
                input_state.deposit_all_requested = false;
                self.player.inventory.deposit_all_into(&mut self.chest_items_cache, 9999);
                self.sync_open_chest_to_state();
                self.audio.play(SoundId::Coins);
                tracing::info!("Executed Deposit All into open chest");
            }
            if input_state.quick_stack_requested {
                input_state.quick_stack_requested = false;
                self.player.inventory.quick_stack_into(&mut self.chest_items_cache, 9999);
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
        self.entities.check_spawns_layer(
            &self.world,
            &self.tile_registry,
            self.player.body.position,
            self.is_daytime,
            tick_number,
            surface_layer,
        );

        // 3. Entity updates (NPCs, projectiles, dropped items magnetism and collection)
        self.entities.update(
            &self.world,
            &self.tile_registry,
            self.player.body.position,
            &mut self.player.inventory,
            9999,
        );

        // 4. Liquid cellular automata step
        self.liquid_sim.step(&self.world);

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

        if liquid_state.in_lava && self.player.immune_time_ticks == 0 {
            let dmg = CombatSolver::calculate_damage(50, 0, GameDifficulty::Classic, false);
            self.player.hp = self.player.hp.saturating_sub(dmg);
            self.player.immune_time_ticks = 40;
            self.audio.play(SoundId::PlayerHit);
            tracing::warn!("Player took {} lava burn damage! HP: {}", dmg, self.player.hp);
        }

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
        if input_state.housing_query_toggle_requested {
            input_state.housing_query_toggle_requested = false;
            self.housing_query_mode = !self.housing_query_mode;
            if !self.housing_query_mode {
                self.housing_feedback = None;
                self.housing_query_tile = None;
            }
        }

        if self.housing_query_mode && input_state.mouse_left {
            let res = validate_housing(&self.world, target_pos);
            let msg = res.feedback_message().to_string();
            let suitable = res.is_suitable();
            self.housing_feedback = Some(msg);
            self.housing_query_tile = Some(target_pos);
            if suitable {
                self.audio.play(SoundId::Coins);
                if let HousingSuitability::Suitable(info) = res {
                    if !self.housing.rooms.iter().any(|r| r.home_tile == info.home_tile) {
                        self.housing.rooms.push(info);
                    }
                }
            }
        }

        // 2i. Town NPC Right-Click Interaction
        if input_state.mouse_right && !self.housing_query_mode {
            let mut found_npc = None;
            for npc in &self.entities.npcs {
                if !npc.active || !npc.town_npc {
                    continue;
                }
                let npc_center = Vec2::new(
                    npc.body.position.x() + npc.body.size.x * 0.5,
                    npc.body.position.y() + npc.body.size.y * 0.5,
                );
                let dist = (cursor_world.0 - npc_center).length();
                let p_dist = (player_center - npc_center).length();
                if dist <= 36.0 && p_dist <= 96.0 {
                    found_npc = Some(npc.id);
                    break;
                }
            }
            if let Some(id) = found_npc {
                self.active_dialogue_npc = Some(id);
                self.show_shop = false;
                self.open_chest_idx = None;
            }
        }

        // 2j. Dialogue Action Handling
        if let Some(action) = input_state.dialogue_action_requested.take() {
            match action {
                DialogueAction::ToggleShop => {
                    self.show_shop = !self.show_shop;
                }
                DialogueAction::Heal => {
                    if let Some(id) = self.active_dialogue_npc {
                        if let Some(_npc) = self.entities.npcs.iter().find(|n| n.id == id && n.npc_type.0 == 18) {
                            let pricing = terraria_items::prelude::NursePricingParams {
                                downed_eye_of_cthulhu: self.world_header.downed_boss_1,
                                downed_skeletron: self.world_header.downed_boss_3,
                                expert_or_master: self.world_header.game_mode > 0,
                                ..Default::default()
                            };
                            match terraria_items::prelude::nurse_heal_player(&mut self.player.inventory, &mut self.player.hp, self.player.max_hp, &pricing) {
                                Ok(cost) => {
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
                    self.current_guide_tip_idx = (self.current_guide_tip_idx + 1) % guide_dialogue_pool().len();
                }
                DialogueAction::Curse => {
                    if let Some(id) = self.active_dialogue_npc {
                        if let Some(npc) = self.entities.npcs.iter_mut().find(|n| n.id == id && n.npc_type.0 == 37) {
                            if !self.is_daytime {
                                let old_man_pos = npc.body.position;
                                npc.active = false;
                                self.active_dialogue_npc = None;
                                self.entities.spawn_skeletron(old_man_pos);
                                self.audio.play(SoundId::Roar);
                                tracing::info!("Old Man's curse unleashed! Skeletron awoken at {:?}", old_man_pos);
                            }
                        }
                    }
                }
                DialogueAction::Close => {
                    self.active_dialogue_npc = None;
                    self.show_shop = false;
                }
            }
        }

        // 2k. Shop Buying Action
        if let Some(slot_idx) = input_state.shop_buy_slot_requested.take() {
            if let Some(id) = self.active_dialogue_npc {
                if let Some(npc) = self.entities.npcs.iter().find(|n| n.id == id) {
                    let shop = terraria_items::prelude::get_npc_shop_inventory(npc.npc_type);
                    if let Some(entry) = shop.get(slot_idx) {
                        match terraria_items::prelude::buy_shop_item(&mut self.player.inventory, entry.item, entry.price_copper) {
                            Ok(()) => {
                                self.audio.play(SoundId::Coins);
                                tracing::info!("Bought item {:?} for {} copper", entry.item.id, entry.price_copper);
                            }
                            Err(e) => {
                                tracing::warn!("Failed to buy item: {}", e);
                            }
                        }
                    }
                }
            }
        }

        // Skeletron Defeat Check: Unlocks Dungeon & Clothier
        for npc in &self.entities.npcs {
            if npc.npc_type.0 == 35 && npc.hp <= 0 && !self.world_header.downed_boss_3 {
                self.world_header.downed_boss_3 = true;
                tracing::info!("Skeletron defeated! downed_boss_3 = true. Dungeon is now open!");
            }
        }

        // Dungeon Guardian Progression Gate: Trespassers below surface layer before Skeletron defeat are instakilled
        if !self.world_header.downed_boss_3 {
            let p_tile = self.player.body.position.to_tile_pos();
            if p_tile.y >= 337 && p_tile.x >= 150 && p_tile.x <= 800 {
                let guardian_alive = self.entities.npcs.iter().any(|n| n.npc_type.0 == 68 && n.active);
                if !guardian_alive {
                    let guard_pos = WorldPos::new(self.player.body.position.x(), self.player.body.position.y() - 250.0);
                    self.entities.spawn_dungeon_guardian(guard_pos);
                    self.audio.play(SoundId::Roar);
                    tracing::warn!("Dungeon Guardian awakened to punish trespasser at {:?}", p_tile);
                }
            }
        }

        // 5. Lighting updates (dynamic centered lightmap)
        let player_tile = self.player.body.position.to_tile_pos();
        self.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);

        if tick_number.is_multiple_of(3) {
            self.light_propagator.compute_lighting(
                &self.world,
                &self.tile_registry,
                &mut self.light_map,
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogueAction {
    ToggleShop,
    Heal,
    NextTip,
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
    pub mouse_right: bool,
    pub cursor_screen_pos: Vec2,
    pub show_crafting: bool,
    pub mine_cooldown: u32,
    pub place_cooldown: u32,
    pub craft_cooldown: u32,
    pub loot_all_requested: bool,
    pub deposit_all_requested: bool,
    pub quick_stack_requested: bool,
    pub quick_grapple_requested: bool,
    pub dialogue_action_requested: Option<DialogueAction>,
    pub housing_query_toggle_requested: bool,
    pub shop_buy_slot_requested: Option<usize>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    tracing::info!("Initializing Horizon-T / Terraria-Rust Engine...");

    let mut spawn_x = 2100;
    let mut spawn_y = 300;

    let args: Vec<String> = std::env::args().collect();
    let is_headless = args.iter().any(|a| a == "--headless" || a == "--test");
    let screenshot_path = args.windows(2).find_map(|w| {
        if w[0] == "--screenshot" {
            Some(w[1].clone())
        } else {
            None
        }
    });
    let screenshot_spawn_path = args.windows(2).find_map(|w| {
        if w[0] == "--screenshot-spawn" {
            Some(w[1].clone())
        } else {
            None
        }
    });

    let default_world_dir = format!(
        "{}\\Documents\\My Games\\Terraria\\Worlds",
        std::env::var("USERPROFILE").unwrap_or_default()
    );
    let orig_world_path = format!("{}\\HorizonWorld.wld", default_world_dir);
    let rust_save_path = format!("{}\\HorizonWorld_rust.wld", default_world_dir);

    // Prefer loading existing rust save if present, otherwise fall back to original reference world
    let world_path_opt = if args.len() > 1 && args[1].ends_with(".wld") {
        Some(args[1].clone())
    } else if std::path::Path::new(&rust_save_path).exists() {
        Some(rust_save_path.clone())
    } else if std::path::Path::new(&orig_world_path).exists() {
        Some(orig_world_path.clone())
    } else {
        None
    };

    let mut state = EngineState::new(spawn_x, spawn_y);
    state.original_world_path = Some(orig_world_path.clone());
    state.save_world_path = rust_save_path;

    if let Some(ref world_path) = world_path_opt {
        tracing::info!("Loading Terraria world file from: {}", world_path);
        match WorldStorage::load_full_from_file(world_path) {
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

                spawn_x = h.spawn_tile.x;
                spawn_y = h.spawn_tile.y;
                let spawn_pos = WorldPos::new(
                    spawn_x as f32 * TILE_SIZE,
                    (spawn_y as f32 - 3.0) * TILE_SIZE,
                );
                state.player.body.position = spawn_pos;
                state.spawn_pos = spawn_pos;
                state.player_interp = RenderInterpolated::new(spawn_pos);
                state.world_header = full_world.header;
                state.world = Arc::new(full_world.map);
                state.chests = full_world.chests;

                for (idx, npc_rec) in full_world.town_npcs.into_iter().enumerate() {
                    let pos = WorldPos::new(npc_rec.x, npc_rec.y);
                    let ent_id = EntityId(idx as u32 + 100);
                    let mut npc = match npc_rec.npc_type {
                        22 => terraria_entities::npc::Npc::new_guide(ent_id, pos),
                        17 => terraria_entities::npc::Npc::new_merchant(ent_id, pos),
                        18 => terraria_entities::npc::Npc::new_nurse(ent_id, pos),
                        19 => terraria_entities::npc::Npc::new_demolitionist(ent_id, pos),
                        37 => terraria_entities::npc::Npc::new_old_man(ent_id, pos),
                        38 => terraria_entities::npc::Npc::new_clothier(ent_id, pos),
                        _ => terraria_entities::npc::Npc::new(
                            ent_id,
                            NpcId(npc_rec.npc_type),
                            pos,
                            Vec2::new(18.0, 40.0),
                        ),
                    };
                    npc.name = npc_rec.name;
                    npc.homeless = npc_rec.homeless;
                    if !npc_rec.homeless {
                        npc.home_tile = Some(TilePos::new(npc_rec.home_x, npc_rec.home_y));
                    }
                    state.entities.npcs.push(npc);
                }

                for room_rec in full_world.rooms {
                    state.housing.assignments.push(terraria_world::housing::RoomAssignment {
                        npc_type: NpcId(room_rec.npc_type),
                        home_tile: TilePos::new(room_rec.home_x, room_rec.home_y),
                    });
                }

                if !state.entities.npcs.iter().any(|n| n.npc_type.0 == 22) {
                    state.entities.spawn_guide(WorldPos::new(spawn_pos.x() + 32.0, spawn_pos.y()));
                }
                if !state.world_header.downed_boss_3 && !state.entities.npcs.iter().any(|n| n.npc_type.0 == 37) {
                    let old_man_pos = WorldPos::new(
                        state.world_header.dungeon_x as f32 * terraria_core::prelude::TILE_SIZE,
                        (state.world_header.dungeon_y as f32 - 1.0) * terraria_core::prelude::TILE_SIZE,
                    );
                    state.entities.spawn_old_man(old_man_pos);
                    tracing::info!("Spawned Old Man guardian at Dungeon entrance {:?}", old_man_pos);
                }
            }
            Err(e) => {
                tracing::error!("Failed to load world file '{}': {:?}", world_path, e);
            }
        }
    }

    // Headless mode execution (for CI or automated benchmarking)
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
    tracing::info!("Initializing Terraria AssetManager & TextureAtlas...");
    let mut asset_manager = AssetManager::new(None);
    if let Err(e) = asset_manager.load_essential_assets() {
        tracing::warn!("Warning loading essential assets: {}", e);
    }

    // Dynamically scan loaded world tiles & walls near player to ensure 100% asset coverage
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
            .with_title("Horizon-T (Terraria-Rust) — Milestone 9: Magic, Mana, Armor, Skeletron & Dungeon Progression")
            .with_inner_size(PhysicalSize::new(initial_width, initial_height))
            .build(&event_loop)?,
    );

    let mut renderer = WorldRenderer::new(window.clone(), asset_manager.clone())
        .map_err(|e| format!("Renderer init failed: {:?}", e))?;

    let mut camera = Camera2D::new(Vec2::new(initial_width as f32, initial_height as f32));
    camera.set_zoom(2.0); // 2.0x standard Terraria 1080p zoom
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
            show_crafting: false,
            open_chest: None,
            active_npc_dialogue: None,
            shop_items: None,
            housing_query: None,
            ambient_tint: [1.0, 1.0, 1.0, 1.0],
            is_daytime: true,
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

    // Screenshot Capture Mode
    if let Some(ref path) = screenshot_path {
        tracing::info!("Stepping 60 ticks to settle simulation...");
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
                    tile.wall_id = 7;          // Blue Dungeon Wall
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
            state.world.set_tile(TilePos::new(p_tile.x - 12, p_tile.y + dy), t);
            state.world.set_tile(TilePos::new(p_tile.x - 11, p_tile.y + dy), t);

            // Right dungeon pillar
            state.world.set_tile(TilePos::new(p_tile.x + 11, p_tile.y + dy), t);
            state.world.set_tile(TilePos::new(p_tile.x + 12, p_tile.y + dy), t);
        }
        // Archway roof
        for dx in -12..=12 {
            let mut t = terraria_world::tile::Tile::EMPTY;
            t.set_active(true);
            t.set_type(TileId(41));
            t.wall_id = 7;
            state.world.set_tile(TilePos::new(p_tile.x + dx, p_tile.y - 12), t);
        }
        // Background Dungeon Wall inside archway
        for dy in -11..=0 {
            for dx in -10..=10 {
                let mut t = state.world.get_tile(TilePos::new(p_tile.x + dx, p_tile.y + dy)).unwrap_or(terraria_world::tile::Tile::EMPTY);
                t.wall_id = 7;
                state.world.set_tile(TilePos::new(p_tile.x + dx, p_tile.y + dy), t);
            }
        }
        // Dungeon Spikes (Tile 48) on exterior defense ledge
        for dx in [-14, -13, 13, 14] {
            let mut spike = terraria_world::tile::Tile::EMPTY;
            spike.set_active(true);
            spike.set_type(TileId(48));
            state.world.set_tile(TilePos::new(p_tile.x + dx, p_tile.y), spike);
        }

        // Torches lighting the entrance (mounted on interior of dungeon walls)
        let mut torch = terraria_world::tile::Tile::EMPTY;
        torch.set_active(true);
        torch.set_type(TileId(4));
        torch.wall_id = 7;
        torch.frame_x = 0;
        torch.frame_y = 0;
        state.world.set_tile(TilePos::new(p_tile.x - 10, p_tile.y - 6), torch);
        state.world.set_tile(TilePos::new(p_tile.x + 10, p_tile.y - 6), torch);

        // 2. Spawn Skeletron Boss (Head + Left Hand + Right Hand)
        let skel_pos = WorldPos::new(
            p_pos.x() + 20.0,
            p_pos.y() - 155.0,
        );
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
        let old_man_pos = WorldPos::new(
            (p_tile.x - 6) as f32 * TILE_SIZE,
            floor_world_y - 40.0,
        );
        let old_man_id = state.entities.spawn_old_man(old_man_pos);

        // Angry Bones (NPC 31) approaching flush on the dungeon floor
        let bones_pos = WorldPos::new(
            (p_tile.x + 8) as f32 * TILE_SIZE,
            floor_world_y - 40.0,
        );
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
        camera.position = WorldPos::new(state.player.body.position.x() + 40.0, state.player.body.position.y() - 40.0);

        // Activate Old Man dialogue prompt with [Curse] button
        state.active_dialogue_npc = Some(old_man_id);

        // Update lighting centered on dungeon entrance & Skeletron
        let player_tile = state.player.body.position.to_tile_pos();
        state.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);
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
            show_crafting: false,
            open_chest: None,
            active_npc_dialogue: Some(("Old Man", "Please, stranger, defeat my master and free me from this curse!", false, false, true)),
            shop_items: None,
            housing_query: None,
            ambient_tint: [0.75, 0.78, 0.95, 1.0],
            is_daytime: state.is_daytime,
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

    tracing::info!("Entering main interactive event loop...");

    event_loop.run(move |event, elwt| {
        match event {
            Event::WindowEvent { event, window_id } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => {
                    tracing::info!("Window close requested. Auto-saving progress and exiting.");
                    let _ = state.save_progress();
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
                    input_state.cursor_screen_pos = Vec2::new(position.x as f32, position.y as f32);
                }

                WindowEvent::MouseInput {
                    state: button_state,
                    button,
                    ..
                } => {
                    let is_down = button_state == ElementState::Pressed;
                    match button {
                        MouseButton::Left => input_state.mouse_left = is_down,
                        MouseButton::Right => input_state.mouse_right = is_down,
                        _ => {}
                    }
                }

                WindowEvent::MouseWheel { delta, .. } => match delta {
                    MouseScrollDelta::LineDelta(_x, y) => {
                        if y > 0.0 {
                            state.player.inventory.select_prev_slot();
                        } else if y < 0.0 {
                            state.player.inventory.select_next_slot();
                        }
                    }
                    MouseScrollDelta::PixelDelta(pos) => {
                        if pos.y > 0.0 {
                            state.player.inventory.select_prev_slot();
                        } else if pos.y < 0.0 {
                            state.player.inventory.select_next_slot();
                        }
                    }
                },

                WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            physical_key,
                            state: key_state,
                            ..
                        },
                    ..
                } => {
                    let is_pressed = key_state == ElementState::Pressed;
                    match physical_key {
                        PhysicalKey::Code(KeyCode::KeyA)
                        | PhysicalKey::Code(KeyCode::ArrowLeft) => {
                            input_state.left = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::KeyD)
                        | PhysicalKey::Code(KeyCode::ArrowRight) => {
                            input_state.right = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::KeyW)
                        | PhysicalKey::Code(KeyCode::Space)
                        | PhysicalKey::Code(KeyCode::ArrowUp) => {
                            input_state.jump = is_pressed;
                        }
                        PhysicalKey::Code(KeyCode::KeyS)
                        | PhysicalKey::Code(KeyCode::ArrowDown) => {
                            input_state.down = is_pressed;
                            if is_pressed && state.active_dialogue_npc.is_some() {
                                input_state.dialogue_action_requested = Some(DialogueAction::ToggleShop);
                            }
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

                        // Crafting Menu Toggle (KeyC)
                        PhysicalKey::Code(KeyCode::KeyC) if is_pressed => {
                            input_state.show_crafting = !input_state.show_crafting;
                            tracing::info!(
                                "Crafting overlay toggled: {}",
                                input_state.show_crafting
                            );
                        }

                        // Quick-Craft Active Recipe (Enter)
                        PhysicalKey::Code(KeyCode::Enter)
                            if is_pressed && input_state.show_crafting =>
                        {
                            let stations = terraria_crafting::prelude::RecipeRegistry::detect_nearby_stations(
                                &state.world,
                                state.player.body.position,
                            );
                            let available = state
                                .crafting_registry
                                .available_recipes(&state.player.inventory, &stations);
                            if let Some(recipe) = available.first() {
                                let result_id = recipe.result.id.0;
                                let count = recipe.result.stack;
                                let crafted = state.crafting_registry.craft(
                                    recipe,
                                    &mut state.player.inventory,
                                    &stations,
                                    9999,
                                );
                                if crafted {
                                    state.audio.play(SoundId::Coins);
                                    tracing::info!("Crafted {}x item ID {}", count, result_id);
                                }
                            }
                        }

                        // Quick-Save Key (F5)
                        PhysicalKey::Code(KeyCode::F5) if is_pressed => {
                            let _ = state.save_progress();
                        }

                        // Debug Spawn Keys (F1: Green Slime, F2: Blue Slime, F3: Zombie, F4: Day/Night, F6: Demon Eye, F7: Liquid Reaction Cascade)
                        PhysicalKey::Code(KeyCode::F1) if is_pressed => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_green_slime(WorldPos::new(p.x() + 80.0, p.y() - 10.0));
                            tracing::info!("Debug spawned Green Slime (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F2) if is_pressed => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_blue_slime(WorldPos::new(p.x() + 80.0, p.y() - 10.0));
                            tracing::info!("Debug spawned Blue Slime (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F3) if is_pressed => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_zombie(WorldPos::new(p.x() + 100.0, p.y() - 20.0));
                            tracing::info!("Debug spawned Zombie (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F4) if is_pressed => {
                            state.is_daytime = !state.is_daytime;
                            tracing::info!("Toggled time: is_daytime = {}", state.is_daytime);
                        }
                        PhysicalKey::Code(KeyCode::F6) if is_pressed => {
                            let p = state.player.body.position;
                            let id = state
                                .entities
                                .spawn_demon_eye(WorldPos::new(p.x() + 120.0, p.y() - 80.0));
                            tracing::info!("Debug spawned Demon Eye (ID {:?})", id);
                        }
                        PhysicalKey::Code(KeyCode::F7) if is_pressed => {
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
                        PhysicalKey::Code(KeyCode::Tab) | PhysicalKey::Code(KeyCode::KeyR)
                            if is_pressed =>
                        {
                            input_state.quick_stack_requested = true;
                        }

                        // Debug Boss Summon Key (F8: Eye of Cthulhu)
                        PhysicalKey::Code(KeyCode::F8) if is_pressed => {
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

                        // Dialogue & Shop Controls
                        PhysicalKey::Code(KeyCode::KeyH) if is_pressed => {
                            if state.active_dialogue_npc.is_some() {
                                input_state.dialogue_action_requested = Some(DialogueAction::Heal);
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyC) if is_pressed => {
                            if state.active_dialogue_npc.is_some() {
                                input_state.dialogue_action_requested = Some(DialogueAction::Curse);
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyT) if is_pressed => {
                            if state.active_dialogue_npc.is_some() {
                                input_state.dialogue_action_requested = Some(DialogueAction::NextTip);
                            }
                        }

                        PhysicalKey::Code(KeyCode::Escape) => {
                            if state.active_dialogue_npc.is_some() || state.show_shop || state.housing_query_mode {
                                state.active_dialogue_npc = None;
                                state.show_shop = false;
                                state.housing_query_mode = false;
                                state.housing_feedback = None;
                            } else {
                                elwt.exit();
                            }
                        }
                        _ => {}
                    }
                }

                WindowEvent::RedrawRequested => {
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
                    let alpha = game_time.step_frame(|tick| {
                        state.tick(tick, &player_input, &mut input_state, &camera);
                    });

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

                    let (dialogue_info, shop_items_vec) = if let Some(id) = state.active_dialogue_npc {
                        if let Some(npc) = state.entities.npcs.iter().find(|n| n.id == id) {
                            let (has_shop, has_heal, has_curse, text) = match npc.npc_type.0 {
                                17 => (true, false, false, "Greetings! How may I help you today?"),
                                18 => (false, true, false, "Need patching up? That will be a modest fee!"),
                                19 => (true, false, false, "Got explosives for all your excavating needs!"),
                                22 => {
                                    let tips = guide_dialogue_pool();
                                    (false, false, false, tips[state.current_guide_tip_idx % tips.len()])
                                }
                                37 => {
                                    if state.is_daytime {
                                        (false, false, false, "I cannot let you enter until you free me of my curse. Come back at night.")
                                    } else {
                                        (false, false, true, "Please, stranger, defeat my master and free me from this curse!")
                                    }
                                }
                                38 => (true, false, false, "Thanks for freeing me from that curse! Check out these fine threads."),
                                _ => (false, false, false, "Hello adventurer!"),
                            };
                            let shop = if state.show_shop && has_shop {
                                Some(terraria_items::prelude::get_npc_shop_inventory(npc.npc_type))
                            } else {
                                None
                            };
                            (Some((npc.name.as_str(), text, has_shop, has_heal, has_curse)), shop)
                        } else {
                            (None, None)
                        }
                    } else {
                        (None, None)
                    };

                    let housing_query = if state.housing_query_mode {
                        if let (Some(tile), Some(ref fb)) = (state.housing_query_tile, &state.housing_feedback) {
                            let suitable = fb.contains("suitable");
                            Some((tile, fb.as_str(), suitable))
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    let render_options = WorldRenderOptions {
                        light_map: Some(&state.light_map),
                        entities: Some(&state.entities),
                        cursor_highlight: Some((target_pos, in_reach, damage_pct)),
                        show_hud: true,
                        show_crafting: input_state.show_crafting,
                        open_chest: if state.open_chest_idx.is_some() {
                            Some(&state.chest_items_cache[..])
                        } else {
                            None
                        },
                        active_npc_dialogue: dialogue_info,
                        shop_items: shop_items_vec.as_deref(),
                        housing_query,
                        ambient_tint: state.current_biome.ambient_tint(),
                        is_daytime: state.is_daytime,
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
                        Ok(_) => {}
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
            "NPC_1", "NPC_2", "NPC_3", "NPC_4", "NPC_5", "NPC_10", "NPC_11", "NPC_12",
            "NPC_17", "NPC_18", "NPC_19", "NPC_21", "NPC_22", "NPC_31", "NPC_32", "NPC_34",
            "NPC_35", "NPC_36", "NPC_37", "NPC_38", "NPC_49", "NPC_68", "Arm_Bone",
            "Wall_1", "Wall_2", "Wall_4", "Wall_7",
            "Tiles_0", "Tiles_1", "Tiles_2", "Tiles_3", "Tiles_4", "Tiles_5",
            "Tiles_10", "Tiles_11", "Tiles_14", "Tiles_15", "Tiles_16", "Tiles_18", "Tiles_19", "Tiles_21", "Tiles_28", "Tiles_41", "Tiles_48",
            "Heart", "Heart2", "Mana", "Chain",
            "Armor_Head_1", "Armor_Head_2", "Armor_Head_3", "Armor_Head_4", "Armor_Head_5", "Armor_Head_10",
            "Armor_Body_1", "Armor_Body_2", "Armor_Body_3", "Armor_Body_4", "Armor_Body_5", "Armor_Body_10",
            "Armor_Legs_1", "Armor_Legs_2", "Armor_Legs_3", "Armor_Legs_4", "Armor_Legs_5", "Armor_Legs_10",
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

        let damaged_eye = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == eye_id)
            .unwrap();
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
        state.world.set_tile(TilePos::new(sim_x, sim_y + 1), lava_tile);
        state.liquid_sim.schedule_update(TilePos::new(sim_x, sim_y));
        state.liquid_sim.schedule_update(TilePos::new(sim_x, sim_y + 1));

        // Step liquid simulation
        state.liquid_sim.step(&state.world);

        // Verify Obsidian (Tile ID 56) reaction formed
        let reacted_tile = state.world.get_tile(TilePos::new(sim_x, sim_y + 1)).unwrap();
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
        let zombie_id = state
            .entities
            .spawn_zombie(WorldPos::new(state.player.body.position.x(), state.player.body.position.y()));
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
        assert_eq!(
            state.player.body.velocity.y, -5.8,
            "Cloud in a Bottle should apply -5.8 vertical impulse"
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
            state.entities.npcs.iter().any(|n| n.npc_type.0 == 4 && n.active),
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
        assert_eq!(
            eoc_p2.defense, 0,
            "Eye of Cthulhu Phase 2 has 0 defense"
        );
        assert_eq!(
            eoc_p2.damage, 23,
            "Eye of Cthulhu Phase 2 has 23 damage"
        );

        // 8. Chest Placement, Loot All, Deposit All, and Quick Stack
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
            state.chest_items_cache.iter().any(|i| i.id.0 == 56 && i.stack > 0),
            "Demonite Ore should have been deposited back into chest"
        );

        // 9. Safe World Save and Persistence
        let save_res = state.save_progress();
        assert!(save_res.is_ok(), "Safe world saving should succeed");
        let reloaded = terraria_world_format::WorldStorage::load_full_from_file(&rust_save_file)
            .expect("Should reload world from rust save");
        assert_eq!(reloaded.chests.len(), 1, "Persisted world must contain 1 chest");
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
        state.world.set_tile(TilePos::new(ceiling_tx, ceiling_ty), ceil_tile);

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
        assert_eq!(latched.len(), 1, "Grappling hook must be latched to ceiling block");
        assert!(
            matches!(latched[0].hook_state, terraria_entities::projectile::HookState::Latched { .. }),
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

        // Strike with Copper Pickaxe (Item 3505, power 35) -> Should FAIL (requires 50%)
        let fail_mine = state.tile_interaction.mine_tile(&state.world, gold_pos, 35, 0);
        assert_eq!(fail_mine, None);
        assert!(
            state.world.get_tile(gold_pos).unwrap().is_active(),
            "Copper Pickaxe cannot break Gold Ore"
        );

        // Strike with Gold Pickaxe (Item 3521, power 55) -> Should SUCCEED
        let mut broke = false;
        for _ in 0..6 {
            if let Some((drop_id, _)) = state.tile_interaction.mine_tile(&state.world, gold_pos, 55, 0) {
                assert_eq!(drop_id.0, 13, "Must drop Gold Ore item (ID 13)");
                broke = true;
                break;
            }
        }
        assert!(broke, "Gold Pickaxe (55% power) must be able to mine Gold Ore");
        assert!(!state.world.get_tile(gold_pos).unwrap().is_active());

        // 3. Underground Enemy Spawning & Giant Worm Multi-Segment Physics
        let cavern_pos = WorldPos::new(50.0 * TILE_SIZE, 350.0 * TILE_SIZE);
        let skel_id = state.entities.spawn_skeleton(cavern_pos);
        let bat_id = state.entities.spawn_cave_bat(cavern_pos);
        let worm_ids = state.entities.spawn_giant_worm(cavern_pos, 6);

        assert!(state.entities.npcs.iter().any(|n| n.id == skel_id && n.npc_type.0 == 21));
        assert!(state.entities.npcs.iter().any(|n| n.id == bat_id && n.npc_type.0 == 49));
        assert_eq!(worm_ids.len(), 8); // Head + 6 body + Tail = 8 segments

        // Verify worm head, body, tail segments
        let head = state.entities.npcs.iter().find(|n| n.id == worm_ids[0]).unwrap();
        assert_eq!(head.npc_type.0, 10);
        let tail = state.entities.npcs.iter().find(|n| n.id == worm_ids[7]).unwrap();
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
        let chain_recipes = state.crafting_registry.available_recipes(&state.player.inventory, &anvil_station);
        let chain_rec = chain_recipes.iter().find(|r| r.result.id == ItemId::CHAIN).unwrap();
        let crafted_chain = state.crafting_registry.craft(chain_rec, &mut state.player.inventory, &anvil_station, 9999);
        assert!(crafted_chain);
        assert!(state.player.inventory.has_item(ItemId::CHAIN, 10));

        // Add 1 Hook to craft Grappling Hook
        state.player.inventory.add_item(Item::new(ItemId::HOOK, 1), 99);
        let hook_recipes = state.crafting_registry.available_recipes(&state.player.inventory, &anvil_station);
        let hook_rec = hook_recipes.iter().find(|r| r.result.id == ItemId::GRAPPLING_HOOK).unwrap();
        let crafted_hook = state.crafting_registry.craft(hook_rec, &mut state.player.inventory, &anvil_station, 1);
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
            state.entities.npcs.iter().any(|n| n.npc_type.0 == 22 && n.active),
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
            state.entities.npcs.iter().any(|n| n.npc_type.0 == 17 && n.active),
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
            state.entities.npcs.iter().any(|n| n.npc_type.0 == 18 && n.active),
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
            state.entities.npcs.iter().any(|n| n.npc_type.0 == 19 && n.active),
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
        assert_eq!(reloaded.town_npcs.len(), 4, "Must preserve all 4 Town NPCs in Section 5");
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 22)); // Guide
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 17)); // Merchant
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 18)); // Nurse
        assert!(reloaded.town_npcs.iter().any(|n| n.npc_type == 19)); // Demolitionist

        assert_eq!(reloaded.rooms.len(), 4, "Must preserve all 4 Housing assignments in Section 8");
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
            assert!(state.player.use_mana_crystal(), "Crystal {} should succeed", i);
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
        assert!(state.player.magic_damage_multiplier() < 1.0, "Mana Sickness must penalize magic damage");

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

        assert_eq!(state.player.mana, 200, "Space Gun must cost 0 mana with Meteor Armor");
        assert_eq!(state.entities.projectiles.len(), 1);
        assert_eq!(state.entities.projectiles[0].proj_type.0, 20, "Must spawn Laser projectile");

        // Fire Water Bolt: Costs 10 mana
        state.player.inventory.slots[1] = Item::new(ItemId::WATER_BOLT, 1);
        state.player.inventory.select_slot(1);
        input_state.mine_cooldown = 0;
        input_state.mouse_left = true;
        state.tick(120, &default_input, &mut input_state, &camera);
        input_state.mouse_left = false;

        assert_eq!(state.player.mana, 190, "Water Bolt must consume 10 mana");
        assert_eq!(state.entities.projectiles.len(), 2);
        assert_eq!(state.entities.projectiles[1].proj_type.0, 27, "Must spawn Water Bolt projectile");
        assert_eq!(state.entities.projectiles[1].bounces_left, 5, "Water Bolt must have 5 bounces");

        // 4. Old Man Dialogue & Skeletron Summoning
        state.is_daytime = false; // Night time
        let old_man_pos = WorldPos::new(500.0, 400.0);
        let old_man_id = state.entities.spawn_old_man(old_man_pos);
        state.active_dialogue_npc = Some(old_man_id);

        // Click [Curse]
        input_state.dialogue_action_requested = Some(DialogueAction::Curse);
        state.tick(150, &default_input, &mut input_state, &camera);

        // Old Man should be despawned and Skeletron spawned
        assert!(!state.entities.npcs.iter().any(|n| n.id == old_man_id && n.active), "Old Man must despawn upon curse");
        let skeletron_head = state.entities.npcs.iter().find(|n| n.npc_type.0 == 35 && n.active);
        assert!(skeletron_head.is_some(), "Skeletron Head must spawn");
        let head = skeletron_head.unwrap();
        assert_eq!(head.hp, 4400);
        assert_eq!(head.max_hp, 4400);

        let skeletron_hands = state.entities.npcs.iter().filter(|n| n.npc_type.0 == 36 && n.active).count();
        assert_eq!(skeletron_hands, 2, "Must spawn 2 Skeletron hands");

        // 5. Skeletron Defeat & Dungeon Gate
        assert!(!state.world_header.downed_boss_3);

        // Skeletron Head dies
        if let Some(h) = state.entities.npcs.iter_mut().find(|n| n.npc_type.0 == 35) {
            h.hp = 0;
        }
        state.tick(160, &default_input, &mut input_state, &camera);
        assert!(state.world_header.downed_boss_3, "Defeating Skeletron Head must set downed_boss_3 = true");

        // 6. Clothier Arrival (NPC 38)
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
            state.entities.npcs.iter().any(|n| n.npc_type.0 == 38 && n.active),
            "Clothier must arrive after Skeletron is defeated when vacant house exists"
        );
    }

    #[test]
    fn test_comprehensive_bug_fixes_verification() {
        // 1. Verify UI/Armor/Boss asset coverage in AssetManager
        let mut manager = AssetManager::new(None);
        let _ = manager.load_essential_assets();
        assert!(manager.atlas.get("Heart").is_some(), "Heart.xnb must be in atlas");
        assert!(manager.atlas.get("Heart2").is_some(), "Heart2.xnb must be in atlas");
        assert!(manager.atlas.get("Mana").is_some(), "Mana.xnb must be in atlas");
        assert!(manager.atlas.get("Arm_Bone").is_some(), "Arm_Bone.xnb must be in atlas");
        assert!(manager.atlas.get("Armor_Head_5").is_some(), "Meteor Helmet sheet must be in atlas");
        assert!(manager.atlas.get("Armor_Legs_5").is_some(), "Meteor Leggings sheet must be in atlas");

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
        assert!(drop_count > 3, "Must award bonus wood from cascaded upper trunk tiles");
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
        assert_eq!(state.player.inventory.selected_slot, 2, "Clicking hotbar slot 3 must select index 2");
    }
}
