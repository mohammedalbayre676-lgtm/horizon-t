//! Player state representation and stats.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{Direction, ItemId, TilePos, WorldPos};
use terraria_items::{
    inventory_slot::InventorySlot,
    prelude::{Inventory, Item},
};
use terraria_physics::prelude::PhysicsBody;

pub const PLAYER_WIDTH: f32 = 20.0;
pub const PLAYER_HEIGHT: f32 = 42.0;

/// Permanent one-time character upgrades from Shimmer transmutation and Torch God (Terraria 1.4.4+).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PermanentUpgrades {
    /// Vital Crystal (`ItemId(5337)`): permanently increases life regeneration by +20%.
    pub vital_crystal: bool,
    /// Aegis Fruit (`ItemId(5338)`): permanently increases defense by +4.
    pub aegis_fruit: bool,
    /// Arcane Crystal (`ItemId(5339)`): permanently increases mana regeneration by +5%.
    pub arcane_crystal: bool,
    /// Ambrosia (`ItemId(5342)`): permanently increases mining & building speed by +5%.
    pub ambrosia: bool,
    /// Gummy Worm (`ItemId(5341)`): permanently increases fishing power by +3.
    pub gummy_worm: bool,
    /// Galaxy Pearl (`ItemId(5340)`): permanently increases luck by +0.03.
    pub galaxy_pearl: bool,
    /// Artisan Loaf (`ItemId(5326)`): permanently increases crafting station reach by +4 tiles.
    pub artisan_loaf: bool,
    /// Torch God's Favor (`ItemId(5043)`): permanently unlocks automatic biome torch swapping.
    pub torch_gods_favor: bool,
}

impl PermanentUpgrades {
    /// Permanent flat defense bonus (+4 from Aegis Fruit).
    #[inline]
    pub const fn defense_bonus(self) -> i32 {
        if self.aegis_fruit {
            4
        } else {
            0
        }
    }

    /// Permanent life regeneration multiplier (1.20x with Vital Crystal).
    #[inline]
    pub const fn life_regen_mult(self) -> f32 {
        if self.vital_crystal {
            1.2
        } else {
            1.0
        }
    }

    /// Permanent mana regeneration multiplier (1.05x with Arcane Crystal).
    #[inline]
    pub const fn mana_regen_mult(self) -> f32 {
        if self.arcane_crystal {
            1.05
        } else {
            1.0
        }
    }

    /// Permanent mining use-time multiplier (0.95x with Ambrosia = +5% mining speed).
    #[inline]
    pub const fn mining_speed_mult(self) -> f32 {
        if self.ambrosia {
            0.95
        } else {
            1.0
        }
    }

    /// Permanent block/wall placement use-time multiplier (0.95x with Ambrosia).
    #[inline]
    pub const fn building_speed_mult(self) -> f32 {
        if self.ambrosia {
            0.95
        } else {
            1.0
        }
    }

    /// Permanent fishing power bonus (+3 from Gummy Worm).
    #[inline]
    pub const fn fishing_power_bonus(self) -> i32 {
        if self.gummy_worm {
            3
        } else {
            0
        }
    }

    /// Permanent luck bonus (+0.03 from Galaxy Pearl).
    #[inline]
    pub const fn luck_bonus(self) -> f32 {
        if self.galaxy_pearl {
            0.03
        } else {
            0.0
        }
    }

    /// Permanent crafting station reach bonus (+4 tiles from Artisan Loaf).
    #[inline]
    pub const fn crafting_reach_bonus(self) -> i32 {
        if self.artisan_loaf {
            4
        } else {
            0
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
    #[serde(default)]
    pub max_mana_bonus: i32,
    #[serde(default)]
    pub mana_regen_delay: f32,
    #[serde(default)]
    pub mana_regen_count: i32,
    #[serde(default)]
    pub mana_regen_bonus: i32,
    #[serde(default)]
    pub mana_regen_buff: bool,
    #[serde(default)]
    pub mana_sickness_timer: u32,
    #[serde(default = "default_one_f32")]
    pub mana_cost_mult: f32,
    #[serde(default = "default_one_f32")]
    pub magic_damage_mult: f32,
    #[serde(default)]
    pub magic_crit_chance: f32,
    pub direction: Direction,
    pub inventory: Inventory,
    /// Display-only armor selected by a co-op host for this remote player.
    #[serde(skip)]
    pub remote_armor: Option<[ItemId; 3]>,
    #[serde(skip)]
    pub body: PhysicsBody,
    #[serde(default)]
    pub inverted_gravity: bool,
    #[serde(skip)]
    pub visual_history: [WorldPos; 12],
    #[serde(skip)]
    pub armor_particles: Vec<crate::visuals::ArmorParticle>,
    #[serde(skip)]
    pub regeneration_pulse_ticks: u8,
    pub item_animation_ticks: u32,
    pub immune_time_ticks: u32,
    #[serde(default)]
    pub jump_hold_timer: u32,
    #[serde(default = "default_true")]
    pub jump_released: bool,
    #[serde(default)]
    pub fall_start_y: f32,
    #[serde(default)]
    pub is_grappled: bool,
    #[serde(default)]
    pub panic_ticks: u32,
    #[serde(default)]
    pub cerebral_mindtrick_ticks: u32,
    #[serde(default)]
    pub health_regen_time: u32,
    #[serde(default)]
    pub health_regen_count: i32,
    #[serde(default)]
    pub light_pet: Option<terraria_core::prelude::ItemId>,
    #[serde(default)]
    pub vanity_pet: Option<terraria_core::prelude::ItemId>,
    #[serde(skip)]
    pub inventory_open: bool,
    #[serde(skip)]
    pub coop_inventory: bool,
    #[serde(skip)]
    pub inventory_selection: Option<(InventorySlot, Item)>,
    #[serde(default)]
    pub cursor_item: terraria_items::prelude::Item,
    #[serde(skip)]
    pub inventory_cursor: Vec2,
    #[serde(default)]
    pub debuffs: Vec<crate::buffs::ActiveDebuff>,
    #[serde(default)]
    pub buffs: Vec<crate::buffs::ActiveBuff>,
    /// Active canonical catalog buffs `(BuffID, remaining_ticks)` beyond typed [`crate::buffs::BuffKind`]/[`crate::buffs::Debuff`].
    #[serde(default)]
    pub catalog_buffs: Vec<(u16, u32)>,
    /// Equipped armor dye item IDs (`[head, body, legs]`; `ItemId(0)` = undyed).
    #[serde(default)]
    pub armor_dyes: [ItemId; 3],
    /// Character hairstyle index (`0..=165`).
    #[serde(default)]
    pub hair_style: u32,
    /// Character hair RGB color (`[r, g, b]`).
    #[serde(default = "default_hair_color")]
    pub hair_color: [u8; 3],
    #[serde(default)]
    pub breath_state: crate::breath::BreathState,
    #[serde(default)]
    pub permanent_upgrades: PermanentUpgrades,
    #[serde(default)]
    pub food: Option<crate::food::FoodBuff>,
    #[serde(skip)]
    pub tentacle_embedded_this_swing: bool,
    #[serde(skip)]
    pub burning_damage_count: u8,
    #[serde(skip)]
    pub on_fire_damage_count: u8,
    #[serde(skip)]
    pub poison_damage_count: u8,
    #[serde(skip)]
    pub honey_regen_count: u8,
    #[serde(skip)]
    pub buff_dot_tick: u8,
    #[serde(default)]
    pub active_mount: Option<terraria_core::prelude::ItemId>,
    /// Active canonical Terraria 1.4.5.0 `MountID` (`0..=63`) resolved via [`crate::mount_catalog`].
    #[serde(default)]
    pub active_mount_id: Option<u16>,
    #[serde(default)]
    pub demon_heart_used: bool,
    /// Whether the player is currently sleeping in a bed (accelerates world time & boosts regen).
    #[serde(default)]
    pub is_sleeping: bool,
    /// Anchor tile coordinates of the bed the player is currently sleeping in.
    #[serde(default)]
    pub sleep_bed_pos: Option<TilePos>,
    /// Player-selected bed spawn tile overriding the world default spawn point.
    #[serde(default)]
    pub spawn_override: Option<TilePos>,
    /// Remaining ticks in the active weapon/item use animation (`0` when idle).
    #[serde(default)]
    pub use_anim_ticks: u16,
    /// Total duration in ticks of the active (or most recently completed) item use animation.
    #[serde(default)]
    pub use_anim_max: u16,
    /// Active Terraria `ItemUseStyleID` (`1`=Swing, `2`=Drink, `3`=Thrust, `4`=HoldUp, `5`=Shoot, `9`=Eat, `13`=Rapier).
    #[serde(default)]
    pub active_use_style: u8,
    /// Canonical `ItemID` currently animated in the player's hand (`0` when idle).
    #[serde(default)]
    pub active_use_item_id: u16,
}

fn default_true() -> bool {
    true
}

fn default_one_f32() -> f32 {
    1.0
}

fn default_hair_color() -> [u8; 3] {
    [215, 90, 55]
}

impl PlayerState {
    pub fn new(name: impl Into<String>, spawn_pos: WorldPos) -> Self {
        Self {
            name: name.into(),
            hp: 100,
            max_hp: 100,
            mana: 20,
            max_mana: 20,
            max_mana_bonus: 0,
            mana_regen_delay: 0.0,
            mana_regen_count: 0,
            mana_regen_bonus: 0,
            mana_regen_buff: false,
            mana_sickness_timer: 0,
            mana_cost_mult: 1.0,
            magic_damage_mult: 1.0,
            magic_crit_chance: 4.0, // Base 4% magic crit
            direction: Direction::Right,
            inventory: Inventory::new(),
            body: PhysicsBody::new(spawn_pos, Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT)),
            inverted_gravity: false,
            visual_history: [spawn_pos; 12],
            armor_particles: Vec::new(),
            regeneration_pulse_ticks: 0,
            item_animation_ticks: 0,
            immune_time_ticks: 0,
            jump_hold_timer: 0,
            jump_released: true,
            fall_start_y: spawn_pos.y(),
            is_grappled: false,
            panic_ticks: 0,
            cerebral_mindtrick_ticks: 0,
            health_regen_time: 0,
            health_regen_count: 0,
            light_pet: None,
            vanity_pet: None,
            inventory_open: false,
            remote_armor: None,
            coop_inventory: false,
            inventory_selection: None,
            cursor_item: terraria_items::prelude::Item::EMPTY,
            inventory_cursor: Vec2::ZERO,
            debuffs: Vec::new(),
            buffs: Vec::new(),
            catalog_buffs: Vec::new(),
            armor_dyes: [ItemId(0); 3],
            hair_style: 0,
            hair_color: default_hair_color(),
            breath_state: crate::breath::BreathState::default(),
            permanent_upgrades: PermanentUpgrades::default(),
            food: None,
            tentacle_embedded_this_swing: false,
            burning_damage_count: 0,
            on_fire_damage_count: 0,
            poison_damage_count: 0,
            honey_regen_count: 0,
            buff_dot_tick: 0,
            active_mount: None,
            active_mount_id: None,
            demon_heart_used: false,
            is_sleeping: false,
            sleep_bed_pos: None,
            spawn_override: None,
            use_anim_ticks: 0,
            use_anim_max: 0,
            active_use_style: 0,
            active_use_item_id: 0,
        }
    }

    /// Resets all transient combat, debuff, regeneration, and kinematic state for respawn
    /// while preserving permanent progression (`max_hp`, `max_mana`), `inventory`, and pets.
    pub fn reset_for_respawn(&mut self, spawn_pos: WorldPos) {
        self.hp = self.max_hp;
        self.mana = self.effective_max_mana();
        self.mana_sickness_timer = 0;
        self.mana_regen_delay = 0.0;
        self.mana_regen_count = 0;
        self.health_regen_time = 0;
        self.health_regen_count = 0;
        self.item_animation_ticks = 0;
        self.use_anim_ticks = 0;
        self.use_anim_max = 0;
        self.active_use_style = 0;
        self.active_use_item_id = 0;
        self.wake_from_bed();
        self.jump_hold_timer = 0;
        self.jump_released = true;
        self.is_grappled = false;
        self.debuffs.clear();
        self.buffs.clear();
        self.catalog_buffs.clear();
        self.food = None;
        self.panic_ticks = 0;
        self.cerebral_mindtrick_ticks = 0;
        self.burning_damage_count = 0;
        self.on_fire_damage_count = 0;
        self.poison_damage_count = 0;
        self.honey_regen_count = 0;
        self.buff_dot_tick = 0;
        let max_lava = crate::breath::max_lava_immune_ticks(self);
        self.breath_state.reset_for_respawn(max_lava);
        self.active_mount = None;
        self.active_mount_id = None;
        self.body.size = Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT);
        self.tentacle_embedded_this_swing = false;
        self.body.position = spawn_pos;
        self.set_inverted_gravity(false);
        self.body.velocity = Vec2::ZERO;
        self.body.gravity = 0.4;
        self.body.max_fall_speed = 10.0;
        self.body.on_ground = false;
        self.body.against_wall_left = false;
        self.body.against_wall_right = false;
        self.body.against_ceiling = false;
        self.body.ignore_platforms = false;
        self.fall_start_y = spawn_pos.y();
        self.visual_history.fill(spawn_pos);
        self.armor_particles.clear();
        self.regeneration_pulse_ticks = 0;
        self.immune_time_ticks = 180;
    }

    /// Evaluates fall damage upon landing on ground. Safe threshold is 25 tiles (400 px).
    /// Damage formula: ((fall_tiles - 25.0) * 10.0) as i32. Grappling or water completely cancels damage.
    pub fn check_fall_damage(&mut self) -> i32 {
        self.check_fall_damage_with_context(
            0,
            terraria_items::loot::mix_seed(u64::from(self.body.position.y().to_bits())),
        )
    }

    /// Landing uses the world's defense factor and the common accessory/immune hit path.
    pub fn check_fall_damage_with_context(&mut self, game_mode: u8, roll: u64) -> i32 {
        if self.hp <= 0
            || self.is_grappled
            || self
                .inventory
                .has_accessory(terraria_core::prelude::ItemId(158))
            || crate::wings::player_has_wings(self)
            || self.has_buff(crate::buffs::BuffKind::Featherfall)
            || self
                .active_mount_id
                .and_then(crate::mount_catalog::lookup_catalog_mount)
                .is_some_and(|m| m.fall_damage_mult <= 0.0)
        {
            self.fall_start_y = self.body.position.y();
            return 0;
        }

        let fall_px = ((self.body.position.y() - self.fall_start_y) * self.gravity_sign()).max(0.0);
        let fall_tiles = fall_px / 16.0;

        self.fall_start_y = self.body.position.y();

        if fall_tiles > 25.0 {
            let mut dmg = ((fall_tiles - 25.0) * 10.0) as i32;
            if self.has_buff(crate::buffs::BuffKind::Stoned) {
                dmg *= 2;
            }
            if let Some(row) = self
                .active_mount_id
                .and_then(crate::mount_catalog::lookup_catalog_mount)
            {
                dmg = (dmg as f32 * row.fall_damage_mult.clamp(0.0, 10.0)).round() as i32;
                if dmg <= 0 {
                    return 0;
                }
            }
            self.receive_armored_hit(dmg, game_mode, roll).damage
        } else {
            0
        }
    }

    /// Effective maximum HP including Lifeforce buff (+20%).
    #[inline]
    pub fn effective_max_hp(&self) -> i32 {
        let mult = self.buff_stat_modifiers().max_hp_mult;
        if (mult - 1.0).abs() < 1e-6 {
            self.max_hp
        } else {
            (self.max_hp as f32 * mult).round() as i32
        }
    }

    /// Center position of the player's bounding box in world pixel coordinates.
    #[inline]
    pub fn center(&self) -> Vec2 {
        self.body.position.0 + self.body.size * 0.5
    }

    /// World coordinates at the center of the bottom edge of player's feet.
    #[inline]
    pub fn feet_position(&self) -> Vec2 {
        Vec2::new(
            self.body.position.x() + self.body.size.x * 0.5,
            self.body.position.y()
                + if self.inverted_gravity {
                    0.0
                } else {
                    self.body.size.y
                },
        )
    }

    /// World coordinates at the center of the top edge of player's head.
    #[inline]
    pub fn head_position(&self) -> Vec2 {
        Vec2::new(
            self.body.position.x() + self.body.size.x * 0.5,
            self.body.position.y()
                + if self.inverted_gravity {
                    self.body.size.y
                } else {
                    0.0
                },
        )
    }

    /// Checks if the player is currently standing on ground or a platform.
    #[inline]
    pub fn is_on_ground(&self) -> bool {
        self.body.on_ground
    }

    /// Checks if the player is colliding with a solid wall horizontally.
    #[inline]
    pub fn is_against_wall(&self) -> bool {
        self.body.against_wall_left || self.body.against_wall_right
    }

    /// Checks if the player is colliding with a solid wall on the left.
    #[inline]
    pub fn is_against_wall_left(&self) -> bool {
        self.body.against_wall_left
    }

    /// Checks if the player is colliding with a solid wall on the right.
    #[inline]
    pub fn is_against_wall_right(&self) -> bool {
        self.body.against_wall_right
    }

    /// Checks if the player's head is hitting a ceiling block.
    #[inline]
    pub fn is_against_ceiling(&self) -> bool {
        self.body.against_ceiling
    }

    /// Resets jump timers and input release latch.
    #[inline]
    pub fn reset_jump(&mut self) {
        self.jump_hold_timer = 0;
        self.jump_released = true;
    }

    /// Effective maximum mana including base capacity and equipment bonuses (capped at 400).
    #[inline]
    pub fn effective_max_mana(&self) -> i32 {
        (self.max_mana + self.max_mana_bonus).clamp(20, 400)
    }

    pub fn restore_mana(&mut self, amount: i32) -> i32 {
        if self.hp <= 0 || amount <= 0 {
            return 0;
        }
        let gained = amount.min((self.effective_max_mana() - self.mana).max(0));
        self.mana += gained;
        gained
    }

    /// Updates mana regeneration per simulation tick matching Terraria's `UpdateManaRegen`.
    pub fn update_mana_regen(&mut self, is_moving: bool) {
        if self.hp <= 0 {
            self.mana_regen_delay = 0.0;
            self.mana_regen_count = 0;
            return;
        }
        let max_m = self.effective_max_mana();
        let buff_mods = self.buff_stat_modifiers();
        let mana_regen_active = self.mana_regen_buff || buff_mods.mana_regen;

        if self.mana_regen_delay > 0.0 {
            self.mana_regen_delay -= 1.0;
            if !is_moving {
                self.mana_regen_delay -= 1.0; // Stationary recovery speed bonus
            }
            if mana_regen_active && self.mana_regen_delay > 20.0 {
                self.mana_regen_delay = 20.0;
            }
        } else {
            self.mana_regen_delay = 0.0;
            let star_bonus = if buff_mods.star_in_a_bottle { 2 } else { 0 };
            let base_regen = max_m / 3 + 1 + self.mana_regen_bonus + star_bonus;
            let mut regen = if is_moving {
                (base_regen / 2).max(1)
            } else {
                base_regen
            };

            let fraction = if mana_regen_active {
                1.0
            } else {
                (self.mana as f32 / max_m as f32) * 0.8 + 0.2
            };

            let arcane_mult = self.permanent_upgrades.mana_regen_mult();
            regen = ((regen as f32 * fraction * 1.15 * arcane_mult) as i32).max(1);
            self.mana_regen_count += regen;

            while self.mana_regen_count >= 120 {
                self.mana_regen_count -= 120;
                if self.mana < max_m {
                    self.mana += 1;
                }
            }
        }

        // Decay Mana Sickness debuff
        if self.mana_sickness_timer > 0 {
            self.mana_sickness_timer -= 1;
        }
    }

    /// Consumes mana for a spell cast. Returns true if sufficient mana was available.
    /// If mana is insufficient but the player has Mana Flower equipped, automatically drinks
    /// mana potions from the inventory.
    pub fn consume_mana(&mut self, base_cost: i32) -> bool {
        if self.hp <= 0
            || self.has_debuff(crate::buffs::Debuff::Silenced)
            || self.has_debuff(crate::buffs::Debuff::Cursed)
        {
            return false;
        }
        let final_cost = ((base_cost as f32 * self.mana_cost_mult).round() as i32).max(0);
        if final_cost == 0 {
            return true;
        }
        if self.mana < final_cost
            && (self
                .inventory
                .has_accessory(terraria_core::prelude::ItemId(555))
                || self.equipment_stat_modifiers().auto_mana)
        {
            while self.mana < final_cost && self.auto_consume_mana_potion() {}
        }
        if self.mana >= final_cost {
            self.mana -= final_cost;
            // Terraria standard mana regen delay: (statManaMax2 - statMana) / statManaMax2 * 60 + 60
            let max_m = self.effective_max_mana();
            let missing_frac = (max_m - self.mana) as f32 / max_m as f32;
            self.mana_regen_delay = (missing_frac * 60.0 + 60.0).max(30.0);
            true
        } else {
            false
        }
    }

    /// Automatically consumes the first available mana potion from the inventory,
    /// restoring mana and applying Mana Sickness. Returns true if a potion was consumed.
    pub fn auto_consume_mana_potion(&mut self) -> bool {
        for slot in &mut self.inventory.slots {
            if slot.stack > 0 {
                let mana_restore = match slot.id.0 {
                    110 => Some(50),   // Lesser Mana Potion
                    189 => Some(100),  // Mana Potion
                    500 => Some(150),  // Greater Mana Potion
                    2209 => Some(200), // Super Mana Potion
                    _ => None,
                };
                if let Some(restore) = mana_restore {
                    slot.stack -= 1;
                    if slot.stack <= 0 {
                        slot.clear();
                    }
                    self.use_mana_potion(restore);
                    return true;
                }
            }
        }
        false
    }

    /// Consumes a Mana Crystal to permanently increase max mana by 20 (up to 200).
    pub fn use_mana_crystal(&mut self) -> bool {
        self.consume_mana_crystal()
    }

    /// Consumes a Mana Crystal (`ItemId(109)`) to permanently increase max mana by 20 (up to 200).
    pub fn consume_mana_crystal(&mut self) -> bool {
        if self.hp > 0 && self.max_mana < 200 {
            self.max_mana = (self.max_mana + 20).min(200);
            self.mana = self.effective_max_mana();
            true
        } else {
            false
        }
    }

    /// Consumes a Life Crystal to permanently increase max HP by 20 (up to 400).
    pub fn use_life_crystal(&mut self) -> bool {
        self.consume_life_crystal()
    }

    /// Consumes a Life Crystal (`ItemId(29)`) to permanently increase max HP by 20 (up to 400).
    pub fn consume_life_crystal(&mut self) -> bool {
        if self.hp > 0 && self.max_hp < 400 {
            self.max_hp = (self.max_hp + 20).min(400);
            self.hp = (self.hp + 20).min(self.effective_max_hp());
            true
        } else {
            false
        }
    }

    /// Consumes a Life Fruit (`ItemId(1291)`) to permanently increase max HP by 5 (400 -> 500).
    /// Requires `max_hp >= 400`.
    pub fn consume_life_fruit(&mut self) -> bool {
        if self.hp > 0 && self.max_hp >= 400 && self.max_hp < 500 {
            self.max_hp = (self.max_hp + 5).min(500);
            self.hp = (self.hp + 5).min(self.effective_max_hp());
            true
        } else {
            false
        }
    }

    /// Consumes a one-time permanent Shimmer or Torch God upgrade item (`5337..=5342`, `5326`, `5043`).
    pub fn consume_shimmer_upgrade(&mut self, item_id: ItemId) -> bool {
        if self.hp <= 0 {
            return false;
        }
        let flag = match item_id.0 {
            5337 => &mut self.permanent_upgrades.vital_crystal,
            5338 => &mut self.permanent_upgrades.aegis_fruit,
            5339 => &mut self.permanent_upgrades.arcane_crystal,
            5340 => &mut self.permanent_upgrades.galaxy_pearl,
            5341 => &mut self.permanent_upgrades.gummy_worm,
            5342 => &mut self.permanent_upgrades.ambrosia,
            5326 => &mut self.permanent_upgrades.artisan_loaf,
            5043 => &mut self.permanent_upgrades.torch_gods_favor,
            _ => return false,
        };
        if *flag {
            false
        } else {
            *flag = true;
            true
        }
    }

    /// Drinks a Mana Potion, restoring mana and inflicting Mana Sickness debuff.
    pub fn use_mana_potion(&mut self, amount: i32) {
        if self.hp <= 0 {
            return;
        }
        let max_m = self.effective_max_mana();
        self.mana = (self.mana + amount).min(max_m);
        // 5 seconds (300 ticks) of Mana Sickness per potion, max 10 seconds (600 ticks)
        self.mana_sickness_timer = (self.mana_sickness_timer + 300).min(600);
        self.apply_debuff(crate::buffs::Debuff::ManaSickness, self.mana_sickness_timer);
    }

    /// Net magic damage multiplier including armor buffs, potion buffs, and Mana Sickness penalty.
    #[inline]
    pub fn magic_damage_multiplier(&self) -> f32 {
        let buff_mods = self.buff_stat_modifiers();
        let mut mult = self.magic_damage_mult * buff_mods.magic_damage_mult * buff_mods.damage_mult;
        let timer = if self.mana_sickness_timer > 0 {
            self.mana_sickness_timer
        } else if let Some(b) = self
            .debuffs
            .iter()
            .find(|b| b.kind == crate::buffs::Debuff::ManaSickness)
        {
            b.ticks
        } else {
            0
        };
        if timer > 0 {
            // Penalty starts at 25% (or up to 50% on consecutive drinks) and tapers linearly to 0
            let penalty = (timer as f32 / 1200.0).clamp(0.0, 0.50);
            mult *= 1.0 - penalty;
        }
        mult
    }

    /// Returns aggregated equipment stat modifiers across active armor and accessories.
    /// Returns aggregated equipment stat modifiers for the specified difficulty (Expert/Master activates 6th slot).
    #[inline]
    pub fn equipment_stat_modifiers_with_difficulty(
        &self,
        difficulty: u8,
    ) -> terraria_items::inventory::EquipmentStatModifiers {
        self.inventory
            .get_equipment_stat_modifiers_with_difficulty(difficulty)
    }

    /// Consumes a Demon Heart (ID 3335) to permanently unlock a 6th accessory slot in Expert/Master modes.
    /// Can only be used once per character. Returns true if consumed, false if already used.
    pub fn use_demon_heart(&mut self) -> bool {
        if !self.demon_heart_used && !self.inventory.demon_heart_used {
            self.demon_heart_used = true;
            self.inventory.demon_heart_used = true;
            true
        } else {
            false
        }
    }

    /// Returns the number of active accessory slots (5 in Classic, 6 in Expert/Master with Demon Heart).
    #[inline]
    pub fn active_accessory_slots(&self, difficulty: u8) -> usize {
        let demon_heart = self.demon_heart_used || self.inventory.demon_heart_used;
        if demon_heart && difficulty >= 1 {
            6
        } else {
            5
        }
    }

    /// Net melee damage multiplier including equipment and buff bonuses.
    #[inline]
    pub fn melee_damage_multiplier(&self) -> f32 {
        let mods = self.equipment_stat_modifiers();
        mods.melee_damage_mult * mods.all_damage_mult * self.buff_stat_modifiers().damage_mult
    }

    /// Net melee damage multiplier evaluated with difficulty.
    #[inline]
    pub fn melee_damage_multiplier_with_difficulty(&self, difficulty: u8) -> f32 {
        let mods = self.equipment_stat_modifiers_with_difficulty(difficulty);
        mods.melee_damage_mult * mods.all_damage_mult * self.buff_stat_modifiers().damage_mult
    }

    /// Net ranged damage multiplier including equipment and buff bonuses.
    #[inline]
    pub fn ranged_damage_multiplier(&self) -> f32 {
        let mods = self.equipment_stat_modifiers();
        mods.ranged_damage_mult * mods.all_damage_mult * self.buff_stat_modifiers().damage_mult
    }

    /// Net ranged arrow damage multiplier including Archery buff (+20%).
    #[inline]
    pub fn ranged_arrow_damage_multiplier(&self) -> f32 {
        self.ranged_damage_multiplier() * self.buff_stat_modifiers().ranged_arrow_mult
    }

    /// Net ranged damage multiplier evaluated with difficulty.
    #[inline]
    pub fn ranged_damage_multiplier_with_difficulty(&self, difficulty: u8) -> f32 {
        let mods = self.equipment_stat_modifiers_with_difficulty(difficulty);
        mods.ranged_damage_mult * mods.all_damage_mult * self.buff_stat_modifiers().damage_mult
    }

    /// Net summon damage multiplier evaluated with difficulty.
    #[inline]
    pub fn summon_damage_multiplier_with_difficulty(&self, difficulty: u8) -> f32 {
        let mods = self.equipment_stat_modifiers_with_difficulty(difficulty);
        mods.summon_damage_mult * mods.all_damage_mult * self.buff_stat_modifiers().damage_mult
    }

    /// Returns the maximum allowed active minions (base 1 + equipment bonuses + Summoning/Bewitched buffs).
    #[inline]
    pub fn max_minions(&self) -> i32 {
        1 + self.equipment_stat_modifiers().max_minions_bonus
            + self.buff_stat_modifiers().extra_minions
    }

    /// Whether the player emits light (e.g. from Magiluminescence).
    #[inline]
    pub fn emits_light(&self) -> bool {
        self.equipment_stat_modifiers().emits_light || self.has_buff(crate::buffs::BuffKind::Shine)
    }

    /// Light emission radius (e.g. 120.0 for Magiluminescence).
    #[inline]
    pub fn light_radius(&self) -> f32 {
        let equip = self.equipment_stat_modifiers().light_radius;
        if self.has_buff(crate::buffs::BuffKind::Shine) {
            equip.max(140.0)
        } else {
            equip
        }
    }

    /// Returns false if incapacitated by debuffs (e.g. Frozen or Stoned).
    #[inline]
    pub fn can_move(&self) -> bool {
        self.hp > 0
            && !self.has_debuff(crate::buffs::Debuff::Frozen)
            && !self.has_buff(crate::buffs::BuffKind::Stoned)
    }

    /// Returns false if unable to use weapons/items (e.g. Frozen, Stoned, Cursed, or dead).
    #[inline]
    pub fn can_use_items(&self) -> bool {
        self.hp > 0
            && !self.has_debuff(crate::buffs::Debuff::Frozen)
            && !self.has_buff(crate::buffs::BuffKind::Stoned)
            && !self.has_debuff(crate::buffs::Debuff::Cursed)
    }

    /// Checks if a mount is currently active.
    #[inline]
    pub fn is_mounted(&self) -> bool {
        self.active_mount_id.is_some()
            || self.active_mount.is_some()
            || self.has_debuff(crate::buffs::Debuff::SlimeMount)
            || self.has_debuff(crate::buffs::Debuff::BeeMount)
            || self.has_buff(crate::buffs::BuffKind::UnicornMount)
            || self.has_buff(crate::buffs::BuffKind::UfoMount)
            || self.has_buff(crate::buffs::BuffKind::WitchBroomMount)
            || self.has_buff(crate::buffs::BuffKind::CuteFishronMount)
            || self.has_buff(crate::buffs::BuffKind::MinecartMount)
    }

    /// Returns the active [`crate::mount_catalog::CatalogMountRow`] when mounted via `active_mount_id`.
    #[inline]
    pub fn active_catalog_mount(&self) -> Option<&'static crate::mount_catalog::CatalogMountRow> {
        self.active_mount_id
            .and_then(crate::mount_catalog::lookup_catalog_mount)
    }

    /// Adjusts the player's hitbox height by `height_boost`, keeping feet anchored cleanly.
    pub(crate) fn apply_catalog_mount_height(&mut self, height_boost: i16) {
        let target_height = (PLAYER_HEIGHT + f32::from(height_boost)).max(PLAYER_HEIGHT);
        let delta = target_height - self.body.size.y;
        if delta.abs() > 1e-4 {
            self.body.size.y = target_height;
            self.body.position.0.y -= delta * self.gravity_sign();
        }
    }

    /// Mounts any of the 64 canonical Terraria 1.4.5.0 mounts (`MountID` `0..=63`) from
    /// [`crate::mount_catalog::MOUNT_CATALOG`], applying its hitbox `height_boost`.
    pub fn mount_by_id(
        &mut self,
        mount_id: u16,
    ) -> Option<&'static crate::mount_catalog::CatalogMountRow> {
        let row = crate::mount_catalog::lookup_catalog_mount(mount_id)?;
        self.clear_mount_buffs();
        self.active_mount = None;
        self.active_mount_id = Some(row.id);
        self.apply_catalog_mount_height(row.height_boost);
        Some(row)
    }

    /// Mounts the canonical Terraria 1.4.5.0 mount associated with `buff_id` (`buff_id != 0`).
    pub fn mount_by_buff(
        &mut self,
        buff_id: u16,
    ) -> Option<&'static crate::mount_catalog::CatalogMountRow> {
        if buff_id == 0 {
            return None;
        }
        let row = crate::mount_catalog::lookup_catalog_mount_by_buff(buff_id)?;
        self.mount_by_id(row.id)
    }

    /// Dismounts any active catalog mount (`active_mount_id`) and restores default player height.
    pub fn dismount_catalog(&mut self) {
        self.active_mount_id = None;
        self.apply_catalog_mount_height(0);
    }

    fn clear_mount_buffs(&mut self) {
        self.remove_debuff(crate::buffs::Debuff::SlimeMount);
        self.remove_debuff(crate::buffs::Debuff::BeeMount);
        self.remove_buff(crate::buffs::BuffKind::UnicornMount);
        self.remove_buff(crate::buffs::BuffKind::UfoMount);
        self.remove_buff(crate::buffs::BuffKind::WitchBroomMount);
        self.remove_buff(crate::buffs::BuffKind::CuteFishronMount);
        self.remove_buff(crate::buffs::BuffKind::MinecartMount);
    }

    /// Mounts the Slimy Saddle (ID 2430), applying the Slime Mount buff.
    pub fn mount_slime(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(2430));
        self.apply_debuff(crate::buffs::Debuff::SlimeMount, u32::MAX / 2);
    }

    /// Mounts the Honeyed Goggles (ID 2502), applying the Bee Mount buff.
    pub fn mount_bee(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(2502));
        self.apply_debuff(crate::buffs::Debuff::BeeMount, u32::MAX / 2);
    }

    /// Mounts the Blessed Apple (ID 3260), applying the Unicorn Mount buff.
    pub fn mount_unicorn(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(3260));
        self.apply_buff(crate::buffs::BuffKind::UnicornMount, u32::MAX / 2);
    }

    /// Mounts the Cosmic Car Key (ID 2769), applying the UFO Mount buff.
    pub fn mount_ufo(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(2769));
        self.apply_buff(crate::buffs::BuffKind::UfoMount, u32::MAX / 2);
    }

    /// Mounts the Witch's Broom (ID 4796), applying the Witch's Broom buff.
    pub fn mount_witch_broom(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(4796));
        self.apply_buff(crate::buffs::BuffKind::WitchBroomMount, u32::MAX / 2);
    }

    /// Mounts the Shrimpy Truffle (ID 4981), applying the Cute Fishron Mount buff.
    pub fn mount_cute_fishron(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(4981));
        self.apply_buff(crate::buffs::BuffKind::CuteFishronMount, u32::MAX / 2);
    }

    /// Mounts a Minecart (ID 2343), applying the Minecart buff.
    pub fn mount_minecart(&mut self) {
        self.dismount_catalog();
        self.clear_mount_buffs();
        self.active_mount = Some(terraria_core::prelude::ItemId(2343));
        self.apply_buff(crate::buffs::BuffKind::MinecartMount, u32::MAX / 2);
    }

    /// Dismounts any active mount (both legacy and catalog mounts) and clears mount buffs.
    pub fn dismount(&mut self) {
        self.dismount_catalog();
        self.active_mount = None;
        self.clear_mount_buffs();
    }

    /// Equips a dye item (`ItemId(0)` clears the dye) into an armor dye slot (`0=head, 1=body, 2=legs`).
    /// Returns `false` if `slot >= 3`.
    pub fn set_armor_dye(&mut self, slot: usize, dye_id: ItemId) -> bool {
        if slot >= self.armor_dyes.len() {
            return false;
        }
        self.armor_dyes[slot] = dye_id;
        true
    }

    /// Returns the equipped dye item in armor dye `slot` (`0..3`), or `None` if undyed or out of bounds.
    #[inline]
    pub fn get_armor_dye(&self, slot: usize) -> Option<ItemId> {
        self.armor_dyes.get(slot).copied().filter(|id| id.0 > 0)
    }

    /// Sets the character's hairstyle index.
    #[inline]
    pub fn set_hair_style(&mut self, style: u32) {
        self.hair_style = style;
    }

    /// Returns the character's hairstyle index.
    #[inline]
    pub fn hair_style(&self) -> u32 {
        self.hair_style
    }

    /// Sets the character's hair RGB color.
    #[inline]
    pub fn set_hair_color(&mut self, rgb: [u8; 3]) {
        self.hair_color = rgb;
    }

    /// Returns the character's hair RGB color.
    #[inline]
    pub fn hair_color(&self) -> [u8; 3] {
        self.hair_color
    }

    /// Enters bed sleep at `bed_pos`, zeroing player velocity while alive.
    pub fn enter_bed_sleep(&mut self, bed_pos: TilePos) {
        if self.hp <= 0 {
            return;
        }
        self.is_sleeping = true;
        self.sleep_bed_pos = Some(bed_pos);
        self.body.velocity = Vec2::ZERO;
    }

    /// Wakes the player from bed sleep, clearing `is_sleeping` and `sleep_bed_pos`.
    pub fn wake_from_bed(&mut self) {
        self.is_sleeping = false;
        self.sleep_bed_pos = None;
    }

    /// Sets the player's persistent bed respawn point override (`spawn_override`).
    pub fn set_bed_spawn(&mut self, bed_pos: TilePos) {
        self.spawn_override = Some(bed_pos);
    }

    /// Starts a weapon or item use animation for `duration_ticks` using `use_style`.
    pub fn begin_item_use_animation(&mut self, item_id: u16, use_style: u8, duration_ticks: u16) {
        if duration_ticks == 0 || item_id == 0 {
            self.use_anim_ticks = 0;
            self.use_anim_max = 0;
            self.active_use_style = 0;
            self.active_use_item_id = 0;
            return;
        }
        self.use_anim_ticks = duration_ticks;
        self.use_anim_max = duration_ticks;
        self.active_use_style = use_style;
        self.active_use_item_id = item_id;
    }

    /// Advances the active item use animation by one simulation tick.
    pub fn tick_item_use_animation(&mut self) {
        if self.use_anim_ticks > 0 {
            self.use_anim_ticks -= 1;
            if self.use_anim_ticks == 0 {
                self.active_use_style = 0;
                self.active_use_item_id = 0;
            }
        }
    }

    /// Returns normalized animation progress in `0.0..=1.0` (`0.0` at start/idle, `1.0` at completion)
    /// for renderer weapon swing, thrust, and aim arcs.
    #[inline]
    pub fn use_anim_progress(&self) -> f32 {
        if self.use_anim_max == 0 {
            return 0.0;
        }
        let elapsed = self.use_anim_max.saturating_sub(self.use_anim_ticks);
        (f32::from(elapsed) / f32::from(self.use_anim_max)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mana_consumption_and_insufficient_handling() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        assert_eq!(player.mana, 20);
        assert_eq!(player.effective_max_mana(), 20);

        // Consume 6 mana (e.g. Space Gun)
        assert!(player.consume_mana(6));
        assert_eq!(player.mana, 14);
        assert!(player.mana_regen_delay > 0.0);

        // Attempt to consume 15 mana (exceeds current 14)
        assert!(!player.consume_mana(15));
        assert_eq!(
            player.mana, 14,
            "Mana must not change on insufficient funds"
        );
    }

    #[test]
    fn test_mana_crystal_capacity_increase() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        assert_eq!(player.max_mana, 20);

        // Consume 9 mana crystals to reach 200 max mana
        for i in 1..=9 {
            assert!(player.use_mana_crystal(), "Crystal {} should succeed", i);
            assert_eq!(player.max_mana, 20 + i * 20);
            assert_eq!(player.mana, player.max_mana);
        }
        assert_eq!(player.max_mana, 200);

        // 10th crystal must be refused (200 is cap)
        assert!(!player.use_mana_crystal());
        assert_eq!(player.max_mana, 200);
    }

    #[test]
    fn test_mana_regeneration_simulation() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        player.use_mana_crystal(); // 40 max mana
        player.mana = 10;
        player.mana_regen_delay = 10.0;

        // Tick while delay is active
        for _ in 0..10 {
            player.update_mana_regen(false);
        }
        assert_eq!(player.mana_regen_delay, 0.0);
        assert_eq!(player.mana, 10);

        // Now regen ticks should accumulate and restore mana
        for _ in 0..120 {
            player.update_mana_regen(false);
        }
        assert!(
            player.mana > 10,
            "Mana should regenerate after delay expires"
        );
    }

    #[test]
    fn test_mana_sickness_and_potion_use() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        player.max_mana = 200;
        player.mana = 50;

        // Drink Lesser Mana Potion (+50)
        player.use_mana_potion(50);
        assert_eq!(player.mana, 100);
        assert_eq!(player.mana_sickness_timer, 300);

        // Magic damage multiplier must be reduced by Mana Sickness
        assert!(player.magic_damage_multiplier() < 1.0);
    }

    #[test]
    fn reset_for_respawn_clears_transient_state_and_preserves_inventory_and_pets() {
        let spawn = WorldPos::new(320.0, 480.0);
        let mut player = PlayerState::new("Hero", WorldPos::new(100.0, 100.0));
        player.max_hp = 240;
        player.hp = 0;
        player.max_mana = 120;
        player.max_mana_bonus = 40;
        player.mana = 5;
        player.mana_sickness_timer = 450;
        player.mana_regen_delay = 42.0;
        player.mana_regen_count = 75;
        player.health_regen_time = 900;
        player.health_regen_count = 60;
        player.item_animation_ticks = 14;
        player.jump_hold_timer = 7;
        player.jump_released = false;
        player.is_grappled = true;
        player.panic_ticks = 200;
        player.cerebral_mindtrick_ticks = 180;
        player.burning_damage_count = 1;
        player.on_fire_damage_count = 9;
        player.poison_damage_count = 19;
        player.tentacle_embedded_this_swing = true;
        player.set_inverted_gravity(true);
        player.body.velocity = Vec2::new(4.0, -7.0);
        player.body.gravity = -0.15;
        player.body.on_ground = true;
        player.apply_debuff(crate::buffs::Debuff::OnFire, 200);
        player.food = Some(crate::food::FoodBuff {
            tier: 3,
            ticks: 1000,
        });
        player.regeneration_pulse_ticks = 8;
        player.light_pet = Some(terraria_core::prelude::ItemId::SHADOW_ORB);
        player.inventory.slots[0] = terraria_items::prelude::Item::new(
            terraria_core::prelude::ItemId::COPPER_BROADSWORD,
            1,
        );

        player.reset_for_respawn(spawn);

        assert_eq!(player.hp, 240);
        assert_eq!(player.mana, 160);
        assert_eq!(player.mana_sickness_timer, 0);
        assert_eq!(player.mana_regen_delay, 0.0);
        assert_eq!(player.mana_regen_count, 0);
        assert_eq!(player.health_regen_time, 0);
        assert_eq!(player.health_regen_count, 0);
        assert_eq!(player.item_animation_ticks, 0);
        assert_eq!(player.jump_hold_timer, 0);
        assert!(player.jump_released);
        assert!(!player.is_grappled);
        assert!(player.debuffs.is_empty());
        assert!(player.food.is_none());
        assert_eq!(player.panic_ticks, 0);
        assert_eq!(player.cerebral_mindtrick_ticks, 0);
        assert_eq!(player.burning_damage_count, 0);
        assert_eq!(player.on_fire_damage_count, 0);
        assert_eq!(player.poison_damage_count, 0);
        assert!(!player.tentacle_embedded_this_swing);
        assert!(!player.inverted_gravity);
        assert_eq!(player.body.position, spawn);
        assert_eq!(player.body.velocity, Vec2::ZERO);
        assert!((player.body.gravity - 0.4).abs() < 1e-6);
        assert!(!player.body.on_ground);
        assert_eq!(player.fall_start_y, spawn.y());
        assert!(player.visual_history.iter().all(|&p| p == spawn));
        assert!(player.armor_particles.is_empty());
        assert_eq!(player.regeneration_pulse_ticks, 0);
        assert_eq!(player.immune_time_ticks, 180);
        assert_eq!(
            player.light_pet,
            Some(terraria_core::prelude::ItemId::SHADOW_ORB)
        );
        assert_eq!(
            player.inventory.slots[0].id,
            terraria_core::prelude::ItemId::COPPER_BROADSWORD
        );
    }

    #[test]
    fn dead_player_guards_and_mana_sickness_linear_taper() {
        let mut player = PlayerState::new("Mage", WorldPos::new(100.0, 100.0));
        player.max_mana = 200;
        player.mana = 20;
        player.mana_sickness_timer = 300;
        assert!((player.magic_damage_multiplier() - 0.75).abs() < 1e-6);
        player.mana_sickness_timer = 600;
        assert!((player.magic_damage_multiplier() - 0.50).abs() < 1e-6);
        player.mana_sickness_timer = 12;
        assert!((player.magic_damage_multiplier() - 0.99).abs() < 1e-6);

        player.hp = 0;
        assert!(!player.consume_mana(1));
        player.use_mana_potion(50);
        assert_eq!(player.mana, 20);
        player.mana_regen_delay = 10.0;
        player.mana_regen_count = 90;
        player.update_mana_regen(false);
        assert_eq!(player.mana, 20);
        assert_eq!(player.mana_regen_delay, 0.0);
        assert_eq!(player.mana_regen_count, 0);
        assert_eq!(player.mana_sickness_timer, 12);
    }

    #[test]
    fn test_mana_flower_auto_consumption_and_potion_use() {
        let mut player = PlayerState::new("Mage", WorldPos::ZERO);
        player.max_mana = 200;
        player.mana = 10;
        // Equip Mana Flower (555)
        player.inventory.accessories[0] =
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(555), 1);
        // Put Lesser Mana Potions (110) in slot 0
        player.inventory.slots[0] =
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(110), 3);

        // Spell costs 40 mana (final cost with -8% is 37)
        // Mana is 10 < 37, so Mana Flower automatically consumes 1 potion (restoring 50 -> 60 mana)
        // then consumes 37 mana -> remaining mana 23.
        assert!(player.consume_mana(40));
        assert_eq!(player.inventory.slots[0].stack, 2);
        assert_eq!(player.mana, 20);
        assert!(player.has_debuff(crate::buffs::Debuff::ManaSickness));
        assert_eq!(player.mana_sickness_timer, 300);
    }

    #[test]
    fn test_magiluminescence_speed_light_and_bee_minions() {
        let mut player = PlayerState::new("Adventurer", WorldPos::ZERO);
        assert_eq!(player.max_minions(), 1);
        assert!(!player.emits_light());
        assert_eq!(player.light_radius(), 0.0);

        // Equip Magiluminescence (5107)
        player.inventory.accessories[0] =
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(5107), 1);
        assert!(player.emits_light());
        assert_eq!(player.light_radius(), 120.0);
        let mods = player.equipment_stat_modifiers();
        assert!((mods.movement_speed_mult - 1.15).abs() < 1e-4);
        assert!((mods.acceleration_mult - 1.75).abs() < 1e-4);

        // Equip Bee Armor
        player.inventory.armor = [
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(2361), 1),
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(2362), 1),
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(2363), 1),
        ];
        assert_eq!(player.max_minions(), 3); // 1 base + 2 set bonus

        // Equip Pygmy Necklace (1158)
        player.inventory.accessories[1] =
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(1158), 1);
        assert_eq!(player.max_minions(), 4); // 1 base + 2 Bee + 1 Pygmy
    }

    #[test]
    fn test_frozen_and_mounts_lifecycle() {
        let mut player = PlayerState::new("Rider", WorldPos::ZERO);
        assert!(player.can_move());
        assert!(player.can_use_items());
        assert!(!player.is_mounted());

        player.apply_debuff(crate::buffs::Debuff::Frozen, 100);
        assert!(!player.can_move());
        assert!(!player.can_use_items());
        player.remove_debuff(crate::buffs::Debuff::Frozen);
        assert!(player.can_move());
        assert!(player.can_use_items());

        player.mount_slime();
        assert!(player.is_mounted());
        assert_eq!(
            player.active_mount,
            Some(terraria_core::prelude::ItemId(2430))
        );
        assert!(player.has_debuff(crate::buffs::Debuff::SlimeMount));

        player.mount_bee();
        assert!(player.is_mounted());
        assert_eq!(
            player.active_mount,
            Some(terraria_core::prelude::ItemId(2502))
        );
        assert!(player.has_debuff(crate::buffs::Debuff::BeeMount));
        assert!(!player.has_debuff(crate::buffs::Debuff::SlimeMount));

        player.dismount();
        assert!(!player.is_mounted());
        assert!(player.active_mount.is_none());
        assert!(!player.has_debuff(crate::buffs::Debuff::BeeMount));
    }

    #[test]
    fn test_demon_heart_and_molten_armor_player_state() {
        let mut player = PlayerState::new("Underworld Conqueror", WorldPos::ZERO);
        assert!(!player.demon_heart_used);
        assert_eq!(player.active_accessory_slots(0), 5);
        assert_eq!(player.active_accessory_slots(1), 5);

        // Consume Demon Heart
        assert!(player.use_demon_heart());
        assert!(player.demon_heart_used);
        assert!(player.inventory.demon_heart_used);
        // Second consumption is rejected
        assert!(!player.use_demon_heart());

        // Gating by game mode
        assert_eq!(player.active_accessory_slots(0), 5); // Classic: 5 slots
        assert_eq!(player.active_accessory_slots(1), 6); // Expert: 6 slots
        assert_eq!(player.active_accessory_slots(2), 6); // Master: 6 slots

        // Preserved across respawn
        player.reset_for_respawn(WorldPos::new(200.0, 300.0));
        assert!(player.demon_heart_used);
        assert_eq!(player.active_accessory_slots(1), 6);

        // Equip Molten Armor
        player.inventory.armor = [
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(231), 1),
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(232), 1),
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(233), 1),
        ];
        let mods = player.equipment_stat_modifiers();
        assert!(mods.fire_immunity);
        assert!((player.melee_damage_multiplier() - 1.17).abs() < 1e-4);

        // Place Warrior Emblem (489) in the 6th accessory slot (index 5)
        player.inventory.accessories[5] =
            terraria_items::prelude::Item::new(terraria_core::prelude::ItemId(489), 1);

        // In Classic (difficulty 0): 6th slot inactive, melee damage stays at 1.17
        assert!((player.melee_damage_multiplier_with_difficulty(0) - 1.17).abs() < 1e-4);

        // In Expert (difficulty 1): 6th slot active, +15% melee damage from emblem (17% + 15% = 32%)
        assert!((player.melee_damage_multiplier_with_difficulty(1) - 1.32).abs() < 1e-4);
    }

    #[test]
    fn test_life_crystal_life_fruit_and_mana_crystal_progression() {
        let mut player = PlayerState::new("Ascended", WorldPos::ZERO);
        assert_eq!(player.max_hp, 100);
        // Life Fruit rejected below 400 HP
        assert!(!player.consume_life_fruit());

        // 15 Life Crystals: 100 -> 400
        for _ in 0..15 {
            assert!(player.consume_life_crystal());
        }
        assert_eq!(player.max_hp, 400);
        assert_eq!(player.hp, 400);
        assert!(!player.consume_life_crystal());

        // 20 Life Fruits: 400 -> 500
        for _ in 0..20 {
            assert!(player.consume_life_fruit());
        }
        assert_eq!(player.max_hp, 500);
        assert_eq!(player.hp, 500);
        assert!(!player.consume_life_fruit());

        // 9 Mana Crystals: 20 -> 200
        for _ in 0..9 {
            assert!(player.consume_mana_crystal());
        }
        assert_eq!(player.max_mana, 200);
        assert!(!player.consume_mana_crystal());
    }

    #[test]
    fn test_permanent_shimmer_upgrades_and_wing_featherfall_immunity() {
        let mut player = PlayerState::new("ShimmerHero", WorldPos::ZERO);
        for id in [5337, 5338, 5339, 5340, 5341, 5342, 5326, 5043] {
            assert!(player.consume_shimmer_upgrade(ItemId(id)));
            assert!(!player.consume_shimmer_upgrade(ItemId(id)));
        }
        assert!(!player.consume_shimmer_upgrade(ItemId(9999)));

        // Aegis Fruit grants +4 permanent defense
        assert_eq!(player.effective_defense(), 4);
        // Ambrosia speeds up mining by +5% (20 -> 19 ticks)
        assert_eq!(player.mining_use_time(20), 19);
        // Vital Crystal boosts life regen by +20%
        assert!((player.permanent_upgrades.life_regen_mult() - 1.2).abs() < 1e-6);

        // Permanent upgrades survive respawn
        player.reset_for_respawn(WorldPos::ZERO);
        assert!(player.permanent_upgrades.aegis_fruit);
        assert!(player.permanent_upgrades.vital_crystal);
        assert!(player.permanent_upgrades.torch_gods_favor);
        assert_eq!(player.effective_defense(), 4);

        // Wings grant automatic fall damage immunity
        player.inventory.accessories[0] = Item::new(ItemId(4978), 1); // Fledgling Wings
        player.fall_start_y = 0.0;
        player.body.position.0.y = 800.0; // 50 tile fall
        assert_eq!(player.check_fall_damage_with_context(0, 1), 0);

        // Featherfall buff grants fall damage immunity without wings
        player.inventory.accessories[0] = Item::EMPTY;
        player.apply_buff(crate::buffs::BuffKind::Featherfall, 3600);
        player.fall_start_y = 0.0;
        player.body.position.0.y = 800.0;
        assert_eq!(player.check_fall_damage_with_context(0, 1), 0);
    }

    #[test]
    fn armor_dye_slots_and_hair_customization_helpers() {
        let mut player = PlayerState::new("StylistTest", WorldPos::ZERO);
        assert_eq!(player.get_armor_dye(0), None);
        assert_eq!(player.get_armor_dye(1), None);
        assert_eq!(player.get_armor_dye(2), None);
        assert_eq!(player.get_armor_dye(3), None);
        assert_eq!(player.hair_style(), 0);
        assert_eq!(player.hair_color(), [215, 90, 55]);

        assert!(player.set_armor_dye(0, ItemId(1007))); // Red Dye
        assert!(player.set_armor_dye(1, ItemId(1012))); // Silver Dye
        assert!(player.set_armor_dye(2, ItemId(1055))); // Rainbow Dye
        assert!(!player.set_armor_dye(3, ItemId(1007)));
        assert_eq!(player.get_armor_dye(0), Some(ItemId(1007)));
        assert_eq!(player.get_armor_dye(1), Some(ItemId(1012)));
        assert_eq!(player.get_armor_dye(2), Some(ItemId(1055)));

        // Clearing dye slot
        assert!(player.set_armor_dye(1, ItemId(0)));
        assert_eq!(player.get_armor_dye(1), None);

        // Hair style & color
        player.set_hair_style(42);
        player.set_hair_color([30, 180, 255]);
        assert_eq!(player.hair_style(), 42);
        assert_eq!(player.hair_color(), [30, 180, 255]);

        // Surviving respawn
        player.reset_for_respawn(WorldPos::new(10.0, 20.0));
        assert_eq!(player.get_armor_dye(0), Some(ItemId(1007)));
        assert_eq!(player.hair_style(), 42);
        assert_eq!(player.hair_color(), [30, 180, 255]);
    }

    #[test]
    fn bed_sleep_spawn_override_and_wake_on_damage_or_respawn() {
        let mut player = PlayerState::new("Sleeper", WorldPos::new(100.0, 200.0));
        assert!(!player.is_sleeping);
        assert_eq!(player.sleep_bed_pos, None);
        assert_eq!(player.spawn_override, None);

        let bed_tile = TilePos::new(42, 120);
        player.body.velocity = Vec2::new(3.5, -1.2);
        player.enter_bed_sleep(bed_tile);
        assert!(player.is_sleeping);
        assert_eq!(player.sleep_bed_pos, Some(bed_tile));
        assert_eq!(player.body.velocity, Vec2::ZERO);

        player.set_bed_spawn(bed_tile);
        assert_eq!(player.spawn_override, Some(bed_tile));

        // Explicit wake clears sleep state but keeps bed spawn override
        player.wake_from_bed();
        assert!(!player.is_sleeping);
        assert_eq!(player.sleep_bed_pos, None);
        assert_eq!(player.spawn_override, Some(bed_tile));

        // Taking lethal damage / knockout wakes a sleeping player
        player.enter_bed_sleep(bed_tile);
        assert!(player.is_sleeping);
        player.receive_hit_with_difficulty(999, 0, 1);
        assert_eq!(player.hp, 0);
        assert!(!player.is_sleeping);
        assert_eq!(player.sleep_bed_pos, None);

        // Dead player cannot enter bed sleep
        player.enter_bed_sleep(bed_tile);
        assert!(!player.is_sleeping);

        // Respawn wakes player and preserves bed spawn override
        player.hp = 100;
        player.enter_bed_sleep(bed_tile);
        player.reset_for_respawn(WorldPos::new(672.0, 1920.0));
        assert!(!player.is_sleeping);
        assert_eq!(player.sleep_bed_pos, None);
        assert_eq!(player.spawn_override, Some(bed_tile));
    }

    #[test]
    fn item_use_animation_progresses_cleanly_from_zero_to_one() {
        let mut player = PlayerState::new("Warrior", WorldPos::ZERO);
        assert_eq!(player.use_anim_ticks, 0);
        assert_eq!(player.use_anim_max, 0);
        assert_eq!(player.active_use_style, 0);
        assert_eq!(player.active_use_item_id, 0);
        assert!((player.use_anim_progress() - 0.0).abs() < 1e-6);

        // Start a 20-tick broadsword swing (ItemId 4 Iron Broadsword, use_style 1 Swing)
        player.begin_item_use_animation(4, 1, 20);
        assert_eq!(player.use_anim_ticks, 20);
        assert_eq!(player.use_anim_max, 20);
        assert_eq!(player.active_use_style, 1);
        assert_eq!(player.active_use_item_id, 4);
        assert!((player.use_anim_progress() - 0.0).abs() < 1e-6);

        let mut prev_progress = player.use_anim_progress();
        for tick in 1..=20u16 {
            player.tick_item_use_animation();
            let progress = player.use_anim_progress();
            assert!(
                progress > prev_progress,
                "progress must increase monotonically at tick {tick}"
            );
            assert!((0.0..=1.0).contains(&progress));
            let expected = f32::from(tick) / 20.0;
            assert!((progress - expected).abs() < 1e-5);
            prev_progress = progress;
        }

        assert_eq!(player.use_anim_ticks, 0);
        assert_eq!(player.active_use_style, 0);
        assert_eq!(player.active_use_item_id, 0);
        assert!((player.use_anim_progress() - 1.0).abs() < 1e-6);

        // Respawn resets weapon animation state cleanly back to idle (0.0)
        player.begin_item_use_animation(96, 5, 16);
        player.reset_for_respawn(WorldPos::ZERO);
        assert_eq!(player.use_anim_ticks, 0);
        assert_eq!(player.use_anim_max, 0);
        assert_eq!(player.active_use_style, 0);
        assert_eq!(player.active_use_item_id, 0);
        assert!((player.use_anim_progress() - 0.0).abs() < 1e-6);
    }
}
