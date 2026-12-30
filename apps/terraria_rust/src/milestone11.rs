//! Application routes for the M11 summon items and live integration checks.
//! Entity AI/loot tables remain subject to their separate parity audits.
use super::*;

impl EngineState {
    pub fn is_m11_boss_summon(id: ItemId) -> bool {
        matches!(id.0, 560 | 1133 | 5120)
    }

    pub fn is_m11_treasure_bag(id: ItemId) -> bool {
        matches!(id.0, 3318 | 3322 | 5111)
    }

    pub fn try_use_m11_boss_summon(&mut self, id: ItemId) -> bool {
        if self
            .player
            .has_debuff(terraria_player::buffs::Debuff::Frozen)
            || self.player.hp <= 0
            || self.player.inventory_open
            || self.housing_query_mode
            || self.player.item_animation_ticks > 0
            || self
                .player
                .has_debuff(terraria_player::buffs::Debuff::Cursed)
            || !self.player.inventory.has_item(id, 1)
        {
            return false;
        }
        let biome = detect_biome(
            &self.world,
            self.player.body.position.to_tile_pos(),
            self.world_header.surface_layer,
            self.world_header.rock_layer,
        );
        let (kind, size, flying) = match id.0 {
            560 => (50, Vec2::new(98.0, 92.0), false),
            1133 if biome == BiomeType::Jungle => (222, Vec2::splat(66.0), true),
            5120 if biome == BiomeType::Snow => (668, Vec2::new(80.0, 110.0), false),
            _ => return false,
        };
        if self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && n.npc_type.0 == kind)
            || self.entities.npcs.iter().filter(|n| n.active).count() >= 200
        {
            return false;
        }
        // Bounded clear-air search: never consume an item if no candidate fits.
        // This is an integration placement policy, not certified retail spawn geometry.
        let spawn = self.m11_spawn_position(size, flying);
        let Some(spawn) = spawn else {
            return false;
        };
        self.sync_world_rules();
        match kind {
            50 => {
                self.entities.spawn_king_slime(spawn);
            }
            222 => {
                self.entities.spawn_queen_bee(spawn);
            }
            _ => {
                self.entities.spawn_deerclops(spawn);
            }
        }
        self.player.inventory.consume_item(id, 1);
        let ticks = self.item_registry.get(id).map_or(45, |d| d.use_time.max(1));
        self.player.item_animation_ticks = ticks;
        self.audio.play(SoundId::Roar);
        self.entities.status(match kind {
            50 => "King Slime has awoken!",
            222 => "Queen Bee has awoken!",
            _ => "Deerclops has awoken!",
        });
        true
    }

    pub fn m11_spawn_position(&self, size: Vec2, flying: bool) -> Option<WorldPos> {
        let bottom = self.player.body.position.y() + self.player.body.size.y;
        [240.0, -240.0, 320.0, -320.0].into_iter().find_map(|dx| {
            let origin = Vec2::new(
                self.player.center().x + dx - size.x * 0.5,
                bottom - size.y - if flying { 160.0 } else { 0.0 },
            );
            let min = WorldPos(origin).to_tile_pos();
            let max = WorldPos(origin + size - Vec2::splat(0.001)).to_tile_pos();
            (min.x >= 0
                && min.y >= 0
                && max.x < self.world.width_tiles as i32
                && max.y < self.world.height_tiles as i32
                && (min.y..=max.y).all(|y| {
                    (min.x..=max.x).all(|x| {
                        self.world
                            .get_tile(TilePos::new(x, y))
                            .is_some_and(|t| !t.is_solid())
                    })
                }))
            .then_some(WorldPos(origin))
        })
    }

    pub(crate) fn prepare_m11_arena(
        &mut self,
        kind: u8,
        camera: &mut Camera2D,
    ) -> Result<(ItemId, NpcId, BiomeType), String> {
        let (item, npc, biome) = match kind {
            0 => (560, 50, BiomeType::Forest),
            1 => (1133, 222, BiomeType::Jungle),
            2 => (5120, 668, BiomeType::Snow),
            _ => return Err("Unknown M11 boss capture".into()),
        };
        *self = Self::with_world(200, 120, WorldMap::new(400, 180));
        self.world_header.max_tiles_x = 400;
        self.world_header.max_tiles_y = 180;
        self.world_header.world_name = "Boss Trial".into();
        self.world_header.spawn_tile = TilePos::new(200, 120);
        self.world_header.surface_layer = 140.0;
        self.world_header.rock_layer = 160.0;
        self.player.body.position = WorldPos::new(200.0 * 16.0, 120.0 * 16.0 - 42.0);
        self.player.body.on_ground = true;
        self.player.body.velocity = Vec2::ZERO;
        self.player.inventory = Inventory::new();
        self.player.inventory.slots[0] = Item::new(ItemId(item), 2);
        for x in 0..400 {
            for y in 120..125 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        if kind > 0 {
            let rows = if kind == 1 { 3 } else { 30 };
            for y in 120..120 + rows {
                for x in 175..225 {
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = if kind == 1 { 60 } else { 147 };
                    self.world.set_tile(TilePos::new(x, y), tile);
                }
            }
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(100.0, -45.0));
        camera.set_zoom(1.5);
        Ok((ItemId(item), NpcId(npc), biome))
    }

    #[cfg(test)]
    pub fn prepare_m11_summon_capture(
        &mut self,
        kind: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        let (item, npc, biome) = self.prepare_m11_arena(kind, camera)?;
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(1400.0, 450.0),
            ..Default::default()
        };
        for tick in 1..=70 {
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
        }
        let bosses: Vec<_> = self
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && n.npc_type == npc)
            .collect();
        if self.current_biome != biome
            || self.player.inventory.count_item(item) != 1
            || bosses.len() != 1
            || bosses[0].hp != bosses[0].max_hp
            || self.player.hp <= 0
        {
            return Err(format!(
                "M11 input summon failed: item {item:?}, biome {:?}, bosses {}, HP {}",
                self.current_biome,
                bosses.len(),
                self.player.hp
            ));
        }
        self.entities.status_messages.clear();
        self.entities.status(match kind {
            0 => "King Slime: supplied Slime Crown consumed once by held LMB; full-health boss after 70 ordinary ticks (unsaved summon fixture)",
            1 => "Queen Bee: supplied Abeemination used in Jungle; full-health boss after 70 ordinary ticks (unsaved summon fixture)",
            _ => "Deerclops: supplied Deer Thing used in Snow during daytime; full-health boss after 70 ordinary ticks (unsaved summon fixture)",
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> (EngineState, Camera2D) {
        (
            EngineState::with_world(200, 120, WorldMap::new(400, 180)),
            Camera2D::new(Vec2::new(1600.0, 900.0)),
        )
    }

    #[test]
    fn all_three_summons_use_normal_held_input_and_cannot_spawn_duplicates() {
        let (mut state, mut camera) = state();
        for (kind, id) in [(0, 560), (1, 1133), (2, 5120)] {
            state.prepare_m11_summon_capture(kind, &mut camera).unwrap();
            assert!(!state.try_use_m11_boss_summon(ItemId(id)));
            assert_eq!(state.player.inventory.count_item(ItemId(id)), 1);
            assert!(
                !state.world_header.downed_slime_king
                    && !state.world_header.downed_queen_bee
                    && !state.world_header.downed_deerclops
            );
            assert_eq!(state.item_registry.get(ItemId(id)).unwrap().use_time, 45);
            // Losing a boss while LMB is held must not consume another summon.
            for npc in &mut state.entities.npcs {
                npc.active = false;
                npc.loot_generated = true;
                npc.despawned_without_loot = true;
            }
            let mut input = InputState {
                mouse_left: true,
                ..Default::default()
            };
            state.tick(71, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.inventory.count_item(ItemId(id)), 1);
            input.mouse_left = false;
            state.tick(72, &PlayerInput::idle(), &mut input, &camera);
            input.mouse_left = true;
            state.tick(73, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.inventory.count_item(ItemId(id)), 0);
            assert!(state.entities.npcs.iter().any(|n| n.active && n.boss));
        }
    }

    #[test]
    fn invalid_biomes_dead_and_cursed_players_and_full_pool_do_not_consume_summons() {
        let (mut state, mut camera) = state();
        state.prepare_m11_summon_capture(0, &mut camera).unwrap();
        for id in [1133, 5120] {
            state.player.inventory.slots[0] = Item::new(ItemId(id), 2);
            let mut input = InputState::default();
            state.tick(71, &PlayerInput::idle(), &mut input, &camera);
            input.mouse_left = true;
            state.tick(72, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.inventory.count_item(ItemId(id)), 2);
        }
        state.entities.npcs.clear();
        state.player.inventory.slots[0] = Item::new(ItemId(560), 2);
        state.player.hp = 0;
        assert!(!state.try_use_m11_boss_summon(ItemId(560)));
        state.player.hp = 100;
        state
            .player
            .apply_debuff(terraria_player::buffs::Debuff::Cursed, 60);
        assert!(!state.try_use_m11_boss_summon(ItemId(560)));
        state.player.debuffs.clear();
        state.player.inventory_open = true;
        assert!(!state.try_use_m11_boss_summon(ItemId(560)));
        state.player.inventory_open = false;
        state.housing_query_mode = true;
        assert!(!state.try_use_m11_boss_summon(ItemId(560)));
        state.housing_query_mode = false;
        for _ in 0..200 {
            state
                .entities
                .spawn_green_slime(WorldPos::new(1000.0, 1000.0));
        }
        assert!(!state.try_use_m11_boss_summon(ItemId(560)));
        assert_eq!(state.player.inventory.count_item(ItemId(560)), 2);
    }

    #[test]
    fn runtime_death_order_delivers_boss_rewards_once_and_persists_progression() {
        let (mut state, mut camera) = state();
        for (kind, npc, reward) in [(0, 50, 998), (1, 222, 2431), (2, 668, 73)] {
            state.prepare_m11_summon_capture(kind, &mut camera).unwrap();
            let boss = state
                .entities
                .npcs
                .iter_mut()
                .find(|n| n.npc_type.0 == npc)
                .unwrap();
            // Unit-test boundary injection, not a combat qualification fixture.
            boss.hp = 0;
            boss.active = false;
            state.tick(
                71,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
            assert!(state.entities.items.iter().any(|i| i.item.id.0 == reward));
            let count = state.entities.items.len();
            state.tick(
                72,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
            assert_eq!(state.entities.items.len(), count);
            let world = TerrariaWorld {
                header: state.world_header.clone(),
                map: WorldMap::new(400, 180),
                chests: vec![],
                signs: vec![],
                entities: vec![],
                town_npcs: vec![],
                rooms: vec![],
            };
            let mut bytes = std::io::Cursor::new(Vec::new());
            WorldStorage::save_full_seekable(&mut bytes, &world).unwrap();
            bytes.set_position(0);
            let loaded = WorldStorage::load_full_seekable(&mut bytes).unwrap();
            assert_eq!(
                (
                    loaded.header.downed_slime_king,
                    loaded.header.downed_queen_bee,
                    loaded.header.downed_deerclops
                ),
                (kind == 0, kind == 1, kind == 2)
            );
        }
    }

    #[test]
    fn hotbar_right_click_opens_each_m11_bag_through_the_existing_reward_path() {
        let (mut state, mut camera) = state();
        for (bag, reward) in [(3318, 3090), (3322, 3333), (5111, 5100)] {
            state.prepare_m11_summon_capture(0, &mut camera).unwrap();
            state.player.inventory.slots[0] = Item::new(ItemId(bag), 1);
            let mut input = InputState {
                mouse_right: true,
                cursor_screen_pos: Vec2::new(1450.0, 400.0),
                ..Default::default()
            };
            state.tick(71, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.inventory.count_item(ItemId(bag)), 0);
            assert_eq!(state.player.inventory.count_item(ItemId(reward)), 1);
            state.tick(72, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.inventory.count_item(ItemId(reward)), 1);
        }
    }
}
