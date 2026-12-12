//! A named act as it is asked at the socket, and the act a run is
//! between nodes: kept out of `../wire.rs` for that file's length.

use serde::{Deserialize, Serialize};

use super::Run;
use crate::placement::{Need, Work};

/// A named act asked of a machine: one of the fixed commands its own
/// configuration declares, which only root writes, run there by the
/// name alone. Nothing else is said: any other field is refused, so no
/// word of the asker's reaches what runs. An act is never placed: it
/// runs on the machine named or nowhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Act {
    /// The act's name, as the machine declares it
    /// ([`crate::acts::named`]).
    pub name: String,
    /// The machine that runs it, by its name.
    pub on: String,
}

impl Act {
    /// The run this act is between nodes ([`Run::act`]): one needing
    /// the machine it names and nothing else, naming no command, no
    /// folder and nobody, since the node asked judges who asks.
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
            })),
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
}
