//! Runs a prepared King Slime encounter through the normal gameplay input handlers.
use super::*;
use terraria_items::reforge::ItemPrefix;

impl EngineState {
    pub(crate) fn prepare_king_slime_trial(
        &mut self,
        camera: &mut Camera2D,
        expert: bool,
        mid_fight: bool,
    ) -> Result<(), String> {
        let (crown, npc_type, _) = self.prepare_m11_arena(0, camera)?;
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for y in 52..120 {
            for x in [19, 20, 379, 380] {
                self.world.set_tile(TilePos::new(x, y), stone);
            }
        }
        self.world_header.game_mode = i32::from(expert);
        self.player.hp = 400;
        self.player.max_hp = 400;
        self.player.inventory.armor = [
            ItemId::METEOR_HELMET,
            ItemId::METEOR_SUIT,
            ItemId::METEOR_LEGGINGS,
        ]
        .map(|id| Item::new(id, 1));
        for (slot, id) in self.player.inventory.accessories.iter_mut().zip([
            ItemId::LIGHTNING_BOOTS,
            ItemId::CLOUD_IN_A_BOTTLE,
            ItemId::ROCKET_BOOTS,
            ItemId::OBSIDIAN_SHIELD,
            ItemId::BAND_OF_REGENERATION,
        ]) {
            *slot = Item::new(id, 1);
            slot.prefix = ItemPrefix::Warding.to_u8();
        }
        self.player.inventory.slots[1] = Item::new(ItemId::SPACE_GUN, 1);
        self.player.inventory.slots[9] = Item::new(ItemId(188), 5);

        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera.viewport_size * 0.5,
            ..Default::default()
        };
        self.tick(1, &PlayerInput::idle(), &mut input, camera);
        let boss = self
            .entities
            .npcs
            .iter()
            .find(|npc| npc.active && npc.npc_type == npc_type)
            .ok_or("Slime Crown input failed to summon King Slime")?;
        let boss_id = boss.id;
        let starting_hp = if expert { 2800 } else { 2000 };
        if boss.hp != starting_hp
            || boss.max_hp != starting_hp
            || self.player.inventory.count_item(crown) != 1
            || self.world_header.downed_slime_king
        {
            return Err(
                "King Slime trial did not begin at full health with one crown spent".into(),
            );
        }
        self.player.inventory.select_slot(1);
        let defeat_tick =
            self.fight_king_slime(camera, &mut input, boss_id, starting_hp, mid_fight)?;
        if mid_fight {
            return Ok(());
        }
        self.collect_king_slime_reward(camera, &mut input, defeat_tick, expert)
    }

    fn fight_king_slime(
        &mut self,
        camera: &mut Camera2D,
        input: &mut InputState,
        boss_id: EntityId,
        starting_hp: i32,
        mid_fight: bool,
    ) -> Result<u64, String> {
        let mut last_boss_hp = starting_hp;
        let ground_y = self.world_header.spawn_tile.y as f32 * TILE_SIZE;
        let right_turn = self.world.width_tiles as f32 * TILE_SIZE - 650.0;
        for tick in 2..=9_000 {
            let Some(boss) = self
                .entities
                .npcs
                .iter()
                .find(|npc| npc.id == boss_id && npc.active)
            else {
                if !self.world_header.downed_slime_king {
                    return Err(format!(
                        "King Slime disappeared on tick {tick} without a victory"
                    ));
                }
                return Ok(tick - 1);
            };
            last_boss_hp = boss.hp;
            if mid_fight && boss.hp <= starting_hp / 2 {
                return Ok(tick - 1);
            }
            let center = self.player.center();
            let to_boss = boss.body.center() - center;
            let distance = to_boss.x.abs();
            let direction = to_boss.x.signum();
            let travel_ticks = (to_boss.length() / 10.0).min(24.0);
            let aim = boss.body.center() + boss.body.velocity * (travel_ticks * 0.65);
            let turn_around =
                (center.x < 650.0 && direction > 0.0) || (center.x > right_turn && direction < 0.0);
            let move_axis = if distance < 195.0 && !turn_around {
                -direction
            } else if distance > 270.0 || turn_around {
                direction
            } else {
                0.0
            };
            let jump_distance = if turn_around { 140.0 } else { 90.0 };
            let jump = self.player.jump_hold_timer > 0
                || ((self.player.body.on_ground || self.player.body.velocity.y > 1.0)
                    && (distance < jump_distance
                        || self.entities.npcs.iter().any(|npc| {
                            npc.active
                                && !npc.friendly
                                && npc.id != boss_id
                                && (npc.body.center() - center).length_squared() < 68.0 * 68.0
                        })));
            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            input.cursor_screen_pos = camera.world_to_screen(WorldPos(aim));
            input.mouse_left = true;
            input.quick_heal_requested = self.player.hp <= 240;
            let previous_hp = self.player.hp;
            self.tick(
                tick,
                &PlayerInput {
                    move_axis,
                    jump,
                    down: false,
                },
                input,
                camera,
            );
            if self.player.hp <= 0 || self.player.hp > previous_hp + 120 {
                return Err(format!(
                    "Player died on tick {tick} with King Slime at {last_boss_hp}/{starting_hp} HP, player {center:?} ({previous_hp} -> {})",
                    self.player.hp,
                ));
            }
            if self.player.center().y > ground_y {
                return Err(format!("Player left the arena on tick {tick}"));
            }
        }
        Err(format!(
            "King Slime trial ran out of time at {last_boss_hp}/{starting_hp} HP (player {})",
            self.player.hp,
        ))
    }

    fn collect_king_slime_reward(
        &mut self,
        camera: &mut Camera2D,
        input: &mut InputState,
        defeat_tick: u64,
        expert: bool,
    ) -> Result<(), String> {
        let reward = if expert {
            ItemId::KING_SLIME_BAG
        } else {
            ItemId::SOLIDIFIER
        };
        let drops: Vec<_> = self
            .entities
            .items
            .iter()
            .filter(|d| d.active && d.item.id == reward)
            .collect();
        if drops.len() != 1 || drops[0].item.stack != 1 {
            return Err(format!(
                "Expected exactly one King Slime {reward:?} on defeat tick {defeat_tick}"
            ));
        }
        let potions = ItemId::LESSER_HEALING_POTION;
        let expected_potions =
            terraria_entities::king_slime::generate_king_slime_drops(u8::from(expert), defeat_tick)
                .into_iter()
                .filter(|item| item.id == potions)
                .map(|item| item.stack)
                .sum::<i32>();
        let actual_potions = self
            .entities
            .items
            .iter()
            .filter(|drop| drop.active && drop.item.id == potions)
            .map(|drop| drop.item.stack)
            .sum::<i32>();
        if actual_potions != expected_potions {
            return Err(format!("Defeat tick {defeat_tick} should drop {expected_potions} potions, got {actual_potions}"));
        }
        tracing::info!(defeat_tick, expert, player = ?self.player.center(), reward = ?drops[0].body.center(), "King Slime defeated");
        for tick in defeat_tick + 1..defeat_tick + 1_601 {
            let Some(drop) = self
                .entities
                .items
                .iter()
                .find(|d| d.active && d.item.id == reward)
            else {
                if self.player.inventory.count_item(reward) != 1 {
                    return Err(
                        "Unique King Slime reward disappeared without entering the inventory"
                            .into(),
                    );
                }
                if expert {
                    let slot = self.player.inventory.slots[..10]
                        .iter()
                        .position(|item| item.id == ItemId::KING_SLIME_BAG)
                        .ok_or("Picked-up King Slime bag was not in the trial player's hotbar")?;
                    self.player.inventory.select_slot(slot);
                    input.mouse_left = false;
                    input.mouse_right = true;
                    input.cursor_screen_pos = Vec2::new(camera.viewport_size.x * 0.80, 450.0);
                    self.tick(tick, &PlayerInput::idle(), input, camera);
                    if self.player.inventory.has_item(ItemId::KING_SLIME_BAG, 1)
                        || self.player.inventory.count_item(ItemId::ROYAL_GEL) != 1
                        || self.player.inventory.count_item(ItemId::SOLIDIFIER) != 1
                    {
                        return Err("Right-click did not open the acquired King Slime bag".into());
                    }
                }
                self.entities.status(if expert {
                    "King Slime defeated. Treasure Bag opened and Royal Gel collected."
                } else {
                    "King Slime defeated. Solidifier collected."
                });
                self.player.inventory_open = true;
                tracing::info!(
                    defeat_tick,
                    expert,
                    player_hp = self.player.hp,
                    "King Slime trial passed"
                );
                return Ok(());
            };
            let center = self.player.center();
            let dx = drop.body.center().x - center.x;
            let dy = drop.body.center().y - center.y;
            let move_axis = if dx.abs() > 7.0 { dx.signum() } else { 0.0 };
            let nearby_enemy = self
                .entities
                .npcs
                .iter()
                .filter(|npc| npc.active && !npc.friendly)
                .map(|npc| npc.body.center() - center)
                .filter(|delta| delta.length_squared() < 220.0 * 220.0)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            input.mouse_left = nearby_enemy.is_some();
            if let Some(enemy) = nearby_enemy {
                input.cursor_screen_pos = camera.world_to_screen(WorldPos(center + enemy));
            }
            input.quick_heal_requested = self.player.hp <= 240;
            let jump = self.player.jump_hold_timer > 0
                || (dx.abs() < 40.0 && (-90.0..-22.0).contains(&dy))
                || nearby_enemy.is_some_and(|enemy| enemy.length_squared() < 70.0 * 70.0);
            let previous_hp = self.player.hp;
            self.tick(
                tick,
                &PlayerInput {
                    move_axis,
                    jump,
                    ..PlayerInput::idle()
                },
                input,
                camera,
            );
            if self.player.hp <= 0 || self.player.hp > previous_hp + 120 {
                return Err("Player died while going to collect the King Slime drop".into());
            }
        }
        let drop = self
            .entities
            .items
            .iter()
            .find(|d| d.active && d.item.id == reward)
            .map(|d| (d.body.center(), d.body.velocity));
        Err(format!(
            "King Slime reward {reward:?} could not be picked up (defeat tick {defeat_tick}, player {:?}, drop {drop:?})",
            self.player.center(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn space_gun_animation_never_becomes_a_melee_hit() {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_m11_arena(0, &mut camera).unwrap();
        state.player.inventory.slots[0] = Item::new(ItemId::SPACE_GUN, 1);
        state.player.inventory.slots[1] = Item::new(ItemId::COPPER_SHORTSWORD, 1);
        let slime = state.entities.spawn_green_slime(WorldPos(
            state.player.body.position.0 + Vec2::new(26.0, 8.0),
        ));
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera
                .world_to_screen(WorldPos(state.player.center() + Vec2::new(8.0, -135.0))),
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert!(state.player.item_animation_ticks > 0);
        assert!(state
            .entities
            .projectiles
            .iter()
            .any(|proj| proj.owner_id == EntityId(0)));
        state.player.inventory.select_slot(1);
        input.mouse_left = false;
        state.tick(2, &PlayerInput::idle(), &mut input, &camera);
        let target = state
            .entities
            .npcs
            .iter()
            .find(|npc| npc.id == slime)
            .unwrap();
        assert_eq!(target.hp, target.max_hp);
    }

    fn king_slime_roundtrip(expert: bool) {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_king_slime_trial(&mut camera, expert, false)
            .unwrap();
        let scratch = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(scratch.path().to_path_buf());
        state.use_owned_destination([u8::from(expert) + 11; 16]);
        let world_path = state.save_progress().unwrap();
        state.save_player_profile().unwrap();
        let player_path = state.active_player_path.clone().unwrap();
        let world = WorldStorage::load_full_from_file(&world_path).unwrap();
        assert!(world.header.downed_slime_king);
        state.install_loaded_world(world, world_path);
        state.load_player_profile(&player_path).unwrap();
        assert!(state.world_header.downed_slime_king);
        assert_eq!(state.world_header.game_mode, i32::from(expert));
        assert_eq!(state.player.inventory.count_item(ItemId::SOLIDIFIER), 1);
        assert_eq!(
            state.player.inventory.count_item(ItemId::ROYAL_GEL),
            i32::from(expert)
        );
    }

    #[test]
    fn classic_king_slime_win_saves_the_solidifier() {
        king_slime_roundtrip(false);
    }

    #[test]
    fn expert_king_slime_win_saves_the_treasure_bag_rewards() {
        king_slime_roundtrip(true);
    }
}
