//! The sessions a link let go, as the `gone` kind lists them: a
//! session another machine ran whose presence a link dropped here,
//! with the machine whose link let it go, the presence that machine
//! last said, whole, and since when.
//!
//! A record says a link let the session's presence go here; it does
//! not say the session ended. A link lets a presence go as the
//! machine it is with says the session ended, and as that machine
//! names it no more when a link with it begins again, so this judges
//! nothing of which: what ended is the `end` kind's to say, and
//! nothing that purges, claims or tells reads this one. Nor is it the
//! word `gone` a session's `stuck` says, which is of a session this
//! machine ran.
//!
//! A session is listed once, by the later word where the links of two
//! machines let it go, and only while no presence of it stands in the
//! node's reading: one a link carries again, from whichever machine,
//! is listed no more as it is asked. The store keeps a let-go for as
//! long as it keeps any ([`crate::store::Store::gone_when`]), and the
//! record goes with it.
//!
//! The node takes the let-gos in at its minute's look and tells who
//! watches the kind where what is listed moved since the look before.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};
use tokio::sync::watch;

use crate::record::Session;
use crate::store::LetGo;

/// The kind its records are listed and watched by.
pub const KIND: &str = "gone";

/// The fields of its records that move: all but the session, since a
/// later let-go by another machine's link changes the rest.
pub const LIVE: [&str; 3] = ["machine", "presence", "since"];

/// The sessions let go that the node's last look listed, by session.
type Listed = BTreeMap<String, LetGo>;

/// The sessions let go as the node's last look took them in.
pub struct LetGone {
    listed: Mutex<Listed>,
    /// Told each time a look lists other than the look before.
    said: watch::Sender<u64>,
}

impl Default for LetGone {
    fn default() -> Self {
        Self {
            listed: Mutex::default(),
            said: watch::Sender::new(0),
        }
    }
}

impl LetGone {
    /// A watch told each time a look lists other than the look before.
    pub fn told(&self) -> watch::Receiver<u64> {
        self.said.subscribe()
    }

    /// Takes in `let_go`, what the store answers it let go, beside
    /// the sessions `standing` in the node's reading, and tells who
    /// watches where what is listed moved.
    pub fn look(&self, let_go: Vec<LetGo>, standing: &[Session]) {
        let now = listed(let_go, standing);
        let mut before = self.listed.lock().unwrap_or_else(PoisonError::into_inner);
        let moved = *before != now;
        *before = now;
        drop(before);
        if moved {
            self.said.send_modify(|told| *told += 1);
        }
    }

    /// The records of the sessions the last look listed, by key, less
    /// each that stands among `standing` as this is asked. Each
    /// presence is read after what is listed is let go of, so the
    /// minute's look waits on no reading.
    pub fn records(&self, standing: &[Session]) -> BTreeMap<String, Value> {
        let listed = self.listed.lock().unwrap_or_else(PoisonError::into_inner);
        let asked = (listed.values()).filter(|one| !stands(standing, &one.session));
        let asked: Vec<LetGo> = asked.cloned().collect();
        drop(listed);
        let keyed = |one: &LetGo| {
            let key = crate::daemon::key(KIND, &one.session);
            (key, record(&one.session, one))
        };
        asked.iter().map(keyed).collect()
    }
}

/// Whether a presence of `session` is among `standing`.
fn stands(standing: &[Session], session: &str) -> bool {
    standing.iter().any(|one| one.id == session)
}

/// The latest let-go of each session in `let_go` of which no presence
/// is among `standing`: the later of two the same millisecond is the
/// one the store answers after.
fn listed(let_go: Vec<LetGo>, standing: &[Session]) -> Listed {
    let mut latest = Listed::new();
    for one in let_go {
        let session = &one.session;
        let later = latest.get(session).is_none_or(|kept| one.at >= kept.at);
        if later && !stands(standing, session) {
            latest.insert(session.clone(), one);
        }
    }
    latest
}

/// The record of `session`, let go as `one` says, heard when it was:
/// its presence read for this record alone, since what is listed is
/// kept as the store keeps it, as text.
fn record(session: &str, one: &LetGo) -> Value {
    let mut fields = json!({"session": session, "machine": one.machine, "since": one.at});
    fields["presence"] = one.written.read();
    crate::daemon::record(KIND, session, one.at, fields)
}
