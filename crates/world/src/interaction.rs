//! Interactive block mining, hardness tables, tile damage accumulation, and placement rules.

use crate::registry::TileRegistry;
use crate::tile::Tile;
use crate::tile_framing::{compute_tile_frame, is_frame_important};
use crate::world_map::WorldMap;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use terraria_core::constants::TILE_SIZE;
use terraria_core::prelude::{ItemId, TileId, TilePos, WorldPos, AABB};

/// Terraria vertical world elevation layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldLayer {
    Sky,
    Surface,
    Underground,
    Caverns,
    Underworld,
}

/// Resolves the depth layer according to world header surface and rock layer thresholds.
pub fn get_world_layer(tile_y: i32, surface_layer: f64, rock_layer: f64, max_y: i32) -> WorldLayer {
    let surf = surface_layer as i32;
    let rock = rock_layer as i32;
    if tile_y < surf - 150 {
        WorldLayer::Sky
    } else if tile_y < surf {
        WorldLayer::Surface
    } else if tile_y < rock {
        WorldLayer::Underground
    } else if tile_y < max_y - 200 {
        WorldLayer::Caverns
    } else {
        WorldLayer::Underworld
    }
}

/// Returns the minimum pickaxe power percentage required to damage a tile.
pub fn get_min_pickaxe_power(tile_id: u16) -> i32 {
    let legacy = match tile_id {
        // Dirt, Mud, Plants, Torches, Wood, Platforms, Bottles, Candles, Anvil, Work Bench (0%)
        0 | 2 | 3 | 4 | 10 | 11 | 13 | 16 | 18 | 19 | 28 | 30 | 40 | 49 | 51 | 53 | 60 | 70
        | 109 | 112 | 372 | 646 => 0,
        // Starter pickaxes reach iron and lead for the first upgrade.
        1 | 6 | 7 | 63..=68 | 166 | 167 => 35,
        // Iron-tier and silver-tier tools unlock the next ore tier.
        9 | 168 => 40,
        8 | 169 => 45,
        37 => 50,
        // Demonite Ore, Obsidian, Crimtane Ore (55%)
        22 | 56 | 204 => 55,
        // Ebonstone, Dungeon Bricks, Crimstone, Pearlstone, Hellstone (65%)
        25 | 41 | 43 | 44 | 58 | 117 | 203 => 65,
        // Cobalt Ore, Palladium Ore (100%)
        107 | 221 => 100,
        // Mythril Ore, Orichalcum Ore (110%)
        108 | 222 => 110,
        // Adamantite Ore, Titanium Ore (150%)
        111 | 223 => 150,
        // Chlorophyte Ore (200%)
        211 => 200,
        // Lihzahrd Brick (210%)
        226 => 210,
        _ => 0,
    };
    legacy.max(i32::from(
        crate::tile_object_catalog::tile_min_pickaxe_power(tile_id),
    ))
}

/// Tiered hardmode ore blessings yielded from smashing Demon/Crimson Altars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HardmodeOreBlessing {
    Cobalt,
    Palladium,
    Mythril,
    Orichalcum,
    Adamantite,
    Titanium,
}

impl HardmodeOreBlessing {
    pub fn tier(&self) -> u8 {
        match self {
            Self::Cobalt | Self::Palladium => 1,
            Self::Mythril | Self::Orichalcum => 2,
            Self::Adamantite | Self::Titanium => 3,
        }
    }

    pub fn ore_tile(&self) -> TileId {
        match self {
            Self::Cobalt => TileId(107),
            Self::Palladium => TileId(221),
            Self::Mythril => TileId(108),
            Self::Orichalcum => TileId(222),
            Self::Adamantite => TileId(111),
            Self::Titanium => TileId(223),
        }
    }

    /// Canonical announcement message displayed when the blessing occurs.
    pub fn blessing_message(&self) -> &'static str {
        match self {
            Self::Cobalt => "Your world has been blessed with Cobalt!",
            Self::Palladium => "Your world has been blessed with Palladium!",
            Self::Mythril => "Your world has been blessed with Mythril!",
            Self::Orichalcum => "Your world has been blessed with Orichalcum!",
            Self::Adamantite => "Your world has been blessed with Adamantite!",
            Self::Titanium => "Your world has been blessed with Titanium!",
        }
    }
}

/// Result of smashing a Demon or Crimson Altar (`Tile 26`) with a Pwnhammer in Hardmode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AltarSmashResult {
    pub altar_pos: TilePos,
    pub altars_smashed_count: u32,
    pub tier: u8,
    pub blessing: HardmodeOreBlessing,
    pub ore_tile: TileId,
    pub spawn_wraith: bool,
}

impl AltarSmashResult {
    #[inline]
    pub fn message(&self) -> &'static str {
        self.blessing.blessing_message()
    }
}

/// Outcome of breaking a Hive block (`Tile 225`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HiveBreakEvent {
    pub pos: TilePos,
    pub spawn_honey: bool,
    pub spawn_bee: bool,
}

impl HiveBreakEvent {
    /// Deterministic roll for honey liquid and bee release based on pos and a seed.
    pub fn roll(pos: TilePos, seed: u64) -> Self {
        let mut h = seed
            ^ (pos.x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (pos.y as u64).rotate_left(32);
        h ^= h >> 30;
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 27;
        h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
        h ^= h >> 31;

        let roll = h % 100;
        let spawn_honey = roll.is_multiple_of(2);
        let spawn_bee = roll.is_multiple_of(5);
        Self {
            pos,
            spawn_honey,
            spawn_bee,
        }
    }
}

/// Manages tile mining progress, block durability, and authentic drop tables.
#[derive(Default)]
pub struct TileInteractionManager {
    /// Accumulated mining damage per tile coordinate [0..100%].
    pub damage_map: HashMap<TilePos, i32>,
    /// Additional furniture detached by a mined support tile; the application drains these.
    pub detached_drops: Vec<(TilePos, ItemId)>,
    /// Set to true whenever a Queen Bee Larva (`Tile 231`) is broken.
    pub queen_bee_larva_broken: bool,
    /// Pending Queen Bee spawn requests (origin tile positions) emitted on Larva break.
    pub pending_queen_bee_spawns: Vec<TilePos>,
    /// Pending Hive block break events (for honey / bee release).
    pub pending_hive_breaks: Vec<HiveBreakEvent>,
    /// Underworld minimum Y elevation threshold for Hellstone lava spawning (if None, dynamic based on world height).
    pub underworld_min_y: Option<i32>,
    /// Total Demon/Crimson Altars smashed in the world.
    pub altars_smashed: u32,
    /// Preferred Tier 1 blessing ore (Cobalt 107 vs Palladium 221).
    pub tier1_ore: Option<TileId>,
    /// Preferred Tier 2 blessing ore (Mythril 108 vs Orichalcum 222).
    pub tier2_ore: Option<TileId>,
    /// Preferred Tier 3 blessing ore (Adamantite 111 vs Titanium 223).
    pub tier3_ore: Option<TileId>,
    /// History of completed altar smash blessings.
    pub pending_altar_smashes: Vec<AltarSmashResult>,
}

impl TileInteractionManager {
    pub fn new() -> Self {
        Self {
            damage_map: HashMap::new(),
            detached_drops: Vec::new(),
            queen_bee_larva_broken: false,
            pending_queen_bee_spawns: Vec::new(),
            pending_hive_breaks: Vec::new(),
            underworld_min_y: None,
            altars_smashed: 0,
            tier1_ore: None,
            tier2_ore: None,
            tier3_ore: None,
            pending_altar_smashes: Vec::new(),
        }
    }

    /// Breaks a Queen Bee Larva (`Tile 231`) at `pos`, clearing its entire 3x3 footprint,
    /// setting `queen_bee_larva_broken = true`, and enqueueing the top-left origin for Queen Bee spawning.
    pub fn break_larva_at(&mut self, world: &WorldMap, pos: TilePos) -> bool {
        let Some(tile) = world
            .get_tile(pos)
            .filter(|t| t.is_active() && t.tile_id == 231)
        else {
            return false;
        };
        let fx = tile.frame_x.max(0) as i32;
        let fy = tile.frame_y.max(0) as i32;
        let origin = TilePos::new(pos.x - (fx / 18) % 3, pos.y - (fy / 18) % 3);
        for dy in 0..3 {
            for dx in 0..3 {
                let p = TilePos::new(origin.x + dx, origin.y + dy);
                if let Some(mut t) = world.get_tile(p) {
                    if t.is_active() && t.tile_id == 231 {
                        t.set_active(false);
                        t.tile_id = 0;
                        t.frame_x = -1;
                        t.frame_y = -1;
                        world.set_tile(p, t);
                    }
                }
            }
        }
        self.damage_map.remove(&pos);
        self.queen_bee_larva_broken = true;
        self.pending_queen_bee_spawns.push(origin);
        true
    }

    /// Drains one pending Queen Bee spawn request if any.
    pub fn take_queen_bee_spawn(&mut self) -> Option<TilePos> {
        let spawn = self.pending_queen_bee_spawns.pop();
        if self.pending_queen_bee_spawns.is_empty() {
            self.queen_bee_larva_broken = false;
        }
        spawn
    }

    /// Exposes a deterministic hook for Hive block break (`Tile 225`) that rolls honey and bee release.
    pub fn roll_hive_break(&mut self, pos: TilePos, seed: u64) -> HiveBreakEvent {
        let event = HiveBreakEvent::roll(pos, seed);
        self.pending_hive_breaks.push(event);
        event
    }

    /// Drains one pending Hive break event if any.
    pub fn take_hive_break(&mut self) -> Option<HiveBreakEvent> {
        self.pending_hive_breaks.pop()
    }

    /// Returns true if `pos` is considered to be within the Underworld layer.
    pub fn is_underworld(&self, world: &WorldMap, pos: TilePos) -> bool {
        if let Some(min_y) = self.underworld_min_y {
            return pos.y >= min_y;
        }
        if world.height_tiles >= 600 {
            crate::biome::is_underworld(world, pos)
        } else if world.height_tiles >= 200 {
            pos.y >= (world.height_tiles as i32) - 200
        } else {
            pos.y >= (world.height_tiles as i32 * 4) / 5
        }
    }

    /// Returns true if striking an altar causes recoil damage to the player
    /// (i.e. hammer power < 80% or pre-Hardmode).
    #[inline]
    pub fn altar_strike_recoil(hammer_power: i32, hard_mode: bool) -> bool {
        !hard_mode || hammer_power < 80
    }

    /// Returns true if an altar can be smashed by the player (Pwnhammer >= 80% hammer power in Hardmode).
    #[inline]
    pub fn can_smash_altar(hammer_power: i32, hard_mode: bool) -> bool {
        hard_mode && hammer_power >= 80
    }

    /// Smashes a Demon/Crimson Altar (`Tile 26`) using a hammer of `hammer_power`.
    /// Requires `hard_mode == true` and `hammer_power >= 80` (e.g. Pwnhammer).
    /// Clears the 3x2 altar footprint, updates neighbors, increments altar count,
    /// sets `spawn_wraith = true`, and returns the resulting `AltarSmashResult`.
    pub fn smash_altar(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        hammer_power: i32,
        hard_mode: bool,
    ) -> Option<AltarSmashResult> {
        let tile = world
            .get_tile(pos)
            .filter(|t| t.is_active() && t.tile_id == 26)?;
        if !hard_mode || hammer_power < 80 {
            return None;
        }

        let fx = tile.frame_x.max(0) as i32;
        let fy = tile.frame_y.max(0) as i32;
        let origin = TilePos::new(pos.x - (fx / 18) % 3, pos.y - (fy / 18) % 2);

        // Clear 3x2 altar tiles
        for dy in 0..2 {
            for dx in 0..3 {
                let sub_pos = TilePos::new(origin.x + dx, origin.y + dy);
                if let Some(mut t) = world.get_tile(sub_pos) {
                    if t.is_active() && t.tile_id == 26 {
                        t.set_active(false);
                        t.tile_id = 0;
                        t.frame_x = -1;
                        t.frame_y = -1;
                        world.set_tile(sub_pos, t);
                    }
                }
                self.damage_map.remove(&sub_pos);
                update_neighbor_frames(world, sub_pos.x, sub_pos.y);
            }
        }

        self.altars_smashed += 1;
        let count = self.altars_smashed;
        let tier: u8 = match (count - 1) % 3 {
            0 => 1,
            1 => 2,
            _ => 3,
        };

        let blessing = match tier {
            1 => {
                if let Some(ore) = self.tier1_ore {
                    if ore == TileId(221) {
                        HardmodeOreBlessing::Palladium
                    } else {
                        HardmodeOreBlessing::Cobalt
                    }
                } else {
                    HardmodeOreBlessing::Cobalt
                }
            }
            2 => {
                if let Some(ore) = self.tier2_ore {
                    if ore == TileId(222) {
                        HardmodeOreBlessing::Orichalcum
                    } else {
                        HardmodeOreBlessing::Mythril
                    }
                } else {
                    HardmodeOreBlessing::Mythril
                }
            }
            _ => {
                if let Some(ore) = self.tier3_ore {
                    if ore == TileId(223) {
                        HardmodeOreBlessing::Titanium
                    } else {
                        HardmodeOreBlessing::Adamantite
                    }
                } else {
                    HardmodeOreBlessing::Adamantite
                }
            }
        };

        let result = AltarSmashResult {
            altar_pos: origin,
            altars_smashed_count: count,
            tier,
            blessing,
            ore_tile: blessing.ore_tile(),
            spawn_wraith: true,
        };

        self.pending_altar_smashes.push(result);
        Some(result)
    }

    /// Strikes a tile with hammer power; if an Altar is struck, attempts to smash it.
    pub fn hammer_tile(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        hammer_power: i32,
        hard_mode: bool,
    ) -> Option<AltarSmashResult> {
        let tile = world.get_tile(pos)?;
        if !tile.is_active() {
            return None;
        }
        if tile.tile_id == 26 {
            return self.smash_altar(world, pos, hammer_power, hard_mode);
        }
        None
    }

    /// Drains one pending altar smash result if any.
    pub fn take_altar_smash(&mut self) -> Option<AltarSmashResult> {
        self.pending_altar_smashes.pop()
    }

    /// Attempts to strike/mine a tile at `pos` with a tool of `pickaxe_power` or `axe_power`.
    /// Returns `Some((dropped_item_id, stack))` if the tile broke.
    pub fn mine_tile(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        pickaxe_power: i32,
        axe_power: i32,
    ) -> Option<(ItemId, i32)> {
        let tile = match world.get_tile(pos) {
            Some(t) if t.is_active() => t,
            _ => {
                self.damage_map.remove(&pos);
                return None;
            }
        };

        let tile_id = tile.tile_id;
        if pickaxe_power > 0 {
            if let Some(object) = crate::decorations::BossDecoration::from_tile(tile) {
                object.remove(world, pos, tile);
                self.damage_map.remove(&pos);
                return Some((object.item, 1));
            }
        }
        if matches!(tile_id, 26 | 31) {
            return None; // Altars and orbs/hearts require dedicated hammer/progression interaction.
        }
        if tile_id == 231 {
            self.break_larva_at(world, pos);
            return None; // Queen Bee Larva breaks in 1 hit, spawns Queen Bee, no drop
        }
        let is_tree = is_tree_tile(tile_id);

        // Tree requires axe power; standard blocks require pickaxe power
        let effective_power = if is_tree {
            if axe_power <= 0 {
                return None;
            }
            axe_power
        } else if matches!(tile_id, 13 | 49 | 372 | 646) {
            if pickaxe_power <= 0 {
                return None;
            }
            100
        } else if matches!(
            tile_id,
            3 | 4
                | 24
                | 28
                | 61
                | 69
                | 71
                | 73
                | 82
                | 83
                | 84
                | 135
                | 136
                | 144
                | 185
                | 186
                | 187
                | 201
        ) || crate::tile_flags_catalog::tile_flag_is_no_fail(tile_id)
        {
            // Torches, plants, cobwebs, vines, mushrooms, bushes, herbs, ambient rocks, pots,
            // switches, timers, thorns, and all Main.tileNoFail tiles break in 1 hit
            100
        } else {
            let min_power = get_min_pickaxe_power(tile_id);
            if pickaxe_power < min_power {
                // Tool lacks sufficient pickaxe power (e.g. Copper Pickaxe vs Gold/Demonite Ore)
                return None;
            }
            pickaxe_power
        };

        let current_damage = self.damage_map.entry(pos).or_insert(0);
        *current_damage += effective_power;

        let hardness = get_tile_hardness(tile_id);
        let break_threshold = (hardness * 100.0) as i32;

        if *current_damage >= break_threshold {
            self.damage_map.remove(&pos);
            // Resolve material while the original supporting grass is still present.
            let wood = if is_tree {
                crate::trees::tree_wood(world, pos, tile)
            } else {
                ItemId::WOOD
            };
            let above_pos = TilePos::new(pos.x, pos.y - 1);
            let supported_wood = world
                .get_tile(above_pos)
                .filter(|t| t.is_active() && is_tree_tile(t.tile_id))
                .map(|t| crate::trees::tree_wood(world, above_pos, t));

            // Clear tile from world map
            if tile.has_actuator() {
                self.detached_drops.push((pos, ItemId(849)));
            }
            let mut empty_tile = tile;
            empty_tile.set_active(false);
            empty_tile.tile_id = 0;
            empty_tile.frame_x = -1;
            empty_tile.frame_y = -1;
            world.set_tile(pos, empty_tile);

            // Clear all sibling tiles if this is a multi-tile furniture/ambient object
            let cleared_siblings = clear_multitile_object(world, pos, tile);
            for cleared_pos in std::iter::once(pos).chain(cleared_siblings) {
                self.detached_drops
                    .extend(crate::decorations::detach_unsupported_near(
                        world,
                        cleared_pos,
                    ));
                self.detached_drops
                    .extend(detach_unsupported_floor_furniture(world, cleared_pos));
                self.detached_drops
                    .extend(crate::scene_effects::detach_unsupported_candles(
                        world,
                        cleared_pos,
                    ));
                self.detached_drops
                    .extend(detach_unsupported_bottles(world, cleared_pos));
            }

            // Re-frame adjacent neighbor tiles
            update_neighbor_frames(world, pos.x, pos.y);

            // Cascade full tree if a tree tile (Tile 5) or the ground supporting a tree was broken
            let mut extra_wood = 0;
            if is_tree {
                extra_wood += fell_tree_at(world, pos);
            } else {
                let above_pos = TilePos::new(pos.x, pos.y - 1);
                if let Some(above_tile) = world.get_tile(above_pos) {
                    if above_tile.is_active() {
                        if is_tree_tile(above_tile.tile_id) {
                            let mut cleared = above_tile;
                            cleared.set_active(false);
                            cleared.tile_id = 0;
                            cleared.frame_x = -1;
                            cleared.frame_y = -1;
                            world.set_tile(above_pos, cleared);
                            let fallen_wood = 2 + fell_tree_at(world, above_pos);
                            for _ in 0..fallen_wood {
                                self.detached_drops
                                    .push((above_pos, supported_wood.unwrap_or(ItemId::WOOD)));
                            }
                        } else if above_tile.tile_id == 231 {
                            self.break_larva_at(world, above_pos);
                        } else if matches!(
                            above_tile.tile_id,
                            3 | 20 | 27 | 28 | 73 | 82 | 83 | 84 | 185 | 186 | 187
                        ) {
                            let mut cleared = above_tile;
                            cleared.set_active(false);
                            cleared.tile_id = 0;
                            cleared.frame_x = -1;
                            cleared.frame_y = -1;
                            world.set_tile(above_pos, cleared);
                            clear_multitile_object(world, above_pos, above_tile);
                        }
                    }
                }
            }

            // Determine drop
            if tile_id == 187 && (918..972).contains(&tile.frame_x) {
                // Enchanted Sword Shrine (Tile 187, style 17): 98% Enchanted Sword (989), 2% Terragrim (4144)
                let h = (pos.x as u64)
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    .wrapping_add(pos.y as u64);
                let sword_id = if h.is_multiple_of(50) { 4144 } else { 989 };
                return Some((ItemId(sword_id), 1));
            }
            let drop = get_tile_drop(tile_id);
            if tile_id == 58 && self.is_underworld(world, pos) {
                if let Some(mut t) = world.get_tile(pos) {
                    t.set_liquid(terraria_core::prelude::LiquidType::Lava, 128);
                    world.set_tile(pos, t);
                }
            }
            if tile_id == 225 {
                let seed = (pos.x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (pos.y as u64);
                let event = HiveBreakEvent::roll(pos, seed);
                if event.spawn_honey {
                    if let Some(mut t) = world.get_tile(pos) {
                        t.set_liquid(terraria_core::prelude::LiquidType::Honey, 255);
                        world.set_tile(pos, t);
                    }
                }
                self.pending_hive_breaks.push(event);
            }
            if is_tree {
                return Some((wood, 2 + extra_wood));
            }
            return drop;
        }

        None
    }

    /// Verifies whether `tile_id` can lawfully be placed at `pos` according to Terraria placement rules.
    pub fn can_place_tile(
        world: &WorldMap,
        pos: TilePos,
        tile_id: TileId,
        player_pos: WorldPos,
        player_size: Vec2,
    ) -> bool {
        // Must be in bounds
        if pos.x < 0
            || pos.x >= world.width_tiles as i32
            || pos.y < 0
            || pos.y >= world.height_tiles as i32
        {
            return false;
        }

        // Target tile must be empty
        let current_tile = match world.get_tile(pos) {
            Some(t) => t,
            None => return false,
        };

        if current_tile.is_active() {
            return false;
        }

        // Solid tiles cannot intersect player's bounding box
        let is_solid = !matches!(
            tile_id.0,
            4 | 13
                | 14
                | 15
                | 16
                | 17
                | 18
                | 19
                | 21
                | 49
                | 77
                | 86
                | 114
                | 133
                | 134
                | 135
                | 136
                | 144
                | 220
                | 228
                | 243
                | 372
                | 412
                | 646
        ); // Torches, Platforms, and non-solid furniture are passable
        if is_solid {
            let tile_px = pos.x as f32 * TILE_SIZE;
            let tile_py = pos.y as f32 * TILE_SIZE;

            let player_left = player_pos.x();
            let player_right = player_left + player_size.x;
            let player_top = player_pos.y();
            let player_bottom = player_top + player_size.y;

            let tile_left = tile_px;
            let tile_right = tile_px + TILE_SIZE;
            let tile_top = tile_py;
            let tile_bottom = tile_py + TILE_SIZE;

            let overlaps = player_left < tile_right
                && player_right > tile_left
                && player_top < tile_bottom
                && player_bottom > tile_top;

            if overlaps {
                return false;
            }
        }

        match tile_id.0 {
            13 => {
                return world
                    .get_tile(TilePos::new(pos.x, pos.y + 1))
                    .is_some_and(supports_bottle);
            }
            49 | 372 | 646 => {
                return world
                    .get_tile(TilePos::new(pos.x, pos.y + 1))
                    .is_some_and(crate::scene_effects::supports_candle);
            }
            16 | 18 | 134 => return can_place_2x1_floor_furniture(world, pos),
            27 => return can_place_2x4_sunflower(world, pos),
            29 => return can_place_2x1_tabletop_furniture(world, pos),
            85 => return can_place_2x2_floor_furniture(world, pos),
            17 | 77 | 86 | 114 | 133 | 412 => return can_place_3x2_floor_furniture(world, pos),
            220 | 228 | 243 => return can_place_3x3_floor_furniture(world, pos),
            _ => {}
        }

        // Must attach to an adjacent solid block OR have a background wall
        if current_tile.wall_id > 0 {
            return true;
        }

        let neighbors = [
            TilePos::new(pos.x, pos.y - 1), // Up
            TilePos::new(pos.x, pos.y + 1), // Down
            TilePos::new(pos.x - 1, pos.y), // Left
            TilePos::new(pos.x + 1, pos.y), // Right
        ];

        neighbors
            .iter()
            .any(|&npos| world.get_tile(npos).is_some_and(|t| t.is_active()))
    }

    /// Places a block or multi-tile furniture object at `pos` in the world and automatically sets frames.
    pub fn place_tile(world: &WorldMap, pos: TilePos, tile_id: TileId) -> bool {
        match tile_id.0 {
            // Torch (1x1 frame-important)
            4 => {
                let mut t = world.get_tile(pos).unwrap_or(Tile::EMPTY);
                t.set_active(true);
                t.tile_id = 4;
                t.frame_x = 0;
                t.frame_y = 0;
                world.set_tile(pos, t);
                true
            }
            // Platform (1x1 frame-important)
            19 => {
                let mut t = world.get_tile(pos).unwrap_or(Tile::EMPTY);
                t.set_active(true);
                t.tile_id = 19;
                t.frame_x = 0;
                t.frame_y = 0;
                world.set_tile(pos, t);
                true
            }
            // Closed Door (1x3 multi-tile)
            10 => {
                for dy in 0..3 {
                    let p = TilePos::new(pos.x, pos.y - (2 - dy));
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.tile_id = 10;
                    t.frame_x = 0;
                    t.frame_y = (dy * 18) as i16;
                    world.set_tile(p, t);
                }
                true
            }
            // Chair (1x2 multi-tile)
            15 => {
                for dy in 0..2 {
                    let p = TilePos::new(pos.x, pos.y - (1 - dy));
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.tile_id = 15;
                    t.frame_x = 0;
                    t.frame_y = (dy * 18) as i16;
                    world.set_tile(p, t);
                }
                true
            }
            // Placed Bottle (1x1 tabletop/platform furniture; NOT Metal Bars 239)
            13 => place_supported_1x1(world, pos, 13, supports_bottle),
            // Water Candle (49) / Peace Candle (372)
            49 | 372 => {
                place_supported_1x1(world, pos, tile_id.0, crate::scene_effects::supports_candle)
            }
            // Shadow Candle (646)
            646 => crate::scene_effects::place_shadow_candle(world, pos),
            // Work Bench (18) / Iron Anvil (16) / Hardmode Anvil (134) (2x1 floor-supported furniture)
            16 | 18 | 134 => {
                if !can_place_2x1_floor_furniture(world, pos) {
                    return false;
                }
                for dx in 0..2 {
                    let p = TilePos::new(pos.x + dx, pos.y);
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.set_in_active(false);
                    t.set_slope(terraria_core::types::SlopeType::None);
                    t.tile_id = tile_id.0;
                    t.frame_x = (dx * 18) as i16;
                    t.frame_y = 0;
                    world.set_tile(p, t);
                }
                true
            }
            // Piggy Bank (29, 2x1 furniture/platform-supported)
            29 => {
                if !can_place_2x1_tabletop_furniture(world, pos) {
                    return false;
                }
                for dx in 0..2 {
                    let p = TilePos::new(pos.x + dx, pos.y);
                    let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                    t.set_active(true);
                    t.set_in_active(false);
                    t.set_slope(terraria_core::types::SlopeType::None);
                    t.tile_id = 29;
                    t.frame_x = (dx * 18) as i16;
                    t.frame_y = 0;
                    world.set_tile(p, t);
                }
                true
            }
            // Sunflower (27, 2x4 grass-supported)
            27 => {
                if !can_place_2x4_sunflower(world, pos) {
                    return false;
                }
                for dy in 0..4 {
                    for dx in 0..2 {
                        let p = TilePos::new(pos.x + dx, pos.y + dy);
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.set_in_active(false);
                        t.set_slope(terraria_core::types::SlopeType::None);
                        t.tile_id = 27;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Tombstone (85, 2x2 floor-supported, default style 0)
            85 => place_tombstone(world, pos, 0),
            // Table (3x2 multi-tile)
            14 => {
                for dy in 0..2 {
                    for dx in 0..3 {
                        let p = TilePos::new(pos.x + dx, pos.y - (1 - dy));
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.tile_id = 14;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Chest (2x2 multi-tile)
            21 => {
                for dy in 0..2 {
                    for dx in 0..2 {
                        let p = TilePos::new(pos.x + dx, pos.y + dy);
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.tile_id = 21;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Furnace (17) / Hellforge (77) / Loom (86) / Tinkerer's Workshop (114) / Hardmode Forge (133) / Ancient Manipulator (412) (3x2 floor-supported stations)
            17 | 77 | 86 | 114 | 133 | 412 => {
                if !can_place_3x2_floor_furniture(world, pos) {
                    return false;
                }
                for dy in 0..2 {
                    for dx in 0..3 {
                        let p = TilePos::new(pos.x + dx, pos.y + dy);
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.set_in_active(false);
                        t.set_slope(terraria_core::types::SlopeType::None);
                        t.tile_id = tile_id.0;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Solidifier (220) / Dye Vat (228) / Imbuing Station (243) (3x3 floor-supported stations)
            220 | 228 | 243 => {
                if !can_place_3x3_floor_furniture(world, pos) {
                    return false;
                }
                for dy in 0..3 {
                    for dx in 0..3 {
                        let p = TilePos::new(pos.x + dx, pos.y + dy);
                        let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                        t.set_active(true);
                        t.set_in_active(false);
                        t.set_slope(terraria_core::types::SlopeType::None);
                        t.tile_id = tile_id.0;
                        t.frame_x = (dx * 18) as i16;
                        t.frame_y = (dy * 18) as i16;
                        world.set_tile(p, t);
                    }
                }
                true
            }
            // Standard 1x1 terrain block
            _ => {
                let mut tile = world.get_tile(pos).unwrap_or(Tile::EMPTY);
                tile.set_active(true);
                tile.tile_id = tile_id.0;
                tile.frame_x = -1;
                tile.frame_y = -1;

                world.set_tile(pos, tile);

                // Compute frame for placed tile and neighbors
                let (fx, fy) = compute_tile_frame(world, pos.x, pos.y);
                tile.frame_x = fx;
                tile.frame_y = fy;
                world.set_tile(pos, tile);

                update_neighbor_frames(world, pos.x, pos.y);
                true
            }
        }
    }
}

/// Re-computes framing for the 4 cardinal neighbors of (x, y).
fn update_neighbor_frames(world: &WorldMap, x: i32, y: i32) {
    let neighbors = [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)];
    for (nx, ny) in neighbors {
        let npos = TilePos::new(nx, ny);
        if let Some(mut ntile) = world.get_tile(npos) {
            if ntile.is_active() && !is_frame_important(ntile.tile_id) {
                let (nfx, nfy) = compute_tile_frame(world, nx, ny);
                ntile.frame_x = nfx;
                ntile.frame_y = nfy;
                world.set_tile(npos, ntile);
            }
        }
    }
}

#[inline]
pub fn is_tree_tile(tile_id: u16) -> bool {
    matches!(tile_id, 5 | 72 | 323 | 583..=589 | 596 | 616 | 634)
}

/// Fells an entire tree connected to `start_pos` (all trunk, branch, root, and canopy tiles)
/// and returns the bonus wood count from cleared tree segments.
pub(crate) fn fell_tree_at(world: &WorldMap, start_pos: TilePos) -> i32 {
    let mut trunk_x = start_pos.x;
    for candidate_x in [start_pos.x, start_pos.x - 1, start_pos.x + 1] {
        let above = world
            .get_tile(TilePos::new(candidate_x, start_pos.y - 1))
            .map(|t| t.is_active() && is_tree_tile(t.tile_id))
            .unwrap_or(false);
        let below = world
            .get_tile(TilePos::new(candidate_x, start_pos.y + 1))
            .map(|t| t.is_active() && is_tree_tile(t.tile_id))
            .unwrap_or(false);
        if above || below {
            trunk_x = candidate_x;
            break;
        }
    }

    let mut extra_wood = 0;

    // 1. Clear all connected tree trunk/branch/crown tiles upward from start_pos.y
    let mut cy = start_pos.y;
    while cy >= 0 {
        let mut any_in_row = false;
        for tx in (trunk_x - 1)..=(trunk_x + 1) {
            let tpos = TilePos::new(tx, cy);
            if let Some(mut t) = world.get_tile(tpos) {
                if t.is_active() && is_tree_tile(t.tile_id) {
                    any_in_row = true;
                    if tpos != start_pos {
                        t.set_active(false);
                        t.tile_id = 0;
                        t.frame_x = 0;
                        t.frame_y = 0;
                        world.set_tile(tpos, t);
                        extra_wood += 2;
                    }
                }
            }
        }
        if !any_in_row && cy < start_pos.y {
            break;
        }
        cy -= 1;
    }

    // 2. Also clear attached side root flare tiles at start_pos.y and downward
    let mut ry = start_pos.y + 1;
    while ry <= start_pos.y + 3 {
        let mut any_in_row = false;
        for tx in (trunk_x - 1)..=(trunk_x + 1) {
            let tpos = TilePos::new(tx, ry);
            if let Some(mut t) = world.get_tile(tpos) {
                if t.is_active() && is_tree_tile(t.tile_id) && tx != trunk_x {
                    // Side root flare attached to the trunk
                    t.set_active(false);
                    t.tile_id = 0;
                    t.frame_x = 0;
                    t.frame_y = 0;
                    world.set_tile(tpos, t);
                    extra_wood += 1;
                    any_in_row = true;
                }
            }
        }
        if !any_in_row {
            break;
        }
        ry += 1;
    }

    extra_wood
}

/// Returns true if `tile` provides a flat furniture/platform top capable of holding a Placed Bottle (`13`).
/// Metal Bars (`239`) do NOT support Placed Bottles under v1.4.5.0 rules (added later in 1.4.5.6).
pub fn supports_bottle(tile: Tile) -> bool {
    if !tile.is_active()
        || tile.is_in_active()
        || tile.slope() != terraria_core::types::SlopeType::None
    {
        return false;
    }
    let height = match tile.tile_id {
        18 | 19 | 380 => 1,
        14 | 87 | 88 => 2,
        101 => 4,
        _ => return false,
    };
    tile.frame_y < 0 || tile.frame_y % (height * 18) == 0
}

fn can_place_2x1_floor_furniture(world: &WorldMap, pos: TilePos) -> bool {
    if pos.x < 0
        || pos.x + 1 >= world.width_tiles as i32
        || pos.y < 0
        || pos.y + 1 >= world.height_tiles as i32
    {
        return false;
    }
    (0..2).all(|dx| {
        world
            .get_tile(TilePos::new(pos.x + dx, pos.y))
            .is_some_and(|t| !t.is_active())
            && world
                .get_tile(TilePos::new(pos.x + dx, pos.y + 1))
                .is_some_and(|t| t.supports_floor_furniture())
    })
}

fn can_place_2x1_tabletop_furniture(world: &WorldMap, pos: TilePos) -> bool {
    if pos.x < 0
        || pos.x + 1 >= world.width_tiles as i32
        || pos.y < 0
        || pos.y + 1 >= world.height_tiles as i32
    {
        return false;
    }
    (0..2).all(|dx| {
        world
            .get_tile(TilePos::new(pos.x + dx, pos.y))
            .is_some_and(|t| !t.is_active())
            && world
                .get_tile(TilePos::new(pos.x + dx, pos.y + 1))
                .is_some_and(supports_bottle)
    })
}

fn can_place_2x2_floor_furniture(world: &WorldMap, pos: TilePos) -> bool {
    if pos.x < 0
        || pos.x + 1 >= world.width_tiles as i32
        || pos.y < 0
        || pos.y + 2 >= world.height_tiles as i32
    {
        return false;
    }
    (0..2).all(|dx| {
        (0..2).all(|dy| {
            world
                .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                .is_some_and(|t| !t.is_active())
        }) && world
            .get_tile(TilePos::new(pos.x + dx, pos.y + 2))
            .is_some_and(|t| t.supports_floor_furniture())
    })
}

fn can_place_3x2_floor_furniture(world: &WorldMap, pos: TilePos) -> bool {
    if pos.x < 0
        || pos.x + 2 >= world.width_tiles as i32
        || pos.y < 0
        || pos.y + 2 >= world.height_tiles as i32
    {
        return false;
    }
    (0..3).all(|dx| {
        (0..2).all(|dy| {
            world
                .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                .is_some_and(|t| !t.is_active())
        }) && world
            .get_tile(TilePos::new(pos.x + dx, pos.y + 2))
            .is_some_and(|t| t.supports_floor_furniture())
    })
}

fn can_place_3x3_floor_furniture(world: &WorldMap, pos: TilePos) -> bool {
    if pos.x < 0
        || pos.x + 2 >= world.width_tiles as i32
        || pos.y < 0
        || pos.y + 3 >= world.height_tiles as i32
    {
        return false;
    }
    (0..3).all(|dx| {
        (0..3).all(|dy| {
            world
                .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                .is_some_and(|t| !t.is_active())
        }) && world
            .get_tile(TilePos::new(pos.x + dx, pos.y + 3))
            .is_some_and(|t| t.supports_floor_furniture())
    })
}

/// Places a 3x3 Queen Bee Larva (`Tile 231`) with top-left at `pos`.
pub fn place_larva(world: &WorldMap, pos: TilePos) -> bool {
    for dy in 0..3 {
        for dx in 0..3 {
            let p = TilePos::new(pos.x + dx, pos.y + dy);
            let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
            t.set_active(true);
            t.set_in_active(false);
            t.set_slope(terraria_core::types::SlopeType::None);
            t.tile_id = 231;
            t.frame_x = (dx * 18) as i16;
            t.frame_y = (dy * 18) as i16;
            world.set_tile(p, t);
        }
    }
    true
}

/// Places a 3x2 Demon / Crimson Altar (`Tile 26`) with top-left at `pos`.
pub fn place_altar(world: &WorldMap, pos: TilePos, is_crimson: bool) -> bool {
    let base_fx = if is_crimson { 54 } else { 0 };
    for dy in 0..2 {
        for dx in 0..3 {
            let p = TilePos::new(pos.x + dx, pos.y + dy);
            let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
            t.set_active(true);
            t.set_in_active(false);
            t.set_slope(terraria_core::types::SlopeType::None);
            t.tile_id = 26;
            t.frame_x = (base_fx + dx * 18) as i16;
            t.frame_y = (dy * 18) as i16;
            world.set_tile(p, t);
        }
    }
    true
}

fn can_place_2x4_sunflower(world: &WorldMap, pos: TilePos) -> bool {
    if pos.x < 0
        || pos.x + 1 >= world.width_tiles as i32
        || pos.y < 0
        || pos.y + 4 >= world.height_tiles as i32
    {
        return false;
    }
    (0..2).all(|dx| {
        (0..4).all(|dy| {
            world
                .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                .is_some_and(|t| !t.is_active())
        }) && world
            .get_tile(TilePos::new(pos.x + dx, pos.y + 4))
            .is_some_and(|t| {
                t.is_active()
                    && !t.is_in_active()
                    && t.slope() == terraria_core::types::SlopeType::None
                    && matches!(t.tile_id, 2 | 109)
            })
    })
}

/// Places a 2x2 Tombstone (`TileId(85)`) with top-left at `pos` and variant `style` (`0..=10`).
pub fn place_tombstone(world: &WorldMap, pos: TilePos, style: u16) -> bool {
    if !can_place_2x2_floor_furniture(world, pos) {
        return false;
    }
    let style_offset = (style.min(10) * 36) as i16;
    for dy in 0..2 {
        for dx in 0..2 {
            let p = TilePos::new(pos.x + dx, pos.y + dy);
            let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
            t.set_active(true);
            t.set_in_active(false);
            t.set_slope(terraria_core::types::SlopeType::None);
            t.tile_id = 85;
            t.frame_x = style_offset + (dx * 18) as i16;
            t.frame_y = (dy * 18) as i16;
            world.set_tile(p, t);
        }
    }
    true
}

fn place_supported_1x1(
    world: &WorldMap,
    pos: TilePos,
    tile_id: u16,
    supports: fn(Tile) -> bool,
) -> bool {
    let Some(mut tile) = world.get_tile(pos).filter(|t| !t.is_active()) else {
        return false;
    };
    if !world
        .get_tile(TilePos::new(pos.x, pos.y + 1))
        .is_some_and(supports)
    {
        return false;
    }
    tile.set_active(true);
    tile.set_in_active(false);
    tile.set_slope(terraria_core::types::SlopeType::None);
    tile.tile_id = tile_id;
    tile.frame_x = 0;
    tile.frame_y = 0;
    world.set_tile(pos, tile);
    true
}

fn detach_unsupported_bottles(world: &WorldMap, changed: TilePos) -> Vec<(TilePos, ItemId)> {
    let above = TilePos::new(changed.x, changed.y - 1);
    let Some(mut tile) = world
        .get_tile(above)
        .filter(|t| t.is_active() && t.tile_id == 13)
    else {
        return Vec::new();
    };
    if world.get_tile(changed).is_some_and(supports_bottle) {
        return Vec::new();
    }
    tile.set_active(false);
    tile.tile_id = 0;
    tile.frame_x = -1;
    tile.frame_y = -1;
    world.set_tile(above, tile);
    vec![(above, ItemId(31))]
}

/// Detach unsupported Furnaces (`17`), Iron Anvils (`16`), and Work Benches (`18`) when their
/// floor support breaks, cascading any candles or bottles sitting on top of them.
fn detach_unsupported_floor_furniture(
    world: &WorldMap,
    changed: TilePos,
) -> Vec<(TilePos, ItemId)> {
    let mut drops = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut cleared_cells = Vec::new();
    for y in changed.y - 3..changed.y {
        for x in changed.x - 3..=changed.x + 3 {
            let p = TilePos::new(x, y);
            let Some(tile) = world
                .get_tile(p)
                .filter(|t| t.is_active() && t.frame_x >= 0 && t.frame_y >= 0)
            else {
                continue;
            };
            let (w, h, drop_item): (i32, i32, ItemId) = match tile.tile_id {
                16 => (2, 1, ItemId::IRON_ANVIL),
                17 => (3, 2, ItemId(33)),
                18 => (2, 1, ItemId(36)),
                77 => (3, 2, ItemId(221)),
                85 => (2, 2, ItemId(321)),
                86 => (3, 2, ItemId(332)),
                114 => (3, 2, ItemId::TINKERERS_WORKSHOP),
                133 => (3, 2, ItemId(524)),
                134 => (2, 1, ItemId(525)),
                220 => (3, 3, ItemId::SOLIDIFIER),
                228 => (3, 3, ItemId(1110)),
                243 => (3, 3, ItemId::IMBUING_STATION),
                412 => (3, 2, ItemId(3549)),
                _ => continue,
            };
            let origin = TilePos::new(
                x - (i32::from(tile.frame_x) / 18 % w),
                y - (i32::from(tile.frame_y) / 18 % h),
            );
            if !seen.insert(origin) {
                continue;
            }
            if (0..w).all(|dx| {
                world
                    .get_tile(TilePos::new(origin.x + dx, origin.y + h))
                    .is_some_and(|t| t.supports_floor_furniture())
            }) {
                continue;
            }
            for dy in 0..h {
                for dx in 0..w {
                    let sub_pos = TilePos::new(origin.x + dx, origin.y + dy);
                    if let Some(mut sub_tile) = world
                        .get_tile(sub_pos)
                        .filter(|t| t.is_active() && t.tile_id == tile.tile_id)
                    {
                        sub_tile.set_active(false);
                        sub_tile.tile_id = 0;
                        sub_tile.frame_x = -1;
                        sub_tile.frame_y = -1;
                        world.set_tile(sub_pos, sub_tile);
                        cleared_cells.push(sub_pos);
                    }
                }
            }
            drops.push((origin, drop_item));
        }
    }
    for cell in cleared_cells {
        drops.extend(crate::scene_effects::detach_unsupported_candles(
            world, cell,
        ));
        drops.extend(detach_unsupported_bottles(world, cell));
    }
    drops
}

/// Validates and places any multi-tile Terraria object (`tile_id`, `place_style`)
/// with its top-left sub-tile at `anchor`, stamping exact `frame_x` / `frame_y`
/// coordinates from [`crate::tile_object_catalog`].
pub fn place_multi_tile_object(
    world: &WorldMap,
    anchor: TilePos,
    tile_id: u16,
    place_style: u16,
) -> bool {
    let (w_u8, h_u8) = crate::tile_object_catalog::tile_object_footprint(tile_id);
    let w = i32::from(w_u8.max(1));
    let h = i32::from(h_u8.max(1));

    if anchor.x < 0
        || anchor.y < 0
        || anchor.x + w > world.width_tiles as i32
        || anchor.y + h > world.height_tiles as i32
    {
        return false;
    }

    // Validate that all width x height cells are clear
    for dy in 0..h {
        for dx in 0..w {
            if !world
                .get_tile(TilePos::new(anchor.x + dx, anchor.y + dy))
                .is_some_and(|t| !t.is_active())
            {
                return false;
            }
        }
    }

    // Validate structural support:
    // - Wall-mounted objects (paintings, trophies, weapon racks, item frames): open area allowed.
    // - Ceiling-mounted objects (chandeliers, lanterns, banners): solid/platform ceiling above top row.
    // - Floor-mounted objects (height >= 1): solid/platform support directly beneath bottom row.
    let is_wall_mounted = matches!(
        tile_id,
        240 | 241 | 242 | 245 | 246 | 334 | 395 | 471 | 528 | 531 | 560
    );
    let is_ceiling_mounted = matches!(tile_id, 34 | 42 | 91);

    if is_ceiling_mounted {
        if anchor.y <= 0 {
            return false;
        }
        let ceiling_ok = (0..w).all(|dx| {
            world
                .get_tile(TilePos::new(anchor.x + dx, anchor.y - 1))
                .is_some_and(|t| {
                    t.is_solid() || (t.is_active() && !t.is_in_active() && t.tile_id == 19)
                })
        });
        if !ceiling_ok {
            return false;
        }
    } else if !is_wall_mounted && h >= 1 {
        if anchor.y + h >= world.height_tiles as i32 {
            return false;
        }
        let floor_ok = (0..w).all(|dx| {
            world
                .get_tile(TilePos::new(anchor.x + dx, anchor.y + h))
                .is_some_and(|t| t.supports_floor_furniture())
        });
        if !floor_ok {
            return false;
        }
    }

    // Compute style frame origin and cell stride from CatalogTileObject (default stride = 18)
    let (base_fx, base_fy, stride) =
        if let Some(obj) = crate::tile_object_catalog::lookup_tile_object(tile_id) {
            let stride = obj.cell_stride().max(1);
            let (ox, oy) = if obj.width == w_u8 && obj.height == h_u8 {
                obj.style_frame_origin(place_style)
            } else {
                let adjusted = crate::tile_object_catalog::CatalogTileObject {
                    width: w_u8,
                    height: h_u8,
                    ..*obj
                };
                adjusted.style_frame_origin(place_style)
            };
            (ox, oy, stride)
        } else {
            let stride = 18i16;
            ((place_style as i16) * (w as i16) * stride, 0, stride)
        };

    // Stamp each sub-tile preserving background wall / liquid / wires
    for dy in 0..h {
        for dx in 0..w {
            let p = TilePos::new(anchor.x + dx, anchor.y + dy);
            let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
            t.set_active(true);
            t.set_in_active(false);
            t.set_slope(terraria_core::types::SlopeType::None);
            t.tile_id = tile_id;
            t.frame_x = base_fx + (dx as i16) * stride;
            t.frame_y = base_fy + (dy as i16) * stride;
            world.set_tile(p, t);
        }
    }

    true
}

/// Computes the top-left origin of the multi-tile object containing `hit_pos` from
/// its `frame_x`/`frame_y` and [`crate::tile_object_catalog::tile_object_footprint`],
/// atomically clears all `width x height` tiles of that object, and returns
/// `Some((origin, tile_id))`.
pub fn break_multi_tile_object(world: &WorldMap, hit_pos: TilePos) -> Option<(TilePos, u16)> {
    let tile = world.get_tile(hit_pos).filter(|t| t.is_active())?;
    let tile_id = tile.tile_id;
    let (w_u8, h_u8) = crate::tile_object_catalog::tile_object_footprint(tile_id);
    let w = i32::from(w_u8.max(1));
    let h = i32::from(h_u8.max(1));
    let stride = crate::tile_object_catalog::lookup_tile_object(tile_id)
        .map_or(18i32, |o| i32::from(o.cell_stride().max(1)));

    let fx = i32::from(tile.frame_x.max(0));
    let fy = i32::from(tile.frame_y.max(0));
    let col = (fx / stride) % w;
    let row = (fy / stride) % h;
    let origin = TilePos::new(hit_pos.x - col, hit_pos.y - row);

    for dy in 0..h {
        for dx in 0..w {
            let p = TilePos::new(origin.x + dx, origin.y + dy);
            if let Some(mut sub) = world
                .get_tile(p)
                .filter(|t| t.is_active() && t.tile_id == tile_id)
            {
                sub.set_active(false);
                sub.tile_id = 0;
                sub.frame_x = -1;
                sub.frame_y = -1;
                world.set_tile(p, sub);
            }
        }
    }

    Some((origin, tile_id))
}

/// Scans the inclusive tile rectangle `[min, max]`, breaks every active tile marked
/// `Main.tileCut` (clearing multi-tile objects such as 2x2 Pots `Tile 28` atomically
/// via [`break_multi_tile_object`]), and returns the broken `(anchor_pos, tile_id)` pairs.
///
/// Solid non-cut terrain blocks (Dirt, Stone, Wood, Ores, etc.) are untouched.
pub fn cut_tiles_in_rect(world: &mut WorldMap, min: TilePos, max: TilePos) -> Vec<(TilePos, u16)> {
    if world.width_tiles == 0 || world.height_tiles == 0 {
        return Vec::new();
    }
    let min_x = min.x.min(max.x).max(0);
    let max_x = min.x.max(max.x).min(world.width_tiles as i32 - 1);
    let min_y = min.y.min(max.y).max(0);
    let max_y = min.y.max(max.y).min(world.height_tiles as i32 - 1);
    if min_x > max_x || min_y > max_y {
        return Vec::new();
    }

    let mut broken = Vec::new();
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let pos = TilePos::new(x, y);
            let Some(tile) = world.get_tile(pos) else {
                continue;
            };
            if !tile.is_active() || tile.is_in_active() {
                continue;
            }
            if !crate::tile_flags_catalog::tile_flag_is_cut(tile.tile_id) {
                continue;
            }
            if let Some((anchor, tile_id)) = break_multi_tile_object(world, pos) {
                broken.push((anchor, tile_id));
            }
        }
    }
    broken
}

/// Clears all sibling sub-tiles of a multi-tile furniture/ambient object when one sub-tile is broken.
fn clear_multitile_object(world: &WorldMap, pos: TilePos, tile: Tile) -> Vec<TilePos> {
    let mut cleared = Vec::new();
    let fx = tile.frame_x.max(0) as i32;
    let fy = tile.frame_y.max(0) as i32;
    let (w, h, col, row) = match tile.tile_id {
        10 => (1, 3, 0, (fy / 18) % 3),
        11 => (2, 3, (fx / 18) % 2, (fy / 18) % 3),
        15 => (1, 2, 0, (fy / 18) % 2),
        16 | 18 | 29 | 134 => (2, 1, (fx / 18) % 2, 0),
        27 => (2, 4, (fx / 18) % 2, (fy / 18) % 4),
        12 | 21 | 28 | 85 | 185 => (2, 2, (fx / 18) % 2, (fy / 18) % 2),
        14 | 17 | 26 | 77 | 86 | 114 | 133 | 186 | 187 | 412 => {
            (3, 2, (fx / 18) % 3, (fy / 18) % 2)
        }
        220 | 228 | 231 | 243 => (3, 3, (fx / 18) % 3, (fy / 18) % 3),
        other => {
            let (fw, fh) = crate::tile_object_catalog::tile_object_footprint(other);
            if fw <= 1 && fh <= 1 {
                return cleared;
            }
            let stride = crate::tile_object_catalog::lookup_tile_object(other)
                .map_or(18i32, |o| i32::from(o.cell_stride().max(1)));
            let iw = i32::from(fw);
            let ih = i32::from(fh);
            (iw, ih, (fx / stride) % iw, (fy / stride) % ih)
        }
    };
    let origin_x = pos.x - col;
    let origin_y = pos.y - row;
    for dy in 0..h {
        for dx in 0..w {
            let sub_pos = TilePos::new(origin_x + dx, origin_y + dy);
            if sub_pos == pos {
                continue;
            }
            if let Some(mut sub_tile) = world.get_tile(sub_pos) {
                if sub_tile.is_active() && sub_tile.tile_id == tile.tile_id {
                    sub_tile.set_active(false);
                    sub_tile.tile_id = 0;
                    sub_tile.frame_x = 0;
                    sub_tile.frame_y = 0;
                    world.set_tile(sub_pos, sub_tile);
                    cleared.push(sub_pos);
                }
            }
        }
    }
    cleared
}

/// Returns authentic block hardness multiplier.
pub fn get_tile_hardness(tile_id: u16) -> f32 {
    if crate::tile_flags_catalog::tile_flag_is_no_fail(tile_id) {
        return 0.0;
    }
    match tile_id {
        0 => 1.0,                                                            // Dirt: 100 hits
        1 => 1.5,                                                            // Stone: 150 hits
        2 => 1.0,                                                            // Grass
        3 | 61 | 69 | 71 | 73 | 82 | 83 | 84 | 185 | 186 | 187 | 231 => 0.0, // Plants, mushrooms, thorns, bushes & larva: instant
        4 | 13 | 49 | 135 | 136 | 144 | 372 | 646 => 0.0, // Torches, bottles, candles, switches, plates & timers: instant
        5 | 72 | 323 | 583..=589 | 596 | 616 | 634 => 1.0, // All Trees: 100 axe hits
        6 | 167 => 1.5,                                   // Iron and Lead Ore
        7 | 166 => 1.2,                                   // Copper and Tin Ore
        8 | 169 => 2.0,                                   // Gold and Platinum Ore
        9 | 168 => 1.8,                                   // Silver and Tungsten Ore
        10 | 11 => 1.0,                                   // Doors
        16 | 18 | 77 | 86 | 114 | 133 | 134 | 220 | 228 | 243 | 412 => 1.0, // Crafting stations & forges
        19 => 0.5,                                                          // Platform
        28 => 0.0,                                                          // Pots: instant
        30 => 1.0,                                                          // Wood tile
        58 => 3.0,                                                          // Hellstone: 300 hits
        60 | 109 | 112 | 225 | 229 | 383 => 1.0, // Jungle Grass, Hallowed Grass, Pearlsand, Hive, Honey Block, Living Mahogany
        107 | 221 => 2.0,                        // Cobalt & Palladium Ore: 200 hits
        108 | 222 => 3.0,                        // Mythril & Orichalcum Ore: 300 hits
        111 | 223 => 4.0,                        // Adamantite & Titanium Ore: 400 hits
        117 => 2.0,                              // Pearlstone: 200 hits
        230 => 1.5,                              // Crispy Honey Block
        _ => match crate::tile_object_catalog::tile_min_pickaxe_power(tile_id) {
            150.. => 4.0,
            110..=149 => 3.0,
            65..=109 => 2.0,
            50..=64 => 1.5,
            _ => 1.0,
        },
    }
}

/// Resolves the authentic item dropped when a tile is mined.
pub fn get_tile_drop(tile_id: u16) -> Option<(ItemId, i32)> {
    if tile_id == 17 {
        return Some((ItemId(33), 1));
    }
    match tile_id {
        646 => Some((ItemId(5322), 1)),
        56 => Some((ItemId(173), 1)),
        41 => Some((ItemId(134), 1)),
        43 => Some((ItemId(137), 1)),
        44 => Some((ItemId(139), 1)),
        0 | 2 | 23 | 199 => Some((ItemId::DIRT_BLOCK, 1)), // Dirt and ordinary/evil grass
        1 => Some((ItemId::STONE_BLOCK, 1)),               // Stone drops Stone Block
        4 => Some((ItemId::TORCH, 1)),                     // Torch
        5 | 72 | 323 | 583..=589 | 596 | 616 | 634 => Some((ItemId::WOOD, 2)), // All Trees drop Wood
        6 => Some((ItemId::new(11), 1)),                                       // Iron Ore
        7 => Some((ItemId::new(12), 1)),                                       // Copper Ore
        8 => Some((ItemId::new(13), 1)),                                       // Gold Ore
        9 => Some((ItemId::new(14), 1)),                                       // Silver Ore
        10 | 11 => Some((ItemId::new(25), 1)),                                 // Wood Door
        13 => Some((ItemId(31), 1)),                                           // Bottle
        12 => Some((ItemId(29), 1)),                                           // Life Crystal
        16 => Some((ItemId::IRON_ANVIL, 1)),                                   // Iron Anvil
        18 => Some((ItemId::new(36), 1)),                                      // Work Bench
        19 => Some((ItemId::new(94), 1)),                                      // Wood Platform
        21 => Some((ItemId::new(48), 1)),                                      // Chest
        22 => Some((ItemId::DEMONITE_ORE, 1)),                                 // Demonite Ore
        24 => Some((ItemId(60), 1)), // Corrupt Plants / Vile Mushroom
        25 => Some((ItemId(61), 1)),
        27 => Some((ItemId(63), 1)),         // Sunflower
        29 => Some((ItemId::PIGGY_BANK, 1)), // Piggy Bank
        37 => Some((ItemId::METEORITE, 1)),
        49 => Some((ItemId(148), 1)),           // Water Candle
        51 => Some((ItemId(150), 1)),           // Cobweb
        53 => Some((ItemId(169), 1)),           // Sand Block
        54 => Some((ItemId(170), 1)),           // Glass
        57 => Some((ItemId(172), 1)),           // Ash Block
        58 => Some((ItemId(174), 1)),           // Hellstone
        59 | 60 | 70 => Some((ItemId(176), 1)), // Mud, Jungle Grass & Mushroom Grass drop Mud Block
        63..=68 => Some((ItemId(i32::from(tile_id) + 114), 1)), // Sapphire through Diamond
        71 => Some((ItemId(183), 1)),           // Glowing Mushroom
        77 => Some((ItemId(221), 1)),           // Hellforge
        86 => Some((ItemId(332), 1)),           // Loom
        107 => Some((ItemId(364), 1)),          // Cobalt Ore
        108 => Some((ItemId(365), 1)),          // Mythril Ore
        109 => Some((ItemId::DIRT_BLOCK, 1)),   // Hallowed Grass drops Dirt
        111 => Some((ItemId(366), 1)),          // Adamantite Ore
        112 | 116 => Some((ItemId(408), 1)),    // Pearlsand / Ebonsand
        114 => Some((ItemId::TINKERERS_WORKSHOP, 1)),
        117 => Some((ItemId(409), 1)), // Pearlstone
        123 => Some((ItemId(424), 1)), // Silt Block
        129 => Some((ItemId(502), 1)), // Crystal Shard
        133 => Some((ItemId(524), 1)), // Hardmode Forge (Adamantite Forge)
        134 => Some((ItemId(525), 1)), // Hardmode Anvil (Mythril Anvil)
        135 => Some((ItemId(529), 1)), // Pressure Plate
        136 => Some((ItemId(580), 1)), // Switch
        137 => Some((ItemId(539), 1)), // Dart Trap
        138 => Some((ItemId(540), 1)), // Boulder
        141 => Some((ItemId(544), 1)), // Explosives
        144 => Some((ItemId(583), 1)), // 1-Second Timer
        147 => Some((ItemId(593), 1)), // Snow Block
        161 => Some((ItemId(664), 1)), // Ice Block
        166..=169 => Some((ItemId(i32::from(tile_id) + 533), 1)), // Tin through Platinum Ore
        191 => Some((ItemId::WOOD, 1)), // Living Wood
        201 => Some((ItemId(2887), 1)), // Crimson Plants / Vicious Mushroom
        204 => Some((ItemId::CRIMTANE_ORE, 1)),
        203 => Some((ItemId(836), 1)),
        211 => Some((ItemId(947), 1)), // Chlorophyte Ore
        220 => Some((ItemId::SOLIDIFIER, 1)),
        221 => Some((ItemId(1104), 1)), // Palladium Ore
        222 => Some((ItemId(1105), 1)), // Orichalcum Ore
        223 => Some((ItemId(1106), 1)), // Titanium Ore
        224 => Some((ItemId(1103), 1)), // Slush Block
        225 => Some((ItemId::HIVE_BLOCK, 1)),
        226 => Some((ItemId(1101), 1)), // Lihzahrd Brick
        228 => Some((ItemId(1110), 1)), // Dye Vat
        229 => Some((ItemId::HONEY_BLOCK, 1)),
        230 => Some((ItemId(1126), 1)), // Crispy Honey Block
        231 => None,                    // Larva (spawns Queen Bee, no drop)
        234 => Some((ItemId(1246), 1)), // Crimsand Block
        235 => Some((ItemId(1447), 1)), // Teleporter
        236 => Some((ItemId(1291), 1)), // Life Fruit
        243 => Some((ItemId::IMBUING_STATION, 1)),
        314 => Some((ItemId(2340), 1)), // Minecart Track
        367 => Some((ItemId(3081), 1)), // Marble Block
        368 => Some((ItemId(3086), 1)), // Granite Block
        383 => Some((ItemId(620), 1)),  // Living Mahogany drops Rich Mahogany wood
        28 => Some((ItemId::TORCH, 2)), // Pot drops torches/loot
        30 => Some((ItemId::WOOD, 1)),  // Wood tile drops Wood
        85 => Some((ItemId(321), 1)),   // Tombstone
        157 => Some((ItemId(619), 1)),
        158 => Some((ItemId(620), 1)),
        159 => Some((ItemId(621), 1)),
        208 => Some((ItemId(911), 1)),
        253 => Some((ItemId(1729), 1)),
        321 => Some((ItemId(2503), 1)),
        322 => Some((ItemId(2504), 1)),
        372 => Some((ItemId(3114), 1)), // Peace Candle
        412 => Some((ItemId(3549), 1)), // Ancient Manipulator
        597 => Some((ItemId(4876), 1)), // Pylon
        618 => Some((ItemId(4090), 1)), // Shell Pile
        635 => Some((ItemId(5215), 1)),
        659 => Some((ItemId(5349), 1)), // Aetherium Block
        _ => None,
    }
}

/// Errors returned by [`try_block_swap`] when an in-place block swap cannot be performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockSwapError {
    OutOfBounds,
    EmptyTarget,
    SameTile,
    NonSolidTarget,
    NonSolidReplacement,
    ProtectedTile,
    ProtectedAbove,
    InsufficientPickaxePower,
}

/// Atomically swaps an existing solid block at `pos` with `new_tile_id` (Terraria 1.4+ Block Swap).
///
/// Enforces:
/// - `best_pickaxe_power >= existing.min_pick_power` (checking both `registry` and hardness table).
/// - Refuses to swap Chests (`21`/`467`), Altars (`26`/`237`), Trees, Orbs (`31`), or Larvae (`231`).
/// - Refuses to swap any block directly supporting a Chest, Tree, or Altar on `(pos.x, pos.y - 1)`.
/// - Preserves background wall, paint, wires, actuator, slope, and wall coatings while resetting
///   foreground paint/coatings and updating neighbor framing.
///
/// Returns `Ok(Some(dropped_item_id))` (or `Ok(None)` if the replaced tile has no item drop).
pub fn try_block_swap(
    world: &WorldMap,
    registry: &TileRegistry,
    pos: TilePos,
    new_tile_id: TileId,
    best_pickaxe_power: i32,
) -> Result<Option<ItemId>, BlockSwapError> {
    if pos.x < 0
        || pos.y < 0
        || pos.x >= world.width_tiles as i32
        || pos.y >= world.height_tiles as i32
    {
        return Err(BlockSwapError::OutOfBounds);
    }

    let existing = world.get_tile(pos).ok_or(BlockSwapError::OutOfBounds)?;
    if !existing.is_active() {
        return Err(BlockSwapError::EmptyTarget);
    }
    if existing.tile_id == new_tile_id.0 {
        return Err(BlockSwapError::SameTile);
    }
    if matches!(existing.tile_id, 21 | 26 | 31 | 231 | 237 | 467) || is_tree_tile(existing.tile_id)
    {
        return Err(BlockSwapError::ProtectedTile);
    }
    if !existing.is_solid() {
        return Err(BlockSwapError::NonSolidTarget);
    }

    let mut replacement_probe = Tile::EMPTY;
    replacement_probe.set_active(true);
    replacement_probe.tile_id = new_tile_id.0;
    let replacement_solid = registry
        .get(new_tile_id)
        .map_or(replacement_probe.is_solid(), |p| p.solid);
    if !replacement_solid || is_frame_important(new_tile_id.0) {
        return Err(BlockSwapError::NonSolidReplacement);
    }

    // Refuse to swap a block supporting a Chest, Tree, or Altar directly above it
    if pos.y > 0 {
        if let Some(above) = world.get_tile(TilePos::new(pos.x, pos.y - 1)) {
            if above.is_active()
                && (matches!(above.tile_id, 21 | 26 | 237 | 467) || is_tree_tile(above.tile_id))
            {
                return Err(BlockSwapError::ProtectedAbove);
            }
        }
    }

    let reg_min_power = registry
        .get(TileId(existing.tile_id))
        .map(|p| i32::from(p.min_pick_power))
        .unwrap_or(0);
    let required_power = reg_min_power.max(get_min_pickaxe_power(existing.tile_id));
    if best_pickaxe_power < required_power {
        return Err(BlockSwapError::InsufficientPickaxePower);
    }

    let old_tile_id = existing.tile_id;
    let drop_item = get_tile_drop(old_tile_id).map(|(id, _)| id).or_else(|| {
        registry
            .get(TileId(old_tile_id))
            .map(|p| p.drop_item)
            .filter(|id| *id != ItemId::NONE)
    });

    let mut swapped = existing;
    swapped.tile_id = new_tile_id.0;
    swapped.frame_x = -1;
    swapped.frame_y = -1;
    swapped.tile_color = 0;
    swapped._padding[0] &= !0x0a; // Clear foreground coatings; keep wall coatings (0x14)
    world.set_tile(pos, swapped);

    let (fx, fy) = compute_tile_frame(world, pos.x, pos.y);
    swapped.frame_x = fx;
    swapped.frame_y = fy;
    world.set_tile(pos, swapped);
    update_neighbor_frames(world, pos.x, pos.y);

    Ok(drop_item)
}

/// Action performed by [`update_auto_doors`] on a door object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoDoorAction {
    Opened { dir: i32 },
    Closed,
}

/// Event emitted when [`update_auto_doors`] automatically opens or closes a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoDoorEvent {
    pub origin: TilePos,
    pub action: AutoDoorAction,
}

/// Returns true if `tile` is a closed Lihzahrd Temple Door (`Tile 10`, style 11, `frame_y >= 594`).
#[inline]
pub fn is_lihzahrd_temple_door(tile: Tile) -> bool {
    tile.is_active() && tile.tile_id == 10 && tile.frame_y >= 0 && tile.frame_y / 54 == 11
}

/// Automatically opens closed unlockable doors (`Tile 10`) when the player walks within 1.5 tiles
/// in the walking direction (`Tile 11`), respecting Lihzahrd Temple lock (`temple_unlocked`),
/// and automatically closes open doors (`Tile 11`) once the player walks more than 2.5 tiles past.
pub fn update_auto_doors(
    world: &WorldMap,
    player_center: WorldPos,
    player_vel_x: f32,
    temple_unlocked: bool,
) -> Vec<AutoDoorEvent> {
    let mut events = Vec::new();
    let player_tile_x_f = player_center.x() / TILE_SIZE;
    let player_tile = player_center.to_tile_pos();

    // 1. Auto-open closed doors within 1.5 tiles in walking direction
    if player_vel_x.abs() > 0.01 {
        let dir = if player_vel_x >= 0.0 { 1 } else { -1 };
        let mut seen_closed = HashSet::new();

        for dy in -2..=1 {
            for dx in -2..=2 {
                let p = TilePos::new(player_tile.x + dx, player_tile.y + dy);
                let Some(tile) = world.get_tile(p) else {
                    continue;
                };
                if !tile.is_active() || tile.tile_id != 10 || tile.frame_x < 0 || tile.frame_y < 0 {
                    continue;
                }
                let origin = TilePos::new(p.x, p.y - (i32::from(tile.frame_y) / 18) % 3);
                if !seen_closed.insert(origin) {
                    continue;
                }
                let signed_dx = (origin.x as f32 + 0.5) - player_tile_x_f;
                if signed_dx.abs() > 1.5 || signed_dx * (dir as f32) < -0.25 {
                    continue;
                }
                if is_lihzahrd_temple_door(tile) && !temple_unlocked {
                    continue;
                }
                if crate::doors::open(world, origin, dir) {
                    events.push(AutoDoorEvent {
                        origin,
                        action: AutoDoorAction::Opened { dir },
                    });
                }
            }
        }
    }

    // 2. Auto-close open doors once the player has moved > 2.5 tiles past the hinge column
    let player_aabb = AABB::from_pos_size(
        Vec2::new(player_center.x() - 10.0, player_center.y() - 21.0),
        Vec2::new(20.0, 42.0),
    );
    let mut seen_open = HashSet::new();
    for dy in -3..=2 {
        for dx in -6..=6 {
            let p = TilePos::new(player_tile.x + dx, player_tile.y + dy);
            let Some(tile) = world.get_tile(p) else {
                continue;
            };
            if !tile.is_active() || tile.tile_id != 11 || tile.frame_x < 0 || tile.frame_y < 0 {
                continue;
            }
            let left = p.x - (i32::from(tile.frame_x) % 36) / 18;
            let top = p.y - (i32::from(tile.frame_y) / 18) % 3;
            let hinge_x = left + i32::from(tile.frame_x % 72 >= 36);
            let hinge_origin = TilePos::new(hinge_x, top);
            if !seen_open.insert(hinge_origin) {
                continue;
            }
            let dist_tiles = (player_tile_x_f - (hinge_x as f32 + 0.5)).abs();
            if dist_tiles > 2.5 && crate::doors::close(world, p, &[player_aabb]) {
                events.push(AutoDoorEvent {
                    origin: hinge_origin,
                    action: AutoDoorAction::Closed,
                });
            }
        }
    }

    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mine_dirt_block() {
        let world = WorldMap::new(10, 10);
        let mut interaction = TileInteractionManager::new();

        let pos = TilePos::new(3, 3);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 0; // Dirt
        world.set_tile(pos, tile);

        // Strike with Copper Pickaxe (power 35)
        let hit1 = interaction.mine_tile(&world, pos, 35, 0);
        assert_eq!(hit1, None); // 35 / 100: not broken yet
        assert!(world.get_tile(pos).unwrap().is_active());

        let hit2 = interaction.mine_tile(&world, pos, 35, 0);
        assert_eq!(hit2, None); // 70 / 100: not broken yet

        let hit3 = interaction.mine_tile(&world, pos, 35, 0);
        // 105 / 100: breaks!
        assert_eq!(hit3, Some((ItemId::DIRT_BLOCK, 1)));
        assert!(!world.get_tile(pos).unwrap().is_active());
    }

    #[test]
    fn test_can_place_tile_rules() {
        let world = WorldMap::new(10, 10);
        // Place solid ground at (5, 6)
        let mut ground = Tile::EMPTY;
        ground.set_active(true);
        ground.tile_id = 1; // Stone
        world.set_tile(TilePos::new(5, 6), ground);

        let player_pos = WorldPos::new(100.0, 100.0);
        let player_size = Vec2::new(20.0, 42.0);

        // Can place directly above ground at (5, 5)
        let can_place = TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(5, 5),
            TileId::DIRT,
            player_pos,
            player_size,
        );
        assert!(can_place, "Tile adjacent to ground must be placeable");

        // Cannot place in empty sky at (2, 2) with no neighbors or walls
        let floating_sky = TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(2, 2),
            TileId::DIRT,
            player_pos,
            player_size,
        );
        assert!(
            !floating_sky,
            "Floating sky tile without neighbors or walls cannot be placed"
        );
    }

    #[test]
    fn test_pickaxe_power_ore_gating() {
        let world = WorldMap::new(10, 10);
        let mut interaction = TileInteractionManager::new();

        // Place Gold Ore (tile 8, requires 45% pickaxe power)
        let gold_pos = TilePos::new(4, 4);
        let mut gold_tile = Tile::EMPTY;
        gold_tile.set_active(true);
        gold_tile.tile_id = 8;
        world.set_tile(gold_pos, gold_tile);

        // Strike with Copper Pickaxe (power 35) -> Should FAIL (return None, 0 damage)
        let fail_hit = interaction.mine_tile(&world, gold_pos, 35, 0);
        assert_eq!(fail_hit, None);
        assert_eq!(
            interaction.damage_map.get(&gold_pos),
            None,
            "Copper Pickaxe cannot damage Gold Ore"
        );

        // Strike with Gold Pickaxe (power 55) -> Should SUCCEED in damaging and breaking
        let hit1 = interaction.mine_tile(&world, gold_pos, 55, 0);
        assert_eq!(hit1, None); // 55 / 200: damaged
        assert_eq!(interaction.damage_map.get(&gold_pos), Some(&55));

        interaction.mine_tile(&world, gold_pos, 55, 0); // 110 / 200
        interaction.mine_tile(&world, gold_pos, 55, 0); // 165 / 200
        let break_hit = interaction.mine_tile(&world, gold_pos, 55, 0); // 220 / 200 -> broke!

        assert_eq!(break_hit, Some((ItemId::new(13), 1))); // Gold Ore item
        assert!(!world.get_tile(gold_pos).unwrap().is_active());
    }

    #[test]
    fn test_world_layer_classification() {
        let surface_layer = 337.0;
        let rock_layer = 427.0;
        let max_y = 1200;

        assert_eq!(
            get_world_layer(50, surface_layer, rock_layer, max_y),
            WorldLayer::Sky
        );
        assert_eq!(
            get_world_layer(250, surface_layer, rock_layer, max_y),
            WorldLayer::Surface
        );
        assert_eq!(
            get_world_layer(380, surface_layer, rock_layer, max_y),
            WorldLayer::Underground
        );
        assert_eq!(
            get_world_layer(500, surface_layer, rock_layer, max_y),
            WorldLayer::Caverns
        );
        assert_eq!(
            get_world_layer(1100, surface_layer, rock_layer, max_y),
            WorldLayer::Underworld
        );
    }

    #[test]
    fn test_anvil_and_workbench_2x1_validation_drops_and_tabletop_cascade() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        world.set_tile(TilePos::new(4, 10), stone);
        world.set_tile(TilePos::new(5, 10), stone);
        world.set_tile(TilePos::new(8, 10), stone);
        // Only left column supported at x=8 (x=9 empty)
        let player_pos = WorldPos::new(0.0, 0.0);
        let player_size = Vec2::new(20.0, 42.0);

        assert!(!TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(8, 9),
            TileId::new(16),
            player_pos,
            player_size,
        ));
        assert!(!TileInteractionManager::place_tile(
            &world,
            TilePos::new(8, 9),
            TileId::new(16),
        ));

        // Place Iron Anvil (16) on valid 2x1 stone floor, then mine its right half
        assert!(TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(4, 9),
            TileId::new(16),
            player_pos,
            player_size,
        ));
        assert!(TileInteractionManager::place_tile(
            &world,
            TilePos::new(4, 9),
            TileId::new(16),
        ));
        let drop1 = interaction.mine_tile(&world, TilePos::new(5, 9), 50, 0);
        assert_eq!(drop1, None);
        let drop2 = interaction.mine_tile(&world, TilePos::new(5, 9), 50, 0);
        assert_eq!(drop2, Some((ItemId::IRON_ANVIL, 1)));
        assert!(!world.get_tile(TilePos::new(4, 9)).unwrap().is_active());
        assert!(!world.get_tile(TilePos::new(5, 9)).unwrap().is_active());

        // Place Work Bench (18) + Placed Bottle (13) on left + Water Candle (49) on right
        assert!(TileInteractionManager::place_tile(
            &world,
            TilePos::new(4, 9),
            TileId::WORK_BENCH,
        ));
        assert!(TileInteractionManager::place_tile(
            &world,
            TilePos::new(4, 8),
            TileId::new(13),
        ));
        assert!(TileInteractionManager::place_tile(
            &world,
            TilePos::new(5, 8),
            TileId::new(49),
        ));

        // Breaking floor tile under left column detaches Work Bench + cascades Bottle & Candle
        assert_eq!(
            interaction.mine_tile(&world, TilePos::new(4, 10), 200, 0),
            Some((ItemId::STONE_BLOCK, 1))
        );
        assert!(!world.get_tile(TilePos::new(4, 9)).unwrap().is_active());
        assert!(!world.get_tile(TilePos::new(5, 9)).unwrap().is_active());
        assert!(!world.get_tile(TilePos::new(4, 8)).unwrap().is_active());
        assert!(!world.get_tile(TilePos::new(5, 8)).unwrap().is_active());
        assert!(interaction
            .detached_drops
            .contains(&(TilePos::new(4, 9), ItemId::new(36))));
        assert!(interaction
            .detached_drops
            .contains(&(TilePos::new(4, 8), ItemId(31))));
        assert!(interaction
            .detached_drops
            .contains(&(TilePos::new(5, 8), ItemId(148))));
    }

    #[test]
    fn test_altar_pickaxe_protection_and_3x2_clear() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();
        for row in 0..2 {
            for col in 0..3 {
                let mut altar = Tile::EMPTY;
                altar.set_active(true);
                altar.tile_id = 26;
                altar.frame_x = 54 + col * 18;
                altar.frame_y = row * 18;
                world.set_tile(TilePos::new(6 + col as i32, 6 + row as i32), altar);
            }
        }

        // Pickaxe cannot mine or damage an Altar (26)
        assert_eq!(
            interaction.mine_tile(&world, TilePos::new(7, 7), 200, 0),
            None
        );
        assert!(!interaction.damage_map.contains_key(&TilePos::new(7, 7)));
        assert!(world.get_tile(TilePos::new(7, 7)).unwrap().is_active());

        // clear_multitile_object clears the remaining 5 tiles around a broken Altar cell
        let broken = world.get_tile(TilePos::new(7, 7)).unwrap();
        let cleared = clear_multitile_object(&world, TilePos::new(7, 7), broken);
        assert_eq!(cleared.len(), 5);
        for row in 0..2 {
            for col in 0..3 {
                let pos = TilePos::new(6 + col, 6 + row);
                if pos != TilePos::new(7, 7) {
                    assert!(!world.get_tile(pos).unwrap().is_active());
                }
            }
        }
    }

    #[test]
    fn test_bottle_and_candle_tabletop_support_rejects_metal_bars() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();
        let player_pos = WorldPos::new(0.0, 0.0);
        let player_size = Vec2::new(20.0, 42.0);

        // Metal Bars (239) must NOT support Bottles (13) or Candles (49, 372, 646) in 1.4.5.0
        let mut bar = Tile::EMPTY;
        bar.set_active(true);
        bar.tile_id = 239;
        world.set_tile(TilePos::new(5, 10), bar);
        for tile_id in [13, 49, 372, 646] {
            assert!(!TileInteractionManager::can_place_tile(
                &world,
                TilePos::new(5, 9),
                TileId::new(tile_id),
                player_pos,
                player_size,
            ));
            assert!(!TileInteractionManager::place_tile(
                &world,
                TilePos::new(5, 9),
                TileId::new(tile_id),
            ));
        }

        // Ordinary stone block (1) must NOT support Bottle (13)
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        world.set_tile(TilePos::new(6, 10), stone);
        assert!(!TileInteractionManager::can_place_tile(
            &world,
            TilePos::new(6, 9),
            TileId::new(13),
            player_pos,
            player_size,
        ));

        // Flat tabletops (Platform 19, Table top 14, Dresser 88, Bookcase 101, Piano 87, Planter Box 380) allow Bottle (13)
        for (idx, tile_id) in [19_u16, 14, 87, 88, 101, 380].into_iter().enumerate() {
            let x = 8 + idx as i32;
            let mut top = Tile::EMPTY;
            top.set_active(true);
            top.tile_id = tile_id;
            world.set_tile(TilePos::new(x, 10), top);
            assert!(TileInteractionManager::place_tile(
                &world,
                TilePos::new(x, 9),
                TileId::new(13),
            ));
            assert_eq!(
                interaction.mine_tile(&world, TilePos::new(x, 9), 35, 0),
                Some((ItemId(31), 1))
            );
        }

        // Peace Candle (372) places on Planter Box (380) and drops ItemId(3114) when mined
        assert!(TileInteractionManager::place_tile(
            &world,
            TilePos::new(13, 9),
            TileId::new(372),
        ));
        assert_eq!(
            interaction.mine_tile(&world, TilePos::new(13, 9), 35, 0),
            Some((ItemId(3114), 1))
        );
    }

    #[test]
    fn test_tombstone_2x2_clear_drop_and_floor_detachment() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for x in [4, 5, 10, 11] {
            world.set_tile(TilePos::new(x, 10), stone);
        }

        let place_tombstone = |ox: i32, oy: i32| {
            for row in 0..2 {
                for col in 0..2 {
                    let mut tomb = Tile::EMPTY;
                    tomb.set_active(true);
                    tomb.tile_id = 85;
                    tomb.frame_x = col * 18;
                    tomb.frame_y = row * 18;
                    world.set_tile(TilePos::new(ox + col as i32, oy + row as i32), tomb);
                }
            }
        };

        // Mining any cell of a 2x2 Tombstone clears all 4 cells and drops ItemId(321)
        place_tombstone(4, 8);
        assert_eq!(
            interaction.mine_tile(&world, TilePos::new(5, 9), 50, 0),
            None
        );
        assert_eq!(
            interaction.mine_tile(&world, TilePos::new(5, 9), 50, 0),
            Some((ItemId(321), 1))
        );
        for row in 8..=9 {
            for col in 4..=5 {
                assert!(!world.get_tile(TilePos::new(col, row)).unwrap().is_active());
            }
        }

        // Mining floor under one column of a Tombstone detaches all 4 cells and queues ItemId(321)
        place_tombstone(10, 8);
        assert_eq!(
            interaction.mine_tile(&world, TilePos::new(10, 10), 200, 0),
            Some((ItemId::STONE_BLOCK, 1))
        );
        assert!(interaction
            .detached_drops
            .contains(&(TilePos::new(10, 8), ItemId(321))));
        for row in 8..=9 {
            for col in 10..=11 {
                assert!(!world.get_tile(TilePos::new(col, row)).unwrap().is_active());
            }
        }
    }

    #[test]
    fn test_m11_crafting_stations_placement_mining_and_detachment() {
        let world = WorldMap::new(30, 30);
        let mut interaction = TileInteractionManager::new();

        // Prepare floor at y = 10 for x = 0..30
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for x in 0..30 {
            world.set_tile(TilePos::new(x, 10), stone);
        }

        // Test Loom (86, 3x2) placement and pickaxe mining
        let loom_pos = TilePos::new(2, 8);
        assert!(TileInteractionManager::place_tile(
            &world,
            loom_pos,
            TileId::new(86)
        ));
        for dy in 0..2 {
            for dx in 0..3 {
                let t = world
                    .get_tile(TilePos::new(loom_pos.x + dx, loom_pos.y + dy))
                    .unwrap();
                assert!(t.is_active());
                assert_eq!(t.tile_id, 86);
                assert_eq!(t.frame_x, (dx * 18) as i16);
                assert_eq!(t.frame_y, (dy * 18) as i16);
            }
        }
        // Mining Loom cell (3, 9) clears all 6 cells and drops Loom (ItemId(332))
        let loom_drop = interaction.mine_tile(&world, TilePos::new(3, 9), 100, 0);
        assert_eq!(loom_drop, Some((ItemId(332), 1)));
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(loom_pos.x + dx, loom_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Test Tinkerer's Workshop (114, 3x2) floor detachment
        let tw_pos = TilePos::new(6, 8);
        assert!(TileInteractionManager::place_tile(
            &world,
            tw_pos,
            TileId::new(114)
        ));
        // Mine the floor tile underneath at (7, 10)
        let floor_drop = interaction.mine_tile(&world, TilePos::new(7, 10), 200, 0);
        assert_eq!(floor_drop, Some((ItemId::STONE_BLOCK, 1)));
        assert!(interaction
            .detached_drops
            .contains(&(tw_pos, ItemId::TINKERERS_WORKSHOP)));
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(tw_pos.x + dx, tw_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Test Solidifier (220, 3x3) placement and mining
        let solid_pos = TilePos::new(10, 7);
        assert!(TileInteractionManager::place_tile(
            &world,
            solid_pos,
            TileId::new(220)
        ));
        let solid_drop = interaction.mine_tile(&world, TilePos::new(11, 8), 100, 0);
        assert_eq!(solid_drop, Some((ItemId::SOLIDIFIER, 1)));
        for dy in 0..3 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(solid_pos.x + dx, solid_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Test Dye Vat (228, 3x3) floor detachment
        let dye_pos = TilePos::new(14, 7);
        assert!(TileInteractionManager::place_tile(
            &world,
            dye_pos,
            TileId::new(228)
        ));
        interaction.mine_tile(&world, TilePos::new(15, 10), 200, 0);
        assert!(interaction
            .detached_drops
            .contains(&(dye_pos, ItemId(1110))));
        for dy in 0..3 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(dye_pos.x + dx, dye_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Test Imbuing Station (243, 3x3) placement and mining
        let imbue_pos = TilePos::new(18, 7);
        assert!(TileInteractionManager::place_tile(
            &world,
            imbue_pos,
            TileId::new(243)
        ));
        let imbue_drop = interaction.mine_tile(&world, TilePos::new(19, 9), 100, 0);
        assert_eq!(imbue_drop, Some((ItemId::IMBUING_STATION, 1)));
        for dy in 0..3 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(imbue_pos.x + dx, imbue_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }
    }

    #[test]
    fn test_m11_queen_bee_larva_break_and_support_cascade() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();

        // Floor at y = 10
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for x in 0..20 {
            world.set_tile(TilePos::new(x, 10), stone);
        }

        // Place Larva (Tile 231, 3x3) at (5, 7)
        let larva_pos = TilePos::new(5, 7);
        assert!(place_larva(&world, larva_pos));
        for dy in 0..3 {
            for dx in 0..3 {
                let t = world
                    .get_tile(TilePos::new(larva_pos.x + dx, larva_pos.y + dy))
                    .unwrap();
                assert!(t.is_active());
                assert_eq!(t.tile_id, 231);
            }
        }

        // Strike Larva with 1 pickaxe hit at sub-cell (6, 8)
        let drop = interaction.mine_tile(&world, TilePos::new(6, 8), 1, 0);
        assert_eq!(drop, None, "Larva drops no item");
        assert!(interaction.queen_bee_larva_broken);
        assert_eq!(interaction.take_queen_bee_spawn(), Some(larva_pos));
        assert!(!interaction.queen_bee_larva_broken);
        for dy in 0..3 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(larva_pos.x + dx, larva_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Test Larva break on floor destruction
        let larva_pos2 = TilePos::new(10, 7);
        assert!(place_larva(&world, larva_pos2));
        // Mining floor under cell (11, 10)
        interaction.mine_tile(&world, TilePos::new(11, 10), 200, 0);
        assert!(interaction.queen_bee_larva_broken);
        assert_eq!(interaction.take_queen_bee_spawn(), Some(larva_pos2));
        for dy in 0..3 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(larva_pos2.x + dx, larva_pos2.y + dy))
                    .unwrap()
                    .is_active());
            }
        }
    }

    #[test]
    fn test_m11_hive_break_and_rolls() {
        let world = WorldMap::new(10, 10);
        let mut interaction = TileInteractionManager::new();

        // Place Hive block (Tile 225)
        let pos = TilePos::new(4, 4);
        let mut hive = Tile::EMPTY;
        hive.set_active(true);
        hive.tile_id = 225;
        world.set_tile(pos, hive);

        // Mine Hive block (power 100)
        let drop = interaction.mine_tile(&world, pos, 100, 0);
        assert_eq!(drop, Some((ItemId::HIVE_BLOCK, 1)));
        assert!(!world.get_tile(pos).unwrap().is_active());
        let event = interaction.take_hive_break();
        assert!(event.is_some());

        // Test deterministic HiveBreakEvent roll
        let ev1 = HiveBreakEvent::roll(TilePos::new(10, 20), 42);
        let ev2 = HiveBreakEvent::roll(TilePos::new(10, 20), 42);
        assert_eq!(ev1.spawn_honey, ev2.spawn_honey);
        assert_eq!(ev1.spawn_bee, ev2.spawn_bee);
    }

    #[test]
    fn test_m12_hellstone_mining_and_underworld_lava_release() {
        let world = WorldMap::new(30, 30);
        let mut interaction = TileInteractionManager::new();
        // In this 30-high world, underworld starts at (30 * 4)/5 = 24.
        let underworld_pos = TilePos::new(10, 26);
        let surface_pos = TilePos::new(10, 5);

        // Place Hellstone (58) at both positions
        let mut hellstone = Tile::EMPTY;
        hellstone.set_active(true);
        hellstone.tile_id = 58;
        world.set_tile(underworld_pos, hellstone);
        world.set_tile(surface_pos, hellstone);

        // Pickaxe power gating: 55% (Gold Pickaxe) must fail
        assert_eq!(interaction.mine_tile(&world, underworld_pos, 55, 0), None);
        assert!(world.get_tile(underworld_pos).unwrap().is_active());

        // 65% pickaxe power (Nightmare/Deathbringer Pickaxe) can mine Hellstone (hardness 3.0 -> 300 damage)
        // 5 hits of 65 = 325 damage -> breaks!
        for _ in 0..4 {
            assert_eq!(interaction.mine_tile(&world, underworld_pos, 65, 0), None);
        }
        let drop = interaction.mine_tile(&world, underworld_pos, 65, 0);
        assert_eq!(drop, Some((ItemId(174), 1)));

        let broken_underworld = world.get_tile(underworld_pos).unwrap();
        assert!(!broken_underworld.is_active());
        let (liq_type, liq_amt) = broken_underworld.liquid();
        assert_eq!(liq_type, terraria_core::prelude::LiquidType::Lava);
        assert_eq!(
            liq_amt, 128,
            "Underworld Hellstone mining must release half-tile Lava (128)"
        );

        // Surface Hellstone mining: breaks with 100 power in 3 hits, drops ItemId(174), but NO lava
        interaction.mine_tile(&world, surface_pos, 100, 0);
        interaction.mine_tile(&world, surface_pos, 100, 0);
        let surface_drop = interaction.mine_tile(&world, surface_pos, 100, 0);
        assert_eq!(surface_drop, Some((ItemId(174), 1)));
        let broken_surface = world.get_tile(surface_pos).unwrap();
        assert!(!broken_surface.is_active());
        let (surf_liq_type, surf_liq_amt) = broken_surface.liquid();
        assert_eq!(surf_liq_type, terraria_core::prelude::LiquidType::None);
        assert_eq!(surf_liq_amt, 0);
    }

    #[test]
    fn test_m12_hardmode_ore_pickaxe_power_gating() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();

        // 1. Cobalt (107) & Palladium (221): 100% pickaxe required
        let cobalt_pos = TilePos::new(2, 5);
        let mut cobalt = Tile::EMPTY;
        cobalt.set_active(true);
        cobalt.tile_id = 107;
        world.set_tile(cobalt_pos, cobalt);

        // 65% pickaxe fails
        assert_eq!(interaction.mine_tile(&world, cobalt_pos, 65, 0), None);
        assert!(world.get_tile(cobalt_pos).unwrap().is_active());
        // 100% pickaxe succeeds (hardness 2.0 = 200 hits)
        interaction.mine_tile(&world, cobalt_pos, 100, 0);
        let cobalt_drop = interaction.mine_tile(&world, cobalt_pos, 100, 0);
        assert_eq!(cobalt_drop, Some((ItemId(364), 1)));

        // Palladium (221)
        let pal_pos = TilePos::new(4, 5);
        let mut pal = Tile::EMPTY;
        pal.set_active(true);
        pal.tile_id = 221;
        world.set_tile(pal_pos, pal);
        assert_eq!(interaction.mine_tile(&world, pal_pos, 65, 0), None);
        interaction.mine_tile(&world, pal_pos, 100, 0);
        let pal_drop = interaction.mine_tile(&world, pal_pos, 100, 0);
        assert_eq!(pal_drop, Some((ItemId(1104), 1)));

        // 2. Mythril (108) & Orichalcum (222): 110% pickaxe required
        let mythril_pos = TilePos::new(6, 5);
        let mut mythril = Tile::EMPTY;
        mythril.set_active(true);
        mythril.tile_id = 108;
        world.set_tile(mythril_pos, mythril);

        // 100% pickaxe (Molten Pickaxe) fails
        assert_eq!(interaction.mine_tile(&world, mythril_pos, 100, 0), None);
        assert!(world.get_tile(mythril_pos).unwrap().is_active());
        // 110% pickaxe (Cobalt/Palladium Pickaxe) succeeds (hardness 3.0 = 300 hits)
        interaction.mine_tile(&world, mythril_pos, 110, 0);
        interaction.mine_tile(&world, mythril_pos, 110, 0);
        let mythril_drop = interaction.mine_tile(&world, mythril_pos, 110, 0);
        assert_eq!(mythril_drop, Some((ItemId(365), 1)));

        // Orichalcum (222)
        let ori_pos = TilePos::new(8, 5);
        let mut ori = Tile::EMPTY;
        ori.set_active(true);
        ori.tile_id = 222;
        world.set_tile(ori_pos, ori);
        assert_eq!(interaction.mine_tile(&world, ori_pos, 100, 0), None);
        interaction.mine_tile(&world, ori_pos, 110, 0);
        interaction.mine_tile(&world, ori_pos, 110, 0);
        let ori_drop = interaction.mine_tile(&world, ori_pos, 110, 0);
        assert_eq!(ori_drop, Some((ItemId(1105), 1)));

        // 3. Adamantite (111) & Titanium (223): 150% pickaxe required
        let ada_pos = TilePos::new(10, 5);
        let mut ada = Tile::EMPTY;
        ada.set_active(true);
        ada.tile_id = 111;
        world.set_tile(ada_pos, ada);

        // 110% pickaxe fails
        assert_eq!(interaction.mine_tile(&world, ada_pos, 110, 0), None);
        assert!(world.get_tile(ada_pos).unwrap().is_active());
        // 150% pickaxe (Mythril/Orichalcum Pickaxe) succeeds (hardness 4.0 = 400 hits)
        interaction.mine_tile(&world, ada_pos, 150, 0);
        interaction.mine_tile(&world, ada_pos, 150, 0);
        let ada_drop = interaction.mine_tile(&world, ada_pos, 150, 0);
        assert_eq!(ada_drop, Some((ItemId(366), 1)));

        // Titanium (223)
        let tit_pos = TilePos::new(12, 5);
        let mut tit = Tile::EMPTY;
        tit.set_active(true);
        tit.tile_id = 223;
        world.set_tile(tit_pos, tit);
        assert_eq!(interaction.mine_tile(&world, tit_pos, 110, 0), None);
        interaction.mine_tile(&world, tit_pos, 150, 0);
        interaction.mine_tile(&world, tit_pos, 150, 0);
        let tit_drop = interaction.mine_tile(&world, tit_pos, 150, 0);
        assert_eq!(tit_drop, Some((ItemId(1106), 1)));
    }

    #[test]
    fn test_m12_altar_smashing_progression() {
        let world = WorldMap::new(30, 30);
        let mut interaction = TileInteractionManager::new();

        let altar1_pos = TilePos::new(5, 5);
        let altar2_pos = TilePos::new(10, 5);
        let altar3_pos = TilePos::new(15, 5);
        let altar4_pos = TilePos::new(20, 5);

        assert!(place_altar(&world, altar1_pos, false));
        assert!(place_altar(&world, altar2_pos, false));
        assert!(place_altar(&world, altar3_pos, true));
        assert!(place_altar(&world, altar4_pos, false));

        // 1. Strike in pre-hardmode (hard_mode = false) with Pwnhammer (80% hammer) -> Fails & recoils
        assert!(TileInteractionManager::altar_strike_recoil(80, false));
        assert!(!TileInteractionManager::can_smash_altar(80, false));
        assert_eq!(interaction.hammer_tile(&world, altar1_pos, 80, false), None);
        assert!(world.get_tile(altar1_pos).unwrap().is_active());

        // 2. Strike in hardmode (hard_mode = true) with weak hammer (55% hammer) -> Fails & recoils
        assert!(TileInteractionManager::altar_strike_recoil(55, true));
        assert!(!TileInteractionManager::can_smash_altar(55, true));
        assert_eq!(interaction.hammer_tile(&world, altar1_pos, 55, true), None);
        assert!(world.get_tile(altar1_pos).unwrap().is_active());

        // Valid strike with Pwnhammer (>= 80% hammer) in Hardmode does not recoil
        assert!(!TileInteractionManager::altar_strike_recoil(80, true));
        assert!(TileInteractionManager::can_smash_altar(80, true));

        // 3. 1st Altar Smash with Pwnhammer (80% hammer) in hardmode -> Tier 1 Cobalt
        let res1 = interaction
            .hammer_tile(&world, altar1_pos, 80, true)
            .expect("Altar 1 smash must succeed");
        assert_eq!(res1.altars_smashed_count, 1);
        assert_eq!(res1.tier, 1);
        assert_eq!(res1.blessing, HardmodeOreBlessing::Cobalt);
        assert_eq!(res1.ore_tile, TileId(107));
        assert!(res1.spawn_wraith, "Altar smash must flag Wraith spawn");
        assert_eq!(res1.message(), "Your world has been blessed with Cobalt!");
        // All 6 cells of altar 1 must be destroyed
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(altar1_pos.x + dx, altar1_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // 4. 2nd Altar Smash -> Tier 2 Mythril
        let res2 = interaction
            .smash_altar(
                &world,
                TilePos::new(altar2_pos.x + 1, altar2_pos.y),
                80,
                true,
            )
            .expect("Altar 2 smash must succeed");
        assert_eq!(res2.altars_smashed_count, 2);
        assert_eq!(res2.tier, 2);
        assert_eq!(res2.blessing, HardmodeOreBlessing::Mythril);
        assert_eq!(res2.ore_tile, TileId(108));
        assert!(res2.spawn_wraith);
        assert_eq!(res2.message(), "Your world has been blessed with Mythril!");

        // 5. 3rd Altar Smash -> Tier 3 Adamantite
        let res3 = interaction
            .smash_altar(&world, altar3_pos, 80, true)
            .expect("Altar 3 smash must succeed");
        assert_eq!(res3.altars_smashed_count, 3);
        assert_eq!(res3.tier, 3);
        assert_eq!(res3.blessing, HardmodeOreBlessing::Adamantite);
        assert_eq!(res3.ore_tile, TileId(111));
        assert!(res3.spawn_wraith);
        assert_eq!(
            res3.message(),
            "Your world has been blessed with Adamantite!"
        );

        // 6. 4th Altar Smash -> Cycles back to Tier 1, respecting configured Palladium preference
        interaction.tier1_ore = Some(TileId(221));
        let res4 = interaction
            .smash_altar(&world, altar4_pos, 80, true)
            .expect("Altar 4 smash must succeed");
        assert_eq!(res4.altars_smashed_count, 4);
        assert_eq!(res4.tier, 1);
        assert_eq!(res4.blessing, HardmodeOreBlessing::Palladium);
        assert_eq!(res4.ore_tile, TileId(221));
        assert!(res4.spawn_wraith);
        assert_eq!(
            res4.message(),
            "Your world has been blessed with Palladium!"
        );
    }

    #[test]
    fn test_m12_furniture_placement_mining_and_detachment() {
        let world = WorldMap::new(30, 30);
        let mut interaction = TileInteractionManager::new();

        // Floor at y = 10
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for x in 0..30 {
            world.set_tile(TilePos::new(x, 10), stone);
        }

        // Hellforge (77, 3x2)
        let hf_pos = TilePos::new(2, 8);
        assert!(TileInteractionManager::place_tile(
            &world,
            hf_pos,
            TileId::new(77)
        ));
        let hf_drop = interaction.mine_tile(&world, TilePos::new(3, 8), 100, 0);
        assert_eq!(hf_drop, Some((ItemId(221), 1)));
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(hf_pos.x + dx, hf_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Hardmode Forge (133, 3x2) floor detachment
        let hmf_pos = TilePos::new(6, 8);
        assert!(TileInteractionManager::place_tile(
            &world,
            hmf_pos,
            TileId::new(133)
        ));
        interaction.mine_tile(&world, TilePos::new(7, 10), 200, 0);
        assert!(interaction.detached_drops.contains(&(hmf_pos, ItemId(524))));
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(hmf_pos.x + dx, hmf_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Hardmode Anvil (134, 2x1)
        let hma_pos = TilePos::new(10, 9);
        assert!(TileInteractionManager::place_tile(
            &world,
            hma_pos,
            TileId::new(134)
        ));
        let hma_drop = interaction.mine_tile(&world, TilePos::new(11, 9), 100, 0);
        assert_eq!(hma_drop, Some((ItemId(525), 1)));
        for dx in 0..2 {
            assert!(!world
                .get_tile(TilePos::new(hma_pos.x + dx, hma_pos.y))
                .unwrap()
                .is_active());
        }
    }

    #[test]
    fn test_m13_mechanism_mining_and_actuator_detachment() {
        let world = WorldMap::new(20, 20);
        let mut interaction = TileInteractionManager::new();

        // 1. Solid stone block with actuator placed on it
        let stone_pos = TilePos::new(5, 5);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        stone.set_actuator(true);
        world.set_tile(stone_pos, stone);

        // Mining stone block (requires pickaxe) drops stone and detaches Actuator (Item 849)
        let stone_drop = interaction.mine_tile(&world, stone_pos, 150, 0);
        assert_eq!(stone_drop, Some((ItemId::STONE_BLOCK, 1)));
        assert!(interaction
            .detached_drops
            .contains(&(stone_pos, ItemId(849))));

        // 2. Switch (136) instant break with pickaxe drops Switch (Item 580)
        let sw_pos = TilePos::new(6, 5);
        let mut sw = Tile::EMPTY;
        sw.set_active(true);
        sw.tile_id = 136;
        world.set_tile(sw_pos, sw);
        let sw_drop = interaction.mine_tile(&world, sw_pos, 50, 0);
        assert_eq!(sw_drop, Some((ItemId(580), 1)));

        // 3. Pressure Plate (135) instant break drops Pressure Plate (Item 529)
        let pp_pos = TilePos::new(7, 5);
        let mut pp = Tile::EMPTY;
        pp.set_active(true);
        pp.tile_id = 135;
        world.set_tile(pp_pos, pp);
        let pp_drop = interaction.mine_tile(&world, pp_pos, 50, 0);
        assert_eq!(pp_drop, Some((ItemId(529), 1)));

        // 4. Timer (144) instant break drops 1-Second Timer (Item 583)
        let tm_pos = TilePos::new(8, 5);
        let mut tm = Tile::EMPTY;
        tm.set_active(true);
        tm.tile_id = 144;
        world.set_tile(tm_pos, tm);
        let tm_drop = interaction.mine_tile(&world, tm_pos, 50, 0);
        assert_eq!(tm_drop, Some((ItemId(583), 1)));

        // 5. Dart Trap (137) break drops Dart Trap (Item 539)
        let dt_pos = TilePos::new(9, 5);
        let mut dt = Tile::EMPTY;
        dt.set_active(true);
        dt.tile_id = 137;
        world.set_tile(dt_pos, dt);
        let dt_drop = interaction.mine_tile(&world, dt_pos, 100, 0);
        assert_eq!(dt_drop, Some((ItemId(539), 1)));
    }

    #[test]
    fn test_ancient_manipulator_3x2_placement_mining_and_detachment() {
        let world = WorldMap::new(30, 30);
        let mut interaction = TileInteractionManager::new();

        // Prepare solid floor at y = 10
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for x in 0..30 {
            world.set_tile(TilePos::new(x, 10), stone);
        }

        let player_pos = WorldPos::new(0.0, 0.0);
        let player_size = Vec2::new(20.0, 42.0);
        let am_pos = TilePos::new(4, 8);

        assert!(TileInteractionManager::can_place_tile(
            &world,
            am_pos,
            TileId::new(412),
            player_pos,
            player_size,
        ));
        assert!(TileInteractionManager::place_tile(
            &world,
            am_pos,
            TileId::new(412),
        ));

        for dy in 0..2 {
            for dx in 0..3 {
                let tile = world
                    .get_tile(TilePos::new(am_pos.x + dx, am_pos.y + dy))
                    .unwrap();
                assert!(tile.is_active());
                assert_eq!(tile.tile_id, 412);
                assert_eq!(tile.frame_x, (dx * 18) as i16);
                assert_eq!(tile.frame_y, (dy * 18) as i16);
            }
        }

        // Mining any sub-tile clears all 6 cells and drops Ancient Manipulator (ItemId(3549))
        let drop = interaction.mine_tile(&world, TilePos::new(5, 9), 100, 0);
        assert_eq!(drop, Some((ItemId(3549), 1)));
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(am_pos.x + dx, am_pos.y + dy))
                    .unwrap()
                    .is_active());
            }
        }

        // Floor detachment also clears all 6 cells and queues ItemId(3549)
        let am_pos2 = TilePos::new(12, 8);
        assert!(TileInteractionManager::place_tile(
            &world,
            am_pos2,
            TileId::new(412),
        ));
        let floor_drop = interaction.mine_tile(&world, TilePos::new(13, 10), 200, 0);
        assert_eq!(floor_drop, Some((ItemId::STONE_BLOCK, 1)));
        assert!(interaction
            .detached_drops
            .contains(&(am_pos2, ItemId(3549))));
        for dy in 0..2 {
            for dx in 0..3 {
                assert!(!world
                    .get_tile(TilePos::new(am_pos2.x + dx, am_pos2.y + dy))
                    .unwrap()
                    .is_active());
            }
        }
    }

    #[test]
    fn test_block_swap_rules_pickaxe_gating_and_protected_supports() {
        let world = WorldMap::new(32, 32);
        let registry = TileRegistry::new();

        // Place Stone (min pick 35) with background wall, wire, slope, and coatings
        let pos = TilePos::new(10, 10);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        stone.wall_id = 4;
        stone.wall_color = 9;
        stone.wire_flags = 0b0101;
        stone.tile_color = 12;
        stone.set_slope(terraria_core::types::SlopeType::SlopeDownRight);
        stone._padding[0] = 0x1e; // Both foreground & wall coatings
        world.set_tile(pos, stone);

        // Pickaxe too weak (20 < 35) -> rejected without modifying tile
        assert_eq!(
            try_block_swap(&world, &registry, pos, TileId::WOOD_BLOCK, 20),
            Err(BlockSwapError::InsufficientPickaxePower)
        );
        assert_eq!(world.get_tile(pos).unwrap().tile_id, 1);

        // Sufficient pickaxe (35 >= 35) -> atomic swap to Wood, drops Stone Block (3),
        // preserves wall/wires/slope/wall coatings, clears foreground paint/coatings
        let dropped = try_block_swap(&world, &registry, pos, TileId::WOOD_BLOCK, 35).unwrap();
        assert_eq!(dropped, Some(ItemId::STONE_BLOCK));
        let swapped = world.get_tile(pos).unwrap();
        assert_eq!(swapped.tile_id, TileId::WOOD_BLOCK.0);
        assert_eq!(swapped.wall_id, 4);
        assert_eq!(swapped.wall_color, 9);
        assert_eq!(swapped.wire_flags, 0b0101);
        assert_eq!(swapped.tile_color, 0);
        assert_eq!(swapped._padding[0], 0x14);
        assert_eq!(
            swapped.slope(),
            terraria_core::types::SlopeType::SlopeDownRight
        );

        // Same tile swap rejected
        assert_eq!(
            try_block_swap(&world, &registry, pos, TileId::WOOD_BLOCK, 100),
            Err(BlockSwapError::SameTile)
        );

        // Swapping non-solid replacement (Torch 4) rejected
        assert_eq!(
            try_block_swap(&world, &registry, pos, TileId::TORCH, 100),
            Err(BlockSwapError::NonSolidReplacement)
        );

        // Cannot swap a block supporting a Chest (21), Altar (26), or Tree (5) directly above
        for (idx, above_id) in [21u16, 26, 5].into_iter().enumerate() {
            let p = TilePos::new(15 + idx as i32 * 2, 10);
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 0;
            world.set_tile(p, floor);

            let mut obj = Tile::EMPTY;
            obj.set_active(true);
            obj.tile_id = above_id;
            world.set_tile(TilePos::new(p.x, p.y - 1), obj);

            assert_eq!(
                try_block_swap(&world, &registry, p, TileId::STONE, 200),
                Err(BlockSwapError::ProtectedAbove)
            );
            assert_eq!(
                try_block_swap(
                    &world,
                    &registry,
                    TilePos::new(p.x, p.y - 1),
                    TileId::STONE,
                    200
                ),
                Err(BlockSwapError::ProtectedTile)
            );
        }
    }

    #[test]
    fn test_auto_doors_open_close_and_respect_lihzahrd_temple_lock() {
        let world = WorldMap::new(32, 24);
        let door_origin = TilePos::new(10, 10);
        // Place standard wooden closed door (1x3 at x=10, y=10..=12)
        for dy in 0..3 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = 10;
            t.frame_x = 0;
            t.frame_y = (dy * 18) as i16;
            world.set_tile(TilePos::new(door_origin.x, door_origin.y + dy), t);
        }

        // Player walking right within 1.5 tiles (x = 9.2 -> center 10.5 -> dx = 1.3 <= 1.5)
        let events_open = update_auto_doors(
            &world,
            WorldPos::new(9.2 * TILE_SIZE, 11.5 * TILE_SIZE),
            3.0,
            false,
        );
        assert_eq!(
            events_open,
            vec![AutoDoorEvent {
                origin: door_origin,
                action: AutoDoorAction::Opened { dir: 1 },
            }]
        );
        assert_eq!(world.get_tile(door_origin).unwrap().tile_id, 11);
        assert_eq!(
            world
                .get_tile(TilePos::new(door_origin.x + 1, door_origin.y))
                .unwrap()
                .tile_id,
            11
        );

        // Player at x = 12.0 (dist = 1.5 <= 2.5) -> door stays open
        let events_mid = update_auto_doors(
            &world,
            WorldPos::new(12.0 * TILE_SIZE, 11.5 * TILE_SIZE),
            3.0,
            false,
        );
        assert!(events_mid.is_empty());
        assert_eq!(world.get_tile(door_origin).unwrap().tile_id, 11);

        // Player moves past > 2.5 tiles (x = 13.5 -> dist = 3.0 > 2.5) -> door auto-closes
        let events_close = update_auto_doors(
            &world,
            WorldPos::new(13.5 * TILE_SIZE, 11.5 * TILE_SIZE),
            3.0,
            false,
        );
        assert_eq!(
            events_close,
            vec![AutoDoorEvent {
                origin: door_origin,
                action: AutoDoorAction::Closed,
            }]
        );
        assert_eq!(world.get_tile(door_origin).unwrap().tile_id, 10);

        // Lihzahrd Temple Door (style 11, frame_y >= 594) stays locked when temple_unlocked == false
        let temple_origin = TilePos::new(20, 10);
        for dy in 0..3 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = 10;
            t.frame_x = 0;
            t.frame_y = (594 + dy * 18) as i16;
            world.set_tile(TilePos::new(temple_origin.x, temple_origin.y + dy), t);
        }
        let locked_events = update_auto_doors(
            &world,
            WorldPos::new(19.2 * TILE_SIZE, 11.5 * TILE_SIZE),
            3.0,
            false,
        );
        assert!(locked_events.is_empty());
        assert_eq!(world.get_tile(temple_origin).unwrap().tile_id, 10);

        // Once temple_unlocked == true, Lihzahrd Door opens automatically!
        let unlocked_events = update_auto_doors(
            &world,
            WorldPos::new(19.2 * TILE_SIZE, 11.5 * TILE_SIZE),
            3.0,
            true,
        );
        assert_eq!(
            unlocked_events,
            vec![AutoDoorEvent {
                origin: temple_origin,
                action: AutoDoorAction::Opened { dir: 1 },
            }]
        );
        assert_eq!(world.get_tile(temple_origin).unwrap().tile_id, 11);
    }

    #[test]
    fn tile_object_catalog_has_357_rows_and_multitile_place_break_works_for_core_furniture() {
        use crate::tile_object_catalog::{
            lookup_tile_object, tile_min_pickaxe_power, tile_object_footprint,
            TERRARIA_TILE_OBJECT_CATALOG_LEN, TILE_OBJECT_CATALOG,
        };

        assert_eq!(TERRARIA_TILE_OBJECT_CATALOG_LEN, 357);
        assert_eq!(TILE_OBJECT_CATALOG.len(), 357);
        for pair in TILE_OBJECT_CATALOG.windows(2) {
            assert!(pair[0].tile_id < pair[1].tile_id);
        }
        for row in TILE_OBJECT_CATALOG {
            assert_eq!(lookup_tile_object(row.tile_id), Some(row));
        }

        // Verify tile_min_pickaxe_power integration across all 753 tiles
        for tid in 0..753u16 {
            let cat_min = i32::from(tile_min_pickaxe_power(tid));
            assert!(
                get_min_pickaxe_power(tid) >= cat_min,
                "get_min_pickaxe_power({tid}) must respect tile_min_pickaxe_power ({cat_min})"
            );
        }
        assert_eq!(get_min_pickaxe_power(41), 65); // Blue Dungeon Brick
        assert_eq!(get_min_pickaxe_power(211), 200); // Chlorophyte Ore
        assert_eq!(get_min_pickaxe_power(226), 210); // Lihzahrd Brick
        assert_eq!(get_tile_hardness(211), 4.0);
        assert_eq!(get_tile_hardness(226), 4.0);

        let world = WorldMap::new(64, 40);
        // Solid stone floor at y = 25
        for x in 2..60 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = 1;
            world.set_tile(TilePos::new(x, 25), floor);
        }

        // Test Work Bench (18, 2x1), Furnace (17, 3x2), Chest (21, 2x2), Bed (79, 4x2), Pylon (597, 3x4)
        let cases: [(u16, u16, TilePos, (u8, u8)); 5] = [
            (18, 0, TilePos::new(4, 24), (2, 1)),   // Work Bench
            (17, 0, TilePos::new(10, 23), (3, 2)),  // Furnace
            (21, 13, TilePos::new(16, 23), (2, 2)), // Skyware Chest (style 13)
            (79, 2, TilePos::new(22, 23), (4, 2)),  // Bed (style 2)
            (597, 1, TilePos::new(30, 21), (3, 4)), // Jungle Pylon (style 1)
        ];

        for (tile_id, style, anchor, (ew, eh)) in cases {
            assert_eq!(tile_object_footprint(tile_id), (ew, eh));
            // Reject placement floating in air with no floor support
            assert!(!place_multi_tile_object(
                &world,
                TilePos::new(anchor.x, 5),
                tile_id,
                style
            ));
            // Succeed with solid floor directly underneath
            assert!(place_multi_tile_object(&world, anchor, tile_id, style));
            // Reject overlapping second placement
            assert!(!place_multi_tile_object(&world, anchor, tile_id, style));

            let obj = lookup_tile_object(tile_id).unwrap();
            let (ox, oy) = obj.style_frame_origin(style);
            let stride = obj.cell_stride();
            for dy in 0..i32::from(eh) {
                for dx in 0..i32::from(ew) {
                    let t = world
                        .get_tile(TilePos::new(anchor.x + dx, anchor.y + dy))
                        .unwrap();
                    assert!(t.is_active());
                    assert_eq!(t.tile_id, tile_id);
                    assert_eq!(t.frame_x, ox + (dx as i16) * stride);
                    assert_eq!(t.frame_y, oy + (dy as i16) * stride);
                }
            }

            // Breaking from the bottom-right sub-tile atomically clears the entire object
            let hit = TilePos::new(anchor.x + i32::from(ew) - 1, anchor.y + i32::from(eh) - 1);
            assert_eq!(
                break_multi_tile_object(&world, hit),
                Some((anchor, tile_id))
            );
            for dy in 0..i32::from(eh) {
                for dx in 0..i32::from(ew) {
                    assert!(!world
                        .get_tile(TilePos::new(anchor.x + dx, anchor.y + dy))
                        .unwrap()
                        .is_active());
                }
            }
        }

        // Wall-mounted Painting (240, 3x3) places in open air without floor support and breaks cleanly
        let paint_anchor = TilePos::new(40, 10);
        assert!(place_multi_tile_object(&world, paint_anchor, 240, 5));
        assert_eq!(
            break_multi_tile_object(&world, TilePos::new(42, 12)),
            Some((paint_anchor, 240))
        );
    }

    #[test]
    fn no_fail_tiles_mine_in_one_hit_and_cut_tiles_in_rect_slashes_flora_and_pots_safely() {
        let mut world = WorldMap::new(32, 32);

        // Solid Dirt (0) and Stone (1) ground row at y = 12
        for x in 4..20 {
            let mut ground = Tile::EMPTY;
            ground.set_active(true);
            ground.tile_id = if x % 2 == 0 { 0 } else { 1 };
            world.set_tile(TilePos::new(x, 12), ground);
        }

        // Place cuttable grass (3), vine (52), cobweb (51), and a 2x2 Pot (28) at (10, 10)..=(11, 11)
        let grass_pos = TilePos::new(6, 11);
        let mut grass = Tile::EMPTY;
        grass.set_active(true);
        grass.tile_id = 3;
        world.set_tile(grass_pos, grass);

        let vine_pos = TilePos::new(8, 10);
        let mut vine = Tile::EMPTY;
        vine.set_active(true);
        vine.tile_id = 52;
        world.set_tile(vine_pos, vine);

        let cobweb_pos = TilePos::new(14, 11);
        let mut cobweb = Tile::EMPTY;
        cobweb.set_active(true);
        cobweb.tile_id = 51;
        world.set_tile(cobweb_pos, cobweb);

        let pot_anchor = TilePos::new(10, 10);
        for dy in 0..2 {
            for dx in 0..2 {
                let mut pot = Tile::EMPTY;
                pot.set_active(true);
                pot.tile_id = 28;
                pot.frame_x = (dx * 18) as i16;
                pot.frame_y = (dy * 18) as i16;
                world.set_tile(TilePos::new(pot_anchor.x + dx, pot_anchor.y + dy), pot);
            }
        }

        // Sweep weapon swing rect across (5, 9)..=(15, 12) (includes Dirt/Stone row at y=12!)
        let broken = cut_tiles_in_rect(&mut world, TilePos::new(5, 9), TilePos::new(15, 12));
        assert_eq!(broken.len(), 4);
        assert!(broken.contains(&(grass_pos, 3)));
        assert!(broken.contains(&(vine_pos, 52)));
        assert!(broken.contains(&(cobweb_pos, 51)));
        assert!(broken.contains(&(pot_anchor, 28)));

        // Every cell of the 2x2 Pot, Grass, Vine, and Cobweb must now be inactive
        assert!(!world.get_tile(grass_pos).unwrap().is_active());
        assert!(!world.get_tile(vine_pos).unwrap().is_active());
        assert!(!world.get_tile(cobweb_pos).unwrap().is_active());
        for dy in 0..2 {
            for dx in 0..2 {
                assert!(!world
                    .get_tile(TilePos::new(pot_anchor.x + dx, pot_anchor.y + dy))
                    .unwrap()
                    .is_active());
            }
        }
        // Solid Dirt and Stone beneath must remain completely intact!
        for x in 4..20 {
            let ground = world.get_tile(TilePos::new(x, 12)).unwrap();
            assert!(ground.is_active());
            assert_eq!(ground.tile_id, if x % 2 == 0 { 0 } else { 1 });
        }

        // Verify Main.tileNoFail 1-hit mining (e.g. Cobweb 51, Vine 52, Torch 4, Cracked Brick 481)
        // breaks cleanly in 1 hit even with minimal pickaxe power (1), while Dirt/Stone keep hardness.
        assert_eq!(get_tile_hardness(0), 1.0);
        assert_eq!(get_tile_hardness(1), 1.5);
        assert_eq!(get_tile_hardness(51), 0.0);
        assert_eq!(get_tile_hardness(52), 0.0);
        assert_eq!(get_tile_hardness(481), 0.0);

        let mut mining = TileInteractionManager::new();
        let web2 = TilePos::new(18, 11);
        world.set_tile(web2, cobweb);
        let drop = mining.mine_tile(&world, web2, 1, 0);
        assert_eq!(drop, Some((ItemId(150), 1)));
        assert!(!world.get_tile(web2).unwrap().is_active());
    }
}
