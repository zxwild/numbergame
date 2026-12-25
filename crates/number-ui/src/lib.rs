pub mod floating_selector;
pub mod fonts;
pub mod hud;
pub mod icons;
pub mod modals;
pub mod roller_model;
pub mod style;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use number_engine::resources::UiModalBlocking;

use crate::floating_selector::{
    FloatingSelectorCard, FloatingSelectorState, spawn_floating_selector, sync_selector_visuals,
    update_selector_input,
};
use crate::fonts::{LoadedUiFonts, register_embedded_ui_fonts};
#[cfg(not(target_arch = "wasm32"))]
use crate::hud::DesktopFullscreenState;
use crate::hud::{
    HudFullscreenButton, HudMuteButton, HudProfileButton, HudSettingsButton, spawn_floating_hud,
    sync_fullscreen_hud, sync_hud_equation_and_toast, sync_hud_hover_and_profile,
};
use crate::icons::init_ui_icons;
use crate::modals::{
    SettingsModalState, handle_modal_keyboard_and_blocking, rebuild_settings_modal,
};

/// Sidebar-free UI plugin providing floating top HUD, bottom cylindrical drum selector, and modals.
pub struct NumberUiPlugin;

impl Plugin for NumberUiPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        app.init_resource::<DesktopFullscreenState>();

        app.init_resource::<LoadedUiFonts>()
            .init_resource::<FloatingSelectorState>()
            .init_resource::<SettingsModalState>()
            .add_systems(Startup, (register_embedded_ui_fonts, init_ui_icons))
            .add_systems(PostStartup, (spawn_floating_hud, spawn_floating_selector))
            .add_systems(
                Update,
                (
                    sync_pointer_over_ui_flag,
                    handle_modal_keyboard_and_blocking,
                    rebuild_settings_modal,
                    sync_fullscreen_hud,
                    sync_hud_hover_and_profile,
                    sync_hud_equation_and_toast,
                    update_selector_input,
                    sync_selector_visuals,
                )
                    .chain(),
            );
    }
}

#[allow(clippy::type_complexity)]
fn sync_pointer_over_ui_flag(
    mut blocking: ResMut<UiModalBlocking>,
    selector_state: Res<FloatingSelectorState>,
    hovered_q: Query<
        &Hovered,
        Or<(
            With<FloatingSelectorCard>,
            With<HudProfileButton>,
            With<HudMuteButton>,
            With<HudSettingsButton>,
            With<HudFullscreenButton>,
        )>,
    >,
) {
    let hovered_any = hovered_q.iter().any(|h| h.get());
    blocking.pointer_over_ui = hovered_any || selector_state.roller.is_dragging();
}
