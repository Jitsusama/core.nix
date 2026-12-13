//! A link's drop, marked for a link that did not mark its own.

use super::{Store, out_of_reach};
use crate::facts::Readiness;

/// Marks `machine`'s link ended and its sessions out of reach as of `at`,
/// as this running node sees it, for a link the node ended before it
/// could mark itself left, so long as no other link holds `machine`'s
/// claim, whose link it is to mark, and `machine` still stands ready:
/// one out of reach, as a link ended between its dials leaves it, had
/// its ending marked as it dropped.
pub fn ended_unmarked(store: &impl Store, machine: &str, at: i64) {
    match store.claim(machine) {
        Ok(Some(_claim)) => {
            let stood = store
                .machines()
                .iter()
                .any(|one| one.name == machine && one.state == Readiness::Ready);
            if !stood {
                return;
            }
            if let Err(error) = store.mark_ended(machine, at) {
                said!("couldn't mark {machine}'s link ended: {error}");
            }
            out_of_reach(store, machine, at, Some(at), at);
        }
        Ok(None) => {}
        Err(error) => said!("couldn't claim {machine} to mark it out of reach: {error}"),
    }
}
