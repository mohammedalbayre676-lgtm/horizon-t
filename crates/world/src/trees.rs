//! Resolve a tree's supporting block before harvesting or selecting biome art.
use crate::{interaction::is_tree_tile, tile::Tile, world_map::WorldMap};
use terraria_core::prelude::{ItemId, TilePos};

pub fn tree_support(world: &WorldMap, pos: TilePos) -> Option<TilePos> {
    let tree = world.get_tile(pos)?;
    if !tree.is_active() || !is_tree_tile(tree.tile_id) {
        return None;
    }
    let same_tree = |p| {
        world
            .get_tile(p)
            .is_some_and(|t| t.is_active() && t.tile_id == tree.tile_id)
    };
    let mut x = if tree.frame_y >= 198 && tree.frame_x == 44 {
        pos.x + 1
    } else if tree.frame_y >= 198 && tree.frame_x == 66 {
        pos.x - 1
    } else {
        pos.x
    };
    // Root flares can be beside the vertical trunk rather than directly above it.
    if !same_tree(TilePos::new(x, pos.y - 1)) && !same_tree(TilePos::new(x, pos.y + 1)) {
        if let Some(trunk) = [x - 1, x + 1].into_iter().find(|tx| {
            same_tree(TilePos::new(*tx, pos.y)) && same_tree(TilePos::new(*tx, pos.y - 1))
        }) {
            x = trunk;
        }
    }
    for y in pos.y + 1..world.height_tiles as i32 {
        let below = TilePos::new(x, y);
        let tile = world.get_tile(below)?;
        if tile.is_active() && tile.tile_id == tree.tile_id {
            continue;
        }
        // A leaning trunk can continue one cell to either side on the next row.
        if !tile.is_active() {
            if let Some(next) = [x - 1, x + 1]
                .into_iter()
                .find(|tx| same_tree(TilePos::new(*tx, y)))
            {
                x = next;
                continue;
            }
            return None;
        }
        return Some(below);
    }
    None
}

pub fn tree_wood(world: &WorldMap, pos: TilePos, tree: Tile) -> ItemId {
    match tree.tile_id {
        323 => ItemId(2504),
        634 => ItemId(5215),
        5 | 596 | 616 => {
            match tree_support(world, pos)
                .and_then(|p| world.get_tile(p))
                .map(|t| t.tile_id)
            {
                Some(23 | 661) => ItemId(619),
                Some(199 | 662) => ItemId(911),
                Some(60) => ItemId(620),
                Some(147) => ItemId(2503),
                Some(109 | 492) => ItemId(621),
                _ => ItemId::WOOD,
            }
        }
        _ => ItemId::WOOD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::TileInteractionManager;

    fn tree_world(kind: u16, ground: u16) -> WorldMap {
        let world = WorldMap::new(40, 40);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = ground;
        for x in 18..=22 {
            world.set_tile(TilePos::new(x, 30), tile);
        }
        tile.tile_id = kind;
        tile.frame_x = 0;
        tile.frame_y = 44;
        for y in 20..30 {
            world.set_tile(TilePos::new(20, y), tile);
        }
        tile.frame_x = 44;
        tile.frame_y = 198;
        world.set_tile(TilePos::new(19, 23), tile);
        world
    }

    #[test]
    fn trunks_branches_and_vanity_trees_resolve_the_root_material() {
        for kind in [5, 596, 616] {
            for (ground, item) in [
                (2, 9),
                (23, 619),
                (661, 619),
                (199, 911),
                (662, 911),
                (60, 620),
                (147, 2503),
                (109, 621),
                (492, 621),
            ] {
                let world = tree_world(kind, ground);
                for pos in [
                    TilePos::new(20, 20),
                    TilePos::new(20, 29),
                    TilePos::new(19, 23),
                ] {
                    assert_eq!(tree_support(&world, pos), Some(TilePos::new(20, 30)));
                    assert_eq!(
                        tree_wood(&world, pos, world.get_tile(pos).unwrap()),
                        ItemId(item)
                    );
                }
            }
        }
    }

    #[test]
    fn chopping_an_evil_trunk_drops_its_wood_and_preserves_unrelated_ground_metadata() {
        for (ground, wood) in [(23, 619), (199, 911)] {
            let world = tree_world(5, ground);
            let mut support = world.get_tile(TilePos::new(20, 30)).unwrap();
            support.wall_id = 3;
            support.tile_color = 4;
            support.wall_color = 5;
            support.wire_flags = 3;
            world.set_tile(TilePos::new(20, 30), support);
            let mut interaction = TileInteractionManager::new();
            assert_eq!(
                interaction.mine_tile(&world, TilePos::new(20, 29), 0, 1000),
                Some((ItemId(wood), 22))
            );
            for y in 20..30 {
                assert!(!world.get_tile(TilePos::new(20, y)).unwrap().is_active());
            }
            assert!(!world.get_tile(TilePos::new(19, 23)).unwrap().is_active());
            let mut after = world.get_tile(TilePos::new(20, 30)).unwrap();
            // Adjacent terrain is reframed after harvesting; other metadata stays intact.
            after.frame_x = support.frame_x;
            after.frame_y = support.frame_y;
            assert_eq!(after, support);
        }
    }

    #[test]
    fn removing_the_support_also_clears_the_base_and_recovers_the_correct_wood_once() {
        for (ground, wood) in [(23, 619), (199, 911)] {
            let world = tree_world(5, ground);
            let mut interaction = TileInteractionManager::new();
            assert_eq!(
                interaction.mine_tile(&world, TilePos::new(20, 30), 1000, 0),
                Some((ItemId::DIRT_BLOCK, 1))
            );
            assert_eq!(
                interaction
                    .detached_drops
                    .iter()
                    .filter(|(_, id)| *id == ItemId(wood))
                    .count(),
                22
            );
            for y in 20..30 {
                assert!(!world.get_tile(TilePos::new(20, y)).unwrap().is_active());
            }
            interaction.mine_tile(&world, TilePos::new(20, 30), 1000, 0);
            assert_eq!(interaction.detached_drops.len(), 22);
        }
    }
}
