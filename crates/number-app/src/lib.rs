pub mod platform;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use number_audio::NumberAudioPlugin;
use number_core::{
    BoxedProfileStorage, DEFAULT_LANGUAGE, GameConfig, LocalizationManager, ProfileManager, SceneId,
};
use number_engine::NumberEnginePlugin;
use number_engine::resources::{GameConfigResource, LocalizationResource, ProfileManagerResource};
use number_scenes::{ALL_SCENE_IDS, KitchenTableScenePlugin};
use number_ui::NumberUiPlugin;

pub const EMBEDDED_DEFAULT_CONFIG_TOML: &str = include_str!("../../../config/default_config.toml");

pub fn load_embedded_config() -> GameConfig {
    GameConfig::from_toml_str(EMBEDDED_DEFAULT_CONFIG_TOML).unwrap_or_default()
}

pub fn load_embedded_localization() -> LocalizationManager {
    LocalizationManager::from_entries(
        &[
            (DEFAULT_LANGUAGE, include_str!("../../../locales/en.ftl")),
            ("ru", include_str!("../../../locales/ru.ftl")),
        ],
        DEFAULT_LANGUAGE,
    )
    .expect("embedded locales must parse")
}

pub fn match_supported_locale(raw_tag: &str) -> &'static str {
    let lower = raw_tag.trim().to_ascii_lowercase();
    if lower.starts_with("ru") {
        "ru"
    } else {
        DEFAULT_LANGUAGE
    }
}

pub struct PlatformBootstrap {
    pub config: GameConfig,
    pub localization: LocalizationManager,
    pub profile_manager: Option<ProfileManager<BoxedProfileStorage>>,
    pub initial_stage: usize,
    pub initial_scene: String,
    pub primary_window: Window,
    pub disable_asset_meta_check: bool,
}

pub fn apply_saved_preferences(
    config: &mut GameConfig,
    localization: &mut LocalizationManager,
    profile_mgr: Option<&ProfileManager<BoxedProfileStorage>>,
) {
    let language = profile_mgr.map_or(
        config.default_language.as_str(),
        ProfileManager::effective_language,
    );
    localization.set_locale_or_default(language);

    if let Some(mgr) = profile_mgr {
        config.audio.muted = mgr.muted();
        config.audio.music_volume = mgr.music_volume();
        config.audio.sfx_volume = mgr.sfx_volume();
    }
}

pub fn build_app(bootstrap: PlatformBootstrap) -> App {
    let mut app = App::new();

    let mut plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(bootstrap.primary_window),
        ..default()
    });
    if bootstrap.disable_asset_meta_check {
        plugins = plugins.set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        });
    }

    let initial_scene = if ALL_SCENE_IDS.contains(&bootstrap.initial_scene.as_str()) {
        SceneId::new(bootstrap.initial_scene)
    } else {
        SceneId::new(SceneId::KITCHEN_TABLE)
    };

    app.add_plugins(plugins)
        .insert_resource(GameConfigResource(bootstrap.config))
        .insert_resource(LocalizationResource(bootstrap.localization));

    if let Some(mgr) = bootstrap.profile_manager {
        app.insert_resource(ProfileManagerResource(mgr));
    }

    app.add_plugins((
        NumberEnginePlugin {
            initial_scene,
            initial_stage: bootstrap.initial_stage,
            spawn_cameras: true,
        },
        NumberAudioPlugin::default(),
        KitchenTableScenePlugin,
        NumberUiPlugin,
    ));

    app
}
