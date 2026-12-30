//! Complete Terraria 1.4.5.0 ammo compatibility resolver and inventory search.
//!
//! Maps every canonical `AmmoID` weapon ammo class (`use_ammo`) and compatible inventory ammo
//! item (`ammo_item_id`) to its authentic projectile ID and bonus damage, launch speed, and
//! knockback modifiers, matching Terraria 1.4.5.0 item and projectile catalogs.

use terraria_items::prelude::Inventory;

/// Canonical Terraria `AmmoID.Gel` (`ItemID 23`) — Flamethrower / Elf Melter.
pub const AMMO_GEL: u16 = 23;
/// Canonical Terraria `AmmoID.Arrow` (`ItemID 40`) — Bows & Repeaters.
pub const AMMO_ARROW: u16 = 40;
/// Canonical Terraria `AmmoID.Sand` (`42`) — Sandgun.
pub const AMMO_SAND: u16 = 42;
/// Canonical Terraria `AmmoID.Coin` (`ItemID 71`) — Coin Gun.
pub const AMMO_COIN: u16 = 71;
/// Canonical Terraria `AmmoID.FallenStar` (`ItemID 75`) — Star Cannon / Super Star Shooter.
pub const AMMO_FALLEN_STAR: u16 = 75;
/// Canonical Terraria `AmmoID.Bullet` (`ItemID 97`) — Guns & Rifles.
pub const AMMO_BULLET: u16 = 97;
/// Canonical Terraria `AmmoID.Dart` (`ItemID 283`) — Blowpipe, Blowgun, Dart Pistol, Dart Rifle.
pub const AMMO_DART: u16 = 283;
/// Canonical Terraria `AmmoID.Ale` (`ItemID 353`) — Ale Throwing Glove.
pub const AMMO_ALE: u16 = 353;
/// Canonical Terraria `AmmoID.Rocket` (`ItemID 771`) — Rocket / Grenade / Mine / Celebration Launchers.
pub const AMMO_ROCKET: u16 = 771;
/// Canonical Terraria `AmmoID.Solution` (`ItemID 780`) — Clentaminator & Terraformer.
pub const AMMO_SOLUTION: u16 = 780;
/// Canonical Terraria `AmmoID.Flare` (`ItemID 931`) — Flare Gun.
pub const AMMO_FLARE: u16 = 931;
/// Canonical Terraria `AmmoID.Snowball` (`ItemID 949`) — Snowball Cannon.
pub const AMMO_SNOWBALL: u16 = 949;
/// Canonical Terraria `AmmoID.StyngerBolt` (`ItemID 1261`) — Stynger.
pub const AMMO_STYNGER_BOLT: u16 = 1261;
/// Canonical Terraria `AmmoID.CandyCorn` (`ItemID 1783`) — Candy Corn Rifle.
pub const AMMO_CANDY_CORN: u16 = 1783;
/// Canonical Terraria `AmmoID.JackOLantern` (`ItemID 1785`) — Jack 'O Lantern Launcher.
pub const AMMO_JACK_O_LANTERN: u16 = 1785;
/// Canonical Terraria `AmmoID.Stake` (`ItemID 1836`) — Stake Launcher.
pub const AMMO_STAKE: u16 = 1836;
/// Canonical Terraria `AmmoID.NailFriendly` (`ItemID 3108`) — Nail Gun.
pub const AMMO_NAIL: u16 = 3108;

/// Resolved projectile and weapon stat bonuses produced by a compatible ammo item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAmmo {
    /// Canonical `ItemID` of the matched ammo stack in inventory.
    pub ammo_item_id: u16,
    /// Canonical `ProjectileID` launched when firing this ammo.
    pub projectile_id: i16,
    /// Flat bonus damage contributed by the ammo item.
    pub bonus_damage: i32,
    /// Additional launch speed (pixels/tick) contributed by the ammo item.
    pub bonus_speed: f32,
    /// Additional knockback contributed by the ammo item.
    pub knockback_bonus: f32,
}

impl ResolvedAmmo {
    #[inline]
    const fn new(
        ammo_item_id: u16,
        projectile_id: i16,
        bonus_damage: i32,
        bonus_speed: f32,
        knockback_bonus: f32,
    ) -> Self {
        Self {
            ammo_item_id,
            projectile_id,
            bonus_damage,
            bonus_speed,
            knockback_bonus,
        }
    }

    /// Returns `true` for infinite ammo containers (`Endless Quiver 3103`, `Endless Musket Pouch 3104`)
    /// that must not be consumed on fire.
    #[inline]
    pub const fn is_endless(&self) -> bool {
        matches!(self.ammo_item_id, 3103 | 3104)
    }
}

/// Resolves an ammo item (`ammo_item_id`) against a weapon's required Terraria `AmmoID`
/// class (`use_ammo`), returning its launched projectile and combat bonuses if compatible.
///
/// Covers all canonical Terraria 1.4.5.0 ammo families:
/// - **Arrows (`40`)**: Wooden, Flaming, Unholy, Jester's, Hellfire, Holy, Cursed, Frostburn,
///   Chlorophyte, Ichor, Venom, Bone, Endless Quiver, Luminite, and Shimmer Arrows.
/// - **Bullets (`97`)**: Musket Ball, Meteor Shot, Silver, Tungsten, Crystal, Cursed, Chlorophyte,
///   High Velocity, Ichor, Venom, Party, Nano, Exploding, Golden, Endless Musket Pouch, and Luminite.
/// - **Rockets (`771`)**: Rocket I–IV, Cluster I–II, Wet/Lava/Honey/Dry Rockets, and Mini Nuke I–II.
/// - **Darts (`283`)**: Seed, Poison, Crystal, Cursed, and Ichor Darts.
/// - **Special classes**: Gel (`23`), Fallen Star (`75`), Coins (`71`), Flares (`931`),
///   Solutions (`780`), Snowball (`949`), Sand (`42`), Candy Corn (`1783`), Stake (`1836`),
///   Nail (`3108`), Stynger Bolt (`1261`), Explosive Jack 'O Lantern (`1785`), and Ale (`353`).
pub fn resolve_ammo_projectile(use_ammo: u16, ammo_item_id: u16) -> Option<ResolvedAmmo> {
    let r = |proj, dmg, spd, kb| Some(ResolvedAmmo::new(ammo_item_id, proj, dmg, spd, kb));
    match use_ammo {
        // Arrows (AmmoID.Arrow = 40)
        AMMO_ARROW => match ammo_item_id {
            40 => r(1, 5, 3.0, 2.0),       // Wooden Arrow -> Wooden Arrow Friendly (1)
            41 => r(2, 7, 3.5, 2.0),       // Flaming Arrow -> Fire Arrow (2)
            47 => r(4, 12, 3.4, 3.0),      // Unholy Arrow -> Unholy Arrow (4)
            51 => r(5, 10, 0.5, 4.0),      // Jester's Arrow -> Jesters Arrow (5)
            265 => r(41, 13, 6.5, 8.0),    // Hellfire Arrow -> Hellfire Arrow (41)
            516 => r(91, 13, 3.5, 2.0),    // Holy Arrow -> Holy Arrow (91)
            545 => r(103, 17, 4.0, 3.0),   // Cursed Arrow -> Cursed Arrow (103)
            988 => r(172, 7, 3.75, 2.2),   // Frostburn Arrow -> Frostburn Arrow (172)
            1235 => r(225, 16, 4.5, 3.5),  // Chlorophyte Arrow -> Chlorophyte Arrow (225)
            1334 => r(278, 16, 4.25, 3.0), // Ichor Arrow -> Ichor Arrow (278)
            1341 => r(282, 19, 4.3, 4.2),  // Venom Arrow -> Venom Arrow (282)
            3003 => r(474, 8, 3.5, 2.5),   // Bone Arrow -> Bone Arrow From Merchant (474)
            3103 => r(1, 5, 3.0, 2.0),     // Endless Quiver -> Wooden Arrow Friendly (1)
            3568 => r(639, 15, 3.0, 3.5),  // Luminite Arrow -> Moonlord Arrow (639)
            5348 => r(1006, 12, 3.0, 2.0), // Shimmer Arrow -> Shimmer Arrow (1006)
            _ => None,
        },

        // Bullets (AmmoID.Bullet = 97)
        AMMO_BULLET => match ammo_item_id {
            97 => r(14, 7, 4.0, 2.0),      // Musket Ball -> Bullet (14)
            234 => r(36, 8, 3.0, 1.0),     // Meteor Shot -> Meteor Shot (36)
            278 => r(981, 9, 4.5, 3.0),    // Silver Bullet -> Silver Bullet (981)
            4915 => r(14, 9, 4.5, 4.0),    // Tungsten Bullet -> Bullet (14)
            515 => r(89, 9, 5.0, 1.0),     // Crystal Bullet -> Crystal Bullet (89)
            546 => r(104, 12, 5.0, 4.0),   // Cursed Bullet -> Cursed Bullet (104)
            1179 => r(207, 9, 5.0, 4.5),   // Chlorophyte Bullet -> Chlorophyte Bullet (207)
            1302 => r(242, 11, 4.0, 4.0),  // High Velocity Bullet -> Bullet High Velocity (242)
            1335 => r(279, 13, 5.25, 4.0), // Ichor Bullet -> Ichor Bullet (279)
            1342 => r(283, 15, 5.3, 4.1),  // Venom Bullet -> Venom Bullet (283)
            1349 => r(284, 10, 5.1, 5.0),  // Party Bullet -> Party Bullet (284)
            1350 => r(285, 15, 4.6, 3.6),  // Nano Bullet -> Nano Bullet (285)
            1351 => r(286, 10, 4.7, 6.6),  // Exploding Bullet -> Explosive Bullet (286)
            1352 => r(287, 10, 4.6, 3.6),  // Golden Bullet -> Golden Bullet (287)
            3104 => r(14, 7, 4.0, 2.0),    // Endless Musket Pouch -> Bullet (14)
            3567 => r(638, 20, 2.0, 3.0),  // Luminite Bullet -> Moonlord Bullet (638)
            _ => None,
        },

        // Rockets (AmmoID.Rocket = 771)
        AMMO_ROCKET => match ammo_item_id {
            771 => r(134, 40, 0.0, 4.0),  // Rocket I
            772 => r(137, 40, 0.0, 4.0),  // Rocket II
            773 => r(140, 65, 0.0, 6.0),  // Rocket III
            774 => r(143, 65, 0.0, 6.0),  // Rocket IV
            4445 => r(776, 50, 0.0, 4.0), // Cluster Rocket I
            4446 => r(780, 50, 0.0, 4.0), // Cluster Rocket II
            4447 => r(784, 40, 0.0, 4.0), // Wet Rocket
            4448 => r(787, 40, 0.0, 4.0), // Lava Rocket
            4449 => r(790, 40, 0.0, 4.0), // Honey Rocket
            4457 => r(793, 75, 0.0, 4.0), // Mini Nuke I
            4458 => r(796, 75, 0.0, 4.0), // Mini Nuke II
            4459 => r(799, 40, 0.0, 4.0), // Dry Rocket
            _ => None,
        },

        // Darts (AmmoID.Dart = 283)
        AMMO_DART => match ammo_item_id {
            283 => r(51, 4, 0.0, 0.0),    // Seed
            1310 => r(267, 10, 2.0, 2.0), // Poison Dart
            3009 => r(477, 14, 1.0, 3.5), // Crystal Dart
            3010 => r(478, 9, 3.0, 2.2),  // Cursed Dart
            3011 => r(479, 7, 3.0, 2.5),  // Ichor Dart
            _ => None,
        },

        // Gel (AmmoID.Gel = 23) — Flamethrower / Elf Melter
        AMMO_GEL => match ammo_item_id {
            23 => r(85, 0, 0.0, 0.0), // Gel -> Flames (85)
            _ => None,
        },

        // Fallen Star (AmmoID.FallenStar = 75) — Star Cannon / Super Star Shooter
        AMMO_FALLEN_STAR => match ammo_item_id {
            75 => r(12, 0, 0.0, 0.0), // Fallen Star -> Falling Star (12)
            _ => None,
        },

        // Coins (AmmoID.Coin = 71) — Coin Gun
        AMMO_COIN => match ammo_item_id {
            71 => r(158, 25, 1.0, 0.0),  // Copper Coin
            72 => r(159, 50, 2.0, 0.0),  // Silver Coin
            73 => r(160, 100, 3.0, 0.0), // Gold Coin
            74 => r(161, 200, 4.0, 0.0), // Platinum Coin
            _ => None,
        },

        // Flares (AmmoID.Flare = 931) — Flare Gun
        AMMO_FLARE => match ammo_item_id {
            931 => r(163, 1, 6.0, 1.5),   // Flare
            1614 => r(310, 1, 6.0, 1.5),  // Blue Flare
            5377 => r(1008, 1, 6.0, 1.5), // Spelunker Flare
            5378 => r(1009, 1, 6.0, 1.5), // Cursed Flare
            5379 => r(1010, 1, 6.0, 1.5), // Rainbow Flare
            5380 => r(1011, 1, 6.0, 1.5), // Shimmer Flare
            _ => None,
        },

        // Solutions (AmmoID.Solution = 780) — Clentaminator & Terraformer
        AMMO_SOLUTION => match ammo_item_id {
            780 => r(145, 0, 0.0, 0.0),   // Green Solution -> Pure Spray (145)
            781 => r(146, 0, 0.0, 0.0),   // Blue Solution -> Hallow Spray (146)
            782 => r(147, 0, 0.0, 0.0),   // Purple Solution -> Corrupt Spray (147)
            783 => r(148, 0, 0.0, 0.0),   // Dark Blue Solution -> Mushroom Spray (148)
            784 => r(149, 0, 0.0, 0.0),   // Red Solution -> Crimson Spray (149)
            5392 => r(1015, 0, 0.0, 0.0), // Sand Solution -> Sand Spray (1015)
            5393 => r(1016, 0, 0.0, 0.0), // Snow Solution -> Snow Spray (1016)
            5394 => r(1017, 0, 0.0, 0.0), // Dirt Solution -> Dirt Spray (1017)
            _ => None,
        },

        // Snowball (AmmoID.Snowball = 949) — Snowball Cannon
        AMMO_SNOWBALL => match ammo_item_id {
            949 => r(166, 8, 7.0, 5.75), // Snowball -> Snow Ball Friendly (166)
            _ => None,
        },

        // Sand (AmmoID.Sand = 42) — Sandgun
        AMMO_SAND => match ammo_item_id {
            169 => r(42, 0, 0.0, 0.0),   // Sand Block -> Sand Ball Gun (42)
            370 => r(65, 0, 0.0, 0.0),   // Ebonsand Block -> Ebonsand Ball Gun (65)
            408 => r(68, 0, 0.0, 0.0),   // Pearlsand Block -> Pearl Sand Ball Gun (68)
            1246 => r(354, 0, 0.0, 0.0), // Crimsand Block -> Crimsand Ball Gun (354)
            _ => None,
        },

        // Candy Corn (AmmoID.CandyCorn = 1783) — Candy Corn Rifle
        AMMO_CANDY_CORN => match ammo_item_id {
            1783 => r(311, 9, 4.0, 1.5), // Candy Corn -> Candy Corn (311)
            _ => None,
        },

        // Stake (AmmoID.Stake = 1836) — Stake Launcher
        AMMO_STAKE => match ammo_item_id {
            1836 => r(323, 25, 3.0, 4.5), // Stake -> Stake (323)
            _ => None,
        },

        // Nail (AmmoID.NailFriendly = 3108) — Nail Gun
        AMMO_NAIL => match ammo_item_id {
            3108 => r(514, 30, 6.0, 3.0), // Nail -> Nail Friendly (514)
            _ => None,
        },

        // Stynger Bolt (AmmoID.StyngerBolt = 1261) — Stynger
        AMMO_STYNGER_BOLT => match ammo_item_id {
            1261 => r(246, 17, 2.0, 1.0), // Stynger Bolt -> Stynger (246)
            _ => None,
        },

        // Explosive Jack 'O Lantern (AmmoID.JackOLantern = 1785) — Jack 'O Lantern Launcher
        AMMO_JACK_O_LANTERN => match ammo_item_id {
            1785 => r(312, 60, 4.0, 3.0), // Explosive Jack 'O Lantern -> Jack O Lantern (312)
            _ => None,
        },

        // Ale (AmmoID.Ale = 353) — Ale Throwing Glove
        AMMO_ALE => match ammo_item_id {
            353 => r(669, 0, 0.0, 0.0), // Ale -> Ale (669)
            _ => None,
        },

        _ => None,
    }
}

/// Searches `inv` for the first non-empty slot matching `use_ammo` using Terraria's exact
/// inventory slot priority:
/// 1. Dedicated Ammo slots `54..=57` (`inv.ammo[0..4]`)
/// 2. Main inventory slots `0..=49` (`inv.slots[0..50]`)
/// 3. Coin slots `50..=53` (`inv.coins[0..4]`, used by Coin Gun when no coins are in ammo/pack)
///
/// Returns `(flat_slot_index, ResolvedAmmo)` where `flat_slot_index` follows Terraria's
/// `Player.inventory[0..58]` indexing (`0..=49` pack, `50..=53` coins, `54..=57` ammo).
pub fn find_matching_ammo_slot(inv: &Inventory, use_ammo: u16) -> Option<(usize, ResolvedAmmo)> {
    if use_ammo == 0 {
        return None;
    }

    // 1. Check Terraria's 4 Ammo slots first (indices 54..=57)
    for (idx, item) in inv.ammo.iter().enumerate() {
        if item.is_empty() {
            continue;
        }
        if let Ok(ammo_id) = u16::try_from(item.id.0) {
            if let Some(resolved) = resolve_ammo_projectile(use_ammo, ammo_id) {
                return Some((54 + idx, resolved));
            }
        }
    }

    // 2. Check main inventory slots (indices 0..=49)
    for (idx, item) in inv.slots.iter().enumerate() {
        if item.is_empty() {
            continue;
        }
        if let Ok(ammo_id) = u16::try_from(item.id.0) {
            if let Some(resolved) = resolve_ammo_projectile(use_ammo, ammo_id) {
                return Some((idx, resolved));
            }
        }
    }

    // 3. Check coin slots (indices 50..=53) so Coin Gun draws from the coin pouch if needed
    for (idx, item) in inv.coins.iter().enumerate() {
        if item.is_empty() {
            continue;
        }
        if let Ok(ammo_id) = u16::try_from(item.id.0) {
            if let Some(resolved) = resolve_ammo_projectile(use_ammo, ammo_id) {
                return Some((50 + idx, resolved));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projectile_catalog::lookup_catalog_projectile;
    use terraria_core::prelude::ItemId;
    use terraria_items::full_catalog::lookup_catalog_item;
    use terraria_items::prelude::Item;

    #[test]
    fn resolves_all_canonical_arrows_and_rejects_mismatched_classes() {
        let cases: &[(u16, i16)] = &[
            (40, 1),      // Wooden Arrow
            (41, 2),      // Flaming Arrow
            (47, 4),      // Unholy Arrow
            (51, 5),      // Jester's Arrow
            (265, 41),    // Hellfire Arrow
            (516, 91),    // Holy Arrow
            (545, 103),   // Cursed Arrow
            (988, 172),   // Frostburn Arrow
            (1235, 225),  // Chlorophyte Arrow
            (1334, 278),  // Ichor Arrow
            (1341, 282),  // Venom Arrow
            (3003, 474),  // Bone Arrow
            (3103, 1),    // Endless Quiver
            (3568, 639),  // Luminite Arrow
            (5348, 1006), // Shimmer Arrow
        ];
        for &(item_id, expected_proj) in cases {
            let resolved = resolve_ammo_projectile(AMMO_ARROW, item_id)
                .unwrap_or_else(|| panic!("Arrow item {item_id} must resolve"));
            assert_eq!(resolved.ammo_item_id, item_id);
            assert_eq!(resolved.projectile_id, expected_proj);
            assert!(resolved.bonus_damage > 0);
            assert!(lookup_catalog_item(item_id).is_some());
            assert!(lookup_catalog_projectile(expected_proj as u16).is_some());
        }
        assert!(resolve_ammo_projectile(AMMO_ARROW, 3103)
            .unwrap()
            .is_endless());
        assert!(!resolve_ammo_projectile(AMMO_ARROW, 40)
            .unwrap()
            .is_endless());
        assert!(resolve_ammo_projectile(AMMO_ARROW, 97).is_none());
        assert!(resolve_ammo_projectile(AMMO_ARROW, 771).is_none());
    }

    #[test]
    fn resolves_all_canonical_bullets() {
        let cases: &[(u16, i16)] = &[
            (97, 14),    // Musket Ball
            (234, 36),   // Meteor Shot
            (278, 981),  // Silver Bullet
            (4915, 14),  // Tungsten Bullet
            (515, 89),   // Crystal Bullet
            (546, 104),  // Cursed Bullet
            (1179, 207), // Chlorophyte Bullet
            (1302, 242), // High Velocity Bullet
            (1335, 279), // Ichor Bullet
            (1342, 283), // Venom Bullet
            (1349, 284), // Party Bullet
            (1350, 285), // Nano Bullet
            (1351, 286), // Exploding Bullet
            (1352, 287), // Golden Bullet
            (3104, 14),  // Endless Musket Pouch
            (3567, 638), // Luminite Bullet
        ];
        for &(item_id, expected_proj) in cases {
            let resolved = resolve_ammo_projectile(AMMO_BULLET, item_id)
                .unwrap_or_else(|| panic!("Bullet item {item_id} must resolve"));
            assert_eq!(resolved.projectile_id, expected_proj);
            assert!(resolved.bonus_damage > 0);
            assert!(lookup_catalog_item(item_id).is_some());
            assert!(lookup_catalog_projectile(expected_proj as u16).is_some());
        }
        assert!(resolve_ammo_projectile(AMMO_BULLET, 3104)
            .unwrap()
            .is_endless());
        assert!(resolve_ammo_projectile(AMMO_BULLET, 40).is_none());
    }

    #[test]
    fn resolves_rockets_darts_and_all_special_ammo_classes() {
        // Rockets
        for (item_id, proj_id) in [
            (771, 134),
            (772, 137),
            (773, 140),
            (774, 143),
            (4445, 776),
            (4446, 780),
            (4447, 784),
            (4448, 787),
            (4449, 790),
            (4457, 793),
            (4458, 796),
            (4459, 799),
        ] {
            let res = resolve_ammo_projectile(AMMO_ROCKET, item_id).unwrap();
            assert_eq!(res.projectile_id, proj_id);
            assert!(lookup_catalog_projectile(proj_id as u16).is_some());
        }

        // Darts
        for (item_id, proj_id) in [
            (283, 51),
            (1310, 267),
            (3009, 477),
            (3010, 478),
            (3011, 479),
        ] {
            let res = resolve_ammo_projectile(AMMO_DART, item_id).unwrap();
            assert_eq!(res.projectile_id, proj_id);
            assert!(lookup_catalog_projectile(proj_id as u16).is_some());
        }

        // Gel, Fallen Star, Coins
        assert_eq!(
            resolve_ammo_projectile(AMMO_GEL, 23).unwrap().projectile_id,
            85
        );
        assert_eq!(
            resolve_ammo_projectile(AMMO_FALLEN_STAR, 75)
                .unwrap()
                .projectile_id,
            12
        );
        for (coin_id, proj_id, dmg) in
            [(71, 158, 25), (72, 159, 50), (73, 160, 100), (74, 161, 200)]
        {
            let res = resolve_ammo_projectile(AMMO_COIN, coin_id).unwrap();
            assert_eq!(res.projectile_id, proj_id);
            assert_eq!(res.bonus_damage, dmg);
        }

        // Flares
        for (item_id, proj_id) in [
            (931, 163),
            (1614, 310),
            (5377, 1008),
            (5378, 1009),
            (5379, 1010),
            (5380, 1011),
        ] {
            assert_eq!(
                resolve_ammo_projectile(AMMO_FLARE, item_id)
                    .unwrap()
                    .projectile_id,
                proj_id
            );
        }

        // Solutions (Clentaminator / Terraformer)
        for (item_id, proj_id) in [
            (780, 145),
            (781, 146),
            (782, 147),
            (783, 148),
            (784, 149),
            (5392, 1015),
            (5393, 1016),
            (5394, 1017),
        ] {
            assert_eq!(
                resolve_ammo_projectile(AMMO_SOLUTION, item_id)
                    .unwrap()
                    .projectile_id,
                proj_id
            );
        }

        // Snowball, Sand, Candy Corn, Stake, Nail, Stynger Bolt, Jack 'O Lantern, Ale
        assert_eq!(
            resolve_ammo_projectile(AMMO_SNOWBALL, 949)
                .unwrap()
                .projectile_id,
            166
        );
        for (sand_id, proj_id) in [(169, 42), (370, 65), (408, 68), (1246, 354)] {
            assert_eq!(
                resolve_ammo_projectile(AMMO_SAND, sand_id)
                    .unwrap()
                    .projectile_id,
                proj_id
            );
        }
        assert_eq!(
            resolve_ammo_projectile(AMMO_CANDY_CORN, 1783)
                .unwrap()
                .projectile_id,
            311
        );
        assert_eq!(
            resolve_ammo_projectile(AMMO_STAKE, 1836)
                .unwrap()
                .projectile_id,
            323
        );
        assert_eq!(
            resolve_ammo_projectile(AMMO_NAIL, 3108)
                .unwrap()
                .projectile_id,
            514
        );
        assert_eq!(
            resolve_ammo_projectile(AMMO_STYNGER_BOLT, 1261)
                .unwrap()
                .projectile_id,
            246
        );
        assert_eq!(
            resolve_ammo_projectile(AMMO_JACK_O_LANTERN, 1785)
                .unwrap()
                .projectile_id,
            312
        );
        assert_eq!(
            resolve_ammo_projectile(AMMO_ALE, 353)
                .unwrap()
                .projectile_id,
            669
        );
    }

    #[test]
    fn find_matching_ammo_slot_searches_ammo_slots_before_main_inventory() {
        let mut inv = Inventory::new();
        // Put Wooden Arrows in main inventory slot 0 and Flaming Arrows in ammo slot 2 (flat 56)
        inv.slots[0] = Item::new(ItemId(40), 50);
        inv.ammo[0] = Item::new(ItemId(97), 100); // Bullet (wrong ammo class for bow)
        inv.ammo[2] = Item::new(ItemId(41), 25); // Flaming Arrow -> flat index 56

        let (slot, resolved) = find_matching_ammo_slot(&inv, AMMO_ARROW).unwrap();
        assert_eq!(
            slot, 56,
            "Ammo slots 54..=57 must beat main inventory 0..=49"
        );
        assert_eq!(resolved.ammo_item_id, 41);
        assert_eq!(resolved.projectile_id, 2);

        // Clearing ammo slot 2 falls back cleanly to main inventory slot 0
        inv.ammo[2].clear();
        let (slot, resolved) = find_matching_ammo_slot(&inv, AMMO_ARROW).unwrap();
        assert_eq!(slot, 0);
        assert_eq!(resolved.ammo_item_id, 40);
        assert_eq!(resolved.projectile_id, 1);

        // Bullets still pick ammo slot 0 (flat index 54)
        let (slot, resolved) = find_matching_ammo_slot(&inv, AMMO_BULLET).unwrap();
        assert_eq!(slot, 54);
        assert_eq!(resolved.ammo_item_id, 97);
        assert_eq!(resolved.projectile_id, 14);

        // Coin Gun checks ammo -> pack -> coin slots (50..=53)
        inv.coins[1] = Item::new(ItemId(72), 10); // Silver Coin -> flat index 51
        let (slot, resolved) = find_matching_ammo_slot(&inv, AMMO_COIN).unwrap();
        assert_eq!(slot, 51);
        assert_eq!(resolved.ammo_item_id, 72);
        assert_eq!(resolved.projectile_id, 159);

        // Non-matching or zero use_ammo returns None
        assert!(find_matching_ammo_slot(&inv, AMMO_ROCKET).is_none());
        assert!(find_matching_ammo_slot(&inv, 0).is_none());
    }
}
