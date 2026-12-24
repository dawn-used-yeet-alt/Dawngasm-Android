//! Turns a post page URL into a directly playable audio stream URL.
//! Mirrors `CommonAudioResolver.kt` and `CookieUtils.kt`.

use crate::formatting::now_epoch_millis;
use crate::model::{AudioHost, Track};
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use thiserror::Error;

pub const BROWSER_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const AUDIOCHAN_ORIGIN: &str = "https://audiochan.com";
const AUDIOCHAN_API: &str = "https://api.audiochan.com";
const AUDIOCHAN_REFERER: &str = "https://audiochan.com/";
const CACHE_TTL_MS: i64 = 10 * 60 * 1000;
const MAX_CACHE_ENTRIES: usize = 64;

#[derive(Debug, Error)]
pub enum ResolveError {
    #[error("{0}")]
    Failed(String),
    #[error("Network error: {0}")]
    Network(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAudio {
    pub url: String,
    pub headers: HashMap<String, String>,
    pub extension: String,
}

#[derive(Debug, Clone, Default)]
pub struct ClearanceCredentials {
    pub cookie: String,
    pub user_agent: Option<String>,
}

static SOUNDGASM_M4A_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)m4a\s*:\s*["'](https?://[^"']+)["']"#).unwrap());
static SOUNDGASM_MP3_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)(?:mp3|ogg|oga|wav|opus)\s*:\s*["'](https?://[^"']+)["']"#).unwrap());
static SOUNDGASM_MEDIA_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)https?://media\.soundgasm\.net/sounds/[a-zA-Z0-9_%~.-]+"#).unwrap());
static WHYP_AUDIO_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)(?:audio_url|audioUrl)["']?\s*[:=]\s*["'](https?://[^"']+)["']"#).unwrap());
static WHYP_ID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)whyp\.it/(?:tracks|t)/([a-zA-Z0-9_-]+)").unwrap());
static AUDIOCHAN_SLUG_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)audiochan\.com/(?:embed/)?(?:a|s)/([a-zA-Z0-9_-]+)").unwrap());
static HOTAUDIO_SRC_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)<source[^>]+src=["'](https?://[^"']+)["']"#).unwrap());

/// Pure-Rust multi-host audio URL resolver with a 64-entry TTL cache.
pub struct AudioResolver {
    agent: ureq::Agent,
    cache: Mutex<HashMap<String, (ResolvedAudio, i64)>>,
    pub audiochan_clearance: Mutex<ClearanceCredentials>,
    pub hotaudio_clearance: Mutex<ClearanceCredentials>,
}

impl Default for AudioResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioResolver {
    pub fn new() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(20))
            .build();
        Self {
            agent,
            cache: Mutex::new(HashMap::new()),
            audiochan_clearance: Mutex::new(ClearanceCredentials::default()),
            hotaudio_clearance: Mutex::new(ClearanceCredentials::default()),
        }
    }

    pub fn clear_cache(&self) {
        if let Ok(mut c) = self.cache.lock() {
            c.clear();
        }
    }

    pub fn evict_cache(&self, track_id: &str) {
        if let Ok(mut c) = self.cache.lock() {
            c.remove(track_id);
        }
    }

    pub fn set_audiochan_clearance(&self, cookie: String, user_agent: Option<String>) {
        if let Ok(mut c) = self.audiochan_clearance.lock() {
            *c = ClearanceCredentials { cookie, user_agent };
        }
    }

    pub fn set_hotaudio_clearance(&self, cookie: String, user_agent: Option<String>) {
        if let Ok(mut c) = self.hotaudio_clearance.lock() {
            *c = ClearanceCredentials { cookie, user_agent };
        }
    }

    pub fn resolve(&self, track: &Track) -> Result<ResolvedAudio, ResolveError> {
        // Local downloaded files bypass network resolution entirely.
        if let Some(ref local) = track.local_uri {
            if !local.is_empty() && std::path::Path::new(local).exists() {
                return Ok(ResolvedAudio {
                    url: local.clone(),
                    headers: HashMap::new(),
                    extension: extension_from_url(local, "m4a"),
                });
            }
        }

        if track.host != AudioHost::Hotaudio {
            let now = now_epoch_millis();
            if let Ok(c) = self.cache.lock() {
                if let Some((audio, ts)) = c.get(&track.id) {
                    if now - *ts < CACHE_TTL_MS {
                        return Ok(audio.clone());
                    }
                }
            }
        }

        let resolved = match track.host {
            AudioHost::Soundgasm => self.resolve_soundgasm(&track.page_url)?,
            AudioHost::Whyp => self.resolve_whyp(&track.page_url)?,
            AudioHost::Audiochan => self.resolve_audiochan(&track.page_url)?,
            AudioHost::Hotaudio => self.resolve_hotaudio(&track.page_url)?,
            AudioHost::Unknown => {
                return Err(ResolveError::Failed("Unsupported audio host".to_string()));
            }
        };

        if track.host != AudioHost::Hotaudio {
            let now = now_epoch_millis();
            if let Ok(mut c) = self.cache.lock() {
                if c.len() >= MAX_CACHE_ENTRIES {
                    c.retain(|_, (_, ts)| now - *ts < CACHE_TTL_MS);
                    if c.len() >= MAX_CACHE_ENTRIES {
                        c.clear();
                    }
                }
                c.insert(track.id.clone(), (resolved.clone(), now));
            }
        }
        Ok(resolved)
    }

    fn resolve_soundgasm(&self, page_url: &str) -> Result<ResolvedAudio, ResolveError> {
        let html = self.fetch_page(page_url, None, BROWSER_USER_AGENT)?;
        let url = extract_soundgasm_url(&html)
            .ok_or_else(|| ResolveError::Failed("soundgasm stream URL not found".into()))?;
        Ok(ResolvedAudio {
            extension: extension_from_url(&url, "m4a"),
            headers: browser_headers(page_url, None),
            url,
        })
    }

    fn resolve_whyp(&self, page_url: &str) -> Result<ResolvedAudio, ResolveError> {
        if let Some(cap) = WHYP_ID_RE.captures(page_url) {
            let id = &cap[1];
            let api_url = format!("https://api.whyp.it/api/tracks/{id}");
            if let Ok(body) = self.fetch_page(&api_url, None, BROWSER_USER_AGENT) {
                if let Some(url) = extract_whyp_api_url(&body) {
                    return Ok(ResolvedAudio {
                        extension: extension_from_url(&url, "flac"),
                        headers: browser_headers(page_url, None),
                        url,
                    });
                }
            }
        }
        let html = self.fetch_page(page_url, None, BROWSER_USER_AGENT)?;
        let url = extract_whyp_html_url(&html)
            .ok_or_else(|| ResolveError::Failed("whyp stream URL not found".into()))?;
        Ok(ResolvedAudio {
            extension: extension_from_url(&url, "mp3"),
            headers: browser_headers(page_url, None),
            url,
        })
    }

    fn resolve_audiochan(&self, page_url: &str) -> Result<ResolvedAudio, ResolveError> {
        let slug = parse_audiochan_slug(page_url)
            .ok_or_else(|| ResolveError::Failed("audiochan slug not found".into()))?;
        let cred = self
            .audiochan_clearance
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        let ua = cred
            .user_agent
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(BROWSER_USER_AGENT);

        let slug_url = format!("{AUDIOCHAN_API}/audios/slug/{slug}");
        let body = self.audiochan_request(&slug_url, "GET", None, &cred.cookie, ua)?;
        let slug_val: Value = serde_json::from_str(&body)
            .map_err(|e| ResolveError::Failed(format!("Invalid audiochan response: {e}")))?;

        if let Some(file_url) = parse_audiochan_file_url(&slug_val) {
            return Ok(ResolvedAudio {
                extension: extension_from_url(&file_url, "m4a"),
                headers: browser_headers(page_url, non_empty(&cred.cookie)),
                url: file_url,
            });
        }

        let audio_id = slug_val
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ResolveError::Failed("audiochan audio id not found".into()))?;
        let file_id = slug_val
            .get("files")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|f| f.get("id"))
            .and_then(|v| v.as_str());

        let intent_url = format!("{AUDIOCHAN_API}/audios/{audio_id}/play-intent");
        let intent_payload = file_id.map(|id| serde_json::json!({ "file_id": id }));
        let play_intent = self
            .audiochan_request(&intent_url, "POST", intent_payload.as_ref(), &cred.cookie, ua)
            .ok()
            .and_then(|txt| serde_json::from_str::<Value>(&txt).ok())
            .and_then(|v| v.get("play_intent").and_then(|x| x.as_str()).map(str::to_string));

        let mut payload = serde_json::Map::new();
        if let Some(pi) = play_intent {
            payload.insert("play_intent".into(), Value::String(pi));
        }
        if let Some(fi) = file_id {
            payload.insert("file_id".into(), Value::String(fi.into()));
        }
        let stream_url_ep = format!("{AUDIOCHAN_API}/audios/{audio_id}/stream-url");
        let stream_body = self.audiochan_request(
            &stream_url_ep,
            "POST",
            Some(&Value::Object(payload)),
            &cred.cookie,
            ua,
        )?;
        let stream_val: Value = serde_json::from_str(&stream_body)
            .map_err(|e| ResolveError::Failed(format!("Invalid stream-url response: {e}")))?;
        let url = stream_val
            .get("url")
            .or_else(|| stream_val.get("stream_url"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .ok_or_else(|| ResolveError::Failed("audiochan stream URL missing".into()))?;
        Ok(ResolvedAudio {
            extension: extension_from_url(&url, "m4a"),
            headers: browser_headers(page_url, non_empty(&cred.cookie)),
            url,
        })
    }

    fn resolve_hotaudio(&self, page_url: &str) -> Result<ResolvedAudio, ResolveError> {
        let cred = self
            .hotaudio_clearance
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        if cred.cookie.trim().is_empty() {
            return Err(ResolveError::Failed(
                "hotaudio requires Cloudflare clearance — connect in Settings".into(),
            ));
        }
        let ua = cred
            .user_agent
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(BROWSER_USER_AGENT);
        let html = self.fetch_page(page_url, Some(&cred.cookie), ua)?;
        let url = HOTAUDIO_SRC_RE
            .captures(&html)
            .map(|c| c[1].replace("&amp;", "&"))
            .ok_or_else(|| ResolveError::Failed("hotaudio stream URL not found".into()))?;
        Ok(ResolvedAudio {
            extension: extension_from_url(&url, "mp3"),
            headers: browser_headers(page_url, Some(&cred.cookie)),
            url,
        })
    }

    fn fetch_page(&self, url: &str, cookie: Option<&str>, ua: &str) -> Result<String, ResolveError> {
        let mut req = self.agent.get(url).set("User-Agent", ua);
        if let Some(c) = cookie.filter(|s| !s.trim().is_empty()) {
            req = req.set("Cookie", c);
        }
        req.call()
            .map_err(|e| ResolveError::Network(e.to_string()))?
            .into_string()
            .map_err(|e| ResolveError::Network(e.to_string()))
    }

    fn audiochan_request(
        &self,
        url: &str,
        method: &str,
        json_body: Option<&Value>,
        cookie: &str,
        ua: &str,
    ) -> Result<String, ResolveError> {
        let mut req = self
            .agent
            .request(method, url)
            .set("Origin", AUDIOCHAN_ORIGIN)
            .set("Referer", AUDIOCHAN_REFERER)
            .set("Accept", "application/json")
            .set("User-Agent", ua);
        if !cookie.trim().is_empty() {
            req = req.set("Cookie", cookie);
        }
        let resp = match json_body {
            Some(body) => req.send_json(body.clone()),
            None => req.call(),
        };
        match resp {
            Ok(r) => r.into_string().map_err(|e| ResolveError::Network(e.to_string())),
            Err(ureq::Error::Status(403, _)) => Err(ResolveError::Failed(
                "audiochan verification required — pass the check in Settings".into(),
            )),
            Err(ureq::Error::Status(code, _)) => Err(ResolveError::Failed(format!(
                "audiochan returned HTTP {code}"
            ))),
            Err(e) => Err(ResolveError::Network(e.to_string())),
        }
    }
}

pub fn extract_soundgasm_url(html: &str) -> Option<String> {
    SOUNDGASM_M4A_RE
        .captures(html)
        .or_else(|| SOUNDGASM_MP3_RE.captures(html))
        .map(|c| c[1].replace("\\/", "/"))
        .or_else(|| SOUNDGASM_MEDIA_RE.find(html).map(|m| m.as_str().to_string()))
}

pub fn extract_whyp_api_url(body: &str) -> Option<String> {
    let val: Value = serde_json::from_str(body).ok()?;
    val.get("track")
        .and_then(|t| t.get("audio_url").or_else(|| t.get("flac_url")))
        .or_else(|| val.get("audio_url"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

pub fn extract_whyp_html_url(html: &str) -> Option<String> {
    WHYP_AUDIO_RE
        .captures(html)
        .map(|c| c[1].replace("\\/", "/").replace("\\u002F", "/").replace("\\u002f", "/"))
}

pub fn parse_audiochan_slug(page_url: &str) -> Option<String> {
    AUDIOCHAN_SLUG_RE.captures(page_url).map(|c| c[1].to_string())
}

fn parse_audiochan_file_url(val: &Value) -> Option<String> {
    val.get("file_url")
        .or_else(|| val.get("audio_url"))
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("http"))
        .map(str::to_string)
}

fn browser_headers(referer: &str, cookie: Option<&str>) -> HashMap<String, String> {
    let mut h = HashMap::new();
    h.insert("User-Agent".into(), BROWSER_USER_AGENT.into());
    h.insert("Referer".into(), referer.into());
    if let Some(c) = cookie.filter(|s| !s.trim().is_empty()) {
        h.insert("Cookie".into(), c.into());
    }
    h
}

pub fn extension_from_url(url: &str, fallback: &str) -> String {
    let clean = url.split('?').next().unwrap_or(url);
    let last = clean.rsplit('.').next().unwrap_or("");
    let lower = last.to_ascii_lowercase();
    if matches!(lower.as_str(), "m4a" | "mp3" | "ogg" | "oga" | "opus" | "wav" | "flac" | "aac") {
        lower
    } else {
        fallback.to_string()
    }
}

fn non_empty(s: &str) -> Option<&str> {
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Cookie parsing & merging helpers mirroring `CookieUtils.kt`.
pub mod cookies {
    use std::collections::BTreeMap;

    pub fn merge_cookie_headers(existing: &str, incoming: &str) -> String {
        let mut map = BTreeMap::new();
        for src in [existing, incoming] {
            for pair in src.split(';') {
                let trimmed = pair.trim();
                if let Some((k, v)) = trimmed.split_once('=') {
                    let key = k.trim();
                    if !key.is_empty() {
                        map.insert(key.to_string(), v.trim().to_string());
                    }
                }
            }
        }
        map.into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    pub fn has_cf_clearance(cookie_header: &str) -> bool {
        cookie_header
            .split(';')
            .any(|p| p.trim().starts_with("cf_clearance="))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_soundgasm_m4a() {
        let html = r##"$("#jquery_jplayer_1").jPlayer("setMedia", { m4a: "https://media.soundgasm.net/sounds/abc123.m4a" });"##;
        assert_eq!(
            extract_soundgasm_url(html).as_deref(),
            Some("https://media.soundgasm.net/sounds/abc123.m4a")
        );
    }

    #[test]
    fn extracts_whyp_api_audio_url() {
        let json = r#"{"track":{"id":"xyz","audio_url":"https://cdn.whyp.it/audio/xyz.flac"}}"#;
        assert_eq!(
            extract_whyp_api_url(json).as_deref(),
            Some("https://cdn.whyp.it/audio/xyz.flac")
        );
    }

    #[test]
    fn parses_audiochan_slug_from_embed_and_direct() {
        assert_eq!(
            parse_audiochan_slug("https://audiochan.com/embed/a/my-audio-123").as_deref(),
            Some("my-audio-123")
        );
        assert_eq!(
            parse_audiochan_slug("https://audiochan.com/s/short_id").as_deref(),
            Some("short_id")
        );
    }

    #[test]
    fn merges_cookies_and_detects_cf_clearance() {
        let merged = cookies::merge_cookie_headers("a=1; b=2", "b=3; cf_clearance=xyz");
        assert!(merged.contains("a=1"));
        assert!(merged.contains("b=3"));
        assert!(cookies::has_cf_clearance(&merged));
        assert!(!cookies::has_cf_clearance("a=1; b=2"));
    }
}
