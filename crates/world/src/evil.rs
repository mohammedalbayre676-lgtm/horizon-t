//! Evil-biome world interactions. These functions only mutate the supplied runtime map.

use crate::world_map::WorldMap;
use terraria_core::prelude::{TileId, TilePos};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrbBreak {
    pub origin: TilePos,
    pub crimson: bool,
}

/// Removes one complete 2x2 orb/heart, irrespective of which quadrant was hit.
/// Pickaxes cannot break these objects. Walls, wires and liquid remain intact.
pub fn break_evil_orb(
    world: &WorldMap,
    pos: TilePos,
    hammer: i32,
    explosive: bool,
) -> Option<OrbBreak> {
    if hammer <= 0 && !explosive {
        return None;
    }
    let tile = world.get_tile(pos)?;
    if !tile.is_active()
        || tile.tile_type() != TileId::SHADOW_ORB
        || tile.frame_x < 0
        || tile.frame_y < 0
    {
        return None;
    }
    let origin = TilePos::new(
        pos.x - i32::from(tile.frame_x.rem_euclid(36) / 18),
        pos.y - i32::from(tile.frame_y.rem_euclid(36) / 18),
    );
    let style = tile.frame_x / 36;
    let mut cells = Vec::with_capacity(4);
    for dy in 0..2 {
        for dx in 0..2 {
            let p = TilePos::new(origin.x + dx, origin.y + dy);
            let t = world.get_tile(p)?;
            if !t.is_active()
                || t.tile_id != 31
                || t.frame_x / 36 != style
                || i32::from(t.frame_x.rem_euclid(36)) != dx * 18
                || i32::from(t.frame_y.rem_euclid(36)) != dy * 18
            {
                return None;
            }
            cells.push((p, t));
        }
    }
    for (p, mut t) in cells {
        t.set_active(false);
        t.tile_id = 0;
        t.frame_x = -1;
        t.frame_y = -1;
        world.set_tile(p, t);
    }
    Some(OrbBreak {
        origin,
        crimson: style % 2 == 1,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeteorImpact {
    pub center: TilePos,
    pub ore_tiles: usize,
}

/// Keep the crash center at least 36 tiles away from persistent/special objects.
/// Read each intersecting chunk once rather than locking once per scanned tile.
fn meteor_site_is_protected(world: &WorldMap, center: TilePos) -> bool {
    let min_x = (center.x - 36).max(0);
    let min_y = (center.y - 36).max(0);
    let max_x = (center.x + 36).min(world.width_tiles as i32 - 1);
    let max_y = (center.y + 36).min(world.height_tiles as i32 - 1);
    for cy in min_y / 32..=max_y / 32 {
        for cx in min_x / 32..=max_x / 32 {
            let Some(chunk) = world
                .chunks
                .get(&terraria_core::prelude::ChunkPos::new(cx, cy))
            else {
                continue;
            };
            let chunk = chunk.read();
            for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                    let tile = chunk.get_tile((x % 32) as usize, (y % 32) as usize);
                    if tile.is_active()
                        && matches!(tile.tile_id,
                        21 | 26 | 41 | 43 | 44 | 88 | 128 | 226 | 269 | 467 | 470 | 475 | 481..=483 | 488 | 597 | 677..=679)
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Attempts a bounded, deterministic surface search. A failed search changes nothing.
/// Protected positions include spawn, player, dungeon, containers, signs, tile entities and homes.
pub fn land_meteor(
    world: &WorldMap,
    surface: i32,
    seed: u64,
    protected: &[(TilePos, i32)],
) -> Option<MeteorImpact> {
    const RADIUS: i32 = 12;
    let w = world.width_tiles as i32;
    let h = world.height_tiles as i32;
    if w < 100 || h < 80 {
        return None;
    }
    for attempt in 0..512u64 {
        let hash = seed.wrapping_add(attempt.wrapping_mul(0x9e3779b97f4a7c15));
        let x = 30 + (hash.wrapping_mul(6364136223846793005) % (w - 60) as u64) as i32;
        let ground = (20..surface.saturating_add(80).min(h - 20)).find(|&y| {
            world
                .get_tile(TilePos::new(x, y))
                .is_some_and(|t| t.is_solid())
        });
        let Some(y) = ground else { continue };
        let center = TilePos::new(x, y + 2);
        if protected
            .iter()
            .any(|(p, r)| (x - p.x).abs() <= r + RADIUS && (center.y - p.y).abs() <= r + RADIUS)
        {
            continue;
        }
        if meteor_site_is_protected(world, center) {
            continue;
        }
        let mut edits = Vec::new();
        let mut ore = 0;
        let mut blocked = false;
        for dy in -RADIUS..=RADIUS {
            for dx in -RADIUS..=RADIUS {
                if dx * dx + dy * dy > RADIUS * RADIUS {
                    continue;
                }
                let p = TilePos::new(x + dx, center.y + dy);
                let Some(mut t) = world.get_tile(p) else {
                    blocked = true;
                    continue;
                };
                // Refuse to destroy structures, liquids, evil objects or special terrain.
                if !matches!(t.wall_id, 0 | 2 | 3)
                    || t.liquid_amount > 0
                    || (t.is_active()
                        && !matches!(t.tile_id,
                    0..=3 | 5..=9 | 22..=25 | 32 | 52 | 53 | 57 | 59..=62 | 73 | 82..=84 | 112 | 116 | 117 | 147 | 161 | 163 | 185..=187 | 199 | 200 | 203 | 204 | 234 | 323 | 596 | 616))
                {
                    blocked = true;
                    continue;
                }
                if dx * dx + dy * dy <= 25 {
                    t.set_active(false);
                    t.tile_id = 0;
                } else if t.is_solid() {
                    t.set_active(true);
                    t.set_type(TileId::METEORITE);
                    t.set_slope(terraria_core::prelude::SlopeType::None);
                    ore += 1;
                } else if t.is_active() && crate::interaction::is_tree_tile(t.tile_id) {
                    // Remove trunks in the impact footprint along with their support.
                    t.set_active(false);
                    t.tile_id = 0;
                } else if t.wall_id == 0 {
                    continue;
                }
                // Impact generation replaces the surface rather than inheriting
                // its paint, coatings or collision shape (1.4.5.0 behavior).
                t.set_slope(terraria_core::prelude::SlopeType::None);
                t.set_in_active(false);
                if !t.is_active() {
                    t.flags &= !crate::tile::TileFlags::ACTUATOR;
                }
                t.tile_color = 0;
                t.wall_id = 0;
                t.wall_color = 0;
                t._padding[0] &= !(0x0a | 0x14);
                t.frame_x = -1;
                t.frame_y = -1;
                edits.push((p, t));
            }
        }
        if blocked || ore < 100 {
            continue;
        }
        // Fell connected upper trunks before committing the crater, so no canopy floats.
        for (p, _) in &edits {
            if world
                .get_tile(*p)
                .is_some_and(|t| t.is_active() && crate::interaction::is_tree_tile(t.tile_id))
            {
                crate::interaction::fell_tree_at(world, *p);
            }
        }
        for (p, t) in edits {
            world.set_tile(p, t);
        }
        return Some(MeteorImpact {
            center,
            ore_tiles: ore,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;

    #[test]
    fn meteor_clears_replaced_shapes_paint_coatings_and_walls_but_keeps_wires() {
        let world = WorldMap::new(400, 160);
        for y in 60..160 {
            for x in 0..400 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                tile.set_slope(terraria_core::prelude::SlopeType::SlopeDownLeft);
                tile.tile_color = 25;
                tile.wall_id = 2;
                tile.wall_color = 12;
                tile._padding = [0x1e, 0x40];
                tile.wire_flags = 15;
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let before = world.get_tile(TilePos::new(0, 100)).unwrap();
        let impact = land_meteor(&world, 60, 4, &[]).unwrap();
        let mut ore = 0;
        let mut removed = 0;
        for y in 60..=impact.center.y + 12 {
            for x in impact.center.x - 12..=impact.center.x + 12 {
                let dx = x - impact.center.x;
                let dy = y - impact.center.y;
                if dx * dx + dy * dy > 144 {
                    continue;
                }
                let tile = world.get_tile(TilePos::new(x, y)).unwrap();
                assert_eq!(tile.slope(), terraria_core::prelude::SlopeType::None);
                assert_eq!((tile.tile_color, tile.wall_color, tile.wall_id), (0, 0, 0));
                assert_eq!(tile._padding, [0, 0x40]);
                assert_eq!(tile.wire_flags, 15);
                if tile.is_active() {
                    assert_eq!(tile.tile_id, 37);
                    ore += 1;
                } else {
                    removed += 1;
                }
            }
        }
        assert_eq!(ore, impact.ore_tiles);
        assert!(removed > 0);
        assert_eq!(world.get_tile(TilePos::new(0, 100)).unwrap(), before);
    }

    #[test]
    fn meteor_protection_covers_altars_and_persistent_objects_outside_the_crater() {
        for id in [
            21, 26, 41, 43, 44, 88, 128, 226, 269, 467, 470, 475, 481, 482, 483, 488, 597, 677,
            678, 679,
        ] {
            let world = WorldMap::new(120, 120);
            let center = TilePos::new(60, 60);
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = id;
            world.set_tile(TilePos::new(96, 60), tile);
            assert!(
                meteor_site_is_protected(&world, center),
                "Protected tile {id}"
            );
            world.set_tile(TilePos::new(96, 60), Tile::EMPTY);
            world.set_tile(TilePos::new(97, 60), tile);
            assert!(!meteor_site_is_protected(&world, center));
        }
        let world = WorldMap::new(160, 160);
        for x in 0..160 {
            for y in 60..160 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = if y == 85 && x % 30 == 0 { 26 } else { 1 };
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        assert!(land_meteor(&world, 60, 4, &[]).is_none());
        assert_eq!(world.get_tile(TilePos::new(60, 85)).unwrap().tile_id, 26);
        assert_eq!(world.get_tile(TilePos::new(70, 60)).unwrap().tile_id, 1);
    }

    fn orb(world: &WorldMap, x: i32, crimson: bool) {
        for dy in 0..2 {
            for dx in 0..2 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 31;
                t.frame_x = (dx * 18 + if crimson { 36 } else { 0 }) as i16;
                t.frame_y = (dy * 18) as i16;
                t.wall_id = 3;
                t.wire_flags = 1;
                world.set_tile(TilePos::new(x + dx, 20 + dy), t);
            }
        }
    }

    #[test]
    fn orb_quadrants_tools_styles_and_no_double_count() {
        for crimson in [false, true] {
            for dy in 0..2 {
                for dx in 0..2 {
                    let w = WorldMap::new(64, 64);
                    orb(&w, 20, crimson);
                    let p = TilePos::new(20 + dx, 20 + dy);
                    assert!(break_evil_orb(&w, p, 0, false).is_none());
                    let result = break_evil_orb(&w, p, 25, false).unwrap();
                    assert_eq!(result.crimson, crimson);
                    assert_eq!(result.origin, TilePos::new(20, 20));
                    for y in 20..22 {
                        for x in 20..22 {
                            let t = w.get_tile(TilePos::new(x, y)).unwrap();
                            assert!(!t.is_active());
                            assert_eq!((t.wall_id, t.wire_flags), (3, 1));
                            assert!(break_evil_orb(&w, TilePos::new(x, y), 25, true).is_none());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn incomplete_orb_is_not_partially_destroyed() {
        let w = WorldMap::new(64, 64);
        orb(&w, 20, true);
        w.set_tile(TilePos::new(21, 21), Tile::EMPTY);
        assert!(break_evil_orb(&w, TilePos::new(20, 20), 0, true).is_none());
        assert!(w.get_tile(TilePos::new(20, 20)).unwrap().is_active());
    }

    #[test]
    fn meteor_protects_structures_and_creates_mineable_crater() {
        let w = WorldMap::new(400, 160);
        for x in 0..400 {
            for y in 60..160 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 1;
                w.set_tile(TilePos::new(x, y), t);
            }
        }
        assert!(land_meteor(&w, 60, 4, &[(TilePos::new(200, 60), 400)]).is_none());
        let impact = land_meteor(&w, 60, 4, &[(TilePos::new(200, 60), 40)]).unwrap();
        assert!(impact.ore_tiles >= 100);
        assert!((impact.center.x - 200).abs() > 52);
        assert!(!w.get_tile(impact.center).unwrap().is_active());
        assert_eq!(
            crate::interaction::get_tile_drop(37),
            Some((terraria_core::prelude::ItemId::METEORITE, 1))
        );
    }

    #[test]
    fn underground_objects_do_not_block_the_entire_surface_column() {
        let w = WorldMap::new(400, 300);
        for x in 0..400 {
            for y in 60..300 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 1;
                t.wall_id = 2;
                w.set_tile(TilePos::new(x, y), t);
            }
        }
        let protected: Vec<_> = (0..400)
            .step_by(20)
            .map(|x| (TilePos::new(x, 260), 20))
            .collect();
        let tree_x = 30 + (8u64.wrapping_mul(6364136223846793005) % 340) as i32;
        for y in 20..60 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = 5;
            w.set_tile(TilePos::new(tree_x, y), t);
        }
        let impact = land_meteor(&w, 60, 8, &protected)
            .expect("Natural walls and deep chests should allow a surface impact");
        assert_eq!(impact.center.y, 62);
        for (p, _) in protected {
            assert_eq!(w.get_tile(p).unwrap().tile_id, 1);
        }
        for y in 20..60 {
            assert!(!w.get_tile(TilePos::new(tree_x, y)).unwrap().is_active());
        }
    }
}
