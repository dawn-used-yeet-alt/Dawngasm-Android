use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashSet;

/// Supported audio hosts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AudioHost {
    Soundgasm,
    Whyp,
    Audiochan,
    Hotaudio,
    #[default]
    Unknown,
}

impl AudioHost {
    pub fn label(self) -> &'static str {
        match self {
            AudioHost::Soundgasm => "soundgasm",
            AudioHost::Whyp => "whyp",
            AudioHost::Audiochan => "audiochan",
            AudioHost::Hotaudio => "hotaudio",
            AudioHost::Unknown => "audio",
        }
    }

    pub fn from_label(label: &str) -> Self {
        match label.trim().to_ascii_lowercase().as_str() {
            "soundgasm" => AudioHost::Soundgasm,
            "whyp" => AudioHost::Whyp,
            "audiochan" => AudioHost::Audiochan,
            "hotaudio" => AudioHost::Hotaudio,
            _ => AudioHost::Unknown,
        }
    }
}

impl Serialize for AudioHost {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

impl<'de> Deserialize<'de> for AudioHost {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(AudioHost::from_label(&s))
    }
}

/// Visual themes matching the existing Kotlin Multiplatform app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppTheme {
    #[default]
    Pink,
    Saikou,
}

impl AppTheme {
    pub const ALL: [AppTheme; 2] = [AppTheme::Pink, AppTheme::Saikou];

    pub fn id(self) -> &'static str {
        match self {
            AppTheme::Pink => "pink",
            AppTheme::Saikou => "saikou",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AppTheme::Pink => "Classic Pink",
            AppTheme::Saikou => "Saikou",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            AppTheme::Pink => "Material 3 pink palette following system light and dark mode.",
            AppTheme::Saikou => "Charcoal & hot pink with frosted topbars and highlighted tags.",
        }
    }

    pub fn from_id(id: Option<&str>) -> Self {
        match id {
            Some("saikou") => AppTheme::Saikou,
            _ => AppTheme::Pink,
        }
    }
}

/// A post from the Dawngasm index that resolves to one of the supported hosts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub title: String,
    pub author: String,
    pub host: AudioHost,
    pub page_url: String,
    #[serde(default)]
    pub subreddit: String,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub created_utc: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_uri: Option<String>,
}

impl Track {
    pub fn display_author(&self) -> &str {
        if self.author.is_empty() {
            "unknown"
        } else {
            &self.author
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagSuggestion {
    pub tag: String,
    #[serde(default)]
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorSuggestion {
    pub author: String,
    #[serde(default)]
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchSuggestion {
    pub token: String,
    pub title: String,
    pub subtitle: String,
}

/// One complete search request combining free text with structured filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub include_tags: Vec<String>,
    #[serde(default)]
    pub exclude_tags: Vec<String>,
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default = "default_window")]
    pub window: String,
    #[serde(default)]
    pub hosts: Vec<String>,
    #[serde(default)]
    pub exclude_hosts: Vec<String>,
    #[serde(default)]
    pub authors: Vec<String>,
}

fn default_sort() -> String {
    SearchSyntax::DEFAULT_SORT.to_string()
}

fn default_window() -> String {
    SearchSyntax::DEFAULT_WINDOW.to_string()
}

impl Default for SearchRequest {
    fn default() -> Self {
        Self {
            text: String::new(),
            include_tags: Vec::new(),
            exclude_tags: Vec::new(),
            sort: default_sort(),
            window: default_window(),
            hosts: Vec::new(),
            exclude_hosts: Vec::new(),
            authors: Vec::new(),
        }
    }
}

impl SearchRequest {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        let trimmed = self.text.trim();
        if !trimmed.is_empty() {
            parts.push(trimmed.to_string());
        }
        for t in &self.include_tags {
            parts.push(format!("[{t}]"));
        }
        for t in &self.exclude_tags {
            parts.push(format!("-[{t}]"));
        }
        for a in &self.authors {
            parts.push(format!("author:{a}"));
        }
        for h in &self.hosts {
            parts.push(format!("host:{h}"));
        }
        for h in &self.exclude_hosts {
            parts.push(format!("-host:{h}"));
        }
        parts.join(" ")
    }

    pub fn filters_label(&self) -> String {
        format!(
            "{} · {}",
            SearchSyntax::sort_label(&self.sort),
            SearchSyntax::window_label(&self.window)
        )
    }

    pub fn has_filters(&self) -> bool {
        !self.summary().is_empty()
            || self.sort != SearchSyntax::DEFAULT_SORT
            || self.window != SearchSyntax::DEFAULT_WINDOW
            || !self.hosts.is_empty()
            || !self.exclude_hosts.is_empty()
            || !self.authors.is_empty()
    }
}

/// Host detection and link normalization matching `AudioLinks.kt`.
pub struct AudioLinks;

static SOUNDGASM_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)https?://(?:www\.)?soundgasm\.net/u/[a-zA-Z0-9_%~.-]+/[a-zA-Z0-9_%~.-]+")
        .unwrap()
});
static WHYP_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r#"(?i)https?://(?:www\.)?whyp\.it/(?:tracks|t)/[a-zA-Z0-9_%~.-]+(?:/[a-zA-Z0-9_%~.-]+)?(?:\?[^"'\s<>)\]]*)?"#,
    )
    .unwrap()
});
static AUDIOCHAN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)https?://(?:www\.)?audiochan\.com/(?:embed/)?(?:a|s)/([a-zA-Z0-9_-]+)")
        .unwrap()
});
static HOTAUDIO_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r#"(?i)https?://(?:www\.)?hotaudio\.net/u/[a-zA-Z0-9_%~.-]+/[a-zA-Z0-9_%~.-]+(?:\?[^"'\s<>)\]]*)?"#,
    )
    .unwrap()
});
static TAG_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\[([^\]]{1,48})\]").unwrap());

impl AudioLinks {
    pub fn normalize(text: &str) -> String {
        let has_slash = text.contains('\\');
        let has_entity = text.contains('&');
        if !has_slash && !has_entity {
            return text.to_string();
        }
        let mut res = text.to_string();
        if has_slash {
            res = res
                .replace("\\u002F", "/")
                .replace("\\u002f", "/")
                .replace("\\/", "/")
                .replace("\\_", "_");
        }
        if has_entity {
            res = res
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&apos;", "'")
                .replace("&#x2F;", "/")
                .replace("&#x2f;", "/")
                .replace("&#47;", "/");
        }
        res
    }

    pub fn clean_url(url: &str) -> String {
        url.trim()
            .trim_end_matches(|c| matches!(c, ')' | ']' | '>' | '.' | ',' | ';' | '"' | '\''))
            .to_string()
    }

    pub fn find(post_url: &str, selftext: &str) -> Option<(AudioHost, String)> {
        let norm_url = Self::normalize(post_url);
        let norm_text = Self::normalize(selftext);
        let targets: Vec<&str> = [norm_url.as_str(), norm_text.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        let patterns: [&Lazy<Regex>; 4] = [&SOUNDGASM_RE, &WHYP_RE, &AUDIOCHAN_RE, &HOTAUDIO_RE];
        for pattern in patterns {
            for target in &targets {
                if let Some(m) = pattern.find(target) {
                    let cleaned = Self::clean_url(m.as_str());
                    return Some((Self::host_of(&cleaned), cleaned));
                }
            }
        }
        None
    }

    pub fn host_of(url: &str) -> AudioHost {
        let lower = url.to_ascii_lowercase();
        if lower.contains("soundgasm.net/u/") {
            AudioHost::Soundgasm
        } else if lower.contains("whyp.it/tracks/") || lower.contains("whyp.it/t/") {
            AudioHost::Whyp
        } else if lower.contains("audiochan.com/a/")
            || lower.contains("audiochan.com/embed/a/")
            || lower.contains("audiochan.com/s/")
            || lower.contains("audiochan.com/embed/s/")
        {
            AudioHost::Audiochan
        } else if lower.contains("hotaudio.net/u/") {
            AudioHost::Hotaudio
        } else {
            AudioHost::Unknown
        }
    }

    pub fn tags_in_title(title: &str) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for cap in TAG_RE.captures_iter(title) {
            let tag = cap[1].trim().to_ascii_lowercase();
            if !tag.is_empty() && seen.insert(tag.clone()) {
                out.push(tag);
                if out.len() >= 12 {
                    break;
                }
            }
        }
        out
    }
}

/// Discord-style search syntax parser matching `SearchSyntax.kt`.
pub struct SearchSyntax;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedSearch {
    pub text: String,
    pub sort: Option<String>,
    pub window: Option<String>,
    pub hosts: Vec<String>,
    pub exclude_hosts: Vec<String>,
    pub authors: Vec<String>,
}

static CUSTOM_WINDOW_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\d{1,5})d$").unwrap());

impl SearchSyntax {
    pub const DEFAULT_SORT: &'static str = "top";
    pub const DEFAULT_WINDOW: &'static str = "week";
    pub const SORTS: [&'static str; 3] = ["top", "new", "relevance"];
    pub const WINDOWS: [&'static str; 5] = ["day", "week", "month", "year", "all"];

    pub fn parse(input: &str) -> ParsedSearch {
        let mut out = ParsedSearch::default();
        let mut words_out = Vec::new();
        for word in input.split_whitespace() {
            let lower = word.to_ascii_lowercase();
            if let Some(val) = lower.strip_prefix("sort:") {
                if Self::SORTS.contains(&val) {
                    out.sort = Some(val.to_string());
                } else {
                    words_out.push(word);
                }
            } else if let Some(val) = lower.strip_prefix("top:") {
                if let Some(norm) = Self::normalize_window(val) {
                    out.window = Some(norm);
                } else {
                    words_out.push(word);
                }
            } else if let Some(val) = lower.strip_prefix("-host:") {
                let v = val.trim();
                if !v.is_empty() {
                    out.exclude_hosts.push(v.to_string());
                } else {
                    words_out.push(word);
                }
            } else if let Some(val) = lower.strip_prefix("host:") {
                let v = val.trim();
                if !v.is_empty() {
                    out.hosts.push(v.to_string());
                } else {
                    words_out.push(word);
                }
            } else if lower.starts_with("author:") {
                if let Some(v) = Self::normalize_author(&word[7..]) {
                    out.authors.push(v);
                } else {
                    words_out.push(word);
                }
            } else if lower.starts_with("by:") {
                if let Some(v) = Self::normalize_author(&word[3..]) {
                    out.authors.push(v);
                } else {
                    words_out.push(word);
                }
            } else {
                words_out.push(word);
            }
        }
        out.text = words_out.join(" ");
        out
    }

    pub fn normalize_window(raw: &str) -> Option<String> {
        let value = raw.trim().to_ascii_lowercase();
        if Self::WINDOWS.contains(&value.as_str()) {
            return Some(value);
        }
        let cap = CUSTOM_WINDOW_RE.captures(&value)?;
        let days: u32 = cap[1].parse().ok()?;
        if (1..=36_500).contains(&days) {
            Some(format!("{days}d"))
        } else {
            None
        }
    }

    pub fn window_label(window: &str) -> String {
        match window {
            "day" | "1d" => "Past day".to_string(),
            "week" | "7d" => "Past week".to_string(),
            "month" => "Past month".to_string(),
            "year" | "365d" => "Past year".to_string(),
            "all" => "All time".to_string(),
            other => {
                if let Some(days) = other
                    .strip_suffix('d')
                    .and_then(|s| s.parse::<u32>().ok())
                {
                    format!("Last {days} days")
                } else {
                    other.to_string()
                }
            }
        }
    }

    pub fn sort_label(sort: &str) -> &'static str {
        match sort {
            "new" => "New",
            "relevance" => "Relevance",
            _ => "Top",
        }
    }

    pub fn normalize_tag(raw: &str) -> Option<String> {
        let mut tag = raw.trim().trim_start_matches('-').trim();
        if tag.len() >= 2 && tag.starts_with('[') && tag.ends_with(']') {
            tag = tag[1..tag.len() - 1].trim();
        }
        let normalized = tag
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        if normalized.is_empty() {
            None
        } else {
            Some(normalized)
        }
    }

    pub fn parse_tag_list(raw: &str) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for part in raw.split(',') {
            if let Some(tag) = Self::normalize_tag(part) {
                if seen.insert(tag.clone()) {
                    out.push(tag);
                }
            }
        }
        out
    }

    pub fn normalize_author(raw: &str) -> Option<String> {
        let mut clean = raw.trim();
        if clean.len() >= 2 && clean[..2].eq_ignore_ascii_case("u/") {
            clean = clean[2..].trim();
        }
        if clean.is_empty() {
            None
        } else {
            Some(clean.to_string())
        }
    }

    pub fn parse_author_list(raw: &str) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for part in raw.split(',') {
            if let Some(author) = Self::normalize_author(part) {
                let key = author.to_ascii_lowercase();
                if seen.insert(key) {
                    out.push(author);
                }
            }
        }
        out
    }

    pub fn suggestions(input: &str) -> Vec<SearchSuggestion> {
        let active = input
            .split_whitespace()
            .last()
            .filter(|_| !input.ends_with(char::is_whitespace))
            .unwrap_or("")
            .to_ascii_lowercase();
        if active.is_empty() {
            return Vec::new();
        }
        if active == "top" || active.starts_with("top:") {
            let query = active.strip_prefix("top:").unwrap_or("");
            Self::window_suggestions()
                .into_iter()
                .filter(|s| {
                    query.is_empty() || s.token.strip_prefix("top:").unwrap_or("").starts_with(query)
                })
                .collect()
        } else if active == "sort" || active.starts_with("sort:") {
            let query = active.strip_prefix("sort:").unwrap_or("");
            Self::SORTS
                .iter()
                .filter(|s| query.is_empty() || s.starts_with(query))
                .map(|s| SearchSuggestion {
                    token: format!("sort:{s}"),
                    title: Self::sort_label(s).to_string(),
                    subtitle: format!("sort:{s}"),
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn window_suggestions() -> Vec<SearchSuggestion> {
        vec![
            SearchSuggestion { token: "top:day".into(), title: "Past day".into(), subtitle: "top:day".into() },
            SearchSuggestion { token: "top:week".into(), title: "Past week".into(), subtitle: "top:week".into() },
            SearchSuggestion { token: "top:month".into(), title: "Past month".into(), subtitle: "top:month".into() },
            SearchSuggestion { token: "top:year".into(), title: "Past year".into(), subtitle: "top:year".into() },
            SearchSuggestion { token: "top:all".into(), title: "All time".into(), subtitle: "top:all".into() },
            SearchSuggestion { token: "top:30d".into(), title: "Last 30 days".into(), subtitle: "top:30d".into() },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_syntax() {
        let parsed = SearchSyntax::parse("rain sort:new top:30d host:soundgasm -host:whyp author:u/Ivy_WildeVA");
        assert_eq!(parsed.text, "rain");
        assert_eq!(parsed.sort.as_deref(), Some("new"));
        assert_eq!(parsed.window.as_deref(), Some("30d"));
        assert_eq!(parsed.hosts, vec!["soundgasm"]);
        assert_eq!(parsed.exclude_hosts, vec!["whyp"]);
        assert_eq!(parsed.authors, vec!["Ivy_WildeVA"]);
    }

    #[test]
    fn finds_supported_audio_links() {
        let found = AudioLinks::find(
            "",
            r"Check this out: https:\/\/soundgasm.net\/u\/alice\/warm-rain).",
        );
        assert_eq!(
            found,
            Some((
                AudioHost::Soundgasm,
                "https://soundgasm.net/u/alice/warm-rain".to_string()
            ))
        );
    }

    #[test]
    fn extracts_bracketed_tags() {
        assert_eq!(
            AudioLinks::tags_in_title("[F4M] [Comfort] Rain [f4m]"),
            vec!["f4m", "comfort"]
        );
    }
}
