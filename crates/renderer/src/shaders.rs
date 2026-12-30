//! WGSL biome & world-event screen post-processing shader definitions and uniform state.
//!
//! Provides a 16-byte aligned [`ScreenEffectUniform`] paired with [`POST_PROCESS_WGSL`], a
//! fullscreen-triangle WGSL shader that samples an offscreen scene texture and applies
//! authentic Terraria 1.4.5.0 biome, monolith, weather, and event screen grading:
//!
//! - [`BiomeShaderKind::None`] — neutral identity pass.
//! - [`BiomeShaderKind::BloodMoon`] — crimson color grading and moody red vignette.
//! - [`BiomeShaderKind::SolarEclipse`] — dark amber-orange eclipse darkening and rim vignette.
//! - [`BiomeShaderKind::Graveyard`] — monochrome/sepia desaturation and drifting ground mist.
//! - [`BiomeShaderKind::SolarPillar`] — fiery orange-red monolith warmth and rising heat shimmer.
//! - [`BiomeShaderKind::VortexPillar`] — teal-cyan distortion and radial static vignette.
//! - [`BiomeShaderKind::NebulaPillar`] — magenta-violet cosmic bloom tint and nebula shimmer.
//! - [`BiomeShaderKind::StardustPillar`] — deep celestial blue tint and starlight shimmer.
//! - [`BiomeShaderKind::Underworld`] — lava heat-haze horizontal UV distortion and warm ember tint.
//! - [`BiomeShaderKind::Underwater`] — cyan-blue aquatic shift and gentle caustic wave ripple.
//! - [`BiomeShaderKind::Sandstorm`] — golden ochre wind-streaked desert haze.
//! - [`BiomeShaderKind::Blizzard`] — cool frost-blue vignette and blowing snow veil.

use bytemuck::{Pod, Zeroable};
use terraria_world::biome::BiomeType;

/// Active biome, monolith, weather, or event screen post-processing filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BiomeShaderKind {
    /// Neutral identity pass with no color shift or distortion.
    #[default]
    None,
    /// Crimson color grading and moody red vignette during a Blood Moon.
    BloodMoon,
    /// Dark amber-orange eclipse darkening and dramatic rim vignette.
    SolarEclipse,
    /// Desaturated monochrome/sepia shift with animated drifting ground mist bands.
    Graveyard,
    /// Fiery orange-red Solar Pillar monolith warmth and rising heat shimmer.
    SolarPillar,
    /// Teal-cyan Vortex Pillar distortion and subtle radial static vignette.
    VortexPillar,
    /// Magenta-violet Nebula Pillar cosmic bloom tint and wave shimmer.
    NebulaPillar,
    /// Deep celestial blue Stardust Pillar luminance tint and starlight shimmer.
    StardustPillar,
    /// Underworld lava heat-haze horizontal sine-wave UV distortion and warm ember tint.
    Underworld,
    /// Underwater cyan-blue aquatic color shift and gentle caustic wave ripple.
    Underwater,
    /// Golden ochre wind-streaked desert Sandstorm haze.
    Sandstorm,
    /// Cool frost-blue Blizzard vignette and blowing snow veil.
    Blizzard,
}

impl BiomeShaderKind {
    /// Ordered array containing every [`BiomeShaderKind`] variant.
    pub const ALL: [Self; 12] = [
        Self::None,
        Self::BloodMoon,
        Self::SolarEclipse,
        Self::Graveyard,
        Self::SolarPillar,
        Self::VortexPillar,
        Self::NebulaPillar,
        Self::StardustPillar,
        Self::Underworld,
        Self::Underwater,
        Self::Sandstorm,
        Self::Blizzard,
    ];

    /// Stable numeric effect ID passed to [`POST_PROCESS_WGSL`].
    #[inline]
    pub const fn effect_id(self) -> u32 {
        match self {
            Self::None => 0,
            Self::BloodMoon => 1,
            Self::SolarEclipse => 2,
            Self::Graveyard => 3,
            Self::SolarPillar => 4,
            Self::VortexPillar => 5,
            Self::NebulaPillar => 6,
            Self::StardustPillar => 7,
            Self::Underworld => 8,
            Self::Underwater => 9,
            Self::Sandstorm => 10,
            Self::Blizzard => 11,
        }
    }

    /// Human-readable name for HUD debug overlays and diagnostics.
    #[inline]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::BloodMoon => "Blood Moon",
            Self::SolarEclipse => "Solar Eclipse",
            Self::Graveyard => "Graveyard",
            Self::SolarPillar => "Solar Pillar",
            Self::VortexPillar => "Vortex Pillar",
            Self::NebulaPillar => "Nebula Pillar",
            Self::StardustPillar => "Stardust Pillar",
            Self::Underworld => "Underworld",
            Self::Underwater => "Underwater",
            Self::Sandstorm => "Sandstorm",
            Self::Blizzard => "Blizzard",
        }
    }

    /// Returns `true` for every non-neutral shader filter.
    #[inline]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// Lunar Pillar monolith / zone selector used by [`EnvironmentShaderContext`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LunarPillarMonolith {
    /// Solar Pillar fiery monolith filter.
    Solar,
    /// Vortex Pillar teal-cyan monolith filter.
    Vortex,
    /// Nebula Pillar magenta-violet monolith filter.
    Nebula,
    /// Stardust Pillar celestial blue monolith filter.
    Stardust,
}

impl LunarPillarMonolith {
    /// Converts this monolith kind into its corresponding [`BiomeShaderKind`].
    #[inline]
    pub const fn shader_kind(self) -> BiomeShaderKind {
        match self {
            Self::Solar => BiomeShaderKind::SolarPillar,
            Self::Vortex => BiomeShaderKind::VortexPillar,
            Self::Nebula => BiomeShaderKind::NebulaPillar,
            Self::Stardust => BiomeShaderKind::StardustPillar,
        }
    }
}

/// Frame-level world environment inputs evaluated by [`ScreenEffectState::from_environment`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentShaderContext {
    /// Primary detected biome surrounding the player, if known.
    pub biome: Option<BiomeType>,
    /// Whether the world clock is currently in daytime.
    pub is_daytime: bool,
    /// Whether a Blood Moon event is currently active.
    pub blood_moon: bool,
    /// Whether a Solar Eclipse event is currently active.
    pub solar_eclipse: bool,
    /// Normalized Graveyard mist/desaturation strength in `[0.0, 1.0]`.
    pub graveyard_strength: f32,
    /// Active Lunar Pillar zone or placed Monolith filter.
    pub active_pillar: Option<LunarPillarMonolith>,
    /// Whether the player's camera / head is currently submerged underwater.
    pub underwater: bool,
    /// Whether a Desert Sandstorm is actively blowing.
    pub sandstorm: bool,
    /// Whether a Snow Blizzard is actively blowing.
    pub blizzard: bool,
    /// Explicit Underworld depth flag (in addition to `biome == Some(BiomeType::Underworld)`).
    pub in_underworld: bool,
}

impl Default for EnvironmentShaderContext {
    fn default() -> Self {
        Self {
            biome: None,
            is_daytime: true,
            blood_moon: false,
            solar_eclipse: false,
            graveyard_strength: 0.0,
            active_pillar: None,
            underwater: false,
            sandstorm: false,
            blizzard: false,
            in_underworld: false,
        }
    }
}

/// High-level CPU configuration describing the active screen post-processing pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenEffectState {
    /// Primary biome/event shader filter.
    pub kind: BiomeShaderKind,
    /// Effect blend weight in `[0.0, 1.0]`.
    pub intensity: f32,
    /// Additive Graveyard desaturation and drifting mist factor in `[0.0, 1.0]`.
    pub graveyard_strength: f32,
    /// Optional RGB multiplier tint (`[1.0, 1.0, 1.0, 1.0]` is neutral).
    pub custom_tint: [f32; 4],
}

impl Default for ScreenEffectState {
    fn default() -> Self {
        Self::none()
    }
}

impl ScreenEffectState {
    /// Neutral identity state that skips or passes through post-processing untouched.
    #[inline]
    pub const fn none() -> Self {
        Self {
            kind: BiomeShaderKind::None,
            intensity: 0.0,
            graveyard_strength: 0.0,
            custom_tint: [1.0, 1.0, 1.0, 1.0],
        }
    }

    /// Creates an active screen effect state with `intensity` clamped to `[0.0, 1.0]`.
    #[inline]
    pub fn new(kind: BiomeShaderKind, intensity: f32) -> Self {
        let clamped = intensity.clamp(0.0, 1.0);
        let graveyard_strength = if kind == BiomeShaderKind::Graveyard {
            clamped
        } else {
            0.0
        };
        Self {
            kind,
            intensity: if kind.is_active() { clamped } else { 0.0 },
            graveyard_strength,
            custom_tint: [1.0, 1.0, 1.0, 1.0],
        }
    }

    /// Returns `true` when the post-processing pass will visibly alter the scene.
    #[inline]
    pub fn is_active(&self) -> bool {
        (self.kind.is_active() && self.intensity > 0.001)
            || self.graveyard_strength > 0.001
            || (self.custom_tint[0] - 1.0).abs() > 0.001
            || (self.custom_tint[1] - 1.0).abs() > 0.001
            || (self.custom_tint[2] - 1.0).abs() > 0.001
    }

    /// Selects the active Terraria biome/event screen shader from world environment state.
    ///
    /// Priority matches Terraria 1.4.5.0 screen filters:
    /// 1. Lunar Pillar / Monolith zone
    /// 2. Underwater submersion
    /// 3. Underworld lava heat-haze
    /// 4. Daytime Solar Eclipse
    /// 5. Nighttime Blood Moon
    /// 6. Graveyard mist
    /// 7. Snow Blizzard
    /// 8. Desert Sandstorm
    /// 9. Neutral (`None`)
    pub fn from_environment(ctx: EnvironmentShaderContext) -> Self {
        let graveyard = ctx.graveyard_strength.clamp(0.0, 1.0);

        let mut state = if let Some(pillar) = ctx.active_pillar {
            Self::new(pillar.shader_kind(), 1.0)
        } else if ctx.underwater {
            Self::new(BiomeShaderKind::Underwater, 0.85)
        } else if ctx.in_underworld || ctx.biome == Some(BiomeType::Underworld) {
            Self::new(BiomeShaderKind::Underworld, 0.90)
        } else if ctx.solar_eclipse && ctx.is_daytime {
            Self::new(BiomeShaderKind::SolarEclipse, 1.0)
        } else if ctx.blood_moon && !ctx.is_daytime {
            Self::new(BiomeShaderKind::BloodMoon, 1.0)
        } else if graveyard > 0.05 {
            Self::new(BiomeShaderKind::Graveyard, graveyard)
        } else if ctx.blizzard {
            Self::new(BiomeShaderKind::Blizzard, 0.90)
        } else if ctx.sandstorm {
            Self::new(BiomeShaderKind::Sandstorm, 0.90)
        } else {
            Self::none()
        };

        if graveyard > state.graveyard_strength {
            state.graveyard_strength = graveyard;
        }
        state
    }

    /// Packs this state into a 16-byte aligned [`ScreenEffectUniform`] ready for GPU upload.
    pub fn to_uniform(&self, time_seconds: f32, viewport: [f32; 2]) -> ScreenEffectUniform {
        let width = viewport[0].max(1.0);
        let height = viewport[1].max(1.0);
        let intensity = if self.kind.is_active() {
            self.intensity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let graveyard = self.graveyard_strength.clamp(0.0, 1.0);

        let (base_grade, vignette_and_fx, vignette_color) = match self.kind {
            BiomeShaderKind::None => ([1.0, 1.0, 1.0, 0.0], [0.0; 4], [0.0; 4]),
            BiomeShaderKind::BloodMoon => (
                [1.18, 0.72, 0.72, 0.12],
                [0.58, 0.0, 0.0, 1.0],
                [0.35, 0.02, 0.04, 0.16],
            ),
            BiomeShaderKind::SolarEclipse => (
                [0.88, 0.66, 0.42, 0.25],
                [0.72, 0.0, 0.0, 0.8],
                [0.10, 0.04, 0.01, 0.22],
            ),
            BiomeShaderKind::Graveyard => (
                [0.92, 0.90, 0.86, 0.72],
                [0.38, 0.0, 0.65, 1.0],
                [0.16, 0.18, 0.20, 0.14],
            ),
            BiomeShaderKind::SolarPillar => (
                [1.24, 0.84, 0.56, 0.0],
                [0.46, 0.0045, 0.22, 1.6],
                [0.50, 0.14, 0.02, 0.18],
            ),
            BiomeShaderKind::VortexPillar => (
                [0.70, 1.12, 1.08, 0.08],
                [0.50, 0.0032, 0.28, 2.2],
                [0.02, 0.22, 0.24, 0.16],
            ),
            BiomeShaderKind::NebulaPillar => (
                [1.14, 0.74, 1.22, 0.0],
                [0.48, 0.0038, 0.26, 1.4],
                [0.28, 0.04, 0.34, 0.18],
            ),
            BiomeShaderKind::StardustPillar => (
                [0.76, 0.96, 1.26, 0.0],
                [0.42, 0.0020, 0.24, 1.8],
                [0.04, 0.16, 0.36, 0.16],
            ),
            BiomeShaderKind::Underworld => (
                [1.14, 0.82, 0.66, 0.0],
                [0.40, 0.0050, 0.20, 2.0],
                [0.38, 0.08, 0.02, 0.14],
            ),
            BiomeShaderKind::Underwater => (
                [0.66, 0.94, 1.18, 0.05],
                [0.35, 0.0040, 0.30, 1.5],
                [0.02, 0.18, 0.32, 0.18],
            ),
            BiomeShaderKind::Sandstorm => (
                [1.16, 0.98, 0.72, 0.14],
                [0.34, 0.0012, 0.58, 2.4],
                [0.58, 0.42, 0.16, 0.20],
            ),
            BiomeShaderKind::Blizzard => (
                [0.86, 0.96, 1.14, 0.18],
                [0.44, 0.0010, 0.62, 2.6],
                [0.52, 0.68, 0.84, 0.18],
            ),
        };

        let color_grade = [
            base_grade[0] * self.custom_tint[0].max(0.0),
            base_grade[1] * self.custom_tint[1].max(0.0),
            base_grade[2] * self.custom_tint[2].max(0.0),
            base_grade[3],
        ];

        ScreenEffectUniform {
            params: [
                self.kind.effect_id() as f32,
                intensity,
                time_seconds,
                graveyard,
            ],
            viewport: [width, height, 1.0 / width, 1.0 / height],
            color_grade,
            vignette_and_fx,
            vignette_color,
        }
    }
}

/// 16-byte aligned WGSL uniform payload for [`POST_PROCESS_WGSL`].
///
/// Every member is a 16-byte `vec4<f32>` (`80` bytes total) so CPU `#[repr(C)]` layout matches
/// WGSL `var<uniform>` std140/WGSL alignment with zero implicit padding.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct ScreenEffectUniform {
    /// `[effect_id, intensity, time_seconds, graveyard_strength]`.
    pub params: [f32; 4],
    /// `[viewport_width, viewport_height, inv_width, inv_height]`.
    pub viewport: [f32; 4],
    /// `[red_mul, green_mul, blue_mul, desaturation_amount]`.
    pub color_grade: [f32; 4],
    /// `[vignette_strength, uv_distortion_amp, mist_or_veil_strength, anim_speed]`.
    pub vignette_and_fx: [f32; 4],
    /// `[vignette_r, vignette_g, vignette_b, tint_overlay_strength]`.
    pub vignette_color: [f32; 4],
}

const _: () = {
    assert!(std::mem::size_of::<ScreenEffectUniform>() == 80);
    assert!(std::mem::size_of::<ScreenEffectUniform>().is_multiple_of(16));
};

impl Default for ScreenEffectUniform {
    fn default() -> Self {
        ScreenEffectState::none().to_uniform(0.0, [1280.0, 720.0])
    }
}

/// Fullscreen triangle WGSL post-processing shader sampling the offscreen scene texture.
///
/// Bindings:
/// - `@group(0) @binding(0)` `t_scene`: offscreen rendered world texture (`texture_2d<f32>`)
/// - `@group(0) @binding(1)` `s_scene`: linear/clamped sampler (`sampler`)
/// - `@group(1) @binding(0)` `effect`: [`ScreenEffectUniform`] (`var<uniform>`)
pub const POST_PROCESS_WGSL: &str = r#"
struct ScreenEffectUniform {
    params: vec4<f32>,          // x = effect_id, y = intensity, z = time, w = graveyard
    viewport: vec4<f32>,        // x = width, y = height, z = inv_w, w = inv_h
    color_grade: vec4<f32>,     // rgb = grade multiplier, a = desaturation
    vignette_and_fx: vec4<f32>, // x = vignette, y = distortion_amp, z = mist/veil, w = speed
    vignette_color: vec4<f32>,  // rgb = vignette/tint color, a = overlay strength
};

@group(0) @binding(0)
var t_scene: texture_2d<f32>;

@group(0) @binding(1)
var s_scene: sampler;

@group(1) @binding(0)
var<uniform> effect: ScreenEffectUniform;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -3.0),
        vec2<f32>(3.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    let pos = positions[vid];
    var out: VertexOutput;
    out.clip_position = vec4<f32>(pos, 0.0, 1.0);
    out.uv = vec2<f32>((pos.x + 1.0) * 0.5, (1.0 - pos.y) * 0.5);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let effect_id = u32(round(effect.params.x));
    let intensity = clamp(effect.params.y, 0.0, 1.0);
    let time = effect.params.z;
    let graveyard = clamp(effect.params.w, 0.0, 1.0);
    let distort_amp = effect.vignette_and_fx.y * intensity;
    let speed = max(effect.vignette_and_fx.w, 0.5);

    // Compute UV refraction before sampling so textureSample stays in uniform control flow.
    var uv = in.uv;
    if (distort_amp > 0.00001) {
        if (effect_id == 4u || effect_id == 8u) {
            // Solar Pillar / Underworld rising heat-haze horizontal sine-wave shimmer.
            let heat_weight = mix(0.45, 1.0, smoothstep(0.15, 1.0, in.uv.y));
            let wave = sin(in.uv.y * 38.0 - time * 4.5 * speed)
                + 0.5 * sin(in.uv.y * 74.0 - time * 7.2 * speed + in.uv.x * 8.0);
            uv.x = uv.x + wave * distort_amp * 0.65 * heat_weight;
        } else if (effect_id == 9u) {
            // Underwater gentle dual-axis aquatic wave refraction.
            uv.x = uv.x + sin(in.uv.y * 26.0 + time * 2.8 * speed) * distort_amp;
            uv.y = uv.y + cos(in.uv.x * 20.0 + time * 2.1 * speed) * distort_amp * 0.7;
        } else if (effect_id == 5u) {
            // Vortex Pillar radial turbulence ripple.
            let delta = in.uv - vec2<f32>(0.5, 0.5);
            let radius = length(delta);
            let swirl = sin(radius * 32.0 - time * 4.0 * speed) * distort_amp;
            uv = uv + delta * swirl * 2.2;
        } else if (effect_id == 6u || effect_id == 7u) {
            // Nebula / Stardust subtle cosmic wave shimmer.
            uv.x = uv.x + sin(in.uv.y * 22.0 + time * 2.0 * speed) * distort_amp * 0.6;
            uv.y = uv.y + cos(in.uv.x * 18.0 - time * 1.6 * speed) * distort_amp * 0.4;
        } else {
            // Sandstorm / Blizzard light wind-gust displacement.
            uv.x = uv.x + sin(in.uv.y * 16.0 - time * 6.0 * speed) * distort_amp;
        }
        uv = clamp(uv, vec2<f32>(0.001, 0.001), vec2<f32>(0.999, 0.999));
    }

    let sampled = textureSample(t_scene, s_scene, uv);
    let tint_delta = abs(effect.color_grade.r - 1.0)
        + abs(effect.color_grade.g - 1.0)
        + abs(effect.color_grade.b - 1.0);
    if (intensity <= 0.0005 && graveyard <= 0.0005 && tint_delta <= 0.0005) {
        return sampled;
    }

    // 1. Biome / event color grading multiplier.
    let grade_mul = mix(vec3<f32>(1.0, 1.0, 1.0), effect.color_grade.rgb, max(intensity, select(0.0, 1.0, tint_delta > 0.0005)));
    var rgb = sampled.rgb * grade_mul;

    // 2. Desaturation (Graveyard monochrome/sepia, Eclipse, Blood Moon, Blizzard).
    let desat = clamp(effect.color_grade.a * intensity + graveyard * 0.62, 0.0, 0.92);
    let luma = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    let sepia = vec3<f32>(luma * 1.04, luma * 1.00, luma * 0.92);
    let mono_target = mix(vec3<f32>(luma), sepia, clamp(graveyard, 0.0, 1.0) * 0.55);
    rgb = mix(rgb, mono_target, desat);

    // 3. Procedural atmospheric overlays (mist, caustics, cosmic bloom, sand/snow veil).
    let mist_strength = effect.vignette_and_fx.z;
    if (effect_id == 3u || graveyard > 0.01) {
        // Drifting Graveyard ground mist bands concentrated in the lower screen.
        let g_factor = max(select(0.0, intensity * mist_strength, effect_id == 3u), graveyard * 0.65);
        let band_a = 0.5 + 0.5 * sin(in.uv.x * 7.0 + time * 0.42 + sin(in.uv.y * 5.0));
        let band_b = 0.5 + 0.5 * cos(in.uv.x * 13.0 - time * 0.28 + in.uv.y * 4.0);
        let ground_mask = smoothstep(0.28, 1.0, in.uv.y);
        let mist = ground_mask * (band_a * 0.6 + band_b * 0.4) * g_factor * 0.42;
        rgb = mix(rgb, vec3<f32>(0.76, 0.79, 0.82), clamp(mist, 0.0, 0.55));
    }
    if (effect_id == 9u && intensity > 0.01) {
        // Underwater gentle light caustic bands near the upper-middle depths.
        let c_wave = 0.5 + 0.5 * sin(in.uv.x * 24.0 + time * 2.2 + sin(in.uv.y * 16.0 - time * 1.4));
        let depth_fade = 1.0 - smoothstep(0.15, 0.95, in.uv.y);
        rgb = rgb + vec3<f32>(0.04, 0.11, 0.14) * c_wave * depth_fade * intensity;
    } else if (effect_id == 10u && intensity > 0.01) {
        // Sandstorm diagonal wind-streaked golden ochre haze.
        let streak = 0.5 + 0.5 * sin(in.uv.x * 15.0 + in.uv.y * 5.5 - time * 8.0);
        let gust = 0.5 + 0.5 * cos(in.uv.x * 27.0 + in.uv.y * 9.0 - time * 12.5);
        let haze = (0.35 + 0.65 * (streak * 0.65 + gust * 0.35)) * mist_strength * intensity * 0.38;
        rgb = mix(rgb, vec3<f32>(0.86, 0.68, 0.34), clamp(haze, 0.0, 0.48));
    } else if (effect_id == 11u && intensity > 0.01) {
        // Blizzard blowing snow veil.
        let flake_a = 0.5 + 0.5 * sin(in.uv.x * 22.0 - in.uv.y * 11.0 + time * 9.5);
        let flake_b = 0.5 + 0.5 * cos(in.uv.x * 38.0 - in.uv.y * 18.0 + time * 14.0);
        let veil = (0.28 + 0.72 * flake_a * flake_b) * mist_strength * intensity * 0.34;
        rgb = mix(rgb, vec3<f32>(0.84, 0.92, 1.0), clamp(veil, 0.0, 0.45));
    } else if (effect_id == 6u && intensity > 0.01) {
        // Nebula Pillar magenta-violet cosmic bloom shimmer.
        let pulse = 0.5 + 0.5 * sin(in.uv.x * 10.0 + in.uv.y * 8.0 - time * 1.9);
        rgb = rgb + vec3<f32>(0.10, 0.02, 0.14) * pulse * intensity;
    } else if (effect_id == 7u && intensity > 0.01) {
        // Stardust Pillar celestial starlight shimmer.
        let twinkle = 0.5 + 0.5 * sin(in.uv.x * 31.0 + time * 2.5) * cos(in.uv.y * 29.0 - time * 2.1);
        rgb = rgb + vec3<f32>(0.03, 0.09, 0.16) * twinkle * intensity;
    } else if (effect_id == 5u && intensity > 0.01) {
        // Vortex Pillar radial static scanline edge pulse.
        let static_band = 0.5 + 0.5 * sin(in.uv.y * effect.viewport.y * 0.35 + time * 18.0);
        let edge = smoothstep(0.35, 1.0, length((in.uv - vec2<f32>(0.5)) * 2.0) / 1.41421356);
        rgb = rgb + vec3<f32>(0.02, 0.10, 0.11) * static_band * edge * intensity;
    } else if ((effect_id == 4u || effect_id == 8u) && intensity > 0.01) {
        // Solar Pillar / Underworld lower warm ember glow.
        let ember = smoothstep(0.45, 1.0, in.uv.y) * (0.75 + 0.25 * sin(time * 3.0 + in.uv.x * 12.0));
        rgb = rgb + vec3<f32>(0.14, 0.04, 0.01) * ember * intensity;
    }

    // 4. Radial vignette and moody color wash.
    let centered = (in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let dist = clamp(length(centered) / 1.41421356, 0.0, 1.0);
    let vignette = smoothstep(0.30, 1.04, dist) * effect.vignette_and_fx.x * intensity;
    let wash = effect.vignette_color.a * intensity * 0.32;
    rgb = mix(rgb, effect.vignette_color.rgb, clamp(vignette + wash, 0.0, 0.88));

    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), sampled.a);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_effect_uniform_is_16_byte_aligned_and_pod() {
        assert_eq!(std::mem::size_of::<ScreenEffectUniform>(), 80);
        assert_eq!(std::mem::size_of::<ScreenEffectUniform>() % 16, 0);
        let zero = ScreenEffectUniform::zeroed();
        assert_eq!(zero.params, [0.0; 4]);
        let bytes = bytemuck::bytes_of(&zero);
        assert_eq!(bytes.len(), 80);
    }

    #[test]
    fn all_12_biome_shader_kinds_produce_distinct_valid_uniforms() {
        assert_eq!(BiomeShaderKind::ALL.len(), 12);
        let mut uniforms = Vec::new();
        for (expected_id, &kind) in BiomeShaderKind::ALL.iter().enumerate() {
            assert_eq!(kind.effect_id() as usize, expected_id);
            assert!(!kind.name().is_empty());
            let state = if kind == BiomeShaderKind::None {
                ScreenEffectState::none()
            } else {
                ScreenEffectState::new(kind, 1.0)
            };
            assert_eq!(state.is_active(), kind != BiomeShaderKind::None);
            let u = state.to_uniform(2.5, [1280.0, 720.0]);
            assert_eq!(u.params[0], expected_id as f32);
            assert_eq!(u.viewport[0], 1280.0);
            assert_eq!(u.viewport[1], 720.0);
            assert!((u.viewport[2] - 1.0 / 1280.0).abs() < 1e-6);
            assert!((u.viewport[3] - 1.0 / 720.0).abs() < 1e-6);
            for channel in u
                .params
                .iter()
                .chain(u.viewport.iter())
                .chain(u.color_grade.iter())
                .chain(u.vignette_and_fx.iter())
                .chain(u.vignette_color.iter())
            {
                assert!(channel.is_finite(), "non-finite uniform value for {kind:?}");
            }
            uniforms.push((kind, u));
        }

        // Every pair of shader kinds has distinct grading/effect signatures.
        for i in 0..uniforms.len() {
            for j in (i + 1)..uniforms.len() {
                assert_ne!(
                    uniforms[i].1, uniforms[j].1,
                    "{:?} and {:?} produced identical uniforms",
                    uniforms[i].0, uniforms[j].0
                );
            }
        }

        // Verify characteristic signatures for iconic shaders.
        let blood =
            ScreenEffectState::new(BiomeShaderKind::BloodMoon, 1.0).to_uniform(1.0, [800.0, 600.0]);
        assert!(blood.color_grade[0] > blood.color_grade[1]);
        assert!(blood.vignette_and_fx[0] > 0.4);

        let graveyard =
            ScreenEffectState::new(BiomeShaderKind::Graveyard, 1.0).to_uniform(1.0, [800.0, 600.0]);
        assert!(graveyard.color_grade[3] >= 0.65);
        assert!(graveyard.vignette_and_fx[2] > 0.5);

        let underworld = ScreenEffectState::new(BiomeShaderKind::Underworld, 1.0)
            .to_uniform(1.0, [800.0, 600.0]);
        assert!(underworld.vignette_and_fx[1] > 0.003);

        let underwater = ScreenEffectState::new(BiomeShaderKind::Underwater, 1.0)
            .to_uniform(1.0, [800.0, 600.0]);
        assert!(underwater.color_grade[2] > underwater.color_grade[0]);
        assert!(underwater.vignette_and_fx[1] > 0.002);
    }

    #[test]
    fn from_environment_respects_terraria_priority_order() {
        let neutral = ScreenEffectState::from_environment(EnvironmentShaderContext::default());
        assert_eq!(neutral.kind, BiomeShaderKind::None);
        assert!(!neutral.is_active());

        // Lunar Pillar overrides underwater, eclipse, and blood moon.
        let pillar = ScreenEffectState::from_environment(EnvironmentShaderContext {
            active_pillar: Some(LunarPillarMonolith::Nebula),
            underwater: true,
            blood_moon: true,
            is_daytime: false,
            ..Default::default()
        });
        assert_eq!(pillar.kind, BiomeShaderKind::NebulaPillar);

        // Solar Eclipse activates during daytime; Blood Moon activates at night.
        let eclipse = ScreenEffectState::from_environment(EnvironmentShaderContext {
            solar_eclipse: true,
            is_daytime: true,
            ..Default::default()
        });
        assert_eq!(eclipse.kind, BiomeShaderKind::SolarEclipse);

        let blood = ScreenEffectState::from_environment(EnvironmentShaderContext {
            blood_moon: true,
            is_daytime: false,
            graveyard_strength: 0.4,
            ..Default::default()
        });
        assert_eq!(blood.kind, BiomeShaderKind::BloodMoon);
        assert!((blood.graveyard_strength - 0.4).abs() < 1e-6);

        // Underworld detected via BiomeType::Underworld.
        let hell = ScreenEffectState::from_environment(EnvironmentShaderContext {
            biome: Some(BiomeType::Underworld),
            ..Default::default()
        });
        assert_eq!(hell.kind, BiomeShaderKind::Underworld);

        // Weather fallbacks.
        let blizzard = ScreenEffectState::from_environment(EnvironmentShaderContext {
            blizzard: true,
            ..Default::default()
        });
        assert_eq!(blizzard.kind, BiomeShaderKind::Blizzard);

        let sandstorm = ScreenEffectState::from_environment(EnvironmentShaderContext {
            sandstorm: true,
            ..Default::default()
        });
        assert_eq!(sandstorm.kind, BiomeShaderKind::Sandstorm);
    }

    #[test]
    fn post_process_wgsl_source_contains_required_bindings_and_compiles_with_wgpu() {
        assert!(POST_PROCESS_WGSL.contains("@group(0) @binding(0)"));
        assert!(POST_PROCESS_WGSL.contains("var t_scene: texture_2d<f32>;"));
        assert!(POST_PROCESS_WGSL.contains("@group(0) @binding(1)"));
        assert!(POST_PROCESS_WGSL.contains("var s_scene: sampler;"));
        assert!(POST_PROCESS_WGSL.contains("@group(1) @binding(0)"));
        assert!(POST_PROCESS_WGSL.contains("var<uniform> effect: ScreenEffectUniform;"));
        assert!(POST_PROCESS_WGSL.contains("fn vs_main"));
        assert!(POST_PROCESS_WGSL.contains("fn fs_main"));

        // Attempt real wgpu/naga shader module + pipeline validation when an adapter exists.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
        let adapter = crate::world_renderer::block_on_for_tests(instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: None,
                force_fallback_adapter: false,
            },
        ))
        .or_else(|| {
            crate::world_renderer::block_on_for_tests(instance.request_adapter(
                &wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
                    compatible_surface: None,
                    force_fallback_adapter: true,
                },
            ))
        });

        if let Some(adapter) = adapter {
            if let Ok((device, queue)) = crate::world_renderer::block_on_for_tests(
                adapter.request_device(&wgpu::DeviceDescriptor::default(), None),
            ) {
                let mut post = crate::pipeline::PostProcessPipeline::new(
                    &device,
                    wgpu::TextureFormat::Rgba8Unorm,
                    64,
                    64,
                );
                assert_eq!(post.target_size(), (64, 64));

                // Verify resize path updates target dimensions cleanly.
                post.ensure_scene_target(&device, 32, 32);
                assert_eq!(post.target_size(), (32, 32));

                let render_center_pixel = |post: &crate::pipeline::PostProcessPipeline,
                                           state: ScreenEffectState|
                 -> [u8; 4] {
                    let out_tex = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("PostProcess Test Output"),
                        size: wgpu::Extent3d {
                            width: 32,
                            height: 32,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::COPY_SRC,
                        view_formats: &[],
                    });
                    let out_view = out_tex.create_view(&wgpu::TextureViewDescriptor::default());
                    let readback = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("PostProcess Test Readback"),
                        size: 256 * 32,
                        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    let uniform = state.to_uniform(1.5, [32.0, 32.0]);
                    post.update_uniform(&queue, &uniform);

                    let mut encoder =
                        device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
                    {
                        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("Scene Clear"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: post.scene_view(),
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color {
                                        r: 0.5,
                                        g: 0.5,
                                        b: 0.5,
                                        a: 1.0,
                                    }),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                        });
                    }
                    {
                        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("PostProcess Pass"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &out_view,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                        });
                        post.draw_into_pass(&mut pass);
                    }
                    encoder.copy_texture_to_buffer(
                        wgpu::ImageCopyTexture {
                            texture: &out_tex,
                            mip_level: 0,
                            origin: wgpu::Origin3d::ZERO,
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::ImageCopyBuffer {
                            buffer: &readback,
                            layout: wgpu::ImageDataLayout {
                                offset: 0,
                                bytes_per_row: Some(256),
                                rows_per_image: Some(32),
                            },
                        },
                        wgpu::Extent3d {
                            width: 32,
                            height: 32,
                            depth_or_array_layers: 1,
                        },
                    );
                    queue.submit(std::iter::once(encoder.finish()));

                    let slice = readback.slice(..);
                    let (tx, rx) = std::sync::mpsc::channel();
                    slice.map_async(wgpu::MapMode::Read, move |res| {
                        let _ = tx.send(res);
                    });
                    device.poll(wgpu::Maintain::Wait);
                    rx.recv().unwrap().unwrap();
                    let data = slice.get_mapped_range();
                    let offset = 16 * 256 + 16 * 4;
                    let px = [
                        data[offset],
                        data[offset + 1],
                        data[offset + 2],
                        data[offset + 3],
                    ];
                    drop(data);
                    readback.unmap();
                    px
                };

                let neutral = render_center_pixel(&post, ScreenEffectState::none());
                assert!((i16::from(neutral[0]) - 128).abs() <= 2);
                assert!((i16::from(neutral[1]) - 128).abs() <= 2);
                assert!((i16::from(neutral[2]) - 128).abs() <= 2);

                let blood = render_center_pixel(
                    &post,
                    ScreenEffectState::new(BiomeShaderKind::BloodMoon, 1.0),
                );
                assert!(
                    blood[0] > blood[1] + 25 && blood[0] > blood[2] + 25,
                    "Blood Moon shader should grade scene crimson: {blood:?}"
                );

                let water = render_center_pixel(
                    &post,
                    ScreenEffectState::new(BiomeShaderKind::Underwater, 1.0),
                );
                assert!(
                    water[2] > water[0] + 25,
                    "Underwater shader should grade scene aquatic blue: {water:?}"
                );

                // Every active biome/event/monolith shader executes cleanly on GPU and alters mid-gray.
                for &kind in &BiomeShaderKind::ALL[1..] {
                    let px = render_center_pixel(&post, ScreenEffectState::new(kind, 1.0));
                    assert_eq!(px[3], 255, "{kind:?} should preserve opaque alpha");
                    assert_ne!(
                        [px[0], px[1], px[2]],
                        [neutral[0], neutral[1], neutral[2]],
                        "{kind:?} should visibly transform neutral gray scene"
                    );
                }
            }
        }
    }
}
