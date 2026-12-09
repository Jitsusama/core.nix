//! The last line Joel is told of a stop at the terminal, once its
//! sessions here have had their minute to park, the first of one that
//! failed, and the line said as soon as it holds here, ahead of what it
//! asks of mycelium.

use std::path::Path;

use super::words::{LINE_MOST, cut, one_line};
use super::{Plan, Took};

/// What Joel is told once the stop has taken its steps on `host`, ahead
/// of all it asks of mycelium, each ask of which may wait its whole
/// limit on a node that doesn't answer: that agents' timers and work
/// here are stopped and frozen where `failed` names no step this
/// machine couldn't take, and otherwise that not all were; then to wait
/// while the stop is synced to disk and mycelium is asked, the syncs
/// and the asks being under way and not yet in; then each step in
/// `failed`, worded as the stop's own line words it after, so what
/// still runs is named before the disk or the slowest node answers.
/// One line with no end of its own, cut to [`LINE_MOST`]. None where
/// `plan` names no mycelium: then nothing is asked after, and the
/// stop's own line follows once its records are synced, with nothing
/// said ahead of it for as long as the disk takes.
#[must_use]
pub fn here_first(plan: &Plan, host: &str, failed: &[String]) -> Option<String> {
    plan.mycelium.as_ref()?;
    let host = one_line(host, " ");
    let asks = "wait while the stop is synced to disk and mycelium is asked to refuse agents' \
                starts and stop the other machines";
    let line = if failed.is_empty() {
        format!("agents' timers and work on {host} are stopped and frozen; {asks}")
    } else {
        format!(
            "not all of agents' timers and work on {host} could be stopped and frozen; {asks}; \
             {host} {}",
            failed.join(", ")
        )
    };
    Some(cut(line, LINE_MOST))
}

/// What Joel is told first of the stop `id` that failed: that it stands
/// where its own record is kept under `state`, as a stop that couldn't
/// write what it pauses here leaves it, and otherwise that it couldn't
/// be written, since then there is none.
#[must_use]
pub fn unwritten(state: &Path, id: &str) -> &'static str {
    if super::standing_ids(state).iter().any(|one| one == id) {
        "the stop stands, but not all of it was written"
    } else {
        "couldn't write the stop"
    }
}

/// How the last line Joel is told of a stop ends: that nothing starts
/// until its resume only where each machine in `took` took it whole,
/// and otherwise that the line before says what it couldn't do.
#[must_use]
pub fn ends(took: &[Took]) -> &'static str {
    if took.iter().all(|one| one.failed.is_empty()) {
        "nothing starts until pineapple resume all"
    } else {
        "what it couldn't do is said above, and the rest holds until pineapple resume all"
    }
}

/// The last line Joel is told of a stop said on `host`: how many of its
/// sessions `parked` and how many it `left` mid-turn after their minute,
/// that the other machines' park there where one in `took` keeps the
/// stop's record, and how it [`ends`], whichever of the two it says.
#[must_use]
pub fn last(parked: usize, left: usize, host: &str, took: &[Took]) -> String {
    let there = if took.iter().any(|one| one.recorded && one.machine != host) {
        ", the other machines' sessions park there and start no more"
    } else {
        ""
    };
    let ends = ends(took);
    if left == 0 {
        format!("{parked} parked here{there}; {ends}\n")
    } else {
        format!(
            "{parked} parked here, {left} still mid-turn after a minute, its writes refused\
             {there}; {ends}\n"
        )
    }
}
