//! Explicit, unsaved integration scenes. They exercise live simulation before GPU capture.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvilScene {
    Eater,
    EaterExpert,
    EaterTrial,
    BrainTrial,
    EaterFirstTrial,
    BrainFirstTrial,
    VanityPet(ItemId),
    Split,
    Brain,
    BrainPhaseTwo,
    Enemies,
    Meteor,
    NaturalEvil,
    OrbWeapons,
    Inventory,
    Rewards,
    Gear,
    Decorations,
    Mask(ItemId),
    Variants,
    ArmorEffects(bool),
    WorthyBrain(bool),
    SeedEater(bool),
    AncientArmor,
    RareRewards,
    Tentacle,
    Journey(u8),
    SkyblockFlight,
    SparseFlight,
    DungeonRewards,
    JourneyControls(bool),
    RemixEnemies(bool),
    HotBlocks(bool),
    MeteorHeads(u8),
    MeteorTerrain(u8),
    MeteorShower(bool),
    EvilCrafting(bool),
    EvilWood,
    Arrows(bool),
    EvilTrees(bool),
    EvilBow(bool),
    Retreat(bool),
    Devourer(bool),
    BiomeTransition,
    GroundSpawns(bool),
    SafeSpawns,
    HousingWalls(bool),
    SpecialSpawns(u8),
    CandleUse(bool),
    CandleCraft(bool),
    CandleLight,
    CraftingMenu(bool),
    M11Summon(u8),
    M11Event(u8),
    M11Attack(u8),
    M11Doors,
    M11Town(u8),
}

impl EvilScene {
    pub fn from_args(args: &[String]) -> Result<Option<Self>, String> {
        let flags = [
            ("--test-eater", Self::Eater),
            ("--test-eater-expert", Self::EaterExpert),
            ("--test-eater-trial", Self::EaterTrial),
            ("--test-brain-trial", Self::BrainTrial),
            ("--test-eater-first-trial", Self::EaterFirstTrial),
            ("--test-brain-first-trial", Self::BrainFirstTrial),
            (
                "--test-pet-baby-eater",
                Self::VanityPet(ItemId::EATERS_BONE),
            ),
            (
                "--test-pet-face-monster",
                Self::VanityPet(ItemId::BONE_RATTLE),
            ),
            (
                "--test-pet-eater-worm",
                Self::VanityPet(ItemId::WRITHING_REMAINS),
            ),
            (
                "--test-pet-spider-brain",
                Self::VanityPet(ItemId::BRAIN_IN_A_JAR),
            ),
            ("--test-eater-split", Self::Split),
            ("--test-brain", Self::Brain),
            ("--test-brain-phase2", Self::BrainPhaseTwo),
            ("--test-evil-enemies", Self::Enemies),
            ("--test-meteor", Self::Meteor),
            ("--test-natural-evil", Self::NaturalEvil),
            ("--test-orb-weapons", Self::OrbWeapons),
            ("--test-inventory", Self::Inventory),
            ("--test-evil-rewards", Self::Rewards),
            ("--test-evil-gear", Self::Gear),
            ("--test-evil-decorations", Self::Decorations),
            ("--test-eater-mask", Self::Mask(ItemId(2111))),
            ("--test-brain-mask", Self::Mask(ItemId(2104))),
            ("--test-evil-variants", Self::Variants),
            ("--test-shadow-effects", Self::ArmorEffects(false)),
            ("--test-crimson-effects", Self::ArmorEffects(true)),
            ("--test-worthy-brain", Self::WorthyBrain(false)),
            ("--test-worthy-brain-phase2", Self::WorthyBrain(true)),
            ("--test-worthy-eater", Self::SeedEater(true)),
            ("--test-celebration-eater", Self::SeedEater(false)),
            ("--test-ancient-shadow", Self::AncientArmor),
            ("--test-pet-pig", Self::VanityPet(ItemId::MONSTER_MEAT)),
            ("--test-evil-rare-rewards", Self::RareRewards),
            ("--test-tentacle-spike", Self::Tentacle),
            ("--test-journey-eater", Self::Journey(0)),
            ("--test-journey-brain-expert", Self::Journey(1)),
            ("--test-journey-eater-master", Self::Journey(2)),
            ("--test-journey-worthy-brain", Self::Journey(3)),
            ("--test-legendary-eater", Self::Journey(4)),
            ("--test-skyblock-eater", Self::SkyblockFlight),
            ("--test-sparse-eater", Self::SparseFlight),
            ("--test-dungeon-rewards", Self::DungeonRewards),
            ("--test-journey-controls", Self::JourneyControls(false)),
            (
                "--test-journey-worthy-controls",
                Self::JourneyControls(true),
            ),
            ("--test-remix-evil", Self::RemixEnemies(false)),
            ("--test-zenith-evil", Self::RemixEnemies(true)),
            ("--test-meteor-burning", Self::HotBlocks(false)),
            ("--test-obsidian-skull", Self::HotBlocks(true)),
            ("--test-meteor-heads", Self::MeteorHeads(0)),
            ("--test-meteor-fire", Self::MeteorHeads(1)),
            ("--test-meteor-art", Self::MeteorHeads(2)),
            ("--test-meteor-terrain", Self::MeteorTerrain(0)),
            ("--test-meteor-bomb", Self::MeteorTerrain(1)),
            ("--test-meteor-bomb-hard", Self::MeteorTerrain(2)),
            ("--test-meteor-shower", Self::MeteorShower(false)),
            ("--test-meteor-impact", Self::MeteorShower(true)),
            ("--test-evil-furnace", Self::EvilCrafting(false)),
            ("--test-evil-wood", Self::EvilWood),
            ("--test-flaming-arrows", Self::Arrows(false)),
            ("--test-jester-arrows", Self::Arrows(true)),
            ("--test-corrupt-trees", Self::EvilTrees(false)),
            ("--test-crimson-trees", Self::EvilTrees(true)),
            ("--test-ebonwood-bow", Self::EvilBow(false)),
            ("--test-shadewood-bow", Self::EvilBow(true)),
            ("--test-eater-retreat", Self::Retreat(false)),
            ("--test-brain-retreat", Self::Retreat(true)),
            ("--test-devourer", Self::Devourer(false)),
            ("--test-remix-devourer", Self::Devourer(true)),
            ("--test-biome-transition", Self::BiomeTransition),
            ("--test-corrupt-spawns", Self::GroundSpawns(false)),
            ("--test-crimson-spawns", Self::GroundSpawns(true)),
            ("--test-safe-spawns", Self::SafeSpawns),
            ("--test-housing", Self::HousingWalls(false)),
            ("--test-housing-valid", Self::HousingWalls(true)),
            ("--test-special-spawns", Self::SpecialSpawns(0)),
            ("--test-held-shadow-candle", Self::SpecialSpawns(1)),
            ("--test-placed-shadow-candle", Self::SpecialSpawns(2)),
            ("--test-shadow-candle-off", Self::CandleUse(false)),
            ("--test-shadow-candle-use", Self::CandleUse(true)),
            ("--test-shadow-candle-demonite", Self::CandleCraft(false)),
            ("--test-shadow-candle-crimtane", Self::CandleCraft(true)),
            ("--test-shadow-candle-light", Self::CandleLight),
            ("--test-unholy-arrows", Self::EvilCrafting(true)),
            ("--test-crafting-menu", Self::CraftingMenu(false)),
            ("--test-crafting-page", Self::CraftingMenu(true)),
            ("--test-event-doors", Self::M11Doors),
            ("--test-goblin-rescue", Self::M11Town(0)),
            ("--test-witch-doctor", Self::M11Town(1)),
            ("--test-queen-stingers", Self::M11Attack(0)),
            ("--test-deer-spikes", Self::M11Attack(1)),
            ("--test-deer-debris", Self::M11Attack(2)),
            ("--test-deer-hands", Self::M11Attack(3)),
            ("--test-blood-moon", Self::M11Event(0)),
            ("--test-goblin-army", Self::M11Event(1)),
            ("--test-larva", Self::M11Event(2)),
            ("--test-jungle-spawns", Self::M11Event(3)),
            ("--test-king-slime", Self::M11Summon(0)),
            ("--test-queen-bee", Self::M11Summon(1)),
            ("--test-deerclops", Self::M11Summon(2)),
        ];
        let scenes: Vec<_> = flags
            .iter()
            .filter(|(flag, _)| args.iter().any(|a| a == flag))
            .map(|(_, scene)| *scene)
            .collect();
        if scenes.len() > 1 {
            return Err("Select one evil verification scene per capture".into());
        }
        Ok(scenes.first().copied())
    }
}

impl EngineState {
    pub fn prepare_evil_capture(
        &mut self,
        scene: EvilScene,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        if let EvilScene::M11Town(kind) = scene {
            return self.prepare_m11_town_capture(kind, camera);
        }
        if scene == EvilScene::M11Doors {
            return self.prepare_m11_door_capture(camera);
        }
        if let EvilScene::M11Attack(kind) = scene {
            return self.prepare_m11_attack_capture(kind, camera);
        }
        if let EvilScene::M11Event(kind) = scene {
            return self.prepare_m11_event_capture(kind, camera);
        }
        if let EvilScene::M11Summon(kind) = scene {
            return self.prepare_m11_summon_capture(kind, camera);
        }
        if let EvilScene::CraftingMenu(page) = scene {
            return self.prepare_crafting_menu_capture(page, camera);
        }
        if scene == EvilScene::EvilWood {
            return self.prepare_wood_material_capture(camera);
        }
        if let EvilScene::Arrows(jester) = scene {
            return self.prepare_arrow_capture(jester, camera);
        }
        if let EvilScene::EvilTrees(crimson) = scene {
            return self.prepare_evil_tree_capture(crimson, camera);
        }
        if let EvilScene::EvilBow(crimson) = scene {
            return self.prepare_evil_bow_capture(crimson, camera);
        }
        if let EvilScene::Retreat(crimson) = scene {
            return self.prepare_evil_retreat_capture(crimson, camera);
        }
        if let EvilScene::Devourer(remix) = scene {
            return self.prepare_devourer_capture(remix, camera);
        }
        if scene == EvilScene::BiomeTransition {
            return self.prepare_biome_transition_capture(camera);
        }
        if let EvilScene::GroundSpawns(crimson) = scene {
            return self.prepare_evil_spawn_capture(crimson, camera);
        }
        if scene == EvilScene::SafeSpawns {
            return self.prepare_safe_spawn_capture(camera);
        }
        if let EvilScene::HousingWalls(valid) = scene {
            return self.prepare_housing_wall_capture(valid, camera);
        }
        if let EvilScene::SpecialSpawns(mode) = scene {
            return self.prepare_special_spawn_capture(mode, camera);
        }
        if let EvilScene::CandleUse(mine) = scene {
            return self.prepare_candle_use_capture(mine, camera);
        }
        if let EvilScene::CandleCraft(crimson) = scene {
            return self.prepare_candle_crafting_capture(crimson, camera);
        }
        if scene == EvilScene::CandleLight {
            return self.prepare_candle_light_capture(camera);
        }
        if let EvilScene::EvilCrafting(arrows) = scene {
            return self.prepare_evil_crafting_capture(arrows, camera);
        }
        if let EvilScene::MeteorShower(impact) = scene {
            return self.prepare_meteor_shower_capture(impact, camera);
        }
        if let EvilScene::MeteorTerrain(variant) = scene {
            return self.prepare_meteor_terrain_capture(variant, camera);
        }
        if let EvilScene::MeteorHeads(variant) = scene {
            return self.prepare_meteor_head_capture(variant, camera);
        }
        if let EvilScene::HotBlocks(protected) = scene {
            return self.prepare_hot_block_capture(protected, camera);
        }
        if let EvilScene::RemixEnemies(zenith) = scene {
            self.world_header.game_mode = 0;
            self.world_header.remix_world = true;
            self.world_header.zenith_world = zenith;
            self.world_header.get_good_world = zenith;
            self.sync_evil_world_rules();
            self.prepare_evil_capture(EvilScene::Enemies, camera)?;
            let eater = self
                .entities
                .npcs
                .iter()
                .find(|n| n.npc_type == NpcId::EATER_OF_SOULS)
                .ok_or("Missing Remix Eater")?;
            if !eater.remix_world || eater.max_hp != if zenith { 104 } else { 52 } {
                return Err("Remix enemy stat rules were not applied at spawn".into());
            }
            self.entities.status_messages.clear();
            self.entities.status(if zenith {"Zenith enemies: combined Remix sizes/stats and Worthy difficulty (unsaved fixture)"} else {"Remix enemies: increased sizes/stats, shared Devourer life and faster Face Monster (unsaved fixture)"});
            self.recompute_lighting();
            return Ok(());
        }
        if let EvilScene::JourneyControls(worthy) = scene {
            return self.prepare_journey_control_capture(worthy, camera);
        }
        if matches!(
            scene,
            EvilScene::SkyblockFlight | EvilScene::SparseFlight | EvilScene::DungeonRewards
        ) {
            return self.prepare_special_world_capture(
                scene != EvilScene::DungeonRewards,
                scene == EvilScene::SkyblockFlight,
                camera,
            );
        }
        if scene == EvilScene::Decorations {
            return self.prepare_decoration_capture(camera);
        }
        if let EvilScene::Journey(variant) = scene {
            self.world_header.game_mode = if variant == 4 { 2 } else { 3 };
            self.world_header.get_good_world = variant >= 3;
            self.world_header.zenith_world = false;
            self.world_header.celebration_world = false;
            let slider = [0.5, 2.0, 3.0, 0.5, 3.0][usize::from(variant)];
            self.world_header
                .set_journey_difficulty_factor(slider)
                .map_err(|e| e.to_string())?;
            let crimson = matches!(variant, 1 | 3);
            self.prepare_evil_capture(
                if crimson {
                    EvilScene::Brain
                } else {
                    EvilScene::Eater
                },
                camera,
            )?;
            let factor = self.difficulty_factor();
            let boss = self
                .entities
                .boss_hud_snapshot()
                .ok_or("Difficulty fixture lost its boss")?;
            let expected = [5025, 2125, 19296, 1688, 25704][usize::from(variant)];
            if boss.max_hp != expected {
                return Err(format!(
                    "Difficulty factor {factor}: expected {expected} max HP, got {}",
                    boss.max_hp
                ));
            }
            self.entities.status(format!("{}: {factor:.2}x effective difficulty, native encounter and saved-power decoding (unsaved fixture)",if variant==4 {"Legendary Eater"} else {"Journey"}));
            return Ok(());
        }
        if scene == EvilScene::RareRewards {
            self.prepare_evil_capture(EvilScene::AncientArmor, camera)?;
            self.player.inventory.slots[0] = Item::new(ItemId::BURGER, 2);
            self.player.inventory.slots[1] = Item::new(ItemId::MONSTER_MEAT, 1);
            self.player.inventory.slots[2] = Item::new(ItemId::TENTACLE_SPIKE, 1);
            self.player.inventory.select_slot(0);
            self.tick(
                71,
                &PlayerInput::idle(),
                &mut InputState {
                    mouse_right: true,
                    ..Default::default()
                },
                camera,
            );
            if self.player.food_tier() != 3 || self.player.inventory.count_item(ItemId::BURGER) != 1
            {
                return Err(
                    "Burger input failed to consume exactly one item and apply food".into(),
                );
            }
            self.player.inventory_open = false;
            self.entities.status("Rare evil rewards: Ancient Shadow, Burger (+4 defense), Tentacle Spike, Monster Meat (unsaved input fixture)");
            return Ok(());
        }
        if scene == EvilScene::Tentacle {
            self.prepare_evil_capture(EvilScene::Gear, camera)?;
            self.player.inventory_open = false;
            self.player.inventory.slots[0] = Item::new(ItemId::TENTACLE_SPIKE, 1);
            self.player.inventory.select_slot(0);
            let id = self
                .entities
                .spawn_skeleton(WorldPos(self.player.body.position.0 + Vec2::new(30.0, 0.0)));
            let target = self.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            target.hp = 1000;
            target.max_hp = 1000;
            target.knockback_resist = 0.0; // Explicit visual fixture target.
            let mut input = InputState {
                mouse_left: true,
                cursor_screen_pos: camera
                    .world_to_screen(WorldPos(self.player.center() + Vec2::X * 40.0)),
                ..Default::default()
            };
            for tick in 1..=60 {
                self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            }
            if !self
                .entities
                .npcs
                .iter()
                .any(|n| n.id == id && n.tentacle_spikes.iter().any(|t| *t > 0))
            {
                return Err("Tentacle Spike input failed to embed a spike".into());
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(10.0, -5.0));
            camera.set_zoom(4.0);
            self.entities.status("Tentacle Spike: first hit per swing embeds native spikes, stacking damage over time (scripted unsaved target)");
            self.recompute_lighting();
            return Ok(());
        }
        if scene == EvilScene::AncientArmor {
            self.prepare_evil_capture(EvilScene::Gear, camera)?;
            self.player.inventory_open = false;
            self.player.inventory.armor = [
                Item::new(ItemId::ANCIENT_SHADOW_HELMET, 1),
                Item::new(ItemId::ANCIENT_SHADOW_SCALEMAIL, 1),
                Item::new(ItemId::ANCIENT_SHADOW_GREAVES, 1),
            ];
            for tick in 1..=70 {
                self.tick(
                    tick,
                    &PlayerInput::new(1.0, false, false),
                    &mut InputState::default(),
                    camera,
                );
            }
            if self.player.inventory.total_defense() != 19
                || self.player.visible_evil_armor() != Some(false)
            {
                return Err("Ancient Shadow equipment lost defense or visual set".into());
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(-40.0, -5.0));
            camera.set_zoom(3.0);
            self.entities.status("Ancient Shadow armor: native set, 19 defense, faceless afterimages (unsaved fixture)");
            self.recompute_lighting();
            return Ok(());
        }
        if let EvilScene::SeedEater(worthy) = scene {
            self.world_header.get_good_world = worthy;
            self.world_header.zenith_world = false;
            self.world_header.celebration_world = !worthy;
            self.world_header.game_mode = 0;
            self.prepare_evil_capture(EvilScene::Eater, camera)?;
            self.entities.status(if worthy {"Worthy Eater: upgraded difficulty, defense and worm/spit behavior (unsaved fixture)"} else {"Celebration Eater: half-size native segments and hitboxes (unsaved fixture)"});
            return Ok(());
        }
        if let EvilScene::WorthyBrain(phase_two) = scene {
            self.world_header.get_good_world = true;
            self.world_header.game_mode = 0;
            self.prepare_evil_capture(EvilScene::Brain, camera)?;
            if self
                .entities
                .npcs
                .iter()
                .filter(|n| n.active && n.npc_type == NpcId::CREEPER)
                .count()
                != 40
            {
                return Err("Worthy Brain must start with forty Creepers".into());
            }
            if phase_two {
                let player = self.player.body.position.to_tile_pos();
                let ceiling = player.y - 10;
                for x in player.x - 16..=player.x + 16 {
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 203;
                    self.world.set_tile(TilePos::new(x, ceiling), tile);
                }
                for npc in &mut self.entities.npcs {
                    if npc.npc_type == NpcId::CREEPER {
                        npc.take_damage(10000, Vec2::ZERO);
                    }
                }
                self.player.immune_time_ticks = 600; // Explicit visual fixture, never used by combat trials.
                for tick in 1..=120 {
                    self.tick(
                        tick,
                        &PlayerInput::idle(),
                        &mut InputState::default(),
                        camera,
                    );
                    if tick == 3 {
                        if let Some(brain) = self
                            .entities
                            .npcs
                            .iter_mut()
                            .find(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU)
                        {
                            brain.take_damage(1, Vec2::ZERO);
                        }
                    }
                }
                if !self.player.inverted_gravity || !self.player.body.on_ground {
                    return Err("Worthy phase-two player failed to land on the ceiling".into());
                }
                camera.position = WorldPos(self.player.center() + Vec2::new(0.0, 70.0));
                camera.set_zoom(1.5);
            }
            self.entities.status(if phase_two {"Worthy Brain phase 2: forced gravity, native inverted player, opaque mirages (scripted unsaved fixture)"} else {"Worthy Brain: forty Creepers and upgraded world difficulty (unsaved fixture)"});
            self.recompute_lighting();
            return Ok(());
        }
        if let EvilScene::ArmorEffects(crimson) = scene {
            self.prepare_evil_capture(EvilScene::Gear, camera)?;
            self.player.inventory_open = false;
            self.player.inventory.armor = if crimson {
                [
                    Item::new(ItemId::CRIMSON_HELMET, 1),
                    Item::new(ItemId::CRIMSON_SCALEMAIL, 1),
                    Item::new(ItemId::CRIMSON_GREAVES, 1),
                ]
            } else {
                [
                    Item::new(ItemId::SHADOW_HELMET, 1),
                    Item::new(ItemId::SHADOW_SCALEMAIL, 1),
                    Item::new(ItemId::SHADOW_GREAVES, 1),
                ]
            };
            self.player.hp = 380;
            self.player.health_regen_time = 3600;
            for tick in 1..=70 {
                self.tick(
                    tick,
                    &PlayerInput::new(1.0, false, false),
                    &mut InputState::default(),
                    camera,
                );
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(-40.0, -5.0));
            camera.set_zoom(3.0);
            self.entities.status(if crimson {
                "Crimson armor: native red dust and regeneration pulse (unsaved visual fixture)"
            } else {
                "Shadow armor: moving afterimages and native dust (unsaved visual fixture)"
            });
            self.recompute_lighting();
            return Ok(());
        }
        if scene == EvilScene::Variants {
            self.prepare_evil_capture(EvilScene::Gear, camera)?;
            self.player.inventory_open = false;
            self.entities.npcs.clear();
            self.entities.projectiles.clear();
            let center = self.player.center();
            for (index, kind) in [-11, 6, -12, -22, 173, -23].into_iter().enumerate() {
                let pos = WorldPos(
                    center
                        + Vec2::new(
                            (index % 3) as f32 * 90.0 - 100.0,
                            if index < 3 { -135.0 } else { -65.0 },
                        ),
                );
                self.entities.spawn_evil_enemy(NpcId(kind), pos);
            }
            // Run their actual motion once, keeping the comparison layout readable.
            self.tick(1, &PlayerInput::idle(), &mut InputState::default(), camera);
            camera.position = WorldPos(center + Vec2::new(0.0, -75.0));
            camera.set_zoom(3.0);
            self.entities.status(
                "Little / normal / big: Eater of Souls and Crimera (native sprites, unsaved)",
            );
            self.recompute_lighting();
            return Ok(());
        }
        if let EvilScene::Mask(item) = scene {
            self.prepare_evil_capture(EvilScene::Gear, camera)?;
            self.player.inventory.slots[0] = Item::new(item, 1);
            for point in [Vec2::new(25.0, 87.0), Vec2::new(641.0, 87.0)] {
                self.handle_inventory_input(&mut InputState {
                    mouse_left: true,
                    cursor_screen_pos: point,
                    ..Default::default()
                });
            }
            if self.player.inventory.visible_armor(0) != item
                || self.player.inventory.total_defense() != 19
            {
                return Err("Vanity mask input failed or changed defense".into());
            }
            self.entities.status(format!(
                "{}: native vanity over Crimson armor, 19 defense (unsaved)",
                self.item_registry.get(item).unwrap().name
            ));
            return Ok(());
        }
        if let EvilScene::VanityPet(item) = scene {
            self.prepare_evil_capture(EvilScene::Gear, camera)?;
            self.player.inventory_open = false;
            self.player.inventory.slots[0] = Item::new(item, 1);
            self.player.inventory.select_slot(0);
            self.player.vanity_pet = None;
            self.player.light_pet = Some(ItemId::SHADOW_ORB);
            let mut input = InputState::default();
            for tick in 1..=120 {
                input.mouse_right = tick == 1;
                self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            }
            let kind = terraria_entities::pets::pet_projectile(item).unwrap();
            if self.player.vanity_pet != Some(item)
                || self
                    .entities
                    .projectiles
                    .iter()
                    .filter(|p| p.active && p.proj_type.0 == kind)
                    .count()
                    != 1
            {
                return Err("Vanity pet input failed to create a unique companion".into());
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(-30.0, -5.0));
            camera.set_zoom(3.0);
            self.entities.status(format!(
                "{}: vanity companion + Shadow Orb (real-input unsaved scene)",
                self.item_registry.get(item).unwrap().name
            ));
            self.recompute_lighting();
            return Ok(());
        }
        if matches!(
            scene,
            EvilScene::EaterTrial
                | EvilScene::BrainTrial
                | EvilScene::EaterFirstTrial
                | EvilScene::BrainFirstTrial
        ) {
            let crimson = matches!(scene, EvilScene::BrainTrial | EvilScene::BrainFirstTrial);
            let first = matches!(
                scene,
                EvilScene::EaterFirstTrial | EvilScene::BrainFirstTrial
            );
            let potion = if first {
                ItemId::LESSER_HEALING_POTION
            } else {
                ItemId(188)
            };
            self.world_header.game_mode = 0;
            self.prepare_evil_trial_arena(crimson, first, 0, camera)?;
            let report =
                self.run_evil_combat_trial(camera, potion, if first { 24000 } else { 12000 })?;
            self.entities.status(format!("Full-health {} defeated: {} ticks, {} HP (minimum {}) - input-driven unsaved trial",
                if crimson {"Brain"} else {"Eater"},report.ticks,report.remaining_hp,report.minimum_hp));
            if first {
                self.entities.status(if crimson {"First-fight equipment: Gold armor, purchased Minishark, bullets and Lesser Healing Potions (unsaved)"} else {"First-fight equipment: Gold armor, orb Ball O' Hurt and Lesser Healing Potions (unsaved)"});
            }
            tracing::info!(
                ticks = report.ticks,
                hp = report.remaining_hp,
                minimum_hp = report.minimum_hp,
                crimson,
                "Full-health combat trial passed"
            );
            camera.position = WorldPos(self.player.center());
            self.recompute_lighting();
            return Ok(());
        }
        self.entities.npcs.clear();
        self.entities.projectiles.clear();
        self.entities.items.clear();
        self.entities.status_messages.clear();
        self.active_dialogue_npc = None;
        self.is_daytime = true;
        self.player.max_hp = 400;
        self.player.hp = 400;
        self.player.inventory.slots[0] = Item::new(ItemId::SPACE_GUN, 1);
        self.player.inventory.slots[1] = Item::new(ItemId::WOODEN_HAMMER, 1);
        self.player.inventory.slots[2] = Item::new(ItemId::BOMB, 20);
        self.player.inventory.slots[3] = Item::new(ItemId::GOLD_PICKAXE, 1);
        self.player.inventory.armor = [
            Item::new(ItemId::METEOR_HELMET, 1),
            Item::new(ItemId::METEOR_SUIT, 1),
            Item::new(ItemId::METEOR_LEGGINGS, 1),
        ];
        self.player.max_mana = 200;
        self.player.mana = 200;

        if scene == EvilScene::Gear {
            self.player.inventory = Inventory::new();
            for (bar, material, pickaxe, armor) in [
                (
                    ItemId(57),
                    ItemId::SHADOW_SCALE,
                    ItemId::NIGHTMARE_PICKAXE,
                    [
                        ItemId::SHADOW_HELMET,
                        ItemId::SHADOW_SCALEMAIL,
                        ItemId::SHADOW_GREAVES,
                    ],
                ),
                (
                    ItemId(1257),
                    ItemId::TISSUE_SAMPLE,
                    ItemId::DEATHBRINGER_PICKAXE,
                    [
                        ItemId::CRIMSON_HELMET,
                        ItemId::CRIMSON_SCALEMAIL,
                        ItemId::CRIMSON_GREAVES,
                    ],
                ),
            ] {
                self.player.inventory.add_item(Item::new(bar, 72), 9999);
                self.player
                    .inventory
                    .add_item(Item::new(material, 51), 9999);
                for id in std::iter::once(pickaxe).chain(armor) {
                    let recipe = self
                        .crafting_registry
                        .recipes
                        .iter()
                        .find(|r| r.result.id == id)
                        .ok_or("Evil gear recipe missing")?;
                    if !self.crafting_registry.craft(
                        recipe,
                        &mut self.player.inventory,
                        &[TileId(16)],
                        9999,
                    ) {
                        return Err("Evil gear recipe failed".into());
                    }
                }
            }
            self.player.inventory_open = true;
            for (target, id) in [
                ItemId::CRIMSON_HELMET,
                ItemId::CRIMSON_SCALEMAIL,
                ItemId::CRIMSON_GREAVES,
            ]
            .into_iter()
            .enumerate()
            {
                let source = self
                    .player
                    .inventory
                    .slots
                    .iter()
                    .position(|item| item.id == id)
                    .ok_or("Crafted armor missing")?;
                for point in [
                    Vec2::new(
                        25.0 + (source % 10) as f32 * 46.0,
                        87.0 + (source / 10) as f32 * 46.0,
                    ),
                    Vec2::new(515.0, 87.0 + target as f32 * 46.0),
                ] {
                    self.handle_inventory_input(&mut InputState {
                        mouse_left: true,
                        cursor_screen_pos: point,
                        ..Default::default()
                    });
                }
            }
            if self.player.inventory.total_defense() != 19 {
                return Err("Crafted Crimson armor failed to equip".into());
            }
            for tick in 1..=60 {
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
            }
            self.entities.status("Evil gear: crafted both sets and pickaxes; equipped native Crimson armor (unsaved fixture)");
            return Ok(());
        }

        if scene == EvilScene::Rewards {
            self.player.inventory.slots.fill(Item::EMPTY);
            self.world_header.game_mode = 2;
            self.player.inventory.slots[0] = Item::new(ItemId::EATER_BAG, 1);
            self.player.inventory.slots[1] = Item::new(ItemId::BRAIN_BAG, 1);
            for index in 0..2 {
                self.player.inventory.select_slot(index);
                self.tick(
                    index as u64 + 1,
                    &PlayerInput::idle(),
                    &mut InputState {
                        mouse_right: true,
                        ..Default::default()
                    },
                    camera,
                );
            }
            if self.player.inventory.count_item(ItemId::WORM_SCARF) != 1
                || self.player.inventory.count_item(ItemId::BRAIN_OF_CONFUSION) != 1
            {
                return Err("Boss bag opening failed to grant its guaranteed accessory".into());
            }
            self.player.inventory_open = true;
            for (source, equipment) in [
                (Vec2::new(25.0, 87.0), Vec2::new(515.0, 363.0)),
                (Vec2::new(71.0, 87.0), Vec2::new(515.0, 409.0)),
            ] {
                for point in [source, equipment] {
                    self.handle_inventory_input(&mut InputState {
                        mouse_left: true,
                        cursor_screen_pos: point,
                        ..Default::default()
                    });
                }
            }
            if !self.player.inventory.has_accessory(ItemId::WORM_SCARF)
                || !self
                    .player
                    .inventory
                    .has_accessory(ItemId::BRAIN_OF_CONFUSION)
            {
                return Err("Boss accessory inventory interaction failed".into());
            }
            for tick in 3..=60 {
                self.tick(
                    tick,
                    &PlayerInput::idle(),
                    &mut InputState::default(),
                    camera,
                );
            }
            self.entities.status(
                "Master evil bags: native rewards, inventory equip, and boss accessories (unsaved)",
            );
            return Ok(());
        }

        if scene == EvilScene::NaturalEvil {
            return self.prepare_natural_evil_capture(camera);
        }
        if scene == EvilScene::Inventory {
            self.player.inventory_open = true;
            for (index, id) in [
                ItemId::MUSKET,
                ItemId::UNDERTAKER,
                ItemId::BALL_O_HURT,
                ItemId::ROTTED_FORK,
                ItemId::CRIMSON_ROD,
                ItemId::BAND_OF_STARPOWER,
                ItemId::PANIC_NECKLACE,
                ItemId::SHADOW_ORB,
                ItemId::CRIMSON_HEART,
            ]
            .into_iter()
            .enumerate()
            {
                self.player.inventory.slots[index + 20] = Item::new(id, 1);
            }
            self.entities
                .status("Inventory: move weapons, equip accessories, and load ammo (I)");
            return Ok(());
        }

        if scene == EvilScene::Meteor {
            self.world_header.downed_boss_2 = true;
            self.world_header.spawn_meteor = true;
            if !self.try_land_meteor(12345) {
                return Err("No protected meteor site was available".into());
            }
            let impact = self.last_meteor_impact.unwrap();
            self.player.body.position = WorldPos::new(
                (impact.x - 16) as f32 * TILE_SIZE,
                (impact.y - 10) as f32 * TILE_SIZE,
            );
            for _ in 0..60 {
                PlayerController::update(
                    &mut self.player,
                    &PlayerInput::idle(),
                    &self.world,
                    &self.tile_registry,
                );
            }
            camera.position = WorldPos::new(
                impact.x as f32 * TILE_SIZE,
                (impact.y - 4) as f32 * TILE_SIZE,
            );
            camera.set_zoom(2.0);
            self.current_biome = BiomeType::Forest;
            return Ok(());
        }

        let crimson = matches!(
            scene,
            EvilScene::Brain
                | EvilScene::BrainPhaseTwo
                | EvilScene::Enemies
                | EvilScene::OrbWeapons
        );
        let center = self.player.body.position.to_tile_pos();
        let floor = center.y + 3;
        // A visibly documented test arena in the in-memory copy of the loaded world.
        for dx in -70..=70 {
            for dy in -35..=25 {
                let mut tile = Tile::EMPTY;
                if dy >= 0 {
                    tile.set_active(true);
                    tile.tile_id = if crimson { 203 } else { 25 };
                    if dy == 0 {
                        tile.tile_id = if crimson { 199 } else { 23 };
                    }
                }
                self.world
                    .set_tile(TilePos::new(center.x + dx, floor + dy), tile);
            }
        }
        self.player.body.position = WorldPos::new(
            center.x as f32 * TILE_SIZE,
            floor as f32 * TILE_SIZE - PLAYER_HEIGHT,
        );
        self.player.body.velocity = Vec2::ZERO;
        self.spawn_pos = self.player.body.position;
        self.player.fall_start_y = self.spawn_pos.y();
        self.current_biome = if crimson {
            BiomeType::Crimson
        } else {
            BiomeType::Corruption
        };
        if matches!(scene, EvilScene::BrainPhaseTwo | EvilScene::EaterExpert) {
            self.world_header.game_mode = 1;
        }
        if scene == EvilScene::OrbWeapons {
            let target = self.player.center() + Vec2::new(145.0, -105.0);
            self.entities.spawn_orb_weapon(
                ItemId::CRIMSON_ROD,
                self.player.body.position,
                target,
                12,
            );
            self.entities.spawn_orb_weapon(
                ItemId::ROTTED_FORK,
                self.player.body.position,
                self.player.center() + Vec2::new(150.0, -15.0),
                17,
            );
            self.entities.spawn_orb_weapon(
                ItemId::BALL_O_HURT,
                self.player.body.position,
                target,
                32,
            );
            self.player.light_pet = Some(ItemId::CRIMSON_HEART);
            self.player.inventory.slots[0] = Item::new(ItemId::BALL_O_HURT, 1);
            for tick in 1..=17 {
                let mut input = InputState {
                    mouse_left: true,
                    mine_cooldown: 60,
                    cursor_screen_pos: camera.world_to_screen(WorldPos(target)),
                    ..Default::default()
                };
                self.tick(tick, &PlayerInput::idle(), &mut input, camera);
            }
            if ![25, 153, 244, 245, 500].iter().all(|kind| {
                self.entities
                    .projectiles
                    .iter()
                    .any(|p| p.active && p.proj_type.0 == *kind)
            }) {
                return Err("Orb weapon simulation lost an expected projectile".into());
            }
            camera.position = WorldPos(self.player.center() + Vec2::new(45.0, -55.0));
            camera.set_zoom(2.0);
            self.entities
                .status("Orb weapons: flail, spear, blood rain and Crimson Heart (unsaved scene)");
            return Ok(());
        } else if scene == EvilScene::Enemies {
            for (index, kind) in [6, 7, 173, 181, 239].into_iter().enumerate() {
                let pos = WorldPos(
                    self.player.body.position.0 + Vec2::new(-260.0 + index as f32 * 130.0, -80.0),
                );
                if kind == 7 {
                    self.entities.spawn_devourer(pos);
                } else {
                    self.entities.spawn_evil_enemy(NpcId(kind), pos);
                }
            }
        } else {
            // Trigger the real third-orb progression path, with style-correct 2x2 tiles.
            self.world_header.shadow_orb_count = 0;
            for index in 0..3 {
                let origin = TilePos::new(center.x - 8 + index * 4, floor - 3);
                for dy in 0..2 {
                    for dx in 0..2 {
                        let mut tile = Tile::EMPTY;
                        tile.set_active(true);
                        tile.tile_id = 31;
                        tile.frame_x = (dx * 18 + if crimson { 36 } else { 0 }) as i16;
                        tile.frame_y = (dy * 18) as i16;
                        self.world
                            .set_tile(TilePos::new(origin.x + dx, origin.y + dy), tile);
                    }
                }
                if !self.try_break_evil_orb(origin, 25, false) {
                    return Err("Scene orb failed to break".into());
                }
            }
        }
        let warmup_ticks = if scene == EvilScene::Split { 200 } else { 0 };
        for tick in 1..=warmup_ticks {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        if scene == EvilScene::Split {
            let id = self.entities.npcs[24].id;
            let victim = self.entities.npcs.iter_mut().find(|n| n.id == id).unwrap();
            victim.take_damage(1000, Vec2::ZERO);
        }
        if scene == EvilScene::BrainPhaseTwo {
            for npc in &mut self.entities.npcs {
                if npc.npc_type == NpcId::CREEPER {
                    npc.take_damage(1000, Vec2::ZERO);
                }
            }
        }
        let ticks = match scene {
            EvilScene::Enemies => 30,
            EvilScene::BrainPhaseTwo => 92,
            _ => 120,
        };
        for tick in warmup_ticks + 1..=warmup_ticks + ticks {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        match scene {
            EvilScene::Eater | EvilScene::EaterExpert | EvilScene::Split => {
                let heads = self
                    .entities
                    .npcs
                    .iter()
                    .filter(|n| n.active && n.npc_type == NpcId::EATER_OF_WORLDS_HEAD)
                    .count();
                let expected = if scene == EvilScene::Split { 2 } else { 1 };
                if heads != expected {
                    return Err(format!(
                        "Expected {expected} live worm heads, found {heads}"
                    ));
                }
            }
            EvilScene::Brain | EvilScene::BrainPhaseTwo => {
                let Some(brain) = self
                    .entities
                    .npcs
                    .iter()
                    .find(|n| n.active && n.npc_type == NpcId::BRAIN_OF_CTHULHU)
                else {
                    return Err("Brain encounter despawned during verification".into());
                };
                if (brain.ai_state[0] == 1.0) != (scene == EvilScene::BrainPhaseTwo) {
                    return Err("Wrong Brain phase".into());
                }
            }
            _ => {}
        }
        // Leave an intact object visible to validate its exact atlas framing.
        let origin = TilePos::new(center.x + 13, floor - 2);
        for dy in 0..2 {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 31;
                tile.frame_x = (dx * 18 + if crimson { 36 } else { 0 }) as i16;
                tile.frame_y = (dy * 18) as i16;
                self.world
                    .set_tile(TilePos::new(origin.x + dx, origin.y + dy), tile);
            }
        }
        self.entities.status(format!(
            "Milestone 10: {:?} - live simulation (unsaved test arena)",
            scene
        ));
        let camera_y = match scene {
            EvilScene::Eater | EvilScene::EaterExpert | EvilScene::Split => 35.0,
            _ => -20.0,
        };
        camera.position = WorldPos(self.player.body.position.0 + Vec2::new(10.0, camera_y));
        camera.set_zoom(1.5);
        Ok(())
    }

    fn prepare_natural_evil_capture(&mut self, camera: &mut Camera2D) -> Result<(), String> {
        let mut chosen = None;
        'search: for y in 100..self.world.height_tiles as i32 - 20 {
            for x in 30..self.world.width_tiles as i32 - 30 {
                let origin = TilePos::new(x, y);
                let Some(tile) = self.world.get_tile(origin) else {
                    continue;
                };
                if !tile.is_active()
                    || tile.tile_id != 31
                    || tile.frame_x % 36 != 0
                    || tile.frame_y % 36 != 0
                {
                    continue;
                }
                for dy in -4..=1 {
                    for dx in -4..=4 {
                        let top = TilePos::new(x + dx, y + dy);
                        let clear = (0..2).all(|sx| {
                            (0..3).all(|sy| {
                                self.world
                                    .get_tile(TilePos::new(top.x + sx, top.y + sy))
                                    .is_some_and(|t| !t.is_solid())
                            })
                        });
                        if clear {
                            chosen = Some((origin, top, tile.frame_x / 36 % 2 == 1));
                            break 'search;
                        }
                    }
                }
            }
        }
        let (origin, top, crimson) =
            chosen.ok_or("No accessible natural evil object found in the loaded world")?;
        self.player.body.position = top.to_world_top_left();
        self.player.body.velocity = Vec2::ZERO;
        self.player.immune_time_ticks = 600;
        self.player.inventory.slots[0] = Item::new(ItemId::WOODEN_HAMMER, 1);
        self.world_header.shadow_orb_count = 2;
        self.spawn_pos = self.player.body.position;
        self.player.fall_start_y = self.spawn_pos.y();
        self.current_biome = if crimson {
            BiomeType::Crimson
        } else {
            BiomeType::Corruption
        };
        camera.position = origin.to_world_top_left();
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: camera.world_to_screen(origin.to_world_top_left()),
            ..Default::default()
        };
        self.tick(1, &PlayerInput::idle(), &mut input, camera);
        if self.world.get_tile(origin).unwrap().is_active()
            || !self.entities.npcs.iter().any(|n| n.boss && n.active)
        {
            return Err("Natural object did not summon through hammer input".into());
        }
        for tick in 2..=121 {
            self.tick(
                tick,
                &PlayerInput::idle(),
                &mut InputState::default(),
                camera,
            );
        }
        if !self.entities.npcs.iter().any(|n| n.boss && n.active) {
            return Err("Natural terrain encounter despawned".into());
        }
        camera.position = WorldPos(self.player.center());
        camera.set_zoom(1.6);
        self.entities.status(
            "Natural evil terrain: hammer input, third-object counter, live encounter (unsaved)",
        );
        tracing::info!(
            "Natural evil encounter at {},{}; no arena terrain was constructed",
            origin.x,
            origin.y
        );
        Ok(())
    }

    pub(crate) fn prepare_evil_trial_arena(
        &mut self,
        crimson: bool,
        first: bool,
        spawn_seed: u64,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        fn trial_surface_dy(dx: i32) -> i32 {
            if (-6..=16).contains(&dx) {
                return 0;
            }
            let d = if dx < -6 { -6 - dx } else { dx - 16 };
            let sign = if dx < -6 { 1 } else { -1 };
            sign * match d.rem_euclid(24) {
                0..=3 => 0,
                4..=6 => 1,
                7..=10 => 2,
                11..=13 => 1,
                14..=16 => 0,
                17..=18 => -1,
                19..=21 => -2,
                _ => -1,
            }
        }

        self.entities.npcs.clear();
        self.entities.projectiles.clear();
        self.entities.items.clear();
        self.entities.status_messages.clear();
        self.entities.spawn_seed = spawn_seed;
        self.active_dialogue_npc = None;
        self.is_daytime = true;
        self.world_header.downed_boss_2 = false;
        self.world_header.shadow_orb_smashed = false;
        self.world_header.shadow_orb_count = 0;
        self.awarded_evil_encounters.clear();
        self.abandoned_evil_encounters.clear();

        let center = self.spawn_pos.to_tile_pos();
        let floor = center.y + 3;
        for dx in -70..=70 {
            let surface_dy = trial_surface_dy(dx);
            for dy in -35..=25 {
                let mut tile = Tile::EMPTY;
                if (-14..=14).contains(&dx) && (11..=16).contains(&dy) {
                    tile.wall_id = if crimson { 83 } else { 69 };
                } else if dy >= surface_dy {
                    tile.set_active(true);
                    tile.tile_id = if dy == surface_dy {
                        if crimson {
                            199
                        } else {
                            23
                        }
                    } else if crimson {
                        203
                    } else {
                        25
                    };
                }
                self.world
                    .set_tile(TilePos::new(center.x + dx, floor + dy), tile);
            }
        }

        let start = WorldPos::new(
            center.x as f32 * TILE_SIZE,
            floor as f32 * TILE_SIZE - PLAYER_HEIGHT,
        );
        self.spawn_pos = start;
        self.player.max_hp = 400;
        self.player.max_mana = if first { 20 } else { 200 };
        self.player.max_mana_bonus = 0;
        self.player.reset_for_respawn(start);
        self.player.immune_time_ticks = 0;
        self.player.inventory = Inventory::new();
        if first {
            self.player.inventory.slots[0] = Item::new(
                if crimson {
                    ItemId(98)
                } else {
                    ItemId::BALL_O_HURT
                },
                1,
            );
            if crimson {
                self.player.inventory.slots[1] = Item::new(ItemId::MUSKET_BALL, 999);
            }
            self.player.inventory.armor = [
                Item::new(ItemId::GOLD_HELMET, 1),
                Item::new(ItemId::GOLD_CHAINMAIL, 1),
                Item::new(ItemId::GOLD_GREAVES, 1),
            ];
        } else {
            self.player.inventory.slots[0] = Item::new(ItemId::SPACE_GUN, 1);
            self.player.inventory.armor = [
                Item::new(ItemId::METEOR_HELMET, 1),
                Item::new(ItemId::METEOR_SUIT, 1),
                Item::new(ItemId::METEOR_LEGGINGS, 1),
            ];
        }
        self.player.inventory.select_slot(0);

        self.current_biome = detect_biome(
            &self.world,
            self.player.body.position.to_tile_pos(),
            self.world_header.surface_layer,
            self.world_header.rock_layer,
        );
        let expected = if crimson {
            BiomeType::Crimson
        } else {
            BiomeType::Corruption
        };
        if self.current_biome != expected {
            return Err("Trial terrain did not register required evil biome".into());
        }
        self.refresh_special_world_conditions(1);
        self.sync_evil_world_rules();

        for index in 0..3 {
            let origin = TilePos::new(center.x - 8 + index * 4, floor + 13);
            for dy in 0..2 {
                for dx in 0..2 {
                    let mut tile = Tile::EMPTY;
                    tile.set_active(true);
                    tile.tile_id = 31;
                    tile.frame_x = (dx * 18 + if crimson { 36 } else { 0 }) as i16;
                    tile.frame_y = (dy * 18) as i16;
                    tile.wall_id = if crimson { 83 } else { 69 };
                    self.world
                        .set_tile(TilePos::new(origin.x + dx, origin.y + dy), tile);
                }
            }
            if !self.try_break_evil_orb(origin, 25, false) {
                return Err("Trial orb failed to break".into());
            }
        }

        // Intact decorative orb/heart on the surface for visual capture clarity.
        let decor = TilePos::new(center.x + 13, floor - 2);
        for dy in 0..2 {
            for dx in 0..2 {
                let mut tile = Tile::EMPTY;
                tile.set_active(true);
                tile.tile_id = 31;
                tile.frame_x = (dx * 18 + if crimson { 36 } else { 0 }) as i16;
                tile.frame_y = (dy * 18) as i16;
                self.world
                    .set_tile(TilePos::new(decor.x + dx, decor.y + dy), tile);
            }
        }
        camera.position = WorldPos(self.player.center());
        camera.set_zoom(1.5);
        Ok(())
    }
}
