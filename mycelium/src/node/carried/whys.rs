//! Why a session whose carry failed isn't started again: the whys the
//! node says behind the colon of what it tells, which `back.rs` and
//! `failed.rs` both say. Whoever is told may stand on another
//! machine, so each that speaks of the node's own names it, `here`.

/// Why a session whose carry failed before any start isn't started
/// on `here` once its done file is no longer one nothing has started
/// from.
pub(super) fn started_from(here: &str) -> String {
    format!(
        "its done file has been started from, or is gone, so it may run where that start \
         went, and nothing is started on {here}"
    )
}

/// Why a session isn't started on `here` again where the word left
/// for it is gone by the end of its wait: a carry takes the word of
/// each done file it holds, once it holds it, and starts that file
/// where it goes or fails saying so.
pub(super) fn word_gone(here: &str) -> String {
    format!(
        "the word that its carry failed is gone from its handover, which a carry takes once \
         it holds its done file, so it may be started where that carry goes, and nothing is \
         started on {here}"
    )
}

/// Why nothing is said or started of a session whose done file
/// another carry holds ([`crate::carry::through::held`]): that carry
/// gathered it and starts its session where it goes, or fails saying
/// so.
pub(super) const HELD_ELSEWHERE: &str = "another carry holds its done file";

/// Why a session whose carry's start never left `here` isn't started
/// again there ([`crate::node::Shared::opens_on`]).
pub(super) fn harness_unsaid(here: &str) -> String {
    format!(
        "the harness it last ran under never said it opens a log on the word of a start \
         that never left {here}, so starting it would only be refused; the word stays in \
         its handover for a harness that knows it"
    )
}

/// What follows of a done file held elsewhere, or started from:
/// nothing is started on `here`.
pub(super) fn unstarted(here: &str) -> String {
    format!("so it may start it where it goes, and nothing is started on {here}")
}
