//! High-level Asset Manager for loading and caching Terraria XNB assets into a unified GPU atlas.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::atlas::{AtlasRect, TextureAtlas};
use crate::texture::RgbaTexture;
use crate::xnb::XnbReader;

pub struct AssetManager {
    pub menu_font: Option<crate::font::NativeFont>,
    pub content_dir: PathBuf,
    standalone: bool,
    pub atlas: TextureAtlas,
    pub tile_to_atlas: HashMap<u16, String>,
    pub wall_to_atlas: HashMap<u16, String>,
    pub npc_to_atlas: HashMap<i16, String>,
    pub item_to_atlas: HashMap<u16, String>,
    pub proj_to_atlas: HashMap<u16, String>,
    pub buff_to_atlas: HashMap<u16, String>,
    pub background_to_atlas: HashMap<u16, String>,
    missing_assets: HashSet<String>,
    atlas_dirty: bool,
}

impl AssetManager {
    /// Discovers local Terraria Content directory or falls back to standard Windows/Steam paths.
    pub fn new(custom_content_dir: Option<PathBuf>) -> Self {
        let content_dir = custom_content_dir.unwrap_or_else(|| {
            let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
            let desktop_path = (!user_profile.is_empty()).then(|| {
                PathBuf::from(format!(r"{}\Desktop\Terraria\Content\Images", user_profile))
            });
            let steam_paths = [
                PathBuf::from(
                    r"C:\Program Files (x86)\Steam\steamapps\common\Terraria\Content\Images",
                ),
                PathBuf::from(r"C:\Program Files\Steam\steamapps\common\Terraria\Content\Images"),
            ];
            desktop_path
                .into_iter()
                .chain(steam_paths)
                .find(|path| path.exists())
                .unwrap_or_else(|| PathBuf::from("Content/Images"))
        });

        Self {
            menu_font: None,
            content_dir,
            standalone: false,
            atlas: TextureAtlas::new(TextureAtlas::DEFAULT_SIZE),
            tile_to_atlas: HashMap::new(),
            wall_to_atlas: HashMap::new(),
            npc_to_atlas: HashMap::new(),
            item_to_atlas: HashMap::new(),
            proj_to_atlas: HashMap::new(),
            buff_to_atlas: HashMap::new(),
            background_to_atlas: HashMap::new(),
            missing_assets: HashSet::new(),
            atlas_dirty: false,
        }
    }

    /// Creates a completely standalone `AssetManager` populated with original Horizon-T
    /// procedural pixel-art assets without accessing any external Terraria directory or filesystem.
    pub fn new_standalone() -> Self {
        let mut manager = Self {
            menu_font: None,
            content_dir: PathBuf::new(),
            standalone: true,
            atlas: TextureAtlas::new(TextureAtlas::DEFAULT_SIZE),
            tile_to_atlas: HashMap::new(),
            wall_to_atlas: HashMap::new(),
            npc_to_atlas: HashMap::new(),
            item_to_atlas: HashMap::new(),
            proj_to_atlas: HashMap::new(),
            buff_to_atlas: HashMap::new(),
            background_to_atlas: HashMap::new(),
            missing_assets: HashSet::new(),
            atlas_dirty: false,
        };
        manager.load_standalone_original_assets();
        manager
    }

    /// Returns `true` when this manager operates in strict standalone original-art mode
    /// and never probes external or CWD XNB files on disk.
    pub fn is_standalone(&self) -> bool {
        self.standalone
    }

    /// Returns `true` when at least one texture has been lazily added to `self.atlas` since the
    /// last [`Self::take_atlas_dirty`] call.
    pub fn is_atlas_dirty(&self) -> bool {
        self.atlas_dirty
    }

    /// Consumes and returns the dirty flag indicating whether `self.atlas` needs re-upload to GPU.
    pub fn take_atlas_dirty(&mut self) -> bool {
        std::mem::replace(&mut self.atlas_dirty, false)
    }

    /// Returns the number of asset stems negatively cached as missing on disk.
    pub fn missing_asset_count(&self) -> usize {
        self.missing_assets.len()
    }

    /// Returns `true` if `relative_stem` was previously probed on disk and negatively cached.
    pub fn is_asset_marked_missing(&self, relative_stem: &str) -> bool {
        let stem = relative_stem.strip_suffix(".xnb").unwrap_or(relative_stem);
        self.missing_assets.contains(stem)
    }

    /// Inserts a texture into the atlas, automatically repacking once if incremental
    /// packing hits fragmentation. Returns `false` only if the atlas is genuinely full.
    fn insert_or_repack(&mut self, name: &str, tex: RgbaTexture) -> bool {
        if self.atlas.insert(name, &tex).is_ok() {
            return true;
        }
        self.atlas
            .repack_with(vec![(name.to_string(), tex)])
            .is_ok()
    }

    /// Generates original Horizon-T procedural RGBA pixel-art textures directly into `self.atlas`
    /// and registers biome & Hardmode tiles, walls, sky/parallax layers, celestial bodies, emblem
    /// logo, HUD frames/icons, tools/items, player layers, NPCs/bosses, and projectiles with zero
    /// filesystem access.
    pub fn load_standalone_original_assets(&mut self) {
        use standalone_art::{
            generate_ancient_manipulator_sheet, generate_anvil_sheet, generate_brain_of_cthulhu,
            generate_chair_sheet, generate_chest_sheet, generate_closed_door_sheet, generate_cloud,
            generate_dart_trap_sheet, generate_deerclops, generate_demon_altar_sheet,
            generate_demon_eye_npc, generate_destroyer, generate_duke_fishron,
            generate_eater_segment, generate_empress_of_light, generate_eye_of_cthulhu,
            generate_furnace_sheet, generate_golem, generate_heart, generate_horizon_logo,
            generate_inventory_slot, generate_item_icon, generate_king_slime,
            generate_lihzahrd_altar_sheet, generate_lunar_pillar, generate_lunatic_cultist,
            generate_mana_star, generate_mech_eye_boss, generate_minimap_frame, generate_moon,
            generate_moon_lord, generate_mountain_layer, generate_mythril_anvil_sheet,
            generate_open_door_sheet, generate_plantera, generate_plantera_bulb_sheet,
            generate_platform_sheet, generate_player_arm_sheet, generate_player_vertical_sheet,
            generate_pressure_plate_sheet, generate_projectile_sprite, generate_pump_tile_sheet,
            generate_queen_bee, generate_shadow_orb_sheet, generate_skeletron_hand,
            generate_skeletron_head, generate_sky_gradient, generate_slime_npc,
            generate_solid_tile_sheet, generate_sun, generate_switch_sheet, generate_table_sheet,
            generate_teleporter_sheet, generate_timer_sheet, generate_torch_sheet,
            generate_town_npc, generate_tree_branches, generate_tree_tops,
            generate_tree_trunk_sheet, generate_voodoo_demon, generate_wall_of_flesh,
            generate_wall_sheet, generate_workbench_sheet, generate_zombie_npc, EaterSegment,
            ItemKind, PlayerArmLayer, PlayerVerticalLayer, ProjectileKind, RidgeLayer, TilePattern,
            TileStyle, TownNpcStyle, WallKind,
        };

        self.standalone = true;

        // 1. Solid framed terrain tile sheets (288x270, 18px-stride matching `tile_framing.rs`)
        let solid_tiles: &[(u16, TileStyle)] = &[
            (
                0, // Dirt
                TileStyle {
                    base: [134, 92, 58],
                    accent: [108, 72, 44],
                    edge: [86, 56, 34],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 101,
                },
            ),
            (
                1, // Stone
                TileStyle {
                    base: [122, 128, 138],
                    accent: [98, 104, 114],
                    edge: [72, 78, 88],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 202,
                },
            ),
            (
                2, // Forest Grass
                TileStyle {
                    base: [130, 88, 56],
                    accent: [104, 68, 42],
                    edge: [52, 120, 56],
                    top_cap: Some([62, 168, 72]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 303,
                },
            ),
            (
                6, // Iron Ore
                TileStyle {
                    base: [118, 122, 130],
                    accent: [92, 96, 106],
                    edge: [70, 74, 84],
                    top_cap: None,
                    ore_speck: Some([188, 164, 142]),
                    pattern: TilePattern::Natural,
                    seed: 606,
                },
            ),
            (
                7, // Copper Ore
                TileStyle {
                    base: [116, 120, 128],
                    accent: [90, 94, 104],
                    edge: [68, 72, 82],
                    top_cap: None,
                    ore_speck: Some([216, 124, 66]),
                    pattern: TilePattern::Natural,
                    seed: 707,
                },
            ),
            (
                8, // Gold Ore
                TileStyle {
                    base: [116, 120, 130],
                    accent: [90, 94, 104],
                    edge: [68, 72, 82],
                    top_cap: None,
                    ore_speck: Some([240, 202, 68]),
                    pattern: TilePattern::Natural,
                    seed: 808,
                },
            ),
            (
                9, // Silver Ore
                TileStyle {
                    base: [118, 124, 134],
                    accent: [94, 100, 110],
                    edge: [72, 78, 88],
                    top_cap: None,
                    ore_speck: Some([216, 226, 238]),
                    pattern: TilePattern::Natural,
                    seed: 909,
                },
            ),
            (
                22, // Demonite Ore
                TileStyle {
                    base: [64, 58, 92],
                    accent: [48, 42, 74],
                    edge: [34, 28, 56],
                    top_cap: None,
                    ore_speck: Some([158, 116, 246]),
                    pattern: TilePattern::Natural,
                    seed: 2222,
                },
            ),
            (
                23, // Corrupt Grass
                TileStyle {
                    base: [108, 82, 78],
                    accent: [86, 64, 66],
                    edge: [82, 56, 124],
                    top_cap: Some([126, 86, 178]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 2323,
                },
            ),
            (
                25, // Ebonstone
                TileStyle {
                    base: [86, 78, 108],
                    accent: [64, 56, 88],
                    edge: [46, 40, 68],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 2525,
                },
            ),
            (
                30, // Wood Block
                TileStyle {
                    base: [164, 114, 68],
                    accent: [132, 88, 48],
                    edge: [94, 60, 32],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Planks,
                    seed: 3030,
                },
            ),
            (
                41, // Blue Dungeon Brick
                TileStyle {
                    base: [68, 84, 118],
                    accent: [52, 66, 98],
                    edge: [36, 46, 72],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Bricks,
                    seed: 4141,
                },
            ),
            (
                43, // Green Dungeon Brick
                TileStyle {
                    base: [62, 104, 86],
                    accent: [46, 82, 66],
                    edge: [32, 58, 46],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Bricks,
                    seed: 4343,
                },
            ),
            (
                44, // Pink Dungeon Brick
                TileStyle {
                    base: [128, 72, 108],
                    accent: [102, 54, 84],
                    edge: [72, 36, 60],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Bricks,
                    seed: 4444,
                },
            ),
            (
                53, // Sand
                TileStyle {
                    base: [222, 198, 132],
                    accent: [198, 172, 106],
                    edge: [164, 138, 82],
                    top_cap: Some([238, 218, 156]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 5353,
                },
            ),
            (
                57, // Ash
                TileStyle {
                    base: [76, 68, 74],
                    accent: [56, 50, 56],
                    edge: [40, 34, 40],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 5757,
                },
            ),
            (
                58, // Hellstone
                TileStyle {
                    base: [78, 46, 48],
                    accent: [56, 30, 34],
                    edge: [42, 22, 24],
                    top_cap: None,
                    ore_speck: Some([252, 128, 36]),
                    pattern: TilePattern::Natural,
                    seed: 5858,
                },
            ),
            (
                59, // Mud
                TileStyle {
                    base: [94, 70, 62],
                    accent: [74, 54, 48],
                    edge: [54, 38, 34],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 5959,
                },
            ),
            (
                60, // Jungle Grass
                TileStyle {
                    base: [94, 70, 62],
                    accent: [74, 54, 48],
                    edge: [58, 128, 38],
                    top_cap: Some([112, 206, 54]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 6060,
                },
            ),
            (
                75, // Obsidian Brick
                TileStyle {
                    base: [58, 52, 86],
                    accent: [42, 36, 68],
                    edge: [26, 22, 46],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Bricks,
                    seed: 7575,
                },
            ),
            (
                107, // Cobalt Ore
                TileStyle {
                    base: [96, 108, 128],
                    accent: [74, 86, 106],
                    edge: [48, 66, 98],
                    top_cap: None,
                    ore_speck: Some([56, 146, 248]),
                    pattern: TilePattern::Crystalline,
                    seed: 1070,
                },
            ),
            (
                108, // Mythril Ore
                TileStyle {
                    base: [90, 114, 116],
                    accent: [68, 92, 94],
                    edge: [46, 72, 74],
                    top_cap: None,
                    ore_speck: Some([72, 222, 186]),
                    pattern: TilePattern::Crystalline,
                    seed: 1080,
                },
            ),
            (
                109, // Hallowed Grass
                TileStyle {
                    base: [132, 100, 74],
                    accent: [108, 78, 58],
                    edge: [44, 148, 178],
                    top_cap: Some([78, 214, 236]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 1090,
                },
            ),
            (
                111, // Adamantite Ore
                TileStyle {
                    base: [108, 88, 96],
                    accent: [84, 66, 74],
                    edge: [64, 44, 52],
                    top_cap: None,
                    ore_speck: Some([232, 46, 86]),
                    pattern: TilePattern::Crystalline,
                    seed: 1110,
                },
            ),
            (
                117, // Pearlstone
                TileStyle {
                    base: [194, 184, 212],
                    accent: [168, 156, 188],
                    edge: [134, 120, 156],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Crystalline,
                    seed: 1170,
                },
            ),
            (
                147, // Snow
                TileStyle {
                    base: [226, 238, 248],
                    accent: [198, 216, 234],
                    edge: [158, 184, 212],
                    top_cap: Some([246, 250, 255]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 1470,
                },
            ),
            (
                161, // Ice
                TileStyle {
                    base: [148, 204, 238],
                    accent: [114, 178, 222],
                    edge: [82, 146, 198],
                    top_cap: Some([194, 234, 255]),
                    ore_speck: None,
                    pattern: TilePattern::Crystalline,
                    seed: 1610,
                },
            ),
            (
                199, // Crimson Grass
                TileStyle {
                    base: [122, 76, 62],
                    accent: [96, 58, 48],
                    edge: [138, 34, 42],
                    top_cap: Some([206, 54, 62]),
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 1990,
                },
            ),
            (
                203, // Crimstone
                TileStyle {
                    base: [124, 58, 64],
                    accent: [96, 42, 48],
                    edge: [72, 28, 34],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Natural,
                    seed: 2030,
                },
            ),
            (
                204, // Crimtane Ore
                TileStyle {
                    base: [96, 44, 52],
                    accent: [72, 30, 38],
                    edge: [52, 20, 26],
                    top_cap: None,
                    ore_speck: Some([242, 54, 72]),
                    pattern: TilePattern::Natural,
                    seed: 2040,
                },
            ),
            (
                226, // Lihzahrd Brick
                TileStyle {
                    base: [136, 78, 34],
                    accent: [108, 58, 24],
                    edge: [72, 36, 14],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Bricks,
                    seed: 2260,
                },
            ),
            (
                384, // Hive
                TileStyle {
                    base: [212, 148, 46],
                    accent: [176, 114, 28],
                    edge: [126, 76, 18],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Honeycomb,
                    seed: 3840,
                },
            ),
            (
                398, // Hardened Sand
                TileStyle {
                    base: [204, 152, 92],
                    accent: [178, 126, 72],
                    edge: [142, 96, 50],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Stratified,
                    seed: 3980,
                },
            ),
            (
                400, // Sandstone
                TileStyle {
                    base: [178, 108, 62],
                    accent: [148, 84, 46],
                    edge: [112, 60, 30],
                    top_cap: None,
                    ore_speck: None,
                    pattern: TilePattern::Stratified,
                    seed: 4000,
                },
            ),
        ];

        for &(tile_id, style) in solid_tiles {
            let name = format!("Tiles_{tile_id}");
            let tex = generate_solid_tile_sheet(style);
            if self.insert_or_repack(&name, tex) {
                self.tile_to_atlas.insert(tile_id, name);
            }
        }

        // 2. Frame-important tiles: torch, trees, doors, furniture, stations, wiring, altars, bulbs
        let special_tiles: [(u16, RgbaTexture); 24] = [
            (4, generate_torch_sheet()),
            (5, generate_tree_trunk_sheet()),
            (10, generate_closed_door_sheet()),
            (11, generate_open_door_sheet()),
            (14, generate_table_sheet()),
            (15, generate_chair_sheet()),
            (16, generate_anvil_sheet()),
            (17, generate_furnace_sheet()),
            (18, generate_workbench_sheet()),
            (19, generate_platform_sheet()),
            (21, generate_chest_sheet()),
            (26, generate_demon_altar_sheet()),
            (31, generate_shadow_orb_sheet()),
            (134, generate_mythril_anvil_sheet()),
            (135, generate_pressure_plate_sheet()),
            (136, generate_switch_sheet()),
            (137, generate_dart_trap_sheet()),
            (142, generate_pump_tile_sheet(true)),
            (143, generate_pump_tile_sheet(false)),
            (144, generate_timer_sheet()),
            (235, generate_teleporter_sheet()),
            (237, generate_lihzahrd_altar_sheet()),
            (238, generate_plantera_bulb_sheet()),
            (412, generate_ancient_manipulator_sheet()),
        ];
        for (tile_id, tex) in special_tiles {
            let name = format!("Tiles_{tile_id}");
            if self.insert_or_repack(&name, tex) {
                self.tile_to_atlas.insert(tile_id, name);
            }
        }

        let _ = self.insert_or_repack("Tree_Tops_0", generate_tree_tops());
        let _ = self.insert_or_repack("Tree_Branches_0", generate_tree_branches());

        // 3. Background walls (468x180, matching renderer's 36x36 interior cell sampling)
        let walls: [(u16, WallKind); 8] = [
            (1, WallKind::Stone),
            (2, WallKind::Dirt),
            (4, WallKind::Wood),
            (7, WallKind::DungeonBlue),
            (8, WallKind::DungeonGreen),
            (9, WallKind::DungeonPink),
            (14, WallKind::Obsidian),
            (87, WallKind::Lihzahrd),
        ];
        for (wall_id, kind) in walls {
            let name = format!("Wall_{wall_id}");
            let tex = generate_wall_sheet(kind);
            if self.insert_or_repack(&name, tex) {
                self.wall_to_atlas.insert(wall_id, name);
            }
        }

        // 4. Sky, layered Horizon-T mountain & forest silhouettes (transparent sky), clouds, sun, moon, logo
        if self.insert_or_repack("Background_0", generate_sky_gradient()) {
            self.background_to_atlas
                .insert(0, "Background_0".to_string());
        }
        if self.insert_or_repack(
            "Background_7",
            generate_mountain_layer(RidgeLayer {
                width: 512,
                height: 256,
                base_ratio: 0.42,
                amp_ratio: 0.28,
                top_rgb: [94, 120, 158],
                bottom_rgb: [64, 88, 126],
                snow_caps: true,
                trees: false,
                seed: 7,
            }),
        ) {
            self.background_to_atlas
                .insert(7, "Background_7".to_string());
        }
        if self.insert_or_repack(
            "Background_329",
            generate_mountain_layer(RidgeLayer {
                width: 512,
                height: 220,
                base_ratio: 0.46,
                amp_ratio: 0.22,
                top_rgb: [56, 108, 118],
                bottom_rgb: [36, 78, 92],
                snow_caps: false,
                trees: true,
                seed: 329,
            }),
        ) {
            self.background_to_atlas
                .insert(329, "Background_329".to_string());
        }
        if self.insert_or_repack(
            "Background_328",
            generate_mountain_layer(RidgeLayer {
                width: 512,
                height: 200,
                base_ratio: 0.44,
                amp_ratio: 0.16,
                top_rgb: [46, 118, 72],
                bottom_rgb: [28, 76, 48],
                snow_caps: false,
                trees: true,
                seed: 328,
            }),
        ) {
            self.background_to_atlas
                .insert(328, "Background_328".to_string());
        }

        let _ = self.insert_or_repack("Cloud_0", generate_cloud(160, 56, 10));
        let _ = self.insert_or_repack("Cloud_1", generate_cloud(196, 64, 21));
        let _ = self.insert_or_repack("Cloud_2", generate_cloud(128, 48, 32));
        let _ = self.insert_or_repack("Sun", generate_sun());
        let _ = self.insert_or_repack("Moon_0", generate_moon());
        let _ = self.insert_or_repack("Logo", generate_horizon_logo());

        // 5. HUD slot frames, minimap frame, life hearts, mana star, and progression items
        let _ = self.insert_or_repack(
            "Inventory_Back",
            generate_inventory_slot([48, 64, 102], [116, 146, 198]),
        );
        let _ = self.insert_or_repack(
            "Inventory_Back9",
            generate_inventory_slot([78, 66, 44], [214, 178, 96]),
        );
        let _ = self.insert_or_repack(
            "Inventory_Back14",
            generate_inventory_slot([88, 74, 38], [248, 214, 92]),
        );
        let _ = self.insert_or_repack("UI/Minimap/Golden/MinimapFrame", generate_minimap_frame());
        let _ = self.insert_or_repack("Heart", generate_heart(false));
        let _ = self.insert_or_repack("Heart2", generate_heart(true));
        let _ = self.insert_or_repack("Mana", generate_mana_star());

        let catalog_items: [(u16, ItemKind); 50] = [
            // Starter tools & combat
            (3506, ItemKind::Axe),
            (3507, ItemKind::Sword),
            (3508, ItemKind::Broadsword),
            (3509, ItemKind::Pickaxe),
            (39, ItemKind::Bow),
            (40, ItemKind::Arrow),
            (8, ItemKind::Torch),
            (367, ItemKind::Pwnhammer),
            // Potions
            (
                28,
                ItemKind::Potion {
                    liquid: [196, 38, 52],
                    hi: [255, 148, 156],
                    ornate: false,
                },
            ),
            (
                188,
                ItemKind::Potion {
                    liquid: [224, 30, 44],
                    hi: [255, 168, 172],
                    ornate: false,
                },
            ),
            (
                110,
                ItemKind::Potion {
                    liquid: [44, 106, 232],
                    hi: [152, 212, 255],
                    ornate: false,
                },
            ),
            (
                499,
                ItemKind::Potion {
                    liquid: [228, 24, 72],
                    hi: [255, 224, 128],
                    ornate: true,
                },
            ),
            // Coins
            (
                71,
                ItemKind::Coin {
                    base: [204, 118, 66],
                    hi: [248, 176, 118],
                    dk: [128, 64, 30],
                },
            ),
            (
                72,
                ItemKind::Coin {
                    base: [188, 198, 210],
                    hi: [242, 248, 255],
                    dk: [108, 118, 132],
                },
            ),
            (
                73,
                ItemKind::Coin {
                    base: [236, 192, 54],
                    hi: [255, 242, 152],
                    dk: [148, 104, 18],
                },
            ),
            (
                74,
                ItemKind::Coin {
                    base: [212, 224, 236],
                    hi: [255, 255, 255],
                    dk: [122, 144, 166],
                },
            ),
            // Wiring & mechanics
            (509, ItemKind::Wrench([218, 54, 54])),
            (850, ItemKind::Wrench([56, 118, 226])),
            (851, ItemKind::Wrench([58, 184, 78])),
            (3612, ItemKind::Wrench([238, 198, 52])),
            (510, ItemKind::WireCutter),
            (530, ItemKind::Wire),
            (849, ItemKind::Actuator),
            (
                581,
                ItemKind::Pump {
                    accent: [64, 168, 240],
                    up: false,
                },
            ),
            (
                582,
                ItemKind::Pump {
                    accent: [242, 156, 48],
                    up: true,
                },
            ),
            // Fishing rods
            (
                2289,
                ItemKind::FishingRod {
                    rod: [152, 104, 60],
                    accent: [216, 196, 152],
                },
            ),
            (
                2291,
                ItemKind::FishingRod {
                    rod: [158, 168, 182],
                    accent: [224, 232, 242],
                },
            ),
            (
                2292,
                ItemKind::FishingRod {
                    rod: [122, 82, 196],
                    accent: [188, 142, 255],
                },
            ),
            (
                2293,
                ItemKind::FishingRod {
                    rod: [236, 192, 56],
                    accent: [255, 244, 162],
                },
            ),
            (
                2294,
                ItemKind::FishingRod {
                    rod: [204, 54, 54],
                    accent: [226, 232, 238],
                },
            ),
            (
                2295,
                ItemKind::FishingRod {
                    rod: [64, 156, 152],
                    accent: [226, 198, 118],
                },
            ),
            (
                2296,
                ItemKind::FishingRod {
                    rod: [68, 182, 92],
                    accent: [186, 244, 168],
                },
            ),
            (
                2421,
                ItemKind::FishingRod {
                    rod: [192, 46, 58],
                    accent: [248, 128, 134],
                },
            ),
            (
                2422,
                ItemKind::FishingRod {
                    rod: [228, 92, 32],
                    accent: [255, 212, 82],
                },
            ),
            // Fishing crates
            (
                2334,
                ItemKind::Crate {
                    body: [156, 108, 62],
                    trim: [96, 62, 32],
                    hi: [194, 142, 88],
                },
            ),
            (
                2335,
                ItemKind::Crate {
                    body: [132, 142, 154],
                    trim: [76, 84, 96],
                    hi: [188, 198, 212],
                },
            ),
            (
                2336,
                ItemKind::Crate {
                    body: [218, 174, 56],
                    trim: [138, 96, 22],
                    hi: [255, 234, 136],
                },
            ),
            // Boss summons, keys, progression relics & lunar fragments
            (267, ItemKind::VoodooDoll),
            (544, ItemKind::MechEye),
            (556, ItemKind::MechWorm),
            (557, ItemKind::MechSkull),
            (1141, ItemKind::TempleKey),
            (1293, ItemKind::PowerCell),
            (2673, ItemKind::TruffleWorm),
            (
                3456,
                ItemKind::LunarFragment {
                    core: [72, 236, 212],
                    edge: [24, 138, 128],
                },
            ),
            (
                3457,
                ItemKind::LunarFragment {
                    core: [244, 98, 236],
                    edge: [132, 36, 156],
                },
            ),
            (
                3458,
                ItemKind::LunarFragment {
                    core: [255, 168, 52],
                    edge: [188, 62, 18],
                },
            ),
            (
                3459,
                ItemKind::LunarFragment {
                    core: [108, 214, 255],
                    edge: [34, 96, 196],
                },
            ),
            (3601, ItemKind::CelestialSigil),
            (4961, ItemKind::PrismaticLacewing),
        ];
        for (item_id, kind) in catalog_items {
            let name = format!("Item_{item_id}");
            let tex = generate_item_icon(kind);
            if self.insert_or_repack(&name, tex) {
                self.item_to_atlas.insert(item_id, name);
            }
        }

        // 6. Player composite layers (tinted by renderer using player_colors)
        let vertical_layers: [(&str, PlayerVerticalLayer, u32); 8] = [
            ("Player_0_0", PlayerVerticalLayer::Head, 20),
            ("Player_0_1", PlayerVerticalLayer::EyeWhite, 20),
            ("Player_0_2", PlayerVerticalLayer::EyePupil, 20),
            ("Player_0_10", PlayerVerticalLayer::LegsSkin, 20),
            ("Player_0_11", PlayerVerticalLayer::Pants, 20),
            ("Player_0_12", PlayerVerticalLayer::Shoes, 20),
            ("Player_Hair_1", PlayerVerticalLayer::Hair, 14),
            ("Player_0_8", PlayerVerticalLayer::Pants, 20),
        ];
        for (name, layer, frames) in vertical_layers {
            let _ = self.insert_or_repack(name, generate_player_vertical_sheet(layer, frames));
        }

        let arm_layers: [(&str, PlayerArmLayer); 5] = [
            ("Player_0_3", PlayerArmLayer::TorsoSkin),
            ("Player_0_4", PlayerArmLayer::Shoulder),
            ("Player_0_5", PlayerArmLayer::FrontHand),
            ("Player_0_6", PlayerArmLayer::Shirt),
            ("Player_0_7", PlayerArmLayer::FrontArm),
        ];
        for (name, layer) in arm_layers {
            let _ = self.insert_or_repack(name, generate_player_arm_sheet(layer));
        }

        // 7. Town NPCs (40x336, 6 frames of 40x56 matching renderer convention)
        let town_npcs: [(i16, TownNpcStyle); 12] = [
            (
                17, // Merchant
                TownNpcStyle {
                    skin: [240, 198, 166],
                    hair: [222, 224, 232],
                    tunic: [148, 66, 56],
                    accent: [232, 192, 68],
                    pants: [86, 68, 56],
                    boots: [68, 46, 32],
                    hat: None,
                    beard: Some([228, 230, 238]),
                },
            ),
            (
                18, // Nurse
                TownNpcStyle {
                    skin: [246, 206, 178],
                    hair: [234, 196, 98],
                    tunic: [236, 240, 246],
                    accent: [216, 44, 56],
                    pants: [216, 222, 232],
                    boots: [192, 198, 210],
                    hat: Some([246, 248, 252]),
                    beard: None,
                },
            ),
            (
                19, // Arms Dealer
                TownNpcStyle {
                    skin: [132, 86, 62],
                    hair: [34, 32, 38],
                    tunic: [62, 64, 74],
                    accent: [192, 48, 56],
                    pants: [48, 50, 58],
                    boots: [36, 32, 30],
                    hat: None,
                    beard: None,
                },
            ),
            (
                20, // Dryad
                TownNpcStyle {
                    skin: [236, 198, 172],
                    hair: [48, 176, 86],
                    tunic: [62, 148, 68],
                    accent: [122, 214, 96],
                    pants: [52, 126, 58],
                    boots: [92, 148, 64],
                    hat: None,
                    beard: None,
                },
            ),
            (
                22, // Guide
                TownNpcStyle {
                    skin: [242, 200, 168],
                    hair: [132, 86, 46],
                    tunic: [78, 128, 92],
                    accent: [104, 158, 118],
                    pants: [72, 82, 116],
                    boots: [82, 54, 34],
                    hat: None,
                    beard: None,
                },
            ),
            (
                37, // Old Man
                TownNpcStyle {
                    skin: [232, 194, 168],
                    hair: [224, 226, 232],
                    tunic: [132, 42, 52],
                    accent: [204, 172, 108],
                    pants: [98, 34, 42],
                    boots: [64, 42, 34],
                    hat: None,
                    beard: Some([232, 234, 240]),
                },
            ),
            (
                38, // Demolitionist
                TownNpcStyle {
                    skin: [238, 190, 156],
                    hair: [212, 102, 38],
                    tunic: [112, 76, 52],
                    accent: [246, 206, 72],
                    pants: [78, 64, 54],
                    boots: [54, 38, 28],
                    hat: Some([222, 178, 58]),
                    beard: Some([222, 110, 40]),
                },
            ),
            (
                54, // Clothier
                TownNpcStyle {
                    skin: [238, 198, 168],
                    hair: [198, 196, 202],
                    tunic: [158, 44, 56],
                    accent: [236, 224, 196],
                    pants: [86, 42, 48],
                    boots: [56, 36, 30],
                    hat: Some([178, 42, 54]),
                    beard: Some([206, 204, 212]),
                },
            ),
            (
                107, // Goblin Tinkerer
                TownNpcStyle {
                    skin: [112, 174, 96],
                    hair: [88, 146, 74],
                    tunic: [122, 86, 58],
                    accent: [184, 196, 212],
                    pants: [76, 62, 52],
                    boots: [56, 42, 32],
                    hat: Some([168, 134, 62]),
                    beard: None,
                },
            ),
            (
                124, // Mechanic
                TownNpcStyle {
                    skin: [244, 202, 174],
                    hair: [212, 68, 46],
                    tunic: [72, 106, 152],
                    accent: [216, 68, 56],
                    pants: [58, 86, 128],
                    boots: [64, 48, 38],
                    hat: None,
                    beard: None,
                },
            ),
            (
                228, // Witch Doctor
                TownNpcStyle {
                    skin: [76, 146, 74],
                    hair: [42, 92, 46],
                    tunic: [86, 62, 48],
                    accent: [228, 194, 76],
                    pants: [66, 52, 42],
                    boots: [52, 42, 32],
                    hat: Some([232, 224, 202]),
                    beard: None,
                },
            ),
            (
                369, // Angler
                TownNpcStyle {
                    skin: [244, 204, 172],
                    hair: [186, 132, 72],
                    tunic: [66, 148, 178],
                    accent: [232, 206, 126],
                    pants: [158, 136, 98],
                    boots: [98, 72, 46],
                    hat: Some([228, 198, 114]),
                    beard: None,
                },
            ),
        ];
        for (npc_id, style) in town_npcs {
            let name = format!("NPC_{npc_id}");
            if self.insert_or_repack(&name, generate_town_npc(style)) {
                self.npc_to_atlas.insert(npc_id, name);
            }
        }

        // 8. Monsters, Bosses & Cosmic Entities
        let creatures_and_bosses: [(i16, RgbaTexture); 30] = [
            (1, generate_slime_npc()),
            (2, generate_demon_eye_npc()),
            (3, generate_zombie_npc()),
            (4, generate_eye_of_cthulhu()),
            (13, generate_eater_segment(EaterSegment::Head)),
            (14, generate_eater_segment(EaterSegment::Body)),
            (15, generate_eater_segment(EaterSegment::Tail)),
            (21, standalone_art::generate_skeleton_npc()),
            (35, generate_skeletron_head(false)),
            (36, generate_skeletron_hand()),
            (50, generate_king_slime()),
            (66, generate_voodoo_demon()),
            (113, generate_wall_of_flesh()),
            (125, generate_mech_eye_boss(true)),
            (126, generate_mech_eye_boss(false)),
            (127, generate_skeletron_head(true)),
            (134, generate_destroyer()),
            (222, generate_queen_bee()),
            (245, generate_golem()),
            (262, generate_plantera()),
            (266, generate_brain_of_cthulhu()),
            (370, generate_duke_fishron()),
            (398, generate_moon_lord()),
            (
                422,
                generate_lunar_pillar([34, 152, 142], [96, 250, 224], [16, 62, 66]),
            ),
            (439, generate_lunatic_cultist()),
            (
                493,
                generate_lunar_pillar([46, 128, 212], [134, 226, 255], [22, 52, 98]),
            ),
            (
                507,
                generate_lunar_pillar([154, 48, 178], [248, 118, 242], [68, 22, 86]),
            ),
            (
                517,
                generate_lunar_pillar([208, 86, 26], [255, 206, 86], [96, 30, 14]),
            ),
            (636, generate_empress_of_light()),
            (668, generate_deerclops()),
        ];
        for (npc_id, tex) in creatures_and_bosses {
            let name = format!("NPC_{npc_id}");
            if self.insert_or_repack(&name, tex) {
                self.npc_to_atlas.insert(npc_id, name);
            }
        }
        for (name, style) in [
            ("HorizonCreatureFallback", 3),
            ("HorizonFlyingFallback", 1),
            ("HorizonHumanoidFallback", 2),
        ] {
            self.insert_or_repack(name, standalone_art::generate_fallback_npc(style));
        }

        // 9. Projectiles
        let projectiles: [(u16, ProjectileKind); 11] = [
            (1, ProjectileKind::Arrow),
            (3, ProjectileKind::Shuriken),
            (83, ProjectileKind::Laser([236, 64, 142], [255, 210, 234])),
            (98, ProjectileKind::Dart),
            (99, ProjectileKind::Boulder),
            (100, ProjectileKind::Laser([242, 42, 42], [255, 224, 192])),
            (102, ProjectileKind::Fireball),
            (
                123,
                ProjectileKind::MagicBolt([232, 44, 72], [255, 176, 188]),
            ),
            (
                124,
                ProjectileKind::MagicBolt([188, 232, 255], [255, 255, 255]),
            ),
            (
                125,
                ProjectileKind::MagicBolt([116, 92, 242], [206, 192, 255]),
            ),
            (360, ProjectileKind::Bobber),
        ];
        for (proj_id, kind) in projectiles {
            let name = format!("Projectile_{proj_id}");
            if self.insert_or_repack(&name, generate_projectile_sprite(kind)) {
                self.proj_to_atlas.insert(proj_id, name);
            }
        }
    }

    /// Loads core Terraria terrain tiles, vegetation, walls, and player sprites into the atlas.
    pub fn load_essential_assets(&mut self) -> Result<(), String> {
        if self.standalone {
            if self.tile_to_atlas.is_empty() {
                self.load_standalone_original_assets();
            }
            return Ok(());
        }
        for name in [
            "MinimapFrame",
            "MinimapButton_Reset",
            "MinimapButton_ZoomOut",
            "MinimapButton_ZoomIn",
        ] {
            let name = format!("UI/Minimap/Golden/{name}");
            if let Ok(texture) = self.load_xnb_texture(&name) {
                self.atlas
                    .insert(&name, &texture)
                    .map_err(|e| e.to_string())?;
            }
        }
        for name in ["Inventory_Back", "Inventory_Back14"] {
            if let Ok(texture) = self.load_xnb_texture(name) {
                self.atlas
                    .insert(name, &texture)
                    .map_err(|e| e.to_string())?;
            }
        }
        for id in [3507, 3509, 3506] {
            self.load_item_if_exists(id);
        }
        let font_path = self.content_dir.join("../Fonts/Mouse_Text.xnb");
        if let Ok(bytes) = std::fs::read(font_path) {
            match crate::font::read_menu_font(&bytes) {
                Ok((font, texture)) => {
                    self.atlas
                        .insert("Font/MouseText", &texture)
                        .map_err(|e| e.to_string())?;
                    self.menu_font = Some(font);
                }
                Err(error) => eprintln!("Native menu font unavailable: {error}"),
            }
        }
        for (bg_id, name) in [
            (0u16, "Background_0"),
            (7, "Background_7"),
            (328, "Background_328"),
            (329, "Background_329"),
        ] {
            if let Ok(texture) = self.load_xnb_texture(name) {
                self.atlas
                    .insert(name, &texture)
                    .map_err(|e| e.to_string())?;
                self.background_to_atlas.insert(bg_id, name.to_string());
            }
        }
        for name in ["Cloud_0", "Cloud_1", "Cloud_2"] {
            if let Ok(texture) = self.load_xnb_texture(name) {
                self.atlas
                    .insert(name, &texture)
                    .map_err(|e| e.to_string())?;
            }
        }
        if let Ok(logo) = self.load_xnb_texture("Logo") {
            self.atlas
                .insert("Logo", &logo)
                .map_err(|e| e.to_string())?;
        }
        let journey_toggle = self.load_xnb_texture("UI/Creative/Journey_Toggle")?;
        self.atlas
            .insert("UI/Creative/Journey_Toggle", &journey_toggle)
            .map_err(|e| e.to_string())?;
        for item in [68, 73, 74, 79, 83, 92, 1330, 4799, 4800] {
            self.load_item_if_exists(item);
        }
        for projectile in [175, 499, 883, 884, 959, 971] {
            self.load_projectile_if_exists(projectile);
        }
        for item in [173, 193, 4015, 5091, 5094] {
            self.load_item_if_exists(item);
        }
        self.load_tile_if_exists(17);
        self.load_tile_if_exists(26);
        self.load_tile_if_exists(56);
        self.load_projectile_if_exists(1078);
        self.load_projectile_if_exists(4);
        for id in [33, 61, 836, 409] {
            self.load_item_if_exists(id);
        }
        // Co-op terrain can arrive after the initial world scan.
        for id in (63..=68).chain(166..=169) {
            self.load_tile_if_exists(id);
        }
        for id in [1]
            .into_iter()
            .chain(11..=14)
            .chain(177..=182)
            .chain(699..=706)
        {
            self.load_item_if_exists(id);
        }
        self.load_tile_if_exists(117);
        self.load_item_if_exists(93);
        self.load_npc_if_exists(23);
        self.load_item_if_exists(5486);
        self.load_tile_if_exists(242);
        for item in [
            134, 137, 139, 5365, 5366, 5367, 5368, 5369, 5370, 5371, 5372, 5373,
        ] {
            self.load_item_if_exists(item);
        }
        for tile in [31, 37, 199, 203, 204, 240, 617] {
            self.load_tile_if_exists(tile);
        }
        let relic_statues = self.load_xnb_texture("Extra_198")?;
        self.atlas
            .insert("Extra_198", &relic_statues)
            .map_err(|e| e.to_string())?;
        let dust = self.load_xnb_texture("Dust")?;
        self.atlas
            .insert("Dust", &dust)
            .map_err(|e| e.to_string())?;
        for npc in [
            6, 7, 8, 9, 13, 14, 15, 54, 173, 181, 239, 240, 266, 267, 666,
        ] {
            self.load_npc_if_exists(npc);
        }
        for item in [
            86, 1329, 880, 116, 196, 70, 1331, 96, 800, 97, 57, 117, 1257, 115, 3062, 162, 111,
            1256, 802, 1290, 437,
        ] {
            self.load_item_if_exists(item);
        }
        for item in [
            58, 69, 158, 184, 188, 95, 98, 103, 798, 792, 793, 794, 228, 229, 230, 3320, 3321,
            3223, 3224, 2104, 2111, 3060, 994, 1361, 1362, 4925, 4926,
        ] {
            self.load_item_if_exists(item);
        }
        for projectile in [14, 18, 25, 28, 29, 30, 153, 244, 245, 500] {
            self.load_projectile_if_exists(projectile);
        }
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
            (7, "Wall_7"), // Blue Dungeon Wall
            (8, "Wall_8"), // Green Dungeon Wall
            (9, "Wall_9"), // Pink Dungeon Wall
            (94, "Wall_94"),
            (95, "Wall_95"),
            (96, "Wall_96"),
            (97, "Wall_97"),
            (98, "Wall_98"),
            (99, "Wall_99"),
        ];

        for (wall_id, name) in essential_walls {
            if let Ok(tex) = self.load_xnb_texture(name) {
                if self.atlas.insert(name, &tex).is_ok() {
                    self.wall_to_atlas.insert(wall_id, name.to_string());
                }
            }
        }

        // Tree tops & branches (Forest, Sakura, Yellow Willow, Palm) + Celestial bodies
        for name in &[
            "Tree_Tops_0",
            "Tree_Branches_0",
            "Tree_Tops_15",
            "Tree_Tops_29",
            "Tree_Branches_29",
            "Tree_Tops_30",
            "Tree_Branches_30",
            "Sun",
            "Moon_0",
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
            (19, "NPC_19"), // Arms Dealer
            (20, "NPC_20"), // Dryad
            (54, "NPC_54"), // Clothier
            (35, "NPC_35"), // Skeletron Head
            (36, "NPC_36"), // Skeletron Hand
            (37, "NPC_37"), // Old Man
            (38, "NPC_38"), // Demolitionist
            (68, "NPC_68"), // Dungeon Guardian
            (31, "NPC_31"), // Angry Bones
            (34, "NPC_34"), // Cursed Skull
            (32, "NPC_32"), // Dark Caster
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
            (3509, "Item_3509"), // Copper Pickaxe
            (3506, "Item_3506"), // Copper Axe
            (3508, "Item_3508"), // Copper Broadsword
            (24, "Item_24"),     // Wooden Sword
            (8, "Item_8"),       // Torch
            (94, "Item_94"),     // Wood Platform
            (36, "Item_36"),     // Work Bench
            (39, "Item_39"),     // Wooden Bow
            (40, "Item_40"),     // Wooden Arrow
            (42, "Item_42"),     // Shuriken
            (38, "Item_38"),     // Lens
            (25, "Item_25"),     // Wooden Door
            (34, "Item_34"),     // Wooden Chair
            (32, "Item_32"),     // Wooden Table
            (2, "Item_2"),       // Dirt Block
            (3, "Item_3"),       // Stone Block
            (9, "Item_9"),       // Wood
            (18, "Item_18"),     // Depth Meter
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
            (109, "Item_109"),   // Mana Crystal
            (189, "Item_189"),   // Mana Potion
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
            (1, "Projectile_1"),     // Wooden Arrow
            (3, "Projectile_3"),     // Shuriken
            (13, "Projectile_13"),   // Grappling Hook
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
        for id in [
            20u16, 21, 22, 23, 24, 26, 30, 31, 32, 33, 35, 36, 47, 67, 206, 207,
        ] {
            let name = format!("Buff_{id}");
            if let Ok(tex) = self.load_xnb_texture(&name) {
                if self.atlas.insert(&name, &tex).is_ok() {
                    self.buff_to_atlas.insert(id, name);
                }
            }
        }
        for ui_name in &["Mana", "Heart", "Heart2", "Arm_Bone"] {
            if let Ok(tex) = self.load_xnb_texture(ui_name) {
                let _ = self.atlas.insert(ui_name, &tex);
            }
        }

        // Armor Head & Legs sprites for equipped armor visuals
        for armor_name in &[
            "Armor_1",
            "Armor_2",
            "Armor_3",
            "Armor_4",
            "Armor_5",
            "Armor_6",
            "Armor_7",
            "Armor_8",
            "Armor_37",
            "Armor_48",
            "Armor_Head_74",
            "Armor_Legs_44",
            "Armor_Head_6",
            "Armor_Head_8",
            "Armor_Head_57",
            "Armor_Head_146",
            "Armor_Head_153",
            "Armor_Legs_6",
            "Armor_Legs_8",
            "Armor_Legs_35",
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
        for id in [
            1u16, 11, 12, 13, 14, 15, 16, 18, 26, 27, 30, 31, 33, 37, 38, 41, 44, 45, 46, 50, 956,
            957, 958,
        ] {
            self.load_item_if_exists(id);
        }

        // Compact once before GPU upload: incremental packing is fragmented by
        // differently shaped NPC/armor sheets and cannot fit every wood tile.
        let woods = [
            (619, 157),
            (620, 158),
            (621, 159),
            (911, 208),
            (1729, 253),
            (2503, 321),
            (2504, 322),
            (5215, 635),
        ];
        let mut materials = Vec::new();
        for (item, tile) in woods {
            for name in [format!("Item_{item}"), format!("Tiles_{tile}")] {
                let texture = self.load_xnb_texture(&name)?;
                materials.push((name, texture));
            }
        }
        self.atlas
            .repack_with(materials)
            .map_err(|e| e.to_string())?;
        for (item, tile) in woods {
            self.item_to_atlas.insert(item, format!("Item_{item}"));
            self.tile_to_atlas.insert(tile, format!("Tiles_{tile}"));
        }
        for id in [2, 5] {
            self.load_projectile_if_exists(id);
        }
        self.load_item_if_exists(51);
        for name in [
            "Tree_Tops_1",
            "Tree_Tops_5",
            "Tree_Branches_1",
            "Tree_Branches_5",
        ] {
            let texture = self.load_xnb_texture(name)?;
            self.atlas
                .insert(name, &texture)
                .map_err(|e| e.to_string())?;
        }
        for id in [655, 923] {
            self.load_item_if_exists(id);
        }
        if !self.load_item_if_exists(5322) || !self.load_tile_if_exists(646) {
            return Err("Shadow Candle assets did not fit the atlas".into());
        }
        for name in ["Buff_350", "Flame_17"] {
            let texture = self.load_xnb_texture(name)?;
            self.atlas
                .insert(name, &texture)
                .map_err(|e| e.to_string())?;
            if name == "Buff_350" {
                self.buff_to_atlas.insert(350, name.to_string());
            }
        }
        if !self.load_tile_if_exists(85) {
            return Err("Tombstone asset did not fit the atlas".into());
        }
        let m10_tiles = [
            13u16, 22, 24, 27, 32, 140, 165, 205, 239, 352, 659, 661, 662,
        ];
        let m10_walls = [69u16, 71, 81];
        let m10_npcs = [20i16, 54, 316, 631];
        let m10_named = ["Ghost", "Flame_0", "ItemFlame_8", "ItemFlame_5322"];

        let mut batch3 = Vec::new();
        for tile_id in m10_tiles {
            if !self.tile_to_atlas.contains_key(&tile_id) {
                let name = format!("Tiles_{tile_id}");
                let texture = self.load_xnb_texture(&name)?;
                batch3.push((name, texture));
            }
        }
        for wall_id in m10_walls {
            if !self.wall_to_atlas.contains_key(&wall_id) {
                let name = format!("Wall_{wall_id}");
                let texture = self.load_xnb_texture(&name)?;
                batch3.push((name, texture));
            }
        }
        for npc_id in m10_npcs {
            if !self.npc_to_atlas.contains_key(&npc_id) {
                let name = format!("NPC_{npc_id}");
                let texture = self.load_xnb_texture(&name)?;
                batch3.push((name, texture));
            }
        }
        for name in m10_named {
            if self.atlas.get(name).is_none() {
                let texture = self.load_xnb_texture(name)?;
                batch3.push((name.to_string(), texture));
            }
        }
        if !batch3.is_empty() {
            self.atlas.repack_with(batch3).map_err(|e| e.to_string())?;
        }
        for tile_id in m10_tiles {
            self.tile_to_atlas
                .entry(tile_id)
                .or_insert_with(|| format!("Tiles_{tile_id}"));
        }
        for wall_id in m10_walls {
            self.wall_to_atlas
                .entry(wall_id)
                .or_insert_with(|| format!("Wall_{wall_id}"));
        }
        for npc_id in m10_npcs {
            self.npc_to_atlas
                .entry(npc_id)
                .or_insert_with(|| format!("NPC_{npc_id}"));
        }
        self.load_m11_assets()?;
        self.load_m12_assets()?;
        Ok(())
    }

    /// Loads Milestone 12 Underworld, Wall of Flesh, Hallow, and Hardmode ore/station assets.
    pub fn load_m12_assets(&mut self) -> Result<(), String> {
        if self.standalone {
            return Ok(());
        }
        let m12_tiles = [
            57u16, 58, 76, 77, 107, 108, 109, 110, 111, 112, 113, 115, 116, 117, 133, 134, 221,
            222, 223,
        ];
        let m12_npcs = [
            24i16, 59, 60, 62, 66, 108, 113, 114, 115, 116, 117, 118, 119, 124,
        ];
        let m12_items = [
            99u16, 112, 119, 121, 122, 174, 175, 217, 220, 231, 232, 233, 267, 274, 364, 365, 366,
            367, 381, 382, 391, 426, 434, 435, 489, 490, 491, 502, 520, 521, 1104, 1105, 1106,
            1184, 1185, 1186, 1363, 2112, 2998, 3330, 4912, 4930,
        ];
        let m12_projectiles = [15u16, 19, 26, 45, 46, 83, 100, 848];
        let m12_named = ["WallOfFlesh", "NPC_Head_Boss_7"];

        let mut batch = Vec::new();

        for tile_id in m12_tiles {
            if !self.tile_to_atlas.contains_key(&tile_id) {
                let name = format!("Tiles_{tile_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for npc_id in m12_npcs {
            if !self.npc_to_atlas.contains_key(&npc_id) {
                let name = format!("NPC_{npc_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for item_id in m12_items {
            if !self.item_to_atlas.contains_key(&item_id) {
                let name = format!("Item_{item_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for proj_id in m12_projectiles {
            if !self.proj_to_atlas.contains_key(&proj_id) {
                let name = format!("Projectile_{proj_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for name in m12_named {
            if self.atlas.get(name).is_none() {
                let texture = self.load_xnb_texture(name)?;
                batch.push((name.to_string(), texture));
            }
        }

        if !batch.is_empty() {
            self.atlas.repack_with(batch).map_err(|e| e.to_string())?;
        }

        for tile_id in m12_tiles {
            self.tile_to_atlas
                .entry(tile_id)
                .or_insert_with(|| format!("Tiles_{tile_id}"));
        }
        for npc_id in m12_npcs {
            self.npc_to_atlas
                .entry(npc_id)
                .or_insert_with(|| format!("NPC_{npc_id}"));
        }
        for item_id in m12_items {
            self.item_to_atlas
                .entry(item_id)
                .or_insert_with(|| format!("Item_{item_id}"));
        }
        for proj_id in m12_projectiles {
            self.proj_to_atlas
                .entry(proj_id)
                .or_insert_with(|| format!("Projectile_{proj_id}"));
        }

        Ok(())
    }

    /// Loads Milestone 11 terrain tiles, NPCs, boss/invasion drops, projectiles, and UI/Extra sheets.
    pub fn load_m11_assets(&mut self) -> Result<(), String> {
        if self.standalone {
            return Ok(());
        }
        let m11_tiles = [
            60u16, 61, 62, 69, 74, 86, 114, 147, 161, 220, 225, 227, 228, 229, 230, 231, 243, 383,
            384,
        ];
        let m11_npcs = [
            50i16, 535, 222, 210, 211, 668, 42, 43, 51, 52, 56, 58, 204, 219, 47, 53, 57, 464, 465,
            489, 490, 536, 586, 587, 26, 27, 28, 29, 30, 73, 105, 107, 111, 228,
        ];
        let m11_items = [
            128u16, 160, 161, 185, 190, 191, 209, 210, 223, 256, 257, 258, 264, 361, 362, 397, 398,
            405, 407, 486, 555, 560, 715, 887, 907, 908, 986, 997, 998, 1121, 1123, 1124, 1125,
            1129, 1130, 1132, 1133, 1134, 1158, 1170, 1309, 1364, 1430, 1578, 1862, 2108, 2361,
            2362, 2363, 2364, 2430, 2431, 2489, 2493, 2502, 2585, 2610, 2888, 3090, 3212, 3213,
            3282, 3285, 3318, 3322, 3323, 3333, 3360, 4038, 4271, 4273, 4325, 4381, 4797, 4802,
            4913, 4927, 4928, 4929, 5000, 5070, 5090, 5095, 5098, 5100, 5101, 5108, 5109, 5110,
            5111, 5113, 5117, 5118, 5119, 5120, 5687, 5688,
        ];
        let m11_projectiles = [
            55u16, 181, 189, 548, 549, 719, 912, 961, 962, 964, 965, 1103, 1104,
        ];
        let m11_named = [
            "Ninja",
            "Extra_39",
            "Extra_40",
            "Extra_184",
            "Extra_185",
            "Extra_214",
            "Extra_215",
            "Extra_224",
            "UI/UI_BossBar",
        ];

        let mut batch = Vec::new();

        for tile_id in m11_tiles {
            if !self.tile_to_atlas.contains_key(&tile_id) {
                let name = format!("Tiles_{tile_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for npc_id in m11_npcs {
            if !self.npc_to_atlas.contains_key(&npc_id) {
                let name = format!("NPC_{npc_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for item_id in m11_items {
            if !self.item_to_atlas.contains_key(&item_id) {
                let name = format!("Item_{item_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for proj_id in m11_projectiles {
            if !self.proj_to_atlas.contains_key(&proj_id) {
                let name = format!("Projectile_{proj_id}");
                if self.atlas.get(&name).is_none() {
                    let texture = self.load_xnb_texture(&name)?;
                    batch.push((name, texture));
                }
            }
        }
        for name in m11_named {
            if self.atlas.get(name).is_none() {
                let texture = self.load_xnb_texture(name)?;
                batch.push((name.to_string(), texture));
            }
        }

        if !batch.is_empty() {
            self.atlas.repack_with(batch).map_err(|e| e.to_string())?;
        }

        for tile_id in m11_tiles {
            self.tile_to_atlas
                .entry(tile_id)
                .or_insert_with(|| format!("Tiles_{tile_id}"));
        }
        for npc_id in m11_npcs {
            self.npc_to_atlas
                .entry(npc_id)
                .or_insert_with(|| format!("NPC_{npc_id}"));
        }
        for item_id in m11_items {
            self.item_to_atlas
                .entry(item_id)
                .or_insert_with(|| format!("Item_{item_id}"));
        }
        for proj_id in m11_projectiles {
            self.proj_to_atlas
                .entry(proj_id)
                .or_insert_with(|| format!("Projectile_{proj_id}"));
        }

        Ok(())
    }

    /// Dynamically loads a tile asset if it exists and is not yet in the atlas.
    /// In standalone mode, deterministically synthesizes an original procedural tile
    /// without touching the filesystem.
    pub fn load_tile_if_exists(&mut self, tile_id: u16) -> bool {
        if self.tile_to_atlas.contains_key(&tile_id) {
            return true;
        }
        let name = format!("Tiles_{tile_id}");
        if self.standalone {
            let tex = standalone_art::generate_fallback_tile(tile_id);
            if self.insert_or_repack(&name, tex) {
                self.tile_to_atlas.insert(tile_id, name);
                return true;
            }
            return false;
        }
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.tile_to_atlas.insert(tile_id, name);
                return true;
            }
        }
        false
    }

    /// Dynamically loads a wall asset if it exists and is not yet in the atlas.
    /// In standalone mode, deterministically synthesizes an original procedural wall
    /// without touching the filesystem.
    pub fn load_wall_if_exists(&mut self, wall_id: u16) -> bool {
        if self.wall_to_atlas.contains_key(&wall_id) {
            return true;
        }
        let name = format!("Wall_{wall_id}");
        if self.standalone {
            let tex = standalone_art::generate_fallback_wall(wall_id);
            if self.insert_or_repack(&name, tex) {
                self.wall_to_atlas.insert(wall_id, name);
                return true;
            }
            return false;
        }
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.wall_to_atlas.insert(wall_id, name);
                return true;
            }
        }
        false
    }

    /// Reads and decompresses an XNB asset by base name from `self.content_dir`.
    /// Immediately rejects any probe in standalone mode without touching the filesystem.
    pub fn load_xnb_texture(&self, name: &str) -> Result<RgbaTexture, String> {
        if self.standalone {
            return Err(format!(
                "Standalone asset mode does not probe external XNB files: {name}"
            ));
        }

        let file_name = if name.ends_with(".xnb") {
            name.to_string()
        } else {
            format!("{}.xnb", name)
        };

        let mut file_path = self.content_dir.join(&file_name);
        let armor_body = file_name
            .strip_prefix("Armor_")
            .and_then(|s| s.strip_suffix(".xnb"))
            .is_some_and(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()));
        if !file_path.exists() && armor_body {
            file_path = self.content_dir.join("Armor").join(&file_name);
        }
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

    pub fn get_buff_atlas_rect(&self, buff_id: u16) -> Option<&AtlasRect> {
        self.buff_to_atlas
            .get(&buff_id)
            .and_then(|name| self.atlas.get(name))
    }

    pub fn get_background_atlas_rect(&self, bg_id: u16) -> Option<&AtlasRect> {
        self.background_to_atlas
            .get(&bg_id)
            .and_then(|name| self.atlas.get(name))
    }

    /// Lazily loads any retail XNB asset under `self.content_dir` by relative stem (for example
    /// `"Tiles_700"`, `"Item_5400"`, `"Buff_340"`, `"TownNPCs/Guide_Default"`).
    ///
    /// - Returns an already-loaded atlas rectangle immediately with zero disk I/O.
    /// - In standalone mode, immediately returns `None` with ZERO disk probes and never mutates
    ///   `missing_assets`.
    /// - In non-standalone mode, negatively caches missing stems so repeated lookups never
    ///   re-probe the filesystem.
    /// - Sets `atlas_dirty = true` whenever a new texture is lazily inserted into `self.atlas`.
    pub fn ensure_xnb_loaded(&mut self, relative_stem: &str) -> Option<AtlasRect> {
        let stem = relative_stem.strip_suffix(".xnb").unwrap_or(relative_stem);
        if let Some(&rect) = self.atlas.get(stem) {
            return Some(rect);
        }
        if self.standalone {
            return None;
        }
        if self.missing_assets.contains(stem) {
            return None;
        }
        match self.load_xnb_texture(stem) {
            Ok(tex) => {
                if self.insert_or_repack(stem, tex) {
                    self.atlas_dirty = true;
                    self.atlas.get(stem).copied()
                } else {
                    None
                }
            }
            Err(_) => {
                self.missing_assets.insert(stem.to_string());
                None
            }
        }
    }

    /// Returns the atlas rectangle for `tile_id`, lazily loading `Tiles_{tile_id}.xnb` on first
    /// use in non-standalone mode. Returns any registered standalone entry with zero disk probes.
    pub fn ensure_tile_loaded(&mut self, tile_id: u16) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_tile_atlas_rect(tile_id) {
            return Some(rect);
        }
        let name = format!("Tiles_{tile_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.tile_to_atlas.insert(tile_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `wall_id`, lazily loading `Wall_{wall_id}.xnb` on first
    /// use in non-standalone mode. Returns any registered standalone entry with zero disk probes.
    pub fn ensure_wall_loaded(&mut self, wall_id: u16) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_wall_atlas_rect(wall_id) {
            return Some(rect);
        }
        let name = format!("Wall_{wall_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.wall_to_atlas.insert(wall_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `item_id`, lazily loading `Item_{item_id}.xnb` on first
    /// use in non-standalone mode. Returns any registered standalone entry with zero disk probes.
    pub fn ensure_item_loaded(&mut self, item_id: u16) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_item_atlas_rect(item_id) {
            return Some(rect);
        }
        let name = format!("Item_{item_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.item_to_atlas.insert(item_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `npc_id` (`npc_id > 0`), lazily loading `NPC_{npc_id}.xnb`
    /// on first use in non-standalone mode. Returns any registered standalone entry with zero disk
    /// probes.
    pub fn ensure_npc_loaded(&mut self, npc_id: i16) -> Option<AtlasRect> {
        if npc_id <= 0 {
            return None;
        }
        if let Some(&rect) = self.get_npc_atlas_rect(npc_id) {
            return Some(rect);
        }
        let name = format!("NPC_{npc_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.npc_to_atlas.insert(npc_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `proj_id`, lazily loading `Projectile_{proj_id}.xnb` on
    /// first use in non-standalone mode. Returns any registered standalone entry with zero disk
    /// probes.
    pub fn ensure_projectile_loaded(&mut self, proj_id: u16) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_projectile_atlas_rect(proj_id) {
            return Some(rect);
        }
        let name = format!("Projectile_{proj_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.proj_to_atlas.insert(proj_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `buff_id`, lazily loading `Buff_{buff_id}.xnb` on first
    /// use in non-standalone mode. Returns any registered standalone entry with zero disk probes.
    pub fn ensure_buff_loaded(&mut self, buff_id: u16) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_buff_atlas_rect(buff_id) {
            return Some(rect);
        }
        let name = format!("Buff_{buff_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.buff_to_atlas.insert(buff_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `bg_id`, lazily loading `Background_{bg_id}.xnb` on first
    /// use in non-standalone mode. Returns any registered standalone entry with zero disk probes.
    pub fn ensure_background_loaded(&mut self, bg_id: u16) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_background_atlas_rect(bg_id) {
            return Some(rect);
        }
        let name = format!("Background_{bg_id}");
        let rect = self.ensure_xnb_loaded(&name)?;
        self.background_to_atlas.insert(bg_id, name);
        Some(rect)
    }

    /// Returns the atlas rectangle for `wing_slot`, lazily loading `Wings_{wing_slot}.xnb` on
    /// first use in non-standalone mode. Performs zero disk probes in standalone mode.
    pub fn ensure_wings_loaded(&mut self, wing_slot: u16) -> Option<AtlasRect> {
        let name = format!("Wings_{wing_slot}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for `mount_id`, lazily loading `Mount_{mount_id}.xnb` on
    /// first use in non-standalone mode. Performs zero disk probes in standalone mode.
    pub fn ensure_mount_loaded(&mut self, mount_id: u16) -> Option<AtlasRect> {
        let name = format!("Mount_{mount_id}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for head armor `slot`, lazily loading `Armor_Head_{slot}.xnb`
    /// on first use in non-standalone mode. Performs zero disk probes in standalone mode.
    pub fn ensure_armor_head_loaded(&mut self, slot: u16) -> Option<AtlasRect> {
        let name = format!("Armor_Head_{slot}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for body armor `slot`, lazily loading `Armor/Armor_{slot}.xnb`
    /// on first use in non-standalone mode. Performs zero disk probes in standalone mode.
    pub fn ensure_armor_body_loaded(&mut self, slot: u16) -> Option<AtlasRect> {
        let name = format!("Armor/Armor_{slot}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for leg armor `slot`, lazily loading `Armor_Legs_{slot}.xnb`
    /// on first use in non-standalone mode. Performs zero disk probes in standalone mode.
    pub fn ensure_armor_legs_loaded(&mut self, slot: u16) -> Option<AtlasRect> {
        let name = format!("Armor_Legs_{slot}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for `gore_id`, lazily loading `Gore_{gore_id}.xnb` on
    /// first use in non-standalone mode. Performs zero disk probes in standalone mode.
    pub fn ensure_gore_loaded(&mut self, gore_id: u16) -> Option<AtlasRect> {
        let name = format!("Gore_{gore_id}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for a UI sprite under `UI/{ui_stem}`, lazily loading
    /// `UI/{ui_stem}.xnb` on first use in non-standalone mode. Accepts stems with or without a
    /// leading `"UI/"` prefix or `".xnb"` suffix. Performs zero disk probes in standalone mode.
    pub fn ensure_ui_loaded(&mut self, ui_stem: &str) -> Option<AtlasRect> {
        let clean = ui_stem.strip_suffix(".xnb").unwrap_or(ui_stem);
        let clean = clean.strip_prefix("UI/").unwrap_or(clean);
        if clean.is_empty() {
            return None;
        }
        let name = format!("UI/{clean}");
        self.ensure_xnb_loaded(&name)
    }

    /// Returns the atlas rectangle for a Town NPC sprite under `TownNPCs/{stem}`, lazily loading
    /// `TownNPCs/{stem}.xnb` on first use in non-standalone mode. Accepts stems with or without a
    /// leading `"TownNPCs/"` prefix or `".xnb"` suffix. Performs zero disk probes in standalone mode.
    pub fn ensure_town_npc_loaded(&mut self, stem: &str) -> Option<AtlasRect> {
        let clean = stem.strip_suffix(".xnb").unwrap_or(stem);
        let clean = clean.strip_prefix("TownNPCs/").unwrap_or(clean);
        if clean.is_empty() {
            return None;
        }
        let name = format!("TownNPCs/{clean}");
        self.ensure_xnb_loaded(&name)
    }

    /// Ensures `tile_id` has an atlas sheet by generating a crisp 16x16-per-frame (288x270
    /// autotiler stride) shaded procedural tile sheet using `rgb` whenever `tile_to_atlas` does
    /// not yet contain `tile_id`.
    ///
    /// Performs ZERO disk probes in both standalone and retail modes, registers the generated
    /// sheet in `tile_to_atlas`, and sets `atlas_dirty = true` when inserted.
    pub fn ensure_standalone_tile_color(
        &mut self,
        tile_id: u16,
        rgb: [u8; 3],
    ) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_tile_atlas_rect(tile_id) {
            return Some(rect);
        }
        let name = format!("Tiles_{tile_id}");
        if let Some(&rect) = self.atlas.get(&name) {
            self.tile_to_atlas.insert(tile_id, name);
            return Some(rect);
        }
        let tex = standalone_art::generate_colored_tile_sheet(tile_id, rgb);
        if self.insert_or_repack(&name, tex) {
            self.tile_to_atlas.insert(tile_id, name.clone());
            self.atlas_dirty = true;
            self.atlas.get(&name).copied()
        } else {
            None
        }
    }

    /// Ensures `wall_id` has an atlas sheet by generating a shaded procedural wall sheet
    /// (144x72 covering all 36x36 interior tile-sampling variations) using `rgb` whenever
    /// `wall_to_atlas` does not yet contain `wall_id`.
    ///
    /// Performs ZERO disk probes in both standalone and retail modes, registers the generated
    /// sheet in `wall_to_atlas`, and sets `atlas_dirty = true` when inserted.
    pub fn ensure_standalone_wall_color(
        &mut self,
        wall_id: u16,
        rgb: [u8; 3],
    ) -> Option<AtlasRect> {
        if let Some(&rect) = self.get_wall_atlas_rect(wall_id) {
            return Some(rect);
        }
        let name = format!("Wall_{wall_id}");
        if let Some(&rect) = self.atlas.get(&name) {
            self.wall_to_atlas.insert(wall_id, name);
            return Some(rect);
        }
        let tex = standalone_art::generate_colored_wall_sheet(wall_id, rgb);
        if self.insert_or_repack(&name, tex) {
            self.wall_to_atlas.insert(wall_id, name.clone());
            self.atlas_dirty = true;
            self.atlas.get(&name).copied()
        } else {
            None
        }
    }

    /// Dynamically loads a projectile asset if it exists and is not yet in the atlas.
    /// In standalone mode, deterministically synthesizes an original procedural projectile
    /// without touching the filesystem.
    pub fn load_projectile_if_exists(&mut self, proj_id: u16) -> bool {
        if self.proj_to_atlas.contains_key(&proj_id) {
            return true;
        }
        let name = format!("Projectile_{proj_id}");
        if self.standalone {
            let tex = standalone_art::generate_fallback_projectile(proj_id);
            if self.insert_or_repack(&name, tex) {
                self.proj_to_atlas.insert(proj_id, name);
                return true;
            }
            return false;
        }
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.proj_to_atlas.insert(proj_id, name);
                return true;
            }
        }
        false
    }

    /// Dynamically loads an NPC asset if it exists and is not yet in the atlas.
    /// In standalone mode, deterministically synthesizes an original procedural NPC sprite
    /// without touching the filesystem.
    pub fn load_npc_if_exists(&mut self, npc_id: i16) -> bool {
        if self.npc_to_atlas.contains_key(&npc_id) {
            return true;
        }
        let name = format!("NPC_{npc_id}");
        if self.standalone {
            let tex = standalone_art::generate_fallback_npc(npc_id);
            if self.insert_or_repack(&name, tex) {
                self.npc_to_atlas.insert(npc_id, name);
                return true;
            }
            return false;
        }
        if let Ok(tex) = self.load_xnb_texture(&name) {
            if self.atlas.insert(&name, &tex).is_ok() {
                self.npc_to_atlas.insert(npc_id, name);
                return true;
            }
        }
        false
    }

    /// Dynamically loads an item asset if it exists and is not yet in the atlas.
    /// In standalone mode, deterministically synthesizes an original procedural item icon
    /// without touching the filesystem.
    pub fn load_item_if_exists(&mut self, item_id: u16) -> bool {
        if self.item_to_atlas.contains_key(&item_id) {
            return true;
        }
        let name = format!("Item_{item_id}");
        if self.standalone {
            let tex = standalone_art::generate_fallback_item(item_id);
            if self.insert_or_repack(&name, tex) {
                self.item_to_atlas.insert(item_id, name);
                return true;
            }
            return false;
        }
        if let Ok(mut tex) = self.load_xnb_texture(&name) {
            // Food item sheets contain three animation frames. Inventory and
            // dropped-item icons use one frame rather than the entire strip.
            if item_id == 4015 && tex.height == 78 {
                tex.height = 26;
                tex.pixels.truncate((tex.width * tex.height * 4) as usize);
            }
            if self.atlas.insert(&name, &tex).is_ok() {
                self.item_to_atlas.insert(item_id, name);
                return true;
            }
        }
        false
    }
}

mod standalone_art {
    use crate::texture::RgbaTexture;
    use std::f32::consts::TAU;

    #[derive(Clone, Copy)]
    pub enum TilePattern {
        Natural,
        Planks,
        Crystalline,
        Bricks,
        Honeycomb,
        Stratified,
    }

    #[derive(Clone, Copy)]
    pub struct TileStyle {
        pub base: [u8; 3],
        pub accent: [u8; 3],
        pub edge: [u8; 3],
        pub top_cap: Option<[u8; 3]>,
        pub ore_speck: Option<[u8; 3]>,
        pub pattern: TilePattern,
        pub seed: u32,
    }

    #[derive(Clone, Copy)]
    pub enum WallKind {
        Stone,
        Dirt,
        Wood,
        DungeonBlue,
        DungeonGreen,
        DungeonPink,
        Obsidian,
        Lihzahrd,
    }

    #[derive(Clone, Copy)]
    pub struct RidgeLayer {
        pub width: u32,
        pub height: u32,
        pub base_ratio: f32,
        pub amp_ratio: f32,
        pub top_rgb: [u8; 3],
        pub bottom_rgb: [u8; 3],
        pub snow_caps: bool,
        pub trees: bool,
        pub seed: u32,
    }

    #[derive(Clone, Copy)]
    pub enum ItemKind {
        Sword,
        Broadsword,
        Pickaxe,
        Axe,
        Bow,
        Arrow,
        Torch,
        Pwnhammer,
        Potion {
            liquid: [u8; 3],
            hi: [u8; 3],
            ornate: bool,
        },
        Coin {
            base: [u8; 3],
            hi: [u8; 3],
            dk: [u8; 3],
        },
        Wrench([u8; 3]),
        WireCutter,
        Wire,
        Actuator,
        Pump {
            accent: [u8; 3],
            up: bool,
        },
        FishingRod {
            rod: [u8; 3],
            accent: [u8; 3],
        },
        Crate {
            body: [u8; 3],
            trim: [u8; 3],
            hi: [u8; 3],
        },
        VoodooDoll,
        MechEye,
        MechWorm,
        MechSkull,
        TempleKey,
        PowerCell,
        TruffleWorm,
        LunarFragment {
            core: [u8; 3],
            edge: [u8; 3],
        },
        CelestialSigil,
        PrismaticLacewing,
    }

    #[derive(Clone, Copy)]
    pub struct TownNpcStyle {
        pub skin: [u8; 3],
        pub hair: [u8; 3],
        pub tunic: [u8; 3],
        pub accent: [u8; 3],
        pub pants: [u8; 3],
        pub boots: [u8; 3],
        pub hat: Option<[u8; 3]>,
        pub beard: Option<[u8; 3]>,
    }

    #[derive(Clone, Copy)]
    pub enum EaterSegment {
        Head,
        Body,
        Tail,
    }

    #[derive(Clone, Copy)]
    pub enum ProjectileKind {
        Arrow,
        Shuriken,
        Dart,
        Boulder,
        Bobber,
        MagicBolt([u8; 3], [u8; 3]),
        Laser([u8; 3], [u8; 3]),
        Fireball,
    }

    #[derive(Clone, Copy)]
    pub enum PlayerVerticalLayer {
        Head,
        EyeWhite,
        EyePupil,
        LegsSkin,
        Pants,
        Shoes,
        Hair,
    }

    #[derive(Clone, Copy)]
    pub enum PlayerArmLayer {
        TorsoSkin,
        Shoulder,
        FrontHand,
        Shirt,
        FrontArm,
    }

    struct PixelCanvas {
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    }

    impl PixelCanvas {
        fn new(width: u32, height: u32) -> Self {
            Self {
                width,
                height,
                pixels: vec![0u8; (width * height * 4) as usize],
            }
        }

        #[inline]
        fn set(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
            if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
                return;
            }
            let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
            self.pixels[idx..idx + 4].copy_from_slice(&rgba);
        }

        #[inline]
        fn blend(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
            if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || rgba[3] == 0 {
                return;
            }
            let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
            if rgba[3] == 255 || self.pixels[idx + 3] == 0 {
                self.pixels[idx..idx + 4].copy_from_slice(&rgba);
                return;
            }
            let sa = f32::from(rgba[3]) / 255.0;
            let da = f32::from(self.pixels[idx + 3]) / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.0 {
                return;
            }
            for (c, &src) in rgba.iter().enumerate().take(3) {
                let s = f32::from(src) / 255.0;
                let d = f32::from(self.pixels[idx + c]) / 255.0;
                let blended = (s * sa + d * da * (1.0 - sa)) / out_a;
                self.pixels[idx + c] = (blended.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            self.pixels[idx + 3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }

        fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
            for py in y..(y + h) {
                for px in x..(x + w) {
                    self.set(px, py, rgba);
                }
            }
        }

        fn stroke_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
            if w <= 0 || h <= 0 {
                return;
            }
            for px in x..(x + w) {
                self.set(px, y, rgba);
                self.set(px, y + h - 1, rgba);
            }
            for py in y..(y + h) {
                self.set(x, py, rgba);
                self.set(x + w - 1, py, rgba);
            }
        }

        fn fill_disc(&mut self, cx: f32, cy: f32, radius: f32, rgba: [u8; 4]) {
            let x0 = (cx - radius).floor() as i32;
            let x1 = (cx + radius).ceil() as i32;
            let y0 = (cy - radius).floor() as i32;
            let y1 = (cy + radius).ceil() as i32;
            let r2 = radius * radius;
            for py in y0..=y1 {
                for px in x0..=x1 {
                    let dx = (px as f32 + 0.5) - cx;
                    let dy = (py as f32 + 0.5) - cy;
                    if dx * dx + dy * dy <= r2 {
                        self.blend(px, py, rgba);
                    }
                }
            }
        }

        fn draw_line(
            &mut self,
            x0: i32,
            y0: i32,
            x1: i32,
            y1: i32,
            half_thick: i32,
            rgba: [u8; 4],
        ) {
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let cx = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
                let cy = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
                for dy in -half_thick..=half_thick {
                    for dx in -half_thick..=half_thick {
                        self.set(cx + dx, cy + dy, rgba);
                    }
                }
            }
        }

        fn into_texture(self) -> RgbaTexture {
            RgbaTexture::new(self.width, self.height, self.pixels)
        }
    }

    #[inline]
    fn hash_u32(x: u32, y: u32, seed: u32) -> u32 {
        let mut h = x.wrapping_mul(374_761_393)
            ^ y.wrapping_mul(668_265_263)
            ^ seed.wrapping_mul(1_442_695_041);
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        h ^ (h >> 16)
    }

    #[inline]
    fn shade(rgb: [u8; 3], delta: i16, alpha: u8) -> [u8; 4] {
        [
            (i16::from(rgb[0]) + delta).clamp(0, 255) as u8,
            (i16::from(rgb[1]) + delta).clamp(0, 255) as u8,
            (i16::from(rgb[2]) + delta).clamp(0, 255) as u8,
            alpha,
        ]
    }

    #[inline]
    fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (f32::from(a[0]) + (f32::from(b[0]) - f32::from(a[0])) * t).round() as u8,
            (f32::from(a[1]) + (f32::from(b[1]) - f32::from(a[1])) * t).round() as u8,
            (f32::from(a[2]) + (f32::from(b[2]) - f32::from(a[2])) * t).round() as u8,
        ]
    }

    /// Determines which edges of a cell `(col, row)` in the 18px-stride autotiler sheet
    /// are exposed to air according to `BASE_UV_RULES` in `tile_framing.rs`.
    fn cell_exposed_edges(col: u32, row: u32) -> (bool, bool, bool, bool) {
        // Returns (top, bottom, left, right)
        match (col, row) {
            (1..=3, 0) => (true, false, false, false),
            (1..=3, 2) => (false, true, false, false),
            (0, 0..=2) => (false, false, true, false),
            (4, 0..=2) => (false, false, false, true),
            (0 | 2 | 4, 3) => (true, false, true, false),
            (1 | 3 | 5, 3) => (true, false, false, true),
            (0 | 2 | 4, 4) => (false, true, true, false),
            (1 | 3 | 5, 4) => (false, true, false, true),
            (5, 0..=2) => (false, false, true, true),
            (6..=8, 4) => (true, true, false, false),
            (6..=8, 0) => (true, false, true, true),
            (6..=8, 3) => (false, true, true, true),
            (9, 0..=2) => (true, true, true, false),
            (12, 0..=2) => (true, true, false, true),
            (9..=11, 3) => (true, true, true, true),
            _ => (false, false, false, false),
        }
    }

    pub fn generate_solid_tile_sheet(style: TileStyle) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(288, 270);
        for row in 0..15u32 {
            for col in 0..16u32 {
                let ox = (col * 18) as i32;
                let oy = (row * 18) as i32;
                let (exp_top, exp_bot, exp_left, exp_right) = cell_exposed_edges(col, row);
                let cell_seed = style.seed.wrapping_add(col * 31 + row * 97);

                for ly in 0..16u32 {
                    for lx in 0..16u32 {
                        let h = hash_u32(lx, ly, cell_seed);
                        let mut rgb = if h.is_multiple_of(5) {
                            style.accent
                        } else {
                            style.base
                        };
                        let mut delta = ((h >> 8) % 15) as i16 - 7;

                        match style.pattern {
                            TilePattern::Planks => {
                                if ly.is_multiple_of(4) {
                                    rgb = style.edge;
                                    delta = -6;
                                } else if ly % 4 == 1 {
                                    delta += 8;
                                }
                                let seam_x = ((ly / 4) * 7 + (col % 3) * 5) % 16;
                                if lx == seam_x {
                                    rgb = style.edge;
                                    delta = -10;
                                }
                            }
                            TilePattern::Crystalline => {
                                if (lx + ly).is_multiple_of(7) {
                                    delta += 22;
                                } else if (lx + 16 - ly).is_multiple_of(9) {
                                    delta -= 14;
                                }
                            }
                            TilePattern::Bricks => {
                                let brick_row = ly / 8;
                                let offset = (brick_row % 2) * 8;
                                if ly.is_multiple_of(8) || (lx + offset).is_multiple_of(16) {
                                    rgb = style.edge;
                                    delta = -10;
                                } else if ly % 8 == 1 {
                                    delta += 12;
                                }
                            }
                            TilePattern::Honeycomb => {
                                let cell_y = ly % 6;
                                let shift = ((ly / 6) % 2) * 3;
                                let cell_x = (lx + shift) % 6;
                                if cell_y == 0 || cell_x == 0 {
                                    rgb = style.edge;
                                    delta = -8;
                                } else if cell_y == 1 && cell_x < 4 {
                                    delta += 16;
                                }
                            }
                            TilePattern::Stratified => {
                                let band = (ly + (lx / 4) % 2) % 6;
                                if band == 0 {
                                    rgb = style.accent;
                                    delta -= 10;
                                } else if band == 2 {
                                    delta += 12;
                                }
                            }
                            TilePattern::Natural => {}
                        }

                        if let Some(ore) = style.ore_speck {
                            let cluster = hash_u32(lx / 2, ly / 2, cell_seed ^ 0x55AA);
                            if cluster.is_multiple_of(6)
                                && (2..14).contains(&lx)
                                && (2..14).contains(&ly)
                            {
                                rgb = ore;
                                delta = if (lx + ly).is_multiple_of(2) { 16 } else { -8 };
                            }
                        }

                        // Lush top cap (Grass, Sand crest, Snow crust, Ice sheen)
                        if let Some(cap) = style.top_cap {
                            let cap_depth = 4 + (hash_u32(lx, 0, cell_seed) % 3);
                            if exp_top && ly < cap_depth {
                                rgb = cap;
                                delta = if ly == 0 {
                                    16
                                } else if ly + 1 == cap_depth {
                                    -16
                                } else {
                                    0
                                };
                            } else if exp_left && lx < 2 {
                                rgb = cap;
                                delta = -6;
                            } else if exp_right && lx >= 14 {
                                rgb = cap;
                                delta = -10;
                            }
                        }

                        // Clean directional edge beveling on exposed faces
                        let is_outer = (exp_top && ly == 0)
                            || (exp_bot && ly == 15)
                            || (exp_left && lx == 0)
                            || (exp_right && lx == 15);
                        if is_outer {
                            rgb = style.edge;
                            delta = if (exp_top && ly == 0) && style.top_cap.is_none() {
                                12
                            } else {
                                -12
                            };
                        } else if (exp_top && ly == 1) || (exp_left && lx == 1) {
                            delta += 10;
                        } else if (exp_bot && ly == 14) || (exp_right && lx == 14) {
                            delta -= 12;
                        }

                        canvas.set(ox + lx as i32, oy + ly as i32, shade(rgb, delta, 255));
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_torch_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(66, 22);
        for frame in 0..3i32 {
            let ox = frame * 22;
            // Timber handle
            canvas.fill_rect(ox + 9, 10, 4, 10, [132, 86, 46, 255]);
            canvas.fill_rect(ox + 10, 10, 1, 10, [164, 112, 64, 255]);
            canvas.fill_rect(ox + 9, 9, 4, 2, [74, 58, 48, 255]);
            // Outer warm halo
            let sway = frame - 1;
            canvas.fill_disc((ox + 11 + sway) as f32, 6.5, 5.5, [255, 168, 42, 95]);
            // Flame body & white-hot core
            canvas.fill_disc((ox + 11 + sway) as f32, 6.5, 3.6, [255, 128, 28, 240]);
            canvas.fill_disc((ox + 11 + sway) as f32, 5.5, 2.4, [255, 218, 74, 255]);
            canvas.fill_rect(ox + 10 + sway, 4, 2, 3, [255, 250, 210, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_tree_trunk_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(176, 264);
        let bark_base = [122, 80, 48];
        let bark_dark = [86, 54, 30];
        let bark_hi = [152, 106, 66];

        // Fill 8 cols x 12 rows of 22px stride (20x20 usable) with vertical ridged bark
        for row in 0..12u32 {
            for col in 0..8u32 {
                let ox = (col * 22) as i32;
                let oy = (row * 22) as i32;
                let is_root_left = col == 2 && (6..9).contains(&row);
                let is_root_right = col == 3 && (6..9).contains(&row);
                for ly in 0..20u32 {
                    for lx in 0..20u32 {
                        let in_trunk = if is_root_left {
                            lx >= 10 - (ly / 2).min(10)
                        } else if is_root_right {
                            lx <= 10 + (ly / 2).min(9)
                        } else {
                            (2..18).contains(&lx)
                        };
                        if !in_trunk {
                            continue;
                        }
                        let h = hash_u32(lx, ly + row * 20, 505 + col * 19);
                        let rgb = if lx == 2 || lx == 17 || lx.is_multiple_of(5) {
                            bark_dark
                        } else if lx == 5 || lx == 11 {
                            bark_hi
                        } else {
                            bark_base
                        };
                        let delta = ((h % 13) as i16) - 6;
                        canvas.set(ox + lx as i32, oy + ly as i32, shade(rgb, delta, 255));
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_tree_tops() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(240, 80);
        for variant in 0..3i32 {
            let ox = variant * 80;
            let lobes: &[(f32, f32, f32)] = &[
                (40.0, 42.0, 26.0),
                (22.0, 48.0, 18.0),
                (58.0, 48.0, 18.0),
                (30.0, 28.0, 19.0),
                (50.0, 29.0, 19.0),
                (40.0, 20.0, 16.0),
            ];
            for &(cx, cy, r) in lobes {
                canvas.fill_disc(ox as f32 + cx, cy + 3.0, r, [34, 96, 46, 255]);
            }
            for &(cx, cy, r) in lobes {
                canvas.fill_disc(ox as f32 + cx, cy, r - 2.0, [54, 142, 62, 255]);
            }
            for &(cx, cy, r) in &lobes[3..] {
                canvas.fill_disc(ox as f32 + cx - 2.0, cy - 3.0, r * 0.65, [92, 186, 84, 255]);
            }
            // Subtle leaf dither highlights
            for y in 6..74u32 {
                for x in 4..76u32 {
                    let px = ox + x as i32;
                    let idx = ((y * canvas.width + px as u32) * 4) as usize;
                    if canvas.pixels[idx + 3] > 0 {
                        let h = hash_u32(x, y, 777 + variant as u32);
                        if h.is_multiple_of(11) {
                            canvas.set(px, y as i32, [126, 212, 102, 255]);
                        } else if h.is_multiple_of(13) {
                            canvas.set(px, y as i32, [28, 78, 38, 255]);
                        }
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_tree_branches() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(84, 126);
        for row in 0..3i32 {
            let oy = row * 42;
            // Left branch (col 0)
            canvas.fill_rect(14, oy + 20, 24, 5, [118, 78, 46, 255]);
            canvas.fill_disc(14.0, (oy + 18) as f32, 11.0, [44, 126, 56, 255]);
            canvas.fill_disc(20.0, (oy + 15) as f32, 8.0, [78, 168, 76, 255]);
            // Right branch (col 1)
            canvas.fill_rect(46, oy + 20, 24, 5, [118, 78, 46, 255]);
            canvas.fill_disc(70.0, (oy + 18) as f32, 11.0, [44, 126, 56, 255]);
            canvas.fill_disc(64.0, (oy + 15) as f32, 8.0, [78, 168, 76, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_closed_door_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(18, 54);
        for row in 0..3i32 {
            let oy = row * 18;
            canvas.fill_rect(2, oy, 12, 16, [146, 98, 56, 255]);
            canvas.stroke_rect(2, oy, 12, 16, [84, 52, 28, 255]);
            canvas.fill_rect(5, oy + 2, 6, 12, [126, 82, 44, 255]);
            if row == 1 {
                canvas.fill_rect(10, oy + 7, 3, 3, [236, 198, 74, 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_open_door_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 54);
        for row in 0..3i32 {
            let oy = row * 18;
            canvas.fill_rect(0, oy, 16, 16, [138, 92, 52, 255]);
            canvas.fill_rect(18, oy, 16, 16, [122, 80, 44, 255]);
            canvas.stroke_rect(0, oy, 16, 16, [78, 48, 26, 255]);
            canvas.stroke_rect(18, oy, 16, 16, [78, 48, 26, 255]);
            if row == 1 {
                canvas.fill_rect(28, oy + 7, 3, 3, [236, 198, 74, 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_table_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(54, 36);
        // Top row: 3 cells of tabletop
        for col in 0..3i32 {
            let ox = col * 18;
            canvas.fill_rect(ox, 2, 16, 6, [164, 112, 64, 255]);
            canvas.fill_rect(ox, 2, 16, 2, [196, 142, 88, 255]);
            canvas.fill_rect(ox, 8, 16, 2, [96, 62, 34, 255]);
            if col == 0 {
                canvas.fill_rect(ox + 2, 10, 4, 6, [126, 82, 46, 255]);
            } else if col == 2 {
                canvas.fill_rect(ox + 10, 10, 4, 6, [126, 82, 46, 255]);
            }
        }
        // Bottom row: legs
        canvas.fill_rect(2, 18, 4, 16, [118, 76, 42, 255]);
        canvas.fill_rect(46, 18, 4, 16, [118, 76, 42, 255]);
        canvas.into_texture()
    }

    pub fn generate_chair_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(18, 36);
        // Backrest (row 0)
        canvas.fill_rect(3, 2, 4, 14, [154, 104, 58, 255]);
        canvas.stroke_rect(3, 2, 4, 14, [92, 58, 30, 255]);
        // Seat & legs (row 1)
        canvas.fill_rect(3, 18, 11, 5, [166, 114, 66, 255]);
        canvas.fill_rect(3, 23, 3, 11, [116, 74, 40, 255]);
        canvas.fill_rect(11, 23, 3, 11, [116, 74, 40, 255]);
        canvas.into_texture()
    }

    pub fn generate_anvil_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 18);
        // Left cell (horn + top)
        canvas.fill_rect(2, 4, 14, 5, [142, 150, 162, 255]);
        canvas.fill_rect(2, 4, 14, 2, [186, 194, 206, 255]);
        canvas.fill_rect(8, 9, 8, 4, [104, 112, 124, 255]);
        canvas.fill_rect(4, 13, 12, 3, [82, 88, 98, 255]);
        // Right cell (heel + base)
        canvas.fill_rect(18, 4, 14, 5, [142, 150, 162, 255]);
        canvas.fill_rect(18, 4, 14, 2, [186, 194, 206, 255]);
        canvas.fill_rect(18, 9, 8, 4, [104, 112, 124, 255]);
        canvas.fill_rect(18, 13, 12, 3, [82, 88, 98, 255]);
        canvas.into_texture()
    }

    pub fn generate_furnace_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(54, 36);
        for row in 0..2i32 {
            for col in 0..3i32 {
                let ox = col * 18;
                let oy = row * 18;
                canvas.fill_rect(ox, oy, 16, 16, [116, 118, 126, 255]);
                canvas.stroke_rect(ox, oy, 16, 16, [74, 76, 84, 255]);
                if row == 1 && col == 1 {
                    // Glowing firebox opening
                    canvas.fill_rect(ox + 2, oy + 2, 12, 12, [48, 28, 24, 255]);
                    canvas.fill_rect(ox + 3, oy + 6, 10, 8, [238, 114, 32, 255]);
                    canvas.fill_rect(ox + 5, oy + 8, 6, 5, [255, 224, 92, 255]);
                } else if row == 0 && col == 1 {
                    // Chimney crest
                    canvas.fill_rect(ox + 3, oy + 2, 10, 4, [92, 96, 104, 255]);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_workbench_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 18);
        for col in 0..2i32 {
            let ox = col * 18;
            canvas.fill_rect(ox, 2, 16, 5, [168, 118, 70, 255]);
            canvas.fill_rect(ox, 2, 16, 2, [202, 148, 92, 255]);
            canvas.fill_rect(ox, 7, 16, 2, [96, 62, 34, 255]);
        }
        canvas.fill_rect(2, 9, 4, 7, [122, 80, 44, 255]);
        canvas.fill_rect(28, 9, 4, 7, [122, 80, 44, 255]);
        canvas.into_texture()
    }

    pub fn generate_platform_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(288, 18);
        for col in 0..16i32 {
            let ox = col * 18;
            canvas.fill_rect(ox, 0, 16, 7, [162, 112, 66, 255]);
            canvas.fill_rect(ox, 0, 16, 2, [198, 146, 92, 255]);
            canvas.fill_rect(ox, 6, 16, 2, [96, 62, 34, 255]);
            canvas.fill_rect(ox + 2, 2, 2, 4, [132, 88, 48, 255]);
            canvas.fill_rect(ox + 12, 2, 2, 4, [132, 88, 48, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_chest_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 36);
        for row in 0..2i32 {
            for col in 0..2i32 {
                let ox = col * 18;
                let oy = row * 18;
                let top_pad = if row == 0 { 2 } else { 0 };
                canvas.fill_rect(ox, oy + top_pad, 16, 16 - top_pad, [162, 108, 56, 255]);
                canvas.stroke_rect(ox, oy + top_pad, 16, 16 - top_pad, [88, 54, 26, 255]);
                // Gold bands
                canvas.fill_rect(ox + 1, oy + top_pad + 1, 14, 2, [224, 184, 76, 255]);
                if row == 0 && col == 0 {
                    canvas.fill_rect(ox + 13, oy + 12, 3, 4, [242, 206, 88, 255]);
                } else if row == 0 && col == 1 {
                    canvas.fill_rect(ox, oy + 12, 3, 4, [242, 206, 88, 255]);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_demon_altar_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(108, 36);
        // Left 3x2 (0..54): Corruption Demon Altar with glowing violet spikes
        for row in 0..2i32 {
            for col in 0..3i32 {
                let ox = col * 18;
                let oy = row * 18;
                let top = if row == 0 { 4 } else { 0 };
                canvas.fill_rect(ox + 1, oy + top, 14, 16 - top, [78, 52, 114, 255]);
                canvas.stroke_rect(ox + 1, oy + top, 14, 16 - top, [42, 24, 68, 255]);
                if row == 0 {
                    canvas.fill_rect(ox + 5, oy + 1, 4, 5, [148, 92, 224, 255]);
                    canvas.fill_rect(ox + 6, oy + 2, 2, 2, [212, 174, 255, 255]);
                } else {
                    canvas.fill_rect(ox + 3, oy + 6, 10, 4, [118, 74, 182, 255]);
                }
            }
        }
        // Right 3x2 (54..108): Crimson Altar with glowing golden eyes
        for row in 0..2i32 {
            for col in 0..3i32 {
                let ox = 54 + col * 18;
                let oy = row * 18;
                let top = if row == 0 { 4 } else { 0 };
                canvas.fill_rect(ox + 1, oy + top, 14, 16 - top, [146, 36, 48, 255]);
                canvas.stroke_rect(ox + 1, oy + top, 14, 16 - top, [76, 16, 24, 255]);
                if row == 0 {
                    canvas.fill_disc((ox + 8) as f32, (oy + 9) as f32, 3.2, [248, 212, 76, 255]);
                    canvas.set(ox + 8, oy + 9, [24, 18, 22, 255]);
                } else {
                    canvas.fill_rect(ox + 3, oy + 5, 10, 5, [186, 52, 62, 255]);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_shadow_orb_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(72, 36);
        // Left 2x2: Shadow Orb
        canvas.fill_disc(17.0, 17.0, 14.0, [52, 26, 84, 255]);
        canvas.fill_disc(17.0, 17.0, 11.5, [114, 62, 188, 255]);
        canvas.fill_disc(15.0, 14.0, 6.0, [196, 144, 255, 255]);
        canvas.fill_disc(13.0, 12.0, 2.6, [244, 228, 255, 255]);
        // Right 2x2: Crimson Heart
        canvas.fill_disc(48.0, 14.0, 7.5, [188, 34, 52, 255]);
        canvas.fill_disc(58.0, 14.0, 7.5, [188, 34, 52, 255]);
        canvas.fill_disc(53.0, 21.0, 9.0, [168, 26, 44, 255]);
        canvas.fill_disc(48.0, 12.0, 3.0, [255, 152, 162, 255]);
        canvas.into_texture()
    }

    pub fn generate_mythril_anvil_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(72, 18);
        let styles = [
            (0i32, [64, 178, 152], [138, 242, 214], [34, 98, 86]),
            (36i32, [214, 92, 174], [255, 166, 224], [118, 42, 92]),
        ];
        for (base_x, main, hi, dk) in styles {
            for col in 0..2i32 {
                let ox = base_x + col * 18;
                canvas.fill_rect(ox + 1, 4, 14, 5, shade(main, 0, 255));
                canvas.fill_rect(ox + 1, 4, 14, 2, shade(hi, 0, 255));
                canvas.fill_rect(ox + 4, 9, 8, 4, shade(dk, 12, 255));
                canvas.fill_rect(ox + 2, 13, 12, 3, shade(dk, 0, 255));
            }
        }
        canvas.into_texture()
    }

    pub fn generate_pressure_plate_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(18, 126);
        let colors: [[u8; 3]; 7] = [
            [212, 54, 54],
            [62, 178, 76],
            [146, 152, 164],
            [154, 106, 64],
            [64, 128, 226],
            [236, 198, 56],
            [234, 128, 42],
        ];
        for (row, &rgb) in colors.iter().enumerate() {
            let oy = (row as i32) * 18;
            canvas.fill_rect(1, oy + 12, 14, 4, shade(rgb, -24, 255));
            canvas.fill_rect(2, oy + 11, 12, 3, shade(rgb, 12, 255));
            canvas.fill_rect(3, oy + 11, 10, 1, shade(rgb, 36, 255));
        }
        canvas.into_texture()
    }

    pub fn generate_switch_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 36);
        for row in 0..2i32 {
            for col in 0..2i32 {
                let ox = col * 18;
                let oy = row * 18;
                // Backing plate
                canvas.fill_rect(ox + 3, oy + 4, 10, 10, [118, 124, 136, 255]);
                canvas.stroke_rect(ox + 3, oy + 4, 10, 10, [58, 62, 72, 255]);
                // Lever tilted left (col 0) or right (col 1)
                let tip_x = if col == 0 { ox + 4 } else { ox + 12 };
                canvas.draw_line(ox + 8, oy + 10, tip_x, oy + 4, 1, [74, 52, 34, 255]);
                let tip_color = if col == 0 {
                    [204, 56, 56, 255]
                } else {
                    [78, 224, 96, 255]
                };
                canvas.fill_rect(tip_x - 1, oy + 3, 3, 3, tip_color);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_dart_trap_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 108);
        let body_colors: [[u8; 3]; 6] = [
            [118, 122, 130],
            [132, 82, 38],
            [144, 68, 42],
            [116, 86, 46],
            [128, 76, 34],
            [102, 108, 118],
        ];
        for (row, &rgb) in body_colors.iter().enumerate() {
            let oy = (row as i32) * 18;
            for col in 0..2i32 {
                let ox = col * 18;
                canvas.fill_rect(ox, oy, 16, 16, shade(rgb, 0, 255));
                canvas.stroke_rect(ox, oy, 16, 16, shade(rgb, -36, 255));
                // Carved face & aperture (left-facing col 0, right-facing col 1)
                let port_x = if col == 0 { ox + 1 } else { ox + 10 };
                canvas.fill_rect(port_x, oy + 5, 5, 6, [24, 22, 28, 255]);
                canvas.fill_rect(port_x + 1, oy + 6, 3, 4, [62, 186, 82, 255]);
                canvas.fill_rect(ox + 5, oy + 3, 6, 2, shade(rgb, 24, 255));
            }
        }
        canvas.into_texture()
    }

    pub fn generate_pump_tile_sheet(inlet: bool) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 36);
        let accent = if inlet {
            [62, 168, 242]
        } else {
            [244, 154, 46]
        };
        for row in 0..2i32 {
            for col in 0..2i32 {
                let ox = col * 18;
                let oy = row * 18;
                canvas.fill_rect(ox + 1, oy + 1, 14, 14, [154, 106, 68, 255]);
                canvas.stroke_rect(ox + 1, oy + 1, 14, 14, [82, 52, 32, 255]);
                canvas.fill_rect(ox + 3, oy + 3, 10, 10, [96, 102, 114, 255]);
                canvas.fill_rect(ox + 5, oy + 5, 6, 6, shade(accent, 0, 255));
            }
        }
        // Central directional pipe arrow
        if inlet {
            canvas.draw_line(17, 7, 17, 26, 1, shade(accent, 34, 255));
            canvas.draw_line(12, 21, 17, 26, 1, shade(accent, 34, 255));
            canvas.draw_line(22, 21, 17, 26, 1, shade(accent, 34, 255));
        } else {
            canvas.draw_line(17, 26, 17, 7, 1, shade(accent, 34, 255));
            canvas.draw_line(12, 12, 17, 7, 1, shade(accent, 34, 255));
            canvas.draw_line(22, 12, 17, 7, 1, shade(accent, 34, 255));
        }
        canvas.into_texture()
    }

    pub fn generate_timer_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(90, 36);
        let faces: [[u8; 3]; 5] = [
            [216, 178, 68],
            [188, 196, 210],
            [208, 128, 72],
            [92, 186, 152],
            [162, 116, 224],
        ];
        for (col, &face) in faces.iter().enumerate() {
            let ox = (col as i32) * 18;
            for row in 0..2i32 {
                let oy = row * 18;
                canvas.fill_rect(ox + 2, oy + 2, 12, 12, shade(face, -18, 255));
                canvas.stroke_rect(ox + 2, oy + 2, 12, 12, [48, 42, 38, 255]);
                canvas.fill_rect(ox + 4, oy + 4, 8, 8, [238, 234, 220, 255]);
                // Clock hand
                canvas.draw_line(ox + 8, oy + 8, ox + 8, oy + 5, 0, [36, 36, 44, 255]);
                canvas.draw_line(ox + 8, oy + 8, ox + 10, oy + 8, 0, [36, 36, 44, 255]);
                // Active indicator lamp on bottom row
                let led = if row == 1 {
                    [72, 248, 96, 255]
                } else {
                    [116, 44, 44, 255]
                };
                canvas.fill_rect(ox + 6, oy + 12, 4, 2, led);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_teleporter_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(54, 18);
        for col in 0..3i32 {
            let ox = col * 18;
            canvas.fill_rect(ox, 8, 16, 8, [186, 146, 56, 255]);
            canvas.stroke_rect(ox, 8, 16, 8, [96, 70, 24, 255]);
            // Glowing cyan teleport emitter strip
            canvas.fill_rect(ox + 1, 5, 14, 3, [64, 218, 248, 255]);
            canvas.fill_rect(ox + 2, 6, 12, 1, [206, 250, 255, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_lihzahrd_altar_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(54, 36);
        for row in 0..2i32 {
            for col in 0..3i32 {
                let ox = col * 18;
                let oy = row * 18;
                let pad_y = if row == 0 { 3 } else { 0 };
                canvas.fill_rect(ox + 1, oy + pad_y, 14, 16 - pad_y, [156, 98, 38, 255]);
                canvas.stroke_rect(ox + 1, oy + pad_y, 14, 16 - pad_y, [78, 44, 16, 255]);
                canvas.fill_rect(ox + 3, oy + pad_y + 2, 10, 2, [224, 178, 66, 255]);
                if col == 1 {
                    // Glowing solar core slot
                    canvas.fill_rect(ox + 4, oy + 5, 8, 8, [255, 194, 48, 255]);
                    canvas.fill_rect(ox + 6, oy + 7, 4, 4, [255, 246, 184, 255]);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_plantera_bulb_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(36, 36);
        // Emerald leafy cup
        canvas.fill_disc(17.0, 24.0, 12.0, [36, 118, 48, 255]);
        canvas.fill_disc(10.0, 22.0, 7.0, [58, 162, 62, 255]);
        canvas.fill_disc(24.0, 22.0, 7.0, [58, 162, 62, 255]);
        // Radiant hot-pink blossom bulb
        canvas.fill_disc(17.0, 15.0, 10.5, [218, 48, 154, 255]);
        canvas.fill_disc(17.0, 14.0, 7.2, [252, 116, 206, 255]);
        canvas.fill_disc(15.0, 11.0, 3.2, [255, 214, 242, 255]);
        canvas.into_texture()
    }

    pub fn generate_ancient_manipulator_sheet() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(54, 54);
        // Ornate cosmic stone base (bottom row)
        for col in 0..3i32 {
            let ox = col * 18;
            canvas.fill_rect(ox + 1, 38, 14, 14, [66, 74, 98, 255]);
            canvas.stroke_rect(ox + 1, 38, 14, 14, [34, 38, 56, 255]);
            canvas.fill_rect(ox + 3, 40, 10, 3, [216, 182, 74, 255]);
        }
        // Floating lunar energy ring & four quadrant gems
        canvas.fill_disc(26.0, 22.0, 16.0, [36, 52, 86, 225]);
        canvas.fill_disc(26.0, 22.0, 12.0, [18, 26, 46, 245]);
        canvas.fill_disc(26.0, 22.0, 6.5, [104, 232, 255, 255]);
        canvas.fill_disc(26.0, 22.0, 3.2, [238, 252, 255, 255]);
        // Vortex, Nebula, Solar, Stardust quadrant nodes
        canvas.fill_disc(14.0, 22.0, 3.5, [64, 236, 208, 255]);
        canvas.fill_disc(38.0, 22.0, 3.5, [242, 96, 236, 255]);
        canvas.fill_disc(26.0, 10.0, 3.5, [255, 162, 48, 255]);
        canvas.fill_disc(26.0, 34.0, 3.5, [108, 212, 255, 255]);
        canvas.into_texture()
    }

    pub fn generate_wall_sheet(kind: WallKind) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(468, 180);
        let (base, mortar, hi, seed) = match kind {
            WallKind::Stone => ([88, 94, 104], [58, 62, 72], [108, 114, 126], 111),
            WallKind::Dirt => ([98, 68, 44], [72, 48, 30], [116, 82, 54], 222),
            WallKind::Wood => ([118, 82, 50], [78, 52, 30], [138, 98, 62], 444),
            WallKind::DungeonBlue => ([46, 58, 86], [28, 36, 56], [64, 80, 114], 707),
            WallKind::DungeonGreen => ([42, 72, 58], [24, 46, 36], [58, 96, 78], 808),
            WallKind::DungeonPink => ([88, 48, 76], [56, 28, 48], [114, 66, 98], 909),
            WallKind::Obsidian => ([42, 36, 66], [22, 18, 40], [68, 58, 102], 1414),
            WallKind::Lihzahrd => ([96, 56, 26], [58, 32, 14], [128, 78, 38], 8787),
        };

        for row in 0..5u32 {
            for col in 0..13u32 {
                let ox = (col * 36) as i32;
                let oy = (row * 36) as i32;
                let cell_seed = seed + col * 17 + row * 53;
                for ly in 0..36u32 {
                    for lx in 0..36u32 {
                        let h = hash_u32(lx, ly, cell_seed);
                        let (rgb, delta) = match kind {
                            WallKind::Stone
                            | WallKind::DungeonBlue
                            | WallKind::DungeonGreen
                            | WallKind::DungeonPink
                            | WallKind::Obsidian
                            | WallKind::Lihzahrd => {
                                let brick_row = ly / 8;
                                let offset = (brick_row % 2) * 8;
                                let is_mortar =
                                    ly.is_multiple_of(8) || (lx + offset).is_multiple_of(16);
                                if is_mortar {
                                    (mortar, -4)
                                } else if ly % 8 == 1 {
                                    (hi, 4)
                                } else {
                                    (base, ((h % 13) as i16) - 6)
                                }
                            }
                            WallKind::Dirt => {
                                let rgb = if h.is_multiple_of(7) {
                                    mortar
                                } else if h.is_multiple_of(9) {
                                    hi
                                } else {
                                    base
                                };
                                (rgb, ((h >> 6) % 13) as i16 - 6)
                            }
                            WallKind::Wood => {
                                if lx.is_multiple_of(8) {
                                    (mortar, -5)
                                } else if lx % 8 == 1 {
                                    (hi, 6)
                                } else if (ly + (lx / 8) * 11).is_multiple_of(16) {
                                    (mortar, -3)
                                } else {
                                    (base, ((h % 11) as i16) - 5)
                                }
                            }
                        };
                        canvas.set(ox + lx as i32, oy + ly as i32, shade(rgb, delta, 255));
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_sky_gradient() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(64, 256);
        let zenith = [54, 128, 224];
        let mid = [114, 186, 246];
        let horizon = [196, 232, 254];
        for y in 0..256u32 {
            let t = y as f32 / 255.0;
            let rgb = if t < 0.55 {
                lerp_rgb(zenith, mid, t / 0.55)
            } else {
                lerp_rgb(mid, horizon, (t - 0.55) / 0.45)
            };
            for x in 0..64u32 {
                canvas.set(x as i32, y as i32, [rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_mountain_layer(cfg: RidgeLayer) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(cfg.width, cfg.height);
        let w = cfg.width as f32;
        let h = cfg.height as f32;

        // Precompute periodic ridge height so horizontal parallax wraps seamlessly
        let mut ridge = vec![0u32; cfg.width as usize];
        for (x, slot) in ridge.iter_mut().enumerate() {
            let u = x as f32 / w;
            let phase = cfg.seed as f32 * 0.73;
            let wave = 0.50 * (TAU * u * 2.0 + phase).sin()
                + 0.28 * (TAU * u * 5.0 + phase * 1.7).cos()
                + 0.14 * (TAU * u * 9.0 - phase * 0.9).sin()
                + 0.08 * (TAU * u * 17.0 + phase * 2.3).cos();
            let y_f = h * (cfg.base_ratio - cfg.amp_ratio * wave);
            *slot = y_f.clamp(12.0, h - 16.0) as u32;
        }

        for x in 0..cfg.width {
            let top_y = ridge[x as usize];
            for y in top_y..cfg.height {
                let depth = (y - top_y) as f32 / (cfg.height - top_y).max(1) as f32;
                let mut rgb = lerp_rgb(cfg.top_rgb, cfg.bottom_rgb, depth);
                if cfg.snow_caps && y - top_y < 14 && top_y < (cfg.height as f32 * 0.36) as u32 {
                    let snow_mix = 1.0 - (y - top_y) as f32 / 14.0;
                    rgb = lerp_rgb(rgb, [224, 236, 248], snow_mix * 0.85);
                }
                let grain = (hash_u32(x, y, cfg.seed) % 9) as i16 - 4;
                canvas.set(x as i32, y as i32, shade(rgb, grain, 255));
            }

            // Stylized evergreen pine silhouettes along the crest for forest layers
            if cfg.trees && x % 14 == 7 {
                let tree_h = 14 + (hash_u32(x, cfg.seed, 99) % 10) as i32;
                let base_y = top_y as i32 + 2;
                let pine = shade(cfg.top_rgb, -14, 255);
                for ty in 0..tree_h {
                    let half_w = ((ty * 5) / tree_h.max(1)).max(0);
                    for dx in -half_w..=half_w {
                        let px = (x as i32 + dx).rem_euclid(cfg.width as i32);
                        canvas.set(px, base_y - tree_h + ty, pine);
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_cloud(width: u32, height: u32, seed: u32) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(width, height);
        let wf = width as f32;
        let hf = height as f32;
        let puffs = [
            (0.24, 0.62, 0.20),
            (0.40, 0.44, 0.26),
            (0.58, 0.42, 0.25),
            (0.75, 0.58, 0.20),
            (0.50, 0.58, 0.24),
        ];
        // Soft underside shadow
        for &(px, py, pr) in &puffs {
            canvas.fill_disc(
                wf * px,
                hf * (py + 0.08),
                hf * pr * 1.15,
                [194, 212, 234, 225],
            );
        }
        // Main cloud body
        for &(px, py, pr) in &puffs {
            let jitter = ((hash_u32((px * 100.0) as u32, seed, 3) % 7) as f32 - 3.0) * 0.01;
            canvas.fill_disc(
                wf * (px + jitter),
                hf * py,
                hf * pr * 1.1,
                [242, 246, 252, 248],
            );
        }
        // Sunlit ivory top puffs
        for &(px, py, pr) in &puffs[1..3] {
            canvas.fill_disc(
                wf * px,
                hf * (py - 0.08),
                hf * pr * 0.78,
                [255, 255, 255, 255],
            );
        }
        canvas.into_texture()
    }

    pub fn generate_sun() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(64, 64);
        let c = 32.0_f32;
        for y in 0..64i32 {
            for x in 0..64i32 {
                let dx = (x as f32 + 0.5) - c;
                let dy = (y as f32 + 0.5) - c;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > 31.0 {
                    continue;
                }
                if dist <= 13.0 {
                    canvas.set(x, y, [255, 252, 222, 255]);
                } else if dist <= 19.5 {
                    let t = (dist - 13.0) / 6.5;
                    let rgb = lerp_rgb([255, 242, 160], [255, 198, 56], t);
                    canvas.set(x, y, [rgb[0], rgb[1], rgb[2], 255]);
                } else {
                    let t = ((dist - 19.5) / 11.5).clamp(0.0, 1.0);
                    let alpha = ((1.0 - t) * (1.0 - t) * 180.0).round() as u8;
                    canvas.set(x, y, [255, 206, 78, alpha]);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_moon() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(50, 50);
        let c = 25.0_f32;
        for y in 0..50i32 {
            for x in 0..50i32 {
                let dx = (x as f32 + 0.5) - c;
                let dy = (y as f32 + 0.5) - c;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > 24.0 {
                    continue;
                }
                if dist <= 19.5 {
                    let light = (1.0 - ((dx + 5.0).hypot(dy + 5.0) / 30.0)).clamp(0.0, 1.0);
                    let rgb = lerp_rgb([182, 194, 218], [244, 248, 255], light);
                    canvas.set(x, y, [rgb[0], rgb[1], rgb[2], 255]);
                } else {
                    let t = ((dist - 19.5) / 4.5).clamp(0.0, 1.0);
                    let alpha = ((1.0 - t) * 110.0).round() as u8;
                    canvas.set(x, y, [202, 218, 248, alpha]);
                }
            }
        }
        // Soft lunar maria craters
        canvas.fill_disc(19.0, 20.0, 4.2, [156, 168, 194, 150]);
        canvas.fill_disc(30.0, 28.0, 3.4, [152, 164, 190, 140]);
        canvas.fill_disc(26.0, 16.0, 2.5, [164, 176, 202, 130]);
        canvas.into_texture()
    }

    fn logo_glyph(ch: char) -> [u8; 7] {
        match ch {
            'H' => [
                0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
            ],
            'O' => [
                0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
            ],
            'R' => [
                0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
            ],
            'I' => [
                0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111,
            ],
            'Z' => [
                0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
            ],
            'N' => [
                0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
            ],
            'T' => [
                0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
            ],
            '-' => [
                0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
            ],
            _ => [0; 7],
        }
    }

    pub fn generate_horizon_logo() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(360, 104);
        // Subtle banner backing plaque with emerald-gold trim
        canvas.fill_rect(12, 12, 336, 80, [20, 32, 54, 215]);
        canvas.stroke_rect(12, 12, 336, 80, [238, 198, 86, 255]);
        canvas.stroke_rect(15, 15, 330, 74, [66, 184, 134, 235]);
        // Horizon accent rule beneath emblem lettering
        canvas.fill_rect(30, 76, 300, 4, [64, 186, 136, 255]);
        canvas.fill_rect(30, 76, 300, 1, [168, 242, 206, 255]);

        let text = "HORIZON-T";
        let scale = 6i32;
        let char_step = 6 * scale;
        let total_w = (text.len() as i32) * char_step - scale;
        let start_x = (360 - total_w) / 2;
        let start_y = 24;

        for (idx, ch) in text.chars().enumerate() {
            let glyph = logo_glyph(ch);
            let gx = start_x + (idx as i32) * char_step;
            for (row, &bits) in glyph.iter().enumerate() {
                let row_t = row as f32 / 6.0;
                let fill_rgb = if ch == 'T' {
                    lerp_rgb([138, 246, 196], [42, 168, 118], row_t)
                } else {
                    lerp_rgb([255, 244, 178], [228, 148, 38], row_t)
                };
                for col in 0..5u32 {
                    if (bits >> (4 - col)) & 1 == 1 {
                        let px = gx + (col as i32) * scale;
                        let py = start_y + (row as i32) * scale;
                        // Drop shadow
                        canvas.fill_rect(px + 2, py + 2, scale, scale, [10, 16, 28, 230]);
                        // Main beveled pixel block
                        canvas.fill_rect(
                            px,
                            py,
                            scale,
                            scale,
                            [fill_rgb[0], fill_rgb[1], fill_rgb[2], 255],
                        );
                        canvas.fill_rect(px, py, scale, 1, shade(fill_rgb, 28, 255));
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_inventory_slot(fill: [u8; 3], border: [u8; 3]) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(52, 52);
        for y in 0..52i32 {
            for x in 0..52i32 {
                // Rounded 4px corner clip
                let cx = if x < 4 {
                    4 - x
                } else if x > 47 {
                    x - 47
                } else {
                    0
                };
                let cy = if y < 4 {
                    4 - y
                } else if y > 47 {
                    y - 47
                } else {
                    0
                };
                if cx + cy > 5 {
                    continue;
                }
                let is_outer = x <= 1 || x >= 50 || y <= 1 || y >= 50 || cx + cy >= 4;
                let is_inner_rim = x == 2 || x == 49 || y == 2 || y == 49;
                if is_outer {
                    canvas.set(x, y, shade(border, -20, 240));
                } else if is_inner_rim {
                    let delta = if y == 2 || x == 2 { 24 } else { -18 };
                    canvas.set(x, y, shade(border, delta, 245));
                } else {
                    let grad = ((y as f32 / 51.0) * -22.0) as i16;
                    canvas.set(x, y, shade(fill, grad, 215));
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_minimap_frame() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(160, 160);
        let gold = [226, 184, 78];
        let dark = [112, 82, 30];
        let hi = [252, 232, 146];
        for i in 0..8i32 {
            let color = if i == 0 || i == 7 {
                shade(dark, 0, 255)
            } else if i <= 2 {
                shade(hi, 0, 255)
            } else {
                shade(gold, -((i - 3) * 8) as i16, 255)
            };
            canvas.stroke_rect(i, i, 160 - i * 2, 160 - i * 2, color);
        }
        canvas.into_texture()
    }

    pub fn generate_heart(golden: bool) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(22, 22);
        let (fill, hi, outline) = if golden {
            ([242, 196, 46], [255, 246, 164], [132, 86, 16])
        } else {
            ([220, 38, 56], [255, 162, 172], [110, 16, 28])
        };

        let in_heart = |x: f32, y: f32| -> bool {
            let nx = (x - 11.0) / 7.6;
            let ny = (10.5 - y) / 7.4;
            let a = nx * nx + ny * ny - 1.0;
            a * a * a - nx * nx * ny * ny * ny <= 0.0
        };

        for y in 0..22i32 {
            for x in 0..22i32 {
                if !in_heart(x as f32 + 0.5, y as f32 + 0.5) {
                    continue;
                }
                let border = !in_heart(x as f32 - 0.5, y as f32 + 0.5)
                    || !in_heart(x as f32 + 1.5, y as f32 + 0.5)
                    || !in_heart(x as f32 + 0.5, y as f32 - 0.5)
                    || !in_heart(x as f32 + 0.5, y as f32 + 1.5);
                if border {
                    canvas.set(x, y, [outline[0], outline[1], outline[2], 255]);
                } else {
                    let shade_delta = ((11 - y) * 3) as i16;
                    canvas.set(x, y, shade(fill, shade_delta, 255));
                }
            }
        }
        canvas.fill_rect(6, 6, 3, 2, [hi[0], hi[1], hi[2], 255]);
        canvas.set(6, 8, [hi[0], hi[1], hi[2], 255]);
        canvas.into_texture()
    }

    pub fn generate_mana_star() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(22, 22);
        let cx = 11.0_f32;
        let cy = 11.0_f32;
        for y in 0..22i32 {
            for x in 0..22i32 {
                let dx = (x as f32 + 0.5) - cx;
                let dy = (y as f32 + 0.5) - cy;
                let angle = dy.atan2(dx) + std::f32::consts::FRAC_PI_2;
                let sector = (angle.rem_euclid(TAU / 5.0) - TAU / 10.0).abs();
                let t = sector / (TAU / 10.0);
                let limit = 9.8 * (1.0 - t) + 4.2 * t;
                let dist = dx.hypot(dy);
                if dist <= limit {
                    let rgba = if dist > limit - 1.3 {
                        [24, 52, 134, 255]
                    } else if dist < 3.6 {
                        [188, 240, 255, 255]
                    } else {
                        let rgb = lerp_rgb([96, 186, 255], [46, 110, 232], dist / limit);
                        [rgb[0], rgb[1], rgb[2], 255]
                    };
                    canvas.set(x, y, rgba);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_item_icon(kind: ItemKind) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(32, 32);
        let copper = [212, 128, 72, 255];
        let copper_hi = [248, 186, 126, 255];
        let copper_dk = [132, 68, 34, 255];
        let wood = [142, 92, 50, 255];
        let wood_dk = [88, 54, 28, 255];

        match kind {
            ItemKind::Sword | ItemKind::Broadsword => {
                let thick = if matches!(kind, ItemKind::Broadsword) {
                    2
                } else {
                    1
                };
                canvas.draw_line(5, 26, 11, 20, 1, wood_dk);
                canvas.draw_line(6, 25, 11, 20, 0, wood);
                canvas.draw_line(8, 17, 14, 23, 1, copper_dk);
                canvas.draw_line(9, 17, 14, 22, 0, copper_hi);
                canvas.draw_line(12, 19, 26, 5, thick, copper_dk);
                canvas.draw_line(12, 18, 25, 5, (thick - 1).max(0), copper);
                canvas.draw_line(13, 17, 25, 5, 0, copper_hi);
            }
            ItemKind::Pickaxe => {
                canvas.draw_line(6, 26, 22, 10, 1, wood_dk);
                canvas.draw_line(7, 25, 22, 10, 0, wood);
                canvas.draw_line(12, 6, 22, 9, 2, copper_dk);
                canvas.draw_line(22, 9, 26, 19, 2, copper_dk);
                canvas.draw_line(13, 6, 22, 9, 1, copper);
                canvas.draw_line(22, 9, 25, 18, 1, copper);
                canvas.draw_line(14, 6, 22, 8, 0, copper_hi);
            }
            ItemKind::Axe => {
                canvas.draw_line(6, 26, 22, 10, 1, wood_dk);
                canvas.draw_line(7, 25, 22, 10, 0, wood);
                canvas.fill_rect(15, 6, 10, 10, copper_dk);
                canvas.fill_rect(16, 7, 8, 8, copper);
                canvas.fill_rect(16, 7, 3, 7, copper_hi);
            }
            ItemKind::Pwnhammer => {
                // Radiant hallowed warhammer
                canvas.draw_line(6, 26, 20, 12, 1, [122, 88, 26, 255]);
                canvas.draw_line(7, 25, 20, 12, 0, [218, 176, 62, 255]);
                canvas.draw_line(13, 6, 26, 19, 3, [146, 102, 24, 255]);
                canvas.draw_line(14, 7, 25, 18, 2, [242, 204, 74, 255]);
                canvas.draw_line(15, 7, 25, 17, 0, [255, 248, 188, 255]);
                canvas.fill_disc(19.5, 12.5, 2.5, [238, 72, 118, 255]);
            }
            ItemKind::Bow => {
                canvas.draw_line(11, 5, 19, 9, 1, wood_dk);
                canvas.draw_line(19, 9, 22, 16, 1, wood_dk);
                canvas.draw_line(22, 16, 19, 23, 1, wood_dk);
                canvas.draw_line(19, 23, 11, 27, 1, wood_dk);
                canvas.draw_line(12, 6, 19, 10, 0, wood);
                canvas.draw_line(19, 10, 21, 16, 0, wood);
                canvas.draw_line(21, 16, 19, 22, 0, wood);
                canvas.draw_line(19, 22, 12, 26, 0, wood);
                canvas.draw_line(11, 6, 11, 26, 0, [226, 224, 214, 230]);
            }
            ItemKind::Arrow => {
                canvas.draw_line(6, 25, 24, 7, 1, wood_dk);
                canvas.draw_line(7, 24, 23, 8, 0, wood);
                // Steel arrowhead
                canvas.draw_line(21, 6, 26, 6, 1, [168, 178, 192, 255]);
                canvas.draw_line(25, 6, 25, 11, 1, [168, 178, 192, 255]);
                canvas.set(25, 6, [242, 248, 255, 255]);
                // White fletching
                canvas.draw_line(5, 22, 9, 22, 0, [242, 244, 248, 255]);
                canvas.draw_line(9, 23, 9, 27, 0, [242, 244, 248, 255]);
            }
            ItemKind::Torch => {
                canvas.fill_rect(14, 13, 4, 15, wood_dk);
                canvas.fill_rect(15, 13, 2, 14, wood);
                canvas.fill_disc(16.0, 10.0, 4.5, [246, 144, 34, 255]);
                canvas.fill_disc(16.0, 9.0, 2.5, [255, 236, 132, 255]);
            }
            ItemKind::Potion { liquid, hi, ornate } => {
                canvas.fill_rect(13, 5, 6, 3, wood);
                canvas.fill_rect(14, 8, 4, 4, [206, 226, 240, 220]);
                if ornate {
                    canvas.fill_rect(12, 11, 8, 2, [238, 198, 68, 255]);
                }
                canvas.fill_disc(16.0, 19.5, 7.6, shade(liquid, -42, 255));
                canvas.fill_disc(16.0, 19.5, 6.4, shade(liquid, 0, 255));
                canvas.fill_disc(13.5, 17.0, 2.4, shade(hi, 0, 255));
            }
            ItemKind::Coin { base, hi, dk } => {
                canvas.fill_disc(16.0, 16.0, 9.5, shade(dk, 0, 255));
                canvas.fill_disc(16.0, 16.0, 7.8, shade(base, 0, 255));
                canvas.fill_disc(15.0, 15.0, 5.2, shade(hi, -14, 255));
                canvas.fill_rect(15, 11, 2, 10, shade(dk, 10, 255));
                canvas.fill_rect(12, 11, 2, 2, shade(hi, 18, 255));
            }
            ItemKind::Wrench(rgb) => {
                canvas.draw_line(7, 25, 20, 12, 2, shade(rgb, -48, 255));
                canvas.draw_line(7, 25, 20, 12, 1, shade(rgb, 0, 255));
                canvas.draw_line(8, 24, 19, 13, 0, shade(rgb, 34, 255));
                // Open C-jaw head
                canvas.fill_disc(22.0, 10.0, 5.5, shade(rgb, -36, 255));
                canvas.fill_disc(22.0, 10.0, 4.2, shade(rgb, 14, 255));
                canvas.fill_rect(22, 5, 5, 5, [0, 0, 0, 0]);
            }
            ItemKind::WireCutter => {
                // Red insulated handles
                canvas.draw_line(7, 25, 15, 17, 1, [168, 36, 42, 255]);
                canvas.draw_line(14, 27, 17, 18, 1, [168, 36, 42, 255]);
                // Steel jaws
                canvas.draw_line(16, 17, 24, 7, 1, [176, 184, 196, 255]);
                canvas.draw_line(17, 18, 26, 12, 1, [142, 150, 162, 255]);
                canvas.fill_disc(16.0, 17.5, 2.2, [82, 88, 98, 255]);
            }
            ItemKind::Wire => {
                canvas.fill_disc(16.0, 16.0, 10.0, [142, 32, 32, 255]);
                canvas.fill_disc(16.0, 16.0, 8.2, [218, 52, 48, 255]);
                canvas.fill_rect(13, 13, 6, 6, [0, 0, 0, 0]);
                canvas.draw_line(22, 21, 27, 26, 1, [236, 98, 66, 255]);
            }
            ItemKind::Actuator => {
                canvas.fill_rect(7, 7, 18, 18, [68, 76, 90, 255]);
                canvas.stroke_rect(7, 7, 18, 18, [34, 38, 48, 255]);
                canvas.fill_rect(10, 10, 12, 12, [118, 128, 144, 255]);
                canvas.fill_rect(13, 13, 6, 6, [72, 218, 248, 255]);
                canvas.fill_rect(14, 4, 4, 4, [186, 194, 206, 255]);
                canvas.fill_rect(14, 24, 4, 4, [186, 194, 206, 255]);
            }
            ItemKind::Pump { accent, up } => {
                canvas.fill_rect(6, 7, 20, 18, [148, 102, 64, 255]);
                canvas.stroke_rect(6, 7, 20, 18, [74, 46, 26, 255]);
                canvas.fill_rect(9, 10, 14, 12, [92, 98, 110, 255]);
                let col = shade(accent, 14, 255);
                if up {
                    canvas.draw_line(16, 20, 16, 11, 1, col);
                    canvas.draw_line(12, 15, 16, 11, 1, col);
                    canvas.draw_line(20, 15, 16, 11, 1, col);
                } else {
                    canvas.draw_line(16, 11, 16, 20, 1, col);
                    canvas.draw_line(12, 16, 16, 20, 1, col);
                    canvas.draw_line(20, 16, 16, 20, 1, col);
                }
            }
            ItemKind::FishingRod { rod, accent } => {
                canvas.draw_line(6, 25, 23, 7, 1, shade(rod, -36, 255));
                canvas.draw_line(7, 24, 23, 7, 0, shade(rod, 12, 255));
                // Reel
                canvas.fill_disc(12.0, 22.0, 3.0, shade(accent, 0, 255));
                // Line & bobber hook
                canvas.draw_line(23, 7, 25, 22, 0, [222, 232, 244, 220]);
                canvas.fill_disc(25.0, 23.0, 2.5, [228, 52, 56, 255]);
            }
            ItemKind::Crate { body, trim, hi } => {
                canvas.fill_rect(5, 6, 22, 20, shade(body, 0, 255));
                canvas.stroke_rect(5, 6, 22, 20, shade(trim, -16, 255));
                canvas.stroke_rect(6, 7, 20, 18, shade(trim, 8, 255));
                canvas.draw_line(8, 23, 23, 8, 1, shade(trim, 0, 255));
                canvas.fill_rect(7, 7, 18, 2, shade(hi, 0, 255));
                canvas.fill_rect(14, 14, 4, 4, shade(hi, 12, 255));
            }
            ItemKind::VoodooDoll => {
                canvas.fill_disc(16.0, 9.5, 4.5, [212, 186, 144, 255]);
                canvas.fill_rect(13, 5, 6, 3, [122, 78, 42, 255]);
                canvas.set(14, 9, [28, 24, 30, 255]);
                canvas.set(18, 9, [28, 24, 30, 255]);
                // Green tunic torso & stitched limbs
                canvas.fill_rect(12, 14, 8, 9, [78, 134, 88, 255]);
                canvas.draw_line(7, 16, 25, 16, 1, [202, 174, 132, 255]);
                canvas.fill_rect(12, 23, 3, 5, [72, 82, 114, 255]);
                canvas.fill_rect(17, 23, 3, 5, [72, 82, 114, 255]);
            }
            ItemKind::MechEye => {
                canvas.fill_disc(16.0, 16.0, 10.0, [96, 104, 118, 255]);
                canvas.fill_disc(16.0, 16.0, 8.2, [196, 204, 218, 255]);
                canvas.fill_disc(16.0, 16.0, 4.5, [224, 42, 54, 255]);
                canvas.fill_disc(16.0, 16.0, 2.0, [86, 246, 118, 255]);
            }
            ItemKind::MechWorm => {
                for &(cx, cy) in &[(10.0, 21.0), (15.0, 16.0), (21.0, 11.0)] {
                    canvas.fill_disc(cx, cy, 5.2, [82, 90, 104, 255]);
                    canvas.fill_disc(cx, cy, 3.8, [164, 174, 190, 255]);
                    canvas.fill_disc(cx, cy, 1.8, [238, 48, 56, 255]);
                }
            }
            ItemKind::MechSkull => {
                canvas.fill_disc(16.0, 14.0, 8.5, [118, 126, 140, 255]);
                canvas.fill_disc(16.0, 13.5, 7.0, [192, 200, 214, 255]);
                canvas.fill_rect(11, 19, 10, 6, [154, 162, 176, 255]);
                canvas.fill_rect(11, 12, 3, 3, [236, 42, 48, 255]);
                canvas.fill_rect(18, 12, 3, 3, [236, 42, 48, 255]);
                canvas.fill_rect(13, 21, 2, 4, [52, 56, 66, 255]);
                canvas.fill_rect(17, 21, 2, 4, [52, 56, 66, 255]);
            }
            ItemKind::TempleKey => {
                canvas.fill_disc(11.0, 11.0, 6.0, [132, 78, 24, 255]);
                canvas.fill_disc(11.0, 11.0, 4.4, [232, 178, 56, 255]);
                canvas.fill_disc(11.0, 11.0, 1.8, [112, 64, 20, 255]);
                canvas.draw_line(14, 14, 25, 25, 1, [226, 172, 52, 255]);
                canvas.draw_line(21, 22, 24, 19, 1, [248, 214, 104, 255]);
                canvas.draw_line(24, 25, 27, 22, 1, [248, 214, 104, 255]);
            }
            ItemKind::PowerCell => {
                canvas.fill_rect(9, 6, 14, 20, [118, 72, 26, 255]);
                canvas.stroke_rect(9, 6, 14, 20, [64, 36, 14, 255]);
                canvas.fill_rect(11, 9, 10, 14, [252, 186, 44, 255]);
                canvas.fill_rect(13, 11, 6, 10, [255, 244, 168, 255]);
                canvas.fill_rect(12, 4, 8, 2, [216, 168, 58, 255]);
            }
            ItemKind::TruffleWorm => {
                canvas.draw_line(8, 22, 15, 14, 2, [42, 76, 188, 255]);
                canvas.draw_line(15, 14, 23, 18, 2, [64, 128, 248, 255]);
                canvas.fill_disc(23.0, 14.0, 4.5, [116, 192, 255, 255]);
                canvas.fill_disc(22.0, 13.0, 1.8, [224, 246, 255, 255]);
            }
            ItemKind::LunarFragment { core, edge } => {
                // Faceted floating celestial shard
                for y in 4..28i32 {
                    let dy = (y - 16).abs();
                    let half_w = ((12 - dy) * 8 / 12).max(1);
                    for x in (16 - half_w)..=(16 + half_w) {
                        let is_rim = x == 16 - half_w || x == 16 + half_w || dy >= 10;
                        let rgba = if is_rim {
                            shade(edge, -12, 255)
                        } else if x < 16 && y < 16 {
                            shade(core, 32, 255)
                        } else {
                            shade(core, 0, 255)
                        };
                        canvas.set(x, y, rgba);
                    }
                }
            }
            ItemKind::CelestialSigil => {
                canvas.fill_disc(16.0, 16.0, 11.0, [52, 62, 92, 255]);
                canvas.fill_disc(16.0, 16.0, 8.8, [212, 178, 72, 255]);
                canvas.fill_disc(16.0, 16.0, 5.5, [28, 38, 66, 255]);
                canvas.fill_disc(16.0, 16.0, 2.8, [126, 238, 255, 255]);
                canvas.fill_disc(16.0, 7.0, 2.2, [255, 164, 48, 255]);
                canvas.fill_disc(16.0, 25.0, 2.2, [108, 214, 255, 255]);
                canvas.fill_disc(7.0, 16.0, 2.2, [68, 236, 208, 255]);
                canvas.fill_disc(25.0, 16.0, 2.2, [244, 98, 236, 255]);
            }
            ItemKind::PrismaticLacewing => {
                // Radiant iridescent butterfly wings
                canvas.fill_disc(10.0, 12.0, 6.2, [255, 112, 198, 235]);
                canvas.fill_disc(22.0, 12.0, 6.2, [108, 224, 255, 235]);
                canvas.fill_disc(11.0, 20.0, 5.0, [255, 228, 96, 235]);
                canvas.fill_disc(21.0, 20.0, 5.0, [132, 248, 152, 235]);
                canvas.fill_rect(15, 9, 2, 14, [255, 252, 240, 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_player_vertical_sheet(layer: PlayerVerticalLayer, frames: u32) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(40, frames * 56);
        let white = [248, 248, 248, 255];
        let mid = [212, 212, 212, 255];
        let dark = [164, 164, 164, 255];

        for f in 0..frames {
            let oy = (f * 56) as i32;
            let bob = if f >= 6 && (f % 4 == 1 || f % 4 == 3) {
                -1
            } else {
                0
            };
            let stride = if f >= 6 {
                match (f - 6) % 4 {
                    0 => -2,
                    1 => 0,
                    2 => 2,
                    _ => 0,
                }
            } else {
                0
            };

            match layer {
                PlayerVerticalLayer::Head => {
                    canvas.fill_rect(14, oy + 10 + bob, 12, 12, white);
                    canvas.stroke_rect(14, oy + 10 + bob, 12, 12, mid);
                }
                PlayerVerticalLayer::EyeWhite => {
                    canvas.fill_rect(21, oy + 14 + bob, 3, 3, white);
                }
                PlayerVerticalLayer::EyePupil => {
                    canvas.fill_rect(22, oy + 15 + bob, 2, 2, white);
                }
                PlayerVerticalLayer::Hair => {
                    canvas.fill_rect(13, oy + 8 + bob, 14, 5, white);
                    canvas.fill_rect(12, oy + 10 + bob, 4, 8, mid);
                    canvas.fill_rect(14, oy + 8 + bob, 10, 2, [255, 255, 255, 255]);
                }
                PlayerVerticalLayer::LegsSkin => {
                    canvas.fill_rect(15 + stride, oy + 38, 4, 12, white);
                    canvas.fill_rect(21 - stride, oy + 38, 4, 12, mid);
                }
                PlayerVerticalLayer::Pants => {
                    canvas.fill_rect(14, oy + 36, 12, 5, white);
                    canvas.fill_rect(15 + stride, oy + 40, 4, 10, white);
                    canvas.fill_rect(21 - stride, oy + 40, 4, 10, mid);
                }
                PlayerVerticalLayer::Shoes => {
                    canvas.fill_rect(14 + stride, oy + 49, 6, 4, white);
                    canvas.fill_rect(20 - stride, oy + 49, 6, 4, dark);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_player_arm_sheet(layer: PlayerArmLayer) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(360, 224);
        let white = [248, 248, 248, 255];
        let mid = [212, 212, 212, 255];

        for row in 0..4i32 {
            for col in 0..9i32 {
                let ox = col * 40;
                let oy = row * 56;
                match layer {
                    PlayerArmLayer::TorsoSkin | PlayerArmLayer::Shirt => {
                        if col == 0 && row == 0 {
                            canvas.fill_rect(14, oy + 22, 12, 15, white);
                            canvas.stroke_rect(14, oy + 22, 12, 15, mid);
                        }
                    }
                    PlayerArmLayer::Shoulder => {
                        canvas.fill_rect(ox + 15, oy + 23, 6, 6, white);
                    }
                    PlayerArmLayer::FrontArm => {
                        let (ax, ay) = if row == 0 && (3..=6).contains(&col) {
                            (ox + 19 + (col - 3) * 2, oy + 16 + (col - 3) * 3)
                        } else if row == 1 && col == 2 {
                            (ox + 17, oy + 16)
                        } else {
                            (ox + 16 + ((col - 4).clamp(-2, 2)), oy + 26)
                        };
                        canvas.fill_rect(ax, ay, 5, 10, white);
                    }
                    PlayerArmLayer::FrontHand => {
                        let (hx, hy) = if row == 0 && (3..=6).contains(&col) {
                            (ox + 21 + (col - 3) * 2, oy + 24 + (col - 3) * 3)
                        } else if row == 1 && col == 2 {
                            (ox + 18, oy + 14)
                        } else {
                            (ox + 16 + ((col - 4).clamp(-2, 2)), oy + 34)
                        };
                        canvas.fill_rect(hx, hy, 4, 4, mid);
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_slime_npc() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(32, 52);
        for frame in 0..2i32 {
            let oy = frame * 26;
            let squash = if frame == 1 { 3.0_f32 } else { 0.0 };
            let rx = 13.0 + squash * 0.6;
            let ry = 10.5 - squash * 0.7;
            let cy = (oy as f32) + 23.0 - ry * 0.55;
            for ly in 0..26i32 {
                for lx in 0..32i32 {
                    let dx = (lx as f32 + 0.5 - 16.0) / rx;
                    let dy = (ly as f32 + 0.5 - (cy - oy as f32)) / ry;
                    let in_dome = dy <= 0.45 && (dx * dx + dy * dy) <= 1.0 && ly <= 24;
                    if !in_dome {
                        continue;
                    }
                    let dist = (dx * dx + dy * dy).sqrt();
                    let rgba = if dist > 0.86 || ly == 24 {
                        [180, 180, 180, 235]
                    } else if dx < -0.15 && dy < -0.15 && dist < 0.65 {
                        [255, 255, 255, 240]
                    } else {
                        [232, 232, 232, 215]
                    };
                    canvas.set(lx, oy + ly, rgba);
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_town_npc(style: TownNpcStyle) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(40, 336);
        let skin = shade(style.skin, 0, 255);
        let hair = shade(style.hair, 0, 255);
        let tunic = shade(style.tunic, 0, 255);
        let accent = shade(style.accent, 0, 255);
        let pants = shade(style.pants, 0, 255);
        let pants_dk = shade(style.pants, -20, 255);
        let boots = shade(style.boots, 0, 255);
        let boots_dk = shade(style.boots, -18, 255);

        for frame in 0..6u32 {
            let oy = (frame * 56) as i32;
            let stride = match frame % 4 {
                1 => -2,
                3 => 2,
                _ => 0,
            };
            let bob = if frame % 2 == 1 { -1 } else { 0 };
            // Head & hair (faces left by default per renderer convention)
            canvas.fill_rect(14, oy + 10 + bob, 12, 11, skin);
            canvas.fill_rect(13, oy + 8 + bob, 14, 5, hair);
            canvas.fill_rect(22, oy + 10 + bob, 5, 8, hair);
            if let Some(hat_rgb) = style.hat {
                canvas.fill_rect(11, oy + 7 + bob, 18, 3, shade(hat_rgb, -18, 255));
                canvas.fill_rect(14, oy + 3 + bob, 12, 5, shade(hat_rgb, 8, 255));
            }
            if let Some(beard_rgb) = style.beard {
                canvas.fill_rect(13, oy + 17 + bob, 10, 5, shade(beard_rgb, 0, 255));
                canvas.fill_rect(14, oy + 21 + bob, 7, 3, shade(beard_rgb, -14, 255));
            }
            // Eye facing left
            canvas.fill_rect(16, oy + 14 + bob, 2, 2, [255, 255, 255, 255]);
            canvas.set(16, oy + 15 + bob, [36, 48, 72, 255]);
            // Tunic & accent sash/apron
            canvas.fill_rect(13, oy + 21 + bob, 14, 15, tunic);
            canvas.fill_rect(15, oy + 22 + bob, 6, 12, accent);
            // Belt
            canvas.fill_rect(13, oy + 34 + bob, 14, 2, boots);
            // Legs & boots anchored to bottom of frame (y = 55)
            canvas.fill_rect(15 + stride, oy + 36, 4, 14, pants);
            canvas.fill_rect(21 - stride, oy + 36, 4, 14, pants_dk);
            canvas.fill_rect(13 + stride, oy + 50, 6, 6, boots);
            canvas.fill_rect(20 - stride, oy + 50, 6, 6, boots_dk);
        }
        canvas.into_texture()
    }

    pub fn generate_demon_eye_npc() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(38, 48);
        for frame in 0..2i32 {
            let oy = frame * 24;
            let wave = if frame == 1 { 2 } else { -2 };
            // Trailing optic veins
            canvas.draw_line(24, oy + 10, 35, oy + 8 + wave, 1, [168, 34, 48, 255]);
            canvas.draw_line(24, oy + 14, 34, oy + 16 - wave, 1, [142, 28, 42, 255]);
            // Eyeball
            canvas.fill_disc(14.0, (oy + 12) as f32, 9.5, [156, 38, 52, 255]);
            canvas.fill_disc(14.0, (oy + 12) as f32, 8.2, [238, 234, 228, 255]);
            canvas.fill_disc(9.5, (oy + 12) as f32, 4.2, [198, 36, 46, 255]);
            canvas.fill_disc(8.5, (oy + 12) as f32, 2.0, [24, 18, 28, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_zombie_npc() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(38, 144);
        let skin = [112, 146, 86, 255];
        let skin_dk = [78, 108, 60, 255];
        let shirt = [92, 74, 62, 255];
        let pants = [58, 68, 86, 255];
        for frame in 0..3i32 {
            let oy = frame * 48;
            let stride = (frame - 1) * 2;
            canvas.fill_rect(14, oy + 6, 11, 10, skin);
            canvas.fill_rect(14, oy + 10, 3, 2, [212, 52, 52, 255]);
            // Outstretched arms
            canvas.fill_rect(5, oy + 17, 10, 4, skin_dk);
            canvas.fill_rect(13, oy + 16, 12, 14, shirt);
            canvas.fill_rect(15 + stride, oy + 30, 4, 14, pants);
            canvas.fill_rect(20 - stride, oy + 30, 4, 14, [44, 52, 68, 255]);
            canvas.fill_rect(13 + stride, oy + 43, 6, 4, [52, 38, 28, 255]);
            canvas.fill_rect(19 - stride, oy + 43, 6, 4, [44, 32, 24, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_skeleton_npc() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(40, 56 * 15);
        let shade = [76, 63, 77, 255];
        let bone = [196, 179, 146, 255];
        let highlight = [233, 219, 184, 255];
        let socket = [41, 32, 46, 255];
        for frame in 0..15i32 {
            let y = frame * 56;
            let stride = [0, 2, 4, 2, 0, -2, -4, -2][frame as usize % 8];
            canvas.fill_rect(12, y + 11, 12, 10, shade);
            canvas.fill_rect(13, y + 12, 10, 8, highlight);
            canvas.fill_rect(13, y + 15, 3, 3, socket);
            canvas.fill_rect(15, y + 20, 7, 3, bone);
            canvas.fill_rect(18, y + 23, 4, 19, shade);
            for rib in [25, 29, 33] {
                canvas.fill_rect(14, y + rib, 12, 2, bone);
            }
            canvas.draw_line(15, y + 25, 11 - stride, y + 37, 1, highlight);
            canvas.draw_line(25, y + 25, 28 + stride, y + 38, 1, bone);
            canvas.fill_rect(15, y + 39, 11, 3, bone);
            canvas.draw_line(17, y + 41, 16 + stride, y + 53, 1, highlight);
            canvas.draw_line(23, y + 41, 23 - stride, y + 53, 1, bone);
            canvas.fill_rect(13 + stride, y + 53, 5, 2, bone);
            canvas.fill_rect(20 - stride, y + 53, 5, 2, shade);
        }
        canvas.into_texture()
    }

    pub fn generate_eye_of_cthulhu() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(80, 480);
        for frame in 0..6i32 {
            let oy = frame * 80;
            let cy = (oy + 40) as f32;
            let phase2 = frame >= 3;
            let wag = ((frame % 3) - 1) * 4;
            // Trailing crimson tendrils at top
            canvas.draw_line(28, oy + 18, 22 + wag, oy + 3, 3, [156, 30, 46, 255]);
            canvas.draw_line(40, oy + 16, 40 - wag, oy + 2, 3, [186, 38, 56, 255]);
            canvas.draw_line(52, oy + 18, 58 + wag, oy + 4, 3, [156, 30, 46, 255]);
            // Giant sclera body
            canvas.fill_disc(40.0, cy, 29.0, [146, 30, 44, 255]);
            canvas.fill_disc(40.0, cy, 26.0, [242, 236, 228, 255]);
            // Bloodshot veins
            canvas.draw_line(20, oy + 28, 30, oy + 36, 1, [196, 42, 54, 255]);
            canvas.draw_line(60, oy + 28, 50, oy + 36, 1, [196, 42, 54, 255]);
            if phase2 {
                // Phase 2: fanged vertical maw
                canvas.fill_disc(40.0, cy + 12.0, 17.0, [78, 12, 22, 255]);
                for tooth in 0..5i32 {
                    let tx = 26 + tooth * 7;
                    canvas.fill_rect(tx, oy + 44, 4, 7, [244, 240, 226, 255]);
                    canvas.fill_rect(tx, oy + 56, 4, 6, [244, 240, 226, 255]);
                }
            } else {
                // Phase 1: giant cyan-blue iris & dark pupil
                canvas.fill_disc(40.0, cy + 12.0, 14.0, [52, 138, 212, 255]);
                canvas.fill_disc(40.0, cy + 14.0, 8.0, [20, 24, 34, 255]);
                canvas.fill_disc(35.0, cy + 8.0, 3.2, [232, 248, 255, 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_eater_segment(kind: EaterSegment) -> RgbaTexture {
        match kind {
            EaterSegment::Head => {
                let mut canvas = PixelCanvas::new(38, 38);
                canvas.fill_disc(19.0, 20.0, 14.5, [62, 42, 86, 255]);
                canvas.fill_disc(19.0, 20.0, 12.0, [118, 84, 152, 255]);
                // Twin curved mandibles
                canvas.draw_line(11, 10, 6, 2, 2, [196, 186, 152, 255]);
                canvas.draw_line(27, 10, 32, 2, 2, [196, 186, 152, 255]);
                // Cluster of yellow corruption eyes
                canvas.fill_disc(13.0, 17.0, 3.0, [246, 226, 86, 255]);
                canvas.fill_disc(25.0, 17.0, 3.0, [246, 226, 86, 255]);
                canvas.fill_disc(19.0, 24.0, 2.5, [246, 226, 86, 255]);
                canvas.set(13, 17, [36, 18, 48, 255]);
                canvas.set(25, 17, [36, 18, 48, 255]);
                canvas.into_texture()
            }
            EaterSegment::Body => {
                let mut canvas = PixelCanvas::new(34, 34);
                canvas.fill_disc(17.0, 17.0, 13.5, [58, 38, 82, 255]);
                canvas.fill_disc(17.0, 17.0, 11.2, [112, 78, 146, 255]);
                canvas.fill_disc(12.0, 14.0, 2.6, [242, 218, 78, 255]);
                canvas.fill_disc(22.0, 20.0, 2.6, [242, 218, 78, 255]);
                canvas.into_texture()
            }
            EaterSegment::Tail => {
                let mut canvas = PixelCanvas::new(32, 36);
                canvas.fill_disc(16.0, 12.0, 11.0, [62, 42, 86, 255]);
                canvas.fill_disc(16.0, 12.0, 9.0, [114, 80, 148, 255]);
                canvas.fill_disc(16.0, 22.0, 7.0, [94, 64, 126, 255]);
                canvas.fill_disc(16.0, 30.0, 4.0, [74, 48, 102, 255]);
                canvas.into_texture()
            }
        }
    }

    pub fn generate_skeletron_head(prime: bool) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(72, 76);
        let (outer, main, hi, eye) = if prime {
            (
                [76, 84, 98, 255],
                [168, 178, 192, 255],
                [226, 234, 246, 255],
                [242, 38, 48, 255],
            )
        } else {
            (
                [122, 112, 92, 255],
                [228, 218, 196, 255],
                [252, 246, 232, 255],
                [24, 20, 28, 255],
            )
        };
        canvas.fill_disc(36.0, 32.0, 27.0, outer);
        canvas.fill_disc(36.0, 31.0, 24.0, main);
        canvas.fill_disc(30.0, 20.0, 10.0, hi);
        // Jaw
        canvas.fill_rect(20, 50, 32, 20, outer);
        canvas.fill_rect(22, 50, 28, 17, main);
        // Eye sockets & nasal cavity
        canvas.fill_disc(24.0, 34.0, 7.0, eye);
        canvas.fill_disc(48.0, 34.0, 7.0, eye);
        canvas.fill_rect(33, 41, 6, 7, [36, 30, 38, 255]);
        // Grinning teeth seams
        for t in 0..5i32 {
            canvas.fill_rect(24 + t * 6, 54, 2, 12, [48, 42, 46, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_skeletron_hand() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(58, 78);
        let bone = [226, 216, 194, 255];
        let bone_dk = [128, 118, 96, 255];
        // Palm
        canvas.fill_disc(29.0, 28.0, 16.0, bone_dk);
        canvas.fill_disc(29.0, 28.0, 13.5, bone);
        // Splayed bony fingers
        for &(x0, x1) in &[(18, 10), (25, 22), (33, 36), (40, 48)] {
            canvas.draw_line(x0, 38, x1, 68, 4, bone_dk);
            canvas.draw_line(x0, 38, x1, 66, 2, bone);
        }
        canvas.into_texture()
    }

    pub fn generate_king_slime() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(112, 120);
        // Giant translucent royal blue dome
        for y in 26..118i32 {
            for x in 6..106i32 {
                let dx = (x as f32 - 56.0) / 48.0;
                let dy = (y as f32 - 86.0) / 56.0;
                let dist2 = dx * dx + dy * dy;
                if dist2 <= 1.0 && dy <= 0.56 {
                    let dist = dist2.sqrt();
                    let rgba = if dist > 0.90 || y >= 115 {
                        [32, 92, 186, 240]
                    } else if dx < -0.18 && dy < -0.15 && dist < 0.65 {
                        [156, 224, 255, 235]
                    } else {
                        [56, 148, 242, 210]
                    };
                    canvas.set(x, y, rgba);
                }
            }
        }
        // Dark silhouette inside
        canvas.fill_disc(56.0, 74.0, 12.0, [26, 38, 66, 190]);
        canvas.fill_rect(48, 84, 16, 18, [26, 38, 66, 190]);
        // Gleaming golden ruby-studded crown on top
        canvas.fill_rect(34, 16, 44, 14, [236, 192, 48, 255]);
        canvas.stroke_rect(34, 16, 44, 14, [132, 92, 18, 255]);
        canvas.fill_rect(34, 8, 8, 10, [248, 214, 72, 255]);
        canvas.fill_rect(52, 4, 8, 14, [255, 228, 96, 255]);
        canvas.fill_rect(70, 8, 8, 10, [248, 214, 72, 255]);
        canvas.fill_disc(56.0, 23.0, 3.8, [224, 34, 52, 255]);
        canvas.into_texture()
    }

    pub fn generate_voodoo_demon() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(64, 120);
        for frame in 0..2i32 {
            let oy = frame * 60;
            let wing_y = if frame == 0 { oy + 12 } else { oy + 26 };
            // Bat wings
            canvas.draw_line(26, oy + 24, 6, wing_y, 4, [112, 26, 44, 255]);
            canvas.draw_line(38, oy + 24, 58, wing_y, 4, [112, 26, 44, 255]);
            // Horned crimson demon torso
            canvas.fill_disc(32.0, (oy + 18) as f32, 9.0, [176, 44, 58, 255]);
            canvas.draw_line(26, oy + 11, 21, oy + 4, 1, [224, 212, 184, 255]);
            canvas.draw_line(38, oy + 11, 43, oy + 4, 1, [224, 212, 184, 255]);
            canvas.fill_rect(25, oy + 26, 14, 16, [142, 34, 48, 255]);
            canvas.set(29, oy + 17, [255, 228, 72, 255]);
            canvas.set(35, oy + 17, [255, 228, 72, 255]);
            // Dangling Guide Voodoo Doll below talons
            canvas.fill_disc(32.0, (oy + 48) as f32, 3.5, [212, 184, 142, 255]);
            canvas.fill_rect(29, oy + 51, 6, 7, [76, 134, 88, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_wall_of_flesh() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(80, 140);
        // Towering fleshy crimson wall
        canvas.fill_rect(6, 4, 68, 132, [146, 36, 48, 255]);
        canvas.stroke_rect(6, 4, 68, 132, [78, 18, 26, 255]);
        for y in 8..132u32 {
            for x in 10..70u32 {
                let h = hash_u32(x / 3, y / 3, 1130);
                if h.is_multiple_of(5) {
                    canvas.set(x as i32, y as i32, [186, 56, 68, 255]);
                } else if h.is_multiple_of(7) {
                    canvas.set(x as i32, y as i32, [104, 24, 34, 255]);
                }
            }
        }
        // Two huge staring boss eyes
        for &ey in &[30.0_f32, 110.0] {
            canvas.fill_disc(48.0, ey, 16.0, [238, 232, 224, 255]);
            canvas.fill_disc(53.0, ey, 8.0, [196, 32, 44, 255]);
            canvas.fill_disc(55.0, ey, 4.0, [22, 16, 24, 255]);
        }
        // Fanged central maw
        canvas.fill_rect(28, 56, 42, 28, [54, 10, 18, 255]);
        for t in 0..5i32 {
            canvas.fill_rect(32 + t * 8, 56, 4, 8, [242, 236, 218, 255]);
            canvas.fill_rect(32 + t * 8, 76, 4, 8, [242, 236, 218, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_mech_eye_boss(retinazer: bool) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(64, 128);
        let iris = if retinazer {
            [236, 44, 56, 255]
        } else {
            [72, 236, 98, 255]
        };
        for frame in 0..2i32 {
            let oy = frame * 64;
            let cy = (oy + 32) as f32;
            // Steel armored sphere
            canvas.fill_disc(32.0, cy, 24.0, [74, 82, 96, 255]);
            canvas.fill_disc(32.0, cy, 21.0, [172, 182, 198, 255]);
            canvas.fill_disc(32.0, cy, 13.0, [236, 238, 242, 255]);
            canvas.fill_disc(32.0, cy + 4.0, 8.0, iris);
            canvas.fill_disc(32.0, cy + 5.0, 3.6, [24, 22, 30, 255]);
            if frame == 1 {
                // Phase 2 laser emitter or cursed furnace nozzle
                canvas.fill_rect(24, oy + 46, 16, 14, [96, 104, 118, 255]);
                canvas.fill_rect(28, oy + 50, 8, 10, iris);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_destroyer() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(48, 48);
        canvas.fill_disc(24.0, 24.0, 20.0, [56, 62, 74, 255]);
        canvas.fill_disc(24.0, 24.0, 17.0, [122, 132, 148, 255]);
        // Glowing red probe sensors & mandibles
        canvas.draw_line(12, 12, 6, 3, 2, [196, 204, 218, 255]);
        canvas.draw_line(36, 12, 42, 3, 2, [196, 204, 218, 255]);
        canvas.fill_disc(24.0, 24.0, 6.5, [236, 38, 48, 255]);
        canvas.fill_disc(24.0, 24.0, 3.0, [255, 198, 168, 255]);
        canvas.fill_disc(13.0, 24.0, 3.0, [236, 38, 48, 255]);
        canvas.fill_disc(35.0, 24.0, 3.0, [236, 38, 48, 255]);
        canvas.into_texture()
    }

    pub fn generate_queen_bee() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(80, 160);
        for frame in 0..2i32 {
            let oy = frame * 80;
            let wing_shift = if frame == 0 { -6.0_f32 } else { 4.0 };
            // Translucent buzzing wings
            canvas.fill_disc(
                24.0,
                (oy + 22) as f32 + wing_shift,
                16.0,
                [206, 236, 252, 185],
            );
            canvas.fill_disc(
                56.0,
                (oy + 22) as f32 + wing_shift,
                16.0,
                [206, 236, 252, 185],
            );
            // Golden-black striped abdomen & thorax
            canvas.fill_disc(40.0, (oy + 44) as f32, 22.0, [232, 182, 38, 255]);
            for stripe in 0..3i32 {
                canvas.fill_rect(22, oy + 34 + stripe * 10, 36, 4, [38, 28, 20, 255]);
            }
            // Royal eyes & stinger
            canvas.fill_disc(30.0, (oy + 38) as f32, 4.5, [216, 38, 48, 255]);
            canvas.fill_disc(50.0, (oy + 38) as f32, 4.5, [216, 38, 48, 255]);
            canvas.draw_line(40, oy + 64, 40, oy + 76, 2, [58, 44, 24, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_golem() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(80, 80);
        // Ancient Lihzahrd carved stone-bronze idol
        canvas.fill_rect(12, 12, 56, 56, [138, 82, 34, 255]);
        canvas.stroke_rect(12, 12, 56, 56, [68, 38, 14, 255]);
        // Sun headdress crest
        canvas.fill_rect(20, 4, 40, 10, [224, 174, 52, 255]);
        canvas.fill_rect(32, 2, 16, 12, [252, 214, 86, 255]);
        // Glowing solar amber eyes
        canvas.fill_rect(22, 28, 12, 8, [255, 198, 42, 255]);
        canvas.fill_rect(46, 28, 12, 8, [255, 198, 42, 255]);
        canvas.fill_rect(26, 30, 4, 4, [255, 248, 196, 255]);
        canvas.fill_rect(50, 30, 4, 4, [255, 248, 196, 255]);
        // Carved mouth plate
        canvas.fill_rect(24, 48, 32, 10, [86, 48, 18, 255]);
        for tooth in 0..4i32 {
            canvas.fill_rect(27 + tooth * 7, 50, 4, 6, [226, 182, 68, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_plantera() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(76, 152);
        for frame in 0..2i32 {
            let oy = frame * 76;
            let cy = (oy + 38) as f32;
            // Thorny emerald sepals
            canvas.fill_disc(38.0, cy, 31.0, [34, 114, 46, 255]);
            canvas.fill_disc(38.0, cy, 25.0, [68, 168, 62, 255]);
            // Vibrant magenta petals
            canvas.fill_disc(38.0, cy, 20.0, [214, 46, 152, 255]);
            canvas.fill_disc(38.0, cy, 14.0, [252, 118, 206, 255]);
            if frame == 1 {
                // Phase 2 toothed inner bloom
                canvas.fill_disc(38.0, cy, 11.0, [74, 16, 46, 255]);
                for tooth in 0..4i32 {
                    canvas.fill_rect(29 + tooth * 5, oy + 32, 3, 5, [242, 244, 212, 255]);
                    canvas.fill_rect(29 + tooth * 5, oy + 40, 3, 5, [242, 244, 212, 255]);
                }
            }
        }
        canvas.into_texture()
    }

    /// 64x384 (8 frames of 64x48) matching `emit_evil_npc`'s 8-frame slice for NPC 266.
    pub fn generate_brain_of_cthulhu() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(64, 384);
        for frame in 0..8i32 {
            let oy = frame * 48;
            let cy = (oy + 24) as f32;
            let split = if frame >= 4 { 4.0_f32 } else { 0.0 };
            let pulse = if frame % 2 == 1 { 1.2_f32 } else { 0.0 };
            // Left & right corrugated brain hemispheres
            canvas.fill_disc(23.0 - split, cy, 16.0 + pulse, [142, 38, 58, 255]);
            canvas.fill_disc(41.0 + split, cy, 16.0 + pulse, [142, 38, 58, 255]);
            canvas.fill_disc(23.0 - split, cy - 1.0, 13.0, [212, 82, 108, 255]);
            canvas.fill_disc(41.0 + split, cy - 1.0, 13.0, [212, 82, 108, 255]);
            // Cortical folds
            canvas.draw_line(
                16 - split as i32,
                oy + 18,
                24 - split as i32,
                oy + 28,
                1,
                [146, 42, 66, 255],
            );
            canvas.draw_line(
                48 + split as i32,
                oy + 18,
                40 + split as i32,
                oy + 28,
                1,
                [146, 42, 66, 255],
            );
            if frame >= 4 {
                // Phase 2 exposed glowing heart-eye core
                canvas.fill_disc(32.0, cy, 9.5, [196, 28, 46, 255]);
                canvas.fill_disc(32.0, cy, 5.2, [248, 224, 92, 255]);
                canvas.fill_disc(32.0, cy, 2.2, [24, 16, 28, 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_duke_fishron() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(96, 128);
        for frame in 0..2i32 {
            let oy = frame * 64;
            let wing_y = if frame == 0 { oy + 10 } else { oy + 22 };
            // Aquatic dragon wings
            canvas.draw_line(48, oy + 26, 72, wing_y, 6, [34, 138, 136, 255]);
            canvas.draw_line(48, oy + 26, 84, wing_y + 8, 4, [62, 188, 174, 255]);
            // Teal-emerald muscular fish-boar body
            canvas.fill_disc(42.0, (oy + 36) as f32, 22.0, [36, 152, 142, 255]);
            canvas.fill_disc(64.0, (oy + 38) as f32, 15.0, [44, 168, 154, 255]);
            canvas.fill_disc(24.0, (oy + 38) as f32, 14.0, [52, 178, 162, 255]);
            // Ivory tusks & glowing amber eyes
            canvas.draw_line(14, oy + 42, 6, oy + 32, 2, [246, 240, 218, 255]);
            canvas.fill_disc(24.0, (oy + 30) as f32, 4.0, [252, 224, 68, 255]);
            canvas.set(23, oy + 30, [24, 24, 34, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_moon_lord() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(112, 112);
        // Cosmic eldritch horned cranium in seafoam-teal & obsidian
        canvas.fill_disc(56.0, 48.0, 38.0, [36, 78, 86, 255]);
        canvas.fill_disc(56.0, 46.0, 33.0, [74, 152, 156, 255]);
        canvas.fill_disc(56.0, 34.0, 22.0, [104, 188, 186, 255]);
        // Writhing celestial beard tentacles
        for i in 0..5i32 {
            let tx = 30 + i * 13;
            canvas.draw_line(tx, 74, tx + (i - 2) * 3, 106, 3, [46, 112, 116, 255]);
        }
        // Three radiant cyan celestial eyes (forehead + pair)
        for &(ex, ey, r) in &[(56.0, 26.0, 8.0), (38.0, 48.0, 7.5), (74.0, 48.0, 7.5)] {
            canvas.fill_disc(ex, ey, r, [22, 46, 62, 255]);
            canvas.fill_disc(ex, ey, r * 0.72, [96, 246, 248, 255]);
            canvas.fill_disc(ex, ey, r * 0.34, [236, 255, 255, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_lunatic_cultist() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(40, 112);
        for frame in 0..2i32 {
            let oy = frame * 56;
            let hover = if frame == 1 { -2 } else { 0 };
            // Cobalt hooded robe with golden trim
            canvas.fill_rect(10, oy + 20 + hover, 20, 30, [36, 68, 156, 255]);
            canvas.stroke_rect(10, oy + 20 + hover, 20, 30, [22, 42, 104, 255]);
            canvas.fill_rect(18, oy + 22 + hover, 4, 26, [232, 194, 66, 255]);
            // Hood & iconic white beaked plague mask
            canvas.fill_disc(20.0, (oy + 15 + hover) as f32, 8.5, [36, 68, 156, 255]);
            canvas.fill_rect(11, oy + 12 + hover, 10, 7, [242, 244, 248, 255]);
            canvas.draw_line(
                11,
                oy + 16 + hover,
                6,
                oy + 19 + hover,
                1,
                [242, 244, 248, 255],
            );
            canvas.set(14, oy + 14 + hover, [252, 224, 68, 255]);
        }
        canvas.into_texture()
    }

    pub fn generate_lunar_pillar(primary: [u8; 3], glow: [u8; 3], dark: [u8; 3]) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(64, 96);
        // Floating tapered cosmic obelisk
        for y in 6..90i32 {
            let dist_mid = (y - 46).abs();
            let half_w = (22 - (dist_mid * 16 / 44)).max(4);
            for x in (32 - half_w)..=(32 + half_w) {
                let rim = x <= 32 - half_w + 1 || x >= 32 + half_w - 1;
                let rgba = if rim {
                    shade(dark, 0, 255)
                } else {
                    shade(primary, if x < 32 { 10 } else { -10 }, 255)
                };
                canvas.set(x, y, rgba);
            }
        }
        // Radiant energy core & crackling vertical vein
        canvas.fill_disc(32.0, 44.0, 11.0, shade(glow, 0, 255));
        canvas.fill_disc(32.0, 44.0, 5.5, [248, 252, 255, 255]);
        canvas.draw_line(32, 16, 32, 76, 1, shade(glow, 18, 220));
        canvas.into_texture()
    }

    pub fn generate_empress_of_light() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(84, 84);
        // Sweeping iridescent prismatic butterfly wings
        canvas.fill_disc(22.0, 32.0, 19.0, [255, 108, 198, 225]);
        canvas.fill_disc(62.0, 32.0, 19.0, [98, 222, 255, 225]);
        canvas.fill_disc(26.0, 54.0, 15.0, [255, 224, 92, 225]);
        canvas.fill_disc(58.0, 54.0, 15.0, [132, 248, 166, 225]);
        // Luminous ivory fey figure & golden halo crown
        canvas.fill_disc(42.0, 24.0, 8.0, [255, 248, 238, 255]);
        canvas.fill_rect(36, 32, 12, 34, [248, 232, 255, 255]);
        canvas.fill_rect(35, 13, 14, 4, [255, 218, 72, 255]);
        canvas.into_texture()
    }

    pub fn generate_deerclops() -> RgbaTexture {
        let mut canvas = PixelCanvas::new(88, 96);
        // Dark branched antlers
        canvas.draw_line(32, 24, 12, 6, 3, [64, 56, 68, 255]);
        canvas.draw_line(56, 24, 76, 6, 3, [64, 56, 68, 255]);
        canvas.draw_line(20, 14, 24, 4, 2, [82, 72, 86, 255]);
        canvas.draw_line(68, 14, 64, 4, 2, [82, 72, 86, 255]);
        // Frosty furred cyclops head & broad shoulders
        canvas.fill_disc(44.0, 38.0, 22.0, [154, 168, 186, 255]);
        canvas.fill_disc(44.0, 36.0, 18.0, [212, 224, 238, 255]);
        canvas.fill_rect(22, 54, 44, 34, [138, 154, 174, 255]);
        // Single glowing icy-amber cyclops eye
        canvas.fill_disc(44.0, 36.0, 9.5, [252, 244, 228, 255]);
        canvas.fill_disc(44.0, 36.0, 5.5, [244, 174, 46, 255]);
        canvas.fill_disc(44.0, 36.0, 2.6, [24, 20, 30, 255]);
        canvas.into_texture()
    }

    pub fn generate_projectile_sprite(kind: ProjectileKind) -> RgbaTexture {
        match kind {
            ProjectileKind::Arrow => {
                let mut canvas = PixelCanvas::new(14, 32);
                canvas.fill_rect(6, 7, 2, 20, [142, 94, 52, 255]);
                // Steel point
                canvas.fill_rect(5, 3, 4, 5, [196, 206, 220, 255]);
                canvas.fill_rect(6, 1, 2, 3, [242, 248, 255, 255]);
                // Fletching
                canvas.fill_rect(3, 25, 8, 4, [242, 244, 248, 255]);
                canvas.into_texture()
            }
            ProjectileKind::Shuriken => {
                let mut canvas = PixelCanvas::new(22, 22);
                let steel = [196, 206, 220, 255];
                let dk = [92, 102, 118, 255];
                canvas.draw_line(11, 2, 11, 19, 2, dk);
                canvas.draw_line(2, 11, 19, 11, 2, dk);
                canvas.draw_line(11, 2, 11, 19, 1, steel);
                canvas.draw_line(2, 11, 19, 11, 1, steel);
                canvas.fill_disc(11.0, 11.0, 2.5, [48, 54, 66, 255]);
                canvas.into_texture()
            }
            ProjectileKind::Dart => {
                let mut canvas = PixelCanvas::new(14, 28);
                canvas.fill_rect(6, 8, 2, 14, [118, 82, 46, 255]);
                canvas.fill_rect(5, 2, 4, 7, [72, 214, 86, 255]);
                canvas.fill_rect(4, 21, 6, 4, [212, 186, 98, 255]);
                canvas.into_texture()
            }
            ProjectileKind::Boulder => {
                let mut canvas = PixelCanvas::new(32, 32);
                canvas.fill_disc(16.0, 16.0, 14.0, [82, 86, 96, 255]);
                canvas.fill_disc(15.0, 15.0, 11.5, [128, 132, 142, 255]);
                canvas.fill_disc(11.0, 11.0, 4.5, [168, 174, 184, 255]);
                canvas.draw_line(14, 16, 24, 22, 1, [68, 72, 82, 255]);
                canvas.into_texture()
            }
            ProjectileKind::Bobber => {
                let mut canvas = PixelCanvas::new(16, 16);
                canvas.fill_disc(8.0, 9.0, 5.5, [242, 244, 248, 255]);
                canvas.fill_rect(3, 4, 10, 5, [222, 44, 52, 255]);
                canvas.stroke_rect(6, 1, 4, 3, [232, 192, 68, 255]);
                canvas.into_texture()
            }
            ProjectileKind::MagicBolt(outer, core) => {
                let mut canvas = PixelCanvas::new(20, 20);
                canvas.fill_disc(10.0, 10.0, 8.5, shade(outer, -20, 160));
                canvas.fill_disc(10.0, 10.0, 6.0, shade(outer, 12, 255));
                canvas.fill_disc(10.0, 10.0, 3.0, shade(core, 0, 255));
                canvas.into_texture()
            }
            ProjectileKind::Laser(outer, core) => {
                let mut canvas = PixelCanvas::new(12, 32);
                canvas.fill_rect(2, 2, 8, 28, shade(outer, -10, 180));
                canvas.fill_rect(4, 2, 4, 28, shade(outer, 18, 255));
                canvas.fill_rect(5, 3, 2, 26, shade(core, 0, 255));
                canvas.into_texture()
            }
            ProjectileKind::Fireball => {
                let mut canvas = PixelCanvas::new(24, 24);
                canvas.fill_disc(12.0, 12.0, 10.0, [218, 72, 24, 235]);
                canvas.fill_disc(12.0, 12.0, 7.2, [252, 168, 38, 255]);
                canvas.fill_disc(12.0, 12.0, 3.8, [255, 246, 184, 255]);
                canvas.into_texture()
            }
        }
    }

    // --- Deterministic procedural fallbacks for uncataloged standalone IDs ---

    fn palette_from_id(salt: u32, id: u32) -> ([u8; 3], [u8; 3], [u8; 3]) {
        let h = hash_u32(id, salt, 0x9E37_79B9);
        let hue = (h % 360) as f32;
        let sat = 0.48 + (((h >> 9) % 36) as f32) * 0.01;
        let val = 0.62 + (((h >> 16) % 24) as f32) * 0.01;
        let c = val * sat;
        let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
        let m = val - c;
        let (r1, g1, b1) = if hue < 60.0 {
            (c, x, 0.0)
        } else if hue < 120.0 {
            (x, c, 0.0)
        } else if hue < 180.0 {
            (0.0, c, x)
        } else if hue < 240.0 {
            (0.0, x, c)
        } else if hue < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        let base = [
            ((r1 + m) * 255.0).round() as u8,
            ((g1 + m) * 255.0).round() as u8,
            ((b1 + m) * 255.0).round() as u8,
        ];
        let hi = [
            base[0].saturating_add(44),
            base[1].saturating_add(44),
            base[2].saturating_add(44),
        ];
        let dk = [
            base[0].saturating_sub(48),
            base[1].saturating_sub(48),
            base[2].saturating_sub(48),
        ];
        (base, hi, dk)
    }

    pub fn generate_colored_tile_sheet(tile_id: u16, rgb: [u8; 3]) -> RgbaTexture {
        let accent = if rgb[0] < 24 && rgb[1] < 24 && rgb[2] < 24 {
            [
                rgb[0].saturating_add(18),
                rgb[1].saturating_add(18),
                rgb[2].saturating_add(18),
            ]
        } else {
            [
                rgb[0].saturating_sub(20),
                rgb[1].saturating_sub(20),
                rgb[2].saturating_sub(20),
            ]
        };
        let edge = [
            rgb[0].saturating_sub(42),
            rgb[1].saturating_sub(42),
            rgb[2].saturating_sub(42),
        ];
        generate_solid_tile_sheet(TileStyle {
            base: rgb,
            accent,
            edge,
            top_cap: None,
            ore_speck: None,
            pattern: TilePattern::Natural,
            seed: u32::from(tile_id)
                .wrapping_mul(2_654_435_761)
                .wrapping_add(0x51A7),
        })
    }

    pub fn generate_colored_wall_sheet(wall_id: u16, rgb: [u8; 3]) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(144, 72);
        let mortar = [
            rgb[0].saturating_sub(34),
            rgb[1].saturating_sub(34),
            rgb[2].saturating_sub(34),
        ];
        let hi = [
            rgb[0].saturating_add(18),
            rgb[1].saturating_add(18),
            rgb[2].saturating_add(18),
        ];
        let base_seed = u32::from(wall_id)
            .wrapping_mul(1_664_525)
            .wrapping_add(0x27D4_EB2D);

        for row in 0..2u32 {
            for col in 0..4u32 {
                let ox = (col * 36) as i32;
                let oy = (row * 36) as i32;
                let cell_seed = base_seed.wrapping_add(col * 17 + row * 53);
                for ly in 0..36u32 {
                    for lx in 0..36u32 {
                        let h = hash_u32(lx, ly, cell_seed);
                        let brick_row = ly / 8;
                        let offset = (brick_row % 2) * 8;
                        let is_mortar = ly.is_multiple_of(8) || (lx + offset).is_multiple_of(16);
                        let (color, delta) = if is_mortar {
                            (mortar, -4)
                        } else if ly % 8 == 1 {
                            (hi, 4)
                        } else {
                            (rgb, ((h % 13) as i16) - 6)
                        };
                        canvas.set(ox + lx as i32, oy + ly as i32, shade(color, delta, 255));
                    }
                }
            }
        }
        canvas.into_texture()
    }

    pub fn generate_fallback_tile(tile_id: u16) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(16, 16);
        let (base, hi, dk) = palette_from_id(0x1111, u32::from(tile_id));
        let motif = tile_id % 4;
        for y in 0..16u32 {
            for x in 0..16u32 {
                let h = hash_u32(x, y, u32::from(tile_id) * 41 + 7);
                let mut rgb = base;
                let mut delta = ((h % 17) as i16) - 8;
                if x == 0 || y == 0 || x == 15 || y == 15 {
                    rgb = dk;
                    delta = -6;
                } else if x == 1 || y == 1 {
                    rgb = hi;
                    delta = 6;
                } else {
                    match motif {
                        0 => {
                            if h.is_multiple_of(5) {
                                rgb = dk;
                            }
                        }
                        1 => {
                            if y.is_multiple_of(4) || (x + (y / 4) * 4).is_multiple_of(8) {
                                rgb = dk;
                            }
                        }
                        2 => {
                            if (x + y).is_multiple_of(5) {
                                rgb = hi;
                            }
                        }
                        _ => {
                            if (4..12).contains(&x)
                                && (4..12).contains(&y)
                                && (x == 4 || x == 11 || y == 4 || y == 11)
                            {
                                rgb = hi;
                            }
                        }
                    }
                }
                canvas.set(x as i32, y as i32, shade(rgb, delta, 255));
            }
        }
        canvas.into_texture()
    }

    pub fn generate_fallback_wall(wall_id: u16) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(32, 32);
        let (base, hi, dk) = palette_from_id(0x2222, u32::from(wall_id));
        // Darken wall slightly so foreground tiles always pop visually
        let muted = [
            (u16::from(base[0]) * 3 / 4) as u8,
            (u16::from(base[1]) * 3 / 4) as u8,
            (u16::from(base[2]) * 3 / 4) as u8,
        ];
        let mortar = [dk[0] / 2, dk[1] / 2, dk[2] / 2];
        let rim = [
            (u16::from(hi[0]) * 3 / 4) as u8,
            (u16::from(hi[1]) * 3 / 4) as u8,
            (u16::from(hi[2]) * 3 / 4) as u8,
        ];
        for y in 0..32u32 {
            for x in 0..32u32 {
                let h = hash_u32(x, y, u32::from(wall_id) * 53 + 13);
                let offset = ((y / 8) % 2) * 8;
                let (rgb, delta) = if y.is_multiple_of(8) || (x + offset).is_multiple_of(16) {
                    (mortar, -4)
                } else if y % 8 == 1 {
                    (rim, 4)
                } else {
                    (muted, ((h % 11) as i16) - 5)
                };
                canvas.set(x as i32, y as i32, shade(rgb, delta, 255));
            }
        }
        canvas.into_texture()
    }

    pub fn generate_fallback_item(item_id: u16) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(32, 32);
        let (base, hi, dk) = palette_from_id(0x3333, u32::from(item_id));
        match item_id % 4 {
            0 => {
                // Faceted gem relic
                for y in 5..27i32 {
                    let dy = (y - 16).abs();
                    let hw = ((11 - dy) * 9 / 11).max(1);
                    for x in (16 - hw)..=(16 + hw) {
                        let rim = x == 16 - hw || x == 16 + hw || dy >= 9;
                        let rgb = if rim {
                            dk
                        } else if x < 16 && y < 16 {
                            hi
                        } else {
                            base
                        };
                        canvas.set(x, y, shade(rgb, 0, 255));
                    }
                }
            }
            1 => {
                // Heraldic emblem shield
                canvas.fill_rect(7, 6, 18, 16, shade(base, 0, 255));
                canvas.fill_disc(16.0, 20.0, 9.0, shade(base, 0, 255));
                canvas.stroke_rect(7, 6, 18, 16, shade(dk, -10, 255));
                canvas.fill_rect(10, 9, 12, 3, shade(hi, 10, 255));
                canvas.fill_rect(14, 9, 4, 14, shade(hi, 0, 255));
            }
            2 => {
                // Glowing alchemical orb
                canvas.fill_disc(16.0, 16.0, 10.5, shade(dk, -10, 255));
                canvas.fill_disc(16.0, 16.0, 8.6, shade(base, 0, 255));
                canvas.fill_disc(13.0, 13.0, 3.6, shade(hi, 18, 255));
            }
            _ => {
                // Beveled ingot / rune bar
                canvas.fill_rect(5, 9, 22, 14, shade(base, 0, 255));
                canvas.stroke_rect(5, 9, 22, 14, shade(dk, -12, 255));
                canvas.fill_rect(7, 11, 18, 3, shade(hi, 14, 255));
                canvas.fill_rect(12, 15, 8, 4, shade(dk, 8, 255));
            }
        }
        canvas.into_texture()
    }

    pub fn generate_fallback_npc(npc_id: i16) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(32, 32);
        let id_u = npc_id as u16;
        let (base, hi, dk) = palette_from_id(0x4444, u32::from(id_u));
        match id_u % 4 {
            0 => {
                // Expressive blob creature
                canvas.fill_disc(16.0, 18.0, 11.0, shade(dk, -10, 255));
                canvas.fill_disc(16.0, 18.0, 9.2, shade(base, 0, 255));
                canvas.fill_disc(12.5, 14.0, 3.0, shade(hi, 16, 255));
                canvas.fill_rect(11, 16, 3, 3, [255, 255, 255, 255]);
                canvas.fill_rect(18, 16, 3, 3, [255, 255, 255, 255]);
                canvas.set(12, 17, [24, 20, 30, 255]);
                canvas.set(19, 17, [24, 20, 30, 255]);
            }
            1 => {
                // Winged elemental wisp
                canvas.draw_line(14, 15, 4, 8, 2, shade(hi, 0, 235));
                canvas.draw_line(18, 15, 28, 8, 2, shade(hi, 0, 235));
                canvas.fill_disc(16.0, 17.0, 8.0, shade(base, 0, 255));
                canvas.fill_disc(16.0, 16.0, 3.5, [255, 248, 224, 255]);
                canvas.set(16, 16, [30, 24, 42, 255]);
            }
            2 => {
                // Compact armored figure
                canvas.fill_rect(10, 4, 12, 10, shade(hi, 0, 255));
                canvas.stroke_rect(10, 4, 12, 10, shade(dk, -12, 255));
                canvas.fill_rect(12, 8, 2, 2, [24, 20, 30, 255]);
                canvas.fill_rect(18, 8, 2, 2, [24, 20, 30, 255]);
                canvas.fill_rect(9, 14, 14, 10, shade(base, 0, 255));
                canvas.fill_rect(10, 24, 4, 6, shade(dk, 0, 255));
                canvas.fill_rect(18, 24, 4, 6, shade(dk, 0, 255));
            }
            _ => {
                // Horned beast sprite
                canvas.draw_line(11, 10, 6, 4, 1, shade(hi, 20, 255));
                canvas.draw_line(21, 10, 26, 4, 1, shade(hi, 20, 255));
                canvas.fill_disc(16.0, 17.0, 9.5, shade(base, 0, 255));
                canvas.stroke_rect(8, 10, 16, 15, shade(dk, -10, 255));
                canvas.fill_rect(11, 14, 3, 3, [255, 226, 78, 255]);
                canvas.fill_rect(18, 14, 3, 3, [255, 226, 78, 255]);
            }
        }
        canvas.into_texture()
    }

    pub fn generate_fallback_projectile(proj_id: u16) -> RgbaTexture {
        let mut canvas = PixelCanvas::new(16, 16);
        let (base, hi, dk) = palette_from_id(0x5555, u32::from(proj_id));
        canvas.fill_disc(8.0, 8.0, 6.5, shade(dk, 0, 210));
        canvas.fill_disc(8.0, 8.0, 4.8, shade(base, 14, 255));
        canvas.fill_disc(8.0, 8.0, 2.4, shade(hi, 30, 255));
        canvas.into_texture()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evil_assets_fit_atlas() {
        let mut manager = AssetManager::new(None);
        if !manager.content_dir.exists() {
            return;
        }
        manager.load_essential_assets().unwrap();
        for id in [173, 193] {
            assert!(manager.get_item_atlas_rect(id).is_some());
        }
        assert_eq!(
            manager.get_npc_atlas_rect(23).map(|r| (r.width, r.height)),
            Some((26, 56))
        );
        assert_eq!(
            manager
                .get_tile_atlas_rect(242)
                .map(|r| (r.width, r.height)),
            Some((324, 1944))
        );
        assert!(manager.get_item_atlas_rect(5486).is_some());
        assert!(manager.get_tile_atlas_rect(17).is_some());
        assert_eq!(
            manager
                .atlas
                .get("UI/Creative/Journey_Toggle")
                .map(|r| (r.width, r.height)),
            Some((34, 32))
        );
        for id in [6, 7, 8, 9, 13, 14, 15, 173, 181, 239, 240, 266, 267] {
            let rect = manager
                .get_npc_atlas_rect(id)
                .expect("Evil NPC must fit in atlas");
            eprintln!("NPC_{id}: {}x{}", rect.width, rect.height);
            assert!(rect.width > 0 && rect.height > 0);
        }
        for id in [31, 37, 41, 43, 44, 199, 203, 204, 240, 617] {
            assert!(manager.get_tile_atlas_rect(id).is_some());
        }
        for id in [7, 8, 9, 94, 95, 96, 97, 98, 99] {
            assert!(
                manager.get_wall_atlas_rect(id).is_some(),
                "Dungeon wall {id} must fit in atlas"
            );
        }
        for id in [
            134, 137, 139, 5365, 5366, 5367, 5368, 5369, 5370, 5371, 5372, 5373,
        ] {
            assert!(
                manager.get_item_atlas_rect(id).is_some(),
                "Dungeon reward {id} must have its native icon"
            );
        }
        let statues = manager
            .atlas
            .get("Extra_198")
            .expect("Native relic statues must fit in atlas");
        assert_eq!((statues.width, statues.height), (50, 1400));
        let dust = manager
            .atlas
            .get("Dust")
            .expect("Native armor particles must fit in atlas");
        assert_eq!((dust.width, dust.height), (1000, 120));
        for id in [
            56, 68, 69, 73, 74, 86, 880, 956, 957, 958, 1329, 1330, 994, 3060, 4015, 4799, 4800,
            5091, 5094,
        ] {
            assert!(
                manager.get_item_atlas_rect(id).is_some(),
                "Evil loot item {id} must have its native sprite"
            );
        }
        assert_eq!(
            manager
                .get_item_atlas_rect(4015)
                .map(|r| (r.width, r.height)),
            Some((28, 26))
        );
        assert_eq!(
            manager
                .get_projectile_atlas_rect(959)
                .map(|r| (r.width, r.height)),
            Some((54, 768))
        );
        assert_eq!(
            manager
                .get_projectile_atlas_rect(971)
                .map(|r| (r.width, r.height)),
            Some((10, 22))
        );
        for name in ["Armor_5", "Armor_6", "Armor_37", "Armor_48"] {
            let body = manager
                .atlas
                .get(name)
                .expect("Native armor body must fit in atlas");
            assert_eq!((body.width, body.height), (360, 224));
        }
        for name in [
            "Armor_Head_57",
            "Armor_Legs_35",
            "Armor_Head_74",
            "Armor_Legs_44",
        ] {
            let armor = manager
                .atlas
                .get(name)
                .expect("Crimson armor must fit in atlas");
            assert_eq!((armor.width, armor.height), (40, 1120));
        }
        for id in [
            20, 21, 22, 23, 24, 26, 30, 31, 32, 33, 35, 36, 47, 67, 206, 207,
        ] {
            let rect = manager
                .atlas
                .get(&format!("Buff_{id}"))
                .expect("Native debuff icon must fit in atlas");
            assert_eq!((rect.width, rect.height), (32, 32));
        }
    }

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
        for id in [2, 3, 4, 7, 8, 9, 94, 95, 96, 97, 98, 99] {
            assert!(
                manager.get_wall_atlas_rect(id).is_some(),
                "Wall {id} missing from atlas"
            );
        }
        for id in [17, 26, 37, 56] {
            assert!(
                manager.get_tile_atlas_rect(id).is_some(),
                "Tile {id} missing from atlas"
            );
        }
        assert_eq!(
            manager
                .get_projectile_atlas_rect(1078)
                .map(|r| (r.width, r.height)),
            Some((16, 54))
        );
        assert!(manager.get_projectile_atlas_rect(4).is_some());
        for id in [2, 5] {
            assert_eq!(
                manager
                    .get_projectile_atlas_rect(id)
                    .map(|r| (r.width, r.height)),
                Some((14, 32))
            );
        }
        assert!(manager.get_item_atlas_rect(51).is_some());
        for id in [655, 923] {
            assert!(manager.get_item_atlas_rect(id).is_some());
        }
        assert_eq!(
            manager
                .get_item_atlas_rect(5322)
                .map(|r| (r.width, r.height)),
            Some((12, 20))
        );
        assert_eq!(
            manager
                .get_tile_atlas_rect(646)
                .map(|r| (r.width, r.height)),
            Some((36, 22))
        );
        assert!(manager.atlas.get("Buff_350").is_some());
        assert_eq!(
            manager.atlas.get("Flame_17").map(|r| (r.width, r.height)),
            Some((18, 22))
        );
        assert_eq!(
            manager.get_tile_atlas_rect(85).map(|r| (r.width, r.height)),
            Some((394, 34))
        );
        for name in ["Tree_Tops_1", "Tree_Tops_5"] {
            assert_eq!(
                manager.atlas.get(name).map(|r| (r.width, r.height)),
                Some((246, 82))
            );
        }
        for name in ["Tree_Branches_1", "Tree_Branches_5"] {
            assert_eq!(
                manager.atlas.get(name).map(|r| (r.width, r.height)),
                Some((84, 126))
            );
        }
        for id in [33, 61, 836, 409] {
            assert!(manager.get_item_atlas_rect(id).is_some());
        }
        for (item, tile) in [
            (619, 157),
            (620, 158),
            (621, 159),
            (911, 208),
            (1729, 253),
            (2503, 321),
            (2504, 322),
            (5215, 635),
        ] {
            assert!(
                manager.get_item_atlas_rect(item).is_some(),
                "Wood item {item} missing from atlas"
            );
            assert!(
                manager.get_tile_atlas_rect(tile).is_some(),
                "Wood tile {tile} missing from atlas"
            );
        }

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
        println!(
            "Shuriken size: {}x{}",
            shuriken_rect.width, shuriken_rect.height
        );
        println!("Demon Eye size: {}x{}", eye_rect.width, eye_rect.height);

        // Verify Items (Gel, Copper Sword)
        assert!(
            manager.get_item_atlas_rect(23).is_some(),
            "Gel (Item 23) missing from atlas"
        );
        assert!(
            manager.get_item_atlas_rect(3508).is_some(),
            "Copper Sword (Item 3508) missing from atlas"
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

    #[test]
    fn test_m10_batch3_assets_fit_atlas() {
        let mut manager = AssetManager::new(None);
        if !manager.content_dir.exists() {
            return;
        }
        manager.load_essential_assets().unwrap();
        for id in [
            13u16, 22, 24, 27, 32, 140, 165, 205, 239, 352, 659, 661, 662,
        ] {
            let rect = manager
                .get_tile_atlas_rect(id)
                .unwrap_or_else(|| panic!("Tile_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [69u16, 71, 81] {
            let rect = manager
                .get_wall_atlas_rect(id)
                .unwrap_or_else(|| panic!("Wall_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [20i16, 54, 316, 631] {
            let rect = manager
                .get_npc_atlas_rect(id)
                .unwrap_or_else(|| panic!("NPC_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for name in ["Ghost", "Flame_0", "ItemFlame_8", "ItemFlame_5322"] {
            let rect = manager
                .atlas
                .get(name)
                .unwrap_or_else(|| panic!("{name} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
    }

    #[test]
    fn test_m11_assets_fit_atlas() {
        let mut manager = AssetManager::new(None);
        if !manager.content_dir.exists() {
            return;
        }
        manager.load_essential_assets().unwrap();
        for (id, width, height) in [
            (719, 10, 18),
            (961, 200, 240),
            (962, 102, 136),
            (965, 80, 84),
        ] {
            let r = manager.get_projectile_atlas_rect(id).unwrap();
            assert_eq!(
                (r.width, r.height),
                (width, height),
                "Native attack sheet {id}"
            );
        }
        for id in [
            60u16, 61, 62, 69, 74, 86, 114, 147, 161, 220, 225, 227, 228, 229, 230, 231, 243, 383,
            384,
        ] {
            let rect = manager
                .get_tile_atlas_rect(id)
                .unwrap_or_else(|| panic!("Tile_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [
            50i16, 535, 222, 210, 211, 668, 42, 43, 51, 52, 56, 58, 204, 219, 47, 53, 57, 464, 465,
            489, 490, 536, 586, 587, 26, 27, 28, 29, 30, 73, 105, 107, 111, 228,
        ] {
            let rect = manager
                .get_npc_atlas_rect(id)
                .unwrap_or_else(|| panic!("NPC_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [
            128u16, 160, 161, 185, 190, 191, 209, 210, 223, 256, 257, 258, 264, 361, 362, 397, 398,
            405, 407, 486, 555, 560, 715, 887, 907, 908, 986, 997, 998, 1121, 1123, 1124, 1125,
            1129, 1130, 1132, 1133, 1134, 1158, 1170, 1309, 1364, 1430, 1578, 1862, 2108, 2361,
            2362, 2363, 2364, 2430, 2431, 2489, 2493, 2502, 2585, 2610, 2888, 3090, 3212, 3213,
            3282, 3285, 3318, 3322, 3323, 3333, 3360, 4038, 4271, 4273, 4325, 4381, 4797, 4802,
            4913, 4927, 4928, 4929, 5000, 5070, 5090, 5095, 5098, 5100, 5101, 5108, 5109, 5110,
            5111, 5113, 5117, 5118, 5119, 5120, 5687, 5688,
        ] {
            let rect = manager
                .get_item_atlas_rect(id)
                .unwrap_or_else(|| panic!("Item_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [
            55u16, 181, 189, 548, 549, 719, 912, 961, 962, 964, 965, 1103, 1104,
        ] {
            let rect = manager
                .get_projectile_atlas_rect(id)
                .unwrap_or_else(|| panic!("Projectile_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for name in [
            "Ninja",
            "Extra_39",
            "Extra_40",
            "Extra_184",
            "Extra_185",
            "Extra_214",
            "Extra_215",
            "Extra_224",
            "UI/UI_BossBar",
        ] {
            let rect = manager
                .atlas
                .get(name)
                .unwrap_or_else(|| panic!("{name} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
    }

    #[test]
    fn test_m12_assets_fit_atlas() {
        let mut manager = AssetManager::new(None);
        if !manager.content_dir.exists() {
            return;
        }
        manager.load_essential_assets().unwrap();
        for id in [
            57u16, 58, 76, 77, 107, 108, 109, 110, 111, 112, 113, 115, 116, 117, 133, 134, 221,
            222, 223,
        ] {
            let rect = manager
                .get_tile_atlas_rect(id)
                .unwrap_or_else(|| panic!("Tile_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [
            24i16, 59, 60, 62, 66, 108, 113, 114, 115, 116, 117, 118, 119, 124,
        ] {
            let rect = manager
                .get_npc_atlas_rect(id)
                .unwrap_or_else(|| panic!("NPC_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [
            99u16, 112, 119, 121, 122, 174, 175, 217, 220, 231, 232, 233, 267, 274, 364, 365, 366,
            367, 381, 382, 391, 426, 434, 435, 489, 490, 491, 502, 520, 521, 1104, 1105, 1106,
            1184, 1185, 1186, 1363, 2112, 2998, 3330, 4912, 4930,
        ] {
            let rect = manager
                .get_item_atlas_rect(id)
                .unwrap_or_else(|| panic!("Item_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for id in [15u16, 19, 26, 45, 46, 83, 100, 848] {
            let rect = manager
                .get_projectile_atlas_rect(id)
                .unwrap_or_else(|| panic!("Projectile_{id} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        for name in ["WallOfFlesh", "NPC_Head_Boss_7"] {
            let rect = manager
                .atlas
                .get(name)
                .unwrap_or_else(|| panic!("{name} must fit in atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
    }

    #[test]
    fn test_standalone_original_assets_load_without_external_files() {
        let manager = AssetManager::new_standalone();
        assert!(manager.is_standalone());
        assert!(
            manager.content_dir.as_os_str().is_empty(),
            "Standalone mode must not reference any external content directory"
        );

        // Verify all cataloged Biome & Hardmode tiles (solid + special) fit within atlas bounds
        let all_tiles: &[u16] = &[
            0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 21, 22, 23, 25, 26, 30, 31,
            41, 43, 44, 53, 57, 58, 59, 60, 75, 107, 108, 109, 111, 117, 134, 135, 136, 137, 142,
            143, 144, 147, 161, 199, 203, 204, 226, 235, 237, 238, 384, 398, 400, 412,
        ];
        for &tile_id in all_tiles {
            let rect = manager
                .get_tile_atlas_rect(tile_id)
                .unwrap_or_else(|| panic!("Standalone Tile_{tile_id} missing from atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        // Solid terrain sheets match 18px-stride framing sheet dimensions (288x270)
        for solid_id in [
            0u16, 1, 2, 6, 7, 8, 9, 22, 23, 25, 30, 41, 43, 44, 53, 57, 58, 59, 60, 75, 107, 108,
            109, 111, 117, 147, 161, 199, 203, 204, 226, 384, 398, 400,
        ] {
            let rect = manager.get_tile_atlas_rect(solid_id).unwrap();
            assert_eq!((rect.width, rect.height), (288, 270));
        }

        // Verify all cataloged background walls (Stone, Dirt, Wood, Dungeon, Obsidian, Lihzahrd)
        for wall_id in [1u16, 2, 4, 7, 8, 9, 14, 87] {
            let rect = manager
                .get_wall_atlas_rect(wall_id)
                .unwrap_or_else(|| panic!("Standalone Wall_{wall_id} missing from atlas"));
            assert_eq!((rect.width, rect.height), (468, 180));
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }

        // Verify sky, parallax mountains (with transparent top sky row), clouds, celestial bodies, logo, and HUD
        for name in [
            "Sun",
            "Moon_0",
            "Logo",
            "Background_0",
            "Background_7",
            "Background_328",
            "Background_329",
            "Cloud_0",
            "Cloud_1",
            "Cloud_2",
            "Heart",
            "Heart2",
            "Mana",
            "Inventory_Back",
            "Inventory_Back9",
            "Inventory_Back14",
            "Tree_Tops_0",
            "Tree_Branches_0",
        ] {
            let rect = manager
                .atlas
                .get(name)
                .unwrap_or_else(|| panic!("Standalone asset {name} missing from atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        assert_eq!(
            manager.atlas.get("Moon_0").map(|r| (r.width, r.height)),
            Some((50, 50))
        );

        // Layered parallax silhouettes must keep their top sky row transparent
        for layer in ["Background_7", "Background_328", "Background_329"] {
            let rect = manager.atlas.get(layer).unwrap();
            let top_row_idx = ((rect.pixel_y * manager.atlas.width + rect.pixel_x) * 4) as usize;
            assert_eq!(
                manager.atlas.pixels[top_row_idx + 3],
                0,
                "{layer} must have a transparent sky above the silhouette"
            );
        }

        // Verify all cataloged items (tools, potions, coins, wiring, fishing, crates, summons, lunar)
        let all_items: &[u16] = &[
            8, 28, 39, 40, 71, 72, 73, 74, 110, 188, 267, 367, 499, 509, 510, 530, 544, 556, 557,
            581, 582, 849, 850, 851, 1141, 1293, 2289, 2291, 2292, 2293, 2294, 2295, 2296, 2334,
            2335, 2336, 2421, 2422, 2673, 3456, 3457, 3458, 3459, 3506, 3507, 3508, 3509, 3601,
            3612, 4961,
        ];
        for &item_id in all_items {
            let rect = manager
                .get_item_atlas_rect(item_id)
                .unwrap_or_else(|| panic!("Standalone Item_{item_id} missing from atlas"));
            assert_eq!((rect.width, rect.height), (32, 32));
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }

        // Verify player layers
        assert!(manager.atlas.get("Player_0_0").is_some());
        assert!(manager.atlas.get("Player_Hair_1").is_some());

        // Verify all cataloged NPCs & Bosses
        let all_npcs: &[i16] = &[
            1, 2, 3, 4, 13, 14, 15, 17, 18, 19, 20, 22, 35, 36, 37, 38, 50, 54, 66, 107, 113, 124,
            125, 126, 127, 134, 222, 228, 245, 262, 266, 369, 370, 398, 422, 439, 493, 507, 517,
            636, 668,
        ];
        for &npc_id in all_npcs {
            let rect = manager
                .get_npc_atlas_rect(npc_id)
                .unwrap_or_else(|| panic!("Standalone NPC_{npc_id} missing from atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
        assert!(
            manager
                .get_npc_atlas_rect(266)
                .unwrap()
                .height
                .is_multiple_of(8),
            "Brain of Cthulhu standalone sheet height must divide evenly across 8 frames"
        );

        // Verify all cataloged Projectiles
        for proj_id in [1u16, 3, 83, 98, 99, 100, 102, 123, 124, 125, 360] {
            let rect = manager
                .get_projectile_atlas_rect(proj_id)
                .unwrap_or_else(|| panic!("Standalone Projectile_{proj_id} missing from atlas"));
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
        }
    }

    #[test]
    fn test_standalone_mode_rejects_external_xnb_probes() {
        let mut manager = AssetManager::new_standalone();
        assert!(manager.is_standalone());

        let err = match manager.load_xnb_texture("Tiles_0") {
            Err(err) => err,
            Ok(_) => panic!("Standalone mode must reject external XNB disk probes"),
        };
        assert!(
            err.contains("Standalone asset mode does not probe external XNB files"),
            "Unexpected error message: {err}"
        );
        assert!(manager
            .load_xnb_texture("UI/Creative/Journey_Toggle")
            .is_err());

        // Calling batch loaders in standalone mode must succeed without probing external files or fonts
        assert!(manager.load_essential_assets().is_ok());
        assert!(manager.load_m11_assets().is_ok());
        assert!(manager.load_m12_assets().is_ok());
        assert!(manager.menu_font.is_none());

        // Non-standalone constructor must report is_standalone() == false
        let external = AssetManager::new(Some(PathBuf::from("nonexistent_horizon_content_dir")));
        assert!(!external.is_standalone());
    }

    #[test]
    fn test_standalone_dynamic_fallback_synthesis_for_uncataloged_assets() {
        let extract_rect_pixels = |mgr: &AssetManager, rect: AtlasRect| -> Vec<u8> {
            let mut out = Vec::with_capacity((rect.width * rect.height * 4) as usize);
            for row in 0..rect.height {
                let start = (((rect.pixel_y + row) * mgr.atlas.width + rect.pixel_x) * 4) as usize;
                out.extend_from_slice(&mgr.atlas.pixels[start..start + (rect.width * 4) as usize]);
            }
            out
        };

        let mut manager = AssetManager::new_standalone();
        let uncataloged_tile = 999u16;
        let uncataloged_wall = 777u16;
        let uncataloged_item = 4321u16;
        let uncataloged_npc = 888i16;
        let uncataloged_proj = 999u16;

        assert!(manager.get_tile_atlas_rect(uncataloged_tile).is_none());
        assert!(manager.get_wall_atlas_rect(uncataloged_wall).is_none());
        assert!(manager.get_item_atlas_rect(uncataloged_item).is_none());
        assert!(manager.get_npc_atlas_rect(uncataloged_npc).is_none());
        assert!(manager
            .get_projectile_atlas_rect(uncataloged_proj)
            .is_none());

        assert!(manager.load_tile_if_exists(uncataloged_tile));
        assert!(manager.load_wall_if_exists(uncataloged_wall));
        assert!(manager.load_item_if_exists(uncataloged_item));
        assert!(manager.load_npc_if_exists(uncataloged_npc));
        assert!(manager.load_projectile_if_exists(uncataloged_proj));

        let rects = [
            *manager.get_tile_atlas_rect(uncataloged_tile).unwrap(),
            *manager.get_wall_atlas_rect(uncataloged_wall).unwrap(),
            *manager.get_item_atlas_rect(uncataloged_item).unwrap(),
            *manager.get_npc_atlas_rect(uncataloged_npc).unwrap(),
            *manager.get_projectile_atlas_rect(uncataloged_proj).unwrap(),
        ];

        for rect in rects {
            assert!(rect.width > 0 && rect.height > 0);
            assert!(rect.pixel_x + rect.width <= manager.atlas.width);
            assert!(rect.pixel_y + rect.height <= manager.atlas.height);
            let px = extract_rect_pixels(&manager, rect);
            let has_opaque = px.as_chunks::<4>().0.iter().any(|c| c[3] > 0);
            let has_non_white = px
                .as_chunks::<4>()
                .0
                .iter()
                .any(|c| c[3] > 0 && (c[0] != 255 || c[1] != 255 || c[2] != 255));
            assert!(has_opaque, "Synthesized fallback sprite must not be empty");
            assert!(
                has_non_white,
                "Synthesized fallback sprite must not be a blank white square"
            );
        }

        // Verify fallback synthesis is 100% deterministic across independent managers
        let mut manager_b = AssetManager::new_standalone();
        assert!(manager_b.load_tile_if_exists(uncataloged_tile));
        assert!(manager_b.load_wall_if_exists(uncataloged_wall));
        assert!(manager_b.load_item_if_exists(uncataloged_item));
        assert!(manager_b.load_npc_if_exists(uncataloged_npc));
        assert!(manager_b.load_projectile_if_exists(uncataloged_proj));

        assert_eq!(
            extract_rect_pixels(
                &manager,
                *manager.get_tile_atlas_rect(uncataloged_tile).unwrap()
            ),
            extract_rect_pixels(
                &manager_b,
                *manager_b.get_tile_atlas_rect(uncataloged_tile).unwrap()
            )
        );
        assert_eq!(
            extract_rect_pixels(
                &manager,
                *manager.get_item_atlas_rect(uncataloged_item).unwrap()
            ),
            extract_rect_pixels(
                &manager_b,
                *manager_b.get_item_atlas_rect(uncataloged_item).unwrap()
            )
        );
        assert_eq!(
            extract_rect_pixels(
                &manager,
                *manager.get_npc_atlas_rect(uncataloged_npc).unwrap()
            ),
            extract_rect_pixels(
                &manager_b,
                *manager_b.get_npc_atlas_rect(uncataloged_npc).unwrap()
            )
        );
        assert_eq!(
            extract_rect_pixels(
                &manager,
                *manager.get_projectile_atlas_rect(uncataloged_proj).unwrap()
            ),
            extract_rect_pixels(
                &manager_b,
                *manager_b
                    .get_projectile_atlas_rect(uncataloged_proj)
                    .unwrap()
            )
        );
    }

    fn build_uncompressed_texture_xnb(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
        let reader_name = "Microsoft.Xna.Framework.Content.Texture2DReader";
        let pixel_bytes = (width * height * 4) as usize;
        let mut out = Vec::with_capacity(64 + reader_name.len() + pixel_bytes);

        // 10-byte uncompressed XNBw5 header (file size patched at the end)
        out.extend_from_slice(b"XNBw");
        out.push(5); // version 5
        out.push(0); // uncompressed flags
        out.extend_from_slice(&0u32.to_le_bytes());

        // Type readers table (1 reader)
        out.push(1);
        out.push(reader_name.len() as u8);
        out.extend_from_slice(reader_name.as_bytes());
        out.extend_from_slice(&0i32.to_le_bytes());

        // Shared resources count = 0, primary reader id = 1
        out.push(0);
        out.push(1);

        // Texture2D payload (SurfaceFormat.Color = 0, 1 mip level)
        out.extend_from_slice(&0i32.to_le_bytes());
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        out.extend_from_slice(&1i32.to_le_bytes());
        out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
        for _ in 0..(width * height) {
            out.extend_from_slice(&rgba);
        }

        let total_len = out.len() as u32;
        out[6..10].copy_from_slice(&total_len.to_le_bytes());
        out
    }

    struct TempAssetDir(PathBuf);

    impl TempAssetDir {
        fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "horizon_t_lazy_xnb_{label}_{}_{}",
                std::process::id(),
                id
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("create temp XNB directory");
            Self(dir)
        }

        fn write_xnb(&self, relative_stem: &str, width: u32, height: u32, rgba: [u8; 4]) {
            let path = self.0.join(format!("{relative_stem}.xnb"));
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("create nested temp XNB directory");
            }
            let bytes = build_uncompressed_texture_xnb(width, height, rgba);
            std::fs::write(&path, bytes).expect("write synthetic XNB");
        }
    }

    impl Drop for TempAssetDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn test_lazy_xnb_standalone_zero_disk_probes_and_existing_entries() {
        let mut manager = AssetManager::new_standalone();
        assert!(!manager.is_atlas_dirty());
        assert_eq!(manager.missing_asset_count(), 0);

        // Already-registered standalone entries return immediately with zero disk probes
        assert!(manager.ensure_tile_loaded(0).is_some());
        assert!(manager.ensure_wall_loaded(1).is_some());
        assert!(manager.ensure_item_loaded(3508).is_some());
        assert!(manager.ensure_npc_loaded(1).is_some());
        assert!(manager.ensure_projectile_loaded(1).is_some());
        assert!(manager.ensure_background_loaded(0).is_some());

        // Uncataloged assets return None with zero disk probes and keep missing_assets empty
        assert_eq!(manager.ensure_tile_loaded(699), None);
        assert_eq!(manager.ensure_wall_loaded(310), None);
        assert_eq!(manager.ensure_item_loaded(5400), None);
        assert_eq!(manager.ensure_npc_loaded(680), None);
        assert_eq!(manager.ensure_projectile_loaded(1050), None);
        assert_eq!(manager.ensure_buff_loaded(333), None);
        assert_eq!(manager.ensure_background_loaded(300), None);
        assert_eq!(manager.ensure_xnb_loaded("TownNPCs/Guide_Default"), None);

        assert_eq!(
            manager.missing_asset_count(),
            0,
            "Standalone mode must never probe disk or populate missing_assets"
        );
        assert!(!manager.is_atlas_dirty());
        assert!(!manager.take_atlas_dirty());
    }

    #[test]
    fn test_lazy_xnb_negative_cache_prevents_repeated_disk_probes() {
        let temp = TempAssetDir::new("neg_cache");
        let mut manager = AssetManager::new(Some(temp.0.clone()));
        assert!(!manager.is_standalone());

        // Non-positive NPC IDs are rejected without polluting missing_assets
        assert_eq!(manager.ensure_npc_loaded(0), None);
        assert_eq!(manager.ensure_npc_loaded(-12), None);
        assert_eq!(manager.missing_asset_count(), 0);

        // First probe misses on disk and populates negative cache
        assert_eq!(manager.ensure_tile_loaded(701), None);
        assert!(manager.is_asset_marked_missing("Tiles_701"));
        assert_eq!(manager.missing_asset_count(), 1);
        assert!(!manager.is_atlas_dirty());

        // Even if a file later appears at the same path, the negative cache skips re-probing
        temp.write_xnb("Tiles_701", 16, 16, [255, 0, 0, 255]);
        assert_eq!(manager.ensure_tile_loaded(701), None);
        assert!(!manager.is_atlas_dirty());
        assert!(manager.get_tile_atlas_rect(701).is_none());
    }

    #[test]
    fn test_lazy_xnb_dynamic_loading_registers_maps_and_tracks_atlas_dirty() {
        let temp = TempAssetDir::new("dynamic_load");
        temp.write_xnb("Tiles_702", 18, 18, [200, 120, 60, 255]);
        temp.write_xnb("Wall_310", 36, 36, [90, 110, 150, 255]);
        temp.write_xnb("Item_5401", 24, 24, [240, 200, 50, 255]);
        temp.write_xnb("NPC_680", 32, 48, [120, 220, 140, 255]);
        temp.write_xnb("Projectile_1050", 14, 14, [255, 80, 180, 255]);
        temp.write_xnb("Buff_345", 32, 32, [80, 190, 255, 255]);
        temp.write_xnb("Background_301", 64, 32, [40, 60, 120, 255]);
        temp.write_xnb("UI/CustomBadge", 20, 20, [255, 255, 255, 255]);

        let mut manager = AssetManager::new(Some(temp.0.clone()));
        assert!(!manager.is_atlas_dirty());

        let tile_rect = manager
            .ensure_tile_loaded(702)
            .expect("Tiles_702 must load lazily");
        assert_eq!((tile_rect.width, tile_rect.height), (18, 18));
        assert_eq!(
            manager.tile_to_atlas.get(&702).map(String::as_str),
            Some("Tiles_702")
        );
        assert!(manager.is_atlas_dirty());
        assert!(manager.take_atlas_dirty());
        assert!(!manager.take_atlas_dirty());

        // Subsequent call returns cached AtlasRect without dirtying the atlas again
        assert_eq!(manager.ensure_tile_loaded(702), Some(tile_rect));
        assert!(!manager.is_atlas_dirty());

        let wall_rect = manager
            .ensure_wall_loaded(310)
            .expect("Wall_310 must load lazily");
        assert_eq!((wall_rect.width, wall_rect.height), (36, 36));
        assert_eq!(manager.get_wall_atlas_rect(310), Some(&wall_rect));
        assert!(manager.take_atlas_dirty());

        let item_rect = manager
            .ensure_item_loaded(5401)
            .expect("Item_5401 must load lazily");
        assert_eq!((item_rect.width, item_rect.height), (24, 24));
        assert_eq!(manager.get_item_atlas_rect(5401), Some(&item_rect));
        assert!(manager.take_atlas_dirty());

        let npc_rect = manager
            .ensure_npc_loaded(680)
            .expect("NPC_680 must load lazily");
        assert_eq!((npc_rect.width, npc_rect.height), (32, 48));
        assert_eq!(manager.get_npc_atlas_rect(680), Some(&npc_rect));
        assert!(manager.take_atlas_dirty());

        let proj_rect = manager
            .ensure_projectile_loaded(1050)
            .expect("Projectile_1050 must load lazily");
        assert_eq!((proj_rect.width, proj_rect.height), (14, 14));
        assert_eq!(manager.get_projectile_atlas_rect(1050), Some(&proj_rect));
        assert!(manager.take_atlas_dirty());

        let buff_rect = manager
            .ensure_buff_loaded(345)
            .expect("Buff_345 must load lazily");
        assert_eq!((buff_rect.width, buff_rect.height), (32, 32));
        assert_eq!(manager.get_buff_atlas_rect(345), Some(&buff_rect));
        assert!(manager.take_atlas_dirty());

        let bg_rect = manager
            .ensure_background_loaded(301)
            .expect("Background_301 must load lazily");
        assert_eq!((bg_rect.width, bg_rect.height), (64, 32));
        assert_eq!(manager.get_background_atlas_rect(301), Some(&bg_rect));
        assert!(manager.take_atlas_dirty());

        let ui_rect = manager
            .ensure_xnb_loaded("UI/CustomBadge")
            .expect("nested XNB must load lazily");
        assert_eq!((ui_rect.width, ui_rect.height), (20, 20));
        assert!(manager.take_atlas_dirty());
        assert!(!manager.is_atlas_dirty());
        assert_eq!(manager.ensure_xnb_loaded("UI/CustomBadge"), Some(ui_rect));
        assert!(!manager.is_atlas_dirty());
    }

    #[test]
    fn test_lazy_xnb_loads_arbitrary_retail_1_4_5_0_assets_if_present() {
        let mut manager = AssetManager::new(None);
        if !manager.content_dir.exists() {
            return;
        }
        let tile = manager
            .ensure_tile_loaded(663)
            .expect("Retail Tiles_663.xnb must load on demand");
        assert!(tile.width > 0 && tile.height > 0);
        let item = manager
            .ensure_item_loaded(5400)
            .expect("Retail Item_5400.xnb must load on demand");
        assert!(item.width > 0 && item.height > 0);
        let buff = manager
            .ensure_buff_loaded(333)
            .expect("Retail Buff_333.xnb must load on demand");
        assert!(buff.width > 0 && buff.height > 0);
        let bg = manager
            .ensure_background_loaded(300)
            .expect("Retail Background_300.xnb must load on demand");
        assert!(bg.width > 0 && bg.height > 0);
        assert!(manager.take_atlas_dirty());
        assert!(!manager.take_atlas_dirty());
    }

    #[test]
    fn test_extended_lazy_xnb_categories_standalone_zero_disk_probes() {
        let mut manager = AssetManager::new_standalone();
        assert!(!manager.is_atlas_dirty());
        assert_eq!(manager.missing_asset_count(), 0);

        // Already-registered standalone UI entry hits cache with zero disk probes
        assert!(manager
            .ensure_ui_loaded("Minimap/Golden/MinimapFrame")
            .is_some());
        assert!(manager
            .ensure_ui_loaded("UI/Minimap/Golden/MinimapFrame")
            .is_some());

        // Unloaded retail categories return None with zero disk probes and keep missing_assets empty
        assert_eq!(manager.ensure_wings_loaded(1), None);
        assert_eq!(manager.ensure_mount_loaded(1), None);
        assert_eq!(manager.ensure_armor_head_loaded(1), None);
        assert_eq!(manager.ensure_armor_body_loaded(1), None);
        assert_eq!(manager.ensure_armor_legs_loaded(1), None);
        assert_eq!(manager.ensure_gore_loaded(1), None);
        assert_eq!(manager.ensure_ui_loaded("Bestiary/Icon_Rank_Light"), None);
        assert_eq!(manager.ensure_town_npc_loaded("Guide_Default"), None);
        assert_eq!(manager.ensure_ui_loaded(""), None);
        assert_eq!(manager.ensure_town_npc_loaded(""), None);

        assert_eq!(
            manager.missing_asset_count(),
            0,
            "Standalone mode must never probe disk or populate missing_assets"
        );
        assert!(!manager.is_atlas_dirty());
        assert!(!manager.take_atlas_dirty());
    }

    #[test]
    fn test_extended_lazy_xnb_categories_dynamic_load_and_negative_cache() {
        let temp = TempAssetDir::new("extended_categories");
        temp.write_xnb("Wings_12", 40, 224, [180, 210, 255, 255]);
        temp.write_xnb("Mount_7", 64, 48, [160, 110, 70, 255]);
        temp.write_xnb("Armor_Head_9", 40, 56, [210, 175, 60, 255]);
        temp.write_xnb("Armor/Armor_9", 40, 56, [200, 165, 55, 255]);
        temp.write_xnb("Armor_Legs_9", 40, 56, [190, 155, 50, 255]);
        temp.write_xnb("Gore_42", 24, 24, [190, 40, 50, 255]);
        temp.write_xnb("UI/Bestiary/Icon_Rank_Light", 22, 22, [255, 230, 80, 255]);
        temp.write_xnb("TownNPCs/Guide_Default", 40, 56, [90, 150, 110, 255]);

        let mut manager = AssetManager::new(Some(temp.0.clone()));
        assert!(!manager.is_atlas_dirty());

        let wings = manager
            .ensure_wings_loaded(12)
            .expect("Wings_12 must load lazily");
        assert_eq!((wings.width, wings.height), (40, 224));
        assert!(manager.take_atlas_dirty());
        assert_eq!(manager.ensure_wings_loaded(12), Some(wings));
        assert!(!manager.is_atlas_dirty());

        let mount = manager
            .ensure_mount_loaded(7)
            .expect("Mount_7 must load lazily");
        assert_eq!((mount.width, mount.height), (64, 48));
        assert!(manager.take_atlas_dirty());

        let head = manager
            .ensure_armor_head_loaded(9)
            .expect("Armor_Head_9 must load lazily");
        assert_eq!((head.width, head.height), (40, 56));
        assert!(manager.take_atlas_dirty());

        let body = manager
            .ensure_armor_body_loaded(9)
            .expect("Armor/Armor_9 must load lazily");
        assert_eq!((body.width, body.height), (40, 56));
        assert!(manager.take_atlas_dirty());

        let legs = manager
            .ensure_armor_legs_loaded(9)
            .expect("Armor_Legs_9 must load lazily");
        assert_eq!((legs.width, legs.height), (40, 56));
        assert!(manager.take_atlas_dirty());

        let gore = manager
            .ensure_gore_loaded(42)
            .expect("Gore_42 must load lazily");
        assert_eq!((gore.width, gore.height), (24, 24));
        assert!(manager.take_atlas_dirty());

        let ui = manager
            .ensure_ui_loaded("Bestiary/Icon_Rank_Light")
            .expect("UI/Bestiary/Icon_Rank_Light must load lazily");
        assert_eq!((ui.width, ui.height), (22, 22));
        assert!(manager.take_atlas_dirty());
        assert_eq!(
            manager.ensure_ui_loaded("UI/Bestiary/Icon_Rank_Light"),
            Some(ui)
        );
        assert!(!manager.is_atlas_dirty());

        let town = manager
            .ensure_town_npc_loaded("Guide_Default")
            .expect("TownNPCs/Guide_Default must load lazily");
        assert_eq!((town.width, town.height), (40, 56));
        assert!(manager.take_atlas_dirty());
        assert_eq!(
            manager.ensure_town_npc_loaded("TownNPCs/Guide_Default"),
            Some(town)
        );
        assert!(!manager.is_atlas_dirty());

        // Missing entries are negatively cached and do not dirty the atlas
        assert_eq!(manager.ensure_wings_loaded(999), None);
        assert!(manager.is_asset_marked_missing("Wings_999"));
        assert_eq!(manager.ensure_gore_loaded(9999), None);
        assert!(manager.is_asset_marked_missing("Gore_9999"));
        assert!(!manager.is_atlas_dirty());
    }

    #[test]
    fn test_extended_lazy_xnb_categories_load_readonly_retail_assets_if_present() {
        let mut manager = AssetManager::new(None);
        if !manager.content_dir.exists() {
            return;
        }

        let wings = manager
            .ensure_wings_loaded(1)
            .expect("Retail Wings_1.xnb must load on demand");
        assert!(wings.width > 0 && wings.height > 0);
        assert!(manager.take_atlas_dirty());

        let head = manager
            .ensure_armor_head_loaded(1)
            .expect("Retail Armor_Head_1.xnb must load on demand");
        assert!(head.width > 0 && head.height > 0);
        assert!(manager.take_atlas_dirty());

        let body = manager
            .ensure_armor_body_loaded(1)
            .expect("Retail Armor/Armor_1.xnb must load on demand");
        assert!(body.width > 0 && body.height > 0);
        assert!(manager.take_atlas_dirty());

        let legs = manager
            .ensure_armor_legs_loaded(1)
            .expect("Retail Armor_Legs_1.xnb must load on demand");
        assert!(legs.width > 0 && legs.height > 0);
        assert!(manager.take_atlas_dirty());

        let gore = manager
            .ensure_gore_loaded(1)
            .expect("Retail Gore_1.xnb must load on demand");
        assert!(gore.width > 0 && gore.height > 0);
        assert!(manager.take_atlas_dirty());

        let ui = manager
            .ensure_ui_loaded("Bestiary/Icon_Rank_Light")
            .expect("Retail UI/Bestiary/Icon_Rank_Light.xnb must load on demand");
        assert!(ui.width > 0 && ui.height > 0);
        assert!(manager.take_atlas_dirty());

        let town = manager
            .ensure_town_npc_loaded("Guide_Default")
            .expect("Retail TownNPCs/Guide_Default.xnb must load on demand");
        assert!(town.width > 0 && town.height > 0);
        assert!(manager.take_atlas_dirty());
        assert!(!manager.take_atlas_dirty());
    }

    #[test]
    fn test_standalone_rgb_color_fallback_tiles_and_walls_zero_disk_probes() {
        let sample_cell_rgb_avg =
            |mgr: &AssetManager, rect: AtlasRect, ox: u32, oy: u32, w: u32, h: u32| -> [u8; 3] {
                let mut sums = [0u64; 3];
                let mut count = 0u64;
                for dy in 0..h {
                    for dx in 0..w {
                        let px = rect.pixel_x + ox + dx;
                        let py = rect.pixel_y + oy + dy;
                        let idx = ((py * mgr.atlas.width + px) * 4) as usize;
                        assert_eq!(
                            mgr.atlas.pixels[idx + 3],
                            255,
                            "tile/wall pixel must be opaque"
                        );
                        sums[0] += u64::from(mgr.atlas.pixels[idx]);
                        sums[1] += u64::from(mgr.atlas.pixels[idx + 1]);
                        sums[2] += u64::from(mgr.atlas.pixels[idx + 2]);
                        count += 1;
                    }
                }
                [
                    (sums[0] / count) as u8,
                    (sums[1] / count) as u8,
                    (sums[2] / count) as u8,
                ]
            };

        // 1. Standalone mode: zero disk probes, crisp exact-RGB tile & wall sheets
        let mut standalone = AssetManager::new_standalone();
        assert!(!standalone.is_atlas_dirty());

        let tile_rgb = [180, 72, 210];
        let tile_rect = standalone
            .ensure_standalone_tile_color(731, tile_rgb)
            .expect("standalone RGB tile sheet must synthesize");
        assert_eq!((tile_rect.width, tile_rect.height), (288, 270));
        assert_eq!(standalone.get_tile_atlas_rect(731), Some(&tile_rect));
        assert!(standalone.take_atlas_dirty());
        assert_eq!(standalone.missing_asset_count(), 0);

        // Interior cell (1, 1) averages close to requested RGB and has shaded grain (non-uniform)
        let avg = sample_cell_rgb_avg(&standalone, tile_rect, 18, 18, 16, 16);
        for c in 0..3 {
            let diff = avg[c].abs_diff(tile_rgb[c]);
            assert!(
                diff <= 24,
                "Tile channel {c} avg {} drifted too far from requested {}",
                avg[c],
                tile_rgb[c]
            );
        }

        // Repeat call is idempotent and does not re-dirty the atlas
        assert_eq!(
            standalone.ensure_standalone_tile_color(731, [10, 10, 10]),
            Some(tile_rect)
        );
        assert!(!standalone.is_atlas_dirty());

        let wall_rgb = [64, 152, 188];
        let wall_rect = standalone
            .ensure_standalone_wall_color(341, wall_rgb)
            .expect("standalone RGB wall sheet must synthesize");
        assert_eq!((wall_rect.width, wall_rect.height), (144, 72));
        assert_eq!(standalone.get_wall_atlas_rect(341), Some(&wall_rect));
        assert!(standalone.take_atlas_dirty());
        assert_eq!(standalone.missing_asset_count(), 0);

        // Verify all 3 renderer interior wall variation cores (44,44), (80,44), (116,44) match RGB
        for fx in [44u32, 80, 116] {
            let wall_avg = sample_cell_rgb_avg(&standalone, wall_rect, fx, 44, 16, 16);
            for c in 0..3 {
                let diff = wall_avg[c].abs_diff(wall_rgb[c]);
                assert!(
                    diff <= 24,
                    "Wall variation fx={fx} channel {c} avg {} drifted from {}",
                    wall_avg[c],
                    wall_rgb[c]
                );
            }
        }
        assert_eq!(
            standalone.ensure_standalone_wall_color(341, [0, 0, 0]),
            Some(wall_rect)
        );
        assert!(!standalone.is_atlas_dirty());

        // 2. Non-standalone mode with missing XNB directory: still works with ZERO disk probes!
        let mut missing_retail =
            AssetManager::new(Some(PathBuf::from("nonexistent_rgb_fallback_dir")));
        let fallback_tile = missing_retail
            .ensure_standalone_tile_color(732, [220, 160, 50])
            .expect("RGB fallback works in non-standalone mode too");
        assert_eq!((fallback_tile.width, fallback_tile.height), (288, 270));
        let fallback_wall = missing_retail
            .ensure_standalone_wall_color(342, [90, 140, 80])
            .expect("RGB wall fallback works in non-standalone mode too");
        assert_eq!((fallback_wall.width, fallback_wall.height), (144, 72));
        assert!(missing_retail.take_atlas_dirty());
        assert_eq!(
            missing_retail.missing_asset_count(),
            0,
            "RGB fallback generators must never probe disk"
        );
    }
}
