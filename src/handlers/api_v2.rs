use std::collections::HashMap;

use axum::Json;
use axum::extract::{Query, State};
use serde_json::{Value, json};

use crate::error::{AppError, AppResult};
use crate::mappers;
use crate::tautulli::envelope::{success_envelope, success_envelope_with_message};

use super::AppState;

type Params = HashMap<String, String>;

pub async fn handle(
    State(state): State<AppState>,
    Query(params): Query<Params>,
) -> AppResult<Json<Value>> {
    let apikey = params.get("apikey").map(String::as_str).unwrap_or_default();
    if apikey != state.config.tautulli_api_key {
        return Err(AppError::Unauthorized);
    }

    let cmd = params
        .get("cmd")
        .map(String::as_str)
        .ok_or(AppError::MissingParam("cmd"))?;

    let server_id = param(&params, "server_id").or_else(|| {
        state
            .tracearr
            .default_server_id()
            .map(str::to_string)
    });
    let draw = parse_u64(&params, "draw").unwrap_or(1);

    tracing::debug!(%cmd, "dispatching Tautulli command");

    let data: Value = match cmd {
        // --- Liveness / server identity ---------------------------------
        "status" => {
            let health = state.tracearr.health().await?;
            return Ok(Json(json!(mappers::server::map_status(&health))));
        }
        "get_server_identity" | "get_server_identity_lan" => {
            let health = state.tracearr.health().await?;
            mappers::server::map_server_identity(&health, server_id.as_deref())
        }
        "get_server_info" | "get_servers_info" | "get_server_friendly_name"
        | "get_server_pref" => {
            let health = state.tracearr.health().await?;
            mappers::server::map_server_info(&health, server_id.as_deref())
        }

        // --- Live activity ---------------------------------------------
        "get_activity" => {
            let resp = state.tracearr.streams(server_id.as_deref()).await?;
            mappers::streams::map_streams(&resp)
        }

        // --- History ---------------------------------------------------
        "get_history" => {
            let start = parse_u64(&params, "start").unwrap_or(0);
            let length = parse_u64(&params, "length").unwrap_or(25).clamp(1, 100);
            let page = start / length.max(1) + 1;
            let media_type = param(&params, "media_type");
            let resp = state
                .tracearr
                .history(page, length, server_id.as_deref(), None, media_type.as_deref())
                .await?;
            mappers::history::map_history(&resp, draw)
        }

        // --- Users -----------------------------------------------------
        "get_users" => {
            let resp = state.tracearr.users(1, 100, server_id.as_deref()).await?;
            mappers::users::map_users_flat(&resp)
        }
        "get_users_table" => {
            let start = parse_u64(&params, "start").unwrap_or(0);
            let length = parse_u64(&params, "length").unwrap_or(25).clamp(1, 100);
            let page = start / length.max(1) + 1;
            let resp = state
                .tracearr
                .users(page, length, server_id.as_deref())
                .await?;
            mappers::users::map_users_table(&resp, draw)
        }
        "get_user" | "get_user_names" => {
            let resp = state.tracearr.users(1, 100, server_id.as_deref()).await?;
            // `get_user_names` is the only one that expects a stripped-down array;
            // for the single `get_user` lookup we'd need an ID match — Tracearr's
            // user IDs are UUIDs, Tautulli sends a numeric we hashed ourselves,
            // so we just return the whole list and let clients filter.
            mappers::users::map_users_flat(&resp)
        }

        // --- Activity charts (best-effort) ------------------------------
        "get_plays_by_date" => {
            let period = period_from_time_range(param(&params, "time_range").as_deref());
            let resp = state
                .tracearr
                .activity(Some(period), server_id.as_deref())
                .await?;
            mappers::activity::map_plays_by_date(&resp)
        }
        "get_plays_by_dayofweek" => {
            let period = period_from_time_range(param(&params, "time_range").as_deref());
            let resp = state
                .tracearr
                .activity(Some(period), server_id.as_deref())
                .await?;
            mappers::activity::map_plays_by_day_of_week(&resp)
        }
        "get_plays_by_hourofday" => {
            let period = period_from_time_range(param(&params, "time_range").as_deref());
            let resp = state
                .tracearr
                .activity(Some(period), server_id.as_deref())
                .await?;
            mappers::activity::map_plays_by_hour_of_day(&resp)
        }
        "get_plays_by_top_10_platforms" => {
            let period = period_from_time_range(param(&params, "time_range").as_deref());
            let resp = state
                .tracearr
                .activity(Some(period), server_id.as_deref())
                .await?;
            mappers::activity::map_plays_by_top_platforms(&resp)
        }
        // Charts Tracearr doesn't break down — empty series so plots render.
        "get_plays_by_top_10_users"
        | "get_plays_by_stream_type"
        | "get_plays_by_source_resolution"
        | "get_plays_by_stream_resolution"
        | "get_plays_per_month"
        | "get_stream_type_by_top_10_platforms"
        | "get_stream_type_by_top_10_users" => empty_chart(),

        // --- Endpoints Tracearr has no equivalent for: empty success ----
        "get_recently_added" => mappers::recently_added::empty_recently_added(),

        "get_libraries" => mappers::libraries::empty_libraries(),
        "get_libraries_table" => mappers::libraries::empty_libraries_table(draw),
        "get_library" | "get_library_names" => json!([]),
        "get_synced_items" => json!([]),

        "get_metadata" | "get_children_metadata" | "get_metadata_children" => json!({}),

        "get_home_stats" => mappers::home_stats::empty_home_stats(),
        "get_user_watch_time_stats" | "get_library_watch_time_stats" => {
            let days_csv = param(&params, "query_days")
                .unwrap_or_else(|| "1,7,30,0".to_string());
            let days: Vec<i64> = days_csv
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            let final_days = if days.is_empty() { vec![1, 7, 30, 0] } else { days };
            mappers::home_stats::empty_watch_time_stats(&final_days)
        }
        "get_user_player_stats" | "get_library_user_stats" | "get_user_logins"
        | "get_user_ips" => mappers::home_stats::empty_user_player_stats(),

        "get_geoip_lookup" => json!({
            "continent": "", "country": "", "region": "", "city": "",
            "postal_code": "", "timezone": "", "latitude": 0.0, "longitude": 0.0,
            "accuracy_radius": 0,
        }),

        "search" => json!({
            "results_count": 0,
            "results_list": {},
        }),

        // --- Write/control commands ------------------------------------
        "terminate_session" => {
            let session_id = param(&params, "session_id")
                .or_else(|| param(&params, "session_key"))
                .ok_or(AppError::MissingParam("session_id"))?;
            let reason = param(&params, "message")
                .unwrap_or_else(|| "Terminated via Tautulli proxy".to_string());
            let resp = state.tracearr.terminate(&session_id, &reason).await?;
            return Ok(Json(success_envelope_with_message(
                resp.message.as_deref().unwrap_or("session terminated"),
                json!({ "session_id": resp.session_id }),
            )));
        }

        // --- Settings / no-op writes ----------------------------------
        "backup_config" | "backup_db" | "delete_cache" | "delete_image_cache"
        | "delete_temp_sessions" | "delete_lookup_info" | "delete_user" => {
            return Ok(Json(success_envelope_with_message(
                "no-op (proxy)",
                json!(null),
            )));
        }

        // --- Discovery ------------------------------------------------
        "docs" | "docs_md" => json!({
            "service": "tautulli2tracearr",
            "version": env!("CARGO_PKG_VERSION"),
            "note": "Tautulli-compatible read proxy backed by the Tracearr public API.",
        }),

        "arnold" => json!("Hasta la vista, baby."),

        unknown => {
            return Err(AppError::UnknownCommand(unknown.to_string()));
        }
    };

    Ok(Json(success_envelope(data)))
}

fn param(params: &Params, key: &str) -> Option<String> {
    params.get(key).filter(|v| !v.is_empty()).cloned()
}

fn parse_u64(params: &Params, key: &str) -> Option<u64> {
    params.get(key).and_then(|v| v.parse().ok())
}

fn period_from_time_range(time_range: Option<&str>) -> &'static str {
    let days: u32 = time_range.and_then(|s| s.parse().ok()).unwrap_or(30);
    if days <= 7 {
        "week"
    } else if days <= 31 {
        "month"
    } else {
        "year"
    }
}

fn empty_chart() -> Value {
    json!({
        "categories": [],
        "series": [],
    })
}
