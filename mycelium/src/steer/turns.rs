//! When its session reads a steer's words: after the turn under way,
//! as words are read that say nothing of it, in that turn, or with
//! its next turn and taking none of their own. And the turn words
//! that claim the person keep, whatever a writer said beside them,
//! with the count a node's log keeps of each field it dropped so.

use serde_json::{Map, Value};

use super::asked::names_the_person;

/// The field of words that go into the turn under way, rather than
/// after it: `true`, and nothing else.
pub(super) const NOW: &str = "now";

/// The field of words that ask no turn: `true`, and nothing else.
/// Their session reads them with its next turn, whatever brings it,
/// and takes none for them, so nothing wakes a parked session for
/// them ([`ask_no_turn`]). Words that claim the person never bear
/// it: it is taken off them unread, whatever it says and beside
/// [`NOW`] too, which stays ([`keep_the_persons`]).
pub(super) const NO_TURN: &str = "no_turn";

/// How many of the fields a node dropped since it began its log says
/// one by one.
const SAID_EACH: u64 = 20;

/// Past [`SAID_EACH`], which of the fields a node dropped its log
/// says: each this many, with its count, so a writer that says the
/// field in a loop fills no log and the count stays exact.
const THEN_EACH: u64 = 100;

/// Whether `said`, a steer's fields as they were said or as they are
/// kept, is words that claim the person and say [`NO_TURN`], whatever
/// they say of it.
fn the_persons(said: &Map<String, Value>) -> bool {
    let words = said.get("act").and_then(Value::as_str).is_none();
    words && said.contains_key(NO_TURN) && names_the_person(said.get("from"))
}

/// Takes [`NO_TURN`] off `body` where its words claim the person,
/// whatever it says there. The person's words take a turn and wake
/// their session, and are refused for no field a program put beside
/// them, so such a steer is the talk it would be without the field.
pub(super) fn keep_the_persons(body: &mut Map<String, Value>) {
    if the_persons(body) {
        body.remove(NO_TURN);
    }
}

/// Counts in the log a steer for `address` that lost its [`NO_TURN`]
/// ([`keep_the_persons`]), where `said`, the words a node took it
/// by, is one, saying by which `road` it came. A writer of ours says
/// the field on no words that claim the person, so each line names a
/// writer at fault. Each of the first [`SAID_EACH`] since the node
/// began is said, and each [`THEN_EACH`] after, with its count.
pub(super) fn counted(address: &str, said: &Value, road: &str) {
    if !said.as_object().is_some_and(the_persons) {
        return;
    }
    let nth = match one_more() {
        count if count <= SAID_EACH => String::new(),
        count if count.is_multiple_of(THEN_EACH) => {
            format!(", the {count}th since this node began")
        }
        _ => return,
    };
    said!(
        "`no_turn` dropped from words that claim the person{nth}: a steer to {address}, \
         {road}, keeps its turn and its waking"
    );
}

/// How many fields this process has dropped ([`counted`]), this one
/// with them.
#[cfg(not(test))]
fn one_more() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static DROPPED: AtomicU64 = AtomicU64::new(0);
    DROPPED.fetch_add(1, Ordering::Relaxed) + 1
}

/// As a process's, by a count a test's thread keeps for itself, so
/// no test spends what another counts on.
#[cfg(test)]
fn one_more() -> u64 {
    thread_local! {
        static DROPPED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    DROPPED.with(|dropped| {
        dropped.set(dropped.get() + 1);
        dropped.get()
    })
}

/// Why `body`, whose act is `act`, says when its words are read as no
/// steer may, or nothing where it may. Only words go into a turn
/// under way, so only a talk says [`NOW`], and only as true, since
/// words wait for the turn without it. So it is of [`NO_TURN`], since
/// an act is what a turn is taken for. Words into the turn under way
/// take that turn, so none says both. Words that claim the person
/// say no [`NO_TURN`] by here ([`keep_the_persons`]), so none of
/// them is refused for it.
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
