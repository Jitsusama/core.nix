//! A session to regrow and the session regrown, as a socket is asked
//! for one and answers it, and the regrow another machine's node
//! asks, as the end of the link with that machine hands it on.

use serde::{Deserialize, Serialize};

use super::{By, Started};

/// A session to regrow, for [`super::Request::Regrow`]: its name and
/// nothing else. Where it begins, in which tree and fence and on
/// which model are what its node kept of its last hold, so an ask
/// that says anything more is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regrow {
    /// The session regrown, by its address or its id: 1 to
    /// [`Self::SESSION_MOST`] bytes, and an ask that names none or
    /// more is refused whole by the node it is asked of, before it
    /// looks for any session.
    pub session: String,
}

impl Regrow {
    /// The longest session a regrow may name, in bytes, as an ask
    /// after an arrival may ([`super::Unbegun::SESSION_MOST`]); a
    /// session's id is 36. What it gives: what a node reads, says
    /// and logs of a regrow is bounded, whoever asks.
    pub const SESSION_MOST: usize = super::Unbegun::SESSION_MOST;
}

/// A regrow the node of another machine asks of this one, for
/// [`super::Request::RegrowFor`]: the session, the machine that
/// asks and who asked it there. Only the end of this node's link
/// with `from` is believed to say it, so any other asker's is
/// refused whole; and an ask that says anything more is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrowFor {
    /// The machine whose node asks. Only the end of this node's
    /// link with it may say so: where the node can't prove its asker
    /// that end, the ask is refused, whatever else it says.
    pub from: String,
    /// The session regrown, as [`Regrow::session`] names one, within
    /// the same bound.
    pub session: String,
    /// Who asked that machine's node, as it judged them. It is that
    /// machine's word: the node asked reads nothing by it but that a
    /// strictly fenced asker's is refused, and weighs every other as
    /// a cell's.
    pub by: By,
    /// The address of the cell that asked there, where that node
    /// proved one: an address's shape, 1 to
    /// [`crate::forage::ADDRESS_MOST`] letters and digits. Left out
    /// where it proved none or the person asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
}

/// A session regrown, as [`super::Response::Regrew`] says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regrew {
    /// The session's id, the one it had.
    pub session: String,
    /// The address it is present as.
    pub address: String,
    /// Its new hold, as the start that began it was answered.
    pub started: Started,
    /// The hold that was ended for it, where one ran a program that
    /// was not presenting; left out where none was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// The milliseconds from the ask to its presence.
    pub took_ms: u64,
}
