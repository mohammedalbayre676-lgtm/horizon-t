//! Authentic Terraria 1.4.4 / 1.4.5 Shimmer transmutation and recipe decrafting.

use crate::recipe::Recipe;
use crate::registry::{
    RecipeRegistry, ADAMANTITE_FORGE_TILE, ANCIENT_MANIPULATOR_TILE, MYTHRIL_ANVIL_TILE,
};
use serde::{Deserialize, Serialize};
use terraria_core::prelude::ItemId;
use terraria_items::prelude::Item;

/// World progression gates affecting Shimmer transmutation and decrafting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ShimmerProgress {
    pub hardmode: bool,
    pub downed_skeletron: bool,
    pub downed_mech_boss_any: bool,
    pub downed_plantera: bool,
    pub downed_golem: bool,
    pub downed_moon_lord: bool,
}

impl ShimmerProgress {
    /// Convenience preset representing a post-Moon-Lord world with all gates unlocked.
    pub const fn post_moon_lord() -> Self {
        Self {
            hardmode: true,
            downed_skeletron: true,
            downed_mech_boss_any: true,
            downed_plantera: true,
            downed_golem: true,
            downed_moon_lord: true,
        }
    }
}

/// Stateless Terraria Shimmer transmutation and decrafting solver.
pub struct ShimmerTransmuter;

impl ShimmerTransmuter {
    /// Attempts to transmute or decraft `item` when submerged in Shimmer.
    ///
    /// Resolution order (matching vanilla Terraria):
    /// 1. Direct special transmutations (permanent upgrades, post-Moon-Lord upgrades,
    ///    Aether Torch, Wall of Flesh emblem cycle, Bottomless Water/Shimmer buckets).
    /// 2. General recipe decrafting (`item.stack / recipe.result.stack` full batches
    ///    returned as the recipe's ingredients), respecting progression locks.
    ///
    /// Returns `None` if `item` is empty, locked by progression, or neither transmutable
    /// nor decraftable.
    pub fn transmute(
        item: Item,
        progress: ShimmerProgress,
        recipes: &RecipeRegistry,
    ) -> Option<Vec<Item>> {
        if item.is_empty() {
            return None;
        }

        // 1. Special direct transmutations
        match item.id.0 {
            // Permanent player upgrades
            29 => return Some(vec![Item::new(ItemId(5337), item.stack)]), // Life Crystal -> Vital Crystal
            1291 => return Some(vec![Item::new(ItemId(5338), item.stack)]), // Life Fruit -> Aegis Fruit
            109 => return Some(vec![Item::new(ItemId(5339), item.stack)]), // Mana Crystal -> Arcane Crystal
            4414 => return Some(vec![Item::new(ItemId(5340), item.stack)]), // Pink Pearl -> Galaxy Pearl
            2895 | 3191 => return Some(vec![Item::new(ItemId(5341), item.stack)]), // Gold Worm -> Gummy Worm

            // Post-Moon-Lord special upgrades (locked before Moon Lord; never fall through to decraft)
            1326 => {
                // Rod of Discord -> Rod of Harmony
                return progress
                    .downed_moon_lord
                    .then(|| vec![Item::new(ItemId(5335), item.stack)]);
            }
            779 => {
                // Clentaminator -> Terraformer
                return progress
                    .downed_moon_lord
                    .then(|| vec![Item::new(ItemId(5134), item.stack)]);
            }
            3031 => {
                // Bottomless Water Bucket -> Bottomless Shimmer Bucket (post-Moon-Lord)
                return progress
                    .downed_moon_lord
                    .then(|| vec![Item::new(ItemId(5364), item.stack)]);
            }
            5364 => {
                // Bottomless Shimmer Bucket -> Bottomless Water Bucket
                return Some(vec![Item::new(ItemId(3031), item.stack)]);
            }

            // Torch -> Aether Torch
            8 => return Some(vec![Item::new(ItemId(5353), item.stack)]),

            // Wall of Flesh Emblem cycle: 490 -> 491 -> 489 -> 2998 -> 490
            490 => return Some(vec![Item::new(ItemId(491), item.stack)]),
            491 => return Some(vec![Item::new(ItemId(489), item.stack)]),
            489 => return Some(vec![Item::new(ItemId(2998), item.stack)]),
            2998 => return Some(vec![Item::new(ItemId(490), item.stack)]),

            // Zenith (4956) decrafts into its 10 constituent swords post-Moon-Lord in standard worlds
            4956 => {}

            _ => {
                // 2. All 311 official Terraria 1.4.5.0 `ItemID.Sets.ShimmerTransformToItem` transforms
                if let Ok(raw_id) = u16::try_from(item.id.0) {
                    if let Some((target_id, requires_moon_lord)) =
                        terraria_items::full_catalog::lookup_shimmer_transform(raw_id)
                    {
                        return (!requires_moon_lord || progress.downed_moon_lord).then(|| {
                            vec![Item::new(ItemId::new(i32::from(target_id)), item.stack)]
                        });
                    }
                }
            }
        }

        // 3. General Shimmer Decrafting via registered recipes
        let recipe = recipes.recipes.iter().find(|r| {
            r.result.id == item.id && r.result.stack > 0 && Self::decraft_allowed(r, progress)
        })?;

        let batches = item.stack / recipe.result.stack;
        if batches <= 0 {
            return None;
        }

        let ingredients = recipe
            .ingredients
            .iter()
            .filter(|ing| !ing.is_empty())
            .map(|ing| Item::new(ing.id, ing.stack.saturating_mul(batches)))
            .collect::<Vec<_>>();

        if ingredients.is_empty() {
            None
        } else {
            Some(ingredients)
        }
    }

    /// Direct lookup into all 311 official Terraria 1.4.5.0 `ShimmerTransformToItem` entries,
    /// respecting the post-Moon-Lord gate when flagged.
    pub fn catalog_transform(item: Item, progress: ShimmerProgress) -> Option<Item> {
        if item.is_empty() {
            return None;
        }
        let raw_id = u16::try_from(item.id.0).ok()?;
        let (target_id, requires_moon_lord) =
            terraria_items::full_catalog::lookup_shimmer_transform(raw_id)?;
        (!requires_moon_lord || progress.downed_moon_lord)
            .then(|| Item::new(ItemId::new(i32::from(target_id)), item.stack))
    }

    fn is_reverse_wall_or_platform_recipe(recipe: &Recipe) -> bool {
        if recipe.result.stack != 1 || recipe.ingredients.len() != 1 {
            return false;
        }
        let ing = recipe.ingredients[0];
        let Ok(ing_raw) = u16::try_from(ing.id.0) else {
            return false;
        };
        let Some(row) = terraria_items::full_catalog::lookup_catalog_item(ing_raw) else {
            return false;
        };
        (ing.stack == 4 && row.create_wall > 0) || (ing.stack == 2 && row.create_tile == 19)
    }

    fn decraft_allowed(recipe: &Recipe, progress: ShimmerProgress) -> bool {
        if Self::is_reverse_wall_or_platform_recipe(recipe) {
            return false;
        }
        let uses_lunar_material = recipe.required_tile == Some(ANCIENT_MANIPULATOR_TILE)
            || recipe
                .ingredients
                .iter()
                .any(|ing| matches!(ing.id.0, 3063 | 3065 | 3456..=3460 | 3467));
        if uses_lunar_material && !progress.downed_moon_lord {
            return false;
        }

        let uses_hardmode_station = matches!(
            recipe.required_tile,
            Some(MYTHRIL_ANVIL_TILE) | Some(ADAMANTITE_FORGE_TILE)
        );
        if uses_hardmode_station && !progress.hardmode {
            return false;
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_shimmer_transmutations_and_post_moon_lord_gates() {
        let recipes = RecipeRegistry::new();
        let pre_hm = ShimmerProgress::default();
        let post_ml = ShimmerProgress::post_moon_lord();

        // Permanent upgrades work at any progression
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(29), 2), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5337), 2)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(1291), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5338), 1)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(109), 3), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5339), 3)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(4414), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5340), 1)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(2895), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5341), 1)])
        );

        // Torch -> Aether Torch
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(8), 15), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5353), 15)])
        );

        // Post-Moon-Lord upgrades locked before Moon Lord, unlocked after
        for (src, dst) in [(1326, 5335), (779, 5134), (3031, 5364)] {
            assert_eq!(
                ShimmerTransmuter::transmute(Item::new(ItemId(src), 1), pre_hm, &recipes),
                None,
                "Item {src} must be locked pre-Moon-Lord"
            );
            assert_eq!(
                ShimmerTransmuter::transmute(Item::new(ItemId(src), 1), post_ml, &recipes),
                Some(vec![Item::new(ItemId(dst), 1)])
            );
        }
        // Bottomless Shimmer Bucket cycles back to Bottomless Water Bucket
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(5364), 1), post_ml, &recipes),
            Some(vec![Item::new(ItemId(3031), 1)])
        );

        // Wall of Flesh Emblem 4-cycle: 490 -> 491 -> 489 -> 2998 -> 490
        let mut cur = Item::new(ItemId(490), 1);
        for expected in [491, 489, 2998, 490] {
            let next = ShimmerTransmuter::transmute(cur, pre_hm, &recipes).unwrap();
            assert_eq!(next, vec![Item::new(ItemId(expected), 1)]);
            cur = next[0];
        }
    }

    #[test]
    fn shimmer_decrafts_full_batches_and_respects_progression() {
        let recipes = RecipeRegistry::new();
        let pre_hm = ShimmerProgress::default();
        let post_ml = ShimmerProgress::post_moon_lord();

        // Wooden Sword (24): 7 Wood -> decrafts 2 swords into 14 Wood
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(24), 2), pre_hm, &recipes),
            Some(vec![Item::new(ItemId::WOOD, 14)])
        );

        // Wood Platform (94): 1 Wood -> 2 Platforms.
        // 1 platform -> 0 batches -> None; 5 platforms -> 2 batches -> 2 Wood.
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(94), 1), pre_hm, &recipes),
            None
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(94), 5), pre_hm, &recipes),
            Some(vec![Item::new(ItemId::WOOD, 2)])
        );

        // Night's Edge (273) decrafts back into its 4 constituent swords in Pre-Hardmode
        let ne_parts = ShimmerTransmuter::transmute(Item::new(ItemId(273), 1), pre_hm, &recipes)
            .expect("Night's Edge must decraft");
        assert_eq!(ne_parts.len(), 4);
        assert!(ne_parts.contains(&Item::new(ItemId(155), 1)));
        assert!(ne_parts.contains(&Item::new(ItemId(190), 1)));
        assert!(ne_parts.contains(&Item::new(ItemId(121), 1)));

        // Zenith (4956) is locked before Moon Lord, decrafts into all 10 swords post-Moon-Lord
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(4956), 1), pre_hm, &recipes),
            None
        );
        let zenith_parts =
            ShimmerTransmuter::transmute(Item::new(ItemId(4956), 1), post_ml, &recipes)
                .expect("Zenith must decraft post-Moon-Lord");
        assert_eq!(zenith_parts.len(), 10);
        assert!(zenith_parts.contains(&Item::new(ItemId(757), 1)));
        assert!(zenith_parts.contains(&Item::new(ItemId(3507), 1)));

        // Uncraftable raw items (e.g. Dirt Block) return None
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId::DIRT_BLOCK, 99), post_ml, &recipes),
            None
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::EMPTY, post_ml, &recipes),
            None
        );
    }

    #[test]
    fn shimmer_decrafts_catalog_derived_recipes_and_respects_batches_and_gates() {
        let recipes = RecipeRegistry::new();
        let pre_hm = ShimmerProgress::default();
        let post_ml = ShimmerProgress::post_moon_lord();

        // Rope Coil (985): 10 Rope (965) -> 2 Rope Coils decraft to 20 Rope
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(985), 2), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(965), 20)])
        );

        // Throne (355): 20 Silk (225) + 30 Gold Bar (19)
        let throne_parts =
            ShimmerTransmuter::transmute(Item::new(ItemId(355), 1), pre_hm, &recipes)
                .expect("Throne catalog recipe must decraft in Shimmer");
        assert_eq!(throne_parts.len(), 2);
        assert!(throne_parts.contains(&Item::new(ItemId(225), 20)));
        assert!(throne_parts.contains(&Item::new(ItemId(19), 30)));

        // Silver Bullet (278 x70): <70 returns None; 140 returns 2 full batches
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(278), 69), pre_hm, &recipes),
            None
        );
        let bullet_parts =
            ShimmerTransmuter::transmute(Item::new(ItemId(278), 140), pre_hm, &recipes)
                .expect("140 Silver Bullets must decraft into 2 batches");
        assert!(bullet_parts.contains(&Item::new(ItemId(97), 140)));
        assert!(bullet_parts.contains(&Item::new(ItemId(21), 2)));

        // Lunar Hook (3572): catalog recipe using all 4 Celestial Fragments -> locked pre-Moon-Lord
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(3572), 1), pre_hm, &recipes),
            None
        );
        let lunar_hook_parts =
            ShimmerTransmuter::transmute(Item::new(ItemId(3572), 1), post_ml, &recipes)
                .expect("Lunar Hook must decraft post-Moon-Lord");
        assert_eq!(lunar_hook_parts.len(), 4);
        for frag in [3456, 3457, 3458, 3459] {
            assert!(lunar_hook_parts.contains(&Item::new(ItemId(frag), 6)));
        }
    }

    #[test]
    fn all_311_official_catalog_shimmer_transforms_resolve_and_chain() {
        use terraria_items::full_catalog::{lookup_shimmer_transform, ITEM_CATALOG};

        let recipes = RecipeRegistry::new();
        let pre_hm = ShimmerProgress::default();
        let post_ml = ShimmerProgress::post_moon_lord();

        let shimmer_rows: Vec<_> = ITEM_CATALOG
            .iter()
            .filter(|row| row.shimmer_to > 0)
            .collect();
        assert_eq!(shimmer_rows.len(), 311);

        // Verify every single one of the 311 catalog Shimmer entries resolves post-Moon-Lord
        for row in &shimmer_rows {
            let expected_target = ItemId::new(i32::from(row.shimmer_to));
            let direct = ShimmerTransmuter::catalog_transform(
                Item::new(ItemId::new(i32::from(row.id)), 3),
                post_ml,
            );
            assert_eq!(
                direct,
                Some(Item::new(expected_target, 3)),
                "Catalog shimmer transform failed for {} ({})",
                row.id,
                row.name
            );
            if row.shimmer_post_moonlord() {
                assert_eq!(
                    ShimmerTransmuter::catalog_transform(
                        Item::new(ItemId::new(i32::from(row.id)), 1),
                        pre_hm
                    ),
                    None,
                    "Post-Moon-Lord shimmer item {} must be gated pre-Moon-Lord",
                    row.id
                );
            }
        }

        // Gem downgrade chain through ShimmerTransmuter::transmute:
        // Diamond (182) -> Ruby (178) -> Emerald (179) -> Sapphire (177) -> Topaz (180) -> Amethyst (181) -> Clay (133) -> Stone (3) -> Dirt (2)
        let mut cur = Item::new(ItemId(182), 5);
        for next_id in [178, 179, 177, 180, 181, 133, 3, 2] {
            let out = ShimmerTransmuter::transmute(cur, pre_hm, &recipes)
                .expect("Gem/block shimmer downgrade chain must succeed");
            assert_eq!(out, vec![Item::new(ItemId(next_id), 5)]);
            cur = out[0];
        }
        // Dirt Block (2) terminates cleanly (never decrafts into Dirt Wall)
        assert_eq!(ShimmerTransmuter::transmute(cur, pre_hm, &recipes), None);

        // Jungle -> Ancient Cobalt, Mushroom <-> Jungle Seeds, Dungeon/Hellstone Bricks, Mining Shirt <-> Pants
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(228), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(960), 1)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(194), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(195), 1)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(195), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(194), 1)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(134), 10), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5417), 10)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(214), 10), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5435), 10)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(410), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(411), 1)])
        );
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(411), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(410), 1)])
        );
        assert_eq!(lookup_shimmer_transform(532), Some((5355, false))); // Star Cloak -> Shimmer Cloak
        assert_eq!(
            ShimmerTransmuter::transmute(Item::new(ItemId(532), 1), pre_hm, &recipes),
            Some(vec![Item::new(ItemId(5355), 1)])
        );
    }
}
