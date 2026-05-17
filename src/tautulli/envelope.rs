use serde_json::{Value, json};

pub fn success_envelope(data: Value) -> Value {
    json!({
        "response": {
            "result": "success",
            "message": null,
            "data": data,
        }
    })
}

pub fn success_envelope_with_message(message: &str, data: Value) -> Value {
    json!({
        "response": {
            "result": "success",
            "message": message,
            "data": data,
        }
    })
}

pub fn error_envelope(message: &str, data: Value) -> Value {
    json!({
        "response": {
            "result": "error",
            "message": message,
            "data": data,
        }
    })
}

/// Tautulli's `*_table` / `get_history` responses follow the DataTables shape.
pub fn datatables(
    rows: Value,
    total: u64,
    filtered: u64,
    draw: u64,
    extras: Option<Value>,
) -> Value {
    let mut obj = json!({
        "draw": draw,
        "recordsTotal": total,
        "recordsFiltered": filtered,
        "data": rows,
    });
    if let Some(Value::Object(extras_map)) = extras
        && let Value::Object(target) = &mut obj
    {
        for (k, v) in extras_map {
            target.insert(k, v);
        }
    }
    obj
}
