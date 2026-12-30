//! Terrain evidence used by the existing cave backdrop heuristic.
use terraria_core::prelude::TilePos;
use terraria_world::prelude::WorldMap;

pub(crate) fn column_terrain(
    world: &WorldMap,
    x: i32,
    top: i32,
    bottom: i32,
) -> (bool, Option<i32>) {
    let mut solid_count = 0;
    let mut has_wall = false;
    let mut first = None;
    for y in top..=bottom {
        if let Some(tile) = world.get_tile(TilePos::new(x, y)) {
            // Active torches/plants/furniture are not earth; actuation also matters.
            let solid = tile.is_solid();
            solid_count += u32::from(solid);
            has_wall |= tile.wall_id > 0;
            if first.is_none() && (solid || tile.wall_id > 0) {
                first = Some(y);
            }
        }
    }
    (solid_count >= 6 || has_wall, first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::prelude::Tile;

    #[test]
    fn torch_vegetation_and_furniture_do_not_create_earth_curtains_over_a_thin_platform() {
        let world = WorldMap::new(30, 60);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 1;
        for y in 30..35 {
            world.set_tile(TilePos::new(10, y), t);
        }
        for (y, id) in [(20, 4), (21, 3), (22, 14), (23, 5), (24, 19)] {
            let mut deco = t;
            deco.tile_id = id;
            world.set_tile(TilePos::new(10, y), deco);
        }
        assert_eq!(column_terrain(&world, 10, 0, 50), (false, Some(30)));
        world.set_tile(TilePos::new(10, 35), t);
        assert_eq!(column_terrain(&world, 10, 0, 50), (true, Some(30)));
        t.set_in_active(true);
        world.set_tile(TilePos::new(10, 35), t);
        assert_eq!(column_terrain(&world, 10, 0, 50), (false, Some(30)));
        let mut wall = Tile::EMPTY;
        wall.wall_id = 4;
        world.set_tile(TilePos::new(10, 25), wall);
        assert_eq!(column_terrain(&world, 10, 0, 50), (true, Some(25)));
    }
}
