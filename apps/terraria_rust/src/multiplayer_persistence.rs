//! Co-op reconnect keys and host-owned inventory checkpoints.
use crate::frontend::{atomic_write, ProfileStore};
use std::{
    fmt::Write as _,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
};
use terraria_core::prelude::ItemId;
use terraria_items::{
    inventory_slot::{BASIC_SLOT_COUNT, SLOT_COUNT},
    prelude::Item,
};
use terraria_net::packet::GuestKey;
use terraria_player::potions::POTION_SICKNESS_TICKS;
use terraria_world_format::WorldHeader;

const KEY_HEADER: &str = "Horizon-T/1\n";
const LEGACY_INVENTORY_HEADER: &[u8] = b"HTGUEST\x01";
const EQUIPMENT_INVENTORY_HEADER: &[u8] = b"HTGUEST\x02";
const VITALS_INVENTORY_HEADER: &[u8] = b"HTGUEST\x03";
const EFFECTS_INVENTORY_HEADER: &[u8] = b"HTGUEST\x04";
const INVENTORY_HEADER: &[u8] = b"HTGUEST\x05";
const PACKED_ITEM_SIZE: usize = 10;
const INVENTORY_BYTES: usize = INVENTORY_HEADER.len() + 17 + SLOT_COUNT * PACKED_ITEM_SIZE;
pub(crate) const GUEST_MAX_HP: u8 = 100;
pub(crate) const GUEST_BASE_MANA: u16 = 20;
pub(crate) const KNOCKOUT_TICKS: u16 = 180;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GuestVitals {
    pub hp: u8,
    pub potion_sickness_ticks: u16,
    pub respawn_ticks: u16,
    pub poisoned_ticks: u16,
    pub frozen_ticks: u16,
    pub poison_damage_count: u8,
    pub mana: u16,
    pub max_mana: u16,
    pub mana_regen_delay: u16,
    pub mana_regen_count: u8,
}

impl Default for GuestVitals {
    fn default() -> Self {
        Self {
            hp: GUEST_MAX_HP,
            potion_sickness_ticks: 0,
            respawn_ticks: 0,
            poisoned_ticks: 0,
            frozen_ticks: 0,
            poison_damage_count: 0,
            mana: GUEST_BASE_MANA,
            max_mana: GUEST_BASE_MANA,
            mana_regen_delay: 0,
            mana_regen_count: 0,
        }
    }
}

pub(crate) struct SavedGuest {
    pub items: Vec<Item>,
    pub vitals: GuestVitals,
}

fn hex(bytes: &[u8]) -> String {
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(result, "{byte:02x}").expect("writing to String cannot fail");
    }
    result
}

fn decode_key(text: &str) -> Option<GuestKey> {
    if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(GuestKey(bytes))
}

fn require_regular_file(path: &Path) -> io::Result<()> {
    match path.symlink_metadata() {
        Ok(entry) if !entry.file_type().is_file() => {
            Err(io::Error::other("Expected a regular file"))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn open_lock(path: &Path) -> Result<File, String> {
    let backup = path.with_extension("bak");
    let lock = path.with_extension("lock");
    for candidate in [path, &backup, &lock] {
        require_regular_file(candidate).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(path.parent().ok_or("Missing co-op data directory")?)
        .map_err(|error| error.to_string())?;
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock)
        .map_err(|error| error.to_string())
}

pub(crate) fn join_key(
    profiles: &ProfileStore,
    player: Option<&Path>,
    address: &str,
) -> Result<GuestKey, String> {
    if address.is_empty()
        || address
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err("Enter a host address and port".into());
    }
    let address = address.to_ascii_lowercase();
    let folder = profiles.root.join("co-op-keys");
    let path = match player.and_then(Path::file_name) {
        Some(file) => folder.join(file).with_extension("htkeys"),
        None => folder.join("default.htkeys"),
    };
    let lock = open_lock(&path)?;
    lock.lock().map_err(|error| error.to_string())?;
    let mut records = match fs::read_to_string(&path) {
        Ok(data) if data.starts_with(KEY_HEADER) && data.ends_with('\n') => data,
        Ok(_) => return Err("Unrecognized co-op key file".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => KEY_HEADER.to_owned(),
        Err(error) => return Err(error.to_string()),
    };
    let mut existing = None;
    for record in records[KEY_HEADER.len()..].lines() {
        let (host, key) = record.split_once('\t').ok_or("Malformed co-op key entry")?;
        let key = decode_key(key).ok_or("Malformed co-op key entry")?;
        if host == address && existing.replace(key).is_some() {
            return Err("Duplicate host in co-op key file".into());
        }
    }
    if let Some(key) = existing {
        return Ok(key);
    }
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| format!("Cannot generate a co-op key: {error}"))?;
    writeln!(records, "{address}\t{}", hex(&bytes)).expect("writing to String cannot fail");
    atomic_write(&path, records.as_bytes())?;
    Ok(GuestKey(bytes))
}

pub(crate) struct GuestInventoryFile {
    path: PathBuf,
    _lock: File,
}

impl GuestInventoryFile {
    pub(crate) fn open(
        profiles: &ProfileStore,
        world: &WorldHeader,
        key: GuestKey,
    ) -> Result<(Self, Option<SavedGuest>), String> {
        let world_folder = format!("{}-{}", world.world_id, hex(&world.unique_id));
        let path = profiles
            .root
            .join("co-op-inventories")
            .join(world_folder)
            .join(format!("{}.hti", hex(&key.0)));
        let lock = open_lock(&path)?;
        lock.try_lock()
            .map_err(|error| format!("Guest inventory is unavailable: {error}"))?;
        let snapshot = match File::open(&path) {
            Ok(file) => {
                let mut bytes = Vec::with_capacity(INVENTORY_BYTES);
                file.take((INVENTORY_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)
                    .map_err(|error| error.to_string())?;
                Some(decode_guest(&bytes)?)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        };
        Ok((Self { path, _lock: lock }, snapshot))
    }

    pub(crate) fn save(
        &self,
        items: impl Iterator<Item = Item>,
        vitals: GuestVitals,
    ) -> Result<(), String> {
        let mut bytes = Vec::with_capacity(INVENTORY_BYTES);
        bytes.extend_from_slice(INVENTORY_HEADER);
        bytes.push(vitals.hp);
        bytes.extend_from_slice(&vitals.potion_sickness_ticks.to_le_bytes());
        bytes.extend_from_slice(&vitals.respawn_ticks.to_le_bytes());
        bytes.extend_from_slice(&vitals.poisoned_ticks.to_le_bytes());
        bytes.extend_from_slice(&vitals.frozen_ticks.to_le_bytes());
        bytes.push(vitals.poison_damage_count);
        bytes.extend_from_slice(&vitals.mana.to_le_bytes());
        bytes.extend_from_slice(&vitals.max_mana.to_le_bytes());
        bytes.extend_from_slice(&vitals.mana_regen_delay.to_le_bytes());
        bytes.push(vitals.mana_regen_count);
        for item in items {
            let item = if item.is_empty() { Item::EMPTY } else { item };
            bytes.extend_from_slice(&item.id.0.to_le_bytes());
            bytes.extend_from_slice(&item.stack.to_le_bytes());
            bytes.extend_from_slice(&[item.prefix, u8::from(item.favorite)]);
        }
        if bytes.len() != INVENTORY_BYTES {
            return Err("Unexpected co-op inventory size".into());
        }
        atomic_write(&self.path, &bytes)
    }
}

fn decode_guest(bytes: &[u8]) -> Result<SavedGuest, String> {
    let current = bytes.len() == INVENTORY_BYTES && bytes.starts_with(INVENTORY_HEADER);
    let previous =
        bytes.len() == INVENTORY_BYTES - 7 && bytes.starts_with(EFFECTS_INVENTORY_HEADER);
    let early = bytes.len() == INVENTORY_BYTES - 12 && bytes.starts_with(VITALS_INVENTORY_HEADER);
    let (payload, vitals) = if current || previous || early {
        let offset = INVENTORY_HEADER.len();
        let read_ticks = |i| u16::from_le_bytes([bytes[offset + i], bytes[offset + i + 1]]);
        let mut vitals = GuestVitals {
            hp: bytes[offset],
            potion_sickness_ticks: read_ticks(1),
            respawn_ticks: read_ticks(3),
            ..GuestVitals::default()
        };
        if current || previous {
            vitals.poisoned_ticks = read_ticks(5);
            vitals.frozen_ticks = read_ticks(7);
            vitals.poison_damage_count = bytes[offset + 9];
        }
        if current {
            vitals.mana = read_ticks(10);
            vitals.max_mana = read_ticks(12);
            vitals.mana_regen_delay = read_ticks(14);
            vitals.mana_regen_count = bytes[offset + 16];
        }
        if vitals.hp > GUEST_MAX_HP
            || vitals.potion_sickness_ticks > POTION_SICKNESS_TICKS
            || vitals.respawn_ticks > KNOCKOUT_TICKS
            || (vitals.hp == 0) != (vitals.respawn_ticks > 0)
            || vitals.poison_damage_count >= 30
            || (vitals.poisoned_ticks == 0 && vitals.poison_damage_count > 0)
            || !(GUEST_BASE_MANA..=200).contains(&vitals.max_mana)
            || !vitals.max_mana.is_multiple_of(20)
            || vitals.mana > 400
            || vitals.mana_regen_delay > 120
            || vitals.mana_regen_count >= 120
        {
            return Err("Malformed co-op guest vitals".into());
        }
        (
            &bytes[offset
                + if current {
                    17
                } else if previous {
                    10
                } else {
                    5
                }..],
            vitals,
        )
    } else {
        let items = bytes
            .strip_prefix(EQUIPMENT_INVENTORY_HEADER)
            .filter(|payload| payload.len() == SLOT_COUNT * PACKED_ITEM_SIZE)
            .or_else(|| {
                bytes
                    .strip_prefix(LEGACY_INVENTORY_HEADER)
                    .filter(|payload| payload.len() == BASIC_SLOT_COUNT * PACKED_ITEM_SIZE)
            })
            .ok_or("Unrecognized co-op inventory format")?;
        (items, GuestVitals::default())
    };
    let mut items = payload
        .as_chunks::<PACKED_ITEM_SIZE>()
        .0
        .iter()
        .map(|entry| {
            let id = i32::from_le_bytes(entry[..4].try_into().unwrap());
            let stack = i32::from_le_bytes(entry[4..8].try_into().unwrap());
            if *entry == [0; PACKED_ITEM_SIZE] {
                return Ok(Item::EMPTY);
            }
            if id <= 0 || stack <= 0 || entry[9] > 1 {
                return Err("Malformed item in co-op inventory".to_owned());
            }
            Ok(Item {
                id: ItemId(id),
                stack,
                prefix: entry[8],
                favorite: entry[9] == 1,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    items.resize(SLOT_COUNT, Item::EMPTY);
    Ok(SavedGuest { items, vitals })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_one_inventory_preserves_items_and_starts_with_empty_equipment() {
        let mut bytes = LEGACY_INVENTORY_HEADER.to_vec();
        bytes.resize(
            LEGACY_INVENTORY_HEADER.len() + BASIC_SLOT_COUNT * PACKED_ITEM_SIZE,
            0,
        );
        let entry = LEGACY_INVENTORY_HEADER.len() + (BASIC_SLOT_COUNT - 1) * PACKED_ITEM_SIZE;
        bytes[entry..entry + 4].copy_from_slice(&40i32.to_le_bytes());
        bytes[entry + 4..entry + 8].copy_from_slice(&12i32.to_le_bytes());
        let SavedGuest { items, vitals } = decode_guest(&bytes).unwrap();
        assert_eq!(vitals, GuestVitals::default());
        assert_eq!(items.len(), SLOT_COUNT);
        assert_eq!(items[BASIC_SLOT_COUNT - 1], Item::new(ItemId(40), 12));
        assert!(items[BASIC_SLOT_COUNT..].iter().all(Item::is_empty));
        bytes.push(0);
        assert!(decode_guest(&bytes).is_err());
    }

    #[test]
    fn equipment_inventory_loads_with_default_vitals_and_new_files_reject_invalid_values() {
        let mut bytes = EQUIPMENT_INVENTORY_HEADER.to_vec();
        bytes.resize(
            EQUIPMENT_INVENTORY_HEADER.len() + SLOT_COUNT * PACKED_ITEM_SIZE,
            0,
        );
        assert_eq!(decode_guest(&bytes).unwrap().vitals, GuestVitals::default());
        let mut bytes = INVENTORY_HEADER.to_vec();
        bytes.resize(INVENTORY_BYTES, 0);
        bytes[INVENTORY_HEADER.len()] = 100;
        let offset = INVENTORY_HEADER.len();
        bytes[offset + 10..offset + 12].copy_from_slice(&GUEST_BASE_MANA.to_le_bytes());
        bytes[offset + 12..offset + 14].copy_from_slice(&GUEST_BASE_MANA.to_le_bytes());
        assert_eq!(decode_guest(&bytes).unwrap().vitals, GuestVitals::default());
        bytes[INVENTORY_HEADER.len()] = 101;
        assert!(decode_guest(&bytes).is_err());
    }
}
