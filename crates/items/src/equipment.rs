//! Equipment slot classification shared by inventory input and the HUD.

use crate::inventory::{Inventory, SetBonus};
use crate::item::Item;
use terraria_core::prelude::ItemId;

pub fn armor_slot(id: ItemId) -> Option<usize> {
    match id.0 {
        88..=92
        | 102
        | 123
        | 151
        | 228
        | 231
        | 256
        | 371..=373
        | 376..=378
        | 400..=402
        | 553
        | 558
        | 559
        | 727
        | 730
        | 792
        | 924
        | 956
        | 1001..=1003
        | 1159
        | 1205..=1207
        | 1210..=1212
        | 1215..=1217
        | 1316
        | 1503
        | 1546..=1548
        | 1832
        | 2104
        | 2111
        | 2189
        | 2199
        | 2361
        | 2367
        | 2757
        | 2760
        | 2763
        | 3381
        | 4873 => Some(0),
        80..=83
        | 101
        | 124
        | 152
        | 229
        | 232
        | 257
        | 374
        | 379
        | 403
        | 551
        | 728
        | 731
        | 793
        | 925
        | 957
        | 1004
        | 1160
        | 1208
        | 1213
        | 1218
        | 1317
        | 1504
        | 1549
        | 1833
        | 2200
        | 2201
        | 2362
        | 2368
        | 2758
        | 2761
        | 2764
        | 3382 => Some(1),
        76..=79
        | 100
        | 125
        | 153
        | 230
        | 233
        | 258
        | 375
        | 380
        | 404
        | 552
        | 729
        | 732
        | 794
        | 926
        | 958
        | 1005
        | 1161
        | 1209
        | 1214
        | 1219
        | 1318
        | 1505
        | 1550
        | 1834
        | 2202
        | 2363
        | 2369
        | 2759
        | 2762
        | 2765
        | 3383 => Some(2),
        _ => u16::try_from(id.0)
            .ok()
            .and_then(crate::full_catalog::lookup_catalog_item)
            .and_then(|row| {
                if row.head_slot >= 0 {
                    Some(0)
                } else if row.body_slot >= 0 {
                    Some(1)
                } else if row.leg_slot >= 0 {
                    Some(2)
                } else {
                    None
                }
            }),
    }
}

/// Returns piece defense for an armor item, adding Ebonwood (`730..=732`) and
/// Shadewood (`924..=926`) vanilla stats (1 helmet, 2 breastplate, 1 greaves)
/// and delegating other pieces to `Inventory::get_piece_defense`.
pub fn piece_defense(id: ItemId) -> i32 {
    match id.0 {
        730 | 924 => 1, // Ebonwood / Shadewood Helmet
        731 | 925 => 2, // Ebonwood / Shadewood Breastplate
        732 | 926 => 1, // Ebonwood / Shadewood Greaves
        _ => Inventory::get_piece_defense(id),
    }
}

/// Returns the active set bonus and bonus defense for a 3-slot armor loadout,
/// including Ebonwood (`730..=732`) and Shadewood (`924..=926`) (`+1` defense).
pub fn set_bonus(armor: &[Item; 3]) -> Option<(SetBonus, i32)> {
    let [h, b, l] = [armor[0].id.0, armor[1].id.0, armor[2].id.0];
    if (h == 730 && b == 731 && l == 732) || (h == 924 && b == 925 && l == 926) {
        Some((SetBonus::Wood, 1))
    } else {
        let mut inv = Inventory::new();
        inv.armor = *armor;
        inv.set_bonus()
    }
}

/// Calculates total defense (`sum(piece_defense) + set_bonus`) for a 3-slot armor array.
pub fn total_defense(armor: &[Item; 3]) -> i32 {
    let base: i32 = armor.iter().map(|item| piece_defense(item.id)).sum();
    let bonus = set_bonus(armor).map_or(0, |(_, def)| def);
    base + bonus
}

pub fn is_accessory(id: ItemId) -> bool {
    matches!(
        id.0,
        18 | 49
            | 53
            | 54
            | 111
            | 128
            | 158
            | 187
            | 193
            | 211
            | 212
            | 216
            | 223
            | 268
            | 397
            | 405
            | 407
            | 486
            | 489..=493
            | 555
            | 748
            | 761
            | 785
            | 786
            | 821..=823
            | 863
            | 887
            | 898
            | 906..=908
            | 977
            | 984
            | 1132
            | 1158
            | 1162
            | 1165
            | 1290
            | 1515
            | 1578
            | 1613
            | 1797
            | 1830
            | 1862
            | 1866
            | 1871
            | 2280
            | 2609
            | 2770
            | 2998
            | 3090
            | 3097
            | 3110
            | 3212
            | 3213
            | 3223
            | 3224
            | 3333
            | 3360
            | 3468..=3471
            | 4038
            | 4823
            | 4954
            | 4978
            | 4989
            | 5000
            | 5010
            | 5098
            | 5100
            | 5107
            | 5113
    ) || u16::try_from(id.0)
        .ok()
        .and_then(crate::full_catalog::lookup_catalog_item)
        .is_some_and(crate::full_catalog::CatalogItemRow::accessory)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::ItemRegistry;

    #[test]
    fn ancient_and_modern_shadow_pieces_mix_without_losing_stats_or_equipment_slots() {
        let registry = ItemRegistry::new();
        for mask in 0..8 {
            let mut inv = Inventory::new();
            for (slot, modern) in [102, 101, 100].into_iter().enumerate() {
                let id = ItemId(if mask & (1 << slot) != 0 {
                    956 + slot as i32
                } else {
                    modern
                });
                assert_eq!(armor_slot(id), Some(slot));
                assert_eq!(registry.get(id).unwrap().max_stack, 1);
                inv.armor[slot] = Item::new(id, 1);
            }
            assert_eq!(inv.total_defense(), 19);
            assert_eq!(inv.set_bonus(), Some((SetBonus::Shadow, 0)));
            let mods = inv.get_equipment_stat_modifiers();
            assert_eq!(mods.all_crit_bonus, 15.0);
            assert_eq!(mods.acceleration_mult, 1.75);
            assert!((mods.movement_speed_mult - 1.15).abs() < 0.001);
            inv.vanity_armor = inv.armor;
            inv.armor.fill(Item::EMPTY);
            assert_eq!(inv.total_defense(), 0);
            assert_eq!(inv.set_bonus(), None);
            assert_eq!(inv.get_equipment_stat_modifiers().all_crit_bonus, 0.0);
        }
    }

    #[test]
    fn ebonwood_and_shadewood_armor_slots_defense_and_set_bonus() {
        let registry = ItemRegistry::new();
        for [h, b, l] in [[730, 731, 732], [924, 925, 926]] {
            let pieces = [ItemId(h), ItemId(b), ItemId(l)];
            for (slot, id) in pieces.into_iter().enumerate() {
                assert_eq!(armor_slot(id), Some(slot));
                assert_eq!(registry.get(id).unwrap().max_stack, 1);
            }
            assert_eq!(piece_defense(pieces[0]), 1);
            assert_eq!(piece_defense(pieces[1]), 2);
            assert_eq!(piece_defense(pieces[2]), 1);

            let full = [
                Item::new(pieces[0], 1),
                Item::new(pieces[1], 1),
                Item::new(pieces[2], 1),
            ];
            assert_eq!(set_bonus(&full), Some((SetBonus::Wood, 1)));
            assert_eq!(total_defense(&full), 5);
        }

        // Mixing Ebonwood and Shadewood pieces does not grant a set bonus.
        let mixed = [
            Item::new(ItemId(730), 1),
            Item::new(ItemId(925), 1),
            Item::new(ItemId(732), 1),
        ];
        assert_eq!(set_bonus(&mixed), None);
        assert_eq!(total_defense(&mixed), 4);
    }

    #[test]
    fn ninja_and_bee_armor_slots_and_accessory_parity() {
        assert_eq!(armor_slot(ItemId(256)), Some(0)); // Ninja Hood
        assert_eq!(armor_slot(ItemId(257)), Some(1)); // Ninja Shirt
        assert_eq!(armor_slot(ItemId(258)), Some(2)); // Ninja Pants

        assert_eq!(armor_slot(ItemId(2361)), Some(0)); // Bee Headgear
        assert_eq!(armor_slot(ItemId(2362)), Some(1)); // Bee Breastplate
        assert_eq!(armor_slot(ItemId(2363)), Some(2)); // Bee Greaves

        assert!(is_accessory(ItemId(555))); // Mana Flower
        assert!(is_accessory(ItemId(5107))); // Magiluminescence
        assert!(is_accessory(ItemId(1158))); // Pygmy Necklace
        assert!(!is_accessory(ItemId(256)));
    }

    #[test]
    fn molten_armor_slots_defense_and_emblems_accessories() {
        assert_eq!(armor_slot(ItemId(231)), Some(0)); // Molten Helmet
        assert_eq!(armor_slot(ItemId(232)), Some(1)); // Molten Breastplate
        assert_eq!(armor_slot(ItemId(233)), Some(2)); // Molten Greaves

        assert_eq!(piece_defense(ItemId(231)), 8);
        assert_eq!(piece_defense(ItemId(232)), 9);
        assert_eq!(piece_defense(ItemId(233)), 8);

        let molten = [
            Item::new(ItemId(231), 1),
            Item::new(ItemId(232), 1),
            Item::new(ItemId(233), 1),
        ];
        assert_eq!(set_bonus(&molten), Some((SetBonus::Molten, 0)));
        assert_eq!(total_defense(&molten), 25);

        assert!(is_accessory(ItemId(489))); // Warrior Emblem
        assert!(is_accessory(ItemId(490))); // Ranger Emblem
        assert!(is_accessory(ItemId(491))); // Sorcerer Emblem
        assert!(is_accessory(ItemId(2998))); // Summoner Emblem
    }
}
