//! Liquid contact reactions (Obsidian, Honey Block, Crispy Honey, Aetherium).

use terraria_core::prelude::{LiquidType, TileId};

/// Determines the tile created when two liquids come in contact.
pub fn resolve_liquid_reaction(a: LiquidType, b: LiquidType) -> Option<TileId> {
    match (a, b) {
        (LiquidType::Water, LiquidType::Lava) | (LiquidType::Lava, LiquidType::Water) => {
            // Obsidian (TileID 56)
            Some(TileId::new(56))
        }
        (LiquidType::Water, LiquidType::Honey) | (LiquidType::Honey, LiquidType::Water) => {
            // Honey Block (TileID 229)
            Some(TileId::new(229))
        }
        (LiquidType::Lava, LiquidType::Honey) | (LiquidType::Honey, LiquidType::Lava) => {
            // Crispy Honey Block (TileID 230)
            Some(TileId::new(230))
        }
        (LiquidType::Shimmer, LiquidType::Lava) | (LiquidType::Lava, LiquidType::Shimmer) => {
            // Aetherium Block (TileID 659)
            Some(TileId::new(659))
        }
        _ => None,
    }
}
