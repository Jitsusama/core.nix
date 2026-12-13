//! The lines an end holds for a machine a reach holds: its own
//! sessions' lines that a worker can't use, and those of a session
//! that machine has yet to be told of, which it would let go for
//! want of the sayer's presence, kept from a machine that may be a
//! worker and may be one of the person's own until an answer says
//! which.
//!
//! Such a line is held in the one map with every other held back
//! ([`HeldBack`]), so the record a keep writes names it and the next
//! link is handed it, whether this one leaves in order or is killed
//! past that keep. No hour sets it aside while it is held so: the
//! hold may outlast the hour, and what an hour set aside no record
//! names. It is read again with the minute and judged again at once
//! as the hold begins or lifts ([`End::retell`]). Its count is its
//! own ([`MOST_FOR_A_HOLD`]), drawn from no other, so the words
//! heard over links that wait beside it take none of its places and
//! it takes none of theirs.
//!
//! [`End::retell`]: crate::link::End::retell

use super::{HeldBack, HeldBy};
use crate::link::{End, set_aside, usable};
use crate::store::Store;
use tokio::time::Instant;

/// The most lines a link holds for a machine a reach holds, each read
/// again once a minute for as long as the hold stands: as many as
/// wait on what a machine is known for ([`super::MOST_WAITING`]), by
/// a count apart from theirs. One that comes while so many are held
/// is held as from a worker, an hour and for no link after, so the
/// first held stay and the last to come are the first let go, and the
/// log says how many ([`held_said`]).
pub(in crate::link) const MOST_FOR_A_HOLD: usize = 4096;

/// How many lines are held for a machine a reach holds, and what the
/// log has said of them.
#[derive(Debug, Default)]
pub(super) struct Counts {
    /// How many are held so ([`HeldBy::Hold`]): never over
    /// [`MOST_FOR_A_HOLD`].
    held: usize,
    /// How many more came while as many were held, each held as from
    /// a worker.
    past: usize,
    /// When the log last said how many, by the link's clock.
    said: Option<Instant>,
}

impl Counts {
    /// Counts one held so as held no more.
    pub(super) const fn let_go(&mut self) {
        self.held -= 1;
    }
}

impl HeldBack {
    /// Holds back the message `id` for a machine a reach holds, with
    /// nothing kept of it, so each minute reads it again and no hour
    /// sets it aside: where fewer than [`MOST_FOR_A_HOLD`] are held
    /// so. One past them is held as from a worker, by `aim`
    /// ([`Self::hold`]), and counted for the log.
    pub(in crate::link::messages::sent) fn hold_for_a_hold(
        &mut self,
        id: String,
        aim: Option<usable::Aim>,
    ) {
        if matches!(self.held.get(&id), Some(HeldBy::Hold)) {
            return;
        }
        if self.for_a_hold.held == MOST_FOR_A_HOLD {
            if !self.holds(&id) {
                self.for_a_hold.past += 1;
            }
            self.hold(id, aim);
            return;
        }
        self.dropped(&id);
        self.for_a_hold.held += 1;
        self.held.insert(id, HeldBy::Hold);
        // One held before may be one an hour had set aside, which no
        // record names: the next names each held so.
        self.changed = true;
    }

    /// Holds the message `id`, held as from a worker by what this
    /// link kept of it, for a machine a reach holds instead, where
    /// one more may be ([`MOST_FOR_A_HOLD`]): it stays as it is held
    /// where none may.
    pub(in crate::link::messages::sent) fn turn_to_a_hold(&mut self, id: &str) {
        if self.for_a_hold.held < MOST_FOR_A_HOLD && self.dropped(id).is_some() {
            self.for_a_hold.held += 1;
            self.held.insert(id.to_owned(), HeldBy::Hold);
            self.changed = true;
        }
    }

    /// How many lines are held for a machine a reach holds, and how
    /// many more came past the most, for the log at `at`: nothing
    /// where a line was said within [`set_aside::SAID_EVERY`], or
    /// none is held so and none came past.
    pub(super) fn holds_owed(&mut self, at: Instant) -> Option<(usize, usize)> {
        let counts = &mut self.for_a_hold;
        let lately = |said: Instant| at.saturating_duration_since(said) < set_aside::SAID_EVERY;
        if counts.said.is_some_and(lately) || (counts.held == 0 && counts.past == 0) {
            return None;
        }
        counts.said = Some(at);
        Some((counts.held, counts.past))
    }
}

/// What the log is told at a keep of the lines `here`'s end holds
/// for `other`, a machine its reach holds: how many are `held` and,
/// where any did, how many more came `past` the most.
pub(in crate::link) fn held_said(
    (here, other): (&str, &str),
    (held, past): (usize, usize),
) -> String {
    let more = if past == 0 {
        String::new()
    } else {
        format!(
            ". {past} more came while {MOST_FOR_A_HOLD} were held so, the most: each is \
             held an hour, as from a worker, and kept for no link after"
        )
    };
    format!(
        "{here} keeps from {other} {held} of its own sessions' lines, each one a worker \
         can't use or one of a session {other} isn't told of, since {other} says it \
         always reaches a network and {here}'s node has given no answer of the networks \
         it guards: each is read again once a minute and kept for the next link, however \
         old, until that node answers, and where none comes ask whoever started {here}'s \
         node{more}"
    )
}

/// What the log is told as `other` comes to be held by its reach at
/// `here`'s end, a worker's: what it is told and sent meanwhile, no
/// more than `most` sessions, and who to ask.
pub(in crate::link) fn began_said(here: &str, other: &str, most: usize) -> String {
    format!(
        "{other} says it always reaches a network and {here}'s node has given no answer \
         of the networks it guards, so {other} is held by its reach: it is told {most} of \
         {here}'s sessions at the most, each as a worker beside reads one, and sent no \
         line a worker can't use or whose sayer it isn't told of, each held for it, until \
         that node answers, and where none comes ask whoever started {here}'s node"
    )
}

impl<S: Store> End<S> {
    /// Whether this end holds for the other machine each line of its
    /// own sessions that a worker can't use, until an answer judges
    /// that machine: a worker's end, which the other didn't make and
    /// isn't a worker of by its way in, where a reach holds the other
    /// ([`crate::link::Homed::few_by_a_hold`]). Its lines are judged
    /// as a worker's then and none goes whole, whatever it says of a
    /// person there; all else it is sent goes as to one of the
    /// person's own.
    pub(in crate::link) const fn holds_lines_for_a_hold(&self) -> bool {
        !self.worker && self.homed.few_by_a_hold()
    }

    /// Whether a hold of the other machine began or lifted since it
    /// was `held` or not, by an end that is no worker's by its way
    /// in. Where one began the log is told what that machine is told
    /// and sent while it stands ([`began_said`]): nothing else names
    /// the cause of sessions it reads cut, where few enough live
    /// here that none is left out.
    pub(in crate::link) fn hold_turned(&self, held: bool) -> bool {
        let turned = !self.worker && held != self.homed.few_by_a_hold();
        if turned && !held {
            let most = self.most_between_workers();
            said!("{}", began_said(&self.here, &self.other, most));
        }
        turned
    }

    /// Says how many lines are held for a machine a reach holds, and
    /// how many came past the most, at a keep: by the first that
    /// finds any, then once in ten minutes.
    pub(super) fn say_what_a_hold_holds(&mut self) {
        let Some(counts) = self.held_back.holds_owed(Instant::now()) else {
            return;
        };
        said!("{}", held_said((&self.here, &self.other), counts));
    }
}
