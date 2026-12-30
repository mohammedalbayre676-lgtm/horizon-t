use super::*;
use multiplayer_persistence::KNOCKOUT_TICKS;

impl EngineState {
    pub(super) fn begin_local_knockout(&mut self, input: &mut InputState) {
        if self.player.hp > 0 || self.local_respawn_ticks > 0 {
            return;
        }
        self.player.hp = 0;
        self.local_respawn_ticks = KNOCKOUT_TICKS;
        self.player.body.velocity = Vec2::ZERO;
        self.player.item_animation_ticks = 0;
        self.melee_swing_item = None;
        self.fishing_cast = None;
        self.entities.retract_hooks(EntityId(0));
        self.player.is_grappled = false;
        self.sync_open_chest_to_state();
        self.open_chest_idx = None;
        self.active_dialogue_npc = None;
        self.show_shop = false;
        self.show_reforge = false;
        self.housing_query_mode = false;
        self.housing_feedback = None;
        self.housing_query_tile = None;
        self.housing_query_suitable = false;
        self.player.inventory_open = false;
        self.player.inventory_selection = None;
        *input = InputState {
            cursor_screen_pos: input.cursor_screen_pos,
            ..InputState::default()
        };
        self.audio.play(SoundId::PlayerKilled);
        // When all players are knocked out during Moon Lord, retreat Moon Lord cleanly
        // (leaving `hp > 0` so no false death-loot or `downed_moonlord` victory triggers),
        // restoring the normal Dungeon Cultist retry route upon respawn.
        if !self.remote_players.values().any(|p| p.hp > 0) {
            let mut retreated = false;
            for npc in &mut self.entities.npcs {
                if npc.active && matches!(npc.npc_type.0, 396..=399) {
                    npc.active = false;
                    if npc.hp <= 0 {
                        npc.hp = 1;
                    }
                    retreated = true;
                }
            }
            if retreated {
                self.entities.status("Moon Lord has departed...");
                tracing::info!("Moon Lord retreated after player knockout");
            }
        }
    }

    pub(super) fn tick_local_recovery(&mut self, input: &mut InputState) {
        if self.player.hp > 0 {
            self.local_respawn_ticks = 0;
            return;
        }
        if self.local_respawn_ticks == 0 {
            self.begin_local_knockout(input);
            return;
        }
        self.local_respawn_ticks -= 1;
        if self.local_respawn_ticks == 0 {
            let respawn_pos = self.effective_spawn_pos();
            self.player.reset_for_respawn(respawn_pos);
            PlayerController::reset_locomotion_state(&self.player);
            self.place_player_at_spawn();
            self.hermes_run_ticks = 0;
            self.double_jump_available = true;
        }
    }

    pub(super) fn respawn_time_for_hud(&self) -> Option<u16> {
        (self.net_client.is_none() && self.local_respawn_ticks > 0)
            .then_some(self.local_respawn_ticks)
    }

    fn recovery_fixture() -> Self {
        let mut state = Self::with_world(16, 36, WorldMap::new(96, 64));
        state.player.inventory = Inventory::new();
        state.player.inventory.slots[0] = Item::new(ItemId::STONE_BLOCK, 6);
        state.world_header.surface_layer = 36.0;
        state.world_header.rock_layer = 52.0;
        state.world_header.spawn_tile = TilePos::new(16, 36);
        let mut floor = Tile::EMPTY;
        floor.tile_id = 1;
        floor.set_active(true);
        for x in 0..96 {
            for y in 36..64 {
                state.world.set_tile(TilePos::new(x, y), floor);
            }
        }
        let mut lava = Tile::EMPTY;
        lava.set_liquid(terraria_core::types::LiquidType::Lava, 255);
        for x in 32..41 {
            state.world.set_tile(TilePos::new(x, 35), lava);
        }
        state.spawn_pos = WorldPos::new(16.0 * TILE_SIZE, 36.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.player.body.position =
            WorldPos::new(35.0 * TILE_SIZE, 36.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.player.fall_start_y = state.player.body.position.y();
        state.player.hp = 20;
        state
    }

    pub(super) fn prepare_recovery_capture(
        &mut self,
        camera: &mut Camera2D,
        recovered: bool,
    ) -> Result<(), String> {
        *self = Self::recovery_fixture();
        let frames = if recovered {
            u64::from(KNOCKOUT_TICKS) + 1
        } else {
            1
        };
        let mut input = InputState::default();
        for tick in 1..=frames {
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
        }
        if recovered {
            if self.player.hp != self.player.max_hp || self.local_respawn_ticks != 0 {
                return Err("Recovery capture failed to return the player to full health".into());
            }
            self.entities.status("Recovered at the spawn point");
        } else if self.player.hp != 0 || self.local_respawn_ticks != KNOCKOUT_TICKS {
            return Err("Recovery capture failed to enter the knockout state".into());
        }
        camera.position = WorldPos(self.player.center());
        camera.set_zoom(1.4);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_and_projectiles_share_defense_and_forty_ticks_of_immunity() {
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        for projectile in [false, true] {
            let mut state = EngineState::recovery_fixture();
            state.place_player_at_spawn();
            state.player.hp = 100;
            state.player.inventory.armor[0] = Item::new(ItemId::COPPER_HELMET, 1);
            assert!(state.player.effective_defense() > 0);
            state
                .player
                .apply_debuff(terraria_player::buffs::Debuff::Weak, 120);
            assert_eq!(state.player.effective_defense(), 0);
            state.player.health_regen_time = 300;
            if projectile {
                let mut shot = terraria_entities::prelude::Projectile::new(
                    EntityId(2),
                    terraria_core::ids::ProjectileId(0),
                    WorldPos(state.player.center()),
                    Vec2::ZERO,
                    20,
                );
                shot.owner_id = EntityId(1);
                state.entities.projectiles.push(shot);
            } else {
                let mut enemy = terraria_entities::npc::Npc::new(
                    EntityId(1),
                    NpcId(0),
                    state.spawn_pos,
                    Vec2::splat(20.0),
                );
                enemy.damage = 20;
                state.entities.npcs.push(enemy);
            }
            let mut input = InputState::default();
            state.tick(1, &PlayerInput::idle(), &mut input, &camera);
            assert_eq!(state.player.hp, 80);
            assert_eq!(state.player.health_regen_time, 0);
            state.entities.npcs.clear();
            for tick in 2..=41 {
                assert_eq!(state.player.immune_time_ticks, 42 - tick as u32);
                state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
            }
            assert_eq!(state.player.immune_time_ticks, 0);
            assert_eq!(state.player.hp, 80);
        }
    }

    #[test]
    fn fatal_hazard_waits_for_simulation_recovery_and_preserves_inventory() {
        let mut state = EngineState::recovery_fixture();
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input = InputState::default();
        let item = ItemId::WOOD;
        state.entities.spawn_dropped_item(
            Item::new(item, 1),
            WorldPos(state.player.center()),
            Vec2::ZERO,
        );
        state.player.inventory_open = true;
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.hp, 0);
        assert_eq!(state.respawn_time_for_hud(), Some(KNOCKOUT_TICKS));
        assert!(!state.player.inventory_open);
        let knockout_position = state.player.body.position;
        for tick in 2..=u64::from(KNOCKOUT_TICKS) {
            state.tick(
                tick,
                &PlayerInput {
                    move_axis: 1.0,
                    jump: true,
                    down: false,
                },
                &mut input,
                &camera,
            );
            assert_eq!(state.player.hp, 0);
            assert_eq!(state.player.body.position, knockout_position);
        }
        assert_eq!(state.respawn_time_for_hud(), Some(1));
        assert_eq!(state.player.inventory.count_item(item), 0);
        assert!(state.entities.items.iter().any(|drop| drop.item.id == item));
        state.tick(
            u64::from(KNOCKOUT_TICKS) + 1,
            &PlayerInput::idle(),
            &mut input,
            &camera,
        );
        assert_eq!(state.player.hp, state.player.max_hp);
        assert_eq!(state.player.body.position, state.spawn_pos);
        assert_eq!(state.player.inventory.count_item(ItemId::STONE_BLOCK), 6);
        assert_eq!(state.respawn_time_for_hud(), None);
        assert!(state.player.immune_time_ticks > 0);
    }

    #[test]
    fn contact_and_fall_damage_both_start_the_local_countdown() {
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        for contact in [false, true] {
            let mut state = EngineState::recovery_fixture();
            state.place_player_at_spawn();
            if contact {
                let mut enemy = terraria_entities::npc::Npc::new(
                    EntityId(1),
                    NpcId(0),
                    state.spawn_pos,
                    Vec2::splat(20.0),
                );
                enemy.damage = 80;
                state.entities.npcs.push(enemy);
            } else {
                state.player.body.position.0.y -= 2.0;
                state.player.body.velocity.y = 5.0;
                state.player.fall_start_y = 0.0;
            }
            state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
            assert_eq!(state.player.hp, 0);
            assert_eq!(state.respawn_time_for_hud(), Some(KNOCKOUT_TICKS));
        }
    }
}
