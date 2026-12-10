//! A session of this machine's as a room's node judges a line
//! against it ([`super`]): what it goes by, and whether it runs or
//! parked.

use std::collections::HashMap;

use serde_json::Value;

use crate::record::{Session, State};

/// A session of this machine's, as a line is judged against it.
pub(super) struct Seat {
    pub(super) session: String,
    pub(super) addresses: Vec<String>,
    pub(super) groups: Vec<String>,
    /// The address it says leads it, where it says one.
    leader: Option<String>,
    /// Whether its process runs, in a turn or waiting for one.
    pub(super) runs: bool,
    /// Whether its last word was that it parked, not that it ended.
    pub(super) parked: bool,
    /// Its session and what it goes by, which a line is judged
    /// against once: a seat that takes up another address is judged
    /// again.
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
        let key = [session.id.as_str(), &addresses.join(","), &groups.join(",")].join(" ");
        Self {
            key,
            session: session.id.clone(),
            addresses,
            groups,
            leader: session.orchestrated_by.clone(),
            runs: matches!(session.state, State::Busy | State::Idle),
            parked: parked && said.get("ended").is_none_or(Value::is_null),
        }
    }

    pub(super) fn goes_by(&self, address: &str) -> bool {
        (self.addresses.iter()).any(|own| own.eq_ignore_ascii_case(address))
    }

    /// Whether it says the session that goes by `address` leads it:
    /// its own word, so it opens no seat but itself.
    pub(super) fn led_by(&self, address: &str) -> bool {
        (self.leader.as_deref()).is_some_and(|leader| leader.eq_ignore_ascii_case(address))
    }
}

/// Which address each of `sessions`, here or elsewhere, says leads
/// it, by each address it goes by.
pub(super) fn leaders<'a>(sessions: impl Iterator<Item = &'a Session>) -> HashMap<String, String> {
    sessions
        .filter_map(|session| Some((session, session.orchestrated_by.clone()?)))
        .flat_map(|(session, leader)| {
            let led = Seat::of(session).addresses;
            led.into_iter()
                .map(move |address| (address, leader.clone()))
        })
        .collect()
}
