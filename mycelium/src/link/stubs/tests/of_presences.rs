//! The stubs of presences a case made by hand, for the cases of
//! `../../stubs.rs` that hold no reading: a making reads which names
//! more than one session goes by of what is known of a reading, so
//! each of these asks what its presences alone say and makes of that.
//!
//! A module of `../../stubs.rs`'s tests, kept apart since that file
//! is past the length a file may have.

use super::*;

/// The stubs of `presences` as the making makes them, by what is
/// known of those presences alone.
pub(super) fn make(
    presences: &[Presence],
    before: &mut Before,
    now: i64,
    home: impl Fn(&str, &str) -> bool,
) -> Made {
    let known = Known::of(presences, now);
    super::super::make(presences, &known, before, now, home)
}

/// What a machine lent tells `maker` of `presences`, as of a reading
/// that holds them alone.
pub(super) fn beside(
    presences: &[Presence],
    maker: &str,
    theirs: &BTreeSet<String>,
) -> (BTreeMap<String, Value>, usize) {
    super::super::beside(&Reading::new(presences.to_vec()), maker, theirs)
}
