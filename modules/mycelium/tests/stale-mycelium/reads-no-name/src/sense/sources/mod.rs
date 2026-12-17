//! The levels of a table as a source from before a level said as
//! `name` reads them: the arms for `id` and `stamp` as mycelium's own
//! are, and the one for `name` only in a comment and by a longer word
//! that opens the same.

use serde_json::Value;

enum Level {
    Id,
    Stamp,
}

fn level(written: &Value) -> Option<Level> {
    match written {
        Value::String(kind) if kind == "id" => Some(Level::Id),
        Value::String(kind) if kind == "stamp" => Some(Level::Stamp),
        // Value::String(kind) if kind == "name" => Some(Level::Name),
        Value::String(kind) if kind == "name-before" => Some(Level::Stamp),
        _ => None,
    }
}
