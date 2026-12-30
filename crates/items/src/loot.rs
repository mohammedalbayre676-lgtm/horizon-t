//! Evil object rewards. Call once per broken 2x2 object, using a world-seeded roll.

use crate::item::Item;
use terraria_core::prelude::ItemId;

/// The world's first orb or heart guarantees its firearm. Later breaks have five
/// equally weighted outcomes, and ammunition accompanies only the firearm.
pub fn evil_object_rewards(first: bool, crimson: bool, roll: u64) -> Vec<Item> {
    let table = if crimson {
        [
            ItemId::UNDERTAKER,
            ItemId::CRIMSON_HEART,
            ItemId::CRIMSON_ROD,
            ItemId::ROTTED_FORK,
            ItemId::PANIC_NECKLACE,
        ]
    } else {
        [
            ItemId::MUSKET,
            ItemId::SHADOW_ORB,
            ItemId::VILETHORN,
            ItemId::BALL_O_HURT,
            ItemId::BAND_OF_STARPOWER,
        ]
    };
    let index = if first { 0 } else { (roll % 5) as usize };
    let mut items = vec![Item::new(table[index], 1)];
    if index == 0 {
        items.push(Item::new(ItemId::MUSKET_BALL, 100));
    }
    items
}

/// SplitMix64's output permutation; callers supply explicit seeds for reproducibility.
pub fn mix_seed(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

pub fn evil_boss_bag_rewards(crimson: bool, master: bool, seed: u64) -> Vec<Item> {
    evil_boss_bag_rewards_for_factor(crimson, if master { 3.0 } else { 2.0 }, seed)
}

pub fn coins_from_copper(mut copper: i64) -> Vec<Item> {
    let mut items = Vec::new();
    for (id, value) in [(74, 1_000_000), (73, 10_000), (72, 100), (71, 1)] {
        let count = copper / value;
        if count > 0 {
            items.push(Item::new(ItemId(id), count as i32));
            copper %= value;
        }
    }
    items
}

pub fn evil_boss_dungeon_materials(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let items = [
        [134, 5365, 5366, 5367],
        [137, 5371, 5372, 5373],
        [139, 5368, 5369, 5370],
    ][(roll % 3) as usize];
    items
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            Item::new(
                ItemId(id),
                if i == 0 { 500 } else { 400 }
                    + (mix_seed(roll.wrapping_add(i as u64 + 1)) % 101) as i32,
            )
        })
        .collect()
}

pub fn evil_boss_bag_rewards_for_factor(crimson: bool, factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let master = factor >= 3.0;
    let roll = mix_seed(seed);
    let ore = if crimson {
        ItemId::CRIMTANE_ORE
    } else {
        ItemId::DEMONITE_ORE
    };
    let material = if crimson {
        ItemId::TISSUE_SAMPLE
    } else {
        ItemId::SHADOW_SCALE
    };
    let accessory = if crimson {
        ItemId::BRAIN_OF_CONFUSION
    } else {
        ItemId::WORM_SCARF
    };
    let mut rewards = vec![
        Item::new(accessory, 1),
        Item::new(
            ore,
            if master {
                110 + (roll % 26) as i32
            } else {
                80 + (roll % 31) as i32
            },
        ),
        Item::new(
            material,
            if master { 30 } else { 20 } + ((roll >> 8) % 21) as i32,
        ),
    ];
    rewards.extend(coins_from_copper(
        (if crimson { 50_000.0 } else { 800.0 }
            * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    if (roll >> 16).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(if crimson { 2104 } else { 2111 }), 1));
    }
    if (roll >> 24).is_multiple_of(20) {
        rewards.push(Item::new(ItemId(if crimson { 3060 } else { 994 }), 1));
    }
    rewards
}

/// Eye of Cthulhu Classic-mode drops keyed by world evil (`crimson`).
pub fn eye_of_cthulhu_drops(crimson: bool, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let ore_count = 30 + (roll % 61) as i32;
    let seed_count = 1 + ((roll >> 8) % 3) as i32;
    let potion_count = 5 + ((roll >> 24) % 11) as i32;

    let mut drops = if crimson {
        vec![
            Item::new(ItemId::CRIMTANE_ORE, ore_count),
            Item::new(ItemId(2171), seed_count), // Crimson Seeds
        ]
    } else {
        let arrow_count = 20 + ((roll >> 16) % 31) as i32;
        vec![
            Item::new(ItemId::DEMONITE_ORE, ore_count),
            Item::new(ItemId::CORRUPT_SEEDS, seed_count),
            Item::new(ItemId::UNHOLY_ARROW, arrow_count),
        ]
    };
    drops.push(Item::new(ItemId::LESSER_HEALING_POTION, potion_count));
    drops.extend(coins_from_copper(30_000));
    if (roll >> 32).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2113), 1)); // Eye of Cthulhu Mask
    }
    if (roll >> 40).is_multiple_of(40) {
        drops.push(Item::new(ItemId(1299), 1)); // Binoculars
    }
    drops
}

/// Treasure Bag (Eye of Cthulhu, ID 3319) contents for Expert/Master (`factor` >= 2.0).
pub fn eye_of_cthulhu_bag_rewards(crimson: bool, factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let ore_count = 30 + (roll % 58) as i32;
    let seed_count = 1 + ((roll >> 8) % 3) as i32;

    let mut rewards = vec![Item::new(ItemId(3097), 1)]; // Shield of Cthulhu
    if crimson {
        rewards.push(Item::new(ItemId::CRIMTANE_ORE, ore_count));
        rewards.push(Item::new(ItemId(2171), seed_count)); // Crimson Seeds
    } else {
        let arrow_count = 20 + ((roll >> 16) % 30) as i32;
        rewards.push(Item::new(ItemId::DEMONITE_ORE, ore_count));
        rewards.push(Item::new(ItemId::CORRUPT_SEEDS, seed_count));
        rewards.push(Item::new(ItemId::UNHOLY_ARROW, arrow_count));
    }
    rewards.extend(coins_from_copper(
        (30_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    if (roll >> 32).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2113), 1)); // Eye of Cthulhu Mask
    }
    if (roll >> 40).is_multiple_of(30) {
        rewards.push(Item::new(ItemId(1299), 1)); // Binoculars
    }
    rewards
}

/// Dispatches opening any supported Boss Treasure Bag.
pub fn open_treasure_bag(
    bag_id: ItemId,
    crimson: bool,
    factor: f32,
    seed: u64,
) -> Option<Vec<Item>> {
    match bag_id.0 {
        3318 => Some(king_slime_bag_rewards(factor, seed)),
        3319 => Some(eye_of_cthulhu_bag_rewards(crimson, factor, seed)),
        3320 => Some(evil_boss_bag_rewards_for_factor(false, factor, seed)),
        3321 => Some(evil_boss_bag_rewards_for_factor(true, factor, seed)),
        3322 => Some(queen_bee_bag_rewards(factor, seed)),
        3323 => Some(skeletron_bag_rewards(factor, seed)),
        3324 | 3330 => Some(wall_of_flesh_bag_rewards(factor, seed)),
        3325 => Some(the_twins_bag_rewards(factor, seed)),
        3326 => Some(the_destroyer_bag_rewards(factor, seed)),
        3327 => Some(skeletron_prime_bag_rewards(factor, seed)),
        3328 => Some(plantera_bag_rewards(factor, seed)),
        3329 => Some(golem_bag_rewards(factor, seed)),
        3331 => Some(duke_fishron_bag_rewards(factor, seed)),
        3332 => Some(moon_lord_bag_rewards(factor, seed)),
        5111 => Some(deerclops_bag_rewards(factor, seed)),
        _ => None,
    }
}

/// King Slime Classic-mode drops.
pub fn king_slime_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId::SOLIDIFIER, 1),
        Item::new(ItemId::LESSER_HEALING_POTION, 5 + (roll % 11) as i32),
    ];
    let ninja_pieces = [ItemId::NINJA_HOOD, ItemId::NINJA_SHIRT, ItemId::NINJA_PANTS];
    drops.push(Item::new(ninja_pieces[((roll >> 8) % 3) as usize], 1));

    // Slime Gun & Slime Hook are mutually exclusive (2/3 Slime Gun, 1/3 Slime Hook)
    if (roll >> 16) % 3 < 2 {
        drops.push(Item::new(ItemId::SLIME_GUN, 1));
    } else {
        drops.push(Item::new(ItemId::SLIME_HOOK, 1));
    }

    // Slimy Saddle is independent (25% chance)
    if (roll >> 24).is_multiple_of(4) {
        drops.push(Item::new(ItemId::SLIMY_SADDLE, 1));
    }

    // Slime Staff is 1/30 (real 1.4.5.0 addition)
    if (roll >> 32).is_multiple_of(30) {
        drops.push(Item::new(ItemId::SLIME_STAFF, 1));
    }

    // King Slime Mask (14.3% - 1 in 7)
    if (roll >> 40).is_multiple_of(7) {
        drops.push(Item::new(ItemId::KING_SLIME_MASK, 1));
    }

    // King Slime Trophy (10% - 1 in 10)
    if (roll >> 48).is_multiple_of(10) {
        drops.push(Item::new(ItemId::KING_SLIME_TROPHY, 1));
    }

    drops.extend(coins_from_copper(10_000));
    drops
}

/// King Slime Treasure Bag (ID 3318) rewards.
pub fn king_slime_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId::ROYAL_GEL, 1),
        Item::new(ItemId::SOLIDIFIER, 1),
    ];

    // 2 distinct Ninja armor pieces
    let ninja_pieces = [ItemId::NINJA_HOOD, ItemId::NINJA_SHIRT, ItemId::NINJA_PANTS];
    let first_idx = ((roll >> 8) % 3) as usize;
    let second_idx = (first_idx + 1 + ((roll >> 12) % 2) as usize) % 3;
    rewards.push(Item::new(ninja_pieces[first_idx], 1));
    rewards.push(Item::new(ninja_pieces[second_idx], 1));

    // Slime Gun & Slime Hook are mutually exclusive (2/3 Slime Gun, 1/3 Slime Hook)
    if (roll >> 16) % 3 < 2 {
        rewards.push(Item::new(ItemId::SLIME_GUN, 1));
    } else {
        rewards.push(Item::new(ItemId::SLIME_HOOK, 1));
    }

    // 50% Slimy Saddle in Expert/Master Treasure Bag
    if (roll >> 20).is_multiple_of(2) {
        rewards.push(Item::new(ItemId::SLIMY_SADDLE, 1));
    }

    // Slime Staff is 1/30 (real 1.4.5.0 addition)
    if (roll >> 24).is_multiple_of(30) {
        rewards.push(Item::new(ItemId::SLIME_STAFF, 1));
    }

    rewards.push(Item::new(
        ItemId::LESSER_HEALING_POTION,
        5 + ((roll >> 28) % 11) as i32,
    ));

    if (roll >> 32).is_multiple_of(7) {
        rewards.push(Item::new(ItemId::KING_SLIME_MASK, 1));
    }

    rewards.extend(coins_from_copper(
        (10_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// King Slime Master-mode exclusive drops.
pub fn king_slime_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId::KING_SLIME_RELIC, 1)];
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId::ROYAL_DELIGHT, 1));
    }
    drops
}

/// Queen Bee Classic-mode drops.
pub fn queen_bee_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId::BEE_WAX, 16 + (roll % 11) as i32),
        Item::new(ItemId(188), 5 + ((roll >> 8) % 11) as i32), // Healing Potion
        Item::new(ItemId::BOTTLED_HONEY, 5 + ((roll >> 16) % 11) as i32),
    ];
    let weapons = [ItemId::BEE_GUN, ItemId::BEE_KEEPER, ItemId::THE_BEES_KNEES];
    drops.push(Item::new(weapons[((roll >> 24) % 3) as usize], 1));

    if ((roll >> 32) % 4) < 3 {
        let count = 10 + ((roll >> 34) % 21) as i32;
        drops.push(Item::new(ItemId::BEENADE, count));
    }
    if (roll >> 40).is_multiple_of(3) {
        drops.push(Item::new(ItemId::HIVE_WAND, 1));
    }
    if (roll >> 44).is_multiple_of(3) {
        drops.push(Item::new(ItemId::HONEY_COMB, 1));
    }
    if (roll >> 48).is_multiple_of(15) {
        drops.push(Item::new(ItemId::NECTAR, 1));
    }
    if (roll >> 52).is_multiple_of(20) {
        drops.push(Item::new(ItemId::HONEYED_GOGGLES, 1));
    }
    if (roll >> 56).is_multiple_of(7) {
        drops.push(Item::new(ItemId::QUEEN_BEE_MASK, 1));
    }
    if (roll >> 60).is_multiple_of(10) {
        drops.push(Item::new(ItemId::QUEEN_BEE_TROPHY, 1));
    }
    drops.extend(coins_from_copper(50_000));
    drops
}

/// Queen Bee Treasure Bag (ID 3322) rewards.
pub fn queen_bee_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId::HIVE_PACK, 1),
        Item::new(ItemId::BEE_WAX, 17 + (roll % 14) as i32),
        Item::new(ItemId(188), 5 + ((roll >> 8) % 11) as i32), // Healing Potion
        Item::new(ItemId::BOTTLED_HONEY, 5 + ((roll >> 16) % 11) as i32),
    ];
    let weapons = [ItemId::BEE_GUN, ItemId::BEE_KEEPER, ItemId::THE_BEES_KNEES];
    rewards.push(Item::new(weapons[((roll >> 24) % 3) as usize], 1));

    if ((roll >> 32) % 4) < 3 {
        let count = 10 + ((roll >> 34) % 21) as i32;
        rewards.push(Item::new(ItemId::BEENADE, count));
    }
    if (roll >> 40).is_multiple_of(3) {
        rewards.push(Item::new(ItemId::HIVE_WAND, 1));
    }
    if (roll >> 44).is_multiple_of(3) {
        rewards.push(Item::new(ItemId::HONEY_COMB, 1));
    }
    if (roll >> 48).is_multiple_of(15) {
        rewards.push(Item::new(ItemId::NECTAR, 1));
    }
    if (roll >> 52).is_multiple_of(20) {
        rewards.push(Item::new(ItemId::HONEYED_GOGGLES, 1));
    }
    if (roll >> 56).is_multiple_of(7) {
        rewards.push(Item::new(ItemId::QUEEN_BEE_MASK, 1));
    }
    rewards.extend(coins_from_copper(
        (50_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Queen Bee Master-mode exclusive drops.
pub fn queen_bee_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId::QUEEN_BEE_RELIC, 1)];
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId::SPARKLING_HONEY, 1));
    }
    drops
}

/// Deerclops Classic-mode drops.
pub fn deerclops_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(188), 5 + (roll % 11) as i32), // Healing Potion
    ];
    let weapons = [
        ItemId::PEW_MATIC_HORN,
        ItemId::WEATHER_PAIN,
        ItemId::HOUNDIUS_SHOOTIUS,
        ItemId::LUCY_THE_AXE,
    ];
    drops.push(Item::new(weapons[((roll >> 8) % 4) as usize], 1));

    if (roll >> 16).is_multiple_of(3) {
        drops.push(Item::new(ItemId::EYE_BONE, 1));
    }
    if (roll >> 24).is_multiple_of(3) {
        drops.push(Item::new(ItemId::EYEBRELLA, 1));
    }
    if (roll >> 32).is_multiple_of(3) {
        drops.push(Item::new(ItemId::RADIO_THING, 1));
    }
    if (roll >> 40).is_multiple_of(7) {
        drops.push(Item::new(ItemId::DEERCLOPS_MASK, 1));
    }
    if (roll >> 48).is_multiple_of(10) {
        drops.push(Item::new(ItemId::DEERCLOPS_TROPHY, 1));
    }
    drops.extend(coins_from_copper(50_000));
    drops
}

/// Deerclops Treasure Bag (ID 5111) rewards.
pub fn deerclops_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId::BONE_HELM, 1),
        Item::new(ItemId(188), 5 + (roll % 11) as i32), // Healing Potion
    ];
    let weapons = [
        ItemId::PEW_MATIC_HORN,
        ItemId::WEATHER_PAIN,
        ItemId::HOUNDIUS_SHOOTIUS,
        ItemId::LUCY_THE_AXE,
    ];
    rewards.push(Item::new(weapons[((roll >> 8) % 4) as usize], 1));

    if (roll >> 16).is_multiple_of(3) {
        rewards.push(Item::new(ItemId::EYE_BONE, 1));
    }
    if (roll >> 24).is_multiple_of(3) {
        rewards.push(Item::new(ItemId::EYEBRELLA, 1));
    }
    if (roll >> 32).is_multiple_of(3) {
        rewards.push(Item::new(ItemId::RADIO_THING, 1));
    }
    if (roll >> 40).is_multiple_of(7) {
        rewards.push(Item::new(ItemId::DEERCLOPS_MASK, 1));
    }
    rewards.extend(coins_from_copper(
        (50_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Deerclops Master-mode exclusive drops.
pub fn deerclops_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId::DEERCLOPS_RELIC, 1)];
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId::DEERCLOPS_EYEBALL, 1));
    }
    drops
}

/// Skeletron Classic-mode drops.
pub fn skeletron_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(
        ItemId::LESSER_HEALING_POTION,
        5 + (roll % 11) as i32,
    )];
    if (roll >> 8).is_multiple_of(7) {
        drops.push(Item::new(ItemId(1281), 1)); // Skeletron Mask
    }
    if (roll >> 16).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1363), 1)); // Skeletron Trophy
    }
    if (roll >> 24).is_multiple_of(8) {
        drops.push(Item::new(ItemId(1277), 1)); // Skeletron Hand
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1278), 1)); // Book of Skulls
    }
    drops.extend(coins_from_copper(50_000));
    drops
}

/// Skeletron Treasure Bag (ID 3323) rewards.
pub fn skeletron_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3245), 1), // Bone Glove
        Item::new(ItemId::LESSER_HEALING_POTION, 5 + (roll % 11) as i32),
    ];
    if (roll >> 8).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(1281), 1)); // Skeletron Mask
    }
    if (roll >> 16).is_multiple_of(8) {
        rewards.push(Item::new(ItemId(1277), 1)); // Skeletron Hand
    }
    if (roll >> 24).is_multiple_of(10) {
        rewards.push(Item::new(ItemId(1278), 1)); // Book of Skulls
    }
    rewards.extend(coins_from_copper(
        (50_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Skeletron Master-mode exclusive drops.
pub fn skeletron_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId::SKELETRON_RELIC, 1)];
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4980), 1)); // Possessed Skull
    }
    drops
}

/// Wall of Flesh Classic-mode drops.
pub fn wall_of_flesh_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(367), 1),                      // Pwnhammer (100%)
        Item::new(ItemId(188), 5 + (roll % 11) as i32), // Healing Potion
    ];
    // 1 of 4 weapons (Breaker Blade, Clockwork Assault Rifle, Laser Rifle 514, Firecracker)
    let weapons = [ItemId(426), ItemId(434), ItemId(514), ItemId(4912)];
    drops.push(Item::new(weapons[((roll >> 8) % 4) as usize], 1));

    // 1 of 4 Class Emblems (Warrior 490, Ranger 489, Sorcerer 491, Summoner 2998)
    let emblems = [ItemId(490), ItemId(489), ItemId(491), ItemId(2998)];
    drops.push(Item::new(emblems[((roll >> 16) % 4) as usize], 1));

    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2112), 1)); // Wall of Flesh Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1365), 1)); // Wall of Flesh Trophy
    }
    if (roll >> 40).is_multiple_of(50) {
        drops.push(Item::new(ItemId(5065), 1)); // Badger's Hat
    }
    drops.extend(coins_from_copper(80_000));
    drops
}

/// Wall of Flesh Treasure Bag (ID 3330 / 3324) rewards.
pub fn wall_of_flesh_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3335), 1), // Demon Heart (100% Expert/Master exclusive)
        Item::new(ItemId(367), 1),  // Pwnhammer (100%)
        Item::new(ItemId(188), 5 + (roll % 11) as i32), // Healing Potion
    ];
    let weapons = [ItemId(426), ItemId(434), ItemId(514), ItemId(4912)];
    rewards.push(Item::new(weapons[((roll >> 8) % 4) as usize], 1));

    let emblems = [ItemId(490), ItemId(489), ItemId(491), ItemId(2998)];
    rewards.push(Item::new(emblems[((roll >> 16) % 4) as usize], 1));

    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2112), 1)); // Wall of Flesh Mask
    }
    rewards.extend(coins_from_copper(
        (80_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Wall of Flesh Master-mode exclusive drops.
pub fn wall_of_flesh_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4930), 1)]; // Wall of Flesh Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4798), 1)); // Goat Skull
    }
    drops
}

/// The Twins Classic-mode drops.
pub fn the_twins_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(548), 25 + (roll % 16) as i32), // Soul of Sight (25-40)
        Item::new(ItemId(1225), 15 + ((roll >> 8) % 16) as i32), // Hallowed Bar (15-30)
        Item::new(ItemId(499), 5 + ((roll >> 16) % 11) as i32), // Greater Healing Potion (5-15)
    ];
    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2106), 1)); // The Twins Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        let trophy = if (roll >> 40).is_multiple_of(2) {
            1361
        } else {
            1362
        };
        drops.push(Item::new(ItemId(trophy), 1)); // Retinazer / Spazmatism Trophy
    }
    drops.extend(coins_from_copper(120_000));
    drops
}

/// The Twins Treasure Bag (ID 3325) rewards.
pub fn the_twins_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3354), 1), // Mechanical Wheel Piece (100% Expert/Master exclusive)
        Item::new(ItemId(548), 25 + (roll % 16) as i32), // Soul of Sight (25-40)
        Item::new(ItemId(1225), 20 + ((roll >> 8) % 16) as i32), // Hallowed Bar (20-35)
        Item::new(ItemId(499), 5 + ((roll >> 16) % 11) as i32), // Greater Healing Potion
    ];
    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2106), 1)); // The Twins Mask
    }
    rewards.extend(coins_from_copper(
        (120_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// The Twins Master-mode exclusive drops.
pub fn the_twins_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4934), 1)]; // The Twins Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4804), 1)); // Pair of Eyeballs
    }
    drops
}

/// The Destroyer Classic-mode drops.
pub fn the_destroyer_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(547), 25 + (roll % 16) as i32), // Soul of Might (25-40)
        Item::new(ItemId(1225), 15 + ((roll >> 8) % 16) as i32), // Hallowed Bar (15-30)
        Item::new(ItemId(499), 5 + ((roll >> 16) % 11) as i32), // Greater Healing Potion (5-15)
    ];
    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2107), 1)); // The Destroyer Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1360), 1)); // The Destroyer Trophy
    }
    drops.extend(coins_from_copper(120_000));
    drops
}

/// The Destroyer Treasure Bag (ID 3326) rewards.
pub fn the_destroyer_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3355), 1), // Mechanical Wagon Piece (100% Expert/Master exclusive)
        Item::new(ItemId(547), 25 + (roll % 16) as i32), // Soul of Might (25-40)
        Item::new(ItemId(1225), 20 + ((roll >> 8) % 16) as i32), // Hallowed Bar (20-35)
        Item::new(ItemId(499), 5 + ((roll >> 16) % 11) as i32), // Greater Healing Potion
    ];
    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2107), 1)); // The Destroyer Mask
    }
    rewards.extend(coins_from_copper(
        (120_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// The Destroyer Master-mode exclusive drops.
pub fn the_destroyer_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4935), 1)]; // The Destroyer Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4805), 1)); // Deactivated Probe
    }
    drops
}

/// Skeletron Prime Classic-mode drops.
pub fn skeletron_prime_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(549), 25 + (roll % 16) as i32), // Soul of Fright (25-40)
        Item::new(ItemId(1225), 15 + ((roll >> 8) % 16) as i32), // Hallowed Bar (15-30)
        Item::new(ItemId(499), 5 + ((roll >> 16) % 11) as i32), // Greater Healing Potion (5-15)
    ];
    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2105), 1)); // Skeletron Prime Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1363), 1)); // Skeletron Prime Trophy
    }
    drops.extend(coins_from_copper(120_000));
    drops
}

/// Skeletron Prime Treasure Bag (ID 3327) rewards.
pub fn skeletron_prime_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3356), 1), // Mechanical Battery Piece (100% Expert/Master exclusive)
        Item::new(ItemId(549), 25 + (roll % 16) as i32), // Soul of Fright (25-40)
        Item::new(ItemId(1225), 20 + ((roll >> 8) % 16) as i32), // Hallowed Bar (20-35)
        Item::new(ItemId(499), 5 + ((roll >> 16) % 11) as i32), // Greater Healing Potion
    ];
    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2105), 1)); // Skeletron Prime Mask
    }
    rewards.extend(coins_from_copper(
        (120_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Skeletron Prime Master-mode exclusive drops.
pub fn skeletron_prime_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4936), 1)]; // Skeletron Prime Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4806), 1)); // Robotic Skull Cube
    }
    drops
}

/// Plantera Classic-mode drops.
pub fn plantera_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(1141), 1),                     // Temple Key (100%)
        Item::new(ItemId(499), 5 + (roll % 11) as i32), // Greater Healing Potion (5-15)
    ];
    let weapons = [
        ItemId(758),  // Grenade Launcher
        ItemId(1254), // Venus Magnum
        ItemId(1255), // Nettle Burst
        ItemId(1295), // Leaf Blower
        ItemId(1296), // Flower Pow
        ItemId(1297), // Wasp Gun
        ItemId(3018), // Seedler
    ];
    drops.push(Item::new(weapons[((roll >> 8) % 7) as usize], 1));

    if (roll >> 16).is_multiple_of(4) {
        drops.push(Item::new(ItemId(1157), 1)); // Pygmy Staff (25%)
    }
    if (roll >> 24).is_multiple_of(50) {
        drops.push(Item::new(ItemId(1305), 1)); // The Axe (2%)
    }
    if (roll >> 32).is_multiple_of(20) {
        drops.push(Item::new(ItemId(1172), 1)); // Seedling (5%)
    }
    if (roll >> 40).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2109), 1)); // Plantera Mask
    }
    if (roll >> 48).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1366), 1)); // Plantera Trophy
    }
    drops.extend(coins_from_copper(150_000));
    drops
}

/// Plantera Treasure Bag (ID 3328) rewards.
pub fn plantera_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3337), 1), // Spore Sac (100% Expert/Master exclusive)
        Item::new(ItemId(1141), 1), // Temple Key (100%)
        Item::new(ItemId(499), 5 + (roll % 11) as i32), // Greater Healing Potion
    ];
    let weapons = [
        ItemId(758),
        ItemId(1254),
        ItemId(1255),
        ItemId(1295),
        ItemId(1296),
        ItemId(1297),
        ItemId(3018),
    ];
    rewards.push(Item::new(weapons[((roll >> 8) % 7) as usize], 1));

    if (roll >> 16).is_multiple_of(2) {
        rewards.push(Item::new(ItemId(1157), 1)); // Pygmy Staff (50% in Expert)
    }
    if (roll >> 24).is_multiple_of(50) {
        rewards.push(Item::new(ItemId(1305), 1)); // The Axe (2%)
    }
    if (roll >> 32).is_multiple_of(20) {
        rewards.push(Item::new(ItemId(1172), 1)); // Seedling (5%)
    }
    if (roll >> 40).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2109), 1)); // Plantera Mask
    }
    rewards.extend(coins_from_copper(
        (150_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Plantera Master-mode exclusive drops.
pub fn plantera_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4937), 1)]; // Plantera Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4807), 1)); // Plantera Seedling
    }
    drops
}

/// Golem Classic-mode drops.
pub fn golem_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(2218), 4 + (roll % 5) as i32), // Beetle Husk (4-8)
        Item::new(ItemId(499), 5 + ((roll >> 8) % 11) as i32), // Greater Healing Potion (5-15)
    ];
    let items = [
        ItemId(1299), // Picksaw
        ItemId(1258), // Stynger
        ItemId(1122), // Possessed Hatchet
        ItemId(865),  // Sun Stone
        ItemId(864),  // Eye of the Golem
        ItemId(1294), // Heat Ray
        ItemId(1259), // Staff of Earth
        ItemId(1298), // Golem Fist
    ];
    drops.push(Item::new(items[((roll >> 16) % 8) as usize], 1));

    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2110), 1)); // Golem Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(1367), 1)); // Golem Trophy
    }
    drops.extend(coins_from_copper(150_000));
    drops
}

/// Golem Treasure Bag (ID 3329) rewards.
pub fn golem_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3336), 1), // Shiny Stone (100% Expert/Master exclusive)
        Item::new(ItemId(2218), 18 + (roll % 6) as i32), // Beetle Husk (18-23)
        Item::new(ItemId(499), 5 + ((roll >> 8) % 11) as i32), // Greater Healing Potion
    ];
    let items = [
        ItemId(1299),
        ItemId(1258),
        ItemId(1122),
        ItemId(865),
        ItemId(864),
        ItemId(1294),
        ItemId(1259),
        ItemId(1298),
    ];
    rewards.push(Item::new(items[((roll >> 16) % 8) as usize], 1));

    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2110), 1)); // Golem Mask
    }
    rewards.extend(coins_from_copper(
        (150_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Golem Master-mode exclusive drops.
pub fn golem_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4938), 1)]; // Golem Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4808), 1)); // Guardian Golem
    }
    drops
}

/// Duke Fishron Classic-mode drops.
pub fn duke_fishron_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(499), 5 + (roll % 11) as i32), // Greater Healing Potion (5-15)
    ];
    let weapons = [
        ItemId(2611), // Flairon
        ItemId(2624), // Tsunami
        ItemId(2622), // Razorblade Typhoon
        ItemId(2621), // Tempest Staff
        ItemId(2623), // Bubble Gun
    ];
    drops.push(Item::new(weapons[((roll >> 8) % 5) as usize], 1));

    if (roll >> 16).is_multiple_of(15) {
        drops.push(Item::new(ItemId(2609), 1)); // Fishron Wings (6.67%)
    }
    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2491), 1)); // Duke Fishron Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(2588), 1)); // Duke Fishron Trophy
    }
    drops.extend(coins_from_copper(100_000));
    drops
}

/// Duke Fishron Treasure Bag (ID 3331) rewards.
pub fn duke_fishron_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3334), 1), // Shrimpy Truffle (100% Expert/Master exclusive)
        Item::new(ItemId(499), 5 + (roll % 11) as i32), // Greater Healing Potion
    ];
    let weapons = [
        ItemId(2611),
        ItemId(2624),
        ItemId(2622),
        ItemId(2621),
        ItemId(2623),
    ];
    rewards.push(Item::new(weapons[((roll >> 8) % 5) as usize], 1));

    if (roll >> 16).is_multiple_of(15) {
        rewards.push(Item::new(ItemId(2609), 1)); // Fishron Wings (6.67%)
    }
    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2491), 1)); // Duke Fishron Mask
    }
    rewards.extend(coins_from_copper(
        (100_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Duke Fishron Master-mode exclusive drops.
pub fn duke_fishron_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4939), 1)]; // Duke Fishron Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4809), 1)); // Porky Pastry
    }
    drops
}

/// Moon Lord Classic-mode drops.
pub fn moon_lord_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![
        Item::new(ItemId(3384), 1),                            // Portal Gun (100%)
        Item::new(ItemId(3460), 70 + (roll % 21) as i32),      // Luminite (70-90)
        Item::new(ItemId(499), 5 + ((roll >> 8) % 11) as i32), // Greater Healing Potion (5-15)
    ];
    let weapons = [
        ItemId(3063), // Meowmere
        ItemId(3065), // Star Wrath
        ItemId(3287), // Terrarian
        ItemId(1553), // S.D.M.G.
        ItemId(3930), // Celebration Mk2
        ItemId(3541), // Last Prism
        ItemId(3542), // Lunar Flare
        ItemId(3540), // Rainbow Crystal Staff
        ItemId(3539), // Lunar Portal Staff
    ];
    drops.push(Item::new(weapons[((roll >> 16) % 9) as usize], 1));

    if (roll >> 24).is_multiple_of(7) {
        drops.push(Item::new(ItemId(2865), 1)); // Moon Lord Mask
    }
    if (roll >> 32).is_multiple_of(10) {
        drops.push(Item::new(ItemId(2866), 1)); // Moon Lord Trophy
    }
    drops.extend(coins_from_copper(250_000));
    drops
}

/// Moon Lord Treasure Bag (ID 3332) rewards.
pub fn moon_lord_bag_rewards(factor: f32, seed: u64) -> Vec<Item> {
    let factor = if factor.is_finite() {
        factor.clamp(2.0, 4.0)
    } else {
        2.0
    };
    let roll = mix_seed(seed);
    let mut rewards = vec![
        Item::new(ItemId(3339), 1), // Gravity Globe (100% Expert/Master exclusive)
        Item::new(ItemId(3338), 1), // Suspicious Looking Tentacle (100% Expert/Master exclusive)
        Item::new(ItemId(4954), 1), // Celestial Starboard (100% Expert/Master exclusive)
        Item::new(ItemId(3384), 1), // Portal Gun (100%)
        Item::new(ItemId(3460), 90 + (roll % 21) as i32), // Luminite (90-110 in bag)
        Item::new(ItemId(499), 5 + ((roll >> 8) % 11) as i32), // Greater Healing Potion
    ];
    let weapons = [
        ItemId(3063),
        ItemId(3065),
        ItemId(3287),
        ItemId(1553),
        ItemId(3930),
        ItemId(3541),
        ItemId(3542),
        ItemId(3540),
        ItemId(3539),
    ];
    rewards.push(Item::new(weapons[((roll >> 16) % 9) as usize], 1));

    if (roll >> 24).is_multiple_of(7) {
        rewards.push(Item::new(ItemId(2865), 1)); // Moon Lord Mask
    }
    rewards.extend(coins_from_copper(
        (250_000.0 * terraria_core::difficulty::enemy_coin_multiplier(factor)) as i64,
    ));
    rewards
}

/// Moon Lord Master-mode exclusive drops.
pub fn moon_lord_master_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = vec![Item::new(ItemId(4942), 1)]; // Moon Lord Relic
    if roll.is_multiple_of(4) {
        drops.push(Item::new(ItemId(4812), 1)); // Piece of Tombstone
    }
    drops
}

/// Drops from Underworld Demons & Voodoo Demons.
pub fn underworld_demon_drops(is_voodoo: bool, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = Vec::new();
    if is_voodoo {
        drops.push(Item::new(ItemId(267), 1)); // Guide Voodoo Doll (100% on Voodoo Demon)
    }
    // Demon Scythe: 2.86% (1 in 35)
    if roll.is_multiple_of(35) {
        drops.push(Item::new(ItemId(272), 1));
    }
    drops.extend(coins_from_copper(1_000));
    drops
}

/// Drops from Underworld Fire Imps.
pub fn underworld_fire_imp_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = Vec::new();
    // Obsidian Rose: 2% (1 in 50)
    if roll.is_multiple_of(50) {
        drops.push(Item::new(ItemId(1323), 1));
    }
    // Plumber's Hat: 0.2% (1 in 500)
    if (roll >> 8).is_multiple_of(500) {
        drops.push(Item::new(ItemId(251), 1));
    }
    drops.extend(coins_from_copper(1_200));
    drops
}

/// Drops from Underworld Hellbats & Lava Bats.
pub fn underworld_hellbat_drops(seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut drops = Vec::new();
    // Magma Stone: 2% (1 in 50)
    if roll.is_multiple_of(50) {
        drops.push(Item::new(ItemId(1322), 1));
    }
    drops.extend(coins_from_copper(350));
    drops
}

/// Underworld mob yoyo drop: Cascade (Pre-Hardmode post-Skeletron) or Hel-Fire (Hardmode).
pub fn underworld_mob_yoyo_drop(downed_skeletron: bool, hardmode: bool, seed: u64) -> Option<Item> {
    let roll = mix_seed(seed);
    // 0.25% chance (1 in 400)
    if !roll.is_multiple_of(400) {
        return None;
    }
    if hardmode {
        Some(Item::new(ItemId(3286), 1)) // Hel-Fire
    } else if downed_skeletron {
        Some(Item::new(ItemId(3281), 1)) // Cascade
    } else {
        None
    }
}

/// Opens a fishing crate and returns its contents (ores, bars, potions, coins, bait, and accessories).
pub fn open_crate(crate_id: i32, hardmode: bool, seed: u64) -> Vec<Item> {
    let roll = mix_seed(seed);
    let mut items = Vec::new();

    match crate_id {
        // Wooden Crate (2334) / Pearlwood Crate (3979)
        2334 | 3979 => {
            // Coins: 10 to 50 Silver (1,000 to 5,000 copper)
            items.extend(coins_from_copper(1_000 + (roll % 4_001) as i64));
            // Bait: 1-4 Apprentice (2674) or Journeyman (2675)
            let bait_id = if (roll >> 8).is_multiple_of(3) {
                2675
            } else {
                2674
            };
            items.push(Item::new(ItemId(bait_id), 1 + ((roll >> 12) % 4) as i32));
            // Common pre-HM ores
            let ores = [ItemId(12), ItemId(11), ItemId(14), ItemId(13)]; // Copper, Iron, Silver, Gold
            items.push(Item::new(
                ores[((roll >> 16) % 4) as usize],
                8 + ((roll >> 20) % 15) as i32,
            ));
            // Healing / Mana Potions
            items.push(Item::new(
                ItemId::LESSER_HEALING_POTION,
                2 + ((roll >> 24) % 4) as i32,
            ));
        }
        // Iron Crate (2335) / Mythril Crate (3980)
        2335 | 3980 => {
            // Coins: 50 Silver to 2 Gold (5,000 to 20,000 copper)
            items.extend(coins_from_copper(5_000 + (roll % 15_001) as i64));
            // Bait: Journeyman (2675) or Master (2676)
            let bait_id = if (roll >> 8).is_multiple_of(4) {
                2676
            } else {
                2675
            };
            items.push(Item::new(ItemId(bait_id), 2 + ((roll >> 12) % 4) as i32));
            // Bars
            let bars = [ItemId(20), ItemId(22), ItemId(21), ItemId(19)]; // Copper, Iron, Silver, Gold
            items.push(Item::new(
                bars[((roll >> 16) % 4) as usize],
                4 + ((roll >> 20) % 7) as i32,
            ));
            // Potions
            items.push(Item::new(ItemId(188), 3 + ((roll >> 24) % 5) as i32)); // Healing Potion
        }
        // Golden Crate (2336) / Titanium Crate (3981)
        2336 | 3981 => {
            // Coins: 2 to 10 Gold (20,000 to 100,000 copper)
            items.extend(coins_from_copper(20_000 + (roll % 80_001) as i64));
            // Bait: Master Bait (2676)
            items.push(Item::new(ItemId(2676), 3 + ((roll >> 8) % 5) as i32));
            // Higher tier bars
            let bars = [ItemId(21), ItemId(19)]; // Silver, Gold
            items.push(Item::new(
                bars[((roll >> 16) % 2) as usize],
                8 + ((roll >> 20) % 11) as i32,
            ));
            // Life Crystal (29)
            if (roll >> 24).is_multiple_of(3) {
                items.push(Item::new(ItemId::LIFE_CRYSTAL, 1));
            }
        }
        // Corrupt Crate (3203) / Defiled Crate (3982)
        3203 | 3982 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            items.push(Item::new(
                ItemId::DEMONITE_ORE,
                15 + ((roll >> 8) % 16) as i32,
            ));
            items.push(Item::new(
                ItemId::SHADOW_SCALE,
                5 + ((roll >> 16) % 6) as i32,
            ));
            // Guaranteed 1 Corrupt item
            let corrupt_items = [ItemId(64), ItemId(96), ItemId(800)]; // Vilethorn, Band of Starpower, Ball O' Hurt
            items.push(Item::new(corrupt_items[((roll >> 24) % 3) as usize], 1));
        }
        // Crimson Crate (3204) / Hematic Crate (3983)
        3204 | 3983 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            items.push(Item::new(
                ItemId::CRIMTANE_ORE,
                15 + ((roll >> 8) % 16) as i32,
            ));
            items.push(Item::new(
                ItemId::TISSUE_SAMPLE,
                5 + ((roll >> 16) % 6) as i32,
            ));
            // Guaranteed 1 Crimson item
            let crimson_items = [ItemId(802), ItemId(1256), ItemId(801)]; // The Undertaker, Crimson Rod, The Meatball
            items.push(Item::new(crimson_items[((roll >> 24) % 3) as usize], 1));
        }
        // Dungeon Crate (3205) / Stockade Crate (3984)
        3205 | 3984 => {
            items.extend(coins_from_copper(15_000 + (roll % 25_001) as i64));
            let dungeon_items = [
                ItemId(155),
                ItemId(156),
                ItemId(157),
                ItemId(165),
                ItemId(327),
            ]; // Muramasa, Cobalt Shield, Aqua Scepter, Water Bolt, Shadow Key
            items.push(Item::new(dungeon_items[((roll >> 24) % 5) as usize], 1));
            items.push(Item::new(ItemId(327), 1));
        }
        // Sky Crate (3206) / Azure Crate (3985)
        3206 | 3985 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            let sky_items = [ItemId(65), ItemId(158), ItemId(159)]; // Starfury, Lucky Horseshoe, Shiny Red Balloon
            items.push(Item::new(sky_items[((roll >> 24) % 3) as usize], 1));
        }
        // Hallowed Crate (3207) / Divine Crate (3986)
        3207 | 3986 => {
            items.extend(coins_from_copper(15_000 + (roll % 35_001) as i64));
            items.push(Item::new(ItemId(502), 5 + ((roll >> 8) % 11) as i32)); // Crystal Shard
            items.push(Item::new(ItemId(520), 2 + ((roll >> 16) % 4) as i32)); // Soul of Light
        }
        // Jungle Crate (3208) / Bramble Crate (3987)
        3208 | 3987 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            let jungle_items = [ItemId(212), ItemId(211), ItemId(213)]; // Anklet of the Wind, Feral Claws, Staff of Regrowth
            items.push(Item::new(jungle_items[((roll >> 24) % 3) as usize], 1));
        }
        // Frozen Crate (4405) / Boreal Crate (4406)
        4405 | 4406 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            let frozen_items = [ItemId(670), ItemId(724), ItemId(987)]; // Ice Boomerang, Ice Blade, Blizzard in a Bottle
            items.push(Item::new(frozen_items[((roll >> 24) % 3) as usize], 1));
        }
        // Oasis Crate (4407) / Mirage Crate (4408)
        4407 | 4408 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            let oasis_items = [ItemId(848), ItemId(982), ItemId(4061)]; // Flying Carpet, Sandstorm in a Bottle, Ancient Chisel
            items.push(Item::new(oasis_items[((roll >> 24) % 3) as usize], 1));
        }
        // Obsidian Crate (4877) / Hellstone Crate (4878)
        4877 | 4878 => {
            items.extend(coins_from_copper(15_000 + (roll % 35_001) as i64));
            items.push(Item::new(ItemId(174), 10 + ((roll >> 8) % 15) as i32)); // Hellstone
            let shadow_items = [ItemId(274), ItemId(112), ItemId(218), ItemId(113)]; // Dark Lance, Flower of Fire, Sunfury, Flamelash
            items.push(Item::new(shadow_items[((roll >> 24) % 4) as usize], 1));
        }
        // Ocean Crate (5002) / Seaside Crate (5003)
        5002 | 5003 => {
            items.extend(coins_from_copper(10_000 + (roll % 20_001) as i64));
            let ocean_items = [ItemId(908), ItemId(277), ItemId(187)]; // Water Walking Boots, Trident, Breathing Reed
            items.push(Item::new(ocean_items[((roll >> 24) % 3) as usize], 1));
        }
        _ => {
            items.extend(coins_from_copper(5_000));
            items.push(Item::new(ItemId(2674), 2));
        }
    }

    if hardmode {
        let hm_ores = [ItemId(364), ItemId(1104), ItemId(365), ItemId(1105)]; // Cobalt, Palladium, Mythril, Orichalcum
        items.push(Item::new(
            hm_ores[((roll >> 32) % 4) as usize],
            5 + ((roll >> 40) % 10) as i32,
        ));
    }

    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dungeon_rewards_have_one_matching_palette_and_all_native_placement_definitions() {
        let registry = crate::registry::ItemRegistry::new();
        let mut seen = std::collections::HashSet::new();
        let mut brick_counts = std::collections::HashSet::new();
        for seed in 0..2000 {
            let rewards = evil_boss_dungeon_materials(seed);
            let (tile, walls) = match rewards[0].id.0 {
                134 => (41, [7, 94, 95]),
                137 => (43, [8, 98, 99]),
                139 => (44, [9, 96, 97]),
                _ => panic!("Unknown Dungeon palette"),
            };
            seen.insert(tile);
            brick_counts.insert(rewards[0].stack);
            assert!((500..=600).contains(&rewards[0].stack));
            assert_eq!(
                registry.get(rewards[0].id).unwrap().creates_tile,
                Some(terraria_core::ids::TileId(tile))
            );
            for (reward, wall) in rewards.iter().skip(1).zip(walls) {
                assert!((400..=500).contains(&reward.stack));
                assert_eq!(
                    registry.get(reward.id).unwrap().creates_wall,
                    Some(terraria_core::ids::WallId(wall))
                );
            }
        }
        assert_eq!(seen.len(), 3);
        assert_eq!(brick_counts.len(), 101);
    }

    #[test]
    fn difficulty_coins_preserve_copper_precision_and_bag_value_at_all_difficulty_endpoints() {
        let value = |items: Vec<Item>| {
            items
                .into_iter()
                .map(|i| {
                    i64::from(i.stack)
                        * match i.id.0 {
                            71 => 1,
                            72 => 100,
                            73 => 10_000,
                            74 => 1_000_000,
                            _ => 0,
                        }
                })
                .sum::<i64>()
        };
        for copper in [1, 99, 100, 101, 9999, 10_000, 12_345_678] {
            assert_eq!(value(coins_from_copper(copper)), copper);
        }
        for (factor, multiplier) in [(0.5, 2.5), (2.0, 2.5), (2.5, 2.5), (3.0, 2.5), (4.0, 3.5)] {
            for crimson in [false, true] {
                assert_eq!(
                    value(evil_boss_bag_rewards_for_factor(crimson, factor, 17)),
                    (if crimson { 50_000.0 } else { 800.0 } * multiplier) as i64
                );
            }
        }
    }

    #[test]
    fn boss_bags_always_supply_the_accessory_and_difficulty_material_ranges() {
        for crimson in [false, true] {
            for master in [false, true] {
                for seed in 0..500 {
                    let rewards = evil_boss_bag_rewards(crimson, master, seed);
                    assert_eq!(
                        rewards[0].id,
                        if crimson {
                            ItemId::BRAIN_OF_CONFUSION
                        } else {
                            ItemId::WORM_SCARF
                        }
                    );
                    assert!((if master { 110..=135 } else { 80..=110 }).contains(&rewards[1].stack));
                    assert!((if master { 30..=50 } else { 20..=40 }).contains(&rewards[2].stack));
                }
            }
        }
    }

    #[test]
    fn first_reward_and_all_subsequent_buckets_are_complete() {
        for crimson in [false, true] {
            let first = evil_object_rewards(true, crimson, 4);
            assert_eq!(
                first[0].id,
                if crimson {
                    ItemId::UNDERTAKER
                } else {
                    ItemId::MUSKET
                }
            );
            assert_eq!((first[1].id, first[1].stack), (ItemId::MUSKET_BALL, 100));
            let mut ids = std::collections::HashSet::new();
            for roll in 0..5 {
                let reward = evil_object_rewards(false, crimson, roll);
                assert!(ids.insert(reward[0].id));
                assert_eq!(reward.len(), if roll == 0 { 2 } else { 1 });
            }
        }
        assert_ne!(ItemId::MANA_CRYSTAL, ItemId::BAND_OF_STARPOWER);
    }

    #[test]
    fn eye_of_cthulhu_crimson_vs_corruption_drops_and_bag_parity() {
        for seed in 0..200 {
            let crimson_drops = eye_of_cthulhu_drops(true, seed);
            assert_eq!(crimson_drops[0].id, ItemId::CRIMTANE_ORE);
            assert!((30..=90).contains(&crimson_drops[0].stack));
            assert_eq!(crimson_drops[1].id, ItemId(2171));
            assert!((1..=3).contains(&crimson_drops[1].stack));
            assert!(!crimson_drops.iter().any(|i| i.id == ItemId::UNHOLY_ARROW));
            assert!(!crimson_drops.iter().any(|i| i.id == ItemId::DEMONITE_ORE));
            assert!(!crimson_drops.iter().any(|i| i.id == ItemId::CORRUPT_SEEDS));

            let corrupt_drops = eye_of_cthulhu_drops(false, seed);
            assert_eq!(corrupt_drops[0].id, ItemId::DEMONITE_ORE);
            assert!((30..=90).contains(&corrupt_drops[0].stack));
            assert_eq!(corrupt_drops[1].id, ItemId::CORRUPT_SEEDS);
            assert!((1..=3).contains(&corrupt_drops[1].stack));
            assert_eq!(corrupt_drops[2].id, ItemId::UNHOLY_ARROW);
            assert!((20..=50).contains(&corrupt_drops[2].stack));

            let crimson_bag = open_treasure_bag(ItemId(3319), true, 2.0, seed).unwrap();
            assert_eq!(crimson_bag[0], Item::new(ItemId(3097), 1));
            assert_eq!(crimson_bag[1].id, ItemId::CRIMTANE_ORE);
            assert!((30..=87).contains(&crimson_bag[1].stack));
            assert_eq!(crimson_bag[2].id, ItemId(2171));
            assert!(!crimson_bag.iter().any(|i| i.id == ItemId::UNHOLY_ARROW));

            let corrupt_bag = open_treasure_bag(ItemId(3319), false, 2.0, seed).unwrap();
            assert_eq!(corrupt_bag[0], Item::new(ItemId(3097), 1));
            assert_eq!(corrupt_bag[1].id, ItemId::DEMONITE_ORE);
            assert!((30..=87).contains(&corrupt_bag[1].stack));
            assert_eq!(corrupt_bag[2].id, ItemId::CORRUPT_SEEDS);
            assert_eq!(corrupt_bag[3].id, ItemId::UNHOLY_ARROW);
            assert!((20..=49).contains(&corrupt_bag[3].stack));
        }

        // Evil Boss Treasure Bag Crimson vs Corruption structural parity for identical seeds
        for factor in [2.0, 3.0] {
            for seed in 0..200 {
                let eow = open_treasure_bag(ItemId::EATER_BAG, false, factor, seed).unwrap();
                let boc = open_treasure_bag(ItemId::BRAIN_BAG, true, factor, seed).unwrap();
                assert_eq!(eow[0].id, ItemId::WORM_SCARF);
                assert_eq!(boc[0].id, ItemId::BRAIN_OF_CONFUSION);
                assert_eq!(eow[1].id, ItemId::DEMONITE_ORE);
                assert_eq!(boc[1].id, ItemId::CRIMTANE_ORE);
                assert_eq!(eow[1].stack, boc[1].stack);
                assert_eq!(eow[2].id, ItemId::SHADOW_SCALE);
                assert_eq!(boc[2].id, ItemId::TISSUE_SAMPLE);
                assert_eq!(eow[2].stack, boc[2].stack);
                assert_eq!(
                    eow.iter().any(|i| i.id == ItemId(2111)),
                    boc.iter().any(|i| i.id == ItemId(2104))
                );
                assert_eq!(
                    eow.iter().any(|i| i.id == ItemId(994)),
                    boc.iter().any(|i| i.id == ItemId(3060))
                );
            }
        }
    }

    #[test]
    fn m11_boss_drops_and_treasure_bags_parity() {
        for seed in 0..100 {
            // King Slime
            let ks_drops = king_slime_drops(seed);
            assert_eq!(ks_drops[0].id, ItemId::SOLIDIFIER);
            assert_eq!(ks_drops[1].id, ItemId::LESSER_HEALING_POTION);
            assert!(
                [ItemId::NINJA_HOOD, ItemId::NINJA_SHIRT, ItemId::NINJA_PANTS]
                    .contains(&ks_drops[2].id)
            );
            // Slime Gun and Slime Hook are mutually exclusive
            assert!(
                ks_drops.iter().any(|i| i.id == ItemId::SLIME_GUN)
                    ^ ks_drops.iter().any(|i| i.id == ItemId::SLIME_HOOK)
            );
            // King Slime himself does not emit Gel
            assert!(!ks_drops.iter().any(|i| i.id == ItemId(23)));

            let ks_bag = open_treasure_bag(ItemId::KING_SLIME_BAG, false, 2.0, seed).unwrap();
            assert_eq!(ks_bag[0].id, ItemId::ROYAL_GEL);
            assert_eq!(ks_bag[1].id, ItemId::SOLIDIFIER);
            // 2 distinct Ninja armor pieces
            assert!(
                [ItemId::NINJA_HOOD, ItemId::NINJA_SHIRT, ItemId::NINJA_PANTS]
                    .contains(&ks_bag[2].id)
            );
            assert!(
                [ItemId::NINJA_HOOD, ItemId::NINJA_SHIRT, ItemId::NINJA_PANTS]
                    .contains(&ks_bag[3].id)
            );
            assert_ne!(ks_bag[2].id, ks_bag[3].id);
            // Slime Gun and Slime Hook are mutually exclusive in bag
            assert!(
                ks_bag.iter().any(|i| i.id == ItemId::SLIME_GUN)
                    ^ ks_bag.iter().any(|i| i.id == ItemId::SLIME_HOOK)
            );

            let ks_master = king_slime_master_drops(seed);
            assert_eq!(ks_master[0].id, ItemId::KING_SLIME_RELIC);

            // Queen Bee
            let qb_drops = queen_bee_drops(seed);
            assert_eq!(qb_drops[0].id, ItemId::BEE_WAX);
            assert!((16..=26).contains(&qb_drops[0].stack));
            assert_eq!(qb_drops[1].id, ItemId(188)); // Healing Potion
            assert_eq!(qb_drops[2].id, ItemId::BOTTLED_HONEY);
            assert!(
                [ItemId::BEE_GUN, ItemId::BEE_KEEPER, ItemId::THE_BEES_KNEES]
                    .contains(&qb_drops[3].id)
            );

            let qb_bag = open_treasure_bag(ItemId::QUEEN_BEE_BAG, false, 2.0, seed).unwrap();
            assert_eq!(qb_bag[0].id, ItemId::HIVE_PACK);
            assert_eq!(qb_bag[1].id, ItemId::BEE_WAX);
            assert!((17..=30).contains(&qb_bag[1].stack));
            assert_eq!(qb_bag[2].id, ItemId(188));
            assert_eq!(qb_bag[3].id, ItemId::BOTTLED_HONEY);
            assert!(
                [ItemId::BEE_GUN, ItemId::BEE_KEEPER, ItemId::THE_BEES_KNEES]
                    .contains(&qb_bag[4].id)
            );

            let qb_master = queen_bee_master_drops(seed);
            assert_eq!(qb_master[0].id, ItemId::QUEEN_BEE_RELIC);

            // Deerclops
            let dc_drops = deerclops_drops(seed);
            assert_eq!(dc_drops[0].id, ItemId(188));
            assert!([
                ItemId::PEW_MATIC_HORN,
                ItemId::WEATHER_PAIN,
                ItemId::HOUNDIUS_SHOOTIUS,
                ItemId::LUCY_THE_AXE,
            ]
            .contains(&dc_drops[1].id));

            let dc_bag = open_treasure_bag(ItemId::DEERCLOPS_BAG, false, 2.0, seed).unwrap();
            assert_eq!(dc_bag[0].id, ItemId::BONE_HELM);
            assert_eq!(dc_bag[1].id, ItemId(188));
            assert!([
                ItemId::PEW_MATIC_HORN,
                ItemId::WEATHER_PAIN,
                ItemId::HOUNDIUS_SHOOTIUS,
                ItemId::LUCY_THE_AXE,
            ]
            .contains(&dc_bag[2].id));

            let dc_master = deerclops_master_drops(seed);
            assert_eq!(dc_master[0].id, ItemId::DEERCLOPS_RELIC);

            // Skeletron
            let sk_drops = skeletron_drops(seed);
            assert_eq!(sk_drops[0].id, ItemId::LESSER_HEALING_POTION);

            let sk_bag = open_treasure_bag(ItemId::SKELETRON_BAG, false, 2.0, seed).unwrap();
            assert_eq!(sk_bag[0].id, ItemId(3245)); // Bone Glove
            assert_eq!(sk_bag[1].id, ItemId::LESSER_HEALING_POTION);

            let sk_master = skeletron_master_drops(seed);
            assert_eq!(sk_master[0].id, ItemId::SKELETRON_RELIC);
        }
    }

    #[test]
    fn m12_wall_of_flesh_drops_and_bag_parity() {
        for seed in 0..100 {
            let wof_drops = wall_of_flesh_drops(seed);
            assert_eq!(wof_drops[0].id, ItemId(367)); // Pwnhammer
            assert_eq!(wof_drops[1].id, ItemId(188)); // Healing Potion
            assert!(
                [ItemId(426), ItemId(434), ItemId(514), ItemId(4912)].contains(&wof_drops[2].id)
            );
            assert!(
                [ItemId(490), ItemId(489), ItemId(491), ItemId(2998)].contains(&wof_drops[3].id)
            );

            // Wall of Flesh Bag (both 3324 and 3330)
            for bag_id in [3324, 3330] {
                let bag = open_treasure_bag(ItemId(bag_id), false, 2.0, seed).unwrap();
                assert_eq!(bag[0].id, ItemId(3335)); // Demon Heart (guaranteed in Expert/Master)
                assert_eq!(bag[1].id, ItemId(367)); // Pwnhammer (guaranteed)
                assert_eq!(bag[2].id, ItemId(188)); // Healing Potion
                assert!([ItemId(426), ItemId(434), ItemId(514), ItemId(4912)].contains(&bag[3].id));
                assert!([ItemId(490), ItemId(489), ItemId(491), ItemId(2998)].contains(&bag[4].id));
            }

            let master = wall_of_flesh_master_drops(seed);
            assert_eq!(master[0].id, ItemId(4930)); // WoF Relic
        }
    }

    #[test]
    fn test_underworld_mob_drops() {
        // Voodoo Demon guaranteed Voodoo Doll (267)
        let voodoo_drops = underworld_demon_drops(true, 42);
        assert_eq!(voodoo_drops[0].id, ItemId(267));

        // Normal Demon does not drop Voodoo Doll
        let normal_demon = underworld_demon_drops(false, 42);
        assert!(!normal_demon.iter().any(|i| i.id == ItemId(267)));

        // Demon Scythe drops over seeds
        let mut scythe_found = false;
        for seed in 0..500 {
            let drops = underworld_demon_drops(false, seed);
            if drops.iter().any(|i| i.id == ItemId(272)) {
                scythe_found = true;
                break;
            }
        }
        assert!(scythe_found, "Demon Scythe should drop from demons");

        // Fire Imp drops Obsidian Rose (1323)
        let mut rose_found = false;
        for seed in 0..500 {
            let drops = underworld_fire_imp_drops(seed);
            if drops.iter().any(|i| i.id == ItemId(1323)) {
                rose_found = true;
                break;
            }
        }
        assert!(rose_found, "Obsidian Rose should drop from Fire Imp");

        // Hellbat drops Magma Stone (1322)
        let mut stone_found = false;
        for seed in 0..500 {
            let drops = underworld_hellbat_drops(seed);
            if drops.iter().any(|i| i.id == ItemId(1322)) {
                stone_found = true;
                break;
            }
        }
        assert!(stone_found, "Magma Stone should drop from Hellbat");

        // Underworld yoyo drop: Cascade post-skeletron pre-hardmode, Hel-Fire in hardmode
        let mut cascade_found = false;
        let mut helfire_found = false;
        for seed in 0..2000 {
            if let Some(item) = underworld_mob_yoyo_drop(true, false, seed) {
                assert_eq!(item.id, ItemId(3281)); // Cascade
                cascade_found = true;
            }
            if let Some(item) = underworld_mob_yoyo_drop(true, true, seed) {
                assert_eq!(item.id, ItemId(3286)); // Hel-Fire
                helfire_found = true;
            }
        }
        assert!(
            cascade_found,
            "Cascade should drop in Pre-Hardmode post-Skeletron"
        );
        assert!(helfire_found, "Hel-Fire should drop in Hardmode");
    }

    #[test]
    fn test_fishing_crates_opening() {
        // Wooden Crate gives bait, coins, ores, potions
        let wooden = open_crate(2334, false, 123);
        assert!(!wooden.is_empty());
        assert!(wooden.iter().any(|i| i.id.0 == 2674 || i.id.0 == 2675)); // Bait

        // Iron Crate gives bars, potions, coins
        let iron = open_crate(2335, false, 456);
        assert!(!iron.is_empty());
        assert!(iron.iter().any(|i| [20, 22, 21, 19].contains(&i.id.0))); // Bars

        // Golden Crate gives Master Bait and coins
        let golden = open_crate(2336, false, 789);
        assert!(!golden.is_empty());
        assert!(golden.iter().any(|i| i.id == ItemId(2676))); // Master Bait

        // Biome Crates
        let corrupt = open_crate(3203, false, 100);
        assert!(corrupt.iter().any(|i| i.id == ItemId::DEMONITE_ORE));
        assert!(corrupt.iter().any(|i| i.id == ItemId::SHADOW_SCALE));

        let crimson = open_crate(3204, false, 200);
        assert!(crimson.iter().any(|i| i.id == ItemId::CRIMTANE_ORE));
        assert!(crimson.iter().any(|i| i.id == ItemId::TISSUE_SAMPLE));

        let dungeon = open_crate(3205, false, 300);
        assert!(dungeon.iter().any(|i| i.id == ItemId(327)));

        let jungle = open_crate(3208, false, 400);
        assert!(jungle.iter().any(|i| [212, 211, 213].contains(&i.id.0)));

        let sky = open_crate(3206, false, 500);
        assert!(sky.iter().any(|i| [65, 158, 159].contains(&i.id.0)));

        let frozen = open_crate(4405, false, 600);
        assert!(frozen.iter().any(|i| [670, 724, 987].contains(&i.id.0)));

        let oasis = open_crate(4407, false, 700);
        assert!(oasis.iter().any(|i| [848, 982, 4061].contains(&i.id.0)));

        let obsidian = open_crate(4877, false, 800);
        assert!(obsidian.iter().any(|i| i.id == ItemId(174))); // Hellstone

        let ocean = open_crate(5002, false, 900);
        assert!(ocean.iter().any(|i| [908, 277, 187].contains(&i.id.0)));

        // Hardmode crates yield extra Hardmode ores
        let hm_crate = open_crate(3979, true, 1234);
        assert!(hm_crate
            .iter()
            .any(|i| [364, 1104, 365, 1105].contains(&i.id.0)));
    }

    #[test]
    fn test_m15_boss_drops_and_treasure_bags() {
        for seed in 0..100 {
            // 1. The Twins
            let twins = the_twins_drops(seed);
            assert!(twins.iter().any(|i| i.id == ItemId(499))); // Greater Healing Potion
            assert!(twins.iter().any(|i| i.id == ItemId(548))); // Soul of Sight
            assert!(twins.iter().any(|i| i.id == ItemId(1225))); // Hallowed Bar
            let twins_bag = open_treasure_bag(ItemId(3325), false, 2.0, seed).unwrap();
            assert_eq!(twins_bag[0].id, ItemId(3354)); // Mechanical Wheel Piece (guaranteed Expert)
            assert!(twins_bag.iter().any(|i| i.id == ItemId(548)));
            assert!(twins_bag.iter().any(|i| i.id == ItemId(1225)));
            let twins_master = the_twins_master_drops(seed);
            assert_eq!(twins_master[0].id, ItemId(4934)); // The Twins Relic

            // 2. The Destroyer
            let destroyer = the_destroyer_drops(seed);
            assert!(destroyer.iter().any(|i| i.id == ItemId(499)));
            assert!(destroyer.iter().any(|i| i.id == ItemId(547))); // Soul of Might
            assert!(destroyer.iter().any(|i| i.id == ItemId(1225))); // Hallowed Bar
            let destroyer_bag = open_treasure_bag(ItemId(3326), false, 2.0, seed).unwrap();
            assert_eq!(destroyer_bag[0].id, ItemId(3355)); // Mechanical Wagon Piece (guaranteed Expert)
            assert!(destroyer_bag.iter().any(|i| i.id == ItemId(547)));
            assert!(destroyer_bag.iter().any(|i| i.id == ItemId(1225)));
            let destroyer_master = the_destroyer_master_drops(seed);
            assert_eq!(destroyer_master[0].id, ItemId(4935)); // The Destroyer Relic

            // 3. Skeletron Prime
            let prime = skeletron_prime_drops(seed);
            assert!(prime.iter().any(|i| i.id == ItemId(499)));
            assert!(prime.iter().any(|i| i.id == ItemId(549))); // Soul of Fright
            assert!(prime.iter().any(|i| i.id == ItemId(1225))); // Hallowed Bar
            let prime_bag = open_treasure_bag(ItemId(3327), false, 2.0, seed).unwrap();
            assert_eq!(prime_bag[0].id, ItemId(3356)); // Mechanical Battery Piece (guaranteed Expert)
            assert!(prime_bag.iter().any(|i| i.id == ItemId(549)));
            assert!(prime_bag.iter().any(|i| i.id == ItemId(1225)));
            let prime_master = skeletron_prime_master_drops(seed);
            assert_eq!(prime_master[0].id, ItemId(4936)); // Skeletron Prime Relic

            // 4. Plantera
            let plantera = plantera_drops(seed);
            assert_eq!(plantera[0].id, ItemId(1141)); // Temple Key (guaranteed)
            assert!(plantera.iter().any(|i| i.id == ItemId(499)));
            assert!(plantera
                .iter()
                .any(|i| [758, 1254, 1255, 1295, 1296, 1297, 3018].contains(&i.id.0)));
            let plantera_bag = open_treasure_bag(ItemId(3328), false, 2.0, seed).unwrap();
            assert_eq!(plantera_bag[0].id, ItemId(3337)); // Spore Sac (guaranteed Expert)
            assert_eq!(plantera_bag[1].id, ItemId(1141)); // Temple Key (guaranteed)
            assert!(plantera_bag
                .iter()
                .any(|i| [758, 1254, 1255, 1295, 1296, 1297, 3018].contains(&i.id.0)));
            let plantera_master = plantera_master_drops(seed);
            assert_eq!(plantera_master[0].id, ItemId(4937)); // Plantera Relic

            // 5. Golem
            let golem = golem_drops(seed);
            assert_eq!(golem[0].id, ItemId(2218)); // Beetle Husk (guaranteed)
            assert!(golem.iter().any(|i| i.id == ItemId(499)));
            assert!(golem
                .iter()
                .any(|i| [1299, 1258, 1122, 865, 864, 1294, 1259, 1298].contains(&i.id.0)));
            let golem_bag = open_treasure_bag(ItemId(3329), false, 2.0, seed).unwrap();
            assert_eq!(golem_bag[0].id, ItemId(3336)); // Shiny Stone (guaranteed Expert)
            assert_eq!(golem_bag[1].id, ItemId(2218)); // Beetle Husk (guaranteed)
            assert!(golem_bag
                .iter()
                .any(|i| [1299, 1258, 1122, 865, 864, 1294, 1259, 1298].contains(&i.id.0)));
            let golem_master = golem_master_drops(seed);
            assert_eq!(golem_master[0].id, ItemId(4938)); // Golem Relic

            // 6. Duke Fishron
            let fishron = duke_fishron_drops(seed);
            assert!(fishron.iter().any(|i| i.id == ItemId(499)));
            assert!(fishron
                .iter()
                .any(|i| [2611, 2624, 2622, 2621, 2623].contains(&i.id.0)));
            let fishron_bag = open_treasure_bag(ItemId(3331), false, 2.0, seed).unwrap();
            assert_eq!(fishron_bag[0].id, ItemId(3334)); // Shrimpy Truffle (guaranteed Expert)
            assert!(fishron_bag
                .iter()
                .any(|i| [2611, 2624, 2622, 2621, 2623].contains(&i.id.0)));
            let fishron_master = duke_fishron_master_drops(seed);
            assert_eq!(fishron_master[0].id, ItemId(4939)); // Duke Fishron Relic

            // 7. Moon Lord
            let ml = moon_lord_drops(seed);
            assert_eq!(ml[0].id, ItemId(3384)); // Portal Gun (guaranteed)
            assert_eq!(ml[1].id, ItemId(3460)); // Luminite (guaranteed)
            assert!(ml
                .iter()
                .any(|i| [3063, 3065, 3287, 1553, 3930, 3541, 3542, 3540, 3539].contains(&i.id.0)));
            let ml_bag = open_treasure_bag(ItemId(3332), false, 2.0, seed).unwrap();
            assert_eq!(ml_bag[0].id, ItemId(3339)); // Gravity Globe (guaranteed Expert)
            assert_eq!(ml_bag[1].id, ItemId(3338)); // Suspicious Looking Tentacle (guaranteed Expert)
            assert_eq!(ml_bag[2].id, ItemId(4954)); // Celestial Starboard (guaranteed Expert)
            assert_eq!(ml_bag[3].id, ItemId(3384)); // Portal Gun (guaranteed)
            assert_eq!(ml_bag[4].id, ItemId(3460)); // Luminite (guaranteed)
            assert!(ml_bag
                .iter()
                .any(|i| [3063, 3065, 3287, 1553, 3930, 3541, 3542, 3540, 3539].contains(&i.id.0)));
            let ml_master = moon_lord_master_drops(seed);
            assert_eq!(ml_master[0].id, ItemId(4942)); // Moon Lord Relic
        }
    }
}
