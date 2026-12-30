//! Town NPC systems for Goblin Tinkerer, Bound Goblin, Witch Doctor, Wizard, Guide Voodoo Doll,
//! Mechanic, Bound Mechanic, Angler, Sleeping Angler, and 1.4.5.0 Homeless Arrival/Night Leaving.
//!
//! Provides spawning eligibility checks, rescue transformations, Reforge service integration,
//! housing/shop conditions, fishing quest progression, and boss summoning triggers matching Terraria v1.4.5.0 parity.

use crate::npc::Npc;
use terraria_core::ids::{ItemId, NpcId};
use terraria_core::prelude::{EntityId, WorldPos};
use terraria_items::item::Item;
use terraria_items::shop::{ShopConditions, ShopItem};
pub use terraria_world::pylons::{PylonBiome, PylonKind};

/// Bound Goblin (`105`) spawns bound in the Cavern layer after the Goblin Army is defeated.
#[inline]
pub fn can_spawn_bound_goblin(downed_goblins: bool, pos: WorldPos, rock_layer: f32) -> bool {
    downed_goblins && pos.y() >= rock_layer * 16.0
}

/// Bound Goblin (`105`) full spawn condition including world persistence `saved_goblin`.
/// Once rescued, the Bound Goblin never spawns again.
#[inline]
pub fn can_spawn_bound_goblin_full(
    saved_goblin: bool,
    downed_goblins: bool,
    pos: WorldPos,
    rock_layer: f32,
) -> bool {
    !saved_goblin && downed_goblins && pos.y() >= rock_layer * 16.0
}

/// Goblin Tinkerer (`107`) moves into valid vacant housing once freed/rescued (`saved_goblin == true`).
#[inline]
pub fn can_goblin_tinkerer_arrive(
    saved_goblin: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    saved_goblin
        && has_vacant_house
        && !active_npcs
            .iter()
            .any(|n| n.npc_type == NpcId::GOBLIN_TINKERER && n.active && n.hp > 0)
}

/// Witch Doctor (`228`) moves into valid vacant housing after Queen Bee is defeated (`downed_queen_bee == true`).
#[inline]
pub fn can_witch_doctor_arrive(
    downed_queen_bee: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    downed_queen_bee
        && has_vacant_house
        && !active_npcs
            .iter()
            .any(|n| n.npc_type == NpcId::WITCH_DOCTOR && n.active && n.hp > 0)
}

/// Wizard (`108`) moves into valid vacant housing during Hardmode once freed/rescued (`saved_wizard == true`).
#[inline]
pub fn can_wizard_arrive(
    hardmode: bool,
    saved_wizard: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    hardmode
        && saved_wizard
        && has_vacant_house
        && !active_npcs
            .iter()
            .any(|n| n.npc_type == NpcId(108) && n.active && n.hp > 0)
}

/// Bound Wizard (`106`) spawns bound in the Cavern layer during Hardmode before being rescued.
#[inline]
pub fn can_spawn_bound_wizard(
    hardmode: bool,
    saved_wizard: bool,
    pos: WorldPos,
    rock_layer: f32,
) -> bool {
    hardmode && !saved_wizard && pos.y() >= rock_layer * 16.0
}

/// Rescues a Bound Wizard (`106`), transforming him into the Wizard (`108`).
/// Returns `true` if transformed, or `false` if the NPC was not a Bound Wizard.
#[inline]
pub fn rescue_bound_wizard(npc: &mut Npc) -> bool {
    if npc.npc_type == NpcId(106) {
        npc.npc_type = NpcId(108);
        npc.name = "Wizard".to_string();
        npc.damage = 10;
        npc.homeless = true;
        true
    } else {
        false
    }
}

/// Bound Mechanic (`123`) spawns in the Dungeon after Skeletron is defeated (`downed_skeletron`).
#[inline]
pub fn can_spawn_bound_mechanic(
    downed_skeletron: bool,
    saved_mechanic: bool,
    in_dungeon: bool,
) -> bool {
    downed_skeletron && !saved_mechanic && in_dungeon
}

/// Mechanic (`124`) moves into valid vacant housing once freed/rescued (`saved_mechanic == true`).
#[inline]
pub fn can_mechanic_arrive(
    saved_mechanic: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    saved_mechanic
        && has_vacant_house
        && !active_npcs
            .iter()
            .any(|n| n.npc_type == NpcId(124) && n.active && n.hp > 0)
}

/// Rescues a Bound Mechanic (`123`), transforming her into the Mechanic (`124`).
/// Returns `true` if transformed, or `false` if the NPC was not a Bound Mechanic.
#[inline]
pub fn rescue_bound_mechanic(npc: &mut Npc) -> bool {
    if npc.npc_type == NpcId(123) {
        npc.npc_type = NpcId(124);
        npc.name = "Mechanic".to_string();
        npc.damage = 10;
        npc.homeless = true;
        true
    } else {
        false
    }
}

/// Sleeping Angler (`376`) spawns on an Ocean beach before being awakened.
#[inline]
pub fn can_spawn_sleeping_angler(saved_angler: bool, in_ocean: bool) -> bool {
    !saved_angler && in_ocean
}

/// Angler (`369`) moves into valid vacant housing once awakened (`saved_angler == true`).
#[inline]
pub fn can_angler_arrive(saved_angler: bool, active_npcs: &[Npc], has_vacant_house: bool) -> bool {
    saved_angler
        && has_vacant_house
        && !active_npcs
            .iter()
            .any(|n| n.npc_type == NpcId(369) && n.active && n.hp > 0)
}

/// Rescues / awakens a Sleeping Angler (`376`), transforming him into the Angler (`369`).
/// Returns `true` if transformed, or `false` if the NPC was not a Sleeping Angler.
#[inline]
pub fn rescue_sleeping_angler(npc: &mut Npc) -> bool {
    if npc.npc_type == NpcId(376) {
        npc.npc_type = NpcId(369);
        npc.name = "Angler".to_string();
        npc.damage = 0;
        npc.homeless = true;
        true
    } else {
        false
    }
}

/// Completes the daily fishing quest for the Angler, advancing the quest counter.
///
/// In vanilla Terraria, the Angler accepts at most one quest fish per calendar day.
#[inline]
pub fn complete_angler_quest(
    angler_quests_finished: &mut i32,
    quest_available_today: bool,
) -> bool {
    if quest_available_today {
        *angler_quests_finished += 1;
        true
    } else {
        false
    }
}

/// Determines if an eligible Town NPC can arrive without housing today under Terraria v1.4.5.0 parity.
///
/// Under Terraria 1.4.5.0:
/// - Only one eligible villager may arrive without housing per day (`!homeless_arrival_used_today`).
/// - Arrivals only occur during daytime (`is_daytime`).
/// - The villager must fulfill their specific unlock/arrival criteria (`meets_unlock_criteria`).
/// - The villager must not already be present and active in the world (`!is_already_present`).
#[inline]
pub fn can_arrive_homeless_today(
    is_daytime: bool,
    homeless_arrival_used_today: bool,
    meets_unlock_criteria: bool,
    is_already_present: bool,
) -> bool {
    is_daytime && !homeless_arrival_used_today && meets_unlock_criteria && !is_already_present
}

/// Checks whether a specific Town NPC can arrive homeless given the active NPC list under v1.4.5.0 parity.
#[inline]
pub fn can_npc_arrive_homeless(
    npc_type: NpcId,
    is_daytime: bool,
    homeless_arrival_used_today: bool,
    meets_unlock_criteria: bool,
    active_npcs: &[Npc],
) -> bool {
    let is_already_present = active_npcs
        .iter()
        .any(|n| n.npc_type == npc_type && n.active && n.hp > 0);
    can_arrive_homeless_today(
        is_daytime,
        homeless_arrival_used_today,
        meets_unlock_criteria,
        is_already_present,
    )
}

/// Determines whether a Town NPC should leave the world at nightfall under Terraria v1.4.5.0 parity.
///
/// Under 1.4.5.0, villagers who arrived without housing (or lost their housing) leave at night
/// if they still lack a valid home (`homeless == true` or `home_tile.is_none()`).
#[inline]
pub fn should_homeless_villager_leave_at_night(is_daytime: bool, npc: &Npc) -> bool {
    !is_daytime
        && npc.town_npc
        && (npc.homeless || npc.home_tile.is_none())
        && npc.active
        && npc.hp > 0
}

/// Scalar flag version of the night-leaving check for convenience in decoupled loops.
#[inline]
pub fn should_homeless_leave_at_night(
    is_daytime: bool,
    is_town_npc: bool,
    is_homeless: bool,
) -> bool {
    !is_daytime && is_town_npc && is_homeless
}

/// Process nightfall departure for all homeless Town NPCs:
/// Marks departing NPCs with `active = false` and `homeless_despawn = true`.
/// Returns the number of villagers who departed.
pub fn evict_homeless_villagers_at_night(active_npcs: &mut [Npc], is_daytime: bool) -> usize {
    if is_daytime {
        return 0;
    }
    let mut evicted = 0;
    for npc in active_npcs.iter_mut() {
        if should_homeless_villager_leave_at_night(is_daytime, npc) {
            npc.active = false;
            npc.homeless_despawn = true;
            evicted += 1;
        }
    }
    evicted
}

/// Constant for the Guide Voodoo Doll item ID (`267`).
pub const ITEM_GUIDE_VOODOO_DOLL: ItemId = ItemId(267);

/// Checks whether sacrificing a Guide Voodoo Doll (`267`) in lava summons the Wall of Flesh.
///
/// In Terraria parity:
/// - Must be dropped/submerged in lava located within the Underworld (`in_underworld_lava == true`).
/// - The Guide (`22`) must be currently alive (`guide_alive == true`).
///   If both conditions are met, returns `true` (signaling Wall of Flesh spawn and Guide death).
#[inline]
pub fn try_voodoo_doll_summon(guide_alive: bool, in_underworld_lava: bool) -> bool {
    guide_alive && in_underworld_lava
}

/// Returns whether the Guide (`22`) is currently alive among the active NPCs.
#[inline]
pub fn is_guide_alive(active_npcs: &[Npc]) -> bool {
    active_npcs
        .iter()
        .any(|n| n.npc_type == NpcId::GUIDE && n.active && n.hp > 0)
}

/// Sacrifices the Guide for the Wall of Flesh summon:
/// If Guide is alive and the doll is submerged in Underworld lava, kills the Guide
/// (`hp = 0`, `active = false`) and returns `true` to signal the Wall of Flesh spawn.
pub fn sacrifice_guide_for_voodoo_summon(
    active_npcs: &mut [Npc],
    in_underworld_lava: bool,
) -> bool {
    let guide_alive = is_guide_alive(active_npcs);
    if !try_voodoo_doll_summon(guide_alive, in_underworld_lava) {
        return false;
    }

    for n in active_npcs.iter_mut() {
        if n.npc_type == NpcId::GUIDE && n.active && n.hp > 0 {
            n.hp = 0;
            n.active = false;
        }
    }
    true
}

/// Returns whether the specified NPC provides the Terraria Reforge service.
/// Reforging is provided exclusively by the Goblin Tinkerer (`NpcId(107)`).
#[inline]
pub fn is_reforge_service_provider(npc_type: NpcId) -> bool {
    npc_type == NpcId::GOBLIN_TINKERER
}

pub fn goblin_reforge_price(item: &Item, base_value: i32, happiness_mult: f32) -> Option<i64> {
    use terraria_items::reforge::{determine_prefix_pool, reforge_cost};
    (item.stack == 1
        && base_value > 0
        && determine_prefix_pool(item.id)
            .available_reforges(item.prefix)
            .next()
            .is_some())
    .then(|| reforge_cost(base_value, item.prefix, happiness_mult))
}

/// Executes an authentic item reforge through the Goblin Tinkerer:
/// - Verifies that the service provider is Goblin Tinkerer (`107`).
/// - Calculates reforge cost matching vanilla formula: `floor(floor(base_value * value_multiplier) / 3) * happiness_multiplier`.
/// - Verifies that player has sufficient funds and the item belongs to a valid reforge pool.
/// - Rolls a new prefix from the item's legitimate pool using `roll_reforge_prefix`.
/// - Deducts the fee from `player_coins`, updates `item.prefix`, and returns the fee in copper coins.
pub fn goblin_tinkerer_reforge(
    npc_type: NpcId,
    item: &mut Item,
    base_value: i32,
    player_coins: &mut i64,
    seed: u64,
    happiness_mult: f32,
) -> Result<i64, &'static str> {
    if !is_reforge_service_provider(npc_type) {
        return Err("Only the Goblin Tinkerer provides reforge services");
    }
    let cost =
        goblin_reforge_price(item, base_value, happiness_mult).ok_or("Item cannot be reforged")?;
    if *player_coins < cost {
        return Err("Not enough coins to reforge");
    }
    let new_prefix = terraria_items::reforge::roll_reforge_prefix(item.id, item.prefix, seed);
    if new_prefix == 0 {
        return Err("Item cannot be reforged");
    }
    *player_coins -= cost;
    item.prefix = new_prefix;
    Ok(cost)
}

/// Returns the Witch Doctor's inventory for the given world/biome conditions.
/// In pre-Hardmode, sells Blowgun (5G) and Imbuing Station (7G).
/// At night, sells the Pygmy Necklace (20G), independent of biome.
pub fn witch_doctor_shop_stock(conditions: &ShopConditions) -> Vec<ShopItem> {
    terraria_items::shop::get_npc_shop_inventory_with_conditions(NpcId::WITCH_DOCTOR, conditions)
}

/// Returns the Goblin Tinkerer's inventory: Rocket Boots (5G), Ruler (1G),
/// Tinkerer's Workshop (10G), Grappling Hook (2G), Toolbelt (10G), Spiky Ball (80C).
pub fn goblin_tinkerer_shop_stock(conditions: &ShopConditions) -> Vec<ShopItem> {
    terraria_items::shop::get_npc_shop_inventory_with_conditions(NpcId::GOBLIN_TINKERER, conditions)
}

// -----------------------------------------------------------------------------
// Mechanic Shop & Dialogue Parity (v1.4.5.0)
// -----------------------------------------------------------------------------

pub const ITEM_RED_WRENCH: ItemId = ItemId(509);
pub const ITEM_BLUE_WRENCH: ItemId = ItemId(850);
pub const ITEM_GREEN_WRENCH: ItemId = ItemId(851);
pub const ITEM_YELLOW_WRENCH: ItemId = ItemId(3612);
pub const ITEM_WIRE_CUTTER: ItemId = ItemId(510);
pub const ITEM_WIRE: ItemId = ItemId(530);
pub const ITEM_LEVER: ItemId = ItemId(532);
pub const ITEM_SWITCH: ItemId = ItemId(531);
pub const ITEM_RED_PRESSURE_PLATE: ItemId = ItemId(529);
pub const ITEM_GREEN_PRESSURE_PLATE: ItemId = ItemId(541);
pub const ITEM_GRAY_PRESSURE_PLATE: ItemId = ItemId(542);
pub const ITEM_BROWN_PRESSURE_PLATE: ItemId = ItemId(543);
pub const ITEM_BLUE_PRESSURE_PLATE: ItemId = ItemId(852);
pub const ITEM_YELLOW_PRESSURE_PLATE: ItemId = ItemId(853);
pub const ITEM_ACTUATOR: ItemId = ItemId(849);
pub const ITEM_INLET_PUMP: ItemId = ItemId(581);
pub const ITEM_OUTLET_PUMP: ItemId = ItemId(582);
pub const ITEM_1_SECOND_TIMER: ItemId = ItemId(583);
pub const ITEM_3_SECOND_TIMER: ItemId = ItemId(584);
pub const ITEM_5_SECOND_TIMER: ItemId = ItemId(585);

/// Returns the Mechanic's shop inventory matching Terraria parity:
/// Red/Blue/Green/Yellow Wrenches, Wire, Wire Cutter, Actuator, Lever, Switch,
/// Pressure Plates, Inlet/Outlet Pumps, 1/3/5-Second Timers, Mechanic's Fishing Rod,
/// and Teleporter in Hardmode.
pub fn mechanic_shop_stock(conditions: &ShopConditions) -> Vec<ShopItem> {
    terraria_items::shop::get_npc_shop_inventory_with_conditions(NpcId(124), conditions)
}

/// Returns authentic vanilla rescue dialogue for the Bound Mechanic when freed.
pub fn mechanic_rescue_dialogue(seed: u64) -> &'static str {
    const DIALOGUES: &[&str] = &[
        "Thanks! It was only a matter of time before they tied me up and fed me to a man-eating plant.",
        "Oh, thank goodness! I thought I was going to be trapped here forever.",
        "Don't suppose you have any wire on you? No? Well, thanks anyway.",
        "I was starting to think nobody was coming. Thanks for the save!",
        "Whew, thank you! Now if only I could find my tools...",
    ];
    DIALOGUES[(seed as usize) % DIALOGUES.len()]
}

// -----------------------------------------------------------------------------
// Angler Quest Fish, Reward Tables & Dialogue Parity (v1.4.5.0)
// -----------------------------------------------------------------------------

pub const ITEM_FUZZY_CARROT: ItemId = ItemId(2424);
pub const ITEM_ANGLER_HAT: ItemId = ItemId(2367);
pub const ITEM_ANGLER_VEST: ItemId = ItemId(2368);
pub const ITEM_ANGLER_PANTS: ItemId = ItemId(2369);
pub const ITEM_GOLDEN_FISHING_ROD: ItemId = ItemId(2294);
pub const ITEM_MASTER_BAIT: ItemId = ItemId(2676);
pub const ITEM_JOURNEYMAN_BAIT: ItemId = ItemId(2675);
pub const ITEM_APPRENTICE_BAIT: ItemId = ItemId(2674);
pub const ITEM_FISHING_POTION: ItemId = ItemId(2354);
pub const ITEM_SONAR_POTION: ItemId = ItemId(2355);
pub const ITEM_CRATE_POTION: ItemId = ItemId(2356);
pub const ITEM_WOODEN_CRATE: ItemId = ItemId(2334);
pub const ITEM_IRON_CRATE: ItemId = ItemId(2335);
pub const ITEM_GOLDEN_CRATE: ItemId = ItemId(2336);

/// Returns authentic vanilla wake-up dialogue for the Sleeping Angler when awakened.
pub fn angler_rescue_dialogue(seed: u64) -> &'static str {
    const DIALOGUES: &[&str] = &[
        "Huh? What? Who are you? Leave me alone, I was having a good nap!",
        "What do you want? Go away, you're scaring the fish!",
        "Are you here to serve me? No? Then get lost!",
        "Ugh, fine, I'll stay at your town. But you'd better do whatever I say!",
        "Who woke me up?! You'd better have some good bait to make up for this!",
    ];
    DIALOGUES[(seed as usize) % DIALOGUES.len()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestFish {
    pub item_id: ItemId,
    pub name: &'static str,
    pub biome: &'static str,
    pub description: &'static str,
}

pub const QUEST_FISH_POOL: &[QuestFish] = &[
    QuestFish {
        item_id: ItemId(2450),
        name: "Amanita Fungifin",
        biome: "Glowing Mushroom",
        description: "Found in glowing mushroom biomes.",
    },
    QuestFish {
        item_id: ItemId(2451),
        name: "Angelfish",
        biome: "Sky",
        description: "Found in floating islands in the sky.",
    },
    QuestFish {
        item_id: ItemId(2452),
        name: "Batfish",
        biome: "Underground",
        description: "Found in underground caverns.",
    },
    QuestFish {
        item_id: ItemId(2457),
        name: "Bonefish",
        biome: "Underground",
        description: "Found swimming in subterranean caverns.",
    },
    QuestFish {
        item_id: ItemId(2458),
        name: "Bunnyfish",
        biome: "Surface",
        description: "Found swimming in surface ponds.",
    },
    QuestFish {
        item_id: ItemId(2459),
        name: "Catfish",
        biome: "Jungle",
        description: "Found in surface waters of the Jungle.",
    },
    QuestFish {
        item_id: ItemId(2461),
        name: "Cloudfish",
        biome: "Sky",
        description: "Found in high altitude cloud lakes.",
    },
    QuestFish {
        item_id: ItemId(2462),
        name: "Clownfish",
        biome: "Ocean",
        description: "Found swimming in ocean waters.",
    },
    QuestFish {
        item_id: ItemId(2464),
        name: "Demonic Hellfish",
        biome: "Underworld",
        description: "Found swimming in lava lakes in the Underworld.",
    },
    QuestFish {
        item_id: ItemId(2465),
        name: "Derpfish",
        biome: "Jungle",
        description: "Found deep within jungle waterways.",
    },
    QuestFish {
        item_id: ItemId(2467),
        name: "Dirtfish",
        biome: "Surface",
        description: "Found in ordinary surface lakes.",
    },
    QuestFish {
        item_id: ItemId(2468),
        name: "Dynamite Fish",
        biome: "Surface",
        description: "Found in explosive-prone surface waters.",
    },
    QuestFish {
        item_id: ItemId(2471),
        name: "Fallen Starfish",
        biome: "Sky",
        description: "Found in sky lakes under star-filled skies.",
    },
    QuestFish {
        item_id: ItemId(2474),
        name: "Harpyfish",
        biome: "Sky",
        description: "Found in sky lakes where harpies fly.",
    },
    QuestFish {
        item_id: ItemId(2476),
        name: "Hungerfish",
        biome: "Underworld",
        description: "Found in the depths of the Underworld.",
    },
    QuestFish {
        item_id: ItemId(2478),
        name: "Jewelfish",
        biome: "Cavern",
        description: "Found in gemstone caverns underground.",
    },
    QuestFish {
        item_id: ItemId(2481),
        name: "Mudfish",
        biome: "Jungle",
        description: "Found in muddy jungle ponds.",
    },
    QuestFish {
        item_id: ItemId(2483),
        name: "Slimefish",
        biome: "Surface",
        description: "Found in surface ponds coated with gel.",
    },
    QuestFish {
        item_id: ItemId(2484),
        name: "Spiderfish",
        biome: "Underground",
        description: "Found in cobwebbed underground pools.",
    },
    QuestFish {
        item_id: ItemId(2487),
        name: "Tundra Trout",
        biome: "Snow",
        description: "Found in freezing surface waters of the Tundra.",
    },
    QuestFish {
        item_id: ItemId(2488),
        name: "Zombie Fish",
        biome: "Surface",
        description: "Caught at night or in graveyards.",
    },
];

/// Selects the daily quest fish for a given day and seed.
#[inline]
pub fn select_daily_quest_fish(day: u32, seed: u64) -> QuestFish {
    let index = (day as u64 ^ seed) as usize % QUEST_FISH_POOL.len();
    QUEST_FISH_POOL[index]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnglerReward {
    pub guaranteed_item: Option<ItemId>,
    pub bait: Option<(ItemId, u32)>,
    pub secondary_item: Option<ItemId>,
    pub coins_copper: i64,
}

/// Rolls quest completion rewards matching Terraria vanilla milestones and loot tables:
/// - Quest 5: Fuzzy Carrot (Bunny Mount)
/// - Quest 10: Angler Hat
/// - Quest 15: Angler Vest
/// - Quest 20: Angler Pants
/// - Quest 30: Golden Fishing Rod
///
/// Plus scaled coin reward, tiered bait (Apprentice / Journeyman / Master Bait),
/// and chance of fishing potion or crate.
pub fn roll_angler_quest_rewards(quest_number: i32, seed: u64) -> AnglerReward {
    // 1. Guaranteed milestone reward
    let guaranteed_item = match quest_number {
        5 => Some(ITEM_FUZZY_CARROT),
        10 => Some(ITEM_ANGLER_HAT),
        15 => Some(ITEM_ANGLER_VEST),
        20 => Some(ITEM_ANGLER_PANTS),
        30 => Some(ITEM_GOLDEN_FISHING_ROD),
        _ => None,
    };

    // 2. Tiered Bait reward
    let bait_roll = (seed % 100) as u32;
    let bait = if quest_number >= 25 || bait_roll < 30 {
        Some((ITEM_MASTER_BAIT, 2 + ((seed >> 2) % 3) as u32))
    } else if quest_number >= 10 || bait_roll < 70 {
        Some((ITEM_JOURNEYMAN_BAIT, 3 + ((seed >> 2) % 4) as u32))
    } else {
        Some((ITEM_APPRENTICE_BAIT, 4 + ((seed >> 2) % 5) as u32))
    };

    // 3. Secondary reward: Potions (Fishing, Sonar, Crate) or Crates (Wooden, Iron, Golden)
    let secondary_pool = [
        ITEM_FISHING_POTION,
        ITEM_SONAR_POTION,
        ITEM_CRATE_POTION,
        ITEM_WOODEN_CRATE,
        ITEM_IRON_CRATE,
        ITEM_GOLDEN_CRATE,
    ];
    let secondary_item = Some(secondary_pool[((seed >> 5) as usize) % secondary_pool.len()]);

    // 4. Coin reward: scales from ~1 Gold (10,000 copper) up to 10 Gold (100,000 copper)
    let coins_copper = (10_000 + (quest_number as i64 * 2_000)).min(100_000);

    AnglerReward {
        guaranteed_item,
        bait,
        secondary_item,
        coins_copper,
    }
}

impl Npc {
    /// Spawns the Wizard (NPC ID 108): Friendly Hardmode Town NPC.
    pub fn new_wizard(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(108), pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Wizard".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Bound Wizard (NPC ID 106): Bound NPC found in Caverns in Hardmode.
    pub fn new_bound_wizard(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(106), pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Bound Wizard".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 0;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Mechanic (NPC ID 124): Friendly Town NPC rescued from the Dungeon.
    pub fn new_mechanic(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(124), pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Mechanic".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 10;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Bound Mechanic (NPC ID 123): Found bound in the Dungeon after Skeletron.
    pub fn new_bound_mechanic(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(123), pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Bound Mechanic".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 0;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Angler (NPC ID 369): Friendly Town NPC that offers fishing quests.
    pub fn new_angler(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(369), pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Angler".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 0;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Sleeping Angler (NPC ID 376): Found sleeping on Ocean beaches.
    pub fn new_sleeping_angler(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(376), pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Sleeping Angler".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = 0;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    fn new_standard_town_npc(
        id: EntityId,
        npc_type: NpcId,
        name: &str,
        pos: WorldPos,
        damage: i32,
    ) -> Self {
        let mut npc = Self::new(id, npc_type, pos, glam::Vec2::new(18.0, 40.0));
        npc.name = name.to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 15;
        npc.damage = damage;
        npc.knockback_resist = 0.50;
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc
    }

    /// Spawns the Dye Trader (`207`).
    pub fn new_dye_trader(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_DYE_TRADER, "Dye Trader", pos, 11)
    }

    /// Spawns the Painter (`227`).
    pub fn new_painter(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_PAINTER, "Painter", pos, 10)
    }

    /// Spawns the Party Girl (`208`).
    pub fn new_party_girl(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_PARTY_GIRL, "Party Girl", pos, 15)
    }

    /// Spawns the Stylist (`353`).
    pub fn new_stylist(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_STYLIST, "Stylist", pos, 10)
    }

    /// Spawns the Webbed Stylist (`354`) found bound in Spider Nests.
    pub fn new_webbed_stylist(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_WEBBED_STYLIST, "Webbed Stylist", pos, 0)
    }

    /// Spawns the Zoologist (`633`).
    pub fn new_zoologist(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_ZOOLOGIST, "Zoologist", pos, 15)
    }

    /// Spawns the Golfer (`588`).
    pub fn new_golfer(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_GOLFER, "Golfer", pos, 10)
    }

    /// Spawns the Tavernkeep (`550`).
    pub fn new_tavernkeep(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_TAVERNKEEP, "Tavernkeep", pos, 24)
    }

    /// Spawns the Unconscious Man (`579`) who awakens into the Tavernkeep.
    pub fn new_unconscious_man(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_UNCONSCIOUS_MAN, "Unconscious Man", pos, 0)
    }

    /// Spawns the Steampunker (`178`).
    pub fn new_steampunker(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_STEAMPUNKER, "Steampunker", pos, 15)
    }

    /// Spawns the Pirate (`229`).
    pub fn new_pirate(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_PIRATE, "Pirate", pos, 15)
    }

    /// Spawns the Truffle (`160`).
    pub fn new_truffle(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_TRUFFLE, "Truffle", pos, 15)
    }

    /// Spawns the Cyborg (`209`).
    pub fn new_cyborg(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_CYBORG, "Cyborg", pos, 20)
    }

    /// Spawns the Tax Collector (`441`).
    pub fn new_tax_collector(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_TAX_COLLECTOR, "Tax Collector", pos, 15)
    }

    /// Spawns the hostile Tortured Soul (`534`) found in Hardmode Underworld before purification.
    pub fn new_tortured_soul(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_TORTURED_SOUL, pos, glam::Vec2::new(18.0, 40.0));
        npc.name = "Tortured Soul".to_string();
        npc.hp = 250;
        npc.max_hp = 250;
        npc.defense = 10;
        npc.damage = 30;
        npc.knockback_resist = 0.50;
        npc.friendly = false;
        npc.town_npc = false;
        npc
    }

    /// Spawns the Princess (`663`).
    pub fn new_princess(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_PRINCESS, "Princess", pos, 15)
    }

    /// Spawns the Traveling Merchant (`368`).
    pub fn new_traveling_merchant(id: EntityId, pos: WorldPos) -> Self {
        Self::new_standard_town_npc(id, NPC_TRAVELING_MERCHANT, "Traveling Merchant", pos, 20)
    }

    /// Factory constructing any Town NPC by canonical [`NpcId`].
    pub fn new_town_npc_by_id(id: EntityId, npc_type: NpcId, pos: WorldPos) -> Option<Self> {
        match npc_type.0 {
            17 => Some(Self::new_merchant(id, pos)),
            18 => Some(Self::new_nurse(id, pos)),
            19 => Some(Self::new_arms_dealer(id, pos)),
            20 => Some(Self::new_dryad(id, pos)),
            22 => Some(Self::new_guide(id, pos)),
            38 => Some(Self::new_demolitionist(id, pos)),
            54 => Some(Self::new_clothier(id, pos)),
            107 => Some(Self::new_goblin_tinkerer(id, pos)),
            108 => Some(Self::new_wizard(id, pos)),
            124 => Some(Self::new_mechanic(id, pos)),
            160 => Some(Self::new_truffle(id, pos)),
            178 => Some(Self::new_steampunker(id, pos)),
            207 => Some(Self::new_dye_trader(id, pos)),
            208 => Some(Self::new_party_girl(id, pos)),
            209 => Some(Self::new_cyborg(id, pos)),
            227 => Some(Self::new_painter(id, pos)),
            228 => Some(Self::new_witch_doctor(id, pos)),
            229 => Some(Self::new_pirate(id, pos)),
            353 => Some(Self::new_stylist(id, pos)),
            368 => Some(Self::new_traveling_merchant(id, pos)),
            369 => Some(Self::new_angler(id, pos)),
            441 => Some(Self::new_tax_collector(id, pos)),
            550 => Some(Self::new_tavernkeep(id, pos)),
            588 => Some(Self::new_golfer(id, pos)),
            633 => Some(Self::new_zoologist(id, pos)),
            663 => Some(Self::new_princess(id, pos)),
            _ => None,
        }
    }
}

// =============================================================================
// Complete Terraria 1.4.5.0 Town NPC Roster, Happiness, Pylons & Shops
// =============================================================================

pub const NPC_MERCHANT: NpcId = NpcId(17);
pub const NPC_NURSE: NpcId = NpcId(18);
pub const NPC_ARMS_DEALER: NpcId = NpcId(19);
pub const NPC_DRYAD: NpcId = NpcId(20);
pub const NPC_GUIDE: NpcId = NpcId(22);
pub const NPC_DEMOLITIONIST: NpcId = NpcId(38);
pub const NPC_CLOTHIER: NpcId = NpcId(54);
pub const NPC_GOBLIN_TINKERER: NpcId = NpcId(107);
pub const NPC_WIZARD: NpcId = NpcId(108);
pub const NPC_MECHANIC: NpcId = NpcId(124);
pub const NPC_TRUFFLE: NpcId = NpcId(160);
pub const NPC_STEAMPUNKER: NpcId = NpcId(178);
pub const NPC_DYE_TRADER: NpcId = NpcId(207);
pub const NPC_PARTY_GIRL: NpcId = NpcId(208);
pub const NPC_CYBORG: NpcId = NpcId(209);
pub const NPC_PAINTER: NpcId = NpcId(227);
pub const NPC_WITCH_DOCTOR: NpcId = NpcId(228);
pub const NPC_PIRATE: NpcId = NpcId(229);
pub const NPC_STYLIST: NpcId = NpcId(353);
pub const NPC_WEBBED_STYLIST: NpcId = NpcId(354);
pub const NPC_TRAVELING_MERCHANT: NpcId = NpcId(368);
pub const NPC_ANGLER: NpcId = NpcId(369);
pub const NPC_TAX_COLLECTOR: NpcId = NpcId(441);
pub const NPC_TORTURED_SOUL: NpcId = NpcId(534);
pub const NPC_TAVERNKEEP: NpcId = NpcId(550);
pub const NPC_UNCONSCIOUS_MAN: NpcId = NpcId(579);
pub const NPC_GOLFER: NpcId = NpcId(588);
pub const NPC_GOLFER_RESCUE: NpcId = NpcId(589);
pub const NPC_ZOOLOGIST: NpcId = NpcId(633);
pub const NPC_PRINCESS: NpcId = NpcId(663);

/// All 24 permanent core Town NPCs required before the Princess (`663`) can move in.
pub const CORE_TOWN_NPCS_FOR_PRINCESS: &[NpcId] = &[
    NPC_GUIDE,
    NPC_MERCHANT,
    NPC_NURSE,
    NPC_DEMOLITIONIST,
    NPC_DYE_TRADER,
    NPC_ANGLER,
    NPC_ZOOLOGIST,
    NPC_DRYAD,
    NPC_PAINTER,
    NPC_GOLFER,
    NPC_ARMS_DEALER,
    NPC_TAVERNKEEP,
    NPC_STYLIST,
    NPC_GOBLIN_TINKERER,
    NPC_WITCH_DOCTOR,
    NPC_CLOTHIER,
    NPC_MECHANIC,
    NPC_PARTY_GIRL,
    NPC_WIZARD,
    NPC_TAX_COLLECTOR,
    NPC_TRUFFLE,
    NPC_PIRATE,
    NPC_STEAMPUNKER,
    NPC_CYBORG,
];

/// Base copper price of a biome Teleportation Pylon (`10 Gold`).
pub const PYLON_PRICE_COPPER: i64 = 100_000;

/// Maximum happiness price multiplier allowed for a Town NPC to sell a biome Pylon (`<= 0.90`).
pub const PYLON_HAPPINESS_THRESHOLD: f32 = 0.90;

#[inline]
fn is_npc_present(npc_type: NpcId, active_npcs: &[Npc]) -> bool {
    active_npcs
        .iter()
        .any(|n| n.npc_type == npc_type && n.active && n.hp > 0)
}

#[inline]
fn living_town_npc_count(active_npcs: &[Npc]) -> usize {
    active_npcs
        .iter()
        .filter(|n| n.town_npc && n.active && n.hp > 0 && n.npc_type != NPC_TRAVELING_MERCHANT)
        .count()
}

// --- Unlock Eligibility & Rescue Conversions ---

/// Dye Trader (`207`): moves in when the player carries a dye/dye material (or has met the
/// boss/4-NPC unlock milestone) and a vacant house exists.
#[inline]
pub fn can_dye_trader_arrive(
    has_dye_ingredient: bool,
    downed_any_boss_or_four_npcs: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    has_dye_ingredient
        && downed_any_boss_or_four_npcs
        && has_vacant_house
        && !is_npc_present(NPC_DYE_TRADER, active_npcs)
}

/// Painter (`227`): moves in once at least 8 other Town NPCs occupy the world.
#[inline]
pub fn can_painter_arrive(active_npcs: &[Npc], has_vacant_house: bool) -> bool {
    has_vacant_house
        && !is_npc_present(NPC_PAINTER, active_npcs)
        && living_town_npc_count(active_npcs) >= 8
}

/// Party Girl (`208`): eligible once at least 14 other Town NPCs occupy the world.
#[inline]
pub fn can_party_girl_arrive(active_npcs: &[Npc], has_vacant_house: bool) -> bool {
    has_vacant_house
        && !is_npc_present(NPC_PARTY_GIRL, active_npcs)
        && living_town_npc_count(active_npcs) >= 14
}

/// Stylist (`353`): moves in once rescued from a Spider Nest (`saved_stylist == true`).
#[inline]
pub fn can_stylist_arrive(
    saved_stylist: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    saved_stylist && has_vacant_house && !is_npc_present(NPC_STYLIST, active_npcs)
}

/// Rescues a Webbed Stylist (`354`), transforming her into the Stylist (`353`).
#[inline]
pub fn rescue_webbed_stylist(npc: &mut Npc) -> bool {
    if npc.npc_type == NPC_WEBBED_STYLIST {
        npc.npc_type = NPC_STYLIST;
        npc.name = "Stylist".to_string();
        npc.damage = 10;
        npc.homeless = true;
        true
    } else {
        false
    }
}

/// Zoologist (`633`): moves in once Bestiary completion reaches at least `10.0%`.
#[inline]
pub fn can_zoologist_arrive(
    bestiary_completion_pct: f32,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    bestiary_completion_pct >= 10.0
        && has_vacant_house
        && !is_npc_present(NPC_ZOOLOGIST, active_npcs)
}

/// Golfer (`588`): moves in once rescued in the Underground Desert (`saved_golfer == true`).
#[inline]
pub fn can_golfer_arrive(saved_golfer: bool, active_npcs: &[Npc], has_vacant_house: bool) -> bool {
    saved_golfer && has_vacant_house && !is_npc_present(NPC_GOLFER, active_npcs)
}

/// Rescues a trapped Underground Desert Golfer (`589`) into the Golfer (`588`).
#[inline]
pub fn rescue_golfer(npc: &mut Npc) -> bool {
    if npc.npc_type == NPC_GOLFER_RESCUE {
        npc.npc_type = NPC_GOLFER;
        npc.name = "Golfer".to_string();
        npc.damage = 10;
        npc.homeless = true;
        true
    } else {
        false
    }
}

/// Tavernkeep (`550`): moves in after EoW/BoC is defeated and Unconscious Man (`579`) is awakened.
#[inline]
pub fn can_tavernkeep_arrive(
    downed_eater_or_brain: bool,
    saved_tavernkeep: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    downed_eater_or_brain
        && saved_tavernkeep
        && has_vacant_house
        && !is_npc_present(NPC_TAVERNKEEP, active_npcs)
}

/// Awakens an Unconscious Man (`579`), transforming him into the Tavernkeep (`550`).
#[inline]
pub fn rescue_unconscious_man(npc: &mut Npc) -> bool {
    if npc.npc_type == NPC_UNCONSCIOUS_MAN {
        npc.npc_type = NPC_TAVERNKEEP;
        npc.name = "Tavernkeep".to_string();
        npc.damage = 24;
        npc.homeless = true;
        true
    } else {
        false
    }
}

/// Steampunker (`178`): moves in after at least one Mechanical Boss is defeated.
#[inline]
pub fn can_steampunker_arrive(
    downed_any_mech_boss: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    downed_any_mech_boss && has_vacant_house && !is_npc_present(NPC_STEAMPUNKER, active_npcs)
}

/// Pirate (`229`): moves in after a Pirate Invasion has been defeated.
#[inline]
pub fn can_pirate_arrive(
    downed_pirates: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    downed_pirates && has_vacant_house && !is_npc_present(NPC_PIRATE, active_npcs)
}

/// Truffle (`160`): moves in during Hardmode ONLY into a vacant house located in a
/// **Surface Glowing Mushroom biome**.
#[inline]
pub fn can_truffle_arrive(
    hardmode: bool,
    has_surface_mushroom_house: bool,
    active_npcs: &[Npc],
) -> bool {
    hardmode && has_surface_mushroom_house && !is_npc_present(NPC_TRUFFLE, active_npcs)
}

/// Cyborg (`209`): moves in after Plantera has been defeated.
#[inline]
pub fn can_cyborg_arrive(
    downed_plantera: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    downed_plantera && has_vacant_house && !is_npc_present(NPC_CYBORG, active_npcs)
}

/// Tax Collector (`441`): moves in once a Tortured Soul (`534`) in the Underworld is purified.
#[inline]
pub fn can_tax_collector_arrive(
    saved_tax_collector: bool,
    active_npcs: &[Npc],
    has_vacant_house: bool,
) -> bool {
    saved_tax_collector && has_vacant_house && !is_npc_present(NPC_TAX_COLLECTOR, active_npcs)
}

/// Purifies a Hardmode Underworld Tortured Soul (`534`) using Purification Powder (`ItemId 66`),
/// transforming him into the friendly Tax Collector (`441`).
#[inline]
pub fn purify_tortured_soul(npc: &mut Npc, used_purification_powder: bool) -> bool {
    if used_purification_powder && npc.npc_type == NPC_TORTURED_SOUL && npc.active && npc.hp > 0 {
        npc.npc_type = NPC_TAX_COLLECTOR;
        npc.name = "Tax Collector".to_string();
        npc.friendly = true;
        npc.town_npc = true;
        npc.homeless = true;
        npc.damage = 15;
        npc.defense = 15;
        true
    } else {
        false
    }
}

/// Calculates accumulated Tax Collector revenue: 50 copper per in-game minute per housed Town NPC,
/// clamped at `250_000` copper (25 Gold in Terraria 1.4.4+).
#[inline]
pub fn calculate_tax_collector_savings(housed_town_npcs: usize, elapsed_minutes: u32) -> i64 {
    let raw = (housed_town_npcs as i64)
        .saturating_mul(50)
        .saturating_mul(elapsed_minutes as i64);
    raw.min(250_000)
}

/// Princess (`663`): moves in only once ALL 24 other core Town NPCs are alive in the world.
#[inline]
pub fn can_princess_arrive(active_npcs: &[Npc], has_vacant_house: bool) -> bool {
    has_vacant_house
        && !is_npc_present(NPC_PRINCESS, active_npcs)
        && CORE_TOWN_NPCS_FOR_PRINCESS
            .iter()
            .all(|&req| is_npc_present(req, active_npcs))
}

/// Traveling Merchant (`368`): visits during daytime when at least 2 Town NPCs are present
/// and no Traveling Merchant is already visiting.
#[inline]
pub fn can_traveling_merchant_visit(is_daytime: bool, active_npcs: &[Npc]) -> bool {
    is_daytime
        && living_town_npc_count(active_npcs) >= 2
        && !is_npc_present(NPC_TRAVELING_MERCHANT, active_npcs)
}

// --- Biome & Neighbor Happiness System ---

/// Authentic Terraria 1.4.5.0 biome and neighbor happiness preferences for a Town NPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownNpcHappiness {
    pub loved_biome: Option<PylonBiome>,
    pub liked_biome: Option<PylonBiome>,
    pub disliked_biome: Option<PylonBiome>,
    pub hated_biome: Option<PylonBiome>,
    pub loved_npcs: &'static [NpcId],
    pub liked_npcs: &'static [NpcId],
    pub disliked_npcs: &'static [NpcId],
    pub hated_npcs: &'static [NpcId],
}

/// Returns authentic Terraria 1.4.5.0 biome & neighbor happiness preferences for a Town NPC.
pub fn town_npc_happiness(npc_type: NpcId) -> Option<TownNpcHappiness> {
    let pref = match npc_type.0 {
        22 => TownNpcHappiness {
            // Guide
            loved_biome: None,
            liked_biome: Some(PylonBiome::Forest),
            disliked_biome: Some(PylonBiome::Ocean),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_CLOTHIER, NPC_ZOOLOGIST],
            disliked_npcs: &[NPC_STEAMPUNKER],
            hated_npcs: &[NPC_PAINTER],
        },
        17 => TownNpcHappiness {
            // Merchant
            loved_biome: None,
            liked_biome: Some(PylonBiome::Forest),
            disliked_biome: Some(PylonBiome::Desert),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_GOLFER, NPC_NURSE],
            disliked_npcs: &[NPC_TAX_COLLECTOR],
            hated_npcs: &[NPC_ANGLER],
        },
        18 => TownNpcHappiness {
            // Nurse
            loved_biome: None,
            liked_biome: Some(PylonBiome::Hallow),
            disliked_biome: Some(PylonBiome::Snow),
            hated_biome: None,
            loved_npcs: &[NPC_ARMS_DEALER],
            liked_npcs: &[NPC_WIZARD],
            disliked_npcs: &[NPC_DRYAD, NPC_PARTY_GIRL],
            hated_npcs: &[NPC_ZOOLOGIST],
        },
        38 => TownNpcHappiness {
            // Demolitionist
            loved_biome: None,
            liked_biome: Some(PylonBiome::Cavern),
            disliked_biome: Some(PylonBiome::Ocean),
            hated_biome: None,
            loved_npcs: &[NPC_TAVERNKEEP],
            liked_npcs: &[NPC_MECHANIC],
            disliked_npcs: &[NPC_ARMS_DEALER, NPC_GOBLIN_TINKERER],
            hated_npcs: &[],
        },
        207 => TownNpcHappiness {
            // Dye Trader
            loved_biome: None,
            liked_biome: Some(PylonBiome::Desert),
            disliked_biome: Some(PylonBiome::Forest),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_ARMS_DEALER, NPC_PAINTER],
            disliked_npcs: &[NPC_STEAMPUNKER],
            hated_npcs: &[NPC_PIRATE],
        },
        369 => TownNpcHappiness {
            // Angler
            loved_biome: None,
            liked_biome: Some(PylonBiome::Ocean),
            disliked_biome: Some(PylonBiome::Desert),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_DEMOLITIONIST, NPC_PARTY_GIRL, NPC_TAX_COLLECTOR],
            disliked_npcs: &[],
            hated_npcs: &[NPC_TAVERNKEEP],
        },
        633 => TownNpcHappiness {
            // Zoologist
            loved_biome: None,
            liked_biome: Some(PylonBiome::Forest),
            disliked_biome: Some(PylonBiome::Desert),
            hated_biome: None,
            loved_npcs: &[NPC_WITCH_DOCTOR],
            liked_npcs: &[NPC_GOLFER],
            disliked_npcs: &[NPC_ANGLER],
            hated_npcs: &[NPC_ARMS_DEALER],
        },
        20 => TownNpcHappiness {
            // Dryad
            loved_biome: None,
            liked_biome: Some(PylonBiome::Jungle),
            disliked_biome: Some(PylonBiome::Desert),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_WITCH_DOCTOR, NPC_TRUFFLE],
            disliked_npcs: &[NPC_ANGLER],
            hated_npcs: &[NPC_GOLFER],
        },
        227 => TownNpcHappiness {
            // Painter
            loved_biome: None,
            liked_biome: Some(PylonBiome::Jungle),
            disliked_biome: Some(PylonBiome::Forest),
            hated_biome: None,
            loved_npcs: &[NPC_DRYAD],
            liked_npcs: &[NPC_PARTY_GIRL],
            disliked_npcs: &[NPC_TRUFFLE, NPC_CYBORG],
            hated_npcs: &[],
        },
        588 => TownNpcHappiness {
            // Golfer
            loved_biome: None,
            liked_biome: Some(PylonBiome::Forest),
            disliked_biome: Some(PylonBiome::Cavern),
            hated_biome: None,
            loved_npcs: &[NPC_ANGLER],
            liked_npcs: &[NPC_PAINTER, NPC_ZOOLOGIST],
            disliked_npcs: &[NPC_PIRATE],
            hated_npcs: &[NPC_MERCHANT],
        },
        19 => TownNpcHappiness {
            // Arms Dealer
            loved_biome: None,
            liked_biome: Some(PylonBiome::Desert),
            disliked_biome: Some(PylonBiome::Snow),
            hated_biome: None,
            loved_npcs: &[NPC_NURSE],
            liked_npcs: &[NPC_STEAMPUNKER],
            disliked_npcs: &[NPC_GOLFER],
            hated_npcs: &[NPC_DEMOLITIONIST],
        },
        550 => TownNpcHappiness {
            // Tavernkeep
            loved_biome: None,
            liked_biome: Some(PylonBiome::Hallow),
            disliked_biome: Some(PylonBiome::Snow),
            hated_biome: None,
            loved_npcs: &[NPC_DEMOLITIONIST],
            liked_npcs: &[NPC_GOBLIN_TINKERER],
            disliked_npcs: &[NPC_GUIDE],
            hated_npcs: &[NPC_DYE_TRADER],
        },
        353 => TownNpcHappiness {
            // Stylist
            loved_biome: None,
            liked_biome: Some(PylonBiome::Ocean),
            disliked_biome: Some(PylonBiome::Snow),
            hated_biome: None,
            loved_npcs: &[NPC_DYE_TRADER],
            liked_npcs: &[NPC_PIRATE],
            disliked_npcs: &[NPC_TAVERNKEEP],
            hated_npcs: &[NPC_GOBLIN_TINKERER],
        },
        107 => TownNpcHappiness {
            // Goblin Tinkerer
            loved_biome: None,
            liked_biome: Some(PylonBiome::Cavern),
            disliked_biome: Some(PylonBiome::Jungle),
            hated_biome: None,
            loved_npcs: &[NPC_MECHANIC],
            liked_npcs: &[NPC_DYE_TRADER],
            disliked_npcs: &[NPC_CLOTHIER],
            hated_npcs: &[NPC_STYLIST],
        },
        228 => TownNpcHappiness {
            // Witch Doctor
            loved_biome: None,
            liked_biome: Some(PylonBiome::Jungle),
            disliked_biome: Some(PylonBiome::Hallow),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_DRYAD, NPC_GUIDE],
            disliked_npcs: &[NPC_NURSE],
            hated_npcs: &[NPC_TRUFFLE],
        },
        54 => TownNpcHappiness {
            // Clothier
            loved_biome: None,
            liked_biome: Some(PylonBiome::Cavern),
            disliked_biome: Some(PylonBiome::Hallow),
            hated_biome: None,
            loved_npcs: &[NPC_TRUFFLE],
            liked_npcs: &[NPC_TAX_COLLECTOR],
            disliked_npcs: &[NPC_NURSE],
            hated_npcs: &[NPC_MECHANIC],
        },
        124 => TownNpcHappiness {
            // Mechanic
            loved_biome: None,
            liked_biome: Some(PylonBiome::Snow),
            disliked_biome: Some(PylonBiome::Cavern),
            hated_biome: None,
            loved_npcs: &[NPC_GOBLIN_TINKERER],
            liked_npcs: &[NPC_CYBORG],
            disliked_npcs: &[NPC_ARMS_DEALER],
            hated_npcs: &[NPC_CLOTHIER],
        },
        208 => TownNpcHappiness {
            // Party Girl
            loved_biome: None,
            liked_biome: Some(PylonBiome::Hallow),
            disliked_biome: Some(PylonBiome::Cavern),
            hated_biome: None,
            loved_npcs: &[NPC_WIZARD, NPC_ZOOLOGIST],
            liked_npcs: &[NPC_STYLIST],
            disliked_npcs: &[NPC_MERCHANT],
            hated_npcs: &[NPC_TAX_COLLECTOR],
        },
        108 => TownNpcHappiness {
            // Wizard
            loved_biome: None,
            liked_biome: Some(PylonBiome::Hallow),
            disliked_biome: Some(PylonBiome::Ocean),
            hated_biome: None,
            loved_npcs: &[NPC_GOLFER],
            liked_npcs: &[NPC_MERCHANT],
            disliked_npcs: &[NPC_WITCH_DOCTOR],
            hated_npcs: &[NPC_CYBORG],
        },
        441 => TownNpcHappiness {
            // Tax Collector
            loved_biome: None,
            liked_biome: Some(PylonBiome::Snow),
            disliked_biome: Some(PylonBiome::Hallow),
            hated_biome: None,
            loved_npcs: &[NPC_MERCHANT],
            liked_npcs: &[NPC_PARTY_GIRL],
            disliked_npcs: &[NPC_DEMOLITIONIST, NPC_MECHANIC],
            hated_npcs: &[NPC_PAINTER],
        },
        160 => TownNpcHappiness {
            // Truffle
            loved_biome: Some(PylonBiome::Mushroom),
            liked_biome: None,
            disliked_biome: None,
            hated_biome: None,
            loved_npcs: &[NPC_GUIDE],
            liked_npcs: &[NPC_DRYAD],
            disliked_npcs: &[NPC_CLOTHIER],
            hated_npcs: &[NPC_WITCH_DOCTOR],
        },
        229 => TownNpcHappiness {
            // Pirate
            loved_biome: None,
            liked_biome: Some(PylonBiome::Ocean),
            disliked_biome: Some(PylonBiome::Cavern),
            hated_biome: None,
            loved_npcs: &[NPC_ANGLER],
            liked_npcs: &[NPC_TAVERNKEEP],
            disliked_npcs: &[NPC_STYLIST],
            hated_npcs: &[NPC_GUIDE],
        },
        178 => TownNpcHappiness {
            // Steampunker
            loved_biome: None,
            liked_biome: Some(PylonBiome::Desert),
            disliked_biome: Some(PylonBiome::Jungle),
            hated_biome: None,
            loved_npcs: &[NPC_CYBORG],
            liked_npcs: &[NPC_PAINTER],
            disliked_npcs: &[NPC_DRYAD, NPC_WIZARD, NPC_PARTY_GIRL],
            hated_npcs: &[],
        },
        209 => TownNpcHappiness {
            // Cyborg
            loved_biome: None,
            liked_biome: Some(PylonBiome::Snow),
            disliked_biome: Some(PylonBiome::Jungle),
            hated_biome: None,
            loved_npcs: &[],
            liked_npcs: &[NPC_STEAMPUNKER, NPC_PIRATE, NPC_STYLIST],
            disliked_npcs: &[NPC_ZOOLOGIST],
            hated_npcs: &[NPC_WIZARD],
        },
        663 => TownNpcHappiness {
            // Princess: loves everyone, indifferent to biomes
            loved_biome: None,
            liked_biome: None,
            disliked_biome: None,
            hated_biome: None,
            loved_npcs: CORE_TOWN_NPCS_FOR_PRINCESS,
            liked_npcs: &[],
            disliked_npcs: &[],
            hated_npcs: &[],
        },
        _ => return None,
    };
    Some(pref)
}

/// Computes the Terraria 1.4.5.0 happiness shop price multiplier (`0.75..=1.50`) for `npc_type`
/// given its home `biome`, nearby neighbor IDs (`nearby_neighbors`), and total nearby Town NPCs.
pub fn calculate_happiness_price_multiplier(
    npc_type: NpcId,
    biome: PylonBiome,
    nearby_neighbors: &[NpcId],
    total_nearby_town_npcs: usize,
) -> f32 {
    if npc_type == NPC_TRAVELING_MERCHANT {
        return 1.0;
    }
    let Some(pref) = town_npc_happiness(npc_type) else {
        return 1.0;
    };

    let mut mult = 1.0_f32;

    // Princess requires at least 2 nearby neighbors or becomes lonely (1.50x).
    if npc_type == NPC_PRINCESS {
        if nearby_neighbors.len() < 2 {
            return 1.50;
        }
        for _ in nearby_neighbors.iter().take(3) {
            mult *= 0.88;
        }
        return mult.clamp(0.75, 1.50);
    }

    // Solitude bonus (<= 2 neighbors) vs overcrowding penalty (> 3 neighbors).
    if total_nearby_town_npcs <= 2 {
        mult *= 0.95;
    } else if total_nearby_town_npcs > 3 {
        for _ in 0..(total_nearby_town_npcs - 3) {
            mult *= 1.05;
        }
    }

    // Biome preference factor.
    if pref.loved_biome == Some(biome) {
        mult *= 0.88;
    } else if pref.liked_biome == Some(biome) {
        mult *= 0.94;
    } else if pref.disliked_biome == Some(biome) {
        mult *= 1.06;
    } else if pref.hated_biome == Some(biome) {
        mult *= 1.12;
    }

    // Neighbor preference factors (everyone loves the Princess).
    for &neighbor in nearby_neighbors {
        if neighbor == NPC_PRINCESS || pref.loved_npcs.contains(&neighbor) {
            mult *= 0.88;
        } else if pref.liked_npcs.contains(&neighbor) {
            mult *= 0.94;
        } else if pref.disliked_npcs.contains(&neighbor) {
            mult *= 1.06;
        } else if pref.hated_npcs.contains(&neighbor) {
            mult *= 1.12;
        }
    }

    mult.clamp(0.75, 1.50)
}

/// Maps a valid town biome to its corresponding Terraria Teleportation Pylon [`ItemId`]:
/// Forest (`4876`), Jungle (`4875`), Hallow (`4916`), Cavern (`4917`),
/// Ocean (`4918`), Desert (`4919`), Snow (`4920`), Mushroom (`4921`).
#[inline]
pub const fn pylon_item_for_biome(biome: PylonBiome) -> Option<ItemId> {
    match biome {
        PylonBiome::Forest => Some(ItemId(4876)),
        PylonBiome::Jungle => Some(ItemId(4875)),
        PylonBiome::Hallow => Some(ItemId(4916)),
        PylonBiome::Cavern => Some(ItemId(4917)),
        PylonBiome::Ocean => Some(ItemId(4918)),
        PylonBiome::Desert => Some(ItemId(4919)),
        PylonBiome::Snow => Some(ItemId(4920)),
        PylonBiome::Mushroom => Some(ItemId(4921)),
        PylonBiome::Other => None,
    }
}

/// Returns `true` if the Town NPC runs a shop capable of selling biome Pylons.
#[inline]
pub const fn town_npc_can_sell_pylons(npc_type: NpcId) -> bool {
    matches!(
        npc_type.0,
        17 | 19
            | 20
            | 38
            | 54
            | 107
            | 108
            | 124
            | 160
            | 178
            | 207
            | 208
            | 209
            | 227
            | 228
            | 229
            | 353
            | 550
            | 588
            | 633
            | 663
    )
}

/// Evaluates the Terraria 1.4.5.0 Pylon selling rule:
/// any shop-owning Town NPC with happiness price multiplier `<= 0.90` in a valid biome
/// offers that biome's Teleportation Pylon for sale (`10 Gold` base).
#[inline]
pub fn pylon_shop_item_if_happy(
    npc_type: NpcId,
    biome: PylonBiome,
    happiness_multiplier: f32,
) -> Option<ShopItem> {
    if !town_npc_can_sell_pylons(npc_type) || happiness_multiplier > PYLON_HAPPINESS_THRESHOLD {
        return None;
    }
    let pylon_id = pylon_item_for_biome(biome)?;
    Some(ShopItem::new(pylon_id, 1, PYLON_PRICE_COPPER))
}

/// Generates the Traveling Merchant's (`368`) deterministic daytime rotating shop stock.
/// Returns an empty list at night when the Traveling Merchant has departed.
pub fn traveling_merchant_rotating_shop(
    day_seed: u64,
    conditions: &ShopConditions,
) -> Vec<ShopItem> {
    if !conditions.is_daytime {
        return Vec::new();
    }
    const BASE_POOL: &[(i32, i64)] = &[
        (2260, 50),        // Dynasty Wood (50 Copper)
        (2266, 500),       // Sake (5 Silver)
        (2267, 750),       // Pho (7 Silver 50 Copper)
        (2268, 500),       // Pad Thai (5 Silver)
        (2273, 100_000),   // Katana (10 Gold)
        (2296, 350_000),   // Sitting Duck's Fishing Pole (35 Gold)
        (3099, 50_000),    // Stopwatch (5 Gold)
        (3118, 50_000),    // Lifeform Analyzer (5 Gold)
        (3119, 50_000),    // DPS Meter (5 Gold)
        (2214, 100_000),   // Brick Layer (10 Gold)
        (2215, 100_000),   // Paint Sprayer (10 Gold)
        (2216, 100_000),   // Extendo Grip (10 Gold)
        (2217, 100_000),   // Portable Cement Mixer (10 Gold)
        (2219, 150_000),   // Celestial Magnet (15 Gold)
        (2177, 150_000),   // Ammo Box (15 Gold)
        (3628, 5_000_000), // Companion Cube (5 Platinum)
    ];

    let mut hash = terraria_items::loot::mix_seed(day_seed ^ 0x5452_4156_454C);
    let mut chosen = Vec::with_capacity(7);
    let mut used = [false; 16];
    let target_count = 6;
    while chosen.len() < target_count {
        let idx = (hash as usize) % BASE_POOL.len();
        hash = terraria_items::loot::mix_seed(hash.wrapping_add(1));
        if !used[idx] {
            used[idx] = true;
            let (id, price) = BASE_POOL[idx];
            chosen.push(ShopItem::new(ItemId(id), 1, price));
        }
    }
    if conditions.hardmode {
        // Hardmode Traveling Merchant bonus firearm/bow rotation
        let (hm_id, hm_price) = if hash.is_multiple_of(2) {
            (2223, 450_000) // Pulse Bow (45 Gold)
        } else {
            (2270, 350_000) // Gatligator (35 Gold)
        };
        chosen.push(ShopItem::new(ItemId(hm_id), 1, hm_price));
    }
    chosen
}

/// Complete shop inventory lookup for EVERY Terraria Town NPC (`town_npc_shop_for_id`).
///
/// Delegates to `terraria_items::shop::get_npc_shop_inventory_with_conditions` for
/// baseline NPCs (`17, 19, 20, 38, 54, 107, 124, 228`) and provides authentic inventories
/// for all 15 additional Town NPCs (`207, 227, 208, 353, 633, 588, 550, 108, 178, 229,
/// 160, 209, 441, 663, 368`).
pub fn town_npc_shop_for_id(npc_type: NpcId, conditions: &ShopConditions) -> Vec<ShopItem> {
    let existing =
        terraria_items::shop::get_npc_shop_inventory_with_conditions(npc_type, conditions);
    if !existing.is_empty() {
        return existing;
    }

    match npc_type.0 {
        207 => {
            // Dye Trader (207)
            vec![
                ShopItem::new(ItemId(1120), 1, 50_000), // Dye Vat (5 Gold)
                ShopItem::new(ItemId(1012), 1, 10_000), // Silver Dye (1 Gold)
                ShopItem::new(ItemId(1066), 1, 10_000), // Brown Dye (1 Gold)
                ShopItem::new(ItemId(1068), 1, 10_000), // Team Dye (1 Gold)
            ]
        }
        227 => {
            // Painter (227)
            let mut stock = vec![
                ShopItem::new(ItemId(1071), 1, 10_000), // Paintbrush (1 Gold)
                ShopItem::new(ItemId(1072), 1, 10_000), // Paint Roller (1 Gold)
                ShopItem::new(ItemId(1100), 1, 10_000), // Paint Scraper (1 Gold)
                ShopItem::new(ItemId(1073), 1, 25),     // Red Paint (25 Copper)
                ShopItem::new(ItemId(1077), 1, 25),     // Green Paint (25 Copper)
                ShopItem::new(ItemId(1081), 1, 25),     // Blue Paint (25 Copper)
                ShopItem::new(ItemId(1098), 1, 25),     // White Paint (25 Copper)
                ShopItem::new(ItemId(1097), 1, 25),     // Black Paint (25 Copper)
            ];
            if conditions.in_graveyard {
                stock.push(ShopItem::new(ItemId(5344), 1, 5_000)); // Echo Coating (50 Silver)
            }
            stock
        }
        208 => {
            // Party Girl (208)
            let mut stock = vec![
                ShopItem::new(ItemId(1987), 1, 40_000), // Bubble Machine (4 Gold)
                ShopItem::new(ItemId(1992), 1, 50_000), // Bubble Wand (5 Gold)
                ShopItem::new(ItemId(1344), 1, 100),    // Confetti Gun (1 Silver)
                ShopItem::new(ItemId(3746), 1, 200_000), // Party Center (20 Gold)
                ShopItem::new(ItemId(1338), 1, 20),     // Smoke Bomb (20 Copper)
            ];
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(1343), 1, 100)); // Confetti (1 Silver)
                stock.push(ShopItem::new(ItemId(2700), 1, 50_000)); // Fireworks Box (5 Gold)
            }
            stock
        }
        353 => {
            // Stylist (353)
            let mut stock = vec![
                ShopItem::new(ItemId(1990), 1, 50_000), // Hair Dye Remover (5 Gold)
                ShopItem::new(ItemId(1977), 1, 50_000), // Depth Hair Dye (5 Gold)
                ShopItem::new(ItemId(1978), 1, 50_000), // Life Hair Dye (5 Gold)
                ShopItem::new(ItemId(1979), 1, 50_000), // Mana Hair Dye (5 Gold)
                ShopItem::new(ItemId(1982), 1, 50_000), // Money Hair Dye (5 Gold)
            ];
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(1985), 1, 200_000)); // Rainbow Hair Dye (20 Gold)
            }
            stock
        }
        633 => {
            // Zoologist (633)
            let mut stock = vec![
                ShopItem::new(ItemId(4672), 1, 100_000), // Leather Whip (10 Gold)
                ShopItem::new(ItemId(4759), 1, 20_000),  // Squirrel Hook (2 Gold)
                ShopItem::new(ItemId(4829), 1, 50_000),  // Cat License (5 Gold)
                ShopItem::new(ItemId(4830), 1, 50_000),  // Dog License (5 Gold)
                ShopItem::new(ItemId(4910), 1, 50_000),  // Bunny License (5 Gold)
                ShopItem::new(ItemId(4763), 1, 100_000), // Critter Shampoo (10 Gold)
            ];
            if conditions.hardmode {
                stock.push(ShopItem::new(ItemId(4607), 1, 250_000)); // Jousting Lance (25 Gold)
            }
            stock
        }
        588 => {
            // Golfer (588)
            vec![
                ShopItem::new(ItemId(4258), 1, 10_000),  // Golf Ball (1 Gold)
                ShopItem::new(ItemId(4588), 1, 5_000),   // Golf Tee (50 Silver)
                ShopItem::new(ItemId(4594), 1, 10_000),  // Golf Cup (1 Gold)
                ShopItem::new(ItemId(4595), 1, 10_000),  // Worn Golf Club (Putter)
                ShopItem::new(ItemId(4596), 1, 10_000),  // Worn Golf Club (Wedge)
                ShopItem::new(ItemId(4597), 1, 10_000),  // Worn Golf Club (Driver)
                ShopItem::new(ItemId(4598), 1, 10_000),  // Worn Golf Club (Iron)
                ShopItem::new(ItemId(4667), 1, 50_000),  // Golf Whistle (5 Gold)
                ShopItem::new(ItemId(4586), 1, 500_000), // Lawn Mower (50 Gold)
            ]
        }
        550 => {
            // Tavernkeep (550)
            vec![
                ShopItem::new(ItemId(353), 1, 100),      // Ale (1 Silver)
                ShopItem::new(ItemId(3816), 1, 10_000),  // Eternia Crystal Stand (1 Gold)
                ShopItem::new(ItemId(3828), 1, 2_500),   // Eternia Crystal (25 Silver)
                ShopItem::new(ItemId(3813), 1, 250_000), // Defender's Forge
                ShopItem::new(ItemId(3818), 1, 50_000),  // Flameburst Rod
                ShopItem::new(ItemId(3824), 1, 50_000),  // Lightning Aura Rod
                ShopItem::new(ItemId(3829), 1, 50_000),  // Ballista Rod
                ShopItem::new(ItemId(3832), 1, 50_000),  // Explosive Trap Rod
            ]
        }
        108 => {
            // Wizard (108)
            vec![
                ShopItem::new(ItemId(487), 1, 100_000), // Crystal Ball (10 Gold)
                ShopItem::new(ItemId(495), 1, 500_000), // Ice Rod (50 Gold)
                ShopItem::new(ItemId(500), 1, 500),     // Greater Mana Potion (5 Silver)
                ShopItem::new(ItemId(531), 1, 50_000),  // Spell Tome (5 Gold)
                ShopItem::new(ItemId(507), 1, 10_000),  // Harp (1 Gold)
                ShopItem::new(ItemId(508), 1, 10_000),  // Bell (1 Gold)
                ShopItem::new(ItemId(576), 1, 100_000), // Music Box (10 Gold)
            ]
        }
        178 => {
            // Steampunker (178): Clentaminator (779), Solutions, Teleporter, Jetpack & Steampunk Wings!
            let mut stock = vec![
                ShopItem::new(ItemId(779), 1, 2_000_000), // Clentaminator (2 Platinum)
                ShopItem::new(ItemId(780), 1, 1_500),     // Green Solution (15 Silver)
                ShopItem::new(ItemId(781), 1, 1_500),     // Blue Solution (15 Silver)
                ShopItem::new(ItemId(1263), 1, 25_000),   // Teleporter (2.5 Gold)
                ShopItem::new(ItemId(748), 1, 400_000),   // Jetpack (40 Gold)
                ShopItem::new(ItemId(948), 1, 1_000_000), // Steampunk Wings (1 Platinum)
                ShopItem::new(ItemId(995), 1, 100_000),   // Blend-O-Matic (10 Gold)
                ShopItem::new(ItemId(2204), 1, 100_000),  // Steampunk Boiler (10 Gold)
                ShopItem::new(ItemId(3022), 1, 500_000),  // Static Hook (50 Gold)
            ];
            if conditions.blood_moon {
                if conditions.crimson_world {
                    stock.push(ShopItem::new(ItemId(784), 1, 1_500)); // Red Solution
                } else {
                    stock.push(ShopItem::new(ItemId(782), 1, 1_500)); // Purple Solution
                }
            }
            stock
        }
        229 => {
            // Pirate (229)
            vec![
                ShopItem::new(ItemId(928), 1, 250_000),    // Cannon (25 Gold)
                ShopItem::new(ItemId(929), 1, 1_500),      // Cannonball (15 Silver)
                ShopItem::new(ItemId(1337), 1, 500_000),   // Bunny Cannon (50 Gold)
                ShopItem::new(ItemId(1172), 1, 3_750_000), // Parrot Cracker (3 Platinum 75 Gold)
                ShopItem::new(ItemId(855), 1, 50),         // Sail (50 Copper)
            ]
        }
        160 => {
            // Truffle (160)
            vec![
                ShopItem::new(ItemId(1551), 1, 1_000_000), // Autohammer (1 Platinum)
                ShopItem::new(ItemId(1553), 1, 700_000),   // Mushroom Spear (70 Gold)
                ShopItem::new(ItemId(1554), 1, 400_000),   // Hammush (40 Gold)
                ShopItem::new(ItemId(783), 1, 1_500),      // Dark Blue Solution (15 Silver)
                ShopItem::new(ItemId(1311), 1, 450_000),   // Strange Glowing Mushroom (45 Gold)
                ShopItem::new(ItemId(1546), 1, 10_000),    // Mushroom Cap (1 Gold)
            ]
        }
        209 => {
            // Cyborg (209)
            let mut stock = vec![
                ShopItem::new(ItemId(759), 1, 350_000), // Proximity Mine Launcher (35 Gold)
                ShopItem::new(ItemId(771), 1, 50),      // Rocket I (50 Copper)
                ShopItem::new(ItemId(1346), 1, 500),    // Nanites (5 Silver)
                ShopItem::new(ItemId(3609), 1, 100_000), // Portal Gun Station (10 Gold)
            ];
            if conditions.blood_moon {
                stock.push(ShopItem::new(ItemId(772), 1, 250)); // Rocket II (2.5 Silver)
            }
            if !conditions.is_daytime {
                stock.push(ShopItem::new(ItemId(773), 1, 100)); // Rocket III (1 Silver)
            }
            if conditions.in_graveyard {
                stock.push(ShopItem::new(ItemId(4389), 1, 1_000)); // Echo Block (10 Silver)
            }
            stock
        }
        441 => {
            // Tax Collector (441): service NPC (collects taxes, no shop)
            Vec::new()
        }
        663 => {
            // Princess (663)
            vec![
                ShopItem::new(ItemId(5071), 1, 100_000), // Royal Tiara (10 Gold)
                ShopItem::new(ItemId(5072), 1, 100_000), // Royal Blouse (10 Gold)
                ShopItem::new(ItemId(5073), 1, 100_000), // Royal Dress (10 Gold)
                ShopItem::new(ItemId(5076), 1, 100_000), // Royal Scepter (10 Gold)
                ShopItem::new(ItemId(5077), 1, 150_000), // Glass Slipper (15 Gold)
                ShopItem::new(ItemId(5078), 1, 100_000), // Prince Uniform (10 Gold)
                ShopItem::new(ItemId(5079), 1, 100_000), // Prince Pants (10 Gold)
                ShopItem::new(ItemId(5080), 1, 150_000), // Prince Cape (15 Gold)
            ]
        }
        368 => {
            // Traveling Merchant (368): daytime rotating stock (uses default day seed 1)
            traveling_merchant_rotating_shop(1, conditions)
        }
        _ => Vec::new(),
    }
}

/// Returns a Town NPC's shop inventory including the biome Teleportation Pylon
/// whenever the NPC is happy (`happiness_multiplier <= 0.90`) in a valid biome.
pub fn town_npc_shop_with_pylon(
    npc_type: NpcId,
    conditions: &ShopConditions,
    biome: PylonBiome,
    happiness_multiplier: f32,
) -> Vec<ShopItem> {
    let mut stock = town_npc_shop_for_id(npc_type, conditions);
    if let Some(pylon) = pylon_shop_item_if_happy(npc_type, biome, happiness_multiplier) {
        stock.push(pylon);
    }
    stock
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::ids::ItemId;
    use terraria_core::prelude::EntityId;

    #[test]
    fn test_bound_goblin_cavern_spawn_gate() {
        let rock_layer = 140.0; // 140 tiles -> 2240.0 px
        let surface_pos = WorldPos::new(1000.0, 100.0 * 16.0);
        let cavern_pos = WorldPos::new(1000.0, 150.0 * 16.0);

        // Before Goblin Army is defeated, Bound Goblin cannot spawn
        assert!(!can_spawn_bound_goblin(false, cavern_pos, rock_layer));

        // After Goblin Army is defeated, Bound Goblin cannot spawn on surface
        assert!(!can_spawn_bound_goblin(true, surface_pos, rock_layer));

        // After Goblin Army is defeated, Bound Goblin can spawn in Cavern layer
        assert!(can_spawn_bound_goblin(true, cavern_pos, rock_layer));

        // Full check: if already rescued (saved_goblin == true), cannot spawn again
        assert!(!can_spawn_bound_goblin_full(
            true, true, cavern_pos, rock_layer
        ));
        assert!(can_spawn_bound_goblin_full(
            false, true, cavern_pos, rock_layer
        ));
    }

    #[test]
    fn test_bound_goblin_rescue_and_tinkerer_housing() {
        let mut bound = Npc::new_bound_goblin(EntityId(1), WorldPos::new(500.0, 3000.0));
        assert_eq!(bound.npc_type, NpcId::BOUND_GOBLIN);
        assert_eq!(bound.name, "Bound Goblin");
        assert!(bound.friendly);
        assert!(bound.town_npc);
        assert!(bound.homeless);
        assert_eq!(bound.damage, 0);

        // Goblin Tinkerer cannot arrive in housing before rescue
        let active_npcs = vec![bound.clone()];
        assert!(!can_goblin_tinkerer_arrive(false, &active_npcs, true));

        // Rescuing transforms Bound Goblin into Goblin Tinkerer
        assert!(bound.rescue_bound_goblin());
        assert_eq!(bound.npc_type, NpcId::GOBLIN_TINKERER);
        assert_eq!(bound.name, "Goblin Tinkerer");
        assert_eq!(bound.damage, 15);
        assert!(bound.town_npc);
        assert!(bound.friendly);

        // Cannot rescue an already-freed Goblin Tinkerer
        assert!(!bound.rescue_bound_goblin());

        // Once saved_goblin is true and house is vacant, Goblin Tinkerer can arrive
        let empty_npcs: Vec<Npc> = Vec::new();
        assert!(can_goblin_tinkerer_arrive(true, &empty_npcs, true));
        // Fails if no vacant house
        assert!(!can_goblin_tinkerer_arrive(true, &empty_npcs, false));
        // Fails if Goblin Tinkerer is already alive
        let living_tinkerer = vec![Npc::new_goblin_tinkerer(
            EntityId(2),
            WorldPos::new(100.0, 100.0),
        )];
        assert!(!can_goblin_tinkerer_arrive(true, &living_tinkerer, true));
    }

    #[test]
    fn test_goblin_tinkerer_reforge_service() {
        let tinkerer = Npc::new_goblin_tinkerer(EntityId(1), WorldPos::new(100.0, 100.0));
        let guide = Npc::new_guide(EntityId(2), WorldPos::new(200.0, 100.0));

        // Reforge requires Goblin Tinkerer
        let mut whip = Item::new(ItemId::SNAPTHORN, 1);
        let base_value = 100_000; // 10 Gold base
        let mut coins: i64 = 500_000; // 50 Gold

        assert!(goblin_tinkerer_reforge(
            guide.npc_type,
            &mut whip,
            base_value,
            &mut coins,
            42,
            1.0
        )
        .is_err());
        assert!(is_reforge_service_provider(tinkerer.npc_type));
        assert!(!is_reforge_service_provider(guide.npc_type));

        // Initial reforge: prefix 0 -> cost is floor(100_000 / 3) = 33_333 copper
        let cost = goblin_tinkerer_reforge(
            tinkerer.npc_type,
            &mut whip,
            base_value,
            &mut coins,
            42,
            1.0,
        )
        .unwrap();
        assert_eq!(cost, 33_333);
        assert_eq!(coins, 500_000 - 33_333);
        assert_ne!(whip.prefix, 0);

        // With happiness discount (e.g. 0.85 Underground near Mechanic)
        let mut cheap_coins = 500_000;
        let mut unmodded = Item::new(ItemId::SNAPTHORN, 1);
        let discounted_cost = goblin_tinkerer_reforge(
            tinkerer.npc_type,
            &mut unmodded,
            base_value,
            &mut cheap_coins,
            42,
            0.85,
        )
        .unwrap();
        assert_eq!(discounted_cost, 28_333); // floor(33333 * 0.85)
        assert_eq!(cheap_coins, 500_000 - 28_333);

        // Fails with insufficient coins
        let mut poor_coins = 10;
        assert_eq!(
            goblin_tinkerer_reforge(
                tinkerer.npc_type,
                &mut whip,
                base_value,
                &mut poor_coins,
                42,
                1.0
            ),
            Err("Not enough coins to reforge")
        );

        // Fails for non-reforgeable items
        let mut dirt = Item::new(ItemId::DIRT_BLOCK, 100);
        let mut rich_coins = 1_000_000;
        assert!(
            goblin_tinkerer_reforge(tinkerer.npc_type, &mut dirt, 0, &mut rich_coins, 42, 1.0)
                .is_err()
        );
    }

    #[test]
    fn test_witch_doctor_queen_bee_gate_and_housing() {
        let empty_npcs: Vec<Npc> = Vec::new();

        // Witch Doctor cannot arrive before Queen Bee is defeated
        assert!(!can_witch_doctor_arrive(false, &empty_npcs, true));

        // After Queen Bee is defeated and vacant house exists, Witch Doctor can arrive
        assert!(can_witch_doctor_arrive(true, &empty_npcs, true));

        // Cannot arrive without vacant house
        assert!(!can_witch_doctor_arrive(true, &empty_npcs, false));

        // Cannot arrive if Witch Doctor is already alive
        let living_wd = vec![Npc::new_witch_doctor(
            EntityId(10),
            WorldPos::new(100.0, 100.0),
        )];
        assert!(!can_witch_doctor_arrive(true, &living_wd, true));
    }

    #[test]
    fn test_witch_doctor_shop_conditions_jungle_night() {
        // Daytime outside Jungle: Blowgun (5G) + Imbuing Station (7G)
        let day_outside = witch_doctor_shop_stock(&ShopConditions {
            is_daytime: true,
            in_jungle: false,
            ..Default::default()
        });
        assert_eq!(day_outside.len(), 2);
        assert!(day_outside
            .iter()
            .any(|s| s.item.id == ItemId::BLOWGUN && s.price_copper == 50_000));
        assert!(day_outside
            .iter()
            .any(|s| s.item.id == ItemId::IMBUING_STATION && s.price_copper == 70_000));
        assert!(!day_outside
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE));

        // Daytime in Jungle: still no Pygmy Necklace
        let day_jungle = witch_doctor_shop_stock(&ShopConditions {
            is_daytime: true,
            in_jungle: true,
            ..Default::default()
        });
        assert_eq!(day_jungle.len(), 2);
        assert!(!day_jungle
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE));

        // Modern Desktop: night outside Jungle also sells the necklace.
        let night_outside = witch_doctor_shop_stock(&ShopConditions {
            is_daytime: false,
            in_jungle: false,
            ..Default::default()
        });
        assert_eq!(night_outside.len(), 3);
        assert!(night_outside
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE));

        // Night in Jungle: sells Blowgun, Imbuing Station, AND Pygmy Necklace (20G)
        let night_jungle = witch_doctor_shop_stock(&ShopConditions {
            is_daytime: false,
            in_jungle: true,
            ..Default::default()
        });
        assert_eq!(night_jungle.len(), 3);
        assert!(night_jungle
            .iter()
            .any(|s| s.item.id == ItemId::BLOWGUN && s.price_copper == 50_000));
        assert!(night_jungle
            .iter()
            .any(|s| s.item.id == ItemId::IMBUING_STATION && s.price_copper == 70_000));
        assert!(night_jungle
            .iter()
            .any(|s| s.item.id == ItemId::PYGMY_NECKLACE && s.price_copper == 200_000));
    }

    #[test]
    fn test_guide_voodoo_doll_summon_and_guide_sacrifice() {
        // Condition checks for try_voodoo_doll_summon
        assert!(!try_voodoo_doll_summon(false, false));
        assert!(!try_voodoo_doll_summon(true, false)); // not in underworld lava
        assert!(!try_voodoo_doll_summon(false, true)); // guide dead
        assert!(try_voodoo_doll_summon(true, true)); // valid summon!

        // Active NPC list checks
        let guide = Npc::new_guide(EntityId(1), WorldPos::new(100.0, 100.0));
        let mut npcs = vec![guide];

        assert!(is_guide_alive(&npcs));

        // Attempt sacrifice outside underworld lava -> fails, guide remains alive
        assert!(!sacrifice_guide_for_voodoo_summon(&mut npcs, false));
        assert!(is_guide_alive(&npcs));
        assert_eq!(npcs[0].hp, 250);
        assert!(npcs[0].active);

        // Valid sacrifice in underworld lava -> succeeds, kills Guide
        assert!(sacrifice_guide_for_voodoo_summon(&mut npcs, true));
        assert!(!is_guide_alive(&npcs));
        assert_eq!(npcs[0].hp, 0);
        assert!(!npcs[0].active);

        // Attempting again when Guide is dead -> fails
        assert!(!sacrifice_guide_for_voodoo_summon(&mut npcs, true));
    }

    #[test]
    fn test_wizard_arrival_conditions() {
        let empty_npcs: Vec<Npc> = Vec::new();

        // 1. Pre-Hardmode: Wizard cannot arrive even if saved and house exists
        assert!(!can_wizard_arrive(false, true, &empty_npcs, true));

        // 2. Hardmode: cannot arrive if not saved
        assert!(!can_wizard_arrive(true, false, &empty_npcs, true));

        // 3. Hardmode: cannot arrive if no vacant house
        assert!(!can_wizard_arrive(true, true, &empty_npcs, false));

        // 4. Hardmode: arrives successfully when saved and vacant house exists
        assert!(can_wizard_arrive(true, true, &empty_npcs, true));

        // 5. Hardmode: cannot arrive if Wizard is already alive
        let living_wizard = vec![Npc::new_wizard(EntityId(5), WorldPos::new(200.0, 200.0))];
        assert!(!can_wizard_arrive(true, true, &living_wizard, true));

        // 6. Bound Wizard Cavern spawning
        let rock_layer = 150.0;
        let surface_pos = WorldPos::new(1000.0, 100.0 * 16.0);
        let cavern_pos = WorldPos::new(1000.0, 200.0 * 16.0);

        // Pre-hardmode: cannot spawn
        assert!(!can_spawn_bound_wizard(
            false, false, cavern_pos, rock_layer
        ));
        // Hardmode surface: cannot spawn
        assert!(!can_spawn_bound_wizard(
            true,
            false,
            surface_pos,
            rock_layer
        ));
        // Hardmode cavern: can spawn
        assert!(can_spawn_bound_wizard(true, false, cavern_pos, rock_layer));
        // Hardmode cavern after already rescued: cannot spawn
        assert!(!can_spawn_bound_wizard(true, true, cavern_pos, rock_layer));

        // 7. Bound Wizard rescue transformation
        let mut bound = Npc::new_bound_wizard(EntityId(6), cavern_pos);
        assert_eq!(bound.npc_type, NpcId(106));
        assert_eq!(bound.name, "Bound Wizard");
        assert_eq!(bound.damage, 0);
        assert!(rescue_bound_wizard(&mut bound));
        assert_eq!(bound.npc_type, NpcId(108));
        assert_eq!(bound.name, "Wizard");
        assert_eq!(bound.damage, 10);
        assert!(!rescue_bound_wizard(&mut bound)); // cannot rescue twice
    }

    #[test]
    fn test_bound_mechanic_dungeon_spawn_rescue_and_housing() {
        let empty_npcs: Vec<Npc> = Vec::new();

        // 1. Spawning eligibility in Dungeon after Skeletron
        assert!(!can_spawn_bound_mechanic(false, false, true)); // Skeletron not downed
        assert!(!can_spawn_bound_mechanic(true, false, false)); // Not in dungeon
        assert!(!can_spawn_bound_mechanic(true, true, true)); // Already saved
        assert!(can_spawn_bound_mechanic(true, false, true)); // Eligible!

        // 2. Housing arrival
        assert!(!can_mechanic_arrive(false, &empty_npcs, true)); // Not saved yet
        assert!(!can_mechanic_arrive(true, &empty_npcs, false)); // No vacant house
        assert!(can_mechanic_arrive(true, &empty_npcs, true)); // Can arrive!

        let living_mechanic = vec![Npc::new_mechanic(EntityId(15), WorldPos::new(100.0, 100.0))];
        assert!(!can_mechanic_arrive(true, &living_mechanic, true)); // Already alive

        // 3. Rescue transformation
        let mut bound = Npc::new_bound_mechanic(EntityId(16), WorldPos::new(200.0, 200.0));
        assert_eq!(bound.npc_type, NpcId(123));
        assert_eq!(bound.name, "Bound Mechanic");
        assert_eq!(bound.damage, 0);
        assert!(bound.friendly);
        assert!(bound.town_npc);
        assert!(rescue_bound_mechanic(&mut bound));
        assert_eq!(bound.npc_type, NpcId(124));
        assert_eq!(bound.name, "Mechanic");
        assert_eq!(bound.damage, 10);
        assert!(!rescue_bound_mechanic(&mut bound)); // Cannot rescue twice
    }

    #[test]
    fn test_sleeping_angler_ocean_spawn_rescue_housing_and_quest() {
        let empty_npcs: Vec<Npc> = Vec::new();

        // 1. Ocean spawning
        assert!(!can_spawn_sleeping_angler(true, true)); // Already saved
        assert!(!can_spawn_sleeping_angler(false, false)); // Not in ocean
        assert!(can_spawn_sleeping_angler(false, true)); // Eligible on ocean beach!

        // 2. Housing arrival
        assert!(!can_angler_arrive(false, &empty_npcs, true)); // Not awakened yet
        assert!(!can_angler_arrive(true, &empty_npcs, false)); // No vacant house
        assert!(can_angler_arrive(true, &empty_npcs, true)); // Can arrive!

        let living_angler = vec![Npc::new_angler(EntityId(20), WorldPos::new(100.0, 100.0))];
        assert!(!can_angler_arrive(true, &living_angler, true)); // Already alive

        // 3. Rescue / wake up transformation
        let mut sleeping = Npc::new_sleeping_angler(EntityId(21), WorldPos::new(300.0, 100.0));
        assert_eq!(sleeping.npc_type, NpcId(376));
        assert_eq!(sleeping.name, "Sleeping Angler");
        assert_eq!(sleeping.damage, 0);
        assert!(rescue_sleeping_angler(&mut sleeping));
        assert_eq!(sleeping.npc_type, NpcId(369));
        assert_eq!(sleeping.name, "Angler");
        assert!(!rescue_sleeping_angler(&mut sleeping)); // Cannot rescue twice

        // 4. Daily fishing quest tracking
        let mut completed_quests = 0;
        assert!(!complete_angler_quest(&mut completed_quests, false));
        assert_eq!(completed_quests, 0);
        assert!(complete_angler_quest(&mut completed_quests, true));
        assert_eq!(completed_quests, 1);
        assert!(complete_angler_quest(&mut completed_quests, true));
        assert_eq!(completed_quests, 2);
    }

    #[test]
    fn test_homeless_town_arrival_and_night_leaving_1_4_5_0() {
        use terraria_core::prelude::TilePos;

        // 1. can_arrive_homeless_today
        assert!(!can_arrive_homeless_today(false, false, true, false)); // Nighttime
        assert!(!can_arrive_homeless_today(true, true, true, false)); // Already used today
        assert!(!can_arrive_homeless_today(true, false, false, false)); // Criteria not met
        assert!(!can_arrive_homeless_today(true, false, true, true)); // Already present
        assert!(can_arrive_homeless_today(true, false, true, false)); // Eligible homeless arrival!

        // 2. can_npc_arrive_homeless with active NPC list
        let living_merchant = vec![Npc::new_merchant(EntityId(30), WorldPos::new(100.0, 100.0))];
        assert!(!can_npc_arrive_homeless(
            NpcId(17),
            true,
            false,
            true,
            &living_merchant
        ));
        let empty_npcs: Vec<Npc> = Vec::new();
        assert!(can_npc_arrive_homeless(
            NpcId(17),
            true,
            false,
            true,
            &empty_npcs
        ));

        // 3. should_homeless_villager_leave_at_night
        let mut homeless_guide = Npc::new_guide(EntityId(31), WorldPos::new(100.0, 100.0));
        homeless_guide.homeless = true;
        homeless_guide.home_tile = None;

        let mut housed_guide = Npc::new_guide(EntityId(32), WorldPos::new(200.0, 100.0));
        housed_guide.homeless = false;
        housed_guide.home_tile = Some(TilePos::new(12, 12));

        // During daytime, homeless villagers stay
        assert!(!should_homeless_villager_leave_at_night(
            true,
            &homeless_guide
        ));
        // During daytime, housed villagers stay
        assert!(!should_homeless_villager_leave_at_night(
            true,
            &housed_guide
        ));
        // At night, housed villagers stay
        assert!(!should_homeless_villager_leave_at_night(
            false,
            &housed_guide
        ));
        // At night, homeless villagers leave!
        assert!(should_homeless_villager_leave_at_night(
            false,
            &homeless_guide
        ));

        // Scalar version
        assert!(should_homeless_leave_at_night(false, true, true));
        assert!(!should_homeless_leave_at_night(true, true, true));
        assert!(!should_homeless_leave_at_night(false, true, false));
        assert!(!should_homeless_leave_at_night(false, false, true));

        // 4. Batch eviction at night
        let mut npcs = vec![homeless_guide.clone(), housed_guide.clone()];
        // Daytime: 0 evicted
        assert_eq!(evict_homeless_villagers_at_night(&mut npcs, true), 0);
        assert!(npcs[0].active);
        assert!(npcs[1].active);

        // Nighttime: 1 evicted (homeless), housed remains active
        assert_eq!(evict_homeless_villagers_at_night(&mut npcs, false), 1);
        assert!(!npcs[0].active);
        assert!(npcs[0].homeless_despawn);
        assert!(npcs[1].active);
    }

    #[test]
    fn test_mechanic_shop_inventory_and_dialogue() {
        // Verify canonical Terraria item IDs agree with terraria_items::shop
        assert_eq!(ITEM_RED_WRENCH, ItemId(509));
        assert_eq!(ITEM_BLUE_WRENCH, ItemId(850));
        assert_eq!(ITEM_GREEN_WRENCH, ItemId(851));
        assert_eq!(ITEM_YELLOW_WRENCH, ItemId(3612));
        assert_eq!(ITEM_WIRE_CUTTER, ItemId(510));
        assert_eq!(ITEM_WIRE, ItemId(530));
        assert_eq!(ITEM_ACTUATOR, ItemId(849));
        assert_eq!(ITEM_INLET_PUMP, ItemId(581));
        assert_eq!(ITEM_OUTLET_PUMP, ItemId(582));

        let conditions = ShopConditions::default();
        let stock = mechanic_shop_stock(&conditions);

        // Verify exact agreement with terraria_items::shop
        assert_eq!(
            stock,
            terraria_items::shop::get_npc_shop_inventory_with_conditions(NpcId(124), &conditions)
        );

        // Verify all required items are present in stock with exact parity prices
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_RED_WRENCH && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_BLUE_WRENCH && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_GREEN_WRENCH && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_YELLOW_WRENCH && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_WIRE_CUTTER && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_WIRE && s.price_copper == 500));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_LEVER && s.price_copper == 3_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_SWITCH && s.price_copper == 2_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_RED_PRESSURE_PLATE && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_GREEN_PRESSURE_PLATE && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_GRAY_PRESSURE_PLATE && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_BROWN_PRESSURE_PLATE && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_BLUE_PRESSURE_PLATE && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_YELLOW_PRESSURE_PLATE && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_ACTUATOR && s.price_copper == 1_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_INLET_PUMP && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_OUTLET_PUMP && s.price_copper == 5_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_1_SECOND_TIMER && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_3_SECOND_TIMER && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ITEM_5_SECOND_TIMER && s.price_copper == 20_000));
        assert!(stock
            .iter()
            .any(|s| s.item.id == ItemId(2295) && s.price_copper == 200_000));

        // Total pre-Hardmode stock count is 21 items; Hardmode adds Teleporter (22 items)
        assert_eq!(stock.len(), 21);
        let hm_stock = mechanic_shop_stock(&ShopConditions {
            hardmode: true,
            ..Default::default()
        });
        assert_eq!(hm_stock.len(), 22);
        assert!(hm_stock
            .iter()
            .any(|s| s.item.id == ItemId(1263) && s.price_copper == 25_000));

        // Verify rescue dialogue
        let d1 = mechanic_rescue_dialogue(0);
        let d2 = mechanic_rescue_dialogue(1);
        assert!(!d1.is_empty());
        assert!(!d2.is_empty());
        assert_ne!(d1, d2);
    }

    #[test]
    fn test_angler_quest_fish_selection_rewards_and_dialogue() {
        // Daily quest fish selection
        let fish1 = select_daily_quest_fish(1, 0);
        let fish2 = select_daily_quest_fish(2, 0);
        assert!(!fish1.name.is_empty());
        assert!(!fish1.biome.is_empty());
        assert!(!fish2.name.is_empty());

        // Milestones
        let r5 = roll_angler_quest_rewards(5, 42);
        assert_eq!(r5.guaranteed_item, Some(ITEM_FUZZY_CARROT));

        let r10 = roll_angler_quest_rewards(10, 42);
        assert_eq!(r10.guaranteed_item, Some(ITEM_ANGLER_HAT));

        let r15 = roll_angler_quest_rewards(15, 42);
        assert_eq!(r15.guaranteed_item, Some(ITEM_ANGLER_VEST));

        let r20 = roll_angler_quest_rewards(20, 42);
        assert_eq!(r20.guaranteed_item, Some(ITEM_ANGLER_PANTS));

        let r30 = roll_angler_quest_rewards(30, 42);
        assert_eq!(r30.guaranteed_item, Some(ITEM_GOLDEN_FISHING_ROD));

        // Non-milestone quest (e.g. quest 7)
        let r7 = roll_angler_quest_rewards(7, 42);
        assert_eq!(r7.guaranteed_item, None);
        assert!(r7.bait.is_some());
        assert!(r7.secondary_item.is_some());
        assert!(r7.coins_copper > 0);

        // High quest tier receives Master Bait
        let r35 = roll_angler_quest_rewards(35, 123);
        assert_eq!(r35.bait.unwrap().0, ITEM_MASTER_BAIT);

        // Angler rescue dialogue
        let d1 = angler_rescue_dialogue(0);
        let d2 = angler_rescue_dialogue(1);
        assert!(!d1.is_empty());
        assert!(!d2.is_empty());
        assert_ne!(d1, d2);
    }

    #[test]
    fn test_expanded_town_npc_unlock_conditions_and_rescues() {
        let pos = WorldPos::new(100.0, 100.0);
        let empty: Vec<Npc> = Vec::new();

        // Dye Trader (207)
        assert!(!can_dye_trader_arrive(false, true, &empty, true));
        assert!(!can_dye_trader_arrive(true, false, &empty, true));
        assert!(can_dye_trader_arrive(true, true, &empty, true));

        // Painter (227): >= 8 Town NPCs
        let seven: Vec<Npc> = (0..7)
            .map(|i| Npc::new_guide(EntityId(i + 1), pos))
            .collect();
        let eight: Vec<Npc> = (0..8)
            .map(|i| Npc::new_guide(EntityId(i + 1), pos))
            .collect();
        assert!(!can_painter_arrive(&seven, true));
        assert!(can_painter_arrive(&eight, true));

        // Party Girl (208): >= 14 Town NPCs
        let thirteen: Vec<Npc> = (0..13)
            .map(|i| Npc::new_guide(EntityId(i + 1), pos))
            .collect();
        let fourteen: Vec<Npc> = (0..14)
            .map(|i| Npc::new_guide(EntityId(i + 1), pos))
            .collect();
        assert!(!can_party_girl_arrive(&thirteen, true));
        assert!(can_party_girl_arrive(&fourteen, true));

        // Stylist (353) rescue
        let mut webbed = Npc::new_webbed_stylist(EntityId(50), pos);
        assert_eq!(webbed.npc_type, NPC_WEBBED_STYLIST);
        assert!(rescue_webbed_stylist(&mut webbed));
        assert_eq!(webbed.npc_type, NPC_STYLIST);
        assert!(can_stylist_arrive(true, &empty, true));

        // Zoologist (633): >= 10% bestiary
        assert!(!can_zoologist_arrive(9.9, &empty, true));
        assert!(can_zoologist_arrive(10.0, &empty, true));

        // Golfer (588) & Tavernkeep (550)
        assert!(!can_golfer_arrive(false, &empty, true));
        assert!(can_golfer_arrive(true, &empty, true));
        let mut unconscious = Npc::new_unconscious_man(EntityId(51), pos);
        assert!(rescue_unconscious_man(&mut unconscious));
        assert_eq!(unconscious.npc_type, NPC_TAVERNKEEP);
        assert!(!can_tavernkeep_arrive(false, true, &empty, true));
        assert!(can_tavernkeep_arrive(true, true, &empty, true));

        // Steampunker (178), Pirate (229), Truffle (160), Cyborg (209)
        assert!(!can_steampunker_arrive(false, &empty, true));
        assert!(can_steampunker_arrive(true, &empty, true));
        assert!(!can_pirate_arrive(false, &empty, true));
        assert!(can_pirate_arrive(true, &empty, true));
        assert!(!can_truffle_arrive(false, true, &empty));
        assert!(!can_truffle_arrive(true, false, &empty));
        assert!(can_truffle_arrive(true, true, &empty));
        assert!(!can_cyborg_arrive(false, &empty, true));
        assert!(can_cyborg_arrive(true, &empty, true));

        // Tax Collector (441): purify Tortured Soul (534) in Underworld
        let mut soul = Npc::new_tortured_soul(EntityId(60), pos);
        assert!(!soul.friendly);
        assert!(!purify_tortured_soul(&mut soul, false));
        assert!(purify_tortured_soul(&mut soul, true));
        assert_eq!(soul.npc_type, NPC_TAX_COLLECTOR);
        assert!(soul.friendly && soul.town_npc);
        assert!(can_tax_collector_arrive(true, &empty, true));
        assert_eq!(calculate_tax_collector_savings(10, 60), 30_000);
        assert_eq!(calculate_tax_collector_savings(25, 1000), 250_000);

        // Princess (663): requires all 24 core Town NPCs
        let mut all_core: Vec<Npc> = CORE_TOWN_NPCS_FOR_PRINCESS
            .iter()
            .enumerate()
            .map(|(i, &npc_id)| {
                Npc::new_town_npc_by_id(EntityId(i as u32 + 100), npc_id, pos).unwrap()
            })
            .collect();
        assert!(can_princess_arrive(&all_core, true));
        all_core.pop();
        assert!(
            !can_princess_arrive(&all_core, true),
            "Missing even 1 core NPC must block Princess arrival"
        );

        // Traveling Merchant (368): daytime + >= 2 Town NPCs
        assert!(!can_traveling_merchant_visit(false, &all_core));
        assert!(!can_traveling_merchant_visit(true, &empty));
        assert!(can_traveling_merchant_visit(true, &all_core));
    }

    #[test]
    fn test_town_npc_happiness_and_pylon_selling_rules() {
        // Every core NPC + Princess has a happiness profile
        for &npc_id in CORE_TOWN_NPCS_FOR_PRINCESS {
            assert!(
                town_npc_happiness(npc_id).is_some(),
                "Missing happiness entry for {npc_id:?}"
            );
        }
        assert!(town_npc_happiness(NPC_PRINCESS).is_some());

        // Goblin Tinkerer in Cavern with Mechanic (loved) + solitude -> <= 0.90 -> sells Cavern Pylon (4917)
        let goblin_mult = calculate_happiness_price_multiplier(
            NPC_GOBLIN_TINKERER,
            PylonBiome::Cavern,
            &[NPC_MECHANIC],
            1,
        );
        assert!(goblin_mult <= PYLON_HAPPINESS_THRESHOLD);
        let cavern_pylon =
            pylon_shop_item_if_happy(NPC_GOBLIN_TINKERER, PylonBiome::Cavern, goblin_mult).unwrap();
        assert_eq!(cavern_pylon.item.id, ItemId(4917));

        // Merchant in Desert (disliked) with Angler (hated) -> > 0.90 -> NO pylon
        let unhappy_mult = calculate_happiness_price_multiplier(
            NPC_MERCHANT,
            PylonBiome::Desert,
            &[NPC_ANGLER],
            1,
        );
        assert!(unhappy_mult > PYLON_HAPPINESS_THRESHOLD);
        assert!(pylon_shop_item_if_happy(NPC_MERCHANT, PylonBiome::Desert, unhappy_mult).is_none());

        // All 8 biome pylons map to canonical IDs (4876, 4875, 4916..=4921)
        let biome_pylons = [
            (PylonBiome::Forest, ItemId(4876)),
            (PylonBiome::Jungle, ItemId(4875)),
            (PylonBiome::Hallow, ItemId(4916)),
            (PylonBiome::Cavern, ItemId(4917)),
            (PylonBiome::Ocean, ItemId(4918)),
            (PylonBiome::Desert, ItemId(4919)),
            (PylonBiome::Snow, ItemId(4920)),
            (PylonBiome::Mushroom, ItemId(4921)),
        ];
        for (biome, expected_id) in biome_pylons {
            let item = pylon_shop_item_if_happy(NPC_STEAMPUNKER, biome, 0.85).unwrap();
            assert_eq!(item.item.id, expected_id);
        }
        // Invalid biome or non-vendor NPCs never sell pylons
        assert!(pylon_shop_item_if_happy(NPC_STEAMPUNKER, PylonBiome::Other, 0.75).is_none());
        assert!(pylon_shop_item_if_happy(NPC_GUIDE, PylonBiome::Forest, 0.75).is_none());
        assert!(
            pylon_shop_item_if_happy(NPC_TRAVELING_MERCHANT, PylonBiome::Forest, 0.75).is_none()
        );

        // town_npc_shop_with_pylon appends the biome pylon when happy
        let happy_shop = town_npc_shop_with_pylon(
            NPC_TRUFFLE,
            &ShopConditions::default(),
            PylonBiome::Mushroom,
            0.85,
        );
        assert!(happy_shop.iter().any(|s| s.item.id == ItemId(4921)));
    }

    #[test]
    fn test_expanded_town_npc_shops_and_traveling_merchant_rotation() {
        let day_hm = ShopConditions {
            is_daytime: true,
            hardmode: true,
            blood_moon: true,
            crimson_world: false,
            in_graveyard: true,
            ..Default::default()
        };

        // Steampunker (178): Clentaminator (779), Solutions, Teleporter, Jetpack, Steampunk Wings
        let steam = town_npc_shop_for_id(NPC_STEAMPUNKER, &day_hm);
        assert!(steam.iter().any(|s| s.item.id == ItemId(779))); // Clentaminator
        assert!(steam.iter().any(|s| s.item.id == ItemId(780))); // Green Solution
        assert!(steam.iter().any(|s| s.item.id == ItemId(781))); // Blue Solution
        assert!(steam.iter().any(|s| s.item.id == ItemId(782))); // Purple Solution (Blood Moon)
        assert!(steam.iter().any(|s| s.item.id == ItemId(1263))); // Teleporter
        assert!(steam.iter().any(|s| s.item.id == ItemId(748))); // Jetpack
        assert!(steam.iter().any(|s| s.item.id == ItemId(948))); // Steampunk Wings

        // All other new vendor NPCs return non-empty authentic stock
        for npc_id in [
            NPC_DYE_TRADER,
            NPC_PAINTER,
            NPC_PARTY_GIRL,
            NPC_STYLIST,
            NPC_ZOOLOGIST,
            NPC_GOLFER,
            NPC_TAVERNKEEP,
            NPC_WIZARD,
            NPC_PIRATE,
            NPC_TRUFFLE,
            NPC_CYBORG,
            NPC_PRINCESS,
        ] {
            let stock = town_npc_shop_for_id(npc_id, &day_hm);
            assert!(!stock.is_empty(), "Expected non-empty shop for {npc_id:?}");
        }
        // Tax Collector has no shop
        assert!(town_npc_shop_for_id(NPC_TAX_COLLECTOR, &day_hm).is_empty());

        // Traveling Merchant: rotating daytime stock, empty at night
        let day1 = traveling_merchant_rotating_shop(1, &day_hm);
        let day2 = traveling_merchant_rotating_shop(2, &day_hm);
        assert_eq!(day1.len(), 7); // 6 base + 1 Hardmode bonus
        assert_eq!(day2.len(), 7);
        assert_ne!(day1, day2, "Rotating stock must vary by day seed");
        let night = ShopConditions {
            is_daytime: false,
            ..day_hm
        };
        assert!(town_npc_shop_for_id(NPC_TRAVELING_MERCHANT, &night).is_empty());
    }
}
