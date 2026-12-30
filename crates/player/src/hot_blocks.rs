//! Fire-block contact uses the occupied part of sloped/half tiles, including ceilings.
use crate::{buffs::Debuff, player_state::PlayerState};
use glam::Vec2;
use terraria_core::prelude::{ItemId, SlopeType, TilePos};
use terraria_world::world_map::WorldMap;

impl PlayerState {
    pub fn update_hot_block_contact(&mut self, world: &WorldMap, worthy: bool) {
        if self.hp <= 0 {
            return;
        }
        if self.inventory.has_accessory(ItemId::OBSIDIAN_SKULL) {
            self.debuffs.retain(|b| b.kind != Debuff::Burning);
            self.burning_damage_count = 0;
            return;
        }
        let min = self.body.position.0 - Vec2::splat(0.05);
        let max = self.body.position.0 + self.body.size + Vec2::splat(0.05);
        let start = (min / 16.0).floor().as_ivec2();
        let end = (max / 16.0).floor().as_ivec2();
        let touching = (start.x..=end.x).any(|x| {
            (start.y..=end.y).any(|y| {
                let Some(t) = world.get_tile(TilePos::new(x, y)) else {
                    return false;
                };
                if !t.is_solid()
                    || !(matches!(t.tile_id, 37 | 58 | 76 | 684) || (worthy && t.tile_id == 230))
                {
                    return false;
                }
                let origin = Vec2::new(x as f32 * 16.0, y as f32 * 16.0);
                let lo = (min - origin).clamp(Vec2::ZERO, Vec2::splat(16.0));
                let hi = (max - origin).clamp(Vec2::ZERO, Vec2::splat(16.0));
                match t.slope() {
                    SlopeType::HalfBrick => hi.y >= 8.0,
                    SlopeType::SlopeDownRight => hi.y >= lo.x,
                    SlopeType::SlopeDownLeft => hi.x + hi.y >= 16.0,
                    SlopeType::SlopeUpRight => lo.y <= hi.x,
                    SlopeType::SlopeUpLeft => lo.x + lo.y <= 16.0,
                    SlopeType::None => true,
                }
            })
        });
        if touching {
            self.apply_debuff(Debuff::Burning, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::{PlayerController, PlayerInput};
    use terraria_core::prelude::WorldPos;
    use terraria_items::prelude::Item;
    use terraria_world::{registry::TileRegistry, tile::Tile};

    #[test]
    fn on_fire_dot_is_four_per_second_and_the_skull_does_not_cancel_it() {
        let world = WorldMap::new(30, 30);
        let mut p = PlayerState::new("Fire", WorldPos::new(100.0, 100.0));
        p.hp = 80;
        p.immune_time_ticks = 100;
        p.inventory.accessories[0] = Item::new(ItemId::OBSIDIAN_SKULL, 1);
        p.apply_debuff(Debuff::OnFire, 120);
        for _ in 0..60 {
            p.update_hot_block_contact(&world, false);
            p.tick_debuffs();
            assert_eq!(p.update_health_regen(false, false), 0);
        }
        assert_eq!(p.hp, 76);
        assert!(p.has_debuff(Debuff::OnFire));
        assert_eq!(p.immune_time_ticks, 100);
    }
    #[test]
    fn hot_blocks_damage_thirty_per_second_bypass_immunity_and_defense_and_stop_regeneration() {
        let world = WorldMap::new(100, 100);
        let registry = TileRegistry::new();
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 37;
        for x in 10..90 {
            world.set_tile(TilePos::new(x, 50), t);
        }
        let mut p = PlayerState::new("Hot blocks", WorldPos::new(600.0, 800.0 - 42.0));
        p.hp = 400;
        p.max_hp = 400;
        p.immune_time_ticks = 600;
        p.health_regen_time = 3600;
        p.inventory.accessories[0] = Item::new(ItemId::WORM_SCARF, 1);
        p.inventory.accessories[1] = Item::new(ItemId::BAND_OF_REGENERATION, 1);
        for _ in 0..60 {
            p.update_hot_block_contact(&world, false);
            PlayerController::update(&mut p, &PlayerInput::idle(), &world, &registry);
            assert_eq!(p.update_health_regen(false, false), 0);
        }
        assert_eq!(p.hp, 370);
        assert!(p.immune_time_ticks > 0);
        assert_eq!(p.health_regen_time, 0);
        p.inventory.accessories[2] = Item::new(ItemId::OBSIDIAN_SKULL, 1);
        for _ in 0..60 {
            p.update_hot_block_contact(&world, false);
            PlayerController::update(&mut p, &PlayerInput::idle(), &world, &registry);
        }
        assert_eq!(p.hp, 370);
        assert!(!p.has_debuff(Debuff::Burning));
    }
    #[test]
    fn hot_block_contacts_ignore_empty_halves_slopes_and_actuated_tiles_but_include_hot_ceilings() {
        let world = WorldMap::new(50, 50);
        let pos = TilePos::new(20, 20);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        t.tile_id = 37;
        let mut p = PlayerState::new("Geometry", WorldPos::new(321.0, 321.0));
        p.body.size = Vec2::splat(2.0);
        for (slope, empty, solid) in [
            (
                SlopeType::HalfBrick,
                Vec2::new(6.0, 2.0),
                Vec2::new(6.0, 10.0),
            ),
            (
                SlopeType::SlopeDownRight,
                Vec2::new(10.0, 2.0),
                Vec2::new(2.0, 10.0),
            ),
            (
                SlopeType::SlopeDownLeft,
                Vec2::new(2.0, 2.0),
                Vec2::new(10.0, 10.0),
            ),
            (
                SlopeType::SlopeUpRight,
                Vec2::new(2.0, 10.0),
                Vec2::new(10.0, 2.0),
            ),
            (
                SlopeType::SlopeUpLeft,
                Vec2::new(10.0, 10.0),
                Vec2::new(2.0, 2.0),
            ),
        ] {
            t.set_slope(slope);
            world.set_tile(pos, t);
            p.debuffs.clear();
            p.body.position = WorldPos(Vec2::splat(320.0) + empty);
            p.update_hot_block_contact(&world, false);
            assert!(!p.has_debuff(Debuff::Burning));
            p.body.position = WorldPos(Vec2::splat(320.0) + solid);
            p.update_hot_block_contact(&world, false);
            assert!(p.has_debuff(Debuff::Burning));
        }
        t.set_slope(SlopeType::None);
        t.set_in_active(true);
        world.set_tile(pos, t);
        p.debuffs.clear();
        p.update_hot_block_contact(&world, false);
        assert!(!p.has_debuff(Debuff::Burning));
        t.set_in_active(false);
        world.set_tile(pos, t);
        p.body.position = WorldPos::new(325.0, 336.0);
        p.inverted_gravity = true;
        p.update_hot_block_contact(&world, false);
        assert!(p.has_debuff(Debuff::Burning));
        t.tile_id = 229;
        world.set_tile(pos, t);
        p.debuffs.clear();
        p.update_hot_block_contact(&world, true);
        assert!(!p.has_debuff(Debuff::Burning));
        t.tile_id = 230;
        world.set_tile(pos, t);
        p.debuffs.clear();
        p.update_hot_block_contact(&world, false);
        assert!(!p.has_debuff(Debuff::Burning));
        p.update_hot_block_contact(&world, true);
        assert!(p.has_debuff(Debuff::Burning));
    }

    #[test]
    fn dead_player_does_not_gain_burning_from_hot_blocks() {
        let world = WorldMap::new(30, 30);
        let pos = TilePos::new(10, 10);
        let mut t = Tile::EMPTY;
        t.set_active(true);
        let mut p = PlayerState::new("Dead", WorldPos::new(160.0, 160.0 - 42.0));

        for (tile_id, worthy) in [(37, false), (58, false), (230, true)] {
            t.tile_id = tile_id;
            world.set_tile(pos, t);

            p.debuffs.clear();
            p.hp = 0;
            p.update_hot_block_contact(&world, worthy);
            assert!(
                !p.has_debuff(Debuff::Burning),
                "dead player should not gain Burning on tile {tile_id}"
            );
        }
    }
}
