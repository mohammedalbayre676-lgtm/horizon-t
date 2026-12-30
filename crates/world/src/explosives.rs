//! Terrain blast eligibility for the currently implemented natural blocks.

use crate::world_map::WorldMap;
use terraria_core::prelude::TilePos;

pub fn can_explode_tile(world: &WorldMap, pos: TilePos, hard_mode: bool) -> bool {
    let Some(tile) = world.get_tile(pos).filter(|t| t.is_active()) else {
        return false;
    };
    let eligible = matches!(tile.tile_id,
        0..=3 | 6..=9 | 22..=25 | 30 | 51..=53 | 56 | 59..=62 | 147 | 161 | 199 | 200 | 203 | 204)
        || (tile.tile_id == 37 && hard_mode);
    if !eligible {
        return false;
    }
    // Removing a supporting block must not leave protected multi-tile objects floating.
    !world
        .get_tile(TilePos::new(pos.x, pos.y - 1))
        .is_some_and(|above| {
            above.is_active()
                && matches!(
                    above.tile_id,
                    21 | 26 | 88 | 128 | 237 | 269 | 467 | 470 | 475 | 504
                )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;

    #[test]
    fn blast_rules_preserve_protected_supports_and_hardmode_meteor_gate() {
        let world = WorldMap::new(64, 64);
        let pos = TilePos::new(30, 30);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 37;
        world.set_tile(pos, tile);
        assert!(!can_explode_tile(&world, pos, false));
        assert!(can_explode_tile(&world, pos, true));
        for id in [1, 25, 56, 203] {
            tile.tile_id = id;
            world.set_tile(pos, tile);
            assert!(can_explode_tile(&world, pos, false));
            for object in [21, 26, 88, 128, 237, 269, 467, 470, 475, 504] {
                let mut above = tile;
                above.tile_id = object;
                world.set_tile(TilePos::new(30, 29), above);
                assert!(!can_explode_tile(&world, pos, true));
                world.set_tile(TilePos::new(30, 29), Tile::EMPTY);
            }
        }
    }
}
