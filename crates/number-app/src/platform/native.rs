use std::path::Path;

use number_core::{
    BoxedProfileStorage, GameConfig, InMemoryStorage, JsonFileProfileStorage, ProfileManager,
    SceneId,
};
use number_engine::viewport::primary_window_config_with_saved_size;

use crate::{
    PlatformBootstrap, apply_saved_preferences, build_app, load_embedded_config,
    load_embedded_localization,
};

pub fn run() {
    let mut config = load_native_config();
    let mut localization = load_embedded_localization();
    let default_player_name = localization.t("profile-default-name");

    let profile_manager = load_native_profiles(&config.default_language, &default_player_name);
    apply_saved_preferences(&mut config, &mut localization, profile_manager.as_ref());

    let initial_stage = profile_manager
        .as_ref()
        .map(ProfileManager::active_stage)
        .unwrap_or(0);
    let saved_size = profile_manager
        .as_ref()
        .and_then(ProfileManager::saved_window_size);
    let title = localization.t("app-title");
    let primary_window =
        primary_window_config_with_saved_size(title, &config.layout, saved_size);

    let mut app = build_app(PlatformBootstrap {
        config,
        localization,
        profile_manager,
        initial_stage,
        initial_scene: SceneId::KITCHEN_TABLE.to_string(),
        primary_window,
        disable_asset_meta_check: false,
    });
    app.run();
}

fn load_native_config() -> GameConfig {
    for candidate in ["game_config.toml", "config/default_config.toml"] {
        let path = Path::new(candidate);
        if path.exists()
            && let Ok(cfg) = GameConfig::load_from_path(path)
        {
            return cfg;
        }
    }
    load_embedded_config()
}

fn load_native_profiles(
    default_language: &str,
    default_player_name: &str,
) -> Option<ProfileManager<BoxedProfileStorage>> {
    if let Some(path) = JsonFileProfileStorage::default_app_path()
        && let Ok(mgr) = ProfileManager::load_or_init_with_default(
            JsonFileProfileStorage::new(path),
            default_language,
            default_player_name,
        )
    {
        return Some(mgr.into_boxed());
    }
    ProfileManager::load_or_init_with_default(
        InMemoryStorage::new(),
        default_language,
        default_player_name,
    )
    .ok()
    .map(ProfileManager::into_boxed)
}
