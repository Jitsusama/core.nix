//! What sessions use on a machine a node names, as that node is
//! asked it at its own socket; and the words such an ask is refused
//! in that a reader tells one refusal from another by.
//!
//! A program that draws what each session uses reads a refusal and
//! says its cause in words of its own, so it matches how a refusal
//! opens and never the rest of it. Those openings are the constants
//! of this file and of no other, each said after the machine's
//! name, and they stay as they are: such a reader keeps a copy of
//! them, and a check of its own holds that copy to this file.

use serde::{Deserialize, Serialize};

/// An ask of a node what sessions use on a machine it names
/// ([`crate::hold::uses::Uses`]): the node asks that machine over
/// the link reaching it now, dialling none, one ask of a machine at
/// a time, and passes on what came back of the sessions named
/// alone, or says why not in words that open with the machine's
/// name. What it passes on is the word of the machine a link here
/// reaches under that name, which chose each figure of it, so
/// nothing is judged by it. Named its own machine, the node answers
/// from its own holds, and it answers so to the end of a link that
/// asks for another machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsesOn {
    /// The machine asked, by its name.
    pub machine: String,
    /// Each session's id, within the bounds an ask how sessions
    /// stand is held to ([`super::Stands::named_within`]).
    pub sessions: Vec<String>,
}

/// How a refusal goes on after the machine's name where no link
/// reaches that machine now, one the node let rest among them.
pub const UNREACHED: &str = " is reached by no link here now";

/// How it goes on where an ask of the same kind is out to that
/// machine already.
pub const BUSY: &str = " is being asked what sessions use there for another ask";

/// How it goes on where the ask names more sessions than one ask
/// carries, or one by too long an id.
pub const PAST: &str = " is asked what ";

/// How it goes on where the machine answered, and nothing of what
/// it answered can be passed on: nothing in time, a refusal of its
/// own, an answer to something else or figures out of shape.
pub const UNANSWERED: &str = " answered ";

/// What a link here from before this ask carries none of, in the
/// words that follow the machine's name and «'s link here is too
/// old to carry».
pub const AN_OLDER_LINK_CARRIES_NO: &str = "an ask what sessions use";

/// What the machine's end of a link from before this ask can't do,
/// in the words that follow the machine's name and «'s mycelium is
/// too old to».
pub const AN_OLDER_END_CANNOT: &str = "say what a session uses there";

/// Whether `why`, what came back for an ask of `machine` what
/// sessions use, is what this machine says of a build from before
/// the ask: its node, of a link here that never said it carries one,
/// or its end of the link, of an end there that never said it hands
/// one on. Either way the node of `machine` was asked nothing, which
/// its asker says apart from an ask that node left unanswered.
#[must_use]
pub fn from_before(machine: &str, why: &str) -> bool {
    why == format!("{machine}'s link here is too old to carry {AN_OLDER_LINK_CARRIES_NO}")
        || why == format!("{machine}'s mycelium is too old to {AN_OLDER_END_CANNOT}")
}
