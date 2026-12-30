use super::*;
use terraria_lighting::{light_map::LightColor, propagator::LightingEnvironment};

impl EngineState {
    pub fn recompute_lighting(&mut self) {
        let mut lights: Vec<_> = self
            .entities
            .projectiles
            .iter()
            .filter_map(|p| match p.proj_type.0 {
                2 | 1078 if p.active => Some((
                    p.body.position.to_tile_pos(),
                    LightColor::new(1.0, 0.5, 0.2),
                )),
                5 if p.active => Some((
                    p.body.position.to_tile_pos(),
                    LightColor::new(0.7, 0.6, 0.4),
                )),
                4 if p.active => Some((
                    p.body.position.to_tile_pos(),
                    LightColor::new(0.15, 0.05, 0.2),
                )),
                18 | 500 if p.active => Some((
                    p.body.position.to_tile_pos(),
                    LightColor::new(0.7, 0.5, 0.8),
                )),
                _ => None,
            })
            .collect();
        lights.extend(
            self.entities
                .npcs
                .iter()
                .filter(|n| n.active && (n.npc_type == NpcId::METEOR_HEAD || n.on_fire_ticks > 0))
                .map(|n| {
                    (
                        n.body.position.to_tile_pos(),
                        LightColor::new(1.0, 0.5, 0.2),
                    )
                }),
        );
        let held_light = match self.player.inventory.active_item().id.0 {
            105 => Some((terraria_lighting::light_map::CANDLE_LIGHT, true)),
            148 => Some((terraria_lighting::light_map::WATER_CANDLE_LIGHT, false)),
            3114 => Some((terraria_lighting::light_map::PEACE_CANDLE_LIGHT, true)),
            5322 => Some((terraria_lighting::light_map::SHADOW_CANDLE_LIGHT, true)),
            8 => self.tile_registry.get(TileId::TORCH).map(|properties| {
                let color = properties.light_emission;
                (
                    LightColor::new(
                        color.r as f32 / 255.0,
                        color.g as f32 / 255.0,
                        color.b as f32 / 255.0,
                    ),
                    true,
                )
            }),
            _ => None,
        };
        if let Some((color, quenches_in_liquid)) = held_light {
            if !quenches_in_liquid
                || terraria_liquids::simulator::LiquidSimulator::sample_point_liquid(
                    WorldPos(self.player.center()),
                    &self.world,
                )
                .is_none()
            {
                lights.push((WorldPos(self.player.center()).to_tile_pos(), color));
            }
        }
        if self.player.emits_light() {
            lights.push((
                WorldPos(self.player.center()).to_tile_pos(),
                terraria_lighting::light_map::MAGILUMINESCENCE_LIGHT,
            ));
        }
        if self
            .player
            .has_debuff(terraria_player::buffs::Debuff::OnFire)
            || self
                .player
                .has_debuff(terraria_player::buffs::Debuff::Burning)
        {
            lights.push((
                self.player.body.position.to_tile_pos(),
                LightColor::new(1.0, 0.5, 0.2),
            ));
        }
        let deerclops_active = self
            .entities
            .npcs
            .iter()
            .any(|n| n.active && n.npc_type.0 == 668);

        let in_underworld = self.current_biome == BiomeType::Underworld
            || is_underworld(&self.world, WorldPos(self.player.center()).to_tile_pos());

        let daylight = if self.world_header.blood_moon {
            if self.is_daytime {
                LightColor::new(1.0, 0.68, 0.68)
            } else {
                terraria_lighting::light_map::BLOOD_MOON_NIGHT_LIGHT
            }
        } else if deerclops_active {
            if self.is_daytime {
                terraria_lighting::light_map::DEERCLOPS_ATMOSPHERE_LIGHT
            } else {
                LightColor::new(0.04, 0.07, 0.10)
            }
        } else if in_underworld {
            terraria_lighting::light_map::UNDERWORLD_AMBIENT_LIGHT
        } else if self.is_daytime {
            LightColor::WHITE
        } else {
            LightColor::new(0.08, 0.08, 0.12)
        };

        for (world_pos, intensity, rgb) in self.entities.collect_projectile_lights() {
            self.light_propagator.add_dynamic_light(
                world_pos.to_tile_pos(),
                [rgb[0] * intensity, rgb[1] * intensity, rgb[2] * intensity],
            );
        }
        self.light_propagator.compute_with_environment(
            &self.world,
            &self.tile_registry,
            &mut self.light_map,
            &lights,
            LightingEnvironment {
                surface: if self.world_header.surface_layer > 0.0 {
                    self.world_header.surface_layer as i32
                } else {
                    250
                },
                daylight,
            },
        );
        if self.world_header.blood_moon {
            self.light_map.apply_blood_moon_atmosphere();
        }
        if deerclops_active {
            self.light_map.apply_deerclops_insanity();
        }
        if in_underworld {
            self.light_map.apply_underworld_atmosphere();
        }
        if self
            .player
            .has_debuff(terraria_player::buffs::Debuff::Frozen)
        {
            self.light_map.apply_freezing_vignette();
        }
        if self
            .player
            .has_debuff(terraria_player::buffs::Debuff::Darkness)
        {
            for color in &mut self.light_map.values {
                color.r *= 0.6;
                color.g *= 0.6;
                color.b *= 0.6;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magiluminescence_and_atmospheric_lighting_effects() {
        let mut state = EngineState::with_world(80, 55, Arc::new(WorldMap::new(160, 100)));
        state.is_daytime = false;
        let center = WorldPos(state.player.center()).to_tile_pos();

        // Enclose world with walls so open sky does not illuminate the test area
        for y in 0..100 {
            for x in 0..160 {
                let pos = TilePos::new(x, y);
                let mut tile = Tile::EMPTY;
                tile.wall_id = 4;
                state.world.set_tile(pos, tile);
            }
        }

        // Without Magiluminescence: dark
        state.recompute_lighting();
        assert_eq!(state.light_map.get(center), LightColor::BLACK);

        // Equip Magiluminescence (5107): emits warm white/gold light
        state.player.inventory.accessories[0] = Item::new(ItemId(5107), 1);
        assert!(state.player.emits_light());
        state.recompute_lighting();
        assert_eq!(
            state.light_map.get(center),
            terraria_lighting::light_map::MAGILUMINESCENCE_LIGHT
        );

        // Clear walls at top to test open sky daylight under Blood Moon and Deerclops
        for y in 0..20 {
            for x in 75..85 {
                let pos = TilePos::new(x, y);
                let mut tile = Tile::EMPTY;
                tile.wall_id = 0;
                state.world.set_tile(pos, tile);
            }
        }
        let sky_pos = TilePos::new(80, 5);

        // Blood Moon atmosphere: crimson sky and reddish ambient
        state.world_header.blood_moon = true;
        state.recompute_lighting();
        let bm_light = state.light_map.get(sky_pos);
        assert!(bm_light.r > bm_light.g * 3.0 && bm_light.r > bm_light.b * 3.0);
        state.world_header.blood_moon = false;

        // Deerclops active: insanity dimming applied
        let _ = state
            .entities
            .spawn_deerclops(WorldPos::new(80.0 * 16.0, 55.0 * 16.0));
        state.recompute_lighting();
        let dc_center = state.light_map.get(center);
        assert!(
            dc_center.r < terraria_lighting::light_map::MAGILUMINESCENCE_LIGHT.r
                && dc_center.g < terraria_lighting::light_map::MAGILUMINESCENCE_LIGHT.g
        );

        // Player Frozen: freezing vignette icy tint applied
        state
            .player
            .apply_debuff(terraria_player::buffs::Debuff::Frozen, 60);
        state.recompute_lighting();
        let fz_center = state.light_map.get(center);
        assert!(fz_center.b > fz_center.r);

        // Underworld atmosphere: warm reddish-orange floor glow
        state.player.inventory.accessories[0] = Item::EMPTY;
        state.player.debuffs.clear();
        state.entities.npcs.clear();
        state.current_biome = BiomeType::Underworld;
        state.recompute_lighting();
        let uw_pos = WorldPos(state.player.center()).to_tile_pos();
        let uw_light = state.light_map.get(uw_pos);
        assert!(uw_light.r >= 0.18 && uw_light.g >= 0.08 && uw_light.b >= 0.04);
        assert!(uw_light.r > uw_light.g && uw_light.g > uw_light.b);
        state.current_biome = BiomeType::Forest;
    }
}
