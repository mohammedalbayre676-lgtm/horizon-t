use crate::manager::EntityManager;
use crate::npc::Npc;

impl Npc {
    pub(crate) fn apply_worthy_rules(&mut self, enabled: bool) {
        if !enabled || self.for_the_worthy {
            return;
        }
        self.for_the_worthy = true;
        if matches!(self.npc_type.0, 13..=15) {
            self.defense += 2;
        }
        let size = match self.npc_type.0 {
            13 => 1.35,
            14 | 15 => 1.4,
            266 => 1.1,
            _ => 1.0,
        };
        let center = self.body.center();
        self.visual_scale *= size;
        self.body.size *= size;
        self.body.position.0 = center - self.body.size * 0.5;
        if self.npc_type.0 == 266 {
            self.defense += 7;
            self.damage = (self.damage as f32 * 1.2).round() as i32;
        }
    }

    pub(crate) fn set_worthy_eater_encounter(&mut self, alive: bool) {
        if !self.for_the_worthy || self.npc_type.0 != 6 {
            return;
        }
        self.worthy_spitter = alive;
        if alive == self.worthy_encounter_bonus {
            return;
        }
        self.worthy_encounter_bonus = alive;
        self.spit_ticks = 0;
        let previous_max = self.max_hp.max(1);
        self.max_hp = if alive {
            self.max_hp * 3 / 2
        } else {
            self.max_hp * 2 / 3
        };
        self.hp = ((i64::from(self.hp) * i64::from(self.max_hp) / i64::from(previous_max)) as i32)
            .max(i32::from(self.hp > 0));
        self.defense += if alive { 2 } else { -2 };
    }
}

impl EntityManager {
    pub(crate) fn apply_worthy_spawn_rules(&self, npc: &mut Npc) {
        npc.constant_world = self.constant_world;
        npc.skyblock_flight = self.skyblock_flight;
        npc.world_surface = self.world_surface;
        npc.apply_worthy_rules(self.for_the_worthy);
        npc.apply_remix_rules(self.remix_world);
        if let Some(factor) = self.difficulty_factor {
            npc.apply_evil_difficulty_factor(factor);
        }
        if self.celebration_world && !self.for_the_worthy && matches!(npc.npc_type.0, 13..=15) {
            npc.visual_scale *= 0.5;
            npc.body.size *= 0.5;
        }
        npc.set_worthy_eater_encounter(
            self.npcs
                .iter()
                .any(|n| n.active && n.hp > 0 && matches!(n.npc_type.0, 13..=15)),
        );
        if npc.for_the_worthy && npc.npc_type.0 == 666 {
            npc.dont_take_damage = npc.body.center().y < npc.world_surface * 16.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use terraria_core::prelude::{NpcId, WorldPos};
    use terraria_world::world_map::WorldMap;
    #[test]
    fn worthy_split_defenses_and_released_big_eater_are_preserved_once() {
        let mut manager = EntityManager::new();
        manager.game_mode = 1;
        manager.for_the_worthy = true;
        let ids = manager.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
        assert_eq!(manager.npcs[0].defense, 6);
        assert_eq!(manager.npcs[1].defense, 8);
        manager.npcs[20].take_damage(10000, Vec2::ZERO);
        manager.sync_evil_links();
        assert_eq!(manager.npcs[19].defense, 12);
        assert_eq!(manager.npcs[21].defense, 6);
        manager.npcs[0].take_damage(10000, Vec2::ZERO);
        manager.resolve_npc_death_loot(1);
        let released: Vec<_> = manager.npcs.iter().filter(|n| n.worthy_spitter).collect();
        assert_eq!(released.len(), 1);
        assert_eq!(released[0].variant_net_id, Some(NpcId(-12)));
        assert_eq!((released[0].hp, released[0].defense), (138, 11));
        assert_eq!(ids.len(), 72);
        manager.resolve_npc_death_loot(1);
        assert_eq!(manager.npcs.iter().filter(|n| n.worthy_spitter).count(), 1);
    }

    #[test]
    fn worthy_spit_can_fire_underground_but_walls_still_block_body_segments() {
        for wall in [false, true] {
            let world = WorldMap::new(128, 128);
            let mut manager = EntityManager::new();
            manager.for_the_worthy = true;
            manager.game_mode = 1;
            manager.spawn_evil_enemy(NpcId(14), WorldPos::new(800.0, 800.0));
            let npc = &mut manager.npcs[0];
            npc.world_surface = 40.0;
            if wall {
                let mut t = terraria_world::tile::Tile::EMPTY;
                t.wall_id = 1;
                world.set_tile(terraria_core::coords::TilePos::new(51, 51), t);
            }
            for _ in 0..5000 {
                npc.update_evil_ai(WorldPos::new(950.0, 800.0), &world);
            }
            assert_eq!(npc.pending_spawns.is_empty(), wall);
        }
    }

    #[test]
    fn celebration_halves_all_worm_hitboxes_and_worthy_overrides_the_size_rule() {
        for worthy in [false, true] {
            let mut manager = EntityManager::new();
            manager.celebration_world = true;
            manager.for_the_worthy = worthy;
            manager.spawn_eater_of_worlds(WorldPos::new(800.0, 800.0));
            for n in &manager.npcs {
                let factor = if worthy {
                    if n.npc_type.0 == 13 {
                        1.35
                    } else {
                        1.4
                    }
                } else {
                    0.5
                };
                assert_eq!(n.visual_scale, factor);
                assert!((n.body.size - Vec2::splat(38.0 * factor)).length() < 0.001);
            }
        }
    }

    #[test]
    fn worthy_enemy_bonus_and_spitting_start_for_existing_eaters_and_end_without_healing() {
        let mut m = EntityManager::new();
        m.for_the_worthy = true;
        m.game_mode = 1;
        let eater = m.spawn_evil_enemy(NpcId(6), WorldPos::new(800.0, 800.0));
        assert_eq!(m.npcs[0].max_hp, 80);
        m.npcs[0].hp = 40;
        m.spawn_eater_of_worlds(WorldPos::new(1000.0, 800.0));
        m.sync_evil_links();
        let n = m.npcs.iter_mut().find(|n| n.id == eater).unwrap();
        assert_eq!((n.hp, n.max_hp, n.defense), (60, 120, 10));
        assert!(n.worthy_spitter);
        let world = WorldMap::new(160, 160);
        for _ in 0..120 {
            n.update_evil_ai(WorldPos::new(900.0, 800.0), &world);
        }
        assert_eq!(n.pending_spawns.len(), 2);
        assert!(n
            .pending_spawns
            .iter()
            .all(|s| (s.2.length() - 5.0).abs() < 0.001));
        for n in m.npcs.iter_mut().filter(|n| n.boss) {
            n.active = false;
        }
        m.sync_evil_links();
        let n = m.npcs.iter().find(|n| n.id == eater).unwrap();
        assert_eq!((n.hp, n.max_hp, n.defense), (40, 80, 8));
        assert!(!n.worthy_spitter);
    }

    #[test]
    fn worthy_spit_is_indestructible_only_above_the_surface_and_size_rules_are_idempotent() {
        let world = WorldMap::new(160, 160);
        let mut m = EntityManager::new();
        m.for_the_worthy = true;
        m.world_surface = 50.0;
        m.spawn_evil_enemy(NpcId(666), WorldPos::new(800.0, 600.0));
        let spit = &mut m.npcs[0];
        assert!(spit.dont_take_damage);
        assert!(!spit.take_damage(10000, Vec2::ZERO));
        assert_eq!(spit.hp, 1);
        spit.body.position.0.y = 900.0;
        spit.update_evil_ai(WorldPos::new(1000.0, 900.0), &world);
        assert!(!spit.dont_take_damage);
        assert!(spit.take_damage(1, Vec2::ZERO));
        let mut brain = Npc::new_evil(
            terraria_core::prelude::EntityId(99),
            NpcId(266),
            WorldPos::new(800.0, 800.0),
        );
        let center = brain.body.center();
        brain.apply_worthy_rules(true);
        assert_eq!(brain.visual_scale, 1.1);
        assert!((brain.body.center() - center).length() < 0.001);
        let size = brain.body.size;
        brain.apply_worthy_rules(true);
        assert_eq!(brain.body.size, size);
    }
}
