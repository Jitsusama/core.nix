//! A unit that lay unsensed: one the tray holds though nothing here
//! sensed it at some time since a receptor last said it.
//!
//! A receptor reads what is sensed and no more, so what the tray
//! holds of a unit nothing senses is as old as its last saying, and
//! its source may have moved since with no reader to see it. The
//! tray keeps it all the same, a day past that saying, for the
//! records that stand again by it ([`super::again`],
//! [`super::aside`]). Told it as it stood, a worker machine's cell
//! that came to want a change had, as its first word, the head
//! an earlier asker's reading held, an hour and a half old, which
//! the branch had left forty minutes before: a cell acting on it
//! would have judged a commit the branch held no longer.
//!
//! So a unit held is marked as something comes to sense it where
//! nothing sensed it until then ([`lay`]): a sense that comes to
//! stand, newly taken or taken up again, or a worker machine's ask
//! ([`Held::lay_asked`]). Every unit that rested is so marked as a
//! node starts ([`super::rest`]), since nothing read it while no
//! node ran. While the mark stands, what the unit holds is told to
//! no sense newly taken ([`Record::taken`]) and to no worker machine
//! ([`Held::told_beneath`]); a record told of it before stands as it
//! was told. The mark goes as a receptor next says the unit
//! ([`said_anew`]): each sense that holds it and was told nothing of
//! it is told then how it stands, with nothing marked as changed, as
//! a sense newly taken of a unit something sensed is told at once;
//! each told of it before is told what moved, where anything did;
//! and a worker machine is told it from that count on, moved or not.
//! That telling may wake a parked cell where the node's own word
//! makes it, as a move does: its cell was told nothing to go by as
//! it parked.
//!
//! A unit something else senses as the new sense comes is not
//! marked: its receptor reads it each round, so it is as that round
//! read it, which is all any cell that senses it is told. A unit
//! that holds a name is read only for a sense or an ask of that very
//! unit ([`wanted`]), so one a sense above it alone is of is marked,
//! and what is told as its mark goes is told only to a sense of that
//! very unit.

use std::collections::{BTreeMap, BTreeSet};

use super::found::wanted;
use super::machines::Machines;
use super::record::Record;
use super::{Held, Kept, asked::Asking};
use crate::sense::Unit;

impl Kept {
    /// The count a worker machine that read to the count `after` is
    /// told this unit by: the later of the count it last moved at
    /// and the one it was last said anew at, each no other unit's.
    /// None where neither is past `after`, or it lies unsensed and
    /// so is told to nothing.
    fn told_after(&self, after: u64) -> Option<u64> {
        let at = self.moved.max(self.said_anew);
        (!self.unsensed && at > after).then_some(at)
    }
}

/// Marks each of `units` at or beneath `above` that no sense of
/// `records` and no ask of `others` is of as lying unsensed, as
/// something comes to sense `above`: asked before that is held, so
/// what is found sensing a unit is what kept it read until now. One
/// that holds a name, as `named` says, is read only for a sense or
/// an ask of that very unit.
pub(super) fn lay(
    units: &mut BTreeMap<Unit, Kept>,
    records: &BTreeMap<(String, String), Record>,
    others: (&Machines, &Asking),
    above: &Unit,
    named: &dyn Fn(&Unit) -> bool,
) {
    let beneath = units.range_mut(above..);
    for (unit, kept) in beneath.take_while(|(unit, _)| above.holds(unit)) {
        // One marked already stays so, and costs no look.
        kept.unsensed = kept.unsensed || !wanted(records, others, unit, named(unit));
    }
}

/// Takes the mark off `kept`, what is held of `unit`, where it bears
/// one, as a receptor says it again holding what it held, and does
/// nothing where it bears none: each of `records` that senses
/// it and was told nothing of it is told how it stands `at` that
/// time ([`Record::stood`]), at a count of its own past `seq`, by a
/// saying that may wake its cell where it `rouses`. The unit is said
/// anew at the count the last of them took, or the next where none
/// did, so a worker machine that asks after an earlier one is told
/// it. Of a unit that holds a name, `whole`, only a record of that
/// very unit is told. The address of each cell so told.
pub(super) fn said_anew(
    records: &mut BTreeMap<(String, String), Record>,
    (unit, kept): (&Unit, &mut Kept),
    (at, seq): (&str, &mut u64),
    (rouses, whole): (bool, bool),
) -> BTreeSet<String> {
    let (untold, mut fed) = (*seq, BTreeSet::new());
    if !kept.unsensed {
        return fed;
    }
    for record in records.values_mut() {
        if whole && !record.names(unit) {
            continue;
        }
        if record.stood(unit, (&kept.fields, kept.ended), at, *seq + 1, rouses) {
            *seq += 1;
            fed.insert(record.cell.clone());
        }
    }
    *seq += u64::from(*seq == untold);
    (kept.unsensed, kept.said_anew) = (false, *seq);
    fed
}

impl Held {
    /// Marks each unit held at or beneath one of `units` that nothing
    /// sensed until now ([`lay`]), as a worker machine comes to ask
    /// of them and before its ask is kept, once what lapsed of the
    /// worker machines' asks is let go: an ask that lapsed keeps
    /// nothing read. The marks stand though the ask is then refused,
    /// since each says what was so before it. Which holds a name is
    /// as `named` says.
    pub(super) fn lay_asked(&mut self, units: &[Unit], named: &dyn Fn(&Unit) -> bool) {
        self.machines.let_go();
        let others = (&self.machines, &self.asking);
        for above in units {
            lay(&mut self.units, &self.records, others, above, named);
        }
    }

    /// What a worker machine that read to the count `after` is told
    /// of the units held at or beneath those it `asked` of: each
    /// that moved or was said anew past that count and doesn't lie
    /// unsensed ([`Kept::told_after`]). By the count each is told
    /// by, which no two share, so a unit beneath two of those asked
    /// is told once.
    pub(super) fn told_beneath(&self, asked: &[Unit], after: u64) -> BTreeMap<u64, Told<'_>> {
        let mut told = BTreeMap::new();
        for above in asked {
            let beneath = self.units.range(above..);
            let beneath = beneath.take_while(|(unit, _)| above.holds(unit));
            told.extend(beneath.filter_map(|held| Some((held.1.told_after(after)?, held))));
        }
        told
    }
}

/// A unit held and what is held of it, as a worker machine is told it.
pub(super) type Told<'a> = (&'a Unit, &'a Kept);
