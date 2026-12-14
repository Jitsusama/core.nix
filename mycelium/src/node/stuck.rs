//! Which sessions this node says are stuck, and why
//! ([`crate::record::stuck`]): one of this machine's whose process
//! went with nothing said of its end, and one whose carry this node
//! ordered and judges stuck.
//!
//! A session of the person's that crashed read as any that ended, and
//! a carry that hung was said in the carry's own record alone, so
//! whoever draws a session had to read three kinds to tell one in
//! trouble. The node says it in the session's record, where it lays
//! what else only it knows of the session.
//!
//! It is made at the node's look each minute, once the ends are
//! noted, from what that look already keeps: the record of every end
//! ([`super::ended::every`]), which says a session ended only once it
//! has stood so for as long as an end settles and never of one that
//! left for another machine, parked or is coming back; and the
//! carries kept here as [`kept::judged`] judges them. Nothing is
//! judged as a record is made: a record says what the last look
//! found, and no more of a session gone than still holds of it.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use super::ended::every::{Ending, Stood};
use super::{ENDS_SETTLE, Shared, ended, shown_since};
use crate::carry::kept;
use crate::record::stuck::{Stuck, Why};
use crate::record::{Session, State};
use crate::store::Store;

/// The sessions this node says are stuck, by id, as its last look
/// found them.
#[derive(Default)]
pub(super) struct Book(Mutex<HashMap<String, Stuck>>);

impl Book {
    /// Keeps `found` in place of what the look before found, and
    /// answers whether the two differ.
    fn keep(&self, found: HashMap<String, Stuck>) -> bool {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let moved = *kept != found;
        *kept = found;
        moved
    }

    /// What the last look found of `session`, where that holds of it
    /// as it stands now: one found gone that has said anything since,
    /// or runs again, is stuck no more, whatever the book keeps until
    /// the next look.
    pub(super) fn of(&self, session: &Session) -> Option<Stuck> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let stuck = kept.get(&session.id)?;
        (stuck.why != Why::Gone || went_unsaid(session)).then(|| stuck.clone())
    }
}

/// Whether `session`'s process went with its presence saying neither
/// that it ended nor that it parked: a session says it ended as its
/// last word, so one that says nothing of it was ended by nothing it
/// knew of.
fn went_unsaid(session: &Session) -> bool {
    session.state == State::Ended
        && session.presence["ended"].is_null()
        && session.presence["state"] != "parked"
}

/// What a session gone is stuck on, where its end says how the hold
/// it ran in ended: the signal that ended its program, or the code it
/// left.
fn left_as(how: &Ending) -> Option<String> {
    match (how.signal, how.code) {
        (Some(signal), _) => Some(format!("killed by signal {signal}")),
        (None, Some(code)) => Some(format!("exited with code {code}")),
        (None, None) => None,
    }
}

impl<S: Store> Shared<S> {
    /// Finds which of `sessions` are stuck at `now`, one gone and one
    /// whose carry stands stuck, keeps that, and tells the watches of
    /// the sessions where it differs from what the look before found.
    pub(super) fn note_stuck(&self, sessions: &[Session], now: jiff::Timestamp) {
        let mut found = self.went_unsaid(sessions, now);
        found.extend(self.carries_stuck(now));
        if self.stuck.keep(found) {
            self.said.sessions_moved();
        }
    }

    /// Each of `sessions` that went with nothing said of its end
    /// ([`went_unsaid`]) and that the record of every end tells as
    /// ended at `now`, since when that record first saw it so; none
    /// whose hold was ended as asked, which is an end somebody meant.
    /// That record keeps only what ended on this machine, so these
    /// are this machine's own.
    fn went_unsaid(&self, sessions: &[Session], now: jiff::Timestamp) -> HashMap<String, Stuck> {
        let inner = self.lock();
        let still = ended::asked::still(&inner.turns, sessions, &self.machine);
        (sessions.iter())
            .filter(|one| went_unsaid(one))
            .filter_map(|one| {
                let kept = self.ends.kept_of(&one.id, now, ENDS_SETTLE, &still)?;
                let Stood::Ended(since, _) = kept else {
                    return None;
                };
                let how = self.ends.how_of(&one.id);
                if how.as_ref().is_some_and(|how| how.how == "asked") {
                    return None;
                }
                let of = how.as_ref().and_then(left_as);
                let stuck = Stuck::by_node(Why::Gone, since.as_millisecond(), of.as_deref());
                Some((one.id.clone(), stuck))
            })
            .collect()
    }

    /// The session of each carry this node ordered that stands stuck
    /// at `now` ([`kept::judged`]), since the moment a carry counts
    /// as stuck, saying how it stands instead. Of two carries of one
    /// session the newer is said. None where the carries can't be
    /// read, as a carry's line is never guessed at.
    fn carries_stuck(&self, now: jiff::Timestamp) -> HashMap<String, Stuck> {
        // Newest first as read, so the newer of two is laid last.
        let mut carries = self.carries_here(shown_since());
        carries.reverse();
        let sightings = self.sightings();
        carries
            .into_iter()
            .filter_map(|carry| {
                let seen = sightings.seen(&carry, self.handed(&carry));
                let kept::State::Stuck(why) = kept::judged(&carry, &seen, now) else {
                    return None;
                };
                let since = carry.at.checked_add(kept::STUCK_AFTER).ok()?;
                let stuck = Stuck::by_node(Why::CarryStuck, since.as_millisecond(), Some(&why));
                Some((carry.said("session").to_owned(), stuck))
            })
            .collect()
    }
}
