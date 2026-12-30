//! Bounded verification actors use ordinary movement and weapon input against
//! full-health encounters. They never edit NPC health or grant combat immunity.

use super::*;

pub struct EvilTrialReport {
    pub ticks: u64,
    pub remaining_hp: i32,
    pub minimum_hp: i32,
}

fn visible(world: &WorldMap, start: Vec2, end: Vec2) -> bool {
    let steps = ((end - start).length() / 8.0).ceil().max(1.0) as usize;
    (0..=steps).all(|i| {
        world
            .get_tile(WorldPos(start.lerp(end, i as f32 / steps as f32)).to_tile_pos())
            .is_some_and(|tile| !tile.is_solid())
    })
}

impl EngineState {
    pub fn run_evil_combat_trial(
        &mut self,
        camera: &mut Camera2D,
        potion: ItemId,
        max_ticks: u64,
    ) -> Result<EvilTrialReport, String> {
        let center_x = self.player.body.position.x();
        let mut direction = -1.0;
        let mut input = InputState {
            mouse_left: true,
            ..Default::default()
        };
        let mut minimum_hp = self.player.hp;
        let initial_respawns = self.respawn_count;
        let heal_restore = match potion.0 {
            28 => 50,
            _ => 100,
        };
        // Supplied before combat; every heal must consume one through the H-key path.
        self.player.inventory.add_item(Item::new(potion, 10), 9999);
        self.world_header.downed_boss_2 = false;
        for tick in 1..=max_ticks {
            let rapid_fire = self.player.inventory.active_item().id.0 == 98;
            let run_radius = if rapid_fire { 700.0 } else { 400.0 };
            if self.player.body.position.x() < center_x - run_radius {
                direction = 1.0;
            }
            if self.player.body.position.x() > center_x + run_radius {
                direction = -1.0;
            }
            let origin = self.player.center();
            let target = self
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.hp > 0 && !n.friendly && !n.dont_take_damage)
                .filter(|n| visible(&self.world, origin, n.body.center()))
                .min_by(|a, b| {
                    a.body
                        .center()
                        .distance_squared(origin)
                        .total_cmp(&b.body.center().distance_squared(origin))
                })
                .map(|n| {
                    n.body.center() + n.body.velocity * (n.body.center().distance(origin) / 12.0)
                })
                .unwrap_or(origin + Vec2::new(direction * 200.0, -80.0));
            camera.position = WorldPos(origin);
            input.cursor_screen_pos = camera.world_to_screen(WorldPos(target));
            input.quick_heal_requested = self.player.hp <= self.player.max_hp - heal_restore;
            let potions_before = self.player.inventory.count_item(potion);
            let must_consume = input.quick_heal_requested
                && potions_before > 0
                && !self
                    .player
                    .has_debuff(terraria_player::buffs::Debuff::PotionSickness)
                && !self
                    .player
                    .has_debuff(terraria_player::buffs::Debuff::Cursed);
            let jump = if rapid_fire {
                // Keep room for sustained running; jump only for a real obstacle.
                self.player.body.against_wall_left || self.player.body.against_wall_right
            } else {
                tick % 90 < 16
            };
            let movement = PlayerInput::new(direction, jump, false);
            self.tick(tick, &movement, &mut input, camera);
            if must_consume && self.player.inventory.count_item(potion) != potions_before - 1 {
                return Err("Combat healing did not consume its potion".into());
            }
            if self.player.hp <= 0 || self.respawn_count != initial_respawns {
                return Err(format!(
                    "Player died during combat at tick {tick}; HP {}, boss {:?}, bullets {}, potions {}",
                    self.player.hp,
                    self.entities.boss_hud_snapshot().map(|b| (b.hp, b.max_hp)),
                    self.player.inventory.count_item(ItemId::MUSKET_BALL),
                    self.player.inventory.count_item(potion)
                ));
            }
            if self.player.immune_time_ticks > 40 {
                return Err("Unexpected extended combat immunity".into());
            }
            minimum_hp = minimum_hp.min(self.player.hp);
            if self.world_header.downed_boss_2 {
                return Ok(EvilTrialReport {
                    ticks: tick,
                    remaining_hp: self.player.hp,
                    minimum_hp,
                });
            }
            if !self.entities.npcs.iter().any(|n| n.active && n.boss) {
                return Err(format!(
                    "Encounter ended without victory at tick {tick}; player HP {}",
                    self.player.hp
                ));
            }
        }
        Err(format!(
            "Full-health encounter exceeded {max_ticks} ticks; HP {}, boss {:?}",
            self.player.hp,
            self.entities.boss_hud_snapshot().map(|n| (n.hp, n.max_hp))
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fatal_damage_is_counted_before_automatic_respawn() {
        for (mode, with_boss, duration) in [
            (0_u8, false, 600_u64),
            (0, true, 900),
            (1, false, 900),
            (2, true, 1800),
        ] {
            let mut state = EngineState::with_world(30, 30, Arc::new(WorldMap::new(128, 128)));
            state.world_header.game_mode = i32::from(mode);
            if with_boss {
                state.is_daytime = false;
                state.entities.spawn_eye_of_cthulhu(WorldPos(
                    state.player.body.position.0 + Vec2::new(200.0, 0.0),
                ));
            }
            let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state.player.hp = 0;
            state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
            assert_eq!(state.respawn_count, 1);
            assert_eq!(state.player.hp, 0);
            for tick in 2..duration {
                state.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    &camera,
                );
                assert_eq!(state.player.hp, 0);
                assert_eq!(state.respawn_count, 1);
            }
            for tick in duration..=duration + 1 {
                if state.player.hp == 0 {
                    state.tick(
                        tick,
                        &PlayerInput::idle(),
                        &mut InputState::default(),
                        &camera,
                    );
                }
            }
            assert_eq!(state.player.hp, state.player.max_hp);
            assert_eq!(state.respawn_count, 1);
        }
    }

    #[test]
    fn full_health_first_fights_use_only_pre_evil_boss_equipment_and_consumable_healing() {
        for seed in [1_u64, 17, 42, 99, 777] {
            for crimson in [false, true] {
                let mut state = EngineState::with_world(160, 80, Arc::new(WorldMap::new(320, 180)));
                state.world_header.max_tiles_x = 320;
                state.world_header.max_tiles_y = 180;
                state.world_header.surface_layer = 90.0;
                state.world_header.rock_layer = 130.0;
                state.world_header.game_mode = 0;
                let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
                state
                    .prepare_evil_trial_arena(crimson, true, seed, &mut camera)
                    .unwrap();
                let expected = if crimson { 1250 } else { 10050 };
                let boss = state.entities.boss_hud_snapshot().unwrap();
                assert_eq!((boss.hp, boss.max_hp), (expected, expected));
                assert_eq!(state.player.hp, 400);
                assert_eq!(state.player.immune_time_ticks, 0);
                if crimson {
                    assert_eq!(state.player.inventory.count_item(ItemId::MUSKET_BALL), 999);
                } else {
                    assert_eq!(state.player.inventory.count_item(ItemId::MUSKET_BALL), 0);
                }
                let report = state
                    .run_evil_combat_trial(&mut camera, ItemId::LESSER_HEALING_POTION, 24000)
                    .unwrap();
                assert!(report.minimum_hp > 0);
                assert!(report.remaining_hp > 0 && report.remaining_hp <= 400);
                assert!(state.world_header.downed_boss_2);
                assert_eq!(state.respawn_count, 0);
                assert!(state.player.hp > 0);
                assert!(state.player.immune_time_ticks <= 40);
                assert_eq!(
                    state.player.inventory.armor.map(|i| i.id),
                    [
                        ItemId::GOLD_HELMET,
                        ItemId::GOLD_CHAINMAIL,
                        ItemId::GOLD_GREAVES
                    ]
                );
                assert_eq!(state.player.inventory.total_defense(), 16);
                assert!(
                    state
                        .player
                        .inventory
                        .count_item(ItemId::LESSER_HEALING_POTION)
                        <= 10
                );
                assert_eq!(state.player.inventory.count_item(ItemId(188)), 0);
                assert_eq!(state.player.inventory.count_item(ItemId::SPACE_GUN), 0);
                if crimson {
                    assert!(state.player.inventory.count_item(ItemId::MUSKET_BALL) < 999);
                } else {
                    assert_eq!(state.player.inventory.count_item(ItemId::MUSKET_BALL), 0);
                }
            }
        }
    }

    #[test]
    fn full_health_evil_bosses_can_be_defeated_through_movement_and_weapon_input() {
        for crimson in [false, true] {
            let mut state = EngineState::with_world(160, 80, Arc::new(WorldMap::new(320, 180)));
            state.world_header.max_tiles_x = 320;
            state.world_header.max_tiles_y = 180;
            state.world_header.surface_layer = 90.0;
            state.world_header.rock_layer = 130.0;
            state.world_header.game_mode = 0;
            let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state
                .prepare_evil_trial_arena(crimson, false, 0, &mut camera)
                .unwrap();
            let expected = if crimson { 1250 } else { 10050 };
            let boss = state.entities.boss_hud_snapshot().unwrap();
            assert_eq!((boss.hp, boss.max_hp), (expected, expected));
            assert!(
                state.player.immune_time_ticks <= 40,
                "Only normal contact-hit immunity is allowed"
            );
            let report = state
                .run_evil_combat_trial(&mut camera, ItemId(188), 12000)
                .unwrap();
            assert!(report.minimum_hp > 0);
            assert!(report.remaining_hp > 0 && report.remaining_hp <= 400);
            assert!(report.ticks > 120);
            assert!(state.world_header.downed_boss_2);
            eprintln!(
                "{} victory: {} ticks, {} HP, minimum {} HP",
                if crimson { "Brain" } else { "Eater" },
                report.ticks,
                report.remaining_hp,
                report.minimum_hp
            );
        }
    }

    #[test]
    fn unarmored_afk_player_dies_to_evil_bosses_and_triggers_timed_respawn() {
        for (crimson, mode, expected_respawn) in [
            (false, 0_u8, 900_u64),
            (true, 0, 900),
            (false, 1, 1800),
            (true, 1, 1800),
        ] {
            let mut state = EngineState::with_world(160, 80, Arc::new(WorldMap::new(320, 180)));
            state.world_header.max_tiles_x = 320;
            state.world_header.max_tiles_y = 180;
            state.world_header.surface_layer = 90.0;
            state.world_header.rock_layer = 130.0;
            state.world_header.game_mode = i32::from(mode);
            let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state
                .prepare_evil_trial_arena(crimson, true, 1, &mut camera)
                .unwrap();
            state.player.inventory = Inventory::new();
            state.player.max_hp = 100;
            state.player.hp = 100;
            state.player.immune_time_ticks = 0;

            let mut death_tick = None;
            for tick in 1..=3600 {
                state.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    &camera,
                );
                if state.player.hp <= 0 || state.respawn_count > 0 {
                    death_tick = Some(tick);
                    break;
                }
            }
            let death_tick = death_tick.expect("Naked AFK player must die to evil boss");
            assert_eq!(state.respawn_count, 1);
            assert_eq!(state.player.hp, 0);
            assert!(!state.world_header.downed_boss_2);

            for offset in 1..expected_respawn {
                state.tick(
                    death_tick + offset,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    &camera,
                );
                assert_eq!(state.player.hp, 0);
                assert_eq!(state.respawn_count, 1);
                assert!(!state.world_header.downed_boss_2);
            }
            assert!(!state.entities.npcs.iter().any(|n| n.active && n.boss));

            for offset in expected_respawn..=expected_respawn + 1 {
                if state.player.hp == 0 {
                    state.tick(
                        death_tick + offset,
                        &PlayerInput::idle(),
                        &mut InputState::default(),
                        &camera,
                    );
                }
            }
            assert_eq!(state.player.hp, 100);
            assert_eq!(state.respawn_count, 1);
            assert!(!state.world_header.downed_boss_2);
        }
    }
}
