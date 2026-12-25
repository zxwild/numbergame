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
