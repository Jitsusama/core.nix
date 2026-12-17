//! What stands of one making of the cells and the networks as the
//! next is asked for. All of it, where the next is made of the same.
//! All of it said heard again, where only the times its sessions and
//! teams were heard moved. And all of it but the cells of the
//! sessions that said anew a word only their own cell reads: a
//! session says its step, its footer and what it has used many times
//! a minute, and no network and no other cell reads them, so no
//! model of every cell and network is made for one. Such a cell is
//! made alone and those words of it set in the record kept.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::written::Written;
use super::{MadeFrom, MadeOf, MadeOnce, cell, network, same_but_heard};
use crate::{daemon, networks};

/// The cells and the networks one making wrote, each beside its
/// record, for the making after ([`super::written`]).
pub(super) type Kept = (Written<networks::Cell>, Written<networks::Network>);

impl MadeOnce {
    /// What `made`, a model made of `of`, gives of the cells and of
    /// the networks, each kind where `asked` says it was asked for:
    /// its records, each written only where the making before,
    /// `last`, kept none the same ([`super::written`]). The cells
    /// first, then the networks of what `made` still holds.
    pub(super) fn of(
        mut made: network::Made,
        of: MadeOf,
        [cells, networks]: [bool; 2],
        last: Option<&Self>,
    ) -> Self {
        let none = Kept::default();
        let last = last.map_or(&none, |last| &last.written);
        let cells = cells.then(|| cell::records_of(&mut made, &last.0));
        let heard_by = if networks {
            network::heard_by(&made)
        } else {
            Vec::new()
        };
        let networks = networks.then(|| network::records_of(&mut made, &last.1));
        let (cells, of_cells) = cells.map_or_else(Default::default, |(made, of)| (Some(made), of));
        let (networks, of_networks) =
            networks.map_or_else(Default::default, |(made, of)| (Some(made), of));
        Self {
            cells,
            heard_by,
            networks,
            holding: made.holding,
            of,
            written: (of_cells, of_networks),
        }
    }

    /// Its records of the cells (`cells`), or of the networks, where
    /// they say what a making of `of` would on the node of
    /// `machine`: as they are where `of` is all this was made of;
    /// each said heard when `of` says it was where `of` makes the
    /// same model, so a presence written again that says the same to
    /// the networks makes no model; and the cells of the sessions
    /// that said a word of their own anew said again, where that is
    /// all that moved ([`MadeFrom::says_own_anew`]). None where one
    /// must be made, or that kind never was here. A reading found
    /// the same is kept as the very one where a telling shares it
    /// (`shared`), so the next kind built of it compares none of it;
    /// a get's or a list's is its own, which no build brings again,
    /// so the one kept stays, but where the records were said again
    /// by it: they say then what that reading does, so it is the one
    /// kept, and the next build compares its own with it once.
    pub(super) fn still(
        &mut self,
        cells: bool,
        of: &MadeOf,
        shared: bool,
        machine: &str,
    ) -> Option<BTreeMap<String, daemon::Record>> {
        let asked = if cells { &self.cells } else { &self.networks };
        if asked.is_none() || !self.of.but_from(of) {
            return None;
        }
        // The very reading says the same, with none of it compared.
        if !Arc::ptr_eq(&self.of.from, &of.from) {
            let same = *self.of.from == *of.from;
            if !same {
                let anew = self.of.from.says_own_anew(&of.from)?;
                if !self.says_their_own(&anew, of, machine) {
                    return None;
                }
                self.heard_again(of);
            }
            if shared || !same {
                self.of.from = Arc::clone(&of.from);
            }
        }
        if cells {
            self.cells.clone()
        } else {
            self.networks.clone()
        }
    }

    /// Sets in the cells' records it holds the words only its own
    /// cell reads of each session of `of` among `anew`
    /// ([`cell::said_again`]). False where one can't be said so, and
    /// a model must be made.
    fn says_their_own(&mut self, anew: &[usize], of: &MadeOf, machine: &str) -> bool {
        let Some(cells) = &mut self.cells else {
            return true;
        };
        let from = &of.from;
        (anew.iter())
            .all(|at| cell::said_again(cells, &from.sessions[*at], machine, from.standing[*at]))
    }

    /// Says each record it holds heard when `of` says its cell, or
    /// the latest of its network's, was.
    fn heard_again(&mut self, of: &MadeOf) {
        let [machines, receptors, _] = &of.records;
        let heard = network::heard_of(&of.from.teams, machines, receptors, &of.from.sessions);
        if let Some(cells) = &mut self.cells {
            cell::heard_again(cells, &heard);
        }
        if let Some(networks) = &mut self.networks {
            network::heard_again(networks, &self.heard_by, &heard);
        }
    }
}

impl MadeFrom {
    /// The sessions of `other`, by where each stands in it, that say
    /// anew a word only their own cell reads
    /// ([`network::reads_the_same_but_own`]), where the model made
    /// of `other` is else the one made of this: the networks read
    /// the same of every other session ([`network::reads_the_same`]),
    /// each stands as it did, and the teams say the same but for
    /// when each was heard. When a session or a team was heard is
    /// read by no model: it is only the time each record says
    /// ([`network::heard_of`]). None of them, where the two make the
    /// same model. None at all where they don't, or where one that
    /// says such a word goes by an address another does, whose one
    /// record is then made of both.
    fn says_own_anew(&self, other: &Self) -> Option<Vec<usize>> {
        let teams =
            || Arc::ptr_eq(&self.teams, &other.teams) || same_but_heard(&self.teams, &other.teams);
        // One entry a session, so one come or gone stands otherwise.
        if self.standing != other.standing || !teams() {
            return None;
        }
        let mut anew = Vec::new();
        for (at, (one, now)) in self.sessions.iter().zip(&other.sessions).enumerate() {
            // The very session held says the same, with none of it read.
            if Arc::ptr_eq(one, now) || network::reads_the_same(one, now) {
                continue;
            }
            if !network::reads_the_same_but_own(one, now) {
                return None;
            }
            anew.push(at);
        }
        let alone = |at: &usize| {
            let address = &other.sessions[*at].address;
            let goes_by = |session: &&Arc<crate::record::Session>| session.address == *address;
            other.sessions.iter().filter(goes_by).count() == 1
        };
        anew.iter().all(alone).then_some(anew)
    }
}
