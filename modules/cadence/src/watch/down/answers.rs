//! What a realm's node answers of each other machine: its link, its power
//! and the sessions it holds. A machine read unreachable is told with what
//! it held when last read ready: on 2 December Joel asked whether work was
//! being lost when told machines were gone, and the notice said nothing of
//! what was on them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Reading, Seen};

/// Each machine the realm's node lists but this one, from what `mycelium
/// machines` and `sessions` answer; none when the node doesn't answer
/// `machines`.
#[must_use]
pub fn seen(realm: &str, machines: &str, sessions: &str, this: &str) -> Vec<Seen> {
    let held = held_by(sessions);
    crate::elsewhere::machines(machines)
        .unwrap_or_default()
        .iter()
        .filter_map(|machine| {
            let name = machine["name"].as_str().filter(|name| *name != this)?;
            let reading = match machine["state"].as_str() {
                Some("ready") => Reading::Ready,
                Some("unreachable") => Reading::Down,
                _ => Reading::Unread,
            };
            Some(Seen {
                machine: name.to_owned(),
                realm: realm.to_owned(),
                reading,
                working: held
                    .as_ref()
                    .map(|by| by.get(name).is_some_and(|on| on.busy > 0)),
                // A node gives a charge only for a machine's own battery, a
                // Mac's included, never a peripheral's, and a desktop's
                // power with none; it leaves out only power it couldn't read.
                battery: match &machine["power"] {
                    serde_json::Value::Null => None,
                    power => Some(
                        power["on_battery"].as_bool() == Some(true) || power["charge"].is_u64(),
                    ),
                },
                heard: machine["measured_at"]
                    .as_str()
                    .and_then(|at| at.parse::<jiff::Timestamp>().ok())
                    .map(jiff::Timestamp::as_second),
                held: held
                    .as_ref()
                    .map(|by| by.get(name).copied().unwrap_or_default()),
            })
        })
        .collect()
}

/// How many sessions a machine holds, and how many of them are busy.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Held {
    pub sessions: usize,
    pub busy: usize,
}

impl Held {
    /// Its sessions as a notice says them, such as "3 sessions, 2 busy".
    #[must_use]
    pub fn said(self) -> String {
        let sessions = match self.sessions {
            1 => "1 session".to_owned(),
            n => format!("{n} sessions"),
        };
        format!("{sessions}, {} busy", self.busy)
    }

    /// What two realms' readings of one machine held, as one: two realms
    /// may list the same sessions, so the one listing more busy, then more
    /// in all, speaks for both rather than their sum, as a busy one is why
    /// it's told.
    #[must_use]
    pub fn either(a: Option<Self>, b: Option<Self>) -> Option<Self> {
        match (a, b) {
            (Some(a), Some(b)) if (b.busy, b.sessions) > (a.busy, a.sessions) => Some(b),
            (a, b) => a.or(b),
        }
    }
}

/// What a machine told down held when last read ready, as a sentence:
/// only that a session was busy, which is why it's told, when its node
/// didn't say its sessions.
pub fn holding(held: Option<Held>) -> String {
    match held {
        Some(held) => format!("When last read ready it held {}.", held.said()),
        None => "When last read ready a session on it was busy.".to_owned(),
    }
}

/// What each machine holds, from what `mycelium sessions` answers; none
/// when the node didn't say which sessions it has. Only a session busy or
/// idle is held: the node lists ended and parked ones too, and those hold
/// no work.
fn held_by(sessions: &str) -> Option<BTreeMap<String, Held>> {
    let listed: Vec<serde_json::Value> = serde_json::Deserializer::from_str(sessions)
        .into_iter::<serde_json::Value>()
        .map_while(Result::ok)
        .find_map(|said| said["Ok"]["Sessions"].as_array().cloned())?;
    let mut by = BTreeMap::<String, Held>::new();
    for session in &listed {
        let state = session["state"].as_str();
        if let Some(machine) = session["machine"]
            .as_str()
            .filter(|_| matches!(state, Some("busy" | "idle")))
        {
            let on = by.entry(machine.to_owned()).or_default();
            on.sessions += 1;
            on.busy += usize::from(state == Some("busy"));
        }
    }
    Some(by)
}
