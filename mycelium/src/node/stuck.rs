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
//!
//! What this node finds is said to its store as well
//! ([`Store::say_stuck`]), as the session's record says it, at each
//! look and each judgement, so whoever reads the store's reading
//! reads this machine's own sessions as their records tell them.
//! What another machine's node said of its session comes the other
//! way: the store keeps it beside the session's presence
//! ([`crate::store::stuck`]), each judgement takes it from the
//! reading it judged, and the session's record says it whole, words
//! this build knows nothing of among them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::ended::every::{Ending, Stood};
use super::{ENDS_SETTLE, Shared, ended, json_of, shown_since};
use crate::carry::kept;
use crate::record::stuck::{Stuck, Why};
use crate::record::{Session, State};
use crate::store::stuck::Said;
use crate::store::{Presence, Reading, Store};

/// The sessions said to be stuck, as a session's record tells it.
#[derive(Default)]
pub(super) struct Book {
    /// Those this node says are stuck, by id, as its last look found
    /// them.
    found: Mutex<HashMap<String, Stuck>>,
    /// What the reading last judged held said of each session
    /// another machine runs.
    heard: Mutex<Said>,
}

impl Book {
    /// Keeps `found` in place of what the look before found, and
    /// answers whether the two differ, with the sessions found
    /// before and no more.
    fn keep(&self, found: HashMap<String, Stuck>) -> (bool, Vec<String>) {
        let mut kept = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let left = kept.keys().filter(|id| !found.contains_key(*id));
        let left: Vec<String> = left.cloned().collect();
        let moved = *kept != found;
        *kept = found;
        (moved, left)
    }

    /// What the last look found of `session`, where that holds of it
    /// as it stands now: one found gone that has said anything since,
    /// or runs again, is stuck no more, whatever the book keeps until
    /// the next look.
    pub(super) fn of(&self, session: &Session) -> Option<Stuck> {
        let kept = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let stuck = kept.get(&session.id)?;
        (stuck.why != Why::Gone || went_unsaid(session)).then(|| stuck.clone())
    }

    /// Keeps what `reading` holds said of each session another
    /// machine runs, in place of what the reading before held, and
    /// answers whether the two differ. What it holds of this
    /// machine's own is this node's word come back, which moves no
    /// record: the record says it from what the look found.
    fn hear(&self, reading: &Reading) -> bool {
        let far = |presence: &Presence| {
            presence.elsewhere.as_ref()?;
            let said = reading.stuck.get(&presence.session)?;
            Some((presence.session.clone(), Arc::clone(said)))
        };
        let said: Said = if reading.stuck.is_empty() {
            Said::new()
        } else {
            reading.presences.iter().filter_map(far).collect()
        };
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        let moved = *heard != said;
        if moved {
            *heard = said;
        }
        moved
    }

    /// What `session`'s record says it is stuck on: what this node
    /// finds of it ([`Self::of`]), and where it finds nothing of one
    /// that runs on another machine, what that machine's node said,
    /// whole.
    pub(super) fn shown(&self, session: &Session) -> Option<Value> {
        if let Some(stuck) = self.of(session) {
            return Some(json_of(&stuck));
        }
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.get(&session.id).map(|said| Value::clone(said))
    }

    /// The sessions this node's last look found stuck.
    fn found(&self) -> Vec<String> {
        let kept = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        kept.keys().cloned().collect()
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
        let (moved, left) = self.stuck.keep(found);
        for session in left {
            self.store.say_stuck(&session, None);
        }
        self.say_stuck(|| sessions.to_vec());
        if moved {
            self.said.sessions_moved();
        }
    }

    /// Takes what `reading`, just judged, tells the node of every
    /// session at once: whether it held them all, which the record of
    /// every end heeds; what it holds said of sessions stuck, telling
    /// the watches of the sessions where that moved; and that the
    /// store be told this node's own word of each as it stands by
    /// this judgement. `sessions` are the sessions it judged, asked
    /// for only where this node finds one stuck.
    pub(super) fn heard_judged(&self, reading: &Reading, sessions: impl FnOnce() -> Vec<Session>) {
        self.ends.heard(reading.whole && !reading.left_out);
        if self.stuck.hear(reading) {
            self.said.sessions_moved();
        }
        self.say_stuck(sessions);
    }

    /// Says to the store what this node finds each session stuck on,
    /// as its record says it now ([`Book::of`]): none of one found
    /// gone that runs again, though the book keeps it until the next
    /// look. The store tells nothing where the word stands as said.
    fn say_stuck(&self, sessions: impl FnOnce() -> Vec<Session>) {
        let found = self.stuck.found();
        if found.is_empty() {
            return;
        }
        let sessions = sessions();
        for id in found {
            let session = sessions.iter().find(|one| one.id == id);
            let stuck = session.and_then(|one| self.stuck.of(one));
            self.store
                .say_stuck(&id, stuck.as_ref().map(json_of).as_ref());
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
