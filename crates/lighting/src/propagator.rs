//! Asynchronous / parallel BFS light propagation system.

use std::collections::VecDeque;
use terraria_core::prelude::TilePos;
use terraria_world::prelude::{TileRegistry, WorldMap};
use crate::light_map::{LightColor, LightMap};

pub struct LightPropagator {
    queue: VecDeque<TilePos>,
}

impl LightPropagator {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::with_capacity(4096),
        }
    }

    /// Computes lighting across the given LightMap area using WorldMap tile data.
    pub fn compute_lighting(
        &mut self,
        world: &WorldMap,
        registry: &TileRegistry,
        light_map: &mut LightMap,
    ) {
        self.queue.clear();

        // 1. Seed light emitters in the bounds
        let min_x = light_map.min_tile.x;
        let max_x = min_x + light_map.width as i32;
        let min_y = light_map.min_tile.y;
        let max_y = min_y + light_map.height as i32;

        for y in min_y..max_y {
            for x in min_x..max_x {
                let pos = TilePos::new(x, y);
                if let Some(tile) = world.get_tile(pos) {
                    if tile.is_active() {
                        if let Some(props) = registry.get(terraria_core::prelude::TileId(tile.tile_id)) {
                            if props.light_emission.r > 0 || props.light_emission.g > 0 || props.light_emission.b > 0 {
                                let c = LightColor::new(
                                    props.light_emission.r as f32 / 255.0,
                                    props.light_emission.g as f32 / 255.0,
                                    props.light_emission.b as f32 / 255.0,
                                );
                                light_map.set(pos, c);
                                self.queue.push_back(pos);
                            }
                        }
                    }
                }
            }
        }

        // 2. BFS flood-fill propagation
        const DECAY_AIR: f32 = 0.94;
        const DECAY_SOLID: f32 = 0.82;
        const LIGHT_THRESHOLD: f32 = 0.02;

        let neighbors = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
        ];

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

                let decay = if let Some(ntile) = world.get_tile(npos) {
                    if ntile.is_solid() {
                        DECAY_SOLID
                    } else {
                        DECAY_AIR
                    }
                } else {
                    DECAY_AIR
                };

                let target_light = LightColor::new(
                    current_light.r * decay,
                    current_light.g * decay,
                    current_light.b * decay,
                );

                let existing = light_map.get(npos);
                if target_light.r > existing.r + 0.01
                    || target_light.g > existing.g + 0.01
                    || target_light.b > existing.b + 0.01
                {
                    light_map.set(npos, existing.component_max(target_light));
                    self.queue.push_back(npos);
                }
            }
        }
    }
}
