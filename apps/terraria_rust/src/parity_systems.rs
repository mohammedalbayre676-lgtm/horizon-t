//! Terraria 1.4.5.0 parity systems wired into [`EngineState`].
//!
//! Integrates:
//! - Quick Buff (`B`), Quick Mana (`J`), Quick Heal (`H`) with floating combat text
//! - Equipment Loadouts (`F1`–`F3`), Life Fruit (`400 -> 500 HP`), and Shimmer permanent upgrades
//! - Smart Cursor (`Ctrl`), Block Swap fallback, and Auto-Doors
//! - Summoner Staves, Whips, Minion AI stepping, and Endgame Sword Beams
//! - Underwater Breath / Drowning and Lava Charm / Obsidian Skin hazards
//! - Periodic World Simulation (Falling Sand, Shimmer transmutation/decrafting, Biome Spread, Hardmode Jungle Growth)
//! - Bestiary 50-kill Enemy Banners, Floating Combat Text, Dust/Gore Particles, and Announcements
//! - Expanded Biome/Boss `MusicTrack` selection and read-only retail `Content\Sounds` discovery

use super::*;
use terraria_asset_loader::prelude::AssetManager;
use terraria_audio::prelude::MusicTrack;
use terraria_combat::prelude::{calculate_knockback, CombatSolver, GameDifficulty};
use terraria_core::constants::TILE_SIZE;
use terraria_core::coords::{TilePos, WorldPos};
use terraria_core::ids::{EntityId, ItemId, NpcId, ProjectileId, TileId, WallId};
use terraria_core::types::LiquidType;
use terraria_crafting::recipe::{
    Recipe, HONEY_STATION_TILE, LAVA_STATION_TILE, WATER_STATION_TILE,
};
use terraria_crafting::shimmer::{ShimmerProgress, ShimmerTransmuter};
use terraria_entities::ammo::{
    find_matching_ammo_slot, ResolvedAmmo, AMMO_ALE, AMMO_ARROW, AMMO_BULLET, AMMO_CANDY_CORN,
    AMMO_COIN, AMMO_DART, AMMO_FALLEN_STAR, AMMO_FLARE, AMMO_GEL, AMMO_JACK_O_LANTERN, AMMO_NAIL,
    AMMO_ROCKET, AMMO_SAND, AMMO_SNOWBALL, AMMO_SOLUTION, AMMO_STAKE, AMMO_STYNGER_BOLT,
};
use terraria_entities::prelude::{
    hit_golf_ball, lookup_catalog_npc, release_critter_item, step_golf_ball, try_catch_critter,
    ActiveInvasionKind, BugNetKind, CatchError, GolfBallState, GolfClubKind, GolfScoreTracker,
    GolfSurface, InvasionEventManager, MinionKind, Npc, OldOnesArmyTier, PetInteractionResult,
    Projectile, TownPetKind, TownPetRoster, WhipTag, NPC_CATALOG,
};
use terraria_items::item_use_catalog::{
    classify_item_action, resolve_item_use_profile, ItemActionKind,
};
use terraria_items::prelude::{lookup_catalog_item, Inventory, Item, ItemRegistry};
use terraria_net::terraria_protocol::{
    decode_server_chat_module, TerrariaPacket, TileSectionBlock, NET_MODULE_TEXT,
};
use terraria_net::terraria_session::{
    SessionError, TerrariaCompatClient, TerrariaCompatServer, TerrariaCompatServerConfig,
};
use terraria_player::buffs::{is_catalog_light_pet_buff, BuffKind, Debuff};
use terraria_player::mount_catalog::TERRARIA_MOUNT_CATALOG_LEN;
use terraria_renderer::particles::{Particle, ParticleKind};
use terraria_renderer::prelude::{
    hit_test_achievements_panel, hit_test_bestiary, hit_test_guide_lookup, hit_test_journey_powers,
    AchievementsPanelAction, AchievementsPanelLayout, AchievementsPanelView, BestiaryAction,
    BestiaryBrowserEntry, BestiaryBrowserView, BestiaryFilter, BestiaryLayout, BossHealthBarView,
    EmoteKind, EnvironmentShaderContext, GuideLookupAction, GuideLookupEntry, GuideLookupLayout,
    GuideLookupView, InfoHudReadout, InvasionBannerView, JourneyPowerAction, JourneyPowersLayout,
    LunarPillarMonolith, MapEntityPin, MapOverlayPins, MapPinKind, MapPylonPin, ResearchResult,
    ScreenEffectState, WeatherVisualState,
};
use terraria_world::biome::{is_underworld, BiomeType};
use terraria_world::fishing::{calculate_fishing_power, FishingLiquid, FishingPowerInputs};
use terraria_world::interaction::{
    break_multi_tile_object, cut_tiles_in_rect, get_tile_hardness, place_multi_tile_object,
    try_block_swap, update_auto_doors,
};
use terraria_world::map_colors::{tile_map_rgb, wall_map_rgb};
use terraria_world::prelude::{TerrariaLuckState, TileEntityStore, WeatherAndEventsState};
use terraria_world::pylons::{can_teleport_between, PylonBiome, PylonKind};
use terraria_world::sandbox_mechanics::{
    extractinate_item, harvest_herb, is_herb_blooming, roll_pot_loot, scan_nearby_station_buffs,
    HerbKind, PotLootResult, StationAuraScan,
};
use terraria_world::simulation::{
    step_biome_spread, step_falling_blocks, step_jungle_hardmode_growth,
};
use terraria_world::smart_cursor::{find_smart_cursor_target, SmartCursorTool};
use terraria_world::tile_flags_catalog::tile_flag_is_cut;
use terraria_world::tile_object_catalog::{
    lookup_tile_object, tile_min_pickaxe_power, tile_object_footprint,
};
use terraria_world::wiring::conveyor_belt_velocity;

/// Default Smart Cursor reach radius in tiles.
pub const SMART_CURSOR_REACH_TILES: i32 = 5;

/// Enumerates candidate read-only retail Terraria `Content` root directories
/// (Desktop reference copy first, then standard Windows Steam library locations).
fn retail_content_candidates() -> Vec<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(user_profile) = std::env::var("USERPROFILE") {
        if !user_profile.trim().is_empty() {
            candidates.push(std::path::PathBuf::from(format!(
                r"{}\Desktop\Terraria\Content",
                user_profile
            )));
        }
    }
    candidates.push(std::path::PathBuf::from(
        r"C:\Program Files (x86)\Steam\steamapps\common\Terraria\Content",
    ));
    candidates.push(std::path::PathBuf::from(
        r"C:\Program Files\Steam\steamapps\common\Terraria\Content",
    ));
    if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
        if !pf86.trim().is_empty() {
            let p = std::path::PathBuf::from(format!(
                r"{}\Steam\steamapps\common\Terraria\Content",
                pf86
            ));
            if !candidates.contains(&p) {
                candidates.push(p);
            }
        }
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        if !pf.trim().is_empty() {
            let p = std::path::PathBuf::from(format!(
                r"{}\Steam\steamapps\common\Terraria\Content",
                pf
            ));
            if !candidates.contains(&p) {
                candidates.push(p);
            }
        }
    }
    candidates
}

/// Locates a read-only retail Terraria `Content\Sounds` directory (Desktop reference copy
/// first, then standard Windows Steam library locations).
///
/// Callers MUST skip this function entirely when `--standalone-assets` is active so standalone
/// mode performs zero external disk probes.
pub fn find_retail_sounds_dir() -> Option<std::path::PathBuf> {
    retail_content_candidates()
        .into_iter()
        .map(|root| root.join("Sounds"))
        .find(|path| path.is_dir())
}

/// Locates a read-only retail Terraria `Content\Wave Bank.xwb` file (Desktop reference copy
/// first, then standard Windows Steam library locations).
///
/// Callers MUST skip this function entirely when `--standalone-assets` is active so standalone
/// mode performs zero external disk probes.
pub fn find_retail_wave_bank_path() -> Option<std::path::PathBuf> {
    retail_content_candidates()
        .into_iter()
        .map(|root| root.join("Wave Bank.xwb"))
        .find(|path| path.is_file())
}

/// Resolves the [`SmartCursorTool`] mode for the currently held item.
pub fn resolve_smart_cursor_tool(
    item_id: ItemId,
    registry: &ItemRegistry,
) -> Option<SmartCursorTool> {
    if item_id == ItemId::NONE {
        return None;
    }
    // Check explicit starter / canonical IDs first so legacy starter slots resolve consistently
    match item_id.0 {
        1 | 3505 | 3509 | 3515 | 3521 => return Some(SmartCursorTool::Pickaxe),
        3506 => return Some(SmartCursorTool::Axe),
        8 | 5353 => return Some(SmartCursorTool::Torch),
        94 => return Some(SmartCursorTool::Platform),
        2 | 3 | 9 => return Some(SmartCursorTool::Block),
        _ => {}
    }

    let def = registry.get(item_id)?;
    if def.pickaxe_power > 0 {
        Some(SmartCursorTool::Pickaxe)
    } else if def.axe_power > 0 {
        Some(SmartCursorTool::Axe)
    } else if def.hammer_power > 0 {
        Some(SmartCursorTool::Hammer)
    } else if def.creates_tile == Some(TileId::TORCH) {
        Some(SmartCursorTool::Torch)
    } else if def.creates_tile == Some(TileId::PLATFORMS) {
        Some(SmartCursorTool::Platform)
    } else if def.creates_wall.is_some_and(|w| w.0 > 0) {
        Some(SmartCursorTool::Wall)
    } else if def.creates_tile.is_some() {
        Some(SmartCursorTool::Block)
    } else {
        None
    }
}

/// Returns a representative dust particle RGBA color for a mined or swapped tile.
pub const fn tile_dust_color(tile_id: u16) -> [u8; 4] {
    match tile_id {
        0 => [151, 107, 75, 255],                    // Dirt
        1 => [128, 128, 128, 255],                   // Stone
        2 => [60, 185, 65, 255],                     // Forest Grass
        4 => [255, 195, 70, 255],                    // Torch
        5 | 30 | 191 => [145, 98, 56, 255],          // Wood / Trees
        6 | 167 => [180, 155, 130, 255],             // Iron / Lead Ore
        7 | 166 => [205, 125, 75, 255],              // Copper / Tin Ore
        8 | 169 => [235, 200, 65, 255],              // Gold / Platinum Ore
        9 | 168 => [195, 205, 215, 255],             // Silver / Tungsten Ore
        22 | 23 | 25 | 112 => [125, 90, 175, 255],   // Corruption
        41 => [85, 115, 170, 255],                   // Blue Dungeon Brick
        43 => [90, 145, 105, 255],                   // Green Dungeon Brick
        44 => [165, 95, 145, 255],                   // Pink Dungeon Brick
        53 | 396..=401 => [225, 205, 130, 255],      // Sand / Sandstone
        56 => [85, 70, 120, 255],                    // Obsidian
        57 => [90, 82, 90, 255],                     // Ash
        58 => [230, 85, 45, 255],                    // Hellstone
        59 => [105, 80, 85, 255],                    // Mud
        60 => [80, 195, 55, 255],                    // Jungle Grass
        70..=72 => [70, 120, 255, 255],              // Glowing Mushroom
        107 | 221 => [70, 145, 235, 255],            // Cobalt / Palladium
        108 | 222 => [75, 200, 165, 255],            // Mythril / Orichalcum
        109 | 116 | 117 => [185, 115, 235, 255],     // Hallow
        111 | 223 => [215, 65, 105, 255],            // Adamantite / Titanium
        147 | 161 => [205, 235, 250, 255],           // Snow / Ice
        199 | 203 | 204 | 234 => [195, 55, 65, 255], // Crimson
        211 => [110, 225, 70, 255],                  // Chlorophyte
        659 => [195, 140, 255, 255],                 // Aetherium
        _ => [160, 140, 120, 255],
    }
}

/// Returns a representative hit/death gore color for an NPC.
pub const fn npc_gore_color(npc_type: NpcId) -> [u8; 4] {
    match npc_type.0 {
        1 => [65, 195, 95, 230],                        // Green/Blue Slime splash
        50 | 535 => [60, 150, 245, 230],                // King Slime / Spiked Slime
        657 | 658 => [225, 115, 245, 230],              // Queen Slime / Crystal Slime
        21 | 31 | 35 | 36 | 68 => [225, 220, 200, 255], // Skeletons
        125..=131 | 134..=136 | 139 => [185, 195, 210, 255], // Mech bosses
        396..=400 => [95, 230, 205, 255],               // Moon Lord
        636 => [255, 200, 255, 255],                    // Empress of Light
        _ => [210, 35, 35, 255],                        // Standard crimson gore
    }
}

/// Maps an enemy [`NpcId`] to its authentic Terraria 1.4.5.0 Enemy Banner [`ItemId`].
pub const fn banner_item_for_npc(npc_type: NpcId) -> ItemId {
    match npc_type.0 {
        1 => ItemId(1683),   // Blue/Green Slime Banner
        3 => ItemId(1699),   // Zombie Banner
        2 => ItemId(1633),   // Demon Eye Banner
        6 => ItemId(1637),   // Eater of Souls Banner
        21 => ItemId(1682),  // Skeleton Banner
        24 => ItemId(1642),  // Fire Imp Banner
        26 => ItemId(1649),  // Goblin Peon Banner
        27 => ItemId(1650),  // Goblin Thief Banner
        28 => ItemId(1651),  // Goblin Warrior Banner
        29 => ItemId(1648),  // Goblin Sorcerer Banner
        31 => ItemId(1615),  // Angry Bones Banner
        42 => ItemId(1656),  // Hornet Banner
        48 => ItemId(1652),  // Harpy Banner
        49 => ItemId(1618),  // Cave Bat Banner
        59 => ItemId(1662),  // Lava Slime Banner
        60 => ItemId(1654),  // Hellbat Banner
        62 => ItemId(1632),  // Demon Banner
        85 => ItemId(1666),  // Mimic Banner
        87 => ItemId(1698),  // Wyvern Banner
        111 => ItemId(1647), // Goblin Archer Banner
        173 => ItemId(1630), // Crimera Banner
        181 => ItemId(1640), // Face Monster Banner
        _ => ItemId(1683),   // Fallback Enemy Banner
    }
}

/// Returns the display name for a one-time Shimmer / Torch God permanent upgrade item.
pub const fn shimmer_upgrade_name(item_id: ItemId) -> Option<&'static str> {
    match item_id.0 {
        5337 => Some("Vital Crystal"),
        5338 => Some("Aegis Fruit"),
        5339 => Some("Arcane Crystal"),
        5340 => Some("Galaxy Pearl"),
        5341 => Some("Gummy Worm"),
        5342 => Some("Ambrosia"),
        5326 => Some("Artisan Loaf"),
        5043 => Some("Torch God's Favor"),
        _ => None,
    }
}

/// Returns `(base_damage, knockback, base_use_time)` for Endgame projectile-firing swords.
pub const fn endgame_sword_beam_stats(item_id: ItemId) -> Option<(i32, f32, u32)> {
    match item_id.0 {
        757 => Some((85, 6.5, 14)),   // Terra Blade
        3063 => Some((200, 6.5, 14)), // Meowmere
        3065 => Some((170, 6.5, 16)), // Star Wrath
        4956 => Some((190, 6.5, 12)), // Zenith
        _ => None,
    }
}

/// Returns `(base_damage, knockback, base_reach_px, use_time_ticks)` for Terraria Whips.
pub const fn whip_weapon_stats(item_id: ItemId) -> Option<(i32, f32, f32, u32)> {
    match item_id.0 {
        4672 => Some((14, 1.0, 160.0, 24)),  // Leather Whip
        5688 => Some((18, 1.5, 175.0, 24)),  // Slime Whip
        4913 => Some((18, 1.5, 190.0, 22)),  // Snapthorn
        4912 => Some((27, 2.0, 210.0, 22)),  // Spinal Tap
        4911 => Some((37, 2.0, 220.0, 24)),  // Firecracker
        4677 => Some((45, 2.0, 230.0, 22)),  // Cool Whip
        4678 => Some((55, 2.5, 250.0, 20)),  // Durendal
        4679 => Some((165, 6.0, 290.0, 28)), // Morning Star
        4680 => Some((100, 3.0, 280.0, 18)), // Dark Harvest
        4914 => Some((180, 4.0, 310.0, 20)), // Kaleidoscope
        _ => None,
    }
}

/// Resolves a canonical Terraria 1.4.5.0 Golf Club `ItemId` to its [`GolfClubKind`].
pub const fn golf_club_for_item(item_id: ItemId) -> Option<GolfClubKind> {
    match item_id.0 {
        4094 | 4590 | 4594 | 4598 => Some(GolfClubKind::Driver),
        4039 | 4587 | 4591 | 4595 => Some(GolfClubKind::Iron),
        4093 | 4589 | 4593 | 4597 => Some(GolfClubKind::Wedge),
        4092 | 4588 | 4592 | 4596 => Some(GolfClubKind::Putter),
        _ => None,
    }
}

/// Formats authentic Terraria 1.4.5.0 12-hour clock time from `(is_daytime, game_time)`.
///
/// Daytime (`0..54000` ticks) runs from `4:30 AM` to `7:30 PM`; nighttime (`0..32400` ticks)
/// runs from `7:30 PM` to `4:30 AM` (60 ticks = 1 in-game minute).
pub fn format_terraria_clock(is_daytime: bool, game_time: f64) -> String {
    let base_minutes = if is_daytime {
        4 * 60 + 30
    } else {
        19 * 60 + 30
    };
    let elapsed_minutes = if game_time.is_finite() {
        (game_time.max(0.0) / 60.0).floor() as i32
    } else {
        0
    };
    let total_minutes = (base_minutes + elapsed_minutes).rem_euclid(24 * 60);
    let hour24 = total_minutes / 60;
    let minute = total_minutes % 60;
    let suffix = if hour24 < 12 { "AM" } else { "PM" };
    let hour12 = match hour24 % 12 {
        0 => 12,
        h => h,
    };
    format!("{hour12}:{minute:02} {suffix}")
}

/// Canonical 8 lunar phase names for the Terraria Sextant readout (`moon_phase % 8`).
pub const MOON_PHASE_NAMES: [&str; 8] = [
    "Full Moon",
    "Waning Gibbous",
    "Third Quarter",
    "Waning Crescent",
    "New Moon",
    "Waxing Crescent",
    "First Quarter",
    "Waxing Gibbous",
];

/// Resolves the canonical Terraria 1.4.5.0 `MountID` (`0..=63`) for a mount summoning item.
pub fn mount_id_for_item(item_id: ItemId) -> Option<u16> {
    if item_id == ItemId::NONE {
        return None;
    }
    match item_id.0 {
        2343 => return Some(6),  // Minecart
        3353 => return Some(11), // Mechanical Cart
        3620 => return Some(13), // Wooden Minecart
        4785 => return Some(40), // Painted Horse Saddle
        4786 => return Some(41), // Majestic Horse Saddle
        4787 => return Some(42), // Dark Horse Saddle
        4792 => return Some(44), // The Black Spot (Pirate Ship)
        4793 => return Some(45), // Hexxed Branch (Spooky Wood)
        4794 => return Some(46), // Toy Tank (Santank)
        4795 => return Some(47), // Goat Skull (Wall of Flesh Goat)
        4796 => return Some(48), // Dark Mage's Tome (Dark Mage Book)
        _ => {}
    }
    let id_u16 = u16::try_from(item_id.0).ok()?;
    let row = lookup_catalog_item(id_u16)?;
    let mount_id = u16::try_from(row.mount_type).ok()?;
    (mount_id < TERRARIA_MOUNT_CATALOG_LEN as u16).then_some(mount_id)
}

/// Applies combat damage to an [`Npc`], routing Empress of Light (`NpcId(636)`) through
/// [`Npc::record_empress_damage`] so 100%-daytime Terraprisma eligibility is tracked accurately.
pub fn apply_damage_to_npc(npc: &mut Npc, dmg: i32, kb: Vec2, is_daytime: bool) -> bool {
    if npc.npc_type.0 == 636 {
        let _ = npc.record_empress_damage(dmg, is_daytime);
        npc.hp <= 0
    } else {
        npc.take_damage(dmg, kb)
    }
}

/// Formats the crafting station requirement string for a [`Recipe`] inside the Guide lookup panel.
pub fn recipe_station_name(recipe: &Recipe) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(tile) = recipe.required_tile {
        let label = match tile {
            t if t == WATER_STATION_TILE => "Water".to_string(),
            t if t == HONEY_STATION_TILE => "Honey".to_string(),
            t if t == LAVA_STATION_TILE => "Lava".to_string(),
            TileId(16) => "Iron/Lead Anvil".to_string(),
            TileId(17) => "Furnace".to_string(),
            TileId(18) => "Work Bench".to_string(),
            TileId(13) => "Placed Bottle".to_string(),
            TileId(77) => "Hellforge".to_string(),
            TileId(86) => "Loom".to_string(),
            TileId(94) => "Keg".to_string(),
            TileId(96) => "Cooking Pot".to_string(),
            TileId(101) => "Bookcase".to_string(),
            TileId(106) => "Sawmill".to_string(),
            TileId(114) => "Tinkerer's Workshop".to_string(),
            TileId(125) => "Crystal Ball".to_string(),
            TileId(133) => "Adamantite/Titanium Forge".to_string(),
            TileId(134) => "Mythril/Orichalcum Anvil".to_string(),
            TileId(219) => "Extractinator".to_string(),
            TileId(220) => "Solidifier".to_string(),
            TileId(228) => "Dye Vat".to_string(),
            TileId(243) => "Imbuing Station".to_string(),
            TileId(283) => "Heavy Work Bench".to_string(),
            TileId(300) => "Bone Welder".to_string(),
            TileId(301) => "Flesh Cloning Vat".to_string(),
            TileId(302) => "Glass Kiln".to_string(),
            TileId(303) => "Lihzahrd Furnace".to_string(),
            TileId(304) => "Living Loom".to_string(),
            TileId(305) => "Sky Mill".to_string(),
            TileId(306) => "Ice Machine".to_string(),
            TileId(307) => "Steampunk Boiler".to_string(),
            TileId(308) => "Honey Dispenser".to_string(),
            TileId(355) => "Alchemy Table".to_string(),
            TileId(412) => "Ancient Manipulator".to_string(),
            TileId(26) => "Demon/Crimson Altar".to_string(),
            other => terraria_world::full_tile_catalog::lookup_catalog_tile(other.0)
                .map(|row| row.name.to_string())
                .unwrap_or_else(|| format!("Station #{}", other.0)),
        };
        parts.push(label);
    }
    if recipe.require_water && recipe.required_tile != Some(WATER_STATION_TILE) {
        parts.push("Water".to_string());
    }
    if recipe.require_lava && recipe.required_tile != Some(LAVA_STATION_TILE) {
        parts.push("Lava".to_string());
    }
    if recipe.require_honey && recipe.required_tile != Some(HONEY_STATION_TILE) {
        parts.push("Honey".to_string());
    }
    if recipe.require_ecto_mist {
        parts.push("Ecto Mist".to_string());
    }
    if parts.is_empty() {
        "By Hand".to_string()
    } else {
        parts.join(" + ")
    }
}

/// Returns `true` when `npc_id` belongs to a Terraria world invasion, moon, eclipse, or weather event.
pub const fn is_event_catalog_npc(npc_id: i16) -> bool {
    matches!(
        npc_id,
        26..=29
            | 111
            | 158
            | 159
            | 162
            | 166
            | 212..=216
            | 251..=253
            | 305..=330
            | 338..=352
            | 381..=395
            | 399
            | 422
            | 460..=469
            | 471
            | 477..=479
            | 491
            | 492
            | 493
            | 507
            | 517
            | 520
            | 551..=578
            | 618..=623
    )
}

const fn catalog_npc_biome_summary(
    npc_id: i16,
    is_boss: bool,
    is_town_npc: bool,
    is_event: bool,
) -> &'static str {
    if is_town_npc {
        return "Town / Housing";
    }
    if is_event {
        return match npc_id {
            26..=29 | 111 | 471 => "Goblin Army",
            212..=216 | 252 | 491 | 492 => "Pirate Invasion",
            158 | 159 | 162 | 166 | 251 | 253 | 460..=469 | 477..=479 => "Solar Eclipse",
            305..=330 => "Pumpkin Moon",
            338..=352 => "Frost Moon",
            381..=395 | 399 | 520 => "Martian Madness",
            551..=578 => "Old One's Army",
            422 | 493 | 507 | 517 => "Lunar Events",
            _ => "Blood Moon / Event",
        };
    }
    if is_boss {
        return match npc_id {
            4 | 50 => "Surface",
            13..=15 => "Corruption",
            266 => "Crimson",
            222 | 262 | 263 => "Underground Jungle",
            245 => "Jungle Temple",
            35 | 439 => "Dungeon",
            113 => "Underworld",
            370 => "Ocean",
            636 | 657 => "The Hallow",
            668 => "Snow / Blizzard",
            396..=398 => "Celestial Endgame",
            _ => "Boss Arena",
        };
    }
    match npc_id {
        24 | 59 | 60 | 62 | 66 => "The Underworld",
        31 | 32 | 34 | 68 => "Dungeon",
        42 | 43 | 56 | 210 | 211 => "Jungle",
        48 | 87 => "Space",
        6 | 7..=9 | 94 => "Corruption",
        173 | 181 | 182 => "Crimson",
        75 | 84 | 86 => "The Hallow",
        147 | 150 | 161 | 185 => "Snow / Ice",
        61 | 69 | 508..=515 => "Desert",
        _ => "Surface / Underground",
    }
}

impl EngineState {
    /// Resets all parity runtime systems when loading or generating a new world.
    pub(crate) fn reset_parity_systems(&mut self) {
        self.combat_text.clear();
        self.announcements.clear();
        self.particles.clear();
        self.particles_render_buf.clear();
        self.summons = terraria_entities::prelude::SummonManager::new();
        self.pylons = terraria_world::prelude::PylonNetwork::new();
        self.bestiary = terraria_world::prelude::BestiaryTracker::new();
        self.invasion_events = InvasionEventManager::new();
        self.smart_cursor_enabled = false;
        self.smart_cursor_target = None;
        self.sim_tick_counter = 0;
        self.lazy_asset_cooldown = 0;
        self.screen_effect_time = 0.0;
        self.guide_lookup_open = false;
        self.guide_lookup_material = None;
        self.guide_lookup_scroll = 0;
        self.bestiary_open = false;
        self.bestiary_filter = BestiaryFilter::All;
        self.bestiary_scroll = 0;
        self.bestiary_selected = None;
        self.bestiary_search_query.clear();
        self.show_journey_powers = false;
        self.show_achievements = false;
        self.show_emote_wheel = false;
        self.active_emote = None;
        self.active_emote_ticks = 0;
        self.weather_events = WeatherAndEventsState::new();
        self.luck_state = TerrariaLuckState::default();
        self.tile_entity_store = TileEntityStore::new();
        self.town_pets = TownPetRoster::new();
        self.golf_tracker = GolfScoreTracker::new();
        self.active_golf_ball = None;
        self.golf_ball_tee_pos = None;
        self.last_killed_npc = None;
        self.recent_dps_damage.clear();
        self.entities.player_luck = 0.0;
    }

    /// Refreshes the scratch particle slice buffer from [`ParticleSystem::active_particles`]
    /// without per-frame heap reallocations.
    pub fn refresh_particle_render_cache(&mut self) {
        self.particles_render_buf.clear();
        self.particles_render_buf
            .extend(self.particles.active_particles().copied());
    }

    /// Returns a slice of active particles from the last [`Self::refresh_particle_render_cache`] call.
    #[inline]
    pub fn active_particles_slice(&self) -> &[Particle] {
        &self.particles_render_buf
    }

    /// Switches between Terraria's 3 equipment loadouts (`F1` = 0, `F2` = 1, `F3` = 2).
    pub fn switch_equipment_loadout(&mut self, index: usize) -> bool {
        if !self.player.inventory.switch_loadout(index) {
            return false;
        }
        self.audio.play(SoundId::MenuTick);
        let label = format!("Loadout {}", index + 1);
        self.combat_text
            .spawn_status(self.player.center(), label.clone(), None);
        self.announcements
            .push_event(format!("Switched to {label}"));
        true
    }

    /// Executes Quick Heal (`H`), playing SFX and emitting green heal floating combat text.
    pub fn handle_quick_heal(&mut self) -> i32 {
        let Some((_item_id, healed)) = self.player.quick_heal_detailed() else {
            return 0;
        };
        if healed > 0 {
            self.audio.play(SoundId::PotionDrink);
            self.combat_text.spawn_heal(self.player.center(), healed);
        }
        healed
    }

    /// Executes Quick Mana (`J`), playing SFX and emitting blue mana floating combat text.
    pub fn handle_quick_mana(&mut self) -> i32 {
        let Some((_item_id, restored)) = self.player.quick_mana() else {
            return 0;
        };
        if restored > 0 {
            self.audio.play(SoundId::ManaRestore);
            self.combat_text.spawn_mana(self.player.center(), restored);
        }
        restored
    }

    /// Executes Quick Buff (`B`), drinking all unapplied buff potions in inventory/Void Vault.
    pub fn handle_quick_buff(&mut self) -> usize {
        let applied = self.player.quick_buff();
        if !applied.is_empty() {
            self.audio.play(SoundId::PotionDrink);
            let label = if applied.len() == 1 {
                applied[0].name().to_string()
            } else {
                format!("+{} Buffs", applied.len())
            };
            self.combat_text
                .spawn_status(self.player.center(), label, Some([120, 235, 255, 255]));
            self.particles.emit_liquid_splash(
                self.player.center(),
                ParticleKind::ShimmerSparkle,
                6,
            );
        }
        applied.len()
    }

    /// Attempts to consume a Life Fruit (`ItemId(1291)`) to raise max HP from `400` toward `500`.
    pub fn try_use_life_fruit(&mut self) -> bool {
        if !self.player.inventory.has_item(ItemId(1291), 1) {
            return false;
        }
        if !self.player.consume_life_fruit() {
            return false;
        }
        self.player.inventory.consume_item(ItemId(1291), 1);
        self.audio.play(SoundId::ManaRestore);
        self.combat_text.spawn_heal(self.player.center(), 5);
        self.particles
            .emit_liquid_splash(self.player.center(), ParticleKind::HoneyDrop, 8);
        self.unlock_achievement("GET_A_LIFE");
        if self.player.max_hp >= 500 {
            self.announcements
                .push_event("Your maximum life has reached 500!");
            if self.player.max_mana >= 200 {
                self.unlock_achievement("TOPPED_OFF");
            }
        }
        tracing::info!("Used Life Fruit! Max HP is now {}", self.player.max_hp);
        true
    }

    /// Attempts to consume a one-time Shimmer / Torch God permanent upgrade (`5337..=5342, 5326, 5043`).
    pub fn try_use_shimmer_upgrade(&mut self, item_id: ItemId) -> bool {
        let Some(name) = shimmer_upgrade_name(item_id) else {
            return false;
        };
        if !self.player.inventory.has_item(item_id, 1) {
            return false;
        }
        if !self.player.consume_shimmer_upgrade(item_id) {
            return false;
        }
        self.player.inventory.consume_item(item_id, 1);
        self.audio.play(SoundId::ManaRestore);
        self.combat_text
            .spawn_status(self.player.center(), name, Some([225, 160, 255, 255]));
        self.particles
            .emit_liquid_splash(self.player.center(), ParticleKind::ShimmerSparkle, 12);
        self.announcements
            .push_event(format!("Permanently gained {name}!"));
        tracing::info!("Consumed permanent upgrade: {} (ID {})", name, item_id.0);
        true
    }

    /// Computes the highest pickaxe power carried anywhere in the player's inventory slots
    /// (used for Terraria 1.4+ Block Swap).
    pub fn best_inventory_pickaxe_power(&self) -> i32 {
        let mut best = 0i32;
        for slot in &self.player.inventory.slots {
            if slot.is_empty() {
                continue;
            }
            let power = match slot.id.0 {
                3505 | 3509 => 35,
                1 => 40,
                3515 => 45,
                3521 => 55,
                _ => self
                    .item_registry
                    .get(slot.id)
                    .map_or(0, |def| def.pickaxe_power),
            };
            if power > best {
                best = power;
            }
        }
        best
    }

    /// Updates [`EngineState::smart_cursor_target`] when Smart Cursor (`Ctrl`) is enabled.
    pub fn update_smart_cursor_target(&mut self, cursor_world: WorldPos) {
        if !self.smart_cursor_enabled || !self.player.can_use_items() {
            self.smart_cursor_target = None;
            return;
        }
        let active_id = self.player.inventory.active_item().id;
        let Some(tool) = resolve_smart_cursor_tool(active_id, &self.item_registry) else {
            self.smart_cursor_target = None;
            return;
        };
        let player_center = WorldPos(self.player.center());
        self.smart_cursor_target = find_smart_cursor_target(
            &self.world,
            &self.tile_registry,
            player_center,
            cursor_world,
            SMART_CURSOR_REACH_TILES,
            tool,
        );
    }

    /// Attempts Terraria 1.4+ Block Swap at `pos` when normal placement fails on an occupied block.
    pub fn try_block_swap_at(
        &mut self,
        pos: TilePos,
        active_item_id: ItemId,
        new_tile_id: TileId,
        tick_number: u64,
    ) -> bool {
        let old_tile_id = self
            .world
            .get_tile(pos)
            .filter(|t| t.is_active())
            .map(|t| t.tile_id)
            .unwrap_or(0);
        let best_pick = self.best_inventory_pickaxe_power();
        match try_block_swap(
            &self.world,
            &self.tile_registry,
            pos,
            new_tile_id,
            best_pick,
        ) {
            Ok(dropped_item_opt) => {
                self.player.inventory.consume_item(active_item_id, 1);
                self.liquid_sim.wake_neighbors(pos);
                let tile_world = WorldPos::new(
                    (pos.x as f32 + 0.5) * TILE_SIZE,
                    (pos.y as f32 + 0.5) * TILE_SIZE,
                );
                self.audio
                    .play_spatial(SoundId::Dig, tile_world, self.player.body.position);
                self.particles
                    .emit_tile_break(tile_world.0, tile_dust_color(old_tile_id), 6);
                if let Some(drop_id) = dropped_item_opt {
                    let drop_pos = WorldPos::new(
                        pos.x as f32 * TILE_SIZE + 2.0,
                        pos.y as f32 * TILE_SIZE + 2.0,
                    );
                    let rand_vx = ((tick_number % 5) as f32 - 2.0) * 0.35;
                    self.entities.spawn_dropped_item(
                        Item::new(drop_id, 1),
                        drop_pos,
                        Vec2::new(rand_vx, -2.2),
                    );
                }
                tracing::info!(
                    "Block-swapped tile {:?} with tile ID {}",
                    pos,
                    new_tile_id.0
                );
                true
            }
            Err(_) => false,
        }
    }

    /// Automatically opens closed unlockable doors in front of a walking player and closes
    /// open doors once walked past.
    pub fn step_auto_doors(&mut self) {
        if self.player.hp <= 0 {
            return;
        }
        let events = update_auto_doors(
            &self.world,
            WorldPos(self.player.center()),
            self.player.body.velocity.x,
            self.temple_door_unlocked,
        );
        if events.is_empty() {
            return;
        }
        for ev in &events {
            self.liquid_sim.wake_neighbors(ev.origin);
            let door_world = WorldPos::new(
                (ev.origin.x as f32 + 0.5) * TILE_SIZE,
                (ev.origin.y as f32 + 1.5) * TILE_SIZE,
            );
            self.audio.play_spatial(
                SoundId::MechanicalToggle,
                door_world,
                self.player.body.position,
            );
        }
        self.light_propagator.compute_lighting(
            &self.world,
            &self.tile_registry,
            &mut self.light_map,
        );
    }

    /// Attempts to summon a minion from a Summon Staff (`1309, 4281, 2364, 2365, 2535, 3531, 3474`).
    pub fn try_use_summon_staff(&mut self, item_id: ItemId, cursor_world: WorldPos) -> bool {
        let Some(kind) = MinionKind::from_item_id(item_id) else {
            return false;
        };
        if !self.player.consume_mana(10) {
            return false;
        }
        let max_cap = self.player.max_minions().max(1) as u32;
        self.summons.set_max_minions(max_cap);
        let player_center = self.player.center();
        let delta = cursor_world.0 - player_center;
        let clamped_spawn = if delta.length() > 320.0 {
            WorldPos(player_center + delta.normalize_or_zero() * 320.0)
        } else {
            cursor_world
        };
        if self.summons.summon(kind, clamped_spawn).is_none() {
            return false;
        }
        self.player.item_animation_ticks = 20;
        self.audio.play(SoundId::MagicShoot);
        self.particles
            .emit_liquid_splash(clamped_spawn.0, ParticleKind::ShimmerSparkle, 8);
        self.combat_text
            .spawn_status(clamped_spawn.0, kind.name(), Some([165, 220, 255, 255]));
        tracing::info!("Summoned {} minion at {:?}", kind.name(), clamped_spawn);
        true
    }

    /// Executes a Terraria Whip lash (`4672, 4913, 4678, 4679, 4680`, etc.), applying summon
    /// tag damage/crit bonuses and locking all active minions onto the struck enemy.
    pub fn try_use_whip(
        &mut self,
        item_id: ItemId,
        cursor_world: WorldPos,
        mode: u8,
    ) -> Option<u32> {
        let (base_dmg, knockback, base_reach, use_time) = whip_weapon_stats(item_id)?;
        let _tag_template = WhipTag::from_whip_item(item_id)?;

        let player_center = self.player.center();
        let aim_dir = multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
        self.player.direction = multiplayer_combat::aim_direction(aim_dir);
        let equip = self.player.equipment_stat_modifiers_with_difficulty(mode);
        let reach = base_reach * equip.whip_range_mult.max(1.0);
        let summon_mult = self.player.summon_damage_multiplier_with_difficulty(mode);
        let scaled_dmg = ((base_dmg as f32) * summon_mult).round().max(1.0) as i32;

        let mut hit_records: Vec<(EntityId, NpcId, Vec2, i32, bool)> = Vec::new();
        for npc in &mut self.entities.npcs {
            if !npc.active || npc.friendly || npc.hp <= 0 || npc.invulnerable_ticks > 0 {
                continue;
            }
            let npc_center = npc.body.center();
            let to_npc = npc_center - player_center;
            let along = to_npc.dot(aim_dir);
            if along < -16.0 || along > reach {
                continue;
            }
            let perp = (to_npc - aim_dir * along).length();
            let hit_half_width = 36.0 + npc.body.size.max_element() * 0.5;
            if perp <= hit_half_width {
                let dmg = CombatSolver::calculate_damage(
                    scaled_dmg,
                    npc.defense,
                    GameDifficulty::Classic,
                    false,
                );
                let kb =
                    calculate_knockback(knockback, npc.knockback_resist, self.player.direction);
                let killed = apply_damage_to_npc(npc, dmg, kb, self.is_daytime);
                hit_records.push((npc.id, npc.npc_type, npc_center, dmg, killed));
            }
        }

        for (npc_id, npc_type, hit_pos, dmg, killed) in hit_records {
            self.summons.apply_whip_strike(npc_id, item_id);
            self.record_hit_feedback(hit_pos, dmg, false, aim_dir, npc_type, killed);
        }

        self.player.item_animation_ticks = use_time;
        self.audio.play(SoundId::ItemSwing);
        let tip_pos = player_center + aim_dir * (reach * 0.75);
        self.particles
            .emit_liquid_splash(tip_pos, ParticleKind::MagicGlint, 5);
        Some(use_time)
    }

    /// Fires Endgame Sword Beams (`757` Terra Blade, `3063` Meowmere, `3065` Star Wrath, `4956` Zenith).
    pub fn try_fire_endgame_sword_beam(
        &mut self,
        item_id: ItemId,
        cursor_world: WorldPos,
        mode: u8,
    ) -> Option<u32> {
        let (base_dmg, knockback, base_use_time) = endgame_sword_beam_stats(item_id)?;
        let player_center = self.player.center();
        let aim_dir = multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
        self.player.direction = multiplayer_combat::aim_direction(aim_dir);
        let dmg = ((base_dmg as f32) * self.player.melee_damage_multiplier_with_difficulty(mode))
            .round()
            .max(1.0) as i32;

        match item_id.0 {
            757 => {
                // Terra Blade -> Terra Beam (Projectile 132)
                let id = self.entities.next_entity_id();
                let proj = Projectile::new_terra_beam(
                    id,
                    EntityId(0),
                    WorldPos(player_center),
                    aim_dir,
                    dmg,
                    knockback,
                );
                self.entities.projectiles.push(proj);
                self.particles
                    .emit_torch_ember(player_center + aim_dir * 16.0, [95, 255, 130, 255]);
            }
            3063 => {
                // Meowmere -> Bouncing Cat Projectile (Projectile 502)
                let id = self.entities.next_entity_id();
                let proj = Projectile::new_meowmere_cat(
                    id,
                    EntityId(0),
                    WorldPos(player_center),
                    aim_dir * 12.5,
                    dmg,
                    knockback,
                );
                self.entities.projectiles.push(proj);
                self.particles.emit_liquid_splash(
                    player_center + aim_dir * 16.0,
                    ParticleKind::ShimmerSparkle,
                    4,
                );
            }
            3065 => {
                // Star Wrath -> 3 falling sky stars targeting cursor (Projectile 503)
                for offset_x in [-24.0_f32, 0.0, 24.0] {
                    let id = self.entities.next_entity_id();
                    let target = cursor_world.0 + Vec2::new(offset_x, 0.0);
                    let proj =
                        Projectile::new_star_wrath_star(id, EntityId(0), target, dmg, knockback);
                    self.entities.projectiles.push(proj);
                }
            }
            4956 => {
                // Zenith -> 3 sweeping blades passing through tiles with infinite pierce (Projectile 933)
                for arc in [-1.1_f32, 0.35, 1.15] {
                    let id = self.entities.next_entity_id();
                    let proj = Projectile::new_zenith_blade(
                        id,
                        EntityId(0),
                        WorldPos(player_center),
                        cursor_world.0,
                        dmg,
                        knockback,
                        arc,
                    );
                    self.entities.projectiles.push(proj);
                }
            }
            _ => return None,
        }

        self.melee_swing_item = Some(item_id);
        let anim_time =
            PlayerController::effective_melee_animation_time(&self.player, base_use_time);
        let use_time = PlayerController::effective_melee_use_time(&self.player, base_use_time);
        self.player.item_animation_ticks = anim_time;
        self.audio.play(SoundId::ItemSwing);
        Some(use_time)
    }

    /// Steps all active Summoner Minions and emits combat text, particles, and hit/kill SFX.
    pub fn step_summons(&mut self, mode: u8) {
        if self.summons.minions.is_empty() && self.summons.whip_tags.is_empty() {
            return;
        }
        let max_cap = self.player.max_minions().max(1) as u32;
        self.summons.set_max_minions(max_cap);
        let summon_mult = self.player.summon_damage_multiplier_with_difficulty(mode);
        let hits = self.summons.step_minions(
            self.player.body.position,
            &mut self.entities.npcs,
            summon_mult,
            mode,
        );
        for hit in hits {
            let npc_type = self
                .entities
                .npcs
                .iter()
                .find(|n| n.id == hit.target_npc)
                .map_or(NpcId(1), |n| n.npc_type);
            self.record_hit_feedback(
                hit.hit_pos.0,
                hit.damage_dealt,
                hit.is_crit,
                Vec2::new(0.0, -1.0),
                npc_type,
                hit.killed,
            );
        }
    }

    /// Steps underwater breath, drowning, Lava Charm immunity, and Lava contact hazards.
    ///
    /// Note: Timed buffs (`PlayerState::tick_buffs`) are already stepped exactly once per 60 Hz
    /// tick inside `PlayerController::update_with_context` -> `PlayerState::tick_debuffs`.
    pub fn step_breath_and_lava_hazards(&mut self) {
        if self.journey_powers.god_mode {
            return;
        }
        let result = self.player.update_breath_in_world(&self.world);
        if result.drowning_damage > 0 {
            self.combat_text
                .spawn_player_hurt(self.player.center(), result.drowning_damage);
            self.particles.emit_liquid_splash(
                self.player.head_position(),
                ParticleKind::WaterSplash,
                4,
            );
            self.audio.play(SoundId::PlayerHit);
        }
        if result.lava_damage > 0 {
            self.combat_text
                .spawn_player_hurt(self.player.center(), result.lava_damage);
            self.particles
                .emit_liquid_splash(self.player.center(), ParticleKind::LavaSpark, 8);
            self.audio.play(SoundId::PlayerHit);
            tracing::warn!(
                damage = result.lava_damage,
                hp = self.player.hp,
                "Player took lava damage"
            );
        }
    }

    /// Runs periodic Terraria world simulation passes:
    /// - Falling Sand / Silt / Slush (every 4 ticks)
    /// - Shimmer liquid dropped-item transmutation & decrafting (every 15 ticks)
    /// - Biome Spread & Hardmode Underground Jungle Growth (every 60 ticks)
    pub fn step_world_parity_simulation(&mut self, tick_number: u64) {
        self.sim_tick_counter = self.sim_tick_counter.wrapping_add(1);

        // 1. Falling gravity blocks every 4 ticks in active region around player
        if self.sim_tick_counter.is_multiple_of(4) {
            let p_tile = self.player.body.position.to_tile_pos();
            let region_min = TilePos::new(p_tile.x - 64, p_tile.y - 48);
            let region_max = TilePos::new(p_tile.x + 64, p_tile.y + 48);
            let moved = step_falling_blocks(&self.world, region_min, region_max);
            for (idx, (from_pos, to_pos, tile_id)) in moved.iter().enumerate() {
                self.liquid_sim.wake_neighbors(*from_pos);
                self.liquid_sim.wake_neighbors(*to_pos);
                if idx < 6 {
                    let pos = Vec2::new(
                        (to_pos.x as f32 + 0.5) * TILE_SIZE,
                        (to_pos.y as f32 + 0.5) * TILE_SIZE,
                    );
                    self.particles
                        .emit_tile_break(pos, tile_dust_color(*tile_id), 2);
                }
            }
        }

        // 2. Shimmer liquid dropped-item transmutation & decrafting every 15 ticks
        if self.sim_tick_counter.is_multiple_of(15) {
            self.step_shimmer_transmutations();
        }

        // 3. Biome spread & Hardmode Jungle growth every 60 ticks
        if self.sim_tick_counter.is_multiple_of(60) {
            let surface_y = if self.world_header.surface_layer > 0.0 {
                self.world_header.surface_layer as i32
            } else {
                (self.world.height_tiles as i32 / 3).max(10)
            };
            let rock_y = if self.world_header.rock_layer > 0.0 {
                self.world_header.rock_layer as i32
            } else {
                (self.world.height_tiles as i32 / 2).max(surface_y + 10)
            };
            let seed = terraria_items::loot::mix_seed(
                tick_number ^ self.sim_tick_counter ^ (self.world_header.world_id as u64),
            );
            if !self.journey_powers.disable_infection_spread {
                let _ = step_biome_spread(
                    &self.world,
                    surface_y,
                    self.world_header.hard_mode,
                    self.world_header.downed_plant_boss,
                    false,
                    seed,
                    24,
                );
            }
            if self.world_header.hard_mode {
                let downed_all_mechs = self.world_header.downed_mech_boss_1
                    && self.world_header.downed_mech_boss_2
                    && self.world_header.downed_mech_boss_3;
                let _ = step_jungle_hardmode_growth(
                    &self.world,
                    rock_y,
                    true,
                    self.world_header.downed_mech_boss_any,
                    downed_all_mechs,
                    seed,
                    16,
                );
            }
        }
    }

    /// Transmutes or decrafts any dropped items currently submerged in Shimmer (`LiquidType::Shimmer`).
    pub fn step_shimmer_transmutations(&mut self) -> usize {
        let progress = ShimmerProgress {
            hardmode: self.world_header.hard_mode,
            downed_skeletron: self.world_header.downed_boss_3,
            downed_mech_boss_any: self.world_header.downed_mech_boss_any,
            downed_plantera: self.world_header.downed_plant_boss,
            downed_golem: self.world_header.downed_golem_boss,
            downed_moon_lord: self.world_header.downed_moonlord,
        };

        let mut spawned: Vec<(Item, WorldPos, Vec2)> = Vec::new();
        let mut transmuted_count = 0usize;

        for dropped in &mut self.entities.items {
            if !dropped.active || dropped.item.is_empty() {
                continue;
            }
            let center = dropped.body.center();
            let center_tile = WorldPos(center).to_tile_pos();
            let feet_tile = WorldPos::new(
                center.x,
                dropped.body.position.y() + dropped.body.size.y - 1.0,
            )
            .to_tile_pos();
            let in_shimmer = [center_tile, feet_tile].into_iter().any(|tpos| {
                self.world.get_tile(tpos).is_some_and(|t| {
                    t.liquid_type == LiquidType::Shimmer as u8 && t.liquid_amount >= 32
                })
            });
            if !in_shimmer {
                continue;
            }

            if let Some(outputs) =
                ShimmerTransmuter::transmute(dropped.item, progress, &self.crafting_registry)
            {
                dropped.active = false;
                dropped.item.stack = 0;
                transmuted_count += 1;

                // Eject transmuted outputs upward out of the Shimmer pool with sparkles
                let eject_pos = WorldPos::new(center.x, (center.y - 20.0).max(4.0));
                let out_len = outputs.len().max(1);
                for (idx, out_item) in outputs.into_iter().enumerate() {
                    let spread = (idx as f32 - (out_len as f32 - 1.0) * 0.5) * 0.7;
                    spawned.push((out_item, eject_pos, Vec2::new(spread, -4.2)));
                }
                self.particles
                    .emit_liquid_splash(center, ParticleKind::ShimmerSparkle, 12);
                self.audio.play_spatial(
                    SoundId::ManaRestore,
                    WorldPos(center),
                    self.player.body.position,
                );
            }
        }

        if transmuted_count > 0 {
            self.entities.items.retain(|d| d.active && d.item.stack > 0);
            for (item, pos, vel) in spawned {
                self.entities.spawn_dropped_item(item, pos, vel);
            }
            self.unlock_achievement("A_SHIMMER_IN_THE_DARK");
        }
        transmuted_count
    }

    /// Observes hostile NPC deaths right before entity cleanup, recording Bestiary kills,
    /// awarding 50-kill Enemy Banners, advancing Invasion/Moon/DD2 events, unlocking milestone
    /// achievements, emitting death/boss particles, and posting announcements.
    pub fn record_parity_npc_deaths(&mut self) {
        let mut banner_awards: Vec<(ItemId, String, u32)> = Vec::new();
        let mut boss_defeats: Vec<(String, Vec2, NpcId)> = Vec::new();
        let mut killed_types: Vec<NpcId> = Vec::new();

        for npc in &self.entities.npcs {
            if npc.hp > 0
                || npc.friendly
                || npc.town_npc
                || npc.loot_generated
                || npc.despawned_without_loot
            {
                continue;
            }
            killed_types.push(npc.npc_type);
            self.last_killed_npc = Some(npc.npc_type);
            let res = self.bestiary.record_kill(npc.npc_type);
            if res.banner_awarded {
                banner_awards.push((
                    banner_item_for_npc(npc.npc_type),
                    npc.name.clone(),
                    res.total_kills,
                ));
            }
            if npc.boss {
                boss_defeats.push((npc.name.clone(), npc.body.center(), npc.npc_type));
            } else {
                self.particles.emit_hit_gore(
                    npc.body.center(),
                    Vec2::new(0.0, -1.0),
                    npc_gore_color(npc.npc_type),
                    10,
                );
            }
        }

        let mode = match self.world_header.game_mode {
            1 => 1,
            2 => 2,
            _ => 0,
        };
        let seed_base = self.sim_tick_counter ^ (self.world_header.world_id as u64);
        let active_mech_count = self
            .entities
            .npcs
            .iter()
            .filter(|n| n.active && matches!(n.npc_type.0, 125 | 126 | 127 | 134))
            .count();

        for (idx, npc_type) in killed_types.iter().copied().enumerate() {
            let was_pirate = self.invasion_events.pirate.active;
            let was_martian = self.invasion_events.martian_madness.active;
            let was_dd2 = self.invasion_events.old_ones_army.active;
            let ev_out = self.invasion_events.on_enemy_killed(
                npc_type,
                mode,
                terraria_items::loot::mix_seed(seed_base ^ (idx as u64) ^ (npc_type.0 as u64)),
            );
            for msg in ev_out.status_messages {
                self.announcements.push_event(msg.clone());
                self.entities.status(msg);
            }
            for item in ev_out.dropped_items {
                let wanted = item.stack;
                let leftover_stack =
                    if let Some(leftover) = self.player.inventory.add_item(item, 9999) {
                        let rem = leftover.stack;
                        self.entities.spawn_dropped_item(
                            leftover,
                            self.player.body.position,
                            Vec2::new(0.0, -2.5),
                        );
                        rem
                    } else {
                        0
                    };
                let gained = wanted.saturating_sub(leftover_stack);
                if gained > 0 {
                    self.spawn_item_pickup_text(item.id, gained as u32);
                }
            }
            if was_pirate && !self.invasion_events.pirate.active {
                self.unlock_achievement("WALK_THE_PLANK");
            }
            if was_martian && !self.invasion_events.martian_madness.active {
                self.unlock_achievement("TIN_FOIL_HATTER");
            }
            if was_dd2 && ev_out.event_completed {
                self.unlock_achievement("HERO_OF_ETHERIA");
            }
            if self.invasion_events.pumpkin_moon.active
                && self.invasion_events.pumpkin_moon.wave >= 15
            {
                self.unlock_achievement("BALEFUL_HARVEST");
            }
            if self.invasion_events.frost_moon.active && self.invasion_events.frost_moon.wave >= 15
            {
                self.unlock_achievement("ICE_SCREAM");
            }

            match npc_type.0 {
                4 => {
                    self.unlock_achievement("EYE_ON_YOU");
                }
                13 => {
                    self.unlock_achievement("WORM_FODDER");
                }
                266 => {
                    self.unlock_achievement("MASTERMIND");
                }
                50 => {
                    self.unlock_achievement("SLIPPERY_SHINOBI");
                }
                222 => {
                    self.unlock_achievement("STING_OPERATION");
                }
                35 => {
                    self.unlock_achievement("BONED");
                }
                113 => {
                    self.unlock_achievement("STILL_HUNGRY");
                    self.unlock_achievement("ITS_HARD");
                }
                125 | 126 | 127 | 134 => {
                    if self.world_header.downed_mech_boss_1
                        && self.world_header.downed_mech_boss_2
                        && self.world_header.downed_mech_boss_3
                    {
                        self.unlock_achievement("BUCKETS_OF_BOLTS");
                    }
                    if active_mech_count >= 3 {
                        self.unlock_achievement("MECHA_MAYHEM");
                    }
                }
                262 | 263 => {
                    self.unlock_achievement("THE_GREAT_SOUTHERN_PLANTKILL");
                }
                245 => {
                    self.unlock_achievement("LIHZAHRDIAN_IDOL");
                }
                370 => {
                    self.unlock_achievement("FISH_OUT_OF_WATER");
                }
                439 => {
                    self.unlock_achievement("OBSESSIVE_DEVOTION");
                }
                398 => {
                    self.unlock_achievement("CHAMPION_OF_TERRARIA");
                }
                657 => {
                    self.unlock_achievement("JUST_DESSERTS");
                }
                636 => {
                    self.unlock_achievement("FAE_FLAYER");
                }
                668 => {
                    self.unlock_achievement("AN_EYE_FOR_AN_EYE");
                }
                _ => {}
            }
        }

        for (boss_name, center, npc_type) in boss_defeats {
            self.weather_events.on_boss_defeated();
            self.particles
                .emit_boss_explosion(center, npc_gore_color(npc_type), 28);
            self.announcements
                .push_boss(format!("{boss_name} has been defeated!"));
        }

        for (banner_id, npc_name, kill_count) in banner_awards {
            let banner_item = Item::new(banner_id, 1);
            if let Some(leftover) = self.player.inventory.add_item(banner_item, 9999) {
                self.entities.spawn_dropped_item(
                    leftover,
                    self.player.body.position,
                    Vec2::new(0.0, -2.5),
                );
            } else {
                self.spawn_item_pickup_text(banner_id, 1);
            }
            let msg = format!(
                "{} has defeated the {}th {}!",
                self.player.name, kill_count, npc_name
            );
            self.announcements.push_event(msg.clone());
            self.entities.status(msg);
            self.combat_text.spawn_status(
                self.player.center(),
                format!("{npc_name} Banner!"),
                Some([255, 230, 90, 255]),
            );
            self.audio.play(SoundId::Coins);
        }
    }

    /// Records player-dealt damage into the rolling 3-second DPS Meter window.
    pub fn record_player_dps_damage(&mut self, damage: i32) {
        if damage <= 0 {
            return;
        }
        let now = self.screen_effect_time;
        self.recent_dps_damage.push((now, damage));
        self.recent_dps_damage.retain(|&(t, _)| now - t <= 3.0);
    }

    /// Emits floating combat text, gore/splash particles, and hit/kill SFX for any player attack.
    pub fn record_hit_feedback(
        &mut self,
        pos: Vec2,
        damage: i32,
        is_crit: bool,
        hit_dir: Vec2,
        npc_type: NpcId,
        killed: bool,
    ) {
        self.record_player_dps_damage(damage);
        self.combat_text.spawn_damage(pos, damage, is_crit);
        self.particles.emit_hit_gore(
            pos,
            hit_dir,
            npc_gore_color(npc_type),
            if killed { 12 } else { 5 },
        );
        let hit_style = i16::try_from(npc_type.0)
            .map(terraria_entities::npc_behavior_catalog::npc_hit_sound_style)
            .unwrap_or(1);
        self.audio.play_sound_id_styled(3, u16::from(hit_style));
        if killed {
            let death_style = i16::try_from(npc_type.0)
                .map(terraria_entities::npc_behavior_catalog::npc_death_sound_style)
                .unwrap_or(1);
            self.audio.play_sound_id_styled(4, u16::from(death_style));
        }
    }

    /// Emits red player-hurt floating combat text and gore particles when the player takes damage.
    pub fn record_player_hurt_feedback(&mut self, damage: i32, knockback_dir_x: f32) {
        if damage <= 0 {
            return;
        }
        self.combat_text
            .spawn_player_hurt(self.player.center(), damage);
        self.particles.emit_hit_gore(
            self.player.center(),
            Vec2::new(knockback_dir_x, -0.6),
            [225, 35, 35, 255],
            6,
        );
    }

    /// Emits tile break/strike dust particles when mining.
    pub fn record_mine_particles(&mut self, pos: TilePos, tile_id: u16, broken: bool) {
        let world_center = Vec2::new(
            (pos.x as f32 + 0.5) * TILE_SIZE,
            (pos.y as f32 + 0.5) * TILE_SIZE,
        );
        self.particles.emit_tile_break(
            world_center,
            tile_dust_color(tile_id),
            if broken { 8 } else { 3 },
        );
    }

    /// Steps floating combat text, bottom-left announcements, and pooled world particles by 1 tick.
    pub fn tick_parity_visuals(&mut self) {
        self.combat_text.tick();
        self.announcements.tick();
        self.particles.tick();
    }

    /// Scans a compact neighborhood around `center` for Aether (Shimmer/Aetherium) or
    /// Glowing Mushroom biome tiles for music selection.
    fn detect_special_music_biome(&self, center: TilePos) -> Option<MusicTrack> {
        let w = self.world.width_tiles as i32;
        let h = self.world.height_tiles as i32;
        let min_x = (center.x - 24).max(0);
        let max_x = (center.x + 24).min(w - 1);
        let min_y = (center.y - 18).max(0);
        let max_y = (center.y + 18).min(h - 1);

        let mut shimmer_tiles = 0u32;
        let mut mushroom_tiles = 0u32;

        for cy in min_y / 32..=max_y / 32 {
            for cx in min_x / 32..=max_x / 32 {
                let Some(chunk_arc) = self
                    .world
                    .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                else {
                    continue;
                };
                let chunk = chunk_arc.read();
                for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                    for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                        let t = chunk.get_tile((x - cx * 32) as usize, (y - cy * 32) as usize);
                        if (t.liquid_type == LiquidType::Shimmer as u8 && t.liquid_amount > 0)
                            || (t.is_active() && t.tile_id == 659)
                        {
                            shimmer_tiles += 1;
                        }
                        if (t.is_active() && matches!(t.tile_id, 70..=72)) || t.wall_id == 80 {
                            mushroom_tiles += 1;
                        }
                    }
                }
            }
        }

        if shimmer_tiles >= 12 {
            Some(MusicTrack::Aether)
        } else if mushroom_tiles >= 40 {
            Some(MusicTrack::Mushroom)
        } else {
            None
        }
    }

    /// Selects the authentic Terraria 1.4.5.0 [`MusicTrack`] based on active bosses,
    /// events, depth layers, special zones (Aether, Mushroom, Space, Ocean), and biome.
    pub fn select_music_track(&self, in_game: bool) -> MusicTrack {
        if !in_game {
            return MusicTrack::Title;
        }

        // 1. Active Bosses (highest priority)
        let has_npc = |pred: fn(i32) -> bool| -> bool {
            self.entities
                .npcs
                .iter()
                .any(|n| n.active && n.hp > 0 && pred(n.npc_type.0))
        };

        if has_npc(|id| matches!(id, 396..=399)) {
            return MusicTrack::MoonLord;
        }
        if has_npc(|id| id == 636) {
            return MusicTrack::EmpressOfLight;
        }
        if has_npc(|id| id == 657) {
            return MusicTrack::QueenSlime;
        }
        if has_npc(|id| matches!(id, 262 | 263)) {
            return MusicTrack::Plantera;
        }
        if has_npc(|id| id == 668) {
            return MusicTrack::Deerclops;
        }
        if has_npc(|id| id == 222) {
            return MusicTrack::QueenBee;
        }
        if has_npc(|id| matches!(id, 422 | 493 | 507 | 517)) {
            return MusicTrack::LunarBoss;
        }
        if has_npc(|id| matches!(id, 245 | 439)) {
            return MusicTrack::Boss4;
        }
        if has_npc(|id| id == 134) {
            return MusicTrack::Boss3;
        }
        if has_npc(|id| matches!(id, 113 | 125 | 126 | 370)) {
            return MusicTrack::Boss2;
        }
        if has_npc(|id| matches!(id, 4 | 13 | 35 | 50 | 127 | 266)) {
            return MusicTrack::Boss1;
        }

        // 2. Active World Events
        if self.world_header.slime_rain_time > 0.0 {
            return MusicTrack::SlimeRain;
        }
        if self.world_header.invasion_type == 1 && self.world_header.invasion_size > 0 {
            return MusicTrack::GoblinInvasion;
        }
        if self.world_header.blood_moon && !self.is_daytime {
            return MusicTrack::Eerie;
        }

        // 3. Depth & Special Zones (Underworld, Aether, Mushroom, Dungeon, Space, Ocean)
        let p_tile = WorldPos(self.player.center()).to_tile_pos();
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        let is_underground = p_tile.y >= surface_layer;
        let space_cutoff =
            (surface_layer - 150).max(((self.world.height_tiles as f32) * 0.08) as i32);

        if self.current_biome == BiomeType::Underworld || is_underworld(&self.world, p_tile) {
            return MusicTrack::Underworld;
        }
        if let Some(special_track) = self.detect_special_music_biome(p_tile) {
            return special_track;
        }
        if self.current_biome == BiomeType::Dungeon {
            return MusicTrack::Dungeon;
        }
        if !is_underground && p_tile.y < space_cutoff {
            return if self.is_daytime {
                MusicTrack::SpaceDay
            } else {
                MusicTrack::Space
            };
        }
        if !is_underground && self.is_player_in_ocean() {
            return if self.is_daytime {
                MusicTrack::Ocean
            } else {
                MusicTrack::OceanNight
            };
        }

        // 4. Primary Biomes (Surface vs Underground)
        match self.current_biome {
            BiomeType::Corruption => {
                if is_underground {
                    MusicTrack::UndergroundCorruption
                } else {
                    MusicTrack::Corruption
                }
            }
            BiomeType::Crimson => {
                if is_underground {
                    MusicTrack::UndergroundCrimson
                } else {
                    MusicTrack::Crimson
                }
            }
            BiomeType::Hallow => {
                if is_underground {
                    MusicTrack::UndergroundHallow
                } else {
                    MusicTrack::TheHallow
                }
            }
            BiomeType::Jungle => {
                if is_underground {
                    MusicTrack::UndergroundJungle
                } else {
                    MusicTrack::Jungle
                }
            }
            BiomeType::Snow => {
                if is_underground {
                    MusicTrack::Ice
                } else {
                    MusicTrack::Snow
                }
            }
            BiomeType::Desert => {
                if is_underground {
                    MusicTrack::UndergroundDesert
                } else {
                    MusicTrack::Desert
                }
            }
            BiomeType::Dungeon => MusicTrack::Dungeon,
            BiomeType::Underworld => MusicTrack::Underworld,
            BiomeType::Forest => {
                if is_underground {
                    MusicTrack::Underground
                } else if !self.is_daytime {
                    MusicTrack::Night
                } else {
                    MusicTrack::OverworldDay
                }
            }
        }
    }

    // =========================================================================
    // Pillar 1: 64-Mount Quick Mount, 104-Track MusicID & Lazy Retail Assets
    // =========================================================================

    /// Attempts to toggle a mount directly from a hotbar / inventory mount item (`MountID 0..=63`).
    pub fn try_use_mount_item(&mut self, item_id: ItemId) -> bool {
        let Some(mount_id) = mount_id_for_item(item_id) else {
            return false;
        };
        if self.player.active_mount_id == Some(mount_id) {
            self.player.dismount();
            self.audio.play(SoundId::MenuTick);
            self.combat_text.spawn_status(
                self.player.center(),
                "Dismounted",
                Some([210, 220, 235, 255]),
            );
            return true;
        }
        let Some(row) = self.player.mount_by_id(mount_id) else {
            return false;
        };
        self.audio.play(SoundId::PlayerJump);
        self.particles
            .emit_liquid_splash(self.player.center(), ParticleKind::ShimmerSparkle, 5);
        self.combat_text
            .spawn_status(self.player.center(), row.name, Some([150, 235, 255, 255]));
        self.unlock_achievement("THE_CAVALRY");
        true
    }

    /// Executes Terraria Quick Mount (`R`): dismounts if currently mounted, otherwise searches
    /// equipped accessory slots, active hotbar slot, and inventory slots for any of the 64
    /// canonical Terraria 1.4.5.0 mounts (or nearby Minecart Track `TileId(314)`).
    pub fn try_quick_mount(&mut self) -> bool {
        if self.player.active_mount_id.is_some()
            || self.player.active_mount.is_some()
            || self.player.is_mounted()
        {
            self.player.dismount();
            self.audio.play(SoundId::MenuTick);
            self.combat_text.spawn_status(
                self.player.center(),
                "Dismounted",
                Some([210, 220, 235, 255]),
            );
            return true;
        }

        // 1. Check equipped accessory slots first
        let mut found_mount: Option<u16> = self
            .player
            .inventory
            .accessories
            .iter()
            .filter(|s| !s.is_empty())
            .find_map(|s| mount_id_for_item(s.id));

        // 2. Check active hotbar slot
        if found_mount.is_none() {
            let active = self.player.inventory.active_item();
            if !active.is_empty() {
                found_mount = mount_id_for_item(active.id);
            }
        }

        // 3. Scan main inventory slots (hotbar + backpack)
        if found_mount.is_none() {
            found_mount = self
                .player
                .inventory
                .slots
                .iter()
                .filter(|s| !s.is_empty())
                .find_map(|s| mount_id_for_item(s.id));
        }

        // 4. Fallback: mount Minecart (ID 6) when standing on a Minecart Track (Tile 314)
        if found_mount.is_none() {
            let tile_pos = WorldPos(self.player.body.center()).to_tile_pos();
            let on_track = (-1..=1).any(|dy| {
                self.world
                    .get_tile(TilePos::new(tile_pos.x, tile_pos.y + dy))
                    .is_some_and(|t| t.is_active() && t.tile_id == 314)
            });
            if on_track {
                found_mount = Some(6);
            }
        }

        let Some(mount_id) = found_mount else {
            return false;
        };
        let Some(row) = self.player.mount_by_id(mount_id) else {
            return false;
        };
        self.audio.play(SoundId::PlayerJump);
        self.particles
            .emit_liquid_splash(self.player.center(), ParticleKind::ShimmerSparkle, 5);
        self.combat_text
            .spawn_status(self.player.center(), row.name, Some([150, 235, 255, 255]));
        self.unlock_achievement("THE_CAVALRY");
        true
    }

    /// Selects the canonical Terraria 1.4.5.0 `MusicID` (`1..=104`) for the live in-game state
    /// (active bosses, invasions/moons/events, depth layers, Aether/Mushroom/Graveyard, and biomes).
    pub fn select_terraria_music_id(&self) -> u16 {
        let has_npc = |pred: fn(i32) -> bool| -> bool {
            self.entities
                .npcs
                .iter()
                .any(|n| n.active && n.hp > 0 && pred(n.npc_type.0))
        };

        // 1. Active Bosses (highest priority)
        if has_npc(|id| matches!(id, 396..=398)) {
            return 38; // Moon Lord
        }
        if has_npc(|id| id == 636) {
            return 57; // Empress of Light
        }
        if has_npc(|id| id == 370) {
            return 58; // Duke Fishron
        }
        if has_npc(|id| id == 657) {
            return 56; // Queen Slime
        }
        if has_npc(|id| matches!(id, 422 | 493 | 507 | 517)) {
            return 34; // Lunar Pillars
        }
        if has_npc(|id| matches!(id, 262 | 263)) {
            return 24; // Plantera
        }
        if has_npc(|id| id == 668) {
            return 90; // Deerclops
        }
        if has_npc(|id| matches!(id, 245 | 439)) {
            return 17; // Golem / Boss4
        }
        if has_npc(|id| id == 222) {
            return 25; // Queen Bee / Boss5
        }
        if has_npc(|id| matches!(id, 134 | 266)) {
            return 13; // Boss3 (Destroyer / Brain of Cthulhu)
        }
        if has_npc(|id| matches!(id, 113 | 125 | 126)) {
            return 12; // Boss2 (Wall of Flesh / Twins)
        }
        if has_npc(|id| matches!(id, 4 | 13 | 35 | 50 | 127)) {
            return 5; // Boss1
        }

        // 2. Active Invasion, Moon, Crossover, and Special Events
        if self.invasion_events.torch_god.active {
            return 100; // Torch God
        }
        if self.invasion_events.old_ones_army.active {
            return 41; // Old One's Army
        }
        if self.invasion_events.martian_madness.active {
            return 37; // Martian Madness
        }
        if self.invasion_events.frost_moon.active {
            return 32; // Frost Moon
        }
        if self.invasion_events.pumpkin_moon.active {
            return 30; // Pumpkin Moon
        }
        if self.invasion_events.pirate.active {
            return 35; // Pirate Invasion
        }
        if self.invasion_events.solar_eclipse.active && self.is_daytime {
            return 27; // Solar Eclipse
        }
        if self.world_header.slime_rain_time > 0.0 {
            return 48; // Slime Rain
        }
        if self.world_header.invasion_type == 1 && self.world_header.invasion_size > 0 {
            return 39; // Goblin Army
        }
        if self.world_header.blood_moon && !self.is_daytime {
            return 2; // Blood Moon / Eerie
        }

        // 3. Depth & Special Zones
        let p_tile = WorldPos(self.player.center()).to_tile_pos();
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        let is_underground = p_tile.y >= surface_layer;
        let space_cutoff =
            (surface_layer - 150).max(((self.world.height_tiles as f32) * 0.08) as i32);

        if self.current_biome == BiomeType::Underworld || is_underworld(&self.world, p_tile) {
            return 36; // Underworld
        }
        if let Some(special_track) = self.detect_special_music_biome(p_tile) {
            return match special_track {
                MusicTrack::Aether => 91,
                MusicTrack::Mushroom => 29,
                other => other.id() as u16,
            };
        }
        if self.scan_graveyard_strength() >= 0.5 {
            return 53; // Graveyard
        }
        if self.current_biome == BiomeType::Dungeon {
            return 23; // Dungeon
        }
        if !is_underground && p_tile.y < space_cutoff {
            return if self.is_daytime { 42 } else { 15 };
        }
        if !is_underground && self.is_player_in_ocean() {
            return if self.is_daytime { 22 } else { 43 };
        }

        // 4. Primary Biomes (Surface vs Underground)
        match self.current_biome {
            BiomeType::Jungle => {
                if is_underground {
                    54
                } else {
                    7
                }
            }
            BiomeType::Hallow => {
                if is_underground {
                    11
                } else {
                    9
                }
            }
            BiomeType::Corruption => {
                if is_underground {
                    10
                } else {
                    8
                }
            }
            BiomeType::Crimson => {
                if is_underground {
                    33
                } else {
                    16
                }
            }
            BiomeType::Snow => {
                if is_underground {
                    20
                } else {
                    14
                }
            }
            BiomeType::Desert => {
                if is_underground {
                    61
                } else {
                    21
                }
            }
            BiomeType::Dungeon => 23,
            BiomeType::Underworld => 36,
            BiomeType::Forest => {
                if is_underground {
                    4
                } else if !self.is_daytime {
                    3
                } else {
                    1
                }
            }
        }
    }

    /// Throttled dynamic lazy viewport asset loader for tiles, walls, items, equipment,
    /// buffs, NPCs, and projectiles.
    ///
    /// - In retail mode (`!asset_manager.is_standalone()`): lazily loads visible viewport tile/wall
    ///   XNBs, hotbar/armor/accessory items, equipped armor/wings/mount sheets, active NPCs,
    ///   projectiles, and active buffs.
    /// - In standalone mode (`asset_manager.is_standalone()`): performs **STRICTLY ZERO** external
    ///   disk probes and ensures any visible tile/wall ID not yet in `tile_to_atlas`/`wall_to_atlas`
    ///   receives a crisp exact-RGB sheet via [`AssetManager::ensure_standalone_tile_color`] and
    ///   [`AssetManager::ensure_standalone_wall_color`].
    ///
    /// Returns `true` when at least one new texture was packed into `asset_manager.atlas`
    /// and the renderer should call `upload_current_atlas()`.
    pub fn lazy_load_visible_retail_assets(&mut self, asset_manager: &mut AssetManager) -> bool {
        if self.lazy_asset_cooldown > 0 {
            self.lazy_asset_cooldown -= 1;
            return false;
        }
        self.lazy_asset_cooldown = 15;

        const MAX_LOADS_PER_PASS: usize = 32;
        let mut budget = MAX_LOADS_PER_PASS;

        let p_tile = self.player.body.position.to_tile_pos();
        let w = self.world.width_tiles as i32;
        let h = self.world.height_tiles as i32;
        let min_x = (p_tile.x - 45).clamp(0, w.saturating_sub(1));
        let max_x = (p_tile.x + 45).clamp(0, w.saturating_sub(1));
        let min_y = (p_tile.y - 30).clamp(0, h.saturating_sub(1));
        let max_y = (p_tile.y + 30).clamp(0, h.saturating_sub(1));

        let mut visible_tiles: Vec<u16> = Vec::new();
        let mut visible_walls: Vec<u16> = Vec::new();
        if w > 0 && h > 0 {
            for cy in (min_y / 32)..=(max_y / 32) {
                for cx in (min_x / 32)..=(max_x / 32) {
                    let Some(chunk_arc) = self
                        .world
                        .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                    else {
                        continue;
                    };
                    let chunk = chunk_arc.read();
                    let y0 = min_y.max(cy * 32);
                    let y1 = max_y.min(cy * 32 + 31);
                    let x0 = min_x.max(cx * 32);
                    let x1 = max_x.min(cx * 32 + 31);
                    for y in y0..=y1 {
                        let ly = (y - cy * 32) as usize;
                        for x in x0..=x1 {
                            let lx = (x - cx * 32) as usize;
                            let t = chunk.get_tile(lx, ly);
                            if t.is_active()
                                && asset_manager.get_tile_atlas_rect(t.tile_id).is_none()
                                && !visible_tiles.contains(&t.tile_id)
                            {
                                visible_tiles.push(t.tile_id);
                            }
                            if t.wall_id > 0
                                && asset_manager.get_wall_atlas_rect(t.wall_id).is_none()
                                && !visible_walls.contains(&t.wall_id)
                            {
                                visible_walls.push(t.wall_id);
                            }
                        }
                    }
                }
            }
        }

        if asset_manager.is_standalone() {
            // Strictly ZERO disk probes: synthesize exact MapHelper RGB tile & wall sheets only
            for tid in visible_tiles {
                if budget == 0 {
                    break;
                }
                let _ = asset_manager.ensure_standalone_tile_color(tid, tile_map_rgb(tid));
                budget -= 1;
            }
            for wid in visible_walls {
                if budget == 0 {
                    break;
                }
                let _ = asset_manager.ensure_standalone_wall_color(wid, wall_map_rgb(wid));
                budget -= 1;
            }
            return asset_manager.take_atlas_dirty();
        }

        // 1. Visible viewport tiles & walls
        for tid in visible_tiles {
            if budget == 0 {
                break;
            }
            let _ = asset_manager.ensure_tile_loaded(tid);
            budget -= 1;
        }
        for wid in visible_walls {
            if budget == 0 {
                break;
            }
            let _ = asset_manager.ensure_wall_loaded(wid);
            budget -= 1;
        }

        // 2. Hotbar items, armor, accessories, wings, mounts, and Guide Lookup material
        for slot in self
            .player
            .inventory
            .slots
            .iter()
            .take(10)
            .chain(self.player.inventory.armor.iter())
            .chain(self.player.inventory.accessories.iter())
        {
            if budget == 0 {
                break;
            }
            if !slot.is_empty() {
                if let Ok(item_u16) = u16::try_from(slot.id.0) {
                    if asset_manager.get_item_atlas_rect(item_u16).is_none() {
                        let _ = asset_manager.ensure_item_loaded(item_u16);
                        budget -= 1;
                    }
                }
            }
        }
        // Equipped armor sheets (Head / Body / Legs)
        for (slot_idx, armor_item) in self.player.inventory.armor.iter().enumerate() {
            if budget == 0 {
                break;
            }
            if armor_item.is_empty() {
                continue;
            }
            let Ok(item_u16) = u16::try_from(armor_item.id.0) else {
                continue;
            };
            let Some(row) = lookup_catalog_item(item_u16) else {
                continue;
            };
            match slot_idx {
                0 if row.head_slot >= 0 => {
                    let _ = asset_manager.ensure_armor_head_loaded(row.head_slot as u16);
                    budget -= 1;
                }
                1 if row.body_slot >= 0 => {
                    let _ = asset_manager.ensure_armor_body_loaded(row.body_slot as u16);
                    budget -= 1;
                }
                2 if row.leg_slot >= 0 => {
                    let _ = asset_manager.ensure_armor_legs_loaded(row.leg_slot as u16);
                    budget -= 1;
                }
                _ => {}
            }
        }
        // Equipped wings via catalog wing_slot
        for acc in &self.player.inventory.accessories {
            if budget == 0 {
                break;
            }
            if acc.is_empty() {
                continue;
            }
            if let Some(row) = u16::try_from(acc.id.0).ok().and_then(lookup_catalog_item) {
                if row.wing_slot >= 0 {
                    let _ = asset_manager.ensure_wings_loaded(row.wing_slot as u16);
                    budget -= 1;
                }
            }
        }
        // Active mount sheet
        if budget > 0 {
            if let Some(mount_id) = self.player.active_mount_id {
                let _ = asset_manager.ensure_mount_loaded(mount_id);
                budget -= 1;
            }
        }
        if budget > 0 {
            if let Some(mat_id) = self.guide_lookup_material {
                if mat_id != ItemId::NONE {
                    if let Ok(item_u16) = u16::try_from(mat_id.0) {
                        if asset_manager.get_item_atlas_rect(item_u16).is_none() {
                            let _ = asset_manager.ensure_item_loaded(item_u16);
                            budget -= 1;
                        }
                    }
                }
            }
        }

        // 3. Active buffs, debuffs, and catalog buffs
        for buff in &self.player.buffs {
            if budget == 0 {
                break;
            }
            let bid = buff.kind.buff_id();
            if asset_manager.get_buff_atlas_rect(bid).is_none() {
                let _ = asset_manager.ensure_buff_loaded(bid);
                budget -= 1;
            }
        }
        for debuff in &self.player.debuffs {
            if budget == 0 {
                break;
            }
            let bid = debuff.kind.icon_id();
            if asset_manager.get_buff_atlas_rect(bid).is_none() {
                let _ = asset_manager.ensure_buff_loaded(bid);
                budget -= 1;
            }
        }
        for &(bid, ticks) in &self.player.catalog_buffs {
            if budget == 0 {
                break;
            }
            if ticks > 0 && asset_manager.get_buff_atlas_rect(bid).is_none() {
                let _ = asset_manager.ensure_buff_loaded(bid);
                budget -= 1;
            }
        }

        // 4. Active NPC sprites
        for npc in &self.entities.npcs {
            if budget == 0 {
                break;
            }
            if !npc.active || npc.npc_type.0 <= 0 {
                continue;
            }
            let nid = npc.npc_type.0 as i16;
            if asset_manager.get_npc_atlas_rect(nid).is_none() {
                let _ = asset_manager.ensure_npc_loaded(nid);
                budget -= 1;
            }
        }

        // 5. Active projectile sprites
        for proj in &self.entities.projectiles {
            if budget == 0 {
                break;
            }
            if !proj.active {
                continue;
            }
            if let Ok(proj_u16) = u16::try_from(proj.proj_type.0) {
                if asset_manager.get_projectile_atlas_rect(proj_u16).is_none() {
                    let _ = asset_manager.ensure_projectile_loaded(proj_u16);
                    budget -= 1;
                }
            }
        }

        // 6. Pass 4 retail atmosphere & physics assets: Moon_{phase}, Background_{id}, Gore_{id}, Boss Head
        if budget > 0 {
            let phase = self.world_header.moon_phase.rem_euclid(8) as u8;
            let moon_key = format!("Moon_{phase}");
            if !asset_manager.atlas.entries.contains_key(&moon_key) {
                let _ = asset_manager.ensure_xnb_loaded(&moon_key);
                budget -= 1;
            }
        }
        if budget > 0 {
            if let Some(bg_id) = biome_background_id(self.current_biome) {
                if asset_manager.get_background_atlas_rect(bg_id).is_none() {
                    let _ = asset_manager.ensure_background_loaded(bg_id);
                    budget -= 1;
                }
            }
        }
        for gore in &self.entities.gores {
            if budget == 0 {
                break;
            }
            if gore.life_ticks == 0 {
                continue;
            }
            let gore_key = format!("Gore_{}", gore.gore_id);
            if !asset_manager.atlas.entries.contains_key(&gore_key) {
                let _ = asset_manager.ensure_gore_loaded(gore.gore_id);
                budget -= 1;
            }
        }
        if budget > 0 {
            if let Some(boss_bar) = self.build_boss_health_bar_view() {
                if let Some(head_id) = boss_bar.boss_head_id {
                    let head_key = format!("NPC_Head_Boss_{head_id}");
                    if !asset_manager.atlas.entries.contains_key(&head_key) {
                        let _ = asset_manager.ensure_xnb_loaded(&head_key);
                        budget -= 1;
                    }
                }
            }
        }
        // Pass 5: 4-stage mining crack overlay sheet (strictly after standalone early-return guard)
        if budget > 0 && !asset_manager.atlas.entries.contains_key("TileCracks") {
            let _ = asset_manager.ensure_xnb_loaded("TileCracks");
            budget -= 1;
        }
        let _ = budget;

        asset_manager.take_atlas_dirty()
    }

    // =========================================================================
    // Pillar 2: All 7 Remaining Events (Pirate, Eclipse, Moons, Martian, DD2, Torch God)
    // =========================================================================

    /// Attempts to activate an Invasion, Moon, Eclipse, or Old One's Army event from its
    /// canonical Terraria 1.4.5.0 summon item (`1315`, `2767`, `1844`, `1958`, `3828`).
    pub fn try_use_event_summon_item(&mut self, item_id: ItemId) -> bool {
        if !self.player.can_use_items() || !self.player.inventory.has_item(item_id, 1) {
            return false;
        }
        let announcement = match item_id.0 {
            1315 => "Pirates are approaching!",
            2767 => "A solar eclipse is happening!",
            1844 => "The Pumpkin Moon is rising...",
            1958 => "The Frost Moon is rising...",
            3828 => "The Old One's Army is approaching!",
            _ => return false,
        };
        let dd2_tier = if self.world_header.downed_golem_boss {
            OldOnesArmyTier::Tier3
        } else if self.world_header.downed_mech_boss_any {
            OldOnesArmyTier::Tier2
        } else {
            OldOnesArmyTier::Tier1
        };
        let players = 1 + self.remote_players.len();
        let started = self.invasion_events.try_use_summon_item(
            item_id,
            self.is_daytime,
            players,
            self.player.body.position,
            dd2_tier,
        );
        if !started {
            return false;
        }
        self.player.inventory.consume_item(item_id, 1);
        self.player.item_animation_ticks = 20;
        self.audio.play(SoundId::Roar);
        self.announcements.push_event(announcement);
        self.entities.status(announcement);
        true
    }

    /// Checks underground Torch God trigger conditions (`>= 101` placed `TileId::TORCH` nearby
    /// while below the surface layer and without Torch God's Favor) and starts the event if met.
    pub fn try_trigger_torch_god(&mut self) -> bool {
        if self.player.hp <= 0 || self.invasion_events.torch_god.active {
            return false;
        }
        let surface_layer = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        let p_tile = WorldPos(self.player.center()).to_tile_pos();
        let has_favor = self.player.permanent_upgrades.torch_gods_favor
            || self.player.inventory.has_item(ItemId(5043), 1);
        if self
            .invasion_events
            .torch_god
            .try_trigger(&self.world, p_tile, surface_layer, has_favor)
        {
            self.audio.play(SoundId::Roar);
            self.announcements
                .push_event("The Torch God's wrath has been awakened!");
            self.entities
                .status("The Torch God's wrath has been awakened!");
            true
        } else {
            false
        }
    }

    /// Advances Pillar 2 events (`InvasionEventManager`, Torch God, Martian Probe/Saucer,
    /// Flying Dutchman, day/night transitions), Pillar 4 per-tick timers (`screen_effect_time`,
    /// achievement toasts, active emotes), and Pass 3 systems (weather/wind/Lantern Night,
    /// 7-source Terraria Luck propagation into `EntityManager.player_luck`, conveyor belts,
    /// rolling 3s DPS window pruning, active golf ball physics, and `"Terraria315"` client polling).
    pub fn tick_parity_systems(&mut self, tick_number: u64) {
        self.screen_effect_time += FIXED_DELTA_TIME;
        let now = self.screen_effect_time;
        self.recent_dps_damage.retain(|&(t, _)| now - t <= 3.0);

        self.achievements.tick_toasts();
        if self.active_emote_ticks > 0 {
            self.active_emote_ticks -= 1;
            if self.active_emote_ticks == 0 {
                self.active_emote = None;
            }
        }

        // Pass 3: Dynamic Weather, Wind, Sandstorm, Blizzard, and Lantern Night
        let weather_seed = terraria_items::loot::mix_seed(
            tick_number ^ self.sim_tick_counter ^ (self.world_header.world_id as u64),
        );
        let prev_rain_time = self.weather_events.rain_time_remaining;
        self.weather_events.moon_phase = self.world_header.moon_phase.rem_euclid(8) as u8;
        self.weather_events.step_tick(self.is_daytime, weather_seed);
        if self.journey_powers.freeze_wind {
            self.weather_events.wind_speed = self.journey_powers.wind_speed;
        }
        if self.journey_powers.freeze_rain {
            self.weather_events.rain_intensity = self.journey_powers.rain_strength;
            self.weather_events.rain_time_remaining = if self.journey_powers.rain_strength > 0.0 {
                prev_rain_time.max(60)
            } else {
                0
            };
        }

        // Pass 4: Proximity Arena Station Aura Scanner (every 60 ticks = 1 second)
        if tick_number <= 1 || tick_number.is_multiple_of(60) {
            let _ = self.refresh_proximity_station_auras();
        }

        // Pass 3: Recompute 7-source Terraria Luck & propagate into EntityManager.player_luck
        self.recompute_terraria_luck(tick_number <= 1 || tick_number.is_multiple_of(15));

        // Pass 3: Conveyor Belt push (TILE_CONVEYOR_BELT_CW=421, TILE_CONVEYOR_BELT_CCW=422)
        self.apply_conveyor_belts();

        // Pass 3: Step active Golf Ball physics & score sunk cups
        self.step_active_golf_ball();

        // Pass 3: Poll optional live "Terraria315" compatibility client packets
        if self.terraria_compat_client.is_some() {
            self.poll_terraria_compat_client();
        }

        let mode = match self.world_header.game_mode {
            1 => 1,
            2 => 2,
            _ => 0,
        };

        // Sync Solar Eclipse progression flags and tick time-bounded events
        self.invasion_events.solar_eclipse.downed_all_mechs = self.world_header.downed_mech_boss_1
            && self.world_header.downed_mech_boss_2
            && self.world_header.downed_mech_boss_3;
        self.invasion_events.solar_eclipse.downed_plantera = self.world_header.downed_plant_boss;

        let was_eclipse = self.invasion_events.solar_eclipse.active;
        let was_pumpkin = self.invasion_events.pumpkin_moon.active;
        let was_frost = self.invasion_events.frost_moon.active;
        self.invasion_events.tick_time_of_day(self.is_daytime);
        if was_eclipse && !self.invasion_events.solar_eclipse.active {
            self.announcements
                .push_event("The solar eclipse has ended.");
            self.unlock_achievement("KILL_THE_SUN");
        }
        if was_pumpkin && !self.invasion_events.pumpkin_moon.active {
            self.announcements.push_event("The Pumpkin Moon fades...");
        }
        if was_frost && !self.invasion_events.frost_moon.active {
            self.announcements.push_event("The Frost Moon fades...");
        }

        // Tick active Martian Probe scan & invasion trigger
        let players = 1 + self.remote_players.len();
        if self.invasion_events.martian_madness.tick_probe(
            self.player.body.position,
            self.world_header.downed_golem_boss,
            players,
        ) {
            self.audio.play(SoundId::Roar);
            self.announcements.push_event("Martians are invading!");
            self.entities.status("Martians are invading!");
        }

        // Tick active Pirate Flying Dutchman & Martian Saucer minibosses
        let mut spawned_projs = Vec::new();
        if let Some(dutchman) = self.invasion_events.pirate.dutchman.as_mut() {
            if dutchman.active {
                let out = dutchman.tick(self.player.body.position);
                spawned_projs.extend(out.spawned_projectiles);
                for msg in out.status_messages {
                    self.announcements.push_event(msg);
                }
            }
        }
        if let Some(saucer) = self.invasion_events.martian_madness.saucer.as_mut() {
            if saucer.active {
                let out = saucer.tick(self.player.body.position);
                spawned_projs.extend(out.spawned_projectiles);
                for msg in out.status_messages {
                    self.announcements.push_event(msg);
                }
            }
        }

        // Torch God Event: detect underground >= 101 torches & tick active encounter
        if self.player.hp <= 0 {
            self.invasion_events.torch_god.on_player_death();
        } else {
            if !self.invasion_events.torch_god.active && tick_number.is_multiple_of(15) {
                let _ = self.try_trigger_torch_god();
            }
            if self.invasion_events.torch_god.active {
                let out = self.invasion_events.torch_god.tick(
                    &self.world,
                    self.player.body.position,
                    mode,
                );
                spawned_projs.extend(out.spawned_projectiles);
                for msg in out.status_messages {
                    self.announcements.push_event(msg.clone());
                    self.entities.status(msg);
                }
                for reward in out.dropped_items {
                    let wanted = reward.stack;
                    let leftover_stack =
                        if let Some(leftover) = self.player.inventory.add_item(reward, 9999) {
                            let rem = leftover.stack;
                            self.entities.spawn_dropped_item(
                                leftover,
                                self.player.body.position,
                                Vec2::new(0.0, -2.5),
                            );
                            rem
                        } else {
                            0
                        };
                    let gained = wanted.saturating_sub(leftover_stack);
                    if gained > 0 {
                        self.spawn_item_pickup_text(reward.id, gained as u32);
                    }
                }
                if out.event_completed {
                    self.unlock_achievement("TORCH_GOD");
                    self.audio.play(SoundId::ManaRestore);
                    self.particles.emit_liquid_splash(
                        self.player.center(),
                        ParticleKind::ShimmerSparkle,
                        16,
                    );
                }
            }
        }

        // Materialize hostile projectiles emitted by event bosses / Torch God
        for sp in spawned_projs {
            let id = self.entities.next_entity_id();
            let mut proj =
                Projectile::new(id, sp.projectile_id, sp.position, sp.velocity, sp.damage);
            proj.owner_id = EntityId(u32::MAX);
            proj.friendly = false;
            proj.hostile = true;
            proj.pass_through_tiles = true;
            proj.body.gravity = 0.0;
            proj.lifetime_ticks = 240;
            self.entities.projectiles.push(proj);
        }
    }

    // =========================================================================
    // Pillar 4: WGSL Biome Shaders & All 5 Terraria UI Panels
    // =========================================================================

    /// Scans tombstones (`TileId 85`) minus sunflowers (`TileId 27`) around the player to
    /// compute normalized Graveyard mist & desaturation strength in `[0.0, 1.0]`.
    pub fn scan_graveyard_strength(&self) -> f32 {
        let center = WorldPos(self.player.center()).to_tile_pos();
        let min_x = (center.x - 48).max(0);
        let max_x = (center.x + 48).min(self.world.width_tiles as i32 - 1);
        let min_y = (center.y - 32).max(0);
        let max_y = (center.y + 32).min(self.world.height_tiles as i32 - 1);

        let mut grave_cells = 0u32;
        let mut sunflowers = 0u32;

        for cy in min_y / 32..=max_y / 32 {
            for cx in min_x / 32..=max_x / 32 {
                let Some(chunk_arc) = self
                    .world
                    .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                else {
                    continue;
                };
                let chunk = chunk_arc.read();
                for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                    for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                        let t = chunk.get_tile((x - cx * 32) as usize, (y - cy * 32) as usize);
                        if !t.is_active() || t.is_in_active() {
                            continue;
                        }
                        if t.tile_id == 85 {
                            grave_cells += 1;
                        } else if t.tile_id == 27
                            && t.frame_y == 0
                            && t.frame_x >= 0
                            && t.frame_x % 36 == 0
                        {
                            sunflowers += 1;
                        }
                    }
                }
            }
        }

        // Each tombstone is 2x2 = 4 tile cells; 5 tombstones (20 cells) begins mist, 7 (28 cells) = full.
        let net_cells = grave_cells.saturating_sub(sunflowers * 4);
        if net_cells < 20 {
            0.0
        } else {
            ((net_cells - 16) as f32 / 12.0).clamp(0.0, 1.0)
        }
    }

    /// Evaluates the active WGSL biome / event post-processing [`ScreenEffectState`] from live
    /// world state (Lunar Pillars, Underwater, Underworld, Solar Eclipse, Blood Moon, Graveyard,
    /// Blizzard, and Sandstorm).
    pub fn compute_active_screen_effect(&self) -> ScreenEffectState {
        let player_center = self.player.center();
        let p_tile = WorldPos(player_center).to_tile_pos();
        let head_tile = WorldPos(self.player.head_position()).to_tile_pos();
        let underwater = self
            .world
            .get_tile(head_tile)
            .is_some_and(|t| t.liquid_type == LiquidType::Water as u8 && t.liquid_amount >= 128);

        // Find closest active Lunar Pillar within 2400px
        let mut active_pillar: Option<LunarPillarMonolith> = None;
        let mut best_dist_sq = 2400.0_f32 * 2400.0_f32;
        for npc in &self.entities.npcs {
            if !npc.active || npc.hp <= 0 {
                continue;
            }
            let kind = match npc.npc_type.0 {
                517 => Some(LunarPillarMonolith::Solar),
                422 => Some(LunarPillarMonolith::Vortex),
                507 => Some(LunarPillarMonolith::Nebula),
                493 => Some(LunarPillarMonolith::Stardust),
                _ => None,
            };
            if let Some(monolith) = kind {
                let d_sq = npc.body.center().distance_squared(player_center);
                if d_sq <= best_dist_sq {
                    best_dist_sq = d_sq;
                    active_pillar = Some(monolith);
                }
            }
        }

        let in_underworld =
            self.current_biome == BiomeType::Underworld || is_underworld(&self.world, p_tile);
        let graveyard_strength = self.scan_graveyard_strength();
        let in_snow = self.current_biome == BiomeType::Snow;
        let in_desert = self.current_biome == BiomeType::Desert;
        let blizzard = self.weather_events.is_blizzard(in_snow)
            || (in_snow && self.journey_powers.rain_strength >= 0.35);
        let sandstorm = self.weather_events.is_sandstorm(in_desert)
            || (in_desert && self.journey_powers.wind_speed.abs() >= 0.6);

        ScreenEffectState::from_environment(EnvironmentShaderContext {
            biome: Some(self.current_biome),
            is_daytime: self.is_daytime,
            blood_moon: self.world_header.blood_moon,
            solar_eclipse: self.invasion_events.solar_eclipse.active,
            graveyard_strength,
            active_pillar,
            underwater,
            sandstorm,
            blizzard,
            in_underworld,
        })
    }

    // --- 4.1 Guide Crafting Lookup UI ---

    /// Toggles the Guide Crafting Lookup panel (`KeyG`), pre-filling the material slot with
    /// the currently held hotbar item when opening empty.
    pub fn toggle_guide_lookup(&mut self) {
        self.guide_lookup_open = !self.guide_lookup_open;
        if self.guide_lookup_open {
            if self.guide_lookup_material.is_none() {
                let held = self.player.inventory.active_item().id;
                if held != ItemId::NONE {
                    self.guide_lookup_material = Some(held);
                }
            }
            self.guide_lookup_scroll = 0;
            self.audio.play(SoundId::MenuOpen);
        } else {
            self.audio.play(SoundId::MenuClose);
        }
    }

    /// Sets the material item inspected in the Guide Crafting Lookup panel.
    pub fn set_guide_lookup_material(&mut self, item_id: Option<ItemId>) {
        self.guide_lookup_material = item_id.filter(|id| *id != ItemId::NONE);
        self.guide_lookup_scroll = 0;
    }

    /// Builds the live [`GuideLookupView`] by querying all 2,162 recipes in
    /// [`EngineState::crafting_registry`] and all 6,144 items in [`EngineState::item_registry`].
    pub fn build_guide_lookup_view(&self) -> GuideLookupView {
        let item_name = |id: ItemId| -> String {
            self.item_registry
                .get(id)
                .map(|def| def.name.clone())
                .or_else(|| {
                    u16::try_from(id.0)
                        .ok()
                        .and_then(lookup_catalog_item)
                        .map(|row| row.name.to_string())
                })
                .unwrap_or_else(|| format!("Item #{}", id.0))
        };

        let Some(mat_id) = self.guide_lookup_material.filter(|id| *id != ItemId::NONE) else {
            return GuideLookupView {
                open: self.guide_lookup_open,
                material_item_id: None,
                material_name: String::new(),
                recipes: Vec::new(),
                scroll_offset: 0,
                visible_rows: 6,
            };
        };

        let mut entries = Vec::new();
        for recipe in &self.crafting_registry.recipes {
            let uses_material = recipe.ingredients.iter().any(|ing| ing.id == mat_id)
                || recipe
                    .ingredient_substitutes
                    .iter()
                    .any(|(primary, alts)| *primary == mat_id || alts.contains(&mat_id));
            if !uses_material {
                continue;
            }
            let ingredients = recipe
                .ingredients
                .iter()
                .map(|ing| format!("{} x{}", item_name(ing.id), ing.stack))
                .collect::<Vec<_>>()
                .join(", ");
            entries.push(GuideLookupEntry {
                result_item_id: u16::try_from(recipe.result.id.0).unwrap_or(0),
                result_name: item_name(recipe.result.id),
                result_count: recipe.result.stack.max(1) as u32,
                required_station: recipe_station_name(recipe),
                ingredients,
            });
        }

        let max_scroll = entries.len().saturating_sub(6);
        GuideLookupView {
            open: self.guide_lookup_open,
            material_item_id: u16::try_from(mat_id.0).ok(),
            material_name: item_name(mat_id),
            recipes: entries,
            scroll_offset: self.guide_lookup_scroll.min(max_scroll),
            visible_rows: 6,
        }
    }

    /// Handles a left mouse click on the Guide Crafting Lookup UI. Returns `true` if captured.
    pub fn handle_guide_lookup_click(
        &mut self,
        click: Vec2,
        viewport: Vec2,
        ui_scale: f32,
    ) -> bool {
        if !self.guide_lookup_open {
            return false;
        }
        let view = self.build_guide_lookup_view();
        if let Some(action) = hit_test_guide_lookup(&view, click, viewport, ui_scale) {
            match action {
                GuideLookupAction::ClickMaterialSlot => {
                    let held = self.player.inventory.active_item().id;
                    if held == ItemId::NONE || self.guide_lookup_material == Some(held) {
                        self.guide_lookup_material = None;
                    } else {
                        self.guide_lookup_material = Some(held);
                    }
                    self.guide_lookup_scroll = 0;
                    self.audio.play(SoundId::MenuTick);
                }
                GuideLookupAction::ScrollUp => {
                    self.guide_lookup_scroll = self.guide_lookup_scroll.saturating_sub(1);
                    self.audio.play(SoundId::MenuTick);
                }
                GuideLookupAction::ScrollDown => {
                    let max_scroll = view.max_scroll();
                    self.guide_lookup_scroll = (self.guide_lookup_scroll + 1).min(max_scroll);
                    self.audio.play(SoundId::MenuTick);
                }
                GuideLookupAction::SelectRecipe(idx) => {
                    if let Some(entry) = view.recipes.get(idx) {
                        self.guide_lookup_material = Some(ItemId(i32::from(entry.result_item_id)));
                        self.guide_lookup_scroll = 0;
                        self.audio.play(SoundId::MenuTick);
                    }
                }
                GuideLookupAction::Close => {
                    self.guide_lookup_open = false;
                    self.audio.play(SoundId::MenuClose);
                }
            }
            return true;
        }
        GuideLookupLayout::compute(viewport, ui_scale)
            .panel
            .contains(click)
    }

    // --- 4.2 In-Game Bestiary Browser UI ---

    /// Toggles the in-game Bestiary browser panel (`KeyK`).
    pub fn toggle_bestiary(&mut self) {
        self.bestiary_open = !self.bestiary_open;
        self.audio.play(if self.bestiary_open {
            SoundId::MenuOpen
        } else {
            SoundId::MenuClose
        });
    }

    /// Builds the live [`BestiaryBrowserView`] combining live kill/sight/chat counts from
    /// [`EngineState::bestiary`] with all 761 NPCs in [`NPC_CATALOG`].
    pub fn build_bestiary_browser_view(&self) -> BestiaryBrowserView {
        let mut entries = Vec::with_capacity(NPC_CATALOG.len());
        let mut selected_index = None;

        for (idx, row) in NPC_CATALOG.iter().enumerate() {
            let live = self
                .bestiary
                .entry(NpcId(i32::from(row.id)))
                .copied()
                .unwrap_or_default();
            let is_boss = row.boss();
            let is_town_npc = row.town_npc();
            let is_event = is_event_catalog_npc(row.id);
            if self.bestiary_selected == Some(row.id) {
                selected_index = Some(idx);
            }
            let drops_summary = if is_boss {
                "Boss Loot, Coins, Trophy / Treasure Bag".to_string()
            } else if is_town_npc {
                "Town Vendor / Services".to_string()
            } else {
                let banner_id = banner_item_for_npc(NpcId(i32::from(row.id)));
                let banner_name = self
                    .item_registry
                    .get(banner_id)
                    .map(|d| d.name.as_str())
                    .unwrap_or("Enemy Banner");
                format!("Coins, {banner_name} (every 50 kills)")
            };
            entries.push(BestiaryBrowserEntry {
                npc_id: row.id,
                name: row.name.to_string(),
                kills: live.kills,
                sighted: live.sighted,
                chatted: live.chatted,
                is_boss,
                is_town_npc,
                is_event,
                max_hp: row.life_max,
                defense: i32::from(row.defense),
                damage: row.damage,
                coin_value_copper: row.value.max(0.0) as u32,
                biome_summary: catalog_npc_biome_summary(row.id, is_boss, is_town_npc, is_event)
                    .to_string(),
                drops_summary,
            });
        }

        let mut view = BestiaryBrowserView {
            open: self.bestiary_open,
            filter: self.bestiary_filter,
            search_query: self.bestiary_search_query.clone(),
            total_catalog_entries: NPC_CATALOG.len(),
            unlocked_override: None,
            entries,
            selected_index,
            scroll_offset: self.bestiary_scroll,
            visible_rows: 8,
        };
        let filtered_len = view.filtered_indices().len();
        let max_scroll = filtered_len.saturating_sub(view.visible_rows.max(1));
        view.scroll_offset = view.scroll_offset.min(max_scroll);
        view
    }

    /// Handles a left mouse click on the Bestiary browser UI. Returns `true` if captured.
    pub fn handle_bestiary_click(&mut self, click: Vec2, viewport: Vec2, ui_scale: f32) -> bool {
        if !self.bestiary_open {
            return false;
        }
        let view = self.build_bestiary_browser_view();
        if let Some(action) = hit_test_bestiary(&view, click, viewport, ui_scale) {
            match action {
                BestiaryAction::SelectFilter(filter) => {
                    self.bestiary_filter = filter;
                    self.bestiary_scroll = 0;
                    self.audio.play(SoundId::MenuTick);
                }
                BestiaryAction::SelectEntry(idx) => {
                    if let Some(entry) = view.entries.get(idx) {
                        self.bestiary_selected = Some(entry.npc_id);
                        self.audio.play(SoundId::MenuTick);
                    }
                }
                BestiaryAction::ScrollUp => {
                    self.bestiary_scroll = self.bestiary_scroll.saturating_sub(1);
                    self.audio.play(SoundId::MenuTick);
                }
                BestiaryAction::ScrollDown => {
                    let max_scroll = view
                        .filtered_indices()
                        .len()
                        .saturating_sub(view.visible_rows.max(1));
                    self.bestiary_scroll = (self.bestiary_scroll + 1).min(max_scroll);
                    self.audio.play(SoundId::MenuTick);
                }
                BestiaryAction::Close => {
                    self.bestiary_open = false;
                    self.audio.play(SoundId::MenuClose);
                }
            }
            return true;
        }
        BestiaryLayout::compute(viewport, ui_scale)
            .panel
            .contains(click)
    }

    // --- 4.3 Full Journey Mode Powers UI ---

    /// Toggles the full Journey Mode Powers panel (`KeyZ`).
    pub fn toggle_journey_powers(&mut self) {
        self.show_journey_powers = !self.show_journey_powers;
        self.audio.play(if self.show_journey_powers {
            SoundId::MenuOpen
        } else {
            SoundId::MenuClose
        });
    }

    /// Sacrifices the currently held hotbar item toward Journey Mode Research & Duplication.
    pub fn journey_research_held_item(&mut self) -> Option<ResearchResult> {
        let held = *self.player.inventory.active_item();
        if held.is_empty() {
            return None;
        }
        let item_u16 = u16::try_from(held.id.0).ok()?;
        let required = terraria_renderer::prelude::JourneyPowersState::research_required(item_u16);
        let already = self
            .journey_powers
            .research_counts
            .get(&item_u16)
            .copied()
            .unwrap_or(0);
        let remaining_needed = required.saturating_sub(already);
        if remaining_needed == 0 {
            return Some(ResearchResult {
                item_id: item_u16,
                total_researched: already,
                required,
                newly_unlocked: false,
                is_unlocked: true,
            });
        }
        let sacrifice = (held.stack.max(1) as u32).min(remaining_needed);
        self.player
            .inventory
            .consume_item(held.id, sacrifice as i32);
        let res = self.journey_powers.research_item(item_u16, sacrifice);
        if res.newly_unlocked {
            self.audio.play(SoundId::ManaRestore);
            self.combat_text.spawn_status(
                self.player.center(),
                "Researched!",
                Some([255, 225, 110, 255]),
            );
        } else {
            self.audio.play(SoundId::Coins);
            self.combat_text.spawn_status(
                self.player.center(),
                format!("{}/{}", res.total_researched, res.required),
                Some([165, 225, 255, 255]),
            );
        }
        Some(res)
    }

    /// Duplicates `count` copies of a fully researched Journey Mode item into the player's inventory.
    pub fn journey_duplicate_item(&mut self, item_id: ItemId, count: i32) -> bool {
        let Ok(item_u16) = u16::try_from(item_id.0) else {
            return false;
        };
        if count <= 0 || !self.journey_powers.is_unlocked(item_u16) {
            return false;
        }
        let max_stack = self
            .item_registry
            .get(item_id)
            .map_or(9999, |def| def.max_stack.max(1));
        let amount = count.min(max_stack);
        if let Some(leftover) = self
            .player
            .inventory
            .add_item(Item::new(item_id, amount), max_stack)
        {
            self.entities.spawn_dropped_item(
                leftover,
                self.player.body.position,
                Vec2::new(0.0, -2.0),
            );
        }
        self.audio.play(SoundId::Pickup);
        true
    }

    /// Applies a [`JourneyPowerAction`] to live engine state (clock presets, difficulty,
    /// duplication, toggles).
    pub fn apply_journey_power_action(&mut self, action: JourneyPowerAction) {
        match action {
            JourneyPowerAction::Close => {
                self.show_journey_powers = false;
                self.audio.play(SoundId::MenuClose);
            }
            JourneyPowerAction::DuplicateItem(id) => {
                let item_id = ItemId(i32::from(id));
                let max_stack = self
                    .item_registry
                    .get(item_id)
                    .map_or(1, |def| def.max_stack.clamp(1, 99));
                let _ = self.journey_duplicate_item(item_id, max_stack);
            }
            JourneyPowerAction::SetTimePreset(preset) => {
                self.journey_powers.apply_action(action);
                let (is_day, ticks) = preset.terraria_time();
                self.is_daytime = is_day;
                self.world_header.is_day = is_day;
                self.world_header.game_time = f64::from(ticks);
                self.audio.play(SoundId::MenuTick);
            }
            JourneyPowerAction::SetDifficulty(diff) => {
                self.journey_powers.apply_action(action);
                if self.world_header.game_mode == 3
                    && self
                        .world_header
                        .set_journey_difficulty_factor(diff)
                        .is_ok()
                {
                    self.sync_world_rules();
                }
                self.audio.play(SoundId::MenuTick);
            }
            JourneyPowerAction::SetWindSpeed(_) => {
                self.journey_powers.apply_action(action);
                self.weather_events.wind_speed = self.journey_powers.wind_speed;
                self.audio.play(SoundId::MenuTick);
            }
            JourneyPowerAction::SetRainStrength(_) => {
                self.journey_powers.apply_action(action);
                let rain = self.journey_powers.rain_strength;
                self.weather_events.rain_intensity = rain;
                self.weather_events.rain_time_remaining = if rain > 0.0 { 18_000 } else { 0 };
                self.audio.play(SoundId::MenuTick);
            }
            other => {
                self.journey_powers.apply_action(other);
                self.audio.play(SoundId::MenuTick);
            }
        }
    }

    /// Handles a left mouse click on the full Journey Mode Powers UI. Returns `true` if captured.
    pub fn handle_journey_powers_click(
        &mut self,
        click: Vec2,
        viewport: Vec2,
        ui_scale: f32,
    ) -> bool {
        if !self.show_journey_powers {
            return false;
        }
        if let Some(action) =
            hit_test_journey_powers(&self.journey_powers, click, viewport, ui_scale)
        {
            self.apply_journey_power_action(action);
            return true;
        }
        JourneyPowersLayout::compute(viewport, ui_scale)
            .panel
            .contains(click)
    }

    // --- 4.4 Achievements & Emotes Tracker ---

    /// Unlocks a Terraria milestone achievement by ID or title, enqueueing its HUD toast banner.
    pub fn unlock_achievement(&mut self, id_or_name: &str) -> bool {
        if !self.achievements.unlock(id_or_name) {
            return false;
        }
        self.audio.play(SoundId::Coins);
        tracing::info!("Achievement unlocked: {}", id_or_name);
        true
    }

    /// Toggles the Achievements & Emotes tracker panel (`KeyU`).
    pub fn toggle_achievements(&mut self) {
        self.show_achievements = !self.show_achievements;
        if !self.show_achievements {
            self.show_emote_wheel = false;
        }
        self.audio.play(if self.show_achievements {
            SoundId::MenuOpen
        } else {
            SoundId::MenuClose
        });
    }

    /// Builds the borrowed [`AchievementsPanelView`] for rendering in [`WorldRenderOptions`].
    pub fn build_achievements_panel_view(&self) -> AchievementsPanelView<'_> {
        let filtered_len = self
            .achievements
            .filtered_indices(self.achievements_filter)
            .len();
        let max_scroll = filtered_len.saturating_sub(7);
        AchievementsPanelView {
            open: self.show_achievements,
            tracker: &self.achievements,
            filter: self.achievements_filter,
            scroll_offset: self.achievements_scroll.min(max_scroll),
            visible_rows: 7,
            show_emote_wheel: self.show_emote_wheel,
            active_emote: self.active_emote,
        }
    }

    /// Handles a left mouse click on the Achievements & Emotes UI. Returns `true` if captured.
    pub fn handle_achievements_click(
        &mut self,
        click: Vec2,
        viewport: Vec2,
        ui_scale: f32,
    ) -> bool {
        if !self.show_achievements && !self.show_emote_wheel {
            return false;
        }
        let action = {
            let view = self.build_achievements_panel_view();
            hit_test_achievements_panel(&view, click, viewport, ui_scale)
        };
        if let Some(action) = action {
            match action {
                AchievementsPanelAction::SelectFilter(filter) => {
                    self.achievements_filter = filter;
                    self.achievements_scroll = 0;
                    self.audio.play(SoundId::MenuTick);
                }
                AchievementsPanelAction::ScrollUp => {
                    self.achievements_scroll = self.achievements_scroll.saturating_sub(1);
                    self.audio.play(SoundId::MenuTick);
                }
                AchievementsPanelAction::ScrollDown => {
                    let max_scroll = self
                        .achievements
                        .filtered_indices(self.achievements_filter)
                        .len()
                        .saturating_sub(7);
                    self.achievements_scroll = (self.achievements_scroll + 1).min(max_scroll);
                    self.audio.play(SoundId::MenuTick);
                }
                AchievementsPanelAction::ToggleEmoteWheel => {
                    self.show_emote_wheel = !self.show_emote_wheel;
                    self.audio.play(SoundId::MenuTick);
                }
                AchievementsPanelAction::SelectEmote(emote) => {
                    self.trigger_emote(emote);
                }
                AchievementsPanelAction::Close => {
                    self.show_achievements = false;
                    self.show_emote_wheel = false;
                    self.audio.play(SoundId::MenuClose);
                }
            }
            return true;
        }
        let layout = AchievementsPanelLayout::compute(viewport, ui_scale);
        (self.show_achievements && layout.panel.contains(click))
            || (self.show_emote_wheel && layout.emote_panel.contains(click))
    }

    /// Displays a player chat-bubble emote above the player's head.
    pub fn trigger_emote(&mut self, emote: EmoteKind) {
        self.active_emote = Some(emote);
        self.active_emote_ticks = 180;
        self.combat_text.spawn_status(
            self.player.head_position() - Vec2::new(0.0, 14.0),
            format!("[{}]", emote.glyph()),
            Some([255, 240, 160, 255]),
        );
        self.audio.play(SoundId::MenuTick);
    }

    /// Routes a left-click across all open Pillar 4 panels (Achievements, Bestiary, Guide Lookup,
    /// Journey Powers). Returns `true` if any panel captured the click.
    pub fn handle_pillar4_panel_click(
        &mut self,
        click: Vec2,
        viewport: Vec2,
        ui_scale: f32,
    ) -> bool {
        self.handle_achievements_click(click, viewport, ui_scale)
            || self.handle_bestiary_click(click, viewport, ui_scale)
            || self.handle_guide_lookup_click(click, viewport, ui_scale)
            || self.handle_journey_powers_click(click, viewport, ui_scale)
    }

    /// Returns `true` if any modal Pillar 4 UI overlay is currently open.
    pub fn has_pillar4_panel_open(&self) -> bool {
        self.guide_lookup_open
            || self.bestiary_open
            || self.show_journey_powers
            || self.show_achievements
            || self.show_emote_wheel
    }

    /// Closes any open Pillar 4 UI overlays; returns `true` if at least one panel was closed.
    pub fn close_pillar4_panels(&mut self) -> bool {
        if !self.has_pillar4_panel_open() {
            return false;
        }
        self.guide_lookup_open = false;
        self.bestiary_open = false;
        self.show_journey_powers = false;
        self.show_achievements = false;
        self.show_emote_wheel = false;
        self.audio.play(SoundId::MenuClose);
        true
    }

    // --- 4.5 Fullscreen Map Pylon Pins & Click-to-Teleport ---

    fn pylon_biome_at(&self, pos: TilePos) -> PylonBiome {
        let surface_y = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer
        } else {
            (self.world.height_tiles as f64) * 0.30
        };
        let rock_y = if self.world_header.rock_layer > 0.0 {
            self.world_header.rock_layer
        } else {
            (self.world.height_tiles as f64) * 0.45
        };
        if self.detect_special_music_biome(pos) == Some(MusicTrack::Mushroom) {
            return PylonBiome::Mushroom;
        }
        let detected = detect_biome(&self.world, pos, surface_y, rock_y);
        if detected == BiomeType::Forest {
            if f64::from(pos.y) >= rock_y {
                return PylonBiome::Cavern;
            }
            let w = self.world.width_tiles as i32;
            let ocean_band = (w / 10).clamp(40, 250);
            if pos.x < ocean_band || pos.x > w - ocean_band {
                return PylonBiome::Ocean;
            }
        }
        PylonBiome::from(detected)
    }

    fn count_nearby_town_npcs(&self, tile_pos: TilePos) -> usize {
        let center = Vec2::new(
            (tile_pos.x as f32 + 1.5) * TILE_SIZE,
            (tile_pos.y as f32 + 2.0) * TILE_SIZE,
        );
        let max_dist_sq = (85.0 * TILE_SIZE) * (85.0 * TILE_SIZE);
        self.entities
            .npcs
            .iter()
            .filter(|n| {
                n.active
                    && n.hp > 0
                    && n.town_npc
                    && n.body.center().distance_squared(center) <= max_dist_sq
            })
            .count()
    }

    /// Builds live [`MapOverlayPins`] containing placed Pylons from [`EngineState::pylons`],
    /// active Town NPCs, active Bosses, remote players, spawn point, and the local player.
    pub fn build_map_overlay_pins(&self) -> MapOverlayPins {
        let mut pins = MapOverlayPins::default();

        for pylon in &self.pylons.pylons {
            let biome = self.pylon_biome_at(pylon.pos);
            let npcs = self.count_nearby_town_npcs(pylon.pos);
            let active = pylon.kind == PylonKind::Universal
                || (pylon.kind.matches_biome(biome)
                    && npcs >= terraria_world::pylons::MIN_PYLON_NPCS);
            pins.pylons
                .push(MapPylonPin::new(pylon.kind, pylon.pos, active));
        }

        // Spawn point marker
        let spawn_tile = self.world_header.spawn_tile;
        if spawn_tile.x > 0 || spawn_tile.y > 0 {
            pins.entities.push(MapEntityPin {
                kind: MapPinKind::SpawnPoint,
                tile_pos: Vec2::new(spawn_tile.x as f32, spawn_tile.y as f32),
                label: "Spawn".to_string(),
                color: [0.45, 0.90, 0.45, 1.0],
            });
        }

        // Town NPCs and active Bosses
        for npc in &self.entities.npcs {
            if !npc.active || npc.hp <= 0 {
                continue;
            }
            let pos = npc.body.center() / TILE_SIZE;
            if npc.boss {
                pins.entities.push(MapEntityPin {
                    kind: MapPinKind::Boss,
                    tile_pos: pos,
                    label: npc.name.clone(),
                    color: [0.96, 0.24, 0.24, 1.0],
                });
            } else if npc.town_npc {
                pins.entities.push(MapEntityPin {
                    kind: MapPinKind::TownNpc,
                    tile_pos: pos,
                    label: npc.name.clone(),
                    color: [0.42, 0.80, 1.0, 1.0],
                });
            }
        }

        // Remote multiplayer peers
        for remote in self.remote_players.values() {
            let pos = remote.center() / TILE_SIZE;
            pins.entities.push(MapEntityPin {
                kind: MapPinKind::RemotePlayer,
                tile_pos: pos,
                label: remote.name.clone(),
                color: [0.95, 0.72, 0.25, 1.0],
            });
        }

        // Local player pin (always on top)
        let local_pos = self.player.center() / TILE_SIZE;
        pins.entities.push(MapEntityPin {
            kind: MapPinKind::LocalPlayer,
            tile_pos: local_pos,
            label: self.player.name.clone(),
            color: [1.0, 0.96, 0.35, 1.0],
        });

        pins
    }

    /// Attempts to teleport the local player to the placed Pylon at `pin_index` in
    /// [`EngineState::pylons`], validating origin proximity, boss/invasion locks, biomes, and NPCs.
    pub fn try_teleport_to_pylon(&mut self, pin_index: usize) -> Result<TilePos, String> {
        let dest = self
            .pylons
            .pylons
            .get(pin_index)
            .copied()
            .ok_or_else(|| "Selected Pylon no longer exists.".to_string())?;

        let player_tile = WorldPos(self.player.center()).to_tile_pos();
        let origin = self
            .pylons
            .pylons
            .iter()
            .copied()
            .filter(|p| {
                let dx = (p.pos.x + 1 - player_tile.x).abs();
                let dy = (p.pos.y + 2 - player_tile.y).abs();
                dx <= 28 && dy <= 28
            })
            .min_by_key(|p| {
                let dx = p.pos.x + 1 - player_tile.x;
                let dy = p.pos.y + 2 - player_tile.y;
                dx * dx + dy * dy
            })
            .ok_or_else(|| "You must stand near a Pylon to teleport.".to_string())?;

        let boss_or_invasion = self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && n.hp > 0 && n.boss)
            || self.invasion_events.active_event() != ActiveInvasionKind::None
            || (self.world_header.invasion_type > 0 && self.world_header.invasion_size > 0);

        let origin_npcs = self.count_nearby_town_npcs(origin.pos);
        let dest_npcs = self.count_nearby_town_npcs(dest.pos);
        let origin_biome = self.pylon_biome_at(origin.pos);
        let dest_biome = self.pylon_biome_at(dest.pos);

        if let Err(err) = can_teleport_between(
            origin.kind,
            dest.kind,
            origin_npcs,
            dest_npcs,
            boss_or_invasion,
            origin_biome,
            dest_biome,
        ) {
            let reason = format!("Cannot teleport to {}: {:?}", dest.kind.name(), err);
            self.announcements.push_event(reason.clone());
            self.combat_text.spawn_status(
                self.player.center(),
                "Pylon Blocked",
                Some([255, 110, 110, 255]),
            );
            return Err(reason);
        }

        let target_world = WorldPos::new(
            (dest.pos.x as f32 + 1.5) * TILE_SIZE - PLAYER_WIDTH * 0.5,
            (dest.pos.y as f32 + 4.0) * TILE_SIZE - PLAYER_HEIGHT,
        );
        self.player.body.position = target_world;
        PlayerController::keep_in_world(&mut self.player.body, &self.world);
        self.player.body.velocity = Vec2::ZERO;
        self.player.fall_start_y = self.player.body.position.y();
        self.player_interp = RenderInterpolated::new(self.player.body.position);

        self.particles
            .emit_liquid_splash(self.player.center(), ParticleKind::ShimmerSparkle, 16);
        self.audio.play(SoundId::ManaRestore);
        let msg = format!("Teleported to {}!", dest.kind.name());
        self.announcements.push_event(msg.clone());
        self.combat_text.spawn_status(
            self.player.center(),
            dest.kind.name(),
            Some([150, 240, 255, 255]),
        );
        Ok(dest.pos)
    }

    // =========================================================================
    // Pass 3: Luck, Conveyors, 12-Piece Info HUD, Bug Net, Golf, Town Pets, Terraria315 CLI
    // =========================================================================

    /// Recomputes [`EngineState::luck_state`] from permanent upgrades (`Galaxy Pearl`),
    /// active `Lantern Night`, active `Lucky` potion buff, nearby `Garden Gnome` (`Tile 567`),
    /// and nearby Biome Torches (`Tile 4`), then writes `self.entities.player_luck`.
    pub fn recompute_terraria_luck(&mut self, scan_world: bool) {
        self.luck_state.galaxy_pearl = self.player.permanent_upgrades.galaxy_pearl;
        self.luck_state.lantern_night = self.weather_events.lantern_night_active;

        let luck_buff_ticks = self.player.buff_ticks(BuffKind::Luck).max(
            self.player
                .catalog_buffs
                .iter()
                .find(|&&(id, _)| id == 257)
                .map_or(0, |&(_, t)| t),
        );
        if luck_buff_ticks > 18_000 {
            self.luck_state.luck_potion_tier = 3;
        } else if luck_buff_ticks > 10_800 {
            self.luck_state.luck_potion_tier = 2;
        } else if luck_buff_ticks > 0 {
            self.luck_state.luck_potion_tier = 1;
        } else {
            self.luck_state.luck_potion_tier = 0;
        }

        if scan_world {
            let center = WorldPos(self.player.center()).to_tile_pos();
            let w = self.world.width_tiles as i32;
            let h = self.world.height_tiles as i32;
            let min_x = (center.x - 25).clamp(0, w.saturating_sub(1));
            let max_x = (center.x + 25).clamp(0, w.saturating_sub(1));
            let min_y = (center.y - 18).clamp(0, h.saturating_sub(1));
            let max_y = (center.y + 18).clamp(0, h.saturating_sub(1));

            let mut gnome_found = false;
            let mut torch_score = 0.0_f32;
            let mut saw_torch = false;

            if w > 0 && h > 0 {
                for cy in (min_y / 32)..=(max_y / 32) {
                    for cx in (min_x / 32)..=(max_x / 32) {
                        let Some(chunk_arc) = self
                            .world
                            .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                        else {
                            continue;
                        };
                        let chunk = chunk_arc.read();
                        for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                            let ly = (y - cy * 32) as usize;
                            for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                                let lx = (x - cx * 32) as usize;
                                let t = chunk.get_tile(lx, ly);
                                if !t.is_active() {
                                    continue;
                                }
                                if t.tile_id == 567 {
                                    gnome_found = true;
                                } else if t.tile_id == TileId::TORCH.0 {
                                    saw_torch = true;
                                    let style = (t.frame_y.max(0) / 22) as u16;
                                    let delta = match (self.current_biome, style) {
                                        (BiomeType::Snow, 9)
                                        | (BiomeType::Desert, 16)
                                        | (BiomeType::Jungle, 21)
                                        | (BiomeType::Corruption, 7)
                                        | (BiomeType::Crimson, 19)
                                        | (BiomeType::Hallow, 20) => 0.2,
                                        (_, 13 | 23) => 0.1, // Bone / Aether torch
                                        (BiomeType::Snow, 16 | 7 | 19)
                                        | (BiomeType::Desert, 9)
                                        | (BiomeType::Jungle, 9)
                                        | (BiomeType::Corruption, 20)
                                        | (BiomeType::Crimson, 20)
                                        | (BiomeType::Hallow, 7 | 19) => -0.1,
                                        _ => 0.0,
                                    };
                                    if delta > torch_score || (torch_score == 0.0 && delta < 0.0) {
                                        torch_score = delta;
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if !gnome_found {
                gnome_found =
                    scan_nearby_station_buffs(&self.world, center, 50).garden_gnome_nearby;
            }
            self.luck_state.garden_gnome_nearby = gnome_found;
            if saw_torch {
                if self.player.permanent_upgrades.torch_gods_favor {
                    torch_score = torch_score.max(0.0);
                }
                self.luck_state.torch_luck = torch_score.clamp(-0.2, 0.2);
            } else {
                self.luck_state.torch_luck = 0.0;
            }
        }

        self.entities.player_luck = self.luck_state.total_luck();
    }

    /// Applies horizontal velocity from Clockwise (`421`) and Counter-Clockwise (`422`)
    /// Conveyor Belts underneath the grounded player and dropped items.
    pub fn apply_conveyor_belts(&mut self) {
        let foot_y = ((self.player.body.position.y() + self.player.body.size.y + 1.0) / TILE_SIZE)
            .floor() as i32;
        let left_x = (self.player.body.position.x() / TILE_SIZE).floor() as i32;
        let right_x = ((self.player.body.position.x() + self.player.body.size.x - 1.0) / TILE_SIZE)
            .floor() as i32;

        let mut belt_vx = 0.0_f32;
        for tx in left_x..=right_x {
            if let Some(tile) = self.world.get_tile(TilePos::new(tx, foot_y)) {
                if tile.is_active() && !tile.is_in_active() {
                    let v = conveyor_belt_velocity(tile.tile_id);
                    if v != 0.0 {
                        belt_vx = v;
                        break;
                    }
                }
            }
        }
        if belt_vx != 0.0
            && (self.player.body.on_ground || self.player.body.velocity.y.abs() <= 0.5)
        {
            let probe_x = if belt_vx > 0.0 {
                ((self.player.body.position.x() + self.player.body.size.x + belt_vx) / TILE_SIZE)
                    .floor() as i32
            } else {
                ((self.player.body.position.x() + belt_vx) / TILE_SIZE).floor() as i32
            };
            let top_y = (self.player.body.position.y() / TILE_SIZE).floor() as i32;
            let bot_y = ((self.player.body.position.y() + self.player.body.size.y - 2.0)
                / TILE_SIZE)
                .floor() as i32;
            let blocked = (top_y..=bot_y).any(|ty| {
                self.world
                    .get_tile(TilePos::new(probe_x, ty))
                    .is_some_and(|t| {
                        t.is_active()
                            && !t.is_in_active()
                            && self
                                .tile_registry
                                .get(TileId(t.tile_id))
                                .is_some_and(|p| p.solid)
                    })
            });
            if !blocked {
                self.player.body.position.0.x += belt_vx;
                PlayerController::keep_in_world(&mut self.player.body, &self.world);
            }
        }

        // Also convey grounded dropped items
        for dropped in &mut self.entities.items {
            if !dropped.active {
                continue;
            }
            let item_foot_y = ((dropped.body.position.y() + dropped.body.size.y + 1.0) / TILE_SIZE)
                .floor() as i32;
            let item_cx = ((dropped.body.position.x() + dropped.body.size.x * 0.5) / TILE_SIZE)
                .floor() as i32;
            if let Some(tile) = self.world.get_tile(TilePos::new(item_cx, item_foot_y)) {
                if tile.is_active() && !tile.is_in_active() {
                    let v = conveyor_belt_velocity(tile.tile_id);
                    if v != 0.0 {
                        dropped.body.position.0.x += v;
                    }
                }
            }
        }
    }

    /// Scans nearby radius (`±40` tiles) around the player for the highest-value Metal Detector treasure.
    fn scan_metal_detector_treasure(&self) -> Option<&'static str> {
        let center = WorldPos(self.player.center()).to_tile_pos();
        let w = self.world.width_tiles as i32;
        let h = self.world.height_tiles as i32;
        if w <= 0 || h <= 0 {
            return None;
        }
        let min_x = (center.x - 40).clamp(0, w - 1);
        let max_x = (center.x + 40).clamp(0, w - 1);
        let min_y = (center.y - 40).clamp(0, h - 1);
        let max_y = (center.y + 40).clamp(0, h - 1);

        let mut best: Option<(u16, &'static str)> = None;
        for cy in (min_y / 32)..=(max_y / 32) {
            for cx in (min_x / 32)..=(max_x / 32) {
                let Some(chunk_arc) = self
                    .world
                    .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                else {
                    continue;
                };
                let chunk = chunk_arc.read();
                for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                    let ly = (y - cy * 32) as usize;
                    for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                        let lx = (x - cx * 32) as usize;
                        let t = chunk.get_tile(lx, ly);
                        if !t.is_active() {
                            continue;
                        }
                        let candidate = match t.tile_id {
                            238 => Some((100, "Plantera's Bulb")),
                            236 => Some((90, "Life Fruit")),
                            21 | 467 => Some((80, "Chest")),
                            12 => Some((70, "Life Crystal")),
                            211 => Some((60, "Chlorophyte")),
                            111 | 223 | 108 | 222 | 107 | 221 => Some((50, "Hardmode Ore")),
                            8 | 169 => Some((30, "Gold/Platinum")),
                            _ => None,
                        };
                        if let Some((score, label)) = candidate {
                            if best.is_none_or(|(best_score, _)| score > best_score) {
                                best = Some((score, label));
                                if score == 100 {
                                    return Some(label);
                                }
                            }
                        }
                    }
                }
            }
        }
        best.map(|(_, label)| label)
    }

    /// Computes live rolling 3-second DPS from [`EngineState::recent_dps_damage`].
    pub fn live_dps(&self) -> u32 {
        let now = self.screen_effect_time;
        let mut total = 0i64;
        let mut earliest: Option<f32> = None;
        for &(t, dmg) in &self.recent_dps_damage {
            let age = now - t;
            if dmg > 0 && (-0.001..=3.0).contains(&age) {
                total += i64::from(dmg);
                earliest = Some(earliest.map_or(t, |e| e.min(t)));
            }
        }
        if total <= 0 {
            return 0;
        }
        let span = earliest.map_or(1.0, |e| (now - e).clamp(1.0, 3.0));
        ((total as f32) / span).round().max(1.0) as u32
    }

    /// Builds the live 12-piece Informational Accessories [`InfoHudReadout`] from
    /// [`terraria_items::inventory::Inventory::info_accessories`].
    ///
    /// Returns `None` when the player has zero informational accessories in inventory,
    /// Void Vault, or equipped accessory slots.
    pub fn build_info_hud_readout(&self) -> Option<InfoHudReadout> {
        let flags = self.player.inventory.info_accessories();
        if flags.enabled_count() == 0 {
            return None;
        }

        let mut hud = InfoHudReadout::default();
        let player_center = self.player.center();
        let p_tile = WorldPos(player_center).to_tile_pos();

        if flags.watch {
            hud.time_text = Some(format_terraria_clock(
                self.is_daytime,
                self.world_header.game_time,
            ));
        }

        if flags.weather_radio {
            let cond = if self
                .weather_events
                .is_sandstorm(self.current_biome == BiomeType::Desert)
            {
                "Sandstorm"
            } else if self
                .weather_events
                .is_blizzard(self.current_biome == BiomeType::Snow)
            {
                "Blizzard"
            } else if self.weather_events.is_thunderstorm() {
                "Thunderstorm"
            } else if self.weather_events.is_raining() {
                "Rain"
            } else {
                "Clear"
            };
            let mph = self.weather_events.wind_mph().round().abs() as i32;
            hud.weather_text = Some(format!("{cond}, Wind {mph} mph"));
        }

        if flags.sextant {
            let idx = usize::from(self.weather_events.moon_phase) % MOON_PHASE_NAMES.len();
            hud.moon_phase_text = Some(MOON_PHASE_NAMES[idx].to_string());
        }

        if flags.fishermans_pocket_guide {
            let mut best_pole = 0i32;
            let mut best_bait = 0i32;
            for item in self
                .player
                .inventory
                .slots
                .iter()
                .chain(self.player.inventory.void_vault.iter())
            {
                if item.is_empty() {
                    continue;
                }
                if let Some(row) = u16::try_from(item.id.0).ok().and_then(lookup_catalog_item) {
                    best_pole = best_pole.max(i32::from(row.fishing_pole));
                    best_bait = best_bait.max(i32::from(row.bait));
                }
            }
            let power = calculate_fishing_power(&FishingPowerInputs {
                pole_power: best_pole,
                bait_power: best_bait,
                pool_tiles: 300,
                liquid: FishingLiquid::Water,
                is_raining: self.weather_events.is_raining(),
                is_daytime: self.is_daytime,
                game_time: self.world_header.game_time,
            });
            hud.fishing_power_text = Some(format!("Fishing Power: {power}%"));
        }

        if flags.metal_detector {
            hud.metal_detector_text = Some(match self.scan_metal_detector_treasure() {
                Some(label) => format!("{label} nearby!"),
                None => "No treasure nearby".to_string(),
            });
        }

        if flags.stopwatch {
            let mph = (self
                .player
                .body
                .velocity
                .x
                .hypot(self.player.body.velocity.y)
                * 5.1)
                .round() as u32;
            hud.stopwatch_text = Some(format!("{mph} mph"));
        }

        if flags.dps_meter {
            let dps = self.live_dps();
            hud.dps_text = Some(format!("{dps} DPS"));
        }

        if flags.tally_counter {
            hud.tally_text = Some(match self.last_killed_npc {
                Some(npc_id) => {
                    let name = i16::try_from(npc_id.0)
                        .ok()
                        .and_then(lookup_catalog_npc)
                        .map_or("Enemy", |r| r.name);
                    let kills = self.bestiary.kill_count(npc_id);
                    format!("{name}: {kills}")
                }
                None => "Kill count unavailable".to_string(),
            });
        }

        if flags.lifeform_analyzer {
            let mut best_rare: Option<(u8, String)> = None;
            let max_dist_sq = 1600.0_f32 * 1600.0_f32;
            for npc in &self.entities.npcs {
                if !npc.active || npc.hp <= 0 {
                    continue;
                }
                if npc.body.center().distance_squared(player_center) > max_dist_sq {
                    continue;
                }
                let rarity = if npc.boss {
                    100
                } else {
                    match npc.npc_type.0 {
                        195 | 196 | 45 | 172 | 85 | 473..=475 | 661 | 374 => 90, // Nymph, Tim, Rune Wizard, Mimics, Lacewing, Truffle Worm
                        442..=448 | 539 | 592 | 601 | 605 | 613 | 627 => 80,     // Gold Critters
                        105 | 106 | 123 | 354 | 376 | 579 | 368 | 453 => 70, // Bound / Rare NPCs
                        -4 | 653..=655 | 677 => 65, // Pinky, Lava Critters, Shimmerfly
                        _ if terraria_entities::prelude::critter_npc_to_item(
                            npc.npc_type.0 as i16,
                        )
                        .is_some() =>
                        {
                            30
                        }
                        _ => 0,
                    }
                };
                if rarity > 0
                    && best_rare
                        .as_ref()
                        .is_none_or(|(best_r, _)| rarity > *best_r)
                {
                    let label = if !npc.name.is_empty() {
                        npc.name.clone()
                    } else {
                        i16::try_from(npc.npc_type.0)
                            .ok()
                            .and_then(lookup_catalog_npc)
                            .map_or_else(
                                || format!("NPC #{}", npc.npc_type.0),
                                |r| r.name.to_string(),
                            )
                    };
                    best_rare = Some((rarity, label));
                }
            }
            hud.lifeform_text = Some(match best_rare {
                Some((_, name)) => format!("{name} detected!"),
                None => "No rare creatures".to_string(),
            });
        }

        if flags.radar {
            let max_dist_sq = 1600.0_f32 * 1600.0_f32;
            let count = self
                .entities
                .npcs
                .iter()
                .filter(|n| {
                    n.active
                        && n.hp > 0
                        && !n.friendly
                        && !n.town_npc
                        && n.body.center().distance_squared(player_center) <= max_dist_sq
                })
                .count();
            hud.radar_text = Some(match count {
                0 => "No enemies nearby".to_string(),
                1 => "1 enemy nearby".to_string(),
                k => format!("{k} enemies nearby"),
            });
        }

        if flags.depth_meter {
            let surface_y = if self.world_header.surface_layer > 0.0 {
                self.world_header.surface_layer as i32
            } else {
                (self.world.height_tiles as i32 / 3).max(50)
            };
            let rock_y = if self.world_header.rock_layer > 0.0 {
                self.world_header.rock_layer as i32
            } else {
                (self.world.height_tiles as i32 / 2).max(surface_y + 20)
            };
            let space_y = (surface_y - 150).max(((self.world.height_tiles as f32) * 0.08) as i32);
            let layer = if is_underworld(&self.world, p_tile) {
                "Underworld"
            } else if p_tile.y >= rock_y {
                "Cavern"
            } else if p_tile.y >= surface_y {
                "Underground"
            } else if p_tile.y < space_y {
                "Space"
            } else {
                "Surface"
            };
            let feet = (surface_y - p_tile.y) * 2;
            hud.depth_text = Some(if feet == 0 {
                format!("Level {layer}")
            } else {
                format!("{}' {layer}", feet.abs())
            });
        }

        if flags.compass {
            let center_x = (self.world.width_tiles as i32) / 2;
            let dx_feet = (p_tile.x - center_x) * 2;
            hud.compass_text = Some(if dx_feet == 0 {
                "Center".to_string()
            } else if dx_feet > 0 {
                format!("{dx_feet}' East")
            } else {
                format!("{}' West", -dx_feet)
            });
        }

        Some(hud)
    }

    /// Swings a Bug Net (`1991` Regular, `3183` Golden, `4821` Lavaproof) to capture a nearby
    /// critter NPC, adding the captured critter item to inventory and removing the NPC.
    pub fn try_use_bug_net(&mut self, item_id: ItemId) -> Option<ItemId> {
        let net = BugNetKind::from_item_id(u16::try_from(item_id.0).ok()?)?;
        let reach = match net {
            BugNetKind::Golden => 96.0_f32,
            BugNetKind::Regular | BugNetKind::Lavaproof => 72.0_f32,
        };
        let player_center = self.player.center();
        let mut caught: Option<(usize, ItemId, String, Vec2)> = None;
        let mut needed_lavaproof = false;

        for (idx, npc) in self.entities.npcs.iter().enumerate() {
            if !npc.active || npc.hp <= 0 {
                continue;
            }
            let npc_center = npc.body.center();
            if npc_center.distance(player_center) > reach {
                continue;
            }
            let Ok(npc_i16) = i16::try_from(npc.npc_type.0) else {
                continue;
            };
            match try_catch_critter(net, npc_i16) {
                Ok(captured_u16) => {
                    caught = Some((
                        idx,
                        ItemId(i32::from(captured_u16)),
                        npc.name.clone(),
                        npc_center,
                    ));
                    break;
                }
                Err(CatchError::RequiresLavaproofNet) => {
                    needed_lavaproof = true;
                }
                Err(CatchError::NotCatchable) => {}
            }
        }

        if let Some((idx, captured_id, name, pos)) = caught {
            self.entities.npcs[idx].active = false;
            self.entities.npcs[idx].hp = 0;
            self.entities.npcs[idx].despawned_without_loot = true;
            self.entities.npcs.retain(|n| n.active);

            let max_stack = self
                .item_registry
                .get(captured_id)
                .map_or(9999, |d| d.max_stack.max(1));
            if let Some(leftover) = self
                .player
                .inventory
                .add_item(Item::new(captured_id, 1), max_stack)
            {
                self.entities.spawn_dropped_item(
                    leftover,
                    self.player.body.position,
                    Vec2::new(0.0, -2.0),
                );
            }
            self.audio.play(SoundId::Pickup);
            self.particles
                .emit_liquid_splash(pos, ParticleKind::ShimmerSparkle, 6);
            self.combat_text.spawn_status(
                pos,
                format!("Caught {name}!"),
                Some([165, 255, 185, 255]),
            );
            return Some(captured_id);
        }

        if needed_lavaproof {
            self.audio.play(SoundId::MenuTick);
            self.combat_text.spawn_status(
                player_center,
                "Needs Lavaproof Net!",
                Some([255, 145, 95, 255]),
            );
        }
        None
    }

    /// Releases a captured critter item from the player's inventory back into the world as a
    /// live catalog critter NPC, consuming 1 item.
    pub fn try_release_critter(&mut self, item_id: ItemId) -> bool {
        let Ok(u16_id) = u16::try_from(item_id.0) else {
            return false;
        };
        let Some(npc_id) = release_critter_item(u16_id) else {
            return false;
        };
        if !self.player.inventory.has_item(item_id, 1) {
            return false;
        }
        let offset_x = match self.player.direction {
            terraria_core::prelude::Direction::Right => 24.0,
            terraria_core::prelude::Direction::Left => -24.0,
        };
        let spawn_pos = WorldPos(self.player.center() + Vec2::new(offset_x, -6.0));
        let entity_id = self.entities.next_entity_id();
        let Some(npc) = Npc::from_catalog(entity_id, npc_id, spawn_pos) else {
            return false;
        };
        let name = npc.name.clone();
        self.player.inventory.consume_item(item_id, 1);
        self.entities.npcs.push(npc);
        self.audio.play(SoundId::ItemSwing);
        self.combat_text
            .spawn_status(spawn_pos.0, name, Some([195, 240, 255, 255]));
        true
    }

    /// Swings a Golf Club (`Driver`, `Iron`, `Wedge`, `Putter`) along `aim_dir`, spawning or
    /// striking [`EngineState::active_golf_ball`].
    pub fn try_swing_golf_club(&mut self, item_id: ItemId, aim_dir: Vec2) -> bool {
        let Some(club) = golf_club_for_item(item_id) else {
            return false;
        };
        let tee_pos = Vec2::new(
            self.player.center().x,
            self.player.body.position.y() + self.player.body.size.y,
        );
        let mut ball = match self.active_golf_ball {
            Some(existing) if !existing.in_cup && !existing.out_of_bounds => existing,
            _ => {
                self.golf_ball_tee_pos = Some(tee_pos);
                GolfBallState::new(tee_pos)
            }
        };
        let dir_x = if aim_dir.x < 0.0 { -1.0 } else { 1.0 };
        let power = aim_dir.length().clamp(0.25, 1.0);
        hit_golf_ball(&mut ball, club, dir_x, power);
        let strokes = ball.strokes;
        let ball_pos = ball.pos;
        self.active_golf_ball = Some(ball);
        self.player.item_animation_ticks = 20;
        self.audio.play(SoundId::ItemSwing);
        self.combat_text.spawn_status(
            ball_pos,
            format!("Stroke {strokes}"),
            Some([220, 255, 195, 255]),
        );
        true
    }

    /// Resolves the [`GolfSurface`] underneath world coordinate `pos`.
    fn golf_surface_at(&self, pos: Vec2) -> GolfSurface {
        let tile_pos = WorldPos(pos + Vec2::new(0.0, 2.0)).to_tile_pos();
        let Some(tile) = self.world.get_tile(tile_pos) else {
            return GolfSurface::Fairway;
        };
        if tile.liquid_type == LiquidType::Water as u8 && tile.liquid_amount >= 32 {
            return GolfSurface::Water;
        }
        if !tile.is_active() {
            return GolfSurface::Fairway;
        }
        match tile.tile_id {
            477 | 492 | 494 => GolfSurface::Fairway,
            53 | 112 | 116 | 234 => GolfSurface::Sand,
            1 | 30 | 38 | 41 | 43 | 44 | 118..=122 | 191 | 381 => GolfSurface::Hard,
            _ => GolfSurface::Rough,
        }
    }

    /// Locates the nearest placed Golf Hole (`Tile 476`) or Golf Cup Flag (`Tile 493`) within
    /// `±80` tiles X, `±32` tiles Y of `ball_pos`.
    fn find_nearby_golf_cup(&self, ball_pos: Vec2) -> Option<Vec2> {
        let center = WorldPos(ball_pos).to_tile_pos();
        let w = self.world.width_tiles as i32;
        let h = self.world.height_tiles as i32;
        if w <= 0 || h <= 0 {
            return None;
        }
        let min_x = (center.x - 80).clamp(0, w - 1);
        let max_x = (center.x + 80).clamp(0, w - 1);
        let min_y = (center.y - 32).clamp(0, h - 1);
        let max_y = (center.y + 32).clamp(0, h - 1);

        let mut best: Option<(f32, Vec2)> = None;
        for cy in (min_y / 32)..=(max_y / 32) {
            for cx in (min_x / 32)..=(max_x / 32) {
                let Some(chunk_arc) = self
                    .world
                    .get_chunk(terraria_core::prelude::ChunkPos::new(cx, cy))
                else {
                    continue;
                };
                let chunk = chunk_arc.read();
                for y in min_y.max(cy * 32)..=max_y.min(cy * 32 + 31) {
                    let ly = (y - cy * 32) as usize;
                    for x in min_x.max(cx * 32)..=max_x.min(cx * 32 + 31) {
                        let lx = (x - cx * 32) as usize;
                        let t = chunk.get_tile(lx, ly);
                        if t.is_active() && matches!(t.tile_id, 476 | 493) {
                            let cup_world = Vec2::new(
                                (x as f32 + 0.5) * TILE_SIZE,
                                (y as f32 + 0.5) * TILE_SIZE,
                            );
                            let d_sq = cup_world.distance_squared(ball_pos);
                            if best.is_none_or(|(best_d, _)| d_sq < best_d) {
                                best = Some((d_sq, cup_world));
                            }
                        }
                    }
                }
            }
        }
        best.map(|(_, pos)| pos)
    }

    /// Steps [`EngineState::active_golf_ball`] by one simulation tick and records completed holes
    /// into [`EngineState::golf_tracker`].
    pub fn step_active_golf_ball(&mut self) {
        let Some(mut ball) = self.active_golf_ball else {
            return;
        };
        if ball.in_cup || ball.out_of_bounds {
            return;
        }
        let surface = self.golf_surface_at(ball.pos);
        let tee_origin = self.golf_ball_tee_pos.unwrap_or(ball.pos);
        let cup_pos = self
            .find_nearby_golf_cup(ball.pos)
            .unwrap_or_else(|| Vec2::new(ball.pos.x + 10_000.0, tee_origin.y));
        step_golf_ball(
            &mut ball,
            1.0,
            self.weather_events.wind_speed,
            surface,
            cup_pos,
        );
        if ball.in_cup {
            let distance_tiles = (cup_pos.distance(tee_origin) / TILE_SIZE).max(1.0);
            let pts = self.golf_tracker.record_hole(distance_tiles, ball.strokes);
            self.audio.play(SoundId::Coins);
            let msg = if ball.strokes == 1 {
                format!("Hole in One! (+{pts} Golf Score)")
            } else {
                format!("Sunk in {} strokes! (+{pts} Golf Score)", ball.strokes)
            };
            self.combat_text.spawn_status(
                cup_pos,
                format!("+{pts} Golf"),
                Some([255, 235, 110, 255]),
            );
            self.announcements.push_event(msg);
            self.particles
                .emit_liquid_splash(cup_pos, ParticleKind::ShimmerSparkle, 12);
        }
        self.active_golf_ball = Some(ball);
    }

    /// Pets a nearby Town Pet or Town Slime (`NPCID 637, 638, 656, 670, 678..=684`),
    /// emitting [`EmoteKind::Heart`] and posting a happiness announcement.
    pub fn pet_nearby_town_pet(&mut self) -> Option<PetInteractionResult> {
        let player_center = self.player.center();
        let mut found_kind: Option<TownPetKind> = None;

        // 1. Check live Town Pet / Town Slime NPC entities within 96px
        for npc in &self.entities.npcs {
            if !npc.active || npc.hp <= 0 {
                continue;
            }
            if npc.body.center().distance(player_center) > 96.0 {
                continue;
            }
            if let Some(kind) = i16::try_from(npc.npc_type.0)
                .ok()
                .and_then(TownPetKind::from_npc_id)
            {
                self.town_pets.unlock(kind);
                found_kind = Some(kind);
                break;
            }
        }

        // 2. Fallback: check housed Town Pets near player's current tile (within 6 tiles)
        if found_kind.is_none() {
            let p_tile = WorldPos(player_center).to_tile_pos();
            for (&kind, &home) in &self.town_pets.housed {
                if (home.x - p_tile.x).abs() <= 6 && (home.y - p_tile.y).abs() <= 6 {
                    found_kind = Some(kind);
                    break;
                }
            }
        }

        let kind = found_kind?;
        let result = self.town_pets.pet_interaction(kind)?;
        self.trigger_emote(EmoteKind::Heart);
        self.announcements
            .push_event(format!("{}: {}", kind.display_name(), result.flavor_text));
        self.particles.emit_liquid_splash(
            player_center + Vec2::new(0.0, -16.0),
            ParticleKind::ShimmerSparkle,
            6,
        );
        Some(result)
    }

    /// Starts an authoritative Terraria 1.4.5.0 (`"Terraria315"`) TCP compatibility server
    /// backed directly by `self.world`, returning its bound socket address.
    pub fn start_terraria_compat_server(
        &mut self,
        bind_addr: &str,
        password: Option<String>,
    ) -> Result<std::net::SocketAddr, SessionError> {
        let max_tiles_x = i16::try_from(self.world.width_tiles).unwrap_or(i16::MAX);
        let max_tiles_y = i16::try_from(self.world.height_tiles).unwrap_or(i16::MAX);
        let spawn_tile = if self.world_header.spawn_tile.x > 0 || self.world_header.spawn_tile.y > 0
        {
            self.world_header.spawn_tile
        } else {
            self.spawn_pos.to_tile_pos()
        };
        let config = TerrariaCompatServerConfig {
            world_name: if self.world_header.world_name.is_empty() {
                "HorizonWorld".to_string()
            } else {
                self.world_header.world_name.clone()
            },
            world_id: self.world_header.world_id,
            max_tiles_x,
            max_tiles_y,
            spawn_x: i16::try_from(spawn_tile.x).unwrap_or(max_tiles_x / 2),
            spawn_y: i16::try_from(spawn_tile.y).unwrap_or(max_tiles_y / 3),
            game_mode: self.world_header.game_mode.clamp(0, 3) as u8,
            password,
            max_players: 8,
        };
        let server = TerrariaCompatServer::bind(bind_addr, config, Arc::clone(&self.world))?;
        let local_addr = server.local_addr();
        self.terraria_compat_server = Some(server);
        Ok(local_addr)
    }

    /// Connects to a Terraria 1.4.5.0 (`"Terraria315"`) server over TCP, synchronizes `WorldData(7)`
    /// and Deflate-compressed `TileSection(10)` blocks into `self.world`, and returns the assigned
    /// player slot index.
    pub fn connect_terraria_compat_client(
        &mut self,
        addr: &str,
        password: Option<&str>,
    ) -> Result<u8, SessionError> {
        let (client, handshake) = TerrariaCompatClient::connect(addr, &self.player.name, password)?;
        if let TerrariaPacket::WorldData {
            time,
            day_and_moon_info,
            moon_phase,
            max_tiles_x,
            max_tiles_y,
            spawn_x,
            spawn_y,
            world_surface,
            rock_layer,
            world_id,
            world_name,
            game_mode,
            ..
        } = handshake.world_data
        {
            let w = usize::try_from(max_tiles_x.max(16)).unwrap_or(128);
            let h = usize::try_from(max_tiles_y.max(16)).unwrap_or(64);
            if self.world.width_tiles != w || self.world.height_tiles != h {
                self.world = Arc::new(WorldMap::new(w, h));
                self.minimap = terraria_core::minimap::Minimap::new(w, h);
            }
            self.world_header.world_name = world_name;
            self.world_header.world_id = world_id;
            self.world_header.max_tiles_x = i32::from(max_tiles_x);
            self.world_header.max_tiles_y = i32::from(max_tiles_y);
            self.world_header.spawn_tile = TilePos::new(i32::from(spawn_x), i32::from(spawn_y));
            self.world_header.surface_layer = f64::from(world_surface);
            self.world_header.rock_layer = f64::from(rock_layer);
            self.world_header.game_mode = i32::from(game_mode);
            self.world_header.game_time = f64::from(time);
            self.world_header.is_day = (day_and_moon_info & 0x01) != 0;
            self.world_header.moon_phase = i32::from(moon_phase);
            self.is_daytime = self.world_header.is_day;
            self.weather_events.moon_phase = moon_phase % 8;
            self.spawn_pos = WorldPos::new(
                f32::from(spawn_x) * TILE_SIZE,
                (f32::from(spawn_y) - 3.0) * TILE_SIZE,
            );
            self.place_player_at_spawn();
            self.sync_world_rules();
        }
        for section in &handshake.tile_sections {
            section.apply_to_world_map(&self.world);
        }
        self.has_selected_world = true;
        self.terraria_compat_client = Some(client);
        Ok(handshake.player_index)
    }

    /// Non-blockingly polls incoming Terraria 1.4.5.0 (`"Terraria315"`) packets from
    /// [`EngineState::terraria_compat_client`] and applies world tile/liquid/paint/emote updates.
    pub fn poll_terraria_compat_client(&mut self) -> usize {
        let packets = match self
            .terraria_compat_client
            .as_mut()
            .map(TerrariaCompatClient::poll_packets)
        {
            Some(Ok(pkts)) => pkts,
            _ => return 0,
        };
        let count = packets.len();
        for pkt in packets {
            match pkt {
                TerrariaPacket::TileSection { .. } => {
                    if let Ok(block) = TileSectionBlock::from_packet(&pkt) {
                        block.apply_to_world_map(&self.world);
                    }
                }
                TerrariaPacket::TileManipulation {
                    action,
                    tile_x,
                    tile_y,
                    flags1,
                    ..
                } => {
                    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
                    if let Some(mut tile) = self.world.get_tile(pos) {
                        match action {
                            0 | 4 if flags1 == 0 => {
                                tile.set_active(false);
                                tile.tile_id = 0;
                            }
                            1 | 21 => {
                                tile.set_active(true);
                                tile.tile_id = flags1.max(0) as u16;
                            }
                            2 if flags1 == 0 => tile.wall_id = 0,
                            3 | 22 => tile.wall_id = flags1.max(0) as u16,
                            _ => {}
                        }
                        self.world.set_tile(pos, tile);
                    }
                }
                TerrariaPacket::LiquidUpdate {
                    tile_x,
                    tile_y,
                    liquid_amount,
                    liquid_type,
                } => {
                    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
                    if let Some(mut tile) = self.world.get_tile(pos) {
                        tile.liquid_amount = liquid_amount;
                        tile.liquid_type = liquid_type;
                        self.world.set_tile(pos, tile);
                    }
                }
                TerrariaPacket::SyncTilePaintOrCoating {
                    tile_x,
                    tile_y,
                    color,
                    coat_type,
                } => {
                    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
                    if let Some(mut tile) = self.world.get_tile(pos) {
                        match coat_type {
                            0 => tile.tile_color = color,
                            1 => tile.set_fullbright_block(color != 0),
                            2 => tile.set_invisible_block(color != 0),
                            _ => {}
                        }
                        self.world.set_tile(pos, tile);
                    }
                }
                TerrariaPacket::SyncWallPaintOrCoating {
                    tile_x,
                    tile_y,
                    color,
                    coat_type,
                } => {
                    let pos = TilePos::new(i32::from(tile_x), i32::from(tile_y));
                    if let Some(mut tile) = self.world.get_tile(pos) {
                        match coat_type {
                            0 => tile.wall_color = color,
                            1 => tile.set_fullbright_wall(color != 0),
                            2 => tile.set_invisible_wall(color != 0),
                            _ => {}
                        }
                        self.world.set_tile(pos, tile);
                    }
                }
                TerrariaPacket::SyncEmoteBubble {
                    details: Some(details),
                    ..
                } => {
                    let kind = EmoteKind::ALL[usize::from(details.emote) % EmoteKind::ALL.len()];
                    self.active_emote = Some(kind);
                    self.active_emote_ticks = details.lifetime_ticks.max(1);
                }
                TerrariaPacket::SyncEmoteBubble { details: None, .. } => {
                    self.active_emote = None;
                    self.active_emote_ticks = 0;
                }
                TerrariaPacket::NetModules { module_id, data } if module_id == NET_MODULE_TEXT => {
                    if let Ok((_author, msg, _rgb)) = decode_server_chat_module(&data) {
                        self.announcements.push_event(msg.text);
                    }
                }
                _ => {}
            }
        }
        count
    }

    // =========================================================================
    // Pass 4: Universal 6,144-Item Dispatcher, Sandbox Mechanics, Bed Sleep,
    //         and Live Renderer View Builders
    // =========================================================================

    /// Universal Terraria 1.4.5.0 item-use dispatcher covering all `6,144` canonical items.
    ///
    /// Resolves action classification (`classify_item_action`), exact use style and
    /// `SoundID.Item{n}` (`resolve_item_use_profile`), ammunition compatibility & stat
    /// bonuses (`find_matching_ammo_slot`), mana consumption, atomic multi-tile placement &
    /// breaking (`place_multi_tile_object` / `break_multi_tile_object`), Pot loot, Herb
    /// harvesting, consumables, mounts, pets, Bug Nets, and Golf Clubs.
    pub fn dispatch_universal_item_use(
        &mut self,
        item_id: ItemId,
        cursor_world: WorldPos,
        target_tile: TilePos,
        in_reach: bool,
        tick_number: u64,
    ) -> UniversalItemUseOutcome {
        let Ok(raw_id) = u16::try_from(item_id.0) else {
            return UniversalItemUseOutcome::unused(ItemActionKind::Generic);
        };
        let action = classify_item_action(raw_id);
        let profile = resolve_item_use_profile(raw_id);
        let cat = lookup_catalog_item(raw_id);
        let anim_ticks = cat.map_or(16, |c| c.use_animation.max(c.use_time)).max(12);
        let use_cd = u32::from(cat.map_or(16, |c| c.use_time.max(4)));
        let sound_style = if profile.use_sound_item > 0 {
            profile.use_sound_item
        } else {
            1
        };

        let player_center = self.player.center();
        let aim_dir = multiplayer_combat::aim_from_cursor(cursor_world.0, player_center);
        let mode = match self.world_header.game_mode {
            1 => 1,
            2 => 2,
            _ => 0,
        };

        // Staff of Regrowth (213) & Axe of Regrowth (5295): harvest herbs with bonus yield
        if matches!(raw_id, 213 | 5295)
            && in_reach
            && self
                .world
                .get_tile(target_tile)
                .is_some_and(|t| t.is_active() && matches!(t.tile_id, 82..=84))
            && self.handle_herb_harvest(target_tile, item_id).is_some()
        {
            self.player
                .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
            self.player.item_animation_ticks = u32::from(anim_ticks);
            self.audio.play_sound_id_styled(2, u16::from(sound_style));
            return UniversalItemUseOutcome {
                used: true,
                action,
                cooldown_ticks: use_cd,
                use_style: profile.use_style,
                use_sound_item: sound_style,
                ..UniversalItemUseOutcome::unused(action)
            };
        }

        match action {
            ItemActionKind::MeleeWeapon {
                damage,
                knockback,
                shoot,
                shoot_speed,
            } => {
                if cat.is_some_and(|c| c.consumable())
                    && !self.player.inventory.consume_item(item_id, 1)
                {
                    return UniversalItemUseOutcome::unused(action);
                }
                self.player.direction = multiplayer_combat::aim_direction(aim_dir);
                self.melee_swing_item = Some(item_id);
                let melee_anim = PlayerController::effective_melee_animation_time(
                    &self.player,
                    u32::from(anim_ticks),
                );
                let melee_cd = PlayerController::effective_melee_use_time(&self.player, use_cd);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = melee_anim;
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                let swing_center = WorldPos(player_center + aim_dir * 24.0);
                let _ = self.slash_cuttable_tiles_in_swing(swing_center, 28.0);

                let spawned_projectile = if shoot > 0 {
                    let scaled_dmg = ((damage.max(1) as f32)
                        * self.player.melee_damage_multiplier())
                    .round() as i32;
                    let speed = if shoot_speed > 0.5 { shoot_speed } else { 10.0 };
                    Some(self.spawn_universal_player_projectile(
                        ProjectileId(i32::from(shoot)),
                        aim_dir * speed,
                        scaled_dmg.max(1),
                        knockback,
                    ))
                } else {
                    None
                };

                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: melee_cd,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    spawned_projectile,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::RangedWeapon {
                damage,
                knockback,
                shoot,
                shoot_speed,
                use_ammo,
            } => {
                let ammo_class = normalize_weapon_ammo_class(raw_id, use_ammo);
                let (
                    consumed_ammo_slot,
                    resolved_ammo,
                    final_proj,
                    final_dmg,
                    final_speed,
                    final_kb,
                ) = if ammo_class > 0 {
                    let Some((slot_idx, resolved)) =
                        find_matching_ammo_slot(&self.player.inventory, ammo_class)
                    else {
                        return UniversalItemUseOutcome {
                            used: false,
                            action,
                            cooldown_ticks: 10,
                            use_style: profile.use_style,
                            use_sound_item: sound_style,
                            ..UniversalItemUseOutcome::unused(action)
                        };
                    };
                    if !resolved.is_endless() {
                        consume_flat_inventory_slot(&mut self.player.inventory, slot_idx, 1);
                    }
                    let proj_i16 = if resolved.projectile_id > 0 {
                        resolved.projectile_id
                    } else if shoot > 0 {
                        shoot
                    } else {
                        1
                    };
                    let raw_dmg = (damage.max(0) + resolved.bonus_damage).max(1);
                    let mult = if ammo_class == AMMO_ARROW {
                        self.player.ranged_arrow_damage_multiplier()
                    } else {
                        self.player.ranged_damage_multiplier()
                    };
                    let total_dmg = ((raw_dmg as f32) * mult).round() as i32;
                    let total_speed = (shoot_speed.max(6.0) + resolved.bonus_speed).max(4.0);
                    let total_kb = (knockback + resolved.knockback_bonus).max(0.0);
                    (
                        Some(slot_idx),
                        Some(resolved),
                        proj_i16,
                        total_dmg.max(1),
                        total_speed,
                        total_kb,
                    )
                } else {
                    if cat.is_some_and(|c| c.consumable())
                        && !self.player.inventory.consume_item(item_id, 1)
                    {
                        return UniversalItemUseOutcome::unused(action);
                    }
                    let proj_i16 = if shoot > 0 { shoot } else { 1 };
                    let total_dmg = ((damage.max(1) as f32)
                        * self.player.ranged_damage_multiplier())
                    .round() as i32;
                    let total_speed = if shoot_speed > 0.5 { shoot_speed } else { 9.0 };
                    (
                        None,
                        None,
                        proj_i16,
                        total_dmg.max(1),
                        total_speed,
                        knockback,
                    )
                };

                self.player.direction = multiplayer_combat::aim_direction(aim_dir);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));

                let spawned_id = self.spawn_universal_player_projectile(
                    ProjectileId(i32::from(final_proj)),
                    aim_dir * final_speed,
                    final_dmg,
                    final_kb,
                );

                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    spawned_projectile: Some(spawned_id),
                    consumed_ammo_slot,
                    resolved_ammo,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::MagicWeapon {
                damage,
                knockback,
                shoot,
                shoot_speed,
                mana,
            } => {
                let effective_mana = if raw_id == 127 && self.player.inventory.space_gun_free_mana()
                {
                    0
                } else {
                    i32::from(mana.max(0))
                };
                if effective_mana > 0 && !self.player.consume_mana(effective_mana) {
                    return UniversalItemUseOutcome {
                        used: false,
                        action,
                        cooldown_ticks: 12,
                        use_style: profile.use_style,
                        use_sound_item: sound_style,
                        ..UniversalItemUseOutcome::unused(action)
                    };
                }

                self.player.direction = multiplayer_combat::aim_direction(aim_dir);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));

                let proj_i16 = if shoot > 0 { shoot } else { 15 };
                let scaled_dmg =
                    ((damage.max(1) as f32) * self.player.magic_damage_multiplier()).round() as i32;
                let speed = if shoot_speed > 0.5 { shoot_speed } else { 8.5 };
                let spawned_id = self.spawn_universal_player_projectile(
                    ProjectileId(i32::from(proj_i16)),
                    aim_dir * speed,
                    scaled_dmg.max(1),
                    knockback,
                );

                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    spawned_projectile: Some(spawned_id),
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::SummonWeapon {
                damage,
                knockback,
                shoot,
                shoot_speed,
                mana,
            } => {
                if MinionKind::from_item_id(item_id).is_some() {
                    if self.try_use_summon_staff(item_id, cursor_world) {
                        self.player
                            .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                        self.audio.play_sound_id_styled(2, u16::from(sound_style));
                        return UniversalItemUseOutcome {
                            used: true,
                            action,
                            cooldown_ticks: use_cd.max(16),
                            use_style: profile.use_style,
                            use_sound_item: sound_style,
                            spawned_projectile: (shoot > 0)
                                .then_some(ProjectileId(i32::from(shoot))),
                            ..UniversalItemUseOutcome::unused(action)
                        };
                    }
                    return UniversalItemUseOutcome::unused(action);
                }
                if whip_weapon_stats(item_id).is_some() {
                    if let Some(cd) = self.try_use_whip(item_id, cursor_world, mode) {
                        self.player
                            .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                        self.audio.play_sound_id_styled(2, u16::from(sound_style));
                        return UniversalItemUseOutcome {
                            used: true,
                            action,
                            cooldown_ticks: cd,
                            use_style: profile.use_style,
                            use_sound_item: sound_style,
                            spawned_projectile: (shoot > 0)
                                .then_some(ProjectileId(i32::from(shoot))),
                            ..UniversalItemUseOutcome::unused(action)
                        };
                    }
                    return UniversalItemUseOutcome::unused(action);
                }
                if mana > 0 && !self.player.consume_mana(i32::from(mana)) {
                    return UniversalItemUseOutcome {
                        used: false,
                        action,
                        cooldown_ticks: 12,
                        use_style: profile.use_style,
                        use_sound_item: sound_style,
                        ..UniversalItemUseOutcome::unused(action)
                    };
                }
                self.player.direction = multiplayer_combat::aim_direction(aim_dir);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));

                let spawned_projectile = if shoot > 0 {
                    let mult = self.player.summon_damage_multiplier_with_difficulty(mode);
                    let scaled_dmg = ((damage.max(1) as f32) * mult).round() as i32;
                    let speed = if shoot_speed > 0.5 { shoot_speed } else { 8.0 };
                    Some(self.spawn_universal_player_projectile(
                        ProjectileId(i32::from(shoot)),
                        aim_dir * speed,
                        scaled_dmg.max(1),
                        knockback,
                    ))
                } else {
                    None
                };

                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    spawned_projectile,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::PlaceTile {
                tile_id,
                place_style,
            } => {
                if !in_reach || !self.player.inventory.has_item(item_id, 1) {
                    return UniversalItemUseOutcome::unused(action);
                }
                let (fw, fh) = tile_object_footprint(tile_id);
                let is_multi_or_styled = fw > 1
                    || fh > 1
                    || place_style > 0
                    || lookup_tile_object(tile_id).is_some_and(|o| o.width > 1 || o.height > 1);

                let (placed, already_consumed) = if is_multi_or_styled {
                    (
                        place_multi_tile_object(&self.world, target_tile, tile_id, place_style),
                        false,
                    )
                } else if TileInteractionManager::can_place_tile(
                    &self.world,
                    target_tile,
                    TileId(tile_id),
                    self.player.body.position,
                    self.player.body.size,
                ) {
                    TileInteractionManager::place_tile(&self.world, target_tile, TileId(tile_id));
                    (true, false)
                } else {
                    (
                        self.try_block_swap_at(target_tile, item_id, TileId(tile_id), tick_number),
                        true,
                    )
                };

                if !placed {
                    return UniversalItemUseOutcome::unused(action);
                }

                if is_multi_or_styled && matches!(tile_id, 21 | 467) {
                    let already_exists = self
                        .chests
                        .iter()
                        .any(|c| c.x == target_tile.x && c.y == target_tile.y);
                    if !already_exists {
                        self.chests.push(terraria_world_format::Chest {
                            x: target_tile.x,
                            y: target_tile.y,
                            name: "Chest".to_string(),
                            items: [terraria_world_format::ChestItem::EMPTY; 40].to_vec(),
                        });
                    }
                }
                if !already_consumed {
                    let _ = self.player.inventory.consume_item(item_id, 1);
                }
                self.liquid_sim.wake_neighbors(target_tile);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(0, 0);

                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd.clamp(8, 15),
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    placed_multi_tile: is_multi_or_styled.then_some((target_tile, tile_id)),
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::PlaceWall { wall_id } => {
                if !in_reach || !self.player.inventory.has_item(item_id, 1) {
                    return UniversalItemUseOutcome::unused(action);
                }
                if !terraria_world::wall_placement::place_wall(
                    &self.world,
                    target_tile,
                    WallId(wall_id),
                ) {
                    return UniversalItemUseOutcome::unused(action);
                }
                let _ = self.player.inventory.consume_item(item_id, 1);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(0, 0);
                self.light_propagator.compute_lighting(
                    &self.world,
                    &self.tile_registry,
                    &mut self.light_map,
                );
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd.clamp(6, 12),
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::Tool { pick, axe, hammer } => {
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = PlayerController::effective_melee_animation_time(
                    &self.player,
                    u32::from(anim_ticks),
                );
                self.melee_swing_item = Some(item_id);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));

                let mut broken_multi_tile = None;
                if in_reach {
                    if let Some(tile) = self.world.get_tile(target_tile).filter(|t| t.is_active()) {
                        let tid = tile.tile_id;
                        if tid == 28 {
                            if self.handle_pot_break(target_tile, tick_number).is_some() {
                                broken_multi_tile = Some((target_tile, tid));
                            }
                        } else if matches!(tid, 82..=84) {
                            let _ = self.handle_herb_harvest(target_tile, item_id);
                        } else if tid == 26 && hammer >= 80 && self.world_header.hard_mode {
                            let _ = self.smash_hardmode_altar(target_tile);
                        } else if tid == 31 && hammer > 0 {
                            let _ = self.try_break_evil_orb(target_tile, i32::from(hammer), false);
                        } else {
                            let (fw, fh) = tile_object_footprint(tid);
                            let min_pick = tile_min_pickaxe_power(tid);
                            if (fw > 1 || fh > 1) && pick >= min_pick && pick > 0 {
                                if let Some((origin, broken_id)) =
                                    break_multi_tile_object(&self.world, target_tile)
                                {
                                    broken_multi_tile = Some((origin, broken_id));
                                    self.close_chest_if_broken_at(target_tile, broken_id);
                                    self.record_mine_particles(target_tile, broken_id, true);
                                    self.liquid_sim.wake_neighbors(target_tile);
                                    self.audio.play_sound_id_styled(0, 0);
                                }
                            } else if let Some((drop_id, drop_count)) =
                                self.tile_interaction.mine_tile(
                                    &self.world,
                                    target_tile,
                                    i32::from(pick),
                                    i32::from(axe),
                                )
                            {
                                self.record_mine_particles(target_tile, tid, true);
                                self.liquid_sim.wake_neighbors(target_tile);
                                self.audio.play_sound_id_styled(0, 0);
                                let drop_pos = WorldPos::new(
                                    target_tile.x as f32 * TILE_SIZE + 2.0,
                                    target_tile.y as f32 * TILE_SIZE + 2.0,
                                );
                                self.entities.spawn_dropped_item(
                                    Item::new(drop_id, drop_count),
                                    drop_pos,
                                    Vec2::new(0.0, -2.5),
                                );
                            }
                        }
                    }
                }
                let swing_center = WorldPos(player_center + aim_dir * 24.0);
                let _ = self.slash_cuttable_tiles_in_swing(swing_center, 24.0);

                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: PlayerController::effective_melee_use_time(
                        &self.player,
                        use_cd.min(12),
                    ),
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    broken_multi_tile,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::ConsumeHeal {
                heal_life,
                potion_sickness,
            } => {
                if (potion_sickness && self.player.has_debuff(Debuff::PotionSickness))
                    || self.player.hp >= self.player.effective_max_hp()
                    || !self.player.inventory.consume_item(item_id, 1)
                {
                    return UniversalItemUseOutcome::unused(action);
                }
                let healed = self.player.restore_health(i32::from(heal_life));
                if potion_sickness {
                    let sickness_ticks = if self.player.inventory.has_accessory(ItemId(535))
                        || self.player.inventory.has_accessory(ItemId(860))
                    {
                        2_700
                    } else {
                        3_600
                    };
                    self.player
                        .apply_debuff(Debuff::PotionSickness, sickness_ticks);
                }
                if healed > 0 {
                    self.combat_text.spawn_heal(self.player.center(), healed);
                }
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd.max(15),
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::ConsumeMana { heal_mana } => {
                if self.player.mana >= self.player.effective_max_mana()
                    || !self.player.inventory.consume_item(item_id, 1)
                {
                    return UniversalItemUseOutcome::unused(action);
                }
                self.player.use_mana_potion(i32::from(heal_mana));
                self.combat_text
                    .spawn_mana(self.player.center(), i32::from(heal_mana));
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd.max(15),
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::ConsumeBuff {
                buff_type,
                buff_time,
            } => {
                if cat.is_some_and(|c| c.consumable())
                    && !self.player.inventory.consume_item(item_id, 1)
                {
                    return UniversalItemUseOutcome::unused(action);
                }
                let duration = buff_time.max(3_600);
                self.player.apply_catalog_buff(buff_type, duration);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: use_cd.max(15),
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::SummonMount { mount_id } => {
                let toggled = if self.try_use_mount_item(item_id) {
                    true
                } else if self.player.active_mount_id == Some(mount_id) {
                    self.player.dismount();
                    true
                } else {
                    self.player.mount_by_id(mount_id).is_some()
                };
                if !toggled {
                    return UniversalItemUseOutcome::unused(action);
                }
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: 20,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::SummonPet { buff_type, shoot } => {
                if is_catalog_light_pet_buff(buff_type) {
                    self.player.light_pet = Some(item_id);
                } else {
                    self.player.vanity_pet = Some(item_id);
                    self.entities
                        .set_vanity_pet(Some(item_id), self.player.body.position);
                }
                if buff_type > 0 {
                    self.player.apply_catalog_buff(buff_type, 18_000);
                }
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: 20,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    spawned_projectile: (shoot > 0).then_some(ProjectileId(i32::from(shoot))),
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::BugNet => {
                let _ = self.try_use_bug_net(item_id);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: true,
                    action,
                    cooldown_ticks: 18,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::GolfClub => {
                let swung = self.try_swing_golf_club(item_id, aim_dir);
                self.player
                    .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                self.player.item_animation_ticks = u32::from(anim_ticks);
                self.audio.play_sound_id_styled(2, u16::from(sound_style));
                UniversalItemUseOutcome {
                    used: swung,
                    action,
                    cooldown_ticks: 20,
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }

            ItemActionKind::Generic => {
                // Handle canonical permanent upgrades and special items that fall under Generic
                let special_used = if raw_id == 29 && self.player.use_life_crystal() {
                    let _ = self.player.inventory.consume_item(item_id, 1);
                    self.combat_text.spawn_heal(self.player.center(), 20);
                    true
                } else if raw_id == 109 && self.player.use_mana_crystal() {
                    let _ = self.player.inventory.consume_item(item_id, 1);
                    self.combat_text.spawn_mana(self.player.center(), 20);
                    true
                } else if raw_id == 1291 {
                    self.try_use_life_fruit()
                } else if shimmer_upgrade_name(item_id).is_some() {
                    self.try_use_shimmer_upgrade(item_id)
                } else if release_critter_item(raw_id).is_some() {
                    self.try_release_critter(item_id)
                } else {
                    false
                };
                if special_used {
                    self.player
                        .begin_item_use_animation(raw_id, profile.use_style, anim_ticks);
                    self.player.item_animation_ticks = u32::from(anim_ticks);
                    self.audio.play_sound_id_styled(2, u16::from(sound_style));
                }
                UniversalItemUseOutcome {
                    used: special_used,
                    action,
                    cooldown_ticks: if special_used { 15 } else { 0 },
                    use_style: profile.use_style,
                    use_sound_item: sound_style,
                    ..UniversalItemUseOutcome::unused(action)
                }
            }
        }
    }

    /// Spawns a friendly player-owned projectile using canonical `ProjectileID` physics defaults.
    fn spawn_universal_player_projectile(
        &mut self,
        proj_id: ProjectileId,
        velocity: Vec2,
        damage: i32,
        knockback: f32,
    ) -> ProjectileId {
        let id = self.entities.next_entity_id();
        let center = self.player.center();
        let mut proj = Projectile::new(
            id,
            proj_id,
            WorldPos::new(center.x, center.y),
            velocity,
            damage.max(1),
        );
        proj.owner_id = EntityId(0);
        proj.friendly = true;
        proj.hostile = false;
        proj.knockback = knockback.max(0.0);
        self.entities.projectiles.push(proj);
        proj_id
    }

    /// Closes an open chest container if one of its 2x2 tiles at `pos` was just broken.
    pub(crate) fn close_chest_if_broken_at(&mut self, pos: TilePos, broken_tile_id: u16) {
        if !matches!(broken_tile_id, 21 | 467) {
            return;
        }
        if let Some(open_idx) = self.open_chest_idx {
            let broken_is_open = self.chests.get(open_idx).is_some_and(|c| {
                (c.x == pos.x || c.x + 1 == pos.x) && (c.y == pos.y || c.y + 1 == pos.y)
            });
            if broken_is_open {
                self.sync_open_chest_to_state();
                self.open_chest_idx = None;
            }
        }
    }

    // -------------------------------------------------------------------------
    // Sandbox Mechanics: Extractinator, Pots + Coin Portal, Herbs, Auras, Beds
    // -------------------------------------------------------------------------

    /// Processes one held item through an Extractinator (`Tile 219`) or Chlorophyte
    /// Extractinator (`Tile 642`), consuming 1 input and granting rolled outputs.
    pub fn try_use_extractinator(
        &mut self,
        tile_pos: TilePos,
        item_id: ItemId,
        tick_number: u64,
    ) -> Option<Vec<(u16, i32)>> {
        let tile = self.world.get_tile(tile_pos).filter(|t| t.is_active())?;
        if !matches!(tile.tile_id, 219 | 642) {
            return None;
        }
        let raw_id = u16::try_from(item_id.0).ok()?;
        if !self.player.inventory.has_item(item_id, 1) {
            return None;
        }
        let is_chlorophyte = tile.tile_id == 642;
        let seed = terraria_items::loot::mix_seed(
            tick_number
                ^ ((tile_pos.x as u64).wrapping_shl(32))
                ^ (tile_pos.y as u64)
                ^ u64::from(raw_id)
                ^ (self.world_header.world_id as u64),
        );
        let outputs = extractinate_item(raw_id, is_chlorophyte, self.world_header.hard_mode, seed)?;
        if !self.player.inventory.consume_item(item_id, 1) {
            return None;
        }

        let spawn_pos = WorldPos::new(
            (tile_pos.x as f32 + 0.5) * TILE_SIZE,
            (tile_pos.y as f32) * TILE_SIZE,
        );
        for &(out_id, qty) in &outputs {
            let item_id_val = ItemId(i32::from(out_id));
            let item = Item::new(item_id_val, qty);
            let leftover_stack = if let Some(leftover) = self.player.inventory.add_item(item, 9999)
            {
                let rem = leftover.stack;
                self.entities
                    .spawn_dropped_item(leftover, spawn_pos, Vec2::new(0.0, -2.5));
                rem
            } else {
                0
            };
            let gained = qty.saturating_sub(leftover_stack);
            if gained > 0 {
                self.spawn_item_pickup_text(item_id_val, gained as u32);
            }
        }
        self.player.begin_item_use_animation(raw_id, 1, 12);
        self.player.item_animation_ticks = 12;
        self.audio.play_sound_id_styled(7, 0); // SoundID.Grab
        self.particles
            .emit_liquid_splash(spawn_pos.0, ParticleKind::ShimmerSparkle, 5);
        Some(outputs)
    }

    /// Collects all live glowing projectiles and queues their dynamic RGB illumination
    /// into [`LightPropagator::add_dynamic_light`] ahead of the next lighting compute pass.
    pub fn inject_projectile_dynamic_lights(&mut self) {
        for (world_pos, intensity, rgb) in self.entities.collect_projectile_lights() {
            self.light_propagator.add_dynamic_light(
                world_pos.to_tile_pos(),
                [rgb[0] * intensity, rgb[1] * intensity, rgb[2] * intensity],
            );
        }
    }

    /// Spawns rarity-colored floating item pickup text above the player using the canonical
    /// Terraria 1.4.5.0 item catalog name and rarity tier (stacking repeated pickups cleanly).
    pub fn spawn_item_pickup_text(&mut self, item_id: ItemId, count: u32) {
        if count == 0 || item_id == ItemId::NONE {
            return;
        }
        let Ok(raw_id) = u16::try_from(item_id.0) else {
            return;
        };
        let (name_owned, rarity) = if let Some(cat) = lookup_catalog_item(raw_id) {
            (cat.name.to_string(), cat.rare)
        } else if let Some(def) = self.item_registry.get(item_id) {
            (def.name.clone(), 0i8)
        } else {
            (format!("Item #{raw_id}"), 0i8)
        };
        self.combat_text.spawn_item_pickup(
            self.player.body.position,
            raw_id,
            &name_owned,
            count,
            rarity,
        );
    }

    /// Returns the most actively damaged world tile and its normalized `0.0..=1.0` mining crack
    /// progress from [`TileInteractionManager::damage_map`] for the 4-stage `TileCracks` overlay.
    pub fn active_mining_crack_progress(&self) -> Option<(TilePos, f32)> {
        let mut best: Option<(TilePos, f32)> = None;
        for (&pos, &damage) in &self.tile_interaction.damage_map {
            if damage <= 0 {
                continue;
            }
            let Some(tile) = self.world.get_tile(pos).filter(|t| t.is_active()) else {
                continue;
            };
            let threshold = (get_tile_hardness(tile.tile_id) * 100.0).max(1.0);
            let progress = (damage as f32 / threshold).clamp(0.0, 1.0);
            if progress <= 0.0 {
                continue;
            }
            let replace = match best {
                None => true,
                Some((best_pos, best_prog)) => {
                    progress > best_prog + f32::EPSILON
                        || ((progress - best_prog).abs() <= f32::EPSILON
                            && (pos.y, pos.x) < (best_pos.y, best_pos.x))
                }
            };
            if replace {
                best = Some((pos, progress));
            }
        }
        best
    }

    /// Cuts all `Main.tileCut` tiles (tall grass, vines, cobwebs, thorns, 2x2 Pots, herbs) inside
    /// the melee/tool swing bounding box centered at `swing_center` with half-extent `reach_px`.
    ///
    /// Breaks cuttable tiles via [`terraria_world::interaction::cut_tiles_in_rect`], triggers full
    /// Pot loot & Coin Portal rolls for every cut `Tile 28`, triggers herb harvest loot for cut
    /// herbs (`82..=84`), and returns every broken `(anchor_pos, tile_id)` pair.
    pub fn slash_cuttable_tiles_in_swing(
        &mut self,
        swing_center: WorldPos,
        reach_px: f32,
    ) -> Vec<(TilePos, u16)> {
        if self.world.width_tiles == 0 || self.world.height_tiles == 0 {
            return Vec::new();
        }
        let r = reach_px.max(0.0);
        let min_x = ((swing_center.x() - r) / TILE_SIZE).floor() as i32;
        let max_x = ((swing_center.x() + r) / TILE_SIZE).floor() as i32;
        let min_y = ((swing_center.y() - r) / TILE_SIZE).floor() as i32;
        let max_y = ((swing_center.y() + r) / TILE_SIZE).floor() as i32;
        let max_wx = self.world.width_tiles as i32 - 1;
        let max_wy = self.world.height_tiles as i32 - 1;
        let min_tile = TilePos::new(min_x.clamp(0, max_wx), min_y.clamp(0, max_wy));
        let max_tile = TilePos::new(max_x.clamp(0, max_wx), max_y.clamp(0, max_wy));

        // Capture herb metadata before cutting so bloom/species drops stay exact after clearing.
        let mut herb_meta: Vec<(TilePos, u16, i16)> = Vec::new();
        for y in min_tile.y..=max_tile.y {
            for x in min_tile.x..=max_tile.x {
                let p = TilePos::new(x, y);
                if let Some(tile) = self.world.get_tile(p) {
                    if tile.is_active() && !tile.is_in_active() && matches!(tile.tile_id, 82..=84) {
                        herb_meta.push((p, tile.tile_id, tile.frame_x));
                    }
                }
            }
        }

        let broken = if let Some(world_mut) = Arc::get_mut(&mut self.world) {
            cut_tiles_in_rect(world_mut, min_tile, max_tile)
        } else {
            let mut shared_broken = Vec::new();
            for y in min_tile.y..=max_tile.y {
                for x in min_tile.x..=max_tile.x {
                    let p = TilePos::new(x, y);
                    let Some(tile) = self.world.get_tile(p) else {
                        continue;
                    };
                    if !tile.is_active() || tile.is_in_active() || !tile_flag_is_cut(tile.tile_id) {
                        continue;
                    }
                    if let Some((anchor, tid)) = break_multi_tile_object(&self.world, p) {
                        shared_broken.push((anchor, tid));
                    }
                }
            }
            shared_broken
        };

        let tick_seed = self.sim_tick_counter;
        let active_tool = self.player.inventory.active_item().id;
        let mut cut_foliage = false;

        for &(pos, tile_id) in &broken {
            if tile_id == 28 {
                let _ = self.emit_pot_break_loot_at(pos, tick_seed);
            } else if matches!(tile_id, 82..=84) {
                let frame_x = herb_meta
                    .iter()
                    .find(|&&(hp, _, _)| hp == pos)
                    .map_or(0, |&(_, _, fx)| fx);
                let _ = self.emit_herb_harvest_at(pos, tile_id, frame_x, active_tool);
            } else {
                self.record_mine_particles(pos, tile_id, true);
                self.liquid_sim.wake_neighbors(pos);
                cut_foliage = true;
            }
        }
        if cut_foliage {
            self.audio.play_sound_id_styled(6, 0); // SoundID.Grass
        }

        broken
    }

    fn emit_pot_break_loot_at(&mut self, origin: TilePos, tick_number: u64) -> PotLootResult {
        let surface_y = if self.world_header.surface_layer > 0.0 {
            self.world_header.surface_layer as i32
        } else {
            250
        };
        let rock_y = if self.world_header.rock_layer > 0.0 {
            self.world_header.rock_layer
        } else {
            (self.world.height_tiles as f64) * 0.45
        };
        let biome = detect_biome(&self.world, origin, f64::from(surface_y), rock_y);
        let seed = terraria_items::loot::mix_seed(
            tick_number
                ^ ((origin.x as u64).wrapping_shl(24))
                ^ (origin.y as u64)
                ^ (self.world_header.world_id as u64),
        );
        let result = roll_pot_loot(
            biome,
            origin.y,
            surface_y,
            self.world_header.hard_mode,
            seed,
        );
        let drop_pos = WorldPos::new(
            (origin.x as f32 + 1.0) * TILE_SIZE,
            (origin.y as f32 + 1.0) * TILE_SIZE,
        );
        for (idx, &(item_id, qty)) in result.items.iter().enumerate() {
            let vx = ((idx as f32) - 0.5) * 0.6;
            self.entities.spawn_dropped_item(
                Item::new(ItemId(i32::from(item_id)), qty),
                drop_pos,
                Vec2::new(vx, -2.8),
            );
        }
        self.record_mine_particles(origin, 28, true);
        self.liquid_sim.wake_neighbors(origin);
        self.audio
            .play_spatial(SoundId::Shatter, drop_pos, self.player.body.position);

        if result.spawn_coin_portal {
            self.audio.play(SoundId::Coins);
            self.particles
                .emit_liquid_splash(drop_pos.0, ParticleKind::ShimmerSparkle, 18);
            self.announcements.push_event("A Coin Portal opened!");
            self.entities.status("A Coin Portal opened!");
        }
        result
    }

    /// Atomically smashes a Pot (`Tile 28`), rolls authentic Terraria loot (including rare
    /// Coin Portals), drops the rolled items, and emits Coin Portal VFX + chat announcement.
    pub fn handle_pot_break(
        &mut self,
        hit_pos: TilePos,
        tick_number: u64,
    ) -> Option<PotLootResult> {
        let tile = self.world.get_tile(hit_pos).filter(|t| t.is_active())?;
        if tile.tile_id != 28 {
            return None;
        }
        let (origin, _) = break_multi_tile_object(&self.world, hit_pos)?;
        Some(self.emit_pot_break_loot_at(origin, tick_number))
    }

    fn emit_herb_harvest_at(
        &mut self,
        tile_pos: TilePos,
        tile_id: u16,
        frame_x: i16,
        tool_item_id: ItemId,
    ) -> (u16, i32, u16, i32) {
        let style = ((frame_x.max(0) / 18) % 7) as u8;
        let kind = match style {
            0 => HerbKind::Daybloom,
            1 => HerbKind::Moonglow,
            2 => HerbKind::Blinkroot,
            3 => HerbKind::Deathweed,
            4 => HerbKind::Waterleaf,
            5 => HerbKind::Fireblossom,
            _ => HerbKind::Shiverthorn,
        };
        let blooming = tile_id == 84
            || is_herb_blooming(
                kind,
                self.is_daytime,
                self.weather_events.rain_intensity > 0.0,
                self.world_header.blood_moon,
                self.world_header.moon_phase.rem_euclid(8) == 0,
                self.world_header.game_time,
            );
        let with_staff = matches!(tool_item_id.0, 213 | 5295);
        let (herb_id, herb_count, seed_id, seed_count) = harvest_herb(kind, blooming, with_staff);

        self.record_mine_particles(tile_pos, 83, true);
        self.audio.play_sound_id_styled(6, 0); // SoundID.Grass

        let drop_pos = WorldPos::new(
            (tile_pos.x as f32 + 0.5) * TILE_SIZE,
            (tile_pos.y as f32 + 0.5) * TILE_SIZE,
        );
        self.entities.spawn_dropped_item(
            Item::new(ItemId(i32::from(herb_id)), herb_count),
            drop_pos,
            Vec2::new(-0.6, -2.4),
        );
        if seed_count > 0 {
            self.entities.spawn_dropped_item(
                Item::new(ItemId(i32::from(seed_id)), seed_count),
                drop_pos,
                Vec2::new(0.6, -2.4),
            );
        }
        (herb_id, herb_count, seed_id, seed_count)
    }

    /// Harvests an alchemical herb (`Tile 82/83/84`), checking real-time bloom conditions and
    /// Staff of Regrowth (`Item 213`) / Axe of Regrowth (`Item 5295`) bonus multipliers.
    pub fn handle_herb_harvest(
        &mut self,
        tile_pos: TilePos,
        tool_item_id: ItemId,
    ) -> Option<(u16, i32, u16, i32)> {
        let mut tile = self.world.get_tile(tile_pos).filter(|t| t.is_active())?;
        if !matches!(tile.tile_id, 82..=84) {
            return None;
        }
        let tile_id = tile.tile_id;
        let frame_x = tile.frame_x;

        tile.set_active(false);
        tile.tile_id = 0;
        tile.frame_x = -1;
        tile.frame_y = -1;
        self.world.set_tile(tile_pos, tile);
        Some(self.emit_herb_harvest_at(tile_pos, tile_id, frame_x, tool_item_id))
    }

    /// Scans within `50` tiles of the player for arena buff stations (Campfire, Heart Lantern,
    /// Star in a Bottle, Bast Statue, Sunflower, Peace/Water/Shadow Candles) and Garden Gnomes.
    ///
    /// Refreshes detected buffs for `120` ticks (2s) on [`PlayerState`] and feeds
    /// `scan.garden_gnome_nearby` directly into [`EngineState::luck_state`] (`+0.2` Luck).
    pub fn refresh_proximity_station_auras(&mut self) -> StationAuraScan {
        let player_tile = WorldPos(self.player.center()).to_tile_pos();
        let scan = scan_nearby_station_buffs(&self.world, player_tile, 50);
        for &buff_id in &scan.buff_ids {
            self.player.apply_catalog_buff(buff_id, 120);
        }
        self.luck_state.garden_gnome_nearby = scan.garden_gnome_nearby;
        self.entities.player_luck = self.luck_state.total_luck();
        scan
    }

    /// Interacts with a placed Bed (`Tile 79`, 4x2 footprint):
    /// - **Outer / foot side** (`col 2..=3` unflipped, or `col 0..=1` flipped): sets persistent
    ///   spawn point override (`player.set_bed_spawn`) and announces `"Spawn point set!"`.
    /// - **Inner / head side** (`col 0..=1` unflipped, or `col 2..=3` flipped): toggles bed sleep
    ///   (`player.enter_bed_sleep` / `player.wake_from_bed`) enabling `5x` time and `1.5x` regen.
    pub fn interact_with_bed(&mut self, tile_pos: TilePos) -> Option<BedInteraction> {
        let tile = self.world.get_tile(tile_pos).filter(|t| t.is_active())?;
        if tile.tile_id != 79 {
            return None;
        }
        let fx = i32::from(tile.frame_x.max(0));
        let fy = i32::from(tile.frame_y.max(0));
        let col = (fx / 18) % 4;
        let row = (fy / 18) % 2;
        let origin = TilePos::new(tile_pos.x - col, tile_pos.y - row);
        let flipped = (fx / 72) % 2 == 1;
        let is_foot_side = if flipped { col < 2 } else { col >= 2 };

        if is_foot_side {
            self.player.set_bed_spawn(origin);
            self.announcements.push_event("Spawn point set!");
            self.entities.status("Spawn point set!");
            self.audio.play(SoundId::MenuTick);
            Some(BedInteraction::SetSpawn(origin))
        } else if self.player.is_sleeping {
            self.player.wake_from_bed();
            self.audio.play(SoundId::MenuTick);
            Some(BedInteraction::WokeUp)
        } else {
            self.player.enter_bed_sleep(origin);
            self.audio.play(SoundId::MenuTick);
            Some(BedInteraction::EnteredSleep(origin))
        }
    }

    // -------------------------------------------------------------------------
    // Live Renderer View Builders (`WorldRenderOptions`)
    // -------------------------------------------------------------------------

    /// Builds [`WeatherVisualState`] for [`WorldRenderOptions`] from live weather, celestial
    /// phase, world event flags, and current player biome.
    pub fn build_weather_visual_state(&self) -> WeatherVisualState {
        WeatherVisualState {
            rain_intensity: self.weather_events.rain_intensity,
            wind_speed: self.weather_events.wind_speed,
            is_snow_biome: self.current_biome == BiomeType::Snow,
            is_sandstorm: self.weather_events.sandstorm_active,
            is_lantern_night: self.weather_events.lantern_night_active,
            is_blood_moon: self.world_header.blood_moon,
            is_eclipse: self.invasion_events.solar_eclipse.active,
            moon_phase: self.world_header.moon_phase.rem_euclid(8) as u8,
            biome_bg_id: biome_background_id(self.current_biome),
        }
    }

    /// Builds [`BossHealthBarView`] for the highest-`max_hp` live boss in [`EntityManager`].
    pub fn build_boss_health_bar_view(&self) -> Option<BossHealthBarView> {
        let mut best: Option<Npc> = None;
        for npc in &self.entities.npcs {
            if !npc.active || npc.hp <= 0 || !is_live_boss_npc(npc) {
                continue;
            }
            let replace = best.as_ref().is_none_or(|b| npc.max_hp > b.max_hp);
            if replace {
                best = Some(npc.clone());
            }
        }
        let mut boss = best.or_else(|| self.entities.boss_hud_snapshot())?;
        // Aggregate Eater of Worlds multi-segment HP pool if present
        if matches!(boss.npc_type.0, 13..=15) {
            let sum_hp: i32 = self
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.encounter == boss.encounter)
                .map(|n| n.hp.max(0))
                .sum();
            if sum_hp > 0 {
                boss.hp = sum_hp;
            }
            if boss.encounter_max_hp > 0 {
                boss.max_hp = boss.encounter_max_hp;
            }
            boss.npc_type = NpcId::EATER_OF_WORLDS_HEAD;
        }

        let npc_id = boss.npc_type.0 as i16;
        let name = lookup_catalog_npc(npc_id)
            .map(|row| row.name.to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| boss.name.clone());
        let (boss_head_id, accent_color) = boss_head_id_and_accent(npc_id);

        Some(BossHealthBarView {
            name,
            hp: boss.hp.max(0) as f32,
            max_hp: boss.max_hp.max(1) as f32,
            boss_head_id,
            accent_color,
        })
    }

    /// Builds [`InvasionBannerView`] whenever an invasion, moon, eclipse, Old One's Army
    /// (including Eternia Crystal HP secondary bar), or Torch God event is active.
    pub fn build_invasion_banner_view(&self) -> Option<InvasionBannerView> {
        match self.invasion_events.active_event() {
            ActiveInvasionKind::OldOnesArmy => {
                let ooa = &self.invasion_events.old_ones_army;
                let max_waves = match ooa.tier {
                    OldOnesArmyTier::Tier1 => 5.0_f32,
                    OldOnesArmyTier::Tier2 | OldOnesArmyTier::Tier3 => 7.0_f32,
                };
                let wave = ooa.wave.max(1);
                let progress = (f32::from(wave) / max_waves).clamp(0.0, 1.0);
                let crystal_pct = if ooa.crystal_max_hp > 0 {
                    (ooa.crystal_hp.max(0) as f32 / ooa.crystal_max_hp as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                return Some(InvasionBannerView {
                    title: "Old One's Army".to_string(),
                    progress_pct: progress * 100.0,
                    wave: Some(wave),
                    secondary_label: Some("Eternia Crystal".to_string()),
                    secondary_pct: Some(crystal_pct * 100.0),
                    accent_color: [0.35, 0.72, 0.96, 1.0],
                });
            }
            ActiveInvasionKind::PirateInvasion => {
                let pct = f32::from(self.invasion_events.pirate.progress_percent());
                return Some(InvasionBannerView {
                    title: "Pirate Invasion".to_string(),
                    progress_pct: pct,
                    wave: None,
                    secondary_label: None,
                    secondary_pct: None,
                    accent_color: [0.92, 0.72, 0.22, 1.0],
                });
            }
            ActiveInvasionKind::SolarEclipse => {
                let pct = ((self.world_header.game_time as f32) / 54_000.0).clamp(0.0, 1.0) * 100.0;
                return Some(InvasionBannerView {
                    title: "Solar Eclipse".to_string(),
                    progress_pct: pct,
                    wave: None,
                    secondary_label: None,
                    secondary_pct: None,
                    accent_color: [0.95, 0.44, 0.14, 1.0],
                });
            }
            ActiveInvasionKind::PumpkinMoon => {
                let pm = &self.invasion_events.pumpkin_moon;
                let wave = pm.wave.max(1);
                let pct = (f32::from(wave)
                    / f32::from(terraria_entities::invasion_events::PumpkinMoon::MAX_WAVE))
                .clamp(0.0, 1.0)
                    * 100.0;
                return Some(InvasionBannerView {
                    title: "Pumpkin Moon".to_string(),
                    progress_pct: pct,
                    wave: Some(wave),
                    secondary_label: None,
                    secondary_pct: None,
                    accent_color: [0.96, 0.52, 0.12, 1.0],
                });
            }
            ActiveInvasionKind::FrostMoon => {
                let fm = &self.invasion_events.frost_moon;
                let wave = fm.wave.max(1);
                let pct = (f32::from(wave)
                    / f32::from(terraria_entities::invasion_events::FrostMoon::MAX_WAVE))
                .clamp(0.0, 1.0)
                    * 100.0;
                return Some(InvasionBannerView {
                    title: "Frost Moon".to_string(),
                    progress_pct: pct,
                    wave: Some(wave),
                    secondary_label: None,
                    secondary_pct: None,
                    accent_color: [0.46, 0.84, 0.98, 1.0],
                });
            }
            ActiveInvasionKind::MartianMadness => {
                let pct = f32::from(self.invasion_events.martian_madness.progress_percent());
                return Some(InvasionBannerView {
                    title: "Martian Madness".to_string(),
                    progress_pct: pct,
                    wave: None,
                    secondary_label: None,
                    secondary_pct: None,
                    accent_color: [0.24, 0.88, 0.78, 1.0],
                });
            }
            ActiveInvasionKind::TorchGod => {
                let tg = &self.invasion_events.torch_god;
                let total = (tg.queued_torches.len() + tg.shots_fired).max(1) as f32;
                let pct = ((tg.shots_fired as f32) / total).clamp(0.0, 1.0) * 100.0;
                return Some(InvasionBannerView {
                    title: "The Torch God".to_string(),
                    progress_pct: pct,
                    wave: None,
                    secondary_label: None,
                    secondary_pct: None,
                    accent_color: [0.98, 0.56, 0.18, 1.0],
                });
            }
            ActiveInvasionKind::None => {}
        }

        // Fall back to classic WorldHeader invasions (Goblin Army = 1, Frost Legion = 2, Pirate = 3, Martian = 4)
        if self.world_header.invasion_type > 0 && self.world_header.invasion_size > 0 {
            let start = self.world_header.invasion_size_start.max(1) as f32;
            let done = (start - self.world_header.invasion_size.max(0) as f32).clamp(0.0, start);
            let pct = (done / start) * 100.0;
            let (title, accent_color) = match self.world_header.invasion_type {
                1 => ("Goblin Army", [0.68, 0.34, 0.88, 1.0]),
                2 => ("Frost Legion", [0.58, 0.86, 0.98, 1.0]),
                3 => ("Pirate Invasion", [0.92, 0.72, 0.22, 1.0]),
                4 => ("Martian Madness", [0.24, 0.88, 0.78, 1.0]),
                _ => ("Invasion", [0.72, 0.28, 0.88, 1.0]),
            };
            return Some(InvasionBannerView {
                title: title.to_string(),
                progress_pct: pct,
                wave: None,
                secondary_label: None,
                secondary_pct: None,
                accent_color,
            });
        }

        None
    }
}

/// Outcome returned by [`EngineState::dispatch_universal_item_use`].
#[derive(Debug, Clone, PartialEq)]
pub struct UniversalItemUseOutcome {
    /// Whether the item action executed successfully.
    pub used: bool,
    /// Classified Terraria item action family.
    pub action: ItemActionKind,
    /// Resulting use cooldown in simulation ticks.
    pub cooldown_ticks: u32,
    /// Active `ItemUseStyleID` applied to the player animation.
    pub use_style: u8,
    /// `SoundID.Item{n}` style played for this item.
    pub use_sound_item: u8,
    /// Projectile ID spawned by the weapon/pet/summon (if any).
    pub spawned_projectile: Option<ProjectileId>,
    /// Flat inventory slot index (`0..58`) from which ammo was resolved (if ranged).
    pub consumed_ammo_slot: Option<usize>,
    /// Resolved ammo details (if a ranged weapon matched an ammo item).
    pub resolved_ammo: Option<ResolvedAmmo>,
    /// `(origin, tile_id)` if an atomic multi-tile placement occurred.
    pub placed_multi_tile: Option<(TilePos, u16)>,
    /// `(origin, tile_id)` if an atomic multi-tile break occurred.
    pub broken_multi_tile: Option<(TilePos, u16)>,
}

impl UniversalItemUseOutcome {
    fn unused(action: ItemActionKind) -> Self {
        Self {
            used: false,
            action,
            cooldown_ticks: 0,
            use_style: 0,
            use_sound_item: 0,
            spawned_projectile: None,
            consumed_ammo_slot: None,
            resolved_ammo: None,
            placed_multi_tile: None,
            broken_multi_tile: None,
        }
    }
}

/// Result of interacting with a placed Bed (`Tile 79`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BedInteraction {
    /// Outer/foot side clicked: persistent bed spawn override set to bed origin.
    SetSpawn(TilePos),
    /// Inner/head side clicked while awake: entered sleep (`5x` time, `1.5x` HP regen).
    EnteredSleep(TilePos),
    /// Inner/head side clicked while sleeping: woke up.
    WokeUp,
}

/// Normalizes a catalog item's `use_ammo` value to its canonical Terraria 1.4.5.0 `AmmoID`
/// expected by [`terraria_entities::ammo::find_matching_ammo_slot`].
pub const fn normalize_weapon_ammo_class(item_id: u16, raw_use_ammo: u16) -> u16 {
    match item_id {
        281 | 986 | 3007 | 3008 => return AMMO_DART,
        1319 => return AMMO_SNOWBALL,
        2223 => return AMMO_ARROW,
        3930 => return AMMO_ROCKET,
        4060 => return AMMO_FALLEN_STAR,
        5117 => return 0,
        _ => {}
    }
    match raw_use_ammo {
        0 => 0,
        AMMO_GEL | AMMO_ARROW | AMMO_SAND | AMMO_COIN | AMMO_FALLEN_STAR | AMMO_BULLET
        | AMMO_DART | AMMO_ALE | AMMO_ROCKET | AMMO_SOLUTION | AMMO_FLARE | AMMO_SNOWBALL
        | AMMO_STYNGER_BOLT | AMMO_CANDY_CORN | AMMO_JACK_O_LANTERN | AMMO_STAKE | AMMO_NAIL => {
            raw_use_ammo
        }
        1 | 200 | 469 | 485 | 495 | 710 => AMMO_ARROW,
        2 | 3 | 4 | 6 | 10 | 14 | 191 | 444 => AMMO_BULLET,
        15 | 20 | 30 | 50 => AMMO_ROCKET,
        85 => AMMO_GEL,
        145 => AMMO_SOLUTION,
        158 => AMMO_COIN,
        163 => AMMO_FLARE,
        246 => AMMO_STYNGER_BOLT,
        311 => AMMO_CANDY_CORN,
        312 => AMMO_JACK_O_LANTERN,
        323 => AMMO_STAKE,
        514 => AMMO_NAIL,
        955 => AMMO_FALLEN_STAR,
        other => other,
    }
}

/// Consumes `count` items from Terraria flat inventory slot `0..58`
/// (`0..50` main pack, `50..54` coins, `54..58` dedicated ammo slots).
pub fn consume_flat_inventory_slot(inv: &mut Inventory, flat_slot: usize, count: i32) -> bool {
    if count <= 0 {
        return true;
    }
    let slot = if flat_slot < inv.slots.len() {
        &mut inv.slots[flat_slot]
    } else if (50..54).contains(&flat_slot) {
        &mut inv.coins[flat_slot - 50]
    } else if (54..58).contains(&flat_slot) {
        &mut inv.ammo[flat_slot - 54]
    } else {
        return false;
    };
    if slot.is_empty() || slot.stack < count {
        return false;
    }
    slot.stack -= count;
    if slot.stack <= 0 {
        slot.clear();
    }
    true
}

/// Maps a [`BiomeType`] to its canonical Terraria `Background_{id}` parallax sheet ID.
pub const fn biome_background_id(biome: BiomeType) -> Option<u16> {
    match biome {
        BiomeType::Forest => Some(0),
        BiomeType::Desert => Some(28),
        BiomeType::Snow => Some(22),
        BiomeType::Jungle => Some(16),
        BiomeType::Corruption => Some(7),
        BiomeType::Crimson => Some(55),
        BiomeType::Hallow => Some(35),
        BiomeType::Underworld => Some(124),
        BiomeType::Dungeon => Some(20),
    }
}

/// Returns `true` when `npc` represents a live boss eligible for the bottom-center Boss Health Bar.
fn is_live_boss_npc(npc: &Npc) -> bool {
    npc.boss
        || matches!(
            npc.npc_type.0,
            4 | 13
                | 35
                | 50
                | 113
                | 125
                | 126
                | 127
                | 134
                | 222
                | 245
                | 262
                | 266
                | 370
                | 398
                | 439
                | 551
                | 636
                | 657
                | 668
        )
}

/// Maps canonical Terraria Boss `NpcID` to `(Option<NPC_Head_Boss_{id}>, accent_rgba)`.
pub const fn boss_head_id_and_accent(npc_id: i16) -> (Option<u16>, [f32; 4]) {
    match npc_id {
        4 => (Some(0), [0.86, 0.18, 0.26, 1.0]), // Eye of Cthulhu
        13..=15 => (Some(2), [0.58, 0.32, 0.86, 1.0]), // Eater of Worlds
        35 => (Some(19), [0.82, 0.78, 0.66, 1.0]), // Skeletron
        50 => (Some(7), [0.22, 0.64, 0.96, 1.0]), // King Slime
        113 => (Some(22), [0.84, 0.20, 0.24, 1.0]), // Wall of Flesh
        125 => (Some(15), [0.92, 0.22, 0.24, 1.0]), // Retinazer
        126 => (Some(16), [0.24, 0.86, 0.36, 1.0]), // Spazmatism
        127 => (Some(18), [0.76, 0.78, 0.84, 1.0]), // Skeletron Prime
        134 => (Some(25), [0.86, 0.24, 0.28, 1.0]), // The Destroyer
        222 => (Some(14), [0.96, 0.76, 0.16, 1.0]), // Queen Bee
        245 => (Some(5), [0.84, 0.52, 0.22, 1.0]), // Golem
        262 => (Some(11), [0.92, 0.34, 0.68, 1.0]), // Plantera
        266 => (Some(23), [0.88, 0.24, 0.34, 1.0]), // Brain of Cthulhu
        370 => (Some(4), [0.18, 0.76, 0.78, 1.0]), // Duke Fishron
        398 => (Some(8), [0.22, 0.86, 0.74, 1.0]), // Moon Lord
        439 => (Some(31), [0.34, 0.56, 0.96, 1.0]), // Lunatic Cultist
        551 => (Some(36), [0.92, 0.32, 0.20, 1.0]), // Betsy
        636 => (Some(37), [0.98, 0.58, 0.94, 1.0]), // Empress of Light
        657 => (Some(38), [0.88, 0.44, 0.94, 1.0]), // Queen Slime
        668 => (Some(39), [0.68, 0.74, 0.82, 1.0]), // Deerclops
        _ => (None, [0.86, 0.18, 0.26, 1.0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_net::terraria_protocol::{MessageId, TerrariaPacket, TERRARIA_VERSION_STRING};
    use terraria_player::buffs::BuffKind;
    use terraria_player::save::{
        export_retail_plr_bytes, import_retail_plr_bytes, CharacterDifficulty, PlayerSaveData,
    };
    use terraria_renderer::combat_text::CombatTextKind;
    use terraria_world::tile::Tile;

    fn solid_tile(id: u16) -> Tile {
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = id;
        t
    }

    #[test]
    fn e2e_shimmer_transmutation_and_decrafting() {
        let mut state = EngineState::new(60, 60);
        // Build a Shimmer pool at (60..=64, 62) with stone floor underneath
        for x in 59..=65 {
            state.world.set_tile(TilePos::new(x, 63), solid_tile(1));
        }
        let mut shimmer = Tile::EMPTY;
        shimmer.set_liquid(LiquidType::Shimmer, 255);
        for x in 60..=64 {
            state.world.set_tile(TilePos::new(x, 62), shimmer);
        }

        // Move player far away so magnetic pickup doesn't grab test items
        state.player.body.position = WorldPos::new(20.0 * TILE_SIZE, 20.0 * TILE_SIZE);
        let pool_pos = WorldPos::new(62.0 * TILE_SIZE + 4.0, 62.0 * TILE_SIZE + 2.0);

        // 1. Direct transmutation: Life Crystal (29) -> Vital Crystal (5337)
        //    and Torch (8) -> Aether Torch (5353), plus Wooden Sword (24) decraft -> 7 Wood (9)
        state
            .entities
            .spawn_dropped_item(Item::new(ItemId(29), 1), pool_pos, Vec2::ZERO);
        state
            .entities
            .spawn_dropped_item(Item::new(ItemId(8), 5), pool_pos, Vec2::ZERO);
        state
            .entities
            .spawn_dropped_item(Item::new(ItemId(24), 1), pool_pos, Vec2::ZERO);
        // Zenith (4956) must stay locked before Moon Lord
        state
            .entities
            .spawn_dropped_item(Item::new(ItemId(4956), 1), pool_pos, Vec2::ZERO);

        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input_state = InputState::default();
        let idle = PlayerInput::idle();

        // Advance 15 ticks so periodic Shimmer simulation fires at tick 15
        for t in 1..=15u64 {
            state.tick(t, &idle, &mut input_state, &camera);
        }

        assert!(
            state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId(5337)),
            "Life Crystal must transmute into Vital Crystal (5337) in Shimmer"
        );
        assert!(
            state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId(5353) && d.item.stack == 5),
            "5 Torches must transmute into 5 Aether Torches (5353)"
        );
        assert!(
            state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId::WOOD && d.item.stack == 7),
            "Wooden Sword must decraft into 7 Wood"
        );
        assert!(
            state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId(4956)),
            "Zenith must NOT decraft before Moon Lord is defeated"
        );
        assert!(
            state.particles.active_count() > 0,
            "Shimmer transmutation must emit sparkle particles"
        );

        // 2. Defeat Moon Lord in Hardmode -> Zenith decrafts into its 10 constituent swords!
        state.world_header.hard_mode = true;
        state.world_header.downed_moonlord = true;
        for d in &mut state.entities.items {
            if d.item.id == ItemId(4956) {
                d.body.position = pool_pos;
                d.body.velocity = Vec2::ZERO;
            }
        }
        let converted = state.step_shimmer_transmutations();
        assert!(converted >= 1, "Zenith must decraft post-Moon-Lord");
        assert!(
            !state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId(4956)),
            "Original Zenith item must be replaced by decrafted ingredients"
        );
        assert!(
            state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId(757)),
            "Decrafted Zenith must yield Terra Blade (757)"
        );
    }

    #[test]
    fn e2e_quick_buff_heal_mana_life_fruit_500_hp_and_combat_text() {
        let mut state = EngineState::new(50, 50);
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input_state = InputState::default();
        let idle = PlayerInput::idle();

        // 1. Raise HP to 400 then eat 20 Life Fruits (1291) -> 500 HP max
        state.player.max_hp = 400;
        state.player.hp = 400;
        state.player.inventory.slots[0] = Item::new(ItemId(1291), 25);
        state.player.inventory.select_slot(0);
        for _ in 0..20 {
            assert!(state.try_use_life_fruit());
        }
        assert_eq!(state.player.max_hp, 500);
        assert_eq!(state.player.hp, 500);
        assert_eq!(state.player.inventory.count_item(ItemId(1291)), 5);
        assert!(
            !state.try_use_life_fruit(),
            "21st Life Fruit must be refused at 500 HP cap"
        );

        // 2. Shimmer permanent upgrades (Vital Crystal 5337 + Aegis Fruit 5338)
        let base_def = state.player.effective_defense();
        state.player.inventory.slots[1] = Item::new(ItemId(5337), 2);
        state.player.inventory.slots[2] = Item::new(ItemId(5338), 1);
        assert!(state.try_use_shimmer_upgrade(ItemId(5337)));
        assert!(
            !state.try_use_shimmer_upgrade(ItemId(5337)),
            "one-time only"
        );
        assert!(state.try_use_shimmer_upgrade(ItemId(5338)));
        assert!(state.player.permanent_upgrades.vital_crystal);
        assert!(state.player.permanent_upgrades.aegis_fruit);
        assert_eq!(
            state.player.effective_defense(),
            base_def + 4,
            "Aegis Fruit must permanently grant +4 defense"
        );

        // 3. Quick Buff (B), Quick Heal (H), Quick Mana (J) via EngineState::tick
        state.combat_text.clear();
        state.player.hp = 300;
        state.player.max_mana = 200;
        state.player.mana = 50;
        state.player.inventory.slots[3] = Item::new(ItemId(292), 2); // Ironskin (+8 def)
        state.player.inventory.slots[4] = Item::new(ItemId(290), 2); // Swiftness
        state.player.inventory.slots[5] = Item::new(ItemId(499), 2); // Greater Healing (+150)
        state.player.inventory.slots[6] = Item::new(ItemId(189), 2); // Mana Potion (+100)

        input_state.quick_buff_requested = true;
        input_state.quick_heal_requested = true;
        input_state.quick_mana_requested = true;

        state.tick(1, &idle, &mut input_state, &camera);

        assert!(state.player.has_buff(BuffKind::Ironskin));
        assert!(state.player.has_buff(BuffKind::Swiftness));
        assert_eq!(
            state.player.hp, 450,
            "Greater Healing Potion restores 150 HP"
        );
        assert_eq!(state.player.mana, 150, "Mana Potion restores 100 mana");

        // Verify floating combat text emitted for heal (+150) and mana (+100)
        assert!(
            state
                .combat_text
                .entries()
                .iter()
                .any(|e| e.text == "+150" && e.kind == CombatTextKind::HealLife),
            "Quick Heal must spawn green +150 combat text"
        );
        assert!(
            state
                .combat_text
                .entries()
                .iter()
                .any(|e| e.text == "+100" && e.kind == CombatTextKind::HealMana),
            "Quick Mana must spawn blue +100 combat text"
        );

        // 4. Verify tick_buffs decays buffs by exactly 1 tick per EngineState::tick (no double-tick!)
        let ticks_before = state.player.buff_ticks(BuffKind::Ironskin);
        state.tick(2, &idle, &mut input_state, &camera);
        let ticks_after = state.player.buff_ticks(BuffKind::Ironskin);
        assert_eq!(
            ticks_before - ticks_after,
            1,
            "Buff timer must decrement by exactly 1 tick per simulation tick"
        );

        // 5. Verify Equipment Loadout switching (F1/F2/F3)
        let loadout0_helmet = state.player.inventory.armor[0].id;
        assert!(state.switch_equipment_loadout(1));
        assert!(state.player.inventory.armor[0].is_empty());
        state.player.inventory.armor[0] = Item::new(ItemId::METEOR_HELMET, 1);
        assert!(state.switch_equipment_loadout(0));
        assert_eq!(state.player.inventory.armor[0].id, loadout0_helmet);
        assert!(state.switch_equipment_loadout(1));
        assert_eq!(state.player.inventory.armor[0].id, ItemId::METEOR_HELMET);
    }

    #[test]
    fn e2e_smart_cursor_block_swap_and_auto_doors() {
        let mut state = EngineState::new(50, 50);
        // Floor at y=50
        for x in 35..=70 {
            state.world.set_tile(TilePos::new(x, 50), solid_tile(0)); // Dirt
        }
        // Solid stone wall in front of player to the right at x=52, y=47..=49
        for y in 47..=49 {
            state.world.set_tile(TilePos::new(52, y), solid_tile(1));
        }

        state.player.body.position =
            WorldPos::new(50.0 * TILE_SIZE, 50.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.player.body.velocity = Vec2::ZERO;

        // 1. Smart Cursor Pickaxe targeting
        state.player.inventory.select_slot(0); // Copper Pickaxe (3505)
        state.smart_cursor_enabled = true;
        let aim_right = WorldPos::new(55.0 * TILE_SIZE, 48.5 * TILE_SIZE);
        state.update_smart_cursor_target(aim_right);
        let sc_target = state
            .smart_cursor_target
            .expect("Smart cursor must snap to wall block ahead");
        assert_eq!(sc_target.x, 52);
        assert!((47..=49).contains(&sc_target.y));

        // 2. Block Swap: swap Dirt at (50, 50) with Stone Block (Item 3 -> Tile 1) while preserving wall
        let mut dirt_with_wall = solid_tile(0);
        dirt_with_wall.wall_id = 4; // Wood Wall
        state.world.set_tile(TilePos::new(50, 50), dirt_with_wall);
        state.player.inventory.slots[8] = Item::new(ItemId::STONE_BLOCK, 10);
        let swapped =
            state.try_block_swap_at(TilePos::new(50, 50), ItemId::STONE_BLOCK, TileId::STONE, 10);
        assert!(swapped, "Block Swap must replace Dirt with Stone");
        let after_tile = state.world.get_tile(TilePos::new(50, 50)).unwrap();
        assert_eq!(after_tile.tile_id, TileId::STONE.0);
        assert_eq!(
            after_tile.wall_id, 4,
            "Block Swap must preserve background wall"
        );
        assert_eq!(state.player.inventory.count_item(ItemId::STONE_BLOCK), 9);
        assert!(
            state
                .entities
                .items
                .iter()
                .any(|d| d.item.id == ItemId::DIRT_BLOCK),
            "Block Swap must drop the replaced Dirt Block"
        );

        // 3. Auto-Doors: place a 1x3 closed door at (55, 47..=49), walk toward it, then past it
        // Clear blocking wall at x=52 first
        for y in 47..=49 {
            state.world.set_tile(TilePos::new(52, y), Tile::EMPTY);
        }
        // Place solid header above door at (55, 46)
        state.world.set_tile(TilePos::new(55, 46), solid_tile(30));
        TileInteractionManager::place_tile(&state.world, TilePos::new(55, 49), TileId::CLOSED_DOOR);
        assert_eq!(
            state.world.get_tile(TilePos::new(55, 49)).unwrap().tile_id,
            10
        );

        // Walk right toward door within 1.5 tiles
        state.player.body.position =
            WorldPos::new(53.6 * TILE_SIZE, 50.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.player.body.velocity.x = 2.5;
        state.step_auto_doors();
        assert_eq!(
            state.world.get_tile(TilePos::new(55, 49)).unwrap().tile_id,
            11,
            "Auto-Door must open (Tile 11) when player walks into it"
        );

        // Walk > 2.5 tiles past the door -> Auto-Door closes back to Tile 10
        state.player.body.position =
            WorldPos::new(59.5 * TILE_SIZE, 50.0 * TILE_SIZE - PLAYER_HEIGHT);
        state.player.body.velocity.x = 2.5;
        state.step_auto_doors();
        assert_eq!(
            state.world.get_tile(TilePos::new(55, 49)).unwrap().tile_id,
            10,
            "Auto-Door must close (Tile 10) after player walks > 2.5 tiles past it"
        );
    }

    #[test]
    fn e2e_summoner_minion_whip_focus_and_endgame_sword_beams() {
        let mut state = EngineState::new(80, 80);
        let mut camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        camera.position = state.player.body.position;
        let mut input_state = InputState::default();
        let idle = PlayerInput::idle();

        // Give player 200 mana & Summoning buff (max 2 minions)
        state.player.max_mana = 200;
        state.player.mana = 200;
        state.player.apply_buff(BuffKind::Summoning, 3600);

        // 1. Summon Stardust Dragon (Item 3531) twice -> 2-segment dragon
        let p = state.player.body.position;
        assert!(state.try_use_summon_staff(ItemId(3531), WorldPos(p.0 + Vec2::new(40.0, 0.0))));
        assert!(state.try_use_summon_staff(ItemId(3531), WorldPos(p.0 + Vec2::new(40.0, 0.0))));
        assert_eq!(state.summons.minions.len(), 1);
        assert_eq!(state.summons.minions[0].segments, 2);

        // 2. Spawn 2 hostile Zombies, strike the farther one with Snapthorn Whip (4913)
        let near_id = state
            .entities
            .spawn_zombie(WorldPos(p.0 + Vec2::new(70.0, 0.0)));
        let focus_id = state
            .entities
            .spawn_zombie(WorldPos(p.0 + Vec2::new(140.0, 0.0)));
        if let Some(z) = state.entities.npcs.iter_mut().find(|n| n.id == focus_id) {
            z.hp = 400;
            z.max_hp = 400;
        }
        if let Some(z) = state.entities.npcs.iter_mut().find(|n| n.id == near_id) {
            z.hp = 400;
            z.max_hp = 400;
        }
        // Strike target to the right with Morning Star (4679)
        let focus_pos = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == focus_id)
            .unwrap()
            .body
            .center();
        assert!(state
            .try_use_whip(ItemId(4679), WorldPos(focus_pos), 0)
            .is_some());
        assert!(
            state.summons.focused_target.is_some(),
            "Whip strike must lock minion focus onto struck enemy"
        );
        assert!(
            state.summons.active_whip_tag(focus_id).is_some(),
            "Whip strike must apply WhipTag debuff"
        );
        assert!(
            !state.combat_text.is_empty(),
            "Whip hit must spawn floating combat text"
        );

        // Step simulation so minion flies in and attacks focused target
        let hp_before = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == focus_id)
            .unwrap()
            .hp;
        for t in 1..=35u64 {
            state.tick(t, &idle, &mut input_state, &camera);
        }
        let hp_after = state
            .entities
            .npcs
            .iter()
            .find(|n| n.id == focus_id)
            .map_or(0, |n| n.hp);
        assert!(
            hp_after < hp_before,
            "Minion must actively damage whip-focused target (before={hp_before}, after={hp_after})"
        );

        // 3. Endgame Sword Beams: Terra Blade (757), Meowmere (3063), Star Wrath (3065), Zenith (4956)
        state.entities.projectiles.clear();
        let aim = WorldPos(p.0 + Vec2::new(200.0, 0.0));
        assert!(state
            .try_fire_endgame_sword_beam(ItemId(757), aim, 0)
            .is_some());
        assert!(state
            .entities
            .projectiles
            .iter()
            .any(|pr| pr.proj_type.0 == 132));
        assert!(state
            .try_fire_endgame_sword_beam(ItemId(3063), aim, 0)
            .is_some());
        assert!(state
            .entities
            .projectiles
            .iter()
            .any(|pr| pr.proj_type.0 == 502));
        assert!(state
            .try_fire_endgame_sword_beam(ItemId(3065), aim, 0)
            .is_some());
        assert_eq!(
            state
                .entities
                .projectiles
                .iter()
                .filter(|pr| pr.proj_type.0 == 503)
                .count(),
            3
        );
        assert!(state
            .try_fire_endgame_sword_beam(ItemId(4956), aim, 0)
            .is_some());
        assert_eq!(
            state
                .entities
                .projectiles
                .iter()
                .filter(|pr| pr.proj_type.0 == 933)
                .count(),
            3
        );
    }

    #[test]
    fn e2e_falling_sand_bestiary_banner_and_breath_lava() {
        let mut state = EngineState::new(50, 50);
        let camera = Camera2D::new(Vec2::new(1280.0, 720.0));
        let mut input_state = InputState::default();
        let idle = PlayerInput::idle();

        // 1. Falling Sand (Tile 53) drops over air every 4 simulation ticks
        state.world.set_tile(TilePos::new(54, 48), solid_tile(53));
        state.world.set_tile(TilePos::new(54, 49), Tile::EMPTY);
        state.world.set_tile(TilePos::new(54, 50), solid_tile(1)); // Floor

        for t in 1..=4u64 {
            state.tick(t, &idle, &mut input_state, &camera);
        }
        assert!(
            !state
                .world
                .get_tile(TilePos::new(54, 48))
                .unwrap()
                .is_active(),
            "Sand at y=48 must fall into empty air below on tick 4"
        );
        assert_eq!(
            state.world.get_tile(TilePos::new(54, 49)).unwrap().tile_id,
            53,
            "Sand must land at y=49 above stone floor"
        );

        // 2. Bestiary 50-kill Banner award
        for _ in 0..49 {
            let _ = state.bestiary.record_kill(NpcId::ZOMBIE);
        }
        let z_id = state.entities.spawn_zombie(state.player.body.position);
        if let Some(z) = state.entities.npcs.iter_mut().find(|n| n.id == z_id) {
            z.take_damage(500, Vec2::ZERO);
        }
        state.tick(5, &idle, &mut input_state, &camera);
        assert_eq!(state.bestiary.kill_count(NpcId::ZOMBIE), 50);
        assert!(
            state
                .player
                .inventory
                .has_item(banner_item_for_npc(NpcId::ZOMBIE), 1),
            "50th Zombie kill must award Zombie Banner into player inventory"
        );
        assert!(
            state
                .announcements
                .lines()
                .iter()
                .any(|l| l.text.contains("50th")),
            "50th kill banner must post a world announcement"
        );

        // 3. Underwater Breath Drain & Drowning + Lava Charm Immunity
        let p_tile = state.player.body.position.to_tile_pos();
        // Solid stone basin so player remains submerged while gravity ticks
        for dx in -2..=3 {
            state
                .world
                .set_tile(TilePos::new(p_tile.x + dx, p_tile.y + 4), solid_tile(1));
        }
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        for dy in -2..=3 {
            for dx in -1..=2 {
                state
                    .world
                    .set_tile(TilePos::new(p_tile.x + dx, p_tile.y + dy), water);
            }
        }
        let start_breath = state.player.breath_state.breath;
        for t in 10..=24u64 {
            state.tick(t, &idle, &mut input_state, &camera);
        }
        assert!(
            state.player.breath_state.breath < start_breath,
            "Submerged head must drain breath meter"
        );

        // Submerge in Lava with Lava Charm (Item 906) -> immune while lava_immune_ticks > 0
        state.player.hp = 100;
        state.player.immune_time_ticks = 0;
        state.player.inventory.accessories[0] = Item::new(ItemId(906), 1);
        state.player.replenish_lava_immunity();
        let lava_tile = state.player.body.position.to_tile_pos();
        let mut lava = Tile::EMPTY;
        lava.set_liquid(LiquidType::Lava, 255);
        for dy in -2..=3 {
            for dx in -1..=2 {
                state
                    .world
                    .set_tile(TilePos::new(lava_tile.x + dx, lava_tile.y + dy), lava);
            }
        }
        state.step_breath_and_lava_hazards();
        assert_eq!(
            state.player.hp, 100,
            "Lava Charm must absorb initial lava tick"
        );
        assert!(state.player.breath_state.lava_immune_ticks < 420);

        // Deplete Lava Charm -> lava deals damage and spawns hurt combat text
        state.player.breath_state.lava_immune_ticks = 0;
        state.combat_text.clear();
        state.step_breath_and_lava_hazards();
        assert!(
            state.player.hp < 100,
            "Depleted Lava Charm must take lava damage"
        );
        assert!(
            state
                .combat_text
                .entries()
                .iter()
                .any(|e| e.kind == CombatTextKind::PlayerHurt),
            "Lava damage must spawn red PlayerHurt combat text"
        );
    }

    #[test]
    fn e2e_expanded_biome_and_boss_music_track_selection() {
        let mut state = EngineState::new(200, 100);
        state.world_header.surface_layer = 200.0;
        assert_eq!(state.select_music_track(false), MusicTrack::Title);

        // Surface Biomes: Snow, Desert, Dungeon, Ocean, Space
        state.player.body.position = WorldPos::new(1000.0 * TILE_SIZE, 150.0 * TILE_SIZE);
        state.current_biome = BiomeType::Snow;
        assert_eq!(state.select_music_track(true), MusicTrack::Snow);
        state.current_biome = BiomeType::Desert;
        assert_eq!(state.select_music_track(true), MusicTrack::Desert);
        state.current_biome = BiomeType::Dungeon;
        assert_eq!(state.select_music_track(true), MusicTrack::Dungeon);

        // Space layer
        state.current_biome = BiomeType::Forest;
        state.player.body.position = WorldPos::new(1000.0 * TILE_SIZE, 20.0 * TILE_SIZE);
        state.is_daytime = true;
        assert_eq!(state.select_music_track(true), MusicTrack::SpaceDay);
        state.is_daytime = false;
        assert_eq!(state.select_music_track(true), MusicTrack::Space);

        // Ocean edge
        state.player.body.position = WorldPos::new(15.0 * TILE_SIZE, 150.0 * TILE_SIZE);
        state.is_daytime = true;
        assert_eq!(state.select_music_track(true), MusicTrack::Ocean);

        // Glowing Mushroom biome nearby
        let shroom_center = TilePos::new(280, 180);
        state.player.body.position = WorldPos::new(
            shroom_center.x as f32 * TILE_SIZE,
            shroom_center.y as f32 * TILE_SIZE,
        );
        for dy in -4..=4 {
            for dx in -4..=4 {
                state.world.set_tile(
                    TilePos::new(shroom_center.x + dx, shroom_center.y + dy),
                    solid_tile(70),
                );
            }
        }
        assert_eq!(state.select_music_track(true), MusicTrack::Mushroom);

        // Aether (Shimmer pool nearby)
        let aether_center = TilePos::new(200, 180);
        state.player.body.position = WorldPos::new(
            aether_center.x as f32 * TILE_SIZE,
            aether_center.y as f32 * TILE_SIZE,
        );
        let mut shimmer = Tile::EMPTY;
        shimmer.set_liquid(LiquidType::Shimmer, 255);
        for dy in -2..=2 {
            for dx in -2..=2 {
                state.world.set_tile(
                    TilePos::new(aether_center.x + dx, aether_center.y + dy),
                    shimmer,
                );
            }
        }
        assert_eq!(state.select_music_track(true), MusicTrack::Aether);

        // Boss overrides: Plantera, Queen Slime, Empress of Light, Moon Lord
        let p = state.player.body.position;
        state.entities.summon_plantera(p);
        assert_eq!(state.select_music_track(true), MusicTrack::Plantera);
        state.entities.summon_queen_slime(p);
        assert_eq!(state.select_music_track(true), MusicTrack::QueenSlime);
        state.entities.summon_empress_of_light(p);
        assert_eq!(state.select_music_track(true), MusicTrack::EmpressOfLight);
        state.entities.summon_moon_lord(p);
        assert_eq!(state.select_music_track(true), MusicTrack::MoonLord);
    }

    #[test]
    fn e2e_retail_plr_aes_roundtrip_and_terraria_protocol_framing() {
        // 1. Pure-Rust AES-128-CBC Retail .plr export & import round-trip
        let mut player = PlayerState::new("ParityHero", WorldPos::new(100.0, 200.0));
        player.max_hp = 500;
        player.hp = 485;
        player.max_mana = 200;
        player.mana = 180;
        player.permanent_upgrades.vital_crystal = true;
        player.permanent_upgrades.aegis_fruit = true;
        player.permanent_upgrades.arcane_crystal = true;
        player.inventory.slots[0] = Item {
            id: ItemId(4956), // Zenith
            stack: 1,
            prefix: 81, // Legendary
            favorite: true,
        };
        player.apply_buff(BuffKind::Ironskin, 18000);
        let mut save_data = PlayerSaveData::from_player(&player);
        save_data.difficulty = CharacterDifficulty::Classic;

        let encrypted =
            export_retail_plr_bytes(&save_data).expect("retail AES export must succeed");
        assert!(
            encrypted.len().is_multiple_of(16) && encrypted.len() >= 128,
            "AES-128-CBC ciphertext must be 16-byte block aligned"
        );
        let imported =
            import_retail_plr_bytes(&encrypted).expect("retail AES import must round-trip cleanly");
        assert_eq!(imported.name, "ParityHero");
        assert_eq!(imported.max_hp, 500);
        assert_eq!(imported.hp, 485);
        assert_eq!(imported.max_mana, 200);
        assert!(imported.permanent_upgrades.vital_crystal);
        assert!(imported.permanent_upgrades.aegis_fruit);
        assert!(imported.permanent_upgrades.arcane_crystal);
        assert_eq!(imported.inventory[0].id, ItemId(4956));
        assert_eq!(imported.inventory[0].prefix, 81);
        assert!(imported.inventory[0].favorite);
        assert!(imported
            .buffs
            .iter()
            .any(|&(id, _)| id == BuffKind::Ironskin.buff_id()));

        // 2. Terraria 1.4.5.0 Binary Wire Protocol framing round-trip
        let packets = [
            TerrariaPacket::connect_1_4_5_0(),
            TerrariaPacket::PlayerHp {
                player_id: 0,
                stat_life: 485,
                stat_life_max: 500,
            },
            TerrariaPacket::PlayerMana {
                player_id: 0,
                stat_mana: 180,
                stat_mana_max: 200,
            },
            TerrariaPacket::NpcStrike {
                npc_id: 7,
                damage: 215,
                knockback: 6.5,
                hit_direction: 1,
                crit: true,
            },
            TerrariaPacket::CombatTextInt {
                position: [1280.0, 640.0],
                color: [255, 40, 40],
                amount: 215,
            },
            TerrariaPacket::SyncLoadout {
                player_id: 0,
                loadout_index: 2,
                accessory_visibility: 0,
            },
        ];

        for pkt in &packets {
            let frame = pkt.encode_frame();
            let declared_len = u16::from_le_bytes([frame[0], frame[1]]) as usize;
            assert_eq!(declared_len, frame.len());
            assert_eq!(frame[2], pkt.message_id().as_u8());
            let (decoded, consumed) =
                TerrariaPacket::decode_frame(&frame).expect("frame must decode cleanly");
            assert_eq!(consumed, frame.len());
            assert_eq!(&decoded, pkt);
        }

        assert_eq!(
            TerrariaPacket::connect_1_4_5_0(),
            TerrariaPacket::ConnectRequest {
                version: TERRARIA_VERSION_STRING.to_string(),
            }
        );
        assert_eq!(
            TerrariaPacket::SyncLoadout {
                player_id: 0,
                loadout_index: 1,
                accessory_visibility: 0,
            }
            .message_id(),
            MessageId::SyncLoadout
        );
    }
}
