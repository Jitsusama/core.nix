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

    /// The call that says this word of the make at `place`, as a
    /// shell reads it: the place between single quotes where it is
    /// more than one plain word, or opens with an equals sign, which
    /// one shell reads as a command's path. One that opens with a
    /// dash is written after `--`, with `--by WORDS` before it,
    /// since written bare one that is a flag of the command's own,
    /// a cluster of its short letters or `--` is read as that flag.
    #[must_use]
    pub fn call(self, place: &str) -> String {
        let word = self.said();
        let plain = |each: char| each.is_alphanumeric() || "-_./:@=+,%".contains(each);
        let bare = !place.is_empty() && !place.starts_with('=') && place.chars().all(plain);
        let quoted = if bare {
            place.to_owned()
        } else {
            format!("'{}'", place.replace('\'', "'\\''"))
        };
        if place.starts_with('-') {
            format!("`mycelium made --by WORDS -- {quoted} {word}`")
        } else {
            format!("`mycelium made {quoted} {word} --by WORDS`")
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
    /// Who or what did it, in the maker's words. The wire reads
    /// any: a node refuses them empty, past [`BY_LONGEST`]
    /// characters, or holding what a log line writes as an escape.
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
