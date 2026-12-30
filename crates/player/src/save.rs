//! Rust-owned player persistence using a private payload and Terraria-style encryption.
//!
//! Provides deterministic round-trip binary persistence for player state, stats,
//! equipment, full inventory sections, customization, and spawn points.

use crate::buffs::{ActiveBuff, BuffKind};
use crate::player_state::{PermanentUpgrades, PlayerState};
use serde::{Deserialize, Serialize};
use std::io::{self, Cursor, Read, Write};
use std::path::Path;
use terraria_core::prelude::{Direction, ItemId, TilePos, WorldPos};
use terraria_items::inventory::{
    EquipmentLoadout, ACCESSORY_SLOTS, AMMO_SLOTS, ARMOR_SLOTS, BANK_SLOTS, COIN_SLOTS,
    INVENTORY_SIZE, LOADOUT_COUNT,
};
use terraria_items::prelude::{Inventory, Item};

/// Historical version tag in the private payload; this does not certify retail compatibility.
pub const CURRENT_PLAYER_VERSION: u32 = 315;

/// Magic header bytes identifying standard ReLogic file formats.
pub const RELOGIC_MAGIC: &[u8; 7] = b"relogic";

/// File type byte designating player profile files in the ReLogic header.
pub const FILE_TYPE_PLAYER: u8 = 3;

/// Total equipped dye slots (3 armor dyes + 7 accessory dyes in v1.4.5).
pub const DYE_SLOTS: usize = 10;

/// Retail Terraria 1.4.4+ maximum active buff slots serialized in `.plr` files.
pub const RETAIL_MAX_BUFFS: usize = 44;

/// Extension marker preceding banks 2-4, loadouts, permanent upgrades, and buffs in Horizon-T saves.
const EXT_MAGIC: u32 = 0x4558_5432; // ASCII "EXT2"

/// Magic footer marker ensuring file completion and detecting truncation.
const FOOTER_MAGIC: u32 = 0x504C_5245; // ASCII "PLRE"

/// Character game mode / difficulty setting stored in the player profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum CharacterDifficulty {
    /// Drops coins on death (Softcore / Classic).
    #[default]
    Classic = 0,
    /// Drops all inventory items on death.
    Mediumcore = 1,
    /// Permanent character loss upon death.
    Hardcore = 2,
    /// Creative / Journey mode character.
    Journey = 3,
}

impl CharacterDifficulty {
    pub fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Mediumcore,
            2 => Self::Hardcore,
            3 => Self::Journey,
            _ => Self::Classic,
        }
    }

    pub fn as_u8(&self) -> u8 {
        *self as u8
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Mediumcore => "Mediumcore",
            Self::Hardcore => "Hardcore",
            Self::Journey => "Journey",
        }
    }

    pub fn is_classic(&self) -> bool {
        matches!(self, Self::Classic)
    }

    pub fn is_mediumcore(&self) -> bool {
        matches!(self, Self::Mediumcore)
    }

    pub fn is_hardcore(&self) -> bool {
        matches!(self, Self::Hardcore)
    }

    pub fn is_journey(&self) -> bool {
        matches!(self, Self::Journey)
    }
}

/// Saved spawn point coordinates, optionally associated with a specific world ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerSpawnPoint {
    pub x: i32,
    pub y: i32,
    pub world_id: Option<i32>,
}

impl PlayerSpawnPoint {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            world_id: None,
        }
    }

    pub fn with_world(x: i32, y: i32, world_id: i32) -> Self {
        Self {
            x,
            y,
            world_id: Some(world_id),
        }
    }

    pub fn to_tile_pos(&self) -> TilePos {
        TilePos::new(self.x, self.y)
    }

    pub fn to_world_pos(&self) -> WorldPos {
        WorldPos::new(self.x as f32 * 16.0, self.y as f32 * 16.0)
    }
}

/// Complete in-memory representation of a player's saved state.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerSaveData {
    pub version: u32,
    pub name: String,
    pub difficulty: CharacterDifficulty,
    pub play_time_seconds: u64,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub max_mana_bonus: i32,
    pub demon_heart_used: bool,
    pub position: WorldPos,
    pub direction: Direction,
    pub inventory: [Item; INVENTORY_SIZE],
    pub coins: [Item; COIN_SLOTS],
    pub ammo: [Item; AMMO_SLOTS],
    pub armor: [Item; ARMOR_SLOTS],
    pub vanity_armor: [Item; ARMOR_SLOTS],
    pub accessories: [Item; ACCESSORY_SLOTS],
    pub dyes: [Item; DYE_SLOTS],
    pub bank: [Item; BANK_SLOTS],
    pub bank2: [Item; BANK_SLOTS],
    pub bank3: [Item; BANK_SLOTS],
    pub bank4: [Item; BANK_SLOTS],
    pub active_loadout: usize,
    pub loadouts: [EquipmentLoadout; LOADOUT_COUNT],
    pub permanent_upgrades: PermanentUpgrades,
    pub buffs: Vec<(u16, u32)>,
    pub trash: Item,
    pub selected_slot: usize,
    pub spawn_point: Option<PlayerSpawnPoint>,
    pub spawn_points: Vec<PlayerSpawnPoint>,
    pub light_pet: Option<ItemId>,
    pub vanity_pet: Option<ItemId>,
    pub active_mount: Option<ItemId>,
    // Visual customization colors
    pub hair: u32,
    pub hair_dye: u8,
    pub team: u8,
    pub skin_variant: u8,
    pub hair_color: [u8; 3],
    pub skin_color: [u8; 3],
    pub eye_color: [u8; 3],
    pub shirt_color: [u8; 3],
    pub under_shirt_color: [u8; 3],
    pub pants_color: [u8; 3],
    pub shoe_color: [u8; 3],
}

impl Default for PlayerSaveData {
    fn default() -> Self {
        Self {
            version: CURRENT_PLAYER_VERSION,
            name: "Player".to_string(),
            difficulty: CharacterDifficulty::Classic,
            play_time_seconds: 0,
            hp: 100,
            max_hp: 100,
            mana: 20,
            max_mana: 20,
            max_mana_bonus: 0,
            demon_heart_used: false,
            position: WorldPos::new(0.0, 0.0),
            direction: Direction::Right,
            inventory: [Item::EMPTY; INVENTORY_SIZE],
            coins: [Item::EMPTY; COIN_SLOTS],
            ammo: [Item::EMPTY; AMMO_SLOTS],
            armor: [Item::EMPTY; ARMOR_SLOTS],
            vanity_armor: [Item::EMPTY; ARMOR_SLOTS],
            accessories: [Item::EMPTY; ACCESSORY_SLOTS],
            dyes: [Item::EMPTY; DYE_SLOTS],
            bank: [Item::EMPTY; BANK_SLOTS],
            bank2: [Item::EMPTY; BANK_SLOTS],
            bank3: [Item::EMPTY; BANK_SLOTS],
            bank4: [Item::EMPTY; BANK_SLOTS],
            active_loadout: 0,
            loadouts: std::array::from_fn(|_| EquipmentLoadout::default()),
            permanent_upgrades: PermanentUpgrades::default(),
            buffs: Vec::new(),
            trash: Item::EMPTY,
            selected_slot: 0,
            spawn_point: None,
            spawn_points: Vec::new(),
            light_pet: None,
            vanity_pet: None,
            active_mount: None,
            hair: 0,
            hair_dye: 0,
            team: 0,
            skin_variant: 0,
            hair_color: [215, 90, 55],          // classic auburn
            skin_color: [255, 125, 90],         // standard skin tone
            eye_color: [105, 90, 75],           // brown eyes
            shirt_color: [175, 165, 140],       // default tunic
            under_shirt_color: [160, 180, 215], // default undershirt
            pants_color: [255, 230, 175],       // default trousers
            shoe_color: [160, 105, 60],         // default shoes
        }
    }
}

impl PlayerSaveData {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    /// Captures the runtime state of a player and inventory into a save data snapshot.
    #[allow(clippy::field_reassign_with_default)]
    pub fn from_state_and_inventory(player: &PlayerState, inventory: &Inventory) -> Self {
        let mut save = Self::default();
        save.name = player.name.clone();
        save.hp = player.hp;
        save.max_hp = player.max_hp;
        save.mana = player.mana;
        save.max_mana = player.max_mana;
        save.max_mana_bonus = player.max_mana_bonus;
        save.demon_heart_used = player.demon_heart_used || inventory.demon_heart_used;
        save.position = player.body.position;
        save.direction = player.direction;
        save.light_pet = player.light_pet;
        save.vanity_pet = player.vanity_pet;
        save.active_mount = player.active_mount;

        save.inventory = inventory.slots;
        save.coins = inventory.coins;
        save.ammo = inventory.ammo;
        save.armor = inventory.armor;
        save.vanity_armor = inventory.vanity_armor;
        save.accessories = inventory.accessories;
        for (idx, &dye_id) in player.armor_dyes.iter().enumerate() {
            if dye_id.0 > 0 {
                save.dyes[idx] = Item::new(dye_id, 1);
            }
        }
        save.hair = player.hair_style;
        save.hair_color = player.hair_color;
        save.bank = inventory.bank;
        if save.bank.iter().all(Item::is_empty) && !inventory.piggy_bank.is_empty() {
            copy_vec_to_bank(&inventory.piggy_bank, &mut save.bank);
        }
        copy_vec_to_bank(&inventory.safe, &mut save.bank2);
        copy_vec_to_bank(&inventory.defenders_forge, &mut save.bank3);
        copy_vec_to_bank(&inventory.void_vault, &mut save.bank4);
        save.active_loadout = inventory.active_loadout.min(LOADOUT_COUNT - 1);
        for (idx, dst) in save.loadouts.iter_mut().enumerate() {
            if let Some(src) = inventory.saved_loadouts.get(idx) {
                *dst = src.clone();
            }
        }
        save.permanent_upgrades = player.permanent_upgrades;
        save.buffs = player
            .buffs
            .iter()
            .filter(|b| b.ticks > 0)
            .map(|b| (b.kind.buff_id(), b.ticks))
            .collect();
        save.trash = inventory.trash;
        save.selected_slot = inventory.selected_slot;

        save
    }

    /// Captures save data directly from a `PlayerState` using its internal inventory.
    pub fn from_player(player: &PlayerState) -> Self {
        Self::from_state_and_inventory(player, &player.inventory)
    }

    /// Applies saved data directly onto a `PlayerState` and its internal `Inventory`.
    pub fn apply_to_player(&self, player: &mut PlayerState) {
        let mut inv = player.inventory.clone();
        self.apply_to(player, &mut inv);
    }

    /// Reconstructs runtime `PlayerState` and `Inventory` instances from this save data.
    pub fn into_state_and_inventory(self) -> (PlayerState, Inventory) {
        let mut player = PlayerState::new(&self.name, self.position);
        let mut inventory = Inventory::new();
        self.apply_to(&mut player, &mut inventory);
        (player, inventory)
    }

    /// Applies saved data onto existing runtime `PlayerState` and `Inventory` instances.
    pub fn apply_to(&self, player: &mut PlayerState, inventory: &mut Inventory) {
        player.name = self.name.clone();
        player.hp = self.hp;
        player.max_hp = self.max_hp;
        player.mana = self.mana;
        player.max_mana = self.max_mana;
        player.max_mana_bonus = self.max_mana_bonus;
        player.demon_heart_used = self.demon_heart_used;
        player.permanent_upgrades = self.permanent_upgrades;
        player.direction = self.direction;
        player.body.position = self.position;
        player.light_pet = self.light_pet;
        player.vanity_pet = self.vanity_pet;
        player.active_mount = self.active_mount;
        for (idx, dst) in player.armor_dyes.iter_mut().enumerate() {
            *dst = self.dyes[idx].id;
        }
        player.hair_style = self.hair;
        player.hair_color = self.hair_color;
        player.buffs = self
            .buffs
            .iter()
            .filter_map(|&(id, ticks)| {
                if ticks > 0 {
                    BuffKind::from_buff_id(id).map(|kind| ActiveBuff { kind, ticks })
                } else {
                    None
                }
            })
            .collect();

        inventory.slots = self.inventory;
        inventory.coins = self.coins;
        inventory.ammo = self.ammo;
        inventory.armor = self.armor;
        inventory.vanity_armor = self.vanity_armor;
        inventory.accessories = self.accessories;
        inventory.bank = self.bank;
        inventory.piggy_bank = self.bank.to_vec();
        inventory.safe = self.bank2.to_vec();
        inventory.defenders_forge = self.bank3.to_vec();
        inventory.void_vault = self.bank4.to_vec();
        inventory.active_loadout = self.active_loadout.min(LOADOUT_COUNT - 1);
        inventory.saved_loadouts = self.loadouts.to_vec();
        inventory.trash = self.trash;
        inventory.selected_slot = self.selected_slot;
        inventory.demon_heart_used = self.demon_heart_used;

        player.inventory = inventory.clone();
    }

    pub fn with_difficulty(mut self, difficulty: CharacterDifficulty) -> Self {
        self.difficulty = difficulty;
        self
    }

    pub fn with_spawn_point(mut self, spawn: PlayerSpawnPoint) -> Self {
        self.spawn_point = Some(spawn);
        if !self
            .spawn_points
            .iter()
            .any(|s| s.world_id == spawn.world_id)
        {
            self.spawn_points.push(spawn);
        }
        self
    }

    pub fn with_dyes(mut self, dyes: [Item; DYE_SLOTS]) -> Self {
        self.dyes = dyes;
        self
    }

    pub fn set_dye(&mut self, slot: usize, dye: Item) -> bool {
        if slot < DYE_SLOTS {
            self.dyes[slot] = dye;
            true
        } else {
            false
        }
    }

    pub fn dye(&self, slot: usize) -> Option<&Item> {
        self.dyes.get(slot)
    }

    pub fn spawn_tile_pos(&self) -> Option<TilePos> {
        self.spawn_point.map(|s| s.to_tile_pos())
    }

    /// Serializes save data to binary stream.
    pub fn write_to<W: Write>(&self, w: &mut W) -> io::Result<()> {
        // 1. Header
        w.write_all(RELOGIC_MAGIC)?;
        write_u8(w, FILE_TYPE_PLAYER)?;
        write_u32(w, self.version)?;
        write_u32(w, 1)?; // revision
        write_bool(w, false)?; // is_favorite

        // 2. Identity and Core Stats
        write_string(w, &self.name)?;
        write_u8(w, self.difficulty.as_u8())?;
        write_u64(w, self.play_time_seconds)?;
        write_i32(w, self.hp)?;
        write_i32(w, self.max_hp)?;
        write_i32(w, self.mana)?;
        write_i32(w, self.max_mana)?;
        write_i32(w, self.max_mana_bonus)?;
        write_bool(w, self.demon_heart_used)?;
        write_i8(w, self.direction as i8)?;
        write_f32(w, self.position.x())?;
        write_f32(w, self.position.y())?;

        // 3. Visual Customization
        write_u32(w, self.hair)?;
        w.write_all(&self.hair_color)?;
        w.write_all(&self.skin_color)?;
        w.write_all(&self.eye_color)?;
        w.write_all(&self.shirt_color)?;
        w.write_all(&self.under_shirt_color)?;
        w.write_all(&self.pants_color)?;
        w.write_all(&self.shoe_color)?;

        // 4. Inventory Sections
        write_items(w, &self.inventory)?;
        write_items(w, &self.coins)?;
        write_items(w, &self.ammo)?;
        write_items(w, &self.armor)?;
        write_items(w, &self.vanity_armor)?;
        write_items(w, &self.accessories)?;
        write_items(w, &self.dyes)?;
        write_items(w, &self.bank)?;
        write_item(w, &self.trash)?;
        write_u16(w, self.selected_slot as u16)?;

        // 5. Spawn Points
        write_u32(w, self.spawn_points.len() as u32)?;
        for sp in &self.spawn_points {
            write_i32(w, sp.x)?;
            write_i32(w, sp.y)?;
            match sp.world_id {
                Some(wid) => {
                    write_bool(w, true)?;
                    write_i32(w, wid)?;
                }
                None => {
                    write_bool(w, false)?;
                }
            }
        }
        match self.spawn_point {
            Some(sp) => {
                write_bool(w, true)?;
                write_i32(w, sp.x)?;
                write_i32(w, sp.y)?;
                match sp.world_id {
                    Some(wid) => {
                        write_bool(w, true)?;
                        write_i32(w, wid)?;
                    }
                    None => {
                        write_bool(w, false)?;
                    }
                }
            }
            None => {
                write_bool(w, false)?;
            }
        }

        // 6. Pets & Mount
        match self.light_pet {
            Some(id) => {
                write_bool(w, true)?;
                write_i32(w, id.0)?;
            }
            None => write_bool(w, false)?,
        }
        match self.vanity_pet {
            Some(id) => {
                write_bool(w, true)?;
                write_i32(w, id.0)?;
            }
            None => write_bool(w, false)?,
        }
        match self.active_mount {
            Some(id) => {
                write_bool(w, true)?;
                write_i32(w, id.0)?;
            }
            None => write_bool(w, false)?,
        }

        // 6b. Extended Terraria 1.4.5 banks, loadouts, permanent upgrades, buffs, and appearance
        write_u32(w, EXT_MAGIC)?;
        write_items(w, &self.bank2)?;
        write_items(w, &self.bank3)?;
        write_items(w, &self.bank4)?;
        write_u8(w, self.active_loadout.min(LOADOUT_COUNT - 1) as u8)?;
        for loadout in &self.loadouts {
            write_items(w, &loadout.armor)?;
            write_items(w, &loadout.vanity_armor)?;
            write_items(w, &loadout.accessories)?;
        }
        write_bool(w, self.permanent_upgrades.vital_crystal)?;
        write_bool(w, self.permanent_upgrades.aegis_fruit)?;
        write_bool(w, self.permanent_upgrades.arcane_crystal)?;
        write_bool(w, self.permanent_upgrades.ambrosia)?;
        write_bool(w, self.permanent_upgrades.gummy_worm)?;
        write_bool(w, self.permanent_upgrades.galaxy_pearl)?;
        write_bool(w, self.permanent_upgrades.artisan_loaf)?;
        write_bool(w, self.permanent_upgrades.torch_gods_favor)?;
        write_u16(w, self.buffs.len().min(u16::MAX as usize) as u16)?;
        for &(buff_id, ticks) in &self.buffs {
            write_u16(w, buff_id)?;
            write_u32(w, ticks)?;
        }
        write_u8(w, self.hair_dye)?;
        write_u8(w, self.team)?;
        write_u8(w, self.skin_variant)?;

        // 7. Footer
        write_u32(w, FOOTER_MAGIC)?;

        Ok(())
    }

    /// Deserializes save data from binary stream.
    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, String> {
        // 1. Header
        let mut magic = [0u8; 7];
        r.read_exact(&mut magic)
            .map_err(|e| format!("Failed to read player magic header: {e}"))?;

        if &magic != RELOGIC_MAGIC && &magic[0..4] != b"TPLR" && &magic[0..4] != b"HORI" {
            return Err(format!(
                "Invalid player save magic header: {:?}",
                String::from_utf8_lossy(&magic)
            ));
        }

        let file_type = read_u8(r).map_err(|e| format!("Failed to read file type: {e}"))?;
        if file_type != FILE_TYPE_PLAYER && file_type != 0 {
            // Non-fatal, be forgiving if alternate container
        }

        let version = read_u32(r).map_err(|e| format!("Failed to read version: {e}"))?;
        let _revision = read_u32(r).map_err(|e| format!("Failed to read revision: {e}"))?;
        let _is_favorite = read_bool(r).map_err(|e| format!("Failed to read is_favorite: {e}"))?;

        // 2. Identity and Core Stats
        let name = read_string(r).map_err(|e| format!("Failed to read player name: {e}"))?;
        let difficulty_byte = read_u8(r).map_err(|e| format!("Failed to read difficulty: {e}"))?;
        let difficulty = CharacterDifficulty::from_u8(difficulty_byte);
        let play_time_seconds =
            read_u64(r).map_err(|e| format!("Failed to read play time: {e}"))?;
        let hp = read_i32(r).map_err(|e| format!("Failed to read hp: {e}"))?;
        let max_hp = read_i32(r).map_err(|e| format!("Failed to read max_hp: {e}"))?;
        let mana = read_i32(r).map_err(|e| format!("Failed to read mana: {e}"))?;
        let max_mana = read_i32(r).map_err(|e| format!("Failed to read max_mana: {e}"))?;
        let max_mana_bonus =
            read_i32(r).map_err(|e| format!("Failed to read max_mana_bonus: {e}"))?;
        let demon_heart_used =
            read_bool(r).map_err(|e| format!("Failed to read demon_heart_used: {e}"))?;
        let direction_i8 = read_i8(r).map_err(|e| format!("Failed to read direction: {e}"))?;
        let direction = if direction_i8 < 0 {
            Direction::Left
        } else {
            Direction::Right
        };
        let pos_x = read_f32(r).map_err(|e| format!("Failed to read pos_x: {e}"))?;
        let pos_y = read_f32(r).map_err(|e| format!("Failed to read pos_y: {e}"))?;
        let position = WorldPos::new(pos_x, pos_y);

        // 3. Visual Customization
        let hair = read_u32(r).map_err(|e| format!("Failed to read hair: {e}"))?;
        let mut hair_color = [0u8; 3];
        r.read_exact(&mut hair_color)
            .map_err(|e| format!("Failed to read hair_color: {e}"))?;
        let mut skin_color = [0u8; 3];
        r.read_exact(&mut skin_color)
            .map_err(|e| format!("Failed to read skin_color: {e}"))?;
        let mut eye_color = [0u8; 3];
        r.read_exact(&mut eye_color)
            .map_err(|e| format!("Failed to read eye_color: {e}"))?;
        let mut shirt_color = [0u8; 3];
        r.read_exact(&mut shirt_color)
            .map_err(|e| format!("Failed to read shirt_color: {e}"))?;
        let mut under_shirt_color = [0u8; 3];
        r.read_exact(&mut under_shirt_color)
            .map_err(|e| format!("Failed to read under_shirt_color: {e}"))?;
        let mut pants_color = [0u8; 3];
        r.read_exact(&mut pants_color)
            .map_err(|e| format!("Failed to read pants_color: {e}"))?;
        let mut shoe_color = [0u8; 3];
        r.read_exact(&mut shoe_color)
            .map_err(|e| format!("Failed to read shoe_color: {e}"))?;

        // 4. Inventory Sections
        let mut inventory = [Item::EMPTY; INVENTORY_SIZE];
        read_items_into(r, &mut inventory)
            .map_err(|e| format!("Failed to read inventory slots: {e}"))?;

        let mut coins = [Item::EMPTY; COIN_SLOTS];
        read_items_into(r, &mut coins).map_err(|e| format!("Failed to read coins slots: {e}"))?;

        let mut ammo = [Item::EMPTY; AMMO_SLOTS];
        read_items_into(r, &mut ammo).map_err(|e| format!("Failed to read ammo slots: {e}"))?;

        let mut armor = [Item::EMPTY; ARMOR_SLOTS];
        read_items_into(r, &mut armor).map_err(|e| format!("Failed to read armor slots: {e}"))?;

        let mut vanity_armor = [Item::EMPTY; ARMOR_SLOTS];
        read_items_into(r, &mut vanity_armor)
            .map_err(|e| format!("Failed to read vanity armor slots: {e}"))?;

        let mut accessories = [Item::EMPTY; ACCESSORY_SLOTS];
        read_items_into(r, &mut accessories)
            .map_err(|e| format!("Failed to read accessory slots: {e}"))?;

        let mut dyes = [Item::EMPTY; DYE_SLOTS];
        read_items_into(r, &mut dyes).map_err(|e| format!("Failed to read dye slots: {e}"))?;

        let mut bank = [Item::EMPTY; BANK_SLOTS];
        read_items_into(r, &mut bank).map_err(|e| format!("Failed to read bank slots: {e}"))?;

        let trash = read_item(r).map_err(|e| format!("Failed to read trash: {e}"))?;
        let selected_slot =
            read_u16(r).map_err(|e| format!("Failed to read selected slot: {e}"))? as usize;

        // 5. Spawn Points
        let sp_count =
            read_u32(r).map_err(|e| format!("Failed to read spawn points count: {e}"))? as usize;
        let mut spawn_points = Vec::with_capacity(sp_count.min(1024));
        for _ in 0..sp_count {
            let x = read_i32(r).map_err(|e| format!("Failed to read spawn x: {e}"))?;
            let y = read_i32(r).map_err(|e| format!("Failed to read spawn y: {e}"))?;
            let has_wid = read_bool(r).map_err(|e| format!("Failed to read spawn has_wid: {e}"))?;
            let world_id = if has_wid {
                Some(read_i32(r).map_err(|e| format!("Failed to read spawn world_id: {e}"))?)
            } else {
                None
            };
            spawn_points.push(PlayerSpawnPoint { x, y, world_id });
        }

        let has_primary =
            read_bool(r).map_err(|e| format!("Failed to read primary spawn flag: {e}"))?;
        let spawn_point = if has_primary {
            let x = read_i32(r).map_err(|e| format!("Failed to read primary spawn x: {e}"))?;
            let y = read_i32(r).map_err(|e| format!("Failed to read primary spawn y: {e}"))?;
            let has_wid =
                read_bool(r).map_err(|e| format!("Failed to read primary spawn has_wid: {e}"))?;
            let world_id = if has_wid {
                Some(
                    read_i32(r)
                        .map_err(|e| format!("Failed to read primary spawn world_id: {e}"))?,
                )
            } else {
                None
            };
            Some(PlayerSpawnPoint { x, y, world_id })
        } else {
            None
        };

        // 6. Pets & Mount
        let has_light_pet =
            read_bool(r).map_err(|e| format!("Failed to read light pet flag: {e}"))?;
        let light_pet = if has_light_pet {
            Some(ItemId(
                read_i32(r).map_err(|e| format!("Failed to read light pet id: {e}"))?,
            ))
        } else {
            None
        };

        let has_vanity_pet =
            read_bool(r).map_err(|e| format!("Failed to read vanity pet flag: {e}"))?;
        let vanity_pet = if has_vanity_pet {
            Some(ItemId(
                read_i32(r).map_err(|e| format!("Failed to read vanity pet id: {e}"))?,
            ))
        } else {
            None
        };

        let has_active_mount =
            read_bool(r).map_err(|e| format!("Failed to read mount flag: {e}"))?;
        let active_mount = if has_active_mount {
            Some(ItemId(
                read_i32(r).map_err(|e| format!("Failed to read mount id: {e}"))?,
            ))
        } else {
            None
        };

        // 7. Optional EXT2 section followed by Footer
        let mut bank2 = [Item::EMPTY; BANK_SLOTS];
        let mut bank3 = [Item::EMPTY; BANK_SLOTS];
        let mut bank4 = [Item::EMPTY; BANK_SLOTS];
        let mut active_loadout = 0usize;
        let mut loadouts: [EquipmentLoadout; LOADOUT_COUNT] =
            std::array::from_fn(|_| EquipmentLoadout::default());
        let mut permanent_upgrades = PermanentUpgrades::default();
        let mut buffs = Vec::new();
        let mut hair_dye = 0u8;
        let mut team = 0u8;
        let mut skin_variant = 0u8;

        let marker = read_u32(r).map_err(|e| format!("Failed to read footer: {e}"))?;
        let footer = if marker == EXT_MAGIC {
            read_items_into(r, &mut bank2)
                .map_err(|e| format!("Failed to read bank2 slots: {e}"))?;
            read_items_into(r, &mut bank3)
                .map_err(|e| format!("Failed to read bank3 slots: {e}"))?;
            read_items_into(r, &mut bank4)
                .map_err(|e| format!("Failed to read bank4 slots: {e}"))?;
            active_loadout =
                (read_u8(r).map_err(|e| format!("Failed to read active_loadout: {e}"))? as usize)
                    .min(LOADOUT_COUNT - 1);
            for loadout in &mut loadouts {
                read_items_into(r, &mut loadout.armor)
                    .map_err(|e| format!("Failed to read loadout armor: {e}"))?;
                read_items_into(r, &mut loadout.vanity_armor)
                    .map_err(|e| format!("Failed to read loadout vanity armor: {e}"))?;
                read_items_into(r, &mut loadout.accessories)
                    .map_err(|e| format!("Failed to read loadout accessories: {e}"))?;
            }
            permanent_upgrades = PermanentUpgrades {
                vital_crystal: read_bool(r)
                    .map_err(|e| format!("Failed to read vital_crystal: {e}"))?,
                aegis_fruit: read_bool(r)
                    .map_err(|e| format!("Failed to read aegis_fruit: {e}"))?,
                arcane_crystal: read_bool(r)
                    .map_err(|e| format!("Failed to read arcane_crystal: {e}"))?,
                ambrosia: read_bool(r).map_err(|e| format!("Failed to read ambrosia: {e}"))?,
                gummy_worm: read_bool(r).map_err(|e| format!("Failed to read gummy_worm: {e}"))?,
                galaxy_pearl: read_bool(r)
                    .map_err(|e| format!("Failed to read galaxy_pearl: {e}"))?,
                artisan_loaf: read_bool(r)
                    .map_err(|e| format!("Failed to read artisan_loaf: {e}"))?,
                torch_gods_favor: read_bool(r)
                    .map_err(|e| format!("Failed to read torch_gods_favor: {e}"))?,
            };
            let buff_count =
                read_u16(r).map_err(|e| format!("Failed to read buff count: {e}"))? as usize;
            buffs.reserve(buff_count.min(256));
            for _ in 0..buff_count {
                let bid = read_u16(r).map_err(|e| format!("Failed to read buff id: {e}"))?;
                let ticks = read_u32(r).map_err(|e| format!("Failed to read buff ticks: {e}"))?;
                buffs.push((bid, ticks));
            }
            hair_dye = read_u8(r).map_err(|e| format!("Failed to read hair_dye: {e}"))?;
            team = read_u8(r).map_err(|e| format!("Failed to read team: {e}"))?;
            skin_variant = read_u8(r).map_err(|e| format!("Failed to read skin_variant: {e}"))?;
            read_u32(r).map_err(|e| format!("Failed to read footer: {e}"))?
        } else {
            marker
        };
        if footer != FOOTER_MAGIC {
            return Err(format!("Invalid player save footer magic: 0x{footer:08X}"));
        }

        Ok(Self {
            version,
            name,
            difficulty,
            play_time_seconds,
            hp,
            max_hp,
            mana,
            max_mana,
            max_mana_bonus,
            demon_heart_used,
            position,
            direction,
            inventory,
            coins,
            ammo,
            armor,
            vanity_armor,
            accessories,
            dyes,
            bank,
            bank2,
            bank3,
            bank4,
            active_loadout,
            loadouts,
            permanent_upgrades,
            buffs,
            trash,
            selected_slot,
            spawn_point,
            spawn_points,
            light_pet,
            vanity_pet,
            active_mount,
            hair,
            hair_dye,
            team,
            skin_variant,
            hair_color,
            skin_color,
            eye_color,
            shirt_color,
            under_shirt_color,
            pants_color,
            shoe_color,
        })
    }

    /// Serializes player save data to a byte vector (unencrypted).
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::with_capacity(2048);
        self.write_to(&mut bytes)
            .map_err(|e| format!("Failed to serialize player save data: {e}"))?;
        Ok(bytes)
    }

    /// Serializes player save data and encrypts it with Terraria's retail `.plr`
    /// AES-128-CBC key/IV (`h3y_gUyZ` in UTF-16LE) and PKCS7 padding.
    pub fn to_encrypted_plr_bytes(&self) -> Result<Vec<u8>, String> {
        let plain = self.to_bytes()?;
        Ok(encrypt_player_payload(&plain))
    }

    /// Deserializes player save data from a byte slice (auto-detecting plaintext vs AES-128-CBC).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.get(4..11) == Some(b"relogic") {
            return Err("Native retail player payload detected. Use --inspect-player for a read-only preview, or --import-player to create a separate partial Rust-owned copy.".into());
        }
        // Retail .plr files are AES-128-CBC encrypted (multiple of 16 bytes, not starting with raw relogic magic).
        if bytes.len() >= 16
            && bytes.len().is_multiple_of(16)
            && !bytes[4..].starts_with(b"relogic")
        {
            if let Ok(plain) = aes128_cbc_decrypt(bytes, &TERRARIA_PLR_KEY_IV, &TERRARIA_PLR_KEY_IV)
            {
                if plain.get(4..11) == Some(b"relogic") {
                    return Err("Native retail player payload detected. Use --inspect-player for a read-only preview, or --import-player to create a separate partial Rust-owned copy.".into());
                }
                let mut cursor = Cursor::new(plain.as_slice());
                if let Ok(parsed) = Self::read_from(&mut cursor) {
                    return Ok(parsed);
                }
            }
        }
        let mut cursor = Cursor::new(bytes);
        Self::read_from(&mut cursor)
    }

    /// Decrypts an encrypted Rust-owned profile and deserializes its private payload.
    pub fn from_encrypted_plr_bytes(bytes: &[u8]) -> Result<Self, String> {
        let plain = aes128_cbc_decrypt(bytes, &TERRARIA_PLR_KEY_IV, &TERRARIA_PLR_KEY_IV)?;
        let mut cursor = Cursor::new(plain.as_slice());
        Self::read_from(&mut cursor)
    }

    /// Saves player save data directly to a `.plr` file on disk (AES-128-CBC encrypted).
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), String> {
        let bytes = self.to_encrypted_plr_bytes()?;
        std::fs::write(path.as_ref(), bytes)
            .map_err(|e| format!("Failed to write player save file {:?}: {e}", path.as_ref()))
    }

    /// Loads player save data directly from a file on disk.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let bytes = std::fs::read(path.as_ref())
            .map_err(|e| format!("Failed to read player save file {:?}: {e}", path.as_ref()))?;
        Self::from_bytes(&bytes)
    }
}

pub(crate) fn decrypt_player_payload(bytes: &[u8]) -> Result<Vec<u8>, String> {
    aes128_cbc_decrypt(bytes, &TERRARIA_PLR_KEY_IV, &TERRARIA_PLR_KEY_IV)
}

pub(crate) fn encrypt_player_payload(bytes: &[u8]) -> Vec<u8> {
    aes128_cbc_encrypt(bytes, &TERRARIA_PLR_KEY_IV, &TERRARIA_PLR_KEY_IV)
}

fn copy_vec_to_bank(src: &[Item], dst: &mut [Item; BANK_SLOTS]) {
    for (i, slot) in dst.iter_mut().enumerate() {
        *slot = src.get(i).copied().unwrap_or(Item::EMPTY);
    }
}

fn write_retail_equip<W: Write>(w: &mut W, item: &Item) -> io::Result<()> {
    if item.is_empty() {
        write_i32(w, 0)?;
        write_u8(w, 0)
    } else {
        write_i32(w, item.id.0)?;
        write_u8(w, item.prefix)
    }
}

fn read_retail_equip<R: Read>(r: &mut R) -> io::Result<Item> {
    let id = read_i32(r)?;
    let prefix = read_u8(r)?;
    if id <= 0 {
        Ok(Item::EMPTY)
    } else {
        Ok(Item {
            id: ItemId(id),
            stack: 1,
            prefix,
            favorite: false,
        })
    }
}

fn write_retail_bank_item<W: Write>(w: &mut W, item: &Item, with_favorite: bool) -> io::Result<()> {
    if item.is_empty() {
        write_i32(w, 0)?;
        write_i32(w, 0)?;
        write_u8(w, 0)?;
        if with_favorite {
            write_bool(w, false)?;
        }
    } else {
        write_i32(w, item.id.0)?;
        write_i32(w, item.stack)?;
        write_u8(w, item.prefix)?;
        if with_favorite {
            write_bool(w, item.favorite)?;
        }
    }
    Ok(())
}

fn read_retail_bank_item<R: Read>(r: &mut R, with_favorite: bool) -> io::Result<Item> {
    let id = read_i32(r)?;
    let stack = read_i32(r)?;
    let prefix = read_u8(r)?;
    let favorite = if with_favorite { read_bool(r)? } else { false };
    if id <= 0 || stack <= 0 {
        Ok(Item::EMPTY)
    } else {
        Ok(Item {
            id: ItemId(id),
            stack,
            prefix,
            favorite,
        })
    }
}

/// Exports a [`PlayerSaveData`] into a retail Terraria 1.4.5.0 (`curRelease = 315`)
/// AES-128-CBC encrypted `.plr` byte stream using key/IV `UTF-16LE("h3y_gUyZ")`.
pub fn export_retail_plr_bytes(data: &PlayerSaveData) -> Result<Vec<u8>, io::Error> {
    let mut plain = Vec::with_capacity(4096);
    let w = &mut plain;

    // 1. ReLogic Header (curRelease 315, "relogic", FILE_TYPE_PLAYER = 3)
    write_u32(w, CURRENT_PLAYER_VERSION)?;
    w.write_all(RELOGIC_MAGIC)?;
    write_u8(w, FILE_TYPE_PLAYER)?;
    write_u32(w, 1)?; // revision
    write_u64(w, 0)?; // favorite flags

    // 2. Identity, Difficulty, Play Time, Hair & Appearance
    write_string(w, &data.name)?;
    write_u8(w, data.difficulty.as_u8())?;
    write_u64(w, data.play_time_seconds.saturating_mul(10_000_000))?;
    write_i32(w, data.hair as i32)?;
    write_u8(w, data.hair_dye)?;
    write_u8(w, data.team.min(5))?; // v315 team byte
    w.write_all(&[0u8; 2])?; // hideVisibleAccessory bitmask
    write_u8(w, 0)?; // hideMisc
    write_u8(w, data.skin_variant)?;

    // 3. Life & Mana
    write_i32(w, data.hp)?;
    write_i32(w, data.max_hp)?;
    write_i32(w, data.mana)?;
    write_i32(w, data.max_mana)?;

    // 4. Permanent Upgrade Flags (Demon Heart, Torch God, Shimmer Upgrades)
    write_bool(w, data.demon_heart_used)?;
    write_bool(w, data.permanent_upgrades.torch_gods_favor)?; // unlockedBiomeTorches
    write_bool(w, data.permanent_upgrades.torch_gods_favor)?; // usingBiomeTorches
    write_bool(w, data.permanent_upgrades.artisan_loaf)?; // ateArtisanBread
    write_bool(w, data.permanent_upgrades.vital_crystal)?; // usedAegisCrystal (Vital Crystal)
    write_bool(w, data.permanent_upgrades.aegis_fruit)?; // usedAegisFruit
    write_bool(w, data.permanent_upgrades.arcane_crystal)?; // usedArcaneCrystal
    write_bool(w, data.permanent_upgrades.galaxy_pearl)?; // usedGalaxyPearl
    write_bool(w, data.permanent_upgrades.gummy_worm)?; // usedGummyWorm
    write_bool(w, data.permanent_upgrades.ambrosia)?; // usedAmbrosia
    write_bool(w, false)?; // downedDD2EventAnyDifficulty
    write_i32(w, 0)?; // taxMoney
    write_i32(w, 0)?; // numberOfDeathsPVE
    write_i32(w, 0)?; // numberOfDeathsPVP

    // 5. 7 RGB Appearance Colors
    w.write_all(&data.hair_color)?;
    w.write_all(&data.skin_color)?;
    w.write_all(&data.eye_color)?;
    w.write_all(&data.shirt_color)?;
    w.write_all(&data.under_shirt_color)?;
    w.write_all(&data.pants_color)?;
    w.write_all(&data.shoe_color)?;

    // 6. 20 Equipment Slots (3 armor + 6 accessories + 1 empty + 3 vanity armor + 7 empty vanity acc)
    for slot in &data.armor {
        write_retail_equip(w, slot)?;
    }
    for slot in &data.accessories {
        write_retail_equip(w, slot)?;
    }
    write_retail_equip(w, &Item::EMPTY)?; // 7th accessory slot (unused)
    for slot in &data.vanity_armor {
        write_retail_equip(w, slot)?;
    }
    for _ in 0..7 {
        write_retail_equip(w, &Item::EMPTY)?;
    }

    // 7. 10 Dye Slots
    for dye in &data.dyes {
        write_retail_equip(w, dye)?;
    }

    // 8. 58 Inventory Slots (50 main + 4 coins + 4 ammo)
    for item in &data.inventory {
        write_item(w, item)?;
    }
    for item in &data.coins {
        write_item(w, item)?;
    }
    for item in &data.ammo {
        write_item(w, item)?;
    }

    // 9. 5 Misc Equips (Pet, Light Pet, Minecart, Mount, Hook) + 5 Misc Dyes
    let misc_equips = [
        data.vanity_pet.map_or(Item::EMPTY, |id| Item::new(id, 1)),
        data.light_pet.map_or(Item::EMPTY, |id| Item::new(id, 1)),
        Item::EMPTY,
        data.active_mount.map_or(Item::EMPTY, |id| Item::new(id, 1)),
        Item::EMPTY,
    ];
    for item in &misc_equips {
        write_retail_equip(w, item)?;
    }
    for _ in 0..5 {
        write_retail_equip(w, &Item::EMPTY)?;
    }

    // 10. 4 Personal Banks (Piggy Bank, Safe, Defender's Forge, Void Vault)
    for item in &data.bank {
        write_retail_bank_item(w, item, false)?;
    }
    for item in &data.bank2 {
        write_retail_bank_item(w, item, false)?;
    }
    for item in &data.bank3 {
        write_retail_bank_item(w, item, false)?;
    }
    for item in &data.bank4 {
        write_retail_bank_item(w, item, true)?;
    }
    write_u8(w, 0)?; // voidVaultInfo

    // 11. 44 Buff Slots (v1.4.4+)
    for i in 0..RETAIL_MAX_BUFFS {
        if let Some(&(buff_id, ticks)) = data.buffs.get(i) {
            write_i32(w, i32::from(buff_id))?;
            write_i32(w, ticks.min(i32::MAX as u32) as i32)?;
        } else {
            write_i32(w, 0)?;
            write_i32(w, 0)?;
        }
    }

    // 12. Spawn Points (terminated by spawn_x == -1)
    let mut all_spawns = data.spawn_points.clone();
    if let Some(primary) = data.spawn_point {
        if !all_spawns.contains(&primary) {
            all_spawns.insert(0, primary);
        }
    }
    for sp in &all_spawns {
        write_i32(w, sp.x)?;
        write_i32(w, sp.y)?;
        write_i32(w, sp.world_id.unwrap_or(0))?;
        write_string(w, "")?;
    }
    write_i32(w, -1)?;

    // 13. Hotbar lock, info displays, quests, builder toggles, death & creative metadata
    write_bool(w, false)?; // hbLocked
    for _ in 0..13 {
        write_bool(w, false)?; // hideInfo
    }
    write_i32(w, 0)?; // anglerQuestsFinished
    for _ in 0..4 {
        write_i32(w, 0)?; // dpadRadialBindings
    }
    for _ in 0..12 {
        write_i32(w, 0)?; // builderAccStatus
    }
    write_i32(w, 0)?; // bartenderQuestLog
    write_bool(w, false)?; // dead
    write_u64(w, 0)?; // lastTimePlayerWasSaved
    write_i32(w, 0)?; // golferScoreAccumulated
    write_i32(w, 0)?; // creativeSacrificesCount
    write_u8(w, 0)?; // temporaryItemSlots bitmask
    write_bool(w, false)?; // creativePowers end marker
    write_bool(w, false)?; // unlockedSuperCart
    write_bool(w, false)?; // enabledSuperCart

    // 14. 3 Equipment Loadouts (v1.4.4+)
    write_i32(w, data.active_loadout.min(LOADOUT_COUNT - 1) as i32)?;
    for loadout in &data.loadouts {
        for slot in &loadout.armor {
            write_retail_equip(w, slot)?;
        }
        for slot in &loadout.accessories {
            write_retail_equip(w, slot)?;
        }
        write_retail_equip(w, &Item::EMPTY)?;
        for slot in &loadout.vanity_armor {
            write_retail_equip(w, slot)?;
        }
        for _ in 0..7 {
            write_retail_equip(w, &Item::EMPTY)?;
        }
        for _ in 0..DYE_SLOTS {
            write_retail_equip(w, &Item::EMPTY)?;
        }
        for _ in 0..DYE_SLOTS {
            write_bool(w, false)?; // hide flags
        }
    }

    Ok(aes128_cbc_encrypt(
        &plain,
        &TERRARIA_PLR_KEY_IV,
        &TERRARIA_PLR_KEY_IV,
    ))
}

/// Decrypts and parses a retail Terraria 1.4.5.0 (`curRelease = 315`) AES-128-CBC `.plr`
/// payload into a [`PlayerSaveData`].
pub fn import_retail_plr_bytes(bytes: &[u8]) -> Result<PlayerSaveData, io::Error> {
    let plain = aes128_cbc_decrypt(bytes, &TERRARIA_PLR_KEY_IV, &TERRARIA_PLR_KEY_IV)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let mut cursor = Cursor::new(plain.as_slice());
    let r = &mut cursor;

    // 1. ReLogic Header
    let version = read_u32(r)?;
    let mut magic = [0u8; 7];
    r.read_exact(&mut magic)?;
    let file_type = read_u8(r)?;
    if &magic != RELOGIC_MAGIC || file_type != FILE_TYPE_PLAYER {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid retail ReLogic .plr header",
        ));
    }
    let _revision = read_u32(r)?;
    let _favorite_flags = read_u64(r)?;

    // 2. Identity & Appearance
    let name = read_string(r)?;
    let difficulty_byte = read_u8(r)?;
    if difficulty_byte > 3 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid retail character difficulty",
        ));
    }
    let difficulty = CharacterDifficulty::from_u8(difficulty_byte);
    let play_time_ticks = read_u64(r)?;
    let play_time_seconds = play_time_ticks / 10_000_000;
    let hair = read_i32(r)?.max(0) as u32;
    let hair_dye = read_u8(r)?;
    let team = if version >= 315 { read_u8(r)? } else { 0 };
    let mut _hide_acc = [0u8; 2];
    r.read_exact(&mut _hide_acc)?;
    let _hide_misc = read_u8(r)?;
    let skin_variant = read_u8(r)?;

    // 3. Life & Mana
    let hp = read_i32(r)?;
    let max_hp = read_i32(r)?;
    let mana = read_i32(r)?;
    let max_mana = read_i32(r)?;

    // 4. Permanent Upgrade Flags
    let demon_heart_used = read_bool(r)?;
    let unlocked_biome_torches = read_bool(r)?;
    let _using_biome_torches = read_bool(r)?;
    let artisan_loaf = read_bool(r)?;
    let vital_crystal = read_bool(r)?;
    let aegis_fruit = read_bool(r)?;
    let arcane_crystal = read_bool(r)?;
    let galaxy_pearl = read_bool(r)?;
    let gummy_worm = read_bool(r)?;
    let ambrosia = read_bool(r)?;
    let _downed_dd2 = read_bool(r)?;
    let _tax_money = read_i32(r)?;
    let _deaths_pve = read_i32(r)?;
    let _deaths_pvp = read_i32(r)?;

    let permanent_upgrades = PermanentUpgrades {
        vital_crystal,
        aegis_fruit,
        arcane_crystal,
        ambrosia,
        gummy_worm,
        galaxy_pearl,
        artisan_loaf,
        torch_gods_favor: unlocked_biome_torches,
    };

    // 5. 7 RGB Appearance Colors
    let mut hair_color = [0u8; 3];
    let mut skin_color = [0u8; 3];
    let mut eye_color = [0u8; 3];
    let mut shirt_color = [0u8; 3];
    let mut under_shirt_color = [0u8; 3];
    let mut pants_color = [0u8; 3];
    let mut shoe_color = [0u8; 3];
    r.read_exact(&mut hair_color)?;
    r.read_exact(&mut skin_color)?;
    r.read_exact(&mut eye_color)?;
    r.read_exact(&mut shirt_color)?;
    r.read_exact(&mut under_shirt_color)?;
    r.read_exact(&mut pants_color)?;
    r.read_exact(&mut shoe_color)?;

    // 6. 20 Equipment Slots
    let mut equip20 = [Item::EMPTY; 20];
    for slot in &mut equip20 {
        *slot = read_retail_equip(r)?;
    }
    let mut armor = [Item::EMPTY; ARMOR_SLOTS];
    armor.copy_from_slice(&equip20[0..3]);
    let mut accessories = [Item::EMPTY; ACCESSORY_SLOTS];
    accessories.copy_from_slice(&equip20[3..3 + ACCESSORY_SLOTS]);
    let mut vanity_armor = [Item::EMPTY; ARMOR_SLOTS];
    vanity_armor.copy_from_slice(&equip20[10..13]);

    // 7. 10 Dye Slots
    let mut dyes = [Item::EMPTY; DYE_SLOTS];
    for dye in &mut dyes {
        *dye = read_retail_equip(r)?;
    }

    // 8. 58 Inventory Slots
    let mut inventory = [Item::EMPTY; INVENTORY_SIZE];
    for item in &mut inventory {
        *item = read_item(r)?;
    }
    let mut coins = [Item::EMPTY; COIN_SLOTS];
    for item in &mut coins {
        *item = read_item(r)?;
    }
    let mut ammo = [Item::EMPTY; AMMO_SLOTS];
    for item in &mut ammo {
        *item = read_item(r)?;
    }

    // 9. 5 Misc Equips + 5 Misc Dyes
    let mut misc = [Item::EMPTY; 5];
    for item in &mut misc {
        *item = read_retail_equip(r)?;
    }
    for _ in 0..5 {
        let _ = read_retail_equip(r)?;
    }
    let vanity_pet = (!misc[0].is_empty()).then_some(misc[0].id);
    let light_pet = (!misc[1].is_empty()).then_some(misc[1].id);
    let active_mount = (!misc[3].is_empty()).then_some(misc[3].id);

    // 10. 4 Personal Banks
    let mut bank = [Item::EMPTY; BANK_SLOTS];
    for item in &mut bank {
        *item = read_retail_bank_item(r, false)?;
    }
    let mut bank2 = [Item::EMPTY; BANK_SLOTS];
    for item in &mut bank2 {
        *item = read_retail_bank_item(r, false)?;
    }
    let mut bank3 = [Item::EMPTY; BANK_SLOTS];
    for item in &mut bank3 {
        *item = read_retail_bank_item(r, false)?;
    }
    let mut bank4 = [Item::EMPTY; BANK_SLOTS];
    for item in &mut bank4 {
        *item = read_retail_bank_item(r, true)?;
    }
    let _void_vault_info = read_u8(r)?;

    // 11. 44 Buff Slots
    let mut buffs = Vec::new();
    for _ in 0..RETAIL_MAX_BUFFS {
        let buff_id = read_i32(r)?;
        let buff_time = read_i32(r)?;
        if buff_id > 0 && buff_time > 0 {
            if let Ok(id_u16) = u16::try_from(buff_id) {
                buffs.push((id_u16, buff_time as u32));
            }
        }
    }

    // 12. Spawn Points
    let mut spawn_points = Vec::new();
    for _ in 0..200 {
        let x = read_i32(r)?;
        if x == -1 {
            break;
        }
        let y = read_i32(r)?;
        let wid = read_i32(r)?;
        let _world_name = read_string(r)?;
        spawn_points.push(PlayerSpawnPoint {
            x,
            y,
            world_id: if wid != 0 { Some(wid) } else { None },
        });
    }
    let spawn_point = spawn_points.first().copied();

    // 13. Hotbar lock, info displays, quests, builder toggles, death & creative metadata
    let _hb_locked = read_bool(r)?;
    for _ in 0..13 {
        let _ = read_bool(r)?;
    }
    let _angler = read_i32(r)?;
    for _ in 0..4 {
        let _ = read_i32(r)?;
    }
    for _ in 0..12 {
        let _ = read_i32(r)?;
    }
    let _bartender = read_i32(r)?;
    let dead = read_bool(r)?;
    if dead {
        let _respawn_timer = read_i32(r)?;
    }
    let _last_saved = read_u64(r)?;
    let _golfer = read_i32(r)?;
    let sacrifices = read_i32(r)?.max(0) as usize;
    for _ in 0..sacrifices {
        let _item_name = read_string(r)?;
        let _count = read_i32(r)?;
    }
    let temp_flags = read_u8(r)?;
    for bit in 0..4 {
        if (temp_flags & (1 << bit)) != 0 {
            let _ = read_item(r)?;
        }
    }
    while read_bool(r)? {
        let power_id = read_u16(r)?;
        match power_id {
            0 | 2 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 => {
                let _ = read_bool(r)?;
            }
            _ => {
                let _ = read_f32(r)?;
            }
        }
    }
    let _unlocked_super_cart = read_bool(r)?;
    let _enabled_super_cart = read_bool(r)?;

    // 14. 3 Equipment Loadouts
    let active_loadout = (read_i32(r)?.max(0) as usize).min(LOADOUT_COUNT - 1);
    let mut loadouts: [EquipmentLoadout; LOADOUT_COUNT] =
        std::array::from_fn(|_| EquipmentLoadout::default());
    for loadout in &mut loadouts {
        let mut l_equip = [Item::EMPTY; 20];
        for slot in &mut l_equip {
            *slot = read_retail_equip(r)?;
        }
        loadout.armor.copy_from_slice(&l_equip[0..3]);
        loadout
            .accessories
            .copy_from_slice(&l_equip[3..3 + ACCESSORY_SLOTS]);
        loadout.vanity_armor.copy_from_slice(&l_equip[10..13]);
        for _ in 0..DYE_SLOTS {
            let _ = read_retail_equip(r)?;
        }
        for _ in 0..DYE_SLOTS {
            let _ = read_bool(r)?;
        }
    }

    Ok(PlayerSaveData {
        version,
        name,
        difficulty,
        play_time_seconds,
        hp,
        max_hp,
        mana,
        max_mana,
        max_mana_bonus: 0,
        demon_heart_used,
        position: WorldPos::ZERO,
        direction: Direction::Right,
        inventory,
        coins,
        ammo,
        armor,
        vanity_armor,
        accessories,
        dyes,
        bank,
        bank2,
        bank3,
        bank4,
        active_loadout,
        loadouts,
        permanent_upgrades,
        buffs,
        trash: Item::EMPTY,
        selected_slot: 0,
        spawn_point,
        spawn_points,
        light_pet,
        vanity_pet,
        active_mount,
        hair,
        hair_dye,
        team,
        skin_variant,
        hair_color,
        skin_color,
        eye_color,
        shirt_color,
        under_shirt_color,
        pants_color,
        shoe_color,
    })
}

/// Serializes a player's runtime state and inventory to raw player save bytes.
pub fn save_player_to_bytes(
    player: &PlayerState,
    inventory: &Inventory,
) -> Result<Vec<u8>, String> {
    let data = PlayerSaveData::from_state_and_inventory(player, inventory);
    data.to_bytes()
}

/// Deserializes a player's state and inventory from raw player save bytes.
pub fn load_player_from_bytes(bytes: &[u8]) -> Result<(PlayerState, Inventory), String> {
    let data = PlayerSaveData::from_bytes(bytes)?;
    Ok(data.into_state_and_inventory())
}

/// Saves a player's runtime state and inventory directly to a `.plr` file on disk (AES-128-CBC encrypted).
pub fn save_player_to_file<P: AsRef<Path>>(
    path: P,
    player: &PlayerState,
    inventory: &Inventory,
) -> Result<(), String> {
    let data = PlayerSaveData::from_state_and_inventory(player, inventory);
    let bytes = data.to_encrypted_plr_bytes()?;
    std::fs::write(path.as_ref(), bytes)
        .map_err(|e| format!("Failed to write player file {:?}: {e}", path.as_ref()))
}

/// Loads a player's runtime state and inventory directly from a file on disk.
pub fn load_player_from_file<P: AsRef<Path>>(path: P) -> Result<(PlayerState, Inventory), String> {
    let bytes = std::fs::read(path.as_ref())
        .map_err(|e| format!("Failed to read player file {:?}: {e}", path.as_ref()))?;
    load_player_from_bytes(&bytes)
}

/// Serializes full player save data (including difficulty, dyes, and spawn points) to bytes.
pub fn save_player_data_to_bytes(data: &PlayerSaveData) -> Result<Vec<u8>, String> {
    data.to_bytes()
}

/// Deserializes full player save data (including difficulty, dyes, and spawn points) from bytes.
pub fn load_player_data_from_bytes(bytes: &[u8]) -> Result<PlayerSaveData, String> {
    PlayerSaveData::from_bytes(bytes)
}

/// Saves full player save data directly to a file on disk.
pub fn save_player_data_to_file<P: AsRef<Path>>(
    path: P,
    data: &PlayerSaveData,
) -> Result<(), String> {
    data.save_to_file(path)
}

/// Loads full player save data directly from a file on disk.
pub fn load_player_data_from_file<P: AsRef<Path>>(path: P) -> Result<PlayerSaveData, String> {
    PlayerSaveData::load_from_file(path)
}

// ---------------------------------------------------------------------------
// Internal binary helper functions (.NET BinaryWriter / BinaryReader compatible)
// ---------------------------------------------------------------------------

fn write_u8<W: Write>(w: &mut W, val: u8) -> io::Result<()> {
    w.write_all(&[val])
}

fn write_i8<W: Write>(w: &mut W, val: i8) -> io::Result<()> {
    w.write_all(&[val as u8])
}

fn write_u16<W: Write>(w: &mut W, val: u16) -> io::Result<()> {
    w.write_all(&val.to_le_bytes())
}

fn write_i32<W: Write>(w: &mut W, val: i32) -> io::Result<()> {
    w.write_all(&val.to_le_bytes())
}

fn write_u32<W: Write>(w: &mut W, val: u32) -> io::Result<()> {
    w.write_all(&val.to_le_bytes())
}

fn write_u64<W: Write>(w: &mut W, val: u64) -> io::Result<()> {
    w.write_all(&val.to_le_bytes())
}

fn write_f32<W: Write>(w: &mut W, val: f32) -> io::Result<()> {
    w.write_all(&val.to_le_bytes())
}

fn write_bool<W: Write>(w: &mut W, val: bool) -> io::Result<()> {
    w.write_all(&[if val { 1 } else { 0 }])
}

fn write_7bit_int<W: Write>(w: &mut W, mut val: u32) -> io::Result<()> {
    while val >= 0x80 {
        w.write_all(&[((val & 0x7F) as u8) | 0x80])?;
        val >>= 7;
    }
    w.write_all(&[val as u8])
}

fn write_string<W: Write>(w: &mut W, s: &str) -> io::Result<()> {
    let bytes = s.as_bytes();
    write_7bit_int(w, bytes.len() as u32)?;
    w.write_all(bytes)
}

fn write_item<W: Write>(w: &mut W, item: &Item) -> io::Result<()> {
    write_i32(w, item.id.0)?;
    write_i32(w, item.stack)?;
    write_u8(w, item.prefix)?;
    write_bool(w, item.favorite)
}

fn write_items<W: Write>(w: &mut W, items: &[Item]) -> io::Result<()> {
    write_u16(w, items.len() as u16)?;
    for item in items {
        write_item(w, item)?;
    }
    Ok(())
}

fn read_u8<R: Read>(r: &mut R) -> io::Result<u8> {
    let mut buf = [0u8; 1];
    r.read_exact(&mut buf)?;
    Ok(buf[0])
}

fn read_i8<R: Read>(r: &mut R) -> io::Result<i8> {
    let mut buf = [0u8; 1];
    r.read_exact(&mut buf)?;
    Ok(buf[0] as i8)
}

fn read_u16<R: Read>(r: &mut R) -> io::Result<u16> {
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf)?;
    Ok(u16::from_le_bytes(buf))
}

fn read_i32<R: Read>(r: &mut R) -> io::Result<i32> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf)?;
    Ok(i32::from_le_bytes(buf))
}

fn read_u32<R: Read>(r: &mut R) -> io::Result<u32> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

fn read_u64<R: Read>(r: &mut R) -> io::Result<u64> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf)?;
    Ok(u64::from_le_bytes(buf))
}

fn read_f32<R: Read>(r: &mut R) -> io::Result<f32> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf)?;
    Ok(f32::from_le_bytes(buf))
}

fn read_bool<R: Read>(r: &mut R) -> io::Result<bool> {
    let mut buf = [0u8; 1];
    r.read_exact(&mut buf)?;
    Ok(buf[0] != 0)
}

fn read_7bit_int<R: Read>(r: &mut R) -> io::Result<u32> {
    let mut res = 0u32;
    let mut shift = 0;
    loop {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        let b = buf[0];
        res |= ((b & 0x7F) as u32) << shift;
        if (b & 0x80) == 0 {
            break;
        }
        shift += 7;
        if shift >= 35 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "7-bit int overflow in player save",
            ));
        }
    }
    Ok(res)
}

fn read_string<R: Read>(r: &mut R) -> io::Result<String> {
    let len = read_7bit_int(r)? as usize;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn read_item<R: Read>(r: &mut R) -> io::Result<Item> {
    let id = ItemId(read_i32(r)?);
    let stack = read_i32(r)?;
    let prefix = read_u8(r)?;
    let favorite = read_bool(r)?;
    if id == ItemId::NONE || stack <= 0 {
        Ok(Item::EMPTY)
    } else {
        Ok(Item {
            id,
            stack,
            prefix,
            favorite,
        })
    }
}

#[allow(clippy::needless_range_loop)]
fn read_items_into<R: Read, const N: usize>(r: &mut R, target: &mut [Item; N]) -> io::Result<()> {
    let count = read_u16(r)? as usize;
    for i in 0..count {
        let item = read_item(r)?;
        if i < N {
            target[i] = item;
        }
    }
    for i in count..N {
        target[i] = Item::EMPTY;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Unit tests (strictly synthetic / tempdir; never touch retail player files)
// ---------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    #[test]
    fn test_player_save_data_default_roundtrip() {
        let original = PlayerSaveData::default();
        let bytes = original.to_bytes().expect("Serialization must succeed");
        assert!(bytes.len() > 100);
        let loaded = PlayerSaveData::from_bytes(&bytes).expect("Deserialization must succeed");
        assert_eq!(original, loaded);
    }

    #[test]
    fn test_player_save_load_fidelity_full() {
        let mut original = PlayerSaveData::new("TerrarianChampion");
        original.difficulty = CharacterDifficulty::master_mode_or_hardcore();
        original.play_time_seconds = 86400 * 3 + 1234;
        original.hp = 480;
        original.max_hp = 500;
        original.mana = 180;
        original.max_mana = 200;
        original.max_mana_bonus = 40;
        original.demon_heart_used = true;
        original.position = WorldPos::new(1234.5, 678.25);
        original.direction = Direction::Left;
        original.selected_slot = 4;

        // Populate inventory slots
        original.inventory[0] = Item {
            id: ItemId(1), // Iron Broadsword
            stack: 1,
            prefix: 81, // Legendary
            favorite: true,
        };
        original.inventory[1] = Item {
            id: ItemId(8), // Torch
            stack: 999,
            prefix: 0,
            favorite: false,
        };
        original.inventory[49] = Item {
            id: ItemId(188), // Healing Potion
            stack: 30,
            prefix: 0,
            favorite: true,
        };

        // Coins and ammo
        original.coins[0] = Item::new(ItemId(71), 50); // Copper
        original.coins[1] = Item::new(ItemId(72), 35); // Silver
        original.coins[2] = Item::new(ItemId(73), 12); // Gold
        original.coins[3] = Item::new(ItemId(74), 2); // Platinum

        original.ammo[0] = Item::new(ItemId(40), 999); // Wooden Arrow
        original.ammo[1] = Item::new(ItemId(97), 250); // Musket Ball

        // Equipment: Armor
        original.armor[0] = Item {
            id: ItemId(228), // Molten Helmet
            stack: 1,
            prefix: 0,
            favorite: false,
        };
        original.armor[1] = Item {
            id: ItemId(229), // Molten Breastplate
            stack: 1,
            prefix: 0,
            favorite: false,
        };
        original.armor[2] = Item {
            id: ItemId(230), // Molten Greaves
            stack: 1,
            prefix: 0,
            favorite: false,
        };

        // Vanity armor
        original.vanity_armor[0] = Item::new(ItemId(237), 1); // Ninja Hood

        // Accessories
        original.accessories[0] = Item {
            id: ItemId(54), // Hermes Boots
            stack: 1,
            prefix: 65, // Warding
            favorite: false,
        };
        original.accessories[1] = Item {
            id: ItemId(53), // Cloud in a Bottle
            stack: 1,
            prefix: 67, // Menacing
            favorite: false,
        };
        original.accessories[2] = Item {
            id: ItemId(158), // Lucky Horseshoe
            stack: 1,
            prefix: 62, // Quick
            favorite: false,
        };
        original.accessories[5] = Item {
            id: ItemId(489), // Warrior Emblem
            stack: 1,
            prefix: 66, // Violent
            favorite: false,
        };

        // Dyes
        for i in 0..DYE_SLOTS {
            original.dyes[i] = Item::new(ItemId((1000 + i) as i32), 1);
        }

        // Bank and Trash
        original.bank[0] = Item::new(ItemId(73), 99); // Gold coins in bank
        original.trash = Item::new(ItemId(2), 5); // Dirt in trash

        // Spawn points
        let primary_spawn = PlayerSpawnPoint::with_world(150, 85, 1234567);
        original = original.with_spawn_point(primary_spawn);
        original
            .spawn_points
            .push(PlayerSpawnPoint::with_world(200, 100, 7654321));

        // Pets and Mount
        original.light_pet = Some(ItemId(425)); // Shadow Orb
        original.vanity_pet = Some(ItemId(603)); // Baby Dinosaur
        original.active_mount = Some(ItemId(118)); // Slime Mount

        // Colors
        original.hair = 7;
        original.hair_color = [12, 34, 56];
        original.skin_color = [78, 90, 12];
        original.eye_color = [34, 56, 78];
        original.shirt_color = [90, 12, 34];
        original.under_shirt_color = [56, 78, 90];
        original.pants_color = [12, 34, 56];
        original.shoe_color = [78, 90, 12];

        // Serialize and Deserialize
        let bytes = original.to_bytes().expect("Serialization must succeed");
        let loaded = PlayerSaveData::from_bytes(&bytes).expect("Deserialization must succeed");

        assert_eq!(original, loaded);
        assert_eq!(loaded.name, "TerrarianChampion");
        assert_eq!(loaded.difficulty, CharacterDifficulty::Hardcore);
        assert_eq!(loaded.hp, 480);
        assert_eq!(loaded.max_hp, 500);
        assert_eq!(loaded.mana, 180);
        assert_eq!(loaded.max_mana, 200);
        assert_eq!(loaded.inventory[0].prefix, 81);
        assert_eq!(loaded.coins[3].stack, 2);
        assert_eq!(loaded.dyes[9].id, ItemId(1009));
        assert_eq!(loaded.spawn_tile_pos(), Some(TilePos::new(150, 85)));
        assert_eq!(loaded.spawn_points.len(), 2);
    }

    #[test]
    fn test_save_player_to_bytes_and_load_roundtrip() {
        let spawn_pos = WorldPos::new(600.0, 400.0);
        let mut player = PlayerState::new("Explorer", spawn_pos);
        player.hp = 350;
        player.max_hp = 400;
        player.mana = 100;
        player.max_mana = 100;
        player.demon_heart_used = true;
        player.direction = Direction::Left;
        player.light_pet = Some(ItemId(425));

        let mut inventory = Inventory::new();
        inventory.slots[0] = Item::new(ItemId(1), 1);
        inventory.coins[0] = Item::new(ItemId(71), 99);
        inventory.armor[0] = Item::new(ItemId(89), 1);
        inventory.accessories[0] = Item::new(ItemId(54), 1);
        inventory.selected_slot = 2;

        let bytes = save_player_to_bytes(&player, &inventory).expect("Save to bytes must succeed");
        let (loaded_player, loaded_inv) =
            load_player_from_bytes(&bytes).expect("Load from bytes must succeed");

        assert_eq!(loaded_player.name, "Explorer");
        assert_eq!(loaded_player.hp, 350);
        assert_eq!(loaded_player.max_hp, 400);
        assert_eq!(loaded_player.mana, 100);
        assert_eq!(loaded_player.max_mana, 100);
        assert!(loaded_player.demon_heart_used);
        assert_eq!(loaded_player.direction, Direction::Left);
        assert_eq!(loaded_player.light_pet, Some(ItemId(425)));
        assert_eq!(loaded_player.body.position, spawn_pos);

        assert_eq!(loaded_inv.slots[0].id, ItemId(1));
        assert_eq!(loaded_inv.coins[0].stack, 99);
        assert_eq!(loaded_inv.armor[0].id, ItemId(89));
        assert_eq!(loaded_inv.accessories[0].id, ItemId(54));
        assert_eq!(loaded_inv.selected_slot, 2);
    }

    #[test]
    fn test_file_roundtrip_tempdir() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join(format!(
            "synthetic_test_player_{}_{}.plr",
            std::process::id(),
            12345
        ));

        let original =
            PlayerSaveData::new("TempHero").with_difficulty(CharacterDifficulty::Journey);
        original
            .save_to_file(&test_file)
            .expect("Saving to temp file must succeed");

        assert!(test_file.exists());

        let loaded = PlayerSaveData::load_from_file(&test_file)
            .expect("Loading from temp file must succeed");
        assert_eq!(original.name, loaded.name);
        assert_eq!(original.difficulty, loaded.difficulty);
        assert_eq!(loaded.difficulty, CharacterDifficulty::Journey);

        // Clean up synthetic temp file strictly
        let _ = std::fs::remove_file(&test_file);
        assert!(!test_file.exists());
    }

    #[test]
    fn test_truncated_or_corrupt_data_returns_error() {
        assert!(load_player_from_bytes(&[]).is_err());
        assert!(load_player_from_bytes(b"short").is_err());
        assert!(load_player_from_bytes(b"relogic_invalid_too_short").is_err());

        // Corrupted footer
        let original = PlayerSaveData::default();
        let mut bytes = original.to_bytes().unwrap();
        let len = bytes.len();
        bytes[len - 1] ^= 0xFF; // corrupt footer byte
        assert!(PlayerSaveData::from_bytes(&bytes).is_err());
    }

    #[test]
    fn test_character_difficulty_variants() {
        for (byte, expected) in [
            (0, CharacterDifficulty::Classic),
            (1, CharacterDifficulty::Mediumcore),
            (2, CharacterDifficulty::Hardcore),
            (3, CharacterDifficulty::Journey),
            (99, CharacterDifficulty::Classic), // default fallback
        ] {
            let diff = CharacterDifficulty::from_u8(byte);
            assert_eq!(diff, expected);
            if byte <= 3 {
                assert_eq!(diff.as_u8(), byte);
            }
        }

        assert!(CharacterDifficulty::Classic.is_classic());
        assert!(CharacterDifficulty::Mediumcore.is_mediumcore());
        assert!(CharacterDifficulty::Hardcore.is_hardcore());
        assert!(CharacterDifficulty::Journey.is_journey());
    }

    #[test]
    fn test_dyes_and_spawn_point_preservation() {
        let mut save = PlayerSaveData::default();
        let dye_item = Item::new(ItemId(1050), 1);
        assert!(save.set_dye(0, dye_item));
        assert!(save.set_dye(9, dye_item));
        assert!(!save.set_dye(10, dye_item)); // Out of bounds

        assert_eq!(save.dye(0), Some(&dye_item));
        assert_eq!(save.dye(9), Some(&dye_item));
        assert_eq!(save.dye(10), None);

        let spawn = PlayerSpawnPoint::with_world(300, 150, 42);
        save = save.with_spawn_point(spawn);
        assert_eq!(save.spawn_tile_pos(), Some(TilePos::new(300, 150)));

        let bytes = save.to_bytes().unwrap();
        let loaded = PlayerSaveData::from_bytes(&bytes).unwrap();
        assert_eq!(loaded.dye(0), Some(&dye_item));
        assert_eq!(loaded.dye(9), Some(&dye_item));
        assert_eq!(loaded.spawn_tile_pos(), Some(TilePos::new(300, 150)));
        assert_eq!(loaded.spawn_points.len(), 1);
        assert_eq!(loaded.spawn_points[0].world_id, Some(42));
    }

    #[test]
    fn test_owned_profile_aes128_cbc_encryption_roundtrip() {
        let mut save = PlayerSaveData::new("RetailHero");
        save.hp = 400;
        save.max_hp = 400;
        save.mana = 200;
        save.max_mana = 200;

        let encrypted = save.to_encrypted_plr_bytes().unwrap();
        assert_eq!(encrypted.len() % 16, 0);
        // Must NOT contain plaintext "relogic" magic
        assert!(!encrypted.windows(7).any(|w| w == b"relogic"));

        let decrypted = PlayerSaveData::from_encrypted_plr_bytes(&encrypted).unwrap();
        assert_eq!(decrypted.name, "RetailHero");
        assert_eq!(decrypted.hp, 400);
        assert_eq!(decrypted.max_mana, 200);

        // Auto-detect via from_bytes
        let auto = PlayerSaveData::from_bytes(&encrypted).unwrap();
        assert_eq!(auto.name, "RetailHero");

        // Reject truncated / malformed ciphertext
        assert!(PlayerSaveData::from_encrypted_plr_bytes(&encrypted[..15]).is_err());
    }

    #[test]
    fn encrypted_native_fixture_requires_preview_and_imports_to_owned_profile() {
        let hex = include_str!("../tests/fixtures/native-v315-prefix.hex").trim();
        let source: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect();
        let directory = tempfile::tempdir().unwrap();
        let native_path = directory.path().join("native.plr");
        std::fs::write(&native_path, &source).unwrap();

        let direct_error = PlayerSaveData::load_from_file(&native_path).unwrap_err();
        assert!(direct_error.contains("--inspect-player"));
        let preview =
            crate::retail_preview::RetailPlayerPreview::load_from_file(&native_path).unwrap();
        assert_eq!(preview.version, 315);
        assert_eq!(preview.name, "Fixture315");
        let player = preview.to_owned_profile();
        let owned_path = directory.path().join("owned.plr");
        player.save_to_file(&owned_path).unwrap();
        assert_eq!(PlayerSaveData::load_from_file(&owned_path).unwrap(), player);
        assert_eq!(std::fs::read(&native_path).unwrap(), source);
    }

    #[test]
    fn test_aes128_fips197_nist_known_answer_vectors() {
        // 1. Official FIPS-197 Appendix C.1 AES-128 single-block test vector
        let key_c1: [u8; 16] = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let pt_c1: [u8; 16] = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let expected_ct_c1: [u8; 16] = [
            0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
            0xc5, 0x5a,
        ];
        let rk_c1 = aes128_key_expansion(&key_c1);
        let ct_c1 = aes128_encrypt_block(&pt_c1, &rk_c1);
        assert_eq!(ct_c1, expected_ct_c1);
        assert_eq!(aes128_decrypt_block(&ct_c1, &rk_c1), pt_c1);

        // 2. Official NIST SP 800-38A F.2.1 CBC-AES128 multi-block test vector
        let key_cbc: [u8; 16] = [
            0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf,
            0x4f, 0x3c,
        ];
        let iv_cbc: [u8; 16] = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let pt_cbc: [u8; 32] = [
            0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96, 0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93,
            0x17, 0x2a, 0xae, 0x2d, 0x8a, 0x57, 0x1e, 0x03, 0xac, 0x9c, 0x9e, 0xb7, 0x6f, 0xac,
            0x45, 0xaf, 0x8e, 0x51,
        ];
        let expected_cbc_prefix: [u8; 32] = [
            0x76, 0x49, 0xab, 0xac, 0x81, 0x19, 0xb2, 0x46, 0xce, 0xe9, 0x8e, 0x9b, 0x12, 0xe9,
            0x19, 0x7d, 0x50, 0x86, 0xcb, 0x9b, 0x50, 0x72, 0x19, 0xee, 0x95, 0xdb, 0x11, 0x3a,
            0x91, 0x76, 0x78, 0xb2,
        ];
        let enc_cbc = aes128_cbc_encrypt(&pt_cbc, &key_cbc, &iv_cbc);
        assert_eq!(&enc_cbc[..32], &expected_cbc_prefix);
        let dec_cbc = aes128_cbc_decrypt(&enc_cbc, &key_cbc, &iv_cbc).unwrap();
        assert_eq!(dec_cbc.as_slice(), &pt_cbc);

        // 3. Verify Terraria UTF-16LE("h3y_gUyZ") key/IV bytes
        assert_eq!(
            TERRARIA_PLR_KEY_IV,
            [
                0x68, 0x00, 0x33, 0x00, 0x79, 0x00, 0x5F, 0x00, 0x67, 0x00, 0x55, 0x00, 0x79, 0x00,
                0x5A, 0x00
            ]
        );
    }

    #[test]
    fn test_retail_plr_v315_export_import_roundtrip_and_preview_agreement() {
        let mut original = PlayerSaveData::new("MoonLordSlayer");
        original.difficulty = CharacterDifficulty::Journey;
        original.play_time_seconds = 12_345;
        original.hp = 485;
        original.max_hp = 500;
        original.mana = 180;
        original.max_mana = 200;
        original.demon_heart_used = true;
        original.hair = 42;
        original.hair_dye = 3;
        original.team = 4;
        original.skin_variant = 2;
        original.hair_color = [10, 20, 30];
        original.shoe_color = [200, 150, 100];
        original.permanent_upgrades = PermanentUpgrades {
            vital_crystal: true,
            aegis_fruit: true,
            arcane_crystal: true,
            ambrosia: true,
            gummy_worm: false,
            galaxy_pearl: true,
            artisan_loaf: true,
            torch_gods_favor: true,
        };
        original.armor = [
            Item::new(ItemId(2763), 1),
            Item::new(ItemId(2764), 1),
            Item::new(ItemId(2765), 1),
        ];
        original.vanity_armor[0] = Item::new(ItemId(237), 1);
        original.accessories[0] = Item {
            id: ItemId(4954),
            stack: 1,
            prefix: 65,
            favorite: false,
        };
        original.accessories[5] = Item::new(ItemId(4989), 1);
        original.dyes[0] = Item::new(ItemId(1007), 1);
        original.inventory[0] = Item {
            id: ItemId(4956),
            stack: 1,
            prefix: 81,
            favorite: true,
        };
        original.coins[3] = Item::new(ItemId(74), 99);
        original.ammo[0] = Item::new(ItemId(3568), 999);
        original.light_pet = Some(ItemId(115));
        original.vanity_pet = Some(ItemId(603));
        original.active_mount = Some(ItemId(4796));
        original.bank[0] = Item::new(ItemId(74), 50);
        original.bank2[1] = Item::new(ItemId(499), 30);
        original.bank3[2] = Item::new(ItemId(3544), 20);
        original.bank4[3] = Item {
            id: ItemId(292),
            stack: 15,
            prefix: 0,
            favorite: true,
        };
        original.buffs = vec![
            (BuffKind::Ironskin.buff_id(), 14_400),
            (BuffKind::Lifeforce.buff_id(), 28_800),
        ];
        original.spawn_points = vec![
            PlayerSpawnPoint::with_world(2100, 420, 777_001),
            PlayerSpawnPoint::with_world(1024, 300, 888_002),
        ];
        original.spawn_point = Some(original.spawn_points[0]);
        original.active_loadout = 2;
        original.loadouts[0].armor[0] = Item::new(ItemId(2763), 1);
        original.loadouts[1].armor[0] = Item::new(ItemId(2757), 1);
        original.loadouts[2].accessories[0] = Item::new(ItemId(5000), 1);

        let retail_bytes = export_retail_plr_bytes(&original).unwrap();
        assert_eq!(retail_bytes.len() % 16, 0);
        assert!(!retail_bytes.windows(7).any(|w| w == b"relogic"));

        // Cross-validate v315 prefix with independent RetailPlayerPreview parser
        let preview =
            crate::retail_preview::RetailPlayerPreview::from_bytes(&retail_bytes).unwrap();
        assert_eq!(preview.version, 315);
        assert_eq!(preview.name, "MoonLordSlayer");
        assert_eq!(preview.team, Some(4));
        assert_eq!(preview.health, 485);
        assert_eq!(preview.max_health, 500);
        assert!(preview.demon_heart_used);
        assert_eq!(preview.equipment[0].id, ItemId(2763));
        assert_eq!(preview.inventory[0].id, ItemId(4956));
        assert!(preview.inventory[0].favorite);

        // Full retail import round-trip
        let imported = import_retail_plr_bytes(&retail_bytes).unwrap();
        assert_eq!(imported.version, CURRENT_PLAYER_VERSION);
        assert_eq!(imported.name, original.name);
        assert_eq!(imported.difficulty, original.difficulty);
        assert_eq!(imported.play_time_seconds, original.play_time_seconds);
        assert_eq!(imported.hp, original.hp);
        assert_eq!(imported.max_hp, original.max_hp);
        assert_eq!(imported.mana, original.mana);
        assert_eq!(imported.max_mana, original.max_mana);
        assert_eq!(imported.demon_heart_used, original.demon_heart_used);
        assert_eq!(imported.permanent_upgrades, original.permanent_upgrades);
        assert_eq!(imported.armor, original.armor);
        assert_eq!(imported.vanity_armor, original.vanity_armor);
        assert_eq!(imported.accessories, original.accessories);
        assert_eq!(imported.dyes, original.dyes);
        assert_eq!(imported.inventory[0], original.inventory[0]);
        assert_eq!(imported.coins[3], original.coins[3]);
        assert_eq!(imported.ammo[0], original.ammo[0]);
        assert_eq!(imported.bank[0], original.bank[0]);
        assert_eq!(imported.bank2[1], original.bank2[1]);
        assert_eq!(imported.bank3[2], original.bank3[2]);
        assert_eq!(imported.bank4[3], original.bank4[3]);
        assert_eq!(imported.buffs, original.buffs);
        assert_eq!(imported.spawn_points, original.spawn_points);
        assert_eq!(imported.active_loadout, original.active_loadout);
        assert_eq!(imported.loadouts, original.loadouts);
        assert_eq!(imported.light_pet, original.light_pet);
        assert_eq!(imported.vanity_pet, original.vanity_pet);
        assert_eq!(imported.active_mount, original.active_mount);
    }

    #[test]
    fn test_from_player_and_apply_to_player_preserves_all_banks_and_loadouts() {
        let mut player = PlayerState::new("Archivist", WorldPos::new(100.0, 200.0));
        player.inventory.ensure_personal_banks();
        player.inventory.bank[0] = Item::new(ItemId(74), 10);
        player.inventory.safe[5] = Item::new(ItemId(499), 25);
        player.inventory.defenders_forge[7] = Item::new(ItemId(3544), 15);
        player.inventory.void_vault[9] = Item {
            id: ItemId(292),
            stack: 12,
            prefix: 0,
            favorite: true,
        };
        player.inventory.armor[0] = Item::new(ItemId(2763), 1);
        assert!(player.inventory.switch_loadout(1));
        player.inventory.armor[0] = Item::new(ItemId(2757), 1);
        assert!(player.inventory.switch_loadout(2));
        player.inventory.accessories[0] = Item::new(ItemId(4954), 1);
        assert!(player.consume_shimmer_upgrade(ItemId(5338))); // Aegis Fruit
        player.apply_buff(BuffKind::Endurance, 7200);

        let save = PlayerSaveData::from_player(&player);
        let bytes = save.to_bytes().unwrap();
        let loaded = PlayerSaveData::from_bytes(&bytes).unwrap();

        let mut restored = PlayerState::new("Empty", WorldPos::ZERO);
        loaded.apply_to_player(&mut restored);

        assert_eq!(restored.inventory.bank[0].id, ItemId(74));
        assert_eq!(restored.inventory.piggy_bank[0].id, ItemId(74));
        assert_eq!(restored.inventory.safe[5], Item::new(ItemId(499), 25));
        assert_eq!(
            restored.inventory.defenders_forge[7],
            Item::new(ItemId(3544), 15)
        );
        assert_eq!(restored.inventory.void_vault[9].id, ItemId(292));
        assert!(restored.inventory.void_vault[9].favorite);
        assert_eq!(restored.inventory.active_loadout, 2);
        assert_eq!(
            restored.inventory.saved_loadouts[0].armor[0].id,
            ItemId(2763)
        );
        assert_eq!(
            restored.inventory.saved_loadouts[1].armor[0].id,
            ItemId(2757)
        );
        assert_eq!(restored.inventory.accessories[0].id, ItemId(4954));
        assert!(restored.permanent_upgrades.aegis_fruit);
        assert_eq!(restored.effective_defense(), 4);
        assert!(restored.has_buff(BuffKind::Endurance));
    }

    impl CharacterDifficulty {
        fn master_mode_or_hardcore() -> Self {
            Self::Hardcore
        }
    }
}

/// Retail Terraria `.plr` AES-128-CBC key and IV: `"h3y_gUyZ"` encoded as UTF-16LE.
pub const TERRARIA_PLR_KEY_IV: [u8; 16] = [
    b'h', 0, b'3', 0, b'y', 0, b'_', 0, b'g', 0, b'U', 0, b'y', 0, b'Z', 0,
];

const AES_SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

const AES_INV_SBOX: [u8; 256] = [
    0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
    0x7c, 0xe3, 0x39, 0x82, 0x9b, 0x2f, 0xff, 0x87, 0x34, 0x8e, 0x43, 0x44, 0xc4, 0xde, 0xe9, 0xcb,
    0x54, 0x7b, 0x94, 0x32, 0xa6, 0xc2, 0x23, 0x3d, 0xee, 0x4c, 0x95, 0x0b, 0x42, 0xfa, 0xc3, 0x4e,
    0x08, 0x2e, 0xa1, 0x66, 0x28, 0xd9, 0x24, 0xb2, 0x76, 0x5b, 0xa2, 0x49, 0x6d, 0x8b, 0xd1, 0x25,
    0x72, 0xf8, 0xf6, 0x64, 0x86, 0x68, 0x98, 0x16, 0xd4, 0xa4, 0x5c, 0xcc, 0x5d, 0x65, 0xb6, 0x92,
    0x6c, 0x70, 0x48, 0x50, 0xfd, 0xed, 0xb9, 0xda, 0x5e, 0x15, 0x46, 0x57, 0xa7, 0x8d, 0x9d, 0x84,
    0x90, 0xd8, 0xab, 0x00, 0x8c, 0xbc, 0xd3, 0x0a, 0xf7, 0xe4, 0x58, 0x05, 0xb8, 0xb3, 0x45, 0x06,
    0xd0, 0x2c, 0x1e, 0x8f, 0xca, 0x3f, 0x0f, 0x02, 0xc1, 0xaf, 0xbd, 0x03, 0x01, 0x13, 0x8a, 0x6b,
    0x3a, 0x91, 0x11, 0x41, 0x4f, 0x67, 0xdc, 0xea, 0x97, 0xf2, 0xcf, 0xce, 0xf0, 0xb4, 0xe6, 0x73,
    0x96, 0xac, 0x74, 0x22, 0xe7, 0xad, 0x35, 0x85, 0xe2, 0xf9, 0x37, 0xe8, 0x1c, 0x75, 0xdf, 0x6e,
    0x47, 0xf1, 0x1a, 0x71, 0x1d, 0x29, 0xc5, 0x89, 0x6f, 0xb7, 0x62, 0x0e, 0xaa, 0x18, 0xbe, 0x1b,
    0xfc, 0x56, 0x3e, 0x4b, 0xc6, 0xd2, 0x79, 0x20, 0x9a, 0xdb, 0xc0, 0xfe, 0x78, 0xcd, 0x5a, 0xf4,
    0x1f, 0xdd, 0xa8, 0x33, 0x88, 0x07, 0xc7, 0x31, 0xb1, 0x12, 0x10, 0x59, 0x27, 0x80, 0xec, 0x5f,
    0x60, 0x51, 0x7f, 0xa9, 0x19, 0xb5, 0x4a, 0x0d, 0x2d, 0xe5, 0x7a, 0x9f, 0x93, 0xc9, 0x9c, 0xef,
    0xa0, 0xe0, 0x3b, 0x4d, 0xae, 0x2a, 0xf5, 0xb0, 0xc8, 0xeb, 0xbb, 0x3c, 0x83, 0x53, 0x99, 0x61,
    0x17, 0x2b, 0x04, 0x7e, 0xba, 0x77, 0xd6, 0x26, 0xe1, 0x69, 0x14, 0x63, 0x55, 0x21, 0x0c, 0x7d,
];

const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

#[inline]
fn xtime(x: u8) -> u8 {
    (x << 1) ^ (((x >> 7) & 1) * 0x1b)
}

#[inline]
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    p
}

pub fn aes128_key_expansion(key: &[u8; 16]) -> [[u8; 16]; 11] {
    let mut rk = [[0u8; 16]; 11];
    rk[0] = *key;
    for round in 1..=10 {
        let prev = rk[round - 1];
        let mut next = [0u8; 16];
        next[0] = prev[0] ^ AES_SBOX[prev[13] as usize] ^ RCON[round - 1];
        next[1] = prev[1] ^ AES_SBOX[prev[14] as usize];
        next[2] = prev[2] ^ AES_SBOX[prev[15] as usize];
        next[3] = prev[3] ^ AES_SBOX[prev[12] as usize];
        for i in 4..16 {
            next[i] = prev[i] ^ next[i - 4];
        }
        rk[round] = next;
    }
    rk
}

pub fn aes128_encrypt_block(block: &[u8; 16], rk: &[[u8; 16]; 11]) -> [u8; 16] {
    let mut s = *block;
    for i in 0..16 {
        s[i] ^= rk[0][i];
    }
    for (round, round_key) in rk.iter().enumerate().skip(1) {
        for b in &mut s {
            *b = AES_SBOX[*b as usize];
        }
        // ShiftRows
        let t = s;
        s[1] = t[5];
        s[5] = t[9];
        s[9] = t[13];
        s[13] = t[1];
        s[2] = t[10];
        s[6] = t[14];
        s[10] = t[2];
        s[14] = t[6];
        s[3] = t[15];
        s[7] = t[3];
        s[11] = t[7];
        s[15] = t[11];
        if round < 10 {
            for col in 0..4 {
                let c = col * 4;
                let (a0, a1, a2, a3) = (s[c], s[c + 1], s[c + 2], s[c + 3]);
                s[c] = gmul(a0, 2) ^ gmul(a1, 3) ^ a2 ^ a3;
                s[c + 1] = a0 ^ gmul(a1, 2) ^ gmul(a2, 3) ^ a3;
                s[c + 2] = a0 ^ a1 ^ gmul(a2, 2) ^ gmul(a3, 3);
                s[c + 3] = gmul(a0, 3) ^ a1 ^ a2 ^ gmul(a3, 2);
            }
        }
        for i in 0..16 {
            s[i] ^= round_key[i];
        }
    }
    s
}

pub fn aes128_decrypt_block(block: &[u8; 16], rk: &[[u8; 16]; 11]) -> [u8; 16] {
    let mut s = *block;
    for i in 0..16 {
        s[i] ^= rk[10][i];
    }
    for round in (0..10).rev() {
        // InvShiftRows
        let t = s;
        s[1] = t[13];
        s[5] = t[1];
        s[9] = t[5];
        s[13] = t[9];
        s[2] = t[10];
        s[6] = t[14];
        s[10] = t[2];
        s[14] = t[6];
        s[3] = t[7];
        s[7] = t[11];
        s[11] = t[15];
        s[15] = t[3];
        for b in &mut s {
            *b = AES_INV_SBOX[*b as usize];
        }
        for i in 0..16 {
            s[i] ^= rk[round][i];
        }
        if round > 0 {
            for col in 0..4 {
                let c = col * 4;
                let (a0, a1, a2, a3) = (s[c], s[c + 1], s[c + 2], s[c + 3]);
                s[c] = gmul(a0, 14) ^ gmul(a1, 11) ^ gmul(a2, 13) ^ gmul(a3, 9);
                s[c + 1] = gmul(a0, 9) ^ gmul(a1, 14) ^ gmul(a2, 11) ^ gmul(a3, 13);
                s[c + 2] = gmul(a0, 13) ^ gmul(a1, 9) ^ gmul(a2, 14) ^ gmul(a3, 11);
                s[c + 3] = gmul(a0, 11) ^ gmul(a1, 13) ^ gmul(a2, 9) ^ gmul(a3, 14);
            }
        }
    }
    s
}

pub fn aes128_cbc_encrypt(plaintext: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Vec<u8> {
    let rk = aes128_key_expansion(key);
    let pad_len = 16 - (plaintext.len() % 16);
    let mut padded = Vec::with_capacity(plaintext.len() + pad_len);
    padded.extend_from_slice(plaintext);
    padded.resize(plaintext.len() + pad_len, pad_len as u8);

    let mut out = Vec::with_capacity(padded.len());
    let mut prev = *iv;
    for chunk in padded.as_chunks::<16>().0 {
        let mut block = [0u8; 16];
        for i in 0..16 {
            block[i] = chunk[i] ^ prev[i];
        }
        let enc = aes128_encrypt_block(&block, &rk);
        out.extend_from_slice(&enc);
        prev = enc;
    }
    out
}

pub fn aes128_cbc_decrypt(
    ciphertext: &[u8],
    key: &[u8; 16],
    iv: &[u8; 16],
) -> Result<Vec<u8>, String> {
    if ciphertext.is_empty() || !ciphertext.len().is_multiple_of(16) {
        return Err("Invalid AES-128-CBC ciphertext length".to_string());
    }
    let rk = aes128_key_expansion(key);
    let mut out = Vec::with_capacity(ciphertext.len());
    let mut prev = *iv;
    for chunk in ciphertext.as_chunks::<16>().0 {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        let dec = aes128_decrypt_block(&block, &rk);
        for i in 0..16 {
            out.push(dec[i] ^ prev[i]);
        }
        prev = block;
    }
    let pad = *out.last().ok_or("Empty decrypted output")? as usize;
    if pad == 0 || pad > 16 || pad > out.len() {
        return Err("Invalid PKCS7 padding in .plr file".to_string());
    }
    if out[out.len() - pad..].iter().any(|&b| b as usize != pad) {
        return Err("Corrupt PKCS7 padding in .plr file".to_string());
    }
    out.truncate(out.len() - pad);
    Ok(out)
}
