//! Milestone 11 town progression through existing arrival, dialogue and shop paths.
use super::*;
use terraria_entities::npc::Npc;
use terraria_entities::town_npc::{
    goblin_reforge_price, goblin_tinkerer_reforge, is_reforge_service_provider,
    rescue_bound_mechanic, rescue_sleeping_angler,
};
use terraria_items::reforge::ItemPrefix;
use terraria_items::shop::{ShopConditions, ShopItem};
use terraria_renderer::world_renderer::ReforgeView;

const HAPPINESS_NEIGHBOR_RADIUS_PX: f32 = 400.0; // 25 tiles
const HAPPINESS_MIN_MULTIPLIER: f32 = 0.75;
const HAPPINESS_MAX_MULTIPLIER: f32 = 1.50;

/// Formats a copper coin amount into compact Terraria denominations
/// (for example `"1g 25s 50c"`, `"75c"`, or `"0c"`).
pub(crate) fn format_coins(copper: i64) -> String {
    if copper <= 0 {
        return "0c".to_string();
    }
    let platinum = copper / 1_000_000;
    let gold = (copper / 10_000) % 100;
    let silver = (copper / 100) % 100;
    let rem_copper = copper % 100;
    let mut parts = Vec::new();
    if platinum > 0 {
        parts.push(format!("{platinum}p"));
    }
    if gold > 0 {
        parts.push(format!("{gold}g"));
    }
    if silver > 0 {
        parts.push(format!("{silver}s"));
    }
    if rem_copper > 0 {
        parts.push(format!("{rem_copper}c"));
    }
    parts.join(" ")
}

/// Returns `true` when `tile` lies inside either surface Ocean edge zone.
pub(crate) fn is_ocean_tile(world: &WorldMap, tile: TilePos, surface_layer: i32) -> bool {
    let width = world.width_tiles as i32;
    if width <= 0 || tile.y >= surface_layer {
        return false;
    }
    let ocean_w = if width >= 4200 {
        380
    } else {
        (width / 12).clamp(25, 360)
    };
    tile.x < ocean_w || tile.x >= width - ocean_w
}

fn npc_biome_price_factor(
    npc_type: NpcId,
    biome: BiomeType,
    is_underground: bool,
    is_ocean: bool,
) -> f32 {
    let is_surface_forest = biome == BiomeType::Forest && !is_underground && !is_ocean;
    match npc_type.0 {
        // Merchant (17): likes Forest, dislikes Desert
        17 if is_surface_forest => 0.94,
        17 if biome == BiomeType::Desert => 1.06,
        // Nurse (18): likes Hallow, dislikes Snow
        18 if biome == BiomeType::Hallow => 0.94,
        18 if biome == BiomeType::Snow => 1.06,
        // Arms Dealer (19): likes Desert, dislikes Snow
        19 if biome == BiomeType::Desert => 0.94,
        19 if biome == BiomeType::Snow => 1.06,
        // Dryad (20): likes Jungle, dislikes Desert
        20 if biome == BiomeType::Jungle => 0.94,
        20 if biome == BiomeType::Desert => 1.06,
        // Demolitionist (38): likes Underground/Cavern, dislikes Ocean
        38 if is_ocean => 1.06,
        38 if is_underground => 0.94,
        // Clothier (54): likes Underground/Cavern, dislikes Hallow
        54 if biome == BiomeType::Hallow => 1.06,
        54 if is_underground => 0.94,
        // Goblin Tinkerer (107): likes Underground/Cavern, dislikes Jungle
        107 if biome == BiomeType::Jungle => 1.06,
        107 if is_underground => 0.94,
        // Wizard (108): likes Hallow, dislikes Ocean
        108 if biome == BiomeType::Hallow => 0.94,
        108 if is_ocean => 1.06,
        // Mechanic (124): likes Snow, dislikes Underground/Cavern
        124 if biome == BiomeType::Snow => 0.94,
        124 if is_underground => 1.06,
        // Witch Doctor (228): likes Jungle, dislikes Hallow
        228 if biome == BiomeType::Jungle => 0.94,
        228 if biome == BiomeType::Hallow => 1.06,
        // Angler (369): likes Ocean, dislikes Desert
        369 if is_ocean => 0.94,
        369 if biome == BiomeType::Desert => 1.06,
        _ => 1.0,
    }
}

/// Builds 100% original clean-room contextual happiness dialogue for a Town NPC, reporting
/// current mood, biome comfort, and exact rounded price multiplier percentage (e.g. `85%`).
pub fn town_npc_happiness_response(
    npc_type: NpcId,
    biome: BiomeType,
    price_modifier: f32,
) -> String {
    let clamped = price_modifier.clamp(HAPPINESS_MIN_MULTIPLIER, HAPPINESS_MAX_MULTIPLIER);
    let pct = (clamped * 100.0).round() as i32;
    let biome_name = biome.name();
    let biome_factor = npc_biome_price_factor(npc_type, biome, false, false);

    let mood = if clamped <= 0.90 {
        "I am in great spirits"
    } else if clamped < 1.00 {
        "I am feeling upbeat"
    } else if (clamped - 1.0).abs() < 0.005 {
        "I am feeling steady"
    } else if clamped <= 1.15 {
        "I am feeling a little uneasy"
    } else {
        "I am feeling quite stressed"
    };

    let comfort = if biome_factor < 1.0 {
        format!("The {biome_name} suits my craft wonderfully.")
    } else if biome_factor > 1.0 {
        format!("The {biome_name} is not my preferred terrain.")
    } else {
        format!("The {biome_name} is comfortable enough for daily work.")
    };

    format!("{mood} here in {biome_name}. {comfort} Prices are currently at {pct}%.")
}

impl EngineState {
    /// Computes a deterministic Terraria-style NPC happiness price multiplier
    /// clamped to `0.75..=1.50` and rounded to 2 decimal places.
    /// Unhoused NPCs remain price-neutral (`1.00x`).
    pub(crate) fn npc_price_multiplier(&self, npc_id: EntityId) -> f32 {
        let Some(npc) = self
            .entities
            .npcs
            .iter()
            .find(|n| n.id == npc_id && n.active && n.hp > 0 && n.town_npc)
        else {
            return 1.0;
        };

        let is_housed = !npc.homeless
            && self
                .housing
                .assignments
                .iter()
                .any(|assignment| assignment.npc_type == npc.npc_type);
        if !is_housed {
            return 1.0;
        }

        let center = npc.body.center();
        let radius_sq = HAPPINESS_NEIGHBOR_RADIUS_PX * HAPPINESS_NEIGHBOR_RADIUS_PX;
        let neighbors = self
            .entities
            .npcs
            .iter()
            .filter(|other| {
                other.id != npc.id
                    && other.active
                    && other.hp > 0
                    && other.friendly
                    && other.town_npc
                    && !matches!(other.npc_type.0, 105 | 106 | 123 | 376)
                    && other.body.center().distance_squared(center) <= radius_sq
            })
            .count();

        let tile = WorldPos(center).to_tile_pos();
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer
        } else {
            250.0
        };
        let rock_layer = if self.world_header.rock_layer > 0.0 {
            self.world_header.rock_layer
        } else {
            500.0
        };
        let is_underground = f64::from(tile.y) >= surface_layer;
        let is_ocean = is_ocean_tile(&self.world, tile, surface_layer as i32);
        let biome = detect_biome(&self.world, tile, surface_layer, rock_layer);
        let biome_factor = npc_biome_price_factor(npc.npc_type, biome, is_underground, is_ocean);

        let mut mult = biome_factor;
        if neighbors <= 2 && biome_factor < 1.0 {
            mult *= 0.95;
        }
        if neighbors >= 4 {
            mult *= 1.05_f32.powi((neighbors - 3) as i32);
        }

        ((mult * 100.0).round() / 100.0).clamp(HAPPINESS_MIN_MULTIPLIER, HAPPINESS_MAX_MULTIPLIER)
    }

    /// Computes the exact copper fee the Nurse will charge for healing right now,
    /// matching `DialogueAction::Heal` pricing parameters identically.
    pub(crate) fn nurse_heal_quote_copper(&self, npc_id: EntityId) -> Option<i64> {
        self.entities
            .npcs
            .iter()
            .find(|n| n.id == npc_id && n.active && n.hp > 0 && n.npc_type == NpcId(18))?;
        let pricing = terraria_items::prelude::NursePricingParams {
            downed_eye_of_cthulhu: self.world_header.downed_boss_1,
            downed_skeletron: self.world_header.downed_boss_3,
            expert_or_master: self.world_header.game_mode > 0,
            happiness_multiplier: self.npc_price_multiplier(npc_id),
            ..Default::default()
        };
        Some(terraria_items::prelude::nurse_heal_cost(
            self.player.hp,
            self.player.max_hp,
            &pricing,
        ))
    }

    pub fn rescue_goblin(&mut self, id: EntityId) -> bool {
        let Some(npc) = self
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.id == id && n.active && n.hp > 0)
        else {
            return false;
        };
        if !npc.rescue_bound_goblin() {
            return false;
        }
        self.world_header.saved_goblin = true;
        self.entities.saved_goblin = true;
        self.entities
            .status("The Goblin Tinkerer has been rescued!");
        true
    }

    pub fn rescue_mechanic(&mut self, id: EntityId) -> bool {
        let Some(npc) = self
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.id == id && n.active && n.hp > 0)
        else {
            return false;
        };
        if !rescue_bound_mechanic(npc) {
            return false;
        }
        self.world_header.saved_mech = true;
        self.entities.status("The Mechanic has been rescued!");
        true
    }

    pub fn awaken_angler(&mut self, id: EntityId) -> bool {
        let Some(npc) = self
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.id == id && n.active && n.hp > 0)
        else {
            return false;
        };
        if !rescue_sleeping_angler(npc) {
            return false;
        }
        self.world_header.saved_angler = true;
        self.entities.status("The Angler has been awakened!");
        true
    }

    /// Called by the existing daytime arrival scheduler after earlier NPCs claim homes.
    pub fn check_m11_town_arrivals(&mut self) {
        for (kind, eligible) in [
            (NpcId::GOBLIN_TINKERER, self.world_header.saved_goblin),
            (NpcId::WITCH_DOCTOR, self.world_header.downed_queen_bee),
            (NpcId(124), self.world_header.saved_mech),
            (NpcId(369), self.world_header.saved_angler),
        ] {
            if !eligible {
                continue;
            }
            let existing = self
                .entities
                .npcs
                .iter()
                .position(|n| n.active && n.hp > 0 && n.npc_type == kind);
            let prior_home = self.housing.get_assigned_home(kind).and_then(|home| {
                match validate_housing(&self.world, home) {
                    HousingSuitability::Suitable(room)
                        if self
                            .housing
                            .get_occupant_at(room.home_tile)
                            .is_none_or(|id| id == kind) =>
                    {
                        Some(room.home_tile)
                    }
                    _ => None,
                }
            });
            if let Some(index) = existing {
                if !self.entities.npcs[index].homeless
                    && prior_home.is_some()
                    && self.entities.npcs[index].home_tile == prior_home
                {
                    continue;
                }
                self.entities.npcs[index].home_tile = None;
                self.entities.npcs[index].homeless = true;
            }
            self.housing.evict(kind);
            let Some(home) = prior_home.or_else(|| {
                self.housing.rooms.iter().find_map(|known| {
                    let HousingSuitability::Suitable(room) =
                        validate_housing(&self.world, known.home_tile)
                    else {
                        return None;
                    };
                    self.housing
                        .get_occupant_at(room.home_tile)
                        .is_none()
                        .then_some(room.home_tile)
                })
            }) else {
                continue;
            };
            if existing.is_none()
                && self.entities.npcs.iter().filter(|npc| npc.active).count() >= 200
            {
                continue;
            }
            let index = if let Some(i) = existing {
                i
            } else {
                let id = self.entities.next_entity_id();
                let pos = WorldPos::new(home.x as f32 * 16.0, (home.y + 1) as f32 * 16.0 - 40.0);
                let npc = match kind.0 {
                    107 => Npc::new_goblin_tinkerer(id, pos),
                    124 => Npc::new_mechanic(id, pos),
                    369 => Npc::new_angler(id, pos),
                    _ => Npc::new_witch_doctor(id, pos),
                };
                self.entities.npcs.push(npc);
                self.entities.npcs.len() - 1
            };
            let npc = &mut self.entities.npcs[index];
            npc.home_tile = Some(home);
            npc.homeless = false;
            npc.homeless_despawn = false;
            let name = npc.name.clone();
            self.housing.assign_house(kind, home);
            self.entities.status(format!("{name} has claimed a home!"));
        }
    }

    /// Bound/sleeping wanderers are transient; only rescued town NPCs belong in this native section.
    pub fn persistent_town_npcs(&self) -> Vec<terraria_world_format::TownNpcRecord> {
        self.entities
            .npcs
            .iter()
            .filter(|n| {
                n.town_npc && n.active && n.hp > 0 && !matches!(n.npc_type.0, 105 | 106 | 123 | 376)
            })
            .map(|n| {
                let home = n.home_tile.unwrap_or(TilePos::ZERO);
                terraria_world_format::TownNpcRecord {
                    npc_type: n.npc_type.0,
                    name: n.name.clone(),
                    x: n.body.position.x(),
                    y: n.body.position.y(),
                    homeless: n.homeless,
                    home_x: home.x,
                    home_y: home.y,
                }
            })
            .collect()
    }

    fn near_town_npc(&self, npc: &Npc) -> bool {
        npc.active
            && npc.hp > 0
            && npc.town_npc
            && self.player.hp > 0
            && self.player.center().distance_squared(npc.body.center()) <= 96.0 * 96.0
    }

    pub fn town_target_at(&self, cursor: WorldPos) -> Option<EntityId> {
        self.entities
            .npcs
            .iter()
            .filter(|npc| self.near_town_npc(npc))
            .map(|npc| (npc.id, cursor.0.distance_squared(npc.body.center())))
            .filter(|(_, distance)| *distance <= 36.0 * 36.0)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(id, _)| id)
    }

    fn dialogue_npc(&self) -> Option<&Npc> {
        let id = self.active_dialogue_npc?;
        self.entities
            .npcs
            .iter()
            .find(|npc| npc.id == id && self.near_town_npc(npc))
    }

    pub fn query_active_npc_happiness(&mut self) -> Option<String> {
        let (npc_id, npc_type, center) = {
            let npc = self.dialogue_npc()?;
            (npc.id, npc.npc_type, npc.body.center())
        };
        let tile = WorldPos(center).to_tile_pos();
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer
        } else {
            250.0
        };
        let rock_layer = if self.world_header.rock_layer > 0.0 {
            self.world_header.rock_layer
        } else {
            500.0
        };
        let detected = detect_biome(&self.world, tile, surface_layer, rock_layer);
        let biome = if detected == BiomeType::Forest {
            self.current_biome
        } else {
            detected
        };
        let price_modifier = self.npc_price_multiplier(npc_id);
        let response = town_npc_happiness_response(npc_type, biome, price_modifier);
        self.active_npc_dialogue_override = Some((npc_id, response.clone()));
        Some(response)
    }

    pub fn town_dialogue_view(&self) -> Option<(&str, String, bool, bool, bool)> {
        let npc = self.dialogue_npc()?;
        let kind = npc.npc_type.0;
        let default_text = match kind {
            17 => "Greetings! How may I help you today?".to_string(),
            18 => {
                if self.player.hp < self.player.max_hp {
                    let fee = self.nurse_heal_quote_copper(npc.id).unwrap_or(0);
                    format!(
                        "Let me patch you up. Healing costs {} (Press H to Heal).",
                        format_coins(fee)
                    )
                } else {
                    "You look healthy! No healing needed right now.".to_string()
                }
            }
            19 => "Take a look at my ammunition.".to_string(),
            22 => {
                let tips = guide_dialogue_pool();
                tips[self.current_guide_tip_idx % tips.len()].to_string()
            }
            37 if self.is_daytime => {
                "Come back at night if you want to face the curse.".to_string()
            }
            37 => "Please, stranger, free me from this curse!".to_string(),
            38 => "Got explosives for all your excavating needs!".to_string(),
            54 => "Check out these fine threads.".to_string(),
            107 => "Take a look at my tools and accessories.".to_string(),
            124 => "Need wires, wrenches, or pumps? Check my shop!".to_string(),
            228 => "I have supplies for your next journey.".to_string(),
            369 => "Hey! Go catch me a quest fish!".to_string(),
            _ => "Hello adventurer!".to_string(),
        };
        let text = if let Some((override_id, override_text)) = &self.active_npc_dialogue_override {
            if *override_id == npc.id {
                override_text.clone()
            } else {
                default_text
            }
        } else {
            default_text
        };
        let has_shop = matches!(kind, 17 | 19 | 38 | 54 | 107 | 124 | 228)
            || i16::try_from(kind)
                .ok()
                .and_then(terraria_items::shop_catalog::shop_id_for_town_npc)
                .is_some();
        Some((
            npc.name.as_str(),
            text,
            has_shop,
            kind == 18,
            kind == 37 && !self.is_daytime,
        ))
    }

    pub fn town_shop_view(&self) -> Option<Vec<ShopItem>> {
        let (npc, has_shop) = (self.dialogue_npc()?, self.town_dialogue_view()?.2);
        if !self.show_shop || !has_shop {
            return None;
        }
        let mut conditions = ShopConditions::default();
        if matches!(npc.npc_type, NpcId::GOBLIN_TINKERER | NpcId::WITCH_DOCTOR) {
            conditions.is_daytime = self.is_daytime;
        }
        conditions.hardmode = self.world_header.hard_mode;
        conditions.blood_moon = self.world_header.blood_moon;
        conditions.crimson_world = self.world_header.crimson;
        conditions.downed_eater_or_brain = self.world_header.downed_boss_2;
        conditions.downed_skeletron = self.world_header.downed_boss_3;
        let mult = f64::from(self.npc_price_multiplier(npc.id));
        let mut stock =
            terraria_items::shop::get_npc_shop_inventory_with_conditions(npc.npc_type, &conditions);
        if stock.is_empty() {
            stock = terraria_items::shop::get_full_terraria_npc_shop(
                npc.npc_type,
                &conditions,
                &self.item_registry,
            );
        }
        for entry in &mut stock {
            if entry.price_copper > 0 {
                entry.price_copper = ((entry.price_copper as f64 * mult).round() as i64).max(1);
            }
        }
        Some(stock)
    }

    /// Returns the complete Terraria 1.4.5.0 catalog stock for any shop-bearing Town NPC
    /// (`shop_id_for_town_npc`, covering all 25 shops / 631 items).
    pub fn full_town_shop_for_npc(&self, npc_type: NpcId) -> Vec<ShopItem> {
        let conditions = ShopConditions {
            is_daytime: self.is_daytime,
            downed_eater_or_brain: self.world_header.downed_boss_2,
            downed_skeletron: self.world_header.downed_boss_3,
            hardmode: self.world_header.hard_mode,
            in_graveyard: self.scan_graveyard_strength() >= 0.5,
            blood_moon: self.world_header.blood_moon,
            crimson_world: self.world_header.crimson,
            in_jungle: self.current_biome == BiomeType::Jungle,
        };
        terraria_items::shop::get_full_terraria_npc_shop(npc_type, &conditions, &self.item_registry)
    }

    pub fn town_offers_reforge(&self) -> bool {
        self.dialogue_npc()
            .is_some_and(|npc| is_reforge_service_provider(npc.npc_type))
    }

    pub fn town_reforge_view(&self) -> Option<ReforgeView<'_>> {
        let npc = self.dialogue_npc()?;
        if !self.show_reforge || !is_reforge_service_provider(npc.npc_type) {
            return None;
        }
        let mult = self.npc_price_multiplier(npc.id);
        let inventory = &self.player.inventory;
        let item = inventory.active_item();
        let definition = self.item_registry.get(item.id);
        let cost = definition
            .filter(|def| def.max_stack == 1)
            .and_then(|def| goblin_reforge_price(item, def.value, mult));
        Some(ReforgeView {
            item,
            item_name: definition.map(|def| def.name.as_str()),
            cost,
            affordable: cost.is_some_and(|price| inventory.total_copper_wealth() >= price),
        })
    }

    /// Captures the service's panel clicks before mining, combat or shop input.
    pub fn handle_reforge_pointer(
        &mut self,
        input: &mut InputState,
        camera: &Camera2D,
        blocked: bool,
        tick: u64,
    ) -> bool {
        let was_down = std::mem::replace(&mut input.reforge_left_down, input.mouse_left);
        if blocked || !input.mouse_left || !self.town_offers_reforge() {
            return false;
        }
        let cursor = input.cursor_screen_pos;
        let contains =
            |(pos, size): (Vec2, Vec2)| cursor.cmpge(pos).all() && cursor.cmplt(pos + size).all();
        let width = camera.viewport_size.x;
        let pressed = !was_down && self.player.can_use_items();
        if contains(WorldRenderer::reforge_dialogue_button_rect(width)) {
            if pressed {
                self.show_reforge = !self.show_reforge;
                self.show_shop = false;
            }
            return true;
        }
        if self.show_reforge && contains(WorldRenderer::reforge_panel_rect(width)) {
            if pressed && contains(WorldRenderer::reforge_button_rect(width)) {
                self.reforge_active_item(tick);
            }
            return true;
        }
        false
    }

    fn reforge_active_item(&mut self, tick: u64) {
        let Some(npc_id) = self.dialogue_npc().map(|npc| npc.id) else {
            return;
        };
        let mult = self.npc_price_multiplier(npc_id);
        let Some(view) = self.town_reforge_view().filter(|view| view.affordable) else {
            return;
        };
        let previous = view.item.prefix;
        let mut item = *view.item;
        let Some(def) = self.item_registry.get(item.id) else {
            return;
        };
        let mut wealth = self.player.inventory.total_copper_wealth();
        let seed = tick ^ (self.world_header.world_id as u64).rotate_left(32);
        let Ok(cost) = goblin_tinkerer_reforge(
            NpcId::GOBLIN_TINKERER,
            &mut item,
            def.value,
            &mut wealth,
            seed,
            mult,
        ) else {
            return;
        };
        let mut inventory = self.player.inventory.clone();
        if !inventory.deduct_coins(cost) || inventory.total_copper_wealth() != wealth {
            self.entities
                .status("Could not make change for this reforge.");
            return;
        }
        inventory.active_item_mut().prefix = item.prefix;
        self.player.inventory = inventory;
        self.audio.play(SoundId::Coins);
        tracing::info!(item = ?item.id, previous, new_prefix = item.prefix, cost, "Reforged item");
        if let Some(prefix) = ItemPrefix::from_u8(item.prefix) {
            self.entities
                .status(format!("New modifier: {}", prefix.name()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_goblin_pricing_world(floor_y: i32, housed: bool) -> (EngineState, EntityId) {
        let mut state = EngineState::with_world(200, floor_y, WorldMap::new(400, 300));
        state.world_header.max_tiles_x = 400;
        state.world_header.max_tiles_y = 300;
        state.world_header.surface_layer = 100.0;
        state.world_header.rock_layer = 160.0;
        state.world_header.world_id = 77;
        state.sync_world_rules();

        for x in 170..=230 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            state.world.set_tile(TilePos::new(x, floor_y), tile);
        }

        let npc_pos = WorldPos::new(200.0 * TILE_SIZE, floor_y as f32 * TILE_SIZE - 40.0);
        state.player.body.position =
            WorldPos::new(200.0 * TILE_SIZE, floor_y as f32 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.player.body.on_ground = true;
        state.player.hp = 100;
        state.player.max_hp = 100;
        state.player.inventory = Inventory::new();
        state.player.inventory.add_coins(500_000);

        let goblin_id = state.entities.next_entity_id();
        let mut goblin = Npc::new_goblin_tinkerer(goblin_id, npc_pos);
        if housed {
            let home = TilePos::new(200, floor_y - 1);
            goblin.home_tile = Some(home);
            goblin.homeless = false;
            state.housing.assign_house(NpcId::GOBLIN_TINKERER, home);
        }
        state.entities.npcs.push(goblin);
        state.active_dialogue_npc = Some(goblin_id);
        state.show_shop = true;
        state.show_reforge = false;
        (state, goblin_id)
    }

    #[test]
    fn neutral_unhoused_npc_quote_is_one_and_matches_shop_and_reforge_charges() {
        let (mut state, goblin_id) = setup_goblin_pricing_world(80, false);
        assert!((state.npc_price_multiplier(goblin_id) - 1.0).abs() < 1e-6);

        let shop = state.town_shop_view().expect("shop must open");
        assert_eq!(shop[0].item.id, ItemId::ROCKET_BOOTS);
        assert_eq!(shop[0].price_copper, 50_000);

        let coins_before_shop = state.player.inventory.total_copper_wealth();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState {
                shop_buy_slot_requested: Some(0),
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(state.player.inventory.count_item(ItemId::ROCKET_BOOTS), 1);
        assert_eq!(
            coins_before_shop - state.player.inventory.total_copper_wealth(),
            50_000
        );

        state.show_shop = false;
        state.show_reforge = true;
        state.player.inventory.select_slot(0);
        let reforge_quote = state
            .town_reforge_view()
            .expect("reforge view must open")
            .cost
            .expect("Rocket Boots must have a reforge price");
        assert_eq!(reforge_quote, 16_666);

        let coins_before_reforge = state.player.inventory.total_copper_wealth();
        state.reforge_active_item(10);
        assert_ne!(state.player.inventory.active_item().prefix, 0);
        assert_eq!(
            coins_before_reforge - state.player.inventory.total_copper_wealth(),
            reforge_quote
        );
    }

    #[test]
    fn housed_liked_biome_solitude_discount_matches_shop_and_reforge_charges() {
        // y = 180 >= rock_layer (160) -> Cavern (liked by Goblin Tinkerer), housed with 0 neighbors.
        let (mut state, goblin_id) = setup_goblin_pricing_world(180, true);
        let mult = state.npc_price_multiplier(goblin_id);
        assert!((mult - 0.89).abs() < 1e-6);

        let shop = state.town_shop_view().expect("shop must open");
        let quoted_shop_price = shop[0].price_copper;
        assert_eq!(shop[0].item.id, ItemId::ROCKET_BOOTS);
        assert_eq!(quoted_shop_price, 44_500);
        assert!(quoted_shop_price < 50_000);

        let coins_before_shop = state.player.inventory.total_copper_wealth();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState {
                shop_buy_slot_requested: Some(0),
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(state.player.inventory.count_item(ItemId::ROCKET_BOOTS), 1);
        assert_eq!(
            coins_before_shop - state.player.inventory.total_copper_wealth(),
            quoted_shop_price
        );

        state.show_shop = false;
        state.show_reforge = true;
        state.player.inventory.select_slot(0);
        let quoted_reforge = state
            .town_reforge_view()
            .expect("reforge view must open")
            .cost
            .expect("Rocket Boots must have a discounted reforge quote");
        assert_eq!(quoted_reforge, 14_832);
        assert!(quoted_reforge < 16_666);

        let coins_before_reforge = state.player.inventory.total_copper_wealth();
        state.reforge_active_item(25);
        assert_ne!(state.player.inventory.active_item().prefix, 0);
        assert_eq!(
            coins_before_reforge - state.player.inventory.total_copper_wealth(),
            quoted_reforge
        );

        // Disliked biome check: Jungle tiles around Goblin Tinkerer push multiplier to 1.06x.
        let mut jungle_grass = Tile::EMPTY;
        jungle_grass.set_active(true);
        jungle_grass.tile_id = 60;
        for i in 0..160 {
            state
                .world
                .set_tile(TilePos::new(185 + (i % 20), 170 + (i / 20)), jungle_grass);
        }
        assert!((state.npc_price_multiplier(goblin_id) - 1.06).abs() < 1e-6);
    }

    #[test]
    fn crowded_npc_markup_matches_shop_and_reforge_charges_and_clamps() {
        let (mut state, goblin_id) = setup_goblin_pricing_world(80, true);
        let base_pos = WorldPos::new(200.0 * TILE_SIZE, 80.0 * TILE_SIZE - 40.0);

        // Add 4 active friendly town NPCs within 25 tiles (400 px) -> 1.05^(4 - 3) = 1.05x.
        let neighbor_positions = [
            WorldPos::new(base_pos.x() + 48.0, base_pos.y()),
            WorldPos::new(base_pos.x() - 48.0, base_pos.y()),
            WorldPos::new(base_pos.x() + 96.0, base_pos.y()),
            WorldPos::new(base_pos.x() - 96.0, base_pos.y()),
        ];
        state.entities.spawn_guide(neighbor_positions[0]);
        state.entities.spawn_merchant(neighbor_positions[1]);
        state.entities.spawn_nurse(neighbor_positions[2]);
        state.entities.spawn_demolitionist(neighbor_positions[3]);

        let mult = state.npc_price_multiplier(goblin_id);
        assert!((mult - 1.05).abs() < 1e-6);

        let shop = state.town_shop_view().expect("shop must open");
        let quoted_shop_price = shop[0].price_copper;
        assert_eq!(shop[0].item.id, ItemId::ROCKET_BOOTS);
        assert_eq!(quoted_shop_price, 52_500);
        assert!(quoted_shop_price > 50_000);

        let coins_before_shop = state.player.inventory.total_copper_wealth();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState {
                shop_buy_slot_requested: Some(0),
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(state.player.inventory.count_item(ItemId::ROCKET_BOOTS), 1);
        assert_eq!(
            coins_before_shop - state.player.inventory.total_copper_wealth(),
            quoted_shop_price
        );

        state.show_shop = false;
        state.show_reforge = true;
        state.player.inventory.select_slot(0);
        let quoted_reforge = state
            .town_reforge_view()
            .expect("reforge view must open")
            .cost
            .expect("Rocket Boots must have a marked-up reforge quote");
        assert_eq!(quoted_reforge, 17_499);
        assert!(quoted_reforge > 16_666);

        let coins_before_reforge = state.player.inventory.total_copper_wealth();
        state.reforge_active_item(33);
        assert_ne!(state.player.inventory.active_item().prefix, 0);
        assert_eq!(
            coins_before_reforge - state.player.inventory.total_copper_wealth(),
            quoted_reforge
        );

        // Extreme crowding clamps at 1.50x.
        for i in 0..12 {
            let extra_pos = WorldPos::new(base_pos.x() + (i as f32) * 8.0, base_pos.y());
            state.entities.spawn_clothier(extra_pos);
        }
        assert!((state.npc_price_multiplier(goblin_id) - 1.50).abs() < 1e-6);
    }

    #[test]
    fn unhoused_npc_stays_neutral_even_when_crowded() {
        let (mut state, goblin_id) = setup_goblin_pricing_world(80, false);
        let base_pos = WorldPos::new(200.0 * TILE_SIZE, 80.0 * TILE_SIZE - 40.0);

        state
            .entities
            .spawn_guide(WorldPos::new(base_pos.x() + 32.0, base_pos.y()));
        state
            .entities
            .spawn_merchant(WorldPos::new(base_pos.x() - 32.0, base_pos.y()));
        state
            .entities
            .spawn_nurse(WorldPos::new(base_pos.x() + 64.0, base_pos.y()));
        state
            .entities
            .spawn_demolitionist(WorldPos::new(base_pos.x() - 64.0, base_pos.y()));
        state
            .entities
            .spawn_clothier(WorldPos::new(base_pos.x() + 96.0, base_pos.y()));

        assert!((state.npc_price_multiplier(goblin_id) - 1.0).abs() < 1e-6);
        let shop = state.town_shop_view().expect("shop must open");
        assert_eq!(shop[0].item.id, ItemId::ROCKET_BOOTS);
        assert_eq!(shop[0].price_copper, 50_000);
    }

    fn setup_nurse_pricing_world(housed: bool) -> (EngineState, EntityId) {
        let floor_y = 80;
        let mut state = EngineState::with_world(200, floor_y, WorldMap::new(400, 300));
        state.world_header.max_tiles_x = 400;
        state.world_header.max_tiles_y = 300;
        state.world_header.surface_layer = 100.0;
        state.world_header.rock_layer = 160.0;
        state.world_header.downed_boss_3 = true; // 25 copper per missing HP
        state.world_header.game_mode = 0;
        state.sync_world_rules();

        for x in 170..=230 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            state.world.set_tile(TilePos::new(x, floor_y), tile);
        }

        let npc_pos = WorldPos::new(200.0 * TILE_SIZE, floor_y as f32 * TILE_SIZE - 40.0);
        state.player.body.position =
            WorldPos::new(200.0 * TILE_SIZE, floor_y as f32 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.player.body.on_ground = true;
        state.player.max_hp = 200;
        state.player.hp = 100;
        state.player.inventory = Inventory::new();
        state.player.inventory.add_coins(500_000);

        let nurse_id = state.entities.next_entity_id();
        let mut nurse = Npc::new_nurse(nurse_id, npc_pos);
        if housed {
            let home = TilePos::new(200, floor_y - 1);
            nurse.home_tile = Some(home);
            nurse.homeless = false;
            state.housing.assign_house(NpcId(18), home);
        }
        state.entities.npcs.push(nurse);
        state.active_dialogue_npc = Some(nurse_id);
        (state, nurse_id)
    }

    #[test]
    fn nurse_dialogue_quote_matches_actual_charged_fee_across_happiness_states() {
        assert_eq!(format_coins(0), "0c");
        assert_eq!(format_coins(75), "75c");
        assert_eq!(format_coins(12_550), "1g 25s 50c");

        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));

        // 1. Neutral unhoused Nurse (remains 1.00x even when surrounded by neighbors).
        let (mut neutral_state, neutral_nurse) = setup_nurse_pricing_world(false);
        let base_pos = WorldPos::new(200.0 * TILE_SIZE, 80.0 * TILE_SIZE - 40.0);
        neutral_state
            .entities
            .spawn_guide(WorldPos::new(base_pos.x() + 48.0, base_pos.y()));
        neutral_state
            .entities
            .spawn_merchant(WorldPos::new(base_pos.x() - 48.0, base_pos.y()));
        neutral_state
            .entities
            .spawn_demolitionist(WorldPos::new(base_pos.x() + 96.0, base_pos.y()));
        neutral_state
            .entities
            .spawn_clothier(WorldPos::new(base_pos.x() - 96.0, base_pos.y()));

        assert!((neutral_state.npc_price_multiplier(neutral_nurse) - 1.0).abs() < 1e-6);
        let neutral_quote = neutral_state
            .nurse_heal_quote_copper(neutral_nurse)
            .expect("neutral nurse quote");
        assert_eq!(neutral_quote, 2_500);
        let (_, neutral_text, has_shop, has_heal, has_curse) = neutral_state
            .town_dialogue_view()
            .expect("neutral nurse dialogue");
        assert!(!has_shop && has_heal && !has_curse);
        assert!(neutral_text.contains(&format_coins(neutral_quote)));

        let coins_before = neutral_state.player.inventory.total_copper_wealth();
        neutral_state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState {
                dialogue_action_requested: Some(DialogueAction::Heal),
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(neutral_state.player.hp, neutral_state.player.max_hp);
        assert_eq!(
            coins_before - neutral_state.player.inventory.total_copper_wealth(),
            neutral_quote
        );
        assert_eq!(
            neutral_state.nurse_heal_quote_copper(neutral_nurse),
            Some(0)
        );
        let (_, healthy_text, _, _, _) = neutral_state
            .town_dialogue_view()
            .expect("full-health nurse dialogue");
        assert_eq!(
            healthy_text,
            "You look healthy! No healing needed right now."
        );

        // 2. Happy housed Nurse in Hallow with solitude bonus (0.94 * 0.95 -> 0.89x).
        let (mut happy_state, happy_nurse) = setup_nurse_pricing_world(true);
        let mut pearlstone = Tile::EMPTY;
        pearlstone.set_active(true);
        pearlstone.tile_id = 117;
        for y in 81..89 {
            for x in 185..205 {
                happy_state.world.set_tile(TilePos::new(x, y), pearlstone);
            }
        }
        assert!((happy_state.npc_price_multiplier(happy_nurse) - 0.89).abs() < 1e-6);
        let happy_quote = happy_state
            .nurse_heal_quote_copper(happy_nurse)
            .expect("happy nurse quote");
        assert_eq!(happy_quote, 2_225);
        assert!(happy_quote < neutral_quote);
        let (_, happy_text, _, has_heal, _) = happy_state
            .town_dialogue_view()
            .expect("happy nurse dialogue");
        assert!(has_heal);
        assert!(happy_text.contains(&format_coins(happy_quote)));

        let happy_coins_before = happy_state.player.inventory.total_copper_wealth();
        happy_state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState {
                dialogue_action_requested: Some(DialogueAction::Heal),
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(happy_state.player.hp, happy_state.player.max_hp);
        assert_eq!(
            happy_coins_before - happy_state.player.inventory.total_copper_wealth(),
            happy_quote
        );

        // 3. Crowded housed Nurse in Snow (disliked 1.06 * 4 neighbors 1.05 -> 1.11x).
        let (mut crowded_state, crowded_nurse) = setup_nurse_pricing_world(true);
        let mut snow = Tile::EMPTY;
        snow.set_active(true);
        snow.tile_id = 147;
        for y in 81..115 {
            for x in 175..225 {
                crowded_state.world.set_tile(TilePos::new(x, y), snow);
            }
        }
        crowded_state
            .entities
            .spawn_guide(WorldPos::new(base_pos.x() + 48.0, base_pos.y()));
        crowded_state
            .entities
            .spawn_merchant(WorldPos::new(base_pos.x() - 48.0, base_pos.y()));
        crowded_state
            .entities
            .spawn_demolitionist(WorldPos::new(base_pos.x() + 96.0, base_pos.y()));
        crowded_state
            .entities
            .spawn_clothier(WorldPos::new(base_pos.x() - 96.0, base_pos.y()));

        assert!((crowded_state.npc_price_multiplier(crowded_nurse) - 1.11).abs() < 1e-6);
        let crowded_quote = crowded_state
            .nurse_heal_quote_copper(crowded_nurse)
            .expect("crowded nurse quote");
        assert_eq!(crowded_quote, 2_775);
        assert!(crowded_quote > neutral_quote);
        let (_, crowded_text, _, has_heal, _) = crowded_state
            .town_dialogue_view()
            .expect("crowded nurse dialogue");
        assert!(has_heal);
        assert!(crowded_text.contains(&format_coins(crowded_quote)));

        let crowded_coins_before = crowded_state.player.inventory.total_copper_wealth();
        crowded_state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState {
                dialogue_action_requested: Some(DialogueAction::Heal),
                ..Default::default()
            },
            &camera,
        );
        assert_eq!(crowded_state.player.hp, crowded_state.player.max_hp);
        assert_eq!(
            crowded_coins_before - crowded_state.player.inventory.total_copper_wealth(),
            crowded_quote
        );
    }

    fn build_valid_house(state: &mut EngineState, left_x: i32, top_y: i32) -> TilePos {
        for x in left_x..=left_x + 10 {
            for y in top_y..=top_y + 8 {
                let mut t = Tile::EMPTY;
                if x == left_x || x == left_x + 10 || y == top_y || y == top_y + 8 {
                    t.set_active(true);
                    if (x == left_x || x == left_x + 10)
                        && (y == top_y + 5 || y == top_y + 6 || y == top_y + 7)
                    {
                        t.set_type(TileId::CLOSED_DOOR);
                    } else {
                        t.set_type(TileId::WOOD_BLOCK);
                    }
                } else {
                    t.set_wall(terraria_core::prelude::WallId(4));
                }
                state.world.set_tile(TilePos::new(x, y), t);
            }
        }

        let mut chair = Tile::EMPTY;
        chair.set_active(true);
        chair.set_type(TileId::CHAIR);
        chair.set_wall(terraria_core::prelude::WallId(4));
        state
            .world
            .set_tile(TilePos::new(left_x + 3, top_y + 7), chair);

        let mut table = Tile::EMPTY;
        table.set_active(true);
        table.set_type(TileId::TABLE);
        table.set_wall(terraria_core::prelude::WallId(4));
        state
            .world
            .set_tile(TilePos::new(left_x + 5, top_y + 7), table);

        let mut torch = Tile::EMPTY;
        torch.set_active(true);
        torch.set_type(TileId::TORCH);
        torch.set_wall(terraria_core::prelude::WallId(4));
        state
            .world
            .set_tile(TilePos::new(left_x + 4, top_y + 3), torch);

        let HousingSuitability::Suitable(room) =
            validate_housing(&state.world, TilePos::new(left_x + 4, top_y + 4))
        else {
            panic!("Test house at ({left_x}, {top_y}) must be suitable");
        };
        let home = room.home_tile;
        state.housing.rooms.push(room);
        home
    }

    #[test]
    fn mechanic_and_angler_rescue_housing_arrival_and_respawn_recovery() {
        let mut state = EngineState::with_world(200, 80, WorldMap::new(400, 300));
        state.world_header.max_tiles_x = 400;
        state.world_header.max_tiles_y = 300;
        state.world_header.surface_layer = 100.0;
        state.world_header.rock_layer = 160.0;
        state.sync_world_rules();

        let home_a = build_valid_house(&mut state, 180, 72);
        let home_b = build_valid_house(&mut state, 205, 72);
        assert_ne!(home_a, home_b);

        // 1. Bound Mechanic (123) -> rescue -> Mechanic (124) -> claims house -> dies -> respawns -> shop stock.
        let bound_mech_id = state.entities.next_entity_id();
        state.entities.npcs.push(Npc::new_bound_mechanic(
            bound_mech_id,
            WorldPos::new(195.0 * TILE_SIZE, 80.0 * TILE_SIZE - 40.0),
        ));
        assert!(state
            .persistent_town_npcs()
            .iter()
            .all(|n| n.npc_type != 123));
        assert!(!state.world_header.saved_mech);

        assert!(state.rescue_mechanic(bound_mech_id));
        assert!(!state.rescue_mechanic(bound_mech_id));
        assert!(state.world_header.saved_mech);

        state.check_m11_town_arrivals();
        let mech_home = state
            .housing
            .get_assigned_home(NpcId(124))
            .expect("Rescued Mechanic must claim a vacant house");
        {
            let mech = state
                .entities
                .npcs
                .iter_mut()
                .find(|n| n.active && n.hp > 0 && n.npc_type == NpcId(124))
                .expect("Mechanic must be active after rescue");
            assert!(!mech.homeless);
            assert_eq!(mech.home_tile, Some(mech_home));
            // Simulate Mechanic death.
            mech.hp = 0;
            mech.active = false;
        }
        assert!(!state
            .entities
            .npcs
            .iter()
            .any(|n| n.active && n.hp > 0 && n.npc_type == NpcId(124)));

        state.check_m11_town_arrivals();
        let (respawned_mech_id, respawned_mech_pos) = {
            let mech = state
                .entities
                .npcs
                .iter()
                .find(|n| n.active && n.hp > 0 && n.npc_type == NpcId(124))
                .expect("Mechanic must respawn after death via check_m11_town_arrivals");
            assert!(!mech.homeless);
            assert_eq!(mech.home_tile, Some(mech_home));
            (mech.id, mech.body.position)
        };

        state.player.hp = 100;
        state.player.max_hp = 100;
        state.player.body.position = respawned_mech_pos;
        state.active_dialogue_npc = Some(respawned_mech_id);
        state.show_shop = true;
        let shop = state
            .town_shop_view()
            .expect("Respawned Mechanic shop must open");
        for expected_id in [509, 850, 851, 3612, 849, 581, 582] {
            assert!(
                shop.iter()
                    .any(|entry| entry.item.id == ItemId(expected_id)),
                "Mechanic shop must sell item {expected_id}"
            );
        }

        // 2. Sleeping Angler (376) -> awaken -> Angler (369) -> claims second house -> dies -> respawns.
        let sleeping_angler_id = state.entities.next_entity_id();
        state.entities.npcs.push(Npc::new_sleeping_angler(
            sleeping_angler_id,
            WorldPos::new(220.0 * TILE_SIZE, 80.0 * TILE_SIZE - 40.0),
        ));
        assert!(state
            .persistent_town_npcs()
            .iter()
            .all(|n| n.npc_type != 376));
        assert!(!state.world_header.saved_angler);

        assert!(state.awaken_angler(sleeping_angler_id));
        assert!(!state.awaken_angler(sleeping_angler_id));
        assert!(state.world_header.saved_angler);

        state.check_m11_town_arrivals();
        let angler_home = state
            .housing
            .get_assigned_home(NpcId(369))
            .expect("Awakened Angler must claim second vacant house");
        assert_ne!(angler_home, mech_home);
        {
            let angler = state
                .entities
                .npcs
                .iter_mut()
                .find(|n| n.active && n.hp > 0 && n.npc_type == NpcId(369))
                .expect("Angler must be active after awakening");
            assert!(!angler.homeless);
            assert_eq!(angler.home_tile, Some(angler_home));
            // Simulate Angler death.
            angler.hp = 0;
            angler.active = false;
        }

        state.check_m11_town_arrivals();
        let respawned_angler = state
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.hp > 0 && n.npc_type == NpcId(369))
            .expect("Angler must respawn after death via check_m11_town_arrivals");
        assert!(!respawned_angler.homeless);
        assert_eq!(respawned_angler.home_tile, Some(angler_home));

        let persisted = state.persistent_town_npcs();
        assert!(persisted.iter().any(|n| n.npc_type == 124));
        assert!(persisted.iter().any(|n| n.npc_type == 369));
    }

    #[test]
    fn mounts_minecart_rails_and_rope_traversal_and_reload() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut state = EngineState::with_world(100, 80, WorldMap::new(260, 140));
        state.world_header.max_tiles_x = 260;
        state.world_header.max_tiles_y = 140;
        state.world_header.right_world = 260 * 16;
        state.world_header.bottom_world = 140 * 16;
        state.world_header.world_name = "Traversal Test".to_string();
        state.world_header.spawn_tile = TilePos::new(100, 80);
        state.world_header.surface_layer = 100.0;
        state.world_header.rock_layer = 120.0;
        state.profiles = frontend::ProfileStore::new(dir.path().join("profiles"));
        state.save_world_path = dir
            .path()
            .join("traversal_rust.wld")
            .to_string_lossy()
            .to_string();
        state.original_world_path = None;
        state.sync_world_rules();

        for x in 80..=180 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 1;
            state.world.set_tile(TilePos::new(x, 80), floor);
        }

        state.player.inventory = Inventory::new();
        state.player.hp = 100;
        state.player.max_hp = 100;
        state.player.body.position = WorldPos::new(100.0 * TILE_SIZE, 80.0 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.player.body.on_ground = true;

        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input_state = InputState::default();
        let mut tick = 1_u64;

        // 1. Mount toggling and horizontal movement (Slimy Saddle 2430 & Honeyed Goggles 2502).
        state.player.inventory.slots[0] = Item::new(ItemId::new(2430), 1);
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2430)));
        assert!(state.player.is_mounted());
        let slime_start_x = state.player.body.position.x();
        for _ in 0..30 {
            state.tick(tick, &PlayerInput::right(), &mut input_state, &camera);
            tick += 1;
        }
        assert!(state.player.body.position.x() > slime_start_x + 20.0);
        assert!(state.player.is_mounted());
        state.toggle_mount();
        assert!(!state.player.is_mounted());

        state.player.body.velocity = Vec2::ZERO;
        state.player.inventory.slots[0] = Item::new(ItemId::new(2502), 1);
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2502)));
        let bee_start_x = state.player.body.position.x();
        for _ in 0..30 {
            state.tick(tick, &PlayerInput::right(), &mut input_state, &camera);
            tick += 1;
        }
        assert!(state.player.body.position.x() > bee_start_x + 20.0);
        state.toggle_mount();
        assert!(!state.player.is_mounted());

        // 2. Minecart rail (Tile 314) mount detection and horizontal rail traversal.
        state.player.inventory.slots[0] = Item::EMPTY;
        for x in 120..=155 {
            let mut track = Tile::EMPTY;
            track.set_active(true);
            track.tile_id = 314;
            state.world.set_tile(TilePos::new(x, 79), track);
        }
        state.player.body.position = WorldPos::new(125.0 * TILE_SIZE, 80.0 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.player.body.on_ground = true;
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2343)));

        let rail_start_x = state.player.body.position.x();
        for _ in 0..30 {
            state.tick(tick, &PlayerInput::right(), &mut input_state, &camera);
            tick += 1;
        }
        assert!(state.player.body.position.x() > rail_start_x + 20.0);
        assert_eq!(state.player.active_mount, Some(ItemId::new(2343)));
        state.toggle_mount();
        assert!(!state.player.is_mounted());

        // 3. Rope column (Tile 213) and climbable platform shaft (Tile 19) vertical traversal.
        for y in 73..=78 {
            let mut rope = Tile::EMPTY;
            rope.set_active(true);
            rope.tile_id = 213;
            state.world.set_tile(TilePos::new(165, y), rope);
        }
        for x in 160..=162 {
            let mut plat = Tile::EMPTY;
            plat.set_active(true);
            plat.set_type(TileId::PLATFORMS);
            state.world.set_tile(TilePos::new(x, 77), plat);
            state.world.set_tile(TilePos::new(x, 74), plat);
        }
        state.player.body.position = WorldPos::new(161.0 * TILE_SIZE, 80.0 * TILE_SIZE - 42.0);
        state.player.body.velocity = Vec2::ZERO;
        state.player.body.on_ground = true;
        state.player.jump_released = true;

        let climb_start_y = state.player.body.position.y();
        for _ in 0..15 {
            state.tick(tick, &PlayerInput::jump_only(), &mut input_state, &camera);
            tick += 1;
        }
        for _ in 0..45 {
            state.tick(tick, &PlayerInput::idle(), &mut input_state, &camera);
            tick += 1;
            if state.player.body.on_ground {
                break;
            }
        }
        assert!(state.player.body.on_ground);
        assert!(state.player.body.position.y() < climb_start_y - 32.0);

        // Re-equip Slimy Saddle before saving to verify mount persistence across reload.
        state.player.inventory.slots[0] = Item::new(ItemId::new(2430), 1);
        state.toggle_mount();
        assert_eq!(state.player.active_mount, Some(ItemId::new(2430)));

        // 4. World and player save/reload persistence for rails, ropes, platforms, and mount state.
        let saved_world = state.save_progress().expect("world save must succeed");
        let reloaded =
            WorldStorage::load_full_from_file(&saved_world).expect("world reload must succeed");
        for x in 120..=155 {
            let tile = reloaded
                .map
                .get_tile(TilePos::new(x, 79))
                .expect("minecart track tile must exist");
            assert!(tile.is_active() && tile.tile_id == 314);
        }
        for y in 73..=78 {
            let tile = reloaded
                .map
                .get_tile(TilePos::new(165, y))
                .expect("rope tile must exist");
            assert!(tile.is_active() && tile.tile_id == 213);
        }
        let plat = reloaded
            .map
            .get_tile(TilePos::new(161, 77))
            .expect("platform tile must exist");
        assert!(plat.is_active() && plat.tile_id == TileId::PLATFORMS.0);

        let player_path = dir.path().join("traversal_player.plr");
        terraria_player::save::PlayerSaveData::from_player(&state.player)
            .save_to_file(&player_path)
            .expect("player save must succeed");
        let (restored_player, _) =
            terraria_player::save::PlayerSaveData::load_from_file(&player_path)
                .expect("player reload must succeed")
                .into_state_and_inventory();
        assert_eq!(restored_player.active_mount, Some(ItemId::new(2430)));
    }
}
