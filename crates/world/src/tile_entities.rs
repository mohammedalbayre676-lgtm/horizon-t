//! Persistent tile entity metadata store for Chests, Signs/Tombstones, Item Frames,
//! Weapon Racks, and Mannequins/Womannequins.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use terraria_core::prelude::TilePos;

/// Vanilla Terraria maximum length (in characters) for a custom Chest name.
pub const MAX_CHEST_NAME_LEN: usize = 20;

/// World-level storage for interactive tile entity metadata keyed by origin [`TilePos`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileEntityStore {
    /// Custom names assigned to placed Chests (max [`MAX_CHEST_NAME_LEN`] = 20 chars).
    pub chest_names: HashMap<TilePos, String>,
    /// Text inscribed on Signs, Announcement Boxes, and Tombstones.
    pub sign_texts: HashMap<TilePos, String>,
    /// Displayed `ItemID` mounted inside Item Frames (`TileID::ITEM_FRAME`).
    pub item_frames: HashMap<TilePos, u16>,
    /// Displayed weapon `ItemID` mounted on Weapon Racks (`TileID::WEAPONS_RACK`).
    pub weapon_racks: HashMap<TilePos, u16>,
    /// Equipped `[head, body, legs]` `ItemID`s displayed on Mannequins / Womannequins.
    pub mannequins: HashMap<TilePos, [u16; 3]>,
}

impl TileEntityStore {
    /// Creates an empty [`TileEntityStore`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets or updates a chest's display name, truncating to [`MAX_CHEST_NAME_LEN`] characters.
    /// Passing an empty or whitespace-only string removes the custom name.
    pub fn set_chest_name(&mut self, pos: TilePos, name: &str) {
        let trimmed: String = name.trim().chars().take(MAX_CHEST_NAME_LEN).collect();
        if trimmed.is_empty() {
            self.chest_names.remove(&pos);
        } else {
            self.chest_names.insert(pos, trimmed);
        }
    }

    /// Returns the custom chest name at `pos`, if any.
    #[inline]
    pub fn chest_name(&self, pos: TilePos) -> Option<&str> {
        self.chest_names.get(&pos).map(String::as_str)
    }

    /// Removes and returns any custom chest name at `pos`.
    #[inline]
    pub fn remove_chest_name(&mut self, pos: TilePos) -> Option<String> {
        self.chest_names.remove(&pos)
    }

    /// Sets the inscription text on a Sign or Tombstone at `pos`.
    pub fn set_sign_text(&mut self, pos: TilePos, text: impl Into<String>) {
        self.sign_texts.insert(pos, text.into());
    }

    /// Returns the sign/tombstone text at `pos`, if any.
    #[inline]
    pub fn sign_text(&self, pos: TilePos) -> Option<&str> {
        self.sign_texts.get(&pos).map(String::as_str)
    }

    /// Removes and returns sign/tombstone text at `pos`.
    #[inline]
    pub fn remove_sign_text(&mut self, pos: TilePos) -> Option<String> {
        self.sign_texts.remove(&pos)
    }

    /// Places `item_id` inside the Item Frame at `pos` (`0` clears the frame).
    pub fn place_item_frame(&mut self, pos: TilePos, item_id: u16) {
        if item_id == 0 {
            self.item_frames.remove(&pos);
        } else {
            self.item_frames.insert(pos, item_id);
        }
    }

    /// Returns the `ItemID` displayed in the Item Frame at `pos`, if any.
    #[inline]
    pub fn item_frame_item(&self, pos: TilePos) -> Option<u16> {
        self.item_frames.get(&pos).copied()
    }

    /// Removes and returns the `ItemID` from the Item Frame at `pos`.
    #[inline]
    pub fn take_item_frame_item(&mut self, pos: TilePos) -> Option<u16> {
        self.item_frames.remove(&pos)
    }

    /// Mounts weapon `item_id` onto the Weapon Rack at `pos` (`0` clears the rack).
    pub fn place_weapon_rack(&mut self, pos: TilePos, item_id: u16) {
        if item_id == 0 {
            self.weapon_racks.remove(&pos);
        } else {
            self.weapon_racks.insert(pos, item_id);
        }
    }

    /// Returns the weapon `ItemID` mounted on the Weapon Rack at `pos`, if any.
    #[inline]
    pub fn weapon_rack_item(&self, pos: TilePos) -> Option<u16> {
        self.weapon_racks.get(&pos).copied()
    }

    /// Removes and returns the weapon `ItemID` from the Weapon Rack at `pos`.
    #[inline]
    pub fn take_weapon_rack_item(&mut self, pos: TilePos) -> Option<u16> {
        self.weapon_racks.remove(&pos)
    }

    /// Sets all three armor slots `[head, body, legs]` on a Mannequin or Womannequin at `pos`.
    /// Clears the entry if all slots are `0`.
    pub fn set_mannequin_armor(&mut self, pos: TilePos, armor: [u16; 3]) {
        if armor == [0, 0, 0] {
            self.mannequins.remove(&pos);
        } else {
            self.mannequins.insert(pos, armor);
        }
    }

    /// Updates a single armor slot (`0=head, 1=body, 2=legs`) on a Mannequin at `pos`.
    /// Returns `false` if `slot >= 3`.
    pub fn set_mannequin_slot(&mut self, pos: TilePos, slot: usize, item_id: u16) -> bool {
        if slot >= 3 {
            return false;
        }
        let mut current = self.mannequins.get(&pos).copied().unwrap_or([0, 0, 0]);
        current[slot] = item_id;
        self.set_mannequin_armor(pos, current);
        true
    }

    /// Returns the `[head, body, legs]` armor `ItemID`s equipped on the Mannequin at `pos`.
    #[inline]
    pub fn mannequin_armor(&self, pos: TilePos) -> Option<[u16; 3]> {
        self.mannequins.get(&pos).copied()
    }

    /// Removes and returns the Mannequin armor array at `pos`.
    #[inline]
    pub fn remove_mannequin(&mut self, pos: TilePos) -> Option<[u16; 3]> {
        self.mannequins.remove(&pos)
    }

    /// Clears all tile entity metadata associated with `pos`.
    pub fn clear_tile(&mut self, pos: TilePos) {
        self.chest_names.remove(&pos);
        self.sign_texts.remove(&pos);
        self.item_frames.remove(&pos);
        self.weapon_racks.remove(&pos);
        self.mannequins.remove(&pos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_entity_store_manages_chests_signs_frames_racks_and_mannequins() {
        let mut store = TileEntityStore::new();

        // 1. Chest naming with 20-char cap and clear-on-empty
        let chest_pos = TilePos::new(10, 20);
        store.set_chest_name(chest_pos, "Super Long Treasure Vault Name 12345");
        assert_eq!(store.chest_name(chest_pos), Some("Super Long Treasure "));
        assert_eq!(store.chest_name(chest_pos).unwrap().chars().count(), 20);
        store.set_chest_name(chest_pos, "Ores & Bars");
        assert_eq!(store.chest_name(chest_pos), Some("Ores & Bars"));
        store.set_chest_name(chest_pos, "   ");
        assert_eq!(store.chest_name(chest_pos), None);

        // 2. Signs & Tombstones
        let sign_pos = TilePos::new(12, 20);
        store.set_sign_text(sign_pos, "Here lies Hero, slain by Green Slime.");
        assert_eq!(
            store.sign_text(sign_pos),
            Some("Here lies Hero, slain by Green Slime.")
        );
        assert_eq!(
            store.remove_sign_text(sign_pos).as_deref(),
            Some("Here lies Hero, slain by Green Slime.")
        );
        assert_eq!(store.sign_text(sign_pos), None);

        // 3. Item Frames
        let frame_pos = TilePos::new(15, 20);
        store.place_item_frame(frame_pos, 4956); // Zenith
        assert_eq!(store.item_frame_item(frame_pos), Some(4956));
        assert_eq!(store.take_item_frame_item(frame_pos), Some(4956));
        assert_eq!(store.item_frame_item(frame_pos), None);

        // 4. Weapon Racks
        let rack_pos = TilePos::new(18, 20);
        store.place_weapon_rack(rack_pos, 757); // Terra Blade
        assert_eq!(store.weapon_rack_item(rack_pos), Some(757));
        store.place_weapon_rack(rack_pos, 0);
        assert_eq!(store.weapon_rack_item(rack_pos), None);

        // 5. Mannequins / Womannequins
        let man_pos = TilePos::new(22, 20);
        store.set_mannequin_armor(man_pos, [2763, 2764, 2765]); // Solar Flare
        assert_eq!(store.mannequin_armor(man_pos), Some([2763, 2764, 2765]));
        assert!(store.set_mannequin_slot(man_pos, 0, 2757)); // Swap helmet
        assert_eq!(store.mannequin_armor(man_pos), Some([2757, 2764, 2765]));
        assert!(!store.set_mannequin_slot(man_pos, 3, 1));
        store.clear_tile(man_pos);
        assert_eq!(store.mannequin_armor(man_pos), None);
    }
}
