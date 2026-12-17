//! A look that rests: one that finds nothing moved since this
//! link's last whole look, and nothing waiting on it, asks nothing
//! of the disk and says nothing.
//!
//! What moved is read from the table of this machine's state
//! ([`Moved`]), which the state's watch tells. A
//! look rests only after a whole look that stood and said nothing,
//! and only while nothing was heard on the link since, nothing it
//! asked, owes or put off is left, no ledger of this process is
//! held back unwritten, both watches hear, and the machines this
//! node's links reach are the same. A whole look comes
//! [`WHOLE_EVERY`] after the last whatever the table says: where
//! that look finds something to say that a rest would have kept
//! back, the log says so once a link, since it names a thing that
//! moves and tells no table.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::super::moved::{Moved, What};
use super::gifts_moved::Looks;
use super::took_said::TookSaid;
use super::{Above, Exchange, Say};

/// How long a link goes between two whole looks at the most, so a
/// change no table was told of is found within it.
pub(super) const WHOLE_EVERY: Duration = Duration::from_secs(60);

/// What a link keeps of its looks' rest.
pub(super) struct Rest {
    /// What moved under this machine's state.
    pub(super) moved: Arc<Moved>,
    /// Where the table stood as the last whole look began, where it
    /// stood and said nothing, moved on by each rest since: none
    /// until one does, and after one that said anything or failed.
    stood: Option<u64>,
    /// When the last whole look ended: none before the first.
    whole_at: Option<Instant>,
    /// Whether anything was heard on the link since the last look.
    stirred: bool,
    /// The machines this node's links reached as the last whole
    /// look began.
    linked: Option<BTreeSet<String>>,
    /// Whether the log was told that a rest would have kept back
    /// what a whole look said.
    missed_said: bool,
    /// Where this end stands among its looks at who was given what,
    /// so the marks are read on those [`Looks::next`] names: a look
    /// that rests is counted among them ([`Looks::rested`]).
    pub(super) looks: Looks,
    /// What this end took from its worker and has yet to say,
    /// which a look says once a line is due
    /// ([`Exchange::says_took`]).
    pub(super) took: TookSaid,
}

impl Rest {
    /// None yet, of the state folder `state`.
    pub(super) fn of(state: &Path) -> Self {
        Self {
            moved: Moved::of(state),
            stood: None,
            whole_at: None,
            stirred: false,
            linked: None,
            missed_said: false,
            looks: Looks::default(),
            took: TookSaid::default(),
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How far ahead of the clock this thread's looks read the time
    /// ([`ahead_here`]).
    static AHEAD: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
    /// How many whole looks this thread made ([`whole_here`]).
    static WHOLE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The hyphae each look of this thread that was neither whole
    /// nor at rest looked at ([`narrow_here`]).
    static NARROW: std::cell::RefCell<Vec<Vec<String>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Has the looks of the thread that calls it read the time `by`
/// further ahead, for a test that can't wait a minute.
#[cfg(test)]
pub(super) fn ahead_here(by: Duration) {
    AHEAD.with(|ahead| ahead.set(ahead.get() + by));
}

/// How many whole looks the thread that calls it has made.
#[cfg(test)]
pub(super) fn whole_here() -> usize {
    WHOLE.with(std::cell::Cell::get)
}

/// The hyphae each look of the thread that calls it looked at,
/// of those that were neither whole nor at rest, in their order.
#[cfg(test)]
pub(super) fn narrow_here() -> Vec<Vec<String>> {
    NARROW.with_borrow(Clone::clone)
}

/// The time, as a look reads it.
#[cfg(not(test))]
pub(super) fn now() -> Instant {
    Instant::now()
}

/// The time, as a look reads it: ahead by what a test asked.
#[cfg(test)]
pub(super) fn now() -> Instant {
    Instant::now() + AHEAD.with(std::cell::Cell::get)
}

/// Takes an exchange apart field by field, so one added to it fails
/// the build until it is named here: among `kept`, which no look
/// waits on, or among `waits`, which the rest then reads.
macro_rules! apart {
    ($exchange:expr, kept: [$($kept:ident),* $(,)?], waits: [$($waits:ident),* $(,)?]) => {
        let Exchange { $($kept: _,)* $($waits,)* } = $exchange;
    };
}

impl Exchange {
    /// Looks at every shared quest for changes as
    /// [`Self::look_whole`] does, or rests: where nothing moved and
    /// nothing waits ([`Self::at_rest`]) it says nothing and asks
    /// nothing of the disk.
    ///
    /// # Errors
    ///
    /// As [`Self::look_whole`] fails.
    pub fn look(&mut self) -> io::Result<Vec<Say>> {
        let at = now();
        self.says_took(at);
        let due = (self.rest.whole_at).is_none_or(|whole| at.duration_since(whole) >= WHOLE_EVERY);
        let rests = self.at_rest(at);
        if rests && !due {
            self.rest.looks.rested();
            return Ok(Vec::new());
        }
        let stood = self.rest.moved.count();
        self.rest.linked = self.linked.as_ref().map(|linked| linked());
        self.rest.stirred = false;
        #[cfg(test)]
        WHOLE.with(|whole| whole.set(whole.get() + 1));
        let looked = self.look_whole();
        self.rest.whole_at = Some(now());
        let said = looked.as_ref().map_or(1, Vec::len);
        self.rest.stood = (said == 0).then_some(stood);
        if rests && let Ok(says) = &looked {
            self.says_missed(says);
        }
        looked
    }

    /// Takes what the other end said, returning what this end says back,
    /// to a worker over what it said ([`Self::over_theirs`]). Of what a
    /// worker beside this one said only a carry's handover is heard
    /// ([`Self::heard_of_sibling`]), and it is said back nothing else
    /// ([`Self::said_to_sibling`]). The next look is whole.
    ///
    /// # Errors
    ///
    /// As [`Self::answer`] fails.
    pub fn hear(&mut self, say: Say) -> io::Result<Vec<Say>> {
        self.rest.stirred = true;
        let says = self.heard(say)?;
        Ok(self.outbound(says))
    }

    /// Whether a look made at the time `at` may rest: the last whole
    /// look stood and said nothing, nothing was heard since, nothing
    /// waits ([`Self::awaits`]), no ledger this link minds is held
    /// back unwritten, the watch of the quests' files is quiet
    /// ([`super::super::watch::Watch::quiet`]), this node's links
    /// reach the machines they did, and the table tells of nothing
    /// moved since that this link minds ([`Self::minds`]). Where it
    /// may, what the table told is read no more.
    fn at_rest(&mut self, at: Instant) -> bool {
        let Some(stood) = self.rest.stood else {
            return false;
        };
        let minded = |id: &str| self.minds(&What::Ledger(id.to_owned()));
        if self.rest.stirred || self.awaits(at) || self.places.ledgers().any_unwritten(minded) {
            return false;
        }
        let linked = self.linked.as_ref().map(|linked| linked());
        if linked != self.rest.linked || !self.watch.quiet() {
            return false;
        }
        let Some((moved, now)) = self.rest.moved.since(stood) else {
            return false;
        };
        if moved.iter().any(|what| self.minds(what)) {
            return false;
        }
        self.rest.stood = Some(now);
        true
    }

    /// Whether `what` moved may change what this link's look finds:
    /// anything unplaced may, and a ledger where the other end is
    /// served every quest, or where it is a worker and the quest is
    /// one this link said or passed over, one it is given, one above
    /// such a one, or one it began.
    fn minds(&self, what: &What) -> bool {
        let What::Ledger(id) = what else {
            return true;
        };
        if !(self.lent() || self.sibling()) {
            return true;
        }
        self.told.contains_key(id)
            || self.passed_over.contains(id)
            || self.untaken.above.contains(id)
            || self.places.given(&self.other, id)
            || self.places.began(&self.other, id)
            || self.says_record_beside(id)
    }

    /// Whether anything this link asked, owes or put off waits on a
    /// look at the time `at`, so none rests: what is unsaid or owed,
    /// an ask out or waiting its turn, a clone being made, a look
    /// that failed or left a quest unlooked or passed by, the quests
    /// above just lifted, and what is due by `at` of a quest
    /// refused, an ended quest's scratch in use, a quest this
    /// machine may not read, and a walk of the quests made here.
    fn awaits(&self, at: Instant) -> bool {
        apart!(
            self,
            kept: [
                places, machine, other, told, findings, pieces, left, watch, too_large,
                handed, spent_told, home, sent_here, by_name, named_refused, looked_at,
                theirs, ahead, asks, out, passed_said, answered, said_again, untrue,
                told_untrue, cut_said, beside_as, apart_beside, unseen_said, readme_ended,
                stands_over, full, long, waited, settled, held_journeys, rehashed,
                whole_refused, users, mover, take_up_wait, refused, stopped_holds,
                stopped_said, ended, unnamed, refused_holds, living_there, worker,
                undeclared, beside, held_back, ungiven_holds, whole, passed_over,
                unsaid_told, gates, outbox_said, outbox_hashes, outbox_failed, made, record,
                given_said, judge, linked, cuts, reached, reaches_said, judged, rest,
            ],
            waits: [
                unsaid, spent_owed, cloning, wanted, to_want, unanswered, unbegun, unplaced,
                owed, above_again, look_failed, unlooked, passed_by, named_alone, took_in,
                gate_wanted, outbox_passed, judged_to, deleted_whole, no_body, above,
                untaken, take_up_again, sweep_again, unread, made_here, known,
            ]
        );
        let said = known.owed() || !(unsaid.is_empty() && spent_owed.is_empty() && owed.is_empty());
        let asked = !(wanted.is_empty()
            && to_want.is_empty()
            && unanswered.is_empty()
            && unbegun.is_empty()
            && unplaced.is_empty()
            && gate_wanted.is_empty()
            && outbox_passed.is_empty());
        let looked = *above_again
            || look_failed.is_some()
            || judged_to.is_some()
            || !(unlooked.is_empty()
                && passed_by.is_empty()
                && named_alone.is_empty()
                && took_in.is_empty());
        let sent = no_body.coming
            || !(deleted_whole.quests.is_empty()
                && no_body.quests.is_empty()
                && no_body.unasked.is_empty());
        let put_off = *above == Above::Lifted || untaken.unheld || !cloning.idle();
        let walks = self.made_by_the_other() && made_here.again.is_none_or(|again| again <= at);
        let due = take_up_again.is_some_and(|again| again <= at)
            || sweep_again.values().any(|again| *again <= at)
            || unread.values().any(|unread| unread.again <= at);
        said || asked || looked || sent || put_off || walks || due
    }

    /// Tells the log, once a link, that this look said what a rest
    /// would have kept back: it was whole only for the minute since
    /// the last, and found `says` to say, so something moved that
    /// told no table.
    fn says_missed(&mut self, says: &[Say]) {
        let Some(first) = says.first() else {
            return;
        };
        if std::mem::replace(&mut self.rest.missed_said, true) {
            return;
        }
        let of = first.quest().unwrap_or("what it shares");
        said!(
            "a look at rest would have missed {} to say to {}, the first of {of}: nothing \
             told this machine's share that it moved, so it was found by the whole look a \
             link makes each {}s and not within a second; this link says so once",
            says.len(),
            self.other,
            WHOLE_EVERY.as_secs()
        );
    }
}
