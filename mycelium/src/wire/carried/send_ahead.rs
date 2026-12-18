//! A pass ahead asked sent: a process on the machine a session runs
//! on asks that machine's node to take one pass of the session's
//! scratch ahead to the machine it will land on, and what the node
//! says stands there once the pass has ended.

use serde::{Deserialize, Serialize};

/// What a process on the machine a session runs on asks of that
/// machine's node, at the node's own socket
/// ([`crate::wire::Request::SendAhead`]): that it take one pass of
/// `session`'s scratch ahead to the machine `to`, which the session
/// will land on ([`crate::ahead`]). The node runs the whole pass on
/// this one ask and answers at its end ([`SentAhead`]), which for a
/// scratch of gigabytes is minutes.
///
/// Two things end the wait: the pass's end, said as it ended, and
/// its parts standing still for [`Self::QUIET_SECONDS`] seconds,
/// said as an `Err`. An asker that hangs up ends only its own wait:
/// the node takes the pass on to its end and keeps what stands for
/// the session's order. A node that stops part way answers nothing,
/// which its asker reads as a pass that failed. An ask made again
/// is safe: while the first is in hand it is refused with nothing
/// asked for it, and where a pass already stands whole at that
/// machine and nothing changed since, it is answered with that pass
/// and nothing is sent twice.
///
/// Each of the three is a plain name of [`Self::NAME`] bytes at the
/// most ([`Self::bounded`]): an ask that names one otherwise is
/// refused whole, never read as naming none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendAhead {
    /// The hypha whose scratch the pass is of, by its id.
    pub quest: String,
    /// The session the pass is sent ahead of, which runs here.
    pub session: String,
    /// The machine the session will land on, by name.
    pub to: String,
}

impl SendAhead {
    /// The most bytes a hypha's id, a session's id or a machine's
    /// name holds, as the bulk road that carries the pass's parts
    /// holds them.
    pub const NAME: usize = crate::wire::BulkAsked::NAME;

    /// How many seconds the parts of a pass may stand still on
    /// their way before the node gives the pass up.
    pub const QUIET_SECONDS: u64 = 120;

    /// Whether the ask keeps its bounds: each of its three a plain
    /// name, as the bulk road reads one.
    #[must_use]
    pub fn bounded(&self) -> bool {
        [&self.quest, &self.session, &self.to]
            .into_iter()
            .all(|name| crate::bulk::lines::is_name(name))
    }
}

/// What came of a pass ahead asked sent
/// ([`crate::wire::Response::SentAhead`]), which says exactly one of
/// its two: the `pass` that stands whole on the machine asked of,
/// by its number, or `why` none stands there and none was due, so
/// the carry brings the scratch whole. A pass that was due and
/// didn't come to stand is no answer of this shape: it is refused
/// as an `Err`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentAhead {
    /// The pass that stands whole there; left out where none does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<u64>,
    /// Why none stands there and none was due; left out where one
    /// stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl SentAhead {
    /// The most characters a why holds: it is cut there, by its two
    /// ends, since the words may be a harness's.
    pub const WHY_MOST: usize = crate::bulk::refusals::MOST;

    /// That pass `pass` stands whole there.
    #[must_use]
    pub const fn stands(pass: u64) -> Self {
        Self {
            pass: Some(pass),
            why: None,
        }
    }

    /// That none stands there and none was due, for `why`: cut to
    /// [`Self::WHY_MOST`] characters, with no control character as
    /// itself.
    #[must_use]
    pub fn none(why: &str) -> Self {
        let plain = crate::declared::controls_escaped(why.trim());
        Self {
            pass: None,
            why: Some(crate::bulk::refusals::short(&plain, Self::WHY_MOST)),
        }
    }

    /// Whether this says exactly one of its two, the pass a number
    /// from one and the why within its bound.
    #[must_use]
    pub fn says_one(&self) -> bool {
        match (self.pass, self.why.as_deref()) {
            (Some(pass), None) => pass >= 1,
            (None, Some(why)) => why.chars().count() <= Self::WHY_MOST,
            _ => false,
        }
    }
}
