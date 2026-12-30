//! Color mapping for tiles, walls, liquids, and entity palettes.
//!
//! Provides faithful color schemes matching vanilla Terraria aesthetics, including
//! shimmering metallic reflections for precious ores and darker shades for background walls.

use terraria_core::ids::{TileId, WallId};
use terraria_core::types::LiquidType;

/// Determines the RGBA tint color for a foreground tile.
///
/// Features dynamic shimmering animations for metallic ores (Copper, Iron, Silver, Gold).
pub fn get_tile_color(tile_id: TileId, tile_x: i32, tile_y: i32, animation_time: f32) -> [f32; 4] {
    match tile_id {
        // Dirt Block: warm earthy brown
        TileId::DIRT => [0.55, 0.38, 0.24, 1.0],

        // Stone Block: neutral rock gray
        TileId::STONE => [0.50, 0.50, 0.50, 1.0],

        // Grass: vibrant natural green (ID 2 in vanilla Terraria)
        TileId(2) => [0.18, 0.70, 0.25, 1.0],

        // Torch: glowing warm flame yellow-orange
        TileId::TORCH => [1.0, 0.85, 0.30, 1.0],

        // Living Wood / Tree trunk
        TileId::TREE => [0.48, 0.32, 0.18, 1.0],

        // Wood Block & Platforms: natural tan wood grain
        TileId::WOOD_BLOCK | TileId::PLATFORMS => [0.67, 0.48, 0.28, 1.0],

        // Work Bench & Chests
        TileId::WORK_BENCH => [0.62, 0.42, 0.22, 1.0],
        TileId::CHEST => [0.75, 0.55, 0.20, 1.0],

        // Copper Ore: shimmering warm orange/bronze
        TileId::COPPER_ORE => {
            let shimmer = calculate_shimmer(tile_x, tile_y, animation_time, 2.5);
            [0.85 * shimmer, 0.48 * shimmer, 0.28 * shimmer, 1.0]
        }

        // Iron Ore: shimmering metallic silver-slate
        TileId::IRON_ORE => {
            let shimmer = calculate_shimmer(tile_x, tile_y, animation_time, 3.0);
            [0.72 * shimmer, 0.68 * shimmer, 0.65 * shimmer, 1.0]
        }

        // Silver Ore: shimmering brilliant pale silver-cyan
        TileId::SILVER_ORE => {
            let shimmer = calculate_shimmer(tile_x, tile_y, animation_time, 3.5);
            [0.85 * shimmer, 0.90 * shimmer, 0.95 * shimmer, 1.0]
        }

        // Gold Ore: shimmering radiant golden yellow
        TileId::GOLD_ORE => {
            let shimmer = calculate_shimmer(tile_x, tile_y, animation_time, 4.0);
            [0.98 * shimmer, 0.82 * shimmer, 0.18 * shimmer, 1.0]
        }

        // Default / Catalog tile: authentic Terraria 1.4.5.0 MapHelper RGB color across all 753 tiles
        _ => {
            let [r, g, b] = terraria_world::map_colors::tile_map_rgb(tile_id.as_u16());
            [
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
                1.0,
            ]
        }
    }
}

/// Calculates a localized pseudo-random wave shimmer for metallic ores.
#[inline]
fn calculate_shimmer(x: i32, y: i32, time: f32, speed: f32) -> f32 {
    let spatial_offset = (x.wrapping_mul(7) ^ y.wrapping_mul(13)) as f32 * 0.15;
    let wave = (time * speed + spatial_offset).sin();
    0.85 + 0.20 * wave
}

/// Determines the RGBA tint color for background walls (subdued darker shades).
pub fn get_wall_color(wall_id: WallId) -> [f32; 4] {
    match wall_id {
        WallId::NONE => [0.0, 0.0, 0.0, 0.0],
        // Stone Wall: darker cool gray
        WallId::STONE => [0.28, 0.28, 0.28, 1.0],
        // Dirt Wall: darker rich brown
        WallId::DIRT_UNSAFE => [0.32, 0.22, 0.14, 1.0],
        // Wood Wall: darker warm tan
        WallId::WOOD => [0.38, 0.26, 0.15, 1.0],
        // Default / Catalog wall: authentic Terraria 1.4.5.0 MapHelper RGB color across all 367 walls
        _ => {
            let [r, g, b] = terraria_world::map_colors::wall_map_rgb(wall_id.as_u16());
            [
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
                1.0,
            ]
        }
    }
}

/// Determines the RGBA tint color for liquid simulation cells.
pub fn get_liquid_color(liquid_type: LiquidType) -> [f32; 4] {
    match liquid_type {
        LiquidType::None => [0.0, 0.0, 0.0, 0.0],
        LiquidType::Water => [0.12, 0.40, 0.88, 0.70],
        LiquidType::Lava => [0.95, 0.32, 0.05, 0.90],
        LiquidType::Honey => [0.95, 0.75, 0.10, 0.85],
        LiquidType::Shimmer => [0.85, 0.60, 0.95, 0.80],
    }
}

/// Player character palette colors for rendering segmented composite bounding boxes.
pub mod player_colors {
    pub const OUTLINE: [f32; 4] = [0.08, 0.08, 0.12, 1.0];
    pub const HAIR: [f32; 4] = [0.55, 0.28, 0.12, 1.0];
    pub const SKIN: [f32; 4] = [0.95, 0.76, 0.65, 1.0];
    pub const EYE_WHITE: [f32; 4] = [0.98, 0.98, 0.98, 1.0];
    pub const EYE_PUPIL: [f32; 4] = [0.12, 0.18, 0.35, 1.0];
    pub const SHIRT: [f32; 4] = [0.22, 0.48, 0.88, 1.0];
    pub const BELT: [f32; 4] = [0.35, 0.25, 0.15, 1.0];
    pub const PANTS: [f32; 4] = [0.15, 0.22, 0.40, 1.0];
    pub const SHOES: [f32; 4] = [0.35, 0.22, 0.12, 1.0];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_colors() {
        let dirt = get_tile_color(TileId::DIRT, 10, 20, 0.0);
        assert_eq!(dirt, [0.55, 0.38, 0.24, 1.0]);

        let stone = get_tile_color(TileId::STONE, 10, 20, 0.0);
        assert_eq!(stone, [0.50, 0.50, 0.50, 1.0]);

        let grass = get_tile_color(TileId(2), 10, 20, 0.0);
        assert_eq!(grass, [0.18, 0.70, 0.25, 1.0]);

        let gold_t0 = get_tile_color(TileId::GOLD_ORE, 5, 5, 0.0);
        let gold_t1 = get_tile_color(TileId::GOLD_ORE, 5, 5, 1.57);
        assert_ne!(gold_t0, gold_t1, "Gold ore should shimmer over time");
    }

    #[test]
    fn test_wall_and_liquid_colors() {
        let none_wall = get_wall_color(WallId::NONE);
        assert_eq!(none_wall[3], 0.0);

        let dirt_wall = get_wall_color(WallId::DIRT_UNSAFE);
        assert!(dirt_wall[0] > 0.0 && dirt_wall[3] == 1.0);

        let water = get_liquid_color(LiquidType::Water);
        assert!(water[2] > water[0], "Water should be predominantly blue");
    }

    #[test]
    fn test_map_helper_exact_rgb_fallback_for_all_753_tiles_and_367_walls() {
        // Verify Chlorophyte Ore (211), Hellstone (58), Aetherium (659) resolve to exact MapHelper RGB
        for tile_id in [58u16, 111, 211, 421, 659, 752] {
            let [r, g, b] = terraria_world::map_colors::tile_map_rgb(tile_id);
            let actual = get_tile_color(TileId(tile_id), 0, 0, 0.0);
            assert_eq!(
                actual,
                [
                    f32::from(r) / 255.0,
                    f32::from(g) / 255.0,
                    f32::from(b) / 255.0,
                    1.0,
                ],
                "tile {tile_id} must match exact MapHelper RGB"
            );
        }
        // Verify every tile 0..753 produces a finite opaque RGBA color
        for tile_id in 0..753u16 {
            let rgba = get_tile_color(TileId(tile_id), 3, 7, 0.0);
            assert_eq!(rgba[3], 1.0);
            assert!(rgba.iter().all(|c| c.is_finite() && *c >= 0.0));
        }
        // Verify catalog walls match exact MapHelper RGB
        for wall_id in [7u16, 40, 80, 155, 250, 366] {
            let [r, g, b] = terraria_world::map_colors::wall_map_rgb(wall_id);
            let actual = get_wall_color(WallId(wall_id));
            assert_eq!(
                actual,
                [
                    f32::from(r) / 255.0,
                    f32::from(g) / 255.0,
                    f32::from(b) / 255.0,
                    1.0,
                ],
                "wall {wall_id} must match exact MapHelper RGB"
            );
        }
        for wall_id in 1..367u16 {
            let rgba = get_wall_color(WallId(wall_id));
            assert_eq!(rgba[3], 1.0);
            assert!(rgba.iter().all(|c| c.is_finite() && *c >= 0.0));
        }
    }
}
