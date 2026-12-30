//! Authentic Terraria 1.4.5.0 wing flight, hovering, gliding, and fall-damage immunity.

use crate::player_state::PlayerState;
use glam::Vec2;
use terraria_core::prelude::ItemId;

/// Soaring Insignia (Empress of Light Expert drop): grants infinite wing flight time.
pub const SOARING_INSIGNIA_ID: ItemId = ItemId(4989);

/// Terminal downward fall speed (px/tick) when slow-fall gliding with depleted wing time.
pub const WING_GLIDE_MAX_FALL_SPEED: f32 = 2.0;

/// Authentic flight performance parameters for a pair of Terraria wings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WingStats {
    /// Total powered flight time in 60 Hz ticks (e.g. 25 for Fledgling, 180 for Celestial).
    pub fly_time: u32,
    /// Maximum horizontal air speed while flying (px/tick).
    pub max_horiz_speed: f32,
    /// Horizontal and vertical acceleration multiplier.
    pub accel_mult: f32,
    /// Whether the wings support horizontal hovering by holding Down + Jump.
    pub has_hover: bool,
    /// Horizontal boost speed while hovering (px/tick).
    pub hover_speed: f32,
    /// Whether the wings gain enhanced speed and ascent while submerged in liquid (e.g. Fishron).
    pub liquid_boost: bool,
}

/// Resulting flight mode produced by a single tick of [`step_wing_flight`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WingFlightOutcome {
    /// Jump not held; wings are idle.
    Inactive,
    /// Powered upward wing thrust is active (`wing_time > 0` or infinite).
    Flying,
    /// Horizontal hover is active (`has_hover && holding_down && holding_jump`).
    Hovering,
    /// Wing flight time is depleted while holding Jump; slow-fall gliding is active.
    Gliding,
}

/// Returns authentic Terraria 1.4.5.0 [`WingStats`] for all iconic wing items.
pub const fn wing_stats_for_item(item_id: ItemId) -> Option<WingStats> {
    match item_id.0 {
        // Pre-Hardmode: Fledgling Wings (25 ticks)
        4978 => Some(WingStats {
            fly_time: 25,
            max_horiz_speed: 3.0,
            accel_mult: 1.0,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Early Hardmode Tier 1: Demon (492) / Angel (493) Wings (100 ticks)
        492 | 493 => Some(WingStats {
            fly_time: 100,
            max_horiz_speed: 6.25,
            accel_mult: 1.0,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Fin Wings (2494): Early Hardmode with liquid mobility boost (100 ticks)
        2494 => Some(WingStats {
            fly_time: 100,
            max_horiz_speed: 6.25,
            accel_mult: 1.0,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: true,
        }),
        // Mid-Early Hardmode Tier 2: Fairy / Jetpack (748, 761) (130 ticks)
        748 | 761 => Some(WingStats {
            fly_time: 130,
            max_horiz_speed: 6.75,
            accel_mult: 1.05,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Frozen / Harpy / Bone Wings (785, 786) (140 ticks)
        785 | 786 => Some(WingStats {
            fly_time: 140,
            max_horiz_speed: 6.75,
            accel_mult: 1.1,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Hardmode Tier 3: Leaf (1162), Bat (1165), Bee (1515) (150 ticks)
        1162 | 1165 | 1515 => Some(WingStats {
            fly_time: 150,
            max_horiz_speed: 7.0,
            accel_mult: 1.15,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Betsy's Wings (3883): Post-Golem Old One's Army hover wings (150 ticks + hover)
        3883 => Some(WingStats {
            fly_time: 150,
            max_horiz_speed: 7.5,
            accel_mult: 1.5,
            has_hover: true,
            hover_speed: 10.5,
            liquid_boost: false,
        }),
        // Post-Mech / Plantera Tier 4: Flame (821), Spectre / Frozen (822) (160 ticks)
        821 | 822 => Some(WingStats {
            fly_time: 160,
            max_horiz_speed: 7.5,
            accel_mult: 1.25,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Post-Golem / Event Tier 5: Beetle (823, 2280), Tattered Fairy (1797), Festive (1830), Mothron (2770) (160 ticks)
        823 | 1797 | 1830 | 2280 | 2770 => Some(WingStats {
            fly_time: 160,
            max_horiz_speed: 7.5,
            accel_mult: 1.35,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Spooky / Hoverboard (1866): 170 ticks with horizontal hover capability
        1866 => Some(WingStats {
            fly_time: 170,
            max_horiz_speed: 7.5,
            accel_mult: 1.35,
            has_hover: true,
            hover_speed: 9.5,
            liquid_boost: false,
        }),
        // Tattered Fairy / Festive (1871): 170 ticks
        1871 => Some(WingStats {
            fly_time: 170,
            max_horiz_speed: 7.5,
            accel_mult: 1.35,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Duke Fishron Wings (2609): 180 ticks + liquid boost
        2609 => Some(WingStats {
            fly_time: 180,
            max_horiz_speed: 8.0,
            accel_mult: 1.6,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: true,
        }),
        // Empress Wings (4823): 180 ticks + fast vertical ascent
        4823 => Some(WingStats {
            fly_time: 180,
            max_horiz_speed: 8.0,
            accel_mult: 1.75,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Lunar Pillar Tier: Solar Wings (3468) / Stardust Wings (3471) (180 ticks)
        3468 | 3471 => Some(WingStats {
            fly_time: 180,
            max_horiz_speed: 9.0,
            accel_mult: 2.0,
            has_hover: false,
            hover_speed: 0.0,
            liquid_boost: false,
        }),
        // Lunar Pillar Hover Tier: Vortex Booster (3469) / Nebula Mantle (3470) (180 ticks + hover)
        3469 | 3470 => Some(WingStats {
            fly_time: 180,
            max_horiz_speed: 7.5,
            accel_mult: 1.75,
            has_hover: true,
            hover_speed: 11.5,
            liquid_boost: false,
        }),
        // Moon Lord Expert Endgame: Celestial Starboard (4954) (180 ticks + fast hover)
        4954 => Some(WingStats {
            fly_time: 180,
            max_horiz_speed: 9.0,
            accel_mult: 2.25,
            has_hover: true,
            hover_speed: 13.5,
            liquid_boost: false,
        }),
        _ => None,
    }
}

/// Returns the [`WingStats`] for the first equipped wing accessory in active accessory slots.
pub fn equipped_wing_stats(player: &PlayerState) -> Option<WingStats> {
    let difficulty = u8::from(player.demon_heart_used || player.inventory.demon_heart_used);
    equipped_wing_stats_with_difficulty(player, difficulty)
}

/// Returns the [`WingStats`] for equipped wings evaluated with a specific world difficulty.
pub fn equipped_wing_stats_with_difficulty(
    player: &PlayerState,
    difficulty: u8,
) -> Option<WingStats> {
    let active_slots = player.active_accessory_slots(difficulty);
    player.inventory.accessories[..active_slots]
        .iter()
        .filter(|item| !item.is_empty())
        .find_map(|item| wing_stats_for_item(item.id))
}

/// Returns `true` if the player has Soaring Insignia (`ItemId(4989)`) equipped, granting infinite flight.
#[inline]
pub fn has_soaring_insignia(player: &PlayerState) -> bool {
    player.inventory.has_accessory(SOARING_INSIGNIA_ID)
}

/// Returns `true` whenever any pair of wings is equipped (grants automatic fall-damage immunity).
#[inline]
pub fn player_has_wings(player: &PlayerState) -> bool {
    equipped_wing_stats(player).is_some()
}

/// Advances Terraria wing flight physics for 1 tick (60 Hz).
///
/// - When `holding_jump` and (`*wing_time > 0` or `infinite_flight`):
///   - If `stats.has_hover && holding_down`: locks `velocity.y = 0.0` and boosts horizontal speed toward `stats.hover_speed`.
///   - Otherwise: applies upward wing thrust (against `gravity_sign`) and horizontal air control up to `stats.max_horiz_speed`.
///   - Liquid boost wings (e.g. Fishron Wings) gain +25% ascent and horizontal speed in liquids.
///   - Consumes 1 tick of `*wing_time` unless `infinite_flight` (Soaring Insignia) is active.
/// - When `holding_jump` and `*wing_time == 0` and `!infinite_flight`:
///   - Enters slow-fall gliding, clamping downward velocity to [`WING_GLIDE_MAX_FALL_SPEED`] (`2.0 px/tick`).
#[allow(clippy::too_many_arguments)]
pub fn step_wing_flight(
    velocity: &mut Vec2,
    wing_time: &mut u32,
    stats: WingStats,
    holding_jump: bool,
    holding_down: bool,
    move_axis: f32,
    gravity_sign: f32,
    infinite_flight: bool,
    in_liquid: bool,
) -> WingFlightOutcome {
    if !holding_jump {
        return WingFlightOutcome::Inactive;
    }

    let sign = if gravity_sign < 0.0 { -1.0 } else { 1.0 };
    let liquid_mult = if in_liquid && stats.liquid_boost {
        1.25
    } else {
        1.0
    };

    if *wing_time > 0 || infinite_flight {
        if !infinite_flight {
            *wing_time = wing_time.saturating_sub(1);
        }

        // Horizontal hover mode (Down + Jump on hover-capable wings)
        if stats.has_hover && holding_down {
            velocity.y = 0.0;
            if move_axis.abs() > 0.05 {
                let target_vx = move_axis.signum() * stats.hover_speed * liquid_mult;
                let accel = 0.5 * stats.accel_mult.max(1.0) * liquid_mult;
                if target_vx > velocity.x {
                    velocity.x = (velocity.x + accel).min(target_vx);
                } else {
                    velocity.x = (velocity.x - accel).max(target_vx);
                }
            }
            return WingFlightOutcome::Hovering;
        }

        // Powered upward wing thrust
        let max_ascent = (5.0 * stats.accel_mult.sqrt() * liquid_mult).clamp(4.5, 9.5);
        let vy_signed = velocity.y * sign;
        let thrust = if vy_signed > 0.0 {
            // Arrest falling rapidly when engaging wings mid-fall
            (1.25 * stats.accel_mult.max(1.0) * liquid_mult).max(1.25)
        } else {
            0.55 * stats.accel_mult.max(1.0) * liquid_mult
        };
        let next_vy_signed = (vy_signed - thrust).max(-max_ascent);
        velocity.y = next_vy_signed * sign;

        // Horizontal air control scaled to wing tier
        if move_axis.abs() > 0.05 {
            let max_hx = stats.max_horiz_speed * liquid_mult;
            let accel = 0.15 * stats.accel_mult.max(1.0) * liquid_mult;
            let dir = move_axis.signum();
            if dir > 0.0 && velocity.x < max_hx {
                velocity.x = (velocity.x + accel).min(max_hx);
            } else if dir < 0.0 && velocity.x > -max_hx {
                velocity.x = (velocity.x - accel).max(-max_hx);
            }
        }

        WingFlightOutcome::Flying
    } else {
        // Slow-fall gliding once wing flight stamina is exhausted
        let vy_signed = velocity.y * sign;
        if vy_signed > WING_GLIDE_MAX_FALL_SPEED {
            velocity.y = WING_GLIDE_MAX_FALL_SPEED * sign;
        }
        WingFlightOutcome::Gliding
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::WorldPos;
    use terraria_items::prelude::Item;

    #[test]
    fn wing_stats_cover_all_iconic_tiers() {
        let fledgling = wing_stats_for_item(ItemId(4978)).unwrap();
        assert_eq!(fledgling.fly_time, 25);
        assert!(!fledgling.has_hover);

        let angel = wing_stats_for_item(ItemId(493)).unwrap();
        let demon = wing_stats_for_item(ItemId(492)).unwrap();
        assert_eq!(angel.fly_time, 100);
        assert_eq!(demon.fly_time, 100);

        for id in [748, 761, 785, 786] {
            let stats = wing_stats_for_item(ItemId(id)).unwrap();
            assert!((130..=140).contains(&stats.fly_time), "wing {id}");
        }

        for id in [1162, 821, 1165, 1515, 822] {
            let stats = wing_stats_for_item(ItemId(id)).unwrap();
            assert!((150..=160).contains(&stats.fly_time), "wing {id}");
        }

        for id in [823, 1830, 1866, 1871, 2770] {
            let stats = wing_stats_for_item(ItemId(id)).unwrap();
            assert!((160..=170).contains(&stats.fly_time), "wing {id}");
        }

        let fishron = wing_stats_for_item(ItemId(2609)).unwrap();
        assert_eq!(fishron.fly_time, 180);
        assert!(fishron.liquid_boost);

        let solar = wing_stats_for_item(ItemId(3468)).unwrap();
        let stardust = wing_stats_for_item(ItemId(3471)).unwrap();
        assert_eq!(solar.fly_time, 180);
        assert_eq!(stardust.fly_time, 180);

        let vortex = wing_stats_for_item(ItemId(3469)).unwrap();
        let nebula = wing_stats_for_item(ItemId(3470)).unwrap();
        assert_eq!(vortex.fly_time, 180);
        assert!(vortex.has_hover);
        assert_eq!(nebula.fly_time, 180);
        assert!(nebula.has_hover);

        let empress = wing_stats_for_item(ItemId(4823)).unwrap();
        assert_eq!(empress.fly_time, 180);

        let starboard = wing_stats_for_item(ItemId(4954)).unwrap();
        assert_eq!(starboard.fly_time, 180);
        assert!(starboard.has_hover);
        assert!(starboard.hover_speed > vortex.hover_speed);

        assert!(wing_stats_for_item(ItemId(2)).is_none());
    }

    #[test]
    fn wing_flight_hover_glide_and_soaring_insignia() {
        let mut player = PlayerState::new("Flyer", WorldPos::ZERO);
        assert!(!player_has_wings(&player));
        assert!(!has_soaring_insignia(&player));

        player.inventory.accessories[0] = Item::new(ItemId(4954), 1); // Celestial Starboard
        assert!(player_has_wings(&player));
        let stats = equipped_wing_stats(&player).unwrap();
        let mut vel = Vec2::new(0.0, 5.0);
        let mut wing_time = 2;

        // Powered flight arrests fall and consumes wing_time
        let out = step_wing_flight(
            &mut vel,
            &mut wing_time,
            stats,
            true,
            false,
            1.0,
            1.0,
            false,
            false,
        );
        assert_eq!(out, WingFlightOutcome::Flying);
        assert_eq!(wing_time, 1);
        assert!(vel.y < 5.0);
        assert!(vel.x > 0.0);

        // Hover locks vertical velocity to 0 and accelerates horizontally
        let out_hover = step_wing_flight(
            &mut vel,
            &mut wing_time,
            stats,
            true,
            true,
            1.0,
            1.0,
            false,
            false,
        );
        assert_eq!(out_hover, WingFlightOutcome::Hovering);
        assert_eq!(vel.y, 0.0);
        assert_eq!(wing_time, 0);

        // Depleted wing_time glides at <= 2.0 px/tick
        vel.y = 9.0;
        let out_glide = step_wing_flight(
            &mut vel,
            &mut wing_time,
            stats,
            true,
            false,
            0.0,
            1.0,
            false,
            false,
        );
        assert_eq!(out_glide, WingFlightOutcome::Gliding);
        assert_eq!(vel.y, WING_GLIDE_MAX_FALL_SPEED);

        // Soaring Insignia grants infinite flight even at wing_time == 0
        player.inventory.accessories[1] = Item::new(SOARING_INSIGNIA_ID, 1);
        assert!(has_soaring_insignia(&player));
        vel.y = 0.0;
        let out_inf = step_wing_flight(
            &mut vel,
            &mut wing_time,
            stats,
            true,
            false,
            1.0,
            1.0,
            has_soaring_insignia(&player),
            false,
        );
        assert_eq!(out_inf, WingFlightOutcome::Flying);
        assert_eq!(wing_time, 0);
        assert!(vel.y < 0.0);
    }

    #[test]
    fn fishron_wings_get_liquid_boost() {
        let stats = wing_stats_for_item(ItemId(2609)).unwrap();
        let mut vel_air = Vec2::ZERO;
        let mut vel_water = Vec2::ZERO;
        let mut t1 = 180;
        let mut t2 = 180;

        for _ in 0..20 {
            step_wing_flight(
                &mut vel_air,
                &mut t1,
                stats,
                true,
                false,
                1.0,
                1.0,
                false,
                false,
            );
            step_wing_flight(
                &mut vel_water,
                &mut t2,
                stats,
                true,
                false,
                1.0,
                1.0,
                false,
                true,
            );
        }
        assert!(vel_water.x > vel_air.x);
        assert!(vel_water.y < vel_air.y);
    }
}
