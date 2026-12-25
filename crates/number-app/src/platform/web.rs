use bevy::prelude::*;
use js_sys::{Function, Reflect};
use number_core::{
    BoxedProfileStorage, InMemoryStorage, LocalStorageProfileStorage, ProfileManager, SceneId,
};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use crate::{
    PlatformBootstrap, apply_saved_preferences, build_app, load_embedded_config,
    load_embedded_localization, match_supported_locale,
};

pub fn run() {
    console_error_panic_hook::set_once();

    if register_deferred_web_start() {
        return;
    }
    launch_web_app();
}

fn register_deferred_web_start() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Ok(bridge) = Reflect::get(&window, &JsValue::from_str("__numbergameWeb")) else {
        return false;
    };
    if bridge.is_undefined() || bridge.is_null() {
        return false;
    }
    let Ok(register_val) = Reflect::get(&bridge, &JsValue::from_str("registerAppStarter")) else {
        return false;
    };
    let Ok(register_fn) = register_val.dyn_into::<Function>() else {
        return false;
    };

    let starter = Closure::once_into_js(launch_web_app);
    register_fn.call1(&bridge, &starter).is_ok()
}

fn detect_browser_language() -> &'static str {
    let raw = web_sys::window()
        .and_then(|w| w.navigator().language())
        .unwrap_or_else(|| "en".to_string());
    match_supported_locale(&raw)
}

fn launch_web_app() {
    let mut config = load_embedded_config();
    let mut localization = load_embedded_localization();
    let browser_lang = detect_browser_language();
    localization.set_locale_or_default(browser_lang);
    let default_player_name = localization.t("profile-default-name");

    let profile_manager: Option<ProfileManager<BoxedProfileStorage>> =
        ProfileManager::load_or_init_with_default(
            LocalStorageProfileStorage::default(),
            browser_lang,
            &default_player_name,
        )
        .map(ProfileManager::into_boxed)
        .ok()
        .or_else(|| {
            ProfileManager::load_or_init_with_default(
                InMemoryStorage::new(),
                browser_lang,
                &default_player_name,
            )
            .map(ProfileManager::into_boxed)
            .ok()
        });

    apply_saved_preferences(&mut config, &mut localization, profile_manager.as_ref());

    let title = localization.t("app-title");
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        doc.set_title(&title);
    }

    let initial_stage = profile_manager
        .as_ref()
        .map(ProfileManager::active_stage)
        .unwrap_or(0);

    let primary_window = Window {
        title,
        canvas: Some("#numbergame-canvas".to_string()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        ..default()
    };

    let mut app = build_app(PlatformBootstrap {
        config,
        localization,
        profile_manager,
        initial_stage,
        initial_scene: SceneId::KITCHEN_TABLE.to_string(),
        primary_window,
        disable_asset_meta_check: true,
    });
    app.run();
}
