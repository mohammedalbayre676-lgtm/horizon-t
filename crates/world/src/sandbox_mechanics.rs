//! Terraria 1.4.5.0 world sandbox mechanics: Extractinator, Pot loot & Coin Portals,
//! Herb blooming & Staff of Regrowth harvesting, Proximity Arena Station Aura scanning,
//! and Bed Sleep acceleration state.

use crate::biome::BiomeType;
use crate::world_map::WorldMap;
use terraria_core::prelude::TilePos;

/// Placement style index for Heart Lantern (`Item 1859`) on `Tile 42` (`HangingLanterns`).
pub const HEART_LANTERN_STYLE: u16 = 9;
/// Placement style index for Star in a Bottle (`Item 1431`) on `Tile 42` (`HangingLanterns`).
pub const STAR_IN_A_BOTTLE_STYLE: u16 = 7;

/// Time progression multiplier while sleeping in a Bed (`5x` in Terraria 1.4+).
pub const BED_SLEEP_TIME_SCALE: f32 = 5.0;
/// Natural health regeneration multiplier while sleeping in a Bed (`1.5x` in Terraria 1.4+).
pub const BED_SLEEP_REGEN_MULT: f32 = 1.5;

/// Deterministic SplitMix64 mixing helper for sandbox loot rolls.
#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

// =========================================================================
// 1. Extractinator (Tile 219) & Chlorophyte Extractinator (Tile 642)
// =========================================================================

const PRE_HARDMODE_ORES: [u16; 8] = [
    12,  // Copper Ore
    699, // Tin Ore
    11,  // Iron Ore
    700, // Lead Ore
    14,  // Silver Ore
    701, // Tungsten Ore
    13,  // Gold Ore
    702, // Platinum Ore
];

const HARDMODE_ORES: [u16; 6] = [
    364,  // Cobalt Ore
    1104, // Palladium Ore
    365,  // Mythril Ore
    1105, // Orichalcum Ore
    366,  // Adamantite Ore
    1106, // Titanium Ore
];

const EXTRACTINATOR_GEMS: [u16; 7] = [
    181, // Amethyst
    180, // Topaz
    177, // Sapphire
    179, // Emerald
    178, // Ruby
    182, // Diamond
    999, // Amber
];

const GLOWING_MOSSES: [u16; 6] = [
    4354, // Lava Moss
    4377, // Krypton Moss
    4378, // Xenon Moss
    4389, // Argon Moss
    5127, // Violet Moss
    5128, // Rainbow Moss
];

/// Processes one input item through an Extractinator (`Tile 219`) or
/// Chlorophyte Extractinator (`Tile 642`).
///
/// Supports:
/// - Silt Block (`424`), Slush Block (`1103`), and Desert Fossil (`3347`) ->
///   authentic Terraria ores, gems (including Amber `999`), coins, Sturdy Fossil (`3380`),
///   rare Amber Mosquito (`1242`), and Hardmode ores on Chlorophyte Extractinator.
/// - Mosses (`4349..=4354`, `4377`, `4378`, `4389`, `5127`, `5128`) -> Glowing Moss variants.
/// - Fishing Junk (`2337` Old Shoe, `2338` Fishing Seaweed, `2339` Tin Can) -> Bait, Coins, or Ores.
///
/// Returns `None` if `item_id` is not extractable.
pub fn extractinate_item(
    item_id: u16,
    is_chlorophyte: bool,
    is_hardmode: bool,
    rng_seed: u64,
) -> Option<Vec<(u16, i32)>> {
    let h1 = splitmix64(rng_seed ^ (u64::from(item_id) << 32) ^ u64::from(is_chlorophyte));
    let h2 = splitmix64(h1);
    let h3 = splitmix64(h2);

    match item_id {
        // Silt Block (424), Slush Block (1103), Desert Fossil (3347)
        424 | 1103 | 3347 => {
            let is_fossil = item_id == 3347;
            let roll = h1 % 10_000;

            // Ultra-rare Amber Mosquito pet drop (Item 1242; ~0.06% fossil, ~0.02% silt/slush, boosted on Chlorophyte)
            let mosquito_thresh = if is_fossil {
                if is_chlorophyte {
                    12
                } else {
                    6
                }
            } else if is_chlorophyte {
                4
            } else {
                2
            };
            if roll < mosquito_thresh {
                return Some(vec![(1242, 1), (999, 1)]);
            }

            // Desert Fossil: authentic Sturdy Fossil (3380) & elevated Amber (999) table
            if is_fossil && roll < 1_600 {
                let count = 1 + (h2 % 3) as i32;
                return Some(vec![(3380, count)]);
            }
            if is_fossil && roll < 2_500 {
                let count = 1 + (h2 % 2) as i32;
                return Some(vec![(999, count)]);
            }

            // Chlorophyte Extractinator in Hardmode yields Hardmode Ores (~22% chance)
            if is_chlorophyte && is_hardmode && roll < 4_200 {
                let ore = HARDMODE_ORES[(h2 as usize) % HARDMODE_ORES.len()];
                let count = 1 + (h3 % 3) as i32;
                return Some(vec![(ore, count)]);
            }

            // Gems (~14% chance, including Amber 999)
            if roll < 5_600 {
                let gem = EXTRACTINATOR_GEMS[(h2 as usize) % EXTRACTINATOR_GEMS.len()];
                let count = 1 + (h3 % 2) as i32;
                return Some(vec![(gem, count)]);
            }

            // Pre-Hardmode Ores (~24% chance)
            if roll < 8_000 {
                let ore = PRE_HARDMODE_ORES[(h2 as usize) % PRE_HARDMODE_ORES.len()];
                let count = 1 + (h3 % 4) as i32;
                return Some(vec![(ore, count)]);
            }

            // Coins (~20% chance: Platinum rare, Gold uncommon, Silver/Copper common)
            let coin_roll = h2 % 1000;
            let (coin_id, coin_count) = if coin_roll == 0 {
                (74u16, 1) // Platinum Coin
            } else if coin_roll < 35 {
                (73u16, 1 + (h3 % 3) as i32) // Gold Coin
            } else if coin_roll < 420 {
                (72u16, 2 + (h3 % 18) as i32) // Silver Coin
            } else {
                (71u16, 5 + (h3 % 45) as i32) // Copper Coin
            };
            Some(vec![(coin_id, coin_count)])
        }

        // Mosses & Glowing Mosses -> cycle into Glowing Moss variants
        4349..=4354 | 4377 | 4378 | 4389 | 5127 | 5128 => {
            let mut idx = (h1 as usize) % GLOWING_MOSSES.len();
            if GLOWING_MOSSES[idx] == item_id {
                idx = (idx + 1) % GLOWING_MOSSES.len();
            }
            let count = if is_chlorophyte { 2 } else { 1 };
            Some(vec![(GLOWING_MOSSES[idx], count)])
        }

        // Fishing Junk: Old Shoe (2337), Fishing Seaweed (2338), Tin Can (2339)
        2337..=2339 => {
            let roll = h1 % 100;
            if roll < 45 {
                // Apprentice (2674), Journeyman (2675), or Master Bait (2676)
                let bait_id = if roll < 5 {
                    2676
                } else if roll < 20 {
                    2675
                } else {
                    2674
                };
                Some(vec![(bait_id, 1 + (h2 % 2) as i32)])
            } else if roll < 75 {
                let ore = PRE_HARDMODE_ORES[(h2 as usize) % PRE_HARDMODE_ORES.len()];
                Some(vec![(ore, 1 + (h3 % 3) as i32)])
            } else {
                Some(vec![(72, 1 + (h2 % 5) as i32)]) // Silver Coins
            }
        }

        _ => None,
    }
}

// =========================================================================
// 2. Pots Loot & Coin Portals (Tile 28)
// =========================================================================

/// Output of smashing a breakable Pot (`Tile 28`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PotLootResult {
    /// Dropped `(item_id, stack)` pairs.
    pub items: Vec<(u16, i32)>,
    /// Whether smashing this pot opened a rare Coin Portal (`1/500` chance).
    pub spawn_coin_portal: bool,
}

/// Rolls authentic Terraria 1.4.5.0 loot for breaking a Pot (`Tile 28`) in `biome` at `depth_y`.
pub fn roll_pot_loot(
    biome: BiomeType,
    depth_y: i32,
    surface_y: i32,
    is_hardmode: bool,
    rng_seed: u64,
) -> PotLootResult {
    let h1 = splitmix64(rng_seed ^ ((depth_y as u64) << 16) ^ u64::from(is_hardmode));
    let h2 = splitmix64(h1);
    let h3 = splitmix64(h2);

    // Authentic 1-in-500 Coin Portal chance
    let spawn_coin_portal = h1.is_multiple_of(500);
    if spawn_coin_portal {
        let gold_coins = 5 + (h2 % 11) as i32;
        return PotLootResult {
            items: vec![(73, gold_coins)],
            spawn_coin_portal: true,
        };
    }

    let mut items = Vec::with_capacity(4);
    let is_underground = depth_y > surface_y;

    let biome_torch: u16 = match biome {
        BiomeType::Snow => 974,       // Ice Torch
        BiomeType::Jungle => 4385,    // Jungle Torch
        BiomeType::Underworld => 433, // Demon Torch
        BiomeType::Corruption => 4386,
        BiomeType::Crimson => 4387,
        BiomeType::Hallow => 4388,
        BiomeType::Desert => 4384,
        BiomeType::Forest | BiomeType::Dungeon => 8, // Standard Torch
    };

    // Rare Dungeon Golden Key (327) from Dungeon Pots
    if biome == BiomeType::Dungeon && h2.is_multiple_of(35) {
        items.push((327, 1));
    }

    // Rare Potion table (~12% chance)
    if (h1 % 100) < 12 {
        let potion_id = if biome == BiomeType::Underworld {
            const UW_POTIONS: [u16; 4] = [288, 2348, 305, 2351]; // Obsidian Skin, Inferno, Gravitation, Teleportation
            UW_POTIONS[(h2 as usize) % UW_POTIONS.len()]
        } else if is_underground {
            const UG_POTIONS: [u16; 5] = [292, 298, 296, 2322, 2350]; // Ironskin, Shine, Spelunker, Mining, Recall
            UG_POTIONS[(h2 as usize) % UG_POTIONS.len()]
        } else {
            const SURF_POTIONS: [u16; 4] = [290, 292, 298, 2350]; // Swiftness, Ironskin, Shine, Recall
            SURF_POTIONS[(h2 as usize) % SURF_POTIONS.len()]
        };
        items.push((potion_id, 1));
    }

    // Primary consumable / utility drop
    match h2 % 6 {
        0 => {
            // Torches or Glowsticks
            let count = 4 + (h3 % 9) as i32;
            items.push((biome_torch, count));
        }
        1 => {
            // Ammunition
            let (ammo_id, count) = if biome == BiomeType::Underworld {
                (265, 10 + (h3 % 11) as i32) // Hellfire Arrow
            } else if is_hardmode {
                (278, 10 + (h3 % 11) as i32) // Silver Bullet
            } else if is_underground {
                (51, 8 + (h3 % 9) as i32) // Jester's Arrow
            } else {
                (40, 10 + (h3 % 11) as i32) // Wooden Arrow
            };
            items.push((ammo_id, count));
        }
        2 => {
            // Healing Potion (188 in Hardmode/Underworld/Dungeon, Lesser 28 otherwise)
            let heal_id =
                if is_hardmode || matches!(biome, BiomeType::Underworld | BiomeType::Dungeon) {
                    188
                } else {
                    28
                };
            items.push((heal_id, 1 + (h3 % 2) as i32));
        }
        3 => {
            // Explosives / Thrown utility
            let (util_id, count) = if is_underground {
                (166, 1 + (h3 % 4) as i32) // Bomb
            } else {
                (42, 6 + (h3 % 7) as i32) // Shuriken
            };
            items.push((util_id, count));
        }
        4 => {
            // Rope (965) or Glowstick (282)
            if is_underground {
                items.push((282, 4 + (h3 % 6) as i32));
            } else {
                items.push((965, 20 + (h3 % 21) as i32));
            }
        }
        _ => {
            // Recall Potion (2350) + Torches
            items.push((2350, 1));
            items.push((biome_torch, 3 + (h3 % 5) as i32));
        }
    }

    // Coin drop scaled by depth, biome, and Hardmode
    let base_silver = if biome == BiomeType::Underworld {
        8 + (h3 % 15) as i32
    } else if is_underground {
        3 + (h3 % 8) as i32
    } else {
        1 + (h3 % 4) as i32
    };
    let silver = if is_hardmode {
        base_silver * 2
    } else {
        base_silver
    };
    items.push((72, silver));

    PotLootResult {
        items,
        spawn_coin_portal: false,
    }
}

// =========================================================================
// 3. Herbs Blooming & Staff of Regrowth (Tile 82/83/84)
// =========================================================================

/// Canonical Terraria 1.4.5.0 alchemical herb species (`Tile 82/83/84`, styles `0..=6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HerbKind {
    Daybloom,
    Moonglow,
    Blinkroot,
    Deathweed,
    Waterleaf,
    Fireblossom,
    Shiverthorn,
}

impl HerbKind {
    /// Returns the canonical `(herb_item_id, seed_item_id)` pair for this herb.
    #[inline]
    pub const fn item_and_seed_ids(self) -> (u16, u16) {
        match self {
            Self::Daybloom => (313, 307),
            Self::Moonglow => (314, 308),
            Self::Blinkroot => (315, 309),
            Self::Deathweed => (316, 310),
            Self::Waterleaf => (317, 311),
            Self::Fireblossom => (318, 312),
            Self::Shiverthorn => (2358, 2357),
        }
    }
}

/// Evaluates whether a mature herb of `kind` is currently blooming under Terraria 1.4.5.0 rules.
///
/// `time_of_day` uses Terraria's tick scale (`0.0..=54000.0` during daytime, `0.0..=32400.0` at night):
/// - `Daybloom`: blooms during daytime (`is_daytime`).
/// - `Moonglow`: blooms during nighttime (`!is_daytime`).
/// - `Blinkroot`: toggles periodically regardless of day/night (every `3600` ticks).
/// - `Deathweed`: blooms at night during a Blood Moon or Full Moon.
/// - `Waterleaf`: blooms while raining.
/// - `Fireblossom`: blooms during late afternoon/sunset (`40500.0..=54000.0` daytime, not raining).
/// - `Shiverthorn`: remains blooming once mature regardless of time or weather.
pub fn is_herb_blooming(
    kind: HerbKind,
    is_daytime: bool,
    is_raining: bool,
    is_blood_moon: bool,
    is_full_moon: bool,
    time_of_day: f64,
) -> bool {
    match kind {
        HerbKind::Daybloom => is_daytime,
        HerbKind::Moonglow => !is_daytime,
        HerbKind::Blinkroot => ((time_of_day.max(0.0) as u64) / 3600).is_multiple_of(2),
        HerbKind::Deathweed => !is_daytime && (is_blood_moon || is_full_moon),
        HerbKind::Waterleaf => is_raining,
        HerbKind::Fireblossom => {
            is_daytime && !is_raining && (40_500.0..=54_000.0).contains(&time_of_day)
        }
        HerbKind::Shiverthorn => true,
    }
}

/// Computes harvested `(herb_id, herb_count, seed_id, seed_count)` when cutting a mature herb.
///
/// - Blooming without Staff of Regrowth: `1` herb + `2` seeds.
/// - Blooming with Staff of Regrowth (`Item 213` / Axe of Regrowth `5295`): `2` herbs + `4` seeds.
/// - Non-blooming without Staff of Regrowth: `1` herb + `0` seeds.
/// - Non-blooming with Staff of Regrowth (wild mature herb): `1` herb + `1` seed.
pub fn harvest_herb(
    kind: HerbKind,
    blooming: bool,
    with_staff_of_regrowth: bool,
) -> (u16, i32, u16, i32) {
    let (herb_id, seed_id) = kind.item_and_seed_ids();
    match (blooming, with_staff_of_regrowth) {
        (true, true) => (herb_id, 2, seed_id, 4),
        (true, false) => (herb_id, 1, seed_id, 2),
        (false, true) => (herb_id, 1, seed_id, 1),
        (false, false) => (herb_id, 1, seed_id, 0),
    }
}

// =========================================================================
// 4. Proximity Arena Station Aura Scanner
// =========================================================================

/// Result of scanning nearby arena buff stations and luck fixtures around a tile position.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StationAuraScan {
    /// Sorted, deduplicated canonical Terraria `BuffID`s granted by nearby stations.
    pub buff_ids: Vec<u16>,
    /// `true` when an active Garden Gnome (`Tile 567`) is within range (`+0.2` Luck).
    pub garden_gnome_nearby: bool,
}

/// Scans `[center - radius_tiles ..= center + radius_tiles]` for active, non-actuated
/// Terraria arena buff stations and Garden Gnomes:
///
/// - Campfire (`Tile 215`) -> Buff `87` (Cozy Fire)
/// - Heart Lantern (`Tile 42`, style `9`) -> Buff `89` (Heart Lamp)
/// - Star in a Bottle (`Tile 42`, style `7`) -> Buff `100` (Star in a Bottle)
/// - Bast Statue (`Tile 506`) -> Buff `215` (The Bast Defense)
/// - Sunflower (`Tile 27`) -> Buff `146` (Happy!)
/// - Peace Candle (`Tile 372`) -> Buff `157` (Peace Candle)
/// - Water Candle (`Tile 49`) -> Buff `86` (Water Candle)
/// - Shadow Candle (`Tile 646`) -> Buff `350` (Shadow Candle)
/// - Garden Gnome (`Tile 567`) -> `garden_gnome_nearby = true` (`+0.2` Luck)
pub fn scan_nearby_station_buffs(
    world: &WorldMap,
    center: TilePos,
    radius_tiles: i32,
) -> StationAuraScan {
    let r = radius_tiles.max(0);
    let min_x = (center.x - r).max(0);
    let max_x = (center.x + r).min(world.width_tiles as i32 - 1);
    let min_y = (center.y - r).max(0);
    let max_y = (center.y + r).min(world.height_tiles as i32 - 1);

    let mut has_campfire = false;
    let mut has_heart_lantern = false;
    let mut has_star_bottle = false;
    let mut has_bast_statue = false;
    let mut has_sunflower = false;
    let mut has_peace_candle = false;
    let mut has_water_candle = false;
    let mut has_shadow_candle = false;
    let mut garden_gnome_nearby = false;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let Some(tile) = world.get_tile(TilePos::new(x, y)) else {
                continue;
            };
            if !tile.is_active() || tile.is_in_active() {
                continue;
            }
            match tile.tile_id {
                215 => has_campfire = true,
                42 if tile.frame_y >= 0 => {
                    let style = (tile.frame_y / 36) as u16;
                    if style == HEART_LANTERN_STYLE {
                        has_heart_lantern = true;
                    } else if style == STAR_IN_A_BOTTLE_STYLE {
                        has_star_bottle = true;
                    }
                }
                506 => has_bast_statue = true,
                27 => has_sunflower = true,
                372 => has_peace_candle = true,
                49 => has_water_candle = true,
                646 => has_shadow_candle = true,
                567 => garden_gnome_nearby = true,
                _ => {}
            }
        }
    }

    let mut buff_ids = Vec::new();
    if has_water_candle {
        buff_ids.push(86);
    }
    if has_campfire {
        buff_ids.push(87);
    }
    if has_heart_lantern {
        buff_ids.push(89);
    }
    if has_star_bottle {
        buff_ids.push(100);
    }
    if has_sunflower {
        buff_ids.push(146);
    }
    if has_peace_candle {
        buff_ids.push(157);
    }
    if has_bast_statue {
        buff_ids.push(215);
    }
    if has_shadow_candle {
        buff_ids.push(350);
    }

    StationAuraScan {
        buff_ids,
        garden_gnome_nearby,
    }
}

// =========================================================================
// 5. Bed Sleep State
// =========================================================================

/// Tracks whether the player is currently sleeping in a placed Bed (`Tile 79`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BedSleepState {
    /// `true` while the player is actively sleeping in a Bed.
    pub is_sleeping: bool,
    /// Anchor tile coordinate of the Bed currently occupied (if any).
    pub bed_pos: Option<TilePos>,
}

impl BedSleepState {
    /// Creates an awake sleep state.
    #[inline]
    pub const fn new() -> Self {
        Self {
            is_sleeping: false,
            bed_pos: None,
        }
    }

    /// Transitions into sleeping inside the Bed located at `bed_pos`.
    #[inline]
    pub fn enter_bed(&mut self, bed_pos: TilePos) {
        self.is_sleeping = true;
        self.bed_pos = Some(bed_pos);
    }

    /// Wakes the player up and clears the active Bed coordinate.
    #[inline]
    pub fn leave_bed(&mut self) {
        self.is_sleeping = false;
        self.bed_pos = None;
    }

    /// Returns the active world time scale (`5.0` while sleeping, `1.0` awake).
    #[inline]
    pub const fn time_scale(&self) -> f32 {
        if self.is_sleeping {
            BED_SLEEP_TIME_SCALE
        } else {
            1.0
        }
    }

    /// Returns the active natural life regeneration multiplier (`1.5` while sleeping, `1.0` awake).
    #[inline]
    pub const fn regen_multiplier(&self) -> f32 {
        if self.is_sleeping {
            BED_SLEEP_REGEN_MULT
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::place_multi_tile_object;
    use crate::tile::Tile;

    #[test]
    fn extractinator_supports_silt_slush_fossil_moss_junk_and_hardmode_chlorophyte() {
        // Non-extractable items return None
        assert_eq!(extractinate_item(2, false, false, 42), None); // Dirt Block
        assert_eq!(extractinate_item(4956, true, true, 42), None); // Zenith

        // Silt (424) & Slush (1103) yield ores, gems, and coins
        let mut saw_ore = false;
        let mut saw_gem = false;
        let mut saw_coin = false;
        for seed in 0..500u64 {
            let drops = extractinate_item(424, false, false, seed).expect("Silt is extractable");
            assert!(!drops.is_empty());
            for &(id, qty) in &drops {
                assert!(qty > 0);
                if PRE_HARDMODE_ORES.contains(&id) {
                    saw_ore = true;
                }
                if EXTRACTINATOR_GEMS.contains(&id) {
                    saw_gem = true;
                }
                if matches!(id, 71..=74) {
                    saw_coin = true;
                }
            }
        }
        assert!(saw_ore && saw_gem && saw_coin);
        assert!(extractinate_item(1103, false, false, 7).is_some());

        // Desert Fossil (3347) yields Sturdy Fossil (3380), Amber (999), and rare Amber Mosquito (1242)
        let mut saw_sturdy_fossil = false;
        let mut saw_amber = false;
        let mut saw_mosquito = false;
        for seed in 0..4_000u64 {
            let drops =
                extractinate_item(3347, true, false, seed).expect("Desert Fossil is extractable");
            for &(id, qty) in &drops {
                assert!(qty > 0);
                if id == 3380 {
                    saw_sturdy_fossil = true;
                }
                if id == 999 {
                    saw_amber = true;
                }
                if id == 1242 {
                    saw_mosquito = true;
                }
            }
        }
        assert!(
            saw_sturdy_fossil,
            "Desert Fossil must drop Sturdy Fossil (3380)"
        );
        assert!(saw_amber, "Desert Fossil must drop Amber (999)");
        assert!(
            saw_mosquito,
            "Desert Fossil must drop Amber Mosquito (1242)"
        );

        // Chlorophyte Extractinator in Hardmode yields Hardmode ores; regular Extractinator does not
        let mut regular_hm_ores = 0usize;
        let mut chloro_hm_ores = 0usize;
        for seed in 0..400u64 {
            for &(id, _) in &extractinate_item(424, false, true, seed).unwrap() {
                if HARDMODE_ORES.contains(&id) {
                    regular_hm_ores += 1;
                }
            }
            for &(id, _) in &extractinate_item(424, true, true, seed).unwrap() {
                if HARDMODE_ORES.contains(&id) {
                    chloro_hm_ores += 1;
                }
            }
        }
        assert_eq!(regular_hm_ores, 0);
        assert!(
            chloro_hm_ores > 0,
            "Chlorophyte Extractinator must yield Hardmode ores"
        );

        // Moss & Fishing Junk extract cleanly
        let moss_out = extractinate_item(4349, true, false, 12).expect("Green Moss is extractable");
        assert!(GLOWING_MOSSES.contains(&moss_out[0].0));
        assert_eq!(moss_out[0].1, 2);

        for junk in [2337u16, 2338, 2339] {
            let out = extractinate_item(junk, false, false, 55).expect("Fishing junk extractable");
            assert!(!out.is_empty());
        }
    }

    #[test]
    fn pot_loot_scales_by_biome_depth_hardmode_and_spawns_coin_portals() {
        let surface_res = roll_pot_loot(BiomeType::Forest, 100, 120, false, 7);
        assert!(!surface_res.items.is_empty());

        let uw_res = roll_pot_loot(BiomeType::Underworld, 950, 200, true, 13);
        assert!(!uw_res.items.is_empty());

        // Coin Portal triggers within deterministic search space (~1/500)
        let mut portal_hits = 0usize;
        for seed in 0..3_000u64 {
            let res = roll_pot_loot(BiomeType::Forest, 350, 150, false, seed);
            assert!(!res.items.is_empty());
            if res.spawn_coin_portal {
                portal_hits += 1;
                assert!(res.items.iter().any(|&(id, qty)| id == 73 && qty >= 5));
            }
        }
        assert!(portal_hits > 0, "Pot loot must trigger Coin Portals");
    }

    #[test]
    fn all_seven_herbs_bloom_rules_and_staff_of_regrowth_harvest_yields() {
        // Daybloom: day only
        assert!(is_herb_blooming(
            HerbKind::Daybloom,
            true,
            false,
            false,
            false,
            10_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Daybloom,
            false,
            false,
            false,
            false,
            10_000.0
        ));

        // Moonglow: night only
        assert!(is_herb_blooming(
            HerbKind::Moonglow,
            false,
            false,
            false,
            false,
            5_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Moonglow,
            true,
            false,
            false,
            false,
            5_000.0
        ));

        // Blinkroot: periodic toggle
        assert!(is_herb_blooming(
            HerbKind::Blinkroot,
            true,
            false,
            false,
            false,
            0.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Blinkroot,
            true,
            false,
            false,
            false,
            3_600.0
        ));
        assert!(is_herb_blooming(
            HerbKind::Blinkroot,
            false,
            false,
            false,
            false,
            7_200.0
        ));

        // Deathweed: night + (Blood Moon OR Full Moon)
        assert!(is_herb_blooming(
            HerbKind::Deathweed,
            false,
            false,
            true,
            false,
            5_000.0
        ));
        assert!(is_herb_blooming(
            HerbKind::Deathweed,
            false,
            false,
            false,
            true,
            5_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Deathweed,
            false,
            false,
            false,
            false,
            5_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Deathweed,
            true,
            false,
            true,
            true,
            5_000.0
        ));

        // Waterleaf: rain
        assert!(is_herb_blooming(
            HerbKind::Waterleaf,
            true,
            true,
            false,
            false,
            10_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Waterleaf,
            true,
            false,
            false,
            false,
            10_000.0
        ));

        // Fireblossom: late afternoon (40500..=54000), daytime, not raining
        assert!(is_herb_blooming(
            HerbKind::Fireblossom,
            true,
            false,
            false,
            false,
            45_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Fireblossom,
            true,
            true,
            false,
            false,
            45_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Fireblossom,
            true,
            false,
            false,
            false,
            15_000.0
        ));
        assert!(!is_herb_blooming(
            HerbKind::Fireblossom,
            false,
            false,
            false,
            false,
            45_000.0
        ));

        // Shiverthorn: always blooms once mature
        assert!(is_herb_blooming(
            HerbKind::Shiverthorn,
            false,
            false,
            false,
            false,
            0.0
        ));

        // Harvest yields across all 7 herbs with & without Staff of Regrowth
        for (kind, expected_herb, expected_seed) in [
            (HerbKind::Daybloom, 313, 307),
            (HerbKind::Moonglow, 314, 308),
            (HerbKind::Blinkroot, 315, 309),
            (HerbKind::Deathweed, 316, 310),
            (HerbKind::Waterleaf, 317, 311),
            (HerbKind::Fireblossom, 318, 312),
            (HerbKind::Shiverthorn, 2358, 2357),
        ] {
            let bare_unbloomed = harvest_herb(kind, false, false);
            assert_eq!(bare_unbloomed, (expected_herb, 1, expected_seed, 0));

            let staff_unbloomed = harvest_herb(kind, false, true);
            assert_eq!(staff_unbloomed, (expected_herb, 1, expected_seed, 1));

            let bare_bloomed = harvest_herb(kind, true, false);
            assert_eq!(bare_bloomed, (expected_herb, 1, expected_seed, 2));

            let staff_bloomed = harvest_herb(kind, true, true);
            assert_eq!(staff_bloomed, (expected_herb, 2, expected_seed, 4));
        }
    }

    #[test]
    fn arena_station_aura_scanner_detects_all_8_buff_stations_and_garden_gnome() {
        let world = WorldMap::new(64, 64);
        // Solid stone floor at y=30 and ceiling at y=20
        for x in 5..55 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 1;
            world.set_tile(TilePos::new(x, 30), floor);

            let mut ceil = Tile::EMPTY;
            ceil.set_active(true);
            ceil.tile_id = 1;
            world.set_tile(TilePos::new(x, 20), ceil);
        }

        // Place all arena buff stations inside radius around (25, 28)
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(10, 28),
            215,
            0
        )); // Campfire (3x2) -> 87
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(15, 21),
            42,
            HEART_LANTERN_STYLE
        )); // Heart Lantern -> 89
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(18, 21),
            42,
            STAR_IN_A_BOTTLE_STYLE
        )); // Star in a Bottle -> 100
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(20, 27),
            506,
            0
        )); // Bast Statue (2x3) -> 215
        assert!(place_multi_tile_object(&world, TilePos::new(24, 26), 27, 0)); // Sunflower (2x4) -> 146
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(28, 29),
            372,
            0
        )); // Peace Candle -> 157
        assert!(place_multi_tile_object(&world, TilePos::new(30, 29), 49, 0)); // Water Candle -> 86
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(32, 29),
            646,
            0
        )); // Shadow Candle -> 350
        assert!(place_multi_tile_object(
            &world,
            TilePos::new(35, 28),
            567,
            0
        )); // Garden Gnome -> luck

        let scan = scan_nearby_station_buffs(&world, TilePos::new(25, 28), 20);
        assert_eq!(scan.buff_ids, vec![86, 87, 89, 100, 146, 157, 215, 350]);
        assert!(scan.garden_gnome_nearby);

        // Out of range scan detects nothing
        let far = scan_nearby_station_buffs(&world, TilePos::new(60, 5), 3);
        assert!(far.buff_ids.is_empty());
        assert!(!far.garden_gnome_nearby);
    }

    #[test]
    fn bed_sleep_state_tracks_bed_and_accelerates_time_and_regen() {
        assert_eq!(BED_SLEEP_TIME_SCALE, 5.0);
        assert_eq!(BED_SLEEP_REGEN_MULT, 1.5);

        let mut sleep = BedSleepState {
            is_sleeping: false,
            bed_pos: None,
        };
        assert_eq!(sleep.time_scale(), 1.0);
        assert_eq!(sleep.regen_multiplier(), 1.0);

        let pos = TilePos::new(40, 20);
        sleep.enter_bed(pos);
        assert!(sleep.is_sleeping);
        assert_eq!(sleep.bed_pos, Some(pos));
        assert_eq!(sleep.time_scale(), 5.0);
        assert_eq!(sleep.regen_multiplier(), 1.5);

        sleep.leave_bed();
        assert!(!sleep.is_sleeping);
        assert_eq!(sleep.bed_pos, None);
    }
}
