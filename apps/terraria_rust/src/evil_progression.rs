//! Milestone 10 orchestration using the existing world header, interaction, combat and entity systems.

use super::*;
use terraria_world::evil::{break_evil_orb, land_meteor};

impl EngineState {
    pub fn try_break_evil_orb(&mut self, pos: TilePos, hammer: i32, explosive: bool) -> bool {
        let Some(broken) = break_evil_orb(&self.world, pos, hammer, explosive) else {
            return false;
        };
        let first = !self.world_header.shadow_orb_smashed;
        self.world_header.shadow_orb_smashed = true;
        self.world_header.shadow_orb_count = (self.world_header.shadow_orb_count % 3 + 1) % 3;
        let count = self.world_header.shadow_orb_count;
        let pos = broken.origin.to_world_top_left();
        let seed = self.world_header.world_id as u64
            ^ (broken.origin.x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (broken.origin.y as u64).rotate_left(32);
        let roll = terraria_items::loot::mix_seed(seed);
        for item in terraria_items::loot::evil_object_rewards(first, broken.crimson, roll) {
            self.entities
                .spawn_dropped_item(item, pos, Vec2::new(0.0, -2.0));
        }
        self.liquid_sim.wake_rect(
            broken.origin,
            TilePos::new(broken.origin.x + 1, broken.origin.y + 1),
        );
        let message = match count {
            1 => Some("A horrible chill goes down your spine..."),
            2 => Some("Screams echo around you..."),
            _ => self
                .summon_evil_boss(broken.crimson)
                .then_some(if broken.crimson {
                    "Brain of Cthulhu has awoken!"
                } else {
                    "Eater of Worlds has awoken!"
                }),
        };
        if let Some(message) = message {
            self.entities.status(message);
            tracing::info!("{}", message);
        }
        true
    }

    pub fn summon_evil_boss(&mut self, crimson: bool) -> bool {
        if self.special_world.conditions.is_none() {
            self.refresh_special_world_conditions(1);
        }
        self.sync_evil_world_rules();
        if self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && matches!(n.npc_type.0, 13..=15 | 266))
        {
            return false;
        }
        let pos = self.player.body.position;
        if crimson {
            self.entities
                .spawn_brain_of_cthulhu(WorldPos(pos.0 + Vec2::new(150.0, -150.0)));
        } else {
            self.entities
                .spawn_eater_of_worlds(WorldPos(pos.0 + Vec2::new(300.0, 180.0)));
        }
        self.audio.play(SoundId::Roar);
        true
    }

    /// Consumes Worm Food (`70`) in Corruption or Bloody Spine (`1331`) in Crimson to
    /// summon Eater of Worlds or Brain of Cthulhu through ordinary right-click gameplay.
    pub fn try_use_evil_boss_summon(&mut self, item_id: ItemId) -> bool {
        let crimson = match item_id {
            ItemId::WORM_FOOD => false,
            ItemId::BLOODY_SPINE => true,
            _ => return false,
        };
        if self.player.hp <= 0 || !self.player.inventory.has_item(item_id, 1) {
            return false;
        }
        let tile = WorldPos(self.player.center()).to_tile_pos();
        let live_biome = detect_biome(
            &self.world,
            tile,
            self.world_header.surface_layer,
            self.world_header.rock_layer,
        );
        let in_required_biome = if crimson {
            live_biome == BiomeType::Crimson || self.current_biome == BiomeType::Crimson
        } else {
            live_biome == BiomeType::Corruption || self.current_biome == BiomeType::Corruption
        };
        if !in_required_biome {
            return false;
        }
        if self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && matches!(n.npc_type.0, 13..=15 | 266))
        {
            return false;
        }
        if !self.player.inventory.consume_item(item_id, 1) {
            return false;
        }
        if !self.summon_evil_boss(crimson) {
            let _ = self.player.inventory.add_item(Item::new(item_id, 1), 9999);
            return false;
        }
        let message = if crimson {
            "Brain of Cthulhu has awoken!"
        } else {
            "Eater of Worlds has awoken!"
        };
        self.entities.status(message);
        tracing::info!("{}", message);
        true
    }

    pub fn advance_world_events(&mut self, tick: u64) {
        self.sync_event_spawn_flags();
        if self.world_header.game_mode == 3
            && self.world_header.journey_time_frozen().unwrap_or(false)
        {
            return;
        }
        let prev_time = self.world_header.game_time;
        let was_daytime = self.is_daytime;
        self.world_header.game_time += 1.0;
        let duration = if self.is_daytime { 54000.0 } else { 32400.0 };
        if self.world_header.game_time >= duration {
            self.world_header.game_time = 0.0;
            self.is_daytime = !self.is_daytime;
            if self.is_daytime {
                self.world_header.moon_phase = (self.world_header.moon_phase + 1) % 8;
                self.cancel_meteor_shower();
            }
        }
        self.world_header.is_day = self.is_daytime;
        self.advance_pre_hardmode_events(tick, was_daytime);
        let crossed_midnight = !was_daytime
            && !self.is_daytime
            && prev_time < 16200.0
            && self.world_header.game_time >= 16200.0;
        if crossed_midnight
            && self.world_header.downed_boss_2
            && terraria_items::loot::mix_seed(tick ^ self.world_header.world_id as u64)
                .is_multiple_of(50)
        {
            self.world_header.spawn_meteor = true;
        }
        if !self.is_daytime
            && self.world_header.game_time >= 16200.0
            && self.world_header.downed_boss_2
            && self.world_header.spawn_meteor
            && tick.is_multiple_of(600)
        {
            self.try_land_meteor(tick);
        }
    }

    fn chest_tile_active(&self, pos: TilePos) -> bool {
        self.world
            .get_tile(pos)
            .is_some_and(|t| t.is_active() && matches!(t.tile_id, 21 | 467 | 88))
    }

    pub fn prune_stale_chests(&mut self) {
        if self.open_chest_idx.is_none() {
            self.chests.retain(|c| {
                self.world
                    .get_tile(TilePos::new(c.x, c.y))
                    .is_some_and(|t| t.is_active() && matches!(t.tile_id, 21 | 467 | 88))
            });
        }
    }

    pub fn try_land_meteor(&mut self, seed: u64) -> bool {
        if !self.world_header.downed_boss_2 {
            return false;
        }
        self.prune_stale_chests();
        if terraria_world::special::scan_world_conditions(&self.world)
            .below_skyblock_threshold(&self.world)
        {
            self.start_meteor_shower(seed);
            return false;
        }
        let mut protected = vec![
            (self.world_header.spawn_tile, 160),
            (self.player.body.position.to_tile_pos(), 70),
            (
                TilePos::new(self.world_header.dungeon_x, self.world_header.dungeon_y),
                80,
            ),
        ];
        protected.extend(
            self.chests
                .iter()
                .filter(|c| self.chest_tile_active(TilePos::new(c.x, c.y)))
                .map(|c| (TilePos::new(c.x, c.y), 35)),
        );
        protected.extend(self.signs.iter().map(|s| (TilePos::new(s.x, s.y), 25)));
        protected.extend(
            self.tile_entities
                .iter()
                .map(|e| (TilePos::new(i32::from(e.x), i32::from(e.y)), 35)),
        );
        protected.extend(self.housing.assignments.iter().map(|r| (r.home_tile, 50)));
        protected.extend(self.entities.npcs.iter().filter(|n| n.active).map(|n| {
            (
                n.body.position.to_tile_pos(),
                if n.town_npc { 50 } else { 36 },
            )
        }));
        let surface = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        let cap = match self.world_header.max_tiles_x {
            0..=4200 => 401,
            4201..=6400 => 610,
            _ => 801,
        };
        let mut existing = 0;
        let above = surface.min(self.world.height_tiles as i32);
        'ore_count: for (pos, chunk) in &self.world.chunks {
            if pos.y * 32 >= above {
                continue;
            }
            let chunk = chunk.read();
            for (index, tile) in chunk.tiles.iter().enumerate() {
                let y = pos.y * 32 + (index / 32) as i32;
                let x = pos.x * 32 + (index % 32) as i32;
                if y < above
                    && x < self.world.width_tiles as i32
                    && tile.is_active()
                    && tile.tile_id == 37
                {
                    existing += 1;
                    if existing >= cap {
                        break 'ore_count;
                    }
                }
            }
        }
        if existing >= cap {
            self.world_header.spawn_meteor = false;
            self.maybe_start_meteor_shower(seed);
            return false;
        }
        if let Some(impact) = land_meteor(&self.world, surface, seed, &protected) {
            self.last_meteor_impact = Some(impact.center);
            self.world_header.spawn_meteor = false;
            self.entities.status("A meteorite has landed!");
            tracing::info!(
                "Meteorite landed at {:?}: {} ore tiles",
                impact.center,
                impact.ore_tiles
            );
            return true;
        }
        self.world_header.spawn_meteor = false;
        self.maybe_start_meteor_shower(seed);
        false
    }

    pub fn detonate_explosives(&mut self, tick: u64) {
        let game_mode = self.effective_game_mode();
        let mut blasts = Vec::new();
        for p in &mut self.entities.projectiles {
            if p.active && p.blast_radius_tiles > 0 && p.lifetime_ticks <= 1 {
                p.active = false;
                blasts.push((
                    p.body.center(),
                    i32::from(p.blast_radius_tiles),
                    p.damage,
                    p.destroys_tiles,
                ));
            }
        }
        for (center, radius, damage, terrain) in blasts {
            let mut loot = Vec::new();
            for n in &mut self.entities.npcs {
                if !n.active || n.friendly || n.dont_take_damage {
                    continue;
                }
                if n.body.center().distance(center) < (radius * 16) as f32 {
                    let damage = if matches!(n.npc_type.0, 13..=15) && matches!(n.game_mode, 1 | 2)
                    {
                        (damage as f32 * 0.2).round() as i32
                    } else {
                        damage
                    };
                    let hit = CombatSolver::calculate_damage(
                        damage,
                        n.defense,
                        GameDifficulty::Classic,
                        false,
                    );
                    n.take_damage(hit, Vec2::ZERO);
                }
            }
            if self.player.immune_time_ticks == 0
                && self.player.center().distance(center) < (radius * 16) as f32
            {
                let difficulty = match game_mode {
                    1 => GameDifficulty::Expert,
                    2 => GameDifficulty::Master,
                    _ => GameDifficulty::Classic,
                };
                let damage = CombatSolver::calculate_damage(
                    damage,
                    self.player.effective_defense(),
                    difficulty,
                    false,
                );
                self.player
                    .receive_hit(damage, terraria_items::loot::mix_seed(tick));
            }
            if terrain {
                let tile = WorldPos(center).to_tile_pos();
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        if dx * dx + dy * dy > radius * radius {
                            continue;
                        }
                        let p = TilePos::new(tile.x + dx, tile.y + dy);
                        if self.try_break_evil_orb(p, 0, true) {
                            continue;
                        }
                        if terraria_world::explosives::can_explode_tile(
                            &self.world,
                            p,
                            self.world_header.hard_mode,
                        ) {
                            if let Some((id, count)) =
                                self.tile_interaction.mine_tile(&self.world, p, 1000, 0)
                            {
                                loot.push((Item::new(id, count), p.to_world_top_left()));
                            }
                            self.liquid_sim.wake_neighbors(p);
                        }
                    }
                }
            }
            for (item, pos) in loot {
                self.entities
                    .spawn_dropped_item(item, pos, Vec2::new(0.0, -2.0));
            }
            self.audio.play(SoundId::Explosion);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_items_activate_through_normal_input_without_consumption_and_share_one_vanity_slot() {
        let mut state = state();
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for (tick, item) in [
            (1, ItemId::EATERS_BONE),
            (3, ItemId::BONE_RATTLE),
            (5, ItemId::WRITHING_REMAINS),
            (7, ItemId::BRAIN_IN_A_JAR),
        ] {
            state.player.inventory.slots[0] = Item::new(item, 1);
            let mut input = InputState {
                mouse_right: true,
                ..Default::default()
            };
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
            input.mouse_right = false;
            state.tick(tick + 1, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.vanity_pet, Some(item));
            assert_eq!(state.player.inventory.slots[0].stack, 1);
            assert_eq!(
                state
                    .entities
                    .projectiles
                    .iter()
                    .filter(|p| matches!(
                        p.motion,
                        terraria_entities::evil_weapons::ProjectileMotion::VanityPet { .. }
                    ))
                    .count(),
                1
            );
        }
    }

    #[test]
    fn master_evil_boss_pet_drops_are_separate_from_bags_and_relics() {
        for crimson in [false, true] {
            let mut state = state();
            state.world_header.game_mode = 2;
            state.entities.game_mode = 2;
            let mut pets = 0;
            for seed in 0..400 {
                state.entities.npcs.clear();
                state.entities.items.clear();
                state.world_header.game_time = seed as f64;
                let id = state.entities.spawn_evil_enemy(
                    if crimson {
                        NpcId::BRAIN_OF_CTHULHU
                    } else {
                        NpcId::EATER_OF_WORLDS_HEAD
                    },
                    WorldPos::new(800.0, 800.0),
                );
                let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
                npc.dont_take_damage = false;
                npc.take_damage(10000, Vec2::ZERO);
                state.record_boss_defeats();
                let pet = if crimson {
                    ItemId::BRAIN_IN_A_JAR
                } else {
                    ItemId::WRITHING_REMAINS
                };
                pets += state
                    .entities
                    .items
                    .iter()
                    .filter(|i| i.item.id == pet)
                    .count();
                assert_eq!(
                    state
                        .entities
                        .items
                        .iter()
                        .filter(|i| i.item.id
                            == if crimson {
                                ItemId::BRAIN_BAG
                            } else {
                                ItemId::EATER_BAG
                            })
                        .count(),
                    1
                );
                assert_eq!(
                    state
                        .entities
                        .items
                        .iter()
                        .filter(|i| i.item.id == ItemId(if crimson { 4926 } else { 4925 }))
                        .count(),
                    1
                );
                let count = state.entities.items.len();
                state.record_boss_defeats();
                assert_eq!(state.entities.items.len(), count);
            }
            assert!(
                (75..=125).contains(&pets),
                "Master pet chance must be near one quarter"
            );
        }
    }

    #[test]
    fn quick_heal_request_consumes_a_potion_once_and_right_click_shares_sickness() {
        let mut state = state();
        state.player.hp = 25;
        state.player.inventory.slots[0] = Item::new(ItemId(188), 3);
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        let mut input = InputState {
            quick_heal_requested: true,
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.hp, 100);
        assert_eq!(state.player.inventory.count_item(ItemId(188)), 2);
        assert!(!input.quick_heal_requested);
        state.player.hp = 75;
        input.mouse_right = true;
        state.tick(2, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.hp, 75);
        assert_eq!(state.player.inventory.count_item(ItemId(188)), 2);
        assert!(state
            .player
            .has_debuff(terraria_player::buffs::Debuff::PotionSickness));
        state.player.debuffs.clear();
        input.mouse_right = false;
        input.mouse_left = true;
        input.mine_cooldown = 0;
        state.tick(3, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.hp, 100);
        assert_eq!(state.player.inventory.count_item(ItemId(188)), 1);
    }

    #[test]
    fn projectile_body_hits_kill_one_shared_life_devourer_without_eater_progression() {
        let mut state = state();
        state.entities.spawn_devourer(WorldPos::new(800.0, 700.0));
        state.entities.npcs.reverse();
        state
            .entities
            .spawn_bullet(WorldPos::new(800.0, 700.0), Vec2::ZERO, 40);
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        let hp = state.entities.npcs[0].hp;
        assert!(hp > 0 && hp < 100);
        assert!(state.entities.npcs.iter().all(|n| n.hp == hp));
        let position = state.entities.npcs[1].body.position;
        state.entities.spawn_bullet(position, Vec2::ZERO, 1000);
        state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(state
            .entities
            .npcs
            .iter()
            .all(|n| !matches!(n.npc_type.0, 7..=9)));
        assert_eq!(
            state
                .entities
                .items
                .iter()
                .filter(|i| i.item.id == ItemId(69))
                .count(),
            1
        );
        assert!(!state.world_header.downed_boss_2);
    }

    #[test]
    fn expert_eater_explosive_resistance_precedes_defense_and_self_blasts_use_armor() {
        for (mode, expected) in [(0, 91), (1, 200), (2, 258)] {
            let mut state = state();
            state.world_header.game_mode = mode;
            state.entities.game_mode = mode as u8;
            let origin = WorldPos::new(800.0, 800.0);
            state.entities.spawn_eater_of_worlds(origin);
            state
                .entities
                .spawn_explosive(ItemId::GRENADE, origin, Vec2::ZERO);
            state.entities.projectiles[0].lifetime_ticks = 1;
            state.detonate_explosives(1);
            assert_eq!(state.entities.npcs[0].hp, expected);
            assert!(!state.world_header.downed_boss_2);
        }
        let mut state = state();
        state.player.inventory.armor = [
            Item::new(ItemId::SHADOW_HELMET, 1),
            Item::new(ItemId::SHADOW_SCALEMAIL, 1),
            Item::new(ItemId::SHADOW_GREAVES, 1),
        ];
        state.player.inventory.accessories[0] = Item::new(ItemId::WORM_SCARF, 1);
        state.entities.spawn_explosive(
            ItemId::GRENADE,
            WorldPos(state.player.center()),
            Vec2::ZERO,
        );
        state.entities.projectiles[0].lifetime_ticks = 1;
        state.detonate_explosives(1);
        assert_eq!(state.player.hp, 58);
    }

    #[test]
    fn hearts_and_mana_stars_restore_stats_without_entering_inventory_or_repeating() {
        let mut state = state();
        state.player.hp = 70;
        state.player.mana = 0;
        let pos = state.player.body.position;
        for id in [58, 184] {
            state
                .entities
                .spawn_dropped_item(Item::new(ItemId(id), 1), pos, Vec2::ZERO);
        }
        for item in &mut state.entities.items {
            item.pickup_delay_ticks = 0;
        }
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert_eq!(state.player.hp, 90);
        assert_eq!(state.player.mana, state.player.effective_max_mana());
        assert!(!state.player.inventory.has_item(ItemId(58), 1));
        assert!(!state.player.inventory.has_item(ItemId(184), 1));
        state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert_eq!(state.player.hp, 90);
    }

    #[test]
    fn full_tick_preserves_independent_creeper_attacks_inside_crimson() {
        let mut state = state();
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 203;
        for y in 33..90 {
            for x in 0..128 {
                state.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        state.current_biome = BiomeType::Crimson;
        state.player.immune_time_ticks = 1000;
        assert!(state.summon_evil_boss(true));
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        let mut charged = false;
        for tick in 1..=600 {
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
            charged |= state
                .entities
                .npcs
                .iter()
                .any(|n| n.npc_type == NpcId::CREEPER && n.ai_state[0] == 1.0);
        }
        assert!(
            charged,
            "Biome tracking must not reset Creeper attack state"
        );
        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU));
    }

    fn floor(state: &EngineState) {
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 0;
        for x in 0..128 {
            state.world.set_tile(TilePos::new(x, 33), tile);
        }
    }

    #[test]
    fn held_evil_pickaxe_uses_tool_cadence_and_deals_melee_damage() {
        for (pickaxe, power, delay) in [
            (ItemId::NIGHTMARE_PICKAXE, 65, 15),
            (ItemId::DEATHBRINGER_PICKAXE, 70, 14),
        ] {
            let mut state = state();
            floor(&state);
            state.player.inventory.slots[0] = Item::new(pickaxe, 1);
            let pos = TilePos::new(32, 29);
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            state.world.set_tile(pos, tile);
            let camera = Camera2D {
                position: state.player.body.position,
                ..Camera2D::new(Vec2::new(1600.0, 900.0))
            };
            let mut input = InputState {
                mouse_left: true,
                cursor_screen_pos: camera.world_to_screen(pos.to_world_top_left()),
                ..Default::default()
            };
            for tick in 1..=delay {
                state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
                assert_eq!(state.tile_interaction.damage_map.get(&pos), Some(&power));
            }
            state.tick(delay + 1, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(
                state.tile_interaction.damage_map.get(&pos),
                Some(&(power * 2))
            );
            for tick in delay + 2..=delay * 2 + 1 {
                state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
            }
            assert!(!state.world.get_tile(pos).unwrap().is_active());
            // A new swing can hit an enemy even when the target tile is empty.
            state.player.item_animation_ticks = 0;
            input.mine_cooldown = 0;
            state.player.direction = terraria_core::prelude::Direction::Right;
            let id = state.entities.spawn_green_slime(WorldPos(
                state.player.body.position.0 + Vec2::new(26.0, 0.0),
            ));
            state.tick(delay * 2 + 2, &PlayerInput::idle(), &mut input, &camera);
            let enemy = state.entities.npcs.iter().find(|n| n.id == id);
            assert!(
                enemy.is_none_or(|n| n.hp < 14),
                "Crafted pickaxes must also hit enemies"
            );
        }
    }

    #[test]
    fn landing_in_water_cancels_an_existing_long_fall() {
        let mut state = state();
        floor(&state);
        state.player.body.position = WorldPos::new(480.0, 480.0);
        state.player.fall_start_y = 0.0;
        state.player.body.velocity.y = 10.0;
        let mut water = Tile::EMPTY;
        water.liquid_type = 1;
        water.liquid_amount = 255;
        state.world.set_tile(TilePos::new(30, 31), water);
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(state.player.body.on_ground);
        assert_eq!(state.player.hp, 100);
    }

    #[test]
    fn crafted_evil_pickaxes_unlock_evil_stone_through_normal_mining_input() {
        for (pickaxe, tile_id) in [
            (ItemId::NIGHTMARE_PICKAXE, 25),
            (ItemId::DEATHBRINGER_PICKAXE, 203),
        ] {
            let mut state = state();
            let pos = TilePos::new(32, 29);
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = tile_id;
            state.world.set_tile(pos, tile);
            state.player.inventory.slots[0] = Item::new(ItemId::GOLD_PICKAXE, 1);
            let camera = Camera2D {
                position: state.player.body.position,
                ..Camera2D::new(Vec2::new(1600.0, 900.0))
            };
            for tick in 1..=3 {
                let mut input = InputState {
                    mouse_left: true,
                    cursor_screen_pos: camera.world_to_screen(pos.to_world_top_left()),
                    ..Default::default()
                };
                state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
            }
            assert!(state.world.get_tile(pos).unwrap().is_active());
            state.player.inventory.slots[0] = Item::new(pickaxe, 1);
            for tick in 4..=7 {
                let mut input = InputState {
                    mouse_left: true,
                    cursor_screen_pos: camera.world_to_screen(pos.to_world_top_left()),
                    ..Default::default()
                };
                state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
            }
            assert!(!state.world.get_tile(pos).unwrap().is_active());
        }
    }

    fn state() -> EngineState {
        let mut state = EngineState::with_world(30, 30, Arc::new(WorldMap::new(128, 128)));
        state.world_header.max_tiles_x = 128;
        state.world_header.max_tiles_y = 128;
        state
    }

    pub(super) fn place_orb(world: &WorldMap, origin: TilePos, crimson: bool) {
        for dy in 0..2 {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 31;
                tile.frame_x = (dx * 18 + if crimson { 36 } else { 0 }) as i16;
                tile.frame_y = (dy * 18) as i16;
                world.set_tile(TilePos::new(origin.x + dx, origin.y + dy), tile);
            }
        }
    }

    #[test]
    fn hammer_input_breaks_each_object_once_and_third_summons_correct_boss() {
        for crimson in [false, true] {
            let mut state = state();
            state.player.inventory.slots[0] = Item::new(ItemId::WOODEN_HAMMER, 1);
            let camera = Camera2D {
                position: state.player.body.position,
                ..Camera2D::new(Vec2::new(1600.0, 900.0))
            };
            for index in 0..3 {
                let origin = TilePos::new(32, 28);
                place_orb(&state.world, origin, crimson);
                let mut input = InputState {
                    mouse_left: true,
                    cursor_screen_pos: camera.world_to_screen(origin.to_world_top_left()),
                    ..Default::default()
                };
                state.tick(index + 1, &PlayerInput::idle(), &mut input, &camera);
                assert_eq!(state.world_header.shadow_orb_count, ((index + 1) % 3) as u8);
                assert!(!state.try_break_evil_orb(origin, 25, false));
            }
            assert!(!state.world_header.spawn_meteor && state.world_header.shadow_orb_smashed);
            assert_eq!(
                state
                    .entities
                    .npcs
                    .iter()
                    .filter(|n| n.npc_type.0 == if crimson { 266 } else { 13 })
                    .count(),
                1
            );
            assert!(!state.summon_evil_boss(crimson));
            assert!(!state.entities.status_messages.is_empty());
            let temp = tempfile::tempdir().unwrap();
            state.save_world_path = temp
                .path()
                .join("HorizonWorld_rust.wld")
                .to_string_lossy()
                .into_owned();
            let saved = state.save_progress().unwrap();
            let reloaded = WorldStorage::load_full_from_file(saved).unwrap();
            assert!(!reloaded.header.spawn_meteor && reloaded.header.shadow_orb_smashed);
            assert_eq!(reloaded.header.shadow_orb_count, 0);
            assert!(!reloaded
                .map
                .get_tile(TilePos::new(32, 28))
                .unwrap()
                .is_active());
        }
    }

    #[test]
    fn explosion_uses_one_orb_event_and_does_not_destroy_chests() {
        let mut state = state();
        let p = TilePos::new(50, 50);
        place_orb(&state.world, p, true);
        let mut chest = Tile::EMPTY;
        chest.set_active(true);
        chest.tile_id = 21;
        state.world.set_tile(TilePos::new(53, 50), chest);
        state
            .entities
            .spawn_explosive(ItemId::BOMB, p.to_world_top_left(), Vec2::ZERO);
        state.entities.projectiles[0].lifetime_ticks = 1;
        state.detonate_explosives(1);
        assert_eq!(state.world_header.shadow_orb_count, 1);
        assert!(!state.world.get_tile(p).unwrap().is_active());
        assert_eq!(state.world.get_tile(TilePos::new(53, 50)).unwrap(), chest);
        state.detonate_explosives(2);
        assert_eq!(state.world_header.shadow_orb_count, 1);
    }

    #[test]
    fn eater_progression_requires_final_segment_and_not_despawn() {
        let mut state = state();
        state
            .entities
            .spawn_eater_of_worlds(WorldPos::new(800.0, 1000.0));
        state.entities.npcs[24].take_damage(1000, Vec2::ZERO);
        state.record_boss_defeats();
        assert!(!state.world_header.downed_boss_2);
        for npc in &mut state.entities.npcs {
            npc.take_damage(10000, Vec2::ZERO);
        }
        state.record_boss_defeats();
        assert!(state.world_header.downed_boss_2 && state.world_header.spawn_meteor);
        state.world_header.downed_boss_2 = false;
        state.entities.npcs.clear();
        state
            .entities
            .spawn_eater_of_worlds(WorldPos::new(800.0, 1000.0));
        for npc in &mut state.entities.npcs {
            npc.active = false;
        }
        state.entities.npcs[24].hp = 0;
        state.record_boss_defeats();
        assert!(!state.world_header.downed_boss_2);
    }

    #[test]
    fn projectile_combat_advances_both_evil_boss_encounters_and_loot() {
        for crimson in [false, true] {
            let mut state = state();
            state.summon_evil_boss(crimson);
            let targets: Vec<_> = state
                .entities
                .npcs
                .iter_mut()
                .filter(|n| !n.dont_take_damage)
                .map(|n| {
                    n.hp = 1;
                    n.body.position
                })
                .collect();
            for target in targets {
                state
                    .entities
                    .spawn_laser(EntityId(0), target, Vec2::ZERO, 100, 0.0);
            }
            let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
            state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
            if crimson {
                assert!(!state.world_header.downed_boss_2);
                let brain = state
                    .entities
                    .npcs
                    .iter_mut()
                    .find(|n| n.npc_type.0 == 266)
                    .unwrap();
                assert!(!brain.dont_take_damage);
                brain.hp = 1;
                let pos = brain.body.position;
                state
                    .entities
                    .spawn_laser(EntityId(0), pos, Vec2::ZERO, 100, 0.0);
                state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
            }
            assert!(state.world_header.downed_boss_2);
            let material = if crimson {
                ItemId::TISSUE_SAMPLE
            } else {
                ItemId::SHADOW_SCALE
            };
            assert!(state.entities.items.iter().any(|i| i.item.id == material));
        }
    }

    #[test]
    fn leaving_evil_biome_despawns_without_awarding_victory() {
        let mut state = state();
        state.summon_evil_boss(true);
        for _ in 0..300 {
            state.update_evil_biome_leash();
        }
        assert!(
            state
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type == NpcId::BRAIN_OF_CTHULHU),
            "Leaving Crimson must not impose an arbitrary five-second despawn"
        );
        let brain = state
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU)
            .unwrap();
        brain.body.position.0.x += 7000.0;
        state.update_evil_biome_leash();
        state.record_boss_defeats();
        assert!(state.entities.npcs.iter().all(|n| !n.active));
        assert!(!state.world_header.downed_boss_2);
    }

    #[test]
    fn day_night_clock_and_deferred_meteor_survive_failed_search() {
        let mut state = state();
        state.world_header.spawn_meteor = true;
        state.world_header.game_time = 53999.0;
        state.advance_world_events(600);
        assert!(!state.is_daytime && !state.world_header.is_day);
        assert!(state.world_header.spawn_meteor); // Tiny protected world has no valid site.
        state.world_header.game_time = 32399.0;
        state.advance_world_events(601);
        assert!(state.is_daytime && state.world_header.is_day);
        assert_eq!(state.world_header.moon_phase, 1);
    }

    #[test]
    fn meteor_requires_boss_midnight_and_respects_existing_surface_ore_cap() {
        let mut state = EngineState::with_world(20, 80, Arc::new(WorldMap::new(800, 200)));
        state.world_header.max_tiles_x = 800;
        state.world_header.max_tiles_y = 200;
        state.world_header.surface_layer = 130.0;
        for x in 0..800 {
            for y in 120..200 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                state.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        state.world_header.spawn_meteor = true;
        assert!(!state.try_land_meteor(12345));
        state.world_header.downed_boss_2 = true;
        state.is_daytime = false;
        state.world_header.game_time = 16198.0;
        state.advance_world_events(600);
        assert!(state.last_meteor_impact.is_none());
        state.advance_world_events(1200);
        assert!(state.last_meteor_impact.is_some());
        state.last_meteor_impact = None;
        state.world_header.spawn_meteor = true;
        for x in 200..601 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 37;
            state.world.set_tile(TilePos::new(x, 50), tile);
        }
        assert!(!state.try_land_meteor(98765));
        assert!(state.last_meteor_impact.is_none());
    }

    #[test]
    fn orb_gun_uses_ammunition_and_fires_a_ballistic_free_bullet() {
        let mut state = state();
        state.player.inventory.slots[0] = Item::new(ItemId(96), 1);
        state.player.inventory.slots[1] = Item::new(ItemId(97), 2);
        let camera = Camera2D {
            position: state.player.body.position,
            ..Camera2D::new(Vec2::new(1600.0, 900.0))
        };
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(1200.0, 450.0),
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.inventory.count_item(ItemId(97)), 1);
        let bullet = state
            .entities
            .projectiles
            .iter()
            .find(|p| p.proj_type.0 == 14)
            .unwrap();
        assert_eq!(bullet.damage, 38);
        assert_eq!(bullet.body.gravity, 0.0);
        assert!(bullet.body.velocity.x > 0.0);
    }

    #[test]
    fn point_blank_gun_hit_has_no_phantom_melee_swing_immunity() {
        let mut state = state();
        state.player.inventory.slots[0] = Item::new(ItemId::MUSKET, 1);
        state.player.inventory.ammo[0] = Item::new(ItemId::MUSKET_BALL, 1);
        let id = state
            .entities
            .spawn_evil_enemy(NpcId::EATER_OF_SOULS, WorldPos(state.player.center()));
        let camera = Camera2D {
            position: state.player.body.position,
            ..Camera2D::new(Vec2::new(1600.0, 900.0))
        };
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(1200.0, 450.0),
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(
            state.entities.npcs.iter().find(|n| n.id == id).unwrap().hp,
            6 // 40 HP - (38 bullet damage - 8 defense / 2).
        );
        assert!(state.player.inventory.ammo[0].is_empty());
    }

    #[test]
    fn guardian_gate_uses_dungeon_biome_depth_and_unsafe_wall_not_fixed_coordinates() {
        let mut state = EngineState::with_world(500, 350, Arc::new(WorldMap::new(1000, 500)));
        state.player.inventory = Inventory::new();
        state.player.immune_time_ticks = 200;
        state.world_header.surface_layer = 250.0;
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(!state
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type == NpcId::DUNGEON_GUARDIAN));
        state.current_biome = BiomeType::Dungeon;
        let pos = state.player.body.position.to_tile_pos();
        let mut wall = Tile::EMPTY;
        wall.wall_id = 7;
        state.world.set_tile(pos, wall);
        state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type == NpcId::DUNGEON_GUARDIAN));
        state.entities.npcs.clear();
        state.world_header.downed_boss_3 = true;
        state.tick(3, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert!(!state
            .entities
            .npcs
            .iter()
            .any(|n| n.npc_type == NpcId::DUNGEON_GUARDIAN));
    }

    #[test]
    fn evil_boss_bag_is_awarded_once_and_opening_keeps_overflow_rewards() {
        for crimson in [false, true] {
            for mode in [1, 2] {
                let mut state = state();
                state.world_header.game_mode = mode;
                state.summon_evil_boss(crimson);
                for npc in &mut state.entities.npcs {
                    npc.hp = 0;
                    npc.active = false;
                }
                state.entities.resolve_npc_death_loot(0);
                state.record_boss_defeats();
                state.record_boss_defeats();
                let bag = if crimson {
                    ItemId::BRAIN_BAG
                } else {
                    ItemId::EATER_BAG
                };
                assert_eq!(
                    state
                        .entities
                        .items
                        .iter()
                        .filter(|d| d.item.id == bag)
                        .count(),
                    1
                );
                if mode == 2 {
                    assert!(state
                        .entities
                        .items
                        .iter()
                        .any(|d| d.item.id.0 == if crimson { 4926 } else { 4925 }));
                }
                for slot in &mut state.player.inventory.slots {
                    *slot = Item::new(ItemId::DIRT_BLOCK, 9999);
                }
                state.player.inventory.slots[0] = Item::new(bag, 1);
                let ore = if crimson {
                    ItemId::CRIMTANE_ORE
                } else {
                    ItemId::DEMONITE_ORE
                };
                let existing_ore: i32 = state
                    .entities
                    .items
                    .iter()
                    .filter(|d| d.item.id == ore)
                    .map(|d| d.item.stack)
                    .sum();
                let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
                let mut input = InputState {
                    mouse_right: true,
                    ..Default::default()
                };
                state.tick(1, &PlayerInput::idle(), &mut input, &camera);
                assert_eq!(state.player.inventory.count_item(bag), 0);
                assert_eq!(
                    state.player.inventory.count_item(if crimson {
                        ItemId::BRAIN_OF_CONFUSION
                    } else {
                        ItemId::WORM_SCARF
                    }),
                    1
                );
                let quantity: i32 = state
                    .entities
                    .items
                    .iter()
                    .filter(|d| d.item.id == ore)
                    .map(|d| d.item.stack)
                    .sum();
                assert!((if mode == 2 { 110..=135 } else { 80..=110 })
                    .contains(&(quantity - existing_ore)));
            }
        }
    }

    #[test]
    fn hostile_projectiles_hurt_the_player_and_apply_equipped_damage_reduction() {
        let mut state = state();
        state.player.inventory = Inventory::new();
        state.player.inventory.accessories[0] = Item::new(ItemId::WORM_SCARF, 1);
        let id = state.entities.next_entity_id();
        let mut shot = terraria_entities::projectile::Projectile::new(
            id,
            terraria_core::ids::ProjectileId(270),
            WorldPos(state.player.center()),
            Vec2::ZERO,
            30,
        );
        shot.owner_id = EntityId(99);
        state.entities.projectiles.push(shot);
        state.tick(
            1,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &Camera2D::new(Vec2::new(1600.0, 900.0)),
        );
        assert_eq!(state.player.hp, 75);
        assert_eq!(state.player.immune_time_ticks, 40);
        assert!(!state.entities.projectiles.iter().any(|p| p.id == id));
    }

    #[test]
    fn orb_break_wakes_full_2x2_perimeter_and_suppresses_duplicate_awoken_status() {
        let mut state = state();
        let origin = TilePos::new(40, 40);
        place_orb(&state.world, origin, true);
        let mut floor_tile = Tile::EMPTY;
        floor_tile.set_active(true);
        floor_tile.tile_id = 1;
        for x in 39..=43 {
            state.world.set_tile(TilePos::new(x, 42), floor_tile);
        }
        let mut water = Tile::EMPTY;
        water.set_liquid(terraria_core::types::LiquidType::Water, 255);
        state.world.set_tile(TilePos::new(42, 41), water);

        assert!(state.try_break_evil_orb(origin, 25, false));
        state.liquid_sim.step(&state.world);
        assert!(
            state
                .world
                .get_tile(TilePos::new(41, 41))
                .unwrap()
                .liquid_amount
                > 0,
            "2x2 orb break must wake liquid adjacent to the bottom-right corner"
        );

        assert!(state.summon_evil_boss(true));
        state.entities.status_messages.clear();
        state.world_header.shadow_orb_count = 2;
        let second = TilePos::new(50, 40);
        place_orb(&state.world, second, true);
        assert!(state.try_break_evil_orb(second, 25, false));
        assert!(state.entities.status_messages.is_empty());
    }

    #[test]
    fn midnight_crossing_fallback_clears_spawn_meteor_and_prunes_stale_chests() {
        let mut state = EngineState::with_world(20, 80, Arc::new(WorldMap::new(800, 200)));
        state.world_header.max_tiles_x = 800;
        state.world_header.max_tiles_y = 200;
        state.world_header.surface_layer = 130.0;
        state.world_header.downed_boss_2 = true;
        let tick = (1u64..500)
            .find(|t| {
                !t.is_multiple_of(600)
                    && terraria_items::loot::mix_seed(t ^ state.world_header.world_id as u64)
                        .is_multiple_of(50)
            })
            .unwrap();

        // Crossing 16200.0 during daytime must not arm spawn_meteor.
        state.is_daytime = true;
        state.world_header.game_time = 16199.5;
        state.advance_world_events(tick);
        assert!(!state.world_header.spawn_meteor);

        // Crossing 16200.0 from fractional night time must arm spawn_meteor.
        state.is_daytime = false;
        state.world_header.game_time = 16199.5;
        state.advance_world_events(tick);
        assert!(state.world_header.spawn_meteor);

        // Stale chest entries without active chest tiles are pruned; active chests remain.
        let mut active_chest = Tile::EMPTY;
        active_chest.set_active(true);
        active_chest.tile_id = 21;
        state.world.set_tile(TilePos::new(120, 120), active_chest);
        state.chests.push(terraria_world_format::Chest {
            x: 100,
            y: 120,
            name: "Stale".into(),
            items: Vec::new(),
        });
        state.chests.push(terraria_world_format::Chest {
            x: 120,
            y: 120,
            name: "Active".into(),
            items: Vec::new(),
        });
        assert!(!state.try_land_meteor(1));
        assert!(!state.world_header.spawn_meteor);
        assert_eq!(state.chests.len(), 1);
        assert_eq!(state.chests[0].x, 120);
    }
}
