//! Shared screen-space geometry for the Journey difficulty control.
pub const TOGGLE: [f32; 4] = [490.0, 20.0, 125.0, 36.0];
pub const PANEL: [f32; 4] = [490.0, 70.0, 300.0, 168.0];
pub const TRACK: [f32; 4] = [510.0, 136.0, 260.0, 20.0];
pub const PRESETS: [f32; 4] = [0.5, 1.0, 2.0, 3.0];

pub fn contains(rect: [f32; 4], x: f32, y: f32) -> bool {
    x >= rect[0] && x < rect[0] + rect[2] && y >= rect[1] && y < rect[1] + rect[3]
}
pub fn preset_rect(index: usize) -> [f32; 4] {
    [510.0 + index as f32 * 65.0, 184.0, 58.0, 26.0]
}

#[derive(Debug, Clone, Copy)]
pub struct JourneyDifficultyView {
    pub base_factor: Option<f32>,
    pub effective_factor: f32,
    pub open: bool,
}
