//! Complete door objects. Background, wiring and actuator data stay at each cell.
use crate::{tile::Tile, world_map::WorldMap};
use glam::Vec2;
use terraria_core::prelude::{ItemId, TilePos, WorldPos, AABB};

fn closed(world: &WorldMap, pos: TilePos) -> Option<(TilePos, Tile)> {
    let tile = world
        .get_tile(pos)
        .filter(|t| t.is_active() && t.tile_id == 10 && t.frame_x >= 0 && t.frame_y >= 0)?;
    let origin = TilePos::new(pos.x, pos.y - (i32::from(tile.frame_y) / 18) % 3);
    let group = tile.frame_x / 54;
    let style = tile.frame_y / 54;
    (0..3)
        .all(|y| {
            world
                .get_tile(TilePos::new(origin.x, origin.y + y))
                .is_some_and(|t| {
                    t.is_active()
                        && t.tile_id == 10
                        && t.frame_x / 54 == group
                        && t.frame_y == style * 54 + y as i16 * 18
                })
        })
        .then_some((origin, tile))
}

fn clear_foreground(mut t: Tile) -> Tile {
    t.set_active(false);
    t.tile_id = 0;
    t.frame_x = -1;
    t.frame_y = -1;
    t.tile_color = 0;
    t._padding[0] &= !0x0a;
    t
}

fn foreground(mut dst: Tile, src: Tile, id: u16, fx: i16, fy: i16) -> Tile {
    dst.set_active(true);
    dst.tile_id = id;
    dst.frame_x = fx;
    dst.frame_y = fy;
    dst.tile_color = src.tile_color;
    dst._padding[0] = (dst._padding[0] & !0x0a) | (src._padding[0] & 0x0a);
    dst
}

/// Returns `true` if the closed 1x3 door at `pos` has unobstructed room to swing open on either side.
pub fn can_open(world: &WorldMap, pos: TilePos, preferred: i32) -> bool {
    let Some((origin, _)) = closed(world, pos) else {
        return false;
    };
    let preferred = if preferred < 0 { -1 } else { 1 };
    [preferred, -preferred].into_iter().any(|dir| {
        let extension = origin.x + dir;
        (0..3).all(|y| {
            world
                .get_tile(TilePos::new(extension, origin.y + y))
                .is_some_and(|t| !t.is_active())
        })
    })
}

/// Opens a complete 1x3 door into a 2x3 object, trying the preferred side first.
pub fn open(world: &WorldMap, pos: TilePos, preferred: i32) -> bool {
    let Some((origin, tile)) = closed(world, pos) else {
        return false;
    };
    let preferred = if preferred < 0 { -1 } else { 1 };
    for dir in [preferred, -preferred] {
        let extension = origin.x + dir;
        if !(0..3).all(|y| {
            world
                .get_tile(TilePos::new(extension, origin.y + y))
                .is_some_and(|t| !t.is_active())
        }) {
            continue;
        }
        let left = origin.x + dir.min(0);
        let fx = tile.frame_x / 54 * 72 + if dir < 0 { 36 } else { 0 };
        for y in 0..3 {
            let src = world
                .get_tile(TilePos::new(origin.x, origin.y + y))
                .unwrap();
            for x in 0..2 {
                let p = TilePos::new(left + x, origin.y + y);
                let dst = world.get_tile(p).unwrap();
                world.set_tile(p, foreground(dst, src, 11, fx + x as i16 * 18, src.frame_y));
            }
        }
        return true;
    }
    false
}

/// Closes a complete 2x3 object without trapping a player/NPC in the hinge column.
pub fn close(world: &WorldMap, pos: TilePos, blockers: &[AABB]) -> bool {
    let Some(t) = world
        .get_tile(pos)
        .filter(|t| t.is_active() && t.tile_id == 11 && t.frame_x >= 0 && t.frame_y >= 0)
    else {
        return false;
    };
    let left = pos.x - (i32::from(t.frame_x) % 36) / 18;
    let top = pos.y - (i32::from(t.frame_y) / 18) % 3;
    let base_x = t.frame_x / 36 * 36;
    let base_y = t.frame_y / 54 * 54;
    let hinge = left + i32::from(t.frame_x % 72 >= 36);
    let bounds = AABB::from_pos_size(
        Vec2::new(hinge as f32 * 16.0, top as f32 * 16.0),
        Vec2::new(16.0, 48.0),
    );
    if blockers.iter().any(|b| b.intersects(&bounds)) {
        return false;
    }
    if !(0..3).all(|y| {
        (0..2).all(|x| {
            world
                .get_tile(TilePos::new(left + x, top + y))
                .is_some_and(|cell| {
                    cell.is_active()
                        && cell.tile_id == 11
                        && cell.frame_x == base_x + x as i16 * 18
                        && cell.frame_y == base_y + y as i16 * 18
                })
        })
    }) {
        return false;
    }
    for y in 0..3 {
        let src = world.get_tile(TilePos::new(hinge, top + y)).unwrap();
        for x in 0..2 {
            let p = TilePos::new(left + x, top + y);
            let dst = world.get_tile(p).unwrap();
            let value = if p.x == hinge {
                foreground(dst, src, 10, t.frame_x / 72 * 54, base_y + y as i16 * 18)
            } else {
                clear_foreground(dst)
            };
            world.set_tile(p, value);
        }
    }
    true
}

/// Current item coverage is the basic wooden door. Preserve unsupported styles.
pub fn break_wooden(world: &WorldMap, pos: TilePos) -> Option<(ItemId, WorldPos)> {
    let (origin, t) = closed(world, pos)?;
    if t.frame_x / 54 != 0 || t.frame_y / 54 != 0 {
        return None;
    }
    for y in 0..3 {
        let p = TilePos::new(origin.x, origin.y + y);
        world.set_tile(p, clear_foreground(world.get_tile(p).unwrap()));
    }
    Some((
        ItemId(25),
        WorldPos::new(
            (origin.x as f32 + 0.5) * 16.0,
            (origin.y as f32 + 1.5) * 16.0,
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> WorldMap {
        let w = WorldMap::new(24, 24);
        for y in 5..8 {
            for x in 7..=9 {
                let mut t = Tile::EMPTY;
                t.wall_id = 4;
                t.wall_color = 7;
                t.wire_flags = 15;
                t.flags |= 16;
                t._padding[0] = 0x14;
                if x == 8 {
                    t.set_active(true);
                    t.tile_id = 10;
                    t.frame_x = 18;
                    t.frame_y = (y - 5) as i16 * 18;
                    t.tile_color = 12;
                    t._padding[0] |= 0x0a;
                }
                w.set_tile(TilePos::new(x, y), t);
            }
        }
        w
    }
    fn background(t: Tile) {
        assert_eq!(
            (
                t.wall_id,
                t.wall_color,
                t.wire_flags,
                t.flags & 16,
                t._padding[0] & 0x14
            ),
            (4, 7, 15, 16, 0x14)
        );
    }
    #[test]
    fn both_open_directions_close_without_losing_cell_background_or_foreground_style() {
        for dir in [-1, 1] {
            let w = setup();
            assert!(open(&w, TilePos::new(8, 6), dir));
            for y in 5..8 {
                for x in [8, 8 + dir] {
                    let t = w.get_tile(TilePos::new(x, y)).unwrap();
                    background(t);
                    assert_eq!(
                        (t.tile_id, t.tile_color, t._padding[0] & 0x0a),
                        (11, 12, 0x0a)
                    );
                }
            }
            assert!(close(&w, TilePos::new(8 + dir, 6), &[]));
            for y in 5..8 {
                let hinge = w.get_tile(TilePos::new(8, y)).unwrap();
                background(hinge);
                assert_eq!((hinge.tile_id, hinge.tile_color), (10, 12));
                let extension = w.get_tile(TilePos::new(8 + dir, y)).unwrap();
                background(extension);
                assert!(!extension.is_active());
            }
        }
    }
    #[test]
    fn obstructed_open_and_occupied_close_are_atomic() {
        let w = setup();
        for x in [7, 9] {
            let mut t = w.get_tile(TilePos::new(x, 6)).unwrap();
            t.set_active(true);
            t.tile_id = 1;
            w.set_tile(TilePos::new(x, 6), t);
        }
        let before = w.get_tile(TilePos::new(8, 6)).unwrap();
        assert!(!open(&w, TilePos::new(8, 6), 1));
        assert_eq!(w.get_tile(TilePos::new(8, 6)).unwrap(), before);
        let w = setup();
        assert!(open(&w, TilePos::new(8, 6), 1));
        let before = w.get_tile(TilePos::new(8, 6)).unwrap();
        let body = AABB::from_pos_size(Vec2::new(128.0, 80.0), Vec2::new(20.0, 42.0));
        assert!(!close(&w, TilePos::new(9, 6), &[body]));
        assert_eq!(w.get_tile(TilePos::new(8, 6)).unwrap(), before);
    }
    #[test]
    fn break_yields_one_door_and_preserves_walls_wires_and_coatings() {
        let w = setup();
        assert_eq!(break_wooden(&w, TilePos::new(8, 7)).unwrap().0, ItemId(25));
        assert!(break_wooden(&w, TilePos::new(8, 7)).is_none());
        for y in 5..8 {
            let t = w.get_tile(TilePos::new(8, y)).unwrap();
            background(t);
            assert!(!t.is_active());
            assert_eq!(t._padding[0] & 0x0a, 0);
        }
    }
}
