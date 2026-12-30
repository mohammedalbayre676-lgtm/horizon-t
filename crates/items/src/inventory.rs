//! Standard Terraria player inventory (50 inventory + 4 coins + 4 ammo + trash).

use crate::item::Item;
use crate::registry::ItemRegistry;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::ItemId;

#[inline]
pub const fn is_arrow(id: terraria_core::prelude::ItemId) -> bool {
    matches!(
        id.0,
        40      // Wooden Arrow
        | 41    // Flaming Arrow
        | 47    // Unholy Arrow
        | 51    // Jester's Arrow
        | 265   // Hellfire Arrow
        | 516   // Holy Arrow
        | 545   // Cursed Arrow
        | 988   // Frostburn Arrow
        | 1235  // Chlorophyte Arrow
        | 1334  // Ichor Arrow
        | 1341  // Venom Arrow
        | 3568 // Luminite Arrow
    )
}

#[inline]
pub const fn is_ammo(id: terraria_core::prelude::ItemId) -> bool {
    is_arrow(id)
        || matches!(
            id.0,
            97      // Musket Ball
            | 234   // Meteor Shot
            | 278   // Silver Bullet
            | 515   // Crystal Bullet (also Empty Bullet legacy ID)
            | 546   // Cursed Bullet
            | 1179  // Chlorophyte Bullet
            | 1302  // High Velocity Bullet
            | 1335  // Ichor Bullet
            | 1342  // Venom Bullet
            | 3567 // Luminite Bullet
        )
}

#[inline]
pub const fn coin_copper_value(id: terraria_core::prelude::ItemId) -> Option<i64> {
    match id.0 {
        71 => Some(1),
        72 => Some(100),
        73 => Some(10_000),
        74 => Some(1_000_000),
        _ => None,
    }
}

#[inline]
pub const fn is_coin(id: terraria_core::prelude::ItemId) -> bool {
    coin_copper_value(id).is_some()
}

fn stack_existing_into(target: &mut [Item], item: &mut Item, max_stack: i32) -> bool {
    for slot in target {
        if slot.id == item.id && slot.stack < max_stack {
            let space = max_stack - slot.stack;
            let add = space.min(item.stack);
            slot.stack += add;
            item.stack -= add;
            if item.stack <= 0 {
                return true;
            }
        }
    }
    false
}

fn fill_empty_into(target: &mut [Item], item: &mut Item, max_stack: i32) -> bool {
    for slot in target {
        if slot.is_empty() {
            let placed_stack = item.stack.min(max_stack);
            *slot = Item {
                id: item.id,
                stack: placed_stack,
                prefix: item.prefix,
                favorite: item.favorite,
            };
            item.stack -= placed_stack;
            if item.stack <= 0 {
                return true;
            }
        }
    }
    false
}

pub const INVENTORY_SIZE: usize = 50;
pub const HOTBAR_SIZE: usize = 10;
pub const COIN_SLOTS: usize = 4;
pub const AMMO_SLOTS: usize = 4;
pub const ARMOR_SLOTS: usize = 3;
pub const ACCESSORY_SLOTS: usize = 6;
pub const BANK_SLOTS: usize = 40;
pub const LOADOUT_COUNT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetBonus {
    Wood,
    Copper,
    Iron,
    Silver,
    Gold,
    Meteor,
    Shadow,
    Crimson,
    Jungle,
    Necro,
    Ninja,
    Bee,
    Molten,
    // Hardmode & Endgame armor sets
    Cobalt,
    Palladium,
    Mythril,
    Orichalcum,
    Adamantite,
    Titanium,
    Hallowed,
    Chlorophyte,
    Turtle,
    Beetle,
    Shroomite,
    Spectre,
    Spooky,
    Tiki,
    SolarFlare,
    Vortex,
    Nebula,
    Stardust,
    // Expanded Terraria 1.4.5.0 armor sets
    Tin,
    Lead,
    Tungsten,
    Platinum,
    Cactus,
    Fossil,
    Gladiator,
    ObsidianOutlaw,
    Spider,
    Forbidden,
    Frost,
    Squire,
    Huntress,
    Apprentice,
    Monk,
    ValhallaKnight,
    RedRiding,
    DarkArtist,
    ShinobiInfiltrator,
    CrystalAssassin,
    AshWood,
    Pumpkin,
    Pearlwood,
    BorealWood,
    PalmWood,
    RichMahogany,
    Ebonwood,
    Shadewood,
    Angler,
    Mining,
    AncientShadow,
    AncientCobalt,
    AncientHallowed,
    Rain,
    Eskimo,
}

/// Active informational accessory readouts aggregated from inventory, Void Vault, and accessories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InfoAccessoryFlags {
    pub watch: bool,
    pub weather_radio: bool,
    pub sextant: bool,
    pub fishermans_pocket_guide: bool,
    pub metal_detector: bool,
    pub stopwatch: bool,
    pub dps_meter: bool,
    pub tally_counter: bool,
    pub lifeform_analyzer: bool,
    pub radar: bool,
    pub depth_meter: bool,
    pub compass: bool,
}

impl InfoAccessoryFlags {
    /// Returns `true` when all 12 informational readouts are active (e.g. PDA / Cell Phone / Shellphone).
    #[inline]
    pub const fn all_enabled(&self) -> bool {
        self.watch
            && self.weather_radio
            && self.sextant
            && self.fishermans_pocket_guide
            && self.metal_detector
            && self.stopwatch
            && self.dps_meter
            && self.tally_counter
            && self.lifeform_analyzer
            && self.radar
            && self.depth_meter
            && self.compass
    }

    /// Returns the number of active informational readouts (`0..=12`).
    #[inline]
    pub const fn enabled_count(&self) -> u8 {
        self.watch as u8
            + self.weather_radio as u8
            + self.sextant as u8
            + self.fishermans_pocket_guide as u8
            + self.metal_detector as u8
            + self.stopwatch as u8
            + self.dps_meter as u8
            + self.tally_counter as u8
            + self.lifeform_analyzer as u8
            + self.radar as u8
            + self.depth_meter as u8
            + self.compass as u8
    }

    /// Enables all 12 informational readouts.
    #[inline]
    pub fn enable_all(&mut self) {
        self.watch = true;
        self.weather_radio = true;
        self.sextant = true;
        self.fishermans_pocket_guide = true;
        self.metal_detector = true;
        self.stopwatch = true;
        self.dps_meter = true;
        self.tally_counter = true;
        self.lifeform_analyzer = true;
        self.radar = true;
        self.depth_meter = true;
        self.compass = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquipmentStatModifiers {
    pub max_mana_bonus: i32,
    pub mana_cost_mult: f32,
    pub magic_damage_mult: f32,
    pub magic_crit_bonus: f32,
    pub melee_crit_bonus: f32,
    pub ranged_crit_bonus: f32,
    pub all_crit_bonus: f32,
    pub acceleration_mult: f32,
    pub melee_speed_mult: f32,
    pub melee_damage_mult: f32,
    pub ranged_damage_mult: f32,
    pub all_damage_mult: f32,
    pub movement_speed_mult: f32,
    pub space_gun_zero_mana: bool,
    pub has_shadow_trail: bool,
    pub rapid_health_regen: bool,
    pub ammo_conservation_chance: f32,
    pub summon_damage_mult: f32,
    pub max_minions_bonus: i32,
    pub defense_bonus: i32,
    pub auto_mana: bool,
    pub emits_light: bool,
    pub light_radius: f32,
    pub fire_immunity: bool,
    pub damage_reduction: f32,
    pub thorns_reflect: f32,
    pub stealth_mode: bool,
    pub holy_protection_dodge: bool,
    pub shadow_dodge_shards: bool,
    pub life_regen_bonus: i32,
    pub life_steal_on_magic: bool,
    pub homing_magic_orbs: bool,
    pub solar_shield_dash: bool,
    pub nebula_boosters: bool,
    pub stardust_guardian: bool,
    pub leaf_crystal: bool,
    pub flower_petals: bool,
    pub beetle_might: bool,
    pub beetle_endurance: bool,
    pub whip_range_mult: f32,
    pub max_sentries_bonus: i32,
    pub mining_speed_mult: f32,
    pub fishing_power_bonus: i32,
    pub knockback_immunity: bool,
    pub extra_jumps: u8,
    pub jump_height_boost: bool,
    pub sprint_boots: bool,
    pub rocket_flight: bool,
    pub water_walking: bool,
    pub lava_immunity_ticks: u32,
    pub infinite_flight: bool,
    pub dash_ability: bool,
    pub dodge_chance: f32,
    pub fall_damage_immunity: bool,
    pub debuff_immunity_ankh: bool,
    pub royal_gel_slime_friendly: bool,
    pub hive_pack_bees: bool,
    pub shiny_stone_regen: bool,
    pub tile_reach_bonus: i32,
    pub arctic_diving: bool,
    pub frostburn_attacks: bool,
    pub fire_attacks: bool,
    pub forbidden_storm: bool,
    pub auto_swing: bool,
    pub whip_speed_mult: f32,
    pub fire_block_immunity: bool,
}

impl Default for EquipmentStatModifiers {
    fn default() -> Self {
        Self {
            max_mana_bonus: 0,
            mana_cost_mult: 1.0,
            magic_damage_mult: 1.0,
            magic_crit_bonus: 0.0,
            melee_crit_bonus: 0.0,
            ranged_crit_bonus: 0.0,
            all_crit_bonus: 0.0,
            acceleration_mult: 1.0,
            melee_speed_mult: 1.0,
            melee_damage_mult: 1.0,
            ranged_damage_mult: 1.0,
            all_damage_mult: 1.0,
            movement_speed_mult: 1.0,
            space_gun_zero_mana: false,
            has_shadow_trail: false,
            rapid_health_regen: false,
            ammo_conservation_chance: 0.0,
            summon_damage_mult: 1.0,
            max_minions_bonus: 0,
            defense_bonus: 0,
            auto_mana: false,
            emits_light: false,
            light_radius: 0.0,
            fire_immunity: false,
            damage_reduction: 0.0,
            thorns_reflect: 0.0,
            stealth_mode: false,
            holy_protection_dodge: false,
            shadow_dodge_shards: false,
            life_regen_bonus: 0,
            life_steal_on_magic: false,
            homing_magic_orbs: false,
            solar_shield_dash: false,
            nebula_boosters: false,
            stardust_guardian: false,
            leaf_crystal: false,
            flower_petals: false,
            beetle_might: false,
            beetle_endurance: false,
            whip_range_mult: 1.0,
            max_sentries_bonus: 0,
            mining_speed_mult: 1.0,
            fishing_power_bonus: 0,
            knockback_immunity: false,
            extra_jumps: 0,
            jump_height_boost: false,
            sprint_boots: false,
            rocket_flight: false,
            water_walking: false,
            lava_immunity_ticks: 0,
            infinite_flight: false,
            dash_ability: false,
            dodge_chance: 0.0,
            fall_damage_immunity: false,
            debuff_immunity_ankh: false,
            royal_gel_slime_friendly: false,
            hive_pack_bees: false,
            shiny_stone_regen: false,
            tile_reach_bonus: 0,
            arctic_diving: false,
            frostburn_attacks: false,
            fire_attacks: false,
            forbidden_storm: false,
            auto_swing: false,
            whip_speed_mult: 1.0,
            fire_block_immunity: false,
        }
    }
}

/// Saved equipment loadout snapshot (Terraria 1.4.4+ 3-loadout system).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentLoadout {
    pub armor: [Item; ARMOR_SLOTS],
    #[serde(default)]
    pub vanity_armor: [Item; ARMOR_SLOTS],
    #[serde(with = "serde_accessory_slots")]
    pub accessories: [Item; ACCESSORY_SLOTS],
}

impl Default for EquipmentLoadout {
    fn default() -> Self {
        Self {
            armor: [Item::EMPTY; ARMOR_SLOTS],
            vanity_armor: [Item::EMPTY; ARMOR_SLOTS],
            accessories: [Item::EMPTY; ACCESSORY_SLOTS],
        }
    }
}

fn default_personal_bank() -> Vec<Item> {
    vec![Item::EMPTY; BANK_SLOTS]
}

fn default_loadouts() -> Vec<EquipmentLoadout> {
    vec![EquipmentLoadout::default(); LOADOUT_COUNT]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    #[serde(with = "serde_slots")]
    pub slots: [Item; INVENTORY_SIZE],
    pub coins: [Item; COIN_SLOTS],
    pub ammo: [Item; AMMO_SLOTS],
    pub armor: [Item; ARMOR_SLOTS],
    #[serde(default)]
    pub vanity_armor: [Item; ARMOR_SLOTS],
    #[serde(with = "serde_accessory_slots")]
    pub accessories: [Item; ACCESSORY_SLOTS],
    #[serde(with = "serde_bank_slots")]
    pub bank: [Item; BANK_SLOTS],
    pub trash: Item,
    pub selected_slot: usize,
    #[serde(default)]
    pub demon_heart_used: bool,
    #[serde(default = "default_personal_bank")]
    pub piggy_bank: Vec<Item>,
    #[serde(default = "default_personal_bank")]
    pub safe: Vec<Item>,
    #[serde(default = "default_personal_bank")]
    pub defenders_forge: Vec<Item>,
    #[serde(default = "default_personal_bank")]
    pub void_vault: Vec<Item>,
    #[serde(default)]
    pub active_loadout: usize,
    #[serde(default = "default_loadouts")]
    pub saved_loadouts: Vec<EquipmentLoadout>,
}

mod serde_slots {
    use super::*;
    use serde::{de::SeqAccess, de::Visitor, Deserializer, Serializer};

    pub fn serialize<S>(slots: &[Item; INVENTORY_SIZE], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(INVENTORY_SIZE))?;
        for item in slots {
            seq.serialize_element(item)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[Item; INVENTORY_SIZE], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ItemArrayVisitor;

        impl<'de> Visitor<'de> for ItemArrayVisitor {
            type Value = [Item; INVENTORY_SIZE];

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an array of 50 Items")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut arr = [Item::EMPTY; INVENTORY_SIZE];
                for slot in &mut arr {
                    if let Some(item) = seq.next_element()? {
                        *slot = item;
                    }
                }
                Ok(arr)
            }
        }

        deserializer.deserialize_seq(ItemArrayVisitor)
    }
}

mod serde_bank_slots {
    use super::*;
    use serde::{de::SeqAccess, de::Visitor, Deserializer, Serializer};

    pub fn serialize<S>(slots: &[Item; BANK_SLOTS], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(BANK_SLOTS))?;
        for item in slots {
            seq.serialize_element(item)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[Item; BANK_SLOTS], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BankArrayVisitor;

        impl<'de> Visitor<'de> for BankArrayVisitor {
            type Value = [Item; BANK_SLOTS];

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an array of 40 Items")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut arr = [Item::EMPTY; BANK_SLOTS];
                for slot in &mut arr {
                    if let Some(item) = seq.next_element()? {
                        *slot = item;
                    }
                }
                Ok(arr)
            }
        }

        deserializer.deserialize_seq(BankArrayVisitor)
    }
}

mod serde_accessory_slots {
    use super::*;
    use serde::{de::SeqAccess, de::Visitor, Deserializer, Serializer};

    pub fn serialize<S>(slots: &[Item; ACCESSORY_SLOTS], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(ACCESSORY_SLOTS))?;
        for item in slots {
            seq.serialize_element(item)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[Item; ACCESSORY_SLOTS], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AccessoryArrayVisitor;

        impl<'de> Visitor<'de> for AccessoryArrayVisitor {
            type Value = [Item; ACCESSORY_SLOTS];

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an array of Items for accessory slots")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut arr = [Item::EMPTY; ACCESSORY_SLOTS];
                let mut idx = 0;
                while let Some(item) = seq.next_element()? {
                    if idx < ACCESSORY_SLOTS {
                        arr[idx] = item;
                        idx += 1;
                    }
                }
                Ok(arr)
            }
        }

        deserializer.deserialize_seq(AccessoryArrayVisitor)
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: [Item::EMPTY; INVENTORY_SIZE],
            coins: [Item::EMPTY; COIN_SLOTS],
            ammo: [Item::EMPTY; AMMO_SLOTS],
            armor: [Item::EMPTY; ARMOR_SLOTS],
            vanity_armor: [Item::EMPTY; ARMOR_SLOTS],
            accessories: [Item::EMPTY; ACCESSORY_SLOTS],
            bank: [Item::EMPTY; BANK_SLOTS],
            trash: Item::EMPTY,
            selected_slot: 0,
            demon_heart_used: false,
            piggy_bank: default_personal_bank(),
            safe: default_personal_bank(),
            defenders_forge: default_personal_bank(),
            void_vault: default_personal_bank(),
            active_loadout: 0,
            saved_loadouts: default_loadouts(),
        }
    }
}

impl Inventory {
    /// Social armor affects appearance only; all combat calculations use `armor`.
    pub fn visible_armor(&self, slot: usize) -> terraria_core::ids::ItemId {
        if self.vanity_armor[slot].is_empty() {
            self.armor[slot].id
        } else {
            self.vanity_armor[slot].id
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn active_item(&self) -> &Item {
        &self.slots[self.selected_slot]
    }

    #[inline]
    pub fn active_item_mut(&mut self) -> &mut Item {
        &mut self.slots[self.selected_slot]
    }

    #[inline]
    pub fn get_slot(&self, idx: usize) -> Option<&Item> {
        if idx < self.slots.len() && !self.slots[idx].is_empty() {
            Some(&self.slots[idx])
        } else {
            None
        }
    }

    #[inline]
    pub fn select_slot(&mut self, slot: usize) {
        if slot < 10 {
            self.selected_slot = slot;
        }
    }

    #[inline]
    pub fn select_next_slot(&mut self) {
        self.selected_slot = (self.selected_slot + 1) % 10;
    }

    #[inline]
    pub fn select_prev_slot(&mut self) {
        self.selected_slot = if self.selected_slot == 0 {
            9
        } else {
            self.selected_slot - 1
        };
    }

    #[inline]
    pub const fn is_arrow(id: terraria_core::prelude::ItemId) -> bool {
        crate::inventory::is_arrow(id)
    }

    #[inline]
    pub const fn is_ammo(id: terraria_core::prelude::ItemId) -> bool {
        crate::inventory::is_ammo(id)
    }

    #[inline]
    pub const fn is_coin(id: terraria_core::prelude::ItemId) -> bool {
        crate::inventory::is_coin(id)
    }

    /// Attempts to add an item to the inventory, routing coins through `add_coins`,
    /// preferring ammo slots for ammunition, stacking with existing items first,
    /// and occupying empty slots afterward. Returns any leftover item if full.
    pub fn add_item(&mut self, mut item: Item, max_stack: i32) -> Option<Item> {
        if item.is_empty() {
            return None;
        }

        if let Some(unit_copper) = coin_copper_value(item.id) {
            self.add_coins(unit_copper.saturating_mul(i64::from(item.stack)));
            return None;
        }

        if max_stack <= 0 {
            return Some(item);
        }

        if is_ammo(item.id) {
            if stack_existing_into(&mut self.ammo, &mut item, max_stack)
                || stack_existing_into(&mut self.slots, &mut item, max_stack)
                || fill_empty_into(&mut self.ammo, &mut item, max_stack)
                || fill_empty_into(&mut self.slots, &mut item, max_stack)
            {
                return None;
            }
            return Some(item);
        }

        if stack_existing_into(&mut self.slots, &mut item, max_stack)
            || fill_empty_into(&mut self.slots, &mut item, max_stack)
        {
            return None;
        }

        // Return leftover if inventory is completely full
        Some(item)
    }

    /// Counts total units of `id` across inventory and ammo slots.
    pub fn count_item(&self, id: terraria_core::prelude::ItemId) -> i32 {
        let mut total = 0;
        for slot in &self.slots {
            if slot.id == id {
                total += slot.stack;
            }
        }
        for slot in &self.ammo {
            if slot.id == id {
                total += slot.stack;
            }
        }
        total
    }

    /// Checks if inventory contains at least `count` units of `id`.
    pub fn has_item(&self, id: terraria_core::prelude::ItemId, count: i32) -> bool {
        let mut total = 0;
        for slot in self.slots.iter().chain(&self.ammo) {
            if slot.id == id {
                total += slot.stack;
                if total >= count {
                    return true;
                }
            }
        }
        false
    }

    /// Consumes items from ammo slots first, then inventory. Failure is atomic.
    pub fn consume_item(&mut self, id: terraria_core::prelude::ItemId, mut count: i32) -> bool {
        if !self.has_item(id, count) {
            return false;
        }

        for slot in self.ammo.iter_mut().chain(&mut self.slots) {
            if slot.id == id {
                let take = slot.stack.min(count);
                slot.stack -= take;
                count -= take;
                if slot.stack <= 0 {
                    slot.clear();
                }
                if count <= 0 {
                    break;
                }
            }
        }
        true
    }

    /// Returns the defense rating provided by an individual armor piece.
    pub fn get_piece_defense(item_id: terraria_core::prelude::ItemId) -> i32 {
        match item_id.0 {
            89 => 1,  // Copper Helmet
            80 => 2,  // Copper Chainmail
            76 => 1,  // Copper Greaves
            90 => 2,  // Iron Helmet
            81 => 3,  // Iron Chainmail
            77 => 2,  // Iron Greaves
            91 => 3,  // Silver Helmet
            82 => 4,  // Silver Chainmail
            78 => 3,  // Silver Greaves
            92 => 4,  // Gold Helmet
            83 => 5,  // Gold Chainmail
            79 => 4,  // Gold Greaves
            727 => 1, // Wood Helmet
            728 => 1, // Wood Breastplate
            729 => 0, // Wood Greaves
            730..=732 | 924..=926 => crate::equipment::piece_defense(item_id),
            123 => 5,       // Meteor Helmet
            124 => 6,       // Meteor Suit
            125 => 5,       // Meteor Leggings
            102 | 956 => 6, // Shadow / Ancient Shadow Helmet
            101 | 957 => 7, // Shadow / Ancient Shadow Scalemail
            100 | 958 => 6, // Shadow / Ancient Shadow Greaves
            792 => 6,       // Crimson Helmet
            793 => 7,       // Crimson Scalemail
            794 => 6,       // Crimson Greaves
            228 => 5,       // Jungle Hat
            229 => 6,       // Jungle Shirt
            230 => 6,       // Jungle Pants
            151 => 6,       // Necro Helmet
            152 => 7,       // Necro Breastplate
            153 => 6,       // Necro Greaves
            256 => 2,       // Ninja Hood
            257 => 4,       // Ninja Shirt
            258 => 3,       // Ninja Pants
            2361 => 4,      // Bee Headgear
            2362 => 5,      // Bee Breastplate
            2363 => 4,      // Bee Greaves
            2367 => 1,      // Angler Hat
            2368 => 2,      // Angler Vest
            2369 => 1,      // Angler Pants
            231 => 8,       // Molten Helmet
            232 => 9,       // Molten Breastplate
            233 => 8,       // Molten Greaves
            // Hardmode Ore Armor (Cobalt / Palladium / Mythril / Orichalcum / Adamantite / Titanium)
            371 => 3,   // Cobalt Hat
            372 => 11,  // Cobalt Helmet
            373 => 4,   // Cobalt Mask
            374 => 8,   // Cobalt Breastplate
            375 => 7,   // Cobalt Leggings
            1205 => 14, // Palladium Mask
            1206 => 5,  // Palladium Helmet
            1207 => 3,  // Palladium Headgear
            1208 => 10, // Palladium Breastplate
            1209 => 8,  // Palladium Leggings
            376 => 3,   // Mythril Hood
            377 => 16,  // Mythril Helmet
            378 => 6,   // Mythril Hat
            379 => 12,  // Mythril Chainmail
            380 => 9,   // Mythril Greaves
            1210 => 19, // Orichalcum Mask
            1211 => 7,  // Orichalcum Helmet
            1212 => 4,  // Orichalcum Headgear
            1213 => 13, // Orichalcum Breastplate
            1214 => 10, // Orichalcum Leggings
            400 => 4,   // Adamantite Headgear
            401 => 22,  // Adamantite Helmet
            402 => 8,   // Adamantite Mask
            403 => 16,  // Adamantite Breastplate
            404 => 12,  // Adamantite Leggings
            1215 => 23, // Titanium Mask
            1216 => 8,  // Titanium Helmet
            1217 => 4,  // Titanium Headgear
            1218 => 15, // Titanium Breastplate
            1219 => 11, // Titanium Leggings
            // Post-Mech & Plantera Armor (Hallowed / Chlorophyte / Turtle / Beetle / Shroomite / Spectre / Spooky / Tiki)
            559 => 24,         // Hallowed Mask
            553 => 9,          // Hallowed Helmet
            558 => 5,          // Hallowed Headgear
            4873 => 1,         // Hallowed Hood
            551 => 15,         // Hallowed Plate Mail
            552 => 11,         // Hallowed Greaves
            1001 => 20,        // Chlorophyte Mask
            1002 => 13,        // Chlorophyte Helmet
            1003 => 7,         // Chlorophyte Headgear
            1004 => 18,        // Chlorophyte Plate Mail
            1005 => 13,        // Chlorophyte Greaves
            1316 => 21,        // Turtle Helmet
            1317 => 27,        // Turtle Scale Mail
            1318 => 17,        // Turtle Leggings
            2199 => 23,        // Beetle Helmet
            2200 => 20,        // Beetle Scale Mail
            2201 => 32,        // Beetle Shell
            2202 => 18,        // Beetle Leggings
            1546..=1548 => 11, // Shroomite Headgear / Mask / Helmet
            1549 => 24,        // Shroomite Breastplate
            1550 => 16,        // Shroomite Leggings
            1503 => 6,         // Spectre Hood
            2189 => 18,        // Spectre Mask
            1504 => 14,        // Spectre Robe
            1505 => 10,        // Spectre Pants
            1832 => 9,         // Spooky Helmet
            1833 => 11,        // Spooky Breastplate
            1834 => 10,        // Spooky Leggings
            1159 => 6,         // Tiki Mask
            1160 => 17,        // Tiki Shirt
            1161 => 12,        // Tiki Pants
            // Lunar Endgame Armor (Solar Flare / Vortex / Nebula / Stardust)
            2763 => 24, // Solar Flare Helmet
            2764 => 34, // Solar Flare Breastplate
            2765 => 20, // Solar Flare Leggings
            2757 => 14, // Vortex Helmet
            2758 => 28, // Vortex Breastplate
            2759 => 20, // Vortex Leggings
            2760 => 14, // Nebula Helmet
            2761 => 18, // Nebula Breastplate
            2762 => 14, // Nebula Leggings
            3381 => 10, // Stardust Helmet
            3382 => 16, // Stardust Plate
            3383 => 12, // Stardust Leggings
            other => u16::try_from(other)
                .ok()
                .and_then(crate::full_catalog::lookup_catalog_item)
                .map_or(0, |row| i32::from(row.defense.max(0))),
        }
    }

    /// Checks if a full matching armor set is equipped, returning the SetBonus and bonus defense.
    ///
    /// Preserves legacy `SetBonus::Wood` for Ebonwood/Shadewood and `SetBonus::Shadow` for
    /// mixed/Ancient Shadow pieces. Use [`Self::canonical_set_bonus`] when distinguishing
    /// `Ebonwood`, `Shadewood`, and `AncientShadow` variants.
    pub fn set_bonus(&self) -> Option<(SetBonus, i32)> {
        let h = self.armor[0].id.0;
        let b = self.armor[1].id.0;
        let l = self.armor[2].id.0;
        if h == 89 && b == 80 && l == 76 {
            Some((SetBonus::Copper, 2))
        } else if h == 687 && b == 688 && l == 689 {
            Some((SetBonus::Tin, 2))
        } else if h == 90 && b == 81 && l == 77 {
            Some((SetBonus::Iron, 2))
        } else if h == 690 && b == 691 && l == 692 {
            Some((SetBonus::Lead, 3))
        } else if h == 91 && b == 82 && l == 78 {
            Some((SetBonus::Silver, 3))
        } else if h == 693 && b == 694 && l == 695 {
            Some((SetBonus::Tungsten, 3))
        } else if h == 92 && b == 83 && l == 79 {
            Some((SetBonus::Gold, 3))
        } else if h == 696 && b == 697 && l == 698 {
            Some((SetBonus::Platinum, 4))
        } else if h == 727 && b == 728 && l == 729 {
            Some((SetBonus::Wood, 1))
        } else if (h == 730 && b == 731 && l == 732) || (h == 924 && b == 925 && l == 926) {
            crate::equipment::set_bonus(&self.armor)
        } else if h == 733 && b == 734 && l == 735 {
            Some((SetBonus::RichMahogany, 1))
        } else if h == 736 && b == 737 && l == 738 {
            Some((SetBonus::Pearlwood, 1))
        } else if h == 2509 && b == 2510 && l == 2511 {
            Some((SetBonus::BorealWood, 1))
        } else if h == 2512 && b == 2513 && l == 2514 {
            Some((SetBonus::PalmWood, 1))
        } else if h == 5279 && b == 5280 && l == 5281 {
            Some((SetBonus::AshWood, 0))
        } else if h == 894 && b == 895 && l == 896 {
            Some((SetBonus::Cactus, 0))
        } else if h == 1731 && b == 1732 && l == 1733 {
            Some((SetBonus::Pumpkin, 0))
        } else if h == 123 && b == 124 && l == 125 {
            Some((SetBonus::Meteor, 0)) // Meteor set bonus: Space Gun costs 0 mana!
        } else if matches!(h, 102 | 956) && matches!(b, 101 | 957) && matches!(l, 100 | 958) {
            Some((SetBonus::Shadow, 0)) // Shadow set bonus: +15% move speed & shadow trail
        } else if h == 792 && b == 793 && l == 794 {
            Some((SetBonus::Crimson, 0)) // Crimson set bonus: greatly accelerated life regen
        } else if h == 960 && b == 961 && l == 962 {
            Some((SetBonus::AncientCobalt, 0)) // Ancient Cobalt set bonus: -16% mana usage
        } else if matches!(h, 228 | 960) && matches!(b, 229 | 961) && matches!(l, 230 | 962) {
            Some((SetBonus::Jungle, 0)) // Jungle (or mixed Ancient Cobalt) set bonus: -16% mana usage
        } else if h == 151 && b == 152 && l == 153 {
            Some((SetBonus::Necro, 0)) // Necro set bonus: 20% chance not to consume ammo
        } else if h == 256 && b == 257 && l == 258 {
            Some((SetBonus::Ninja, 0)) // Ninja set bonus: +20% movement speed
        } else if h == 3374 && b == 3375 && l == 3376 {
            Some((SetBonus::Fossil, 0)) // Fossil set bonus: 20% chance not to consume ammo
        } else if h == 3187 && b == 3188 && l == 3189 {
            Some((SetBonus::Gladiator, 0)) // Gladiator set bonus: knockback immunity
        } else if h == 3266 && b == 3267 && l == 3268 {
            Some((SetBonus::ObsidianOutlaw, 0)) // Obsidian Outlaw: +15% summon dmg, +30% whip range, +15% whip speed
        } else if h == 2361 && b == 2362 && l == 2363 {
            Some((SetBonus::Bee, 0)) // Bee set bonus: +2 max minions, +10% summon damage
        } else if h == 2367 && b == 2368 && l == 2369 {
            Some((SetBonus::Angler, 0)) // Angler set bonus: decreased enemy spawn rate
        } else if (matches!(h, 88 | 4008) && b == 410 && l == 411)
            || (h == 5588 && b == 5589 && l == 5590)
        {
            Some((SetBonus::Mining, 0)) // Mining set bonus: +10% mining speed
        } else if h == 1135 && b == 1136 {
            Some((SetBonus::Rain, 0)) // Rain set (2-piece Hat + Coat)
        } else if matches!(h, 803 | 978) && matches!(b, 804 | 979) && matches!(l, 805 | 980) {
            Some((SetBonus::Eskimo, 0)) // Snow / Pink Eskimo set: immune to Chilled & Frozen
        } else if h == 231 && b == 232 && l == 233 {
            Some((SetBonus::Molten, 0)) // Molten set bonus: +10% melee damage & fire immunity
        } else if h == 2370 && b == 2371 && l == 2372 {
            Some((SetBonus::Spider, 0)) // Spider set bonus: +12% summon damage
        } else if h == 3776 && b == 3777 && l == 3778 {
            Some((SetBonus::Forbidden, 0)) // Forbidden set bonus: Ancient Storm
        } else if h == 684 && b == 685 && l == 686 {
            Some((SetBonus::Frost, 0)) // Frost set bonus: +10% melee/ranged dmg & Frostburn
        } else if h == 3800 && b == 3801 && l == 3802 {
            Some((SetBonus::Squire, 0))
        } else if h == 3803 && b == 3804 && l == 3805 {
            Some((SetBonus::Huntress, 0))
        } else if h == 3797 && b == 3798 && l == 3799 {
            Some((SetBonus::Apprentice, 0))
        } else if h == 3806 && b == 3807 && l == 3808 {
            Some((SetBonus::Monk, 0))
        } else if h == 3871 && b == 3872 && l == 3873 {
            Some((SetBonus::ValhallaKnight, 0))
        } else if h == 3877 && b == 3878 && l == 3879 {
            Some((SetBonus::RedRiding, 0))
        } else if h == 3874 && b == 3875 && l == 3876 {
            Some((SetBonus::DarkArtist, 0))
        } else if h == 3880 && b == 3881 && l == 3882 {
            Some((SetBonus::ShinobiInfiltrator, 0))
        } else if h == 4982 && b == 4983 && l == 4984 {
            Some((SetBonus::CrystalAssassin, 0))
        } else if matches!(h, 371..=373) && b == 374 && l == 375 {
            Some((SetBonus::Cobalt, 0))
        } else if matches!(h, 1205..=1207) && b == 1208 && l == 1209 {
            Some((SetBonus::Palladium, 0))
        } else if matches!(h, 376..=378) && b == 379 && l == 380 {
            Some((SetBonus::Mythril, 0))
        } else if matches!(h, 1210..=1212) && b == 1213 && l == 1214 {
            Some((SetBonus::Orichalcum, 0))
        } else if matches!(h, 400..=402) && b == 403 && l == 404 {
            Some((SetBonus::Adamantite, 0))
        } else if matches!(h, 1215..=1217) && b == 1218 && l == 1219 {
            Some((SetBonus::Titanium, 0))
        } else if matches!(h, 4896..=4899) && b == 4900 && l == 4901 {
            Some((SetBonus::AncientHallowed, 0))
        } else if matches!(h, 553 | 558 | 559 | 4873 | 4896..=4899)
            && matches!(b, 551 | 4900)
            && matches!(l, 552 | 4901)
        {
            Some((SetBonus::Hallowed, 0))
        } else if matches!(h, 1001..=1003) && b == 1004 && l == 1005 {
            Some((SetBonus::Chlorophyte, 0))
        } else if h == 1316 && b == 1317 && l == 1318 {
            Some((SetBonus::Turtle, 0))
        } else if h == 2199 && matches!(b, 2200 | 2201) && l == 2202 {
            Some((SetBonus::Beetle, 0))
        } else if matches!(h, 1546..=1548) && b == 1549 && l == 1550 {
            Some((SetBonus::Shroomite, 0))
        } else if matches!(h, 1503 | 2189) && b == 1504 && l == 1505 {
            Some((SetBonus::Spectre, 0))
        } else if h == 1832 && b == 1833 && l == 1834 {
            Some((SetBonus::Spooky, 0))
        } else if h == 1159 && b == 1160 && l == 1161 {
            Some((SetBonus::Tiki, 0))
        } else if h == 2763 && b == 2764 && l == 2765 {
            Some((SetBonus::SolarFlare, 0))
        } else if h == 2757 && b == 2758 && l == 2759 {
            Some((SetBonus::Vortex, 0))
        } else if h == 2760 && b == 2761 && l == 2762 {
            Some((SetBonus::Nebula, 0))
        } else if h == 3381 && b == 3382 && l == 3383 {
            Some((SetBonus::Stardust, 0))
        } else {
            None
        }
    }

    /// Returns the canonical set bonus distinguishing `Ebonwood`, `Shadewood`, and pure
    /// `AncientShadow` variants while delegating all other sets to [`Self::set_bonus`].
    pub fn canonical_set_bonus(&self) -> Option<(SetBonus, i32)> {
        match (self.armor[0].id.0, self.armor[1].id.0, self.armor[2].id.0) {
            (730, 731, 732) => Some((SetBonus::Ebonwood, 1)),
            (924, 925, 926) => Some((SetBonus::Shadewood, 1)),
            (956, 957, 958) => Some((SetBonus::AncientShadow, 0)),
            _ => self.set_bonus(),
        }
    }

    /// Scans main inventory, Void Vault, and equipped accessories to compute active
    /// informational HUD accessory readouts (including combined tiers up to Shellphone).
    pub fn info_accessories(&self) -> InfoAccessoryFlags {
        let mut flags = InfoAccessoryFlags::default();
        for item in self
            .slots
            .iter()
            .chain(self.void_vault.iter())
            .chain(self.accessories.iter())
        {
            if item.is_empty() {
                continue;
            }
            match item.id.0 {
                // Watches (Copper/Silver/Gold/Tin/Tungsten/Platinum)
                15..=17 | 707..=709 => flags.watch = true,
                // Depth Meter & Compass
                18 => flags.depth_meter = true,
                393 => flags.compass = true,
                // GPS = Watch + Depth Meter + Compass
                395 => {
                    flags.watch = true;
                    flags.depth_meter = true;
                    flags.compass = true;
                }
                // Fish Finder components & combination
                3037 => flags.weather_radio = true,
                3096 => flags.sextant = true,
                3120 => flags.fishermans_pocket_guide = true,
                3036 => {
                    flags.weather_radio = true;
                    flags.sextant = true;
                    flags.fishermans_pocket_guide = true;
                }
                // Goblin Tech components & combination
                3102 => flags.metal_detector = true,
                3099 => flags.stopwatch = true,
                3119 => flags.dps_meter = true,
                3121 => {
                    flags.metal_detector = true;
                    flags.stopwatch = true;
                    flags.dps_meter = true;
                }
                // R.E.K. 3000 components & combination
                3084 => flags.radar = true,
                3095 => flags.tally_counter = true,
                3118 => flags.lifeform_analyzer = true,
                3122 => {
                    flags.radar = true;
                    flags.tally_counter = true;
                    flags.lifeform_analyzer = true;
                }
                // PDA, Cell Phone, and all Shellphone modes enable every readout
                3123 | 3124 | 5358..=5361 | 5437 => flags.enable_all(),
                _ => {}
            }
        }
        flags
    }

    /// Convenience alias for [`Self::get_equipment_stat_modifiers`].
    #[inline]
    pub fn calculate_equipment_modifiers(&self) -> EquipmentStatModifiers {
        self.get_equipment_stat_modifiers()
    }

    /// Checks if Meteor Armor set is active so Space Gun uses zero mana.
    #[inline]
    pub fn space_gun_free_mana(&self) -> bool {
        matches!(self.set_bonus(), Some((SetBonus::Meteor, _)))
    }

    /// Returns the number of active accessory slots (5 standard, 6 if Demon Heart is used in Expert/Master).
    #[inline]
    pub fn active_accessory_slots(&self, difficulty: u8) -> usize {
        if self.demon_heart_used && difficulty >= 1 {
            6
        } else {
            5
        }
    }

    /// Checks whether an accessory is currently equipped in an active accessory slot.
    pub fn has_accessory(&self, id: terraria_core::prelude::ItemId) -> bool {
        self.has_accessory_with_difficulty(id, if self.demon_heart_used { 1 } else { 0 })
    }

    /// Checks whether an accessory is currently equipped taking world difficulty into account.
    pub fn has_accessory_with_difficulty(
        &self,
        id: terraria_core::prelude::ItemId,
        difficulty: u8,
    ) -> bool {
        let active = self.active_accessory_slots(difficulty);
        self.accessories[..active]
            .iter()
            .any(|a| a.id == id && !a.is_empty())
    }

    /// Calculates comprehensive equipment bonuses across equipped armor and accessories.
    pub fn get_equipment_stat_modifiers(&self) -> EquipmentStatModifiers {
        self.get_equipment_stat_modifiers_with_difficulty(if self.demon_heart_used { 1 } else { 0 })
    }

    /// Calculates comprehensive equipment bonuses taking world difficulty into account for the Demon Heart slot.
    pub fn get_equipment_stat_modifiers_with_difficulty(
        &self,
        difficulty: u8,
    ) -> EquipmentStatModifiers {
        let mut mods = EquipmentStatModifiers::default();
        let active_slots = self.active_accessory_slots(difficulty);

        if self.has_accessory_with_difficulty(
            terraria_core::prelude::ItemId::BAND_OF_STARPOWER,
            difficulty,
        ) {
            mods.max_mana_bonus += 20;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(555), difficulty) {
            // Mana Flower: -8% mana cost + auto-drink mana potions
            mods.mana_cost_mult -= 0.08;
            mods.auto_mana = true;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(5107), difficulty) {
            // Magiluminescence: +15% movement speed & acceleration, emits light
            mods.movement_speed_mult += 0.15;
            mods.acceleration_mult *= 1.75;
            mods.emits_light = true;
            mods.light_radius = 120.0;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(1158), difficulty) {
            // Pygmy Necklace: +1 max minion
            mods.max_minions_bonus += 1;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(489), difficulty) {
            // Warrior Emblem: +15% melee damage
            mods.melee_damage_mult += 0.15;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(490), difficulty) {
            // Ranger Emblem: +15% ranged damage
            mods.ranged_damage_mult += 0.15;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(491), difficulty) {
            // Sorcerer Emblem: +15% magic damage
            mods.magic_damage_mult += 0.15;
        }
        if self.has_accessory_with_difficulty(terraria_core::prelude::ItemId(2998), difficulty) {
            // Summoner Emblem: +15% summon damage
            mods.summon_damage_mult += 0.15;
        }

        // Catalog accessory defense & major Terraria 1.4.5.0 accessory effects (deduplicated per ItemID)
        let mut seen_accessories = [0i32; ACCESSORY_SLOTS];
        let mut seen_count = 0usize;
        for acc in &self.accessories[..active_slots] {
            if acc.is_empty() {
                continue;
            }
            if seen_accessories[..seen_count].contains(&acc.id.0) {
                continue;
            }
            seen_accessories[seen_count] = acc.id.0;
            seen_count += 1;

            if let Ok(raw_id) = u16::try_from(acc.id.0) {
                if let Some(row) = crate::full_catalog::lookup_catalog_item(raw_id) {
                    if row.defense > 0 {
                        mods.defense_bonus += i32::from(row.defense);
                    }
                }
            }

            match acc.id.0 {
                // Boots
                54 | 1579 | 3200 | 4055 => {
                    // Hermes / Flurry / Sailfish / Dunerider Boots
                    mods.sprint_boots = true;
                }
                128 => {
                    // Rocket Boots
                    mods.rocket_flight = true;
                }
                405 | 3993 => {
                    // Spectre / Fairy Boots
                    mods.sprint_boots = true;
                    mods.rocket_flight = true;
                }
                898 | 1862 => {
                    // Lightning / Frostspark Boots (+8% move speed + sprint + rocket)
                    mods.sprint_boots = true;
                    mods.rocket_flight = true;
                    mods.movement_speed_mult += 0.08;
                }
                5000 => {
                    // Terraspark Boots
                    mods.sprint_boots = true;
                    mods.rocket_flight = true;
                    mods.movement_speed_mult += 0.08;
                    mods.water_walking = true;
                    mods.fire_block_immunity = true;
                    mods.lava_immunity_ticks = mods.lava_immunity_ticks.max(420);
                }
                3990 => {
                    // Amphibian Boots
                    mods.sprint_boots = true;
                    mods.jump_height_boost = true;
                }
                4874 => {
                    // Hellfire Treads
                    mods.sprint_boots = true;
                    mods.rocket_flight = true;
                    mods.fire_block_immunity = true;
                }
                // Extra jumps, Balloons, Horseshoes, and Bundles
                53 | 857 | 987 | 1724 | 3201 => {
                    // Cloud / Sandstorm / Blizzard / Fart in a Jar / Tsunami in a Bottle
                    mods.extra_jumps = mods.extra_jumps.saturating_add(1);
                }
                159 | 1249 | 3225 => {
                    // Shiny Red / Honey / Pufferfish Balloon
                    mods.jump_height_boost = true;
                }
                399 | 983 | 1163 | 1863 | 3241 => {
                    // Cloud / Sandstorm / Blizzard / Fart / Sharkron in a Balloon
                    mods.extra_jumps = mods.extra_jumps.saturating_add(1);
                    mods.jump_height_boost = true;
                }
                158 => {
                    // Lucky Horseshoe
                    mods.fall_damage_immunity = true;
                }
                396 => {
                    // Obsidian Horseshoe
                    mods.fall_damage_immunity = true;
                    mods.fire_block_immunity = true;
                }
                1250 | 1251 | 1252 | 3250 | 3252 => {
                    // Blue / White / Yellow / Fart / Sharkron Horseshoe Balloon
                    mods.extra_jumps = mods.extra_jumps.saturating_add(1);
                    mods.jump_height_boost = true;
                    mods.fall_damage_immunity = true;
                }
                3251 => {
                    // Amber Horseshoe Balloon (Honey)
                    mods.jump_height_boost = true;
                    mods.fall_damage_immunity = true;
                }
                1164 => {
                    // Bundle of Balloons
                    mods.extra_jumps = mods.extra_jumps.saturating_add(3);
                    mods.jump_height_boost = true;
                }
                5331 => {
                    // Bundle of Horseshoe Balloons
                    mods.extra_jumps = mods.extra_jumps.saturating_add(3);
                    mods.jump_height_boost = true;
                    mods.fall_damage_immunity = true;
                }
                // Shields & Immunity
                193 => {
                    // Obsidian Skull
                    mods.fire_block_immunity = true;
                }
                156 | 938 | 3998 => {
                    // Cobalt / Paladin's / Hero Shield (defense added from catalog)
                    mods.knockback_immunity = true;
                }
                397 => {
                    // Obsidian Shield
                    mods.knockback_immunity = true;
                    mods.fire_block_immunity = true;
                }
                1612 => {
                    // Ankh Charm
                    mods.debuff_immunity_ankh = true;
                }
                1613 => {
                    // Ankh Shield
                    mods.knockback_immunity = true;
                    mods.fire_block_immunity = true;
                    mods.debuff_immunity_ankh = true;
                }
                3997 => {
                    // Frozen Shield (+6 def from catalog + 25% DR below 50% HP / ice barrier)
                    mods.knockback_immunity = true;
                    mods.damage_reduction += 0.25;
                }
                // Celestial Shell & Stone lineage
                3110 => {
                    // Celestial Shell (+4 def, +10% all dmg, +10% melee speed, +2% crit, +2 regen, +15% mining speed)
                    mods.defense_bonus += 4;
                    mods.all_damage_mult += 0.10;
                    mods.melee_speed_mult += 0.10;
                    mods.all_crit_bonus += 2.0;
                    mods.life_regen_bonus += 2;
                    mods.mining_speed_mult *= 0.85;
                }
                // Melee Gloves
                211 | 897 => {
                    // Feral Claws / Power Glove
                    mods.melee_speed_mult += 0.12;
                    mods.auto_swing = true;
                }
                936 => {
                    // Mechanical Glove
                    mods.melee_damage_mult += 0.12;
                    mods.melee_speed_mult += 0.12;
                    mods.auto_swing = true;
                }
                1343 => {
                    // Fire Gauntlet
                    mods.melee_damage_mult += 0.12;
                    mods.melee_speed_mult += 0.12;
                    mods.auto_swing = true;
                    mods.fire_attacks = true;
                }
                // Emblems & Scopes
                935 => {
                    // Avenger Emblem
                    mods.all_damage_mult += 0.12;
                }
                1301 => {
                    // Destroyer Emblem
                    mods.all_damage_mult += 0.10;
                    mods.all_crit_bonus += 8.0;
                }
                1858 | 4005 => {
                    // Sniper Scope / Recon Scope
                    mods.ranged_damage_mult += 0.10;
                    mods.ranged_crit_bonus += 10.0;
                }
                // Magic Flower upgrades (Mana Flower 555 already handled above)
                3991 | 4000 => {
                    // Arcane Flower / Magnet Flower
                    mods.mana_cost_mult -= 0.08;
                    mods.auto_mana = true;
                }
                2220 => {
                    // Celestial Emblem
                    mods.magic_damage_mult += 0.15;
                }
                // Summoner accessories (Pygmy Necklace 1158 already handled above)
                1864 => {
                    // Papyrus Scarab (+1 minion, +15% summon damage)
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.15;
                }
                1167 => {
                    // Hercules Beetle (+15% summon damage)
                    mods.summon_damage_mult += 0.15;
                }
                3809..=3812 => {
                    // Apprentice's Scarf / Squire's Shield / Huntress's Buckler / Monk's Belt
                    mods.max_sentries_bonus += 1;
                    mods.summon_damage_mult += 0.10;
                }
                // Mobility, Dodge, DR, Utility & Exploration
                984 => {
                    // Master Ninja Gear
                    mods.dash_ability = true;
                    mods.dodge_chance = mods.dodge_chance.max(0.10);
                }
                3223 => {
                    // Brain of Confusion (1/6 dodge chance)
                    mods.dodge_chance = mods.dodge_chance.max(1.0 / 6.0);
                }
                3224 => {
                    // Worm Scarf (17% DR)
                    mods.damage_reduction += 0.17;
                }
                3337 => {
                    // Shiny Stone
                    mods.shiny_stone_regen = true;
                    mods.life_regen_bonus += 4;
                }
                4989 => {
                    // Soaring Insignia
                    mods.infinite_flight = true;
                    mods.movement_speed_mult += 0.075;
                    mods.acceleration_mult *= 1.48;
                }
                3090 => {
                    // Royal Gel
                    mods.royal_gel_slime_friendly = true;
                }
                3333 => {
                    // Hive Pack
                    mods.hive_pack_bees = true;
                }
                3061 => {
                    // Architect Gizmo Pack
                    mods.tile_reach_bonus += 1;
                    mods.mining_speed_mult *= 0.85;
                }
                5126 => {
                    // Hand of Creation
                    mods.tile_reach_bonus += 3;
                    mods.mining_speed_mult *= 0.75;
                }
                863 => {
                    // Water Walking Boots
                    mods.water_walking = true;
                }
                906 => {
                    // Lava Charm
                    mods.lava_immunity_ticks = mods.lava_immunity_ticks.max(420);
                }
                907 => {
                    // Obsidian Water Walking Boots
                    mods.water_walking = true;
                    mods.fire_block_immunity = true;
                }
                908 => {
                    // Lava Waders
                    mods.water_walking = true;
                    mods.fire_block_immunity = true;
                    mods.lava_immunity_ticks = mods.lava_immunity_ticks.max(420);
                }
                1861 => {
                    // Arctic Diving Gear
                    mods.arctic_diving = true;
                    mods.emits_light = true;
                    mods.light_radius = mods.light_radius.max(80.0);
                }
                2374 | 3721 | 5064 => {
                    // Angler Earring / Angler Tackle Bag / Lavaproof Tackle Bag
                    mods.fishing_power_bonus += 10;
                }
                _ => {}
            }
        }

        // 1. Individual piece bonuses
        for piece in &self.armor {
            match piece.id.0 {
                123..=125 => {
                    mods.magic_damage_mult += 0.09; // +9% magic damage per Meteor piece (+27% total)
                }
                100..=102 | 956..=958 => {
                    mods.all_crit_bonus += 5.0;
                }
                792..=794 => {
                    mods.all_damage_mult += 0.03; // +9% total since Terraria 1.4.4
                }
                228 => {
                    mods.max_mana_bonus += 40; // Jungle Hat +40 mana, +6% magic crit
                    mods.magic_crit_bonus += 6.0;
                }
                229 => {
                    mods.max_mana_bonus += 20; // Jungle Shirt +20 mana, +6% magic damage
                    mods.magic_damage_mult += 0.06;
                }
                230 => {
                    mods.max_mana_bonus += 20; // Jungle Pants +20 mana, +6% magic crit
                    mods.magic_crit_bonus += 6.0;
                }
                151..=153 => {
                    mods.ranged_damage_mult += 0.05; // +5% ranged damage per Necro piece (+15% total)
                }
                256..=258 => {
                    mods.all_crit_bonus += 3.0; // +3% crit per Ninja piece
                }
                2361 => {
                    mods.summon_damage_mult += 0.04; // Bee Headgear: +4% summon damage
                }
                2362 => {
                    mods.summon_damage_mult += 0.04; // Bee Breastplate: +4% summon damage
                }
                2363 => {
                    mods.summon_damage_mult += 0.05; // Bee Greaves: +5% summon damage
                }
                231 => {
                    mods.all_crit_bonus += 7.0; // Molten Helmet: +7% melee crit
                }
                232 => {
                    mods.melee_damage_mult += 0.07; // Molten Breastplate: +7% melee damage
                }
                233 => {
                    mods.melee_speed_mult += 0.07; // Molten Greaves: +7% melee speed
                }
                // Cobalt Armor
                371 => {
                    mods.max_mana_bonus += 40;
                    mods.magic_damage_mult += 0.10;
                    mods.magic_crit_bonus += 9.0;
                }
                372 => {
                    mods.melee_speed_mult += 0.15;
                    mods.melee_damage_mult += 0.07;
                }
                373 => {
                    mods.ranged_damage_mult += 0.10;
                    mods.ranged_crit_bonus += 10.0;
                }
                374 => {
                    mods.all_crit_bonus += 5.0;
                }
                375 => {
                    mods.movement_speed_mult += 0.10;
                    mods.all_damage_mult += 0.03;
                }
                // Palladium Armor
                1205 => {
                    mods.melee_damage_mult += 0.12;
                    mods.melee_speed_mult += 0.12;
                }
                1206 => {
                    mods.ranged_damage_mult += 0.09;
                    mods.ranged_crit_bonus += 9.0;
                }
                1207 => {
                    mods.max_mana_bonus += 60;
                    mods.magic_damage_mult += 0.09;
                    mods.magic_crit_bonus += 9.0;
                }
                1208 => {
                    mods.all_damage_mult += 0.03;
                    mods.all_crit_bonus += 2.0;
                }
                1209 => {
                    mods.all_damage_mult += 0.02;
                    mods.all_crit_bonus += 1.0;
                }
                // Mythril Armor
                376 => {
                    mods.max_mana_bonus += 60;
                    mods.magic_damage_mult += 0.15;
                }
                377 => {
                    mods.melee_damage_mult += 0.10;
                    mods.melee_crit_bonus += 8.0;
                }
                378 => {
                    mods.ranged_damage_mult += 0.12;
                    mods.ranged_crit_bonus += 7.0;
                }
                379 => {
                    mods.all_damage_mult += 0.07;
                }
                380 => {
                    mods.all_crit_bonus += 10.0;
                }
                // Orichalcum Armor
                1210 => {
                    mods.melee_damage_mult += 0.11;
                    mods.melee_speed_mult += 0.11;
                    mods.movement_speed_mult += 0.07;
                }
                1211 => {
                    mods.ranged_crit_bonus += 15.0;
                    mods.movement_speed_mult += 0.08;
                }
                1212 => {
                    mods.max_mana_bonus += 80;
                    mods.magic_crit_bonus += 18.0;
                }
                1213 => {
                    mods.all_crit_bonus += 6.0;
                }
                1214 => {
                    mods.movement_speed_mult += 0.11;
                }
                // Adamantite Armor
                400 => {
                    mods.max_mana_bonus += 80;
                    mods.magic_damage_mult += 0.12;
                    mods.magic_crit_bonus += 12.0;
                }
                401 => {
                    mods.melee_damage_mult += 0.14;
                    mods.melee_crit_bonus += 7.0;
                }
                402 => {
                    mods.ranged_damage_mult += 0.14;
                    mods.ranged_crit_bonus += 10.0;
                }
                403 => {
                    mods.all_damage_mult += 0.08;
                }
                404 => {
                    mods.all_crit_bonus += 7.0;
                    mods.movement_speed_mult += 0.05;
                }
                // Titanium Armor
                1215 => {
                    mods.melee_damage_mult += 0.09;
                    mods.melee_crit_bonus += 8.0;
                    mods.melee_speed_mult += 0.09;
                }
                1216 => {
                    mods.ranged_damage_mult += 0.16;
                    mods.ranged_crit_bonus += 7.0;
                }
                1217 => {
                    mods.max_mana_bonus += 100;
                    mods.magic_damage_mult += 0.16;
                    mods.magic_crit_bonus += 7.0;
                }
                1218 => {
                    mods.all_damage_mult += 0.04;
                    mods.all_crit_bonus += 3.0;
                }
                1219 => {
                    mods.all_damage_mult += 0.03;
                    mods.all_crit_bonus += 3.0;
                    mods.movement_speed_mult += 0.06;
                }
                // Hallowed Armor
                559 => {
                    mods.melee_damage_mult += 0.10;
                    mods.melee_crit_bonus += 10.0;
                    mods.melee_speed_mult += 0.10;
                }
                553 => {
                    mods.ranged_damage_mult += 0.15;
                    mods.ranged_crit_bonus += 8.0;
                }
                558 => {
                    mods.max_mana_bonus += 100;
                    mods.magic_damage_mult += 0.12;
                    mods.magic_crit_bonus += 12.0;
                }
                4873 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.10;
                }
                551 => {
                    mods.all_crit_bonus += 7.0;
                }
                552 => {
                    mods.all_damage_mult += 0.07;
                    mods.movement_speed_mult += 0.08;
                }
                // Chlorophyte Armor
                1001 => {
                    mods.melee_damage_mult += 0.16;
                    mods.melee_crit_bonus += 6.0;
                }
                1002 => {
                    mods.ranged_damage_mult += 0.16;
                    mods.ammo_conservation_chance += 0.20;
                }
                1003 => {
                    mods.max_mana_bonus += 80;
                    mods.mana_cost_mult -= 0.17;
                    mods.magic_damage_mult += 0.16;
                }
                1004 => {
                    mods.all_damage_mult += 0.05;
                    mods.all_crit_bonus += 7.0;
                }
                1005 => {
                    mods.all_crit_bonus += 8.0;
                    mods.movement_speed_mult += 0.05;
                }
                // Turtle Armor
                1316 => {
                    mods.melee_damage_mult += 0.06;
                }
                1317 => {
                    mods.melee_damage_mult += 0.08;
                    mods.melee_crit_bonus += 8.0;
                }
                1318 => {
                    mods.melee_crit_bonus += 4.0;
                }
                // Beetle Armor
                2199 => {
                    mods.melee_damage_mult += 0.06;
                }
                2200 => {
                    mods.melee_damage_mult += 0.08;
                    mods.melee_crit_bonus += 8.0;
                    mods.melee_speed_mult += 0.06;
                    mods.movement_speed_mult += 0.06;
                }
                2201 => {
                    mods.melee_damage_mult += 0.05;
                    mods.melee_crit_bonus += 5.0;
                }
                2202 => {
                    mods.melee_speed_mult += 0.06;
                    mods.movement_speed_mult += 0.06;
                }
                // Shroomite Armor
                1546..=1548 => {
                    mods.ranged_damage_mult += 0.15;
                    mods.ranged_crit_bonus += 5.0;
                }
                1549 => {
                    mods.ranged_damage_mult += 0.13;
                    mods.ranged_crit_bonus += 13.0;
                    mods.ammo_conservation_chance += 0.20;
                }
                1550 => {
                    mods.ranged_crit_bonus += 7.0;
                    mods.movement_speed_mult += 0.12;
                }
                // Spectre Armor
                2189 => {
                    mods.max_mana_bonus += 60;
                    mods.mana_cost_mult -= 0.13;
                    mods.magic_damage_mult += 0.10;
                    mods.magic_crit_bonus += 10.0;
                }
                1504 => {
                    mods.magic_damage_mult += 0.07;
                    mods.magic_crit_bonus += 7.0;
                }
                1505 => {
                    mods.magic_damage_mult += 0.08;
                    mods.movement_speed_mult += 0.08;
                }
                // Spooky Armor
                1832 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.11;
                }
                1833 => {
                    mods.max_minions_bonus += 2;
                    mods.summon_damage_mult += 0.11;
                }
                1834 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.11;
                    mods.movement_speed_mult += 0.20;
                }
                // Tiki Armor
                1159 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.10;
                    mods.whip_range_mult += 0.10;
                }
                1160 | 1161 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.10;
                }
                // Solar Flare Armor
                2763 => {
                    mods.melee_crit_bonus += 26.0;
                }
                2764 => {
                    mods.melee_damage_mult += 0.29;
                }
                2765 => {
                    mods.melee_speed_mult += 0.15;
                    mods.movement_speed_mult += 0.15;
                }
                // Vortex Armor
                2757 => {
                    mods.ranged_damage_mult += 0.16;
                    mods.ranged_crit_bonus += 7.0;
                }
                2758 => {
                    mods.ranged_damage_mult += 0.12;
                    mods.ranged_crit_bonus += 12.0;
                    mods.ammo_conservation_chance += 0.25;
                }
                2759 => {
                    mods.ranged_damage_mult += 0.08;
                    mods.ranged_crit_bonus += 8.0;
                    mods.movement_speed_mult += 0.10;
                }
                // Nebula Armor
                2760 => {
                    mods.max_mana_bonus += 60;
                    mods.mana_cost_mult -= 0.15;
                    mods.magic_damage_mult += 0.07;
                    mods.magic_crit_bonus += 7.0;
                }
                2761 => {
                    mods.magic_damage_mult += 0.09;
                    mods.magic_crit_bonus += 9.0;
                }
                2762 => {
                    mods.magic_damage_mult += 0.10;
                    mods.movement_speed_mult += 0.10;
                }
                // Stardust Armor
                3381 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.22;
                }
                3382 | 3383 => {
                    mods.max_minions_bonus += 2;
                    mods.summon_damage_mult += 0.22;
                }
                // Fossil Armor
                3374 | 3376 => {
                    mods.ranged_crit_bonus += 4.0;
                }
                3375 => {
                    mods.ranged_crit_bonus += 5.0;
                }
                // Obsidian Outlaw Armor
                3266 | 3267 => {
                    mods.summon_damage_mult += 0.08;
                }
                3268 => {
                    mods.max_minions_bonus += 1;
                }
                // Spider Armor
                2370..=2372 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.06;
                }
                // Forbidden Armor
                3776 => {
                    mods.summon_damage_mult += 0.15;
                    mods.magic_damage_mult += 0.15;
                }
                3777 => {
                    mods.max_mana_bonus += 40;
                    mods.max_minions_bonus += 1;
                }
                3778 => {
                    mods.max_mana_bonus += 40;
                    mods.max_minions_bonus += 1;
                }
                // Frost Armor
                684 => {
                    mods.melee_damage_mult += 0.16;
                    mods.ranged_damage_mult += 0.16;
                }
                685 => {
                    mods.melee_crit_bonus += 11.0;
                    mods.ranged_crit_bonus += 11.0;
                }
                686 => {
                    mods.movement_speed_mult += 0.08;
                    mods.melee_speed_mult += 0.08;
                }
                // Old One's Army Tier 2: Squire, Huntress, Apprentice, Monk
                3800 => {
                    mods.life_regen_bonus += 4;
                }
                3801 => {
                    mods.summon_damage_mult += 0.15;
                    mods.melee_crit_bonus += 15.0;
                }
                3802 => {
                    mods.summon_damage_mult += 0.15;
                    mods.movement_speed_mult += 0.15;
                }
                3803 => {
                    mods.summon_damage_mult += 0.10;
                    mods.ranged_crit_bonus += 10.0;
                }
                3804 => {
                    mods.summon_damage_mult += 0.10;
                    mods.ranged_damage_mult += 0.20;
                }
                3805 => {
                    mods.summon_damage_mult += 0.10;
                    mods.movement_speed_mult += 0.20;
                }
                3797 => {
                    mods.summon_damage_mult += 0.10;
                    mods.mana_cost_mult -= 0.10;
                }
                3798 => {
                    mods.summon_damage_mult += 0.10;
                    mods.magic_damage_mult += 0.10;
                }
                3799 => {
                    mods.summon_damage_mult += 0.10;
                    mods.magic_crit_bonus += 20.0;
                    mods.movement_speed_mult += 0.20;
                }
                3806 => {
                    mods.summon_damage_mult += 0.10;
                    mods.melee_speed_mult += 0.20;
                }
                3807 => {
                    mods.summon_damage_mult += 0.10;
                    mods.melee_damage_mult += 0.20;
                }
                3808 => {
                    mods.summon_damage_mult += 0.10;
                    mods.melee_crit_bonus += 15.0;
                    mods.movement_speed_mult += 0.20;
                }
                // Old One's Army Tier 3: Valhalla Knight, Red Riding, Dark Artist, Shinobi Infiltrator
                3871 => {
                    mods.summon_damage_mult += 0.10;
                }
                3872 => {
                    mods.summon_damage_mult += 0.30;
                    mods.life_regen_bonus += 8;
                }
                3873 => {
                    mods.summon_damage_mult += 0.20;
                    mods.melee_crit_bonus += 20.0;
                    mods.movement_speed_mult += 0.20;
                }
                3877 => {
                    mods.summon_damage_mult += 0.20;
                    mods.ammo_conservation_chance += 0.20;
                }
                3878 => {
                    mods.summon_damage_mult += 0.20;
                    mods.ranged_damage_mult += 0.25;
                }
                3879 => {
                    mods.summon_damage_mult += 0.20;
                    mods.ranged_crit_bonus += 20.0;
                    mods.movement_speed_mult += 0.20;
                }
                3874 => {
                    mods.summon_damage_mult += 0.20;
                    mods.mana_cost_mult -= 0.15;
                }
                3875 => {
                    mods.summon_damage_mult += 0.20;
                    mods.magic_damage_mult += 0.25;
                }
                3876 => {
                    mods.summon_damage_mult += 0.20;
                    mods.magic_crit_bonus += 25.0;
                    mods.movement_speed_mult += 0.20;
                }
                3880 => {
                    mods.summon_damage_mult += 0.20;
                    mods.melee_damage_mult += 0.20;
                }
                3881 => {
                    mods.summon_damage_mult += 0.20;
                    mods.melee_speed_mult += 0.20;
                }
                3882 => {
                    mods.summon_damage_mult += 0.20;
                    mods.melee_crit_bonus += 25.0;
                    mods.movement_speed_mult += 0.30;
                }
                // Crystal Assassin Armor
                4982 => {
                    mods.all_crit_bonus += 5.0;
                    mods.mana_cost_mult -= 0.10;
                }
                4983 => {
                    mods.all_damage_mult += 0.05;
                    mods.ammo_conservation_chance += 0.10;
                }
                4984 => {
                    mods.movement_speed_mult += 0.10;
                    mods.melee_speed_mult += 0.10;
                }
                // Angler Armor
                2367..=2369 => {
                    mods.fishing_power_bonus += 5;
                }
                // Mining Armor
                88 | 4008 | 5588 => {
                    mods.emits_light = true;
                    mods.light_radius = mods.light_radius.max(100.0);
                }
                410 | 411 | 5589 | 5590 => {
                    mods.mining_speed_mult -= 0.10;
                }
                // Ancient Cobalt Armor (identical piece bonuses to Jungle)
                960 => {
                    mods.max_mana_bonus += 40;
                    mods.magic_crit_bonus += 6.0;
                }
                961 => {
                    mods.max_mana_bonus += 20;
                    mods.magic_damage_mult += 0.06;
                }
                962 => {
                    mods.max_mana_bonus += 20;
                    mods.magic_crit_bonus += 6.0;
                }
                // Ancient Hallowed Armor (identical piece bonuses to Hallowed)
                4896 => {
                    mods.melee_damage_mult += 0.10;
                    mods.melee_crit_bonus += 10.0;
                    mods.melee_speed_mult += 0.10;
                }
                4897 => {
                    mods.ranged_damage_mult += 0.15;
                    mods.ranged_crit_bonus += 8.0;
                }
                4898 => {
                    mods.max_mana_bonus += 100;
                    mods.magic_damage_mult += 0.12;
                    mods.magic_crit_bonus += 12.0;
                }
                4899 => {
                    mods.max_minions_bonus += 1;
                    mods.summon_damage_mult += 0.10;
                }
                4900 => {
                    mods.all_crit_bonus += 7.0;
                }
                4901 => {
                    mods.all_damage_mult += 0.07;
                    mods.movement_speed_mult += 0.08;
                }
                _ => {}
            }
        }

        // 2. Set bonuses
        let helm = self.armor[0].id.0;
        let body = self.armor[1].id.0;
        if let Some((set, _)) = self.set_bonus() {
            match set {
                SetBonus::Meteor => {
                    mods.space_gun_zero_mana = true;
                }
                SetBonus::Shadow => {
                    mods.movement_speed_mult += 0.15; // +15% movement speed
                    mods.acceleration_mult *= 1.75;
                    mods.has_shadow_trail = true;
                }
                SetBonus::Crimson => {
                    mods.rapid_health_regen = true;
                }
                SetBonus::Jungle => {
                    mods.mana_cost_mult -= 0.16; // -16% mana cost
                }
                SetBonus::Necro => {
                    mods.ammo_conservation_chance = 0.20; // 20% chance not to consume ammo
                }
                SetBonus::Ninja => {
                    mods.movement_speed_mult += 0.20; // Ninja set bonus: +20% movement speed
                }
                SetBonus::Bee => {
                    mods.max_minions_bonus += 2; // Bee set bonus: +2 max minions
                    mods.summon_damage_mult += 0.10; // +10% summon damage
                }
                SetBonus::Molten => {
                    mods.melee_damage_mult += 0.10; // Molten set bonus: +10% melee damage
                    mods.fire_immunity = true; // Immunity to On Fire! and Burning
                }
                SetBonus::Cobalt => match helm {
                    371 => mods.mana_cost_mult -= 0.14,
                    372 => mods.melee_speed_mult += 0.15,
                    373 => mods.ammo_conservation_chance += 0.20,
                    _ => {}
                },
                SetBonus::Palladium => {
                    mods.rapid_health_regen = true;
                    mods.life_regen_bonus += 4;
                }
                SetBonus::Mythril => match helm {
                    376 => mods.mana_cost_mult -= 0.17,
                    377 => mods.melee_crit_bonus += 10.0,
                    378 => mods.ammo_conservation_chance += 0.20,
                    _ => {}
                },
                SetBonus::Orichalcum => {
                    mods.flower_petals = true;
                }
                SetBonus::Adamantite => match helm {
                    400 => mods.mana_cost_mult -= 0.19,
                    401 => {
                        mods.melee_speed_mult += 0.20;
                        mods.movement_speed_mult += 0.20;
                    }
                    402 => mods.ammo_conservation_chance += 0.25,
                    _ => {}
                },
                SetBonus::Titanium => {
                    mods.shadow_dodge_shards = true;
                }
                SetBonus::Hallowed => {
                    mods.holy_protection_dodge = true;
                    if matches!(helm, 4873 | 4899) {
                        mods.max_minions_bonus += 2;
                    }
                }
                SetBonus::Chlorophyte => {
                    mods.leaf_crystal = true;
                    if helm == 1001 {
                        mods.damage_reduction += 0.05;
                    }
                }
                SetBonus::Turtle => {
                    mods.damage_reduction += 0.15;
                    mods.thorns_reflect += 2.0;
                }
                SetBonus::Beetle => {
                    if body == 2200 {
                        mods.beetle_might = true;
                        mods.melee_damage_mult += 0.30;
                        mods.melee_speed_mult += 0.30;
                    } else if body == 2201 {
                        mods.beetle_endurance = true;
                        mods.damage_reduction += 0.45;
                    }
                }
                SetBonus::Shroomite => {
                    mods.stealth_mode = true;
                }
                SetBonus::Spectre => {
                    if helm == 1503 {
                        mods.life_steal_on_magic = true;
                        mods.magic_damage_mult -= 0.40;
                    } else if helm == 2189 {
                        mods.homing_magic_orbs = true;
                    }
                }
                SetBonus::Spooky => {
                    mods.summon_damage_mult += 0.25;
                }
                SetBonus::Tiki => {
                    mods.max_minions_bonus += 1;
                    mods.whip_range_mult += 0.20;
                }
                SetBonus::SolarFlare => {
                    mods.solar_shield_dash = true;
                    mods.damage_reduction += 0.30;
                    mods.life_regen_bonus += 3;
                    mods.thorns_reflect += 1.0;
                }
                SetBonus::Vortex => {
                    mods.stealth_mode = true;
                }
                SetBonus::Nebula => {
                    mods.nebula_boosters = true;
                    mods.life_regen_bonus += 3;
                }
                SetBonus::Stardust => {
                    mods.stardust_guardian = true;
                }
                SetBonus::Cactus => {
                    mods.thorns_reflect += 1.0;
                }
                SetBonus::Fossil => {
                    mods.ammo_conservation_chance += 0.20;
                }
                SetBonus::Gladiator => {
                    mods.knockback_immunity = true;
                }
                SetBonus::ObsidianOutlaw => {
                    mods.summon_damage_mult += 0.15;
                    mods.whip_range_mult += 0.30;
                    mods.whip_speed_mult += 0.15;
                }
                SetBonus::Spider => {
                    mods.summon_damage_mult += 0.12;
                }
                SetBonus::Forbidden => {
                    mods.forbidden_storm = true;
                }
                SetBonus::Frost => {
                    mods.melee_damage_mult += 0.10;
                    mods.ranged_damage_mult += 0.10;
                    mods.frostburn_attacks = true;
                }
                SetBonus::Squire | SetBonus::Huntress | SetBonus::Apprentice | SetBonus::Monk => {
                    mods.max_sentries_bonus += 1;
                }
                SetBonus::ValhallaKnight
                | SetBonus::RedRiding
                | SetBonus::DarkArtist
                | SetBonus::ShinobiInfiltrator => {
                    mods.max_sentries_bonus += 2;
                }
                SetBonus::CrystalAssassin => {
                    mods.dash_ability = true;
                    mods.all_damage_mult += 0.10;
                    mods.all_crit_bonus += 10.0;
                }
                SetBonus::AshWood => {
                    mods.fire_immunity = true;
                }
                SetBonus::Pumpkin => {
                    mods.all_damage_mult += 0.10;
                }
                SetBonus::Mining => {
                    mods.mining_speed_mult -= 0.10;
                }
                SetBonus::AncientShadow => {
                    mods.movement_speed_mult += 0.15;
                    mods.acceleration_mult *= 1.75;
                    mods.has_shadow_trail = true;
                }
                SetBonus::AncientCobalt => {
                    mods.mana_cost_mult -= 0.16;
                }
                SetBonus::AncientHallowed => {
                    mods.holy_protection_dodge = true;
                    if helm == 4899 {
                        mods.max_minions_bonus += 2;
                    }
                }
                SetBonus::Eskimo => {
                    // Cold resistance / immunity to Chilled and Frozen
                    mods.damage_reduction += 0.0;
                }
                SetBonus::Wood
                | SetBonus::Copper
                | SetBonus::Tin
                | SetBonus::Iron
                | SetBonus::Lead
                | SetBonus::Silver
                | SetBonus::Tungsten
                | SetBonus::Gold
                | SetBonus::Platinum
                | SetBonus::Pearlwood
                | SetBonus::BorealWood
                | SetBonus::PalmWood
                | SetBonus::RichMahogany
                | SetBonus::Ebonwood
                | SetBonus::Shadewood
                | SetBonus::Angler
                | SetBonus::Rain => {}
            }
        }

        // 3. Reforge Prefix Modifiers from equipped accessories (up to active_slots)
        for acc in &self.accessories[..active_slots] {
            if !acc.is_empty() && acc.prefix != 0 {
                let p_mods = crate::reforge::stat_modifiers(acc.prefix);
                mods.defense_bonus += p_mods.defense_bonus;
                mods.all_crit_bonus += p_mods.crit_bonus as f32;
                if p_mods.damage_mult > 1.0 {
                    mods.all_damage_mult += p_mods.damage_mult - 1.0;
                }
                if p_mods.movement_speed_mult > 1.0 {
                    mods.movement_speed_mult += p_mods.movement_speed_mult - 1.0;
                }
                if p_mods.melee_speed_mult > 1.0 {
                    mods.melee_speed_mult += p_mods.melee_speed_mult - 1.0;
                }
                mods.max_mana_bonus += p_mods.max_mana_bonus;
            }
        }

        // 4. Reforge Prefix Modifiers from equipped active weapon
        let active = self.active_item();
        if !active.is_empty() && active.prefix != 0 && !(62..=80).contains(&active.prefix) {
            let w_mods = crate::reforge::stat_modifiers(active.prefix);
            if w_mods.defense_bonus > 0 {
                mods.defense_bonus += w_mods.defense_bonus;
            }
            if w_mods.crit_bonus > 0 {
                mods.all_crit_bonus += w_mods.crit_bonus as f32;
            }
            if (w_mods.damage_mult - 1.0).abs() > 1e-4 {
                mods.all_damage_mult *= w_mods.damage_mult;
            }
            if (w_mods.speed_mult - 1.0).abs() > 1e-4 && w_mods.speed_mult > 0.0 {
                mods.melee_speed_mult *= 1.0 / w_mods.speed_mult;
            }
            if (w_mods.mana_mult - 1.0).abs() > 1e-4 {
                mods.mana_cost_mult *= w_mods.mana_mult;
            }
            if (w_mods.movement_speed_mult - 1.0).abs() > 1e-4 {
                mods.movement_speed_mult += w_mods.movement_speed_mult - 1.0;
            }
            if w_mods.max_mana_bonus > 0 {
                mods.max_mana_bonus += w_mods.max_mana_bonus;
            }
        }

        mods
    }

    /// Total defense score from equipped armor pieces plus set bonus and accessory prefix bonuses.
    pub fn total_defense(&self) -> i32 {
        self.total_defense_with_difficulty(if self.demon_heart_used { 1 } else { 0 })
    }

    /// Total defense score evaluated with a specific world difficulty.
    pub fn total_defense_with_difficulty(&self, difficulty: u8) -> i32 {
        let piece_def = Self::get_piece_defense(self.armor[0].id)
            + Self::get_piece_defense(self.armor[1].id)
            + Self::get_piece_defense(self.armor[2].id);
        let bonus_def = self.set_bonus().map(|(_, b)| b).unwrap_or(0);
        piece_def
            + bonus_def
            + self
                .get_equipment_stat_modifiers_with_difficulty(difficulty)
                .defense_bonus
    }

    /// Quick Stacks matching inventory items into the target chest item array.
    pub fn quick_stack_into(&mut self, chest_items: &mut [Item], max_stack: i32) -> u32 {
        let mut stacked_count = 0;
        // Don't quick stack from hotbar (slots 0..10) or favorited slots
        for inv_slot in &mut self.slots[10..] {
            if inv_slot.is_empty() || inv_slot.favorite {
                continue;
            }
            // Check if chest contains matching item
            for chest_slot in chest_items.iter_mut() {
                if chest_slot.id == inv_slot.id
                    && chest_slot.prefix == inv_slot.prefix
                    && chest_slot.stack < max_stack
                {
                    let space = max_stack - chest_slot.stack;
                    let add = space.min(inv_slot.stack);
                    chest_slot.stack += add;
                    inv_slot.stack -= add;
                    stacked_count += add as u32;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
        }
        stacked_count
    }

    /// Loots all items from target chest into inventory slots.
    pub fn loot_all_from(&mut self, chest_items: &mut [Item], max_stack: i32) -> u32 {
        let mut looted = 0;
        for chest_slot in chest_items.iter_mut() {
            if chest_slot.is_empty() {
                continue;
            }
            let item_to_take = *chest_slot;
            if let Some(leftover) = self.add_item(item_to_take, max_stack) {
                let taken = item_to_take.stack - leftover.stack;
                chest_slot.stack = leftover.stack;
                looted += taken as u32;
            } else {
                looted += item_to_take.stack as u32;
                chest_slot.clear();
            }
        }
        looted
    }

    /// Deposits non-hotbar, non-favorited inventory items into target chest.
    pub fn deposit_all_into(&mut self, chest_items: &mut [Item], max_stack: i32) -> u32 {
        let mut deposited = 0;
        for inv_slot in &mut self.slots[10..] {
            if inv_slot.is_empty() || inv_slot.favorite {
                continue;
            }
            // Try stacking first
            for chest_slot in chest_items.iter_mut() {
                if chest_slot.id == inv_slot.id
                    && chest_slot.prefix == inv_slot.prefix
                    && chest_slot.stack < max_stack
                {
                    let space = max_stack - chest_slot.stack;
                    let add = space.min(inv_slot.stack);
                    chest_slot.stack += add;
                    inv_slot.stack -= add;
                    deposited += add as u32;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
            if inv_slot.is_empty() {
                continue;
            }
            // Empty slot in chest
            for chest_slot in chest_items.iter_mut() {
                if chest_slot.is_empty() {
                    *chest_slot = *inv_slot;
                    deposited += inv_slot.stack as u32;
                    inv_slot.clear();
                    break;
                }
            }
        }
        deposited
    }

    /// Ensures all 4 personal banks have at least `BANK_SLOTS` (40) slots initialized.
    pub fn ensure_personal_banks(&mut self) {
        if self.piggy_bank.len() < BANK_SLOTS {
            self.piggy_bank.resize(BANK_SLOTS, Item::EMPTY);
        }
        if self.safe.len() < BANK_SLOTS {
            self.safe.resize(BANK_SLOTS, Item::EMPTY);
        }
        if self.defenders_forge.len() < BANK_SLOTS {
            self.defenders_forge.resize(BANK_SLOTS, Item::EMPTY);
        }
        if self.void_vault.len() < BANK_SLOTS {
            self.void_vault.resize(BANK_SLOTS, Item::EMPTY);
        }
    }

    /// Switches between the 3 Terraria equipment loadouts (`0..3`), preserving
    /// current armor, vanity armor, and accessories in `saved_loadouts`.
    pub fn switch_loadout(&mut self, index: usize) -> bool {
        if index >= LOADOUT_COUNT {
            return false;
        }
        if self.saved_loadouts.len() < LOADOUT_COUNT {
            self.saved_loadouts
                .resize(LOADOUT_COUNT, EquipmentLoadout::default());
        }
        let current = self.active_loadout.min(LOADOUT_COUNT - 1);
        self.saved_loadouts[current] = EquipmentLoadout {
            armor: self.armor,
            vanity_armor: self.vanity_armor,
            accessories: self.accessories,
        };
        if index == current {
            return true;
        }
        let next = self.saved_loadouts[index].clone();
        self.armor = next.armor;
        self.vanity_armor = next.vanity_armor;
        self.accessories = next.accessories;
        self.active_loadout = index;
        true
    }

    /// Safely trashes an inventory slot; favorited items can never be trashed.
    pub fn trash_slot(&mut self, slot: usize) -> bool {
        if slot >= self.slots.len() || self.slots[slot].is_empty() || self.slots[slot].favorite {
            return false;
        }
        self.trash = self.slots[slot];
        self.slots[slot].clear();
        true
    }

    #[inline]
    fn max_stack_for(id: ItemId, registry: &ItemRegistry) -> i32 {
        registry.get(id).map_or(9999, |def| def.max_stack.max(1))
    }

    /// Authentic Terraria "Loot All": transfers every possible item from `chest`
    /// into inventory using each item's registered `max_stack`.
    pub fn loot_all_from_chest(&mut self, chest: &mut [Item], registry: &ItemRegistry) {
        for chest_slot in chest.iter_mut() {
            if chest_slot.is_empty() {
                continue;
            }
            let max_stack = Self::max_stack_for(chest_slot.id, registry);
            let item = *chest_slot;
            if let Some(leftover) = self.add_item(item, max_stack) {
                chest_slot.stack = leftover.stack;
            } else {
                chest_slot.clear();
            }
        }
    }

    /// Authentic Terraria "Deposit All": moves non-hotbar (`10..50`), non-favorited
    /// items into `chest`, stacking onto matching entries first and then filling empty slots.
    pub fn deposit_all_to_chest(&mut self, chest: &mut [Item], registry: &ItemRegistry) {
        for inv_slot in &mut self.slots[HOTBAR_SIZE..] {
            if inv_slot.is_empty() || inv_slot.favorite {
                continue;
            }
            let max_stack = Self::max_stack_for(inv_slot.id, registry);
            for chest_slot in chest.iter_mut() {
                if !chest_slot.is_empty()
                    && chest_slot.id == inv_slot.id
                    && chest_slot.prefix == inv_slot.prefix
                    && chest_slot.stack < max_stack
                {
                    let add = (max_stack - chest_slot.stack).min(inv_slot.stack);
                    chest_slot.stack += add;
                    inv_slot.stack -= add;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
            if inv_slot.is_empty() {
                continue;
            }
            for chest_slot in chest.iter_mut() {
                if chest_slot.is_empty() {
                    let place = inv_slot.stack.min(max_stack);
                    *chest_slot = Item {
                        stack: place,
                        ..*inv_slot
                    };
                    inv_slot.stack -= place;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
        }
    }

    /// Authentic Terraria "Quick Stack": moves non-hotbar (`10..50`), non-favorited
    /// items whose `ItemId` already exists in `chest`, topping up matching stacks first
    /// and overflowing into empty chest slots when needed. Returns total items moved.
    pub fn quick_stack_to_chest(&mut self, chest: &mut [Item], registry: &ItemRegistry) -> usize {
        let mut moved = 0usize;
        for inv_slot in &mut self.slots[HOTBAR_SIZE..] {
            if inv_slot.is_empty() || inv_slot.favorite {
                continue;
            }
            let chest_has_item = chest.iter().any(|c| !c.is_empty() && c.id == inv_slot.id);
            if !chest_has_item {
                continue;
            }
            let max_stack = Self::max_stack_for(inv_slot.id, registry);
            // 1. Top up existing matching stacks in chest
            for chest_slot in chest.iter_mut() {
                if !chest_slot.is_empty()
                    && chest_slot.id == inv_slot.id
                    && chest_slot.prefix == inv_slot.prefix
                    && chest_slot.stack < max_stack
                {
                    let add = (max_stack - chest_slot.stack).min(inv_slot.stack);
                    chest_slot.stack += add;
                    inv_slot.stack -= add;
                    moved += add as usize;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
            if inv_slot.is_empty() {
                continue;
            }
            // 2. Overflow into empty chest slots because chest already holds this item type
            for chest_slot in chest.iter_mut() {
                if chest_slot.is_empty() {
                    let place = inv_slot.stack.min(max_stack);
                    *chest_slot = Item {
                        stack: place,
                        ..*inv_slot
                    };
                    inv_slot.stack -= place;
                    moved += place as usize;
                    if inv_slot.stack <= 0 {
                        inv_slot.clear();
                        break;
                    }
                }
            }
        }
        moved
    }

    /// Authentic Terraria "Restock": refills existing partial stacks in the player's
    /// inventory (`0..50`) and ammo slots (`0..4`) from `chest` without filling empty slots.
    /// Returns total items restocked.
    pub fn restock_from_chest(&mut self, chest: &mut [Item], registry: &ItemRegistry) -> usize {
        let mut restocked = 0usize;
        for inv_slot in self.slots.iter_mut().chain(self.ammo.iter_mut()) {
            if inv_slot.is_empty() {
                continue;
            }
            let max_stack = Self::max_stack_for(inv_slot.id, registry);
            if inv_slot.stack >= max_stack {
                continue;
            }
            for chest_slot in chest.iter_mut() {
                if !chest_slot.is_empty()
                    && chest_slot.id == inv_slot.id
                    && chest_slot.prefix == inv_slot.prefix
                {
                    let take = (max_stack - inv_slot.stack).min(chest_slot.stack);
                    inv_slot.stack += take;
                    chest_slot.stack -= take;
                    restocked += take as usize;
                    if chest_slot.stack <= 0 {
                        chest_slot.clear();
                    }
                    if inv_slot.stack >= max_stack {
                        break;
                    }
                }
            }
        }
        restocked
    }

    /// Authentic Terraria "Sort Inventory": consolidates and sorts non-favorited items
    /// in main inventory slots `10..50`, leaving hotbar (`0..10`) and favorited items
    /// untouched in their exact slots.
    pub fn sort_inventory(&mut self, registry: &ItemRegistry) {
        let mut sortable_indices = Vec::new();
        let mut collected: Vec<Item> = Vec::new();

        for idx in HOTBAR_SIZE..INVENTORY_SIZE {
            let slot = self.slots[idx];
            if slot.favorite {
                continue;
            }
            sortable_indices.push(idx);
            if !slot.is_empty() {
                collected.push(slot);
            }
        }

        // Consolidate partial stacks of identical non-favorited items
        let mut merged: Vec<Item> = Vec::with_capacity(collected.len());
        for mut item in collected {
            let max_stack = Self::max_stack_for(item.id, registry);
            for existing in &mut merged {
                if existing.id == item.id
                    && existing.prefix == item.prefix
                    && existing.stack < max_stack
                {
                    let add = (max_stack - existing.stack).min(item.stack);
                    existing.stack += add;
                    item.stack -= add;
                    if item.stack <= 0 {
                        break;
                    }
                }
            }
            if item.stack > 0 {
                merged.push(item);
            }
        }

        // Sort deterministically by Terraria item category, rarity desc, ID asc, stack desc
        merged.sort_by(|a, b| {
            let key = |item: &Item| {
                let def = registry.get(item.id);
                let category = if let Some(d) = def {
                    if d.damage > 0
                        && d.pickaxe_power == 0
                        && d.axe_power == 0
                        && d.hammer_power == 0
                    {
                        0u8 // Weapons
                    } else if d.pickaxe_power > 0 || d.axe_power > 0 || d.hammer_power > 0 {
                        1u8 // Tools
                    } else if crate::equipment::armor_slot(item.id).is_some() {
                        2u8 // Armor
                    } else if crate::equipment::is_accessory(item.id) {
                        3u8 // Accessories
                    } else if d.creates_tile.is_some() || d.creates_wall.is_some() {
                        4u8 // Placeable blocks/furniture/walls
                    } else if d.consumable {
                        5u8 // Potions/consumables
                    } else {
                        6u8 // Materials & misc
                    }
                } else {
                    7u8
                };
                let rare_desc = def.map_or(0, |d| -d.rare);
                let damage_desc = def.map_or(0, |d| -d.damage);
                (category, rare_desc, damage_desc, item.id.0, -item.stack)
            };
            key(a).cmp(&key(b))
        });

        for (pos, slot_idx) in sortable_indices.into_iter().enumerate() {
            self.slots[slot_idx] = merged.get(pos).copied().unwrap_or(Item::EMPTY);
        }
    }

    /// Calculates pocket coin wealth in copper value across coin slots and main inventory.
    pub fn pocket_copper_wealth(&self) -> i64 {
        self.coins
            .iter()
            .chain(self.slots.iter())
            .filter(|item| !item.is_empty())
            .filter_map(|item| coin_copper_value(item.id).map(|unit| unit * i64::from(item.stack)))
            .sum()
    }

    /// Calculates coin wealth stored inside the Piggy Bank (`self.bank`).
    pub fn bank_copper_wealth(&self) -> i64 {
        self.bank
            .iter()
            .filter(|item| !item.is_empty())
            .filter_map(|item| coin_copper_value(item.id).map(|unit| unit * i64::from(item.stack)))
            .sum()
    }

    /// Calculates total coin wealth in copper value across coin slots, inventory, and piggy bank.
    pub fn total_copper_wealth(&self) -> i64 {
        self.pocket_copper_wealth() + self.bank_copper_wealth()
    }

    /// Adds coins to the dedicated coin slots, automatically consolidating denominations:
    /// 100 Copper -> 1 Silver, 100 Silver -> 1 Gold, 100 Gold -> 1 Platinum.
    /// Piggy Bank coins and stored items remain untouched.
    pub fn add_coins(&mut self, copper_amount: i64) {
        if copper_amount <= 0 {
            return;
        }
        let pocket = self.pocket_copper_wealth();
        self.rebuild_coins(pocket.saturating_add(copper_amount));
    }

    /// Deducts `copper_amount` from player coin wealth (pocket first, then Piggy Bank).
    /// Returns `true` if sufficient funds existed.
    pub fn deduct_coins(&mut self, copper_amount: i64) -> bool {
        if copper_amount < 0 {
            return false;
        }
        if copper_amount == 0 {
            return true;
        }
        let pocket = self.pocket_copper_wealth();
        if pocket >= copper_amount {
            self.rebuild_coins(pocket - copper_amount);
            return true;
        }
        let bank = self.bank_copper_wealth();
        if pocket.saturating_add(bank) < copper_amount {
            return false;
        }
        let bank_remaining = bank - (copper_amount - pocket);
        self.rebuild_coins(0);
        self.rebuild_bank_coins(bank_remaining);
        true
    }

    fn rebuild_coins(&mut self, mut copper_total: i64) {
        for c in &mut self.coins {
            c.clear();
        }
        for s in &mut self.slots {
            if is_coin(s.id) {
                s.clear();
            }
        }

        copper_total = copper_total.max(0);
        let platinum = (copper_total / 1_000_000).min(9999) as i32;
        copper_total %= 1_000_000;

        let gold = (copper_total / 10_000) as i32;
        copper_total %= 10_000;

        let silver = (copper_total / 100) as i32;
        let copper = (copper_total % 100) as i32;

        if copper > 0 {
            self.coins[0] = Item::new(terraria_core::prelude::ItemId(71), copper);
        }
        if silver > 0 {
            self.coins[1] = Item::new(terraria_core::prelude::ItemId(72), silver);
        }
        if gold > 0 {
            self.coins[2] = Item::new(terraria_core::prelude::ItemId(73), gold);
        }
        if platinum > 0 {
            self.coins[3] = Item::new(terraria_core::prelude::ItemId(74), platinum);
        }
    }

    fn rebuild_bank_coins(&mut self, mut copper_total: i64) {
        for b in &mut self.bank {
            if is_coin(b.id) {
                b.clear();
            }
        }

        copper_total = copper_total.max(0);
        let platinum = (copper_total / 1_000_000).min(9999) as i32;
        copper_total %= 1_000_000;
        let gold = (copper_total / 10_000) as i32;
        copper_total %= 10_000;
        let silver = (copper_total / 100) as i32;
        let copper = (copper_total % 100) as i32;

        let mut overflow = 0_i64;
        for (id, count, unit_value) in [
            (74, platinum, 1_000_000_i64),
            (73, gold, 10_000_i64),
            (72, silver, 100_i64),
            (71, copper, 1_i64),
        ] {
            if count <= 0 {
                continue;
            }
            if let Some(empty) = self.bank.iter_mut().find(|slot| slot.is_empty()) {
                *empty = Item::new(terraria_core::prelude::ItemId(id), count);
            } else {
                overflow += i64::from(count) * unit_value;
            }
        }
        if overflow > 0 {
            self.add_coins(overflow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ammo_consumption_is_atomic_and_starpower_requires_equipment() {
        use terraria_core::prelude::ItemId;
        let mut inv = Inventory::new();
        inv.slots[0] = Item::new(ItemId::MUSKET_BALL, 2);
        inv.ammo[0] = Item::new(ItemId::MUSKET_BALL, 3);
        assert!(!inv.consume_item(ItemId::MUSKET_BALL, 6));
        assert_eq!(inv.count_item(ItemId::MUSKET_BALL), 5);
        assert!(inv.consume_item(ItemId::MUSKET_BALL, 4));
        assert!(inv.ammo[0].is_empty());
        assert_eq!(inv.slots[0].stack, 1);
        inv.slots[1] = Item::new(ItemId::BAND_OF_STARPOWER, 1);
        assert_eq!(inv.get_equipment_stat_modifiers().max_mana_bonus, 0);
        inv.accessories[0] = inv.slots[1];
        assert_eq!(inv.get_equipment_stat_modifiers().max_mana_bonus, 20);
    }
    use terraria_core::prelude::ItemId;

    #[test]
    fn test_inventory_default_empty() {
        let inv = Inventory::new();
        assert_eq!(inv.slots.len(), INVENTORY_SIZE);
        assert!(inv.active_item().is_empty());
        assert_eq!(inv.coins.len(), COIN_SLOTS);
        assert_eq!(inv.ammo.len(), AMMO_SLOTS);
        assert!(inv.trash.is_empty());
        assert_eq!(inv.selected_slot, 0);
    }

    #[test]
    fn test_inventory_active_item_mut() {
        let mut inv = Inventory::new();
        inv.selected_slot = 4;
        let active = inv.active_item_mut();
        *active = Item::new(ItemId(1), 99);

        assert_eq!(inv.active_item().id, ItemId(1));
        assert_eq!(inv.active_item().stack, 99);
        assert_eq!(inv.slots[4].id, ItemId(1));
    }

    #[test]
    fn test_armor_defense_and_set_bonuses() {
        let mut inv = Inventory::new();
        assert_eq!(inv.total_defense(), 0);

        // Equip Iron Armor (Head 90: 2, Chest 81: 3, Legs 77: 2) -> 7 + 2 set bonus = 9
        inv.armor[0] = Item::new(ItemId(90), 1);
        inv.armor[1] = Item::new(ItemId(81), 1);
        inv.armor[2] = Item::new(ItemId(77), 1);

        assert_eq!(inv.set_bonus(), Some((SetBonus::Iron, 2)));
        assert_eq!(inv.total_defense(), 9);

        // Equip Hermes Boots & Cloud in a Bottle
        inv.accessories[0] = Item::new(ItemId(54), 1); // Hermes Boots
        inv.accessories[1] = Item::new(ItemId(53), 1); // Cloud in a Bottle

        assert!(inv.has_accessory(ItemId(54)));
        assert!(inv.has_accessory(ItemId(53)));
        assert!(!inv.has_accessory(ItemId(49)));
    }

    #[test]
    fn test_advanced_armor_sets_and_bonuses() {
        let mut inv = Inventory::new();

        // 1. Meteor Armor Set
        inv.armor[0] = Item::new(ItemId(123), 1); // Helmet (5 def)
        inv.armor[1] = Item::new(ItemId(124), 1); // Suit (6 def)
        inv.armor[2] = Item::new(ItemId(125), 1); // Leggings (5 def)
        assert_eq!(inv.total_defense(), 16);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Meteor, 0)));
        assert!(inv.space_gun_free_mana());
        let meteor_mods = inv.get_equipment_stat_modifiers();
        assert!(meteor_mods.space_gun_zero_mana);
        assert!((meteor_mods.magic_damage_mult - 1.27).abs() < 0.001);

        // 2. Jungle Armor Set
        inv.armor[0] = Item::new(ItemId(228), 1); // Jungle Hat (5 def)
        inv.armor[1] = Item::new(ItemId(229), 1); // Jungle Shirt (6 def)
        inv.armor[2] = Item::new(ItemId(230), 1); // Jungle Pants (6 def)
        assert_eq!(inv.total_defense(), 17);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Jungle, 0)));
        let jungle_mods = inv.get_equipment_stat_modifiers();
        assert_eq!(jungle_mods.max_mana_bonus, 80);
        assert!((jungle_mods.mana_cost_mult - 0.84).abs() < 0.001);
        assert_eq!(jungle_mods.magic_crit_bonus, 12.0);

        // 3. Shadow Armor Set
        inv.armor[0] = Item::new(ItemId::SHADOW_HELMET, 1); // Shadow Helmet (6 def)
        inv.armor[1] = Item::new(ItemId(101), 1); // Shadow Scalemail (7 def)
        inv.armor[2] = Item::new(ItemId::SHADOW_GREAVES, 1); // Shadow Greaves (6 def)
        assert_eq!(inv.total_defense(), 19);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Shadow, 0)));
        let shadow_mods = inv.get_equipment_stat_modifiers();
        assert_eq!(shadow_mods.all_crit_bonus, 15.0);
        assert_eq!(shadow_mods.acceleration_mult, 1.75);
        assert_eq!(shadow_mods.melee_speed_mult, 1.0);
        assert!(shadow_mods.has_shadow_trail);
        assert!((shadow_mods.movement_speed_mult - 1.15).abs() < 0.001);

        // 4. Crimson Armor Set
        inv.armor[0] = Item::new(ItemId(792), 1); // Crimson Helmet (6 def)
        inv.armor[1] = Item::new(ItemId(793), 1); // Crimson Scalemail (7 def)
        inv.armor[2] = Item::new(ItemId(794), 1); // Crimson Greaves (6 def)
        assert_eq!(inv.total_defense(), 19);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Crimson, 0)));
        let crimson_mods = inv.get_equipment_stat_modifiers();
        assert!((crimson_mods.all_damage_mult - 1.09).abs() < 0.001);
        assert!(crimson_mods.rapid_health_regen);

        // 5. Necro Armor Set
        inv.armor[0] = Item::new(ItemId(151), 1); // Necro Helmet (6 def)
        inv.armor[1] = Item::new(ItemId(152), 1); // Necro Breastplate (7 def)
        inv.armor[2] = Item::new(ItemId(153), 1); // Necro Greaves (6 def)
        assert_eq!(inv.total_defense(), 19);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Necro, 0)));
        let necro_mods = inv.get_equipment_stat_modifiers();
        assert_eq!(necro_mods.ammo_conservation_chance, 0.20);
    }

    #[test]
    fn test_chest_storage_loot_and_deposit() {
        let mut inv = Inventory::new();
        let mut chest = [Item::EMPTY; 40];

        // Put some items in chest
        chest[0] = Item::new(ItemId(2), 50); // 50 Dirt
        chest[1] = Item::new(ItemId(3), 25); // 25 Stone

        // Loot All
        let looted = inv.loot_all_from(&mut chest, 999);
        assert_eq!(looted, 75);
        assert!(chest[0].is_empty());
        assert!(chest[1].is_empty());
        assert_eq!(inv.count_item(ItemId(2)), 50);
        assert_eq!(inv.count_item(ItemId(3)), 25);

        // Move dirt to slot 15 (non-hotbar)
        inv.slots[15] = Item::new(ItemId(2), 50);
        inv.slots[0].clear(); // Clear from hotbar if any

        // Deposit All
        let deposited = inv.deposit_all_into(&mut chest, 999);
        assert!(deposited >= 50);
        assert!(inv.slots[15].is_empty());
        assert_eq!(chest[0].id.0, 2);
    }

    #[test]
    fn test_coin_accumulation_and_deduction() {
        let mut inv = Inventory::new();
        assert_eq!(inv.total_copper_wealth(), 0);

        // Add 50 copper
        inv.add_coins(50);
        assert_eq!(inv.total_copper_wealth(), 50);
        assert_eq!(inv.coins[0].id.0, 71);
        assert_eq!(inv.coins[0].stack, 50);

        // Add 60 copper -> total 110 copper -> 1 silver + 10 copper
        inv.add_coins(60);
        assert_eq!(inv.total_copper_wealth(), 110);
        assert_eq!(inv.coins[0].stack, 10);
        assert_eq!(inv.coins[1].id.0, 72);
        assert_eq!(inv.coins[1].stack, 1);

        // Add 9900 copper (99 silver) -> total 10010 copper -> 1 gold + 10 copper
        inv.add_coins(9900);
        assert_eq!(inv.total_copper_wealth(), 10010);
        assert_eq!(inv.coins[0].stack, 10);
        assert_eq!(inv.coins[1].stack, 0);
        assert_eq!(inv.coins[2].id.0, 73);
        assert_eq!(inv.coins[2].stack, 1);

        // Deduct 5000 copper (50 silver) -> remaining 5010 copper -> 50 silver + 10 copper
        let success = inv.deduct_coins(5000);
        assert!(success);
        assert_eq!(inv.total_copper_wealth(), 5010);
        assert_eq!(inv.coins[1].stack, 50);
        assert_eq!(inv.coins[0].stack, 10);

        // Deduct more than available -> should fail without altering funds
        let fail = inv.deduct_coins(6000);
        assert!(!fail);
        assert_eq!(inv.total_copper_wealth(), 5010);
    }

    #[test]
    fn ammo_classification_and_pickup_routing() {
        for arrow_id in [40, 41, 47, 51] {
            let id = ItemId(arrow_id);
            assert!(is_arrow(id));
            assert!(is_ammo(id));
            assert!(Inventory::is_arrow(id));
            assert!(Inventory::is_ammo(id));
        }
        assert!(!is_arrow(ItemId(97)));
        assert!(is_ammo(ItemId(97)));
        assert!(is_ammo(ItemId(234)));
        assert!(!is_ammo(ItemId(2)));

        let mut inv = Inventory::new();
        assert!(inv.add_item(Item::new(ItemId(47), 25), 9999).is_none());
        assert_eq!(inv.ammo[0], Item::new(ItemId(47), 25));
        assert!(inv.slots[0].is_empty());

        assert!(inv.add_item(Item::new(ItemId(97), 100), 9999).is_none());
        assert_eq!(inv.ammo[1], Item::new(ItemId(97), 100));
        assert_eq!(inv.count_item(ItemId(47)), 25);
        assert_eq!(inv.count_item(ItemId(97)), 100);
    }

    #[test]
    fn add_coins_and_coin_pickups_preserve_piggy_bank_state() {
        let mut inv = Inventory::new();
        inv.bank[0] = Item::new(ItemId(72), 50); // 50 Silver in Piggy Bank (5_000 copper)
        inv.bank[1] = Item::new(ItemId::OBSIDIAN_SKULL, 1);

        // Picking up coin items via add_item must route through add_coins and preserve bank
        assert!(inv.add_item(Item::new(ItemId(71), 150), 9999).is_none());
        assert!(inv.slots.iter().all(|s| s.is_empty()));
        assert_eq!(inv.coins[0], Item::new(ItemId(71), 50));
        assert_eq!(inv.coins[1], Item::new(ItemId(72), 1));
        assert_eq!(inv.bank[0], Item::new(ItemId(72), 50));
        assert_eq!(inv.bank[1], Item::new(ItemId::OBSIDIAN_SKULL, 1));
        assert_eq!(inv.pocket_copper_wealth(), 150);
        assert_eq!(inv.bank_copper_wealth(), 5_000);
        assert_eq!(inv.total_copper_wealth(), 5_150);

        // Pocket-only spend must leave bank coins intact
        assert!(inv.deduct_coins(100));
        assert_eq!(inv.pocket_copper_wealth(), 50);
        assert_eq!(inv.bank[0], Item::new(ItemId(72), 50));
        assert_eq!(inv.total_copper_wealth(), 5_050);

        // Spending beyond pocket draws only shortfall from bank without deleting other bank items
        assert!(inv.deduct_coins(1_050));
        assert_eq!(inv.pocket_copper_wealth(), 0);
        assert_eq!(inv.bank_copper_wealth(), 4_000);
        assert_eq!(inv.bank[0], Item::new(ItemId(72), 40));
        assert_eq!(inv.bank[1], Item::new(ItemId::OBSIDIAN_SKULL, 1));
        assert_eq!(inv.total_copper_wealth(), 4_000);
    }

    #[test]
    fn inventory_total_defense_counts_ebonwood_and_shadewood_sets() {
        for [h, b, l] in [[730, 731, 732], [924, 925, 926]] {
            let mut inv = Inventory::new();
            inv.armor[0] = Item::new(ItemId(h), 1);
            inv.armor[1] = Item::new(ItemId(b), 1);
            inv.armor[2] = Item::new(ItemId(l), 1);
            assert_eq!(inv.set_bonus(), Some((SetBonus::Wood, 1)));
            assert_eq!(inv.total_defense(), 5);
        }

        let mut mixed = Inventory::new();
        mixed.armor[0] = Item::new(ItemId(730), 1);
        mixed.armor[1] = Item::new(ItemId(925), 1);
        mixed.armor[2] = Item::new(ItemId(732), 1);
        assert_eq!(mixed.set_bonus(), None);
        assert_eq!(mixed.total_defense(), 4);
    }

    #[test]
    fn test_ninja_and_bee_armor_sets_and_m11_accessories() {
        let mut inv = Inventory::new();

        // 1. Ninja Armor Set
        inv.armor[0] = Item::new(ItemId(256), 1); // Ninja Hood (2 def, +3% crit)
        inv.armor[1] = Item::new(ItemId(257), 1); // Ninja Shirt (4 def, +3% crit)
        inv.armor[2] = Item::new(ItemId(258), 1); // Ninja Pants (3 def, +3% crit)
        assert_eq!(inv.total_defense(), 9);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Ninja, 0)));
        let ninja_mods = inv.get_equipment_stat_modifiers();
        assert!((ninja_mods.movement_speed_mult - 1.20).abs() < 1e-4);
        assert!((ninja_mods.all_crit_bonus - 9.0).abs() < 1e-4);

        // 2. Bee Armor Set
        inv.armor[0] = Item::new(ItemId(2361), 1); // Bee Headgear (4 def, +4% summon dmg)
        inv.armor[1] = Item::new(ItemId(2362), 1); // Bee Breastplate (5 def, +4% summon dmg)
        inv.armor[2] = Item::new(ItemId(2363), 1); // Bee Greaves (4 def, +5% summon dmg)
        assert_eq!(inv.total_defense(), 13);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Bee, 0)));
        let bee_mods = inv.get_equipment_stat_modifiers();
        assert_eq!(bee_mods.max_minions_bonus, 2);
        assert!((bee_mods.summon_damage_mult - 1.23).abs() < 1e-4); // 4% + 4% + 5% + 10% = 23%

        // 3. Jungle Armor Set
        inv.armor[0] = Item::new(ItemId(228), 1);
        inv.armor[1] = Item::new(ItemId(229), 1);
        inv.armor[2] = Item::new(ItemId(230), 1);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Jungle, 0)));
        let jungle_mods = inv.get_equipment_stat_modifiers();
        assert!((jungle_mods.mana_cost_mult - 0.84).abs() < 1e-4); // -16% mana usage

        // 4. M11 Accessories: Mana Flower (555), Magiluminescence (5107), Pygmy Necklace (1158)
        inv.armor.fill(Item::EMPTY);
        inv.accessories[0] = Item::new(ItemId(555), 1);
        inv.accessories[1] = Item::new(ItemId(5107), 1);
        inv.accessories[2] = Item::new(ItemId(1158), 1);
        let acc_mods = inv.get_equipment_stat_modifiers();
        assert!(acc_mods.auto_mana);
        assert!((acc_mods.mana_cost_mult - 0.92).abs() < 1e-4); // -8% mana cost
        assert!((acc_mods.movement_speed_mult - 1.15).abs() < 1e-4); // +15% move speed
        assert!((acc_mods.acceleration_mult - 1.75).abs() < 1e-4); // 1.75x accel
        assert!(acc_mods.emits_light);
        assert_eq!(acc_mods.light_radius, 120.0);
        assert_eq!(acc_mods.max_minions_bonus, 1);
    }

    #[test]
    fn test_reforge_prefix_aggregation_on_accessories_and_weapons() {
        let mut inv = Inventory::new();
        // Accessory 0: Warding (65) -> +4 def
        let mut warding = Item::new(ItemId(54), 1);
        warding.prefix = 65;
        inv.accessories[0] = warding;

        // Accessory 1: Lucky (68) -> +4% crit
        let mut lucky = Item::new(ItemId(18), 1);
        lucky.prefix = 68;
        inv.accessories[1] = lucky;

        // Accessory 2: Menacing (72) -> +4% damage
        let mut menacing = Item::new(ItemId(49), 1);
        menacing.prefix = 72;
        inv.accessories[2] = menacing;

        // Accessory 3: Quick (76) -> +4% movement speed
        let mut quick = Item::new(ItemId(53), 1);
        quick.prefix = 76;
        inv.accessories[3] = quick;

        // Accessory 4: Violent (80) -> +4% melee speed
        let mut violent = Item::new(ItemId(111), 1);
        violent.prefix = 80;
        inv.accessories[4] = violent;

        // Active weapon: Legendary (81) -> +15% damage, 0.90 speed mult (10% faster), +5% crit
        let mut weapon = Item::new(ItemId(4), 1);
        weapon.prefix = 81;
        inv.slots[0] = weapon;
        inv.selected_slot = 0;

        let mods = inv.get_equipment_stat_modifiers();
        assert_eq!(mods.defense_bonus, 4);
        assert_eq!(inv.total_defense(), 4);
        assert!((mods.all_crit_bonus - 9.0).abs() < 1e-4); // 4% (Lucky) + 5% (Legendary)
        assert!((mods.movement_speed_mult - 1.04).abs() < 1e-4); // 4% (Quick)
        assert!(mods.all_damage_mult > 1.15); // Menacing (+4%) * Legendary (+15%)
        assert!(mods.melee_speed_mult > 1.04); // Violent (+4%) * (1 / 0.90)
    }

    #[test]
    fn test_molten_armor_defense_and_fire_immunity() {
        let mut inv = Inventory::new();
        inv.armor[0] = Item::new(ItemId(231), 1); // Molten Helmet (8 def, +7% crit)
        inv.armor[1] = Item::new(ItemId(232), 1); // Molten Breastplate (9 def, +7% melee dmg)
        inv.armor[2] = Item::new(ItemId(233), 1); // Molten Greaves (8 def, +7% melee speed)

        assert_eq!(inv.total_defense(), 25); // 8 + 9 + 8 = 25
        assert_eq!(inv.set_bonus(), Some((SetBonus::Molten, 0)));

        let mods = inv.get_equipment_stat_modifiers();
        assert_eq!(mods.all_crit_bonus, 7.0);
        assert!((mods.melee_damage_mult - 1.17).abs() < 1e-4); // 7% piece + 10% set bonus = 17%
        assert!((mods.melee_speed_mult - 1.07).abs() < 1e-4); // 7% piece
        assert!(mods.fire_immunity);
    }

    #[test]
    fn test_class_emblems_and_demon_heart_slot_gating() {
        let mut inv = Inventory::new();
        // Slots 0..4: 4 class emblems + Band of Starpower
        inv.accessories[0] = Item::new(ItemId(489), 1); // Warrior Emblem (+15% melee)
        inv.accessories[1] = Item::new(ItemId(490), 1); // Ranger Emblem (+15% ranged)
        inv.accessories[2] = Item::new(ItemId(491), 1); // Sorcerer Emblem (+15% magic)
        inv.accessories[3] = Item::new(ItemId(2998), 1); // Summoner Emblem (+15% summon)
        inv.accessories[4] = Item::new(ItemId::BAND_OF_STARPOWER, 1); // +20 max mana

        // Slot 5 (6th slot): Pygmy Necklace (+1 max minion)
        inv.accessories[5] = Item::new(ItemId(1158), 1);

        // Without Demon Heart: only 5 slots active in any difficulty
        assert_eq!(inv.active_accessory_slots(0), 5);
        assert_eq!(inv.active_accessory_slots(1), 5);
        let mods_classic = inv.get_equipment_stat_modifiers_with_difficulty(0);
        assert!((mods_classic.melee_damage_mult - 1.15).abs() < 1e-4);
        assert!((mods_classic.ranged_damage_mult - 1.15).abs() < 1e-4);
        assert!((mods_classic.magic_damage_mult - 1.15).abs() < 1e-4);
        assert!((mods_classic.summon_damage_mult - 1.15).abs() < 1e-4);
        assert_eq!(mods_classic.max_mana_bonus, 20);
        assert_eq!(mods_classic.max_minions_bonus, 0); // 6th slot inactive!

        // Consume Demon Heart
        inv.demon_heart_used = true;

        // In Classic mode (difficulty 0): 6th slot remains inactive per vanilla rules
        assert_eq!(inv.active_accessory_slots(0), 5);
        let mods_diff0 = inv.get_equipment_stat_modifiers_with_difficulty(0);
        assert_eq!(mods_diff0.max_minions_bonus, 0);

        // In Expert/Master mode (difficulty >= 1): 6th slot is active!
        assert_eq!(inv.active_accessory_slots(1), 6);
        assert_eq!(inv.active_accessory_slots(2), 6);
        let mods_diff1 = inv.get_equipment_stat_modifiers_with_difficulty(1);
        assert_eq!(mods_diff1.max_minions_bonus, 1); // Pygmy Necklace active!
    }

    #[test]
    fn test_hardmode_and_endgame_armor_sets_and_modifiers() {
        let mut inv = Inventory::new();

        // Cobalt (Melee Helmet 372: 11 + 8 + 7 = 26)
        inv.armor = [
            Item::new(ItemId(372), 1),
            Item::new(ItemId(374), 1),
            Item::new(ItemId(375), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Cobalt, 0)));
        assert_eq!(inv.total_defense(), 26);
        assert!((inv.get_equipment_stat_modifiers().melee_speed_mult - 1.30).abs() < 1e-4);

        // Palladium (Mask 1205: 14 + 10 + 8 = 32, Rapid Healing)
        inv.armor = [
            Item::new(ItemId(1205), 1),
            Item::new(ItemId(1208), 1),
            Item::new(ItemId(1209), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Palladium, 0)));
        assert_eq!(inv.total_defense(), 32);
        let pal = inv.get_equipment_stat_modifiers();
        assert!(pal.rapid_health_regen);
        assert!(pal.life_regen_bonus >= 4);

        // Mythril (Hood 376: 3 + 12 + 9 = 24, -17% mana)
        inv.armor = [
            Item::new(ItemId(376), 1),
            Item::new(ItemId(379), 1),
            Item::new(ItemId(380), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Mythril, 0)));
        assert_eq!(inv.total_defense(), 24);
        assert!((inv.get_equipment_stat_modifiers().mana_cost_mult - 0.83).abs() < 1e-4);

        // Orichalcum (Mask 1210: 19 + 13 + 10 = 42, flower petals)
        inv.armor = [
            Item::new(ItemId(1210), 1),
            Item::new(ItemId(1213), 1),
            Item::new(ItemId(1214), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Orichalcum, 0)));
        assert_eq!(inv.total_defense(), 42);
        assert!(inv.get_equipment_stat_modifiers().flower_petals);

        // Adamantite (Mask 402 Ranged: 8 + 16 + 12 = 36, 25% ammo save)
        inv.armor = [
            Item::new(ItemId(402), 1),
            Item::new(ItemId(403), 1),
            Item::new(ItemId(404), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Adamantite, 0)));
        assert_eq!(inv.total_defense(), 36);
        assert!((inv.get_equipment_stat_modifiers().ammo_conservation_chance - 0.25).abs() < 1e-4);

        // Titanium (Mask 1215: 23 + 15 + 11 = 49, shadow dodge shards)
        inv.armor = [
            Item::new(ItemId(1215), 1),
            Item::new(ItemId(1218), 1),
            Item::new(ItemId(1219), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Titanium, 0)));
        assert_eq!(inv.total_defense(), 49);
        assert!(inv.get_equipment_stat_modifiers().shadow_dodge_shards);

        // Hallowed (Mask 559: 24 + 15 + 11 = 50, Holy Protection dodge)
        inv.armor = [
            Item::new(ItemId(559), 1),
            Item::new(ItemId(551), 1),
            Item::new(ItemId(552), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Hallowed, 0)));
        assert_eq!(inv.total_defense(), 50);
        assert!(inv.get_equipment_stat_modifiers().holy_protection_dodge);

        // Hallowed Summoner Hood (4873: 1 + 15 + 11 = 27, +3 minions)
        inv.armor[0] = Item::new(ItemId(4873), 1);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Hallowed, 0)));
        assert_eq!(inv.get_equipment_stat_modifiers().max_minions_bonus, 3);

        // Chlorophyte (Mask 1001: 20 + 18 + 13 = 51, leaf crystal + 5% DR)
        inv.armor = [
            Item::new(ItemId(1001), 1),
            Item::new(ItemId(1004), 1),
            Item::new(ItemId(1005), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Chlorophyte, 0)));
        assert_eq!(inv.total_defense(), 51);
        let chl = inv.get_equipment_stat_modifiers();
        assert!(chl.leaf_crystal);
        assert!((chl.damage_reduction - 0.05).abs() < 1e-4);

        // Turtle (1316/1317/1318: 21 + 27 + 17 = 65, 15% DR + 200% thorns)
        inv.armor = [
            Item::new(ItemId(1316), 1),
            Item::new(ItemId(1317), 1),
            Item::new(ItemId(1318), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Turtle, 0)));
        assert_eq!(inv.total_defense(), 65);
        let turtle = inv.get_equipment_stat_modifiers();
        assert!((turtle.damage_reduction - 0.15).abs() < 1e-4);
        assert!((turtle.thorns_reflect - 2.0).abs() < 1e-4);

        // Beetle Shell (2199/2201/2202: 23 + 32 + 18 = 73, 45% DR)
        inv.armor = [
            Item::new(ItemId(2199), 1),
            Item::new(ItemId(2201), 1),
            Item::new(ItemId(2202), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Beetle, 0)));
        assert_eq!(inv.total_defense(), 73);
        let b_shell = inv.get_equipment_stat_modifiers();
        assert!(b_shell.beetle_endurance);
        assert!((b_shell.damage_reduction - 0.45).abs() < 1e-4);

        // Beetle Scale Mail (2199/2200/2202: 23 + 20 + 18 = 61, Beetle Might)
        inv.armor[1] = Item::new(ItemId(2200), 1);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Beetle, 0)));
        assert_eq!(inv.total_defense(), 61);
        assert!(inv.get_equipment_stat_modifiers().beetle_might);

        // Shroomite (1546/1549/1550: 11 + 24 + 16 = 51, Stealth)
        inv.armor = [
            Item::new(ItemId(1546), 1),
            Item::new(ItemId(1549), 1),
            Item::new(ItemId(1550), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Shroomite, 0)));
        assert_eq!(inv.total_defense(), 51);
        assert!(inv.get_equipment_stat_modifiers().stealth_mode);

        // Spectre Hood (1503/1504/1505: 6 + 14 + 10 = 30, lifesteal) & Mask (2189: 42 def, homing orbs)
        inv.armor = [
            Item::new(ItemId(1503), 1),
            Item::new(ItemId(1504), 1),
            Item::new(ItemId(1505), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Spectre, 0)));
        assert_eq!(inv.total_defense(), 30);
        assert!(inv.get_equipment_stat_modifiers().life_steal_on_magic);
        inv.armor[0] = Item::new(ItemId(2189), 1);
        assert_eq!(inv.total_defense(), 42);
        assert!(inv.get_equipment_stat_modifiers().homing_magic_orbs);

        // Spooky (1832/1833/1834: 30 def, +4 minions, +58% summon dmg)
        inv.armor = [
            Item::new(ItemId(1832), 1),
            Item::new(ItemId(1833), 1),
            Item::new(ItemId(1834), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Spooky, 0)));
        assert_eq!(inv.total_defense(), 30);
        let spooky = inv.get_equipment_stat_modifiers();
        assert_eq!(spooky.max_minions_bonus, 4);
        assert!((spooky.summon_damage_mult - 1.58).abs() < 1e-4);

        // Tiki (1159/1160/1161: 35 def, +4 minions, +30% whip range)
        inv.armor = [
            Item::new(ItemId(1159), 1),
            Item::new(ItemId(1160), 1),
            Item::new(ItemId(1161), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Tiki, 0)));
        assert_eq!(inv.total_defense(), 35);
        let tiki = inv.get_equipment_stat_modifiers();
        assert_eq!(tiki.max_minions_bonus, 4);
        assert!((tiki.whip_range_mult - 1.30).abs() < 1e-4);

        // Solar Flare (2763/2764/2765: 78 def, Solar Shield 30% DR + dash + regen)
        inv.armor = [
            Item::new(ItemId(2763), 1),
            Item::new(ItemId(2764), 1),
            Item::new(ItemId(2765), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::SolarFlare, 0)));
        assert_eq!(inv.total_defense(), 78);
        let solar = inv.get_equipment_stat_modifiers();
        assert!(solar.solar_shield_dash);
        assert!((solar.damage_reduction - 0.30).abs() < 1e-4);
        assert_eq!(solar.life_regen_bonus, 3);

        // Vortex (2757/2758/2759: 62 def, Stealth + 25% ammo save)
        inv.armor = [
            Item::new(ItemId(2757), 1),
            Item::new(ItemId(2758), 1),
            Item::new(ItemId(2759), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Vortex, 0)));
        assert_eq!(inv.total_defense(), 62);
        let vortex = inv.get_equipment_stat_modifiers();
        assert!(vortex.stealth_mode);
        assert!((vortex.ammo_conservation_chance - 0.25).abs() < 1e-4);

        // Nebula (2760/2761/2762: 46 def, Nebula Boosters)
        inv.armor = [
            Item::new(ItemId(2760), 1),
            Item::new(ItemId(2761), 1),
            Item::new(ItemId(2762), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Nebula, 0)));
        assert_eq!(inv.total_defense(), 46);
        assert!(inv.get_equipment_stat_modifiers().nebula_boosters);

        // Stardust (3381/3382/3383: 38 def, +5 minions, +66% summon dmg, Guardian)
        inv.armor = [
            Item::new(ItemId(3381), 1),
            Item::new(ItemId(3382), 1),
            Item::new(ItemId(3383), 1),
        ];
        assert_eq!(inv.set_bonus(), Some((SetBonus::Stardust, 0)));
        assert_eq!(inv.total_defense(), 38);
        let sd = inv.get_equipment_stat_modifiers();
        assert_eq!(sd.max_minions_bonus, 5);
        assert!((sd.summon_damage_mult - 1.66).abs() < 1e-4);
        assert!(sd.stardust_guardian);
    }

    #[test]
    fn test_hardmode_arrows_and_bullets_classification() {
        for arrow in [40, 41, 47, 51, 265, 516, 545, 988, 1235, 1334, 1341, 3568] {
            assert!(is_arrow(ItemId(arrow)), "Expected arrow {arrow}");
            assert!(is_ammo(ItemId(arrow)), "Expected ammo for arrow {arrow}");
        }
        for bullet in [97, 234, 278, 515, 546, 1179, 1302, 1335, 1342, 3567] {
            assert!(
                !is_arrow(ItemId(bullet)),
                "Bullet {bullet} must not be arrow"
            );
            assert!(is_ammo(ItemId(bullet)), "Expected ammo for bullet {bullet}");
        }
    }

    #[test]
    fn test_personal_banks_and_three_equipment_loadouts() {
        let mut inv = Inventory::new();
        assert_eq!(inv.piggy_bank.len(), BANK_SLOTS);
        assert_eq!(inv.safe.len(), BANK_SLOTS);
        assert_eq!(inv.defenders_forge.len(), BANK_SLOTS);
        assert_eq!(inv.void_vault.len(), BANK_SLOTS);
        assert_eq!(inv.active_loadout, 0);
        assert_eq!(inv.saved_loadouts.len(), LOADOUT_COUNT);

        // Equip Solar Flare + Wings in Loadout 0
        inv.armor = [
            Item::new(ItemId(2763), 1),
            Item::new(ItemId(2764), 1),
            Item::new(ItemId(2765), 1),
        ];
        inv.accessories[0] = Item::new(ItemId(3468), 1);

        // Switch to Loadout 1 -> clean slots; equip Vortex
        assert!(inv.switch_loadout(1));
        assert_eq!(inv.active_loadout, 1);
        assert!(inv.armor[0].is_empty());
        assert!(inv.accessories[0].is_empty());
        inv.armor = [
            Item::new(ItemId(2757), 1),
            Item::new(ItemId(2758), 1),
            Item::new(ItemId(2759), 1),
        ];
        inv.accessories[0] = Item::new(ItemId(3469), 1);

        // Switch to Loadout 2 -> equip Stardust
        assert!(inv.switch_loadout(2));
        assert_eq!(inv.active_loadout, 2);
        inv.armor = [
            Item::new(ItemId(3381), 1),
            Item::new(ItemId(3382), 1),
            Item::new(ItemId(3383), 1),
        ];

        // Out-of-bounds loadout fails without altering current equipment
        assert!(!inv.switch_loadout(3));
        assert_eq!(inv.active_loadout, 2);
        assert_eq!(inv.set_bonus(), Some((SetBonus::Stardust, 0)));

        // Switch back to Loadout 0 -> Solar Flare & Solar Wings restored
        assert!(inv.switch_loadout(0));
        assert_eq!(inv.set_bonus(), Some((SetBonus::SolarFlare, 0)));
        assert_eq!(inv.accessories[0].id, ItemId(3468));

        // Switch back to Loadout 1 -> Vortex & Vortex Booster restored
        assert!(inv.switch_loadout(1));
        assert_eq!(inv.set_bonus(), Some((SetBonus::Vortex, 0)));
        assert_eq!(inv.accessories[0].id, ItemId(3469));
    }

    #[test]
    fn test_inventory_qol_respects_favorites_and_hotbar() {
        let reg = ItemRegistry::new();
        let mut inv = Inventory::new();
        let mut chest = [Item::EMPTY; 40];

        // Hotbar item (slot 0) and favorited backpack item (slot 10)
        inv.slots[0] = Item::new(ItemId::DIRT_BLOCK, 20);
        let mut fav_stone = Item::new(ItemId::STONE_BLOCK, 50);
        fav_stone.favorite = true;
        inv.slots[10] = fav_stone;
        inv.slots[11] = Item::new(ItemId::DIRT_BLOCK, 30);
        inv.slots[12] = Item::new(ItemId::WOOD, 40);

        // Favorited item cannot be trashed
        assert!(!inv.trash_slot(10));
        assert_eq!(inv.slots[10], fav_stone);

        // Quick Stack: chest already has Stone & Dirt (not Wood)
        chest[0] = Item::new(ItemId::STONE_BLOCK, 10);
        chest[1] = Item::new(ItemId::DIRT_BLOCK, 15);
        let quick_stacked = inv.quick_stack_to_chest(&mut chest, &reg);
        assert_eq!(quick_stacked, 30); // Only non-fav slot 11 Dirt moved!
        assert_eq!(chest[1].stack, 45);
        assert_eq!(chest[0].stack, 10); // Fav stone NOT moved
        assert_eq!(inv.slots[0].stack, 20); // Hotbar Dirt NOT moved
        assert_eq!(inv.slots[10], fav_stone); // Fav stone intact
        assert!(inv.slots[11].is_empty());
        assert_eq!(inv.slots[12].stack, 40); // Wood not in chest -> stayed

        // Deposit All: moves Wood (slot 12), preserves hotbar (slot 0) and favorited (slot 10)
        inv.deposit_all_to_chest(&mut chest, &reg);
        assert!(inv.slots[12].is_empty());
        assert_eq!(inv.slots[0].stack, 20);
        assert_eq!(inv.slots[10], fav_stone);
        assert!(chest.iter().any(|c| c.id == ItemId::WOOD && c.stack == 40));

        // Restock: refills partial hotbar Dirt (20 -> 65 using chest's 45) & does NOT pull Wood (not in inv)
        let restocked = inv.restock_from_chest(&mut chest, &reg);
        assert_eq!(restocked, 45 + 10); // 45 Dirt to slot 0 + 10 Stone to favorited slot 10!
        assert_eq!(inv.slots[0].stack, 65);
        assert_eq!(inv.slots[10].stack, 60);
        assert_eq!(inv.count_item(ItemId::WOOD), 0); // Wood stays in chest

        // Loot All pulls remaining Wood from chest
        inv.loot_all_from_chest(&mut chest, &reg);
        assert_eq!(inv.count_item(ItemId::WOOD), 40);
        assert!(chest.iter().all(|c| c.is_empty()));

        // Sort Inventory: keeps hotbar (0..10) & favorited (slot 10) pinned, sorts/merges 11..50
        inv.slots[15] = Item::new(ItemId::WOOD, 10);
        inv.slots[20] = Item::new(ItemId::WOOD, 25);
        inv.slots[25] = Item::new(ItemId::IRON_BROADSWORD, 1);
        inv.slots[30] = Item::new(ItemId::IRON_PICKAXE, 1);
        let hotbar_before = inv.slots[0];
        let fav_before = inv.slots[10];
        inv.sort_inventory(&reg);

        assert_eq!(inv.slots[0], hotbar_before); // Hotbar untouched
        assert_eq!(inv.slots[10], fav_before); // Favorite pinned in slot 10
        assert_eq!(inv.slots[11].id, ItemId::IRON_BROADSWORD); // Weapons first
        assert_eq!(inv.slots[12].id, ItemId::IRON_PICKAXE); // Tools second
        assert_eq!(inv.slots[13], Item::new(ItemId::WOOD, 35)); // Backpack Wood merged (10 + 25)
        assert_eq!(inv.count_item(ItemId::WOOD), 75); // 40 in hotbar + 35 in backpack
    }

    #[test]
    fn test_inventory_lazy_bank_and_loadout_initialization() {
        let mut inv = Inventory::new();
        // Simulate a legacy deserialized inventory with empty bank/loadout vectors
        inv.piggy_bank.clear();
        inv.safe.clear();
        inv.defenders_forge.clear();
        inv.void_vault.clear();
        inv.saved_loadouts.clear();

        inv.ensure_personal_banks();
        assert_eq!(inv.piggy_bank.len(), BANK_SLOTS);
        assert_eq!(inv.safe.len(), BANK_SLOTS);
        assert_eq!(inv.defenders_forge.len(), BANK_SLOTS);
        assert_eq!(inv.void_vault.len(), BANK_SLOTS);

        inv.armor[0] = Item::new(ItemId(2763), 1);
        assert!(inv.switch_loadout(1));
        assert_eq!(inv.saved_loadouts.len(), LOADOUT_COUNT);
        assert!(inv.armor[0].is_empty());
        assert!(inv.switch_loadout(0));
        assert_eq!(inv.armor[0].id, ItemId(2763));
    }

    #[test]
    fn full_catalog_6144_items_research_counts_and_shimmer_metadata() {
        use crate::full_catalog::{
            lookup_catalog_item, lookup_research_count, lookup_shimmer_transform, ITEM_CATALOG,
            TERRARIA_ITEM_CATALOG_LEN,
        };

        assert_eq!(TERRARIA_ITEM_CATALOG_LEN, 6144);
        assert_eq!(ITEM_CATALOG.len(), 6144);

        let researchable = ITEM_CATALOG
            .iter()
            .filter(|row| row.research_count > 0)
            .count();
        assert_eq!(researchable, 6087);

        let shimmer_entries = ITEM_CATALOG.iter().filter(|row| row.shimmer_to > 0).count();
        assert_eq!(shimmer_entries, 311);

        // Spot-check exact official Terraria 1.4.5.0 Sacrifices.tsv counts
        assert_eq!(lookup_research_count(2), 100); // Dirt Block (L)
        assert_eq!(lookup_research_count(8), 100); // Torch (L)
        assert_eq!(lookup_research_count(9), 100); // Wood (L)
        assert_eq!(lookup_research_count(22), 25); // Iron Bar (B)
        assert_eq!(lookup_research_count(30), 400); // Wood Wall (O)
        assert_eq!(lookup_research_count(40), 99); // Wooden Arrow (K)
        assert_eq!(lookup_research_count(4956), 1); // Zenith (D)
        assert_eq!(lookup_shimmer_transform(29), Some((5337, false))); // Life Crystal -> Vital Crystal
        assert_eq!(lookup_shimmer_transform(1326), Some((5335, true))); // Rod of Discord -> Rod of Harmony (post-Moon Lord)
        assert_eq!(lookup_shimmer_transform(779), Some((5134, true))); // Clentaminator -> Terraformer (post-Moon Lord)
        assert_eq!(lookup_catalog_item(6144).unwrap().id, 6144);

        // Catalog defense fallback works for non-bespoke armor & accessory items
        assert_eq!(Inventory::get_piece_defense(ItemId(37)), 1); // Goggles
        assert_eq!(Inventory::get_piece_defense(ItemId(3801)), 27); // Squire Plating
        assert_eq!(Inventory::get_piece_defense(ItemId(5279)), 1); // Ash Wood Helmet
    }

    #[test]
    fn expanded_60_plus_armor_sets_and_canonical_bonuses() {
        let sets: &[([i32; 3], SetBonus, i32)] = &[
            ([727, 728, 729], SetBonus::Wood, 1),
            ([89, 80, 76], SetBonus::Copper, 2),
            ([687, 688, 689], SetBonus::Tin, 2),
            ([90, 81, 77], SetBonus::Iron, 2),
            ([690, 691, 692], SetBonus::Lead, 3),
            ([91, 82, 78], SetBonus::Silver, 3),
            ([693, 694, 695], SetBonus::Tungsten, 3),
            ([92, 83, 79], SetBonus::Gold, 3),
            ([696, 697, 698], SetBonus::Platinum, 4),
            ([730, 731, 732], SetBonus::Ebonwood, 1),
            ([924, 925, 926], SetBonus::Shadewood, 1),
            ([733, 734, 735], SetBonus::RichMahogany, 1),
            ([736, 737, 738], SetBonus::Pearlwood, 1),
            ([2509, 2510, 2511], SetBonus::BorealWood, 1),
            ([2512, 2513, 2514], SetBonus::PalmWood, 1),
            ([5279, 5280, 5281], SetBonus::AshWood, 0),
            ([894, 895, 896], SetBonus::Cactus, 0),
            ([1731, 1732, 1733], SetBonus::Pumpkin, 0),
            ([123, 124, 125], SetBonus::Meteor, 0),
            ([102, 101, 100], SetBonus::Shadow, 0),
            ([956, 957, 958], SetBonus::AncientShadow, 0),
            ([792, 793, 794], SetBonus::Crimson, 0),
            ([228, 229, 230], SetBonus::Jungle, 0),
            ([960, 961, 962], SetBonus::AncientCobalt, 0),
            ([151, 152, 153], SetBonus::Necro, 0),
            ([256, 257, 258], SetBonus::Ninja, 0),
            ([3374, 3375, 3376], SetBonus::Fossil, 0),
            ([3187, 3188, 3189], SetBonus::Gladiator, 0),
            ([3266, 3267, 3268], SetBonus::ObsidianOutlaw, 0),
            ([2361, 2362, 2363], SetBonus::Bee, 0),
            ([2367, 2368, 2369], SetBonus::Angler, 0),
            ([88, 410, 411], SetBonus::Mining, 0),
            ([1135, 1136, 0], SetBonus::Rain, 0),
            ([803, 804, 805], SetBonus::Eskimo, 0),
            ([231, 232, 233], SetBonus::Molten, 0),
            ([2370, 2371, 2372], SetBonus::Spider, 0),
            ([3776, 3777, 3778], SetBonus::Forbidden, 0),
            ([684, 685, 686], SetBonus::Frost, 0),
            ([3800, 3801, 3802], SetBonus::Squire, 0),
            ([3803, 3804, 3805], SetBonus::Huntress, 0),
            ([3797, 3798, 3799], SetBonus::Apprentice, 0),
            ([3806, 3807, 3808], SetBonus::Monk, 0),
            ([3871, 3872, 3873], SetBonus::ValhallaKnight, 0),
            ([3877, 3878, 3879], SetBonus::RedRiding, 0),
            ([3874, 3875, 3876], SetBonus::DarkArtist, 0),
            ([3880, 3881, 3882], SetBonus::ShinobiInfiltrator, 0),
            ([4982, 4983, 4984], SetBonus::CrystalAssassin, 0),
            ([372, 374, 375], SetBonus::Cobalt, 0),
            ([1205, 1208, 1209], SetBonus::Palladium, 0),
            ([377, 379, 380], SetBonus::Mythril, 0),
            ([1210, 1213, 1214], SetBonus::Orichalcum, 0),
            ([401, 403, 404], SetBonus::Adamantite, 0),
            ([1215, 1218, 1219], SetBonus::Titanium, 0),
            ([559, 551, 552], SetBonus::Hallowed, 0),
            ([4896, 4900, 4901], SetBonus::AncientHallowed, 0),
            ([1001, 1004, 1005], SetBonus::Chlorophyte, 0),
            ([1316, 1317, 1318], SetBonus::Turtle, 0),
            ([2199, 2201, 2202], SetBonus::Beetle, 0),
            ([1546, 1549, 1550], SetBonus::Shroomite, 0),
            ([1503, 1504, 1505], SetBonus::Spectre, 0),
            ([1832, 1833, 1834], SetBonus::Spooky, 0),
            ([1159, 1160, 1161], SetBonus::Tiki, 0),
            ([2763, 2764, 2765], SetBonus::SolarFlare, 0),
            ([2757, 2758, 2759], SetBonus::Vortex, 0),
            ([2760, 2761, 2762], SetBonus::Nebula, 0),
            ([3381, 3382, 3383], SetBonus::Stardust, 0),
        ];
        assert!(sets.len() >= 66);

        for &([h, b, l], expected_set, expected_bonus_def) in sets {
            let mut inv = Inventory::new();
            inv.armor[0] = if h > 0 {
                Item::new(ItemId(h), 1)
            } else {
                Item::EMPTY
            };
            inv.armor[1] = if b > 0 {
                Item::new(ItemId(b), 1)
            } else {
                Item::EMPTY
            };
            inv.armor[2] = if l > 0 {
                Item::new(ItemId(l), 1)
            } else {
                Item::EMPTY
            };
            assert_eq!(
                inv.canonical_set_bonus(),
                Some((expected_set, expected_bonus_def)),
                "Failed canonical set bonus for {:?}",
                expected_set
            );
            assert!(
                inv.total_defense() > 0,
                "Expected positive defense for {:?}",
                expected_set
            );
        }

        // Spot-check distinctive stats of new sets
        let mut inv = Inventory::new();
        inv.armor = [
            Item::new(ItemId(3266), 1),
            Item::new(ItemId(3267), 1),
            Item::new(ItemId(3268), 1),
        ]; // Obsidian Outlaw
        let obs = inv.calculate_equipment_modifiers();
        assert_eq!(obs.max_minions_bonus, 1);
        assert!((obs.summon_damage_mult - 1.31).abs() < 1e-4);
        assert!((obs.whip_range_mult - 1.30).abs() < 1e-4);
        assert!((obs.whip_speed_mult - 1.15).abs() < 1e-4);

        inv.armor = [
            Item::new(ItemId(3871), 1),
            Item::new(ItemId(3872), 1),
            Item::new(ItemId(3873), 1),
        ]; // Valhalla Knight
        let val = inv.calculate_equipment_modifiers();
        assert_eq!(val.max_sentries_bonus, 2);
        assert_eq!(val.life_regen_bonus, 8);
        assert_eq!(inv.total_defense(), 68);

        inv.armor = [
            Item::new(ItemId(4982), 1),
            Item::new(ItemId(4983), 1),
            Item::new(ItemId(4984), 1),
        ]; // Crystal Assassin
        let cry = inv.calculate_equipment_modifiers();
        assert!(cry.dash_ability);
        assert!((cry.all_damage_mult - 1.15).abs() < 1e-4);
        assert!((cry.all_crit_bonus - 15.0).abs() < 1e-4);

        inv.armor = [
            Item::new(ItemId(684), 1),
            Item::new(ItemId(685), 1),
            Item::new(ItemId(686), 1),
        ]; // Frost
        let frost = inv.calculate_equipment_modifiers();
        assert!(frost.frostburn_attacks);
        assert!((frost.melee_damage_mult - 1.26).abs() < 1e-4);
        assert!((frost.ranged_damage_mult - 1.26).abs() < 1e-4);

        inv.armor = [
            Item::new(ItemId(3187), 1),
            Item::new(ItemId(3188), 1),
            Item::new(ItemId(3189), 1),
        ]; // Gladiator
        assert!(inv.calculate_equipment_modifiers().knockback_immunity);

        inv.armor = [
            Item::new(ItemId(3776), 1),
            Item::new(ItemId(3777), 1),
            Item::new(ItemId(3778), 1),
        ]; // Forbidden
        let forb = inv.calculate_equipment_modifiers();
        assert!(forb.forbidden_storm);
        assert_eq!(forb.max_mana_bonus, 80);
        assert_eq!(forb.max_minions_bonus, 2);

        inv.armor = [
            Item::new(ItemId(2367), 1),
            Item::new(ItemId(2368), 1),
            Item::new(ItemId(2369), 1),
        ]; // Angler
        assert_eq!(inv.calculate_equipment_modifiers().fishing_power_bonus, 15);

        inv.armor = [
            Item::new(ItemId(88), 1),
            Item::new(ItemId(410), 1),
            Item::new(ItemId(411), 1),
        ]; // Mining
        let mining = inv.calculate_equipment_modifiers();
        assert!(mining.emits_light);
        assert!((mining.mining_speed_mult - 0.70).abs() < 1e-4);
    }

    #[test]
    fn info_accessories_scan_inventory_void_vault_and_accessories() {
        let mut inv = Inventory::new();
        assert_eq!(inv.info_accessories().enabled_count(), 0);

        // GPS in inventory + Fish Finder in Void Vault + Goblin Tech in accessory slot
        inv.slots[12] = Item::new(ItemId(395), 1); // GPS
        inv.void_vault[3] = Item::new(ItemId(3036), 1); // Fish Finder
        inv.accessories[0] = Item::new(ItemId(3121), 1); // Goblin Tech
        let partial = inv.info_accessories();
        assert!(partial.watch && partial.depth_meter && partial.compass);
        assert!(partial.weather_radio && partial.sextant && partial.fishermans_pocket_guide);
        assert!(partial.metal_detector && partial.stopwatch && partial.dps_meter);
        assert!(!partial.radar && !partial.tally_counter && !partial.lifeform_analyzer);
        assert_eq!(partial.enabled_count(), 9);

        // Add R.E.K. 3000 -> all 12 enabled
        inv.slots[20] = Item::new(ItemId(3122), 1);
        assert!(inv.info_accessories().all_enabled());

        // Single Cell Phone (3124) or Shellphone (5358) in Void Vault enables all 12
        for phone_id in [3123, 3124, 5358, 5359, 5360, 5361] {
            let mut inv2 = Inventory::new();
            inv2.void_vault[0] = Item::new(ItemId(phone_id), 1);
            let flags = inv2.info_accessories();
            assert!(
                flags.all_enabled(),
                "Info item {phone_id} must enable all 12 info flags"
            );
            assert_eq!(flags.enabled_count(), 12);
        }
    }

    #[test]
    fn major_accessories_grant_defense_and_combat_mobility_modifiers() {
        let mut inv = Inventory::new();
        inv.accessories[0] = Item::new(ItemId(5000), 1); // Terraspark Boots
        inv.accessories[1] = Item::new(ItemId(5331), 1); // Bundle of Horseshoe Balloons
        inv.accessories[2] = Item::new(ItemId(1613), 1); // Ankh Shield (+4 def)
        inv.accessories[3] = Item::new(ItemId(3110), 1); // Celestial Shell (+4 def)
        inv.accessories[4] = Item::new(ItemId(1343), 1); // Fire Gauntlet

        let mods = inv.calculate_equipment_modifiers();
        assert!(mods.sprint_boots && mods.rocket_flight && mods.water_walking);
        assert_eq!(mods.lava_immunity_ticks, 420);
        assert_eq!(mods.extra_jumps, 3);
        assert!(mods.jump_height_boost && mods.fall_damage_immunity);
        assert!(mods.knockback_immunity && mods.debuff_immunity_ankh && mods.fire_block_immunity);
        assert!(mods.auto_swing && mods.fire_attacks);
        assert_eq!(mods.defense_bonus, 8); // 4 Ankh Shield + 4 Celestial Shell
        assert_eq!(inv.total_defense(), 8);
        assert!((mods.melee_damage_mult - 1.12).abs() < 1e-4);
        assert!((mods.melee_speed_mult - 1.22).abs() < 1e-4); // 10% Shell + 12% Fire Gauntlet

        let mut inv2 = Inventory::new();
        inv2.accessories[0] = Item::new(ItemId(3998), 1); // Hero Shield (+10 def)
        inv2.accessories[1] = Item::new(ItemId(3224), 1); // Worm Scarf (17% DR)
        inv2.accessories[2] = Item::new(ItemId(984), 1); // Master Ninja Gear
        inv2.accessories[3] = Item::new(ItemId(4989), 1); // Soaring Insignia
        inv2.accessories[4] = Item::new(ItemId(5126), 1); // Hand of Creation
        let mods2 = inv2.calculate_equipment_modifiers();
        assert_eq!(inv2.total_defense(), 10);
        assert!((mods2.damage_reduction - 0.17).abs() < 1e-4);
        assert!(mods2.dash_ability && mods2.infinite_flight);
        assert!((mods2.dodge_chance - 0.10).abs() < 1e-4);
        assert_eq!(mods2.tile_reach_bonus, 3);

        let mut inv3 = Inventory::new();
        inv3.accessories[0] = Item::new(ItemId(4005), 1); // Recon Scope
        inv3.accessories[1] = Item::new(ItemId(1864), 1); // Papyrus Scarab
        inv3.accessories[2] = Item::new(ItemId(3337), 1); // Shiny Stone
        inv3.accessories[3] = Item::new(ItemId(3090), 1); // Royal Gel
        inv3.accessories[4] = Item::new(ItemId(3333), 1); // Hive Pack
        let mods3 = inv3.calculate_equipment_modifiers();
        assert!((mods3.ranged_damage_mult - 1.10).abs() < 1e-4);
        assert!((mods3.ranged_crit_bonus - 10.0).abs() < 1e-4);
        assert_eq!(mods3.max_minions_bonus, 1);
        assert!((mods3.summon_damage_mult - 1.15).abs() < 1e-4);
        assert!(mods3.shiny_stone_regen && mods3.royal_gel_slime_friendly && mods3.hive_pack_bees);

        let mut inv4 = Inventory::new();
        inv4.accessories[0] = Item::new(ItemId(3991), 1); // Arcane Flower
        inv4.accessories[1] = Item::new(ItemId(1861), 1); // Arctic Diving Gear
        inv4.accessories[2] = Item::new(ItemId(5064), 1); // Lavaproof Tackle Bag
        inv4.accessories[3] = Item::new(ItemId(193), 1); // Obsidian Skull (+1 def, not double-counted)
        let mods4 = inv4.calculate_equipment_modifiers();
        assert!(mods4.auto_mana && mods4.arctic_diving && mods4.emits_light);
        assert_eq!(mods4.fishing_power_bonus, 10);
        assert_eq!(inv4.total_defense(), 1);
    }
}
