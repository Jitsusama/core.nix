//! A run's wait for the link of the worker beside this one it
//! names. Two workers beside each other keep a link between them,
//! so one no link reaches the moment a run names it may be a
//! breath from linked: its link was let rest, or dropped lately,
//! or this node began lately and stood linked with it before, as
//! one started again did. A run that names such a machine waits
//! for that link as a start does ([`Shared::dialled`]), then is
//! asked of it. One whose link doesn't come in that time is refused
//! as naming a machine no link here reaches
//! ([`sprout::lacking`]), and so is one out of reach longer, at
//! once. Neither is asked of any other machine
//! ([`super::through`]): a need that names a machine is that
//! machine's alone.
//!
//! Only a hold that may ask a run waits ([`sprout::said_looser`]):
//! any other is told nothing of the machines here, nor by how long
//! its refusal takes.
//!
//! What ends the wait: a link reaching the machine, the machine
//! read as stopped or gone, or the time a start waits for a link at
//! the most. Nothing is asked of any machine while it goes, so an
//! asker that gave up meanwhile asks again and nothing runs twice.

use super::super::super::{
    Back, REDIAL_AWAITED_MOST, REDIAL_LOOKED_EVERY, Shared, link_back, redial_since,
};
use super::{own, sprout};
use crate::store::{Store, last_linked};

/// Waits, [`REDIAL_AWAITED_MOST`] at the most, for a link to reach
/// `named`, which the run the process `client` asks names, looking
/// each [`REDIAL_LOOKED_EVERY`]: only where it is a worker beside
/// this one that a run here may name ([`sprout::stands::is_beside`]), no
/// link reaches it now, and its link is on its way back: let rest
/// and dialled again by this, dropped within the time a start counts
/// a drop as lately, or kept by the store as linked once where this
/// node began within that time. It ends as soon as one reaches it,
/// or the machine is stopped or gone, and says how in the log.
pub(super) async fn link<S: Store>(shared: &Shared<S>, client: (i32, Option<u64>), named: &str) {
    let reached = || shared.asks.there(named).is_some();
    if reached() {
        return;
    }
    let may_ask = own::asker_hold(&shared.held, client, &shared.processes)
        .is_ok_and(|hold| sprout::said_looser(shared, &hold).is_ok());
    if !may_ask || !sprout::stands::is_beside(shared, named) {
        return;
    }
    let until = tokio::time::Instant::now() + REDIAL_AWAITED_MOST;
    let since = redial_since();
    // The dial comes first, as for a start: one at rest whose link
    // also ended lately was waited for with nothing dialling it.
    shared.dialled(named, "a run names it").await;
    let lately = if shared.store.endings(named, since) > 0 {
        "which dropped lately"
    } else if shared.run.began >= since && last_linked(&shared.store, named).is_some() {
        "which stood linked before this node began, lately"
    } else {
        return;
    };
    let back = loop {
        let back = link_back(&shared.others(), named, reached());
        let rest = until.saturating_duration_since(tokio::time::Instant::now());
        if back != Back::Unreachable || rest.is_zero() {
            break back;
        }
        // The last look comes at the end of the wait, not a whole
        // look past it.
        tokio::time::sleep(REDIAL_LOOKED_EVERY.min(rest)).await;
    };
    let came = match back {
        Back::Linked => "it came back",
        Back::Unreachable => "it didn't come back, so the run is asked of no machine",
        Back::Stopped => {
            "the machine is stopped, which no dial mends, so the run is asked of no machine"
        }
        Back::Gone => "the machine is no longer known, so the run is asked of no machine",
    };
    said!("a run asked here waited for {named}'s link, {lately}, and {came}");
}
