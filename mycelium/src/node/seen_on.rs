//! Where a node's sessions are seen, for judging carries: read of
//! the sessions as the node holds them, so none is copied to tell
//! which machine runs it, and for the carries' records, built at
//! each word a session says, of the sessions and the quests their
//! carries name alone. With it, what only this machine knows of a
//! carry it kept.

use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};

use super::carried::order_stands;
use super::{SessionState, Shared, stands};
use crate::carry::{kept, through};
use crate::record::Session;
use crate::store::{self, Store};

impl<S: Store> Shared<S> {
    /// What only this machine knows of `carry`. By its handover:
    /// whether its session refused, saying why, and whether it left.
    /// By what the node of the machine it went to answered when this
    /// node last asked after it ([`Self::ask_unbegun`]): whether the
    /// hold its arrival started in still runs there. A carry kept as
    /// failed is asked after only at its answer step, and a node
    /// started again knows no answer until it has asked once more.
    /// A refusal of an order that stood is read only where its
    /// session didn't then go ([`order_stands::went`]).
    pub(super) fn handed(&self, carry: &kept::Kept) -> kept::Seen {
        let arriving = self.unbegun.arriving(&carry.id);
        let session = carry.said("session");
        let Some(handover) = self
            .scratch
            .as_ref()
            .map(|scratch| through::handover(scratch, carry.said("quest"), &self.machine))
        else {
            return kept::Seen {
                arriving,
                ..kept::Seen::default()
            };
        };
        let refused = || {
            through::refused(&handover, session, carry.at, &self.unreadable, |error| {
                said!("a carry's refusal couldn't be read: {error}");
            })
        };
        let went = order_stands::went(carry, through::left_at(&handover, session));
        kept::Seen {
            refused: if went { None } else { refused() },
            left: through::left(&handover, session, carry.at),
            arriving,
            ..kept::Seen::default()
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How many sightings this thread laid down for judging carries:
    /// a session where it runs, one where it ended, one of a quest.
    /// For the tests that hold the carries' records to the sessions
    /// and the quests their carries name.
    pub(super) static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many sightings `sightings` holds, each machine a session ended
/// on and each session of a quest counted.
#[cfg(test)]
fn laid(sightings: &kept::Sightings) -> usize {
    let ended = sightings.ended_on.values();
    let ended: usize = ended.map(std::collections::BTreeSet::len).sum();
    let quests: usize = sightings.quest_on.values().map(Vec::len).sum();
    sightings.runs_on.len() + ended + quests
}

/// The sessions and the quests some carries name, which is all a
/// carry is judged by of what the node sees ([`kept::Sightings::seen`]).
pub(super) struct Named<'a> {
    /// The sessions, by the ids the carries keep.
    sessions: HashSet<&'a str>,
    /// The quests, one that names none read as the empty name, which
    /// no carry is judged by.
    quests: HashSet<&'a str>,
}

impl<'a> Named<'a> {
    /// What `carries` name.
    fn by(carries: impl IntoIterator<Item = &'a kept::Kept>) -> Self {
        let (mut sessions, mut quests) = (HashSet::new(), HashSet::new());
        for carry in carries {
            sessions.insert(carry.said("session"));
            quests.insert(carry.said("quest"));
        }
        Self { sessions, quests }
    }
}

/// The id a session's pi names it by, where its presence says one,
/// else its own.
fn pi_id<'a>(presence: &'a serde_json::Value, id: &'a str) -> &'a str {
    let named = presence.get("session");
    named.and_then(serde_json::Value::as_str).unwrap_or(id)
}

/// Where `sessions`, and the sessions other machines ran that were let go
/// here as `gone`, are seen, for judging carries: each running or parked,
/// by its pi session's id where its presence names one, on its machine;
/// each ended, on every machine it is seen ended on; and each quest, on
/// every machine a session of it runs or is parked on, with when that
/// session was begun where its id says ([`kept::begun`]) and that is no
/// further past `now`, in milliseconds since the epoch, than
/// [`kept::BEGUN_AHEAD`]. A session seen running anywhere isn't taken as
/// ended, though another sighting says it is.
pub(super) fn sightings_of(
    sessions: impl IntoIterator<Item = impl Borrow<Session>>,
    gone: &[store::LetGo],
    now: i64,
) -> kept::Sightings {
    let mut sightings = held(sessions, now, None);
    let_go(&mut sightings, gone, None);
    settled(sightings)
}

/// As [`sightings_of`], of the sessions and the quests `named` names
/// alone, which is all a carry naming them is judged by: no other
/// session is laid down, and those let go, which `gone` reads, are
/// read only where a session named is seen neither running nor
/// parked, since one that is isn't taken as ended.
fn sightings_named(
    sessions: impl IntoIterator<Item = impl Borrow<Session>>,
    gone: impl FnOnce() -> Vec<store::LetGo>,
    now: i64,
    named: &Named<'_>,
) -> kept::Sightings {
    let mut sightings = held(sessions, now, Some(named));
    let runs = |id: &&str| sightings.runs_on.contains_key(*id);
    if !named.sessions.iter().all(runs) {
        let_go(&mut sightings, &gone(), Some(named));
    }
    settled(sightings)
}

/// Where `sessions` are seen as the node holds them, as
/// [`sightings_of`] says, those `named` names alone where it is given.
fn held(
    sessions: impl IntoIterator<Item = impl Borrow<Session>>,
    now: i64,
    named: Option<&Named<'_>>,
) -> kept::Sightings {
    let ahead = i64::try_from(kept::BEGUN_AHEAD.as_millis())
        .map_or(i64::MAX, |slack| now.saturating_add(slack));
    let mut sightings = kept::Sightings::default();
    for session in sessions {
        let session: &Session = session.borrow();
        let id = pi_id(&session.presence, &session.id);
        let of_session = named.is_none_or(|named| named.sessions.contains(id));
        if !stands(session) {
            if of_session && session.state == SessionState::Ended {
                let ended_on = sightings.ended_on.entry(id.to_owned()).or_default();
                ended_on.insert(session.machine.clone());
            }
            continue;
        }
        let of_quest =
            |quest: &&String| named.is_none_or(|named| named.quests.contains(quest.as_str()));
        let begun = || kept::begun(id).filter(|begun| *begun <= ahead);
        if let Some(quest) = session.quest.as_ref().filter(of_quest)
            && let Some(begun) = begun()
        {
            let quest_on = sightings.quest_on.entry(quest.clone()).or_default();
            quest_on.push((session.machine.clone(), begun));
        }
        if of_session {
            let runs_on = &mut sightings.runs_on;
            runs_on.insert(id.to_owned(), session.machine.clone());
        }
    }
    sightings
}

/// Adds to `sightings` each session of `gone`, let go here, as ended
/// on the machine that ran it, those `named` names alone where it is
/// given: by the id its pi names it by, which the store keeps beside
/// its presence, so none is read for it.
fn let_go(sightings: &mut kept::Sightings, gone: &[store::LetGo], named: Option<&Named<'_>>) {
    for one in gone {
        let id = one.pi_id();
        if named.is_none_or(|named| named.sessions.contains(id)) {
            let ended_on = sightings.ended_on.entry(id.to_owned()).or_default();
            ended_on.insert(one.machine.clone());
        }
    }
}

/// `sightings` with no session seen running, or parked, taken as
/// ended, though another sighting says it is.
fn settled(mut sightings: kept::Sightings) -> kept::Sightings {
    #[cfg(test)]
    LAID.set(LAID.get() + laid(&sightings));
    let running = &sightings.runs_on;
    sightings.ended_on.retain(|id, _| !running.contains_key(id));
    sightings
}

impl<S: Store> Shared<S> {
    /// Where the node's state sees each session, by its id, and each
    /// quest, for judging carries, with the sessions other machines ran
    /// that it let go as ended.
    pub(super) fn sightings(&self) -> kept::Sightings {
        let sessions = self.lock().state.shared_sessions();
        sightings_of(
            sessions,
            &self.store.gone_when(),
            jiff::Timestamp::now().as_millisecond(),
        )
    }

    /// As [`Shared::sightings`], for judging `carries` alone: of the
    /// sessions and the quests they name, and of nothing where there
    /// are none. The carries' records are built at each word a session
    /// says, and a node of 349 sessions that showed one carry laid down
    /// where every session ran, and read every session let go in the
    /// week, each second to judge it.
    pub(super) fn sightings_for<'a>(
        &self,
        carries: impl IntoIterator<Item = &'a kept::Kept>,
    ) -> kept::Sightings {
        let named = Named::by(carries);
        if named.sessions.is_empty() {
            return kept::Sightings::default();
        }
        let sessions = self.lock().state.shared_sessions();
        let now = jiff::Timestamp::now().as_millisecond();
        sightings_named(sessions, || self.store.gone_when(), now, &named)
    }

    /// Where each of `sessions` seen running, or parked, runs, by its
    /// id: of those sessions alone, and with no session let go read,
    /// since one that runs nowhere is in it as none.
    pub(super) fn where_run<'a>(
        &self,
        sessions: impl IntoIterator<Item = &'a str>,
    ) -> HashMap<String, String> {
        let named = Named {
            sessions: sessions.into_iter().collect(),
            quests: HashSet::new(),
        };
        if named.sessions.is_empty() {
            return HashMap::new();
        }
        let sessions = self.lock().state.shared_sessions();
        held(
            sessions,
            jiff::Timestamp::now().as_millisecond(),
            Some(&named),
        )
        .runs_on
    }

    /// The sessions this machine's own book holds as running, or
    /// parked to run again, each by the id its pi names it by: its
    /// own presences read from its store, and never what another
    /// machine's node told of where a session runs. A session whose
    /// hold here is claimed for its carry is left out: that copy is
    /// the carry's own to end, and no session that stands here
    /// (28458c52).
    pub(super) fn stand_here(&self) -> HashSet<String> {
        let named = |one: &store::Presence| pi_id(&one.body, &one.session).to_owned();
        let claimed = self.carries_claimed();
        // A carry is named by its session, a colon and when it was
        // ordered.
        let left = |id: &String| {
            let its = |carry: &String| {
                (carry.strip_prefix(id.as_str())).is_some_and(|at| at.starts_with(':'))
            };
            claimed.iter().any(its)
        };
        let standing = self.standing();
        standing.iter().map(named).filter(|id| !left(id)).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::json;

    use super::*;
    use crate::store::{LetGo, Written};

    // A carry keeps its session by the id its pi names it by, and the
    // carries are judged at each word a session says: so a session
    // let go is laid down by that id, which the store keeps beside
    // what its presence says, and no presence is read for it.
    #[test]
    fn a_session_let_go_is_laid_down_by_its_pis_id_with_no_presence_read() {
        let gone_as = |session: &str, said: serde_json::Value| LetGo {
            session: session.to_owned(),
            machine: "tern".to_owned(),
            at: 0,
            written: Written::of(&said),
        };
        let gone = [
            gone_as("lane-1", json!({"session": "pi-1"})),
            gone_as("lane-2", json!({"title": "none said"})),
        ];
        let before = Written::reads();
        let sightings = sightings_of(Vec::<Session>::new(), &gone, 0);
        assert_eq!(
            Written::reads(),
            before,
            "no presence is read to lay them down"
        );
        let ended: BTreeSet<&str> = sightings.ended_on.keys().map(String::as_str).collect();
        assert_eq!(
            ended,
            BTreeSet::from(["lane-2", "pi-1"]),
            "each by its pi's id where its presence says one, else by its own"
        );
    }
}
