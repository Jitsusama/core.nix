//! The order riders ride in. A revert mends main, and a switch can wait
//! on one change, so neither should wait behind every rider that boarded
//! before it: a train of eleven riders runs about 46 minutes, and one that
//! goes red halves before a late rider is reached. A rider is urgent when
//! its branch is GitHub's revert branch, starting `revert-`, or when the
//! train's file `urgent` names its head or its branch, one a line, with
//! `#` starting a comment; urgent riders go first. A head may be named by
//! its first 7 characters or more, as the train's log prints 12.
//!
//! A rider that boarded because main had moved its files since its pass
//! (`Rider::shares`) goes last. On 30 November a3019013's wifid-shared-spells
//! rider passed on a base without the file main then added beside it, and
//! broke the eleven-rider candidate. Riding such riders last puts those
//! that merge as they passed in a halving's first half, which then lands
//! in one run. Urgent riders keep the order they boarded in whether they
//! share or not, and so do the riders in each of the other two.

use std::fs;
use std::path::Path;

use super::{Rider, folder};

/// The branch GitHub's revert button opens a pull request from.
const REVERT: &str = "revert-";

/// The fewest characters a head is named by, as git's shortest default.
const SHORTEST_HEAD: usize = 7;

/// Puts `riders`, in the order they boarded, in the order they ride,
/// given the net's state folder `root`.
pub(super) fn order(root: &Path, riders: &mut [Rider]) {
    let named = named(root);
    riders.sort_by_key(|rider| {
        let urgent = urgent(rider, &named);
        (!urgent, !urgent && rider.shares)
    });
}

/// The heads of the urgent riders among `riders`, given the net's state
/// folder `root`, in the order of `riders`.
pub(super) fn urgent_heads(root: &Path, riders: &[Rider]) -> Vec<String> {
    let named = named(root);
    riders
        .iter()
        .filter(|rider| urgent(rider, &named))
        .map(|rider| rider.head.clone())
        .collect()
}

/// Whether `rider` is urgent, given the heads and branches `named`.
fn urgent(rider: &Rider, named: &[String]) -> bool {
    rider.branch.starts_with(REVERT)
        || named
            .iter()
            .any(|name| *name == rider.branch || names_head(name, &rider.head))
}

/// Whether `name` names `head`, whole or by a prefix of at least
/// `SHORTEST_HEAD` characters.
fn names_head(name: &str, head: &str) -> bool {
    name == head || (name.len() >= SHORTEST_HEAD && head.starts_with(name))
}

/// The heads and branches the train's file `urgent` names. A missing
/// file names none, since most trains have no urgent rider.
fn named(root: &Path) -> Vec<String> {
    // No file is no urgent rider, and an unread one leaves every rider in
    // the order it boarded in, which is how the train rode before urgency.
    fs::read_to_string(folder(root).join("urgent"))
        .unwrap_or_default()
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
