//! Exact Rust port of `BackupModels.kt`, `BackupMerge`, and `SyncRemote.kt`.
//! Wire-compatible with existing Android/Desktop `DawngasmBackup` JSON and
//! `DAWNGASM-ENC-V1:` encrypted envelopes.

use crate::crypto::{BackupCrypto, BackupCryptoError, BackupKdfParams};
use crate::data::SyncBackendType;
use crate::formatting::now_epoch_millis;
use crate::model::{SearchSyntax, Track};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use thiserror::Error;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_GIST_FILENAME: &str = "dawngasm-backup.txt";

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("Crypto error: {0}")]
    Crypto(#[from] BackupCryptoError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Invalid configuration: {0}")]
    Config(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DawngasmBackup {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub exported_at_ms: i64,
    #[serde(default)]
    pub saved: Vec<SyncedTrackEntry>,
    #[serde(default)]
    pub history: Vec<SyncedHistoryEntry>,
    #[serde(default)]
    pub blocked_tags: Vec<SyncedTagEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<LwwField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<LwwField>,
}

fn default_schema_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

impl DawngasmBackup {
    pub fn from_library(
        saved: &[Track],
        history: &[Track],
        blocked_tags: &[String],
        sort: &str,
        window: &str,
    ) -> Self {
        let now = now_epoch_millis();
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            exported_at_ms: now,
            saved: saved
                .iter()
                .map(|t| SyncedTrackEntry {
                    id: t.id.clone(),
                    track: Some(strip_local_uri(t)),
                    updated_at_ms: now,
                    deleted: false,
                })
                .collect(),
            history: history
                .iter()
                .enumerate()
                .map(|(i, t)| SyncedHistoryEntry {
                    id: t.id.clone(),
                    track: strip_local_uri(t),
                    played_at_ms: now - i as i64,
                })
                .collect(),
            blocked_tags: blocked_tags
                .iter()
                .filter_map(|tag| {
                    SearchSyntax::normalize_tag(tag).map(|norm| SyncedTagEntry {
                        tag: norm,
                        updated_at_ms: now,
                        deleted: false,
                    })
                })
                .collect(),
            sort: Some(LwwField {
                value: sort.to_string(),
                updated_at_ms: now,
            }),
            window: Some(LwwField {
                value: window.to_string(),
                updated_at_ms: now,
            }),
        }
    }

    pub fn to_encrypted(&self, password: &str, params: BackupKdfParams) -> Result<String, SyncError> {
        let json = serde_json::to_string(self)?;
        Ok(BackupCrypto::encrypt(&json, password, params)?)
    }

    pub fn from_encrypted(encrypted: &str, password: &str) -> Result<Self, SyncError> {
        let payload = BackupCrypto::decrypt(encrypted, password)?;
        Ok(serde_json::from_str(&payload.plaintext_json)?)
    }

    /// Merges `other` into `self` using conflict-free LWW/tombstone rules.
    pub fn merge_with(&self, other: &DawngasmBackup) -> DawngasmBackup {
        DawngasmBackup {
            schema_version: CURRENT_SCHEMA_VERSION,
            exported_at_ms: now_epoch_millis(),
            saved: merge_saved(&self.saved, &other.saved),
            history: merge_history(&self.history, &other.history),
            blocked_tags: merge_blocked_tags(&self.blocked_tags, &other.blocked_tags),
            sort: merge_lww(self.sort.as_ref(), other.sort.as_ref()),
            window: merge_lww(self.window.as_ref(), other.window.as_ref()),
        }
    }

    pub fn active_saved_tracks(&self) -> Vec<Track> {
        self.saved
            .iter()
            .filter(|e| !e.deleted)
            .filter_map(|e| e.track.clone())
            .collect()
    }

    pub fn active_history_tracks(&self) -> Vec<Track> {
        self.history.iter().map(|e| e.track.clone()).collect()
    }

    pub fn active_blocked_tags(&self) -> Vec<String> {
        self.blocked_tags
            .iter()
            .filter(|e| !e.deleted)
            .map(|e| e.tag.clone())
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncedTrackEntry {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<Track>,
    pub updated_at_ms: i64,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncedHistoryEntry {
    pub id: String,
    pub track: Track,
    pub played_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncedTagEntry {
    pub tag: String,
    pub updated_at_ms: i64,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LwwField {
    pub value: String,
    pub updated_at_ms: i64,
}

fn strip_local_uri(track: &Track) -> Track {
    let mut clean = track.clone();
    clean.local_uri = None;
    clean
}

pub fn merge_saved(local: &[SyncedTrackEntry], remote: &[SyncedTrackEntry]) -> Vec<SyncedTrackEntry> {
    let mut map: HashMap<String, SyncedTrackEntry> = HashMap::new();
    for e in local.iter().chain(remote.iter()) {
        let replace = match map.get(&e.id) {
            None => true,
            Some(cur) => {
                e.updated_at_ms > cur.updated_at_ms
                    || (e.updated_at_ms == cur.updated_at_ms && e.deleted && !cur.deleted)
            }
        };
        if replace {
            let mut clean = e.clone();
            clean.track = clean.track.map(|t| strip_local_uri(&t));
            map.insert(clean.id.clone(), clean);
        }
    }
    let mut out: Vec<_> = map.into_values().collect();
    out.sort_by(|a, b| b.updated_at_ms.cmp(&a.updated_at_ms));
    out
}

pub fn merge_history(local: &[SyncedHistoryEntry], remote: &[SyncedHistoryEntry]) -> Vec<SyncedHistoryEntry> {
    let mut map: HashMap<String, SyncedHistoryEntry> = HashMap::new();
    for e in local.iter().chain(remote.iter()) {
        let replace = match map.get(&e.id) {
            None => true,
            Some(cur) => e.played_at_ms > cur.played_at_ms,
        };
        if replace {
            map.insert(
                e.id.clone(),
                SyncedHistoryEntry {
                    id: e.id.clone(),
                    track: strip_local_uri(&e.track),
                    played_at_ms: e.played_at_ms,
                },
            );
        }
    }
    let mut out: Vec<_> = map.into_values().collect();
    out.sort_by(|a, b| b.played_at_ms.cmp(&a.played_at_ms));
    out
}

pub fn merge_blocked_tags(local: &[SyncedTagEntry], remote: &[SyncedTagEntry]) -> Vec<SyncedTagEntry> {
    let mut map: HashMap<String, SyncedTagEntry> = HashMap::new();
    for e in local.iter().chain(remote.iter()) {
        let Some(norm) = SearchSyntax::normalize_tag(&e.tag) else {
            continue;
        };
        let replace = match map.get(&norm) {
            None => true,
            Some(cur) => {
                e.updated_at_ms > cur.updated_at_ms
                    || (e.updated_at_ms == cur.updated_at_ms && e.deleted && !cur.deleted)
            }
        };
        if replace {
            map.insert(
                norm.clone(),
                SyncedTagEntry {
                    tag: norm,
                    updated_at_ms: e.updated_at_ms,
                    deleted: e.deleted,
                },
            );
        }
    }
    let mut out: Vec<_> = map.into_values().collect();
    out.sort_by(|a, b| a.tag.cmp(&b.tag));
    out
}

fn merge_lww(local: Option<&LwwField>, remote: Option<&LwwField>) -> Option<LwwField> {
    match (local, remote) {
        (None, r) => r.cloned(),
        (l, None) => l.cloned(),
        (Some(l), Some(r)) => {
            if r.updated_at_ms > l.updated_at_ms {
                Some(r.clone())
            } else {
                Some(l.clone())
            }
        }
    }
}

/// Remote transport for encrypted backup sync (GitHub Gist & HTTP/WebDAV).
pub struct SyncRemoteClient {
    agent: ureq::Agent,
}

impl Default for SyncRemoteClient {
    fn default() -> Self {
        Self::new()
    }
}

impl SyncRemoteClient {
    pub fn new() -> Self {
        Self {
            agent: ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout_read(Duration::from_secs(20))
                .user_agent("Dawngasm-Rust/2.4.0")
                .build(),
        }
    }

    pub fn fetch_remote(
        &self,
        backend: SyncBackendType,
        remote_url: &str,
        auth_token: Option<&str>,
        gist_filename: &str,
    ) -> Result<Option<String>, SyncError> {
        match backend {
            SyncBackendType::None => Err(SyncError::Config("Sync backend disabled".into())),
            SyncBackendType::WebDav => {
                let mut req = self.agent.get(remote_url);
                if let Some(tok) = auth_token.filter(|s| !s.is_empty()) {
                    req = req.set("Authorization", &format!("Bearer {tok}"));
                }
                match req.call() {
                    Ok(resp) => Ok(Some(resp.into_string().map_err(|e| SyncError::Network(e.to_string()))?)),
                    Err(ureq::Error::Status(404, _)) => Ok(None),
                    Err(e) => Err(SyncError::Network(e.to_string())),
                }
            }
            SyncBackendType::GitHubGist => {
                let gist_id = extract_gist_id(remote_url)
                    .ok_or_else(|| SyncError::Config("Invalid GitHub Gist URL or ID".into()))?;
                let api_url = format!("https://api.github.com/gists/{gist_id}");
                let mut req = self.agent.get(&api_url).set("Accept", "application/vnd.github+json");
                if let Some(tok) = auth_token.filter(|s| !s.is_empty()) {
                    req = req.set("Authorization", &format!("Bearer {tok}"));
                }
                let text = req
                    .call()
                    .map_err(|e| SyncError::Network(e.to_string()))?
                    .into_string()
                    .map_err(|e| SyncError::Network(e.to_string()))?;
                let val: serde_json::Value = serde_json::from_str(&text)?;
                let filename = if gist_filename.trim().is_empty() {
                    DEFAULT_GIST_FILENAME
                } else {
                    gist_filename.trim()
                };
                let content = val
                    .get("files")
                    .and_then(|f| f.get(filename))
                    .and_then(|entry| entry.get("content"))
                    .and_then(|c| c.as_str())
                    .map(str::to_string);
                Ok(content)
            }
        }
    }

    pub fn push_remote(
        &self,
        backend: SyncBackendType,
        remote_url: &str,
        auth_token: Option<&str>,
        gist_filename: &str,
        encrypted_payload: &str,
    ) -> Result<(), SyncError> {
        match backend {
            SyncBackendType::None => Err(SyncError::Config("Sync backend disabled".into())),
            SyncBackendType::WebDav => {
                let mut req = self
                    .agent
                    .put(remote_url)
                    .set("Content-Type", "text/plain; charset=utf-8");
                if let Some(tok) = auth_token.filter(|s| !s.is_empty()) {
                    req = req.set("Authorization", &format!("Bearer {tok}"));
                }
                req.send_string(encrypted_payload)
                    .map_err(|e| SyncError::Network(e.to_string()))?;
                Ok(())
            }
            SyncBackendType::GitHubGist => {
                let tok = auth_token
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| SyncError::Config("GitHub token required to push Gist".into()))?;
                let gist_id = extract_gist_id(remote_url)
                    .ok_or_else(|| SyncError::Config("Invalid GitHub Gist URL or ID".into()))?;
                let filename = if gist_filename.trim().is_empty() {
                    DEFAULT_GIST_FILENAME
                } else {
                    gist_filename.trim()
                };
                let api_url = format!("https://api.github.com/gists/{gist_id}");
                let body = serde_json::json!({
                    "files": {
                        filename: {
                            "content": encrypted_payload
                        }
                    }
                });
                self.agent
                    .request("PATCH", &api_url)
                    .set("Accept", "application/vnd.github+json")
                    .set("Authorization", &format!("Bearer {tok}"))
                    .send_json(body)
                    .map_err(|e| SyncError::Network(e.to_string()))?;
                Ok(())
            }
        }
    }
}

pub fn extract_gist_id(input: &str) -> Option<String> {
    let trimmed = input.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let last = trimmed.rsplit('/').next()?;
    let id = last.split('?').next()?;
    if id.len() >= 8 && id.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(id.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AudioHost;

    #[test]
    fn backup_merge_respects_lww_and_strips_local_uri() {
        let t1 = Track {
            id: "a".into(),
            title: "Track A".into(),
            author: "Auth".into(),
            host: AudioHost::Soundgasm,
            page_url: "https://soundgasm.net/u/a/a".into(),
            subreddit: String::new(),
            score: 1,
            created_utc: 0,
            local_uri: Some("/tmp/local.m4a".into()),
        };
        let local = vec![SyncedTrackEntry {
            id: "a".into(),
            track: Some(t1.clone()),
            updated_at_ms: 100,
            deleted: false,
        }];
        let remote = vec![SyncedTrackEntry {
            id: "a".into(),
            track: Some(t1),
            updated_at_ms: 200,
            deleted: true,
        }];
        let merged = merge_saved(&local, &remote);
        assert_eq!(merged.len(), 1);
        assert!(merged[0].deleted);
        assert!(merged[0].track.as_ref().unwrap().local_uri.is_none());
    }

    #[test]
    fn encrypted_backup_roundtrips_full_schema() {
        let t = Track {
            id: "1".into(),
            title: "[F4M] Warm".into(),
            author: "Alice".into(),
            host: AudioHost::Soundgasm,
            page_url: "https://soundgasm.net/u/alice/warm".into(),
            subreddit: "gonewildaudio".into(),
            score: 42,
            created_utc: 1000,
            local_uri: Some("/local/file.m4a".into()),
        };
        let backup = DawngasmBackup::from_library(&[t], &[], &["BadTag".into()], "top", "week");
        let params = BackupKdfParams {
            memory_kib: 64,
            iterations: 1,
            parallelism: 1,
        };
        let enc = backup.to_encrypted("secret-pass", params).unwrap();
        let dec = DawngasmBackup::from_encrypted(&enc, "secret-pass").unwrap();
        assert_eq!(dec.active_saved_tracks().len(), 1);
        assert!(dec.active_saved_tracks()[0].local_uri.is_none());
        assert_eq!(dec.active_blocked_tags(), vec!["badtag"]);
    }
}
