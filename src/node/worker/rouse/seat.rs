//! A session of this machine's as a room's node judges a line
//! against it ([`super`]): what it goes by, and whether it runs or
//! parked; and who leads whom among the sessions the node holds.

use std::collections::HashMap;

use serde_json::Value;

use crate::record::{Session, State};

/// A session of this machine's, as a line is judged against it.
pub(super) struct Seat {
    pub(super) session: String,
    pub(super) addresses: Vec<String>,
    pub(super) groups: Vec<String>,
    /// The name it says leads it, where it says one.
    leader: Option<String>,
    /// Whether its process runs, in a turn or waiting for one.
    pub(super) runs: bool,
    /// Whether its last word was that it parked, not that it ended.
    pub(super) parked: bool,
    /// Its session, what it goes by and the name it says leads it,
    /// which a line is judged against once: a seat that takes up
    /// another address, or names its leader anew, is judged again.
    pub(super) key: String,
}

impl Seat {
    pub(super) fn of(session: &Session) -> Self {
        let said = &session.presence;
        let mut addresses = crate::forage::addresses(said.get("addresses").unwrap_or(&Value::Null));
        if !addresses.contains(&session.address) {
            addresses.push(session.address.clone());
        }
        let groups: Vec<String> = (said.get("groups").and_then(Value::as_array).into_iter())
            .flatten()
            .filter_map(|group| group.as_str().map(str::to_owned))
            .collect();
        let parked = said.get("state").and_then(Value::as_str) == Some("parked");
        let leader = session.orchestrated_by.clone();
        let key = [
            session.id.as_str(),
            &addresses.join(","),
            &groups.join(","),
            leader.as_deref().unwrap_or_default(),
        ]
        .join(" ");
        Self {
            key,
            session: session.id.clone(),
            addresses,
            groups,
            leader,
            runs: matches!(session.state, State::Busy | State::Idle),
            parked: parked && said.get("ended").is_none_or(Value::is_null),
        }
    }

    pub(super) fn goes_by(&self, address: &str) -> bool {
        (self.addresses.iter()).any(|own| own.eq_ignore_ascii_case(address))
    }
}

/// Who leads whom among the sessions a node holds, here or
/// elsewhere, each by its own presence's word.
pub(super) struct Leads {
    /// The address each session says leads it, by each address it
    /// goes by.
    said: HashMap<String, String>,
    /// What each session goes by: each of its addresses, and its id.
    names: Vec<Vec<String>>,
}

impl Leads {
    pub(super) fn of<'a>(sessions: impl Iterator<Item = &'a Session>) -> Self {
        let (mut said, mut names) = (HashMap::new(), Vec::new());
        for session in sessions {
            let mut goes_by = Seat::of(session).addresses;
            if let Some(leader) = &session.orchestrated_by {
                said.extend(goes_by.iter().map(|led| (led.clone(), leader.clone())));
            }
            goes_by.push(session.id.clone());
            names.push(goes_by);
        }
        Self { said, names }
    }

    /// The address the session that goes by `address` says leads it.
    pub(super) fn leader_of(&self, address: &str) -> Option<&String> {
        self.said.get(address)
    }

    /// Whether `seat` says the session that sends as `from` leads
    /// it: its own word, so it opens no seat but itself. It names
    /// its leader by one name, and that is `from`, in any case, or
    /// another name of one session held here that goes by both.
    pub(super) fn asks(&self, seat: &Seat, from: &str) -> bool {
        let Some(leader) = seat.leader.as_deref() else {
            return false;
        };
        let goes_by =
            |names: &[String], name: &str| names.iter().any(|own| own.eq_ignore_ascii_case(name));
        leader.eq_ignore_ascii_case(from)
            || (self.names.iter()).any(|names| goes_by(names, from) && goes_by(names, leader))
    }
}
