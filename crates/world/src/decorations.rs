//! Saved-frame boss decorations. Placement validates the entire object before writing.

use crate::{tile::Tile, world_map::WorldMap};
use glam::Vec2;
use terraria_core::prelude::{Direction, ItemId, SlopeType, TilePos, WorldPos};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BossDecoration {
    pub item: ItemId,
    pub tile_id: u16,
    pub style: i16,
    pub height: i32,
    pub width: i32,
}

impl BossDecoration {
    pub fn from_item(item: ItemId) -> Option<Self> {
        let (tile_id, style, height, width) = match item.0 {
            1361 => (240, 1, 3, 3),
            1362 => (240, 2, 3, 3),
            4925 => (617, 1, 4, 3),
            4926 => (617, 2, 4, 3),
            5486 => (242, 67, 4, 6),
            _ => return None,
        };
        Some(Self {
            item,
            tile_id,
            style,
            height,
            width,
        })
    }

    pub fn from_tile(tile: Tile) -> Option<Self> {
        if !tile.is_active() || tile.frame_x < 0 || tile.frame_y < 0 {
            return None;
        }
        let style = tile.frame_x / 54;
        if tile.tile_id == 242
            && (216..324).contains(&tile.frame_x)
            && (936..1008).contains(&tile.frame_y)
        {
            return Self::from_item(ItemId(5486));
        }
        let item = match (tile.tile_id, style, tile.frame_y) {
            (240, 1, 0..=53) => ItemId(1361),
            (240, 2, 0..=53) => ItemId(1362),
            (617, 1, 0..=143) => ItemId(4925),
            (617, 2, 0..=143) => ItemId(4926),
            _ => return None,
        };
        Self::from_item(item)
    }

    pub fn origin(self, pos: TilePos, tile: Tile) -> TilePos {
        TilePos::new(
            pos.x - i32::from(tile.frame_x % (self.width as i16 * 18) / 18),
            pos.y - i32::from(tile.frame_y % (self.height as i16 * 18) / 18),
        )
    }

    pub fn supported(self, world: &WorldMap, top: TilePos) -> bool {
        if matches!(self.tile_id, 240 | 242) {
            (0..self.height).all(|dy| {
                (0..self.width).all(|dx| {
                    world
                        .get_tile(TilePos::new(top.x + dx, top.y + dy))
                        .is_some_and(|t| t.wall_id != 0)
                })
            })
        } else {
            (0..self.width).all(|dx| {
                world
                    .get_tile(TilePos::new(top.x + dx, top.y + self.height))
                    .is_some_and(|t| t.supports_floor_furniture())
            })
        }
    }

    /// Native sheet origin; the 6x4 painting sheet wraps after 27 vertical styles.
    pub fn frame_origin(self) -> (i16, i16) {
        if self.tile_id == 242 {
            (self.style / 27 * 108, self.style % 27 * 72)
        } else {
            (self.style * 54, 0)
        }
    }

    /// The cursor identifies the bottom center, as for a furniture placement origin.
    pub fn place(
        self,
        world: &WorldMap,
        cursor: TilePos,
        facing: Direction,
        player: WorldPos,
        size: Vec2,
    ) -> bool {
        let top = TilePos::new(cursor.x - (self.width - 1) / 2, cursor.y - self.height + 1);
        if !self.supported(world, top) {
            return false;
        }
        for dy in 0..self.height {
            for dx in 0..self.width {
                let pos = TilePos::new(top.x + dx, top.y + dy);
                let Some(tile) = world.get_tile(pos) else {
                    return false;
                };
                if tile.is_active() || tile.liquid_amount > 0 {
                    return false;
                }
                let p = Vec2::new(pos.x as f32 * 16.0, pos.y as f32 * 16.0);
                if p.x < player.x() + size.x
                    && p.x + 16.0 > player.x()
                    && p.y < player.y() + size.y
                    && p.y + 16.0 > player.y()
                {
                    return false;
                }
            }
        }
        let direction_row = if self.tile_id == 617 && facing == Direction::Right {
            72
        } else {
            0
        };
        let (base_x, base_y) = self.frame_origin();
        for dy in 0..self.height {
            for dx in 0..self.width {
                let pos = TilePos::new(top.x + dx, top.y + dy);
                let mut tile = world.get_tile(pos).unwrap();
                tile.set_active(true);
                tile.set_in_active(false);
                tile.set_slope(SlopeType::None);
                tile.tile_id = self.tile_id;
                tile.tile_color = 0;
                tile._padding[0] &= !0x0a; // Clear foreground coatings; retain wall coatings.
                tile.frame_x = base_x + dx as i16 * 18;
                tile.frame_y = base_y + direction_row + dy as i16 * 18;
                world.set_tile(pos, tile);
            }
        }
        true
    }

    /// Clear only cells belonging to this object's saved frame, preserving nearby objects.
    pub fn remove(self, world: &WorldMap, pos: TilePos, tile: Tile) {
        let top = self.origin(pos, tile);
        let base_y = tile.frame_y / (self.height as i16 * 18) * (self.height as i16 * 18);
        for dy in 0..self.height {
            for dx in 0..self.width {
                let p = TilePos::new(top.x + dx, top.y + dy);
                if let Some(mut cell) = world.get_tile(p) {
                    if cell.is_active()
                        && cell.tile_id == self.tile_id
                        && cell.frame_x == self.frame_origin().0 + dx as i16 * 18
                        && cell.frame_y == base_y + dy as i16 * 18
                    {
                        cell.set_active(false);
                        cell.tile_id = 0;
                        cell.frame_x = -1;
                        cell.frame_y = -1;
                        world.set_tile(p, cell);
                    }
                }
            }
        }
    }
}

/// A local support edit can detach at most the nearby 3x4 objects, without a world scan.
pub fn detach_unsupported_near(world: &WorldMap, changed: TilePos) -> Vec<(TilePos, ItemId)> {
    let mut drops = Vec::new();
    for y in changed.y - 4..=changed.y {
        for x in changed.x - 5..=changed.x + 5 {
            let pos = TilePos::new(x, y);
            let Some(tile) = world.get_tile(pos) else {
                continue;
            };
            let Some(object) = BossDecoration::from_tile(tile) else {
                continue;
            };
            let top = object.origin(pos, tile);
            if !object.supported(world, top) {
                object.remove(world, pos, tile);
                drops.push((top, object.item));
            }
        }
    }
    drops
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::TileInteractionManager;

    #[test]
    fn all_twenty_four_painting_cells_recover_one_item_and_loss_of_any_wall_detaches_once() {
        let painting = BossDecoration::from_item(ItemId(5486)).unwrap();
        for cell in 0..24 {
            let w = fixture();
            assert!(painting.place(
                &w,
                TilePos::new(12, 19),
                Direction::Right,
                WorldPos::new(400.0, 0.0),
                Vec2::new(20.0, 42.0)
            ));
            let p = TilePos::new(10 + cell % 6, 16 + cell / 6);
            let t = w.get_tile(p).unwrap();
            assert_eq!(painting.origin(p, t), TilePos::new(10, 16));
            let mut mining = TileInteractionManager::new();
            assert_eq!(mining.mine_tile(&w, p, 1, 0), Some((ItemId(5486), 1)));
            assert_eq!(mining.mine_tile(&w, p, 1, 0), None);
            for y in 16..20 {
                for x in 10..16 {
                    let t = w.get_tile(TilePos::new(x, y)).unwrap();
                    assert!(!t.is_active());
                    assert_eq!((t.wall_id, t.wire_flags, t.wall_color), (4, 5, 7));
                }
            }
        }
        let w = fixture();
        assert!(painting.place(
            &w,
            TilePos::new(12, 19),
            Direction::Left,
            WorldPos::new(400.0, 0.0),
            Vec2::new(20.0, 42.0)
        ));
        let p = TilePos::new(15, 19);
        let mut t = w.get_tile(p).unwrap();
        t.wall_id = 0;
        w.set_tile(p, t);
        assert_eq!(
            detach_unsupported_near(&w, p),
            vec![(TilePos::new(10, 16), ItemId(5486))]
        );
        assert!(detach_unsupported_near(&w, p).is_empty());
    }

    fn fixture() -> WorldMap {
        let world = WorldMap::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let mut tile = Tile::EMPTY;
                tile.wall_id = 4;
                tile.wire_flags = 5;
                tile.wall_color = 7;
                if y == 20 {
                    tile.set_active(true);
                    tile.tile_id = 1;
                }
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        world
    }

    #[test]
    fn all_quadrants_recover_one_correct_decoration_and_preserve_background() {
        for id in [1361, 1362, 4925, 4926] {
            for facing in [Direction::Left, Direction::Right] {
                let object = BossDecoration::from_item(ItemId(id)).unwrap();
                for dy in 0..object.height {
                    for dx in 0..3 {
                        let world = fixture();
                        assert!(object.place(
                            &world,
                            TilePos::new(8, 19),
                            facing,
                            WorldPos::new(400.0, 0.0),
                            Vec2::new(20.0, 42.0)
                        ));
                        let pos = TilePos::new(7 + dx, 20 - object.height + dy);
                        let cell = world.get_tile(pos).unwrap();
                        assert!(!cell.is_solid());
                        assert_eq!(
                            crate::tile_framing::compute_tile_frame(&world, pos.x, pos.y),
                            (cell.frame_x, cell.frame_y)
                        );
                        let mut mining = TileInteractionManager::new();
                        assert_eq!(
                            mining.mine_tile(&world, pos, 1000, 0),
                            Some((ItemId(id), 1))
                        );
                        assert_eq!(mining.mine_tile(&world, pos, 1000, 0), None);
                        for y in 20 - object.height..20 {
                            for x in 7..10 {
                                let tile = world.get_tile(TilePos::new(x, y)).unwrap();
                                assert!(!tile.is_active());
                                assert_eq!(
                                    (tile.wall_id, tile.wire_flags, tile.wall_color),
                                    (4, 5, 7)
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn placement_rejects_partial_obstruction_missing_support_edges_and_player() {
        let object = BossDecoration::from_item(ItemId(4925)).unwrap();
        for bad in 0..4 {
            let world = fixture();
            let cursor = if bad == 0 {
                TilePos::new(0, 19)
            } else {
                TilePos::new(8, 19)
            };
            if bad == 1 {
                world.set_tile(TilePos::new(9, 20), Tile::EMPTY);
            }
            if bad == 2 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                world.set_tile(TilePos::new(9, 16), t);
            }
            let player = if bad == 3 {
                WorldPos::new(128.0, 280.0)
            } else {
                WorldPos::new(400.0, 0.0)
            };
            assert!(!object.place(
                &world,
                cursor,
                Direction::Left,
                player,
                Vec2::new(20.0, 42.0)
            ));
            assert!(!world.get_tile(TilePos::new(7, 19)).unwrap().is_active());
        }
        let world = fixture();
        world.set_tile(TilePos::new(9, 17), Tile::EMPTY);
        assert!(!BossDecoration::from_item(ItemId(1361)).unwrap().place(
            &world,
            TilePos::new(8, 19),
            Direction::Left,
            WorldPos::new(400.0, 0.0),
            Vec2::ONE
        ));
    }

    #[test]
    fn support_removal_drops_the_relic_once_without_clearing_its_neighbor() {
        let world = fixture();
        let object = BossDecoration::from_item(ItemId(4925)).unwrap();
        let neighbor = BossDecoration::from_item(ItemId(4926)).unwrap();
        for (obj, x) in [(object, 8), (neighbor, 11)] {
            assert!(obj.place(
                &world,
                TilePos::new(x, 19),
                Direction::Right,
                WorldPos::new(400.0, 0.0),
                Vec2::ONE
            ));
        }
        let mut mining = TileInteractionManager::new();
        assert_eq!(
            mining.mine_tile(&world, TilePos::new(7, 20), 1000, 0),
            Some((ItemId::STONE_BLOCK, 1))
        );
        assert_eq!(
            mining.detached_drops,
            vec![(TilePos::new(7, 16), ItemId(4925))]
        );
        assert!(world.get_tile(TilePos::new(10, 16)).unwrap().is_active());
        assert!(detach_unsupported_near(&world, TilePos::new(7, 20)).is_empty());
    }

    #[test]
    fn relic_can_rest_on_platforms_and_detaches_when_platform_is_mined() {
        let world = fixture();
        let mut platform = Tile::EMPTY;
        platform.set_active(true);
        platform.tile_id = 19;
        for x in 14..17 {
            world.set_tile(TilePos::new(x, 16), platform);
        }

        let relic = BossDecoration::from_item(ItemId(4925)).unwrap();
        assert!(relic.place(
            &world,
            TilePos::new(15, 15),
            Direction::Right,
            WorldPos::new(400.0, 0.0),
            Vec2::ONE
        ));

        let mut mining = TileInteractionManager::new();
        assert_eq!(
            mining.mine_tile(&world, TilePos::new(15, 16), 100, 0),
            Some((ItemId::new(94), 1))
        );
        assert_eq!(
            mining.detached_drops,
            vec![(TilePos::new(14, 12), ItemId(4925))]
        );
        assert!(!world.get_tile(TilePos::new(14, 12)).unwrap().is_active());
    }
}
