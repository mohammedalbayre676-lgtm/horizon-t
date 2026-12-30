//! Linked evil-biome enemies and boss encounters, independent of vector storage order.

use crate::{manager::EntityManager, npc::Npc};
use glam::Vec2;
use std::collections::HashMap;
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, TilePos, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub(crate) fn worm_combat_stats(kind: i32, mode: usize) -> (i32, i32) {
    match kind {
        13 => (if mode == 0 { 2 } else { 4 }, [22, 48, 73][mode]),
        14 => (if mode == 0 { 4 } else { 6 }, [13, 21, 31][mode]),
        _ => (if mode == 0 { 8 } else { 10 }, [11, 18, 26][mode]),
    }
}

fn clear_spit_path(world: &WorldMap, start: Vec2, end: Vec2) -> bool {
    let steps = ((end - start).length() / 8.0).ceil().max(1.0) as usize;
    (0..=steps).all(|step| {
        world
            .get_tile(WorldPos(start.lerp(end, step as f32 / steps as f32)).to_tile_pos())
            .is_some_and(|tile| !tile.is_solid())
    })
}

impl Npc {
    pub fn new_evil(id: EntityId, kind: NpcId, pos: WorldPos) -> Self {
        Self::new_evil_for_mode(id, kind, pos, 0)
    }

    pub fn new_ghost(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(316), pos, Vec2::new(24.0, 44.0));
        npc.name = "Ghost".into();
        npc.hp = 80;
        npc.max_hp = 80;
        npc.defense = 10;
        npc.damage = 30;
        npc.knockback_resist = 0.40;
        npc.body.gravity = 0.0;
        npc.no_tile_collide = true;
        npc
    }

    pub fn new_moss_zombie(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NpcId(631), pos, Vec2::new(18.0, 40.0));
        npc.name = "Moss Zombie".into();
        npc.hp = 65;
        npc.max_hp = 65;
        npc.defense = 8;
        npc.damage = 18;
        npc.knockback_resist = 0.55;
        npc
    }

    pub fn new_evil_for_mode(id: EntityId, kind: NpcId, pos: WorldPos, game_mode: u8) -> Self {
        Self::new_evil_for_world(id, kind, pos, game_mode, false)
    }

    pub fn new_evil_for_world(
        id: EntityId,
        kind: NpcId,
        pos: WorldPos,
        game_mode: u8,
        hard_mode: bool,
    ) -> Self {
        let (kind, variant) = match kind.0 {
            -11 | -12 => (NpcId::EATER_OF_SOULS, Some(kind)),
            -22 | -23 => (NpcId::CRIMERA, Some(kind)),
            _ => (kind, None),
        };
        let (name, hp, defense, damage, size, flying, boss) = match kind.0 {
            6 => (
                "Eater of Souls",
                40,
                8,
                22,
                Vec2::new(30.0, 30.0),
                true,
                false,
            ),
            7 => ("Devourer", 100, 2, 31, Vec2::splat(22.0), true, false),
            8 => ("Devourer", 100, 6, 16, Vec2::splat(22.0), true, false),
            9 => ("Devourer", 100, 10, 13, Vec2::splat(22.0), true, false),
            13 => ("Eater of Worlds", 150, 2, 22, Vec2::splat(38.0), true, true),
            14 => ("Eater of Worlds", 150, 4, 13, Vec2::splat(38.0), true, true),
            15 => ("Eater of Worlds", 150, 8, 11, Vec2::splat(38.0), true, true),
            23 => ("Meteor Head", 26, 6, 40, Vec2::splat(20.0), true, false),
            173 => ("Crimera", 40, 8, 22, Vec2::new(34.0, 32.0), true, false),
            181 => (
                "Face Monster",
                70,
                10,
                25,
                Vec2::new(26.0, 40.0),
                false,
                false,
            ),
            239 | 240 => (
                "Blood Crawler",
                60,
                8,
                30,
                Vec2::new(30.0, 24.0),
                false,
                false,
            ),
            266 => (
                "Brain of Cthulhu",
                1250,
                14,
                30,
                Vec2::new(120.0, 100.0),
                true,
                true,
            ),
            267 => ("Creeper", 100, 10, 20, Vec2::splat(24.0), true, false),
            666 => ("Vile Spit", 1, 0, 64, Vec2::splat(12.0), true, false),
            _ => panic!("Unsupported evil NPC {}", kind.0),
        };
        let mut npc = Self::new(id, kind, pos, size);
        npc.game_mode = game_mode;
        npc.hard_mode = hard_mode;
        npc.applied_difficulty_factor = match game_mode {
            1 => 2.0,
            2 => 3.0,
            _ => 1.0,
        };
        npc.name = name.into();
        npc.hp = hp;
        npc.max_hp = hp;
        npc.defense = defense;
        npc.damage = damage;
        let mode = if matches!(game_mode, 1 | 2) {
            game_mode as usize
        } else {
            0
        };
        match kind.0 {
            23 => {
                npc.hp = if hard_mode {
                    [26, 56, 84][mode]
                } else {
                    [26, 52, 78][mode]
                };
                npc.damage = if hard_mode {
                    [40, 72, 108][mode]
                } else {
                    [40, 80, 120][mode]
                };
            }
            13..=15 => {
                npc.hp = [150, 210, 268][mode];
                (npc.defense, npc.damage) = worm_combat_stats(kind.0, mode);
                if mode > 0 {
                    npc.body.size *= 1.2;
                }
            }
            266 => {
                npc.hp = [1250, 2125, 2709][mode];
                npc.damage = [30, 54, 81][mode];
            }
            267 => {
                npc.hp = [100, 170, 217][mode];
                npc.damage = [20, 36, 54][mode];
            }
            666 => {
                npc.damage = if mode == 2 { 96 } else { 64 };
            }
            6..=9 | 173 | 181 | 239 | 240 if mode > 0 => {
                npc.hp *= mode as i32 + 1;
                npc.damage *= mode as i32 + 1;
            }
            _ => {}
        }
        npc.max_hp = npc.hp;
        if matches!(kind.0, 13..=15) {
            npc.tint[3] = 0.0;
        }
        npc.boss = boss;
        npc.body.gravity = if flying { 0.0 } else { 0.4 };
        npc.no_tile_collide = matches!(kind.0, 7..=9 | 13..=15 | 23 | 266 | 267);
        npc.dont_take_damage = kind.0 == 266;
        npc.knockback_resist = if matches!(kind.0, 7..=9 | 13..=15 | 266) {
            1.0
        } else if kind.0 == 267 {
            [0.2, 0.28, 0.36][mode]
        } else if matches!(kind.0, 6 | 173) {
            [0.5, 0.55, 0.6][mode]
        } else if matches!(kind.0, 23 | 181) {
            [0.6, 0.64, 0.68][mode]
        } else if matches!(kind.0, 239 | 240) {
            [0.5, 0.55, 0.6][mode]
        } else {
            0.3
        };
        if let Some(variant) = variant {
            npc.apply_evil_size_variant(variant);
        }
        npc
    }

    pub(crate) fn update_evil_ai(&mut self, player: WorldPos, world: &WorldMap) -> bool {
        let previous_position = self.body.position;
        let to_player = player.0 + Vec2::new(10.0, 21.0) - self.body.center();
        self.direction = if to_player.x >= 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };
        if self.retreat_from_evil_biome(player) {
            return true;
        }
        match self.npc_type.0 {
            23 => {
                let desired = to_player.normalize_or_zero() * 1.4;
                self.body.velocity = self.body.velocity.lerp(desired, 0.025);
                self.frame_timer += 1;
                self.animation_frame = self.frame_timer / 8 % 2;
                self.rotation = self.body.velocity.y * 0.04;
            }
            6 | 173 => {
                let (orbit_speed, rush_speed, orbit_ticks, rush_ticks) =
                    self.evil_flyer_motion_profile();
                let mut bounced = false;
                if self.body.against_wall_left {
                    self.body.velocity.x = (-self.ai_state[2] * 0.75).max(1.8);
                    bounced = true;
                } else if self.body.against_wall_right {
                    self.body.velocity.x = (-self.ai_state[2] * 0.75).min(-1.8);
                    bounced = true;
                }
                if self.body.on_ground {
                    self.body.velocity.y = (-self.ai_state[3] * 0.75).min(-1.8);
                    bounced = true;
                } else if self.body.against_ceiling {
                    self.body.velocity.y = (-self.ai_state[3] * 0.75).max(1.8);
                    bounced = true;
                }

                self.ai_state[1] += 1.0;
                if self.ai_state[0] == 0.0 {
                    let phase = self.ai_state[1] * 0.045 + self.id.0 as f32 * 0.85;
                    let orbit_offset = Vec2::new(phase.cos() * 110.0, -75.0 + phase.sin() * 48.0);
                    let desired = (to_player + orbit_offset).normalize_or_zero() * orbit_speed;
                    if !bounced {
                        let accel = if self.remix_world { 0.055 } else { 0.04 };
                        self.body.velocity = self.body.velocity.lerp(desired, accel);
                    }
                    if self.ai_state[1] >= orbit_ticks && to_player.length_squared() > 16.0 {
                        self.ai_state[0] = 1.0;
                        self.ai_state[1] = 0.0;
                        self.body.velocity = to_player.normalize_or_zero() * rush_speed;
                    }
                } else {
                    if !bounced {
                        let desired = to_player.normalize_or_zero() * rush_speed;
                        self.body.velocity = self.body.velocity.lerp(desired, 0.03);
                    }
                    if self.ai_state[1] >= rush_ticks || bounced {
                        self.ai_state[0] = 0.0;
                        self.ai_state[1] = 0.0;
                    }
                }

                self.ai_state[2] = self.body.velocity.x;
                self.ai_state[3] = self.body.velocity.y;
                self.frame_timer += 1;
                let frame_step = if self.ai_state[0] >= 1.0 { 4 } else { 8 };
                self.animation_frame = (self.frame_timer / frame_step) % 4;
                self.rotation = if self.body.velocity.length_squared() > 0.01 {
                    self.body.velocity.y.atan2(self.body.velocity.x) + std::f32::consts::FRAC_PI_2
                } else {
                    0.0
                };
            }
            7 | 13 => {
                let min = self.body.position.to_tile_pos();
                let max = WorldPos(self.body.position.0 + self.body.size).to_tile_pos();
                let in_ground = (min.x..=max.x).any(|x| {
                    (min.y..=max.y).any(|y| {
                        world.get_tile(TilePos::new(x, y)).is_some_and(|t| {
                            t.is_solid()
                                || (t.is_active() && matches!(t.tile_id, 14 | 18 | 19 | 386))
                                || t.liquid_amount > 64
                        })
                    })
                });
                let expert = matches!(self.game_mode, 1 | 2);
                let speed = if self.boss {
                    if expert {
                        12.0
                    } else {
                        10.0
                    }
                } else {
                    4.5
                } + if self.boss && self.for_the_worthy {
                    4.0
                } else {
                    0.0
                };
                let desired = to_player.normalize_or_zero() * speed;
                if in_ground
                    || (self.boss && self.skyblock_flight)
                    || to_player.abs().max_element() > 1000.0
                {
                    let acceleration = if self.boss {
                        if expert {
                            0.15
                        } else {
                            0.07
                        }
                    } else {
                        0.12
                    } * if self.boss && self.for_the_worthy {
                        1.5
                    } else {
                        1.0
                    };
                    self.body.velocity +=
                        (desired - self.body.velocity).clamp_length_max(acceleration);
                } else {
                    // A nearby airborne head follows a ballistic arc; a player above
                    // it must not turn the ordinary worm into a flying enemy.
                    self.body.velocity.x += (desired.x - self.body.velocity.x) * 0.01;
                    self.body.velocity.y = (self.body.velocity.y + 0.11).min(speed);
                }
                self.rotation =
                    self.body.velocity.y.atan2(self.body.velocity.x) + std::f32::consts::FRAC_PI_2;
            }
            8 | 9 | 14 | 15 => {
                self.body.velocity = Vec2::ZERO;
                if let Some(leader) = self.leader_pos {
                    let diff = leader.0 - self.body.position.0;
                    let spacing = if self.boss {
                        if matches!(self.game_mode, 1 | 2) {
                            38.4
                        } else {
                            32.0
                        }
                    } else {
                        18.0
                    };
                    if diff.length_squared() > 0.01 {
                        let direction = diff.normalize();
                        self.body.position =
                            WorldPos(leader.0 - direction * spacing * self.visual_scale);
                        self.rotation =
                            direction.y.atan2(direction.x) + std::f32::consts::FRAC_PI_2;
                    }
                }
            }
            181 => {
                let speed = if self.remix_world { 3.75 } else { 1.5 };
                self.body.velocity.x =
                    self.body.velocity.x * 0.8 + to_player.x.signum() * speed * 0.2;
                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = -6.0;
                }
                self.frame_timer += 1;
                self.animation_frame = (self.frame_timer / 6) % 16;
            }
            239 | 240 => {
                let wall = world
                    .get_tile(self.body.position.to_tile_pos())
                    .is_some_and(|t| t.wall_id != 0);
                self.npc_type = if wall {
                    NpcId::BLOOD_CRAWLER_WALL
                } else {
                    NpcId::BLOOD_CRAWLER
                };
                self.no_tile_collide = wall;
                self.body.gravity = if wall { 0.0 } else { 0.4 };
                if wall {
                    self.body.velocity = to_player.normalize_or_zero() * 2.0;
                } else {
                    self.body.velocity.x = to_player.x.signum() * 1.6;
                    if self.body.on_ground
                        && (self.body.against_wall_left || self.body.against_wall_right)
                    {
                        self.body.velocity.y = -5.0;
                    }
                }
                self.frame_timer += 1;
                self.animation_frame = (self.frame_timer / 5) % if wall { 8 } else { 5 };
                self.rotation = if wall {
                    to_player.y.atan2(to_player.x)
                } else {
                    0.0
                };
            }
            266 => {
                self.ai_state[1] += 1.0;
                let phase_two = self.ai_state[0] == 1.0;
                let health = self.hp.max(0) as f32 / self.max_hp.max(1) as f32;
                let interval = if phase_two {
                    45.0 + health * 45.0
                } else {
                    150.0
                };
                if self.ai_state[1] >= interval {
                    let cycle = self.ai_state[2] as i32;
                    // Bounded candidate search: every tile of the boss hitbox must fit.
                    for attempt in 0..16 {
                        let angle = (cycle + attempt) as f32 * 2.399963;
                        let candidate =
                            player.0 + Vec2::new(angle.cos() * 240.0, angle.sin() * 140.0 - 80.0);
                        let p = WorldPos(candidate).to_tile_pos();
                        let end =
                            WorldPos(candidate + self.body.size - Vec2::splat(0.001)).to_tile_pos();
                        let clear = (p.x..=end.x).all(|x| {
                            (p.y..=end.y).all(|y| {
                                world
                                    .get_tile(TilePos::new(x, y))
                                    .is_some_and(|t| !t.is_solid())
                            })
                        });
                        if clear {
                            self.body.position = WorldPos(candidate);
                            break;
                        }
                    }
                    self.ai_state[1] = 0.0;
                    self.ai_state[2] += 1.0;
                }
                let desired =
                    if phase_two {
                        to_player.normalize_or_zero() * 4.5
                    } else {
                        (to_player + Vec2::new(0.0, -120.0))
                            .clamp_length_max(if self.for_the_worthy { 6.6 } else { 2.2 })
                    };
                self.body.velocity = self.body.velocity.lerp(desired, 0.04);
                self.frame_timer += 1;
                self.animation_frame = (self.frame_timer / 8) % 4;
                self.refresh_brain_mirages(player);
            }
            267 => {
                self.ai_state[1] += 1.0;
                if let Some(parent) = self.leader_pos {
                    let to_parent = parent.0 + Vec2::new(60.0, 50.0) - self.body.center();
                    if self.ai_state[3] <= 0.0 {
                        let roll = terraria_items::loot::mix_seed(
                            u64::from(self.id.0) ^ (self.ai_state[1] as u64).rotate_left(32),
                        );
                        self.ai_state[3] = (120.0 + (roll % 181) as f32)
                            / if self.for_the_worthy { 1.632993 } else { 1.0 };
                    }
                    self.ai_state[3] -= 1.0;
                    if self.ai_state[0] == 1.0 {
                        self.body.velocity += (to_player.normalize_or_zero() * 7.0
                            - self.body.velocity)
                            .clamp_length_max(if self.for_the_worthy {
                                0.48
                            } else if matches!(self.game_mode, 1 | 2) {
                                0.18
                            } else {
                                0.08
                            });
                        if self.ai_state[3] <= 0.0
                            || to_parent.length() > 700.0
                            || self.invulnerable_ticks > 0
                        {
                            self.ai_state[0] = 0.0;
                            self.ai_state[3] = 0.0;
                        }
                    } else {
                        // Inertial following keeps the swarm mobile instead of pinning
                        // each eye to a fixed point on a perfect ring.
                        let theta = self.ai_state[1] * 0.035 + self.ai_state[2];
                        let offset = Vec2::new(theta.cos() * 45.0, theta.sin() * 30.0);
                        self.body.velocity = self
                            .body
                            .velocity
                            .lerp((to_parent + offset).clamp_length_max(6.0), 0.055);
                        if self.ai_state[3] <= 0.0 && to_parent.length() < 180.0 {
                            self.ai_state[0] = 1.0;
                            self.ai_state[3] = 60.0;
                            self.body.velocity = to_player.normalize_or_zero() * 7.0;
                        }
                    }
                }
                self.animation_frame = 0;
            }
            666 => {
                self.dont_take_damage =
                    self.for_the_worthy && self.body.center().y < self.world_surface * 16.0;
                self.ai_state[1] += 1.0;
                if self.ai_state[1] > 600.0
                    || self.body.against_wall_left
                    || self.body.against_wall_right
                    || self.body.on_ground
                    || self.body.against_ceiling
                {
                    self.active = false;
                }
            }
            316 => {
                self.no_tile_collide = true;
                self.body.gravity = 0.0;
                self.frame_timer += 1;
                let desired = to_player.normalize_or_zero() * 2.6;
                self.body.velocity = self.body.velocity.lerp(desired, 0.06);
                self.body.velocity.y += (self.frame_timer as f32 * 0.08).sin() * 0.04;
                self.animation_frame = (self.frame_timer / 8) % 4;
                self.rotation = self.body.velocity.x * 0.04;
            }
            631 => {
                let speed = if self.remix_world { 1.7 } else { 1.4 };
                self.body.velocity.x =
                    self.body.velocity.x * 0.8 + to_player.x.signum() * speed * 0.2;
                if self.body.on_ground
                    && (self.body.against_wall_left || self.body.against_wall_right)
                {
                    self.body.velocity.y = -5.2;
                }
                self.frame_timer += 1;
                self.animation_frame = (self.frame_timer / 6) % 3;
            }
            _ => return false,
        }
        if (matches!(self.npc_type.0, 13 | 14) && matches!(self.game_mode, 1 | 2))
            || self.worthy_spitter
        {
            if self.worthy_spitter {
                self.spit_ticks = self.spit_ticks.saturating_add(1);
            } else {
                self.ai_state[1] += 1.0;
            }
            let roll = terraria_items::loot::mix_seed(
                (self.ai_state[1] as u64).wrapping_add(u64::from(self.id.0) * 997),
            );
            let allowed = self.npc_type.0 == 13
                || self.worthy_spitter
                || ((self.for_the_worthy || self.body.center().y < self.world_surface * 16.0)
                    && world
                        .get_tile(WorldPos(self.body.center()).to_tile_pos())
                        .is_some_and(|t| t.wall_id == 0));
            let chance = if self.npc_type.0 == 13 {
                90 + (300.0 * self.hp.max(0) as f32 / self.max_hp.max(1) as f32) as u64
            } else if self.for_the_worthy {
                450
            } else {
                900
            };
            if allowed
                && to_player.length() < 900.0
                && if self.worthy_spitter {
                    self.spit_ticks >= 60
                } else {
                    roll.is_multiple_of(chance)
                }
                && clear_spit_path(world, self.body.center(), player.0 + Vec2::new(10.0, 21.0))
            {
                self.pending_spawns.push((
                    NpcId(666),
                    WorldPos(self.body.center()),
                    to_player.normalize_or_zero() * if self.for_the_worthy { 5.0 } else { 3.5 },
                ));
                if self.worthy_spitter {
                    self.spit_ticks = 0;
                }
            }
        }
        if matches!(self.npc_type.0, 13..=15) {
            if self.body.velocity.length_squared() > 0.00001
                || self.body.position != previous_position
            {
                self.ai_state[3] = 1.0;
            }
            if self.ai_state[3] > 0.0 {
                self.tint[3] = (self.tint[3] + 0.05).min(1.0);
            }
        }
        true
    }

    pub(crate) fn evil_drops(&self, seed: u64) -> Option<Vec<Item>> {
        let seed =
            terraria_items::loot::mix_seed(seed ^ u64::from(self.id.0).wrapping_mul(0x9e37_79b9));
        let mut drops = match self.npc_type.0 {
            23 => {
                let factor = self.applied_difficulty_factor;
                let multiplier = if self.hard_mode {
                    if factor <= 1.0 {
                        1.0
                    } else if factor < 2.0 {
                        f64::from(factor)
                    } else if factor <= 3.0 {
                        2.0
                    } else {
                        f64::from(factor) - 1.0
                    }
                } else {
                    terraria_core::difficulty::enemy_coin_multiplier(factor)
                };
                let mut rewards =
                    terraria_items::loot::coins_from_copper((80.0 * multiplier) as i64);
                if seed.is_multiple_of(50) {
                    rewards.push(Item::new(ItemId::METEORITE, 1));
                }
                if terraria_items::loot::mix_seed(seed ^ 0x7365_615f_6172_7400).is_multiple_of(100)
                {
                    rewards.push(Item::new(ItemId(5486), 1));
                }
                rewards
            }
            13..=15 => {
                let mut drops = terraria_items::loot::coins_from_copper(
                    (800.0
                        * terraria_core::difficulty::enemy_coin_multiplier(
                            self.applied_difficulty_factor,
                        )) as i64,
                );
                let mode = if matches!(self.game_mode, 1 | 2) {
                    self.game_mode as usize
                } else {
                    0
                };
                if (seed % 100) < [50, 20, 10][mode] {
                    drops.push(Item::new(
                        ItemId::SHADOW_SCALE,
                        1 + ((seed >> 8) % 2) as i32,
                    ));
                }
                if ((seed >> 16) % 100) < [50, 50, 33][mode] {
                    let (min, count) = [(2, 4), (1, 3), (1, 2)][mode];
                    drops.push(Item::new(
                        ItemId::DEMONITE_ORE,
                        min + ((seed >> 24) % count) as i32,
                    ));
                }
                drops
            }
            266 if matches!(self.game_mode, 1 | 2) => vec![Item::new(
                ItemId::LESSER_HEALING_POTION,
                5 + ((seed >> 8) % 11) as i32,
            )],
            266 => {
                let mut drops = vec![
                    Item::new(ItemId::CRIMTANE_ORE, 40 + (seed % 51) as i32),
                    Item::new(ItemId::LESSER_HEALING_POTION, 5 + ((seed >> 8) % 11) as i32),
                ];
                drops.extend(terraria_items::loot::coins_from_copper(
                    (50_000.0
                        * terraria_core::difficulty::enemy_coin_multiplier(
                            self.applied_difficulty_factor,
                        )) as i64,
                ));
                drops
            }
            267 => {
                let mode = if matches!(self.game_mode, 1 | 2) {
                    self.game_mode as usize
                } else {
                    0
                };
                let mut drops = Vec::new();
                if if mode == 2 {
                    seed.is_multiple_of(2)
                } else {
                    !seed.is_multiple_of(3)
                } {
                    let (min, count) = [(2, 4), (1, 3), (1, 2)][mode];
                    drops.push(Item::new(
                        ItemId::TISSUE_SAMPLE,
                        min + ((seed >> 8) % count) as i32,
                    ));
                }
                if !(seed >> 16).is_multiple_of(3) {
                    let (min, count) = [(5, 8), (5, 3), (2, 3)][mode];
                    drops.push(Item::new(
                        ItemId::CRIMTANE_ORE,
                        min + ((seed >> 24) % count) as i32,
                    ));
                }
                if (seed >> 40).is_multiple_of(2) {
                    drops.push(Item::new(ItemId(58), 1));
                }
                drops
            }
            6 => {
                let mut drops = vec![Item::new(ItemId(71), self.evil_flyer_coins())];
                if seed.is_multiple_of(3) {
                    drops.push(Item::new(ItemId(68), 1));
                }
                // One shared 1/175 roll, followed by one of three pieces:
                // 1/525 per piece, with no possibility of two armor drops.
                if (seed >> 16).is_multiple_of(175) {
                    drops.push(Item::new(ItemId(956 + ((seed >> 40) % 3) as i32), 1));
                }
                drops
            }
            7..=9 => {
                let mut drops = vec![
                    Item::new(ItemId(69), 3 + ((seed >> 8) % 6) as i32),
                    Item::new(
                        ItemId(71),
                        (140.0 * f64::from(self.remix_stat_ratio()) / 10.0
                            * terraria_core::difficulty::enemy_coin_multiplier(
                                self.applied_difficulty_factor,
                            )) as i32,
                    ),
                ];
                if seed.is_multiple_of(3) {
                    drops.push(Item::new(ItemId(68), 1 + ((seed >> 16) % 2) as i32));
                }
                drops
            }
            173 | 181 | 239 | 240 => {
                let base = match self.npc_type.0 {
                    173 => 90,
                    181 => 200,
                    _ => 130,
                };
                let mut drops = vec![Item::new(
                    ItemId(71),
                    if self.npc_type.0 == 173 {
                        self.evil_flyer_coins()
                    } else {
                        (f64::from(base) * f64::from(self.remix_stat_ratio()) / 10.0
                            * terraria_core::difficulty::enemy_coin_multiplier(
                                self.applied_difficulty_factor,
                            )) as i32
                    },
                )];
                if seed.is_multiple_of(3) {
                    drops.push(Item::new(ItemId(1330), 1));
                }
                drops
            }
            666 => Vec::new(),
            316 => terraria_items::loot::coins_from_copper(
                (80.0
                    * terraria_core::difficulty::enemy_coin_multiplier(
                        self.applied_difficulty_factor,
                    )) as i64,
            ),
            631 => {
                let mut drops = terraria_items::loot::coins_from_copper(
                    (60.0
                        * terraria_core::difficulty::enemy_coin_multiplier(
                            self.applied_difficulty_factor,
                        )) as i64,
                );
                if seed.is_multiple_of(50) {
                    drops.push(Item::new(ItemId(216), 1));
                }
                drops
            }
            _ => return None,
        };
        if matches!(self.npc_type.0, 6..=9 | 173 | 181 | 239 | 240) {
            let spike_roll = terraria_items::loot::mix_seed(seed ^ 0x7465_6e74_6163_6c65);
            let pet_roll = terraria_items::loot::mix_seed(seed ^ 0x7069_676d_6561_7400);
            if spike_roll.is_multiple_of(if self.constant_world { 100 } else { 525 }) {
                drops.push(Item::new(ItemId::TENTACLE_SPIKE, 1));
            }
            if pet_roll.is_multiple_of(if self.constant_world { 500 } else { 1500 }) {
                drops.push(Item::new(ItemId::MONSTER_MEAT, 1));
            }
            if matches!(self.npc_type.0, 6 | 173)
                && terraria_items::loot::mix_seed(seed ^ 0x6275_7267_6572).is_multiple_of(100)
            {
                drops.push(Item::new(ItemId::BURGER, 1));
            }
        }
        Some(drops)
    }
}

impl EntityManager {
    /// A worm fragment must contain a head and tail. Isolated surviving pieces
    /// die before boss-defeat observation, so their last death still awards victory.
    pub fn resolve_evil_orphans(&mut self, _tick: u64) {
        let live: std::collections::HashSet<_> = self
            .npcs
            .iter()
            .filter(|n| n.active && n.hp > 0)
            .map(|n| n.id)
            .collect();
        for npc in &mut self.npcs {
            if npc.active
                && npc.hp > 0
                && matches!(npc.npc_type.0, 7..=9 | 13..=15)
                && !npc.predecessor.is_some_and(|id| live.contains(&id))
                && !npc.successor.is_some_and(|id| live.contains(&id))
            {
                npc.hp = 0;
                npc.active = false;
            }
        }
    }

    pub fn spawn_bullet(&mut self, pos: WorldPos, velocity: Vec2, damage: i32) -> EntityId {
        let id = self.next_entity_id();
        let mut p = crate::projectile::Projectile::new(
            id,
            terraria_core::prelude::ProjectileId(14),
            pos,
            velocity,
            damage,
        );
        p.body.gravity = 0.0;
        p.body.size = Vec2::splat(4.0);
        self.projectiles.push(p);
        id
    }
    pub fn status(&mut self, message: impl Into<String>) {
        self.status_messages.push((message.into(), 600));
        if self.status_messages.len() > 3 {
            self.status_messages.remove(0);
        }
    }

    pub fn spawn_explosive(&mut self, item: ItemId, pos: WorldPos, velocity: Vec2) -> EntityId {
        let id = self.next_entity_id();
        let (kind, radius, damage, fuse) = match item.0 {
            167 => (29, 7, 250, 300),
            168 => (30, 4, 60, 180),
            _ => (28, 4, 100, 180),
        };
        let mut projectile = crate::projectile::Projectile::new(
            id,
            terraria_core::prelude::ProjectileId(kind),
            pos,
            velocity,
            damage,
        );
        projectile.blast_radius_tiles = radius;
        projectile.destroys_tiles = item.0 != 168;
        projectile.lifetime_ticks = fuse;
        projectile.body.gravity = 0.2;
        self.projectiles.push(projectile);
        id
    }
    pub fn spawn_evil_enemy(&mut self, kind: NpcId, pos: WorldPos) -> EntityId {
        let id = self.next_entity_id();
        let mut npc = Npc::new_evil_for_world(id, kind, pos, self.game_mode, self.hard_mode);
        self.apply_worthy_spawn_rules(&mut npc);
        self.npcs.push(npc);
        id
    }

    pub fn spawn_eater_of_worlds(&mut self, pos: WorldPos) -> Vec<EntityId> {
        self.spawn_evil_worm(
            pos,
            true,
            if matches!(self.game_mode, 1 | 2) {
                72
            } else {
                67
            },
        )
    }

    pub fn spawn_devourer(&mut self, pos: WorldPos) -> Vec<EntityId> {
        let count = 10
            + (terraria_items::loot::mix_seed(self.spawn_seed ^ u64::from(self.next_entity_id().0))
                % 5) as usize;
        // Remix doubles body segments while retaining one head and one tail.
        let count = if self.remix_world {
            2 * (count - 2) + 2
        } else {
            count
        };
        let ids = self.spawn_evil_worm(pos, false, count);
        self.link_shared_life(&ids);
        ids
    }

    fn spawn_evil_worm(&mut self, pos: WorldPos, boss: bool, count: usize) -> Vec<EntityId> {
        let ids: Vec<_> = (0..count).map(|_| self.next_entity_id()).collect();
        let head = if boss { 13 } else { 7 };
        for (index, &id) in ids.iter().enumerate() {
            let kind = if index == 0 {
                head
            } else if index == count - 1 {
                head + 2
            } else {
                head + 1
            };
            let mut npc =
                Npc::new_evil_for_world(id, NpcId(kind), pos, self.game_mode, self.hard_mode);
            self.apply_worthy_spawn_rules(&mut npc);
            npc.predecessor = index.checked_sub(1).map(|i| ids[i]);
            npc.successor = ids.get(index + 1).copied();
            npc.encounter = Some(ids[0]);
            npc.encounter_max_hp = if boss {
                count as i32 * npc.max_hp
            } else {
                count as i32 * 100
            };
            self.npcs.push(npc);
        }
        ids
    }

    pub fn spawn_brain_of_cthulhu(&mut self, pos: WorldPos) -> EntityId {
        let id = self.spawn_evil_enemy(NpcId::BRAIN_OF_CTHULHU, pos);
        self.npcs.last_mut().unwrap().encounter = Some(id);
        let count = if self.for_the_worthy { 40 } else { 20 };
        for index in 0..count {
            let angle = index as f32 * std::f32::consts::TAU / count as f32;
            let cid = self.next_entity_id();
            let mut npc = Npc::new_evil_for_world(
                cid,
                NpcId::CREEPER,
                WorldPos(pos.0 + Vec2::new(60.0 + angle.cos() * 100.0, 50.0 + angle.sin() * 65.0)),
                self.game_mode,
                self.hard_mode,
            );
            npc.encounter = Some(id);
            self.apply_worthy_spawn_rules(&mut npc);
            npc.ai_state[2] = angle;
            self.npcs.push(npc);
        }
        id
    }

    /// Scales ordinary non-evil enemies (Forest, Underground, Dungeon, Graveyard)
    /// cleanly with world difficulty, Journey factor, For the Worthy, Remix, and Hardmode.
    pub(crate) fn scale_ordinary_enemy(&self, npc: &mut Npc) {
        let factor = self.difficulty_factor.unwrap_or(match self.game_mode {
            1 => 2.0,
            2 => 3.0,
            _ => 1.0,
        });
        npc.game_mode = self.game_mode;
        npc.constant_world = self.constant_world;
        npc.skyblock_flight = self.skyblock_flight;
        npc.world_surface = self.world_surface;
        npc.for_the_worthy = self.for_the_worthy;
        npc.remix_world = self.remix_world;
        npc.hard_mode = self.hard_mode;
        npc.applied_difficulty_factor = factor;

        if factor == 1.0 && !self.for_the_worthy && !self.remix_world {
            return;
        }
        let base_hp = npc.max_hp.max(1);
        let base_dmg = npc.damage.max(0);
        let mut new_hp =
            crate::evil_difficulty::scaled_stat(factor, base_hp, base_hp * 2, base_hp * 3, true)
                .max(1);
        let mut new_dmg = crate::evil_difficulty::scaled_stat(
            factor,
            base_dmg,
            base_dmg * 2,
            base_dmg * 3,
            false,
        );
        if self.for_the_worthy {
            new_hp = (new_hp * 4 / 3).max(1);
            new_dmg = new_dmg * 4 / 3;
        }
        npc.hp = new_hp;
        npc.max_hp = new_hp;
        npc.damage = new_dmg;
    }

    /// Repair live links before compaction, without healing segments or joining separate worms.
    pub(crate) fn sync_evil_links(&mut self) {
        let eater_alive = self
            .npcs
            .iter()
            .any(|n| n.active && n.hp > 0 && matches!(n.npc_type.0, 13..=15));
        let live: HashMap<_, _> = self
            .npcs
            .iter()
            .filter(|n| n.active && n.hp > 0)
            .map(|n| (n.id, (n.body.position, n.npc_type)))
            .collect();
        let creepers: Vec<_> = self
            .npcs
            .iter()
            .filter(|n| n.active && n.hp > 0 && n.npc_type == NpcId::CREEPER)
            .filter_map(|n| n.encounter)
            .collect();
        for n in &mut self.npcs {
            n.constant_world = self.constant_world;
            n.skyblock_flight = self.skyblock_flight;
            n.apply_worthy_rules(self.for_the_worthy);
            n.apply_remix_rules(self.remix_world);
            if self.hard_mode && !n.hard_mode {
                n.hard_mode = true;
                if n.npc_type.0 == 23 {
                    let factor = n.applied_difficulty_factor;
                    n.applied_difficulty_factor = 0.0;
                    n.apply_evil_difficulty_factor(factor);
                }
            }
            if let Some(factor) = self.difficulty_factor {
                n.apply_evil_difficulty_factor(factor);
            }
            n.set_worthy_eater_encounter(eater_alive);
            if !n.active || n.hp <= 0 {
                continue;
            }
            match n.npc_type.0 {
                10..=12 => {
                    n.leader_pos = n.predecessor.and_then(|id| live.get(&id).map(|v| v.0));
                }
                7..=9 | 13..=15 => {
                    let boss = n.boss;
                    let head = if boss { 13 } else { 7 };
                    if !n.predecessor.is_some_and(|id| live.contains_key(&id)) {
                        n.predecessor = None;
                    }
                    if !n.successor.is_some_and(|id| live.contains_key(&id)) {
                        n.successor = None;
                    }
                    let kind = if n.predecessor.is_none() {
                        head
                    } else if n.successor.is_none() {
                        head + 2
                    } else {
                        head + 1
                    };
                    if n.for_the_worthy && boss && n.npc_type.0 != kind {
                        let previous = if n.npc_type.0 == 13 { 1.35 } else { 1.4 };
                        let next = if kind == 13 { 1.35 } else { 1.4 };
                        let center = n.body.center();
                        n.visual_scale *= next / previous;
                        n.body.size *= next / previous;
                        n.body.position.0 = center - n.body.size * 0.5;
                    }
                    n.npc_type = NpcId(kind);
                    if boss {
                        let mode = if matches!(n.game_mode, 1 | 2) {
                            n.game_mode as usize
                        } else {
                            0
                        };
                        (n.defense, n.damage) = worm_combat_stats(kind, mode);
                        n.damage = crate::evil_difficulty::scaled_stat(
                            n.applied_difficulty_factor,
                            worm_combat_stats(kind, 0).1,
                            worm_combat_stats(kind, 1).1,
                            worm_combat_stats(kind, 2).1,
                            false,
                        );
                        if n.for_the_worthy {
                            n.defense += 2;
                        }
                    }
                    n.leader_pos = n.predecessor.and_then(|id| live.get(&id).map(|v| v.0));
                }
                266 => {
                    n.dont_take_damage = creepers.contains(&n.id);
                    if !n.dont_take_damage && n.ai_state[0] == 0.0 {
                        n.ai_state[0] = 1.0;
                        n.ai_state[1] = 0.0;
                        n.knockback_resist = match n.game_mode {
                            1 => 0.60,
                            2 => 0.65,
                            _ => 0.55,
                        };
                        self.pending_roars.push(WorldPos(n.body.center()));
                    }
                }
                267 => {
                    n.leader_pos = n.encounter.and_then(|id| {
                        live.get(&id)
                            .filter(|v| v.1 == NpcId::BRAIN_OF_CTHULHU)
                            .map(|v| v.0)
                    });
                    if n.leader_pos.is_none() {
                        n.active = false;
                    }
                }
                _ => {}
            }
        }
    }

    /// A snapshot for the existing HUD, aggregating every surviving Eater split.
    pub fn boss_hud_snapshot(&self) -> Option<Npc> {
        let mut boss = self
            .npcs
            .iter()
            .find(|n| n.boss && n.active && n.hp > 0)?
            .clone();
        if matches!(boss.npc_type.0, 13..=15) {
            boss.hp = self
                .npcs
                .iter()
                .filter(|n| n.active && n.encounter == boss.encounter)
                .map(|n| n.hp.max(0))
                .sum();
            boss.max_hp = boss.encounter_max_hp;
            boss.npc_type = NpcId::EATER_OF_WORLDS_HEAD;
        }
        Some(boss)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_items::prelude::Inventory;
    use terraria_world::prelude::TileRegistry;

    #[test]
    fn eaters_drop_one_ancient_shadow_piece_with_independent_material_rolls() {
        let npc = Npc::new_evil(EntityId(17), NpcId::EATER_OF_SOULS, WorldPos::ZERO);
        let mut counts = [0; 3];
        let mut with_material = 0;
        for seed in 0..100_000 {
            let drops = npc.generate_drops(seed);
            let pieces: Vec<_> = drops
                .iter()
                .filter(|i| (956..=958).contains(&i.id.0))
                .collect();
            assert!(pieces.len() <= 1);
            if let Some(piece) = pieces.first() {
                counts[(piece.id.0 - 956) as usize] += 1;
                assert_eq!(piece.stack, 1);
                with_material += usize::from(drops.iter().any(|i| i.id == ItemId(68)));
            }
        }
        assert!(
            counts.iter().all(|count| (140..=250).contains(count)),
            "{counts:?}"
        );
        assert!((120..=260).contains(&with_material));
        for kind in [7, 173, 181, 239, 240] {
            let other = Npc::new_evil(EntityId(17), NpcId(kind), WorldPos::ZERO);
            assert!((0..2000).all(|seed| other
                .generate_drops(seed)
                .iter()
                .all(|i| !(956..=958).contains(&i.id.0))));
        }
    }

    #[test]
    fn rare_evil_rewards_use_independent_species_and_constant_seed_rates() {
        for constant in [false, true] {
            for kind in [6, 7, 173, 181, 239, 240] {
                let mut npc = Npc::new_evil(EntityId(29), NpcId(kind), WorldPos::ZERO);
                npc.constant_world = constant;
                let mut counts = [0; 3];
                for seed in 0..60_000 {
                    for item in npc.generate_drops(seed) {
                        match item.id {
                            ItemId::BURGER => counts[0] += 1,
                            ItemId::TENTACLE_SPIKE => counts[1] += 1,
                            ItemId::MONSTER_MEAT => counts[2] += 1,
                            _ => {}
                        }
                    }
                }
                if matches!(kind, 6 | 173) {
                    assert!((500..=700).contains(&counts[0]), "{counts:?}");
                } else {
                    assert_eq!(counts[0], 0);
                }
                assert!(
                    (if constant { 500..=700 } else { 75..=160 }).contains(&counts[1]),
                    "{counts:?}"
                );
                assert!(
                    (if constant { 85..=160 } else { 20..=65 }).contains(&counts[2]),
                    "{counts:?}"
                );
            }
        }
        let mut manager = EntityManager::new();
        manager.constant_world = true;
        manager.spawn_devourer(WorldPos::new(800.0, 800.0));
        assert!(manager.npcs.iter().all(|n| n.constant_world));
    }

    #[test]
    fn blood_crawler_both_forms_have_their_difficulty_stats_and_knockback_resistance() {
        for mode in 0..=2 {
            for kind in [239, 240] {
                let n = Npc::new_evil_for_mode(EntityId(1), NpcId(kind), WorldPos::ZERO, mode);
                assert_eq!(
                    (n.hp, n.defense, n.damage),
                    (60 * (i32::from(mode) + 1), 8, 30 * (i32::from(mode) + 1))
                );
                assert_eq!(n.knockback_resist, [0.5, 0.55, 0.6][mode as usize]);
            }
        }
    }

    #[test]
    fn evil_material_and_creeper_heart_drops_have_independent_chances() {
        for kind in [6, 173, 181, 239, 240] {
            let npc = Npc::new_evil(EntityId(17), NpcId(kind), WorldPos::ZERO);
            let item = ItemId(if kind == 6 { 68 } else { 1330 });
            let drops = (0..6000)
                .filter(|seed| npc.generate_drops(*seed).iter().any(|i| i.id == item))
                .count();
            assert!(
                (1800..=2200).contains(&drops),
                "Material drops must be near one third rather than guaranteed"
            );
        }
        let eye = Npc::new_evil(EntityId(23), NpcId::CREEPER, WorldPos::ZERO);
        let hearts = (0..6000)
            .filter(|seed| eye.generate_drops(*seed).iter().any(|i| i.id == ItemId(58)))
            .count();
        assert!((2700..=3300).contains(&hearts));
    }

    #[test]
    fn worm_launches_from_hitbox_tiles_platforms_and_liquid_then_falls_in_air() {
        let player = WorldPos::new(800.0, 500.0);
        for (tile_id, liquid) in [(1, 0), (19, 0), (0, 255)] {
            let world = WorldMap::new(128, 128);
            let mut tile = terraria_world::tile::Tile::EMPTY;
            tile.set_active(liquid == 0);
            tile.tile_id = tile_id;
            tile.liquid_amount = liquid;
            tile.liquid_type = 1;
            // Hitbox edge is inside terrain while its center is in air.
            world.set_tile(TilePos::new(50, 50), tile);
            let mut head = Npc::new_evil(EntityId(1), NpcId(13), WorldPos::new(800.0, 800.0));
            head.update_evil_ai(player, &world);
            assert!(head.body.velocity.y < 0.0);
        }
        let world = WorldMap::new(128, 128);
        let mut head = Npc::new_evil(EntityId(1), NpcId(13), WorldPos::new(800.0, 800.0));
        head.body.velocity.y = -10.0;
        for _ in 0..10 {
            head.update_evil_ai(player, &world);
        }
        assert!(
            (head.body.velocity.y + 8.9).abs() < 0.001,
            "Nearby air movement must lose upward speed even with a target above"
        );
        let mut tile = terraria_world::tile::Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        world.set_tile(TilePos::new(50, 50), tile);
        for (mode, speed) in [(0, 10.0), (1, 12.0), (2, 12.0)] {
            let mut head =
                Npc::new_evil_for_mode(EntityId(1), NpcId(13), WorldPos::new(800.0, 800.0), mode);
            for _ in 0..500 {
                head.update_evil_ai(WorldPos::new(1200.0, 800.0), &world);
            }
            assert!((head.body.velocity.length() - speed).abs() < 0.001);
        }
    }

    #[test]
    fn vile_spit_obeys_line_of_sight_depth_segment_kind_and_head_health() {
        fn spits(kind: i32, surface: f32, hp: Option<i32>, obstruction: bool, wall: bool) -> usize {
            let world = WorldMap::new(128, 128);
            let mut npc =
                Npc::new_evil_for_mode(EntityId(3), NpcId(kind), WorldPos::new(800.0, 800.0), 1);
            npc.world_surface = surface;
            if let Some(hp) = hp {
                npc.hp = hp;
            }
            if obstruction {
                for y in 40..70 {
                    let mut tile = terraria_world::tile::Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 1;
                    world.set_tile(TilePos::new(55, y), tile);
                }
            }
            if wall {
                let mut tile = terraria_world::tile::Tile::EMPTY;
                tile.wall_id = 1;
                world.set_tile(WorldPos(npc.body.center()).to_tile_pos(), tile);
            }
            for _ in 0..10000 {
                npc.update_evil_ai(WorldPos::new(950.0, 800.0), &world);
            }
            assert!(npc
                .pending_spawns
                .iter()
                .all(|s| (s.2.length() - 3.5).abs() < 0.001));
            npc.pending_spawns.len()
        }
        let healthy = spits(13, 40.0, None, false, true);
        assert!(
            healthy > 0,
            "A head can shoot underground, including in front of background walls"
        );
        assert!(spits(13, 40.0, Some(1), false, true) > healthy * 2);
        assert_eq!(spits(13, 80.0, None, true, false), 0);
        assert!(spits(14, 80.0, None, false, false) > 0);
        assert_eq!(spits(14, 40.0, None, false, false), 0);
        assert_eq!(spits(14, 80.0, None, false, true), 0);
        assert_eq!(spits(15, 80.0, None, false, false), 0);
    }

    #[test]
    fn eater_uncoils_from_spawn_and_creepers_attack_independently_then_return_on_hit() {
        let mut manager = EntityManager::new();
        let pos = WorldPos::new(800.0, 800.0);
        manager.spawn_eater_of_worlds(pos);
        assert!(manager
            .npcs
            .iter()
            .all(|n| n.body.position == pos && n.tint[3] == 0.0));
        for _ in 0..120 {
            update(&mut manager);
        }
        assert!(manager
            .npcs
            .iter()
            .any(|n| n.body.position != pos && n.tint[3] > 0.0));
        manager.npcs.clear();
        manager.spawn_brain_of_cthulhu(pos);
        let world = WorldMap::new(128, 128);
        let mut independent = false;
        for _ in 0..320 {
            let mut charging = 0;
            for eye in manager.npcs.iter_mut().skip(1) {
                eye.leader_pos = Some(pos);
                eye.update_evil_ai(WorldPos::new(900.0, 800.0), &world);
                charging += usize::from(eye.ai_state[0] == 1.0);
            }
            independent |= (1..20).contains(&charging);
        }
        assert!(independent);
        let eye = &mut manager.npcs[1];
        eye.ai_state[0] = 1.0;
        eye.ai_state[3] = 30.0;
        eye.invulnerable_ticks = 10;
        eye.update_evil_ai(WorldPos::new(900.0, 800.0), &world);
        assert_eq!(eye.ai_state[0], 0.0);
    }

    fn update(manager: &mut EntityManager) {
        manager.update(
            &WorldMap::new(128, 128),
            &TileRegistry::new(),
            WorldPos::new(800.0, 800.0),
            &mut Inventory::new(),
            9999,
        );
    }

    #[test]
    fn eater_splits_by_links_after_storage_reordering_without_healing() {
        let mut manager = EntityManager::new();
        let ids = manager.spawn_eater_of_worlds(WorldPos::new(1000.0, 1200.0));
        let other = manager.spawn_eater_of_worlds(WorldPos::new(1500.0, 1200.0));
        assert_eq!(ids.len(), 67);
        let total = manager.boss_hud_snapshot().unwrap().max_hp;
        let victim = manager.npcs.iter_mut().find(|n| n.id == ids[24]).unwrap();
        assert!(victim.take_damage(1000, Vec2::ZERO));
        manager.npcs.reverse();
        update(&mut manager);
        let chain: Vec<_> = manager
            .npcs
            .iter()
            .filter(|n| n.encounter == Some(ids[0]))
            .collect();
        assert_eq!(chain.len(), 66);
        assert_eq!(chain.iter().filter(|n| n.npc_type.0 == 13).count(), 2);
        assert_eq!(chain.iter().filter(|n| n.npc_type.0 == 15).count(), 2);
        let front = chain.iter().find(|n| n.id == ids[23]).unwrap();
        let back = chain.iter().find(|n| n.id == ids[25]).unwrap();
        assert!(front.successor.is_none());
        assert!(back.predecessor.is_none());
        assert_eq!(back.hp, 150);
        assert_eq!(
            manager
                .npcs
                .iter()
                .filter(|n| n.encounter == Some(other[0]) && n.npc_type.0 == 13)
                .count(),
            1
        );
        // A surviving split keeps the initial encounter denominator.
        manager.npcs.retain(|n| n.encounter != Some(other[0]));
        let hud = manager.boss_hud_snapshot().unwrap();
        assert_eq!(hud.max_hp, total);
        assert_eq!(hud.hp, total - 150);
        let body = manager.npcs.iter().find(|n| n.id == ids[22]).unwrap();
        assert!(body.leader_pos.is_some());
        assert!(body.body.position.0.is_finite());
    }

    #[test]
    fn eater_promotes_two_piece_fragments_then_removes_isolated_survivor() {
        let mut manager = EntityManager::new();
        let ids = manager.spawn_eater_of_worlds(WorldPos::new(1000.0, 1000.0));
        for npc in &mut manager.npcs {
            if npc.id != ids[20] && npc.id != ids[21] {
                npc.take_damage(10000, Vec2::ZERO);
            }
        }
        update(&mut manager);
        assert_eq!(manager.npcs.len(), 2);
        let last = manager.npcs.iter().find(|n| n.id == ids[20]).unwrap();
        assert_eq!(last.npc_type, NpcId::EATER_OF_WORLDS_HEAD);
        assert!(last.predecessor.is_none());
        assert_eq!(last.successor, Some(ids[21]));
        assert_eq!(last.hp, 150);
        assert!((0..100).any(|seed| last
            .generate_drops(seed)
            .iter()
            .any(|d| d.id == ItemId::SHADOW_SCALE)));
        manager
            .npcs
            .iter_mut()
            .find(|n| n.id == ids[21])
            .unwrap()
            .take_damage(10000, Vec2::ZERO);
        update(&mut manager);
        assert!(manager.npcs.is_empty());
    }

    #[test]
    fn brain_shield_requires_last_creeper_then_teleports_and_mirrors() {
        let mut manager = EntityManager::new();
        manager.game_mode = 1;
        let id = manager.spawn_brain_of_cthulhu(WorldPos::new(900.0, 600.0));
        assert_eq!(
            manager
                .npcs
                .iter()
                .filter(|n| n.npc_type == NpcId::CREEPER)
                .count(),
            20
        );
        assert!(!manager.npcs[0].take_damage(500, Vec2::ZERO));
        assert_eq!(manager.npcs[0].hp, 2125);
        for npc in manager.npcs.iter_mut().skip(2) {
            npc.take_damage(1000, Vec2::ZERO);
        }
        update(&mut manager);
        assert!(
            manager
                .npcs
                .iter()
                .find(|n| n.id == id)
                .unwrap()
                .dont_take_damage
        );
        manager
            .npcs
            .iter_mut()
            .find(|n| n.npc_type == NpcId::CREEPER)
            .unwrap()
            .take_damage(1000, Vec2::ZERO);
        update(&mut manager);
        let brain = manager.npcs.iter_mut().find(|n| n.id == id).unwrap();
        assert!(!brain.dont_take_damage);
        assert_eq!(brain.ai_state[0], 1.0);
        assert_eq!(brain.mirage_positions.len(), 3);
        let before = brain.body.position;
        brain.ai_state[1] = 89.0;
        update(&mut manager);
        let brain = &manager.npcs[0];
        assert!(brain.body.position.0.distance(before.0) > 50.0);
        assert!(brain.body.position.x() >= 0.0 && brain.body.position.y() >= 0.0);
        assert!(brain
            .generate_drops(5)
            .iter()
            .any(|d| d.id == ItemId::LESSER_HEALING_POTION));
    }

    #[test]
    fn devourer_and_creepers_use_encounter_identity() {
        let mut manager = EntityManager::new();
        let worm = manager.spawn_devourer(WorldPos::new(900.0, 900.0));
        let brain = manager.spawn_brain_of_cthulhu(WorldPos::new(900.0, 600.0));
        manager
            .npcs
            .iter_mut()
            .find(|n| n.id == brain)
            .unwrap()
            .active = false;
        update(&mut manager);
        assert!(!manager.npcs.iter().any(|n| n.npc_type == NpcId::CREEPER));
        assert_eq!(
            manager
                .npcs
                .iter()
                .filter(|n| n.encounter == Some(worm[0]))
                .count(),
            worm.len()
        );
    }

    #[test]
    fn difficulty_changes_all_segments_and_classic_brain_has_no_mirages() {
        for (mode, count, hp, head_damage, brain_hp, creeper_hp) in [
            (0, 67, 150, 22, 1250, 100),
            (1, 72, 210, 48, 2125, 170),
            (2, 72, 268, 73, 2709, 217),
            (3, 67, 150, 22, 1250, 100),
        ] {
            let mut manager = EntityManager::new();
            manager.game_mode = mode;
            manager.spawn_eater_of_worlds(WorldPos::new(1000.0, 1000.0));
            assert_eq!(manager.npcs.len(), count);
            assert!(manager.npcs.iter().all(|n| n.hp == hp));
            assert_eq!(manager.npcs[0].damage, head_damage);
            assert_eq!(
                manager.boss_hud_snapshot().unwrap().max_hp,
                hp * count as i32
            );
            manager.npcs.clear();
            let brain = manager.spawn_brain_of_cthulhu(WorldPos::new(900.0, 600.0));
            assert_eq!(manager.npcs[0].hp, brain_hp);
            assert!(manager.npcs.iter().skip(1).all(|n| n.hp == creeper_hp));
            for n in manager.npcs.iter_mut().skip(1) {
                n.take_damage(10000, Vec2::ZERO);
            }
            update(&mut manager);
            let npc = manager.npcs.iter().find(|n| n.id == brain).unwrap();
            assert!(!npc.dont_take_damage);
            assert_eq!(
                npc.mirage_positions.len(),
                if matches!(mode, 1 | 2) { 3 } else { 0 }
            );
        }
    }

    #[test]
    fn natural_spawning_supports_unregistered_grass_and_evil_pools_above_ground() {
        for (tile, expected) in [
            (2, &[1][..]),
            (25, &[6, 7][..]),
            (203, &[173, 181, 239][..]),
        ] {
            let world = WorldMap::new(160, 100);
            for x in 0..160 {
                for y in 50..100 {
                    let mut t = terraria_world::tile::Tile::EMPTY;
                    t.set_active(true);
                    t.tile_id = tile;
                    world.set_tile(TilePos::new(x, y), t);
                }
            }
            let mut seen = std::collections::HashSet::new();
            let mut sequences = Vec::new();
            for seed in [17, 17, 29] {
                let mut sequence = Vec::new();
                for cycle in 1..=60 {
                    let mut manager = EntityManager::new();
                    manager.spawn_seed = seed;
                    let player = WorldPos::new(80.0 * 16.0, 40.0 * 16.0);
                    let context = crate::spawn_schedule::SpawnContext {
                        biome: terraria_world::biome::detect_biome(
                            &world,
                            player.to_tile_pos(),
                            80.0,
                            90.0,
                        ),
                        meteorite: false,
                        surface_layer: 80,
                        is_daytime: true,
                        recently_active: true,
                        shadow_candle: false,
                    };
                    for tick in (cycle - 1) * 2048 + 1..=cycle * 2048 {
                        manager.check_spawns_with_context(
                            &world,
                            &TileRegistry::new(),
                            player,
                            tick,
                            context,
                        );
                        if !manager.npcs.is_empty() {
                            break;
                        }
                    }
                    let npc = manager
                        .npcs
                        .first()
                        .expect("A valid surface must permit spawning");
                    assert!(expected.contains(&npc.npc_type.0));
                    assert!(npc.body.aabb().max.y <= 50.0 * 16.0);
                    seen.insert(npc.npc_type.0);
                    sequence.push((npc.npc_type.0, npc.body.position));
                }
                sequences.push(sequence);
            }
            assert_eq!(sequences[0], sequences[1]);
            assert_ne!(sequences[0], sequences[2]);
            assert!(expected.iter().all(|kind| seen.contains(kind)));
        }
    }

    #[test]
    fn ai_style_5_flyers_circle_rush_and_bounce_off_tiles_while_blood_crawlers_keep_wall_climb() {
        let world = WorldMap::new(100, 100);
        let mut wall_tile = terraria_world::tile::Tile::EMPTY;
        wall_tile.set_active(true);
        wall_tile.tile_id = 1;
        for y in 0..100 {
            world.set_tile(TilePos::new(26, y), wall_tile);
        }

        for kind in [6, 173] {
            let mut npc = Npc::new_evil(EntityId(1), NpcId(kind), WorldPos::new(400.0, 400.0));
            let target = WorldPos::new(800.0, 400.0);
            for _ in 0..149 {
                npc.update_evil_ai(target, &world);
                assert_eq!(npc.ai_state[0], 0.0);
            }
            npc.update_evil_ai(target, &world);
            assert_eq!(
                npc.ai_state[0], 1.0,
                "Flyer {kind} must rush after circling"
            );
            assert!(npc.body.velocity.length() > 5.0);

            // Simulate solid tile collision on the right side and verify bounce rebounds left.
            npc.body.against_wall_right = true;
            npc.body.velocity.x = 0.0;
            npc.update_evil_ai(target, &world);
            assert!(
                npc.body.velocity.x <= -1.8,
                "Flyer {kind} must bounce off solid wall"
            );
        }

        // Blood Crawler wall-climb preserved.
        let mut crawler = Npc::new_evil(
            EntityId(2),
            NpcId::BLOOD_CRAWLER,
            WorldPos::new(500.0, 500.0),
        );
        crawler.update_evil_ai(WorldPos::new(600.0, 400.0), &world);
        assert_eq!(crawler.npc_type, NpcId::BLOOD_CRAWLER);
        assert!(!crawler.no_tile_collide);

        let mut bg_tile = terraria_world::tile::Tile::EMPTY;
        bg_tile.wall_id = 83;
        world.set_tile(crawler.body.position.to_tile_pos(), bg_tile);
        crawler.update_evil_ai(WorldPos::new(600.0, 400.0), &world);
        assert_eq!(crawler.npc_type, NpcId::BLOOD_CRAWLER_WALL);
        assert!(crawler.no_tile_collide);
        assert_eq!(crawler.body.gravity, 0.0);
    }

    #[test]
    fn ghost_and_moss_zombie_ai_drops_and_worthy_hardmode_flags_work() {
        let world = WorldMap::new(100, 100);
        let mut ghost = Npc::new_ghost(EntityId(1), WorldPos::new(200.0, 200.0));
        assert!(ghost.no_tile_collide);
        ghost.update_evil_ai(WorldPos::new(500.0, 200.0), &world);
        assert!(ghost.body.velocity.x > 0.0);
        assert!(!ghost.generate_drops(1).is_empty());

        let mut moss = Npc::new_moss_zombie(EntityId(2), WorldPos::new(200.0, 200.0));
        moss.body.on_ground = true;
        moss.body.against_wall_right = true;
        moss.update_evil_ai(WorldPos::new(500.0, 200.0), &world);
        assert!(moss.body.velocity.x > 0.0 && moss.body.velocity.y < 0.0);
        let shackle_hits = (0..1000_u64)
            .filter(|s| moss.generate_drops(*s).iter().any(|i| i.id.0 == 216))
            .count();
        assert!((5..=40).contains(&shackle_hits));

        let mut manager = EntityManager::new();
        manager.for_the_worthy = true;
        manager.hard_mode = true;
        let _ = manager.spawn_devourer(WorldPos::new(400.0, 400.0));
        assert!(manager.npcs.iter().all(|n| n.for_the_worthy && n.hard_mode));
    }

    #[test]
    fn brain_of_cthulhu_phase_two_transition_queues_single_roar() {
        let mut manager = EntityManager::new();
        let brain_id = manager.spawn_brain_of_cthulhu(WorldPos::new(500.0, 500.0));
        manager.sync_evil_links();
        assert!(manager.pending_roars.is_empty());

        for npc in &mut manager.npcs {
            if npc.npc_type == NpcId::CREEPER {
                npc.take_damage(10_000, Vec2::ZERO);
            }
        }
        manager.sync_evil_links();
        assert_eq!(manager.pending_roars.len(), 1);
        let brain = manager.npcs.iter().find(|n| n.id == brain_id).unwrap();
        assert_eq!(brain.ai_state[0], 1.0);
        assert!(!brain.dont_take_damage);

        // Subsequent sync ticks must not re-queue the Phase 2 roar.
        manager.pending_roars.clear();
        manager.sync_evil_links();
        assert!(manager.pending_roars.is_empty());
    }
}
