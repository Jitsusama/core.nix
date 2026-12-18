//! A session's record as the daemon interface holds it, and what it
//! is made of: the session as its presence says it, with what only
//! this node knows of it laid beside.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{KeptSessions, Shared, json_of, millis_at, standing};
use crate::daemon;
use crate::link::stubs::RELAYED_FROM;
use crate::record::Session;
use crate::store::{Presence, Store};

mod joined;
mod opened;
mod passed;
mod stubs;
pub(super) mod written;

/// What the node keeps between asks of the sessions it lists: the
/// record last made of each, which stubs it listed a row of, and the
/// line a list last wrote of each.
#[derive(Default)]
pub(super) struct Made {
    /// The record last made of each session ([`daemon::Made`]).
    records: daemon::Made<Shown>,
    /// The stubs a row was listed of, which stay listed
    /// ([`stubs::Listed`]).
    listed: stubs::Listed,
    /// The line a list of the sessions wrote of each
    /// ([`written::Written`]).
    pub(super) written: written::Written,
}

/// What a session's record is made of, and all of it: a record made of
/// the same says the same.
#[derive(PartialEq)]
pub(super) struct Shown {
    /// The session, as its presence says it: the one the node holds,
    /// so one that stands is known for the same with none of it read.
    session: Arc<Session>,
    /// When it was heard: now, where its time reads as none, so such a
    /// record is made again at each ask, as it always was.
    heard: i64,
    /// Whether it runs on this machine.
    here: bool,
    /// How it stands ([`standing::standing`]), where it's shown at all.
    standing: Option<&'static str>,
    /// The strictest fence the node has seen it in, for one fenced here.
    fence: Option<crate::declared::Kind>,
    /// That it is stuck, as this node's last look found or its own
    /// machine's node said ([`super::stuck`]).
    stuck: Option<serde_json::Value>,
    /// Of a stub's row alone: whether a pick made of it on this
    /// machine can cross to its session ([`Shared::picks_cross`]).
    picks_cross: Option<bool>,
}

/// A session as the daemon interface holds it: its fields, whether it
/// runs here, how it stands (`standing`) where it's shown at all, the
/// fence it was seen in (`fence_shown`), that it is stuck (`stuck`)
/// where a node says so, whether a pick made here crosses to it
/// (`picks_cross`) where it is a stub's row, and the digest of what
/// a shut launcher reads of it (`told`).
fn session_record(shown: &Shown) -> (String, serde_json::Value) {
    #[cfg(test)]
    super::SESSIONS_MADE.set(super::SESSIONS_MADE.get() + 1);
    let kind = "session";
    let mut fields = json_of(&*shown.session);
    if let Some(fields) = fields.as_object_mut() {
        fields.insert("here".to_owned(), shown.here.into());
        if let Some(stands) = shown.standing {
            fields.insert("standing".to_owned(), stands.into());
        }
        if let Some(fence) = shown.fence {
            fields.insert("fence_shown".to_owned(), serde_json::json!(fence));
        }
        if let Some(stuck) = &shown.stuck {
            fields.insert("stuck".to_owned(), stuck.clone());
        }
        if let Some(crosses) = shown.picks_cross {
            fields.insert("picks_cross".to_owned(), crosses.into());
        }
    }
    let told = standing::told(&fields);
    if let Some(fields) = fields.as_object_mut() {
        fields.insert("told".to_owned(), told.into());
    }
    let record = daemon::record(kind, &shown.session.id, shown.heard, fields);
    (daemon::key(kind, &shown.session.id), record)
}

impl<S: Store> Shared<S> {
    /// The realm's sessions as the daemon interface holds them, each
    /// record the one last made of it ([`daemon::Made`]) while all it
    /// says stands: its presence, how it stands given the sessions
    /// parked here, the fence the node has seen it in, and whether
    /// a node says it is stuck. What each is made of is read
    /// first, so nothing is asked of the node while the records are
    /// made. A stub's row says besides whether a pick made here can
    /// cross to it, read once for them all and only where one is
    /// listed.
    pub(super) fn session_records(&self) -> BTreeMap<String, daemon::Record> {
        let parked = self.parks_here();
        let sessions = self.sessions_shown();
        let crosses = std::cell::OnceCell::new();
        let shown: Vec<(String, Shown)> = sessions
            .into_iter()
            .map(|session| {
                let here = session.machine == self.machine;
                let relayed = !here && session.presence.get(RELAYED_FROM).is_some();
                let shown = Shown {
                    picks_cross: relayed.then(|| *crosses.get_or_init(|| self.picks_cross())),
                    heard: millis_at(&session.at),
                    here,
                    standing: standing::standing(&session, here, &parked, &self.boot),
                    fence: (self.fences.strictest(&session.id).ok())
                        .filter(|kind| here && *kind > crate::declared::Kind::None),
                    stuck: self.stuck.shown(&session),
                    session,
                };
                (shown.session.id.clone(), shown)
            })
            .collect();
        self.sessions_made.records.records(shown, session_record)
    }

    /// Whether the rows listed of the stubs among `presences` are
    /// other than those listed before, or stand otherwise than
    /// `last`, the judgement before, read them ([`stubs::moved`]);
    /// and keeps which are listed now.
    pub(super) fn rows_moved(&self, presences: &[Presence], last: &KeptSessions) -> bool {
        stubs::moved(presences, last, &self.machine, &self.sessions_made.listed)
    }

    /// The sessions a list of them is made of: those the node
    /// judges, as it holds them, and after them the row of each stub
    /// the last judgement read that says a want or a look
    /// ([`stubs`]), but one whose session the node judges too. A
    /// row is in no list but this, so what judges this machine's
    /// sessions never meets one. One that was listed stays listed
    /// while its stub is told and lives, wanting nothing once it
    /// says no want and no look. A row whose stub says what joins
    /// its session says the words that open it through the node
    /// that told the stub ([`opened`]), while a link of this
    /// node's reaches that one.
    pub(super) fn sessions_shown(&self) -> Vec<Arc<Session>> {
        let mut sessions = self.lock().state.shared_sessions();
        let opens = |teller: &str, held: (&str, &str)| {
            let there = self.asks.there(teller)?;
            opened::words(&self.realm, held, (teller, &*there))
        };
        let listed = &self.sessions_made.listed;
        let rows = stubs::rows(&self.judgements.last(), &self.machine, &opens, listed);
        let judged = |row: &Arc<Session>| sessions.iter().any(|one| one.id == row.id);
        let rows: Vec<_> = rows.into_iter().filter(|row| !judged(row)).collect();
        sessions.extend(rows);
        sessions
    }
}

#[cfg(test)]
mod tests {
    mod joined;
    mod rows;
}
