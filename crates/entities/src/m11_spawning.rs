//! Runtime selection for the existing pre-Hardmode event and Jungle actors.
//! Jungle weights remain the current clean-room approximation.
use crate::{manager::EntityManager, npc::Npc, spawn_schedule};
use terraria_core::prelude::{TilePos, WorldPos};
use terraria_world::biome::BiomeType;

impl EntityManager {
    pub(crate) fn m11_spawn_candidate(
        &mut self,
        ground: TilePos,
        tile_id: u16,
        biome: BiomeType,
        underground: bool,
        daytime: bool,
        roll: u64,
    ) -> Option<Npc> {
        let jungle = biome == BiomeType::Jungle;
        let kind = if self.goblin_army {
            spawn_schedule::goblin_army_wave_pool(roll)
        } else if self.blood_moon && !daytime && !underground {
            spawn_schedule::blood_moon_surface_pool(roll, self.crimson)
        } else if jungle {
            spawn_schedule::jungle_ground_pool(tile_id, underground, daytime, roll)?
        } else {
            return None;
        };
        let id = self.next_entity_id();
        let pos = WorldPos::new(ground.x as f32 * 16.0, ground.y as f32 * 16.0);
        let mut npc = match kind.0 {
            26 => Npc::new_goblin_peon(id, pos),
            27 => Npc::new_goblin_thief(id, pos),
            28 => Npc::new_goblin_warrior(id, pos),
            29 => Npc::new_goblin_sorcerer(id, pos),
            111 => Npc::new_goblin_archer(id, pos),
            489 => Npc::new_blood_zombie(id, pos),
            490 => Npc::new_drippler(id, pos),
            53 => Npc::new_the_groom(id, pos),
            536 => Npc::new_the_bride(id, pos),
            2 => Npc::new_demon_eye(id, pos),
            3 => Npc::new_zombie(id, pos),
            1 => Npc::new_jungle_slime(id, pos),
            42 => Npc::new_hornet_with_variant(id, pos, None, 0),
            43 => Npc::new_man_eater(id, pos, ground),
            56 => Npc::new_snatcher(id, pos, ground),
            51 => Npc::new_jungle_bat(id, pos),
            52 => Npc::new_doctor_bones(id, pos),
            204 => Npc::new_spiked_jungle_slime(id, pos),
            219 => Npc::new_lac_beetle(id, pos),
            _ => return None,
        };
        if npc.body.gravity == 0.0 || npc.no_tile_collide {
            npc.body.position.0.y -= npc.body.size.y + 40.0;
        }
        Some(npc)
    }
}
