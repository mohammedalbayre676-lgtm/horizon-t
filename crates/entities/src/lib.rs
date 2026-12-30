//! Terraria entity systems: NPCs, projectiles, drops, and entity lifecycle.

pub mod ammo;
mod arrows;
pub mod blood_moon;
mod bound_goblin;
pub mod death_loot;
mod deer_ice;
pub mod deerclops;
mod doors;
pub mod dropped_item;
pub mod evil;
mod evil_difficulty;
mod evil_rules;
mod evil_spawning;
mod evil_variants;
pub mod evil_weapons;
mod fire;
pub mod goblin_army;
pub mod hardmode_bosses;
pub mod invasion_events;
pub mod jungle;
pub mod king_slime;
pub mod m11_projectiles;
mod m11_spawning;
pub mod manager;
mod meteor;
pub mod npc;
pub mod npc_behavior_catalog;
pub mod npc_catalog;
pub mod npc_drops_catalog;
pub mod pets;
pub mod proj_behavior_catalog;
pub mod projectile;
pub mod projectile_catalog;
pub mod queen_bee;
mod remix;
mod retreat;
pub mod shared_life;
mod spawn_capacity;
mod spawn_schedule;
mod special_spawning;
pub mod sprite_frames;
pub mod summons;
mod tentacle;
pub mod terraria_extras;
pub mod town_npc;
pub mod underworld;
pub mod wall_of_flesh;

pub mod prelude {
    pub use crate::ammo::{find_matching_ammo_slot, resolve_ammo_projectile, ResolvedAmmo};
    pub use crate::dropped_item::DroppedItem;
    pub use crate::invasion_events::{
        ActiveInvasionKind, BetsyState, DarkMageState, EventBossKind, EverscreamState,
        FlyingDutchmanState, FrostMoon, IceQueenState, InvasionEventManager, MartianMadness,
        MartianSaucerState, MothronState, MourningWoodState, OgreState, OldOnesArmy,
        OldOnesArmyTier, PirateInvasion, PumpkinMoon, PumpkingState, SantaNk1State, SolarEclipse,
        TorchGodEvent,
    };
    pub use crate::manager::{EntityManager, GorePiece};
    pub use crate::npc::{classify_all_npc_ai_style, Npc, NpcAiStyleFamily};
    pub use crate::npc_behavior_catalog::{
        debuff_id_to_immune_bit, lookup_npc_behavior, npc_beh_flag, npc_death_sound_style,
        npc_debuff_immune, npc_hit_sound_style, npc_is_buff_immune, CatalogNpcBehavior,
        NPC_BEHAVIOR_CATALOG, TERRARIA_NPC_BEHAVIOR_CATALOG_LEN,
    };
    pub use crate::npc_catalog::{
        lookup_catalog_npc, CatalogNpcRow, NPC_CATALOG, TERRARIA_NPC_CATALOG_LEN,
    };
    pub use crate::npc_drops_catalog::{
        lookup_npc_drop_rules, roll_catalog_npc_drops, CatalogNpcDropRule, CatalogNpcDrops,
        NPC_DROPS_CATALOG, TERRARIA_NPC_DROPS_CATALOG_LEN,
    };
    pub use crate::proj_behavior_catalog::{
        lookup_proj_behavior, proj_beh_flag, CatalogProjBehavior, PROJ_BEHAVIOR_CATALOG,
        TERRARIA_PROJ_BEHAVIOR_CATALOG_LEN,
    };
    pub use crate::projectile::{
        classify_all_proj_ai_style, projectile_light_color, BulletKind, ProjAiStyleFamily,
        Projectile, ProjectileBehavior,
    };
    pub use crate::projectile_catalog::{
        lookup_catalog_projectile, CatalogProjectileRow, PROJECTILE_CATALOG,
        TERRARIA_PROJECTILE_CATALOG_LEN,
    };
    pub use crate::spawn_schedule::SpawnContext;
    pub use crate::sprite_frames::{
        npc_sprite_frame_count, proj_sprite_frame_count, NPC_FRAME_COUNT, PROJ_FRAME_COUNT,
    };
    pub use crate::summons::{Minion, MinionHitEvent, MinionKind, SummonManager, WhipTag};
    pub use crate::terraria_extras::{
        critter_npc_to_item, hit_golf_ball, release_critter_item, step_golf_ball,
        try_catch_critter, BugNetKind, CatchError, GolfBallState, GolfClubKind, GolfScoreTracker,
        GolfSurface, PetInteractionResult, TownPetKind, TownPetRoster,
    };
}
