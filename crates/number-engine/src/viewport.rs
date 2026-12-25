use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColorConfig, Projection, ScalingMode};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResizeConstraints, WindowResolution};
use number_core::{FrameLayout, LayoutConfig, SavedWindowSize};

use crate::resources::GameConfigResource;

/// Reference vertical world height for all 2D scenes.
pub const WORLD_HEIGHT: f32 = 720.0;

/// Render layers cleanly separating the 2D scene world and full-window UI overlay.
pub const SCENE_2D_LAYER: usize = 0;
pub const UI_OVERLAY_LAYER: usize = 1;

/// Primary 2D scene camera showing the kitchen table, plates, and interactive apples.
#[derive(Component, Debug)]
pub struct Scene2dCamera;

/// Full-window UI overlay camera rendering the floating HUD, roller, modals, and curtain.
#[derive(Component, Debug)]
pub struct UiOverlayCamera;

/// Live responsive frame state (100% scene width, no sidebar).
#[derive(Resource, Debug, Clone)]
pub struct LayoutState {
    pub frame: FrameLayout,
}

impl Default for LayoutState {
    fn default() -> Self {
        Self {
            frame: FrameLayout::compute(1280.0, 720.0),
        }
    }
}

/// Builds the primary [`Window`] configuration with optimal 16:9 size and 4:3 minimum constraints.
pub fn primary_window_config_with_saved_size(
    title: impl Into<String>,
    config: &LayoutConfig,
    saved_size: Option<SavedWindowSize>,
) -> Window {
    let (init_w, init_h) = if let Some(saved) = saved_size {
        let raw_w = (saved.width as f32).clamp(config.min_window_width, 8192.0);
        let raw_h = (saved.height as f32).clamp(config.min_window_height, 8192.0);
        let (cw, ch) = FrameLayout::clamp_window_to_min_aspect(raw_w, raw_h, config);
        (cw.round() as u32, ch.round() as u32)
    } else {
        let opt_h = 720_u32;
        let opt_w = (opt_h as f32 * config.optimal_aspect_ratio).round() as u32;
        (opt_w, opt_h)
    };

    Window {
        title: title.into(),
        resolution: WindowResolution::new(init_w, init_h),
        resize_constraints: WindowResizeConstraints {
            min_width: config.min_window_width,
            min_height: config.min_window_height,
            ..default()
        },
        ..default()
    }
}

pub fn spawn_cameras(mut commands: Commands) {
    // 2D scene camera (layer 0) with fixed vertical world height of 720 units.
    commands.spawn((
        Name::new("Scene2dCamera"),
        Scene2dCamera,
        Camera2d,
        Camera {
            order: 0,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.96, 0.91, 0.82)),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: WORLD_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
        RenderLayers::layer(SCENE_2D_LAYER),
    ));

    // Full-window UI camera (layer 1) receiving all floating HUD, roller, modals, and curtain.
    commands.spawn((
        Name::new("UiOverlayCamera"),
        UiOverlayCamera,
        Camera2d,
        IsDefaultUiCamera,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        RenderLayers::layer(UI_OVERLAY_LAYER),
    ));
}

pub fn sync_viewport_and_ui_scale(
    window_query: Query<&Window, With<PrimaryWindow>>,
    _config: Res<GameConfigResource>,
    mut layout: ResMut<LayoutState>,
    mut ui_scale: Option<ResMut<UiScale>>,
) {
    let Ok(window) = window_query.single() else {
        return;
    };
    let w = window.width();
    let h = window.height();
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let frame = FrameLayout::compute(w, h);
    if let Some(ref mut scale) = ui_scale
        && (frame.ui_scale - scale.0).abs() > 0.001
    {
        scale.0 = frame.ui_scale;
    }
    layout.frame = frame;
}
