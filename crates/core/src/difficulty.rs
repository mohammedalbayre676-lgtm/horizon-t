//! Difficulty factors retain fractional Journey settings and the Worthy upgrade.

pub fn journey_factor_from_slider(value: f32) -> Option<f32> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return None;
    }
    Some(if value <= 0.33 {
        0.5 + value / 0.33 * 0.5
    } else {
        1.0 + (value - 0.33) / 0.67 * 2.0
    })
}

pub fn journey_slider_from_factor(factor: f32) -> Option<f32> {
    if !factor.is_finite() || !(0.5..=3.0).contains(&factor) {
        return None;
    }
    Some(if factor <= 1.0 {
        (factor - 0.5) * 0.66
    } else {
        0.33 + (factor - 1.0) * 0.335
    })
}

pub fn world_difficulty_factor(mode: u8, journey: f32, worthy: bool) -> f32 {
    let base = match mode {
        1 => 2.0,
        2 => 3.0,
        3 => {
            if journey.is_finite() {
                journey.clamp(0.5, 3.0)
            } else {
                0.5
            }
        }
        _ => 1.0,
    };
    base + if worthy { 1.0 } else { 0.0 }
}

pub fn difficulty_ai_mode(factor: f32) -> u8 {
    if factor >= 3.0 {
        2
    } else if factor >= 2.0 {
        1
    } else {
        0
    }
}

pub fn enemy_coin_multiplier(factor: f32) -> f64 {
    let factor = if factor.is_finite() {
        f64::from(factor.clamp(0.5, 4.0))
    } else {
        1.0
    };
    if factor <= 1.0 {
        1.0
    } else if factor < 2.0 {
        1.0 + (factor - 1.0) * 1.5
    } else if factor <= 3.0 {
        2.5
    } else {
        2.5 + factor - 3.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journey_knots_fractional_roundtrips_and_invalid_inputs_are_explicit() {
        for (slider, factor) in [(0.0, 0.5), (0.33, 1.0), (0.665, 2.0), (1.0, 3.0)] {
            assert!((journey_factor_from_slider(slider).unwrap() - factor).abs() < 0.000001);
            assert!((journey_slider_from_factor(factor).unwrap() - slider).abs() < 0.000001);
        }
        for step in 0..=250 {
            let factor = 0.5 + step as f32 / 100.0;
            assert!(
                (journey_factor_from_slider(journey_slider_from_factor(factor).unwrap()).unwrap()
                    - factor)
                    .abs()
                    < 0.000001
            );
        }
        for value in [f32::NAN, f32::INFINITY, -0.1, 1.1] {
            assert!(journey_factor_from_slider(value).is_none());
        }
        for value in [f32::NAN, f32::INFINITY, 0.4, 3.1] {
            assert!(journey_slider_from_factor(value).is_none());
        }
    }
    #[test]
    fn worthy_adds_one_factor_without_discarding_fractional_journey_settings() {
        for (mode, expected) in [(0, 2.0), (1, 3.0), (2, 4.0), (3, 1.5)] {
            assert_eq!(world_difficulty_factor(mode, 0.5, true), expected);
        }
        assert_eq!(difficulty_ai_mode(1.999), 0);
        assert_eq!(difficulty_ai_mode(2.0), 1);
        assert_eq!(difficulty_ai_mode(3.0), 2);
        assert_eq!(world_difficulty_factor(3, 1.75, true), 2.75);
    }
}
