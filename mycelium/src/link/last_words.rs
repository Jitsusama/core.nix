//! The last words of a worker's sessions gone from it.
//!
//! Only a session a worker holds a presence for speaks through it, and
//! a message whose sender holds none waits two minutes for one
//! ([`super::waiting`]). A session that ended on its worker says its
//! presence no more, so what it said last, reaching this machine once
//! its end was carried out, waited those minutes and was let go:
//! twenty such at the owner's desk on 8 December 2026, each of a seat
//! gone from its room, kept nowhere.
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
//! The names are read from the store at a link's first need of them,
//! and that reading stands a minute ([`READ_EVERY`]) or until the
//! link itself lets a session of the worker's go. The record is every
//! machine's week of sessions on disk, read on the thread every link
//! shares, and a worker says what it likes: each line signed by a
//! name nobody holds would else read it, as one read whenever
//! presence had moved would at a desk, where presence moves many
//! times a second and a worker's own presence moves it (council
//! 000150). While a link to a worker stands it is that link that
//! lets the worker's sessions go, each kept as gone as it is let
//! go, so none it lets go is missed by a reading held. An end the
//! worker says of a session never kept lets nothing go, so it drops
//! no reading either (council 000151). One another
//! hand let go is known within the minute, and a line that came
//! before it was known waits its two minutes as before.

use std::collections::BTreeSet;
use std::collections::HashSet;
use std::time::Duration;

use tokio::time::Instant;

use crate::store::Store;

/// How long what was read of a worker's sessions gone stands, where
/// the link let none go since.
const READ_EVERY: Duration = Duration::from_secs(60);

/// How many senders a link's log names as taken so, the first line of
/// each: a worker signs as many names as it has had sessions.
const SAID_OF: usize = 64;

/// What a link to a worker knows of that worker's sessions gone.
#[derive(Default)]
pub(super) struct LastWords {
    /// Each name a session gone from the worker answered to, in lower
    /// case, as of `read`.
    names: HashSet<String>,
    /// When `names` was read, where it has been and the link let no
    /// session go since.
    read: Option<Instant>,
    /// The names whose first line taken so was said.
    said: BTreeSet<String>,
}

impl LastWords {
    /// Whether a session `store` keeps as gone from `worker` answered
    /// to `name`, by what was read of them no longer before `now`
    /// than [`READ_EVERY`].
    pub(super) fn answers(
        &mut self,
        store: &impl Store,
        worker: &str,
        name: &str,
        now: Instant,
    ) -> bool {
        let stands =
            (self.read).is_some_and(|read| now.saturating_duration_since(read) < READ_EVERY);
        if !stands {
            self.names = (store.gone().into_iter())
                .filter(|gone| gone.elsewhere.as_deref() == Some(worker))
                .flat_map(|gone| super::names(&gone.session, &gone.body))
                .map(|name| name.to_ascii_lowercase())
                .collect();
            self.read = Some(now);
        }
        self.names.contains(&name.to_ascii_lowercase())
    }

    /// Reads the sessions gone anew at the next need of them: the
    /// link let one of the worker's go.
    pub(super) fn let_go(&mut self) {
        self.read = None;
    }

    /// Whether a line taken as `name`'s is the first such of that
    /// name this link says, of the [`SAID_OF`] it says.
    pub(super) fn first(&mut self, name: &str) -> bool {
        self.said.len() < SAID_OF && self.said.insert(name.to_ascii_lowercase())
    }
}
