//! GitHub Releases update checker matching `AppUpdater.kt`.

use serde::Deserialize;
use std::time::Duration;
use thiserror::Error;

pub const DEFAULT_RELEASE_API: &str =
    "https://api.github.com/repos/dawn-used-yeet-alt/Dawngasm-Android/releases/latest";

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("Network error: {0}")]
    Network(String),
    #[error("Parse error: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Deserialize)]
struct ReleaseDto {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<AssetDto>,
}

#[derive(Debug, Clone, Deserialize)]
struct AssetDto {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub title: String,
    pub release_notes: String,
    pub release_url: String,
    pub download_url: Option<String>,
}

pub fn normalize_version(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(['v', 'V'])
        .split('-')
        .next()
        .unwrap_or("")
        .to_string()
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        normalize_version(s)
            .split('.')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect()
    };
    let cur = parse(current);
    let cand = parse(candidate);
    for i in 0..cur.len().max(cand.len()) {
        let a = *cur.get(i).unwrap_or(&0);
        let b = *cand.get(i).unwrap_or(&0);
        if b > a {
            return true;
        }
        if b < a {
            return false;
        }
    }
    false
}

pub fn check_latest_release(current_version: &str) -> Result<Option<UpdateInfo>, UpdateError> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(15))
        .user_agent("Dawngasm-Rust/2.4.0")
        .build();
    let text = agent
        .get(DEFAULT_RELEASE_API)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| UpdateError::Network(e.to_string()))?
        .into_string()
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    let dto: ReleaseDto = serde_json::from_str(&text).map_err(|e| UpdateError::Parse(e.to_string()))?;
    if dto.draft || dto.prerelease {
        return Ok(None);
    }
    let version = normalize_version(&dto.tag_name);
    if !is_newer_version(current_version, &version) {
        return Ok(None);
    }
    let download_url = pick_platform_asset(&dto.assets);
    Ok(Some(UpdateInfo {
        title: if dto.name.trim().is_empty() {
            format!("Dawngasm v{version}")
        } else {
            dto.name
        },
        version,
        release_notes: dto.body,
        release_url: dto.html_url,
        download_url,
    }))
}

fn pick_platform_asset(assets: &[AssetDto]) -> Option<String> {
    let target_ext = if cfg!(target_os = "windows") {
        ".zip"
    } else if cfg!(target_os = "macos") {
        ".dmg"
    } else if cfg!(target_os = "android") {
        ".apk"
    } else {
        ".AppImage"
    };
    assets
        .iter()
        .find(|a| a.name.ends_with(target_ext))
        .or_else(|| assets.first())
        .map(|a| a.browser_download_url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer_version("2.4.0", "v2.4.1"));
        assert!(is_newer_version("2.4.0", "3.0.0"));
        assert!(!is_newer_version("2.4.0", "2.4.0"));
        assert!(!is_newer_version("2.5.0", "2.4.9"));
    }
}
