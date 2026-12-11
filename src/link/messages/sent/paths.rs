//! The path this end names for a word its own machine's session
//! said: the machines it goes on to, how many may be named, and
//! whom a message is sent to.

use crate::link::{End, Here, answers_to, linked_sessions};
use crate::store;
use crate::store::Store;
use serde_json::Value;
use std::collections::BTreeSet;

/// The most machines an end names as a line's path
/// ([`End::path_of`]), and the most one may name for it to be taken
/// ([`End::note_path`]).
pub(in crate::link) const PATH_MOST: usize = 16;

/// The most a line may be sent to for its path to be named: the
/// most a node reads of one whose sender it tells where it reaches
/// nobody.
const PATH_AIMS_MOST: usize = 16;

/// The addresses the message `body` is sent to, each a peer's by
/// its `@` or by its own group (`#peer`, in either case, then a `/`
/// or a `.`, then the address), as a node reads a line whose sender
/// it tells where it reaches nobody; none where it is sent to more
/// than [`PATH_AIMS_MOST`].
fn aimed_at(body: &Value) -> Vec<&str> {
    let to = body.get("to").and_then(Value::as_array);
    let to = to.map_or(&[][..], Vec::as_slice);
    if to.len() > PATH_AIMS_MOST {
        return Vec::new();
    }
    (to.iter().filter_map(Value::as_str))
        .filter_map(peer_aimed_at)
        .collect()
}

/// The address `to` names: a peer's by its `@`, or by its own group.
fn peer_aimed_at(to: &str) -> Option<&str> {
    to.strip_prefix('@').or_else(|| {
        let (group, address) = to.split_at_checked(6)?;
        let lead = group.strip_suffix(['/', '.'])?;
        lead.eq_ignore_ascii_case("#peer").then_some(address)
    })
}

impl<S: Store> End<S> {
    /// The machines this end names as the path of `body`, a word
    /// its `own` machine's session said, as this machine, declaring
    /// itself a worker, sends it to an end that is none to it
    /// ([`Self::sends_to_a_worker`]), whole or judged: those this
    /// machine links itself, read once into `linked`
    /// ([`linked_sessions`]), that a session answering an address
    /// the word is sent to lives on, as the store knows now. That
    /// end's node keeps the word and can't see those links: of a
    /// session it never saw it told the sender the line reached
    /// nobody, though the rooms' own link had carried it. The word
    /// is of where the line is sent, never that it was read there.
    /// What this machine heard over a link is its sender's to name a
    /// path for, and a worker reads no path.
    pub(in crate::link) fn path_of(
        &self,
        own: bool,
        body: &Value,
        linked: &mut Option<Vec<store::Presence>>,
    ) -> Vec<String> {
        let names = own && matches!(self.homed.here, Here::Worker) && !self.sends_to_a_worker();
        let aims = if names { aimed_at(body) } else { Vec::new() };
        if aims.is_empty() {
            return Vec::new();
        }
        let linked =
            linked.get_or_insert_with(|| linked_sessions(self.store.presences(), &self.other));
        let on: BTreeSet<&str> = (linked.iter())
            .filter(|one| aims.iter().any(|aim| answers_to(one, aim)))
            .filter_map(|one| one.elsewhere.as_deref())
            .collect();
        on.into_iter().take(PATH_MOST).map(str::to_owned).collect()
    }
}
