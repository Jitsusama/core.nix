//! What the walk that says which quests an end reaches reads of this
//! machine's quests, each the same whichever machine is asked of.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io;

use crate::node::document::home_asked;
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

/// The quest a README names above its own, or why the README
/// couldn't be read: the error's kind and its words, as an error is
/// no copy of itself.
type Named = Result<Option<String>, (io::ErrorKind, String)>;

/// The quests above one, nearest first, and, where the walk up
/// ended at a README that couldn't be read, which and why.
type Walked = (Vec<String>, Option<String>);

/// What the walk reads of this machine's quests to judge by, each
/// the same whichever machine is asked of: a quest's ledger, the
/// quests its README and those above it name, and whether it keeps
/// its documents home. Each is read once and kept for as long as
/// this is: one ask's answer, or one round's judging
/// ([`super::judged`]), which asks of every machine this one made
/// for every quest and read each README and ledger over for each.
/// The walk up from a quest is kept whole too, so the next machine
/// asked of walks none of it again. Whether a quest keeps its
/// documents home is asked of what its README said when it was last
/// read, where the file stands as it stood: a round opens for it
/// only a README written since ([`home_asked`]). Whether a machine was given a
/// quest, a quest was begun by a
/// worker or its share was stopped is never read through here: each
/// is asked through the walk's marks ([`super::marks::Marks`]), which
/// an end's own ask reads as it weighs each, so no answer to an ask
/// is made from a mark kept.
#[derive(Default)]
pub(super) struct Reads {
    /// What each quest's ledger says, or why it couldn't be read.
    ledgers: RefCell<HashMap<String, Result<Stood, String>>>,
    /// The quest each one's README names above it, or why it couldn't
    /// be read.
    named: RefCell<HashMap<String, Named>>,
    /// Whether each keeps its documents home.
    kept_home: RefCell<HashMap<String, bool>>,
    /// The walk up from each quest asked of.
    above: RefCell<HashMap<String, Walked>>,
}

impl Reads {
    /// What the ledger of the quest `id` says, or why it can't be
    /// read, as the log says it.
    pub(super) fn ledger(&self, ledgers: &Ledgers, id: &str) -> Result<Stood, String> {
        if let Some(read) = self.ledgers.borrow().get(id) {
            return read.clone();
        }
        #[cfg(test)]
        super::counted::read(format!("ledger {id}"));
        let read = match ledgers.look(id) {
            Ok(ledger) => Ok(Stood {
                above: ledger.above,
                wrote_readme: wrote_readme(&ledger),
            }),
            Err(error) => Err(format!("{id}'s ledger can't be read: {error}")),
        };
        self.ledgers
            .borrow_mut()
            .insert(id.to_owned(), read.clone());
        read
    }

    /// The quests above `id` ([`Places::above_read`]), and, where the
    /// walk ended at a README that couldn't be read, which and why,
    /// as the log says it.
    pub(super) fn above(&self, places: &Places, id: &str) -> Walked {
        if let Some(walked) = self.above.borrow().get(id) {
            return walked.clone();
        }
        let (above, ended) = places.above_named(id, |at| self.named_above(places, at));
        let ended = ended.map(|(top, error)| format!("{top}'s README can't be read: {error}"));
        let walked = (above, ended);
        self.above
            .borrow_mut()
            .insert(id.to_owned(), walked.clone());
        walked
    }

    /// The quest the README of the quest `id` names above it
    /// ([`Places::named_above`]).
    fn named_above(&self, places: &Places, id: &str) -> io::Result<Option<String>> {
        let again = |(kind, why): (io::ErrorKind, String)| io::Error::new(kind, why);
        if let Some(read) = self.named.borrow().get(id) {
            return read.clone().map_err(again);
        }
        #[cfg(test)]
        super::counted::read(format!("readme {id}"));
        let read = places.named_above(id);
        let read = read.map_err(|error| (error.kind(), error.to_string()));
        self.named.borrow_mut().insert(id.to_owned(), read.clone());
        read.map_err(again)
    }

    /// Whether the quest `id` keeps its documents home
    /// ([`home_asked`]): its README is read for it only where it was
    /// written since it was last read, by this walk or any other.
    pub(super) fn kept_home(&self, places: &Places, id: &str) -> bool {
        if let Some(read) = self.kept_home.borrow().get(id) {
            return *read;
        }
        let asked = home_asked(&places.quests, id);
        #[cfg(test)]
        if asked.read() {
            super::counted::read(format!("home {id}"));
        }
        let read = asked.home();
        self.kept_home.borrow_mut().insert(id.to_owned(), read);
        read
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
