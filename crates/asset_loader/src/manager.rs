//! High-level Asset Manager for loading and caching Terraria XNB assets into a unified GPU atlas.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::atlas::{AtlasRect, TextureAtlas};
use crate::texture::RgbaTexture;
use crate::xnb::XnbReader;

pub struct AssetManager {
    pub content_dir: PathBuf,
    pub atlas: TextureAtlas,
    pub tile_to_atlas: HashMap<u16, String>,
    pub wall_to_atlas: HashMap<u16, String>,
    pub npc_to_atlas: HashMap<i16, String>,
    pub item_to_atlas: HashMap<u16, String>,
    pub proj_to_atlas: HashMap<u16, String>,
}

impl AssetManager {
    /// Discovers local Terraria Content directory or falls back to standard Windows paths.
    pub fn new(custom_content_dir: Option<PathBuf>) -> Self {
        let content_dir = custom_content_dir.unwrap_or_else(|| {
            let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
            let default_path =
                PathBuf::from(format!(r"{}\Desktop\Terraria\Content\Images", user_profile));
            if default_path.exists() {
                default_path
            } else {
                PathBuf::from("Content/Images")
            }
        });

        Self {
            content_dir,
            atlas: TextureAtlas::new(TextureAtlas::DEFAULT_SIZE),
            tile_to_atlas: HashMap::new(),
            wall_to_atlas: HashMap::new(),
            npc_to_atlas: HashMap::new(),
            item_to_atlas: HashMap::new(),
            proj_to_atlas: HashMap::new(),
        }
    }

    /// Loads core Terraria terrain tiles, vegetation, walls, and player sprites into the atlas.
    pub fn load_essential_assets(&mut self) -> Result<(), String> {
        let essential_tiles = [
            (0, "Tiles_0"),     // Dirt
            (1, "Tiles_1"),     // Stone
            (2, "Tiles_2"),     // Grass
            (3, "Tiles_3"),     // Plants / weeds
            (4, "Tiles_4"),     // Torches
            (5, "Tiles_5"),     // Trees
            (6, "Tiles_6"),     // Iron Ore
            (7, "Tiles_7"),     // Copper Ore
            (8, "Tiles_8"),     // Gold Ore
            (9, "Tiles_9"),     // Silver Ore
            (10, "Tiles_10"),   // Closed Door
            (11, "Tiles_11"),   // Open Door
            (12, "Tiles_12"),   // Heart Crystal
            (14, "Tiles_14"),   // Tables
            (15, "Tiles_15"),   // Chairs
            (16, "Tiles_16"),   // Anvils
            (18, "Tiles_18"),   // Work Benches
            (19, "Tiles_19"),   // Wood Platform
            (20, "Tiles_20"),   // Saplings
            (21, "Tiles_21"),   // Chest
            (23, "Tiles_23"),   // Corrupt Grass
            (25, "Tiles_25"),   // Ebonstone
            (28, "Tiles_28"),   // Pot
            (30, "Tiles_30"),   // Wood Block
            (40, "Tiles_40"),   // Mud
            (53, "Tiles_53"),   // Sand
            (60, "Tiles_60"),   // Jungle Grass
            (70, "Tiles_70"),   // Mushroom Grass
            (73, "Tiles_73"),   // Tall Plants
            (82, "Tiles_82"),   // Herbs (Immature)
            (83, "Tiles_83"),   // Herbs (Mature)
            (84, "Tiles_84"),   // Herbs (Blooming)
            (167, "Tiles_167"), // Cobweb / Ambient
            (185, "Tiles_185"), // Ambient Rocks
            (186, "Tiles_186"), // Ambient Large Piles
            (187, "Tiles_187"), // Foliage & Stalagmites
            (41, "Tiles_41"),   // Blue Dungeon Brick
            (43, "Tiles_43"),   // Green Dungeon Brick
            (44, "Tiles_44"),   // Pink Dungeon Brick
            (48, "Tiles_48"),   // Spikes
            (323, "Tiles_323"), // Palm Tree
            (596, "Tiles_596"), // Sakura Tree (VanityTreeSakura)
            (616, "Tiles_616"), // Yellow Willow Tree (VanityTreeYellowWillow)
            (634, "Tiles_634"), // Ash Tree
        ];

        for (tile_id, name) in essential_tiles {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if self.atlas.insert(name, &tex).is_ok() {
                    self.tile_to_atlas.insert(tile_id, name.to_string());
                }
            }
        }

        let essential_walls = [
            (1, "Wall_1"),   // Stone Wall
            (2, "Wall_2"),   // Dirt Wall
            (3, "Wall_3"),   // Ebonstone Wall
            (4, "Wall_4"),   // Wood Wall
            (16, "Wall_16"), // Obsidian Brick Wall
            (59, "Wall_59"), // Flower Wall
            (60, "Wall_60"), // Grass Wall
            (61, "Wall_61"), // Jungle Wall
            (62, "Wall_62"), // Flower Wall variant
            (63, "Wall_63"),
            (64, "Wall_64"),
            (65, "Wall_65"),
            (66, "Wall_66"),
            (67, "Wall_67"),
            (68, "Wall_68"),
            (7, "Wall_7"),   // Blue Dungeon Wall
            (8, "Wall_8"),   // Green Dungeon Wall
            (9, "Wall_9"),   // Pink Dungeon Wall
        ];

        for (wall_id, name) in essential_walls {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if self.atlas.insert(name, &tex).is_ok() {
                    self.wall_to_atlas.insert(wall_id, name.to_string());
                }
            }
        }

        // Tree tops & branches (Forest, Sakura, Yellow Willow, Palm)
        for name in &[
            "Tree_Tops_0",
            "Tree_Branches_0",
            "Tree_Tops_15",
            "Tree_Tops_29",
            "Tree_Branches_29",
            "Tree_Tops_30",
            "Tree_Branches_30",
        ] {
            if let Ok(tex) = self.load_xnb_texture(name) {
                let _ = self.atlas.insert(name, &tex);
            }
        }

        // Player composite layers (0 to 12) and default Hair 1
        for layer in 0..=12 {
            let name = format!("Player_0_{}", layer);
            if let Ok(tex) = self.load_xnb_texture(&name) {
                let _ = self.atlas.insert(&name, &tex);
            }
        }
        if let Ok(tex) = self.load_xnb_texture("Player_Hair_1") {
            let _ = self.atlas.insert("Player_Hair_1", &tex);
        }

        // Essential NPC sprites
        let essential_npcs = [
            (1, "NPC_1"),   // Slime
            (2, "NPC_2"),   // Demon Eye
            (3, "NPC_3"),   // Zombie
            (4, "NPC_4"),   // Eye of Cthulhu Boss
            (5, "NPC_5"),   // Servant of Cthulhu
            (21, "NPC_21"), // Skeleton
            (49, "NPC_49"), // Cave Bat
            (10, "NPC_10"), // Giant Worm Head
            (11, "NPC_11"), // Giant Worm Body
            (12, "NPC_12"), // Giant Worm Tail
            (22, "NPC_22"), // Guide
            (17, "NPC_17"), // Merchant
            (18, "NPC_18"), // Nurse
            (19, "NPC_19"), // Demolitionist
            (35, "NPC_35"), // Skeletron Head
            (36, "NPC_36"), // Skeletron Hand
            (37, "NPC_37"), // Old Man
            (38, "NPC_38"), // Clothier
            (68, "NPC_68"), // Dungeon Guardian
            (31, "NPC_31"), // Angry Bones
            (34, "NPC_34"), // Dark Caster
            (32, "NPC_32"), // Cursed Skull
        ];
        for (npc_id, name) in essential_npcs {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if self.atlas.insert(name, &tex).is_ok() {
                    self.npc_to_atlas.insert(npc_id, name.to_string());
                }
            }
        }

        // Essential Item sprites
        let essential_items = [
            (23, "Item_23"),     // Gel
            (71, "Item_71"),     // Copper Coin
            (72, "Item_72"),     // Silver Coin
            (216, "Item_216"),   // Shackle
            (3505, "Item_3505"), // Copper Pickaxe
            (3506, "Item_3506"), // Copper Axe
            (3507, "Item_3507"), // Copper Broadsword
            (24, "Item_24"),     // Wooden Sword
            (8, "Item_8"),       // Torch
            (94, "Item_94"),     // Wood Platform
            (36, "Item_36"),     // Work Bench
            (39, "Item_39"),     // Wooden Bow
            (40, "Item_40"),     // Wooden Arrow
            (42, "Item_42"),     // Shuriken
            (68, "Item_68"),     // Lens
            (25, "Item_25"),     // Wooden Door
            (34, "Item_34"),     // Wooden Chair
            (32, "Item_32"),     // Wooden Table
            (2, "Item_2"),       // Dirt Block
            (3, "Item_3"),       // Stone Block
            (9, "Item_9"),       // Wood
            (17, "Item_17"),     // Depth Meter
            (20, "Item_20"),     // Copper Bar
            (21, "Item_21"),     // Gold Bar
            (22, "Item_22"),     // Iron Bar
            (19, "Item_19"),     // Silver Bar
            (43, "Item_43"),     // Suspicious Looking Eye
            (53, "Item_53"),     // Cloud in a Bottle
            (54, "Item_54"),     // Hermes Boots
            (49, "Item_49"),     // Band of Regeneration
            (48, "Item_48"),     // Chest
            (87, "Item_87"),     // Piggy Bank
            (56, "Item_56"),     // Demonite Ore
            (59, "Item_59"),     // Corrupt Seeds
            (47, "Item_47"),     // Unholy Arrow
            (28, "Item_28"),     // Lesser Healing Potion
            (89, "Item_89"),     // Copper Helmet
            (80, "Item_80"),     // Copper Chainmail
            (76, "Item_76"),     // Copper Greaves
            (90, "Item_90"),     // Iron Helmet
            (81, "Item_81"),     // Iron Chainmail
            (77, "Item_77"),     // Iron Greaves
            (84, "Item_84"),     // Grappling Hook
            (85, "Item_85"),     // Chain
            (118, "Item_118"),   // Hook
            (154, "Item_154"),   // Bone
            (3515, "Item_3515"), // Silver Pickaxe
            (3521, "Item_3521"), // Gold Pickaxe
            (73, "Item_73"),     // Gold Coin
            (74, "Item_74"),     // Platinum Coin
            (88, "Item_88"),     // Mining Helmet
            (35, "Item_35"),     // Iron Anvil
            (1991, "Item_1991"), // Bug Net
            (110, "Item_110"),   // Lesser Mana Potion
            (166, "Item_166"),   // Bomb
            (167, "Item_167"),   // Dynamite
            (168, "Item_168"),   // Grenade
            (29, "Item_29"),     // Life Crystal
            (75, "Item_75"),     // Fallen Star
            (111, "Item_111"),   // Mana Crystal
            (220, "Item_220"),   // Mana Potion
            (127, "Item_127"),   // Space Gun
            (165, "Item_165"),   // Water Bolt
            (64, "Item_64"),     // Vilethorn
            (113, "Item_113"),   // Magic Missile
            (743, "Item_743"),   // Ruby Staff
            (744, "Item_744"),   // Diamond Staff
            (742, "Item_742"),   // Emerald Staff
            (123, "Item_123"),   // Meteor Helmet
            (124, "Item_124"),   // Meteor Suit
            (125, "Item_125"),   // Meteor Leggings
            (102, "Item_102"),   // Shadow Helmet
            (101, "Item_101"),   // Shadow Scalemail
            (100, "Item_100"),   // Shadow Greaves
            (151, "Item_151"),   // Necro Helmet
            (152, "Item_152"),   // Necro Breastplate
            (153, "Item_153"),   // Necro Greaves
        ];
        for (item_id, name) in essential_items {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if self.atlas.insert(name, &tex).is_ok() {
                    self.item_to_atlas.insert(item_id, name.to_string());
                }
            }
        }

        // Essential Projectile sprites (1: Arrow, 3: Shuriken, 13: Hook)
        let essential_projectiles = [
            (1, "Projectile_1"),   // Wooden Arrow
            (3, "Projectile_3"),   // Shuriken
            (13, "Projectile_13"), // Grappling Hook
            (20, "Projectile_20"),   // Laser (Space Gun)
            (27, "Projectile_27"),   // Water Bolt
            (7, "Projectile_7"),     // Vilethorn Base
            (8, "Projectile_8"),     // Vilethorn Tip
            (16, "Projectile_16"),   // Magic Missile
            (123, "Projectile_123"), // Ruby Bolt
            (124, "Projectile_124"), // Diamond Bolt
            (122, "Projectile_122"), // Emerald Bolt
        ];
        for (proj_id, name) in essential_projectiles {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if self.atlas.insert(name, &tex).is_ok() {
                    self.proj_to_atlas.insert(proj_id, name.to_string());
                }
            }
        }

        // Dedicated Chain sprite for grappling hook links
        if let Ok(tex) = self.load_xnb_texture("Chain") {
            let _ = self.atlas.insert("Chain", &tex);
        }

        // Mana Star & Life Heart UI sprites
        for ui_name in &["Mana", "Heart", "Heart2", "Arm_Bone"] {
            if let Ok(tex) = self.load_xnb_texture(ui_name) {
                let _ = self.atlas.insert(ui_name, &tex);
            }
        }

        // Armor Head & Legs sprites for equipped armor visuals
        for armor_name in &[
            "Armor_Head_1",
            "Armor_Head_2",
            "Armor_Head_3",
            "Armor_Head_4",
            "Armor_Head_5",
            "Armor_Head_7",
            "Armor_Head_10",
            "Armor_Legs_1",
            "Armor_Legs_2",
            "Armor_Legs_3",
            "Armor_Legs_4",
            "Armor_Legs_5",
            "Armor_Legs_7",
            "Armor_Legs_10",
        ] {
            if let Ok(tex) = self.load_xnb_texture(armor_name) {
                let _ = self.atlas.insert(armor_name, &tex);
            }
        }

        // Also preload common ore & material items (1..=50) so no item renders as a white square
        for id in [1u16, 11, 12, 13, 14, 15, 16, 18, 26, 27, 30, 31, 33, 37, 38, 41, 44, 45, 46, 50] {
            self.load_item_if_exists(id);
        }

        Ok(())
    }

    /// Dynamically loads a tile asset if it exists and is not yet in the atlas.
    pub fn load_tile_if_exists(&mut self, tile_id: u16) -> bool {
        if self.tile_to_atlas.contains_key(&tile_id) {
            return true;
        }
        let name = format!("Tiles_{}", tile_id);
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.tile_to_atlas.insert(tile_id, name);
                return true;
            }
        }
        false
    }

    /// Dynamically loads a wall asset if it exists and is not yet in the atlas.
    pub fn load_wall_if_exists(&mut self, wall_id: u16) -> bool {
        if self.wall_to_atlas.contains_key(&wall_id) {
            return true;
        }
        let name = format!("Wall_{}", wall_id);
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.wall_to_atlas.insert(wall_id, name);
                return true;
            }
        }
        false
    }

    /// Reads and decompresses an XNB asset by base name from `self.content_dir`.
    pub fn load_xnb_texture(&self, name: &str) -> Result<RgbaTexture, String> {
        let file_name = if name.ends_with(".xnb") {
            name.to_string()
        } else {
            format!("{}.xnb", name)
        };

        let file_path = self.content_dir.join(&file_name);
        if !file_path.exists() {
            return Err(format!("XNB file does not exist: {:?}", file_path));
        }

        let bytes = std::fs::read(&file_path)
            .map_err(|e| format!("Failed to read {:?}: {:?}", file_path, e))?;

        XnbReader::read_texture(&bytes)
            .map_err(|e| format!("Failed to parse {:?}: {:?}", file_path, e))
    }

    pub fn get_tile_atlas_rect(&self, tile_id: u16) -> Option<&AtlasRect> {
        self.tile_to_atlas
            .get(&tile_id)
            .and_then(|name| self.atlas.get(name))
    }

    pub fn get_wall_atlas_rect(&self, wall_id: u16) -> Option<&AtlasRect> {
        self.wall_to_atlas
            .get(&wall_id)
            .and_then(|name| self.atlas.get(name))
    }

    pub fn get_npc_atlas_rect(&self, npc_id: i16) -> Option<&AtlasRect> {
        self.npc_to_atlas
            .get(&npc_id)
            .and_then(|name| self.atlas.get(name))
    }

    pub fn get_item_atlas_rect(&self, item_id: u16) -> Option<&AtlasRect> {
        self.item_to_atlas
            .get(&item_id)
            .and_then(|name| self.atlas.get(name))
    }

    pub fn get_projectile_atlas_rect(&self, proj_id: u16) -> Option<&AtlasRect> {
        self.proj_to_atlas
            .get(&proj_id)
            .and_then(|name| self.atlas.get(name))
    }

    /// Dynamically loads a projectile asset if it exists and is not yet in the atlas.
    pub fn load_projectile_if_exists(&mut self, proj_id: u16) -> bool {
        if self.proj_to_atlas.contains_key(&proj_id) {
            return true;
        }
        let name = format!("Projectile_{}", proj_id);
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.proj_to_atlas.insert(proj_id, name);
                return true;
            }
        }
        false
    }

    /// Dynamically loads an NPC asset if it exists and is not yet in the atlas.
    pub fn load_npc_if_exists(&mut self, npc_id: i16) -> bool {
        if self.npc_to_atlas.contains_key(&npc_id) {
            return true;
        }
        let name = format!("NPC_{}", npc_id);
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.npc_to_atlas.insert(npc_id, name);
                return true;
            }
        }
        false
    }

    /// Dynamically loads an item asset if it exists and is not yet in the atlas.
    pub fn load_item_if_exists(&mut self, item_id: u16) -> bool {
        if self.item_to_atlas.contains_key(&item_id) {
            return true;
        }
        let name = format!("Item_{}", item_id);
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.item_to_atlas.insert(item_id, name);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_essential_assets_and_atlas() {
        let mut manager = AssetManager::new(None);
        let res = manager.load_essential_assets();
        assert!(res.is_ok(), "Failed to load essential assets: {:?}", res);

        // Verify dirt, stone, grass, tree, wall are loaded into the atlas
        let dirt = manager.get_tile_atlas_rect(0);
        assert!(dirt.is_some(), "Dirt (Tile 0) missing from atlas");
        let stone = manager.get_tile_atlas_rect(1);
        assert!(stone.is_some(), "Stone (Tile 1) missing from atlas");
        let grass = manager.get_tile_atlas_rect(2);
        assert!(grass.is_some(), "Grass (Tile 2) missing from atlas");
        let tree = manager.get_tile_atlas_rect(5);
        assert!(tree.is_some(), "Tree (Tile 5) missing from atlas");
        let wall = manager.get_wall_atlas_rect(1);
        assert!(wall.is_some(), "Stone wall (Wall 1) missing from atlas");

        // Verify NPCs (Slime, Demon Eye, Zombie)
        assert!(
            manager.get_npc_atlas_rect(1).is_some(),
            "Slime (NPC 1) missing from atlas"
        );
        assert!(
            manager.get_npc_atlas_rect(2).is_some(),
            "Demon Eye (NPC 2) missing from atlas"
        );
        assert!(
            manager.get_npc_atlas_rect(3).is_some(),
            "Zombie (NPC 3) missing from atlas"
        );
        assert!(
            manager.get_npc_atlas_rect(4).is_some(),
            "Eye of Cthulhu (NPC 4) missing from atlas"
        );
        assert!(
            manager.get_npc_atlas_rect(5).is_some(),
            "Servant of Cthulhu (NPC 5) missing from atlas"
        );

        // Verify Projectiles (Arrow, Shuriken)
        let arrow_rect = manager.get_projectile_atlas_rect(1).unwrap();
        let shuriken_rect = manager.get_projectile_atlas_rect(3).unwrap();
        let eye_rect = manager.get_npc_atlas_rect(2).unwrap();
        println!("Arrow size: {}x{}", arrow_rect.width, arrow_rect.height);
        println!("Shuriken size: {}x{}", shuriken_rect.width, shuriken_rect.height);
        println!("Demon Eye size: {}x{}", eye_rect.width, eye_rect.height);

        // Verify Items (Gel, Copper Sword)
        assert!(
            manager.get_item_atlas_rect(23).is_some(),
            "Gel (Item 23) missing from atlas"
        );
        assert!(
            manager.get_item_atlas_rect(3507).is_some(),
            "Copper Sword (Item 3507) missing from atlas"
        );
        assert!(
            manager.get_item_atlas_rect(127).is_some(),
            "Space Gun (Item 127) missing from atlas"
        );
        assert!(
            manager.get_item_atlas_rect(165).is_some(),
            "Water Bolt (Item 165) missing from atlas"
        );
        assert!(
            manager.get_npc_atlas_rect(35).is_some(),
            "Skeletron Head (NPC 35) missing from atlas"
        );
        assert!(
            manager.get_tile_atlas_rect(41).is_some(),
            "Blue Dungeon Brick (Tile 41) missing from atlas"
        );
        assert!(
            manager.atlas.get("Mana").is_some(),
            "Mana Star UI texture missing from atlas"
        );

        let dirt_rect = dirt.unwrap();
        println!(
            "Dirt Atlas Rect: [u0: {:.4}, v0: {:.4}, u1: {:.4}, v1: {:.4}], size: {}x{}",
            dirt_rect.u0,
            dirt_rect.v0,
            dirt_rect.u1,
            dirt_rect.v1,
            dirt_rect.width,
            dirt_rect.height
        );
        assert_eq!(dirt_rect.width, 288);
        assert_eq!(dirt_rect.height, 270);
    }
}
