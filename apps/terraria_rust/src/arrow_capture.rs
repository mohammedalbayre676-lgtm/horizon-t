//! Unsaved arrow verification uses the same crafting and firing input as play.
use super::*;

impl EngineState {
    pub fn prepare_arrow_capture(
        &mut self,
        jester: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_evil_crafting_capture(false, camera)?;
        self.player.inventory = Inventory::new();
        self.player.inventory.slots[0] = Item::new(ItemId(39), 1);
        self.player.inventory.slots[1] = Item::new(ItemId(if jester { 75 } else { 8 }), 1);
        self.player.inventory.ammo[0] = Item::new(ItemId(40), 10);
        self.tick(2, &PlayerInput::idle(), &mut InputState::default(), camera);
        let expected = ItemId(if jester { 51 } else { 41 });
        let view = self.crafting_view();
        if view.rows.first().is_none_or(|r| r.item != expected) {
            return Err("Arrow UI selected a different recipe".into());
        }
        self.tick(
            3,
            &PlayerInput::idle(),
            &mut InputState {
                show_crafting: true,
                mouse_left: true,
                cursor_screen_pos: Vec2::new(50.0, 105.0),
                ..Default::default()
            },
            camera,
        );
        if self.player.inventory.count_item(expected) != 10
            || self.player.inventory.count_item(ItemId(40)) != 0
            || self
                .player
                .inventory
                .count_item(ItemId(if jester { 75 } else { 8 }))
                != 0
        {
            return Err("Arrow crafting failed to consume the real ingredients".into());
        }
        self.tick(4, &PlayerInput::idle(), &mut InputState::default(), camera);
        self.tick(
            5,
            &PlayerInput::idle(),
            &mut InputState {
                mouse_left: true,
                cursor_screen_pos: camera
                    .world_to_screen(WorldPos(self.player.center() + Vec2::new(200.0, -20.0))),
                ..Default::default()
            },
            camera,
        );
        for tick in 6..=14 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        if self.player.inventory.count_item(expected) != 9
            || !self
                .entities
                .projectiles
                .iter()
                .any(|p| p.active && p.proj_type.0 == if jester { 5 } else { 2 })
        {
            return Err("Crafted arrow did not survive ordinary bow firing".into());
        }
        self.entities.status_messages.clear();
        self.entities.status(if jester {"Jester's Arrows: UI crafted, real bow/ammo, two movement updates and native enchanted trail (unsaved fixture)"} else {"Flaming Arrows: UI crafted, real bow/ammo and native fire trail (unsaved fixture)"});
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::ids::ProjectileId;

    #[test]
    fn special_arrows_craft_through_ui_and_fire_through_normal_input() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for jester in [false, true] {
            state.prepare_arrow_capture(jester, &mut camera).unwrap();
        }
    }

    #[test]
    fn bow_consumes_the_selected_ammo_slot_before_identical_inventory_stacks() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(100, 100)));
        state.player.inventory = Inventory::new();
        state.player.inventory.slots[0] = Item::new(ItemId(39), 1);
        state.player.inventory.slots[1] = Item::new(ItemId(41), 20);
        state.player.inventory.ammo[1] = Item::new(ItemId(41), 1);
        assert!(state.fire_wooden_bow(WorldPos::new(600.0, 320.0), 1));
        assert!(state.player.inventory.ammo[1].is_empty());
        assert_eq!(state.player.inventory.slots[1].stack, 20);
        assert_eq!(state.entities.projectiles.last().unwrap().proj_type.0, 2);
        state.player.inventory.ammo[2] = Item::new(ItemId(51), 2);
        assert!(state.fire_wooden_bow(WorldPos::new(600.0, 320.0), 2));
        let shot = state.entities.projectiles.last().unwrap();
        assert_eq!(shot.proj_type.0, 5);
        assert_eq!(shot.damage, 14);
        assert!((shot.body.velocity.length() - 6.6).abs() < 0.001);
        assert_eq!(state.player.inventory.ammo[2].stack, 1);
        assert_eq!(state.player.inventory.slots[1].stack, 20);
    }

    #[test]
    fn jester_arrow_pierces_many_targets_with_ten_percent_falloff_and_shared_immunity() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 120)));
        let pos = WorldPos::new(1400.0, 800.0);
        let mut targets = Vec::new();
        for _ in 0..6 {
            let id = state.entities.spawn_skeleton(pos);
            let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            npc.hp = 1000;
            npc.max_hp = 1000;
            npc.defense = 0;
            targets.push(id);
        }
        let shot = state
            .entities
            .spawn_arrow(EntityId(0), pos, Vec2::ZERO, 100, 0.0);
        state
            .entities
            .projectiles
            .last_mut()
            .unwrap()
            .configure_arrow(ProjectileId(5));
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
        for (id, damage) in targets.iter().zip([100, 90, 81, 72, 64, 57]) {
            let npc = state.entities.npcs.iter().find(|n| n.id == *id).unwrap();
            let critical = state.player.roll_critical_hit(
                terraria_items::loot::mix_seed(
                    1u64.rotate_left(32) ^ u64::from(id.0) ^ u64::from(shot.0),
                ),
                false,
            );
            assert_eq!(
                npc.hp,
                1000 - CombatSolver::calculate_damage(damage, 0, GameDifficulty::Classic, critical)
            );
        }
        let health: Vec<_> = state.entities.npcs.iter().map(|n| n.hp).collect();
        state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
        assert_eq!(
            state.entities.npcs.iter().map(|n| n.hp).collect::<Vec<_>>(),
            health
        );
        let arrow = state
            .entities
            .projectiles
            .iter()
            .find(|p| p.id == shot)
            .unwrap();
        assert!(arrow.active);
        assert_eq!(arrow.penetrations, -1);
        assert_eq!(arrow.damage, 51);
    }

    #[test]
    fn flaming_arrow_can_inflict_three_seconds_of_fire_without_granting_piercing_immunity() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 120)));
        let pos = WorldPos::new(1400.0, 800.0);
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        let mut burns = 0;
        for tick in 1..=30 {
            state.entities.npcs.clear();
            let id = state.entities.spawn_skeleton(pos);
            let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            npc.hp = 1000;
            npc.max_hp = 1000;
            npc.invulnerable_ticks = 40;
            state
                .entities
                .spawn_arrow(EntityId(0), pos, Vec2::ZERO, 11, 0.0);
            state
                .entities
                .projectiles
                .last_mut()
                .unwrap()
                .configure_arrow(ProjectileId(2));
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
            let npc = state.entities.npcs.iter().find(|n| n.id == id).unwrap();
            assert!(npc.hp < 1000);
            assert_eq!(npc.invulnerable_ticks, 39);
            if npc.on_fire_ticks > 0 {
                // NPC timers advance at the end of the same application tick.
                assert_eq!(npc.on_fire_ticks, 179);
                burns += 1;
            }
        }
        assert!(burns > 0 && burns < 30);
    }

    #[test]
    fn a_submerged_arrow_hits_without_igniting_the_target() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(160, 120)));
        let pos = WorldPos::new(1400.0, 800.0);
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for tick in 1..=12 {
            state.entities.npcs.clear();
            let id = state.entities.spawn_skeleton(pos);
            let npc = state.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            npc.hp = 1000;
            npc.max_hp = 1000;
            let mut tile = Tile::EMPTY;
            tile.set_liquid(terraria_core::types::LiquidType::Water, 255);
            state.world.set_tile(pos.to_tile_pos(), tile);
            state
                .entities
                .spawn_arrow(EntityId(0), pos, Vec2::ZERO, 11, 0.0);
            state
                .entities
                .projectiles
                .last_mut()
                .unwrap()
                .configure_arrow(ProjectileId(2));
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
            let npc = state.entities.npcs.iter().find(|n| n.id == id).unwrap();
            assert!(npc.hp < 1000);
            assert_eq!(npc.on_fire_ticks, 0);
        }
    }
}
