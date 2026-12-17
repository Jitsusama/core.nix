//! What one session's record makes, of itself alone: its cell, the
//! title of the quest it works on, the addresses it was renamed from
//! and what it says it did. It is a reading of that record and of
//! nothing else, so what was made of a record says what a making of
//! it now would, for as long as the record says the same.

use serde_json::Value;

use super::session::session_cell;
use super::{Cell, EventLine};

#[cfg(test)]
thread_local! {
    /// How many sessions' records this thread read for what each
    /// makes.
    static SESSIONS_READ: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// What one session's record makes.
#[derive(Clone)]
pub struct OfSession {
    /// The title of the quest it works on, by the quest's short id in
    /// lower case, where its record says both.
    pub(super) quest: Option<(String, String)>,
    /// Each address it goes by beside its own, to its own, both in
    /// lower case, where it lives.
    pub(super) renamed: Vec<(String, String)>,
    /// Its cell, or none for one that has ended.
    pub(super) cell: Option<Cell>,
    /// What it says it did, each a line of its cell's.
    pub(super) events: Vec<EventLine>,
}

impl OfSession {
    /// What `session`, a session's record, makes.
    #[must_use]
    pub fn of(session: &Value) -> Self {
        #[cfg(test)]
        SESSIONS_READ.set(SESSIONS_READ.get() + 1);
        let quest = &session["presence"]["questInfo"];
        let quest = (quest["short"].as_str())
            .zip(quest["title"].as_str())
            .map(|(short, title)| (short.to_lowercase(), title.to_owned()));
        let cell = session_cell(session);
        Self {
            quest,
            renamed: renamed_by(session),
            events: (cell.iter())
                .flat_map(|cell| events_of(session, cell))
                .collect(),
            cell,
        }
    }

    /// How many sessions' records this thread has read for what each
    /// makes, for the tests that hold a mycelium made again to one
    /// reading of each session that moved.
    #[cfg(test)]
    #[must_use]
    pub fn read_here() -> u32 {
        SESSIONS_READ.get()
    }
}

/// Each address `session`, if living, goes by beside its own, to its
/// own, both in lower case, as the node's teams fold them
/// (`node::team`): an orchestrator renamed keeps its old address, and
/// the sessions it spawned before still hear the old one's group.
fn renamed_by(session: &Value) -> Vec<(String, String)> {
    if !matches!(session["state"].as_str(), Some("busy" | "idle")) {
        return Vec::new();
    }
    let Some(own) = session["address"].as_str() else {
        return Vec::new();
    };
    session["presence"]["addresses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|other| *other != own)
        .map(|other| (other.to_lowercase(), own.to_lowercase()))
        .collect()
}

/// The events a session record says, each a line of `cell`'s.
fn events_of<'a>(session: &'a Value, cell: &'a Cell) -> impl Iterator<Item = EventLine> + 'a {
    session["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(move |event| {
            let text = |field: &str| event[field].as_str().map(str::to_owned);
            Some(EventLine {
                kind: "event",
                cell: cell.name.clone(),
                session: cell.id.clone()?,
                at: text("at")?,
                what: text("kind")?,
                place: text("where")?,
                title: text("title")?,
            })
        })
}
