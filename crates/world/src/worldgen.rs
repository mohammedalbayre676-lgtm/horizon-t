//! Procedural world generation for Terraria v1.4.5.0 (`.wld` format v315).
//!
//! Generates full-scale (Small 4200x1200, Medium 6400x1800, Large 8400x2400)
//! or custom-sized worlds deterministically from a 64-bit seed.
//!
//! Pipeline passes:
//! 1. Surface terrain heightmap & stratification (Surface, Underground, Cavern).
//! 2. Cave cellular/octave noise tunneling and underground water/lava pockets.
//! 3. Tiered pre-Hardmode ore veins (Copper/Tin, Iron/Lead, Silver/Tungsten, Gold/Platinum).
//! 4. Snow biome (surface snow, cavern ice).
//! 5. Desert biome (surface sand, underground hardened sand & sandstone).
//! 6. Jungle biome (jungle grass, mud, underground caverns, and Bee Hive with honey).
//! 7. Evil biome (Corruption or Crimson with chasms, Demon/Crimson Altars, and Shadow Orbs / Crimson Hearts).
//! 8. Dungeon (colored brick structure, surface entrance, and descending stairs/halls).
//! 9. Floating Islands (cloud, rain cloud, sunplate structure in the sky).
//! 10. Underworld (ash, hellstone veins, lava sea, and ruined obsidian houses).
//! 11. Spawn point placement and clearance.
//! 12. Complete metadata header synchronization.

use crate::interaction::place_altar;
use crate::special::{parse_secret_seed, secret_seed_from_u64, SecretSeedProfile};
use crate::tile::Tile;
use crate::wiring::{
    place_boulder, place_dart_trap, place_explosives, place_pressure_plate, place_wire, TrapType,
    WireColor,
};
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{LiquidType, TileId, TilePos, WallId};

// --- Tile ID constants used in generation ---
const DIRT: TileId = TileId(0);
const STONE: TileId = TileId(1);
const GRASS: TileId = TileId(2);
const COPPER_ORE: TileId = TileId(7);
const TIN_ORE: TileId = TileId(166);
const IRON_ORE: TileId = TileId(6);
const LEAD_ORE: TileId = TileId(167);
const SILVER_ORE: TileId = TileId(9);
const TUNGSTEN_ORE: TileId = TileId(168);
const GOLD_ORE: TileId = TileId(8);
const PLATINUM_ORE: TileId = TileId(169);
const CORRUPT_GRASS: TileId = TileId(23);
const EBONSTONE: TileId = TileId(25);
const SHADOW_ORB_OR_HEART: TileId = TileId(31);
const DUNGEON_BLUE_BRICK: TileId = TileId(41);
const DUNGEON_GREEN_BRICK: TileId = TileId(43);
const DUNGEON_PINK_BRICK: TileId = TileId(44);
const SAND: TileId = TileId(53);
const ASH: TileId = TileId(57);
const HELLSTONE: TileId = TileId(58);
const MUD: TileId = TileId(59);
const JUNGLE_GRASS: TileId = TileId(60);
const MUSHROOM_GRASS: TileId = TileId(70);
const GLOWING_MUSHROOM: TileId = TileId(71);
const GIANT_MUSHROOM: TileId = TileId(72);
const OBSIDIAN_BRICK: TileId = TileId(75);
const HELLFORGE: TileId = TileId(77);
const EBONSAND: TileId = TileId(112);
const SNOW: TileId = TileId(147);
const RICH_MAHOGANY: TileId = TileId(158);
const ICE: TileId = TileId(161);
const CLOUD: TileId = TileId(189);
const LIVING_WOOD: TileId = TileId(191);
const LEAF_BLOCK: TileId = TileId(192);
const RAIN_CLOUD: TileId = TileId(196);
const CRIMSON_GRASS: TileId = TileId(199);
const SUNPLATE: TileId = TileId(202);
const CRIMSTONE: TileId = TileId(203);
const HONEY_BLOCK: TileId = TileId(229);
const CRISPY_HONEY_BLOCK: TileId = TileId(230);
const CRIMSAND: TileId = TileId(234);
const MINECART_TRACK: TileId = TileId(314);
const BOREAL_WOOD: TileId = TileId(321);
const MARBLE_BLOCK: TileId = TileId(367);
const GRANITE_BLOCK: TileId = TileId(368);
const HIVE: TileId = TileId(384);
const SANDSTONE_CANONICAL: TileId = TileId(396);
const HARDENED_SAND_CANONICAL: TileId = TileId(397);
const HARDENED_SAND: TileId = TileId(398);
const SANDSTONE: TileId = TileId(400);
const DESERT_FOSSIL: TileId = TileId(404);
const SANDSTONE_BRICK: TileId = TileId(151);
const CONTAINERS_2: TileId = TileId(467);
const AETHERIUM_BLOCK: TileId = TileId(659);
const WOOD_BLOCK: TileId = TileId(30);
const PLATFORM: TileId = TileId(19);
const POT_TILE: TileId = TileId(28);
const COBWEB_TILE: TileId = TileId(51);
const SWORD_SHRINE_PILE: TileId = TileId(187);

// --- Wall ID constants used in generation (unsafe natural variants) ---
const DIRT_WALL_UNSAFE: WallId = WallId(2);
const STONE_WALL_UNSAFE: WallId = WallId(1);
const DUNGEON_BLUE_WALL: WallId = WallId(8);
const DUNGEON_GREEN_WALL: WallId = WallId(9);
const DUNGEON_PINK_WALL: WallId = WallId(94);
const OBSIDIAN_BRICK_WALL: WallId = WallId(14);
const PLANKED_WALL: WallId = WallId(27);
const SANDSTONE_BRICK_WALL: WallId = WallId(34);
const RICH_MAHOGANY_WALL: WallId = WallId(42);
const SPIDER_WALL_UNSAFE: WallId = WallId(62);
const FLOWER_WALL_UNSAFE: WallId = WallId(65);
const LIVING_WOOD_WALL: WallId = WallId(78);
const MUSHROOM_WALL_UNSAFE: WallId = WallId(80);
const SUNPLATE_WALL: WallId = WallId(82);
const BOREAL_WOOD_WALL: WallId = WallId(149);
const MARBLE_WALL_UNSAFE: WallId = WallId(178);
const GRANITE_WALL_UNSAFE: WallId = WallId(180);
const SANDSTONE_WALL_UNSAFE: WallId = WallId(187);
const HARDENED_SAND_WALL_UNSAFE: WallId = WallId(216);

/// Standard Terraria world size configurations and custom test sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorldSize {
    Small,
    Medium,
    Large,
    Custom { width: usize, height: usize },
}

impl WorldSize {
    pub const fn dimensions(&self) -> (usize, usize) {
        match *self {
            WorldSize::Small => (4200, 1200),
            WorldSize::Medium => (6400, 1800),
            WorldSize::Large => (8400, 2400),
            WorldSize::Custom { width, height } => (width, height),
        }
    }

    pub const fn width(&self) -> usize {
        self.dimensions().0
    }

    pub const fn height(&self) -> usize {
        self.dimensions().1
    }
}

/// Game mode / difficulty classification matching Terraria v1.4+.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum WorldDifficulty {
    #[default]
    Classic = 0,
    Expert = 1,
    Master = 2,
    Journey = 3,
}

impl From<i32> for WorldDifficulty {
    fn from(val: i32) -> Self {
        match val {
            1 => WorldDifficulty::Expert,
            2 => WorldDifficulty::Master,
            3 => WorldDifficulty::Journey,
            _ => WorldDifficulty::Classic,
        }
    }
}

impl From<WorldDifficulty> for i32 {
    fn from(val: WorldDifficulty) -> Self {
        val as i32
    }
}

/// Parameters configuring procedural world generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldGenConfig {
    pub size: WorldSize,
    pub seed: u64,
    pub crimson: bool,
    pub difficulty: WorldDifficulty,
}

impl WorldGenConfig {
    pub fn new(size: WorldSize, seed: u64, crimson: bool, difficulty: WorldDifficulty) -> Self {
        Self {
            size,
            seed,
            crimson,
            difficulty,
        }
    }

    /// Computes a deterministic 64-bit seed from a seed string (recognizing all 13 Terraria 1.4.5.0
    /// Secret Seeds, otherwise parsing an integer or FNV-1a hashing).
    pub fn from_seed_str(
        size: WorldSize,
        seed_str: &str,
        crimson: bool,
        difficulty: WorldDifficulty,
    ) -> Self {
        let profile = parse_secret_seed(seed_str);
        let seed = if let Some(canonical) = profile.canonical_seed_u64() {
            canonical
        } else if let Ok(n) = seed_str.trim().parse::<u64>() {
            n
        } else {
            let mut h = 0xcbf29ce484222325u64;
            for b in seed_str.as_bytes() {
                h ^= *b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            h
        };
        Self {
            size,
            seed,
            crimson,
            difficulty,
        }
    }

    /// Builder method applying a Terraria 1.4.5.0 secret seed string (or custom seed string)
    /// without altering existing struct literal compatibility.
    pub fn with_secret_seed_str(mut self, raw_seed: &str) -> Self {
        let profile = parse_secret_seed(raw_seed);
        if let Some(canonical) = profile.canonical_seed_u64() {
            self.seed = canonical;
        } else {
            let parsed = Self::from_seed_str(self.size, raw_seed, self.crimson, self.difficulty);
            self.seed = parsed.seed;
        }
        self
    }

    /// Resolves the [`SecretSeedProfile`] encoded in `self.seed` (empty for ordinary seeds).
    pub const fn secret_seed_profile(&self) -> SecretSeedProfile {
        secret_seed_from_u64(self.seed)
    }
}

/// Complete world header metadata generated alongside the `WorldMap`.
/// Fields mirror `terraria_world_format::header::WorldHeader` for zero-loss serialization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldGenHeader {
    pub version: u32,
    pub world_name: String,
    pub world_seed: String,
    pub world_generator_version: u64,
    pub unique_id: [u8; 16],
    pub world_id: i32,
    pub left_world: i32,
    pub right_world: i32,
    pub top_world: i32,
    pub bottom_world: i32,
    pub max_tiles_x: i32,
    pub max_tiles_y: i32,
    pub game_mode: i32,
    pub spawn_tile: TilePos,
    pub surface_layer: f64,
    pub rock_layer: f64,
    pub dungeon_x: i32,
    pub dungeon_y: i32,
    pub crimson: bool,
    pub tree_x: [i32; 3],
    pub tree_style: [i32; 4],
    pub cave_back_x: [i32; 3],
    pub cave_back_style: [i32; 4],
    pub ice_back_style: i32,
    pub jungle_back_style: i32,
    pub hell_back_style: i32,
    pub copper_tier_ore: i32,
    pub iron_tier_ore: i32,
    pub silver_tier_ore: i32,
    pub gold_tier_ore: i32,
    pub cobalt_tier_ore: i32,
    pub mythril_tier_ore: i32,
    pub adamantite_tier_ore: i32,
}

/// A chest populated during procedural world generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedChest {
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub items: Vec<(u16, i32)>,
}

/// Product of the procedural generation pipeline.
pub struct GeneratedWorld {
    pub map: WorldMap,
    pub header: WorldGenHeader,
    pub chests: Vec<GeneratedChest>,
}

impl GeneratedWorld {
    pub fn into_tuple(self) -> (WorldMap, WorldGenHeader) {
        (self.map, self.header)
    }
}

// =========================================================================
// Deterministic Randomness & Procedural Noise
// =========================================================================

/// Fast, deterministic 64-bit SplitMix PRNG.
#[derive(Debug, Clone)]
pub struct WorldRng {
    state: u64,
}

impl WorldRng {
    pub fn new(seed: u64) -> Self {
        let s = if seed == 0 { 0x853c49e6748fea9b } else { seed };
        let mut rng = Self { state: s };
        rng.next_u64();
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn gen_range_i32(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        let range = (max - min) as u64;
        min + (self.next_u64() % range) as i32
    }

    pub fn gen_range_usize(&mut self, min: usize, max: usize) -> usize {
        if min >= max {
            return min;
        }
        let range = (max - min) as u64;
        min + (self.next_u64() % range) as usize
    }

    pub fn gen_bool(&mut self, probability: f64) -> bool {
        self.next_f64() < probability
    }
}

/// 2D Value Noise with cubic Hermite interpolation and octave combination.
pub struct ValueNoise2D {
    perm: [u8; 512],
}

impl ValueNoise2D {
    pub fn new(rng: &mut WorldRng) -> Self {
        let mut p = [0u8; 256];
        for (i, val) in p.iter_mut().enumerate() {
            *val = i as u8;
        }
        for i in (1..256).rev() {
            let j = (rng.next_u64() as usize) % (i + 1);
            p.swap(i, j);
        }
        let mut perm = [0u8; 512];
        for i in 0..512 {
            perm[i] = p[i % 256];
        }
        Self { perm }
    }

    pub fn noise2d(&self, x: f64, y: f64) -> f64 {
        let xi = x.floor() as i64;
        let yi = y.floor() as i64;
        let xf = x - x.floor();
        let yf = y - y.floor();

        let u = xf * xf * (3.0 - 2.0 * xf);
        let v = yf * yf * (3.0 - 2.0 * yf);

        let x0 = (xi & 255) as usize;
        let x1 = ((xi + 1) & 255) as usize;
        let y0 = (yi & 255) as usize;
        let y1 = ((yi + 1) & 255) as usize;

        let p00 = self.perm[self.perm[x0] as usize + y0] as f64 / 255.0;
        let p10 = self.perm[self.perm[x1] as usize + y0] as f64 / 255.0;
        let p01 = self.perm[self.perm[x0] as usize + y1] as f64 / 255.0;
        let p11 = self.perm[self.perm[x1] as usize + y1] as f64 / 255.0;

        let x_interp0 = p00 + u * (p10 - p00);
        let x_interp1 = p01 + u * (p11 - p01);

        x_interp0 + v * (x_interp1 - x_interp0)
    }

    pub fn octave_noise2d(&self, x: f64, y: f64, octaves: usize, persistence: f64) -> f64 {
        let mut total = 0.0;
        let mut frequency = 1.0;
        let mut amplitude = 1.0;
        let mut max_val = 0.0;
        for _ in 0..octaves {
            total += self.noise2d(x * frequency, y * frequency) * amplitude;
            max_val += amplitude;
            amplitude *= persistence;
            frequency *= 2.0;
        }
        total / max_val
    }
}

// =========================================================================
// Tile Mutator Helper
// =========================================================================

#[inline]
fn set_tile_at(map: &WorldMap, x: i32, y: i32, tile: Tile) {
    if x < 0 || y < 0 || x >= map.width_tiles as i32 || y >= map.height_tiles as i32 {
        return;
    }
    let pos = TilePos::new(x, y);
    let chunk_pos = pos.to_chunk_pos();
    if let Some(chunk_arc) = map.chunks.get(&chunk_pos) {
        let mut chunk = chunk_arc.write();
        let (lx, ly) = pos.local_in_chunk();
        chunk.set_tile(lx, ly, tile);
    }
}

#[inline]
fn get_tile_at(map: &WorldMap, x: i32, y: i32) -> Option<Tile> {
    if x < 0 || y < 0 || x >= map.width_tiles as i32 || y >= map.height_tiles as i32 {
        return None;
    }
    let pos = TilePos::new(x, y);
    let chunk_pos = pos.to_chunk_pos();
    let chunk_arc = map.chunks.get(&chunk_pos)?;
    let chunk = chunk_arc.read();
    let (lx, ly) = pos.local_in_chunk();
    Some(*chunk.get_tile(lx, ly))
}

#[inline]
fn solid_tile(id: TileId) -> Tile {
    let mut t = Tile::EMPTY;
    t.set_active(true);
    t.set_type(id);
    t
}

#[inline]
fn solid_tile_with_wall(id: TileId, wall: WallId) -> Tile {
    let mut t = Tile::EMPTY;
    t.set_active(true);
    t.set_type(id);
    t.set_wall(wall);
    t
}

#[inline]
fn liquid_tile(kind: LiquidType, amount: u8) -> Tile {
    let mut t = Tile::EMPTY;
    t.set_liquid(kind, amount);
    t
}

// =========================================================================
// Procedural World Generation Engine
// =========================================================================

/// Generates a complete procedural Terraria world matching v1.4.5.0 standards,
/// automatically applying any Terraria 1.4.5.0 Secret Seed encoded in `config.seed`.
pub fn generate_world(config: WorldGenConfig) -> GeneratedWorld {
    let profile = config.secret_seed_profile();
    generate_world_with_profile(config, profile)
}

/// Generates a complete procedural Terraria world with an explicit [`SecretSeedProfile`]
/// (supporting any of the 13 secret seeds or custom multi-seed combinations).
#[allow(clippy::needless_range_loop)]
pub fn generate_world_with_profile(
    config: WorldGenConfig,
    profile: SecretSeedProfile,
) -> GeneratedWorld {
    let profile = profile.normalize();
    let (width, height) = config.size.dimensions();
    let map = WorldMap::new(width, height);
    let mut rng = WorldRng::new(config.seed);
    let noise = ValueNoise2D::new(&mut rng);

    let w_f64 = width as f64;
    let h_f64 = height as f64;

    // Standard Terraria layer thresholds
    let surface_layer = h_f64 * 0.32;
    let rock_layer = h_f64 * 0.48;
    let underworld_layer = if height >= 600 {
        height - 180
    } else {
        (h_f64 * 0.85).round() as usize
    };

    // --- Pass 1: Terrain Heightmap & Base Stratification ---
    let ocean_w = (width / 12).clamp(25, 360);
    let sea_level = (surface_layer + 5.0) as usize;
    let mut heightmap = vec![0usize; width];

    for (x, height_slot) in heightmap.iter_mut().enumerate() {
        let base_surf = surface_layer
            + noise.octave_noise2d(x as f64 * 0.008, 0.0, 4, 0.5) * (surface_layer * 0.18)
            - (surface_layer * 0.09);

        // Ocean depression curves on left and right edges
        let surf_y = if x < ocean_w {
            let t = x as f64 / ocean_w as f64;
            let ocean_depth = surface_layer + 25.0;
            base_surf * t + ocean_depth * (1.0 - t)
        } else if x >= width - ocean_w {
            let t = (width - 1 - x) as f64 / ocean_w as f64;
            let ocean_depth = surface_layer + 25.0;
            base_surf * t + ocean_depth * (1.0 - t)
        } else {
            base_surf
        };

        let h_int = (surf_y as usize).clamp(10, underworld_layer.saturating_sub(20));
        *height_slot = h_int;

        for y in 0..height {
            let y_i32 = y as i32;
            let x_i32 = x as i32;

            if y < h_int {
                // Above terrain: Water if in ocean depression below sea level, else Air
                if (x < ocean_w || x >= width - ocean_w) && y >= sea_level {
                    set_tile_at(&map, x_i32, y_i32, liquid_tile(LiquidType::Water, 255));
                }
            } else if y == h_int {
                // Surface top block
                if x < ocean_w || x >= width - ocean_w {
                    set_tile_at(&map, x_i32, y_i32, solid_tile(SAND));
                } else {
                    set_tile_at(&map, x_i32, y_i32, solid_tile(GRASS));
                }
            } else if (y as f64) < rock_layer {
                // Underground Dirt layer
                if x < ocean_w || x >= width - ocean_w {
                    set_tile_at(&map, x_i32, y_i32, solid_tile(SAND));
                } else {
                    let trans_noise = noise.noise2d(x as f64 * 0.05, y as f64 * 0.05);
                    let block = if (y as f64) > rock_layer - 15.0 && trans_noise > 0.5 {
                        STONE
                    } else {
                        DIRT
                    };
                    set_tile_at(
                        &map,
                        x_i32,
                        y_i32,
                        solid_tile_with_wall(block, DIRT_WALL_UNSAFE),
                    );
                }
            } else if y < underworld_layer {
                // Cavern Stone layer
                set_tile_at(
                    &map,
                    x_i32,
                    y_i32,
                    solid_tile_with_wall(STONE, STONE_WALL_UNSAFE),
                );
            } else {
                // Underworld default Ash (carved out in Pass 10)
                set_tile_at(&map, x_i32, y_i32, solid_tile(ASH));
            }
        }
    }

    // --- Pass 2: Caves & Underground Tunnels ---
    let cave_start_y = (surface_layer as usize + 12).min(underworld_layer);
    for x in 0..width {
        let x_i32 = x as i32;
        for y in cave_start_y..underworld_layer {
            let y_i32 = y as i32;
            let n1 = noise.octave_noise2d(x as f64 * 0.032, y as f64 * 0.032, 3, 0.5);
            let n2 =
                noise.octave_noise2d(x as f64 * 0.065 + 137.0, y as f64 * 0.065 + 249.0, 2, 0.5);

            // Worm-like carve threshold
            if n1 > 0.63 || (n1 > 0.48 && n2 > 0.68) {
                let wall = if (y as f64) < rock_layer {
                    DIRT_WALL_UNSAFE
                } else {
                    STONE_WALL_UNSAFE
                };
                let mut empty = Tile::EMPTY;
                empty.set_wall(wall);

                // Deep pools of water / lava in cave pockets
                if y > (rock_layer as usize + (underworld_layer - rock_layer as usize) / 2)
                    && n2 > 0.78
                {
                    empty.set_liquid(LiquidType::Water, 255);
                } else if y > underworld_layer.saturating_sub(25) && n2 > 0.72 {
                    empty.set_liquid(LiquidType::Lava, 255);
                }

                set_tile_at(&map, x_i32, y_i32, empty);
            }
        }
    }

    // --- Pass 3: Ores (Tiered Pre-Hardmode Ores) ---
    let copper_tier_ore = if rng.gen_bool(0.5) {
        COPPER_ORE.0 as i32
    } else {
        TIN_ORE.0 as i32
    };
    let iron_tier_ore = if rng.gen_bool(0.5) {
        IRON_ORE.0 as i32
    } else {
        LEAD_ORE.0 as i32
    };
    let silver_tier_ore = if rng.gen_bool(0.5) {
        SILVER_ORE.0 as i32
    } else {
        TUNGSTEN_ORE.0 as i32
    };
    let gold_tier_ore = if rng.gen_bool(0.5) {
        GOLD_ORE.0 as i32
    } else {
        PLATINUM_ORE.0 as i32
    };

    let area_scale = ((width * height) as f64 / (4200.0 * 1200.0)).max(0.015);
    let ore_tiers = [
        (
            TileId(copper_tier_ore as u16),
            (surface_layer as usize + 5),
            underworld_layer,
            (250.0 * area_scale).max(8.0) as usize,
            7,
        ),
        (
            TileId(iron_tier_ore as u16),
            (surface_layer as usize + 20),
            underworld_layer,
            (190.0 * area_scale).max(6.0) as usize,
            8,
        ),
        (
            TileId(silver_tier_ore as u16),
            (rock_layer as usize).saturating_sub(15),
            underworld_layer,
            (140.0 * area_scale).max(5.0) as usize,
            9,
        ),
        (
            TileId(gold_tier_ore as u16),
            (rock_layer as usize + 15),
            underworld_layer,
            (90.0 * area_scale).max(4.0) as usize,
            9,
        ),
    ];

    for (ore_id, min_y, max_y, count, r) in ore_tiers {
        for _ in 0..count {
            let cx = rng.gen_range_usize(ocean_w + 10, width.saturating_sub(ocean_w + 10));
            let cy = rng.gen_range_usize(min_y, max_y.max(min_y + 1));
            spawn_ore_vein(&map, &mut rng, cx as i32, cy as i32, ore_id, r);
        }
    }

    // --- Pass 4: Snow Biome (Tundra) ---
    let snow_start = (w_f64 * 0.62) as usize;
    let snow_end = (w_f64 * 0.80) as usize;
    let snow_depth = (rock_layer + (underworld_layer as f64 - rock_layer) * 0.45) as usize;

    for x in snow_start..snow_end {
        let x_i32 = x as i32;
        let surf = heightmap[x];
        for y in surf..snow_depth {
            let y_i32 = y as i32;
            if let Some(t) = get_tile_at(&map, x_i32, y_i32) {
                if t.is_active() {
                    let is_ice = (y as f64) > surface_layer + 15.0;
                    let new_id = if is_ice { ICE } else { SNOW };
                    let mut modified = t;
                    modified.set_type(new_id);
                    set_tile_at(&map, x_i32, y_i32, modified);
                }
            }
        }
    }

    // --- Pass 5: Desert Biome ---
    // Reserve the central surface for a forest spawn, between evil and snow.
    // The old interval straddled width / 2 and left only a five-tile grass patch.
    let desert_start = (w_f64 * 0.81) as usize;
    let desert_end = (w_f64 * 0.91) as usize;
    let desert_depth = (surface_layer + 40.0) as usize;

    for x in desert_start..desert_end {
        let x_i32 = x as i32;
        let surf = heightmap[x];
        for y in surf..desert_depth {
            let y_i32 = y as i32;
            if let Some(t) = get_tile_at(&map, x_i32, y_i32) {
                if t.is_active() {
                    let depth_from_surf = y - surf;
                    let new_id = if depth_from_surf < 12 {
                        SAND
                    } else if depth_from_surf < 24 {
                        HARDENED_SAND
                    } else {
                        SANDSTONE
                    };
                    let mut modified = t;
                    modified.set_type(new_id);
                    set_tile_at(&map, x_i32, y_i32, modified);
                }
            }
        }
    }

    // --- Pass 6: Jungle Biome (with Bee Hive) ---
    let jungle_start = (w_f64 * 0.16) as usize;
    let jungle_end = (w_f64 * 0.34) as usize;
    let jungle_depth = (rock_layer + (underworld_layer as f64 - rock_layer) * 0.65) as usize;

    for x in jungle_start..jungle_end {
        let x_i32 = x as i32;
        let surf = heightmap[x];
        for y in surf..jungle_depth {
            let y_i32 = y as i32;
            if let Some(t) = get_tile_at(&map, x_i32, y_i32) {
                if t.is_active() {
                    let new_id = if y == surf { JUNGLE_GRASS } else { MUD };
                    let mut modified = t;
                    modified.set_type(new_id);
                    set_tile_at(&map, x_i32, y_i32, modified);
                }
            }
        }
    }

    // Carve Bee Hive inside the Underground Jungle
    let hive_cx = ((jungle_start + jungle_end) / 2) as i32;
    let hive_cy = (rock_layer as i32 + 25).min(underworld_layer as i32 - 30);
    let hive_rx = ((width / 130).clamp(8, 28)) as i32;
    let hive_ry = ((height / 90).clamp(6, 18)) as i32;

    for dy in -hive_ry - 3..=hive_ry + 3 {
        for dx in -hive_rx - 4..=hive_rx + 4 {
            let nx = dx as f64 / hive_rx as f64;
            let ny = dy as f64 / hive_ry as f64;
            let dist = (nx * nx + ny * ny).sqrt();

            let tx = hive_cx + dx;
            let ty = hive_cy + dy;

            if dist <= 0.85 {
                // Inside hollow hive: Honey pool at the bottom, air above
                let mut cell = Tile::EMPTY;
                if dy > hive_ry / 2 {
                    if dy == hive_ry {
                        cell = solid_tile(HONEY_BLOCK);
                    } else {
                        cell = liquid_tile(LiquidType::Honey, 255);
                    }
                }
                set_tile_at(&map, tx, ty, cell);
            } else if dist <= 1.20 {
                // Hive outer shell
                set_tile_at(&map, tx, ty, solid_tile(HIVE));
            }
        }
    }

    // --- Pass 7: Evil Biome (Corruption or Crimson) + Chasms, Altars & Orbs ---
    let evil_start = (w_f64 * 0.35) as usize;
    let evil_end = (w_f64 * 0.45) as usize;
    let evil_depth = (rock_layer + (underworld_layer as f64 - rock_layer) * 0.40) as usize;

    let evil_grass = if config.crimson {
        CRIMSON_GRASS
    } else {
        CORRUPT_GRASS
    };
    let evil_stone = if config.crimson { CRIMSTONE } else { EBONSTONE };
    let evil_sand = if config.crimson { CRIMSAND } else { EBONSAND };

    for x in evil_start..evil_end {
        let x_i32 = x as i32;
        let surf = heightmap[x];
        for y in surf..evil_depth {
            let y_i32 = y as i32;
            if let Some(t) = get_tile_at(&map, x_i32, y_i32) {
                if t.is_active() {
                    let mut modified = t;
                    if t.tile_id == GRASS.0 {
                        modified.set_type(evil_grass);
                    } else if t.tile_id == SAND.0 {
                        modified.set_type(evil_sand);
                    } else {
                        modified.set_type(evil_stone);
                    }
                    set_tile_at(&map, x_i32, y_i32, modified);
                }
            }
        }
    }

    // Carve 3 vertical chasms with Demon/Crimson Altars (3+) and Shadow Orbs/Crimson Hearts (6+)
    // so both Corruption and Crimson worlds have >= 2 full natural 3-break boss cycles plus repeat summons.
    let evil_span = (evil_end - evil_start).max(12);
    let chasm_centers = [
        evil_start + evil_span / 4,
        evil_start + evil_span / 2,
        evil_start + (evil_span * 3) / 4,
    ];
    let orb_style = if config.crimson { 1i16 } else { 0i16 };

    for &chasm_x in &chasm_centers {
        let chasm_x_i32 = chasm_x as i32;
        let surf = heightmap[chasm_x];
        let chasm_bottom = (surf + 45).min(underworld_layer - 10);

        for y in surf..chasm_bottom {
            let y_i32 = y as i32;
            for dx in -2..=2 {
                set_tile_at(&map, chasm_x_i32 + dx, y_i32, Tile::EMPTY);
            }
        }

        // Place a Demon/Crimson Altar (Tile 26, 3x2) at the bottom floor
        let altar_pos = TilePos::new(chasm_x_i32 - 1, chasm_bottom as i32);
        // Ensure supporting blocks beneath the altar
        for dx in 0..3 {
            set_tile_at(
                &map,
                altar_pos.x + dx,
                altar_pos.y + 2,
                solid_tile(evil_stone),
            );
        }
        place_altar(&map, altar_pos, config.crimson);

        // Place 2 reachable Shadow Orbs / Crimson Hearts (Tile 31, 2x2) in side alcoves off each chasm.
        let orb_offsets = [(-5i32, 4usize), (4i32, 14usize)];
        for (dx_alcove, dy_above_bottom) in orb_offsets {
            let orb_y = chasm_bottom.saturating_sub(dy_above_bottom).max(surf + 6) as i32;
            let orb_pos = TilePos::new(chasm_x_i32 + dx_alcove, orb_y);
            // Carve a reachable corridor from the main chasm shaft to the 2x2 orb alcove.
            let tunnel_start = (chasm_x_i32 + dx_alcove).min(chasm_x_i32);
            let tunnel_end = (chasm_x_i32 + dx_alcove + 1).max(chasm_x_i32);
            for ty in (orb_y - 1)..=(orb_y + 2) {
                for tx in tunnel_start..=tunnel_end {
                    set_tile_at(&map, tx, ty, Tile::EMPTY);
                }
            }
            for dy in 0..2 {
                for dx in 0..2 {
                    let mut orb_tile = Tile::EMPTY;
                    orb_tile.set_active(true);
                    orb_tile.set_type(SHADOW_ORB_OR_HEART);
                    orb_tile.frame_x = orb_style * 36 + dx * 18;
                    orb_tile.frame_y = dy * 18;
                    set_tile_at(&map, orb_pos.x + dx as i32, orb_pos.y + dy as i32, orb_tile);
                }
            }
        }
    }

    // Scatter natural Vile Mushrooms (Tile 24) / Vicious Mushrooms (Tile 201) on Evil surface grass
    // so crafted Worm Food (70) / Bloody Spine (1331) are also naturally reachable without grants.
    let evil_plant_tile = if config.crimson {
        TileId(201)
    } else {
        TileId(24)
    };
    let mut placed_evil_mushrooms = 0usize;
    for x in (evil_start + 2)..evil_end.saturating_sub(2) {
        if chasm_centers.iter().any(|&cx| x.abs_diff(cx) <= 3) {
            continue;
        }
        if !(x - evil_start).is_multiple_of(4) && placed_evil_mushrooms >= 12 {
            continue;
        }
        let surf = heightmap[x];
        if surf < 2 {
            continue;
        }
        let x_i32 = x as i32;
        let ground_y = surf as i32;
        let above_y = ground_y - 1;
        let ground_ok = get_tile_at(&map, x_i32, ground_y)
            .is_some_and(|t| t.is_active() && t.tile_id == evil_grass.0);
        let above_empty = get_tile_at(&map, x_i32, above_y).is_some_and(|t| !t.is_active());
        if ground_ok && above_empty {
            let mut mush = Tile::EMPTY;
            mush.set_active(true);
            mush.set_type(evil_plant_tile);
            mush.frame_x = 144; // Vile / Vicious Mushroom frame
            mush.frame_y = 0;
            set_tile_at(&map, x_i32, above_y, mush);
            placed_evil_mushrooms += 1;
        }
    }

    let mut chests: Vec<GeneratedChest> = Vec::new();
    let mut p4_rng = WorldRng::new(config.seed ^ 0x5034_5747_1450_BEEF);

    // --- Pass 8: Dungeon ---
    let dungeon_side_x = (w_f64 * 0.88) as usize;
    let dungeon_surf_y = heightmap[dungeon_side_x];
    let dungeon_brick = match rng.gen_range_usize(0, 3) {
        0 => DUNGEON_BLUE_BRICK,
        1 => DUNGEON_GREEN_BRICK,
        _ => DUNGEON_PINK_BRICK,
    };
    let dungeon_wall = match dungeon_brick {
        DUNGEON_GREEN_BRICK => DUNGEON_GREEN_WALL,
        DUNGEON_PINK_BRICK => DUNGEON_PINK_WALL,
        _ => DUNGEON_BLUE_WALL,
    };

    let dungeon_x = dungeon_side_x as i32;
    let dungeon_y = dungeon_surf_y as i32;

    // Build surface entrance hall (18 wide, 12 high)
    for dy in -10..=2 {
        for dx in -9..=9 {
            let tx = dungeon_x + dx;
            let ty = dungeon_y + dy;
            let is_edge = dx == -9 || dx == 9 || dy == -10 || dy == 2;
            let is_door = (0..=1).contains(&dy) && (dx == -9 || dx == 9);

            if is_edge && !is_door {
                set_tile_at(&map, tx, ty, solid_tile(dungeon_brick));
            } else {
                let mut interior = Tile::EMPTY;
                interior.set_wall(dungeon_wall);
                set_tile_at(&map, tx, ty, interior);
            }
        }
    }

    // Descending staircase & underground dungeon chambers down towards cavern
    let dungeon_bottom = (dungeon_surf_y + 80).min(underworld_layer - 15);
    let mut curr_x = dungeon_x;
    for y in dungeon_surf_y + 3..dungeon_bottom {
        let y_i32 = y as i32;
        if y % 2 == 0 {
            curr_x -= 1; // Diagonal descent into world center
        }
        for dx in -3..=3 {
            let tx = curr_x + dx;
            let is_wall = dx == -3 || dx == 3;
            if is_wall {
                set_tile_at(&map, tx, y_i32, solid_tile(dungeon_brick));
            } else {
                let mut hall = Tile::EMPTY;
                hall.set_wall(dungeon_wall);
                set_tile_at(&map, tx, y_i32, hall);
            }
        }
    }

    // Place all 6 iconic Terraria Dungeon Biome Chests (Jungle, Corruption, Crimson, Hallow, Frozen, Desert)
    // in walled Dungeon alcoves / vault off the descending shaft.
    {
        const BIOME_CHEST_SPECS: [(&str, bool, u16, u16); 6] = [
            ("Dungeon Jungle Chest", false, 23, 1156), // Piranha Gun
            ("Dungeon Corruption Chest", false, 24, 1571), // Scourge of the Corruptor
            ("Dungeon Crimson Chest", false, 25, 1569), // Vampire Knives
            ("Dungeon Hallowed Chest", false, 26, 1260), // Rainbow Gun
            ("Dungeon Frozen Chest", false, 27, 1572), // Staff of the Frost Hydra
            ("Dungeon Desert Chest", true, 13, 4607),  // Desert Tiger Staff
        ];
        let stair_top = dungeon_surf_y + 3;
        let span = dungeon_bottom.saturating_sub(stair_top + 4);
        if span >= 24 {
            for (idx, &(chest_name, is_c2, style, weapon_id)) in
                BIOME_CHEST_SPECS.iter().enumerate()
            {
                let cy = (stair_top + 4 + (idx * span) / BIOME_CHEST_SPECS.len()) as i32;
                let steps = ((cy as usize).saturating_sub(stair_top)) / 2;
                let stair_cx = dungeon_x - steps as i32;
                let chest_x = (stair_cx - 6).clamp(6, width as i32 - 8);
                let chest_y = cy.clamp(6, underworld_layer as i32 - 8);

                // Carve 5x4 brick-walled alcove connecting into the Dungeon shaft
                for dy in -1..=2 {
                    for dx in -1..=4 {
                        let tx = chest_x + dx;
                        let ty = chest_y + dy;
                        let is_shell = dx == -1 || dy == -1 || dy == 2;
                        if is_shell {
                            set_tile_at(
                                &map,
                                tx,
                                ty,
                                solid_tile_with_wall(dungeon_brick, dungeon_wall),
                            );
                        } else {
                            let mut air = Tile::EMPTY;
                            air.set_wall(dungeon_wall);
                            set_tile_at(&map, tx, ty, air);
                        }
                    }
                }
                if is_c2 {
                    place_worldgen_chest_2(
                        &map,
                        chest_x,
                        chest_y,
                        style,
                        dungeon_wall,
                        dungeon_brick,
                    );
                } else {
                    place_worldgen_chest(
                        &map,
                        chest_x,
                        chest_y,
                        style,
                        dungeon_wall,
                        None,
                        dungeon_brick,
                    );
                }
                chests.push(GeneratedChest {
                    x: chest_x,
                    y: chest_y,
                    name: chest_name.to_string(),
                    items: vec![(weapon_id, 1), (499, 5), (73, 10), (8, 15)],
                });
            }
        } else {
            // Compact custom-world fallback: horizontal Dungeon Biome Vault room
            let vault_y = (dungeon_bottom as i32 - 4)
                .max(dungeon_surf_y as i32 + 4)
                .min(underworld_layer as i32 - 6);
            let vault_left = (curr_x - 22).clamp(6, (width as i32 - 24).max(6));
            let vault_right = (vault_left + 21).min(width as i32 - 4);
            for dy in -2..=2 {
                for tx in vault_left..=vault_right {
                    let ty = vault_y + dy;
                    let is_shell = tx == vault_left || tx == vault_right || dy == -2 || dy == 2;
                    if is_shell {
                        set_tile_at(
                            &map,
                            tx,
                            ty,
                            solid_tile_with_wall(dungeon_brick, dungeon_wall),
                        );
                    } else {
                        let mut air = Tile::EMPTY;
                        air.set_wall(dungeon_wall);
                        set_tile_at(&map, tx, ty, air);
                    }
                }
            }
            for (idx, &(chest_name, is_c2, style, weapon_id)) in
                BIOME_CHEST_SPECS.iter().enumerate()
            {
                let chest_x = (vault_left + 2 + (idx as i32) * 3).min(vault_right - 2);
                let chest_y = vault_y;
                if is_c2 {
                    place_worldgen_chest_2(
                        &map,
                        chest_x,
                        chest_y,
                        style,
                        dungeon_wall,
                        dungeon_brick,
                    );
                } else {
                    place_worldgen_chest(
                        &map,
                        chest_x,
                        chest_y,
                        style,
                        dungeon_wall,
                        None,
                        dungeon_brick,
                    );
                }
                chests.push(GeneratedChest {
                    x: chest_x,
                    y: chest_y,
                    name: chest_name.to_string(),
                    items: vec![(weapon_id, 1), (499, 5), (73, 10), (8, 15)],
                });
            }
        }
    }

    // --- Pass 9: Floating Islands ---
    let island_count = ((width / 1200).clamp(2, 5)) as i32;
    let sky_y = (surface_layer * 0.35) as i32;
    const SKYWARE_LOOT_POOL: [u16; 5] = [
        65,   // Starfury
        159,  // Shiny Red Balloon
        158,  // Lucky Horseshoe
        4978, // Fledgling Wings
        2219, // Celestial Magnet
    ];
    let skyware_offset = (p4_rng.next_u64() as usize) % SKYWARE_LOOT_POOL.len();

    for i in 0..island_count {
        let island_x =
            ocean_w as i32 + 60 + i * ((width as i32 - 2 * ocean_w as i32 - 120) / island_count);
        let island_rx = 18i32;
        let island_ry = 8i32;

        for dy in -island_ry..=island_ry {
            for dx in -island_rx..=island_rx {
                let nx = dx as f64 / island_rx as f64;
                let ny = dy as f64 / island_ry as f64;
                let dist = (nx * nx + ny * ny).sqrt();

                if dist <= 1.0 {
                    let tx = island_x + dx;
                    let ty = sky_y + dy;

                    let block = if dy == -island_ry {
                        GRASS
                    } else if dy < -island_ry + 2 {
                        DIRT
                    } else if dy > island_ry - 2 {
                        RAIN_CLOUD
                    } else {
                        CLOUD
                    };
                    set_tile_at(&map, tx, ty, solid_tile(block));
                }
            }
        }

        // Small Sunplate shrine on the island surface with Skyware Chest
        let shrine_y = sky_y - island_ry;
        for dy in -5..=0 {
            for dx in -5..=5 {
                let tx = island_x + dx;
                let ty = shrine_y + dy;
                let is_frame = dx == -5 || dx == 5 || dy == -5 || dy == 0;
                let is_door = (-2..=0).contains(&dy) && dx == 5;

                if is_frame && !is_door {
                    set_tile_at(&map, tx, ty, solid_tile(SUNPLATE));
                } else if !is_frame || is_door {
                    let mut interior = Tile::EMPTY;
                    interior.set_wall(SUNPLATE_WALL);
                    set_tile_at(&map, tx, ty, interior);
                }
            }
        }

        let sky_chest_x = island_x - 1;
        let sky_chest_y = shrine_y - 2;
        if sky_chest_x > 2
            && sky_chest_x + 1 < width as i32 - 2
            && sky_chest_y > 2
            && sky_chest_y + 2 < height as i32 - 2
        {
            place_worldgen_chest(
                &map,
                sky_chest_x,
                sky_chest_y,
                13, // Skyware Chest
                SUNPLATE_WALL,
                None,
                SUNPLATE,
            );
            let primary =
                SKYWARE_LOOT_POOL[(skyware_offset + i as usize) % SKYWARE_LOOT_POOL.len()];
            let secondary =
                SKYWARE_LOOT_POOL[(skyware_offset + i as usize + 2) % SKYWARE_LOOT_POOL.len()];
            chests.push(GeneratedChest {
                x: sky_chest_x,
                y: sky_chest_y,
                name: "Skyware Chest".to_string(),
                items: vec![
                    (primary, 1),
                    (secondary, 1),
                    (298, 2),  // Shine Potion
                    (2350, 3), // Recall Potion
                    (8, 12),   // Torch
                    (72, 25),  // Silver Coin
                ],
            });
        }
    }

    // --- Pass 10: Underworld (Ash, Lava, Hellstone & Ruined Houses) ---
    for x in 0..width {
        let x_i32 = x as i32;
        for y in underworld_layer..height {
            let y_i32 = y as i32;
            let depth_in_uw = y - underworld_layer;
            let total_uw_h = height - underworld_layer;

            // Lava sea on the bottom 15% of the Underworld
            if depth_in_uw > total_uw_h - (total_uw_h / 6).max(8) {
                if y == height - 1 {
                    set_tile_at(&map, x_i32, y_i32, solid_tile(ASH));
                } else {
                    set_tile_at(&map, x_i32, y_i32, liquid_tile(LiquidType::Lava, 255));
                }
                continue;
            }

            // Carve open cavern rooms with Ash pillars
            let uw_noise = noise.octave_noise2d(x as f64 * 0.04, y as f64 * 0.04, 3, 0.5);
            if uw_noise > 0.50 {
                set_tile_at(&map, x_i32, y_i32, Tile::EMPTY);
            } else {
                let is_hellstone = rng.gen_bool(0.06);
                let block = if is_hellstone { HELLSTONE } else { ASH };
                set_tile_at(&map, x_i32, y_i32, solid_tile(block));
            }
        }
    }

    // Construct 2 to 5 Ruined Obsidian Brick Houses in the Underworld (with Hellforges & Shadow Chests)
    const SHADOW_CHEST_LOOT: [u16; 5] = [
        220,  // Sunfury
        274,  // Dark Lance
        218,  // Flamelash
        112,  // Flower of Fire
        3019, // Hellwing Bow
    ];
    let shadow_offset = (p4_rng.next_u64() as usize) % SHADOW_CHEST_LOOT.len();
    let house_count = (width / 1400).clamp(2, 5);
    for h_idx in 0..house_count {
        let hx = ocean_w as i32
            + (h_idx as i32 + 1) * ((width as i32 - 2 * ocean_w as i32) / (house_count as i32 + 1));
        let hy = underworld_layer as i32 + (height - underworld_layer) as i32 / 3;

        let hw = 14i32;
        let hh = 16i32;

        for dy in 0..hh {
            for dx in 0..hw {
                let tx = hx + dx;
                let ty = hy + dy;

                let is_wall = dx == 0 || dx == hw - 1 || dy == 0 || dy == hh - 1 || dy == hh / 2;
                let is_door = (dy == hh - 2 || dy == hh / 2 - 1) && (dx == 0 || dx == hw - 1);

                if is_wall && !is_door {
                    set_tile_at(&map, tx, ty, solid_tile(OBSIDIAN_BRICK));
                } else {
                    let mut interior = Tile::EMPTY;
                    interior.set_wall(OBSIDIAN_BRICK_WALL);
                    set_tile_at(&map, tx, ty, interior);
                }
            }
        }

        // Place a framed 3x2 Hellforge (Tile 77) on the bottom interior floor
        let forge_x = hx + 3;
        let forge_y = hy + hh - 3;
        for dy in 0..2i32 {
            for dx in 0..3i32 {
                let mut forge = Tile::EMPTY;
                forge.set_active(true);
                forge.tile_id = HELLFORGE.0;
                forge.frame_x = (dx * 18) as i16;
                forge.frame_y = (dy * 18) as i16;
                forge.set_wall(OBSIDIAN_BRICK_WALL);
                set_tile_at(&map, forge_x + dx, forge_y + dy, forge);
            }
        }

        // Place a framed 2x2 Locked Shadow Chest (Tile 21, style 4) on the right side of the bottom floor
        let sc_x = hx + 9;
        let sc_y = hy + hh - 3;
        if sc_x > 2 && sc_x + 1 < width as i32 - 2 && sc_y > 2 && sc_y + 2 < height as i32 - 1 {
            place_worldgen_chest(
                &map,
                sc_x,
                sc_y,
                4, // Locked Shadow Chest
                OBSIDIAN_BRICK_WALL,
                None,
                OBSIDIAN_BRICK,
            );
            let primary = SHADOW_CHEST_LOOT[(shadow_offset + h_idx) % SHADOW_CHEST_LOOT.len()];
            chests.push(GeneratedChest {
                x: sc_x,
                y: sc_y,
                name: "Shadow Chest".to_string(),
                items: vec![
                    (primary, 1),
                    (265, 35), // Hellfire Arrow
                    (188, 3),  // Healing Potion
                    (73, 4),   // Gold Coin
                ],
            });
        }
    }

    // --- Pass 10b: Underground & Cavern Heart Crystals (Tile 12, 2x2) ---
    let target_crystals = (width / 25).clamp(20, 200);
    let mut placed_crystals = 0usize;
    let crystal_y_min = ((surface_layer as usize) + 12).min(height.saturating_sub(40));
    let crystal_y_max = underworld_layer.saturating_sub(12).max(crystal_y_min + 2);
    for attempt in 0..(target_crystals * 8) {
        if placed_crystals >= target_crystals {
            break;
        }
        let cx = 24 + ((rng.next_u64() as usize) % width.saturating_sub(48).max(1));
        let cy =
            crystal_y_min + ((rng.next_u64() as usize) % (crystal_y_max - crystal_y_min).max(1));
        let _ = attempt;
        let p00 = TilePos::new(cx as i32, cy as i32);
        // Carve a small 2x2 grotto sitting on solid stone floor and place framed 2x2 Heart Crystal (12).
        for dx in 0..2i32 {
            let floor = TilePos::new(p00.x + dx, p00.y + 2);
            if map.get_tile(floor).is_none_or(|t| !t.is_solid()) {
                set_tile_at(&map, floor.x, floor.y, solid_tile(STONE));
            }
        }
        let mut can_place = true;
        for dy in 0..2i32 {
            for dx in 0..2i32 {
                let p = TilePos::new(p00.x + dx, p00.y + dy);
                if map.get_tile(p).is_some_and(|t| {
                    t.is_active() && matches!(t.tile_id, 12 | 21 | 26 | 77 | 226 | 237)
                }) {
                    can_place = false;
                }
            }
        }
        if !can_place {
            continue;
        }
        for dy in 0..2i32 {
            for dx in 0..2i32 {
                let p = TilePos::new(p00.x + dx, p00.y + dy);
                let mut crystal = map.get_tile(p).unwrap_or(Tile::EMPTY);
                crystal.set_active(true);
                crystal.tile_id = 12; // Heart Crystal
                crystal.frame_x = (dx * 18) as i16;
                crystal.frame_y = (dy * 18) as i16;
                crystal.liquid_amount = 0;
                map.set_tile(p, crystal);
            }
        }
        placed_crystals += 1;
    }

    // Separate deterministic RNG stream for Passes 10c–10g so core terrain / world IDs remain intact.
    let mut extra_rng = WorldRng::new(config.seed ^ 0x5445_5231_3435_3000);

    // Precompute temple bounding region so Passes 10c–10g never collide with the Jungle Temple.
    let planned_temple_cx = if dungeon_x < (width as i32) / 2 {
        (width as i32 * 3) / 4
    } else {
        (width as i32) / 4
    };
    let planned_temple_cy = ((rock_layer as i32) + 80).min((height as i32) - 240);

    // --- Pass 10c: Oceans (Coastal Sand Beaches & 2 Submerged Water Chests) ---
    let coastal_w = ocean_w.min(180);
    let right_ocean_start = (width.saturating_sub(coastal_w))
        .max(dungeon_side_x + 11)
        .min(width.saturating_sub(6));
    let left_ocean_end = coastal_w.min(jungle_start.saturating_sub(2)).max(8);

    // Carve smooth sloping sand beaches & ocean basins on both edges
    for x in 0..left_ocean_end {
        let t = x as f64 / left_ocean_end.max(1) as f64;
        let floor_y = ((sea_level as f64) + 14.0 * (1.0 - t) + 2.0)
            .round()
            .clamp((sea_level + 2) as f64, (underworld_layer - 12) as f64)
            as usize;
        for y in sea_level..floor_y {
            set_tile_at(
                &map,
                x as i32,
                y as i32,
                liquid_tile(LiquidType::Water, 255),
            );
        }
        for y in floor_y..(floor_y + 8).min(underworld_layer - 6) {
            set_tile_at(&map, x as i32, y as i32, solid_tile(SAND));
        }
    }
    for x in right_ocean_start..width {
        let span = (width - right_ocean_start).max(1);
        let t = (width - 1 - x) as f64 / span as f64;
        let floor_y = ((sea_level as f64) + 14.0 * (1.0 - t) + 2.0)
            .round()
            .clamp((sea_level + 2) as f64, (underworld_layer - 12) as f64)
            as usize;
        for y in sea_level..floor_y {
            set_tile_at(
                &map,
                x as i32,
                y as i32,
                liquid_tile(LiquidType::Water, 255),
            );
        }
        for y in floor_y..(floor_y + 8).min(underworld_layer - 6) {
            set_tile_at(&map, x as i32, y as i32, solid_tile(SAND));
        }
    }

    // Place 2 submerged Water Chests (style 17, frame_x = 612) on the left and right ocean seafloors
    let left_chest_x =
        (left_ocean_end / 3).clamp(2, left_ocean_end.saturating_sub(4).max(2)) as i32;
    let right_chest_x = (right_ocean_start + (width - right_ocean_start) / 2).clamp(
        right_ocean_start + 1,
        width.saturating_sub(4).max(right_ocean_start + 1),
    ) as i32;
    for (idx, chest_x) in [left_chest_x, right_chest_x].into_iter().enumerate() {
        if let Some(floor_y) =
            find_ocean_floor(&map, chest_x, sea_level as i32, underworld_layer as i32 - 8)
        {
            let chest_y = floor_y - 2;
            if chest_y > sea_level as i32 && chest_x + 1 < width as i32 {
                place_worldgen_chest(
                    &map,
                    chest_x,
                    chest_y,
                    17,
                    WallId::NONE,
                    Some(LiquidType::Water),
                    SAND,
                );
                let items = if idx == 0 {
                    vec![
                        (187, 1), // Flipper
                        (186, 1), // Breathing Reed
                        (8, 12),  // Torch
                        (72, 25), // Silver Coin
                    ]
                } else {
                    vec![
                        (863, 1), // Water Walking Boots
                        (186, 1), // Breathing Reed
                        (8, 12),  // Torch
                        (72, 25), // Silver Coin
                    ]
                };
                chests.push(GeneratedChest {
                    x: chest_x,
                    y: chest_y,
                    name: "Water Chest".to_string(),
                    items,
                });
            }
        }
    }

    // --- Pass 10d: The Aether (Shimmer Mini-Biome in Outer Cavern on Jungle Side) ---
    let aether_cx = ((w_f64 * 0.09) as i32).clamp(10, (jungle_start as i32).max(12));
    let aether_rx = (width / 130).clamp(7, 26) as i32;
    let aether_ry = (height / 90).clamp(5, 14) as i32;
    let aether_cy = (rock_layer as i32
        + ((underworld_layer as i32 - rock_layer as i32) / 3).max(6))
    .min(underworld_layer as i32 - aether_ry - 6)
    .max(rock_layer as i32 + aether_ry + 2);

    if aether_cy - aether_ry > surface_layer as i32 + 4
        && aether_cy + aether_ry < underworld_layer as i32 - 4
    {
        for dy in -aether_ry - 3..=aether_ry + 3 {
            for dx in -aether_rx - 3..=aether_rx + 3 {
                let tx = aether_cx + dx;
                let ty = aether_cy + dy;
                if tx <= 2
                    || tx >= width as i32 - 2
                    || ty <= rock_layer as i32
                    || ty >= underworld_layer as i32 - 4
                {
                    continue;
                }
                if is_protected_at(&map, tx, ty) {
                    continue;
                }
                let nx = dx as f64 / aether_rx as f64;
                let ny = dy as f64 / aether_ry as f64;
                let dist = (nx * nx + ny * ny).sqrt();
                if dist <= 0.85 {
                    let mut cell = Tile::EMPTY;
                    cell.set_wall(STONE_WALL_UNSAFE);
                    if dy > 0 {
                        cell.set_liquid(LiquidType::Shimmer, 255);
                    }
                    set_tile_at(&map, tx, ty, cell);
                } else if dist <= 1.25 {
                    let block = if extra_rng.gen_bool(0.28) {
                        AETHERIUM_BLOCK
                    } else if extra_rng.gen_bool(0.10) {
                        match extra_rng.gen_range_usize(0, 3) {
                            0 => TileId(67), // Amethyst
                            1 => TileId(63), // Sapphire
                            _ => TileId(68), // Diamond
                        }
                    } else {
                        STONE
                    };
                    set_tile_at(&map, tx, ty, solid_tile_with_wall(block, STONE_WALL_UNSAFE));
                }
            }
        }
    }

    // --- Pass 10e: Glowing Mushroom Biome (Underground Cavern Mud, Mushroom Grass & Chest) ---
    let mush_cx = ((w_f64 * 0.56) as i32).clamp(
        (evil_end as i32 + 12).min(width as i32 - 20),
        (dungeon_x - 24).max(20),
    );
    let mush_rx = (width / 110).clamp(8, 30) as i32;
    let mush_ry = (height / 95).clamp(5, 13) as i32;
    let mush_cy = (rock_layer as i32 + ((underworld_layer as i32 - rock_layer as i32) / 2).max(6))
        .min(underworld_layer as i32 - mush_ry - 6)
        .max(rock_layer as i32 + mush_ry + 2);

    if mush_cy - mush_ry > surface_layer as i32 + 4
        && mush_cy + mush_ry < underworld_layer as i32 - 4
    {
        let floor_dy = (mush_ry / 2).max(2);
        let floor_y = mush_cy + floor_dy;
        for dy in -mush_ry - 3..=mush_ry + 3 {
            for dx in -mush_rx - 3..=mush_rx + 3 {
                let tx = mush_cx + dx;
                let ty = mush_cy + dy;
                if tx <= 2
                    || tx >= width as i32 - 2
                    || ty <= rock_layer as i32
                    || ty >= underworld_layer as i32 - 4
                {
                    continue;
                }
                if is_protected_at(&map, tx, ty) {
                    continue;
                }
                let nx = dx as f64 / mush_rx as f64;
                let ny = dy as f64 / mush_ry as f64;
                let dist = (nx * nx + ny * ny).sqrt();
                if dist <= 0.85 {
                    if dy >= floor_dy {
                        let block = if dy == floor_dy { MUSHROOM_GRASS } else { MUD };
                        set_tile_at(
                            &map,
                            tx,
                            ty,
                            solid_tile_with_wall(block, MUSHROOM_WALL_UNSAFE),
                        );
                    } else {
                        let mut cell = Tile::EMPTY;
                        cell.set_wall(MUSHROOM_WALL_UNSAFE);
                        set_tile_at(&map, tx, ty, cell);
                    }
                } else if dist <= 1.25 {
                    let block = if dist <= 0.98 { MUSHROOM_GRASS } else { MUD };
                    set_tile_at(
                        &map,
                        tx,
                        ty,
                        solid_tile_with_wall(block, MUSHROOM_WALL_UNSAFE),
                    );
                }
            }
        }

        // Place Mushroom Chest (style 32, frame_x = 1152) on the Glowing Mushroom floor
        let mush_chest_x = mush_cx - 1;
        let mush_chest_y = floor_y - 2;
        if mush_chest_y > rock_layer as i32 && mush_chest_x + 1 < width as i32 - 2 {
            place_worldgen_chest(
                &map,
                mush_chest_x,
                mush_chest_y,
                32,
                MUSHROOM_WALL_UNSAFE,
                None,
                MUSHROOM_GRASS,
            );
            chests.push(GeneratedChest {
                x: mush_chest_x,
                y: mush_chest_y,
                name: "Mushroom Chest".to_string(),
                items: vec![
                    (183, 15), // Glowing Mushroom
                    (2350, 3), // Recall Potion
                    (8, 12),   // Torch
                    (72, 20),  // Silver Coin
                ],
            });
        }

        // Grow Glowing Mushrooms (Tile 71) and Giant Glowing Mushrooms (Tile 72) across the floor
        let span_half = (mush_rx / 2).max(3);
        for dx in -span_half..=span_half {
            let tx = mush_cx + dx;
            if (tx - mush_chest_x).abs() <= 2 {
                continue;
            }
            let floor_ok = get_tile_at(&map, tx, floor_y)
                .is_some_and(|t| t.is_active() && t.tile_id == MUSHROOM_GRASS.0);
            let above_ok = get_tile_at(&map, tx, floor_y - 1).is_some_and(|t| !t.is_active());
            if !floor_ok || !above_ok {
                continue;
            }
            if dx.rem_euclid(4) == 0
                && (1..=4)
                    .all(|h| get_tile_at(&map, tx, floor_y - h).is_some_and(|t| !t.is_active()))
            {
                // Giant Glowing Mushroom stalk (Tile 72)
                for h in 1..=3 {
                    let mut stalk = Tile::EMPTY;
                    stalk.set_active(true);
                    stalk.set_type(GIANT_MUSHROOM);
                    stalk.set_wall(MUSHROOM_WALL_UNSAFE);
                    stalk.frame_x = if h == 3 { 18 } else { 0 };
                    stalk.frame_y = if h == 3 { 0 } else { 18 };
                    set_tile_at(&map, tx, floor_y - h, stalk);
                }
            } else if dx.rem_euclid(2) == 0 {
                let mut mush = Tile::EMPTY;
                mush.set_active(true);
                mush.set_type(GLOWING_MUSHROOM);
                mush.set_wall(MUSHROOM_WALL_UNSAFE);
                mush.frame_x = ((extra_rng.next_u64() % 5) * 18) as i16;
                mush.frame_y = 0;
                set_tile_at(&map, tx, floor_y - 1, mush);
            }
        }
    }

    // --- Pass 10f: Underground Cabins & Loot Chests (6+ Gold / Frozen / Ivy Chests) ---
    let target_cabins = (width / 350).clamp(6, 16);
    let cabin_w = 11i32;
    let cabin_h = 7i32;
    let cabin_y_min = (surface_layer as i32 + 8).min(underworld_layer as i32 - cabin_h - 6);
    let cabin_y_max = (underworld_layer as i32 - cabin_h - 6).max(cabin_y_min + 1);
    let cabin_x_min = (left_ocean_end as i32 + 4).min(width as i32 - cabin_w - 4);
    let cabin_x_max = (right_ocean_start as i32 - cabin_w - 4).max(cabin_x_min + 1);

    let mut placed_cabin_centers: Vec<(i32, i32)> = Vec::new();
    let cabin_primary_loot: [(u16, i32); 6] = [
        (54, 1),  // Hermes Boots
        (53, 1),  // Cloud in a Bottle
        (50, 1),  // Magic Mirror
        (49, 1),  // Band of Regeneration
        (43, 1),  // Suspicious Looking Eye
        (212, 1), // Anklet of the Wind
    ];

    for cabin_idx in 0..target_cabins {
        // Spread cabins deterministically across the world width, sampling candidate spots
        let band_span = (cabin_x_max - cabin_x_min).max(1);
        let mut placed = false;
        for attempt in 0..32 {
            let cx = if attempt == 0 {
                cabin_x_min + ((cabin_idx as i32 * 2 + 1) * band_span) / (target_cabins as i32 * 2)
            } else {
                extra_rng.gen_range_i32(cabin_x_min, cabin_x_max)
            };
            let cy = extra_rng.gen_range_i32(cabin_y_min, cabin_y_max);

            // Avoid Evil biome, Dungeon, Temple, Aether, Mushroom, and other cabins
            if cx + cabin_w >= evil_start as i32 - 4 && cx <= evil_end as i32 + 4 {
                continue;
            }
            if (cx - dungeon_x).abs() < 24 {
                continue;
            }
            if (cx - planned_temple_cx).abs() < 32 && (cy - planned_temple_cy).abs() < 20 {
                continue;
            }
            if (cx - aether_cx).abs() < aether_rx + 8 && (cy - aether_cy).abs() < aether_ry + 6 {
                continue;
            }
            if (cx - mush_cx).abs() < mush_rx + 8 && (cy - mush_cy).abs() < mush_ry + 6 {
                continue;
            }
            if placed_cabin_centers
                .iter()
                .any(|&(px, py)| (cx - px).abs() < cabin_w + 2 && (cy - py).abs() < cabin_h + 2)
            {
                continue;
            }

            let mut blocked = false;
            for dy in 0..cabin_h {
                for dx in 0..cabin_w {
                    if is_protected_at(&map, cx + dx, cy + dy) {
                        blocked = true;
                        break;
                    }
                }
                if blocked {
                    break;
                }
            }
            if blocked {
                continue;
            }

            let cx_u = cx as usize;
            let (frame_block, cabin_wall, chest_style, chest_name) =
                if cx_u >= jungle_start && cx_u < jungle_end {
                    (RICH_MAHOGANY, RICH_MAHOGANY_WALL, 10u16, "Ivy Chest")
                } else if cx_u >= snow_start && cx_u < snow_end {
                    (BOREAL_WOOD, BOREAL_WOOD_WALL, 11u16, "Frozen Chest")
                } else {
                    (WOOD_BLOCK, PLANKED_WALL, 1u16, "Gold Chest")
                };

            for dy in 0..cabin_h {
                for dx in 0..cabin_w {
                    let tx = cx + dx;
                    let ty = cy + dy;
                    let is_border = dx == 0 || dx == cabin_w - 1 || dy == 0 || dy == cabin_h - 1;
                    let is_doorway =
                        (dx == 0 || dx == cabin_w - 1) && (dy >= cabin_h - 4 && dy <= cabin_h - 2);
                    if is_border && !is_doorway {
                        set_tile_at(&map, tx, ty, solid_tile_with_wall(frame_block, cabin_wall));
                    } else {
                        let mut cell = Tile::EMPTY;
                        cell.set_wall(cabin_wall);
                        set_tile_at(&map, tx, ty, cell);
                    }
                }
            }

            // Add cobwebs in upper interior corners and a guiding torch on the opposite side
            for web_x in [cx + 1, cx + cabin_w - 2] {
                let mut web = Tile::EMPTY;
                web.set_active(true);
                web.set_type(COBWEB_TILE);
                web.set_wall(cabin_wall);
                set_tile_at(&map, web_x, cy + 1, web);
            }
            let mut torch = Tile::EMPTY;
            torch.set_active(true);
            torch.set_type(TileId::TORCH);
            torch.frame_x = 0;
            torch.frame_y = 0;
            torch.set_wall(cabin_wall);
            set_tile_at(&map, cx + 2, cy + cabin_h - 3, torch);

            let chest_x = cx + cabin_w / 2 - 1;
            let chest_y = cy + cabin_h - 3;
            place_worldgen_chest(
                &map,
                chest_x,
                chest_y,
                chest_style,
                cabin_wall,
                None,
                frame_block,
            );

            let primary = cabin_primary_loot[cabin_idx % cabin_primary_loot.len()];
            let mut items = vec![
                primary,
                (188, 3),  // Healing Potion
                (292, 2),  // Ironskin Potion
                (290, 2),  // Swiftness Potion
                (2350, 3), // Recall Potion
                (8, 12),   // Torch
                (40, 35),  // Wooden Arrow
                (166, 6),  // Bomb
                (965, 30), // Rope
                (72, 25),  // Silver Coin
            ];
            if chest_style == 11 {
                items.push((670, 1)); // Ice Boomerang
            }
            chests.push(GeneratedChest {
                x: chest_x,
                y: chest_y,
                name: chest_name.to_string(),
                items,
            });

            placed_cabin_centers.push((cx, cy));
            placed = true;
            break;
        }
        let _ = placed;
    }

    // --- Pass 10g: Living Tree, Granite & Marble Pockets, Pots, Cobwebs & Minecart Track ---
    // 1. Living Tree (Living Wood 191 + Leaf Block 192 + underground Living Wood Chest)
    let spawn_center = (width / 2) as i32;
    let living_tree_x = (spawn_center + (width as i32 / 18).clamp(12, 60))
        .min((snow_start as i32).saturating_sub(10));
    if living_tree_x > (spawn_center + 8)
        && living_tree_x + 6 < (snow_start as i32)
        && (living_tree_x as usize) < width
    {
        let ground_y = heightmap[living_tree_x as usize] as i32;
        let trunk_h = (height as i32 / 14).clamp(12, 22);
        let root_depth = (height as i32 / 16).clamp(10, 18);
        if ground_y > trunk_h + 6 && ground_y + root_depth + 6 < underworld_layer as i32 {
            // Vertical hollow Living Wood trunk (4 wide: x..=x+3)
            for y in (ground_y - trunk_h)..=(ground_y + root_depth) {
                for dx in 0..4 {
                    let tx = living_tree_x + dx;
                    let is_shaft = (dx == 1 || dx == 2) && y >= ground_y - 2;
                    if is_shaft {
                        let mut cell = Tile::EMPTY;
                        cell.set_wall(LIVING_WOOD_WALL);
                        if (y - ground_y).rem_euclid(3) == 0 {
                            cell.set_active(true);
                            cell.set_type(PLATFORM);
                            cell.frame_x = 0;
                            cell.frame_y = 0;
                        }
                        set_tile_at(&map, tx, y, cell);
                    } else {
                        set_tile_at(
                            &map,
                            tx,
                            y,
                            solid_tile_with_wall(LIVING_WOOD, LIVING_WOOD_WALL),
                        );
                    }
                }
            }
            // Leaf Block (192) rounded canopy
            let canopy_cx = living_tree_x + 1;
            let canopy_cy = ground_y - trunk_h;
            for dy in -5..=3 {
                for dx in -7..=7 {
                    let dist = ((dx as f64 / 7.0).powi(2) + (dy as f64 / 4.5).powi(2)).sqrt();
                    if dist <= 1.0 {
                        let tx = canopy_cx + dx;
                        let ty = canopy_cy + dy;
                        if ty > 2 && !get_tile_at(&map, tx, ty).is_some_and(|t| t.is_active()) {
                            set_tile_at(&map, tx, ty, solid_tile(LEAF_BLOCK));
                        }
                    }
                }
            }
            // Underground Living Wood treasure room at root bottom
            let room_y = ground_y + root_depth;
            for dy in -3..=2 {
                for dx in -4..=7 {
                    let tx = living_tree_x + dx;
                    let ty = room_y + dy;
                    if is_protected_at(&map, tx, ty) {
                        continue;
                    }
                    let is_border = dx == -4 || dx == 7 || dy == -3 || dy == 2;
                    if is_border && !((dx == 1 || dx == 2) && dy == -3) {
                        set_tile_at(
                            &map,
                            tx,
                            ty,
                            solid_tile_with_wall(LIVING_WOOD, LIVING_WOOD_WALL),
                        );
                    } else {
                        let mut cell = Tile::EMPTY;
                        cell.set_wall(LIVING_WOOD_WALL);
                        set_tile_at(&map, tx, ty, cell);
                    }
                }
            }
            let lw_chest_x = living_tree_x + 4;
            let lw_chest_y = room_y;
            if lw_chest_x + 1 < width as i32 - 2 && !is_protected_at(&map, lw_chest_x, lw_chest_y) {
                place_worldgen_chest(
                    &map,
                    lw_chest_x,
                    lw_chest_y,
                    12,
                    LIVING_WOOD_WALL,
                    None,
                    LIVING_WOOD,
                );
                chests.push(GeneratedChest {
                    x: lw_chest_x,
                    y: lw_chest_y,
                    name: "Living Wood Chest".to_string(),
                    items: vec![
                        (832, 1), // Living Wood Wand
                        (933, 1), // Leaf Wand
                        (28, 3),  // Lesser Healing Potion
                        (8, 10),  // Torch
                        (72, 15), // Silver Coin
                    ],
                });
            }
        }
    }

    // 2. Granite (368) & Marble (367) Mini-Biome Pockets in the Cavern layer
    let pocket_rx = (width / 130).clamp(6, 20) as i32;
    let pocket_ry = (height / 100).clamp(5, 11) as i32;
    let pocket_cy = (rock_layer as i32
        + ((underworld_layer as i32 - rock_layer as i32) * 3 / 5).max(6))
    .min(underworld_layer as i32 - pocket_ry - 5)
    .max(rock_layer as i32 + pocket_ry + 2);

    let marble_cx = ((w_f64 * 0.48) as i32)
        .max(evil_end as i32 + pocket_rx + 3)
        .min((mush_cx - mush_rx - pocket_rx - 2).max(evil_end as i32 + pocket_rx + 3));
    let granite_cx = ((w_f64 * 0.72) as i32)
        .max(mush_cx + mush_rx + pocket_rx + 2)
        .min((dungeon_x - pocket_rx - 14).max(mush_cx + mush_rx + 4));

    for (cx, block_id, wall_id) in [
        (marble_cx, MARBLE_BLOCK, MARBLE_WALL_UNSAFE),
        (granite_cx, GRANITE_BLOCK, GRANITE_WALL_UNSAFE),
    ] {
        if cx - pocket_rx <= 3
            || cx + pocket_rx >= width as i32 - 3
            || pocket_cy + pocket_ry >= underworld_layer as i32 - 4
        {
            continue;
        }
        for dy in -pocket_ry - 2..=pocket_ry + 2 {
            for dx in -pocket_rx - 2..=pocket_rx + 2 {
                let tx = cx + dx;
                let ty = pocket_cy + dy;
                if is_protected_at(&map, tx, ty) {
                    continue;
                }
                let nx = dx as f64 / pocket_rx as f64;
                let ny = dy as f64 / pocket_ry as f64;
                let dist = (nx * nx + ny * ny).sqrt();
                if dist <= 0.65 {
                    let mut cell = Tile::EMPTY;
                    cell.set_wall(wall_id);
                    set_tile_at(&map, tx, ty, cell);
                } else if dist <= 1.15 {
                    set_tile_at(&map, tx, ty, solid_tile_with_wall(block_id, wall_id));
                }
            }
        }
    }

    // 3. Underground Minecart Track (Tile 314)
    let track_y = (rock_layer as i32 + ((underworld_layer as i32 - rock_layer as i32) / 4).max(5))
        .min(underworld_layer as i32 - 10)
        .max(rock_layer as i32 + 4);
    let track_start = ((w_f64 * 0.48) as i32).max(evil_end as i32 + 6);
    let track_len = (width / 16).clamp(16, 84) as i32;
    let track_end = (track_start + track_len)
        .min(dungeon_x - 16)
        .min(width as i32 - 8);
    if track_end > track_start + 6 && track_y > surface_layer as i32 + 6 {
        for tx in track_start..track_end {
            let blocked = (-3..=1).any(|dy| is_protected_at(&map, tx, track_y + dy));
            if blocked {
                continue;
            }
            for dy in -3..0 {
                let mut air = Tile::EMPTY;
                air.set_wall(STONE_WALL_UNSAFE);
                set_tile_at(&map, tx, track_y + dy, air);
            }
            let mut track = Tile::EMPTY;
            track.set_active(true);
            track.set_type(MINECART_TRACK);
            track.frame_x = 1;
            track.frame_y = 0;
            track.set_wall(STONE_WALL_UNSAFE);
            set_tile_at(&map, tx, track_y, track);
            if get_tile_at(&map, tx, track_y + 1).is_none_or(|t| !t.is_solid()) {
                set_tile_at(
                    &map,
                    tx,
                    track_y + 1,
                    solid_tile_with_wall(STONE, STONE_WALL_UNSAFE),
                );
            }
        }
    }

    // 4. Pots (Tile 28, 2x2) & Cobwebs (Tile 51) across caves and tunnels
    let target_pots = (width / 18).clamp(12, 180);
    let mut placed_pots = 0usize;
    let pot_y_min = (surface_layer as i32 + 8).min(underworld_layer as i32 - 8);
    let pot_y_max = (underworld_layer as i32 - 6).max(pot_y_min + 2);
    for _ in 0..(target_pots * 20) {
        if placed_pots >= target_pots {
            break;
        }
        let px = extra_rng.gen_range_i32(left_ocean_end as i32 + 2, right_ocean_start as i32 - 4);
        let py = extra_rng.gen_range_i32(pot_y_min, pot_y_max);
        let floor_ok = (0..2).all(|dx| {
            get_tile_at(&map, px + dx, py + 2)
                .is_some_and(|t| t.is_solid() && !is_protected_at(&map, px + dx, py + 2))
        });
        let air_ok = (0..2).all(|dy| {
            (0..2).all(|dx| {
                get_tile_at(&map, px + dx, py + dy)
                    .is_some_and(|t| !t.is_active() && t.liquid_amount == 0)
            })
        });
        if floor_ok && air_ok {
            let pot_style = (extra_rng.next_u64() % 3) as i16 * 36;
            for dy in 0..2 {
                for dx in 0..2 {
                    let mut pot = get_tile_at(&map, px + dx, py + dy).unwrap_or(Tile::EMPTY);
                    pot.set_active(true);
                    pot.set_type(POT_TILE);
                    pot.frame_x = (dx * 18) as i16;
                    pot.frame_y = pot_style + (dy * 18) as i16;
                    set_tile_at(&map, px + dx, py + dy, pot);
                }
            }
            placed_pots += 1;
        }
    }
    // Guarantee at least 2 pots along the minecart tunnel end if natural cave floor slots were scarce
    if placed_pots == 0 && track_end > track_start + 6 {
        let px = track_start + 2;
        let py = track_y - 2;
        for dx in 0..2 {
            set_tile_at(
                &map,
                px + dx,
                py + 2,
                solid_tile_with_wall(STONE, STONE_WALL_UNSAFE),
            );
            for dy in 0..2 {
                let mut pot = get_tile_at(&map, px + dx, py + dy).unwrap_or(Tile::EMPTY);
                pot.set_active(true);
                pot.set_type(POT_TILE);
                pot.frame_x = (dx * 18) as i16;
                pot.frame_y = (dy * 18) as i16;
                set_tile_at(&map, px + dx, py + dy, pot);
            }
        }
    }

    let target_webs = (width / 12).clamp(16, 240);
    let mut placed_webs = 0usize;
    for _ in 0..(target_webs * 14) {
        if placed_webs >= target_webs {
            break;
        }
        let wx = extra_rng.gen_range_i32(left_ocean_end as i32 + 2, right_ocean_start as i32 - 2);
        let wy = extra_rng.gen_range_i32(pot_y_min, pot_y_max);
        let empty =
            get_tile_at(&map, wx, wy).is_some_and(|t| !t.is_active() && t.liquid_amount == 0);
        let ceiling = get_tile_at(&map, wx, wy - 1).is_some_and(|t| t.is_solid());
        if empty && ceiling {
            let mut web = get_tile_at(&map, wx, wy).unwrap_or(Tile::EMPTY);
            web.set_active(true);
            web.set_type(COBWEB_TILE);
            set_tile_at(&map, wx, wy, web);
            placed_webs += 1;
        }
    }

    // --- Pass 10h: Underground Desert Oval (Hardened Sand 397, Sandstone 396, Desert Fossil 404 + Sandstone Chest) ---
    let mut deep_rng = WorldRng::new(config.seed ^ 0x4445_4550_5747_3134);
    {
        let ud_rx = ((desert_end.saturating_sub(desert_start)) / 2).clamp(6, 36) as i32;
        let ud_ry =
            ((underworld_layer.saturating_sub(surface_layer as usize)) / 5).clamp(6, 30) as i32;
        let ud_cx = ((desert_start + desert_end) / 2)
            .min(dungeon_side_x.saturating_sub((ud_rx as usize).min(12) + 12))
            .max(desert_start + 3) as i32;
        let ud_cy = (rock_layer as i32 + (ud_ry / 2))
            .min(underworld_layer as i32 - ud_ry - 6)
            .max(surface_layer as i32 + ud_ry + 4);

        if ud_cx - ud_rx > 3
            && ud_cx + ud_rx < width as i32 - 3
            && ud_cy - ud_ry > surface_layer as i32 + 2
            && ud_cy + ud_ry < underworld_layer as i32 - 4
        {
            for dy in -ud_ry - 2..=ud_ry + 2 {
                for dx in -ud_rx - 2..=ud_rx + 2 {
                    let tx = ud_cx + dx;
                    let ty = ud_cy + dy;
                    if tx <= 3
                        || tx >= width as i32 - 3
                        || ty <= surface_layer as i32 + 2
                        || ty >= underworld_layer as i32 - 4
                    {
                        continue;
                    }
                    if is_protected_at(&map, tx, ty)
                        || ((tx - planned_temple_cx).abs() < 30
                            && (ty - planned_temple_cy).abs() < 20)
                        || (tx - dungeon_x).abs() < 12
                    {
                        continue;
                    }
                    let nx = dx as f64 / ud_rx as f64;
                    let ny = dy as f64 / ud_ry as f64;
                    let dist = (nx * nx + ny * ny).sqrt();
                    if dist <= 0.85 {
                        // Winding antlion tunnel corridors inside the Sandstone oval
                        let wave = ((dx as f64 * 0.45).sin() + (dy as f64 * 0.55).cos()) * 0.5;
                        let is_chest_room = dx.abs() <= 2 && (-2..=1).contains(&dy);
                        if wave > 0.36 || is_chest_room {
                            let mut air = Tile::EMPTY;
                            air.set_wall(SANDSTONE_WALL_UNSAFE);
                            set_tile_at(&map, tx, ty, air);
                        } else {
                            let block = if deep_rng.gen_bool(0.14) {
                                DESERT_FOSSIL
                            } else {
                                SANDSTONE_CANONICAL
                            };
                            set_tile_at(
                                &map,
                                tx,
                                ty,
                                solid_tile_with_wall(block, SANDSTONE_WALL_UNSAFE),
                            );
                        }
                    } else if dist <= 1.15 {
                        set_tile_at(
                            &map,
                            tx,
                            ty,
                            solid_tile_with_wall(
                                HARDENED_SAND_CANONICAL,
                                HARDENED_SAND_WALL_UNSAFE,
                            ),
                        );
                    }
                }
            }

            // Place Sandstone Chest (Containers2 tile 467, style 10) inside the Underground Desert
            let sc_x = ud_cx - 1;
            let sc_y = ud_cy;
            if !is_protected_at(&map, sc_x, sc_y) && !is_protected_at(&map, sc_x + 1, sc_y) {
                place_worldgen_chest_2(
                    &map,
                    sc_x,
                    sc_y,
                    10,
                    SANDSTONE_WALL_UNSAFE,
                    SANDSTONE_CANONICAL,
                );
                chests.push(GeneratedChest {
                    x: sc_x,
                    y: sc_y,
                    name: "Sandstone Chest".to_string(),
                    items: vec![
                        (4056, 1), // Ancient Chisel
                        (4263, 1), // Magic Conch
                        (4423, 6), // Scarab Bomb
                        (997, 1),  // Extractinator
                        (8, 12),   // Torch
                        (72, 25),  // Silver Coin
                    ],
                });
            }
        }
    }

    // --- Pass 10i: Desert Pyramid (Sandstone Brick 151, winding corridor + Pyramid Gold Chest) ---
    {
        let pyr_cx = (desert_start + ((desert_end.saturating_sub(desert_start)) / 3).max(4))
            .min(dungeon_side_x.saturating_sub(14))
            .clamp(12, width.saturating_sub(14)) as i32;
        let pyr_top_y = (heightmap[pyr_cx as usize] as i32).saturating_sub(1).max(8);
        let pyr_h = ((width / 38).clamp(9, 20) as i32)
            .min((underworld_layer as i32 - pyr_top_y - 12).max(0));

        if pyr_h >= 9 {
            for row in 0..pyr_h {
                let ty = pyr_top_y + row;
                let half_span = row + 2;
                for dx in -half_span..=half_span {
                    let tx = pyr_cx + dx;
                    if tx <= 3
                        || tx >= width as i32 - 3
                        || ty <= 3
                        || ty >= underworld_layer as i32 - 6
                    {
                        continue;
                    }
                    if is_protected_at(&map, tx, ty) || (tx - dungeon_x).abs() < 11 {
                        continue;
                    }
                    set_tile_at(
                        &map,
                        tx,
                        ty,
                        solid_tile_with_wall(SANDSTONE_BRICK, SANDSTONE_BRICK_WALL),
                    );
                }
            }

            // Carve stepped descending corridor from near-top entrance to interior treasure chamber
            let chamber_floor_y = pyr_top_y + (pyr_h * 2) / 3 + 1;
            let mut corr_x = pyr_cx;
            for step in 1..(chamber_floor_y - pyr_top_y) {
                let ty = pyr_top_y + step;
                if step % 3 == 0 {
                    corr_x += if (step / 3) % 2 == 0 { 1 } else { -1 };
                }
                for dx in -1..=1 {
                    let tx = corr_x + dx;
                    if get_tile_at(&map, tx, ty).is_some_and(|t| {
                        t.tile_id == SANDSTONE_BRICK.0 || t.wall_id == SANDSTONE_BRICK_WALL.0
                    }) {
                        let mut air = Tile::EMPTY;
                        air.set_wall(SANDSTONE_BRICK_WALL);
                        set_tile_at(&map, tx, ty, air);
                    }
                }
            }
            for dy in -3..=0 {
                for dx in -3..=3 {
                    let tx = pyr_cx + dx;
                    let ty = chamber_floor_y + dy;
                    if get_tile_at(&map, tx, ty).is_some_and(|t| {
                        t.tile_id == SANDSTONE_BRICK.0 || t.wall_id == SANDSTONE_BRICK_WALL.0
                    }) {
                        let mut air = Tile::EMPTY;
                        air.set_wall(SANDSTONE_BRICK_WALL);
                        set_tile_at(&map, tx, ty, air);
                    }
                }
            }

            // Place Pyramid Gold Chest with Flying Carpet (934) / Sandstorm in a Bottle (857) / Pharaoh vanity
            let pc_x = pyr_cx - 1;
            let pc_y = chamber_floor_y - 1;
            let chest_slot_ok = pc_y > 4
                && (0..2).all(|dx| {
                    (0..2).all(|dy| {
                        get_tile_at(&map, pc_x + dx, pc_y + dy)
                            .is_some_and(|t| !t.is_active() && t.wall_id == SANDSTONE_BRICK_WALL.0)
                    })
                });
            if chest_slot_ok {
                place_worldgen_chest(
                    &map,
                    pc_x,
                    pc_y,
                    1,
                    SANDSTONE_BRICK_WALL,
                    None,
                    SANDSTONE_BRICK,
                );
                let mut pyramid_items = match deep_rng.gen_range_usize(0, 3) {
                    0 => vec![(934u16, 1i32)],              // Flying Carpet
                    1 => vec![(857u16, 1i32)],              // Sandstorm in a Bottle
                    _ => vec![(848u16, 1i32), (866u16, 1)], // Pharaoh's Mask & Robe
                };
                pyramid_items.extend([(73, 4), (188, 3), (8, 12)]);
                chests.push(GeneratedChest {
                    x: pc_x,
                    y: pc_y,
                    name: "Pyramid Gold Chest".to_string(),
                    items: pyramid_items,
                });
            }
        }
    }

    // --- Pass 10j: Spider Caves (Spider Wall 62, dense Cobwebs 51, Web Covered Chest + Web Slinger 939) ---
    {
        let spider_target = (width / 220).clamp(2, 4) + if profile.constant_world { 2 } else { 0 };
        let sp_y_min = (surface_layer as i32 + 10).min(underworld_layer as i32 - 14);
        let sp_y_max = (underworld_layer as i32 - 14).max(sp_y_min + 2);
        let mut spider_placed = 0usize;
        for idx in 0..spider_target {
            for attempt in 0..32 {
                let cx = if attempt == 0 {
                    let frac = 0.22 + (idx as f64) * 0.14;
                    ((w_f64 * frac) as i32)
                        .clamp(left_ocean_end as i32 + 10, right_ocean_start as i32 - 14)
                } else {
                    deep_rng
                        .gen_range_i32(left_ocean_end as i32 + 10, right_ocean_start as i32 - 14)
                };
                let cy = if profile.constant_world && idx >= 2 {
                    (surface_layer as i32 + 10).min(sp_y_max)
                } else {
                    deep_rng.gen_range_i32(sp_y_min, sp_y_max)
                };
                let rx = (width / 160).clamp(5, 13) as i32;
                let ry = (height / 120).clamp(4, 9) as i32;

                if cx + rx >= evil_start as i32 - 4 && cx - rx <= evil_end as i32 + 4 {
                    continue;
                }
                if (cx - dungeon_x).abs() < 22
                    || ((cx - planned_temple_cx).abs() < 32 && (cy - planned_temple_cy).abs() < 22)
                    || ((cx - aether_cx).abs() < aether_rx + rx + 4
                        && (cy - aether_cy).abs() < aether_ry + ry + 4)
                    || ((cx - mush_cx).abs() < mush_rx + rx + 4
                        && (cy - mush_cy).abs() < mush_ry + ry + 4)
                    || placed_cabin_centers
                        .iter()
                        .any(|&(px, py)| (cx - px).abs() < rx + 12 && (cy - py).abs() < ry + 9)
                {
                    continue;
                }

                let mut blocked = false;
                for dy in -ry..=ry {
                    for dx in -rx..=rx {
                        if is_protected_at(&map, cx + dx, cy + dy) {
                            blocked = true;
                            break;
                        }
                    }
                    if blocked {
                        break;
                    }
                }
                if blocked {
                    continue;
                }

                for dy in -ry..=ry {
                    for dx in -rx..=rx {
                        let nx = dx as f64 / rx as f64;
                        let ny = dy as f64 / ry as f64;
                        let dist = (nx * nx + ny * ny).sqrt();
                        let tx = cx + dx;
                        let ty = cy + dy;
                        if dist <= 0.88 {
                            let mut cell = Tile::EMPTY;
                            cell.set_wall(SPIDER_WALL_UNSAFE);
                            if dy < ry - 1 && deep_rng.gen_bool(0.55) {
                                cell.set_active(true);
                                cell.set_type(COBWEB_TILE);
                            }
                            set_tile_at(&map, tx, ty, cell);
                        } else if dist <= 1.15 {
                            set_tile_at(
                                &map,
                                tx,
                                ty,
                                solid_tile_with_wall(STONE, SPIDER_WALL_UNSAFE),
                            );
                        }
                    }
                }

                // Place Web Covered Chest (style 15, frame_x = 540) containing Web Slinger (939)
                if spider_placed == 0 {
                    let wc_x = cx - 1;
                    let wc_y = cy + ry - 3;
                    for dy in -1..2 {
                        for dx in -1..3 {
                            let mut clear = Tile::EMPTY;
                            clear.set_wall(SPIDER_WALL_UNSAFE);
                            set_tile_at(&map, wc_x + dx, wc_y + dy, clear);
                        }
                    }
                    place_worldgen_chest(&map, wc_x, wc_y, 15, SPIDER_WALL_UNSAFE, None, STONE);
                    chests.push(GeneratedChest {
                        x: wc_x,
                        y: wc_y,
                        name: "Web Covered Chest".to_string(),
                        items: vec![
                            (939, 1),  // Web Slinger
                            (150, 25), // Cobweb
                            (188, 3),  // Healing Potion
                            (72, 30),  // Silver Coin
                        ],
                    });
                }
                spider_placed += 1;
                break;
            }
        }
    }

    // --- Pass 10k: Dead Man's Chests & Underground Traps (multiplied 4x in No Traps / Zenith) ---
    {
        let trap_mult = profile.trap_multiplier();
        let dead_man_target = (width / 320).clamp(1, 3) * trap_mult;
        let trap_y_min = (surface_layer as i32 + 12).min(underworld_layer as i32 - 14);
        let trap_y_max = (underworld_layer as i32 - 12).max(trap_y_min + 2);
        let mut dead_man_placed = 0usize;

        for _ in 0..(dead_man_target * 36) {
            if dead_man_placed >= dead_man_target {
                break;
            }
            let cx =
                deep_rng.gen_range_i32(left_ocean_end as i32 + 10, right_ocean_start as i32 - 12);
            let cy = deep_rng.gen_range_i32(trap_y_min + 4, (trap_y_max - 3).max(trap_y_min + 5));

            if (cx >= evil_start as i32 - 6 && cx <= evil_end as i32 + 6)
                || (cx - dungeon_x).abs() < 22
                || ((cx - planned_temple_cx).abs() < 32 && (cy - planned_temple_cy).abs() < 22)
                || ((cx - aether_cx).abs() < aether_rx + 8
                    && (cy - aether_cy).abs() < aether_ry + 8)
                || ((cx - mush_cx).abs() < mush_rx + 8 && (cy - mush_cy).abs() < mush_ry + 8)
            {
                continue;
            }
            let mut blocked = false;
            for dy in -5..=3 {
                for dx in -5..=5 {
                    if is_protected_at(&map, cx + dx, cy + dy) {
                        blocked = true;
                        break;
                    }
                }
                if blocked {
                    break;
                }
            }
            if blocked {
                continue;
            }

            // Carve Dead Man's Chest chamber (9 wide x 7 high)
            for dy in -4..=2 {
                for dx in -4..=4 {
                    let tx = cx + dx;
                    let ty = cy + dy;
                    let is_border = dx == -4 || dx == 4 || dy == -4 || dy == 2;
                    if is_border {
                        set_tile_at(&map, tx, ty, solid_tile_with_wall(STONE, STONE_WALL_UNSAFE));
                    } else {
                        let mut air = Tile::EMPTY;
                        air.set_wall(STONE_WALL_UNSAFE);
                        set_tile_at(&map, tx, ty, air);
                    }
                }
            }

            // Trapped Gold Chest at (cx - 1, cy)
            let chest_x = cx - 1;
            let chest_y = cy;
            place_worldgen_chest(&map, chest_x, chest_y, 1, STONE_WALL_UNSAFE, None, STONE);
            chests.push(GeneratedChest {
                x: chest_x,
                y: chest_y,
                name: "Dead Man's Chest".to_string(),
                items: vec![
                    (5007, 1), // Dead Man's Sweater
                    (43, 1),   // Suspicious Looking Eye
                    (2350, 3), // Recall Potion
                    (72, 40),  // Silver Coin
                ],
            });

            // Overhead 2x2 Boulder (138) at (cx - 1, cy - 3)
            place_boulder(&map, TilePos::new(cx - 1, cy - 3));
            // Flanking Dart Traps (137) aiming inward at the chest
            place_dart_trap(&map, TilePos::new(cx - 3, cy), TrapType::Dart, 1);
            place_dart_trap(&map, TilePos::new(cx + 2, cy), TrapType::Dart, 0);
            // Buried Explosives (141) beneath the chest
            place_explosives(&map, TilePos::new(cx, cy + 2));

            // Wire chest to all 4 traps with Red Wire
            for wx in (cx - 3)..=(cx + 2) {
                place_wire(&map, TilePos::new(wx, cy), WireColor::Red);
            }
            for wy in (cy - 3)..=(cy + 2) {
                place_wire(&map, TilePos::new(cx, wy), WireColor::Red);
            }
            dead_man_placed += 1;
        }

        // Standalone Pressure Plate (135) -> Dart Trap (137) / Boulder (138) underground traps
        let standalone_target = (width / 80).clamp(4, 16) * trap_mult;
        let mut standalone_placed = 0usize;
        for _ in 0..(standalone_target * 28) {
            if standalone_placed >= standalone_target {
                break;
            }
            let tx =
                deep_rng.gen_range_i32(left_ocean_end as i32 + 8, right_ocean_start as i32 - 10);
            let ty = deep_rng.gen_range_i32(trap_y_min + 4, (trap_y_max - 2).max(trap_y_min + 5));

            if (tx >= evil_start as i32 - 5 && tx <= evil_end as i32 + 5)
                || (tx - dungeon_x).abs() < 20
                || ((tx - planned_temple_cx).abs() < 30 && (ty - planned_temple_cy).abs() < 20)
            {
                continue;
            }
            let area_clear =
                (-4..=4).all(|dx| (-4..=2).all(|dy| !is_protected_at(&map, tx + dx, ty + dy)));
            if !area_clear {
                continue;
            }

            // Ensure solid stone floor under pressure plate and clear air above
            set_tile_at(
                &map,
                tx,
                ty + 1,
                solid_tile_with_wall(STONE, STONE_WALL_UNSAFE),
            );
            place_pressure_plate(&map, TilePos::new(tx, ty));
            if standalone_placed.is_multiple_of(2) {
                // Dart Trap 3 tiles to the left aiming right
                for dx in -2..0 {
                    let mut air = Tile::EMPTY;
                    air.set_wall(STONE_WALL_UNSAFE);
                    set_tile_at(&map, tx + dx, ty, air);
                }
                place_dart_trap(&map, TilePos::new(tx - 3, ty), TrapType::Dart, 1);
                for wx in (tx - 3)..=tx {
                    place_wire(&map, TilePos::new(wx, ty), WireColor::Red);
                }
            } else {
                // Overhead 2x2 Boulder 3 tiles above the pressure plate
                place_boulder(&map, TilePos::new(tx, ty - 3));
                for wy in (ty - 3)..=ty {
                    place_wire(&map, TilePos::new(tx, wy), WireColor::Red);
                }
            }
            standalone_placed += 1;
        }
    }

    // --- Pass 10l: Gem Caves (Amethyst 67, Topaz 66, Sapphire 63, Emerald 65, Ruby 64, Diamond 68) ---
    {
        let gem_cave_target = (width / 220).clamp(2, 4);
        let gc_y_min = (rock_layer as i32 + 6).min(underworld_layer as i32 - 12);
        let gc_y_max = (underworld_layer as i32 - 10).max(gc_y_min + 2);
        let gem_ids: [TileId; 6] = [
            TileId(63), // Sapphire
            TileId(64), // Ruby
            TileId(65), // Emerald
            TileId(66), // Topaz
            TileId(67), // Amethyst
            TileId(68), // Diamond
        ];

        for cave_idx in 0..gem_cave_target {
            let primary_gem = gem_ids[(cave_idx * 2) % gem_ids.len()];
            let secondary_gem = gem_ids[(cave_idx * 2 + 1) % gem_ids.len()];
            let rx = (width / 170).clamp(5, 11) as i32;
            let ry = (height / 130).clamp(4, 8) as i32;

            for attempt in 0..28 {
                let cx = if attempt == 0 {
                    ((w_f64 * (0.28 + (cave_idx as f64) * 0.15)) as i32)
                        .clamp(left_ocean_end as i32 + 10, right_ocean_start as i32 - 14)
                } else {
                    deep_rng
                        .gen_range_i32(left_ocean_end as i32 + 10, right_ocean_start as i32 - 14)
                };
                let cy = deep_rng.gen_range_i32(gc_y_min, gc_y_max);

                if (cx >= evil_start as i32 - 4 && cx <= evil_end as i32 + 4)
                    || (cx - dungeon_x).abs() < 22
                    || ((cx - planned_temple_cx).abs() < 32 && (cy - planned_temple_cy).abs() < 22)
                    || ((cx - aether_cx).abs() < aether_rx + rx + 4
                        && (cy - aether_cy).abs() < aether_ry + ry + 4)
                    || ((cx - mush_cx).abs() < mush_rx + rx + 4
                        && (cy - mush_cy).abs() < mush_ry + ry + 4)
                {
                    continue;
                }
                let ok = (-ry - 1..=ry + 1).all(|dy| {
                    (-rx - 1..=rx + 1).all(|dx| !is_protected_at(&map, cx + dx, cy + dy))
                });
                if !ok {
                    continue;
                }

                for dy in -ry - 2..=ry + 2 {
                    for dx in -rx - 2..=rx + 2 {
                        let nx = dx as f64 / rx as f64;
                        let ny = dy as f64 / ry as f64;
                        let dist = (nx * nx + ny * ny).sqrt();
                        let tx = cx + dx;
                        let ty = cy + dy;
                        if dist <= 0.72 {
                            let mut air = Tile::EMPTY;
                            air.set_wall(STONE_WALL_UNSAFE);
                            set_tile_at(&map, tx, ty, air);
                        } else if dist <= 1.22 {
                            let block = if deep_rng.gen_bool(0.35) {
                                primary_gem
                            } else if deep_rng.gen_bool(0.25) {
                                secondary_gem
                            } else {
                                STONE
                            };
                            set_tile_at(
                                &map,
                                tx,
                                ty,
                                solid_tile_with_wall(block, STONE_WALL_UNSAFE),
                            );
                        }
                    }
                }

                // Grow a Gem Tree (Tile 583..=589) rooted on Stone inside this Cavern Gem Cave
                let gem_tree_tile_id: u16 = match primary_gem.0 {
                    66 => 583, // Topaz -> TreeTopaz
                    67 => 584, // Amethyst -> TreeAmethyst
                    63 => 585, // Sapphire -> TreeSapphire
                    65 => 586, // Emerald -> TreeEmerald
                    64 => 587, // Ruby -> TreeRuby
                    68 => 588, // Diamond -> TreeDiamond
                    _ => 589,  // Amber -> TreeAmber
                };
                let floor_y =
                    (cy + ((ry as f64) * 0.72).floor() as i32 + 1).min(underworld_layer as i32 - 6);
                let trunk_h = (ry.max(4)).clamp(4, 6);
                if floor_y - trunk_h > rock_layer as i32 {
                    for dx in -1..=1 {
                        set_tile_at(
                            &map,
                            cx + dx,
                            floor_y,
                            solid_tile_with_wall(STONE, STONE_WALL_UNSAFE),
                        );
                        for ty in (floor_y - trunk_h)..floor_y {
                            let mut air = Tile::EMPTY;
                            air.set_wall(STONE_WALL_UNSAFE);
                            set_tile_at(&map, cx + dx, ty, air);
                        }
                    }
                    for ty in (floor_y - trunk_h)..floor_y {
                        let mut trunk =
                            solid_tile_with_wall(TileId(gem_tree_tile_id), STONE_WALL_UNSAFE);
                        trunk.frame_x = if ty == floor_y - trunk_h { 22 } else { 0 };
                        trunk.frame_y = if ty == floor_y - trunk_h { 198 } else { 44 };
                        set_tile_at(&map, cx, ty, trunk);
                    }
                    for (dx, dy_off, fx) in [(-1, 2, 44i16), (1, 3, 66i16)] {
                        let by = floor_y - trunk_h + dy_off;
                        if by < floor_y {
                            let mut branch =
                                solid_tile_with_wall(TileId(gem_tree_tile_id), STONE_WALL_UNSAFE);
                            branch.frame_x = fx;
                            branch.frame_y = 198;
                            set_tile_at(&map, cx + dx, by, branch);
                        }
                    }
                    // Also sprout an Amber Gem Tree (589) in the second Gem Cave if room permits
                    if cave_idx == 1 && rx >= 5 && cx + 3 < width as i32 - 4 {
                        let ax = cx + 3;
                        let a_h = 4;
                        for dx in -1..=1 {
                            set_tile_at(
                                &map,
                                ax + dx,
                                floor_y,
                                solid_tile_with_wall(STONE, STONE_WALL_UNSAFE),
                            );
                        }
                        for ty in (floor_y - a_h)..floor_y {
                            let mut trunk = solid_tile_with_wall(TileId(589), STONE_WALL_UNSAFE);
                            trunk.frame_x = if ty == floor_y - a_h { 22 } else { 0 };
                            trunk.frame_y = if ty == floor_y - a_h { 198 } else { 44 };
                            set_tile_at(&map, ax, ty, trunk);
                        }
                    }
                }
                break;
            }
        }
    }

    // --- Pass 10m: Surface Lakes (natural water basins outside Spawn & Oceans) ---
    {
        let lake_rx = (width / 95).clamp(4, 8) as i32;
        let lake_depth = 5i32;
        let lake_candidates = [
            (w_f64 * 0.25) as i32, // Left/Jungle-side natural basin
            (w_f64 * 0.71) as i32, // Right/Snow-side natural basin
        ];
        for lake_cx in lake_candidates {
            if lake_cx <= left_ocean_end as i32 + lake_rx + 4
                || lake_cx >= right_ocean_start as i32 - lake_rx - 4
                || (lake_cx - spawn_center).abs() < lake_rx + 14
                || (lake_cx - living_tree_x).abs() < lake_rx + 10
                || (lake_cx - dungeon_x).abs() < lake_rx + 14
                || (lake_cx >= evil_start as i32 - lake_rx - 2
                    && lake_cx <= evil_end as i32 + lake_rx + 2)
            {
                continue;
            }
            let base_y = heightmap[lake_cx as usize] as i32;
            if base_y < 8 || base_y + lake_depth + 4 >= underworld_layer as i32 {
                continue;
            }
            for dx in -lake_rx..=lake_rx {
                let tx = lake_cx + dx;
                let frac = (dx as f64) / (lake_rx as f64);
                let col_depth = ((1.0 - frac * frac) * (lake_depth as f64)).round() as i32;
                if col_depth <= 0 {
                    continue;
                }
                // Clear open sky above basin
                for ty in (base_y - 4)..=base_y {
                    if !is_protected_at(&map, tx, ty) {
                        set_tile_at(&map, tx, ty, Tile::EMPTY);
                    }
                }
                // Fill water basin
                for dy in 1..=col_depth {
                    let ty = base_y + dy;
                    if !is_protected_at(&map, tx, ty) {
                        set_tile_at(&map, tx, ty, liquid_tile(LiquidType::Water, 255));
                    }
                }
                // Solid waterproof basin bed beneath water
                let bed_y = base_y + col_depth + 1;
                if !is_protected_at(&map, tx, bed_y) {
                    let bed_block = if (tx as usize) >= snow_start && (tx as usize) < snow_end {
                        SNOW
                    } else if (tx as usize) >= jungle_start && (tx as usize) < jungle_end {
                        MUD
                    } else {
                        DIRT
                    };
                    set_tile_at(&map, tx, bed_y, solid_tile(bed_block));
                }
            }
        }
    }

    // --- Pass 10n: Enchanted Sword Shrine (1-tile shaft + oval chamber + Sword in Stone Tile 187) ---
    {
        let shrine_rx = 7i32;
        let shrine_ry = 4i32;
        let shrine_candidates = [0.18, 0.22, 0.66, 0.74, 0.30, 0.58];
        for frac in shrine_candidates {
            let sx = ((w_f64 * frac) as i32).clamp(
                left_ocean_end as i32 + shrine_rx + 4,
                (right_ocean_start as i32 - shrine_rx - 4)
                    .max(left_ocean_end as i32 + shrine_rx + 4),
            );
            if sx <= left_ocean_end as i32 + shrine_rx + 2
                || sx >= right_ocean_start as i32 - shrine_rx - 2
                || (sx - spawn_center).abs() < shrine_rx + 12
                || (sx - living_tree_x).abs() < shrine_rx + 10
                || (sx - dungeon_x).abs() < shrine_rx + 16
                || (sx >= evil_start as i32 - shrine_rx - 2
                    && sx <= evil_end as i32 + shrine_rx + 2)
            {
                continue;
            }
            let surf_y = heightmap[sx as usize] as i32;
            let sy = (surf_y + 16)
                .min(underworld_layer as i32 - shrine_ry - 8)
                .max(surf_y + shrine_ry + 4);
            if sy + shrine_ry + 2 >= underworld_layer as i32 || sy - shrine_ry <= surf_y + 2 {
                continue;
            }
            let clear = (-shrine_ry - 1..=shrine_ry + 1).all(|dy| {
                (-shrine_rx - 1..=shrine_rx + 1).all(|dx| !is_protected_at(&map, sx + dx, sy + dy))
            });
            if !clear {
                continue;
            }

            // 1. 1-tile wide vertical shaft from near surface down to chamber ceiling
            for ty in (surf_y + 2)..=(sy - shrine_ry) {
                if !is_protected_at(&map, sx, ty) {
                    set_tile_at(&map, sx, ty, Tile::EMPTY);
                }
            }

            // 2. Oval flower-walled chamber with Grass pedestal & flanking decorative water pools
            for dy in -shrine_ry - 1..=shrine_ry + 1 {
                for dx in -shrine_rx - 1..=shrine_rx + 1 {
                    let nx = dx as f64 / shrine_rx as f64;
                    let ny = dy as f64 / shrine_ry as f64;
                    let dist = (nx * nx + ny * ny).sqrt();
                    let tx = sx + dx;
                    let ty = sy + dy;
                    if dist <= 1.0 {
                        if dy < 1 {
                            let mut air = Tile::EMPTY;
                            air.set_wall(FLOWER_WALL_UNSAFE);
                            set_tile_at(&map, tx, ty, air);
                        } else if dy == 1 {
                            if (-2..=2).contains(&dx) {
                                set_tile_at(
                                    &map,
                                    tx,
                                    ty,
                                    solid_tile_with_wall(GRASS, FLOWER_WALL_UNSAFE),
                                );
                            } else {
                                let mut pool = liquid_tile(LiquidType::Water, 255);
                                pool.set_wall(FLOWER_WALL_UNSAFE);
                                set_tile_at(&map, tx, ty, pool);
                            }
                        } else {
                            set_tile_at(
                                &map,
                                tx,
                                ty,
                                solid_tile_with_wall(DIRT, FLOWER_WALL_UNSAFE),
                            );
                        }
                    } else if dist <= 1.25 {
                        set_tile_at(&map, tx, ty, solid_tile(DIRT));
                    }
                }
            }

            // 3. Framed 3x2 Sword in Stone (Tile 187, style 17 -> frame_x 918..=954, frame_y 0..=18)
            //    Mining yields Enchanted Sword (989, 98%) or Terragrim (4144, 2%).
            for dy in 0..2i32 {
                for dx in 0..3i32 {
                    let mut sword_tile = Tile::EMPTY;
                    sword_tile.set_active(true);
                    sword_tile.tile_id = SWORD_SHRINE_PILE.0;
                    sword_tile.frame_x = (918 + dx * 18) as i16;
                    sword_tile.frame_y = (dy * 18) as i16;
                    sword_tile.set_wall(FLOWER_WALL_UNSAFE);
                    set_tile_at(&map, sx - 1 + dx, sy - 1 + dy, sword_tile);
                }
            }
            break;
        }
    }

    // --- Pass 11: Spawn Point Selection & Clearance ---
    let mut spawn_x = (width / 2) as i32;
    let mut spawn_y = heightmap[spawn_x as usize] as i32;

    // Ensure solid ground at spawn
    for dx in -2..=2 {
        set_tile_at(&map, spawn_x + dx, spawn_y, solid_tile(GRASS));
        for dy in 1..=4 {
            set_tile_at(&map, spawn_x + dx, spawn_y + dy, solid_tile(DIRT));
        }
    }

    // Clear 3x3 breathing box above spawn
    for dy in -3..0 {
        for dx in -1..=1 {
            set_tile_at(&map, spawn_x + dx, spawn_y + dy, Tile::EMPTY);
        }
    }

    let mut spawn_tile = TilePos::new(spawn_x, spawn_y);

    // --- Pass 12: Assemble Synchronized WorldGenHeader ---
    let mut unique_id = [0u8; 16];
    for b in unique_id.iter_mut() {
        *b = (rng.next_u64() & 0xff) as u8;
    }

    // Jungle Temple pass (Lihzahrd Brick 226, Lihzahrd Wall 87, Lihzahrd Altar 237)
    // Placed in the Underground Jungle on the opposite half of the world from the Dungeon.
    let temple_cx = if dungeon_x < (width as i32) / 2 {
        (width as i32 * 3) / 4
    } else {
        (width as i32) / 4
    };
    let temple_cy = ((rock_layer as i32) + 80).min((height as i32) - 240);
    let half_w = 24i32;
    let half_h = 14i32;
    for ty in (temple_cy - half_h)..=(temple_cy + half_h) {
        for tx in (temple_cx - half_w)..=(temple_cx + half_w) {
            if tx <= 5 || tx >= (width as i32) - 5 || ty <= 5 || ty >= (height as i32) - 5 {
                continue;
            }
            let is_border = tx <= temple_cx - half_w + 2
                || tx >= temple_cx + half_w - 2
                || ty <= temple_cy - half_h + 2
                || ty >= temple_cy + half_h - 2;
            let pos = TilePos::new(tx, ty);
            let mut tile = map.get_tile(pos).unwrap_or(Tile::EMPTY);
            tile.wall_id = 87; // Lihzahrd Brick Wall
            if is_border {
                tile.set_active(true);
                tile.tile_id = 226; // Lihzahrd Brick
            } else {
                tile.set_active(false);
                tile.tile_id = 0;
            }
            map.set_tile(pos, tile);
        }
    }
    // Carve an accessible entrance corridor on the side facing world center with a Lihzahrd Door (10)
    let floor_y = temple_cy + half_h - 3;
    let entrance_left = temple_cx > (width as i32) / 2;
    let (corr_x_start, corr_x_end, door_x) = if entrance_left {
        (
            temple_cx - half_w - 6,
            temple_cx - half_w + 2,
            temple_cx - half_w + 1,
        )
    } else {
        (
            temple_cx + half_w - 2,
            temple_cx + half_w + 6,
            temple_cx + half_w - 1,
        )
    };
    for tx in corr_x_start..=corr_x_end {
        if tx <= 5 || tx >= (width as i32) - 5 {
            continue;
        }
        for dy in 0..3 {
            let ty = floor_y - 2 + dy;
            if ty <= 5 || ty >= (height as i32) - 5 {
                continue;
            }
            let pos = TilePos::new(tx, ty);
            let mut tile = map.get_tile(pos).unwrap_or(Tile::EMPTY);
            tile.set_active(false);
            tile.tile_id = 0;
            tile.wall_id = 87;
            map.set_tile(pos, tile);
        }
    }
    if door_x > 5 && door_x < (width as i32) - 5 {
        for dy in 0..3 {
            let ty = floor_y - 2 + dy;
            if ty > 5 && ty < (height as i32) - 5 {
                let pos = TilePos::new(door_x, ty);
                let mut tile = map.get_tile(pos).unwrap_or(Tile::EMPTY);
                tile.set_active(true);
                tile.tile_id = 10; // Lihzahrd Door
                tile.frame_x = 0;
                tile.frame_y = (594 + dy * 18) as i16;
                map.set_tile(pos, tile);
            }
        }
    }

    // Place 3x2 Lihzahrd Altar (237) on the temple floor
    for dy in 0..2 {
        for dx in 0..3 {
            let pos = TilePos::new(temple_cx - 1 + dx, floor_y - 1 + dy);
            let mut tile = map.get_tile(pos).unwrap_or(Tile::EMPTY);
            tile.set_active(true);
            tile.tile_id = 237;
            tile.frame_x = (dx * 18) as i16;
            tile.frame_y = (dy * 18) as i16;
            map.set_tile(pos, tile);
        }
    }

    // Place 2x2 Lihzahrd Chest (21) inside the temple
    let chest_x = temple_cx + 6;
    let chest_y = floor_y - 1;
    let chest_in_bounds =
        chest_x > 0 && chest_x + 1 < (width as i32) && chest_y > 0 && chest_y + 1 < (height as i32);
    for dy in 0..2 {
        for dx in 0..2 {
            let pos = TilePos::new(chest_x + dx, chest_y + dy);
            let mut tile = map.get_tile(pos).unwrap_or(Tile::EMPTY);
            tile.set_active(true);
            tile.tile_id = 21;
            tile.frame_x = (576 + dx * 18) as i16;
            tile.frame_y = (dy * 18) as i16;
            map.set_tile(pos, tile);
        }
    }
    if chest_in_bounds {
        chests.push(GeneratedChest {
            x: chest_x,
            y: chest_y,
            name: "Lihzahrd Chest".to_string(),
            items: vec![
                (1293, 3), // Lihzahrd Power Cell
                (499, 5),  // Greater Healing Potion
                (73, 5),   // Gold Coin
            ],
        });
    }

    // Surface vegetation belongs to the generated world, not a renderer overlay.
    // Keep the spawn clearance and existing structures intact.
    let mut tree_x = 4usize;
    while tree_x + 4 < width {
        let x = tree_x as i32;
        let ground = heightmap[tree_x] as i32;
        let trunk_height = 10 + (rng.next_u64() % 11) as i32;
        let support = map.get_tile(TilePos::new(x, ground));
        let flat = [-1, 1]
            .iter()
            .all(|dx| heightmap[(x + dx) as usize] as i32 == ground);
        let clear = (ground - trunk_height..ground).all(|y| {
            (-1..=1).all(|dx| {
                map.get_tile(TilePos::new(x + dx, y))
                    .is_some_and(|t| !t.is_active() && t.liquid_amount == 0)
            })
        });
        if (x - spawn_x).abs() > 5
            && ground > trunk_height
            && flat
            && clear
            && support.is_some_and(|t| t.is_active() && t.tile_id == GRASS.0)
        {
            for y in ground - trunk_height..ground {
                let mut tree = solid_tile(TileId(5));
                tree.frame_y = 44;
                if y == ground - trunk_height {
                    tree.frame_x = 22;
                    tree.frame_y = 198;
                }
                map.set_tile(TilePos::new(x, y), tree);
            }
            for (dx, dy, fx) in [(-1, 4, 44), (1, 6, 66)] {
                let mut branch = solid_tile(TileId(5));
                branch.frame_x = fx;
                branch.frame_y = 198;
                map.set_tile(TilePos::new(x + dx, ground - trunk_height + dy), branch);
            }
        }
        tree_x += 7 + (rng.next_u64() % 7) as usize;
    }

    // Use a separate random stream to preserve the existing terrain and world ID.
    let min_gem_y = rock_layer as usize;
    if min_gem_y < underworld_layer && width > 8 {
        let mut gem_rng = WorldRng::new(config.seed ^ 0x6A65_6D73);
        let veins_per_gem = (20.0 * area_scale).max(4.0) as usize;
        for gem in 63..=68 {
            let mut veins = 0;
            for _ in 0..veins_per_gem * 10 {
                let x = gem_rng.gen_range_usize(4, width - 4) as i32;
                let y = gem_rng.gen_range_usize(min_gem_y, underworld_layer) as i32;
                if !get_tile_at(&map, x, y)
                    .is_some_and(|tile| tile.is_active() && tile.tile_id == STONE.0)
                {
                    continue;
                }
                spawn_ore_vein(&map, &mut gem_rng, x, y, TileId(gem), 3);
                veins += 1;
                if veins == veins_per_gem {
                    break;
                }
            }
        }
    }

    let mut effective_difficulty = config.difficulty as i32;

    // --- Pass 13: Apply All 13 Terraria 1.4.5.0 Secret Seed WorldGen Mutations ---
    if profile.is_any_secret_seed() {
        let mut secret_rng = WorldRng::new(config.seed ^ 0x5345_4352_4554_1450);

        // 1. Drunk World (& Zenith): generate BOTH Corruption AND Crimson + BOTH ore tiers!
        if profile.drunk_world {
            let alt_crimson = !config.crimson;
            let alt_start = (w_f64 * 0.54) as usize;
            let alt_end = (w_f64 * 0.61) as usize;
            let alt_depth = (rock_layer + (underworld_layer as f64 - rock_layer) * 0.32) as usize;
            let alt_grass = if alt_crimson {
                CRIMSON_GRASS
            } else {
                CORRUPT_GRASS
            };
            let alt_stone = if alt_crimson { CRIMSTONE } else { EBONSTONE };
            let alt_sand = if alt_crimson { CRIMSAND } else { EBONSAND };

            for x in alt_start..alt_end {
                let x_i32 = x as i32;
                let surf = heightmap[x];
                for y in surf..alt_depth {
                    let y_i32 = y as i32;
                    if is_protected_at(&map, x_i32, y_i32) {
                        continue;
                    }
                    if let Some(t) = get_tile_at(&map, x_i32, y_i32) {
                        if t.is_active() {
                            let mut modified = t;
                            if t.tile_id == GRASS.0 {
                                modified.set_type(alt_grass);
                            } else if t.tile_id == SAND.0 {
                                modified.set_type(alt_sand);
                            } else {
                                modified.set_type(alt_stone);
                            }
                            set_tile_at(&map, x_i32, y_i32, modified);
                        }
                    }
                }
            }
            // Opposite-evil chasm with Altar & Orb/Heart
            let cx = ((alt_start + alt_end) / 2) as i32;
            let c_surf = heightmap[cx as usize];
            let c_bot = (c_surf + 32).min(underworld_layer.saturating_sub(10));
            for y in c_surf..c_bot {
                for dx in -1..=1 {
                    if !is_protected_at(&map, cx + dx, y as i32) {
                        set_tile_at(&map, cx + dx, y as i32, Tile::EMPTY);
                    }
                }
            }
            let alt_altar = TilePos::new(cx - 1, c_bot as i32);
            for dx in 0..3 {
                set_tile_at(
                    &map,
                    alt_altar.x + dx,
                    alt_altar.y + 2,
                    solid_tile(alt_stone),
                );
            }
            place_altar(&map, alt_altar, alt_crimson);

            // Spawn alternate pre-Hardmode ore tiers so BOTH Copper+Tin, Iron+Lead, Silver+Tungsten, Gold+Platinum exist
            let alt_ores = [
                if copper_tier_ore == COPPER_ORE.0 as i32 {
                    TIN_ORE
                } else {
                    COPPER_ORE
                },
                if iron_tier_ore == IRON_ORE.0 as i32 {
                    LEAD_ORE
                } else {
                    IRON_ORE
                },
                if silver_tier_ore == SILVER_ORE.0 as i32 {
                    TUNGSTEN_ORE
                } else {
                    SILVER_ORE
                },
                if gold_tier_ore == GOLD_ORE.0 as i32 {
                    PLATINUM_ORE
                } else {
                    GOLD_ORE
                },
            ];
            for alt_ore in alt_ores {
                for _ in 0..((40.0 * area_scale).max(5.0) as usize) {
                    let ox = secret_rng.gen_range_usize(
                        left_ocean_end + 6,
                        right_ocean_start.saturating_sub(6).max(left_ocean_end + 7),
                    ) as i32;
                    let oy = secret_rng.gen_range_usize(
                        surface_layer as usize + 8,
                        underworld_layer
                            .saturating_sub(8)
                            .max(surface_layer as usize + 10),
                    ) as i32;
                    spawn_ore_vein(&map, &mut secret_rng, ox, oy, alt_ore, 6);
                }
            }
        }

        // 2. For the Worthy (& Zenith): Crispy Honey/Ash hazard pockets & elevated difficulty
        if profile.for_the_worthy {
            if effective_difficulty < 2 {
                effective_difficulty += 1;
            }
            let trap_pockets = (width / 100).clamp(4, 24);
            for _ in 0..trap_pockets {
                let hx = secret_rng
                    .gen_range_i32(left_ocean_end as i32 + 8, right_ocean_start as i32 - 8);
                let hy = secret_rng.gen_range_i32(
                    surface_layer as i32 + 12,
                    (underworld_layer as i32 - 8).max(surface_layer as i32 + 16),
                );
                for dy in -2..=2 {
                    for dx in -3..=3 {
                        if !is_protected_at(&map, hx + dx, hy + dy) {
                            let b = if (dx + dy) % 2 == 0 {
                                CRISPY_HONEY_BLOCK
                            } else {
                                ASH
                            };
                            set_tile_at(&map, hx + dx, hy + dy, solid_tile(b));
                        }
                    }
                }
            }
        }

        // 3. The Constant (& Zenith): Surface Marble outcrops
        if profile.constant_world {
            let marble_surf_x = ((w_f64 * 0.64) as i32).clamp(16, width as i32 - 16);
            let m_surf_y = heightmap[marble_surf_x as usize] as i32;
            for dy in -2..=8 {
                for dx in -8..=8 {
                    let tx = marble_surf_x + dx;
                    let ty = m_surf_y + dy;
                    if ty >= m_surf_y && !is_protected_at(&map, tx, ty) {
                        set_tile_at(
                            &map,
                            tx,
                            ty,
                            solid_tile_with_wall(MARBLE_BLOCK, MARBLE_WALL_UNSAFE),
                        );
                    }
                }
            }
        }

        // 4. Not the Bees (& Zenith): Hive, Honey Block, Crispy Honey, Jungle Grass, Liquid Honey
        if profile.not_the_bees_world {
            let full_bee_world = !profile.zenith_world;
            for x in 0..width {
                let x_i32 = x as i32;
                let surf = heightmap[x];
                let y_start = if full_bee_world {
                    surf
                } else {
                    (rock_layer as usize).min(underworld_layer)
                };
                for y in y_start..underworld_layer {
                    let y_i32 = y as i32;
                    if is_protected_at(&map, x_i32, y_i32) {
                        continue;
                    }
                    if !full_bee_world && !(x % 3 == 0 || (x >= jungle_start && x < jungle_end)) {
                        continue;
                    }
                    if let Some(mut t) = get_tile_at(&map, x_i32, y_i32) {
                        if t.liquid().0 == LiquidType::Water && t.liquid_amount > 0 {
                            t.set_liquid(LiquidType::Honey, t.liquid_amount);
                            set_tile_at(&map, x_i32, y_i32, t);
                        } else if t.is_active() && matches!(t.tile_id, 0 | 1 | 2 | 53 | 147 | 161) {
                            let replacement = if y == surf {
                                JUNGLE_GRASS
                            } else if (x + y) % 7 == 0 {
                                HONEY_BLOCK
                            } else if (x + y) % 13 == 0 {
                                CRISPY_HONEY_BLOCK
                            } else if (x + y) % 3 == 0 {
                                HIVE
                            } else {
                                MUD
                            };
                            t.set_type(replacement);
                            set_tile_at(&map, x_i32, y_i32, t);
                        }
                    }
                }
            }
        }

        // 5. Dual Dungeons (v1.4.5.0): Second opposite-side themed Dungeon!
        if profile.dual_dungeons_world {
            let left_dungeon_x = ((w_f64 * 0.12) as usize).clamp(12, width.saturating_sub(14));
            let left_dungeon_y = heightmap[left_dungeon_x];
            let (alt_brick, alt_wall) = match dungeon_brick {
                DUNGEON_BLUE_BRICK => (DUNGEON_GREEN_BRICK, DUNGEON_GREEN_WALL),
                DUNGEON_GREEN_BRICK => (DUNGEON_PINK_BRICK, DUNGEON_PINK_WALL),
                _ => (DUNGEON_BLUE_BRICK, DUNGEON_BLUE_WALL),
            };
            build_dungeon_at(
                &map,
                left_dungeon_x as i32,
                left_dungeon_y as i32,
                underworld_layer,
                alt_brick,
                alt_wall,
                1, // Descend diagonally right toward world center
            );
        }

        // 6. Infected (v1.4.5.0): Heavily corrupted/crimsoned surface world
        if profile.infected_world {
            let inf_grass = if config.crimson {
                CRIMSON_GRASS
            } else {
                CORRUPT_GRASS
            };
            let inf_stone = if config.crimson { CRIMSTONE } else { EBONSTONE };
            let inf_sand = if config.crimson { CRIMSAND } else { EBONSAND };
            for x in left_ocean_end..right_ocean_start {
                let x_i32 = x as i32;
                let surf = heightmap[x];
                let depth = (surf + 20).min(underworld_layer);
                for y in surf..depth {
                    let y_i32 = y as i32;
                    if is_protected_at(&map, x_i32, y_i32) {
                        continue;
                    }
                    if let Some(mut t) = get_tile_at(&map, x_i32, y_i32) {
                        if t.is_active() {
                            if t.tile_id == GRASS.0 || y == surf {
                                t.set_type(inf_grass);
                            } else if t.tile_id == SAND.0 {
                                t.set_type(inf_sand);
                            } else if matches!(t.tile_id, 0 | 1 | 59 | 147 | 161) {
                                t.set_type(inf_stone);
                            }
                            set_tile_at(&map, x_i32, y_i32, t);
                        }
                    }
                }
            }
        }

        // 7. Celebrationmk10 (& Zenith): Paint surface pink (12) / cyan (7) / purple (10) + Ocean spawn
        if profile.celebration_world {
            const CELEBRATION_PAINTS: [u8; 3] = [12, 7, 10]; // Pink, Cyan, Purple
            for x in 0..width {
                let surf = heightmap[x];
                let paint = CELEBRATION_PAINTS[x % CELEBRATION_PAINTS.len()];
                let y_lo = surf.saturating_sub(14);
                let y_hi = (surf + 8).min(height);
                for y in y_lo..y_hi {
                    if let Some(mut t) = get_tile_at(&map, x as i32, y as i32) {
                        if t.is_active() {
                            t.tile_color = paint;
                            set_tile_at(&map, x as i32, y as i32, t);
                        }
                    }
                }
            }
            if profile.is_standalone_celebration()
                && !profile.remix_world
                && !profile.skyblock_world
                && !profile.vampire_world
            {
                let beach_x = (left_ocean_end as i32 + 2).clamp(4, width as i32 - 5);
                let beach_y = heightmap[beach_x as usize] as i32;
                for dx in -2..=2 {
                    let mut sand = solid_tile(SAND);
                    sand.tile_color = 12; // Pink painted beach
                    set_tile_at(&map, beach_x + dx, beach_y, sand);
                    for dy in 1..=3 {
                        set_tile_at(&map, beach_x + dx, beach_y + dy, solid_tile(SAND));
                    }
                }
                for dy in -3..0 {
                    for dx in -1..=1 {
                        set_tile_at(&map, beach_x + dx, beach_y + dy, Tile::EMPTY);
                    }
                }
                spawn_x = beach_x;
                spawn_y = beach_y;
                spawn_tile = TilePos::new(spawn_x, spawn_y);
            }
        }

        // 8. Team Spawns (v1.4.5.0): Multi-team leveled & cleared surface spawn pads across the map
        if profile.team_spawns_world {
            for pt in profile.team_spawn_tiles(width, surface_layer as usize) {
                let tx = pt.x.clamp(4, width as i32 - 5);
                let ty = heightmap[tx as usize] as i32;
                for dx in -2..=2 {
                    set_tile_at(&map, tx + dx, ty, solid_tile(GRASS));
                    for dy in 1..=3 {
                        set_tile_at(&map, tx + dx, ty + dy, solid_tile(DIRT));
                    }
                }
                for dy in -3..0 {
                    for dx in -1..=1 {
                        set_tile_at(&map, tx + dx, ty + dy, Tile::EMPTY);
                    }
                }
            }
        }

        // 9. Don't Dig Up / Remix (& Zenith): Underworld spawn + inverted Glowing Mushroom ceiling
        if profile.remix_world && !profile.skyblock_world {
            let uw_spawn_x = (width / 2) as i32;
            let uw_spawn_y = (underworld_layer + ((height - underworld_layer) / 3).max(4))
                .min(height.saturating_sub(12)) as i32;
            for dx in -4..=4 {
                set_tile_at(&map, uw_spawn_x + dx, uw_spawn_y, solid_tile(ASH));
                for dy in 1..=3 {
                    set_tile_at(&map, uw_spawn_x + dx, uw_spawn_y + dy, solid_tile(ASH));
                }
            }
            for dy in -4..0 {
                for dx in -3..=3 {
                    set_tile_at(&map, uw_spawn_x + dx, uw_spawn_y + dy, Tile::EMPTY);
                }
            }
            // Inverted Glowing Mushroom layer just above Underworld
            let mush_band_y = underworld_layer.saturating_sub(5) as i32;
            for dx in -12..=12 {
                let tx = uw_spawn_x + dx;
                if !is_protected_at(&map, tx, mush_band_y) {
                    set_tile_at(
                        &map,
                        tx,
                        mush_band_y,
                        solid_tile_with_wall(MUSHROOM_GRASS, MUSHROOM_WALL_UNSAFE),
                    );
                }
            }
            spawn_x = uw_spawn_x;
            spawn_y = uw_spawn_y;
            spawn_tile = TilePos::new(spawn_x, spawn_y);
        }

        // 10. Vampire (v1.4.5.0): Safe underground shelter spawn shielded from sunlight
        if profile.vampire_world && !profile.remix_world && !profile.skyblock_world {
            let vamp_x = (width / 2) as i32;
            let vamp_y = (surface_layer as i32 + 16).min(underworld_layer as i32 - 8);
            for dy in -4..=2 {
                for dx in -5..=5 {
                    let tx = vamp_x + dx;
                    let ty = vamp_y + dy;
                    let is_border = dx == -5 || dx == 5 || dy == -4 || dy == 2;
                    if is_border {
                        set_tile_at(&map, tx, ty, solid_tile_with_wall(WOOD_BLOCK, PLANKED_WALL));
                    } else {
                        let mut air = Tile::EMPTY;
                        air.set_wall(PLANKED_WALL);
                        set_tile_at(&map, tx, ty, air);
                    }
                }
            }
            spawn_x = vamp_x;
            spawn_y = vamp_y + 2;
            spawn_tile = TilePos::new(spawn_x, spawn_y);
        }

        // 11. Skyblock (v1.4.5.0): Sparse floating islands over open void (< 10% active tile density)
        if profile.skyblock_world {
            for y in 0..height as i32 {
                for x in 0..width as i32 {
                    set_tile_at(&map, x, y, Tile::EMPTY);
                }
            }
            chests.clear();

            let sb_x = (width / 2) as i32;
            let sb_y = (surface_layer as i32).clamp(16, (height as i32) - 20);
            // Central starter floating Dirt/Grass island (15 wide x 5 deep)
            for dy in 0..=4 {
                let half = (7 - dy).max(2);
                for dx in -half..=half {
                    let block = if dy == 0 { GRASS } else { DIRT };
                    set_tile_at(&map, sb_x + dx, sb_y + dy, solid_tile(block));
                }
            }
            // Starter tree on the Skyblock island
            for h in 1..=8 {
                let mut tree = solid_tile(TileId(5));
                tree.frame_y = if h == 8 { 198 } else { 44 };
                tree.frame_x = if h == 8 { 22 } else { 0 };
                set_tile_at(&map, sb_x + 4, sb_y - h, tree);
            }
            // Secondary sparse Stone + Shimmer floating island
            let side_x = (sb_x - (width as i32 / 5).clamp(18, 60)).max(12);
            let side_y = (sb_y - 4).max(12);
            for dy in 0..=3i32 {
                let half = (5i32 - dy).max(2);
                for dx in -half..=half {
                    let b = if dy == 0 && dx.abs() <= 1 {
                        AETHERIUM_BLOCK
                    } else {
                        STONE
                    };
                    set_tile_at(&map, side_x + dx, side_y + dy, solid_tile(b));
                }
            }
            set_tile_at(
                &map,
                side_x,
                side_y - 1,
                liquid_tile(LiquidType::Shimmer, 255),
            );
            // Tiny Underworld Ash island
            let uw_y = (underworld_layer as i32 + 6).min(height as i32 - 6);
            for dx in -4..=4 {
                set_tile_at(&map, sb_x + dx, uw_y, solid_tile(ASH));
            }
            spawn_x = sb_x;
            spawn_y = sb_y;
            spawn_tile = TilePos::new(spawn_x, spawn_y);
        }
    }

    let _ = (spawn_x, spawn_y);
    let world_id = ((rng.next_u64() & 0x7fff_ffff) as i32).max(1);

    let header = WorldGenHeader {
        version: 315,
        world_name: format!("World {}", world_id),
        world_seed: format!("{}", config.seed),
        world_generator_version: 1352914698241,
        unique_id,
        world_id,
        left_world: 0,
        right_world: (width as i32) * 16,
        top_world: 0,
        bottom_world: (height as i32) * 16,
        max_tiles_x: width as i32,
        max_tiles_y: height as i32,
        game_mode: effective_difficulty,
        spawn_tile,
        surface_layer,
        rock_layer,
        dungeon_x,
        dungeon_y,
        crimson: config.crimson,
        tree_x: [width as i32 / 3, (width as i32 * 2) / 3, width as i32],
        tree_style: [0, 1, 2, 3],
        cave_back_x: [width as i32 / 3, (width as i32 * 2) / 3, width as i32],
        cave_back_style: [0, 1, 2, 3],
        ice_back_style: 0,
        jungle_back_style: 0,
        hell_back_style: 0,
        copper_tier_ore,
        iron_tier_ore,
        silver_tier_ore,
        gold_tier_ore,
        cobalt_tier_ore: 107,
        mythril_tier_ore: 108,
        adamantite_tier_ore: 111,
    };

    GeneratedWorld {
        map,
        header,
        chests,
    }
}

/// Helper returning a `(WorldMap, WorldGenHeader)` tuple directly.
pub fn generate_world_tuple(config: WorldGenConfig) -> (WorldMap, WorldGenHeader) {
    generate_world(config).into_tuple()
}

/// Internal helper for spherical ore vein deposits.
fn spawn_ore_vein(map: &WorldMap, rng: &mut WorldRng, cx: i32, cy: i32, ore: TileId, radius: i32) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= radius * radius && rng.gen_bool(0.72) {
                let tx = cx + dx;
                let ty = cy + dy;
                if let Some(t) = get_tile_at(map, tx, ty) {
                    // Only replace natural dirt, stone, or mud with ore
                    if t.is_active() && matches!(t.tile_id, 0 | 1 | 59) {
                        let mut ore_tile = t;
                        ore_tile.set_type(ore);
                        set_tile_at(map, tx, ty, ore_tile);
                    }
                }
            }
        }
    }
}

/// Returns true if `(x, y)` holds a critical structure tile that later worldgen passes
/// must not overwrite (Doors, Heart Crystals, Chests, Evil Plants, Altars, Orbs, Dungeon,
/// Obsidian/Hellforges, Temple, or Bee Hive).
#[inline]
fn is_protected_at(map: &WorldMap, x: i32, y: i32) -> bool {
    get_tile_at(map, x, y).is_some_and(|t| {
        (t.is_active()
            && matches!(
                t.tile_id,
                10 | 12
                    | 21
                    | 24
                    | 26
                    | 31
                    | 41
                    | 43
                    | 44
                    | 75
                    | 77
                    | 135
                    | 137
                    | 138
                    | 141
                    | 151
                    | 187
                    | 201
                    | 226
                    | 237
                    | 384
                    | 467
                    | 583..=589
            ))
            || matches!(t.wall_id, 7..=9 | 34 | 62 | 87 | 94..=99)
            || t.liquid().0 == LiquidType::Shimmer
    })
}

/// Places a framed 2x2 `Containers2` Chest (`Tile 467`, e.g. Sandstone Chest style `10`).
fn place_worldgen_chest_2(
    map: &WorldMap,
    cx: i32,
    cy: i32,
    style: u16,
    wall: WallId,
    floor_block: TileId,
) {
    let base_fx = (style * 36) as i16;
    for dx in 0..2 {
        let mut floor = solid_tile(floor_block);
        if wall.0 != 0 {
            floor.set_wall(wall);
        }
        set_tile_at(map, cx + dx, cy + 2, floor);
    }
    for dy in 0..2 {
        for dx in 0..2 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = CONTAINERS_2.0;
            tile.frame_x = base_fx + (dx * 18) as i16;
            tile.frame_y = (dy * 18) as i16;
            if wall.0 != 0 {
                tile.set_wall(wall);
            }
            set_tile_at(map, cx + dx, cy + dy, tile);
        }
    }
}

/// Constructs a complete Dungeon entrance hall and descending diagonal staircase
/// (used by the Dual Dungeons secret seed to generate a second opposite-side Dungeon).
fn build_dungeon_at(
    map: &WorldMap,
    dungeon_x: i32,
    dungeon_y: i32,
    underworld_layer: usize,
    brick: TileId,
    wall: WallId,
    step_dir_x: i32,
) {
    for dy in -10..=2 {
        for dx in -9..=9 {
            let tx = dungeon_x + dx;
            let ty = dungeon_y + dy;
            let is_edge = dx == -9 || dx == 9 || dy == -10 || dy == 2;
            let is_door = (0..=1).contains(&dy) && (dx == -9 || dx == 9);
            if is_edge && !is_door {
                set_tile_at(map, tx, ty, solid_tile(brick));
            } else {
                let mut interior = Tile::EMPTY;
                interior.set_wall(wall);
                set_tile_at(map, tx, ty, interior);
            }
        }
    }
    let start_y = (dungeon_y + 3).max(4) as usize;
    let dungeon_bottom = (start_y + 75).min(underworld_layer.saturating_sub(15));
    let mut curr_x = dungeon_x;
    for y in start_y..dungeon_bottom {
        let y_i32 = y as i32;
        if y % 2 == 0 {
            curr_x += step_dir_x;
        }
        for dx in -3..=3 {
            let tx = curr_x + dx;
            if dx == -3 || dx == 3 {
                set_tile_at(map, tx, y_i32, solid_tile(brick));
            } else {
                let mut hall = Tile::EMPTY;
                hall.set_wall(wall);
                set_tile_at(map, tx, y_i32, hall);
            }
        }
    }
}

/// Scans downward from `sea_level` at column `x` to locate the top solid seafloor Y.
fn find_ocean_floor(map: &WorldMap, x: i32, sea_level: i32, max_y: i32) -> Option<i32> {
    ((sea_level + 2)..max_y).find(|&y| get_tile_at(map, x, y).is_some_and(|t| t.is_solid()))
}

/// Places a framed 2x2 Chest (`Tile 21`) with top-left `(cx, cy)` and style index `style`,
/// ensuring a flat solid 2-tile floor beneath it.
fn place_worldgen_chest(
    map: &WorldMap,
    cx: i32,
    cy: i32,
    style: u16,
    wall: WallId,
    submerged: Option<LiquidType>,
    floor_block: TileId,
) {
    let base_fx = (style * 36) as i16;
    for dx in 0..2 {
        let mut floor = solid_tile(floor_block);
        if wall.0 != 0 {
            floor.set_wall(wall);
        }
        set_tile_at(map, cx + dx, cy + 2, floor);
    }
    for dy in 0..2 {
        for dx in 0..2 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 21;
            tile.frame_x = base_fx + (dx * 18) as i16;
            tile.frame_y = (dy * 18) as i16;
            if wall.0 != 0 {
                tile.set_wall(wall);
            }
            if let Some(liquid) = submerged {
                tile.set_liquid(liquid, 255);
            }
            set_tile_at(map, cx + dx, cy + dy, tile);
        }
    }
}

// =========================================================================
// Unit Tests
// =========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_size_dimensions() {
        assert_eq!(WorldSize::Small.dimensions(), (4200, 1200));
        assert_eq!(WorldSize::Medium.dimensions(), (6400, 1800));
        assert_eq!(WorldSize::Large.dimensions(), (8400, 2400));
        assert_eq!(
            WorldSize::Custom {
                width: 320,
                height: 180
            }
            .dimensions(),
            (320, 180)
        );
    }

    #[test]
    fn forest_generation_provides_supported_harvestable_trees_and_clear_spawn() {
        let world = generate_world(WorldGenConfig {
            seed: 1450,
            size: WorldSize::Custom {
                width: 640,
                height: 300,
            },
            difficulty: WorldDifficulty::Classic,
            crimson: false,
        });
        let mut roots = 0;
        for x in 0..640 {
            for y in 1..300 {
                let pos = TilePos::new(x, y);
                if world
                    .map
                    .get_tile(pos)
                    .is_some_and(|t| t.is_active() && t.tile_id == 5)
                    && world
                        .map
                        .get_tile(TilePos::new(x, y + 1))
                        .is_some_and(|t| t.is_active() && t.tile_id == GRASS.0)
                {
                    assert_eq!(
                        crate::trees::tree_support(&world.map, pos),
                        Some(TilePos::new(x, y + 1))
                    );
                    roots += 1;
                }
            }
        }
        assert!(roots > 0, "New forest worlds must offer wood acquisition");
        let spawn = world.header.spawn_tile;
        for dx in -1..=1 {
            for dy in -3..0 {
                assert!(!world
                    .map
                    .get_tile(TilePos::new(spawn.x + dx, spawn.y + dy))
                    .unwrap()
                    .is_active());
            }
        }
    }

    #[test]
    fn test_deterministic_worldgen() {
        let config1 = WorldGenConfig::new(
            WorldSize::Custom {
                width: 160,
                height: 100,
            },
            1337,
            false,
            WorldDifficulty::Classic,
        );
        let config2 = config1.clone();

        let world1 = generate_world(config1);
        let world2 = generate_world(config2);

        // Header metadata must be byte-identical
        assert_eq!(world1.header.world_seed, world2.header.world_seed);
        assert_eq!(world1.header.unique_id, world2.header.unique_id);
        assert_eq!(world1.header.world_id, world2.header.world_id);
        assert_eq!(world1.header.spawn_tile, world2.header.spawn_tile);
        assert_eq!(world1.header.dungeon_x, world2.header.dungeon_x);
        assert_eq!(world1.header.copper_tier_ore, world2.header.copper_tier_ore);

        // Sample tiles must match exactly
        for y in (0..100).step_by(5) {
            for x in (0..160).step_by(5) {
                let p = TilePos::new(x, y);
                assert_eq!(
                    world1.map.get_tile(p),
                    world2.map.get_tile(p),
                    "Mismatch at {:?}",
                    p
                );
            }
        }

        // A different seed produces different results
        let config_diff = WorldGenConfig::new(
            WorldSize::Custom {
                width: 160,
                height: 100,
            },
            1338,
            false,
            WorldDifficulty::Classic,
        );
        let world_diff = generate_world(config_diff);
        assert_ne!(world1.header.unique_id, world_diff.header.unique_id);
        assert_ne!(world1.header.world_id, world_diff.header.world_id);
    }

    #[test]
    fn test_world_layers_and_boundaries() {
        let config = WorldGenConfig::new(
            WorldSize::Custom {
                width: 200,
                height: 140,
            },
            9999,
            false,
            WorldDifficulty::Expert,
        );
        let world = generate_world(config);

        assert_eq!(world.header.max_tiles_x, 200);
        assert_eq!(world.header.max_tiles_y, 140);
        assert_eq!(world.header.left_world, 0);
        assert_eq!(world.header.right_world, 200 * 16);
        assert_eq!(world.header.top_world, 0);
        assert_eq!(world.header.bottom_world, 140 * 16);
        assert!(world.header.surface_layer < world.header.rock_layer);

        // Spawn point must be on solid ground with air above
        let spawn = world.header.spawn_tile;
        assert!(spawn.x >= 0 && spawn.x < 200);
        assert!(spawn.y >= 0 && spawn.y < 140);

        let ground = world.map.get_tile(spawn).expect("Ground tile must exist");
        assert!(ground.is_active(), "Spawn ground must be active");
        assert!(ground.is_solid(), "Spawn ground must be solid");

        let above = world
            .map
            .get_tile(TilePos::new(spawn.x, spawn.y - 1))
            .expect("Tile above spawn must exist");
        assert!(!above.is_active(), "Tile above spawn must be clear air");

        // Bottom layer must feature Underworld (Ash or Lava)
        let bottom_tile = world
            .map
            .get_tile(TilePos::new(100, 139))
            .expect("Bottom tile must exist");
        assert!(
            bottom_tile.is_active() || bottom_tile.liquid_amount > 0,
            "Underworld bottom must feature Ash or Lava"
        );
    }

    #[test]
    fn test_biomes_and_structures_presence() {
        let config = WorldGenConfig::new(
            WorldSize::Custom {
                width: 320,
                height: 200,
            },
            54321,
            false, // Corruption
            WorldDifficulty::Master,
        );
        let world = generate_world(config);

        let mut found_snow_ice = false;
        let mut found_sand = false;
        let mut found_jungle = false;
        let mut found_hive = false;
        let mut found_evil = false;
        let mut found_dungeon = false;
        let mut found_floating_island = false;
        let mut found_underworld = false;
        let mut found_altar = false;
        let mut found_orb = false;

        for y in 0..200 {
            for x in 0..320 {
                if let Some(t) = world.map.get_tile(TilePos::new(x, y)) {
                    if t.is_active() {
                        match t.tile_id {
                            147 | 161 => found_snow_ice = true,
                            53 | 398 | 400 => found_sand = true,
                            59 | 60 => found_jungle = true,
                            384 => found_hive = true,
                            23 | 25 => found_evil = true,
                            26 => found_altar = true,
                            31 => found_orb = true,
                            41 | 43 | 44 => found_dungeon = true,
                            189 | 196 | 202 => found_floating_island = true,
                            57 | 58 | 75 => found_underworld = true,
                            _ => {}
                        }
                    }
                }
            }
        }

        assert!(found_snow_ice, "Snow/Ice biome must be generated");
        assert!(found_sand, "Desert sand/sandstone must be generated");
        assert!(found_jungle, "Jungle mud/grass must be generated");
        assert!(found_hive, "Bee Hive must be generated in the Jungle");
        assert!(found_evil, "Evil Corruption blocks must be generated");
        assert!(found_altar, "Demon Altars must be placed in the world");
        assert!(found_orb, "Shadow Orbs must be placed in the world");
        assert!(found_dungeon, "Dungeon structure must be generated");
        assert!(
            found_floating_island,
            "Floating Island clouds/sunplate must be generated"
        );
        assert!(
            found_underworld,
            "Underworld Ash/Hellstone/Obsidian must be generated"
        );
    }

    #[test]
    fn test_evil_biome_selection_crimson_vs_corruption() {
        // Test Corruption
        let config_corrupt = WorldGenConfig::new(
            WorldSize::Custom {
                width: 200,
                height: 120,
            },
            777,
            false,
            WorldDifficulty::Classic,
        );
        let world_corrupt = generate_world(config_corrupt);
        assert!(!world_corrupt.header.crimson);

        let mut found_corrupt = false;
        let mut found_crimson = false;
        for y in 0..120 {
            for x in 0..200 {
                if let Some(t) = world_corrupt.map.get_tile(TilePos::new(x, y)) {
                    if t.is_active() {
                        if matches!(t.tile_id, 23 | 25) {
                            found_corrupt = true;
                        }
                        if matches!(t.tile_id, 199 | 203) {
                            found_crimson = true;
                        }
                    }
                }
            }
        }
        assert!(found_corrupt, "Corruption blocks must be present");
        assert!(!found_crimson, "Crimson blocks must not be present");

        // Test Crimson
        let config_crimson = WorldGenConfig::new(
            WorldSize::Custom {
                width: 200,
                height: 120,
            },
            777,
            true,
            WorldDifficulty::Classic,
        );
        let world_crimson = generate_world(config_crimson);
        assert!(world_crimson.header.crimson);

        let mut found_corrupt2 = false;
        let mut found_crimson2 = false;
        for y in 0..120 {
            for x in 0..200 {
                if let Some(t) = world_crimson.map.get_tile(TilePos::new(x, y)) {
                    if t.is_active() {
                        if matches!(t.tile_id, 23 | 25) {
                            found_corrupt2 = true;
                        }
                        if matches!(t.tile_id, 199 | 203) {
                            found_crimson2 = true;
                        }
                    }
                }
            }
        }
        assert!(
            !found_corrupt2,
            "Corruption blocks must not be present in Crimson world"
        );
        assert!(
            found_crimson2,
            "Crimson blocks must be present in Crimson world"
        );
    }

    #[test]
    fn generates_all_six_gem_deposits_in_the_caverns() {
        let world = generate_world(WorldGenConfig::new(
            WorldSize::Custom {
                width: 640,
                height: 300,
            },
            12345,
            false,
            WorldDifficulty::Classic,
        ));
        let mut counts = [0; 6];
        for y in world.header.rock_layer as i32..285 {
            for x in 0..640 {
                let tile = world.map.get_tile(TilePos::new(x, y)).unwrap();
                if tile.is_active() && (63..=68).contains(&tile.tile_id) {
                    counts[usize::from(tile.tile_id - 63)] += 1;
                }
            }
        }
        assert!(counts.iter().all(|&count| count >= 8), "{counts:?}");
    }

    #[test]
    fn test_ore_tiers_validity() {
        let config = WorldGenConfig::new(
            WorldSize::Custom {
                width: 150,
                height: 100,
            },
            12345,
            false,
            WorldDifficulty::Journey,
        );
        let world = generate_world(config);

        assert!(
            matches!(world.header.copper_tier_ore, 7 | 166),
            "Tier 1 ore must be Copper (7) or Tin (166)"
        );
        assert!(
            matches!(world.header.iron_tier_ore, 6 | 167),
            "Tier 2 ore must be Iron (6) or Lead (167)"
        );
        assert!(
            matches!(world.header.silver_tier_ore, 9 | 168),
            "Tier 3 ore must be Silver (9) or Tungsten (168)"
        );
        assert!(
            matches!(world.header.gold_tier_ore, 8 | 169),
            "Tier 4 ore must be Gold (8) or Platinum (169)"
        );
    }

    #[test]
    fn test_jungle_temple_altar_and_accessibility() {
        let config = WorldGenConfig::new(
            WorldSize::Custom {
                width: 400,
                height: 400,
            },
            54321,
            false,
            WorldDifficulty::Classic,
        );
        let world = generate_world(config);

        let mut altar_tiles = Vec::new();
        let mut door_tiles = Vec::new();
        let mut chest_tiles = Vec::new();

        for y in 0..world.map.height_tiles as i32 {
            for x in 0..world.map.width_tiles as i32 {
                if let Some(tile) = world.map.get_tile(TilePos::new(x, y)) {
                    if tile.is_active() {
                        match tile.tile_id {
                            237 => altar_tiles.push((x, y)),
                            10 if tile.wall_id == 87 => door_tiles.push((x, y)),
                            21 if tile.wall_id == 87 => chest_tiles.push((x, y)),
                            _ => {}
                        }
                    }
                }
            }
        }

        assert_eq!(
            altar_tiles.len(),
            6,
            "Lihzahrd Altar (237) should be 3x2 (6 tiles)"
        );
        assert_eq!(
            door_tiles.len(),
            3,
            "Temple entrance should have a 1x3 Lihzahrd Door (10)"
        );
        assert_eq!(
            chest_tiles.len(),
            4,
            "Temple should contain a 2x2 Lihzahrd Chest (21)"
        );

        // Verify authentic frame coordinates for Altar (3x2), Door (style 11), and Chest (style 16)
        let min_ax = altar_tiles.iter().map(|&(x, _)| x).min().unwrap();
        let min_ay = altar_tiles.iter().map(|&(_, y)| y).min().unwrap();
        for &(ax, ay) in &altar_tiles {
            let tile = world.map.get_tile(TilePos::new(ax, ay)).unwrap();
            assert_eq!(tile.frame_x, ((ax - min_ax) * 18) as i16);
            assert_eq!(tile.frame_y, ((ay - min_ay) * 18) as i16);
        }

        let min_dy = door_tiles.iter().map(|&(_, y)| y).min().unwrap();
        for &(dx, dy) in &door_tiles {
            let tile = world.map.get_tile(TilePos::new(dx, dy)).unwrap();
            assert_eq!(tile.frame_x, 0);
            assert!(
                tile.frame_y >= 594,
                "Lihzahrd Door should use style 11 (frame_y >= 594)"
            );
            assert_eq!(tile.frame_y, (594 + (dy - min_dy) * 18) as i16);
        }

        let min_cx = chest_tiles.iter().map(|&(x, _)| x).min().unwrap();
        let min_cy = chest_tiles.iter().map(|&(_, y)| y).min().unwrap();
        for &(cx, cy) in &chest_tiles {
            let tile = world.map.get_tile(TilePos::new(cx, cy)).unwrap();
            assert!(
                tile.frame_x >= 576,
                "Lihzahrd Chest should use style 16 (frame_x >= 576)"
            );
            assert_eq!(tile.frame_x, (576 + (cx - min_cx) * 18) as i16);
            assert_eq!(tile.frame_y, ((cy - min_cy) * 18) as i16);
        }

        let temple_chest = world
            .chests
            .iter()
            .find(|chest| chest.x == min_cx && chest.y == min_cy)
            .expect("GeneratedWorld.chests should contain the Jungle Temple Lihzahrd Chest");
        assert!(
            temple_chest.items.contains(&(1293, 3)),
            "Lihzahrd Chest should contain 3 Lihzahrd Power Cells (1293)"
        );
        assert!(
            temple_chest.items.contains(&(499, 5)),
            "Lihzahrd Chest should contain 5 Greater Healing Potions (499)"
        );
        assert!(
            temple_chest.items.contains(&(73, 5)),
            "Lihzahrd Chest should contain 5 Gold Coins (73)"
        );

        // Verify entrance corridor accessibility on both sides of the door
        for &(dx, dy) in &door_tiles {
            let left_open = world
                .map
                .get_tile(TilePos::new(dx - 1, dy))
                .map(|t| !t.is_active())
                .unwrap_or(false);
            let right_open = world
                .map
                .get_tile(TilePos::new(dx + 1, dy))
                .map(|t| !t.is_active())
                .unwrap_or(false);
            assert!(
                left_open && right_open,
                "Door tile at ({dx}, {dy}) should be accessible from both sides"
            );
        }
    }

    #[test]
    fn test_underworld_houses_contain_hellforge() {
        let config = WorldGenConfig::new(
            WorldSize::Custom {
                width: 400,
                height: 400,
            },
            77777,
            false,
            WorldDifficulty::Classic,
        );
        let world = generate_world(config);

        let underworld_start = ((world.map.height_tiles as f64) * 0.85).round() as i32;
        let mut origins = Vec::new();
        let mut total_hellforge_tiles = 0usize;

        for y in underworld_start..world.map.height_tiles as i32 {
            for x in 0..world.map.width_tiles as i32 {
                if let Some(tile) = world.map.get_tile(TilePos::new(x, y)) {
                    if tile.is_active() && tile.tile_id == HELLFORGE.0 {
                        total_hellforge_tiles += 1;
                        if tile.frame_x == 0 && tile.frame_y == 0 {
                            origins.push((x, y));
                        }
                    }
                }
            }
        }

        assert!(
            origins.len() >= 2,
            "Underworld ruined houses must contain at least 2 framed 3x2 Hellforges, found {}",
            origins.len()
        );
        assert_eq!(
            total_hellforge_tiles,
            origins.len() * 6,
            "Every Hellforge must occupy an exact 3x2 (6-tile) footprint"
        );

        for (ox, oy) in origins {
            for dy in 0..2i32 {
                for dx in 0..3i32 {
                    let tile = world
                        .map
                        .get_tile(TilePos::new(ox + dx, oy + dy))
                        .expect("Hellforge sub-tile must exist");
                    assert!(tile.is_active());
                    assert_eq!(tile.tile_id, HELLFORGE.0);
                    assert_eq!(tile.frame_x, (dx * 18) as i16);
                    assert_eq!(tile.frame_y, (dy * 18) as i16);
                    assert_eq!(tile.wall_id, OBSIDIAN_BRICK_WALL.0);
                }
            }
            for dx in 0..3i32 {
                let floor = world
                    .map
                    .get_tile(TilePos::new(ox + dx, oy + 2))
                    .expect("Floor under Hellforge must exist");
                assert!(floor.is_active());
                assert_eq!(floor.tile_id, OBSIDIAN_BRICK.0);
            }
        }
    }

    #[test]
    fn test_evil_biome_generates_reachable_orbs_hearts_altars_and_mushrooms() {
        for (crimson, seed, expected_style, expected_plant) in [
            (false, "CorruptionReachableCheck", 0i16, 24u16),
            (true, "CrimsonReachableCheck", 1i16, 201u16),
        ] {
            let config = WorldGenConfig::from_seed_str(
                WorldSize::Custom {
                    width: 640,
                    height: 640,
                },
                seed,
                crimson,
                WorldDifficulty::Classic,
            );
            let world = generate_world(config);

            let mut orb_origins = 0usize;
            let mut altar_origins = 0usize;
            let mut evil_mushrooms = 0usize;

            for y in 0..world.map.height_tiles as i32 {
                for x in 0..world.map.width_tiles as i32 {
                    if let Some(tile) = world.map.get_tile(TilePos::new(x, y)) {
                        if !tile.is_active() {
                            continue;
                        }
                        if tile.tile_id == SHADOW_ORB_OR_HEART.0
                            && tile.frame_x == expected_style * 36
                            && tile.frame_y == 0
                        {
                            orb_origins += 1;
                        } else if tile.tile_id == 26
                            && tile.frame_y == 0
                            && (tile.frame_x == 0 || tile.frame_x == 54)
                        {
                            altar_origins += 1;
                        } else if tile.tile_id == expected_plant {
                            evil_mushrooms += 1;
                        }
                    }
                }
            }

            assert!(
                orb_origins >= 6,
                "Expected >= 6 reachable Shadow Orbs/Crimson Hearts (crimson={}), found {}",
                crimson,
                orb_origins
            );
            assert!(
                altar_origins >= 3,
                "Expected >= 3 Demon/Crimson Altars (crimson={}), found {}",
                crimson,
                altar_origins
            );
            assert!(
                evil_mushrooms >= 6,
                "Expected >= 6 natural Vile/Vicious Mushrooms (crimson={}), found {}",
                crimson,
                evil_mushrooms
            );
        }
    }

    #[test]
    fn test_overhaul_biomes_oceans_aether_mushroom_cabins_living_tree_and_details() {
        let world = generate_world(WorldGenConfig::new(
            WorldSize::Custom {
                width: 640,
                height: 400,
            },
            14502026,
            false,
            WorldDifficulty::Expert,
        ));

        let mut shimmer_tiles = 0usize;
        let mut aetherium_tiles = 0usize;
        let mut mushroom_grass = 0usize;
        let mut glowing_mushrooms = 0usize;
        let mut living_wood = 0usize;
        let mut leaf_blocks = 0usize;
        let mut granite_blocks = 0usize;
        let mut marble_blocks = 0usize;
        let mut pot_tiles = 0usize;
        let mut cobweb_tiles = 0usize;
        let mut track_tiles = 0usize;

        for y in 0..400 {
            for x in 0..640 {
                let Some(t) = world.map.get_tile(TilePos::new(x, y)) else {
                    continue;
                };
                if t.liquid().0 == LiquidType::Shimmer && t.liquid_amount > 0 {
                    shimmer_tiles += 1;
                }
                if t.is_active() {
                    match t.tile_id {
                        659 => aetherium_tiles += 1,
                        70 => mushroom_grass += 1,
                        71 | 72 => glowing_mushrooms += 1,
                        191 => living_wood += 1,
                        192 => leaf_blocks += 1,
                        368 => granite_blocks += 1,
                        367 => marble_blocks += 1,
                        28 => pot_tiles += 1,
                        51 => cobweb_tiles += 1,
                        314 => track_tiles += 1,
                        _ => {}
                    }
                }
            }
        }

        // Pass 10c: 2 submerged Water Chests with Flipper (187), Breathing Reed (186), Water Walking Boots (863)
        let water_chests: Vec<_> = world
            .chests
            .iter()
            .filter(|c| c.name == "Water Chest")
            .collect();
        assert_eq!(water_chests.len(), 2, "Expected 2 Ocean Water Chests");
        assert!(water_chests
            .iter()
            .any(|c| c.items.iter().any(|&(id, _)| id == 187)));
        assert!(water_chests
            .iter()
            .any(|c| c.items.iter().any(|&(id, _)| id == 186)));
        assert!(water_chests
            .iter()
            .any(|c| c.items.iter().any(|&(id, _)| id == 863)));
        for wc in &water_chests {
            let t = world.map.get_tile(TilePos::new(wc.x, wc.y)).unwrap();
            assert_eq!(t.tile_id, 21);
            assert_eq!(t.liquid().0, LiquidType::Water);
        }

        // Pass 10d: The Aether Shimmer pool + Aetherium accent blocks
        assert!(
            shimmer_tiles >= 10,
            "Aether must contain a Shimmer pool (found {shimmer_tiles})"
        );
        assert!(
            aetherium_tiles >= 5,
            "Aether shell must contain Aetherium blocks"
        );

        // Pass 10e: Glowing Mushroom Biome + Mushroom Chest
        assert!(
            mushroom_grass >= 10,
            "Glowing Mushroom biome must have Mushroom Grass"
        );
        assert!(
            glowing_mushrooms >= 3,
            "Glowing Mushroom biome must have Glowing Mushrooms"
        );
        assert!(
            world.chests.iter().any(|c| c.name == "Mushroom Chest"),
            "Glowing Mushroom biome must contain a Mushroom Chest"
        );

        // Pass 10f: 6+ Underground Cabins with Gold/Frozen/Ivy Chests & iconic loot
        let cabin_chests: Vec<_> = world
            .chests
            .iter()
            .filter(|c| matches!(c.name.as_str(), "Gold Chest" | "Frozen Chest" | "Ivy Chest"))
            .collect();
        assert!(
            cabin_chests.len() >= 6,
            "Expected >= 6 Underground Cabin chests, found {}",
            cabin_chests.len()
        );
        for expected_item in [54u16, 53, 50, 49, 43] {
            assert!(
                cabin_chests
                    .iter()
                    .any(|c| c.items.iter().any(|&(id, _)| id == expected_item)),
                "Underground Cabins should contain iconic loot item {expected_item}"
            );
        }

        // Pass 10g: Living Tree, Granite & Marble pockets, Pots, Cobwebs & Minecart Track
        assert!(
            living_wood >= 20,
            "Living Tree must contain Living Wood (191)"
        );
        assert!(
            leaf_blocks >= 15,
            "Living Tree must contain Leaf Blocks (192)"
        );
        assert!(
            world.chests.iter().any(|c| c.name == "Living Wood Chest"),
            "Living Tree must contain a Living Wood Chest"
        );
        assert!(
            granite_blocks >= 15,
            "Cavern must contain Granite pocket (368)"
        );
        assert!(
            marble_blocks >= 15,
            "Cavern must contain Marble pocket (367)"
        );
        assert!(pot_tiles >= 4, "Underground must contain Pots (28)");
        assert!(cobweb_tiles >= 6, "Underground must contain Cobwebs (51)");
        assert!(
            track_tiles >= 10,
            "Underground must contain Minecart Track (314)"
        );
    }

    #[test]
    fn test_deep_worldgen_6_passes_structures_traps_and_chests() {
        let world = generate_world(WorldGenConfig::new(
            WorldSize::Custom {
                width: 640,
                height: 400,
            },
            1450999,
            false,
            WorldDifficulty::Classic,
        ));

        let mut hardened_sand = 0usize;
        let mut sandstone = 0usize;
        let mut desert_fossil = 0usize;
        let mut sandstone_brick = 0usize;
        let mut spider_wall = 0usize;
        let mut dart_traps = 0usize;
        let mut boulders = 0usize;
        let mut explosives = 0usize;
        let mut pressure_plates = 0usize;
        let mut red_wires = 0usize;
        let mut gem_counts = [0usize; 6];
        let mut inland_surface_water = 0usize;

        let ocean_w = (640 / 12).clamp(25, 360);
        let surf_hi = (world.header.surface_layer as i32) + 25;

        for y in 0..400 {
            for x in 0..640 {
                let Some(t) = world.map.get_tile(TilePos::new(x, y)) else {
                    continue;
                };
                if t.wall_id == SPIDER_WALL_UNSAFE.0 {
                    spider_wall += 1;
                }
                if (t.wire_flags & WireColor::Red.mask()) != 0 {
                    red_wires += 1;
                }
                if y < surf_hi
                    && x > ocean_w + 10
                    && x < 640 - ocean_w - 10
                    && t.liquid().0 == LiquidType::Water
                    && t.liquid_amount > 0
                {
                    inland_surface_water += 1;
                }
                if t.is_active() {
                    match t.tile_id {
                        397 => hardened_sand += 1,
                        396 => sandstone += 1,
                        404 => desert_fossil += 1,
                        151 => sandstone_brick += 1,
                        137 => dart_traps += 1,
                        138 => boulders += 1,
                        141 => explosives += 1,
                        135 => pressure_plates += 1,
                        63..=68 => gem_counts[usize::from(t.tile_id - 63)] += 1,
                        _ => {}
                    }
                }
            }
        }

        // 1. Underground Desert Oval + Sandstone Chest
        assert!(
            hardened_sand >= 20,
            "Underground Desert must contain Hardened Sand (397)"
        );
        assert!(
            sandstone >= 40,
            "Underground Desert must contain Sandstone (396)"
        );
        assert!(
            desert_fossil >= 5,
            "Underground Desert must contain Desert Fossil (404)"
        );
        assert!(
            world.chests.iter().any(|c| c.name == "Sandstone Chest"),
            "Underground Desert must contain a Sandstone Chest"
        );

        // 2. Desert Pyramid + Pyramid Gold Chest
        assert!(
            sandstone_brick >= 40,
            "Desert Pyramid must contain Sandstone Brick (151)"
        );
        let pyr_chest = world
            .chests
            .iter()
            .find(|c| c.name == "Pyramid Gold Chest")
            .expect("Desert Pyramid must contain a Pyramid Gold Chest");
        assert!(
            pyr_chest
                .items
                .iter()
                .any(|&(id, _)| matches!(id, 934 | 857 | 848)),
            "Pyramid chest must contain Flying Carpet, Sandstorm in a Bottle, or Pharaoh vanity"
        );

        // 3. Spider Caves + Web Covered Chest (Web Slinger 939)
        assert!(
            spider_wall >= 40,
            "Spider Caves must contain Spider Wall (62)"
        );
        let web_chest = world
            .chests
            .iter()
            .find(|c| c.name == "Web Covered Chest")
            .expect("Spider Caves must contain a Web Covered Chest");
        assert!(web_chest.items.iter().any(|&(id, _)| id == 939));

        // 4. Dead Man's Chests & Underground Traps (wired)
        assert!(
            world.chests.iter().any(|c| c.name == "Dead Man's Chest"),
            "World must contain at least one Dead Man's Chest"
        );
        assert!(dart_traps >= 2, "Must generate wired Dart Traps (137)");
        assert!(boulders >= 4, "Must generate wired Boulders (138)");
        assert!(
            explosives >= 1,
            "Dead Man's Chest must wire Explosives (141)"
        );
        assert!(
            pressure_plates >= 4,
            "Must generate standalone Pressure Plates (135)"
        );
        assert!(red_wires >= 12, "Traps must be wired with Red Wire");

        // 5. Gem Caves & Cavern Gems (all 6 gems present)
        assert!(
            gem_counts.iter().all(|&c| c >= 8),
            "All 6 gem tiles (63..=68) must be richly generated: {gem_counts:?}"
        );

        // 6. Surface Lakes
        assert!(
            inland_surface_water >= 15,
            "Surface Lakes must carve natural inland surface water basins (found {inland_surface_water})"
        );
    }

    #[test]
    fn test_secret_seeds_real_worldgen_mutations() {
        let sz = WorldSize::Custom {
            width: 320,
            height: 200,
        };

        // 1. Drunk World ("05162020"): BOTH Corruption & Crimson + BOTH ore tiers
        let drunk = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "05162020",
            false,
            WorldDifficulty::Classic,
        ));
        let (mut has_corrupt, mut has_crimson, mut has_copper, mut has_tin) =
            (false, false, false, false);
        for y in 0..200 {
            for x in 0..320 {
                if let Some(t) = drunk.map.get_tile(TilePos::new(x, y)) {
                    if t.is_active() {
                        match t.tile_id {
                            23 | 25 => has_corrupt = true,
                            199 | 203 => has_crimson = true,
                            7 => has_copper = true,
                            166 => has_tin = true,
                            _ => {}
                        }
                    }
                }
            }
        }
        assert!(
            has_corrupt && has_crimson,
            "Drunk World must generate BOTH evils"
        );
        assert!(
            has_copper && has_tin,
            "Drunk World must generate BOTH Copper and Tin"
        );

        // 2. Not the Bees ("not the bees"): abundant Hive/Honey/Jungle + Liquid Honey
        let bees = generate_world(
            WorldGenConfig::new(sz, 0, false, WorldDifficulty::Classic)
                .with_secret_seed_str("not the bees"),
        );
        let (mut hive_tiles, mut honey_liquid) = (0usize, 0usize);
        for y in 0..200 {
            for x in 0..320 {
                if let Some(t) = bees.map.get_tile(TilePos::new(x, y)) {
                    if t.is_active() && matches!(t.tile_id, 384 | 229 | 230) {
                        hive_tiles += 1;
                    }
                    if t.liquid().0 == LiquidType::Honey && t.liquid_amount > 0 {
                        honey_liquid += 1;
                    }
                }
            }
        }
        assert!(
            hive_tiles >= 500,
            "Not the Bees must convert world to Hive/Honey"
        );
        assert!(
            honey_liquid >= 50,
            "Not the Bees must convert water to Liquid Honey"
        );

        // 3. Don't Dig Up / Remix ("dontdigup"): Underworld spawn
        let remix = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "dontdigup",
            false,
            WorldDifficulty::Classic,
        ));
        assert!(
            remix.header.spawn_tile.y as f64 > remix.header.rock_layer,
            "Remix seed must place spawn in the Underworld (got y={})",
            remix.header.spawn_tile.y
        );

        // 4. No Traps ("no traps"): dramatically more traps & Dead Man's Chests than normal world
        let normal = generate_world(WorldGenConfig::new(
            sz,
            4242,
            false,
            WorldDifficulty::Classic,
        ));
        let no_traps = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "no traps",
            false,
            WorldDifficulty::Classic,
        ));
        let count_traps = |w: &GeneratedWorld| -> usize {
            let mut n = 0;
            for y in 0..w.map.height_tiles as i32 {
                for x in 0..w.map.width_tiles as i32 {
                    if w.map.get_tile(TilePos::new(x, y)).is_some_and(|t| {
                        t.is_active() && matches!(t.tile_id, 135 | 137 | 138 | 141)
                    }) {
                        n += 1;
                    }
                }
            }
            n
        };
        assert!(
            count_traps(&no_traps) > count_traps(&normal) * 2,
            "No Traps seed must spawn far more traps than a normal world ({} vs {})",
            count_traps(&no_traps),
            count_traps(&normal)
        );

        // 5. Skyblock ("skyblock"): sparse floating islands strictly below 10% density
        let skyblock = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "skyblock",
            false,
            WorldDifficulty::Classic,
        ));
        let sb_cond = crate::special::scan_world_conditions(&skyblock.map);
        assert!(
            sb_cond.below_skyblock_threshold(&skyblock.map),
            "Skyblock world must stay below 10% active tile density (active={})",
            sb_cond.active_tiles
        );
        assert!(skyblock
            .map
            .get_tile(skyblock.header.spawn_tile)
            .is_some_and(|t| t.is_solid()));

        // 6. Dual Dungeons ("dual dungeons"): Dungeon brick/wall structures on BOTH halves of the map!
        let dual = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "dual dungeons",
            false,
            WorldDifficulty::Classic,
        ));
        let (mut left_dungeon, mut right_dungeon) = (0usize, 0usize);
        for y in 0..200 {
            for x in 0..320 {
                if dual
                    .map
                    .get_tile(TilePos::new(x, y))
                    .is_some_and(|t| t.is_active() && matches!(t.tile_id, 41 | 43 | 44))
                {
                    if x < 160 {
                        left_dungeon += 1;
                    } else {
                        right_dungeon += 1;
                    }
                }
            }
        }
        assert!(
            left_dungeon >= 40 && right_dungeon >= 40,
            "Dual Dungeons must generate Dungeons on both halves (left={left_dungeon}, right={right_dungeon})"
        );

        // 7. Get Fixed Boi / Zenith ("getfixedboi"): composite of Drunk + FTW + Celebration + Remix + No Traps!
        let zenith = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "getfixedboi",
            false,
            WorldDifficulty::Classic,
        ));
        assert!(
            zenith.header.spawn_tile.y as f64 > zenith.header.rock_layer,
            "Zenith must inherit Remix underworld spawn"
        );
        assert_eq!(
            zenith.header.game_mode,
            WorldDifficulty::Expert as i32,
            "Zenith must inherit FTW difficulty bump"
        );
        let (mut z_corrupt, mut z_crimson, mut z_painted, mut z_crispy) =
            (false, false, false, false);
        for y in 0..200 {
            for x in 0..320 {
                if let Some(t) = zenith.map.get_tile(TilePos::new(x, y)) {
                    if t.is_active() {
                        if matches!(t.tile_id, 23 | 25) {
                            z_corrupt = true;
                        }
                        if matches!(t.tile_id, 199 | 203) {
                            z_crimson = true;
                        }
                        if matches!(t.tile_color, 7 | 10 | 12) {
                            z_painted = true;
                        }
                        if t.tile_id == CRISPY_HONEY_BLOCK.0 {
                            z_crispy = true;
                        }
                    }
                }
            }
        }
        assert!(
            z_corrupt && z_crimson,
            "Zenith must include Drunk dual evils"
        );
        assert!(z_painted, "Zenith must include Celebration painted surface");
        assert!(z_crispy, "Zenith must include FTW/Bees Crispy Honey");

        // 8. Celebrationmk10 (ocean spawn), Vampire (underground spawn), Infected (surface evil), Team Spawns
        let celeb = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "celebrationmk10",
            false,
            WorldDifficulty::Classic,
        ));
        assert!(
            celeb.header.spawn_tile.x < 80,
            "Celebrationmk10 must spawn near Ocean beach"
        );

        let vamp = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "vampire",
            false,
            WorldDifficulty::Classic,
        ));
        assert!(
            vamp.header.spawn_tile.y as f64 > vamp.header.surface_layer,
            "Vampire seed must spawn underground"
        );

        let infected = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "purify this",
            false,
            WorldDifficulty::Classic,
        ));
        let mut inf_evil = 0usize;
        for x in 40..280 {
            for y in 0..120 {
                if infected
                    .map
                    .get_tile(TilePos::new(x, y))
                    .is_some_and(|t| t.is_active() && matches!(t.tile_id, 23 | 25))
                {
                    inf_evil += 1;
                }
            }
        }
        assert!(
            inf_evil >= 400,
            "Infected seed must heavily corrupt surface"
        );

        let team = generate_world(WorldGenConfig::from_seed_str(
            sz,
            "team spawns",
            false,
            WorldDifficulty::Classic,
        ));
        assert_eq!(
            team.header.max_tiles_x, 320,
            "Team Spawns world must generate cleanly"
        );
    }

    #[test]
    fn test_pass4_worldgen_microstructures_skyware_shrine_biome_shadow_gem_trees() {
        let world = generate_world(WorldGenConfig::new(
            WorldSize::Custom {
                width: 640,
                height: 400,
            },
            1450444,
            false,
            WorldDifficulty::Classic,
        ));

        // 1. Floating Islands + Skyware Chests with authentic Skyware loot pool
        let skyware_chests: Vec<_> = world
            .chests
            .iter()
            .filter(|c| c.name == "Skyware Chest")
            .collect();
        assert!(
            skyware_chests.len() >= 2,
            "Expected >= 2 Floating Island Skyware Chests, found {}",
            skyware_chests.len()
        );
        for sc in &skyware_chests {
            let t = world.map.get_tile(TilePos::new(sc.x, sc.y)).unwrap();
            assert!(t.is_active() && t.tile_id == 21 && t.frame_x == 13 * 36);
            assert!(sc
                .items
                .iter()
                .any(|&(id, _)| matches!(id, 65 | 159 | 158 | 4978 | 2219)));
        }

        // 2. Enchanted Sword Shrine (Tile 187, style 17 -> frame_x 918..=954, 3x2) + mineable drop (989 or 4144)
        let mut sword_shrine_origins = Vec::new();
        let mut gem_tree_tiles = 0usize;
        for y in 0..400 {
            for x in 0..640 {
                let Some(t) = world.map.get_tile(TilePos::new(x, y)) else {
                    continue;
                };
                if !t.is_active() {
                    continue;
                }
                if t.tile_id == 187 && t.frame_x == 918 && t.frame_y == 0 {
                    sword_shrine_origins.push(TilePos::new(x, y));
                }
                if (583..=589).contains(&t.tile_id) {
                    gem_tree_tiles += 1;
                }
            }
        }
        assert!(
            !sword_shrine_origins.is_empty(),
            "Generated world must contain an Enchanted Sword Shrine (Tile 187, style 17)"
        );
        let shrine_origin = sword_shrine_origins[0];
        for dy in 0..2 {
            for dx in 0..3 {
                let st = world
                    .map
                    .get_tile(TilePos::new(shrine_origin.x + dx, shrine_origin.y + dy))
                    .unwrap();
                assert!(st.is_active());
                assert_eq!(st.tile_id, 187);
                assert_eq!(st.frame_x, (918 + dx * 18) as i16);
                assert_eq!(st.frame_y, (dy * 18) as i16);
            }
        }
        let mut miner = crate::interaction::TileInteractionManager::new();
        let shrine_drop = miner
            .mine_tile(&world.map, shrine_origin, 35, 0)
            .expect("Mining Sword in Stone must drop Enchanted Sword (989) or Terragrim (4144)");
        assert!(matches!(shrine_drop.0 .0, 989 | 4144));

        // 3. All 6 Dungeon Biome Chests (Jungle 1156, Corruption 1571, Crimson 1569, Hallow 1260, Frozen 1572, Desert 4607)
        for (chest_name, expected_weapon, expected_tile) in [
            ("Dungeon Jungle Chest", 1156u16, 21u16),
            ("Dungeon Corruption Chest", 1571, 21),
            ("Dungeon Crimson Chest", 1569, 21),
            ("Dungeon Hallowed Chest", 1260, 21),
            ("Dungeon Frozen Chest", 1572, 21),
            ("Dungeon Desert Chest", 4607, 467),
        ] {
            let bc = world
                .chests
                .iter()
                .find(|c| c.name == chest_name)
                .unwrap_or_else(|| panic!("Missing {chest_name} in Dungeon"));
            assert!(
                bc.items.iter().any(|&(id, _)| id == expected_weapon),
                "{chest_name} must contain weapon {expected_weapon}"
            );
            let t = world.map.get_tile(TilePos::new(bc.x, bc.y)).unwrap();
            assert!(t.is_active() && t.tile_id == expected_tile);
        }

        // 4. Underworld Shadow Chests with authentic Shadow Chest loot pool
        let shadow_chests: Vec<_> = world
            .chests
            .iter()
            .filter(|c| c.name == "Shadow Chest")
            .collect();
        assert!(
            shadow_chests.len() >= 2,
            "Expected >= 2 Underworld Shadow Chests, found {}",
            shadow_chests.len()
        );
        for sc in &shadow_chests {
            let t = world.map.get_tile(TilePos::new(sc.x, sc.y)).unwrap();
            assert!(t.is_active() && t.tile_id == 21 && t.frame_x == 4 * 36);
            assert!(sc
                .items
                .iter()
                .any(|&(id, _)| matches!(id, 220 | 274 | 218 | 112 | 3019)));
        }

        // 5. Gem Trees (Tile 583..=589) inside Cavern Gem Caves
        assert!(
            gem_tree_tiles >= 6,
            "Cavern Gem Caves must contain Gem Trees (Tile 583..=589), found {gem_tree_tiles}"
        );
    }
}
