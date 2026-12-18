//! A unit its source says stays on this machine
//! ([`Sources::stays`](crate::sense::Sources::stays)), as a worker
//! machine this one made asks of it and is told of it.
//!
//! Such a unit is of the person on the machine they sit at, as that
//! they typed a line to a session there. A realm's cells are to
//! hold the same wherever they run, so a worker's cell may sense
//! it; but this machine keeps sessions that are none of the realm's
//! work, a person's own among them, and when they typed to one of
//! those is no worker's to hear. A worker's own table can't hold
//! that back, being its sessions' to change.
//!
//! So it is judged here, and in one place: at each line. The unit
//! is open to a worker as any unit is, by the fence the worker says
//! its cell runs in ([`opens_to_machine`]), so a worker may ask of
//! the word whole and is kept as asking, which has this node's
//! reader read for it. A line of it is then told only where the
//! judge of what leaves this machine answers for every session the
//! unit names ([`Shared::staying_judged`]), and is otherwise left
//! out of what the worker is told, the count it asks after passing
//! it. Shutting the unit instead would judge it once: a worker is
//! told a shut unit is shut and its cell's sense is refused, so a
//! session shown to be the realm's work an hour on would be told of
//! never.
//!
//! A line that is told goes with no sum of what it is of
//! ([`unsummed`]): a worker is told that the person typed, when, to
//! which hypha and how long the line was, and a sum of the line is
//! a fifth thing, one a guess can be tried against by whoever
//! carried off what it was keyed with.
//!
//! The judge reads the node's record and its store, so it is asked
//! before the tray is locked and of every session at once, where an
//! ask reaches what stays and is open ([`Tray::asks_what_stays`]), and
//! what it answered lives the one telling: a session's hypha may
//! say another realm by the next.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{Shared, Tray};
use crate::declared::Kind;
use crate::sense::{Open, Unit, kept};
use crate::store::Store;
use crate::wire::Reply;

/// What a worker machine's ask is judged by: the fence each unit's
/// cell runs in there, by the unit as written, and whether a line
/// of a unit that stays here may be told.
pub(super) type Judging<'a> = (&'a BTreeMap<String, Kind>, &'a dyn Fn(&Unit) -> bool);

/// Whether `open` tells a worker machine of `unit`, for the fence
/// `fences` says its cell runs in there, by the unit written as a
/// unit writes itself: where the table names it, for a cell in an
/// agent's fence or none, whose reach the worker's own table judged;
/// and where it opens it to the strictest, for a strict cell or one
/// with no fence said. One its source says stays here is opened no
/// otherwise: what holds it back is judged at each line ([`leaves`]).
/// One of a source the node lists of itself is told whatever the
/// fence: no list names it, and the strictest fence opens it, so a
/// looser cell held to the lists alone would be told less than a
/// strict one.
pub(super) fn opens_to_machine(open: &Open, fences: &BTreeMap<String, Kind>, unit: &Unit) -> bool {
    match fences.get(&unit.to_string()) {
        Some(Kind::None | Kind::Fence) => kept::reads(unit.source()) || open.names(unit),
        Some(Kind::Strict) | None => open.opens(unit, Kind::Strict),
    }
}

/// Whether a line of `unit` is told a worker machine: always, but
/// of one `open` says stays here, which is told where `judged`
/// answers for it.
pub(super) fn leaves(open: &Open, unit: &Unit, judged: &dyn Fn(&Unit) -> bool) -> bool {
    !open.sources().stays(unit) || judged(unit)
}

/// `line`, one of `unit` as a worker machine is told it, less each
/// field its source says holds a sum where `open` says the unit
/// stays here ([`Sources::sums`](crate::sense::Sources::sums)); a
/// line of any other unit as it is. A cell of this machine is told
/// the sum still, the thing it is of being here for it to read.
pub(super) fn unsummed(open: &Open, unit: &Unit, mut line: Value) -> Value {
    let sources = open.sources();
    if sources.stays(unit)
        && let Some(fields) = line.get_mut("fields").and_then(Value::as_object_mut)
    {
        fields.retain(|field, _| !sources.sums(unit, field));
    }
    line
}

impl Tray {
    /// Whether one of `units`, as a worker machine asks of them at
    /// the fences `fences` says, is one the table says stays here
    /// and opens to that worker, so that a line beneath it is to be
    /// judged. None is where the table is yet to be read, when
    /// nothing is told.
    fn asks_what_stays(&self, units: &[String], fences: &BTreeMap<String, Kind>) -> bool {
        let Some(table) = self.open() else {
            return false;
        };
        let mut units = units.iter().filter_map(|unit| Unit::parse(unit).ok());
        units.any(|unit| table.sources().stays(&unit) && opens_to_machine(&table, fences, &unit))
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// What `machine` asking of `units` of `source` after the count
    /// `after` is told ([`Tray::told_a_machine`]), a line of a unit
    /// that stays here told only where the judge of what leaves
    /// answers for it: asked before the tray is locked, where the
    /// ask reaches such a unit, and each answer a line was held to
    /// kept and said once the tray is let go
    /// ([`Shared::staying_said`]).
    pub(super) fn told_what_leaves(
        &self,
        (machine, source): (&str, &str),
        units: &[String],
        after: u64,
        fences: &BTreeMap<String, Kind>,
    ) -> Reply {
        let tray = &self.sensing.tray;
        let judged = self.staying_judged(tray.asks_what_stays(units, fences));
        let leaves = |unit: &Unit| judged.leaves(unit);
        let told = tray.told_a_machine((machine, source), units, after, (fences, &leaves));
        self.staying_said(machine, &judged);
        told
    }
}
