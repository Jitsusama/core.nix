//! What the walk that says which quests an end reaches reads of this
//! machine's quests, each the same whichever machine is asked of.

use std::io;

use crate::node::document::kept_home;
use crate::share::exchange::Places;
use crate::share::ledger::{Ledger, Ledgers};

/// What a ledger says of its quest that the walk weighs.
#[derive(Clone, Copy)]
pub(super) struct Stood {
    /// Whether it is kept for the quest's README alone, as the quest
    /// above another ([`Ledger::above`]).
    pub(super) above: bool,
    /// Whether a worker wrote the quest's README ([`wrote_readme`]).
    pub(super) wrote_readme: bool,
}

/// What the walk reads of this machine's quests to judge by, each
/// the same whichever machine is asked of: a quest's ledger, the
/// quests its README and those above it name, and whether it keeps
/// its documents home. Whether a machine was given a quest, a quest
/// was begun by a worker or its share was stopped is never read
/// through here: each is asked where it is weighed.
#[derive(Default)]
pub(super) struct Reads {}

impl Reads {
    /// What the ledger of the quest `id` says, or why it can't be
    /// read, as the log says it.
    pub(super) fn ledger(&self, ledgers: &Ledgers, id: &str) -> Result<Stood, String> {
        #[cfg(test)]
        super::counted::read(format!("ledger {id}"));
        match ledgers.look(id) {
            Ok(ledger) => Ok(Stood {
                above: ledger.above,
                wrote_readme: wrote_readme(&ledger),
            }),
            Err(error) => Err(format!("{id}'s ledger can't be read: {error}")),
        }
    }

    /// The quests above `id` ([`Places::above_read`]), and, where the
    /// walk ended at a README that couldn't be read, which and why,
    /// as the log says it.
    pub(super) fn above(&self, places: &Places, id: &str) -> (Vec<String>, Option<String>) {
        let (above, ended) = places.above_named(id, |at| self.named_above(places, at));
        let ended = ended.map(|(top, error)| format!("{top}'s README can't be read: {error}"));
        (above, ended)
    }

    /// The quest the README of the quest `id` names above it
    /// ([`Places::named_above`]).
    fn named_above(&self, places: &Places, id: &str) -> io::Result<Option<String>> {
        #[cfg(test)]
        super::counted::read(format!("readme {id}"));
        places.named_above(id)
    }

    /// Whether the quest `id` keeps its documents home ([`kept_home`]).
    pub(super) fn kept_home(&self, places: &Places, id: &str) -> bool {
        #[cfg(test)]
        super::counted::read(format!("home {id}"));
        kept_home(&places.quests, id)
    }
}

/// Whether `ledger` says a worker wrote its quest's README, which is
/// then that worker's word, the parent it names with it.
///
/// The share writes a README it takes from a worker and then keeps the
/// ledger that says so, both under the ledger's hold, so between the
/// two the README is walked as the person's: for a moment, or, where
/// the node stops or the ledger can't be kept just then, until that
/// worker next writes it. It gives an asker nothing its writer
/// couldn't hand it: a worker's write is taken only of a quest it is
/// given to write, so the README's quest is one its writer holds
/// whole at that moment and reaches with all under it, and the quest
/// the README names above it is answered to nobody by the name. It
/// closes when the store keeps its word of a worker's README before
/// the README lands.
fn wrote_readme(ledger: &Ledger) -> bool {
    (ledger.written.values()).any(|written| written.contains_key("README.md"))
}
