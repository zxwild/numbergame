pub mod arithmetic;
pub mod config;
pub mod difficulty;
pub mod error;
pub mod i18n;
pub mod layout;
pub mod profile;
pub mod scene;
pub mod storage;

pub use arithmetic::{
    ArithmeticProblem, GroupId, GroupRole, ItemGroupSpec, MathMode, generate_problem,
    valid_pairs_for_stage,
};
pub use config::{AudioConfig, DEFAULT_LANGUAGE, GameConfig, GameLoopConfig, default_language};
pub use difficulty::{
    AdaptiveConfig, AdaptiveThresholds, DifficultyProgress, DifficultyStage, DifficultyTransition,
};
pub use error::{CoreError, CoreResult};
pub use i18n::{AvailableLocale, LocalizationManager};
pub use layout::{FrameLayout, LayoutConfig};
pub use profile::{
    DEFAULT_AVATARS, MAX_PROFILE_NAME_CHARS, Profile, ProfileManager, ProfileStats, ProfileUpdate,
    SAVE_SCHEMA_VERSION, SaveData, SavedWindowSize, StageStats, validate_profile_name,
};
pub use scene::{AudioCue, GameLoopPhase, SceneId, SceneMeta, SceneRegistry};
#[cfg(not(target_arch = "wasm32"))]
pub use storage::JsonFileProfileStorage;
#[cfg(target_arch = "wasm32")]
pub use storage::LocalStorageProfileStorage;
pub use storage::{BoxedProfileStorage, InMemoryStorage, ProfileStorage};
