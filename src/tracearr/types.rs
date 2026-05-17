#![allow(dead_code)]
//! Full-schema deserialization structs mirroring Tracearr's `/api/v1/public` responses.
//! Some fields are kept even when unused by current mappers so adding new ones later is cheap.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct Health {
    pub status: String,
    pub version: Option<String>,
    pub timestamp: Option<String>,
    #[serde(default)]
    pub servers: Vec<HealthServer>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HealthServer {
    pub id: String,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub online: bool,
    #[serde(rename = "activeStreams", default)]
    pub active_streams: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StreamsResponse {
    #[serde(default)]
    pub data: Vec<Stream>,
    pub summary: Option<StreamsSummary>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StreamsSummary {
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub transcodes: u64,
    #[serde(rename = "directStreams", default)]
    pub direct_streams: u64,
    #[serde(rename = "directPlays", default)]
    pub direct_plays: u64,
    #[serde(rename = "totalBitrate")]
    pub total_bitrate: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stream {
    pub id: String,
    #[serde(default)]
    pub server_id: Option<String>,
    #[serde(default)]
    pub server_name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub user_thumb: Option<String>,
    #[serde(default)]
    pub user_avatar_url: Option<String>,
    #[serde(default)]
    pub media_title: Option<String>,
    #[serde(default)]
    pub media_type: Option<String>,
    #[serde(default)]
    pub show_title: Option<String>,
    #[serde(default)]
    pub season_number: Option<i64>,
    #[serde(default)]
    pub episode_number: Option<i64>,
    #[serde(default)]
    pub year: Option<i64>,
    #[serde(default)]
    pub thumb_path: Option<String>,
    #[serde(default)]
    pub poster_url: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<i64>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub progress_ms: Option<i64>,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub is_transcode: Option<bool>,
    #[serde(default)]
    pub video_decision: Option<String>,
    #[serde(default)]
    pub audio_decision: Option<String>,
    #[serde(default)]
    pub bitrate: Option<i64>,
    #[serde(default)]
    pub source_video_codec: Option<String>,
    #[serde(default)]
    pub source_audio_codec: Option<String>,
    #[serde(default)]
    pub source_video_width: Option<i64>,
    #[serde(default)]
    pub source_video_height: Option<i64>,
    #[serde(default)]
    pub source_audio_channels: Option<i64>,
    #[serde(default)]
    pub resolution: Option<String>,
    #[serde(default)]
    pub source_video_codec_display: Option<String>,
    #[serde(default)]
    pub audio_channels_display: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub player: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    /// Stash anything Tracearr decides to add later.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginatedResponse<T> {
    #[serde(default = "Vec::new")]
    pub data: Vec<T>,
    pub meta: Option<PaginationMeta>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginationMeta {
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub page: u64,
    #[serde(rename = "pageSize", default)]
    pub page_size: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    #[serde(default)]
    pub server_id: Option<String>,
    #[serde(default)]
    pub server_name: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub media_title: Option<String>,
    #[serde(default)]
    pub media_type: Option<String>,
    #[serde(default)]
    pub show_title: Option<String>,
    #[serde(default)]
    pub year: Option<i64>,
    #[serde(default)]
    pub thumb_path: Option<String>,
    #[serde(default)]
    pub poster_url: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<i64>,
    #[serde(default)]
    pub progress_ms: Option<i64>,
    #[serde(default)]
    pub total_duration_ms: Option<i64>,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub stopped_at: Option<String>,
    #[serde(default)]
    pub watched: Option<bool>,
    #[serde(default)]
    pub segment_count: Option<i64>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub player: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default)]
    pub is_transcode: Option<bool>,
    #[serde(default)]
    pub video_decision: Option<String>,
    #[serde(default)]
    pub bitrate: Option<i64>,
    pub user: Option<HistoryUser>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryUser {
    pub id: Option<String>,
    pub username: Option<String>,
    pub thumb_url: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TracearrUser {
    pub id: String,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub thumb_url: Option<String>,
    pub avatar_url: Option<String>,
    pub role: Option<String>,
    pub trust_score: Option<i64>,
    pub total_violations: Option<i64>,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub last_activity_at: Option<String>,
    pub session_count: Option<i64>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityResponse {
    pub period: Option<String>,
    #[serde(default)]
    pub plays: Vec<ActivityPlayPoint>,
    #[serde(default, rename = "byDayOfWeek")]
    pub by_day_of_week: Vec<ActivityDay>,
    #[serde(default, rename = "byHourOfDay")]
    pub by_hour_of_day: Vec<ActivityHour>,
    #[serde(default)]
    pub platforms: Vec<ActivityPlatform>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityPlayPoint {
    pub date: String,
    #[serde(default)]
    pub count: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityDay {
    pub day: u8,
    pub name: String,
    #[serde(default)]
    pub count: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityHour {
    pub hour: u8,
    #[serde(default)]
    pub count: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityPlatform {
    pub platform: String,
    #[serde(default)]
    pub count: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TerminateRequest<'a> {
    pub reason: &'a str,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminateResponse {
    pub success: bool,
    pub session_id: Option<String>,
    pub message: Option<String>,
}
