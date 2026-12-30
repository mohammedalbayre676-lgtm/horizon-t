//! Pre-Hardmode event integration. Native header fields are authoritative;
//! the existing world event state machines operate on a snapshot each tick.
use super::slime_rain_save::RainProgress;
use super::*;
use terraria_world::events::{
    GoblinArmyKillResult, SlimeRainKillResult, WorldEventsManager, BLOOD_MOON_RISING_MSG,
    GOBLIN_ARRIVED_MSG, GOBLIN_DEFEATED_MSG, SLIME_RAIN_MAX_DURATION_TICKS,
    SLIME_RAIN_MIN_DURATION_TICKS, SLIME_RAIN_START_MSG, SLIME_RAIN_STOPPED_MSG,
};

#[derive(Default)]
pub struct EventProgress {
    pub slime_kills: i32,
    pub king_spawned: bool,
    pub slime_cooldown: f64,
    pub arrival_announced: bool,
    pointer_down: bool,
    right_down: bool,
}

impl EngineState {
    fn slime_rain_kill_target(&self) -> i32 {
        if self.world_header.downed_slime_king {
            terraria_world::events::SLIME_RAIN_REPEAT_KILL_TARGET
        } else {
            terraria_world::events::SLIME_RAIN_FIRST_KILL_TARGET
        }
    }

    pub(crate) fn slime_rain_progress(&self) -> RainProgress {
        if self.world_header.slime_rain_time > 0.0 {
            RainProgress {
                kills: self.event_progress.slime_kills,
                cooldown_ticks: 0.0,
            }
        } else {
            RainProgress {
                kills: 0,
                cooldown_ticks: self.event_progress.slime_cooldown,
            }
        }
    }

    pub fn restore_slime_rain_progress(&mut self, world: &std::path::Path) {
        match slime_rain_save::load(world, &self.world_header) {
            Ok(Some(progress)) => {
                self.event_progress.slime_kills = progress.kills;
                self.event_progress.slime_cooldown = progress.cooldown_ticks;
                if self.world_header.slime_rain_time > 0.0 {
                    self.entities.status(format!(
                        "Slime Rain resumed. {} of {} defeated.",
                        progress.kills,
                        self.slime_rain_kill_target(),
                    ));
                }
                tracing::info!(
                    kills = progress.kills,
                    cooldown_ticks = progress.cooldown_ticks,
                    "Restored Slime Rain progress"
                );
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "Could not restore Slime Rain progress"),
        }
    }

    pub(crate) fn event_snapshot(&self) -> WorldEventsManager {
        let h = &self.world_header;
        let mut events = WorldEventsManager::new();
        events.blood_moon.active = h.blood_moon;
        events.blood_moon.celebration_world = h.celebration_world;
        events.goblin_army.active = h.invasion_type != 0 && h.invasion_size > 0;
        events.goblin_army.invasion_size = h.invasion_size;
        events.goblin_army.invasion_size_start = h.invasion_size_start;
        events.goblin_army.invasion_delay = h.invasion_delay;
        events.goblin_army.invasion_x = h.invasion_x;
        events.goblin_army.downed_goblins = h.downed_goblins;
        events.goblin_army.hard_mode = h.hard_mode;
        events.slime_rain.active = h.slime_rain_time > 0.0;
        events.slime_rain.time_left = h.slime_rain_time;
        events.slime_rain.slime_kills = self.event_progress.slime_kills;
        events.slime_rain.king_slime_spawned = self.event_progress.king_spawned;
        events.slime_rain.cooldown_ticks = self.event_progress.slime_cooldown;
        events
    }

    pub(crate) fn store_events(&mut self, events: &WorldEventsManager) {
        let h = &mut self.world_header;
        h.blood_moon = events.blood_moon.active;
        h.slime_rain_time = events.slime_rain.time_left;
        self.event_progress.slime_kills = events.slime_rain.slime_kills;
        self.event_progress.king_spawned = events.slime_rain.king_slime_spawned;
        self.event_progress.slime_cooldown = events.slime_rain.cooldown_ticks;
        // Preserve other invasion types, including loaded future-milestone events.
        if matches!(h.invasion_type, 0 | 1) {
            let g = &events.goblin_army;
            h.invasion_type = i32::from(g.active);
            h.invasion_size = g.invasion_size;
            h.invasion_size_start = g.invasion_size_start;
            h.invasion_delay = g.invasion_delay;
            h.invasion_x = g.invasion_x;
            h.downed_goblins = g.downed_goblins;
        }
        self.sync_event_spawn_flags();
    }

    pub fn goblin_spawn_zone(&self) -> bool {
        let h = &self.world_header;
        if h.invasion_type != 1 || h.invasion_size <= 0 || self.player.hp <= 0 {
            return false;
        }
        let p = self.player.center() / 16.0;
        if f64::from(p.y) > h.surface_layer + 67.5 {
            return false;
        }
        (f64::from(p.x) - h.invasion_x).abs() <= 187.5
    }

    pub fn sync_event_spawn_flags(&mut self) {
        self.entities.blood_moon = self.world_header.blood_moon && !self.is_daytime;
        self.entities.goblin_army = self.goblin_spawn_zone();
        self.entities.downed_goblins = self.world_header.downed_goblins;
        self.entities.saved_goblin = self.world_header.saved_goblin;
    }

    pub fn advance_world_events(&mut self, tick: u64) {
        if self.journey_powers.freeze_time
            || (self.world_header.game_mode == 3
                && self.world_header.journey_time_frozen().unwrap_or(false))
        {
            self.sync_event_spawn_flags();
            return;
        }
        let was_daytime = self.is_daytime;
        let sleep_mult = if self.player.is_sleeping {
            f64::from(terraria_world::sandbox_mechanics::BED_SLEEP_TIME_SCALE)
        } else {
            1.0
        };
        let step_rate = f64::from(self.journey_powers.time_rate.clamp(1.0, 24.0)) * sleep_mult;
        self.world_header.game_time += step_rate;
        let period = if was_daytime { 54000.0 } else { 32400.0 };
        if self.world_header.game_time >= period {
            self.world_header.game_time = 0.0;
            self.is_daytime = !was_daytime;
            if self.is_daytime {
                self.world_header.moon_phase = (self.world_header.moon_phase + 1) % 8;
                self.reset_angler_quest_for_new_day();
            }
        }
        self.world_header.is_day = self.is_daytime;

        let mut events = self.event_snapshot();
        let world_roll = terraria_items::loot::mix_seed(tick ^ self.world_header.world_id as u64);
        if let Some(message) = events.handle_day_transition(
            self.is_daytime,
            was_daytime,
            self.player.max_hp,
            1,
            self.world_header.shadow_orb_smashed,
            self.world_header.moon_phase,
            self.world.width_tiles as f64,
            world_roll,
        ) {
            self.entities.status(message);
            if events.goblin_army.active {
                self.event_progress.arrival_announced = false;
            }
        }
        events.blood_moon.tick(self.is_daytime);
        if events.goblin_army.active && matches!(self.world_header.invasion_type, 0 | 1) {
            let arrived = events
                .goblin_army
                .update_position(f64::from(self.world_header.spawn_tile.x), 1.0);
            if arrived && !self.event_progress.arrival_announced {
                self.event_progress.arrival_announced = true;
                self.entities.status(GOBLIN_ARRIVED_MSG);
            }
        } else {
            self.event_progress.arrival_announced = false;
        }
        if events.slime_rain.tick(1.0) {
            self.entities.status(SLIME_RAIN_STOPPED_MSG);
        }
        if !was_daytime && self.is_daytime && self.player.hp > 0 && !events.goblin_army.active {
            let rain_roll = terraria_items::loot::mix_seed(world_roll ^ 0x534c_494d_455f_4441);
            let span = (SLIME_RAIN_MAX_DURATION_TICKS - SLIME_RAIN_MIN_DURATION_TICKS) as u64;
            let duration = SLIME_RAIN_MIN_DURATION_TICKS + ((rain_roll >> 16) % (span + 1)) as f64;
            if events.slime_rain.roll_day_trigger(
                rain_roll,
                true,
                self.player.max_hp,
                self.world_header.downed_slime_king,
                self.world_header.hard_mode,
                duration,
            ) {
                self.entities.status(SLIME_RAIN_START_MSG);
                tracing::info!(tick, duration, "Slime rain began at dawn");
            }
        }
        self.store_events(&events);
    }

    pub fn try_spawn_raining_slime(&mut self, tick: u64, surface: i32) -> bool {
        if self.world_header.slime_rain_time <= 0.0
            || self.player.hp <= 0
            || !tick.is_multiple_of(24)
        {
            return false;
        }
        let pos = self.player.body.position;
        let roll =
            terraria_items::loot::mix_seed(tick ^ self.world_header.world_id as u64 ^ 0x5241_494e);
        self.event_snapshot().slime_rain.active_rain_spawn_ready(
            self.is_daytime,
            f64::from(pos.y() / TILE_SIZE),
            f64::from(surface),
            roll as u32,
        ) && self
            .entities
            .spawn_rain_slime(&self.world, pos, roll)
            .is_some()
    }

    pub fn handle_m11_input(
        &mut self,
        input: &mut InputState,
        crafting_pointer: bool,
        tick: u64,
    ) -> bool {
        let held = input.mouse_left || input.mouse_right;
        let previously_held = std::mem::replace(&mut self.event_progress.pointer_down, held);
        let right_was_down =
            std::mem::replace(&mut self.event_progress.right_down, input.mouse_right);
        let item = self.player.inventory.active_item().id;
        let summon = Self::is_event_summon(item) || Self::is_m11_boss_summon(item);
        let bag = input.mouse_right && Self::is_m11_treasure_bag(item);
        if !held
            || (!summon && !bag)
            || crafting_pointer
            || self.player.inventory_open
            || self.housing_query_mode
            || self.active_dialogue_npc.is_some()
            || self.open_chest_idx.is_some()
        {
            return false;
        }
        let fresh = if bag {
            !right_was_down
        } else {
            !previously_held
        };
        if fresh && self.player.can_use_items() {
            if Self::is_event_summon(item) {
                self.try_use_event_summon(item);
            } else if summon {
                self.try_use_m11_boss_summon(item);
            } else if let Some(items) = terraria_items::prelude::open_treasure_bag(
                item,
                self.world_header.crimson,
                2.0,
                tick ^ self.world_header.world_id as u64,
            ) {
                self.player.inventory.consume_item(item, 1);
                for reward in items {
                    let max_stack = self
                        .item_registry
                        .get(reward.id)
                        .map_or(9999, |def| def.max_stack);
                    if let Some(leftover) = self.player.inventory.add_item(reward, max_stack) {
                        self.entities.spawn_dropped_item(
                            leftover,
                            self.player.body.position,
                            Vec2::ZERO,
                        );
                    }
                }
                self.audio.play(SoundId::Pickup);
            }
        }
        true
    }

    pub fn is_event_summon(id: ItemId) -> bool {
        matches!(id.0, 361 | 4271)
    }

    pub fn try_use_event_summon(&mut self, id: ItemId) -> bool {
        if self
            .player
            .has_debuff(terraria_player::buffs::Debuff::Frozen)
            || self.player.hp <= 0
            || self.player.inventory_open
            || self.housing_query_mode
            || self.player.item_animation_ticks > 0
            || self
                .player
                .has_debuff(terraria_player::buffs::Debuff::Cursed)
            || !self.player.inventory.has_item(id, 1)
        {
            return false;
        }
        let mut events = self.event_snapshot();
        let message = match id.0 {
            4271 if events.blood_moon.force_trigger(self.is_daytime) => {
                if self.world_header.moon_phase == 4 {
                    self.world_header.moon_phase = 5;
                }
                BLOOD_MOON_RISING_MSG
            }
            361 if self.world_header.invasion_type == 0
                && events.goblin_army.force_trigger(
                    self.player.max_hp,
                    1,
                    self.world.width_tiles as f64,
                    self.player.center().x < self.world.width_tiles as f32 * 8.0,
                ) =>
            {
                self.event_progress.arrival_announced = false;
                if events.goblin_army.invasion_x == 0.0 {
                    terraria_world::events::GOBLIN_APPROACHING_WEST_MSG
                } else {
                    terraria_world::events::GOBLIN_APPROACHING_EAST_MSG
                }
            }
            _ => return false,
        };
        self.store_events(&events);
        self.player.inventory.consume_item(id, 1);
        self.player.item_animation_ticks = 45;
        self.entities.status(message);
        self.audio.play(SoundId::Roar);
        true
    }

    /// Called before the ordinary loot resolver marks corpses as resolved.
    pub fn record_event_deaths(&mut self) {
        let mut events = self.event_snapshot();
        let target = self.slime_rain_kill_target();
        let mut messages = Vec::new();
        for n in self
            .entities
            .npcs
            .iter()
            .filter(|n| n.hp <= 0 && !n.loot_generated && !n.despawned_without_loot)
        {
            match n.npc_type.0 {
                50 => self.world_header.downed_slime_king = true,
                222 => self.world_header.downed_queen_bee = true,
                668 => self.world_header.downed_deerclops = true,
                _ => {}
            }
            if self.world_header.invasion_type == 1
                && matches!(n.npc_type.0, 26..=29 | 111)
                && events.goblin_army.record_goblin_kill() == GoblinArmyKillResult::Defeated
            {
                messages.push(GOBLIN_DEFEATED_MSG);
            }
            if n.npc_type.0 == 50 && events.slime_rain.on_king_slime_defeated() {
                messages.push(SLIME_RAIN_STOPPED_MSG);
            } else if matches!(n.npc_type.0, 1 | 16 | 59 | 71 | 81 | 204 | 535)
                && events.slime_rain.slime_kills < target
                && events
                    .slime_rain
                    .record_slime_kill(self.world_header.downed_slime_king)
                    == SlimeRainKillResult::SpawnKingSlime
            {
                // Mark the encounter spawned only after finding a space for it.
                events.slime_rain.king_slime_spawned = false;
            }
        }
        if events.slime_rain.active
            && events.slime_rain.slime_kills >= target
            && !events.slime_rain.king_slime_spawned
            && self.player.hp > 0
        {
            if self
                .entities
                .npcs
                .iter()
                .any(|n| n.active && n.npc_type.0 == 50)
            {
                events.slime_rain.king_slime_spawned = true;
            } else if let Some(pos) = (self.entities.npcs.iter().filter(|n| n.active).count() < 200)
                .then(|| self.m11_spawn_position(Vec2::new(98.0, 92.0), false))
                .flatten()
            {
                self.entities.spawn_king_slime(pos);
                events.slime_rain.king_slime_spawned = true;
                messages.push(terraria_world::events::KING_SLIME_AWOKEN_MSG);
            }
        }
        self.store_events(&events);
        for message in messages {
            self.entities.status(message);
        }
    }

    pub fn process_larva_requests(&mut self) {
        // Mining/support removal queue requests. Player projectiles also break the
        // fragile object; each 3x3 object emits one request, not one per cell.
        let mut hits = Vec::new();
        for p in self
            .entities
            .projectiles
            .iter()
            .filter(|p| p.active && p.owner_id == EntityId(0) && p.damage > 0)
        {
            let min = p.body.position.to_tile_pos();
            let max = WorldPos(p.body.position.0 + p.body.size - Vec2::splat(0.001)).to_tile_pos();
            for y in min.y.max(0)..=max.y.min(self.world.height_tiles as i32 - 1) {
                for x in min.x.max(0)..=max.x.min(self.world.width_tiles as i32 - 1) {
                    if self
                        .world
                        .get_tile(TilePos::new(x, y))
                        .is_some_and(|t| t.is_active() && t.tile_id == 231)
                    {
                        hits.push(TilePos::new(x, y));
                    }
                }
            }
        }
        for tile in hits {
            self.tile_interaction.break_larva_at(&self.world, tile);
        }
        while let Some(origin) = self.tile_interaction.take_queen_bee_spawn() {
            let p = self.player.body.position.to_tile_pos();
            if self.player.hp <= 0
                || (p.x - origin.x).abs() + (p.y - origin.y).abs() > 300
                || self.entities.npcs.iter().filter(|n| n.active).count() >= 200
            {
                continue;
            }
            // Larvae may summon additional Queens, independent of summon-item gates.
            let center = Vec2::new(
                (origin.x as f32 + 1.5) * 16.0,
                (origin.y as f32 + 1.5) * 16.0,
            );
            self.entities
                .spawn_queen_bee(WorldPos(center - Vec2::splat(33.0)));
            self.entities.status("Queen Bee has awoken!");
            self.audio.play(SoundId::Roar);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> (EngineState, Camera2D) {
        let mut s = EngineState::with_world(200, 120, WorldMap::new(400, 180));
        let mut c = Camera2D::new(Vec2::new(1600.0, 900.0));
        s.prepare_event_arena(&mut c);
        (s, c)
    }

    #[test]
    fn both_buttons_start_events_once_and_require_release_before_another_use() {
        for right in [false, true] {
            for id in [361, 4271] {
                let (mut s, c) = arena();
                s.is_daytime = id != 4271;
                s.world_header.is_day = s.is_daytime;
                s.world_header.moon_phase = 4;
                s.player.inventory.slots[0] = Item::new(ItemId(id), 2);
                let mut input = InputState {
                    mouse_left: !right,
                    mouse_right: right,
                    ..Default::default()
                };
                s.tick(1, &PlayerInput::idle(), &mut input, &c);
                assert_eq!(s.player.inventory.count_item(ItemId(id)), 1);
                assert_eq!(s.player.item_animation_ticks, 45);
                assert_eq!(s.item_registry.get(ItemId(id)).unwrap().max_stack, 9999);
                if id == 4271 {
                    assert!(s.world_header.blood_moon);
                    assert_eq!(s.world_header.moon_phase, 5);
                } else {
                    assert_eq!(s.world_header.invasion_type, 1);
                    assert_eq!(s.world_header.invasion_size, 120);
                }
                for tick in 2..=50 {
                    s.tick(tick, &PlayerInput::idle(), &mut input, &c);
                }
                s.world_header.blood_moon = false;
                s.world_header.invasion_type = 0;
                s.world_header.invasion_size = 0;
                s.tick(51, &PlayerInput::idle(), &mut input, &c);
                assert_eq!(s.player.inventory.count_item(ItemId(id)), 1);
                input.mouse_left = false;
                input.mouse_right = false;
                s.tick(52, &PlayerInput::idle(), &mut input, &c);
                input.mouse_left = !right;
                input.mouse_right = right;
                s.tick(53, &PlayerInput::idle(), &mut input, &c);
                assert_eq!(s.player.inventory.count_item(ItemId(id)), 0);
            }
        }
    }

    #[test]
    fn invalid_uses_preserve_items_and_foreign_invasions() {
        let (mut s, c) = arena();
        s.player.inventory.slots[0] = Item::new(ItemId(4271), 2);
        let mut input = InputState {
            mouse_left: true,
            ..Default::default()
        };
        s.tick(1, &PlayerInput::idle(), &mut input, &c);
        assert!(!s.world_header.blood_moon);
        assert_eq!(s.player.inventory.count_item(ItemId(4271)), 2);
        s.player.inventory.slots[0] = Item::new(ItemId(361), 2);
        s.player.max_hp = 199;
        assert!(!s.try_use_event_summon(ItemId(361)));
        s.player.max_hp = 200;
        s.world_header.invasion_type = 2;
        s.world_header.invasion_size = 33;
        s.world_header.invasion_x = 88.0;
        assert!(!s.try_use_event_summon(ItemId(361)));
        s.advance_world_events(2);
        assert_eq!(
            (
                s.world_header.invasion_type,
                s.world_header.invasion_size,
                s.world_header.invasion_x
            ),
            (2, 33, 88.0)
        );
        s.world_header.invasion_type = 0;
        s.player.hp = 0;
        assert!(!s.try_use_event_summon(ItemId(361)));
        s.player.hp = 200;
        s.player.inventory_open = true;
        assert!(!s.try_use_event_summon(ItemId(361)));
        s.player.inventory_open = false;
        s.housing_query_mode = true;
        assert!(!s.try_use_event_summon(ItemId(361)));
        s.housing_query_mode = false;
        s.player
            .apply_debuff(terraria_player::buffs::Debuff::Cursed, 60);
        assert!(!s.try_use_event_summon(ItemId(361)));
        assert_eq!(s.player.inventory.count_item(ItemId(361)), 2);
    }

    #[test]
    fn dot_deaths_are_counted_next_tick_and_despawns_never_advance_invasion() {
        let (mut s, c) = arena();
        s.world_header.invasion_type = 1;
        s.world_header.invasion_size = 10;
        s.world_header.invasion_size_start = 120;
        s.world_header.invasion_x = 200.0;
        s.entities.spawn_goblin_peon(WorldPos::new(6000.0, 1800.0));
        let n = s.entities.npcs.last_mut().unwrap();
        n.hp = 1;
        n.apply_on_fire(60);
        n.on_fire_damage_count = 14;
        s.tick(1, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.world_header.invasion_size, 10);
        s.tick(2, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.world_header.invasion_size, 9);
        s.entities.spawn_goblin_peon(WorldPos::new(6000.0, 1800.0));
        let n = s.entities.npcs.last_mut().unwrap();
        n.hp = 0;
        n.active = false;
        n.despawned_without_loot = true;
        n.loot_generated = true;
        s.tick(3, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.world_header.invasion_size, 9);
    }

    #[test]
    fn clock_transitions_march_and_journey_freeze_drive_event_state() {
        let (mut s, c) = arena();
        let dusk = (1..100)
            .find(|&t| terraria_items::loot::mix_seed(t).is_multiple_of(9))
            .unwrap();
        s.world_header.game_time = 53999.0;
        s.world_header.world_id = 0;
        s.tick(dusk, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert!(s.world_header.blood_moon);
        assert!(!s.is_daytime);
        s.world_header.invasion_type = 1;
        s.world_header.invasion_size = 80;
        s.world_header.invasion_size_start = 120;
        s.world_header.invasion_x = 0.0;
        s.world_header.slime_rain_time = 100.0;
        s.world_header.game_mode = 3;
        s.world_header
            .preserved_sections
            .insert(9, vec![1, 0, 0, 1, 0]);
        let time = s.world_header.game_time;
        s.tick(101, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(
            (
                s.world_header.game_time,
                s.world_header.invasion_x,
                s.world_header.slime_rain_time
            ),
            (time, 0.0, 100.0)
        );
        s.world_header
            .preserved_sections
            .insert(9, vec![1, 0, 0, 0, 0]);
        s.world_header.game_time = 32399.0;
        s.tick(102, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert!(s.is_daytime);
        assert!(!s.world_header.blood_moon);
        assert_eq!(
            (s.world_header.invasion_x, s.world_header.slime_rain_time),
            (1.0, 99.0)
        );
        assert_eq!(s.world_header.invasion_size, 80);
    }

    #[test]
    fn invasion_deaths_count_once_exclude_scouts_and_persist_completion() {
        let (mut s, c) = arena();
        s.world_header.invasion_type = 1;
        s.world_header.invasion_size = 2;
        s.world_header.invasion_size_start = 120;
        s.world_header.invasion_x = 200.0;
        s.entities.spawn_goblin_peon(WorldPos::new(6000.0, 1500.0));
        s.entities.spawn_goblin_scout(WorldPos::new(6100.0, 1500.0));
        for n in &mut s.entities.npcs {
            n.hp = 0;
            n.active = false;
        } // Unit death boundary.
        s.tick(1, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.world_header.invasion_size, 1);
        assert!(!s.world_header.downed_goblins);
        s.tick(2, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.world_header.invasion_size, 1);
        s.entities
            .spawn_goblin_archer(WorldPos::new(6000.0, 1500.0));
        let n = s.entities.npcs.last_mut().unwrap();
        n.hp = 0;
        n.active = false;
        s.tick(3, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert!(s.world_header.downed_goblins);
        assert_eq!(s.world_header.invasion_type, 0);
        assert_eq!(
            s.entities
                .status_messages
                .iter()
                .filter(|(m, _)| m == GOBLIN_DEFEATED_MSG)
                .count(),
            1
        );
        let loaded = roundtrip(&s);
        assert!(loaded.downed_goblins);
        assert_eq!(loaded.invasion_size, 0);
    }

    fn roundtrip(s: &EngineState) -> WorldHeader {
        let world = TerrariaWorld {
            header: s.world_header.clone(),
            map: WorldMap::new(400, 180),
            chests: vec![],
            signs: vec![],
            entities: vec![],
            town_npcs: vec![],
            rooms: vec![],
        };
        let mut bytes = std::io::Cursor::new(Vec::new());
        WorldStorage::save_full_seekable(&mut bytes, &world).unwrap();
        bytes.set_position(0);
        WorldStorage::load_full_seekable(&mut bytes).unwrap().header
    }

    #[test]
    fn loaded_invasion_resumes_progress_without_reset_and_survives_player_death() {
        let (mut s, c) = arena();
        s.world_header.invasion_type = 1;
        s.world_header.invasion_size = 80;
        s.world_header.invasion_size_start = 120;
        s.world_header.invasion_x = 77.0;
        s.world_header.blood_moon = true;
        s.world_header.is_day = false;
        s.is_daytime = false;
        let loaded = roundtrip(&s);
        let (mut restored, _) = arena();
        restored.is_daytime = loaded.is_day;
        restored.world_header = loaded;
        restored.tick(1, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(
            (
                restored.world_header.invasion_size,
                restored.world_header.invasion_size_start,
                restored.world_header.invasion_x
            ),
            (80, 120, 78.0)
        );
        assert!(restored.world_header.blood_moon);
        restored.player.hp = 0;
        restored.tick(2, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(
            (
                restored.world_header.invasion_type,
                restored.world_header.invasion_size
            ),
            (1, 80)
        );
    }

    #[test]
    fn mining_and_friendly_projectiles_break_whole_larvae_and_allow_multiple_queens() {
        let (mut s, mut c) = arena();
        s.prepare_m11_event_capture(2, &mut c).unwrap();
        assert_eq!(
            s.entities
                .npcs
                .iter()
                .filter(|n| n.npc_type.0 == 222)
                .count(),
            1
        );
        let pos = TilePos::new(210, 117);
        terraria_world::interaction::place_larva(&s.world, pos);
        let mut p = terraria_entities::projectile::Projectile::new(
            EntityId(999),
            terraria_core::ids::ProjectileId(1),
            WorldPos::new(210.0 * 16.0, 117.0 * 16.0),
            Vec2::ZERO,
            10,
        );
        p.owner_id = EntityId(0);
        s.entities.projectiles.push(p);
        s.tick(451, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(
            s.entities
                .npcs
                .iter()
                .filter(|n| n.npc_type.0 == 222)
                .count(),
            2
        );
        for y in 117..120 {
            for x in 210..213 {
                assert!(!s.world.get_tile(TilePos::new(x, y)).unwrap().is_active());
            }
        }
        // Remote break requests do not summon a boss onto a distant player.
        s.tile_interaction
            .pending_queen_bee_spawns
            .push(TilePos::new(0, 0));
        s.process_larva_requests();
        assert_eq!(
            s.entities
                .npcs
                .iter()
                .filter(|n| n.npc_type.0 == 222)
                .count(),
            2
        );
    }

    #[test]
    fn eligible_dawn_starts_rain_and_drops_slimes_in_open_air() {
        use terraria_world::events::{SLIME_RAIN_DEFAULT_COOLDOWN_TICKS, SLIME_RAIN_MIN_HP};
        let (mut state, camera) = arena();
        state.world_header.world_id = 26;
        let set_predawn = |state: &mut EngineState| {
            state.is_daytime = false;
            state.world_header.is_day = false;
            state.world_header.game_time = 32399.0;
        };
        let mut input = InputState::default();
        set_predawn(&mut state);
        state.player.max_hp = SLIME_RAIN_MIN_HP;
        state.player.hp = SLIME_RAIN_MIN_HP;
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.world_header.slime_rain_time, 0.0);

        state.player.max_hp = 200;
        state.player.hp = 200;
        set_predawn(&mut state);
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert!(state.is_daytime);
        assert!(
            (SLIME_RAIN_MIN_DURATION_TICKS..=SLIME_RAIN_MAX_DURATION_TICKS)
                .contains(&state.world_header.slime_rain_time)
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(text, _)| text == SLIME_RAIN_START_MSG));
        assert_eq!(
            roundtrip(&state).slime_rain_time,
            state.world_header.slime_rain_time
        );

        for tick in 2..=168 {
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        }
        assert!(state.entities.npcs.iter().any(|slime| {
            slime.active
                && slime.npc_type.0 == 1
                && slime.body.position.y() < state.player.body.position.y() - 200.0
        }));
        let pos = state.player.body.position;
        state.player.body.position.0.y =
            (state.world_header.surface_layer as f32 + 1.0) * TILE_SIZE;
        assert!(!state.try_spawn_raining_slime(336, state.world_header.surface_layer as i32));
        state.player.body.position = pos;

        state.world_header.slime_rain_time = 1.0;
        state.tick(169, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.world_header.slime_rain_time, 0.0);
        assert_eq!(
            state.event_progress.slime_cooldown,
            SLIME_RAIN_DEFAULT_COOLDOWN_TICKS
        );
        set_predawn(&mut state);
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.world_header.slime_rain_time, 0.0);
        assert_eq!(
            state.event_progress.slime_cooldown,
            SLIME_RAIN_DEFAULT_COOLDOWN_TICKS - 1.0
        );
    }

    #[test]
    fn owned_world_reopens_rain_count_pending_boss_and_cooldown() {
        let temp = tempfile::tempdir().unwrap();
        let profiles = temp.path().join("profiles");
        let world_id = [52; 16];
        let (mut state, camera) = arena();
        state.profiles = frontend::ProfileStore::new(profiles.clone());
        state.use_owned_destination(world_id);
        state.world_header.unique_id = world_id;
        state.world_header.slime_rain_time = 600.0;
        state.event_progress.slime_kills = 149;
        let path = std::path::PathBuf::from(state.save_progress().unwrap());
        state.release_world_session_lock();
        let load = |path: &std::path::Path| {
            let (mut session, _) = arena();
            session.profiles = frontend::ProfileStore::new(profiles.clone());
            session.install_loaded_world(
                WorldStorage::load_full_from_file(path).unwrap(),
                path.to_string_lossy().into_owned(),
            );
            session.save_world_path = path.to_string_lossy().into_owned();
            session
        };

        let mut rejected = load(&path);
        rejected.original_world_path = Some(path.to_string_lossy().into_owned());
        rejected.event_progress.slime_kills = 20;
        assert!(rejected.save_progress().is_err());

        let mut resumed = load(&path);
        assert_eq!(resumed.event_progress.slime_kills, 149);
        assert_eq!(resumed.world_header.slime_rain_time, 600.0);
        assert!(resumed
            .entities
            .status_messages
            .iter()
            .any(|(text, _)| text.contains("149 of 150")));
        resumed
            .entities
            .spawn_green_slime(WorldPos::new(3300.0, 1880.0));
        let slime = resumed.entities.npcs.last_mut().unwrap();
        slime.hp = 0;
        slime.active = false;
        let step = |state: &mut EngineState, tick| {
            state.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                &camera,
            );
        };
        step(&mut resumed, 1);
        assert_eq!(resumed.event_progress.slime_kills, 150);
        assert!(resumed.event_progress.king_spawned);
        resumed.save_progress().unwrap();
        resumed.release_world_session_lock();

        let mut boss_pending = load(&path);
        assert_eq!(boss_pending.event_progress.slime_kills, 150);
        step(&mut boss_pending, 2);
        step(&mut boss_pending, 3);
        let bosses: Vec<_> = boss_pending
            .entities
            .npcs
            .iter_mut()
            .filter(|npc| npc.active && npc.npc_type.0 == 50)
            .collect();
        assert_eq!(bosses.len(), 1);
        let boss = bosses.into_iter().next().unwrap();
        assert_eq!(boss.hp, boss.max_hp);
        boss.hp = 0;
        boss.active = false;
        step(&mut boss_pending, 4);
        assert!(boss_pending.world_header.downed_slime_king);
        boss_pending.save_progress().unwrap();
        boss_pending.release_world_session_lock();

        let mut cooling_down = load(&path);
        let cooldown = terraria_world::events::SLIME_RAIN_DEFAULT_COOLDOWN_TICKS;
        assert_eq!(cooling_down.world_header.slime_rain_time, 0.0);
        assert_eq!(cooling_down.event_progress.slime_kills, 0);
        assert_eq!(cooling_down.event_progress.slime_cooldown, cooldown);
        step(&mut cooling_down, 5);
        assert_eq!(cooling_down.event_progress.slime_cooldown, cooldown - 1.0);

        // Restore the native backup and check it still has its own event record.
        std::fs::copy(path.with_extension("wld.bak"), &path).unwrap();
        let earlier = load(&path);
        assert!(earlier.world_header.slime_rain_time > 0.0);
        assert_eq!(earlier.event_progress.slime_kills, 150);
        assert_eq!(earlier.event_progress.slime_cooldown, 0.0);
    }

    #[test]
    fn slime_rain_threshold_and_king_death_use_the_real_death_order() {
        let (mut s, c) = arena();
        s.world_header.slime_rain_time = 600.0;
        s.event_progress.slime_kills = 149;
        s.entities.spawn_green_slime(WorldPos::new(6000.0, 1800.0));
        let n = s.entities.npcs.last_mut().unwrap();
        n.hp = 0;
        n.active = false;
        s.tick(1, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.event_progress.slime_kills, 150);
        assert!(s
            .entities
            .npcs
            .iter()
            .any(|n| n.active && n.npc_type.0 == 50));
        s.tick(2, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(
            s.entities
                .npcs
                .iter()
                .filter(|n| n.npc_type.0 == 50)
                .count(),
            1
        );
        let n = s
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type.0 == 50)
            .unwrap();
        n.hp = 0;
        n.active = false;
        s.tick(3, &PlayerInput::idle(), &mut InputState::default(), &c);
        assert_eq!(s.world_header.slime_rain_time, 0.0);
        assert!(s.world_header.downed_slime_king);
    }

    #[test]
    fn event_and_jungle_capture_actors_reach_natural_spawns_without_injected_enemies() {
        let (mut s, mut c) = arena();
        for scene in [0, 1, 3] {
            s.prepare_m11_event_capture(scene, &mut c).unwrap();
        }
    }
}
