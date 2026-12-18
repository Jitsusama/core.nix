//! A rename as it is asked on a machine: what it is judged by, in
//! their order, and what it answers.
//!
//! A rename is asked where no machine made this one, since every
//! other machine takes the rename from the one that made it or
//! from a machine beside that one. It is refused, with nothing
//! moved, where the hypha is not this machine's to rename as it
//! stands: nothing is kept of it here, something is kept under the
//! id it would be given, it has ended here, or its record still
//! waits for another machine's copy. Then the node is asked which
//! machines and sessions there are, and the rename is refused
//! where a machine that shares the hypha reads no id under the
//! newer word, where a session lives on the hypha, whose folders
//! the rename would take from under it, and where this account's
//! configuration names the hypha by its older id alone
//! ([`super::named`]).
//!
//! A rename asked again of a hypha whose moves were cut short
//! finishes them, judged by nothing more: until they are made
//! neither id is shared. One asked of a hypha renamed already
//! answers that it is.

use std::collections::BTreeSet;

use crate::facts::Machine;
use crate::record::Session;
use crate::share::exchange::Places;

/// A rename asked on this machine.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// Where this machine keeps its hyphae.
    pub places: &'a Places,
    /// This machine's name.
    pub machine: &'a str,
    /// The id the hypha has.
    pub was: &'a str,
    /// The hyphae this account's configuration names by their ids,
    /// as its built configuration lists them; none where it lists
    /// none.
    pub named: Option<&'a str>,
}

/// What the node says that a rename is judged by.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Node {
    /// The machines a link reaches whose nodes read no id under the
    /// newer word.
    pub older: BTreeSet<String>,
    /// The machines a link reaches, whatever their nodes read.
    pub reached: BTreeSet<String>,
    /// Each session that lives on the hypha, as the mesh names it,
    /// with the machine it lives on.
    pub lives: Vec<(String, String)>,
}

impl Node {
    /// What `machines` and `sessions`, as a node answered them, say
    /// that a rename of the hypha `was` is judged by.
    #[must_use]
    pub fn heard(machines: &[Machine], sessions: &[Session], was: &str) -> Self {
        todo!(
            "what {} machines and {} sessions say of {was}",
            machines.len(),
            sessions.len()
        )
    }
}

/// A hypha renamed on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renamed {
    /// The id it is given.
    pub quest: String,
    /// The id it had.
    pub was: String,
    /// How many times its record's files said the id it had.
    pub mentions: usize,
    /// How many of its files said it.
    pub files: usize,
    /// What is said of it to whoever asked.
    pub said: String,
}

/// Renames the hypha `asked` names on this machine, asking `node`
/// which machines and sessions there are only once everything this
/// machine can judge by itself lets the rename go on, as this file's
/// note says.
///
/// # Errors
///
/// With the line that refuses the rename, where it is refused, and
/// with what failed, where something this machine keeps couldn't be
/// read or the moves were cut short: asking again then finishes
/// them.
pub fn rename(
    asked: &Asked<'_>,
    node: impl FnOnce() -> Result<Node, String>,
) -> Result<Renamed, String> {
    todo!("{} renamed on {}: {:?}", asked.was, asked.machine, node())
}
