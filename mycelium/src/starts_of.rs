//! Agents' starts on a worker machine, stopped, resumed or listed
//! from where the person works: what is asked of that machine's node,
//! and how the ask ended.
//!
//! The person stops agents starting sessions by a word said at the
//! node of the machine they work at, which takes it only from their
//! own login ([`crate::wire::Request::Starts`]). A worker machine has
//! no such login, and its agents would go on starting sessions there
//! whatever the person had said. So its node stops, resumes and lists
//! its own starts for one more asker, the machine that made it, as it
//! keeps a stop's record for it ([`crate::stop_kept`]): asked where
//! the person works, for the person alone, and carried by the link
//! that reaches the worker machine.
//!
//! It is a request of its own, not a field on the older one: a node
//! from before a field skips it, and would stop its own starts for an
//! ask that named another machine's.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::StartsAct;

/// A worker machine's starts asked stopped, resumed or listed
/// ([`crate::wire::Request::StartsOf`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// The worker machine whose starts they are.
    pub machine: String,
    /// What is asked of them.
    pub act: StartsAct,
    /// The machine that asked, as the end of its link with this one
    /// says; absent where a client asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// What one machine's node asks another's of agents' starts, as it
/// crosses to the link that reaches it: of the starts of the machine
/// asked, where it names none, as the machine that made it asks; or
/// of the machine it names, as a worker machine asks the one that
/// made it, for a session of its own. One that names none is written
/// as its act alone, as it was before any named one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "OfSaid", into = "OfSaid")]
pub struct Of {
    /// What is asked of them.
    pub act: StartsAct,
    /// The machine whose starts they are, where it isn't the one
    /// asked.
    pub machine: Option<String>,
}

/// [`Of`] as it is written: an act, or a machine and an act.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum OfSaid {
    /// Of the machine asked.
    Own(StartsAct),
    /// Of the machine named.
    Named {
        /// Whose starts.
        machine: String,
        /// What is asked of them.
        act: StartsAct,
    },
}

impl From<OfSaid> for Of {
    fn from(said: OfSaid) -> Self {
        match said {
            OfSaid::Own(act) => act.into(),
            OfSaid::Named { machine, act } => Self {
                act,
                machine: Some(machine),
            },
        }
    }
}

impl From<Of> for OfSaid {
    fn from(of: Of) -> Self {
        match of.machine {
            None => Self::Own(of.act),
            Some(machine) => Self::Named {
                machine,
                act: of.act,
            },
        }
    }
}

impl From<StartsAct> for Of {
    fn from(act: StartsAct) -> Self {
        Self { act, machine: None }
    }
}

/// How an ask of a worker machine's starts ended
/// ([`crate::wire::Response::StartsOf`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answered {
    /// The worker machine asked.
    pub machine: String,
    /// How it ended.
    pub ended: Ended,
}

/// How an ask of a worker machine's starts ended, each told apart by
/// a word and a status ([`Self::word`], [`Self::status`]): one that
/// never left this machine says nothing of the worker machine, and
/// one that went to a link and wasn't answered may have been done
/// there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ended {
    /// The worker machine's node refuses every agent's start, after
    /// what was asked: stopped by this ask or before it.
    Stopped {
        /// The sessions its node started lately, newest last, each
        /// as its book keeps it.
        #[serde(default)]
        newest: Vec<Value>,
    },
    /// The worker machine's node lets agents start sessions, within
    /// their limits, after what was asked.
    Allowed {
        /// The sessions its node started lately, as
        /// [`Self::Stopped`] names them.
        #[serde(default)]
        newest: Vec<Value>,
    },
    /// The ask was put nowhere that could act on it: no link reaches
    /// the worker machine now, or its end couldn't ask its node. Its
    /// starts are as they were.
    Unreached {
        /// Why.
        why: String,
    },
    /// The ask was put to the worker machine's link and never
    /// answered, or answered by what is no ending of it, so its
    /// starts may be stopped or allowed or as they were. An ask is
    /// safe made again: starts stopped twice are stopped, and a list
    /// changes nothing.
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
    /// The ask was refused on the asker's own machine before any link
    /// was tried, so it says nothing of whether the worker machine is
    /// in reach: the asker isn't the person.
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
    /// A node on the way, or either end of the worker machine's link,
    /// is from before this ask.
    TooOld {
        /// What it said.
        why: String,
    },
}

impl Ended {
    /// How a worker machine's starts stand, `stopped` or not, with
    /// the sessions its node started lately.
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
    /// worker machine: 0 where it said how its starts stand, and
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

    /// Why the worker machine didn't say how its starts stand, where
    /// it didn't.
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

/// How the person's stop of agents' starts, said at a node, or its
/// resume, stands with one machine that node's links reach, as the
/// node's own answer names it ([`crate::wire::Response::Starts`]). An
/// answer that said how the node's own starts stand and no more would
/// tell the person `stopped` while a worker machine the stop hadn't
/// reached went on starting sessions, with only the node's log to
/// name it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reached {
    /// The machine.
    pub machine: String,
    /// How the stop, or its resume, stands with it.
    pub stands: Stands,
    /// The word the last ask put to it ended in ([`Ended::word`]),
    /// where that ask didn't say how its starts stand. Never the why
    /// the machine gave, which the node's log keeps: what a worker
    /// machine says at any length rides no answer of the node's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
}

/// How a stop said at a node, or its resume, stands with one machine
/// ([`Reached`]). Agents there may start sessions still wherever
/// this is [`Self::Untold`], [`Self::Asking`] or a word this build
/// doesn't know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stands {
    /// Its starts are stopped with the node's own, by the stop said
    /// there, as it last said: the resume said there lets them go.
    Stopped,
    /// Its starts stood stopped already, by another word, as it
    /// last said, and are left to that word: the resume said at the
    /// node leaves them stopped.
    Left,
    /// The person said a word of its starts by name while the stop
    /// stood, so they stand as that word left them, stopped or
    /// allowed, and neither the stop nor its resume asks it more.
    ByName,
    /// It is asked and hasn't answered, or is about to be asked: a
    /// machine a link reaches reads so in the stop's own answer,
    /// which waits on none, and after the node starts again until
    /// it has answered.
    Asking,
    /// Its starts aren't known stopped: the ask ended without its
    /// saying so ([`Reached::ended`]), as one unanswered, or one to
    /// a machine that takes no such word from this one, or no link
    /// reaches it to ask.
    Untold,
    /// No stop stands at the node, and its starts are stopped by
    /// that stop still: the resume hasn't reached it, or its ask
    /// ended without its saying they are let go
    /// ([`Reached::ended`]).
    StoppedStill,
    /// A word a later build says, kept as it was said, so an answer
    /// that holds one is read whole: it tells nothing here, so the
    /// machine's starts aren't known stopped by it.
    #[serde(untagged)]
    Other(Value),
}

/// Why the machines a node's answer names beside its own starts
/// ([`crate::wire::Response::Starts`]) may be fewer than the machines
/// it made, so a worker machine it made that no link reaches may be
/// missing from them. The node reads those from its book of makes
/// while the person's stop stands, and an answer made from a book it
/// couldn't read would name the rest and say nothing of those it left
/// out. One word, and never the why, which the node's log keeps. A
/// read that hasn't ended is said ahead of what it would have found,
/// so `book-slow` may stand for a book that is unreadable or torn
/// too; one that ended found the book unread or torn, never both.
/// Where the book isn't read as the answer is made, the machines the
/// last read that read it named are named still, and none where the
/// node has read none since it started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Short {
    /// The book wasn't read in the time the answer is held for it,
    /// or a read begun at an earlier answer is out still: of the
    /// machines it made that no link reaches, those the last read
    /// that read the book named are named.
    BookSlow,
    /// The book couldn't be read: the same are named.
    BookUnread,
    /// A line of the book was passed over, as one cut short by a
    /// crash, so a make it kept may be hidden: each make the book
    /// could say is named.
    BookTorn,
    /// A word a later build says, kept as it was said, so an answer
    /// that holds one is read whole: the names may be too few by
    /// it, for a cause this build doesn't know.
    #[serde(untagged)]
    Other(Value),
}

/// The machines the person's stop has to do with, as the node's own
/// answer names them ([`crate::wire::Response::Starts`]), and why
/// they may be too few.
///
/// The answer says each under two names, the same value under both:
/// `machines` and `machines_short`, and beside them the names every
/// build before this one said them by alone, which a reader from
/// before this build knows and no other. The earlier pair goes once
/// every reader reads the later. Read back, the later is taken
/// where an answer holds it and the earlier where it doesn't, so an
/// answer from a build of either kind reads the same.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Said", into = "Said")]
pub struct Named {
    /// How the stop, or its resume, stands with each machine a link
    /// there reaches, each a word is kept of and, while the stop
    /// stands, each the node made that its book holds standing, in
    /// the order of their names ([`Reached`]). Said under neither
    /// name where there is none, so a node told no stop answers as
    /// one from before 10 December 2026 does, which names none; a
    /// reader from before then drops it unread.
    pub machines: Vec<Reached>,
    /// Why `machines` may name fewer machines than the node made
    /// ([`Short`]). Said under neither name where the book of its
    /// makes read whole, and always where no stop stands, since the
    /// book isn't read then; a reader from before it drops it
    /// unread.
    pub short: Option<Short>,
}

impl From<(Vec<Reached>, Option<Short>)> for Named {
    fn from((machines, short): (Vec<Reached>, Option<Short>)) -> Self {
        Self { machines, short }
    }
}

/// [`Named`] as an answer says it: each of its two under both of
/// its names.
#[derive(Serialize, Deserialize)]
struct Said {
    #[serde(rename = "rooms", default, skip_serializing_if = "Vec::is_empty")]
    earlier: Vec<Reached>,
    #[serde(
        rename = "rooms_short",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    earlier_short: Option<Short>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    machines: Vec<Reached>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    machines_short: Option<Short>,
}

impl From<Named> for Said {
    fn from(Named { machines, short }: Named) -> Self {
        Self {
            earlier: machines.clone(),
            earlier_short: short.clone(),
            machines,
            machines_short: short,
        }
    }
}

impl From<Said> for Named {
    fn from(said: Said) -> Self {
        let later = !said.machines.is_empty();
        Self {
            machines: if later { said.machines } else { said.earlier },
            short: said.machines_short.or(said.earlier_short),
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
