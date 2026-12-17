//! The measure of its machine a node's links share.
//!
//! A node hands each link it keeps in its own process the same
//! measure of its machine ([`Measure`]): a few files read, a
//! `sysctl` on a Mac and a fold of every tie its cells hold.
//! Nothing in it is one link's, and each link ran it for itself at
//! its own keep, so a node of thirty-five links measured its
//! machine thirty-five times a minute. The links share what one
//! of them measured: a measure stands for [`STANDS`] for every
//! link of the node, and a link whose keep comes inside that says
//! it rather than measure again.
//!
//! What stands is let go in three places, where the machine is
//! said as it is now. What a link opens with is measured for that
//! link, since what an end says first decides how all it says
//! after is weighed. What follows a move the node said
//! ([`Asks::machine_moved`]) is measured by the first link woken,
//! once for them all. And an end its node doesn't keep in its own
//! process shares with nobody.
//!
//! What is one link's is no part of it: its health, its holds and
//! the links that stand are put in as the end says its machine.
//!
//! [`Asks::machine_moved`]: crate::link::starts::Asks::machine_moved

use crate::facts::Machine;
use crate::link::starts::{Measure, Moved};
use crate::link::{End, HereSaid};
use crate::store::Store;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::Instant;

/// How long a measure stands for every link its node keeps. A
/// link keeps each minute, so what it says at a keep was measured
/// this long before it at the most, and the links of one node,
/// wherever in the minute their keeps fall, measure four times in
/// it between them and no more.
const STANDS: Duration = Duration::from_secs(15);

/// The last measure one of a node's links took at a keep or a
/// move, for them all: one value they share, held with what the
/// node wakes them by.
#[derive(Debug, Clone, Default)]
pub(in crate::link) struct Measured(Arc<Mutex<Option<Stood>>>);

/// A measure that stands.
#[derive(Debug)]
struct Stood {
    /// How many moves the node had said as it was begun.
    moves: u64,
    /// When the link that took it asked for it.
    at: Instant,
    /// The machine as it was measured.
    machine: Machine,
}

impl Measured {
    /// The machine as the measure that stands says it, where one
    /// stands: taken within [`STANDS`] of `now`, and since the node
    /// last said a move, as `wakes` counts them. Else as `measure`
    /// says it now, which then stands. The measure runs with this
    /// held, so links that ask together wait for the one measure
    /// and each say it.
    fn shared(&self, wakes: &watch::Receiver<Moved>, now: Instant, measure: &Measure) -> Machine {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let moves = wakes.borrow().moves;
        if let Some(stood) = kept.as_ref()
            && stood.moves == moves
            && now.saturating_duration_since(stood.at) < STANDS
        {
            return stood.machine.clone();
        }
        let machine = measure();
        *kept = Some(Stood {
            moves,
            at: now,
            machine: machine.clone(),
        });
        machine
    }
}

impl<S: Store> End<S> {
    /// What measures this end's machine, given `measure`, its
    /// node's own: the measure its node's links share
    /// ([`Measured`]), where its node keeps this end in its own
    /// process and it has said its machine before. An end yet to
    /// say its machine, and one its node wakes by nothing, runs
    /// `measure` for itself.
    pub(in crate::link) fn measures_once(&self, measure: &Measure) -> Measure {
        let opened = self.here_said != HereSaid::Unsaid;
        let Some(wakes) = self.moved.clone().filter(|_| opened) else {
            return Arc::clone(measure);
        };
        let (measure, now) = (Arc::clone(measure), Instant::now());
        Arc::new(move || {
            let shared = wakes.borrow().measured.clone();
            shared.shared(&wakes, now, &measure)
        })
    }
}
