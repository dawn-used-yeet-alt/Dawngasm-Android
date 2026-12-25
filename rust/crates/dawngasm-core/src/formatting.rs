use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_epoch_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn now_epoch_seconds() -> i64 {
    now_epoch_millis() / 1000
}

pub fn format_duration(ms: i64) -> String {
    let total_seconds = (ms.max(0)) / 1000;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub fn compact_score(score: i64) -> String {
    if score >= 1_000_000 {
        let s = format!("{:.1}", score as f64 / 1_000_000.0);
        format!("{}M", s.strip_suffix(".0").unwrap_or(&s))
    } else if score >= 1_000 {
        let s = format!("{:.1}", score as f64 / 1_000.0);
        format!("{}k", s.strip_suffix(".0").unwrap_or(&s))
    } else {
        score.to_string()
    }
}

pub fn relative_time(created_utc: i64, now_seconds: i64) -> String {
    if created_utc <= 0 {
        return String::new();
    }
    let delta = (now_seconds - created_utc).max(0);
    if delta < 60 {
        "just now".to_string()
    } else if delta < 3_600 {
        format!("{}m ago", delta / 60)
    } else if delta < 86_400 {
        format!("{}h ago", delta / 3_600)
    } else if delta < 604_800 {
        format!("{}d ago", delta / 86_400)
    } else if delta < 2_592_000 {
        format!("{}w ago", delta / 604_800)
    } else if delta < 31_536_000 {
        format!("{}mo ago", delta / 2_592_000)
    } else {
        format!("{}y ago", delta / 31_536_000)
    }
}
