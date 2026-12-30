use crate::{camera::Camera2D, world_renderer::WorldRenderer};
use glam::Vec2;
use terraria_core::{difficulty::journey_slider_from_factor, journey_ui::*};

impl WorldRenderer {
    pub(crate) fn emit_journey_difficulty(
        &mut self,
        camera: &Camera2D,
        view: Option<JourneyDifficultyView>,
        atlas_w: f32,
        atlas_h: f32,
        white: [f32; 4],
    ) {
        let Some(view) = view else {
            return;
        };
        let box_at = |renderer: &mut Self, r: [f32; 4], color| {
            renderer.emit_screen_quad(
                camera,
                Vec2::new(r[0], r[1]),
                Vec2::new(r[2], r[3]),
                white,
                color,
            )
        };
        box_at(self, TOGGLE, [0.12, 0.14, 0.32, 0.95]);
        if let Some(rect) = self
            .asset_manager
            .atlas
            .get("UI/Creative/Journey_Toggle")
            .copied()
        {
            self.emit_screen_quad(
                camera,
                Vec2::new(492.0, 22.0),
                Vec2::new(34.0, 32.0),
                rect.sub_uv(0, 0, 34, 32, atlas_w, atlas_h),
                [1.0; 4],
            );
        }
        self.emit_text(
            camera,
            Vec2::new(532.0, 34.0),
            "Journey",
            1.2,
            [1.0; 4],
            white,
        );
        if !view.open {
            return;
        }
        box_at(self, PANEL, [0.07, 0.08, 0.19, 0.98]);
        self.emit_text(
            camera,
            Vec2::new(510.0, 86.0),
            "Enemy difficulty",
            1.4,
            [1.0; 4],
            white,
        );
        let Some(base) = view.base_factor else {
            self.emit_text(
                camera,
                Vec2::new(510.0, 119.0),
                "Difficulty unavailable",
                1.1,
                [1.0, 0.7, 0.5, 1.0],
                white,
            );
            return;
        };
        self.emit_text(
            camera,
            Vec2::new(510.0, 114.0),
            &format!("{base:.2}x  Effective: {:.2}x", view.effective_factor),
            1.0,
            [0.9, 0.9, 1.0, 1.0],
            white,
        );
        box_at(
            self,
            [TRACK[0], TRACK[1] + 7.0, TRACK[2], 6.0],
            [0.2, 0.22, 0.4, 1.0],
        );
        for factor in PRESETS {
            let x = TRACK[0] + TRACK[2] * journey_slider_from_factor(factor).unwrap();
            box_at(
                self,
                [x - 1.0, TRACK[1] + 4.0, 2.0, 12.0],
                [0.7, 0.7, 0.85, 1.0],
            );
        }
        let x = TRACK[0] + TRACK[2] * journey_slider_from_factor(base).unwrap_or(0.0);
        box_at(
            self,
            [x - 4.0, TRACK[1], 8.0, TRACK[3]],
            [1.0, 0.85, 0.3, 1.0],
        );
        for (index, (factor, label)) in PRESETS
            .into_iter()
            .zip(["0.5x", "1x", "2x", "3x"])
            .enumerate()
        {
            let r = preset_rect(index);
            box_at(
                self,
                r,
                if (base - factor).abs() < 0.001 {
                    [0.4, 0.34, 0.14, 1.0]
                } else {
                    [0.15, 0.17, 0.35, 1.0]
                },
            );
            self.emit_text(
                camera,
                Vec2::new(r[0] + 10.0, r[1] + 8.0),
                label,
                1.0,
                [1.0; 4],
                white,
            );
        }
    }
}
