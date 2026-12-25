use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("failed to parse TOML configuration: {0}")]
    TomlParse(#[from] toml::de::Error),

    #[error("failed to read {path}: {source}")]
    IoRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to write {path}: {source}")]
    IoWrite {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to serialize or deserialize save data: {0}")]
    Json(#[from] serde_json::Error),

    #[error("invalid profile name: {0}")]
    InvalidProfileName(String),

    #[error("profile not found: {0}")]
    ProfileNotFound(Uuid),

    #[error("cannot delete the last remaining profile")]
    CannotDeleteLastProfile,

    #[error("invalid language identifier: {0}")]
    InvalidLanguageId(String),

    #[error("localization parse error for '{locale}': {details}")]
    LocalizationParse { locale: String, details: String },

    #[error("default locale '{0}' not found")]
    LocaleNotFound(String),

    #[error("storage error: {0}")]
    Storage(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
