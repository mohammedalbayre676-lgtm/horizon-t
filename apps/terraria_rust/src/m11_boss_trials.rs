//! Full-health normal-input boss trials for Queen Bee and Deerclops, plus
//! Goblin Army full-cycle acceptance tests.
use super::*;
use terraria_items::reforge::ItemPrefix;

const ITEM_HEALING_POTION: ItemId = ItemId(188);
const ITEM_BEZOAR: ItemId = ItemId(887);

fn has_queen_bee_weapon(inventory: &Inventory) -> bool {
    inventory.has_item(ItemId::BEE_GUN, 1)
        || inventory.has_item(ItemId::BEE_KEEPER, 1)
        || inventory.has_item(ItemId::THE_BEES_KNEES, 1)
}

fn is_deerclops_weapon(id: ItemId) -> bool {
    matches!(
        id,
        ItemId::PEW_MATIC_HORN
            | ItemId::WEATHER_PAIN
            | ItemId::HOUNDIUS_SHOOTIUS
            | ItemId::LUCY_THE_AXE
    )
}

fn has_deerclops_weapon(inventory: &Inventory) -> bool {
    inventory.has_item(ItemId::PEW_MATIC_HORN, 1)
        || inventory.has_item(ItemId::WEATHER_PAIN, 1)
        || inventory.has_item(ItemId::HOUNDIUS_SHOOTIUS, 1)
        || inventory.has_item(ItemId::LUCY_THE_AXE, 1)
}

/// Projects the aim point onto a 160 px ring around the player so Space Gun
/// fires along the exact target vector without clicking the top-left HUD.
fn safe_aim_screen_pos(camera: &Camera2D, center: Vec2, target: Vec2) -> Vec2 {
    let dir = (target - center).try_normalize().unwrap_or(Vec2::X);
    camera.world_to_screen(WorldPos(center + dir * 160.0))
}

impl EngineState {
    fn add_trial_boundary_walls(&mut self) {
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for y in 52..120 {
            for x in [19, 20, 379, 380] {
                self.world.set_tile(TilePos::new(x, y), stone);
            }
        }
    }

    fn add_queen_bee_platform_row(&mut self) {
        let mut platform = Tile::EMPTY;
        platform.set_active(true);
        platform.tile_id = 19;
        platform.frame_x = 0;
        platform.frame_y = 0;
        for x in 25..375 {
            self.world.set_tile(TilePos::new(x, 113), platform);
        }
    }

    fn equip_queen_bee_loadout(&mut self, expert: bool) {
        self.player.hp = 400;
        self.player.max_hp = 400;
        self.player.mana = 200;
        self.player.max_mana = 200;
        self.player.inventory.armor =
            [ItemId(231), ItemId(232), ItemId(233)].map(|id| Item::new(id, 1));
        let second_accessory = if expert {
            ItemId::WORM_SCARF
        } else {
            ItemId::CLOUD_IN_A_BOTTLE
        };
        for (slot, id) in self.player.inventory.accessories.iter_mut().zip([
            ItemId::LIGHTNING_BOOTS,
            second_accessory,
            ItemId::OBSIDIAN_SHIELD,
            ITEM_BEZOAR,
            ItemId::BAND_OF_REGENERATION,
        ]) {
            *slot = Item::new(id, 1);
            slot.prefix = ItemPrefix::Warding.to_u8();
        }
        let mut missile = Item::new(ItemId(113), 1);
        missile.prefix = ItemPrefix::Mythical.to_u8();
        self.player.inventory.slots[1] = missile;
        self.player.inventory.slots[2] = Item::new(ItemId(220), 99);
        self.player.inventory.slots[8] = Item::new(ItemId::BURGER, 1);
        self.player.use_food(ItemId::BURGER);
        self.player.inventory.slots[9] = Item::new(ITEM_HEALING_POTION, 15);
    }

    fn equip_m11_trial_loadout(&mut self, poison_ward: bool) {
        self.player.hp = 400;
        self.player.max_hp = 400;
        self.player.inventory.armor = [
            ItemId::METEOR_HELMET,
            ItemId::METEOR_SUIT,
            ItemId::METEOR_LEGGINGS,
        ]
        .map(|id| Item::new(id, 1));
        let fourth_accessory = if poison_ward {
            ITEM_BEZOAR
        } else {
            ItemId::OBSIDIAN_SHIELD
        };
        for (slot, id) in self.player.inventory.accessories.iter_mut().zip([
            ItemId::LIGHTNING_BOOTS,
            ItemId::CLOUD_IN_A_BOTTLE,
            ItemId::ROCKET_BOOTS,
            fourth_accessory,
            ItemId::BAND_OF_REGENERATION,
        ]) {
            *slot = Item::new(id, 1);
            slot.prefix = ItemPrefix::Warding.to_u8();
        }
        let mut space_gun = Item::new(ItemId::SPACE_GUN, 1);
        space_gun.prefix = ItemPrefix::Mythical.to_u8();
        self.player.inventory.slots[1] = space_gun;
        self.player.inventory.slots[9] = Item::new(ITEM_HEALING_POTION, 10);
    }

    fn open_hotbar_treasure_bag(
        &mut self,
        camera: &Camera2D,
        input: &mut InputState,
        bag: ItemId,
        mut tick: u64,
    ) -> Result<(), String> {
        input.mouse_left = false;
        input.mouse_right = false;
        for _ in 0..60 {
            if self.player.can_use_items() {
                break;
            }
            self.tick(tick, &PlayerInput::idle(), input, camera);
            tick += 1;
        }
        let slot = self.player.inventory.slots[..10]
            .iter()
            .position(|item| item.id == bag)
            .ok_or_else(|| format!("Picked-up treasure bag {bag:?} was not in the trial hotbar"))?;
        self.player.inventory.select_slot(slot);
        input.mouse_left = false;
        input.mouse_right = true;
        input.cursor_screen_pos = Vec2::new(camera.viewport_size.x * 0.80, 450.0);
        self.tick(tick, &PlayerInput::idle(), input, camera);
        input.mouse_right = false;
        Ok(())
    }

    pub(crate) fn prepare_queen_bee_trial(
        &mut self,
        camera: &mut Camera2D,
        expert: bool,
        mid_fight: bool,
    ) -> Result<(), String> {
        let (summon, npc_type, _) = self.prepare_m11_arena(1, camera)?;
        self.add_trial_boundary_walls();
        self.add_queen_bee_platform_row();
        // Place the Jungle floor authentically in the Underground Jungle layer so
        // Queen Bee runs her full 3-phase cycle (dashes, stingers, bee spawns).
        self.world_header.surface_layer = 80.0;
        self.world_header.game_mode = i32::from(expert);
        self.equip_queen_bee_loadout(expert);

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
            .ok_or("Abeemination input failed to summon Queen Bee")?;
        let boss_id = boss.id;
        let starting_hp = if expert { 4760 } else { 3400 };
        if boss.hp != starting_hp
            || boss.max_hp != starting_hp
            || self.player.inventory.count_item(summon) != 1
            || self.world_header.downed_queen_bee
        {
            return Err(format!(
                "Queen Bee trial did not begin at full health ({}/{starting_hp}) with one Abeemination spent",
                boss.hp,
            ));
        }
        self.player.inventory.select_slot(1);
        let defeat_tick =
            self.fight_queen_bee(camera, &mut input, boss_id, starting_hp, mid_fight)?;
        if mid_fight {
            return Ok(());
        }
        self.collect_queen_bee_reward(camera, &mut input, defeat_tick, expert)
    }

    fn fight_queen_bee(
        &mut self,
        camera: &mut Camera2D,
        input: &mut InputState,
        boss_id: EntityId,
        starting_hp: i32,
        mid_fight: bool,
    ) -> Result<u64, String> {
        let mut last_boss_hp = starting_hp;
        let mut patrol_dir = -1.0_f32;
        let mut shots_fired = 0u32;
        let mut damage_events = 0u32;
        let ground_y = self.world_header.spawn_tile.y as f32 * TILE_SIZE;
        let left_bound = 2550.0_f32;
        let right_bound = 3850.0_f32;

        for tick in 2..=18_000 {
            let Some(boss) = self
                .entities
                .npcs
                .iter()
                .find(|npc| npc.id == boss_id && npc.active)
            else {
                if !self.world_header.downed_queen_bee {
                    return Err(format!(
                        "Queen Bee disappeared on tick {tick} without a victory"
                    ));
                }
                return Ok(tick - 1);
            };
            last_boss_hp = boss.hp;
            if mid_fight && boss.hp <= starting_hp / 2 {
                return Ok(tick - 1);
            }

            let center = self.player.center();
            if center.x < left_bound {
                patrol_dir = 1.0;
            } else if center.x > right_bound {
                patrol_dir = -1.0;
            }
            let boss_center = boss.body.center();
            let boss_vel = boss.body.velocity;
            let phase = boss.ai_state[0] as u32;
            let to_boss = boss_center - center;
            let height_above_ground = ground_y - center.y;

            let closest_minion = self
                .entities
                .npcs
                .iter()
                .filter(|npc| {
                    npc.active
                        && !npc.friendly
                        && npc.id != boss_id
                        && (npc.body.center() - center).length_squared() < 150.0 * 150.0
                })
                .min_by(|a, b| {
                    (a.body.center() - center)
                        .length_squared()
                        .total_cmp(&(b.body.center() - center).length_squared())
                });

            let dash_incoming = phase == 0
                && to_boss.x.abs() < 280.0
                && to_boss.y.abs() < 120.0
                && (to_boss.x * boss_vel.x <= 0.0 || to_boss.x.abs() < 140.0);
            let projectile_close = self.entities.projectiles.iter().any(|proj| {
                if !proj.active
                    || proj.damage <= 0
                    || !multiplayer_combat::is_hostile_projectile(proj)
                {
                    return false;
                }
                let delta = proj.body.center() - center;
                delta.length_squared() < 88.0 * 88.0 && delta.dot(proj.body.velocity) < 0.0
            });
            let minion_close = closest_minion
                .is_some_and(|npc| (npc.body.center() - center).length_squared() < 72.0 * 72.0);

            let move_axis = if dash_incoming && to_boss.y.abs() < 70.0 {
                if center.x < left_bound + 140.0 {
                    1.0
                } else if center.x > right_bound - 140.0 {
                    -1.0
                } else if boss_vel.x.abs() > 1.0 {
                    boss_vel.x.signum()
                } else {
                    patrol_dir
                }
            } else {
                patrol_dir
            };
            let (jump, down) = if dash_incoming {
                if boss_center.y < center.y - 28.0 && height_above_ground > 110.0 {
                    (false, true)
                } else {
                    (height_above_ground < 290.0, false)
                }
            } else if projectile_close || minion_close {
                (height_above_ground < 185.0, false)
            } else if phase == 0 && height_above_ground < 105.0 && to_boss.x.abs() > 260.0 {
                (true, false)
            } else {
                (false, false)
            };

            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            let mut aim_screen = camera.world_to_screen(WorldPos(boss_center));
            if aim_screen.y < 68.0 && aim_screen.x <= 490.0 {
                aim_screen.y = 68.0;
            }
            input.cursor_screen_pos = aim_screen;
            if self.player.mana < 14 && self.player.inventory.count_item(ItemId(220)) > 0 {
                self.player.inventory.select_slot(2);
                input.mouse_left = false;
                input.mouse_right = true;
            } else {
                self.player.inventory.select_slot(1);
                input.mouse_left = true;
                input.mouse_right = false;
            }
            input.quick_heal_requested = self.player.hp <= 290;

            let proj_before = self.entities.projectiles.len();
            let boss_hp_before = last_boss_hp;
            let previous_hp = self.player.hp;
            self.tick(
                tick,
                &PlayerInput {
                    move_axis,
                    jump,
                    down,
                },
                input,
                camera,
            );
            if self.entities.projectiles.len() > proj_before {
                shots_fired += 1;
            }
            if let Some(b) = self
                .entities
                .npcs
                .iter()
                .find(|n| n.id == boss_id && n.active)
            {
                if b.hp < boss_hp_before {
                    damage_events += 1;
                }
            }
            if self.player.hp <= 0 || self.player.hp > previous_hp + 125 {
                return Err(format!(
                    "Player died on tick {tick} with Queen Bee at {last_boss_hp}/{starting_hp} HP (shots={shots_fired}, hits={damage_events}, mana={}), player {center:?} ({previous_hp} -> {})",
                    self.player.mana,
                    self.player.hp,
                ));
            }
            if self.player.center().y > ground_y {
                return Err(format!("Player left the Jungle arena on tick {tick}"));
            }
        }
        Err(format!(
            "Queen Bee trial ran out of time at {last_boss_hp}/{starting_hp} HP (shots={shots_fired}, hits={damage_events}, mana={}, player {})",
            self.player.mana,
            self.player.hp,
        ))
    }

    fn collect_queen_bee_reward(
        &mut self,
        camera: &mut Camera2D,
        input: &mut InputState,
        defeat_tick: u64,
        expert: bool,
    ) -> Result<(), String> {
        let expected =
            terraria_entities::queen_bee::generate_queen_bee_drops(u8::from(expert), defeat_tick);
        let reward = if expert {
            ItemId::QUEEN_BEE_BAG
        } else {
            ItemId::BEE_WAX
        };
        let expected_reward_stack: i32 = expected
            .iter()
            .filter(|item| item.id == reward)
            .map(|item| item.stack)
            .sum();
        let actual_reward_stack: i32 = self
            .entities
            .items
            .iter()
            .filter(|drop| drop.active && drop.item.id == reward)
            .map(|drop| drop.item.stack)
            .sum();
        if expected_reward_stack <= 0 || actual_reward_stack != expected_reward_stack {
            return Err(format!(
                "Expected {expected_reward_stack}x Queen Bee {reward:?} on defeat tick {defeat_tick}, got {actual_reward_stack}"
            ));
        }
        let expected_honey: i32 = expected
            .iter()
            .filter(|item| item.id == ItemId::BOTTLED_HONEY)
            .map(|item| item.stack)
            .sum();
        let actual_honey: i32 = self
            .entities
            .items
            .iter()
            .filter(|drop| drop.active && drop.item.id == ItemId::BOTTLED_HONEY)
            .map(|drop| drop.item.stack)
            .sum();
        if actual_honey != expected_honey {
            return Err(format!(
                "Defeat tick {defeat_tick} should drop {expected_honey} Bottled Honey, got {actual_honey}"
            ));
        }
        let ground_y = self.world_header.spawn_tile.y as f32 * TILE_SIZE;

        for tick in defeat_tick + 1..defeat_tick + 1_801 {
            let Some(drop) = self
                .entities
                .items
                .iter()
                .find(|d| d.active && d.item.id == reward)
            else {
                if self.player.inventory.count_item(reward) != expected_reward_stack {
                    return Err(format!(
                        "Queen Bee reward {reward:?} disappeared without entering inventory"
                    ));
                }
                if expert {
                    self.open_hotbar_treasure_bag(camera, input, ItemId::QUEEN_BEE_BAG, tick)?;
                    if self.player.inventory.has_item(ItemId::QUEEN_BEE_BAG, 1)
                        || self.player.inventory.count_item(ItemId::HIVE_PACK) != 1
                        || self.player.inventory.count_item(ItemId::BEE_WAX) < 17
                        || !has_queen_bee_weapon(&self.player.inventory)
                    {
                        return Err(
                            "Right-click did not open the acquired Queen Bee Treasure Bag".into(),
                        );
                    }
                } else if !has_queen_bee_weapon(&self.player.inventory) {
                    return Err("Classic Queen Bee weapon drop was not collected".into());
                }
                self.entities.status(if expert {
                    "Queen Bee defeated. Treasure Bag opened and Hive Pack collected."
                } else {
                    "Queen Bee defeated. Bee Wax collected."
                });
                self.player.inventory_open = true;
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
                .filter(|delta| delta.length_squared() < 240.0 * 240.0)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            input.mouse_left = nearby_enemy.is_some();
            input.mouse_right = false;
            if let Some(enemy) = nearby_enemy {
                input.cursor_screen_pos = safe_aim_screen_pos(camera, center, center + enemy);
            }
            input.quick_heal_requested = self.player.hp <= 290;
            let height_above_ground = ground_y - center.y;
            let jump = height_above_ground < 130.0
                && (self.player.jump_hold_timer > 0
                    || (dx.abs() < 40.0 && (-90.0..-22.0).contains(&dy))
                    || nearby_enemy.is_some_and(|enemy| enemy.length_squared() < 68.0 * 68.0));
            let previous_hp = self.player.hp;
            self.tick(
                tick,
                &PlayerInput {
                    move_axis,
                    jump,
                    down: dy > 24.0,
                },
                input,
                camera,
            );
            if self.player.hp <= 0 || self.player.hp > previous_hp + 125 {
                return Err("Player died while collecting the Queen Bee drop".into());
            }
        }
        Err(format!(
            "Queen Bee reward {reward:?} could not be picked up after defeat tick {defeat_tick}"
        ))
    }

    pub(crate) fn prepare_deerclops_trial(
        &mut self,
        camera: &mut Camera2D,
        expert: bool,
        mid_fight: bool,
    ) -> Result<(), String> {
        let (summon, npc_type, _) = self.prepare_m11_arena(2, camera)?;
        self.add_trial_boundary_walls();
        self.world_header.game_mode = i32::from(expert);
        self.equip_m11_trial_loadout(false);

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
            .ok_or("Deer Thing input failed to summon Deerclops")?;
        let boss_id = boss.id;
        let starting_hp = if expert { 11_900 } else { 7_000 };
        if boss.hp != starting_hp
            || boss.max_hp != starting_hp
            || self.player.inventory.count_item(summon) != 1
            || self.world_header.downed_deerclops
        {
            return Err(format!(
                "Deerclops trial did not begin at full health ({}/{starting_hp}) with one Deer Thing spent",
                boss.hp,
            ));
        }
        self.player.inventory.select_slot(1);
        let defeat_tick =
            self.fight_deerclops(camera, &mut input, boss_id, starting_hp, mid_fight)?;
        if mid_fight {
            return Ok(());
        }
        self.collect_deerclops_reward(camera, &mut input, defeat_tick, expert)
    }

    fn fight_deerclops(
        &mut self,
        camera: &mut Camera2D,
        input: &mut InputState,
        boss_id: EntityId,
        starting_hp: i32,
        mid_fight: bool,
    ) -> Result<u64, String> {
        let mut last_boss_hp = starting_hp;
        let mut desired_side = -1.0_f32;
        let ground_y = self.world_header.spawn_tile.y as f32 * TILE_SIZE;
        let left_turn = 1200.0_f32;
        let right_turn = 5200.0_f32;

        for tick in 2..=24_000 {
            let Some(boss) = self
                .entities
                .npcs
                .iter()
                .find(|npc| npc.id == boss_id && npc.active)
            else {
                if !self.world_header.downed_deerclops {
                    return Err(format!(
                        "Deerclops disappeared on tick {tick} without a victory"
                    ));
                }
                return Ok(tick - 1);
            };
            last_boss_hp = boss.hp;
            if mid_fight && boss.hp <= starting_hp / 2 {
                return Ok(tick - 1);
            }

            let center = self.player.center();
            if desired_side < 0.0 && center.x < left_turn {
                desired_side = 1.0;
            } else if desired_side > 0.0 && center.x > right_turn {
                desired_side = -1.0;
            }

            let boss_center = boss.body.center();
            let boss_vel = boss.body.velocity;
            let to_boss = boss_center - center;
            let distance = to_boss.x.abs();
            let height_above_ground = ground_y - center.y;

            let on_desired_side = (center.x - boss_center.x) * desired_side > 110.0;
            let crossing = !on_desired_side;

            let near_spike = self.entities.projectiles.iter().any(|proj| {
                proj.active
                    && proj.proj_type.0 == 961
                    && (proj.body.center().x - center.x).abs() < 56.0
            });
            let falling_debris_dx = self.entities.projectiles.iter().find_map(|proj| {
                (proj.active
                    && proj.proj_type.0 == 962
                    && proj.body.velocity.y > 0.0
                    && (proj.body.center().y - center.y).abs() < 120.0
                    && (proj.body.center().x - center.x).abs() < 46.0)
                    .then(|| proj.body.center().x - center.x)
            });
            let near_add = self.entities.npcs.iter().any(|npc| {
                npc.active
                    && !npc.friendly
                    && npc.id != boss_id
                    && (npc.body.center() - center).length_squared() < 64.0 * 64.0
            });

            // Keep distance inside 285..345 px on the kiting side: beyond the 220 px
            // Ice Spike wave reach, yet safely inside Deerclops's 480 px vulnerability aura.
            let move_axis = if crossing || near_spike {
                desired_side
            } else if let Some(debris_dx) = falling_debris_dx {
                if distance > 390.0 {
                    -desired_side
                } else if debris_dx >= 0.0 {
                    -1.0
                } else {
                    1.0
                }
            } else if distance < 285.0 {
                desired_side
            } else if distance > 345.0 {
                -desired_side
            } else {
                0.0
            };

            let jump = if crossing && distance < 260.0 {
                height_above_ground < 165.0
            } else if near_spike || near_add {
                height_above_ground < 145.0
            } else {
                false
            };

            let travel_ticks = (to_boss.length() / 10.0).min(18.0);
            let aim = boss_center + boss_vel * (travel_ticks * 0.5);

            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            input.cursor_screen_pos = safe_aim_screen_pos(camera, center, aim);
            input.mouse_left = true;
            input.mouse_right = false;
            input.quick_heal_requested = self.player.hp <= 260;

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
            if self.player.hp <= 0 || self.player.hp > previous_hp + 125 {
                return Err(format!(
                    "Player died on tick {tick} with Deerclops at {last_boss_hp}/{starting_hp} HP, player {center:?} ({previous_hp} -> {})",
                    self.player.hp,
                ));
            }
            if self.player.center().y > ground_y {
                return Err(format!("Player left the Snow arena on tick {tick}"));
            }
        }
        Err(format!(
            "Deerclops trial ran out of time at {last_boss_hp}/{starting_hp} HP (player {})",
            self.player.hp,
        ))
    }

    fn collect_deerclops_reward(
        &mut self,
        camera: &mut Camera2D,
        input: &mut InputState,
        defeat_tick: u64,
        expert: bool,
    ) -> Result<(), String> {
        let expected =
            terraria_entities::deerclops::generate_deerclops_drops(u8::from(expert), defeat_tick);
        let reward = if expert {
            ItemId::DEERCLOPS_BAG
        } else {
            expected
                .iter()
                .find_map(|item| is_deerclops_weapon(item.id).then_some(item.id))
                .ok_or("Deerclops Classic loot table did not produce a weapon")?
        };
        let drops: Vec<_> = self
            .entities
            .items
            .iter()
            .filter(|d| d.active && d.item.id == reward)
            .collect();
        if drops.len() != 1 || drops[0].item.stack != 1 {
            return Err(format!(
                "Expected exactly one Deerclops {reward:?} on defeat tick {defeat_tick}"
            ));
        }
        let expected_potions: i32 = expected
            .iter()
            .filter(|item| item.id == ITEM_HEALING_POTION)
            .map(|item| item.stack)
            .sum();
        let actual_potions: i32 = self
            .entities
            .items
            .iter()
            .filter(|drop| drop.active && drop.item.id == ITEM_HEALING_POTION)
            .map(|drop| drop.item.stack)
            .sum();
        if actual_potions != expected_potions {
            return Err(format!(
                "Defeat tick {defeat_tick} should drop {expected_potions} Healing Potions, got {actual_potions}"
            ));
        }
        let ground_y = self.world_header.spawn_tile.y as f32 * TILE_SIZE;

        for tick in defeat_tick + 1..defeat_tick + 1_801 {
            let Some(drop) = self
                .entities
                .items
                .iter()
                .find(|d| d.active && d.item.id == reward)
            else {
                if self.player.inventory.count_item(reward) != 1 {
                    return Err(format!(
                        "Unique Deerclops reward {reward:?} disappeared without entering inventory"
                    ));
                }
                if expert {
                    self.open_hotbar_treasure_bag(camera, input, ItemId::DEERCLOPS_BAG, tick)?;
                    if self.player.inventory.has_item(ItemId::DEERCLOPS_BAG, 1)
                        || self.player.inventory.count_item(ItemId::BONE_HELM) != 1
                        || !has_deerclops_weapon(&self.player.inventory)
                    {
                        return Err(
                            "Right-click did not open the acquired Deerclops Treasure Bag".into(),
                        );
                    }
                }
                self.entities.status(if expert {
                    "Deerclops defeated. Treasure Bag opened and Bone Helm collected."
                } else {
                    "Deerclops defeated. Weapon drop collected."
                });
                self.player.inventory_open = true;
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
                .filter(|delta| delta.length_squared() < 240.0 * 240.0)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            let near_hazard = self.entities.projectiles.iter().any(|proj| {
                proj.active
                    && proj.damage > 0
                    && multiplayer_combat::is_hostile_projectile(proj)
                    && (proj.body.center() - center).length_squared() < 64.0 * 64.0
            });
            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            input.mouse_left = nearby_enemy.is_some();
            input.mouse_right = false;
            if let Some(enemy) = nearby_enemy {
                input.cursor_screen_pos = safe_aim_screen_pos(camera, center, center + enemy);
            }
            input.quick_heal_requested = self.player.hp <= 260;
            let height_above_ground = ground_y - center.y;
            let jump = height_above_ground < 135.0
                && (self.player.jump_hold_timer > 0
                    || near_hazard
                    || (dx.abs() < 40.0 && (-90.0..-22.0).contains(&dy))
                    || nearby_enemy.is_some_and(|enemy| enemy.length_squared() < 68.0 * 68.0));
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
            if self.player.hp <= 0 || self.player.hp > previous_hp + 125 {
                return Err("Player died while collecting the Deerclops drop".into());
            }
        }
        Err(format!(
            "Deerclops reward {reward:?} could not be picked up after defeat tick {defeat_tick}"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use terraria_world::events::GOBLIN_DEFEATED_MSG;

    fn queen_bee_roundtrip(expert: bool) {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_queen_bee_trial(&mut camera, expert, false)
            .unwrap();
        let expected_wax = state.player.inventory.count_item(ItemId::BEE_WAX);
        assert!(expected_wax >= 16);
        assert!(has_queen_bee_weapon(&state.player.inventory));
        assert_eq!(
            state.player.inventory.count_item(ItemId::HIVE_PACK),
            i32::from(expert)
        );
        assert!(state.world_header.downed_queen_bee);

        let scratch = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(scratch.path().to_path_buf());
        state.use_owned_destination([u8::from(expert) + 21; 16]);
        let world_path = state.save_progress().unwrap();
        state.save_player_profile().unwrap();
        let player_path = state.active_player_path.clone().unwrap();

        let world = WorldStorage::load_full_from_file(&world_path).unwrap();
        assert!(world.header.downed_queen_bee);
        state.install_loaded_world(world, world_path);
        state.load_player_profile(&player_path).unwrap();

        assert!(state.world_header.downed_queen_bee);
        assert_eq!(state.world_header.game_mode, i32::from(expert));
        assert_eq!(
            state.player.inventory.count_item(ItemId::BEE_WAX),
            expected_wax
        );
        assert_eq!(
            state.player.inventory.count_item(ItemId::HIVE_PACK),
            i32::from(expert)
        );
        assert!(has_queen_bee_weapon(&state.player.inventory));
    }

    fn deerclops_roundtrip(expert: bool) {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state
            .prepare_deerclops_trial(&mut camera, expert, false)
            .unwrap();
        assert!(has_deerclops_weapon(&state.player.inventory));
        assert_eq!(
            state.player.inventory.count_item(ItemId::BONE_HELM),
            i32::from(expert)
        );
        assert!(state.world_header.downed_deerclops);

        let scratch = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(scratch.path().to_path_buf());
        state.use_owned_destination([u8::from(expert) + 25; 16]);
        let world_path = state.save_progress().unwrap();
        state.save_player_profile().unwrap();
        let player_path = state.active_player_path.clone().unwrap();

        let world = WorldStorage::load_full_from_file(&world_path).unwrap();
        assert!(world.header.downed_deerclops);
        state.install_loaded_world(world, world_path);
        state.load_player_profile(&player_path).unwrap();

        assert!(state.world_header.downed_deerclops);
        assert_eq!(state.world_header.game_mode, i32::from(expert));
        assert_eq!(
            state.player.inventory.count_item(ItemId::BONE_HELM),
            i32::from(expert)
        );
        assert!(has_deerclops_weapon(&state.player.inventory));
    }

    #[test]
    fn queen_bee_classic_and_expert_defeat_collect_and_persist() {
        queen_bee_roundtrip(false);
        queen_bee_roundtrip(true);
    }

    #[test]
    fn deerclops_classic_and_expert_defeat_collect_and_persist() {
        deerclops_roundtrip(false);
        deerclops_roundtrip(true);
    }

    #[test]
    fn goblin_army_invasion_counts_kills_once_completes_once_and_persists() {
        let mut state = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.world_header.max_tiles_x = 400;
        state.world_header.max_tiles_y = 180;
        state.world_header.world_name = "Goblin Trial".into();
        state.world_header.spawn_tile = TilePos::new(200, 120);
        state.world_header.surface_layer = 140.0;
        state.world_header.rock_layer = 160.0;
        state.player.body.position = WorldPos::new(200.0 * 16.0, 120.0 * 16.0 - 42.0);
        state.player.body.on_ground = true;
        state.player.body.velocity = Vec2::ZERO;
        state.player.inventory = Inventory::new();
        for x in 0..400 {
            for y in 120..125 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                state.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        state.add_trial_boundary_walls();
        state.equip_m11_trial_loadout(false);
        state.player.inventory.slots[0] = Item::new(ItemId::GOBLIN_BATTLE_STANDARD, 2);
        camera.position = WorldPos(state.player.center() + Vec2::new(80.0, -50.0));
        camera.set_zoom(1.5);

        // Summon Goblin Army via normal left-click on Goblin Battle Standard (361).
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera.viewport_size * 0.5,
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(
            state
                .player
                .inventory
                .count_item(ItemId::GOBLIN_BATTLE_STANDARD),
            1
        );
        assert_eq!(state.world_header.invasion_type, 1);
        assert_eq!(state.world_header.invasion_size, 120);
        assert_eq!(state.world_header.invasion_size_start, 120);
        assert!(!state.world_header.downed_goblins);

        state.player.inventory.select_slot(1);
        let ground_y = state.world_header.spawn_tile.y as f32 * TILE_SIZE;
        let mut previous_size = state.world_header.invasion_size;
        let mut total_size_drops = 0_i32;
        let mut seen_invaders = HashSet::new();
        let mut defeated_transitions = 0_u32;
        let mut prev_downed = false;
        let mut completion_tick = None;

        for tick in 2..=25_000 {
            let center = state.player.center();
            let mut active_invaders = 0_i32;
            for npc in &state.entities.npcs {
                if npc.active && npc.hp > 0 && matches!(npc.npc_type.0, 26..=29 | 111) {
                    seen_invaders.insert(npc.id);
                    active_invaders += 1;
                }
            }

            let chaos_target = state
                .entities
                .npcs
                .iter()
                .filter(|npc| {
                    npc.active
                        && npc.npc_type.0 == 30
                        && (npc.body.center() - center).length_squared() < 240.0 * 240.0
                })
                .min_by(|a, b| {
                    (a.body.center() - center)
                        .length_squared()
                        .total_cmp(&(b.body.center() - center).length_squared())
                });
            let goblin_target = state
                .entities
                .npcs
                .iter()
                .filter(|npc| npc.active && matches!(npc.npc_type.0, 26..=29 | 111))
                .min_by(|a, b| {
                    (a.body.center() - center)
                        .length_squared()
                        .total_cmp(&(b.body.center() - center).length_squared())
                });
            let fallback_target = state
                .entities
                .npcs
                .iter()
                .filter(|npc| npc.active && !npc.friendly)
                .min_by(|a, b| {
                    (a.body.center() - center)
                        .length_squared()
                        .total_cmp(&(b.body.center() - center).length_squared())
                });
            let target = chaos_target.or(goblin_target).or(fallback_target);

            let (move_axis, jump, aim_pos) = if let Some(enemy) = target {
                let delta = enemy.body.center() - center;
                let travel_ticks = (delta.length() / 10.0).min(20.0);
                let aim = enemy.body.center() + enemy.body.velocity * (travel_ticks * 0.4);
                let near_proj = state.entities.projectiles.iter().any(|proj| {
                    proj.active
                        && proj.damage > 0
                        && multiplayer_combat::is_hostile_projectile(proj)
                        && (proj.body.center() - center).length_squared() < 54.0 * 54.0
                });
                let move_axis = if delta.x.abs() < 110.0 {
                    if center.x < 2700.0 {
                        1.0
                    } else if center.x > 3700.0 {
                        -1.0
                    } else {
                        -delta.x.signum()
                    }
                } else if delta.x.abs() > 300.0 && (2750.0..=3650.0).contains(&center.x) {
                    delta.x.signum()
                } else if center.x < 2800.0 {
                    1.0
                } else if center.x > 3600.0 {
                    -1.0
                } else {
                    0.0
                };
                let height_above_ground = ground_y - center.y;
                let jump = height_above_ground < 115.0 && (delta.x.abs() < 72.0 || near_proj);
                (move_axis, jump, Some(aim))
            } else {
                let recenter = if center.x < 3180.0 {
                    1.0
                } else if center.x > 3220.0 {
                    -1.0
                } else {
                    0.0
                };
                (recenter, false, None)
            };

            camera.position = WorldPos(center - Vec2::new(0.0, 55.0));
            input.mouse_left = aim_pos.is_some();
            input.mouse_right = false;
            if let Some(aim) = aim_pos {
                input.cursor_screen_pos = safe_aim_screen_pos(&camera, center, aim);
            }
            input.quick_heal_requested = state.player.hp <= 260;

            let previous_hp = state.player.hp;
            state.tick(
                tick,
                &PlayerInput {
                    move_axis,
                    jump,
                    down: false,
                },
                &mut input,
                &camera,
            );
            assert!(
                state.player.hp > 0 && state.player.hp <= previous_hp + 125,
                "Player died during Goblin Army on tick {tick} with {} remaining",
                state.world_header.invasion_size
            );

            let current_size = state.world_header.invasion_size;
            assert!(
                current_size <= previous_size,
                "Invasion size increased from {previous_size} to {current_size}"
            );
            let tick_kills = previous_size - current_size;
            assert!(
                tick_kills <= active_invaders,
                "Tick {tick} decremented invasion by {tick_kills} with only {active_invaders} active invaders"
            );
            total_size_drops += tick_kills;
            previous_size = current_size;

            if current_size > 0 {
                assert!(!state.world_header.downed_goblins);
                assert_eq!(state.world_header.invasion_type, 1);
            }
            if state.world_header.downed_goblins && !prev_downed {
                defeated_transitions += 1;
            }
            prev_downed = state.world_header.downed_goblins;

            if current_size == 0 {
                completion_tick = Some(tick);
                break;
            }
        }

        let completed_at =
            completion_tick.expect("Goblin Army did not complete within 25000 ticks");
        assert_eq!(total_size_drops, 120);
        assert!(seen_invaders.len() >= 120);
        assert!(state.world_header.downed_goblins);
        assert_eq!(defeated_transitions, 1);
        assert_eq!(state.world_header.invasion_type, 0);
        assert_eq!(state.world_header.invasion_size, 0);
        assert_eq!(
            state
                .entities
                .status_messages
                .iter()
                .filter(|(msg, _)| msg == GOBLIN_DEFEATED_MSG)
                .count(),
            1
        );

        // Additional post-completion ticks must not double-count or re-announce victory.
        input.mouse_left = false;
        for tick in completed_at + 1..=completed_at + 10 {
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        }
        assert!(state.world_header.downed_goblins);
        assert_eq!(state.world_header.invasion_type, 0);
        assert_eq!(state.world_header.invasion_size, 0);
        assert_eq!(
            state
                .entities
                .status_messages
                .iter()
                .filter(|(msg, _)| msg == GOBLIN_DEFEATED_MSG)
                .count(),
            1
        );

        let scratch = tempfile::tempdir().unwrap();
        state.profiles = frontend::ProfileStore::new(scratch.path().to_path_buf());
        state.use_owned_destination([31; 16]);
        let world_path = state.save_progress().unwrap();

        let loaded = WorldStorage::load_full_from_file(&world_path).unwrap();
        assert!(loaded.header.downed_goblins);
        assert_eq!(loaded.header.invasion_type, 0);
        assert_eq!(loaded.header.invasion_size, 0);

        state.install_loaded_world(loaded, world_path);
        assert!(state.world_header.downed_goblins);
        assert_eq!(state.world_header.invasion_type, 0);
        assert_eq!(state.world_header.invasion_size, 0);
    }
}
