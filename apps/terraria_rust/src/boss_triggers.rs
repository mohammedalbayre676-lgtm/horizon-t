//! Milestone 12 & 15 production boss summoning triggers on [`EngineState`].
//!
//! Enforces vanilla Terraria progression gates, biome/tile prerequisites,
//! atomic consumable deduction, and single-instance boss guards for:
//! - Wall of Flesh (`113`) via Guide Voodoo Doll (`267`) in the Underworld
//! - Plantera (`262`) via breaking Plantera's Bulb (`Tile 238`) post-Mech Bosses
//! - Golem (`245`) via Lihzahrd Power Cell (`1293`) at a Lihzahrd Altar (`Tile 237`) post-Plantera
//! - Lunatic Cultist (`439`) post-Golem
//! - Duke Fishron (`370`) via fishing with Truffle Worm (`2673`) in the Hardmode Ocean

use super::*;

pub(crate) const ITEM_GUIDE_VOODOO_DOLL: ItemId = ItemId(267);
pub(crate) const ITEM_TEMPLE_KEY: ItemId = ItemId(1141);
pub(crate) const ITEM_LIHZAHRD_POWER_CELL: ItemId = ItemId(1293);
pub(crate) const ITEM_BUG_NET: ItemId = ItemId(1991);
pub(crate) const ITEM_TRUFFLE_WORM: ItemId = ItemId(2673);
pub(crate) const ITEM_ANCIENT_MANIPULATOR: ItemId = ItemId(3549);
pub(crate) const ITEM_CELESTIAL_SIGIL: ItemId = ItemId(3601);
pub(crate) const ITEM_PRISMATIC_LACEWING: ItemId = ItemId(4961);

pub(crate) const TILE_LIHZAHRD_DOOR: u16 = 10;
pub(crate) const TILE_LIHZAHRD_ALTAR: u16 = 237;
pub(crate) const TILE_PLANTERA_BULB: u16 = 238;

const TILE_MUD: u16 = 59;
const TILE_JUNGLE_GRASS: u16 = 60;
const TILE_MUSHROOM_GRASS: u16 = 70;
const TILE_GLOWING_MUSHROOM_SMALL: u16 = 71;
const TILE_GLOWING_MUSHROOM_GIANT: u16 = 72;

const NPC_WALL_OF_FLESH: NpcId = NpcId(113);
const NPC_PLANTERA: NpcId = NpcId(262);
const NPC_GOLEM: NpcId = NpcId(245);
const NPC_DUKE_FISHRON: NpcId = NpcId(370);
const NPC_MOON_LORD_CORE: NpcId = NpcId(398);
const NPC_VORTEX_PILLAR: NpcId = NpcId(422);
const NPC_LUNATIC_CULTIST: NpcId = NpcId(439);
const NPC_STARDUST_PILLAR: NpcId = NpcId(493);
const NPC_NEBULA_PILLAR: NpcId = NpcId(507);
const NPC_SOLAR_PILLAR: NpcId = NpcId(517);
const NPC_EMPRESS_OF_LIGHT: NpcId = NpcId(636);

const PLANTERA_BULB_MIN_SPACING: i32 = 60;

/// Returns `true` when `tile` is an active closed Lihzahrd Door (Tile 10, style 11: `frame_y` in `594..648`).
#[allow(dead_code)]
pub(crate) fn is_lihzahrd_door_tile(tile: &terraria_world::tile::Tile) -> bool {
    tile.is_active() && tile.tile_id == TILE_LIHZAHRD_DOOR && (594..648).contains(&tile.frame_y)
}

/// Returns `true` when `tile` is an active open Lihzahrd Door (Tile 11, style 11: `frame_y` in `594..648`).
pub(crate) fn is_open_lihzahrd_door_tile(tile: &terraria_world::tile::Tile) -> bool {
    tile.is_active() && tile.tile_id == 11 && (594..648).contains(&tile.frame_y)
}

/// Scans the world for any already-open Lihzahrd Door (Tile 11, style 11).
pub(crate) fn world_has_open_lihzahrd_door(world: &terraria_world::world_map::WorldMap) -> bool {
    for chunk_arc in world.chunks.values() {
        let chunk = chunk_arc.read();
        for ly in 0..32usize {
            for lx in 0..32usize {
                let tile = chunk.get_tile(lx, ly);
                if is_open_lihzahrd_door_tile(tile) {
                    return true;
                }
            }
        }
    }
    false
}

#[allow(dead_code)]
fn gcd_usize(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl EngineState {
    fn has_active_npc_kind(&self, npc_type: NpcId) -> bool {
        self.entities
            .npcs
            .iter()
            .any(|npc| npc.npc_type == npc_type && npc.active && npc.hp > 0)
    }

    /// Returns `true` when the player stands inside either surface Ocean edge zone.
    pub(crate) fn is_player_in_ocean(&self) -> bool {
        let tile = WorldPos(self.player.center()).to_tile_pos();
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        crate::town_progression::is_ocean_tile(&self.world, tile, surface_layer)
    }

    /// Breaks a Shadow Orb / Crimson Heart (`Tile 31`, 2x2) with a Hammer (`hammer >= 25`) or explosive,
    /// dropping authentic evil-object rewards and summoning Eater of Worlds / Brain of Cthulhu on every 3rd break.
    pub(crate) fn try_break_evil_orb(
        &mut self,
        pos: TilePos,
        hammer: i32,
        explosive: bool,
    ) -> bool {
        let Some(broken) =
            terraria_world::evil::break_evil_orb(&self.world, pos, hammer, explosive)
        else {
            return false;
        };
        let first = !self.world_header.shadow_orb_smashed;
        self.world_header.shadow_orb_smashed = true;
        self.world_header.shadow_orb_count = (self.world_header.shadow_orb_count % 3 + 1) % 3;
        let count = self.world_header.shadow_orb_count;
        let drop_pos = broken.origin.to_world_top_left();
        let seed = self.world_header.world_id as u64
            ^ (broken.origin.x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (broken.origin.y as u64).rotate_left(32);
        let roll = terraria_items::loot::mix_seed(seed);
        for item in terraria_items::loot::evil_object_rewards(first, broken.crimson, roll) {
            self.entities
                .spawn_dropped_item(item, drop_pos, Vec2::new(0.0, -2.0));
        }
        self.liquid_sim.wake_rect(
            broken.origin,
            TilePos::new(broken.origin.x + 1, broken.origin.y + 1),
        );
        let message = match count {
            1 => Some("A horrible chill goes down your spine..."),
            2 => Some("Screams echo around you..."),
            _ => self
                .summon_evil_boss(broken.crimson)
                .then_some(if broken.crimson {
                    "Brain of Cthulhu has awoken!"
                } else {
                    "Eater of Worlds has awoken!"
                }),
        };
        if let Some(message) = message {
            self.entities.status(message);
            tracing::info!("{}", message);
        }
        true
    }

    /// Spawns Eater of Worlds (Corruption) or Brain of Cthulhu (Crimson) if no evil boss is active.
    pub(crate) fn summon_evil_boss(&mut self, crimson: bool) -> bool {
        if self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && matches!(n.npc_type.0, 13..=15 | 266))
        {
            return false;
        }
        let pos = self.player.body.position;
        if crimson {
            self.entities
                .spawn_brain_of_cthulhu(WorldPos(pos.0 + Vec2::new(150.0, -150.0)));
        } else {
            self.entities
                .spawn_eater_of_worlds(WorldPos(pos.0 + Vec2::new(300.0, 180.0)));
        }
        self.audio.play(SoundId::Roar);
        true
    }

    /// Consumes Worm Food (`70`) in Corruption or Bloody Spine (`1331`) in Crimson to
    /// summon Eater of Worlds or Brain of Cthulhu through ordinary right-click gameplay.
    pub(crate) fn try_use_evil_boss_summon(&mut self, item_id: ItemId) -> bool {
        let crimson = match item_id {
            ItemId::WORM_FOOD => false,
            ItemId::BLOODY_SPINE => true,
            _ => return false,
        };
        if self.player.hp <= 0 || !self.player.inventory.has_item(item_id, 1) {
            return false;
        }
        let tile = WorldPos(self.player.center()).to_tile_pos();
        let live_biome = detect_biome(
            &self.world,
            tile,
            self.world_header.surface_layer,
            self.world_header.rock_layer,
        );
        let in_required_biome = if crimson {
            live_biome == BiomeType::Crimson || self.current_biome == BiomeType::Crimson
        } else {
            live_biome == BiomeType::Corruption || self.current_biome == BiomeType::Corruption
        };
        if !in_required_biome {
            return false;
        }
        if self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && matches!(n.npc_type.0, 13..=15 | 266))
        {
            return false;
        }
        if !self.player.inventory.consume_item(item_id, 1) {
            return false;
        }
        if !self.summon_evil_boss(crimson) {
            let _ = self.player.inventory.add_item(Item::new(item_id, 1), 9999);
            return false;
        }
        let message = if crimson {
            "Brain of Cthulhu has awoken!"
        } else {
            "Eater of Worlds has awoken!"
        };
        self.entities.status(message);
        tracing::info!("{}", message);
        true
    }

    /// Triggers Wall of Flesh (`113`) when using a Guide Voodoo Doll (`267`) in the Underworld.
    ///
    /// Rejects without consuming the doll if the item does not match, the player is dead,
    /// the player lacks the doll, the player is outside the Underworld, or Wall of Flesh is
    /// already active.
    pub(crate) fn try_trigger_wall_of_flesh(&mut self, item_id: ItemId) -> bool {
        if item_id != ITEM_GUIDE_VOODOO_DOLL
            || self.player.hp <= 0
            || !self.player.inventory.has_item(ITEM_GUIDE_VOODOO_DOLL, 1)
            || !terraria_world::biome::is_underworld(
                &self.world,
                self.player.body.position.to_tile_pos(),
            )
            || self.has_active_npc_kind(NPC_WALL_OF_FLESH)
        {
            return false;
        }

        if !self
            .player
            .inventory
            .consume_item(ITEM_GUIDE_VOODOO_DOLL, 1)
        {
            return false;
        }

        for npc in &mut self.entities.npcs {
            if npc.npc_type == NpcId::GUIDE && npc.active && npc.hp > 0 {
                npc.hp = 0;
                npc.active = false;
            }
        }

        let world_width_px = self.world.width_tiles as f32 * TILE_SIZE;
        let player_pos = self.player.body.position;
        let moving_right =
            terraria_entities::underworld::wof_initial_sweep_right(player_pos.x(), world_width_px);
        let min_x = TILE_SIZE * 4.0;
        let max_x = (world_width_px - TILE_SIZE * 4.0).max(min_x);
        let spawn_x = if moving_right {
            (player_pos.x() - 320.0).clamp(min_x, max_x)
        } else {
            (player_pos.x() + 320.0).clamp(min_x, max_x)
        };
        let mouth_pos = WorldPos::new(spawn_x, player_pos.y());

        self.entities.spawn_wall_of_flesh(mouth_pos, moving_right);
        self.audio.play(SoundId::WallOfFleshRoar);
        self.entities.status("Wall of Flesh has awoken!");
        tracing::info!(?mouth_pos, moving_right, "Wall of Flesh has awoken!");
        true
    }

    /// Triggers Plantera (`262`) by clearing Plantera's Bulb (`Tile 238`) after all three
    /// Mechanical Bosses have been defeated in Hardmode.
    pub(crate) fn try_trigger_plantera_from_bulb(&mut self, pos: TilePos) -> bool {
        if !self.world_header.hard_mode
            || !self.world_header.downed_mech_boss_1
            || !self.world_header.downed_mech_boss_2
            || !self.world_header.downed_mech_boss_3
            || self.has_active_npc_kind(NPC_PLANTERA)
        {
            return false;
        }

        let Some(tile) = self.world.get_tile(pos) else {
            return false;
        };
        if !tile.is_active() || tile.tile_id != TILE_PLANTERA_BULB {
            return false;
        }

        // Clear the full 2x2 Plantera's Bulb footprint (or single tile if unframed)
        // while preserving background walls and liquid.
        let fx_offset = if (0..36).contains(&tile.frame_x) {
            i32::from(tile.frame_x / 18)
        } else {
            0
        };
        let fy_offset = if (0..36).contains(&tile.frame_y) {
            i32::from(tile.frame_y / 18)
        } else {
            0
        };
        let origin_x = pos.x - fx_offset;
        let origin_y = pos.y - fy_offset;
        for dy in 0..2 {
            for dx in 0..2 {
                let cell = TilePos::new(origin_x + dx, origin_y + dy);
                if let Some(mut existing) = self
                    .world
                    .get_tile(cell)
                    .filter(|t| t.is_active() && t.tile_id == TILE_PLANTERA_BULB)
                {
                    existing.set_active(false);
                    existing.tile_id = 0;
                    existing.frame_x = 0;
                    existing.frame_y = 0;
                    self.world.set_tile(cell, existing);
                }
            }
        }

        let max_x = ((self.world.width_tiles as f32) * TILE_SIZE - 32.0).max(32.0);
        let max_y = ((self.world.height_tiles as f32) * TILE_SIZE - 32.0).max(32.0);
        let center = pos.to_world_center().0;
        let spawn_pos = WorldPos::new(
            (center.x + 160.0).clamp(32.0, max_x),
            (center.y - 120.0).clamp(32.0, max_y),
        );

        self.entities.summon_plantera(spawn_pos);
        self.audio.play(SoundId::Roar);
        self.entities.status("Plantera has awoken!");
        tracing::info!(?pos, ?spawn_pos, "Plantera has awoken!");
        true
    }

    /// Triggers Golem (`245`) by consuming a Lihzahrd Power Cell (`1293`) at a Lihzahrd Altar
    /// (`Tile 237`) once Plantera has been defeated.
    pub(crate) fn try_trigger_golem_at_altar(&mut self, pos: TilePos, item_id: ItemId) -> bool {
        if item_id != ITEM_LIHZAHRD_POWER_CELL
            || self.player.hp <= 0
            || !self.world_header.downed_plant_boss
            || !self.player.inventory.has_item(ITEM_LIHZAHRD_POWER_CELL, 1)
            || self.has_active_npc_kind(NPC_GOLEM)
        {
            return false;
        }

        let Some(tile) = self.world.get_tile(pos) else {
            return false;
        };
        if !tile.is_active() || tile.tile_id != TILE_LIHZAHRD_ALTAR {
            return false;
        }

        if !self
            .player
            .inventory
            .consume_item(ITEM_LIHZAHRD_POWER_CELL, 1)
        {
            return false;
        }

        let center = pos.to_world_center().0;
        let spawn_pos = WorldPos::new(center.x, (center.y - 96.0).max(32.0));
        self.entities.summon_golem(spawn_pos);
        self.audio.play(SoundId::Roar);
        self.entities.status("Golem has awoken!");
        tracing::info!(?pos, ?spawn_pos, "Golem has awoken!");
        true
    }

    /// Returns true when the Dungeon entrance can normally trigger Lunatic Cultist (`439`).
    ///
    /// Covers first-time post-Golem worlds (`!downed_cultist`), retry after an interrupted or
    /// failed Moon Lord encounter (`!downed_moonlord`), and upgraded legacy worlds with
    /// `downed_cultist=true` and no persisted Lunar Event flags — while never firing during an
    /// active Lunar Event / Moon Lord countdown / live Moon Lord, and never restarting an
    /// already-completed Moon Lord world.
    pub(crate) fn can_trigger_dungeon_cultist(&self) -> bool {
        self.player.hp > 0
            && self.world_header.downed_boss_3
            && self.world_header.downed_golem_boss
            && !self.world_header.downed_moonlord
            && !self.world_header.lunar_apocalypse_is_up
            && self.moon_lord_countdown_ticks == 0
            && self.world_header.dungeon_x > 0
            && !self
                .entities
                .npcs
                .iter()
                .any(|n| n.active && matches!(n.npc_type.0, 398 | 422 | 439 | 493 | 507 | 517))
    }

    /// Triggers Lunatic Cultist (`439`) once Golem has been defeated and no Cultist,
    /// active Lunar Event, countdown, or Moon Lord is currently in progress.
    pub(crate) fn try_trigger_lunatic_cultist(&mut self) -> bool {
        if self.player.hp <= 0
            || !self.world_header.downed_golem_boss
            || self.world_header.lunar_apocalypse_is_up
            || self.moon_lord_countdown_ticks > 0
            || self.has_active_npc_kind(NPC_LUNATIC_CULTIST)
            || self.has_active_npc_kind(NPC_MOON_LORD_CORE)
        {
            return false;
        }

        let max_x = ((self.world.width_tiles as f32) * TILE_SIZE - 32.0).max(32.0);
        let p = self.player.body.position;
        let spawn_pos = WorldPos::new(
            (p.x() + 120.0).clamp(32.0, max_x),
            (p.y() - 160.0).max(32.0),
        );
        self.entities.summon_lunatic_cultist(spawn_pos);
        self.audio.play(SoundId::Roar);
        self.entities.status("Lunatic Cultist has awoken!");
        tracing::info!(?spawn_pos, "Lunatic Cultist has awoken!");
        true
    }

    /// Triggers Duke Fishron (`370`) when fishing in the Hardmode Ocean with a Truffle Worm (`2673`).
    pub(crate) fn try_trigger_duke_fishron_from_fishing(&mut self, bait_id: ItemId) -> bool {
        if bait_id != ITEM_TRUFFLE_WORM
            || self.player.hp <= 0
            || !self.world_header.hard_mode
            || !self.is_player_in_ocean()
            || !self.player.inventory.has_item(ITEM_TRUFFLE_WORM, 1)
            || self.has_active_npc_kind(NPC_DUKE_FISHRON)
        {
            return false;
        }

        if !self.player.inventory.consume_item(ITEM_TRUFFLE_WORM, 1) {
            return false;
        }

        let world_width_px = self.world.width_tiles as f32 * TILE_SIZE;
        let p = self.player.body.position;
        let inward = if p.x() < world_width_px * 0.5 {
            180.0
        } else {
            -180.0
        };
        let spawn_pos = WorldPos::new(
            (p.x() + inward).clamp(32.0, (world_width_px - 32.0).max(32.0)),
            (p.y() - 120.0).max(32.0),
        );
        self.entities.summon_duke_fishron(spawn_pos);
        self.audio.play(SoundId::Roar);
        self.entities.status("Duke Fishron has awoken!");
        tracing::info!(?spawn_pos, "Duke Fishron has awoken!");
        true
    }

    /// Unlocks a Jungle Temple Lihzahrd Door (`Tile 10`, style 11) if needed.
    ///
    /// Returns `true` immediately when `pos` is not a Lihzahrd Door, or when the door
    /// has already been unlocked (`*already_unlocked`) or Golem is already defeated.
    /// Otherwise requires and consumes 1 `ITEM_TEMPLE_KEY` (`1141`).
    #[allow(dead_code)]
    pub(crate) fn try_unlock_lihzahrd_door(
        &mut self,
        pos: TilePos,
        already_unlocked: &mut bool,
    ) -> bool {
        let Some(tile) = self.world.get_tile(pos) else {
            return true;
        };
        if !is_lihzahrd_door_tile(&tile) {
            return true;
        }
        if *already_unlocked || self.world_header.downed_golem_boss {
            return true;
        }
        if !self.player.inventory.has_item(ITEM_TEMPLE_KEY, 1) {
            self.entities
                .status("The Jungle Temple door is locked! (Requires Temple Key)");
            return false;
        }
        if !self.player.inventory.consume_item(ITEM_TEMPLE_KEY, 1) {
            return false;
        }
        *already_unlocked = true;
        self.audio.play(SoundId::Tink);
        self.entities.status("Unlocked the Jungle Temple door!");
        tracing::info!(?pos, "Unlocked the Jungle Temple door with Temple Key");
        true
    }

    /// Atomically opens a closed door (`Tile 10`), checking Lihzahrd Temple lock rules
    /// BEFORE consuming `ITEM_TEMPLE_KEY` (`1141`).
    ///
    /// If the Lihzahrd Door is obstructed on both sides so `doors::open` cannot succeed,
    /// the key is preserved and `self.temple_door_unlocked` remains `false`.
    pub(crate) fn try_open_or_unlock_door(&mut self, pos: TilePos, preferred: i32) -> bool {
        let Some(tile) = self.world.get_tile(pos) else {
            return false;
        };
        if is_lihzahrd_door_tile(&tile)
            && !self.temple_door_unlocked
            && !self.world_header.downed_golem_boss
        {
            if !self.player.inventory.has_item(ITEM_TEMPLE_KEY, 1) {
                self.entities
                    .status("The Jungle Temple door is locked! (Requires Temple Key)");
                return false;
            }
            if !terraria_world::doors::can_open(&self.world, pos, preferred) {
                self.entities.status("The Jungle Temple door is blocked!");
                return false;
            }
            if !terraria_world::doors::open(&self.world, pos, preferred) {
                return false;
            }
            assert!(self.player.inventory.consume_item(ITEM_TEMPLE_KEY, 1));
            self.temple_door_unlocked = true;
            self.unlock_achievement("TEMPLE_RAIDER");
            self.audio.play(SoundId::Tink);
            self.entities.status("Unlocked the Jungle Temple door!");
            tracing::info!(
                ?pos,
                "Atomically unlocked and opened the Jungle Temple door"
            );
            return true;
        }
        terraria_world::doors::open(&self.world, pos, preferred)
    }

    #[allow(dead_code)]
    fn has_plantera_bulb_within(&self, origin: TilePos, radius: i32) -> bool {
        let width = self.world.width_tiles as i32;
        let height = self.world.height_tiles as i32;
        let min_x = (origin.x - radius).max(0);
        let max_x = (origin.x + radius + 1).min(width - 1);
        let min_y = (origin.y - radius).max(0);
        let max_y = (origin.y + radius + 1).min(height - 1);
        let r_sq = i64::from(radius) * i64::from(radius);

        for cy in (min_y / 32)..=(max_y / 32) {
            for cx in (min_x / 32)..=(max_x / 32) {
                let Some(chunk_arc) = self
                    .world
                    .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                else {
                    continue;
                };
                let chunk = chunk_arc.read();
                let x0 = min_x.max(cx * 32);
                let x1 = max_x.min(cx * 32 + 31);
                let y0 = min_y.max(cy * 32);
                let y1 = max_y.min(cy * 32 + 31);
                for y in y0..=y1 {
                    let dy = i64::from(y - origin.y);
                    for x in x0..=x1 {
                        let dx = i64::from(x - origin.x);
                        if dx * dx + dy * dy > r_sq {
                            continue;
                        }
                        let tile = chunk.get_tile((x - cx * 32) as usize, (y - cy * 32) as usize);
                        if tile.is_active() && tile.tile_id == TILE_PLANTERA_BULB {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    #[allow(dead_code)]
    fn is_valid_plantera_bulb_spot(&self, x: i32, y: i32, min_y: i32, max_y: i32) -> bool {
        let width = self.world.width_tiles as i32;
        let height = self.world.height_tiles as i32;
        if x < 1 || x + 1 >= width - 1 || y < min_y || y >= max_y || y + 2 >= height {
            return false;
        }
        for dx in 0..2 {
            let Some(floor) = self.world.get_tile(TilePos::new(x + dx, y + 2)) else {
                return false;
            };
            if !floor.is_active() || !matches!(floor.tile_id, TILE_MUD | TILE_JUNGLE_GRASS) {
                return false;
            }
        }
        for dy in 0..2 {
            for dx in 0..2 {
                let Some(cell) = self.world.get_tile(TilePos::new(x + dx, y + dy)) else {
                    return false;
                };
                if cell.is_active() {
                    return false;
                }
            }
        }
        !self.has_plantera_bulb_within(TilePos::new(x, y), PLANTERA_BULB_MIN_SPACING)
    }

    #[allow(dead_code)]
    fn scan_chunk_for_plantera_bulb(
        &self,
        cx: i32,
        cy: i32,
        min_y: i32,
        max_y: i32,
        seed: u64,
    ) -> Option<TilePos> {
        let width = self.world.width_tiles as i32;
        let chunk_arc = self
            .world
            .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))?;
        let mut candidates = Vec::new();
        {
            let chunk = chunk_arc.read();
            for ly in 0..32usize {
                let floor_y = cy * 32 + ly as i32;
                let bulb_y = floor_y - 2;
                if bulb_y < min_y || bulb_y >= max_y {
                    continue;
                }
                for lx in 0..32usize {
                    let floor_tile = chunk.get_tile(lx, ly);
                    if !floor_tile.is_active()
                        || !matches!(floor_tile.tile_id, TILE_MUD | TILE_JUNGLE_GRASS)
                    {
                        continue;
                    }
                    if ly >= 1 && chunk.get_tile(lx, ly - 1).is_active() {
                        continue;
                    }
                    if ly >= 2 && chunk.get_tile(lx, ly - 2).is_active() {
                        continue;
                    }
                    if lx + 1 < 32 {
                        let right_floor = chunk.get_tile(lx + 1, ly);
                        if !right_floor.is_active()
                            || !matches!(right_floor.tile_id, TILE_MUD | TILE_JUNGLE_GRASS)
                        {
                            continue;
                        }
                    }
                    let x = cx * 32 + lx as i32;
                    if x >= 1 && x + 1 < width - 1 {
                        candidates.push(TilePos::new(x, bulb_y));
                    }
                }
            }
        }
        if candidates.is_empty() {
            return None;
        }
        let start = (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize) % candidates.len();
        for i in 0..candidates.len() {
            let cand = candidates[(start + i) % candidates.len()];
            if self.is_valid_plantera_bulb_spot(cand.x, cand.y, min_y, max_y) {
                return Some(cand);
            }
        }
        None
    }

    /// Grows a natural 2x2 Plantera's Bulb (`Tile 238`) in Underground Jungle once Hardmode
    /// and all three Mechanical Bosses have been defeated.
    ///
    /// Scans Underground Jungle tiles (`y >= surface_layer` and `y < height - 200`) with a
    /// deterministic seeded stride over Jungle column bands (falling back to all loaded chunks),
    /// respects a 60-tile spacing cap around existing bulbs, and preserves background walls.
    #[allow(dead_code)]
    pub(crate) fn try_grow_plantera_bulb(&mut self, seed: u64) -> Option<TilePos> {
        if !self.world_header.hard_mode
            || !self.world_header.downed_mech_boss_1
            || !self.world_header.downed_mech_boss_2
            || !self.world_header.downed_mech_boss_3
        {
            return None;
        }

        let width = self.world.width_tiles as i32;
        let height = self.world.height_tiles as i32;
        let min_y = if self.world_header.surface_layer > 0.0 {
            (self.world_header.surface_layer.ceil() as i32).max(1)
        } else {
            (height / 3).max(1)
        };
        let max_y = (height - 200).min(height - 3);
        if width < 4 || max_y <= min_y {
            return None;
        }

        let min_cy = ((min_y + 2) / 32).max(0);
        let max_cy = ((max_y + 1) / 32).min(self.world.height_chunks as i32 - 1);
        let max_cx = self.world.width_chunks as i32 - 1;
        if min_cy > max_cy || max_cx < 0 {
            return None;
        }

        let mut mixed = seed
            .wrapping_add(0x9E37_79B9_7F4A_7C15)
            .wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed ^= mixed >> 31;

        let mut jungle_chunks: Vec<(i32, i32)> = Vec::new();
        let left_start_cx = ((width * 15 / 100) / 32).clamp(0, max_cx);
        let left_end_cx = ((width * 36 / 100) / 32).clamp(0, max_cx);
        let right_start_cx = ((width * 64 / 100) / 32).clamp(0, max_cx);
        let right_end_cx = ((width * 85 / 100) / 32).clamp(0, max_cx);
        for cy in min_cy..=max_cy {
            for cx in left_start_cx..=left_end_cx {
                jungle_chunks.push((cx, cy));
            }
            for cx in right_start_cx..=right_end_cx {
                if !(left_start_cx..=left_end_cx).contains(&cx) {
                    jungle_chunks.push((cx, cy));
                }
            }
        }

        let mut chosen = None;
        if !jungle_chunks.is_empty() {
            let len = jungle_chunks.len();
            let start = (mixed as usize) % len;
            let stride = if len > 1 {
                let mut s = ((mixed >> 17) as usize % len).max(1);
                while gcd_usize(s, len) != 1 {
                    s = (s % len) + 1;
                    if s == len {
                        s = 1;
                        break;
                    }
                }
                s
            } else {
                1
            };
            for step in 0..len {
                let (cx, cy) = jungle_chunks[(start + step * stride) % len];
                if let Some(pos) = self.scan_chunk_for_plantera_bulb(
                    cx,
                    cy,
                    min_y,
                    max_y,
                    mixed.wrapping_add(step as u64),
                ) {
                    chosen = Some(pos);
                    break;
                }
            }
        }

        if chosen.is_none() {
            let mut fallback_chunks: Vec<(i32, i32)> = self
                .world
                .chunks
                .keys()
                .filter(|pos| pos.y >= min_cy && pos.y <= max_cy)
                .map(|pos| (pos.x, pos.y))
                .collect();
            fallback_chunks.sort_unstable();
            if !fallback_chunks.is_empty() {
                let len = fallback_chunks.len();
                let start = (mixed as usize) % len;
                for step in 0..len {
                    let (cx, cy) = fallback_chunks[(start + step) % len];
                    if let Some(pos) = self.scan_chunk_for_plantera_bulb(
                        cx,
                        cy,
                        min_y,
                        max_y,
                        mixed.wrapping_add(step as u64),
                    ) {
                        chosen = Some(pos);
                        break;
                    }
                }
            }
        }

        let pos = chosen?;
        for dy in 0..2 {
            for dx in 0..2 {
                let cell = TilePos::new(pos.x + dx, pos.y + dy);
                let mut tile = self.world.get_tile(cell).unwrap_or(Tile::EMPTY);
                tile.set_active(true);
                tile.tile_id = TILE_PLANTERA_BULB;
                tile.frame_x = (dx * 18) as i16;
                tile.frame_y = (dy * 18) as i16;
                self.world.set_tile(cell, tile);
            }
        }
        tracing::info!(?pos, "Plantera's Bulb has grown in the Underground Jungle");
        Some(pos)
    }

    /// Starts the Lunar Events after Lunatic Cultist (`439`) is defeated.
    ///
    /// Persists active pillar flags in `world_header`, spawns any missing active Celestial Pillars
    /// (`517` Solar, `422` Vortex, `507` Nebula, `493` Stardust) across the surface, drops
    /// `ITEM_ANCIENT_MANIPULATOR` (`3549`) near the player if not already granted, and announces
    /// Returns `true` if the player or world already holds an Ancient Manipulator (`3549` / Tile `412`)
    /// in inventory, on the ground, inside any world chest, or placed as a crafting station.
    pub(crate) fn has_ancient_manipulator_anywhere(&self) -> bool {
        self.player.inventory.has_item(ITEM_ANCIENT_MANIPULATOR, 1)
            || self.entities.items.iter().any(|dropped| {
                dropped.active
                    && dropped.item.id == ITEM_ANCIENT_MANIPULATOR
                    && dropped.item.stack > 0
            })
            || self.world_has_tile(412)
            || self.chests.iter().any(|chest| {
                chest
                    .items
                    .iter()
                    .any(|it| it.id == ITEM_ANCIENT_MANIPULATOR && it.stack > 0)
            })
    }

    /// `"Celestial creatures are invading!"`. Returns the count spawned.
    #[cfg(test)]
    pub(crate) fn start_lunar_events_after_cultist(&mut self) -> usize {
        self.start_lunar_events_after_cultist_inner(true)
    }

    pub(crate) fn start_lunar_events_after_cultist_inner(
        &mut self,
        allow_manipulator_drop: bool,
    ) -> usize {
        self.world_header.lunar_apocalypse_is_up = true;
        self.world_header.tower_active_solar = true;
        self.world_header.tower_active_vortex = true;
        self.world_header.tower_active_nebula = true;
        self.world_header.tower_active_stardust = true;
        self.moon_lord_countdown_ticks = 0;

        let spawned = self.spawn_active_lunar_pillars_from_header();

        if allow_manipulator_drop && !self.has_ancient_manipulator_anywhere() {
            self.entities.spawn_dropped_item(
                Item::new(ITEM_ANCIENT_MANIPULATOR, 1),
                self.player.body.position,
                Vec2::new(0.0, -2.5),
            );
        }

        if spawned > 0 {
            self.entities.status("Celestial creatures are invading!");
            tracing::info!(spawned, "Celestial creatures are invading!");
        }
        spawned
    }

    /// Idempotently restores any unfinished Lunar Event Celestial Pillars recorded in
    /// `self.world_header` when reloading a saved world.
    ///
    /// Never respawns pillars already cleared (`tower_active_* == false`), never duplicates
    /// `Ancient Manipulator`, and never grants a premature Moon Lord win.
    pub(crate) fn restore_active_lunar_events(&mut self) -> usize {
        if !self.world_header.lunar_apocalypse_is_up {
            return 0;
        }
        let any_active = self.world_header.tower_active_solar
            || self.world_header.tower_active_vortex
            || self.world_header.tower_active_nebula
            || self.world_header.tower_active_stardust;
        if !any_active {
            // Normalize inconsistent saved header cleanly without prematurely spawning Moon Lord.
            self.world_header.lunar_apocalypse_is_up = false;
            return 0;
        }
        let spawned = self.spawn_active_lunar_pillars_from_header();
        if spawned > 0 {
            self.entities
                .status("Celestial Pillars remain active across the world!");
            tracing::info!(
                spawned,
                "Restored active Celestial Pillars from saved world"
            );
        }
        spawned
    }

    fn spawn_active_lunar_pillars_from_header(&mut self) -> usize {
        let pillar_specs: [(NpcId, f32, bool); 4] = [
            (
                NPC_SOLAR_PILLAR,
                -1200.0,
                self.world_header.tower_active_solar,
            ),
            (
                NPC_VORTEX_PILLAR,
                -400.0,
                self.world_header.tower_active_vortex,
            ),
            (
                NPC_NEBULA_PILLAR,
                400.0,
                self.world_header.tower_active_nebula,
            ),
            (
                NPC_STARDUST_PILLAR,
                1200.0,
                self.world_header.tower_active_stardust,
            ),
        ];
        let world_width_px = (self.world.width_tiles as f32) * TILE_SIZE;
        let min_x = TILE_SIZE * 8.0;
        let max_x = (world_width_px - TILE_SIZE * 8.0).max(min_x);
        let surface_y_tiles = if self.world_header.surface_layer > 0.0 {
            (self.world_header.surface_layer as f32 - 12.0).max(20.0)
        } else {
            (self.world.height_tiles as f32 * 0.25).max(20.0)
        };
        let center = WorldPos::new(world_width_px * 0.5, surface_y_tiles * TILE_SIZE);

        let missing: Vec<(NpcId, f32)> = pillar_specs
            .into_iter()
            .filter(|&(kind, _, wanted)| wanted && !self.has_active_npc_kind(kind))
            .map(|(kind, offset, _)| (kind, offset))
            .collect();

        if missing.len() == 4 {
            let ids = self.entities.summon_lunar_pillars(center);
            for npc in &mut self.entities.npcs {
                if ids.contains(&npc.id) {
                    npc.body.position.0.x = npc.body.position.0.x.clamp(min_x, max_x);
                }
            }
            4
        } else {
            for &(kind, offset_x) in &missing {
                let id = self.entities.next_entity_id();
                let pos = WorldPos::new((center.x() + offset_x).clamp(min_x, max_x), center.y());
                self.entities
                    .npcs
                    .push(terraria_entities::prelude::Npc::new_lunar_pillar(
                        id,
                        kind,
                        pos,
                        self.entities.game_mode,
                    ));
            }
            missing.len()
        }
    }

    /// Updates persistent pillar flags when a Celestial Pillar falls; once the last active
    /// pillar of an active Lunar Event is defeated, clears `lunar_apocalypse_is_up` and begins
    /// the authentic 60-second (3600-tick) countdown to Moon Lord.
    pub(crate) fn record_lunar_pillar_defeat(&mut self, npc_type: NpcId) {
        match npc_type {
            NPC_SOLAR_PILLAR => {
                self.world_header.downed_tower_solar = true;
                self.world_header.tower_active_solar = false;
            }
            NPC_VORTEX_PILLAR => {
                self.world_header.downed_tower_vortex = true;
                self.world_header.tower_active_vortex = false;
            }
            NPC_NEBULA_PILLAR => {
                self.world_header.downed_tower_nebula = true;
                self.world_header.tower_active_nebula = false;
            }
            NPC_STARDUST_PILLAR => {
                self.world_header.downed_tower_stardust = true;
                self.world_header.tower_active_stardust = false;
            }
            _ => return,
        }

        if self.world_header.lunar_apocalypse_is_up
            && !self.world_header.tower_active_solar
            && !self.world_header.tower_active_vortex
            && !self.world_header.tower_active_nebula
            && !self.world_header.tower_active_stardust
        {
            self.world_header.lunar_apocalypse_is_up = false;
            self.moon_lord_countdown_ticks = 3600;
            self.unlock_achievement("STAR_DESTROYER");
            self.entities.status("Impending doom approaches...");
            tracing::info!(
                "All 4 Celestial Pillars defeated! Impending doom approaches (3600 ticks)."
            );
        }
    }

    /// Triggers Moon Lord (`398` Core + Eyes) with a Celestial Sigil (`3601`) post-Golem.
    ///
    /// Rejects without consuming the sigil if the item does not match, the player is dead,
    /// Golem is not defeated, the player lacks the sigil, or Moon Lord is already active.
    #[allow(dead_code)]
    pub(crate) fn try_trigger_moon_lord_with_sigil(&mut self, item_id: ItemId) -> bool {
        if item_id != ITEM_CELESTIAL_SIGIL
            || self.player.hp <= 0
            || !self.world_header.downed_golem_boss
            || self.world_header.lunar_apocalypse_is_up
            || !self.player.inventory.has_item(ITEM_CELESTIAL_SIGIL, 1)
            || self.has_active_npc_kind(NPC_MOON_LORD_CORE)
        {
            return false;
        }

        if !self.player.inventory.consume_item(ITEM_CELESTIAL_SIGIL, 1) {
            return false;
        }

        self.moon_lord_countdown_ticks = 0;
        let max_x = ((self.world.width_tiles as f32) * TILE_SIZE - 32.0).max(32.0);
        let p = self.player.body.position;
        let spawn_pos = WorldPos::new(p.x().clamp(32.0, max_x), (p.y() - 220.0).max(32.0));
        self.entities.summon_moon_lord(spawn_pos);
        self.audio.play(SoundId::Roar);
        self.entities
            .status("Impending doom approaches... Moon Lord has awoken!");
        tracing::info!(?spawn_pos, "Moon Lord has awoken!");
        true
    }

    /// Triggers Empress of Light (`636`) with a Prismatic Lacewing (`4961`) during Hardmode
    /// post-Plantera night inside the Hallow biome.
    ///
    /// Rejects without consuming the lacewing if any prerequisite fails or Empress of Light
    /// is already active.
    #[allow(dead_code)]
    pub(crate) fn try_trigger_empress_of_light(&mut self, item_id: ItemId) -> bool {
        if item_id != ITEM_PRISMATIC_LACEWING
            || self.player.hp <= 0
            || !self.world_header.hard_mode
            || !self.world_header.downed_plant_boss
            || self.is_daytime
            || self.current_biome != BiomeType::Hallow
            || !self.player.inventory.has_item(ITEM_PRISMATIC_LACEWING, 1)
            || self.has_active_npc_kind(NPC_EMPRESS_OF_LIGHT)
        {
            return false;
        }

        if !self
            .player
            .inventory
            .consume_item(ITEM_PRISMATIC_LACEWING, 1)
        {
            return false;
        }

        let max_x = ((self.world.width_tiles as f32) * TILE_SIZE - 32.0).max(32.0);
        let p = self.player.body.position;
        let spawn_pos = WorldPos::new(p.x().clamp(32.0, max_x), (p.y() - 180.0).max(32.0));
        self.entities.summon_empress_of_light(spawn_pos);
        self.audio.play(SoundId::Roar);
        self.entities.status("Empress of Light has awoken!");
        tracing::info!(?spawn_pos, "Empress of Light has awoken!");
        true
    }

    /// Forages Hardmode boss-summon critters using an active Bug Net (`1991`):
    /// - Underground Glowing Mushroom (`pos.y >= surface_layer` near Mushroom Grass `70` or
    ///   Glowing Mushroom `71`/`72`) catches a Truffle Worm (`2673`).
    /// - Post-Plantera Hallow at night catches a Prismatic Lacewing (`4961`).
    #[allow(dead_code)]
    pub(crate) fn try_forage_hardmode_critter(&mut self, pos: TilePos) -> Option<ItemId> {
        if self.player.hp <= 0
            || !self.world_header.hard_mode
            || self.player.inventory.active_item().id != ITEM_BUG_NET
        {
            return None;
        }

        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };

        let near_underground_mushroom = pos.y >= surface_layer && {
            let mut found = false;
            'scan: for dy in -2..=2 {
                for dx in -2..=2 {
                    if self
                        .world
                        .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                        .is_some_and(|tile| {
                            tile.is_active()
                                && matches!(
                                    tile.tile_id,
                                    TILE_MUSHROOM_GRASS
                                        | TILE_GLOWING_MUSHROOM_SMALL
                                        | TILE_GLOWING_MUSHROOM_GIANT
                                )
                        })
                    {
                        found = true;
                        break 'scan;
                    }
                }
            }
            found
        };

        if near_underground_mushroom {
            if self
                .player
                .inventory
                .add_item(Item::new(ITEM_TRUFFLE_WORM, 1), 9999)
                .is_none()
            {
                self.audio.play(SoundId::Pickup);
                self.entities.status("Caught a Truffle Worm!");
                return Some(ITEM_TRUFFLE_WORM);
            }
            return None;
        }

        if self.world_header.downed_plant_boss
            && !self.is_daytime
            && self.current_biome == BiomeType::Hallow
            && self
                .player
                .inventory
                .add_item(Item::new(ITEM_PRISMATIC_LACEWING, 1), 9999)
                .is_none()
        {
            self.audio.play(SoundId::Pickup);
            self.entities.status("Caught a Prismatic Lacewing!");
            return Some(ITEM_PRISMATIC_LACEWING);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_boss_world(width: usize, height: usize) -> EngineState {
        let mut state =
            EngineState::with_world((width / 2) as i32, 100, WorldMap::new(width, height));
        state.world_header.max_tiles_x = width as i32;
        state.world_header.max_tiles_y = height as i32;
        state.world_header.surface_layer = 120.0;
        state.world_header.rock_layer = 200.0;
        state.world_header.world_id = 42;
        state.player.hp = 400;
        state.player.max_hp = 400;
        state.player.inventory = Inventory::new();
        state.sync_world_rules();
        state
    }

    fn place_plantera_bulb(world: &WorldMap, origin: TilePos) {
        for dy in 0..2 {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = TILE_PLANTERA_BULB;
                tile.wall_id = 4;
                tile.frame_x = (dx * 18) as i16;
                tile.frame_y = (dy * 18) as i16;
                world.set_tile(TilePos::new(origin.x + dx, origin.y + dy), tile);
            }
        }
    }

    fn place_lihzahrd_altar(world: &WorldMap, pos: TilePos) {
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = TILE_LIHZAHRD_ALTAR;
        world.set_tile(pos, tile);
    }

    #[test]
    fn wall_of_flesh_voodoo_doll_trigger_validates_underworld_and_prevents_duplicates() {
        let mut state = setup_boss_world(400, 700);
        state.player.inventory.slots[0] = Item::new(ITEM_GUIDE_VOODOO_DOLL, 2);
        let guide_id = state
            .entities
            .spawn_guide(WorldPos::new(200.0 * TILE_SIZE, 100.0 * TILE_SIZE));

        // Wrong item rejects without consuming doll.
        assert!(!state.try_trigger_wall_of_flesh(ItemId::WOOD));
        assert_eq!(state.player.inventory.count_item(ITEM_GUIDE_VOODOO_DOLL), 2);

        // Outside Underworld (y = 100 < 700 - 180 = 520) rejects without consuming doll.
        state.player.body.position = WorldPos::new(150.0 * TILE_SIZE, 100.0 * TILE_SIZE);
        assert!(!state.try_trigger_wall_of_flesh(ITEM_GUIDE_VOODOO_DOLL));
        assert_eq!(state.player.inventory.count_item(ITEM_GUIDE_VOODOO_DOLL), 2);
        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.id == guide_id && n.active && n.hp > 0));
        assert!(!state.has_active_npc_kind(NPC_WALL_OF_FLESH));

        // Move into Underworld (y = 600 >= 520), but dead player cannot summon.
        state.player.body.position = WorldPos::new(150.0 * TILE_SIZE, 600.0 * TILE_SIZE);
        state.player.hp = 0;
        assert!(!state.try_trigger_wall_of_flesh(ITEM_GUIDE_VOODOO_DOLL));
        assert_eq!(state.player.inventory.count_item(ITEM_GUIDE_VOODOO_DOLL), 2);

        // Alive player in Underworld succeeds: consumes 1 doll, sacrifices Guide, spawns WoF.
        state.player.hp = 400;
        assert!(state.try_trigger_wall_of_flesh(ITEM_GUIDE_VOODOO_DOLL));
        assert_eq!(state.player.inventory.count_item(ITEM_GUIDE_VOODOO_DOLL), 1);
        let guide = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == guide_id)
            .expect("Guide record must exist");
        assert!(!guide.active && guide.hp == 0);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_WALL_OF_FLESH && n.active)
                .count(),
            1
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Wall of Flesh has awoken!"));

        // Duplicate summon while active rejects without consuming the second doll.
        assert!(!state.try_trigger_wall_of_flesh(ITEM_GUIDE_VOODOO_DOLL));
        assert_eq!(state.player.inventory.count_item(ITEM_GUIDE_VOODOO_DOLL), 1);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_WALL_OF_FLESH && n.active)
                .count(),
            1
        );
    }

    #[test]
    fn plantera_bulb_trigger_validates_hardmode_mechs_tile_and_duplicates() {
        let mut state = setup_boss_world(400, 300);
        let bulb_origin = TilePos::new(180, 210);
        place_plantera_bulb(&state.world, bulb_origin);

        // Pre-Hardmode rejected; bulb stays intact.
        assert!(!state.try_trigger_plantera_from_bulb(bulb_origin));
        assert!(state.world.get_tile(bulb_origin).unwrap().is_active());

        // Hardmode with fewer than 3 Mechanical Bosses downed rejected.
        state.world_header.hard_mode = true;
        state.world_header.downed_mech_boss_1 = true;
        state.world_header.downed_mech_boss_2 = true;
        assert!(!state.try_trigger_plantera_from_bulb(bulb_origin));
        assert!(state.world.get_tile(bulb_origin).unwrap().is_active());

        // All 3 Mech Bosses downed, but non-bulb tile rejected.
        state.world_header.downed_mech_boss_3 = true;
        assert!(!state.try_trigger_plantera_from_bulb(TilePos::new(170, 210)));

        // Triggering from bottom-right cell of 2x2 bulb clears all 4 bulb cells and spawns Plantera.
        let hit_cell = TilePos::new(bulb_origin.x + 1, bulb_origin.y + 1);
        assert!(state.try_trigger_plantera_from_bulb(hit_cell));
        for dy in 0..2 {
            for dx in 0..2 {
                let tile = state
                    .world
                    .get_tile(TilePos::new(bulb_origin.x + dx, bulb_origin.y + dy))
                    .unwrap();
                assert!(!tile.is_active());
                assert_eq!(tile.wall_id, 4);
            }
        }
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_PLANTERA && n.active)
                .count(),
            1
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Plantera has awoken!"));

        // Duplicate spawn while Plantera is active rejects and preserves the second bulb.
        let second_bulb = TilePos::new(190, 210);
        place_plantera_bulb(&state.world, second_bulb);
        assert!(!state.try_trigger_plantera_from_bulb(second_bulb));
        assert!(state.world.get_tile(second_bulb).unwrap().is_active());
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_PLANTERA && n.active)
                .count(),
            1
        );
    }

    #[test]
    fn golem_altar_trigger_validates_plantera_altar_item_and_duplicates() {
        let mut state = setup_boss_world(400, 300);
        let altar_pos = TilePos::new(220, 220);
        place_lihzahrd_altar(&state.world, altar_pos);
        state.player.inventory.slots[0] = Item::new(ITEM_LIHZAHRD_POWER_CELL, 2);

        // Wrong item rejects without consuming Power Cell.
        assert!(!state.try_trigger_golem_at_altar(altar_pos, ItemId::WOOD));
        assert_eq!(
            state.player.inventory.count_item(ITEM_LIHZAHRD_POWER_CELL),
            2
        );

        // Before Plantera defeat rejects without consuming Power Cell.
        assert!(!state.try_trigger_golem_at_altar(altar_pos, ITEM_LIHZAHRD_POWER_CELL));
        assert_eq!(
            state.player.inventory.count_item(ITEM_LIHZAHRD_POWER_CELL),
            2
        );

        // After Plantera defeat, non-altar tile still rejects without consuming Power Cell.
        state.world_header.downed_plant_boss = true;
        assert!(!state.try_trigger_golem_at_altar(TilePos::new(215, 220), ITEM_LIHZAHRD_POWER_CELL));
        assert_eq!(
            state.player.inventory.count_item(ITEM_LIHZAHRD_POWER_CELL),
            2
        );

        // Valid summon at Lihzahrd Altar consumes 1 Power Cell and spawns Golem.
        assert!(state.try_trigger_golem_at_altar(altar_pos, ITEM_LIHZAHRD_POWER_CELL));
        assert_eq!(
            state.player.inventory.count_item(ITEM_LIHZAHRD_POWER_CELL),
            1
        );
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_GOLEM && n.active)
                .count(),
            1
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Golem has awoken!"));

        // Duplicate spawn while Golem is active rejects without consuming second Power Cell.
        assert!(!state.try_trigger_golem_at_altar(altar_pos, ITEM_LIHZAHRD_POWER_CELL));
        assert_eq!(
            state.player.inventory.count_item(ITEM_LIHZAHRD_POWER_CELL),
            1
        );
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_GOLEM && n.active)
                .count(),
            1
        );
    }

    #[test]
    fn lunatic_cultist_trigger_validates_golem_and_duplicates() {
        let mut state = setup_boss_world(400, 300);

        // Before Golem defeat rejects.
        assert!(!state.try_trigger_lunatic_cultist());
        assert!(!state.has_active_npc_kind(NPC_LUNATIC_CULTIST));

        // After Golem defeat spawns exactly one Lunatic Cultist.
        state.world_header.downed_golem_boss = true;
        assert!(state.try_trigger_lunatic_cultist());
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_LUNATIC_CULTIST && n.active)
                .count(),
            1
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Lunatic Cultist has awoken!"));

        // Duplicate summon while active rejects.
        assert!(!state.try_trigger_lunatic_cultist());
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_LUNATIC_CULTIST && n.active)
                .count(),
            1
        );
    }

    #[test]
    fn duke_fishron_fishing_trigger_validates_hardmode_ocean_bait_and_duplicates() {
        let mut state = setup_boss_world(400, 300);
        state.player.inventory.slots[0] = Item::new(ITEM_TRUFFLE_WORM, 2);

        // Surface Ocean position (left ocean edge: x = 15 < 33, y = 80 < 120).
        let ocean_pos = WorldPos::new(15.0 * TILE_SIZE, 80.0 * TILE_SIZE);
        state.player.body.position = ocean_pos;
        assert!(state.is_player_in_ocean());

        // Pre-Hardmode rejected without consuming worm.
        assert!(!state.try_trigger_duke_fishron_from_fishing(ITEM_TRUFFLE_WORM));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 2);

        // Hardmode enabled, wrong bait rejected without consuming worm.
        state.world_header.hard_mode = true;
        assert!(!state.try_trigger_duke_fishron_from_fishing(ItemId(2674)));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 2);

        // Inland Forest (not Ocean) rejected without consuming worm.
        state.player.body.position = WorldPos::new(200.0 * TILE_SIZE, 80.0 * TILE_SIZE);
        assert!(!state.is_player_in_ocean());
        assert!(!state.try_trigger_duke_fishron_from_fishing(ITEM_TRUFFLE_WORM));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 2);

        // Underground below Ocean edge (y >= surface_layer) rejected without consuming worm.
        state.player.body.position = WorldPos::new(15.0 * TILE_SIZE, 150.0 * TILE_SIZE);
        assert!(!state.is_player_in_ocean());
        assert!(!state.try_trigger_duke_fishron_from_fishing(ITEM_TRUFFLE_WORM));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 2);

        // Surface Ocean in Hardmode consumes 1 Truffle Worm and spawns Duke Fishron.
        state.player.body.position = ocean_pos;
        assert!(state.try_trigger_duke_fishron_from_fishing(ITEM_TRUFFLE_WORM));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 1);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_DUKE_FISHRON && n.active)
                .count(),
            1
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Duke Fishron has awoken!"));

        // Duplicate spawn while active rejected without consuming second worm.
        assert!(!state.try_trigger_duke_fishron_from_fishing(ITEM_TRUFFLE_WORM));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 1);
        assert_eq!(
            state
                .entities
                .npcs
                .iter()
                .filter(|n| n.npc_type == NPC_DUKE_FISHRON && n.active)
                .count(),
            1
        );
    }

    #[test]
    fn end_to_end_progression_triggers_from_wall_of_flesh_through_endgame() {
        let mut state = setup_boss_world(400, 700);
        state.player.inventory.slots[0] = Item::new(ITEM_GUIDE_VOODOO_DOLL, 1);
        state.player.inventory.slots[1] = Item::new(ITEM_LIHZAHRD_POWER_CELL, 1);
        state.player.inventory.slots[2] = Item::new(ITEM_TRUFFLE_WORM, 1);
        let guide_id = state
            .entities
            .spawn_guide(WorldPos::new(200.0 * TILE_SIZE, 100.0 * TILE_SIZE));

        let bulb_pos = TilePos::new(160, 260);
        let altar_pos = TilePos::new(240, 260);
        place_plantera_bulb(&state.world, bulb_pos);
        place_lihzahrd_altar(&state.world, altar_pos);

        // 1. Pre-Hardmode: Wall of Flesh summoned in Underworld with Guide Voodoo Doll.
        state.player.body.position = WorldPos::new(180.0 * TILE_SIZE, 600.0 * TILE_SIZE);
        assert!(state.try_trigger_wall_of_flesh(ITEM_GUIDE_VOODOO_DOLL));
        assert_eq!(state.player.inventory.count_item(ITEM_GUIDE_VOODOO_DOLL), 0);
        assert!(state
            .entities
            .npcs
            .iter()
            .any(|n| n.id == guide_id && !n.active && n.hp == 0));
        assert!(state.has_active_npc_kind(NPC_WALL_OF_FLESH));

        // 2. Defeat Wall of Flesh and enter Hardmode.
        for npc in &mut state.entities.npcs {
            if matches!(npc.npc_type.0, 113..=116) {
                npc.hp = 0;
                npc.active = false;
            }
        }
        let _ = state.apply_hardmode_transition();
        assert!(state.world_header.hard_mode);
        assert!(state.entities.hard_mode);

        // 3. Hardmode Mech Bosses gate Plantera's Bulb.
        assert!(!state.try_trigger_plantera_from_bulb(bulb_pos));
        state.world_header.downed_mech_boss_1 = true;
        state.world_header.downed_mech_boss_2 = true;
        state.world_header.downed_mech_boss_3 = true;
        assert!(state.try_trigger_plantera_from_bulb(bulb_pos));
        assert!(state.has_active_npc_kind(NPC_PLANTERA));

        // 4. Plantera defeat gates Golem Altar.
        assert!(!state.try_trigger_golem_at_altar(altar_pos, ITEM_LIHZAHRD_POWER_CELL));
        for npc in &mut state.entities.npcs {
            if npc.npc_type == NPC_PLANTERA {
                npc.hp = 0;
                npc.active = false;
            }
        }
        state.world_header.downed_plant_boss = true;
        assert!(state.try_trigger_golem_at_altar(altar_pos, ITEM_LIHZAHRD_POWER_CELL));
        assert_eq!(
            state.player.inventory.count_item(ITEM_LIHZAHRD_POWER_CELL),
            0
        );
        assert!(state.has_active_npc_kind(NPC_GOLEM));

        // 5. Golem defeat gates Lunatic Cultist.
        assert!(!state.try_trigger_lunatic_cultist());
        for npc in &mut state.entities.npcs {
            if matches!(npc.npc_type.0, 245..=249) {
                npc.hp = 0;
                npc.active = false;
            }
        }
        state.world_header.downed_golem_boss = true;
        assert!(state.try_trigger_lunatic_cultist());
        assert!(state.has_active_npc_kind(NPC_LUNATIC_CULTIST));

        // 6. Hardmode Ocean fishing with Truffle Worm summons Duke Fishron.
        state.player.body.position = WorldPos::new(15.0 * TILE_SIZE, 80.0 * TILE_SIZE);
        assert!(state.try_trigger_duke_fishron_from_fishing(ITEM_TRUFFLE_WORM));
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 0);
        assert!(state.has_active_npc_kind(NPC_DUKE_FISHRON));
    }

    fn place_jungle_platform(world: &WorldMap, x: i32, floor_y: i32, tile_id: u16, wall_id: u16) {
        for dx in 0..2 {
            let mut floor = Tile::EMPTY;
            floor.set_active(true);
            floor.tile_id = tile_id;
            floor.wall_id = wall_id;
            world.set_tile(TilePos::new(x + dx, floor_y), floor);

            for dy in 1..=2 {
                let mut air = Tile::EMPTY;
                air.wall_id = wall_id;
                world.set_tile(TilePos::new(x + dx, floor_y - dy), air);
            }
        }
    }

    #[test]
    fn plantera_bulb_natural_growth_validates_mechs_layer_spacing_and_walls() {
        let mut state = setup_boss_world(400, 600);
        // Surface Jungle (y = 80 < surface_layer 120) and too-deep (y = 430 >= height - 200 = 400)
        place_jungle_platform(&state.world, 90, 82, TILE_JUNGLE_GRASS, 64);
        place_jungle_platform(&state.world, 90, 432, TILE_MUD, 64);

        // Underground Jungle platform inside valid layer (y = 240 in 120..400)
        place_jungle_platform(&state.world, 100, 242, TILE_JUNGLE_GRASS, 64);

        // Pre-Hardmode and incomplete Mechanical Bosses must reject.
        assert_eq!(state.try_grow_plantera_bulb(11), None);
        state.world_header.hard_mode = true;
        state.world_header.downed_mech_boss_1 = true;
        state.world_header.downed_mech_boss_2 = true;
        assert_eq!(state.try_grow_plantera_bulb(11), None);

        // All 3 Mech Bosses defeated -> grows framed 2x2 Plantera's Bulb preserving walls.
        state.world_header.downed_mech_boss_3 = true;
        let first = state
            .try_grow_plantera_bulb(11)
            .expect("Valid Underground Jungle platform must grow Plantera's Bulb");
        assert_eq!(first, TilePos::new(100, 240));
        for dy in 0..2 {
            for dx in 0..2 {
                let tile = state
                    .world
                    .get_tile(TilePos::new(first.x + dx, first.y + dy))
                    .unwrap();
                assert!(tile.is_active());
                assert_eq!(tile.tile_id, TILE_PLANTERA_BULB);
                assert_eq!(tile.frame_x, (dx * 18) as i16);
                assert_eq!(tile.frame_y, (dy * 18) as i16);
                assert_eq!(tile.wall_id, 64);
            }
        }

        // Another platform within 60 tiles must be blocked by the proximity cap.
        place_jungle_platform(&state.world, 130, 242, TILE_MUD, 64);
        assert_eq!(state.try_grow_plantera_bulb(22), None);

        // A platform beyond 60 tiles away succeeds (tested outside Jungle band to cover fallback).
        place_jungle_platform(&state.world, 200, 262, TILE_MUD, 15);
        let second = state
            .try_grow_plantera_bulb(33)
            .expect("Platform beyond 60 tiles must grow a second bulb");
        assert_eq!(second, TilePos::new(200, 260));
        assert_eq!(state.world.get_tile(second).unwrap().wall_id, 15);
    }

    #[test]
    fn lihzahrd_door_unlock_validates_tile_key_consumption_and_golem_bypass() {
        let mut state = setup_boss_world(400, 300);
        let door_pos = TilePos::new(180, 200);
        let wood_door_pos = TilePos::new(190, 200);

        let mut lihzahrd_door = Tile::EMPTY;
        lihzahrd_door.set_active(true);
        lihzahrd_door.tile_id = TILE_LIHZAHRD_DOOR;
        lihzahrd_door.frame_y = 594;
        state.world.set_tile(door_pos, lihzahrd_door);

        let mut wood_door = Tile::EMPTY;
        wood_door.set_active(true);
        wood_door.tile_id = TILE_LIHZAHRD_DOOR;
        wood_door.frame_y = 0;
        state.world.set_tile(wood_door_pos, wood_door);

        assert!(is_lihzahrd_door_tile(&lihzahrd_door));
        assert!(!is_lihzahrd_door_tile(&wood_door));
        assert!(!is_lihzahrd_door_tile(&Tile::EMPTY));

        // Non-Lihzahrd door is unlocked immediately without touching already_unlocked or keys.
        let mut unlocked = false;
        assert!(state.try_unlock_lihzahrd_door(wood_door_pos, &mut unlocked));
        assert!(!unlocked);

        // Locked Lihzahrd Door without Temple Key rejects and announces requirement.
        assert!(!state.try_unlock_lihzahrd_door(door_pos, &mut unlocked));
        assert!(!unlocked);
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "The Jungle Temple door is locked! (Requires Temple Key)"));

        // With 2 Temple Keys, consumes exactly 1 key and flips already_unlocked.
        state.player.inventory.slots[0] = Item::new(ITEM_TEMPLE_KEY, 2);
        assert!(state.try_unlock_lihzahrd_door(door_pos, &mut unlocked));
        assert!(unlocked);
        assert_eq!(state.player.inventory.count_item(ITEM_TEMPLE_KEY), 1);
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Unlocked the Jungle Temple door!"));

        // Subsequent checks when already_unlocked do not consume another key.
        assert!(state.try_unlock_lihzahrd_door(door_pos, &mut unlocked));
        assert_eq!(state.player.inventory.count_item(ITEM_TEMPLE_KEY), 1);

        // Post-Golem bypasses lock even without a key and with already_unlocked == false.
        state.player.inventory.slots[0] = Item::EMPTY;
        state.world_header.downed_golem_boss = true;
        let mut fresh_unlock_flag = false;
        assert!(state.try_unlock_lihzahrd_door(door_pos, &mut fresh_unlock_flag));
    }

    #[test]
    fn lunar_events_after_cultist_spawns_missing_pillars_and_drops_ancient_manipulator_once() {
        let mut state = setup_boss_world(400, 300);

        let spawned = state.start_lunar_events_after_cultist();
        assert_eq!(spawned, 4);
        for kind in [
            NPC_SOLAR_PILLAR,
            NPC_VORTEX_PILLAR,
            NPC_NEBULA_PILLAR,
            NPC_STARDUST_PILLAR,
        ] {
            assert_eq!(
                state
                    .entities
                    .npcs
                    .iter()
                    .filter(|n| n.active && n.hp > 0 && n.npc_type == kind)
                    .count(),
                1
            );
        }
        assert_eq!(
            state
                .entities
                .items
                .iter()
                .filter(|d| d.active && d.item.id == ITEM_ANCIENT_MANIPULATOR)
                .count(),
            1
        );
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Celestial creatures are invading!"));

        // Calling again while all 4 pillars are alive spawns 0 and does not duplicate manipulator.
        assert_eq!(state.start_lunar_events_after_cultist(), 0);
        assert_eq!(
            state
                .entities
                .items
                .iter()
                .filter(|d| d.active && d.item.id == ITEM_ANCIENT_MANIPULATOR)
                .count(),
            1
        );

        // Defeating 2 pillars and invoking again spawns only the 2 missing pillars.
        for npc in &mut state.entities.npcs {
            if npc.npc_type == NPC_SOLAR_PILLAR || npc.npc_type == NPC_NEBULA_PILLAR {
                npc.hp = 0;
                npc.active = false;
            }
        }
        assert_eq!(state.start_lunar_events_after_cultist(), 2);
        for kind in [
            NPC_SOLAR_PILLAR,
            NPC_VORTEX_PILLAR,
            NPC_NEBULA_PILLAR,
            NPC_STARDUST_PILLAR,
        ] {
            assert_eq!(
                state
                    .entities
                    .npcs
                    .iter()
                    .filter(|n| n.active && n.hp > 0 && n.npc_type == kind)
                    .count(),
                1
            );
        }
    }

    #[test]
    fn moon_lord_sigil_trigger_validates_golem_item_alive_and_duplicates() {
        let mut state = setup_boss_world(400, 300);
        state.player.inventory.slots[0] = Item::new(ITEM_CELESTIAL_SIGIL, 2);

        // Wrong item rejects without consuming sigil.
        assert!(!state.try_trigger_moon_lord_with_sigil(ItemId::WOOD));
        assert_eq!(state.player.inventory.count_item(ITEM_CELESTIAL_SIGIL), 2);

        // Pre-Golem rejects without consuming sigil.
        assert!(!state.try_trigger_moon_lord_with_sigil(ITEM_CELESTIAL_SIGIL));
        assert_eq!(state.player.inventory.count_item(ITEM_CELESTIAL_SIGIL), 2);

        // Dead player post-Golem rejects without consuming sigil.
        state.world_header.downed_golem_boss = true;
        state.player.hp = 0;
        assert!(!state.try_trigger_moon_lord_with_sigil(ITEM_CELESTIAL_SIGIL));
        assert_eq!(state.player.inventory.count_item(ITEM_CELESTIAL_SIGIL), 2);

        // Alive player post-Golem consumes 1 sigil and spawns Moon Lord.
        state.player.hp = 400;
        assert!(state.try_trigger_moon_lord_with_sigil(ITEM_CELESTIAL_SIGIL));
        assert_eq!(state.player.inventory.count_item(ITEM_CELESTIAL_SIGIL), 1);
        assert!(state.has_active_npc_kind(NPC_MOON_LORD_CORE));
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Impending doom approaches... Moon Lord has awoken!"));

        // Duplicate summon while active rejects without consuming second sigil.
        assert!(!state.try_trigger_moon_lord_with_sigil(ITEM_CELESTIAL_SIGIL));
        assert_eq!(state.player.inventory.count_item(ITEM_CELESTIAL_SIGIL), 1);
    }

    #[test]
    fn empress_of_light_trigger_validates_hardmode_plantera_night_hallow_and_duplicates() {
        let mut state = setup_boss_world(400, 300);
        state.player.inventory.slots[0] = Item::new(ITEM_PRISMATIC_LACEWING, 2);
        state.is_daytime = false;
        state.current_biome = BiomeType::Hallow;

        // Wrong item, pre-Hardmode, and pre-Plantera reject without consuming lacewing.
        assert!(!state.try_trigger_empress_of_light(ItemId::WOOD));
        assert!(!state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        state.world_header.hard_mode = true;
        assert!(!state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        assert_eq!(
            state.player.inventory.count_item(ITEM_PRISMATIC_LACEWING),
            2
        );

        // Post-Plantera, daytime or non-Hallow or dead player still reject without consuming.
        state.world_header.downed_plant_boss = true;
        state.is_daytime = true;
        assert!(!state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        state.is_daytime = false;
        state.current_biome = BiomeType::Forest;
        assert!(!state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        state.current_biome = BiomeType::Hallow;
        state.player.hp = 0;
        assert!(!state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        assert_eq!(
            state.player.inventory.count_item(ITEM_PRISMATIC_LACEWING),
            2
        );

        // Valid post-Plantera Hallow night consumes 1 lacewing and summons Empress of Light.
        state.player.hp = 400;
        assert!(state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        assert_eq!(
            state.player.inventory.count_item(ITEM_PRISMATIC_LACEWING),
            1
        );
        assert!(state.has_active_npc_kind(NPC_EMPRESS_OF_LIGHT));
        assert!(state
            .entities
            .status_messages
            .iter()
            .any(|(msg, _)| msg == "Empress of Light has awoken!"));

        // Duplicate summon while active rejects without consuming second lacewing.
        assert!(!state.try_trigger_empress_of_light(ITEM_PRISMATIC_LACEWING));
        assert_eq!(
            state.player.inventory.count_item(ITEM_PRISMATIC_LACEWING),
            1
        );
    }

    #[test]
    fn hardmode_critter_foraging_validates_bug_net_hardmode_mushroom_and_hallow_night() {
        let mut state = setup_boss_world(400, 300);
        let surface_mushroom = TilePos::new(150, 80);
        let underground_mushroom = TilePos::new(150, 160);
        let hallow_surface = TilePos::new(220, 80);

        let mut mush = Tile::EMPTY;
        mush.set_active(true);
        mush.tile_id = TILE_MUSHROOM_GRASS;
        state.world.set_tile(surface_mushroom, mush);
        state.world.set_tile(underground_mushroom, mush);

        state.player.inventory.slots[0] = Item::new(ITEM_BUG_NET, 1);
        state.player.inventory.select_slot(0);

        // Pre-Hardmode rejects foraging.
        assert_eq!(
            state.try_forage_hardmode_critter(underground_mushroom),
            None
        );

        // Hardmode without Bug Net selected rejects.
        state.world_header.hard_mode = true;
        state.player.inventory.select_slot(1);
        assert_eq!(
            state.try_forage_hardmode_critter(underground_mushroom),
            None
        );

        // Dead player rejects.
        state.player.inventory.select_slot(0);
        state.player.hp = 0;
        assert_eq!(
            state.try_forage_hardmode_critter(underground_mushroom),
            None
        );
        state.player.hp = 400;

        // Surface Glowing Mushroom (< surface_layer) does not yield Truffle Worm.
        assert_eq!(state.try_forage_hardmode_critter(surface_mushroom), None);
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 0);

        // Underground Glowing Mushroom with active Bug Net catches Truffle Worm.
        assert_eq!(
            state.try_forage_hardmode_critter(underground_mushroom),
            Some(ITEM_TRUFFLE_WORM)
        );
        assert_eq!(state.player.inventory.count_item(ITEM_TRUFFLE_WORM), 1);

        // Prismatic Lacewing requires post-Plantera + night + Hallow.
        state.is_daytime = false;
        state.current_biome = BiomeType::Hallow;
        assert_eq!(state.try_forage_hardmode_critter(hallow_surface), None);
        state.world_header.downed_plant_boss = true;
        state.is_daytime = true;
        assert_eq!(state.try_forage_hardmode_critter(hallow_surface), None);
        state.is_daytime = false;
        state.current_biome = BiomeType::Forest;
        assert_eq!(state.try_forage_hardmode_critter(hallow_surface), None);

        state.current_biome = BiomeType::Hallow;
        assert_eq!(
            state.try_forage_hardmode_critter(hallow_surface),
            Some(ITEM_PRISMATIC_LACEWING)
        );
        assert_eq!(
            state.player.inventory.count_item(ITEM_PRISMATIC_LACEWING),
            1
        );
    }
}
