use crate::data::{SyncStatus, UpdaterState};
use crate::formatting::now_epoch_seconds;
use crate::model::{AppTheme, AudioHost, SearchRequest, Track};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavigationTab {
    #[default]
    Home,
    Library,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySubTab {
    #[default]
    History,
    Saved,
    Downloads,
}

#[derive(Debug, Clone, Default)]
pub struct PlaybackProgress {
    pub position_ms: i64,
    pub duration_ms: i64,
    pub buffered_ms: i64,
}

impl PlaybackProgress {
    pub fn fraction(&self) -> f32 {
        if self.duration_ms <= 0 {
            0.0
        } else {
            (self.position_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PlayerUiState {
    pub current_track: Option<Track>,
    pub is_playing: bool,
    pub is_loading: bool,
    pub error: Option<String>,
    pub queue: Vec<Track>,
    pub queue_index: usize,
}

#[derive(Debug, Clone, Default)]
pub struct SearchDraft {
    pub text: String,
    pub include_tags: String,
    pub exclude_tags: String,
    pub authors: String,
    pub sort: String,
    pub window: String,
    pub hosts: Vec<String>,
    pub exclude_hosts: Vec<String>,
}

impl SearchDraft {
    pub fn from_state(state: &AppUiState) -> Self {
        Self {
            text: state.query.clone(),
            include_tags: state.include_tags.join(", "),
            exclude_tags: state.exclude_tags.join(", "),
            authors: state.authors.join(", "),
            sort: state.sort.clone(),
            window: state.window.clone(),
            hosts: state.hosts.clone(),
            exclude_hosts: state.exclude_hosts.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UiMessage {
    pub text: String,
    pub is_error: bool,
}

/// Complete UI state matching `AppUiState.kt`.
#[derive(Debug, Clone)]
pub struct AppUiState {
    pub tracks: Vec<Track>,
    pub is_loading: bool,
    pub is_loading_more: bool,
    pub is_refreshing: bool,
    pub error: Option<String>,
    pub has_more: bool,
    pub page: usize,
    pub saved: Vec<Track>,
    pub history: Vec<Track>,
    pub downloads: Vec<Track>,
    pub downloading_ids: HashSet<String>,
    pub download_progress: std::collections::HashMap<String, f32>,
    pub player: PlayerUiState,
    pub progress: PlaybackProgress,
    pub query: String,
    pub include_tags: Vec<String>,
    pub exclude_tags: Vec<String>,
    pub sort: String,
    pub window: String,
    pub hosts: Vec<String>,
    pub exclude_hosts: Vec<String>,
    pub authors: Vec<String>,
    pub blocked_tags: Vec<String>,
    pub download_folder_label: String,
    pub hotaudio_connected: bool,
    pub audiochan_connected: bool,
    pub media_session_service_enabled: bool,
    pub inverse_desktop_scroll: bool,
    pub theme: AppTheme,
    pub sync_status: SyncStatus,
    pub similar_source_track: Option<Track>,
    pub can_go_back: bool,
    pub updater: UpdaterState,
    pub message: Option<UiMessage>,
}

impl Default for AppUiState {
    fn default() -> Self {
        Self {
            tracks: Vec::new(),
            is_loading: true,
            is_loading_more: false,
            is_refreshing: false,
            error: None,
            has_more: false,
            page: 0,
            saved: Vec::new(),
            history: Vec::new(),
            downloads: Vec::new(),
            downloading_ids: HashSet::new(),
            download_progress: std::collections::HashMap::new(),
            player: PlayerUiState::default(),
            progress: PlaybackProgress::default(),
            query: String::new(),
            include_tags: Vec::new(),
            exclude_tags: Vec::new(),
            sort: "top".to_string(),
            window: "week".to_string(),
            hosts: Vec::new(),
            exclude_hosts: Vec::new(),
            authors: Vec::new(),
            blocked_tags: Vec::new(),
            download_folder_label: "App storage (Music/Dawngasm)".to_string(),
            hotaudio_connected: false,
            audiochan_connected: false,
            media_session_service_enabled: true,
            inverse_desktop_scroll: false,
            theme: AppTheme::Pink,
            sync_status: SyncStatus::default(),
            similar_source_track: None,
            can_go_back: false,
            updater: UpdaterState::default(),
            message: None,
        }
    }
}

impl AppUiState {
    pub fn is_saved(&self, id: &str) -> bool {
        self.saved.iter().any(|t| t.id == id)
    }

    pub fn is_downloaded(&self, id: &str) -> bool {
        self.downloads.iter().any(|t| t.id == id)
    }

    pub fn is_downloading(&self, id: &str) -> bool {
        self.downloading_ids.contains(id)
    }

    pub fn is_similar_mode(&self) -> bool {
        self.similar_source_track.is_some()
    }

    pub fn search_request(&self) -> SearchRequest {
        SearchRequest {
            text: self.query.clone(),
            include_tags: self.include_tags.clone(),
            exclude_tags: self.exclude_tags.clone(),
            sort: self.sort.clone(),
            window: self.window.clone(),
            hosts: self.hosts.clone(),
            exclude_hosts: self.exclude_hosts.clone(),
            authors: self.authors.clone(),
        }
    }

    pub fn search_summary(&self) -> String {
        if let Some(ref src) = self.similar_source_track {
            return format!("Similar to: {}", src.title);
        }
        let req = self.search_request();
        let q = req.summary();
        if q.is_empty() {
            String::new()
        } else {
            format!("{q} · {}", req.filters_label())
        }
    }

    /// Populates realistic sample tracks matching `SampleData.kt` for instant
    /// startup preview / offline mode before the first API page arrives.
    pub fn sample() -> Self {
        let now = now_epoch_seconds();
        let tracks = vec![
            Track {
                id: "1".into(),
                title: "[F4M] A very long, warm and slightly ridiculous title that wraps onto a second line".into(),
                author: "LateNightAudio".into(),
                host: AudioHost::Soundgasm,
                page_url: "https://soundgasm.net/u/LateNightAudio/sample".into(),
                subreddit: "gonewildaudio".into(),
                score: 12_400,
                created_utc: now - 7_200,
                local_uri: None,
            },
            Track {
                id: "2".into(),
                title: "[M4F] Quiet rain and a slow story".into(),
                author: "SleepyVibes".into(),
                host: AudioHost::Whyp,
                page_url: "https://whyp.it/tracks/sample".into(),
                subreddit: "gonewildaudio".into(),
                score: 840,
                created_utc: now - 86_400,
                local_uri: None,
            },
            Track {
                id: "3".into(),
                title: "[FF4M] Two voices, one long afternoon".into(),
                author: "AuraSphere".into(),
                host: AudioHost::Audiochan,
                page_url: "https://audiochan.com/a/sample".into(),
                subreddit: "gonewildaudio".into(),
                score: 3_100,
                created_utc: now - 172_800,
                local_uri: None,
            },
            Track {
                id: "4".into(),
                title: "[F4A] [Comfort] [Rain] Late night coffee shop talk before closing".into(),
                author: "VelvetStatic".into(),
                host: AudioHost::Soundgasm,
                page_url: "https://soundgasm.net/u/VelvetStatic/sample".into(),
                subreddit: "gonewildaudio".into(),
                score: 2_310,
                created_utc: now - 259_200,
                local_uri: None,
            },
            Track {
                id: "5".into(),
                title: "[M4A] [Gentle] [Whispered] Reading poems until you drift off".into(),
                author: "EchoDrift".into(),
                host: AudioHost::Hotaudio,
                page_url: "https://hotaudio.net/u/EchoDrift/sample".into(),
                subreddit: "gonewildaudio".into(),
                score: 645,
                created_utc: now - 345_600,
                local_uri: None,
            },
        ];
        Self {
            is_loading: false,
            saved: vec![tracks[1].clone()],
            history: tracks.clone(),
            downloads: vec![tracks[2].clone()],
            player: PlayerUiState {
                current_track: Some(tracks[0].clone()),
                is_playing: true,
                is_loading: false,
                error: None,
                queue: tracks.clone(),
                queue_index: 0,
            },
            progress: PlaybackProgress {
                position_ms: 92_000,
                duration_ms: 615_000,
                buffered_ms: 210_000,
            },
            blocked_tags: vec!["incest".into()],
            hotaudio_connected: true,
            audiochan_connected: false,
            tracks,
            ..Default::default()
        }
    }
}
