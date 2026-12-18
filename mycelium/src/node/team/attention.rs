//! How a session stands as its team counts it.

use std::collections::HashSet;

use serde_json::json;

use crate::record::{Session, State};

/// How a session stands as its team counts it, worst first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Attention {
    /// It waits on its person.
    NeedsYou,
    /// It can't go on by itself: parked by a hold while its record
    /// says it runs.
    Stuck,
    /// Its person, or a cell for them, paused it, and a resume ends it.
    Paused,
    /// It runs a turn.
    Moving,
    /// It waits for something to do.
    Quiet,
}

impl Attention {
    /// Each, in the order a team counts them.
    pub(super) const EACH: [Self; 5] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Paused,
        Self::Moving,
        Self::Quiet,
    ];

    /// How `session` stands, or nothing for one that has ended or whose
    /// machine is out of reach, which a team doesn't count. One of
    /// `parked`, the sessions parked on `here`, this machine, is stuck,
    /// unless it is paused, since a resume is what a paused one waits
    /// on. One that parked while paused is paused still once woken, so
    /// it is counted paused: on this machine while it is among
    /// `parked`, with a hold left to wake it, and on any other by its
    /// presence's word, which is all the node has of it. A want a
    /// rehearsal laid is counted as none
    /// ([`Session::shown_want`]).
    pub(super) fn of(session: &Session, parked: &HashSet<String>, here: &str) -> Option<Self> {
        let paused = || crate::swarm::paused(&session.presence);
        let parked = || parked.contains(&session.id);
        match session.state {
            State::Unreachable => None,
            State::Ended => {
                let wakes = || session.machine != here || parked();
                let naps = session.presence["state"] == json!("parked");
                (naps && paused() && wakes()).then_some(Self::Paused)
            }
            _ if session.shown_want().is_some() => Some(Self::NeedsYou),
            _ if paused() => Some(Self::Paused),
            _ if parked() => Some(Self::Stuck),
            State::Busy => Some(Self::Moving),
            State::Idle => Some(Self::Quiet),
        }
    }

    /// The word a record says it with.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs-you",
            Self::Stuck => "stuck",
            Self::Paused => "paused",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
        }
    }
}
