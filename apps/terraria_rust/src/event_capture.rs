//! Unsaved event input/spawn scenes; they do not certify completed encounters.
use super::*;

impl EngineState {
    pub fn prepare_event_arena(&mut self, camera: &mut Camera2D) {
        *self = Self::with_world(200, 120, WorldMap::new(400, 180));
        self.world_header.max_tiles_x = 400;
        self.world_header.max_tiles_y = 180;
        self.world_header.spawn_tile = TilePos::new(200, 120);
        self.world_header.surface_layer = 140.0;
        self.world_header.rock_layer = 160.0;
        self.player.body.position = WorldPos::new(3200.0, 1920.0 - 42.0);
        self.player.body.velocity = Vec2::ZERO;
        self.player.body.on_ground = true;
        self.player.max_hp = 200;
        self.player.hp = 200;
        self.player.inventory = Inventory::new();
        for y in 120..125 {
            for x in 0..400 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 1;
                self.world.set_tile(TilePos::new(x, y), tile);
            }
        }
        camera.position = WorldPos(self.player.center() + Vec2::new(80.0, -50.0));
        camera.set_zoom(1.0);
    }

    pub fn prepare_m11_event_capture(
        &mut self,
        scene: u8,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_event_arena(camera);
        let mut input = InputState::default();
        match scene {
            0 => {
                self.is_daytime = false;
                self.world_header.is_day = false;
                self.world_header.moon_phase = 4;
                self.player.inventory.slots[0] = Item::new(ItemId(4271), 2);
                input.mouse_left = true;
            }
            1 => {
                self.player.inventory.slots[0] = Item::new(ItemId(361), 2);
                input.mouse_left = true;
            }
            2 => {
                terraria_world::interaction::place_larva(&self.world, TilePos::new(203, 117));
                self.player.inventory.slots[0] = Item::new(ItemId(3509), 1);
                input.mouse_left = true;
                camera.set_zoom(1.5);
                input.cursor_screen_pos =
                    camera.world_to_screen(WorldPos::new(204.5 * 16.0, 118.5 * 16.0));
            }
            3 => {
                for y in 120..123 {
                    for x in 0..400 {
                        let mut tile = self.world.get_tile(TilePos::new(x, y)).unwrap();
                        tile.tile_id = 60;
                        self.world.set_tile(TilePos::new(x, y), tile);
                    }
                }
            }
            _ => return Err("Unknown event capture".into()),
        }
        for tick in 1..=if scene == 2 { 90 } else { 450 } {
            self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            input.mouse_left = false;
        }
        let matches_scene = match scene {
            0 => {
                self.world_header.blood_moon
                    && self.world_header.moon_phase == 5
                    && self.player.inventory.count_item(ItemId(4271)) == 1
                    && self
                        .entities
                        .npcs
                        .iter()
                        .any(|n| n.active && matches!(n.npc_type.0, 489 | 490 | 53 | 536))
            }
            1 => {
                self.world_header.invasion_type == 1
                    && self.world_header.invasion_size == 120
                    && self.player.inventory.count_item(ItemId(361)) == 1
                    && self
                        .entities
                        .npcs
                        .iter()
                        .any(|n| n.active && matches!(n.npc_type.0, 26..=29 | 111))
            }
            2 => {
                self.entities
                    .npcs
                    .iter()
                    .any(|n| n.active && n.npc_type.0 == 222)
                    && !self
                        .world
                        .get_tile(TilePos::new(204, 118))
                        .unwrap()
                        .is_active()
            }
            _ => {
                self.current_biome == BiomeType::Jungle
                    && self.entities.npcs.iter().any(|n| {
                        n.active
                            && (matches!(n.npc_type.0, 51 | 56)
                                || n.variant_net_id == Some(NpcId(-10)))
                    })
            }
        };
        if !matches_scene || self.player.hp <= 0 {
            return Err(format!(
                "M11 event scene {scene} failed; HP {}, NPCs {:?}",
                self.player.hp,
                self.entities
                    .npcs
                    .iter()
                    .map(|n| (n.npc_type.0, n.active))
                    .collect::<Vec<_>>()
            ));
        }
        self.entities.status_messages.clear();
        self.entities.status(match scene {
            0 => "Blood Moon: supplied Bloody Tear used once; ordinary spawns after 450 ticks (unsaved input fixture, 200 HP prerequisite)",
            1 => "Goblin Army: supplied Standard used at 200 max HP; native saved invasion and live spawns (450 ticks, unsaved fixture)",
            2 => "Larva: supplied 3x3 object broken with starter pickaxe; Queen Bee spawned through ordinary input (unsaved fixture)",
            _ => "Jungle: native ground pool reached through ordinary spawning on supplied Jungle terrain (450 ticks, unsaved fixture)",
        });
        Ok(())
    }
}
