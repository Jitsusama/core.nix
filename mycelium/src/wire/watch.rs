//! What a watch asks for, as a socket is asked for one.

use serde::{Deserialize, Serialize};

use crate::group::Pattern;

/// What a watch asks for ([`super::Request::Watch`]): which messages,
/// how many of them first, and whether sessions with them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    /// Which groups' messages to send, or none when not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Pattern>,
    /// How many of the latest messages the first state holds, none when
    /// not given.
    #[serde(default)]
    pub recent: usize,
    /// Whether it is sent messages alone: no session in its first
    /// state, and none as one comes, changes or goes. A session's
    /// watch of its own messages reads no session, and among
    /// thousands of them each was sent every other's every change.
    /// Left out where it is sent sessions too, as every watch was
    /// before the word, so a node from before it is asked what it
    /// always was and a watch from before it is sent what it always
    /// was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub messages_only: bool,
}

impl Watch {
    /// A watch of `groups`' messages, the latest `recent` of them
    /// first, and of every session.
    #[must_use]
    pub fn of(groups: Option<Pattern>, recent: usize) -> Self {
        Self {
            groups,
            recent,
            messages_only: false,
        }
    }
}
