//! Where a node's sessions are seen, for judging carries: read of
//! the sessions as the node holds them, so none is copied to tell
//! which machine runs it.

use std::borrow::Borrow;

use super::{SessionState, stands};
use crate::carry::kept;
use crate::record::Session;
use crate::store;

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
    gone: &[store::Presence],
    now: i64,
) -> kept::Sightings {
    let pi_id = |presence: &serde_json::Value, id: &str| {
        presence
            .get("session")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(id)
            .to_owned()
    };
    let mut sightings = kept::Sightings::default();
    for one in gone {
        if let Some(machine) = &one.elsewhere {
            sightings
                .ended_on
                .entry(pi_id(&one.body, &one.session))
                .or_default()
                .insert(machine.clone());
        }
    }
    for session in sessions {
        let session: &Session = session.borrow();
        let id = pi_id(&session.presence, &session.id);
        if !stands(session) {
            if session.state == SessionState::Ended {
                let ended_on = sightings.ended_on.entry(id).or_default();
                ended_on.insert(session.machine.clone());
            }
            continue;
        }
        let ahead = i64::try_from(kept::BEGUN_AHEAD.as_millis())
            .map_or(i64::MAX, |slack| now.saturating_add(slack));
        let begun = kept::begun(&id).filter(|begun| *begun <= ahead);
        if let (Some(quest), Some(begun)) = (&session.quest, begun) {
            sightings
                .quest_on
                .entry(quest.clone())
                .or_default()
                .push((session.machine.clone(), begun));
        }
        sightings.runs_on.insert(id, session.machine.clone());
    }
    #[cfg(test)]
    LAID.set(LAID.get() + laid(&sightings));
    let running = &sightings.runs_on;
    sightings.ended_on.retain(|id, _| !running.contains_key(id));
    sightings
}
