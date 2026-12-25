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

use crate::icons::UiIcons;
use crate::modals::{ModalTab, SettingsModalState};
use crate::style::{palette, ui_font_bold};

#[derive(Component)]
pub struct HudProfileButton;

#[derive(Component)]
pub(crate) struct HudProfileAvatar;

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
pub(crate) struct HudMuteIcon;

#[derive(Component)]
pub struct HudSettingsButton;

#[derive(Component)]
pub struct HudFullscreenButton;

#[derive(Component)]
pub(crate) struct HudFullscreenIcon;

/// Tracks desktop window maximized state across fullscreen transitions so exiting fullscreen
/// restores maximization when the window was maximized beforehand (including async OS transitions
/// such as macOS native fullscreen Spaces).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Debug, Default)]
pub struct DesktopFullscreenState {
    last_windowed_maximized: bool,
    restore_maximized_on_exit: bool,
    enter_requested: bool,
    was_fullscreen: bool,
    primed_in_fullscreen: bool,
    restore_watch_secs: f32,
    restore_retry_cooldown_secs: f32,
    restore_issued_after_exit: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl DesktopFullscreenState {
    /// Covers async fullscreen exit animations (e.g. macOS Spaces where winit clears
    /// `fullscreen()` immediately on `set_fullscreen(None)` and only finishes restoring
    /// `windowDidExitFullScreen:` ~0.7–1.0s later).
    const POST_EXIT_WATCH_SECS: f32 = 1.5;
    const RESTORE_RETRY_INTERVAL_SECS: f32 = 0.12;

    pub fn note_enter_requested(&mut self, live_maximized: bool) {
        self.restore_maximized_on_exit = live_maximized || self.last_windowed_maximized;
        self.enter_requested = true;
        self.primed_in_fullscreen = false;
        self.restore_watch_secs = 0.0;
        self.restore_retry_cooldown_secs = 0.0;
        self.restore_issued_after_exit = false;
    }

    pub fn note_exit_requested(&mut self) {
        if self.enter_requested && !self.was_fullscreen {
            self.enter_requested = false;
            self.primed_in_fullscreen = false;
            if self.restore_maximized_on_exit {
                self.restore_maximized_on_exit = false;
                self.restore_watch_secs = Self::POST_EXIT_WATCH_SECS;
                self.restore_retry_cooldown_secs = 0.0;
                self.restore_issued_after_exit = false;
            }
        }
    }

    /// Advances the state machine for one frame. Returns `true` when the caller should issue
    /// `window.set_maximized(true)` to prime or restore the pre-fullscreen maximized state.
    pub fn step(
        &mut self,
        live_fullscreen: bool,
        live_maximized: bool,
        window_mode_is_windowed: bool,
        prime_in_fullscreen: bool,
        dt: f32,
    ) -> bool {
        if live_fullscreen {
            if !self.was_fullscreen && !self.enter_requested {
                // Fullscreen entered via OS shortcut / traffic-light button.
                self.restore_maximized_on_exit = self.last_windowed_maximized;
                self.primed_in_fullscreen = false;
            }
            self.enter_requested = false;
            self.was_fullscreen = true;
            self.restore_watch_secs = 0.0;
            self.restore_retry_cooldown_secs = 0.0;
            self.restore_issued_after_exit = false;
            if prime_in_fullscreen
                && self.restore_maximized_on_exit
                && !self.primed_in_fullscreen
                && !live_maximized
            {
                self.primed_in_fullscreen = true;
                return true;
            }
            return false;
        }

        if self.was_fullscreen {
            self.was_fullscreen = false;
            self.primed_in_fullscreen = false;
            if self.restore_maximized_on_exit {
                self.restore_maximized_on_exit = false;
                self.restore_watch_secs = Self::POST_EXIT_WATCH_SECS;
                self.restore_retry_cooldown_secs = 0.0;
                self.restore_issued_after_exit = false;
            }
        }

        if self.restore_watch_secs > 0.0 {
            let dt = dt.max(0.0);
            self.restore_watch_secs = (self.restore_watch_secs - dt).max(0.0);
            if live_maximized {
                self.last_windowed_maximized = true;
                if self.restore_issued_after_exit || !prime_in_fullscreen {
                    self.restore_watch_secs = 0.0;
                    self.restore_retry_cooldown_secs = 0.0;
                }
                return false;
            }
            self.restore_retry_cooldown_secs = (self.restore_retry_cooldown_secs - dt).max(0.0);
            if self.restore_retry_cooldown_secs <= 0.0 {
                self.restore_retry_cooldown_secs = Self::RESTORE_RETRY_INTERVAL_SECS;
                self.restore_issued_after_exit = true;
                return true;
            }
            return false;
        }

        if window_mode_is_windowed && !self.enter_requested {
            self.last_windowed_maximized = live_maximized;
        }

        false
    }
}

pub fn spawn_floating_hud(mut commands: Commands, icons: Res<UiIcons>) {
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
            // 1. Top-left: Compact profile pill (procedural animal avatar + name + level badge).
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
                    HudProfileAvatar,
                    ImageNode::new(icons.avatar("fox")),
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(34.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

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

            // 2. Top-center: Live equation banner ("3 + 2 = ?") + contextual feedback toast below.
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

            // 3. Top-right: Crisp procedural icon controls (Sound mute, Settings, Fullscreen).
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
                            HudMuteIcon,
                            ImageNode::new(icons.sound_on.clone()),
                            Node {
                                width: Val::Px(26.0),
                                height: Val::Px(26.0),
                                ..default()
                            },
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
                            ImageNode::new(icons.gear.clone()),
                            Node {
                                width: Val::Px(26.0),
                                height: Val::Px(26.0),
                                ..default()
                            },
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
                            HudFullscreenIcon,
                            ImageNode::new(icons.fullscreen_enter.clone()),
                            Node {
                                width: Val::Px(24.0),
                                height: Val::Px(24.0),
                                ..default()
                            },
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

#[cfg(not(target_arch = "wasm32"))]
fn query_winit_fullscreen_and_maximized(entity: Entity) -> Option<(bool, bool)> {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        windows
            .get_window(entity)
            .map(|w| (w.fullscreen().is_some(), w.is_maximized()))
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn on_click_fullscreen(
    _trigger: On<PointerClick>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut fs_state: ResMut<DesktopFullscreenState>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };

    let (live_fullscreen, live_maximized) = query_winit_fullscreen_and_maximized(entity)
        .unwrap_or((!matches!(window.mode, WindowMode::Windowed), false));
    let currently_fullscreen = live_fullscreen || !matches!(window.mode, WindowMode::Windowed);

    if currently_fullscreen {
        fs_state.note_exit_requested();
        if matches!(window.mode, WindowMode::Windowed) && live_fullscreen {
            bevy::winit::WINIT_WINDOWS.with_borrow(|ww| {
                if let Some(w) = ww.get_window(entity) {
                    w.set_fullscreen(None);
                }
            });
        } else {
            window.mode = WindowMode::Windowed;
        }
    } else {
        fs_state.note_enter_requested(live_maximized);
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    }
}

#[cfg(target_arch = "wasm32")]
fn on_click_fullscreen(
    _trigger: On<PointerClick>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
    toggle_web_fullscreen();
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sync_fullscreen_hud(
    time: Res<Time>,
    icons: Res<UiIcons>,
    mut fs_state: ResMut<DesktopFullscreenState>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut icon_q: Query<&mut ImageNode, With<HudFullscreenIcon>>,
) {
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };

    let mode_is_windowed = matches!(window.mode, WindowMode::Windowed);
    let (live_fullscreen, live_maximized) =
        query_winit_fullscreen_and_maximized(entity).unwrap_or((!mode_is_windowed, false));

    if fs_state.was_fullscreen && !live_fullscreen && !mode_is_windowed {
        window.mode = WindowMode::Windowed;
    }

    let should_maximize = fs_state.step(
        live_fullscreen,
        live_maximized,
        matches!(window.mode, WindowMode::Windowed),
        cfg!(target_os = "macos"),
        time.delta_secs(),
    );
    if should_maximize {
        window.set_maximized(true);
    }

    if let Ok(mut img) = icon_q.single_mut() {
        let is_fullscreen = live_fullscreen || !matches!(window.mode, WindowMode::Windowed);
        let target = if is_fullscreen {
            &icons.fullscreen_exit
        } else {
            &icons.fullscreen_enter
        };
        if img.image != *target {
            img.image = target.clone();
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn sync_fullscreen_hud(
    icons: Res<UiIcons>,
    mut icon_q: Query<&mut ImageNode, With<HudFullscreenIcon>>,
) {
    if let Ok(mut img) = icon_q.single_mut() {
        let is_fs = web_sys::window()
            .and_then(|w| w.document())
            .is_some_and(|d| d.fullscreen_element().is_some());
        let target = if is_fs {
            &icons.fullscreen_exit
        } else {
            &icons.fullscreen_enter
        };
        if img.image != *target {
            img.image = target.clone();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_hud_hover_and_profile(
    config: Res<GameConfigResource>,
    difficulty: Res<ActiveDifficulty>,
    i18n: Res<LocalizationResource>,
    icons: Res<UiIcons>,
    profiles: Option<Res<ProfileManagerResource>>,
    mut hud_btns_q: Query<
        (&Hovered, &mut BackgroundColor),
        Or<(
            With<HudProfileButton>,
            With<HudMuteButton>,
            With<HudSettingsButton>,
            With<HudFullscreenButton>,
        )>,
    >,
    mut avatar_img_q: Query<&mut ImageNode, (With<HudProfileAvatar>, Without<HudMuteIcon>)>,
    mut mute_img_q: Query<&mut ImageNode, (With<HudMuteIcon>, Without<HudProfileAvatar>)>,
    mut name_q: Query<&mut Text, (With<HudProfileNameText>, Without<HudLevelBadgeText>)>,
    mut level_q: Query<&mut Text, (With<HudLevelBadgeText>, Without<HudProfileNameText>)>,
) {
    for (hovered, mut bg) in hud_btns_q.iter_mut() {
        *bg = BackgroundColor(if hovered.get() {
            palette::HUD_PILL_HOVER
        } else {
            palette::HUD_PILL_BG
        });
    }

    if let Ok(mut mute_img) = mute_img_q.single_mut() {
        let target = if config.0.audio.muted {
            &icons.sound_off
        } else {
            &icons.sound_on
        };
        if mute_img.image != *target {
            mute_img.image = target.clone();
        }
    }

    if let Some(ref mgr) = profiles
        && let Some(active) = mgr.0.active_profile()
    {
        if let Ok(mut av_img) = avatar_img_q.single_mut() {
            let target = icons.avatar(&active.avatar_id);
            if av_img.image != target {
                av_img.image = target;
            }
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
