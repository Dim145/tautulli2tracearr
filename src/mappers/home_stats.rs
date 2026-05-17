use serde_json::{Value, json};

/// Tautulli `get_home_stats` returns an array of stat blocks.
/// Without a Tracearr equivalent we return the known block shells empty so
/// clients render "no data" instead of erroring out.
pub fn empty_home_stats() -> Value {
    let blocks = [
        ("top_movies", "Most Watched Movies"),
        ("popular_movies", "Most Popular Movies"),
        ("top_tv", "Most Watched TV Shows"),
        ("popular_tv", "Most Popular TV Shows"),
        ("top_music", "Most Played Artists"),
        ("popular_music", "Most Popular Artists"),
        ("top_libraries", "Most Active Libraries"),
        ("top_users", "Most Active Users"),
        ("top_platforms", "Most Active Platforms"),
        ("last_watched", "Recently Watched"),
        ("most_concurrent", "Most Concurrent Streams"),
    ];

    Value::Array(
        blocks
            .iter()
            .map(|(stat_id, stat_title)| {
                json!({
                    "stat_id": stat_id,
                    "stat_type": "total_plays",
                    "stat_title": stat_title,
                    "rows": [],
                })
            })
            .collect(),
    )
}

pub fn empty_watch_time_stats(query_days: &[i64]) -> Value {
    Value::Array(
        query_days
            .iter()
            .map(|d| {
                json!({
                    "query_days": d,
                    "total_plays": 0,
                    "total_time": 0,
                })
            })
            .collect(),
    )
}

pub fn empty_user_player_stats() -> Value {
    json!([])
}
