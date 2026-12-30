use super::*;
use terraria_core::{
    difficulty::{journey_factor_from_slider, journey_slider_from_factor},
    journey_ui::*,
};

#[derive(Default)]
pub struct JourneyMenuState {
    pub open: bool,
    left_was_down: bool,
    dragging: bool,
    captured_left: bool,
}

impl EngineState {
    pub fn prepare_journey_control_capture(
        &mut self,
        worthy: bool,
        camera: &mut Camera2D,
    ) -> Result<(), String> {
        self.prepare_evil_capture(
            evil_capture::EvilScene::Journey(if worthy { 3 } else { 1 }),
            camera,
        )?;
        let brain = self
            .entities
            .npcs
            .iter_mut()
            .find(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU)
            .ok_or("Missing Journey boss")?;
        brain.hp = brain.max_hp / 2; // Explicit visual fixture; never used to qualify combat.
        for slot in &mut self.player.inventory.slots {
            if slot.id == ItemId::BOMB {
                *slot = Item::EMPTY;
            }
        }
        self.player.inventory.slots[0] = Item::new(ItemId::BOMB, 10);
        self.player.inventory.select_slot(0);
        let mut input = InputState {
            mouse_left: true,
            mouse_right: true,
            cursor_screen_pos: Vec2::new(500.0, 30.0),
            ..Default::default()
        };
        self.tick(121, &PlayerInput::idle(), &mut input, camera);
        input.mouse_left = false;
        self.tick(122, &PlayerInput::idle(), &mut input, camera);
        input.mouse_left = true;
        input.cursor_screen_pos = Vec2::new(TRACK[0] + TRACK[2], 145.0);
        self.tick(123, &PlayerInput::idle(), &mut input, camera);
        input.mouse_left = false;
        self.tick(124, &PlayerInput::idle(), &mut input, camera);
        let expected = if worthy { 4.0 } else { 3.0 };
        if !self.journey_menu.open
            || self.difficulty_factor() != expected
            || self.player.inventory.count_item(ItemId::BOMB) != 10
        {
            return Err(format!(
                "Journey slider check failed: open={}, factor={}, bombs={}",
                self.journey_menu.open,
                self.difficulty_factor(),
                self.player.inventory.count_item(ItemId::BOMB)
            ));
        }
        let brain = self
            .entities
            .npcs
            .iter()
            .find(|n| n.active && n.npc_type == NpcId::BRAIN_OF_CTHULHU)
            .ok_or("Live Journey change lost the encounter")?;
        if brain.hp >= brain.max_hp {
            return Err("Journey difficulty change healed the wounded boss".into());
        }
        self.entities.status_messages.clear();
        self.entities.status("Journey difficulty: real slider input, live wounded encounter, preserved power records (unsaved fixture)");
        self.recompute_lighting();
        Ok(())
    }

    pub fn journey_difficulty_view(&self) -> Option<JourneyDifficultyView> {
        (self.world_header.game_mode == 3).then(|| JourneyDifficultyView {
            base_factor: if self.world_header.version >= 220 {
                self.world_header.journey_difficulty_factor().ok()
            } else {
                None
            },
            effective_factor: self.difficulty_factor(),
            open: self.journey_menu.open,
        })
    }

    pub fn handle_journey_difficulty_input(&mut self, input: &InputState) -> bool {
        let Some(view) = self.journey_difficulty_view() else {
            self.journey_menu = JourneyMenuState::default();
            return false;
        };
        let p = input.cursor_screen_pos;
        if self.player.inventory_open {
            self.journey_menu.open = false;
            self.journey_menu.dragging = false;
        }
        let pressed = input.mouse_left && !self.journey_menu.left_was_down;
        self.journey_menu.left_was_down = input.mouse_left;
        let toggle = contains(TOGGLE, p.x, p.y);
        let was_dragging = self.journey_menu.dragging;
        let was_captured = self.journey_menu.captured_left;
        if pressed && toggle {
            self.journey_menu.open = !self.journey_menu.open;
            self.journey_menu.dragging = false;
            if self.journey_menu.open {
                self.player.inventory_open = false;
            }
        }
        let panel = self.journey_menu.open && contains(PANEL, p.x, p.y);
        if pressed && (toggle || panel) {
            self.journey_menu.captured_left = true;
        }
        let mut selected = None;
        if self.journey_menu.open && view.base_factor.is_some() {
            if pressed
                && contains(
                    [TRACK[0] - 5.0, TRACK[1], TRACK[2] + 10.0, TRACK[3]],
                    p.x,
                    p.y,
                )
            {
                self.journey_menu.dragging = true;
            }
            if self.journey_menu.dragging && input.mouse_left {
                let mut slider = ((p.x - TRACK[0]) / TRACK[2]).clamp(0.0, 1.0);
                for factor in PRESETS {
                    let knot = journey_slider_from_factor(factor).unwrap();
                    if (slider - knot).abs() * TRACK[2] <= 4.0 {
                        slider = knot;
                        break;
                    }
                }
                selected = journey_factor_from_slider(slider);
            } else if pressed {
                for (index, factor) in PRESETS.into_iter().enumerate() {
                    if contains(preset_rect(index), p.x, p.y) {
                        selected = Some(factor);
                    }
                }
            }
        }
        if !input.mouse_left {
            self.journey_menu.dragging = false;
            self.journey_menu.captured_left = false;
        }
        if let Some(factor) = selected {
            if self
                .world_header
                .set_journey_difficulty_factor(factor)
                .is_ok()
            {
                self.sync_evil_world_rules();
            }
        }
        toggle
            || panel
            || was_dragging
            || self.journey_menu.dragging
            || was_captured
            || self.journey_menu.captured_left
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journey_toggle_and_preset_hold_capture_until_release_even_when_pointer_leaves_the_menu() {
        let mut state = EngineState::with_world(30, 30, Arc::new(WorldMap::new(100, 100)));
        state.world_header.game_mode = 3;
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(500.0, 30.0),
            ..Default::default()
        };
        assert!(state.handle_journey_difficulty_input(&input));
        assert!(state.journey_menu.open);
        input.cursor_screen_pos = Vec2::new(1100.0, 450.0);
        assert!(state.handle_journey_difficulty_input(&input));
        input.mouse_left = false;
        assert!(state.handle_journey_difficulty_input(&input));
        assert!(!state.handle_journey_difficulty_input(&input));
        input.mouse_left = true;
        input.cursor_screen_pos = Vec2::new(720.0, 195.0);
        assert!(state.handle_journey_difficulty_input(&input));
        assert_eq!(state.difficulty_factor(), 3.0);
        input.cursor_screen_pos = Vec2::new(1100.0, 450.0);
        assert!(state.handle_journey_difficulty_input(&input));
        input.mouse_left = false;
        assert!(state.handle_journey_difficulty_input(&input));
        assert!(!state.handle_journey_difficulty_input(&input));
    }
    #[test]
    fn journey_slider_can_select_both_rendered_endpoints_and_knots() {
        let mut state = EngineState::with_world(30, 30, Arc::new(WorldMap::new(100, 100)));
        state.world_header.game_mode = 3;
        state.journey_menu.open = true;
        for factor in [3.0, 0.5, 1.0, 2.0] {
            let mut input = InputState {
                mouse_left: true,
                cursor_screen_pos: Vec2::new(
                    TRACK[0] + TRACK[2] * journey_slider_from_factor(factor).unwrap(),
                    145.0,
                ),
                ..Default::default()
            };
            assert!(state.handle_journey_difficulty_input(&input));
            assert!((state.difficulty_factor() - factor).abs() < 0.00001);
            input.mouse_left = false;
            state.handle_journey_difficulty_input(&input);
        }
    }
    #[test]
    fn journey_controls_drag_live_wounded_encounters_preserve_other_powers_and_block_world_actions()
    {
        let mut state = EngineState::with_world(50, 50, Arc::new(WorldMap::new(160, 160)));
        let camera = Camera2D::new(Vec2::new(1600.0, 900.0));
        state.world_header.game_mode = 3;
        state
            .world_header
            .preserved_sections
            .insert(9, vec![1, 13, 0, 1, 0]);
        state.summon_evil_boss(true);
        state.entities.npcs[0].hp = 300;
        state.player.inventory.slots[0] = Item::new(ItemId::BOMB, 10);
        let mut input = InputState {
            mouse_left: true,
            mouse_right: true,
            cursor_screen_pos: Vec2::new(500.0, 30.0),
            ..Default::default()
        };
        state.tick(1, &PlayerInput::idle(), &mut input, &camera);
        assert!(state.journey_menu.open);
        assert_eq!(state.player.inventory.count_item(ItemId::BOMB), 10);
        input.mouse_left = false;
        state.tick(2, &PlayerInput::idle(), &mut input, &camera);
        input.mouse_left = true;
        input.cursor_screen_pos = Vec2::new(TRACK[0] + TRACK[2] * 0.665, 145.0);
        state.tick(3, &PlayerInput::idle(), &mut input, &camera);
        assert!((state.difficulty_factor() - 2.0).abs() < 0.00001);
        let brain = state
            .entities
            .npcs
            .iter()
            .find(|n| n.npc_type == NpcId::BRAIN_OF_CTHULHU)
            .unwrap();
        assert_eq!((brain.hp, brain.max_hp), (1020, 2125));
        assert_eq!(brain.ai_state[0], 0.0);
        assert_eq!(state.player.inventory.count_item(ItemId::BOMB), 10);
        // Drag outside the pane while held: clamp, retain capture and never throw a bomb.
        input.cursor_screen_pos = Vec2::new(1100.0, 450.0);
        state.tick(4, &PlayerInput::idle(), &mut input, &camera);
        assert_eq!(state.difficulty_factor(), 3.0);
        assert_eq!(state.player.inventory.count_item(ItemId::BOMB), 10);
        assert_eq!(
            &state.world_header.preserved_sections[&9][..4],
            &[1, 13, 0, 1]
        );
        input.mouse_left = false;
        state.tick(5, &PlayerInput::idle(), &mut input, &camera);
        assert!(!state.journey_menu.dragging);
        assert!(!state
            .entities
            .projectiles
            .iter()
            .any(|p| p.blast_radius_tiles > 0));
    }
    #[test]
    fn journey_controls_reject_unsupported_records_and_are_unavailable_in_other_modes() {
        let mut state = EngineState::with_world(20, 20, Arc::new(WorldMap::new(80, 80)));
        let mut input = InputState {
            mouse_left: true,
            cursor_screen_pos: Vec2::new(500.0, 30.0),
            ..Default::default()
        };
        assert!(!state.handle_journey_difficulty_input(&input));
        assert!(state.journey_difficulty_view().is_none());
        state.world_header.game_mode = 3;
        let unknown = vec![1, 99, 0, 0];
        state
            .world_header
            .preserved_sections
            .insert(9, unknown.clone());
        assert!(state.handle_journey_difficulty_input(&input));
        assert!(state.journey_menu.open);
        input.mouse_left = false;
        state.handle_journey_difficulty_input(&input);
        input.mouse_left = true;
        input.cursor_screen_pos = Vec2::new(760.0, 145.0);
        assert!(state.handle_journey_difficulty_input(&input));
        assert!(state
            .journey_difficulty_view()
            .unwrap()
            .base_factor
            .is_none());
        assert_eq!(state.world_header.preserved_sections[&9], unknown);
    }
}
