//! What the node tells of a told session at rest here whose done file
//! is dated before its carry was ordered.
//!
//! By the clock such a file is one an earlier carry left, so the carry
//! waited it out and nothing is started from it. Written after this
//! machine's clock went back, the carry's own done file is dated so
//! too, and its session ended here and started nowhere. Nothing here
//! tells the two apart without the clock, so the node starts nothing
//! on that word and tells whoever it tells of the failure what it
//! read and what starts the session.

use std::path::Path;

use super::super::{FailedHere, Shared};
use crate::carry::through;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Adds to `here`, as one that doesn't run again here, each of
    /// `sessions`, by its id and address, that is at rest over a done
    /// file in `handover` nothing started from, dated before `began`,
    /// when the carry of `quest` to `to` that failed at `step` was
    /// ordered; the log says each. The date is the one the carry read
    /// the file by ([`through::left_at`]): the time it says, or when
    /// it last changed where it says none that is read or one too far
    /// ahead of this machine's clock.
    ///
    /// Each is looked at once and isn't waited on to end, where a
    /// session that left for the carry is ([`Self::waits_here`]):
    /// most such sessions were late and run here still. So one still
    /// closing at that look has nothing said of it, nor has one seen
    /// on a machine, where the call would start a second of it.
    /// One the sessions weren't judged for in time is told to nobody,
    /// since it may run, and the log says so. A hold here that names
    /// it yet is no session running, and it is told of the same. The
    /// handover's unstarted done files are listed once ahead of the
    /// looks and each one's date is read at its session's turn, so
    /// no look is made over one that listing lacks or one dated
    /// since the carry; one started from during an earlier session's
    /// look is looked at all the same. For one at rest both are read
    /// once more after its look, and it is told of as they stand
    /// then.
    pub(super) async fn dated_before(
        &self,
        sessions: &[(&str, &str)],
        (handover, began): (&Path, jiff::Timestamp),
        (quest, to, step): (&str, &str, &str),
        here: &mut FailedHere,
    ) {
        // Listed once for the sessions told, ahead of any look, so a
        // carry with no such done file reads the handover once here.
        let unstarted = through::unstarted_in(handover);
        for &(id, address) in sessions {
            // Its date is read only of a done file the handover lists
            // as unstarted, which lists no name that is no file of
            // its own.
            let dated = |unstarted: &[String]| {
                let listed = unstarted.iter().any(|one| one == id);
                let at = listed.then(|| through::left_at(handover, id)).flatten();
                at.filter(|at| *at < began)
            };
            if dated(&unstarted).is_none() {
                continue;
            }
            let shown = address.escape_debug();
            let rests = match self.waits_here(id, |_, _| true).await {
                // Judged just now, the node's sessions say where it
                // stands: one seen on a machine isn't at rest.
                Ok(_) => !self.runs_on().contains_key(id),
                Err(why) => {
                    said!(
                        "{shown}, whose carry to {to} failed at its {step} step, may rest \
                         closed here over a done file dated before that carry, and nobody \
                         is told so: {why}"
                    );
                    false
                }
            };
            // Read again once it is looked at, since a look waits on
            // a judging: a carry made meanwhile starts from the file,
            // and a session that ended meanwhile wrote it afresh.
            let again = || dated(&through::unstarted_in(handover));
            let Some(at) = rests.then(again).flatten() else {
                continue;
            };
            let why = self.dated_before_said((at, began), (quest, to));
            said!(
                "{shown}, whose carry to {to} failed at its {step} step, rests closed here, \
                 and this node starts nothing for it: {why}"
            );
            here.not.push((address.to_owned(), why));
        }
    }

    /// What is told of a session at rest here over a done file dated
    /// `at`, before its carry of `quest` to `to` was ordered at
    /// `began`: how the file is dated, what it may be where this
    /// machine's clock went back and is where it didn't, and the call
    /// that starts the session from it. That call is the person's own
    /// carry, which starts what the handover holds unstarted while no
    /// session of the quest runs here. Where no person works here
    /// nobody can type it, and a carry asked from another machine is
    /// asked of the machine the quest's sessions run or are parked on
    /// ([`crate::carry::runs_on`]): while none other of them does
    /// here, no such call starts it, so it says that and where the
    /// done file stays.
    fn dated_before_said(
        &self,
        (at, began): (jiff::Timestamp, jiff::Timestamp),
        (quest, to): (&str, &str),
    ) -> String {
        let here = &self.machine;
        let said = |at: jiff::Timestamp| at.strftime("%Y-%m-%d %H:%M:%SZ").to_string();
        let starts = if self.processes.is_unattended() {
            format!(
                "On {here}, a worker machine, no login of the person's stands, and while no \
                 other session of {quest} runs or is parked on {here} no call from another \
                 machine starts it yet: its done file stays in {quest}'s handover on \
                 {here}, unstarted, until a carry there starts from it"
            )
        } else {
            format!(
                "Either way `mycelium carry {quest} --to {to}`, typed on {here} in the \
                 person's own login while no session of {quest} runs there, starts it on \
                 {to} from that file"
            )
        };
        format!(
            "its done file is dated {}, before this carry was ordered at {}, so nothing is \
             started from it as this carry's. Where {here}'s clock went back between the \
             two, it may be this carry's; where it didn't, it is an earlier carry's and \
             holds nothing the session did since. {starts}",
            said(at),
            said(began)
        )
    }
}
