//! Solo and host-authoritative co-op fishing input, bite timing, and catch delivery.

use super::*;
use terraria_core::prelude::Direction;
use terraria_world::fishing::{
    calculate_fishing_power, measure_fishing_pool, roll_fishing_catch, should_consume_bait,
    FishingLiquid, FishingPowerInputs,
};

const CAST_RANGE: f32 = 280.0;
const BITE_WAIT_TICKS: u64 = 90;

struct BaitSlot {
    ammo: bool,
    index: usize,
    id: ItemId,
    power: i32,
}

pub(super) struct FishingCast {
    target: TilePos,
    liquid: FishingLiquid,
    pole: ItemId,
    started_at: u64,
    ready: bool,
}

pub(crate) struct GuestFishingCast {
    pub(crate) target: TilePos,
    pub(crate) liquid: FishingLiquid,
    pub(crate) pole: ItemId,
    pub(crate) pole_power: i32,
    pub(crate) rod_slot: usize,
    pub(crate) matched_selected_slot: bool,
    pub(crate) started_at: u64,
    pub(crate) ready: bool,
}

fn first_bait(inventory: &Inventory) -> Option<BaitSlot> {
    [(true, &inventory.ammo[..]), (false, &inventory.slots[..])]
        .into_iter()
        .find_map(|(ammo, slots)| {
            slots.iter().enumerate().find_map(|(index, item)| {
                let power = bait_power(item.id).filter(|&power| power > 0)?;
                (!item.is_empty()).then_some(BaitSlot {
                    ammo,
                    index,
                    id: item.id,
                    power,
                })
            })
        })
}

fn select_bait(inventory: &Inventory, liquid: FishingLiquid, pole: ItemId) -> Option<BaitSlot> {
    if liquid == FishingLiquid::Lava && !can_fish_in_lava(pole, ItemId::NONE) {
        let lava_bait = [(true, &inventory.ammo[..]), (false, &inventory.slots[..])]
            .into_iter()
            .find_map(|(ammo, slots)| {
                slots.iter().enumerate().find_map(|(index, item)| {
                    let power = bait_power(item.id).filter(|&power| power > 0)?;
                    (!item.is_empty() && can_fish_in_lava(pole, item.id)).then_some(BaitSlot {
                        ammo,
                        index,
                        id: item.id,
                        power,
                    })
                })
            });
        if lava_bait.is_some() {
            return lava_bait;
        }
    }
    first_bait(inventory)
}

fn liquid_at(world: &WorldMap, target: TilePos) -> Option<FishingLiquid> {
    let tile = world.get_tile(target)?;
    if tile.is_solid() || tile.liquid_amount == 0 {
        return None;
    }
    FishingLiquid::from_core_liquid(tile.liquid().0)
}

fn bobber_world_pos(world: &WorldMap, target: TilePos) -> Option<WorldPos> {
    let mut point = target.to_world_center();
    let tile = world.get_tile(target)?;
    let filled = f32::from(tile.liquid_amount) / 255.0;
    point.0.y = (target.y as f32 + (1.0 - filled)) * TILE_SIZE;
    Some(point)
}

fn guest_hotbar_fishing_rod(
    inventory: &Inventory,
    liquid: FishingLiquid,
) -> Option<(ItemId, i32, usize, bool)> {
    let active = inventory.active_item();
    if let Some(power) = (!active.is_empty())
        .then_some(active.id)
        .and_then(fishing_pole_power)
    {
        return Some((active.id, power, inventory.selected_slot, true));
    }
    let mut fallback = None;
    for (slot, item) in inventory.slots.iter().take(10).enumerate() {
        if item.is_empty() {
            continue;
        }
        let Some(power) = fishing_pole_power(item.id) else {
            continue;
        };
        if liquid == FishingLiquid::Lava && can_fish_in_lava(item.id, ItemId::NONE) {
            return Some((item.id, power, slot, false));
        }
        if fallback.is_none() {
            fallback = Some((item.id, power, slot, false));
        }
    }
    fallback
}

impl EngineState {
    fn sync_host_fishing_bobber(&mut self, bobber: WorldPos, biting: bool) {
        if let Some(server) = &mut self.net_server {
            self.terrain_sync
                .coop_bobbers
                .insert(multiplayer::HOST_PLAYER_ID, (bobber, biting));
            let _ =
                server.broadcast_fishing_state(multiplayer::HOST_PLAYER_ID, true, bobber.0, biting);
        }
    }

    fn clear_host_fishing_bobber(&mut self, target: TilePos) {
        let removed = self
            .terrain_sync
            .coop_bobbers
            .remove(&multiplayer::HOST_PLAYER_ID);
        if let Some(server) = &mut self.net_server {
            let bobber = removed.map_or_else(|| target.to_world_center().0, |(pos, _)| pos.0);
            let _ =
                server.broadcast_fishing_state(multiplayer::HOST_PLAYER_ID, false, bobber, false);
        }
    }

    pub(super) fn advance_fishing(&mut self, tick: u64) {
        let Some(cast) = &mut self.fishing_cast else {
            return;
        };
        let target = cast.target;
        let point = target.to_world_center().0;
        if !self.player.can_use_items()
            || self.player.inventory.active_item().id != cast.pole
            || point.distance_squared(self.player.center()) > CAST_RANGE * CAST_RANGE
        {
            self.fishing_cast = None;
            self.clear_host_fishing_bobber(target);
            return;
        }
        if !cast.ready && tick.saturating_sub(cast.started_at) >= BITE_WAIT_TICKS {
            cast.ready = true;
            let bobber =
                bobber_world_pos(&self.world, target).unwrap_or_else(|| target.to_world_center());
            self.sync_host_fishing_bobber(bobber, true);
        }
    }

    pub(super) fn fishing_line(&self) -> Option<(WorldPos, bool)> {
        if self.net_client.is_some() {
            return self.coop_fishing_line();
        }
        let cast = self.fishing_cast.as_ref()?;
        let point = bobber_world_pos(&self.world, cast.target)?;
        Some((point, cast.ready))
    }

    fn cancel_guest_fishing(&mut self, guest_id: u8) {
        let removed = self.terrain_sync.guest_fishing.remove(&guest_id);
        let bobber = self
            .terrain_sync
            .coop_bobbers
            .remove(&guest_id)
            .map(|(pos, _)| pos.0)
            .or_else(|| removed.as_ref().map(|cast| cast.target.to_world_center().0))
            .unwrap_or(Vec2::ZERO);
        if let Some(server) = self.net_server.as_mut().filter(|_| removed.is_some()) {
            let _ = server.broadcast_fishing_state(guest_id, false, bobber, false);
        }
    }

    /// Host-authoritative handler for a guest's fishing cast or reel-in request.
    pub(crate) fn handle_guest_fishing_request(
        &mut self,
        guest_id: u8,
        mut target: TilePos,
        tick: u64,
    ) {
        let Some((guest_center, guest_alive)) = self.remote_players.get(&guest_id).map(|actor| {
            (
                WorldPos(actor.center()),
                actor.hp > 0 && actor.can_use_items(),
            )
        }) else {
            self.cancel_guest_fishing(guest_id);
            return;
        };
        if !guest_alive || !self.guest_builders.contains_key(&guest_id) {
            self.cancel_guest_fishing(guest_id);
            return;
        }

        if let Some(cast) = self.terrain_sync.guest_fishing.remove(&guest_id) {
            let bobber = self
                .terrain_sync
                .coop_bobbers
                .remove(&guest_id)
                .map_or_else(|| cast.target.to_world_center().0, |(pos, _)| pos.0);
            if !cast.ready {
                if let Some(server) = &mut self.net_server {
                    let _ = server.broadcast_fishing_state(guest_id, false, bobber, false);
                }
                return;
            }

            let target = cast.target;
            let in_range = target.to_world_center().0.distance_squared(guest_center.0)
                <= CAST_RANGE * CAST_RANGE;
            let pool = liquid_at(&self.world, target)
                .filter(|&liquid| liquid == cast.liquid)
                .and_then(|_| measure_fishing_pool(&self.world, target))
                .filter(|pool| pool.valid && pool.liquid == cast.liquid);
            let validated = pool.and_then(|pool| {
                let builder = self.guest_builders.get(&guest_id)?;
                let inv = builder.inventory();
                let rod_present = inv
                    .slots
                    .get(cast.rod_slot)
                    .is_some_and(|item| !item.is_empty() && item.id == cast.pole)
                    && (!cast.matched_selected_slot || inv.selected_slot == cast.rod_slot);
                if !in_range || !rod_present {
                    return None;
                }
                let bait = select_bait(inv, pool.liquid, cast.pole)?;
                if pool.liquid == FishingLiquid::Lava && !can_fish_in_lava(cast.pole, bait.id) {
                    return None;
                }
                Some((pool, bait))
            });

            let Some((pool, bait)) = validated else {
                if let Some(server) = &mut self.net_server {
                    let _ = server.broadcast_fishing_state(guest_id, false, bobber, false);
                }
                return;
            };

            let power = calculate_fishing_power(&FishingPowerInputs {
                pole_power: cast.pole_power,
                bait_power: bait.power,
                pool_tiles: pool.tile_count,
                liquid: pool.liquid,
                is_raining: self.world_header.rain_time > 0,
                is_daytime: self.is_daytime,
                game_time: self.world_header.game_time,
            });
            let position_bits = ((target.x as u32 as u64) << 32) | (target.y as u32 as u64);
            let world_bits = u64::from(self.world_header.world_id as u32).rotate_left(17);
            let guest_bits = u64::from(guest_id).rotate_left(41);
            let seed = cast.started_at.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ position_bits
                ^ world_bits
                ^ guest_bits;
            let pool_biome = detect_biome(
                &self.world,
                target,
                self.world_header.surface_layer,
                self.world_header.rock_layer,
            );
            let caught = roll_fishing_catch(
                power,
                pool.liquid,
                pool_biome,
                self.world_header.hard_mode,
                seed,
            );
            let consume_bait = should_consume_bait(bait.power, seed ^ 0xA5A5_5A5A);
            let id = ItemId(i32::from(caught.item_id));
            let item = Item::new(id, caught.stack as i32);
            let max_stack = self
                .item_registry
                .get(id)
                .map_or(9999, |definition| definition.max_stack);

            let inventory_packet = self.guest_builders.get_mut(&guest_id).map(|builder| {
                if consume_bait {
                    builder.consume_bait_slot(bait.ammo, bait.index);
                }
                let picked_up = if let Some(overflow) = builder.add_item(item, max_stack) {
                    self.entities
                        .spawn_dropped_item(overflow, guest_center, Vec2::new(0.0, -2.0));
                    false
                } else {
                    true
                };
                builder.inventory_packet(picked_up)
            });

            if let Some(server) = &mut self.net_server {
                if let Some(packet) = inventory_packet {
                    let _ = server.send_to(guest_id, &packet);
                }
                let _ = server.broadcast_fishing_state(guest_id, false, bobber, false);
            }
            tracing::info!(
                guest_id,
                item_id = caught.item_id,
                stack = caught.stack,
                power,
                "Guest reeled in catch"
            );
            return;
        }

        if self
            .world
            .get_tile(target)
            .is_some_and(|tile| tile.liquid_amount == 0 && !tile.is_solid())
        {
            target.y += 1;
        }
        let point = target.to_world_center();
        if point.0.distance_squared(guest_center.0) > CAST_RANGE * CAST_RANGE {
            return;
        }
        let Some(pool) = liquid_at(&self.world, target)
            .and_then(|_| measure_fishing_pool(&self.world, target))
            .filter(|pool| pool.valid)
        else {
            return;
        };
        let Some(builder) = self.guest_builders.get(&guest_id) else {
            return;
        };
        let Some((pole, pole_power, rod_slot, matched_selected_slot)) =
            guest_hotbar_fishing_rod(builder.inventory(), pool.liquid)
        else {
            return;
        };
        let Some(bait) = select_bait(builder.inventory(), pool.liquid, pole) else {
            return;
        };
        if pool.liquid == FishingLiquid::Lava && !can_fish_in_lava(pole, bait.id) {
            return;
        }
        let bobber_pos = bobber_world_pos(&self.world, target).unwrap_or(point);
        self.terrain_sync.guest_fishing.insert(
            guest_id,
            GuestFishingCast {
                target,
                liquid: pool.liquid,
                pole,
                pole_power,
                rod_slot,
                matched_selected_slot,
                started_at: tick,
                ready: false,
            },
        );
        self.terrain_sync
            .coop_bobbers
            .insert(guest_id, (bobber_pos, false));
        if let Some(server) = &mut self.net_server {
            let _ = server.broadcast_fishing_state(guest_id, true, bobber_pos.0, false);
        }
        self.audio
            .play_spatial(SoundId::Splash, bobber_pos, self.player.body.position);
    }

    /// Host-authoritative per-tick update for active guest fishing lines.
    pub(crate) fn advance_guest_fishing(&mut self, tick: u64) {
        if self.terrain_sync.guest_fishing.is_empty() {
            return;
        }
        let guest_ids: Vec<u8> = self.terrain_sync.guest_fishing.keys().copied().collect();
        let mut to_cancel = Vec::new();
        let mut became_ready = Vec::new();

        for guest_id in guest_ids {
            let Some(cast) = self.terrain_sync.guest_fishing.get(&guest_id) else {
                continue;
            };
            let connected = self
                .net_server
                .as_ref()
                .is_none_or(|server| server.is_slot_connected(guest_id));
            let actor_ok = self.remote_players.get(&guest_id).is_some_and(|actor| {
                actor.hp > 0
                    && actor.can_use_items()
                    && cast
                        .target
                        .to_world_center()
                        .0
                        .distance_squared(actor.center())
                        <= CAST_RANGE * CAST_RANGE
            });
            let rod_ok = self.guest_builders.get(&guest_id).is_some_and(|builder| {
                let inv = builder.inventory();
                inv.slots
                    .get(cast.rod_slot)
                    .is_some_and(|item| !item.is_empty() && item.id == cast.pole)
                    && (!cast.matched_selected_slot || inv.selected_slot == cast.rod_slot)
            });
            let pool_ok = liquid_at(&self.world, cast.target)
                .filter(|&liquid| liquid == cast.liquid)
                .and_then(|_| measure_fishing_pool(&self.world, cast.target))
                .is_some_and(|pool| pool.valid && pool.liquid == cast.liquid);

            if !connected || !actor_ok || !rod_ok || !pool_ok {
                to_cancel.push(guest_id);
                continue;
            }
            if !cast.ready && tick.saturating_sub(cast.started_at) >= BITE_WAIT_TICKS {
                if let Some(bobber) = bobber_world_pos(&self.world, cast.target) {
                    became_ready.push((guest_id, bobber));
                } else {
                    to_cancel.push(guest_id);
                }
            }
        }

        for guest_id in to_cancel {
            self.cancel_guest_fishing(guest_id);
        }
        for (guest_id, bobber) in became_ready {
            if let Some(cast) = self.terrain_sync.guest_fishing.get_mut(&guest_id) {
                cast.ready = true;
            }
            self.terrain_sync
                .coop_bobbers
                .insert(guest_id, (bobber, true));
            if let Some(server) = &mut self.net_server {
                let _ = server.broadcast_fishing_state(guest_id, true, bobber.0, true);
            }
        }
    }

    pub(super) fn use_fishing_pole(
        &mut self,
        mut target: TilePos,
        pole: ItemId,
        pole_power: i32,
        tick: u64,
    ) {
        let cast = self.fishing_cast.take();
        if let Some(active_cast) = &cast {
            self.clear_host_fishing_bobber(active_cast.target);
        }
        if cast.as_ref().is_some_and(|cast| !cast.ready) {
            self.entities.status("Line reeled in early");
            return;
        }
        if first_bait(&self.player.inventory).is_none() {
            self.entities.status("Fishing needs bait");
            return;
        }
        if let Some(cast) = &cast {
            target = cast.target;
        } else if self
            .world
            .get_tile(target)
            .is_some_and(|tile| tile.liquid_amount == 0 && !tile.is_solid())
        {
            target.y += 1;
        }
        let point = target.to_world_center();
        let center = WorldPos(self.player.center());
        if point.0.distance_squared(center.0) > CAST_RANGE * CAST_RANGE {
            self.entities.status("Pool is out of reach");
            return;
        }
        let pool = liquid_at(&self.world, target)
            .and_then(|_| measure_fishing_pool(&self.world, target))
            .filter(|pool| pool.valid);
        let Some(pool) = pool else {
            self.entities.status("Aim at a fishable pool");
            return;
        };
        let Some(bait) = select_bait(&self.player.inventory, pool.liquid, pole) else {
            self.entities.status("Fishing needs bait");
            return;
        };
        if pool.liquid == FishingLiquid::Lava && !can_fish_in_lava(pole, bait.id) {
            self.entities.status("Need lava-proof rod or lava bait");
            return;
        }
        let Some(cast) = cast else {
            let bobber = bobber_world_pos(&self.world, target).unwrap_or(point);
            self.fishing_cast = Some(FishingCast {
                target,
                liquid: pool.liquid,
                pole,
                started_at: tick,
                ready: false,
            });
            self.sync_host_fishing_bobber(bobber, false);
            self.player.direction = if point.x() >= center.x() {
                Direction::Right
            } else {
                Direction::Left
            };
            self.player.item_animation_ticks = 20;
            self.audio
                .play_spatial(SoundId::Splash, point, self.player.body.position);
            return;
        };
        if pool.liquid != cast.liquid {
            self.entities.status("The pool changed. Cast again");
            return;
        }
        if pool.liquid == FishingLiquid::Water
            && self.try_trigger_duke_fishron_from_fishing(bait.id)
        {
            return;
        }

        let power = calculate_fishing_power(&FishingPowerInputs {
            pole_power,
            bait_power: bait.power,
            pool_tiles: pool.tile_count,
            liquid: pool.liquid,
            is_raining: self.world_header.rain_time > 0,
            is_daytime: self.is_daytime,
            game_time: self.world_header.game_time,
        });
        let position_bits = ((target.x as u32 as u64) << 32) | (target.y as u32 as u64);
        let world_bits = u64::from(self.world_header.world_id as u32).rotate_left(17);
        let seed = cast.started_at.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ position_bits ^ world_bits;
        let pool_biome = if self.world_header.surface_layer <= 0.0 {
            self.current_biome
        } else {
            detect_biome(
                &self.world,
                target,
                self.world_header.surface_layer,
                self.world_header.rock_layer,
            )
        };
        let caught = roll_fishing_catch(
            power,
            pool.liquid,
            pool_biome,
            self.world_header.hard_mode,
            seed,
        );
        if should_consume_bait(bait.power, seed ^ 0xA5A5_5A5A) {
            let slot = if bait.ammo {
                &mut self.player.inventory.ammo[bait.index]
            } else {
                &mut self.player.inventory.slots[bait.index]
            };
            slot.stack -= 1;
            if slot.stack == 0 {
                slot.clear();
            }
        }
        let id = ItemId(i32::from(caught.item_id));
        let item = Item::new(id, caught.stack as i32);
        let max_stack = self
            .item_registry
            .get(id)
            .map_or(9999, |definition| definition.max_stack);
        if let Some(overflow) = self.player.inventory.add_item(item, max_stack) {
            self.entities
                .spawn_dropped_item(overflow, center, Vec2::new(0.0, -2.0));
            self.entities.status("Catch dropped nearby");
        } else {
            self.audio.play(SoundId::Pickup);
            self.entities.status("Catch added to inventory");
        }
        self.player.item_animation_ticks = 20;
        tracing::info!(
            item_id = caught.item_id,
            stack = caught.stack,
            power,
            "Reeled in catch"
        );
    }

    fn give_fishing_reward(&mut self, item: Item) -> bool {
        let max_stack = self
            .item_registry
            .get(item.id)
            .map_or(9999, |definition| definition.max_stack);
        if let Some(overflow) = self.player.inventory.add_item(item, max_stack) {
            let center = WorldPos(self.player.center());
            self.entities
                .spawn_dropped_item(overflow, center, Vec2::new(0.0, -2.0));
            true
        } else {
            false
        }
    }

    pub(crate) fn try_open_fishing_crate(&mut self, item_id: ItemId, tick: u64) -> bool {
        if !is_fishing_crate(item_id) || !self.player.inventory.consume_item(item_id, 1) {
            return false;
        }
        let world_bits = u64::from(self.world_header.world_id as u32).rotate_left(19);
        let seed = tick.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (u64::from(item_id.0 as u32) << 32)
            ^ world_bits;
        let rewards = open_crate(item_id.0, self.world_header.hard_mode, seed);
        let mut dropped_any = false;
        for reward in rewards {
            dropped_any |= self.give_fishing_reward(reward);
        }
        self.audio.play(SoundId::Pickup);
        if dropped_any {
            self.entities
                .status("Crate opened; overflow dropped nearby");
        } else {
            self.entities.status("Crate opened");
        }
        true
    }

    pub(crate) fn active_angler_quest_fish(&self) -> terraria_entities::town_npc::QuestFish {
        let pool = terraria_entities::town_npc::QUEST_FISH_POOL;
        let idx = self.world_header.angler_quest.rem_euclid(pool.len() as i32) as usize;
        pool[idx]
    }

    pub(crate) fn reset_angler_quest_for_new_day(&mut self) {
        self.world_header.angler_who_finished_today.clear();
        let pool_len = terraria_entities::town_npc::QUEST_FISH_POOL.len() as i32;
        self.world_header.angler_quest = self
            .world_header
            .angler_quest
            .saturating_add(1)
            .rem_euclid(pool_len);
    }

    pub(crate) fn try_turn_in_angler_quest(&mut self) -> bool {
        if self
            .world_header
            .angler_who_finished_today
            .contains(&self.player.name)
        {
            self.entities.status("Angler quest already completed today");
            return false;
        }
        let quest = self.active_angler_quest_fish();
        if !self.player.inventory.consume_item(quest.item_id, 1) {
            return false;
        }
        self.world_header
            .angler_who_finished_today
            .push(self.player.name.clone());

        let quest_number = self.world_header.angler_quest.saturating_add(1).max(1);
        let name_hash = self.player.name.bytes().fold(0u64, |acc, byte| {
            acc.wrapping_mul(0x100_0000_01B3) ^ u64::from(byte)
        });
        let seed = u64::from(self.world_header.world_id as u32).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (u64::from(quest_number as u32) << 32)
            ^ name_hash;
        let reward = terraria_entities::town_npc::roll_angler_quest_rewards(quest_number, seed);

        self.player.inventory.add_coins(reward.coins_copper);
        if let Some(id) = reward.guaranteed_item {
            self.give_fishing_reward(Item::new(id, 1));
        }
        if let Some((id, count)) = reward.bait {
            self.give_fishing_reward(Item::new(id, count as i32));
        }
        if let Some(id) = reward.secondary_item {
            self.give_fishing_reward(Item::new(id, 1));
        }
        self.audio.play(SoundId::Coins);
        self.entities
            .status(format!("Turned in {} for the Angler!", quest.name));
        true
    }
}

const PROBE_ROD: ItemId = ItemId(2289);
const PROBE_BAIT: ItemId = ItemId(2002);
const PROBE_TARGET: TilePos = TilePos::new(25, 33);

fn fishing_fixture() -> EngineState {
    let mut state = EngineState::with_world(16, 32, WorldMap::new(80, 64));
    state.world_header.spawn_tile = TilePos::new(16, 32);
    state.world_header.surface_layer = 32.0;
    state.world_header.rock_layer = 45.0;
    state.sync_world_rules();
    state.spawn_pos = WorldPos::new(16.0 * TILE_SIZE, 32.0 * TILE_SIZE - PLAYER_HEIGHT);
    state.place_player_at_spawn();
    state.player.inventory = Inventory::new();
    state.player.inventory.slots[0] = Item::new(PROBE_ROD, 1);
    state.player.inventory.ammo[0] = Item::new(PROBE_BAIT, 12);
    let mut stone = Tile::EMPTY;
    stone.set_type(TileId::STONE);
    stone.set_active(true);
    let mut water = Tile::EMPTY;
    water.set_liquid(terraria_core::prelude::LiquidType::Water, 255);
    for x in 0..80 {
        for y in 32..64 {
            let in_pool = (20..44).contains(&x) && y < 41;
            if in_pool && y == 32 {
                continue;
            }
            state
                .world
                .set_tile(TilePos::new(x, y), if in_pool { water } else { stone });
        }
    }
    state
}

fn tick_to_bite(state: &mut EngineState, camera: &Camera2D) -> InputState {
    let mut input = InputState {
        mouse_left: true,
        cursor_screen_pos: camera.world_to_screen(PROBE_TARGET.to_world_center()),
        ..Default::default()
    };
    for tick in 1..=BITE_WAIT_TICKS + 1 {
        state.tick(tick, &PlayerInput::idle(), &mut input, camera);
    }
    input
}

impl EngineState {
    pub(super) fn prepare_fishing_capture(
        &mut self,
        camera: &mut Camera2D,
        reel_in: bool,
    ) -> Result<(), String> {
        *self = fishing_fixture();
        camera.position = TilePos::new(24, 30).to_world_center();
        camera.set_zoom(1.6);
        let mut input = tick_to_bite(self, camera);
        if !self.fishing_line().is_some_and(|(_, ready)| ready)
            || !self.player.inventory.slots[1].is_empty()
            || self.player.inventory.ammo[0].stack != 12
        {
            return Err(
                "Fishing probe did not reach the ready state without receiving a catch".into(),
            );
        }
        if reel_in {
            input.mouse_left = false;
            self.tick(
                BITE_WAIT_TICKS + 2,
                &PlayerInput::idle(),
                &mut input,
                camera,
            );
            input.mouse_left = true;
            self.tick(
                BITE_WAIT_TICKS + 3,
                &PlayerInput::idle(),
                &mut input,
                camera,
            );
            if self.fishing_line().is_some() || self.player.inventory.slots[1].stack != 1 {
                return Err("Fishing probe did not deliver one catch after reeling in".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_cast_waits_for_separate_reel_input() {
        let mut state = fishing_fixture();
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        state.prepare_fishing_capture(&mut camera, true).unwrap();
        assert_eq!(state.player.inventory.slots[1].stack, 1);
        assert!(state.fishing_line().is_none());
    }

    #[test]
    fn reeling_with_no_bait_or_invalid_pool_awards_nothing() {
        for remove_bait in [true, false] {
            let mut state = fishing_fixture();
            let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
            camera.position = state.player.body.position;
            let mut input = tick_to_bite(&mut state, &camera);
            assert!(state.fishing_line().is_some_and(|(_, ready)| ready));
            if remove_bait {
                state.player.inventory.ammo[0].clear();
            } else {
                for x in 20..44 {
                    for y in 33..41 {
                        state.world.set_tile(TilePos::new(x, y), Tile::EMPTY);
                    }
                }
            }
            input.mouse_left = false;
            state.tick(
                BITE_WAIT_TICKS + 2,
                &PlayerInput::idle(),
                &mut input,
                &camera,
            );
            input.mouse_left = true;
            state.tick(
                BITE_WAIT_TICKS + 3,
                &PlayerInput::idle(),
                &mut input,
                &camera,
            );
            assert!(state.fishing_line().is_none());
            assert!(state.player.inventory.slots[1..].iter().all(Item::is_empty));
            if !remove_bait {
                assert_eq!(state.player.inventory.ammo[0].stack, 12);
            }
        }
    }

    #[test]
    fn full_inventory_drops_the_catch_once() {
        let mut state = fishing_fixture();
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = state.player.body.position;
        state.player.inventory.slots[1..].fill(Item::new(ItemId::STONE_BLOCK, 9999));
        let mut input = tick_to_bite(&mut state, &camera);
        let existing_drops = state.entities.items.len();
        input.mouse_left = false;
        state.tick(
            BITE_WAIT_TICKS + 2,
            &PlayerInput::idle(),
            &mut input,
            &camera,
        );
        input.mouse_left = true;
        for tick in BITE_WAIT_TICKS + 3..=BITE_WAIT_TICKS + 34 {
            state.tick(tick, &PlayerInput::idle(), &mut input, &camera);
        }
        assert!(state.fishing_line().is_none());
        assert_eq!(state.entities.items.len(), existing_drops + 1);
        assert_eq!(state.entities.items.last().unwrap().item.stack, 1);
    }

    fn liquid_pool_fixture(
        liquid: terraria_core::prelude::LiquidType,
        width: i32,
        depth: i32,
        pole: ItemId,
        bait: ItemId,
    ) -> EngineState {
        let mut state = EngineState::with_world(16, 32, WorldMap::new(80, 64));
        state.world_header.spawn_tile = TilePos::new(16, 32);
        state.world_header.surface_layer = 32.0;
        state.world_header.rock_layer = 45.0;
        state.sync_world_rules();
        state.spawn_pos = WorldPos::new(16.0 * TILE_SIZE, 32.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.place_player_at_spawn();
        state.player.inventory = Inventory::new();
        state.player.inventory.slots[0] = Item::new(pole, 1);
        state.player.inventory.ammo[0] = Item::new(bait, 12);
        let mut stone = Tile::EMPTY;
        stone.set_type(TileId::STONE);
        stone.set_active(true);
        let mut fluid = Tile::EMPTY;
        fluid.set_liquid(liquid, 255);
        for x in 0..80 {
            for y in 32..64 {
                let in_pool = (20..20 + width).contains(&x) && (33..33 + depth).contains(&y);
                let above_pool = (20..20 + width).contains(&x) && y == 32;
                if above_pool {
                    continue;
                }
                state
                    .world
                    .set_tile(TilePos::new(x, y), if in_pool { fluid } else { stone });
            }
        }
        state
    }

    #[test]
    fn lava_fishing_requires_hotline_hook_or_lava_bait() {
        use terraria_core::prelude::LiquidType;
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));

        // Wood Rod (2289) + Worm (2002) must be blocked in lava.
        let mut blocked = liquid_pool_fixture(LiquidType::Lava, 15, 6, PROBE_ROD, PROBE_BAIT);
        let mut blocked_camera = camera;
        blocked_camera.position = blocked.player.body.position;
        let _ = tick_to_bite(&mut blocked, &blocked_camera);
        assert!(blocked.fishing_line().is_none());
        assert!(blocked.player.inventory.slots[1..]
            .iter()
            .all(Item::is_empty));
        assert_eq!(
            blocked
                .entities
                .status_messages
                .last()
                .map(|(msg, _)| msg.as_str()),
            Some("Need lava-proof rod or lava bait")
        );

        // Hotline Fishing Hook (2421) + Worm (2002) succeeds in lava.
        // Wood Rod (2289) + Lavafly (4897) also succeeds in lava.
        for (pole, bait) in [(ItemId(2421), PROBE_BAIT), (PROBE_ROD, ItemId(4897))] {
            let mut state = liquid_pool_fixture(LiquidType::Lava, 15, 6, pole, bait);
            let mut cam = camera;
            cam.position = state.player.body.position;
            let mut input = tick_to_bite(&mut state, &cam);
            assert!(state.fishing_line().is_some_and(|(_, ready)| ready));
            input.mouse_left = false;
            state.tick(BITE_WAIT_TICKS + 2, &PlayerInput::idle(), &mut input, &cam);
            input.mouse_left = true;
            state.tick(BITE_WAIT_TICKS + 3, &PlayerInput::idle(), &mut input, &cam);
            assert!(state.fishing_line().is_none());
            let caught = state.player.inventory.slots[1];
            assert_eq!(caught.stack, 1);
            assert!(matches!(caught.id.0, 2312 | 2315 | 4877 | 4878));
        }
    }

    #[test]
    fn honey_fishing_succeeds_in_50_tile_pool_and_yields_honeyfin() {
        use terraria_core::prelude::LiquidType;
        let mut state = liquid_pool_fixture(LiquidType::Honey, 10, 5, PROBE_ROD, PROBE_BAIT);
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = state.player.body.position;
        let mut input = tick_to_bite(&mut state, &camera);
        assert!(state.fishing_line().is_some_and(|(_, ready)| ready));
        input.mouse_left = false;
        state.tick(
            BITE_WAIT_TICKS + 2,
            &PlayerInput::idle(),
            &mut input,
            &camera,
        );
        input.mouse_left = true;
        state.tick(
            BITE_WAIT_TICKS + 3,
            &PlayerInput::idle(),
            &mut input,
            &camera,
        );
        assert!(state.fishing_line().is_none());
        assert_eq!(state.player.inventory.slots[1].id, ItemId(2314));
        assert_eq!(state.player.inventory.slots[1].stack, 1);
    }

    #[test]
    fn crate_opening_consumes_one_crate_and_delivers_or_drops_loot() {
        let mut state = fishing_fixture();
        let wooden_crate = ItemId(2334);
        state.player.inventory.slots[1] = Item::new(wooden_crate, 2);

        // Non-crate item is rejected.
        assert!(!state.try_open_fishing_crate(ItemId::STONE_BLOCK, 10));

        // Opening once consumes exactly 1 crate and adds loot.
        assert!(state.try_open_fishing_crate(wooden_crate, 42));
        assert_eq!(state.player.inventory.count_item(wooden_crate), 1);
        assert!(
            state.player.inventory.coins.iter().any(|c| !c.is_empty())
                || state.player.inventory.slots[2..]
                    .iter()
                    .any(|i| !i.is_empty()),
            "crate rewards must be added to inventory"
        );

        // Full inventory drops non-coin overflow items at player center.
        state.player.inventory.slots[2..].fill(Item::new(ItemId::STONE_BLOCK, 9999));
        state
            .player
            .inventory
            .ammo
            .fill(Item::new(ItemId::STONE_BLOCK, 9999));
        let drops_before = state.entities.items.len();
        assert!(state.try_open_fishing_crate(wooden_crate, 99));
        assert_eq!(state.player.inventory.count_item(wooden_crate), 0);
        assert!(
            state.entities.items.len() > drops_before,
            "overflow crate loot should spawn as dropped items"
        );
        // No crates left -> opening fails without dropping extra loot.
        let drops_after = state.entities.items.len();
        assert!(!state.try_open_fishing_crate(wooden_crate, 100));
        assert_eq!(state.entities.items.len(), drops_after);
    }

    #[test]
    fn angler_quest_turn_in_blocks_repeat_resets_next_day_and_persists_reload() {
        let root = tempfile::tempdir().unwrap();
        let mut state = fishing_fixture();
        state.player.name = "AnglerHero".into();
        state.world_header.max_tiles_x = 80;
        state.world_header.max_tiles_y = 64;
        state.world_header.right_world = 80 * TILE_SIZE as i32;
        state.world_header.bottom_world = 64 * TILE_SIZE as i32;
        state.world_header.dungeon_x = 0;
        state.world_header.saved_angler = true;
        state.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        state.use_owned_destination(frontend::new_world_instance_id());

        let day1_fish = state.active_angler_quest_fish();
        assert!(!state.try_turn_in_angler_quest());

        state.player.inventory.slots[1] = Item::new(day1_fish.item_id, 2);
        assert!(state.try_turn_in_angler_quest());
        assert_eq!(state.player.inventory.count_item(day1_fish.item_id), 1);
        assert_eq!(
            state.world_header.angler_who_finished_today,
            vec!["AnglerHero".to_string()]
        );
        assert!(state.player.inventory.pocket_copper_wealth() >= 10_000);
        assert!(
            state.player.inventory.slots[2..]
                .iter()
                .any(|item| !item.is_empty()),
            "angler turn-in should deliver item rewards"
        );

        // Repeat turn-in on the same day must be blocked without consuming the remaining fish.
        assert!(!state.try_turn_in_angler_quest());
        assert_eq!(state.player.inventory.count_item(day1_fish.item_id), 1);

        // Save owned world and reload into a fresh EngineState.
        let path = state.save_progress().unwrap();
        state.release_world_session_lock();
        let saved = WorldStorage::load_full_from_file(&path).unwrap();
        let mut resumed = fishing_fixture();
        resumed.profiles = frontend::ProfileStore::new(root.path().to_path_buf());
        resumed.install_loaded_world(saved, path.clone());
        resumed.save_world_path = path;
        resumed.player.name = "AnglerHero".into();
        resumed.player.inventory.slots[1] = Item::new(day1_fish.item_id, 1);

        assert!(resumed.world_header.saved_angler);
        assert_eq!(
            resumed.world_header.angler_quest,
            state.world_header.angler_quest
        );
        assert_eq!(
            resumed.world_header.angler_who_finished_today,
            vec!["AnglerHero".to_string()]
        );
        assert_eq!(resumed.active_angler_quest_fish(), day1_fish);
        assert!(!resumed.try_turn_in_angler_quest());
        assert_eq!(resumed.player.inventory.count_item(day1_fish.item_id), 1);

        // New day clears finished list and rotates quest fish.
        resumed.reset_angler_quest_for_new_day();
        assert!(resumed.world_header.angler_who_finished_today.is_empty());
        let day2_fish = resumed.active_angler_quest_fish();
        assert_ne!(day2_fish.item_id, day1_fish.item_id);

        resumed.player.inventory.slots[2] = Item::new(day2_fish.item_id, 1);
        assert!(resumed.try_turn_in_angler_quest());
        assert_eq!(resumed.player.inventory.count_item(day2_fish.item_id), 0);
        assert_eq!(
            resumed.world_header.angler_who_finished_today,
            vec!["AnglerHero".to_string()]
        );

        // Saving a reloaded world exercises PreservedHeader patching + splicing.
        let path2 = resumed.save_progress().unwrap();
        let reloaded2 = WorldStorage::load_full_from_file(&path2).unwrap();
        assert!(reloaded2.header.saved_angler);
        assert_eq!(
            reloaded2.header.angler_quest,
            resumed.world_header.angler_quest
        );
        assert_eq!(
            reloaded2.header.angler_who_finished_today,
            vec!["AnglerHero".to_string()]
        );
    }
}
