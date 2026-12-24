//! Pure-Rust core for Dawngasm.
//!
//! Contains domain models, Discord-style search syntax parser, audio link
//! extractor, multi-host audio URL resolver, streaming track downloader,
//! byte-compatible `DAWNGASM-ENC-V1:` E2E encrypted backup crypto, CRDT sync
//! engine (GitHub Gist & WebDAV), GitHub Releases updater, HTTP index client,
//! persistence, and the UI-agnostic state model shared across Windows, Linux,
//! macOS, iOS, and Android.

pub mod api;
pub mod crypto;
pub mod data;
pub mod downloader;
pub mod formatting;
pub mod model;
pub mod resolver;
pub mod state;
pub mod sync;
pub mod updater;

pub use api::{ApiError, DawngasmApi, SearchPage};
pub use crypto::{BackupCrypto, BackupCryptoError, BackupEnvelopeHeader, BackupKdfParams};
pub use data::{AppPreferences, SyncBackendType, SyncStatus, UpdaterState};
pub use downloader::{default_download_dir, download_resolved_audio, sanitize_filename, DownloadError};
pub use formatting::{compact_score, format_duration, relative_time};
pub use model::{
    AppTheme, AudioHost, AudioLinks, AuthorSuggestion, SearchRequest, SearchSuggestion,
    SearchSyntax, TagSuggestion, Track,
};
pub use resolver::{AudioResolver, ClearanceCredentials, ResolveError, ResolvedAudio};
pub use state::{
    AppUiState, LibrarySubTab, NavigationTab, PlaybackProgress, PlayerUiState, SearchDraft,
    UiMessage,
};
pub use sync::{DawngasmBackup, SyncError, SyncRemoteClient};
pub use updater::{check_latest_release, is_newer_version, UpdateError, UpdateInfo};
