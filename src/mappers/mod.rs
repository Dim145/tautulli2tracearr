pub mod activity;
pub mod history;
pub mod home_stats;
pub mod libraries;
pub mod recently_added;
pub mod server;
pub mod streams;
pub mod users;

pub(crate) fn parse_iso_to_epoch(iso: Option<&str>) -> Option<i64> {
    iso.and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.timestamp())
}

pub(crate) fn ms_to_seconds(ms: Option<i64>) -> Option<i64> {
    ms.map(|v| v / 1000)
}

pub(crate) fn progress_percent(progress_ms: Option<i64>, duration_ms: Option<i64>) -> i64 {
    match (progress_ms, duration_ms) {
        (Some(p), Some(d)) if d > 0 => ((p as f64 / d as f64) * 100.0).round() as i64,
        _ => 0,
    }
}

pub(crate) fn map_state(state: Option<&str>) -> &'static str {
    match state.unwrap_or("").to_ascii_lowercase().as_str() {
        "paused" => "paused",
        "buffering" => "buffering",
        "stopped" => "stopped",
        _ => "playing",
    }
}

pub(crate) fn transcode_decision(is_transcode: Option<bool>, decision: Option<&str>) -> &'static str {
    if is_transcode == Some(true) {
        "transcode"
    } else {
        match decision.unwrap_or("").to_ascii_lowercase().as_str() {
            "copy" | "directstream" | "direct stream" => "copy",
            _ => "direct play",
        }
    }
}

