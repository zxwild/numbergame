use number_ui::hud::DesktopFullscreenState;
use number_ui::icons::{
    build_avatar_icon, build_fullscreen_enter_icon, build_fullscreen_exit_icon, build_gear_icon,
    build_sound_icon,
};
use number_ui::roller_model::AnswerRoller;

#[test]
fn roller_starts_unset_and_steps_through_0_to_10() {
    let mut roller = AnswerRoller::new_0_to_10();
    assert_eq!(roller.len(), 12);
    assert_eq!(roller.selected_value(), None);

    assert!(roller.step_by(1));
    assert_eq!(roller.selected_value(), Some(0));

    assert!(roller.step_by(5));
    assert_eq!(roller.selected_value(), Some(5));

    assert!(roller.step_by(5));
    assert_eq!(roller.selected_value(), Some(10));

    // Wrap around back to "?"
    assert!(roller.step_by(1));
    assert_eq!(roller.selected_value(), None);

    // Direct selection of 0 (valid for 0 + 0 = 0)
    assert!(roller.select_number(0));
    assert_eq!(roller.selected_value(), Some(0));
}

#[test]
fn roller_drag_coasts_and_snaps_cleanly() {
    let mut roller = AnswerRoller::new_0_to_10();
    roller.begin_drag();
    for _ in 0..4 {
        roller.drag_delta_y_with_dt(-28.0, 0.016);
    }
    roller.end_drag();
    for _ in 0..120 {
        roller.tick(0.016);
    }
    assert!(roller.selected_value().is_some());
    let slots = roller.project_visible_slots(64.0);
    assert_eq!(slots.len(), 5);
    assert!(slots[2].is_selected);
}

#[test]
fn procedural_ui_icons_render_non_empty_rgba_pixels() {
    for img in [
        build_sound_icon(64, false),
        build_sound_icon(64, true),
        build_gear_icon(64),
        build_fullscreen_enter_icon(64),
        build_fullscreen_exit_icon(64),
        build_avatar_icon("fox", 64),
        build_avatar_icon("panda", 64),
    ] {
        let bytes = img.data.as_ref().expect("icon image must contain bytes");
        assert_eq!(bytes.len(), 64 * 64 * 4);
        assert!(
            bytes.as_chunks::<4>().0.iter().any(|px| px[3] > 200),
            "icon must draw visible opaque pixels"
        );
    }
}

#[test]
fn desktop_fullscreen_restores_maximized_state_on_macos_and_desktop() {
    // 1. macOS async Spaces flow: window starts maximized -> enters fullscreen -> exits fullscreen.
    let mut mac = DesktopFullscreenState::default();
    assert!(!mac.step(false, true, true, true, 0.016));
    mac.note_enter_requested(true);
    // While in fullscreen, macOS primes set_maximized(true) once.
    assert!(mac.step(true, false, false, true, 0.016));
    assert!(!mac.step(true, false, false, true, 0.016));
    // Exit fullscreen: immediately triggers restore and keeps watching until OS settles maximized.
    assert!(mac.step(false, false, true, true, 0.016));
    assert!(!mac.step(false, false, true, true, 0.05));
    assert!(mac.step(false, false, true, true, 0.10));
    // Once OS confirms maximized after restore, watch stops.
    assert!(!mac.step(false, true, true, true, 0.016));

    // 2. Non-maximized window stays un-maximized after fullscreen exit.
    let mut normal = DesktopFullscreenState::default();
    assert!(!normal.step(false, false, true, true, 0.016));
    normal.note_enter_requested(false);
    assert!(!normal.step(true, false, false, true, 0.016));
    assert!(!normal.step(false, false, true, true, 0.016));
}
