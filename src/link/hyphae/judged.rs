//! One look's judging of which machines reach which quests, for the
//! share to say to the machines this one made. It asks the walk an
//! end's own ask is answered by ([`super::reaches`]), reading this
//! machine's quests once for all it judges ([`Reads`]) and, here
//! alone, its marks once too ([`Once`]). What a look judges stands
//! with the share for the looks that follow, so a mark read once
//! inside one look ages its verdicts by that look and no more. On
//! 7 December 2026 a node holding 75 machines' marks asked the disk
//! afresh, for each pair a look judged, whether the machine was
//! given the quest, and whether each quest up the chain was stopped
//! or begun. The reader that keeps a mark is this file's own, so an
//! end's own ask can't be handed it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::io;

use super::marks::Marks;
use super::reaches_reading;
use super::reads::Reads;
use crate::share::exchange::Places;
use crate::share::ledger::Ledgers;

/// Why a worker's mark couldn't be looked at: the error's kind and
/// its words, as an error is no copy of itself.
type Unlooked = (io::ErrorKind, String);

/// This machine's marks as one look's judging asks for them: each
/// asked of the disk once and kept for as long as this is, which is
/// the one call that judges a look's pairs. A machine's marks are
/// listed once, and a quest they don't name is asked of the disk no
/// more; one they name is still asked whether it stands, once.
#[derive(Default)]
struct Once {
    /// The quests each machine's marks name, or none where the marks
    /// can't be listed, which are then asked one by one.
    named: RefCell<HashMap<String, Option<BTreeSet<String>>>>,
    /// Whether each machine was given each quest asked of it that its
    /// marks name, or that no listing could say of.
    given: RefCell<HashMap<(String, String), bool>>,
    /// Whether a person stopped sharing each quest here.
    unshared: RefCell<HashMap<String, bool>>,
    /// Whether a worker began each quest, or why its mark couldn't be
    /// looked at.
    begun: RefCell<HashMap<String, Result<bool, Unlooked>>>,
}

impl Marks for Once {
    fn given(&self, places: &Places, machine: &str, id: &str) -> bool {
        if !self.named.borrow().contains_key(machine) {
            #[cfg(test)]
            super::counted::mark(format!("marks of {machine}"));
            let names = places.given_named(machine).ok();
            self.named.borrow_mut().insert(machine.to_owned(), names);
        }
        let unnamed = |names: &Option<BTreeSet<String>>| {
            names.as_ref().is_some_and(|names| !names.contains(id))
        };
        if self.named.borrow().get(machine).is_some_and(unnamed) {
            return false;
        }
        let pair = (machine.to_owned(), id.to_owned());
        if let Some(given) = self.given.borrow().get(&pair) {
            return *given;
        }
        #[cfg(test)]
        super::counted::mark(format!("given {machine} {id}"));
        let given = places.given(machine, id);
        self.given.borrow_mut().insert(pair, given);
        given
    }

    fn unshared(&self, ledgers: &Ledgers, id: &str) -> bool {
        if let Some(stopped) = self.unshared.borrow().get(id) {
            return *stopped;
        }
        #[cfg(test)]
        super::counted::mark(format!("unshared {id}"));
        let stopped = ledgers.unshared(id);
        self.unshared.borrow_mut().insert(id.to_owned(), stopped);
        stopped
    }

    fn begun(&self, places: &Places, id: &str) -> io::Result<bool> {
        let again = |(kind, why): Unlooked| io::Error::new(kind, why);
        if let Some(begun) = self.begun.borrow().get(id) {
            return begun.clone().map_err(again);
        }
        #[cfg(test)]
        super::counted::mark(format!("begun {id}"));
        let begun = places.begun_read(id);
        let begun = begun.map_err(|error| (error.kind(), error.to_string()));
        self.begun.borrow_mut().insert(id.to_owned(), begun.clone());
        begun.map_err(again)
    }
}

/// Whether each of `asked`, a machine and a quest, reaches by this
/// machine's marks ([`super::reaches`]), in the order asked, for the
/// share to say to the machines this one made
/// ([`crate::share::exchange::Exchange::judged_by`]). What can't be
/// read reaches nothing, and nothing is logged of it here: the ask
/// that meets the same fault says so. One look's are asked as one,
/// and read this machine's quests through one [`Reads`] and its
/// marks through one [`Once`], both let go as the last is answered.
pub(in crate::link) fn reaches_by_marks(places: &Places, asked: &[&(String, String)]) -> Vec<bool> {
    let (reads, marks) = (Reads::default(), Once::default());
    let reaches = |(machine, quest): &&(String, String)| {
        reaches_reading(places, machine, quest, &reads, &marks).is_ok()
    };
    asked.iter().map(reaches).collect()
}
