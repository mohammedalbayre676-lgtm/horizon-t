//! Authentic Terraria 1.4.5.0 underwater breath, drowning, and lava immunity mechanics.

use crate::buffs::{BuffKind, Debuff};
use crate::player_state::PlayerState;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{ItemId, TilePos, WorldPos};
use terraria_world::prelude::WorldMap;

/// Default maximum underwater breath capacity (10 bubbles x 20 units).
pub const DEFAULT_BREATH_MAX: i32 = 200;

/// Maximum lava immunity duration granted by Lava Charm / Lava Waders / Terraspark Boots (7 seconds at 60 Hz).
pub const LAVA_CHARM_MAX_TICKS: u32 = 420;

/// Base ticks per 1 breath unit drained underwater (authentic Terraria `breathCDMax = 7`).
pub const BASE_BREATH_CD_MAX: u8 = 7;

/// Breath units recovered per tick when head is out of liquid.
pub const BREATH_RECOVERY_PER_TICK: i32 = 3;

/// HP lost per drowning pulse once `breath == 0`.
pub const DROWNING_DAMAGE: i32 = 2;

/// Ticks between periodic drowning HP loss ticks (~7 ticks).
pub const DROWNING_INTERVAL_TICKS: u8 = 7;

/// Standard lava contact damage (Classic mode base).
pub const LAVA_BASE_DAMAGE: i32 = 80;

/// Reduced lava contact damage when Obsidian Rose (`ItemId(1323)`) is equipped.
pub const LAVA_OBSIDIAN_ROSE_DAMAGE: i32 = 35;

/// Duration of On Fire! inflicted upon lava contact (7 seconds at 60 Hz).
pub const LAVA_ON_FIRE_TICKS: u32 = 420;

/// Player breath meter and lava charm immunity state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreathState {
    pub breath: i32,
    pub breath_max: i32,
    pub breath_cd: u8,
    pub lava_immune_ticks: u32,
}

impl Default for BreathState {
    fn default() -> Self {
        Self {
            breath: DEFAULT_BREATH_MAX,
            breath_max: DEFAULT_BREATH_MAX,
            breath_cd: 0,
            lava_immune_ticks: 0,
        }
    }
}

impl BreathState {
    /// Creates a new breath state initialized to full breath capacity.
    pub const fn new() -> Self {
        Self {
            breath: DEFAULT_BREATH_MAX,
            breath_max: DEFAULT_BREATH_MAX,
            breath_cd: 0,
            lava_immune_ticks: 0,
        }
    }

    /// Resets breath to full capacity and restores lava immunity to the current equipment cap.
    pub fn reset_for_respawn(&mut self, max_lava_ticks: u32) {
        self.breath_max = self.breath_max.max(DEFAULT_BREATH_MAX);
        self.breath = self.breath_max;
        self.breath_cd = 0;
        self.lava_immune_ticks = max_lava_ticks;
    }
}

/// Summary of liquid submersion at the player's head and body in the world grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LiquidSubmersion {
    pub head_in_water: bool,
    pub head_in_honey: bool,
    pub head_in_shimmer: bool,
    pub head_in_lava: bool,
    pub body_in_water: bool,
    pub body_in_honey: bool,
    pub body_in_shimmer: bool,
    pub body_in_lava: bool,
}

impl LiquidSubmersion {
    /// Returns `true` if the player's head is submerged in a breathable-draining liquid (Water, Honey, or Shimmer).
    #[inline]
    pub const fn head_in_drowning_liquid(self) -> bool {
        self.head_in_water || self.head_in_honey || self.head_in_shimmer
    }

    /// Returns `true` if any part of the player is touching lava.
    #[inline]
    pub const fn in_lava(self) -> bool {
        self.head_in_lava || self.body_in_lava
    }

    /// Returns `true` if any part of the player is touching any liquid.
    #[inline]
    pub const fn in_any_liquid(self) -> bool {
        self.head_in_water
            || self.head_in_honey
            || self.head_in_shimmer
            || self.head_in_lava
            || self.body_in_water
            || self.body_in_honey
            || self.body_in_shimmer
            || self.body_in_lava
    }
}

/// Outcome returned by a single breath and lava tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BreathStepResult {
    pub drowning_damage: i32,
    pub lava_damage: i32,
    pub applied_on_fire: bool,
}

/// Returns `true` if the player can breathe infinitely underwater (Gills buff, Neptune's Shell, Moon Shell, or Celestial Shell).
pub fn has_infinite_breath(player: &PlayerState) -> bool {
    player.has_buff(BuffKind::Gills)
        || player.inventory.has_accessory(ItemId(497)) // Neptune's Shell
        || player.inventory.has_accessory(ItemId(861)) // Moon Shell
        || player.inventory.has_accessory(ItemId(3110)) // Celestial Shell
}

/// Returns `true` if the player is holding or wearing a Breathing Reed (`ItemId(186)`).
pub fn has_breathing_reed(player: &PlayerState) -> bool {
    player.inventory.active_item().id == ItemId(186) || player.inventory.has_accessory(ItemId(186))
}

/// Returns `true` if the player has a Diving Helmet (`ItemId(268)`) or Diving Gear upgrade equipped.
pub fn has_diving_helmet(player: &PlayerState) -> bool {
    player.inventory.armor[0].id == ItemId(268)
        || player.inventory.has_accessory(ItemId(268))
        || player.inventory.has_accessory(ItemId(394)) // Diving Gear
        || player.inventory.has_accessory(ItemId(1860)) // Jellyfish Diving Gear
        || player.inventory.has_accessory(ItemId(1861)) // Arctic Diving Gear
}

/// Computes the effective breath drain cooldown interval (higher = slower breath drain).
pub fn breath_drain_interval(player: &PlayerState) -> u8 {
    let mut interval = u16::from(BASE_BREATH_CD_MAX);
    if has_breathing_reed(player) {
        interval *= 2;
    }
    if has_diving_helmet(player) {
        interval *= 3;
    }
    interval.min(u16::from(u8::MAX)) as u8
}

/// Returns the maximum temporary lava immunity ticks granted by equipped accessories (420 ticks = 7s).
pub fn max_lava_immune_ticks(player: &PlayerState) -> u32 {
    let has_charm = player.inventory.has_accessory(ItemId(906)) // Lava Charm
        || player.inventory.has_accessory(ItemId(907)) // Obsidian Water Walking / legacy Lava Waders
        || player.inventory.has_accessory(ItemId(908)) // Lava Waders
        || player.inventory.has_accessory(ItemId(3999)) // Molten Charm
        || player.inventory.has_accessory(ItemId(5000)); // Terraspark Boots
    if has_charm {
        LAVA_CHARM_MAX_TICKS
    } else {
        0
    }
}

/// Returns `true` if the player currently has complete lava damage immunity (Obsidian Skin buff).
pub fn has_full_lava_immunity(player: &PlayerState) -> bool {
    player.has_buff(BuffKind::ObsidianSkin)
}

/// Samples the world tile grid around the player's head and torso to detect liquid submersion.
pub fn detect_liquid_submersion(world: &WorldMap, player: &PlayerState) -> LiquidSubmersion {
    let mut out = LiquidSubmersion::default();
    let bounds = player.body.aabb();

    // Head sample point slightly inside the top of the player's hitbox
    let head = player.head_position();
    let head_sample_y = if player.inverted_gravity {
        head.y - 6.0
    } else {
        head.y + 6.0
    };
    let head_tile = WorldPos::new(head.x, head_sample_y).to_tile_pos();
    if let Some(tile) = world.get_tile(head_tile) {
        if tile.liquid_amount > 0 {
            let surface =
                (head_tile.y + 1) as f32 * 16.0 - f32::from(tile.liquid_amount) / 255.0 * 16.0;
            if head_sample_y >= surface {
                match tile.liquid_type {
                    1 => out.head_in_water = true,
                    2 => out.head_in_lava = true,
                    3 => out.head_in_honey = true,
                    4 => out.head_in_shimmer = true,
                    _ => {}
                }
            }
        }
    }

    // Body AABB overlap with any liquid tile
    let min = WorldPos(bounds.min).to_tile_pos();
    let max = WorldPos(bounds.max).to_tile_pos();
    for y in min.y..=max.y {
        for x in min.x..=max.x {
            let Some(tile) = world.get_tile(TilePos::new(x, y)) else {
                continue;
            };
            if tile.liquid_amount == 0 {
                continue;
            }
            let surface = (y + 1) as f32 * 16.0 - f32::from(tile.liquid_amount) / 255.0 * 16.0;
            if bounds.max.x > x as f32 * 16.0
                && bounds.min.x < (x + 1) as f32 * 16.0
                && bounds.max.y > surface
                && bounds.min.y < (y + 1) as f32 * 16.0
            {
                match tile.liquid_type {
                    1 => out.body_in_water = true,
                    2 => out.body_in_lava = true,
                    3 => out.body_in_honey = true,
                    4 => out.body_in_shimmer = true,
                    _ => {}
                }
            }
        }
    }

    out
}

impl PlayerState {
    /// Refills `breath_state.lava_immune_ticks` to the current accessory maximum (420 or 0).
    pub fn replenish_lava_immunity(&mut self) {
        self.breath_state.lava_immune_ticks = max_lava_immune_ticks(self);
    }

    /// Advances underwater breath, drowning HP loss, and lava charm / lava damage by 1 tick.
    pub fn step_breath_and_lava(
        &mut self,
        head_in_drowning_liquid: bool,
        in_lava: bool,
    ) -> BreathStepResult {
        let mut result = BreathStepResult::default();
        if self.hp <= 0 {
            return result;
        }

        // 1. Breath & drowning logic (Water / Honey / Shimmer)
        if head_in_drowning_liquid && !has_infinite_breath(self) {
            if self.breath_state.breath > 0 {
                let cd_max = breath_drain_interval(self).max(1);
                self.breath_state.breath_cd = self.breath_state.breath_cd.saturating_add(1);
                if self.breath_state.breath_cd >= cd_max {
                    self.breath_state.breath_cd = 0;
                    self.breath_state.breath = (self.breath_state.breath - 1).max(0);
                }
            } else {
                // Drowning: -2 HP every ~7 ticks
                self.breath_state.breath_cd = self.breath_state.breath_cd.saturating_add(1);
                if self.breath_state.breath_cd >= DROWNING_INTERVAL_TICKS {
                    self.breath_state.breath_cd = 0;
                    let dmg = DROWNING_DAMAGE.min(self.hp);
                    self.hp = (self.hp - dmg).max(0);
                    self.health_regen_time = 0;
                    self.health_regen_count = 0;
                    result.drowning_damage = dmg;
                }
            }
        } else {
            // Out of drowning liquid or able to breathe underwater: rapidly recover breath
            self.breath_state.breath_cd = 0;
            if self.breath_state.breath < self.breath_state.breath_max {
                self.breath_state.breath = (self.breath_state.breath + BREATH_RECOVERY_PER_TICK)
                    .min(self.breath_state.breath_max);
            }
        }

        // 2. Lava immunity & lava damage logic
        let max_lava = max_lava_immune_ticks(self);
        if in_lava {
            if has_full_lava_immunity(self) {
                // Obsidian Skin grants complete lava immunity without draining charm timer
                if max_lava > 0 && self.breath_state.lava_immune_ticks < max_lava {
                    self.breath_state.lava_immune_ticks =
                        (self.breath_state.lava_immune_ticks + 1).min(max_lava);
                }
            } else {
                self.breath_state.lava_immune_ticks =
                    self.breath_state.lava_immune_ticks.min(max_lava);
                if self.breath_state.lava_immune_ticks > 0 {
                    self.breath_state.lava_immune_ticks -= 1;
                } else if self.hp > 0 {
                    let raw_lava = if self.inventory.has_accessory(ItemId(1323)) {
                        LAVA_OBSIDIAN_ROSE_DAMAGE
                    } else {
                        LAVA_BASE_DAMAGE
                    };
                    let hit = self.receive_hit(raw_lava, 1);
                    result.lava_damage = hit.damage;
                    if !self.equipment_stat_modifiers().fire_immunity {
                        self.apply_debuff(Debuff::OnFire, LAVA_ON_FIRE_TICKS);
                        result.applied_on_fire = true;
                    }
                }
            }
        } else if max_lava > 0 {
            self.breath_state.lava_immune_ticks =
                (self.breath_state.lava_immune_ticks + 1).min(max_lava);
        } else {
            self.breath_state.lava_immune_ticks = 0;
        }

        result
    }

    /// Detects liquid submersion in `world` and advances breath and lava immunity by 1 tick.
    pub fn update_breath_in_world(&mut self, world: &WorldMap) -> BreathStepResult {
        let sub = detect_liquid_submersion(world, self);
        self.step_breath_and_lava(sub.head_in_drowning_liquid(), sub.in_lava())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::LiquidType;
    use terraria_items::prelude::Item;
    use terraria_world::prelude::Tile;

    #[test]
    fn breath_drains_underwater_drowns_at_zero_and_recovers_in_air() {
        let mut player = PlayerState::new("Diver", WorldPos::ZERO);
        assert_eq!(player.breath_state.breath, DEFAULT_BREATH_MAX);
        assert_eq!(player.breath_state.breath_max, 200);

        // 7 ticks underwater drains 1 breath unit
        for _ in 0..7 {
            player.step_breath_and_lava(true, false);
        }
        assert_eq!(player.breath_state.breath, 199);

        // Drain to 0 and test periodic drowning (-2 HP every 7 ticks)
        player.breath_state.breath = 0;
        player.breath_state.breath_cd = 0;
        let mut total_drown = 0;
        for _ in 0..14 {
            total_drown += player.step_breath_and_lava(true, false).drowning_damage;
        }
        assert_eq!(total_drown, 4);
        assert_eq!(player.hp, 96);

        // Out of liquid recovers +3 breath per tick up to breath_max
        player.step_breath_and_lava(false, false);
        assert_eq!(player.breath_state.breath, 3);
        for _ in 0..100 {
            player.step_breath_and_lava(false, false);
        }
        assert_eq!(player.breath_state.breath, DEFAULT_BREATH_MAX);
    }

    #[test]
    fn gills_shell_reed_and_diving_helmet_modify_breath_drain() {
        // Breathing Reed halves drain speed (14 ticks per unit vs 7)
        let mut reed = PlayerState::new("Reed", WorldPos::ZERO);
        reed.inventory.slots[0] = Item::new(ItemId(186), 1);
        for _ in 0..28 {
            reed.step_breath_and_lava(true, false);
        }
        assert_eq!(reed.breath_state.breath, 198);

        // Diving Helmet slows drain by 3x (21 ticks per unit)
        let mut helmet = PlayerState::new("Helmet", WorldPos::ZERO);
        helmet.inventory.armor[0] = Item::new(ItemId(268), 1);
        for _ in 0..21 {
            helmet.step_breath_and_lava(true, false);
        }
        assert_eq!(helmet.breath_state.breath, 199);

        // Gills buff completely negates breath drain
        let mut gills = PlayerState::new("Gills", WorldPos::ZERO);
        gills.apply_buff(BuffKind::Gills, 3600);
        for _ in 0..100 {
            gills.step_breath_and_lava(true, false);
        }
        assert_eq!(gills.breath_state.breath, DEFAULT_BREATH_MAX);

        // Celestial Shell (3110) negates breath drain
        let mut shell = PlayerState::new("Shell", WorldPos::ZERO);
        shell.inventory.accessories[0] = Item::new(ItemId(3110), 1);
        for _ in 0..100 {
            shell.step_breath_and_lava(true, false);
        }
        assert_eq!(shell.breath_state.breath, DEFAULT_BREATH_MAX);
    }

    #[test]
    fn lava_charm_terraspark_and_obsidian_skin_protect_from_lava() {
        // Without protection: immediate lava damage + On Fire!
        let mut bare = PlayerState::new("Bare", WorldPos::ZERO);
        let res = bare.step_breath_and_lava(false, true);
        assert_eq!(res.lava_damage, LAVA_BASE_DAMAGE);
        assert!(res.applied_on_fire);
        assert_eq!(bare.hp, 20);
        assert!(bare.has_debuff(Debuff::OnFire));

        // With Obsidian Skin buff: 0 damage in lava
        let mut obs = PlayerState::new("Obsidian", WorldPos::ZERO);
        obs.apply_buff(BuffKind::ObsidianSkin, 3600);
        for _ in 0..60 {
            let r = obs.step_breath_and_lava(false, true);
            assert_eq!(r.lava_damage, 0);
        }
        assert_eq!(obs.hp, 100);

        // Lava Charm (906), Lava Waders (908), and Terraspark Boots (5000) grant 420 ticks immunity
        for item_id in [906, 908, 5000] {
            let mut p = PlayerState::new("Charm", WorldPos::ZERO);
            p.inventory.accessories[0] = Item::new(ItemId(item_id), 1);
            // Recharge out of lava up to 420 ticks
            for _ in 0..LAVA_CHARM_MAX_TICKS {
                p.step_breath_and_lava(false, false);
            }
            assert_eq!(p.breath_state.lava_immune_ticks, LAVA_CHARM_MAX_TICKS);

            // Survive 420 full ticks in lava with 0 damage
            for _ in 0..LAVA_CHARM_MAX_TICKS {
                let r = p.step_breath_and_lava(false, true);
                assert_eq!(r.lava_damage, 0);
            }
            assert_eq!(p.breath_state.lava_immune_ticks, 0);
            assert_eq!(p.hp, 100);

            // Next tick in lava deals damage
            let r_burn = p.step_breath_and_lava(false, true);
            assert_eq!(r_burn.lava_damage, LAVA_BASE_DAMAGE);
            assert_eq!(p.hp, 20);

            // Stepping out of lava recharges immunity
            p.step_breath_and_lava(false, false);
            assert_eq!(p.breath_state.lava_immune_ticks, 1);
        }
    }

    #[test]
    fn world_liquid_detection_triggers_breath_and_lava() {
        let world = WorldMap::new(20, 20);
        let mut water = Tile::EMPTY;
        water.set_liquid(LiquidType::Water, 255);
        for y in 4..=8 {
            for x in 4..=8 {
                world.set_tile(TilePos::new(x, y), water);
            }
        }
        let mut player = PlayerState::new("Swimmer", WorldPos::new(80.0, 80.0));
        let sub = detect_liquid_submersion(&world, &player);
        assert!(sub.head_in_water);
        assert!(sub.body_in_water);
        for _ in 0..7 {
            player.update_breath_in_world(&world);
        }
        assert_eq!(player.breath_state.breath, 199);
    }
}
