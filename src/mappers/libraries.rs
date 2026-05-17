use serde_json::{Value, json};

use crate::tautulli::envelope::datatables;

pub fn empty_libraries() -> Value {
    json!([])
}

pub fn empty_libraries_table(draw: u64) -> Value {
    datatables(json!([]), 0, 0, draw, None)
}
