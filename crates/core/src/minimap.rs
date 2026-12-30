//! Map exploration and shared minimap hit geometry. Unknown tiles stay hidden.
use crate::coords::TilePos;
use glam::Vec2;

/// Independent camera for inspecting the explored world.
pub struct MapView {
    center: Vec2,
    zoom: f32,
    pub dragging: bool,
}

impl MapView {
    pub fn centered(tile: TilePos) -> Self {
        Self {
            center: Vec2::new(tile.x as f32 + 0.5, tile.y as f32 + 0.5),
            zoom: 4.0,
            dragging: false,
        }
    }

    pub fn tile_scale(&self, viewport: Vec2) -> f32 {
        self.zoom * (viewport.x / 1600.0).max(viewport.y / 1000.0).max(1.0)
    }

    pub fn tile_at(&self, pixel: Vec2, viewport: Vec2) -> Vec2 {
        self.center + (pixel - viewport * 0.5) / self.tile_scale(viewport)
    }

    pub fn pixel_at(&self, tile: Vec2, viewport: Vec2) -> Vec2 {
        viewport * 0.5 + (tile - self.center) * self.tile_scale(viewport)
    }

    pub fn pan(&mut self, pixels: Vec2, viewport: Vec2, map: &Minimap) {
        self.center -= pixels / self.tile_scale(viewport);
        self.clamp_to_world(map);
    }

    pub fn zoom_at(&mut self, scroll: f32, pixel: Vec2, viewport: Vec2, map: &Minimap) {
        let anchor = self.tile_at(pixel, viewport);
        self.zoom = (self.zoom * 1.25_f32.powf(scroll.clamp(-4.0, 4.0))).clamp(2.0, 24.0);
        self.center += anchor - self.tile_at(pixel, viewport);
        self.clamp_to_world(map);
    }

    fn clamp_to_world(&mut self, map: &Minimap) {
        self.center = self
            .center
            .clamp(Vec2::ZERO, Vec2::new(map.width as f32, map.height as f32));
    }
}

#[derive(Clone)]
pub struct Minimap {
    width: usize,
    height: usize,
    explored: Vec<u8>,
    pub visible: bool,
    pub zoom: u8,
}
impl Minimap {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            explored: vec![0; width.saturating_mul(height).div_ceil(8)],
            visible: true,
            zoom: 2,
        }
    }
    pub fn reveal(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let index = y as usize * self.width + x as usize;
            self.explored[index / 8] |= 1 << (index % 8);
        }
    }
    pub fn explored(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return false;
        }
        let index = y as usize * self.width + x as usize;
        self.explored[index / 8] & (1 << (index % 8)) != 0
    }
    pub fn clear(&mut self) {
        self.explored.fill(0);
    }
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    pub fn exploration_bits(&self) -> &[u8] {
        &self.explored
    }
    /// Add persisted discoveries to the current session. Reject malformed input before changing any tile.
    pub fn merge_exploration_bits(&mut self, bits: &[u8]) -> bool {
        let tail_bits = self.width.saturating_mul(self.height) % 8;
        if bits.len() != self.explored.len()
            || (tail_bits != 0 && bits.last().is_some_and(|byte| byte >> tail_bits != 0))
        {
            return false;
        }
        for (tile_bits, saved_bits) in self.explored.iter_mut().zip(bits) {
            *tile_bits |= saved_bits;
        }
        true
    }
    pub fn frame_origin(view_width: f32) -> (f32, f32) {
        ((view_width - 290.0).max(0.0), 80.0)
    }
    pub fn contains(&self, x: f32, y: f32, view_width: f32) -> bool {
        let (left, top) = Self::frame_origin(view_width);
        self.visible && (left..left + 250.0).contains(&x) && (top..top + 250.0).contains(&y)
    }
    /// Consume all map-panel clicks, including inactive panel space.
    pub fn click(&mut self, x: f32, y: f32, view_width: f32) -> bool {
        if !self.contains(x, y, view_width) {
            return false;
        }
        let (left, top) = Self::frame_origin(view_width);
        let x = x - left;
        let y = y - top;
        if !(0.0..250.0).contains(&x) || !(0.0..250.0).contains(&y) {
            return false;
        }
        if (228.0..250.0).contains(&y) {
            match x {
                75.0..100.0 => self.zoom = 2,
                108.0..133.0 => self.zoom = self.zoom.saturating_sub(1).max(1),
                141.0..166.0 => self.zoom = (self.zoom + 1).min(4),
                _ => {}
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_zoom_keeps_cursor_anchored_and_pan_stays_within_world() {
        let map = Minimap::new(4200, 1200);
        let viewport = Vec2::new(1600.0, 900.0);
        let mut view = MapView::centered(TilePos::new(2100, 500));
        let cursor = Vec2::new(320.0, 250.0);
        let anchor = view.tile_at(cursor, viewport);
        view.zoom_at(3.0, cursor, viewport, &map);
        assert!((view.tile_at(cursor, viewport) - anchor).length() < 0.001);
        assert!((view.pixel_at(anchor, viewport) - cursor).length() < 0.002);
        view.pan(Vec2::splat(1_000_000.0), viewport, &map);
        assert_eq!(view.tile_at(viewport * 0.5, viewport), Vec2::ZERO);
        view.pan(Vec2::splat(-1_000_000.0), viewport, &map);
        assert_eq!(
            view.tile_at(viewport * 0.5, viewport),
            Vec2::new(4200.0, 1200.0)
        );
    }

    #[test]
    fn exploration_is_bounded_and_new_sessions_are_dark() {
        let mut m = Minimap::new(20, 10);
        assert!(!m.explored(5, 5));
        m.reveal(5, 5);
        m.reveal(-1, 0);
        m.reveal(20, 0);
        assert!(m.explored(5, 5));
        assert!(!m.explored(6, 5));
        m.clear();
        assert!(!m.explored(5, 5));
        assert!(!m.explored(i32::MAX, i32::MAX));
    }
    #[test]
    fn map_buttons_and_panel_clicks_do_not_fall_through_to_gameplay() {
        let mut m = Minimap::new(1, 1);
        let (x, y) = Minimap::frame_origin(1280.0);
        assert!(m.click(x + 20.0, y + 20.0, 1280.0));
        for _ in 0..8 {
            m.click(x + 150.0, y + 238.0, 1280.0);
        }
        assert_eq!(m.zoom, 4);
        m.click(x + 85.0, y + 238.0, 1280.0);
        assert_eq!(m.zoom, 2);
        for _ in 0..8 {
            m.click(x + 115.0, y + 238.0, 1280.0);
        }
        assert_eq!(m.zoom, 1);
        m.visible = false;
        assert!(!m.click(x + 20.0, y + 20.0, 1280.0));
    }
}
