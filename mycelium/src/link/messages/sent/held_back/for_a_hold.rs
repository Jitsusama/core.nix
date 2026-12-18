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
//! past that keep; and the record is written at once as a hold
//! begins, where this end told the machine few before and so
//! judges then what it held, since what an hour had set aside
//! before it no record named. No hour sets it aside while it is
//! held so:
//! the hold may outlast the hour. The mesh's own week does, past
//! which no store keeps its file and no record names it. It is read
//! again with the minute alone, at no move of a presence there, and
//! judged again at once as the hold lifts ([`End::retell`]). The
//! link after is handed it before the machine says its reach
//! there, and its first catch-up leaves it in hand for that word
//! ([`End::opens_unheard`]), with no more than a hold may hold
//! ([`HeldBack::leave_in_hand`]). Its
//! count is its own ([`MOST_FOR_A_HOLD`]), drawn from no other, so
//! the words that wait on what a machine is known for take none of
//! its places and it takes none of theirs. At an end that passes
//! on each word it hears, a word heard over another link is a line
//! it would send too, and one a worker can't use is held so among
//! them; none such is held for want of its sayer, whom another
//! machine tells of.
//!
//! [`End::retell`]: crate::link::End::retell

use super::{HeldBack, HeldBy};
use crate::link::{End, There, set_aside, usable};
use crate::store::Store;
use tokio::time::Instant;

/// The most lines a link holds for a machine a reach holds, each read
/// again once a minute for as long as the hold stands: as many as
/// wait on what a machine is known for ([`super::MOST_WAITING`]), by
/// a count apart from theirs. One that comes while so many are held
/// is held as from a worker, an hour and for no link after, so the
/// first held stay and the last to come are the first let go, and the
/// log says how many are held so beside them ([`held_said`]).
pub(in crate::link) const MOST_FOR_A_HOLD: usize = 4096;

/// How many lines are held for a machine a reach holds, and what the
/// log has said of them.
#[derive(Debug, Default)]
pub(super) struct Counts {
    /// How many are held so ([`HeldBy::Hold`]): never over
    /// [`MOST_FOR_A_HOLD`].
    held: usize,
    /// When the log last said how many, by the link's clock.
    said: Option<Instant>,
    /// Whether the log was told that a hold began on this link: it
    /// is told of the first alone, so an end that says a reach and
    /// none in turn has it say one line a link.
    told: bool,
    /// Whether a hold began since what is held was last judged at
    /// a move ([`End::hold_began`]).
    unkept: bool,
    /// How many times this link's opening left a line in hand
    /// ([`HeldBack::leave_in_hand`]): never over
    /// [`MOST_FOR_A_HOLD`], and none once the other machine has
    /// said itself ([`End::hold_lifted`]).
    in_hand: usize,
}

impl Counts {
    /// Counts one held so as held no more.
    pub(super) const fn let_go(&mut self) {
        self.held -= 1;
    }

    /// Marks that a hold begins now, for the judging at a move that
    /// follows ([`End::hold_began`]), and answers whether it is the
    /// first of this link, the one the log is told of.
    const fn begins(&mut self) -> bool {
        self.unkept = true;
        !std::mem::replace(&mut self.told, true)
    }
}

impl HeldBack {
    /// Holds back the message `id` for a machine a reach holds, with
    /// nothing kept of it, so each minute reads it again and no hour
    /// sets it aside: where fewer than [`MOST_FOR_A_HOLD`] are held
    /// so. One past them is held as from a worker, by `aim`
    /// ([`Self::hold`]).
    pub(in crate::link::messages::sent) fn hold_for_a_hold(
        &mut self,
        id: String,
        aim: Option<usable::Aim>,
    ) {
        if matches!(self.held.get(id.as_str()), Some(HeldBy::Hold)) {
            return;
        }
        if self.for_a_hold.held == MOST_FOR_A_HOLD {
            self.hold(id, aim);
            return;
        }
        self.dropped(&id);
        self.for_a_hold.held += 1;
        self.held.insert(usable::One::of(id), HeldBy::Hold);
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
            self.held.insert(usable::One::of(id), HeldBy::Hold);
            self.changed = true;
        }
    }

    /// How many lines are held for a machine a reach holds, and how
    /// many more are held as from a worker beside as many as may be
    /// held so, for the log at `at`: nothing where a line was said
    /// within [`set_aside::SAID_EVERY`], or where none is held so.
    pub(super) fn holds_owed(&mut self, at: Instant) -> Option<(usize, usize)> {
        let lately = |said: Instant| at.saturating_duration_since(said) < set_aside::SAID_EVERY;
        let held = self.for_a_hold.held;
        if held == 0 || self.for_a_hold.said.is_some_and(lately) {
            return None;
        }
        self.for_a_hold.said = Some(at);
        if held < MOST_FOR_A_HOLD {
            return Some((held, 0));
        }
        let beside = |by: &&HeldBy| matches!(by, HeldBy::Aim(_) | HeldBy::Whole | HeldBy::Unread);
        Some((held, self.held.values().filter(beside).count()))
    }

    /// Whether the last link's record named the message `id` and it
    /// is in hand still ([`HeldBy::Handed`]).
    fn handed(&self, id: &str) -> bool {
        matches!(self.held.get(id), Some(HeldBy::Handed))
    }

    /// Leaves the message `id` in hand as a link opens, where it is
    /// one handed on ([`Self::handed`]), and answers whether it did:
    /// no more than [`MOST_FOR_A_HOLD`] times a link, as many as a
    /// hold may hold, so links that keep ending as they open leave
    /// no more than that under no hour. One past them is judged as
    /// any is.
    pub(in crate::link::messages::sent) fn leave_in_hand(&mut self, id: &str) -> bool {
        let left = self.handed(id) && self.for_a_hold.in_hand < MOST_FOR_A_HOLD;
        if left {
            self.for_a_hold.in_hand += 1;
        }
        left
    }
}

/// What the log is told at a keep of the lines `here`'s end holds
/// for `other`, a machine its reach holds: how many are `held`,
/// where as many are as may be that they are the most and how many
/// more are held `beside` them as from a worker, and, last, who to
/// ask.
pub(in crate::link) fn held_said(
    (here, other): (&str, &str),
    (held, beside): (usize, usize),
) -> String {
    let more = if held < MOST_FOR_A_HOLD {
        String::new()
    } else {
        format!(
            " {MOST_FOR_A_HOLD} is the most held so. Held beside them as from a worker: \
             {beside}, each an hour from when it was sent and for no link after."
        )
    };
    format!(
        "{here} keeps from {other} lines it would send it, {held} now, each one a worker \
         can't use or one whose sayer {other} isn't told of, since {other} says it always \
         reaches a network and {here}'s node has given no answer of the networks it \
         guards: each is read again once a minute and kept for the next link, for a week \
         from when it was sent, until that node answers or {other} declares otherwise.\
         {more} Where no answer comes, ask whoever started {here}'s node"
    )
}

/// What the log is told as `other` comes to be held by its reach at
/// `here`'s end, a worker's: what it is told and sent meanwhile, no
/// more than `most` sessions it wasn't told before, and who to ask.
pub(in crate::link) fn began_said(here: &str, other: &str, most: usize) -> String {
    format!(
        "{other} says it always reaches a network and {here}'s node has given no answer \
         of the networks it guards, so {other} is held by its reach: it is told no more \
         than {most} of {here}'s sessions it wasn't told before, each as a worker beside \
         reads one, and sent no line a worker can't use or whose sayer it isn't told of, \
         each held for it, until that node answers or {other} declares otherwise. Where \
         no answer comes, ask whoever started {here}'s node"
    )
}

impl<S: Store> End<S> {
    /// Whether this end holds for the other machine each line it
    /// would send it that a worker can't use, and each whose sayer
    /// that machine isn't told of, until an answer judges it: a
    /// worker's end, which the other didn't make and isn't a worker
    /// of by its way in, where a reach holds the other
    /// ([`crate::link::Homed::few_by_a_hold`]). Its lines are judged
    /// as a worker's then and none goes whole, whatever it says of a
    /// person there; all else it is sent goes as to one of the
    /// person's own.
    pub(in crate::link) const fn holds_lines_for_a_hold(&self) -> bool {
        !self.worker && self.homed.few_by_a_hold()
    }

    /// Whether the other machine may yet say a reach that holds it,
    /// while this link catches up for the first time: it has yet to
    /// say its machine, as while a link opens, to an end that tells
    /// it few meanwhile and is no worker's by its way in. The last
    /// link may have held a line for a hold that stands yet, and
    /// its record doesn't say which, so that catch-up leaves in hand
    /// each line it was handed that it would hold by its hour or
    /// send to a machine untold of its sayer
    /// ([`Self::leaves_in_hand`]), as does a presence that moves
    /// ahead of it: the machine's own word of itself, a moment on
    /// as a rule, has each judged as what it is
    /// ([`Self::hold_lifted`]). The first catch-up is whichever
    /// comes first, the one the other end's `Have` starts as a rule;
    /// no judging after it shelters any, so an end that never says
    /// its machine has each line left in hand read once more then.
    pub(in crate::link::messages::sent) const fn opens_unheard(&self) -> bool {
        !self.worker
            && self.homed.tells_few()
            && matches!(self.homed.there, There::Unheard)
            && self.hearing.caught_up.is_none()
    }

    /// Leaves the message `id` in hand, and answers whether it
    /// did: one the last link's record names, in hand still, at a
    /// link that opens on a machine yet to say itself
    /// ([`Self::opens_unheard`]), where fewer are left so than a
    /// hold may hold ([`HeldBack::leave_in_hand`]).
    pub(in crate::link::messages::sent) fn leaves_in_hand(&mut self, id: &str) -> bool {
        self.opens_unheard() && self.held_back.leave_in_hand(id)
    }

    /// Whether a hold of the other machine lifted since it was
    /// `held` or not, by an end that is no worker's by its way in;
    /// or this link's opening left lines in hand and the machine
    /// has said itself since, held by no reach: each is owed its
    /// judging then, at an end that waited on that word and at one
    /// that passes each word on alike.
    /// Where one began instead, the record may be owed a writing
    /// ([`Self::hold_began`]) and the log is told, of the first to
    /// begin on this link, what that machine is told and sent
    /// while it stands ([`began_said`]): nothing else names the
    /// cause of sessions it reads cut, where few enough live here
    /// that none is left out. One that begins after it on the same
    /// link, as where the other end says a reach and none in turn,
    /// says no line. What was held from it as from a worker is
    /// judged again as it began by what judges a machine no longer
    /// sent to as one ([`End::retell`]).
    ///
    /// [`End::retell`]: crate::link::End::retell
    pub(in crate::link) fn hold_lifted(&mut self, held: bool) -> bool {
        let turned = !self.worker && held != self.homed.few_by_a_hold();
        if turned && !held && self.held_back.for_a_hold.begins() {
            let most = self.most_between_workers();
            said!("{}", began_said(&self.here, &self.other, most));
        }
        let said = !matches!(self.homed.there, There::Unheard);
        let in_hand = said && std::mem::take(&mut self.held_back.for_a_hold.in_hand) > 0;
        (turned && held) || (in_hand && !self.homed.few_by_a_hold())
    }

    /// Whether a hold began since this was last
    /// asked, as each judging of what is held at a move asks, the
    /// one in the turn that began it first: nothing else is awaited
    /// between the two. Where that judging held any, what is held
    /// back is kept at once, as a keep does: a line an hour had set
    /// aside before the hold is held again then, which no record
    /// named and no later link reaches, so an end killed before its
    /// next keep would lose a line it sent before any hold held.
    /// Where nothing was held as the hold began none is owed, and
    /// no later judging writes one early; nor is one where this end
    /// didn't tell the machine few before that turn, which judges
    /// nothing held and leaves each as it was held.
    pub(in crate::link::messages::sent) fn hold_began(&mut self) -> bool {
        std::mem::take(&mut self.held_back.for_a_hold.unkept)
    }

    /// Says how many lines are held for a machine a reach holds, and
    /// how many more as from a worker beside the most, at a keep: by
    /// the first that finds any, then once in ten minutes, and by
    /// none once the hold has lifted. One may be held so past a
    /// lift, where the sending that judged each again was cut short
    /// as the link ended or its file couldn't be read: the record
    /// names it for the next link, and the log says of no hold that
    /// it stands.
    pub(super) fn say_what_a_hold_holds(&mut self) {
        if !self.holds_lines_for_a_hold() {
            return;
        }
        let Some(counts) = self.held_back.holds_owed(Instant::now()) else {
            return;
        };
        said!("{}", held_said((&self.here, &self.other), counts));
    }
}
