//! What a cell says beside how it stands, where it has more to say:
//! of being out of reach, a session whose machine no link reaches
//! and a machine of how many of its sessions are so; of being paused,
//! a session whose presence says it is.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Value, json};

use super::Cell;
use crate::swarm::{Standing, paused};

/// What a cell says beside how it stands, held in one place and only
/// by a cell with something of it to say: of ten thousand cells few
/// have, and each would hold these fields empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Aside {
    /// Of being out of reach.
    OutOfReach(OutOfReach),
    /// Of being paused.
    Paused(Paused),
}

impl Aside {
    /// How `session`'s record stands as a cell and what its cell says
    /// aside, or none for one that has ended. One whose machine no
    /// link reaches stands out of reach whether it ran, was paused or
    /// had parked, since no wake or resume reaches it and nothing says
    /// how it stands there.
    pub(super) fn of_session(session: &Value) -> Option<(Standing, Option<Box<Self>>)> {
        if let Some(far) = OutOfReach::of_session(session) {
            let aside = Box::new(Self::OutOfReach(far));
            return Some((Standing::Unreachable, Some(aside)));
        }
        let standing = Standing::of_cell(session)?;
        let aside = paused(&session["presence"]).then(|| Paused::of_session(session));
        Some((standing, aside.map(Self::Paused).map(Box::new)))
    }

    /// Whether it says its session parked, which lives no longer
    /// however it stands.
    pub(super) const fn parked(&self) -> bool {
        match self {
            Self::OutOfReach(far) => far.parked,
            Self::Paused(paused) => paused.parked,
        }
    }

    /// What a machine says of `many` of its sessions out of reach: none
    /// where none is.
    pub(super) fn of_machine(many: u32) -> Option<Box<Self>> {
        let far = OutOfReach {
            unreachable_since: None,
            parked: false,
            unreachable: Some(many),
        };
        (many > 0).then(|| Box::new(Self::OutOfReach(far)))
    }
}

/// What a cell says of being out of reach.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutOfReach {
    /// Since when a session's machine is out of reach, as the mark its
    /// record's presence bears says, in RFC 3339. Left out where the
    /// record bears none, or one that is no time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unreachable_since: Option<Box<str>>,
    /// Whether a session out of reach had parked, by its presence's
    /// word. It stands out of reach all the same, since no wake
    /// reaches it, and says this so a reader tells it from one that
    /// ran.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
    /// How many of a machine's sessions are out of reach, which the
    /// sessions it `runs` leave out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unreachable: Option<u32>,
}

impl OutOfReach {
    /// What `session`'s record says of it out of reach: none unless its
    /// state says its machine is, and none of one whose presence says
    /// it ended, which stays a day for its peers to hear of and is over
    /// wherever its machine is.
    fn of_session(session: &Value) -> Option<Self> {
        let presence = &session["presence"];
        if session["state"] != json!("unreachable") || !presence["ended"].is_null() {
            return None;
        }
        let since = (presence["unreachableSince"].as_i64())
            .and_then(|at| jiff::Timestamp::from_millisecond(at).ok());
        Some(Self {
            unreachable_since: since.map(|at| at.to_string().into_boxed_str()),
            parked: presence["state"] == json!("parked"),
            unreachable: None,
        })
    }
}

/// The word `true`, for a key a cell says only where it holds, so
/// nothing says it false.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct True;

impl Serialize for True {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(true)
    }
}

/// What a cell says of being paused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Paused {
    /// That its session is paused, said however it stands: one that
    /// asks its person stands by what it asks, and a resume is still
    /// what ends its pause.
    pub paused: True,
    /// The cell that paused a session, by its address in upper case,
    /// as its presence names it. Left out of one its person paused,
    /// whose presence names none, and where what it names is no
    /// address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused_by: Option<Box<str>>,
    /// Whether a paused session parked since, so a resume has to wake
    /// it first.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
}

impl Paused {
    /// What the record of `session`, whose presence says it is paused,
    /// says of its pause.
    fn of_session(session: &Value) -> Self {
        let by = (session["presence"]["pausedBy"].as_str())
            .filter(|by| crate::forage::is_address(by))
            .map(|by| by.to_ascii_uppercase().into_boxed_str());
        Self {
            paused: True,
            paused_by: by,
            parked: Standing::parked(session),
        }
    }
}

/// How many sessions a machine holds: those it runs, and those out of
/// reach, of which nothing says whether they run.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Held {
    /// Those in reach, parked ones among them.
    pub(super) runs: u32,
    /// Those out of reach.
    pub(super) unreachable: u32,
}

/// What each machine holds of `sessions`, by its name.
pub(super) fn held_by(sessions: &[Cell]) -> HashMap<&str, Held> {
    let far = Standing::Unreachable.counted();
    let mut held: HashMap<&str, Held> = HashMap::new();
    for cell in sessions {
        let Some(machine) = cell.machine.as_deref() else {
            continue;
        };
        let of = held.entry(machine).or_default();
        if cell.standing == Some(far) {
            of.unreachable += 1;
        } else {
            of.runs += 1;
        }
    }
    held
}
