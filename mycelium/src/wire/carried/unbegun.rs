//! An arrival asked after: whether the arrival of a carried session
//! that one machine's carry asked of another began no session there.

use serde::{Deserialize, Serialize};

/// An arrival asked after ([`crate::wire::Request::Unbegun`]): whose it was, the
/// hold its start was answered with where the asker kept that, and
/// which machine asks. What is answered is the asked node's own
/// reading of its own holds and sessions, never the arrival's words
/// nor a session's.
///
/// Whether the arrival of a carried session that another
/// machine's carry asked of this one began no session here,
/// answered [`crate::wire::Response::Noted`] where none did:
/// no hold here names the session, none of it waits to start, and
/// none was present here since its start was asked. Anything else
/// is refused saying which, and is no yes. It is answered only to the
/// end of its link with the machine that asks, which says that
/// machine as `from`; a client that says no `from` is refused:
/// a session has no say in where another runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unbegun {
    /// The session the arrival would have run.
    pub session: String,
    /// The hold the asked machine answered the arrival's start with,
    /// where the node that asked the start kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// The machine that asks, as the end of its link with this one
    /// says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl Unbegun {
    /// The longest session an ask after an arrival may name, in
    /// bytes; a session's id is 36. What it gives: what a link's end
    /// and a node say and keep of an ask is bounded, whoever asks.
    pub const SESSION_MOST: usize = 128;

    /// The longest hold an ask after an arrival may name, in bytes;
    /// a hold's id is 8.
    pub const HELD_MOST: usize = 64;

    /// Whether an ask that names `session` and `held` names no more
    /// than those bounds.
    #[must_use]
    pub fn named_within(session: &str, held: Option<&str>) -> bool {
        session.len() <= Self::SESSION_MOST && held.is_none_or(|held| held.len() <= Self::HELD_MOST)
    }
}
