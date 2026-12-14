//! What the program that made a machine says of it to the node that
//! asked for the make, between that node's dials: that the machine
//! is stopped, started or released, and in whose words.
//!
//! A node learns the three from the way in to a machine, which says
//! them only as it is dialled. The maker's program knows each the
//! moment it has done it, so it says so once at the node's own
//! socket ([`super::Request::MadeSaid`]), and the node answers
//! whether it kept the word and why ([`super::Response::MadeSaid`]).
//! A word lost loses nothing: the way in says it at its next dial.

use serde::{Deserialize, Serialize};

/// The longest words a maker's program may give for what it did, in
/// characters, once the blanks at their ends are gone.
pub const BY_LONGEST: usize = 200;

/// What a maker's program did to a machine it made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MadeWord {
    /// Stopped it: it keeps its disks and runs nothing.
    Stopped,
    /// Started it again.
    Started,
    /// Released it: the machine is gone for good.
    Released,
}

impl MadeWord {
    /// The word as the request and the command say it.
    #[must_use]
    pub fn said(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Started => "started",
            Self::Released => "released",
        }
    }
}

/// What [`super::Request::MadeSaid`] asks a node to keep: the place
/// of the make as the node's book names it, what was done to the
/// machine there, and the maker's own words for who or what did it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeSaid {
    /// The place the maker's program gave the make.
    pub place: String,
    /// What it did.
    pub said: MadeWord,
    /// Who or what did it, in the maker's words: one line of at most
    /// [`BY_LONGEST`] characters.
    pub by: String,
}

/// What [`super::Response::MadeSaid`] answers: whether the node kept
/// the word, and one line a person reads of what it did with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeKept {
    /// Whether the word was kept. Where it wasn't, nothing is lost
    /// and the maker did nothing wrong, as `words` says.
    pub kept: bool,
    /// What the node did with the word, and why.
    pub words: String,
}
