use serde_json::{Value, json};

use crate::tracearr::types::{Stream, StreamsResponse};

use super::{map_state, ms_to_seconds, progress_percent, transcode_decision};

/// Build `data` payload that mimics Tautulli's `get_activity` response.
pub fn map_streams(resp: &StreamsResponse) -> Value {
    let sessions: Vec<Value> = resp.data.iter().map(map_session).collect();

    let stream_count = resp
        .summary
        .as_ref()
        .map(|s| s.total)
        .unwrap_or(sessions.len() as u64);
    let direct_play = resp.summary.as_ref().map(|s| s.direct_plays).unwrap_or(0);
    let direct_stream = resp.summary.as_ref().map(|s| s.direct_streams).unwrap_or(0);
    let transcode = resp.summary.as_ref().map(|s| s.transcodes).unwrap_or(0);

    let total_bandwidth: i64 = resp
        .data
        .iter()
        .filter_map(|s| s.bitrate)
        .sum();

    json!({
        "stream_count": stream_count.to_string(),
        "stream_count_direct_play": direct_play,
        "stream_count_direct_stream": direct_stream,
        "stream_count_transcode": transcode,
        "total_bandwidth": total_bandwidth,
        "lan_bandwidth": total_bandwidth,
        "wan_bandwidth": 0,
        "sessions": sessions,
    })
}

fn map_session(s: &Stream) -> Value {
    let progress_pct = progress_percent(s.progress_ms, s.duration_ms);
    let stream_decision = transcode_decision(s.is_transcode, s.video_decision.as_deref());
    let media_type = s.media_type.clone().unwrap_or_default();

    let title = s
        .media_title
        .clone()
        .or_else(|| s.show_title.clone())
        .unwrap_or_default();

    let full_title = match (&s.show_title, &s.media_title) {
        (Some(show), Some(media)) if !show.is_empty() && show != media => {
            format!("{show} - {media}")
        }
        _ => title.clone(),
    };

    json!({
        "session_key": s.id,
        "session_id": s.id,

        "user": s.username.clone().unwrap_or_default(),
        "username": s.username.clone().unwrap_or_default(),
        "friendly_name": s.username.clone().unwrap_or_default(),
        "user_id": 0,
        "user_thumb": s.user_thumb.clone().unwrap_or_default(),
        "email": "",

        "media_type": media_type,
        "title": title,
        "full_title": full_title,
        "grandparent_title": s.show_title.clone().unwrap_or_default(),
        "parent_title": "",
        "year": s.year.unwrap_or(0),

        "rating_key": s.id,
        "parent_rating_key": "",
        "grandparent_rating_key": "",

        "thumb": s.thumb_path.clone().unwrap_or_default(),
        "parent_thumb": "",
        "grandparent_thumb": "",
        "art": "",
        "poster_url": s.poster_url.clone().unwrap_or_default(),

        "state": map_state(s.state.as_deref()),
        "progress_percent": progress_pct.to_string(),
        "view_offset": s.progress_ms.unwrap_or(0).to_string(),
        "duration": s.duration_ms.unwrap_or(0).to_string(),

        "platform": s.platform.clone().unwrap_or_default(),
        "platform_name": s.platform.clone().unwrap_or_default(),
        "product": s.player.clone().unwrap_or_default(),
        "player": s.player.clone().unwrap_or_default(),
        "device": s.device.clone().unwrap_or_default(),

        "ip_address": "",
        "ip_address_public": "",
        "location": "lan",
        "secure": "1",
        "relayed": 0,

        "bandwidth": s.bitrate.unwrap_or(0).to_string(),
        "bitrate": s.bitrate.unwrap_or(0).to_string(),
        "stream_bitrate": s.bitrate.unwrap_or(0).to_string(),

        "video_codec": s.source_video_codec.clone().unwrap_or_default(),
        "audio_codec": s.source_audio_codec.clone().unwrap_or_default(),
        "video_resolution": s.resolution.clone().unwrap_or_default(),
        "stream_video_codec": s.source_video_codec.clone().unwrap_or_default(),
        "stream_audio_codec": s.source_audio_codec.clone().unwrap_or_default(),
        "stream_video_resolution": s.resolution.clone().unwrap_or_default(),
        "audio_channels": s.source_audio_channels.unwrap_or(0).to_string(),
        "audio_channel_layout": s.audio_channels_display.clone().unwrap_or_default(),

        "width": s.source_video_width.unwrap_or(0),
        "height": s.source_video_height.unwrap_or(0),
        "container": "",

        "transcode_decision": stream_decision,
        "video_decision": stream_decision,
        "audio_decision": stream_decision,
        "stream_decision": stream_decision,
        "transcode_container": "",
        "transcode_protocol": "",
        "transcode_throttled": 0,
        "transcode_progress": 0,
        "transcode_speed": "",
        "transcode_video_codec": "",
        "transcode_audio_codec": "",
        "transcode_audio_channels": "",
        "transcode_width": "",
        "transcode_height": "",
        "synced_version": 0,
        "live": 0,
        "channel_stream": 0,

        "started": ms_to_seconds_or_iso(s.started_at.as_deref()).unwrap_or(0),
        "stopped": 0,
        "paused_counter": 0,

        // Free-form pass-through of any Tracearr-specific extras
        "_tracearr_server_id": s.server_id.clone().unwrap_or_default(),
        "_tracearr_server_name": s.server_name.clone().unwrap_or_default(),
    })
}

fn ms_to_seconds_or_iso(started_at: Option<&str>) -> Option<i64> {
    if let Some(epoch) = super::parse_iso_to_epoch(started_at) {
        return Some(epoch);
    }
    ms_to_seconds(None)
}
