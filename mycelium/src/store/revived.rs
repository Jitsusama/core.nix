//! A machine's record put back as ready as a link is let in with
//! it, and what is said where its node then stays silent.

use super::Store;
use crate::facts::{ArrivalFence, Attended, Readiness, TakesHyph};

/// Puts `machine`'s record back as ready, where it reads out of reach, as
/// a link is let in with it: the link carries it whether or not its node
/// says what it is again. Rooms 4, 5 and 7 were linked on 2 December, a
/// line from each one's node heard, while they read out of reach for over
/// an hour, since their nodes had stopped measuring and so said nothing
/// of their machines over a new link. One that says what it is still
/// replaces the record as it always did. Until it does, for as long as
/// its node stays silent, the record says neither who works there nor
/// that it keeps the fence an arrival declares: what was said before
/// the link dropped may be another run's, and a link's end measuring
/// alone says neither, so a carry there is judged as to a node that
/// doesn't tell, and a session it would have taken stays where it
/// runs. Five more are its node's word alone and go with them: what
/// it ran for the machines beside it, which machine made it, the
/// machines its own links stood with, whether its build reads a
/// hypha's id, which is left at no, and which node it takes as its
/// emptier. The rest it said is kept, though
/// as old: what it declares, without which no carry lands there at
/// all, and whether it fences held starts, which an end measuring
/// alone says by its build whatever its node does.
///
/// It answers whether a word was dropped so, for the link to log once
/// it knows the node stays silent ([`unsaid_still`]): let in, a link
/// has yet to hear anything, and a node that runs says both again
/// within the moment, so a line said here was said of every link made
/// again (round 000057).
pub fn reached(store: &impl Store, machine: &str) -> Revived {
    put_back(store, machine, false)
}

/// As [`reached`], for a link let in where another held `machine`'s
/// claim as it began: it takes that link over, which marks no drop
/// where it leaves its machine to this one, so the record may stand
/// ready with the words of a node that has started again since. A
/// record that reads ready drops them too, so a takeover leaves of
/// them what a drop and a new link do. One that reads stopped is
/// left as it reads.
pub fn taken_over(store: &impl Store, machine: &str) -> Revived {
    put_back(store, machine, true)
}

/// What [`reached`] does, and for a record that reads ready as well
/// where `standing` says a link stood with its machine.
fn put_back(store: &impl Store, machine: &str, standing: bool) -> Revived {
    let Some(mut said) = store.machines().into_iter().find(|one| one.name == machine) else {
        return Revived::Whole;
    };
    let stood = standing && said.state == Readiness::Ready;
    if said.state != Readiness::Unreachable && !stood {
        return Revived::Whole;
    }
    let told = said.attended != Attended::Untold || said.arrival_fence.is_as_declared();
    said.state = Readiness::Ready;
    said.attended = Attended::Untold;
    said.arrival_fence = ArrivalFence::Strict;
    // What it ran for the machines beside it is its node's word alone
    // too, and counted from that node's start.
    said.beside = None;
    // So is which machine made it, which names it a worker beside one
    // made by the same: a node that stays silent begins no lane, so
    // none is asked of it on a word from before its link dropped.
    said.made_by = None;
    // And the machines its own links stood with, as of its last word
    // before the drop: its link's end says them anew with its
    // machine, and until it does none is known to stand.
    said.stands.clear();
    // And whether its build reads a hypha's id: a yes kept from
    // before the drop would have a record renamed there to an id
    // the node that runs now, on an older build, passes over.
    said.takes_hyph = TakesHyph::Unread;
    // And which node it takes as its emptier, which its node holds
    // in memory: a name from before the drop would have that node
    // move its sessions, and every other hold back, on the word of
    // a run that may be gone.
    said.emptied_by = None;
    match store.put_machine(&said) {
        Ok(()) if told => Revived::Unsaid,
        Ok(()) => Revived::Whole,
        Err(error) => {
            said!("couldn't mark {machine} reached: {error}");
            Revived::Whole
        }
    }
}

/// What [`reached`] or [`taken_over`] made of a machine's record as
/// its link was let in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[must_use]
pub enum Revived {
    /// Left with every word it said: it stood ready, had said neither
    /// word its node alone says, or isn't kept at all.
    #[default]
    Whole,
    /// Put back as ready with a word of its node's dropped, unsaid
    /// until that node says its machine again.
    Unsaid,
}

/// Logs that `machine`, put back as ready with a word of its node's
/// dropped ([`reached`]), still says neither, where it does: the
/// refusal a carry there then gets names only a node too old to say.
/// Whether its build reads a hypha's id was left at no with them, so
/// the line says that too: no record is renamed there meanwhile, and
/// nothing else says why.
/// Asked at its link's first keep, a minute on, by when a node that
/// answered as the link opened has said its machine, or as the link
/// ends where that comes first.
pub fn unsaid_still(store: &impl Store, machine: &str) {
    let silent = store.machines().into_iter().any(|one| {
        one.name == machine
            && one.attended == Attended::Untold
            && !one.arrival_fence.is_as_declared()
    });
    if silent {
        said!(
            "{machine} is back in reach: who works there, whether it keeps the fence an \
             arrival declares and whether its build reads a hypha's id go unsaid until its \
             node says its machine again"
        );
    }
}
