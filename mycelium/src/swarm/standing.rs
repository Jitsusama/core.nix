//! How a session stands: the words it is counted, headed and said
//! by, and how a record of one is read as standing.

use serde_json::{Value, json};

use super::{FAINT, RED, YELLOW};

/// How a session stands, as a team counts it, worst first, and dormant
/// after them, as a cell is that parked to give back its memory, which a
/// team doesn't count. Last is out of reach, as a cell is whose machine
/// no link reaches: nothing says how it stands there, so it is kept and
/// said so rather than let fall out of what a person finds it by, and a
/// team doesn't count it either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Standing {
    NeedsYou,
    Stuck,
    Moving,
    Quiet,
    Dormant,
    Unreachable,
}

impl Standing {
    /// Each a team counts, in the order the header says them.
    pub(super) const EACH: [Self; 4] = [Self::NeedsYou, Self::Stuck, Self::Moving, Self::Quiet];

    /// Each a cell may stand as, in the order the header says them.
    pub(crate) const CELLS: [Self; 5] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Moving,
        Self::Quiet,
        Self::Dormant,
    ];

    /// Each a cell may stand as and a network counts: those the header
    /// says, then out of reach, which no header has a column for.
    pub(crate) const COUNTED: [Self; 6] = [
        Self::NeedsYou,
        Self::Stuck,
        Self::Moving,
        Self::Quiet,
        Self::Dormant,
        Self::Unreachable,
    ];

    /// The word a team record counts it by.
    pub(crate) const fn counted(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs-you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "unreachable",
        }
    }

    /// Its column's header, which is its column's width too.
    pub(super) const fn header(self) -> &'static str {
        match self {
            Self::NeedsYou => "need you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "out of reach",
        }
    }

    /// The word a session's line says it with.
    pub(crate) const fn said(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "out of reach",
        }
    }

    pub(super) fn from_counted(word: &str) -> Option<Self> {
        Self::EACH.into_iter().find(|each| each.counted() == word)
    }

    /// How a session record stands as a cell: dormant where it parked,
    /// whether its process has ended yet or not, else as a team counts it,
    /// and none for one that has ended otherwise. Once the process of a
    /// session the node says runs `here` has ended, it's parked only as
    /// the node judges it, with something left to wake it; once nothing
    /// is, it has ended, whatever its presence still says. Of any other,
    /// its presence's word is all the node has, as it is of a record from
    /// a node that says no `here`. Whether its machine is out of reach is
    /// read before this, of its record's state
    /// ([`crate::networks::OutOfReach`]).
    pub(crate) fn of_cell(session: &Value) -> Option<Self> {
        let parked = json!("parked");
        let judged = session["here"] == json!(true) && session["standing"] != json!("running");
        if session["standing"] == parked || !judged && session["presence"]["state"] == parked {
            return Some(Self::Dormant);
        }
        Self::of(session)
    }

    /// What a session standing so is doing, or asks, where it says.
    pub(crate) fn doing(self, session: &Value) -> Option<&str> {
        match self {
            Self::NeedsYou => session["wants"]["said"].as_str(),
            Self::Stuck => Some("paused"),
            Self::Moving | Self::Quiet => session["step"].as_str(),
            Self::Dormant | Self::Unreachable => None,
        }
    }

    /// How a session record stands, or none for one that has ended.
    pub(crate) fn of(session: &Value) -> Option<Self> {
        let state = session["state"].as_str()?;
        if !matches!(state, "busy" | "idle") {
            return None;
        }
        if !session["wants"].is_null() {
            Some(Self::NeedsYou)
        } else if session["presence"]["paused"].as_bool() == Some(true) {
            Some(Self::Stuck)
        } else if state == "busy" {
            Some(Self::Moving)
        } else {
            Some(Self::Quiet)
        }
    }

    /// The colour a terminal says it in: needing you in yellow, stuck in
    /// red, quiet faint, so what to look at stands out before it's read.
    pub(crate) const fn colour(self) -> &'static str {
        match self {
            Self::NeedsYou => YELLOW,
            Self::Stuck => RED,
            Self::Moving => "",
            Self::Quiet | Self::Dormant | Self::Unreachable => FAINT,
        }
    }
}
