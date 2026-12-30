//! Shared crafting-page geometry and display data. The simulation owns recipe selection.
use crate::ids::ItemId;
use glam::Vec2;

pub const PAGE_SIZE: usize = 4;
pub const PANEL: [f32; 4] = [20.0, 75.0, 360.0, 188.0];
pub const PREVIOUS: [f32; 4] = [30.0, 236.0, 80.0, 20.0];
pub const NEXT: [f32; 4] = [288.0, 236.0, 80.0, 20.0];

pub fn contains(rect: [f32; 4], point: Vec2) -> bool {
    point.x >= rect[0]
        && point.y >= rect[1]
        && point.x < rect[0] + rect[2]
        && point.y < rect[1] + rect[3]
}

pub fn page_start(offset: usize, total: usize) -> usize {
    offset.min(total.saturating_sub(1)) / PAGE_SIZE * PAGE_SIZE
}

pub fn row_rect(index: usize) -> [f32; 4] {
    [26.0, 97.0 + index as f32 * 32.0, 348.0, 28.0]
}

#[derive(Clone, Debug)]
pub struct CraftingRow {
    pub item: ItemId,
    pub count: i32,
    pub label: String,
    pub ingredients: String,
}

#[derive(Clone, Debug, Default)]
pub struct CraftingView {
    pub rows: Vec<CraftingRow>,
    pub page: usize,
    pub pages: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shrinking_lists_clamp_pages_and_navigation_does_not_overlap_recipe_rows() {
        assert_eq!(page_start(usize::MAX, 0), 0);
        assert_eq!(page_start(8, 5), 4);
        assert_eq!(page_start(4, 4), 0);
        assert!(contains(NEXT, Vec2::new(367.0, 255.0)));
        assert!(!contains(NEXT, Vec2::new(368.0, 255.0)));
        for row in 0..4 {
            assert!(!contains(row_rect(row), Vec2::new(300.0, 244.0)));
        }
    }
}
