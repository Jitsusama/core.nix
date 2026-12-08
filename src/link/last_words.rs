//! The last words of a worker's sessions gone from it.
//!
//! Only a session a worker holds a presence for speaks through it, and
//! a message whose sender holds none waits two minutes for one
//! ([`super::waiting`]). A session that ended on its worker says its
//! presence no more, so what it said last, reaching this machine once
//! its end was carried out, waited those minutes and was let go:
//! twenty such at the owner's desk on 8 December 2026, of seats gone
//! from rooms that had been stopped, kept nowhere.
//!
//! This machine keeps each session a worker ran for a week after it
//! let its presence go, as that worker last said it
//! ([`Store::gone`]). So a message signed by a name such a session
//! answered to, which no session living elsewhere answers to now, is
//! taken as that session's. The worker said the presence that listed
//! the name and could say one again, so this gives it no word it
//! couldn't say with a presence standing; and only the worker that
//! ran the session says them.
//!
//! The names are read from the store once for as long as presence
//! stands unmoved: a worker says what it likes, and each line signed
//! by a name nobody holds would else read every machine's record. A
//! session is kept as gone before its presence is let go, and letting
//! it go moves presence, so none gone is missed by a reading held.

use std::collections::BTreeSet;
use std::collections::HashSet;

use crate::store::Store;

/// How many senders a link's log names as taken so, the first line of
/// each: a worker signs as many names as it has had sessions.
const SAID_OF: usize = 64;

/// What a link to a worker knows of that worker's sessions gone.
#[derive(Default)]
pub(super) struct LastWords {
    /// Each name a session gone from the worker answered to, in lower
    /// case, as of `as_of`.
    names: HashSet<String>,
    /// What [`Store::presence_moved`] said as `names` was read, where
    /// it has been.
    as_of: Option<u64>,
    /// The names whose first line taken so was said.
    said: BTreeSet<String>,
}

impl LastWords {
    /// Whether a session `store` keeps as gone from `worker` answered
    /// to `name`.
    pub(super) fn answers(&mut self, store: &impl Store, worker: &str, name: &str) -> bool {
        // Read ahead of the sessions gone, so one kept as they are
        // read is read at the next.
        let moved = store.presence_moved();
        if self.as_of != Some(moved) {
            self.names = (store.gone().into_iter())
                .filter(|gone| gone.elsewhere.as_deref() == Some(worker))
                .flat_map(|gone| super::names(&gone.session, &gone.body))
                .map(|name| name.to_ascii_lowercase())
                .collect();
            self.as_of = Some(moved);
        }
        self.names.contains(&name.to_ascii_lowercase())
    }

    /// Whether a line taken as `name`'s is the first such of that
    /// name this link says, of the [`SAID_OF`] it says.
    pub(super) fn first(&mut self, name: &str) -> bool {
        self.said.len() < SAID_OF && self.said.insert(name.to_ascii_lowercase())
    }
}
