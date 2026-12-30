//! Authentic Terraria v1.4.5.0 fishing pool measurement, fishing power calculation,
//! and biome/liquid catch rolling.

use crate::biome::BiomeType;
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use terraria_core::prelude::{LiquidType, TilePos};

/// Maximum number of connected liquid tiles counted when measuring a fishing pool.
pub const MAX_POOL_SCAN_TILES: u32 = 1000;

/// Minimum connected tiles required for a valid Water or Lava fishing pool.
pub const MIN_WATER_LAVA_POOL_TILES: u32 = 75;

/// Minimum connected tiles required for a valid Honey fishing pool.
pub const MIN_HONEY_POOL_TILES: u32 = 50;

/// Connected tile threshold for full fishing power (no pool-size penalty) in Water or Lava.
pub const FULL_WATER_LAVA_POOL_TILES: u32 = 300;

/// Connected tile threshold for full fishing power (no pool-size penalty) in Honey.
pub const FULL_HONEY_POOL_TILES: u32 = 200;

/// Authentic Terraria v1.4.5.0 item IDs returned by the fishing system.
///
/// Conflict-free ID policy:
/// - Fishing poles occupy `2289`, `2291..=2296`, `2421`, `2422`, `4325`, and `4382`,
///   leaving `2290` (Bass) and `2297` (Trout) exclusively for caught fish.
/// - Flounder uses its authentic v1.4.5.0 ID `4401` so it never collides with `2423` (Frog Leg).
pub mod item_ids {
    // Water fish
    pub const BASS: u16 = 2290;
    pub const TROUT: u16 = 2297;
    pub const SALMON: u16 = 2298;
    pub const ATLANTIC_COD: u16 = 2299;
    pub const NEON_TETRA: u16 = 2300;
    pub const TUNA: u16 = 2301;
    pub const RED_SNAPPER: u16 = 2302;
    pub const ARMORED_CAVEFISH: u16 = 2303;
    pub const DAMSELFISH: u16 = 2304;
    pub const CRIMSON_TIGERFISH: u16 = 2305;
    pub const FROST_MINNOW: u16 = 2306;
    pub const PRINCESS_FISH: u16 = 2307;
    pub const GOLDEN_CARP: u16 = 2308;
    pub const SPECULAR_FISH: u16 = 2309;
    pub const PRISMITE: u16 = 2310;
    pub const VARIEGATED_LARDFISH: u16 = 2311;
    pub const DOUBLE_COD: u16 = 2313;
    pub const CHAOS_FISH: u16 = 2316;
    pub const EBONKOI: u16 = 2318;
    pub const HEMOPIRANHA: u16 = 2319;
    pub const FLOUNDER: u16 = 4401;

    // Lava & Honey fish
    pub const FLAREFIN_KOI: u16 = 2312;
    pub const HONEYFIN: u16 = 2314;
    pub const OBSIDIFISH: u16 = 2315;

    // Junk
    pub const OLD_SHOE: u16 = 2337;
    pub const SEAWEED_JUNK: u16 = 2338;
    pub const TIN_CAN: u16 = 2339;

    // Generic crates (Pre-Hardmode / Hardmode)
    pub const WOODEN_CRATE: u16 = 2334;
    pub const IRON_CRATE: u16 = 2335;
    pub const GOLDEN_CRATE: u16 = 2336;
    pub const PEARLWOOD_CRATE: u16 = 3979;
    pub const MYTHRIL_CRATE: u16 = 3980;
    pub const TITANIUM_CRATE: u16 = 3981;

    // Biome & Lava crates (Pre-Hardmode / Hardmode)
    pub const CORRUPT_CRATE: u16 = 3203;
    pub const CRIMSON_CRATE: u16 = 3204;
    pub const DUNGEON_CRATE: u16 = 3205;
    pub const HALLOWED_CRATE: u16 = 3207;
    pub const JUNGLE_CRATE: u16 = 3208;
    pub const DEFILED_CRATE: u16 = 3982;
    pub const HEMATITE_CRATE: u16 = 3983;
    pub const STOCKADE_CRATE: u16 = 3984;
    pub const DIVINE_CRATE: u16 = 3986;
    pub const BRAMBLE_CRATE: u16 = 3987;
    pub const FROZEN_CRATE: u16 = 4405;
    pub const BOREAL_CRATE: u16 = 4406;
    pub const OASIS_CRATE: u16 = 4407;
    pub const MIRAGE_CRATE: u16 = 4408;
    pub const OBSIDIAN_CRATE: u16 = 4877;
    pub const HELLSTONE_CRATE: u16 = 4878;

    /// Complete catalog of every fish, junk, and crate item ID produced by the fishing system.
    pub const ALL_CATCH_IDS: &[u16] = &[
        BASS,
        TROUT,
        SALMON,
        ATLANTIC_COD,
        NEON_TETRA,
        TUNA,
        RED_SNAPPER,
        ARMORED_CAVEFISH,
        DAMSELFISH,
        CRIMSON_TIGERFISH,
        FROST_MINNOW,
        PRINCESS_FISH,
        GOLDEN_CARP,
        SPECULAR_FISH,
        PRISMITE,
        VARIEGATED_LARDFISH,
        FLAREFIN_KOI,
        DOUBLE_COD,
        HONEYFIN,
        OBSIDIFISH,
        CHAOS_FISH,
        EBONKOI,
        HEMOPIRANHA,
        FLOUNDER,
        OLD_SHOE,
        SEAWEED_JUNK,
        TIN_CAN,
        WOODEN_CRATE,
        IRON_CRATE,
        GOLDEN_CRATE,
        PEARLWOOD_CRATE,
        MYTHRIL_CRATE,
        TITANIUM_CRATE,
        CORRUPT_CRATE,
        CRIMSON_CRATE,
        DUNGEON_CRATE,
        HALLOWED_CRATE,
        JUNGLE_CRATE,
        DEFILED_CRATE,
        HEMATITE_CRATE,
        STOCKADE_CRATE,
        DIVINE_CRATE,
        BRAMBLE_CRATE,
        FROZEN_CRATE,
        BOREAL_CRATE,
        OASIS_CRATE,
        MIRAGE_CRATE,
        OBSIDIAN_CRATE,
        HELLSTONE_CRATE,
    ];
}

/// Fishable liquid types mapped from `Tile::liquid_type` (`1 = Water`, `2 = Lava`, `3 = Honey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FishingLiquid {
    Water,
    Lava,
    Honey,
}

impl FishingLiquid {
    /// Converts a raw `Tile::liquid_type` byte (`0=None, 1=Water, 2=Lava, 3=Honey, 4=Shimmer`)
    /// into a fishable liquid type.
    #[inline]
    pub const fn from_liquid_type(liquid_type: u8) -> Option<Self> {
        match liquid_type {
            1 => Some(Self::Water),
            2 => Some(Self::Lava),
            3 => Some(Self::Honey),
            _ => None,
        }
    }

    /// Converts a `terraria_core` `LiquidType` into a fishable liquid type.
    #[inline]
    pub const fn from_core_liquid(kind: LiquidType) -> Option<Self> {
        match kind {
            LiquidType::Water => Some(Self::Water),
            LiquidType::Lava => Some(Self::Lava),
            LiquidType::Honey => Some(Self::Honey),
            LiquidType::None | LiquidType::Shimmer => None,
        }
    }

    /// Returns the raw `Tile::liquid_type` byte corresponding to this liquid.
    #[inline]
    pub const fn to_liquid_type(self) -> u8 {
        match self {
            Self::Water => 1,
            Self::Lava => 2,
            Self::Honey => 3,
        }
    }

    /// Minimum connected tile count required for a valid fishing pool in this liquid.
    #[inline]
    pub const fn min_valid_tiles(self) -> u32 {
        match self {
            Self::Water | Self::Lava => MIN_WATER_LAVA_POOL_TILES,
            Self::Honey => MIN_HONEY_POOL_TILES,
        }
    }

    /// Connected tile count required to avoid the small-pool fishing power penalty.
    #[inline]
    pub const fn full_power_tiles(self) -> u32 {
        match self {
            Self::Water | Self::Lava => FULL_WATER_LAVA_POOL_TILES,
            Self::Honey => FULL_HONEY_POOL_TILES,
        }
    }
}

/// Measured properties of a body of fishable liquid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishingPool {
    pub liquid: FishingLiquid,
    pub tile_count: u32,
    pub valid: bool,
}

#[inline]
fn tile_fishable_liquid(world: &WorldMap, pos: TilePos) -> Option<FishingLiquid> {
    let tile = world.get_tile(pos)?;
    if tile.is_solid() || tile.liquid_amount == 0 {
        return None;
    }
    FishingLiquid::from_liquid_type(tile.liquid_type)
}

/// Measures a fishing pool starting at `start` (or the tile immediately below `start`).
///
/// Performs a bounded 4-connected BFS (capped at `MAX_POOL_SCAN_TILES = 1000`) over
/// connected non-solid tiles containing the same fishable liquid.
pub fn measure_fishing_pool(world: &WorldMap, start: TilePos) -> Option<FishingPool> {
    let (origin, liquid) = if let Some(kind) = tile_fishable_liquid(world, start) {
        (start, kind)
    } else {
        let below = TilePos::new(start.x, start.y + 1);
        let kind = tile_fishable_liquid(world, below)?;
        (below, kind)
    };

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    visited.insert(origin);
    queue.push_back(origin);

    let mut tile_count = 0u32;
    while let Some(pos) = queue.pop_front() {
        tile_count += 1;
        if tile_count >= MAX_POOL_SCAN_TILES {
            break;
        }

        let neighbors = [
            TilePos::new(pos.x - 1, pos.y),
            TilePos::new(pos.x + 1, pos.y),
            TilePos::new(pos.x, pos.y - 1),
            TilePos::new(pos.x, pos.y + 1),
        ];
        for next in neighbors {
            if !visited.insert(next) {
                continue;
            }
            if tile_fishable_liquid(world, next) == Some(liquid) {
                queue.push_back(next);
            }
        }
    }

    Some(FishingPool {
        liquid,
        tile_count,
        valid: tile_count >= liquid.min_valid_tiles(),
    })
}

/// Inputs used to compute effective fishing power.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FishingPowerInputs {
    pub pole_power: i32,
    pub bait_power: i32,
    pub pool_tiles: u32,
    pub liquid: FishingLiquid,
    pub is_raining: bool,
    pub is_daytime: bool,
    pub game_time: f64,
}

/// Calculates effective fishing power including weather, time-of-day, and pool-size modifiers.
///
/// - Base = `pole_power + bait_power`
/// - Rain: `+20%`
/// - Dawn (`is_daytime && game_time < 5400.0`) or Dusk (`!is_daytime && game_time < 5400.0`): `+30%`
/// - Midday (`is_daytime && (21600.0..=32400.0)`) or Midnight (`!is_daytime && (10800.0..=21600.0)`): `-20%`
/// - Pool size penalty: scales linearly below 300 tiles (Water/Lava) or 200 tiles (Honey)
/// - Clamped to a minimum of `1`
pub fn calculate_fishing_power(inputs: &FishingPowerInputs) -> i32 {
    let mut power = (inputs.pole_power + inputs.bait_power) as f32;

    if inputs.is_raining {
        power *= 1.2;
    }

    let is_dawn_or_dusk = inputs.game_time >= 0.0 && inputs.game_time < 5400.0;
    let is_midday_or_midnight = (inputs.is_daytime
        && (21600.0..=32400.0).contains(&inputs.game_time))
        || (!inputs.is_daytime && (10800.0..=21600.0).contains(&inputs.game_time));

    if is_dawn_or_dusk {
        power *= 1.3;
    } else if is_midday_or_midnight {
        power *= 0.8;
    }

    let full_tiles = inputs.liquid.full_power_tiles();
    if inputs.pool_tiles < full_tiles {
        power *= inputs.pool_tiles as f32 / full_tiles as f32;
    }

    (power.round() as i32).max(1)
}

/// Result of a single fishing catch roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishingCatch {
    pub item_id: u16,
    pub stack: u32,
    pub is_crate: bool,
    pub is_junk: bool,
    pub consumes_bait: bool,
}

/// Deterministic SplitMix64 PRNG for reproducible fishing rolls without external RNG crates.
struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    #[inline]
    const fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(0x9E37_79B9_7F4A_7C15),
        }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Returns a uniform float in `[0.0, 1.0)`.
    #[inline]
    fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    #[inline]
    fn choose_u16(&mut self, items: &[u16]) -> u16 {
        let idx = (self.next_u64() as usize) % items.len();
        items[idx]
    }
}

/// Determines whether bait is consumed on a catch using Terraria's `1 / (1 + bait_power / 6)` rule.
pub fn should_consume_bait(bait_power: i32, seed: u64) -> bool {
    let mut rng = DeterministicRng::new(seed ^ 0xBA17_C05E_5EED_0001);
    let effective_bait = bait_power.max(0) as f32;
    let consume_chance = 1.0 / (1.0 + effective_bait / 6.0);
    rng.next_f32() < consume_chance
}

fn biome_crate_id(biome: BiomeType, hard_mode: bool) -> Option<u16> {
    match (biome, hard_mode) {
        (BiomeType::Corruption, false) => Some(item_ids::CORRUPT_CRATE),
        (BiomeType::Corruption, true) => Some(item_ids::DEFILED_CRATE),
        (BiomeType::Crimson, false) => Some(item_ids::CRIMSON_CRATE),
        (BiomeType::Crimson, true) => Some(item_ids::HEMATITE_CRATE),
        (BiomeType::Dungeon, false) => Some(item_ids::DUNGEON_CRATE),
        (BiomeType::Dungeon, true) => Some(item_ids::STOCKADE_CRATE),
        (BiomeType::Hallow, false) => Some(item_ids::HALLOWED_CRATE),
        (BiomeType::Hallow, true) => Some(item_ids::DIVINE_CRATE),
        (BiomeType::Jungle, false) => Some(item_ids::JUNGLE_CRATE),
        (BiomeType::Jungle, true) => Some(item_ids::BRAMBLE_CRATE),
        (BiomeType::Snow, false) => Some(item_ids::FROZEN_CRATE),
        (BiomeType::Snow, true) => Some(item_ids::BOREAL_CRATE),
        (BiomeType::Desert, false) => Some(item_ids::OASIS_CRATE),
        (BiomeType::Desert, true) => Some(item_ids::MIRAGE_CRATE),
        (BiomeType::Forest | BiomeType::Underworld, _) => None,
    }
}

fn roll_water_crate(
    rng: &mut DeterministicRng,
    power: i32,
    biome: BiomeType,
    hard_mode: bool,
) -> u16 {
    let roll = rng.next_f32();
    let golden_chance = (0.04 + (power.max(1) as f32 * 0.0008)).min(0.20);
    let biome_chance = (0.20 + (power.max(1) as f32 * 0.001)).min(0.35);
    let iron_chance = 0.35;

    if roll < golden_chance {
        if hard_mode {
            item_ids::TITANIUM_CRATE
        } else {
            item_ids::GOLDEN_CRATE
        }
    } else if roll < golden_chance + biome_chance {
        if let Some(crate_id) = biome_crate_id(biome, hard_mode) {
            crate_id
        } else if hard_mode {
            item_ids::MYTHRIL_CRATE
        } else {
            item_ids::IRON_CRATE
        }
    } else if roll < golden_chance + biome_chance + iron_chance {
        if hard_mode {
            item_ids::MYTHRIL_CRATE
        } else {
            item_ids::IRON_CRATE
        }
    } else if hard_mode {
        item_ids::PEARLWOOD_CRATE
    } else {
        item_ids::WOODEN_CRATE
    }
}

fn roll_water_fish(rng: &mut DeterministicRng, power: i32, biome: BiomeType) -> u16 {
    let clamped_power = power.max(1) as f32;
    let very_rare_chance = (clamped_power / 1500.0).clamp(0.005, 0.06);
    let rare_chance = (clamped_power / 350.0).clamp(0.06, 0.35);
    let uncommon_chance = (clamped_power / 160.0).clamp(0.15, 0.50);

    let tier_roll = rng.next_f32();
    if tier_roll < very_rare_chance {
        return item_ids::GOLDEN_CARP;
    }

    match biome {
        BiomeType::Forest => {
            if tier_roll < very_rare_chance + rare_chance {
                rng.choose_u16(&[item_ids::ARMORED_CAVEFISH, item_ids::SPECULAR_FISH])
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                rng.choose_u16(&[
                    item_ids::TROUT,
                    item_ids::SALMON,
                    item_ids::TUNA,
                    item_ids::RED_SNAPPER,
                ])
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Desert => {
            if tier_roll < very_rare_chance + rare_chance {
                item_ids::SPECULAR_FISH
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::FLOUNDER
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Snow => {
            if tier_roll < very_rare_chance + rare_chance {
                rng.choose_u16(&[item_ids::FROST_MINNOW, item_ids::ARMORED_CAVEFISH])
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::ATLANTIC_COD
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Jungle => {
            if tier_roll < very_rare_chance + rare_chance {
                rng.choose_u16(&[item_ids::VARIEGATED_LARDFISH, item_ids::DOUBLE_COD])
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::NEON_TETRA
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Corruption => {
            if tier_roll < very_rare_chance + rare_chance {
                item_ids::EBONKOI
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::SPECULAR_FISH
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Crimson => {
            if tier_roll < very_rare_chance + rare_chance {
                item_ids::HEMOPIRANHA
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::CRIMSON_TIGERFISH
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Hallow => {
            if tier_roll < very_rare_chance + rare_chance {
                rng.choose_u16(&[item_ids::PRISMITE, item_ids::CHAOS_FISH])
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::PRINCESS_FISH
            } else {
                item_ids::BASS
            }
        }
        BiomeType::Dungeon | BiomeType::Underworld => {
            if tier_roll < very_rare_chance + rare_chance {
                item_ids::ARMORED_CAVEFISH
            } else if tier_roll < very_rare_chance + rare_chance + uncommon_chance {
                item_ids::SPECULAR_FISH
            } else {
                item_ids::BASS
            }
        }
    }
}

/// Rolls a deterministic fishing catch from fishing power, liquid, biome, hardmode state, and seed.
pub fn roll_fishing_catch(
    power: i32,
    liquid: FishingLiquid,
    biome: BiomeType,
    hard_mode: bool,
    seed: u64,
) -> FishingCatch {
    let mut rng = DeterministicRng::new(seed);
    let clamped_power = power.max(1);
    let consumes_bait = should_consume_bait(clamped_power / 2, seed);

    match liquid {
        FishingLiquid::Honey => FishingCatch {
            item_id: item_ids::HONEYFIN,
            stack: 1,
            is_crate: false,
            is_junk: false,
            consumes_bait,
        },
        FishingLiquid::Lava => {
            let crate_chance = 0.10 + (((clamped_power - 50).max(0) as f32) * 0.0005).min(0.10);
            if rng.next_f32() < crate_chance {
                let crate_id = if hard_mode {
                    item_ids::HELLSTONE_CRATE
                } else {
                    item_ids::OBSIDIAN_CRATE
                };
                return FishingCatch {
                    item_id: crate_id,
                    stack: 1,
                    is_crate: true,
                    is_junk: false,
                    consumes_bait,
                };
            }

            let rare_chance = (clamped_power as f32 / 400.0).clamp(0.08, 0.35);
            let item_id = if rng.next_f32() < rare_chance {
                item_ids::FLAREFIN_KOI
            } else {
                item_ids::OBSIDIFISH
            };
            FishingCatch {
                item_id,
                stack: 1,
                is_crate: false,
                is_junk: false,
                consumes_bait,
            }
        }
        FishingLiquid::Water => {
            // Low fishing power (< 50) can roll junk items.
            if clamped_power < 50 {
                let junk_chance = ((50 - clamped_power) as f32 / 50.0) * 0.45;
                if rng.next_f32() < junk_chance {
                    let junk_id = rng.choose_u16(&[
                        item_ids::OLD_SHOE,
                        item_ids::SEAWEED_JUNK,
                        item_ids::TIN_CAN,
                    ]);
                    return FishingCatch {
                        item_id: junk_id,
                        stack: 1,
                        is_crate: false,
                        is_junk: true,
                        consumes_bait: false,
                    };
                }
            }

            // Crate roll (~10% base, scaling slightly at high fishing power).
            let crate_chance = 0.10 + (((clamped_power - 50).max(0) as f32) * 0.0005).min(0.10);
            if rng.next_f32() < crate_chance {
                return FishingCatch {
                    item_id: roll_water_crate(&mut rng, clamped_power, biome, hard_mode),
                    stack: 1,
                    is_crate: true,
                    is_junk: false,
                    consumes_bait,
                };
            }

            let fish_id = roll_water_fish(&mut rng, clamped_power, biome);
            FishingCatch {
                item_id: fish_id,
                stack: 1,
                is_crate: false,
                is_junk: false,
                consumes_bait,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;

    fn fill_liquid_rect(
        world: &WorldMap,
        x0: i32,
        y0: i32,
        width: i32,
        height: i32,
        liquid: LiquidType,
    ) {
        let mut tile = Tile::EMPTY;
        tile.set_liquid(liquid, 255);
        for y in y0..(y0 + height) {
            for x in x0..(x0 + width) {
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
    }

    #[test]
    fn liquid_type_mapping_matches_tile_encoding() {
        assert_eq!(FishingLiquid::from_liquid_type(0), None);
        assert_eq!(
            FishingLiquid::from_liquid_type(1),
            Some(FishingLiquid::Water)
        );
        assert_eq!(
            FishingLiquid::from_liquid_type(2),
            Some(FishingLiquid::Lava)
        );
        assert_eq!(
            FishingLiquid::from_liquid_type(3),
            Some(FishingLiquid::Honey)
        );
        assert_eq!(FishingLiquid::from_liquid_type(4), None);

        assert_eq!(
            FishingLiquid::from_core_liquid(LiquidType::Water),
            Some(FishingLiquid::Water)
        );
        assert_eq!(
            FishingLiquid::from_core_liquid(LiquidType::Lava),
            Some(FishingLiquid::Lava)
        );
        assert_eq!(
            FishingLiquid::from_core_liquid(LiquidType::Honey),
            Some(FishingLiquid::Honey)
        );
        assert_eq!(FishingLiquid::from_core_liquid(LiquidType::None), None);
        assert_eq!(FishingLiquid::from_core_liquid(LiquidType::Shimmer), None);
    }

    #[test]
    fn measure_pool_thresholds_for_water_lava_and_honey() {
        let world = WorldMap::new(128, 128);

        // 74 water tiles -> invalid
        fill_liquid_rect(&world, 10, 10, 10, 7, LiquidType::Water); // 70
        fill_liquid_rect(&world, 10, 17, 4, 1, LiquidType::Water); // +4 = 74
        let pool = measure_fishing_pool(&world, TilePos::new(10, 10)).expect("water pool");
        assert_eq!(pool.liquid, FishingLiquid::Water);
        assert_eq!(pool.tile_count, 74);
        assert!(!pool.valid);

        // Adding 1 more connected tile -> 75 -> valid, also works when starting 1 tile above surface
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        world.set_tile(TilePos::new(14, 17), water);
        let pool = measure_fishing_pool(&world, TilePos::new(10, 9)).expect("water pool below");
        assert_eq!(pool.liquid, FishingLiquid::Water);
        assert_eq!(pool.tile_count, 75);
        assert!(pool.valid);

        // Lava pool: 75 tiles -> valid
        fill_liquid_rect(&world, 40, 10, 15, 5, LiquidType::Lava); // 75
        let lava = measure_fishing_pool(&world, TilePos::new(40, 10)).expect("lava pool");
        assert_eq!(lava.liquid, FishingLiquid::Lava);
        assert_eq!(lava.tile_count, 75);
        assert!(lava.valid);

        // Honey pool: 49 invalid, 50 valid
        fill_liquid_rect(&world, 70, 10, 7, 7, LiquidType::Honey); // 49
        let honey_small = measure_fishing_pool(&world, TilePos::new(70, 10)).expect("honey pool");
        assert_eq!(honey_small.liquid, FishingLiquid::Honey);
        assert_eq!(honey_small.tile_count, 49);
        assert!(!honey_small.valid);

        let mut honey = Tile::EMPTY;
        honey.set_liquid(LiquidType::Honey, 255);
        world.set_tile(TilePos::new(77, 10), honey);
        let honey_valid = measure_fishing_pool(&world, TilePos::new(70, 10)).expect("honey pool");
        assert_eq!(honey_valid.tile_count, 50);
        assert!(honey_valid.valid);

        // Dry tile returns None
        assert_eq!(measure_fishing_pool(&world, TilePos::new(1, 1)), None);
    }

    #[test]
    fn measure_pool_caps_at_1000_tiles() {
        let world = WorldMap::new(128, 128);
        fill_liquid_rect(&world, 5, 5, 40, 40, LiquidType::Water); // 1600 tiles
        let pool = measure_fishing_pool(&world, TilePos::new(5, 5)).expect("large water pool");
        assert_eq!(pool.tile_count, MAX_POOL_SCAN_TILES);
        assert!(pool.valid);
    }

    #[test]
    fn fishing_power_modifiers_and_penalties() {
        // Baseline: neutral time (10:00 AM = 19800?), full pool, no rain
        let base = FishingPowerInputs {
            pole_power: 50,
            bait_power: 50,
            pool_tiles: 300,
            liquid: FishingLiquid::Water,
            is_raining: false,
            is_daytime: true,
            game_time: 10000.0,
        };
        assert_eq!(calculate_fishing_power(&base), 100);

        // Rain: +20%
        let raining = FishingPowerInputs {
            is_raining: true,
            ..base
        };
        assert_eq!(calculate_fishing_power(&raining), 120);

        // Dawn: +30%
        let dawn = FishingPowerInputs {
            is_daytime: true,
            game_time: 1000.0,
            ..base
        };
        assert_eq!(calculate_fishing_power(&dawn), 130);

        // Dusk: +30%
        let dusk = FishingPowerInputs {
            is_daytime: false,
            game_time: 2000.0,
            ..base
        };
        assert_eq!(calculate_fishing_power(&dusk), 130);

        // Midday: -20%
        let midday = FishingPowerInputs {
            is_daytime: true,
            game_time: 27000.0,
            ..base
        };
        assert_eq!(calculate_fishing_power(&midday), 80);

        // Midnight: -20%
        let midnight = FishingPowerInputs {
            is_daytime: false,
            game_time: 16200.0,
            ..base
        };
        assert_eq!(calculate_fishing_power(&midnight), 80);

        // Water pool penalty: 150 / 300 = 50%
        let small_water = FishingPowerInputs {
            pool_tiles: 150,
            ..base
        };
        assert_eq!(calculate_fishing_power(&small_water), 50);

        // Honey pool full at 200, 50% at 100
        let full_honey = FishingPowerInputs {
            liquid: FishingLiquid::Honey,
            pool_tiles: 200,
            ..base
        };
        assert_eq!(calculate_fishing_power(&full_honey), 100);

        let small_honey = FishingPowerInputs {
            liquid: FishingLiquid::Honey,
            pool_tiles: 100,
            ..base
        };
        assert_eq!(calculate_fishing_power(&small_honey), 50);

        // Minimum clamp to 1
        let tiny = FishingPowerInputs {
            pole_power: 0,
            bait_power: 0,
            pool_tiles: 1,
            ..base
        };
        assert_eq!(calculate_fishing_power(&tiny), 1);
    }

    #[test]
    fn honey_and_lava_catch_tables() {
        for seed in 0..100 {
            let honey =
                roll_fishing_catch(60, FishingLiquid::Honey, BiomeType::Jungle, false, seed);
            assert_eq!(honey.item_id, item_ids::HONEYFIN);
            assert_eq!(honey.stack, 1);
            assert!(!honey.is_crate);
            assert!(!honey.is_junk);
        }

        let mut saw_obsidifish = false;
        let mut saw_flarefin = false;
        let mut saw_obsidian_crate = false;
        for seed in 0..500 {
            let catch =
                roll_fishing_catch(80, FishingLiquid::Lava, BiomeType::Underworld, false, seed);
            assert_eq!(catch.stack, 1);
            assert!(!catch.is_junk);
            match catch.item_id {
                item_ids::OBSIDIFISH => saw_obsidifish = true,
                item_ids::FLAREFIN_KOI => saw_flarefin = true,
                item_ids::OBSIDIAN_CRATE => {
                    assert!(catch.is_crate);
                    saw_obsidian_crate = true;
                }
                other => panic!("unexpected lava item id {other}"),
            }
        }
        assert!(saw_obsidifish);
        assert!(saw_flarefin);
        assert!(saw_obsidian_crate);
    }

    #[test]
    fn water_junk_only_rolls_below_50_power() {
        let mut saw_junk_low = false;
        for seed in 0..300 {
            let catch =
                roll_fishing_catch(10, FishingLiquid::Water, BiomeType::Forest, false, seed);
            if catch.is_junk {
                saw_junk_low = true;
                assert!(matches!(
                    catch.item_id,
                    item_ids::OLD_SHOE | item_ids::SEAWEED_JUNK | item_ids::TIN_CAN
                ));
                assert!(!catch.is_crate);
                assert!(!catch.consumes_bait);
            }
        }
        assert!(
            saw_junk_low,
            "low fishing power should occasionally roll junk"
        );

        for seed in 0..300 {
            let catch =
                roll_fishing_catch(50, FishingLiquid::Water, BiomeType::Forest, false, seed);
            assert!(!catch.is_junk, "fishing power >= 50 must not roll junk");
        }
    }

    #[test]
    fn water_crates_respect_hardmode_and_biome() {
        let mut pre_hm_crates = HashSet::new();
        let mut hm_crates = HashSet::new();
        for seed in 0..1000 {
            let c_pre =
                roll_fishing_catch(100, FishingLiquid::Water, BiomeType::Jungle, false, seed);
            if c_pre.is_crate {
                pre_hm_crates.insert(c_pre.item_id);
            }
            let c_hm = roll_fishing_catch(100, FishingLiquid::Water, BiomeType::Jungle, true, seed);
            if c_hm.is_crate {
                hm_crates.insert(c_hm.item_id);
            }
        }
        assert!(pre_hm_crates.contains(&item_ids::WOODEN_CRATE));
        assert!(pre_hm_crates.contains(&item_ids::IRON_CRATE));
        assert!(pre_hm_crates.contains(&item_ids::JUNGLE_CRATE));
        assert!(!pre_hm_crates.contains(&item_ids::PEARLWOOD_CRATE));

        assert!(hm_crates.contains(&item_ids::PEARLWOOD_CRATE));
        assert!(hm_crates.contains(&item_ids::MYTHRIL_CRATE));
        assert!(hm_crates.contains(&item_ids::BRAMBLE_CRATE));
        assert!(!hm_crates.contains(&item_ids::WOODEN_CRATE));
    }

    #[test]
    fn water_biome_catches_produce_authentic_biome_fish() {
        let cases: &[(BiomeType, &[u16])] = &[
            (
                BiomeType::Forest,
                &[item_ids::BASS, item_ids::TROUT, item_ids::SALMON],
            ),
            (
                BiomeType::Snow,
                &[item_ids::FROST_MINNOW, item_ids::ATLANTIC_COD],
            ),
            (
                BiomeType::Jungle,
                &[
                    item_ids::NEON_TETRA,
                    item_ids::VARIEGATED_LARDFISH,
                    item_ids::DOUBLE_COD,
                ],
            ),
            (BiomeType::Corruption, &[item_ids::EBONKOI]),
            (
                BiomeType::Crimson,
                &[item_ids::CRIMSON_TIGERFISH, item_ids::HEMOPIRANHA],
            ),
            (
                BiomeType::Hallow,
                &[
                    item_ids::PRINCESS_FISH,
                    item_ids::PRISMITE,
                    item_ids::CHAOS_FISH,
                ],
            ),
        ];

        for &(biome, expected_ids) in cases {
            let mut seen = HashSet::new();
            for seed in 0..1000 {
                let catch = roll_fishing_catch(80, FishingLiquid::Water, biome, false, seed);
                if !catch.is_crate && !catch.is_junk {
                    seen.insert(catch.item_id);
                }
            }
            for &id in expected_ids {
                assert!(
                    seen.contains(&id),
                    "expected biome {biome:?} to catch item {id}, saw {seen:?}"
                );
            }
        }
    }

    #[test]
    fn bait_consumption_decreases_with_higher_bait_power() {
        let low_consumed = (0..1000)
            .filter(|&seed| should_consume_bait(5, seed))
            .count();
        let high_consumed = (0..1000)
            .filter(|&seed| should_consume_bait(50, seed))
            .count();

        // At bait_power=5: ~54.5% (~545/1000); at bait_power=50: ~10.7% (~107/1000)
        assert!(low_consumed > 400, "low_consumed={low_consumed}");
        assert!(high_consumed < 200, "high_consumed={high_consumed}");
        assert!(low_consumed > high_consumed);
    }

    #[test]
    fn all_catch_ids_are_unique_conflict_free_and_exhaustive() {
        let mut unique = HashSet::new();
        for &id in item_ids::ALL_CATCH_IDS {
            assert!(
                unique.insert(id),
                "duplicate catch id {id} in ALL_CATCH_IDS"
            );
        }

        // Authentic Terraria v1.4.5.0 fishing rod IDs + Frog Leg accessory (2423)
        // must never overlap with catch IDs.
        const RESERVED_NON_CATCH_IDS: &[u16] = &[
            2289, 2291, 2292, 2293, 2294, 2295, 2296, 2421, 2422, 2423, 4325, 4382,
        ];
        for &reserved in RESERVED_NON_CATCH_IDS {
            assert!(
                !unique.contains(&reserved),
                "reserved non-catch id {reserved} must not appear in ALL_CATCH_IDS"
            );
        }

        let biomes = [
            BiomeType::Forest,
            BiomeType::Desert,
            BiomeType::Snow,
            BiomeType::Jungle,
            BiomeType::Corruption,
            BiomeType::Crimson,
            BiomeType::Hallow,
            BiomeType::Dungeon,
            BiomeType::Underworld,
        ];
        let liquids = [
            FishingLiquid::Water,
            FishingLiquid::Lava,
            FishingLiquid::Honey,
        ];

        for biome in biomes {
            for liquid in liquids {
                for hard_mode in [false, true] {
                    for power in [10, 100] {
                        for seed in 0..50 {
                            let catch = roll_fishing_catch(power, liquid, biome, hard_mode, seed);
                            assert!(
                                unique.contains(&catch.item_id),
                                "rolled catch id {} missing from ALL_CATCH_IDS",
                                catch.item_id
                            );
                        }
                    }
                }
            }
        }
    }
}
