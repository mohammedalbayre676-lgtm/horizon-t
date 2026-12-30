//! Evil encounter retreat preserves live HP and never synthesizes a boss kill.
use crate::{manager::EntityManager, npc::Npc};
use glam::Vec2;
use terraria_core::prelude::{EntityId, WorldPos};

impl Npc {
    pub(crate) fn retreat_from_evil_biome(&mut self, player: WorldPos) -> bool {
        if self.biome_escape_ticks == 0 || !matches!(self.npc_type.0, 7 | 13 | 266) {
            return false;
        }
        // Clean-room descent steering; the retail trigger/depth rules are handled
        // by the application. Exact retail acceleration remains unqualified.
        self.body.velocity.x *= 0.98;
        self.body.velocity.y = (self.body.velocity.y + 0.4).min(12.0);
        if self.npc_type.0 == 266 {
            self.frame_timer += 1;
            self.animation_frame = self.frame_timer / 8 % 4;
            self.refresh_brain_mirages(player);
        } else {
            self.rotation =
                self.body.velocity.y.atan2(self.body.velocity.x) + std::f32::consts::FRAC_PI_2;
            self.tint[3] = (self.tint[3] + 0.05).min(1.0);
        }
        true
    }

    pub(crate) fn refresh_brain_mirages(&mut self, player: WorldPos) {
        self.mirage_positions.clear();
        if self.ai_state[0] == 1.0
            && (matches!(self.game_mode, 1 | 2) || (self.for_the_worthy && self.hp < self.max_hp))
        {
            let p = player.0 + Vec2::new(10.0, 21.0);
            let c = self.body.center();
            for (sx, sy) in [(-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                self.mirage_positions.push(WorldPos(
                    p + (c - p) * Vec2::new(sx, sy) - self.body.size * 0.5,
                ));
            }
        }
    }
}

impl EntityManager {
    pub fn despawn_worm_fragment(&mut self, head: EntityId) {
        let mut next = Some(head);
        let mut visited = std::collections::HashSet::new();
        while let Some(id) = next {
            if !visited.insert(id) {
                break;
            }
            let Some(npc) = self
                .npcs
                .iter_mut()
                .find(|n| n.id == id && matches!(n.npc_type.0,7..=9|13..=15))
            else {
                break;
            };
            // A pending death breaks the chain even before the normal link pass
            // promotes the surviving piece beyond it into a new head.
            if !npc.active || npc.hp <= 0 {
                break;
            }
            next = npc.successor;
            npc.active = false;
            if npc.hp > 0 {
                npc.loot_generated = true;
                npc.despawned_without_loot = true;
            }
        }
    }

    pub fn despawn_brain_encounter(&mut self, brain: EntityId) {
        for npc in &mut self.npcs {
            if npc.id == brain || (npc.npc_type.0 == 267 && npc.encounter == Some(brain)) {
                npc.active = false;
                if npc.hp > 0 {
                    npc.loot_generated = true;
                    npc.despawned_without_loot = true;
                }
            }
        }
    }

    pub(crate) fn is_offscreen_despawn_exempt(npc: &Npc) -> bool {
        if npc.town_npc && npc.homeless && npc.homeless_despawn && npc.active && npc.hp > 0 {
            return false;
        }
        !npc.active
            || npc.hp <= 0
            || npc.friendly
            || npc.town_npc
            || npc.boss
            || matches!(
                npc.npc_type.0,
                4 | 8 | 9 | 11..=15 | 35 | 36 | 68 | 266 | 267 | 422 | 493 | 507 | 517
            )
    }

    fn despawn_offscreen_npc_or_worm(&mut self, id: EntityId, kind: i32) {
        if matches!(kind, 7 | 13) {
            self.despawn_worm_fragment(id);
            return;
        }
        for npc in &mut self.npcs {
            let matches_worm = kind == 10
                && matches!(npc.npc_type.0, 10..=12)
                && (npc.id == id || npc.shared_life == Some(id) || npc.encounter == Some(id));
            if npc.id == id || matches_worm {
                npc.active = false;
                if npc.hp > 0 {
                    npc.loot_generated = true;
                    npc.despawned_without_loot = true;
                }
            }
        }
    }

    /// Terraria `NPC.CheckActive`: ordinary non-boss NPCs outside the safe screen
    /// rectangle count up to 750 off-screen ticks before silently despawning without
    /// generating loot; returning on-screen resets the timer. Entities beyond the
    /// active simulation boundary (504 x 315 tiles) despawn immediately.
    pub(crate) fn check_npc_active(
        &mut self,
        world: &terraria_world::world_map::WorldMap,
        player_pos: WorldPos,
        guest_positions: &[WorldPos],
    ) {
        let max_world_y = world.height_tiles as f32 * 16.0 + 320.0;
        let candidates: Vec<_> = self
            .npcs
            .iter()
            .filter(|n| !Self::is_offscreen_despawn_exempt(n))
            .map(|n| (n.id, n.npc_type.0, n.body.center()))
            .collect();
        let mut to_despawn = Vec::new();
        for (id, kind, center) in candidates {
            let mut within_simulation = false;
            let mut within_view = false;
            for player in std::iter::once(&player_pos).chain(guest_positions) {
                let player_center = player.0 + Vec2::new(10.0, 21.0);
                let delta = (center - player_center).abs();
                if delta.x <= 1056.0 && delta.y <= 600.0 {
                    within_simulation = true;
                    within_view = true;
                    break;
                }
                within_simulation |= delta.x <= 4032.0 && delta.y <= 2520.0;
            }
            if center.y > max_world_y || !within_simulation {
                to_despawn.push((id, kind));
                self.offscreen_despawn_ticks.remove(&id);
            } else if !within_view {
                let ticks = self.offscreen_despawn_ticks.entry(id).or_insert(0);
                *ticks = ticks.saturating_add(1);
                if *ticks >= 750 {
                    to_despawn.push((id, kind));
                    self.offscreen_despawn_ticks.remove(&id);
                }
            } else {
                self.offscreen_despawn_ticks.remove(&id);
            }
        }
        for (id, kind) in to_despawn {
            self.despawn_offscreen_npc_or_worm(id, kind);
        }
        self.offscreen_despawn_ticks.retain(|id, _| {
            self.npcs
                .iter()
                .any(|n| n.id == *id && n.active && n.hp > 0)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::NpcId;
    use terraria_world::prelude::WorldMap;

    #[test]
    fn fleeing_heads_descend_without_retargeting_and_brain_mirages_continue_updating() {
        let world = WorldMap::new(200, 200);
        for kind in [7, 13, 266] {
            let mut npc =
                Npc::new_evil_for_mode(EntityId(1), NpcId(kind), WorldPos::new(1000.0, 1000.0), 1);
            npc.biome_escape_ticks = 1;
            npc.skyblock_flight = true;
            npc.body.velocity = Vec2::ZERO;
            npc.ai_state[0] = 1.0;
            let hp = npc.hp;
            for _ in 0..30 {
                npc.update_evil_ai(WorldPos::new(1000.0, 500.0), &world);
            }
            assert!(
                npc.body.velocity.y > 0.0,
                "Retreat must override chasing a player above, including sparse flight"
            );
            assert_eq!(npc.hp, hp);
            if kind == 266 {
                assert_eq!(npc.mirage_positions.len(), 3);
            }
            npc.biome_escape_ticks = 0;
            npc.body.velocity = Vec2::ZERO;
            npc.update_evil_ai(WorldPos::new(1000.0, 500.0), &world);
            if kind != 7 {
                assert!(
                    npc.body.velocity.y < 0.0,
                    "Returning to the biome must restore the ordinary chase"
                );
            }
        }
    }

    #[test]
    fn fleeing_one_worm_fragment_preserves_the_other_split_and_does_not_generate_deaths() {
        let mut manager = EntityManager::new();
        let ids = manager.spawn_eater_of_worlds(WorldPos::new(1000.0, 1000.0));
        manager.npcs[33].take_damage(10000, Vec2::ZERO);
        manager.sync_evil_links();
        manager.despawn_worm_fragment(ids[0]);
        assert!(manager.npcs[..33]
            .iter()
            .all(|n| !n.active && n.hp > 0 && n.loot_generated));
        assert_eq!(manager.npcs[33].hp, 0);
        assert!(
            !manager.npcs[33].loot_generated,
            "A real prior death must retain its own loot pass"
        );
        assert!(manager.npcs[34..]
            .iter()
            .all(|n| n.active && n.hp == n.max_hp));
        assert!(manager.items.is_empty());
    }

    #[test]
    fn brain_despawn_removes_only_its_own_creepers_without_kill_rewards() {
        let mut manager = EntityManager::new();
        let first = manager.spawn_brain_of_cthulhu(WorldPos::new(1000.0, 1000.0));
        let second = manager.spawn_brain_of_cthulhu(WorldPos::new(1300.0, 1000.0));
        manager.despawn_brain_encounter(first);
        assert!(manager
            .npcs
            .iter()
            .filter(|n| n.encounter == Some(first))
            .all(|n| !n.active && n.hp > 0 && n.loot_generated));
        assert!(manager
            .npcs
            .iter()
            .filter(|n| n.encounter == Some(second))
            .all(|n| n.active));
        assert!(manager.items.is_empty());
    }

    #[test]
    fn retreat_stops_at_an_unprocessed_segment_death_instead_of_erasing_the_new_split() {
        let mut manager = EntityManager::new();
        let ids = manager.spawn_eater_of_worlds(WorldPos::new(1000.0, 1000.0));
        manager.npcs[33].take_damage(10000, Vec2::ZERO);
        manager.despawn_worm_fragment(ids[0]);
        assert!(manager.npcs[..33].iter().all(|n| !n.active && n.hp > 0));
        assert!(manager.npcs[34..].iter().all(|n| n.active && n.hp > 0));
        manager.sync_evil_links();
        assert_eq!(manager.npcs[34].npc_type.0, 13);
        assert_eq!(manager.npcs[34].id, ids[34]);
    }

    #[test]
    fn check_active_despawns_offscreen_ordinary_enemies_after_750_ticks_without_loot() {
        let world = WorldMap::new(400, 200);
        let mut solid = terraria_world::tile::Tile::EMPTY;
        solid.set_active(true);
        solid.tile_id = 1;
        for x in 0..400 {
            world.set_tile(terraria_core::prelude::TilePos::new(x, 64), solid);
        }
        let registry = terraria_world::prelude::TileRegistry::new();
        let mut inv = terraria_items::prelude::Inventory::new();
        let mut manager = EntityManager::new();
        let player = WorldPos::new(1000.0, 982.0);

        let slime = manager.spawn_green_slime(WorldPos::new(2200.0, 64.0 * 16.0 - 18.0));
        let town = manager.spawn_guide(WorldPos::new(2200.0, 64.0 * 16.0 - 40.0));
        manager.spawn_eye_of_cthulhu(WorldPos::new(2200.0, 1000.0));
        manager.spawn_devourer(WorldPos::new(2200.0, 1000.0));

        for _ in 0..749 {
            manager.update(&world, &registry, player, &mut inv, 9999);
            // Keep non-boss/non-town off-screen (> 1056 px X) so AI doesn't walk back in.
            for npc in &mut manager.npcs {
                if !matches!(npc.npc_type.0, 4 | 22) {
                    npc.body.position.0.x = 2200.0;
                }
            }
        }
        assert!(manager.npcs.iter().any(|n| n.id == slime));

        // Returning on-screen before tick 750 resets the timer for the slime.
        manager
            .npcs
            .iter_mut()
            .find(|n| n.id == slime)
            .unwrap()
            .body
            .position
            .0
            .x = 1200.0;
        manager.update(&world, &registry, player, &mut inv, 9999);
        assert!(manager.npcs.iter().any(|n| n.id == slime));
        // Meanwhile the Devourer ticked to 750 off-screen and despawned cleanly without loot.
        assert!(!manager.npcs.iter().any(|n| matches!(n.npc_type.0, 7..=9)));
        assert!(manager.items.is_empty());

        // Move slime back off-screen and run 749 ticks (still alive), then tick 750 (despawns).
        for tick in 1..=750 {
            if let Some(s) = manager.npcs.iter_mut().find(|n| n.id == slime) {
                s.body.position.0.x = 2200.0;
            }
            manager.update(&world, &registry, player, &mut inv, 9999);
            if tick < 750 {
                assert!(manager.npcs.iter().any(|n| n.id == slime));
            }
        }
        assert!(!manager.npcs.iter().any(|n| n.id == slime));
        assert!(manager.npcs.iter().any(|n| n.id == town));
        assert!(manager.npcs.iter().any(|n| n.npc_type.0 == 4));
        assert!(manager.items.is_empty());
    }

    #[test]
    fn homeless_despawn_town_npc_despawns_offscreen_while_housed_stays_exempt() {
        let world = WorldMap::new(400, 200);
        let mut solid = terraria_world::tile::Tile::EMPTY;
        solid.set_active(true);
        solid.tile_id = 1;
        for x in 0..400 {
            world.set_tile(terraria_core::prelude::TilePos::new(x, 64), solid);
        }
        let registry = terraria_world::prelude::TileRegistry::new();
        let mut inv = terraria_items::prelude::Inventory::new();
        let mut manager = EntityManager::new();
        let player = WorldPos::new(1000.0, 982.0);

        let housed = manager.spawn_dryad(WorldPos::new(2200.0, 64.0 * 16.0 - 40.0));
        if let Some(d) = manager.npcs.iter_mut().find(|n| n.id == housed) {
            d.homeless = false;
            d.homeless_despawn = true;
        }
        let homeless_transient = manager.spawn_merchant(WorldPos::new(2200.0, 64.0 * 16.0 - 40.0));
        if let Some(m) = manager.npcs.iter_mut().find(|n| n.id == homeless_transient) {
            m.homeless = true;
            m.homeless_despawn = true;
        }
        let homeless_persistent = manager.spawn_guide(WorldPos::new(2200.0, 64.0 * 16.0 - 40.0));

        for _ in 0..750 {
            for npc in &mut manager.npcs {
                npc.body.position.0.x = 2200.0;
            }
            manager.update(&world, &registry, player, &mut inv, 9999);
        }

        assert!(manager.npcs.iter().any(|n| n.id == housed));
        assert!(manager.npcs.iter().any(|n| n.id == homeless_persistent));
        assert!(!manager.npcs.iter().any(|n| n.id == homeless_transient));
        assert!(manager.items.is_empty());
    }
}
