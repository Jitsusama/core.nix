//! What this node has on each machine it links itself, said to
//! whoever asks at its socket ([`crate::wire::Request::Business`]).
//!
//! Joel on 8 December 2026: «we should not be relying on my laptop, it
//! is heavily loaded». His node dialled every room, 69 links up that
//! evening and about two of a provider's tunnel programs beside each,
//! and 35 of those rooms held no living session. A link with nothing
//! of the node's on it is one the node could end and dial again on
//! need, but none is ended on a guess: this says of each machine what
//! the node has there, so the number is read where it matters before
//! anything acts on it. Nothing here ends, rests or dials a link.
//!
//! It weighs what the node holds in memory alone ([`Linked::WEIGHS`]): the
//! sessions it holds under the machine, those that stand though they
//! ended, as a parked one does, and whether the machine is a worker
//! of this node's at all, since the link with a machine that is none
//! is never one to end. A quest shared with the machine, a lend, a
//! start or a carry on its way there, a line waiting for it and the
//! sessions it tells of machines beside it ([`crate::link::shown`], which
//! leave as its link ends) are not weighed yet, so a machine said
//! with nothing may still have one of those, and the answer names
//! what was weighed so no reader takes the rest as none.
//!
//! A row is said as soon as its link holds its machine's claim, which
//! is before that machine's sessions are heard: read just after the
//! node started, an agents' machine reads with none it will say a moment
//! on.

use std::collections::{BTreeMap, BTreeSet};

use super::Shared;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{Business, Linked};

impl<S: Store> Shared<S> {
    /// What this node has on each machine whose claim its own process
    /// holds ([`of`]): read from the store's claims, the sessions held
    /// and each machine's mark as a worker, so asking it moves
    /// nothing. The three are read one after another, so an answer
    /// made as a link comes or goes may hold two moments. The
    /// sessions are counted under the node's lock and none copied.
    pub(super) fn business(&self) -> Business {
        let linked = self.store.claimed_here();
        let held = counted(self.lock().state.each_session());
        of(&linked, &held, |machine| self.store.is_worker(machine))
    }
}

/// How many sessions are held under one machine.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Held {
    /// Those that haven't ended, one out of reach among them.
    pub(super) living: usize,
    /// Those that read as ended and are held still, as one parked.
    pub(super) parked: usize,
}

/// `sessions` counted by the machine each is held under, in one pass
/// that copies a machine's name once and no session: the node's lock
/// is held while this runs, and every link's hearing waits on it.
pub(super) fn counted<'a>(sessions: impl Iterator<Item = &'a Session>) -> BTreeMap<String, Held> {
    let mut counted: BTreeMap<String, Held> = BTreeMap::new();
    for one in sessions {
        if !counted.contains_key(&one.machine) {
            counted.insert(one.machine.clone(), Held::default());
        }
        let Some(held) = counted.get_mut(&one.machine) else {
            continue;
        };
        if one.state == State::Ended {
            held.parked += 1;
        } else {
            held.living += 1;
        }
    }
    counted
}

/// What the node has on each of `linked`, the machines whose claim
/// its own process holds, in the order of their names: how many
/// sessions `held` counts under each, and that it is no worker where
/// `is_worker` says so; with the whole in one line.
pub(super) fn of(
    linked: &BTreeSet<String>,
    held: &BTreeMap<String, Held>,
    is_worker: impl Fn(&str) -> bool,
) -> Business {
    let linked: Vec<Linked> = linked
        .iter()
        .map(|machine| {
            let held = held.get(machine).copied().unwrap_or_default();
            Linked {
                machine: machine.clone(),
                sessions: (held.living > 0).then_some(held.living),
                parked: (held.parked > 0).then_some(held.parked),
                lasting: !is_worker(machine),
            }
        })
        .collect();
    Business {
        says: said(&linked),
        weighs: Linked::WEIGHS.map(str::to_owned).to_vec(),
        linked,
    }
}

/// `linked` in a line a person reads: how many machines, how many of
/// them hold sessions and how many sessions those are, how many hold
/// parked ones alone, how many are no worker, and how many have none
/// of what was weighed, which is not to say nothing at all.
fn said(linked: &[Linked]) -> String {
    let living = linked.iter().filter_map(|one| one.sessions);
    let parked = linked
        .iter()
        .filter(|one| one.sessions.is_none() && one.parked.is_some());
    let lasting = linked.iter().filter(|one| one.lasting);
    let empty = linked
        .iter()
        .filter(|one| one.sessions.is_none() && one.parked.is_none() && !one.lasting);
    format!(
        "machines this node links itself: {}; with sessions living there: {}, {} in all; \
         with parked sessions alone: {}; no worker of its own: {}; with nothing weighed \
         here: {}",
        linked.len(),
        living.clone().count(),
        living.sum::<usize>(),
        parked.count(),
        lasting.count(),
        empty.count(),
    )
}
