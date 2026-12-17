//! A main that counts over a held figure: the shapes the cases of
//! what the net tells of it are written against, each answering as
//! the net did while such a main was held as any that broke a check,
//! so the cases beside this fail first.

use super::Bad;
use crate::state::State;

/// Whether `test` failed at a round's head for a count over its
/// figure alone, which fails no round: never, until it is read.
pub(super) fn stood(_state: &State, _round: (&str, &str), _test: &str) -> bool {
    false
}

/// Whether the merge a search blames crossed a held figure and broke
/// nothing else, and was told so: never, until it is read.
pub(super) fn told(
    _state: &State,
    _found: &Bad,
    _head: &str,
    _same: &dyn Fn() -> bool,
) -> Result<bool, String> {
    Ok(false)
}

/// Whether `test` fails at a round's head and its base for a count
/// over its figure alone: never, until it is read.
pub(super) fn goes_on(_state: &State, _round: (&str, &str), _test: &str) -> bool {
    false
}

/// `line`, which says `head` passed its round or is green, as it is.
pub fn beside(_state: &State, _head: &str, line: String) -> String {
    line
}
