//! Retail 1.4.5.0 wallHouse classification (IDs 1 through 366) and catalog helpers.
//! Public reference: <https://terraria.wiki.gg/wiki/Wall_IDs>

use crate::wall_catalog::lookup_catalog_wall;
use terraria_core::prelude::ItemId;

/// Returns `true` if `id` is a safe housing wall (`Main.wallHouse[id]`) in Terraria 1.4.5.0.
pub fn is_safe_wall(id: u16) -> bool {
    (1..=366).contains(&id)
        && !matches!(
            id,
            2 | 3 | 7..=9 | 13..=15 | 28 | 40 | 48..=59 | 61..=65
                | 69..=71 | 79..=81 | 83 | 86 | 87 | 94..=99 | 170 | 171
                | 178 | 180 | 185 | 187..=223 | 244 | 349 | 350
        )
}

/// Returns the canonical Terraria 1.4.5.0 wall name for `id`, if within `0..=366`.
#[inline]
pub fn wall_name(id: u16) -> Option<&'static str> {
    lookup_catalog_wall(id).map(|row| row.name)
}

/// Returns the primary `ItemId` dropped when hammering wall `id`, if any.
#[inline]
pub fn wall_drop_item(id: u16) -> Option<ItemId> {
    lookup_catalog_wall(id)
        .filter(|row| row.drop_item > 0)
        .map(|row| ItemId(i32::from(row.drop_item)))
}

/// Returns whether daylight passes through wall `id` (`Main.wallLight[id]`).
#[inline]
pub fn wall_allows_light(id: u16) -> bool {
    lookup_catalog_wall(id).is_some_and(|row| row.allows_light)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wall_catalog::{TERRARIA_WALL_CATALOG_LEN, WALL_CATALOG};

    #[test]
    fn natural_safe_and_echo_wall_variants_are_distinct_including_leaf_and_unbreakable_exceptions()
    {
        for (unsafe_id, safe_id) in [
            (2, 16),
            (3, 246),
            (7, 17),
            (8, 18),
            (9, 19),
            (14, 20),
            (15, 247),
            (63, 66),
            (64, 67),
            (65, 68),
            (178, 183),
            (180, 184),
            (187, 275),
            (216, 304),
            (244, 78),
            (349, 1),
        ] {
            assert!(!is_safe_wall(unsafe_id), "Unsafe wall {unsafe_id}");
            assert!(is_safe_wall(safe_id), "Safe wall {safe_id}");
        }
        // Natural occurrence and names alone do not determine wallHouse.
        for id in [60, 106, 107, 138, 245, 315, 347, 348, 351, 365, 366] {
            assert!(is_safe_wall(id));
        }
        for id in [0, 350, 367, u16::MAX] {
            assert!(!is_safe_wall(id));
        }
    }

    #[test]
    fn wall_catalog_covers_all_367_ids_and_helpers_resolve() {
        assert_eq!(WALL_CATALOG.len(), TERRARIA_WALL_CATALOG_LEN);
        assert_eq!(WALL_CATALOG.len(), 367);

        for id in 0u16..=366 {
            let row = lookup_catalog_wall(id)
                .unwrap_or_else(|| panic!("Missing WALL_CATALOG row for WallID {id}"));
            assert_eq!(row.id, id);
            assert!(!row.name.is_empty(), "Empty wall name for WallID {id}");
            assert_eq!(wall_name(id), Some(row.name));
        }
        assert!(lookup_catalog_wall(367).is_none());
        assert_eq!(wall_name(367), None);

        assert_eq!(wall_name(0), Some("None"));
        assert_eq!(wall_drop_item(0), None);
        assert!(wall_allows_light(0));

        assert_eq!(wall_name(1), Some("Stone"));
        assert_eq!(wall_drop_item(1), Some(ItemId(26)));
        assert!(!wall_allows_light(1));

        assert_eq!(wall_name(21), Some("Glass"));
        assert_eq!(wall_drop_item(21), Some(ItemId(392)));
        assert!(wall_allows_light(21));

        assert_eq!(wall_name(366), Some("Boulder Block Wall"));
        assert_eq!(wall_drop_item(366), Some(ItemId(6133)));
        assert!(is_safe_wall(366));
    }
}
