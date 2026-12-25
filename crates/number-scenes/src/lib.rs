pub mod kitchen_table;

pub use kitchen_table::KitchenTableScenePlugin;

/// Ordered list of all built-in scene identifiers (extensible as new scenes are added).
pub const ALL_SCENE_IDS: &[&str] = &[number_core::SceneId::KITCHEN_TABLE];
