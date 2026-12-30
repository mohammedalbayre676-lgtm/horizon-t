//! Clean-room Meteor Shower simulation. Spawn cadence/geometry still need retail qualification.
use super::*;
use terraria_entities::projectile::Projectile;
use terraria_physics::prelude::CollisionSolver;

#[derive(Default)]
pub struct MeteorShowerState {
    pub remaining: u16,
    pub fast_forwarding: bool,
    seed: u64,
    emitted: u64,
    last_daytime: Option<bool>,
}

impl MeteorShowerState {
    fn next_seed(&mut self, frozen: bool) -> Option<u64> {
        if self.fast_forwarding {
            self.remaining = 0;
        }
        if frozen || self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        self.emitted += 1;
        Some(terraria_items::loot::mix_seed(
            self.seed ^ self.emitted.wrapping_mul(0x9e3779b97f4a7c15),
        ))
    }
}

impl EngineState {
    pub fn cancel_meteor_shower(&mut self) {
        self.meteor_shower.remaining = 0;
        self.meteor_shower.last_daytime = None;
    }

    pub fn start_meteor_shower(&mut self, seed: u64) {
        if self.meteor_shower.remaining == 0 {
            self.meteor_shower = MeteorShowerState {
                remaining: 2600 + (terraria_items::loot::mix_seed(seed) % 401) as u16,
                seed,
                last_daytime: Some(self.is_daytime),
                ..Default::default()
            };
            self.entities.status("A meteor shower is happening!");
        }
        self.world_header.spawn_meteor = false;
    }

    pub fn maybe_start_meteor_shower(&mut self, seed: u64) {
        if terraria_items::loot::mix_seed(seed ^ 0x6d6574656f72).is_multiple_of(3) {
            self.start_meteor_shower(seed);
        } else {
            self.world_header.spawn_meteor = false;
        }
    }

    fn spawn_meteor_shard(&mut self, position: WorldPos, velocity: Vec2) -> EntityId {
        let id = self.entities.next_entity_id();
        let mut p = Projectile::new(
            id,
            terraria_core::ids::ProjectileId(1078),
            position,
            velocity,
            0,
        );
        p.owner_id = EntityId(u32::MAX);
        p.body.size = Vec2::splat(16.0);
        p.body.gravity = 0.12;
        p.body.max_fall_speed = 24.0;
        p.lifetime_ticks = 3600; // 1.4.5.0: 60 seconds; the 20-second change came in 1.4.5.7.
        p.knockback = 5.0;
        self.entities.projectiles.push(p);
        id
    }

    pub fn update_meteor_shower(&mut self, tick: u64) {
        for npc in &mut self.entities.npcs {
            if npc.active && npc.on_fire_ticks > 0 {
                let liquid = terraria_liquids::prelude::LiquidSimulator::sample_entity_liquid(
                    npc.body.position,
                    npc.body.size,
                    &self.world,
                );
                if liquid.in_water || liquid.in_honey || liquid.in_shimmer {
                    npc.on_fire_ticks = 0;
                    npc.on_fire_damage_count = 0;
                }
            }
        }
        if self.meteor_shower.remaining > 0 {
            if self.meteor_shower.last_daytime == Some(false) && self.is_daytime {
                self.cancel_meteor_shower();
            } else {
                self.meteor_shower.last_daytime = Some(self.is_daytime);
            }
        }
        let frozen = self.world_header.game_mode == 3
            && self.world_header.journey_time_frozen().unwrap_or(false);
        let surface_tiles = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as f32
        } else {
            250.0
        };
        let on_surface = self.player.center().y <= surface_tiles * 16.0;
        // One emission per simulation step is the current clean-room cadence.
        // The retail event duration and launch distribution remain unqualified.
        if let Some(seed) = self.meteor_shower.next_seed(frozen) {
            if on_surface {
                let offset = (seed % 1601) as f32 - 800.0;
                let x = (self.player.center().x + offset)
                    .clamp(0.0, self.world.width_tiles as f32 * 16.0 - 16.0);
                let y =
                    (self.player.body.position.y() - 560.0 - ((seed >> 32) % 120) as f32).max(0.0);
                let velocity = Vec2::new(
                    ((seed >> 16) % 9) as f32 - 4.0,
                    12.0 + ((seed >> 40) % 7) as f32,
                );
                self.spawn_meteor_shard(WorldPos::new(x, y), velocity);
            }
        }
        let immune = self.player.inventory.space_gun_free_mana();
        let player_box = self.player.body.aabb();
        let mut bursts = Vec::new();
        for p in &mut self.entities.projectiles {
            if !p.active || p.proj_type.0 != 1078 {
                continue;
            }
            p.lifetime_ticks = p.lifetime_ticks.saturating_sub(1);
            CollisionSolver::step(&mut p.body, &self.world, &self.tile_registry);
            let shard_liquid = terraria_liquids::prelude::LiquidSimulator::sample_entity_liquid(
                p.body.position,
                p.body.size,
                &self.world,
            );
            if shard_liquid.in_water || shard_liquid.in_honey || shard_liquid.in_shimmer {
                p.active = false;
                continue;
            }
            p.rotation += p.body.velocity.x * 0.03 + 0.04;
            let box_now = p.body.aabb();
            let contact = (!immune
                && self.player.hp > 0
                && self.player.immune_time_ticks == 0
                && box_now.intersects(&player_box))
                || self.entities.npcs.iter().any(|n| {
                    n.active
                        && !n.friendly
                        && !n.dont_take_damage
                        && n.invulnerable_ticks == 0
                        && box_now.intersects(&n.body.aabb())
                });
            if p.lifetime_ticks == 0
                || p.body.on_ground
                || p.body.against_ceiling
                || p.body.against_wall_left
                || p.body.against_wall_right
                || contact
                || p.body.position.y() > self.world.height_tiles as f32 * 16.0
            {
                p.active = false;
                bursts.push((p.id, p.body.center()));
            }
        }
        let mode = self.effective_game_mode();
        let player_damage = [100, 160, 210][mode as usize];
        let npc_damage = [50, 40, 35][mode as usize];
        for (id, center) in bursts {
            let roll = terraria_items::loot::mix_seed(tick ^ u64::from(id.0));
            let area = terraria_core::prelude::AABB::from_pos_size(
                center - Vec2::splat(32.0),
                Vec2::splat(64.0),
            );
            if !immune
                && self.player.hp > 0
                && self.player.immune_time_ticks == 0
                && area.intersects(&self.player.body.aabb())
            {
                let difficulty = match mode {
                    1 => GameDifficulty::Expert,
                    2 => GameDifficulty::Master,
                    _ => GameDifficulty::Classic,
                };
                let damage = CombatSolver::calculate_damage(
                    player_damage,
                    self.player.effective_defense(),
                    difficulty,
                    false,
                );
                let hit = self.player.receive_hit(damage, roll);
                if !hit.dodged {
                    let (low, high) = [(300, 600), (600, 1200), (720, 1500)][mode as usize];
                    self.player.apply_debuff(
                        terraria_player::buffs::Debuff::OnFire,
                        low + (roll % (high - low + 1) as u64) as u32,
                    );
                    self.player.body.velocity = Vec2::new(
                        if self.player.center().x < center.x {
                            -5.0
                        } else {
                            5.0
                        },
                        -2.0,
                    );
                    self.audio.play(SoundId::PlayerHit);
                }
            }
            for npc in &mut self.entities.npcs {
                if npc.active
                    && !npc.friendly
                    && !npc.dont_take_damage
                    && npc.invulnerable_ticks == 0
                    && area.intersects(&npc.body.aabb())
                {
                    let damage = CombatSolver::calculate_damage(
                        npc_damage,
                        npc.defense,
                        GameDifficulty::Classic,
                        false,
                    );
                    npc.take_damage(
                        damage,
                        Vec2::new(
                            if npc.body.center().x < center.x {
                                -5.0
                            } else {
                                5.0
                            },
                            -2.0,
                        ) * (1.0 - npc.knockback_resist).clamp(0.0, 1.0),
                    );
                    npc.apply_on_fire(300 + (roll % 301) as u32);
                }
            }
            if roll.is_multiple_of(16) {
                self.entities.spawn_dropped_item(
                    Item::new(ItemId::METEORITE, 2 + ((roll >> 16) % 5) as i32),
                    WorldPos(center),
                    Vec2::new(0.0, -2.0),
                );
            }
        }
    }

    pub fn prepare_meteor_shower_capture(
        &mut self,
        impact: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(120, 150, Arc::new(WorldMap::new(320, 220)));
        self.world_header.max_tiles_x = 320;
        self.world_header.max_tiles_y = 220;
        self.world_header.surface_layer = 160.0;
        self.world_header.downed_boss_2 = true;
        self.world_header.skyblock_world = true;
        self.is_daytime = false;
        self.world_header.is_day = false;
        self.world_header.game_time = 16200.0;
        self.player.hp = 400;
        self.player.max_hp = 400;
        self.player.inventory = Inventory::new();
        for x in 70..=170 {
            for y in 150..155 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        self.player.body.position = WorldPos::new(120.0 * 16.0, 150.0 * 16.0 - 42.0);
        if impact {
            let id = self.spawn_meteor_shard(self.player.body.position, Vec2::ZERO);
            self.entities
                .projectiles
                .iter_mut()
                .find(|p| p.id == id)
                .unwrap()
                .lifetime_ticks = 1;
            self.update_meteor_shower(1);
            if self.player.hp != 300
                || !self
                    .player
                    .has_debuff(terraria_player::buffs::Debuff::OnFire)
            {
                return Err("Meteor impact did not apply ordinary damage/fire".into());
            }
            self.entities.status(
                "Meteor impact: 4x4 damage area, knockback and On Fire! (scripted unsaved impact)",
            );
        } else {
            self.player.inventory.armor = [
                Item::new(ItemId::METEOR_HELMET, 1),
                Item::new(ItemId::METEOR_SUIT, 1),
                Item::new(ItemId::METEOR_LEGGINGS, 1),
            ];
            self.world_header.spawn_meteor = true;
            if self.try_land_meteor(421)
                || self.meteor_shower.remaining == 0
                || self.last_meteor_impact.is_some()
            {
                return Err("Sparse world failed to replace crash with shower".into());
            }
            for tick in 1..=180 {
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
            }
            if self.player.hp != 400
                || self.respawn_count != 0
                || !self
                    .entities
                    .projectiles
                    .iter()
                    .any(|p| p.active && p.proj_type.0 == 1078)
            {
                return Err("Meteor shower emission/armor fixture failed".into());
            }
            self.entities.status("Meteor shower: sparse-world fallback, falling ore and functional Meteor armor immunity (unsaved fixture)");
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(0.0, -80.0));
        camera.set_zoom(1.5);
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npc_fire_extinguishes_in_water_honey_and_shimmer_without_changing_its_life() {
        for liquid in [
            terraria_core::types::LiquidType::Water,
            terraria_core::types::LiquidType::Honey,
            terraria_core::types::LiquidType::Shimmer,
        ] {
            let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
            let id = state.entities.spawn_skeleton(WorldPos::new(1000.0, 1000.0));
            let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            npc.apply_on_fire(600);
            npc.on_fire_damage_count = 14;
            let hp = npc.hp;
            let mut tile = Tile::EMPTY;
            tile.set_liquid(liquid, 255);
            state.world.set_tile(TilePos::new(62, 62), tile);
            state.update_meteor_shower(1);
            let npc = state.entities.npcs.iter().find(|n| n.id == id).unwrap();
            assert_eq!(
                (npc.on_fire_ticks, npc.on_fire_damage_count, npc.hp),
                (0, 0, hp)
            );
        }
    }

    #[test]
    fn saved_journey_freeze_pauses_clock_and_emissions_but_existing_shards_still_move() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
        state.world_header.game_mode = 3;
        state
            .world_header
            .preserved_sections
            .insert(9, vec![1, 0, 0, 1, 0]);
        state
            .world_header
            .set_journey_difficulty_factor(1.0)
            .unwrap();
        state.start_meteor_shower(5);
        let remaining = state.meteor_shower.remaining;
        let time = state.world_header.game_time;
        let id = state.spawn_meteor_shard(WorldPos::new(1200.0, 800.0), Vec2::new(1.0, 12.0));
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert_eq!(state.world_header.game_time, time);
        assert_eq!(state.meteor_shower.remaining, remaining);
        let shard = state
            .entities
            .projectiles
            .iter()
            .find(|p| p.id == id)
            .unwrap();
        assert_eq!(shard.lifetime_ticks, 3599);
        assert!(shard.body.position.y() > 800.0);
        state.world_header.preserved_sections.get_mut(&9).unwrap()[3] = 0;
        state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert_eq!(state.world_header.game_time, time + 1.0);
        assert_eq!(state.meteor_shower.remaining, remaining - 1);
        state.meteor_shower.fast_forwarding = true;
        state.tick(3, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert_eq!(state.meteor_shower.remaining, 0);
    }

    #[test]
    fn failed_crash_shower_chance_is_one_third_and_starting_twice_does_not_duplicate_it() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
        let mut started = 0;
        for seed in 0..600 {
            state.meteor_shower = MeteorShowerState::default();
            state.entities.status_messages.clear();
            state.world_header.spawn_meteor = true;
            state.maybe_start_meteor_shower(seed);
            if state.meteor_shower.remaining > 0 {
                started += 1;
                assert!((2600..=3000).contains(&state.meteor_shower.remaining));
                assert!(!state.world_header.spawn_meteor);
                let remaining = state.meteor_shower.remaining;
                state.start_meteor_shower(seed + 1);
                assert_eq!(state.meteor_shower.remaining, remaining);
                assert_eq!(state.entities.status_messages.len(), 1);
            }
        }
        assert!((170..=230).contains(&started));
        state.meteor_shower = MeteorShowerState::default();
        state.world_header.skyblock_world = false;
        assert!(!state.try_land_meteor(1));
        assert_eq!(
            state.meteor_shower.remaining, 0,
            "The evil-boss gate still applies"
        );
        state.world_header.downed_boss_2 = true;
        assert!(!state.try_land_meteor(1));
        assert!(
            state.meteor_shower.remaining > 0,
            "In 1.4.5.0 the sparse-world rule also applies without the seed flag"
        );
    }

    #[test]
    fn shower_scheduler_is_finite_freeze_preserves_budget_and_fast_forward_cancels() {
        let mut schedule = MeteorShowerState {
            remaining: 2800,
            seed: 7,
            ..Default::default()
        };
        assert!(schedule.next_seed(true).is_none());
        assert_eq!(schedule.remaining, 2800);
        let mut count = 0;
        while schedule.next_seed(false).is_some() {
            count += 1;
        }
        assert_eq!(count, 2800);
        schedule.remaining = 100;
        schedule.fast_forwarding = true;
        assert!(schedule.next_seed(false).is_none());
        assert_eq!(schedule.remaining, 0);
    }

    #[test]
    fn meteor_shower_and_impact_captures_use_real_tick_and_player_damage_paths() {
        let mut state = EngineState::with_world(120, 150, Arc::new(WorldMap::new(320, 220)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for impact in [false, true] {
            state
                .prepare_meteor_shower_capture(impact, &mut camera)
                .unwrap();
        }
    }

    #[test]
    fn meteor_impact_difficulty_armor_area_npc_fire_and_drop_resolution_are_one_time() {
        for (mode, damage, npc_damage) in [(0, 100, 50), (1, 160, 40), (2, 210, 35)] {
            for armor in [0, 1, 2] {
                let mut state = EngineState::with_world(60, 60, Arc::new(WorldMap::new(160, 160)));
                state.world_header.game_mode = mode;
                state.player.inventory = Inventory::new();
                state.player.hp = 400;
                state.player.max_hp = 400;
                if armor != 0 {
                    let set = [
                        Item::new(ItemId::METEOR_HELMET, 1),
                        Item::new(ItemId::METEOR_SUIT, 1),
                        Item::new(ItemId::METEOR_LEGGINGS, 1),
                    ];
                    if armor == 1 {
                        state.player.inventory.armor = set;
                    } else {
                        state.player.inventory.vanity_armor = set;
                    }
                }
                let center = state.player.center();
                let id = state
                    .entities
                    .spawn_skeleton(WorldPos(center + Vec2::new(20.0, 0.0)));
                let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
                npc.hp = 1000;
                npc.max_hp = 1000;
                npc.defense = 0;
                let shard = state.spawn_meteor_shard(WorldPos(center), Vec2::ZERO);
                state
                    .entities
                    .projectiles
                    .last_mut()
                    .unwrap()
                    .lifetime_ticks = 1;
                state.update_meteor_shower(3);
                assert_eq!(state.player.hp, if armor == 1 { 400 } else { 400 - damage });
                let npc = state.entities.npcs.iter().find(|n| n.id == id).unwrap();
                assert_eq!(npc.hp, 1000 - npc_damage);
                assert!((300..=600).contains(&npc.on_fire_ticks));
                assert!(
                    !state
                        .entities
                        .projectiles
                        .iter()
                        .find(|p| p.id == shard)
                        .unwrap()
                        .active
                );
                let hp = state.player.hp;
                let npc_hp = npc.hp;
                let loot = state.entities.items.len();
                state.update_meteor_shower(4);
                assert_eq!(
                    (
                        state.player.hp,
                        state.entities.npcs[0].hp,
                        state.entities.items.len()
                    ),
                    (hp, npc_hp, loot)
                );
            }
        }
    }

    #[test]
    fn meteor_shards_use_target_version_lifetime_and_drop_two_to_six_ore_once() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
        for _ in 0..1000 {
            state.spawn_meteor_shard(WorldPos::new(2000.0, 2000.0), Vec2::ZERO);
            assert_eq!(
                state.entities.projectiles.last().unwrap().lifetime_ticks,
                3600
            );
            state
                .entities
                .projectiles
                .last_mut()
                .unwrap()
                .lifetime_ticks = 1;
        }
        state.update_meteor_shower(73);
        assert!((40..=85).contains(&state.entities.items.len()));
        assert!(state
            .entities
            .items
            .iter()
            .all(|i| i.item.id == ItemId::METEORITE && (2..=6).contains(&i.item.stack)));
        let count = state.entities.items.len();
        state.update_meteor_shower(74);
        assert_eq!(state.entities.items.len(), count);
    }

    #[test]
    fn meteor_shard_respects_knockback_resist_and_npc_invulnerability() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
        state.player.inventory.armor = [
            Item::new(ItemId::METEOR_HELMET, 1),
            Item::new(ItemId::METEOR_SUIT, 1),
            Item::new(ItemId::METEOR_LEGGINGS, 1),
        ];
        let center = state.player.center();
        let norm_id = state
            .entities
            .spawn_skeleton(WorldPos(center + Vec2::new(20.0, 0.0)));
        let immune_id = state
            .entities
            .spawn_skeleton(WorldPos(center + Vec2::new(-20.0, 0.0)));
        for n in &mut state.entities.npcs {
            n.hp = 500;
            n.max_hp = 500;
            n.defense = 0;
            n.knockback_resist = if n.id == immune_id { 1.0 } else { 0.0 };
        }
        let shard1 = state.spawn_meteor_shard(WorldPos(center), Vec2::ZERO);
        state
            .entities
            .projectiles
            .iter_mut()
            .find(|p| p.id == shard1)
            .unwrap()
            .lifetime_ticks = 1;
        state.update_meteor_shower(1);
        let norm = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == norm_id)
            .unwrap();
        let kb_immune = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == immune_id)
            .unwrap();
        assert_eq!(norm.hp, 450);
        assert_eq!(norm.body.velocity, Vec2::new(5.0, -2.0));
        assert_eq!(norm.invulnerable_ticks, 12);
        assert_eq!(kb_immune.hp, 450);
        assert_eq!(kb_immune.body.velocity, Vec2::ZERO);

        // Second shard during invulnerability ticks must not deal additional damage.
        let shard2 = state.spawn_meteor_shard(WorldPos(center), Vec2::ZERO);
        state
            .entities
            .projectiles
            .iter_mut()
            .find(|p| p.id == shard2)
            .unwrap()
            .lifetime_ticks = 1;
        state.update_meteor_shower(2);
        let norm = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == norm_id)
            .unwrap();
        assert_eq!(norm.hp, 450);
    }

    #[test]
    fn meteor_shower_cancels_at_dawn_and_skips_emission_underground() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
        state.world_header.surface_layer = 50.0;
        state.is_daytime = false;
        state.world_header.is_day = false;
        state.world_header.game_time = 32398.0;
        state.start_meteor_shower(9);
        assert!(state.meteor_shower.remaining > 0);

        // Underground player suppresses falling shard emission without cancelling the shower.
        state.player.body.position = WorldPos::new(320.0, 60.0 * 16.0);
        state.update_meteor_shower(1);
        assert!(state
            .entities
            .projectiles
            .iter()
            .all(|p| p.proj_type.0 != 1078));
        assert!(state.meteor_shower.remaining > 0);

        // Surface player emits a shard, then dawn transition cancels the active shower.
        state.player.body.position = WorldPos::new(320.0, 20.0 * 16.0);
        state.advance_world_events(2);
        assert!(!state.is_daytime);
        state.update_meteor_shower(2);
        assert!(state
            .entities
            .projectiles
            .iter()
            .any(|p| p.active && p.proj_type.0 == 1078));
        state.advance_world_events(3);
        assert!(state.is_daytime);
        assert_eq!(state.meteor_shower.remaining, 0);
    }

    #[test]
    fn meteor_shard_extinguishes_in_water_honey_and_shimmer_without_exploding() {
        for liquid in [
            terraria_core::types::LiquidType::Water,
            terraria_core::types::LiquidType::Honey,
            terraria_core::types::LiquidType::Shimmer,
        ] {
            let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 160)));
            state.player.hp = 400;
            state.player.max_hp = 400;
            let pos = state.player.body.position;
            let tile_pos = pos.to_tile_pos();
            let mut tile = Tile::EMPTY;
            tile.set_liquid(liquid, 255);
            state.world.set_tile(tile_pos, tile);
            let shard = state.spawn_meteor_shard(pos, Vec2::ZERO);
            state.update_meteor_shower(1);
            assert!(
                !state
                    .entities
                    .projectiles
                    .iter()
                    .find(|p| p.id == shard)
                    .unwrap()
                    .active
            );
            assert_eq!(state.player.hp, 400);
            assert!(!state
                .player
                .has_debuff(terraria_player::buffs::Debuff::OnFire));
        }
    }
}
