//! How a session stands as its team counts it.

use std::collections::HashSet;

use serde_json::Value;

use crate::record::{Session, State};

/// How a session stands as its team counts it, worst first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Attention {
    /// It waits on its person.
    NeedsYou,
    /// It can't go on by itself: paused, or parked by a hold.
    Stuck,
    /// It runs a turn.
    Moving,
    /// It waits for something to do.
    Quiet,
}

impl Attention {
    /// Each, in the order a team counts them.
    pub(super) const EACH: [Self; 4] = [Self::NeedsYou, Self::Stuck, Self::Moving, Self::Quiet];

    /// How `session` stands, or nothing for one that has ended or whose
    /// machine is out of reach, which a team doesn't count. One of
    /// `parked`, the sessions parked on this machine, is stuck.
    pub(super) fn of(session: &Session, parked: &HashSet<String>) -> Option<Self> {
        match session.state {
            State::Ended | State::Unreachable => None,
            _ if session.wants.is_some() => Some(Self::NeedsYou),
            _ if parked.contains(&session.id) || paused(session) => Some(Self::Stuck),
            State::Busy => Some(Self::Moving),
            State::Idle => Some(Self::Quiet),
        }
    }

    /// The word a record says it with.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs-you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
        }
    }
}

/// Whether `session`'s presence says it is paused.
fn paused(session: &Session) -> bool {
    session
        .presence
        .get("paused")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}
