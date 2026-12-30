//! Whole-world conditions and all 13 Terraria 1.4.5.0 Secret Seeds.
//!
//! Preserves [`SpecialSeedRules`] and [`SpecialSeedRules::from_world_flags`] for full backwards
//! compatibility while adding [`SecretSeedKind`], [`SecretSeedProfile`], and [`parse_secret_seed`]
//! covering every Terraria 1.4.5.0 secret seed and official alias.

use crate::world_map::WorldMap;
use serde::{Deserialize, Serialize};
use terraria_core::prelude::TilePos;

/// Canonical numeric seed for Drunk World (`05162020`).
pub const DRUNK_SEED_NUM: u64 = 5_162_020;
/// Canonical numeric seed for Celebrationmk10 (`05162011`).
pub const CELEBRATION_SEED_NUM_2011: u64 = 5_162_011;
/// Alternate canonical numeric seed for Celebrationmk10 (`05162021`).
pub const CELEBRATION_SEED_NUM_2021: u64 = 5_162_021;

const SECRET_SEED_TAG_MASK: u64 = 0xFFFF_FFFF_FFFF_0000;
const SECRET_SEED_TAG_PREFIX: u64 = 0x5EED_1450_CAFE_0000;

/// Normalized v1.4.5.0 special-seed flags distinguishing standalone Celebrationmk10
/// (`tenth_anniversary_world`) from Zenith (`zenith_world` / Get fixed boi), which
/// composes the full secret-seed ruleset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpecialSeedRules {
    pub drunk_world: bool,
    pub for_the_worthy: bool,
    pub celebration_world: bool,
    pub constant_world: bool,
    pub not_the_bees_world: bool,
    pub remix_world: bool,
    pub no_traps_world: bool,
    pub zenith_world: bool,
    pub skyblock_world: bool,
}

impl SpecialSeedRules {
    #[allow(clippy::too_many_arguments)]
    pub const fn from_world_flags(
        drunk_world: bool,
        for_the_worthy: bool,
        celebration_world: bool,
        constant_world: bool,
        not_the_bees_world: bool,
        remix_world: bool,
        no_traps_world: bool,
        zenith_world: bool,
        skyblock_world: bool,
    ) -> Self {
        Self {
            drunk_world: drunk_world || zenith_world,
            for_the_worthy: for_the_worthy || zenith_world,
            celebration_world: celebration_world || zenith_world,
            constant_world: constant_world || zenith_world,
            not_the_bees_world: not_the_bees_world || zenith_world,
            remix_world: remix_world || zenith_world,
            no_traps_world: no_traps_world || zenith_world,
            zenith_world,
            skyblock_world,
        }
    }

    pub const fn is_standalone_celebration(self) -> bool {
        self.celebration_world && !self.zenith_world
    }
}

/// Enumerates all 13 official Terraria 1.4.5.0 Secret Seeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SecretSeedKind {
    /// `05162020` / `5162020` — Both evils, both ore tiers, Party Girl start.
    DrunkWorld,
    /// `for the worthy` / `fortheworthy` — Higher difficulty, Demolitionist start, Crispy Honey/Ash traps.
    ForTheWorthy,
    /// `celebrationmk10` / `05162011` / `5162011` / `05162021` / `5162021` — Ocean spawn, painted world.
    Celebrationmk10,
    /// `constant` / `theconstant` / `the constant` / `eye4aneye` / `eyeforaneye` — Hunger/darkness, surface Marble & Spider Caves.
    TheConstant,
    /// `not the bees` / `not the bees!` / `notthebees` — Hive, Honey, Jungle, Crispy Honey world, Merchant start.
    NotTheBees,
    /// `dontdigup` / `don't dig up` / `dont dig up` — Underworld spawn, inverted layers, Tax Collector start.
    DontDigUp,
    /// `no traps` / `notraps` — Massive extra Dart, Boulder, Explosives, and Dead Man's Chest traps.
    NoTraps,
    /// `getfixedboi` / `get fixed boi` — Zenith composite of Drunk + FTW + Celebration + Constant + Bees + Remix + No Traps.
    GetFixedBoi,
    /// `skyblock` / `sky block` (v1.4.5.0) — Sparse floating islands over open void.
    Skyblock,
    /// `vampire` / `what a horrible night to have a curse` (v1.4.5.0) — Permanent night / sunlight burn underground spawn.
    Vampire,
    /// `infected` / `purify this` (v1.4.5.0) — Heavily corrupted/crimsoned surface world.
    Infected,
    /// `team spawns` / `teamspawns` / `more than one` (v1.4.5.0) — Multi-team spread spawn regions across map.
    TeamSpawns,
    /// `dual dungeons` / `dualdungeons` / `double trouble` (v1.4.5.0) — Two opposite-side themed Dungeons.
    DualDungeons,
}

impl SecretSeedKind {
    /// All 13 Terraria 1.4.5.0 Secret Seeds in canonical order.
    pub const ALL: [Self; 13] = [
        Self::DrunkWorld,
        Self::ForTheWorthy,
        Self::Celebrationmk10,
        Self::TheConstant,
        Self::NotTheBees,
        Self::DontDigUp,
        Self::NoTraps,
        Self::GetFixedBoi,
        Self::Skyblock,
        Self::Vampire,
        Self::Infected,
        Self::TeamSpawns,
        Self::DualDungeons,
    ];
}

/// Complete Terraria 1.4.5.0 Secret Seed profile covering all 13 secret seeds and arbitrary combinations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SecretSeedProfile {
    pub drunk_world: bool,
    pub for_the_worthy: bool,
    pub celebration_world: bool,
    pub constant_world: bool,
    pub not_the_bees_world: bool,
    pub remix_world: bool,
    pub no_traps_world: bool,
    pub zenith_world: bool,
    pub skyblock_world: bool,
    pub vampire_world: bool,
    pub infected_world: bool,
    pub team_spawns_world: bool,
    pub dual_dungeons_world: bool,
}

impl SecretSeedProfile {
    /// Builds a profile containing a single secret seed (with Zenith auto-composing its 7 sub-seeds).
    pub const fn from_kind(kind: SecretSeedKind) -> Self {
        let mut p = Self {
            drunk_world: false,
            for_the_worthy: false,
            celebration_world: false,
            constant_world: false,
            not_the_bees_world: false,
            remix_world: false,
            no_traps_world: false,
            zenith_world: false,
            skyblock_world: false,
            vampire_world: false,
            infected_world: false,
            team_spawns_world: false,
            dual_dungeons_world: false,
        };
        match kind {
            SecretSeedKind::DrunkWorld => p.drunk_world = true,
            SecretSeedKind::ForTheWorthy => p.for_the_worthy = true,
            SecretSeedKind::Celebrationmk10 => p.celebration_world = true,
            SecretSeedKind::TheConstant => p.constant_world = true,
            SecretSeedKind::NotTheBees => p.not_the_bees_world = true,
            SecretSeedKind::DontDigUp => p.remix_world = true,
            SecretSeedKind::NoTraps => p.no_traps_world = true,
            SecretSeedKind::GetFixedBoi => {
                p.zenith_world = true;
                p.drunk_world = true;
                p.for_the_worthy = true;
                p.celebration_world = true;
                p.constant_world = true;
                p.not_the_bees_world = true;
                p.remix_world = true;
                p.no_traps_world = true;
            }
            SecretSeedKind::Skyblock => p.skyblock_world = true,
            SecretSeedKind::Vampire => p.vampire_world = true,
            SecretSeedKind::Infected => p.infected_world = true,
            SecretSeedKind::TeamSpawns => p.team_spawns_world = true,
            SecretSeedKind::DualDungeons => p.dual_dungeons_world = true,
        }
        p
    }

    /// Normalizes Zenith (`zenith_world`) so all 7 composed classic secret seed flags are enabled.
    pub const fn normalize(mut self) -> Self {
        if self.zenith_world {
            self.drunk_world = true;
            self.for_the_worthy = true;
            self.celebration_world = true;
            self.constant_world = true;
            self.not_the_bees_world = true;
            self.remix_world = true;
            self.no_traps_world = true;
        }
        self
    }

    /// Converts into the legacy 9-flag [`SpecialSeedRules`] structure without data loss for classic flags.
    pub const fn to_special_seed_rules(self) -> SpecialSeedRules {
        SpecialSeedRules::from_world_flags(
            self.drunk_world,
            self.for_the_worthy,
            self.celebration_world,
            self.constant_world,
            self.not_the_bees_world,
            self.remix_world,
            self.no_traps_world,
            self.zenith_world,
            self.skyblock_world,
        )
    }

    /// Constructs a [`SecretSeedProfile`] from existing [`SpecialSeedRules`].
    pub const fn from_special_seed_rules(rules: SpecialSeedRules) -> Self {
        Self {
            drunk_world: rules.drunk_world,
            for_the_worthy: rules.for_the_worthy,
            celebration_world: rules.celebration_world,
            constant_world: rules.constant_world,
            not_the_bees_world: rules.not_the_bees_world,
            remix_world: rules.remix_world,
            no_traps_world: rules.no_traps_world,
            zenith_world: rules.zenith_world,
            skyblock_world: rules.skyblock_world,
            vampire_world: false,
            infected_world: false,
            team_spawns_world: false,
            dual_dungeons_world: false,
        }
        .normalize()
    }

    /// Returns `true` if at least one of the 13 secret seeds is active.
    pub const fn is_any_secret_seed(self) -> bool {
        self.bitmask() != 0
    }

    /// Returns `true` for standalone Celebrationmk10 (without Zenith).
    pub const fn is_standalone_celebration(self) -> bool {
        self.celebration_world && !self.zenith_world
    }

    /// Returns the starting Town NPC associated with this secret seed profile.
    pub const fn starting_npc_name(self) -> &'static str {
        if self.remix_world && !self.zenith_world {
            "Tax Collector"
        } else if self.not_the_bees_world && !self.zenith_world {
            "Merchant"
        } else if self.for_the_worthy && !self.zenith_world {
            "Demolitionist"
        } else if self.celebration_world || self.drunk_world {
            "Party Girl"
        } else {
            "Guide"
        }
    }

    /// Trap density multiplier (`4x` on `No Traps` / `Get Fixed Boi`, `1x` normally).
    pub const fn trap_multiplier(self) -> usize {
        if self.no_traps_world {
            4
        } else {
            1
        }
    }

    /// Returns `true` if permanent night / sunlight burn rules apply (`Vampire` seed).
    pub const fn is_permanent_night_sunlight_burn(self) -> bool {
        self.vampire_world
    }

    /// Computes multi-team surface spawn tiles when `team_spawns_world` is enabled.
    pub fn team_spawn_tiles(self, width: usize, surface_y: usize) -> Vec<TilePos> {
        if !self.team_spawns_world || width < 40 {
            return vec![TilePos::new((width / 2) as i32, surface_y as i32)];
        }
        let fractions = [0.18_f64, 0.34, 0.50, 0.66, 0.82];
        fractions
            .into_iter()
            .map(|f| TilePos::new(((width as f64) * f) as i32, surface_y as i32))
            .collect()
    }

    /// Lists all active [`SecretSeedKind`] flags enabled in this profile.
    pub fn active_kinds(self) -> Vec<SecretSeedKind> {
        let mut out = Vec::new();
        if self.drunk_world {
            out.push(SecretSeedKind::DrunkWorld);
        }
        if self.for_the_worthy {
            out.push(SecretSeedKind::ForTheWorthy);
        }
        if self.celebration_world {
            out.push(SecretSeedKind::Celebrationmk10);
        }
        if self.constant_world {
            out.push(SecretSeedKind::TheConstant);
        }
        if self.not_the_bees_world {
            out.push(SecretSeedKind::NotTheBees);
        }
        if self.remix_world {
            out.push(SecretSeedKind::DontDigUp);
        }
        if self.no_traps_world {
            out.push(SecretSeedKind::NoTraps);
        }
        if self.zenith_world {
            out.push(SecretSeedKind::GetFixedBoi);
        }
        if self.skyblock_world {
            out.push(SecretSeedKind::Skyblock);
        }
        if self.vampire_world {
            out.push(SecretSeedKind::Vampire);
        }
        if self.infected_world {
            out.push(SecretSeedKind::Infected);
        }
        if self.team_spawns_world {
            out.push(SecretSeedKind::TeamSpawns);
        }
        if self.dual_dungeons_world {
            out.push(SecretSeedKind::DualDungeons);
        }
        out
    }

    /// Encodes all 13 secret seed booleans into a compact 13-bit mask.
    pub const fn bitmask(self) -> u16 {
        let mut m = 0u16;
        if self.drunk_world {
            m |= 1 << 0;
        }
        if self.for_the_worthy {
            m |= 1 << 1;
        }
        if self.celebration_world {
            m |= 1 << 2;
        }
        if self.constant_world {
            m |= 1 << 3;
        }
        if self.not_the_bees_world {
            m |= 1 << 4;
        }
        if self.remix_world {
            m |= 1 << 5;
        }
        if self.no_traps_world {
            m |= 1 << 6;
        }
        if self.zenith_world {
            m |= 1 << 7;
        }
        if self.skyblock_world {
            m |= 1 << 8;
        }
        if self.vampire_world {
            m |= 1 << 9;
        }
        if self.infected_world {
            m |= 1 << 10;
        }
        if self.team_spawns_world {
            m |= 1 << 11;
        }
        if self.dual_dungeons_world {
            m |= 1 << 12;
        }
        m
    }

    /// Decodes a 13-bit mask into a normalized [`SecretSeedProfile`].
    pub const fn from_bitmask(mask: u16) -> Self {
        Self {
            drunk_world: (mask & (1 << 0)) != 0,
            for_the_worthy: (mask & (1 << 1)) != 0,
            celebration_world: (mask & (1 << 2)) != 0,
            constant_world: (mask & (1 << 3)) != 0,
            not_the_bees_world: (mask & (1 << 4)) != 0,
            remix_world: (mask & (1 << 5)) != 0,
            no_traps_world: (mask & (1 << 6)) != 0,
            zenith_world: (mask & (1 << 7)) != 0,
            skyblock_world: (mask & (1 << 8)) != 0,
            vampire_world: (mask & (1 << 9)) != 0,
            infected_world: (mask & (1 << 10)) != 0,
            team_spawns_world: (mask & (1 << 11)) != 0,
            dual_dungeons_world: (mask & (1 << 12)) != 0,
        }
        .normalize()
    }

    /// Produces a deterministic tagged `u64` worldgen seed encoding this secret seed profile,
    /// preserving exact numeric seeds (`5162020`, `5162011`) for standalone Drunk and Celebrationmk10.
    pub const fn canonical_seed_u64(self) -> Option<u64> {
        let mask = self.normalize().bitmask();
        if mask == 0 {
            return None;
        }
        if mask == (1 << 0) {
            return Some(DRUNK_SEED_NUM);
        }
        if mask == (1 << 2) {
            return Some(CELEBRATION_SEED_NUM_2011);
        }
        Some(SECRET_SEED_TAG_PREFIX | (mask as u64))
    }
}

/// Parses a raw world seed string (case-insensitive, trimmed) against all 13 Terraria 1.4.5.0
/// Secret Seeds and their official aliases.
pub fn parse_secret_seed(raw_seed: &str) -> SecretSeedProfile {
    let normalized = raw_seed.trim().to_ascii_lowercase();
    match normalized.as_str() {
        // 1. Drunk World
        "05162020" | "5162020" => SecretSeedProfile::from_kind(SecretSeedKind::DrunkWorld),
        // 2. For the Worthy
        "for the worthy" | "fortheworthy" => {
            SecretSeedProfile::from_kind(SecretSeedKind::ForTheWorthy)
        }
        // 3. Celebrationmk10
        "celebrationmk10" | "05162011" | "5162011" | "05162021" | "5162021" => {
            SecretSeedProfile::from_kind(SecretSeedKind::Celebrationmk10)
        }
        // 4. The Constant
        "constant" | "theconstant" | "the constant" | "eye4aneye" | "eyeforaneye" => {
            SecretSeedProfile::from_kind(SecretSeedKind::TheConstant)
        }
        // 5. Not the Bees
        "not the bees" | "not the bees!" | "notthebees" => {
            SecretSeedProfile::from_kind(SecretSeedKind::NotTheBees)
        }
        // 6. Don't Dig Up (Remix)
        "dontdigup" | "don't dig up" | "dont dig up" => {
            SecretSeedProfile::from_kind(SecretSeedKind::DontDigUp)
        }
        // 7. No Traps
        "no traps" | "notraps" => SecretSeedProfile::from_kind(SecretSeedKind::NoTraps),
        // 8. Get Fixed Boi (Zenith)
        "getfixedboi" | "get fixed boi" => {
            SecretSeedProfile::from_kind(SecretSeedKind::GetFixedBoi)
        }
        // 9. Skyblock (v1.4.5.0)
        "skyblock" | "sky block" => SecretSeedProfile::from_kind(SecretSeedKind::Skyblock),
        // 10. Vampire (v1.4.5.0)
        "vampire" | "what a horrible night to have a curse" => {
            SecretSeedProfile::from_kind(SecretSeedKind::Vampire)
        }
        // 11. Infected (v1.4.5.0)
        "infected" | "purify this" => SecretSeedProfile::from_kind(SecretSeedKind::Infected),
        // 12. Team Spawns (v1.4.5.0)
        "team spawns" | "teamspawns" | "more than one" => {
            SecretSeedProfile::from_kind(SecretSeedKind::TeamSpawns)
        }
        // 13. Dual Dungeons (v1.4.5.0)
        "dual dungeons" | "dualdungeons" | "double trouble" => {
            SecretSeedProfile::from_kind(SecretSeedKind::DualDungeons)
        }
        _ => SecretSeedProfile::default(),
    }
}

/// Decodes a `u64` worldgen seed into its [`SecretSeedProfile`] (if it matches a numeric secret seed
/// or tagged secret-seed profile).
pub const fn secret_seed_from_u64(seed: u64) -> SecretSeedProfile {
    if seed == DRUNK_SEED_NUM {
        return SecretSeedProfile::from_kind(SecretSeedKind::DrunkWorld);
    }
    if seed == CELEBRATION_SEED_NUM_2011 || seed == CELEBRATION_SEED_NUM_2021 {
        return SecretSeedProfile::from_kind(SecretSeedKind::Celebrationmk10);
    }
    if (seed & SECRET_SEED_TAG_MASK) == SECRET_SEED_TAG_PREFIX {
        return SecretSeedProfile::from_bitmask((seed & 0xFFFF) as u16);
    }
    SecretSeedProfile {
        drunk_world: false,
        for_the_worthy: false,
        celebration_world: false,
        constant_world: false,
        not_the_bees_world: false,
        remix_world: false,
        no_traps_world: false,
        zenith_world: false,
        skyblock_world: false,
        vampire_world: false,
        infected_world: false,
        team_spawns_world: false,
        dual_dungeons_world: false,
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WorldConditions {
    pub active_tiles: u64,
    pub has_dungeon: bool,
    pub has_altar: bool,
}

impl WorldConditions {
    pub fn below_skyblock_threshold(self, world: &WorldMap) -> bool {
        self.active_tiles * 10 < (world.width_tiles as u64) * (world.height_tiles as u64)
    }
}

pub fn scan_world_conditions(world: &WorldMap) -> WorldConditions {
    let mut result = WorldConditions::default();
    for (pos, chunk) in &world.chunks {
        let chunk = chunk.read();
        let width = (world.width_tiles.saturating_sub(pos.x as usize * 32)).min(32);
        let height = (world.height_tiles.saturating_sub(pos.y as usize * 32)).min(32);
        for row in 0..height {
            for tile in &chunk.tiles[row * 32..row * 32 + width] {
                if tile.is_active() {
                    result.active_tiles += 1;
                    result.has_dungeon |=
                        matches!(tile.tile_id, 41 | 43 | 44 | 481..=483 | 677..=679);
                    result.has_altar |= tile.tile_id == 26;
                }
                result.has_dungeon |= matches!(tile.wall_id, 7..=9 | 94..=99);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Tile;
    use terraria_core::prelude::TilePos;

    #[test]
    fn sparse_threshold_is_strict_and_ignores_padding_but_counts_real_tiles_and_dungeon_walls() {
        let w = WorldMap::new(35, 10);
        let mut tile = Tile::EMPTY;
        tile.set_active(true);
        tile.tile_id = 1;
        for x in 0..34 {
            w.set_tile(TilePos::new(x, 0), tile);
        }
        assert!(scan_world_conditions(&w).below_skyblock_threshold(&w));
        w.set_tile(TilePos::new(34, 0), tile);
        assert!(!scan_world_conditions(&w).below_skyblock_threshold(&w));
        // Public chunk padding is outside the world and must not change density.
        let mut chunk = w.chunks[&terraria_core::coords::ChunkPos::new(1, 0)].write();
        chunk.tiles[31 * 32 + 31] = tile;
        drop(chunk);
        assert_eq!(scan_world_conditions(&w).active_tiles, 35);
        for id in [41, 43, 44, 677, 678, 679] {
            tile.tile_id = id;
            w.set_tile(TilePos::new(0, 1), tile);
            assert!(scan_world_conditions(&w).has_dungeon);
        }
        tile = Tile::EMPTY;
        tile.wall_id = 98;
        w.set_tile(TilePos::new(0, 1), tile);
        assert!(scan_world_conditions(&w).has_dungeon);
        tile.wall_id = 0;
        tile.tile_id = 26;
        tile.set_active(true);
        w.set_tile(TilePos::new(0, 1), tile);
        assert!(scan_world_conditions(&w).has_altar);
        assert!(!scan_world_conditions(&w).has_dungeon);
    }

    #[test]
    fn zenith_composes_celebration_and_ftw_while_standalone_celebration_stays_distinct() {
        let celebration = SpecialSeedRules::from_world_flags(
            false, false, true, false, false, false, false, false, false,
        );
        assert!(celebration.celebration_world);
        assert!(celebration.is_standalone_celebration());
        assert!(!celebration.zenith_world);
        assert!(!celebration.for_the_worthy);
        assert!(!celebration.remix_world);

        let zenith = SpecialSeedRules::from_world_flags(
            false, false, false, false, false, false, false, true, false,
        );
        assert!(zenith.zenith_world);
        assert!(zenith.celebration_world);
        assert!(zenith.for_the_worthy);
        assert!(zenith.remix_world);
        assert!(zenith.constant_world);
        assert!(!zenith.is_standalone_celebration());
    }

    #[test]
    fn parses_all_13_secret_seeds_and_official_aliases_case_insensitively() {
        let cases: &[(&str, SecretSeedKind)] = &[
            ("05162020", SecretSeedKind::DrunkWorld),
            ("  5162020  ", SecretSeedKind::DrunkWorld),
            ("for the worthy", SecretSeedKind::ForTheWorthy),
            ("ForTheWorthy", SecretSeedKind::ForTheWorthy),
            ("celebrationmk10", SecretSeedKind::Celebrationmk10),
            ("05162011", SecretSeedKind::Celebrationmk10),
            ("5162011", SecretSeedKind::Celebrationmk10),
            ("05162021", SecretSeedKind::Celebrationmk10),
            ("5162021", SecretSeedKind::Celebrationmk10),
            ("constant", SecretSeedKind::TheConstant),
            ("theconstant", SecretSeedKind::TheConstant),
            ("The Constant", SecretSeedKind::TheConstant),
            ("eye4aneye", SecretSeedKind::TheConstant),
            ("EYEFORANEYE", SecretSeedKind::TheConstant),
            ("not the bees", SecretSeedKind::NotTheBees),
            ("not the bees!", SecretSeedKind::NotTheBees),
            ("notthebees", SecretSeedKind::NotTheBees),
            ("dontdigup", SecretSeedKind::DontDigUp),
            ("don't dig up", SecretSeedKind::DontDigUp),
            ("dont dig up", SecretSeedKind::DontDigUp),
            ("no traps", SecretSeedKind::NoTraps),
            ("NOTRAPS", SecretSeedKind::NoTraps),
            ("getfixedboi", SecretSeedKind::GetFixedBoi),
            ("Get Fixed Boi", SecretSeedKind::GetFixedBoi),
            ("skyblock", SecretSeedKind::Skyblock),
            ("sky block", SecretSeedKind::Skyblock),
            ("vampire", SecretSeedKind::Vampire),
            (
                "What A Horrible Night To Have A Curse",
                SecretSeedKind::Vampire,
            ),
            ("infected", SecretSeedKind::Infected),
            ("purify this", SecretSeedKind::Infected),
            ("team spawns", SecretSeedKind::TeamSpawns),
            ("teamspawns", SecretSeedKind::TeamSpawns),
            ("more than one", SecretSeedKind::TeamSpawns),
            ("dual dungeons", SecretSeedKind::DualDungeons),
            ("dualdungeons", SecretSeedKind::DualDungeons),
            ("double trouble", SecretSeedKind::DualDungeons),
        ];

        for &(alias, kind) in cases {
            let parsed = parse_secret_seed(alias);
            assert!(parsed.is_any_secret_seed(), "Alias '{alias}' must parse");
            assert!(
                parsed.active_kinds().contains(&kind),
                "Alias '{alias}' expected {kind:?}, got {:?}",
                parsed.active_kinds()
            );
            // Roundtrip through canonical u64 encoding
            let encoded = parsed.canonical_seed_u64().expect("must encode to u64");
            let decoded = secret_seed_from_u64(encoded);
            assert_eq!(decoded, parsed, "Roundtrip mismatch for alias '{alias}'");
        }

        // Zenith composes all 7 classic secret seeds
        let zenith = parse_secret_seed("getfixedboi");
        assert!(zenith.zenith_world);
        assert!(zenith.drunk_world);
        assert!(zenith.for_the_worthy);
        assert!(zenith.celebration_world);
        assert!(zenith.constant_world);
        assert!(zenith.not_the_bees_world);
        assert!(zenith.remix_world);
        assert!(zenith.no_traps_world);
        assert_eq!(zenith.trap_multiplier(), 4);

        // Ordinary seed returns empty profile
        let normal = parse_secret_seed("ordinary-world-12345");
        assert!(!normal.is_any_secret_seed());
        assert_eq!(normal.canonical_seed_u64(), None);
        assert_eq!(secret_seed_from_u64(12345), SecretSeedProfile::default());
    }
}
