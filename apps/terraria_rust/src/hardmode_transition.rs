//! Milestone 12 production Hardmode world transformation and altar ore progression.
//!
//! Coordinates the one-time Wall of Flesh Hardmode transition (diagonal Hallow/Evil
//! V-strip conversion with spawn protection) and Pwnhammer Demon/Crimson Altar smashing
//! into tiered Hardmode ore vein generation, world header persistence, and capture scenes.

use super::*;

pub(crate) const HARDMODE_RELEASED_MSG: &str =
    "The ancient spirits of light and dark have been released.";
const ITEM_PWNHAMMER: ItemId = ItemId(367);

impl EngineState {
    fn recompute_hardmode_lighting(&mut self) {
        let player_tile = self.player.body.position.to_tile_pos();
        self.light_map.min_tile = TilePos::new(player_tile.x - 60, player_tile.y - 45);
        self.light_propagator.compute_lighting(
            &self.world,
            &self.tile_registry,
            &mut self.light_map,
        );
    }

    fn resolve_hardmode_ore_tiers(&self) -> (TileId, TileId, TileId) {
        let seed = self.world_header.world_id as u64;
        let tier1 = match self.world_header.cobalt_tier_ore {
            107 | 221 => self.world_header.cobalt_tier_ore as u16,
            _ => {
                if seed.is_multiple_of(2) {
                    107
                } else {
                    221
                }
            }
        };
        let tier2 = match self.world_header.mythril_tier_ore {
            108 | 222 => self.world_header.mythril_tier_ore as u16,
            _ => {
                if (seed >> 1).is_multiple_of(2) {
                    108
                } else {
                    222
                }
            }
        };
        let tier3 = match self.world_header.adamantite_tier_ore {
            111 | 223 => self.world_header.adamantite_tier_ore as u16,
            _ => {
                if (seed >> 2).is_multiple_of(2) {
                    111
                } else {
                    223
                }
            }
        };
        (TileId(tier1), TileId(tier2), TileId(tier3))
    }

    /// Applies the one-time Hardmode world transformation when the Wall of Flesh is defeated.
    ///
    /// Idempotent: returns `0` immediately if `self.world_header.hard_mode` is already `true`
    /// so repeated Wall of Flesh defeats or world reloads never re-run the V-strip conversion.
    pub(crate) fn apply_hardmode_transition(&mut self) -> usize {
        if self.world_header.hard_mode {
            return 0;
        }
        self.world_header.hard_mode = true;
        self.entities.set_hard_mode(true);
        let converted = terraria_world::hardmode::trigger_hardmode_v_strip_shared(
            &self.world,
            self.world_header.crimson,
            self.world_header.world_id as u64,
            Some(self.world_header.spawn_tile.x),
        );
        self.recompute_hardmode_lighting();
        self.entities.status(HARDMODE_RELEASED_MSG);
        if self.net_server.is_some() {
            self.terrain_sync = Default::default();
        }
        tracing::info!(
            converted_tiles = converted,
            crimson = self.world_header.crimson,
            "Wall of Flesh defeated: Hardmode V-strip applied"
        );
        converted
    }

    /// Smashes a Demon or Crimson Altar (`Tile 26`) in Hardmode using Pwnhammer (`367`)
    /// or any held hammer with power >= 80, generating the corresponding Hardmode ore tier.
    pub(crate) fn smash_hardmode_altar(
        &mut self,
        pos: TilePos,
    ) -> Option<terraria_world::interaction::HardmodeOreBlessing> {
        if !self.world_header.hard_mode {
            return None;
        }
        let active_id = self.player.inventory.active_item().id;
        let hammer_power = if active_id == ITEM_PWNHAMMER {
            80
        } else {
            self.item_registry
                .get(active_id)
                .map_or(0, |def| def.hammer_power)
        };
        if hammer_power < 80 {
            return None;
        }

        let (tier1, tier2, tier3) = self.resolve_hardmode_ore_tiers();
        self.tile_interaction.altars_smashed = self.world_header.altar_count.max(0) as u32;
        self.tile_interaction.tier1_ore = Some(tier1);
        self.tile_interaction.tier2_ore = Some(tier2);
        self.tile_interaction.tier3_ore = Some(tier3);

        let result = self.tile_interaction.smash_altar(
            &self.world,
            pos,
            hammer_power,
            self.world_header.hard_mode,
        )?;

        self.world_header.altar_count = result.altars_smashed_count as i32;
        match result.tier {
            1 => self.world_header.cobalt_tier_ore = i32::from(result.ore_tile.0),
            2 => self.world_header.mythril_tier_ore = i32::from(result.ore_tile.0),
            _ => self.world_header.adamantite_tier_ore = i32::from(result.ore_tile.0),
        }

        let ore_seed = (self.world_header.world_id as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ u64::from(result.altars_smashed_count).wrapping_mul(0xbf58_476d_1ce4_e5b9)
            ^ ((pos.x as u64) << 32)
            ^ (pos.y as u64 & 0xffff_ffff);
        let placed = terraria_world::hardmode::spawn_altar_ore_veins_shared(
            &self.world,
            result.ore_tile,
            result.tier,
            result.altars_smashed_count,
            ore_seed,
        );

        self.audio.play_spatial(
            SoundId::AltarSmash,
            pos.to_world_center(),
            self.player.body.position,
        );
        self.recompute_hardmode_lighting();
        self.entities.status(result.message());
        if self.net_server.is_some() {
            self.terrain_sync = Default::default();
        }
        tracing::info!(
            altar_pos = ?result.altar_pos,
            altar_count = result.altars_smashed_count,
            blessing = ?result.blessing,
            ore_blocks = placed,
            "Smashed Hardmode altar and generated ore veins"
        );
        Some(result.blessing)
    }

    /// Prepares a deterministic before/after Hardmode V-strip capture scene showing
    /// both diagonal arms (Hallow left, Evil right) and the protected Forest spawn base.
    pub(crate) fn prepare_hardmode_transition_capture(
        &mut self,
        camera: &mut Camera2D,
        after: bool,
    ) -> Result<(), String> {
        *self = Self::with_world(200, 90, WorldMap::new(400, 180));
        self.world_header.max_tiles_x = 400;
        self.world_header.max_tiles_y = 180;
        self.world_header.world_name = "Hardmode Capture".into();
        self.world_header.world_id = 0;
        self.world_header.crimson = false;
        self.world_header.hard_mode = false;
        self.world_header.spawn_tile = TilePos::new(200, 90);
        self.world_header.surface_layer = 90.0;
        self.world_header.rock_layer = 130.0;
        self.is_daytime = true;

        let mut grass = Tile::EMPTY;
        grass.set_active(true);
        grass.tile_id = 2;

        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;

        let mut sand = Tile::EMPTY;
        sand.set_active(true);
        sand.tile_id = 53;

        let mut ice = Tile::EMPTY;
        ice.set_active(true);
        ice.tile_id = 161;

        for x in 0..400 {
            self.world.set_tile(TilePos::new(x, 90), grass);
            for y in 91..160 {
                self.world.set_tile(TilePos::new(x, y), stone);
            }
        }
        for band in [140..168, 232..260] {
            for x in band {
                for y in 92..96 {
                    self.world.set_tile(TilePos::new(x, y), sand);
                }
                for y in 97..101 {
                    self.world.set_tile(TilePos::new(x, y), ice);
                }
            }
        }

        // Protected spawn base structure with wood floor, torch, and storage chest.
        let mut wood = Tile::EMPTY;
        wood.set_active(true);
        wood.tile_id = 30;
        for x in 194..=206 {
            self.world.set_tile(TilePos::new(x, 90), wood);
        }
        let mut torch = Tile::EMPTY;
        torch.set_active(true);
        torch.tile_id = 4;
        torch.frame_x = 0;
        torch.frame_y = 0;
        self.world.set_tile(TilePos::new(204, 89), torch);

        for dy in 0..2 {
            for dx in 0..2 {
                let mut chest_tile = Tile::EMPTY;
                chest_tile.set_active(true);
                chest_tile.tile_id = 21;
                chest_tile.frame_x = (dx * 18) as i16;
                chest_tile.frame_y = (dy * 18) as i16;
                self.world
                    .set_tile(TilePos::new(196 + dx, 88 + dy), chest_tile);
            }
        }
        self.chests.push(terraria_world_format::Chest::new(
            196,
            88,
            "Spawn Chest".into(),
        ));

        self.player.body.position =
            WorldPos::new(200.0 * TILE_SIZE, 90.0 * TILE_SIZE - PLAYER_HEIGHT);
        self.player.body.on_ground = true;
        self.player.body.velocity = Vec2::ZERO;
        self.player.inventory = Inventory::new();
        self.player.inventory.slots[0] = Item::new(ITEM_PWNHAMMER, 1);
        self.player.inventory.select_slot(0);

        camera.position = WorldPos::new(200.0 * TILE_SIZE, 102.0 * TILE_SIZE);
        camera.set_zoom(0.75);

        if after {
            let converted = self.apply_hardmode_transition();
            if converted == 0 || !self.world_header.hard_mode {
                return Err("Hardmode transition capture did not convert V-strip terrain".into());
            }
        } else {
            self.recompute_hardmode_lighting();
            self.entities.status_messages.clear();
            self.entities
                .status("Pre-Hardmode terrain prior to Wall of Flesh defeat (unsaved fixture)");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place_demon_altar(world: &WorldMap, origin: TilePos) {
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for dx in 0..3 {
            world.set_tile(TilePos::new(origin.x + dx, origin.y + 2), stone);
        }
        for dy in 0..2 {
            for dx in 0..3 {
                let mut altar = Tile::EMPTY;
                altar.set_active(true);
                altar.tile_id = 26;
                altar.frame_x = (dx * 18) as i16;
                altar.frame_y = (dy * 18) as i16;
                world.set_tile(TilePos::new(origin.x + dx, origin.y + dy), altar);
            }
        }
    }

    fn place_chest_2x2(state: &mut EngineState, origin: TilePos, name: &str, item: Item) {
        for dy in 0..2 {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 21;
                tile.frame_x = (dx * 18) as i16;
                tile.frame_y = (dy * 18) as i16;
                state
                    .world
                    .set_tile(TilePos::new(origin.x + dx, origin.y + dy), tile);
            }
        }
        let mut chest = terraria_world_format::Chest::new(origin.x, origin.y, name.into());
        chest.items[0] = terraria_world_format::ChestItem {
            id: item.id,
            stack: item.stack as i16,
            prefix: item.prefix,
        };
        state.chests.push(chest);
    }

    fn count_tile_id(world: &WorldMap, tile_id: u16) -> usize {
        (0..world.height_tiles as i32)
            .flat_map(|y| (0..world.width_tiles as i32).map(move |x| TilePos::new(x, y)))
            .filter(|&p| {
                world
                    .get_tile(p)
                    .is_some_and(|t| t.is_active() && t.tile_id == tile_id)
            })
            .count()
    }

    fn find_tile_id(world: &WorldMap, tile_id: u16) -> Option<TilePos> {
        for y in 0..world.height_tiles as i32 {
            for x in 0..world.width_tiles as i32 {
                let p = TilePos::new(x, y);
                if world
                    .get_tile(p)
                    .is_some_and(|t| t.is_active() && t.tile_id == tile_id)
                {
                    return Some(p);
                }
            }
        }
        None
    }

    fn craft_by_result(state: &mut EngineState, result_id: ItemId) -> bool {
        let indices: Vec<usize> = state
            .crafting_registry
            .recipes
            .iter()
            .enumerate()
            .filter_map(|(idx, recipe)| (recipe.result.id == result_id).then_some(idx))
            .collect();
        for idx in indices {
            if session_crafting::craft(
                &state.crafting_registry,
                &state.item_registry,
                &state.world,
                state.player.body.position,
                &mut state.player.inventory,
                idx,
            ) {
                return true;
            }
        }
        false
    }

    #[test]
    fn hardmode_transition_converts_terrain_once_preserves_chests_and_persists() {
        let mut state = EngineState::with_world(200, 90, WorldMap::new(400, 180));
        state.world_header.max_tiles_x = 400;
        state.world_header.max_tiles_y = 180;
        state.world_header.world_name = "Hardmode E2E".into();
        state.world_header.world_id = 0; // Hallow left, Corruption right
        state.world_header.crimson = false;
        state.world_header.hard_mode = false;
        state.world_header.altar_count = 0;
        state.world_header.cobalt_tier_ore = 107;
        state.world_header.mythril_tier_ore = 108;
        state.world_header.adamantite_tier_ore = 111;
        state.world_header.spawn_tile = TilePos::new(200, 90);
        state.world_header.surface_layer = 90.0;
        state.world_header.rock_layer = 130.0;
        state.player.body.position =
            WorldPos::new(200.0 * TILE_SIZE, 90.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.player.inventory = Inventory::new();

        // Populate natural surface Grass, underground Stone, plus Sand & Ice bands in both V arms.
        let mut grass = Tile::EMPTY;
        grass.set_active(true);
        grass.tile_id = 2;
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        let mut sand = Tile::EMPTY;
        sand.set_active(true);
        sand.tile_id = 53;
        let mut ice = Tile::EMPTY;
        ice.set_active(true);
        ice.tile_id = 161;

        for x in 0..400 {
            state.world.set_tile(TilePos::new(x, 90), grass);
            for y in 91..160 {
                state.world.set_tile(TilePos::new(x, y), stone);
            }
        }
        for band in [145..168, 232..255] {
            for x in band {
                for y in 92..95 {
                    state.world.set_tile(TilePos::new(x, y), sand);
                }
                for y in 97..100 {
                    state.world.set_tile(TilePos::new(x, y), ice);
                }
            }
        }

        // Place a Chest inside the Hallow V-strip and another at spawn.
        let strip_chest = TilePos::new(153, 88);
        let spawn_chest = TilePos::new(196, 88);
        place_chest_2x2(
            &mut state,
            strip_chest,
            "Strip Chest",
            Item::new(ItemId::SPACE_GUN, 1),
        );
        place_chest_2x2(
            &mut state,
            spawn_chest,
            "Spawn Chest",
            Item::new(ItemId::OBSIDIAN_SHIELD, 1),
        );

        // Place 3 Demon Altars on solid stone supports.
        let altar1 = TilePos::new(100, 88);
        let altar2 = TilePos::new(106, 88);
        let altar3 = TilePos::new(112, 88);
        for origin in [altar1, altar2, altar3] {
            place_demon_altar(&state.world, origin);
        }

        // Pre-Hardmode guard: even Pwnhammer cannot smash altars before Wall of Flesh defeat.
        state.player.inventory.slots[0] = Item::new(ITEM_PWNHAMMER, 1);
        state.player.inventory.select_slot(0);
        assert!(state.smash_hardmode_altar(altar1).is_none());
        assert_eq!(state.world_header.altar_count, 0);

        // 1. Trigger Hardmode transition (first time).
        let converted = state.apply_hardmode_transition();
        assert!(
            converted > 100,
            "Expected substantial V-strip conversion, got {converted}"
        );
        assert!(state.world_header.hard_mode);
        assert!(state.entities.hard_mode);
        assert_eq!(
            state
                .entities
                .status_messages
                .iter()
                .filter(|(msg, _)| msg == HARDMODE_RELEASED_MSG)
                .count(),
            1
        );

        // Verify Hallow left V-strip tiles converted.
        assert_eq!(
            state.world.get_tile(TilePos::new(153, 90)).unwrap().tile_id,
            109
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(156, 93)).unwrap().tile_id,
            116
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(162, 98)).unwrap().tile_id,
            164
        );
        assert_eq!(
            state
                .world
                .get_tile(TilePos::new(169, 105))
                .unwrap()
                .tile_id,
            117
        );

        // Verify Corruption right V-strip tiles converted.
        assert_eq!(
            state.world.get_tile(TilePos::new(247, 90)).unwrap().tile_id,
            23
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(244, 93)).unwrap().tile_id,
            112
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(238, 98)).unwrap().tile_id,
            163
        );
        assert_eq!(
            state
                .world
                .get_tile(TilePos::new(231, 105))
                .unwrap()
                .tile_id,
            25
        );

        // Verify spawn protection band (200 +/- 24) untouched even inside the V arms.
        assert_eq!(
            state
                .world
                .get_tile(TilePos::new(184, 120))
                .unwrap()
                .tile_id,
            1
        );
        assert_eq!(
            state
                .world
                .get_tile(TilePos::new(216, 120))
                .unwrap()
                .tile_id,
            1
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(190, 90)).unwrap().tile_id,
            2
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(210, 90)).unwrap().tile_id,
            2
        );

        // Verify Chests & Altars are preserved.
        assert_eq!(state.world.get_tile(strip_chest).unwrap().tile_id, 21);
        assert_eq!(state.world.get_tile(spawn_chest).unwrap().tile_id, 21);
        assert_eq!(state.chests.len(), 2);
        assert_eq!(state.chests[0].items[0].id, ItemId::SPACE_GUN);
        assert_eq!(state.world.get_tile(altar1).unwrap().tile_id, 26);

        // 2. Idempotency: second call returns 0 and changes nothing.
        assert_eq!(state.apply_hardmode_transition(), 0);
        assert_eq!(
            state
                .entities
                .status_messages
                .iter()
                .filter(|(msg, _)| msg == HARDMODE_RELEASED_MSG)
                .count(),
            1
        );

        // 3. Smash 3 Demon Altars with Pwnhammer (weak hammer must be rejected first).
        state.player.inventory.slots[1] = Item::new(ItemId::WOODEN_HAMMER, 1);
        state.player.inventory.select_slot(1);
        assert!(state.smash_hardmode_altar(altar1).is_none());
        assert_eq!(state.world.get_tile(altar1).unwrap().tile_id, 26);

        state.player.inventory.select_slot(0); // Pwnhammer (367)
        assert_eq!(
            state.smash_hardmode_altar(altar1),
            Some(HardmodeOreBlessing::Cobalt)
        );
        assert!(!state.world.get_tile(altar1).unwrap().is_active());
        assert_eq!(
            state.smash_hardmode_altar(altar2),
            Some(HardmodeOreBlessing::Mythril)
        );
        assert_eq!(
            state.smash_hardmode_altar(altar3),
            Some(HardmodeOreBlessing::Adamantite)
        );
        assert_eq!(state.world_header.altar_count, 3);
        assert_eq!(state.world_header.cobalt_tier_ore, 107);
        assert_eq!(state.world_header.mythril_tier_ore, 108);
        assert_eq!(state.world_header.adamantite_tier_ore, 111);

        let cobalt_vein = find_tile_id(&state.world, 107).expect("Tier 1 Cobalt veins must spawn");
        let mythril_vein =
            find_tile_id(&state.world, 108).expect("Tier 2 Mythril veins must spawn");
        let adamantite_vein =
            find_tile_id(&state.world, 111).expect("Tier 3 Adamantite veins must spawn");
        assert!(count_tile_id(&state.world, 107) > 1);
        assert!(count_tile_id(&state.world, 108) > 1);
        assert!(count_tile_id(&state.world, 111) > 1);

        // 4. Mine spawned Hardmode ore tiles through TileInteractionManager.
        let molten_pick_power = state
            .item_registry
            .get(ItemId(122))
            .expect("Molten Pickaxe registered")
            .pickaxe_power;
        assert_eq!(molten_pick_power, 100);

        let mut mined_cobalt = None;
        for _ in 0..4 {
            if let Some(drop) =
                state
                    .tile_interaction
                    .mine_tile(&state.world, cobalt_vein, molten_pick_power, 0)
            {
                mined_cobalt = Some(drop);
                break;
            }
        }
        assert_eq!(mined_cobalt, Some((ItemId(364), 1)));

        let mut mined_mythril = None;
        for _ in 0..5 {
            if let Some(drop) = state
                .tile_interaction
                .mine_tile(&state.world, mythril_vein, 110, 0)
            {
                mined_mythril = Some(drop);
                break;
            }
        }
        assert_eq!(mined_mythril, Some((ItemId(365), 1)));

        let mut mined_adamantite = None;
        for _ in 0..5 {
            if let Some(drop) =
                state
                    .tile_interaction
                    .mine_tile(&state.world, adamantite_vein, 150, 0)
            {
                mined_adamantite = Some(drop);
                break;
            }
        }
        assert_eq!(mined_adamantite, Some((ItemId(366), 1)));

        // 5. Smelt Hardmode bars and craft Mythril Anvil, Adamantite Forge, and Molten Pickaxe.
        assert!(TileInteractionManager::place_tile(
            &state.world,
            TilePos::new(199, 89),
            TileId(16)
        ));
        assert!(TileInteractionManager::place_tile(
            &state.world,
            TilePos::new(202, 88),
            TileId(77)
        ));
        state
            .player
            .inventory
            .add_item(Item::new(ItemId(364), 3), 9999);
        state
            .player
            .inventory
            .add_item(Item::new(ItemId(365), 40), 9999);
        state
            .player
            .inventory
            .add_item(Item::new(ItemId(366), 34), 9999);
        state
            .player
            .inventory
            .add_item(Item::new(ItemId(221), 1), 9999);
        state
            .player
            .inventory
            .add_item(Item::new(ItemId(175), 20), 9999);

        assert!(craft_by_result(&mut state, ItemId(381))); // Cobalt Bar
        for _ in 0..10 {
            assert!(craft_by_result(&mut state, ItemId(382))); // 10x Mythril Bar
        }
        assert!(craft_by_result(&mut state, ItemId(525))); // Mythril Anvil
        assert_eq!(state.player.inventory.count_item(ItemId(525)), 1);

        // Place Mythril Anvil (134) nearby to craft Adamantite Forge (524) and Molten Pickaxe (122).
        assert!(TileInteractionManager::place_tile(
            &state.world,
            TilePos::new(194, 89),
            TileId(134)
        ));
        assert!(craft_by_result(&mut state, ItemId(524))); // Adamantite Forge
        assert!(craft_by_result(&mut state, ItemId(122))); // Molten Pickaxe (at Mythril Anvil)

        // Place Adamantite Forge (133) nearby (x=205..=207, within 5 tiles of player at x=200)
        // and smelt Adamantite Bar (391).
        assert!(TileInteractionManager::place_tile(
            &state.world,
            TilePos::new(205, 88),
            TileId(133)
        ));
        assert!(craft_by_result(&mut state, ItemId(391))); // Adamantite Bar

        let cobalt_remaining = count_tile_id(&state.world, 107);
        let mythril_remaining = count_tile_id(&state.world, 108);
        let adamantite_remaining = count_tile_id(&state.world, 111);
        assert!(cobalt_remaining > 0 && mythril_remaining > 0 && adamantite_remaining > 0);

        // 6. Save owned scratch world & player profile, reload both, and verify persistence.
        let scratch = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(scratch.path().to_path_buf());
        state.use_owned_destination([42; 16]);
        let world_path = state.save_progress().unwrap();
        state.save_player_profile().unwrap();
        let player_path = state.active_player_path.clone().unwrap();

        let reloaded_world = WorldStorage::load_full_from_file(&world_path).unwrap();
        assert!(reloaded_world.header.hard_mode);
        assert_eq!(reloaded_world.header.altar_count, 3);
        state.install_loaded_world(reloaded_world, world_path);
        state.load_player_profile(&player_path).unwrap();

        assert!(state.world_header.hard_mode);
        assert!(state.entities.hard_mode);
        assert_eq!(state.world_header.altar_count, 3);
        assert_eq!(state.world_header.cobalt_tier_ore, 107);
        assert_eq!(state.world_header.mythril_tier_ore, 108);
        assert_eq!(state.world_header.adamantite_tier_ore, 111);

        // V-strip, protected spawn, chests, and altar ore veins all survive reload.
        assert_eq!(
            state.world.get_tile(TilePos::new(153, 90)).unwrap().tile_id,
            109
        );
        assert_eq!(
            state
                .world
                .get_tile(TilePos::new(169, 105))
                .unwrap()
                .tile_id,
            117
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(247, 90)).unwrap().tile_id,
            23
        );
        assert_eq!(
            state
                .world
                .get_tile(TilePos::new(231, 105))
                .unwrap()
                .tile_id,
            25
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(190, 90)).unwrap().tile_id,
            2
        );
        assert_eq!(state.world.get_tile(strip_chest).unwrap().tile_id, 21);
        assert_eq!(state.chests.len(), 2);
        assert_eq!(state.chests[0].items[0].id, ItemId::SPACE_GUN);
        assert_eq!(count_tile_id(&state.world, 107), cobalt_remaining);
        assert_eq!(count_tile_id(&state.world, 108), mythril_remaining);
        assert_eq!(count_tile_id(&state.world, 111), adamantite_remaining);

        // Crafted Hardmode gear and Pwnhammer survive player reload.
        assert_eq!(state.player.inventory.count_item(ITEM_PWNHAMMER), 1);
        assert_eq!(state.player.inventory.count_item(ItemId(381)), 1);
        assert_eq!(state.player.inventory.count_item(ItemId(391)), 1);
        assert_eq!(state.player.inventory.count_item(ItemId(525)), 1);
        assert_eq!(state.player.inventory.count_item(ItemId(524)), 1);
        assert_eq!(state.player.inventory.count_item(ItemId(122)), 1);

        // Re-running Hardmode transition after reload remains a strict no-op.
        assert_eq!(state.apply_hardmode_transition(), 0);
    }

    #[test]
    fn prepare_hardmode_transition_capture_renders_before_and_after_v_strip() {
        let mut state = EngineState::with_world(200, 90, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));

        state
            .prepare_hardmode_transition_capture(&mut camera, false)
            .unwrap();
        assert!(!state.world_header.hard_mode);
        assert_eq!(
            state.world.get_tile(TilePos::new(153, 90)).unwrap().tile_id,
            2
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(247, 90)).unwrap().tile_id,
            2
        );

        state
            .prepare_hardmode_transition_capture(&mut camera, true)
            .unwrap();
        assert!(state.world_header.hard_mode);
        assert_eq!(
            state.world.get_tile(TilePos::new(153, 90)).unwrap().tile_id,
            109
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(247, 90)).unwrap().tile_id,
            23
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(190, 90)).unwrap().tile_id,
            2
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(196, 88)).unwrap().tile_id,
            21
        );
    }
}
