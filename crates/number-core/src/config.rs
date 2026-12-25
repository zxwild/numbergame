#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::difficulty::AdaptiveConfig;
use crate::error::{CoreError, CoreResult};
use crate::layout::LayoutConfig;

pub const DEFAULT_LANGUAGE: &str = "en";

pub fn default_language() -> String {
    DEFAULT_LANGUAGE.to_string()
}

/// Timings governing curtain transitions, auto-collection animation, and feedback durations.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GameLoopConfig {
    pub curtain_close_secs: f32,
    pub curtain_hold_secs: f32,
    pub curtain_open_secs: f32,
    pub auto_transfer_stagger_secs: f32,
    pub auto_transfer_flight_secs: f32,
    pub celebration_secs: f32,
    pub wrong_feedback_secs: f32,
}

impl Default for GameLoopConfig {
    fn default() -> Self {
        Self {
            curtain_close_secs: 0.55,
            curtain_hold_secs: 0.16,
            curtain_open_secs: 0.65,
            auto_transfer_stagger_secs: 0.10,
            auto_transfer_flight_secs: 0.42,
            celebration_secs: 1.75,
            wrong_feedback_secs: 0.85,
        }
    }
}

/// Audio mix volumes and mute state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioConfig {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    #[serde(default)]
    pub muted: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            music_volume: 0.42,
            sfx_volume: 0.88,
            muted: false,
        }
    }
}

/// Top-level runtime configuration parsed from `config/default_config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameConfig {
    #[serde(default = "default_language")]
    pub default_language: String,
    #[serde(default)]
    pub layout: LayoutConfig,
    #[serde(default)]
    pub game_loop: GameLoopConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    #[serde(default)]
    pub adaptive: AdaptiveConfig,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            default_language: default_language(),
            layout: LayoutConfig::default(),
            game_loop: GameLoopConfig::default(),
            audio: AudioConfig::default(),
            adaptive: AdaptiveConfig::default(),
        }
    }
}

impl GameConfig {
    pub fn from_toml_str(src: &str) -> CoreResult<Self> {
        let cfg: Self = toml::from_str(src)?;
        cfg.validate()?;
        Ok(cfg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_path(path: impl AsRef<Path>) -> CoreResult<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|source| CoreError::IoRead {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&content)
    }

    pub fn validate(&self) -> CoreResult<()> {
        if self.default_language.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "default_language must not be empty".to_string(),
            ));
        }
        if self.layout.min_window_width < 320.0 || self.layout.min_window_height < 240.0 {
            return Err(CoreError::InvalidConfig(
                "minimum window dimensions are too small".to_string(),
            ));
        }
        if self.game_loop.curtain_close_secs <= 0.0 || self.game_loop.curtain_open_secs <= 0.0 {
            return Err(CoreError::InvalidConfig(
                "curtain durations must be positive".to_string(),
            ));
        }
        self.adaptive.validate()?;
        Ok(())
    }
}
