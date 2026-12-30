use super::*;

#[test]
fn vile_spit_is_consumed_by_player_contact_without_awarding_enemy_loot() {
    let mut state = EngineState::with_world(10, 10, Arc::new(WorldMap::new(160, 160)));
    state
        .entities
        .spawn_evil_enemy(NpcId(666), state.player.body.position);
    let before = state.player.hp;
    let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
    state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert!(state.player.hp < before);
    assert!(state.entities.npcs.is_empty());
    assert!(state.entities.items.is_empty());
    assert!(!state.world_header.downed_boss_2);
}

#[test]
fn burger_mouse_and_quick_buff_inputs_consume_once_and_native_icon_cancels_it() {
    let mut state = EngineState::with_world(10, 10, Arc::new(WorldMap::new(160, 160)));
    state.player.inventory.slots[0] = Item::new(ItemId::BURGER, 5);
    state.player.inventory.select_slot(0);
    let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
    for (tick, left) in [(1, true), (2, false)] {
        state.player.food = None;
        let mut input = InputState {
            mouse_left: left,
            mouse_right: !left,
            cursor_screen_pos: Vec2::new(1000.0, 450.0),
            ..Default::default()
        };
        state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.player.food_tier(), 3);
        assert_eq!(
            state.player.inventory.count_item(ItemId::BURGER),
            5 - tick as i32
        );
    }
    state.player.food = None;
    let mut input = InputState {
        quick_buff_requested: true,
        ..Default::default()
    };
    state.tick(3, &PlayerInput::idle(), &mut input, &camera);
    assert!(!input.quick_buff_requested);
    assert_eq!(state.player.inventory.count_item(ItemId::BURGER), 2);
    input.quick_buff_requested = true;
    state.tick(4, &PlayerInput::idle(), &mut input, &camera);
    assert_eq!(state.player.inventory.count_item(ItemId::BURGER), 2);
    let mut input = InputState {
        mouse_right: true,
        cursor_screen_pos: Vec2::new(25.0, 80.0),
        ..Default::default()
    };
    state.tick(5, &PlayerInput::idle(), &mut input, &camera);
    assert_eq!(state.player.food_tier(), 0);
    assert_eq!(state.player.inventory.count_item(ItemId::BURGER), 2);
}

#[test]
fn tentacle_spike_embeds_only_on_the_first_hit_of_each_swing() {
    let mut state = EngineState::with_world(10, 10, Arc::new(WorldMap::new(160, 160)));
    state.player.inventory.slots[0] = Item::new(ItemId::TENTACLE_SPIKE, 1);
    state.player.inventory.select_slot(0);
    state.player.immune_time_ticks = 1000;
    for _ in 0..2 {
        state
            .entities
            .spawn_evil_enemy(NpcId::EATER_OF_SOULS, state.player.body.position);
        let npc = state.entities.npcs.last_mut().unwrap();
        npc.hp = 1000;
        npc.max_hp = 1000;
        npc.knockback_resist = 0.0;
    }
    let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
    let mut input = InputState {
        mouse_left: true,
        cursor_screen_pos: Vec2::new(1200.0, 450.0),
        ..Default::default()
    };
    for tick in 1..=35 {
        let pos = state.player.body.position;
        for npc in &mut state.entities.npcs {
            npc.body.position = WorldPos(pos.0 + Vec2::new(25.0, 0.0));
        }
        state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        let stacks = state
            .entities
            .npcs
            .iter()
            .flat_map(|n| n.tentacle_spikes)
            .filter(|t| *t > 0)
            .count();
        if tick <= 21 {
            assert_eq!(
                stacks, 1,
                "Tick {tick}: only one target/hit may embed per swing"
            );
        }
    }
    assert_eq!(
        state
            .entities
            .npcs
            .iter()
            .flat_map(|n| n.tentacle_spikes)
            .filter(|t| *t > 0)
            .count(),
        2
    );
}

#[test]
fn dot_boss_deaths_survive_entity_cleanup_and_award_progression_once() {
    let mut state = EngineState::with_world(10, 10, Arc::new(WorldMap::new(160, 160)));
    state
        .entities
        .spawn_brain_of_cthulhu(WorldPos::new(800.0, 800.0));
    state
        .entities
        .npcs
        .retain(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU);
    let brain = &mut state.entities.npcs[0];
    brain.hp = 1;
    brain.dont_take_damage = false;
    brain.ai_state[0] = 1.0;
    brain.tentacle_spikes[0] = 20;
    brain.tentacle_dot_count = 114;
    let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
    state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert!(state
        .entities
        .npcs
        .iter()
        .any(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU && n.hp == 0));
    state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert!(state.world_header.downed_boss_2);
    assert_eq!(
        state
            .entities
            .items
            .iter()
            .filter(|d| d.item.id == ItemId::CRIMTANE_ORE)
            .count(),
        1
    );
    let count = state.entities.items.len();
    state.tick(3, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert_eq!(state.entities.items.len(), count);
}

#[test]
fn independent_bullets_hit_during_piercing_immunity_without_refreshing_it() {
    let mut state = EngineState::with_world(10, 10, Arc::new(WorldMap::new(100, 100)));
    let pos = WorldPos::new(600.0, 600.0);
    state.entities.spawn_evil_enemy(NpcId::EATER_OF_SOULS, pos);
    state.entities.npcs[0].hp = 1000;
    state.entities.npcs[0].max_hp = 1000;
    state.entities.npcs[0].invulnerable_ticks = 12;
    for _ in 0..2 {
        state.entities.spawn_bullet(pos, Vec2::ZERO, 20);
    }
    let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
    state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert_eq!(
        state.entities.projectiles.len(),
        0,
        "Both single-hit bullets must be consumed by hits, even inside existing immunity"
    );
    assert!(state.entities.npcs[0].hp < 1000);
    assert_eq!(
        state.entities.npcs[0].invulnerable_ticks, 11,
        "Bullets must preserve the previous timer rather than adding their own immunity"
    );
    let pos = state.entities.npcs[0].body.position;
    let hp = state.entities.npcs[0].hp;
    state.entities.spawn_bullet(pos, Vec2::ZERO, 20);
    state.tick(2, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert!(state.entities.npcs[0].hp < hp);
    assert_eq!(state.entities.projectiles.len(), 0);
    state.entities.npcs[0].invulnerable_ticks = 0;
    let pos = state.entities.npcs[0].body.position;
    state.entities.spawn_bullet(pos, Vec2::ZERO, 20);
    state.tick(3, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert_eq!(
        state.entities.npcs[0].invulnerable_ticks, 0,
        "A single hit cannot start piercing immunity"
    );
}

#[test]
fn piercing_projectiles_still_respect_existing_immunity() {
    let mut state = EngineState::with_world(10, 10, Arc::new(WorldMap::new(100, 100)));
    let pos = WorldPos::new(600.0, 600.0);
    state.entities.spawn_evil_enemy(NpcId::EATER_OF_SOULS, pos);
    state.entities.npcs[0].invulnerable_ticks = 12;
    let hp = state.entities.npcs[0].hp;
    state
        .entities
        .spawn_shuriken(EntityId(0), pos, Vec2::ZERO, 20, 2.0);
    let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
    state.tick(1, &PlayerInput::idle(), &mut InputState::default(), &camera);
    assert_eq!(state.entities.npcs[0].hp, hp);
    assert_eq!(state.entities.projectiles.len(), 1);
    assert_eq!(state.entities.projectiles[0].penetrations, 4);
}
