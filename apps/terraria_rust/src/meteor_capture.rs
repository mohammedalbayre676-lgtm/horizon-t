use super::*;

impl EngineState {
    pub fn prepare_meteor_head_capture(
        &mut self,
        variant: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_hot_block_capture(true, camera)?;
        self.entities.status_messages.clear();
        match variant {
            0 => {
                for tick in 61..=600 {
                    self.tick(
                        tick,
                        &PlayerInput::idle(),
                        &mut InputState::default(),
                        camera,
                    );
                }
                if self.respawn_count != 0
                    || self
                        .entities
                        .npcs
                        .iter()
                        .filter(|n| n.active && n.npc_type == NpcId::METEOR_HEAD)
                        .count()
                        < 3
                {
                    return Err("Meteor Head natural-spawn fixture failed".into());
                }
                self.entities.status("Meteorite: natural Meteor Heads, 75-tile threshold, phasing flight (unsaved fixture)");
            }
            1 => {
                let id = self
                    .entities
                    .spawn_evil_enemy(NpcId::METEOR_HEAD, self.player.body.position);
                let tick = (61..100)
                    .find(|t| terraria_items::loot::mix_seed(t ^ u64::from(id.0)).is_multiple_of(3))
                    .ok_or("No fire contact fixture tick")?;
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
                let hp = self.player.hp;
                for t in tick + 1..=tick + 15 {
                    self.tick(t, &PlayerInput::idle(), &mut InputState::default(), camera);
                }
                if self.player.hp != hp - 1
                    || !self
                        .player
                        .has_debuff(terraria_player::buffs::Debuff::OnFire)
                    || !self.player.inventory.has_accessory(ItemId::OBSIDIAN_SKULL)
                {
                    return Err("Meteor Head fire contact failed through the skull".into());
                }
                self.entities.status("Meteor Head contact: On Fire! deals 4 HP/s; Obsidian Skull protects fire blocks (scripted unsaved contact)");
            }
            _ => {
                let id = self
                    .entities
                    .spawn_evil_enemy(NpcId::METEOR_HEAD, self.player.body.position);
                let npc = self.entities.npcs.iter().find(|n| n.id == id).unwrap();
                let seed = (0..10000)
                    .find(|seed| npc.generate_drops(*seed).iter().any(|i| i.id.0 == 5486))
                    .ok_or("No painting reward roll")?;
                self.entities
                    .npcs
                    .iter_mut()
                    .find(|n| n.id == id)
                    .unwrap()
                    .take_damage(10000, Vec2::ZERO);
                self.entities.resolve_npc_death_loot(seed);
                self.entities.resolve_npc_death_loot(seed);
                for tick in 61..=110 {
                    self.tick(
                        tick,
                        &PlayerInput::idle(),
                        &mut InputState::default(),
                        camera,
                    );
                }
                if self.player.inventory.count_item(ItemId(5486)) != 1 {
                    return Err("Meteor painting did not reach inventory exactly once".into());
                }
                for y in 44..=47 {
                    for x in 82..=87 {
                        let p = TilePos::new(x, y);
                        let mut t = self.world.get_tile(p).unwrap();
                        t.wall_id = 4;
                        self.world.set_tile(p, t);
                    }
                }
                let index = self
                    .player
                    .inventory
                    .slots
                    .iter()
                    .position(|i| i.id.0 == 5486)
                    .unwrap();
                self.player.inventory.select_slot(index);
                let target = TilePos::new(84, 47);
                self.tick(
                    111,
                    &PlayerInput::idle(),
                    &mut InputState {
                        mouse_left: true,
                        cursor_screen_pos: camera.world_to_screen(target.to_world_center()),
                        ..Default::default()
                    },
                    camera,
                );
                if self.player.inventory.count_item(ItemId(5486)) != 0
                    || self
                        .world
                        .get_tile(TilePos::new(82, 44))
                        .is_none_or(|t| t.tile_id != 242 || t.frame_x != 216 || t.frame_y != 936)
                {
                    return Err("Meteor painting input placement failed".into());
                }
                self.entities.status("The Sea of Silence: real death reward, pickup and painting placement (scripted unsaved defeat)");
            }
        }
        camera.position = WorldPos(
            self.player.center() + Vec2::new(if variant == 2 { 55.0 } else { 0.0 }, -50.0),
        );
        camera.set_zoom(if variant == 0 { 2.0 } else { 3.0 });
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meteor_natural_spawns_and_contact_fire_use_ordinary_tick_paths_without_boss_progression() {
        let mut state = EngineState::with_world(80, 50, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for variant in [0, 1] {
            state
                .prepare_meteor_head_capture(variant, &mut camera)
                .unwrap();
            assert!(!state.world_header.downed_boss_2);
            assert_eq!(state.respawn_count, 0);
        }
    }
    #[test]
    fn meteor_contact_fire_has_difficulty_durations_and_water_honey_shimmer_extinguish_it() {
        for (mode, duration) in [(0, 420), (1, 840), (2, 1050)] {
            let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(160, 100)));
            let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state.world_header.game_mode = mode;
            state.player.max_hp = 400;
            state.player.hp = 400;
            state.sync_evil_world_rules();
            let id = state
                .entities
                .spawn_evil_enemy(NpcId::METEOR_HEAD, state.player.body.position);
            let tick = (1..100)
                .find(|t| terraria_items::loot::mix_seed(t ^ u64::from(id.0)).is_multiple_of(3))
                .unwrap();
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
            assert_eq!(
                state
                    .player
                    .debuffs
                    .iter()
                    .find(|b| b.kind == terraria_player::buffs::Debuff::OnFire)
                    .unwrap()
                    .ticks,
                duration
            );
            state.entities.npcs.clear();
            for liquid in [
                terraria_core::types::LiquidType::Water,
                terraria_core::types::LiquidType::Honey,
                terraria_core::types::LiquidType::Shimmer,
            ] {
                state
                    .player
                    .apply_debuff(terraria_player::buffs::Debuff::OnFire, 100);
                let p = state.player.body.position.to_tile_pos();
                let mut t = Tile::EMPTY;
                t.set_liquid(liquid, 255);
                state.world.set_tile(p, t);
                state.tick(
                    tick + 1,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    &camera,
                );
                assert!(!state
                    .player
                    .has_debuff(terraria_player::buffs::Debuff::OnFire));
                state.world.set_tile(p, Tile::EMPTY);
            }
        }
    }
    #[test]
    fn meteor_painting_reward_places_saves_and_mines_back_without_touching_a_save_file() {
        let mut state = EngineState::with_world(80, 50, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_meteor_head_capture(2, &mut camera).unwrap();
        let world = TerrariaWorld {
            header: state.world_header.clone(),
            map: WorldMap::new(160, 100),
            chests: Vec::new(),
            signs: Vec::new(),
            entities: Vec::new(),
            town_npcs: Vec::new(),
            rooms: Vec::new(),
        };
        for y in 0..100 {
            for x in 0..160 {
                let p = TilePos::new(x, y);
                world.map.set_tile(p, state.world.get_tile(p).unwrap());
            }
        }
        let mut bytes = std::io::Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut bytes, &world).unwrap();
        bytes.set_position(0);
        let loaded = WorldStorage::load_full_seekable(&mut bytes).unwrap();
        let p = TilePos::new(87, 47);
        assert_eq!(loaded.map.get_tile(p), world.map.get_tile(p));
        let mut mining = TileInteractionManager::new();
        assert_eq!(
            mining.mine_tile(&loaded.map, p, 55, 0),
            Some((ItemId(5486), 1))
        );
        for y in 44..=47 {
            for x in 82..=87 {
                let t = loaded.map.get_tile(TilePos::new(x, y)).unwrap();
                assert!(!t.is_active());
                assert_eq!(t.wall_id, 4);
            }
        }
    }
}
