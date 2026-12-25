use crate::formatting::now_epoch_millis;
use crate::model::{AudioHost, AudioLinks, AuthorSuggestion, SearchRequest, TagSuggestion, Track};
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;
use thiserror::Error;
use url::Url;

pub const DEFAULT_BASE_URL: &str = "https://dawngasm.dawnusedyeet.workers.dev";
pub const PAGE_LIMIT: usize = 100;
pub const MAX_PAGE_INDEX: usize = 99;
const TAG_LIMIT: usize = 12;
const AUTHOR_LIMIT: usize = 12;
const CACHE_TTL_MS: i64 = 10 * 60 * 1000;

static WINDOW_DAYS_REGEX: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\d{1,5})d$").unwrap());

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    Api(String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
    #[error("Parse error: {0}")]
    Parse(String),
}

#[derive(Debug, Clone)]
pub struct SearchPage {
    pub tracks: Vec<Track>,
    pub has_more: bool,
    pub page: usize,
}

#[derive(Debug, Clone)]
struct RawPost {
    id: String,
    title: String,
    author: String,
    subreddit: String,
    score: i64,
    created_utc: i64,
    url: String,
    selftext: String,
    resolved_host: Option<AudioHost>,
    resolved_audio_url: Option<String>,
}

/// Exact Rust port of `shared/.../DawngasmApi.kt`.
///
/// - `GET /search?limit=&page=(1-based)&sort=&window=&showDeleted=1&text=&tags=&excludeTags=&hosts=&excludeHosts=&author=`
///   returns `{ "columns": [...], "rows": [[...], ...], "hasMore": bool }`.
/// - `GET /similar?post_id=&limit=&showDeleted=1`
///   returns `{ "posts": [{ "id", "title", "author", "subreddit", "score", "created_unix" }] }`.
/// - `POST /query` takes `{ "sql": "...", "args": [...] }` and returns `{ "columns": [...], "rows": [[...]] }`.
/// - `GET /tags?limit=&prefix=` and `GET /authors?limit=&prefix=` return autocomplete arrays.
pub struct DawngasmApi {
    base_url: String,
    agent: ureq::Agent,
    tag_cache: Mutex<HashMap<String, (i64, Vec<TagSuggestion>)>>,
    author_cache: Mutex<HashMap<String, (i64, Vec<AuthorSuggestion>)>>,
}

impl Default for DawngasmApi {
    fn default() -> Self {
        Self::new(DEFAULT_BASE_URL)
    }
}

impl DawngasmApi {
    pub fn new(base_url: impl Into<String>) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(20))
            .user_agent("Dawngasm/2.4.0 (Rust)")
            .build();
        Self {
            base_url: base_url.into(),
            agent,
            tag_cache: Mutex::new(HashMap::new()),
            author_cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn search(
        &self,
        request: &SearchRequest,
        page: usize,
        limit: usize,
    ) -> Result<SearchPage, ApiError> {
        if page > MAX_PAGE_INDEX {
            return Ok(SearchPage {
                tracks: Vec::new(),
                has_more: false,
                page,
            });
        }
        let url = build_search_url(&self.base_url, request, page, limit)?;
        let body = self.get_text(&url)?;
        let (posts, has_more, needs_bodies) = parse_search_response(&body)?;

        let details = if needs_bodies && !posts.is_empty() {
            let ids: Vec<&str> = posts.iter().map(|p| p.id.as_str()).collect();
            self.fetch_details(&ids)?
        } else {
            HashMap::new()
        };

        let mut seen = HashSet::new();
        let mut tracks = Vec::with_capacity(posts.len());
        for post in posts {
            if !seen.insert(post.id.clone()) {
                continue;
            }
            let (host, audio_url) = if let (Some(h), Some(u)) =
                (post.resolved_host, post.resolved_audio_url.clone())
            {
                (h, u)
            } else {
                let (post_url, selftext) = details
                    .get(&post.id)
                    .map(|(u, s)| (u.as_str(), s.as_str()))
                    .unwrap_or((post.url.as_str(), post.selftext.as_str()));
                match AudioLinks::find(post_url, selftext) {
                    Some(pair) => pair,
                    None => continue,
                }
            };
            tracks.push(Track {
                id: post.id,
                title: if post.title.trim().is_empty() {
                    "Untitled post".to_string()
                } else {
                    post.title
                },
                author: post.author,
                host,
                page_url: audio_url,
                subreddit: post.subreddit,
                score: post.score,
                created_utc: post.created_utc,
                local_uri: None,
            });
        }

        Ok(SearchPage {
            tracks,
            has_more,
            page,
        })
    }

    pub fn tag_suggestions(&self, prefix: &str) -> Result<Vec<TagSuggestion>, ApiError> {
        let clean = prefix.trim().to_ascii_lowercase();
        let key = format!("{clean}|{TAG_LIMIT}");
        let now = now_epoch_millis();
        if let Ok(cache) = self.tag_cache.lock() {
            if let Some((ts, items)) = cache.get(&key) {
                if now - *ts < CACHE_TTL_MS {
                    return Ok(items.clone());
                }
            }
        }
        let mut url =
            Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("tags");
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("limit", &TAG_LIMIT.to_string());
            if !clean.is_empty() {
                qp.append_pair("prefix", &clean);
            }
        }
        let text = self.get_text(url.as_str())?;
        let items = parse_tag_suggestions(&text);
        if let Ok(mut cache) = self.tag_cache.lock() {
            if cache.len() >= 100 {
                cache.retain(|_, (ts, _)| now - *ts < CACHE_TTL_MS);
            }
            cache.insert(key, (now, items.clone()));
        }
        Ok(items)
    }

    pub fn author_suggestions(&self, prefix: &str) -> Result<Vec<AuthorSuggestion>, ApiError> {
        let clean = prefix
            .trim()
            .trim_start_matches("u/")
            .trim_start_matches("U/")
            .to_ascii_lowercase();
        let key = format!("{clean}|{AUTHOR_LIMIT}");
        let now = now_epoch_millis();
        if let Ok(cache) = self.author_cache.lock() {
            if let Some((ts, items)) = cache.get(&key) {
                if now - *ts < CACHE_TTL_MS {
                    return Ok(items.clone());
                }
            }
        }
        let mut url =
            Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("authors");
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("limit", &AUTHOR_LIMIT.to_string());
            if !clean.is_empty() {
                qp.append_pair("prefix", &clean);
            }
        }
        let text = self.get_text(url.as_str())?;
        let items = parse_author_suggestions(&text);
        if let Ok(mut cache) = self.author_cache.lock() {
            if cache.len() >= 100 {
                cache.retain(|_, (ts, _)| now - *ts < CACHE_TTL_MS);
            }
            cache.insert(key, (now, items.clone()));
        }
        Ok(items)
    }

    pub fn similar(&self, post_id: &str, limit: usize) -> Result<Vec<Track>, ApiError> {
        let url = build_similar_url(&self.base_url, post_id, limit)?;
        let text = self.get_text(&url)?;
        let posts = parse_similar_response(&text)?;
        if posts.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<&str> = posts.iter().map(|p| p.id.as_str()).collect();
        let audio_map = self.fetch_audio_for_posts(&ids)?;

        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for post in posts {
            if !seen.insert(post.id.clone()) {
                continue;
            }
            let Some((host, audio_url)) = audio_map.get(&post.id).cloned() else {
                continue;
            };
            out.push(Track {
                id: post.id,
                title: if post.title.trim().is_empty() {
                    "Untitled post".to_string()
                } else {
                    post.title
                },
                author: post.author,
                host,
                page_url: audio_url,
                subreddit: post.subreddit,
                score: post.score,
                created_utc: post.created_utc,
                local_uri: None,
            });
        }
        Ok(out)
    }

    fn fetch_details(&self, ids: &[&str]) -> Result<HashMap<String, (String, String)>, ApiError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let placeholders = vec!["?"; ids.len()].join(",");
        let sql = format!("SELECT id, url, selftext FROM post WHERE id IN ({placeholders})");
        let payload = json!({
            "sql": sql,
            "args": ids,
        });
        let text = self.post_query(payload)?;
        let root = parse_root(&text)?;
        let (columns, rows) = match (
            root.get("columns").and_then(|v| v.as_array()),
            root.get("rows").and_then(|v| v.as_array()),
        ) {
            (Some(c), Some(r)) => (c, r),
            _ => return Ok(HashMap::new()),
        };
        let names: Vec<&str> = columns.iter().filter_map(|v| v.as_str()).collect();
        let (Some(id_col), Some(url_col), Some(text_col)) = (
            names.iter().position(|&n| n == "id"),
            names.iter().position(|&n| n == "url"),
            names.iter().position(|&n| n == "selftext"),
        ) else {
            return Ok(HashMap::new());
        };

        let mut map = HashMap::with_capacity(rows.len());
        for row_el in rows {
            let Some(row) = row_el.as_array() else {
                continue;
            };
            let id = row_str(row, id_col);
            if !id.is_empty() {
                map.insert(id, (row_str(row, url_col), row_str(row, text_col)));
            }
        }
        Ok(map)
    }

    fn fetch_audio_for_posts(
        &self,
        ids: &[&str],
    ) -> Result<HashMap<String, (AudioHost, String)>, ApiError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut result: HashMap<String, (AudioHost, String)> = HashMap::with_capacity(ids.len());
        let placeholders = vec!["?"; ids.len()].join(",");
        let sql = format!(
            "SELECT post_id, host, url FROM post_audio WHERE post_id IN ({placeholders}) ORDER BY position ASC"
        );
        let payload = json!({
            "sql": sql,
            "args": ids,
        });
        if let Ok(text) = self.post_query(payload) {
            if let Ok(root) = parse_root(&text) {
                if let (Some(columns), Some(rows)) = (
                    root.get("columns").and_then(|v| v.as_array()),
                    root.get("rows").and_then(|v| v.as_array()),
                ) {
                    let names: Vec<&str> = columns.iter().filter_map(|v| v.as_str()).collect();
                    if let (Some(id_col), Some(host_col), Some(url_col)) = (
                        names.iter().position(|&n| n == "post_id"),
                        names.iter().position(|&n| n == "host"),
                        names.iter().position(|&n| n == "url"),
                    ) {
                        for row_el in rows {
                            let Some(row) = row_el.as_array() else {
                                continue;
                            };
                            let id = row_str(row, id_col);
                            if id.is_empty() || result.contains_key(&id) {
                                continue;
                            }
                            let host_str = row_str(row, host_col);
                            let url_str = row_str(row, url_col);
                            let host = match AudioHost::from_label(&host_str) {
                                AudioHost::Unknown => AudioLinks::host_of(&url_str),
                                h => h,
                            };
                            if host != AudioHost::Unknown && !url_str.is_empty() {
                                result.insert(id, (host, AudioLinks::clean_url(&url_str)));
                            }
                        }
                    }
                }
            }
        }

        let missing: Vec<&str> = ids
            .iter()
            .copied()
            .filter(|id| !result.contains_key(*id))
            .collect();
        if !missing.is_empty() {
            if let Ok(details) = self.fetch_details(&missing) {
                for id in missing {
                    if let Some((u, s)) = details.get(id) {
                        if let Some(pair) = AudioLinks::find(u, s) {
                            result.insert(id.to_string(), pair);
                        }
                    }
                }
            }
        }
        Ok(result)
    }

    fn get_text(&self, url: &str) -> Result<String, ApiError> {
        match self.agent.get(url).set("Accept", "application/json").call() {
            Ok(resp) => resp
                .into_string()
                .map_err(|e| ApiError::Network(e.to_string())),
            Err(ureq::Error::Status(status, resp)) => {
                let body = resp.into_string().unwrap_or_default();
                Err(ApiError::Api(format_api_error(status, &body)))
            }
            Err(e) => Err(ApiError::Network(e.to_string())),
        }
    }

    fn post_query(&self, payload: Value) -> Result<String, ApiError> {
        let mut url =
            Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("query");
        match self
            .agent
            .post(url.as_str())
            .set("Accept", "application/json")
            .set("Content-Type", "application/json")
            .send_json(payload)
        {
            Ok(resp) => resp
                .into_string()
                .map_err(|e| ApiError::Network(e.to_string())),
            Err(ureq::Error::Status(status, resp)) => {
                let body = resp.into_string().unwrap_or_default();
                Err(ApiError::Api(format_api_error(status, &body)))
            }
            Err(e) => Err(ApiError::Network(e.to_string())),
        }
    }
}

pub fn api_sort(sort: &str) -> &'static str {
    match sort {
        "new" => "new",
        "relevance" => "relevance",
        _ => "top",
    }
}

pub fn api_window(window: &str) -> String {
    match window {
        "day" | "1d" => "1d".to_string(),
        "week" | "7d" => "7d".to_string(),
        "month" | "year" | "all" => window.to_string(),
        other => {
            if let Some(caps) = WINDOW_DAYS_REGEX.captures(other) {
                if let Ok(days) = caps[1].parse::<u32>() {
                    if (1..=36500).contains(&days) {
                        return format!("{days}d");
                    }
                }
            }
            "all".to_string()
        }
    }
}

pub fn build_search_url(
    base_url: &str,
    req: &SearchRequest,
    page: usize,
    limit: usize,
) -> Result<String, ApiError> {
    let mut url = Url::parse(base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
    url.set_path("search");
    {
        let mut qp = url.query_pairs_mut();
        qp.append_pair("limit", &limit.to_string());
        // The server uses 1-based pagination.
        qp.append_pair("page", &(page + 1).to_string());
        qp.append_pair("sort", api_sort(&req.sort));
        qp.append_pair("window", &api_window(&req.window));
        qp.append_pair("showDeleted", "1");
        let q = req.text.trim();
        if !q.is_empty() {
            qp.append_pair("text", q);
        }
        let inc: Vec<&str> = req
            .include_tags
            .iter()
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        if !inc.is_empty() {
            qp.append_pair("tags", &inc.join(","));
        }
        let exc: Vec<&str> = req
            .exclude_tags
            .iter()
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        if !exc.is_empty() {
            qp.append_pair("excludeTags", &exc.join(","));
        }
        let hosts: Vec<&str> = req
            .hosts
            .iter()
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        if !hosts.is_empty() {
            qp.append_pair("hosts", &hosts.join(","));
        }
        let exc_hosts: Vec<&str> = req
            .exclude_hosts
            .iter()
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        if !exc_hosts.is_empty() {
            qp.append_pair("excludeHosts", &exc_hosts.join(","));
        }
        let authors: Vec<&str> = req
            .authors
            .iter()
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        if !authors.is_empty() {
            qp.append_pair("author", &authors.join(","));
        }
    }
    Ok(url.into())
}

pub fn build_similar_url(
    base_url: &str,
    post_id: &str,
    limit: usize,
) -> Result<String, ApiError> {
    let mut url = Url::parse(base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
    url.set_path("similar");
    {
        let mut qp = url.query_pairs_mut();
        qp.append_pair("post_id", post_id);
        qp.append_pair("limit", &limit.clamp(1, 200).to_string());
        qp.append_pair("showDeleted", "1");
    }
    Ok(url.into())
}

fn parse_root(body: &str) -> Result<Value, ApiError> {
    let root: Value = serde_json::from_str(body)
        .map_err(|_| ApiError::Parse("The index returned invalid JSON".to_string()))?;
    if !root.is_object() {
        return Err(ApiError::Parse("The index returned invalid JSON".to_string()));
    }
    if let Some(err) = root.get("error").and_then(|v| v.as_str()) {
        if !err.trim().is_empty() && err != "null" {
            return Err(ApiError::Api(err.to_string()));
        }
    }
    Ok(root)
}

fn format_api_error(status: u16, body: &str) -> String {
    let root = serde_json::from_str::<Value>(body).ok();
    let message = root
        .as_ref()
        .and_then(|r| r.get("error"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("unexpected response");
    let retry = root
        .as_ref()
        .and_then(|r| r.get("retryAfterSeconds"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if status == 429 && retry > 0 {
        format!("Rate limited — retry in {retry}s ({message})")
    } else if status == 404 {
        "No similar posts found for this track".to_string()
    } else {
        format!("Index returned HTTP {status}: {message}")
    }
}

fn row_str(row: &[Value], col: usize) -> String {
    row.get(col)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn row_i64(row: &[Value], col: usize) -> i64 {
    row.get(col)
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0)
}

fn parse_search_response(body: &str) -> Result<(Vec<RawPost>, bool, bool), ApiError> {
    let root = parse_root(body)?;
    let columns = root
        .get("columns")
        .and_then(|v| v.as_array())
        .ok_or_else(|| ApiError::Api("The index returned no columns".to_string()))?;
    let rows = root
        .get("rows")
        .and_then(|v| v.as_array())
        .ok_or_else(|| ApiError::Api("The index returned no rows".to_string()))?;
    let names: Vec<&str> = columns.iter().filter_map(|v| v.as_str()).collect();
    let id_col = names
        .iter()
        .position(|&n| n == "id")
        .ok_or_else(|| ApiError::Api("The index returned no id column".to_string()))?;
    let title_col = names
        .iter()
        .position(|&n| n == "title")
        .ok_or_else(|| ApiError::Api("The index returned no title column".to_string()))?;
    let author_col = names.iter().position(|&n| n == "author");
    let subreddit_col = names.iter().position(|&n| n == "subreddit");
    let score_col = names.iter().position(|&n| n == "score");
    let created_col = names.iter().position(|&n| n == "created_unix");
    let url_col = names.iter().position(|&n| n == "url");
    let text_col = names.iter().position(|&n| n == "selftext");
    let audio_col = names.iter().position(|&n| n == "audio");

    let has_audio_col = audio_col.is_some();
    let mut posts = Vec::with_capacity(rows.len());
    for row_el in rows {
        let Some(row) = row_el.as_array() else {
            continue;
        };
        let id = row_str(row, id_col);
        if id.is_empty() {
            continue;
        }
        let mut resolved_host = None;
        let mut resolved_audio_url = None;

        if let Some(ac) = audio_col {
            let Some(audio_arr) = row.get(ac).and_then(|v| v.as_array()) else {
                continue;
            };
            if audio_arr.is_empty() {
                continue;
            }
            for item in audio_arr {
                let h_str = item.get("host").and_then(|v| v.as_str()).unwrap_or("");
                let u_str = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let host = match AudioHost::from_label(h_str) {
                    AudioHost::Unknown => AudioLinks::host_of(u_str),
                    h => h,
                };
                if host != AudioHost::Unknown && !u_str.is_empty() {
                    resolved_host = Some(host);
                    resolved_audio_url = Some(AudioLinks::clean_url(u_str));
                    break;
                }
            }
            if resolved_audio_url.is_none() {
                continue;
            }
        }

        posts.push(RawPost {
            id,
            title: row_str(row, title_col),
            author: author_col.map(|c| row_str(row, c)).unwrap_or_default(),
            subreddit: subreddit_col.map(|c| row_str(row, c)).unwrap_or_default(),
            score: score_col.map(|c| row_i64(row, c)).unwrap_or(0),
            created_utc: created_col.map(|c| row_i64(row, c)).unwrap_or(0),
            url: url_col.map(|c| row_str(row, c)).unwrap_or_default(),
            selftext: text_col.map(|c| row_str(row, c)).unwrap_or_default(),
            resolved_host,
            resolved_audio_url,
        });
    }

    let has_more = root
        .get("hasMore")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let needs_bodies = !has_audio_col && (url_col.is_none() || text_col.is_none());
    Ok((posts, has_more, needs_bodies))
}

fn parse_similar_response(body: &str) -> Result<Vec<RawPost>, ApiError> {
    let root = parse_root(body)?;
    let Some(posts_arr) = root.get("posts").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };
    let mut posts = Vec::with_capacity(posts_arr.len());
    for obj in posts_arr {
        let id = obj
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if id.is_empty() {
            continue;
        }
        posts.push(RawPost {
            id,
            title: obj
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            author: obj
                .get("author")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            subreddit: obj
                .get("subreddit")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            score: obj.get("score").and_then(|v| v.as_i64()).unwrap_or(0),
            created_utc: obj
                .get("created_unix")
                .and_then(|v| v.as_i64())
                .unwrap_or(0),
            url: String::new(),
            selftext: String::new(),
            resolved_host: None,
            resolved_audio_url: None,
        });
    }
    Ok(posts)
}

fn parse_tag_suggestions(body: &str) -> Vec<TagSuggestion> {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let Some(arr) = root.get("tags").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|obj| {
            let tag = obj.get("tag").and_then(|v| v.as_str())?.trim();
            if tag.is_empty() {
                return None;
            }
            let count = obj.get("count").and_then(|v| v.as_i64()).unwrap_or(0);
            Some(TagSuggestion {
                tag: tag.to_string(),
                count,
            })
        })
        .collect()
}

fn parse_author_suggestions(body: &str) -> Vec<AuthorSuggestion> {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let Some(arr) = root.get("authors").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|obj| {
            let author = obj.get("author").and_then(|v| v.as_str())?.trim();
            if author.is_empty() {
                return None;
            }
            let count = obj.get("count").and_then(|v| v.as_i64()).unwrap_or(0);
            Some(AuthorSuggestion {
                author: author.to_string(),
                count,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_exact_search_url_matching_kotlin_api() {
        let req = SearchRequest {
            text: "comfort".into(),
            include_tags: vec!["f4m".into()],
            exclude_tags: vec!["incest".into()],
            sort: "top".into(),
            window: "week".into(),
            hosts: vec!["soundgasm".into()],
            exclude_hosts: vec![],
            authors: vec!["Ivy_WildeVA".into()],
        };
        let url = build_search_url("https://example.com", &req, 0, 100).unwrap();
        assert_eq!(
            url,
            "https://example.com/search?limit=100&page=1&sort=top&window=7d&showDeleted=1&text=comfort&tags=f4m&excludeTags=incest&hosts=soundgasm&author=Ivy_WildeVA"
        );
    }

    #[test]
    fn builds_exact_similar_url_matching_kotlin_api() {
        let url = build_similar_url("https://example.com", "post123", 50).unwrap();
        assert_eq!(
            url,
            "https://example.com/similar?post_id=post123&limit=50&showDeleted=1"
        );
    }

    #[test]
    fn parses_columns_and_rows_with_audio_column() {
        let body = r#"{
            "columns": ["id", "title", "author", "subreddit", "score", "created_unix", "audio"],
            "rows": [
                ["abc", "[F4M] Test", "Author1", "gonewildaudio", 420, 1700000000, [{"host": "soundgasm", "url": "https://soundgasm.net/u/a/test"}]]
            ],
            "hasMore": true
        }"#;
        let (posts, has_more, needs_bodies) = parse_search_response(body).unwrap();
        assert!(has_more);
        assert!(!needs_bodies);
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].id, "abc");
        assert_eq!(posts[0].score, 420);
        assert_eq!(posts[0].resolved_host, Some(AudioHost::Soundgasm));
        assert_eq!(
            posts[0].resolved_audio_url.as_deref(),
            Some("https://soundgasm.net/u/a/test")
        );
    }

    #[test]
    fn normalizes_sort_and_window() {
        assert_eq!(api_sort("new"), "new");
        assert_eq!(api_sort("relevance"), "relevance");
        assert_eq!(api_sort("bogus"), "top");
        assert_eq!(api_window("day"), "1d");
        assert_eq!(api_window("week"), "7d");
        assert_eq!(api_window("30d"), "30d");
        assert_eq!(api_window("month"), "month");
        assert_eq!(api_window("unknown"), "all");
    }
}
