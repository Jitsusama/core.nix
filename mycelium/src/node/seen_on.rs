//! Where a node's sessions are seen, for judging carries: read of
//! the sessions as the node holds them, so none is copied to tell
//! which machine runs it. With it, what only this machine's handover
//! shows of a carry.

use std::borrow::Borrow;

use super::{SessionState, Shared, stands};
use crate::carry::{kept, through};
use crate::record::Session;
use crate::store::{self, Store};

impl<S: Store> Shared<S> {
    /// What only this machine's handover shows of `carry`: whether its
    /// session refused, saying why, and whether it left.
    pub(super) fn handed(&self, carry: &kept::Kept) -> kept::Seen {
        let session = carry.said("session");
        let Some(handover) = self
            .scratch
            .as_ref()
            .map(|scratch| through::handover(scratch, carry.said("quest"), &self.hostname))
        else {
            return kept::Seen::default();
        };
        kept::Seen {
            refused: through::refused(&handover, session, carry.at, &self.unreadable, |error| {
                said!("a carry's refusal couldn't be read: {error}");
            }),
            left: through::left(&handover, session, carry.at),
            ..kept::Seen::default()
        }
    }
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
    let running = &sightings.runs_on;
    sightings.ended_on.retain(|id, _| !running.contains_key(id));
    sightings
}
