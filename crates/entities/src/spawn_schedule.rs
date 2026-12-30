//! Audited ordinary pre-Hardmode evil surface spawn scheduling.
use terraria_core::prelude::NpcId;
use terraria_world::biome::BiomeType;

#[derive(Clone, Copy)]
pub struct SpawnContext {
    pub biome: BiomeType,
    pub meteorite: bool,
    pub surface_layer: i32,
    pub is_daytime: bool,
    pub recently_active: bool,
    pub shadow_candle: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SpawnSchedule {
    pub denominator: u64,
    pub max_spawns: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct ScheduleContext {
    pub biome: BiomeType,
    pub is_daytime: bool,
    pub is_underground: bool,
    pub is_dungeon: bool,
    pub is_meteorite: bool,
    pub is_graveyard: bool,
    pub hard_mode: bool,
    pub worthy: bool,
    pub remix: bool,
    pub town_npcs_near: usize,
    pub shadow_candle: bool,
    pub occupied: f32,
}

fn apply_low_population_ramp(mut denominator: u64, max_spawns: u32, occupied: f32) -> u64 {
    if max_spawns == 0 {
        return denominator;
    }
    let below = |tenths| occupied < (max_spawns * tenths) as f32 / 10.0;
    let numerator = if below(2) {
        6
    } else if below(4) {
        7
    } else if below(6) {
        8
    } else if below(8) {
        9
    } else {
        10
    };
    denominator = denominator * numerator / 10;
    let second = if below(2) {
        7
    } else if below(4) {
        9
    } else {
        10
    };
    (denominator * second / 10).max(1)
}

impl SpawnSchedule {
    pub(crate) fn evil_surface(day: bool, worthy: bool, occupied: f32) -> Self {
        let mut denominator = if day { 390 } else { 234 };
        let mut max_spawns = if day { 6 } else { 7 };
        if worthy {
            denominator = denominator * 8 / 10;
            max_spawns = max_spawns * 12 / 10;
        }
        denominator = apply_low_population_ramp(denominator, max_spawns, occupied);
        Self {
            denominator,
            max_spawns,
        }
    }

    /// General schedule covering Forest, Underground, Cavern, Dungeon, Meteorite,
    /// Graveyard, Remix, Hardmode, Worthy, and Town/Shadow Candle modifiers.
    pub(crate) fn for_context(ctx: ScheduleContext) -> Self {
        let evil_biome = matches!(ctx.biome, BiomeType::Corruption | BiomeType::Crimson);
        let (mut denominator, mut max_spawns) = if ctx.is_meteorite {
            (if ctx.hard_mode { 90 } else { 100 }, 8)
        } else if !ctx.is_underground && evil_biome {
            let base = if ctx.is_daytime { 390 } else { 234 };
            let cap = if ctx.is_daytime { 6 } else { 7 };
            if ctx.hard_mode || ctx.remix {
                (base * 85 / 100, cap + 1)
            } else {
                (base, cap)
            }
        } else if ctx.is_dungeon {
            (240, 8)
        } else if ctx.biome == BiomeType::Underworld {
            (140, 10)
        } else if ctx.biome == BiomeType::Jungle {
            if ctx.is_underground {
                (180, 9)
            } else if ctx.is_daytime {
                (360, 7)
            } else {
                (240, 8)
            }
        } else if ctx.is_underground {
            if evil_biome {
                (270, 7)
            } else {
                (390, 6)
            }
        } else if ctx.is_daytime {
            (600, 5)
        } else {
            (360, 6)
        };

        if ctx.is_graveyard {
            denominator = denominator * 8 / 10;
            max_spawns += 1;
        }
        if ctx.remix && ctx.is_underground {
            denominator = denominator * 85 / 100;
            max_spawns += 1;
        }
        if ctx.worthy {
            denominator = denominator * 8 / 10;
            max_spawns = max_spawns * 12 / 10;
        }
        if !ctx.shadow_candle {
            match ctx.town_npcs_near {
                0 => {}
                1 => {
                    denominator = denominator * 3 / 2;
                    max_spawns = (max_spawns * 8 / 10).max(1);
                }
                2 => {
                    denominator *= 2;
                    max_spawns = (max_spawns / 2).max(1);
                }
                _ => {
                    max_spawns = 0;
                }
            }
        }
        denominator = apply_low_population_ramp(denominator, max_spawns, ctx.occupied);
        Self {
            denominator,
            max_spawns,
        }
    }

    /// Blood Moon event schedule: 2x spawn rate, 1.8x max spawns, and town NPC
    /// suppression is completely disabled.
    #[allow(dead_code)]
    pub(crate) fn blood_moon(ctx: ScheduleContext) -> Self {
        let (mut denominator, mut max_spawns) = if ctx.biome == BiomeType::Jungle {
            if ctx.is_underground {
                (90, 16)
            } else {
                (120, 14)
            }
        } else if ctx.is_underground {
            (150, 12)
        } else {
            // Normal surface night denominator is 360 -> halved to 180!
            // Normal surface night max_spawns is 6 -> 1.8x is ~10!
            (180, 10)
        };

        if ctx.is_graveyard {
            denominator = denominator * 8 / 10;
            max_spawns += 1;
        }
        if ctx.worthy {
            denominator = denominator * 8 / 10;
            max_spawns = max_spawns * 12 / 10;
        }
        // Notice: Town NPCs DO NOT suppress spawns during a Blood Moon!
        denominator = apply_low_population_ramp(denominator, max_spawns, ctx.occupied);
        Self {
            denominator,
            max_spawns,
        }
    }

    /// Goblin Army invasion schedule: rapid wave spawn cadence (denominator ~100)
    /// with max capacity 12, completely ignoring town NPC presence.
    #[allow(dead_code)]
    pub(crate) fn goblin_army(occupied: f32) -> Self {
        let denominator = apply_low_population_ramp(100, 12, occupied);
        Self {
            denominator,
            max_spawns: 12,
        }
    }

    /// Unified dispatcher covering standard context, Blood Moon, and Goblin Army events.
    #[allow(dead_code)]
    pub(crate) fn for_context_ext(
        ctx: ScheduleContext,
        is_blood_moon: bool,
        is_goblin_army: bool,
    ) -> Self {
        if is_goblin_army {
            Self::goblin_army(ctx.occupied)
        } else if is_blood_moon {
            Self::blood_moon(ctx)
        } else {
            Self::for_context(ctx)
        }
    }

    pub(crate) fn permits(self, occupied: f32, roll: u64) -> bool {
        self.max_spawns > 0
            && occupied < self.max_spawns as f32
            && roll.is_multiple_of(self.denominator)
    }
}

/// Selects an NPC ID for natural ground spawns in the Jungle biome.
#[allow(dead_code)]
pub fn jungle_ground_pool(
    tile_id: u16,
    is_underground: bool,
    is_daytime: bool,
    roll: u64,
) -> Option<NpcId> {
    if !is_underground {
        // Surface Jungle: Jungle Grass (Tile 60) or Mud (Tile 59)
        if tile_id == 60 || tile_id == 59 {
            // Rare Doctor Bones spawn at night (1 in 50)
            if !is_daytime && roll.is_multiple_of(50) {
                return Some(NpcId(52)); // Doctor Bones
            }
            return match roll % 10 {
                0..=2 => Some(NpcId(56)), // Snatcher (30%)
                3..=4 => Some(NpcId(51)), // Jungle Bat (20%)
                _ => Some(NpcId(1)),      // Jungle Slime (50%, NetID -10)
            };
        }
    } else {
        // Underground Jungle: Hornets, Man Eaters, Spiked Jungle Slimes, Bats, Lac Beetles
        return match roll % 20 {
            0..=5 => Some(NpcId(42)),    // Hornet (30%)
            6..=10 => Some(NpcId(43)),   // Man Eater (25%)
            11..=15 => Some(NpcId(204)), // Spiked Jungle Slime (25%)
            16..=18 => Some(NpcId(51)),  // Jungle Bat (15%)
            _ => Some(NpcId(219)),       // Lac Beetle (5%, rare)
        };
    }
    None
}

/// Selects an NPC ID for water spawns in the Jungle.
#[allow(dead_code)]
pub fn jungle_water_pool(_roll: u64) -> NpcId {
    NpcId(58) // Piranha
}

/// Selects an NPC ID for surface ground spawns during a Blood Moon.
#[allow(dead_code)]
pub fn blood_moon_surface_pool(roll: u64, _crimson: bool) -> NpcId {
    // Sequential independent rolls: rare wedding enemies, then the 2/5 blood
    // enemy group, then ordinary night actors. Bunny transformations belong to
    // existing critters; fishing enemies do not belong to this ground pool.
    if roll.is_multiple_of(300) {
        return NpcId(53);
    }
    let roll = roll / 300;
    if roll.is_multiple_of(300) {
        return NpcId(536);
    }
    let roll = roll / 300;
    if roll % 5 < 2 {
        NpcId(if (roll / 5).is_multiple_of(2) {
            489
        } else {
            490
        })
    } else {
        NpcId(if (roll / 5).is_multiple_of(2) { 3 } else { 2 })
    }
}

/// Selects an NPC ID for water/fishing spawns during a Blood Moon.
#[allow(dead_code)]
pub fn blood_moon_water_pool(roll: u64, crimson: bool) -> NpcId {
    match roll % 10 {
        0..=5 => {
            if crimson {
                NpcId(465) // Vicious Goldfish (60%)
            } else {
                NpcId(57) // Corrupt Goldfish (60%)
            }
        }
        6..=7 => NpcId(586), // Zombie Merman (20%)
        _ => NpcId(587),     // Wandering Eye Fish (20%)
    }
}

/// Selects an NPC ID from the Goblin Army invasion wave pool.
#[allow(dead_code)]
pub fn goblin_army_wave_pool(roll: u64) -> NpcId {
    if roll.is_multiple_of(9) {
        return NpcId(29);
    }
    let roll = roll / 9;
    if roll.is_multiple_of(5) {
        return NpcId(26);
    }
    let roll = roll / 5;
    if roll.is_multiple_of(3) {
        return NpcId(111);
    }
    let roll = roll / 3;
    if roll.is_multiple_of(3) {
        NpcId(27)
    } else {
        NpcId(28)
    }
}

/// Selects an NPC ID from the Underworld (Hell) enemy pool.
pub fn underworld_pool(roll: u64) -> NpcId {
    match roll % 100 {
        0..=29 => NpcId(24),  // Fire Imp (30%)
        30..=54 => NpcId(59), // Lava Slime (25%)
        55..=79 => NpcId(60), // Hellbat (25%)
        80..=94 => NpcId(62), // Demon (15%)
        _ => NpcId(66),       // Voodoo Demon (5%)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evil_surface_day_night_caps_and_both_low_population_passes_round_each_product_down() {
        for (occupied, denominator) in [
            (0.0, 163),
            (1.19, 163),
            (1.2, 245),
            (2.39, 245),
            (2.4, 312),
            (3.59, 312),
            (3.6, 351),
            (4.79, 351),
            (4.8, 390),
        ] {
            assert_eq!(
                SpawnSchedule::evil_surface(true, false, occupied),
                SpawnSchedule {
                    denominator,
                    max_spawns: 6
                }
            );
        }
        assert_eq!(
            SpawnSchedule::evil_surface(false, false, 0.0),
            SpawnSchedule {
                denominator: 98,
                max_spawns: 7
            }
        );
        assert_eq!(
            SpawnSchedule::evil_surface(true, true, 0.0),
            SpawnSchedule {
                denominator: 130,
                max_spawns: 7
            }
        );
        assert_eq!(
            SpawnSchedule::evil_surface(false, true, 0.0),
            SpawnSchedule {
                denominator: 78,
                max_spawns: 8
            }
        );
    }

    #[test]
    fn fractional_capacity_and_random_attempts_are_not_locked_to_two_second_boundaries() {
        let schedule = SpawnSchedule::evil_surface(true, false, 5.0);
        assert!(schedule.permits(5.99, 390));
        assert!(!schedule.permits(6.0, 390));
        assert!(!schedule.permits(7.0, 390));
        assert!(!schedule.permits(5.0, 120));
        let rolls: Vec<_> = (1..=60000_u64)
            .filter(|tick| schedule.permits(5.0, terraria_items::loot::mix_seed(*tick)))
            .collect();
        assert!((100..=210).contains(&rolls.len()));
        assert!(rolls.iter().any(|tick| !tick.is_multiple_of(120)));
    }

    #[test]
    fn underground_graveyard_meteor_and_town_suppression_follow_terraria_schedules() {
        let base = ScheduleContext {
            biome: BiomeType::Forest,
            is_daytime: true,
            is_underground: false,
            is_dungeon: false,
            is_meteorite: false,
            is_graveyard: false,
            hard_mode: false,
            worthy: false,
            remix: false,
            town_npcs_near: 0,
            shadow_candle: false,
            occupied: 0.0,
        };
        assert_eq!(
            SpawnSchedule::for_context(base),
            SpawnSchedule {
                denominator: 252,
                max_spawns: 5
            }
        );
        let underground = SpawnSchedule::for_context(ScheduleContext {
            is_underground: true,
            ..base
        });
        assert_eq!(
            underground,
            SpawnSchedule {
                denominator: 163,
                max_spawns: 6
            }
        );
        let graveyard = SpawnSchedule::for_context(ScheduleContext {
            is_graveyard: true,
            ..base
        });
        assert!(graveyard.denominator < 252 && graveyard.max_spawns == 6);
        let town_blocked = SpawnSchedule::for_context(ScheduleContext {
            town_npcs_near: 3,
            ..base
        });
        assert_eq!(town_blocked.max_spawns, 0);
        assert!(!town_blocked.permits(0.0, 0));
        let candle_override = SpawnSchedule::for_context(ScheduleContext {
            town_npcs_near: 3,
            shadow_candle: true,
            ..base
        });
        assert_eq!(candle_override.max_spawns, 5);
        let meteor_hm = SpawnSchedule::for_context(ScheduleContext {
            is_meteorite: true,
            hard_mode: true,
            ..base
        });
        assert_eq!(
            meteor_hm,
            SpawnSchedule {
                denominator: 37,
                max_spawns: 8
            }
        );
    }

    #[test]
    fn jungle_surface_and_underground_schedules_follow_vanilla_activity_rates() {
        let jungle_surface_day = SpawnSchedule::for_context(ScheduleContext {
            biome: BiomeType::Jungle,
            is_daytime: true,
            is_underground: false,
            is_dungeon: false,
            is_meteorite: false,
            is_graveyard: false,
            hard_mode: false,
            worthy: false,
            remix: false,
            town_npcs_near: 0,
            shadow_candle: false,
            occupied: 0.0,
        });
        // Base denominator 360, max_spawns 7 (with low population ramp applied)
        assert_eq!(jungle_surface_day.max_spawns, 7);
        assert!(jungle_surface_day.denominator < 360);

        let jungle_underground = SpawnSchedule::for_context(ScheduleContext {
            biome: BiomeType::Jungle,
            is_daytime: false,
            is_underground: true,
            is_dungeon: false,
            is_meteorite: false,
            is_graveyard: false,
            hard_mode: false,
            worthy: false,
            remix: false,
            town_npcs_near: 0,
            shadow_candle: false,
            occupied: 0.0,
        });
        // Underground jungle: rapid spawn rate (180 base, cap 9)
        assert_eq!(jungle_underground.max_spawns, 9);
        assert!(jungle_underground.denominator < 100);
    }

    #[test]
    fn blood_moon_doubles_spawn_rate_increases_cap_and_ignores_town_npcs() {
        let base = ScheduleContext {
            biome: BiomeType::Forest,
            is_daytime: false,
            is_underground: false,
            is_dungeon: false,
            is_meteorite: false,
            is_graveyard: false,
            hard_mode: false,
            worthy: false,
            remix: false,
            town_npcs_near: 3, // 3 town NPCs would normally suppress spawns to 0
            shadow_candle: false,
            occupied: 0.0,
        };

        let normal_town = SpawnSchedule::for_context(base);
        assert_eq!(normal_town.max_spawns, 0);

        let bm_schedule = SpawnSchedule::blood_moon(base);
        // Blood Moon completely ignores town suppression!
        assert_eq!(bm_schedule.max_spawns, 10);
        // Rate is halved (denominator ~75 with ramp vs normal ~150)
        assert!(bm_schedule.denominator < 100);
        assert!(bm_schedule.permits(0.0, bm_schedule.denominator));
    }

    #[test]
    fn goblin_army_schedule_has_high_wave_capacity() {
        let army = SpawnSchedule::goblin_army(0.0);
        assert_eq!(army.max_spawns, 12);
        assert!(army.denominator <= 42); // 100 * 0.6 * 0.7 = 42
    }

    #[test]
    fn jungle_ground_and_water_pools_select_correct_enemies() {
        // Surface Jungle grass (60): Snatcher (56), Jungle Bat (51), Jungle Slime (1)
        let s1 = jungle_ground_pool(60, false, true, 1);
        assert_eq!(s1, Some(NpcId(56))); // Snatcher
        let s2 = jungle_ground_pool(60, false, true, 3);
        assert_eq!(s2, Some(NpcId(51))); // Jungle Bat
        let s3 = jungle_ground_pool(60, false, true, 7);
        assert_eq!(s3, Some(NpcId(1))); // Jungle Slime

        // Night rare Doctor Bones (1 in 50)
        let doc = jungle_ground_pool(60, false, false, 50);
        assert_eq!(doc, Some(NpcId(52))); // Doctor Bones

        // Underground Jungle: Hornet, Man Eater, Spiked Slime, Bat, Lac Beetle
        let ug_hornet = jungle_ground_pool(60, true, true, 0);
        assert_eq!(ug_hornet, Some(NpcId(42))); // Hornet
        let ug_man_eater = jungle_ground_pool(60, true, true, 7);
        assert_eq!(ug_man_eater, Some(NpcId(43))); // Man Eater
        let ug_spiked_slime = jungle_ground_pool(60, true, true, 12);
        assert_eq!(ug_spiked_slime, Some(NpcId(204))); // Spiked Jungle Slime
        let ug_lac_beetle = jungle_ground_pool(60, true, true, 19);
        assert_eq!(ug_lac_beetle, Some(NpcId(219))); // Lac Beetle

        // Water: Piranha
        assert_eq!(jungle_water_pool(0), NpcId(58));
    }

    #[test]
    fn blood_moon_surface_and_water_pools_select_correct_variants() {
        // The surface pool must not manufacture critters/fishing monsters.
        let mut types = std::collections::BTreeSet::new();
        for roll in 0..10000 {
            let seed = terraria_items::loot::mix_seed(roll);
            let kind = blood_moon_surface_pool(seed, false);
            assert_eq!(kind, blood_moon_surface_pool(seed, true));
            assert!(matches!(kind.0, 2 | 3 | 53 | 536 | 489 | 490));
            types.insert(kind.0);
        }
        assert_eq!(types.len(), 6);

        // Water: goldfish vs fishing monsters
        assert_eq!(blood_moon_water_pool(2, false), NpcId(57)); // Corrupt Goldfish
        assert_eq!(blood_moon_water_pool(2, true), NpcId(465)); // Vicious Goldfish
        assert_eq!(blood_moon_water_pool(6, false), NpcId(586)); // Zombie Merman
        assert_eq!(blood_moon_water_pool(8, false), NpcId(587)); // Wandering Eye Fish
    }

    #[test]
    fn goblin_army_wave_pool_weights_all_unit_classes() {
        let mut counts = std::collections::BTreeMap::new();
        for roll in 0..405 {
            *counts.entry(goblin_army_wave_pool(roll).0).or_insert(0) += 1;
        }
        assert_eq!(
            counts,
            std::collections::BTreeMap::from([(29, 45), (26, 72), (111, 96), (27, 64), (28, 128),])
        );
    }

    #[test]
    fn underworld_schedule_and_pool_cover_all_hell_enemies() {
        let underworld = SpawnSchedule::for_context(ScheduleContext {
            biome: BiomeType::Underworld,
            is_daytime: false,
            is_underground: true,
            is_dungeon: false,
            is_meteorite: false,
            is_graveyard: false,
            hard_mode: false,
            worthy: false,
            remix: false,
            town_npcs_near: 0,
            shadow_candle: false,
            occupied: 0.0,
        });
        assert_eq!(underworld.max_spawns, 10);
        // Base denominator 140 with low population ramp: 140 * 0.6 * 0.7 = 58
        assert!(underworld.denominator <= 60);

        // Underworld pool returns 24, 59, 60, 62, 66
        assert_eq!(underworld_pool(15), NpcId(24)); // Fire Imp
        assert_eq!(underworld_pool(40), NpcId(59)); // Lava Slime
        assert_eq!(underworld_pool(65), NpcId(60)); // Hellbat
        assert_eq!(underworld_pool(85), NpcId(62)); // Demon
        assert_eq!(underworld_pool(98), NpcId(66)); // Voodoo Demon
    }
}
