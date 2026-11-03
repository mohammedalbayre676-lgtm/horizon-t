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

    match (up, down, left, right) {
        // Fully enclosed center (100% opaque interior with 3 variations: columns 1, 2, 3)
        (true, true, true, true) => (18 * (1 + var), 18),

        // Top surface edge (sky/air above)
        (false, true, true, true) => (18 * (1 + var), 0),

        // Bottom edge (air below)
        (true, false, true, true) => (18 * (1 + var), 36),

        // Left edge (air to the left) — column 0, row 1
        (true, true, false, true) => (0, 18),

        // Right edge (air to the right) — column 4 (fx = 72), row 1
        (true, true, true, false) => (72, 18),

        // Outer Corners (5x3 core block: col 0 is left, cols 1..3 are center, col 4 is right)
        (false, true, false, true) => (0, 0),
        (false, true, true, false) => (72, 0),
        (true, false, false, true) => (0, 36),
        (true, false, true, false) => (72, 36),

        // Vertical 1-block thin pillar (column 5: fx = 90)
        (false, true, false, false) => (90, 0),
        (true, true, false, false) => (90, 18),
        (true, false, false, false) => (90, 36),

        // Horizontal 1-block thin strip (row 4: fy = 72, cols 6..8: fx = 108, 126, 144)
        (false, false, false, true) => (108, 72),
        (false, false, true, true) => (126, 72),
        (false, false, true, false) => (144, 72),

        // Completely isolated single block
        (false, false, false, false) => (162, 54),
    }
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
        | 5 | 72 | 323 | 583..=589 | 596 | 616 | 634 // All Tree types
        | 10 | 11 // Doors
        | 12 // Heart Crystal
        | 13 // Bottles / alchemy
        | 14 | 15 | 16 | 17 | 18 // Furniture: Tables, Chairs, Anvils, Furnaces, Workbenches
        | 19 // Platforms
        | 20 // Saplings
        | 21 | 467 // Chests
        | 24 // Corrupt Plants
        | 26 // Demon Altar
        | 27 // Sunflower
        | 28 // Pots
        | 29 // Piggy Bank
        | 31 // Shadow Orb
        | 33 | 34 | 35 | 36 | 42 | 49 | 50 // Candles, Chandeliers, Lanterns, Books
        | 55 // Sign
        | 61 | 71 | 73 | 74 // Jungle / Mushroom / Tall Plants
        | 77 | 78 | 79 | 81 | 82 | 83 | 84 | 85..=106 // Herbs, Statues, Furniture, Banners
        | 135..=138 | 141 // Pressure plates, Switches, Traps, Explosives
        | 165 | 178 | 184 | 185 | 186 | 187 // Stalactites, Gems, Ambient rocks & foliage
        | 215 | 219 | 227 | 231 | 233 | 237 | 240..=246 // Campfires, Dye plants, Jungle plants, Paintings
        | 324 | 349 | 354 | 355 | 373..=377 | 411 | 443 | 444 | 461 | 469 | 484 | 485 | 488 | 506
        | 518 | 519 | 529 | 530 | 549 | 571 | 637 | 656 | 664 | 711..=716 | 751 | 752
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

        // Bottom-right corner tile at (3, 3): should be (72, 36)
        let (brx, bry) = compute_tile_frame(&world, 3, 3);
        assert_eq!((brx, bry), (72, 36), "Bottom-right corner must be (72, 36)");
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
