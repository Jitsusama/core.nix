//! Why a talk couldn't be read, as its read says it to whoever
//! draws the talk (`read`).

use std::io;

/// Why a talk couldn't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The session has no log here: nothing was said in it yet, it
    /// is another machine's, or its log was swept from under a
    /// talk being read.
    Absent,
    /// Its log couldn't be read, in the system's words, or the
    /// realm's node gave none of it, in the node's.
    Unread(String),
}

impl Why {
    /// Why the realm's node gave none of a talk. A node that
    /// isn't there is no session without a log.
    pub(super) fn said(why: &io::Error) -> Self {
        Self::Unread(why.to_string())
    }
}

impl From<io::Error> for Why {
    fn from(why: io::Error) -> Self {
        match why.kind() {
            io::ErrorKind::NotFound => Self::Absent,
            _ => Self::Unread(why.to_string()),
        }
    }
}
