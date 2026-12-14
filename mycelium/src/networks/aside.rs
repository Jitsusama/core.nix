//! What a cell says beside how it stands, where it has more to say:
//! of being out of reach, a session whose machine no link reaches
//! and a machine of how many of its sessions are so.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Value, json};

use super::Cell;
use crate::swarm::Standing;

/// What a cell says beside how it stands, held in one place and only
/// by a cell with something of it to say: of ten thousand cells few
/// have, and each would hold these fields empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Aside {
    /// Of being out of reach.
    OutOfReach(OutOfReach),
}

impl Aside {
    /// How `session`'s record stands as a cell and what its cell says
    /// aside, or none for one that has ended. One whose machine no
    /// link reaches stands out of reach whether it ran or had parked,
    /// since no wake reaches it and nothing says how it stands there.
    pub(super) fn of_session(session: &Value) -> Option<(Standing, Option<Box<Self>>)> {
        if let Some(far) = OutOfReach::of_session(session) {
            let aside = Box::new(Self::OutOfReach(far));
            return Some((Standing::Unreachable, Some(aside)));
        }
        Some((Standing::of_cell(session)?, None))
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
