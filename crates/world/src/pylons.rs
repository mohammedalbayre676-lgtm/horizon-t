//! Terraria 1.4.5.0 Teleportation Pylon network (Tile `597`).
//!
//! Supports all 9 Pylon variants (`Forest`, `Jungle`, `Hallow`, `Cavern`, `Ocean`,
//! `Desert`, `Snow`, `Mushroom`, `Universal`), 1-per-kind-per-world placement validation,
//! and authentic teleportation checks (matching biome, `>= 2` nearby housed Town NPCs
//! on both ends unless Universal, and no active boss or invasion).

use crate::biome::BiomeType;
use crate::tile::Tile;
use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::{ItemId, TilePos};
use terraria_core::types::SlopeType;

/// Tile ID for Teleportation Pylons in Terraria 1.4.5.0.
pub const TILE_TELEPORTATION_PYLON: u16 = 597;

/// All 9 Teleportation Pylon types in Terraria 1.4.5.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PylonKind {
    Forest,
    Jungle,
    Hallow,
    Cavern,
    Ocean,
    Desert,
    Snow,
    Mushroom,
    Universal,
}

impl PylonKind {
    /// Complete ordered list of all 9 Pylon variants matching `Tile 597` style indices `0..=8`.
    pub const ALL: [Self; 9] = [
        Self::Forest,
        Self::Jungle,
        Self::Hallow,
        Self::Cavern,
        Self::Ocean,
        Self::Desert,
        Self::Snow,
        Self::Mushroom,
        Self::Universal,
    ];

    /// Authentic Terraria `Tile 597` horizontal style index (`frame_x / 54`).
    #[inline]
    pub const fn style_index(self) -> u16 {
        match self {
            Self::Forest => 0,
            Self::Jungle => 1,
            Self::Hallow => 2,
            Self::Cavern => 3,
            Self::Ocean => 4,
            Self::Desert => 5,
            Self::Snow => 6,
            Self::Mushroom => 7,
            Self::Universal => 8,
        }
    }

    /// Resolves a `PylonKind` from its `Tile 597` horizontal style index (`0..=8`).
    #[inline]
    pub const fn from_style_index(style: u16) -> Option<Self> {
        match style {
            0 => Some(Self::Forest),
            1 => Some(Self::Jungle),
            2 => Some(Self::Hallow),
            3 => Some(Self::Cavern),
            4 => Some(Self::Ocean),
            5 => Some(Self::Desert),
            6 => Some(Self::Snow),
            7 => Some(Self::Mushroom),
            8 => Some(Self::Universal),
            _ => None,
        }
    }

    /// Authentic Terraria item ID for this Pylon.
    #[inline]
    pub const fn item_id(self) -> ItemId {
        match self {
            Self::Forest => ItemId(4876),
            Self::Jungle => ItemId(4875),
            Self::Hallow => ItemId(4916),
            Self::Cavern => ItemId(4917),
            Self::Ocean => ItemId(4918),
            Self::Desert => ItemId(4919),
            Self::Snow => ItemId(4920),
            Self::Mushroom => ItemId(4921),
            Self::Universal => ItemId(4951),
        }
    }

    #[inline]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Forest => "Forest Pylon",
            Self::Jungle => "Jungle Pylon",
            Self::Hallow => "Hallow Pylon",
            Self::Cavern => "Cavern Pylon",
            Self::Ocean => "Ocean Pylon",
            Self::Desert => "Desert Pylon",
            Self::Snow => "Snow Pylon",
            Self::Mushroom => "Mushroom Pylon",
            Self::Universal => "Universal Pylon",
        }
    }

    /// Returns true if this pylon is allowed to operate in `biome`.
    /// The `Universal` pylon operates in any biome (including evil/other biomes).
    #[inline]
    pub const fn matches_biome(self, biome: PylonBiome) -> bool {
        match self {
            Self::Universal => true,
            Self::Forest => matches!(biome, PylonBiome::Forest),
            Self::Jungle => matches!(biome, PylonBiome::Jungle),
            Self::Hallow => matches!(biome, PylonBiome::Hallow),
            Self::Cavern => matches!(biome, PylonBiome::Cavern),
            Self::Ocean => matches!(biome, PylonBiome::Ocean),
            Self::Desert => matches!(biome, PylonBiome::Desert),
            Self::Snow => matches!(biome, PylonBiome::Snow),
            Self::Mushroom => matches!(biome, PylonBiome::Mushroom),
        }
    }

    /// Returns true if this pylon requires at least 2 nearby housed Town NPCs to function.
    /// Only the Universal Pylon bypasses the NPC requirement.
    #[inline]
    pub const fn requires_npcs(self) -> bool {
        !matches!(self, Self::Universal)
    }
}

/// Biome classification used for Teleportation Pylon eligibility checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PylonBiome {
    Forest,
    Jungle,
    Hallow,
    Cavern,
    Ocean,
    Desert,
    Snow,
    Mushroom,
    Other,
}

impl From<BiomeType> for PylonBiome {
    fn from(biome: BiomeType) -> Self {
        match biome {
            BiomeType::Forest => Self::Forest,
            BiomeType::Jungle => Self::Jungle,
            BiomeType::Hallow => Self::Hallow,
            BiomeType::Desert => Self::Desert,
            BiomeType::Snow => Self::Snow,
            BiomeType::Corruption
            | BiomeType::Crimson
            | BiomeType::Underworld
            | BiomeType::Dungeon => Self::Other,
        }
    }
}

/// A placed Teleportation Pylon instance in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedPylon {
    pub kind: PylonKind,
    pub pos: TilePos,
}

/// Validation errors when attempting to place a Pylon in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PylonPlacementError {
    DuplicateKind(PylonKind),
    OutOfBounds,
    Obstructed,
    UnsupportedFloor,
}

/// Validation errors when attempting to teleport between two Pylons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PylonTeleportError {
    SamePylon,
    BossOrInvasionActive,
    InsufficientNpcsAtOrigin { have: usize, required: usize },
    InsufficientNpcsAtDestination { have: usize, required: usize },
    WrongBiomeAtOrigin { pylon: PylonKind, biome: PylonBiome },
    WrongBiomeAtDestination { pylon: PylonKind, biome: PylonBiome },
}

/// Minimum number of nearby housed Town NPCs required to activate a non-Universal Pylon.
pub const MIN_PYLON_NPCS: usize = 2;

/// Validates whether a player can teleport from `from` Pylon to `to` Pylon under Terraria 1.4.5.0 rules:
/// - Cannot teleport to the same pylon.
/// - Blocked while any boss or invasion event is active.
/// - Requires `>= 2` nearby housed Town NPCs at both origin and destination (except `Universal`).
/// - Both pylons must be located in their matching biome (except `Universal`, which works anywhere).
pub fn can_teleport_between(
    from: PylonKind,
    to: PylonKind,
    nearby_housed_npcs_from: usize,
    nearby_housed_npcs_to: usize,
    boss_or_invasion_active: bool,
    biome_from: PylonBiome,
    biome_to: PylonBiome,
) -> Result<(), PylonTeleportError> {
    if boss_or_invasion_active {
        return Err(PylonTeleportError::BossOrInvasionActive);
    }
    if from == to {
        return Err(PylonTeleportError::SamePylon);
    }
    if from.requires_npcs() && nearby_housed_npcs_from < MIN_PYLON_NPCS {
        return Err(PylonTeleportError::InsufficientNpcsAtOrigin {
            have: nearby_housed_npcs_from,
            required: MIN_PYLON_NPCS,
        });
    }
    if to.requires_npcs() && nearby_housed_npcs_to < MIN_PYLON_NPCS {
        return Err(PylonTeleportError::InsufficientNpcsAtDestination {
            have: nearby_housed_npcs_to,
            required: MIN_PYLON_NPCS,
        });
    }
    if !from.matches_biome(biome_from) {
        return Err(PylonTeleportError::WrongBiomeAtOrigin {
            pylon: from,
            biome: biome_from,
        });
    }
    if !to.matches_biome(biome_to) {
        return Err(PylonTeleportError::WrongBiomeAtDestination {
            pylon: to,
            biome: biome_to,
        });
    }
    Ok(())
}

/// World-level registry enforcing Terraria's 1-per-kind-per-world Pylon limit.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PylonNetwork {
    pub pylons: Vec<PlacedPylon>,
}

impl PylonNetwork {
    pub fn new() -> Self {
        Self::default()
    }

    /// Checks whether a pylon of `kind` is allowed to be placed (at most 1 of each kind per world).
    pub fn can_place_kind(&self, kind: PylonKind) -> Result<(), PylonPlacementError> {
        if self.pylons.iter().any(|p| p.kind == kind) {
            Err(PylonPlacementError::DuplicateKind(kind))
        } else {
            Ok(())
        }
    }

    /// Registers an already-placed pylon (e.g. from world load), enforcing the 1-per-kind limit.
    pub fn register_pylon(&mut self, pylon: PlacedPylon) -> Result<(), PylonPlacementError> {
        self.can_place_kind(pylon.kind)?;
        self.pylons.push(pylon);
        Ok(())
    }

    /// Validates 1-per-kind limit, 3x4 clearance, and flat 3-tile floor support, then places
    /// framed `Tile 597` at top-left `pos` and registers the pylon in the network.
    pub fn place_pylon(
        &mut self,
        world: &WorldMap,
        pos: TilePos,
        kind: PylonKind,
    ) -> Result<(), PylonPlacementError> {
        self.can_place_kind(kind)?;

        let w = world.width_tiles as i32;
        let h = world.height_tiles as i32;
        if pos.x < 0 || pos.y < 0 || pos.x + 2 >= w || pos.y + 4 >= h {
            return Err(PylonPlacementError::OutOfBounds);
        }

        // Verify 3x4 interior is unobstructed
        for dy in 0..4 {
            for dx in 0..3 {
                if world
                    .get_tile(TilePos::new(pos.x + dx, pos.y + dy))
                    .is_none_or(|t| t.is_active())
                {
                    return Err(PylonPlacementError::Obstructed);
                }
            }
        }

        // Verify 3 floor tiles beneath the pylon support floor furniture
        for dx in 0..3 {
            if world
                .get_tile(TilePos::new(pos.x + dx, pos.y + 4))
                .is_none_or(|t| !t.supports_floor_furniture())
            {
                return Err(PylonPlacementError::UnsupportedFloor);
            }
        }

        let style_offset = (kind.style_index() * 54) as i16;
        for dy in 0..4 {
            for dx in 0..3 {
                let p = TilePos::new(pos.x + dx, pos.y + dy);
                let mut t = world.get_tile(p).unwrap_or(Tile::EMPTY);
                t.set_active(true);
                t.set_in_active(false);
                t.set_slope(SlopeType::None);
                t.tile_id = TILE_TELEPORTATION_PYLON;
                t.frame_x = style_offset + (dx * 18) as i16;
                t.frame_y = (dy * 18) as i16;
                world.set_tile(p, t);
            }
        }

        self.pylons.push(PlacedPylon { kind, pos });
        Ok(())
    }

    /// Removes the pylon registered at `pos` (clearing its 3x4 footprint if present in `world`).
    pub fn remove_pylon_at(&mut self, world: &WorldMap, pos: TilePos) -> Option<PlacedPylon> {
        let idx = self.pylons.iter().position(|p| p.pos == pos)?;
        let removed = self.pylons.remove(idx);
        for dy in 0..4 {
            for dx in 0..3 {
                let p = TilePos::new(pos.x + dx, pos.y + dy);
                if let Some(mut t) = world.get_tile(p) {
                    if t.is_active() && t.tile_id == TILE_TELEPORTATION_PYLON {
                        t.set_active(false);
                        t.tile_id = 0;
                        t.frame_x = -1;
                        t.frame_y = -1;
                        world.set_tile(p, t);
                    }
                }
            }
        }
        Some(removed)
    }

    #[inline]
    pub fn get_by_kind(&self, kind: PylonKind) -> Option<&PlacedPylon> {
        self.pylons.iter().find(|p| p.kind == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world_with_floor(w: usize, h: usize, floor_y: i32) -> WorldMap {
        let world = WorldMap::new(w, h);
        let mut stone = Tile::EMPTY;
        stone.set_active(true);
        stone.tile_id = 1;
        for x in 0..w as i32 {
            world.set_tile(TilePos::new(x, floor_y), stone);
        }
        world
    }

    #[test]
    fn all_nine_pylon_kinds_have_unique_styles_items_and_1_per_world_limit() {
        assert_eq!(PylonKind::ALL.len(), 9);
        let world = world_with_floor(64, 32, 20);
        let mut net = PylonNetwork::new();

        for (i, &kind) in PylonKind::ALL.iter().enumerate() {
            assert_eq!(PylonKind::from_style_index(kind.style_index()), Some(kind));
            assert!(kind.item_id().0 > 0);
            let pos = TilePos::new(2 + i as i32 * 5, 16);
            assert_eq!(net.place_pylon(&world, pos, kind), Ok(()));

            // Duplicate of the same kind in the same world must be rejected
            assert_eq!(
                net.place_pylon(&world, TilePos::new(50, 16), kind),
                Err(PylonPlacementError::DuplicateKind(kind))
            );
        }

        assert_eq!(net.pylons.len(), 9);
        // Removing Forest Pylon frees up placement again
        let removed = net.remove_pylon_at(&world, TilePos::new(2, 16));
        assert_eq!(removed.unwrap().kind, PylonKind::Forest);
        assert_eq!(
            net.place_pylon(&world, TilePos::new(50, 16), PylonKind::Forest),
            Ok(())
        );
    }

    #[test]
    fn teleport_rules_enforce_npcs_biomes_events_and_universal_exception() {
        // Happy path: Forest <-> Cavern with >= 2 NPCs each, matching biomes, peaceful
        assert_eq!(
            can_teleport_between(
                PylonKind::Forest,
                PylonKind::Cavern,
                2,
                3,
                false,
                PylonBiome::Forest,
                PylonBiome::Cavern,
            ),
            Ok(())
        );

        // Boss / invasion blocks even Universal Pylon
        assert_eq!(
            can_teleport_between(
                PylonKind::Universal,
                PylonKind::Forest,
                5,
                5,
                true,
                PylonBiome::Other,
                PylonBiome::Forest,
            ),
            Err(PylonTeleportError::BossOrInvasionActive)
        );

        // Same pylon rejected
        assert_eq!(
            can_teleport_between(
                PylonKind::Ocean,
                PylonKind::Ocean,
                2,
                2,
                false,
                PylonBiome::Ocean,
                PylonBiome::Ocean,
            ),
            Err(PylonTeleportError::SamePylon)
        );

        // Fewer than 2 NPCs at origin or destination fails for non-Universal pylons
        assert_eq!(
            can_teleport_between(
                PylonKind::Desert,
                PylonKind::Snow,
                1,
                2,
                false,
                PylonBiome::Desert,
                PylonBiome::Snow,
            ),
            Err(PylonTeleportError::InsufficientNpcsAtOrigin {
                have: 1,
                required: 2,
            })
        );
        assert_eq!(
            can_teleport_between(
                PylonKind::Desert,
                PylonKind::Snow,
                2,
                1,
                false,
                PylonBiome::Desert,
                PylonBiome::Snow,
            ),
            Err(PylonTeleportError::InsufficientNpcsAtDestination {
                have: 1,
                required: 2,
            })
        );

        // Wrong biome fails for biome-specific pylon
        assert_eq!(
            can_teleport_between(
                PylonKind::Jungle,
                PylonKind::Hallow,
                2,
                2,
                false,
                PylonBiome::Forest,
                PylonBiome::Hallow,
            ),
            Err(PylonTeleportError::WrongBiomeAtOrigin {
                pylon: PylonKind::Jungle,
                biome: PylonBiome::Forest,
            })
        );

        // Universal Pylon bypasses BOTH the 2-NPC check AND the biome check!
        assert_eq!(
            can_teleport_between(
                PylonKind::Universal,
                PylonKind::Mushroom,
                0,
                2,
                false,
                PylonBiome::Other,
                PylonBiome::Mushroom,
            ),
            Ok(())
        );
        assert_eq!(
            can_teleport_between(
                PylonKind::Ocean,
                PylonKind::Universal,
                2,
                0,
                false,
                PylonBiome::Ocean,
                PylonBiome::Other,
            ),
            Ok(())
        );
    }
}
