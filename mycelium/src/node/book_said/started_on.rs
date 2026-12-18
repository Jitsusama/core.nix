//! The holds on other machines that a node's book of starts names a
//! cell as beginning, as the node says them to the end of a link.
//!
//! A machine a lane lands on says who asked for it, and a machine
//! that hears that word of a cell shown elsewhere keeps it only where
//! the cell's own machine bears it out. That machine's book counted
//! the start, so its node says which holds on other machines each
//! address began, and the end of each of its links says them beside
//! the presence of the session that goes by the address.

use std::collections::{BTreeMap, BTreeSet};

use crate::node::{Shared, claims};
use crate::record::State;
use crate::store::Store;
use crate::wire::{Reply, Response, StartedOn};

impl<S: Store> Shared<S> {
    /// The holds on other machines this node's book names each of
    /// `asked`, an address, as beginning
    /// ([`crate::wire::Request::StartedOn`]), by the address as it was
    /// asked, newest first and [`StartedOn::MOST`] at most
    /// ([`crate::node::starts::Starts::begun`]). A hold is said only
    /// while one session this node lists, and no more than one,
    /// names it and has not ended: the book can't say which of two
    /// claimants it began, and a hold nothing stands in is no
    /// lane's. An address is matched in whatever case, and one the
    /// book names no such hold for is left out.
    ///
    /// # Errors
    ///
    /// When more addresses are asked of than one ask names
    /// ([`StartedOn::ASKED_MOST`]), or one asked of is no address
    /// ([`StartedOn::asks_of`]): the ask is refused whole, in words
    /// that end by the ask that works.
    pub(in crate::node) fn started_on(&self, asked: Vec<String>) -> Reply {
        if asked.len() > StartedOn::ASKED_MOST {
            return Err(format!(
                "{} addresses were asked of, and one ask names {most} at most: ask again \
                 naming {most} or fewer, and of the rest after, each as `{{\"StartedOn\": \
                 [\"ADDRESS\"]}}`",
                asked.len(),
                most = StartedOn::ASKED_MOST
            ));
        }
        if let Some(nth) = asked.iter().position(|one| !StartedOn::asks_of(one)) {
            return Err(format!(
                "what stands in place {} of the {} asked of is no address, which is 1 to 255 \
                 letters and digits, so none is answered: ask again with an address in each \
                 place, as `{{\"StartedOn\": [\"ADDRESS\"]}}`",
                nth + 1,
                asked.len()
            ));
        }
        let sessions = self.lock().state.shared_sessions();
        let standing = (sessions.iter()).filter(|one| one.state != State::Ended);
        let (mut named, mut shared) = (BTreeSet::new(), BTreeSet::new());
        for hold in claims(standing.map(AsRef::as_ref)) {
            if hold.0 != self.machine && !named.insert(hold) {
                shared.insert(hold);
            }
        }
        let stands = |machine: &str, held: &str| {
            named.contains(&(machine, held)) && !shared.contains(&(machine, held))
        };
        let begun = self.starts.begun();
        let mut said = BTreeMap::new();
        for address in asked {
            let holds: Vec<StartedOn> = (begun.iter())
                .filter(|(cell, machine, held)| {
                    cell.eq_ignore_ascii_case(&address) && stands(machine, held)
                })
                .take(StartedOn::MOST)
                .map(|(_, machine, held)| StartedOn {
                    machine: machine.clone(),
                    held: held.clone(),
                })
                .collect();
            if !holds.is_empty() {
                said.insert(address, holds);
            }
        }
        Ok(Response::StartedOn(said))
    }
}
