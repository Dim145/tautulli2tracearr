use serde_json::{Value, json};

use crate::tautulli::envelope::datatables;
use crate::tracearr::types::{HistoryEntry, PaginatedResponse};

use super::{ms_to_seconds, parse_iso_to_epoch, transcode_decision};

pub fn map_history(resp: &PaginatedResponse<HistoryEntry>, draw: u64) -> Value {
    let rows: Vec<Value> = resp.data.iter().enumerate().map(|(i, h)| map_row(h, i)).collect();
    let total = resp.meta.as_ref().map(|m| m.total).unwrap_or(rows.len() as u64);

    let total_duration_secs: i64 = resp
        .data
        .iter()
        .filter_map(|h| h.duration_ms)
        .map(|ms| ms / 1000)
        .sum();

    let extras = json!({
        "total_duration": format_duration(total_duration_secs),
        "filter_duration": format_duration(total_duration_secs),
    });

    datatables(Value::Array(rows), total, total, draw, Some(extras))
}

fn map_row(h: &HistoryEntry, idx: usize) -> Value {
    let started = parse_iso_to_epoch(h.started_at.as_deref()).unwrap_or(0);
    let stopped = parse_iso_to_epoch(h.stopped_at.as_deref()).unwrap_or(0);
    let duration_secs = ms_to_seconds(h.duration_ms).unwrap_or(0);
    let total_duration_secs = ms_to_seconds(h.total_duration_ms.or(h.duration_ms)).unwrap_or(0);
    let percent = match (h.progress_ms, h.total_duration_ms.or(h.duration_ms)) {
        (Some(p), Some(d)) if d > 0 => ((p as f64 / d as f64) * 100.0).round() as i64,
        _ => 0,
    };
    let decision = transcode_decision(h.is_transcode, h.video_decision.as_deref());

    let full_title = match (&h.show_title, &h.media_title) {
        (Some(s), Some(m)) if !s.is_empty() && s != m => format!("{s} - {m}"),
        _ => h.media_title.clone().unwrap_or_default(),
    };

    json!({
        "row_id": idx as i64 + 1,
        "reference_id": idx as i64 + 1,
        "id": h.id,
        "date": started,
        "started": started,
        "stopped": stopped,

        "user_id": 0,
        "user": h.user.as_ref().and_then(|u| u.username.clone()).unwrap_or_default(),
        "username": h.user.as_ref().and_then(|u| u.username.clone()).unwrap_or_default(),
        "friendly_name": h.user.as_ref().and_then(|u| u.username.clone()).unwrap_or_default(),
        "user_thumb": h.user.as_ref().and_then(|u| u.thumb_url.clone()).unwrap_or_default(),

        "rating_key": h.id,
        "parent_rating_key": "",
        "grandparent_rating_key": "",
        "title": h.media_title.clone().unwrap_or_default(),
        "full_title": full_title,
        "grandparent_title": h.show_title.clone().unwrap_or_default(),
        "parent_title": "",
        "original_title": "",
        "year": h.year.unwrap_or(0),

        "media_type": h.media_type.clone().unwrap_or_default(),
        "thumb": h.thumb_path.clone().unwrap_or_default(),
        "parent_thumb": "",
        "grandparent_thumb": "",
        "poster_url": h.poster_url.clone().unwrap_or_default(),

        "platform": h.platform.clone().unwrap_or_default(),
        "product": h.player.clone().unwrap_or_default(),
        "player": h.player.clone().unwrap_or_default(),
        "device": h.device.clone().unwrap_or_default(),
        "ip_address": "",
        "location": "lan",
        "secure": 1,
        "relayed": 0,

        "transcode_decision": decision,
        "video_decision": decision,
        "audio_decision": decision,

        "duration": duration_secs,
        "play_duration": duration_secs,
        "total_duration": total_duration_secs,
        "percent_complete": percent,
        "watched_status": match h.watched { Some(true) => 1, _ => 0 },

        "paused_counter": 0,
        "live": 0,
        "channel_stream": 0,
        "group_count": h.segment_count.unwrap_or(1),
        "group_ids": "",
        "state": h.state.clone().unwrap_or_default(),

        "_tracearr_server_id": h.server_id.clone().unwrap_or_default(),
        "_tracearr_server_name": h.server_name.clone().unwrap_or_default(),
    })
}

fn format_duration(total_secs: i64) -> String {
    let days = total_secs / 86_400;
    let hours = (total_secs % 86_400) / 3600;
    let mins = (total_secs % 3600) / 60;
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days} day{}", if days > 1 { "s" } else { "" }));
    }
    if hours > 0 {
        parts.push(format!("{hours} hr{}", if hours > 1 { "s" } else { "" }));
    }
    if mins > 0 || parts.is_empty() {
        parts.push(format!("{mins} min{}", if mins > 1 { "s" } else { "" }));
    }
    parts.join(" ")
}
