//! Base terrain framing with cardinal and diagonal connectivity.
//!
//! Evaluates cardinal (N, S, E, W) and diagonal neighbor connectivity to compute
//! 18px-grid texture sheet framing coordinates (frame_x, frame_y). Specialized
//! grass/material blending remains separate and is not fully implemented.

use crate::world_map::WorldMap;
use terraria_core::prelude::TilePos;

// Adapted from TerraFirma src/uvrules.cpp, base uvRules table.
// Copyright (c) 2015 seancode; Copyright 2025 Sean Kasun. BSD-2-Clause.
// Full notice and pinned source revision: THIRD_PARTY_NOTICES.md.
type BaseUvRule = (u16, u16, [(i16, i16); 3]);
const BASE_UV_RULES: &[BaseUvRule] = &[
    (0x50ff, 0x00ff, [(108, 18), (126, 18), (144, 18)]),
    (0x05ff, 0x00ff, [(108, 36), (126, 36), (144, 36)]),
    (0x44ff, 0x00ff, [(180, 0), (180, 18), (180, 36)]),
    (0x11ff, 0x00ff, [(198, 0), (198, 18), (198, 36)]),
    (0x00ff, 0x00ff, [(18, 18), (36, 18), (54, 18)]),
    (0x007f, 0x003f, [(18, 0), (36, 0), (54, 0)]),
    (0x00df, 0x00cf, [(18, 36), (36, 36), (54, 36)]),
    (0x00f7, 0x00f3, [(0, 0), (0, 18), (0, 36)]),
    (0x00fd, 0x00fc, [(72, 0), (72, 18), (72, 36)]),
    (0x0077, 0x0033, [(0, 54), (36, 54), (72, 54)]),
    (0x007d, 0x003c, [(18, 54), (54, 54), (90, 54)]),
    (0x00d7, 0x00c3, [(0, 72), (36, 72), (72, 72)]),
    (0x00dd, 0x00cc, [(18, 72), (54, 72), (90, 72)]),
    (0x00f5, 0x00f0, [(90, 0), (90, 18), (90, 36)]),
    (0x005f, 0x000f, [(108, 72), (126, 72), (144, 72)]),
    (0x0075, 0x0030, [(108, 0), (126, 0), (144, 0)]),
    (0x00d5, 0x00c0, [(108, 54), (126, 54), (144, 54)]),
    (0x0057, 0x0003, [(162, 0), (162, 18), (162, 36)]),
    (0x005d, 0x000c, [(216, 0), (216, 18), (216, 36)]),
    (0x0055, 0x0000, [(162, 54), (180, 54), (198, 54)]),
    (0, 0, [(18, 18), (36, 18), (54, 18)]),
];

fn base_frame(mask: u16, variation: usize) -> (i16, i16) {
    for &(required, value, frames) in BASE_UV_RULES {
        if mask & required == value {
            return frames[variation % 3];
        }
    }
    unreachable!("The final base UV rule matches every mask")
}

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

    let mut mask = 0u16;
    for (dx, dy, bits) in [
        (0, -1, 0xc0),
        (0, 1, 0x30),
        (-1, 0, 0x0c),
        (1, 0, 0x03),
        (-1, -1, 0xc000),
        (1, -1, 0x3000),
        (-1, 1, 0x0c00),
        (1, 1, 0x0300),
    ] {
        if is_solid_and_merges(world, x + dx, y + dy, my_id) {
            mask |= bits;
        }
    }
    // Preserve deterministic variation rather than consuming gameplay RNG draws.
    let variation = (x.wrapping_mul(17) ^ y.wrapping_mul(31)).unsigned_abs() as usize % 3;
    base_frame(mask, variation)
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

/// Total tile ID count in Terraria 1.4.5.0 (`.wld` format v315).
pub const TILE_COUNT: usize = 753;

/// Exact 411 `Main.tileFrameImportant` tile IDs extracted from Terraria 1.4.5.0 v315.
pub const V315_TILE_FRAME_IMPORTANT_IDS: &[u16] = &[
    3, 4, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 24, 26, 27, 28, 29, 31, 33, 34, 35,
    36, 42, 49, 50, 55, 61, 71, 72, 73, 74, 77, 78, 79, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91,
    92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 110, 113, 114, 125, 126,
    128, 129, 132, 133, 134, 135, 136, 137, 138, 139, 141, 142, 143, 144, 149, 165, 171, 172, 173,
    174, 178, 184, 185, 186, 187, 201, 207, 209, 210, 212, 215, 216, 217, 218, 219, 220, 227, 228,
    231, 233, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 254, 269, 270, 271,
    275, 276, 277, 278, 279, 280, 281, 282, 283, 285, 286, 287, 288, 289, 290, 291, 292, 293, 294,
    295, 296, 297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 314, 316, 317,
    318, 319, 320, 323, 324, 334, 335, 337, 338, 339, 349, 354, 355, 356, 358, 359, 360, 361, 362,
    363, 364, 372, 373, 374, 375, 376, 377, 378, 380, 386, 387, 388, 389, 390, 391, 392, 393, 394,
    395, 405, 406, 410, 411, 412, 413, 414, 419, 420, 423, 424, 425, 427, 428, 429, 435, 436, 437,
    438, 439, 440, 441, 442, 443, 444, 445, 452, 453, 454, 455, 456, 457, 461, 462, 463, 464, 465,
    466, 467, 468, 469, 470, 471, 475, 476, 480, 484, 485, 486, 487, 488, 489, 490, 491, 493, 494,
    497, 499, 505, 506, 509, 510, 511, 518, 519, 520, 521, 522, 523, 524, 525, 526, 527, 529, 530,
    531, 532, 533, 538, 542, 543, 544, 545, 547, 548, 549, 550, 551, 552, 553, 554, 555, 556, 558,
    559, 560, 564, 565, 567, 568, 569, 570, 571, 572, 573, 579, 580, 581, 582, 583, 584, 585, 586,
    587, 588, 589, 590, 591, 592, 593, 594, 595, 596, 597, 598, 599, 600, 601, 602, 603, 604, 605,
    606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 619, 620, 621, 622, 623, 624, 629,
    630, 631, 632, 634, 637, 639, 640, 642, 643, 644, 645, 646, 647, 648, 649, 650, 651, 652, 653,
    654, 656, 657, 658, 660, 663, 664, 665, 693, 694, 695, 696, 698, 699, 700, 701, 702, 703, 704,
    705, 706, 707, 709, 710, 711, 712, 713, 714, 715, 716, 720, 721, 723, 724, 725, 726, 733, 751,
    752,
];

const _: () = assert!(V315_TILE_FRAME_IMPORTANT_IDS.len() == 411);

const TILE_FRAME_IMPORTANT_TABLE: [bool; TILE_COUNT] = {
    let mut table = [false; TILE_COUNT];
    let mut i = 0;
    while i < V315_TILE_FRAME_IMPORTANT_IDS.len() {
        table[V315_TILE_FRAME_IMPORTANT_IDS[i] as usize] = true;
        i += 1;
    }
    table
};

/// Identifies tiles that use explicit saved frames in Terraria 1.4.5.0 v315
/// (furniture, trees, torches, doors, ambient objects, pylons, relics, etc.).
#[inline]
pub fn is_frame_important(tile_id: u16) -> bool {
    TILE_FRAME_IMPORTANT_TABLE
        .get(tile_id as usize)
        .copied()
        .unwrap_or(false)
}

/// Returns the exact 95-byte LSB-first `tileFrameImportant` bitfield for Terraria 1.4.5.0 v315
/// (`TILE_COUNT = 753`, 411 bits set).
pub fn v315_tile_frame_important_bitfield() -> Vec<u8> {
    let mut bytes = vec![0u8; TILE_COUNT.div_ceil(8)];
    for &id in V315_TILE_FRAME_IMPORTANT_IDS {
        let idx = id as usize;
        bytes[idx / 8] |= 1u8 << (idx % 8);
    }
    bytes
}

/// Terraria `Framing.wallFrameLookup` 36px-grid lookup table indexed by 4-bit cardinal mask:
/// bit 0 = Up (N), bit 1 = Left (W), bit 2 = Right (E), bit 3 = Down (S).
const WALL_FRAME_LOOKUP: [[(i16, i16); 3]; 16] = [
    [(324, 108), (360, 108), (396, 108)], // 0: isolated
    [(216, 108), (252, 108), (288, 108)], // 1: N
    [(432, 0), (432, 36), (432, 72)],     // 2: W
    [(36, 144), (108, 144), (180, 144)],  // 3: N + W (bottom-right corner)
    [(324, 0), (324, 36), (324, 72)],     // 4: E
    [(0, 144), (72, 144), (144, 144)],    // 5: N + E (bottom-left corner)
    [(216, 144), (252, 144), (288, 144)], // 6: W + E (horizontal bar)
    [(36, 72), (72, 72), (108, 72)],      // 7: N + W + E (bottom edge)
    [(216, 0), (252, 0), (288, 0)],       // 8: S
    [(180, 0), (180, 36), (180, 72)],     // 9: N + S (vertical pillar)
    [(36, 108), (108, 108), (180, 108)],  // 10: W + S (top-right corner)
    [(144, 0), (144, 36), (144, 72)],     // 11: N + W + S (right edge)
    [(0, 108), (72, 108), (144, 108)],    // 12: E + S (top-left corner)
    [(0, 0), (0, 36), (0, 72)],           // 13: N + E + S (left edge)
    [(36, 0), (72, 0), (108, 0)],         // 14: W + E + S (top edge)
    [(36, 36), (72, 36), (108, 36)],      // 15: N + W + E + S (center interior)
];

/// Calculates authentic Terraria 36px-grid wall framing coordinates `(frame_x, frame_y)`
/// for the background wall at `(x, y)` based on its 4 cardinal wall neighbors.
/// Returns `(-1, -1)` if no wall is present or `(x, y)` is out of bounds.
pub fn compute_wall_frame(world: &WorldMap, x: i32, y: i32) -> (i16, i16) {
    match world.get_tile(TilePos::new(x, y)) {
        Some(t) if t.wall_id != 0 => {}
        _ => return (-1, -1),
    }

    let has_wall = |nx: i32, ny: i32| match world.get_tile(TilePos::new(nx, ny)) {
        Some(t) => t.wall_id != 0,
        None => true, // Out-of-bounds acts as connected boundary
    };

    let mut mask = 0usize;
    if has_wall(x, y - 1) {
        mask |= 1;
    }
    if has_wall(x - 1, y) {
        mask |= 2;
    }
    if has_wall(x + 1, y) {
        mask |= 4;
    }
    if has_wall(x, y + 1) {
        mask |= 8;
    }

    let variation = (x.wrapping_mul(17) ^ y.wrapping_mul(31)).unsigned_abs() as usize % 3;
    WALL_FRAME_LOOKUP[mask][variation]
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

        // TerraFirma base table: exposed top-left corner uses the row at y=54.
        let (tlx, tly) = compute_tile_frame(&world, 1, 1);
        assert!(matches!((tlx, tly), (0, 54) | (36, 54) | (72, 54)));

        // Exposed bottom-right corner has a distinct row from an ordinary side edge.
        let (brx, bry) = compute_tile_frame(&world, 3, 3);
        assert!(matches!((brx, bry), (18, 72) | (54, 72) | (90, 72)));
    }

    #[test]
    fn test_framing_isolated_block() {
        let world = WorldMap::new(10, 10);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 1; // Stone
        world.set_tile(TilePos::new(5, 5), t);

        let (fx, fy) = compute_tile_frame(&world, 5, 5);
        assert!(matches!((fx, fy), (162, 54) | (180, 54) | (198, 54)));
    }

    #[test]
    fn diagonal_gaps_and_thin_strips_use_distinct_native_regions() {
        // Fully cardinal-connected tiles with paired missing diagonals are not interior tiles.
        assert_eq!(base_frame(0x0fff, 0), (108, 18)); // Both upper diagonals missing.
        assert_eq!(base_frame(0xf0ff, 1), (126, 36)); // Both lower diagonals missing.
        assert_eq!(base_frame(0x33ff, 2), (180, 36)); // Both left diagonals missing.
        assert_eq!(base_frame(0xccff, 0), (198, 0)); // Both right diagonals missing.
        assert_eq!(base_frame(0xffff, 2), (54, 18));
        assert_eq!(base_frame(0x0030, 1), (126, 0)); // Down-only cap.
        assert_eq!(base_frame(0x00c0, 2), (144, 54)); // Up-only cap.
        assert_eq!(base_frame(0x0003, 1), (162, 18)); // Right-only cap.
        assert_eq!(base_frame(0x000c, 2), (216, 36)); // Left-only cap.
    }

    #[test]
    fn changing_only_diagonal_world_cells_changes_the_inner_edge_frame() {
        let world = WorldMap::new(8, 8);
        let mut tile = Tile::EMPTY;
        tile.tile_id = 1;
        tile.set_active(true);
        for y in 2..=4 {
            for x in 2..=4 {
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let before = compute_tile_frame(&world, 3, 3);
        world.set_tile(TilePos::new(2, 2), Tile::EMPTY);
        world.set_tile(TilePos::new(4, 2), Tile::EMPTY);
        let after = compute_tile_frame(&world, 3, 3);
        assert_eq!(before.1, 18);
        assert!([18, 36, 54].contains(&before.0));
        assert_eq!(after.1, 18);
        assert!([108, 126, 144].contains(&after.0));
        assert_eq!(after, compute_tile_frame(&world, 3, 3));
    }

    #[test]
    fn frame_important_includes_tabletop_and_furniture_ids_and_preserves_saved_frames() {
        let world = WorldMap::new(16, 16);
        for id in [13u16, 16, 18, 21, 26, 85, 114, 239, 372, 380, 405] {
            assert!(is_frame_important(id), "Tile {id} must be frame_important");
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = id;
            tile.frame_x = 18;
            tile.frame_y = 36;
            world.set_tile(TilePos::new(4, 4), tile);
            assert_eq!(compute_tile_frame(&world, 4, 4), (18, 36));
        }
    }

    #[test]
    fn v315_tile_frame_important_bitset_has_exact_411_ids_and_95_bytes() {
        assert_eq!(TILE_COUNT, 753);
        assert_eq!(V315_TILE_FRAME_IMPORTANT_IDS.len(), 411);
        for pair in V315_TILE_FRAME_IMPORTANT_IDS.windows(2) {
            assert!(
                pair[0] < pair[1],
                "V315_TILE_FRAME_IMPORTANT_IDS must be strictly sorted and unique: {:?}",
                pair
            );
        }

        let bitfield = v315_tile_frame_important_bitfield();
        assert_eq!(bitfield.len(), 95);

        let mut set_count = 0usize;
        for id in 0..TILE_COUNT {
            let bit_set = (bitfield[id / 8] & (1u8 << (id % 8))) != 0;
            assert_eq!(
                bit_set,
                is_frame_important(id as u16),
                "Bitfield mismatch for tile ID {id}"
            );
            if bit_set {
                set_count += 1;
            }
        }
        assert_eq!(set_count, 411);
        // Out-of-range IDs return false
        assert!(!is_frame_important(753));
        assert!(!is_frame_important(u16::MAX));
        // Spot-check key v315 IDs
        for important in [3, 4, 129, 236, 238, 314, 597, 646, 733, 751, 752] {
            assert!(is_frame_important(important));
        }
        for terrain in [0, 1, 2, 53, 59, 60, 70, 211, 367, 368, 481, 659] {
            assert!(!is_frame_important(terrain));
        }
    }

    #[test]
    fn compute_wall_frame_handles_center_edges_corners_isolated_and_empty() {
        let world = WorldMap::new(12, 12);
        // Empty cell has no wall frame
        assert_eq!(compute_wall_frame(&world, 5, 5), (-1, -1));

        // 3x3 patch of walls at (3..=5, 3..=5)
        for y in 3..=5 {
            for x in 3..=5 {
                let mut t = Tile::EMPTY;
                t.wall_id = 4;
                world.set_tile(TilePos::new(x, y), t);
            }
        }

        // Center (4, 4) -> all 4 neighbors -> (36|72|108, 36)
        let center = compute_wall_frame(&world, 4, 4);
        assert_eq!(center.1, 36);
        assert!([36, 72, 108].contains(&center.0));

        // Top edge (4, 3) -> W+E+S -> (36|72|108, 0)
        let top = compute_wall_frame(&world, 4, 3);
        assert_eq!(top.1, 0);
        assert!([36, 72, 108].contains(&top.0));

        // Bottom edge (4, 5) -> N+W+E -> (36|72|108, 72)
        let bottom = compute_wall_frame(&world, 4, 5);
        assert_eq!(bottom.1, 72);
        assert!([36, 72, 108].contains(&bottom.0));

        // Left edge (3, 4) -> N+E+S -> (0, 0|36|72)
        let left = compute_wall_frame(&world, 3, 4);
        assert_eq!(left.0, 0);
        assert!([0, 36, 72].contains(&left.1));

        // Right edge (5, 4) -> N+W+S -> (144, 0|36|72)
        let right = compute_wall_frame(&world, 5, 4);
        assert_eq!(right.0, 144);
        assert!([0, 36, 72].contains(&right.1));

        // Top-left corner (3, 3) -> E+S -> (0|72|144, 108)
        let tl = compute_wall_frame(&world, 3, 3);
        assert_eq!(tl.1, 108);
        assert!([0, 72, 144].contains(&tl.0));

        // Isolated wall at (9, 9) -> mask 0 -> (324|360|396, 108)
        let mut isolated = Tile::EMPTY;
        isolated.wall_id = 4;
        world.set_tile(TilePos::new(9, 9), isolated);
        let iso = compute_wall_frame(&world, 9, 9);
        assert_eq!(iso.1, 108);
        assert!([324, 360, 396].contains(&iso.0));
    }
}
