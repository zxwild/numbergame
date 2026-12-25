use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use number_core::{AudioCue, DEFAULT_AVATARS, SceneId};
use number_engine::resources::{
    ActiveDifficulty, AudioCueMessage, AudioSettingsChangedMessage, GameConfigResource,
    LocalizationResource, ProfileManagerResource, RestartRoundRequest, SwitchSceneRequest,
    UiModalBlocking,
};
use number_engine::scene_plugin::{ActiveScene, SceneRegistryResource};
use uuid::Uuid;

use crate::icons::UiIcons;
use crate::style::{avatar_badge_style, palette, ui_font, ui_font_bold};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModalTab {
    #[default]
    General,
    Profiles,
    Progress,
}

#[derive(Resource, Debug, Default)]
pub struct SettingsModalState {
    pub is_open: bool,
    pub tab: ModalTab,
    pub dirty: bool,
    pub new_profile_name: String,
    pub new_profile_avatar_idx: usize,
}

impl SettingsModalState {
    pub fn open_on(&mut self, tab: ModalTab) {
        self.is_open = true;
        self.tab = tab;
        self.dirty = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.dirty = true;
    }
}

#[derive(Component)]
pub(crate) struct SettingsModalRoot;

#[derive(Component, Clone)]
enum ModalAction {
    Close,
    SelectTab(ModalTab),
    SetLanguage(String),
    SetStage(usize),
    SelectScene(String),
    ToggleMute,
    AdjustMusic(f32),
    AdjustSfx(f32),
    SwitchProfile(Uuid),
    DeleteProfile(Uuid),
    CycleNewAvatar(usize),
    PickPresetName(String),
    CreateProfile,
}

pub fn handle_modal_keyboard_and_blocking(
    keys: Res<ButtonInput<KeyCode>>,
    mut kb_events: MessageReader<KeyboardInput>,
    mut modal: ResMut<SettingsModalState>,
    mut blocking: ResMut<UiModalBlocking>,
) {
    blocking.is_open = modal.is_open;
    if !modal.is_open {
        kb_events.clear();
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        modal.close();
        kb_events.clear();
        return;
    }

    // Allow typing a new player name directly when on the Players tab.
    if modal.tab == ModalTab::Profiles {
        for ev in kb_events.read() {
            if !ev.state.is_pressed() {
                continue;
            }
            match &ev.logical_key {
                Key::Backspace => {
                    if modal.new_profile_name.pop().is_some() {
                        modal.dirty = true;
                    }
                }
                Key::Space => {
                    if modal.new_profile_name.chars().count() < 20 {
                        modal.new_profile_name.push(' ');
                        modal.dirty = true;
                    }
                }
                Key::Character(s) => {
                    for ch in s.chars() {
                        if !ch.is_control() && modal.new_profile_name.chars().count() < 20 {
                            modal.new_profile_name.push(ch);
                            modal.dirty = true;
                        }
                    }
                }
                _ => {}
            }
        }
    } else {
        kb_events.clear();
    }
}

#[allow(clippy::too_many_arguments)]
fn on_modal_action_click(
    trigger: On<PointerClick>,
    actions_q: Query<&ModalAction>,
    mut modal: ResMut<SettingsModalState>,
    mut config: ResMut<GameConfigResource>,
    mut i18n: ResMut<LocalizationResource>,
    mut difficulty: ResMut<ActiveDifficulty>,
    mut profiles: Option<ResMut<ProfileManagerResource>>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
    mut audio_cfg_writer: MessageWriter<AudioSettingsChangedMessage>,
    mut restart_writer: MessageWriter<RestartRoundRequest>,
    mut switch_scene_writer: MessageWriter<SwitchSceneRequest>,
) {
    let Ok(action) = actions_q.get(trigger.entity) else {
        return;
    };
    audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));

    match action {
        ModalAction::Close => modal.close(),
        ModalAction::SelectTab(tab) => {
            modal.tab = *tab;
            modal.dirty = true;
        }
        ModalAction::SetLanguage(code) => {
            i18n.0.set_locale_or_default(code);
            if let Some(ref mut mgr) = profiles {
                let _ = mgr.0.set_global_language(code);
            }
            modal.dirty = true;
        }
        ModalAction::SetStage(stage_idx) => {
            let stage_count = config.0.adaptive.stages.len();
            if let Some(ref mut mgr) = profiles {
                let _ = mgr.0.set_active_stage(*stage_idx, stage_count);
            }
            *difficulty = ActiveDifficulty::from_config(&config.0, *stage_idx);
            restart_writer.write(RestartRoundRequest);
            modal.dirty = true;
        }
        ModalAction::SelectScene(scene_id) => {
            switch_scene_writer.write(SwitchSceneRequest(SceneId::new(scene_id.clone())));
            modal.close();
        }
        ModalAction::ToggleMute => {
            config.0.audio.muted = !config.0.audio.muted;
            if let Some(ref mut mgr) = profiles {
                let _ = mgr.0.set_muted(config.0.audio.muted);
            }
            audio_cfg_writer.write(AudioSettingsChangedMessage);
            modal.dirty = true;
        }
        ModalAction::AdjustMusic(delta) => {
            config.0.audio.music_volume = (config.0.audio.music_volume + delta).clamp(0.0, 1.0);
            if let Some(ref mut mgr) = profiles {
                let _ = mgr
                    .0
                    .set_audio_volumes(config.0.audio.music_volume, config.0.audio.sfx_volume);
            }
            audio_cfg_writer.write(AudioSettingsChangedMessage);
            modal.dirty = true;
        }
        ModalAction::AdjustSfx(delta) => {
            config.0.audio.sfx_volume = (config.0.audio.sfx_volume + delta).clamp(0.0, 1.0);
            if let Some(ref mut mgr) = profiles {
                let _ = mgr
                    .0
                    .set_audio_volumes(config.0.audio.music_volume, config.0.audio.sfx_volume);
            }
            audio_cfg_writer.write(AudioSettingsChangedMessage);
            modal.dirty = true;
        }
        ModalAction::SwitchProfile(id) => {
            if let Some(ref mut mgr) = profiles
                && mgr.0.switch_profile(*id).is_ok()
            {
                let stage = mgr.0.active_stage();
                *difficulty = ActiveDifficulty::from_config(&config.0, stage);
                let lang = mgr.0.effective_language().to_string();
                i18n.0.set_locale_or_default(&lang);
                restart_writer.write(RestartRoundRequest);
            }
            modal.dirty = true;
        }
        ModalAction::DeleteProfile(id) => {
            if let Some(ref mut mgr) = profiles
                && mgr.0.delete_profile(*id).is_ok()
            {
                let stage = mgr.0.active_stage();
                *difficulty = ActiveDifficulty::from_config(&config.0, stage);
                restart_writer.write(RestartRoundRequest);
            }
            modal.dirty = true;
        }
        ModalAction::CycleNewAvatar(idx) => {
            modal.new_profile_avatar_idx = *idx % DEFAULT_AVATARS.len();
            modal.dirty = true;
        }
        ModalAction::PickPresetName(name) => {
            modal.new_profile_name = name.clone();
            modal.dirty = true;
        }
        ModalAction::CreateProfile => {
            let raw_name = modal.new_profile_name.trim().to_string();
            let final_name = if raw_name.is_empty() {
                let count = profiles.as_ref().map(|m| m.0.profiles().len()).unwrap_or(1);
                format!("{} {}", i18n.0.t("profile-default-name"), count + 1)
            } else {
                raw_name
            };
            let avatar = DEFAULT_AVATARS[modal.new_profile_avatar_idx % DEFAULT_AVATARS.len()];
            if let Some(ref mut mgr) = profiles
                && mgr.0.create_profile(&final_name, avatar).is_ok()
            {
                let stage = mgr.0.active_stage();
                *difficulty = ActiveDifficulty::from_config(&config.0, stage);
                modal.new_profile_name.clear();
                restart_writer.write(RestartRoundRequest);
            }
            modal.dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rebuild_settings_modal(
    mut commands: Commands,
    mut modal: ResMut<SettingsModalState>,
    config: Res<GameConfigResource>,
    i18n: Res<LocalizationResource>,
    icons: Res<UiIcons>,
    difficulty: Res<ActiveDifficulty>,
    scenes: Res<SceneRegistryResource>,
    active_scene: Res<ActiveScene>,
    profiles: Option<Res<ProfileManagerResource>>,
    existing_q: Query<Entity, With<SettingsModalRoot>>,
) {
    if !modal.dirty {
        return;
    }
    modal.dirty = false;

    for e in existing_q.iter() {
        commands.entity(e).despawn();
    }
    if !modal.is_open {
        return;
    }

    commands
        .spawn((
            Name::new("SettingsModalBackdrop"),
            SettingsModalRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::MODAL_BACKDROP),
            GlobalZIndex(500),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Name::new("SettingsModalDialog"),
                    Node {
                        width: Val::Px(640.0),
                        max_width: Val::Percent(92.0),
                        max_height: Val::Percent(86.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(26.0)),
                        ..default()
                    },
                    BackgroundColor(palette::CREAM_BG),
                    BorderColor::all(palette::CARD_BORDER),
                ))
                .with_children(|dlg| {
                    // Header row: title + Close button
                    dlg.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(i18n.0.t("settings-title")),
                            ui_font_bold(26.0),
                            TextColor(palette::INK_DARK),
                        ));
                        spawn_pill_button(
                            hdr,
                            i18n.0.t("btn-close"),
                            ModalAction::Close,
                            palette::STEP_BTN_BG,
                            palette::INK_DARK,
                        );
                    });

                    // Tabs row: General / Players / Progress
                    dlg.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|tabs| {
                        let tab_defs = [
                            (ModalTab::General, i18n.0.t("settings-tab-general")),
                            (ModalTab::Profiles, i18n.0.t("settings-tab-profiles")),
                            (ModalTab::Progress, i18n.0.t("settings-tab-progress")),
                        ];
                        for (tab_id, label) in tab_defs {
                            let active = modal.tab == tab_id;
                            spawn_pill_button(
                                tabs,
                                label,
                                ModalAction::SelectTab(tab_id),
                                if active {
                                    palette::TAB_ACTIVE_BG
                                } else {
                                    palette::TAB_INACTIVE_BG
                                },
                                if active {
                                    Color::WHITE
                                } else {
                                    palette::INK_DARK
                                },
                            );
                        }
                    });

                    // Tab content container
                    dlg.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    })
                    .with_children(|body| match modal.tab {
                        ModalTab::General => {
                            build_general_tab(body, &config.0, &i18n.0, &difficulty, &scenes, &active_scene);
                        }
                        ModalTab::Profiles => {
                            build_profiles_tab(body, &i18n.0, &icons, profiles.as_deref(), &modal);
                        }
                        ModalTab::Progress => {
                            build_progress_tab(body, &config.0, &i18n.0, profiles.as_deref());
                        }
                    });
                });
        });
}

fn build_general_tab(
    body: &mut ChildSpawnerCommands,
    config: &number_core::GameConfig,
    i18n: &number_core::LocalizationManager,
    difficulty: &ActiveDifficulty,
    scenes: &SceneRegistryResource,
    active_scene: &ActiveScene,
) {
    // 1. Language selector
    spawn_section_label(body, i18n.t("settings-language"));
    body.spawn(Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(8.0),
        row_gap: Val::Px(8.0),
        ..default()
    })
    .with_children(|row| {
        for loc in i18n.available_locales() {
            let active = loc.code == i18n.active_locale();
            spawn_pill_button(
                row,
                loc.display_name.clone(),
                ModalAction::SetLanguage(loc.code.clone()),
                if active {
                    palette::PRIMARY_BTN
                } else {
                    palette::TAB_INACTIVE_BG
                },
                if active { Color::WHITE } else { palette::INK_DARK },
            );
        }
    });

    // 2. Difficulty level selector (manual override)
    spawn_section_label(body, i18n.t("settings-level"));
    body.spawn(Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(8.0),
        row_gap: Val::Px(8.0),
        ..default()
    })
    .with_children(|row| {
        for (idx, stage) in config.adaptive.stages.iter().enumerate() {
            let active = idx == difficulty.stage_index;
            let title = format!("{}. {}", idx + 1, i18n.t(&stage.i18n_key()));
            spawn_pill_button(
                row,
                title,
                ModalAction::SetStage(idx),
                if active {
                    palette::ANSWER_BTN_BG
                } else {
                    palette::TAB_INACTIVE_BG
                },
                if active { Color::WHITE } else { palette::INK_DARK },
            );
        }
    });

    // 3. Scene selector (extensible for future scenes)
    spawn_section_label(body, i18n.t("settings-scene"));
    body.spawn(Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(8.0),
        row_gap: Val::Px(8.0),
        ..default()
    })
    .with_children(|row| {
        for scene in scenes.0.all() {
            let active = scene.id == active_scene.current;
            spawn_pill_button(
                row,
                i18n.t(&scene.id.i18n_key()),
                ModalAction::SelectScene(scene.id.as_str().to_string()),
                if active {
                    palette::PRIMARY_BTN
                } else {
                    palette::TAB_INACTIVE_BG
                },
                if active { Color::WHITE } else { palette::INK_DARK },
            );
        }
    });

    // 4. Sound & Music volume controls — neatly separated onto dedicated rows.
    spawn_section_label(body, i18n.t("settings-sound"));
    body.spawn((
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(10.0),
            padding: UiRect::all(Val::Px(12.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(16.0)),
            ..default()
        },
        BackgroundColor(palette::DRUM_BG),
        BorderColor::all(palette::CARD_BORDER),
    ))
    .with_children(|audio_card| {
        // Row 1: Master sound toggle
        audio_card
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(i18n.t("settings-sound")),
                    ui_font(16.0),
                    TextColor(palette::INK_DARK),
                ));
                let mute_lbl = if config.audio.muted {
                    i18n.t("settings-sound-off")
                } else {
                    i18n.t("settings-sound-on")
                };
                spawn_pill_button(
                    row,
                    mute_lbl,
                    ModalAction::ToggleMute,
                    if config.audio.muted {
                        palette::DANGER_BTN
                    } else {
                        palette::ANSWER_BTN_BG
                    },
                    Color::WHITE,
                );
            });

        // Row 2: Music volume
        let music_pct = (config.audio.music_volume * 100.0).round() as i32;
        audio_card
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(format!("{}: {music_pct}%", i18n.t("settings-music-volume"))),
                    ui_font(16.0),
                    TextColor(palette::INK_DARK),
                ));
                row.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|btns| {
                    spawn_pill_button(
                        btns,
                        "−".to_string(),
                        ModalAction::AdjustMusic(-0.1),
                        palette::STEP_BTN_BG,
                        palette::INK_DARK,
                    );
                    spawn_pill_button(
                        btns,
                        "+".to_string(),
                        ModalAction::AdjustMusic(0.1),
                        palette::STEP_BTN_BG,
                        palette::INK_DARK,
                    );
                });
            });

        // Row 3: Effects volume
        let sfx_pct = (config.audio.sfx_volume * 100.0).round() as i32;
        audio_card
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(format!("{}: {sfx_pct}%", i18n.t("settings-sfx-volume"))),
                    ui_font(16.0),
                    TextColor(palette::INK_DARK),
                ));
                row.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|btns| {
                    spawn_pill_button(
                        btns,
                        "−".to_string(),
                        ModalAction::AdjustSfx(-0.1),
                        palette::STEP_BTN_BG,
                        palette::INK_DARK,
                    );
                    spawn_pill_button(
                        btns,
                        "+".to_string(),
                        ModalAction::AdjustSfx(0.1),
                        palette::STEP_BTN_BG,
                        palette::INK_DARK,
                    );
                });
            });
    });
}

fn build_profiles_tab(
    body: &mut ChildSpawnerCommands,
    i18n: &number_core::LocalizationManager,
    icons: &UiIcons,
    profiles: Option<&ProfileManagerResource>,
    modal: &SettingsModalState,
) {
    if let Some(mgr) = profiles {
        let active_id = mgr.0.active_profile_id();
        let can_delete = mgr.0.profiles().len() > 1;

        for profile in mgr.0.profiles() {
            let is_active = Some(profile.id) == active_id;

            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(if is_active {
                    palette::SUCCESS_BG
                } else {
                    palette::DRUM_BG
                }),
                BorderColor::all(if is_active {
                    palette::SUCCESS_BORDER
                } else {
                    palette::CARD_BORDER
                }),
            ))
            .with_children(|row| {
                row.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        ImageNode::new(icons.avatar(&profile.avatar_id)),
                        Node {
                            width: Val::Px(34.0),
                            height: Val::Px(34.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));

                    let lvl = i18n.t_int(
                        "hud-level",
                        "level",
                        (profile.difficulty.current_stage + 1) as i64,
                    );
                    left.spawn((
                        Text::new(format!("{}  ({})", profile.name, lvl)),
                        ui_font_bold(17.0),
                        TextColor(palette::INK_DARK),
                    ));
                });

                row.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|actions| {
                    if !is_active {
                        spawn_pill_button(
                            actions,
                            i18n.t("btn-switch"),
                            ModalAction::SwitchProfile(profile.id),
                            palette::PRIMARY_BTN,
                            Color::WHITE,
                        );
                    } else {
                        actions.spawn((
                            Text::new(i18n.t("btn-active")),
                            ui_font_bold(14.0),
                            TextColor(palette::SUCCESS_BORDER),
                        ));
                    }
                    if can_delete {
                        spawn_pill_button(
                            actions,
                            i18n.t("btn-delete"),
                            ModalAction::DeleteProfile(profile.id),
                            palette::DANGER_BTN,
                            Color::WHITE,
                        );
                    }
                });
            });
        }
    }

    // Create new profile panel (type name on keyboard OR pick quick preset chips + avatar).
    spawn_section_label(body, i18n.t("btn-create-profile"));
    body.spawn((
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(10.0),
            padding: UiRect::all(Val::Px(12.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(16.0)),
            ..default()
        },
        BackgroundColor(palette::DRUM_BG),
        BorderColor::all(palette::CARD_BORDER),
    ))
    .with_children(|form| {
        let display_name = if modal.new_profile_name.is_empty() {
            format!("{}…", i18n.t("profile-name-label"))
        } else {
            format!("{}|", modal.new_profile_name)
        };
        form.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(palette::CARD_BORDER),
        ))
        .with_children(|input| {
            input.spawn((
                Text::new(display_name),
                ui_font(17.0),
                TextColor(if modal.new_profile_name.is_empty() {
                    palette::INK_MUTED
                } else {
                    palette::INK_DARK
                }),
            ));
        });

        // Avatar selection chips
        form.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            for (idx, av) in DEFAULT_AVATARS.iter().enumerate() {
                let selected = idx == modal.new_profile_avatar_idx % DEFAULT_AVATARS.len();
                let (col, _) = avatar_badge_style(av);
                spawn_pill_button(
                    row,
                    i18n.t(&format!("avatar-{av}")),
                    ModalAction::CycleNewAvatar(idx),
                    if selected { col } else { palette::TAB_INACTIVE_BG },
                    if selected {
                        Color::WHITE
                    } else {
                        palette::INK_DARK
                    },
                );
            }
        });

        // Quick preset names (helpful on touch screens) + Create button
        form.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            let presets: &[&str] = if i18n.active_locale() == "ru" {
                &["Маша", "Миша", "Аня", "Лёва"]
            } else {
                &["Mia", "Leo", "Eva", "Max"]
            };
            for preset in presets {
                spawn_pill_button(
                    row,
                    (*preset).to_string(),
                    ModalAction::PickPresetName((*preset).to_string()),
                    palette::STEP_BTN_BG,
                    palette::INK_DARK,
                );
            }
            spawn_pill_button(
                row,
                format!("+ {}", i18n.t("btn-create-profile")),
                ModalAction::CreateProfile,
                palette::ANSWER_BTN_BG,
                Color::WHITE,
            );
        });
    });
}

fn build_progress_tab(
    body: &mut ChildSpawnerCommands,
    config: &number_core::GameConfig,
    i18n: &number_core::LocalizationManager,
    profiles: Option<&ProfileManagerResource>,
) {
    let Some(active) = profiles.and_then(|m| m.0.active_profile()) else {
        return;
    };
    let st = &active.stats;
    let accuracy_pct = (st.accuracy() * 100.0).round() as i64;

    let lines = [
        i18n.t_int("profile-stats-solved", "count", st.total_correct as i64),
        i18n.t_int("profile-stats-errors", "count", st.total_wrong as i64),
        i18n.t_int("profile-stats-accuracy", "percent", accuracy_pct),
        i18n.t_int("profile-stats-streak", "count", st.best_streak as i64),
        i18n.t_int(
            "profile-stats-max-level",
            "level",
            (st.highest_stage_reached + 1) as i64,
        ),
    ];

    body.spawn((
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(14.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(16.0)),
            ..default()
        },
        BackgroundColor(palette::DRUM_BG),
        BorderColor::all(palette::CARD_BORDER),
    ))
    .with_children(|card| {
        for line in lines {
            card.spawn((Text::new(line), ui_font_bold(17.0), TextColor(palette::INK_DARK)));
        }
    });

    // Per-stage breakdown
    for (idx, stage) in config.adaptive.stages.iter().enumerate() {
        let s = st.per_stage.get(&idx).copied().unwrap_or_default();
        let pct = (s.accuracy() * 100.0).round() as i32;
        let row_text = format!(
            "{}. {}  —  +{} / −{} ({pct}%)",
            idx + 1,
            i18n.t(&stage.i18n_key()),
            s.correct,
            s.wrong
        );
        body.spawn((
            Text::new(row_text),
            ui_font(15.0),
            TextColor(palette::INK_MUTED),
        ));
    }
}

fn spawn_section_label(parent: &mut ChildSpawnerCommands, title: String) {
    parent.spawn((
        Text::new(title),
        ui_font_bold(16.0),
        TextColor(palette::INK_MUTED),
    ));
}

fn spawn_pill_button(
    parent: &mut ChildSpawnerCommands,
    label: String,
    action: ModalAction,
    bg: Color,
    fg: Color,
) {
    parent
        .spawn((
            action,
            Node {
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(palette::CARD_BORDER),
        ))
        .observe(on_modal_action_click)
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                ui_font_bold(15.0),
                TextColor(fg),
                Pickable::IGNORE,
            ));
        });
}
