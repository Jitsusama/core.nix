//! A program started held, as a node answers the start that began it.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A program started held. What builds one names its machine, its held
/// id and the words that join it, which every node says
/// ([`Started::held_on`]), and what else it knows; each field it
/// doesn't name is left as a node from before that field leaves it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    /// The machine it runs on.
    pub machine: String,
    /// Its held id there.
    pub held: String,
    /// The folder it began in there, which is its home when the one
    /// asked for isn't a folder there; or, of a sprout asked for no
    /// repository where the machine's launcher makes its own folder,
    /// that folder, answered before the launcher has made it.
    #[serde(default)]
    pub folder: PathBuf,
    /// The words that join it, run from a terminal on this machine.
    pub attach: Vec<String>,
    /// The address a session of it was present as when the node that
    /// answers proved one present, as a sprout's answer does; left
    /// out where none was proved, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Whether a launcher this machine declares began it as another
    /// account: `folder` is then the folder that launcher was asked to
    /// begin it in, or, where `tree` is said, the checkout that tree
    /// was cut from, and where it began the node cannot read. Left out
    /// where the node began the program itself, as a node from before
    /// it leaves it whichever began it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub launched: bool,
    /// The tree its launcher's cut made for it, by `name` and `zone`:
    /// it begins in that tree and not in `folder`. Left out where none
    /// was cut, as a node from before it leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<CutTree>,
}

/// The tree a launcher's cut made for a start, as the hold's lines
/// keep one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutTree {
    /// The name it was cut by.
    pub name: String,
    /// The zone checked out in it, a path within its checkout.
    pub zone: PathBuf,
}

impl Started {
    /// A program started held on `machine` as `held`, joined by the
    /// words `attach`: the three every node says, and each other field
    /// as a node from before it leaves it out.
    #[must_use]
    pub fn held_on(machine: String, held: String, attach: Vec<String>) -> Self {
        Self {
            machine,
            held,
            folder: PathBuf::new(),
            attach,
            address: None,
            launched: false,
            tree: None,
        }
    }
}
