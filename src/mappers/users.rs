use serde_json::{Value, json};

use crate::tautulli::envelope::datatables;
use crate::tracearr::types::{PaginatedResponse, TracearrUser};

use super::parse_iso_to_epoch;

fn map_user(u: &TracearrUser, idx: usize) -> Value {
    let last_seen = parse_iso_to_epoch(u.last_activity_at.as_deref());

    json!({
        "row_id": idx as i64 + 1,
        "user_id": stable_user_id(&u.id),
        "username": u.username.clone().unwrap_or_default(),
        "friendly_name": u.display_name.clone().or_else(|| u.username.clone()).unwrap_or_default(),
        "email": "",
        "user_thumb": u.thumb_url.clone().or_else(|| u.avatar_url.clone()).unwrap_or_default(),
        "is_active": 1,
        "is_admin": match u.role.as_deref() { Some("owner") | Some("admin") => 1, _ => 0 },
        "is_home_user": 0,
        "is_restricted": 0,
        "do_notify": 1,
        "keep_history": 1,
        "allow_guest": 0,
        "deleted_user": 0,
        "title": u.display_name.clone().or_else(|| u.username.clone()).unwrap_or_default(),

        "plays": u.session_count.unwrap_or(0),
        "duration": 0,
        "last_played": "",
        "last_seen": last_seen.unwrap_or(0),

        "ip_address": "",
        "platform": "",
        "player": "",
        "history_row_id": 0,

        "_tracearr_id": u.id,
        "_tracearr_server_id": u.server_id.clone().unwrap_or_default(),
        "_tracearr_server_name": u.server_name.clone().unwrap_or_default(),
        "_tracearr_role": u.role.clone().unwrap_or_default(),
        "_tracearr_trust_score": u.trust_score.unwrap_or(0),
        "_tracearr_violations": u.total_violations.unwrap_or(0),
    })
}

/// Plain `get_users` is a flat array (no DataTables envelope).
pub fn map_users_flat(resp: &PaginatedResponse<TracearrUser>) -> Value {
    let arr: Vec<Value> = resp.data.iter().enumerate().map(|(i, u)| map_user(u, i)).collect();
    Value::Array(arr)
}

/// `get_users_table` uses the DataTables envelope.
pub fn map_users_table(resp: &PaginatedResponse<TracearrUser>, draw: u64) -> Value {
    let arr: Vec<Value> = resp.data.iter().enumerate().map(|(i, u)| map_user(u, i)).collect();
    let total = resp.meta.as_ref().map(|m| m.total).unwrap_or(arr.len() as u64);
    datatables(Value::Array(arr), total, total, draw, None)
}

/// Tracearr user IDs are UUID strings; Tautulli expects an integer. Hash to fit.
fn stable_user_id(id: &str) -> i64 {
    let mut hash: u64 = 1469598103934665603;
    for b in id.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    (hash & 0x7FFF_FFFF_FFFF_FFFF) as i64
}
