use crate::world_map::WorldMap;
use terraria_core::prelude::{TilePos, WallId};

pub fn place_wall(world: &WorldMap, pos: TilePos, wall: WallId) -> bool {
    let Some(mut tile) = world.get_tile(pos) else {
        return false;
    };
    if wall.0 == 0 || tile.wall_id != 0 {
        return false;
    }
    let supported = tile.is_solid()
        || [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .any(|(x, y)| {
                world
                    .get_tile(TilePos::new(pos.x + x, pos.y + y))
                    .is_some_and(|t| t.is_solid() || t.wall_id != 0)
            });
    if !supported {
        return false;
    }
    tile.wall_id = wall.0;
    tile.wall_color = 0;
    tile._padding[0] &= !0x14;
    world.set_tile(pos, tile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;
    #[test]
    fn walls_require_support_and_preserve_foreground_liquid_wires_and_foreground_coatings() {
        let w = WorldMap::new(64, 64);
        let p = TilePos::new(20, 20);
        assert!(!place_wall(&w, p, WallId(7)));
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        tile.tile_color = 4;
        tile.wire_flags = 15;
        tile.liquid_amount = 100;
        tile.liquid_type = 1;
        tile._padding[0] = 0x1e;
        w.set_tile(p, tile);
        assert!(place_wall(&w, p, WallId(7)));
        let changed = w.get_tile(p).unwrap();
        assert_eq!(changed.wall_id, 7);
        assert_eq!(changed.tile_id, 1);
        assert_eq!(changed.wire_flags, 15);
        assert_eq!(changed.liquid_amount, 100);
        assert_eq!(changed.tile_color, 4);
        assert_eq!(changed._padding[0], 0x0a);
        assert!(!place_wall(&w, p, WallId(8)));
        assert!(place_wall(&w, TilePos::new(21, 20), WallId(95)));
        assert!(!place_wall(&w, TilePos::new(-1, 20), WallId(7)));
    }
}
