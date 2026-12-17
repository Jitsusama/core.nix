//! What waits on the mesh as the node says it: the records of the
//! `unanswered` kind, and the addresses each peer goes by, which every
//! reading of what waits asks ([`goes_by`]), the day's talk by spans
//! among them ([`super::tie::spans`]).

use std::collections::{BTreeMap, HashMap};

use super::{Shared, millis_at};
use crate::daemon;
use crate::record::Session;
use crate::store::Store;
use crate::unanswered;

/// Every address each peer goes by, by each of them, uppercase.
pub(super) struct GoesBy(HashMap<String, Vec<String>>);

impl GoesBy {
    /// Every address the peer going by `address` goes by, that one
    /// among them, or none where no session goes by it.
    pub(super) fn of(&self, address: &str) -> Vec<String> {
        let known = self.0.get(&address.to_ascii_uppercase());
        known.cloned().unwrap_or_default()
    }
}

/// The addresses each peer goes by, as `sessions`' presences give
/// them: every one a session lists, and its own.
pub(super) fn goes_by<'s>(sessions: impl Iterator<Item = &'s Session>) -> GoesBy {
    let mut aliases: HashMap<String, Vec<String>> = HashMap::new();
    for session in sessions {
        let mut addresses: Vec<String> = session.presence["addresses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_ascii_uppercase)
            .collect();
        addresses.push(session.address.to_ascii_uppercase());
        for address in &addresses {
            aliases
                .entry(address.clone())
                .or_default()
                .extend(addresses.iter().cloned());
        }
    }
    GoesBy(aliases)
}

impl<S: Store> Shared<S> {
    /// The questions waiting and holds standing on the mesh as the daemon
    /// interface holds them, a peer going by each address its sessions'
    /// presences give it.
    pub(super) fn unanswered_records(&self) -> BTreeMap<String, serde_json::Value> {
        let now = jiff::Timestamp::now().as_millisecond();
        let inner = self.lock();
        let aliases = goes_by(inner.state.each_session());
        let open = inner.state.unanswered(|address| aliases.of(address), now);
        drop(inner);
        open.iter()
            .map(|open| {
                let (id, fields) = open.fields();
                let heard = millis_at(&open.message.at);
                let record = daemon::record(unanswered::KIND, &id, heard, fields);
                (daemon::key(unanswered::KIND, &id), record)
            })
            .collect()
    }
}
