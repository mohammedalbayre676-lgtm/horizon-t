//! Terraria-compatible housing validation, room size analysis, and occupancy management.

use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use terraria_core::prelude::{NpcId, TilePos};

/// Result of querying a room's suitability for Town NPC habitation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HousingSuitability {
    Suitable(RoomInfo),
    TooSmall { tiles: usize },
    TooLarge { tiles: usize },
    MissingDoor,
    MissingLight,
    MissingComfort,
    MissingTable,
    MissingWalls,
    MissingFloor,
    Corrupted,
    Graveyard,
    AlreadyOccupied { npc_name: String },
}

impl HousingSuitability {
    pub fn is_suitable(&self) -> bool {
        matches!(self, Self::Suitable(_))
    }

    /// User-facing query feedback message matching Terraria dialogue prompts.
    pub fn feedback_message(&self) -> String {
        match self {
            Self::Suitable(_) => "This is valid housing.".to_string(),
            Self::TooSmall { tiles } => {
                format!(
                    "This room is too small (found {} tiles, need at least 60).",
                    tiles
                )
            }
            Self::TooLarge { tiles } => {
                format!(
                    "This room is too large (found {} tiles, maximum is 750).",
                    tiles
                )
            }
            Self::MissingDoor => "This room is missing a door!".to_string(),
            Self::MissingLight => "This room is missing a light source!".to_string(),
            Self::MissingComfort => "This room is missing a chair or comfort item!".to_string(),
            Self::MissingTable => "This room is missing a table or flat surface!".to_string(),
            Self::MissingWalls => "This room is missing valid background walls!".to_string(),
            Self::MissingFloor => {
                "This room is missing a solid floor block to stand on!".to_string()
            }
            Self::Corrupted => "This housing is corrupted.".to_string(),
            Self::Graveyard => "This housing is in a graveyard.".to_string(),
            Self::AlreadyOccupied { npc_name } => {
                format!("This room is already occupied by {}.", npc_name)
            }
        }
    }
}

/// Metadata describing a validated town house.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomInfo {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub total_tiles: usize,
    pub home_tile: TilePos,
}

/// Persistent record of an NPC's assigned living quarters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomAssignment {
    pub npc_type: NpcId,
    pub home_tile: TilePos,
}

/// Housing manager tracking room allocations for Town NPCs.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct HousingManager {
    pub assignments: Vec<RoomAssignment>,
    pub rooms: Vec<RoomInfo>,
}

impl HousingManager {
    pub fn new() -> Self {
        Self {
            assignments: Vec::new(),
            rooms: Vec::new(),
        }
    }

    /// Assigns a home tile to a specific town NPC. Overwrites any previous assignment.
    pub fn assign_house(&mut self, npc_type: NpcId, home_tile: TilePos) {
        if let Some(existing) = self.assignments.iter_mut().find(|a| a.npc_type == npc_type) {
            existing.home_tile = home_tile;
        } else {
            self.assignments.push(RoomAssignment {
                npc_type,
                home_tile,
            });
        }
    }

    /// Retrieves an assigned home tile for a given NPC.
    pub fn get_assigned_home(&self, npc_type: NpcId) -> Option<TilePos> {
        self.assignments
            .iter()
            .find(|a| a.npc_type == npc_type)
            .map(|a| a.home_tile)
    }

    /// Checks if a given home tile is already assigned to any NPC.
    pub fn get_occupant_at(&self, home_tile: TilePos) -> Option<NpcId> {
        self.assignments
            .iter()
            .find(|a| a.home_tile == home_tile)
            .map(|a| a.npc_type)
    }

    /// Evicts an NPC from their housing.
    pub fn evict(&mut self, npc_type: NpcId) {
        self.assignments.retain(|a| a.npc_type != npc_type);
    }
}

fn apply_housing_furniture(
    tile: crate::tile::Tile,
    has_door: &mut bool,
    has_light: &mut bool,
    has_comfort: &mut bool,
    has_table: &mut bool,
) {
    if !tile.is_active() || tile.is_in_active() {
        return;
    }
    match tile.tile_id {
        4 | 33 | 49 | 372 => *has_light = true,
        646 if tile.frame_x >= 0 && tile.frame_x < 18 && tile.frame_y == 0 => *has_light = true,
        15 => *has_comfort = true,
        14 | 18 => *has_table = true,
        10 | 11 => *has_door = true,
        _ => {}
    }
}

/// Validates whether the room enclosing `query_pos` meets all Terraria housing requirements.
pub fn validate_housing(world: &WorldMap, query_pos: TilePos) -> HousingSuitability {
    // If the query position itself is solid, try looking above or adjacent
    let mut start = query_pos;
    if let Some(tile) = world.get_tile(start) {
        if tile.is_solid() {
            start = TilePos::new(query_pos.x, query_pos.y - 1);
        }
    }

    let mut visited: HashSet<TilePos> = HashSet::new();
    let mut queue: VecDeque<TilePos> = VecDeque::new();
    queue.push_back(start);
    visited.insert(start);

    let mut min_x = start.x;
    let mut max_x = start.x;
    let mut min_y = start.y;
    let mut max_y = start.y;

    let mut has_light = false;
    let mut has_comfort = false;
    let mut has_table = false;
    let mut has_door = false;
    let mut missing_wall_count = 0;

    let mut perimeter_blocks: HashSet<TilePos> = HashSet::new();

    // 1. Flood-fill room interior
    while let Some(pos) = queue.pop_front() {
        if visited.len() > 750 {
            return HousingSuitability::TooLarge {
                tiles: visited.len(),
            };
        }

        min_x = min_x.min(pos.x);
        max_x = max_x.max(pos.x);
        min_y = min_y.min(pos.y);
        max_y = max_y.max(pos.y);

        if let Some(tile) = world.get_tile(pos) {
            if !crate::walls::is_safe_wall(tile.wall_id) {
                missing_wall_count += 1;
            }

            // Check interior furniture
            apply_housing_furniture(
                tile,
                &mut has_door,
                &mut has_light,
                &mut has_comfort,
                &mut has_table,
            );
        }

        // Check 4 cardinal neighbors
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let neighbor = TilePos::new(pos.x + dx, pos.y + dy);

            // Reached world boundaries
            if neighbor.x < 0
                || neighbor.x >= world.width_tiles as i32
                || neighbor.y < 0
                || neighbor.y >= world.height_tiles as i32
            {
                return HousingSuitability::TooLarge {
                    tiles: visited.len() + 100,
                };
            }

            if let Some(neighbor_tile) = world.get_tile(neighbor) {
                // Closed doors and solid blocks form room boundaries
                if neighbor_tile.is_solid()
                    || (neighbor_tile.is_active()
                        && !neighbor_tile.is_in_active()
                        && neighbor_tile.tile_id == 10)
                {
                    perimeter_blocks.insert(neighbor);
                    if neighbor_tile.tile_id == 10 || neighbor_tile.tile_id == 11 {
                        has_door = true;
                    }
                    continue;
                }
                // Platforms can also count as doors/entrances
                if neighbor_tile.is_active()
                    && !neighbor_tile.is_in_active()
                    && neighbor_tile.tile_id == 19
                {
                    perimeter_blocks.insert(neighbor);
                    has_door = true;
                    continue;
                }
            }

            if visited.insert(neighbor) {
                queue.push_back(neighbor);
            }
        }
    }

    let total_tiles = visited.len() + perimeter_blocks.len();
    if total_tiles < 60 {
        return HousingSuitability::TooSmall { tiles: total_tiles };
    }

    // Un-walled gap check (tolerant of up to 4 missing wall tiles)
    if missing_wall_count > 4 {
        return HousingSuitability::MissingWalls;
    }

    // Check boundary tiles for doors and items
    for p in &perimeter_blocks {
        if let Some(t) = world.get_tile(*p) {
            if t.is_active() && !t.is_in_active() && t.tile_id == 19 {
                has_door = true;
            }
            apply_housing_furniture(
                t,
                &mut has_door,
                &mut has_light,
                &mut has_comfort,
                &mut has_table,
            );
        }
    }

    if !has_door {
        return HousingSuitability::MissingDoor;
    }
    if !has_light {
        return HousingSuitability::MissingLight;
    }
    if !has_comfort {
        return HousingSuitability::MissingComfort;
    }
    if !has_table {
        return HousingSuitability::MissingTable;
    }

    // 2. Find solid floor block for NPC home standing tile
    let mut home_tile = None;
    for x in (min_x + 1)..max_x {
        for y in min_y..=max_y {
            let floor_pos = TilePos::new(x, y + 1);
            let air1 = TilePos::new(x, y);
            let air2 = TilePos::new(x, y - 1);
            let air3 = TilePos::new(x, y - 2);

            let is_floor_solid = world
                .get_tile(floor_pos)
                .is_some_and(|t| t.is_solid() && t.tile_id != 19);
            let has_air_clearance = world.get_tile(air1).is_some_and(|t| !t.is_solid())
                && world.get_tile(air2).is_some_and(|t| !t.is_solid())
                && world.get_tile(air3).is_some_and(|t| !t.is_solid());

            if is_floor_solid && has_air_clearance {
                home_tile = Some(TilePos::new(x, y));
                break;
            }
        }
        if home_tile.is_some() {
            break;
        }
    }

    let standing_pos = match home_tile {
        Some(pos) => pos,
        None => return HousingSuitability::MissingFloor,
    };

    if crate::biome::is_graveyard(world, standing_pos) {
        return HousingSuitability::Graveyard;
    }
    if crate::biome::housing_evil_score(world, standing_pos) >= 300 {
        return HousingSuitability::Corrupted;
    }

    HousingSuitability::Suitable(RoomInfo {
        min_x,
        max_x,
        min_y,
        max_y,
        total_tiles,
        home_tile: standing_pos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;
    use terraria_core::prelude::{TileId, WallId};

    #[allow(clippy::too_many_arguments)]
    fn build_test_house(
        world: &WorldMap,
        origin_x: i32,
        origin_y: i32,
        width: i32,
        height: i32,
        include_door: bool,
        include_light: bool,
        include_chair: bool,
        include_table: bool,
        valid_walls: bool,
    ) {
        let wall = if valid_walls {
            WallId::WOOD
        } else {
            WallId::NONE
        };

        // Build floor, ceiling, and walls
        for y in origin_y..=(origin_y + height) {
            for x in origin_x..=(origin_x + width) {
                let mut tile = Tile::EMPTY;
                let is_border = x == origin_x
                    || x == origin_x + width
                    || y == origin_y
                    || y == origin_y + height;

                if is_border {
                    tile.set_active(true);
                    tile.set_type(TileId::WOOD_BLOCK);
                } else {
                    tile.set_wall(wall);
                }
                world.set_tile(TilePos::new(x, y), tile);
            }
        }

        // Door on left wall
        if include_door {
            let mut door_tile = Tile::EMPTY;
            door_tile.set_active(true);
            door_tile.set_type(TileId::CLOSED_DOOR);
            door_tile.set_wall(wall);
            world.set_tile(TilePos::new(origin_x, origin_y + height - 1), door_tile);
            world.set_tile(TilePos::new(origin_x, origin_y + height - 2), door_tile);
            world.set_tile(TilePos::new(origin_x, origin_y + height - 3), door_tile);
        }

        // Light (Torch)
        if include_light {
            let mut torch = Tile::EMPTY;
            torch.set_active(true);
            torch.set_type(TileId::TORCH);
            torch.set_wall(wall);
            world.set_tile(TilePos::new(origin_x + width / 2, origin_y + 2), torch);
        }

        // Comfort (Chair)
        if include_chair {
            let mut chair = Tile::EMPTY;
            chair.set_active(true);
            chair.set_type(TileId::CHAIR);
            chair.set_wall(wall);
            let chair_x = (origin_x + 3).min(origin_x + width - 2).max(origin_x + 1);
            world.set_tile(TilePos::new(chair_x, origin_y + height - 1), chair);
        }

        // Table (Table or Work Bench)
        if include_table {
            let mut table = Tile::EMPTY;
            table.set_active(true);
            table.set_type(TileId::TABLE);
            table.set_wall(wall);
            let table_x = (origin_x + 4).min(origin_x + width - 1).max(origin_x + 2);
            world.set_tile(TilePos::new(table_x, origin_y + height - 1), table);
        }
    }

    #[test]
    fn test_valid_house_suitability() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, true, true, true, true, true);

        let result = validate_housing(&world, TilePos::new(25, 23));
        assert!(result.is_suitable(), "House must be suitable: {:?}", result);
        if let HousingSuitability::Suitable(info) = result {
            assert!(info.total_tiles >= 60);
            assert_eq!(info.home_tile.y, 25);
        }
    }

    #[test]
    fn test_house_missing_door() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, false, true, true, true, true);

        let result = validate_housing(&world, TilePos::new(25, 23));
        assert_eq!(result, HousingSuitability::MissingDoor);
    }

    #[test]
    fn test_house_missing_light() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, true, false, true, true, true);

        let result = validate_housing(&world, TilePos::new(25, 23));
        assert_eq!(result, HousingSuitability::MissingLight);
    }

    #[test]
    fn test_house_missing_comfort() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, true, true, false, true, true);

        let result = validate_housing(&world, TilePos::new(25, 23));
        assert_eq!(result, HousingSuitability::MissingComfort);
    }

    #[test]
    fn test_house_missing_table() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, true, true, true, false, true);

        let result = validate_housing(&world, TilePos::new(25, 23));
        assert_eq!(result, HousingSuitability::MissingTable);
    }

    #[test]
    fn test_house_missing_walls() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, true, true, true, true, false);

        let result = validate_housing(&world, TilePos::new(25, 23));
        assert_eq!(result, HousingSuitability::MissingWalls);
    }

    #[test]
    fn unsafe_evil_dungeon_and_cave_walls_do_not_make_valid_housing_but_safe_variants_do() {
        for wall in [3, 7, 83, 187, 244, 246, 17, 269, 275, 78, 60] {
            let world = WorldMap::new(100, 100);
            build_test_house(&world, 20, 20, 10, 6, true, true, true, true, true);
            for y in 20..=27 {
                for x in 20..=31 {
                    let pos = TilePos::new(x, y);
                    let mut tile = world.get_tile(pos).unwrap();
                    tile.wall_id = wall;
                    world.set_tile(pos, tile);
                }
            }
            let result = validate_housing(&world, TilePos::new(25, 23));
            if crate::walls::is_safe_wall(wall) {
                assert!(result.is_suitable(), "Wall {wall}: {result:?}");
            } else {
                assert_eq!(result, HousingSuitability::MissingWalls, "Wall {wall}");
            }
        }
    }

    #[test]
    fn test_house_too_small() {
        let world = WorldMap::new(100, 100);
        // 4x4 room (only 16-25 tiles total)
        build_test_house(&world, 20, 20, 4, 4, true, true, true, true, true);

        let result = validate_housing(&world, TilePos::new(22, 22));
        assert!(matches!(result, HousingSuitability::TooSmall { .. }));
    }

    #[test]
    fn test_housing_manager_assignment_and_eviction() {
        let mut manager = HousingManager::new();
        let home = TilePos::new(25, 25);
        manager.assign_house(NpcId::GUIDE, home);

        assert_eq!(manager.get_assigned_home(NpcId::GUIDE), Some(home));
        assert_eq!(manager.get_occupant_at(home), Some(NpcId::GUIDE));

        manager.evict(NpcId::GUIDE);
        assert_eq!(manager.get_assigned_home(NpcId::GUIDE), None);
        assert_eq!(manager.get_occupant_at(home), None);
    }

    #[test]
    fn actuated_light_and_platform_do_not_satisfy_housing() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, false, true, true, true, true);

        // Place an actuated Platform (19) inside a sealed room: must NOT count as a door.
        let mut platform = Tile::EMPTY;
        platform.set_active(true);
        platform.set_in_active(true);
        platform.tile_id = 19;
        platform.set_wall(WallId::WOOD);
        world.set_tile(TilePos::new(22, 23), platform);
        assert_eq!(
            validate_housing(&world, TilePos::new(25, 23)),
            HousingSuitability::MissingDoor
        );

        // Unactuate platform -> door satisfied; actuate Torch (25, 22) -> MissingLight.
        platform.set_in_active(false);
        world.set_tile(TilePos::new(22, 23), platform);
        let torch_pos = TilePos::new(25, 22);
        let mut torch = world.get_tile(torch_pos).unwrap();
        torch.set_in_active(true);
        world.set_tile(torch_pos, torch);
        assert_eq!(
            validate_housing(&world, TilePos::new(25, 23)),
            HousingSuitability::MissingLight
        );
    }

    #[test]
    fn shadow_candle_counts_as_light_only_when_lit_and_unactuated() {
        let world = WorldMap::new(100, 100);
        build_test_house(&world, 20, 20, 10, 6, true, false, true, true, true);
        let candle_pos = TilePos::new(25, 22);
        let mut candle = Tile::EMPTY;
        candle.set_active(true);
        candle.tile_id = 646;
        candle.frame_x = 0;
        candle.frame_y = 0;
        candle.set_wall(WallId::WOOD);
        world.set_tile(candle_pos, candle);
        assert!(validate_housing(&world, TilePos::new(25, 23)).is_suitable());

        // Toggled off (frame_x = 18) does not provide housing light
        candle.frame_x = 18;
        world.set_tile(candle_pos, candle);
        assert_eq!(
            validate_housing(&world, TilePos::new(25, 23)),
            HousingSuitability::MissingLight
        );

        // Lit but actuated does not provide housing light
        candle.frame_x = 0;
        candle.set_in_active(true);
        world.set_tile(candle_pos, candle);
        assert_eq!(
            validate_housing(&world, TilePos::new(25, 23)),
            HousingSuitability::MissingLight
        );
    }

    #[test]
    fn evil_housing_uses_sunflower_minus_40_and_shadow_candle_does_not_bypass() {
        let world = WorldMap::new(240, 240);
        build_test_house(&world, 100, 100, 10, 6, true, false, true, true, true);

        // Lit Shadow Candle satisfies light, NOT Corruption housing bypass
        let mut candle = Tile::EMPTY;
        candle.set_active(true);
        candle.tile_id = 646;
        candle.frame_x = 0;
        candle.frame_y = 0;
        candle.set_wall(WallId::WOOD);
        world.set_tile(TilePos::new(105, 102), candle);

        let mut ebonstone = Tile::EMPTY;
        ebonstone.set_active(true);
        ebonstone.tile_id = 25;
        for i in 0..330 {
            world.set_tile(TilePos::new(130 + (i % 30), 90 + (i / 30)), ebonstone);
        }
        assert_eq!(
            validate_housing(&world, TilePos::new(105, 103)),
            HousingSuitability::Corrupted
        );

        // 1 unactuated Sunflower subtracts 40 -> 330 - 40 = 290 < 300 (Suitable)
        let mut sunflower = Tile::EMPTY;
        sunflower.set_active(true);
        sunflower.tile_id = 27;
        sunflower.frame_x = 0;
        sunflower.frame_y = 0;
        world.set_tile(TilePos::new(120, 100), sunflower);
        assert!(validate_housing(&world, TilePos::new(105, 103)).is_suitable());

        // +10 more Ebonstone -> 340 - 40 = 300 >= 300 (Corrupted)
        for i in 330..340 {
            world.set_tile(TilePos::new(130 + (i % 30), 90 + (i / 30)), ebonstone);
        }
        assert_eq!(
            validate_housing(&world, TilePos::new(105, 103)),
            HousingSuitability::Corrupted
        );
    }

    #[test]
    fn graveyard_tombstones_invalidate_housing_unless_mitigated_or_actuated() {
        let world = WorldMap::new(240, 240);
        build_test_house(&world, 100, 100, 10, 6, true, true, true, true, true);

        let mut tomb = Tile::EMPTY;
        tomb.set_active(true);
        tomb.tile_id = 85;
        for i in 0..28 {
            world.set_tile(TilePos::new(120 + i, 100), tomb);
        }
        assert_eq!(
            validate_housing(&world, TilePos::new(105, 103)),
            HousingSuitability::Graveyard
        );

        // Actuating 1 Tombstone cell drops active count below 28
        tomb.set_in_active(true);
        world.set_tile(TilePos::new(120, 100), tomb);
        assert!(validate_housing(&world, TilePos::new(105, 103)).is_suitable());

        // Unactuate it, then mitigate with 1 Sunflower
        tomb.set_in_active(false);
        world.set_tile(TilePos::new(120, 100), tomb);
        let mut sunflower = Tile::EMPTY;
        sunflower.set_active(true);
        sunflower.tile_id = 27;
        sunflower.frame_x = 0;
        sunflower.frame_y = 0;
        world.set_tile(TilePos::new(118, 100), sunflower);
        assert!(validate_housing(&world, TilePos::new(105, 103)).is_suitable());
    }
}
