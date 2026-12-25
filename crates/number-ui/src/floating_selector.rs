use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use number_core::{AudioCue, GameLoopPhase};
use number_engine::game_loop::GameLoopState;
use number_engine::resources::{
    ActiveProblemState, AudioCueMessage, LocalizationResource, SubmitAnswerRequest,
    UiModalBlocking,
};

use crate::roller_model::AnswerRoller;
use crate::style::{palette, ui_font_bold};

/// Live state for the bottom-center floating answer drum.
#[derive(Resource, Debug)]
pub struct FloatingSelectorState {
    pub roller: AnswerRoller,
    last_round_index: u32,
    drum_drag_last_y: Option<f32>,
    /// Tracks digit-1 followed by digit-0 on keyboard for typing `10`.
    recent_one_timer: f32,
}

impl Default for FloatingSelectorState {
    fn default() -> Self {
        Self {
            roller: AnswerRoller::new_0_to_10(),
            last_round_index: 0,
            drum_drag_last_y: None,
            recent_one_timer: 0.0,
        }
    }
}

#[derive(Component)]
pub struct FloatingSelectorCard;

#[derive(Component)]
pub(crate) struct StepButton(i32);

#[derive(Component)]
pub(crate) struct DrumViewport;

#[derive(Component)]
pub(crate) struct DrumSlotNode(usize);

#[derive(Component)]
pub(crate) struct DrumSlotText(usize);

#[derive(Component)]
pub(crate) struct CheckAnswerButton;

#[derive(Component)]
pub(crate) struct CheckAnswerLabel;

const DRUM_HEIGHT_PX: f32 = 112.0;
const DRUM_RADIUS_PX: f32 = 64.0;

pub fn spawn_floating_selector(mut commands: Commands, i18n: Res<LocalizationResource>) {
    let check_text = i18n.0.t("btn-check");

    commands
        .spawn((
            Name::new("FloatingSelectorAnchor"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(20),
        ))
        .with_children(|anchor| {
            anchor
                .spawn((
                    Name::new("FloatingSelectorCard"),
                    FloatingSelectorCard,
                    Hovered::default(),
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(14.0),
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(26.0)),
                        ..default()
                    },
                    BackgroundColor(palette::CARD_BG),
                    BorderColor::all(palette::CARD_BORDER),
                    BoxShadow::new(
                        Color::srgba(0.16, 0.10, 0.04, 0.24),
                        Val::Px(0.0),
                        Val::Px(6.0),
                        Val::Px(0.0),
                        Val::Px(14.0),
                    ),
                ))
                .with_children(|card| {
                    // Minus (-) stepper button
                    card.spawn((
                        Name::new("RollerMinusButton"),
                        StepButton(-1),
                        Hovered::default(),
                        Node {
                            width: Val::Px(52.0),
                            height: Val::Px(52.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(16.0)),
                            ..default()
                        },
                        BackgroundColor(palette::STEP_BTN_BG),
                        BorderColor::all(palette::CARD_BORDER),
                    ))
                    .observe(on_step_button_click)
                    .with_children(|b| {
                        b.spawn((
                            Text::new("−"),
                            ui_font_bold(32.0),
                            TextColor(palette::INK_DARK),
                            Pickable::IGNORE,
                        ));
                    });

                    // Cylindrical 3D rotating number drum viewport (?, 0..=10)
                    card.spawn((
                        Name::new("AnswerDrumViewport"),
                        DrumViewport,
                        Hovered::default(),
                        Node {
                            width: Val::Px(96.0),
                            height: Val::Px(DRUM_HEIGHT_PX),
                            overflow: Overflow::clip(),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(3.0)),
                            border_radius: BorderRadius::all(Val::Px(18.0)),
                            ..default()
                        },
                        BackgroundColor(palette::DRUM_BG),
                        BorderColor::all(palette::CARD_BORDER),
                    ))
                    .observe(on_drum_pointer_press)
                    .with_children(|drum| {
                        // Golden center selection window band
                        drum.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(4.0),
                                right: Val::Px(4.0),
                                top: Val::Px((DRUM_HEIGHT_PX - 46.0) * 0.5),
                                height: Val::Px(46.0),
                                border: UiRect::vertical(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                ..default()
                            },
                            BackgroundColor(palette::DRUM_WINDOW),
                            BorderColor::all(palette::DRUM_WINDOW_BORDER),
                            Pickable::IGNORE,
                        ));

                        // 5 projected cylindrical text slots
                        for slot_idx in 0..5 {
                            drum.spawn((
                                DrumSlotNode(slot_idx),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Percent(100.0),
                                    height: Val::Px(44.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    DrumSlotText(slot_idx),
                                    Text::new("?"),
                                    ui_font_bold(36.0),
                                    TextColor(palette::INK_DARK),
                                    Pickable::IGNORE,
                                ));
                            });
                        }
                    });

                    // Plus (+) stepper button
                    card.spawn((
                        Name::new("RollerPlusButton"),
                        StepButton(1),
                        Hovered::default(),
                        Node {
                            width: Val::Px(52.0),
                            height: Val::Px(52.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(16.0)),
                            ..default()
                        },
                        BackgroundColor(palette::STEP_BTN_BG),
                        BorderColor::all(palette::CARD_BORDER),
                    ))
                    .observe(on_step_button_click)
                    .with_children(|b| {
                        b.spawn((
                            Text::new("+"),
                            ui_font_bold(32.0),
                            TextColor(palette::INK_DARK),
                            Pickable::IGNORE,
                        ));
                    });

                    // Large friendly "Check" button
                    card.spawn((
                        Name::new("CheckAnswerButton"),
                        CheckAnswerButton,
                        Hovered::default(),
                        Node {
                            min_width: Val::Px(168.0),
                            height: Val::Px(64.0),
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(3.0)),
                            border_radius: BorderRadius::all(Val::Px(20.0)),
                            ..default()
                        },
                        BackgroundColor(palette::ANSWER_BTN_DISABLED),
                        BorderColor::all(palette::ANSWER_BTN_DISABLED_BORDER),
                    ))
                    .observe(on_check_button_click)
                    .with_children(|btn| {
                        btn.spawn((
                            CheckAnswerLabel,
                            Text::new(check_text),
                            ui_font_bold(24.0),
                            TextColor(Color::WHITE),
                            Pickable::IGNORE,
                        ));
                    });
                });
        });
}

fn on_step_button_click(
    trigger: On<PointerClick>,
    game_loop: Res<GameLoopState>,
    blocking: Res<UiModalBlocking>,
    step_q: Query<&StepButton>,
    mut selector: ResMut<FloatingSelectorState>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    if game_loop.phase != GameLoopPhase::AwaitingAnswer || blocking.is_open {
        return;
    }
    if let Ok(step) = step_q.get(trigger.entity)
        && selector.roller.step_by(step.0)
    {
        audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
    }
}

fn on_drum_pointer_press(
    _trigger: On<PointerPress>,
    game_loop: Res<GameLoopState>,
    blocking: Res<UiModalBlocking>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut selector: ResMut<FloatingSelectorState>,
) {
    if game_loop.phase != GameLoopPhase::AwaitingAnswer || blocking.is_open {
        return;
    }
    selector.roller.begin_drag();
    selector.drum_drag_last_y = window_q
        .single()
        .ok()
        .and_then(|w| w.cursor_position())
        .map(|p| p.y);
}

fn on_check_button_click(
    _trigger: On<PointerClick>,
    game_loop: Res<GameLoopState>,
    blocking: Res<UiModalBlocking>,
    selector: Res<FloatingSelectorState>,
    mut submit_writer: MessageWriter<SubmitAnswerRequest>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    if game_loop.phase != GameLoopPhase::AwaitingAnswer || blocking.is_open {
        return;
    }
    if let Some(answer) = selector.roller.selected_value() {
        audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
        submit_writer.write(SubmitAnswerRequest(answer));
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn update_selector_input(
    time: Res<Time>,
    game_loop: Res<GameLoopState>,
    problem_state: Res<ActiveProblemState>,
    blocking: Res<UiModalBlocking>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel_reader: MessageReader<MouseWheel>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    drum_q: Query<&Hovered, With<DrumViewport>>,
    mut selector: ResMut<FloatingSelectorState>,
    mut submit_writer: MessageWriter<SubmitAnswerRequest>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    let dt = time.delta_secs().min(0.05);

    if selector.last_round_index != problem_state.round_index {
        selector.last_round_index = problem_state.round_index;
        selector.roller.reset_to_unset();
        selector.drum_drag_last_y = None;
    }

    if selector.recent_one_timer > 0.0 {
        selector.recent_one_timer = (selector.recent_one_timer - dt).max(0.0);
    }

    let interactive = game_loop.phase == GameLoopPhase::AwaitingAnswer && !blocking.is_open;
    let drum_hovered = drum_q.single().map(|h| h.get()).unwrap_or(false);

    if interactive {
        if drum_hovered {
            for ev in wheel_reader.read() {
                let is_px = matches!(ev.unit, MouseScrollUnit::Pixel);
                let steps = selector.roller.apply_scroll(-ev.y, is_px);
                if steps != 0 {
                    audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
                }
            }
        } else {
            wheel_reader.clear();
        }

        if selector.roller.is_dragging() {
            if mouse.pressed(MouseButton::Left) {
                let cursor_y = window_q
                    .single()
                    .ok()
                    .and_then(|w| w.cursor_position())
                    .map(|p| p.y);
                if let (Some(cur_y), Some(prev_y)) = (cursor_y, selector.drum_drag_last_y) {
                    let dy = cur_y - prev_y;
                    if dy.abs() > 0.1 && selector.roller.drag_delta_y_with_dt(dy, dt) {
                        audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
                    }
                    selector.drum_drag_last_y = Some(cur_y);
                }
            } else {
                selector.roller.end_drag();
                selector.drum_drag_last_y = None;
            }
        }

        // Desktop keyboard shortcuts (arrows, 0..=9, 1+0 -> 10, Enter).
        if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::ArrowRight) {
            if selector.roller.step_by(1) {
                audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
            }
        } else if (keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::ArrowLeft))
            && selector.roller.step_by(-1)
        {
            audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
        }

        let digit_keys: &[(KeyCode, u8)] = &[
            (KeyCode::Digit0, 0),
            (KeyCode::Numpad0, 0),
            (KeyCode::Digit1, 1),
            (KeyCode::Numpad1, 1),
            (KeyCode::Digit2, 2),
            (KeyCode::Numpad2, 2),
            (KeyCode::Digit3, 3),
            (KeyCode::Numpad3, 3),
            (KeyCode::Digit4, 4),
            (KeyCode::Numpad4, 4),
            (KeyCode::Digit5, 5),
            (KeyCode::Numpad5, 5),
            (KeyCode::Digit6, 6),
            (KeyCode::Numpad6, 6),
            (KeyCode::Digit7, 7),
            (KeyCode::Numpad7, 7),
            (KeyCode::Digit8, 8),
            (KeyCode::Numpad8, 8),
            (KeyCode::Digit9, 9),
            (KeyCode::Numpad9, 9),
        ];
        for &(code, d) in digit_keys {
            if keys.just_pressed(code) {
                let target = if d == 0 && selector.recent_one_timer > 0.0 {
                    selector.recent_one_timer = 0.0;
                    10
                } else {
                    if d == 1 {
                        selector.recent_one_timer = 0.65;
                    } else {
                        selector.recent_one_timer = 0.0;
                    }
                    d
                };
                if selector.roller.select_number(target) {
                    audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
                }
            }
        }

        if (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter))
            && let Some(answer) = selector.roller.selected_value()
        {
            audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
            submit_writer.write(SubmitAnswerRequest(answer));
        }
    } else {
        wheel_reader.clear();
        if selector.roller.is_dragging() {
            selector.roller.end_drag();
            selector.drum_drag_last_y = None;
        }
    }

    if selector.roller.tick(dt) {
        audio_writer.write(AudioCueMessage(AudioCue::RollerStep));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_selector_visuals(
    game_loop: Res<GameLoopState>,
    problem_state: Res<ActiveProblemState>,
    blocking: Res<UiModalBlocking>,
    i18n: Res<LocalizationResource>,
    selector: Res<FloatingSelectorState>,
    mut step_q: Query<(&Hovered, &mut BackgroundColor), (With<StepButton>, Without<CheckAnswerButton>)>,
    mut check_q: Query<(&Hovered, &mut BackgroundColor, &mut BorderColor), With<CheckAnswerButton>>,
    mut check_label_q: Query<&mut Text, (With<CheckAnswerLabel>, Without<DrumSlotText>)>,
    mut slot_nodes_q: Query<(&DrumSlotNode, &mut Node, &mut UiTransform)>,
    mut slot_texts_q: Query<(&DrumSlotText, &mut Text, &mut TextColor)>,
    mut card_q: Query<
        (&mut BorderColor, &mut UiTransform),
        (
            With<FloatingSelectorCard>,
            Without<DrumSlotNode>,
            Without<CheckAnswerButton>,
        ),
    >,
) {
    let interactive = game_loop.phase == GameLoopPhase::AwaitingAnswer && !blocking.is_open;

    for (hovered, mut bg) in step_q.iter_mut() {
        *bg = if interactive && hovered.get() {
            BackgroundColor(palette::STEP_BTN_HOVER)
        } else {
            BackgroundColor(palette::STEP_BTN_BG)
        };
    }

    let can_submit = interactive && selector.roller.selected_value().is_some();
    if let Ok((hovered, mut bg, mut border)) = check_q.single_mut() {
        if can_submit {
            *bg = BackgroundColor(if hovered.get() {
                palette::ANSWER_BTN_HOVER
            } else {
                palette::ANSWER_BTN_BG
            });
            *border = BorderColor::all(palette::ANSWER_BTN_BORDER);
        } else {
            *bg = BackgroundColor(palette::ANSWER_BTN_DISABLED);
            *border = BorderColor::all(palette::ANSWER_BTN_DISABLED_BORDER);
        }
    }

    if let Ok(mut label) = check_label_q.single_mut() {
        let localized = i18n.0.t("btn-check");
        if label.0 != localized {
            label.0 = localized;
        }
    }

    let slots = selector.roller.project_visible_slots(DRUM_RADIUS_PX);
    for (slot_node, mut node, mut ui_tf) in slot_nodes_q.iter_mut() {
        let proj = &slots[slot_node.0];
        let center_top = (DRUM_HEIGHT_PX - 44.0) * 0.5 + proj.y_offset_px;
        node.top = Val::Px(center_top);
        ui_tf.scale = Vec2::new(proj.scale_x, proj.scale_y);
    }
    for (slot_text, mut text, mut color) in slot_texts_q.iter_mut() {
        let proj = &slots[slot_text.0];
        if text.0 != proj.label {
            text.0 = proj.label.clone();
        }
        let base = if proj.value.is_none() || !proj.is_selected {
            palette::INK_MUTED
        } else {
            palette::INK_DARK
        };
        color.0 = base.with_alpha(proj.alpha);
    }

    if let Ok((mut border, mut ui_tf)) = card_q.single_mut() {
        if problem_state.wrong_feedback_timer > 0.0 {
            let w = problem_state.wrong_feedback_timer;
            let shake_x = (w * 38.0).sin() * 7.0 * (w / 0.85).min(1.0);
            ui_tf.translation = Val2::px(shake_x, 0.0);
            *border = BorderColor::all(palette::ERROR_BORDER);
        } else if game_loop.phase == GameLoopPhase::Celebrating {
            ui_tf.translation = Val2::ZERO;
            *border = BorderColor::all(palette::SUCCESS_BORDER);
        } else {
            ui_tf.translation = Val2::ZERO;
            *border = BorderColor::all(palette::CARD_BORDER);
        }
    }
}
