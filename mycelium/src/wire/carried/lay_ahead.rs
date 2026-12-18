//! A pass ahead asked laid: the machine a session runs on asks the
//! machine it will land on to lay the pass whose parts lie there, or
//! to drop that landing, and what that machine says came of it.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::declared::Kind;

/// What a process on the machine a session runs on asks of that
/// machine's node, at the node's own socket
/// ([`crate::wire::Request::LayAhead`]): that the machine `to`,
/// which the session will land on, lay the pass ahead of `session`'s scratch
/// whose parts lie there, or with `drop` take that landing away.
/// The node asks that machine's over their link and answers what it
/// says ([`LaidAhead`]). It waits as long as the laying runs, which
/// is seconds to minutes: what ends the wait is the run's end, said
/// as that machine said it, or the link's, said as an `Err` once no
/// link has reached that machine again, so no asker is left with
/// silence.
///
/// `quest` is a folder's name of [`LayAheadAsked::QUEST_MOST`] bytes
/// at the most and `session` a session's id of
/// [`LayAheadAsked::SESSION_MOST`] ([`LayAheadAsked::named_within`]);
/// an ask one byte past either is refused whole, as is one that
/// names no machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayAhead {
    /// The hypha whose scratch the pass is of, by its id.
    pub quest: String,
    /// The session the pass is sent ahead of, which runs here.
    pub session: String,
    /// The machine the pass was sent to, which the session will
    /// land on.
    pub to: String,
    /// Whether the landing is dropped: its folder and its record
    /// there taken away, and no pass laid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
}

/// A pass ahead asked laid on the machine a session will land on
/// ([`crate::wire::Request::LayAheadAsked`]): whose scratch, which
/// session's, the fence that session runs in where it runs, whether
/// the landing is dropped, and which machine asks. What is answered
/// is the asked node's own reading of its sessions and its shares,
/// and what its `pi-carry` said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayAheadAsked {
    /// The hypha whose scratch the pass is of, by its id.
    pub quest: String,
    /// The session the pass is sent ahead of.
    pub session: String,
    /// The fence the session runs in on the machine that asks, as
    /// that machine's node reads it: the pass is laid in no looser
    /// one.
    pub fence: Kind,
    /// Whether the landing is dropped, and no pass laid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    /// Whether the ask is the bind of a pass: the machine asked only
    /// comes to hold the hypha on the word of the one that asks, so
    /// the session's ahead file crosses to it, and no pass is laid.
    /// No process asks it at a socket: the node that binds a pass
    /// does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bind: bool,
    /// The machine that asks, as the end of its link with this one
    /// says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl LayAheadAsked {
    /// The longest hypha an ask to lay a pass ahead may name, in
    /// bytes; a hypha's id is 20.
    pub const QUEST_MOST: usize = 128;

    /// The longest session such an ask may name, in bytes; a
    /// session's id is 36. What it gives: what a link's end and a
    /// node say and hand a program of an ask is bounded, whoever
    /// asks.
    pub const SESSION_MOST: usize = 128;

    /// Whether an ask that names `quest` and `session` names each
    /// within its bound and as a folder's name: a hypha by letters,
    /// digits, dashes and underscores, and a session by those and
    /// dots, neither opening with a dash or a dot. So neither is
    /// read as an option, nor leads out of the folder it is joined
    /// to.
    #[must_use]
    pub fn named_within(quest: &str, session: &str) -> bool {
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_');
        let opens = |name: &str| !name.starts_with(['-', '.']);
        let quest_named = !quest.is_empty()
            && quest.len() <= Self::QUEST_MOST
            && opens(quest)
            && quest.bytes().all(plain);
        let session_named = !session.is_empty()
            && session.len() <= Self::SESSION_MOST
            && opens(session)
            && session.bytes().all(|byte| plain(byte) || byte == b'.');
        quest_named && session_named
    }
}

/// What came of a pass ahead asked laid, as the machine asked says
/// it ([`crate::wire::Response::LaidAhead`]): the `pass` that stands
/// laid there, or `why` none was, or that the landing was `dropped`;
/// and of the trees its session's carry would cut there, what
/// cutting them ahead came to.
/// It is of a thing already done, so it reads whole at an asker that
/// doesn't know one of its keys.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaidAhead {
    /// The pass that stands laid, whole; left out where none was
    /// laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<u64>,
    /// Whether `pass` is a pass with no scratch, which names trees
    /// and holds nothing of the scratch: none of the scratch stands
    /// laid by it, and whichever pass stood there stands unchanged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_scratch: bool,
    /// Whether only a pass that holds the scratch whole can be laid
    /// next.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub whole_next: bool,
    /// Whether the landing was dropped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dropped: bool,
    /// Whether the machine asked holds the hypha for a pass, so one
    /// is bound to it, as an ask that says `bind` asks: no pass was
    /// laid by it.
    #[serde(default, skip_serializing_if = "BoundAhead::is_no")]
    pub bound: BoundAhead,
    /// How many files the pass laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<u64>,
    /// How many bytes the pass laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Why no pass was laid, or the landing not dropped, in the
    /// words of the machine asked's `pi-carry`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// What cutting the session's trees ahead came to there, as that
    /// machine's `pi-carry` said it and within
    /// [`Self::TREES_MOST`]; left out where it said none.
    #[serde(
        default,
        deserialize_with = "crate::wire::words::or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub trees: Option<Value>,
}

/// Whether the machine asked holds the hypha for a pass, as the
/// `bound` of its answer says it: `true` on the wire where it does,
/// and left out where it doesn't. It is an answer of its own kind,
/// to an ask that lays nothing, so it is told apart from the keys
/// that say how a laying went.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum BoundAhead {
    /// It holds nothing for a pass, or wasn't asked to.
    #[default]
    No,
    /// It holds the hypha for a pass of its asker's.
    Yes,
}

impl BoundAhead {
    /// Whether this is [`BoundAhead::No`], which the wire leaves out.
    #[must_use]
    pub fn is_no(&self) -> bool {
        *self == Self::No
    }
}

impl From<bool> for BoundAhead {
    fn from(said: bool) -> Self {
        if said { Self::Yes } else { Self::No }
    }
}

impl From<BoundAhead> for bool {
    fn from(bound: BoundAhead) -> Self {
        bound == BoundAhead::Yes
    }
}

impl LaidAhead {
    /// The longest why an answer gives, in bytes: the machine asked
    /// cuts it there, on a character, since the words are another
    /// machine's program's.
    pub const WHY_MOST: usize = 240;

    /// `why` cut to [`Self::WHY_MOST`] bytes on a character, with no
    /// control character as itself.
    #[must_use]
    pub fn cut(why: &str) -> String {
        let mut cut = String::new();
        for one in why.chars() {
            let shown: String = if one.is_control() {
                one.escape_default().collect()
            } else {
                one.into()
            };
            if cut.len() + shown.len() > Self::WHY_MOST {
                break;
            }
            cut.push_str(&shown);
        }
        cut
    }

    /// The most of what cutting trees ahead came to that an answer
    /// gives, in bytes as it is written.
    pub const TREES_MOST: usize = 2048;

    /// `trees` as an answer gives it: itself within
    /// [`Self::TREES_MOST`] bytes as written, and past that only that
    /// it was said and is too long, so a cut that came to something
    /// never reads as one that came to nothing.
    #[must_use]
    pub fn handed(trees: &Value) -> Value {
        if trees.to_string().len() <= Self::TREES_MOST {
            trees.clone()
        } else {
            let most = Self::TREES_MOST;
            json!({"not": format!("what came of its trees is past the {most} bytes handed on")})
        }
    }

    /// Whether this says no more than its asker is handed: a why
    /// and what came of its trees, each within its bound.
    #[must_use]
    pub fn said_within(&self) -> bool {
        (self.why.as_ref()).is_none_or(|why| why.len() <= Self::WHY_MOST)
            && (self.trees.as_ref()).is_none_or(|trees| trees.to_string().len() <= Self::TREES_MOST)
    }
}
