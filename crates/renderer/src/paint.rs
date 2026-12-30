//! Authentic Terraria 1.4.5.0 tile & wall paint (`PaintID 0..=31`) and coating transforms.
//!
//! Supports all 31 official Terraria paints:
//! - `1..=12`: Standard paints (luminance-preserving vibrant tints)
//! - `13..=24`: Deep paints (higher-saturation chromatic shift preserving luminance)
//! - `25`: Black, `26`: White, `27`: Gray, `28`: Brown
//! - `29`: Shadow (crushes RGB to near-black silhouette)
//! - `30`: Negative (RGB channel inversion)
//! - `31`: Illuminant (fullbright emissive paint)
//!
//! Plus Terraria 1.4.4+ Echo Coating (`invisible` + `echo_sight_active`) and Illuminant Coating (`fullbright`).

/// Official Terraria `Terraria.ID.PaintID` constants (`0..=31`).
pub mod paint_id {
    pub const NONE: u8 = 0;

    // Standard paints (1..=12)
    pub const RED: u8 = 1;
    pub const ORANGE: u8 = 2;
    pub const YELLOW: u8 = 3;
    pub const LIME: u8 = 4;
    pub const GREEN: u8 = 5;
    pub const TEAL: u8 = 6;
    pub const CYAN: u8 = 7;
    pub const SKY_BLUE: u8 = 8;
    pub const BLUE: u8 = 9;
    pub const PURPLE: u8 = 10;
    pub const VIOLET: u8 = 11;
    pub const PINK: u8 = 12;

    // Deep paints (13..=24)
    pub const DEEP_RED: u8 = 13;
    pub const DEEP_ORANGE: u8 = 14;
    pub const DEEP_YELLOW: u8 = 15;
    pub const DEEP_LIME: u8 = 16;
    pub const DEEP_GREEN: u8 = 17;
    pub const DEEP_TEAL: u8 = 18;
    pub const DEEP_CYAN: u8 = 19;
    pub const DEEP_SKY_BLUE: u8 = 20;
    pub const DEEP_BLUE: u8 = 21;
    pub const DEEP_PURPLE: u8 = 22;
    pub const DEEP_VIOLET: u8 = 23;
    pub const DEEP_PINK: u8 = 24;

    // Neutral & special paints (25..=31)
    pub const BLACK: u8 = 25;
    pub const WHITE: u8 = 26;
    pub const GRAY: u8 = 27;
    pub const BROWN: u8 = 28;
    pub const SHADOW: u8 = 29;
    pub const NEGATIVE: u8 = 30;
    pub const ILLUMINANT: u8 = 31;

    /// Highest valid Terraria PaintID (`31`).
    pub const MAX_PAINT_ID: u8 = 31;
}

/// 12 base chromatic hue targets shared by standard (`1..=12`) and deep (`13..=24`) paints.
const CHROMATIC_HUES: [[f32; 3]; 12] = [
    [1.0, 0.0, 0.0], // 1 / 13: Red
    [1.0, 0.5, 0.0], // 2 / 14: Orange
    [1.0, 1.0, 0.0], // 3 / 15: Yellow
    [0.5, 1.0, 0.0], // 4 / 16: Lime
    [0.0, 1.0, 0.0], // 5 / 17: Green
    [0.0, 1.0, 0.5], // 6 / 18: Teal
    [0.0, 1.0, 1.0], // 7 / 19: Cyan
    [0.0, 0.5, 1.0], // 8 / 20: Sky Blue
    [0.0, 0.0, 1.0], // 9 / 21: Blue
    [0.5, 0.0, 1.0], // 10 / 22: Purple
    [1.0, 0.0, 1.0], // 11 / 23: Violet
    [1.0, 0.0, 0.5], // 12 / 24: Pink
];

/// Returns `true` if `paint_id` is `PaintID::ILLUMINANT` (`31`), which forces fullbright lighting.
#[inline]
pub const fn is_illuminant_paint(paint_id: u8) -> bool {
    paint_id == paint_id::ILLUMINANT
}

/// Computes Rec.601 perceived luminance in `[0.0, 1.0]` for normalized RGB channels.
#[inline]
fn perceived_luminance(rgb: [f32; 3]) -> f32 {
    0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2]
}

#[inline]
fn f32_to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Tints a pixel toward `hue` with configurable `saturation` while preserving luminance ordering.
///
/// Standard paints (`deep = false`) apply a gentle perceived-luminance compensation gain so
/// tinted blocks stay bright and readable; deep paints (`deep = true`) preserve full chroma depth
/// with strictly higher saturation.
fn apply_luminance_preserving_tint(
    base_lum: f32,
    hue: [f32; 3],
    saturation: f32,
    deep: bool,
) -> [u8; 3] {
    let sat = saturation.clamp(0.0, 1.0);
    let tint = [
        1.0 + (hue[0] - 1.0) * sat,
        1.0 + (hue[1] - 1.0) * sat,
        1.0 + (hue[2] - 1.0) * sat,
    ];
    let gain = if deep {
        1.0
    } else {
        let tint_lum = perceived_luminance(tint).max(1e-4);
        (1.0 / tint_lum.sqrt()).clamp(0.95, 1.22)
    };
    let scale = base_lum * gain;
    [
        f32_to_u8(tint[0] * scale),
        f32_to_u8(tint[1] * scale),
        f32_to_u8(tint[2] * scale),
    ]
}

/// Applies any of Terraria's 31 authentic `PaintID` color transforms (`0..=31`) to `base_rgba`.
///
/// Alpha (`base_rgba[3]`) is always preserved unchanged. Out-of-range IDs (`> 31`) are treated
/// as unpainted (`PaintID::NONE`).
pub fn apply_paint(base_rgba: [u8; 4], paint_id: u8) -> [u8; 4] {
    let a = base_rgba[3];
    if a == 0 || paint_id == paint_id::NONE || paint_id > paint_id::MAX_PAINT_ID {
        return base_rgba;
    }

    let r = f32::from(base_rgba[0]) / 255.0;
    let g = f32::from(base_rgba[1]) / 255.0;
    let b = f32::from(base_rgba[2]) / 255.0;
    let lum = perceived_luminance([r, g, b]);

    let rgb = match paint_id {
        // Standard paints 1..=12: preserve pixel luminance with moderate chroma tint.
        1..=12 => {
            let hue = CHROMATIC_HUES[usize::from(paint_id - 1)];
            apply_luminance_preserving_tint(lum, hue, 0.60, false)
        }
        // Deep paints 13..=24: higher saturation and richer chromatic depth while preserving luminance order.
        13..=24 => {
            let hue = CHROMATIC_HUES[usize::from(paint_id - 13)];
            apply_luminance_preserving_tint(lum, hue, 0.96, true)
        }
        // 25: Black paint — charcoal darkening while keeping subtle texture shading.
        paint_id::BLACK => {
            let v = f32_to_u8(lum * 0.28);
            [v, v, v]
        }
        // 26: White paint — bright desaturation lifting toward pure white while keeping highlight contrast.
        paint_id::WHITE => {
            let v = f32_to_u8(0.45 + lum * 0.55);
            [v, v, v]
        }
        // 27: Gray paint — neutral luminance-matched grayscale.
        paint_id::GRAY => {
            let v = f32_to_u8(lum);
            [v, v, v]
        }
        // 28: Brown paint — warm earthy brown preserving luminance.
        paint_id::BROWN => {
            let brown_hue = [0.76, 0.50, 0.30];
            apply_luminance_preserving_tint(lum, brown_hue, 0.85, false)
        }
        // 29: Shadow paint — crushes RGB down to pitch-black silhouette regardless of base color.
        paint_id::SHADOW => {
            let v = f32_to_u8(lum * 0.03);
            [v, v, v]
        }
        // 30: Negative paint — exact RGB channel inversion.
        paint_id::NEGATIVE => [
            255u8.saturating_sub(base_rgba[0]),
            255u8.saturating_sub(base_rgba[1]),
            255u8.saturating_sub(base_rgba[2]),
        ],
        // 31: Illuminant paint — preserves base RGB (fullbright lighting applied via coating/light stage).
        paint_id::ILLUMINANT => [base_rgba[0], base_rgba[1], base_rgba[2]],
        _ => [base_rgba[0], base_rgba[1], base_rgba[2]],
    };

    [rgb[0], rgb[1], rgb[2], a]
}

/// Applies Terraria 1.4.4+ Echo Coating (`invisible`) and Illuminant Coating (`fullbright`).
///
/// - If `invisible && !echo_sight_active`, the tile/wall is completely hidden and returns `None`.
/// - If `invisible && echo_sight_active`, the Echo-coated tile/wall is revealed cleanly.
/// - If `fullbright`, lighting is forced to at least `[1.0, 1.0, 1.0]`.
pub fn apply_coatings(
    rgba: [u8; 4],
    light_rgb: [f32; 3],
    invisible: bool,
    fullbright: bool,
    echo_sight_active: bool,
) -> Option<([u8; 4], [f32; 3])> {
    if invisible && !echo_sight_active {
        return None;
    }

    let effective_light = if fullbright {
        [
            light_rgb[0].max(1.0),
            light_rgb[1].max(1.0),
            light_rgb[2].max(1.0),
        ]
    } else {
        light_rgb
    };

    Some((rgba, effective_light))
}

/// Convenience helper combining [`apply_paint`] and [`apply_coatings`], treating legacy
/// `PaintID::ILLUMINANT` (`31`) as also enabling fullbright lighting.
pub fn apply_paint_and_coatings(
    base_rgba: [u8; 4],
    light_rgb: [f32; 3],
    paint_id: u8,
    invisible: bool,
    fullbright: bool,
    echo_sight_active: bool,
) -> Option<([u8; 4], [f32; 3])> {
    let painted = apply_paint(base_rgba, paint_id);
    apply_coatings(
        painted,
        light_rgb,
        invisible,
        fullbright || is_illuminant_paint(paint_id),
        echo_sight_active,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chroma(rgba: [u8; 4]) -> u8 {
        let max_c = rgba[0].max(rgba[1]).max(rgba[2]);
        let min_c = rgba[0].min(rgba[1]).min(rgba[2]);
        max_c - min_c
    }

    fn luma_u8(rgba: [u8; 4]) -> f32 {
        0.299 * f32::from(rgba[0]) + 0.587 * f32::from(rgba[1]) + 0.114 * f32::from(rgba[2])
    }

    #[test]
    fn test_unpainted_and_transparent_pixels_preserve_input() {
        let base = [142, 118, 95, 220];
        assert_eq!(apply_paint(base, paint_id::NONE), base);
        assert_eq!(apply_paint(base, 99), base);
        assert_eq!(
            apply_paint([100, 150, 200, 0], paint_id::RED),
            [100, 150, 200, 0]
        );
    }

    #[test]
    fn test_all_12_standard_and_12_deep_paints_are_distinct_and_preserve_luminance_order() {
        let dark = [60, 60, 60, 255];
        let mid = [140, 140, 140, 255];
        let bright = [210, 210, 210, 255];

        let mut standard_outputs = Vec::new();
        for id in 1..=12 {
            let d = apply_paint(dark, id);
            let m = apply_paint(mid, id);
            let b = apply_paint(bright, id);
            assert_eq!(d[3], 255);
            assert!(
                luma_u8(d) < luma_u8(m) && luma_u8(m) < luma_u8(b),
                "standard paint {id} must preserve luminance ordering"
            );
            // Deep variant (id + 12) must have strictly stronger chroma than standard variant.
            let deep_m = apply_paint(mid, id + 12);
            assert!(
                chroma(deep_m) > chroma(m),
                "deep paint {} should be more saturated than standard paint {id}: deep={deep_m:?} std={m:?}",
                id + 12
            );
            standard_outputs.push(m);
        }

        // All 12 standard hues yield distinct RGB colors.
        for i in 0..standard_outputs.len() {
            for j in (i + 1)..standard_outputs.len() {
                assert_ne!(
                    standard_outputs[i],
                    standard_outputs[j],
                    "paints {} and {} collided",
                    i + 1,
                    j + 1
                );
            }
        }
    }

    #[test]
    fn test_neutral_and_special_paints_25_through_31() {
        let base = [160, 120, 80, 200];

        let black = apply_paint(base, paint_id::BLACK);
        assert_eq!(black[3], 200);
        assert!(black[0] == black[1] && black[1] == black[2]);
        assert!(black[0] < 60);

        let white = apply_paint(base, paint_id::WHITE);
        assert_eq!(white[3], 200);
        assert!(white[0] == white[1] && white[1] == white[2]);
        assert!(white[0] > 175);

        let gray = apply_paint(base, paint_id::GRAY);
        assert_eq!(gray[3], 200);
        assert!(gray[0] == gray[1] && gray[1] == gray[2]);
        assert!((luma_u8(gray) - luma_u8(base)).abs() <= 1.5);

        let brown = apply_paint(base, paint_id::BROWN);
        assert_eq!(brown[3], 200);
        assert!(brown[0] > brown[1] && brown[1] > brown[2]);

        let shadow = apply_paint([255, 255, 255, 255], paint_id::SHADOW);
        assert!(shadow[0] <= 10 && shadow[1] <= 10 && shadow[2] <= 10);
        assert_eq!(shadow[3], 255);

        let negative = apply_paint(base, paint_id::NEGATIVE);
        assert_eq!(negative, [95, 135, 175, 200]);

        let illuminant = apply_paint(base, paint_id::ILLUMINANT);
        assert_eq!(illuminant, base);
        assert!(is_illuminant_paint(paint_id::ILLUMINANT));
    }

    #[test]
    fn test_apply_coatings_echo_and_illuminant() {
        let rgba = [180, 140, 100, 255];
        let dark_light = [0.1, 0.15, 0.2];

        // Normal visible tile keeps original light.
        assert_eq!(
            apply_coatings(rgba, dark_light, false, false, false),
            Some((rgba, dark_light))
        );

        // Echo-coated invisible tile is hidden without Echo Sight.
        assert_eq!(apply_coatings(rgba, dark_light, true, false, false), None);

        // Echo-coated tile becomes visible with Echo Sight active.
        assert_eq!(
            apply_coatings(rgba, dark_light, true, false, true),
            Some((rgba, dark_light))
        );

        // Illuminant Coating forces fullbright [1.0, 1.0, 1.0].
        assert_eq!(
            apply_coatings(rgba, dark_light, false, true, false),
            Some((rgba, [1.0, 1.0, 1.0]))
        );

        // Combined PaintID::ILLUMINANT + Echo Coating + Echo Sight.
        assert_eq!(
            apply_paint_and_coatings(rgba, dark_light, paint_id::ILLUMINANT, true, false, true),
            Some((rgba, [1.0, 1.0, 1.0]))
        );
    }
}
