//! What stands of one making of the cells and the networks as the
//! next is asked for. All of it, where the next is made of the same.
//! All of it said heard again, where only the times its sessions and
//! teams were heard moved. And all of it but the cells of the
//! sessions that said anew a word only their own cell reads: a
//! session says its step, its footer and what it has used many times
//! a minute, and no network and no other cell reads them, so no
//! model of every cell and network is made for one. Such a cell is
//! made alone and those words of it set in the record kept. So is
//! a machine's, whose measure comes once a minute and says much no
//! cell reads: of all it says, the networks read what its cell
//! says, and how busy it is only its own cell does.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::machines_read::Machines;
use super::written::Written;
use super::{MadeFrom, MadeOf, MadeOnce, cell, network, same_but_heard};
use crate::networks::RecordOf;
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
    /// all that moved ([`MadeFrom::says_own_anew`]), as are those
    /// of the machines that say how busy they are anew
    /// ([`MadeOf::busy_anew`]). None where one must be made, or
    /// that kind never was here. A reading found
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
        if asked.is_none() || !self.of.woven_as(of) {
            return None;
        }
        let measured = self.of.records == of.records;
        let busy = if measured {
            Vec::new()
        } else {
            self.of.busy_anew(of)?
        };
        // The very reading says the same, with none of it compared.
        let very = Arc::ptr_eq(&self.of.from, &of.from);
        let same = very || *self.of.from == *of.from;
        if !same {
            let anew = self.of.from.says_own_anew(&of.from)?;
            if !self.says_their_own(&anew, of, machine) {
                return None;
            }
        }
        if !self.says_busy(&busy) {
            return None;
        }
        if !(same && measured) {
            self.heard_again(of);
        }
        if !measured {
            self.of.records.clone_from(&of.records);
        }
        if !very && (shared || !same) {
            self.of.from = Arc::clone(&of.from);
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

    /// Sets in the cells' records it holds how busy each machine of
    /// `busy` says it is ([`cell::busy_said`]). False where one
    /// can't be said so, and a model must be made.
    fn says_busy(&mut self, busy: &[networks::Cell]) -> bool {
        let Some(cells) = &mut self.cells else {
            return true;
        };
        busy.iter().all(|machine| cell::busy_said(cells, machine))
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

impl MadeOf {
    /// Whether `other` was made with the weaving and the networks
    /// formed this was.
    fn woven_as(&self, other: &Self) -> bool {
        // The very weaving is the same networks, with none of them read.
        let woven =
            Arc::ptr_eq(&self.weave, &other.weave) || self.weave.networks == other.weave.networks;
        woven && self.formed == other.formed
    }

    /// The cells of the machines of `other` that say how busy they
    /// are otherwise than this one's do, where the model made of
    /// `other`'s machines', receptors' and builders' records is
    /// else the one made of this one's: each kind holds the records
    /// it did, and each record makes the cell it did
    /// ([`RecordOf::cell`]), a machine's but for how busy it is,
    /// which no network and no other cell reads. When each was
    /// heard is only the time its record says
    /// ([`network::heard_of`]). None at all where they make another
    /// model.
    fn busy_anew(&self, other: &Self) -> Option<Vec<networks::Cell>> {
        let [machines, receptors, builders] = &self.records;
        let [machines_now, receptors_now, builders_now] = &other.records;
        let same = |kind, then, now| {
            cells_anew(kind, then, now).is_some_and(|anew| anew.iter().all(|[one, now]| one == now))
        };
        if !same(RecordOf::Receptor, receptors, receptors_now)
            || !same(RecordOf::Builder, builders, builders_now)
        {
            return None;
        }
        let mut busy = Vec::new();
        for [one, now] in cells_anew(RecordOf::Machine, machines, machines_now)? {
            let (mut one, now) = (one?, now?);
            if one == now {
                continue;
            }
            one.busy = now.busy;
            if one != now {
                return None;
            }
            busy.push(now);
        }
        Some(busy)
    }
}

/// The cell each record of `kind` among `now` makes, after the one
/// `then`'s record by the same key made, for each record the two say
/// otherwise. None where the two hold records by other keys.
fn cells_anew(
    kind: RecordOf,
    then: &Machines,
    now: &Machines,
) -> Option<Vec<[Option<networks::Cell>; 2]>> {
    if Arc::ptr_eq(then, now) {
        return Some(Vec::new());
    }
    if then.len() != now.len() {
        return None;
    }
    let mut anew = Vec::new();
    for (one, other) in then.iter().zip(now.iter()) {
        if one.0 != other.0 {
            return None;
        }
        if one.1 != other.1 {
            anew.push([kind.cell(one.1), kind.cell(other.1)]);
        }
    }
    Some(anew)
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
