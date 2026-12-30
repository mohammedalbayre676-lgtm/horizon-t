//! Blood Moon nighttime event enemies, aquatic fishing spawns, and door-bashing mechanics.
//!
//! Replicates Terraria 1.4.5.0 behaviors for Blood Zombie, Drippler, The Groom,
//! The Bride, Corrupt Bunny, Vicious Bunny, Corrupt Goldfish, Vicious Goldfish,
//! Zombie Merman, and Wandering Eye Fish.

use crate::npc::Npc;
use glam::Vec2;
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, WorldPos};
use terraria_items::prelude::Item;
use terraria_world::prelude::WorldMap;

pub const NPC_BLOOD_ZOMBIE: NpcId = NpcId(489);
pub const NPC_DRIPPLER: NpcId = NpcId(490);
pub const NPC_THE_GROOM: NpcId = NpcId(53);
pub const NPC_THE_BRIDE: NpcId = NpcId(536);
pub const NPC_CORRUPT_BUNNY: NpcId = NpcId(47);
pub const NPC_VICIOUS_BUNNY: NpcId = NpcId(464);
pub const NPC_CORRUPT_GOLDFISH: NpcId = NpcId(57);
pub const NPC_VICIOUS_GOLDFISH: NpcId = NpcId(465);
pub const NPC_ZOMBIE_MERMAN: NpcId = NpcId(586);
pub const NPC_WANDERING_EYE_FISH: NpcId = NpcId(587);

pub const ITEM_SHARK_TOOTH_NECKLACE: ItemId = ItemId(3212);
pub const ITEM_MONEY_TROUGH: ItemId = ItemId(3213);
pub const ITEM_TOP_HAT: ItemId = ItemId(253);
pub const ITEM_BLOODY_TEAR: ItemId = ItemId(4271);
pub const ITEM_WEDDING_DRESS: ItemId = ItemId(1777);
pub const ITEM_WEDDING_VEIL: ItemId = ItemId(1778);
pub const ITEM_BUNNY_HOOD: ItemId = ItemId(251);
pub const ITEM_BLOOD_RAIN_BOW: ItemId = ItemId(4270);
pub const ITEM_CHUM_BUCKET: ItemId = ItemId(4608);
pub const ITEM_VAMPIRE_FROG_STAFF: ItemId = ItemId(4269);

impl Npc {
    /// Spawns a Blood Zombie (NPC ID 489): HP 75, Def 8, Dmg 20, KB Resist 55%, door-basher.
    pub fn new_blood_zombie(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_BLOOD_ZOMBIE, pos, Vec2::new(18.0, 40.0));
        npc.name = "Blood Zombie".to_string();
        npc.hp = 75;
        npc.max_hp = 75;
        npc.defense = 8;
        npc.damage = 20;
        npc.knockback_resist = 0.55;
        npc.tint = [0.90, 0.15, 0.15, 1.0];
        npc
    }

    /// Spawns a Drippler (NPC ID 490): HP 50, Def 6, Dmg 14, KB Resist 30%, flying eye.
    pub fn new_drippler(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_DRIPPLER, pos, Vec2::new(24.0, 32.0));
        npc.name = "Drippler".to_string();
        npc.hp = 50;
        npc.max_hp = 50;
        npc.defense = 6;
        npc.damage = 14;
        npc.knockback_resist = 0.30;
        npc.body.gravity = 0.0;
        npc.tint = [0.95, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns The Groom (NPC ID 53): Rare Blood Moon zombie, HP 200, Def 8, Dmg 30.
    pub fn new_the_groom(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_THE_GROOM, pos, Vec2::new(18.0, 40.0));
        npc.name = "The Groom".to_string();
        npc.hp = 200;
        npc.max_hp = 200;
        npc.defense = 8;
        npc.damage = 30;
        npc.knockback_resist = 0.40;
        npc
    }

    /// Spawns The Bride (NPC ID 536): Rare Blood Moon zombie, HP 120, Def 4, Dmg 22.
    pub fn new_the_bride(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_THE_BRIDE, pos, Vec2::new(18.0, 40.0));
        npc.name = "The Bride".to_string();
        npc.hp = 120;
        npc.max_hp = 120;
        npc.defense = 4;
        npc.damage = 22;
        npc.knockback_resist = 0.40;
        npc.tint = [0.95, 0.90, 0.90, 1.0];
        npc
    }

    /// Spawns a Corrupt Bunny (NPC ID 47): HP 70, Def 4, Dmg 20, KB Resist 20%.
    pub fn new_corrupt_bunny(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_CORRUPT_BUNNY, pos, Vec2::new(18.0, 18.0));
        npc.name = "Corrupt Bunny".to_string();
        npc.hp = 70;
        npc.max_hp = 70;
        npc.defense = 4;
        npc.damage = 20;
        npc.knockback_resist = 0.20;
        npc.tint = [0.60, 0.25, 0.85, 1.0];
        npc
    }

    /// Spawns a Vicious Bunny (NPC ID 464): HP 70, Def 4, Dmg 20, KB Resist 20%.
    pub fn new_vicious_bunny(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_VICIOUS_BUNNY, pos, Vec2::new(18.0, 18.0));
        npc.name = "Vicious Bunny".to_string();
        npc.hp = 70;
        npc.max_hp = 70;
        npc.defense = 4;
        npc.damage = 20;
        npc.knockback_resist = 0.20;
        npc.tint = [0.85, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns a Corrupt Goldfish (NPC ID 57): HP 100, Def 6, Dmg 30, KB Resist 20%.
    pub fn new_corrupt_goldfish(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_CORRUPT_GOLDFISH, pos, Vec2::new(20.0, 14.0));
        npc.name = "Corrupt Goldfish".to_string();
        npc.hp = 100;
        npc.max_hp = 100;
        npc.defense = 6;
        npc.damage = 30;
        npc.knockback_resist = 0.20;
        npc.tint = [0.65, 0.30, 0.90, 1.0];
        npc
    }

    /// Spawns a Vicious Goldfish (NPC ID 465): HP 100, Def 6, Dmg 30, KB Resist 20%.
    pub fn new_vicious_goldfish(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_VICIOUS_GOLDFISH, pos, Vec2::new(20.0, 14.0));
        npc.name = "Vicious Goldfish".to_string();
        npc.hp = 100;
        npc.max_hp = 100;
        npc.defense = 6;
        npc.damage = 30;
        npc.knockback_resist = 0.20;
        npc.tint = [0.90, 0.20, 0.20, 1.0];
        npc
    }

    /// Spawns a Zombie Merman (NPC ID 586): Blood Moon fishing enemy, HP 240, Def 16, Dmg 40.
    pub fn new_zombie_merman(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_ZOMBIE_MERMAN, pos, Vec2::new(24.0, 44.0));
        npc.name = "Zombie Merman".to_string();
        npc.hp = 240;
        npc.max_hp = 240;
        npc.defense = 16;
        npc.damage = 40;
        npc.knockback_resist = 0.60;
        npc.tint = [0.80, 0.20, 0.30, 1.0];
        npc
    }

    /// Spawns a Wandering Eye Fish (NPC ID 587): Blood Moon fishing enemy, HP 150, Def 10, Dmg 35.
    pub fn new_wandering_eye_fish(id: EntityId, pos: WorldPos) -> Self {
        let mut npc = Self::new(id, NPC_WANDERING_EYE_FISH, pos, Vec2::new(28.0, 28.0));
        npc.name = "Wandering Eye Fish".to_string();
        npc.hp = 150;
        npc.max_hp = 150;
        npc.defense = 10;
        npc.damage = 35;
        npc.knockback_resist = 0.40;
        npc.body.gravity = 0.0;
        npc.tint = [0.90, 0.15, 0.25, 1.0];
        npc
    }
}

impl Npc {
    /// Updates authentic Terraria Blood Moon AI behavior. Returns true if handled.
    pub fn update_blood_moon_ai(&mut self, player_pos: WorldPos, world: &WorldMap) -> bool {
        let p_center = player_pos.0 + Vec2::new(10.0, 21.0);
        let my_center = self.body.center();
        let to_player = p_center - my_center;
        let dist = to_player.length();

        match self.npc_type.0 {
            // Blood Zombie (489), The Groom (53), The Bride (536), Zombie Merman (586)
            489 | 53 | 536 | 586 => {
                let dir = if to_player.x > 0.0 { 1.0 } else { -1.0 };
                self.direction = if dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                let target_speed = match self.npc_type.0 {
                    489 => 2.2, // Faster than regular zombies
                    53 => 1.8,
                    536 => 1.7,
                    586 => 2.0,
                    _ => 1.5,
                };
                self.body.velocity.x = self.body.velocity.x * 0.82 + (dir * target_speed) * 0.18;

                // Check for liquid if Zombie Merman
                if self.npc_type.0 == 586 {
                    let my_tile = WorldPos(my_center).to_tile_pos();
                    if world.get_tile(my_tile).is_some_and(|t| t.liquid_amount > 0) {
                        self.body.gravity = 0.0;
                        if dist > 1.0 {
                            let swim = to_player.normalize();
                            self.body.velocity = swim * 4.8;
                        }
                        return true;
                    } else {
                        self.body.gravity = 0.35;
                    }
                }

                let blocked_horizontally =
                    self.body.against_wall_left || self.body.against_wall_right;
                if self.body.on_ground
                    && blocked_horizontally
                    && !self.bash_closed_door(world, false)
                {
                    self.body.velocity.y = -5.8;
                } else if !blocked_horizontally {
                    self.ai_state[3] = 0.0;
                }

                // 3-frame walking animation
                if self.body.on_ground && self.body.velocity.x.abs() > 0.2 {
                    self.frame_timer += 1;
                    if self.frame_timer >= 7 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 3;
                    }
                } else {
                    self.animation_frame = 0;
                }
                true
            }

            // Drippler (490) & Wandering Eye Fish (587): Flying swoop & hover AI (AI Style 2)
            490 | 587 => {
                self.direction = if self.body.velocity.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                self.frame_timer += 1;
                if self.frame_timer >= 6 {
                    self.frame_timer = 0;
                    self.animation_frame = (self.animation_frame + 1) % 2;
                }

                if self.ai_state[0] == 0.0 {
                    // Hovering above / flanking player
                    self.ai_state[1] += 1.0;
                    let hover_x = if self.body.position.x() < player_pos.x() {
                        player_pos.x() - 140.0
                    } else {
                        player_pos.x() + 140.0
                    };
                    let hover_y = player_pos.y() - 80.0;
                    let hover_target = Vec2::new(hover_x, hover_y);
                    let to_hover = hover_target - my_center;

                    self.body.velocity += to_hover.clamp_length_max(0.20);
                    self.body.velocity = self.body.velocity.clamp_length_max(3.8);

                    if self.ai_state[1] >= 90.0 {
                        self.ai_state[0] = 1.0;
                        self.ai_state[1] = 0.0;
                        if dist > 1.0 {
                            let dir = to_player.normalize();
                            let charge_spd = if self.npc_type.0 == 587 { 5.5 } else { 4.8 };
                            self.body.velocity = dir * charge_spd;
                        }
                    }
                } else {
                    // Swooping charge
                    self.ai_state[1] += 1.0;
                    if dist > 1.0 {
                        let dir = to_player.normalize();
                        self.body.velocity += dir * 0.15;
                        self.body.velocity = self.body.velocity.clamp_length_max(5.8);
                    }

                    if self.ai_state[1] >= 60.0 || dist < 28.0 {
                        self.ai_state[0] = 0.0;
                        self.ai_state[1] = 0.0;
                    }
                }
                true
            }

            // Corrupt Bunny (47) & Vicious Bunny (464): Aggressive hopping pursuit
            47 | 464 => {
                let dx = to_player.x;
                self.direction = if dx > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if self.body.on_ground {
                    self.body.velocity.x *= 0.85;
                    self.ai_state[0] += 1.0;

                    if self.ai_state[0] < 12.0 {
                        self.animation_frame = 0;
                    } else {
                        // Rapid hop towards player
                        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                        self.body.velocity.y = -5.5;
                        self.body.velocity.x = dir * 2.8;
                        self.animation_frame = 1;
                        self.ai_state[0] = 0.0;
                    }
                } else {
                    self.animation_frame = 1;
                }
                true
            }

            // Corrupt Goldfish (57) & Vicious Goldfish (465): Amphibious vicious swimmer
            57 | 465 => {
                let my_tile = WorldPos(my_center).to_tile_pos();
                let in_liquid = world.get_tile(my_tile).is_some_and(|t| t.liquid_amount > 0);

                self.direction = if to_player.x >= 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                if in_liquid {
                    self.body.gravity = 0.0;
                    if dist > 1.0 {
                        let swim_dir = to_player.normalize();
                        self.body.velocity = swim_dir * 5.6;
                        self.rotation = swim_dir.y.atan2(swim_dir.x);
                    }
                    self.frame_timer += 1;
                    if self.frame_timer >= 4 {
                        self.frame_timer = 0;
                        self.animation_frame = (self.animation_frame + 1) % 4;
                    }
                } else {
                    // Out of water: aggressive flopping chase
                    self.body.gravity = 0.30;
                    if self.body.on_ground {
                        self.ai_state[0] += 1.0;
                        if self.ai_state[0] >= 12.0 {
                            self.ai_state[0] = 0.0;
                            let dir = if to_player.x > 0.0 { 1.0 } else { -1.0 };
                            self.body.velocity.x = dir * 2.5;
                            self.body.velocity.y = -4.2;
                        }
                    }
                    self.animation_frame = 0;
                }
                true
            }

            _ => false,
        }
    }
}

/// Generates authentic drops for Blood Moon enemies.
pub fn generate_blood_moon_drops(kind: NpcId, tick_seed: u64) -> Vec<Item> {
    let mut drops = Vec::new();
    let roll = terraria_items::loot::mix_seed(tick_seed);

    match kind.0 {
        // Blood Zombie (489) & Drippler (490)
        489 | 490 => {
            let coins = 20 + (roll % 31) as i32;
            drops.push(Item::new(ItemId(71), coins));
            // Shark Tooth Necklace: 1 in 150 (0.67%)
            if roll.is_multiple_of(150) {
                drops.push(Item::new(ITEM_SHARK_TOOTH_NECKLACE, 1));
            }
            // Money Trough: 1 in 200 (0.5%)
            if roll.is_multiple_of(200) {
                drops.push(Item::new(ITEM_MONEY_TROUGH, 1));
            }
        }

        // The Groom (53)
        53 => {
            drops.push(Item::new(ItemId(72), 3)); // 3 Silver Coins
            drops.push(Item::new(ITEM_TOP_HAT, 1)); // 100% Top Hat
            if roll.is_multiple_of(5) {
                drops.push(Item::new(ITEM_BLOODY_TEAR, 1)); // 20% Bloody Tear
            }
        }

        // The Bride (536)
        536 => {
            drops.push(Item::new(ItemId(72), 3));
            drops.push(Item::new(ITEM_WEDDING_DRESS, 1)); // 100% Wedding Dress
            drops.push(Item::new(ITEM_WEDDING_VEIL, 1)); // 100% Wedding Veil
            if roll.is_multiple_of(5) {
                drops.push(Item::new(ITEM_BLOODY_TEAR, 1)); // 20% Bloody Tear
            }
        }

        // Corrupt Bunny (47) & Vicious Bunny (464)
        47 | 464 => {
            drops.push(Item::new(ItemId(71), 10 + (roll % 16) as i32));
            if roll.is_multiple_of(75) {
                drops.push(Item::new(ITEM_BUNNY_HOOD, 1)); // 1.33% Bunny Hood
            }
        }

        // Zombie Merman (586)
        586 => {
            drops.push(Item::new(ItemId(72), 5));
            if roll.is_multiple_of(8) {
                drops.push(Item::new(ITEM_BLOOD_RAIN_BOW, 1)); // 12.5% Blood Rain Bow
            }
            if roll.is_multiple_of(2) {
                drops.push(Item::new(ITEM_CHUM_BUCKET, 1)); // 50% Chum Bucket
            }
        }

        // Wandering Eye Fish (587)
        587 => {
            drops.push(Item::new(ItemId(72), 4));
            if roll.is_multiple_of(8) {
                drops.push(Item::new(ITEM_VAMPIRE_FROG_STAFF, 1)); // 12.5% Vampire Frog Staff
            }
            if roll.is_multiple_of(2) {
                drops.push(Item::new(ITEM_CHUM_BUCKET, 1)); // 50% Chum Bucket
            }
        }

        _ => {}
    }

    drops
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_world::world_map::WorldMap;

    #[test]
    fn blood_zombie_and_drippler_have_proper_stats_and_tint() {
        let bz = Npc::new_blood_zombie(EntityId(1), WorldPos::new(100.0, 100.0));
        assert_eq!(bz.npc_type, NPC_BLOOD_ZOMBIE);
        assert_eq!(bz.hp, 75);
        assert_eq!(bz.damage, 20);
        assert_eq!(bz.defense, 8);
        assert_eq!(bz.tint[0], 0.90);

        let drip = Npc::new_drippler(EntityId(2), WorldPos::new(100.0, 100.0));
        assert_eq!(drip.npc_type, NPC_DRIPPLER);
        assert_eq!(drip.hp, 50);
        assert_eq!(drip.damage, 14);
        assert_eq!(drip.body.gravity, 0.0);
    }

    #[test]
    fn blood_zombie_bashes_closed_door_open() {
        let world = WorldMap::new(100, 100);
        use terraria_core::prelude::TilePos;
        let door_pos = TilePos::new(21, 49);
        let mut door_tile = terraria_world::tile::Tile::EMPTY;
        door_tile.set_active(true);
        door_tile.tile_id = terraria_core::prelude::TileId::CLOSED_DOOR.0;
        for y in 47..=49 {
            let mut t = door_tile;
            t.frame_x = 0;
            t.frame_y = (y - 47) as i16 * 18;
            t.wall_id = 4;
            t.wall_color = 7;
            t.wire_flags = 15;
            t._padding[0] = 0x14;
            world.set_tile(TilePos::new(21, y), t);
        }

        let mut bz =
            Npc::new_blood_zombie(EntityId(1), WorldPos::new(20.0 * 16.0, 50.0 * 16.0 - 40.0));
        bz.body.on_ground = true;
        bz.body.against_wall_right = true;
        bz.ai_state[3] = 59.0; // 1 tick away from bursting open

        let player = WorldPos::new(25.0 * 16.0, 50.0 * 16.0 - 40.0);
        assert!(bz.update_blood_moon_ai(player, &world));

        for y in 47..=49 {
            for x in [21, 22] {
                assert_eq!(world.get_tile(TilePos::new(x, y)).unwrap().tile_id, 11);
            }
            let t = world.get_tile(TilePos::new(21, y)).unwrap();
            assert_eq!(
                (t.wall_id, t.wall_color, t.wire_flags, t._padding[0]),
                (4, 7, 15, 0x14)
            );
        }
        let updated_tile = world.get_tile(door_pos).unwrap();
        assert_eq!(
            updated_tile.tile_id,
            terraria_core::prelude::TileId::OPEN_DOOR.0
        );
    }

    #[test]
    fn drippler_switches_between_hover_and_charge_modes() {
        let world = WorldMap::new(100, 100);
        let mut drip = Npc::new_drippler(EntityId(1), WorldPos::new(200.0, 200.0));
        drip.ai_state[0] = 0.0;
        drip.ai_state[1] = 89.0; // 1 tick away from triggering charge
        let player = WorldPos::new(300.0, 200.0);

        assert!(drip.update_blood_moon_ai(player, &world));
        assert_eq!(drip.ai_state[0], 1.0); // Now in charge mode
        assert!(drip.body.velocity.x > 3.0);
    }

    #[test]
    fn groom_and_bride_drop_vanity_and_bloody_tear() {
        let groom_drops = generate_blood_moon_drops(NPC_THE_GROOM, 0);
        assert!(groom_drops.iter().any(|i| i.id == ITEM_TOP_HAT));
        assert!(groom_drops.iter().any(|i| i.id == ITEM_BLOODY_TEAR));

        let bride_drops = generate_blood_moon_drops(NPC_THE_BRIDE, 0);
        assert!(bride_drops.iter().any(|i| i.id == ITEM_WEDDING_DRESS));
        assert!(bride_drops.iter().any(|i| i.id == ITEM_WEDDING_VEIL));
        assert!(bride_drops.iter().any(|i| i.id == ITEM_BLOODY_TEAR));
    }

    #[test]
    fn corrupt_and_vicious_bunnies_hop_rapidly_towards_player() {
        let world = WorldMap::new(100, 100);
        let mut bunny = Npc::new_corrupt_bunny(EntityId(1), WorldPos::new(100.0, 100.0));
        bunny.body.on_ground = true;
        bunny.ai_state[0] = 11.0; // 1 tick away from hop
        let player = WorldPos::new(200.0, 100.0);

        assert!(bunny.update_blood_moon_ai(player, &world));
        assert!(bunny.body.velocity.y < -5.0); // Jumped
        assert!(bunny.body.velocity.x > 2.0); // Forward velocity
    }
}
