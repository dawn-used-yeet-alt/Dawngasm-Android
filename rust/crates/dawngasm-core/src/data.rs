use crate::model::{AppTheme, Track};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SyncBackendType {
    #[default]
    None,
    GitHubGist,
    WebDav,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncStatus {
    pub enabled: bool,
    pub backend: SyncBackendType,
    pub unlocked: bool,
    pub syncing: bool,
    pub last_sync_ms: Option<i64>,
    pub last_error: Option<String>,
    pub remote_label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdaterState {
    pub auto_check_enabled: bool,
    pub checking: bool,
    pub available_version: Option<String>,
    pub release_notes: Option<String>,
    pub download_url: Option<String>,
    pub downloading: bool,
    pub download_progress: f32,
    pub prompt_visible: bool,
}

/// Cross-platform JSON preferences & library store (Windows, Linux, macOS, iOS, Android).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPreferences {
    #[serde(default)]
    pub theme: AppTheme,
    #[serde(default)]
    pub blocked_tags: Vec<String>,
    #[serde(default)]
    pub saved: Vec<Track>,
    #[serde(default)]
    pub history: Vec<Track>,
    #[serde(default)]
    pub downloads: Vec<Track>,
    #[serde(default = "default_true")]
    pub media_session_service_enabled: bool,
    #[serde(default)]
    pub inverse_desktop_scroll: bool,
    #[serde(default = "default_true")]
    pub auto_update_check: bool,
    #[serde(default = "default_folder_label")]
    pub download_folder_label: String,
}

fn default_true() -> bool {
    true
}

fn default_folder_label() -> String {
    "App storage (Music/Dawngasm)".to_string()
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            theme: AppTheme::Pink,
            blocked_tags: Vec::new(),
            saved: Vec::new(),
            history: Vec::new(),
            downloads: Vec::new(),
            media_session_service_enabled: true,
            inverse_desktop_scroll: false,
            auto_update_check: true,
            download_folder_label: default_folder_label(),
        }
    }
}

impl AppPreferences {
    pub fn config_path() -> Option<PathBuf> {
        let dirs = ProjectDirs::from("dev", "dawngasm", "Dawngasm")?;
        Some(dirs.config_dir().join("preferences.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
