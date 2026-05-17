use serde_json::{Value, json};

pub fn empty_recently_added() -> Value {
    json!({ "recently_added": [] })
}
