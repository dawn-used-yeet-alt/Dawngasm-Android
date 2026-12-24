//! Streaming HTTP track downloader with progress reporting and cancellation.
//! Mirrors `TrackDownloader.kt` and `FileSaver.kt`.

use crate::model::Track;
use crate::resolver::ResolvedAudio;
use directories::UserDirs;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("Download cancelled")]
    Cancelled,
    #[error("Network error: {0}")]
    Network(String),
    #[error("IO error: {0}")]
    Io(String),
}

pub fn default_download_dir() -> PathBuf {
    if let Some(dirs) = UserDirs::new() {
        if let Some(audio) = dirs.audio_dir() {
            return audio.join("Dawngasm");
        }
        if let Some(dl) = dirs.download_dir() {
            return dl.join("Dawngasm");
        }
        return dirs.home_dir().join("Music").join("Dawngasm");
    }
    PathBuf::from("DawngasmDownloads")
}

pub fn sanitize_filename(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    let capped: String = trimmed.chars().take(120).collect();
    if capped.is_empty() {
        "dawngasm-audio".to_string()
    } else {
        capped
    }
}

pub fn target_path_for(dir: &Path, track: &Track, extension: &str) -> PathBuf {
    let stem = format!("{} - {}", sanitize_filename(&track.author), sanitize_filename(&track.title));
    let ext = extension.trim_start_matches('.');
    dir.join(format!("{stem}.{ext}"))
}

pub fn download_resolved_audio(
    track: &Track,
    resolved: &ResolvedAudio,
    dest_dir: &Path,
    cancel: Arc<AtomicBool>,
    mut on_progress: impl FnMut(f32),
) -> Result<PathBuf, DownloadError> {
    fs::create_dir_all(dest_dir).map_err(|e| DownloadError::Io(e.to_string()))?;
    let dest_path = target_path_for(dest_dir, track, &resolved.extension);
    let tmp_path = dest_path.with_extension(format!("{}.part", resolved.extension));

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(60))
        .build();
    let mut req = agent.get(&resolved.url);
    for (k, v) in &resolved.headers {
        req = req.set(k, v);
    }

    let resp = req
        .call()
        .map_err(|e| DownloadError::Network(e.to_string()))?;
    let total_bytes = resp
        .header("Content-Length")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n > 0);

    let mut reader = resp.into_reader();
    let mut file = File::create(&tmp_path).map_err(|e| DownloadError::Io(e.to_string()))?;
    let mut buf = [0u8; 32 * 1024];
    let mut written: u64 = 0;

    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(file);
            let _ = fs::remove_file(&tmp_path);
            return Err(DownloadError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| DownloadError::Network(e.to_string()))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| DownloadError::Io(e.to_string()))?;
        written += n as u64;
        if let Some(total) = total_bytes {
            on_progress((written as f32 / total as f32).clamp(0.0, 1.0));
        }
    }

    file.flush().map_err(|e| DownloadError::Io(e.to_string()))?;
    drop(file);
    fs::rename(&tmp_path, &dest_path).map_err(|e| DownloadError::Io(e.to_string()))?;
    on_progress(1.0);
    Ok(dest_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_unsafe_filename_chars() {
        assert_eq!(sanitize_filename("[F4M] Rain / Thunder: Part 1?"), "[F4M] Rain _ Thunder_ Part 1_");
        assert_eq!(sanitize_filename("..."), "dawngasm-audio");
    }
}
