//! A named act as it is asked at the socket, and the act a run is
//! between nodes: kept out of `../wire.rs` for that file's length.

use serde::{Deserialize, Serialize};

use super::Run;
use crate::placement::{Need, Work};

/// A named act asked of a machine: one of the fixed commands its own
/// configuration declares, which only root writes, run there by the
/// name alone, or with the one word its machine says it takes
/// ([`crate::acts::takes`]) and the input it says it is fed
/// ([`crate::acts::input`]). Nothing else is said: any other field is
/// refused, so no word of the asker's reaches what runs but that one,
/// held to the shape its row names, and nothing of theirs but that
/// input, held to the bytes it names. An act is never placed: it
/// runs on the machine named or nowhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Act {
    /// The act's name, as the machine declares it
    /// ([`crate::acts::named`]).
    pub name: String,
    /// The machine that runs it, by its name.
    pub on: String,
    /// The one word it is asked with, where its machine says it takes
    /// one; left out where none is said. The machine that declares
    /// the act judges it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    /// How many bytes of its asker's input follow the ask, as a fed
    /// run's do ([`crate::run::fed`]), where its machine says it is
    /// fed; left out where none follow. The machine that declares
    /// the act judges the count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fed: Option<u64>,
    /// Whether the node asked keeps the ask: writes it down, answers
    /// at once with a name, and asks the act's machine until its
    /// program has run to an end there ([`crate::acts::kept`]). Left
    /// out where it isn't, so a node from before the word is sent
    /// none it can't read; no link carries it, since each asking of
    /// a kept act is the act itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept: bool,
}

impl Act {
    /// The run this act is between nodes ([`Run::act`]): one needing
    /// the machine it names and nothing else, naming no command, no
    /// folder and nobody, since the node asked judges who asks, and
    /// saying its word where it was asked with one. Asked with
    /// input, it is a fed run that names no command to feed
    /// ([`Run::fed`]), so it crosses a link by a fed run's road and
    /// no node from before is sent a name it can't read. That it
    /// was asked kept is no word of the run.
    #[must_use]
    pub fn run(self) -> Run {
        let work = Work {
            needs: vec![Need::Machine(self.on)],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        };
        Run {
            act: Some(Box::new(Acting {
                name: self.name,
                asker: None,
                with: self.with,
            })),
            fed: self.fed.map(|bytes| {
                let command = Vec::new();
                Box::new(crate::run::fed::Fed { command, bytes })
            }),
            ..crate::run::asked(work, None, Vec::new())
        }
    }
}

/// The act a run is ([`Run::act`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acting {
    /// The act's name, as the machine that runs it declares it.
    pub name: String,
    /// The address of the cell that asks it, as the node it was asked
    /// of proved the session asking; none where the person asks. For
    /// the record of runs on each machine it crosses, and for whoever
    /// asks the same act while this one runs. Only a node says it:
    /// one asking at a socket has it cleared, and set from the session
    /// that node proves. It changes nothing that runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
    /// The one word it was asked with ([`Act::with`]), as it was said:
    /// it crosses untouched, and the machine that declares the act
    /// judges it. Left out where none was said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
}
