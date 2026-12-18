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

/// A carry a program on this machine's maker asks ([`super::Request::CarryAsked`]).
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
