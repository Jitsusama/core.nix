//! What of a living session's presence a far end reads, so that a link
//! sends one again only when that moves, and no oftener than every ten
//! seconds, the latest body going when the time comes.
//!
//! A presence is written each time anything in it moves, and most moves
//! are of fields that tick as a session works. Each far reader of another
//! machine's presences decided what is left out of the comparison:
//!
//! - `owner` goes unread, since a far end's store takes it out of each
//!   presence a link writes and puts its machine there instead.
//! - `at` goes unread as a reason to send: the node's records take it as
//!   when a far session was last heard, and the harness reads it only of
//!   presences with an owner, which far ones lack. It still goes in each
//!   body sent, so a far end hears it as of the last change it reads.
//! - Of `usage`, only `context`, `pi.cost.usd.today`, `turns.today` and
//!   `turns.last.at` are read, by the launcher's lists (the networks'
//!   `Usage::of` and `kept::PRESENCE`); the harness reads only its own
//!   session's usage.
//! - What a session says under the link's own fields, which never goes.
//!
//! Every other field is read somewhere far, and so is compared: mesh
//! routing reads `addresses`, `groups` and `stops`; the node's session
//! records read `title`, `worksOn`, `state`, `busy`, `step`, `since`,
//! `quest`, `owns`, `wants`, `landings`, `doing`, `events`, `hosted` and
//! `orchestratedBy`; the launcher's lists read `cwd`, `paused`,
//! `questInfo`, `repo`, `shares`, `subjects` and `trees`; carries read
//! `driven`; placement reads `fence`; wakes read `wake`; and the harness's
//! peer list reads `stepDetail` and the rest. A field no reader is known
//! to leave unread is compared, so a new one still goes.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::time::{Duration, Instant};

use crate::mesh;

/// The least time between two sends of one session's presence over a
/// link, when only what it says has moved.
pub const PACE: Duration = Duration::from_secs(10);

/// The fields of a presence no far reader takes as news.
const UNREAD: [&str; 4] = ["at", "owner", mesh::HELD_AS, mesh::STARTED_BY_AS];

/// A living session's presence as last sent: its body, what of it far
/// readers read, the leases it holds, the id its holder keeps it by and
/// who started it, as its node names them.
#[derive(Debug)]
pub struct Said {
    /// Its body, shared with the store's reading of it, so one unchanged
    /// is known by pointer and never read again.
    pub body: Arc<Value>,
    /// What of its body far readers read.
    pub read: Value,
    /// The leases it holds.
    pub leases: Vec<Value>,
    /// The id its holder keeps it by.
    pub held: Option<String>,
    /// Who started it, as its node's book names them.
    pub started_by: Option<String>,
}

impl Said {
    /// A presence as it would be sent now, its read judged from `body`.
    #[must_use]
    pub fn of(
        body: Arc<Value>,
        leases: Vec<Value>,
        held: Option<String>,
        started_by: Option<String>,
    ) -> Self {
        Self {
            read: read(&body),
            body,
            leases,
            held,
            started_by,
        }
    }

    /// How a link sends this, last having sent `before`.
    #[must_use]
    pub fn after(&self, before: Option<&Self>) -> Going {
        match before {
            None => Going::AtOnce,
            Some(before)
                if before.leases != self.leases
                    || before.held != self.held
                    || before.started_by != self.started_by =>
            {
                Going::AtOnce
            }
            Some(before) if Arc::ptr_eq(&before.body, &self.body) || before.read == self.read => {
                Going::Not
            }
            Some(_) => Going::Paced,
        }
    }
}

/// How a session's presence goes over a link.
#[derive(Debug, PartialEq, Eq)]
pub enum Going {
    /// Now, since it is new, or its leases, holder or starter moved.
    AtOnce,
    /// When its pace allows, since only what it says moved.
    Paced,
    /// Not at all, since nothing a far end reads moved.
    Not,
}

/// What of a presence's `body` far readers read: all but its unread
/// fields, and of its usage only what the launcher's lists show.
#[must_use]
pub fn read(body: &Value) -> Value {
    let mut read = body.clone();
    if let Some(fields) = read.as_object_mut() {
        for name in UNREAD {
            fields.remove(name);
        }
        if let Some(usage) = fields.get_mut("usage") {
            let shown = json!({
                "context": usage["context"].clone(),
                "pi.cost.usd": {"today": usage["pi.cost.usd"]["today"].clone()},
                "turns": {
                    "today": usage["turns"]["today"].clone(),
                    "last": {"at": usage["turns"]["last"]["at"].clone()},
                },
            });
            *usage = shown;
        }
    }
    read
}

/// When a link last sent each session's presence, and the sessions it
/// holds back until their pace allows.
#[derive(Debug, Default)]
pub struct Pacing {
    /// When each session's presence last went.
    sent: BTreeMap<String, Instant>,
    /// When each session held back may go.
    held: BTreeMap<String, Instant>,
}

impl Pacing {
    /// Whether `session`'s presence may go at `now`; when it may not, it
    /// is held back until it may.
    pub fn allows(&mut self, session: &str, now: Instant) -> bool {
        match self.sent.get(session) {
            Some(last) if now < *last + PACE => {
                self.held.insert(session.to_owned(), *last + PACE);
                false
            }
            _ => true,
        }
    }

    /// Marks `session`'s presence sent at `now`.
    pub fn sent(&mut self, session: &str, now: Instant) {
        self.sent.insert(session.to_owned(), now);
        self.held.remove(session);
    }

    /// Lets go of `session` held back, since it has nothing new to send.
    pub fn settled(&mut self, session: &str) {
        self.held.remove(session);
    }

    /// Forgets `session`, which ended.
    pub fn ended(&mut self, session: &str) {
        self.sent.remove(session);
        self.held.remove(session);
    }

    /// When the first session held back may go, if any is.
    #[must_use]
    pub fn due(&self) -> Option<Instant> {
        self.held.values().min().copied()
    }
}

/// Waits until `due`, or for ever when nothing is.
pub async fn until(due: Option<Instant>) {
    match due {
        Some(due) => tokio::time::sleep_until(due).await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticking_fields_read_as_nothing_moved() {
        // Proves a presence whose only moves are of fields no far reader
        // takes as news reads the same, and one whose shown usage moves
        // does not.
        let before = json!({
            "session": "16V6F4",
            "at": "2026-11-28T18:00:00Z",
            "owner": {"pid": 1},
            "usage": {"day": "2026-11-28", "today": {"input": 1}, "turns": {"today": 3}},
        });
        let ticked = json!({
            "session": "16V6F4",
            "at": "2026-11-28T18:00:05Z",
            "owner": {"pid": 2},
            "usage": {"day": "2026-11-28", "today": {"input": 9}, "turns": {"today": 3}},
        });
        let turned = json!({
            "session": "16V6F4",
            "at": "2026-11-28T18:00:05Z",
            "usage": {"turns": {"today": 4}},
        });

        assert_eq!(read(&before), read(&ticked));
        assert_ne!(read(&before), read(&turned));
    }

    #[test]
    fn a_session_sent_goes_again_only_once_its_pace_allows() {
        // Proves a session sent is held back for ten seconds, and is due
        // when those end.
        let mut pacing = Pacing::default();
        let start = Instant::now();
        assert!(pacing.allows("16V6F4", start));
        pacing.sent("16V6F4", start);

        assert!(!pacing.allows("16V6F4", start + Duration::from_secs(3)));
        assert_eq!(pacing.due(), Some(start + PACE));
        assert!(pacing.allows("16V6F4", start + PACE));
    }
}
