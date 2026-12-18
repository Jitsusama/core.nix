//! When its session reads a steer's words: after the turn under way,
//! as words are read that say nothing of it, in that turn, or with
//! its next turn and taking none of their own.

use serde_json::{Map, Value};

/// The field of words that go into the turn under way, rather than
/// after it: `true`, and nothing else.
pub(super) const NOW: &str = "now";

/// The field of words that ask no turn: `true`, and nothing else.
/// Their session reads them with its next turn, whatever brings it,
/// and takes none for them, so nothing wakes a parked session for
/// them ([`ask_no_turn`]).
pub(super) const NO_TURN: &str = "no_turn";

/// Why `body`, whose act is `act`, says when its words are read as no
/// steer may, or nothing where it may. Only words go into a turn
/// under way, so only a talk says [`NOW`], and only as true, since
/// words wait for the turn without it. So it is of [`NO_TURN`], since
/// an act is what a turn is taken for. Words into the turn under way
/// take that turn, so none says both.
pub(super) fn held_to(body: &Map<String, Value>, act: Option<&str>) -> Result<(), String> {
    let of_words = |said: &Value| said == &Value::Bool(true) && act.is_none();
    if body.get(NOW).is_some_and(|now| !of_words(now)) {
        return Err("only words are said now, as `\"now\": true`".to_owned());
    }
    if body.get(NO_TURN).is_some_and(|none| !of_words(none)) {
        return Err("only words ask no turn, as `\"no_turn\": true`".to_owned());
    }
    if body.contains_key(NOW) && body.contains_key(NO_TURN) {
        return Err("words are said now or ask no turn, never both".to_owned());
    }
    Ok(())
}

/// Whether `steer`, as its file in an inbox says it, is words that
/// ask no turn: it names no act and says [`NO_TURN`] as `true`, as
/// the harness reads the word. A file another wrote may say it some
/// other way, or beside an act or [`NOW`]: said otherwise or beside
/// an act it is words or an act as any, and beside [`NOW`] it asks
/// no turn still.
#[must_use]
pub fn ask_no_turn(steer: &Map<String, Value>) -> bool {
    !steer.contains_key("act") && steer.get(NO_TURN) == Some(&Value::Bool(true))
}
