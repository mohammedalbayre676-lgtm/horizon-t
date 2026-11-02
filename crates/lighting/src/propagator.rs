//! Asynchronous / parallel BFS light propagation system.

use crate::light_map::{LightColor, LightMap};
use std::collections::VecDeque;
use terraria_core::prelude::TilePos;
use terraria_world::prelude::{TileRegistry, WorldMap};

pub struct LightPropagator {
    queue: VecDeque<TilePos>,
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
        light_map.values.fill(LightColor::BLACK);

        let min_x = light_map.min_tile.x;
        let max_x = min_x + light_map.width as i32;
        let min_y = light_map.min_tile.y;
        let max_y = min_y + light_map.height as i32;

        // 1. Seed sunlight from sky down to the first solid obstacles
        for x in min_x..max_x {
            for y in min_y..max_y {
                let pos = TilePos::new(x, y);
                if let Some(tile) = world.get_tile(pos) {
                    if tile.wall_id == 0 && !tile.is_solid() {
                        // Open sky has full daylight
                        light_map.set(pos, LightColor::WHITE);
                        self.queue.push_back(pos);
                    } else if tile.wall_id == 0 && tile.is_solid() {
                        // Top surface of the ground illuminated by sky
                        light_map.set(pos, LightColor::WHITE);
                        self.queue.push_back(pos);
                        break; // Stop straight downward sky beam after hitting solid terrain
                    } else {
                        // Reached background wall or enclosure
                        break;
                    }
                } else {
                    light_map.set(pos, LightColor::WHITE);
                    self.queue.push_back(pos);
                }
            }
        }

        // 2. Seed active light emitters (e.g., torches, ores, lamps)
        for y in min_y..max_y {
            for x in min_x..max_x {
                let pos = TilePos::new(x, y);
                if let Some(tile) = world.get_tile(pos) {
                    if tile.is_active() {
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
                                let existing = light_map.get(pos);
                                light_map.set(pos, existing.component_max(emitter_color));
                                self.queue.push_back(pos);
                            }
                        }
                    }
                }
            }
        }

        // 3. BFS flood-fill propagation with realistic optical decay
        const DECAY_AIR: f32 = 0.92;
        const DECAY_SOLID: f32 = 0.65;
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
                if target_light.r > existing.r + 0.015
                    || target_light.g > existing.g + 0.015
                    || target_light.b > existing.b + 0.015
                {
                    light_map.set(npos, existing.component_max(target_light));
                    self.queue.push_back(npos);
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
}
