//! Native attack-sheet verification from supplied boss AI phases, not combat trials.
use super::*;

impl EngineState {
    pub fn prepare_m11_attack_capture(
        &mut self,
        scene: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_event_arena(camera);
        camera.set_zoom(1.5);
        self.world_header.surface_layer = 80.0;
        self.entities.world_surface = 80.0;
        let position = self.player.body.position.0 + Vec2::new(280.0, -90.0);
        let (owner, kind) = if scene == 0 {
            let owner = self.entities.spawn_queen_bee(WorldPos(position));
            let queen = self
                .entities
                .npcs
                .iter_mut()
                .find(|n| n.id == owner)
                .unwrap();
            queen.ai_state[0] = 1.0;
            queen.ai_state[1] = 34.0;
            (owner, 719)
        } else {
            let owner = self
                .entities
                .spawn_deerclops(WorldPos::new(position.x, 1920.0 - 110.0));
            let deer = self
                .entities
                .npcs
                .iter_mut()
                .find(|n| n.id == owner)
                .unwrap();
            deer.body.on_ground = true;
            deer.ai_state[0] = f32::from(scene - 1);
            deer.ai_state[1] = 149.0;
            (
                owner,
                match scene {
                    1 => 961,
                    2 => 962,
                    3 => 965,
                    _ => return Err("Unknown attack scene".into()),
                },
            )
        };
        for tick in 1..=match scene {
            0 => 24,
            1 => 28,
            2 => 24,
            3 => 1,
            _ => 6,
        } {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        if !self
            .entities
            .projectiles
            .iter()
            .any(|p| p.active && p.owner_id == owner && p.proj_type.0 == kind)
            || self.player.hp <= 0
        {
            return Err(format!(
                "Attack {kind} not emitted by the supplied live AI phase"
            ));
        }
        if scene == 1 {
            for spike in self
                .entities
                .projectiles
                .iter()
                .filter(|p| p.proj_type.0 == 961)
            {
                if spike.body.velocity != Vec2::ZERO
                    || (spike.body.position.y() + spike.body.size.y - 1920.0).abs() > 0.01
                    || spike.body.size.y > 128.0
                    || (spike.rotation - std::f32::consts::FRAC_PI_2).abs() > 0.001
                {
                    return Err(
                        "Ice wave moved away from its ground anchor or lost its upright frame"
                            .into(),
                    );
                }
            }
        }
        self.entities.status_messages.clear();
        self.entities.status(format!("Attack {kind}: emitted by supplied boss AI phase through ordinary ticks; native sheet/damage fixture (unsaved; not a combat victory)"));
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_player::buffs::Debuff;

    #[test]
    fn grounded_ice_survives_player_contact_and_expires_through_normal_ticks() {
        let mut s = EngineState::with_world(200, 120, Arc::new(WorldMap::new(400, 180)));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        s.prepare_event_arena(&mut c);
        let mut p = terraria_entities::m11_projectiles::new_boss_projectile(
            EntityId(77), EntityId(88), terraria_core::prelude::ProjectileId(961),
            s.player.body.position, Vec2::ZERO, 0).unwrap();
        p.set_deer_ice_spike(Vec2::new(s.player.center().x, 1920.0), 1);
        assert!(!p.damage_is_active());
        for _ in 0..20 { p.step(&s.world, &s.tile_registry); }
        s.entities.projectiles.push(p);
        s.tick(1, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert!(s.player.hp < 200 && s.player.has_debuff(Debuff::Frozen));
        assert!(s.entities.projectiles.iter().any(|p| p.id == EntityId(77) && p.active));
        for tick in 2..=40 { s.tick(tick, &PlayerInput::idle(), &mut InputState::default(), &c); }
        assert!(!s.entities.projectiles.iter().any(|p| p.id == EntityId(77)));
    }

    #[test]
    fn actual_hostile_hits_apply_poison_and_freeze_and_frozen_players_cannot_use_summons() {
        for (kind, effect) in [(719, Debuff::Poisoned), (961, Debuff::Frozen)] {
            let mut s = EngineState::with_world(200, 120, Arc::new(WorldMap::new(400, 180)));
            let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
            s.prepare_event_arena(&mut c);
            s.world_header.game_mode = 1;
            let p = terraria_entities::m11_projectiles::new_boss_projectile(
                EntityId(77),
                EntityId(88),
                terraria_core::prelude::ProjectileId(kind),
                s.player.body.position,
                Vec2::ZERO,
                1,
            )
            .unwrap();
            s.entities.projectiles.push(p);
            s.tick(1, &PlayerInput::idle(), &mut InputState::default(), &c);
            assert!(s.player.hp < 200);
            assert!(s.player.has_debuff(effect));
            if kind == 961 {
                s.player.inventory.slots[0] = Item::new(ItemId(560), 2);
                s.player.inventory.slots[1] = Item::new(ItemId(28), 1);
                let mut input = InputState {
                    quick_heal_requested: true,
                    mouse_left: true,
                    ..Default::default()
                };
                s.tick(2, &PlayerInput::idle(), &mut input, &c);
                assert_eq!(s.player.inventory.count_item(ItemId(560)), 2);
                assert!(!s.entities.npcs.iter().any(|n| n.boss));
                assert!(!s.try_use_m11_boss_summon(ItemId(560)));
                assert_eq!(s.player.inventory.count_item(ItemId(28)), 1);
                s.player.inventory_open = true;
                input.mouse_left = false;
                s.tick(3, &PlayerInput::idle(), &mut input, &c);
                input.mouse_left = true;
                input.cursor_screen_pos = Vec2::new(25.0, 87.0);
                s.tick(4, &PlayerInput::idle(), &mut input, &c);
                assert_eq!(
                    (s.player.cursor_item.id, s.player.cursor_item.stack),
                    (ItemId(560), 2)
                );
            }
        }
    }

    #[test]
    fn all_attack_visual_fixtures_emit_real_hostile_projectiles() {
        let mut s = EngineState::with_world(200, 120, Arc::new(WorldMap::new(400, 180)));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        for scene in 0..=3 {
            s.prepare_m11_attack_capture(scene, &mut c).unwrap();
        }
    }
}
