//! The last line Joel is told of a stop at the terminal, once its
//! sessions here have had their minute to park.

use super::Took;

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
