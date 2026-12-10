//! Agents' starts on a room, stopped, resumed or listed from where
//! the person works: what is asked of a room's node, and how the ask
//! ended.
//!
//! The person stops agents starting sessions by a word said at the
//! node of the machine they work at, which takes it only from their
//! own login ([`crate::wire::Request::Starts`]). A room has no such
//! login, so until 10 December 2026 agents on a room went on starting
//! sessions there whatever the person had said. So a room's node
//! stops, resumes and lists its own starts for one more asker, the
//! machine that made it, as it keeps a stop's record for it
//! ([`crate::stop_kept`]): asked where the person works, for the
//! person alone, and carried by the link that reaches the room.
//!
//! It is a request of its own, not a field on the older one: a node
//! from before a field skips it, and would stop its own starts for an
//! ask that named another machine's.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::StartsAct;

/// A room's starts asked stopped, resumed or listed
/// ([`crate::wire::Request::StartsOf`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// The room whose starts they are.
    pub machine: String,
    /// What is asked of them.
    pub act: StartsAct,
    /// The machine that asked, as the end of its link with this one
    /// says; absent where a client asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// How an ask of a room's starts ended
/// ([`crate::wire::Response::StartsOf`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answered {
    /// The room asked.
    pub machine: String,
    /// How it ended.
    pub ended: Ended,
}

/// How an ask of a room's starts ended, each told apart by a word and
/// a status ([`Self::word`], [`Self::status`]): one that never left
/// this machine says nothing of the room, and one that went to a
/// link and wasn't answered may have been done there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ended {
    /// The room's node refuses every agent's start, after what was
    /// asked: stopped by this ask or before it.
    Stopped {
        /// The sessions its node started lately, newest last, each
        /// as its book keeps it.
        #[serde(default)]
        newest: Vec<Value>,
    },
    /// The room's node lets agents start sessions, within their
    /// limits, after what was asked.
    Allowed {
        /// The sessions its node started lately, as
        /// [`Self::Stopped`] names them.
        #[serde(default)]
        newest: Vec<Value>,
    },
    /// The ask was put nowhere that could act on it: no link reaches
    /// the room now, or the room's end couldn't ask its node. Its
    /// starts are as they were.
    Unreached {
        /// Why.
        why: String,
    },
    /// The ask was put to the room's link and never answered, or
    /// answered by what is no ending of it, so its starts may be
    /// stopped or allowed or as they were. An ask is safe made
    /// again: starts stopped twice are stopped, and a list changes
    /// nothing.
    Unknown {
        /// Why.
        why: String,
    },
    /// The ask reached the machine it names and was judged there and
    /// not done, for what asking again wouldn't mend. That machine
    /// answered, so it is in reach.
    Refused {
        /// Why, on one line.
        why: String,
    },
    /// The ask was refused on the asker's own machine before any
    /// link was tried, so it says nothing of whether the room is in
    /// reach: the asker isn't the person.
    Unasked {
        /// Why, on one line.
        why: String,
    },
    /// The machine asked doesn't take the asking machine's word as
    /// that of the one that made it: its link's key isn't proved, or
    /// its record names no maker or another. Such a machine may be
    /// the person's own, where their own login stops its starts.
    NotItsMaker {
        /// Why, on one line.
        why: String,
    },
    /// A node on the way, or either end of the room's link, is from
    /// before this ask.
    TooOld {
        /// What it said.
        why: String,
    },
}

impl Ended {
    /// How a room's starts stand, `stopped` or not, with the
    /// sessions its node started lately.
    #[must_use]
    pub const fn stands(stopped: bool, newest: Vec<Value>) -> Self {
        if stopped {
            Self::Stopped { newest }
        } else {
            Self::Allowed { newest }
        }
    }

    /// The one word this is said in, first on a line.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Stopped { .. } => "stopped",
            Self::Allowed { .. } => "allowed",
            Self::Unreached { .. } => "unreached",
            Self::Unknown { .. } => "unknown",
            Self::Refused { .. } => "refused",
            Self::Unasked { .. } => "unasked",
            Self::NotItsMaker { .. } => "not-its-maker",
            Self::TooOld { .. } => "too-old",
        }
    }

    /// The status `mycelium starts` ends with for this, asked of a
    /// room: 0 where the room said how its starts stand, and
    /// otherwise as an ask of a stop's record ends
    /// ([`crate::stop_kept::Ended::status`]).
    #[must_use]
    pub const fn status(&self) -> u8 {
        match self {
            Self::Stopped { .. } | Self::Allowed { .. } => 0,
            Self::Unreached { .. } => 69,
            Self::Unknown { .. } => 75,
            Self::Refused { .. } => 65,
            Self::Unasked { .. } => 64,
            Self::NotItsMaker { .. } => 77,
            Self::TooOld { .. } => 76,
        }
    }

    /// Why the room didn't say how its starts stand, where it
    /// didn't.
    #[must_use]
    pub fn why(&self) -> Option<&str> {
        match self {
            Self::Stopped { .. } | Self::Allowed { .. } => None,
            Self::Unreached { why }
            | Self::Unknown { why }
            | Self::Refused { why }
            | Self::Unasked { why }
            | Self::NotItsMaker { why }
            | Self::TooOld { why } => Some(why),
        }
    }
}

/// The word `act` is asked in, as a log and a command say it.
#[must_use]
pub const fn word(act: StartsAct) -> &'static str {
    match act {
        StartsAct::Stop => "stop",
        StartsAct::Resume => "resume",
        StartsAct::List => "list",
    }
}

/// What an end from before this ask can't do, as the end that would
/// ask it says of it.
pub const AN_OLDER_END_CANNOT: &str = "stop, resume or list a room's starts";

/// What a link from before this ask carries none of, as the node
/// that would hand it one says of it.
pub const AN_OLDER_LINK_CARRIES_NO: &str = "an ask of a room's starts";
