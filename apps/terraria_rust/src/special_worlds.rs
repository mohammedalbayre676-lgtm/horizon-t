use super::*;
use std::sync::Weak;
use terraria_world::special::{scan_world_conditions, SpecialSeedRules, WorldConditions};

#[derive(Default)]
pub struct SpecialWorldState {
    world: Weak<WorldMap>,
    pub conditions: Option<WorldConditions>,
    pub dungeon_reward_available: bool,
}

impl EngineState {
    pub fn prepare_special_world_capture(
        &mut self,
        flight: bool,
        skyblock_seed: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        // Explicit synthetic worlds stay in memory and never pass through the save path.
        *self = Self::with_world(160, 90, Arc::new(WorldMap::new(320, 180)));
        self.world_header.max_tiles_x = 320;
        self.world_header.max_tiles_y = 180;
        self.world_header.surface_layer = 100.0;
        self.world_header.rock_layer = 130.0;
        self.world_header.skyblock_world = skyblock_seed;
        self.player.max_hp = 400;
        self.player.hp = 400;
        for y in 90..95 {
            for x in 130..=190 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = if y == 90 { 23 } else { 25 };
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        self.spawn_pos = self.player.body.position;
        self.current_biome = BiomeType::Corruption;
        self.summon_evil_boss(false);
        if flight {
            for tick in 1..=90 {
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
            }
            if !self.entities.skyblock_flight
                || !self.entities.npcs.iter().any(|n| {
                    n.active && n.npc_type == NpcId::EATER_OF_WORLDS_HEAD && n.skyblock_flight
                })
            {
                return Err("Sparse-world encounter failed to retain a flying Eater".into());
            }
            self.entities.status(if skyblock_seed {
                "Skyblock: sparse island, live Eater flight without ground (unsaved fixture)"
            } else {
                "1.4.5.0 sparse world: Eater flight without the Skyblock seed (unsaved fixture)"
            });
        } else {
            // Scripted defeat verifies progression and native reward presentation, not combat.
            for npc in &mut self.entities.npcs {
                npc.hp = 0;
                npc.active = false;
            }
            self.record_boss_defeats();
            self.record_boss_defeats();
            let rewards: Vec<_> = self
                .entities
                .items
                .iter()
                .filter(|i| Self::is_dungeon_material(i.item.id))
                .map(|i| i.item)
                .collect();
            if rewards.len() != 4 {
                return Err("A no-Dungeon defeat must award exactly four material stacks".into());
            }
            self.entities.npcs.clear();
            self.entities.items.clear();
            self.player.inventory = Inventory::new();
            for (index, item) in rewards.into_iter().enumerate() {
                self.player.inventory.slots[index] = item;
            }
            // Place a sample floor and each wall through the actual primary-action path.
            let mut tick = 1;
            for (slot, positions) in [
                (0, vec![(163, 89), (164, 89), (165, 89)]),
                (1, vec![(163, 88), (163, 89)]),
                (2, vec![(164, 88), (164, 89)]),
                (3, vec![(165, 88), (165, 89)]),
            ] {
                self.player.inventory.select_slot(slot);
                for (x, y) in positions {
                    let pos = TilePos::new(x, y);
                    self.tick(
                        tick,
                        &PlayerInput::idle(),
                        &mut InputState {
                            mouse_left: true,
                            cursor_screen_pos: camera.world_to_screen(pos.to_world_center()),
                            ..Default::default()
                        },
                        camera,
                    );
                    tick += 1;
                    let tile = self.world.get_tile(pos).unwrap();
                    if (slot == 0 && !tile.is_active()) || (slot > 0 && tile.wall_id == 0) {
                        return Err("Dungeon reward input placement failed".into());
                    }
                }
            }
            // Keep all four acquired native icons visible alongside their placed examples.
            self.player.inventory.select_slot(0);
            self.entities.status("No Dungeon: one matching brick/wall palette, placed through ordinary input (scripted unsaved defeat)");
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(35.0, -25.0));
        camera.set_zoom(if flight { 1.5 } else { 3.0 });
        self.recompute_lighting();
        Ok(())
    }

    pub fn award_missing_dungeon_materials(&mut self, pos: WorldPos, seed: u64) {
        if self.special_world.conditions.is_none()
            || self.special_world.world.as_ptr() != Arc::as_ptr(&self.world)
        {
            self.refresh_special_world_conditions(1);
        }
        if !self.special_world.dungeon_reward_available {
            return;
        }
        self.special_world.dungeon_reward_available = false;
        if scan_world_conditions(&self.world).has_dungeon {
            return;
        }
        for item in terraria_items::loot::evil_boss_dungeon_materials(seed) {
            self.entities
                .spawn_dropped_item(item, pos, Vec2::new(0.0, -2.0));
        }
    }

    pub fn special_seed_rules(&self) -> SpecialSeedRules {
        SpecialSeedRules::from_world_flags(
            self.world_header.drunk_world,
            self.world_header.get_good_world,
            self.world_header.celebration_world,
            self.world_header.dont_starve_world,
            self.world_header.not_the_bees_world,
            self.world_header.remix_world,
            self.world_header.no_traps_world,
            self.world_header.zenith_world,
            self.world_header.skyblock_world,
        )
    }

    pub fn is_dungeon_material(id: ItemId) -> bool {
        matches!(id.0, 134 | 137 | 139 | 5365..=5373)
    }

    pub fn place_dungeon_material(&mut self, id: ItemId, pos: TilePos) -> bool {
        if !Self::is_dungeon_material(id) || !self.player.inventory.has_item(id, 1) {
            return false;
        }
        let Some(definition) = self.item_registry.get(id) else {
            return false;
        };
        let placed = if let Some(wall) = definition.creates_wall {
            terraria_world::wall_placement::place_wall(&self.world, pos, wall)
        } else if let Some(tile) = definition.creates_tile {
            TileInteractionManager::can_place_tile(
                &self.world,
                pos,
                tile,
                self.player.body.position,
                self.player.body.size,
            ) && TileInteractionManager::place_tile(&self.world, pos, tile)
        } else {
            false
        };
        if placed {
            self.player.inventory.consume_item(id, 1);
        }
        placed
    }

    pub fn refresh_special_world_conditions(&mut self, tick: u64) {
        let world_changed = self.special_world.world.as_ptr() != Arc::as_ptr(&self.world);
        if world_changed || self.special_world.conditions.is_none() || tick.is_multiple_of(6000) {
            let conditions = scan_world_conditions(&self.world);
            self.special_world.dungeon_reward_available = !conditions.has_dungeon;
            self.special_world.conditions = Some(conditions);
            self.special_world.world = Arc::downgrade(&self.world);
        }
        // Target 1.4.5.0: the density rule applies to every world. The additional
        // Skyblock seed requirement was introduced in 1.4.5.4.
        self.entities.skyblock_flight = self
            .special_world
            .conditions
            .is_some_and(|c| c.below_skyblock_threshold(&self.world));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dungeon_material_rewards_require_an_absent_dungeon_are_once_per_scan_and_place_through_both_inputs(
    ) {
        for left in [false, true] {
            let mut state = EngineState::with_world(30, 30, Arc::new(WorldMap::new(100, 100)));
            let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state.award_missing_dungeon_materials(state.player.body.position, 17);
            assert_eq!(state.entities.items.len(), 4);
            state.award_missing_dungeon_materials(state.player.body.position, 18);
            assert_eq!(state.entities.items.len(), 4);
            state.refresh_special_world_conditions(6000);
            state.award_missing_dungeon_materials(state.player.body.position, 19);
            assert_eq!(state.entities.items.len(), 8);
            state.entities.items.clear(); // Keep the placement stage independent of reward pickup.
            let target = state.player.body.position.to_tile_pos();
            let target = TilePos::new(target.x + 3, target.y + 1);
            let mut support = Tile::EMPTY;
            support.set_active(true);
            support.tile_id = 1;
            state
                .world
                .set_tile(TilePos::new(target.x, target.y + 1), support);
            for (index, id) in [ItemId(134), ItemId(5366)].into_iter().enumerate() {
                state.player.inventory.slots[0] = Item::new(id, 2);
                state.player.inventory.select_slot(0);
                let mut input = InputState {
                    mouse_left: left,
                    mouse_right: !left,
                    cursor_screen_pos: camera.world_to_screen(target.to_world_center()),
                    ..Default::default()
                };
                state.tick(index as u64 + 1, &PlayerInput::idle(), &mut input, &camera);
                assert_eq!(state.player.inventory.count_item(id), 1);
                if index == 0 {
                    assert_eq!(state.world.get_tile(target).unwrap().tile_id, 41);
                } else {
                    assert_eq!(state.world.get_tile(target).unwrap().wall_id, 94);
                }
                let mut input = InputState {
                    mouse_left: left,
                    mouse_right: !left,
                    cursor_screen_pos: camera.world_to_screen(target.to_world_center()),
                    ..Default::default()
                };
                state.tick(index as u64 + 3, &PlayerInput::idle(), &mut input, &camera);
                assert_eq!(
                    state.player.inventory.count_item(id),
                    1,
                    "Blocked placement cannot consume another item"
                );
            }
            state.refresh_special_world_conditions(12000);
            let count = state.entities.items.len();
            state.award_missing_dungeon_materials(state.player.body.position, 20);
            assert_eq!(state.entities.items.len(), count);
        }
    }
    #[test]
    fn dungeon_rewards_follow_complete_boss_deaths_in_all_world_modes_without_duplicate_awards() {
        for crimson in [false, true] {
            for mode in [0, 1, 2, 3] {
                for dungeon in [false, true] {
                    let mut state =
                        EngineState::with_world(30, 30, Arc::new(WorldMap::new(100, 100)));
                    state.world_header.game_mode = mode;
                    if dungeon {
                        let mut t = Tile::EMPTY;
                        t.wall_id = 99;
                        state.world.set_tile(TilePos::new(1, 1), t);
                    }
                    state.summon_evil_boss(crimson);
                    state.entities.npcs[0].active = false; // Despawn cannot award progression materials.
                    state.record_boss_defeats();
                    assert!(state.entities.items.is_empty());
                    for npc in &mut state.entities.npcs {
                        npc.hp = 0;
                        npc.active = false;
                    }
                    state.record_boss_defeats();
                    state.record_boss_defeats();
                    let materials = state
                        .entities
                        .items
                        .iter()
                        .filter(|i| EngineState::is_dungeon_material(i.item.id))
                        .count();
                    assert_eq!(materials, if dungeon { 0 } else { 4 });
                }
            }
        }
    }
    #[test]
    fn sparse_world_flight_does_not_require_a_seed_in_1450_and_stops_at_the_threshold() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(100, 100)));
        assert!(!state.world_header.skyblock_world);
        state.refresh_special_world_conditions(1);
        assert!(state.entities.skyblock_flight);
        state.summon_evil_boss(false);
        let head = &mut state.entities.npcs[0];
        assert!(head.skyblock_flight);
        head.body.position = WorldPos::new(600.0, 600.0);
        head.body.velocity = Vec2::ZERO;
        // An empty sky must accelerate toward a target above, without needing ground.
        head.update_ai(
            WorldPos::new(650.0, 500.0),
            &state.world,
            &state.tile_registry,
        );
        assert!(head.body.velocity.y < 0.0);
        state.world_header.skyblock_world = true;
        state.refresh_special_world_conditions(2);
        assert!(state.entities.skyblock_flight);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        for y in 0..10 {
            for x in 0..100 {
                state.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        state.refresh_special_world_conditions(6000);
        assert!(!state.entities.skyblock_flight);
        state.entities.set_difficulty_factor(1.0);
        // The normal tick updates all existing segments, not only future spawns.
        state.entities.update(
            &state.world,
            &state.tile_registry,
            WorldPos::new(650.0, 500.0),
            &mut state.player.inventory,
            9999,
        );
        assert!(state.entities.npcs.iter().all(|n| !n.skyblock_flight));
    }
    #[test]
    fn replacing_the_world_refreshes_special_world_conditions_without_retaining_ownership() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(100, 100)));
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        for y in 0..10 {
            for x in 0..100 {
                state.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        tile.wall_id = 99;
        state.world.set_tile(TilePos::new(1, 1), tile);
        state.refresh_special_world_conditions(1);
        assert!(!state.entities.skyblock_flight);
        assert!(!state.special_world.dungeon_reward_available);
        state.world = Arc::new(WorldMap::new(100, 100));
        state.refresh_special_world_conditions(2);
        assert!(state.entities.skyblock_flight);
        assert!(state.special_world.dungeon_reward_available);
        assert_eq!(Arc::strong_count(&state.world), 1);
    }
    #[test]
    fn zenith_header_composes_celebration_and_worthy_while_standalone_celebration_stays_distinct() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(100, 100)));
        state.world_header.celebration_world = true;
        let celebration = state.special_seed_rules();
        assert!(celebration.celebration_world);
        assert!(celebration.is_standalone_celebration());
        assert!(!celebration.for_the_worthy);
        state.world_header.celebration_world = false;
        state.world_header.zenith_world = true;
        let zenith = state.special_seed_rules();
        assert!(zenith.celebration_world);
        assert!(zenith.for_the_worthy);
        assert!(zenith.remix_world);
        assert!(zenith.constant_world);
        assert!(!zenith.is_standalone_celebration());
    }
}
