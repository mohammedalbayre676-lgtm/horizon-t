//! Complete Terraria 1.4.5.0 Town NPC shop catalog (all 25 shops, 631 items).
//!
//! Extracted read-only from `Terraria.Chest.SetupShop`. Keyed by canonical Terraria shop ID (`1..=25`)
//! with mapping helpers from canonical Town `NpcId`.

/// Static inventory listing for one canonical Terraria 1.4.5.0 Town NPC shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogShopRow {
    /// Canonical Terraria `Chest.SetupShop` shop type ID (`1..=25`).
    pub shop_id: u8,
    /// Canonical `ItemID`s stocked by this NPC across progression/biome conditions.
    pub items: &'static [u16],
}

/// Total number of Town NPC shops in [`SHOP_CATALOG`].
pub const TERRARIA_SHOP_CATALOG_LEN: usize = 25;

/// Sorted static slice of all Terraria 1.4.5.0 Town NPC shops.
pub const SHOP_CATALOG: &[CatalogShopRow] = &[
    CatalogShopRow {
        shop_id: 1,
        items: &[
            88, 87, 35, 1991, 3509, 3506, 8, 4388, 28, 188, 110, 189, 40, 42, 965, 967, 33, 4074,
            279, 282, 5643, 346, 488, 931, 1614, 1786, 1348, 3198, 4063, 4673, 3108,
        ],
    },
    CatalogShopRow {
        shop_id: 2,
        items: &[
            97, 4915, 278, 47, 95, 98, 4703, 324, 534, 1432, 2177, 1261, 1836, 3108, 1783, 1785,
            1736, 1737, 1738,
        ],
    },
    CatalogShopRow {
        shop_id: 3,
        items: &[
            2886, 2171, 4508, 67, 59, 4504, 66, 62, 63, 745, 27, 5309, 114, 1828, 747, 746, 369,
            4505, 5214, 194, 1853, 1854, 3215, 3216, 3219, 3218, 3217, 3220, 3221, 3222, 4047,
            4045, 4044, 4043, 4042, 4046, 4041, 4241, 4048, 4430, 4431, 4432, 4433, 4434, 4435,
            4436, 4437, 4438, 4439, 4440, 4441, 8, 4386, 4385,
        ],
    },
    CatalogShopRow {
        shop_id: 4,
        items: &[
            168, 166, 5542, 167, 265, 5481, 5464, 937, 1347, 4827, 4824, 4825, 4826,
        ],
    },
    CatalogShopRow {
        shop_id: 5,
        items: &[
            254, 981, 5577, 242, 245, 246, 1288, 1289, 325, 326, 269, 270, 271, 503, 504, 505, 322,
            3362, 3363, 2856, 2858, 2857, 2859, 3242, 3243, 3244, 4685, 4686, 4704, 4705, 4706,
            4707, 4708, 4709, 1429, 1740, 869, 4994, 4997, 864, 865, 4995, 4998, 873, 874, 875,
            4996, 4999, 1275, 1276, 3246, 3247, 3730, 3731, 3733, 3734, 3735, 4744, 5308, 5630,
        ],
    },
    CatalogShopRow {
        shop_id: 6,
        items: &[128, 486, 398, 84, 407, 161, 5324],
    },
    CatalogShopRow {
        shop_id: 7,
        items: &[487, 496, 500, 507, 508, 531, 149, 576, 3186, 5461, 1739],
    },
    CatalogShopRow {
        shop_id: 8,
        items: &[
            509, 850, 851, 3612, 510, 530, 513, 538, 529, 541, 542, 543, 852, 853, 4261, 3707,
            2739, 849, 1263, 3616, 3725, 2799, 3619, 3627, 3629, 585, 584, 583, 4484, 4485, 4409,
            2295,
        ],
    },
    CatalogShopRow {
        shop_id: 9,
        items: &[588, 589, 590, 597, 598, 596],
    },
    CatalogShopRow {
        shop_id: 10,
        items: &[756, 787, 868, 1551, 1181, 5231, 783],
    },
    CatalogShopRow {
        shop_id: 11,
        items: &[
            779, 748, 839, 840, 841, 948, 3623, 3603, 3604, 3607, 3605, 3606, 3608, 3618, 3602,
            3663, 3609, 3610, 995, 2203, 2193, 4142, 2192, 2204, 2195, 2198, 2197, 784, 782, 781,
            780, 5392, 5393, 5394, 1344, 4472, 1742,
        ],
    },
    CatalogShopRow {
        shop_id: 12,
        items: &[
            1120, 5920, 3248, 1741, 1037, 2874, 1969, 2871, 2872, 4663, 4662,
        ],
    },
    CatalogShopRow {
        shop_id: 13,
        items: &[
            859, 4743, 1000, 1168, 1449, 4552, 1345, 1450, 3253, 4553, 2700, 2738, 4470, 4681,
            4682, 4702, 3548, 3369, 3546, 3214, 2868, 970, 971, 972, 973, 4791, 3747, 3732, 3742,
            3749, 3746, 3739, 3740, 3741, 3737, 3738, 3736, 3745, 3744, 3743,
        ],
    },
    CatalogShopRow {
        shop_id: 14,
        items: &[
            771, 772, 773, 774, 4445, 4446, 4459, 760, 1346, 5452, 5451, 5738, 5598, 5599, 4409,
            4392, 1743, 1744, 1745, 2862, 3109, 3664, 5928,
        ],
    },
    CatalogShopRow {
        shop_id: 15,
        items: &[
            1071, 1072, 1100, 1097, 1099, 1098, 1966, 1967, 1968, 4668, 5344,
        ],
    },
    CatalogShopRow {
        shop_id: 16,
        items: &[
            1430, 986, 2999, 1158, 1159, 1160, 1161, 1167, 1339, 1171, 1162, 909, 910, 940, 941,
            942, 943, 944, 945, 4922, 4417, 1836, 1261, 1791,
        ],
    },
    CatalogShopRow {
        shop_id: 17,
        items: &[928, 929, 876, 877, 878, 2434, 5926, 1180, 1337],
    },
    CatalogShopRow {
        shop_id: 18,
        items: &[
            1990, 1979, 1977, 1978, 1980, 1981, 1982, 1983, 1984, 1985, 1986, 2863, 3259, 5104,
        ],
    },
    CatalogShopRow {
        shop_id: 19,
        items: &[5735, 5736],
    },
    CatalogShopRow {
        shop_id: 20,
        items: &[
            284, 946, 3069, 517, 4341, 285, 953, 3068, 3084, 3001, 28, 188, 3002, 5377, 282, 3004,
            8, 3003, 40, 3310, 3313, 3312, 3311, 5640, 5641, 5642, 166, 965, 3316, 3315, 3334,
            5540, 3258, 3043, 5326,
        ],
    },
    CatalogShopRow {
        shop_id: 21,
        items: &[
            353, 3828, 3816, 3813, 3818, 3824, 3832, 3829, 3819, 3825, 3833, 3830, 3820, 3826,
            3834, 3831, 3800, 3801, 3802, 3797, 3798, 3799, 3803, 3804, 3805, 3806, 3807, 3808,
            3871, 3872, 3873, 3874, 3875, 3876, 3877, 3878, 3879, 3880, 3881, 3882,
        ],
    },
    CatalogShopRow {
        shop_id: 22,
        items: &[
            4587, 4590, 4589, 4588, 4083, 4084, 4085, 4086, 4087, 4088, 4039, 4094, 4093, 4092,
            4089, 3989, 4095, 4040, 4319, 4320, 4591, 4594, 4593, 4592, 4135, 4138, 4136, 4137,
            4049, 4265, 4595, 4598, 4597, 4596, 4264, 4599, 4600, 4601, 4658, 4659, 4660, 4661,
        ],
    },
    CatalogShopRow {
        shop_id: 23,
        items: &[
            4776, 4767, 5253, 5635, 4759, 4672, 4829, 4830, 4910, 4871, 4907, 4677, 4676, 4762,
            4716, 4785, 4786, 4787, 4788, 4763, 4955, 4736, 4701, 4765, 4766, 5285, 4777, 4735,
            4951, 5466, 4768, 4769, 4770, 4771, 4772, 4773, 4560, 4775, 8,
        ],
    },
    CatalogShopRow {
        shop_id: 24,
        items: &[
            5071, 5072, 5073, 5076, 5077, 5078, 5079, 5080, 5081, 5082, 5083, 5084, 5085, 5086,
            5087, 5310, 5222, 5228, 5266, 5044, 1309, 1859, 1358, 857, 4144, 2584, 854, 855, 905,
            5088, 4876, 4920, 4919, 5652, 4917, 4918, 4875, 4916, 4921,
        ],
    },
    CatalogShopRow {
        shop_id: 25,
        items: &[
            1490, 1481, 1482, 1483, 1484, 5245, 1492, 1488, 1489, 1486, 5491, 1487, 1491, 1493,
            1485, 1494, 5251, 4723, 4724, 4725, 4726, 4727, 5257, 4728, 4729,
        ],
    },
];

/// Looks up the full canonical Terraria shop item list by `shop_id`.
#[inline]
pub fn lookup_shop_catalog(shop_id: u8) -> Option<&'static [u16]> {
    SHOP_CATALOG
        .binary_search_by_key(&shop_id, |row| row.shop_id)
        .ok()
        .map(|idx| SHOP_CATALOG[idx].items)
}

/// Maps a canonical Terraria 1.4.5.0 Town `NPCID` to its `Chest.SetupShop` shop ID.
#[inline]
pub const fn shop_id_for_town_npc(npc_id: i16) -> Option<u8> {
    match npc_id {
        17 => Some(1),   // Merchant
        19 => Some(2),   // Arms Dealer
        20 => Some(3),   // Dryad
        38 => Some(4),   // Demolitionist
        54 => Some(5),   // Clothier
        107 => Some(6),  // Goblin Tinkerer
        108 => Some(7),  // Wizard
        124 => Some(8),  // Mechanic
        142 => Some(9),  // Santa Claus
        160 => Some(10), // Truffle
        178 => Some(11), // Steampunker
        207 => Some(12), // Dye Trader
        208 => Some(13), // Party Girl
        209 => Some(14), // Cyborg
        227 => Some(15), // Painter
        228 => Some(16), // Witch Doctor
        229 => Some(17), // Pirate
        353 => Some(18), // Stylist
        368 => Some(19), // Traveling Merchant
        453 => Some(20), // Skeleton Merchant
        550 => Some(21), // Tavernkeep
        588 => Some(22), // Golfer
        633 => Some(23), // Zoologist
        663 => Some(24), // Princess
        _ => None,
    }
}
