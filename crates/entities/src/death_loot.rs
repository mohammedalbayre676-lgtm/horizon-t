//! Death rewards are resolved once, after shared health and split cleanup.

use crate::manager::EntityManager;
use crate::npc_drops_catalog::{lookup_npc_drop_rules, roll_catalog_npc_drops};
use glam::Vec2;
use std::collections::{HashMap, HashSet};
use terraria_core::prelude::{EntityId, ItemId, WorldPos};
use terraria_items::prelude::Item;

impl EntityManager {
    pub fn resolve_npc_death_loot(&mut self, tick: u64) {
        // The application calls this before EntityManager::update. Specialized
        // rewards must win before the generic fallback marks the death looted.
        self.resolve_m11_death_loot(tick);
        let mut final_segments = HashMap::<EntityId, EntityId>::new();
        for npc in self
            .npcs
            .iter()
            .filter(|n| n.hp <= 0 && !n.loot_generated && matches!(n.npc_type.0, 13..=15))
        {
            let encounter = npc.encounter.unwrap_or(npc.id);
            if !self.npcs.iter().any(|n| {
                n.active
                    && n.hp > 0
                    && !n.despawned_without_loot
                    && matches!(n.npc_type.0, 13..=15)
                    && n.encounter.unwrap_or(n.id) == encounter
            }) {
                final_segments
                    .entry(encounter)
                    .and_modify(|id| *id = (*id).max(npc.id))
                    .or_insert(npc.id);
            }
        }
        let mut rewards = Vec::new();
        let mut gore_spawns = Vec::new();
        let mut released_eaters = Vec::new();
        let player_luck = self.player_luck;
        for npc in self
            .npcs
            .iter_mut()
            .filter(|n| n.hp <= 0 && !n.loot_generated && n.shared_life.is_none())
        {
            let mut drops = npc.generate_drops(tick);
            // Roll authentic Terraria 1.4.5.0 ItemDropDatabase catalog drops for all regular
            // enemies and catalog NPCs while preserving bespoke boss/event/progression tables.
            let has_bespoke_boss_drops = matches!(npc.npc_type.0, 4 | 13..=15 | 35 | 266 | 267);
            if !npc.despawned_without_loot && !has_bespoke_boss_drops {
                let catalog_id = npc
                    .variant_net_id
                    .and_then(|nid| i16::try_from(nid.0).ok())
                    .filter(|&id| !lookup_npc_drop_rules(id).is_empty())
                    .or_else(|| i16::try_from(npc.npc_type.0).ok());
                if let Some(cid) = catalog_id {
                    let is_expert = matches!(npc.game_mode, 1 | 2);
                    let is_master = npc.game_mode == 2;
                    let drop_seed = tick ^ u64::from(npc.id.0).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let existing_ids: HashSet<ItemId> = drops.iter().map(|i| i.id).collect();
                    for (item_id, stack) in
                        roll_catalog_npc_drops(cid, is_expert, is_master, player_luck, drop_seed)
                    {
                        if !existing_ids.contains(&item_id) {
                            drops.push(Item::new(item_id, stack));
                        }
                    }
                }
            }
            if npc.for_the_worthy && npc.npc_type.0 == 13 {
                released_eaters.push(npc.body.position);
            }
            // The final Expert/Master segment's money is paid by its bag. All
            // earlier segments pay their coins immediately, including split heads.
            let encounter = npc.encounter.unwrap_or(npc.id);
            if matches!(npc.game_mode, 1 | 2) && final_segments.get(&encounter) == Some(&npc.id) {
                drops.retain(|item| !matches!(item.id.0, 71..=74));
            }
            rewards.extend(drops.into_iter().map(|item| (item, npc.body.position)));
            if !npc.despawned_without_loot {
                let gore_count = if npc.boss { 8 } else { 4 };
                gore_spawns.push((npc.npc_type, WorldPos(npc.body.center()), gore_count));
            }
            npc.loot_generated = true;
            npc.active = false;
        }
        for (item, pos) in rewards {
            self.spawn_dropped_item(item, pos, Vec2::new(0.0, -2.5));
        }
        for (npc_type, pos, count) in gore_spawns {
            self.spawn_npc_gore(npc_type, pos, count);
        }
        for pos in released_eaters {
            self.spawn_evil_enemy(terraria_core::prelude::NpcId(-12), pos);
            self.npcs.last_mut().unwrap().worthy_spitter = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{ItemId, WorldPos};

    #[test]
    fn general_resolver_before_update_preserves_specialized_boss_rewards_once() {
        use terraria_items::inventory::Inventory;
        use terraria_world::prelude::{TileRegistry, WorldMap};
        let world = WorldMap::new(200, 180);
        let registry = TileRegistry::new();
        for mode in 0..=2 {
            for kind in [50, 222, 668] {
                let mut manager = EntityManager::new();
                manager.game_mode = mode;
                let pos = WorldPos::new(2000.0, 1200.0);
                let id = match kind {
                    50 => manager.spawn_king_slime(pos),
                    222 => manager.spawn_queen_bee(pos),
                    _ => manager.spawn_deerclops(pos),
                };
                let boss = manager.npcs.iter_mut().find(|n| n.id == id).unwrap();
                boss.hp = 0;
                boss.active = false;
                manager.resolve_npc_death_loot(1234);
                let reward = ItemId(match (kind, mode) {
                    (50, 0) => 998,
                    (222, 0) => 2431,
                    (668, 0) => 73,
                    (50, _) => 3318,
                    (222, _) => 3322,
                    _ => 5111,
                });
                assert!(
                    manager.items.iter().any(|d| d.item.id == reward),
                    "Specialized reward {reward:?} lost for NPC {kind} mode {mode}"
                );
                let before: Vec<_> = manager.items.iter().map(|d| d.item).collect();
                manager.update(
                    &world,
                    &registry,
                    WorldPos::new(500.0, 500.0),
                    &mut Inventory::new(),
                    9999,
                );
                manager.resolve_npc_death_loot(1235);
                assert_eq!(
                    manager.items.iter().map(|d| d.item).collect::<Vec<_>>(),
                    before
                );
            }
        }
    }

    #[test]
    fn fractional_and_legendary_eater_coins_keep_precision_without_duplicating_final_bag_money() {
        let value = |items: Vec<terraria_items::item::Item>| {
            items
                .into_iter()
                .map(|item| {
                    i64::from(item.stack)
                        * match item.id.0 {
                            71 => 1,
                            72 => 100,
                            73 => 10_000,
                            74 => 1_000_000,
                            _ => 0,
                        }
                })
                .sum::<i64>()
        };
        for (factor, expected) in [(1.1, 61_640), (3.5, 172_800), (4.0, 201_600)] {
            let mut m = EntityManager::new();
            m.set_difficulty_factor(factor);
            m.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
            for n in &mut m.npcs {
                n.take_damage(10000, Vec2::ZERO);
            }
            m.resolve_npc_death_loot(1);
            let mut coins = value(m.items.iter().map(|d| d.item).collect());
            if factor >= 2.0 {
                coins += value(terraria_items::loot::evil_boss_bag_rewards_for_factor(
                    false, factor, 17,
                ));
            }
            assert_eq!(coins, expected);
            let count = m.items.len();
            m.resolve_npc_death_loot(2);
            assert_eq!(m.items.len(), count);
        }
    }

    #[test]
    fn partial_eater_kills_pay_coins_once_and_complete_encounters_do_not_duplicate_bag_money() {
        for (mode, expected) in [(0, 53600), (1, 144000), (2, 144000)] {
            let mut manager = EntityManager::new();
            manager.game_mode = mode;
            manager.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
            manager.npcs[0].take_damage(10000, Vec2::ZERO);
            manager.resolve_npc_death_loot(1);
            let partial = manager
                .items
                .iter()
                .filter(|i| i.item.id == ItemId(72))
                .map(|i| i.item.stack * 100)
                .sum::<i32>();
            assert_eq!(partial, if mode == 0 { 800 } else { 2000 });
            let count = manager.items.len();
            manager.resolve_npc_death_loot(1);
            assert_eq!(manager.items.len(), count);
            for npc in &mut manager.npcs {
                npc.take_damage(10000, Vec2::ZERO);
            }
            manager.resolve_npc_death_loot(2);
            let mut total = manager
                .items
                .iter()
                .filter(|i| i.item.id == ItemId(72))
                .map(|i| i.item.stack * 100)
                .sum::<i32>();
            if mode > 0 {
                total += terraria_items::loot::evil_boss_bag_rewards(false, mode == 2, 17)
                    .iter()
                    .filter(|i| i.id == ItemId(72))
                    .map(|i| i.stack * 100)
                    .sum::<i32>();
            }
            assert_eq!(total, expected);
            let count = manager.items.len();
            manager.resolve_npc_death_loot(3);
            assert_eq!(manager.items.len(), count);
        }
    }

    #[test]
    fn retreated_split_does_not_suppress_final_segment_coin_strip_or_duplicate_bag_money() {
        let mut manager = EntityManager::new();
        manager.game_mode = 1;
        let ids = manager.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        assert_eq!(ids.len(), 72);
        // Kill middle segment to split into front (0..35) and rear (36..72) worms.
        manager
            .npcs
            .iter_mut()
            .find(|n| n.id == ids[35])
            .unwrap()
            .take_damage(10000, Vec2::ZERO);
        manager.sync_evil_links();
        manager.resolve_npc_death_loot(1);
        // Retreat the front fragment without loot, leaving its hp > 0 record in npcs.
        manager.despawn_worm_fragment(ids[0]);
        assert!(manager.npcs[..35]
            .iter()
            .all(|n| !n.active && n.hp > 0 && n.despawned_without_loot));
        // Kill the remaining rear fragment before EntityManager::update removes retreated NPCs.
        for npc in manager
            .npcs
            .iter_mut()
            .filter(|n| ids[36..].contains(&n.id))
        {
            npc.take_damage(10000, Vec2::ZERO);
        }
        manager.resolve_npc_death_loot(2);
        let segment_coins: i32 = manager
            .items
            .iter()
            .filter(|i| i.item.id == ItemId(72))
            .map(|i| i.item.stack * 100)
            .sum();
        // 1 split victim (ids[35]) + 35 non-final rear segments (ids[36..71]); ids[71] is stripped.
        assert_eq!(segment_coins, 36 * 2000);
        let bag_coins: i32 = terraria_items::loot::evil_boss_bag_rewards(false, false, 17)
            .iter()
            .filter(|i| i.id == ItemId(72))
            .map(|i| i.stack * 100)
            .sum();
        assert_eq!(segment_coins + bag_coins, 37 * 2000);
        let count = manager.items.len();
        manager.resolve_npc_death_loot(3);
        assert_eq!(manager.items.len(), count);
    }

    #[test]
    fn resolve_npc_death_loot_rolls_catalog_drops_for_regular_and_variant_npcs() {
        // Tim (45) has a guaranteed Wizard Hat (238) drop in NPC_DROPS_CATALOG and no bespoke handler.
        let mut manager = EntityManager::new();
        let tim_id = manager.next_entity_id();
        let mut tim =
            crate::npc::Npc::from_catalog(tim_id, 45, WorldPos::new(600.0, 600.0)).unwrap();
        tim.hp = 0;
        manager.npcs.push(tim);

        // Pinky (-4) has guaranteed 25..=50 Pink Gel (3111) keyed by negative NetID.
        let pinky_id = manager.next_entity_id();
        let mut pinky =
            crate::npc::Npc::from_catalog(pinky_id, -4, WorldPos::new(640.0, 600.0)).unwrap();
        pinky.hp = 0;
        manager.npcs.push(pinky);

        manager.resolve_npc_death_loot(77);
        assert!(
            manager
                .items
                .iter()
                .any(|d| d.item.id == ItemId(238) && d.item.stack == 1),
            "Tim must drop guaranteed Wizard Hat (238) from NPC_DROPS_CATALOG"
        );
        assert!(
            manager
                .items
                .iter()
                .any(|d| d.item.id == ItemId(3111) && (25..=50).contains(&d.item.stack)),
            "Pinky (-4) must drop guaranteed 25..=50 Pink Gel (3111) from NPC_DROPS_CATALOG"
        );

        // Idempotent second call must not duplicate drops.
        let count = manager.items.len();
        manager.resolve_npc_death_loot(78);
        assert_eq!(manager.items.len(), count);
    }
}
