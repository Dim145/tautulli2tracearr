use serde_json::{Value, json};

use crate::tracearr::types::ActivityResponse;

/// Tautulli `get_plays_by_date` style — labels + series.
pub fn map_plays_by_date(act: &ActivityResponse) -> Value {
    let mut categories = Vec::with_capacity(act.plays.len());
    let mut counts = Vec::with_capacity(act.plays.len());
    for p in &act.plays {
        categories.push(Value::String(p.date.clone()));
        counts.push(json!(p.count));
    }
    json!({
        "categories": categories,
        "series": [{ "name": "Plays", "data": counts }],
    })
}

pub fn map_plays_by_day_of_week(act: &ActivityResponse) -> Value {
    let mut categories = Vec::new();
    let mut counts = Vec::new();
    for d in &act.by_day_of_week {
        categories.push(Value::String(d.name.clone()));
        counts.push(json!(d.count));
    }
    json!({
        "categories": categories,
        "series": [{ "name": "Plays", "data": counts }],
    })
}

pub fn map_plays_by_hour_of_day(act: &ActivityResponse) -> Value {
    let mut categories = Vec::new();
    let mut counts = Vec::new();
    for h in &act.by_hour_of_day {
        categories.push(Value::String(format!("{:02}", h.hour)));
        counts.push(json!(h.count));
    }
    json!({
        "categories": categories,
        "series": [{ "name": "Plays", "data": counts }],
    })
}

pub fn map_plays_by_top_platforms(act: &ActivityResponse) -> Value {
    let mut top = act.platforms.clone();
    top.sort_by(|a, b| b.count.cmp(&a.count));
    top.truncate(10);
    let categories: Vec<Value> = top.iter().map(|p| Value::String(p.platform.clone())).collect();
    let counts: Vec<Value> = top.iter().map(|p| json!(p.count)).collect();
    json!({
        "categories": categories,
        "series": [{ "name": "Plays", "data": counts }],
    })
}
