//! Shared worm health is distinct from the Eater's independently killable segments.

use crate::manager::EntityManager;
use glam::Vec2;
use std::collections::BTreeMap;
use terraria_core::prelude::{EntityId, WorldPos};

impl EntityManager {
    pub(crate) fn link_shared_life(&mut self, ids: &[EntityId]) {
        let Some(&root) = ids.first() else {
            return;
        };
        let hp = self.npcs.iter().find(|n| n.id == root).unwrap().hp;
        for (index, id) in ids.iter().enumerate() {
            let npc = self.npcs.iter_mut().find(|n| n.id == *id).unwrap();
            npc.shared_life = Some(root);
            npc.shared_health_base = hp;
            npc.hp = hp;
            npc.max_hp = hp;
            npc.predecessor = index.checked_sub(1).map(|i| ids[i]);
            npc.successor = ids.get(index + 1).copied();
        }
    }

    pub fn resolve_shared_life(&mut self, tick: u64) {
        let mut groups = BTreeMap::<EntityId, i32>::new();
        for npc in &self.npcs {
            if let Some(root) = npc.shared_life {
                let total = groups.entry(root).or_default();
                *total = total.saturating_add(npc.shared_damage_pending);
            }
        }
        let mut rewards = Vec::new();
        let mut gore_spawns = Vec::new();
        for (root, damage) in groups {
            let parent = self.npcs.iter().find(|n| n.id == root);
            let despawn = parent.is_none()
                || self
                    .npcs
                    .iter()
                    .any(|n| n.shared_life == Some(root) && !n.active && n.hp > 0);
            let hp = parent.map_or(0, |n| n.shared_health_base.saturating_sub(damage).max(0));
            if !despawn && hp == 0 {
                if let Some(parent) = parent {
                    let mut dead = parent.clone();
                    dead.shared_life = None;
                    rewards.extend(
                        dead.generate_drops(tick)
                            .into_iter()
                            .map(|item| (item, parent.body.position)),
                    );
                    gore_spawns.push((
                        parent.npc_type,
                        WorldPos(parent.body.center()),
                        if parent.boss { 8 } else { 4 },
                    ));
                }
            }
            for npc in self.npcs.iter_mut().filter(|n| n.shared_life == Some(root)) {
                npc.shared_damage_pending = 0;
                npc.shared_health_base = hp;
                npc.hp = hp;
                if despawn || hp == 0 {
                    npc.active = false;
                    npc.shared_life = None;
                    npc.loot_generated = true;
                    if despawn {
                        npc.despawned_without_loot = true;
                    }
                }
            }
        }
        for (item, position) in rewards {
            self.spawn_dropped_item(item, position, Vec2::new(0.0, -2.0));
        }
        for (npc_type, pos, count) in gore_spawns {
            self.spawn_npc_gore(npc_type, pos, count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::{ItemId, NpcId, WorldPos};
    use terraria_items::prelude::Inventory;
    use terraria_world::prelude::{TileRegistry, WorldMap};

    #[test]
    fn ordinary_worm_segments_share_damage_and_award_one_creature_drop_table() {
        for devourer in [true, false] {
            let mut manager = EntityManager::new();
            let ids = if devourer {
                manager.spawn_devourer(WorldPos::new(800.0, 800.0))
            } else {
                manager.spawn_giant_worm(WorldPos::new(800.0, 800.0), 6)
            };
            let hp = manager.npcs[0].hp;
            manager.npcs[3].take_damage(7, Vec2::ZERO);
            assert!(manager.npcs[3].generate_drops(1).is_empty());
            manager.npcs.reverse();
            manager.resolve_shared_life(1);
            assert!(manager.npcs.iter().all(|n| n.hp == hp - 7));
            let victim = manager.npcs.iter_mut().find(|n| n.id == ids[2]).unwrap();
            victim.take_damage(10000, Vec2::ZERO);
            manager.resolve_shared_life(2);
            assert!(manager.npcs.iter().all(|n| !n.active && n.hp == 0));
            if devourer {
                assert_eq!(
                    manager
                        .items
                        .iter()
                        .filter(|i| i.item.id == ItemId(69))
                        .count(),
                    1
                );
                assert_eq!(
                    manager
                        .items
                        .iter()
                        .filter(|i| i.item.id == ItemId(71))
                        .count(),
                    1
                );
            }
            let rewards = manager.items.len();
            manager.resolve_shared_life(3);
            assert_eq!(manager.items.len(), rewards);
            manager.update(
                &WorldMap::new(128, 128),
                &TileRegistry::new(),
                WorldPos::ZERO,
                &mut Inventory::new(),
                9999,
            );
            assert!(manager.npcs.is_empty());
        }
    }

    #[test]
    fn missing_worm_head_despawns_followers_without_promoting_them_or_awarding_loot() {
        let mut manager = EntityManager::new();
        let ids = manager.spawn_devourer(WorldPos::new(800.0, 800.0));
        manager.npcs.retain(|n| n.id != ids[0]);
        manager.resolve_shared_life(1);
        assert!(manager.npcs.iter().all(|n| !n.active));
        assert!(manager.items.is_empty());
    }

    #[test]
    fn zero_knockback_preserves_worm_momentum_and_eater_health_stays_independent() {
        let mut manager = EntityManager::new();
        manager.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        let head = &mut manager.npcs[0];
        head.body.velocity = Vec2::new(4.0, -3.0);
        head.take_damage(10, Vec2::ZERO);
        assert_eq!(head.body.velocity, Vec2::new(4.0, -3.0));
        manager.resolve_shared_life(1);
        assert_eq!(manager.npcs[0].hp, 140);
        assert_eq!(manager.npcs[1].hp, 150);
        assert_eq!(manager.npcs[0].npc_type, NpcId::EATER_OF_WORLDS_HEAD);
    }

    #[test]
    fn shared_life_sets_despawned_without_loot_only_on_despawn_and_emits_kill_drops_once() {
        // Missing head despawns followers with despawned_without_loot and zero loot.
        let mut missing_head = EntityManager::new();
        let ids = missing_head.spawn_devourer(WorldPos::new(800.0, 800.0));
        missing_head.npcs.retain(|n| n.id != ids[0]);
        missing_head.resolve_shared_life(1);
        missing_head.resolve_npc_death_loot(1);
        assert!(missing_head.npcs.iter().all(|n| {
            !n.active && n.shared_life.is_none() && n.loot_generated && n.despawned_without_loot
        }));
        assert!(missing_head.items.is_empty());

        // Partial inactive despawn propagates despawned_without_loot to the cohort.
        let mut escaped = EntityManager::new();
        escaped.spawn_devourer(WorldPos::new(800.0, 800.0));
        escaped.npcs[0].active = false;
        escaped.resolve_shared_life(1);
        escaped.resolve_npc_death_loot(1);
        assert!(escaped.npcs.iter().all(|n| {
            !n.active && n.shared_life.is_none() && n.loot_generated && n.despawned_without_loot
        }));
        assert!(escaped.items.is_empty());

        // Real lethal kill emits single-roll Devourer drops once without despawned_without_loot.
        let mut killed = EntityManager::new();
        let ids = killed.spawn_devourer(WorldPos::new(800.0, 800.0));
        killed
            .npcs
            .iter_mut()
            .find(|n| n.id == ids[2])
            .unwrap()
            .take_damage(10000, Vec2::ZERO);
        killed.resolve_shared_life(1);
        let after_shared = killed.items.len();
        killed.resolve_npc_death_loot(1);
        assert_eq!(killed.items.len(), after_shared);
        assert_eq!(
            killed
                .items
                .iter()
                .filter(|i| i.item.id == ItemId(69))
                .count(),
            1
        );
        assert!(killed.npcs.iter().all(|n| {
            !n.active
                && n.hp == 0
                && n.shared_life.is_none()
                && n.loot_generated
                && !n.despawned_without_loot
        }));
    }
}
