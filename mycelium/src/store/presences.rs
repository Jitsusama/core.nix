//! A session's presence as a store holds it, one a store let go, and
//! one reading of every presence a store holds: what a store hands
//! whoever reads it, shared until presence changes.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

use super::stuck::Said;

/// A session's presence, as the store holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Presence {
    /// The session's id.
    pub session: String,
    /// The presence as its machine wrote it, shared with every other
    /// reading of it until its file changes, since each pass over the
    /// sessions reads them all and copying each was most of its cost.
    pub body: Arc<Value>,
    /// The machine it runs on, when that is another; `None` is this one.
    pub elsewhere: Option<String>,
    /// Whether it still lives: judged from its process on this machine,
    /// and taken as so for a session elsewhere while a link carries it.
    pub lives: bool,
    /// Since when, in milliseconds since the epoch, no link has reached
    /// the machine it runs on, so whether it lives is unknown; `None` while
    /// a link carries it, and always for this machine's own.
    pub unreachable_since: Option<i64>,
}

#[cfg(test)]
thread_local! {
    /// How many presences this thread read from what a store kept of
    /// them ([`Written::read`]): for the cases that hold a reader to
    /// the presences it asks for.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What a presence a store let go says, as the store keeps it
/// between asks: its text, with the id its pi names its session by
/// where it says one. Kept as the values it reads as, a presence
/// took seven times its text: a node that kept 4,443 so, of 13.2 MB
/// of text, held 92.5 MiB of them. So the values are made at an ask
/// for them and are their asker's alone ([`Self::read`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Written {
    /// What it says under `session`, where that is a word.
    named: Option<Arc<str>>,
    /// What it says, as a value writes itself.
    text: Arc<str>,
}

impl Written {
    /// What `body` says, written.
    #[must_use]
    pub fn of(body: &Value) -> Self {
        let named = body.get("session").and_then(Value::as_str);
        Self {
            named: named.map(Arc::from),
            text: Arc::from(body.to_string()),
        }
    }

    /// What it says, read anew by the crate's reader of a heard word
    /// (`crate::heard::read`), so as the value it was written from:
    /// a number to its last digit, which the crate asks of its reader
    /// of text in `Cargo.toml` (`float_roundtrip`). What
    /// [`Self::of`] wrote always reads; a text that didn't would
    /// read as null, as a presence its file can't say does.
    #[must_use]
    pub fn read(&self) -> Value {
        #[cfg(test)]
        READS.set(READS.get() + 1);
        crate::heard::read(&self.text).unwrap_or_default()
    }

    /// How many presences this thread has read so.
    #[cfg(test)]
    #[must_use]
    pub fn reads() -> usize {
        READS.get()
    }

    /// Whether this is handed the very text `other` is, and no copy.
    #[cfg(test)]
    #[must_use]
    pub fn kept_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.text, &other.text)
    }
}

/// A session another machine ran whose presence a store let go, and
/// when ([`super::Store::gone_when`]).
#[derive(Debug, Clone, PartialEq)]
pub struct LetGo {
    /// The session's id.
    pub session: String,
    /// The machine that ran it.
    pub machine: String,
    /// When it was let go here, in milliseconds since the epoch, as
    /// the store kept it at the let-go.
    pub at: i64,
    /// What its presence says, as that machine last wrote it.
    pub written: Written,
}

impl LetGo {
    /// Its presence, living no more, read anew: a reader of the many
    /// a store let go asks this only of those it reads a presence of.
    #[must_use]
    pub fn presence(&self) -> Presence {
        Presence {
            session: self.session.clone(),
            body: Arc::new(self.written.read()),
            elsewhere: Some(self.machine.clone()),
            lives: false,
            unreachable_since: None,
        }
    }

    /// The id its pi names it by, where its presence says one, else
    /// its own.
    #[must_use]
    pub fn pi_id(&self) -> &str {
        self.written.named.as_deref().unwrap_or(&self.session)
    }
}

/// Every presence a store held at one reading of it, shared by whoever
/// reads the store until presence changes, so the links told of one change
/// read it once between them ([`super::Store::reading`]).
#[derive(Debug)]
pub struct Reading {
    /// Which reading this is, never another's in this process, so what is
    /// worked out from it can be kept by it and shared as long as it is.
    pub id: u64,
    /// Every presence held, this machine's and others'.
    pub presences: Vec<Presence>,
    /// Whether it holds every presence there was to read. One that
    /// came up short says nothing of the sessions it leaves out: each
    /// may stand as it did. A reading is short where the folder, its
    /// listing or the look at a file failed, or where a file still
    /// there wasn't read for a cause that may pass with nothing about
    /// it changed, such as a want of descriptors. A file gone and one
    /// refused for what it is leave it whole, each read as no presence,
    /// the second until its file changes. So does a file this account
    /// may not open, and one that alone has gone unread for half a
    /// minute: either is read as no presence, and tried again as its
    /// file changes or at the first reading made half a minute on.
    /// Files unread together, and one that can't be looked at, keep
    /// readings short for as long as they stay so.
    pub whole: bool,
    /// Whether a presence file still there was read as none: one this
    /// account may not open, one given up unread, or one that says no
    /// presence, as a file cut short, of two names or too large; not
    /// one whose body reads and says no session's facts, which another
    /// end may write. Whole all the same, such a reading says
    /// nothing of that file's session, so what asks whether any
    /// session names a thing can't take none read for none there.
    /// It is for whoever would let go, end or leave out something for
    /// want of a session to heed, beside `whole`.
    pub left_out: bool,
    /// What each session held here is stuck on, as its machine's
    /// node said it ([`super::stuck`]): of a session whose presence
    /// this reading holds and of no other, so one that came up short
    /// says nothing of the sessions it leaves out. A reader of
    /// `presences` alone meets none of it. A session's `lives` may
    /// still read true for a moment beside a word that it is gone,
    /// as its process is judged again only so often.
    pub stuck: Said,
}

impl Reading {
    /// A reading of `presences`, all there were to read, numbered apart
    /// from every other.
    #[must_use]
    pub fn new(presences: Vec<Presence>) -> Self {
        static READ: AtomicU64 = AtomicU64::new(0);
        Self {
            id: READ.fetch_add(1, Ordering::Relaxed),
            presences,
            whole: true,
            left_out: false,
            stuck: Said::new(),
        }
    }

    /// A reading of `presences` that came up short of what there was to
    /// read, numbered as [`Self::new`] numbers one.
    #[must_use]
    pub fn short(presences: Vec<Presence>) -> Self {
        Self {
            whole: false,
            ..Self::new(presences)
        }
    }
}
