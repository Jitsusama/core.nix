//! How the holds that one machine's relayed starts began on another
//! ended, as the end of the link between the two reads them of one
//! node and tells them to the other.
//!
//! A start relayed to another machine is counted by the node that
//! relayed it and begun by the node it went to. Only the second is
//! told how the hold ended, so its book alone says a program that
//! left as it began, and the node that counted the start says a hold
//! nobody names for as long as it keeps the line. So the end of the
//! link reads those ends of the node that began the holds
//! ([`Asked`], [`Answered`]) and tells them to the node that relayed
//! the starts ([`Told`]), whose book then says each by the start it
//! counted.

use serde::{Deserialize, Serialize};

use super::Unbegun;
use crate::node::demand::names_a_machine;

/// The most holds one answer or one telling says the end of. What it
/// gives: what a link's end and a node say and keep of either is
/// bounded, whoever asks or tells.
pub const MOST: usize = 64;

/// How one hold ended, as the book of the node that began it says:
/// the hold by its id on the machine it ended on, and what that
/// book keeps of its end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldEnded {
    /// The hold's id on the machine it ended on.
    pub held: String,
    /// How long after its holder held it, in milliseconds.
    pub after_ms: u64,
    /// The code its program left with, where one was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<i32>,
    /// The signal that ended it, where one was read and no code. A
    /// book keeps a code or a signal and never both, so a record
    /// that says both is no book's word, and the node told it
    /// refuses the telling ([`Told::amiss`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
}

/// Which machine's relayed starts are asked of
/// ([`crate::wire::Request::RelayedEnded`]): how the holds that one
/// machine's relayed starts began on this one ended, answered
/// [`crate::wire::Response::RelayedEnded`] by this node's own book
/// of starts. A node answers it only to the end of its link with
/// that machine, which says the machine as `from`; a client that
/// says no `from` is refused: how another session's hold ended is
/// no session's to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// The machine that relayed the starts, as the end of its link
    /// with this one says; absent where a client asks, which is
    /// refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// What a node answers [`Asked`] by its own book of starts
/// ([`crate::wire::Response::RelayedEnded`]), of the holds on its
/// own machine whose newest start the asking machine relayed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answered {
    /// Those whose start says an end, the newest start first,
    /// [`MOST`] at the most.
    pub ended: Vec<HoldEnded>,
    /// How many more say an end and stand unsaid here, being past
    /// [`MOST`]; absent where none does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut: Option<u64>,
    /// How many say no end yet and are named by no session, so an
    /// end may still be kept of each.
    pub unsettled: u64,
    /// When the newest start among the unsettled was asked, in
    /// milliseconds since 1970; absent where none is unsettled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
}

/// How holds ended on a machine, as the end of this node's link with
/// that machine tells the node that relayed the starts that began
/// them ([`crate::wire::Request::EndedFrom`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Told {
    /// The machine the holds ended on, as the end of its link with
    /// this one says.
    pub from: String,
    /// How each ended, as that machine's node answered ([`Answered`]).
    pub ended: Vec<HoldEnded>,
}

impl Told {
    /// What of this is past a bound or can't be what it says, in
    /// fixed words that say nothing it named, or nothing where it
    /// is within them all: a machine by what a machine's name may
    /// be, [`MOST`] holds at the most, each named and no longer
    /// than a hold's id may be asked after ([`Unbegun::HELD_MOST`]),
    /// and none said to have ended by both a code and a signal.
    /// What it gives: a node told of ends keeps a bounded count of
    /// well formed ones or none at all, whoever tells it, and
    /// nothing is ever cut to fit.
    #[must_use]
    pub fn amiss(&self) -> Option<&'static str> {
        let named = |held: &str| !held.is_empty() && held.len() <= Unbegun::HELD_MOST;
        if !names_a_machine(&self.from) {
            Some("the machine it names could be no machine's name")
        } else if self.ended.len() > MOST {
            Some("it tells of more than 64 holds")
        } else if !self.ended.iter().all(|one| named(&one.held)) {
            Some("it names no hold, or one past 64 bytes")
        } else if (self.ended.iter()).any(|one| one.exit.is_some() && one.signal.is_some()) {
            Some("a hold it tells of ended by both a code and a signal")
        } else {
            None
        }
    }
}

const _: () = assert!(
    MOST == 64 && Unbegun::HELD_MOST == 64,
    "the words `Told::amiss` refuses by say these two numbers, so change them together"
);
