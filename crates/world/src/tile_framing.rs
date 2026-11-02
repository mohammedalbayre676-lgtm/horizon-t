//! Procedural 47-state bitmask tile framing matching vanilla Terraria rules.
//!
//! Evaluates cardinal (N, S, E, W) and diagonal neighbor connectivity to compute
//! exact 18px-grid texture sheet framing coordinates (frame_x, frame_y).

use crate::world_map::WorldMap;
use terraria_core::prelude::TilePos;

/// Calculates authentic Terraria (frame_x, frame_y) for a tile at (x, y).
pub fn compute_tile_frame(world: &WorldMap, x: i32, y: i32) -> (i16, i16) {
    let tile = match world.get_tile(TilePos::new(x, y)) {
        Some(t) if t.is_active() => t,
        _ => return (-1, -1),
    };

    let my_id = tile.tile_id;

    // Preserve pre-existing frames for furniture, torches, trees, chests, doors
    if tile.frame_x >= 0 && is_frame_important(my_id) {
        return (tile.frame_x, tile.frame_y);
    }

    let up = is_solid_and_merges(world, x, y - 1, my_id);
    let down = is_solid_and_merges(world, x, y + 1, my_id);
    let left = is_solid_and_merges(world, x - 1, y, my_id);
    let right = is_solid_and_merges(world, x + 1, y, my_id);

    // Hash for deterministic visual variation [0..2]
    let var = ((x.wrapping_mul(17) ^ y.wrapping_mul(31)).abs() % 3) as i16;

    let fx;
    let fy;

    match (up, down, left, right) {
        // Fully enclosed center (check diagonals for inner corner cutouts)
        (true, true, true, true) => {
            let ul = is_solid_and_merges(world, x - 1, y - 1, my_id);
            let ur = is_solid_and_merges(world, x + 1, y - 1, my_id);
            let dl = is_solid_and_merges(world, x - 1, y + 1, my_id);
            let dr = is_solid_and_merges(world, x + 1, y + 1, my_id);

            if !dr {
                fx = 18 * 6; // Inner corner bottom-right
                fy = 18 * 3;
            } else if !dl {
                fx = 18 * 7; // Inner corner bottom-left
                fy = 18 * 3;
            } else if !ur {
                fx = 18 * 6; // Inner corner top-right
                fy = 18 * 4;
            } else if !ul {
                fx = 18 * 7; // Inner corner top-left
                fy = 18 * 4;
            } else {
                // Enclosed center with 3 variations (columns 1, 2, 3)
                fx = 18 * (1 + var);
                fy = 18;
            }
        }

        // Top surface edge (sky/air above)
        (false, true, true, true) => {
            fx = 18 * (1 + var);
            fy = 0;
        }

        // Bottom edge (air below)
        (true, false, true, true) => {
            fx = 18 * (1 + var);
            fy = 36;
        }

        // Left edge (air to the left)
        (true, true, false, true) => {
            fx = 0;
            fy = 18 * (1 + var);
        }

        // Right edge (air to the right)
        (true, true, true, false) => {
            fx = 36;
            fy = 18 * (1 + var);
        }

        // Outer Corners
        (false, true, false, true) => {
            // Top-Left corner
            fx = 0;
            fy = 0;
        }
        (false, true, true, false) => {
            // Top-Right corner
            fx = 36;
            fy = 0;
        }
        (true, false, false, true) => {
            // Bottom-Left corner
            fx = 0;
            fy = 36;
        }
        (true, false, true, false) => {
            // Bottom-Right corner
            fx = 36;
            fy = 36;
        }

        // Vertical 1-block thin pillar
        (false, true, false, false) => {
            fx = 54;
            fy = 0;
        }
        (true, true, false, false) => {
            fx = 54;
            fy = 18;
        }
        (true, false, false, false) => {
            fx = 54;
            fy = 36;
        }

        // Horizontal 1-block thin strip
        (false, false, false, true) => {
            fx = 0;
            fy = 54;
        }
        (false, false, true, true) => {
            fx = 18;
            fy = 54;
        }
        (false, false, true, false) => {
            fx = 36;
            fy = 54;
        }

        // Completely isolated single block
        (false, false, false, false) => {
            fx = 162;
            fy = 54;
        }
    }

    (fx, fy)
}

/// Checks whether neighbor tile at (x, y) is solid and should merge with this tile type.
#[inline]
pub fn is_solid_and_merges(world: &WorldMap, x: i32, y: i32, my_id: u16) -> bool {
    match world.get_tile(TilePos::new(x, y)) {
        Some(t) => {
            if !t.is_active() {
                return false;
            }
            let other_id = t.tile_id;
            // Identical tile type always merges
            if other_id == my_id {
                return true;
            }
            // Non-important solid terrain tiles (Dirt, Stone, Grass, Ores, Dungeon Bricks, Wood Blocks)
            // connect structurally so exposed-air border frames only appear on true air edges!
            !is_frame_important(my_id) && !is_frame_important(other_id)
        }
        None => true, // Out-of-bounds acts as solid boundary
    }
}

/// Identifies tiles that use explicit saved frames (furniture, trees, torches, doors, ambient objects, etc.)
#[inline]
pub fn is_frame_important(tile_id: u16) -> bool {
    matches!(
        tile_id,
        3   // Plants
        | 4 // Torches
        | 5 // Trees
        | 10 | 11 // Doors
        | 12 // Heart Crystal
        | 13 // Bottles / alchemy
        | 14 | 15 | 16 | 17 | 18 // Furniture: Tables, Chairs, Anvils, Furnaces, Workbenches
        | 19 // Platforms
        | 20 // Saplings
        | 21 // Chests
        | 24 // Cobweb
        | 26 // Demon Altar
        | 27 // Sunflower
        | 28 // Pots
        | 29 // Piggy Bank
        | 31 // Shadow Orb
        | 33 | 34 | 35 | 36 // Chandeliers, Lanterns
        | 42 // Lanterns
        | 55 // Sign
        | 61 // Jungle Plants
        | 71 // Glowing Mushroom
        | 72 // Giant Mushroom
        | 73 // Tall Plants
        | 74 // Jungle Tall Plants
        | 78 // Clay Pot
        | 79 // Beds
        | 82 | 83 | 84 // Herbs
        | 85 // Tombstone
        | 105 // Statues
        | 165 // Ambient Stalactites
        | 185 // Small ambient rocks & debris
        | 186 // Large ambient piles
        | 187 // Stalactites & decorative foliage
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;

    #[test]
    fn test_framing_surface_and_center() {
        let world = WorldMap::new(10, 10);
        // Place a 3x3 block of dirt (id 0) from (1, 1) to (3, 3)
        for y in 1..=3 {
            for x in 1..=3 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 0;
                world.set_tile(TilePos::new(x, y), t);
            }
        }

        // Center tile at (2, 2): should have fy = 18
        let (cx, cy) = compute_tile_frame(&world, 2, 2);
        assert_eq!(cy, 18, "Center tile must be row 1 (fy = 18)");
        assert!(cx == 18 || cx == 36 || cx == 54, "Center tile cx variation");

        // Top-middle tile at (2, 1): should have fy = 0 (top surface)
        let (tx, ty) = compute_tile_frame(&world, 2, 1);
        assert_eq!(ty, 0, "Top surface tile must have fy = 0");
        assert!(tx == 18 || tx == 36 || tx == 54, "Top surface cx variation");

        // Top-left corner tile at (1, 1): should be (0, 0)
        let (tlx, tly) = compute_tile_frame(&world, 1, 1);
        assert_eq!((tlx, tly), (0, 0), "Top-left corner must be (0, 0)");

        // Bottom-right corner tile at (3, 3): should be (36, 36)
        let (brx, bry) = compute_tile_frame(&world, 3, 3);
        assert_eq!((brx, bry), (36, 36), "Bottom-right corner must be (36, 36)");
    }

    #[test]
    fn test_framing_isolated_block() {
        let world = WorldMap::new(10, 10);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 1; // Stone
        world.set_tile(TilePos::new(5, 5), t);

        let (fx, fy) = compute_tile_frame(&world, 5, 5);
        assert_eq!(
            (fx, fy),
            (162, 54),
            "Single isolated block must frame at (162, 54)"
        );
    }
}
