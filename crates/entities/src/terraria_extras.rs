//! Terraria 1.4.5.0 gameplay extras: Bug Net critter catching, Golf physics & scoring,
//! and Town Pets + all 8 Town Slimes.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use terraria_core::prelude::{NpcId, TilePos};

// ============================================================================
// 1. Bug Net Critter Catching
// ============================================================================

/// Authentic Terraria 1.4.5.0 Bug Net tiers keyed by canonical `ItemID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u16)]
pub enum BugNetKind {
    /// Regular Bug Net (`ItemID 1991`): catches standard critters, cannot catch Underworld lava critters.
    Regular = 1991,
    /// Golden Bug Net (`ItemID 3183`): Angler reward; fast swing, large reach, and lavaproof.
    Golden = 3183,
    /// Lavaproof / Fireproof Bug Net (`ItemID 4821`): crafted with Hellstone Bars; catches Underworld lava critters.
    Lavaproof = 4821,
}

impl BugNetKind {
    /// Returns the canonical Terraria `ItemID` for this Bug Net tier.
    #[inline]
    pub const fn item_id(self) -> u16 {
        self as u16
    }

    /// Resolves a canonical Terraria `ItemID` into a [`BugNetKind`], if applicable.
    #[inline]
    pub const fn from_item_id(item_id: u16) -> Option<Self> {
        match item_id {
            1991 => Some(Self::Regular),
            3183 => Some(Self::Golden),
            4821 => Some(Self::Lavaproof),
            _ => None,
        }
    }

    /// Returns `true` when this net can safely catch Underworld lava critters
    /// (both [`BugNetKind::Golden`] and [`BugNetKind::Lavaproof`] are lavaproof in Terraria 1.4.x).
    #[inline]
    pub const fn is_lavaproof(self) -> bool {
        matches!(self, Self::Golden | Self::Lavaproof)
    }
}

/// Reason a Bug Net swing failed to capture a target NPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatchError {
    /// The target NPC is not a catchable critter.
    NotCatchable,
    /// The target critter is an Underworld lava critter and requires a Lavaproof or Golden Bug Net.
    RequiresLavaproofNet,
}

impl fmt::Display for CatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotCatchable => write!(f, "NPC is not a catchable critter"),
            Self::RequiresLavaproofNet => {
                write!(f, "lava critter requires a Lavaproof or Golden Bug Net")
            }
        }
    }
}

impl std::error::Error for CatchError {}

/// Maps a canonical Terraria 1.4.5.0 critter `NPCID` to `(captured_item_id, requires_lavaproof)`.
///
/// Covers all classic critters (Bunny, Squirrel, Bird, Blue Jay, Cardinal, Duck, Mallard, Frog,
/// Grasshopper, Worm, Enchanted Nightcrawler, Firefly, Lightning Bug, Butterfly, Scorpions,
/// Snails), Gold Critters, Gem Critters, Boss-summon critters (Truffle Worm `374 -> 2673`,
/// Prismatic Lacewing `661 -> 4961`), and Underworld lava critters (Hell Butterfly `653 -> 4845`,
/// Lavafly `654 -> 4847`, Magma Snail `655 -> 4849`).
#[inline]
pub const fn critter_npc_to_item(npc_id: i16) -> Option<(u16, bool)> {
    match npc_id {
        // Classic Forest / Surface / Underground Critters
        46 | 337 | 540 => Some((2019, false)), // Bunny / Xmas Bunny / Party Bunny
        55 => Some((261, false)),              // Goldfish
        74 => Some((2015, false)),             // Bird
        148 | 149 => Some((2205, false)),      // Penguin / Black Penguin
        297 => Some((2016, false)),            // Blue Jay (Bird Blue)
        298 => Some((2017, false)),            // Cardinal (Bird Red)
        299 => Some((2018, false)),            // Squirrel
        300 => Some((2003, false)),            // Mouse
        355 => Some((1992, false)),            // Firefly
        356 => Some((1994, false)),            // Butterfly (Monarch default; release maps all 8)
        357 => Some((2002, false)),            // Worm
        358 => Some((2004, false)),            // Lightning Bug
        359 => Some((2006, false)),            // Snail
        360 => Some((2007, false)),            // Glowing Snail
        361 => Some((2121, false)),            // Frog
        362 | 363 => Some((2122, false)),      // Mallard Duck (walking / flying)
        364 | 365 => Some((2123, false)),      // Duck (white, walking / flying)
        366 => Some((2156, false)),            // Black Scorpion
        367 => Some((2157, false)),            // Scorpion
        374 | 375 => Some((2673, false)),      // Truffle Worm / Truffle Worm Digger
        377 => Some((2740, false)),            // Grasshopper
        484 => Some((3191, false)),            // Enchanted Nightcrawler
        538 => Some((3563, false)),            // Red Squirrel

        // Gold Critters
        442 => Some((2889, false)),       // Gold Bird
        443 => Some((2890, false)),       // Gold Bunny
        444 => Some((2891, false)),       // Gold Butterfly
        445 => Some((2892, false)),       // Gold Frog
        446 => Some((2893, false)),       // Gold Grasshopper
        447 => Some((2894, false)),       // Gold Mouse
        448 => Some((2895, false)),       // Gold Worm
        539 => Some((3564, false)),       // Gold Squirrel
        592 | 593 => Some((4274, false)), // Gold Goldfish / Walking Gold Goldfish
        601 => Some((4340, false)),       // Gold Dragonfly
        605 => Some((4362, false)),       // Gold Ladybug
        613 => Some((4419, false)),       // Gold Water Strider
        627 => Some((4482, false)),       // Gold Seahorse

        // 1.4+ Surface / Underground / Hallow / Shimmer Critters
        583 => Some((4068, false)),       // Pink Fairy
        584 => Some((4069, false)),       // Green Fairy
        585 => Some((4070, false)),       // Blue Fairy
        602 | 603 => Some((4359, false)), // Seagull
        604 => Some((4361, false)),       // Ladybug
        606 => Some((4363, false)),       // Maggot
        609 => Some((4374, false)),       // Grebe
        610 => Some((4375, false)),       // Rat
        611 => Some((4395, false)),       // Owl
        612 => Some((4418, false)),       // Water Strider
        616 => Some((4464, false)),       // Turtle
        617 => Some((4465, false)),       // Jungle Turtle
        626 => Some((4480, false)),       // Seahorse
        639..=645 => Some((4831 + (npc_id - 639) as u16, false)), // Gem Squirrels (Amethyst..Amber)
        646..=652 => Some((4838 + (npc_id - 646) as u16, false)), // Gem Bunnies (Amethyst..Amber)
        661 => Some((4961, false)),       // Prismatic Lacewing (Empress Butterfly)
        669 => Some((5132, false)),       // Stinkbug
        677 => Some((5350, false)),       // Shimmerfly

        // Underworld Lava Critters (require Lavaproof or Golden Bug Net)
        653 => Some((4845, true)), // Hell Butterfly
        654 => Some((4847, true)), // Lavafly
        655 => Some((4849, true)), // Magma Snail

        _ => None,
    }
}

/// Attempts to catch `npc_id` with the given [`BugNetKind`].
///
/// Returns `Ok(captured_item_id)` on success, [`CatchError::RequiresLavaproofNet`] if a regular
/// Bug Net is swung at an Underworld lava critter, or [`CatchError::NotCatchable`] otherwise.
#[inline]
pub const fn try_catch_critter(net: BugNetKind, npc_id: i16) -> Result<u16, CatchError> {
    let Some((item_id, requires_lavaproof)) = critter_npc_to_item(npc_id) else {
        return Err(CatchError::NotCatchable);
    };
    if requires_lavaproof && !net.is_lavaproof() {
        return Err(CatchError::RequiresLavaproofNet);
    }
    Ok(item_id)
}

/// Maps a captured critter `ItemID` back to the canonical `NPCID` spawned upon release.
#[inline]
pub const fn release_critter_item(item_id: u16) -> Option<i16> {
    match item_id {
        261 => Some(55),                                    // Goldfish
        1992 => Some(355),                                  // Firefly
        1994..=2001 => Some(356), // All 8 standard Butterfly variants (Monarch..Julia)
        2002 => Some(357),        // Worm
        2003 => Some(300),        // Mouse
        2004 => Some(358),        // Lightning Bug
        2006 => Some(359),        // Snail
        2007 => Some(360),        // Glowing Snail
        2015 => Some(74),         // Bird
        2016 => Some(297),        // Blue Jay
        2017 => Some(298),        // Cardinal
        2018 => Some(299),        // Squirrel
        2019 => Some(46),         // Bunny
        2121 => Some(361),        // Frog
        2122 => Some(362),        // Mallard Duck
        2123 => Some(364),        // Duck
        2156 => Some(366),        // Black Scorpion
        2157 => Some(367),        // Scorpion
        2205 => Some(148),        // Penguin
        2673 => Some(374),        // Truffle Worm
        2740 => Some(377),        // Grasshopper
        2889 => Some(442),        // Gold Bird
        2890 => Some(443),        // Gold Bunny
        2891 => Some(444),        // Gold Butterfly
        2892 => Some(445),        // Gold Frog
        2893 => Some(446),        // Gold Grasshopper
        2894 => Some(447),        // Gold Mouse
        2895 => Some(448),        // Gold Worm
        3191 => Some(484),        // Enchanted Nightcrawler
        3563 => Some(538),        // Red Squirrel
        3564 => Some(539),        // Gold Squirrel
        4068 => Some(583),        // Pink Fairy
        4069 => Some(584),        // Green Fairy
        4070 => Some(585),        // Blue Fairy
        4274 => Some(592),        // Gold Goldfish
        4340 => Some(601),        // Gold Dragonfly
        4359 => Some(602),        // Seagull
        4361 => Some(604),        // Ladybug
        4362 => Some(605),        // Gold Ladybug
        4363 => Some(606),        // Maggot
        4374 => Some(609),        // Grebe
        4375 => Some(610),        // Rat
        4395 => Some(611),        // Owl
        4418 => Some(612),        // Water Strider
        4419 => Some(613),        // Gold Water Strider
        4464 => Some(616),        // Turtle
        4465 => Some(617),        // Jungle Turtle
        4480 => Some(626),        // Seahorse
        4482 => Some(627),        // Gold Seahorse
        4831..=4837 => Some(639 + (item_id - 4831) as i16), // Gem Squirrels
        4838..=4844 => Some(646 + (item_id - 4838) as i16), // Gem Bunnies
        4845 => Some(653),        // Hell Butterfly
        4847 => Some(654),        // Lavafly
        4849 => Some(655),        // Magma Snail
        4961 => Some(661),        // Prismatic Lacewing
        5132 => Some(669),        // Stinkbug
        5350 => Some(677),        // Shimmerfly
        _ => None,
    }
}

// ============================================================================
// 2. Golf Engine
// ============================================================================

/// Golf club archetypes matching Terraria 1.4.x Golfer clubs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GolfClubKind {
    /// Long, low-loft tee drive (`24 deg`, high speed).
    Driver,
    /// Balanced mid-range fairway approach (`40 deg`, medium-high speed).
    Iron,
    /// High-loft lob / bunker escape (`62 deg`, soft landing).
    Wedge,
    /// Flat zero-loft ground roll on the green.
    Putter,
}

impl GolfClubKind {
    /// Returns `(max_launch_speed, loft_angle_degrees)` for this club.
    #[inline]
    pub const fn launch_profile(self) -> (f32, f32) {
        match self {
            Self::Driver => (16.0, 24.0),
            Self::Iron => (12.0, 40.0),
            Self::Wedge => (8.5, 62.0),
            Self::Putter => (7.0, 0.0),
        }
    }
}

/// Terrain surface underneath a rolling or bouncing golf ball.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GolfSurface {
    /// Mowed grass / golf tee: low rolling drag, moderate bounce.
    Fairway,
    /// Unmowed grass / dirt: higher rolling drag, softer bounce.
    Rough,
    /// Sand bunker: heavy damping, minimal bounce.
    Sand,
    /// Water hazard: sinks the ball and flags `out_of_bounds`.
    Water,
    /// Stone / brick / wood: high bounce restitution, low rolling friction.
    Hard,
}

impl GolfSurface {
    /// Returns `(bounce_restitution, rolling_drag_per_step)` for solid surfaces.
    #[inline]
    pub const fn physics_coefficients(self) -> (f32, f32) {
        match self {
            Self::Fairway => (0.42, 0.94),
            Self::Rough => (0.25, 0.84),
            Self::Sand => (0.08, 0.68),
            Self::Water => (0.0, 0.0),
            Self::Hard => (0.65, 0.97),
        }
    }
}

/// Live physical state of a Terraria golf ball in world pixels (Y-down coordinate frame).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GolfBallState {
    /// Ball center position in world pixels (`+x` right, `+y` down).
    pub pos: Vec2,
    /// Ball velocity in world pixels per tick.
    pub vel: Vec2,
    /// Number of strokes taken on the current hole.
    pub strokes: u32,
    /// `true` once the ball sinks into the golf cup.
    pub in_cup: bool,
    /// `true` if the ball entered a water hazard or left valid course bounds.
    pub out_of_bounds: bool,
}

impl GolfBallState {
    /// Places a stationary golf ball on a tee at `pos`.
    #[inline]
    pub const fn new(pos: Vec2) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            strokes: 0,
            in_cup: false,
            out_of_bounds: false,
        }
    }

    /// Advances the golf ball by `dt` simulation ticks under wind, gravity, surface interaction,
    /// and cup capture checks.
    #[inline]
    pub fn step(&mut self, dt: f32, wind_speed: f32, surface: GolfSurface, cup_pos: Vec2) {
        step_golf_ball(self, dt, wind_speed, surface, cup_pos);
    }
}

/// Strikes a golf ball using `club`, horizontal direction `dir_x` (`>= 0.0` right, `< 0.0` left),
/// and normalized swing power in `[0.05, 1.0]`.
pub fn hit_golf_ball(ball: &mut GolfBallState, club: GolfClubKind, dir_x: f32, power: f32) {
    if ball.in_cup {
        return;
    }
    let clamped_power = if power.is_finite() {
        power.clamp(0.05, 1.0)
    } else {
        0.5
    };
    let sign = if dir_x < 0.0 { -1.0 } else { 1.0 };
    let (max_speed, loft_deg) = club.launch_profile();
    let loft_rad = loft_deg.to_radians();
    let speed = max_speed * clamped_power;

    ball.vel = Vec2::new(sign * speed * loft_rad.cos(), -speed * loft_rad.sin());
    ball.strokes = ball.strokes.saturating_add(1);
    ball.out_of_bounds = false;
}

/// Steps a [`GolfBallState`] forward by `dt` ticks (1.0 = one 60Hz Terraria tick).
///
/// - Applies gravity (`0.25 px/tick^2`) and airborne wind drift (`wind_speed`).
/// - Resolves bounce restitution and rolling friction against `surface` at ground plane `cup_pos.y`.
/// - Marks `out_of_bounds = true` upon entering [`GolfSurface::Water`].
/// - Captures the ball into the cup (`in_cup = true`) when passing within `14 px` of `cup_pos`
///   at capture speed (`<= 9.5 px/tick`).
pub fn step_golf_ball(
    ball: &mut GolfBallState,
    dt: f32,
    wind_speed: f32,
    surface: GolfSurface,
    cup_pos: Vec2,
) {
    if ball.in_cup || ball.out_of_bounds || !dt.is_finite() || dt <= 0.0 {
        return;
    }

    let safe_wind = if wind_speed.is_finite() {
        wind_speed
    } else {
        0.0
    };
    let ground_y = cup_pos.y;
    let airborne = ball.pos.y < ground_y - 0.5;

    if airborne {
        // Gravity (Y-down) + airborne wind acceleration + subtle air drag
        ball.vel.y += 0.25 * dt;
        ball.vel.x += safe_wind * 0.04 * dt;
        ball.vel *= 0.996_f32.powf(dt);
    }

    ball.pos += ball.vel * dt;

    if ball.pos.y >= ground_y {
        if surface == GolfSurface::Water {
            ball.pos.y = ground_y;
            ball.vel = Vec2::ZERO;
            ball.out_of_bounds = true;
            return;
        }
        ball.pos.y = ground_y;
        let (restitution, drag) = surface.physics_coefficients();
        if ball.vel.y > 0.65 {
            ball.vel.y = -ball.vel.y * restitution;
        } else {
            ball.vel.y = 0.0;
        }
        ball.vel.x *= drag.powf(dt);
        if ball.vel.x.abs() < 0.04 && ball.vel.y == 0.0 {
            ball.vel.x = 0.0;
        }
    }

    // Cup capture check (14 px cup mouth radius at capture velocity <= 9.5 px/tick)
    if ball.pos.distance(cup_pos) <= 14.0 && ball.vel.length() <= 9.5 {
        ball.pos = cup_pos;
        ball.vel = Vec2::ZERO;
        ball.in_cup = true;
    }

    if !ball.pos.x.is_finite() || !ball.pos.y.is_finite() {
        ball.pos = cup_pos;
        ball.vel = Vec2::ZERO;
        ball.out_of_bounds = true;
    }
    if !ball.vel.x.is_finite() || !ball.vel.y.is_finite() {
        ball.vel = Vec2::ZERO;
    }
}

/// Tracks cumulative Terraria golf score, completed holes, and Golfer shop unlock tiers.
///
/// Authentic Terraria 1.4.x Golfer shop stock tiers:
/// - Tier 1 (`0..500`): starter Golf Balls, Tee, Cup, Worn Clubs, Golf Whistle
/// - Tier 2 (`500..1000`): Regular Golf Clubs & dyed Golf Balls
/// - Tier 3 (`1000..2000`): Fancy Golf Clubs & Golf paintings/trophies
/// - Tier 4 (`>= 2000`): Premium Golf Clubs & Golf Cart Keys
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GolfScoreTracker {
    /// Cumulative golf score across all sunk holes.
    pub total_score: u32,
    /// Total number of holes completed.
    pub holes_completed: u32,
}

impl GolfScoreTracker {
    /// Creates an empty score tracker at Tier 1 (`total_score == 0`).
    #[inline]
    pub const fn new() -> Self {
        Self {
            total_score: 0,
            holes_completed: 0,
        }
    }

    /// Records a completed hole sunk from `distance_tiles` away in `strokes` shots and
    /// returns the points awarded for that hole.
    pub fn record_hole(&mut self, distance_tiles: f32, strokes: u32) -> u32 {
        let dist = if distance_tiles.is_finite() {
            distance_tiles.max(1.0)
        } else {
            1.0
        };
        let s = strokes.max(1);
        let hole_in_one_bonus = if s == 1 { 2.0 } else { 1.0 };
        let points = ((dist / s as f32) * 10.0 * hole_in_one_bonus)
            .round()
            .max(1.0) as u32;
        self.total_score = self.total_score.saturating_add(points);
        self.holes_completed = self.holes_completed.saturating_add(1);
        points
    }

    /// Returns the Golfer's current shop stock tier (`1..=4`):
    /// - `< 500` -> `1`
    /// - `500..1000` -> `2`
    /// - `1000..2000` -> `3`
    /// - `>= 2000` -> `4`
    #[inline]
    pub const fn golfer_shop_tier(&self) -> u8 {
        if self.total_score >= 2000 {
            4
        } else if self.total_score >= 1000 {
            3
        } else if self.total_score >= 500 {
            2
        } else {
            1
        }
    }
}

// ============================================================================
// 3. Town Pets & All 8 Town Slimes
// ============================================================================

/// All 11 canonical Terraria 1.4.5.0 Town Pets: 3 classic Town Pets + all 8 Town Slimes (`NPCID`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(i16)]
pub enum TownPetKind {
    /// Town Cat (`NPCID 637`), unlocked via Cat License.
    Cat = 637,
    /// Town Dog (`NPCID 638`), unlocked via Dog License.
    Dog = 638,
    /// Town Bunny (`NPCID 656`), unlocked via Bunny License.
    Bunny = 656,
    /// Nerdy Slime (`NPCID 670`, Town Slime Blue), unlocked after defeating King Slime.
    NerdySlime = 670,
    /// Cool Slime (`NPCID 678`, Town Slime Green), unlocked during a Party.
    CoolSlime = 678,
    /// Elder Slime (`NPCID 679`, Town Slime Old), unlocked from an Old Shaking Chest.
    ElderSlime = 679,
    /// Clumsy Slime (`NPCID 680`, Town Slime Purple), rescued from a Clumsy Balloon Slime.
    ClumsySlime = 680,
    /// Diva Slime (`NPCID 681`, Town Slime Rainbow), unlocked by throwing Sparkle Slime Balloon into Shimmer.
    DivaSlime = 681,
    /// Surly Slime (`NPCID 682`, Town Slime Red), fished up during a Blood Moon.
    SurlySlime = 682,
    /// Mystic Slime (`NPCID 683`, Town Slime Yellow), purified from the Mystic Frog.
    MysticSlime = 683,
    /// Squire Slime (`NPCID 684`, Town Slime Copper), unlocked by dropping a Copper Helmet/Shortsword onto a Slime.
    SquireSlime = 684,
}

impl TownPetKind {
    /// All 11 canonical Town Pets & Town Slimes in ID order.
    pub const ALL: [Self; 11] = [
        Self::Cat,
        Self::Dog,
        Self::Bunny,
        Self::NerdySlime,
        Self::CoolSlime,
        Self::ElderSlime,
        Self::ClumsySlime,
        Self::DivaSlime,
        Self::SurlySlime,
        Self::MysticSlime,
        Self::SquireSlime,
    ];

    /// Returns the canonical Terraria 1.4.5.0 `NPCID` for this Town Pet.
    #[inline]
    pub const fn npc_id(self) -> i16 {
        self as i16
    }

    /// Resolves a canonical Terraria `NPCID` into a [`TownPetKind`], if applicable.
    #[inline]
    pub const fn from_npc_id(npc_id: i16) -> Option<Self> {
        match npc_id {
            637 => Some(Self::Cat),
            638 => Some(Self::Dog),
            656 => Some(Self::Bunny),
            670 => Some(Self::NerdySlime),
            678 => Some(Self::CoolSlime),
            679 => Some(Self::ElderSlime),
            680 => Some(Self::ClumsySlime),
            681 => Some(Self::DivaSlime),
            682 => Some(Self::SurlySlime),
            683 => Some(Self::MysticSlime),
            684 => Some(Self::SquireSlime),
            _ => None,
        }
    }

    /// Returns `true` for the 8 Town Slimes (`670`, `678..=684`) and `false` for Cat/Dog/Bunny.
    #[inline]
    pub const fn is_town_slime(self) -> bool {
        !matches!(self, Self::Cat | Self::Dog | Self::Bunny)
    }

    /// Returns the authentic display title of this Town Pet / Town Slime.
    #[inline]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Cat => "Town Cat",
            Self::Dog => "Town Dog",
            Self::Bunny => "Town Bunny",
            Self::NerdySlime => "Nerdy Slime",
            Self::CoolSlime => "Cool Slime",
            Self::ElderSlime => "Elder Slime",
            Self::ClumsySlime => "Clumsy Slime",
            Self::DivaSlime => "Diva Slime",
            Self::SurlySlime => "Surly Slime",
            Self::MysticSlime => "Mystic Slime",
            Self::SquireSlime => "Squire Slime",
        }
    }

    /// Produces the heart emote and happiness chime feedback for petting this Town Pet.
    #[inline]
    pub const fn pet_interaction(self) -> PetInteractionResult {
        let (chime_cue, flavor_text) = match self {
            Self::Cat => ("pet_purr_chime", "Purrs contentedly!"),
            Self::Dog => ("pet_bark_chime", "Wags tail happily!"),
            Self::Bunny => ("pet_hop_chime", "Twitches nose joyfully!"),
            Self::NerdySlime => ("slime_happy_chime", "Adjusts tiny glasses proudly!"),
            Self::CoolSlime => ("slime_happy_chime", "Nods smoothly under its cap!"),
            Self::ElderSlime => ("slime_happy_chime", "Chuckles warmly in its beard!"),
            Self::ClumsySlime => ("slime_happy_chime", "Wobbles excitedly!"),
            Self::DivaSlime => ("slime_sparkle_chime", "Shimmers brilliantly!"),
            Self::SurlySlime => ("slime_happy_chime", "Grumbles fondly!"),
            Self::MysticSlime => ("slime_sparkle_chime", "Croaks with arcane delight!"),
            Self::SquireSlime => ("slime_happy_chime", "Salutes with its tiny sword!"),
        };
        PetInteractionResult {
            pet: self,
            heart_emote: true,
            chime_cue,
            flavor_text,
        }
    }
}

/// Visual and audio feedback emitted when petting a Town Pet or Town Slime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PetInteractionResult {
    /// The Town Pet that was interacted with.
    pub pet: TownPetKind,
    /// Heart emote particle emitted above the pet.
    pub heart_emote: bool,
    /// Sound cue identifier for the happiness chime.
    pub chime_cue: &'static str,
    /// Short flavor message for UI/chat feedback.
    pub flavor_text: &'static str,
}

/// Tracks unlocked and housed Town Pets & Town Slimes for a Terraria world.
///
/// Follows authentic Terraria 1.4.x housing rules: each Town Pet may share a house already
/// occupied by a human Town NPC (up to one human Town NPC and one Town Pet per home tile).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TownPetRoster {
    /// Set of unlocked Town Pets / Town Slimes in this world.
    pub unlocked: BTreeSet<TownPetKind>,
    /// Assigned house anchor tile per currently housed pet.
    pub housed: BTreeMap<TownPetKind, TilePos>,
    /// Optional human Town NPC sharing the same house anchor with each pet.
    pub shared_house_tenants: BTreeMap<TownPetKind, NpcId>,
}

impl TownPetRoster {
    /// Creates an empty Town Pet roster.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Unlocks a Town Pet or Town Slime in the world. Returns `true` if newly unlocked.
    #[inline]
    pub fn unlock(&mut self, kind: TownPetKind) -> bool {
        self.unlocked.insert(kind)
    }

    /// Returns `true` if `kind` has been unlocked.
    #[inline]
    pub fn is_unlocked(&self, kind: TownPetKind) -> bool {
        self.unlocked.contains(&kind)
    }

    /// Assigns an unlocked Town Pet to a house anchor tile, optionally co-habiting with a
    /// human Town NPC (`co_tenant`).
    ///
    /// Returns `false` if `kind` is not unlocked or if another Town Pet already claims `home`.
    pub fn assign_house(
        &mut self,
        kind: TownPetKind,
        home: TilePos,
        co_tenant: Option<NpcId>,
    ) -> bool {
        if !self.is_unlocked(kind) {
            return false;
        }
        if self
            .housed
            .iter()
            .any(|(&other, &tile)| other != kind && tile == home)
        {
            return false;
        }
        self.housed.insert(kind, home);
        if let Some(npc_id) = co_tenant {
            self.shared_house_tenants.insert(kind, npc_id);
        } else {
            self.shared_house_tenants.remove(&kind);
        }
        true
    }

    /// Returns the assigned house tile for `kind`, if housed.
    #[inline]
    pub fn house_of(&self, kind: TownPetKind) -> Option<TilePos> {
        self.housed.get(&kind).copied()
    }

    /// Returns the human Town NPC sharing `kind`'s house, if any.
    #[inline]
    pub fn shared_tenant_of(&self, kind: TownPetKind) -> Option<NpcId> {
        self.shared_house_tenants.get(&kind).copied()
    }

    /// Returns the number of unlocked Town Pets & Town Slimes.
    #[inline]
    pub fn unlocked_count(&self) -> usize {
        self.unlocked.len()
    }

    /// Returns the number of housed Town Pets & Town Slimes.
    #[inline]
    pub fn housed_count(&self) -> usize {
        self.housed.len()
    }

    /// Pets an unlocked Town Pet or Town Slime, returning its heart emote and happiness chime.
    #[inline]
    pub fn pet_interaction(&self, kind: TownPetKind) -> Option<PetInteractionResult> {
        if self.is_unlocked(kind) {
            Some(kind.pet_interaction())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bug_net_critter_catching_lavaproof_truffle_worm_lacewing_and_release() {
        assert_eq!(BugNetKind::Regular.item_id(), 1991);
        assert_eq!(BugNetKind::Golden.item_id(), 3183);
        assert_eq!(BugNetKind::Lavaproof.item_id(), 4821);
        assert_eq!(BugNetKind::from_item_id(1991), Some(BugNetKind::Regular));
        assert_eq!(BugNetKind::from_item_id(3183), Some(BugNetKind::Golden));
        assert_eq!(BugNetKind::from_item_id(4821), Some(BugNetKind::Lavaproof));

        // Standard critters work with Regular Bug Net and round-trip on release
        let standard_cases = [
            (46, 2019),  // Bunny
            (299, 2018), // Squirrel
            (74, 2015),  // Bird
            (297, 2016), // Blue Jay
            (298, 2017), // Cardinal
            (362, 2122), // Mallard Duck
            (364, 2123), // Duck
            (361, 2121), // Frog
            (377, 2740), // Grasshopper
            (357, 2002), // Worm
            (484, 3191), // Enchanted Nightcrawler
            (355, 1992), // Firefly
            (358, 2004), // Lightning Bug
            (356, 1994), // Butterfly
            (366, 2156), // Black Scorpion
            (367, 2157), // Scorpion
            (359, 2006), // Snail
            (360, 2007), // Glowing Snail
            (374, 2673), // Truffle Worm
            (661, 4961), // Prismatic Lacewing
            (443, 2890), // Gold Bunny
            (444, 2891), // Gold Butterfly
            (448, 2895), // Gold Worm
        ];
        for (npc_id, expected_item) in standard_cases {
            assert_eq!(critter_npc_to_item(npc_id), Some((expected_item, false)));
            assert_eq!(
                try_catch_critter(BugNetKind::Regular, npc_id),
                Ok(expected_item)
            );
            assert_eq!(release_critter_item(expected_item), Some(npc_id));
        }

        // All 8 Butterfly variants release as Butterfly NPC (356)
        for butterfly_item in 1994..=2001 {
            assert_eq!(release_critter_item(butterfly_item), Some(356));
        }

        // Underworld Lava Critters require Lavaproof or Golden Bug Net
        for (npc_id, expected_item) in [(653, 4845), (654, 4847), (655, 4849)] {
            assert_eq!(critter_npc_to_item(npc_id), Some((expected_item, true)));
            assert_eq!(
                try_catch_critter(BugNetKind::Regular, npc_id),
                Err(CatchError::RequiresLavaproofNet)
            );
            assert_eq!(
                try_catch_critter(BugNetKind::Lavaproof, npc_id),
                Ok(expected_item)
            );
            assert_eq!(
                try_catch_critter(BugNetKind::Golden, npc_id),
                Ok(expected_item)
            );
            assert_eq!(release_critter_item(expected_item), Some(npc_id));
        }

        // Non-critters (e.g. Zombie 3, Eye of Cthulhu 4) cannot be caught
        assert_eq!(
            try_catch_critter(BugNetKind::Golden, 3),
            Err(CatchError::NotCatchable)
        );
        assert_eq!(
            try_catch_critter(BugNetKind::Lavaproof, 4),
            Err(CatchError::NotCatchable)
        );
    }

    #[test]
    fn golf_engine_clubs_surfaces_wind_cup_capture_and_shop_tiers() {
        let cup = Vec2::new(600.0, 300.0);

        // Driver travels significantly farther than Wedge on Fairway
        let mut driver_ball = GolfBallState::new(Vec2::new(0.0, 300.0));
        hit_golf_ball(&mut driver_ball, GolfClubKind::Driver, 1.0, 1.0);
        assert_eq!(driver_ball.strokes, 1);
        assert!(driver_ball.vel.x > 0.0 && driver_ball.vel.y < 0.0);

        let mut wedge_ball = GolfBallState::new(Vec2::new(0.0, 300.0));
        hit_golf_ball(&mut wedge_ball, GolfClubKind::Wedge, 1.0, 1.0);
        assert!(
            wedge_ball.vel.y < driver_ball.vel.y,
            "Wedge launches higher than Driver"
        );

        for _ in 0..240 {
            step_golf_ball(&mut driver_ball, 1.0, 0.0, GolfSurface::Fairway, cup);
            step_golf_ball(&mut wedge_ball, 1.0, 0.0, GolfSurface::Fairway, cup);
        }
        assert!(driver_ball.pos.x > wedge_ball.pos.x);

        // Sand slows ball much faster than Hard surface
        let mut sand_ball = GolfBallState::new(Vec2::new(0.0, 300.0));
        let mut hard_ball = GolfBallState::new(Vec2::new(0.0, 300.0));
        hit_golf_ball(&mut sand_ball, GolfClubKind::Putter, 1.0, 1.0);
        hit_golf_ball(&mut hard_ball, GolfClubKind::Putter, 1.0, 1.0);
        for _ in 0..40 {
            step_golf_ball(&mut sand_ball, 1.0, 0.0, GolfSurface::Sand, cup);
            step_golf_ball(&mut hard_ball, 1.0, 0.0, GolfSurface::Hard, cup);
        }
        assert!(hard_ball.pos.x > sand_ball.pos.x * 2.0);

        // Water hazard triggers out_of_bounds
        let mut wet_ball = GolfBallState::new(Vec2::new(0.0, 300.0));
        hit_golf_ball(&mut wet_ball, GolfClubKind::Putter, 1.0, 0.5);
        step_golf_ball(&mut wet_ball, 1.0, 0.0, GolfSurface::Water, cup);
        assert!(wet_ball.out_of_bounds);
        assert_eq!(wet_ball.vel, Vec2::ZERO);

        // Putting gently into the cup sinks the ball
        let mut putt_ball = GolfBallState::new(Vec2::new(560.0, 300.0));
        hit_golf_ball(&mut putt_ball, GolfClubKind::Putter, 1.0, 0.5);
        for _ in 0..60 {
            step_golf_ball(&mut putt_ball, 1.0, 0.0, GolfSurface::Fairway, cup);
        }
        assert!(putt_ball.in_cup);
        assert_eq!(putt_ball.pos, cup);

        // Golfer shop tiers unlock at 500 / 1000 / 2000
        let mut tracker = GolfScoreTracker::new();
        assert_eq!(tracker.golfer_shop_tier(), 1);
        tracker.record_hole(25.0, 1); // 25 * 10 * 2 = 500 -> Tier 2!
        assert_eq!(tracker.total_score, 500);
        assert_eq!(tracker.holes_completed, 1);
        assert_eq!(tracker.golfer_shop_tier(), 2);

        tracker.record_hole(50.0, 1); // +1000 => 1500 -> Tier 3!
        assert_eq!(tracker.golfer_shop_tier(), 3);

        tracker.record_hole(50.0, 2); // +250 => 1750 (still Tier 3)
        assert_eq!(tracker.golfer_shop_tier(), 3);

        tracker.record_hole(50.0, 2); // +250 => 2000 -> Tier 4!
        assert_eq!(tracker.total_score, 2000);
        assert_eq!(tracker.golfer_shop_tier(), 4);
    }

    #[test]
    fn town_pets_and_all_8_town_slimes_catalog_housing_and_petting() {
        assert_eq!(TownPetKind::ALL.len(), 11);
        let slime_count = TownPetKind::ALL
            .iter()
            .filter(|p| p.is_town_slime())
            .count();
        assert_eq!(slime_count, 8);

        // Every Town Pet NPCID must exist in NPC_CATALOG and round-trip via from_npc_id
        let mut roster = TownPetRoster::new();
        for (i, &pet) in TownPetKind::ALL.iter().enumerate() {
            let id = pet.npc_id();
            assert_eq!(TownPetKind::from_npc_id(id), Some(pet));
            assert!(
                crate::npc_catalog::lookup_catalog_npc(id).is_some(),
                "Town pet {:?} (NPCID {id}) must exist in NPC_CATALOG",
                pet
            );
            assert!(roster.pet_interaction(pet).is_none());
            assert!(roster.unlock(pet));
            let interaction = roster
                .pet_interaction(pet)
                .expect("unlocked pet must respond to petting");
            assert_eq!(interaction.pet, pet);
            assert!(interaction.heart_emote);
            assert!(!interaction.chime_cue.is_empty());

            // Share a house with a human Town NPC (e.g. Guide = 22)
            let house = TilePos::new(100 + i as i32 * 20, 200);
            assert!(roster.assign_house(pet, house, Some(NpcId::GUIDE)));
            assert_eq!(roster.house_of(pet), Some(house));
            assert_eq!(roster.shared_tenant_of(pet), Some(NpcId::GUIDE));
        }
        assert_eq!(roster.unlocked_count(), 11);
        assert_eq!(roster.housed_count(), 11);

        // Two different Town Pets cannot claim the exact same house tile simultaneously
        let conflict_home = TilePos::new(100, 200);
        assert!(!roster.assign_house(TownPetKind::Dog, conflict_home, Some(NpcId::GUIDE)));
    }
}
