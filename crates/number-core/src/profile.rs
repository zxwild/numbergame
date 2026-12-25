use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::default_language;
use crate::difficulty::{AdaptiveConfig, DifficultyProgress, DifficultyTransition};
use crate::error::{CoreError, CoreResult};
use crate::storage::{BoxedProfileStorage, ProfileStorage};

pub const SAVE_SCHEMA_VERSION: u32 = 1;
pub const MAX_PROFILE_NAME_CHARS: usize = 32;

/// Built-in animal avatar identifiers matching SkyClock's warm storybook style.
pub const DEFAULT_AVATARS: &[&str] = &["fox", "owl", "lion", "rabbit", "cat", "panda"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StageStats {
    pub correct: u64,
    pub wrong: u64,
}

impl StageStats {
    pub fn total(self) -> u64 {
        self.correct + self.wrong
    }

    pub fn accuracy(self) -> f32 {
        let t = self.total();
        if t == 0 {
            0.0
        } else {
            self.correct as f32 / t as f32
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProfileStats {
    pub total_correct: u64,
    pub total_wrong: u64,
    pub current_streak: u32,
    pub best_streak: u32,
    pub highest_stage_reached: usize,
    pub per_stage: BTreeMap<usize, StageStats>,
}

impl ProfileStats {
    pub fn total_attempts(&self) -> u64 {
        self.total_correct + self.total_wrong
    }

    pub fn accuracy(&self) -> f32 {
        let total = self.total_attempts();
        if total == 0 {
            0.0
        } else {
            self.total_correct as f32 / total as f32
        }
    }

    pub fn record(&mut self, stage_index: usize, is_correct: bool) {
        let entry = self.per_stage.entry(stage_index).or_default();
        if is_correct {
            self.total_correct = self.total_correct.saturating_add(1);
            entry.correct = entry.correct.saturating_add(1);
            self.current_streak = self.current_streak.saturating_add(1);
            if self.current_streak > self.best_streak {
                self.best_streak = self.current_streak;
            }
        } else {
            self.total_wrong = self.total_wrong.saturating_add(1);
            entry.wrong = entry.wrong.saturating_add(1);
            self.current_streak = 0;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub avatar_id: String,
    pub preferred_language: Option<String>,
    pub preferred_scene: Option<String>,
    pub difficulty: DifficultyProgress,
    pub stats: ProfileStats,
    pub created_at: DateTime<Utc>,
    pub last_played_at: DateTime<Utc>,
}

impl Profile {
    pub fn new(name: &str, avatar_id: &str) -> CoreResult<Self> {
        let clean_name = validate_profile_name(name)?;
        let avatar = if avatar_id.trim().is_empty() {
            DEFAULT_AVATARS[0].to_string()
        } else {
            avatar_id.trim().to_string()
        };
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            name: clean_name,
            avatar_id: avatar,
            preferred_language: None,
            preferred_scene: None,
            difficulty: DifficultyProgress::default(),
            stats: ProfileStats::default(),
            created_at: now,
            last_played_at: now,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedWindowSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub schema_version: u32,
    pub active_profile_id: Option<Uuid>,
    #[serde(default = "default_language")]
    pub global_language: String,
    #[serde(default)]
    pub muted: bool,
    #[serde(default = "default_music_vol")]
    pub music_volume: f32,
    #[serde(default = "default_sfx_vol")]
    pub sfx_volume: f32,
    #[serde(default)]
    pub window_size: Option<SavedWindowSize>,
    pub profiles: Vec<Profile>,
}

fn default_music_vol() -> f32 {
    0.42
}

fn default_sfx_vol() -> f32 {
    0.88
}

impl SaveData {
    pub fn new(default_language: impl Into<String>) -> Self {
        Self {
            schema_version: SAVE_SCHEMA_VERSION,
            active_profile_id: None,
            global_language: default_language.into(),
            muted: false,
            music_volume: default_music_vol(),
            sfx_volume: default_sfx_vol(),
            window_size: None,
            profiles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProfileUpdate {
    pub name: Option<String>,
    pub avatar_id: Option<String>,
    pub preferred_language: Option<Option<String>>,
    pub preferred_scene: Option<Option<String>>,
}

/// High-level profile manager with instant-start default profile creation and automatic saving.
pub struct ProfileManager<S: ProfileStorage> {
    storage: S,
    data: SaveData,
}

impl<S: ProfileStorage + Send + Sync + 'static> ProfileManager<S> {
    pub fn into_boxed(self) -> ProfileManager<BoxedProfileStorage> {
        ProfileManager {
            storage: Box::new(self.storage),
            data: self.data,
        }
    }
}

impl<S: ProfileStorage> ProfileManager<S> {
    /// Loads existing profiles from `storage`, or initializes with a ready-to-play default profile
    /// so children can start playing immediately on first launch.
    pub fn load_or_init_with_default(
        storage: S,
        default_language: &str,
        default_profile_name: &str,
    ) -> CoreResult<Self> {
        let mut data = match storage.load()? {
            Some(loaded) => loaded,
            None => SaveData::new(default_language),
        };

        let mut changed = false;
        if data.profiles.is_empty() {
            let profile = Profile::new(default_profile_name, DEFAULT_AVATARS[0])?;
            data.active_profile_id = Some(profile.id);
            data.profiles.push(profile);
            changed = true;
        }

        let active_valid = data
            .active_profile_id
            .is_some_and(|id| data.profiles.iter().any(|p| p.id == id));
        if !active_valid {
            data.active_profile_id = data
                .profiles
                .iter()
                .max_by_key(|p| p.last_played_at)
                .map(|p| p.id);
            changed = true;
        }

        let mgr = Self { storage, data };
        if changed {
            let _ = mgr.persist();
        }
        Ok(mgr)
    }

    fn persist(&self) -> CoreResult<()> {
        self.storage.save(&self.data)
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.data.profiles
    }

    pub fn active_profile_id(&self) -> Option<Uuid> {
        self.data.active_profile_id
    }

    pub fn active_profile(&self) -> Option<&Profile> {
        let id = self.data.active_profile_id?;
        self.data.profiles.iter().find(|p| p.id == id)
    }

    pub fn active_stage(&self) -> usize {
        self.active_profile()
            .map(|p| p.difficulty.current_stage)
            .unwrap_or(0)
    }

    pub fn global_language(&self) -> &str {
        &self.data.global_language
    }

    pub fn effective_language(&self) -> &str {
        self.active_profile()
            .and_then(|p| p.preferred_language.as_deref())
            .unwrap_or(&self.data.global_language)
    }

    pub fn muted(&self) -> bool {
        self.data.muted
    }

    pub fn music_volume(&self) -> f32 {
        self.data.music_volume
    }

    pub fn sfx_volume(&self) -> f32 {
        self.data.sfx_volume
    }

    pub fn saved_window_size(&self) -> Option<SavedWindowSize> {
        self.data.window_size
    }

    pub fn set_global_language(&mut self, locale: &str) -> CoreResult<()> {
        self.data.global_language = locale.to_string();
        if let Some(id) = self.data.active_profile_id
            && let Some(profile) = self.data.profiles.iter_mut().find(|p| p.id == id)
        {
            profile.preferred_language = None;
        }
        self.persist()
    }

    pub fn set_muted(&mut self, muted: bool) -> CoreResult<()> {
        self.data.muted = muted;
        self.persist()
    }

    pub fn set_audio_volumes(&mut self, music: f32, sfx: f32) -> CoreResult<()> {
        self.data.music_volume = music.clamp(0.0, 1.0);
        self.data.sfx_volume = sfx.clamp(0.0, 1.0);
        self.persist()
    }

    pub fn set_window_size(&mut self, width: u32, height: u32) -> CoreResult<()> {
        self.data.window_size = Some(SavedWindowSize { width, height });
        self.persist()
    }

    pub fn create_profile(&mut self, name: &str, avatar_id: &str) -> CoreResult<Uuid> {
        let profile = Profile::new(name, avatar_id)?;
        let id = profile.id;
        self.data.profiles.push(profile);
        self.data.active_profile_id = Some(id);
        self.persist()?;
        Ok(id)
    }

    pub fn switch_profile(&mut self, id: Uuid) -> CoreResult<()> {
        let Some(profile) = self.data.profiles.iter_mut().find(|p| p.id == id) else {
            return Err(CoreError::ProfileNotFound(id));
        };
        profile.last_played_at = Utc::now();
        self.data.active_profile_id = Some(id);
        self.persist()
    }

    pub fn update_profile(&mut self, id: Uuid, update: ProfileUpdate) -> CoreResult<()> {
        let Some(profile) = self.data.profiles.iter_mut().find(|p| p.id == id) else {
            return Err(CoreError::ProfileNotFound(id));
        };
        if let Some(name) = update.name {
            profile.name = validate_profile_name(&name)?;
        }
        if let Some(avatar_id) = update.avatar_id
            && !avatar_id.trim().is_empty()
        {
            profile.avatar_id = avatar_id.trim().to_string();
        }
        if let Some(lang) = update.preferred_language {
            profile.preferred_language = lang;
        }
        if let Some(scene) = update.preferred_scene {
            profile.preferred_scene = scene;
        }
        profile.last_played_at = Utc::now();
        self.persist()
    }

    pub fn delete_profile(&mut self, id: Uuid) -> CoreResult<()> {
        if self.data.profiles.len() <= 1 {
            return Err(CoreError::CannotDeleteLastProfile);
        }
        let Some(idx) = self.data.profiles.iter().position(|p| p.id == id) else {
            return Err(CoreError::ProfileNotFound(id));
        };
        self.data.profiles.remove(idx);
        if self.data.active_profile_id == Some(id) {
            self.data.active_profile_id = self.data.profiles.first().map(|p| p.id);
        }
        self.persist()
    }

    pub fn set_active_stage(&mut self, stage_index: usize, stage_count: usize) -> CoreResult<()> {
        let Some(id) = self.data.active_profile_id else {
            return Ok(());
        };
        if let Some(profile) = self.data.profiles.iter_mut().find(|p| p.id == id) {
            profile.difficulty.set_stage(stage_index, stage_count);
            if profile.difficulty.current_stage > profile.stats.highest_stage_reached {
                profile.stats.highest_stage_reached = profile.difficulty.current_stage;
            }
            profile.last_played_at = Utc::now();
        }
        self.persist()
    }

    /// Records an attempt (correct or wrong) for the active profile, updating stats and
    /// adaptive difficulty progression.
    pub fn record_attempt(
        &mut self,
        is_correct: bool,
        adaptive: &AdaptiveConfig,
    ) -> CoreResult<DifficultyTransition> {
        let Some(id) = self.data.active_profile_id else {
            return Ok(DifficultyTransition::Stayed(0));
        };
        let Some(profile) = self.data.profiles.iter_mut().find(|p| p.id == id) else {
            return Err(CoreError::ProfileNotFound(id));
        };
        let stage_before = profile.difficulty.current_stage;
        profile.stats.record(stage_before, is_correct);
        let transition = profile.difficulty.record_outcome(is_correct, adaptive);
        if profile.difficulty.current_stage > profile.stats.highest_stage_reached {
            profile.stats.highest_stage_reached = profile.difficulty.current_stage;
        }
        profile.last_played_at = Utc::now();
        self.persist()?;
        Ok(transition)
    }
}

pub fn validate_profile_name(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidProfileName(
            "name cannot be empty".to_string(),
        ));
    }
    let clean: String = trimmed.chars().take(MAX_PROFILE_NAME_CHARS).collect();
    Ok(clean)
}
