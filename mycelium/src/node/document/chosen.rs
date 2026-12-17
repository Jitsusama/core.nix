//! Whether the person chose a session's realm as it started: the
//! one word of a session's presence that the judge of what leaves
//! a machine reads beside its quest ([`super::leaves`]).
//!
//! A session begun with no realm named presents to its machine's
//! first realm, so that a node lists a session says nothing of
//! whose it is. A starter that names a realm for the session it
//! starts says so with one word, its own kind, and the session
//! says the word in its presence. Only a word that says the person,
//! or a surface of theirs, chose the realm counts here: a cell's
//! start, a session's own and a node's each take the realm of
//! whatever asked them, and that asker may itself have come to
//! the realm by default. The words that count are a closed list,
//! so one this build doesn't know, one out of shape and none at
//! all read alike, as nothing chosen.

use crate::store::Reading;

/// The key of a presence under which its session says which kind
/// of starter chose its realm.
const KEY: &str = "realmChosenBy";

/// The starters whose word says the person chose the realm.
const THEIRS: [&str; 1] = ["launcher"];

/// Whether the presence of `session` in `reading`, one this
/// machine's own session wrote, says a starter of the person's
/// chose its realm. A presence another machine wrote says nothing
/// here, and neither does one a reading that came up short left
/// out.
pub(super) fn by_the_person(reading: &Reading, session: &str) -> bool {
    (reading.presences.iter())
        .find(|one| one.session == session && one.elsewhere.is_none())
        .and_then(|one| one.body.get(KEY)?.as_str())
        .is_some_and(|word| THEIRS.contains(&word))
}
