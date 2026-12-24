use crate::formatting::now_epoch_millis;
use crate::model::{AudioHost, AudioLinks, AuthorSuggestion, SearchRequest, TagSuggestion, Track};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;
use thiserror::Error;
use url::Url;

pub const DEFAULT_BASE_URL: &str = "https://dawngasm.dawnusedyeet.workers.dev/";
pub const PAGE_LIMIT: usize = 30;
pub const MAX_PAGE_INDEX: usize = 200;
const TAG_LIMIT: usize = 24;
const AUTHOR_LIMIT: usize = 20;
const CACHE_TTL_MS: i64 = 60_000;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Network error: {0}")]
    Network(String),
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
    #[error("API returned HTTP {status}: {body}")]
    Http { status: u16, body: String },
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

/// High-performance pure-Rust client for the Dawngasm index API.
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
            .user_agent("Dawngasm-Rust/2.4.0")
            .build();
        Self {
            base_url: base_url.into(),
            agent,
            tag_cache: Mutex::new(HashMap::new()),
            author_cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn search(&self, request: &SearchRequest, page: usize, limit: usize) -> Result<SearchPage, ApiError> {
        if page > MAX_PAGE_INDEX {
            return Ok(SearchPage {
                tracks: Vec::new(),
                has_more: false,
                page,
            });
        }
        let url = self.build_search_url(request, page, limit)?;
        let body = self.get_text(&url)?;
        let (posts, has_more, needs_bodies) = parse_search_response(&body)?;

        let details = if needs_bodies && !posts.is_empty() {
            let ids: Vec<&str> = posts.iter().map(|p| p.id.as_str()).collect();
            self.fetch_details(&ids).unwrap_or_default()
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
        let mut url = Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("tags");
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("limit", &TAG_LIMIT.to_string());
            if !clean.is_empty() {
                qp.append_pair("prefix", &clean);
            }
        }
        let text = self.get_text(url.as_str())?;
        let items = parse_tag_suggestions(&text)?;
        if let Ok(mut cache) = self.tag_cache.lock() {
            if cache.len() >= 100 {
                cache.clear();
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
        let mut url = Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("authors");
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("limit", &AUTHOR_LIMIT.to_string());
            if !clean.is_empty() {
                qp.append_pair("prefix", &clean);
            }
        }
        let text = self.get_text(url.as_str())?;
        let items = parse_author_suggestions(&text)?;
        if let Ok(mut cache) = self.author_cache.lock() {
            if cache.len() >= 100 {
                cache.clear();
            }
            cache.insert(key, (now, items.clone()));
        }
        Ok(items)
    }

    pub fn similar(&self, post_id: &str, limit: usize) -> Result<Vec<Track>, ApiError> {
        let mut url = Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("similar");
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("post_id", post_id);
            qp.append_pair("limit", &limit.to_string());
        }
        let text = self.get_text(url.as_str())?;
        let (posts, _, _) = parse_search_response(&text)?;
        if posts.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<&str> = posts.iter().map(|p| p.id.as_str()).collect();
        let details = self.fetch_details(&ids).unwrap_or_default();
        let mut out = Vec::new();
        for post in posts {
            let (host, audio_url) = if let (Some(h), Some(u)) =
                (post.resolved_host, post.resolved_audio_url.clone())
            {
                (h, u)
            } else {
                let (u, s) = details
                    .get(&post.id)
                    .map(|(u, s)| (u.as_str(), s.as_str()))
                    .unwrap_or((post.url.as_str(), post.selftext.as_str()));
                match AudioLinks::find(u, s) {
                    Some(pair) => pair,
                    None => continue,
                }
            };
            out.push(Track {
                id: post.id,
                title: post.title,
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

    fn build_search_url(&self, req: &SearchRequest, page: usize, limit: usize) -> Result<String, ApiError> {
        let mut url = Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("search");
        {
            let mut qp = url.query_pairs_mut();
            qp.append_pair("sort", &req.sort);
            qp.append_pair("window", &req.window);
            qp.append_pair("page", &page.to_string());
            qp.append_pair("limit", &limit.to_string());
            let q = req.text.trim();
            if !q.is_empty() {
                qp.append_pair("q", q);
            }
            if !req.include_tags.is_empty() {
                qp.append_pair("tags", &req.include_tags.join(","));
            }
            if !req.exclude_tags.is_empty() {
                qp.append_pair("excludeTags", &req.exclude_tags.join(","));
            }
            if !req.hosts.is_empty() {
                qp.append_pair("hosts", &req.hosts.join(","));
            }
            if !req.exclude_hosts.is_empty() {
                qp.append_pair("excludeHosts", &req.exclude_hosts.join(","));
            }
            if !req.authors.is_empty() {
                qp.append_pair("authors", &req.authors.join(","));
            }
        }
        Ok(url.into())
    }

    fn fetch_details(&self, ids: &[&str]) -> Result<HashMap<String, (String, String)>, ApiError> {
        let escaped: Vec<String> = ids
            .iter()
            .map(|id| format!("'{}'", id.replace('\'', "''")))
            .collect();
        let sql = format!(
            "SELECT id, url, selftext FROM post WHERE id IN ({})",
            escaped.join(",")
        );
        let mut url = Url::parse(&self.base_url).map_err(|e| ApiError::InvalidUrl(e.to_string()))?;
        url.set_path("query");
        let resp = self
            .agent
            .post(url.as_str())
            .set("Content-Type", "application/json")
            .send_json(serde_json::json!({ "sql": sql }))
            .map_err(|e| ApiError::Network(e.to_string()))?;
        let text = resp
            .into_string()
            .map_err(|e| ApiError::Network(e.to_string()))?;
        let v: Value = serde_json::from_str(&text).map_err(|e| ApiError::Parse(e.to_string()))?;
        let mut map = HashMap::new();
        if let Some(rows) = v.get("results").or_else(|| v.get("rows")).and_then(|x| x.as_array()) {
            for row in rows {
                if let Some(id) = row.get("id").and_then(|x| x.as_str()) {
                    let u = row.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    let s = row.get("selftext").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    map.insert(id.to_string(), (u, s));
                }
            }
        }
        Ok(map)
    }

    fn get_text(&self, url: &str) -> Result<String, ApiError> {
        match self.agent.get(url).call() {
            Ok(resp) => resp
                .into_string()
                .map_err(|e| ApiError::Network(e.to_string())),
            Err(ureq::Error::Status(status, resp)) => {
                let body = resp.into_string().unwrap_or_default();
                Err(ApiError::Http { status, body })
            }
            Err(e) => Err(ApiError::Network(e.to_string())),
        }
    }
}

fn parse_search_response(body: &str) -> Result<(Vec<RawPost>, bool, bool), ApiError> {
    let v: Value = serde_json::from_str(body).map_err(|e| ApiError::Parse(e.to_string()))?;
    let has_more = v
        .get("hasMore")
        .or_else(|| v.get("has_more"))
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let arr = v
        .get("results")
        .or_else(|| v.get("posts"))
        .or_else(|| v.get("items"))
        .and_then(|x| x.as_array())
        .or_else(|| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut needs_bodies = false;
    let mut posts = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(id) = item.get("id").and_then(|x| x.as_str()).map(str::to_string) else {
            continue;
        };
        let title = item.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let author = item.get("author").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let subreddit = item.get("subreddit").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let score = item.get("score").and_then(|x| x.as_i64()).unwrap_or(0);
        let created_utc = item
            .get("created_unix")
            .or_else(|| item.get("created_utc"))
            .or_else(|| item.get("createdUtc"))
            .and_then(|x| x.as_i64())
            .unwrap_or(0);
        let url = item.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let selftext = item.get("selftext").and_then(|x| x.as_str()).unwrap_or("").to_string();

        let (resolved_host, resolved_audio_url) = if let Some(audio_arr) =
            item.get("audio").and_then(|x| x.as_array())
        {
            audio_arr
                .first()
                .and_then(|entry| {
                    let au = entry.get("url").and_then(|x| x.as_str())?;
                    let host = entry
                        .get("host")
                        .and_then(|x| x.as_str())
                        .map(AudioHost::from_label)
                        .unwrap_or_else(|| AudioLinks::host_of(au));
                    Some((Some(host), Some(au.to_string())))
                })
                .unwrap_or((None, None))
        } else if let Some(au) = item.get("audio_url").and_then(|x| x.as_str()) {
            (Some(AudioLinks::host_of(au)), Some(au.to_string()))
        } else {
            if url.is_empty() && selftext.is_empty() {
                needs_bodies = true;
            }
            (None, None)
        };

        posts.push(RawPost {
            id,
            title,
            author,
            subreddit,
            score,
            created_utc,
            url,
            selftext,
            resolved_host,
            resolved_audio_url,
        });
    }
    Ok((posts, has_more, needs_bodies))
}

fn parse_tag_suggestions(body: &str) -> Result<Vec<TagSuggestion>, ApiError> {
    let v: Value = serde_json::from_str(body).map_err(|e| ApiError::Parse(e.to_string()))?;
    let arr = v
        .get("tags")
        .or_else(|| v.get("results"))
        .and_then(|x| x.as_array())
        .or_else(|| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for item in arr {
        if let Some(s) = item.as_str() {
            out.push(TagSuggestion { tag: s.to_string(), count: 0 });
        } else if let Some(tag) = item.get("tag").or_else(|| item.get("name")).and_then(|x| x.as_str()) {
            let count = item.get("count").and_then(|x| x.as_i64()).unwrap_or(0);
            out.push(TagSuggestion { tag: tag.to_string(), count });
        }
    }
    Ok(out)
}

fn parse_author_suggestions(body: &str) -> Result<Vec<AuthorSuggestion>, ApiError> {
    let v: Value = serde_json::from_str(body).map_err(|e| ApiError::Parse(e.to_string()))?;
    let arr = v
        .get("authors")
        .or_else(|| v.get("results"))
        .and_then(|x| x.as_array())
        .or_else(|| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for item in arr {
        if let Some(s) = item.as_str() {
            out.push(AuthorSuggestion { author: s.to_string(), count: 0 });
        } else if let Some(author) = item.get("author").or_else(|| item.get("name")).and_then(|x| x.as_str()) {
            let count = item.get("count").and_then(|x| x.as_i64()).unwrap_or(0);
            out.push(AuthorSuggestion { author: author.to_string(), count });
        }
    }
    Ok(out)
}
