//! What a node has on the machines it links itself, as it answers an
//! ask for its business.

use serde::{Deserialize, Serialize};

/// What a node has on the machines it links itself
/// ([`super::Request::Business`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Business {
    /// The whole in a line a person reads.
    pub says: String,
    /// What the node weighed of each machine, by the names [`Linked`]
    /// says them under. What a node doesn't name here it never asked
    /// of any machine, so a machine said with nothing is one with
    /// none of these, and unknown in all else.
    #[serde(default)]
    pub weighs: Vec<String>,
    /// Each machine whose claim the node's own process holds now, in
    /// the order of their names: a link holds its machine's claim
    /// while it runs, so these are the machines the node links
    /// itself, and never one whose link another machine dialled,
    /// which a process apart serves. What puts a machine away as its
    /// link ends holds the claim for that moment too, so a row is no
    /// proof a link stands.
    pub linked: Vec<Linked>,
}

/// A machine a node links itself, and what the node has there. Each
/// is left out where there is none, and a reader built before a word
/// said here passes that word over.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Linked {
    /// Its name.
    pub machine: String,
    /// How many sessions the node holds under it that haven't ended:
    /// each busy or idle by that machine's word, and each held out of
    /// reach. A stub another machine tells counts under its teller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<usize>,
    /// How many the node holds under it that read as ended and stand
    /// still, as a parked one does for its address: a line to that
    /// address wakes it, so a machine with these alone isn't empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parked: Option<usize>,
    /// Whether it is no worker of the node's, as a person's other
    /// machine: a link never ended for having nothing on it. Read
    /// from the mark a link sets as it is let in, so a machine whose
    /// first link of this run is yet to be let in reads as one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lasting: bool,
}

impl Linked {
    /// What this build weighs of a machine and reads of one, by the
    /// names it is said under ([`Business::weighs`]). A reader that
    /// reads an answer into this passes over a word said under any
    /// other name, so one that prints it again checks the node
    /// weighed none but these first.
    pub const WEIGHS: [&'static str; 3] = ["sessions", "parked", "lasting"];
}
