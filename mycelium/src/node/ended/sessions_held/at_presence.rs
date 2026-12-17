//! A session taken as its hold's own as the node keeps its presence,
//! with no wait for the next look.
//!
//! A look comes each minute, and a pi a hold was started for names
//! itself again as its first run starts, well inside that minute. A
//! session with no hold of its own then was no hold's first, so its
//! naming marked the hold it was started for
//! ([`SessionsHeld::first_of`]), and that hold was told of no asker
//! for good. The node keeps a presence said on its worker socket
//! before the session can name anything, and reads of the kernel
//! which hold the saying process runs in, so it takes the session
//! there and then, by the rule a look takes one seen as it begins:
//! held nowhere yet, and its id saying it began within
//! [`FRESH_WITHIN`](super::FRESH_WITHIN). Nothing else a look does
//! is done here: no session is moved by a command that names it, and
//! none is let go.

use std::path::Path;

use serde_json::Value;

use super::{Found, SessionHeld, SessionsHeld, fresh};

impl SessionsHeld {
    /// Takes `session` as the own of the hold whose wake file is
    /// `wake`, where the node just kept `presence` of it there and
    /// sees it as it begins ([`Self::begins`]). What can't be written
    /// is kept for this node's life and written at the next look,
    /// which says why.
    pub fn said(&self, wake: &str, session: &str, presence: &Value) {
        let Some(hold) = Path::new(wake).file_stem().and_then(|stem| stem.to_str()) else {
            return;
        };
        let at = presence.get("at").and_then(Value::as_str);
        let found = Found {
            session,
            hold,
            hosted: presence.get("hosted").is_some_and(Value::is_object),
            left: false,
            spoke: at.and_then(|at| at.parse().ok()),
        };
        if self.begins(&found, jiff::Timestamp::now()) {
            // A look writes what this couldn't, and says so.
            let _unwritten = self.write();
        }
    }

    /// Takes the session `found` in a hold as that hold's own at
    /// `now`, where no hold has it and its id says it began within
    /// [`FRESH_WITHIN`](super::FRESH_WITHIN) of `now`; whether it
    /// did. One a hold has already stays where it is.
    pub fn begins(&self, found: &Found<'_>, now: jiff::Timestamp) -> bool {
        let mut kept = self.lock();
        if kept.sessions_held.contains_key(found.session) || !fresh(found.session, now) {
            return false;
        }
        let held_in = SessionHeld {
            session: found.session.to_owned(),
            hold: found.hold.to_owned(),
            since: now,
            seen: now,
            hosted: found.hosted,
            spoke: found.spoke,
            left: None,
        };
        kept.present.insert(held_in.session.clone());
        kept.sessions_held.insert(held_in.session.clone(), held_in);
        kept.unwritten = true;
        true
    }
}
