//! Read-only preview of the documented v279 and v315 retail player prefixes.
//!
//! Field ordering adapted from Gopheria's MIT-licensed `player/player.go`.
//! Copyright (c) 2026 Nicola Worthington. See THIRD_PARTY_NOTICES.md.
//! This reads through the main inventory, not the complete player file. It must
//! never be used to rewrite a retail save or claim complete format validation.

use crate::save::{decrypt_player_payload, CharacterDifficulty, PlayerSaveData};
use std::{fmt::Write as _, io::Read, path::Path};
use terraria_core::ids::ItemId;
use terraria_items::item::Item;

pub const SUPPORTED_PREVIEW_VERSIONS: &[u32] = &[279, 315];
const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetailPlayerPreview {
    pub version: u32,
    pub revision: u32,
    pub favorite_flags: u64,
    pub name: String,
    pub difficulty: CharacterDifficulty,
    pub play_time_ticks: u64,
    pub hair: i32,
    pub hair_dye: u8,
    /// Present in v315; layout reference: MIT Terraria-Plr-Editor (Rizen).
    pub team: Option<u8>,
    pub hide_accessories: [u8; 2],
    pub hide_misc: u8,
    pub skin_variant: u8,
    pub health: i32,
    pub max_health: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub demon_heart_used: bool,
    pub biome_torches: [bool; 2],
    pub permanent_upgrades: [bool; 7],
    pub downed_dd2: bool,
    pub tax_money: i32,
    pub deaths: [i32; 2],
    pub colors: [[u8; 3]; 7],
    /// 10 functional slots followed by 10 social slots; equipment has implicit stack 1.
    pub equipment: [Item; 20],
    pub dyes: [Item; 10],
    /// 50 main slots, then 4 coin slots and 4 ammunition slots.
    pub inventory: [Item; 58],
    /// Bytes after the inspected prefix are retained without guessing their layout.
    pub unparsed_tail: Vec<u8>,
}

impl RetailPlayerPreview {
    pub fn read_source_file(path: &Path) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .map_err(|e| format!("Cannot open player file: {e}"))?
            .take((MAX_FILE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Cannot read player file: {e}"))?;
        if bytes.len() > MAX_FILE_BYTES {
            return Err("Player preview exceeds the 8 MiB input limit".into());
        }
        Ok(bytes)
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        Self::from_bytes(&Self::read_source_file(path)?)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_FILE_BYTES {
            return Err("Player preview exceeds the 8 MiB input limit".into());
        }
        if bytes.starts_with(b"relogic") {
            return Err("This is a Rust-owned profile, not a native retail player payload".into());
        }
        let decrypted;
        let plain = if bytes.get(4..11) == Some(b"relogic") {
            bytes
        } else {
            decrypted = decrypt_player_payload(bytes)?;
            decrypted.as_slice()
        };
        Self::read_prefix(plain)
    }

    fn read_prefix(plain: &[u8]) -> Result<Self, String> {
        let mut r = Reader {
            bytes: plain,
            offset: 0,
        };
        let version = r.u32()?;
        if r.take::<7>()? != *b"relogic" || r.byte()? != 3 {
            return Err("Invalid retail player header or file type".into());
        }
        if !SUPPORTED_PREVIEW_VERSIONS.contains(&version) {
            return Err(format!("Retail player version {version} is unsupported by this preview; supported prefix layouts: v279 and v315"));
        }
        let revision = r.u32()?;
        let favorite_flags = r.u64()?;
        let name = r.string()?;
        let mode = r.byte()?;
        if mode > 3 {
            return Err("Invalid retail character difficulty".into());
        }
        let difficulty = CharacterDifficulty::from_u8(mode);
        let play_time_ticks = r.u64()?;
        if play_time_ticks > i64::MAX as u64 {
            return Err("Negative retail play time".into());
        }
        let hair = r.i32()?;
        let hair_dye = r.byte()?;
        let team = if version == 315 {
            let value = r.byte()?;
            if value > 5 {
                return Err("Invalid retail team".into());
            }
            Some(value)
        } else {
            None
        };
        let hide_accessories = r.take()?;
        let hide_misc = r.byte()?;
        let skin_variant = r.byte()?;
        let health = r.i32()?;
        let max_health = r.i32()?;
        let mana = r.i32()?;
        let max_mana = r.i32()?;
        if hair < 0
            || health < 0
            || max_health <= 0
            || health > max_health
            || mana < 0
            || max_mana < 0
            || mana > max_mana
        {
            return Err("Invalid retail player stats".into());
        }
        let demon_heart_used = r.flag()?;
        let biome_torches = [r.flag()?, r.flag()?];
        let mut permanent_upgrades = [false; 7];
        for flag in &mut permanent_upgrades {
            *flag = r.flag()?;
        }
        let downed_dd2 = r.flag()?;
        let tax_money = r.i32()?;
        let deaths = [r.i32()?, r.i32()?];
        let mut colors = [[0; 3]; 7];
        for color in &mut colors {
            *color = r.take()?;
        }
        let mut equipment = [Item::EMPTY; 20];
        for item in &mut equipment {
            *item = r.equipment()?;
        }
        let mut dyes = [Item::EMPTY; 10];
        for item in &mut dyes {
            *item = r.equipment()?;
        }
        let mut inventory = [Item::EMPTY; 58];
        for item in &mut inventory {
            *item = r.inventory_item()?;
        }
        Ok(Self {
            version,
            revision,
            favorite_flags,
            name,
            difficulty,
            play_time_ticks,
            hair,
            hair_dye,
            team,
            hide_accessories,
            hide_misc,
            skin_variant,
            health,
            max_health,
            mana,
            max_mana,
            demon_heart_used,
            biome_torches,
            permanent_upgrades,
            downed_dd2,
            tax_money,
            deaths,
            colors,
            equipment,
            dyes,
            inventory,
            unparsed_tail: plain[r.offset..].to_vec(),
        })
    }

    pub fn report(&self) -> String {
        let mut out = format!("READ-ONLY RETAIL PLAYER PREFIX PREVIEW\nVersion: {}\nName: {:?}\nDifficulty: {}\nLife: {}/{}\nMana: {}/{}\nPlay time: {} seconds\nRevision: {}\nUnparsed tail: {} bytes\n",
            self.version,self.name,self.difficulty.name(),self.health,self.max_health,
            self.mana,self.max_mana,self.play_time_ticks/10_000_000,self.revision,self.unparsed_tail.len());
        if let Some(team) = self.team {
            let _ = writeln!(out, "Team: {team}");
        }
        for (section, items) in [
            ("Equipment", self.equipment.as_slice()),
            ("Dyes", self.dyes.as_slice()),
            ("Inventory/coins/ammo", self.inventory.as_slice()),
        ] {
            for (slot, item) in items.iter().enumerate().filter(|(_, i)| !i.is_empty()) {
                let _ = writeln!(
                    out,
                    "{section}[{slot}]: item={} stack={} prefix={} favorite={}",
                    item.id.0, item.stack, item.prefix, item.favorite
                );
            }
        }
        out.push_str(
            "Preview only: later sections are not validated or imported. No file was written.\n",
        );
        out
    }

    /// Explicit partial conversion for a Rust-owned profile. The caller must retain
    /// the complete source separately; this is not a retail-save writer.
    pub fn to_owned_profile(&self) -> PlayerSaveData {
        let mut data = PlayerSaveData {
            name: self.name.clone(),
            difficulty: self.difficulty,
            play_time_seconds: self.play_time_ticks / 10_000_000,
            hp: self.health,
            max_hp: self.max_health,
            mana: self.mana,
            max_mana: self.max_mana,
            demon_heart_used: self.demon_heart_used,
            hair: self.hair as u32,
            hair_color: self.colors[0],
            skin_color: self.colors[1],
            eye_color: self.colors[2],
            shirt_color: self.colors[3],
            under_shirt_color: self.colors[4],
            pants_color: self.colors[5],
            shoe_color: self.colors[6],
            ..Default::default()
        };
        data.inventory.copy_from_slice(&self.inventory[..50]);
        data.coins.copy_from_slice(&self.inventory[50..54]);
        data.ammo.copy_from_slice(&self.inventory[54..58]);
        data.armor.copy_from_slice(&self.equipment[..3]);
        let accessory_count = data.accessories.len();
        data.accessories
            .copy_from_slice(&self.equipment[3..3 + accessory_count]);
        data.vanity_armor.copy_from_slice(&self.equipment[10..13]);
        data.dyes = self.dyes;
        data
    }

    pub const IMPORT_LIMITS: &'static str = "Partial import: copies name, life/mana, inventory/coins/ammo, armor, six functional accessories and armor vanity into the Rust-owned profile; dyes and appearance are stored as metadata. Extra/social accessories, other loadouts, banks, buffs, pets/mounts, permanent-upgrade behavior, team and later sections are preserved in the source archive but are not applied to gameplay.";
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let end = self.offset.checked_add(N).ok_or("Player offset overflow")?;
        let bytes = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| format!("Truncated retail player prefix at byte {}", self.offset))?;
        self.offset = end;
        Ok(bytes.try_into().expect("fixed slice length"))
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take::<1>()?[0])
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.take()?))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take()?))
    }
    fn flag(&mut self) -> Result<bool, String> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("Invalid retail boolean".into()),
        }
    }
    fn string(&mut self) -> Result<String, String> {
        let mut len = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.byte()?;
            if shift == 28 && b > 15 {
                return Err("Invalid player name length encoding".into());
            }
            len |= u32::from(b & 127) << shift;
            if b & 128 == 0 {
                if len > 1024 {
                    return Err("Player name exceeds 1024 UTF-8 bytes".into());
                }
                let end = self.offset + len as usize;
                let bytes = self
                    .bytes
                    .get(self.offset..end)
                    .ok_or("Truncated player name")?;
                self.offset = end;
                return String::from_utf8(bytes.to_vec())
                    .map_err(|_| "Invalid UTF-8 player name".into());
            }
        }
        Err("Invalid player name length encoding".into())
    }
    fn equipment(&mut self) -> Result<Item, String> {
        let id = self.i32()?;
        let prefix = self.byte()?;
        if id < 0 {
            return Err("Invalid retail equipment ID".into());
        }
        Ok(if id == 0 {
            Item::EMPTY
        } else {
            Item {
                id: ItemId(id),
                stack: 1,
                prefix,
                favorite: false,
            }
        })
    }
    fn inventory_item(&mut self) -> Result<Item, String> {
        let id = self.i32()?;
        let stack = self.i32()?;
        let prefix = self.byte()?;
        let favorite = self.flag()?;
        if id < 0 || stack < 0 {
            return Err("Invalid retail inventory item".into());
        }
        Ok(if id == 0 || stack == 0 {
            Item::EMPTY
        } else {
            Item {
                id: ItemId(id),
                stack,
                prefix,
                favorite,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{encrypt_player_payload, PlayerSaveData};

    #[test]
    fn dotnet_v315_fixture_includes_team_and_converts_only_documented_fields() {
        let hex = include_str!("../tests/fixtures/native-v315-prefix.hex").trim();
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let preview = RetailPlayerPreview::from_bytes(&bytes).unwrap();
        assert_eq!(preview.version, 315);
        assert_eq!(preview.team, Some(5));
        assert_eq!(preview.name, "Fixture315");
        assert_eq!(preview.hide_accessories, [0x55, 0xaa]);
        assert_eq!(preview.tax_money, 19);
        assert_eq!(preview.colors[6], [19, 20, 21]);
        assert_eq!(preview.equipment[9].id, ItemId(54)); // Not one of the six runtime accessory slots.
        assert_eq!(preview.equipment[13].id, ItemId(53)); // Social accessory remains in original source.
        assert_eq!(preview.inventory[0].prefix, 44);
        assert!(preview.inventory[0].favorite);
        assert_eq!(preview.unparsed_tail, b"OPAQUE-FIXTURE-NOT-A-COMPLETE-SAVE");
        let data = preview.to_owned_profile();
        assert_eq!(data.name, "Fixture315");
        assert_eq!(data.hp, 100);
        assert_eq!(data.play_time_seconds, 12);
        assert_eq!(data.inventory[49].stack, 9999);
        assert_eq!(data.coins[0].id, ItemId(71));
        assert_eq!(data.ammo[0].stack, 42);
        assert_eq!(data.dyes[0].id, ItemId(1007));
        assert_eq!(data.armor[0].id, ItemId(89));
        assert_eq!(data.vanity_armor[0].id, ItemId(237));
        assert_eq!(
            PlayerSaveData::from_bytes(&data.to_encrypted_plr_bytes().unwrap()).unwrap(),
            data
        );
        let mut plain = decrypt_player_payload(&bytes).unwrap();
        let prefix_len = plain.len() - preview.unparsed_tail.len();
        for length in 0..prefix_len {
            assert!(RetailPlayerPreview::from_bytes(&plain[..length]).is_err());
        }
        plain[49] = 6;
        assert!(RetailPlayerPreview::from_bytes(&plain)
            .unwrap_err()
            .contains("team"));
    }

    // Synthetic external-layout fixture, independent of PlayerSaveData's writer.
    // It intentionally ends with opaque sentinel data, not a complete retail save.
    fn fixture() -> Vec<u8> {
        let mut b = vec![0x17, 0x01, 0, 0]; // v279 comes BEFORE the magic.
        b.extend_from_slice(b"relogic\x03");
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&(1u64 << 40).to_le_bytes()); // All 8 favorite bytes matter.
        b.extend_from_slice(&[6]);
        b.extend_from_slice("علي".as_bytes());
        b.push(3); // Journey
        b.extend_from_slice(&123_450_000u64.to_le_bytes());
        b.extend_from_slice(&17i32.to_le_bytes());
        b.extend_from_slice(&[2, 0x55, 0xaa, 4, 3]); // Dye, visibility and skin.
        for stat in [180i32, 200, 40, 80] {
            b.extend_from_slice(&stat.to_le_bytes());
        }
        b.extend_from_slice(&[1, 0, 1]); // Demon Heart, biome torches.
        b.extend_from_slice(&[1, 0, 1, 0, 1, 0, 1]); // Permanent upgrades.
        b.push(1); // DD2
        for value in [19i32, 2, 3] {
            b.extend_from_slice(&value.to_le_bytes());
        }
        b.extend(1..=21); // Seven RGB colors.
        for slot in 0..30 {
            let id: i32 = match slot {
                0 => 89,
                9 => 54,
                10 => 237,
                20 => 1007,
                _ => 0,
            };
            b.extend_from_slice(&id.to_le_bytes());
            b.push(if slot == 9 { 65 } else { 0 }); // Fixed 5 bytes, including empty slots.
        }
        for slot in 0..58 {
            let (id, count, prefix, favorite): (i32, i32, u8, u8) = match slot {
                0 => (3507, 1, 81, 1),
                49 => (2, 9999, 0, 0),
                50 => (71, 99, 0, 1),
                54 => (40, 123, 0, 0),
                57 => (97, 456, 0, 1),
                _ => (0, 0, 0, 0),
            };
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&count.to_le_bytes());
            b.extend_from_slice(&[prefix, favorite]);
        }
        b.extend_from_slice(b"UNPARSED-SECTIONS");
        b
    }

    #[test]
    fn external_layout_keeps_header_equipment_inventory_and_opaque_tail_aligned() {
        let bytes = fixture();
        let p = RetailPlayerPreview::from_bytes(&bytes).unwrap();
        assert_eq!(p.name, "علي");
        assert_eq!(p.revision, 7);
        assert_eq!(p.favorite_flags, 1u64 << 40);
        assert_eq!(p.play_time_ticks, 123_450_000);
        assert_eq!(p.difficulty, CharacterDifficulty::Journey);
        assert_eq!(
            (p.health, p.max_health, p.mana, p.max_mana),
            (180, 200, 40, 80)
        );
        assert_eq!(p.hide_accessories, [0x55, 0xaa]);
        assert_eq!(p.colors[6], [19, 20, 21]);
        assert_eq!(p.equipment[9].id, ItemId(54));
        assert_eq!(p.equipment[9].prefix, 65);
        assert_eq!(p.equipment[10].id, ItemId(237));
        assert_eq!(p.dyes[0].id, ItemId(1007));
        assert_eq!(p.inventory[0].prefix, 81);
        assert!(p.inventory[0].favorite);
        assert_eq!(p.inventory[49].stack, 9999);
        assert_eq!(p.inventory[50].id, ItemId(71));
        assert_eq!(p.inventory[54].id, ItemId(40));
        assert_eq!(p.inventory[57].stack, 456);
        assert_eq!(p.unparsed_tail, b"UNPARSED-SECTIONS");
        assert!(p.report().contains("Preview only"));
        assert!(p.report().contains("12 seconds"));
    }

    #[test]
    fn encrypted_preview_does_not_confuse_retail_and_owned_profiles() {
        let plain = fixture();
        let encrypted = encrypt_player_payload(&plain);
        assert_eq!(
            RetailPlayerPreview::from_bytes(&plain).unwrap(),
            RetailPlayerPreview::from_bytes(&encrypted).unwrap()
        );
        assert!(PlayerSaveData::from_bytes(&plain)
            .unwrap_err()
            .contains("--inspect-player"));
        assert!(PlayerSaveData::from_bytes(&encrypted)
            .unwrap_err()
            .contains("--inspect-player"));
        let owned = PlayerSaveData::new("Owned");
        assert!(RetailPlayerPreview::from_bytes(&owned.to_bytes().unwrap()).is_err());
        assert!(RetailPlayerPreview::from_bytes(&owned.to_encrypted_plr_bytes().unwrap()).is_err());
        assert_eq!(
            PlayerSaveData::from_bytes(&owned.to_encrypted_plr_bytes().unwrap()).unwrap(),
            owned
        );
    }

    #[test]
    fn truncated_prefixes_future_versions_and_invalid_values_fail_closed() {
        let bytes = fixture();
        let prefix_len = bytes.len() - b"UNPARSED-SECTIONS".len();
        for len in 0..prefix_len {
            assert!(
                RetailPlayerPreview::from_bytes(&bytes[..len]).is_err(),
                "Accepted truncated prefix at {len}"
            );
        }
        let mut future = bytes.clone();
        future[..4].copy_from_slice(&316u32.to_le_bytes());
        assert!(RetailPlayerPreview::from_bytes(&future)
            .unwrap_err()
            .contains("316"));
        let mut kind = bytes.clone();
        kind[11] = 2;
        assert!(RetailPlayerPreview::from_bytes(&kind).is_err());
        let mut long_name = bytes[..24].to_vec();
        long_name.extend_from_slice(&[0xff; 5]);
        assert!(RetailPlayerPreview::from_bytes(&long_name).is_err());
        let mut invalid_flag = bytes.clone();
        invalid_flag[prefix_len - 1] = 2;
        assert!(RetailPlayerPreview::from_bytes(&invalid_flag).is_err());
        let mut bad_padding = encrypt_player_payload(&bytes);
        bad_padding.pop();
        assert!(RetailPlayerPreview::from_bytes(&bad_padding).is_err());
    }

    #[test]
    fn preview_reads_existing_file_without_modifying_or_creating_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("source.plr");
        let bytes = encrypt_player_payload(&fixture());
        std::fs::write(&path, &bytes).unwrap();
        assert_eq!(
            RetailPlayerPreview::load_from_file(&path).unwrap().name,
            "علي"
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let missing = dir.path().join("missing.plr");
        assert!(RetailPlayerPreview::load_from_file(&missing).is_err());
        assert!(!missing.exists());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
