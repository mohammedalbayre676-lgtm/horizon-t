//! Terraria-compatible housing validation, room size analysis, and occupancy management.

use std::collections::{HashSet, VecDeque};
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{NpcId, TilePos};
use crate::world_map::WorldMap;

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
                format!("This room is too small (found {} tiles, need at least 60).", tiles)
            }
            Self::TooLarge { tiles } => {
                format!("This room is too large (found {} tiles, maximum is 750).", tiles)
            }
            Self::MissingDoor => "This room is missing a door!".to_string(),
            Self::MissingLight => "This room is missing a light source!".to_string(),
            Self::MissingComfort => "This room is missing a chair or comfort item!".to_string(),
            Self::MissingTable => "This room is missing a table or flat surface!".to_string(),
            Self::MissingWalls => "This room is missing valid background walls!".to_string(),
            Self::MissingFloor => "This room is missing a solid floor block to stand on!".to_string(),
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
        self.assignments.iter().find(|a| a.npc_type == npc_type).map(|a| a.home_tile)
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
            // Check background wall validity (wall_id > 0 and not natural unsafe dirt WallId 2)
            if tile.wall_id == 0 || tile.wall_id == 2 {
                missing_wall_count += 1;
            }

            // Check interior furniture
            if tile.is_active() {
                match tile.tile_id {
                    4 => has_light = true,      // Torch
                    15 => has_comfort = true,   // Chair
                    14 | 18 => has_table = true,// Table or Work Bench
                    10 | 11 => has_door = true, // Door
                    _ => {}
                }
            }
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
                if neighbor_tile.is_solid() || neighbor_tile.tile_id == 10 {
                    perimeter_blocks.insert(neighbor);
                    if neighbor_tile.tile_id == 10 || neighbor_tile.tile_id == 11 {
                        has_door = true;
                    }
                    continue;
                }
                // Platforms can also count as doors/entrances
                if neighbor_tile.tile_id == 19 {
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
            if t.tile_id == 10 || t.tile_id == 11 || t.tile_id == 19 {
                has_door = true;
            }
            if t.tile_id == 4 {
                has_light = true;
            }
            if t.tile_id == 15 {
                has_comfort = true;
            }
            if t.tile_id == 14 || t.tile_id == 18 {
                has_table = true;
            }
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

            let is_floor_solid = world.get_tile(floor_pos).is_some_and(|t| t.is_solid() && t.tile_id != 19);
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
        let wall = if valid_walls { WallId::WOOD } else { WallId::NONE };

        // Build floor, ceiling, and walls
        for y in origin_y..=(origin_y + height) {
            for x in origin_x..=(origin_x + width) {
                let mut tile = Tile::EMPTY;
                let is_border = x == origin_x || x == origin_x + width || y == origin_y || y == origin_y + height;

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
}
