use serde::{Deserialize, Serialize};

/// Responsive window sizing rules (no sidebar — 100% scene width).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub min_window_width: f32,
    pub min_window_height: f32,
    pub optimal_aspect_ratio: f32,
    pub min_aspect_ratio: f32,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            min_window_width: 800.0,
            min_window_height: 600.0,
            optimal_aspect_ratio: 16.0 / 9.0,
            min_aspect_ratio: 4.0 / 3.0,
        }
    }
}

/// Computed logical frame metrics for the full-window scene and floating HUD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameLayout {
    pub window_width: f32,
    pub window_height: f32,
    pub aspect_ratio: f32,
    pub ui_scale: f32,
}

impl FrameLayout {
    pub fn compute(window_width: f32, window_height: f32) -> Self {
        let w = window_width.max(320.0);
        let h = window_height.max(240.0);
        let ui_scale = (h / 720.0).min(w / 1060.0).clamp(0.72, 1.45);
        Self {
            window_width: w,
            window_height: h,
            aspect_ratio: w / h,
            ui_scale,
        }
    }

    pub fn clamp_window_to_min_aspect(w: f32, h: f32, cfg: &LayoutConfig) -> (f32, f32) {
        let mut width = w.max(cfg.min_window_width);
        let height = h.max(cfg.min_window_height);
        if width / height < cfg.min_aspect_ratio {
            width = height * cfg.min_aspect_ratio;
        }
        (width, height)
    }
}
