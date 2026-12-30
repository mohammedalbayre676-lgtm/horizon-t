//! Exact Terraria 1.4.5.0 vertical spritesheet frame counts (`Main.npcFrameCount` & `Main.projFrames`).
//!
//! Extracted read-only from `Terraria.exe` v1.4.5.0 (`curRelease 315`). Covers all `697` canonical
//! NPC sprites (`0..=696`) and all `1,107` canonical Projectile sprites (`0..=1106`) so every retail
//! `NPC_{id}.xnb` and `Projectile_{id}.xnb` slices crisp animated frames with zero vertical squashing.

/// Exact `Main.npcFrameCount[0..=696]` table for Terraria 1.4.5.0.
pub const NPC_FRAME_COUNT: &[u8; 697] = &[
    1, 2, 2, 3, 6, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 25, 23, 25, 21, 15, 26, 2, 10, 1, 16, 16,
    16, 3, 1, 15, 6, 1, 3, 2, 2, 21, 25, 1, 1, 1, 3, 3, 15, 3, 7, 7, 6, 5, 6, 5, 3, 3, 23, 6, 3, 6,
    6, 2, 5, 6, 5, 7, 7, 4, 5, 8, 1, 5, 1, 2, 4, 16, 5, 4, 4, 15, 16, 16, 16, 2, 4, 6, 6, 18, 16,
    1, 1, 1, 1, 1, 1, 4, 3, 1, 1, 1, 1, 1, 1, 5, 6, 7, 16, 1, 1, 25, 23, 12, 20, 21, 1, 2, 2, 3, 6,
    1, 1, 1, 15, 4, 11, 1, 23, 6, 6, 6, 1, 2, 2, 1, 3, 4, 1, 2, 1, 4, 2, 1, 15, 3, 25, 4, 5, 7, 3,
    2, 12, 12, 4, 4, 4, 8, 8, 13, 5, 6, 4, 15, 23, 3, 15, 8, 5, 4, 13, 15, 12, 4, 14, 14, 3, 2, 5,
    3, 2, 3, 23, 5, 14, 16, 5, 2, 2, 12, 3, 3, 3, 3, 2, 2, 2, 2, 2, 7, 14, 15, 16, 8, 3, 15, 15,
    16, 2, 3, 20, 25, 23, 26, 4, 4, 16, 16, 20, 20, 20, 2, 2, 2, 2, 8, 12, 3, 4, 2, 4, 25, 26, 26,
    6, 3, 3, 3, 3, 3, 5, 4, 4, 5, 4, 6, 7, 15, 4, 7, 6, 1, 1, 2, 4, 3, 5, 3, 3, 3, 4, 5, 6, 4, 2,
    1, 8, 4, 4, 1, 8, 1, 4, 15, 15, 15, 15, 15, 15, 16, 15, 15, 15, 15, 15, 3, 3, 3, 3, 3, 3, 16,
    3, 6, 12, 21, 21, 20, 16, 15, 15, 5, 5, 6, 6, 5, 2, 7, 2, 6, 6, 6, 6, 6, 15, 15, 15, 15, 15,
    11, 4, 2, 2, 3, 3, 3, 16, 15, 16, 10, 14, 12, 1, 10, 8, 3, 3, 2, 2, 2, 2, 7, 15, 15, 15, 6, 3,
    10, 10, 6, 9, 8, 9, 8, 20, 10, 6, 23, 1, 4, 24, 2, 4, 6, 6, 13, 15, 15, 15, 15, 4, 4, 26, 23,
    8, 2, 4, 4, 4, 4, 2, 2, 4, 12, 12, 9, 9, 9, 1, 9, 11, 2, 2, 9, 5, 6, 4, 18, 8, 11, 1, 4, 5, 8,
    4, 1, 1, 1, 1, 4, 2, 5, 4, 11, 5, 11, 1, 1, 1, 10, 10, 15, 8, 17, 6, 6, 1, 12, 12, 13, 15, 9,
    5, 10, 7, 7, 7, 7, 7, 7, 7, 4, 4, 16, 16, 25, 5, 7, 3, 13, 2, 6, 2, 19, 19, 19, 20, 26, 3, 1,
    1, 1, 1, 1, 16, 21, 9, 16, 7, 6, 18, 13, 20, 12, 12, 20, 6, 14, 14, 14, 14, 6, 1, 3, 25, 19,
    20, 22, 2, 4, 4, 4, 11, 9, 8, 1, 9, 1, 8, 8, 12, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 1, 6,
    9, 1, 1, 1, 1, 1, 1, 4, 1, 10, 1, 8, 4, 1, 5, 8, 8, 8, 8, 9, 9, 5, 4, 8, 16, 8, 2, 3, 3, 6, 6,
    7, 13, 4, 4, 4, 4, 1, 1, 1, 8, 25, 11, 14, 14, 14, 17, 17, 17, 5, 5, 5, 14, 14, 14, 9, 9, 9, 9,
    17, 17, 16, 16, 18, 18, 10, 10, 10, 10, 4, 1, 6, 9, 6, 4, 4, 4, 14, 4, 25, 13, 3, 7, 6, 6, 1,
    4, 4, 4, 4, 4, 4, 4, 15, 15, 8, 8, 2, 6, 15, 15, 6, 13, 5, 5, 7, 5, 14, 14, 4, 6, 21, 1, 1, 1,
    11, 12, 6, 6, 17, 6, 16, 21, 16, 23, 5, 16, 2, 28, 28, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7,
    7, 3, 4, 6, 27, 16, 2, 2, 4, 3, 4, 23, 6, 1, 1, 2, 8, 8, 14, 6, 6, 6, 6, 6, 2, 4, 14, 14, 14,
    14, 14, 14, 14, 1, 1, 13, 6, 13, 1, 3, 16, 3, 30, 3, 1,
];

/// Exact `Main.projFrames[0..=1106]` table for Terraria 1.4.5.0.
pub const PROJ_FRAME_COUNT: &[u8; 1107] = &[
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 8, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    16, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 4,
    4, 18, 18, 18, 18, 1, 1, 1, 4, 8, 10, 1, 1, 1, 1, 1, 5, 1, 5, 12, 12, 10, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 3, 1, 1, 1, 1, 1, 1, 5, 4, 1, 1, 1, 1, 1, 1, 13, 4, 6, 1, 1, 1, 1, 4, 6, 1, 1, 1, 1, 5,
    1, 1, 4, 1, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 12, 1, 8, 7, 3, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 10, 1, 1, 1,
    1, 12, 13, 1, 4, 8, 1, 11, 1, 3, 1, 1, 10, 1, 1, 1, 1, 1, 1, 1, 1, 1, 11, 4, 1, 5, 1, 1, 1, 1,
    1, 1, 3, 1, 2, 2, 1, 5, 1, 2, 1, 14, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    3, 1, 8, 1, 9, 1, 4, 4, 1, 1, 1, 6, 3, 6, 3, 3, 1, 11, 11, 11, 15, 15, 15, 1, 1, 11, 1, 1, 1,
    1, 1, 1, 1, 1, 6, 2, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 4, 4, 1, 1, 6, 1, 1, 1, 4, 1, 1, 1, 4, 3, 1, 5, 1, 1, 1, 2, 1, 4, 1, 1, 3, 1, 1, 5, 1, 1, 4,
    1, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 5, 1, 1, 1, 1, 1, 1, 8, 1, 1, 1, 1, 1,
    1, 12, 4, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1, 1, 1, 1, 1, 5, 1, 1, 1,
    1, 1, 1, 1, 21, 1, 12, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 4, 4, 1, 1, 1, 1, 1, 1, 1, 2, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1,
    1, 4, 1, 28, 4, 1, 1, 1, 1, 2, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 5, 4, 4, 7, 1, 1, 1, 1, 1, 1, 1,
    19, 1, 1, 1, 1, 1, 1, 1, 1, 1, 5, 4, 4, 1, 1, 1, 1, 1, 1, 1, 8, 1, 7, 1, 1, 1, 1, 4, 1, 6, 1,
    1, 1, 1, 1, 1, 4, 1, 1, 1, 7, 1, 9, 1, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1, 6, 6, 6, 1, 1, 4, 1, 1, 1,
    1, 1, 6, 6, 8, 4, 4, 4, 4, 4, 5, 1, 1, 1, 4, 3, 4, 8, 1, 1, 8, 1, 1, 3, 1, 1, 8, 1, 7, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1, 8, 28, 3, 3, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 5, 1, 1, 24, 5, 1, 1, 1, 1, 1, 10, 4, 4, 4, 4, 4, 1, 1, 4, 8, 1, 1, 1, 1, 4,
    1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 10, 17, 18, 1, 1, 4, 23, 1, 1, 4, 26, 3, 1, 2, 2, 1, 6, 1, 10, 12, 12, 4, 3, 1, 4, 4,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 1, 4, 19, 4, 1, 1, 14, 24, 14, 4, 4, 4, 2, 1, 4, 1, 1, 1, 4,
    1, 1, 1, 1, 11, 1, 1, 1, 1, 8, 12, 20, 3, 14, 10, 8, 3, 36, 11, 12, 15, 6, 4, 8, 6, 16, 11, 16,
    14, 14, 12, 1, 1, 1, 1, 1, 1, 12, 6, 1, 1, 1, 1, 1, 1, 6, 1, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1,
    8, 1, 1, 1, 1, 12, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 12, 1, 5, 1, 1, 11, 12, 17,
    12, 20, 1, 3, 13, 1, 1, 3, 8, 24, 8, 6, 1, 1, 1, 1, 1, 1, 1, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 16, 20, 1, 1, 10, 1, 1, 1, 1, 16, 15, 1, 1, 1, 1, 1, 1, 1, 1, 1, 11, 1, 1, 1, 1,
    1, 1, 1, 16, 1, 8, 4, 4, 5, 1, 1, 1, 1, 1, 1, 1, 1, 4, 1, 8, 1, 1, 1, 1, 1, 1, 1, 12, 1, 1, 1,
    16, 1, 1, 1, 1, 10, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 54, 28, 1, 12, 12, 1, 11, 1, 1, 1, 1, 1, 1, 7, 1,
];

/// Returns the exact vertical spritesheet frame count for a canonical Terraria `NPCID`.
///
/// Negative netIDs (e.g., Green Slime `-3`, Pinky `-4`, Black Slime `-6`) share their base NPC sprite's frame count.
#[inline]
pub const fn npc_sprite_frame_count(npc_type: i16) -> u8 {
    let base = if npc_type < 0 {
        match npc_type {
            -10..=-1 | -15..=-11 | -25..=-24 => 1, // Slime variants
            -45..=-26 => 3,                        // Zombie variants
            -55..=-46 => 2,                        // Demon Eye variants
            -65..=-56 => 42,                       // Hornet variants
            _ => 1,
        }
    } else {
        npc_type as usize
    };
    if base < NPC_FRAME_COUNT.len() {
        NPC_FRAME_COUNT[base]
    } else {
        1
    }
}

/// Returns the exact vertical spritesheet frame count for a canonical Terraria `ProjectileID`.
#[inline]
pub const fn proj_sprite_frame_count(proj_type: i16) -> u8 {
    if proj_type >= 0 && (proj_type as usize) < PROJ_FRAME_COUNT.len() {
        PROJ_FRAME_COUNT[proj_type as usize]
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::npc::Npc;
    use crate::projectile::Projectile;
    use glam::Vec2;
    use terraria_core::prelude::{EntityId, NpcId, ProjectileId, WorldPos};

    #[test]
    fn all_697_npc_and_1107_projectile_frame_counts_are_valid_and_lookup_accurately() {
        assert_eq!(NPC_FRAME_COUNT.len(), 697);
        assert_eq!(PROJ_FRAME_COUNT.len(), 1107);

        for (id, &frames) in NPC_FRAME_COUNT.iter().enumerate() {
            assert!(frames >= 1, "NPC {id} frame count must be >= 1");
            assert_eq!(npc_sprite_frame_count(id as i16), frames);
        }
        // Key canonical NPCs & negative netIDs
        assert_eq!(npc_sprite_frame_count(1), 2); // Blue Slime
        assert_eq!(npc_sprite_frame_count(-3), 2); // Green Slime netID
        assert_eq!(npc_sprite_frame_count(2), 2); // Demon Eye
        assert_eq!(npc_sprite_frame_count(3), 3); // Zombie
        assert_eq!(npc_sprite_frame_count(-26), 3); // Zombie netID
        assert_eq!(npc_sprite_frame_count(4), 6); // Eye of Cthulhu
        assert_eq!(npc_sprite_frame_count(22), 26); // Guide
        assert_eq!(npc_sprite_frame_count(9999), 1); // Out of range fallback

        for (id, &frames) in PROJ_FRAME_COUNT.iter().enumerate() {
            assert!(frames >= 1, "Projectile {id} frame count must be >= 1");
            assert_eq!(proj_sprite_frame_count(id as i16), frames);
        }
        assert_eq!(proj_sprite_frame_count(1), 1); // Wooden Arrow
        assert_eq!(proj_sprite_frame_count(34), 6); // Flamelash
        assert_eq!(proj_sprite_frame_count(72), 4); // Blue Fairy
        assert_eq!(proj_sprite_frame_count(127), 16); // Ice Sickle / multi-frame
        assert_eq!(proj_sprite_frame_count(-1), 1); // Negative fallback
        assert_eq!(proj_sprite_frame_count(9999), 1); // Out of range fallback
    }

    #[test]
    fn npc_sprite_animation_archetypes_and_frame_wrapping() {
        // 1. Town NPC (Guide, 26 frames): idle frame 0 when stationary on ground, cycles when moving
        let mut guide = Npc::new_guide(EntityId(1), WorldPos::new(100.0, 100.0));
        guide.body.on_ground = true;
        guide.body.velocity = Vec2::ZERO;
        guide.anim_frame = 5;
        guide.step_sprite_animation();
        assert_eq!(guide.anim_frame, 0);

        guide.body.velocity.x = 2.5; // fast walk (period 4)
        let mut seen = vec![false; usize::from(npc_sprite_frame_count(22))];
        for _ in 0..(26 * 4 + 4) {
            guide.step_sprite_animation();
            assert!(guide.anim_frame < 26);
            seen[usize::from(guide.anim_frame)] = true;
        }
        assert!(
            seen.iter().all(|&s| s),
            "Guide moving animation must visit and wrap all 26 frames"
        );

        // 2. Fighter (Zombie, 3 frames): idle frame 0 on ground, faster when airborne/running
        let mut zombie = Npc::new_zombie(EntityId(2), WorldPos::new(100.0, 100.0));
        zombie.body.on_ground = true;
        zombie.body.velocity = Vec2::ZERO;
        zombie.anim_frame = 2;
        zombie.step_sprite_animation();
        assert_eq!(zombie.anim_frame, 0);

        zombie.body.velocity.x = 1.4; // period 6
        for _ in 0..6 {
            zombie.step_sprite_animation();
        }
        assert_eq!(zombie.anim_frame, 1);

        // Airborne Fighter cycles faster (period 4)
        let mut air_zombie = Npc::new_zombie(EntityId(3), WorldPos::new(100.0, 100.0));
        air_zombie.body.on_ground = false;
        air_zombie.body.velocity.x = 1.4;
        for _ in 0..4 {
            air_zombie.step_sprite_animation();
        }
        assert_eq!(air_zombie.anim_frame, 1);

        // 3. Slime (2 frames): hop frame 1 when airborne, 2-frame pulse when grounded
        let mut slime = Npc::new_green_slime(EntityId(4), WorldPos::new(100.0, 100.0));
        slime.body.on_ground = false;
        slime.step_sprite_animation();
        assert_eq!(slime.anim_frame, 1);

        slime.body.on_ground = true;
        slime.body.velocity = Vec2::ZERO;
        slime.anim_frame = 0;
        slime.anim_counter = 0;
        for _ in 0..10 {
            slime.step_sprite_animation();
        }
        assert_eq!(slime.anim_frame, 1);
        for _ in 0..10 {
            slime.step_sprite_animation();
        }
        assert_eq!(slime.anim_frame, 0);

        // 4. Flyer / Boss (Eye of Cthulhu, 6 frames): continuous smooth hover loop
        let mut eoc = Npc::new_eye_of_cthulhu(EntityId(5), WorldPos::new(200.0, 200.0));
        eoc.body.velocity = Vec2::new(2.0, 0.5);
        let mut eoc_seen = [false; 6];
        for _ in 0..60 {
            eoc.step_sprite_animation();
            assert!(eoc.anim_frame < 6);
            eoc_seen[usize::from(eoc.anim_frame)] = true;
        }
        assert!(eoc_seen.iter().all(|&s| s));

        // 5. All 697 canonical NPC IDs stay strictly in bounds
        for id in 0..NPC_FRAME_COUNT.len() {
            let max_frames = npc_sprite_frame_count(id as i16);
            let mut npc = Npc::new(
                EntityId(100 + id as u32),
                NpcId(id as i32),
                WorldPos::ZERO,
                Vec2::splat(20.0),
            );
            npc.body.velocity = Vec2::new(3.0, -1.0);
            for _ in 0..16 {
                npc.step_sprite_animation();
                assert!(
                    npc.anim_frame < max_frames,
                    "NPC {id} anim_frame {} exceeded {max_frames}",
                    npc.anim_frame
                );
            }
        }
    }

    #[test]
    fn projectile_sprite_animation_advances_every_4_ticks_and_wraps() {
        // Multi-frame projectile (ID 34 has 6 frames)
        let mut proj = Projectile::new(
            EntityId(1),
            ProjectileId(34),
            WorldPos::ZERO,
            Vec2::new(4.0, 0.0),
            20,
        );
        assert_eq!(proj_sprite_frame_count(34), 6);
        assert_eq!(proj.anim_frame, 0);

        for tick in 1..=24 {
            proj.step_sprite_animation();
            let expected = ((tick / 4) % 6) as u8;
            assert_eq!(proj.anim_frame, expected, "mismatch at tick {tick}");
        }

        // Single-frame projectile (ID 1 Wooden Arrow) stays pinned to frame 0
        let mut arrow = Projectile::new_arrow(
            EntityId(2),
            EntityId(0),
            WorldPos::ZERO,
            Vec2::new(6.0, 0.0),
            10,
            2.0,
        );
        for _ in 0..20 {
            arrow.step_sprite_animation();
            assert_eq!(arrow.anim_frame, 0);
            assert_eq!(arrow.anim_counter, 0);
        }

        // Every canonical projectile 0..=1106 wraps cleanly within its frame count
        for id in 0..PROJ_FRAME_COUNT.len() {
            let max_frames = proj_sprite_frame_count(id as i16);
            let mut p = Projectile::new(
                EntityId(1000 + id as u32),
                ProjectileId(id as i32),
                WorldPos::ZERO,
                Vec2::new(2.0, 0.0),
                10,
            );
            for _ in 0..12 {
                p.step_sprite_animation();
                assert!(p.anim_frame < max_frames);
            }
        }
    }
}
