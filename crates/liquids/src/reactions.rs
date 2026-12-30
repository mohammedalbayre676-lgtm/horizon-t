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
        (LiquidType::Shimmer, LiquidType::Water)
        | (LiquidType::Water, LiquidType::Shimmer)
        | (LiquidType::Shimmer, LiquidType::Lava)
        | (LiquidType::Lava, LiquidType::Shimmer)
        | (LiquidType::Shimmer, LiquidType::Honey)
        | (LiquidType::Honey, LiquidType::Shimmer) => {
            // Aetherium Block (TileID 659)
            Some(TileId::new(659))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_all_symmetric_liquid_reactions_including_shimmer() {
        let cases = [
            (LiquidType::Water, LiquidType::Lava, Some(56)),
            (LiquidType::Water, LiquidType::Honey, Some(229)),
            (LiquidType::Lava, LiquidType::Honey, Some(230)),
            (LiquidType::Shimmer, LiquidType::Water, Some(659)),
            (LiquidType::Shimmer, LiquidType::Lava, Some(659)),
            (LiquidType::Shimmer, LiquidType::Honey, Some(659)),
        ];
        for (a, b, expected) in cases {
            assert_eq!(resolve_liquid_reaction(a, b), expected.map(TileId::new));
            assert_eq!(resolve_liquid_reaction(b, a), expected.map(TileId::new));
        }
        for kind in [
            LiquidType::None,
            LiquidType::Water,
            LiquidType::Lava,
            LiquidType::Honey,
            LiquidType::Shimmer,
        ] {
            assert_eq!(resolve_liquid_reaction(kind, kind), None);
            assert_eq!(resolve_liquid_reaction(LiquidType::None, kind), None);
            assert_eq!(resolve_liquid_reaction(kind, LiquidType::None), None);
        }
    }
}
