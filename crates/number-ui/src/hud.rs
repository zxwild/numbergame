use bevy::picking::hover::Hovered;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use number_core::{AudioCue, DifficultyTransition, GameLoopPhase};
use number_engine::game_loop::GameLoopState;
use number_engine::resources::{
    ActiveDifficulty, ActiveProblemState, AudioCueMessage, AudioSettingsChangedMessage,
    GameConfigResource, LocalizationResource, ProfileManagerResource,
};

use crate::modals::{ModalTab, SettingsModalState};
use crate::style::{avatar_badge_style, palette, ui_font, ui_font_bold};

#[derive(Component)]
pub struct HudProfileButton;

#[derive(Component)]
pub(crate) struct HudAvatarCircle;

#[derive(Component)]
pub(crate) struct HudAvatarLetter;

#[derive(Component)]
pub(crate) struct HudProfileNameText;

#[derive(Component)]
pub(crate) struct HudLevelBadgeText;

#[derive(Component)]
pub(crate) struct EquationBannerCard;

#[derive(Component)]
pub(crate) struct EquationBannerText;

#[derive(Component)]
pub(crate) struct FeedbackToastPill;

#[derive(Component)]
pub(crate) struct FeedbackToastText;

#[derive(Component)]
pub struct HudMuteButton;

#[derive(Component)]
pub(crate) struct HudMuteLabel;

#[derive(Component)]
pub struct HudSettingsButton;

#[derive(Component)]
pub struct HudFullscreenButton;

pub fn spawn_floating_hud(mut commands: Commands) {
    commands
        .spawn((
            Name::new("FloatingHudTopBar"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                right: Val::Px(16.0),
                top: Val::Px(12.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(30),
        ))
        .with_children(|bar| {
            // 1. Top-left: Compact profile pill (avatar + name + level badge).
            bar.spawn((
                Name::new("HudProfilePill"),
                HudProfileButton,
                Hovered::default(),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(28.0)),
                    ..default()
                },
                BackgroundColor(palette::HUD_PILL_BG),
                BorderColor::all(palette::CARD_BORDER),
                BoxShadow::new(
                    Color::srgba(0.16, 0.10, 0.04, 0.18),
                    Val::Px(0.0),
                    Val::Px(3.0),
                    Val::Px(0.0),
                    Val::Px(8.0),
                ),
            ))
            .observe(on_click_profile_pill)
            .with_children(|pill| {
                pill.spawn((
                    HudAvatarCircle,
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(34.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(17.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.90, 0.45, 0.18)),
                    Pickable::IGNORE,
                ))
                .with_children(|av| {
                    av.spawn((
                        HudAvatarLetter,
                        Text::new("F"),
                        ui_font_bold(18.0),
                        TextColor(Color::WHITE),
                        Pickable::IGNORE,
                    ));
                });

                pill.spawn((
                    HudProfileNameText,
                    Text::new("Player"),
                    ui_font_bold(18.0),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));

                pill.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(palette::LEVEL_BADGE_BG),
                    BorderColor::all(palette::LEVEL_BADGE_BORDER),
                    Pickable::IGNORE,
                ))
                .with_children(|badge| {
                    badge.spawn((
                        HudLevelBadgeText,
                        Text::new("Lv. 1"),
                        ui_font_bold(14.0),
                        TextColor(palette::INK_DARK),
                        Pickable::IGNORE,
                    ));
                });
            });

            // 2. Top-center: Live equation banner ("3 + 2 = ?") + subtle feedback toast below.
            bar.spawn((
                Name::new("EquationCenterColumn"),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|col| {
                col.spawn((
                    Name::new("EquationBannerCard"),
                    EquationBannerCard,
                    Node {
                        padding: UiRect::axes(Val::Px(28.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(24.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(palette::HUD_PILL_BG),
                    BorderColor::all(palette::CARD_BORDER),
                    BoxShadow::new(
                        Color::srgba(0.16, 0.10, 0.04, 0.20),
                        Val::Px(0.0),
                        Val::Px(4.0),
                        Val::Px(0.0),
                        Val::Px(10.0),
                    ),
                    Pickable::IGNORE,
                ))
                .with_children(|card| {
                    card.spawn((
                        EquationBannerText,
                        Text::new("1 + 1 = ?"),
                        ui_font_bold(36.0),
                        TextColor(palette::INK_DARK),
                        Pickable::IGNORE,
                    ));
                });

                col.spawn((
                    Name::new("FeedbackToastPill"),
                    FeedbackToastPill,
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(5.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(14.0)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(palette::SUCCESS_BG),
                    BorderColor::all(palette::SUCCESS_BORDER),
                    Pickable::IGNORE,
                ))
                .with_children(|toast| {
                    toast.spawn((
                        FeedbackToastText,
                        Text::new(""),
                        ui_font_bold(16.0),
                        TextColor(palette::INK_DARK),
                        Pickable::IGNORE,
                    ));
                });
            });

            // 3. Top-right: Compact controls (Sound mute, Settings, Fullscreen).
            bar.spawn((
                Name::new("HudRightControls"),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|right| {
                right
                    .spawn((
                        Name::new("HudMuteButton"),
                        HudMuteButton,
                        Hovered::default(),
                        Node {
                            width: Val::Px(48.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(16.0)),
                            ..default()
                        },
                        BackgroundColor(palette::HUD_PILL_BG),
                        BorderColor::all(palette::CARD_BORDER),
                    ))
                    .observe(on_click_mute)
                    .with_children(|b| {
                        b.spawn((
                            HudMuteLabel,
                            Text::new("♪"),
                            ui_font_bold(22.0),
                            TextColor(palette::INK_DARK),
                            Pickable::IGNORE,
                        ));
                    });

                right
                    .spawn((
                        Name::new("HudSettingsButton"),
                        HudSettingsButton,
                        Hovered::default(),
                        Node {
                            width: Val::Px(48.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(16.0)),
                            ..default()
                        },
                        BackgroundColor(palette::HUD_PILL_BG),
                        BorderColor::all(palette::CARD_BORDER),
                    ))
                    .observe(on_click_settings)
                    .with_children(|b| {
                        b.spawn((
                            Text::new("⚙"),
                            ui_font(22.0),
                            TextColor(palette::INK_DARK),
                            Pickable::IGNORE,
                        ));
                    });

                right
                    .spawn((
                        Name::new("HudFullscreenButton"),
                        HudFullscreenButton,
                        Hovered::default(),
                        Node {
                            width: Val::Px(48.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(16.0)),
                            ..default()
                        },
                        BackgroundColor(palette::HUD_PILL_BG),
                        BorderColor::all(palette::CARD_BORDER),
                    ))
                    .observe(on_click_fullscreen)
                    .with_children(|b| {
                        b.spawn((
                            Text::new("⛶"),
                            ui_font(20.0),
                            TextColor(palette::INK_DARK),
                            Pickable::IGNORE,
                        ));
                    });
            });
        });
}

fn on_click_profile_pill(
    _trigger: On<PointerClick>,
    mut modal_state: ResMut<SettingsModalState>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    modal_state.open_on(ModalTab::Profiles);
    audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
}

fn on_click_settings(
    _trigger: On<PointerClick>,
    mut modal_state: ResMut<SettingsModalState>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    modal_state.open_on(ModalTab::General);
    audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
}

fn on_click_mute(
    _trigger: On<PointerClick>,
    mut config: ResMut<GameConfigResource>,
    mut profiles: Option<ResMut<ProfileManagerResource>>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
    mut audio_cfg_writer: MessageWriter<AudioSettingsChangedMessage>,
) {
    config.0.audio.muted = !config.0.audio.muted;
    if let Some(ref mut mgr) = profiles {
        let _ = mgr.0.set_muted(config.0.audio.muted);
    }
    audio_cfg_writer.write(AudioSettingsChangedMessage);
    if !config.0.audio.muted {
        audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
    }
}

fn on_click_fullscreen(
    _trigger: On<PointerClick>,
    #[cfg(not(target_arch = "wasm32"))] mut window_q: Query<&mut Window, With<PrimaryWindow>>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(mut win) = window_q.single_mut() {
        win.mode = match win.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
    #[cfg(target_arch = "wasm32")]
    toggle_web_fullscreen();
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_hud_hover_and_profile(
    config: Res<GameConfigResource>,
    difficulty: Res<ActiveDifficulty>,
    i18n: Res<LocalizationResource>,
    profiles: Option<Res<ProfileManagerResource>>,
    mut hud_btns_q: Query<
        (&Hovered, &mut BackgroundColor),
        (
            Or<(
                With<HudProfileButton>,
                With<HudMuteButton>,
                With<HudSettingsButton>,
                With<HudFullscreenButton>,
            )>,
            Without<HudAvatarCircle>,
        ),
    >,
    mut avatar_bg_q: Query<&mut BackgroundColor, With<HudAvatarCircle>>,
    mut avatar_letter_q: Query<
        &mut Text,
        (
            With<HudAvatarLetter>,
            Without<HudProfileNameText>,
            Without<HudLevelBadgeText>,
            Without<HudMuteLabel>,
        ),
    >,
    mut name_q: Query<
        &mut Text,
        (
            With<HudProfileNameText>,
            Without<HudAvatarLetter>,
            Without<HudLevelBadgeText>,
            Without<HudMuteLabel>,
        ),
    >,
    mut level_q: Query<
        &mut Text,
        (
            With<HudLevelBadgeText>,
            Without<HudAvatarLetter>,
            Without<HudProfileNameText>,
            Without<HudMuteLabel>,
        ),
    >,
    mut mute_label_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<HudMuteLabel>,
            Without<HudAvatarLetter>,
            Without<HudProfileNameText>,
            Without<HudLevelBadgeText>,
        ),
    >,
) {
    for (hovered, mut bg) in hud_btns_q.iter_mut() {
        *bg = BackgroundColor(if hovered.get() {
            palette::HUD_PILL_HOVER
        } else {
            palette::HUD_PILL_BG
        });
    }

    if let Ok((mut text, mut color)) = mute_label_q.single_mut() {
        let icon = if config.0.audio.muted { "×" } else { "♪" };
        if text.0 != icon {
            text.0 = icon.to_string();
        }
        color.0 = if config.0.audio.muted {
            palette::DANGER_BTN
        } else {
            palette::INK_DARK
        };
    }

    if let Some(ref mgr) = profiles
        && let Some(active) = mgr.0.active_profile()
    {
        let (av_col, av_letter) = avatar_badge_style(&active.avatar_id);
        if let Ok(mut bg) = avatar_bg_q.single_mut() {
            bg.0 = av_col;
        }
        if let Ok(mut letter) = avatar_letter_q.single_mut()
            && letter.0 != av_letter
        {
            letter.0 = av_letter.to_string();
        }
        if let Ok(mut name) = name_q.single_mut()
            && name.0 != active.name
        {
            name.0 = active.name.clone();
        }
    }

    let level_label = i18n
        .0
        .t_int("hud-level", "level", (difficulty.stage_index + 1) as i64);
    if let Ok(mut lvl) = level_q.single_mut()
        && lvl.0 != level_label
    {
        lvl.0 = level_label;
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn sync_hud_equation_and_toast(
    game_loop: Res<GameLoopState>,
    problem_state: Res<ActiveProblemState>,
    i18n: Res<LocalizationResource>,
    mut eq_card_q: Query<(&mut BackgroundColor, &mut BorderColor), With<EquationBannerCard>>,
    mut eq_text_q: Query<&mut Text, (With<EquationBannerText>, Without<FeedbackToastText>)>,
    mut toast_q: Query<
        (&mut Node, &mut BackgroundColor, &mut BorderColor),
        (With<FeedbackToastPill>, Without<EquationBannerCard>),
    >,
    mut toast_text_q: Query<&mut Text, (With<FeedbackToastText>, Without<EquationBannerText>)>,
) {
    let eq_str = problem_state
        .problem
        .format_equation(problem_state.solved_answer);
    if let Ok(mut eq_text) = eq_text_q.single_mut()
        && eq_text.0 != eq_str
    {
        eq_text.0 = eq_str;
    }

    let is_celebrating = game_loop.phase == GameLoopPhase::Celebrating;
    let is_wrong = problem_state.wrong_feedback_timer > 0.0;

    if let Ok((mut bg, mut border)) = eq_card_q.single_mut() {
        if is_celebrating {
            *bg = BackgroundColor(palette::SUCCESS_BG);
            *border = BorderColor::all(palette::SUCCESS_BORDER);
        } else if is_wrong {
            *bg = BackgroundColor(palette::ERROR_BG);
            *border = BorderColor::all(palette::ERROR_BORDER);
        } else {
            *bg = BackgroundColor(palette::HUD_PILL_BG);
            *border = BorderColor::all(palette::CARD_BORDER);
        }
    }

    if let Ok((mut node, mut bg, mut border)) = toast_q.single_mut()
        && let Ok(mut toast_txt) = toast_text_q.single_mut()
    {
        if is_celebrating {
            node.display = Display::Flex;
            *bg = BackgroundColor(palette::SUCCESS_BG);
            *border = BorderColor::all(palette::SUCCESS_BORDER);
            let msg = match problem_state.last_transition {
                Some(DifficultyTransition::Promoted { to, .. }) => {
                    i18n.0.t_int("feedback-level-up", "level", (to + 1) as i64)
                }
                _ => i18n.0.t("feedback-correct"),
            };
            if toast_txt.0 != msg {
                toast_txt.0 = msg;
            }
        } else if is_wrong {
            node.display = Display::Flex;
            *bg = BackgroundColor(palette::ERROR_BG);
            *border = BorderColor::all(palette::ERROR_BORDER);
            let msg = i18n.0.t("feedback-try-again");
            if toast_txt.0 != msg {
                toast_txt.0 = msg;
            }
        } else {
            node.display = Display::None;
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn toggle_web_fullscreen() {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if doc.fullscreen_element().is_some() {
            doc.exit_fullscreen();
        } else if let Some(el) = doc.document_element() {
            let _ = el.request_fullscreen();
        }
    }
}
