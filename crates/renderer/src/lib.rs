//! Terraria wgpu rendering engine: orthographic camera, sprite batching, light compositing,
//! WGSL biome/event post-processing shaders, full Terraria UI panels, and interpolation.

mod armor_effects;
mod backdrop;
mod buff_ui;
pub mod camera;
pub mod color_map;
pub mod combat_text;
mod crafting_ui;
mod decorations;
pub mod interpolation;
pub mod inventory_ui;
mod journey_ui;
pub mod paint;
pub mod particles;
mod pets;
pub mod pipeline;
pub mod shaders;
mod tentacle;
pub mod terraria_ui;
pub mod world_renderer;

pub use crate::terraria_ui::{
    BossHealthBarLayout, BossHealthBarView, InvasionBannerLayout, InvasionBannerView,
};
pub use crate::world_renderer::{WeaponUseTransform, WeatherVisualState};

pub mod prelude {
    pub use crate::camera::Camera2D;
    pub use crate::color_map::{get_liquid_color, get_tile_color, get_wall_color, player_colors};
    pub use crate::combat_text::{
        rarity_color_rgba, ChatAnnouncementFeed, ChatLine, CombatTextEntry, CombatTextKind,
        CombatTextManager, PICKUP_STACK_WINDOW_TICKS,
    };
    pub use crate::interpolation::RenderInterpolated;
    pub use crate::paint::{
        apply_coatings, apply_paint, apply_paint_and_coatings, is_illuminant_paint, paint_id,
    };
    pub use crate::particles::{Particle, ParticleKind, ParticleSystem, MAX_PARTICLES};
    pub use crate::pipeline::{CameraUniform, PostProcessPipeline, Vertex2D};
    pub use crate::shaders::{
        BiomeShaderKind, EnvironmentShaderContext, LunarPillarMonolith, ScreenEffectState,
        ScreenEffectUniform, POST_PROCESS_WGSL,
    };
    pub use crate::terraria_ui::{
        hit_test_achievements_panel, hit_test_bestiary, hit_test_emote_wheel,
        hit_test_guide_lookup, hit_test_journey_powers, hit_test_map_pylon,
        hit_test_map_pylon_with_view, normalize_progress_ratio, pylon_biome_color,
        AchievementCategory, AchievementDef, AchievementFilter, AchievementToast,
        AchievementTracker, AchievementsPanelAction, AchievementsPanelLayout,
        AchievementsPanelView, BestiaryAction, BestiaryBrowserEntry, BestiaryBrowserView,
        BestiaryFilter, BestiaryLayout, BossHealthBarLayout, BossHealthBarView, EmoteKind,
        GuideLookupAction, GuideLookupEntry, GuideLookupLayout, GuideLookupView, InfoHudReadout,
        InvasionBannerLayout, InvasionBannerView, JourneyPowerAction, JourneyPowersLayout,
        JourneyPowersState, JourneyTimePreset, JourneyWeatherKind, MapEntityPin, MapOverlayPins,
        MapPinKind, MapPylonPin, ResearchResult, UiRect, ACHIEVEMENT_CATALOG,
        BESTIARY_KILLS_PER_BANNER, MAP_PYLON_HIT_RADIUS_PX, TERRARIA_ACHIEVEMENT_COUNT,
    };
    pub use crate::world_renderer::{
        armor_dye_tint, compute_multi_tile_uv_rect, compute_npc_sprite_frame_slice,
        compute_projectile_rotation, compute_projectile_sprite_frame_slice,
        compute_sky_gradient_stops, compute_sleeping_pose_rotation, compute_tile_corner_lights,
        compute_weapon_use_transform, detect_waterfall_source, format_item_tooltip_lines,
        gore_fade_alpha, happiness_dialogue_button_rect, mining_crack_stage,
        moon_phase_illumination, multi_tile_cell_size, resolve_npc_base_sprite_id,
        wing_frame_index, WeaponUseTransform, WeatherVisualState, WorldRenderOptions,
        WorldRenderer,
    };
}
