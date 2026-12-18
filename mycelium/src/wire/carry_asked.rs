//! A carry of a machine's one session that a program asks, and who
//! asks it, which `../wire.rs` keeps apart from itself for its
//! length.

use serde::{Deserialize, Serialize};

/// Who asks a carry the person didn't: a program on the machine that
/// made an agents' machine, by the unit it runs in, and why it asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByAProgram {
    /// The unit the program runs in, as its machine's node told it.
    pub unit: String,
    /// Why it asks, in its own words.
    pub why: String,
    /// How long its order stands, or that it takes one back.
    #[serde(flatten)]
    pub standing: crate::carry::Standing,
}

/// A carry a program on this machine's maker asks
/// ([`super::Request::CarryAsked`]): carry the one session of a
/// hypha that stands on this machine to a machine beside it. A
/// machine takes this only from the machine that made it, over a
/// link its key proved: the end of that link hands it to the
/// machine's node, saying which machine asked as `from`, and the
/// node believes that word as it believes a mark asked laid or
/// lifted ([`super::Request::Stays`]). The node tells the session,
/// keeps the carry as ordered by its own name and carries it on, or
/// refuses it with the session told nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarryAsked {
    /// The quest whose session is carried.
    pub quest: String,
    /// The machine beside this one it goes to.
    pub to: String,
    /// The machine whose program asks, as its link's end here says.
    pub from: String,
    /// The unit that program runs in, why it asks and for how long.
    #[serde(flatten)]
    pub asked: ByAProgram,
}
