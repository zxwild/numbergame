use bevy::prelude::*;
use bevy::text::Font;

/// Embedded Nunito variable font (OFL, full Cyrillic + Latin, weights 200..900).
pub const EMBEDDED_NUNITO_TTF: &[u8] = include_bytes!("../assets/fonts/Nunito-Variable.ttf");

#[derive(Resource, Default)]
pub struct LoadedUiFonts {
    handles: Vec<Handle<Font>>,
}

pub fn register_embedded_ui_fonts(
    mut loaded: ResMut<LoadedUiFonts>,
    fonts: Option<ResMut<Assets<Font>>>,
) {
    let Some(mut fonts) = fonts else {
        return;
    };
    if !loaded.handles.is_empty() {
        return;
    }
    let handle = fonts.add(Font::from_bytes(EMBEDDED_NUNITO_TTF.to_vec()));
    loaded.handles.push(handle);
}
