//! Terraria player mechanics: state, movement physics controller, and stats.

pub mod breath;
pub mod buff_catalog;
pub mod buffs;
pub mod controller;
pub mod damage;
pub mod food;
pub mod gravity;
mod hostile_effects;
pub mod hot_blocks;
pub mod mount_catalog;
pub mod player_state;
pub mod potions;
pub mod regeneration;
pub mod retail_preview;
pub mod save;
pub mod visuals;
pub mod wings;

pub mod prelude {
    pub use crate::breath::{BreathState, DEFAULT_BREATH_MAX, LAVA_CHARM_MAX_TICKS};
    pub use crate::buff_catalog::{
        lookup_catalog_buff, CatalogBuffRow, BUFF_CATALOG, TERRARIA_BUFF_CATALOG_LEN,
    };
    pub use crate::buffs::{
        buff_catalog_info, buff_display_name, catalog_buff_modifiers, classify_buff_category,
        is_catalog_buff_no_save, is_catalog_buff_no_time_display, is_catalog_buff_pvp,
        is_catalog_debuff, is_catalog_light_pet_buff, is_catalog_vanity_pet_buff, ActiveBuff,
        BuffCategory, BuffKind, BuffStatModifiers,
    };
    pub use crate::controller::{
        apply_liquid_physics, CameraFollow, DashKind, MountType, PlayerController, PlayerInput,
        DEFAULT_MAX_FALL_SPEED, FAST_FALL_MAX_SPEED, JUMP_HOLD_TICKS, JUMP_SPEED, MAX_RUN_SPEED,
        RUN_ACCELERATION, RUN_SLOWDOWN,
    };
    pub use crate::mount_catalog::{
        lookup_catalog_mount, lookup_catalog_mount_by_buff, CatalogMountRow, MOUNT_CATALOG,
        TERRARIA_MOUNT_CATALOG_LEN,
    };
    pub use crate::player_state::{PermanentUpgrades, PlayerState, PLAYER_HEIGHT, PLAYER_WIDTH};
    pub use crate::save::{
        export_retail_plr_bytes, import_retail_plr_bytes, load_player_data_from_bytes,
        load_player_data_from_file, load_player_from_bytes, load_player_from_file,
        save_player_data_to_bytes, save_player_data_to_file, save_player_to_bytes,
        save_player_to_file, CharacterDifficulty, PlayerSaveData, PlayerSpawnPoint,
        CURRENT_PLAYER_VERSION, DYE_SLOTS,
    };
    pub use crate::wings::{
        equipped_wing_stats, has_soaring_insignia, player_has_wings, step_wing_flight,
        wing_stats_for_item, WingFlightOutcome, WingStats, SOARING_INSIGNIA_ID,
    };
}
