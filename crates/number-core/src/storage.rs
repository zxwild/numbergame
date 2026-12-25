use std::sync::Mutex;

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

use crate::error::{CoreError, CoreResult};
use crate::profile::SaveData;

/// Abstract persistence backend for child profiles & preferences.
pub trait ProfileStorage: Send + Sync {
    fn load(&self) -> CoreResult<Option<SaveData>>;
    fn save(&self, data: &SaveData) -> CoreResult<()>;
}

/// Type-erased storage wrapper used across native & WebAssembly builds.
pub type BoxedProfileStorage = Box<dyn ProfileStorage>;

impl ProfileStorage for BoxedProfileStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        (**self).load()
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        (**self).save(data)
    }
}

/// Thread-safe in-memory storage used for tests and web fallback when `localStorage` is disabled.
#[derive(Debug, Default)]
pub struct InMemoryStorage {
    inner: Mutex<Option<SaveData>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ProfileStorage for InMemoryStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        let guard = self
            .inner
            .lock()
            .map_err(|e| CoreError::Storage(format!("in-memory lock poisoned: {e}")))?;
        Ok(guard.clone())
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|e| CoreError::Storage(format!("in-memory lock poisoned: {e}")))?;
        *guard = Some(data.clone());
        Ok(())
    }
}

/// Atomic JSON file persistence on desktop platforms.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct JsonFileProfileStorage {
    path: PathBuf,
}

#[cfg(not(target_arch = "wasm32"))]
impl JsonFileProfileStorage {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn default_app_path() -> Option<PathBuf> {
        let dirs = directories::ProjectDirs::from("io", "numbergame", "NumberGame")?;
        Some(dirs.data_local_dir().join("profiles.json"))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ProfileStorage for JsonFileProfileStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        if !self.path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&self.path).map_err(|source| CoreError::IoRead {
            path: self.path.clone(),
            source,
        })?;
        let data: SaveData = serde_json::from_str(&raw)?;
        Ok(Some(data))
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::IoWrite {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let json = serde_json::to_string_pretty(data)?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|source| CoreError::IoWrite {
            path: tmp.clone(),
            source,
        })?;
        fs::rename(&tmp, &self.path).map_err(|source| CoreError::IoWrite {
            path: self.path.clone(),
            source,
        })?;
        Ok(())
    }
}

/// Browser `window.localStorage` persistence backend for WebAssembly builds.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone)]
pub struct LocalStorageProfileStorage {
    key: String,
}

#[cfg(target_arch = "wasm32")]
impl LocalStorageProfileStorage {
    pub const DEFAULT_KEY: &'static str = "numbergame_profiles_v1";

    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    fn storage(&self) -> CoreResult<web_sys::Storage> {
        let window =
            web_sys::window().ok_or_else(|| CoreError::Storage("no browser window".into()))?;
        window
            .local_storage()
            .map_err(|e| CoreError::Storage(format!("localStorage access failed: {e:?}")))?
            .ok_or_else(|| CoreError::Storage("localStorage unavailable".into()))
    }
}

#[cfg(target_arch = "wasm32")]
impl Default for LocalStorageProfileStorage {
    fn default() -> Self {
        Self::new(Self::DEFAULT_KEY)
    }
}

#[cfg(target_arch = "wasm32")]
impl ProfileStorage for LocalStorageProfileStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        let storage = self.storage()?;
        let Some(raw) = storage
            .get_item(&self.key)
            .map_err(|e| CoreError::Storage(format!("localStorage.getItem failed: {e:?}")))?
        else {
            return Ok(None);
        };
        let data: SaveData = serde_json::from_str(&raw)?;
        Ok(Some(data))
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        let storage = self.storage()?;
        let json = serde_json::to_string(data)?;
        storage
            .set_item(&self.key, &json)
            .map_err(|e| CoreError::Storage(format!("localStorage.setItem failed: {e:?}")))?;
        Ok(())
    }
}
