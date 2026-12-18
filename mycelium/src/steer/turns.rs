//! When its session reads a steer's words: after the turn under way,
//! as words are read that say nothing of it, or in that turn.

use serde_json::{Map, Value};

/// The field of words that go into the turn under way, rather than
/// after it: `true`, and nothing else.
pub(super) const NOW: &str = "now";

/// Why `body`, whose act is `act`, says when its words are read as no
/// steer may, or nothing where it may. Only words go into a turn
/// under way, so only a talk says [`NOW`], and only as true, since
/// words wait for the turn without it.
pub(super) fn held_to(body: &Map<String, Value>, act: Option<&str>) -> Result<(), String> {
    let of_words = |said: &Value| said == &Value::Bool(true) && act.is_none();
    if body.get(NOW).is_some_and(|now| !of_words(now)) {
        return Err("only words are said now, as `\"now\": true`".to_owned());
    }
    Ok(())
}
