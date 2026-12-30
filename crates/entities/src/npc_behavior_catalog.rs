//! Exact Terraria 1.4.5.0 (`curRelease 315`) per-NPC hitbox, Hit/Death SoundID, knockback resistance,
//! physics flags, coin drop value, and `NPCID.Sets.DebuffImmunitySets` bitmask catalog.

/// Behavioral flags for [`CatalogNpcBehavior::flags`].
pub mod npc_beh_flag {
    /// `NPC.noGravity` — immune to gravity (flyers, worms, ghosts, bosses).
    pub const NO_GRAVITY: u16 = 1 << 0;
    /// `NPC.noTileCollide` — passes through solid blocks.
    pub const NO_TILE_COLLIDE: u16 = 1 << 1;
    /// `NPC.lavaImmune` — immune to lava damage & burning.
    pub const LAVA_IMMUNE: u16 = 1 << 2;
    /// `NPC.trapImmune` — immune to dart/flame/spiky-ball traps.
    pub const TRAP_IMMUNE: u16 = 1 << 3;
    /// `NPC.boss` — boss entity (displays boss health bar & drops treasure bags).
    pub const BOSS: u16 = 1 << 4;
    /// `NPC.townNPC` — Town NPC.
    pub const TOWN_NPC: u16 = 1 << 5;
    /// `NPC.friendly` — friendly entity (does not harm players).
    pub const FRIENDLY: u16 = 1 << 6;
}

/// Debuff immunity bitmask flags for [`CatalogNpcBehavior::buff_immune_mask`].
pub mod npc_debuff_immune {
    /// Buff 20 (`Poisoned`).
    pub const POISONED: u16 = 1 << 0;
    /// Buff 24 (`OnFire`).
    pub const ON_FIRE: u16 = 1 << 1;
    /// Buff 31 (`Confused`).
    pub const CONFUSED: u16 = 1 << 2;
    /// Buff 39 (`CursedInferno`).
    pub const CURSED_INFERNO: u16 = 1 << 3;
    /// Buff 44 (`Frostburn`).
    pub const FROSTBURN: u16 = 1 << 4;
    /// Buff 69 (`Ichor`).
    pub const ICHOR: u16 = 1 << 5;
    /// Buff 70 (`Venom`).
    pub const VENOM: u16 = 1 << 6;
    /// Buff 153 (`ShadowFlame`).
    pub const SHADOWFLAME: u16 = 1 << 7;
    /// Buff 189 (`Daybreak`).
    pub const DAYBREAK: u16 = 1 << 8;
    /// Buff 204 (`Oiled`).
    pub const OILED: u16 = 1 << 9;
    /// Buff 323 (`OnFire3` / Hellfire).
    pub const ON_FIRE_3: u16 = 1 << 10;
    /// Buff 324 (`Frostburn2` / Frostbite).
    pub const FROSTBURN_2: u16 = 1 << 11;
    /// Buff 353 (`Shimmer`).
    pub const SHIMMER: u16 = 1 << 12;
}

/// Exact Terraria 1.4.5.0 per-NPC behavior, audio, and debuff-immunity profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogNpcBehavior {
    /// Canonical Terraria `NPCID` / netID (`-65..=696`).
    pub npc_id: i16,
    /// Hitbox width in pixels (`0` = default).
    pub width: u16,
    /// Hitbox height in pixels (`0` = default).
    pub height: u16,
    /// `SoundID.NPCHit{n}` style (`0` = default `1`).
    pub hit_sound: u8,
    /// `SoundID.NPCDeath{n}` style (`0` = default `1`).
    pub death_sound: u8,
    /// Knockback multiplier in percent (`100` = normal, `0` = immune).
    pub knockback_resist_pct: u8,
    /// Base coin drop value in copper coins.
    pub value_copper: u32,
    /// Physics & classification flags ([`npc_beh_flag`]).
    pub flags: u16,
    /// Debuff immunity bitmask ([`npc_debuff_immune`]).
    pub buff_immune_mask: u16,
}

impl CatalogNpcBehavior {
    /// Knockback multiplier as `f32` (`0.0..=2.55`).
    #[inline]
    pub const fn knockback_resist_f32(&self) -> f32 {
        self.knockback_resist_pct as f32 / 100.0
    }
    /// Returns `true` if `NPC.noGravity` is set.
    #[inline]
    pub const fn no_gravity(&self) -> bool {
        (self.flags & npc_beh_flag::NO_GRAVITY) != 0
    }
    /// Returns `true` if `NPC.noTileCollide` is set.
    #[inline]
    pub const fn no_tile_collide(&self) -> bool {
        (self.flags & npc_beh_flag::NO_TILE_COLLIDE) != 0
    }
    /// Returns `true` if `NPC.lavaImmune` is set.
    #[inline]
    pub const fn lava_immune(&self) -> bool {
        (self.flags & npc_beh_flag::LAVA_IMMUNE) != 0
    }
    /// Returns `true` if `NPC.trapImmune` is set.
    #[inline]
    pub const fn trap_immune(&self) -> bool {
        (self.flags & npc_beh_flag::TRAP_IMMUNE) != 0
    }
    /// Returns `true` if `NPC.boss` is set.
    #[inline]
    pub const fn is_boss(&self) -> bool {
        (self.flags & npc_beh_flag::BOSS) != 0
    }
    /// Returns `true` if `NPC.townNPC` is set.
    #[inline]
    pub const fn is_town_npc(&self) -> bool {
        (self.flags & npc_beh_flag::TOWN_NPC) != 0
    }
    /// Returns `true` if `NPC.friendly` is set.
    #[inline]
    pub const fn is_friendly(&self) -> bool {
        (self.flags & npc_beh_flag::FRIENDLY) != 0
    }
}

/// Number of explicit NPC profiles in [`NPC_BEHAVIOR_CATALOG`].
pub const TERRARIA_NPC_BEHAVIOR_CATALOG_LEN: usize = 691;

/// Sorted static slice of Terraria 1.4.5.0 per-NPC behavior profiles.
#[rustfmt::skip]
pub const NPC_BEHAVIOR_CATALOG: &[CatalogNpcBehavior] = &[
    CatalogNpcBehavior { npc_id: -15, width: 0, height: 44, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -10, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -9, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 10, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -8, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 8, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -7, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 10, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -6, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 20, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -5, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 10, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -4, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 10000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -3, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 3, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -2, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: -1, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 1, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 2, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 3, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 4, width: 100, height: 110, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 30000, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 5, width: 20, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 6, width: 30, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 90, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 7, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 140, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 8, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 140, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 9, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 140, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 10, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 40, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 11, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 40, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 12, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 40, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 13, width: 38, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 800, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 14, width: 38, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 800, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 15, width: 38, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 800, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 16, width: 36, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 60, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 17, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 18, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 19, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 20, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 21, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 22, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 23, width: 22, height: 22, hit_sound: 3, death_sound: 3, knockback_resist_pct: 40, value_copper: 80, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 24, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 350, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 25, width: 16, height: 16, hit_sound: 3, death_sound: 3, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 26, width: 18, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 27, width: 18, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 28, width: 18, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 150, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 29, width: 18, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 60, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 30, width: 16, height: 16, hit_sound: 3, death_sound: 3, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 31, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 80, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 32, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 60, value_copper: 140, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 33, width: 16, height: 16, hit_sound: 3, death_sound: 3, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 34, width: 26, height: 28, hit_sound: 2, death_sound: 2, knockback_resist_pct: 20, value_copper: 150, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 35, width: 80, height: 102, hit_sound: 2, death_sound: 2, knockback_resist_pct: 0, value_copper: 50000, flags: 0x0013, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 36, width: 52, height: 52, hit_sound: 2, death_sound: 2, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 37, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 38, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 39, width: 22, height: 22, hit_sound: 2, death_sound: 5, knockback_resist_pct: 0, value_copper: 1200, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 40, width: 22, height: 22, hit_sound: 2, death_sound: 5, knockback_resist_pct: 0, value_copper: 1200, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 41, width: 22, height: 22, hit_sound: 2, death_sound: 5, knockback_resist_pct: 0, value_copper: 1200, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 42, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 200, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 43, width: 30, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 350, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 44, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 250, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 45, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 60, value_copper: 5000, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 46, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 47, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 48, width: 24, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 60, value_copper: 300, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 49, width: 22, height: 18, hit_sound: 1, death_sound: 4, knockback_resist_pct: 80, value_copper: 90, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 50, width: 98, height: 92, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0010, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 51, width: 22, height: 18, hit_sound: 1, death_sound: 4, knockback_resist_pct: 80, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 52, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 53, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 54, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 55, width: 20, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 56, width: 30, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 90, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 57, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 58, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 50, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 59, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0004, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 60, width: 22, height: 18, hit_sound: 1, death_sound: 4, knockback_resist_pct: 80, value_copper: 120, flags: 0x0004, buff_immune_mask: 0x0402 },
    CatalogNpcBehavior { npc_id: 61, width: 36, height: 36, hit_sound: 28, death_sound: 31, knockback_resist_pct: 80, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 62, width: 28, height: 48, hit_sound: 21, death_sound: 24, knockback_resist_pct: 80, value_copper: 300, flags: 0x0004, buff_immune_mask: 0x0486 },
    CatalogNpcBehavior { npc_id: 63, width: 26, height: 26, hit_sound: 25, death_sound: 28, knockback_resist_pct: 100, value_copper: 100, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 64, width: 26, height: 26, hit_sound: 25, death_sound: 28, knockback_resist_pct: 100, value_copper: 100, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 65, width: 100, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 400, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 66, width: 28, height: 48, hit_sound: 21, death_sound: 24, knockback_resist_pct: 80, value_copper: 1000, flags: 0x0004, buff_immune_mask: 0x0486 },
    CatalogNpcBehavior { npc_id: 67, width: 28, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 68, width: 80, height: 102, hit_sound: 2, death_sound: 2, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 69, width: 24, height: 24, hit_sound: 31, death_sound: 34, knockback_resist_pct: 0, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 70, width: 34, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x044F },
    CatalogNpcBehavior { npc_id: 71, width: 36, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 60, value_copper: 150, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 72, width: 34, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 73, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 74, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 75, width: 20, height: 20, hit_sound: 5, death_sound: 7, knockback_resist_pct: 60, value_copper: 350, flags: 0x0001, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 76, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 77, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 78, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 60, value_copper: 600, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 79, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 700, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 80, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 55, value_copper: 700, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 81, width: 40, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 82, width: 24, height: 44, hit_sound: 54, death_sound: 52, knockback_resist_pct: 70, value_copper: 500, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 83, width: 40, height: 40, hit_sound: 4, death_sound: 6, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 84, width: 40, height: 40, hit_sound: 4, death_sound: 6, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 85, width: 24, height: 24, hit_sound: 4, death_sound: 6, knockback_resist_pct: 30, value_copper: 100000, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 86, width: 46, height: 42, hit_sound: 12, death_sound: 18, knockback_resist_pct: 30, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 87, width: 32, height: 32, hit_sound: 7, death_sound: 8, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 88, width: 32, height: 32, hit_sound: 7, death_sound: 8, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 89, width: 32, height: 32, hit_sound: 7, death_sound: 8, knockback_resist_pct: 0, value_copper: 2000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 90, width: 32, height: 32, hit_sound: 7, death_sound: 8, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 91, width: 32, height: 32, hit_sound: 7, death_sound: 8, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 92, width: 32, height: 32, hit_sound: 7, death_sound: 8, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 93, width: 26, height: 20, hit_sound: 1, death_sound: 4, knockback_resist_pct: 75, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 94, width: 44, height: 44, hit_sound: 1, death_sound: 1, knockback_resist_pct: 55, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 95, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 300, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 96, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 300, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 97, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 300, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 98, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 700, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 99, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 700, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 100, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 700, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 101, width: 30, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 20, value_copper: 600, flags: 0x0003, buff_immune_mask: 0x000C },
    CatalogNpcBehavior { npc_id: 102, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 103, width: 26, height: 26, hit_sound: 25, death_sound: 28, knockback_resist_pct: 100, value_copper: 800, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 104, width: 18, height: 40, hit_sound: 6, death_sound: 1, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 105, width: 18, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 106, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 107, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 108, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 109, width: 34, height: 78, hit_sound: 1, death_sound: 2, knockback_resist_pct: 20, value_copper: 10000, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 110, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 55, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 111, width: 18, height: 38, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 112, width: 16, height: 16, hit_sound: 0, death_sound: 9, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 113, width: 100, height: 100, hit_sound: 8, death_sound: 10, knockback_resist_pct: 0, value_copper: 80000, flags: 0x0013, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 114, width: 100, height: 100, hit_sound: 8, death_sound: 10, knockback_resist_pct: 0, value_copper: 80000, flags: 0x0003, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 115, width: 30, height: 30, hit_sound: 9, death_sound: 11, knockback_resist_pct: 110, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 116, width: 30, height: 32, hit_sound: 9, death_sound: 12, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 117, width: 14, height: 14, hit_sound: 9, death_sound: 12, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 118, width: 14, height: 14, hit_sound: 9, death_sound: 12, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 119, width: 14, height: 14, hit_sound: 9, death_sound: 12, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 120, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 40, value_copper: 600, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 121, width: 40, height: 30, hit_sound: 1, death_sound: 0, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 122, width: 20, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 600, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 123, width: 18, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 124, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 125, width: 100, height: 110, hit_sound: 1, death_sound: 14, knockback_resist_pct: 0, value_copper: 120000, flags: 0x0013, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 126, width: 100, height: 110, hit_sound: 1, death_sound: 14, knockback_resist_pct: 0, value_copper: 120000, flags: 0x0013, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 127, width: 80, height: 102, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 120000, flags: 0x0013, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 128, width: 52, height: 52, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 129, width: 52, height: 52, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 130, width: 52, height: 52, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 131, width: 52, height: 52, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 132, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 65, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 133, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 134, width: 38, height: 38, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 120000, flags: 0x0013, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 135, width: 38, height: 38, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 136, width: 38, height: 38, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 137, width: 26, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 75, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 138, width: 24, height: 18, hit_sound: 1, death_sound: 6, knockback_resist_pct: 85, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 139, width: 30, height: 30, hit_sound: 4, death_sound: 14, knockback_resist_pct: 80, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 140, width: 18, height: 40, hit_sound: 4, death_sound: 6, knockback_resist_pct: 40, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 141, width: 34, height: 28, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0041 },
    CatalogNpcBehavior { npc_id: 142, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 143, width: 26, height: 40, hit_sound: 11, death_sound: 15, knockback_resist_pct: 60, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 144, width: 26, height: 40, hit_sound: 11, death_sound: 15, knockback_resist_pct: 60, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 145, width: 26, height: 40, hit_sound: 11, death_sound: 15, knockback_resist_pct: 60, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 146, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 147, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 50, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 148, width: 16, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 149, width: 16, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 150, width: 22, height: 22, hit_sound: 1, death_sound: 4, knockback_resist_pct: 80, value_copper: 250, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 151, width: 22, height: 22, hit_sound: 1, death_sound: 4, knockback_resist_pct: 60, value_copper: 400, flags: 0x0004, buff_immune_mask: 0x0402 },
    CatalogNpcBehavior { npc_id: 152, width: 38, height: 34, hit_sound: 1, death_sound: 4, knockback_resist_pct: 65, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 153, width: 46, height: 32, hit_sound: 24, death_sound: 27, knockback_resist_pct: 30, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 154, width: 46, height: 32, hit_sound: 24, death_sound: 27, knockback_resist_pct: 30, value_copper: 450, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 155, width: 46, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 156, width: 28, height: 48, hit_sound: 21, death_sound: 24, knockback_resist_pct: 50, value_copper: 1200, flags: 0x0004, buff_immune_mask: 0x0486 },
    CatalogNpcBehavior { npc_id: 157, width: 74, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 158, width: 22, height: 22, hit_sound: 1, death_sound: 6, knockback_resist_pct: 75, value_copper: 5000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 159, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 40, value_copper: 5000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 160, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 161, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 162, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 30, value_copper: 600, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 163, width: 50, height: 20, hit_sound: 29, death_sound: 32, knockback_resist_pct: 25, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 164, width: 50, height: 20, hit_sound: 29, death_sound: 32, knockback_resist_pct: 25, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 165, width: 36, height: 36, hit_sound: 29, death_sound: 32, knockback_resist_pct: 25, value_copper: 100, flags: 0x0001, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 166, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 20, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 167, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 168, width: 16, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 169, width: 18, height: 40, hit_sound: 5, death_sound: 7, knockback_resist_pct: 60, value_copper: 1500, flags: 0x0001, buff_immune_mask: 0x0815 },
    CatalogNpcBehavior { npc_id: 170, width: 44, height: 36, hit_sound: 27, death_sound: 30, knockback_resist_pct: 50, value_copper: 2000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 171, width: 44, height: 36, hit_sound: 27, death_sound: 30, knockback_resist_pct: 50, value_copper: 2000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 172, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 30, value_copper: 5000, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 173, width: 30, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 90, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 174, width: 52, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 450, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 175, width: 30, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 25, value_copper: 650, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 176, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 600, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 177, width: 58, height: 44, hit_sound: 22, death_sound: 25, knockback_resist_pct: 50, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 178, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 179, width: 40, height: 40, hit_sound: 4, death_sound: 6, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 180, width: 44, height: 36, hit_sound: 27, death_sound: 30, knockback_resist_pct: 50, value_copper: 2000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 181, width: 18, height: 44, hit_sound: 1, death_sound: 2, knockback_resist_pct: 40, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 182, width: 24, height: 62, hit_sound: 1, death_sound: 2, knockback_resist_pct: 70, value_copper: 500, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 183, width: 40, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 184, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 185, width: 28, height: 28, hit_sound: 1, death_sound: 1, knockback_resist_pct: 110, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 186, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 65, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 187, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 55, value_copper: 55, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 188, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 189, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 55, value_copper: 70, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 190, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 191, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 85, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 192, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 193, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 194, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 195, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 196, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 197, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 45, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0811 },
    CatalogNpcBehavior { npc_id: 198, width: 18, height: 40, hit_sound: 26, death_sound: 29, knockback_resist_pct: 40, value_copper: 650, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 199, width: 42, height: 30, hit_sound: 26, death_sound: 29, knockback_resist_pct: 0, value_copper: 650, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 200, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 60, value_copper: 65, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 201, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 202, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 120, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 203, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 110, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 204, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 300, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 205, width: 40, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 40, value_copper: 600, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 206, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 207, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 208, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 209, width: 18, height: 40, hit_sound: 4, death_sound: 1, knockback_resist_pct: 25, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 210, width: 12, height: 12, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 211, width: 8, height: 8, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 212, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 40, value_copper: 700, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 213, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 20, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 214, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 215, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 35, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 216, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 50000, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 217, width: 28, height: 20, hit_sound: 1, death_sound: 16, knockback_resist_pct: 100, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 218, width: 28, height: 20, hit_sound: 1, death_sound: 16, knockback_resist_pct: 100, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 219, width: 28, height: 20, hit_sound: 1, death_sound: 16, knockback_resist_pct: 100, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 220, width: 28, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 221, width: 26, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 100, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 222, width: 66, height: 66, hit_sound: 1, death_sound: 66, knockback_resist_pct: 0, value_copper: 50000, flags: 0x0013, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 223, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 70, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 224, width: 32, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 300, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 225, width: 38, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 75, value_copper: 200, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 226, width: 34, height: 50, hit_sound: 23, death_sound: 26, knockback_resist_pct: 65, value_copper: 400, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 227, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 228, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 229, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 230, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 231, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 200, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 232, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 60, value_copper: 200, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 233, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 45, value_copper: 200, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 234, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 55, value_copper: 200, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 235, width: 34, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 60, value_copper: 200, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 236, width: 50, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 25, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 237, width: 36, height: 36, hit_sound: 1, death_sound: 1, knockback_resist_pct: 25, value_copper: 1000, flags: 0x0001, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 238, width: 36, height: 36, hit_sound: 29, death_sound: 32, knockback_resist_pct: 25, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 239, width: 50, height: 20, hit_sound: 20, death_sound: 23, knockback_resist_pct: 50, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 240, width: 36, height: 36, hit_sound: 20, death_sound: 23, knockback_resist_pct: 50, value_copper: 130, flags: 0x0001, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 241, width: 18, height: 20, hit_sound: 13, death_sound: 19, knockback_resist_pct: 100, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 242, width: 26, height: 26, hit_sound: 13, death_sound: 19, knockback_resist_pct: 100, value_copper: 800, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 243, width: 30, height: 114, hit_sound: 5, death_sound: 7, knockback_resist_pct: 5, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0815 },
    CatalogNpcBehavior { npc_id: 244, width: 60, height: 42, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 245, width: 140, height: 140, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0010, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 246, width: 70, height: 70, hit_sound: 4, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 247, width: 40, height: 30, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 248, width: 40, height: 30, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 249, width: 70, height: 70, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 250, width: 34, height: 26, hit_sound: 30, death_sound: 33, knockback_resist_pct: 30, value_copper: 300, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 251, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 30, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 252, width: 32, height: 32, hit_sound: 46, death_sound: 48, knockback_resist_pct: 70, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 253, width: 24, height: 44, hit_sound: 49, death_sound: 51, knockback_resist_pct: 60, value_copper: 1500, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 254, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 255, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 30, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 256, width: 26, height: 26, hit_sound: 1, death_sound: 6, knockback_resist_pct: 100, value_copper: 1200, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 257, width: 44, height: 34, hit_sound: 1, death_sound: 6, knockback_resist_pct: 30, value_copper: 1300, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 258, width: 30, height: 24, hit_sound: 45, death_sound: 47, knockback_resist_pct: 30, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 259, width: 20, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 350, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 260, width: 36, height: 36, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 1250, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 261, width: 12, height: 12, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 262, width: 86, height: 86, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0013, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 263, width: 40, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 264, width: 24, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 265, width: 18, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 266, width: 160, height: 110, hit_sound: 9, death_sound: 11, knockback_resist_pct: 45, value_copper: 50000, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 267, width: 30, height: 30, hit_sound: 9, death_sound: 11, knockback_resist_pct: 80, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 268, width: 28, height: 56, hit_sound: 13, death_sound: 19, knockback_resist_pct: 60, value_copper: 450, flags: 0x0001, buff_immune_mask: 0x0021 },
    CatalogNpcBehavior { npc_id: 269, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 30, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 270, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 20, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 271, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 25, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 272, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 35, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 273, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 15, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 274, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 275, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 15, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 276, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 20, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 277, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 278, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 30, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 279, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 20, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 280, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 281, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 60, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 282, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 283, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 55, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 284, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 285, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 70, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 286, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 65, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 287, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 30, value_copper: 2000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 288, width: 20, height: 20, hit_sound: 36, death_sound: 39, knockback_resist_pct: 20, value_copper: 500, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 289, width: 44, height: 44, hit_sound: 2, death_sound: 2, knockback_resist_pct: 20, value_copper: 150, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 290, width: 34, height: 62, hit_sound: 4, death_sound: 6, knockback_resist_pct: 0, value_copper: 50000, flags: 0x0000, buff_immune_mask: 0x0025 },
    CatalogNpcBehavior { npc_id: 291, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 292, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 293, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 294, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 90, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 295, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 70, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 296, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 60, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 297, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 298, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 299, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 300, width: 14, height: 12, hit_sound: 1, death_sound: 4, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 301, width: 36, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 85, value_copper: 50, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 302, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 303, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 304, width: 34, height: 28, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 305, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 306, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 307, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 25, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 308, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 35, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 309, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 310, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 311, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 312, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 25, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 313, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 35, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 314, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 315, width: 74, height: 70, hit_sound: 12, death_sound: 18, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 316, width: 24, height: 44, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 90, flags: 0x0003, buff_immune_mask: 0x0FFF },
    CatalogNpcBehavior { npc_id: 317, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 318, width: 30, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 65, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 319, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 60, value_copper: 85, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 320, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 105, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 321, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 30, value_copper: 120, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 322, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 65, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 323, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 120, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 324, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 325, width: 164, height: 154, hit_sound: 7, death_sound: 5, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 326, width: 18, height: 40, hit_sound: 7, death_sound: 6, knockback_resist_pct: 20, value_copper: 2000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 327, width: 100, height: 100, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 50000, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 328, width: 80, height: 80, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 329, width: 46, height: 30, hit_sound: 1, death_sound: 5, knockback_resist_pct: 30, value_copper: 3000, flags: 0x0000, buff_immune_mask: 0x0403 },
    CatalogNpcBehavior { npc_id: 330, width: 24, height: 44, hit_sound: 1, death_sound: 6, knockback_resist_pct: 40, value_copper: 4500, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 331, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 332, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 333, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 334, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 335, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 336, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 25, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 337, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 338, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 339, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 340, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 25, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 341, width: 24, height: 24, hit_sound: 4, death_sound: 6, knockback_resist_pct: 25, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 342, width: 18, height: 40, hit_sound: 7, death_sound: 6, knockback_resist_pct: 20, value_copper: 1800, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 343, width: 38, height: 78, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 3000, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 344, width: 172, height: 130, hit_sound: 7, death_sound: 5, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0000, buff_immune_mask: 0x0815 },
    CatalogNpcBehavior { npc_id: 345, width: 130, height: 140, hit_sound: 7, death_sound: 5, knockback_resist_pct: 0, value_copper: 50000, flags: 0x0003, buff_immune_mask: 0x0815 },
    CatalogNpcBehavior { npc_id: 346, width: 112, height: 140, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 10000, flags: 0x0000, buff_immune_mask: 0x0815 },
    CatalogNpcBehavior { npc_id: 347, width: 50, height: 50, hit_sound: 4, death_sound: 14, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 348, width: 28, height: 76, hit_sound: 1, death_sound: 1, knockback_resist_pct: 40, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 349, width: 28, height: 76, hit_sound: 1, death_sound: 1, knockback_resist_pct: 10, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 350, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 45, value_copper: 900, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 351, width: 18, height: 90, hit_sound: 1, death_sound: 1, knockback_resist_pct: 10, value_copper: 3000, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 352, width: 54, height: 54, hit_sound: 1, death_sound: 6, knockback_resist_pct: 40, value_copper: 500, flags: 0x0003, buff_immune_mask: 0x0815 },
    CatalogNpcBehavior { npc_id: 353, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 354, width: 18, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 355, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 356, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 357, width: 10, height: 4, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 358, width: 12, height: 12, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 359, width: 12, height: 12, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 360, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 361, width: 12, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 362, width: 22, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 363, width: 28, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 364, width: 22, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 365, width: 28, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 366, width: 26, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 367, width: 26, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 368, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 369, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 370, width: 150, height: 100, hit_sound: 14, death_sound: 20, knockback_resist_pct: 0, value_copper: 250000, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 371, width: 36, height: 36, hit_sound: 3, death_sound: 3, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 372, width: 120, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 373, width: 100, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 374, width: 20, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 375, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 376, width: 34, height: 8, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 377, width: 14, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 378, width: 20, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 450, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 379, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 380, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 381, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 383, width: 18, height: 40, hit_sound: 39, death_sound: 57, knockback_resist_pct: 25, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 384, width: 18, height: 40, hit_sound: 43, death_sound: 45, knockback_resist_pct: 100, value_copper: 0, flags: 0x0002, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 385, width: 18, height: 40, hit_sound: 39, death_sound: 57, knockback_resist_pct: 0, value_copper: 600, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 386, width: 18, height: 40, hit_sound: 39, death_sound: 57, knockback_resist_pct: 40, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 387, width: 20, height: 50, hit_sound: 53, death_sound: 56, knockback_resist_pct: 0, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 388, width: 40, height: 30, hit_sound: 42, death_sound: 44, knockback_resist_pct: 40, value_copper: 1000, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 389, width: 18, height: 40, hit_sound: 39, death_sound: 57, knockback_resist_pct: 30, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 390, width: 18, height: 40, hit_sound: 39, death_sound: 57, knockback_resist_pct: 100, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 391, width: 60, height: 40, hit_sound: 51, death_sound: 54, knockback_resist_pct: 10, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 392, width: 150, height: 80, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 393, width: 40, height: 16, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 394, width: 46, height: 36, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 395, width: 120, height: 90, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0013, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 396, width: 38, height: 56, hit_sound: 57, death_sound: 62, knockback_resist_pct: 0, value_copper: 0, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 397, width: 46, height: 66, hit_sound: 57, death_sound: 62, knockback_resist_pct: 0, value_copper: 0, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 398, width: 46, height: 66, hit_sound: 57, death_sound: 0, knockback_resist_pct: 0, value_copper: 1000000, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 399, width: 42, height: 72, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 400, width: 60, height: 60, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 401, width: 30, height: 30, hit_sound: 57, death_sound: 62, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 402, width: 32, height: 32, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 403, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 404, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 405, width: 44, height: 44, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 406, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 40, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 407, width: 40, height: 60, hit_sound: 1, death_sound: 1, knockback_resist_pct: 3, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 408, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 409, width: 34, height: 42, hit_sound: 6, death_sound: 1, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 410, width: 22, height: 22, hit_sound: 1, death_sound: 5, knockback_resist_pct: 30, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 411, width: 22, height: 56, hit_sound: 6, death_sound: 1, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 412, width: 20, height: 20, hit_sound: 11, death_sound: 22, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 413, width: 20, height: 20, hit_sound: 11, death_sound: 22, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 414, width: 20, height: 20, hit_sound: 8, death_sound: 22, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 415, width: 60, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 20, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 416, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 20, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 417, width: 46, height: 52, hit_sound: 7, death_sound: 5, knockback_resist_pct: 0, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 418, width: 38, height: 38, hit_sound: 3, death_sound: 3, knockback_resist_pct: 20, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 419, width: 22, height: 56, hit_sound: 1, death_sound: 1, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 420, width: 40, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 421, width: 44, height: 44, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 422, width: 130, height: 270, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 423, width: 50, height: 44, hit_sound: 6, death_sound: 1, knockback_resist_pct: 20, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 424, width: 22, height: 56, hit_sound: 1, death_sound: 5, knockback_resist_pct: 60, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 425, width: 30, height: 56, hit_sound: 1, death_sound: 6, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 426, width: 50, height: 62, hit_sound: 1, death_sound: 6, knockback_resist_pct: 30, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 427, width: 40, height: 28, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 428, width: 24, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 429, width: 22, height: 56, hit_sound: 1, death_sound: 5, knockback_resist_pct: 60, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 430, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 431, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0810 },
    CatalogNpcBehavior { npc_id: 432, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 65, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 433, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 55, value_copper: 55, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 434, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 435, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 55, value_copper: 70, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 436, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 60, value_copper: 65, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 437, width: 54, height: 54, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 438, width: 22, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 439, width: 24, height: 50, hit_sound: 55, death_sound: 59, knockback_resist_pct: 0, value_copper: 100000, flags: 0x0013, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 440, width: 24, height: 50, hit_sound: 2, death_sound: 2, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 441, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 442, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 443, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 444, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 445, width: 12, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 446, width: 14, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 447, width: 14, height: 12, hit_sound: 1, death_sound: 4, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 448, width: 10, height: 4, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 449, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 450, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 130, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 451, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 120, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 452, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 110, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 453, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 454, width: 32, height: 32, hit_sound: 56, death_sound: 60, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 455, width: 32, height: 32, hit_sound: 56, death_sound: 60, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 456, width: 32, height: 32, hit_sound: 56, death_sound: 60, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 457, width: 32, height: 32, hit_sound: 56, death_sound: 60, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 458, width: 32, height: 32, hit_sound: 56, death_sound: 60, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 459, width: 32, height: 32, hit_sound: 56, death_sound: 60, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 460, width: 18, height: 40, hit_sound: 7, death_sound: 17, knockback_resist_pct: 25, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 461, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 462, width: 20, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 600, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 463, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 10, value_copper: 3000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 464, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 465, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 466, width: 18, height: 40, hit_sound: 48, death_sound: 50, knockback_resist_pct: 50, value_copper: 1500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 467, width: 22, height: 22, hit_sound: 34, death_sound: 37, knockback_resist_pct: 70, value_copper: 900, flags: 0x0001, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 468, width: 18, height: 40, hit_sound: 35, death_sound: 38, knockback_resist_pct: 60, value_copper: 1300, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 469, width: 38, height: 26, hit_sound: 47, death_sound: 49, knockback_resist_pct: 35, value_copper: 1300, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 470, width: 16, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 471, width: 18, height: 38, hit_sound: 40, death_sound: 42, knockback_resist_pct: 15, value_copper: 5000, flags: 0x0000, buff_immune_mask: 0x0084 },
    CatalogNpcBehavior { npc_id: 472, width: 40, height: 24, hit_sound: 52, death_sound: 55, knockback_resist_pct: 0, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0084 },
    CatalogNpcBehavior { npc_id: 473, width: 28, height: 44, hit_sound: 4, death_sound: 6, knockback_resist_pct: 10, value_copper: 30000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 474, width: 28, height: 44, hit_sound: 4, death_sound: 6, knockback_resist_pct: 10, value_copper: 30000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 475, width: 28, height: 44, hit_sound: 4, death_sound: 6, knockback_resist_pct: 10, value_copper: 30000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 476, width: 28, height: 44, hit_sound: 4, death_sound: 6, knockback_resist_pct: 10, value_copper: 30000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 477, width: 80, height: 50, hit_sound: 44, death_sound: 46, knockback_resist_pct: 20, value_copper: 50000, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 478, width: 34, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 479, width: 46, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 480, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 15, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 481, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 40, value_copper: 300, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 482, width: 28, height: 48, hit_sound: 41, death_sound: 43, knockback_resist_pct: 35, value_copper: 500, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 483, width: 20, height: 30, hit_sound: 7, death_sound: 6, knockback_resist_pct: 60, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 484, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 485, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 486, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 487, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 488, width: 18, height: 40, hit_sound: 15, death_sound: 2, knockback_resist_pct: 0, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 489, width: 18, height: 40, hit_sound: 18, death_sound: 21, knockback_resist_pct: 40, value_copper: 150, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 490, width: 28, height: 30, hit_sound: 19, death_sound: 22, knockback_resist_pct: 60, value_copper: 150, flags: 0x0001, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 491, width: 350, height: 120, hit_sound: 19, death_sound: 22, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 492, width: 30, height: 30, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 493, width: 130, height: 270, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 494, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 495, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 496, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 497, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 507, width: 130, height: 270, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 508, width: 50, height: 31, hit_sound: 31, death_sound: 34, knockback_resist_pct: 40, value_copper: 175, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 509, width: 40, height: 31, hit_sound: 32, death_sound: 35, knockback_resist_pct: 30, value_copper: 195, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 510, width: 34, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 700, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 511, width: 34, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 700, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 512, width: 34, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 700, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 513, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 130, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 514, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 130, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 515, width: 22, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 130, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 516, width: 26, height: 26, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 517, width: 130, height: 270, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 518, width: 22, height: 56, hit_sound: 1, death_sound: 1, knockback_resist_pct: 40, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 519, width: 26, height: 26, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 520, width: 34, height: 110, hit_sound: 4, death_sound: 14, knockback_resist_pct: 0, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 521, width: 60, height: 60, hit_sound: 1, death_sound: 6, knockback_resist_pct: 0, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0FFF },
    CatalogNpcBehavior { npc_id: 522, width: 26, height: 26, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 523, width: 42, height: 42, hit_sound: 1, death_sound: 6, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 530, width: 50, height: 20, hit_sound: 13, death_sound: 19, knockback_resist_pct: 50, value_copper: 600, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 531, width: 36, height: 36, hit_sound: 13, death_sound: 19, knockback_resist_pct: 50, value_copper: 600, flags: 0x0001, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 532, width: 32, height: 31, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 800, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 533, width: 28, height: 62, hit_sound: 1, death_sound: 6, knockback_resist_pct: 0, value_copper: 1200, flags: 0x0000, buff_immune_mask: 0x0FFF },
    CatalogNpcBehavior { npc_id: 534, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 30, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0402 },
    CatalogNpcBehavior { npc_id: 535, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 40, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 536, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 537, width: 30, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 75, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 538, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 539, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 540, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 541, width: 30, height: 76, hit_sound: 23, death_sound: 39, knockback_resist_pct: 5, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 542, width: 100, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 90, value_copper: 400, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 543, width: 100, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 400, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 544, width: 100, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 400, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 545, width: 100, height: 24, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 400, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 546, width: 30, height: 30, hit_sound: 11, death_sound: 15, knockback_resist_pct: 80, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 547, width: 16, height: 16, hit_sound: 11, death_sound: 15, knockback_resist_pct: 100, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 548, width: 40, height: 40, hit_sound: 0, death_sound: 15, knockback_resist_pct: 0, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 549, width: 78, height: 130, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 550, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 551, width: 190, height: 90, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 552, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 553, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 554, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 15, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 555, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 556, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 557, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 15, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 558, width: 38, height: 38, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 559, width: 38, height: 38, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 560, width: 38, height: 38, hit_sound: 0, death_sound: 0, knockback_resist_pct: 5, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 561, width: 26, height: 52, hit_sound: 0, death_sound: 0, knockback_resist_pct: 10, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 562, width: 26, height: 52, hit_sound: 0, death_sound: 0, knockback_resist_pct: 10, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 563, width: 26, height: 52, hit_sound: 0, death_sound: 0, knockback_resist_pct: 5, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 564, width: 34, height: 62, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0005, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 565, width: 34, height: 62, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0005, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 566, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 30, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 567, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 568, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 15, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 569, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 5, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 570, width: 42, height: 58, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 571, width: 42, height: 58, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 572, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 20, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 573, width: 18, height: 40, hit_sound: 0, death_sound: 0, knockback_resist_pct: 10, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 574, width: 38, height: 38, hit_sound: 0, death_sound: 0, knockback_resist_pct: 40, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 575, width: 38, height: 38, hit_sound: 0, death_sound: 0, knockback_resist_pct: 25, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 576, width: 96, height: 124, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 577, width: 96, height: 124, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 578, width: 30, height: 24, hit_sound: 0, death_sound: 0, knockback_resist_pct: 80, value_copper: 0, flags: 0x0007, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 579, width: 34, height: 8, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 580, width: 26, height: 26, hit_sound: 31, death_sound: 34, knockback_resist_pct: 50, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 581, width: 30, height: 22, hit_sound: 32, death_sound: 35, knockback_resist_pct: 50, value_copper: 90, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 582, width: 18, height: 18, hit_sound: 31, death_sound: 34, knockback_resist_pct: 75, value_copper: 40, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 583, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 584, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 585, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 586, width: 18, height: 40, hit_sound: 18, death_sound: 21, knockback_resist_pct: 0, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 587, width: 32, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 1000, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 588, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 589, width: 18, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 590, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 591, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 592, width: 20, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 593, width: 18, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 594, width: 20, height: 20, hit_sound: 0, death_sound: 63, knockback_resist_pct: 30, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 595, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 596, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 597, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 598, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 599, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 600, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 601, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 602, width: 22, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 603, width: 28, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 604, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 605, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 606, width: 10, height: 4, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 607, width: 20, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 608, width: 22, height: 26, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 609, width: 28, height: 22, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 610, width: 14, height: 12, hit_sound: 1, death_sound: 4, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 611, width: 18, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 612, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 613, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 614, width: 18, height: 20, hit_sound: 1, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 615, width: 20, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 616, width: 22, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 617, width: 22, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 618, width: 100, height: 100, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 619, width: 44, height: 44, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 500, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 620, width: 34, height: 58, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 621, width: 28, height: 28, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 622, width: 28, height: 28, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 623, width: 28, height: 28, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 624, width: 14, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 625, width: 22, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 626, width: 16, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 627, width: 16, height: 20, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 628, width: 22, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 0, value_copper: 50, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 629, width: 24, height: 24, hit_sound: 4, death_sound: 6, knockback_resist_pct: 30, value_copper: 100000, flags: 0x0000, buff_immune_mask: 0x0C17 },
    CatalogNpcBehavior { npc_id: 630, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 700, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 631, width: 36, height: 48, hit_sound: 41, death_sound: 43, knockback_resist_pct: 10, value_copper: 25000, flags: 0x0000, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 632, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 50, value_copper: 60, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 633, width: 18, height: 40, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 634, width: 22, height: 18, hit_sound: 1, death_sound: 4, knockback_resist_pct: 80, value_copper: 90, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 635, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 50, value_copper: 100, flags: 0x0000, buff_immune_mask: 0x0001 },
    CatalogNpcBehavior { npc_id: 636, width: 100, height: 100, hit_sound: 1, death_sound: 65, knockback_resist_pct: 0, value_copper: 250000, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 637, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 638, width: 18, height: 28, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 639, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 640, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 641, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 642, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 643, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 644, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 645, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 646, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 647, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 648, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 649, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 650, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 651, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 652, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 653, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0005, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 654, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0005, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 655, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0005, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 656, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 657, width: 114, height: 100, hit_sound: 1, death_sound: 64, knockback_resist_pct: 0, value_copper: 60000, flags: 0x0014, buff_immune_mask: 0x0407 },
    CatalogNpcBehavior { npc_id: 658, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 659, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 660, width: 40, height: 30, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 661, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0005, buff_immune_mask: 0x0406 },
    CatalogNpcBehavior { npc_id: 662, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 20, value_copper: 0, flags: 0x000F, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 663, width: 18, height: 40, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 664, width: 0, height: 0, hit_sound: 0, death_sound: 0, knockback_resist_pct: 100, value_copper: 0, flags: 0x0010, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 665, width: 16, height: 16, hit_sound: 3, death_sound: 3, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 666, width: 16, height: 16, hit_sound: 0, death_sound: 9, knockback_resist_pct: 0, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 667, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 668, width: 60, height: 154, hit_sound: 0, death_sound: 0, knockback_resist_pct: 0, value_copper: 0, flags: 0x0013, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 669, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 670, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 671, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 672, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 673, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 674, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 675, width: 14, height: 14, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 676, width: 24, height: 18, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 677, width: 10, height: 10, hit_sound: 1, death_sound: 1, knockback_resist_pct: 100, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 678, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 679, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 680, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 681, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 682, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 683, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 684, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 50, value_copper: 0, flags: 0x0060, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 685, width: 30, height: 28, hit_sound: 1, death_sound: 6, knockback_resist_pct: 30, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 686, width: 20, height: 20, hit_sound: 0, death_sound: 63, knockback_resist_pct: 30, value_copper: 0, flags: 0x0003, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 687, width: 18, height: 20, hit_sound: 1, death_sound: 6, knockback_resist_pct: 100, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 688, width: 32, height: 16, hit_sound: 1, death_sound: 1, knockback_resist_pct: 50, value_copper: 0, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 689, width: 18, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 80, value_copper: 0, flags: 0x0000, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 690, width: 28, height: 38, hit_sound: 58, death_sound: 67, knockback_resist_pct: 0, value_copper: 0, flags: 0x0004, buff_immune_mask: 0x1FFF },
    CatalogNpcBehavior { npc_id: 691, width: 18, height: 40, hit_sound: 1, death_sound: 2, knockback_resist_pct: 45, value_copper: 80, flags: 0x0000, buff_immune_mask: 0x0000 },
    CatalogNpcBehavior { npc_id: 692, width: 120, height: 34, hit_sound: 1, death_sound: 1, knockback_resist_pct: 70, value_copper: 10000, flags: 0x0001, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 693, width: 18, height: 40, hit_sound: 2, death_sound: 2, knockback_resist_pct: 60, value_copper: 160, flags: 0x0000, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 694, width: 44, height: 44, hit_sound: 0, death_sound: 52, knockback_resist_pct: 20, value_copper: 150, flags: 0x0003, buff_immune_mask: 0x0005 },
    CatalogNpcBehavior { npc_id: 695, width: 18, height: 18, hit_sound: 0, death_sound: 0, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
    CatalogNpcBehavior { npc_id: 696, width: 18, height: 18, hit_sound: 0, death_sound: 0, knockback_resist_pct: 50, value_copper: 0, flags: 0x0040, buff_immune_mask: 0x0004 },
];

/// Binary-searches [`NPC_BEHAVIOR_CATALOG`] by canonical `npc_id` (`-65..=696`).
#[inline]
pub fn lookup_npc_behavior(npc_id: i16) -> Option<&'static CatalogNpcBehavior> {
    NPC_BEHAVIOR_CATALOG
        .binary_search_by_key(&npc_id, |r| r.npc_id)
        .ok()
        .map(|i| &NPC_BEHAVIOR_CATALOG[i])
}

/// Returns the canonical `SoundID.NPCHit{n}` style (`1..=57`) for an NPC (`1` fallback).
#[inline]
pub fn npc_hit_sound_style(npc_id: i16) -> u8 {
    lookup_npc_behavior(npc_id)
        .map(|r| r.hit_sound)
        .filter(|&s| s > 0)
        .unwrap_or(1)
}

/// Returns the canonical `SoundID.NPCDeath{n}` style (`1..=68`) for an NPC (`1` fallback).
#[inline]
pub fn npc_death_sound_style(npc_id: i16) -> u8 {
    lookup_npc_behavior(npc_id)
        .map(|r| r.death_sound)
        .filter(|&s| s > 0)
        .unwrap_or(1)
}

/// Maps a Terraria `BuffID` to its [`npc_debuff_immune`] bit (`0` if untracked).
#[inline]
pub const fn debuff_id_to_immune_bit(buff_id: u16) -> u16 {
    match buff_id {
        20 => npc_debuff_immune::POISONED,
        24 => npc_debuff_immune::ON_FIRE,
        31 => npc_debuff_immune::CONFUSED,
        39 => npc_debuff_immune::CURSED_INFERNO,
        44 => npc_debuff_immune::FROSTBURN,
        69 => npc_debuff_immune::ICHOR,
        70 => npc_debuff_immune::VENOM,
        153 => npc_debuff_immune::SHADOWFLAME,
        189 => npc_debuff_immune::DAYBREAK,
        204 => npc_debuff_immune::OILED,
        323 => npc_debuff_immune::ON_FIRE_3,
        324 => npc_debuff_immune::FROSTBURN_2,
        353 => npc_debuff_immune::SHIMMER,
        _ => 0,
    }
}

/// Returns `true` if `npc_id` is immune to `buff_id` according to Terraria 1.4.5.0 `DebuffImmunitySets`.
#[inline]
pub fn npc_is_buff_immune(npc_id: i16, buff_id: u16) -> bool {
    let bit = debuff_id_to_immune_bit(buff_id);
    if bit == 0 {
        return false;
    }
    lookup_npc_behavior(npc_id)
        .map(|r| (r.buff_immune_mask & bit) != 0)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npc_behavior_catalog_is_sorted_and_matches_canonical_profiles() {
        assert_eq!(
            NPC_BEHAVIOR_CATALOG.len(),
            TERRARIA_NPC_BEHAVIOR_CATALOG_LEN
        );
        assert_eq!(TERRARIA_NPC_BEHAVIOR_CATALOG_LEN, 691);

        // Strictly increasing npc_id order and exact binary search round-trip for all 691 rows.
        for window in NPC_BEHAVIOR_CATALOG.windows(2) {
            assert!(
                window[0].npc_id < window[1].npc_id,
                "NPC_BEHAVIOR_CATALOG must be strictly sorted: {} >= {}",
                window[0].npc_id,
                window[1].npc_id
            );
        }
        for row in NPC_BEHAVIOR_CATALOG {
            assert_eq!(lookup_npc_behavior(row.npc_id), Some(row));
        }
        assert_eq!(lookup_npc_behavior(30000), None);

        // Blue/Green Slime (1): hit_sound 1, death_sound 1, Poisoned(20) immune, NOT OnFire(24) immune
        let slime = lookup_npc_behavior(1).expect("Slime (1) must exist");
        assert_eq!(slime.hit_sound, 1);
        assert_eq!(slime.death_sound, 1);
        assert_eq!(npc_hit_sound_style(1), 1);
        assert_eq!(npc_death_sound_style(1), 1);
        assert!(npc_is_buff_immune(1, 20));
        assert!(!npc_is_buff_immune(1, 24));
        assert!(!slime.lava_immune());

        // Skeleton (21): hit_sound 2, death_sound 2, immune to Poisoned(20)
        let skel = lookup_npc_behavior(21).expect("Skeleton (21) must exist");
        assert_eq!(skel.hit_sound, 2);
        assert_eq!(skel.death_sound, 2);
        assert_eq!(npc_hit_sound_style(21), 2);
        assert_eq!(npc_death_sound_style(21), 2);
        assert!(npc_is_buff_immune(21, 20));
        assert!(!npc_is_buff_immune(21, 24));

        // Fire Imp (24) & Demon (62): lava_immune == true, immune to OnFire(24) & OnFire3(323)
        for id in [24i16, 62] {
            let row = lookup_npc_behavior(id).expect("Underworld enemy must exist");
            assert!(row.lava_immune(), "NPC {id} must be lava_immune");
            assert!(npc_is_buff_immune(id, 24), "NPC {id} must be OnFire immune");
            assert!(
                npc_is_buff_immune(id, 323),
                "NPC {id} must be OnFire3 immune"
            );
        }

        // Wall of Flesh (113): immune to OnFire(24) & OnFire3(323), boss + no_gravity + no_tile_collide
        let wof = lookup_npc_behavior(113).expect("Wall of Flesh (113) must exist");
        assert!(wof.is_boss());
        assert!(npc_is_buff_immune(113, 24));
        assert!(npc_is_buff_immune(113, 323));

        // Eye of Cthulhu (4): boss, no_gravity, no_tile_collide, knockback immune (pct == 0)
        let eoc = lookup_npc_behavior(4).expect("Eye of Cthulhu (4) must exist");
        assert!(eoc.is_boss());
        assert!(eoc.no_gravity());
        assert!(eoc.no_tile_collide());
        assert_eq!(eoc.knockback_resist_pct, 0);
        assert_eq!(eoc.knockback_resist_f32(), 0.0);

        // Fallback sound style is 1 when missing or zero
        assert_eq!(npc_hit_sound_style(30000), 1);
        assert_eq!(npc_death_sound_style(30000), 1);
        assert_eq!(debuff_id_to_immune_bit(9999), 0);
        assert!(!npc_is_buff_immune(24, 9999));
    }
}
