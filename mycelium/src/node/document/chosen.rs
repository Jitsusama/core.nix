//! Whether a starter chose a session's realm as it started, and
//! whether that starter was the person's: the one word of a
//! session's presence that the judge of what leaves a machine reads
//! beside its quest ([`super::leaves`]), and that a node reads of
//! the session asking a sprout at its own socket
//! ([`crate::node::Shared::tells_its_realm`]).
//!
//! A session begun with no realm named presents to its machine's
//! first realm, so that a node lists a session says nothing of
//! whose it is. A starter that names a realm for the session it
//! starts says so with one word, its own kind, and the session
//! says the word in its presence. Only a word that says the person,
//! or a surface of theirs, chose the realm counts to the judge: a
//! cell's start, a session's own and a node's each take the realm
//! of whatever asked them, and that asker may itself have come to
//! the realm by default. The words that count there are a closed
//! list, so one this build doesn't know, one out of shape and none
//! at all read alike, as nothing chosen. A sprout takes the realm
//! of the session that asks it, so any starter's word in shape
//! there has the sprout's own session say a sprout chose its realm.

use crate::store::Reading;

/// The key of a presence under which its session says which kind
/// of starter chose its realm.
const KEY: &str = "realmChosenBy";

/// The starters whose word says the person chose the realm.
const THEIRS: [&str; 1] = ["launcher"];

/// The word the presence of `session` in `reading`, one this
/// machine's own session wrote, says under [`KEY`]. A presence
/// another machine wrote says nothing here, and neither does one a
/// reading that came up short left out.
fn said<'a>(reading: &'a Reading, session: &str) -> Option<&'a str> {
    (reading.presences.iter())
        .find(|one| one.session == session && one.elsewhere.is_none())
        .and_then(|one| one.body.get(KEY)?.as_str())
}

/// Whether the presence of `session` in `reading` says a starter of
/// the person's chose its realm ([`said`]).
pub(super) fn by_the_person(reading: &Reading, session: &str) -> bool {
    said(reading, session).is_some_and(|word| THEIRS.contains(&word))
}

/// The most letters a starter's word for its kind holds.
const WORD_MOST: usize = 32;

/// Whether the presence of `session` in `reading` says any starter
/// chose its realm ([`said`]): a word in the shape a starter's kind
/// has, a small letter and then small letters, digits and dashes,
/// [`WORD_MOST`] in all at most. One out of that shape, and none,
/// say nothing chosen.
pub(in crate::node) fn by_a_starter(reading: &Reading, session: &str) -> bool {
    let fits = |word: &str| {
        let rest = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        word.len() <= WORD_MOST
            && word.starts_with(|first: char| first.is_ascii_lowercase())
            && word.bytes().all(rest)
    };
    said(reading, session).is_some_and(fits)
}
