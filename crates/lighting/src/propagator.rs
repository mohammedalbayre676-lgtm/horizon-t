//! Asynchronous / parallel BFS light propagation system.

use crate::light_map::{LightColor, LightMap};
use std::collections::VecDeque;
use terraria_core::prelude::TilePos;
use terraria_world::prelude::{
    tile_flag_blocks_light, tile_flag_blocks_sunlight, Tile, TileRegistry, WorldMap,
    TERRARIA_TILE_FLAGS_LEN,
};

pub struct LightPropagator {
    queue: VecDeque<TilePos>,
    dynamic_lights: Vec<(TilePos, LightColor)>,
}

#[derive(Clone, Copy)]
pub struct LightingEnvironment {
    pub surface: i32,
    pub daylight: LightColor,
}

impl Default for LightPropagator {
    fn default() -> Self {
        Self::new()
    }
}

impl LightPropagator {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::with_capacity(4096),
            dynamic_lights: Vec::new(),
        }
    }

    /// Queues a per-frame dynamic light emitter (such as a glowing projectile from
    /// `proj_behavior_catalog::light_f32()`) at `tile_pos` with `[r, g, b]` intensity.
    ///
    /// Queued emitters are seeded and BFS-propagated during the next lighting compute pass
    /// and automatically drained once consumed.
    #[inline]
    pub fn add_dynamic_light(&mut self, tile_pos: TilePos, rgb: [f32; 3]) {
        let color = LightColor::new(
            rgb[0].clamp(0.0, 1.0),
            rgb[1].clamp(0.0, 1.0),
            rgb[2].clamp(0.0, 1.0),
        );
        if color.max_component() > 0.0 {
            self.dynamic_lights.push((tile_pos, color));
        }
    }

    /// Discards any queued dynamic lights before the next lighting compute pass.
    #[inline]
    pub fn clear_dynamic_lights(&mut self) {
        self.dynamic_lights.clear();
    }

    #[inline]
    fn tile_blocks_sunlight(tile: Tile) -> bool {
        if !tile.is_active() || tile.is_in_active() {
            return false;
        }
        if (tile.tile_id as usize) < TERRARIA_TILE_FLAGS_LEN {
            tile_flag_blocks_sunlight(tile.tile_id)
        } else {
            tile.is_solid()
        }
    }

    #[inline]
    fn tile_blocks_light(tile: Tile, registry: &TileRegistry) -> bool {
        if !tile.is_active() || tile.is_in_active() {
            return false;
        }
        if (tile.tile_id as usize) < TERRARIA_TILE_FLAGS_LEN {
            tile_flag_blocks_light(tile.tile_id)
        } else {
            registry.blocks_light(tile.tile_id)
        }
    }

    /// Computes lighting across the given LightMap area using WorldMap tile data.
    pub fn compute_lighting(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        light_map: &mut LightMap,
    ) {
        self.compute_lighting_with_sources(world, registry, light_map, &[]);
    }

    /// Adds transient emitters to the same propagation queue as tile lights.
    pub fn compute_lighting_with_sources(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        light_map: &mut LightMap,
        sources: &[(TilePos, LightColor)],
    ) {
        self.compute_with_environment(
            world,
            registry,
            light_map,
            sources,
            LightingEnvironment {
                surface: i32::MAX,
                daylight: LightColor::WHITE,
            },
        );
    }

    pub fn compute_with_environment(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        light_map: &mut LightMap,
        sources: &[(TilePos, LightColor)],
        environment: LightingEnvironment,
    ) {
        self.queue.clear();
        light_map.values.fill(LightColor::BLACK);

        let min_x = light_map.min_tile.x;
        let max_x = min_x + light_map.width as i32;
        let min_y = light_map.min_tile.y;
        let max_y = min_y + light_map.height as i32;

        // 1. Seed sunlight from sky down to the first solid obstacles
        for x in min_x..max_x {
            // The camera's top edge is not necessarily the sky. Check the real
            // column above it before admitting sunlight into an underground view.
            if x < 0 || x >= world.width_tiles as i32 {
                continue;
            }
            let blocked = (0..min_y.max(0)).any(|y| {
                world
                    .get_tile(TilePos::new(x, y))
                    .is_some_and(|t| Self::tile_blocks_sunlight(t) || t.wall_id != 0)
            });
            if blocked {
                continue;
            }
            for y in min_y..max_y {
                let pos = TilePos::new(x, y);
                let attenuation = 0.96_f32.powi(y.saturating_sub(environment.surface).max(0));
                let sunlight = LightColor::new(
                    environment.daylight.r * attenuation,
                    environment.daylight.g * attenuation,
                    environment.daylight.b * attenuation,
                );
                if let Some(tile) = world.get_tile(pos) {
                    let stops_sun = Self::tile_blocks_sunlight(tile);
                    if tile.wall_id == 0 && !stops_sun {
                        // Open sky or sunlight-transparent tile (e.g. Glass, Platform) has full daylight
                        light_map.set(pos, sunlight);
                        self.queue.push_back(pos);
                    } else if tile.wall_id == 0 && stops_sun {
                        // Top surface of the ground illuminated by sky
                        light_map.set(pos, sunlight);
                        self.queue.push_back(pos);
                        break; // Stop straight downward sky beam after hitting opaque terrain
                    } else {
                        // Reached background wall or enclosure
                        break;
                    }
                } else {
                    light_map.set(pos, sunlight);
                    self.queue.push_back(pos);
                }
            }
        }

        // 2. Seed active, non-actuated light emitters and emissive liquids (Lava, Shimmer)
        for y in min_y..max_y {
            for x in min_x..max_x {
                let pos = TilePos::new(x, y);
                let Some(tile) = world.get_tile(pos) else {
                    continue;
                };
                let mut seeded = false;

                if tile.is_active() && !tile.is_in_active() {
                    let tile_light = match tile.tile_id {
                        4 => {
                            let style = (tile.frame_y / 22).max(0);
                            let wire_off = tile.frame_x >= 66;
                            let submerged_extinguished = tile.liquid_amount > 0
                                && !crate::light_map::is_torch_waterproof(style);
                            if !wire_off && !submerged_extinguished {
                                Some(crate::light_map::torch_light_color(style))
                            } else {
                                None
                            }
                        }
                        12 => Some(crate::light_map::CRYSTAL_HEART_LIGHT),
                        26 => {
                            if tile.frame_x >= 54 {
                                Some(crate::light_map::CRIMSON_ALTAR_LIGHT)
                            } else {
                                Some(crate::light_map::DEMON_ALTAR_LIGHT)
                            }
                        }
                        31 => {
                            if tile.frame_x >= 36 {
                                Some(crate::light_map::CRIMSON_HEART_LIGHT)
                            } else {
                                Some(crate::light_map::SHADOW_ORB_LIGHT)
                            }
                        }
                        33 if tile.frame_x == 0 => Some(crate::light_map::CANDLE_LIGHT),
                        49 if tile.frame_x < 18 => Some(crate::light_map::WATER_CANDLE_LIGHT),
                        372 if tile.frame_x < 18 => Some(crate::light_map::PEACE_CANDLE_LIGHT),
                        646 if tile.frame_x < 18 => Some(crate::light_map::SHADOW_CANDLE_LIGHT),
                        61 if tile.frame_x == 144
                            || (tile.frame_x >= 144 && tile.frame_x < 162) =>
                        {
                            Some(crate::light_map::JUNGLE_SPORES_LIGHT)
                        }
                        58 => Some(crate::light_map::HELLSTONE_LIGHT),
                        70 => Some(crate::light_map::MUSHROOM_GRASS_LIGHT),
                        77 => Some(crate::light_map::HELLFORGE_LIGHT),
                        107 => Some(crate::light_map::COBALT_ORE_LIGHT),
                        221 => Some(crate::light_map::PALLADIUM_ORE_LIGHT),
                        108 => Some(crate::light_map::MYTHRIL_ORE_LIGHT),
                        222 => Some(crate::light_map::ORICHALCUM_ORE_LIGHT),
                        111 => Some(crate::light_map::ADAMANTITE_ORE_LIGHT),
                        223 => Some(crate::light_map::TITANIUM_ORE_LIGHT),
                        129 => Some(crate::light_map::CRYSTAL_SHARD_LIGHT),
                        211 => Some(crate::light_map::CHLOROPHYTE_ORE_LIGHT),
                        215 if tile.frame_y < 36 => Some(crate::light_map::CAMPFIRE_LIGHT),
                        236 => Some(crate::light_map::LIFE_FRUIT_LIGHT),
                        238 => Some(crate::light_map::PLANTERA_BULB_LIGHT),
                        597 => Some(crate::light_map::PYLON_LIGHT),
                        _ => None,
                    };
                    if let Some(color) = tile_light {
                        light_map.set(pos, light_map.get(pos).component_max(color));
                        seeded = true;
                    } else if !matches!(
                        tile.tile_id,
                        4 | 12
                            | 26
                            | 31
                            | 33
                            | 49
                            | 58
                            | 61
                            | 70
                            | 77
                            | 107
                            | 108
                            | 111
                            | 129
                            | 211
                            | 215
                            | 221
                            | 222
                            | 223
                            | 236
                            | 238
                            | 372
                            | 597
                            | 646
                    ) {
                        if let Some(props) =
                            registry.get(terraria_core::prelude::TileId(tile.tile_id))
                        {
                            if props.light_emission.r > 0
                                || props.light_emission.g > 0
                                || props.light_emission.b > 0
                            {
                                let emitter_color = LightColor::new(
                                    props.light_emission.r as f32 / 255.0,
                                    props.light_emission.g as f32 / 255.0,
                                    props.light_emission.b as f32 / 255.0,
                                );
                                light_map.set(pos, light_map.get(pos).component_max(emitter_color));
                                seeded = true;
                            }
                        }
                    }
                }

                let (liquid_kind, liquid_amount) = tile.liquid();
                if liquid_amount > 0 && !tile.is_solid() {
                    let liquid_color = match liquid_kind {
                        terraria_core::types::LiquidType::Lava => {
                            Some(LightColor::new(0.70, 0.32, 0.10))
                        }
                        terraria_core::types::LiquidType::Shimmer => {
                            Some(LightColor::new(0.55, 0.52, 0.68))
                        }
                        terraria_core::types::LiquidType::Honey => {
                            Some(crate::light_map::HONEY_LIGHT)
                        }
                        _ => None,
                    };
                    if let Some(color) = liquid_color {
                        light_map.set(pos, light_map.get(pos).component_max(color));
                        seeded = true;
                    }
                }

                if seeded {
                    self.queue.push_back(pos);
                }
            }
        }

        for &(pos, color) in sources {
            if light_map.in_bounds(pos) {
                light_map.set(pos, light_map.get(pos).component_max(color));
                self.queue.push_back(pos);
            }
        }
        for (pos, color) in self.dynamic_lights.drain(..) {
            if light_map.in_bounds(pos) {
                light_map.set(pos, light_map.get(pos).component_max(color));
                self.queue.push_back(pos);
            }
        }

        // 3. BFS flood-fill propagation with authentic Terraria 1.4.5.0 per-channel RGB optical decay
        const LIGHT_THRESHOLD: f32 = 0.04;

        let neighbors = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        while let Some(current_pos) = self.queue.pop_front() {
            let current_light = light_map.get(current_pos);
            if current_light.max_component() < LIGHT_THRESHOLD {
                continue;
            }

            for &(dx, dy) in &neighbors {
                let npos = TilePos::new(current_pos.x + dx, current_pos.y + dy);
                if !light_map.in_bounds(npos) {
                    continue;
                }

                let (decay_r, decay_g, decay_b) = if let Some(ntile) = world.get_tile(npos) {
                    if Self::tile_blocks_light(ntile, registry) {
                        let d = if matches!(ntile.tile_id, 481..=483) {
                            crate::light_map::DECAY_CRACKED_BRICK
                        } else {
                            crate::light_map::DECAY_SOLID
                        };
                        (d, d, d)
                    } else if ntile.liquid_amount > 0 {
                        match ntile.liquid().0 {
                            terraria_core::types::LiquidType::Honey => {
                                crate::light_map::DECAY_HONEY_RGB
                            }
                            _ => crate::light_map::DECAY_WATER_RGB,
                        }
                    } else {
                        (
                            crate::light_map::DECAY_AIR,
                            crate::light_map::DECAY_AIR,
                            crate::light_map::DECAY_AIR,
                        )
                    }
                } else {
                    (
                        crate::light_map::DECAY_AIR,
                        crate::light_map::DECAY_AIR,
                        crate::light_map::DECAY_AIR,
                    )
                };

                let target_light = LightColor::new(
                    (current_light.r * decay_r).min(1.0),
                    (current_light.g * decay_g).min(1.0),
                    (current_light.b * decay_b).min(1.0),
                );

                let existing = light_map.get(npos);
                if target_light.r > existing.r + 0.015
                    || target_light.g > existing.g + 0.015
                    || target_light.b > existing.b + 0.015
                {
                    light_map.set(npos, existing.component_max(target_light));
                    self.queue.push_back(npos);
                }
            }
        }

        // 4. Illuminant Coating: fullbright blocks and walls always receive full brightness
        // without acting as flood-fill light emitters onto neighboring dark cells.
        for y in min_y..max_y {
            for x in min_x..max_x {
                let pos = TilePos::new(x, y);
                if let Some(tile) = world.get_tile(pos) {
                    if (tile.is_active() && tile.fullbright_block())
                        || (tile.wall_id != 0 && tile.fullbright_wall())
                    {
                        light_map.set(pos, LightColor::WHITE);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::prelude::TileId;
    use terraria_world::prelude::Tile;

    #[test]
    fn shadow_candle_emits_dim_cyan_underwater_and_switching_off_removes_the_light() {
        let world = WorldMap::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let mut tile = Tile::EMPTY;
                tile.wall_id = 4;
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let pos = TilePos::new(16, 16);
        let mut candle = world.get_tile(pos).unwrap();
        candle.set_active(true);
        candle.tile_id = 646;
        candle.frame_x = 0;
        candle.frame_y = 0;
        candle.liquid_amount = 255;
        candle.liquid_type = 1;
        world.set_tile(pos, candle);
        let registry = TileRegistry::new();
        let mut map = LightMap::new(TilePos::new(0, 0), 32, 32);
        let mut propagator = LightPropagator::new();
        propagator.compute_lighting(&world, &registry, &mut map);
        assert_eq!(map.get(pos), crate::light_map::SHADOW_CANDLE_LIGHT);
        let neighbor = map.get(TilePos::new(17, 16));
        assert!(neighbor.b > neighbor.g && neighbor.g > neighbor.r && neighbor.b > 0.25);
        assert!(terraria_world::scene_effects::toggle_shadow_candle(
            &world, pos
        ));
        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));
    }

    #[test]
    fn temporary_lights_propagate_and_disappear_without_changing_tiles() {
        let world = WorldMap::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let mut tile = Tile::EMPTY;
                tile.wall_id = 1;
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        let mut map = LightMap::new(TilePos::new(0, 0), 32, 32);
        let mut propagator = LightPropagator::new();
        propagator.compute_lighting_with_sources(
            &world,
            &TileRegistry::new(),
            &mut map,
            &[(TilePos::new(16, 16), LightColor::new(0.7, 0.5, 0.8))],
        );
        assert!(map.get(TilePos::new(17, 16)).b > 0.6);
        propagator.compute_lighting(&world, &TileRegistry::new(), &mut map);
        assert_eq!(map.get(TilePos::new(16, 16)), LightColor::BLACK);
        assert!(!world.get_tile(TilePos::new(16, 16)).unwrap().is_active());
    }

    #[test]
    fn sky_is_occluded_above_viewport_and_daylight_changes_at_night() {
        let world = WorldMap::new(32, 100);
        for x in 0..32 {
            let mut tile = Tile::EMPTY;
            tile.set_active(true);
            tile.tile_id = 1;
            world.set_tile(TilePos::new(x, 30), tile);
        }
        let mut map = LightMap::new(TilePos::new(0, 50), 32, 30);
        let mut propagator = LightPropagator::new();
        let registry = TileRegistry::new();
        let day = LightingEnvironment {
            surface: 40,
            daylight: LightColor::WHITE,
        };
        propagator.compute_with_environment(&world, &registry, &mut map, &[], day);
        assert_eq!(map.get(TilePos::new(16, 60)), LightColor::BLACK);
        for x in 0..32 {
            world.set_tile(TilePos::new(x, 30), Tile::EMPTY);
        }
        propagator.compute_with_environment(&world, &registry, &mut map, &[], day);
        let exposed = map.get(TilePos::new(16, 60)).r;
        assert!(exposed > 0.4);
        propagator.compute_with_environment(
            &world,
            &registry,
            &mut map,
            &[],
            LightingEnvironment {
                surface: 40,
                daylight: LightColor::new(0.08, 0.08, 0.12),
            },
        );
        assert!(map.get(TilePos::new(16, 60)).r < exposed * 0.2);
    }

    #[test]
    fn test_torch_light_propagation() {
        let world = WorldMap::new(50, 50);
        let registry = TileRegistry::new();
        let mut light_map = LightMap::new(TilePos::new(0, 0), 50, 50);
        let mut propagator = LightPropagator::new();

        // Enclose area with walls so sky rays don't penetrate
        for x in 0..50 {
            for y in 0..50 {
                let mut t = Tile::EMPTY;
                t.wall_id = 1;
                world.set_tile(TilePos::new(x, y), t);
            }
        }

        // Place a torch at (25, 25)
        let torch_pos = TilePos::new(25, 25);
        let mut torch_tile = Tile::EMPTY;
        torch_tile.set_active(true);
        torch_tile.tile_id = TileId::TORCH.0;
        torch_tile.wall_id = 1;
        world.set_tile(torch_pos, torch_tile);

        propagator.compute_lighting(&world, &registry, &mut light_map);

        let center_light = light_map.get(torch_pos);
        assert!(
            center_light.r > 0.9,
            "Torch should emit bright light at center"
        );

        // Light should propagate outward to neighbors
        let neighbor_light = light_map.get(TilePos::new(26, 25));
        assert!(
            neighbor_light.r > 0.7,
            "Neighbor should receive diffused light"
        );
        assert!(
            neighbor_light.r < center_light.r,
            "Light should decay with distance"
        );
    }

    fn enclosed_world(width: usize, height: usize) -> WorldMap {
        let world = WorldMap::new(width, height);
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                let mut tile = Tile::EMPTY;
                tile.wall_id = 1;
                world.set_tile(TilePos::new(x, y), tile);
            }
        }
        world
    }

    #[test]
    fn actuated_emitters_do_not_emit_light() {
        let world = enclosed_world(24, 24);
        let registry = TileRegistry::new();
        let mut map = LightMap::new(TilePos::new(0, 0), 24, 24);
        let mut propagator = LightPropagator::new();

        let torch_pos = TilePos::new(8, 12);
        let mut torch = world.get_tile(torch_pos).unwrap();
        torch.set_active(true);
        torch.set_in_active(true);
        torch.tile_id = TileId::TORCH.0;
        torch.frame_x = 0;
        torch.frame_y = 0;
        world.set_tile(torch_pos, torch);

        let candle_pos = TilePos::new(16, 12);
        let mut candle = world.get_tile(candle_pos).unwrap();
        candle.set_active(true);
        candle.set_in_active(true);
        candle.tile_id = 646;
        candle.frame_x = 0;
        candle.frame_y = 0;
        world.set_tile(candle_pos, candle);

        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));

        torch.set_in_active(false);
        candle.set_in_active(false);
        world.set_tile(torch_pos, torch);
        world.set_tile(candle_pos, candle);

        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.get(torch_pos).r > 0.9);

        // Re-actuate the torch alone so we assert exact unblended SHADOW_CANDLE_LIGHT.
        torch.set_in_active(true);
        world.set_tile(torch_pos, torch);
        propagator.compute_lighting(&world, &registry, &mut map);
        assert_eq!(map.get(candle_pos), crate::light_map::SHADOW_CANDLE_LIGHT);
    }

    #[test]
    fn wire_off_and_submerged_default_torch_do_not_emit_light() {
        let world = enclosed_world(24, 24);
        let registry = TileRegistry::new();
        let mut map = LightMap::new(TilePos::new(0, 0), 24, 24);
        let mut propagator = LightPropagator::new();

        let pos = TilePos::new(12, 12);
        let mut wire_off = world.get_tile(pos).unwrap();
        wire_off.set_active(true);
        wire_off.tile_id = TileId::TORCH.0;
        wire_off.frame_x = 66;
        wire_off.frame_y = 0;
        world.set_tile(pos, wire_off);

        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));

        let mut submerged = wire_off;
        submerged.frame_x = 0;
        submerged.liquid_amount = 255;
        submerged.liquid_type = 1;
        world.set_tile(pos, submerged);

        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));

        submerged.liquid_amount = 0;
        submerged.liquid_type = 0;
        world.set_tile(pos, submerged);

        propagator.compute_lighting(&world, &registry, &mut map);
        assert_eq!(map.get(pos).r, 1.0);
    }

    #[test]
    fn candles_emit_distinct_lit_colors_and_respect_off_frames() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();

        for (tile_id, expected, underwater) in [
            (49u16, crate::light_map::WATER_CANDLE_LIGHT, true),
            (372u16, crate::light_map::PEACE_CANDLE_LIGHT, false),
            (33u16, crate::light_map::CANDLE_LIGHT, false),
            (646u16, crate::light_map::SHADOW_CANDLE_LIGHT, true),
        ] {
            let world = enclosed_world(16, 16);
            let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
            let pos = TilePos::new(8, 8);
            let mut tile = world.get_tile(pos).unwrap();
            tile.set_active(true);
            tile.tile_id = tile_id;
            tile.frame_x = 0;
            tile.frame_y = 0;
            if underwater {
                tile.liquid_amount = 255;
                tile.liquid_type = 1;
            }
            world.set_tile(pos, tile);

            propagator.compute_lighting(&world, &registry, &mut map);
            assert_eq!(map.get(pos), expected, "lit candle {tile_id}");

            tile.frame_x = 18;
            world.set_tile(pos, tile);
            propagator.compute_lighting(&world, &registry, &mut map);
            assert!(
                map.values.iter().all(|c| *c == LightColor::BLACK),
                "unlit candle {tile_id}"
            );
        }
    }

    #[test]
    fn water_attenuates_light_faster_than_air_and_slower_than_solid() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let source = TilePos::new(8, 8);
        let probe = TilePos::new(9, 8);

        let mut measure_neighbor = |neighbor_tile: Tile| {
            let world = enclosed_world(20, 16);
            let mut torch = world.get_tile(source).unwrap();
            torch.set_active(true);
            torch.tile_id = TileId::TORCH.0;
            torch.frame_x = 0;
            torch.frame_y = 0;
            world.set_tile(source, torch);
            world.set_tile(probe, neighbor_tile);

            let mut map = LightMap::new(TilePos::new(0, 0), 20, 16);
            propagator.compute_lighting(&world, &registry, &mut map);
            map.get(probe).r
        };

        let mut air = Tile::EMPTY;
        air.wall_id = 1;
        let mut water = air;
        water.liquid_amount = 255;
        water.liquid_type = 1;
        let mut solid = air;
        solid.set_active(true);
        solid.tile_id = 1;

        let air_r = measure_neighbor(air);
        let water_r = measure_neighbor(water);
        let solid_r = measure_neighbor(solid);

        assert!((air_r - crate::light_map::DECAY_AIR).abs() < 1e-5);
        assert!((water_r - crate::light_map::DECAY_WATER_RGB.0).abs() < 1e-5);
        assert!((solid_r - crate::light_map::DECAY_SOLID).abs() < 1e-5);
        assert!(solid_r < water_r && water_r < air_r);
    }

    #[test]
    fn lava_shimmer_and_honey_emit_self_lit_glow_while_water_does_not() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let pos = TilePos::new(8, 8);
        let neighbor = TilePos::new(9, 8);

        // Water (liquid_type 1) does not emit light.
        let water_world = enclosed_world(16, 16);
        let mut water = water_world.get_tile(pos).unwrap();
        water.liquid_type = 1;
        water.liquid_amount = 255;
        water_world.set_tile(pos, water);

        let mut water_map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&water_world, &registry, &mut water_map);
        assert!(water_map.values.iter().all(|c| *c == LightColor::BLACK));

        // Honey (liquid_type 3) emits warm amber/gold glow and propagates outward.
        let honey_world = enclosed_world(16, 16);
        let mut honey = honey_world.get_tile(pos).unwrap();
        honey.liquid_type = 3;
        honey.liquid_amount = 255;
        honey_world.set_tile(pos, honey);

        let mut honey_map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&honey_world, &registry, &mut honey_map);
        let honey_center = honey_map.get(pos);
        let honey_next = honey_map.get(neighbor);
        assert_eq!(honey_center, crate::light_map::HONEY_LIGHT);
        assert!(honey_center.r > honey_center.g && honey_center.g > honey_center.b);
        assert!(honey_next.r > honey_next.b && honey_next.g > honey_next.b);

        // Lava (liquid_type 2) emits warm orange/red glow and propagates outward.
        let lava_world = enclosed_world(16, 16);
        let mut lava = lava_world.get_tile(pos).unwrap();
        lava.liquid_type = 2;
        lava.liquid_amount = 255;
        lava_world.set_tile(pos, lava);

        let mut lava_map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&lava_world, &registry, &mut lava_map);
        let lava_center = lava_map.get(pos);
        let lava_next = lava_map.get(neighbor);
        assert_eq!(lava_center, LightColor::new(0.70, 0.32, 0.10));
        assert!(lava_next.r > lava_next.g && lava_next.g > lava_next.b && lava_next.r > 0.5);

        // Shimmer (liquid_type 4) emits soft purple/cyan glow and propagates outward.
        let shimmer_world = enclosed_world(16, 16);
        let mut shimmer = shimmer_world.get_tile(pos).unwrap();
        shimmer.liquid_type = 4;
        shimmer.liquid_amount = 255;
        shimmer_world.set_tile(pos, shimmer);

        let mut shimmer_map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&shimmer_world, &registry, &mut shimmer_map);
        let shimmer_center = shimmer_map.get(pos);
        let shimmer_next = shimmer_map.get(neighbor);
        assert_eq!(shimmer_center, LightColor::new(0.55, 0.52, 0.68));
        assert!(shimmer_next.b > shimmer_next.r && shimmer_next.b > 0.55);

        // Solid tiles overlapping liquid do not emit liquid glow.
        lava.set_active(true);
        lava.tile_id = 1;
        lava_world.set_tile(pos, lava);
        propagator.compute_lighting(&lava_world, &registry, &mut lava_map);
        assert!(lava_map.values.iter().all(|c| *c == LightColor::BLACK));
    }

    #[test]
    fn jungle_spores_emit_soft_chartreuse_glow_while_normal_jungle_plants_do_not() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let pos = TilePos::new(8, 8);
        let neighbor = TilePos::new(9, 8);

        // Normal jungle plants (style 0..7, e.g. frame_x = 0) do not emit light
        let world = enclosed_world(16, 16);
        let mut foliage = world.get_tile(pos).unwrap();
        foliage.set_active(true);
        foliage.tile_id = 61; // JUNGLE_PLANTS
        foliage.frame_x = 0;
        foliage.frame_y = 0;
        world.set_tile(pos, foliage);

        let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));

        // Jungle Spores (style 8, frame_x = 144) emit chartreuse glow
        foliage.frame_x = 144;
        world.set_tile(pos, foliage);

        propagator.compute_lighting(&world, &registry, &mut map);
        let spores_center = map.get(pos);
        let spores_next = map.get(neighbor);
        assert_eq!(spores_center, crate::light_map::JUNGLE_SPORES_LIGHT);
        assert!(spores_center.g > spores_center.r && spores_center.r > 0.3);
        assert!(spores_next.g > spores_next.r && spores_next.g > 0.6);

        // Actuated Jungle Spores do not emit light
        foliage.set_in_active(true);
        world.set_tile(pos, foliage);
        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));
    }

    #[test]
    fn hellstone_hellforge_and_hardmode_ores_emit_correct_shimmer() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let pos = TilePos::new(8, 8);
        let neighbor = TilePos::new(9, 8);

        let test_cases = [
            (58, crate::light_map::HELLSTONE_LIGHT),
            (77, crate::light_map::HELLFORGE_LIGHT),
            (107, crate::light_map::COBALT_ORE_LIGHT),
            (221, crate::light_map::PALLADIUM_ORE_LIGHT),
            (108, crate::light_map::MYTHRIL_ORE_LIGHT),
            (222, crate::light_map::ORICHALCUM_ORE_LIGHT),
            (111, crate::light_map::ADAMANTITE_ORE_LIGHT),
            (223, crate::light_map::TITANIUM_ORE_LIGHT),
        ];

        for (tile_id, expected_color) in test_cases {
            let world = enclosed_world(16, 16);
            let mut tile = world.get_tile(pos).unwrap();
            tile.set_active(true);
            tile.tile_id = tile_id;
            world.set_tile(pos, tile);

            let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
            propagator.compute_lighting(&world, &registry, &mut map);
            let center = map.get(pos);
            let n_light = map.get(neighbor);

            assert_eq!(
                center, expected_color,
                "Tile {tile_id} center color mismatch"
            );
            assert!(
                n_light.max_component() > 0.0,
                "Tile {tile_id} failed to propagate light to neighbor"
            );

            // Actuated tile does not emit light
            tile.set_in_active(true);
            world.set_tile(pos, tile);
            propagator.compute_lighting(&world, &registry, &mut map);
            assert!(
                map.values.iter().all(|c| *c == LightColor::BLACK),
                "Actuated tile {tile_id} must not emit light"
            );
        }
    }

    #[test]
    fn rgb_water_honey_and_cracked_dungeon_brick_decay_match_v1450() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let source = TilePos::new(8, 8);
        let probe = TilePos::new(9, 8);

        let mut measure = |neighbor_tile: Tile| {
            let world = enclosed_world(20, 16);
            world.set_tile(probe, neighbor_tile);
            let mut map = LightMap::new(TilePos::new(0, 0), 20, 16);
            propagator.compute_lighting_with_sources(
                &world,
                &registry,
                &mut map,
                &[(source, LightColor::WHITE)],
            );
            map.get(probe)
        };

        // Water shifts white light toward cyan-blue (B > G > R)
        let mut water = Tile::EMPTY;
        water.wall_id = 1;
        water.set_liquid(terraria_core::types::LiquidType::Water, 255);
        let w = measure(water);
        assert!((w.r - 0.8008).abs() < 1e-4, "water r={}", w.r);
        assert!((w.g - 0.8736).abs() < 1e-4, "water g={}", w.g);
        assert!((w.b - 0.92365).abs() < 1e-4, "water b={}", w.b);
        assert!(w.b > w.g && w.g > w.r);

        // Honey shifts white light toward warm amber (R > G > B)
        let mut honey = Tile::EMPTY;
        honey.wall_id = 1;
        honey.set_liquid(terraria_core::types::LiquidType::Honey, 255);
        let h = measure(honey);
        assert!((h.r - 0.6825).abs() < 1e-4, "honey r={}", h.r);
        assert!((h.g - 0.6370).abs() < 1e-4, "honey g={}", h.g);
        assert!((h.b - 0.5460).abs() < 1e-4, "honey b={}", h.b);
        assert!(h.r > h.g && h.g > h.b);

        // Cracked Dungeon Bricks (481..=483) decay at 0.80 instead of normal solid 0.56
        for cracked_id in [481u16, 482, 483] {
            let mut cracked = Tile::EMPTY;
            cracked.wall_id = 1;
            cracked.set_active(true);
            cracked.tile_id = cracked_id;
            let c = measure(cracked);
            assert!(
                (c.r - 0.80).abs() < 1e-4,
                "cracked brick {cracked_id} decay={}",
                c.r
            );
        }
    }

    #[test]
    fn all_24_colored_torch_styles_and_waterproof_rules() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let pos = TilePos::new(8, 8);

        for style in 0i16..24 {
            let expected = crate::light_map::torch_light_color(style);
            assert!(expected.r >= 0.0 && expected.r <= 1.0);
            assert!(expected.g >= 0.0 && expected.g <= 1.0);
            assert!(expected.b >= 0.0 && expected.b <= 1.0);

            // Dry torch emits its exact style color
            let world = enclosed_world(16, 16);
            let mut torch = world.get_tile(pos).unwrap();
            torch.set_active(true);
            torch.tile_id = TileId::TORCH.0;
            torch.frame_x = 0;
            torch.frame_y = style * 22;
            world.set_tile(pos, torch);

            let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
            propagator.compute_lighting(&world, &registry, &mut map);
            assert_eq!(map.get(pos), expected, "dry torch style {style}");

            // Submerged torch: waterproof styles (8, 11, 17, 23) stay lit; others extinguish
            torch.set_liquid(terraria_core::types::LiquidType::Water, 255);
            world.set_tile(pos, torch);
            propagator.compute_lighting(&world, &registry, &mut map);
            if matches!(style, 8 | 11 | 17 | 23) {
                assert_eq!(
                    map.get(pos),
                    expected,
                    "waterproof torch style {style} must stay lit underwater"
                );
            } else {
                assert_eq!(
                    map.get(pos),
                    LightColor::BLACK,
                    "non-waterproof torch style {style} must extinguish underwater"
                );
            }
        }

        // Verify Blue torch (style 1) clamps B = 1.3 -> 1.0
        let blue = crate::light_map::torch_light_color(1);
        assert_eq!(blue, LightColor::new(0.0, 0.1, 1.0));
    }

    #[test]
    fn illuminant_coating_forces_fullbright_on_blocks_and_walls_without_bleeding() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let pos = TilePos::new(8, 8);
        let neighbor = TilePos::new(9, 8);

        // Fullbright block in pitch-black room
        let world = enclosed_world(16, 16);
        let mut block = world.get_tile(pos).unwrap();
        block.set_active(true);
        block.tile_id = 1;
        block.set_fullbright_block(true);
        world.set_tile(pos, block);

        let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&world, &registry, &mut map);
        assert_eq!(map.get(pos), LightColor::WHITE);
        assert_eq!(map.get(neighbor), LightColor::BLACK);

        // Fullbright wall in pitch-black room
        let world2 = enclosed_world(16, 16);
        let mut walled = world2.get_tile(pos).unwrap();
        walled.wall_id = 4;
        walled.set_fullbright_wall(true);
        world2.set_tile(pos, walled);

        propagator.compute_lighting(&world2, &registry, &mut map);
        assert_eq!(map.get(pos), LightColor::WHITE);
        assert_eq!(map.get(neighbor), LightColor::BLACK);
    }

    #[test]
    fn iconic_world_emitters_and_campfire_toggle_emit_expected_light() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();
        let pos = TilePos::new(8, 8);

        let cases = [
            (12u16, 0i16, 0i16, crate::light_map::CRYSTAL_HEART_LIGHT),
            (70, 0, 0, crate::light_map::MUSHROOM_GRASS_LIGHT),
            (236, 0, 0, crate::light_map::LIFE_FRUIT_LIGHT),
            (238, 0, 0, crate::light_map::PLANTERA_BULB_LIGHT),
            (211, 0, 0, crate::light_map::CHLOROPHYTE_ORE_LIGHT),
            (129, 0, 0, crate::light_map::CRYSTAL_SHARD_LIGHT),
            (31, 0, 0, crate::light_map::SHADOW_ORB_LIGHT),
            (31, 36, 0, crate::light_map::CRIMSON_HEART_LIGHT),
            (26, 0, 0, crate::light_map::DEMON_ALTAR_LIGHT),
            (26, 54, 0, crate::light_map::CRIMSON_ALTAR_LIGHT),
            (215, 0, 0, crate::light_map::CAMPFIRE_LIGHT),
            (597, 0, 0, crate::light_map::PYLON_LIGHT),
        ];

        for (tile_id, fx, fy, expected) in cases {
            let world = enclosed_world(16, 16);
            let mut tile = world.get_tile(pos).unwrap();
            tile.set_active(true);
            tile.tile_id = tile_id;
            tile.frame_x = fx;
            tile.frame_y = fy;
            world.set_tile(pos, tile);

            let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
            propagator.compute_lighting(&world, &registry, &mut map);
            assert_eq!(map.get(pos), expected, "emitter tile {tile_id} ({fx},{fy})");
        }

        // Extinguished Campfire (frame_y >= 36) emits no light
        let world = enclosed_world(16, 16);
        let mut campfire = world.get_tile(pos).unwrap();
        campfire.set_active(true);
        campfire.tile_id = 215;
        campfire.frame_x = 0;
        campfire.frame_y = 36;
        world.set_tile(pos, campfire);

        let mut map = LightMap::new(TilePos::new(0, 0), 16, 16);
        propagator.compute_lighting(&world, &registry, &mut map);
        assert!(map.values.iter().all(|c| *c == LightColor::BLACK));
    }

    #[test]
    fn tile_flags_block_light_and_sunlight_and_dynamic_lights_propagate_and_drain() {
        let registry = TileRegistry::new();
        let mut propagator = LightPropagator::new();

        // 1. Glass roof (Tile 54: SOLID, !BLOCK_LIGHT, !NO_SUN_LIGHT) passes sunlight straight down
        // both in-viewport and above-viewport, while Stone roof (Tile 1: NO_SUN_LIGHT) occludes it.
        let env = LightingEnvironment {
            surface: 100,
            daylight: LightColor::WHITE,
        };
        let glass_sky = WorldMap::new(20, 30);
        let stone_sky = WorldMap::new(20, 30);
        for x in 0..20 {
            let mut glass_tile = Tile::EMPTY;
            glass_tile.set_active(true);
            glass_tile.tile_id = 54;
            glass_sky.set_tile(TilePos::new(x, 4), glass_tile);

            let mut stone_tile = Tile::EMPTY;
            stone_tile.set_active(true);
            stone_tile.tile_id = 1;
            stone_sky.set_tile(TilePos::new(x, 4), stone_tile);
        }
        // In-viewport check (y=0..20): Glass admits direct sunlight at y=12; Stone stops beam at y=4
        let mut sky_map = LightMap::new(TilePos::new(0, 0), 20, 20);
        propagator.compute_with_environment(&glass_sky, &registry, &mut sky_map, &[], env);
        assert_eq!(
            sky_map.get(TilePos::new(10, 12)),
            LightColor::WHITE,
            "Glass ceiling must let direct sky sunlight pass through"
        );
        propagator.compute_with_environment(&stone_sky, &registry, &mut sky_map, &[], env);
        assert!(
            sky_map.get(TilePos::new(10, 12)).r < 0.6,
            "Stone ceiling must occlude direct sunlight below"
        );
        // Above-viewport check (viewport starts at y=10, roof is above at y=4)
        let mut sub_map = LightMap::new(TilePos::new(0, 10), 20, 16);
        propagator.compute_with_environment(&glass_sky, &registry, &mut sub_map, &[], env);
        assert_eq!(sub_map.get(TilePos::new(10, 15)), LightColor::WHITE);
        propagator.compute_with_environment(&stone_sky, &registry, &mut sub_map, &[], env);
        assert_eq!(sub_map.get(TilePos::new(10, 15)), LightColor::BLACK);

        // 2. Glass (54) attenuates BFS light at DECAY_AIR (0.91), while Cobweb (51: !SOLID, BLOCK_LIGHT)
        // and Stone (1) attenuate at DECAY_SOLID (0.56).
        let world = enclosed_world(20, 16);
        let source = TilePos::new(8, 8);
        let glass_pos = TilePos::new(9, 8);
        let web_pos = TilePos::new(7, 8);

        let mut glass = world.get_tile(glass_pos).unwrap();
        glass.set_active(true);
        glass.tile_id = 54;
        world.set_tile(glass_pos, glass);

        let mut web = world.get_tile(web_pos).unwrap();
        web.set_active(true);
        web.tile_id = 51;
        world.set_tile(web_pos, web);

        let mut map = LightMap::new(TilePos::new(0, 0), 20, 16);
        propagator.add_dynamic_light(source, [1.2, 0.5, 0.25]);
        propagator.compute_lighting(&world, &registry, &mut map);

        // Clamped dynamic light at source + expected neighbor attenuation
        assert_eq!(map.get(source), LightColor::new(1.0, 0.5, 0.25));
        assert!(
            (map.get(glass_pos).r - crate::light_map::DECAY_AIR).abs() < 1e-5,
            "Glass must decay at air rate"
        );
        assert!(
            (map.get(web_pos).r - crate::light_map::DECAY_SOLID).abs() < 1e-5,
            "Cobweb (BLOCK_LIGHT) must decay at solid rate"
        );

        // Next frame drains dynamic lights so stale projectile lights disappear automatically
        propagator.compute_lighting(&world, &registry, &mut map);
        assert_eq!(map.get(source), LightColor::BLACK);

        // Direct LightMap::add_dynamic_light component-max blends cleanly
        map.add_dynamic_light(source, [0.3, 0.8, 0.2]);
        map.add_dynamic_light(source, [0.9, 0.1, 0.6]);
        assert_eq!(map.get(source), LightColor::new(0.9, 0.8, 0.6));
    }
}
