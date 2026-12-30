use super::*;

impl EngineState {
    pub fn prepare_hot_block_capture(
        &mut self,
        protected: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        *self = Self::with_world(80, 50, Arc::new(WorldMap::new(160, 100)));
        self.world_header.max_tiles_x = 160;
        self.world_header.max_tiles_y = 100;
        self.world_header.surface_layer = 70.0;
        self.world_header.rock_layer = 85.0;
        self.player.max_hp = 400;
        self.player.hp = 400;
        self.player.body.position = WorldPos::new(1280.0, 800.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        self.player.inventory.slots.fill(Item::EMPTY);
        for y in 50..55 {
            for x in 50..=110 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 37;
                self.world.set_tile(TilePos::new(x, y), t);
            }
        }
        for dy in 0..2 {
            for dx in 0..3 {
                let mut t = Tile::EMPTY;
                t.set_active(true);
                t.tile_id = 17;
                t.frame_x = dx * 18;
                t.frame_y = dy * 18;
                self.world
                    .set_tile(TilePos::new(74 + i32::from(dx), 48 + i32::from(dy)), t);
            }
        }
        if protected {
            self.player.inventory.slots[0] = Item::new(ItemId(173), 20);
            let recipe = self
                .crafting_registry
                .recipes
                .iter()
                .find(|r| r.result.id == ItemId::OBSIDIAN_SKULL)
                .ok_or("Missing skull recipe")?;
            if !self
                .crafting_registry
                .craft(recipe, &mut self.player.inventory, &[TileId(17)], 1)
            {
                return Err("Obsidian Skull recipe failed".into());
            }
            self.player.inventory_open = true;
            for point in [Vec2::new(25.0, 87.0), Vec2::new(515.0, 409.0)] {
                self.handle_inventory_input(&mut InputState {
                    mouse_left: true,
                    cursor_screen_pos: point,
                    ..Default::default()
                });
            }
            self.player.inventory_open = false;
            if !self.player.inventory.has_accessory(ItemId::OBSIDIAN_SKULL)
                || self.player.inventory.count_item(ItemId(173)) != 0
                || self.player.inventory.total_defense() != 10
            {
                return Err("Crafted skull failed to equip with one defense".into());
            }
        }
        for tick in 1..=60 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        let expected = if protected { 400 } else { 370 };
        if self.player.hp != expected
            || self
                .player
                .has_debuff(terraria_player::buffs::Debuff::Burning)
                == protected
        {
            return Err(format!(
                "Hot-block fixture expected {expected} HP, got {}",
                self.player.hp
            ));
        }
        self.entities.status(if protected {"Meteorite: crafted Obsidian Skull, real inventory equip, no Burning and +1 defense (unsaved fixture)"} else {"Meteorite contact: Burning, 30 HP per second, native buff/fire dust (unsaved fixture)"});
        camera.position = WorldPos(self.player.center() + Vec2::new(-25.0, -20.0));
        camera.set_zoom(3.0);
        self.recompute_lighting();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crafted_skull_equips_through_inventory_and_blocks_meteorite_contact_without_lava_immunity() {
        let mut state = EngineState::with_world(80, 50, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.prepare_hot_block_capture(false, &mut camera).unwrap();
        state.prepare_hot_block_capture(true, &mut camera).unwrap();
        let hp = state.player.hp;
        let p = state.player.body.position.to_tile_pos();
        let mut lava = Tile::EMPTY;
        lava.set_liquid(terraria_core::types::LiquidType::Lava, 255);
        state.world.set_tile(p, lava);
        state.tick(
            61,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &camera,
        );
        assert!(
            state.player.hp < hp,
            "The skull protects against hot blocks, not lava"
        );
    }
    #[test]
    fn burning_slows_sustained_boot_running_and_skull_removal_reapplies_the_contact_effect() {
        let mut state = EngineState::with_world(80, 50, Arc::new(WorldMap::new(160, 100)));
        let mut camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        for protected in [false, true] {
            state
                .prepare_hot_block_capture(protected, &mut camera)
                .unwrap();
            for tick in 61..=160 {
                state.tick(
                    tick,
                    &PlayerInput::right(),
                    &mut InputState::default(),
                    &camera,
                );
            }
            assert!(
                (state.player.body.velocity.x - if protected { 5.8 } else { 2.9 }).abs() < 0.01
            );
        }
        state.player.inventory.accessories[4] = Item::EMPTY;
        state.tick(
            161,
            &PlayerInput::idle(),
            &mut InputState::default(),
            &camera,
        );
        assert!(state
            .player
            .has_debuff(terraria_player::buffs::Debuff::Burning));
    }
    #[test]
    fn obsidian_can_be_mined_then_crafted_only_at_a_furnace_without_losing_ingredients_on_failure()
    {
        let world = WorldMap::new(32, 32);
        let mut mining = TileInteractionManager::new();
        let p = TilePos::new(10, 10);
        let mut inv = Inventory::new();
        for _ in 0..20 {
            let mut t = Tile::EMPTY;
            t.set_active(true);
            t.tile_id = 56;
            world.set_tile(p, t);
            assert_eq!(mining.mine_tile(&world, p, 50, 0), None);
            assert!(world.get_tile(p).unwrap().is_active());
            let mut drop = None;
            for _ in 0..10 {
                if let Some(found) = mining.mine_tile(&world, p, 55, 0) {
                    drop = Some(found);
                    break;
                }
            }
            let (id, count) = drop.unwrap();
            assert_eq!(id, ItemId(173));
            inv.add_item(Item::new(id, count), 9999);
        }
        let recipes = RecipeRegistry::new();
        let recipe = recipes
            .recipes
            .iter()
            .find(|r| r.result.id == ItemId::OBSIDIAN_SKULL)
            .unwrap();
        assert!(!recipes.craft(recipe, &mut inv, &[], 1));
        assert_eq!(inv.count_item(ItemId(173)), 20);
        assert!(recipes.craft(recipe, &mut inv, &[TileId(17)], 1));
        assert_eq!(inv.count_item(ItemId(173)), 0);
        assert_eq!(inv.count_item(ItemId::OBSIDIAN_SKULL), 1);
    }
}
