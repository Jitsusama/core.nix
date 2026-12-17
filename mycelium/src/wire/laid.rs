//! A run that is laid, as it crosses the wire: the word that lays
//! one, the word that asks of one laid, and the one line each is
//! answered. Both words ride a [`super::Run`] that names no command
//! of its own, so a node or a link's end from before them reads past
//! either and is left a run that names no command, which every node
//! refuses before anything runs: none runs a laid run tied to its
//! asker, and none runs anything for an ask of one.

use serde::{Deserialize, Serialize};

/// The command of a run that is laid ([`crate::run::laid`]): held on
/// the machine it is placed on as a session is, so it outlives its
/// asker and that machine's node, and what it says is kept there in a
/// file. A word of it this build doesn't know would change what the
/// run is, so it is refused, never read past.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    /// The command and its arguments, as a run's own are where it
    /// isn't laid.
    pub command: Vec<String>,
    /// How many seconds it may run before its machine ends it; left
    /// out, as long as a laid run is given unsaid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life: Option<u64>,
    /// A word of its asker's own: a second run laid under the same
    /// word by the same asker on the same machine is answered the
    /// first's name, and nothing more is laid. Left out, each ask
    /// lays a run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
}

/// What is asked of a run laid before, by the name its laying was
/// answered: how it stands, and where asked, what it said, to wait
/// for its end, or to end it. A word of it this build doesn't know is
/// refused, never read past.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfLaid {
    /// The run's name, as its laying answered it: its machine, a
    /// colon and sixteen letters.
    pub name: String,
    /// How many seconds to wait for it to end before answering; left
    /// out, it is answered as it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<u64>,
    /// Whether what it said is answered in the one line's place.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub output: bool,
    /// Whether it is ended first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub end: bool,
}

/// The one line a laid run's asker is answered as its machine holds
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaidAs {
    /// The run's name, which any node of the realm is asked of it by.
    pub laid: String,
    /// The machine that holds it.
    pub machine: String,
    /// The second, by that machine's own clock, its holder said it
    /// holds.
    #[serde(skip)]
    pub began_at: i64,
}

/// The one line that says how a laid run stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaidStands {
    /// The run's name.
    pub name: String,
    /// The machine that holds it.
    pub machine: String,
    /// `runs` or `ended`.
    pub state: String,
    /// The second its holder said it holds, by its machine's clock.
    #[serde(skip)]
    pub began_at: i64,
    /// The second it ended, by the same clock; left out while it runs
    /// and where nothing kept its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<i64>,
    /// The code it ended with; left out while it runs, where a signal
    /// ended it and where nothing kept its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    /// The signal that ended it, where one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// What ended it: `its own`, `its life`, `asked` or `not known`;
    /// left out while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    /// How many bytes it has said, kept or not.
    pub said: u64,
    /// How many of those bytes, its first, are kept no longer; left
    /// out where all are kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut_bytes: Option<u64>,
}
