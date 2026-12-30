use crate::{camera::Camera2D, world_renderer::WorldRenderer};
use glam::Vec2;
use terraria_asset_loader::atlas::AtlasRect;
use terraria_core::crafting_ui::{self as layout, CraftingView};

fn text_pixel_width(text: &str, scale: f32) -> f32 {
    text.chars()
        .map(|ch| if ch == ' ' { 4.0 * scale } else { 6.0 * scale })
        .sum()
}

fn fit_text(text: &str, scale: f32, max_width: f32) -> String {
    if text_pixel_width(text, scale) <= max_width {
        return text.to_string();
    }
    let ellipsis = "...";
    let ellipsis_w = text_pixel_width(ellipsis, scale);
    let mut out = String::new();
    let mut width = 0.0;
    for ch in text.chars() {
        let cw = if ch == ' ' { 4.0 * scale } else { 6.0 * scale };
        if width + cw + ellipsis_w > max_width {
            break;
        }
        out.push(ch);
        width += cw;
    }
    out.push_str(ellipsis);
    out
}

impl WorldRenderer {
    pub fn emit_crafting_menu(
        &mut self,
        camera: &Camera2D,
        view: &CraftingView,
        white: AtlasRect,
        aw: f32,
        ah: f32,
    ) {
        let uv = white.sub_uv(0, 0, 16, 16, aw, ah);
        let p = layout::PANEL;
        self.emit_screen_quad(
            camera,
            Vec2::new(p[0], p[1]),
            Vec2::new(p[2], p[3]),
            uv,
            [0.1, 0.12, 0.18, 0.96],
        );
        self.emit_screen_quad(
            camera,
            Vec2::new(p[0], p[1]),
            Vec2::new(p[2], 2.0),
            uv,
            [0.85, 0.7, 0.2, 1.0],
        );
        self.emit_text(
            camera,
            Vec2::new(30.0, 81.0),
            "Crafting",
            1.3,
            [1.0, 0.9, 0.35, 1.0],
            uv,
        );
        if view.rows.is_empty() {
            self.emit_text(
                camera,
                Vec2::new(30.0, 110.0),
                "No recipes available",
                1.0,
                [0.8, 0.8, 0.8, 1.0],
                uv,
            );
        }
        for (index, row) in view.rows.iter().enumerate() {
            let rect = layout::row_rect(index);
            self.emit_screen_quad(
                camera,
                Vec2::new(rect[0], rect[1]),
                Vec2::new(rect[2], rect[3]),
                uv,
                [0.15, 0.25, 0.22, 0.85],
            );
            if let Some(icon) = self
                .asset_manager
                .get_item_atlas_rect(row.item.0 as u16)
                .copied()
            {
                let (ix, iy, iw, ih) = Self::fit_aspect_rect(
                    30.0,
                    rect[1] + 3.0,
                    22.0,
                    22.0,
                    icon.width as f32,
                    icon.height as f32,
                );
                self.emit_screen_quad(
                    camera,
                    Vec2::new(ix, iy),
                    Vec2::new(iw, ih),
                    icon.sub_uv(0, 0, icon.width, icon.height, aw, ah),
                    [1.0; 4],
                );
            }
            let label = if row.count > 1 {
                format!("{} x{}", row.label, row.count)
            } else {
                row.label.clone()
            };
            let fitted_label = fit_text(&label, 1.0, 308.0);
            let fitted_ingredients = fit_text(&row.ingredients, 0.75, 308.0);
            self.emit_text(
                camera,
                Vec2::new(60.0, rect[1] + 1.0),
                &fitted_label,
                1.0,
                [0.95, 0.98, 0.95, 1.0],
                uv,
            );
            self.emit_text(
                camera,
                Vec2::new(60.0, rect[1] + 15.0),
                &fitted_ingredients,
                0.75,
                [0.8, 0.8, 0.85, 1.0],
                uv,
            );
        }
        for (rect, label, enabled) in [
            (layout::PREVIOUS, "Previous", view.page > 0),
            (layout::NEXT, "Next", view.page + 1 < view.pages),
        ] {
            self.emit_screen_quad(
                camera,
                Vec2::new(rect[0], rect[1]),
                Vec2::new(rect[2], rect[3]),
                uv,
                if enabled {
                    [0.22, 0.28, 0.4, 1.0]
                } else {
                    [0.15, 0.16, 0.2, 1.0]
                },
            );
            let label_w = text_pixel_width(label, 1.0);
            self.emit_text(
                camera,
                Vec2::new(rect[0] + (rect[2] - label_w) * 0.5, rect[1] + 6.0),
                label,
                1.0,
                if enabled {
                    [1.0; 4]
                } else {
                    [0.5, 0.5, 0.5, 1.0]
                },
                uv,
            );
        }
        let page_text = format!("{} / {}", view.page + 1, view.pages);
        let page_w = text_pixel_width(&page_text, 1.0);
        self.emit_text(
            camera,
            Vec2::new(layout::PANEL[0] + (layout::PANEL[2] - page_w) * 0.5, 241.0),
            &page_text,
            1.0,
            [1.0; 4],
            uv,
        );
    }
}
