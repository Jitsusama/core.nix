//! Which sessions this node says are stuck, and why
//! ([`crate::record::stuck`]): one of this machine's whose process
//! went with nothing said of its end, one whose carry this node
//! ordered and judges stuck, and one whose connection closed while
//! the hold it ran in runs a program in which nothing presents.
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
//! One not presenting waits on no minute: the judge of a worker's
//! connections ([`super::worker`]) says it here the moment it judges
//! so and takes it back the moment its hold presents, parks or ends
//! ([`Shared::says_not_presenting`]), and it is kept apart from what
//! a look finds, which a look puts in place whole. What a look finds
//! of a session stands over it.
//!
//! A session knows what no node reads of it, as a question nobody
//! answered, and says so in its own presence
//! ([`Stuck::by_session`]). Each judgement of the sessions reads
//! that word of every living session of this machine, and the node
//! says it in the session's record and to its store as it says what
//! it finds itself, where it finds nothing of the session: its own
//! finding stands over the session's word. A word said again with
//! only its moment moved stands as it was held, since a session at
//! rest says its word again after each run.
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
//!
//! That reading holds what an end of a link in this node's own
//! process heard. The end of a link the other machine dialled runs
//! apart, as SSH starts it, and what it hears is in its own memory,
//! so it says all of it to this node with how its lines fared
//! ([`crate::wire::Fared`]), and the book keeps that by the machine
//! that said it, in memory alone ([`Shared::end_says_stuck`]). A
//! session's record says it where neither this node nor an end in
//! its process says a word of the session, and only of a session
//! that machine's presence says. Such a word holds while its end
//! keeps saying it: it is let go once the end has said nothing of
//! the sessions stuck for as long as its word of a line held back
//! counts ([`SAID_WITHIN`]), so it goes with a link that ended and
//! with an end that says its lines and nothing of the sessions, as
//! one from before this does; and what was said of a session is
//! let go as that session reads out of reach.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;
use tokio::time::Instant;

use super::ended::every::{Ending, Stood};
use super::nowhere::SAID_WITHIN;
use super::{ENDS_SETTLE, Shared, ended, json_of, shown_since};
use crate::carry::kept;
use crate::record::stuck::{Stuck, Why};
use crate::record::{Session, State};
use crate::store::stuck::Said;
use crate::store::{Presence, Reading, Store};
use crate::wire;

/// What the ends of links that run apart from this node said, by
/// each link's far machine: when its end last said what that
/// machine's sessions are stuck on, and all it said then.
type Apart = BTreeMap<String, (Instant, wire::Stuck)>;

/// The sessions said to be stuck, as a session's record tells it.
#[derive(Default)]
pub(super) struct Book {
    /// Those this node says are stuck, by id, as its last look found
    /// them.
    found: Mutex<HashMap<String, Stuck>>,
    /// Those the judge of a worker's connections says are not
    /// presenting now, by id, each until that judge takes it back.
    unpresenting: Mutex<HashMap<String, Stuck>>,
    /// Those of them whose word weighs above nothing by parked
    /// sessions alone, by id, each until its judge takes the word
    /// back or a look finds nothing hanging on it any more.
    by_parked: Mutex<HashSet<String>>,
    /// What the reading last judged held said of each session
    /// another machine runs.
    heard: Mutex<Said>,
    /// What each living session of this machine says of itself in
    /// its presence, by id, as the reading last judged held it; a
    /// word said again for the same cause on the same line as it
    /// was first held.
    own: Mutex<HashMap<String, Stuck>>,
    /// What the end of each link that runs apart from this node
    /// last said its far machine says of that machine's sessions.
    apart: Mutex<Apart>,
}

impl Book {
    /// Keeps `found` in place of what the look before found, and
    /// answers whether the two differ, with the sessions found
    /// before and no more.
    fn keep(&self, found: HashMap<String, Stuck>) -> (bool, Vec<String>) {
        let mut kept = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let stands = self.unpresenting();
        let left = (kept.keys()).filter(|id| !found.contains_key(*id) && !stands.contains_key(*id));
        let left: Vec<String> = left.cloned().collect();
        let moved = *kept != found;
        *kept = found;
        (moved, left)
    }

    /// What the last look found of `session`, where that holds of it
    /// as it stands now: one found gone that has said anything since,
    /// or runs again, is stuck no more, whatever the book keeps until
    /// the next look. Where this node finds nothing of it, what the
    /// session says of itself.
    pub(super) fn of(&self, session: &Session) -> Option<Stuck> {
        let kept = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let found = (kept.get(&session.id))
            .filter(|stuck| stuck.why != Why::Gone || went_unsaid(session))
            .cloned();
        drop(kept);
        found
            .or_else(|| self.unpresenting().get(&session.id).cloned())
            .or_else(|| self.own().get(&session.id).cloned())
    }

    /// What each living session of this machine says of itself, by
    /// id.
    fn own(&self) -> MutexGuard<'_, HashMap<String, Stuck>> {
        self.own.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps what `reading` holds each living session of this
    /// machine saying of itself ([`Stuck::by_session`]), in place of
    /// what the reading before held, and answers whether the two
    /// differ, with the sessions that said a word before and say
    /// none now. A word said again for the cause and on the line it
    /// is held with stands as held, its moment with it, so a moment
    /// that moves alone moves nothing.
    fn hear_own(&self, reading: &Reading) -> (bool, Vec<String>) {
        let mut kept = self.own();
        let says = |presence: &Presence| {
            if presence.elsewhere.is_some() || !presence.lives {
                return None;
            }
            let said = Stuck::by_session(presence.body.get("stuck")?)?;
            let held = (kept.get(&presence.session))
                .filter(|held| held.why == said.why && held.of == said.of);
            Some((presence.session.clone(), held.cloned().unwrap_or(said)))
        };
        let now: HashMap<String, Stuck> = reading.presences.iter().filter_map(says).collect();
        let left = kept.keys().filter(|id| !now.contains_key(*id));
        let left: Vec<String> = left.cloned().collect();
        let moved = *kept != now;
        *kept = now;
        (moved, left)
    }

    /// Those the judge says are not presenting now, by id.
    fn unpresenting(&self) -> MutexGuard<'_, HashMap<String, Stuck>> {
        (self.unpresenting.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// Those whose word weighs by parked sessions alone, by id.
    fn by_parked(&self) -> MutexGuard<'_, HashSet<String>> {
        (self.by_parked.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `stuck` as what the judge says of `session`, or that it
    /// says nothing of it, and answers whether that differs from what
    /// it said before, and whether a look's own finding of that
    /// session stands over it. A word taken back is kept as weighing
    /// by parked sessions no more.
    fn judged(&self, session: &str, stuck: Option<Stuck>) -> (bool, bool) {
        let stuck_gone = stuck.is_none();
        let mut kept = self.unpresenting();
        let moved = match stuck {
            Some(stuck) => kept.insert(session.to_owned(), stuck.clone()) != Some(stuck),
            None => kept.remove(session).is_some(),
        };
        drop(kept);
        if stuck_gone {
            self.by_parked().remove(session);
        }
        let found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        (moved, found.contains_key(session))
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

    /// What the ends of links apart said, by far machine.
    fn apart(&self) -> MutexGuard<'_, Apart> {
        self.apart.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `said` as all that `machine` says its sessions are
    /// stuck on, as the end of a link with it that runs apart from
    /// this node said at `now`, in place of all that end said
    /// before, and answers whether what is kept differs. One that
    /// names no session keeps nothing of the machine.
    fn say_apart(&self, machine: &str, said: wire::Stuck, now: Instant) -> bool {
        let mut kept = self.apart();
        if said.is_empty() {
            return kept.remove(machine).is_some();
        }
        let moved = (kept.get(machine)).is_none_or(|(_, before)| *before != said);
        kept.insert(machine.to_owned(), (now, said));
        moved
    }

    /// Lets go what each end apart said that has said nothing of
    /// the sessions stuck for [`SAID_WITHIN`] by `now`, and answers
    /// whether any went.
    fn lapse_apart(&self, now: Instant) -> bool {
        let mut kept = self.apart();
        let before = kept.len();
        kept.retain(|_, (said, _)| now.saturating_duration_since(*said) < SAID_WITHIN);
        kept.len() != before
    }

    /// Lets go what an end apart said of each session `reading`
    /// holds out of reach, and answers whether any went: a word
    /// from before a session went is not read once it is in reach
    /// again.
    fn unreached_apart(&self, reading: &Reading) -> bool {
        let mut kept = self.apart();
        let mut went = false;
        for presence in &reading.presences {
            let (Some(machine), Some(_)) = (&presence.elsewhere, presence.unreachable_since) else {
                continue;
            };
            let said = kept.get_mut(machine);
            went |= said.is_some_and(|(_, said)| said.remove(&presence.session).is_some());
        }
        went
    }

    /// What `session`'s record says it is stuck on: what this node
    /// finds of it ([`Self::of`]), and where it finds nothing of one
    /// that runs on another machine, what that machine's node said,
    /// whole: as an end in this node's process heard it, or else as
    /// the end of a link with that machine that runs apart said it,
    /// which is read of no session out of reach.
    pub(super) fn shown(&self, session: &Session) -> Option<Value> {
        if let Some(stuck) = self.of(session) {
            return Some(json_of(&stuck));
        }
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(said) = heard.get(&session.id) {
            return Some(Value::clone(said));
        }
        drop(heard);
        if session.state == State::Unreachable {
            return None;
        }
        let apart = self.apart();
        let (_, said) = apart.get(&session.machine)?;
        said.get(&session.id).cloned()
    }

    /// The sessions this node's last look found stuck, and each the
    /// judge says is not presenting with what it says of it.
    fn found(&self) -> Vec<(String, Option<Stuck>)> {
        let kept = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let stands = self.unpresenting();
        let looked = (kept.keys()).filter(|id| !stands.contains_key(*id));
        let looked = looked.map(|id| (id.clone(), None));
        let judged = (stands.iter()).map(|(id, stuck)| (id.clone(), Some(stuck.clone())));
        looked.chain(judged).collect()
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
        self.say_stuck(&left, || sessions.to_vec());
        if moved {
            self.said.sessions_moved();
        }
    }

    /// Takes what `reading`, just judged, tells the node of every
    /// session at once: whether it held them all, which the record of
    /// every end heeds; what it holds said of sessions stuck, by
    /// another machine's node and by this machine's sessions of
    /// themselves, telling the watches of the sessions where either
    /// moved; and that the store be told this node's own word of
    /// each as it stands by this judgement. `sessions` are the
    /// sessions it judged, asked for only where this node finds one
    /// stuck.
    pub(super) fn heard_judged(&self, reading: &Reading, sessions: impl FnOnce() -> Vec<Session>) {
        self.ends.heard(reading.whole && !reading.left_out);
        let (said, unsaid) = self.stuck.hear_own(reading);
        let far = self.stuck.hear(reading) | self.stuck.unreached_apart(reading);
        if far || said {
            self.said.sessions_moved();
        }
        self.say_stuck(&unsaid, sessions);
    }

    /// Takes what the end of a link with `machine` that runs apart
    /// from this node says that machine's sessions are stuck on, in
    /// place of all it said before, and tells the watches of the
    /// sessions where that moved. None is a word that says nothing
    /// of them, which leaves what the end said last to lapse. Its
    /// caller has proved who says it that link's end.
    pub(super) fn end_says_stuck(&self, machine: &str, said: Option<wire::Stuck>) {
        let moved = said.is_some_and(|said| self.stuck.say_apart(machine, said, Instant::now()));
        if moved {
            self.said.sessions_moved();
        }
    }

    /// Lets go what each end apart said of the sessions stuck that
    /// it has not said again within [`SAID_WITHIN`], and tells the
    /// watches of the sessions where any went.
    pub(super) fn lapse_stuck(&self) {
        if self.stuck.lapse_apart(Instant::now()) {
            self.said.sessions_moved();
        }
    }

    /// Says to the store what each session is stuck on as its record
    /// says it now ([`Book::of`]): what a session says of itself
    /// where this node finds nothing of it, and what this node finds,
    /// none of one found gone that runs again, though the book keeps
    /// it until the next look. Each of `unsaid`, said so before, is
    /// said so no more where neither says anything of it now. The
    /// store tells nothing where the word stands as said.
    fn say_stuck(&self, unsaid: &[String], sessions: impl FnOnce() -> Vec<Session>) {
        let found = self.stuck.found();
        let finds = |id: &String| found.iter().any(|(found, _)| found == id);
        let own = self.stuck.own().clone();
        for session in unsaid {
            if !finds(session) && !own.contains_key(session) {
                self.store.say_stuck(session, None);
            }
        }
        for (session, stuck) in &own {
            if !finds(session) {
                self.store.say_stuck(session, Some(&json_of(stuck)));
            }
        }
        if found.is_empty() {
            return;
        }
        let sessions = sessions();
        for (id, judged) in found {
            let session = sessions.iter().find(|one| one.id == id);
            // What the judge says holds of a session no judgement
            // of the sessions read, as one a short reading left out.
            let stuck = session.and_then(|one| self.stuck.of(one)).or(judged);
            self.store
                .say_stuck(&id, stuck.as_ref().map(json_of).as_ref());
        }
    }

    /// Says in the record of `session`, and to the store, that it is
    /// not presenting, as the judge of a worker's connections found
    /// it now, or with none that it says so no more; and tells the
    /// watches of the sessions where that moved. What a look found
    /// of the session stands over it, in its record and in the store,
    /// and a word taken back gives way to what the session says of
    /// itself.
    pub(super) fn says_not_presenting(&self, session: &str, stuck: Option<Stuck>) {
        let said = stuck.as_ref().map(json_of);
        let (moved, over) = self.stuck.judged(session, stuck);
        if !moved {
            return;
        }
        if !over {
            let said = said.or_else(|| self.stuck.own().get(session).map(json_of));
            self.store.say_stuck(session, said.as_ref());
        }
        self.said.sessions_moved();
    }

    /// The sessions the judge says are not presenting now.
    pub(super) fn said_not_presenting(&self) -> Vec<String> {
        self.stuck.unpresenting().keys().cloned().collect()
    }

    /// Keeps whether the word the judge says of `session` weighs
    /// above nothing by parked sessions alone, as it is weighed. It
    /// is kept no longer than the word: the judge taking that back
    /// lets it go.
    pub(super) fn weighs_by_parked(&self, session: &str, alone: bool) {
        let mut kept = self.stuck.by_parked();
        if alone {
            kept.insert(session.to_owned());
        } else {
            kept.remove(session);
        }
    }

    /// Each session the judge says is not presenting now whose word
    /// weighs by parked sessions alone, with that word.
    pub(super) fn weighing_by_parked(&self) -> Vec<(String, Stuck)> {
        // Each is held shut alone, and let go before the other.
        let kept: Vec<String> = self.stuck.by_parked().iter().cloned().collect();
        if kept.is_empty() {
            return Vec::new();
        }
        let said = self.stuck.unpresenting();
        (kept.into_iter())
            .filter_map(|session| {
                let stuck = said.get(&session)?.clone();
                Some((session, stuck))
            })
            .collect()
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
        let sightings = self.sightings_for(&carries);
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
